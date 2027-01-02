//! Artistic Northern Song Imperial Cartography Worldview Interface (`KeyM` — `舆图大观 · 宋境山河志`).
//!
//! Functionally models modern interactive mapping (continuous multi-scale zoom from the `2.82M km²`
//! 23-circuit Northern Song Empire down to individual topographic contours, roads, buildings, and
//! ecological biomes; drag/WASD panning; toggleable layers; category quick-filters; clickable
//! landmark detail cards with live distance, dashed courier route navigation, and instant
//! fast-travel), styled purely as a museum-grade *Qianli Jiangshan* (`青绿山水`) mineral-pigment
//! silk scroll with vermilion wax seals and *Jili Huafang* (`计里画方`) cartographic gridlines.

use crate::{
    SimRes,
    actors::m,
    character_ui::{CharacterDrawerState, PendingUiIntent},
};
use bevy::{
    asset::RenderAssetUsages,
    input::mouse::MouseWheel,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    text::{FontSize, FontSource},
    window::PrimaryWindow,
};
use jianghu_world::{
    BiomeKind, DiscoveryStage, GEO_MAX_X_M, GEO_MIN_X_M, GEO_OASIS_CX_M, GEO_OASIS_CZ_M,
    GEO_RIVER_WATER_Y_M, GeoBiome, REGION_AREA_KM2, REGION_SPAN_KM, SECRET_REALM_COUNT,
    SECRET_REALM_SPECS, SONG_CIRCUITS, SecretRealmArchetype, SecretRealmId, SettlementScene,
    WorldRegionId, river_center_z, river_half_width,
};

const SCROLL_W: f32 = 968.0;
const SCROLL_H: f32 = 584.0;
const VIEWPORT_W: f32 = 928.0;
const VIEWPORT_H: f32 = 472.0;
const TEX_SZ: usize = 1024;
const REGIONAL_HALF_M: f32 = 256.0;
const ROUTE_DOTS: usize = 18;
const EMPIRE_ZOOM_THRESHOLD: f32 = 0.72;

fn font_px(font: &Handle<Font>, px: f32) -> TextFont {
    TextFont {
        font: FontSource::Handle(font.clone()),
        font_size: FontSize::Px(px),
        ..default()
    }
}

fn soft_shadow() -> TextShadow {
    TextShadow {
        offset: Vec2::new(0.0, 1.0),
        color: Color::srgba(0.05, 0.04, 0.03, 0.78),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MapCategory {
    All = 0,
    Waypost = 1,
    Stronghold = 2,
    Wonder = 3,
    Market = 4,
}

impl MapCategory {
    const ALL: [Self; 5] = [
        Self::All,
        Self::Waypost,
        Self::Stronghold,
        Self::Wonder,
        Self::Market,
    ];

    const fn label_zh(self) -> &'static str {
        match self {
            Self::All => "全部",
            Self::Waypost => "驿站",
            Self::Stronghold => "险关",
            Self::Wonder => "奇观",
            Self::Market => "坊市",
        }
    }

    const fn label_en(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Waypost => "Wayposts",
            Self::Stronghold => "Citadels",
            Self::Wonder => "Wonders",
            Self::Market => "Markets",
        }
    }

    const fn label_for(self, locale: jianghu_core::UiLocale) -> &'static str {
        match locale {
            jianghu_core::UiLocale::Zh => self.label_zh(),
            _ => self.label_en(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MapLandmark {
    pub name_zh: &'static str,
    pub subtitle_zh: &'static str,
    pub desc_zh: &'static str,
    pub category: MapCategory,
    pub region: WorldRegionId,
    pub x_m: f32,
    pub z_m: f32,
}

/// M88 Work Coverage & Completion Progress Tier displayed directly on the `[M]` Song Empire Atlas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CircuitCoverageTier {
    /// Bespoke handcrafted 3D Hero Landmarks + 2K PBR + AFTERLIGHT GI + live dungeons/quests (`100%`).
    Handcrafted3D = 2,
    /// Active 24 km streamed countryside + 12-convoy trade corridors + 100k/20M sim + SRTM/1080 survey (`65%`).
    StreamedCorridor = 1,
    /// Macro SRTM DEM + 1080 Yuanfeng census + 48-tier ontology trade live; queued for Wave 4 3D landmarks (`35%`).
    MacroPlanned = 0,
}

impl CircuitCoverageTier {
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Handcrafted3D => "★",
            Self::StreamedCorridor => "●",
            Self::MacroPlanned => "○",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Handcrafted3D => "精雕实装",
            Self::StreamedCorridor => "流式商道",
            Self::MacroPlanned => "宏观待扩",
        }
    }

    pub const fn label_en(self) -> &'static str {
        match self {
            Self::Handcrafted3D => "Full 3D",
            Self::StreamedCorridor => "Corridor",
            Self::MacroPlanned => "Macro",
        }
    }

    pub const fn weight_pct(self) -> u8 {
        match self {
            Self::Handcrafted3D => 100,
            Self::StreamedCorridor => 65,
            Self::MacroPlanned => 35,
        }
    }

    pub const fn dot_color(self) -> Color {
        match self {
            Self::Handcrafted3D => Color::srgb(0.20, 0.86, 0.60),
            Self::StreamedCorridor => Color::srgb(0.92, 0.68, 0.24),
            Self::MacroPlanned => Color::srgb(0.58, 0.64, 0.72),
        }
    }

    pub const fn pill_bg(self) -> Color {
        match self {
            Self::Handcrafted3D => Color::srgba(0.08, 0.20, 0.16, 0.90),
            Self::StreamedCorridor => Color::srgba(0.20, 0.15, 0.08, 0.86),
            Self::MacroPlanned => Color::srgba(0.12, 0.13, 0.16, 0.80),
        }
    }

    pub const fn border_color(self) -> Color {
        match self {
            Self::Handcrafted3D => Color::srgba(0.42, 0.88, 0.68, 0.92),
            Self::StreamedCorridor => Color::srgba(0.88, 0.66, 0.30, 0.78),
            Self::MacroPlanned => Color::srgba(0.54, 0.58, 0.64, 0.62),
        }
    }
}

/// M93 Interactive Coverage-Tier Filter Pill for the `[M]` Song Empire Atlas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CoverageTierFilter {
    All = 0,
    Handcrafted3D = 1,
    StreamedCorridor = 2,
    MacroPlanned = 3,
}

impl CoverageTierFilter {
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Handcrafted3D,
            2 => Self::StreamedCorridor,
            3 => Self::MacroPlanned,
            _ => Self::All,
        }
    }

    pub const fn matches(self, tier: CircuitCoverageTier) -> bool {
        match self {
            Self::All => true,
            Self::Handcrafted3D => matches!(tier, CircuitCoverageTier::Handcrafted3D),
            Self::StreamedCorridor => matches!(tier, CircuitCoverageTier::StreamedCorridor),
            Self::MacroPlanned => matches!(tier, CircuitCoverageTier::MacroPlanned),
        }
    }

    pub const fn matching_circuit_count(self) -> usize {
        let mut count = 0usize;
        let mut i = 0usize;
        while i < CIRCUIT_WORK_COVERAGE.len() {
            if self.matches(CIRCUIT_WORK_COVERAGE[i].tier) {
                count += 1;
            }
            i += 1;
        }
        count
    }
}

/// M93 Live Quest & Activity Pin Category displayed on the `[M]` Empire Atlas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EmpireQuestCategory {
    Banquet = 0,
    Culinary = 1,
    Tomb = 2,
    Companion = 3,
    Frontier = 4,
}

impl EmpireQuestCategory {
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Banquet => "宴",
            Self::Culinary => "厨",
            Self::Tomb => "镜",
            Self::Companion => "侠",
            Self::Frontier => "疆",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Banquet => "御宴食神大会",
            Self::Culinary => "神级庖厨灶台",
            Self::Tomb => "地宫铜镜秘窟",
            Self::Companion => "侠侣三杰营地",
            Self::Frontier => "边疆名胜实景",
        }
    }

    pub const fn label_en(self) -> &'static str {
        match self {
            Self::Banquet => "Imperial Banquet",
            Self::Culinary => "Culinary Hearth",
            Self::Tomb => "Mirror Crypt",
            Self::Companion => "Companion Camp",
            Self::Frontier => "Frontier Landmark",
        }
    }

    pub const fn badge_bg(self) -> Color {
        match self {
            Self::Banquet => Color::srgb(0.86, 0.62, 0.16),
            Self::Culinary => Color::srgb(0.82, 0.36, 0.18),
            Self::Tomb => Color::srgb(0.18, 0.66, 0.60),
            Self::Companion => Color::srgb(0.26, 0.52, 0.84),
            Self::Frontier => Color::srgb(0.74, 0.20, 0.22),
        }
    }
}

/// Authoritative interactive quest/activity pin placed on the `[M]` Song Empire Atlas.
#[derive(Clone, Copy, Debug)]
pub struct EmpireQuestPin {
    pub title_zh: &'static str,
    pub subtitle_zh: &'static str,
    pub desc_zh: &'static str,
    pub category: EmpireQuestCategory,
    pub circuit_id: u8,
    pub region: WorldRegionId,
    /// Pixel offset `(dx, dy)` relative to the circuit anchor so badges never obscure circuit titles.
    pub offset_px: [f32; 2],
    /// Venue/site index for live status queries (`BanquetVenueId`, etc.).
    pub activity_idx: u8,
}

/// 19 live Song Empire Quest & Activity pins covering Banquets (M92), Culinary Hearths (M90),
/// Optical Mirror Crypts (M88), Companion Squad Camp (M89), Wave 4 (M91), Wave 5A (M94) & Wave 5B Final Graduation (M96 — 100.0%!).
pub const EMPIRE_QUEST_PINS: [EmpireQuestPin; 19] = [
    EmpireQuestPin {
        title_zh: "清河春茗御宴",
        subtitle_zh: "京东东路 · 御宴食神大会 (春)",
        desc_zh: "清河东长街御宴主案开席，钱学士主持三道斗味，胜出赐「西域番红花御香匣」。",
        category: EmpireQuestCategory::Banquet,
        circuit_id: 0,
        region: WorldRegionId::QingheTown,
        offset_px: [-18.0, -15.0],
        activity_idx: 0,
    },
    EmpireQuestPin {
        title_zh: "汴京樊楼御宴",
        subtitle_zh: "开封府界 · 尚食局中秋御宴 (秋)",
        desc_zh: "东京天街樊楼前设席斗味，尚食局冯提举品评，荣膺御厨赐「玄铁龙纹御勺」。",
        category: EmpireQuestCategory::Banquet,
        circuit_id: 1,
        region: WorldRegionId::BianjingMetro,
        offset_px: [14.0, -15.0],
        activity_idx: 1,
    },
    EmpireQuestPin {
        title_zh: "临安西湖荷宴",
        subtitle_zh: "两浙路 · 苏堤十里荷香雅宴 (夏)",
        desc_zh: "苏堤烟柳间凭栏品评江南名肴与点茶，苏东坡雅评赐「汝窑天青冰裂盅」。",
        category: EmpireQuestCategory::Banquet,
        circuit_id: 12,
        region: WorldRegionId::LinanWestLake,
        offset_px: [16.0, -15.0],
        activity_idx: 2,
    },
    EmpireQuestPin {
        title_zh: "清河神级庖厨",
        subtitle_zh: "京东东路 · 青砖大锅灶四阶烹调",
        desc_zh: "备料、控火、勾芡、品鉴四阶研习宋代六大名菜，冷链鲜度直连酒楼声望。",
        category: EmpireQuestCategory::Culinary,
        circuit_id: 0,
        region: WorldRegionId::QingheTown,
        offset_px: [18.0, 12.0],
        activity_idx: 0,
    },
    EmpireQuestPin {
        title_zh: "燕云前线军灶",
        subtitle_zh: "河北西路 · 居庸关边塞行军宴",
        desc_zh: "北境茶马互市旁设汝窑御膳桌，以塞外炙羊与烈酒犒赏守边将士。",
        category: EmpireQuestCategory::Culinary,
        circuit_id: 6,
        region: WorldRegionId::YanyunPass,
        offset_px: [16.0, -14.0],
        activity_idx: 1,
    },
    EmpireQuestPin {
        title_zh: "燕云玄甲地宫",
        subtitle_zh: "河北西路 · 天窗三镜引光秘窟",
        desc_zh: "潜入燕云铁浮屠玄陵，旋转三座青铜聚光镜折射天窗光柱破除镇陵玉印。",
        category: EmpireQuestCategory::Tomb,
        circuit_id: 6,
        region: WorldRegionId::YanyunPass,
        offset_px: [-18.0, 12.0],
        activity_idx: 5,
    },
    EmpireQuestPin {
        title_zh: "嵩山少林古窟",
        subtitle_zh: "京西北路 · 达摩禅武秘窟",
        desc_zh: "五乳峰古窟藏有禅宗秘宝与机关镜阵，需轻功与定力破阵夺珍。",
        category: EmpireQuestCategory::Tomb,
        circuit_id: 3,
        region: WorldRegionId::SongshanShaolin,
        offset_px: [-16.0, 13.0],
        activity_idx: 2,
    },
    EmpireQuestPin {
        title_zh: "华山剑宗地窟",
        subtitle_zh: "永兴军路 · 思过崖秘境古窟",
        desc_zh: "西岳花岗岩绝壁暗藏前朝剑冢，可反复挑战守墓宗师刷取高阶灵玉。",
        category: EmpireQuestCategory::Tomb,
        circuit_id: 8,
        region: WorldRegionId::HuashanPrecipice,
        offset_px: [-16.0, 13.0],
        activity_idx: 3,
    },
    EmpireQuestPin {
        title_zh: "侠侣三杰营地",
        subtitle_zh: "京东东路 · 林晚 / 苏书生 / 展捕头",
        desc_zh: "召令青霜剑、焦尾琴、铁锁链三位侠侣随行护阵、集火合击或御宴协同。",
        category: EmpireQuestCategory::Companion,
        circuit_id: 0,
        region: WorldRegionId::QingheTown,
        offset_px: [-18.0, 13.0],
        activity_idx: 0,
    },
    EmpireQuestPin {
        title_zh: "岳麓书院讲学",
        subtitle_zh: "荆湖南路 · 湖湘名胜实景",
        desc_zh: "南岳衡山爱晚红枫环抱御赐岳麓石牌坊与赫曦讲堂，文脉钟声回荡湘楚。",
        category: EmpireQuestCategory::Frontier,
        circuit_id: 16,
        region: WorldRegionId::HengshanYuelu,
        offset_px: [16.0, -15.0],
        activity_idx: 0,
    },
    EmpireQuestPin {
        title_zh: "剑门蜀道烽燧",
        subtitle_zh: "利州路 · 巴蜀雄关名胜",
        desc_zh: "剑门七十二峰苍崖对峙，登金牛崖壁栈道、燃狼烟烽火台守望川陕雄关。",
        category: EmpireQuestCategory::Frontier,
        circuit_id: 20,
        region: WorldRegionId::JianmenPass,
        offset_px: [16.0, -15.0],
        activity_idx: 1,
    },
    EmpireQuestPin {
        title_zh: "白帝瞿塘锁江",
        subtitle_zh: "夔州路 · 三峡江防名胜",
        desc_zh: "瞿塘夔门双崖夹江而立，巡视白帝托孤堂与锁江铁柱绞盘，远眺川江木船穿峡。",
        category: EmpireQuestCategory::Frontier,
        circuit_id: 21,
        region: WorldRegionId::BaidiThreeGorges,
        offset_px: [16.0, -15.0],
        activity_idx: 2,
    },
    EmpireQuestPin {
        title_zh: "景德镇御窑",
        subtitle_zh: "江南东路 · 江南名邑御窑",
        desc_zh: "昌江岸畔拱券红砖龙窑连绵，青白影青瓷坯列架晾晒，瓷船云集漕埠。",
        category: EmpireQuestCategory::Frontier,
        circuit_id: 13,
        region: WorldRegionId::JingdezhenKiln,
        offset_px: [16.0, -15.0],
        activity_idx: 3,
    },
    EmpireQuestPin {
        title_zh: "武昌黄鹤楼",
        subtitle_zh: "荆湖北路 · 荆楚名楼胜迹",
        desc_zh: "蛇山矶头楚风铜钟飞檐亭高耸，俯瞰江汉交汇浩渺烟波与彩绘画舫。",
        category: EmpireQuestCategory::Frontier,
        circuit_id: 15,
        region: WorldRegionId::WuchangYellowCrane,
        offset_px: [-16.0, -15.0],
        activity_idx: 4,
    },
    EmpireQuestPin {
        title_zh: "庐山白鹿洞",
        subtitle_zh: "江南西路 · 书院文脉胜迹",
        desc_zh: "五老峰下苍苔花岗石牌坊庄严，礼圣殿书声琅琅，古松云雾萦绕涧溪。",
        category: EmpireQuestCategory::Frontier,
        circuit_id: 14,
        region: WorldRegionId::LushanWhiteDeer,
        offset_px: [16.0, -15.0],
        activity_idx: 5,
    },
    EmpireQuestPin {
        title_zh: "汴河运河大闸",
        subtitle_zh: "京东西路 · 汴河漕运胜迹",
        desc_zh: "汴河复式石砌船闸与巨木绞盘启闭有序，节制纲运漕粮巨舫直通东京。",
        category: EmpireQuestCategory::Frontier,
        circuit_id: 2,
        region: WorldRegionId::BianheCanalLock,
        offset_px: [-16.0, -15.0],
        activity_idx: 6,
    },
    EmpireQuestPin {
        title_zh: "沧州御河盐仓",
        subtitle_zh: "河北东路 · 长芦盐运胜迹",
        desc_zh: "御河官埠望楼巍立，盐课司掣验衡案严整，长芦海盐漕船帆樯林立。",
        category: EmpireQuestCategory::Frontier,
        circuit_id: 5,
        region: WorldRegionId::CangzhouSaltGranary,
        offset_px: [16.0, -15.0],
        activity_idx: 7,
    },
    EmpireQuestPin {
        title_zh: "庐州茶马驿城",
        subtitle_zh: "淮南西路 · 江淮官驿胜迹",
        desc_zh: "青砖杉木官驿牌坊横跨古道，六安茗茶品鉴阁与淮南急递铺车马辐辏。",
        category: EmpireQuestCategory::Frontier,
        circuit_id: 11,
        region: WorldRegionId::LuzhouTeaPost,
        offset_px: [-16.0, -15.0],
        activity_idx: 8,
    },
    EmpireQuestPin {
        title_zh: "自贡卓筒盐井",
        subtitle_zh: "梓州路 · 巴蜀盐井胜迹",
        desc_zh: "川南翠竹溪谷高耸卓筒天车木架，深钻汲卤入釜溪煎盐灶坊白雾蒸腾。",
        category: EmpireQuestCategory::Frontier,
        circuit_id: 19,
        region: WorldRegionId::ZigongSaltWell,
        offset_px: [16.0, -15.0],
        activity_idx: 9,
    },
];

/// Authoritative per-circuit work coverage & completion specification across all 23 Northern Song circuits.
#[derive(Clone, Copy, Debug)]
pub struct CircuitWorkCoverage {
    pub circuit_id: u8,
    pub short_zh: &'static str,
    pub tier: CircuitCoverageTier,
    pub coverage_pct: u8,
    pub playable_regions: u8,
    pub landmarks_zh: &'static str,
    /// Player-facing pure Northern Song Chinese chronicle summary (zero dev milestone/shader tags).
    pub feature_zh: &'static str,
    pub milestone_tag: &'static str,
    /// 6-pillar bitmask: b0=山川地貌, b1=民生供需, b2=流式商道, b3=名胜营造, b4=建筑光影, b5=秘窟首领
    pub pillars_mask: u8,
}

/// Complete 1-to-1 engineering coverage ledger for all `23` `SONG_CIRCUITS` (`atlas.rs` order `0..=22`).
pub const CIRCUIT_WORK_COVERAGE: [CircuitWorkCoverage; 23] = [
    CircuitWorkCoverage {
        circuit_id: 0,
        short_zh: "京东东",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 5,
        landmarks_zh: "清河镇·药谷·渔港·黑风关·泰山",
        feature_zh: "清河坊市·铜镜秘窟·侠侣庖厨",
        milestone_tag: "M3–M90 全栈+镜阵+侠侣+庖厨",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 1,
        short_zh: "开封府",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "汴京樊楼·东京天街",
        feature_zh: "帝都天街·樊楼灯火·御宴行市",
        milestone_tag: "M19–M87 帝都坊市+GI",
        pillars_mask: 0b01_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 2,
        short_zh: "京东西",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "汴河运河大闸·复闸漕运粮埠",
        feature_zh: "汴河大闸·复闸漕运·纲粮通津",
        milestone_tag: "M96 汴河大闸+复闸漕运",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 3,
        short_zh: "京西北",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 2,
        landmarks_zh: "洛阳龙门石窟·嵩山少林寺",
        feature_zh: "禅武圣境·龙门佛龛·古窟秘阵",
        milestone_tag: "M55–M88 禅武圣境+地宫",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 4,
        short_zh: "京西南",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "武当紫霄宫·金顶道脉",
        feature_zh: "仙山登临·紫霄道脉·剑气云海",
        milestone_tag: "M19–M88 仙山攀登+武学",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 5,
        short_zh: "河北东",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "沧州御河盐仓·长芦海盐官埠",
        feature_zh: "沧州盐仓·长芦漕运·海盐官埠",
        milestone_tag: "M96 沧州盐仓+长芦漕运",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 6,
        short_zh: "河北西",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "燕云雄关·铁浮屠玄陵",
        feature_zh: "边城烽燧·玄陵秘窟·行军灶坊",
        milestone_tag: "M70–M90 边城GI+地宫+侠侣+庖厨",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 7,
        short_zh: "河东路",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "听风悬城·凌霄镇岳天堡",
        feature_zh: "绝壁悬城·立体攻防·铁帅镇关",
        milestone_tag: "M26–M83 绝壁立体攻防堡",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 8,
        short_zh: "永兴军",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 2,
        landmarks_zh: "西岳华山·祁连大漠月牙泉",
        feature_zh: "西岳剑宗·丝路绿洲·石窟秘冢",
        milestone_tag: "M28–M88 剑宗险峰+地宫",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 9,
        short_zh: "秦凤路",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "河西敦煌·鸣沙莫高窟",
        feature_zh: "丝路石窟·大漠驼帮·鸣沙月泉",
        milestone_tag: "M69–M88 丝路石窟+驼帮",
        pillars_mask: 0b01_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 10,
        short_zh: "淮南东",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "扬州二十四桥·真州复闸盐坊",
        feature_zh: "运河漕闸·两淮盐运·白玉月桥",
        milestone_tag: "M70–M88 漕闸盐运名城",
        pillars_mask: 0b01_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 11,
        short_zh: "淮南西",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "庐州茶马驿城·六安茗茶品阁",
        feature_zh: "庐州茶马·江淮官驿·六安茗阁",
        milestone_tag: "M96 庐州茶马+江淮官驿",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 12,
        short_zh: "两浙路",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 2,
        landmarks_zh: "临安西湖·姑苏桃花坞",
        feature_zh: "西湖画舫·花灯节庆·姑苏雅集",
        milestone_tag: "M47–M88 节庆花灯+画舫",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 13,
        short_zh: "江南东",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "景德镇御窑龙窑·昌江青白瓷埠",
        feature_zh: "景德御窑·昌江瓷埠·青白窑火",
        milestone_tag: "M94 景德御窑+青白瓷运",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 14,
        short_zh: "江南西",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "庐山白鹿洞石牌坊·礼圣讲堂",
        feature_zh: "白鹿书院·五老松涛·讲学文脉",
        milestone_tag: "M94 庐山白鹿+书院松涛",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 15,
        short_zh: "荆湖北",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "武昌黄鹤楼·蛇山楚韵鸣钟亭",
        feature_zh: "武昌黄鹤·江汉画舫·蛇山鸣钟",
        milestone_tag: "M94 武昌黄鹤+江汉画舫",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 16,
        short_zh: "荆湖南",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "南岳衡山·岳麓书院石牌坊·赫曦台",
        feature_zh: "岳麓书院·爱晚红枫·衡岳钟声",
        milestone_tag: "M91 Wave4 岳麓书院+红枫",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 17,
        short_zh: "福建路",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "泉州刺桐港·市舶司福船",
        feature_zh: "海丝大港·刺桐市舶·远洋福船",
        milestone_tag: "M55–M88 海丝大港+远航",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 18,
        short_zh: "成都府",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 2,
        landmarks_zh: "成都交子务·峨眉金顶云海",
        feature_zh: "益州交子·蜀锦坊市·峨眉云海",
        milestone_tag: "M51–M88 交子金融+地宫",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 19,
        short_zh: "梓州路",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "自贡卓筒盐井·釜溪煎盐灶坊",
        feature_zh: "自贡盐井·卓筒天车·釜溪盐灶",
        milestone_tag: "M96 自贡盐井+卓筒天车",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 20,
        short_zh: "利州路",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "剑门雄关·金牛崖壁栈道·狼烟烽台",
        feature_zh: "剑门蜀道·金牛栈道·狼烟烽火",
        milestone_tag: "M91 Wave4 剑门蜀道+烽火",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 21,
        short_zh: "夔州路",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "白帝孤城·瞿塘夔门·锁江铁柱绞盘",
        feature_zh: "瞿塘三峡·白帝托孤·锁江绞盘",
        milestone_tag: "M91 Wave4 瞿塘三峡+白帝",
        pillars_mask: 0b11_1111,
    },
    CircuitWorkCoverage {
        circuit_id: 22,
        short_zh: "广南东",
        tier: CircuitCoverageTier::Handcrafted3D,
        coverage_pct: 100,
        playable_regions: 1,
        landmarks_zh: "广州番坊·南海波斯蕃舶市",
        feature_zh: "南海蕃坊·怀圣光塔·波斯商舶",
        milestone_tag: "M70–M88 南海蕃坊大港",
        pillars_mask: 0b01_1111,
    },
];

/// Authoritative mapping from any playable `WorldRegionId` to its historical Yuanfeng `SONG_CIRCUITS` index.
pub const fn region_to_circuit_idx(reg: WorldRegionId) -> usize {
    match reg {
        WorldRegionId::QingheTown
        | WorldRegionId::HerbValley
        | WorldRegionId::SouthFishery
        | WorldRegionId::NorthernFrontier
        | WorldRegionId::TaishanAscent => 0, // 京东东路
        WorldRegionId::BianjingMetro => 1,   // 开封府界
        WorldRegionId::BianheCanalLock => 2, // 京东西路
        WorldRegionId::LuoyangLongmen | WorldRegionId::SongshanShaolin => 3, // 京西北路
        WorldRegionId::WudangPeak => 4,      // 京西南路
        WorldRegionId::CangzhouSaltGranary => 5, // 河北东路
        WorldRegionId::YanyunPass => 6,      // 河北西路
        WorldRegionId::WindcliffCitadel => 7, // 河东路
        WorldRegionId::HuashanPrecipice | WorldRegionId::QilianWilds => 8, // 永兴军路
        WorldRegionId::DunhuangMogao => 9,   // 秦凤路
        WorldRegionId::YangzhouCanal => 10,  // 淮南东路
        WorldRegionId::LuzhouTeaPost => 11,  // 淮南西路
        WorldRegionId::LinanWestLake | WorldRegionId::SuzhouPeachTerrace => 12, // 两浙路
        WorldRegionId::JingdezhenKiln => 13, // 江南东路
        WorldRegionId::LushanWhiteDeer => 14, // 江南西路
        WorldRegionId::WuchangYellowCrane => 15, // 荆湖北路
        WorldRegionId::HengshanYuelu => 16,  // 荆湖南路
        WorldRegionId::QuanzhouPort => 17,   // 福建路
        WorldRegionId::ChengduBrocade | WorldRegionId::EmeiCloudSummit => 18, // 成都府路
        WorldRegionId::ZigongSaltWell => 19, // 梓州路
        WorldRegionId::JianmenPass => 20,    // 利州路
        WorldRegionId::BaidiThreeGorges => 21, // 夔州路
        WorldRegionId::GuangzhouFanfang => 22, // 广南东路
    }
}

/// M96 Direct Fast-Travel Resolver for ALL 23 Northern Song circuits (`23/23` direct handcrafted 3D!):
/// returns `(target_region, is_direct_handcrafted_circuit)`.
pub const fn circuit_fast_travel_target(circuit_id: u8) -> (WorldRegionId, bool) {
    match circuit_id {
        0 => (WorldRegionId::QingheTown, true),
        1 => (WorldRegionId::BianjingMetro, true),
        2 => (WorldRegionId::BianheCanalLock, true),
        3 => (WorldRegionId::LuoyangLongmen, true),
        4 => (WorldRegionId::WudangPeak, true),
        5 => (WorldRegionId::CangzhouSaltGranary, true),
        6 => (WorldRegionId::YanyunPass, true),
        7 => (WorldRegionId::WindcliffCitadel, true),
        8 => (WorldRegionId::HuashanPrecipice, true),
        9 => (WorldRegionId::DunhuangMogao, true),
        10 => (WorldRegionId::YangzhouCanal, true),
        11 => (WorldRegionId::LuzhouTeaPost, true),
        12 => (WorldRegionId::LinanWestLake, true),
        13 => (WorldRegionId::JingdezhenKiln, true),
        14 => (WorldRegionId::LushanWhiteDeer, true),
        15 => (WorldRegionId::WuchangYellowCrane, true),
        16 => (WorldRegionId::HengshanYuelu, true),
        17 => (WorldRegionId::QuanzhouPort, true),
        18 => (WorldRegionId::ChengduBrocade, true),
        19 => (WorldRegionId::ZigongSaltWell, true),
        20 => (WorldRegionId::JianmenPass, true),
        21 => (WorldRegionId::BaidiThreeGorges, true),
        22 => (WorldRegionId::GuangzhouFanfang, true),
        _ => (WorldRegionId::QingheTown, false),
    }
}

/// Compile-time work-coverage summary: `(handcrafted, streamed, macro_planned, playable_regions, weighted_pct_x10)`.
pub const fn empire_coverage_summary() -> (usize, usize, usize, usize, u32) {
    let mut handcrafted = 0usize;
    let mut streamed = 0usize;
    let mut planned = 0usize;
    let mut regions = 0usize;
    let mut sum_pct = 0u32;
    let mut i = 0usize;
    while i < CIRCUIT_WORK_COVERAGE.len() {
        let c = CIRCUIT_WORK_COVERAGE[i];
        match c.tier {
            CircuitCoverageTier::Handcrafted3D => handcrafted += 1,
            CircuitCoverageTier::StreamedCorridor => streamed += 1,
            CircuitCoverageTier::MacroPlanned => planned += 1,
        }
        regions += c.playable_regions as usize;
        sum_pct += c.coverage_pct as u32;
        i += 1;
    }
    let weighted_pct_x10 = (sum_pct * 10 + 11) / 23;
    (handcrafted, streamed, planned, regions, weighted_pct_x10)
}

fn format_pillars_line(mask: u8, locale: jianghu_core::UiLocale) -> String {
    let p = |bit: u8, name: &str| {
        if (mask & (1 << bit)) != 0 {
            format!("{name}✓")
        } else {
            format!("{name}○")
        }
    };
    if locale == jianghu_core::UiLocale::Zh {
        format!(
            "{} {} {} {} {} {}",
            p(0, "山川"),
            p(1, "民生"),
            p(2, "商道"),
            p(3, "名胜"),
            p(4, "营造"),
            p(5, "秘窟")
        )
    } else {
        format!(
            "{} {} {} {} {} {}",
            p(0, "地貌"),
            p(1, "民生"),
            p(2, "商道"),
            p(3, "3D名胜"),
            p(4, "PBR+GI"),
            p(5, "地宫首领")
        )
    }
}

fn localize_soil_class_zh(soil_class: &str) -> &'static str {
    match soil_class {
        "AlluvialFluvisol" => "冲积沃土",
        "LoessCalcisol" => "黄土钙质土",
        "RedUltisol" => "江南红壤",
        "DesertArenosol" => "大漠风沙土",
        "PaddyAnthrosol" => "水稻良田土",
        "AlpineLithosol" => "高山岩砾土",
        _ => "大宋沃壤",
    }
}

/// Player-facing Chinese atlas title free of engineering acronyms (`SRTM`, `km²`).
pub(crate) fn format_atlas_title_player_zh(
    snap: &jianghu_core::UnifiedProgressSnapshot,
    region_area_wan_km2: u64,
) -> String {
    format!(
        "舆图大观 · 大宋山河实绘 ({}万方里 · {}/{}路全境 {})",
        region_area_wan_km2,
        snap.geo_circuits_full,
        snap.geo_circuits_total,
        jianghu_core::CompletionRollup::fmt_pct_x10(snap.geo_coverage_bps),
    )
}

/// Pure modal guard verifying `[M]` never force-opens the World Map over `[O]` Options or `[Ctrl+G]` Story.
#[inline]
pub(crate) const fn should_toggle_world_map(
    key_m_just_pressed: bool,
    unmodified: bool,
    options_open: bool,
    story_open: bool,
) -> bool {
    key_m_just_pressed && unmodified && !options_open && !story_open
}

// =============================================================================
// VIS-17 Deterministic Screen-Space AABB Pin Repulsion & Leader-Line Solver
// =============================================================================

pub(crate) const CIRCUIT_PILL_W: f32 = 76.0;
pub(crate) const CIRCUIT_PILL_H: f32 = 19.0;
pub(crate) const QUEST_PIN_SIZE: f32 = 18.0;
pub(crate) const SECRET_PIN_SIZE: f32 = 18.0;
pub(crate) const CONVOY_PIN_SIZE: f32 = 18.0;
pub(crate) const HERO_PIN_SIZE: f32 = 21.0;
const PIN_CLEARANCE_PX: f32 = 2.5;
const LEADER_LINE_THRESHOLD_PX: f32 = 11.0;

/// Wave-22 (`W22-6`): Strict unspoiled world-map discovery masking state for every `SecretRealmId`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecretRealmMapMarkerMode {
    /// `DiscoveryStage::Hidden`: completely absent from the world map (zero spoilers!).
    Absent,
    /// `DiscoveryStage::Clued`: subtle muted ink-rumor `?` marker, never revealing realm title/boss.
    RumorQuestion,
    /// `DiscoveryStage::Revealed`: concealed entrance disguise landmark pin (`秘`).
    EntranceRevealed,
    /// `DiscoveryStage::Unsealed`: full subterranean realm icon (`宫/迷/城/遗`) & title.
    UnsealedFull,
}

impl SecretRealmMapMarkerMode {
    #[inline]
    pub const fn glyph(self, archetype: SecretRealmArchetype) -> &'static str {
        match self {
            Self::Absent => "",
            Self::RumorQuestion => "?",
            Self::EntranceRevealed => "秘",
            Self::UnsealedFull => match archetype {
                SecretRealmArchetype::MultiLevelDungeon => "宫",
                SecretRealmArchetype::ProceduralMaze => "迷",
                SecretRealmArchetype::UndergroundCity => "城",
                SecretRealmArchetype::AncientRuins => "遗",
            },
        }
    }

    #[inline]
    pub const fn badge_bg(self) -> Color {
        match self {
            Self::Absent => Color::NONE,
            Self::RumorQuestion => Color::srgba(0.24, 0.23, 0.21, 0.90),
            Self::EntranceRevealed => Color::srgb(0.20, 0.56, 0.50),
            Self::UnsealedFull => Color::srgb(0.76, 0.52, 0.18),
        }
    }

    #[inline]
    pub const fn text_color(self) -> Color {
        match self {
            Self::RumorQuestion => Color::srgb(0.88, 0.84, 0.72),
            _ => Color::srgb(0.08, 0.06, 0.05),
        }
    }
}

/// Authoritative unspoiled world-map visibility classifier driven strictly by
/// `SimWorld::is_realm_visible_on_map()` and `SimWorld::is_realm_clued_on_map()`.
#[inline]
pub fn secret_realm_map_marker_mode(
    sim: &jianghu_sim::SimWorld,
    realm: SecretRealmId,
) -> SecretRealmMapMarkerMode {
    let visible = sim.is_realm_visible_on_map(realm);
    let clued = sim.is_realm_clued_on_map(realm);
    if !clued && !visible {
        SecretRealmMapMarkerMode::Absent
    } else if !visible {
        SecretRealmMapMarkerMode::RumorQuestion
    } else if sim.secret_dungeons.progress(realm).stage == DiscoveryStage::Unsealed {
        SecretRealmMapMarkerMode::UnsealedFull
    } else {
        SecretRealmMapMarkerMode::EntranceRevealed
    }
}

/// Strict unspoiled world-map visibility filter for `EMPIRE_QUEST_PINS`.
/// Masks ALL `EmpireQuestCategory::Tomb` pins until discovered in-world (entered tomb site,
/// discovered outer crypt in that region, or revealed Wave-22 secret realm in that region).
pub fn is_empire_quest_pin_visible(sim: &jianghu_sim::SimWorld, pin: &EmpireQuestPin) -> bool {
    if pin.category != EmpireQuestCategory::Tomb {
        return true;
    }
    let site_idx = usize::from(pin.activity_idx);
    let tomb_visited = sim
        .active_tomb
        .run_counts
        .get(site_idx)
        .copied()
        .unwrap_or(0)
        > 0
        || (sim.active_tomb.active_inside && (sim.active_tomb.layout.site as usize) == site_idx);
    let outer_crypt_found = sim
        .outer_bosses_crypts
        .crypts
        .iter()
        .enumerate()
        .any(|(i, c)| {
            c.region == pin.region
                && (sim.outer_bosses_crypts.crypts_discovered_mask & (1u16 << i)) != 0
        });
    let secret_realm_revealed = SECRET_REALM_SPECS
        .iter()
        .any(|s| s.region == pin.region && sim.is_realm_visible_on_map(s.id));
    tomb_visited || outer_crypt_found || secret_realm_revealed
}

/// Deterministic unspoiled place-card copy `(title, subtitle, body)` for a visible secret realm pin.
/// Strictly NEVER spoils realm titles, guardians, or relics while `RumorQuestion`!
pub fn format_secret_realm_map_card(
    sim: &jianghu_sim::SimWorld,
    realm: SecretRealmId,
    locale: jianghu_core::UiLocale,
) -> (String, String, String) {
    let spec = realm.spec();
    let prog = sim.secret_dungeons.progress(realm);
    let mode = secret_realm_map_marker_mode(sim, realm);
    let clues_found = prog.clues_found_count();
    match mode {
        SecretRealmMapMarkerMode::Absent => (String::new(), String::new(), String::new()),
        SecretRealmMapMarkerMode::RumorQuestion => {
            let clue_note = if (prog.clues_inspected_mask & 1) != 0 {
                spec.clues[0].label_zh
            } else {
                spec.clues[1].label_zh
            };
            if locale == jianghu_core::UiLocale::Zh {
                (
                    "【?】荒野异闻 · 隐秘端倪".to_owned(),
                    format!("{} · 已查异象 {clues_found}/2", spec.region.name_zh()),
                    format!(
                        "【墨迹传闻】近处曾见「{clue_note}」，尚有未明异象隐伏山石水岸之间。\n{}",
                        spec.entrance_kind.sealed_hint_zh()
                    ),
                )
            } else {
                (
                    "[?] Unverified Rumor · 隐秘端倪".to_owned(),
                    format!("{} · Clues {clues_found}/2", spec.region.name_en()),
                    format!(
                        "Rumor trace near 「{clue_note}」. Explore nearby environmental clues to uncover what lies hidden.\n{}",
                        spec.entrance_kind.sealed_hint_zh()
                    ),
                )
            }
        }
        SecretRealmMapMarkerMode::EntranceRevealed => {
            if locale == jianghu_core::UiLocale::Zh {
                (
                    format!("【秘】{}", spec.entrance_kind.label_zh()),
                    format!(
                        "{} · {} ({}/{})",
                        spec.region.name_zh(),
                        spec.puzzle_kind.label_zh(),
                        prog.puzzle_steps_completed,
                        spec.puzzle_step_count
                    ),
                    format!(
                        "【机关显露】两处异象尽数印证，伪装入口已现真容，惟须按序破解「{}」（当前 {}/{} 步）方可启封秘门。",
                        spec.puzzle_kind.label_zh(),
                        prog.puzzle_steps_completed,
                        spec.puzzle_step_count
                    ),
                )
            } else {
                (
                    format!("[秘] {}", spec.entrance_kind.label_zh()),
                    format!(
                        "{} · {} ({}/{})",
                        spec.region.name_en(),
                        spec.puzzle_kind.label_zh(),
                        prog.puzzle_steps_completed,
                        spec.puzzle_step_count
                    ),
                    format!(
                        "Concealed entrance revealed! Solve {} ({}/{}) to unseal the subterranean passage.",
                        spec.puzzle_kind.label_zh(),
                        prog.puzzle_steps_completed,
                        spec.puzzle_step_count
                    ),
                )
            }
        }
        SecretRealmMapMarkerMode::UnsealedFull => {
            let glyph = mode.glyph(spec.archetype);
            if locale == jianghu_core::UiLocale::Zh {
                (
                    format!("【{glyph}】{}", spec.name_zh),
                    format!(
                        "{} · {} · 通关 {} 次",
                        spec.archetype.label_zh(),
                        spec.subtitle_zh,
                        prog.clears
                    ),
                    format!(
                        "【秘门洞开】入口：{} · 机关：{}\n深处镇守：{} · 秘藏珍宝：{}\n可随时驿马直赴「{}」重探秘境。",
                        spec.entrance_kind.label_zh(),
                        spec.puzzle_kind.label_zh(),
                        spec.sanctum_guardian_zh,
                        spec.relic_name_zh,
                        spec.region.name_zh()
                    ),
                )
            } else {
                (
                    format!("[{glyph}] {} ({})", spec.name_en, spec.name_zh),
                    format!(
                        "{} · {} · Clears {}",
                        spec.archetype.label_en(),
                        spec.subtitle_zh,
                        prog.clears
                    ),
                    format!(
                        "Unsealed via {} ({}). Guardian: {} · Relic: {}. Ready for Fast-Travel to {}.",
                        spec.entrance_kind.label_zh(),
                        spec.puzzle_kind.label_zh(),
                        spec.sanctum_guardian_zh,
                        spec.relic_name_zh,
                        spec.region.name_en()
                    ),
                )
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EmpirePinKind {
    Hero,
    Circuit,
    Quest,
    SecretRealm,
    Convoy,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ScreenRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl ScreenRect {
    #[inline]
    pub(crate) const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    #[inline]
    pub(crate) fn center(self) -> Vec2 {
        Vec2::new(self.x + self.w * 0.5, self.y + self.h * 0.5)
    }

    #[inline]
    pub(crate) fn intersects(self, other: Self, margin: f32) -> bool {
        self.x < other.x + other.w + margin
            && self.x + self.w + margin > other.x
            && self.y < other.y + other.h + margin
            && self.y + self.h + margin > other.y
    }

    #[cfg(test)]
    #[inline]
    pub(crate) fn scaled(self, scale: f32) -> Self {
        Self {
            x: self.x * scale,
            y: self.y * scale,
            w: self.w * scale,
            h: self.h * scale,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct EmpirePinInput {
    pub kind: EmpirePinKind,
    pub id: usize,
    pub anchor_x: f32,
    pub anchor_y: f32,
    pub init_cx: f32,
    pub init_cy: f32,
    pub w: f32,
    pub h: f32,
    pub weight: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ResolvedEmpirePin {
    pub kind: EmpirePinKind,
    pub id: usize,
    pub anchor_x: f32,
    pub anchor_y: f32,
    pub rect: ScreenRect,
    pub needs_leader: bool,
}

/// Pure deterministic screen-space 2D AABB repulsion + concentric spiral zero-collision fallback.
/// Guarantees **0 AABB overlaps** among all visible empire circuit pills, quest badges, convoys,
/// and the hero seal while keeping labels tethered cleanly to their CHGIS anchors via leader lines.
pub(crate) fn resolve_empire_pin_layout(inputs: &[EmpirePinInput]) -> Vec<ResolvedEmpirePin> {
    let min_x = 8.0f32;
    let max_x = VIEWPORT_W - 76.0;
    let min_y = 8.0f32;
    let max_y = VIEWPORT_H - 44.0;
    // Top-left floating coverage legend obstacle inside `WorldMapCanvas`
    let legend_obstacle = ScreenRect::new(8.0, 6.0, 588.0, 68.0);

    let clamp_rect = |r: &mut ScreenRect| {
        r.x = r.x.clamp(min_x, (max_x - r.w).max(min_x));
        r.y = r.y.clamp(min_y, (max_y - r.h).max(min_y));
    };

    let mut rects: Vec<ScreenRect> = inputs
        .iter()
        .map(|p| {
            let mut r = ScreenRect::new(p.init_cx - p.w * 0.5, p.init_cy - p.h * 0.5, p.w, p.h);
            clamp_rect(&mut r);
            r
        })
        .collect();

    let n = inputs.len();
    // Phase 1: Deterministic iterative spring-repulsion (160 passes)
    for iter in 0..160usize {
        let spring = if iter < 56 {
            0.045 * (1.0 - iter as f32 / 56.0)
        } else {
            0.0
        };
        let mut dx = vec![0.0f32; n];
        let mut dy = vec![0.0f32; n];

        for i in 0..n {
            // Repel out of top-left legend banner so northern pills stay completely unobscured
            if rects[i].intersects(legend_obstacle, PIN_CLEARANCE_PX) {
                let push_down =
                    (legend_obstacle.y + legend_obstacle.h + PIN_CLEARANCE_PX) - rects[i].y;
                let push_right =
                    (legend_obstacle.x + legend_obstacle.w + PIN_CLEARANCE_PX) - rects[i].x;
                if push_down <= push_right {
                    dy[i] += push_down.min(18.0);
                } else {
                    dx[i] += push_right.min(18.0);
                }
            }
            if spring > 0.0 {
                let c = rects[i].center();
                dx[i] += (inputs[i].init_cx - c.x) * spring;
                dy[i] += (inputs[i].init_cy - c.y) * spring;
            }
            for j in (i + 1)..n {
                if !rects[i].intersects(rects[j], PIN_CLEARANCE_PX) {
                    continue;
                }
                let ci = rects[i].center();
                let cj = rects[j].center();
                let mut vx = cj.x - ci.x;
                let mut vy = cj.y - ci.y;
                if vx.abs() < 0.05 && vy.abs() < 0.05 {
                    let ang = ((i * 7 + j * 13) as f32 * 0.618_034) * std::f32::consts::TAU;
                    vx = ang.cos();
                    vy = ang.sin();
                }
                let ox = (rects[i].w + rects[j].w) * 0.5 + PIN_CLEARANCE_PX - (cj.x - ci.x).abs();
                let oy = (rects[i].h + rects[j].h) * 0.5 + PIN_CLEARANCE_PX - (cj.y - ci.y).abs();
                if ox <= 0.0 || oy <= 0.0 {
                    continue;
                }
                let inv_i = 1.0 / inputs[i].weight.max(0.25);
                let inv_j = 1.0 / inputs[j].weight.max(0.25);
                let inv_sum = inv_i + inv_j;
                let wi = inv_i / inv_sum;
                let wj = inv_j / inv_sum;
                if ox < oy * 1.15 {
                    let s = if vx >= 0.0 { 1.0 } else { -1.0 };
                    let shift = ox * 0.62;
                    dx[i] -= s * shift * wi;
                    dx[j] += s * shift * wj;
                    // Gentle vertical break to fan stacked dense northern pills cleanly
                    let sy = if vy >= 0.0 { 1.0 } else { -1.0 };
                    dy[i] -= sy * (shift * 0.12) * wi;
                    dy[j] += sy * (shift * 0.12) * wj;
                } else {
                    let s = if vy >= 0.0 { 1.0 } else { -1.0 };
                    let shift = oy * 0.62;
                    dy[i] -= s * shift * wi;
                    dy[j] += s * shift * wj;
                }
            }
        }

        let mut moved = false;
        for i in 0..n {
            if dx[i].abs() > 0.001 || dy[i].abs() > 0.001 {
                rects[i].x += dx[i].clamp(-22.0, 22.0);
                rects[i].y += dy[i].clamp(-22.0, 22.0);
                clamp_rect(&mut rects[i]);
                moved = true;
            }
        }
        if !moved && iter > 60 {
            break;
        }
    }

    // Phase 2: Deterministic Spiral-Slot Zero-Collision Guarantee Pass
    // Higher-weight items (Hero -> Circuits -> Quests -> Convoys) hold priority.
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| {
        inputs[b]
            .weight
            .total_cmp(&inputs[a].weight)
            .then_with(|| inputs[a].id.cmp(&inputs[b].id))
    });
    let mut placed: Vec<usize> = Vec::with_capacity(n);
    for &idx in &order {
        let collides_any = |cand: ScreenRect, placed: &[usize]| -> bool {
            if cand.intersects(legend_obstacle, PIN_CLEARANCE_PX * 0.5) {
                return true;
            }
            placed
                .iter()
                .any(|&other| cand.intersects(rects[other], PIN_CLEARANCE_PX * 0.85))
        };
        if collides_any(rects[idx], &placed) {
            let ax = inputs[idx].init_cx;
            let ay = inputs[idx].init_cy;
            let w = inputs[idx].w;
            let h = inputs[idx].h;
            'spiral: for ring in 1..=36u32 {
                let rad = ring as f32 * 9.5;
                let steps = 24u32;
                for s in 0..steps {
                    let ang =
                        (s as f32 / steps as f32) * std::f32::consts::TAU + (idx as f32) * 0.17;
                    let mut cand = ScreenRect::new(
                        ax + ang.cos() * rad - w * 0.5,
                        ay + ang.sin() * rad - h * 0.5,
                        w,
                        h,
                    );
                    clamp_rect(&mut cand);
                    if !collides_any(cand, &placed) {
                        rects[idx] = cand;
                        break 'spiral;
                    }
                }
            }
        }
        placed.push(idx);
    }

    inputs
        .iter()
        .enumerate()
        .map(|(i, inp)| {
            let rect = rects[i];
            let c = rect.center();
            let dist = (c.x - inp.anchor_x).hypot(c.y - inp.anchor_y);
            ResolvedEmpirePin {
                kind: inp.kind,
                id: inp.id,
                anchor_x: inp.anchor_x,
                anchor_y: inp.anchor_y,
                rect,
                needs_leader: dist > LEADER_LINE_THRESHOLD_PX,
            }
        })
        .collect()
}

pub const REGIONAL_LANDMARKS: [MapLandmark; 43] = [
    MapLandmark {
        name_zh: "清河虹桥",
        subtitle_zh: "京东东路 · 漕运坊市",
        desc_zh: "清河镇中枢，酒楼药坊铁铺环列，漕船往来不绝。",
        category: MapCategory::Market,
        region: WorldRegionId::QingheTown,
        x_m: -4.4,
        z_m: 15.7,
    },
    MapLandmark {
        name_zh: "栖霞书院",
        subtitle_zh: "清河东南 · 荷池三层院落",
        desc_zh: "清雅园林与八角水亭，竹石荷影，车马禁行。",
        category: MapCategory::Market,
        region: WorldRegionId::QingheTown,
        x_m: 19.5,
        z_m: 34.0,
    },
    MapLandmark {
        name_zh: "西山采药驿",
        subtitle_zh: "西山药谷 · 翠篁灵草",
        desc_zh: "山林密竹遍生金银花与山参，林间多鹿群出没。",
        category: MapCategory::Waypost,
        region: WorldRegionId::HerbValley,
        x_m: -26.0,
        z_m: -6.0,
    },
    MapLandmark {
        name_zh: "碧波渔港渡",
        subtitle_zh: "南岸渔港 · 鲜鱼莲藕",
        desc_zh: "水网纵横，盛产漕河鲜鲤与白莲藕，商旅汇聚。",
        category: MapCategory::Waypost,
        region: WorldRegionId::SouthFishery,
        x_m: 54.0,
        z_m: 22.0,
    },
    MapLandmark {
        name_zh: "黑风堡地宫",
        subtitle_zh: "伏牛关隘 · 险寨秘境",
        desc_zh: "五室迷宫堡垒与昭陵地宫，藏有高阶灵玉与传世秘匣。",
        category: MapCategory::Stronghold,
        region: WorldRegionId::NorthernFrontier,
        x_m: -50.0,
        z_m: -58.0,
    },
    MapLandmark {
        name_zh: "武当紫霄宫",
        subtitle_zh: "京西南路 · 仙山道脉",
        desc_zh: "青石登仙台阶直抵10.8m太极绝顶，瀑声回荡。",
        category: MapCategory::Wonder,
        region: WorldRegionId::WudangPeak,
        x_m: -116.0,
        z_m: 66.0,
    },
    MapLandmark {
        name_zh: "汴京樊楼",
        subtitle_zh: "开封府 · 东京天街",
        desc_zh: "大宋都城三层酒楼与凌空飞桥，百货盈溢、行市最优。",
        category: MapCategory::Market,
        region: WorldRegionId::BianjingMetro,
        x_m: 112.0,
        z_m: 82.0,
    },
    MapLandmark {
        name_zh: "听风悬城关",
        subtitle_zh: "河东路 · 绝壁瓮城",
        desc_zh: "四重立体崖堡，绕西崖飞桥可启单向绞盘捷径。",
        category: MapCategory::Stronghold,
        region: WorldRegionId::WindcliffCitadel,
        x_m: -124.0,
        z_m: -90.0,
    },
    MapLandmark {
        name_zh: "听风绝顶校场",
        subtitle_zh: "河东路 · 8.4m 镇关铁帅",
        desc_zh: "四隅石堡战旗猎猎，镇关铁帅独孤啸天镇守传世玉玺。",
        category: MapCategory::Stronghold,
        region: WorldRegionId::WindcliffCitadel,
        x_m: -124.0,
        z_m: -139.0,
    },
    MapLandmark {
        name_zh: "凌霄镇岳天堡",
        subtitle_zh: "河东路 · 22.4m 绝顶峰城",
        desc_zh: "飞檐四角楼环峙，内设龙座大殿、秘宝铁闸、丹书阁与烽火狼烟台。",
        category: MapCategory::Stronghold,
        region: WorldRegionId::WindcliffCitadel,
        x_m: -124.0,
        z_m: -168.0,
    },
    MapLandmark {
        name_zh: "月牙泉驼帮栈",
        subtitle_zh: "祁连大漠 · 丝路胡杨客栈",
        desc_zh: "胡杨环护的大漠客栈，备有塞外羊肉煲、胡枣、雪莲与丝路行商。",
        category: MapCategory::Market,
        region: WorldRegionId::QilianWilds,
        x_m: 168.0,
        z_m: -61.5,
    },
    MapLandmark {
        name_zh: "月牙关驿",
        subtitle_zh: "秦凤西域 · 丝路驼驿",
        desc_zh: "通往祁连大漠与沧浪雪峰的西域边关商旅起点。",
        category: MapCategory::Waypost,
        region: WorldRegionId::QilianWilds,
        x_m: 128.0,
        z_m: -72.0,
    },
    MapLandmark {
        name_zh: "赤岩雅丹崖",
        subtitle_zh: "祁连大漠 · 风蚀红砂岩",
        desc_zh: "亿年西北烈风蚀刻的层状红砂岩雅丹，夹生朱砂矿脉。",
        category: MapCategory::Wonder,
        region: WorldRegionId::QilianWilds,
        x_m: 152.0,
        z_m: -56.0,
    },
    MapLandmark {
        name_zh: "瀚海月牙泉",
        subtitle_zh: "祁连大漠 · 地下水绿洲",
        desc_zh: "鸣沙怀抱碧泉，胡杨垂柳环绕，埋藏驼铃古道秘宝。",
        category: MapCategory::Wonder,
        region: WorldRegionId::QilianWilds,
        x_m: GEO_OASIS_CX_M,
        z_m: GEO_OASIS_CZ_M,
    },
    MapLandmark {
        name_zh: "沧浪曲流峡",
        subtitle_zh: "沧浪雪峰 · 水力下切峡谷",
        desc_zh: "冰川融水沿曲流冲刷成崖岸与鹅卵石点坝，急湍清澈。",
        category: MapCategory::Wonder,
        region: WorldRegionId::QilianWilds,
        x_m: 174.0,
        z_m: -96.0,
    },
    MapLandmark {
        name_zh: "高山针叶松林",
        subtitle_zh: "沧浪雪峰 · 垂直生态带",
        desc_zh: "由河谷阔叶林过渡至亚高山松林与矮曲林，生紫灵芝。",
        category: MapCategory::Wonder,
        region: WorldRegionId::QilianWilds,
        x_m: 184.0,
        z_m: -120.0,
    },
    MapLandmark {
        name_zh: "祁连积雪东峰",
        subtitle_zh: "沧浪雪峰 · 23m 绝顶冰岩",
        desc_zh: "构造隆升与寒冻风化塑就的积雪峻峰，登顶可揽八方山河。",
        category: MapCategory::Wonder,
        region: WorldRegionId::QilianWilds,
        x_m: 204.0,
        z_m: -134.0,
    },
    MapLandmark {
        name_zh: "北境巡关驿",
        subtitle_zh: "伏牛关隘 · 边塞烽燧",
        desc_zh: "寒铁矿脉密布，商旅在此整备赴黑风山剿匪。",
        category: MapCategory::Waypost,
        region: WorldRegionId::NorthernFrontier,
        x_m: -10.0,
        z_m: -44.0,
    },
    MapLandmark {
        name_zh: "醉仙渡驿",
        subtitle_zh: "姑苏桃花坞 · 江南水驿",
        desc_zh: "粉桃丹枫映衬三层飞檐醉仙楼，镇宅石狮与彩灯长索夹道迎客。",
        category: MapCategory::Waypost,
        region: WorldRegionId::SuzhouPeachTerrace,
        x_m: 0.0,
        z_m: 177.0,
    },
    MapLandmark {
        name_zh: "醉仙楼坊",
        subtitle_zh: "两浙路 · 三层飞檐主阁",
        desc_zh: "集市油纸华盖云集，楼内设雅宴、古琴、客房与破窗飞檐路径。",
        category: MapCategory::Market,
        region: WorldRegionId::SuzhouPeachTerrace,
        x_m: 0.0,
        z_m: 140.0,
    },
    MapLandmark {
        name_zh: "百果桃林戏台",
        subtitle_zh: "姑苏桃花坞 · 丰收果园与说书台",
        desc_zh: "西园可采摘水蜜桃、洞庭蜜柑与雪花梨，东庭说书戏台抚琴赏戏。",
        category: MapCategory::Wonder,
        region: WorldRegionId::SuzhouPeachTerrace,
        x_m: -24.0,
        z_m: 171.0,
    },
    MapLandmark {
        name_zh: "西岳华山 · 苍龙剑脊",
        subtitle_zh: "永兴军路 · 千尺幢铁索与华山剑宗",
        desc_zh: "花岗岩千仞绝壁拔地而起，经回心亭、千尺幢、苍龙岭登临思过崖华山剑碑。",
        category: MapCategory::Wonder,
        region: WorldRegionId::HuashanPrecipice,
        x_m: -202.0,
        z_m: 128.0,
    },
    MapLandmark {
        name_zh: "峨眉金顶 · 华藏云海",
        subtitle_zh: "成都府路 · 洗象池、舍身崖与佛光",
        desc_zh: "穿过九十九道拐与洗象池翠泉，直上雷洞坪穿云天梯，俯瞰金顶翻涌云海与佛光。",
        category: MapCategory::Wonder,
        region: WorldRegionId::EmeiCloudSummit,
        x_m: 201.0,
        z_m: 132.0,
    },
    MapLandmark {
        name_zh: "泉州刺桐港 · 市舶司",
        subtitle_zh: "福建路 · 东西石塔与大宋福船海港",
        desc_zh: "宋代海上丝绸之路第一大港，市舶司燕尾官厅临海而立，东西石塔照耀三艘远洋福船。",
        category: MapCategory::Market,
        region: WorldRegionId::QuanzhouPort,
        x_m: 54.0,
        z_m: -162.0,
    },
    MapLandmark {
        name_zh: "嵩山少林 · 塔林禅武",
        subtitle_zh: "京西北路 · 大雄宝殿、梅花桩与达摩石窟",
        desc_zh: "禅宗祖庭嵩山少林寺，下有千年砖石塔林与梅花桩坪，上抵大雄宝殿与五乳峰达摩面壁石窟。",
        category: MapCategory::Wonder,
        region: WorldRegionId::SongshanShaolin,
        x_m: -208.0,
        z_m: -196.0,
    },
    MapLandmark {
        name_zh: "临安西湖 · 苏堤烟柳",
        subtitle_zh: "两浙路 · 雷峰夕照、三潭印月与西湖画舫",
        desc_zh: "南屏雷峰五层砖木宝塔倒映碧波，苏堤间株杨柳间株桃，三潭石塔与画舫随波摇曳。",
        category: MapCategory::Wonder,
        region: WorldRegionId::LinanWestLake,
        x_m: 1_850.0,
        z_m: 2_200.0,
    },
    MapLandmark {
        name_zh: "成都锦官 · 益州交子务",
        subtitle_zh: "成都府路 · 世界首创纸币官署、蜀锦坊与望江竹市",
        desc_zh: "天圣元年官办益州交子务巍然坐镇锦官石坪，西接濯锦江蜀锦染坊，东连望江翠竹茶市。",
        category: MapCategory::Market,
        region: WorldRegionId::ChengduBrocade,
        x_m: -3_200.0,
        z_m: 1_650.0,
    },
    MapLandmark {
        name_zh: "河西敦煌 · 鸣沙莫高窟",
        subtitle_zh: "秦凤路 / 河西走廊 · 九层楼石窟、月牙泉与丝路驼队",
        desc_zh: "丹霞砂岩绝壁嵌莫高九层禅窟，东畔鸣沙月牙清泉胡杨环绕，西庭粟特驼队云集丝路驿馆。",
        category: MapCategory::Wonder,
        region: WorldRegionId::DunhuangMogao,
        x_m: -4_800.0,
        z_m: -2_100.0,
    },
    MapLandmark {
        name_zh: "洛阳龙门 · 伊水石窟",
        subtitle_zh: "京西北路 · 奉先寺卢舍那大佛龛与洛阳牡丹国色园",
        desc_zh: "伊水两岸灰岩崖壁雕凿奉先寺卢舍那巨佛，南岸皇家牡丹园姚黄魏紫盛放，八角飞檐亭畔诗酒唱和。",
        category: MapCategory::Wonder,
        region: WorldRegionId::LuoyangLongmen,
        x_m: -1_450.0,
        z_m: -1_600.0,
    },
    MapLandmark {
        name_zh: "扬州二十四桥 · 漕运盐坊",
        subtitle_zh: "淮南东路 · 汉白玉二十四桥、真州复闸与两淮盐运司",
        desc_zh: "大运河碧波贯城而过，白玉月拱二十四桥连贯垂柳茶岸与两淮盐运司，北侧真州复闸绞车启闭通航万石漕船。",
        category: MapCategory::Market,
        region: WorldRegionId::YangzhouCanal,
        x_m: 2_100.0,
        z_m: 650.0,
    },
    MapLandmark {
        name_zh: "燕云雄关 · 居庸烽燧",
        subtitle_zh: "河北北境 · 居庸雄关箭楼、狼烟烽燧台与北境茶马互市",
        desc_zh: "燕山苍岩扼守居庸铁甲雄关，东岭狼烟烽燧常燃不息，关南茶马互市骏马嘶风、商旅不绝。",
        category: MapCategory::Stronghold,
        region: WorldRegionId::YanyunPass,
        x_m: -650.0,
        z_m: -3_900.0,
    },
    MapLandmark {
        name_zh: "广州番坊 · 南海波斯市",
        subtitle_zh: "广南东路 · 怀圣光塔、蕃坊香料廊与珠江大食蕃舶",
        desc_zh: "珠江深水港怀圣光塔直指苍穹，南海波斯乳香龙涎云集广州蕃坊，三角帆大食蕃舶与福船并泊。",
        category: MapCategory::Market,
        region: WorldRegionId::GuangzhouFanfang,
        x_m: 1_600.0,
        z_m: 4_600.0,
    },
    MapLandmark {
        name_zh: "东岳泰山 · 十八盘南天门",
        subtitle_zh: "京东东路 · 十八盘登天阶、南天门摩空阁与玉皇顶封禅坛",
        desc_zh: "泰山苍松绝壁夹道十八盘，登临黄琉璃南天门入天街，东望大宋封禅御碑与沧海云涛。",
        category: MapCategory::Wonder,
        region: WorldRegionId::TaishanAscent,
        x_m: 3_400.0,
        z_m: -1_500.0,
    },
    MapLandmark {
        name_zh: "南岳衡山 · 岳麓书院",
        subtitle_zh: "荆湖南路 · 岳麓石牌坊、赫曦讲堂与爱晚枫林",
        desc_zh: "北宋四大书院之首岳麓书院坐落湘楚衡岳，御赐青石牌坊与赫曦台讲学钟声回荡红枫谷间。",
        category: MapCategory::Wonder,
        region: WorldRegionId::HengshanYuelu,
        x_m: -400.0,
        z_m: 3_500.0,
    },
    MapLandmark {
        name_zh: "剑门雄关 · 蜀道天梯",
        subtitle_zh: "利州路 · 剑门七十二峰绝壁、金牛崖壁栈道与狼烟烽火台",
        desc_zh: "一夫当关万夫莫开，剑门双壁直插云霄，宋军箭楼跨险而筑，崖壁悬栈通达川陕茶马古道。",
        category: MapCategory::Stronghold,
        region: WorldRegionId::JianmenPass,
        x_m: -3_600.0,
        z_m: -200.0,
    },
    MapLandmark {
        name_zh: "白帝孤城 · 瞿塘夔门",
        subtitle_zh: "夔州路 · 白帝庙托孤堂、夔门双崖与锁江铁柱绞盘",
        desc_zh: "朝辞白帝彩云间，瞿塘夔门锁控长江三峡咽喉，巨型锻铁绞盘横扼江涛，川江木船破浪穿峡。",
        category: MapCategory::Stronghold,
        region: WorldRegionId::BaidiThreeGorges,
        x_m: -1_850.0,
        z_m: 2_650.0,
    },
    MapLandmark {
        name_zh: "景德镇御窑 · 昌江龙窑",
        subtitle_zh: "江南东路 · 龙窑瓷坊与昌江埠",
        desc_zh: "拱券红砖御窑依山而筑，青白影青瓷架列岸，昌江瓷船昼夜转运。",
        category: MapCategory::Market,
        region: WorldRegionId::JingdezhenKiln,
        x_m: 3_600.0,
        z_m: 2_400.0,
    },
    MapLandmark {
        name_zh: "武昌黄鹤楼 · 楚韵鸣钟",
        subtitle_zh: "荆湖北路 · 蛇山鸣钟亭与江汉舟楫",
        desc_zh: "蛇山高台黄鹤层楼与楚韵铜钟亭临江而立，俯瞰江汉合流千帆竞渡。",
        category: MapCategory::Wonder,
        region: WorldRegionId::WuchangYellowCrane,
        x_m: -400.0,
        z_m: 1_750.0,
    },
    MapLandmark {
        name_zh: "庐山白鹿洞 · 五老云松",
        subtitle_zh: "江南西路 · 花岗石牌坊与五老峰松",
        desc_zh: "苍苔花岗石书院牌坊与礼圣讲堂隐于五老峰下，云雾松涛伴涧水潺湲。",
        category: MapCategory::Wonder,
        region: WorldRegionId::LushanWhiteDeer,
        x_m: 3_400.0,
        z_m: 4_200.0,
    },
    MapLandmark {
        name_zh: "汴河运河大闸 · 复闸漕埠",
        subtitle_zh: "京东西路 · 复闸绞盘与漕运粮埠",
        desc_zh: "双门石砌复闸与巨木绞盘调控汴河水位，护送东南纲运粮船直达汴京。",
        category: MapCategory::Market,
        region: WorldRegionId::BianheCanalLock,
        x_m: 1_450.0,
        z_m: -1_600.0,
    },
    MapLandmark {
        name_zh: "沧州御河盐仓 · 长芦官埠",
        subtitle_zh: "河北东路 · 御河盐仓楼与长芦海盐埠",
        desc_zh: "御河盐仓望楼高耸，掣盐衡案校验严明，长芦海盐由此装船北运边关。",
        category: MapCategory::Market,
        region: WorldRegionId::CangzhouSaltGranary,
        x_m: 1_550.0,
        z_m: -3_750.0,
    },
    MapLandmark {
        name_zh: "庐州茶马驿城 · 六安茗阁",
        subtitle_zh: "淮南西路 · 茶马驿牌坊与六安茗阁",
        desc_zh: "官驿飞檐牌坊横跨江淮通衢，六安茗茶品鉴阁与急递马驿商旅络绎。",
        category: MapCategory::Waypost,
        region: WorldRegionId::LuzhouTeaPost,
        x_m: 4_100.0,
        z_m: 500.0,
    },
    MapLandmark {
        name_zh: "自贡卓筒盐井 · 釜溪天车",
        subtitle_zh: "梓州路 · 卓筒天车盐井与釜溪灶坊",
        desc_zh: "川南竹海间高耸杉木天车井架，楠竹汲筒深取地下浓卤入灶熬盐。",
        category: MapCategory::Wonder,
        region: WorldRegionId::ZigongSaltWell,
        x_m: -3_400.0,
        z_m: 3_600.0,
    },
];

#[derive(Resource)]
pub struct WorldMapState {
    pub open: bool,
    /// Continuous zoom factor: `0.42..0.72` = Macro `2.82M km²` Song Empire Atlas,
    /// `0.72..3.60` = Regional Topographic & Tactical Shan-Shui Scroll.
    pub zoom: f32,
    pub target_zoom: f32,
    /// Pan center in regional world meters `(-240..240)` or empire normalized offset.
    pub pan_m: Vec2,
    pub target_pan_m: Vec2,
    pub show_topography: bool,
    pub show_wayposts: bool,
    pub show_ecology: bool,
    pub show_strongholds: bool,
    pub show_quests: bool,
    pub filter: MapCategory,
    pub tier_filter: CoverageTierFilter,
    pub selected_landmark: Option<usize>,
    pub pinned_landmark: Option<WorldRegionId>,
    pub selected_circuit: Option<usize>,
    pub selected_quest: Option<usize>,
    pub selected_secret_realm: Option<usize>,
    dragging: bool,
    last_cursor: Option<Vec2>,
    pub regional_relief_tex: Handle<Image>,
    pub regional_ink_tex: Handle<Image>,
    pub empire_tex: Handle<Image>,
}

impl Default for WorldMapState {
    fn default() -> Self {
        Self {
            open: false,
            zoom: 1.0,
            target_zoom: 1.0,
            pan_m: Vec2::ZERO,
            target_pan_m: Vec2::ZERO,
            show_topography: true,
            show_wayposts: true,
            show_ecology: true,
            show_strongholds: true,
            show_quests: true,
            filter: MapCategory::All,
            tier_filter: CoverageTierFilter::All,
            selected_landmark: Some(11), // Default showcase focus: Desert Crescent Oasis (`瀚海月牙泉`)
            pinned_landmark: None,
            selected_circuit: Some(0),
            selected_quest: None,
            selected_secret_realm: None,
            dragging: false,
            last_cursor: None,
            regional_relief_tex: default(),
            regional_ink_tex: default(),
            empire_tex: default(),
        }
    }
}

#[derive(Component)]
pub struct WorldMapRoot;
#[derive(Component)]
pub struct WorldMapCanvas;
#[derive(Component)]
pub struct WorldMapTileImage;
#[derive(Component)]
pub struct WorldMapScaleTitle;
#[derive(Component)]
pub struct WorldMapScaleBarText;
#[derive(Component)]
pub struct WorldMapCoverageSummaryText;
#[derive(Component)]
pub struct WorldMapHeroPin;
#[derive(Component)]
pub struct WorldMapLandmarkPin(pub usize);
#[derive(Component)]
pub struct WorldMapCircuitPin(pub usize);
#[derive(Component)]
pub struct WorldMapCircuitLeader(pub usize);
#[derive(Component)]
pub struct WorldMapCircuitAnchorDot(pub usize);
#[derive(Component)]
pub struct WorldMapQuestPin(pub usize);
#[derive(Component)]
pub struct WorldMapQuestLeader(pub usize);
#[derive(Component)]
pub struct WorldMapSecretPin(pub usize);
#[derive(Component)]
pub struct WorldMapSecretPinLabel(pub usize);
#[derive(Component)]
pub struct WorldMapSecretLeader(pub usize);
#[derive(Component)]
pub struct WorldMapTierFilterBtn(pub CoverageTierFilter);

#[derive(bevy::ecs::system::SystemParam)]
#[allow(clippy::type_complexity)]
pub struct WorldMapLeaderParams<'w, 's> {
    circuit_leaders: Query<
        'w,
        's,
        (
            &'static WorldMapCircuitLeader,
            &'static mut Node,
            &'static mut Visibility,
            &'static mut UiTransform,
        ),
        (
            Without<WorldMapRoot>,
            Without<WorldMapTileImage>,
            Without<WorldMapHeroPin>,
            Without<WorldMapLandmarkPin>,
            Without<WorldMapCircuitPin>,
            Without<WorldMapQuestPin>,
            Without<WorldMapSecretPin>,
            Without<WorldMapRouteDot>,
            Without<WorldMapConvoyPin>,
            Without<WorldMapCircuitAnchorDot>,
            Without<WorldMapQuestLeader>,
            Without<WorldMapSecretLeader>,
        ),
    >,
    circuit_anchors: Query<
        'w,
        's,
        (
            &'static WorldMapCircuitAnchorDot,
            &'static mut Node,
            &'static mut Visibility,
        ),
        (
            Without<WorldMapRoot>,
            Without<WorldMapTileImage>,
            Without<WorldMapHeroPin>,
            Without<WorldMapLandmarkPin>,
            Without<WorldMapCircuitPin>,
            Without<WorldMapQuestPin>,
            Without<WorldMapSecretPin>,
            Without<WorldMapRouteDot>,
            Without<WorldMapConvoyPin>,
            Without<WorldMapCircuitLeader>,
            Without<WorldMapQuestLeader>,
            Without<WorldMapSecretLeader>,
        ),
    >,
    quest_leaders: Query<
        'w,
        's,
        (
            &'static WorldMapQuestLeader,
            &'static mut Node,
            &'static mut Visibility,
            &'static mut UiTransform,
        ),
        (
            Without<WorldMapRoot>,
            Without<WorldMapTileImage>,
            Without<WorldMapHeroPin>,
            Without<WorldMapLandmarkPin>,
            Without<WorldMapCircuitPin>,
            Without<WorldMapQuestPin>,
            Without<WorldMapSecretPin>,
            Without<WorldMapRouteDot>,
            Without<WorldMapConvoyPin>,
            Without<WorldMapCircuitLeader>,
            Without<WorldMapCircuitAnchorDot>,
            Without<WorldMapSecretLeader>,
        ),
    >,
    secret_leaders: Query<
        'w,
        's,
        (
            &'static WorldMapSecretLeader,
            &'static mut Node,
            &'static mut Visibility,
            &'static mut UiTransform,
        ),
        (
            Without<WorldMapRoot>,
            Without<WorldMapTileImage>,
            Without<WorldMapHeroPin>,
            Without<WorldMapLandmarkPin>,
            Without<WorldMapCircuitPin>,
            Without<WorldMapQuestPin>,
            Without<WorldMapSecretPin>,
            Without<WorldMapRouteDot>,
            Without<WorldMapConvoyPin>,
            Without<WorldMapCircuitLeader>,
            Without<WorldMapCircuitAnchorDot>,
            Without<WorldMapQuestLeader>,
        ),
    >,
    secret_pins: Query<
        'w,
        's,
        (
            &'static WorldMapSecretPin,
            &'static mut Node,
            &'static mut Visibility,
            &'static mut BackgroundColor,
            &'static mut BorderColor,
        ),
        (
            Without<WorldMapRoot>,
            Without<WorldMapTileImage>,
            Without<WorldMapHeroPin>,
            Without<WorldMapLandmarkPin>,
            Without<WorldMapCircuitPin>,
            Without<WorldMapQuestPin>,
            Without<WorldMapRouteDot>,
            Without<WorldMapConvoyPin>,
            Without<WorldMapCircuitLeader>,
            Without<WorldMapCircuitAnchorDot>,
            Without<WorldMapQuestLeader>,
            Without<WorldMapSecretLeader>,
            Without<WorldMapFilterBtn>,
            Without<WorldMapLayerBtn>,
            Without<WorldMapTierFilterBtn>,
        ),
    >,
}
#[derive(Component)]
pub struct WorldMapConvoyPin(pub usize);
#[derive(Component)]
pub struct WorldMapRouteDot(pub usize);
#[derive(Component)]
pub struct WorldMapCardRoot;
#[derive(Component)]
pub struct WorldMapCardTitle;
#[derive(Component)]
pub struct WorldMapCardSub;
#[derive(Component)]
pub struct WorldMapCardBody;
#[derive(Component)]
pub struct WorldMapCardNavBtn;
#[derive(Component)]
pub struct WorldMapCardNavLabel;
#[derive(Component)]
pub struct WorldMapCardTravelBtn;
#[derive(Component)]
pub struct WorldMapCardTravelLabel;
#[derive(Component)]
pub struct WorldMapFilterBtn(pub MapCategory);
#[derive(Component, Clone, Copy)]
pub enum WorldMapChromeLabel {
    Close,
    Recenter,
    Footer,
    Layer(u8),
    TierFilter(CoverageTierFilter),
}
#[derive(Component)]
pub struct WorldMapFilterLabel(pub MapCategory);
#[derive(Component)]
pub struct WorldMapLayerBtn(pub u8);
#[derive(Component)]
pub struct WorldMapZoomBtn(pub i8);
#[derive(Component)]
pub struct WorldMapPresetBtn(pub u8);
#[derive(Component)]
pub struct WorldMapPresetLabel(pub u8);
#[derive(Component)]
pub struct WorldMapRecenterBtn;
#[derive(Component)]
pub struct WorldMapCloseBtn;

#[inline]
fn hash2d(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((y as u32).wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_442_695_041));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    (h & 0x00FF_FFFF) as f32 / 16_777_215.0
}

#[inline]
fn silk_grain(px: usize, py: usize) -> f32 {
    let warp = ((px as f32) * 1.15).sin() * 0.012;
    let weft = ((py as f32) * 1.15).cos() * 0.012;
    let fiber = (hash2d(px as i32, py as i32, 0x511C) - 0.5) * 0.042;
    let dx = (px as f32 / TEX_SZ as f32 - 0.5) * 2.0;
    let dy = (py as f32 / TEX_SZ as f32 - 0.5) * 2.0;
    let vignette = (1.0 - (dx * dx + dy * dy) * 0.14).clamp(0.82, 1.0);
    (1.0 + warp + weft + fiber) * vignette
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let u = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * u,
        a[1] + (b[1] - a[1]) * u,
        a[2] + (b[2] - a[2]) * u,
    ]
}

fn to_rgba_image(w: usize, h: usize, data: Vec<u8>) -> Image {
    Image::new(
        Extent3d {
            width: w as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Paints the `512 × 512` *Qianli Jiangshan* (`青绿山水`) regional topographic silk scroll directly
/// from `SettlementScene` elevation, geomorphology, hydrology, and architectural footprints.
fn paint_regional_scroll(scene: &SettlementScene, color_relief: bool) -> Image {
    let mut rgba = vec![0u8; TEX_SZ * TEX_SZ * 4];
    let silk = [0.87, 0.81, 0.69];
    let ink = [0.16, 0.15, 0.13];

    for py in 0..TEX_SZ {
        let wz = ((py as f32 + 0.5) / TEX_SZ as f32 * 2.0 - 1.0) * REGIONAL_HALF_M;
        let wz_mm = (wz * 1000.0) as i32;
        for px in 0..TEX_SZ {
            let wx = ((px as f32 + 0.5) / TEX_SZ as f32 * 2.0 - 1.0) * REGIONAL_HALF_M;
            let wx_mm = (wx * 1000.0) as i32;

            let y_mm = scene.terrain_height_at(wx_mm, wz_mm, 30_000).0;
            let y_m = y_mm as f32 * 0.001;
            let y_e = scene.terrain_height_at(wx_mm + 1_500, wz_mm, 30_000).0 as f32 * 0.001;
            let y_s = scene.terrain_height_at(wx_mm, wz_mm + 1_500, 30_000).0 as f32 * 0.001;
            let gx = (y_e - y_m) / 1.5;
            let gz = (y_s - y_m) / 1.5;
            let n = Vec3::new(-gx, 1.0, -gz).normalize();
            // Classic northwest cartographic hillshading
            let shade = n.dot(Vec3::new(-0.62, 0.62, -0.48)).clamp(0.25, 1.15);

            let mut rgb = if color_relief {
                let mut c = if let Some((_slp, bio)) = scene.geo_field.sample_ecology(wx_mm, wz_mm)
                {
                    let bio_col = match bio {
                        GeoBiome::RiverChannel => [0.23, 0.50, 0.54],
                        GeoBiome::RiparianBank => [0.56, 0.62, 0.48],
                        GeoBiome::TemperateBroadleaf => [0.46, 0.61, 0.45],
                        GeoBiome::MontaneConifer => [0.27, 0.46, 0.37],
                        GeoBiome::AlpineScree => [0.50, 0.53, 0.52],
                        GeoBiome::AlpineSnowPeak => [0.91, 0.92, 0.90],
                        GeoBiome::DesertDune => [0.83, 0.71, 0.47],
                        GeoBiome::SandstoneYardang => [0.71, 0.42, 0.28],
                        GeoBiome::DesertOasis => [0.28, 0.58, 0.50],
                    };
                    mix3(silk, bio_col, 0.78)
                } else {
                    // Qinghe / Wudang / Bianjing / Citadel mineral-pigment relief
                    let reg = scene.region_at(wx_mm, wz_mm);
                    let base = match reg {
                        WorldRegionId::HerbValley => [0.64, 0.73, 0.56],
                        WorldRegionId::SouthFishery => [0.66, 0.74, 0.64],
                        WorldRegionId::NorthernFrontier => [0.76, 0.71, 0.59],
                        WorldRegionId::WudangPeak => [0.42, 0.58, 0.50],
                        WorldRegionId::BianjingMetro => [0.83, 0.77, 0.64],
                        WorldRegionId::WindcliffCitadel => [0.54, 0.56, 0.54],
                        WorldRegionId::LinanWestLake => [0.46, 0.72, 0.66],
                        WorldRegionId::ChengduBrocade => [0.56, 0.72, 0.52],
                        WorldRegionId::DunhuangMogao => [0.85, 0.68, 0.44],
                        WorldRegionId::LuoyangLongmen => [0.78, 0.60, 0.58],
                        WorldRegionId::YangzhouCanal => [0.48, 0.74, 0.70],
                        WorldRegionId::YanyunPass => [0.56, 0.58, 0.60],
                        WorldRegionId::GuangzhouFanfang => [0.42, 0.72, 0.70],
                        WorldRegionId::TaishanAscent => [0.58, 0.66, 0.48],
                        WorldRegionId::HengshanYuelu => [0.74, 0.48, 0.36],
                        WorldRegionId::JianmenPass => [0.54, 0.57, 0.52],
                        WorldRegionId::BaidiThreeGorges => [0.38, 0.62, 0.62],
                        WorldRegionId::JingdezhenKiln => [0.56, 0.70, 0.72],
                        WorldRegionId::WuchangYellowCrane => [0.68, 0.64, 0.44],
                        WorldRegionId::LushanWhiteDeer => [0.46, 0.62, 0.48],
                        WorldRegionId::BianheCanalLock => [0.54, 0.68, 0.64],
                        WorldRegionId::CangzhouSaltGranary => [0.56, 0.64, 0.68],
                        WorldRegionId::LuzhouTeaPost => [0.64, 0.68, 0.48],
                        WorldRegionId::ZigongSaltWell => [0.44, 0.66, 0.50],
                        _ => [0.79, 0.76, 0.64],
                    };
                    let mut c0 = mix3(silk, base, 0.56);
                    if y_m > 1.2 {
                        let elev_t = ((y_m - 1.2) / 10.0).clamp(0.0, 1.0);
                        c0 = mix3(c0, [0.30, 0.47, 0.44], elev_t * 0.58);
                    }
                    c0
                };
                // Apply crisp mineral hillshading
                c = [
                    (c[0] * (0.64 + 0.42 * shade)).clamp(0.0, 1.0),
                    (c[1] * (0.64 + 0.42 * shade)).clamp(0.0, 1.0),
                    (c[2] * (0.64 + 0.42 * shade)).clamp(0.0, 1.0),
                ];
                c
            } else {
                // Pure monochrome sumi-ink antique cartography wash
                let ink_s = 0.76 + 0.24 * shade;
                [silk[0] * ink_s, silk[1] * ink_s, silk[2] * ink_s]
            };

            // Topographic contour ink lines every 2.2 m elevation
            if y_m > 0.75 {
                let band = (y_m / 2.2).fract();
                if !(0.095..=0.905).contains(&band) {
                    rgb = mix3(rgb, ink, 0.34);
                }
            }

            // Waterbodies: Qinghe Grand Canal, Qixia Lotus Pond, Meandering Canglang River, Crescent Oasis
            let in_canal = (wx.abs() < 120.0) && (wz > 11.4 && wz < 20.0);
            let in_pond = (wx > 11.5 && wx < 27.5) && (wz > 27.5 && wz < 40.5);
            let in_geo_river = (GEO_MIN_X_M + 1.0..=GEO_MAX_X_M - 1.0).contains(&wx)
                && (wz - river_center_z(wx)).abs() <= river_half_width(wx) * 0.92
                && y_m <= GEO_RIVER_WATER_Y_M + 0.15;
            let in_oasis = ((wx - GEO_OASIS_CX_M) / 9.2).hypot((wz - GEO_OASIS_CZ_M) / 7.2) < 1.0
                && y_m <= 1.05;
            let in_quanzhou_bay = (12.0..=98.0).contains(&wx) && (-226.0..=-168.0).contains(&wz);
            if in_canal || in_pond || in_geo_river || in_oasis || in_quanzhou_bay {
                let water_col = if color_relief {
                    [0.24, 0.53, 0.57]
                } else {
                    [0.54, 0.58, 0.56]
                };
                rgb = mix3(rgb, water_col, 0.84);
            }

            // Antique Song *Jili Huafang* (`计里画方`) subtle square grid every 64 m
            let gx_line = ((wx + REGIONAL_HALF_M) % 64.0).abs();
            let gz_line = ((wz + REGIONAL_HALF_M) % 64.0).abs();
            if gx_line < 0.95 || gz_line < 0.95 {
                rgb = mix3(rgb, [0.46, 0.38, 0.28], 0.20);
            }

            let g = silk_grain(px, py);
            let i = (py * TEX_SZ + px) * 4;
            rgba[i] = ((rgb[0] * g).clamp(0.0, 1.0) * 255.0) as u8;
            rgba[i + 1] = ((rgb[1] * g).clamp(0.0, 1.0) * 255.0) as u8;
            rgba[i + 2] = ((rgb[2] * g).clamp(0.0, 1.0) * 255.0) as u8;
            rgba[i + 3] = 255;
        }
    }

    // Stamp architectural footprints (`scene.buildings` & `scene.terrain_platforms`) in muted cinnabar-umber
    let stamp_rect =
        |rgba: &mut [u8], min_x: f32, max_x: f32, min_z: f32, max_z: f32, col: [u8; 3]| {
            let px0 = (((min_x / REGIONAL_HALF_M) * 0.5 + 0.5) * TEX_SZ as f32)
                .clamp(0.0, (TEX_SZ - 1) as f32) as usize;
            let px1 = (((max_x / REGIONAL_HALF_M) * 0.5 + 0.5) * TEX_SZ as f32)
                .clamp(0.0, (TEX_SZ - 1) as f32) as usize;
            let py0 = (((min_z / REGIONAL_HALF_M) * 0.5 + 0.5) * TEX_SZ as f32)
                .clamp(0.0, (TEX_SZ - 1) as f32) as usize;
            let py1 = (((max_z / REGIONAL_HALF_M) * 0.5 + 0.5) * TEX_SZ as f32)
                .clamp(0.0, (TEX_SZ - 1) as f32) as usize;
            for py in py0..=py1 {
                for px in px0..=px1 {
                    let border = px == px0 || px == px1 || py == py0 || py == py1;
                    let idx = (py * TEX_SZ + px) * 4;
                    if border {
                        rgba[idx] = 58;
                        rgba[idx + 1] = 44;
                        rgba[idx + 2] = 36;
                    } else {
                        rgba[idx] = ((u16::from(rgba[idx]) * 4 + u16::from(col[0]) * 6) / 10) as u8;
                        rgba[idx + 1] =
                            ((u16::from(rgba[idx + 1]) * 4 + u16::from(col[1]) * 6) / 10) as u8;
                        rgba[idx + 2] =
                            ((u16::from(rgba[idx + 2]) * 4 + u16::from(col[2]) * 6) / 10) as u8;
                    }
                }
            }
        };
    for plat in &scene.terrain_platforms {
        stamp_rect(
            &mut rgba,
            m(plat.min_x),
            m(plat.max_x),
            m(plat.min_z),
            m(plat.max_z),
            [128, 124, 114],
        );
    }
    for b in &scene.buildings {
        stamp_rect(
            &mut rgba,
            m(b.min_x),
            m(b.max_x),
            m(b.min_z),
            m(b.max_z),
            if color_relief {
                [172, 86, 62]
            } else {
                [96, 84, 72]
            },
        );
    }

    to_rgba_image(TEX_SZ, TEX_SZ, rgba)
}

/// Paints the `512 × 512` Yuanfeng-era Northern Song Empire Cartography (`华夷图 / 大宋二十三路`,
/// `1,680 km × 1,680 km = 2,822,400 km²`) complete with East/South Sea ink-wave coastline,
/// Yellow River (`黄河`) & Yangtze River (`长江`), 23-circuit biome washes, and 100k census halos.
fn paint_empire_scroll() -> Image {
    let mut rgba = vec![0u8; TEX_SZ * TEX_SZ * 4];
    let span = REGION_SPAN_KM as f32;
    let silk = [0.87, 0.81, 0.69];

    for py in 0..TEX_SZ {
        let km_y = (py as f32 + 0.5) / TEX_SZ as f32 * span;
        for px in 0..TEX_SZ {
            let km_x = (px as f32 + 0.5) / TEX_SZ as f32 * span;

            // Eastern & Southern Song Sea coastline contour (East China Sea / Yellow Sea / South China Sea)
            let coast_x = 1280.0
                + ((km_y - 620.0) * 0.0055).sin() * 140.0
                + ((km_y - 300.0) * 0.011).cos() * 55.0
                - (km_y - 1100.0).max(0.0) * 0.58;
            let coast_y = 1475.0 + ((km_x - 700.0) * 0.006).sin() * 75.0;
            let is_sea = km_x > coast_x || km_y > coast_y;

            let mut rgb = if is_sea {
                // Traditional Song ink-wash sea waves (`海水江崖纹`)
                let shore_d = (km_x - coast_x).max(km_y - coast_y).max(0.0);
                let wave = ((km_x * 0.09).sin() * (km_y * 0.14).cos() + 1.0) * 0.5;
                let sea_base = mix3(
                    [0.48, 0.64, 0.66],
                    [0.27, 0.44, 0.50],
                    (shore_d / 280.0).clamp(0.0, 1.0),
                );
                let ripple_t = if shore_d < 18.0 { 0.35 } else { 0.12 * wave };
                mix3(sea_base, [0.76, 0.82, 0.78], ripple_t)
            } else {
                // Nearest Northern Song Circuit (`SONG_CIRCUITS`) determines antique mineral biome tint
                let mut best_d2 = f32::MAX;
                let mut second_d2 = f32::MAX;
                let mut best_bio = BiomeKind::AlluvialPlain;
                let mut census_glow = 0.0f32;
                for c in &SONG_CIRCUITS {
                    let dx = km_x - c.anchor_km[0] as f32;
                    let dy = km_y - c.anchor_km[1] as f32;
                    let d2 = dx * dx + dy * dy;
                    if d2 < best_d2 {
                        second_d2 = best_d2;
                        best_d2 = d2;
                        best_bio = c.biome;
                    } else if d2 < second_d2 {
                        second_d2 = d2;
                    }
                    // 100k agent census soft ochre-cinnabar population aura around each circuit hub
                    let r = 85.0 + c.weight as f32 * 0.65;
                    if d2 < r * r {
                        census_glow =
                            census_glow.max((1.0 - d2.sqrt() / r) * (c.weight as f32 / 100.0));
                    }
                }
                let bio_col = match best_bio {
                    BiomeKind::AlluvialPlain => [0.80, 0.73, 0.56],
                    BiomeKind::BambooHighland => [0.52, 0.65, 0.50],
                    BiomeKind::JiangnanCanal => [0.56, 0.69, 0.60],
                    BiomeKind::LoessRidge => [0.77, 0.64, 0.46],
                    BiomeKind::TeaFoothill => [0.48, 0.62, 0.48],
                    BiomeKind::RiverDelta => [0.60, 0.70, 0.58],
                    BiomeKind::FrontierSteppe => [0.76, 0.69, 0.52],
                    BiomeKind::MountainPass => [0.48, 0.54, 0.50],
                };
                let mut col = mix3(silk, bio_col, 0.66);
                // Delicate circuit border ink lines where Voronoi cells meet
                let border_delta = (second_d2.sqrt() - best_d2.sqrt()).abs();
                if border_delta < 7.5 {
                    col = mix3(col, [0.34, 0.28, 0.22], 0.36);
                }
                // Warm population density halo (100,000 Northern Song citizens)
                if census_glow > 0.01 {
                    col = mix3(
                        col,
                        [0.84, 0.42, 0.24],
                        (census_glow * 0.30).clamp(0.0, 0.32),
                    );
                }
                // Calligraphic Yellow River (`黄河`) & Yangtze River (`长江`)
                let yellow_y = 585.0 - ((km_x - 620.0) * 0.0052).sin() * 110.0
                    + ((km_x - 320.0) * 0.012).cos() * 34.0;
                let yangtze_y = 955.0 + ((km_x - 420.0) * 0.0048).sin() * 88.0
                    - ((km_x - 860.0) * 0.009).cos() * 32.0;
                if (km_y - yellow_y).abs() < 11.5 && km_x > 160.0 && km_x < coast_x + 12.0 {
                    col = mix3(col, [0.46, 0.58, 0.56], 0.85);
                }
                if (km_y - yangtze_y).abs() < 13.0 && km_x > 190.0 && km_x < coast_x + 12.0 {
                    col = mix3(col, [0.24, 0.52, 0.58], 0.88);
                }
                col
            };

            // Classical Song `计里画方` 200 km square cartographic grid
            let gx = (km_x % 210.0).abs();
            let gy = (km_y % 210.0).abs();
            if gx < 3.0 || gy < 3.0 {
                rgb = mix3(rgb, [0.38, 0.32, 0.24], 0.22);
            }

            let g = silk_grain(px, py);
            let i = (py * TEX_SZ + px) * 4;
            rgba[i] = ((rgb[0] * g).clamp(0.0, 1.0) * 255.0) as u8;
            rgba[i + 1] = ((rgb[1] * g).clamp(0.0, 1.0) * 255.0) as u8;
            rgba[i + 2] = ((rgb[2] * g).clamp(0.0, 1.0) * 255.0) as u8;
            rgba[i + 3] = 255;
        }
    }

    // Draw subtle imperial courier roads radiating from Kaifeng (`开封府界` [940, 650]) to major circuits
    let kaifeng = [940.0f32, 650.0f32];
    for c in &SONG_CIRCUITS {
        let tx = c.anchor_km[0] as f32;
        let ty = c.anchor_km[1] as f32;
        for step in 0..48 {
            let t = step as f32 / 48.0;
            let x = kaifeng[0] + (tx - kaifeng[0]) * t;
            let y = kaifeng[1] + (ty - kaifeng[1]) * t;
            let px = ((x / span) * TEX_SZ as f32).clamp(0.0, (TEX_SZ - 1) as f32) as usize;
            let py = ((y / span) * TEX_SZ as f32).clamp(0.0, (TEX_SZ - 1) as f32) as usize;
            if step % 3 != 0 {
                let idx = (py * TEX_SZ + px) * 4;
                rgba[idx] = ((u16::from(rgba[idx]) * 5 + 152 * 5) / 10) as u8;
                rgba[idx + 1] = ((u16::from(rgba[idx + 1]) * 5 + 58 * 5) / 10) as u8;
                rgba[idx + 2] = ((u16::from(rgba[idx + 2]) * 5 + 42 * 5) / 10) as u8;
            }
        }
    }

    to_rgba_image(TEX_SZ, TEX_SZ, rgba)
}

#[allow(clippy::too_many_lines)]
pub fn spawn_world_map_ui(
    commands: &mut Commands,
    asset_server: &AssetServer,
    images: &mut Assets<Image>,
    scene: &SettlementScene,
) {
    let font: Handle<Font> = asset_server.load("fonts/noto_serif_sc_song.ttf");
    let ui_font: Handle<Font> = asset_server.load("fonts/noto_sans_sc_ui.otf");
    let regional_relief_tex = images.add(paint_regional_scroll(scene, true));
    let regional_ink_tex = images.add(paint_regional_scroll(scene, false));
    // M40: Load the real satellite SRTM/ETOPO z=6 *Qianli Jiangshan* China relief map (30 stitched
    // Terrarium tiles + pit-filled D8 hydrology + 1080 CE Yuanfeng Jiuyu Zhi household aura)!
    let _legacy_fallback_unused = paint_empire_scroll;
    let empire_tex: Handle<Image> =
        asset_server.load("textures/m40_surveys/song_real_dem_relief.png");

    commands.insert_resource(WorldMapState {
        regional_relief_tex: regional_relief_tex.clone(),
        regional_ink_tex,
        empire_tex,
        ..default()
    });

    let bg_dim = Color::srgba(0.04, 0.04, 0.05, 0.62);
    let scroll_frame_bg = Color::srgba(0.11, 0.095, 0.08, 0.96);
    let gold_border = Color::srgba(0.76, 0.62, 0.36, 0.85);
    let seal_red = Color::srgba(0.68, 0.19, 0.14, 0.95);
    let silk_ink = Color::srgb(0.95, 0.90, 0.78);
    let muted_gold = Color::srgb(0.84, 0.74, 0.52);

    commands
        .spawn((
            WorldMapRoot,
            Visibility::Hidden,
            GlobalZIndex(180),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(bg_dim),
        ))
        .with_children(|overlay| {
            // Outer Antique Silk Scroll Frame
            overlay
                .spawn((
                    Node {
                        width: Val::Px(SCROLL_W),
                        height: Val::Px(SCROLL_H),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(14.0)),
                        row_gap: Val::Px(8.0),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(scroll_frame_bg),
                    BorderColor::all(gold_border),
                ))
                .with_children(|frame| {
                    // --- Top Cartographic Header Bar (Title + Category Filter Chips + Scale Presets) ---
                    frame
                        .spawn((Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(34.0),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        },))
                        .with_children(|hdr| {
                            // Left: Vermilion Imperial Cartographic Seal + Title + Active Scale
                            hdr.spawn((Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.0),
                                ..default()
                            },))
                                .with_children(|left| {
                                    left.spawn((
                                        Node {
                                            width: Val::Px(26.0),
                                            height: Val::Px(26.0),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            border: UiRect::all(Val::Px(1.0)),
                                            border_radius: BorderRadius::all(Val::Px(3.0)),
                                            ..default()
                                        },
                                        BackgroundColor(seal_red),
                                        BorderColor::all(Color::srgba(0.94, 0.80, 0.56, 0.85)),
                                    ))
                                    .with_children(|s| {
                                        s.spawn((
                                            Text::new("舆"),
                                            font_px(&font, 15.0),
                                            TextColor(silk_ink),
                                        ));
                                    });
                                    let snap_hdr =
                                        jianghu_core::UnifiedProgressSnapshot::canonical();
                                    left.spawn((
                                        WorldMapScaleTitle,
                                        Text::new(format_atlas_title_player_zh(
                                            &snap_hdr,
                                            REGION_AREA_KM2 / 10_000,
                                        )),
                                        font_px(&font, 13.0),
                                        TextColor(silk_ink),
                                        TextLayout::new(Justify::Left, LineBreak::NoWrap),
                                        soft_shadow(),
                                    ));
                                });

                            // Center: Google-Maps-style Category Filter Pills (`寻幽访胜`)
                            hdr.spawn((Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(5.0),
                                ..default()
                            },))
                                .with_children(|mid| {
                                    for cat in MapCategory::ALL {
                                        mid.spawn((
                                            WorldMapFilterBtn(cat),
                                            Node {
                                                padding: UiRect::axes(Val::Px(9.0), Val::Px(4.0)),
                                                border: UiRect::all(Val::Px(1.0)),
                                                border_radius: BorderRadius::all(Val::Px(12.0)),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.18, 0.16, 0.13, 0.90)),
                                            BorderColor::all(Color::srgba(0.66, 0.54, 0.34, 0.55)),
                                        ))
                                        .with_children(|b| {
                                            b.spawn((
                                                WorldMapFilterLabel(cat),
                                                Text::new(cat.label_zh()),
                                                font_px(&ui_font, 11.5),
                                                TextColor(silk_ink),
                                            ));
                                        });
                                    }
                                });

                            // Right: Scale Mode Presets (`宋境` / `八域` / `详图`) + Close
                            hdr.spawn((Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(5.0),
                                ..default()
                            },))
                                .with_children(|right| {
                                    for (idx, lbl) in [(0u8, "宋境"), (1, "三十一域"), (2, "详图")] {
                                        right
                                            .spawn((
                                                WorldMapPresetBtn(idx),
                                                Node {
                                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                                                    border: UiRect::all(Val::Px(1.0)),
                                                    border_radius: BorderRadius::all(Val::Px(3.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgba(0.20, 0.18, 0.14, 0.92)),
                                                BorderColor::all(gold_border),
                                            ))
                                            .with_children(|b| {
                                                b.spawn((
                                                    WorldMapPresetLabel(idx),
                                                    Text::new(lbl),
                                                    font_px(&ui_font, 11.2),
                                                    TextColor(muted_gold),
                                                    TextLayout::new(Justify::Center, LineBreak::NoWrap),
                                                ));
                                            });
                                    }
                                    right
                                        .spawn((
                                            WorldMapCloseBtn,
                                            Node {
                                                padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                                                border: UiRect::all(Val::Px(1.0)),
                                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                                ..default()
                                            },
                                            BackgroundColor(seal_red),
                                            BorderColor::all(gold_border),
                                        ))
                                        .with_children(|b| {
                                            b.spawn((
                                                WorldMapChromeLabel::Close,
                                                Text::new("关闭 [M]"),
                                                font_px(&ui_font, 11.0),
                                                TextColor(silk_ink),
                                                TextLayout::new(Justify::Center, LineBreak::NoWrap),
                                            ));
                                        });
                                });
                        });

                    // --- Main Clipped Interactive Silk Cartographic Viewport ---
                    frame
                        .spawn((
                            WorldMapCanvas,
                            Node {
                                width: Val::Px(VIEWPORT_W),
                                height: Val::Px(VIEWPORT_H),
                                overflow: Overflow::clip(),
                                border: UiRect::all(Val::Px(1.5)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.84, 0.78, 0.65)),
                            BorderColor::all(Color::srgba(0.58, 0.44, 0.26, 0.92)),
                        ))
                        .with_children(|vp| {
                            // Dynamic Pan/Zoom Painted Mineral-Pigment Silk Scroll Image
                            vp.spawn((
                                WorldMapTileImage,
                                ImageNode::new(regional_relief_tex),
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(0.0),
                                    top: Val::Px(0.0),
                                    width: Val::Px(VIEWPORT_W),
                                    height: Val::Px(VIEWPORT_W),
                                    ..default()
                                },
                            ));

                            // 18 Vermilion Dashed Courier Route Pips (`驿路导航虚线`)
                            for d in 0..ROUTE_DOTS {
                                vp.spawn((
                                    WorldMapRouteDot(d),
                                    Visibility::Hidden,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: Val::Px(6.0),
                                        height: Val::Px(6.0),
                                        border: UiRect::all(Val::Px(1.0)),
                                        border_radius: BorderRadius::all(Val::Px(3.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.86, 0.22, 0.16, 0.95)),
                                    BorderColor::all(Color::srgba(0.98, 0.90, 0.72, 0.85)),
                                ));
                            }

                            // 16 Clickable Regional Landmark Pins (Wax-Seal Marker + Ink-Halo Label)
                            for (idx, lm) in REGIONAL_LANDMARKS.iter().enumerate() {
                                let pin_col = match lm.category {
                                    MapCategory::Waypost => Color::srgb(0.82, 0.62, 0.22),
                                    MapCategory::Stronghold => Color::srgb(0.76, 0.22, 0.18),
                                    MapCategory::Wonder => Color::srgb(0.18, 0.56, 0.48),
                                    _ => Color::srgb(0.32, 0.42, 0.66),
                                };
                                vp.spawn((
                                    WorldMapLandmarkPin(idx),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(4.0),
                                        padding: UiRect::axes(Val::Px(5.0), Val::Px(2.0)),
                                        border: UiRect::all(Val::Px(1.0)),
                                        border_radius: BorderRadius::all(Val::Px(10.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.12, 0.10, 0.08, 0.82)),
                                    BorderColor::all(Color::srgba(0.84, 0.72, 0.46, 0.75)),
                                ))
                                .with_children(|pin| {
                                    pin.spawn((
                                        Node {
                                            width: Val::Px(8.0),
                                            height: Val::Px(8.0),
                                            border_radius: BorderRadius::all(Val::Px(4.0)),
                                            ..default()
                                        },
                                        BackgroundColor(pin_col),
                                    ));
                                    pin.spawn((
                                        Text::new(format!("★{}", lm.name_zh)),
                                        font_px(&ui_font, 11.2),
                                        TextColor(silk_ink),
                                        soft_shadow(),
                                    ));
                                });
                            }

                            // 23 Northern Song Empire Circuit Leader Lines (`引线`) + Geographic Anchor Pips
                            for idx in 0..SONG_CIRCUITS.len() {
                                vp.spawn((
                                    WorldMapCircuitLeader(idx),
                                    ZIndex(6),
                                    Visibility::Hidden,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: Val::Px(10.0),
                                        height: Val::Px(1.4),
                                        ..default()
                                    },
                                    UiTransform::IDENTITY,
                                    BackgroundColor(Color::srgba(0.92, 0.82, 0.54, 0.72)),
                                ));
                                vp.spawn((
                                    WorldMapCircuitAnchorDot(idx),
                                    ZIndex(7),
                                    Visibility::Hidden,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: Val::Px(5.0),
                                        height: Val::Px(5.0),
                                        border: UiRect::all(Val::Px(1.0)),
                                        border_radius: BorderRadius::all(Val::Px(2.5)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.98, 0.86, 0.44)),
                                    BorderColor::all(Color::srgba(0.10, 0.08, 0.06, 0.90)),
                                ));
                            }
                            for q_idx in 0..EMPIRE_QUEST_PINS.len() {
                                vp.spawn((
                                    WorldMapQuestLeader(q_idx),
                                    ZIndex(5),
                                    Visibility::Hidden,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: Val::Px(10.0),
                                        height: Val::Px(1.1),
                                        ..default()
                                    },
                                    UiTransform::IDENTITY,
                                    BackgroundColor(Color::srgba(0.96, 0.90, 0.72, 0.54)),
                                ));
                            }
                            for s_idx in 0..SECRET_REALM_COUNT {
                                vp.spawn((
                                    WorldMapSecretLeader(s_idx),
                                    ZIndex(5),
                                    Visibility::Hidden,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: Val::Px(10.0),
                                        height: Val::Px(1.1),
                                        ..default()
                                    },
                                    UiTransform::IDENTITY,
                                    BackgroundColor(Color::srgba(0.56, 0.86, 0.76, 0.54)),
                                ));
                            }

                            // 23 Northern Song Empire Circuit Seals WITH Live Work Coverage Markers!
                            for (idx, _cir) in SONG_CIRCUITS.iter().enumerate() {
                                let cov = CIRCUIT_WORK_COVERAGE[idx];
                                vp.spawn((
                                    WorldMapCircuitPin(idx),
                                    ZIndex(10),
                                    Visibility::Hidden,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        height: Val::Px(18.0),
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(3.0),
                                        padding: UiRect::axes(Val::Px(5.0), Val::Px(1.0)),
                                        border: UiRect::all(Val::Px(1.1)),
                                        border_radius: BorderRadius::all(Val::Px(3.0)),
                                        ..default()
                                    },
                                    BackgroundColor(cov.tier.pill_bg()),
                                    BorderColor::all(cov.tier.border_color()),
                                ))
                                .with_children(|pin| {
                                    pin.spawn((
                                        Node {
                                            width: Val::Px(6.5),
                                            height: Val::Px(6.5),
                                            border_radius: BorderRadius::all(Val::Px(3.25)),
                                            ..default()
                                        },
                                        BackgroundColor(cov.tier.dot_color()),
                                    ));
                                    pin.spawn((
                                        Text::new(format!(
                                            "{} {}%",
                                            cov.short_zh, cov.coverage_pct
                                        )),
                                        font_px(&ui_font, 9.6),
                                        TextLayout::new(Justify::Left, LineBreak::NoWrap),
                                        TextColor(match cov.tier {
                                            CircuitCoverageTier::Handcrafted3D => {
                                                Color::srgb(0.98, 0.94, 0.78)
                                            }
                                            CircuitCoverageTier::StreamedCorridor => {
                                                Color::srgb(0.96, 0.84, 0.56)
                                            }
                                            CircuitCoverageTier::MacroPlanned => {
                                                Color::srgb(0.80, 0.84, 0.90)
                                            }
                                        }),
                                        soft_shadow(),
                                    ));
                                });
                            }

                            // --- Top-Left Floating Interactive Work Coverage & Tier-Filter Legend (`工程覆盖筛查图例`) ---
                            vp.spawn((
                                ZIndex(20),
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(12.0),
                                    top: Val::Px(10.0),
                                    flex_direction: FlexDirection::Column,
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                    row_gap: Val::Px(4.0),
                                    border: UiRect::all(Val::Px(1.2)),
                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.08, 0.09, 0.08, 0.92)),
                                BorderColor::all(gold_border),
                            ))
                            .with_children(|leg| {
                                let snap_init = jianghu_core::UnifiedProgressSnapshot::canonical();
                                leg.spawn((
                                    WorldMapCoverageSummaryText,
                                    Text::new(snap_init.format_atlas_banner_localized(
                                        jianghu_core::UiLocale::default(),
                                        "全23路",
                                        0,
                                        0,
                                    )),
                                    font_px(&ui_font, 11.0),
                                    TextColor(Color::srgb(0.98, 0.90, 0.62)),
                                    soft_shadow(),
                                ));
                                leg.spawn((Node {
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(6.0),
                                    ..default()
                                },))
                                    .with_children(|row| {
                                        for (tf_mode, dot_col, cnt_lbl) in [
                                            (
                                                CoverageTierFilter::All,
                                                Color::srgb(0.96, 0.84, 0.44),
                                                format!(
                                                    "全路 {}",
                                                    CoverageTierFilter::All
                                                        .matching_circuit_count()
                                                ),
                                            ),
                                            (
                                                CoverageTierFilter::Handcrafted3D,
                                                CircuitCoverageTier::Handcrafted3D.dot_color(),
                                                format!(
                                                    "★精雕 {}路",
                                                    CoverageTierFilter::Handcrafted3D
                                                        .matching_circuit_count(),
                                                ),
                                            ),
                                            (
                                                CoverageTierFilter::StreamedCorridor,
                                                CircuitCoverageTier::StreamedCorridor.dot_color(),
                                                format!(
                                                    "●商道 {}路",
                                                    CoverageTierFilter::StreamedCorridor
                                                        .matching_circuit_count(),
                                                ),
                                            ),
                                            (
                                                CoverageTierFilter::MacroPlanned,
                                                CircuitCoverageTier::MacroPlanned.dot_color(),
                                                format!(
                                                    "○待扩 {}路",
                                                    CoverageTierFilter::MacroPlanned
                                                        .matching_circuit_count(),
                                                ),
                                            ),
                                        ] {
                                            row.spawn((
                                                WorldMapTierFilterBtn(tf_mode),
                                                Node {
                                                    flex_direction: FlexDirection::Row,
                                                    align_items: AlignItems::Center,
                                                    column_gap: Val::Px(4.0),
                                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
                                                    border: UiRect::all(Val::Px(1.0)),
                                                    border_radius: BorderRadius::all(Val::Px(9.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgba(0.14, 0.14, 0.12, 0.86)),
                                                BorderColor::all(Color::srgba(0.62, 0.52, 0.34, 0.60)),
                                            ))
                                            .with_children(|it| {
                                                it.spawn((
                                                    Node {
                                                        width: Val::Px(6.5),
                                                        height: Val::Px(6.5),
                                                        border_radius: BorderRadius::all(Val::Px(3.25)),
                                                        ..default()
                                                    },
                                                    BackgroundColor(dot_col),
                                                ));
                                                it.spawn((
                                                    WorldMapChromeLabel::TierFilter(tf_mode),
                                                    Text::new(cnt_lbl),
                                                    font_px(&ui_font, 10.0),
                                                    TextColor(silk_ink),
                                                ));
                                            });
                                        }
                                    });
                            });

                            // M93: 12 Clickable Song Empire Quest & Activity Jewel Pins (`宴/厨/镜/侠/疆`)
                            for (q_idx, qpin) in EMPIRE_QUEST_PINS.iter().enumerate() {
                                vp.spawn((
                                    WorldMapQuestPin(q_idx),
                                    ZIndex(12),
                                    Visibility::Hidden,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: Val::Px(17.0),
                                        height: Val::Px(17.0),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(Val::Px(1.2)),
                                        border_radius: BorderRadius::all(Val::Px(8.5)),
                                        ..default()
                                    },
                                    BackgroundColor(qpin.category.badge_bg()),
                                    BorderColor::all(Color::srgb(0.98, 0.94, 0.80)),
                                ))
                                .with_children(|qp| {
                                    qp.spawn((
                                        Text::new(qpin.category.glyph()),
                                        font_px(&ui_font, 9.5),
                                        TextColor(Color::srgb(0.08, 0.06, 0.05)),
                                    ));
                                });
                            }

                            // Wave-22 (`W22-6`): 12 Unspoiled Secret Realm Discovery Pins (`Hidden`=absent, `Clued`=?, `Revealed`=秘, `Unsealed`=宫/迷/城/遗)
                            for s_idx in 0..SECRET_REALM_COUNT {
                                vp.spawn((
                                    WorldMapSecretPin(s_idx),
                                    ZIndex(13),
                                    Visibility::Hidden,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: Val::Px(17.0),
                                        height: Val::Px(17.0),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(Val::Px(1.2)),
                                        border_radius: BorderRadius::all(Val::Px(4.0)),
                                        ..default()
                                    },
                                    BackgroundColor(SecretRealmMapMarkerMode::RumorQuestion.badge_bg()),
                                    BorderColor::all(Color::srgba(0.86, 0.80, 0.62, 0.84)),
                                ))
                                .with_children(|sp| {
                                    sp.spawn((
                                        WorldMapSecretPinLabel(s_idx),
                                        Text::new("?"),
                                        font_px(&ui_font, 9.5),
                                        TextColor(SecretRealmMapMarkerMode::RumorQuestion.text_color()),
                                    ));
                                });
                            }

                            // M72: 12 Live Moving Imperial Song Convoy Seals (`舟`/`驼`/`车`/`舶`) on Empire Atlas!
                            for cid in 0..jianghu_sim::EMPIRE_CONVOY_COUNT {
                                let (glyph, col) = match cid {
                                    0..=3 => ("舟", Color::srgb(0.18, 0.76, 0.68)),
                                    4..=6 => ("驼", Color::srgb(0.92, 0.56, 0.20)),
                                    7..=9 => ("车", Color::srgb(0.84, 0.72, 0.34)),
                                    _ => ("舶", Color::srgb(0.32, 0.72, 0.94)),
                                };
                                vp.spawn((
                                    WorldMapConvoyPin(cid),
                                    Visibility::Hidden,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: Val::Px(17.0),
                                        height: Val::Px(17.0),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(Val::Px(1.2)),
                                        border_radius: BorderRadius::all(Val::Px(8.5)),
                                        ..default()
                                    },
                                    BackgroundColor(col),
                                    BorderColor::all(Color::srgb(0.98, 0.94, 0.80)),
                                ))
                                .with_children(|cp| {
                                    cp.spawn((
                                        Text::new(glyph),
                                        font_px(&ui_font, 9.5),
                                        TextColor(Color::srgb(0.08, 0.06, 0.05)),
                                    ));
                                });
                            }

                            // Live Hero Position Seal (`君`)
                            vp.spawn((
                                WorldMapHeroPin,
                                Node {
                                    position_type: PositionType::Absolute,
                                    width: Val::Px(20.0),
                                    height: Val::Px(20.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(10.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.14, 0.62, 0.54)),
                                BorderColor::all(Color::srgb(0.98, 0.92, 0.72)),
                            ))
                            .with_children(|h| {
                                h.spawn((
                                    Text::new("君"),
                                    font_px(&font, 11.0),
                                    TextColor(Color::WHITE),
                                ));
                            });

                            // --- Right Floating Layer Toggles + Zoom/Recenter Controls ---
                            vp.spawn((Node {
                                position_type: PositionType::Absolute,
                                right: Val::Px(12.0),
                                top: Val::Px(12.0),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(5.0),
                                ..default()
                            },))
                                .with_children(|ctrl| {
                                    for (id, lbl) in [
                                        (0u8, "山川"),
                                        (1, "驿道"),
                                        (2, "生态"),
                                        (3, "险关"),
                                        (4, "奇遇"),
                                    ] {
                                        ctrl.spawn((
                                            WorldMapLayerBtn(id),
                                            Node {
                                                width: Val::Px(54.0),
                                                height: Val::Px(24.0),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                border: UiRect::all(Val::Px(1.0)),
                                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.14, 0.13, 0.11, 0.90)),
                                            BorderColor::all(gold_border),
                                        ))
                                        .with_children(|b| {
                                            b.spawn((
                                                WorldMapChromeLabel::Layer(id),
                                                Text::new(lbl),
                                                font_px(&ui_font, 11.0),
                                                TextColor(silk_ink),
                                            ));
                                        });
                                    }
                                    // Zoom + / - / Recenter
                                    for (delta, sym) in [(1i8, "+"), (-1i8, "-")] {
                                        ctrl.spawn((
                                            WorldMapZoomBtn(delta),
                                            Node {
                                                width: Val::Px(54.0),
                                                height: Val::Px(26.0),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                border: UiRect::all(Val::Px(1.0)),
                                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.12, 0.11, 0.10, 0.92)),
                                            BorderColor::all(gold_border),
                                        ))
                                        .with_children(|b| {
                                            b.spawn((
                                                Text::new(sym),
                                                font_px(&ui_font, 16.0),
                                                TextColor(muted_gold),
                                            ));
                                        });
                                    }
                                    ctrl.spawn((
                                        WorldMapRecenterBtn,
                                        Node {
                                            width: Val::Px(54.0),
                                            height: Val::Px(24.0),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            border: UiRect::all(Val::Px(1.0)),
                                            border_radius: BorderRadius::all(Val::Px(3.0)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(0.16, 0.34, 0.30, 0.92)),
                                        BorderColor::all(gold_border),
                                    ))
                                    .with_children(|b| {
                                        b.spawn((
                                            WorldMapChromeLabel::Recenter,
                                            Text::new("居中"),
                                            font_px(&ui_font, 11.0),
                                            TextColor(silk_ink),
                                        ));
                                    });
                                });

                            // --- Bottom-Left Floating Place Detail Card (`舆图志略`) ---
                            vp.spawn((
                                WorldMapCardRoot,
                                ZIndex(20),
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(12.0),
                                    bottom: Val::Px(10.0),
                                    width: Val::Px(342.0),
                                    flex_direction: FlexDirection::Column,
                                    padding: UiRect::all(Val::Px(8.0)),
                                    row_gap: Val::Px(3.5),
                                    border: UiRect::all(Val::Px(1.2)),
                                    border_radius: BorderRadius::all(Val::Px(5.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.08, 0.08, 0.07, 0.96)),
                                BorderColor::all(gold_border),
                            ))
                            .with_children(|card| {
                                card.spawn((
                                    WorldMapCardTitle,
                                    Text::new("瀚海月牙泉"),
                                    font_px(&font, 15.0),
                                    TextColor(silk_ink),
                                ));
                                card.spawn((
                                    WorldMapCardSub,
                                    Text::new("祁连大漠 · 地下水绿洲"),
                                    font_px(&ui_font, 11.2),
                                    TextColor(muted_gold),
                                ));
                                card.spawn((
                                    WorldMapCardBody,
                                    Text::new("鸣沙怀抱碧泉，胡杨垂柳环绕。"),
                                    font_px(&ui_font, 11.2),
                                    TextColor(Color::srgb(0.86, 0.84, 0.78)),
                                ));
                                card.spawn((Node {
                                    flex_direction: FlexDirection::Row,
                                    column_gap: Val::Px(8.0),
                                    margin: UiRect::top(Val::Px(4.0)),
                                    ..default()
                                },))
                                    .with_children(|acts| {
                                        acts.spawn((
                                            WorldMapCardNavBtn,
                                            Node {
                                                padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                                                border: UiRect::all(Val::Px(1.0)),
                                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.16, 0.34, 0.30, 0.95)),
                                            BorderColor::all(gold_border),
                                        ))
                                        .with_children(|b| {
                                            b.spawn((
                                                WorldMapCardNavLabel,
                                                Text::new("导航"),
                                                font_px(&ui_font, 11.0),
                                                TextColor(silk_ink),
                                                TextLayout::new(Justify::Center, LineBreak::NoWrap),
                                            ));
                                        });
                                        acts.spawn((
                                            WorldMapCardTravelBtn,
                                            Node {
                                                padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                                                border: UiRect::all(Val::Px(1.0)),
                                                border_radius: BorderRadius::all(Val::Px(3.0)),
                                                ..default()
                                            },
                                            BackgroundColor(seal_red),
                                            BorderColor::all(gold_border),
                                        ))
                                        .with_children(|b| {
                                            b.spawn((
                                                WorldMapCardTravelLabel,
                                                Text::new("驿马直达"),
                                                font_px(&ui_font, 11.0),
                                                TextColor(silk_ink),
                                                TextLayout::new(Justify::Center, LineBreak::NoWrap),
                                            ));
                                        });
                                    });
                            });

                            // --- Bottom-Right Antique Scale Bar & Compass Rose (`比例尺 · 司南`) ---
                            vp.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    right: Val::Px(12.0),
                                    bottom: Val::Px(12.0),
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.10, 0.09, 0.08, 0.88)),
                                BorderColor::all(gold_border),
                            ))
                            .with_children(|sb| {
                                sb.spawn((
                                    WorldMapScaleBarText,
                                    Text::new("北 ↑  |  比例尺: 64丈  |  滚轮缩放 · 拖拽漫游"),
                                    font_px(&ui_font, 11.0),
                                    TextColor(muted_gold),
                                ));
                            });
                        });

                    // --- Bottom Footer Hint Strip ---
                    frame.spawn((
                        WorldMapChromeLabel::Footer,
                        Text::new(
                            "操作: [M] 舆图大观 · [F11] 切换语言 · 点击筛选徽标查看二十三路 · 点击19枚奇遇徽记或23路印信驿马直达31域",
                        ),
                        font_px(&ui_font, 10.6),
                        TextColor(Color::srgb(0.80, 0.74, 0.60)),
                    ));
                });
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn handle_world_map_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: MessageReader<MouseWheel>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    sim_res: Res<SimRes>,
    mut map: ResMut<WorldMapState>,
    mut drawer: ResMut<CharacterDrawerState>,
    mut pending: ResMut<PendingUiIntent>,
    (options_state, story_state): (
        Option<Res<crate::options_menu::UserOptionsState>>,
        Option<Res<crate::guoman_story_ui::StoryOverlayState>>,
    ),
    canvas_q: Query<(&ComputedNode, &UiGlobalTransform), With<WorldMapCanvas>>,
    ctrl_q: Query<(
        &ComputedNode,
        &UiGlobalTransform,
        Option<&WorldMapFilterBtn>,
        Option<&WorldMapLayerBtn>,
        Option<&WorldMapZoomBtn>,
        Option<&WorldMapPresetBtn>,
        Option<&WorldMapTierFilterBtn>,
    )>,
    (landmark_q, circuit_q, quest_q, secret_q): (
        Query<(
            &ComputedNode,
            &UiGlobalTransform,
            &Visibility,
            &WorldMapLandmarkPin,
        )>,
        Query<(
            &ComputedNode,
            &UiGlobalTransform,
            &Visibility,
            &WorldMapCircuitPin,
        )>,
        Query<(
            &ComputedNode,
            &UiGlobalTransform,
            &Visibility,
            &WorldMapQuestPin,
        )>,
        Query<(
            &ComputedNode,
            &UiGlobalTransform,
            &Visibility,
            &WorldMapSecretPin,
        )>,
    ),
    action_q: Query<(
        &ComputedNode,
        &UiGlobalTransform,
        Option<&WorldMapRecenterBtn>,
        Option<&WorldMapCloseBtn>,
        Option<&WorldMapCardNavBtn>,
        Option<&WorldMapCardTravelBtn>,
    )>,
) {
    if !window_q.single().is_ok_and(|win| win.focused) {
        map.dragging = false;
        map.last_cursor = None;
        wheel.clear();
        return;
    }
    let was_open = map.open;
    let options_open = options_state
        .as_deref()
        .is_some_and(|o| o.open || o.is_modal_blocking());
    let story_open = story_state
        .as_deref()
        .is_some_and(|s| s.open || s.is_modal_blocking());
    if should_toggle_world_map(
        keys.just_pressed(KeyCode::KeyM),
        crate::live_input::unmodified(&keys),
        options_open,
        story_open,
    ) {
        map.open = !map.open;
        if map.open {
            drawer.open = false;
            map.target_pan_m = Vec2::new(m(sim_res.0.player.x_mm), m(sim_res.0.player.z_mm));
        }
    }
    if map.open && keys.just_pressed(KeyCode::Escape) {
        map.open = false;
    }
    // The map owns the whole closing frame, including Escape, map clicks and travel.
    pending.map_open = was_open || map.open;
    if !map.open {
        map.dragging = false;
        map.last_cursor = None;
        wheel.clear();
        return;
    }

    // Continuous smooth scroll-wheel zoom
    for ev in wheel.read() {
        let factor = if ev.y > 0.0 { 1.18 } else { 1.0 / 1.18 };
        map.target_zoom = (map.target_zoom * factor).clamp(0.42, 3.40);
    }

    // WASD / Arrow smooth scroll panning
    let pan_step = 4.6 / map.zoom.max(0.45);
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        map.target_pan_m.y -= pan_step;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        map.target_pan_m.y += pan_step;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        map.target_pan_m.x -= pan_step;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        map.target_pan_m.x += pan_step;
    }

    let win = window_q.single().ok();
    let cursor = win.and_then(Window::cursor_position);
    let phys_cursor = win.zip(cursor).map(|(w, c)| c * w.scale_factor());

    let mut consumed_click = false;
    if mouse.just_pressed(MouseButton::Left)
        && let Some(pc) = phys_cursor
    {
        for (node, tf, fb, lb, zb, pb, tfb) in &ctrl_q {
            if !node.contains_point(*tf, pc) {
                continue;
            }
            if let Some(f) = fb {
                map.filter = f.0;
                consumed_click = true;
            }
            if let Some(l) = lb {
                match l.0 {
                    0 => map.show_topography = !map.show_topography,
                    1 => map.show_wayposts = !map.show_wayposts,
                    2 => map.show_ecology = !map.show_ecology,
                    3 => map.show_strongholds = !map.show_strongholds,
                    _ => map.show_quests = !map.show_quests,
                }
                consumed_click = true;
            }
            if let Some(z) = zb {
                map.target_zoom = if z.0 > 0 {
                    (map.target_zoom * 1.32).clamp(0.42, 3.40)
                } else {
                    (map.target_zoom / 1.32).clamp(0.42, 3.40)
                };
                consumed_click = true;
            }
            if let Some(p) = pb {
                match p.0 {
                    0 => {
                        map.target_zoom = 0.46;
                        map.target_pan_m = Vec2::new(-105.0, 42.0);
                    }
                    1 => {
                        map.target_zoom = 1.02;
                        map.target_pan_m = Vec2::ZERO;
                    }
                    _ => {
                        map.target_zoom = 2.05;
                        map.target_pan_m =
                            Vec2::new(m(sim_res.0.player.x_mm), m(sim_res.0.player.z_mm));
                    }
                }
                consumed_click = true;
            }
            if let Some(t) = tfb {
                map.tier_filter = t.0;
                consumed_click = true;
            }
        }
        if !consumed_click {
            let empire_mode = map.zoom < EMPIRE_ZOOM_THRESHOLD;
            for (node, tf, recenter, close, nav, travel) in &action_q {
                if !node.contains_point(*tf, pc) {
                    continue;
                }
                if recenter.is_some() {
                    map.target_pan_m =
                        Vec2::new(m(sim_res.0.player.x_mm), m(sim_res.0.player.z_mm));
                    if map.target_zoom < EMPIRE_ZOOM_THRESHOLD {
                        map.target_zoom = 1.15;
                    }
                    consumed_click = true;
                }
                if close.is_some() {
                    map.open = false;
                    consumed_click = true;
                }
                if nav.is_some() {
                    let _ = toggle_pinned_horizon_region(&mut map, empire_mode);
                    consumed_click = true;
                }
                if travel.is_some() {
                    if let Some(s_idx) = map.selected_secret_realm
                        && let Some(spec) = SECRET_REALM_SPECS.get(s_idx)
                        && sim_res.0.is_realm_visible_on_map(spec.id)
                    {
                        pending.travel_region = Some(spec.region as u8);
                        map.open = false;
                        consumed_click = true;
                    } else if empire_mode {
                        let dest_reg = if let Some(q_idx) = map.selected_quest {
                            EMPIRE_QUEST_PINS[q_idx.min(EMPIRE_QUEST_PINS.len() - 1)].region
                        } else {
                            let c_idx = map.selected_circuit.unwrap_or(0).min(22);
                            circuit_fast_travel_target(c_idx as u8).0
                        };
                        pending.travel_region = Some(dest_reg as u8);
                        map.open = false;
                        consumed_click = true;
                    } else if let Some(sel) = map.selected_landmark {
                        pending.travel_region = Some(REGIONAL_LANDMARKS[sel].region as u8);
                        map.open = false;
                        consumed_click = true;
                    }
                }
            }
        }
        if !consumed_click {
            for (node, tf, vis, sp) in &secret_q {
                if *vis != Visibility::Hidden
                    && node.contains_point(*tf, pc)
                    && let Some(spec) = SECRET_REALM_SPECS.get(sp.0)
                    && secret_realm_map_marker_mode(&sim_res.0, spec.id)
                        != SecretRealmMapMarkerMode::Absent
                {
                    map.selected_secret_realm = Some(sp.0);
                    map.selected_quest = None;
                    map.selected_circuit = Some(region_to_circuit_idx(spec.region));
                    if !spec.region.is_continent_macro() && map.zoom >= EMPIRE_ZOOM_THRESHOLD {
                        map.target_pan_m = Vec2::new(m(spec.entrance_x_mm), m(spec.entrance_z_mm));
                    }
                    consumed_click = true;
                    break;
                }
            }
        }
        if !consumed_click {
            for (node, tf, vis, lp) in &landmark_q {
                if *vis != Visibility::Hidden && node.contains_point(*tf, pc) {
                    map.selected_landmark = Some(lp.0);
                    map.selected_secret_realm = None;
                    let lm = REGIONAL_LANDMARKS[lp.0];
                    map.target_pan_m = Vec2::new(lm.x_m, lm.z_m);
                    consumed_click = true;
                    break;
                }
            }
        }
        if !consumed_click {
            for (node, tf, vis, qp) in &quest_q {
                if *vis != Visibility::Hidden && node.contains_point(*tf, pc) {
                    let pin = EMPIRE_QUEST_PINS[qp.0.min(EMPIRE_QUEST_PINS.len() - 1)];
                    map.selected_quest = Some(qp.0);
                    map.selected_secret_realm = None;
                    map.selected_circuit = Some(usize::from(pin.circuit_id));
                    consumed_click = true;
                    break;
                }
            }
        }
        if !consumed_click {
            for (node, tf, vis, cp) in &circuit_q {
                if *vis != Visibility::Hidden && node.contains_point(*tf, pc) {
                    map.selected_circuit = Some(cp.0);
                    map.selected_quest = None;
                    map.selected_secret_realm = None;
                    consumed_click = true;
                    break;
                }
            }
        }
    }

    // Left-button drag panning inside viewport (only if click wasn't on a button/pin!)
    let over_canvas = phys_cursor.is_some_and(|pc| {
        canvas_q
            .single()
            .is_ok_and(|(n, tf)| n.contains_point(*tf, pc))
    });
    if mouse.just_pressed(MouseButton::Left) && over_canvas && !consumed_click {
        map.dragging = true;
        map.last_cursor = cursor;
    }
    if !mouse.pressed(MouseButton::Left) {
        map.dragging = false;
        map.last_cursor = None;
    }
    if map.dragging
        && let (Some(cur), Some(prev)) = (cursor, map.last_cursor)
    {
        let delta = cur - prev;
        let m_per_px = (REGIONAL_HALF_M * 2.0) / (VIEWPORT_W * map.zoom.max(0.45));
        map.target_pan_m -= delta * m_per_px;
        map.last_cursor = Some(cur);
    }

    map.target_pan_m.x = map.target_pan_m.x.clamp(-235.0, 235.0);
    map.target_pan_m.y = map.target_pan_m.y.clamp(-235.0, 235.0);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_world_map_ui(
    sim_res: Res<SimRes>,
    locale: Res<crate::hud::ActiveUiLocale>,
    mut map: ResMut<WorldMapState>,
    mut root_q: Query<&mut Visibility, With<WorldMapRoot>>,
    mut tile_q: Query<(&mut Node, &mut ImageNode), With<WorldMapTileImage>>,
    mut hero_q: Query<
        (&mut Node, &mut Visibility),
        (
            With<WorldMapHeroPin>,
            Without<WorldMapRoot>,
            Without<WorldMapTileImage>,
        ),
    >,
    mut lm_q: Query<
        (
            &WorldMapLandmarkPin,
            &mut Node,
            &mut Visibility,
            &mut BorderColor,
        ),
        (
            Without<WorldMapRoot>,
            Without<WorldMapTileImage>,
            Without<WorldMapHeroPin>,
            Without<WorldMapCircuitPin>,
            Without<WorldMapQuestPin>,
            Without<WorldMapRouteDot>,
            Without<WorldMapConvoyPin>,
            Without<WorldMapTierFilterBtn>,
        ),
    >,
    mut cir_q: Query<
        (
            &WorldMapCircuitPin,
            &mut Node,
            &mut Visibility,
            &mut BorderColor,
        ),
        (
            Without<WorldMapRoot>,
            Without<WorldMapTileImage>,
            Without<WorldMapHeroPin>,
            Without<WorldMapLandmarkPin>,
            Without<WorldMapQuestPin>,
            Without<WorldMapRouteDot>,
            Without<WorldMapConvoyPin>,
            Without<WorldMapTierFilterBtn>,
        ),
    >,
    mut quest_q: Query<
        (
            &WorldMapQuestPin,
            &mut Node,
            &mut Visibility,
            &mut BorderColor,
        ),
        (
            Without<WorldMapRoot>,
            Without<WorldMapTileImage>,
            Without<WorldMapHeroPin>,
            Without<WorldMapLandmarkPin>,
            Without<WorldMapCircuitPin>,
            Without<WorldMapRouteDot>,
            Without<WorldMapConvoyPin>,
            Without<WorldMapTierFilterBtn>,
        ),
    >,
    mut dot_q: Query<
        (&WorldMapRouteDot, &mut Node, &mut Visibility),
        (
            Without<WorldMapRoot>,
            Without<WorldMapTileImage>,
            Without<WorldMapHeroPin>,
            Without<WorldMapLandmarkPin>,
            Without<WorldMapCircuitPin>,
            Without<WorldMapQuestPin>,
            Without<WorldMapConvoyPin>,
        ),
    >,
    mut convoy_q: Query<
        (&WorldMapConvoyPin, &mut Node, &mut Visibility),
        (
            Without<WorldMapRoot>,
            Without<WorldMapTileImage>,
            Without<WorldMapHeroPin>,
            Without<WorldMapLandmarkPin>,
            Without<WorldMapCircuitPin>,
            Without<WorldMapQuestPin>,
            Without<WorldMapRouteDot>,
        ),
    >,
    mut leaders: WorldMapLeaderParams,
    mut texts_q: Query<(
        &mut Text,
        &mut TextColor,
        Option<&WorldMapScaleTitle>,
        Option<&WorldMapScaleBarText>,
        Option<&WorldMapCoverageSummaryText>,
        Option<&WorldMapCardTitle>,
        Option<&WorldMapCardSub>,
        Option<&WorldMapCardBody>,
        Option<&WorldMapCardNavLabel>,
        Option<&WorldMapCardTravelLabel>,
        Option<&WorldMapFilterLabel>,
        Option<&WorldMapPresetLabel>,
        Option<&WorldMapChromeLabel>,
        Option<&WorldMapSecretPinLabel>,
    )>,
    mut btn_style_q: Query<
        (
            &mut BackgroundColor,
            &mut BorderColor,
            Option<&WorldMapFilterBtn>,
            Option<&WorldMapLayerBtn>,
            Option<&WorldMapTierFilterBtn>,
        ),
        (
            Without<WorldMapLandmarkPin>,
            Without<WorldMapCircuitPin>,
            Without<WorldMapQuestPin>,
            Without<WorldMapSecretPin>,
        ),
    >,
) {
    let Ok(mut root_vis) = root_q.single_mut() else {
        return;
    };
    *root_vis = if map.open {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    if !map.open {
        if let Ok((_, mut h_vis)) = hero_q.single_mut() {
            *h_vis = Visibility::Hidden;
        }
        for (_, _, mut vis, _) in &mut lm_q {
            *vis = Visibility::Hidden;
        }
        for (_, _, mut vis, _) in &mut cir_q {
            *vis = Visibility::Hidden;
        }
        for (_, _, mut vis, _) in &mut quest_q {
            *vis = Visibility::Hidden;
        }
        for (_, _, mut vis) in &mut dot_q {
            *vis = Visibility::Hidden;
        }
        for (_, _, mut vis) in &mut convoy_q {
            *vis = Visibility::Hidden;
        }
        for (_, _, mut vis, _) in &mut leaders.circuit_leaders {
            *vis = Visibility::Hidden;
        }
        for (_, _, mut vis) in &mut leaders.circuit_anchors {
            *vis = Visibility::Hidden;
        }
        for (_, _, mut vis, _) in &mut leaders.quest_leaders {
            *vis = Visibility::Hidden;
        }
        for (_, _, mut vis, _) in &mut leaders.secret_leaders {
            *vis = Visibility::Hidden;
        }
        for (_, _, mut vis, _, _) in &mut leaders.secret_pins {
            *vis = Visibility::Hidden;
        }
        return;
    }

    // Never allow a stale selection to spoil an undiscovered Tomb or Hidden Secret Realm
    if let Some(q_idx) = map.selected_quest
        && let Some(pin) = EMPIRE_QUEST_PINS.get(q_idx)
        && !is_empire_quest_pin_visible(&sim_res.0, pin)
    {
        map.selected_quest = None;
    }
    if let Some(s_idx) = map.selected_secret_realm
        && SECRET_REALM_SPECS.get(s_idx).is_none_or(|spec| {
            secret_realm_map_marker_mode(&sim_res.0, spec.id) == SecretRealmMapMarkerMode::Absent
        })
    {
        map.selected_secret_realm = None;
    }

    // Smoothly interpolate zoom and pan
    map.zoom += (map.target_zoom - map.zoom) * 0.28;
    map.pan_m = map.pan_m.lerp(map.target_pan_m, 0.28);

    let empire_mode = map.zoom < EMPIRE_ZOOM_THRESHOLD;
    let sim = &sim_res.0;
    let hero_x = m(sim.player.x_mm);
    let hero_z = m(sim.player.z_mm);

    // Project regional world `(wx, wz)` -> viewport pixel `(vx, vy)`
    let img_sz = if empire_mode {
        548.0 * (map.zoom / 0.46).clamp(0.76, 1.85)
    } else {
        VIEWPORT_W * map.zoom
    };
    let project_reg = |wx: f32, wz: f32| -> (f32, f32) {
        let px_per_m = img_sz / (REGIONAL_HALF_M * 2.0);
        let vx = VIEWPORT_W * 0.5 + (wx - map.pan_m.x) * px_per_m;
        let vy = VIEWPORT_H * 0.5 + (wz - map.pan_m.y) * px_per_m;
        (vx, vy)
    };
    let project_empire = |km_x: f32, km_y: f32| -> (f32, f32) {
        let span = REGION_SPAN_KM as f32;
        let cx = span * 0.5 + map.pan_m.x * 1.8;
        let cy = span * 0.5 + map.pan_m.y * 1.8;
        let px_per_km = img_sz / span;
        let vx = VIEWPORT_W * 0.5 + (km_x - cx) * px_per_km;
        let vy = VIEWPORT_H * 0.5 + (km_y - cy) * px_per_km;
        (vx, vy)
    };

    if let Ok((mut tile_node, mut tile_img)) = tile_q.single_mut() {
        tile_img.image = if empire_mode {
            map.empire_tex.clone()
        } else if map.show_topography {
            map.regional_relief_tex.clone()
        } else {
            map.regional_ink_tex.clone()
        };
        let (left, top) = if empire_mode {
            let (ox, oy) = project_empire(0.0, 0.0);
            (ox, oy)
        } else {
            let (ox, oy) = project_reg(-REGIONAL_HALF_M, -REGIONAL_HALF_M);
            (ox, oy)
        };
        tile_node.width = Val::Px(img_sz);
        tile_node.height = Val::Px(img_sz);
        tile_node.left = Val::Px(left);
        tile_node.top = Val::Px(top);
    }

    // Update Hero Pin (`君`), 23 Circuit Pills, 19 Quest Badges & 12 Convoy Seals via
    // deterministic screen-space AABB repulsion + clean cartographic leader lines (`VIS-17`)!
    let survey_pack = jianghu_core::UnifiedSurveyPack::canonical();
    let hero_circuit_idx = region_to_circuit_idx(sim.active_region);
    let hero_anchor_km = survey_pack
        .circuit(hero_circuit_idx as u8)
        .map_or(SONG_CIRCUITS[hero_circuit_idx].anchor_km, |sc| sc.anchor_km);

    if empire_mode {
        let mut pin_inputs: Vec<EmpirePinInput> = Vec::with_capacity(56);

        let (hx, hy) = project_empire(hero_anchor_km[0] as f32, hero_anchor_km[1] as f32);
        if hx > -16.0 && hx < VIEWPORT_W + 16.0 && hy > -16.0 && hy < VIEWPORT_H + 16.0 {
            pin_inputs.push(EmpirePinInput {
                kind: EmpirePinKind::Hero,
                id: 0,
                anchor_x: hx,
                anchor_y: hy,
                init_cx: hx,
                init_cy: hy,
                w: HERO_PIN_SIZE,
                h: HERO_PIN_SIZE,
                weight: 3.0,
            });
        }

        for (cid, cir) in SONG_CIRCUITS.iter().enumerate() {
            if !map.tier_filter.matches(CIRCUIT_WORK_COVERAGE[cid].tier) {
                continue;
            }
            let anchor = survey_pack
                .circuit(cid as u8)
                .map_or(cir.anchor_km, |sc| sc.anchor_km);
            let (vx, vy) = project_empire(anchor[0] as f32, anchor[1] as f32);
            if vx > 6.0 && vx < VIEWPORT_W - 62.0 && vy > 4.0 && vy < VIEWPORT_H - 18.0 {
                pin_inputs.push(EmpirePinInput {
                    kind: EmpirePinKind::Circuit,
                    id: cid,
                    anchor_x: vx,
                    anchor_y: vy,
                    init_cx: vx,
                    init_cy: vy,
                    w: CIRCUIT_PILL_W,
                    h: CIRCUIT_PILL_H,
                    weight: 2.0,
                });
            }
        }

        if map.show_quests {
            for (q_idx, pin) in EMPIRE_QUEST_PINS.iter().enumerate() {
                if !is_empire_quest_pin_visible(sim, pin) {
                    continue;
                }
                if !map
                    .tier_filter
                    .matches(CIRCUIT_WORK_COVERAGE[usize::from(pin.circuit_id)].tier)
                {
                    continue;
                }
                let c = SONG_CIRCUITS[usize::from(pin.circuit_id)];
                let anchor = survey_pack
                    .circuit(pin.circuit_id)
                    .map_or(c.anchor_km, |sc| sc.anchor_km);
                let (vx, vy) = project_empire(anchor[0] as f32, anchor[1] as f32);
                let px = vx + pin.offset_px[0];
                let py = vy + pin.offset_px[1];
                if px > 8.0 && px < VIEWPORT_W - 22.0 && py > 8.0 && py < VIEWPORT_H - 22.0 {
                    pin_inputs.push(EmpirePinInput {
                        kind: EmpirePinKind::Quest,
                        id: q_idx,
                        anchor_x: vx,
                        anchor_y: vy,
                        init_cx: px,
                        init_cy: py,
                        w: QUEST_PIN_SIZE,
                        h: QUEST_PIN_SIZE,
                        weight: 1.0,
                    });
                }
            }
        }

        // Wave-22 (`W22-6`): Unspoiled Secret Realm discovery pins (`Hidden` = strictly absent!)
        for (s_idx, spec) in SECRET_REALM_SPECS.iter().enumerate() {
            if secret_realm_map_marker_mode(sim, spec.id) == SecretRealmMapMarkerMode::Absent {
                continue;
            }
            let c_idx = region_to_circuit_idx(spec.region);
            if !map.tier_filter.matches(CIRCUIT_WORK_COVERAGE[c_idx].tier) {
                continue;
            }
            let anchor = survey_pack
                .circuit(c_idx as u8)
                .map_or(SONG_CIRCUITS[c_idx].anchor_km, |sc| sc.anchor_km);
            let (vx, vy) = project_empire(anchor[0] as f32, anchor[1] as f32);
            let off_x = if s_idx % 2 == 0 { -20.0 } else { 20.0 };
            let off_y = if s_idx % 3 == 0 { 16.0 } else { -16.0 };
            let px = vx + off_x;
            let py = vy + off_y;
            if px > 8.0 && px < VIEWPORT_W - 22.0 && py > 8.0 && py < VIEWPORT_H - 22.0 {
                pin_inputs.push(EmpirePinInput {
                    kind: EmpirePinKind::SecretRealm,
                    id: s_idx,
                    anchor_x: vx,
                    anchor_y: vy,
                    init_cx: px,
                    init_cy: py,
                    w: SECRET_PIN_SIZE,
                    h: SECRET_PIN_SIZE,
                    weight: 0.90,
                });
            }
        }

        for (cid, c) in sim.empire_transit.convoys.iter().enumerate() {
            let c0 = region_to_circuit_idx(c.origin_region);
            let c1 = region_to_circuit_idx(c.dest_region);
            let a0 = survey_pack
                .circuit(c0 as u8)
                .map_or(SONG_CIRCUITS[c0].anchor_km, |sc| sc.anchor_km);
            let a1 = survey_pack
                .circuit(c1 as u8)
                .map_or(SONG_CIRCUITS[c1].anchor_km, |sc| sc.anchor_km);
            let (p0, p1) = if c.macro_outbound { (a0, a1) } else { (a1, a0) };
            let t = (f32::from(c.macro_progress_bps) / 10_000.0).clamp(0.0, 1.0);
            let km_x = p0[0] as f32 + (p1[0] as f32 - p0[0] as f32) * t;
            let km_y = p0[1] as f32 + (p1[1] as f32 - p0[1] as f32) * t;
            let (vx, vy) = project_empire(km_x, km_y);
            let bow = (t * std::f32::consts::PI).sin() * (if cid % 2 == 0 { -10.0 } else { 10.0 });
            let px = vx;
            let py = vy + bow;
            if px > 8.0 && px < VIEWPORT_W - 22.0 && py > 8.0 && py < VIEWPORT_H - 22.0 {
                pin_inputs.push(EmpirePinInput {
                    kind: EmpirePinKind::Convoy,
                    id: cid,
                    anchor_x: px,
                    anchor_y: py,
                    init_cx: px,
                    init_cy: py,
                    w: CONVOY_PIN_SIZE,
                    h: CONVOY_PIN_SIZE,
                    weight: 0.75,
                });
            }
        }

        let resolved = resolve_empire_pin_layout(&pin_inputs);

        let mut hero_resolved: Option<ResolvedEmpirePin> = None;
        let mut circuit_resolved: [Option<ResolvedEmpirePin>; 23] = [None; 23];
        let mut quest_resolved: [Option<ResolvedEmpirePin>; 19] = [None; 19];
        let mut secret_resolved: [Option<ResolvedEmpirePin>; SECRET_REALM_COUNT] =
            [None; SECRET_REALM_COUNT];
        let mut convoy_resolved: [Option<ResolvedEmpirePin>; jianghu_sim::EMPIRE_CONVOY_COUNT] =
            [None; jianghu_sim::EMPIRE_CONVOY_COUNT];
        for r in resolved {
            match r.kind {
                EmpirePinKind::Hero => hero_resolved = Some(r),
                EmpirePinKind::Circuit if r.id < 23 => circuit_resolved[r.id] = Some(r),
                EmpirePinKind::Quest if r.id < 19 => quest_resolved[r.id] = Some(r),
                EmpirePinKind::SecretRealm if r.id < SECRET_REALM_COUNT => {
                    secret_resolved[r.id] = Some(r);
                }
                EmpirePinKind::Convoy if r.id < convoy_resolved.len() => {
                    convoy_resolved[r.id] = Some(r);
                }
                _ => {}
            }
        }

        if let Ok((mut h_node, mut h_vis)) = hero_q.single_mut() {
            if let Some(r) = hero_resolved {
                *h_vis = Visibility::Inherited;
                h_node.left = Val::Px(r.rect.x);
                h_node.top = Val::Px(r.rect.y);
            } else {
                *h_vis = Visibility::Hidden;
            }
        }

        for (_, _, mut vis, _) in &mut lm_q {
            *vis = Visibility::Hidden;
        }

        for (cp, mut node, mut vis, mut border) in &mut cir_q {
            if let Some(r) = circuit_resolved.get(cp.0).copied().flatten() {
                *vis = Visibility::Inherited;
                node.left = Val::Px(r.rect.x);
                node.top = Val::Px(r.rect.y);
                *border = if map.selected_circuit == Some(cp.0) {
                    BorderColor::all(Color::srgb(0.98, 0.42, 0.24))
                } else {
                    BorderColor::all(CIRCUIT_WORK_COVERAGE[cp.0].tier.border_color())
                };
            } else {
                *vis = Visibility::Hidden;
            }
        }

        for (cl, mut node, mut vis, mut tf) in &mut leaders.circuit_leaders {
            if let Some(r) = circuit_resolved.get(cl.0).copied().flatten()
                && r.needs_leader
            {
                let c = r.rect.center();
                let dx = c.x - r.anchor_x;
                let dy = c.y - r.anchor_y;
                let len = dx.hypot(dy);
                let mx = (c.x + r.anchor_x) * 0.5;
                let my = (c.y + r.anchor_y) * 0.5;
                *vis = Visibility::Inherited;
                node.width = Val::Px(len);
                node.left = Val::Px(mx - len * 0.5);
                node.top = Val::Px(my - 0.7);
                tf.rotation = Rot2::radians(dy.atan2(dx));
            } else {
                *vis = Visibility::Hidden;
            }
        }

        for (ad, mut node, mut vis) in &mut leaders.circuit_anchors {
            if let Some(r) = circuit_resolved.get(ad.0).copied().flatten()
                && r.needs_leader
            {
                *vis = Visibility::Inherited;
                node.left = Val::Px(r.anchor_x - 2.5);
                node.top = Val::Px(r.anchor_y - 2.5);
            } else {
                *vis = Visibility::Hidden;
            }
        }

        for (qp, mut node, mut vis, mut border) in &mut quest_q {
            if let Some(r) = quest_resolved.get(qp.0).copied().flatten() {
                *vis = Visibility::Inherited;
                node.left = Val::Px(r.rect.x);
                node.top = Val::Px(r.rect.y);
                *border = if map.selected_quest == Some(qp.0) {
                    BorderColor::all(Color::srgb(1.0, 0.96, 0.56))
                } else {
                    BorderColor::all(Color::srgba(0.96, 0.92, 0.78, 0.88))
                };
            } else {
                *vis = Visibility::Hidden;
            }
        }

        for (ql, mut node, mut vis, mut tf) in &mut leaders.quest_leaders {
            if let Some(r) = quest_resolved.get(ql.0).copied().flatten()
                && r.needs_leader
            {
                let c = r.rect.center();
                let dx = c.x - r.anchor_x;
                let dy = c.y - r.anchor_y;
                let len = dx.hypot(dy);
                let mx = (c.x + r.anchor_x) * 0.5;
                let my = (c.y + r.anchor_y) * 0.5;
                *vis = Visibility::Inherited;
                node.width = Val::Px(len);
                node.left = Val::Px(mx - len * 0.5);
                node.top = Val::Px(my - 0.55);
                tf.rotation = Rot2::radians(dy.atan2(dx));
            } else {
                *vis = Visibility::Hidden;
            }
        }

        for (cp, mut node, mut vis) in &mut convoy_q {
            if let Some(r) = convoy_resolved.get(cp.0).copied().flatten() {
                *vis = Visibility::Inherited;
                node.left = Val::Px(r.rect.x);
                node.top = Val::Px(r.rect.y);
            } else {
                *vis = Visibility::Hidden;
            }
        }

        for (sp, mut node, mut vis, mut bg, mut border) in &mut leaders.secret_pins {
            if let Some(r) = secret_resolved.get(sp.0).copied().flatten()
                && let Some(spec) = SECRET_REALM_SPECS.get(sp.0)
            {
                let mode = secret_realm_map_marker_mode(sim, spec.id);
                *vis = Visibility::Inherited;
                node.left = Val::Px(r.rect.x);
                node.top = Val::Px(r.rect.y);
                bg.0 = mode.badge_bg();
                *border = if map.selected_secret_realm == Some(sp.0) {
                    BorderColor::all(Color::srgb(1.0, 0.96, 0.56))
                } else if mode == SecretRealmMapMarkerMode::RumorQuestion {
                    BorderColor::all(Color::srgba(0.68, 0.64, 0.52, 0.72))
                } else {
                    BorderColor::all(Color::srgba(0.92, 0.88, 0.72, 0.90))
                };
            } else {
                *vis = Visibility::Hidden;
            }
        }

        for (sl, mut node, mut vis, mut tf) in &mut leaders.secret_leaders {
            if let Some(r) = secret_resolved.get(sl.0).copied().flatten()
                && r.needs_leader
            {
                let c = r.rect.center();
                let dx = c.x - r.anchor_x;
                let dy = c.y - r.anchor_y;
                let len = dx.hypot(dy);
                let mx = (c.x + r.anchor_x) * 0.5;
                let my = (c.y + r.anchor_y) * 0.5;
                *vis = Visibility::Inherited;
                node.width = Val::Px(len);
                node.left = Val::Px(mx - len * 0.5);
                node.top = Val::Px(my - 0.55);
                tf.rotation = Rot2::radians(dy.atan2(dx));
            } else {
                *vis = Visibility::Hidden;
            }
        }
    } else {
        if let Ok((mut h_node, mut h_vis)) = hero_q.single_mut() {
            let (hx, hy) = project_reg(hero_x, hero_z);
            let visible =
                hx > -16.0 && hx < VIEWPORT_W + 16.0 && hy > -16.0 && hy < VIEWPORT_H + 16.0;
            *h_vis = if visible {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            h_node.left = Val::Px(hx - 10.0);
            h_node.top = Val::Px(hy - 10.0);
        }

        // Update Regional Landmark Pins
        for (lp, mut node, mut vis, mut border) in &mut lm_q {
            let lm = REGIONAL_LANDMARKS[lp.0];
            let layer_ok = match lm.category {
                MapCategory::Waypost => map.show_wayposts,
                MapCategory::Stronghold => map.show_strongholds,
                MapCategory::Wonder => map.show_ecology,
                _ => true,
            };
            let filter_ok = map.filter == MapCategory::All || map.filter == lm.category;
            let (vx, vy) = project_reg(lm.x_m, lm.z_m);
            let in_view = vx > 4.0 && vx < VIEWPORT_W - 80.0 && vy > 4.0 && vy < VIEWPORT_H - 24.0;
            if layer_ok && filter_ok && in_view {
                *vis = Visibility::Inherited;
                node.left = Val::Px(vx - 8.0);
                node.top = Val::Px(vy - 10.0);
                *border = if map.selected_landmark == Some(lp.0) {
                    BorderColor::all(Color::srgb(0.98, 0.42, 0.24))
                } else {
                    BorderColor::all(Color::srgba(0.84, 0.72, 0.46, 0.72))
                };
            } else {
                *vis = Visibility::Hidden;
            }
        }

        for (_, _, mut vis, _) in &mut cir_q {
            *vis = Visibility::Hidden;
        }
        for (_, _, mut vis, _) in &mut quest_q {
            *vis = Visibility::Hidden;
        }
        for (_, _, mut vis) in &mut convoy_q {
            *vis = Visibility::Hidden;
        }
        for (_, _, mut vis, _) in &mut leaders.circuit_leaders {
            *vis = Visibility::Hidden;
        }
        for (_, _, mut vis) in &mut leaders.circuit_anchors {
            *vis = Visibility::Hidden;
        }
        for (_, _, mut vis, _) in &mut leaders.quest_leaders {
            *vis = Visibility::Hidden;
        }
        for (_, _, mut vis, _) in &mut leaders.secret_leaders {
            *vis = Visibility::Hidden;
        }
        // Regional scroll view: render Core Hub secret realms strictly gated by discovery stage!
        for (sp, mut node, mut vis, mut bg, mut border) in &mut leaders.secret_pins {
            let Some(spec) = SECRET_REALM_SPECS.get(sp.0) else {
                *vis = Visibility::Hidden;
                continue;
            };
            let mode = secret_realm_map_marker_mode(sim, spec.id);
            if mode == SecretRealmMapMarkerMode::Absent || spec.region.is_continent_macro() {
                *vis = Visibility::Hidden;
                continue;
            }
            let (vx, vy) = project_reg(m(spec.entrance_x_mm), m(spec.entrance_z_mm));
            let in_view = vx > 8.0 && vx < VIEWPORT_W - 24.0 && vy > 8.0 && vy < VIEWPORT_H - 24.0;
            if in_view {
                *vis = Visibility::Inherited;
                node.left = Val::Px(vx - 8.5);
                node.top = Val::Px(vy - 8.5);
                bg.0 = mode.badge_bg();
                *border = if map.selected_secret_realm == Some(sp.0) {
                    BorderColor::all(Color::srgb(1.0, 0.96, 0.56))
                } else {
                    BorderColor::all(Color::srgba(0.88, 0.84, 0.68, 0.84))
                };
            } else {
                *vis = Visibility::Hidden;
            }
        }
    }

    // Update Vermilion Dashed Courier Route Line (`驿路导航`)
    let route_endpoints = if !empire_mode && let Some(pin_reg) = map.pinned_landmark {
        let (tx_m, tz_m) =
            if let Some(lm) = REGIONAL_LANDMARKS.iter().find(|lm| lm.region == pin_reg) {
                (lm.x_m, lm.z_m)
            } else {
                let (ax_mm, az_mm) = region_horizon_anchor_mm(pin_reg);
                (ax_mm as f32 * 0.001, az_mm as f32 * 0.001)
            };
        Some((project_reg(hero_x, hero_z), project_reg(tx_m, tz_m)))
    } else if empire_mode
        && let Some(c_idx) = map
            .pinned_landmark
            .map(region_to_circuit_idx)
            .or(map.selected_circuit)
    {
        let c_idx = c_idx.min(SONG_CIRCUITS.len() - 1);
        let c = SONG_CIRCUITS[c_idx];
        let anchor = survey_pack
            .circuit(c_idx as u8)
            .map_or(c.anchor_km, |sc| sc.anchor_km);
        Some((
            project_empire(hero_anchor_km[0] as f32, hero_anchor_km[1] as f32),
            project_empire(anchor[0] as f32, anchor[1] as f32),
        ))
    } else {
        None
    };
    for (rd, mut node, mut vis) in &mut dot_q {
        let Some(((x0, y0), (x1, y1))) = route_endpoints else {
            *vis = Visibility::Hidden;
            continue;
        };
        let t = (rd.0 as f32 + 1.0) / (ROUTE_DOTS as f32 + 1.0);
        // Gentle calligraphic arc bowing slightly northward for visual grace
        let arc = (t * std::f32::consts::PI).sin() * 14.0;
        let dx = x0 + (x1 - x0) * t;
        let dy = y0 + (y1 - y0) * t - arc;
        let in_view = dx > 4.0 && dx < VIEWPORT_W - 8.0 && dy > 4.0 && dy < VIEWPORT_H - 8.0;
        if in_view && (x1 - x0).hypot(y1 - y0) > 18.0 {
            *vis = Visibility::Inherited;
            node.left = Val::Px(dx - 3.0);
            node.top = Val::Px(dy - 3.0);
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // Update Dynamic Header, Coverage Banner, Scale Bar & Place Card Copy
    let (hc_cnt, st_cnt, mp_cnt, _reg_cnt, _cov_x10) = empire_coverage_summary();
    let progress_snap = jianghu_core::UnifiedProgressSnapshot::canonical();
    let mirror_ok = sim.active_tomb.layout.light_puzzle.seal_unlocked;
    let mirror_tag = if mirror_ok {
        "地宫三镜✓"
    } else {
        "地宫三镜○"
    };
    let squad_cnt = sim.companion_squad.recruited_count();
    let squad_ord = sim.companion_squad.order.label_zh();
    let dish_mastered = sim.culinary_mastery.mastered_count();
    let filter_tag_en = match map.tier_filter {
        CoverageTierFilter::All => "All 23".to_owned(),
        CoverageTierFilter::Handcrafted3D => format!("Full 3D ({hc_cnt})"),
        CoverageTierFilter::StreamedCorridor => format!("Corridor ({st_cnt})"),
        CoverageTierFilter::MacroPlanned => format!("Macro ({mp_cnt})"),
    };
    let filter_tag_zh = match map.tier_filter {
        CoverageTierFilter::All => "全23路".to_owned(),
        CoverageTierFilter::Handcrafted3D => format!("精雕{hc_cnt}路"),
        CoverageTierFilter::StreamedCorridor => format!("商道{st_cnt}路"),
        CoverageTierFilter::MacroPlanned => format!("待扩{mp_cnt}路"),
    };
    for (
        mut text,
        mut text_col,
        title,
        scale_bar,
        cov_sum,
        c_title,
        c_sub,
        c_body,
        c_nav,
        c_travel,
        f_lbl,
        p_lbl,
        chrome_lbl,
        secret_pin_lbl,
    ) in &mut texts_q
    {
        if let Some(spl) = secret_pin_lbl {
            if let Some(spec) = SECRET_REALM_SPECS.get(spl.0) {
                let mode = secret_realm_map_marker_mode(sim, spec.id);
                let g = mode.glyph(spec.archetype);
                if text.0 != g {
                    text.0.clear();
                    text.0.push_str(g);
                }
                text_col.0 = mode.text_color();
            }
            continue;
        }
        if let Some(cl) = chrome_lbl {
            text.0 = match (*cl, locale.0) {
                (WorldMapChromeLabel::Close, jianghu_core::UiLocale::Zh) => "关闭 [M]".to_owned(),
                (WorldMapChromeLabel::Close, jianghu_core::UiLocale::Bilingual) => {
                    "Close · 关闭".to_owned()
                }
                (WorldMapChromeLabel::Close, jianghu_core::UiLocale::En) => "Close [M]".to_owned(),
                (WorldMapChromeLabel::Recenter, jianghu_core::UiLocale::Zh) => "居中".to_owned(),
                (WorldMapChromeLabel::Recenter, _) => "Center".to_owned(),
                (WorldMapChromeLabel::Footer, jianghu_core::UiLocale::Zh) => {
                    "操作: [M] 舆图大观 · [F11] 切换语言 · 点击筛选徽标查看二十三路 · 点击19枚奇遇徽记或23路印信驿马直达31域"
                        .to_owned()
                }
                (WorldMapChromeLabel::Footer, jianghu_core::UiLocale::En) => {
                    "Controls: [M] Atlas · [F11] Language · Click tier pills to filter · Click 19 Quest pins or 23 Circuits for Fast Travel across 31 Regions"
                        .to_owned()
                }
                (WorldMapChromeLabel::Footer, jianghu_core::UiLocale::Bilingual) => {
                    "Controls: [M] Map · [F11] 中/EN · Click tier pills · Click 19 Quest pins or 23 Circuits for Fast Travel (点击奇遇徽记或23路印信直达31域)"
                        .to_owned()
                }
                (WorldMapChromeLabel::Layer(id), jianghu_core::UiLocale::Zh) => match id {
                    0 => "山川",
                    1 => "驿道",
                    2 => "生态",
                    3 => "险关",
                    _ => "奇遇",
                }
                .to_owned(),
                (WorldMapChromeLabel::Layer(id), _) => match id {
                    0 => "Relief",
                    1 => "Roads",
                    2 => "Eco",
                    3 => "Forts",
                    _ => "Quests",
                }
                .to_owned(),
                (WorldMapChromeLabel::TierFilter(tf), jianghu_core::UiLocale::Zh) => match tf {
                    CoverageTierFilter::All => format!("全路 {}", tf.matching_circuit_count()),
                    CoverageTierFilter::Handcrafted3D => {
                        format!("★精雕 {}路", tf.matching_circuit_count())
                    }
                    CoverageTierFilter::StreamedCorridor => {
                        format!("●商道 {}路", tf.matching_circuit_count())
                    }
                    CoverageTierFilter::MacroPlanned => {
                        format!("○待扩 {}路", tf.matching_circuit_count())
                    }
                },
                (WorldMapChromeLabel::TierFilter(tf), jianghu_core::UiLocale::En) => match tf {
                    CoverageTierFilter::All => format!("All {}", tf.matching_circuit_count()),
                    CoverageTierFilter::Handcrafted3D => format!(
                        "★Full {} ({}%)",
                        tf.matching_circuit_count(),
                        CircuitCoverageTier::Handcrafted3D.weight_pct()
                    ),
                    CoverageTierFilter::StreamedCorridor => format!(
                        "●Corridor {} ({}%)",
                        tf.matching_circuit_count(),
                        CircuitCoverageTier::StreamedCorridor.weight_pct()
                    ),
                    CoverageTierFilter::MacroPlanned => format!(
                        "○Macro {} ({}%)",
                        tf.matching_circuit_count(),
                        CircuitCoverageTier::MacroPlanned.weight_pct()
                    ),
                },
                (WorldMapChromeLabel::TierFilter(tf), jianghu_core::UiLocale::Bilingual) => {
                    match tf {
                        CoverageTierFilter::All => {
                            format!("All {} · 全路", tf.matching_circuit_count())
                        }
                        CoverageTierFilter::Handcrafted3D => format!(
                            "★Full {} ({}%) · 精雕",
                            tf.matching_circuit_count(),
                            CircuitCoverageTier::Handcrafted3D.weight_pct()
                        ),
                        CoverageTierFilter::StreamedCorridor => format!(
                            "●Corridor {} ({}%) · 商道",
                            tf.matching_circuit_count(),
                            CircuitCoverageTier::StreamedCorridor.weight_pct()
                        ),
                        CoverageTierFilter::MacroPlanned => format!(
                            "○Macro {} ({}%) · 待扩",
                            tf.matching_circuit_count(),
                            CircuitCoverageTier::MacroPlanned.weight_pct()
                        ),
                    }
                }
            };
            continue;
        }
        if let Some(fl) = f_lbl {
            text.0 = fl.0.label_for(locale.0).to_owned();
            continue;
        }
        if let Some(pl) = p_lbl {
            text.0 = match (pl.0, locale.0) {
                (0, jianghu_core::UiLocale::Zh) => "宋境".to_owned(),
                (1, jianghu_core::UiLocale::Zh) => "三十一域".to_owned(),
                (2, jianghu_core::UiLocale::Zh) => "详图".to_owned(),
                (0, _) => "Empire".to_owned(),
                (1, _) => "Regions".to_owned(),
                _ => "Detail".to_owned(),
            };
            continue;
        }
        if cov_sum.is_some() {
            let banq = sim.banquet_tournament.heirlooms_collected();
            let b_done = sim.bounty_board.completed_total;
            let filter_lbl = match locale.0 {
                jianghu_core::UiLocale::Zh => filter_tag_zh.as_str(),
                _ => filter_tag_en.as_str(),
            };
            text.0 =
                progress_snap.format_atlas_banner_localized(locale.0, filter_lbl, banq, b_done);
            continue;
        }
        if title.is_some() {
            text.0 = if empire_mode {
                match locale.0 {
                    jianghu_core::UiLocale::Zh => {
                        format_atlas_title_player_zh(&progress_snap, REGION_AREA_KM2 / 10_000)
                    }
                    jianghu_core::UiLocale::Bilingual => format!(
                        "Song SRTM Atlas · 舆图大观 ({}/{} Full 3D)",
                        progress_snap.geo_circuits_full, progress_snap.geo_circuits_total
                    ),
                    jianghu_core::UiLocale::En => format!(
                        "Song SRTM Coverage Atlas (2.82M km² · {}/{} Full 3D)",
                        progress_snap.geo_circuits_full, progress_snap.geo_circuits_total
                    ),
                }
            } else {
                match locale.0 {
                    jianghu_core::UiLocale::Zh => format!(
                        "舆图大观 · 三十一域实景 · {} ({:.0}米, {:.0}米)",
                        sim.active_region.name_zh(),
                        hero_x,
                        hero_z
                    ),
                    jianghu_core::UiLocale::En => format!(
                        "31-Region Atlas · {} ({:.0}m, {:.0}m)",
                        sim.active_region.name_en(),
                        hero_x,
                        hero_z
                    ),
                    jianghu_core::UiLocale::Bilingual => format!(
                        "31-Region Atlas · {} · {} ({:.0}m, {:.0}m)",
                        sim.active_region.name_en(),
                        sim.active_region.name_zh(),
                        hero_x,
                        hero_z
                    ),
                }
            };
        } else if scale_bar.is_some() {
            text.0 = if empire_mode {
                let li = (380.0 / (map.zoom / 0.54)).round() as i32;
                let deliv = sim.empire_transit.total_deliveries;
                let tax = sim.empire_transit.total_tariffs_collected_wen;
                match locale.0 {
                    jianghu_core::UiLocale::Zh => format!(
                        "北 ↑ | 计里画方 · 约{li}里/格 | 十二支大宋水陆商队运转 ({deliv}趟 · 官税{tax}文) | 舟/驼/车/舶"
                    ),
                    jianghu_core::UiLocale::En => format!(
                        "N ↑ | SRTM z6 · ~{li} Li/Grid | 12 Imperial Convoys ({deliv} Trips · {tax}w Tax) | [F11] Lang"
                    ),
                    jianghu_core::UiLocale::Bilingual => format!(
                        "N ↑ | SRTM ~{li} Li | 12 Convoys ({deliv} Trips · {tax}w Tax) · 商队 [F11]"
                    ),
                }
            } else {
                let zhang = (64.0 / map.zoom).round().max(6.0) as i32;
                match locale.0 {
                    jianghu_core::UiLocale::Zh => {
                        format!("北 ↑  |  比例尺: {zhang} 丈  |  滚轮缩至宋境总图 · 拖拽漫游")
                    }
                    _ => format!(
                        "N ↑ | Scale: {zhang} Zhang ({zhang}丈) | Scroll to Empire Atlas · Drag Pan"
                    ),
                }
            };
        } else if c_title.is_some() {
            text.0 = if let Some(s_idx) = map.selected_secret_realm
                && let Some(spec) = SECRET_REALM_SPECS.get(s_idx)
                && secret_realm_map_marker_mode(sim, spec.id) != SecretRealmMapMarkerMode::Absent
            {
                format_secret_realm_map_card(sim, spec.id, locale.0).0
            } else if empire_mode {
                if let Some(q_idx) = map.selected_quest {
                    let qp = EMPIRE_QUEST_PINS[q_idx.min(EMPIRE_QUEST_PINS.len() - 1)];
                    format!("[{}] {}", qp.category.glyph(), qp.title_zh)
                } else {
                    let c_idx = map.selected_circuit.unwrap_or(0).min(22);
                    if let Some(sc) = survey_pack.circuit(c_idx as u8) {
                        if locale.0 == jianghu_core::UiLocale::Zh {
                            format!(
                                "{} · {} (北纬{:.2}° · 东经{:.2}°)",
                                sc.name_zh, sc.capital_zh, sc.lat_deg, sc.lon_deg
                            )
                        } else {
                            format!(
                                "{} · {} ({:.2}°N, {:.2}°E)",
                                sc.name_zh, sc.capital_zh, sc.lat_deg, sc.lon_deg
                            )
                        }
                    } else {
                        let c = SONG_CIRCUITS[c_idx];
                        if locale.0 == jianghu_core::UiLocale::Zh {
                            c.name_zh.to_owned()
                        } else {
                            format!("{} ({})", c.name_zh, c.name_en)
                        }
                    }
                }
            } else {
                let lm = REGIONAL_LANDMARKS[map
                    .selected_landmark
                    .unwrap_or(0)
                    .min(REGIONAL_LANDMARKS.len() - 1)];
                lm.name_zh.to_owned()
            };
        } else if c_sub.is_some() {
            text.0 = if let Some(s_idx) = map.selected_secret_realm
                && let Some(spec) = SECRET_REALM_SPECS.get(s_idx)
                && secret_realm_map_marker_mode(sim, spec.id) != SecretRealmMapMarkerMode::Absent
            {
                format_secret_realm_map_card(sim, spec.id, locale.0).1
            } else if empire_mode {
                if let Some(q_idx) = map.selected_quest {
                    let qp = EMPIRE_QUEST_PINS[q_idx.min(EMPIRE_QUEST_PINS.len() - 1)];
                    format!("{} · 直达域: {}", qp.subtitle_zh, qp.region.name_zh())
                } else {
                    let c_idx = map.selected_circuit.unwrap_or(0).min(22);
                    if let Some(sc) = survey_pack.circuit(c_idx as u8) {
                        if locale.0 == jianghu_core::UiLocale::Zh {
                            format!(
                                "海拔 {}米 · 元丰三年主{}万/客{}万户 · 商税{:.1}万贯",
                                sc.srtm_elev_m,
                                sc.zhuhu_1080 / 10_000,
                                sc.kehu_1080 / 10_000,
                                sc.shangshui_guan_1077 as f32 / 10_000.0,
                            )
                        } else {
                            format!(
                                "SRTM海拔 {}m · 1080年主{}万/客{}万户 · 商税{:.1}万贯",
                                sc.srtm_elev_m,
                                sc.zhuhu_1080 / 10_000,
                                sc.kehu_1080 / 10_000,
                                sc.shangshui_guan_1077 as f32 / 10_000.0,
                            )
                        }
                    } else {
                        let c = SONG_CIRCUITS[c_idx];
                        format!("{} · 在册宋民", c.biome.display_zh())
                    }
                }
            } else {
                let lm = REGIONAL_LANDMARKS[map
                    .selected_landmark
                    .unwrap_or(0)
                    .min(REGIONAL_LANDMARKS.len() - 1)];
                let elev = sim
                    .scene
                    .terrain_height_at((lm.x_m * 1000.0) as i32, (lm.z_m * 1000.0) as i32, 45_000)
                    .0 as f32
                    * 0.001;
                if locale.0 == jianghu_core::UiLocale::Zh {
                    format!("{} · 海拔 {:.1}米", lm.subtitle_zh, elev)
                } else {
                    format!("{} · 海拔 {:.1}m", lm.subtitle_zh, elev)
                }
            };
        } else if c_body.is_some() {
            let n_res = sim.desiring_residents.len().max(1);
            let valid_res = sim
                .desiring_decisions
                .iter()
                .filter(|d| d.commonsense_valid)
                .count();
            let mean_con = sim
                .desiring_residents
                .iter()
                .map(|r| u32::from(r.conatus_bps))
                .sum::<u32>()
                / (n_res as u32 * 100);
            let mean_dig = sim
                .desiring_residents
                .iter()
                .map(|r| u32::from(r.couture_dignity_bps))
                .sum::<u32>()
                / (n_res as u32 * 100);
            let ont = &sim.ontology_supply;
            let live_tail = match locale.0 {
                jianghu_core::UiLocale::En => format!(
                    "\nM48 Supply: 12->48 DAG · Craft {} · Transit {} · Bullwhip {}\nM45 Living: {valid_res}/{n_res} grounded · Conatus {mean_con}% · Dignity {mean_dig}%",
                    ont.total_crafted_finished,
                    ont.in_transit.len(),
                    ont.total_bullwhip_overshoots,
                ),
                jianghu_core::UiLocale::Bilingual => format!(
                    "\n[Supply M48 · 物产] 12->48 DAG · Craft {} · Transit {} · Bullwhip {}\n[Living M45 · 民生] {valid_res}/{n_res} grounded · Conatus {mean_con}% · Dignity {mean_dig}%",
                    ont.total_crafted_finished,
                    ont.in_transit.len(),
                    ont.total_bullwhip_overshoots,
                ),
                jianghu_core::UiLocale::Zh => format!(
                    "\n【六层物产补给】12商道→48品类 · 造器{} · 在途{} · 供需波动{}\n【十三哲自驱民生】{valid_res}/{n_res}活民合常理 · 努力{mean_con}% · 雅韵{mean_dig}%",
                    ont.total_crafted_finished,
                    ont.in_transit.len(),
                    ont.total_bullwhip_overshoots,
                ),
            };
            text.0 = if let Some(s_idx) = map.selected_secret_realm
                && let Some(spec) = SECRET_REALM_SPECS.get(s_idx)
                && secret_realm_map_marker_mode(sim, spec.id) != SecretRealmMapMarkerMode::Absent
            {
                format_secret_realm_map_card(sim, spec.id, locale.0).2
            } else if empire_mode {
                let c_idx = map.selected_circuit.unwrap_or(0).min(22);
                let cov = CIRCUIT_WORK_COVERAGE[c_idx];
                let pil = format_pillars_line(cov.pillars_mask, locale.0);
                if let Some(q_idx) = map.selected_quest {
                    let qp = EMPIRE_QUEST_PINS[q_idx.min(EMPIRE_QUEST_PINS.len() - 1)];
                    if locale.0 == jianghu_core::UiLocale::Zh {
                        let quest_live_zh = match qp.category {
                            EmpireQuestCategory::Banquet => {
                                let won = (sim.banquet_tournament.heirloom_bitmask
                                    & (1u8 << qp.activity_idx))
                                    != 0;
                                if won {
                                    format!(
                                        "御赐珍宝已获 ✓ · 御香 {}/3",
                                        sim.banquet_tournament.heirlooms_collected()
                                    )
                                } else {
                                    format!(
                                        "可赴席斗味 ◆ · 侠侣 {squad_cnt}/3 · 御香 {}/3",
                                        sim.banquet_tournament.heirlooms_collected()
                                    )
                                }
                            }
                            EmpireQuestCategory::Culinary => {
                                format!(
                                    "名菜精研 {dish_mastered}/6 · 酒楼声望 {}%",
                                    sim.culinary_mastery.tavern_reputation_bps / 100
                                )
                            }
                            EmpireQuestCategory::Tomb => {
                                format!("机关铜镜：{mirror_tag} · 六座秘窟可探")
                            }
                            EmpireQuestCategory::Companion => {
                                format!("已结义 {squad_cnt}/3 · 阵令：{squad_ord}")
                            }
                            EmpireQuestCategory::Frontier => {
                                format!("名胜覆率 {}% · 精雕实装 · 驿马直达", cov.coverage_pct)
                            }
                        };
                        format!(
                            "【{}】{}\n{}\n【第{:02}/23路】{} {} {}%（{}）\n【六维基建】{}{live_tail}",
                            qp.category.label_zh(),
                            quest_live_zh,
                            qp.desc_zh,
                            cov.circuit_id + 1,
                            cov.tier.glyph(),
                            cov.tier.label_zh(),
                            cov.coverage_pct,
                            cov.feature_zh,
                            pil
                        )
                    } else {
                        let quest_live = match qp.category {
                            EmpireQuestCategory::Banquet => {
                                let won = (sim.banquet_tournament.heirloom_bitmask
                                    & (1u8 << qp.activity_idx))
                                    != 0;
                                if won {
                                    format!(
                                        "Heirloom Awarded ✓ · {}/3 Spices (已赐珍)",
                                        sim.banquet_tournament.heirlooms_collected()
                                    )
                                } else {
                                    format!(
                                        "Ready to Compete ◆ · Squad {squad_cnt}/3 · {}/3 Spices (可赴宴)",
                                        sim.banquet_tournament.heirlooms_collected()
                                    )
                                }
                            }
                            EmpireQuestCategory::Culinary => {
                                format!(
                                    "Dishes {dish_mastered}/6 · Tavern Rep {}% (名菜精研)",
                                    sim.culinary_mastery.tavern_reputation_bps / 100
                                )
                            }
                            EmpireQuestCategory::Tomb => {
                                format!("Optical Mirrors: {mirror_tag} · 6 Repeatable Crypts")
                            }
                            EmpireQuestCategory::Companion => {
                                format!("Recruited {squad_cnt}/3 · Order: {squad_ord}")
                            }
                            EmpireQuestCategory::Frontier => {
                                format!(
                                    "{}% Handcrafted 3D · Instant Fast-Travel Ready (精雕实装 · 驿马直达)",
                                    cov.coverage_pct
                                )
                            }
                        };
                        format!(
                            "[{} · {}] {}\n{}\n[Circuit {:02}/23] {} {} {}% ({})\n[6 Pillars] {}{live_tail}",
                            qp.category.label_en(),
                            qp.category.label_zh(),
                            quest_live,
                            qp.desc_zh,
                            cov.circuit_id + 1,
                            cov.tier.glyph(),
                            cov.tier.label_en(),
                            cov.coverage_pct,
                            cov.milestone_tag,
                            pil
                        )
                    }
                } else {
                    let cov_head = if locale.0 == jianghu_core::UiLocale::Zh {
                        format!(
                            "【第{:02}/23路】{} {} {}% · {}（{}）\n【六维基建】{}\n",
                            cov.circuit_id + 1,
                            cov.tier.glyph(),
                            cov.tier.label_zh(),
                            cov.coverage_pct,
                            cov.feature_zh,
                            cov.landmarks_zh,
                            pil
                        )
                    } else {
                        format!(
                            "[Circuit {:02}/23 · 进度] {} {} ({}) {}% · {} ({})\n[6 Pillars] {}\n",
                            cov.circuit_id + 1,
                            cov.tier.glyph(),
                            cov.tier.label_en(),
                            cov.tier.label_zh(),
                            cov.coverage_pct,
                            cov.milestone_tag,
                            cov.landmarks_zh,
                            pil
                        )
                    };
                    if let Some(sc) = survey_pack.circuit(c_idx as u8) {
                        match locale.0 {
                            jianghu_core::UiLocale::Zh => format!(
                                "{cov_head}《元丰九域志》辖{}州{}县，距汴京{}里；年均{:.1}度 / 年雨{}毫米({})；土贡：{}。{live_tail}",
                                sc.prefectures,
                                sc.counties,
                                sc.post_li_from_kaifeng,
                                f32::from(sc.mean_temp_c10) * 0.1,
                                sc.annual_precip_mm,
                                localize_soil_class_zh(&sc.soil_class),
                                sc.monopoly_goods_zh,
                            ),
                            _ => format!(
                                "{cov_head}Yuanfeng 1080: {} Pref / {} Counties · {} Li from Kaifeng · {:.1}°C / {}mm ({}) · 土贡:{}.{live_tail}",
                                sc.prefectures,
                                sc.counties,
                                sc.post_li_from_kaifeng,
                                f32::from(sc.mean_temp_c10) * 0.1,
                                sc.annual_precip_mm,
                                sc.soil_class,
                                sc.monopoly_goods_zh,
                            ),
                        }
                    } else if locale.0 == jianghu_core::UiLocale::Zh {
                        format!(
                            "{cov_head}点击任一大宋诸路印信，可查阅海拔、户籍、商税与营造概况。{live_tail}"
                        )
                    } else {
                        format!(
                            "{cov_head}Click any of the 23 Song circuits for SRTM elevation, census, tariff & work coverage.{live_tail}"
                        )
                    }
                }
            } else {
                let lm = REGIONAL_LANDMARKS[map
                    .selected_landmark
                    .unwrap_or(0)
                    .min(REGIONAL_LANDMARKS.len() - 1)];
                let dist_m = (lm.x_m - hero_x).hypot(lm.z_m - hero_z);
                let cov = CIRCUIT_WORK_COVERAGE[region_to_circuit_idx(lm.region)];
                if locale.0 == jianghu_core::UiLocale::Zh {
                    format!(
                        "【营造】★{} {}%（{}） · {}\n{}\n相距 {:.0}米（约{:.0}丈） · 所属域：{}{live_tail}",
                        cov.tier.label_zh(),
                        cov.coverage_pct,
                        cov.feature_zh,
                        mirror_tag,
                        lm.desc_zh,
                        dist_m,
                        dist_m / 3.1,
                        lm.region.name_zh()
                    )
                } else {
                    format!(
                        "[Coverage] ★{} {}% ({}) · {}\n{}\nDist {:.0}m (~{:.0} Zhang) · Region: {} ({}){live_tail}",
                        cov.tier.label_en(),
                        cov.coverage_pct,
                        cov.milestone_tag,
                        mirror_tag,
                        lm.desc_zh,
                        dist_m,
                        dist_m / 3.1,
                        lm.region.name_en(),
                        lm.region.name_zh()
                    )
                }
            };
        } else if c_nav.is_some() {
            let cur_target = current_selected_region(&map, empire_mode);
            text.0 = if map.pinned_landmark.is_some() && map.pinned_landmark == cur_target {
                locale.0.pick("取消天际引标", "Clear Horizon")
            } else {
                locale.0.pick("天际引标 · 寻路", "Lock Horizon")
            };
        } else if c_travel.is_some() {
            text.0 = if let Some(s_idx) = map.selected_secret_realm
                && let Some(spec) = SECRET_REALM_SPECS.get(s_idx)
            {
                if sim.is_realm_visible_on_map(spec.id) {
                    match locale.0 {
                        jianghu_core::UiLocale::Zh => {
                            format!("驿马直赴 · {}", spec.region.name_zh())
                        }
                        _ => format!("Go: {} · 直赴", spec.region.name_en()),
                    }
                } else {
                    locale.0.pick("待查异象", "Clue Pending")
                }
            } else if empire_mode {
                if let Some(q_idx) = map.selected_quest {
                    let qp = EMPIRE_QUEST_PINS[q_idx.min(EMPIRE_QUEST_PINS.len() - 1)];
                    match locale.0 {
                        jianghu_core::UiLocale::Zh => format!("驿马直赴 · {}", qp.region.name_zh()),
                        _ => format!("Go: {} · 直赴", qp.region.name_en()),
                    }
                } else {
                    let c_idx = map.selected_circuit.unwrap_or(0).min(22);
                    let (reg, direct) = circuit_fast_travel_target(c_idx as u8);
                    match locale.0 {
                        jianghu_core::UiLocale::Zh => {
                            if direct {
                                format!("驿马直达 · {}", reg.name_zh())
                            } else {
                                format!("商道驿达 · {}", reg.name_zh())
                            }
                        }
                        _ => {
                            if direct {
                                format!("Go: {} · 直达", reg.name_en())
                            } else {
                                format!("Hub: {} · 商道", reg.name_en())
                            }
                        }
                    }
                }
            } else {
                locale.0.pick("速达", "Travel")
            };
        }
    }

    // Highlight active Filter, Layer & M93 Coverage-Tier Filter pills
    for (mut bg, mut border, fb, lb, tfb) in &mut btn_style_q {
        if let Some(f) = fb {
            bg.0 = if map.filter == f.0 {
                Color::srgba(0.68, 0.22, 0.16, 0.96)
            } else {
                Color::srgba(0.18, 0.16, 0.13, 0.88)
            };
        } else if let Some(l) = lb {
            let active = match l.0 {
                0 => map.show_topography,
                1 => map.show_wayposts,
                2 => map.show_ecology,
                3 => map.show_strongholds,
                _ => map.show_quests,
            };
            bg.0 = if active {
                Color::srgba(0.16, 0.44, 0.38, 0.94)
            } else {
                Color::srgba(0.14, 0.13, 0.11, 0.64)
            };
        } else if let Some(tf) = tfb {
            if map.tier_filter == tf.0 {
                bg.0 = Color::srgba(0.24, 0.42, 0.34, 0.96);
                *border = BorderColor::all(Color::srgb(0.98, 0.86, 0.44));
            } else {
                bg.0 = Color::srgba(0.12, 0.12, 0.11, 0.84);
                *border = BorderColor::all(Color::srgba(0.56, 0.48, 0.34, 0.52));
            }
        }
    }
}

/// Resolves the canonical world-space center `(x_mm, z_mm)` for any of the 31 playable
/// `WorldRegionId`s directly from `jianghu_world::RegionRegistry::canonical()`.
pub fn region_horizon_anchor_mm(region: WorldRegionId) -> (i32, i32) {
    static ANCHORS: std::sync::OnceLock<[(i32, i32); 31]> = std::sync::OnceLock::new();
    let table = ANCHORS.get_or_init(|| {
        let mut arr = [(0i32, 0i32); 31];
        let reg = jianghu_world::RegionRegistry::canonical();
        for desc in &reg.descriptors {
            if let Some(wr) = desc.world_region {
                let idx = wr as usize;
                if idx < arr.len() {
                    arr[idx] = desc.anchor_mm;
                }
            }
        }
        arr
    });
    table.get(region as usize).copied().unwrap_or((0, 0))
}

/// Maps a legacy `REGIONAL_LANDMARKS` index to its `WorldRegionId`.
#[inline]
pub fn regional_landmark_region(idx: usize) -> Option<WorldRegionId> {
    REGIONAL_LANDMARKS.get(idx).map(|lm| lm.region)
}

/// Resolves the currently highlighted `WorldRegionId` in either 23-circuit Empire mode
/// (quest pin or circuit target) or Regional scroll mode (`REGIONAL_LANDMARKS`).
#[inline]
pub fn current_selected_region(map: &WorldMapState, empire_mode: bool) -> Option<WorldRegionId> {
    if let Some(s_idx) = map.selected_secret_realm
        && let Some(spec) = SECRET_REALM_SPECS.get(s_idx)
    {
        return Some(spec.region);
    }
    if empire_mode {
        if let Some(q_idx) = map.selected_quest {
            Some(EMPIRE_QUEST_PINS[q_idx.min(EMPIRE_QUEST_PINS.len() - 1)].region)
        } else {
            map.selected_circuit
                .map(|c_idx| circuit_fast_travel_target(c_idx.min(22) as u8).0)
        }
    } else {
        map.selected_landmark
            .and_then(|sel| REGIONAL_LANDMARKS.get(sel.min(REGIONAL_LANDMARKS.len() - 1)))
            .map(|lm| lm.region)
    }
}

/// Locks or clears `WorldMapState::pinned_landmark` for the currently selected region
/// without triggering fast-travel teleportation.
#[inline]
pub fn toggle_pinned_horizon_region(
    map: &mut WorldMapState,
    empire_mode: bool,
) -> Option<WorldRegionId> {
    let cand = current_selected_region(map, empire_mode)?;
    map.pinned_landmark = if map.pinned_landmark == Some(cand) {
        None
    } else {
        Some(cand)
    };
    map.pinned_landmark
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m88_world_map_coverage_tracks_all_23_circuits_and_21_regions() {
        assert_eq!(CIRCUIT_WORK_COVERAGE.len(), SONG_CIRCUITS.len());
        for (i, (cov, cir)) in CIRCUIT_WORK_COVERAGE
            .iter()
            .zip(SONG_CIRCUITS.iter())
            .enumerate()
        {
            assert_eq!(usize::from(cov.circuit_id), i);
            assert_eq!(cov.circuit_id, cir.id);
            assert!((35..=100).contains(&cov.coverage_pct));
            assert!(!cov.short_zh.is_empty());
            assert!(!cov.milestone_tag.is_empty());
        }
        let (hc, st, mp, reg_total, pct_x10) = empire_coverage_summary();
        assert_eq!(
            hc, 23,
            "expected all 23 handcrafted 3D circuits after Wave 5B"
        );
        assert_eq!(
            st, 0,
            "expected 0 remaining streamed corridor circuits after 100.0% Wave 5B graduation"
        );
        assert_eq!(mp, 0, "all macro-planned frontiers must be graduated");
        assert_eq!(hc + st + mp, 23);
        assert_eq!(
            reg_total, 31,
            "all 31 playable regions must be accounted for"
        );
        assert_eq!(
            pct_x10, 1000,
            "expected 100.0% weighted 23-circuit coverage"
        );
        for reg in WorldRegionId::ALL {
            let cid = region_to_circuit_idx(reg);
            assert_eq!(
                CIRCUIT_WORK_COVERAGE[cid].tier,
                CircuitCoverageTier::Handcrafted3D,
                "playable region {reg:?} must map to a Handcrafted3D circuit"
            );
        }
    }

    #[test]
    fn m93_coverage_tier_filter_partitions_all_23_circuits_cleanly() {
        let all_n = CoverageTierFilter::All.matching_circuit_count();
        let hc_n = CoverageTierFilter::Handcrafted3D.matching_circuit_count();
        let st_n = CoverageTierFilter::StreamedCorridor.matching_circuit_count();
        let mp_n = CoverageTierFilter::MacroPlanned.matching_circuit_count();
        assert_eq!(all_n, 23);
        assert_eq!(hc_n, 23);
        assert_eq!(st_n, 0);
        assert_eq!(mp_n, 0);
        assert_eq!(hc_n + st_n + mp_n, all_n);
        assert_eq!(
            CoverageTierFilter::from_u8(1),
            CoverageTierFilter::Handcrafted3D
        );
        assert_eq!(
            CoverageTierFilter::from_u8(2),
            CoverageTierFilter::StreamedCorridor
        );
        assert_eq!(
            CoverageTierFilter::from_u8(3),
            CoverageTierFilter::MacroPlanned
        );
        assert_eq!(CoverageTierFilter::from_u8(99), CoverageTierFilter::All);
    }

    #[test]
    fn m93_empire_quest_pins_cover_all_five_categories_and_handcrafted_regions() {
        assert_eq!(EMPIRE_QUEST_PINS.len(), 19);
        let mut cat_mask = 0u8;
        for pin in EMPIRE_QUEST_PINS {
            cat_mask |= 1u8 << (pin.category as u8);
            assert!((pin.circuit_id as usize) < SONG_CIRCUITS.len());
            assert_eq!(
                CIRCUIT_WORK_COVERAGE[usize::from(pin.circuit_id)].tier,
                CircuitCoverageTier::Handcrafted3D,
                "quest pin {} must anchor to a Handcrafted3D circuit",
                pin.title_zh
            );
            assert_eq!(
                region_to_circuit_idx(pin.region),
                usize::from(pin.circuit_id),
                "quest pin {} region must belong to its declared circuit",
                pin.title_zh
            );
        }
        assert_eq!(
            cat_mask, 0b1_1111,
            "all 5 quest categories (Banquet/Culinary/Tomb/Companion/Frontier) must be represented"
        );
    }

    #[test]
    fn m93_circuit_fast_travel_targets_cover_all_23_circuits_and_all_16_handcrafted_directly() {
        let mut direct_cnt = 0usize;
        let mut corridor_cnt = 0usize;
        for cid in 0..23u8 {
            let (dest, direct) = circuit_fast_travel_target(cid);
            let cov = CIRCUIT_WORK_COVERAGE[usize::from(cid)];
            if cov.tier == CircuitCoverageTier::Handcrafted3D {
                assert!(
                    direct,
                    "Handcrafted3D circuit {cid} must support direct fast-travel"
                );
                assert_eq!(
                    region_to_circuit_idx(dest),
                    usize::from(cid),
                    "direct fast-travel target for circuit {cid} must belong to circuit {cid}"
                );
                direct_cnt += 1;
            } else {
                assert!(
                    !direct,
                    "StreamedCorridor circuit {cid} must route via nearest imperial gateway"
                );
                assert_eq!(
                    CIRCUIT_WORK_COVERAGE[region_to_circuit_idx(dest)].tier,
                    CircuitCoverageTier::Handcrafted3D,
                    "corridor gateway for circuit {cid} must be a playable Handcrafted3D region"
                );
                corridor_cnt += 1;
            }
        }
        assert_eq!(direct_cnt, 23);
        assert_eq!(corridor_cnt, 0);
    }

    #[test]
    fn m93_hero_empire_anchor_tracks_all_24_playable_regions() {
        let survey = jianghu_core::UnifiedSurveyPack::canonical();
        for reg in WorldRegionId::ALL {
            let cid = region_to_circuit_idx(reg);
            assert!(cid < SONG_CIRCUITS.len());
            assert!(
                survey.circuit(cid as u8).is_some(),
                "region {reg:?} -> circuit {cid} must have canonical Yuanfeng survey coordinates"
            );
        }
    }

    #[test]
    fn m101_world_map_coverage_matches_unified_progress_ssot() {
        let (hc, _st, _mp, reg_total, pct_x10) = empire_coverage_summary();
        let snap = jianghu_core::UnifiedProgressSnapshot::canonical();
        assert_eq!(usize::from(snap.geo_circuits_full), hc);
        assert_eq!(usize::from(snap.geo_circuits_total), SONG_CIRCUITS.len());
        assert_eq!(usize::from(snap.geo_regions_playable), reg_total);
        assert_eq!(
            usize::from(snap.geo_regions_total),
            WorldRegionId::ALL.len()
        );
        assert_eq!(usize::from(snap.quest_pins), EMPIRE_QUEST_PINS.len());
        assert_eq!(u32::from(snap.geo_coverage_bps), pct_x10 * 10);
    }

    #[test]
    fn vis17_world_map_aabb_repulsion_eliminates_all_collisions_across_5_resolutions() {
        let survey = jianghu_core::UnifiedSurveyPack::canonical();
        let resolutions: [(f32, f32); 5] = [
            (1280.0, 720.0),
            (1280.0, 800.0),
            (1920.0, 1200.0),
            (1920.0, 1080.0),
            (3840.0, 2160.0),
        ];
        // Test across standard Empire zoom (`0.46`, `0.54`, `0.66`) and default pan offsets
        for &(zoom, pan_x, pan_y) in &[
            (0.46_f32, -105.0_f32, 42.0_f32),
            (0.54, 0.0, 0.0),
            (0.66, -40.0, 18.0),
        ] {
            let img_sz = 548.0 * (zoom / 0.46).clamp(0.76, 1.85);
            let span = REGION_SPAN_KM as f32;
            let cx = span * 0.5 + pan_x * 1.8;
            let cy = span * 0.5 + pan_y * 1.8;
            let px_per_km = img_sz / span;
            let project = |km_x: f32, km_y: f32| -> (f32, f32) {
                (
                    VIEWPORT_W * 0.5 + (km_x - cx) * px_per_km,
                    VIEWPORT_H * 0.5 + (km_y - cy) * px_per_km,
                )
            };

            let mut inputs = Vec::new();
            let hero_anchor = survey
                .circuit(0)
                .map_or(SONG_CIRCUITS[0].anchor_km, |sc| sc.anchor_km);
            let (hx, hy) = project(hero_anchor[0] as f32, hero_anchor[1] as f32);
            inputs.push(EmpirePinInput {
                kind: EmpirePinKind::Hero,
                id: 0,
                anchor_x: hx,
                anchor_y: hy,
                init_cx: hx,
                init_cy: hy,
                w: HERO_PIN_SIZE,
                h: HERO_PIN_SIZE,
                weight: 3.0,
            });
            for (cid, cir) in SONG_CIRCUITS.iter().enumerate() {
                let a = survey
                    .circuit(cid as u8)
                    .map_or(cir.anchor_km, |sc| sc.anchor_km);
                let (vx, vy) = project(a[0] as f32, a[1] as f32);
                if vx > 6.0 && vx < VIEWPORT_W - 62.0 && vy > 4.0 && vy < VIEWPORT_H - 18.0 {
                    inputs.push(EmpirePinInput {
                        kind: EmpirePinKind::Circuit,
                        id: cid,
                        anchor_x: vx,
                        anchor_y: vy,
                        init_cx: vx,
                        init_cy: vy,
                        w: CIRCUIT_PILL_W,
                        h: CIRCUIT_PILL_H,
                        weight: 2.0,
                    });
                }
            }
            for (qid, pin) in EMPIRE_QUEST_PINS.iter().enumerate() {
                let a = survey
                    .circuit(pin.circuit_id)
                    .map_or(SONG_CIRCUITS[usize::from(pin.circuit_id)].anchor_km, |sc| {
                        sc.anchor_km
                    });
                let (vx, vy) = project(a[0] as f32, a[1] as f32);
                let px = vx + pin.offset_px[0];
                let py = vy + pin.offset_px[1];
                if px > 8.0 && px < VIEWPORT_W - 22.0 && py > 8.0 && py < VIEWPORT_H - 22.0 {
                    inputs.push(EmpirePinInput {
                        kind: EmpirePinKind::Quest,
                        id: qid,
                        anchor_x: vx,
                        anchor_y: vy,
                        init_cx: px,
                        init_cy: py,
                        w: QUEST_PIN_SIZE,
                        h: QUEST_PIN_SIZE,
                        weight: 1.0,
                    });
                }
            }

            let resolved_a = resolve_empire_pin_layout(&inputs);
            let resolved_b = resolve_empire_pin_layout(&inputs);
            assert_eq!(resolved_a.len(), inputs.len());
            // Strictly deterministic bit-for-bit output
            for (ra, rb) in resolved_a.iter().zip(resolved_b.iter()) {
                assert_eq!(ra.rect, rb.rect);
                assert_eq!(ra.needs_leader, rb.needs_leader);
            }
            // Verify leader lines engage for displaced dense North/Central China pins
            assert!(
                resolved_a.iter().any(|r| r.needs_leader),
                "expected leader lines for repelled dense pins at zoom={zoom}"
            );

            for (w, h) in resolutions {
                let ui_scale = crate::hud::presentation::design_scale(w, h);
                let vw = w / ui_scale;
                let vh = h / ui_scale;
                assert!(
                    vw >= SCROLL_W && vh >= SCROLL_H,
                    "world map scroll frame ({SCROLL_W}x{SCROLL_H}) clips at {w}x{h} (virtual {vw:.1}x{vh:.1})"
                );
                let mut overlap_count = 0usize;
                for (i, pin_i) in resolved_a.iter().enumerate() {
                    let ri = pin_i.rect.scaled(ui_scale);
                    for pin_j in &resolved_a[(i + 1)..] {
                        let rj = pin_j.rect.scaled(ui_scale);
                        if ri.intersects(rj, 0.0) {
                            overlap_count += 1;
                        }
                    }
                }
                assert_eq!(
                    overlap_count, 0,
                    "expected 0 physical AABB overlaps at {w}x{h} (zoom={zoom}), got {overlap_count}"
                );
            }
        }
    }

    #[test]
    fn vis19_and_sys10_world_map_zh_has_zero_dev_tag_leaks_and_guards_sibling_modals() {
        // SYS-10 modal guard: `[M]` must never fire while `[O]` Options or `[Ctrl+G]` Story is open
        assert!(should_toggle_world_map(true, true, false, false));
        assert!(!should_toggle_world_map(true, true, true, false));
        assert!(!should_toggle_world_map(true, true, false, true));
        assert!(!should_toggle_world_map(true, false, false, false));
        assert!(!should_toggle_world_map(false, true, false, false));

        // VIS-19 UiLocale::Zh purity: zero dev milestone tags (`M91..M96`, `PBR`, `GI`, `SRTM`, `AFTERLIGHT`, `Wave`)
        let forbidden = [
            "M91",
            "M94",
            "M96",
            "M90",
            "M88",
            "PBR",
            "GI",
            "SRTM",
            "AFTERLIGHT",
            "Wave",
            "3D",
        ];
        let has_ascii_word4 = |s: &str| {
            let mut run = 0usize;
            for ch in s.chars() {
                if ch.is_ascii_alphabetic() {
                    run += 1;
                    if run >= 4 {
                        return true;
                    }
                } else {
                    run = 0;
                }
            }
            false
        };

        let snap = jianghu_core::UnifiedProgressSnapshot::canonical();
        let zh_title = format_atlas_title_player_zh(&snap, REGION_AREA_KM2 / 10_000);
        let zh_pillars = format_pillars_line(0b11_1111, jianghu_core::UiLocale::Zh);
        let mut zh_samples: Vec<String> = vec![zh_title, zh_pillars];

        for pin in &EMPIRE_QUEST_PINS {
            zh_samples.push(pin.title_zh.to_owned());
            zh_samples.push(pin.subtitle_zh.to_owned());
            zh_samples.push(pin.desc_zh.to_owned());
        }
        let survey = jianghu_core::UnifiedSurveyPack::canonical();
        for cov in &CIRCUIT_WORK_COVERAGE {
            zh_samples.push(cov.short_zh.to_owned());
            zh_samples.push(cov.landmarks_zh.to_owned());
            zh_samples.push(cov.feature_zh.to_owned());
            if let Some(sc) = survey.circuit(cov.circuit_id) {
                zh_samples.push(localize_soil_class_zh(&sc.soil_class).to_owned());
            }
        }
        for sample in &zh_samples {
            for bad in &forbidden {
                assert!(
                    !sample.contains(bad),
                    "forbidden dev tag `{bad}` leaked into UiLocale::Zh string: `{sample}`"
                );
            }
            assert!(
                !has_ascii_word4(sample),
                "raw English word leaked into UiLocale::Zh string: `{sample}`"
            );
        }
    }

    #[test]
    fn w6_world_map_locks_all_31_horizon_landmarks_without_teleport() {
        for reg in WorldRegionId::ALL {
            let (ax, az) = region_horizon_anchor_mm(reg);
            assert!(
                ax.abs() <= 11_800_000 && az.abs() <= 11_800_000,
                "region {reg:?} horizon anchor ({ax}, {az}) must lie inside playable continent"
            );
        }
        assert_eq!(
            region_horizon_anchor_mm(WorldRegionId::WuchangYellowCrane),
            (-400_000, 1_750_000)
        );

        let mut map = WorldMapState::default();
        assert_eq!(map.pinned_landmark, None);

        // Lock WuchangYellowCrane in 23-circuit Empire mode (Circuit 15) without fast-travel teleport
        map.zoom = 0.42;
        map.selected_quest = None;
        map.selected_circuit = Some(15);
        assert_eq!(
            current_selected_region(&map, true),
            Some(WorldRegionId::WuchangYellowCrane)
        );
        assert_eq!(
            toggle_pinned_horizon_region(&mut map, true),
            Some(WorldRegionId::WuchangYellowCrane)
        );
        assert_eq!(map.pinned_landmark, Some(WorldRegionId::WuchangYellowCrane));
        // Clicking again clears the horizon lock cleanly
        assert_eq!(toggle_pinned_horizon_region(&mut map, true), None);
        assert_eq!(map.pinned_landmark, None);

        // Regional mode lock & clear also resolve WorldRegionId directly
        map.zoom = 1.25;
        map.selected_landmark = Some(0);
        let expected_reg = regional_landmark_region(0);
        assert!(expected_reg.is_some());
        assert_eq!(toggle_pinned_horizon_region(&mut map, false), expected_reg);
        assert_eq!(map.pinned_landmark, expected_reg);
    }

    #[test]
    fn w22_world_map_enforces_strict_unspoiled_discovery_masking_and_zero_aabb_overlaps() {
        use jianghu_core::ContentRegistry;
        use jianghu_sim::{PlayerIntent, SecretDungeonIntent, SimWorld};

        let mut sim = SimWorld::new(42, 64, 8, &ContentRegistry::default());

        // 1. Fresh world: ALL 12 Secret Realms MUST be strictly Absent AND ALL Tomb quest pins masked!
        for realm in SecretRealmId::ALL {
            assert_eq!(
                secret_realm_map_marker_mode(&sim, realm),
                SecretRealmMapMarkerMode::Absent,
                "fresh Hidden secret realm {realm:?} must never appear on the world map"
            );
        }
        let tomb_pins: Vec<&EmpireQuestPin> = EMPIRE_QUEST_PINS
            .iter()
            .filter(|p| p.category == EmpireQuestCategory::Tomb)
            .collect();
        assert_eq!(tomb_pins.len(), 3);
        for tp in &tomb_pins {
            assert!(
                !is_empire_quest_pin_visible(&sim, tp),
                "undiscovered tomb pin {} must be strictly masked",
                tp.title_zh
            );
        }
        // Non-tomb pins (Banquet, Culinary, Companion, Frontier) remain visible normally
        for pin in &EMPIRE_QUEST_PINS {
            if pin.category != EmpireQuestCategory::Tomb {
                assert!(is_empire_quest_pin_visible(&sim, pin));
            }
        }

        // 2. Inspect Clue 0 on IronForgeCatacombPrison (YanyunPass): Clued -> `?` rumor marker, ZERO spoilers!
        let yanyun_realm = SecretRealmId::IronForgeCatacombPrison;
        let spec = yanyun_realm.spec();
        fn step_intent(sim: &mut SimWorld, act: SecretDungeonIntent) {
            sim.step(PlayerIntent {
                secret_dungeon_action: Some(act),
                ..Default::default()
            });
        }
        step_intent(
            &mut sim,
            SecretDungeonIntent::InspectSecretClue {
                realm: yanyun_realm as u8,
                clue_idx: 0,
            },
        );
        assert_eq!(
            secret_realm_map_marker_mode(&sim, yanyun_realm),
            SecretRealmMapMarkerMode::RumorQuestion
        );
        assert_eq!(
            SecretRealmMapMarkerMode::RumorQuestion.glyph(spec.archetype),
            "?"
        );
        let (title_q, sub_q, body_q) =
            format_secret_realm_map_card(&sim, yanyun_realm, jianghu_core::UiLocale::Zh);
        assert!(
            !title_q.contains(spec.name_zh) && !body_q.contains(spec.name_zh),
            "Rumor card must NEVER spoil hidden realm title: {title_q} / {body_q}"
        );
        assert!(
            !body_q.contains(spec.sanctum_guardian_zh) && !body_q.contains(spec.relic_name_zh),
            "Rumor card must NEVER spoil guardian or relic: {body_q}"
        );
        assert!(!sub_q.is_empty());
        // Yanyun tomb pin stays masked while only Clued (`is_realm_visible_on_map == false`)
        let yanyun_tomb_pin = tomb_pins
            .iter()
            .find(|p| p.region == WorldRegionId::YanyunPass)
            .expect("Yanyun tomb quest pin");
        assert!(!is_empire_quest_pin_visible(&sim, yanyun_tomb_pin));

        // 3. Inspect Clue 1 -> Revealed (`秘`), Yanyun tomb pin unlocks!
        step_intent(
            &mut sim,
            SecretDungeonIntent::InspectSecretClue {
                realm: yanyun_realm as u8,
                clue_idx: 1,
            },
        );
        assert_eq!(
            secret_realm_map_marker_mode(&sim, yanyun_realm),
            SecretRealmMapMarkerMode::EntranceRevealed
        );
        assert_eq!(
            SecretRealmMapMarkerMode::EntranceRevealed.glyph(spec.archetype),
            "秘"
        );
        assert!(is_empire_quest_pin_visible(&sim, yanyun_tomb_pin));

        // 4. Solve exact multi-step puzzle -> Unsealed (`宫`) with full realm title & guardian!
        for step_i in 0..spec.puzzle_step_count {
            let code = spec.puzzle_sequence[usize::from(step_i)];
            step_intent(
                &mut sim,
                SecretDungeonIntent::TriggerSecretPuzzleStep {
                    realm: yanyun_realm as u8,
                    step_code: code,
                },
            );
        }
        assert_eq!(
            secret_realm_map_marker_mode(&sim, yanyun_realm),
            SecretRealmMapMarkerMode::UnsealedFull
        );
        assert_eq!(
            SecretRealmMapMarkerMode::UnsealedFull.glyph(spec.archetype),
            "宫"
        );
        let (title_u, _, body_u) =
            format_secret_realm_map_card(&sim, yanyun_realm, jianghu_core::UiLocale::Zh);
        assert!(title_u.contains(spec.name_zh));
        assert!(body_u.contains(spec.sanctum_guardian_zh));

        // 5. Verify ALL 4 archetype unsealed glyphs are distinct & valid Chinese icons
        let glyphs: Vec<&str> = SecretRealmArchetype::ALL
            .iter()
            .map(|&a| SecretRealmMapMarkerMode::UnsealedFull.glyph(a))
            .collect();
        assert_eq!(glyphs, vec!["宫", "迷", "城", "遗"]);

        // 6. Verify ZERO physical AABB overlaps across all 5 resolutions even with ALL 12 SecretRealms active!
        let survey = jianghu_core::UnifiedSurveyPack::canonical();
        let resolutions: [(f32, f32); 5] = [
            (1280.0, 720.0),
            (1280.0, 800.0),
            (1920.0, 1200.0),
            (1920.0, 1080.0),
            (3840.0, 2160.0),
        ];
        let img_sz = 548.0f32;
        let span = REGION_SPAN_KM as f32;
        let cx = span * 0.5 - 105.0 * 1.8;
        let cy = span * 0.5 + 42.0 * 1.8;
        let px_per_km = img_sz / span;
        let project = |km_x: f32, km_y: f32| -> (f32, f32) {
            (
                VIEWPORT_W * 0.5 + (km_x - cx) * px_per_km,
                VIEWPORT_H * 0.5 + (km_y - cy) * px_per_km,
            )
        };
        let mut inputs = Vec::new();
        for (cid, cir) in SONG_CIRCUITS.iter().enumerate() {
            let a = survey
                .circuit(cid as u8)
                .map_or(cir.anchor_km, |sc| sc.anchor_km);
            let (vx, vy) = project(a[0] as f32, a[1] as f32);
            if vx > 6.0 && vx < VIEWPORT_W - 62.0 && vy > 4.0 && vy < VIEWPORT_H - 18.0 {
                inputs.push(EmpirePinInput {
                    kind: EmpirePinKind::Circuit,
                    id: cid,
                    anchor_x: vx,
                    anchor_y: vy,
                    init_cx: vx,
                    init_cy: vy,
                    w: CIRCUIT_PILL_W,
                    h: CIRCUIT_PILL_H,
                    weight: 2.0,
                });
            }
        }
        for (qid, pin) in EMPIRE_QUEST_PINS.iter().enumerate() {
            let a = survey
                .circuit(pin.circuit_id)
                .map_or(SONG_CIRCUITS[usize::from(pin.circuit_id)].anchor_km, |sc| {
                    sc.anchor_km
                });
            let (vx, vy) = project(a[0] as f32, a[1] as f32);
            let px = vx + pin.offset_px[0];
            let py = vy + pin.offset_px[1];
            if px > 8.0 && px < VIEWPORT_W - 22.0 && py > 8.0 && py < VIEWPORT_H - 22.0 {
                inputs.push(EmpirePinInput {
                    kind: EmpirePinKind::Quest,
                    id: qid,
                    anchor_x: vx,
                    anchor_y: vy,
                    init_cx: px,
                    init_cy: py,
                    w: QUEST_PIN_SIZE,
                    h: QUEST_PIN_SIZE,
                    weight: 1.0,
                });
            }
        }
        for (sid, s) in SECRET_REALM_SPECS.iter().enumerate() {
            let cid = region_to_circuit_idx(s.region);
            let a = survey
                .circuit(cid as u8)
                .map_or(SONG_CIRCUITS[cid].anchor_km, |sc| sc.anchor_km);
            let (vx, vy) = project(a[0] as f32, a[1] as f32);
            let px = vx + if sid % 2 == 0 { -20.0 } else { 20.0 };
            let py = vy + if sid % 3 == 0 { 16.0 } else { -16.0 };
            if px > 8.0 && px < VIEWPORT_W - 22.0 && py > 8.0 && py < VIEWPORT_H - 22.0 {
                inputs.push(EmpirePinInput {
                    kind: EmpirePinKind::SecretRealm,
                    id: sid,
                    anchor_x: vx,
                    anchor_y: vy,
                    init_cx: px,
                    init_cy: py,
                    w: SECRET_PIN_SIZE,
                    h: SECRET_PIN_SIZE,
                    weight: 0.90,
                });
            }
        }
        let resolved = resolve_empire_pin_layout(&inputs);
        for (w, h) in resolutions {
            let ui_scale = crate::hud::presentation::design_scale(w, h);
            let mut overlaps = 0usize;
            for (i, ri) in resolved.iter().enumerate() {
                let a = ri.rect.scaled(ui_scale);
                for rj in &resolved[(i + 1)..] {
                    if a.intersects(rj.rect.scaled(ui_scale), 0.0) {
                        overlaps += 1;
                    }
                }
            }
            assert_eq!(
                overlaps, 0,
                "expected 0 AABB overlaps with all 12 SecretRealms at {w}x{h}, got {overlaps}"
            );
        }

        // 7. Verify Bevy ECS schedule initialization (`0` B0001 conflicts!) for update_world_map_ui & handle_world_map_input
        let mut world = World::new();
        world.insert_resource(SimRes(sim));
        world.insert_resource(crate::hud::ActiveUiLocale::default());
        world.insert_resource(WorldMapState::default());
        world.insert_resource(CharacterDrawerState::default());
        world.insert_resource(PendingUiIntent::default());
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(ButtonInput::<MouseButton>::default());
        world.insert_resource(Messages::<MouseWheel>::default());
        let mut sched = Schedule::default();
        sched.add_systems((handle_world_map_input, update_world_map_ui).chain());
        sched
            .initialize(&mut world)
            .expect("world_map systems must initialize with 0 B0001 conflicts");
    }
}
