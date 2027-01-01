//! M39 God-Tier Northern Song Culinary & Gastronomy Simulation Engine (`庖厨 · 珍馐`).
//!
//! Grounded in `docs/design/SONG_GASTRONOMY_CULINARY_STUDY.md`:
//! - *Dongjing Menghua Lu* (`东京梦华录`): 72 *Zhengdian* winehouses, `州桥夜市`, `食盒外卖`.
//! - *Shanjia Qinggong* (`山家清供`): `蟹酿橙`, `拨霞供`, `梅花汤饼`.
//! - *Wushi Zhongkuilu* (`吴氏中馈录`): `糖脆梅`, Song brining/pickling/curing.
//! - *Beishan Jiujing* (`北山酒经`): `酒曲` fermentation & clay-jar aging (`眉寿黄酒`, `羊羔美酒`, `流霞琼浆`).
//! - *Daguan Chalun* (`大观茶论`): `建盏七汤点茶` whisked Song tea + `茶百戏` + `紫苏熟水` + `冰雪冷元子`.
//!
//! Features:
//! - **36 Historically-Authentic Northern Song Creations** across 6 complete categories
//!   (`珍馐名菜`, `面食汤饼`, `市井小食`, `茶果细点`, `名酿美酒`, `点茶香饮`).
//! - **24 Primary & Preserved Song Ingredients** with terroir, freshness decay & preservation
//!   (`鲜采 / 冰窖冰藏 / 腌渍 / 糟醉 / 风干 / 酒曲发酵`).
//! - **5-Stage Deterministic Culinary Physics & Chemistry Pipeline**
//!   (`选材 → 刀工 → 腌酿 → 火候热化学 → 宋瓷盛器`), computing `色·香·味·形·器` (`0..=100`),
//!   Five-Flavor Balance (`酸·苦·甘·辛·咸`), and Grade (`凡品 → 神品`).
//! - **Closed-Loop 12-Node Culinary Supply Chain** with zero-ex-nihilo conservation, winter `冰窖`
//!   ice reserves, dawn `晓市` wholesale procurement, venue stock & `朱漆食盒` takeout fulfillment,
//!   and 6 live shichen-synchronized societal culinary activities.

use jianghu_core::{RngService, RngStreamId, hash::StateHasher};
use jianghu_world::WorldRegionId;

pub const SONG_INGREDIENT_COUNT: usize = 24;
pub const SONG_DISH_COUNT: usize = 48;
pub const CULINARY_VENUE_COUNT: usize = 5;

/// Wave-9 (`M117`, `SKU-3`): Thermal service profile driving weather-adaptive Song dining & stalls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DishThermalProfile {
    Hot = 0,     // 温热驱寒 (winter/rain priority)
    Neutral = 1, // 平润四季 (all-season pastries/snacks/tea)
    Chilled = 2, // 冰镇消暑 (summer heat >= 27°C priority)
}

impl DishThermalProfile {
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Hot => "温热",
            Self::Neutral => "平润",
            Self::Chilled => "冰镇",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CulinaryCategory {
    SignatureDish = 0, // 珍馐名菜 (8)
    NoodleStaple = 1,  // 面食汤饼 (6)
    StreetSnack = 2,   // 市井小食 (6)
    SongDessert = 3,   // 茶果细点 (6)
    FineLiquor = 4,    // 名酿美酒 (5)
    TeaBeverage = 5,   // 点茶香饮 (5)
}

impl CulinaryCategory {
    pub const ALL: [Self; 6] = [
        Self::SignatureDish,
        Self::NoodleStaple,
        Self::StreetSnack,
        Self::SongDessert,
        Self::FineLiquor,
        Self::TeaBeverage,
    ];

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::SignatureDish => "珍馐名菜",
            Self::NoodleStaple => "面食汤饼",
            Self::StreetSnack => "市井小食",
            Self::SongDessert => "茶果细点",
            Self::FineLiquor => "名酿美酒",
            Self::TeaBeverage => "点茶香饮",
        }
    }

    pub const fn short_zh(self) -> &'static str {
        match self {
            Self::SignatureDish => "名菜",
            Self::NoodleStaple => "汤饼",
            Self::StreetSnack => "小食",
            Self::SongDessert => "细点",
            Self::FineLiquor => "美酒",
            Self::TeaBeverage => "香饮",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SongIngredientId {
    BianCarp = 0,         // 汴河青鲤
    RiverCrab = 1,        // 阳澄河蟹
    DongtingOrange = 2,   // 洞庭蜜柑
    FrontierMutton = 3,   // 塞外绵羊
    PorkBelly = 4,        // 五花猪肉
    TaihuRice = 5,        // 太湖粳米
    GuanzhongFlour = 6,   // 关中麦粉
    SpringBamboo = 7,     // 西湖春笋
    JianxiTeaCake = 8,    // 建溪龙团茶饼
    PerillaLeaf = 9,      // 紫苏嫩叶
    BeishanQuMalt = 10,   // 北山酒曲
    WinterCellarIce = 11, // 冰窖冬冰
    HuainanSalt = 12,     // 淮南精盐
    SilkRoadPepper = 13,  // 西域胡椒香料
    Osmanthus = 14,       // 江南金桂
    GreenPlum = 15,       // 姑苏青梅
    SweetAlmond = 16,     // 巴旦杏仁
    FreshCream = 17,      // 鲜牛乳酪
    LotusRoot = 18,       // 太湖莲藕
    BlackSesame = 19,     // 黑芝麻
    Chestnut = 20,        // 燕山板栗
    FatGoose = 21,        // 淮扬肥鹅
    AgedVinegar = 22,     // 陈年米醋
    GingerScallion = 23,  // 老姜葱蒜
}

impl SongIngredientId {
    pub const fn name_zh(self) -> &'static str {
        INGREDIENT_SPECS[self as usize].name_zh
    }

    pub const fn terroir_zh(self) -> &'static str {
        INGREDIENT_SPECS[self as usize].terroir_zh
    }

    pub const fn base_price_wen(self) -> u16 {
        INGREDIENT_SPECS[self as usize].base_price_wen
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PreservationKind {
    Fresh = 0,       // 鲜采活水
    IceCellar = 1,   // 冰窖冰藏
    SaltBrine = 2,   // 淮盐腌渍
    WineLees = 3,    // 糟醉封坛
    AirCured = 4,    // 霜风阴干
    QuFermented = 5, // 酒曲糖化
}

impl PreservationKind {
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Fresh => "鲜采",
            Self::IceCellar => "冰藏",
            Self::SaltBrine => "腌渍",
            Self::WineLees => "糟醉",
            Self::AirCured => "风干",
            Self::QuFermented => "曲酿",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct IngredientSpec {
    pub id: SongIngredientId,
    pub name_zh: &'static str,
    pub terroir_zh: &'static str,
    pub base_price_wen: u16,
    pub default_preservation: PreservationKind,
}

pub const INGREDIENT_SPECS: [IngredientSpec; SONG_INGREDIENT_COUNT] = [
    IngredientSpec {
        id: SongIngredientId::BianCarp,
        name_zh: "汴河青鲤",
        terroir_zh: "南岸渔港",
        base_price_wen: 16,
        default_preservation: PreservationKind::Fresh,
    },
    IngredientSpec {
        id: SongIngredientId::RiverCrab,
        name_zh: "阳澄河蟹",
        terroir_zh: "姑苏水网",
        base_price_wen: 28,
        default_preservation: PreservationKind::Fresh,
    },
    IngredientSpec {
        id: SongIngredientId::DongtingOrange,
        name_zh: "洞庭蜜柑",
        terroir_zh: "洞庭果园",
        base_price_wen: 14,
        default_preservation: PreservationKind::Fresh,
    },
    IngredientSpec {
        id: SongIngredientId::FrontierMutton,
        name_zh: "塞外绵羊",
        terroir_zh: "北境牧场",
        base_price_wen: 32,
        default_preservation: PreservationKind::IceCellar,
    },
    IngredientSpec {
        id: SongIngredientId::PorkBelly,
        name_zh: "五花猪肉",
        terroir_zh: "青州农庄",
        base_price_wen: 22,
        default_preservation: PreservationKind::Fresh,
    },
    IngredientSpec {
        id: SongIngredientId::TaihuRice,
        name_zh: "太湖粳米",
        terroir_zh: "江南漕运",
        base_price_wen: 10,
        default_preservation: PreservationKind::AirCured,
    },
    IngredientSpec {
        id: SongIngredientId::GuanzhongFlour,
        name_zh: "关中麦粉",
        terroir_zh: "清河石磨",
        base_price_wen: 9,
        default_preservation: PreservationKind::AirCured,
    },
    IngredientSpec {
        id: SongIngredientId::SpringBamboo,
        name_zh: "西湖春笋",
        terroir_zh: "西山竹林",
        base_price_wen: 12,
        default_preservation: PreservationKind::Fresh,
    },
    IngredientSpec {
        id: SongIngredientId::JianxiTeaCake,
        name_zh: "建溪龙团茶",
        terroir_zh: "福建建安",
        base_price_wen: 38,
        default_preservation: PreservationKind::AirCured,
    },
    IngredientSpec {
        id: SongIngredientId::PerillaLeaf,
        name_zh: "紫苏嫩叶",
        terroir_zh: "西山药谷",
        base_price_wen: 11,
        default_preservation: PreservationKind::Fresh,
    },
    IngredientSpec {
        id: SongIngredientId::BeishanQuMalt,
        name_zh: "北山酒曲",
        terroir_zh: "北山曲坊",
        base_price_wen: 18,
        default_preservation: PreservationKind::QuFermented,
    },
    IngredientSpec {
        id: SongIngredientId::WinterCellarIce,
        name_zh: "冰窖冬冰",
        terroir_zh: "青州冰窖",
        base_price_wen: 15,
        default_preservation: PreservationKind::IceCellar,
    },
    IngredientSpec {
        id: SongIngredientId::HuainanSalt,
        name_zh: "淮南精盐",
        terroir_zh: "两淮盐场",
        base_price_wen: 12,
        default_preservation: PreservationKind::SaltBrine,
    },
    IngredientSpec {
        id: SongIngredientId::SilkRoadPepper,
        name_zh: "西域胡椒",
        terroir_zh: "河西商队",
        base_price_wen: 26,
        default_preservation: PreservationKind::AirCured,
    },
    IngredientSpec {
        id: SongIngredientId::Osmanthus,
        name_zh: "江南金桂",
        terroir_zh: "姑苏桃花坞",
        base_price_wen: 15,
        default_preservation: PreservationKind::WineLees,
    },
    IngredientSpec {
        id: SongIngredientId::GreenPlum,
        name_zh: "姑苏青梅",
        terroir_zh: "太湖梅林",
        base_price_wen: 13,
        default_preservation: PreservationKind::SaltBrine,
    },
    IngredientSpec {
        id: SongIngredientId::SweetAlmond,
        name_zh: "巴旦杏仁",
        terroir_zh: "丝路胡商",
        base_price_wen: 19,
        default_preservation: PreservationKind::AirCured,
    },
    IngredientSpec {
        id: SongIngredientId::FreshCream,
        name_zh: "鲜牛乳酪",
        terroir_zh: "北郭牧坊",
        base_price_wen: 20,
        default_preservation: PreservationKind::IceCellar,
    },
    IngredientSpec {
        id: SongIngredientId::LotusRoot,
        name_zh: "太湖莲藕",
        terroir_zh: "碧波苇荡",
        base_price_wen: 11,
        default_preservation: PreservationKind::Fresh,
    },
    IngredientSpec {
        id: SongIngredientId::BlackSesame,
        name_zh: "黑芝麻",
        terroir_zh: "汴东农市",
        base_price_wen: 10,
        default_preservation: PreservationKind::AirCured,
    },
    IngredientSpec {
        id: SongIngredientId::Chestnut,
        name_zh: "燕山板栗",
        terroir_zh: "北境山麓",
        base_price_wen: 13,
        default_preservation: PreservationKind::AirCured,
    },
    IngredientSpec {
        id: SongIngredientId::FatGoose,
        name_zh: "淮扬肥鹅",
        terroir_zh: "南岸苇塘",
        base_price_wen: 27,
        default_preservation: PreservationKind::Fresh,
    },
    IngredientSpec {
        id: SongIngredientId::AgedVinegar,
        name_zh: "陈年米醋",
        terroir_zh: "青州醋坊",
        base_price_wen: 9,
        default_preservation: PreservationKind::WineLees,
    },
    IngredientSpec {
        id: SongIngredientId::GingerScallion,
        name_zh: "老姜葱蒜",
        terroir_zh: "菜园晓市",
        base_price_wen: 6,
        default_preservation: PreservationKind::Fresh,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CulinaryMethod {
    SlowBraise = 0,       // 文火慢炖
    HighWokSear = 1,      // 武火猛炒
    BambooSteam = 2,      // 隔水竹蒸
    CharcoalRoast = 3,    // 果木炭炙
    SevenPourDiancha = 4, // 七汤点茶
    IceCellarChill = 5,   // 冰窖冷镇
    QuJarFerment = 6,     // 曲酿陈坛
}

impl CulinaryMethod {
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::SlowBraise => "文火慢炖",
            Self::HighWokSear => "武火猛炒",
            Self::BambooSteam => "隔水竹蒸",
            Self::CharcoalRoast => "果木炭炙",
            Self::SevenPourDiancha => "七汤点茶",
            Self::IceCellarChill => "冰窖冷镇",
            Self::QuJarFerment => "曲酿陈坛",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum KnifeTechnique {
    SashimiSlice = 0,   // 薄如蝉翼·片脍
    FineJulienne = 1,   // 细丝切配
    DongpoSquare = 2,   // 方斩匀块
    HollowStuff = 3,    // 酿空留盖
    PastryLaminate = 4, // 十八层擀酥
    StoneMillGrind = 5, // 石磨碾末过罗
}

impl KnifeTechnique {
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::SashimiSlice => "片脍",
            Self::FineJulienne => "细丝",
            Self::DongpoSquare => "方斩",
            Self::HollowStuff => "酿空",
            Self::PastryLaminate => "擀酥",
            Self::StoneMillGrind => "碾末",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SongVessel {
    RuCeladonPlate = 0,     // 汝窑天青盘
    JianHaresFurBowl = 1,   // 建盏兔毫碗
    DingWhitePorcelain = 2, // 定窑白瓷碗
    LongquanCeladon = 3,    // 龙泉青瓷盘
    CopperHotpot = 4,       // 双耳铜锅
    RedLacquerBox = 5,      // 朱漆攒盒
    QingbaiWineEwer = 6,    // 青白瓷酒樽
    BronzeIceTub = 7,       // 铜箍冰鉴
}

impl SongVessel {
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::RuCeladonPlate => "汝窑天青盘",
            Self::JianHaresFurBowl => "建盏兔毫碗",
            Self::DingWhitePorcelain => "定窑白瓷碗",
            Self::LongquanCeladon => "龙泉青瓷盘",
            Self::CopperHotpot => "双耳铜锅",
            Self::RedLacquerBox => "朱漆攒盒",
            Self::QingbaiWineEwer => "青白瓷酒樽",
            Self::BronzeIceTub => "铜箍冰鉴",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum CulinaryGrade {
    Common = 0,    // 凡品
    Fine = 1,      // 精品
    Delicacy = 2,  // 珍馐
    Exquisite = 3, // 绝味
    Divine = 4,    // 神品
}

impl CulinaryGrade {
    pub const fn from_score(avg: u8) -> Self {
        match avg {
            94..=100 => Self::Divine,
            86..=93 => Self::Exquisite,
            76..=85 => Self::Delicacy,
            64..=75 => Self::Fine,
            _ => Self::Common,
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Common => "凡品",
            Self::Fine => "精品",
            Self::Delicacy => "珍馐",
            Self::Exquisite => "绝味",
            Self::Divine => "神品",
        }
    }
}

/// Complete historical + mechanical recipe specification for one of the 48 Northern Song creations.
#[derive(Clone, Copy, Debug)]
pub struct SongDishSpec {
    pub id: u8,
    pub category: CulinaryCategory,
    pub name_zh: &'static str,
    pub source_zh: &'static str,
    pub method: CulinaryMethod,
    pub knife: KnifeTechnique,
    pub ideal_vessel: SongVessel,
    pub venue_idx: u8, // 0=清河酒楼, 1=建盏茶坊, 2=糖酪茶果铺, 3=北山酒坊, 4=州桥夜市摊
    pub ingredients: [(SongIngredientId, u8); 3],
    /// Five-Flavor Pentagon (`[酸, 苦, 甘, 辛, 咸]`, `0..=100`).
    pub five_flavors: [u8; 5],
    pub base_price_wen: u16,
    pub satiety_bps: u16,
    pub hydration_bps: u16,
    pub qi_buff_bps: u16,
    pub qinggong_buff_bps: u16,
    pub social_charm_bps: u16,
    pub thermal: DishThermalProfile,
    pub region_affinity: Option<WorldRegionId>,
    pub flavor_note_zh: &'static str,
}

use SongIngredientId as Ing;

/// All 48 historically-documented Northern Song dishes, noodles, street snacks, desserts, liquors & teas.
pub const SONG_MENU: [SongDishSpec; SONG_DISH_COUNT] = [
    // --- 1. 珍馐名菜 (0..8) ---
    SongDishSpec {
        id: 0,
        category: CulinaryCategory::SignatureDish,
        name_zh: "蟹酿橙",
        source_zh: "《山家清供》",
        method: CulinaryMethod::BambooSteam,
        knife: KnifeTechnique::HollowStuff,
        ideal_vessel: SongVessel::RuCeladonPlate,
        venue_idx: 0,
        ingredients: [
            (Ing::RiverCrab, 1),
            (Ing::DongtingOrange, 1),
            (Ing::AgedVinegar, 1),
        ],
        five_flavors: [35, 5, 78, 22, 42],
        base_price_wen: 96,
        satiety_bps: 4_200,
        hydration_bps: 1_200,
        qi_buff_bps: 1_450,
        qinggong_buff_bps: 680,
        social_charm_bps: 1_200,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::SuzhouPeachTerrace),
        flavor_note_zh: "洞庭蜜柑剜瓤酿阳澄蟹黄，隔水竹蒸，柑香沁入蟹鲜。",
    },
    SongDishSpec {
        id: 1,
        category: CulinaryCategory::SignatureDish,
        name_zh: "东坡焖肉",
        source_zh: "《猪肉颂》",
        method: CulinaryMethod::SlowBraise,
        knife: KnifeTechnique::DongpoSquare,
        ideal_vessel: SongVessel::LongquanCeladon,
        venue_idx: 0,
        ingredients: [
            (Ing::PorkBelly, 1),
            (Ing::BeishanQuMalt, 1),
            (Ing::GingerScallion, 1),
        ],
        five_flavors: [10, 5, 82, 18, 68],
        base_price_wen: 84,
        satiety_bps: 5_400,
        hydration_bps: 600,
        qi_buff_bps: 1_600,
        qinggong_buff_bps: 320,
        social_charm_bps: 950,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::LinanWestLake),
        flavor_note_zh: "慢著火、少著水，火候足时它自美；色如玛瑙、酥烂不腻。",
    },
    SongDishSpec {
        id: 2,
        category: CulinaryCategory::SignatureDish,
        name_zh: "宋嫂鱼羹",
        source_zh: "《梦粱录》",
        method: CulinaryMethod::SlowBraise,
        knife: KnifeTechnique::FineJulienne,
        ideal_vessel: SongVessel::DingWhitePorcelain,
        venue_idx: 0,
        ingredients: [
            (Ing::BianCarp, 1),
            (Ing::SpringBamboo, 1),
            (Ing::AgedVinegar, 1),
        ],
        five_flavors: [48, 0, 55, 20, 52],
        base_price_wen: 72,
        satiety_bps: 3_800,
        hydration_bps: 2_600,
        qi_buff_bps: 1_150,
        qinggong_buff_bps: 540,
        social_charm_bps: 880,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::LinanWestLake),
        flavor_note_zh: "青鲤拆丝佐春笋米醋勾芡，色泽金亮，鲜似蟹羹。",
    },
    SongDishSpec {
        id: 3,
        category: CulinaryCategory::SignatureDish,
        name_zh: "汴京炙羊肉",
        source_zh: "《东京梦华录》",
        method: CulinaryMethod::CharcoalRoast,
        knife: KnifeTechnique::DongpoSquare,
        ideal_vessel: SongVessel::LongquanCeladon,
        venue_idx: 0,
        ingredients: [
            (Ing::FrontierMutton, 1),
            (Ing::SilkRoadPepper, 1),
            (Ing::HuainanSalt, 1),
        ],
        five_flavors: [8, 6, 44, 72, 76],
        base_price_wen: 92,
        satiety_bps: 5_200,
        hydration_bps: 400,
        qi_buff_bps: 1_550,
        qinggong_buff_bps: 480,
        social_charm_bps: 820,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::BianjingMetro),
        flavor_note_zh: "北宋正店头牌，果木炭火慢炙，撒西域胡椒焦香四溢。",
    },
    SongDishSpec {
        id: 4,
        category: CulinaryCategory::SignatureDish,
        name_zh: "清蒸汴河鲤",
        source_zh: "《清明上河图》",
        method: CulinaryMethod::BambooSteam,
        knife: KnifeTechnique::SashimiSlice,
        ideal_vessel: SongVessel::RuCeladonPlate,
        venue_idx: 0,
        ingredients: [
            (Ing::BianCarp, 1),
            (Ing::GingerScallion, 1),
            (Ing::HuainanSalt, 1),
        ],
        five_flavors: [14, 0, 62, 24, 56],
        base_price_wen: 66,
        satiety_bps: 4_000,
        hydration_bps: 1_200,
        qi_buff_bps: 1_050,
        qinggong_buff_bps: 620,
        social_charm_bps: 740,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::QingheTown),
        flavor_note_zh: "南岸渔港现捕青鲤，姜丝葱白竹笼猛蒸，肉嫩如玉。",
    },
    SongDishSpec {
        id: 5,
        category: CulinaryCategory::SignatureDish,
        name_zh: "拨霞供·铜锅涮肉",
        source_zh: "《山家清供》",
        method: CulinaryMethod::SlowBraise,
        knife: KnifeTechnique::SashimiSlice,
        ideal_vessel: SongVessel::CopperHotpot,
        venue_idx: 0,
        ingredients: [
            (Ing::FrontierMutton, 1),
            (Ing::SilkRoadPepper, 1),
            (Ing::SpringBamboo, 1),
        ],
        five_flavors: [18, 4, 58, 64, 62],
        base_price_wen: 88,
        satiety_bps: 4_600,
        hydration_bps: 2_200,
        qi_buff_bps: 1_480,
        qinggong_buff_bps: 520,
        social_charm_bps: 1_150,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::BianjingMetro),
        flavor_note_zh: "浪涌晴江雪，风翻晚照霞；双耳铜锅沸汤涮薄肉，雅俗共赏。",
    },
    SongDishSpec {
        id: 6,
        category: CulinaryCategory::SignatureDish,
        name_zh: "金齑玉脍",
        source_zh: "《东京梦华录》",
        method: CulinaryMethod::IceCellarChill,
        knife: KnifeTechnique::SashimiSlice,
        ideal_vessel: SongVessel::RuCeladonPlate,
        venue_idx: 0,
        ingredients: [
            (Ing::BianCarp, 1),
            (Ing::DongtingOrange, 1),
            (Ing::WinterCellarIce, 1),
        ],
        five_flavors: [42, 6, 68, 36, 46],
        base_price_wen: 82,
        satiety_bps: 3_400,
        hydration_bps: 1_500,
        qi_buff_bps: 1_260,
        qinggong_buff_bps: 860,
        social_charm_bps: 1_080,
        thermal: DishThermalProfile::Chilled,
        region_affinity: Some(WorldRegionId::SuzhouPeachTerrace),
        flavor_note_zh: "刀工片脍薄如蝉翼，冰盘衬底，金橙蒜齑调鲜。",
    },
    SongDishSpec {
        id: 7,
        category: CulinaryCategory::SignatureDish,
        name_zh: "莲房鱼包",
        source_zh: "《山家清供》",
        method: CulinaryMethod::BambooSteam,
        knife: KnifeTechnique::HollowStuff,
        ideal_vessel: SongVessel::LongquanCeladon,
        venue_idx: 0,
        ingredients: [
            (Ing::BianCarp, 1),
            (Ing::LotusRoot, 1),
            (Ing::BeishanQuMalt, 1),
        ],
        five_flavors: [12, 10, 74, 16, 48],
        base_price_wen: 76,
        satiety_bps: 3_900,
        hydration_bps: 1_400,
        qi_buff_bps: 1_180,
        qinggong_buff_bps: 740,
        social_charm_bps: 980,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::YangzhouCanal),
        flavor_note_zh: "嫩藕莲蓬酿入酒腌鲜鱼，蒸熟清香扑鼻，雅似荷池。",
    },
    // --- 2. 面食汤饼 (8..14) ---
    SongDishSpec {
        id: 8,
        category: CulinaryCategory::NoodleStaple,
        name_zh: "羊肉汤饼",
        source_zh: "《东京梦华录》",
        method: CulinaryMethod::SlowBraise,
        knife: KnifeTechnique::FineJulienne,
        ideal_vessel: SongVessel::DingWhitePorcelain,
        venue_idx: 4,
        ingredients: [
            (Ing::GuanzhongFlour, 1),
            (Ing::FrontierMutton, 1),
            (Ing::GingerScallion, 1),
        ],
        five_flavors: [12, 0, 52, 42, 68],
        base_price_wen: 28,
        satiety_bps: 4_400,
        hydration_bps: 2_800,
        qi_buff_bps: 880,
        qinggong_buff_bps: 420,
        social_charm_bps: 420,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::QingheTown),
        flavor_note_zh: "宋人称面条为汤饼，羊骨熬出乳白奶汤，晨起一碗暖透丹田。",
    },
    SongDishSpec {
        id: 9,
        category: CulinaryCategory::NoodleStaple,
        name_zh: "水晶脍饺",
        source_zh: "《东京梦华录》",
        method: CulinaryMethod::BambooSteam,
        knife: KnifeTechnique::PastryLaminate,
        ideal_vessel: SongVessel::RedLacquerBox,
        venue_idx: 0,
        ingredients: [
            (Ing::GuanzhongFlour, 1),
            (Ing::RiverCrab, 1),
            (Ing::SpringBamboo, 1),
        ],
        five_flavors: [14, 0, 66, 18, 54],
        base_price_wen: 44,
        satiety_bps: 3_600,
        hydration_bps: 900,
        qi_buff_bps: 960,
        qinggong_buff_bps: 640,
        social_charm_bps: 760,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::BianjingMetro),
        flavor_note_zh: "薄皮透亮如水晶，内裹蟹肉春笋鲜汁，樊楼点心头牌。",
    },
    SongDishSpec {
        id: 10,
        category: CulinaryCategory::NoodleStaple,
        name_zh: "武大炊饼",
        source_zh: "《东京梦华录》",
        method: CulinaryMethod::BambooSteam,
        knife: KnifeTechnique::PastryLaminate,
        ideal_vessel: SongVessel::RedLacquerBox,
        venue_idx: 4,
        ingredients: [
            (Ing::GuanzhongFlour, 1),
            (Ing::HuainanSalt, 1),
            (Ing::BlackSesame, 1),
        ],
        five_flavors: [5, 0, 62, 6, 38],
        base_price_wen: 12,
        satiety_bps: 3_500,
        hydration_bps: 300,
        qi_buff_bps: 460,
        qinggong_buff_bps: 380,
        social_charm_bps: 280,
        thermal: DishThermalProfile::Neutral,
        region_affinity: Some(WorldRegionId::QingheTown),
        flavor_note_zh: "宋仁宗讳‘蒸’改称炊饼，麦香暄软，乃晓市百姓早膳根本。",
    },
    SongDishSpec {
        id: 11,
        category: CulinaryCategory::NoodleStaple,
        name_zh: "胡麻烧饼",
        source_zh: "《梦粱录》",
        method: CulinaryMethod::CharcoalRoast,
        knife: KnifeTechnique::PastryLaminate,
        ideal_vessel: SongVessel::RedLacquerBox,
        venue_idx: 4,
        ingredients: [
            (Ing::GuanzhongFlour, 1),
            (Ing::BlackSesame, 1),
            (Ing::HuainanSalt, 1),
        ],
        five_flavors: [4, 6, 58, 12, 46],
        base_price_wen: 14,
        satiety_bps: 3_400,
        hydration_bps: 200,
        qi_buff_bps: 480,
        qinggong_buff_bps: 440,
        social_charm_bps: 300,
        thermal: DishThermalProfile::Neutral,
        region_affinity: Some(WorldRegionId::QingheTown),
        flavor_note_zh: "炉壁炭贴烤至金黄鼓脆，满面黑芝麻香气扑街。",
    },
    SongDishSpec {
        id: 12,
        category: CulinaryCategory::NoodleStaple,
        name_zh: "笋蕨菜羹饭",
        source_zh: "《山家清供》",
        method: CulinaryMethod::SlowBraise,
        knife: KnifeTechnique::FineJulienne,
        ideal_vessel: SongVessel::DingWhitePorcelain,
        venue_idx: 0,
        ingredients: [
            (Ing::TaihuRice, 1),
            (Ing::SpringBamboo, 1),
            (Ing::HuainanSalt, 1),
        ],
        five_flavors: [8, 14, 64, 10, 44],
        base_price_wen: 18,
        satiety_bps: 4_100,
        hydration_bps: 1_400,
        qi_buff_bps: 640,
        qinggong_buff_bps: 520,
        social_charm_bps: 520,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::LushanWhiteDeer),
        flavor_note_zh: "太湖新粳炊玉粒，佐山林春笋清羹，清雅养气。",
    },
    SongDishSpec {
        id: 13,
        category: CulinaryCategory::NoodleStaple,
        name_zh: "蟹黄索面",
        source_zh: "《梦粱录》",
        method: CulinaryMethod::HighWokSear,
        knife: KnifeTechnique::FineJulienne,
        ideal_vessel: SongVessel::DingWhitePorcelain,
        venue_idx: 0,
        ingredients: [
            (Ing::GuanzhongFlour, 1),
            (Ing::RiverCrab, 1),
            (Ing::GingerScallion, 1),
        ],
        five_flavors: [16, 0, 72, 22, 60],
        base_price_wen: 58,
        satiety_bps: 4_200,
        hydration_bps: 1_500,
        qi_buff_bps: 1_120,
        qinggong_buff_bps: 580,
        social_charm_bps: 860,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::SuzhouPeachTerrace),
        flavor_note_zh: "银丝细索面拌现拆金黄蟹油，鲜香滑爽。",
    },
    // --- 3. 市井小食 (14..20) ---
    SongDishSpec {
        id: 14,
        category: CulinaryCategory::StreetSnack,
        name_zh: "灌浆馒头",
        source_zh: "《东京梦华录》",
        method: CulinaryMethod::BambooSteam,
        knife: KnifeTechnique::PastryLaminate,
        ideal_vessel: SongVessel::RedLacquerBox,
        venue_idx: 4,
        ingredients: [
            (Ing::GuanzhongFlour, 1),
            (Ing::PorkBelly, 1),
            (Ing::GingerScallion, 1),
        ],
        five_flavors: [10, 0, 68, 16, 62],
        base_price_wen: 22,
        satiety_bps: 3_200,
        hydration_bps: 1_100,
        qi_buff_bps: 720,
        qinggong_buff_bps: 440,
        social_charm_bps: 540,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::BianjingMetro),
        flavor_note_zh: "汴京灌汤包之祖，竹笼掀盖热雾腾空，轻咬满口鲜汁。",
    },
    SongDishSpec {
        id: 15,
        category: CulinaryCategory::StreetSnack,
        name_zh: "旋煎羊白肠",
        source_zh: "《东京梦华录》",
        method: CulinaryMethod::HighWokSear,
        knife: KnifeTechnique::FineJulienne,
        ideal_vessel: SongVessel::LongquanCeladon,
        venue_idx: 4,
        ingredients: [
            (Ing::FrontierMutton, 1),
            (Ing::SilkRoadPepper, 1),
            (Ing::TaihuRice, 1),
        ],
        five_flavors: [8, 5, 46, 68, 74],
        base_price_wen: 26,
        satiety_bps: 3_100,
        hydration_bps: 300,
        qi_buff_bps: 790,
        qinggong_buff_bps: 380,
        social_charm_bps: 480,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::BianjingMetro),
        flavor_note_zh: "州桥夜市铁铛现煎，外脆里糯，羊脂辛香。",
    },
    SongDishSpec {
        id: 16,
        category: CulinaryCategory::StreetSnack,
        name_zh: "油酥千层饼",
        source_zh: "《梦粱录》",
        method: CulinaryMethod::CharcoalRoast,
        knife: KnifeTechnique::PastryLaminate,
        ideal_vessel: SongVessel::RedLacquerBox,
        venue_idx: 4,
        ingredients: [
            (Ing::GuanzhongFlour, 1),
            (Ing::PorkBelly, 1),
            (Ing::BlackSesame, 1),
        ],
        five_flavors: [0, 4, 70, 12, 52],
        base_price_wen: 20,
        satiety_bps: 3_000,
        hydration_bps: 200,
        qi_buff_bps: 620,
        qinggong_buff_bps: 460,
        social_charm_bps: 420,
        thermal: DishThermalProfile::Neutral,
        region_affinity: None,
        flavor_note_zh: "十八层起酥油饼，炭炉烤得层层飞雪酥脆。",
    },
    SongDishSpec {
        id: 17,
        category: CulinaryCategory::StreetSnack,
        name_zh: "糖炒板栗",
        source_zh: "《东京梦华录》",
        method: CulinaryMethod::HighWokSear,
        knife: KnifeTechnique::DongpoSquare,
        ideal_vessel: SongVessel::RedLacquerBox,
        venue_idx: 4,
        ingredients: [
            (Ing::Chestnut, 1),
            (Ing::Osmanthus, 1),
            (Ing::HuainanSalt, 1),
        ],
        five_flavors: [4, 6, 88, 4, 18],
        base_price_wen: 16,
        satiety_bps: 2_400,
        hydration_bps: 200,
        qi_buff_bps: 540,
        qinggong_buff_bps: 520,
        social_charm_bps: 580,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::YanyunPass),
        flavor_note_zh: "黑砂铁锅现炒燕山板栗，桂花饴糖焦甜糯口。",
    },
    SongDishSpec {
        id: 18,
        category: CulinaryCategory::StreetSnack,
        name_zh: "五香卤鹅",
        source_zh: "《梦粱录》",
        method: CulinaryMethod::SlowBraise,
        knife: KnifeTechnique::DongpoSquare,
        ideal_vessel: SongVessel::LongquanCeladon,
        venue_idx: 4,
        ingredients: [
            (Ing::FatGoose, 1),
            (Ing::SilkRoadPepper, 1),
            (Ing::BeishanQuMalt, 1),
        ],
        five_flavors: [12, 8, 56, 54, 72],
        base_price_wen: 42,
        satiety_bps: 3_800,
        hydration_bps: 500,
        qi_buff_bps: 920,
        qinggong_buff_bps: 460,
        social_charm_bps: 660,
        thermal: DishThermalProfile::Neutral,
        region_affinity: Some(WorldRegionId::YangzhouCanal),
        flavor_note_zh: "老卤文火浸煮淮扬肥鹅，斩件佐醋，下酒妙品。",
    },
    SongDishSpec {
        id: 19,
        category: CulinaryCategory::StreetSnack,
        name_zh: "梅花汤饼",
        source_zh: "《山家清供》",
        method: CulinaryMethod::SlowBraise,
        knife: KnifeTechnique::PastryLaminate,
        ideal_vessel: SongVessel::DingWhitePorcelain,
        venue_idx: 4,
        ingredients: [
            (Ing::GuanzhongFlour, 1),
            (Ing::GreenPlum, 1),
            (Ing::GingerScallion, 1),
        ],
        five_flavors: [36, 8, 66, 14, 42],
        base_price_wen: 32,
        satiety_bps: 2_900,
        hydration_bps: 2_100,
        qi_buff_bps: 860,
        qinggong_buff_bps: 740,
        social_charm_bps: 920,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::HengshanYuelu),
        flavor_note_zh: "梅汁和面印成五瓣梅花，入清汤浮沉，雅气满碗。",
    },
    // --- 4. 茶果细点 (20..26) ---
    SongDishSpec {
        id: 20,
        category: CulinaryCategory::SongDessert,
        name_zh: "荷花酥",
        source_zh: "《梦粱录》",
        method: CulinaryMethod::HighWokSear,
        knife: KnifeTechnique::PastryLaminate,
        ideal_vessel: SongVessel::RuCeladonPlate,
        venue_idx: 2,
        ingredients: [
            (Ing::GuanzhongFlour, 1),
            (Ing::LotusRoot, 1),
            (Ing::Osmanthus, 1),
        ],
        five_flavors: [6, 4, 86, 4, 14],
        base_price_wen: 38,
        satiety_bps: 2_200,
        hydration_bps: 400,
        qi_buff_bps: 820,
        qinggong_buff_bps: 780,
        social_charm_bps: 1_240,
        thermal: DishThermalProfile::Neutral,
        region_affinity: Some(WorldRegionId::LinanWestLake),
        flavor_note_zh: "油酥层层绽放如西湖粉莲，茶席细点冠绝江南。",
    },
    SongDishSpec {
        id: 21,
        category: CulinaryCategory::SongDessert,
        name_zh: "桂花糖蒸酥酪",
        source_zh: "《武林旧事》",
        method: CulinaryMethod::BambooSteam,
        knife: KnifeTechnique::StoneMillGrind,
        ideal_vessel: SongVessel::DingWhitePorcelain,
        venue_idx: 2,
        ingredients: [
            (Ing::FreshCream, 1),
            (Ing::BeishanQuMalt, 1),
            (Ing::Osmanthus, 1),
        ],
        five_flavors: [14, 0, 90, 4, 12],
        base_price_wen: 36,
        satiety_bps: 2_100,
        hydration_bps: 1_800,
        qi_buff_bps: 880,
        qinggong_buff_bps: 660,
        social_charm_bps: 1_120,
        thermal: DishThermalProfile::Neutral,
        region_affinity: Some(WorldRegionId::SuzhouPeachTerrace),
        flavor_note_zh: "鲜牛乳点米酒凝成凝脂，洒金桂蜜露，入口即化。",
    },
    SongDishSpec {
        id: 22,
        category: CulinaryCategory::SongDessert,
        name_zh: "荔枝膏",
        source_zh: "《东京梦华录》",
        method: CulinaryMethod::SlowBraise,
        knife: KnifeTechnique::StoneMillGrind,
        ideal_vessel: SongVessel::RedLacquerBox,
        venue_idx: 2,
        ingredients: [
            (Ing::GreenPlum, 1),
            (Ing::DongtingOrange, 1),
            (Ing::Osmanthus, 1),
        ],
        five_flavors: [44, 6, 92, 8, 8],
        base_price_wen: 28,
        satiety_bps: 1_800,
        hydration_bps: 1_400,
        qi_buff_bps: 740,
        qinggong_buff_bps: 720,
        social_charm_bps: 880,
        thermal: DishThermalProfile::Neutral,
        region_affinity: Some(WorldRegionId::GuangzhouFanfang),
        flavor_note_zh: "宋市名膏，乌梅柑橘慢熬成琥珀琼膏，酸甜生津。",
    },
    SongDishSpec {
        id: 23,
        category: CulinaryCategory::SongDessert,
        name_zh: "蜜饯金橘",
        source_zh: "《吴氏中馈录》",
        method: CulinaryMethod::SlowBraise,
        knife: KnifeTechnique::HollowStuff,
        ideal_vessel: SongVessel::RedLacquerBox,
        venue_idx: 2,
        ingredients: [
            (Ing::DongtingOrange, 1),
            (Ing::Osmanthus, 1),
            (Ing::HuainanSalt, 1),
        ],
        five_flavors: [34, 12, 88, 10, 18],
        base_price_wen: 24,
        satiety_bps: 1_600,
        hydration_bps: 900,
        qi_buff_bps: 660,
        qinggong_buff_bps: 680,
        social_charm_bps: 820,
        thermal: DishThermalProfile::Neutral,
        region_affinity: None,
        flavor_note_zh: "划瓣压扁蜜渍成晶莹金花，行旅解渴佳品。",
    },
    SongDishSpec {
        id: 24,
        category: CulinaryCategory::SongDessert,
        name_zh: "糖脆梅",
        source_zh: "《吴氏中馈录》",
        method: CulinaryMethod::IceCellarChill,
        knife: KnifeTechnique::HollowStuff,
        ideal_vessel: SongVessel::RuCeladonPlate,
        venue_idx: 2,
        ingredients: [
            (Ing::GreenPlum, 1),
            (Ing::HuainanSalt, 1),
            (Ing::WinterCellarIce, 1),
        ],
        five_flavors: [64, 10, 78, 4, 24],
        base_price_wen: 22,
        satiety_bps: 1_500,
        hydration_bps: 1_200,
        qi_buff_bps: 680,
        qinggong_buff_bps: 740,
        social_charm_bps: 780,
        thermal: DishThermalProfile::Chilled,
        region_affinity: Some(WorldRegionId::SuzhouPeachTerrace),
        flavor_note_zh: "青梅去核糖冰脆渍，翠色如碧玉，佐茶最宜。",
    },
    SongDishSpec {
        id: 25,
        category: CulinaryCategory::SongDessert,
        name_zh: "艾草青团",
        source_zh: "《岁时广记》",
        method: CulinaryMethod::BambooSteam,
        knife: KnifeTechnique::PastryLaminate,
        ideal_vessel: SongVessel::LongquanCeladon,
        venue_idx: 2,
        ingredients: [
            (Ing::TaihuRice, 1),
            (Ing::PerillaLeaf, 1),
            (Ing::BlackSesame, 1),
        ],
        five_flavors: [4, 18, 78, 8, 16],
        base_price_wen: 20,
        satiety_bps: 2_600,
        hydration_bps: 600,
        qi_buff_bps: 720,
        qinggong_buff_bps: 640,
        social_charm_bps: 760,
        thermal: DishThermalProfile::Neutral,
        region_affinity: Some(WorldRegionId::QingheTown),
        flavor_note_zh: "寒食清明时令细点，草汁濡糯米裹芝麻甜馅。",
    },
    // --- 5. 名酿美酒 (26..31) — 《北山酒经》 ---
    SongDishSpec {
        id: 26,
        category: CulinaryCategory::FineLiquor,
        name_zh: "眉寿黄酒",
        source_zh: "《北山酒经》",
        method: CulinaryMethod::QuJarFerment,
        knife: KnifeTechnique::StoneMillGrind,
        ideal_vessel: SongVessel::QingbaiWineEwer,
        venue_idx: 3,
        ingredients: [
            (Ing::TaihuRice, 1),
            (Ing::BeishanQuMalt, 1),
            (Ing::GingerScallion, 1),
        ],
        five_flavors: [18, 16, 68, 44, 10],
        base_price_wen: 48,
        satiety_bps: 900,
        hydration_bps: 2_800,
        qi_buff_bps: 1_280,
        qinggong_buff_bps: 520,
        social_charm_bps: 1_050,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::BianjingMetro),
        flavor_note_zh: "樊楼招牌正店名酿，泥封三年琥珀透亮，温饮暖脉。",
    },
    SongDishSpec {
        id: 27,
        category: CulinaryCategory::FineLiquor,
        name_zh: "羊羔美酒",
        source_zh: "《北山酒经》",
        method: CulinaryMethod::QuJarFerment,
        knife: KnifeTechnique::DongpoSquare,
        ideal_vessel: SongVessel::QingbaiWineEwer,
        venue_idx: 3,
        ingredients: [
            (Ing::FrontierMutton, 1),
            (Ing::TaihuRice, 1),
            (Ing::BeishanQuMalt, 1),
        ],
        five_flavors: [12, 14, 74, 52, 22],
        base_price_wen: 86,
        satiety_bps: 1_600,
        hydration_bps: 2_400,
        qi_buff_bps: 1_680,
        qinggong_buff_bps: 420,
        social_charm_bps: 1_180,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::YanyunPass),
        flavor_note_zh: "北宋奇酿，鲜羊汁配米曲合酿，醇厚大补元气。",
    },
    SongDishSpec {
        id: 28,
        category: CulinaryCategory::FineLiquor,
        name_zh: "桂花冬酿",
        source_zh: "《武林旧事》",
        method: CulinaryMethod::QuJarFerment,
        knife: KnifeTechnique::StoneMillGrind,
        ideal_vessel: SongVessel::QingbaiWineEwer,
        venue_idx: 3,
        ingredients: [
            (Ing::TaihuRice, 1),
            (Ing::Osmanthus, 1),
            (Ing::BeishanQuMalt, 1),
        ],
        five_flavors: [14, 10, 84, 28, 6],
        base_price_wen: 54,
        satiety_bps: 800,
        hydration_bps: 3_000,
        qi_buff_bps: 1_140,
        qinggong_buff_bps: 740,
        social_charm_bps: 1_260,
        thermal: DishThermalProfile::Neutral,
        region_affinity: Some(WorldRegionId::SuzhouPeachTerrace),
        flavor_note_zh: "江南冬至佳酿，桂香浮动、清甜低醉，文人雅聚首选。",
    },
    SongDishSpec {
        id: 29,
        category: CulinaryCategory::FineLiquor,
        name_zh: "竹叶青酿",
        source_zh: "《北山酒经》",
        method: CulinaryMethod::QuJarFerment,
        knife: KnifeTechnique::FineJulienne,
        ideal_vessel: SongVessel::QingbaiWineEwer,
        venue_idx: 3,
        ingredients: [
            (Ing::SpringBamboo, 1),
            (Ing::BeishanQuMalt, 1),
            (Ing::PerillaLeaf, 1),
        ],
        five_flavors: [12, 28, 56, 56, 8],
        base_price_wen: 62,
        satiety_bps: 700,
        hydration_bps: 2_700,
        qi_buff_bps: 1_360,
        qinggong_buff_bps: 820,
        social_charm_bps: 980,
        thermal: DishThermalProfile::Neutral,
        region_affinity: Some(WorldRegionId::TaishanAscent),
        flavor_note_zh: "淡竹青叶入曲酿就，色泛碧翠，侠客独酌豪气顿生。",
    },
    SongDishSpec {
        id: 30,
        category: CulinaryCategory::FineLiquor,
        name_zh: "樊楼流霞琼浆",
        source_zh: "《东京梦华录》",
        method: CulinaryMethod::QuJarFerment,
        knife: KnifeTechnique::StoneMillGrind,
        ideal_vessel: SongVessel::QingbaiWineEwer,
        venue_idx: 3,
        ingredients: [
            (Ing::TaihuRice, 1),
            (Ing::BeishanQuMalt, 1),
            (Ing::Osmanthus, 1),
        ],
        five_flavors: [16, 12, 82, 48, 8],
        base_price_wen: 112,
        satiety_bps: 1_000,
        hydration_bps: 2_900,
        qi_buff_bps: 1_820,
        qinggong_buff_bps: 860,
        social_charm_bps: 1_450,
        thermal: DishThermalProfile::Neutral,
        region_affinity: Some(WorldRegionId::BianjingMetro),
        flavor_note_zh: "汴京七十二正店之冠，色若流霞，饮罢真气沛然。",
    },
    // --- 6. 点茶香饮 (31..36) — 《大观茶论》 & 《州桥夜市》 ---
    SongDishSpec {
        id: 31,
        category: CulinaryCategory::TeaBeverage,
        name_zh: "建盏七汤点茶",
        source_zh: "《大观茶论》",
        method: CulinaryMethod::SevenPourDiancha,
        knife: KnifeTechnique::StoneMillGrind,
        ideal_vessel: SongVessel::JianHaresFurBowl,
        venue_idx: 1,
        ingredients: [
            (Ing::JianxiTeaCake, 1),
            (Ing::SpringBamboo, 1),
            (Ing::Osmanthus, 1),
        ],
        five_flavors: [6, 46, 72, 8, 6],
        base_price_wen: 64,
        satiety_bps: 600,
        hydration_bps: 3_600,
        qi_buff_bps: 1_420,
        qinggong_buff_bps: 980,
        social_charm_bps: 1_520,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::QuanzhouPort),
        flavor_note_zh: "碾罗建溪龙团，竹筅七汤击拂，兔毫建盏浮雪沫茶百戏。",
    },
    SongDishSpec {
        id: 32,
        category: CulinaryCategory::TeaBeverage,
        name_zh: "紫苏熟水",
        source_zh: "《事林广记》",
        method: CulinaryMethod::SevenPourDiancha,
        knife: KnifeTechnique::FineJulienne,
        ideal_vessel: SongVessel::DingWhitePorcelain,
        venue_idx: 1,
        ingredients: [
            (Ing::PerillaLeaf, 1),
            (Ing::GingerScallion, 1),
            (Ing::DongtingOrange, 1),
        ],
        five_flavors: [22, 18, 64, 28, 8],
        base_price_wen: 24,
        satiety_bps: 500,
        hydration_bps: 4_200,
        qi_buff_bps: 920,
        qinggong_buff_bps: 840,
        social_charm_bps: 960,
        thermal: DishThermalProfile::Neutral,
        region_affinity: Some(WorldRegionId::QingheTown),
        flavor_note_zh: "宋仁宗敕评天下第一香饮子，清芳醒脾、化郁提神。",
    },
    SongDishSpec {
        id: 33,
        category: CulinaryCategory::TeaBeverage,
        name_zh: "冰雪冷元子",
        source_zh: "《东京梦华录》",
        method: CulinaryMethod::IceCellarChill,
        knife: KnifeTechnique::PastryLaminate,
        ideal_vessel: SongVessel::BronzeIceTub,
        venue_idx: 4,
        ingredients: [
            (Ing::WinterCellarIce, 1),
            (Ing::TaihuRice, 1),
            (Ing::Osmanthus, 1),
        ],
        five_flavors: [8, 4, 88, 0, 6],
        base_price_wen: 26,
        satiety_bps: 1_900,
        hydration_bps: 3_800,
        qi_buff_bps: 840,
        qinggong_buff_bps: 920,
        social_charm_bps: 940,
        thermal: DishThermalProfile::Chilled,
        region_affinity: Some(WorldRegionId::BianjingMetro),
        flavor_note_zh: "州桥夜市铜箍冰鉴冷镇，糯米雪丸配桂蜜碎冰，消暑绝味。",
    },
    SongDishSpec {
        id: 34,
        category: CulinaryCategory::TeaBeverage,
        name_zh: "温润杏仁酪",
        source_zh: "《梦粱录》",
        method: CulinaryMethod::SlowBraise,
        knife: KnifeTechnique::StoneMillGrind,
        ideal_vessel: SongVessel::DingWhitePorcelain,
        venue_idx: 1,
        ingredients: [
            (Ing::SweetAlmond, 1),
            (Ing::FreshCream, 1),
            (Ing::TaihuRice, 1),
        ],
        five_flavors: [4, 10, 82, 4, 8],
        base_price_wen: 28,
        satiety_bps: 2_100,
        hydration_bps: 3_400,
        qi_buff_bps: 860,
        qinggong_buff_bps: 680,
        social_charm_bps: 880,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::DunhuangMogao),
        flavor_note_zh: "石磨细研巴旦杏仁配乳酪慢熬，丝滑温润、润肺生津。",
    },
    SongDishSpec {
        id: 35,
        category: CulinaryCategory::TeaBeverage,
        name_zh: "梅子雪泡汤",
        source_zh: "《武林旧事》",
        method: CulinaryMethod::IceCellarChill,
        knife: KnifeTechnique::StoneMillGrind,
        ideal_vessel: SongVessel::BronzeIceTub,
        venue_idx: 4,
        ingredients: [
            (Ing::GreenPlum, 1),
            (Ing::WinterCellarIce, 1),
            (Ing::PerillaLeaf, 1),
        ],
        five_flavors: [72, 12, 74, 8, 12],
        base_price_wen: 22,
        satiety_bps: 700,
        hydration_bps: 4_400,
        qi_buff_bps: 780,
        qinggong_buff_bps: 880,
        social_charm_bps: 840,
        thermal: DishThermalProfile::Chilled,
        region_affinity: Some(WorldRegionId::QingheTown),
        flavor_note_zh: "冰窖碎冰拌青梅紫苏汁，酸爽透心，三伏夜市人手一盏。",
    },
    // --- 7. Wave-9 (`M117`) 九州风物与时令名品 (36..48) ---
    SongDishSpec {
        id: 36,
        category: CulinaryCategory::SignatureDish,
        name_zh: "西湖醋鱼",
        source_zh: "《武林旧事》",
        method: CulinaryMethod::SlowBraise,
        knife: KnifeTechnique::SashimiSlice,
        ideal_vessel: SongVessel::LongquanCeladon,
        venue_idx: 0,
        ingredients: [
            (Ing::BianCarp, 1),
            (Ing::AgedVinegar, 1),
            (Ing::GingerScallion, 1),
        ],
        five_flavors: [64, 4, 72, 22, 48],
        base_price_wen: 78,
        satiety_bps: 4_100,
        hydration_bps: 1_500,
        qi_buff_bps: 1_220,
        qinggong_buff_bps: 700,
        social_charm_bps: 1_060,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::LinanWestLake),
        flavor_note_zh: "西湖鲜鲤现烹浇陈醋姜末糖芡，色亮味似蟹肉，临安酒楼名馔。",
    },
    SongDishSpec {
        id: 37,
        category: CulinaryCategory::NoodleStaple,
        name_zh: "成都担担面",
        source_zh: "《东京梦华录·川饭》",
        method: CulinaryMethod::HighWokSear,
        knife: KnifeTechnique::FineJulienne,
        ideal_vessel: SongVessel::DingWhitePorcelain,
        venue_idx: 4,
        ingredients: [
            (Ing::GuanzhongFlour, 1),
            (Ing::SilkRoadPepper, 1),
            (Ing::PorkBelly, 1),
        ],
        five_flavors: [24, 6, 48, 86, 72],
        base_price_wen: 26,
        satiety_bps: 4_200,
        hydration_bps: 1_800,
        qi_buff_bps: 980,
        qinggong_buff_bps: 560,
        social_charm_bps: 640,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::ChengduBrocade),
        flavor_note_zh: "锦官竹担挑炉，椒油臊子拌细面，麻辣鲜香驱巴蜀湿寒。",
    },
    SongDishSpec {
        id: 38,
        category: CulinaryCategory::TeaBeverage,
        name_zh: "成都盖碗香茶",
        source_zh: "《益部方物略记》",
        method: CulinaryMethod::SevenPourDiancha,
        knife: KnifeTechnique::StoneMillGrind,
        ideal_vessel: SongVessel::JianHaresFurBowl,
        venue_idx: 1,
        ingredients: [
            (Ing::JianxiTeaCake, 1),
            (Ing::Osmanthus, 1),
            (Ing::SpringBamboo, 1),
        ],
        five_flavors: [10, 42, 74, 8, 6],
        base_price_wen: 34,
        satiety_bps: 500,
        hydration_bps: 4_000,
        qi_buff_bps: 1_160,
        qinggong_buff_bps: 880,
        social_charm_bps: 1_240,
        thermal: DishThermalProfile::Neutral,
        region_affinity: Some(WorldRegionId::ChengduBrocade),
        flavor_note_zh: "望江竹林茶肆三才盖碗，花茶清冽回甘，闲听川戏雅韵。",
    },
    SongDishSpec {
        id: 39,
        category: CulinaryCategory::SignatureDish,
        name_zh: "扬州烫干丝",
        source_zh: "《山家清供》",
        method: CulinaryMethod::SlowBraise,
        knife: KnifeTechnique::FineJulienne,
        ideal_vessel: SongVessel::RuCeladonPlate,
        venue_idx: 0,
        ingredients: [
            (Ing::SpringBamboo, 1),
            (Ing::GingerScallion, 1),
            (Ing::HuainanSalt, 1),
        ],
        five_flavors: [14, 6, 68, 24, 58],
        base_price_wen: 46,
        satiety_bps: 3_400,
        hydration_bps: 2_000,
        qi_buff_bps: 1_040,
        qinggong_buff_bps: 720,
        social_charm_bps: 1_120,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::YangzhouCanal),
        flavor_note_zh: "刀工细切如发丝，沸汤三烫淋熟油嫩姜，二十四桥早茶清雅首品。",
    },
    SongDishSpec {
        id: 40,
        category: CulinaryCategory::SongDessert,
        name_zh: "广州鲜荔冰盏",
        source_zh: "《岭外代答》",
        method: CulinaryMethod::IceCellarChill,
        knife: KnifeTechnique::HollowStuff,
        ideal_vessel: SongVessel::BronzeIceTub,
        venue_idx: 2,
        ingredients: [
            (Ing::WinterCellarIce, 1),
            (Ing::DongtingOrange, 1),
            (Ing::Osmanthus, 1),
        ],
        five_flavors: [26, 4, 94, 4, 6],
        base_price_wen: 34,
        satiety_bps: 1_700,
        hydration_bps: 4_200,
        qi_buff_bps: 920,
        qinggong_buff_bps: 900,
        social_charm_bps: 1_140,
        thermal: DishThermalProfile::Chilled,
        region_affinity: Some(WorldRegionId::GuangzhouFanfang),
        flavor_note_zh: "岭南番坊碎冰浸蜜橘鲜果，沁凉清甜，三伏解暑妙品。",
    },
    SongDishSpec {
        id: 41,
        category: CulinaryCategory::SignatureDish,
        name_zh: "武昌清蒸武昌鱼",
        source_zh: "《荆楚岁时记》",
        method: CulinaryMethod::BambooSteam,
        knife: KnifeTechnique::SashimiSlice,
        ideal_vessel: SongVessel::RuCeladonPlate,
        venue_idx: 0,
        ingredients: [
            (Ing::BianCarp, 1),
            (Ing::SpringBamboo, 1),
            (Ing::GingerScallion, 1),
        ],
        five_flavors: [12, 4, 70, 20, 54],
        base_price_wen: 70,
        satiety_bps: 4_300,
        hydration_bps: 1_400,
        qi_buff_bps: 1_180,
        qinggong_buff_bps: 660,
        social_charm_bps: 980,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::WuchangYellowCrane),
        flavor_note_zh: "江汉鲜鱼佐春笋姜丝隔水竹蒸，肉脂丰腴如雪，登黄鹤楼必尝。",
    },
    SongDishSpec {
        id: 42,
        category: CulinaryCategory::TeaBeverage,
        name_zh: "汴河老姜茶",
        source_zh: "《事林广记》",
        method: CulinaryMethod::SlowBraise,
        knife: KnifeTechnique::FineJulienne,
        ideal_vessel: SongVessel::DingWhitePorcelain,
        venue_idx: 1,
        ingredients: [
            (Ing::GingerScallion, 1),
            (Ing::JianxiTeaCake, 1),
            (Ing::PerillaLeaf, 1),
        ],
        five_flavors: [10, 22, 58, 76, 12],
        base_price_wen: 18,
        satiety_bps: 600,
        hydration_bps: 3_800,
        qi_buff_bps: 1_080,
        qinggong_buff_bps: 640,
        social_charm_bps: 680,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::BianheCanalLock),
        flavor_note_zh: "汴河纤夫舟子冬日必备，老姜配紫苏茶汤慢煎，一碗驱寒暖腑。",
    },
    SongDishSpec {
        id: 43,
        category: CulinaryCategory::SignatureDish,
        name_zh: "洛阳水席牡丹燕菜",
        source_zh: "《洛阳名园记》",
        method: CulinaryMethod::BambooSteam,
        knife: KnifeTechnique::FineJulienne,
        ideal_vessel: SongVessel::RuCeladonPlate,
        venue_idx: 0,
        ingredients: [
            (Ing::LotusRoot, 1),
            (Ing::SpringBamboo, 1),
            (Ing::FatGoose, 1),
        ],
        five_flavors: [34, 4, 76, 26, 58],
        base_price_wen: 90,
        satiety_bps: 4_500,
        hydration_bps: 2_600,
        qi_buff_bps: 1_460,
        qinggong_buff_bps: 740,
        social_charm_bps: 1_360,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::LuoyangLongmen),
        flavor_note_zh: "西京洛阳水席头菜，素丝蒸透如玉燕，高汤酸辣鲜香、形若牡丹。",
    },
    SongDishSpec {
        id: 44,
        category: CulinaryCategory::SignatureDish,
        name_zh: "沧州御河盐焗鸡",
        source_zh: "《吴氏中馈录》",
        method: CulinaryMethod::CharcoalRoast,
        knife: KnifeTechnique::DongpoSquare,
        ideal_vessel: SongVessel::LongquanCeladon,
        venue_idx: 0,
        ingredients: [
            (Ing::FatGoose, 1),
            (Ing::HuainanSalt, 1),
            (Ing::GingerScallion, 1),
        ],
        five_flavors: [8, 4, 62, 28, 84],
        base_price_wen: 64,
        satiety_bps: 4_800,
        hydration_bps: 700,
        qi_buff_bps: 1_320,
        qinggong_buff_bps: 520,
        social_charm_bps: 840,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::CangzhouSaltGranary),
        flavor_note_zh: "御河官盐炒热厚裹慢焗，皮脆骨香、咸鲜回甘，燕赵商旅至爱。",
    },
    SongDishSpec {
        id: 45,
        category: CulinaryCategory::StreetSnack,
        name_zh: "敦煌胡饼烤羊",
        source_zh: "《东京梦华录·胡饼》",
        method: CulinaryMethod::CharcoalRoast,
        knife: KnifeTechnique::PastryLaminate,
        ideal_vessel: SongVessel::RedLacquerBox,
        venue_idx: 4,
        ingredients: [
            (Ing::FrontierMutton, 1),
            (Ing::GuanzhongFlour, 1),
            (Ing::BlackSesame, 1),
        ],
        five_flavors: [6, 8, 54, 74, 72],
        base_price_wen: 36,
        satiety_bps: 4_900,
        hydration_bps: 300,
        qi_buff_bps: 1_240,
        qinggong_buff_bps: 540,
        social_charm_bps: 720,
        thermal: DishThermalProfile::Hot,
        region_affinity: Some(WorldRegionId::DunhuangMogao),
        flavor_note_zh: "丝路驼驿馕坑炭烤胡饼卷炙羊肉，芝麻焦香耐饥，行漠奇味。",
    },
    SongDishSpec {
        id: 46,
        category: CulinaryCategory::TeaBeverage,
        name_zh: "青梅冰饮",
        source_zh: "《梦粱录·凉水》",
        method: CulinaryMethod::IceCellarChill,
        knife: KnifeTechnique::StoneMillGrind,
        ideal_vessel: SongVessel::BronzeIceTub,
        venue_idx: 4,
        ingredients: [
            (Ing::GreenPlum, 1),
            (Ing::WinterCellarIce, 1),
            (Ing::Osmanthus, 1),
        ],
        five_flavors: [74, 8, 82, 4, 8],
        base_price_wen: 20,
        satiety_bps: 600,
        hydration_bps: 4_600,
        qi_buff_bps: 820,
        qinggong_buff_bps: 920,
        social_charm_bps: 900,
        thermal: DishThermalProfile::Chilled,
        region_affinity: Some(WorldRegionId::SuzhouPeachTerrace),
        flavor_note_zh: "姑苏青梅捣汁拌桂花冰屑，酸甜沁骨，夏市凉水摊招牌。",
    },
    SongDishSpec {
        id: 47,
        category: CulinaryCategory::SongDessert,
        name_zh: "清明艾草青团",
        source_zh: "《岁时广记·寒食》",
        method: CulinaryMethod::BambooSteam,
        knife: KnifeTechnique::PastryLaminate,
        ideal_vessel: SongVessel::LongquanCeladon,
        venue_idx: 2,
        ingredients: [
            (Ing::TaihuRice, 1),
            (Ing::PerillaLeaf, 1),
            (Ing::Osmanthus, 1),
        ],
        five_flavors: [6, 16, 84, 6, 12],
        base_price_wen: 22,
        satiety_bps: 2_700,
        hydration_bps: 700,
        qi_buff_bps: 780,
        qinggong_buff_bps: 680,
        social_charm_bps: 860,
        thermal: DishThermalProfile::Neutral,
        region_affinity: Some(WorldRegionId::LinanWestLake),
        flavor_note_zh: "西湖清明踏青时令细点，嫩艾汁揉糯团包金桂蜜馅，清香软糯。",
    },
];

/// Wave-9 (`M117`, `SKU-3`): Deterministic region-, weather-, and shichen-aware Northern Song dish
/// selector spanning all `48` `SONG_MENU` creations (`0` floats, `0` `HashMap`).
/// - `weather_temp_c >= 27`: strictly selects `DishThermalProfile::Chilled` summer refreshments.
/// - `weather_temp_c <= 8`: strictly selects `DishThermalProfile::Hot` warming broths/teas/roasts.
/// - Mild temperatures (`9..=26`): spans all `48` dishes with 75% local `region_affinity` preference
///   and authentic shichen meal rhythm.
pub fn pick_contextual_dish_id(
    region: WorldRegionId,
    weather_temp_c: i16,
    shichen: u8,
    seed: u64,
) -> u8 {
    let required_thermal = if weather_temp_c >= 27 {
        Some(DishThermalProfile::Chilled)
    } else if weather_temp_c <= 8 {
        Some(DishThermalProfile::Hot)
    } else {
        None
    };

    let sh = shichen % 12;
    let matches_shichen = |cat: CulinaryCategory| -> bool {
        match sh {
            0..=1 => matches!(
                cat,
                CulinaryCategory::NoodleStaple
                    | CulinaryCategory::StreetSnack
                    | CulinaryCategory::TeaBeverage
            ),
            2..=3 => matches!(
                cat,
                CulinaryCategory::TeaBeverage
                    | CulinaryCategory::SongDessert
                    | CulinaryCategory::SignatureDish
            ),
            4..=5 => matches!(
                cat,
                CulinaryCategory::SignatureDish | CulinaryCategory::NoodleStaple
            ),
            6..=7 => matches!(
                cat,
                CulinaryCategory::SongDessert
                    | CulinaryCategory::TeaBeverage
                    | CulinaryCategory::StreetSnack
            ),
            _ => matches!(
                cat,
                CulinaryCategory::FineLiquor
                    | CulinaryCategory::StreetSnack
                    | CulinaryCategory::SignatureDish
                    | CulinaryCategory::TeaBeverage
            ),
        }
    };

    let mut regional_pool = [0u8; SONG_DISH_COUNT];
    let mut regional_len = 0usize;
    let mut shichen_pool = [0u8; SONG_DISH_COUNT];
    let mut shichen_len = 0usize;
    let mut thermal_pool = [0u8; SONG_DISH_COUNT];
    let mut thermal_len = 0usize;

    for spec in &SONG_MENU {
        if let Some(req) = required_thermal
            && spec.thermal != req
        {
            continue;
        }
        thermal_pool[thermal_len] = spec.id;
        thermal_len += 1;
        if spec.region_affinity == Some(region) {
            regional_pool[regional_len] = spec.id;
            regional_len += 1;
        }
        if matches_shichen(spec.category) {
            shichen_pool[shichen_len] = spec.id;
            shichen_len += 1;
        }
    }

    let mix = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(u64::from(region as u8).wrapping_mul(0xBF58_476D_1CE4_E5B9))
        ^ (u64::from(shichen) << 11)
        ^ (u64::from(weather_temp_c as u16) << 3);

    if regional_len > 0 && (mix & 0b11) != 3 {
        regional_pool[((mix >> 2) as usize) % regional_len]
    } else if shichen_len > 0 && ((mix >> 2) & 0b11) != 3 {
        shichen_pool[((mix >> 4) as usize) % shichen_len]
    } else if thermal_len > 0 {
        thermal_pool[((mix >> 6) as usize) % thermal_len]
    } else {
        (mix as usize % SONG_DISH_COUNT) as u8
    }
}

/// Concrete graded result produced by running the 5-stage Northern Song culinary pipeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CookedCreation {
    pub dish_id: u8,
    pub vessel: SongVessel,
    pub cook_name_zh: &'static str,
    pub grade: CulinaryGrade,
    /// Five Sensory Axes (`[色, 香, 味, 形, 器]`, `0..=100` each).
    pub sensory_scores: [u8; 5],
    pub composite_score: u8,
    /// Thermal chemistry metrics (`0..=10_000` bps).
    pub maillard_bps: u16,
    pub emulsion_bps: u16,
    pub aroma_bps: u16,
    pub freshness_bps: u16,
    pub day_cooked: u16,
}

impl CookedCreation {
    pub fn spec(&self) -> &'static SongDishSpec {
        &SONG_MENU[(self.dish_id as usize).min(SONG_DISH_COUNT - 1)]
    }
}

/// Active shichen-synchronized societal culinary activity across Qinghe Town.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CulinarySocialEvent {
    DawnBreakfastMarket = 0, // 卯辰时 · 晓市炊饼早膳
    DianchaTeaContest = 1,   // 巳时 · 建盏斗茶雅会
    MiddayBanquetFeast = 2,  // 午时 · 樊楼正店午宴
    LacquerTakeoutRush = 3,  // 午未时 · 朱漆食盒外卖
    BreweryCaskOpening = 4,  // 申时 · 北山酒坊开坛
    ZhouqiaoNightMarket = 5, // 酉戌时 · 州桥夜市烟火
}

impl CulinarySocialEvent {
    pub const fn from_shichen(shichen_idx: u8) -> Self {
        match shichen_idx {
            0..=1 => Self::DawnBreakfastMarket,
            2 => Self::DianchaTeaContest,
            3 => Self::MiddayBanquetFeast,
            4 => Self::LacquerTakeoutRush,
            5 => Self::BreweryCaskOpening,
            _ => Self::ZhouqiaoNightMarket,
        }
    }

    pub const fn title_zh(self) -> &'static str {
        match self {
            Self::DawnBreakfastMarket => "晓市炊饼早膳",
            Self::DianchaTeaContest => "建盏斗茶雅会",
            Self::MiddayBanquetFeast => "酒楼正店午宴",
            Self::LacquerTakeoutRush => "朱漆食盒外卖",
            Self::BreweryCaskOpening => "北山酒坊开坛",
            Self::ZhouqiaoNightMarket => "州桥夜市烟火",
        }
    }

    pub const fn featured_dish_id(self) -> u8 {
        match self {
            Self::DawnBreakfastMarket => 10, // 武大炊饼
            Self::DianchaTeaContest => 31,   // 建盏七汤点茶
            Self::MiddayBanquetFeast => 0,   // 蟹酿橙
            Self::LacquerTakeoutRush => 1,   // 东坡焖肉
            Self::BreweryCaskOpening => 30,  // 樊楼流霞琼浆
            Self::ZhouqiaoNightMarket => 33, // 冰雪冷元子
        }
    }
}

pub const CULINARY_VENUE_NAMES: [&str; CULINARY_VENUE_COUNT] = [
    "清河酒楼·正店灶房",
    "建盏茶坊·点茶亭",
    "糖酪茶果细点铺",
    "北山酒坊·陈酿窖",
    "州桥夜市·百味食摊",
];

/// Complete closed-loop Northern Song culinary supply chain, player kitchen & dining telemetry.
#[derive(Clone, Debug)]
pub struct GastronomyState {
    /// Wholesale & kitchen raw ingredient stock (all 24 Song ingredients, zero ex-nihilo).
    pub raw_stock: [u16; SONG_INGREDIENT_COUNT],
    /// Average freshness (`0..=10_000` bps) per ingredient; winter ice cellar slows decay 5x!
    pub freshness_bps: [u16; SONG_INGREDIENT_COUNT],
    /// Ready-to-serve cooked/whisked/brewed dish inventory across Qinghe venues (`36` creations).
    pub dish_stock: [u16; SONG_DISH_COUNT],
    /// Player's personal gourmet tasting satchel (recent cooked creations with full 5-axis scores).
    pub crafted_creations: Vec<CookedCreation>,
    /// Last active player culinary buff.
    pub active_buff_dish_id: Option<u8>,
    pub active_buff_grade: CulinaryGrade,
    pub active_buff_ticks: u16,
    pub active_qi_bonus_bps: u16,
    pub active_qinggong_bonus_bps: u16,
    pub active_social_bonus_bps: u16,
    /// Culinary guild economy & supply-chain telemetry (copper-conserving).
    pub guild_kitchen_copper: u32,
    pub wholesale_deliveries: u64,
    pub dishes_cooked_total: u64,
    pub dishes_served_total: u64,
    pub takeout_boxes_delivered: u64,
    pub tea_contests_held: u32,
    pub ice_cellar_blocks: u16,
    pub active_event: CulinarySocialEvent,
    pub selected_dish_id: u8,
    pub selected_vessel: SongVessel,
    pub player_culinary_rank: u8, // 1..=9 庖厨造诣
    pub last_cook_log_zh: String,
    /// Wave-7 (`M115`): When `true`, `step_shichen_supply_chain` skips legacy ex-nihilo top-ups
    /// and cooks exclusively from physical raw ingredients delivered via `deliver_raw_stock`.
    pub supply_chain_coupled: bool,
}

impl Default for GastronomyState {
    fn default() -> Self {
        Self::new()
    }
}

impl GastronomyState {
    pub fn new() -> Self {
        // Seed authentic opening-day Qinghe dawn wholesale stocks across all 24 Song ingredients.
        let mut raw_stock = [24u16; SONG_INGREDIENT_COUNT];
        raw_stock[Ing::TaihuRice as usize] = 48;
        raw_stock[Ing::GuanzhongFlour as usize] = 56;
        raw_stock[Ing::HuainanSalt as usize] = 44;
        raw_stock[Ing::GingerScallion as usize] = 52;
        raw_stock[Ing::WinterCellarIce as usize] = 36;
        raw_stock[Ing::BeishanQuMalt as usize] = 32;

        // Pre-bake modest opening-morning display stock across all 48 creations so dawn/noon/night
        // venues always open with real physical trays ready for townsfolk & hero tasting!
        let mut dish_stock = [4u16; SONG_DISH_COUNT];
        dish_stock[10] = 18; // 武大炊饼
        dish_stock[8] = 12; // 羊肉汤饼
        dish_stock[14] = 14; // 灌浆馒头
        dish_stock[31] = 10; // 建盏七汤点茶
        dish_stock[33] = 12; // 冰雪冷元子
        dish_stock[0] = 6; // 蟹酿橙
        dish_stock[1] = 8; // 东坡焖肉
        dish_stock[20] = 10; // 荷花酥
        dish_stock[26] = 10; // 眉寿黄酒
        dish_stock[42] = 10; // 汴河老姜茶
        dish_stock[46] = 10; // 青梅冰饮

        let mut g = Self {
            raw_stock,
            freshness_bps: [9_400u16; SONG_INGREDIENT_COUNT],
            dish_stock,
            crafted_creations: Vec::with_capacity(24),
            active_buff_dish_id: Some(0),
            active_buff_grade: CulinaryGrade::Exquisite,
            active_buff_ticks: 1_800,
            active_qi_bonus_bps: 1_450,
            active_qinggong_bonus_bps: 680,
            active_social_bonus_bps: 1_200,
            guild_kitchen_copper: 8_400,
            wholesale_deliveries: 24,
            dishes_cooked_total: 42,
            dishes_served_total: 18,
            takeout_boxes_delivered: 6,
            tea_contests_held: 1,
            ice_cellar_blocks: 36,
            active_event: CulinarySocialEvent::DawnBreakfastMarket,
            selected_dish_id: 0,
            selected_vessel: SongVessel::RuCeladonPlate,
            player_culinary_rank: 5,
            last_cook_log_zh: "清河酒楼开炉：汝窑天青盘盛【蟹酿橙·绝味】92分".to_owned(),
            supply_chain_coupled: false,
        };
        // Seed 3 flagship creations in the player's tasting ledger so menus open rich immediately!
        g.crafted_creations.push(CookedCreation {
            dish_id: 0,
            vessel: SongVessel::RuCeladonPlate,
            cook_name_zh: "郑大勺",
            grade: CulinaryGrade::Exquisite,
            sensory_scores: [93, 94, 92, 91, 96],
            composite_score: 93,
            maillard_bps: 7_200,
            emulsion_bps: 8_800,
            aroma_bps: 9_400,
            freshness_bps: 9_500,
            day_cooked: 1,
        });
        g.crafted_creations.push(CookedCreation {
            dish_id: 31,
            vessel: SongVessel::JianHaresFurBowl,
            cook_name_zh: "陆清泉",
            grade: CulinaryGrade::Divine,
            sensory_scores: [95, 96, 94, 96, 98],
            composite_score: 96,
            maillard_bps: 6_400,
            emulsion_bps: 9_650,
            aroma_bps: 9_700,
            freshness_bps: 9_600,
            day_cooked: 1,
        });
        g.crafted_creations.push(CookedCreation {
            dish_id: 20,
            vessel: SongVessel::RuCeladonPlate,
            cook_name_zh: "苏玉娘",
            grade: CulinaryGrade::Exquisite,
            sensory_scores: [94, 89, 91, 95, 93],
            composite_score: 92,
            maillard_bps: 8_600,
            emulsion_bps: 7_900,
            aroma_bps: 9_100,
            freshness_bps: 9_300,
            day_cooked: 1,
        });
        g
    }

    /// Runs the deterministic 5-stage Song culinary physics & chemistry pipeline (`选材→刀工→腌酿→火候→盛器`).
    pub fn cook_dish_pipeline(
        &mut self,
        dish_id: u8,
        vessel: SongVessel,
        cook_name_zh: &'static str,
        cook_skill_rank: u8,
        day: u16,
        rng: &mut RngService,
    ) -> Option<CookedCreation> {
        let idx = (dish_id as usize).min(SONG_DISH_COUNT - 1);
        let spec = &SONG_MENU[idx];
        // Strict closed-loop check: every required ingredient must exist in real stock!
        for &(ing, qty) in &spec.ingredients {
            if self.raw_stock[ing as usize] < u16::from(qty) {
                return None;
            }
        }
        let mut avg_fresh = 0u32;
        for &(ing, qty) in &spec.ingredients {
            self.raw_stock[ing as usize] -= u16::from(qty);
            avg_fresh += u32::from(self.freshness_bps[ing as usize]);
        }
        avg_fresh /= 3;

        let s = rng.stream(RngStreamId::World);
        let jitter = s.range_i32(-3, 4);
        let rank_bonus = i32::from(cook_skill_rank.clamp(1, 9)) * 3;
        let fresh_score = ((avg_fresh * 100) / 10_000) as i32;
        let vessel_match = if vessel == spec.ideal_vessel { 14 } else { 4 };

        // Thermal chemistry synthesis tuned to the real cooking method
        let (maillard_bps, emulsion_bps, aroma_bps) = match spec.method {
            CulinaryMethod::CharcoalRoast | CulinaryMethod::HighWokSear => (
                (7_800 + rank_bonus * 160 + jitter * 120).clamp(5_000, 9_900) as u16,
                (6_200 + rank_bonus * 110).clamp(4_500, 9_400) as u16,
                (7_600 + fresh_score * 18).clamp(5_500, 9_900) as u16,
            ),
            CulinaryMethod::SlowBraise | CulinaryMethod::BambooSteam => (
                (6_800 + rank_bonus * 120).clamp(4_800, 9_500) as u16,
                (8_100 + rank_bonus * 150 + jitter * 100).clamp(5_800, 9_900) as u16,
                (8_000 + fresh_score * 16).clamp(6_000, 9_900) as u16,
            ),
            CulinaryMethod::SevenPourDiancha => (
                (5_800 + rank_bonus * 90).clamp(4_500, 9_000) as u16,
                (8_400 + rank_bonus * 160 + jitter * 90).clamp(6_000, 9_950) as u16,
                (8_500 + fresh_score * 14).clamp(6_500, 9_950) as u16,
            ),
            CulinaryMethod::IceCellarChill => (
                (5_200 + rank_bonus * 80).clamp(4_200, 8_800) as u16,
                (7_400 + rank_bonus * 120).clamp(5_500, 9_500) as u16,
                (8_300 + fresh_score * 15).clamp(6_200, 9_900) as u16,
            ),
            CulinaryMethod::QuJarFerment => (
                (6_400 + rank_bonus * 100).clamp(5_000, 9_400) as u16,
                (7_900 + rank_bonus * 140).clamp(5_800, 9_800) as u16,
                (8_600 + rank_bonus * 130 + jitter * 80).clamp(6_500, 9_950) as u16,
            ),
        };

        // 5-Axis Sensory Scoring: 色 (Color), 香 (Aroma), 味 (Taste), 形 (Knife/Form), 器 (Vessel)
        let color_s = (56 + rank_bonus + (maillard_bps as i32 / 550) + jitter).clamp(45, 99) as u8;
        let aroma_s = (54 + rank_bonus + (aroma_bps as i32 / 480) + jitter).clamp(45, 99) as u8;
        let taste_s = (52 + rank_bonus + (fresh_score / 5) + (emulsion_bps as i32 / 650) + jitter)
            .clamp(45, 99) as u8;
        let form_s = (58 + rank_bonus + (fresh_score / 7) - jitter / 2).clamp(45, 99) as u8;
        let vessel_s =
            (64 + rank_bonus / 2 + vessel_match + (fresh_score / 10)).clamp(50, 99) as u8;
        let composite = ((u16::from(color_s)
            + u16::from(aroma_s)
            + u16::from(taste_s)
            + u16::from(form_s)
            + u16::from(vessel_s))
            / 5) as u8;
        let grade = CulinaryGrade::from_score(composite);

        let creation = CookedCreation {
            dish_id: idx as u8,
            vessel,
            cook_name_zh,
            grade,
            sensory_scores: [color_s, aroma_s, taste_s, form_s, vessel_s],
            composite_score: composite,
            maillard_bps,
            emulsion_bps,
            aroma_bps,
            freshness_bps: avg_fresh as u16,
            day_cooked: day,
        };

        self.dish_stock[idx] = self.dish_stock[idx].saturating_add(2);
        self.dishes_cooked_total += 1;
        if cook_name_zh == "行者亲烹" {
            self.crafted_creations.insert(0, creation.clone());
            self.crafted_creations.truncate(18);
            self.apply_gastronomy_buff(&creation);
            if self.player_culinary_rank < 9 && self.dishes_cooked_total.is_multiple_of(4) {
                self.player_culinary_rank += 1;
            }
        }
        self.last_cook_log_zh = format!(
            "{}以{}制【{}·{}】{}分（色{} 香{} 味{} 形{} 器{}）",
            cook_name_zh,
            vessel.label_zh(),
            spec.name_zh,
            grade.label_zh(),
            composite,
            color_s,
            aroma_s,
            taste_s,
            form_s,
            vessel_s
        );
        Some(creation)
    }

    pub fn apply_gastronomy_buff(&mut self, c: &CookedCreation) {
        let spec = c.spec();
        let mult_pct: u32 = match c.grade {
            CulinaryGrade::Common => 85,
            CulinaryGrade::Fine => 100,
            CulinaryGrade::Delicacy => 115,
            CulinaryGrade::Exquisite => 130,
            CulinaryGrade::Divine => 150,
        };
        self.active_buff_dish_id = Some(c.dish_id);
        self.active_buff_grade = c.grade;
        self.active_buff_ticks = 3_600; // 60 real seconds of gourmet synergy
        self.active_qi_bonus_bps = ((u32::from(spec.qi_buff_bps) * mult_pct) / 100) as u16;
        self.active_qinggong_bonus_bps =
            ((u32::from(spec.qinggong_buff_bps) * mult_pct) / 100) as u16;
        self.active_social_bonus_bps = ((u32::from(spec.social_charm_bps) * mult_pct) / 100) as u16;
    }

    /// Picks a stocked contextual dish matching `(region, weather_temp_c, shichen, seed)` across
    /// all 48 dishes, falling back to any stocked dish matching the thermal profile before any stock.
    pub fn pick_available_contextual_dish_id(
        &self,
        region: WorldRegionId,
        weather_temp_c: i16,
        shichen: u8,
        seed: u64,
    ) -> u8 {
        let preferred = pick_contextual_dish_id(region, weather_temp_c, shichen, seed);
        if self.dish_stock[usize::from(preferred)] > 0 {
            return preferred;
        }
        let required_thermal = if weather_temp_c >= 27 {
            Some(DishThermalProfile::Chilled)
        } else if weather_temp_c <= 8 {
            Some(DishThermalProfile::Hot)
        } else {
            None
        };
        if let Some(req) = required_thermal {
            for offset in 1..SONG_DISH_COUNT {
                let idx = (usize::from(preferred) + offset) % SONG_DISH_COUNT;
                if self.dish_stock[idx] > 0 && SONG_MENU[idx].thermal == req {
                    return idx as u8;
                }
            }
        }
        for offset in 1..SONG_DISH_COUNT {
            let idx = (usize::from(preferred) + offset) % SONG_DISH_COUNT;
            if self.dish_stock[idx] > 0 {
                return idx as u8;
            }
        }
        preferred
    }

    /// Serves one real physical portion from a venue's cooked stock to a live patron (zero ex-nihilo!).
    /// Returns `(price_paid, dish_spec)` if the venue had stock and the patron could afford it.
    pub fn serve_patron_dish(
        &mut self,
        dish_id: u8,
        patron_copper: &mut u32,
    ) -> Option<(u32, &'static SongDishSpec)> {
        let idx = (dish_id as usize).min(SONG_DISH_COUNT - 1);
        if self.dish_stock[idx] == 0 {
            return None;
        }
        let spec = &SONG_MENU[idx];
        let price = u32::from(spec.base_price_wen);
        if *patron_copper < price {
            return None;
        }
        *patron_copper -= price;
        self.guild_kitchen_copper = self.guild_kitchen_copper.saturating_add(price);
        self.dish_stock[idx] -= 1;
        self.dishes_served_total += 1;
        Some((price, spec))
    }

    /// Wave-7 (`M115`): Receives real physical raw ingredients from farm/fishery/porter/coach/barge
    /// deliveries into `raw_stock`, blending lot freshness and syncing winter ice-cellar blocks.
    pub fn deliver_raw_stock(
        &mut self,
        ing: SongIngredientId,
        qty: u16,
        lot_freshness_bps: u16,
    ) -> u16 {
        if qty == 0 {
            return 0;
        }
        let idx = ing as usize;
        let prev = u32::from(self.raw_stock[idx]);
        let add = u32::from(qty);
        let new_qty = (prev + add).min(u32::from(u16::MAX)) as u16;
        let fresh = lot_freshness_bps.clamp(6_200, 10_000);
        self.freshness_bps[idx] = if prev == 0 {
            fresh
        } else {
            ((prev * u32::from(self.freshness_bps[idx]) + add * u32::from(fresh))
                / (prev + add).max(1)) as u16
        };
        self.raw_stock[idx] = new_qty;
        if ing == SongIngredientId::WinterCellarIce {
            self.ice_cellar_blocks = self.ice_cellar_blocks.saturating_add(qty).min(48);
        }
        self.wholesale_deliveries = self.wholesale_deliveries.saturating_add(1);
        qty
    }

    /// Advances wholesale supply-chain deliveries, ice-cellar preservation, kitchen restocking,
    /// and shichen societal culinary events (called deterministically at shichen transitions).
    pub fn step_shichen_supply_chain(&mut self, shichen_idx: u8, day: u16, rng: &mut RngService) {
        self.active_event = CulinarySocialEvent::from_shichen(shichen_idx);
        if self.active_event == CulinarySocialEvent::DianchaTeaContest {
            self.tea_contests_held = self.tea_contests_held.saturating_add(1);
        }

        // 1. Freshness decay slowed 5x when `冰窖冬冰` reserves are active!
        let ice_active = self.ice_cellar_blocks > 0;
        if ice_active && matches!(shichen_idx, 2..=6) {
            self.ice_cellar_blocks = self.ice_cellar_blocks.saturating_sub(1);
        }
        for (i, spec) in INGREDIENT_SPECS.iter().enumerate() {
            let decay = match spec.default_preservation {
                PreservationKind::Fresh => {
                    if ice_active {
                        120
                    } else {
                        520
                    }
                }
                PreservationKind::IceCellar => {
                    if ice_active {
                        80
                    } else {
                        640
                    }
                }
                PreservationKind::AirCured
                | PreservationKind::SaltBrine
                | PreservationKind::WineLees
                | PreservationKind::QuFermented => 45,
            };
            self.freshness_bps[i] = self.freshness_bps[i].saturating_sub(decay).max(6_200);
        }

        // 2. Legacy standalone dawn `晓市` replenishment (disabled when `supply_chain_coupled == true`
        //    so kitchens cook strictly from real physical farm/porter/coach/convoy deliveries!).
        if !self.supply_chain_coupled && matches!(shichen_idx, 0 | 1 | 4) {
            for i in 0..SONG_INGREDIENT_COUNT {
                let target = match i {
                    5 | 6 | 12 | 23 => 44u16,
                    _ => 22u16,
                };
                if self.raw_stock[i] < target {
                    let haul = (target - self.raw_stock[i]).min(8);
                    self.raw_stock[i] += haul;
                    // Fresh wholesale arrival raises average lot freshness!
                    self.freshness_bps[i] =
                        ((u32::from(self.freshness_bps[i]) * 2 + 9_750) / 3) as u16;
                    self.wholesale_deliveries += 1;
                }
            }
            if shichen_idx == 0 && self.ice_cellar_blocks < 32 {
                self.ice_cellar_blocks = (self.ice_cellar_blocks + 6).min(48);
                self.raw_stock[Ing::WinterCellarIce as usize] =
                    self.raw_stock[Ing::WinterCellarIce as usize].max(self.ice_cellar_blocks);
            }
        }

        // 3. Kitchens restock low-inventory shichen signature dishes from real raw ingredients!
        let priority_dishes: &[u8] = match self.active_event {
            CulinarySocialEvent::DawnBreakfastMarket => &[10, 8, 11, 14, 34, 32, 42, 39],
            CulinarySocialEvent::DianchaTeaContest => &[31, 20, 21, 24, 32, 23, 38, 47],
            CulinarySocialEvent::MiddayBanquetFeast => &[0, 1, 2, 3, 4, 5, 9, 13, 36, 41, 43, 44],
            CulinarySocialEvent::LacquerTakeoutRush => &[1, 0, 9, 12, 18, 20, 37, 39],
            CulinarySocialEvent::BreweryCaskOpening => &[26, 27, 28, 29, 30, 18, 44, 45],
            CulinarySocialEvent::ZhouqiaoNightMarket => &[14, 15, 16, 17, 33, 35, 19, 40, 45, 46],
        };
        for &did in priority_dishes {
            if self.dish_stock[did as usize] < 6 {
                let spec = &SONG_MENU[did as usize];
                let chef = match spec.venue_idx {
                    0 => "郑大勺",
                    1 => "陆清泉",
                    2 => "苏玉娘",
                    3 => "杜康传",
                    _ => "武阿大",
                };
                let _ = self.cook_dish_pipeline(did, spec.ideal_vessel, chef, 7, day, rng);
            }
        }
    }

    pub fn tick_buffs(&mut self) {
        if self.active_buff_ticks > 0 {
            self.active_buff_ticks -= 1;
            if self.active_buff_ticks == 0 {
                self.active_buff_dish_id = None;
                self.active_qi_bonus_bps = 0;
                self.active_qinggong_bonus_bps = 0;
                self.active_social_bonus_bps = 0;
            }
        }
    }

    pub fn total_dish_portions(&self) -> u32 {
        self.dish_stock.iter().map(|&n| u32::from(n)).sum()
    }

    pub fn total_raw_units(&self) -> u32 {
        self.raw_stock.iter().map(|&n| u32::from(n)).sum()
    }

    /// Wave-20 (`W20-4`): Releases guild kitchen profit above working-capital `floor_wen` so
    /// wholesale payments recycle back into `SectorTreasuries` with bit-exact `Δcopper == 0`.
    pub fn drain_surplus_copper(&mut self, floor_wen: u32) -> u32 {
        let surplus = self.guild_kitchen_copper.saturating_sub(floor_wen);
        self.guild_kitchen_copper -= surplus;
        surplus
    }

    pub fn write_hash(&self, h: &mut StateHasher) {
        h.u32(self.guild_kitchen_copper);
        h.u64(self.dishes_cooked_total);
        h.u64(self.dishes_served_total);
        h.u64(self.takeout_boxes_delivered);
        h.u64(self.wholesale_deliveries);
        h.u32(u32::from(self.ice_cellar_blocks));
        for &q in &self.dish_stock {
            h.u32(u32::from(q));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn song_gastronomy_catalog_covers_all_6_categories_and_48_authentic_creations() {
        let mut counts = [0usize; 6];
        for (i, d) in SONG_MENU.iter().enumerate() {
            assert_eq!(d.id as usize, i);
            counts[d.category as usize] += 1;
            assert!(d.base_price_wen > 0);
            assert!(!d.source_zh.is_empty());
            assert!(!d.thermal.label_zh().is_empty());
        }
        assert_eq!(counts, [13, 7, 7, 8, 5, 8]);
        assert_eq!(counts.iter().sum::<usize>(), 48);
    }

    #[test]
    fn gastronomy_5stage_pipeline_and_supply_chain_conserve_stock_and_copper() {
        let mut g = GastronomyState::new();
        let mut rng = RngService::new(0xC00B_3939);
        let before_crab = g.raw_stock[Ing::RiverCrab as usize];
        let before_orange = g.raw_stock[Ing::DongtingOrange as usize];
        let created = g
            .cook_dish_pipeline(0, SongVessel::RuCeladonPlate, "行者亲烹", 8, 1, &mut rng)
            .expect("must cook Crab-Stuffed Orange from real stock");
        assert_eq!(g.raw_stock[Ing::RiverCrab as usize], before_crab - 1);
        assert_eq!(g.raw_stock[Ing::DongtingOrange as usize], before_orange - 1);
        assert!(
            created.composite_score >= 76,
            "ideal Ru-ware Crab-Stuffed Orange should score >= Delicacy"
        );
        assert_eq!(g.active_buff_dish_id, Some(0));

        // Patron purchase conserves copper bit-for-bit!
        let mut patron_wen = 500u32;
        let sum_before = patron_wen + g.guild_kitchen_copper;
        let (paid, spec) = g.serve_patron_dish(0, &mut patron_wen).expect("serve dish");
        assert_eq!(paid, u32::from(spec.base_price_wen));
        assert_eq!(patron_wen + g.guild_kitchen_copper, sum_before);

        // Stepping across all 12 shichen exercises all 6 societal culinary activities cleanly
        for sh in 0..12u8 {
            g.step_shichen_supply_chain(sh, 1, &mut rng);
        }
        assert!(g.dishes_cooked_total > 42);
        assert!(g.wholesale_deliveries > 24);
        assert!(g.tea_contests_held >= 2);
    }

    #[test]
    fn w9_48_dishes_thermal_regional_selection_spans_all_48_and_gates_extremes() {
        // 1. All 48 dish names are strictly unique and cover all 12 new Wave-9 additions.
        for (i, a) in SONG_MENU.iter().enumerate() {
            for (j, b) in SONG_MENU.iter().enumerate().skip(i + 1) {
                assert_ne!(a.name_zh, b.name_zh, "duplicate dish name at {i} and {j}");
            }
        }
        for spec in SONG_MENU.iter().skip(36) {
            assert!(
                spec.region_affinity.is_some(),
                "Wave-9 dish {} must declare a regional affinity",
                spec.name_zh
            );
        }

        // 2. Extreme summer heat (>= 27°C) strictly selects Chilled dishes; winter cold (<= 8°C) strictly Hot.
        let sample_regions = [
            WorldRegionId::QingheTown,
            WorldRegionId::LinanWestLake,
            WorldRegionId::ChengduBrocade,
            WorldRegionId::GuangzhouFanfang,
            WorldRegionId::DunhuangMogao,
            WorldRegionId::SuzhouPeachTerrace,
            WorldRegionId::BianheCanalLock,
            WorldRegionId::LuoyangLongmen,
            WorldRegionId::CangzhouSaltGranary,
            WorldRegionId::WuchangYellowCrane,
            WorldRegionId::YangzhouCanal,
        ];
        for &reg in &sample_regions {
            for sh in 0..12u8 {
                for seed in 0..8u64 {
                    let hot_pick = pick_contextual_dish_id(reg, 2, sh, seed);
                    assert_eq!(
                        SONG_MENU[usize::from(hot_pick)].thermal,
                        DishThermalProfile::Hot,
                        "winter pick at {reg:?} shichen {sh} must be Hot"
                    );
                    let chill_pick = pick_contextual_dish_id(reg, 34, sh, seed);
                    assert_eq!(
                        SONG_MENU[usize::from(chill_pick)].thermal,
                        DishThermalProfile::Chilled,
                        "summer pick at {reg:?} shichen {sh} must be Chilled"
                    );
                }
            }
        }

        // 3. Sweeping regions × temperatures × shichen × seeds covers ALL 48 dishes deterministically!
        let mut seen = [false; SONG_DISH_COUNT];
        for &reg in &WorldRegionId::ALL {
            for &temp in &[2i16, 18, 34] {
                for sh in 0..12u8 {
                    for seed in 0..24u64 {
                        let d1 = pick_contextual_dish_id(reg, temp, sh, seed);
                        let d2 = pick_contextual_dish_id(reg, temp, sh, seed);
                        assert_eq!(d1, d2, "pick_contextual_dish_id must be deterministic");
                        seen[usize::from(d1)] = true;
                    }
                }
            }
        }
        let covered = seen.iter().filter(|&&b| b).count();
        assert_eq!(
            covered, SONG_DISH_COUNT,
            "contextual dish selection must span all 48 dishes (got {covered}/48)"
        );

        // 4. Stock-aware helper respects empty stock and falls back to matching thermal dish.
        let mut g = GastronomyState::new();
        g.dish_stock.fill(0);
        g.dish_stock[46] = 3; // 青梅冰饮 (Chilled)
        g.dish_stock[42] = 3; // 汴河老姜茶 (Hot)
        assert_eq!(
            g.pick_available_contextual_dish_id(WorldRegionId::QingheTown, 33, 4, 7),
            46
        );
        assert_eq!(
            g.pick_available_contextual_dish_id(WorldRegionId::QingheTown, 1, 4, 7),
            42
        );
    }
}
