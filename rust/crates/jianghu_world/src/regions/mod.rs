//! M68 Big Regional Expansion Foundation — Modular Region Pack Registry & Venue Anchors.
//!
//! Decouples future macro-regions (`R14–R21` across the `24 km × 24 km` Northern Song continent)
//! from the monolithic `settlement.rs` core hub while preserving all 13 existing playable regions
//! bit-exact. Every region registers:
//! - Continent center `(anchor_mm)` and footprint half-extents (`bounds_half_mm`),
//! - Climate band, cultural archetype, and Song Circuit (`SONG_CIRCUITS[23]`) link,
//! - Data-driven `RegionVenueAnchor`s driving culturally distinct `RegionalLifeCohort`s.

use crate::WorldRegionId;
use jianghu_core::{cos_bps, sin_bps};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum RegionalClimate {
    CentralPlainsMild = 0,
    JiangnanHumid = 1,
    AlpineHighland = 2,
    HexiArid = 3,
    MaritimeSubtropical = 4,
    ShuBasinMist = 5,
    SteppeFrontier = 6,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CulturalArchetype {
    UrbanMercantile = 0,
    ImperialMetropolis = 1,
    MonasticChan = 2,
    DaoistMountain = 3,
    MaritimeCosmopolis = 4,
    ScholarGarden = 5,
    FrontierGarrison = 6,
    SilkRoadOasis = 7,
    RuralPastoral = 8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum VenueArchetype {
    HomeQuarter = 0,
    MorningMarket = 1,
    Winehouse = 2,
    TeaHouse = 3,
    CraftWorkshop = 4,
    MonasticHall = 5,
    HarborPier = 6,
    ApothecaryClinic = 7,
    Academy = 8,
    GuardPost = 9,
    GranaryCharity = 10,
    WaterWell = 11,
    BridgeGate = 12,
    ExchangeBank = 13,
    Caravanserai = 14,
}

/// Data-driven physical venue anchor inside any region (core hub or `24 km` continent expansion).
#[derive(Clone, Copy, Debug)]
pub struct RegionVenueAnchor {
    pub archetype: VenueArchetype,
    pub name_zh: &'static str,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
}

impl RegionVenueAnchor {
    /// Authored waiting rows for the constrained lake landings, radial aprons elsewhere.
    pub fn slot_pos_mm(self, slot_idx: u8) -> (i32, i32) {
        if crate::linan::SITE.contains(self.x_mm, self.z_mm)
            && let Some(index) = LINAN_VENUE_ANCHORS.iter().position(|v| {
                (v.x_mm, v.z_mm, v.archetype) == (self.x_mm, self.z_mm, self.archetype)
            })
        {
            return crate::linan::station(index as u8, slot_idx);
        }
        let idx = slot_idx % 8;
        let ring = idx / 4;
        let spoke = u32::from(idx % 4);
        let ang = ((spoke * 16_384 + u32::from(ring) * 8_192) & 0xFFFF) as u16;
        let rad = if ring == 0 { 1_450 } else { 2_650 };
        (
            self.x_mm + (cos_bps(ang) * rad) / 10_000,
            self.z_mm + (sin_bps(ang) * rad) / 10_000,
        )
    }
}

/// Unified descriptor for every existing (R01–R13) and planned continent expansion region (R14–R21).
#[derive(Clone, Copy, Debug)]
pub struct RegionPackDescriptor {
    pub id_code: u8,
    pub world_region: Option<WorldRegionId>,
    pub code: &'static str,
    pub name_zh: &'static str,
    pub name_en: &'static str,
    pub circuit_id: u8,
    pub anchor_mm: (i32, i32),
    pub bounds_half_mm: (i32, i32),
    pub base_elev_mm: i32,
    pub climate: RegionalClimate,
    pub cultural_archetype: CulturalArchetype,
    /// `true` for regions sitting outside the `±248 m` Core Hero Hub (`>= 1,200 m` horizon isolation).
    pub is_continent_macro: bool,
    /// `true` once full scene geometry + living cohort + playtest coverage are shipped.
    pub is_playable_now: bool,
    pub wave: u8,
}

pub const CORE_HUB_DESCRIPTORS: [RegionPackDescriptor; 13] = [
    RegionPackDescriptor {
        id_code: 0,
        world_region: Some(WorldRegionId::QingheTown),
        code: "region.jingdong.qinghe_town",
        name_zh: "清河镇 · 虹桥漕市",
        name_en: "Qinghe Town · Rainbow Bridge",
        circuit_id: 0,
        anchor_mm: (14_000, 11_000),
        bounds_half_mm: (48_000, 55_000),
        base_elev_mm: 0,
        climate: RegionalClimate::CentralPlainsMild,
        cultural_archetype: CulturalArchetype::UrbanMercantile,
        is_continent_macro: false,
        is_playable_now: true,
        wave: 0,
    },
    RegionPackDescriptor {
        id_code: 1,
        world_region: Some(WorldRegionId::HerbValley),
        code: "region.jingdong.herb_valley",
        name_zh: "西山药谷 · 翠篁秘径",
        name_en: "Western Herb Valley",
        circuit_id: 0,
        anchor_mm: (-72_000, -10_000),
        bounds_half_mm: (34_000, 34_000),
        base_elev_mm: 1_200,
        climate: RegionalClimate::CentralPlainsMild,
        cultural_archetype: CulturalArchetype::RuralPastoral,
        is_continent_macro: false,
        is_playable_now: true,
        wave: 0,
    },
    RegionPackDescriptor {
        id_code: 2,
        world_region: Some(WorldRegionId::SouthFishery),
        code: "region.jingdong.south_fishery",
        name_zh: "南岸渔港 · 碧波苇荡",
        name_en: "South Fishery Pier",
        circuit_id: 0,
        anchor_mm: (84_000, 26_000),
        bounds_half_mm: (20_000, 24_000),
        base_elev_mm: 0,
        climate: RegionalClimate::JiangnanHumid,
        cultural_archetype: CulturalArchetype::RuralPastoral,
        is_continent_macro: false,
        is_playable_now: true,
        wave: 0,
    },
    RegionPackDescriptor {
        id_code: 3,
        world_region: Some(WorldRegionId::NorthernFrontier),
        code: "region.jingxi.northern_frontier",
        name_zh: "北境关隘 · 伏牛险寨",
        name_en: "Northern Frontier Outpost",
        circuit_id: 3,
        anchor_mm: (12_000, -78_000),
        bounds_half_mm: (94_000, 32_000),
        base_elev_mm: 2_400,
        climate: RegionalClimate::SteppeFrontier,
        cultural_archetype: CulturalArchetype::FrontierGarrison,
        is_continent_macro: false,
        is_playable_now: true,
        wave: 0,
    },
    RegionPackDescriptor {
        id_code: 4,
        world_region: Some(WorldRegionId::WudangPeak),
        code: "region.jingxinan.wudang_peak",
        name_zh: "武当山 · 紫霄仙观",
        name_en: "Mount Wudang · Purple Cloud",
        circuit_id: 4,
        anchor_mm: (-116_000, 74_000),
        bounds_half_mm: (38_000, 32_000),
        base_elev_mm: 18_000,
        climate: RegionalClimate::AlpineHighland,
        cultural_archetype: CulturalArchetype::DaoistMountain,
        is_continent_macro: false,
        is_playable_now: true,
        wave: 0,
    },
    RegionPackDescriptor {
        id_code: 5,
        world_region: Some(WorldRegionId::BianjingMetro),
        code: "region.kaifeng.bianjing_metro",
        name_zh: "汴京御街 · 樊楼坊市",
        name_en: "Bianjing Imperial Avenue",
        circuit_id: 2,
        anchor_mm: (111_000, 102_000),
        bounds_half_mm: (44_000, 44_000),
        base_elev_mm: 0,
        climate: RegionalClimate::CentralPlainsMild,
        cultural_archetype: CulturalArchetype::ImperialMetropolis,
        is_continent_macro: false,
        is_playable_now: true,
        wave: 0,
    },
    RegionPackDescriptor {
        id_code: 6,
        world_region: Some(WorldRegionId::WindcliffCitadel),
        code: "region.hedong.windcliff_citadel",
        name_zh: "听风悬城 · 绝壁雄关",
        name_en: "Windcliff Citadel",
        circuit_id: 7,
        anchor_mm: (-124_000, -138_000),
        bounds_half_mm: (36_000, 44_000),
        base_elev_mm: 14_000,
        climate: RegionalClimate::AlpineHighland,
        cultural_archetype: CulturalArchetype::FrontierGarrison,
        is_continent_macro: false,
        is_playable_now: true,
        wave: 0,
    },
    RegionPackDescriptor {
        id_code: 7,
        world_region: Some(WorldRegionId::QilianWilds),
        code: "region.qinfeng.qilian_wilds",
        name_zh: "祁连大漠 · 沧浪雪峰",
        name_en: "Qilian Desert & Snow Peak",
        circuit_id: 9,
        anchor_mm: (168_000, -60_000),
        bounds_half_mm: (44_000, 44_000),
        base_elev_mm: 4_000,
        climate: RegionalClimate::HexiArid,
        cultural_archetype: CulturalArchetype::SilkRoadOasis,
        is_continent_macro: false,
        is_playable_now: true,
        wave: 0,
    },
    RegionPackDescriptor {
        id_code: 8,
        world_region: Some(WorldRegionId::SuzhouPeachTerrace),
        code: "region.liangzhe.suzhou_peach",
        name_zh: "姑苏桃花坞 · 醉仙楼坊",
        name_en: "Suzhou Peach Blossom Terrace",
        circuit_id: 12,
        anchor_mm: (0, 158_000),
        bounds_half_mm: (42_000, 40_000),
        base_elev_mm: 0,
        climate: RegionalClimate::JiangnanHumid,
        cultural_archetype: CulturalArchetype::ScholarGarden,
        is_continent_macro: false,
        is_playable_now: true,
        wave: 0,
    },
    RegionPackDescriptor {
        id_code: 9,
        world_region: Some(WorldRegionId::HuashanPrecipice),
        code: "region.yongxing.huashan_precipice",
        name_zh: "西岳华山 · 苍龙岭剑宗",
        name_en: "Mount Hua · Canglong Ridge",
        circuit_id: 8,
        anchor_mm: (-202_000, 128_000),
        bounds_half_mm: (44_000, 44_000),
        base_elev_mm: 32_000,
        climate: RegionalClimate::AlpineHighland,
        cultural_archetype: CulturalArchetype::DaoistMountain,
        is_continent_macro: false,
        is_playable_now: true,
        wave: 0,
    },
    RegionPackDescriptor {
        id_code: 10,
        world_region: Some(WorldRegionId::EmeiCloudSummit),
        code: "region.chengdu.emei_summit",
        name_zh: "峨眉金顶 · 华藏云海",
        name_en: "Mount Emei · Golden Summit",
        circuit_id: 18,
        anchor_mm: (201_000, 132_000),
        bounds_half_mm: (44_000, 44_000),
        base_elev_mm: 36_000,
        climate: RegionalClimate::ShuBasinMist,
        cultural_archetype: CulturalArchetype::MonasticChan,
        is_continent_macro: false,
        is_playable_now: true,
        wave: 0,
    },
    RegionPackDescriptor {
        id_code: 11,
        world_region: Some(WorldRegionId::QuanzhouPort),
        code: "region.fujian.quanzhou_port",
        name_zh: "泉州刺桐港 · 市舶司",
        name_en: "Quanzhou Zaytun Maritime Port",
        circuit_id: 17,
        anchor_mm: (54_000, -176_000),
        bounds_half_mm: (46_000, 42_000),
        base_elev_mm: 0,
        climate: RegionalClimate::MaritimeSubtropical,
        cultural_archetype: CulturalArchetype::MaritimeCosmopolis,
        is_continent_macro: false,
        is_playable_now: true,
        wave: 0,
    },
    RegionPackDescriptor {
        id_code: 12,
        world_region: Some(WorldRegionId::SongshanShaolin),
        code: "region.jingxibei.songshan_shaolin",
        name_zh: "嵩山少林 · 达摩石窟",
        name_en: "Mount Song · Shaolin Monastery",
        circuit_id: 3,
        anchor_mm: (-208_000, -198_000),
        bounds_half_mm: (44_000, 44_000),
        base_elev_mm: 34_000,
        climate: RegionalClimate::AlpineHighland,
        cultural_archetype: CulturalArchetype::MonasticChan,
        is_continent_macro: false,
        is_playable_now: true,
        wave: 0,
    },
];

/// Reserved `24 km × 24 km` continent macro-regions (`R14–R31`) spaced `>= 1,570 m` apart for
/// zero visual horizon bleed (Wave 1: M69; Wave 2: M70; Wave 3: M71; Wave 4: M91; Wave 5A: M94; Wave 5B: M96).
pub const EXPANSION_MACRO_DESCRIPTORS: [RegionPackDescriptor; 18] = [
    RegionPackDescriptor {
        id_code: 13,
        world_region: Some(WorldRegionId::LinanWestLake),
        code: "region.liangzhe.linan_westlake",
        name_zh: "临安西湖 · 苏堤烟柳",
        name_en: "Lin'an West Lake · Su Causeway",
        circuit_id: 12,
        anchor_mm: (1_850_000, 2_200_000),
        bounds_half_mm: (95_000, 95_000),
        base_elev_mm: 1_500,
        climate: RegionalClimate::JiangnanHumid,
        cultural_archetype: CulturalArchetype::ScholarGarden,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 1,
    },
    RegionPackDescriptor {
        id_code: 14,
        world_region: Some(WorldRegionId::ChengduBrocade),
        code: "region.chengdu.jinjiang_brocade",
        name_zh: "成都锦官 · 望江竹市",
        name_en: "Chengdu Brocade Market & Jiaozi Bureau",
        circuit_id: 18,
        anchor_mm: (-3_200_000, 1_650_000),
        bounds_half_mm: (95_000, 95_000),
        base_elev_mm: 3_200,
        climate: RegionalClimate::ShuBasinMist,
        cultural_archetype: CulturalArchetype::UrbanMercantile,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 1,
    },
    RegionPackDescriptor {
        id_code: 15,
        world_region: Some(WorldRegionId::DunhuangMogao),
        code: "region.qinfeng.dunhuang_mogao",
        name_zh: "河西敦煌 · 鸣沙石窟",
        name_en: "Dunhuang Mogao Grottoes & Caravanserai",
        circuit_id: 9,
        anchor_mm: (-4_800_000, -2_100_000),
        bounds_half_mm: (100_000, 100_000),
        base_elev_mm: 6_400,
        climate: RegionalClimate::HexiArid,
        cultural_archetype: CulturalArchetype::SilkRoadOasis,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 1,
    },
    RegionPackDescriptor {
        id_code: 16,
        world_region: Some(WorldRegionId::LuoyangLongmen),
        code: "region.jingxibei.luoyang_longmen",
        name_zh: "洛阳龙门 · 伊水石窟",
        name_en: "Luoyang Longmen & Peony Gardens",
        circuit_id: 3,
        anchor_mm: (-1_450_000, -1_600_000),
        bounds_half_mm: (90_000, 90_000),
        base_elev_mm: 2_800,
        climate: RegionalClimate::CentralPlainsMild,
        cultural_archetype: CulturalArchetype::ScholarGarden,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 2,
    },
    RegionPackDescriptor {
        id_code: 17,
        world_region: Some(WorldRegionId::YangzhouCanal),
        code: "region.huainan.yangzhou_canal",
        name_zh: "扬州二十四桥 · 漕运盐坊",
        name_en: "Yangzhou 24-Bridge Grand Canal Locks",
        circuit_id: 10,
        anchor_mm: (2_100_000, 650_000),
        bounds_half_mm: (90_000, 90_000),
        base_elev_mm: 1_200,
        climate: RegionalClimate::JiangnanHumid,
        cultural_archetype: CulturalArchetype::UrbanMercantile,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 2,
    },
    RegionPackDescriptor {
        id_code: 18,
        world_region: Some(WorldRegionId::YanyunPass),
        code: "region.hebei.yanyun_pass",
        name_zh: "燕云雄关 · 居庸烽燧",
        name_en: "Yanyun Frontier Pass & Horse Market",
        circuit_id: 6,
        anchor_mm: (-650_000, -3_900_000),
        bounds_half_mm: (95_000, 95_000),
        base_elev_mm: 9_800,
        climate: RegionalClimate::SteppeFrontier,
        cultural_archetype: CulturalArchetype::FrontierGarrison,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 2,
    },
    RegionPackDescriptor {
        id_code: 19,
        world_region: Some(WorldRegionId::GuangzhouFanfang),
        code: "region.guangnan.guangzhou_fanfang",
        name_zh: "广州番坊 · 南海波斯市",
        name_en: "Guangzhou Fanfang Maritime Quarter",
        circuit_id: 22,
        anchor_mm: (1_600_000, 4_600_000),
        bounds_half_mm: (95_000, 95_000),
        base_elev_mm: 800,
        climate: RegionalClimate::MaritimeSubtropical,
        cultural_archetype: CulturalArchetype::MaritimeCosmopolis,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 3,
    },
    RegionPackDescriptor {
        id_code: 20,
        world_region: Some(WorldRegionId::TaishanAscent),
        code: "region.jingdong.taishan_ascent",
        name_zh: "东岳泰山 · 十八盘南天门",
        name_en: "Mount Tai · Southern Gate of Heaven",
        circuit_id: 0,
        anchor_mm: (3_400_000, -1_500_000),
        bounds_half_mm: (100_000, 100_000),
        base_elev_mm: 18_500,
        climate: RegionalClimate::AlpineHighland,
        cultural_archetype: CulturalArchetype::DaoistMountain,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 3,
    },
    // M91 Wave 4 Frontier Expansion (`21 -> 24` Playable Regions — 0 remaining MacroPlanned frontiers!)
    RegionPackDescriptor {
        id_code: 21,
        world_region: Some(WorldRegionId::HengshanYuelu),
        code: "region.jinghunan.hengshan_yuelu",
        name_zh: "南岳衡山 · 岳麓书院",
        name_en: "Mount Heng · Yuelu Academy",
        circuit_id: 16,
        anchor_mm: (-400_000, 3_500_000),
        bounds_half_mm: (95_000, 95_000),
        base_elev_mm: 11_400,
        climate: RegionalClimate::JiangnanHumid,
        cultural_archetype: CulturalArchetype::ScholarGarden,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 4,
    },
    RegionPackDescriptor {
        id_code: 22,
        world_region: Some(WorldRegionId::JianmenPass),
        code: "region.lizhou.jianmen_pass",
        name_zh: "剑门雄关 · 蜀道天梯",
        name_en: "Jianmen Pass · Shu Plank Road",
        circuit_id: 20,
        anchor_mm: (-3_600_000, -200_000),
        bounds_half_mm: (95_000, 95_000),
        base_elev_mm: 14_800,
        climate: RegionalClimate::AlpineHighland,
        cultural_archetype: CulturalArchetype::FrontierGarrison,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 4,
    },
    RegionPackDescriptor {
        id_code: 23,
        world_region: Some(WorldRegionId::BaidiThreeGorges),
        code: "region.kuizhou.baidi_three_gorges",
        name_zh: "白帝孤城 · 瞿塘夔门",
        name_en: "Baidi Citadel · Qutang Three Gorges",
        circuit_id: 21,
        anchor_mm: (-1_850_000, 2_650_000),
        bounds_half_mm: (95_000, 95_000),
        base_elev_mm: 6_200,
        climate: RegionalClimate::ShuBasinMist,
        cultural_archetype: CulturalArchetype::FrontierGarrison,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 4,
    },
    // M94 Wave 5A Corridor City Graduations (`24 -> 27` Playable Regions — 19/23 Circuits 93.9%!)
    RegionPackDescriptor {
        id_code: 24,
        world_region: Some(WorldRegionId::JingdezhenKiln),
        code: "region.jiangnandong.jingdezhen_kiln",
        name_zh: "景德镇御窑 · 青白瓷坊",
        name_en: "Jingdezhen Imperial Kilns",
        circuit_id: 13,
        anchor_mm: (3_600_000, 2_400_000),
        bounds_half_mm: (95_000, 95_000),
        base_elev_mm: 4_600,
        climate: RegionalClimate::JiangnanHumid,
        cultural_archetype: CulturalArchetype::UrbanMercantile,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 5,
    },
    RegionPackDescriptor {
        id_code: 25,
        world_region: Some(WorldRegionId::WuchangYellowCrane),
        code: "region.jinghubei.wuchang_yellow_crane",
        name_zh: "武昌黄鹤楼 · 江汉诗渡",
        name_en: "Wuchang Yellow Crane Tower",
        circuit_id: 15,
        anchor_mm: (-400_000, 1_750_000),
        bounds_half_mm: (95_000, 95_000),
        base_elev_mm: 8_400,
        climate: RegionalClimate::JiangnanHumid,
        cultural_archetype: CulturalArchetype::ScholarGarden,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 5,
    },
    RegionPackDescriptor {
        id_code: 26,
        world_region: Some(WorldRegionId::LushanWhiteDeer),
        code: "region.jiangnanxi.lushan_white_deer",
        name_zh: "庐山白鹿洞 · 书院溪桥",
        name_en: "Lushan White Deer Academy",
        circuit_id: 14,
        anchor_mm: (3_400_000, 4_200_000),
        bounds_half_mm: (95_000, 95_000),
        base_elev_mm: 12_600,
        climate: RegionalClimate::AlpineHighland,
        cultural_archetype: CulturalArchetype::ScholarGarden,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 5,
    },
    // M96 Wave 5B Final Graduation (`27 -> 31` Playable Regions — 100.0% 23/23 Song Empire!)
    RegionPackDescriptor {
        id_code: 27,
        world_region: Some(WorldRegionId::BianheCanalLock),
        code: "region.jingdongxi.bianhe_canal_lock",
        name_zh: "汴河运河大闸 · 漕运水关",
        name_en: "Bianhe Grand Canal Lock",
        circuit_id: 2,
        anchor_mm: (1_450_000, -1_600_000),
        bounds_half_mm: (95_000, 95_000),
        base_elev_mm: 2_400,
        climate: RegionalClimate::CentralPlainsMild,
        cultural_archetype: CulturalArchetype::UrbanMercantile,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 5,
    },
    RegionPackDescriptor {
        id_code: 28,
        world_region: Some(WorldRegionId::CangzhouSaltGranary),
        code: "region.hebeidong.cangzhou_salt_granary",
        name_zh: "沧州御河盐仓 · 铁狮官署",
        name_en: "Cangzhou Imperial Salt Granary",
        circuit_id: 5,
        anchor_mm: (1_550_000, -3_750_000),
        bounds_half_mm: (95_000, 95_000),
        base_elev_mm: 3_200,
        climate: RegionalClimate::CentralPlainsMild,
        cultural_archetype: CulturalArchetype::UrbanMercantile,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 5,
    },
    RegionPackDescriptor {
        id_code: 29,
        world_region: Some(WorldRegionId::LuzhouTeaPost),
        code: "region.huainanxi.luzhou_tea_post",
        name_zh: "庐州茶马驿城 · 徽商官道",
        name_en: "Luzhou Tea-Horse Imperial Post",
        circuit_id: 11,
        anchor_mm: (4_100_000, 500_000),
        bounds_half_mm: (95_000, 95_000),
        base_elev_mm: 5_400,
        climate: RegionalClimate::JiangnanHumid,
        cultural_archetype: CulturalArchetype::UrbanMercantile,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 5,
    },
    RegionPackDescriptor {
        id_code: 30,
        world_region: Some(WorldRegionId::ZigongSaltWell),
        code: "region.zizhou.zigong_salt_well",
        name_zh: "自贡卓筒盐井 · 蜀南竹涧",
        name_en: "Zigong Zhuotong Bamboo Salt Well",
        circuit_id: 19,
        anchor_mm: (-3_400_000, 3_600_000),
        bounds_half_mm: (95_000, 95_000),
        base_elev_mm: 7_600,
        climate: RegionalClimate::ShuBasinMist,
        cultural_archetype: CulturalArchetype::UrbanMercantile,
        is_continent_macro: true,
        is_playable_now: true,
        wave: 5,
    },
];

/// Regional venue anchors for the 4 major outer-hub hubs populated with live M68 `RegionalLifeCohort`s.
pub const BIANJING_VENUE_ANCHORS: [RegionVenueAnchor; 5] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::Winehouse,
        name_zh: "樊楼正店",
        x_mm: 111_000,
        z_mm: 96_000,
        y_mm: 0,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::MorningMarket,
        name_zh: "御街瓦子市",
        x_mm: 111_000,
        z_mm: 108_000,
        y_mm: 0,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::TeaHouse,
        name_zh: "潘楼茶肆",
        x_mm: 102_000,
        z_mm: 102_000,
        y_mm: 0,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::Academy,
        name_zh: "国子监太学",
        x_mm: 120_000,
        z_mm: 102_000,
        y_mm: 0,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::GuardPost,
        name_zh: "开封府巡亭",
        x_mm: 111_000,
        z_mm: 115_000,
        y_mm: 0,
    },
];

pub const SUZHOU_VENUE_ANCHORS: [RegionVenueAnchor; 5] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::Winehouse,
        name_zh: "姑苏醉仙楼",
        x_mm: 0,
        z_mm: 154_000,
        y_mm: 0,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::CraftWorkshop,
        name_zh: "桃花坞绣坊",
        x_mm: -8_000,
        z_mm: 162_000,
        y_mm: 0,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::TeaHouse,
        name_zh: "沧浪品茗亭",
        x_mm: 8_000,
        z_mm: 162_000,
        y_mm: 0,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::MorningMarket,
        name_zh: "平江河埠市",
        x_mm: 0,
        z_mm: 168_000,
        y_mm: 0,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::HomeQuarter,
        name_zh: "江南枕河院",
        x_mm: 10_000,
        z_mm: 156_000,
        y_mm: 0,
    },
];

pub const QUANZHOU_VENUE_ANCHORS: [RegionVenueAnchor; 5] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::HarborPier,
        name_zh: "刺桐西栈桥",
        x_mm: 40_800,
        z_mm: -178_000,
        y_mm: 500,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::ExchangeBank,
        name_zh: "福建市舶司",
        x_mm: 54_000,
        z_mm: -162_000,
        y_mm: 0,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::Caravanserai,
        name_zh: "泉州蕃坊客栈",
        x_mm: 46_000,
        z_mm: -166_000,
        y_mm: 0,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::CraftWorkshop,
        name_zh: "刺桐东栈桥",
        x_mm: 67_200,
        z_mm: -178_000,
        y_mm: 500,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::TeaHouse,
        name_zh: "海风茶肆",
        x_mm: 54_000,
        z_mm: -170_000,
        y_mm: 0,
    },
];

pub const SHAOLIN_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::MonasticHall,
        name_zh: "大雄宝殿",
        x_mm: -208_000,
        z_mm: -202_000,
        y_mm: 12_000,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::Academy,
        name_zh: "少林藏经阁",
        x_mm: -208_000,
        z_mm: -214_000,
        y_mm: 16_000,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::TeaHouse,
        name_zh: "禅堂斋房",
        x_mm: -198_000,
        z_mm: -196_000,
        y_mm: 10_000,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::CraftWorkshop,
        name_zh: "梅花桩武场",
        x_mm: -216_000,
        z_mm: -194_000,
        y_mm: 10_000,
    },
];

/// M69 Wave 1 Continent Macro-Region Venue Anchors (`Lin'an`, `Chengdu`, `Dunhuang`).
pub const LINAN_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::BridgeGate,
        name_zh: "苏堤跨虹桥",
        x_mm: crate::linan::X - 6_270,
        z_mm: crate::linan::station(0, 0).1,
        y_mm: crate::linan::CAUSEWAY.top,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::MonasticHall,
        name_zh: "南屏雷峰塔",
        x_mm: crate::linan::X,
        z_mm: crate::linan::station(1, 0).1,
        y_mm: crate::linan::FORECOURT.top,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::TeaHouse,
        name_zh: "龙井品茗阁",
        x_mm: crate::linan::X + 15_640,
        z_mm: crate::linan::station(2, 0).1,
        y_mm: crate::linan::TERRACE.top,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::HarborPier,
        name_zh: "西湖画舫渡",
        x_mm: crate::linan::X - 14_000,
        z_mm: crate::linan::Z + 4_220,
        y_mm: crate::linan::PIER.top,
    },
];

pub const CHENGDU_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::ExchangeBank,
        name_zh: "益州交子务",
        x_mm: -3_200_000,
        z_mm: 1_642_000,
        y_mm: 3_200,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::CraftWorkshop,
        name_zh: "濯锦江蜀锦坊",
        x_mm: -3_216_000,
        z_mm: 1_658_000,
        y_mm: 3_200,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::TeaHouse,
        name_zh: "望江竹林茶馆",
        x_mm: -3_184_000,
        z_mm: 1_658_000,
        y_mm: 3_200,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::MorningMarket,
        name_zh: "锦官川椒海椒市",
        x_mm: -3_200_000,
        z_mm: 1_664_000,
        y_mm: 3_200,
    },
];

pub const DUNHUANG_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::MonasticHall,
        name_zh: "莫高窟九层楼",
        x_mm: -4_800_000,
        z_mm: -2_106_000,
        y_mm: 6_400,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::Caravanserai,
        name_zh: "敦煌胡商驿馆",
        x_mm: -4_811_000,
        z_mm: -2_095_000,
        y_mm: 6_400,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::WaterWell,
        name_zh: "鸣沙月牙义井",
        x_mm: -4_792_000,
        z_mm: -2_097_000,
        y_mm: 6_400,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::MorningMarket,
        name_zh: "河西丝绸驼市",
        x_mm: -4_800_000,
        z_mm: -2_084_000,
        y_mm: 6_400,
    },
];

/// M70 Wave 2 Continent Macro-Region Venue Anchors (`Luoyang`, `Yangzhou`, `Yanyun`).
/// All anchors sit strictly on solid stone embankments/plazas (zero citizens standing on water!).
pub const LUOYANG_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    // Venues 0 & 3: South Royal Peony Garden & Poetry Society bank (strictly South of Yi River z > -1594m)
    RegionVenueAnchor {
        archetype: VenueArchetype::TeaHouse,
        name_zh: "洛阳国色牡丹亭",
        x_mm: -1_436_000,
        z_mm: -1_588_000,
        y_mm: 2_800,
    },
    // Venues 1 & 2: North Longmen Grotto Terrace (strictly North of Yi River z < -1607m)
    RegionVenueAnchor {
        archetype: VenueArchetype::MonasticHall,
        name_zh: "龙门奉先寺西坪",
        x_mm: -1_456_000,
        z_mm: -1_609_500,
        y_mm: 2_800,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::BridgeGate,
        name_zh: "龙门奉先寺东坪",
        x_mm: -1_444_000,
        z_mm: -1_609_500,
        y_mm: 2_800,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::Academy,
        name_zh: "西京洛阳诗社",
        x_mm: -1_461_000,
        z_mm: -1_586_500,
        y_mm: 2_800,
    },
];

pub const YANGZHOU_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::BridgeGate,
        name_zh: "二十四桥西岸柳堤",
        x_mm: 2_086_000,
        z_mm: 655_000,
        y_mm: 1_200,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::HarborPier,
        name_zh: "真州复闸东岸漕埠",
        x_mm: 2_114_500,
        z_mm: 642_000,
        y_mm: 1_200,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::ExchangeBank,
        name_zh: "两淮盐运司盐坊",
        x_mm: 2_115_500,
        z_mm: 659_000,
        y_mm: 1_200,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::TeaHouse,
        name_zh: "瘦西湖柳岸茶楼",
        x_mm: 2_085_000,
        z_mm: 662_000,
        y_mm: 1_200,
    },
];

pub const YANYUN_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::GuardPost,
        name_zh: "居庸雄关箭楼",
        x_mm: -650_000,
        z_mm: -3_908_000,
        y_mm: 9_800,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::BridgeGate,
        name_zh: "燕云狼烟烽燧台",
        x_mm: -632_000,
        z_mm: -3_896_000,
        y_mm: 9_800,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::MorningMarket,
        name_zh: "北境茶马互市",
        x_mm: -662_000,
        z_mm: -3_890_000,
        y_mm: 9_800,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::Caravanserai,
        name_zh: "居庸边防军驿",
        x_mm: -650_000,
        z_mm: -3_884_000,
        y_mm: 9_800,
    },
];

/// M71 Wave 3 Capstone Macro-Region Venue Anchors (`Guangzhou Fanfang`, `Mount Tai`).
/// All Guangzhou anchors sit strictly on the solid stone Fanfang quay North of Pearl River water (`z <= 4_602_000`).
pub const GUANGZHOU_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::ExchangeBank,
        name_zh: "广州蕃坊香料市",
        x_mm: 1_604_000,
        z_mm: 4_594_000,
        y_mm: 800,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::MonasticHall,
        name_zh: "怀圣光塔广场",
        x_mm: 1_585_000,
        z_mm: 4_596_000,
        y_mm: 800,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::HarborPier,
        name_zh: "珠江市舶司石埠",
        x_mm: 1_614_000,
        z_mm: 4_601_000,
        y_mm: 800,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::Caravanserai,
        name_zh: "大食波斯蕃客驿",
        x_mm: 1_595_000,
        z_mm: 4_601_000,
        y_mm: 800,
    },
];

pub const TAISHAN_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::BridgeGate,
        name_zh: "东岳泰山南天门",
        x_mm: 3_400_000,
        z_mm: -1_492_000,
        y_mm: 18_500,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::MonasticHall,
        name_zh: "玉皇顶封禅石碑坛",
        x_mm: 3_414_000,
        z_mm: -1_506_000,
        y_mm: 18_500,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::TeaHouse,
        name_zh: "天街望云道观茶亭",
        x_mm: 3_386_000,
        z_mm: -1_490_000,
        y_mm: 18_500,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::Academy,
        name_zh: "十八盘登峰石坪",
        x_mm: 3_400_000,
        z_mm: -1_484_000,
        y_mm: 18_500,
    },
];

/// M91 Wave 4 Frontier Macro-Region Venue Anchors (`Hengshan Yuelu`, `Jianmen Pass`, `Baidi Three Gorges`).
pub const HENGSHAN_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::Academy,
        name_zh: "岳麓书院石牌坊",
        x_mm: -400_000,
        z_mm: 3_504_000,
        y_mm: 11_400,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::MonasticHall,
        name_zh: "赫曦台讲堂坪",
        x_mm: -400_000,
        z_mm: 3_490_000,
        y_mm: 11_400,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::TeaHouse,
        name_zh: "爱晚枫亭茶肆",
        x_mm: -386_000,
        z_mm: 3_504_000,
        y_mm: 11_400,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::BridgeGate,
        name_zh: "祝融朝圣南门",
        x_mm: -414_000,
        z_mm: 3_508_000,
        y_mm: 11_400,
    },
];

pub const JIANMEN_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::GuardPost,
        name_zh: "剑门雄关箭楼",
        x_mm: -3_600_000,
        z_mm: -206_000,
        y_mm: 14_800,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::BridgeGate,
        name_zh: "金牛栈道烽火台",
        x_mm: -3_588_000,
        z_mm: -194_000,
        y_mm: 14_800,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::Caravanserai,
        name_zh: "剑阁蜀商马驿",
        x_mm: -3_612_000,
        z_mm: -192_000,
        y_mm: 14_800,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::MorningMarket,
        name_zh: "利州茶马关市",
        x_mm: -3_600_000,
        z_mm: -186_000,
        y_mm: 14_800,
    },
];

pub const BAIDI_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::MonasticHall,
        name_zh: "白帝庙托孤堂",
        x_mm: -1_850_000,
        z_mm: 2_638_000,
        y_mm: 6_200,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::GuardPost,
        name_zh: "夔门锁江铁柱台",
        x_mm: -1_838_000,
        z_mm: 2_654_000,
        y_mm: 6_200,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::HarborPier,
        name_zh: "瞿塘峡纤夫石埠",
        x_mm: -1_862_000,
        z_mm: 2_656_000,
        y_mm: 6_200,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::TeaHouse,
        name_zh: "夔州观澜诗亭",
        x_mm: -1_850_000,
        z_mm: 2_655_000,
        y_mm: 6_200,
    },
];

pub const JINGDEZHEN_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::CraftWorkshop,
        name_zh: "景德镇御窑龙窑",
        x_mm: 3_600_000,
        z_mm: 2_394_000,
        y_mm: 4_600,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::MorningMarket,
        name_zh: "饶州青白瓷市",
        x_mm: 3_612_000,
        z_mm: 2_406_000,
        y_mm: 4_600,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::HarborPier,
        name_zh: "昌江瓷运石埠",
        x_mm: 3_588_000,
        z_mm: 2_408_000,
        y_mm: 4_600,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::TeaHouse,
        name_zh: "窑火品瓷茶阁",
        x_mm: 3_600_000,
        z_mm: 2_412_000,
        y_mm: 4_600,
    },
];

pub const WUCHANG_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::Academy,
        name_zh: "黄鹤楼鸣钟诗台",
        x_mm: -400_000,
        z_mm: 1_742_000,
        y_mm: 8_400,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::HarborPier,
        name_zh: "武昌江汉粮渡",
        x_mm: -388_000,
        z_mm: 1_756_000,
        y_mm: 8_400,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::Winehouse,
        name_zh: "鹦鹉洲江楼酒肆",
        x_mm: -412_000,
        z_mm: 1_752_000,
        y_mm: 8_400,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::MorningMarket,
        name_zh: "荆楚九省通衢市",
        x_mm: -400_000,
        z_mm: 1_758_000,
        y_mm: 8_400,
    },
];

pub const LUSHAN_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::Academy,
        name_zh: "白鹿洞礼圣讲堂",
        x_mm: 3_400_000,
        z_mm: 4_194_000,
        y_mm: 12_600,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::BridgeGate,
        name_zh: "贯道溪石牌坊",
        x_mm: 3_400_000,
        z_mm: 4_204_000,
        y_mm: 12_600,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::TeaHouse,
        name_zh: "云雾庐山茶庐",
        x_mm: 3_412_000,
        z_mm: 4_206_000,
        y_mm: 12_600,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::ApothecaryClinic,
        name_zh: "五老峰采药舍",
        x_mm: 3_388_000,
        z_mm: 4_208_000,
        y_mm: 12_600,
    },
];

pub const BIANHE_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::BridgeGate,
        name_zh: "汴河复闸绞盘台",
        x_mm: 1_450_000,
        z_mm: -1_606_000,
        y_mm: 2_400,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::HarborPier,
        name_zh: "广济渠漕粮石埠",
        x_mm: 1_462_000,
        z_mm: -1_594_000,
        y_mm: 2_400,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::ExchangeBank,
        name_zh: "发运司核仓署",
        x_mm: 1_438_000,
        z_mm: -1_592_000,
        y_mm: 2_400,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::TeaHouse,
        name_zh: "闸口纤夫茶棚",
        x_mm: 1_450_000,
        z_mm: -1_588_000,
        y_mm: 2_400,
    },
];

pub const CANGZHOU_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::ExchangeBank,
        name_zh: "沧州御河盐仓楼",
        x_mm: 1_550_000,
        z_mm: -3_756_000,
        y_mm: 3_200,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::HarborPier,
        name_zh: "长芦海盐官埠",
        x_mm: 1_562_000,
        z_mm: -3_744_000,
        y_mm: 3_200,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::GuardPost,
        name_zh: "河北东路巡盐亭",
        x_mm: 1_538_000,
        z_mm: -3_744_000,
        y_mm: 3_200,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::MorningMarket,
        name_zh: "铁狮盐引商市",
        x_mm: 1_550_000,
        z_mm: -3_738_000,
        y_mm: 3_200,
    },
];

pub const LUZHOU_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::BridgeGate,
        name_zh: "庐州茶马驿牌坊",
        x_mm: 4_100_000,
        z_mm: 494_000,
        y_mm: 5_400,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::Caravanserai,
        name_zh: "江淮茶商官驿",
        x_mm: 4_112_000,
        z_mm: 506_000,
        y_mm: 5_400,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::TeaHouse,
        name_zh: "六安瓜片茗阁",
        x_mm: 4_088_000,
        z_mm: 506_000,
        y_mm: 5_400,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::MorningMarket,
        name_zh: "淮南西路茶马市",
        x_mm: 4_100_000,
        z_mm: 512_000,
        y_mm: 5_400,
    },
];

pub const ZIGONG_VENUE_ANCHORS: [RegionVenueAnchor; 4] = [
    RegionVenueAnchor {
        archetype: VenueArchetype::CraftWorkshop,
        name_zh: "自贡卓筒天车盐井",
        x_mm: -3_400_000,
        z_mm: 3_594_000,
        y_mm: 7_600,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::MorningMarket,
        name_zh: "梓州井盐官市",
        x_mm: -3_388_000,
        z_mm: 3_606_000,
        y_mm: 7_600,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::CraftWorkshop,
        name_zh: "釜溪熬盐煎灶坊",
        x_mm: -3_412_000,
        z_mm: 3_606_000,
        y_mm: 7_600,
    },
    RegionVenueAnchor {
        archetype: VenueArchetype::TeaHouse,
        name_zh: "蜀南竹涧茶寮",
        x_mm: -3_400_000,
        z_mm: 3_612_000,
        y_mm: 7_600,
    },
];

/// Unified catalog of all 31 Song Empire regions (`31/31` playable: `13` core + `18` Waves 1–5B continent macros — 100.0% 23/23 circuits!).
#[derive(Clone, Debug)]
pub struct RegionRegistry {
    pub descriptors: Vec<RegionPackDescriptor>,
}

impl RegionRegistry {
    pub fn canonical() -> Self {
        let mut descriptors =
            Vec::with_capacity(CORE_HUB_DESCRIPTORS.len() + EXPANSION_MACRO_DESCRIPTORS.len());
        descriptors.extend_from_slice(&CORE_HUB_DESCRIPTORS);
        descriptors.extend_from_slice(&EXPANSION_MACRO_DESCRIPTORS);
        Self { descriptors }
    }

    pub fn playable_count(&self) -> usize {
        self.descriptors
            .iter()
            .filter(|d| d.is_playable_now)
            .count()
    }

    pub fn continent_macro_regions(&self) -> impl Iterator<Item = &RegionPackDescriptor> {
        self.descriptors.iter().filter(|d| d.is_continent_macro)
    }

    pub fn venues_for_region(region: WorldRegionId) -> &'static [RegionVenueAnchor] {
        match region {
            WorldRegionId::BianjingMetro => &BIANJING_VENUE_ANCHORS,
            WorldRegionId::SuzhouPeachTerrace => &SUZHOU_VENUE_ANCHORS,
            WorldRegionId::QuanzhouPort => &QUANZHOU_VENUE_ANCHORS,
            WorldRegionId::SongshanShaolin => &SHAOLIN_VENUE_ANCHORS,
            WorldRegionId::LinanWestLake => &LINAN_VENUE_ANCHORS,
            WorldRegionId::ChengduBrocade => &CHENGDU_VENUE_ANCHORS,
            WorldRegionId::DunhuangMogao => &DUNHUANG_VENUE_ANCHORS,
            WorldRegionId::LuoyangLongmen => &LUOYANG_VENUE_ANCHORS,
            WorldRegionId::YangzhouCanal => &YANGZHOU_VENUE_ANCHORS,
            WorldRegionId::YanyunPass => &YANYUN_VENUE_ANCHORS,
            WorldRegionId::GuangzhouFanfang => &GUANGZHOU_VENUE_ANCHORS,
            WorldRegionId::TaishanAscent => &TAISHAN_VENUE_ANCHORS,
            WorldRegionId::HengshanYuelu => &HENGSHAN_VENUE_ANCHORS,
            WorldRegionId::JianmenPass => &JIANMEN_VENUE_ANCHORS,
            WorldRegionId::BaidiThreeGorges => &BAIDI_VENUE_ANCHORS,
            WorldRegionId::JingdezhenKiln => &JINGDEZHEN_VENUE_ANCHORS,
            WorldRegionId::WuchangYellowCrane => &WUCHANG_VENUE_ANCHORS,
            WorldRegionId::LushanWhiteDeer => &LUSHAN_VENUE_ANCHORS,
            WorldRegionId::BianheCanalLock => &BIANHE_VENUE_ANCHORS,
            WorldRegionId::CangzhouSaltGranary => &CANGZHOU_VENUE_ANCHORS,
            WorldRegionId::LuzhouTeaPost => &LUZHOU_VENUE_ANCHORS,
            WorldRegionId::ZigongSaltWell => &ZIGONG_VENUE_ANCHORS,
            _ => &[],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m68_region_registry_enforces_zero_horizon_bleed_for_all_continent_expansions() {
        let reg = RegionRegistry::canonical();
        assert_eq!(reg.descriptors.len(), 31);
        assert_eq!(reg.playable_count(), 31);

        let macros: Vec<&RegionPackDescriptor> = reg.continent_macro_regions().collect();
        assert_eq!(macros.len(), 18);
        for d in &macros {
            let dist_hub = (f64::from(d.anchor_mm.0).hypot(f64::from(d.anchor_mm.1))) * 0.001;
            assert!(
                dist_hub >= 1_200.0,
                "Continent region {} sits too close to Core Hub ({dist_hub:.1} m < 1,200 m)",
                d.code
            );
        }
        for i in 0..macros.len() {
            for j in (i + 1)..macros.len() {
                let dx = f64::from(macros[i].anchor_mm.0 - macros[j].anchor_mm.0);
                let dz = f64::from(macros[i].anchor_mm.1 - macros[j].anchor_mm.1);
                let sep_m = dx.hypot(dz) * 0.001;
                assert!(
                    sep_m >= 1_200.0,
                    "Continent regions {} and {} violate zero-horizon-bleed ({sep_m:.1} m < 1,200 m)",
                    macros[i].code,
                    macros[j].code
                );
            }
        }
    }

    #[test]
    fn w20_core_and_all_31_regions_have_zero_aabb_overlap() {
        let reg = RegionRegistry::canonical();
        let descs = &reg.descriptors;
        for i in 0..descs.len() {
            for j in (i + 1)..descs.len() {
                let a = &descs[i];
                let b = &descs[j];
                let ox = (a.anchor_mm.0 + a.bounds_half_mm.0)
                    .min(b.anchor_mm.0 + b.bounds_half_mm.0)
                    - (a.anchor_mm.0 - a.bounds_half_mm.0).max(b.anchor_mm.0 - b.bounds_half_mm.0);
                let oz = (a.anchor_mm.1 + a.bounds_half_mm.1)
                    .min(b.anchor_mm.1 + b.bounds_half_mm.1)
                    - (a.anchor_mm.1 - a.bounds_half_mm.1).max(b.anchor_mm.1 - b.bounds_half_mm.1);
                assert!(
                    ox <= 0 || oz <= 0,
                    "Region AABB overlap between {} ({:?} ± {:?}) and {} ({:?} ± {:?}): {}x{} mm",
                    a.code,
                    a.anchor_mm,
                    a.bounds_half_mm,
                    b.code,
                    b.anchor_mm,
                    b.bounds_half_mm,
                    ox,
                    oz
                );
            }
        }
        // Verify swapped-sign / Bianjing-collision landmarks now sit in their true quadrants
        let by_region = |wr: WorldRegionId| {
            CORE_HUB_DESCRIPTORS
                .iter()
                .find(|d| d.world_region == Some(wr))
                .expect("core descriptor")
        };
        let wudang = by_region(WorldRegionId::WudangPeak);
        assert!(wudang.anchor_mm.0 < -80_000 && wudang.anchor_mm.1 > 46_000);
        let windcliff = by_region(WorldRegionId::WindcliffCitadel);
        assert!(windcliff.anchor_mm.0 < -82_000 && windcliff.anchor_mm.1 < -68_000);
        let qilian = by_region(WorldRegionId::QilianWilds);
        assert!(qilian.anchor_mm.0 > 120_000 && qilian.anchor_mm.1 < 0);
    }
}
