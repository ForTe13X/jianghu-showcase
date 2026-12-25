//! M48 Formal Northern Song Material & Item Ontology DAG (`jianghu_core::ontology`).
//!
//! Ensures every item supply in Xingzhe Jianghu is logically grounded, mass-conserving,
//! provenance-closed, and mapped cleanly to functional gameplay roles:
//! - Layer 0: `12` Origin Biomes & Song Trade Corridors (with realistic transport lead days)
//! - Layer 1: `30` Raw Materials (grams + Yuanfeng copper price)
//! - Layer 2: `10` Artisan Craft Stations
//! - Layer 3: `30` Intermediate Substrates (strict 1..=2 raw-material BoM, mass-conserving)
//! - Layer 4: `66` Finished Northern Song Supplies across `7` Domains
//! - Layer 5: `8` Functional Gameplay Roles
//!
//! Includes checked non-aliasing `OntologySkuId` packing inspired by `<bevy-survival-lab>`
//! Report 41 Stride 2 and machine-checked `verify_ontology_invariants()`.

pub const ORIGIN_COUNT: usize = 12;
pub const RAW_MATERIAL_COUNT: usize = 30;
pub const CRAFT_STATION_COUNT: usize = 10;
pub const INTERMEDIATE_COUNT: usize = 30;
pub const FINISHED_SUPPLY_COUNT: usize = 66;
pub const FUNCTIONAL_ROLE_COUNT: usize = 8;

/// Wave-9 (`M117`) canonical Layer-1 Raw Material indices (`24..=29`) appended without renumbering `0..=23`.
pub const RAW_MUGWORT_HERB: u8 = 24;
pub const RAW_RAPESEED_KERNEL: u8 = 25;
pub const RAW_SANDALWOOD_BARK: u8 = 26;
pub const RAW_LAPIS_MINERAL: u8 = 27;
pub const RAW_ZIGONG_BRINE_SALT: u8 = 28;
pub const RAW_GINGER_PERILLA: u8 = 29;

/// Wave-9 (`M117`) canonical Layer-3 Intermediate Substrate indices (`24..=29`) appended without renumbering `0..=23`.
pub const INT_BAMBOO_PULP_SHEET: u8 = 24;
pub const INT_MUGWORT_BATH_BLEND: u8 = 25;
pub const INT_PRESSED_LAMP_OIL: u8 = 26;
pub const INT_FRANKINCENSE_RESIN: u8 = 27;
pub const INT_LAPIS_MINERAL_CAKE: u8 = 28;
pub const INT_WELL_SALT_HERB_INFUSION: u8 = 29;

/// Wave-9 (`M117`) canonical Layer-4 Finished Supply SKU indices (`48..=65`) appended without renumbering `0..=47`.
pub const SKU_BAMBOO_PAPER: u8 = 48;
pub const SKU_MUGWORT_BATH_HERBS: u8 = 49;
pub const SKU_LAMP_OIL: u8 = 50;
pub const SKU_TEMPLE_INCENSE: u8 = 51;
pub const SKU_SUMMER_SILK_GAUZE: u8 = 52;
pub const SKU_WORK_TUNIC: u8 = 53;
pub const SKU_BAMBOO_HAT: u8 = 54;
pub const SKU_JINGDE_CELADON_CUP: u8 = 55;
pub const SKU_SHU_BROCADE_PAPER: u8 = 56;
pub const SKU_ZIGONG_WELL_SALT: u8 = 57;
pub const SKU_LUOYANG_PEONY_INCENSE: u8 = 58;
pub const SKU_YANGZHOU_LACQUER_BOX: u8 = 59;
pub const SKU_MARITIME_FRANKINCENSE: u8 = 60;
pub const SKU_DUNHUANG_LAPIS_PIGMENT: u8 = 61;
pub const SKU_LUAN_BRICK_TEA: u8 = 62;
pub const SKU_HUZHOU_BRUSH_INK: u8 = 63;
pub const SKU_GINGER_TEA: u8 = 64;
pub const SKU_COOL_PERILLA_DRINK: u8 = 65;

/// Layer 0: Northern Song Origin Biomes & Trade Corridors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum OriginCorridor {
    JiangnanMulberry = 0,   // 江南桑梓水乡 (Post-Road 2d)
    LongquanKilnHills = 1,  // 龙泉青瓷山麓 (Canal 4d)
    WestLakeTeaBamboo = 2,  // 西湖竹茶林 (Canal 4d)
    MingzhouMaritime = 3,   // 明州市舶海舶 (Maritime 12d)
    GrandCanalGrain = 4,    // 大运河漕运粮带 (Canal 4d)
    QilianJadeSalt = 5,     // 河西祁连玉盐道 (Caravan 8d)
    YanyunIronMines = 6,    // 燕云矿冶铁山 (Post-Road 3d)
    BashuLacquerSpice = 7,  // 巴蜀生漆花椒谷 (Canal 6d)
    XishanHerbGorge = 8,    // 西山雪参药谷 (Post-Road 2d)
    HuainanSaltFlats = 9,   // 淮南煮海盐场 (Canal 4d)
    NanhaiIncenseSea = 10,  // 南海沉香珠港 (Maritime 12d)
    TaihuFisheryMarsh = 11, // 太湖渔藕泽 (Post-Road 2d)
}

impl OriginCorridor {
    pub const ALL: [Self; ORIGIN_COUNT] = [
        Self::JiangnanMulberry,
        Self::LongquanKilnHills,
        Self::WestLakeTeaBamboo,
        Self::MingzhouMaritime,
        Self::GrandCanalGrain,
        Self::QilianJadeSalt,
        Self::YanyunIronMines,
        Self::BashuLacquerSpice,
        Self::XishanHerbGorge,
        Self::HuainanSaltFlats,
        Self::NanhaiIncenseSea,
        Self::TaihuFisheryMarsh,
    ];

    pub const fn lead_days(self) -> u8 {
        match self {
            Self::JiangnanMulberry | Self::XishanHerbGorge | Self::TaihuFisheryMarsh => 2,
            Self::YanyunIronMines => 3,
            Self::LongquanKilnHills
            | Self::WestLakeTeaBamboo
            | Self::GrandCanalGrain
            | Self::HuainanSaltFlats => 4,
            Self::BashuLacquerSpice => 6,
            Self::QilianJadeSalt => 8,
            Self::MingzhouMaritime | Self::NanhaiIncenseSea => 12,
        }
    }

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::JiangnanMulberry => "江南桑梓水乡",
            Self::LongquanKilnHills => "龙泉青瓷山麓",
            Self::WestLakeTeaBamboo => "西湖竹茶林",
            Self::MingzhouMaritime => "明州市舶海舶",
            Self::GrandCanalGrain => "大运河漕运粮带",
            Self::QilianJadeSalt => "河西祁连玉盐道",
            Self::YanyunIronMines => "燕云矿冶铁山",
            Self::BashuLacquerSpice => "巴蜀生漆花椒谷",
            Self::XishanHerbGorge => "西山雪参药谷",
            Self::HuainanSaltFlats => "淮南煮海盐场",
            Self::NanhaiIncenseSea => "南海沉香珠港",
            Self::TaihuFisheryMarsh => "太湖渔藕泽",
        }
    }
}

/// Layer 2: Northern Song Artisan Craft Stations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CraftStation {
    SilkBrocadeLoom = 0,   // 宋锦织机坊
    DragonKiln = 1,        // 龙泉龙窑
    JadeCarvingLathe = 2,  // 琢玉旋车坊
    TeaRoastingPan = 3,    // 焙茶铁锅灶
    ApothecaryCabinet = 4, // 回春百草柜
    LacquerDyeVats = 5,    // 生漆染缸坊
    RougeIncenseLab = 6,   // 幽兰调香房
    IronForge = 7,         // 玄铁锻冶炉
    ImperialWokHearth = 8, // 樊楼御膳灶
    WoodblockPress = 9,    // 北宋刻版书坊
}

impl CraftStation {
    pub const ALL: [Self; CRAFT_STATION_COUNT] = [
        Self::SilkBrocadeLoom,
        Self::DragonKiln,
        Self::JadeCarvingLathe,
        Self::TeaRoastingPan,
        Self::ApothecaryCabinet,
        Self::LacquerDyeVats,
        Self::RougeIncenseLab,
        Self::IronForge,
        Self::ImperialWokHearth,
        Self::WoodblockPress,
    ];

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::SilkBrocadeLoom => "宋锦织机坊",
            Self::DragonKiln => "龙泉龙窑",
            Self::JadeCarvingLathe => "琢玉旋车坊",
            Self::TeaRoastingPan => "焙茶铁锅灶",
            Self::ApothecaryCabinet => "回春百草柜",
            Self::LacquerDyeVats => "生漆染缸坊",
            Self::RougeIncenseLab => "幽兰调香房",
            Self::IronForge => "玄铁锻冶炉",
            Self::ImperialWokHearth => "樊楼御膳灶",
            Self::WoodblockPress => "北宋刻版书坊",
        }
    }
}

/// Seven finished Northern Song supply domains.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SupplyDomain {
    CoutureGarment = 0,
    CosmeticsIncense = 1,
    GastronomyBanquet = 2,
    MedicineAlchemy = 3,
    TeaWineBeverage = 4,
    CeramicCurioMusic = 5,
    MartialTravelGear = 6,
}

impl SupplyDomain {
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::CoutureGarment => "华服锦绣",
            Self::CosmeticsIncense => "香粉雅妆",
            Self::GastronomyBanquet => "珍馐庖厨",
            Self::MedicineAlchemy => "丹药医济",
            Self::TeaWineBeverage => "茗茶佳酿",
            Self::CeramicCurioMusic => "青瓷雅乐",
            Self::MartialTravelGear => "兵甲行旅",
        }
    }
}

/// Layer 5: Eight Functional Gameplay Roles bound to Finished Supplies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FunctionalRole {
    Sustenance = 0,      // 饱腹滋养
    CoutureDignity = 1,  // 国风雅韵气度
    FragranceCare = 2,   // 凝神养颜解疲
    MedicalRecovery = 3, // 疗伤回春防疫
    MartialEdge = 4,     // 锋刃护甲破敌
    AcousticCulture = 5, // 雅乐书画悟道
    TradeArbitrage = 6,  // 漕运市舶生财
    CeremonialGift = 7,  // 礼尚往来结缘
}

/// Non-aliasing checked 32-bit SKU packing (`domain:4 | supply:8 | grade:4 | origin:4 | salt:12`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OntologySkuId(pub u32);

impl OntologySkuId {
    pub fn try_pack(
        domain: SupplyDomain,
        supply_idx: u8,
        grade_tier: u8,
        origin: OriginCorridor,
        variant_salt: u16,
    ) -> Option<Self> {
        if usize::from(supply_idx) >= FINISHED_SUPPLY_COUNT
            || grade_tier > 5
            || variant_salt > 0x0FFF
        {
            return None;
        }
        let bits = ((domain as u32 & 0x0F) << 28)
            | ((u32::from(supply_idx) & 0xFF) << 20)
            | ((u32::from(grade_tier) & 0x0F) << 16)
            | (((origin as u32) & 0x0F) << 12)
            | (u32::from(variant_salt) & 0x0FFF);
        Some(Self(bits))
    }

    #[inline]
    pub const fn domain_raw(self) -> u8 {
        ((self.0 >> 28) & 0x0F) as u8
    }
    #[inline]
    pub const fn supply_idx(self) -> u8 {
        ((self.0 >> 20) & 0xFF) as u8
    }
    #[inline]
    pub const fn grade_tier(self) -> u8 {
        ((self.0 >> 16) & 0x0F) as u8
    }
    #[inline]
    pub const fn origin_raw(self) -> u8 {
        ((self.0 >> 12) & 0x0F) as u8
    }
    #[inline]
    pub const fn variant_salt(self) -> u16 {
        (self.0 & 0x0FFF) as u16
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RawMaterialSpec {
    pub id: u8,
    pub code: &'static str,
    pub name_zh: &'static str,
    pub origin: OriginCorridor,
    pub unit_grams: u16,
    pub base_wen: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct IntermediateSpec {
    pub id: u8,
    pub code: &'static str,
    pub name_zh: &'static str,
    pub station: CraftStation,
    /// Strict BoM of `(raw_id, qty)` (max 2 inputs; unused slot = `(255, 0)`).
    pub raw_inputs: [(u8, u8); 2],
    pub output_grams: u16,
    pub labor_min: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct FinishedSupplySpec {
    pub id: u8,
    pub code: &'static str,
    pub name_zh: &'static str,
    pub domain: SupplyDomain,
    pub station: CraftStation,
    /// Strict BoM of `(intermediate_id, qty)` (max 2 inputs; unused slot = `(255, 0)`).
    pub inter_inputs: [(u8, u8); 2],
    pub output_grams: u16,
    pub base_value_wen: u32,
    pub primary_role: FunctionalRole,
    pub secondary_role: FunctionalRole,
    /// Tasteful *Guofeng* elegance contribution (`0..=10_000 bps`).
    pub dignity_bps: u16,
}

pub const RAW_MATERIALS: [RawMaterialSpec; RAW_MATERIAL_COUNT] = [
    RawMaterialSpec {
        id: 0,
        code: "raw.huzhou_cocoon",
        name_zh: "湖州辑里蚕茧",
        origin: OriginCorridor::JiangnanMulberry,
        unit_grams: 400,
        base_wen: 45,
    },
    RawMaterialSpec {
        id: 1,
        code: "raw.ramie_fiber",
        name_zh: "江南青苎麻",
        origin: OriginCorridor::JiangnanMulberry,
        unit_grams: 500,
        base_wen: 22,
    },
    RawMaterialSpec {
        id: 2,
        code: "raw.porcelain_clay",
        name_zh: "龙泉高岭瓷土",
        origin: OriginCorridor::LongquanKilnHills,
        unit_grams: 1000,
        base_wen: 18,
    },
    RawMaterialSpec {
        id: 3,
        code: "raw.celadon_ash",
        name_zh: "青瓷草木釉灰",
        origin: OriginCorridor::LongquanKilnHills,
        unit_grams: 500,
        base_wen: 28,
    },
    RawMaterialSpec {
        id: 4,
        code: "raw.westlake_tea",
        name_zh: "西湖明前茶青",
        origin: OriginCorridor::WestLakeTeaBamboo,
        unit_grams: 300,
        base_wen: 65,
    },
    RawMaterialSpec {
        id: 5,
        code: "raw.mao_bamboo",
        name_zh: "天目青毛竹",
        origin: OriginCorridor::WestLakeTeaBamboo,
        unit_grams: 900,
        base_wen: 16,
    },
    RawMaterialSpec {
        id: 6,
        code: "raw.maritime_rosewater",
        name_zh: "大食蔷薇花露",
        origin: OriginCorridor::MingzhouMaritime,
        unit_grams: 350,
        base_wen: 110,
    },
    RawMaterialSpec {
        id: 7,
        code: "raw.black_pepper",
        name_zh: "番舶黑胡椒",
        origin: OriginCorridor::MingzhouMaritime,
        unit_grams: 250,
        base_wen: 88,
    },
    RawMaterialSpec {
        id: 8,
        code: "raw.canal_wheat",
        name_zh: "关中上等麦粒",
        origin: OriginCorridor::GrandCanalGrain,
        unit_grams: 1000,
        base_wen: 14,
    },
    RawMaterialSpec {
        id: 9,
        code: "raw.taihu_glutinous",
        name_zh: "太湖糯稻米",
        origin: OriginCorridor::GrandCanalGrain,
        unit_grams: 1000,
        base_wen: 16,
    },
    RawMaterialSpec {
        id: 10,
        code: "raw.hetian_jade",
        name_zh: "和田羊脂玉璞",
        origin: OriginCorridor::QilianJadeSalt,
        unit_grams: 800,
        base_wen: 240,
    },
    RawMaterialSpec {
        id: 11,
        code: "raw.desert_saffron",
        name_zh: "西域红蓝花",
        origin: OriginCorridor::QilianJadeSalt,
        unit_grams: 200,
        base_wen: 76,
    },
    RawMaterialSpec {
        id: 12,
        code: "raw.yanyun_iron_ore",
        name_zh: "燕云赤铁矿砂",
        origin: OriginCorridor::YanyunIronMines,
        unit_grams: 1200,
        base_wen: 32,
    },
    RawMaterialSpec {
        id: 13,
        code: "raw.mineral_coal",
        name_zh: "石炭焦煤",
        origin: OriginCorridor::YanyunIronMines,
        unit_grams: 1000,
        base_wen: 15,
    },
    RawMaterialSpec {
        id: 14,
        code: "raw.raw_lacquer",
        name_zh: "巴蜀割树生漆",
        origin: OriginCorridor::BashuLacquerSpice,
        unit_grams: 500,
        base_wen: 58,
    },
    RawMaterialSpec {
        id: 15,
        code: "raw.tung_oil_seed",
        name_zh: "川东油桐籽",
        origin: OriginCorridor::BashuLacquerSpice,
        unit_grams: 600,
        base_wen: 26,
    },
    RawMaterialSpec {
        id: 16,
        code: "raw.wild_ginseng",
        name_zh: "西山野山参",
        origin: OriginCorridor::XishanHerbGorge,
        unit_grams: 180,
        base_wen: 145,
    },
    RawMaterialSpec {
        id: 17,
        code: "raw.indigo_leaf",
        name_zh: "菘蓝靛青叶",
        origin: OriginCorridor::XishanHerbGorge,
        unit_grams: 500,
        base_wen: 24,
    },
    RawMaterialSpec {
        id: 18,
        code: "raw.huainan_salt",
        name_zh: "淮南雪花精盐",
        origin: OriginCorridor::HuainanSaltFlats,
        unit_grams: 800,
        base_wen: 34,
    },
    RawMaterialSpec {
        id: 19,
        code: "raw.alum_crystal",
        name_zh: "温州明矾晶",
        origin: OriginCorridor::HuainanSaltFlats,
        unit_grams: 450,
        base_wen: 25,
    },
    RawMaterialSpec {
        id: 20,
        code: "raw.agarwood",
        name_zh: "南海沉水奇楠",
        origin: OriginCorridor::NanhaiIncenseSea,
        unit_grams: 260,
        base_wen: 190,
    },
    RawMaterialSpec {
        id: 21,
        code: "raw.south_pearl",
        name_zh: "合浦南珠",
        origin: OriginCorridor::NanhaiIncenseSea,
        unit_grams: 120,
        base_wen: 210,
    },
    RawMaterialSpec {
        id: 22,
        code: "raw.taihu_carp",
        name_zh: "太湖鲜青鲤",
        origin: OriginCorridor::TaihuFisheryMarsh,
        unit_grams: 900,
        base_wen: 30,
    },
    RawMaterialSpec {
        id: 23,
        code: "raw.lotus_root",
        name_zh: "白莲嫩藕",
        origin: OriginCorridor::TaihuFisheryMarsh,
        unit_grams: 700,
        base_wen: 18,
    },
    // --- Wave-9 (`M117`) Daily Civic & Regional Specialty Raw Materials (`24..=29`) ---
    RawMaterialSpec {
        id: 24,
        code: "raw.mugwort_herb",
        name_zh: "蕲州端午艾草",
        origin: OriginCorridor::XishanHerbGorge,
        unit_grams: 400,
        base_wen: 20,
    },
    RawMaterialSpec {
        id: 25,
        code: "raw.rapeseed_kernel",
        name_zh: "江南冬油菜籽",
        origin: OriginCorridor::GrandCanalGrain,
        unit_grams: 800,
        base_wen: 19,
    },
    RawMaterialSpec {
        id: 26,
        code: "raw.sandalwood_bark",
        name_zh: "番舶檀香乳香",
        origin: OriginCorridor::NanhaiIncenseSea,
        unit_grams: 320,
        base_wen: 135,
    },
    RawMaterialSpec {
        id: 27,
        code: "raw.lapis_mineral",
        name_zh: "西域青金矿石",
        origin: OriginCorridor::QilianJadeSalt,
        unit_grams: 420,
        base_wen: 165,
    },
    RawMaterialSpec {
        id: 28,
        code: "raw.zigong_brine_salt",
        name_zh: "巴蜀自贡卤盐",
        origin: OriginCorridor::BashuLacquerSpice,
        unit_grams: 900,
        base_wen: 36,
    },
    RawMaterialSpec {
        id: 29,
        code: "raw.ginger_perilla",
        name_zh: "太湖嫩姜紫苏",
        origin: OriginCorridor::TaihuFisheryMarsh,
        unit_grams: 600,
        base_wen: 24,
    },
];

pub const INTERMEDIATES: [IntermediateSpec; INTERMEDIATE_COUNT] = [
    IntermediateSpec {
        id: 0,
        code: "int.reeled_silk",
        name_zh: "精缫湖丝",
        station: CraftStation::SilkBrocadeLoom,
        raw_inputs: [(0, 2), (255, 0)],
        output_grams: 560,
        labor_min: 45,
    },
    IntermediateSpec {
        id: 1,
        code: "int.songjin_brocade",
        name_zh: "宋锦云纹锦缎",
        station: CraftStation::SilkBrocadeLoom,
        raw_inputs: [(0, 2), (17, 1)],
        output_grams: 720,
        labor_min: 95,
    },
    IntermediateSpec {
        id: 2,
        code: "int.sheer_pibo_gauze",
        name_zh: "流霞轻罗纱",
        station: CraftStation::SilkBrocadeLoom,
        raw_inputs: [(0, 1), (11, 1)],
        output_grams: 380,
        labor_min: 70,
    },
    IntermediateSpec {
        id: 3,
        code: "int.woven_ramie",
        name_zh: "细织青苎布",
        station: CraftStation::SilkBrocadeLoom,
        raw_inputs: [(1, 2), (255, 0)],
        output_grams: 780,
        labor_min: 35,
    },
    IntermediateSpec {
        id: 4,
        code: "int.celadon_bisque",
        name_zh: "龙泉青瓷素坯",
        station: CraftStation::DragonKiln,
        raw_inputs: [(2, 1), (3, 1)],
        output_grams: 1180,
        labor_min: 60,
    },
    IntermediateSpec {
        id: 5,
        code: "int.gilt_porcelain_jar",
        name_zh: "天青釉药瓶",
        station: CraftStation::DragonKiln,
        raw_inputs: [(2, 1), (19, 1)],
        output_grams: 950,
        labor_min: 55,
    },
    IntermediateSpec {
        id: 6,
        code: "int.carved_jade_slab",
        name_zh: "精琢羊脂玉片",
        station: CraftStation::JadeCarvingLathe,
        raw_inputs: [(10, 1), (255, 0)],
        output_grams: 540,
        labor_min: 110,
    },
    IntermediateSpec {
        id: 7,
        code: "int.pearl_filigree",
        name_zh: "南珠累丝金托",
        station: CraftStation::JadeCarvingLathe,
        raw_inputs: [(21, 1), (12, 1)],
        output_grams: 480,
        labor_min: 100,
    },
    IntermediateSpec {
        id: 8,
        code: "int.roasted_longjing",
        name_zh: "炭焙明前团茶",
        station: CraftStation::TeaRoastingPan,
        raw_inputs: [(4, 2), (13, 1)],
        output_grams: 420,
        labor_min: 50,
    },
    IntermediateSpec {
        id: 9,
        code: "int.bamboo_ribs",
        name_zh: "烤弯油竹伞骨",
        station: CraftStation::WoodblockPress,
        raw_inputs: [(5, 1), (15, 1)],
        output_grams: 920,
        labor_min: 40,
    },
    IntermediateSpec {
        id: 10,
        code: "int.oiled_mulberry_paper",
        name_zh: "桐油桑皮纸",
        station: CraftStation::WoodblockPress,
        raw_inputs: [(1, 1), (15, 1)],
        output_grams: 680,
        labor_min: 45,
    },
    IntermediateSpec {
        id: 11,
        code: "int.floral_distillate",
        name_zh: "重蒸蔷薇香露",
        station: CraftStation::RougeIncenseLab,
        raw_inputs: [(6, 1), (11, 1)],
        output_grams: 400,
        labor_min: 65,
    },
    IntermediateSpec {
        id: 12,
        code: "int.rouge_paste",
        name_zh: "红蓝花胭脂膏",
        station: CraftStation::RougeIncenseLab,
        raw_inputs: [(11, 2), (19, 1)],
        output_grams: 360,
        labor_min: 60,
    },
    IntermediateSpec {
        id: 13,
        code: "int.agarwood_incense",
        name_zh: "鹅梨帐中香丸",
        station: CraftStation::RougeIncenseLab,
        raw_inputs: [(20, 1), (6, 1)],
        output_grams: 410,
        labor_min: 75,
    },
    IntermediateSpec {
        id: 14,
        code: "int.ginseng_decoction",
        name_zh: "雪参回春药膏",
        station: CraftStation::ApothecaryCabinet,
        raw_inputs: [(16, 1), (18, 1)],
        output_grams: 420,
        labor_min: 70,
    },
    IntermediateSpec {
        id: 15,
        code: "int.herbal_salve",
        name_zh: "金疮止血散",
        station: CraftStation::ApothecaryCabinet,
        raw_inputs: [(16, 1), (19, 1)],
        output_grams: 390,
        labor_min: 45,
    },
    IntermediateSpec {
        id: 16,
        code: "int.indigo_lacquer",
        name_zh: "靛青朱砂大漆",
        station: CraftStation::LacquerDyeVats,
        raw_inputs: [(14, 1), (17, 1)],
        output_grams: 760,
        labor_min: 60,
    },
    IntermediateSpec {
        id: 17,
        code: "int.folded_steel",
        name_zh: "百炼玄铁钢锭",
        station: CraftStation::IronForge,
        raw_inputs: [(12, 2), (13, 2)],
        output_grams: 1800,
        labor_min: 90,
    },
    IntermediateSpec {
        id: 18,
        code: "int.bronze_plate",
        name_zh: "精铸青铜镜胚",
        station: CraftStation::IronForge,
        raw_inputs: [(12, 1), (13, 1)],
        output_grams: 950,
        labor_min: 55,
    },
    IntermediateSpec {
        id: 19,
        code: "int.milled_flour",
        name_zh: "关中雪花面粉",
        station: CraftStation::ImperialWokHearth,
        raw_inputs: [(8, 2), (255, 0)],
        output_grams: 1650,
        labor_min: 30,
    },
    IntermediateSpec {
        id: 20,
        code: "int.wine_koji",
        name_zh: "北山糯米酒曲",
        station: CraftStation::ImperialWokHearth,
        raw_inputs: [(9, 2), (18, 1)],
        output_grams: 1800,
        labor_min: 80,
    },
    IntermediateSpec {
        id: 21,
        code: "int.spiced_broth",
        name_zh: "胡椒高汤卤汁",
        station: CraftStation::ImperialWokHearth,
        raw_inputs: [(7, 1), (18, 1)],
        output_grams: 750,
        labor_min: 40,
    },
    IntermediateSpec {
        id: 22,
        code: "int.filleted_carp",
        name_zh: "精片太湖青鲤",
        station: CraftStation::ImperialWokHearth,
        raw_inputs: [(22, 1), (18, 1)],
        output_grams: 1020,
        labor_min: 25,
    },
    IntermediateSpec {
        id: 23,
        code: "int.lotus_starch",
        name_zh: "太湖桂花藕粉",
        station: CraftStation::ImperialWokHearth,
        raw_inputs: [(23, 2), (255, 0)],
        output_grams: 860,
        labor_min: 35,
    },
    // --- Wave-9 (`M117`) Daily Civic & Regional Specialty Intermediates (`24..=29`) ---
    IntermediateSpec {
        id: 24,
        code: "int.bamboo_pulp_sheet",
        name_zh: "天目嫩竹草纸浆",
        station: CraftStation::WoodblockPress,
        raw_inputs: [(5, 1), (19, 1)],
        output_grams: 840,
        labor_min: 35,
    },
    IntermediateSpec {
        id: 25,
        code: "int.mugwort_bath_blend",
        name_zh: "艾草皂角浴药料",
        station: CraftStation::ApothecaryCabinet,
        raw_inputs: [(24, 2), (18, 1)],
        output_grams: 960,
        labor_min: 40,
    },
    IntermediateSpec {
        id: 26,
        code: "int.pressed_lamp_oil",
        name_zh: "木榨清亮菜籽油",
        station: CraftStation::LacquerDyeVats,
        raw_inputs: [(25, 2), (255, 0)],
        output_grams: 720,
        labor_min: 45,
    },
    IntermediateSpec {
        id: 27,
        code: "int.frankincense_resin",
        name_zh: "古方檀香乳香粉",
        station: CraftStation::RougeIncenseLab,
        raw_inputs: [(26, 1), (20, 1)],
        output_grams: 460,
        labor_min: 60,
    },
    IntermediateSpec {
        id: 28,
        code: "int.lapis_mineral_cake",
        name_zh: "水飞青金岩彩锭",
        station: CraftStation::JadeCarvingLathe,
        raw_inputs: [(27, 1), (14, 1)],
        output_grams: 580,
        labor_min: 75,
    },
    IntermediateSpec {
        id: 29,
        code: "int.well_salt_herb_infusion",
        name_zh: "井盐姜苏浓缩膏",
        station: CraftStation::TeaRoastingPan,
        raw_inputs: [(28, 1), (29, 1)],
        output_grams: 980,
        labor_min: 40,
    },
];

pub const FINISHED_SUPPLIES: [FinishedSupplySpec; FINISHED_SUPPLY_COUNT] = [
    // --- Domain 0: Couture & Garments (8 supplies) ---
    FinishedSupplySpec {
        id: 0,
        code: "sup.beizi_celadon",
        name_zh: "天青宋锦长褙子",
        domain: SupplyDomain::CoutureGarment,
        station: CraftStation::SilkBrocadeLoom,
        inter_inputs: [(1, 1), (0, 1)],
        output_grams: 980,
        base_value_wen: 920,
        primary_role: FunctionalRole::CoutureDignity,
        secondary_role: FunctionalRole::CeremonialGift,
        dignity_bps: 9200,
    },
    FinishedSupplySpec {
        id: 1,
        code: "sup.pibo_iridescent",
        name_zh: "流霞双色真丝披帛",
        domain: SupplyDomain::CoutureGarment,
        station: CraftStation::SilkBrocadeLoom,
        inter_inputs: [(2, 2), (255, 0)],
        output_grams: 640,
        base_value_wen: 760,
        primary_role: FunctionalRole::CoutureDignity,
        secondary_role: FunctionalRole::FragranceCare,
        dignity_bps: 9600,
    },
    FinishedSupplySpec {
        id: 2,
        code: "sup.baidie_skirt",
        name_zh: "百迭流云褶裙",
        domain: SupplyDomain::CoutureGarment,
        station: CraftStation::SilkBrocadeLoom,
        inter_inputs: [(1, 1), (2, 1)],
        output_grams: 880,
        base_value_wen: 840,
        primary_role: FunctionalRole::CoutureDignity,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 9000,
    },
    FinishedSupplySpec {
        id: 3,
        code: "sup.scholar_lanshan",
        name_zh: "素雅青苎襕衫",
        domain: SupplyDomain::CoutureGarment,
        station: CraftStation::SilkBrocadeLoom,
        inter_inputs: [(3, 2), (255, 0)],
        output_grams: 1120,
        base_value_wen: 320,
        primary_role: FunctionalRole::CoutureDignity,
        secondary_role: FunctionalRole::AcousticCulture,
        dignity_bps: 8100,
    },
    FinishedSupplySpec {
        id: 4,
        code: "sup.buyao_hairpin",
        name_zh: "羊脂玉南珠步摇",
        domain: SupplyDomain::CoutureGarment,
        station: CraftStation::JadeCarvingLathe,
        inter_inputs: [(6, 1), (7, 1)],
        output_grams: 180,
        base_value_wen: 1680,
        primary_role: FunctionalRole::CoutureDignity,
        secondary_role: FunctionalRole::CeremonialGift,
        dignity_bps: 9700,
    },
    FinishedSupplySpec {
        id: 5,
        code: "sup.jade_belt_pendant",
        name_zh: "蹀躞玉带禁步",
        domain: SupplyDomain::CoutureGarment,
        station: CraftStation::JadeCarvingLathe,
        inter_inputs: [(6, 1), (0, 1)],
        output_grams: 340,
        base_value_wen: 1120,
        primary_role: FunctionalRole::CoutureDignity,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 8900,
    },
    FinishedSupplySpec {
        id: 6,
        code: "sup.westlake_parasol",
        name_zh: "西湖绘桃油纸伞",
        domain: SupplyDomain::CoutureGarment,
        station: CraftStation::WoodblockPress,
        inter_inputs: [(9, 1), (10, 1)],
        output_grams: 1150,
        base_value_wen: 440,
        primary_role: FunctionalRole::CoutureDignity,
        secondary_role: FunctionalRole::FragranceCare,
        dignity_bps: 9100,
    },
    FinishedSupplySpec {
        id: 7,
        code: "sup.silk_tuanshan_fan",
        name_zh: "素罗绘荷团扇",
        domain: SupplyDomain::CoutureGarment,
        station: CraftStation::WoodblockPress,
        inter_inputs: [(2, 1), (9, 1)],
        output_grams: 280,
        base_value_wen: 360,
        primary_role: FunctionalRole::CoutureDignity,
        secondary_role: FunctionalRole::CeremonialGift,
        dignity_bps: 8800,
    },
    // --- Domain 1: Cosmetics & Incense (7 supplies) ---
    FinishedSupplySpec {
        id: 8,
        code: "sup.rose_dew_flask",
        name_zh: "青瓷蔷薇花露瓶",
        domain: SupplyDomain::CosmeticsIncense,
        station: CraftStation::RougeIncenseLab,
        inter_inputs: [(11, 1), (5, 1)],
        output_grams: 820,
        base_value_wen: 680,
        primary_role: FunctionalRole::FragranceCare,
        secondary_role: FunctionalRole::CoutureDignity,
        dignity_bps: 9300,
    },
    FinishedSupplySpec {
        id: 9,
        code: "sup.vermilion_rouge_box",
        name_zh: "红蓝花胭脂漆盒",
        domain: SupplyDomain::CosmeticsIncense,
        station: CraftStation::RougeIncenseLab,
        inter_inputs: [(12, 1), (16, 1)],
        output_grams: 320,
        base_value_wen: 520,
        primary_role: FunctionalRole::FragranceCare,
        secondary_role: FunctionalRole::CoutureDignity,
        dignity_bps: 8900,
    },
    FinishedSupplySpec {
        id: 10,
        code: "sup.eli_tent_incense",
        name_zh: "鹅梨帐中奇楠香",
        domain: SupplyDomain::CosmeticsIncense,
        station: CraftStation::RougeIncenseLab,
        inter_inputs: [(13, 1), (5, 1)],
        output_grams: 540,
        base_value_wen: 1240,
        primary_role: FunctionalRole::FragranceCare,
        secondary_role: FunctionalRole::AcousticCulture,
        dignity_bps: 9500,
    },
    FinishedSupplySpec {
        id: 11,
        code: "sup.jade_comb_set",
        name_zh: "羊脂玉雕花梳",
        domain: SupplyDomain::CosmeticsIncense,
        station: CraftStation::JadeCarvingLathe,
        inter_inputs: [(6, 1), (255, 0)],
        output_grams: 220,
        base_value_wen: 960,
        primary_role: FunctionalRole::FragranceCare,
        secondary_role: FunctionalRole::CeremonialGift,
        dignity_bps: 9200,
    },
    FinishedSupplySpec {
        id: 12,
        code: "sup.bronze_lotus_mirror",
        name_zh: "菱花鎏金铜镜",
        domain: SupplyDomain::CosmeticsIncense,
        station: CraftStation::IronForge,
        inter_inputs: [(18, 1), (16, 1)],
        output_grams: 860,
        base_value_wen: 640,
        primary_role: FunctionalRole::FragranceCare,
        secondary_role: FunctionalRole::CoutureDignity,
        dignity_bps: 8600,
    },
    FinishedSupplySpec {
        id: 13,
        code: "sup.orchid_silk_sachet",
        name_zh: "幽兰锦绣香囊",
        domain: SupplyDomain::CosmeticsIncense,
        station: CraftStation::RougeIncenseLab,
        inter_inputs: [(13, 1), (0, 1)],
        output_grams: 210,
        base_value_wen: 410,
        primary_role: FunctionalRole::FragranceCare,
        secondary_role: FunctionalRole::CeremonialGift,
        dignity_bps: 8700,
    },
    FinishedSupplySpec {
        id: 14,
        code: "sup.pearl_face_powder",
        name_zh: "南珠玉容散",
        domain: SupplyDomain::CosmeticsIncense,
        station: CraftStation::RougeIncenseLab,
        inter_inputs: [(7, 1), (12, 1)],
        output_grams: 260,
        base_value_wen: 1180,
        primary_role: FunctionalRole::FragranceCare,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 9100,
    },
    // --- Domain 2: Gastronomy & Banquet (8 supplies) ---
    FinishedSupplySpec {
        id: 15,
        code: "sup.steamed_taihu_carp",
        name_zh: "清蒸太湖青鲤",
        domain: SupplyDomain::GastronomyBanquet,
        station: CraftStation::ImperialWokHearth,
        inter_inputs: [(22, 1), (21, 1)],
        output_grams: 1200,
        base_value_wen: 185,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::CeremonialGift,
        dignity_bps: 6800,
    },
    FinishedSupplySpec {
        id: 16,
        code: "sup.mutton_soup_noodle",
        name_zh: "汴京胡椒汤饼",
        domain: SupplyDomain::GastronomyBanquet,
        station: CraftStation::ImperialWokHearth,
        inter_inputs: [(19, 1), (21, 1)],
        output_grams: 1450,
        base_value_wen: 96,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 5500,
    },
    FinishedSupplySpec {
        id: 17,
        code: "sup.lotus_blossom_pastry",
        name_zh: "江南荷花酥",
        domain: SupplyDomain::GastronomyBanquet,
        station: CraftStation::ImperialWokHearth,
        inter_inputs: [(19, 1), (23, 1)],
        output_grams: 920,
        base_value_wen: 148,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::CoutureDignity,
        dignity_bps: 7800,
    },
    FinishedSupplySpec {
        id: 18,
        code: "sup.osmanthus_lotus_soup",
        name_zh: "桂花白莲藕粉羹",
        domain: SupplyDomain::GastronomyBanquet,
        station: CraftStation::ImperialWokHearth,
        inter_inputs: [(23, 1), (11, 1)],
        output_grams: 780,
        base_value_wen: 162,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::FragranceCare,
        dignity_bps: 8100,
    },
    FinishedSupplySpec {
        id: 19,
        code: "sup.wuda_steamed_bun",
        name_zh: "晓市武大炊饼",
        domain: SupplyDomain::GastronomyBanquet,
        station: CraftStation::ImperialWokHearth,
        inter_inputs: [(19, 1), (255, 0)],
        output_grams: 1100,
        base_value_wen: 32,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 4500,
    },
    FinishedSupplySpec {
        id: 20,
        code: "sup.carp_wine_braise",
        name_zh: "糟溜太湖鱼脍",
        domain: SupplyDomain::GastronomyBanquet,
        station: CraftStation::ImperialWokHearth,
        inter_inputs: [(22, 1), (20, 1)],
        output_grams: 1380,
        base_value_wen: 260,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::CeremonialGift,
        dignity_bps: 7600,
    },
    FinishedSupplySpec {
        id: 21,
        code: "sup.lacquer_takeout_box",
        name_zh: "朱漆三层食盒宴",
        domain: SupplyDomain::GastronomyBanquet,
        station: CraftStation::LacquerDyeVats,
        inter_inputs: [(16, 1), (22, 1)],
        output_grams: 1420,
        base_value_wen: 540,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 8200,
    },
    FinishedSupplySpec {
        id: 22,
        code: "sup.ginseng_imperial_broth",
        name_zh: "雪参玉液御膳盅",
        domain: SupplyDomain::GastronomyBanquet,
        station: CraftStation::ImperialWokHearth,
        inter_inputs: [(14, 1), (21, 1)],
        output_grams: 860,
        base_value_wen: 620,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::MedicalRecovery,
        dignity_bps: 8400,
    },
    // --- Domain 3: Medicine & Alchemy (6 supplies) ---
    FinishedSupplySpec {
        id: 23,
        code: "sup.ginseng_elixir",
        name_zh: "西山雪参回春丹",
        domain: SupplyDomain::MedicineAlchemy,
        station: CraftStation::ApothecaryCabinet,
        inter_inputs: [(14, 1), (5, 1)],
        output_grams: 480,
        base_value_wen: 560,
        primary_role: FunctionalRole::MedicalRecovery,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 6500,
    },
    FinishedSupplySpec {
        id: 24,
        code: "sup.jinchuang_balm",
        name_zh: "金疮玉露止血膏",
        domain: SupplyDomain::MedicineAlchemy,
        station: CraftStation::ApothecaryCabinet,
        inter_inputs: [(15, 1), (5, 1)],
        output_grams: 460,
        base_value_wen: 280,
        primary_role: FunctionalRole::MedicalRecovery,
        secondary_role: FunctionalRole::MartialEdge,
        dignity_bps: 5200,
    },
    FinishedSupplySpec {
        id: 25,
        code: "sup.antidote_tea_pill",
        name_zh: "清心解毒茗茶丸",
        domain: SupplyDomain::MedicineAlchemy,
        station: CraftStation::ApothecaryCabinet,
        inter_inputs: [(15, 1), (8, 1)],
        output_grams: 340,
        base_value_wen: 320,
        primary_role: FunctionalRole::MedicalRecovery,
        secondary_role: FunctionalRole::Sustenance,
        dignity_bps: 6200,
    },
    FinishedSupplySpec {
        id: 26,
        code: "sup.agarwood_calming_pill",
        name_zh: "沉香安神养心丹",
        domain: SupplyDomain::MedicineAlchemy,
        station: CraftStation::ApothecaryCabinet,
        inter_inputs: [(14, 1), (13, 1)],
        output_grams: 380,
        base_value_wen: 790,
        primary_role: FunctionalRole::MedicalRecovery,
        secondary_role: FunctionalRole::FragranceCare,
        dignity_bps: 7900,
    },
    FinishedSupplySpec {
        id: 27,
        code: "sup.pearl_eye_salve",
        name_zh: "合浦明目珍珠膏",
        domain: SupplyDomain::MedicineAlchemy,
        station: CraftStation::ApothecaryCabinet,
        inter_inputs: [(7, 1), (15, 1)],
        output_grams: 320,
        base_value_wen: 880,
        primary_role: FunctionalRole::MedicalRecovery,
        secondary_role: FunctionalRole::CeremonialGift,
        dignity_bps: 8100,
    },
    FinishedSupplySpec {
        id: 28,
        code: "sup.warming_pepper_tonic",
        name_zh: "驱寒胡椒参酒饮",
        domain: SupplyDomain::MedicineAlchemy,
        station: CraftStation::ApothecaryCabinet,
        inter_inputs: [(21, 1), (14, 1)],
        output_grams: 740,
        base_value_wen: 440,
        primary_role: FunctionalRole::MedicalRecovery,
        secondary_role: FunctionalRole::Sustenance,
        dignity_bps: 5800,
    },
    // --- Domain 4: Tea, Wine & Beverages (6 supplies) ---
    FinishedSupplySpec {
        id: 29,
        code: "sup.dragon_cake_tea",
        name_zh: "龙团胜雪点茶饼",
        domain: SupplyDomain::TeaWineBeverage,
        station: CraftStation::TeaRoastingPan,
        inter_inputs: [(8, 2), (255, 0)],
        output_grams: 620,
        base_value_wen: 480,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::AcousticCulture,
        dignity_bps: 8800,
    },
    FinishedSupplySpec {
        id: 30,
        code: "sup.fanlou_amber_wine",
        name_zh: "樊楼流霞眉寿酒",
        domain: SupplyDomain::TeaWineBeverage,
        station: CraftStation::ImperialWokHearth,
        inter_inputs: [(20, 1), (4, 1)],
        output_grams: 1900,
        base_value_wen: 390,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::CeremonialGift,
        dignity_bps: 8200,
    },
    FinishedSupplySpec {
        id: 31,
        code: "sup.rose_snow_sherbet",
        name_zh: "蔷薇冰雪冷元子",
        domain: SupplyDomain::TeaWineBeverage,
        station: CraftStation::ImperialWokHearth,
        inter_inputs: [(11, 1), (23, 1)],
        output_grams: 820,
        base_value_wen: 240,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::FragranceCare,
        dignity_bps: 8600,
    },
    FinishedSupplySpec {
        id: 32,
        code: "sup.celadon_tea_caddy",
        name_zh: "龙泉青瓷茗茶罐",
        domain: SupplyDomain::TeaWineBeverage,
        station: CraftStation::DragonKiln,
        inter_inputs: [(4, 1), (8, 1)],
        output_grams: 1240,
        base_value_wen: 720,
        primary_role: FunctionalRole::TradeArbitrage,
        secondary_role: FunctionalRole::CeremonialGift,
        dignity_bps: 8900,
    },
    FinishedSupplySpec {
        id: 33,
        code: "sup.spiced_autumn_wine",
        name_zh: "椒柏岁酒青瓷樽",
        domain: SupplyDomain::TeaWineBeverage,
        station: CraftStation::DragonKiln,
        inter_inputs: [(20, 1), (21, 1)],
        output_grams: 1650,
        base_value_wen: 310,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::MedicalRecovery,
        dignity_bps: 7400,
    },
    FinishedSupplySpec {
        id: 34,
        code: "sup.bamboo_tea_whisk",
        name_zh: "西湖七汤竹茶筅",
        domain: SupplyDomain::TeaWineBeverage,
        station: CraftStation::TeaRoastingPan,
        inter_inputs: [(9, 1), (8, 1)],
        output_grams: 540,
        base_value_wen: 260,
        primary_role: FunctionalRole::AcousticCulture,
        secondary_role: FunctionalRole::Sustenance,
        dignity_bps: 8300,
    },
    // --- Domain 5: Ceramics, Curios & Music (7 supplies) ---
    FinishedSupplySpec {
        id: 35,
        code: "sup.longquan_meiping",
        name_zh: "龙泉粉青梅瓶",
        domain: SupplyDomain::CeramicCurioMusic,
        station: CraftStation::DragonKiln,
        inter_inputs: [(4, 2), (255, 0)],
        output_grams: 1850,
        base_value_wen: 1450,
        primary_role: FunctionalRole::TradeArbitrage,
        secondary_role: FunctionalRole::CeremonialGift,
        dignity_bps: 9400,
    },
    FinishedSupplySpec {
        id: 36,
        code: "sup.rosewood_guzheng",
        name_zh: "桐木生漆十三弦古筝",
        domain: SupplyDomain::CeramicCurioMusic,
        station: CraftStation::LacquerDyeVats,
        inter_inputs: [(16, 1), (0, 1)],
        output_grams: 1120,
        base_value_wen: 2100,
        primary_role: FunctionalRole::AcousticCulture,
        secondary_role: FunctionalRole::CoutureDignity,
        dignity_bps: 9800,
    },
    FinishedSupplySpec {
        id: 37,
        code: "sup.shanshui_scroll",
        name_zh: "青绿山水装裱画轴",
        domain: SupplyDomain::CeramicCurioMusic,
        station: CraftStation::WoodblockPress,
        inter_inputs: [(10, 1), (16, 1)],
        output_grams: 780,
        base_value_wen: 1280,
        primary_role: FunctionalRole::AcousticCulture,
        secondary_role: FunctionalRole::CeremonialGift,
        dignity_bps: 9500,
    },
    FinishedSupplySpec {
        id: 38,
        code: "sup.jade_bi_medallion",
        name_zh: "昆仑羊脂玉璧",
        domain: SupplyDomain::CeramicCurioMusic,
        station: CraftStation::JadeCarvingLathe,
        inter_inputs: [(6, 2), (255, 0)],
        output_grams: 820,
        base_value_wen: 2450,
        primary_role: FunctionalRole::CeremonialGift,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 9700,
    },
    FinishedSupplySpec {
        id: 39,
        code: "sup.boshan_censer",
        name_zh: "鎏金博山铜香炉",
        domain: SupplyDomain::CeramicCurioMusic,
        station: CraftStation::IronForge,
        inter_inputs: [(18, 1), (13, 1)],
        output_grams: 1180,
        base_value_wen: 1360,
        primary_role: FunctionalRole::AcousticCulture,
        secondary_role: FunctionalRole::FragranceCare,
        dignity_bps: 9200,
    },
    FinishedSupplySpec {
        id: 40,
        code: "sup.song_woodblock_book",
        name_zh: "宋版《东京梦华录》",
        domain: SupplyDomain::CeramicCurioMusic,
        station: CraftStation::WoodblockPress,
        inter_inputs: [(10, 2), (255, 0)],
        output_grams: 960,
        base_value_wen: 680,
        primary_role: FunctionalRole::AcousticCulture,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 9100,
    },
    FinishedSupplySpec {
        id: 41,
        code: "sup.celadon_tea_bowl",
        name_zh: "建盏兔毫青瓷碗",
        domain: SupplyDomain::CeramicCurioMusic,
        station: CraftStation::DragonKiln,
        inter_inputs: [(4, 1), (5, 1)],
        output_grams: 1150,
        base_value_wen: 620,
        primary_role: FunctionalRole::TradeArbitrage,
        secondary_role: FunctionalRole::AcousticCulture,
        dignity_bps: 8800,
    },
    // --- Domain 6: Martial & Travel Gear (6 supplies) ---
    FinishedSupplySpec {
        id: 42,
        code: "sup.qingshuang_sword",
        name_zh: "百炼青霜长剑",
        domain: SupplyDomain::MartialTravelGear,
        station: CraftStation::IronForge,
        inter_inputs: [(17, 1), (6, 1)],
        output_grams: 1420,
        base_value_wen: 1850,
        primary_role: FunctionalRole::MartialEdge,
        secondary_role: FunctionalRole::CoutureDignity,
        dignity_bps: 8900,
    },
    FinishedSupplySpec {
        id: 43,
        code: "sup.shanwenjia_cuirass",
        name_zh: "北宋山文铁甲",
        domain: SupplyDomain::MartialTravelGear,
        station: CraftStation::IronForge,
        inter_inputs: [(17, 2), (1, 1)],
        output_grams: 3600,
        base_value_wen: 2650,
        primary_role: FunctionalRole::MartialEdge,
        secondary_role: FunctionalRole::CoutureDignity,
        dignity_bps: 8800,
    },
    FinishedSupplySpec {
        id: 44,
        code: "sup.iron_war_fan",
        name_zh: "玄铁逍遥折扇",
        domain: SupplyDomain::MartialTravelGear,
        station: CraftStation::IronForge,
        inter_inputs: [(17, 1), (2, 1)],
        output_grams: 780,
        base_value_wen: 1320,
        primary_role: FunctionalRole::MartialEdge,
        secondary_role: FunctionalRole::CoutureDignity,
        dignity_bps: 9300,
    },
    FinishedSupplySpec {
        id: 45,
        code: "sup.lacquer_travel_pack",
        name_zh: "生漆防雨行囊",
        domain: SupplyDomain::MartialTravelGear,
        station: CraftStation::LacquerDyeVats,
        inter_inputs: [(3, 1), (16, 1)],
        output_grams: 1120,
        base_value_wen: 380,
        primary_role: FunctionalRole::TradeArbitrage,
        secondary_role: FunctionalRole::MartialEdge,
        dignity_bps: 6400,
    },
    FinishedSupplySpec {
        id: 46,
        code: "sup.silk_rain_cloak",
        name_zh: "桐油细麻行旅蓑衣",
        domain: SupplyDomain::MartialTravelGear,
        station: CraftStation::LacquerDyeVats,
        inter_inputs: [(3, 1), (10, 1)],
        output_grams: 1050,
        base_value_wen: 290,
        primary_role: FunctionalRole::MartialEdge,
        secondary_role: FunctionalRole::Sustenance,
        dignity_bps: 6800,
    },
    FinishedSupplySpec {
        id: 47,
        code: "sup.bronze_signal_bell",
        name_zh: "驿路青铜巡防铃",
        domain: SupplyDomain::MartialTravelGear,
        station: CraftStation::IronForge,
        inter_inputs: [(18, 1), (9, 1)],
        output_grams: 720,
        base_value_wen: 340,
        primary_role: FunctionalRole::MartialEdge,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 6100,
    },
    // --- Wave-9 (`M117`) Daily Civic, Household, Seasonal & Regional Specialty SKUs (`48..=65`) ---
    FinishedSupplySpec {
        id: 48,
        code: "sup.bamboo_paper",
        name_zh: "竹筹草纸",
        domain: SupplyDomain::CosmeticsIncense,
        station: CraftStation::WoodblockPress,
        inter_inputs: [(24, 1), (255, 0)],
        output_grams: 620,
        base_value_wen: 28,
        primary_role: FunctionalRole::FragranceCare,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 5200,
    },
    FinishedSupplySpec {
        id: 49,
        code: "sup.mugwort_bath_herbs",
        name_zh: "艾草药浴包",
        domain: SupplyDomain::MedicineAlchemy,
        station: CraftStation::ApothecaryCabinet,
        inter_inputs: [(25, 1), (255, 0)],
        output_grams: 580,
        base_value_wen: 72,
        primary_role: FunctionalRole::FragranceCare,
        secondary_role: FunctionalRole::MedicalRecovery,
        dignity_bps: 7400,
    },
    FinishedSupplySpec {
        id: 50,
        code: "sup.lamp_oil",
        name_zh: "菜籽灯油",
        domain: SupplyDomain::MartialTravelGear,
        station: CraftStation::LacquerDyeVats,
        inter_inputs: [(26, 1), (5, 1)],
        output_grams: 1240,
        base_value_wen: 64,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 5600,
    },
    FinishedSupplySpec {
        id: 51,
        code: "sup.temple_incense",
        name_zh: "线香檀炷",
        domain: SupplyDomain::CosmeticsIncense,
        station: CraftStation::RougeIncenseLab,
        inter_inputs: [(27, 1), (9, 1)],
        output_grams: 480,
        base_value_wen: 145,
        primary_role: FunctionalRole::FragranceCare,
        secondary_role: FunctionalRole::CeremonialGift,
        dignity_bps: 8600,
    },
    FinishedSupplySpec {
        id: 52,
        code: "sup.summer_silk_gauze",
        name_zh: "蝉翼暑纱衣",
        domain: SupplyDomain::CoutureGarment,
        station: CraftStation::SilkBrocadeLoom,
        inter_inputs: [(2, 1), (0, 1)],
        output_grams: 520,
        base_value_wen: 540,
        primary_role: FunctionalRole::CoutureDignity,
        secondary_role: FunctionalRole::FragranceCare,
        dignity_bps: 9300,
    },
    FinishedSupplySpec {
        id: 53,
        code: "sup.work_tunic",
        name_zh: "青布短打工衣",
        domain: SupplyDomain::CoutureGarment,
        station: CraftStation::SilkBrocadeLoom,
        inter_inputs: [(3, 1), (255, 0)],
        output_grams: 680,
        base_value_wen: 128,
        primary_role: FunctionalRole::CoutureDignity,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 6400,
    },
    FinishedSupplySpec {
        id: 54,
        code: "sup.bamboo_hat",
        name_zh: "斗笠竹笠",
        domain: SupplyDomain::MartialTravelGear,
        station: CraftStation::WoodblockPress,
        inter_inputs: [(9, 1), (24, 1)],
        output_grams: 560,
        base_value_wen: 86,
        primary_role: FunctionalRole::MartialEdge,
        secondary_role: FunctionalRole::CoutureDignity,
        dignity_bps: 7200,
    },
    FinishedSupplySpec {
        id: 55,
        code: "sup.jingde_celadon_cup",
        name_zh: "景德影青盏",
        domain: SupplyDomain::CeramicCurioMusic,
        station: CraftStation::DragonKiln,
        inter_inputs: [(4, 1), (5, 1)],
        output_grams: 760,
        base_value_wen: 580,
        primary_role: FunctionalRole::TradeArbitrage,
        secondary_role: FunctionalRole::AcousticCulture,
        dignity_bps: 9400,
    },
    FinishedSupplySpec {
        id: 56,
        code: "sup.shu_brocade_paper",
        name_zh: "蜀锦交子纸",
        domain: SupplyDomain::CeramicCurioMusic,
        station: CraftStation::WoodblockPress,
        inter_inputs: [(24, 1), (1, 1)],
        output_grams: 640,
        base_value_wen: 490,
        primary_role: FunctionalRole::TradeArbitrage,
        secondary_role: FunctionalRole::AcousticCulture,
        dignity_bps: 8800,
    },
    FinishedSupplySpec {
        id: 57,
        code: "sup.zigong_well_salt",
        name_zh: "自贡井雪盐",
        domain: SupplyDomain::GastronomyBanquet,
        station: CraftStation::ImperialWokHearth,
        inter_inputs: [(29, 1), (255, 0)],
        output_grams: 820,
        base_value_wen: 118,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 6100,
    },
    FinishedSupplySpec {
        id: 58,
        code: "sup.luoyang_peony_incense",
        name_zh: "洛阳牡丹香",
        domain: SupplyDomain::CosmeticsIncense,
        station: CraftStation::RougeIncenseLab,
        inter_inputs: [(11, 1), (27, 1)],
        output_grams: 420,
        base_value_wen: 780,
        primary_role: FunctionalRole::FragranceCare,
        secondary_role: FunctionalRole::CeremonialGift,
        dignity_bps: 9500,
    },
    FinishedSupplySpec {
        id: 59,
        code: "sup.yangzhou_lacquer_box",
        name_zh: "扬州漆食匣",
        domain: SupplyDomain::CeramicCurioMusic,
        station: CraftStation::LacquerDyeVats,
        inter_inputs: [(16, 1), (26, 1)],
        output_grams: 1080,
        base_value_wen: 690,
        primary_role: FunctionalRole::CeremonialGift,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 9100,
    },
    FinishedSupplySpec {
        id: 60,
        code: "sup.maritime_frankincense",
        name_zh: "番舶乳香珠",
        domain: SupplyDomain::CosmeticsIncense,
        station: CraftStation::RougeIncenseLab,
        inter_inputs: [(27, 1), (7, 1)],
        output_grams: 380,
        base_value_wen: 1120,
        primary_role: FunctionalRole::TradeArbitrage,
        secondary_role: FunctionalRole::FragranceCare,
        dignity_bps: 9200,
    },
    FinishedSupplySpec {
        id: 61,
        code: "sup.dunhuang_lapis_pigment",
        name_zh: "西域青金颜料",
        domain: SupplyDomain::CeramicCurioMusic,
        station: CraftStation::JadeCarvingLathe,
        inter_inputs: [(28, 1), (5, 1)],
        output_grams: 680,
        base_value_wen: 1340,
        primary_role: FunctionalRole::AcousticCulture,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 9600,
    },
    FinishedSupplySpec {
        id: 62,
        code: "sup.luan_brick_tea",
        name_zh: "六安瓜片砖茶",
        domain: SupplyDomain::TeaWineBeverage,
        station: CraftStation::TeaRoastingPan,
        inter_inputs: [(8, 1), (24, 1)],
        output_grams: 640,
        base_value_wen: 420,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::TradeArbitrage,
        dignity_bps: 8500,
    },
    FinishedSupplySpec {
        id: 63,
        code: "sup.huzhou_brush_ink",
        name_zh: "湖州紫毫笔墨",
        domain: SupplyDomain::CeramicCurioMusic,
        station: CraftStation::WoodblockPress,
        inter_inputs: [(10, 1), (28, 1)],
        output_grams: 540,
        base_value_wen: 620,
        primary_role: FunctionalRole::AcousticCulture,
        secondary_role: FunctionalRole::CeremonialGift,
        dignity_bps: 9400,
    },
    FinishedSupplySpec {
        id: 64,
        code: "sup.ginger_tea",
        name_zh: "汴河驱寒姜茶",
        domain: SupplyDomain::TeaWineBeverage,
        station: CraftStation::TeaRoastingPan,
        inter_inputs: [(29, 1), (8, 1)],
        output_grams: 780,
        base_value_wen: 58,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::MedicalRecovery,
        dignity_bps: 7100,
    },
    FinishedSupplySpec {
        id: 65,
        code: "sup.cool_perilla_drink",
        name_zh: "紫苏冰饮冷元子",
        domain: SupplyDomain::TeaWineBeverage,
        station: CraftStation::ImperialWokHearth,
        inter_inputs: [(29, 1), (23, 1)],
        output_grams: 860,
        base_value_wen: 62,
        primary_role: FunctionalRole::Sustenance,
        secondary_role: FunctionalRole::FragranceCare,
        dignity_bps: 7900,
    },
];

/// Summary returned by `verify_ontology_invariants()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OntologyAuditSummary {
    pub origins_used: usize,
    pub raw_materials_used: usize,
    pub stations_used: usize,
    pub intermediates_used: usize,
    pub finished_supplies: usize,
    pub roles_used: usize,
    pub mass_violations: usize,
    pub provenance_gaps: usize,
}

/// Machine-checks all 5 structural & physical invariants of the Northern Song Material & Item Ontology DAG.
pub fn verify_ontology_invariants() -> Result<OntologyAuditSummary, String> {
    let mut origin_used = [false; ORIGIN_COUNT];
    let mut raw_used = [false; RAW_MATERIAL_COUNT];
    let mut station_used = [false; CRAFT_STATION_COUNT];
    let mut inter_used = [false; INTERMEDIATE_COUNT];
    let mut role_used = [false; FUNCTIONAL_ROLE_COUNT];
    let mut mass_violations = 0usize;
    let mut provenance_gaps = 0usize;

    for (idx, r) in RAW_MATERIALS.iter().enumerate() {
        if usize::from(r.id) != idx {
            return Err(format!("raw material id mismatch at {idx}"));
        }
        if r.unit_grams == 0 || r.base_wen == 0 {
            return Err(format!("raw material {} has zero mass/price", r.code));
        }
    }

    for (idx, inter) in INTERMEDIATES.iter().enumerate() {
        if usize::from(inter.id) != idx {
            return Err(format!("intermediate id mismatch at {idx}"));
        }
        station_used[inter.station as usize] = true;
        let mut in_grams = 0u32;
        let mut has_input = false;
        for &(rid, qty) in &inter.raw_inputs {
            if rid == 255 || qty == 0 {
                continue;
            }
            let r = RAW_MATERIALS
                .get(usize::from(rid))
                .ok_or_else(|| format!("intermediate {} refs invalid raw {}", inter.code, rid))?;
            has_input = true;
            raw_used[usize::from(rid)] = true;
            origin_used[r.origin as usize] = true;
            in_grams += u32::from(r.unit_grams) * u32::from(qty);
        }
        if !has_input {
            provenance_gaps += 1;
        }
        if u32::from(inter.output_grams) > in_grams {
            mass_violations += 1;
        }
    }

    for (idx, sup) in FINISHED_SUPPLIES.iter().enumerate() {
        if usize::from(sup.id) != idx {
            return Err(format!("finished supply id mismatch at {idx}"));
        }
        station_used[sup.station as usize] = true;
        role_used[sup.primary_role as usize] = true;
        role_used[sup.secondary_role as usize] = true;
        let mut in_grams = 0u32;
        let mut has_input = false;
        for &(iid, qty) in &sup.inter_inputs {
            if iid == 255 || qty == 0 {
                continue;
            }
            let inter = INTERMEDIATES
                .get(usize::from(iid))
                .ok_or_else(|| format!("supply {} refs invalid intermediate {}", sup.code, iid))?;
            has_input = true;
            inter_used[usize::from(iid)] = true;
            in_grams += u32::from(inter.output_grams) * u32::from(qty);
        }
        if !has_input {
            provenance_gaps += 1;
        }
        if u32::from(sup.output_grams) > in_grams {
            mass_violations += 1;
        }
    }

    let summary = OntologyAuditSummary {
        origins_used: origin_used.iter().filter(|&&b| b).count(),
        raw_materials_used: raw_used.iter().filter(|&&b| b).count(),
        stations_used: station_used.iter().filter(|&&b| b).count(),
        intermediates_used: inter_used.iter().filter(|&&b| b).count(),
        finished_supplies: FINISHED_SUPPLIES.len(),
        roles_used: role_used.iter().filter(|&&b| b).count(),
        mass_violations,
        provenance_gaps,
    };

    if summary.origins_used != ORIGIN_COUNT {
        return Err(format!(
            "orphan origin corridors: {}/{}",
            summary.origins_used, ORIGIN_COUNT
        ));
    }
    if summary.raw_materials_used != RAW_MATERIAL_COUNT {
        return Err(format!(
            "orphan raw materials: {}/{}",
            summary.raw_materials_used, RAW_MATERIAL_COUNT
        ));
    }
    if summary.stations_used != CRAFT_STATION_COUNT {
        return Err(format!(
            "orphan craft stations: {}/{}",
            summary.stations_used, CRAFT_STATION_COUNT
        ));
    }
    if summary.intermediates_used != INTERMEDIATE_COUNT {
        return Err(format!(
            "orphan intermediates: {}/{}",
            summary.intermediates_used, INTERMEDIATE_COUNT
        ));
    }
    if summary.roles_used != FUNCTIONAL_ROLE_COUNT {
        return Err(format!(
            "orphan functional roles: {}/{}",
            summary.roles_used, FUNCTIONAL_ROLE_COUNT
        ));
    }
    if mass_violations > 0 || provenance_gaps > 0 {
        return Err(format!(
            "physics/provenance breach: mass_violations={mass_violations}, provenance_gaps={provenance_gaps}"
        ));
    }
    Ok(summary)
}

/// Resolves the primary Origin Corridor for a Finished Supply (first raw input of its first intermediate).
#[inline]
pub fn primary_origin_for_supply(supply_id: u8) -> OriginCorridor {
    let sup = &FINISHED_SUPPLIES[usize::from(supply_id).min(FINISHED_SUPPLY_COUNT - 1)];
    let inter_id = sup.inter_inputs[0].0;
    let inter = &INTERMEDIATES[usize::from(inter_id).min(INTERMEDIATE_COUNT - 1)];
    let raw_id = inter.raw_inputs[0].0;
    RAW_MATERIALS[usize::from(raw_id).min(RAW_MATERIAL_COUNT - 1)].origin
}

/// Looks up a Layer-4 Finished Supply specification by its canonical `0..66` SKU index.
#[inline]
pub fn finished_supply_by_id(supply_id: u8) -> Option<&'static FinishedSupplySpec> {
    FINISHED_SUPPLIES.get(usize::from(supply_id))
}

/// Looks up a Layer-4 Finished Supply specification by its stable dot-code (e.g. `"sup.bamboo_paper"`).
pub fn finished_supply_by_code(code: &str) -> Option<&'static FinishedSupplySpec> {
    FINISHED_SUPPLIES.iter().find(|s| s.code == code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn song_item_ontology_dag_is_complete_orphan_free_and_mass_conserving() {
        let audit = verify_ontology_invariants().expect("ontology DAG invariants must hold");
        assert_eq!(audit.origins_used, 12);
        assert_eq!(audit.raw_materials_used, 30);
        assert_eq!(audit.stations_used, 10);
        assert_eq!(audit.intermediates_used, 30);
        assert_eq!(audit.finished_supplies, 66);
        assert_eq!(audit.roles_used, 8);
        assert_eq!(audit.mass_violations, 0);
        assert_eq!(audit.provenance_gaps, 0);
    }

    #[test]
    fn ontology_sku_id_packing_is_bijective_and_non_aliasing() {
        let mut seen = HashSet::new();
        for sup in &FINISHED_SUPPLIES {
            let origin = primary_origin_for_supply(sup.id);
            for grade in 1..=5u8 {
                let sku = OntologySkuId::try_pack(
                    sup.domain,
                    sup.id,
                    grade,
                    origin,
                    u16::from(sup.id) * 17,
                )
                .expect("valid SKU must pack");
                assert_eq!(sku.domain_raw(), sup.domain as u8);
                assert_eq!(sku.supply_idx(), sup.id);
                assert_eq!(sku.grade_tier(), grade);
                assert_eq!(sku.origin_raw(), origin as u8);
                assert_eq!(sku.variant_salt(), u16::from(sup.id) * 17);
                assert!(
                    seen.insert(sku.0),
                    "SKU collision detected for {}",
                    sup.code
                );
            }
        }
        assert_eq!(seen.len(), FINISHED_SUPPLY_COUNT * 5);
        assert!(
            OntologySkuId::try_pack(
                SupplyDomain::CoutureGarment,
                FINISHED_SUPPLY_COUNT as u8,
                1,
                OriginCorridor::JiangnanMulberry,
                0
            )
            .is_none()
        );
        assert!(
            OntologySkuId::try_pack(
                SupplyDomain::CoutureGarment,
                99,
                1,
                OriginCorridor::JiangnanMulberry,
                0
            )
            .is_none()
        );
        assert!(
            OntologySkuId::try_pack(
                SupplyDomain::CoutureGarment,
                0,
                7,
                OriginCorridor::JiangnanMulberry,
                0
            )
            .is_none()
        );
    }

    #[test]
    fn w9_expanded_daily_civic_and_regional_skus_have_unique_codes_and_full_bom_provenance() {
        let expected_w9: [(u8, &str, &str); 18] = [
            (SKU_BAMBOO_PAPER, "sup.bamboo_paper", "竹筹草纸"),
            (
                SKU_MUGWORT_BATH_HERBS,
                "sup.mugwort_bath_herbs",
                "艾草药浴包",
            ),
            (SKU_LAMP_OIL, "sup.lamp_oil", "菜籽灯油"),
            (SKU_TEMPLE_INCENSE, "sup.temple_incense", "线香檀炷"),
            (SKU_SUMMER_SILK_GAUZE, "sup.summer_silk_gauze", "蝉翼暑纱衣"),
            (SKU_WORK_TUNIC, "sup.work_tunic", "青布短打工衣"),
            (SKU_BAMBOO_HAT, "sup.bamboo_hat", "斗笠竹笠"),
            (
                SKU_JINGDE_CELADON_CUP,
                "sup.jingde_celadon_cup",
                "景德影青盏",
            ),
            (SKU_SHU_BROCADE_PAPER, "sup.shu_brocade_paper", "蜀锦交子纸"),
            (SKU_ZIGONG_WELL_SALT, "sup.zigong_well_salt", "自贡井雪盐"),
            (
                SKU_LUOYANG_PEONY_INCENSE,
                "sup.luoyang_peony_incense",
                "洛阳牡丹香",
            ),
            (
                SKU_YANGZHOU_LACQUER_BOX,
                "sup.yangzhou_lacquer_box",
                "扬州漆食匣",
            ),
            (
                SKU_MARITIME_FRANKINCENSE,
                "sup.maritime_frankincense",
                "番舶乳香珠",
            ),
            (
                SKU_DUNHUANG_LAPIS_PIGMENT,
                "sup.dunhuang_lapis_pigment",
                "西域青金颜料",
            ),
            (SKU_LUAN_BRICK_TEA, "sup.luan_brick_tea", "六安瓜片砖茶"),
            (SKU_HUZHOU_BRUSH_INK, "sup.huzhou_brush_ink", "湖州紫毫笔墨"),
            (SKU_GINGER_TEA, "sup.ginger_tea", "汴河驱寒姜茶"),
            (
                SKU_COOL_PERILLA_DRINK,
                "sup.cool_perilla_drink",
                "紫苏冰饮冷元子",
            ),
        ];

        let mut all_codes = HashSet::new();
        for sup in &FINISHED_SUPPLIES {
            assert!(
                all_codes.insert(sup.code),
                "duplicate finished supply code {}",
                sup.code
            );
            assert!(sup.base_value_wen > 0);
            assert!(sup.dignity_bps <= 10_000);
        }
        assert_eq!(all_codes.len(), 66);

        let mut raw_codes = HashSet::new();
        for raw in &RAW_MATERIALS {
            assert!(
                raw_codes.insert(raw.code),
                "duplicate raw code {}",
                raw.code
            );
        }
        assert_eq!(raw_codes.len(), 30);

        let mut inter_codes = HashSet::new();
        for inter in &INTERMEDIATES {
            assert!(
                inter_codes.insert(inter.code),
                "duplicate intermediate code {}",
                inter.code
            );
        }
        assert_eq!(inter_codes.len(), 30);

        for (id, code, name_zh) in expected_w9 {
            let spec = finished_supply_by_id(id).expect("W9 SKU id must exist");
            assert_eq!(spec.id, id);
            assert_eq!(spec.code, code);
            assert_eq!(spec.name_zh, name_zh);
            assert_eq!(finished_supply_by_code(code).map(|s| s.id), Some(id));
            // Verify non-aliasing SKU packing and valid primary origin corridor
            let origin = primary_origin_for_supply(id);
            let packed = OntologySkuId::try_pack(spec.domain, id, 3, origin, u16::from(id) * 19)
                .expect("W9 SKU must pack");
            assert_eq!(packed.supply_idx(), id);
            assert_eq!(packed.origin_raw(), origin as u8);
        }

        // Verify exact regional provenance on signature corridor specialties
        assert_eq!(
            primary_origin_for_supply(SKU_ZIGONG_WELL_SALT),
            OriginCorridor::BashuLacquerSpice
        );
        assert_eq!(
            primary_origin_for_supply(SKU_MARITIME_FRANKINCENSE),
            OriginCorridor::NanhaiIncenseSea
        );
        assert_eq!(
            primary_origin_for_supply(SKU_DUNHUANG_LAPIS_PIGMENT),
            OriginCorridor::QilianJadeSalt
        );
        assert_eq!(
            primary_origin_for_supply(SKU_MUGWORT_BATH_HERBS),
            OriginCorridor::XishanHerbGorge
        );
        assert_eq!(
            primary_origin_for_supply(SKU_LAMP_OIL),
            OriginCorridor::GrandCanalGrain
        );
        assert_eq!(
            primary_origin_for_supply(SKU_BAMBOO_PAPER),
            OriginCorridor::WestLakeTeaBamboo
        );
    }
}
