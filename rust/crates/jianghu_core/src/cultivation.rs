//! Deterministic, zero-P2W Northern Song cultivation, crafted gear (`手工装备`),
//! lossless `灵玉` inlay sockets, respec-free `经脉` meridian stances, and sect uniform data.
//!
//! Distilled from classic *《天龙八部》* character depth while strictly discarding pay-to-win
//! arms races:
//! - Every elemental Attack / Resist / Shred (`减抗`) channel is hard-capped at `4_500 bps` (45%).
//! - `心法` Heart-Method manuals advance solely through combat martial insight (no cash books).
//! - Artisan forging (`1★–6★`) never breaks items and draws exclusively from `RngStreamId::Loot`.
//! - `灵玉` sockets swap losslessly (`100%` retrievable, zero gamble destruction).
//! - `经脉` stances switch freely with zero cooldown fee.
//! - Zero bytes are added to the 100,000-agent dense SoA store.

use crate::{Element, ItemDna, RngService, RngStream, hash::StateHasher};
use serde::{Deserialize, Serialize};

/// PvE raid hard cap (`65.0%`) on every elemental Attack, Resist, and Shred channel; normalized
/// fair PvP brackets clamp to `4_500 bps` so grinding high-tier gems & `传世` drops stays exciting.
pub const ELEM_STAT_CAP_BPS: i32 = 6_500;
/// Maximum total cooldown reduction (`32.0%`).
pub const CDR_CAP_BPS: i32 = 3_200;
/// Maximum critical strike rate (`68.0%`).
pub const CRIT_CAP_BPS: i32 = 6_800;
/// Maximum `灵玉` gem synthesis rank (`一阶..=六阶`, forged 3-into-1 with zero break chance).
pub const MAX_JADE_TIER: u8 = 6;
/// Number of freely swappable `灵玉` sockets carried by each crafted or raided item.
pub const MAX_JADE_SOCKETS: usize = 3;
/// Eight classic Northern Song martial equipment slots.
pub const EQUIP_SLOT_COUNT: usize = 8;
/// Hoarding satchel capacity for raided/forged spare gear.
pub const MAX_STASH_GEAR: usize = 48;
/// Spare gems that can be carried outside equipment sockets.
pub const MAX_SPARE_JADES: usize = 48;

/// Classic five-tier zero-P2W loot rarity earned exclusively through raids, hunting, and forging.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[repr(u8)]
pub enum ItemRarity {
    #[default]
    Common = 0, // 凡品
    Fine = 1,   // 良品
    Rare = 2,   // 珍品
    Epic = 3,   // 绝品
    Mythic = 4, // 传世
}

impl ItemRarity {
    #[inline]
    pub const fn from_stars(stars: u8) -> Self {
        match stars {
            6 => Self::Mythic,
            5 => Self::Epic,
            4 => Self::Rare,
            3 => Self::Fine,
            _ => Self::Common,
        }
    }

    #[inline]
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Common => "凡品",
            Self::Fine => "良品",
            Self::Rare => "珍品",
            Self::Epic => "绝品",
            Self::Mythic => "传世",
        }
    }

    #[inline]
    pub const fn color_rgb(self) -> [f32; 3] {
        match self {
            Self::Common => [0.76, 0.74, 0.70],
            Self::Fine => [0.36, 0.84, 0.58],
            Self::Rare => [0.42, 0.72, 0.96],
            Self::Epic => [0.76, 0.56, 0.98],
            Self::Mythic => [0.98, 0.78, 0.34],
        }
    }
}

/// Graded `1阶–6阶` `灵玉` gem dropped across outposts, fortresses, dungeons, and underground palaces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct JadeGem {
    pub kind: JadeInlay,
    pub tier: u8,
}

impl JadeGem {
    #[inline]
    pub const fn new(kind: JadeInlay, tier: u8) -> Self {
        let clamped = if matches!(kind, JadeInlay::Empty) {
            0
        } else if tier < 1 {
            1
        } else if tier > MAX_JADE_TIER {
            MAX_JADE_TIER
        } else {
            tier
        };
        Self {
            kind,
            tier: clamped,
        }
    }

    #[inline]
    pub const fn is_empty(self) -> bool {
        matches!(self.kind, JadeInlay::Empty) || self.tier == 0
    }

    #[inline]
    pub fn label_short(self) -> String {
        if self.is_empty() {
            return "空槽".to_owned();
        }
        const ROMAN: [&str; 6] = ["I", "II", "III", "IV", "V", "VI"];
        let r = ROMAN[(self.tier.saturating_sub(1) as usize).min(5)];
        format!("{}{}", self.kind.short_zh(), r)
    }

    fn apply_to(self, stats: &mut ComputedStats) {
        if self.is_empty() {
            return;
        }
        // Smooth nonlinear grind reward: I=1.00x, II=1.35x, III=1.75x, IV=2.20x, V=2.70x, VI=3.25x
        const MULT_PCT: [i32; 6] = [100, 135, 175, 220, 270, 325];
        let m = MULT_PCT[(self.tier.saturating_sub(1) as usize).min(5)];
        match self.kind {
            JadeInlay::Empty => {}
            JadeInlay::ColdSpring => stats.elem[ElemAxis::Ice as usize].atk_bps += (170 * m) / 100,
            JadeInlay::CinnabarCore => {
                stats.elem[ElemAxis::Fire as usize].atk_bps += (170 * m) / 100
            }
            JadeInlay::AzureThunder => {
                stats.elem[ElemAxis::Xuan as usize].atk_bps += (170 * m) / 100
            }
            JadeInlay::BambooVenom => {
                stats.elem[ElemAxis::Poison as usize].atk_bps += (170 * m) / 100
            }
            JadeInlay::ArmorPierce => {
                for ch in &mut stats.elem {
                    ch.shred_bps += (120 * m) / 100;
                }
            }
            JadeInlay::VitalAmber => {
                stats.max_hp += (16 * m) / 100;
                stats.max_qi_x10 += (24 * m) / 100;
            }
            JadeInlay::SwiftFeather => {
                stats.crit_bps += (195 * m) / 100;
                stats.cdr_bps += (82 * m) / 100;
            }
            JadeInlay::CalmMirror => {
                for ch in &mut stats.elem {
                    ch.res_bps += (125 * m) / 100;
                }
                stats.cdr_bps += (62 * m) / 100;
            }
        }
    }
}

/// Collectible Song antiquity / raid relic hoarded for collection sets, lore, & artisan smelting.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TreasureRelic {
    pub name_zh: &'static str,
    pub provenance_zh: &'static str,
    pub rarity: ItemRarity,
    pub value_wen: u32,
}

/// Eight canonical Northern Song raidable stronghold & frontier provenance tiers driving the zero-P2W loot loop.
pub const STRONGHOLD_PROVENANCE: &[(&str, &str)] = &[
    ("黑风外哨", "哨所"),
    ("伏牛山寨", "山寨"),
    ("断碑古刹", "秘窟"),
    ("青州废堡", "孤堡"),
    ("汴渠暗城", "地牢"),
    ("昭陵地宫", "地宫"),
    ("听风凌霄堡", "峰城"),
    ("祁连月牙泉", "秘泉"),
];

/// Bounded zero-P2W `奇珍阁` curio museum collection set bonus earned by hoarding antiquities
/// from distinct Northern Song stronghold provenances (`2 / 4 / 6` unique sites).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct CurioSetBonus {
    pub unique_provenances: u8,
    pub tier_name_zh: &'static str,
    pub hp_flat: i32,
    pub elem_atk_bps: i32,
    pub crit_bps: i32,
    pub cdr_bps: i32,
}

/// Version tag embedded in deterministic JSON save snapshots (`rust/saves/hero_save.json`).
pub const SAVE_FORMAT_VERSION: u32 = 1;
/// Full world & gameplay persistence v2 format version (backward-compatible with v1 imports).
pub const SAVE_FORMAT_VERSION_V2: u32 = 2;

/// Owned serde representation of a cultivated `心法` Heart-Method manual.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedManual {
    pub id: String,
    pub rank: u8,
    pub insight: u32,
}

/// Owned serde representation of an equipped or stashed `手工装备` piece.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedItem {
    pub slot: EquipSlot,
    pub rarity: ItemRarity,
    pub name_zh: String,
    pub maker_zh: String,
    pub stars: u8,
    pub affixes: ItemAffixes,
    pub sockets: [JadeGem; MAX_JADE_SOCKETS],
    #[serde(default)]
    pub set_id: EquipSetId,
    #[serde(default)]
    pub dna: ItemDna,
}

/// Owned serde representation of a hoarded `奇珍阁` antiquity relic.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedTreasure {
    pub name_zh: String,
    pub provenance_zh: String,
    pub rarity: ItemRarity,
    pub value_wen: u32,
}

/// Number of distinct gatherable Northern Song botanical, culinary, orchard & mineral materials.
pub const MATERIAL_COUNT: usize = 17;

/// Gatherable herbs, culinary ingredients, fresh orchard fruits & forge ores.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum MaterialKind {
    Honeysuckle = 0,
    WildGinseng = 1,
    PurpleReishi = 2,
    BambooShoot = 3,
    CanalCarp = 4,
    LotusRoot = 5,
    ColdIronOre = 6,
    CinnabarOre = 7,
    SnowLotus = 8,
    CamelDate = 9,
    MuttonCut = 10,
    LongjingTea = 11,
    StarIronShard = 12,
    AmberResin = 13,
    HoneyPeach = 14,
    MandarinOrange = 15,
    SnowPear = 16,
}

impl MaterialKind {
    pub const ALL: [Self; MATERIAL_COUNT] = [
        Self::Honeysuckle,
        Self::WildGinseng,
        Self::PurpleReishi,
        Self::BambooShoot,
        Self::CanalCarp,
        Self::LotusRoot,
        Self::ColdIronOre,
        Self::CinnabarOre,
        Self::SnowLotus,
        Self::CamelDate,
        Self::MuttonCut,
        Self::LongjingTea,
        Self::StarIronShard,
        Self::AmberResin,
        Self::HoneyPeach,
        Self::MandarinOrange,
        Self::SnowPear,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::WildGinseng,
            2 => Self::PurpleReishi,
            3 => Self::BambooShoot,
            4 => Self::CanalCarp,
            5 => Self::LotusRoot,
            6 => Self::ColdIronOre,
            7 => Self::CinnabarOre,
            8 => Self::SnowLotus,
            9 => Self::CamelDate,
            10 => Self::MuttonCut,
            11 => Self::LongjingTea,
            12 => Self::StarIronShard,
            13 => Self::AmberResin,
            14 => Self::HoneyPeach,
            15 => Self::MandarinOrange,
            16 => Self::SnowPear,
            _ => Self::Honeysuckle,
        }
    }

    #[inline]
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Honeysuckle => "金银花",
            Self::WildGinseng => "野山参",
            Self::PurpleReishi => "紫云灵芝",
            Self::BambooShoot => "鲜嫩春笋",
            Self::CanalCarp => "汴河青鲤",
            Self::LotusRoot => "白莲藕节",
            Self::ColdIronOre => "寒铁矿石",
            Self::CinnabarOre => "赤铜精砂",
            Self::SnowLotus => "天山雪莲",
            Self::CamelDate => "西域胡枣",
            Self::MuttonCut => "塞外羊腿",
            Self::LongjingTea => "明前龙井",
            Self::StarIronShard => "天外陨铁",
            Self::AmberResin => "松烟琥珀",
            Self::HoneyPeach => "姑苏水蜜桃",
            Self::MandarinOrange => "洞庭蜜柑",
            Self::SnowPear => "雪花冰梨",
        }
    }

    #[inline]
    pub const fn category_zh(self) -> &'static str {
        match self {
            Self::Honeysuckle | Self::WildGinseng | Self::PurpleReishi | Self::SnowLotus => "草药",
            Self::BambooShoot
            | Self::CanalCarp
            | Self::LotusRoot
            | Self::CamelDate
            | Self::MuttonCut
            | Self::LongjingTea => "食材",
            Self::HoneyPeach | Self::MandarinOrange | Self::SnowPear => "鲜果",
            Self::ColdIronOre | Self::CinnabarOre | Self::StarIronShard | Self::AmberResin => {
                "矿材"
            }
        }
    }

    #[inline]
    pub const fn base_price_wen(self) -> u32 {
        match self {
            Self::Honeysuckle => 65,
            Self::WildGinseng => 195,
            Self::PurpleReishi => 240,
            Self::BambooShoot => 55,
            Self::CanalCarp => 95,
            Self::LotusRoot => 85,
            Self::ColdIronOre => 165,
            Self::CinnabarOre => 185,
            Self::SnowLotus => 340,
            Self::CamelDate => 110,
            Self::MuttonCut => 145,
            Self::LongjingTea => 220,
            Self::StarIronShard => 380,
            Self::AmberResin => 175,
            Self::HoneyPeach => 75,
            Self::MandarinOrange => 82,
            Self::SnowPear => 72,
        }
    }

    #[inline]
    pub const fn color_rgb(self) -> [f32; 3] {
        match self {
            Self::Honeysuckle => [0.96, 0.88, 0.36],
            Self::WildGinseng => [0.92, 0.76, 0.44],
            Self::PurpleReishi => [0.76, 0.42, 0.94],
            Self::BambooShoot => [0.44, 0.86, 0.42],
            Self::CanalCarp => [0.36, 0.82, 0.94],
            Self::LotusRoot => [0.96, 0.68, 0.78],
            Self::ColdIronOre => [0.56, 0.72, 0.88],
            Self::CinnabarOre => [0.94, 0.40, 0.24],
            Self::SnowLotus => [0.84, 0.95, 1.0],
            Self::CamelDate => [0.82, 0.34, 0.18],
            Self::MuttonCut => [0.86, 0.44, 0.34],
            Self::LongjingTea => [0.42, 0.76, 0.38],
            Self::StarIronShard => [0.64, 0.74, 0.96],
            Self::AmberResin => [0.92, 0.66, 0.22],
            Self::HoneyPeach => [0.96, 0.54, 0.62],
            Self::MandarinOrange => [0.98, 0.62, 0.16],
            Self::SnowPear => [0.92, 0.88, 0.56],
        }
    }

    /// Regional arbitrage price in Northern Song copper (`文`), driven by origin scarcity & daily flux.
    pub fn regional_price_wen(self, region_u8: u8, daily_flux_bps: u16) -> u32 {
        let mult_bps: u32 = match (self, region_u8) {
            (Self::Honeysuckle | Self::WildGinseng | Self::PurpleReishi, 0) => 15_500,
            (Self::Honeysuckle | Self::WildGinseng | Self::PurpleReishi, 1) => 8_500,
            (Self::Honeysuckle | Self::WildGinseng | Self::PurpleReishi, 3) => 13_500,
            (Self::CanalCarp | Self::LotusRoot, 2) => 8_000,
            (Self::CanalCarp | Self::LotusRoot, 0) => 14_500,
            (Self::CanalCarp | Self::LotusRoot, 3) => 15_000,
            (Self::BambooShoot, 0 | 2) => 13_500,
            (Self::BambooShoot, 1) => 8_500,
            (Self::ColdIronOre | Self::CinnabarOre | Self::StarIronShard, 0) => 15_000,
            (Self::ColdIronOre | Self::CinnabarOre | Self::StarIronShard, 3) => 9_000,
            (Self::CinnabarOre | Self::PurpleReishi | Self::WildGinseng | Self::AmberResin, 4) => {
                16_000
            }
            (Self::CanalCarp | Self::LotusRoot | Self::LongjingTea, 4) => 14_200,
            (
                Self::WildGinseng
                | Self::PurpleReishi
                | Self::CanalCarp
                | Self::ColdIronOre
                | Self::SnowLotus
                | Self::LongjingTea
                | Self::StarIronShard,
                5,
            ) => 17_600,
            (
                Self::Honeysuckle
                | Self::BambooShoot
                | Self::LotusRoot
                | Self::CinnabarOre
                | Self::CamelDate
                | Self::MuttonCut
                | Self::AmberResin,
                5,
            ) => 15_400,
            (
                Self::WildGinseng
                | Self::PurpleReishi
                | Self::CanalCarp
                | Self::Honeysuckle
                | Self::MuttonCut
                | Self::LongjingTea,
                6,
            ) => 16_800,
            (Self::ColdIronOre | Self::CinnabarOre | Self::StarIronShard, 6) => 8_800,
            (
                Self::CanalCarp
                | Self::LotusRoot
                | Self::BambooShoot
                | Self::Honeysuckle
                | Self::LongjingTea,
                7,
            ) => 17_800,
            (Self::SnowLotus | Self::CamelDate | Self::MuttonCut | Self::AmberResin, 7) => 8_400,
            (Self::ColdIronOre | Self::CinnabarOre, 7) => 8_200,
            (Self::HoneyPeach | Self::MandarinOrange | Self::SnowPear, 8) => 8_200,
            (Self::HoneyPeach | Self::MandarinOrange | Self::SnowPear, 5..=7) => 16_800,
            (Self::SnowLotus | Self::StarIronShard | Self::MuttonCut, 8) => 17_400,
            _ => 11_000,
        };
        let swing = 9_200 + ((daily_flux_bps as u32 + (self as u32) * 379) % 1_600);
        let raw = (self.base_price_wen() * mult_bps) / 10_000;
        ((raw * swing) / 10_000).max(25)
    }
}

/// Ten authentic Northern Song culinary dishes & herbal alchemy recipes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum RecipeId {
    SteamedCarp = 0,
    LotusBambooSoup = 1,
    ReishiElixir = 2,
    GinsengHotpot = 3,
    DongpoPork = 4,
    MuttonStew = 5,
    SnowLotusDew = 6,
    CrabStuffedOrange = 7,
    LongjingTeaPot = 8,
    NineTurnPill = 9,
}

impl RecipeId {
    pub const ALL: [Self; 10] = [
        Self::SteamedCarp,
        Self::LotusBambooSoup,
        Self::ReishiElixir,
        Self::GinsengHotpot,
        Self::DongpoPork,
        Self::MuttonStew,
        Self::SnowLotusDew,
        Self::CrabStuffedOrange,
        Self::LongjingTeaPot,
        Self::NineTurnPill,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::LotusBambooSoup,
            2 => Self::ReishiElixir,
            3 => Self::GinsengHotpot,
            4 => Self::DongpoPork,
            5 => Self::MuttonStew,
            6 => Self::SnowLotusDew,
            7 => Self::CrabStuffedOrange,
            8 => Self::LongjingTeaPot,
            9 => Self::NineTurnPill,
            _ => Self::SteamedCarp,
        }
    }

    #[inline]
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::SteamedCarp => "清蒸汴河鲤",
            Self::LotusBambooSoup => "竹笋莲藕羹",
            Self::ReishiElixir => "灵芝回春散",
            Self::GinsengHotpot => "山参滋补煲",
            Self::DongpoPork => "东坡焖肉",
            Self::MuttonStew => "胡椒羊肉汤",
            Self::SnowLotusDew => "雪莲玉露饮",
            Self::CrabStuffedOrange => "蟹酿橙",
            Self::LongjingTeaPot => "龙井点茶",
            Self::NineTurnPill => "九转还魂丹",
        }
    }

    #[inline]
    pub const fn ingredients(self) -> (MaterialKind, MaterialKind) {
        match self {
            Self::SteamedCarp => (MaterialKind::CanalCarp, MaterialKind::BambooShoot),
            Self::LotusBambooSoup => (MaterialKind::LotusRoot, MaterialKind::BambooShoot),
            Self::ReishiElixir => (MaterialKind::PurpleReishi, MaterialKind::Honeysuckle),
            Self::GinsengHotpot => (MaterialKind::WildGinseng, MaterialKind::CanalCarp),
            Self::DongpoPork => (MaterialKind::MuttonCut, MaterialKind::BambooShoot),
            Self::MuttonStew => (MaterialKind::MuttonCut, MaterialKind::CamelDate),
            Self::SnowLotusDew => (MaterialKind::SnowLotus, MaterialKind::Honeysuckle),
            Self::CrabStuffedOrange => (MaterialKind::CanalCarp, MaterialKind::CamelDate),
            Self::LongjingTeaPot => (MaterialKind::LongjingTea, MaterialKind::LotusRoot),
            Self::NineTurnPill => (MaterialKind::SnowLotus, MaterialKind::PurpleReishi),
        }
    }

    #[inline]
    pub const fn buff_label_zh(self) -> &'static str {
        match self {
            Self::SteamedCarp => "饱腹 · 气血+60",
            Self::LotusBambooSoup => "清韵 · 内力充沛",
            Self::ReishiElixir => "丹元 · 四象+3%",
            Self::GinsengHotpot => "龙马 · 全能增幅",
            Self::DongpoPork => "豪气 · 气血+85",
            Self::MuttonStew => "御寒 · 抗性+5%",
            Self::SnowLotusDew => "冰心 · 调息+4%",
            Self::CrabStuffedOrange => "雅宴 · 会心+5%",
            Self::LongjingTeaPot => "澄明 · 轻功减耗",
            Self::NineTurnPill => "仙丹 · 气血内力全满",
        }
    }
}

/// Deterministic traveler pantry, culinary/lodging buffs, and regional trade ledger (zero SoA cost).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeroPantry {
    pub counts: [u16; MATERIAL_COUNT],
    pub dishes_cooked: u32,
    pub lodging_nights: u32,
    pub trade_profit_wen: u32,
    pub meal_buff_ticks: u16,
    pub rest_buff_ticks: u16,
    #[serde(default)]
    pub clues_found: u8,
    #[serde(default)]
    pub cases_solved: u8,
    /// Paid visits at Zhang’s Qinghe counter. Old character saves start at zero.
    #[serde(default)]
    pub lotus_receipts: u16,
}

impl HeroPantry {
    pub const fn starter() -> Self {
        Self {
            counts: [2, 1, 1, 2, 1, 1, 2, 1, 1, 2, 2, 1, 1, 1, 2, 2, 1],
            dishes_cooked: 0,
            lodging_nights: 0,
            trade_profit_wen: 0,
            meal_buff_ticks: 0,
            rest_buff_ticks: 0,
            clues_found: 0,
            cases_solved: 0,
            lotus_receipts: 0,
        }
    }

    #[inline]
    pub fn add(&mut self, kind: MaterialKind, qty: u16) {
        let slot = &mut self.counts[kind as usize];
        *slot = slot.saturating_add(qty).min(999);
    }

    #[inline]
    pub fn can_cook(&self, r: RecipeId) -> bool {
        let (a, b) = r.ingredients();
        if a == b {
            self.counts[a as usize] >= 2
        } else {
            self.counts[a as usize] >= 1 && self.counts[b as usize] >= 1
        }
    }

    pub fn consume_for_recipe(&mut self, r: RecipeId) -> bool {
        if !self.can_cook(r) {
            return false;
        }
        let (a, b) = r.ingredients();
        self.counts[a as usize] -= 1;
        self.counts[b as usize] -= 1;
        self.dishes_cooked = self.dishes_cooked.saturating_add(1);
        self.meal_buff_ticks = 3_600;
        true
    }
}

/// Owned serde representation of `HeroBuild` for deterministic lossless JSON persistence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedHeroBuild {
    pub uniform: HeroUniformId,
    pub stance: MeridianStance,
    pub manuals: Vec<SavedManual>,
    pub gear: Vec<SavedItem>,
    pub spare_jades: Vec<JadeGem>,
    pub stash_gear: Vec<SavedItem>,
    pub treasures: Vec<SavedTreasure>,
    pub copper_wen: u32,
    pub reforge_count: u32,
    pub fuse_count: u32,
    #[serde(default)]
    pub pantry: HeroPantry,
    #[serde(default)]
    pub menpai: MenpaiId,
    #[serde(default)]
    pub weapon_class: WeaponClass,
}

/// Persisted player world coordinates, pose, vitals, and combat gauges (Save v2).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedPlayerWorldState {
    pub x_mm: i32,
    pub z_mm: i32,
    pub elevation_mm: i32,
    pub vel_x_mm: i32,
    pub vel_y_mm: i32,
    pub vel_z_mm: i32,
    pub yaw_u16: u16,
    pub move_yaw_u16: u16,
    pub floor_level: u8,
    pub on_rooftop: bool,
    pub air_jumps_used: u8,
    pub hp: i32,
    pub max_hp: i32,
    pub qi_x10: i32,
    pub max_qi_x10: i32,
    pub rage_bps: u16,
    pub fury_ramp_stacks: u8,
    pub fury_ramp_timer: u16,
    pub combo_hits: u32,
    pub combo_timer: u16,
    pub last_dc_count: u32,
    pub mounted_horse_idx: Option<u8>,
}

/// Persisted world region, solar calendar, weather, festival, and world-switch state (Save v2).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedWorldProgress {
    pub active_region: u8,
    pub day_count: u16,
    pub solar_hour_bps: u16,
    pub daily_market_flux_bps: u16,
    pub crime_heat_bps: i32,
    pub node_harvested: Vec<bool>,
    pub maze_levers_pulled: u8,
    pub pressure_plates_active: u8,
    pub signal_beacons_lit: u8,
    pub tomb_braziers_lit: u8,
    pub windows_breached_total: u32,
    pub keg_explosions_total: u32,
    pub activities_performed_mask: u16,
    pub menpai_cd_ticks: u16,
    pub deck_active_page: u8,
    pub deck_active_slot: u8,
    pub deck_empowered: bool,
    pub deck_cooldowns: Vec<u16>,
    pub last_local_receipt: u16,
    pub counter_plated: bool,
    pub weather_season: u8,
    pub weather_regime: u8,
    pub weather_ambient_temp_c_tenths: i16,
    pub weather_precip_bps: u16,
    pub weather_fog_density_bps: u16,
    pub weather_wetness_bps: u16,
    pub weather_snow_cover_bps: u16,
    pub weather_wind_x_bps: i16,
    pub weather_wind_z_bps: i16,
    pub weather_next_transition_ticks: u32,
    pub weather_transitions_total: u32,
    pub weather_manual_override_ticks: u32,
    pub festival_active: u8,
    pub festival_celebrated_mask: u8,
    pub festival_transitions_total: u32,
    pub festival_manual_override_ticks: u32,
    pub festival_selected_blessing: u8,
    pub festival_wishes_launched_total: u32,
    pub festival_boat_boarded_idx: Option<u8>,
    pub festival_boat_ride_ticks: u32,
    pub festival_boat_rides_completed: u32,
    pub festival_chabaixi_stage: u8,
    pub festival_chabaixi_foam_bps: u16,
    pub festival_chabaixi_wins: u32,
    pub festival_chabaixi_reputation: u32,
    pub festival_chabaixi_pattern_idx: u8,
    pub skill_casts_total: u32,
    pub reactions_triggered_total: u32,
    pub ultimates_cast_total: u32,
    pub boss_telegraphs_fired: u32,
    pub boss_telegraphs_deflected: u32,
    pub substance_reactions_total: u32,
    pub next_id: u32,
}

/// Persisted M34/M88 Underground Tomb-City state (regenerated deterministically from seed+site+run).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedTombState {
    pub active_inside: bool,
    pub site: u8,
    pub run_index: u32,
    pub layout_revision: u32,
    pub return_x_mm: i32,
    pub return_z_mm: i32,
    pub run_counts: [u32; 6],
    pub total_clears: u32,
    pub secret_luck_bps: u16,
    pub puzzles_solved: Vec<bool>,
    pub gates_opened: Vec<bool>,
    pub chests_opened: Vec<bool>,
    pub mirror_octants: [u8; 3],
    pub seal_unlocked: bool,
    pub relic_vault_claimed: bool,
    pub boss_alive: bool,
    pub boss_hp: i32,
    pub boss_poise: i32,
    pub boss_phase: u8,
    pub boss_defeated_this_run: bool,
    pub guards_alive: Vec<bool>,
    pub guards_hp: Vec<i32>,
}

/// Persisted M95 single Imperial Bounty contract.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedBountyContract {
    pub contract_id: u32,
    pub kind: u8,
    pub rank: u8,
    pub target_region: u8,
    pub status: u8,
    pub progress_cur: u8,
    pub progress_req: u8,
    pub reward_wen: u32,
    pub reward_rep_bps: u16,
}

/// Persisted M95 Imperial Bounty & Merchant Guild Commission Board ledger.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedBountyBoard {
    pub contracts: Vec<SavedBountyContract>,
    pub active_slot: Option<u8>,
    pub next_contract_id: u32,
    pub completed_total: u32,
    pub total_bounty_wen: u32,
    pub guild_reputation_bps: u16,
    pub board_refresh_epoch: u32,
}

/// Persisted M92 Seasonal Song Tavern Banquet & Imperial Culinary Tournament ledger.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedBanquetState {
    pub venue: u8,
    pub phase: u8,
    pub course_scores_bps: [u16; 3],
    pub last_companion_bonus_bps: u16,
    pub last_rank: u8,
    pub last_avg_score_bps: u16,
    pub tournaments_completed: u32,
    pub imperial_titles_won: u32,
    pub heirloom_bitmask: u8,
}

/// Persisted M90 Song Culinary Mastery & M39 Gastronomy stock ledger.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedCulinaryState {
    pub stage: u8,
    pub active_specialty_id: u8,
    pub heat_cursor_bps: u16,
    pub heat_rising: bool,
    pub session_freshness_bps: u16,
    pub session_heat_mastery_bps: u16,
    pub session_plating_mastery_bps: u16,
    pub tavern_reputation_bps: u16,
    pub mastered_dishes_mask: u8,
    pub sessions_completed_total: u32,
    pub divine_dishes_total: u32,
    pub copper_earned_total: u64,
    pub last_sensory_score: u8,
    pub last_grade: u8,
    pub gastronomy_raw_stock: Vec<u16>,
    pub gastronomy_freshness_bps: Vec<u16>,
    pub gastronomy_dish_stock: Vec<u16>,
    pub gastronomy_dishes_cooked_total: u64,
    pub gastronomy_dishes_served_total: u64,
    pub gastronomy_guild_kitchen_copper: u32,
    pub gastronomy_player_culinary_rank: u8,
}

/// Persisted M89 single Companion Squad member state.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedCompanionMember {
    pub id: u8,
    pub recruited: bool,
    pub x_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub hp: i32,
    pub qi: i32,
    pub affinity_bps: u16,
    pub combo_cooldown_ticks: u16,
    pub region: u8,
}

/// Persisted M89 Companion Squad Co-op AI ledger.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedCompanionSquad {
    pub members: Vec<SavedCompanionMember>,
    pub order: u8,
    pub combos_executed_total: u32,
    pub total_combo_damage: u64,
    pub region_syncs_total: u32,
    pub banter_count: u32,
    pub aegis_safe_steps: u64,
}

/// Persisted M110 Story Encounters & M41 Culinary Biopic ledger.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedStoryLedger {
    pub resolved_encounters_mask: u32,
    pub total_reputation_delta: i32,
    pub choices_made_total: u32,
    pub last_encounter_id: u8,
    pub last_choice_idx: u8,
    pub last_outcome_code: u8,
    pub outcome_flags_mask: u64,
    pub biopic_current_act: u8,
    pub biopic_frontiers_conquered_mask: u8,
    pub biopic_vaults_raided_mask: u8,
    pub biopic_cookers_owned_mask: u8,
    pub biopic_tricks_learned_mask: u8,
    pub biopic_reputation_fame: u32,
    pub biopic_married_to_spouse: bool,
    pub biopic_decadent_banquet_won: bool,
    pub biopic_duree_depth_bps: u32,
}

/// Settled roadside combat in a V2 world. Active encounters are transient.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedRoadCombat {
    pub coach_rescued: bool,
    pub dry_rations: u8,
    pub live_ambushes_cleared: u32,
}

/// Persisted M80 Legend Gauntlet, M81 Squads Lairs, M83 Citadel Raid, and M73 Transit ledgers.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedRaidsState {
    pub active_legend_boss: Option<u8>,
    pub legend_defeated_mask: u8,
    pub legend_duels_cleared: u32,
    pub legend_boss_hp: Vec<i32>,
    pub legend_boss_poise: Vec<i32>,
    pub legend_boss_phase: Vec<u8>,
    pub legend_boss_engaged: Vec<bool>,
    pub legend_boss_clears: Vec<u16>,
    pub act_focus_bps: u16,
    pub act_perfect_deflects_total: u32,
    pub act_mikiri_counters_total: u32,
    pub act_sweep_vaults_total: u32,
    pub act_shadow_clones_total: u32,
    pub act_see_throughs_total: u32,
    pub act_deathblows_total: u32,
    pub active_lair: Option<u8>,
    pub lairs_awakened_mask: u8,
    pub total_squad_kills: u32,
    pub total_shields_broken: u32,
    pub total_cover_destroyed: u32,
    pub guard_hp: Vec<i32>,
    pub guard_awake: Vec<bool>,
    pub cover_broken: Vec<bool>,
    pub citadel_floor: u8,
    pub citadel_barred_gate_loop_open: bool,
    pub citadel_secret_tomb_portal_open: bool,
    pub citadel_set_pieces_collected: u8,
    pub citadel_balconies_shattered_total: u32,
    pub citadel_shortcuts_used_total: u32,
    pub citadel_vaults_looted_total: u32,
    pub citadel_balcony_hp: Vec<i32>,
    pub citadel_balcony_collapsed: Vec<bool>,
    pub citadel_shortcut_unlocked: Vec<bool>,
    pub citadel_chest_opened: Vec<bool>,
    pub citadel_boss_hp: i32,
    pub citadel_boss_posture: i32,
    pub citadel_boss_phase: u8,
    pub citadel_boss_awakened: bool,
    pub citadel_boss_defeated: bool,
    pub transit_escorts_completed: u32,
    pub transit_escort_ambushes_repelled: u32,
    pub transit_escort_rewards_wen: u64,
    pub transit_arbitrage_trades_completed: u32,
    pub transit_arbitrage_profit_wen: u64,
    pub transit_convoy_passages_taken: u32,
    /// Older V2 files have no record of road combat. Omit the field until
    /// the first settlement so an untouched world retains its encoding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub road_combat: Option<SavedRoadCombat>,
}

/// Persisted M105 single chapter progress record.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedCampaignChapter {
    pub started: bool,
    pub completed: bool,
    pub objective_counts: [u16; 3],
    pub completed_tick: u64,
}

/// Persisted M105 active relief contract on a circuit crisis node.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedCircuitReliefContract {
    pub contract_id: u32,
    pub circuit_id: u8,
    pub crisis_kind: u8,
    pub required_grain_units: u32,
    pub required_salt_units: u32,
    pub required_arrests: u16,
    pub escrow_total_wen: u64,
    pub escrow_remaining_wen: u64,
    pub resolved: bool,
}

/// Persisted M105 per-circuit crisis node (preserving exact mass/coin conservation).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedCircuitCrisisNode {
    pub circuit_id: u8,
    pub active_crisis: Option<u8>,
    pub severity_bps: u16,
    pub price_mult_bps: u32,
    pub convoy_delay_ticks: u32,
    pub grain_deficit_units: u32,
    pub grain_stock_units: u64,
    pub grain_delivered_relief: u64,
    pub salt_stock_units: u64,
    pub smuggler_hoard_salt: u64,
    pub salt_delivered_relief: u64,
    pub smuggling_arrests_done: u16,
    pub ever_affected: bool,
    pub resolved_count: u16,
    pub active_contract: Option<SavedCircuitReliefContract>,
}

/// Persisted M105 Living Campaign (8-chapter biopic DAG + 23-circuit crisis conservation engine).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedLivingCampaign {
    pub campaign_tick: u64,
    pub current_region: u8,
    pub completed_chapters_mask: u8,
    pub visited_regions_mask: u32,
    pub total_copper_wen: u64,
    pub total_reputation: u32,
    pub heirlooms_unlocked_mask: u8,
    pub actions_accepted: u32,
    pub chapters: Vec<SavedCampaignChapter>,
    pub crisis_tick: u64,
    pub imperial_granary_grain: u64,
    pub player_caravan_grain: u64,
    pub imperial_salt_depot: u64,
    pub player_caravan_salt: u64,
    pub imperial_relief_treasury_wen: u64,
    pub escrowed_contract_wen: u64,
    pub player_copper_wen: u64,
    pub initial_total_grain_units: u64,
    pub initial_total_salt_units: u64,
    pub initial_total_copper_wen: u64,
    pub next_contract_id: u32,
    pub crises_triggered_total: u32,
    pub crises_resolved_total: u32,
    pub propagation_events_total: u32,
    pub circuits: Vec<SavedCircuitCrisisNode>,
    pub ticks_elapsed: u64,
    pub last_propagation_tick: u64,
    pub auto_crisis_seed_cursor: u32,
}

/// Persisted M106 Outer Wave 4–5B Frontier Bosses & Secret Underground Crypts ledger.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedOuterBossesCrypts {
    pub active_boss_idx: Option<u8>,
    pub active_crypt_idx: Option<u8>,
    pub active_crypt_room_idx: u8,
    pub return_x_mm: i32,
    pub return_z_mm: i32,
    pub return_elev_mm: i32,
    pub bosses_defeated_mask: u16,
    pub crypts_discovered_mask: u16,
    pub crypts_cleared_mask: u16,
    pub total_outer_boss_kills: u32,
    pub total_crypt_clears: u32,
    pub total_crypt_props_broken: u32,
    pub boss_hp: Vec<i32>,
    pub boss_poise: Vec<i32>,
    pub boss_phase: Vec<u8>,
    pub boss_engaged: Vec<bool>,
    pub boss_defeated: Vec<bool>,
    pub crypt_discovered: Vec<bool>,
    pub crypt_cleared: Vec<bool>,
    pub crypt_rooms_cleared_mask: Vec<u8>,
    pub crypt_props_broken_count: Vec<u16>,
}

/// Persisted M49 Imperial Academy & Narrative Life Examination ledger.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedNarrativeExam {
    #[serde(default)]
    pub passed_invariants_mask: u8,
    #[serde(default)]
    pub latest_score_bps: u16,
    #[serde(default)]
    pub best_score_bps: u16,
    #[serde(default)]
    pub exams_completed: u32,
    #[serde(default)]
    pub reputation_awarded_total: u32,
    #[serde(default)]
    pub stipend_awarded_wen: u32,
    #[serde(default)]
    pub venues_completed_mask: u8,
    #[serde(default)]
    pub title_rank: u8,
    #[serde(default)]
    pub last_exam_tick: u64,
    #[serde(default)]
    pub last_venue: u8,
    #[serde(default)]
    pub last_exam_hash_lo: u64,
}

/// Complete Save v2 world & gameplay persistence payload embedded in `SaveSnapshot::world_v2`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldSaveSnapshot {
    #[serde(default)]
    pub world_state_hash_hex: String,
    pub rng: RngService,
    #[serde(default)]
    pub world: SavedWorldProgress,
    #[serde(default)]
    pub player: SavedPlayerWorldState,
    #[serde(default)]
    pub tomb: SavedTombState,
    #[serde(default)]
    pub bounties: SavedBountyBoard,
    #[serde(default)]
    pub banquet: SavedBanquetState,
    #[serde(default)]
    pub culinary: SavedCulinaryState,
    #[serde(default)]
    pub companions: SavedCompanionSquad,
    #[serde(default)]
    pub story: SavedStoryLedger,
    #[serde(default)]
    pub raids: SavedRaidsState,
    #[serde(default)]
    pub living_campaign: SavedLivingCampaign,
    #[serde(default)]
    pub outer_bosses: SavedOuterBossesCrypts,
    #[serde(default)]
    pub narrative_exam: SavedNarrativeExam,
}

/// Deterministic JSON snapshot of player cultivation, raid progression, looted chests,
/// and (when `format_version == SAVE_FORMAT_VERSION_V2`) full world & gameplay state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveSnapshot {
    pub format_version: u32,
    pub world_seed: u64,
    pub tick: u64,
    pub player_kills: u32,
    pub raid_tier: u16,
    pub raid_clears: u32,
    pub chest_opened: Vec<bool>,
    pub hero_build: SavedHeroBuild,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world_v2: Option<WorldSaveSnapshot>,
}

impl SaveSnapshot {
    // Character and world data are bounded. Refuse oversized or growing slot files.
    const MAX_BYTES: u64 = 1 << 20;

    #[inline]
    pub const fn is_world_v2(&self) -> bool {
        self.format_version == SAVE_FORMAT_VERSION_V2 && self.world_v2.is_some()
    }

    pub fn to_json_pretty(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| format!("serialize save failed: {e}"))
    }

    pub fn from_json(raw: &str) -> Result<Self, String> {
        let snap: Self =
            serde_json::from_str(raw).map_err(|e| format!("parse save failed: {e}"))?;
        match snap.format_version {
            SAVE_FORMAT_VERSION => Ok(snap),
            SAVE_FORMAT_VERSION_V2 if snap.world_v2.is_some() => Ok(snap),
            SAVE_FORMAT_VERSION_V2 => {
                Err("malformed v2 save snapshot: missing world_v2 payload".to_owned())
            }
            other => Err(format!(
                "unsupported save version {} (expected {} or {})",
                other, SAVE_FORMAT_VERSION, SAVE_FORMAT_VERSION_V2
            )),
        }
    }

    pub fn write_to_path(&self, path: &std::path::Path) -> Result<(), String> {
        use std::io::Write;
        let json = self.to_json_pretty()?;
        if json.len() as u64 > Self::MAX_BYTES {
            return Err("save exceeds slot size limit".to_owned());
        }
        let mut sibling = path.file_name().ok_or("invalid slot path")?.to_owned();
        sibling.push(".pending");
        let staging = path.with_file_name(sibling);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create save dir failed: {e}"))?;
        }
        // Never truncate a valid slot or take over another writer's staging file.
        let mut out = std::fs::File::create_new(&staging)
            .map_err(|e| format!("create staging file failed: {e}"))?;
        let written = out.write_all(json.as_bytes()).and_then(|()| out.sync_all());
        drop(out);
        if let Err(e) = written.and_then(|()| std::fs::rename(&staging, path)) {
            let _ = std::fs::remove_file(&staging);
            return Err(format!("replace save failed: {e}"));
        }
        Ok(())
    }

    pub fn read_from_path(path: &std::path::Path) -> Result<Self, String> {
        use std::io::Read;
        let mut raw = String::new();
        std::fs::File::open(path)
            .and_then(|f| f.take(Self::MAX_BYTES + 1).read_to_string(&mut raw))
            .map_err(|e| format!("read save failed: {e}"))?;
        if raw.len() as u64 > Self::MAX_BYTES {
            return Err("save exceeds slot size limit".to_owned());
        }
        Self::from_json(&raw)
    }
}

fn intern_maker_or_provenance_zh(raw: &str) -> &'static str {
    for &(site, _) in STRONGHOLD_PROVENANCE {
        if raw == site {
            return site;
        }
    }
    match raw {
        "欧冶诚" => "欧冶诚",
        "宋文德" => "宋文德",
        "苏怀远" => "苏怀远",
        "行者亲铸" => "行者亲铸",
        "清河酒楼" => "清河酒楼",
        "悬案告破" => "悬案告破",
        "玄铁打铁铺" => "玄铁打铁铺",
        "姑苏桃花坞" => "姑苏桃花坞",
        "地宫秘藏" => "地宫秘藏",
        "地宫主陵" => "地宫主陵",
        "日晷玄玉秘库" => "日晷玄玉秘库",
        "传世地宫遗珍" => "传世地宫遗珍",
        "地宫主陵遗珍" => "地宫主陵遗珍",
        _ => "江湖旧藏",
    }
}

fn intern_treasure_name_zh(raw: &str) -> &'static str {
    match raw {
        "昭陵蟠龙玉圭" => "昭陵蟠龙玉圭",
        "昭陵金缕玉匣印" => "昭陵金缕玉匣印",
        "清明漕运玉玺" => "清明漕运玉玺",
        "昭陵星宿玉圭" => "昭陵星宿玉圭",
        "秘色青瓷莲盏" => "秘色青瓷莲盏",
        "前朝海兽铜镜" => "前朝海兽铜镜",
        "西夏鎏金兵符" => "西夏鎏金兵符",
        "敦煌飞天残卷" => "敦煌飞天残卷",
        "南海夜明鲛珠" => "南海夜明鲛珠",
        "雁门玄铁残令" => "雁门玄铁残令",
        "黑风寨密账" => "黑风寨密账",
        "西夏鎏金残印" => "西夏鎏金残印",
        "凌霄镇关虎符" => "凌霄镇关虎符",
        "定窑白釉刻花瓶" => "定窑白釉刻花瓶",
        "楼兰织锦残幅" => "楼兰织锦残幅",
        "武当七星古剑匣" => "武当七星古剑匣",
        "焦尾断纹古琴" => "焦尾断纹古琴",
        "汴京清明长卷摹本" => "汴京清明长卷摹本",
        "天山寒玉如意" => "天山寒玉如意",
        "赤铜八卦炼丹鼎" => "赤铜八卦炼丹鼎",
        "玄甲镇陵枪" => "玄甲镇陵枪",
        "玄冥冰魄扇" => "玄冥冰魄扇",
        "赤焰苍龙剑" => "赤焰苍龙剑",
        "镇岳方天画戟" => "镇岳方天画戟",
        _ => "前朝古器",
    }
}

/// Four classic bounded elemental axes (`冰 / 火 / 玄 / 毒`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum ElemAxis {
    Ice = 0,
    Fire = 1,
    Xuan = 2,
    Poison = 3,
}

impl ElemAxis {
    pub const ALL: [Self; 4] = [Self::Ice, Self::Fire, Self::Xuan, Self::Poison];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v % 4 {
            0 => Self::Ice,
            1 => Self::Fire,
            2 => Self::Xuan,
            _ => Self::Poison,
        }
    }

    #[inline]
    pub const fn from_element(el: Element) -> Self {
        match el {
            Element::Frost => Self::Ice,
            Element::Fire => Self::Fire,
            Element::Thunder | Element::Meridian | Element::Qi => Self::Xuan,
            Element::Wind | Element::Steel | Element::Iron => Self::Poison,
        }
    }

    #[inline]
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Ice => "冰",
            Self::Fire => "火",
            Self::Xuan => "玄",
            Self::Poison => "毒",
        }
    }

    #[inline]
    pub const fn color_rgb(self) -> [f32; 3] {
        match self {
            Self::Ice => [0.42, 0.84, 0.98],
            Self::Fire => [0.96, 0.44, 0.24],
            Self::Xuan => [0.76, 0.62, 0.98],
            Self::Poison => [0.36, 0.86, 0.62],
        }
    }
}

/// Bounded integer Attack / Resist / Shred (`减抗`) values for a single elemental axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElemTriple {
    pub atk_bps: i32,
    pub res_bps: i32,
    pub shred_bps: i32,
}

impl ElemTriple {
    #[inline]
    pub const fn clamped(self) -> Self {
        Self {
            atk_bps: clamp_i32(self.atk_bps, 0, ELEM_STAT_CAP_BPS),
            res_bps: clamp_i32(self.res_bps, 0, ELEM_STAT_CAP_BPS),
            shred_bps: clamp_i32(self.shred_bps, 0, ELEM_STAT_CAP_BPS),
        }
    }

    /// Integer-only elemental damage multiplier in basis points (`5_500..=15_000`).
    ///
    /// Shred (`减抗`) counters resistance and grants at most `+15%` vulnerability past zero so
    /// combat skill, delay-cancels, and deflects always stay decisive.
    #[inline]
    pub const fn damage_multiplier_bps(
        attacker_atk_bps: i32,
        attacker_shred_bps: i32,
        target_res_bps: i32,
    ) -> i32 {
        let atk = clamp_i32(attacker_atk_bps, 0, ELEM_STAT_CAP_BPS);
        let shred = clamp_i32(attacker_shred_bps, 0, ELEM_STAT_CAP_BPS);
        let res = clamp_i32(target_res_bps, 0, ELEM_STAT_CAP_BPS);
        let eff_res = clamp_i32(res - shred, -1_500, ELEM_STAT_CAP_BPS);
        let offensive = 10_000 + (atk * 65) / 100;
        let scaled = (offensive as i64 * (10_000 - eff_res) as i64) / 10_000;
        clamp_i32(scaled as i32, 5_500, 15_000)
    }
}

/// Heart-Method cultivation manual (`心法`) ranked up purely through martial combat insight.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct XinfaManual {
    pub id: &'static str,
    pub name_zh: &'static str,
    pub school_zh: &'static str,
    pub axis: ElemAxis,
    pub rank: u8,
    pub insight: u32,
}

impl XinfaManual {
    pub const MAX_RANK: u8 = 10;

    #[inline]
    pub const fn insight_to_next(&self) -> u32 {
        90 + (self.rank as u32) * 70
    }

    /// Adds combat insight EXP and advances rank deterministically; returns `true` on breakthrough.
    pub fn gain_insight(&mut self, amount: u32) -> bool {
        if self.rank >= Self::MAX_RANK || amount == 0 {
            return false;
        }
        self.insight = self.insight.saturating_add(amount);
        let mut leveled = false;
        while self.rank < Self::MAX_RANK {
            let need = self.insight_to_next();
            if self.insight >= need {
                self.insight -= need;
                self.rank += 1;
                leveled = true;
            } else {
                break;
            }
        }
        if self.rank >= Self::MAX_RANK {
            self.insight = 0;
        }
        leveled
    }
}

/// Eight classic Northern Song martial equipment slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum EquipSlot {
    Weapon = 0,
    Robe = 1,
    Headgear = 2,
    Bracers = 3,
    Belt = 4,
    Boots = 5,
    Pendant = 6,
    Codex = 7,
}

impl EquipSlot {
    pub const ALL: [Self; EQUIP_SLOT_COUNT] = [
        Self::Weapon,
        Self::Robe,
        Self::Headgear,
        Self::Bracers,
        Self::Belt,
        Self::Boots,
        Self::Pendant,
        Self::Codex,
    ];

    #[inline]
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Weapon => "兵刃",
            Self::Robe => "锦袍",
            Self::Headgear => "冠笠",
            Self::Bracers => "护腕",
            Self::Belt => "腰带",
            Self::Boots => "履靴",
            Self::Pendant => "玉佩",
            Self::Codex => "典籍",
        }
    }
}

/// Freely swappable, non-breakable behavior/stat `灵玉` inlay gem.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum JadeInlay {
    #[default]
    Empty = 0,
    ColdSpring = 1,
    CinnabarCore = 2,
    AzureThunder = 3,
    BambooVenom = 4,
    ArmorPierce = 5,
    VitalAmber = 6,
    SwiftFeather = 7,
    CalmMirror = 8,
}

impl JadeInlay {
    #[inline]
    pub const fn short_zh(self) -> &'static str {
        match self {
            Self::Empty => "空槽",
            Self::ColdSpring => "寒泉",
            Self::CinnabarCore => "朱砂",
            Self::AzureThunder => "紫电",
            Self::BambooVenom => "青霜",
            Self::ArmorPierce => "破障",
            Self::VitalAmber => "玄琥",
            Self::SwiftFeather => "流风",
            Self::CalmMirror => "明镜",
        }
    }

    /// Looted/dropped/forged tiered equipment & gems roll purely from `RngStreamId::Loot`.
    #[inline]
    pub const fn random_kind(roll: u32) -> Self {
        match roll % 8 {
            0 => Self::ColdSpring,
            1 => Self::CinnabarCore,
            2 => Self::AzureThunder,
            3 => Self::BambooVenom,
            4 => Self::ArmorPierce,
            5 => Self::VitalAmber,
            6 => Self::SwiftFeather,
            _ => Self::CalmMirror,
        }
    }
}

/// Deterministic integer stat rolls on a crafted `手工装备` piece.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemAffixes {
    pub hp_flat: i32,
    pub qi_flat: i32,
    pub crit_bps: i32,
    pub cdr_bps: i32,
    pub elem_axis: u8,
    pub elem_atk_bps: i32,
    pub shred_bps: i32,
}

/// Six distinct Northern Song martial weapon archetypes (`KeyB` cycle) with bespoke 3D GLBs & feel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum WeaponClass {
    #[default]
    Jian = 0,
    Dadao = 1,
    Qiang = 2,
    Tiegon = 3,
    Tieshan = 4,
    Shuangbi = 5,
}

impl WeaponClass {
    pub const ALL: [Self; 6] = [
        Self::Jian,
        Self::Dadao,
        Self::Qiang,
        Self::Tiegon,
        Self::Tieshan,
        Self::Shuangbi,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v % 6 {
            1 => Self::Dadao,
            2 => Self::Qiang,
            3 => Self::Tiegon,
            4 => Self::Tieshan,
            5 => Self::Shuangbi,
            _ => Self::Jian,
        }
    }

    #[inline]
    pub const fn next(self) -> Self {
        Self::from_u8((self as u8) + 1)
    }

    #[inline]
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Jian => "青霜长剑",
            Self::Dadao => "斩马大刀",
            Self::Qiang => "银龙长枪",
            Self::Tiegon => "打狗盘龙棍",
            Self::Tieshan => "逍遥铁扇",
            Self::Shuangbi => "幽影双匕",
        }
    }

    #[inline]
    pub const fn short_zh(self) -> &'static str {
        match self {
            Self::Jian => "长剑",
            Self::Dadao => "大刀",
            Self::Qiang => "长枪",
            Self::Tiegon => "盘龙棍",
            Self::Tieshan => "铁扇",
            Self::Shuangbi => "双匕",
        }
    }

    #[inline]
    pub const fn style_tag_zh(self) -> &'static str {
        match self {
            Self::Jian => "剑走轻灵 · 会心+2.2%",
            Self::Dadao => "力劈华山 · 斩击+15%",
            Self::Qiang => "一点寒芒 · 射程+22%",
            Self::Tiegon => "横扫千军 · 破防+25%",
            Self::Tieshan => "折扇生风 · 调息+3.8%",
            Self::Shuangbi => "双刃诡影 · 暴击+5.2% · 妙手+18%",
        }
    }

    #[inline]
    pub const fn reach_bps(self) -> i32 {
        match self {
            Self::Qiang => 12_200,
            Self::Tiegon => 11_400,
            Self::Dadao => 10_800,
            Self::Jian => 10_200,
            Self::Tieshan => 9_800,
            Self::Shuangbi => 9_200,
        }
    }

    #[inline]
    pub const fn damage_bps(self) -> i32 {
        match self {
            Self::Dadao => 11_500,
            Self::Qiang => 10_900,
            Self::Tiegon => 10_600,
            Self::Shuangbi => 10_800,
            Self::Jian => 10_400,
            Self::Tieshan => 10_200,
        }
    }

    #[inline]
    pub const fn steal_bonus_bps(self) -> i32 {
        match self {
            Self::Shuangbi => 1_800,
            Self::Tieshan => 900,
            _ => 0,
        }
    }

    #[inline]
    pub const fn dual_wield(self) -> bool {
        matches!(self, Self::Shuangbi)
    }
}

/// Six authentic Northern Song equipment suit families unlocking `2pc / 4pc / 6pc` `套装共鸣` synergies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum EquipSetId {
    #[default]
    None = 0,
    ZhenyueIron = 1,
    XiaoyaoWave = 2,
    TaijiXuanzhen = 3,
    DagouRanger = 4,
    TianlongBrocade = 5,
    JiangnanDrunken = 6,
}

impl EquipSetId {
    pub const SETS: [Self; 6] = [
        Self::ZhenyueIron,
        Self::XiaoyaoWave,
        Self::TaijiXuanzhen,
        Self::DagouRanger,
        Self::TianlongBrocade,
        Self::JiangnanDrunken,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::ZhenyueIron,
            2 => Self::XiaoyaoWave,
            3 => Self::TaijiXuanzhen,
            4 => Self::DagouRanger,
            5 => Self::TianlongBrocade,
            6 => Self::JiangnanDrunken,
            _ => Self::None,
        }
    }

    #[inline]
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::None => "散件",
            Self::ZhenyueIron => "镇岳铁甲套",
            Self::XiaoyaoWave => "凌波逍遥套",
            Self::TaijiXuanzhen => "太极玄真套",
            Self::DagouRanger => "打狗游侠套",
            Self::TianlongBrocade => "天龙锦绣套",
            Self::JiangnanDrunken => "醉仙桃花套",
        }
    }

    #[inline]
    pub const fn tier_effect_zh(self, tier: u8) -> &'static str {
        match (self, tier) {
            (Self::ZhenyueIron, 2) => "气血+85 · 全抗+4.5%",
            (Self::ZhenyueIron, 4) => "火玄+5.5% · 减抗+3%",
            (Self::ZhenyueIron, _) => "气血+150 · 镇岳霸体 · 减抗+6.5%",
            (Self::XiaoyaoWave, 2) => "调息+4.5% · 会心+2.5%",
            (Self::XiaoyaoWave, 4) => "冰毒+5.5% · 轻功+1段踏空",
            (Self::XiaoyaoWave, _) => "会心+6.8% · 调息+5.5% · 凌波微步",
            (Self::TaijiXuanzhen, 2) => "内力+120 · 玄攻+4.8%",
            (Self::TaijiXuanzhen, 4) => "全抗+5.2% · 调息+4.2%",
            (Self::TaijiXuanzhen, _) => "玄攻+7.2% · 减抗+6% · 阴阳两仪",
            (Self::DagouRanger, 2) => "会心+4.2% · 气血+65",
            (Self::DagouRanger, 4) => "火毒+6.2% · 减抗+3.6%",
            (Self::DagouRanger, _) => "会心+7.5% · 火攻+7.2% · 降龙伏虎",
            (Self::TianlongBrocade, 2) => "冰玄+5.2%",
            (Self::TianlongBrocade, 4) => "会心+5.6% · 调息+3.6%",
            (Self::TianlongBrocade, _) => "减抗+7.2% · 冰玄+6.8% · 六脉归元",
            (Self::JiangnanDrunken, 2) => "会心+4.2% · 全属性+2%",
            (Self::JiangnanDrunken, 4) => "全属性+4.8% · 气血+60",
            (Self::JiangnanDrunken, _) => "全属性+6.8% · 会心+6.2% · 醉卧花间",
            _ => "",
        }
    }

    #[inline]
    pub const fn accent_rgb(self) -> [f32; 3] {
        match self {
            Self::None => [0.74, 0.72, 0.68],
            Self::ZhenyueIron => [0.92, 0.68, 0.34],
            Self::XiaoyaoWave => [0.34, 0.90, 0.84],
            Self::TaijiXuanzhen => [0.64, 0.80, 1.0],
            Self::DagouRanger => [0.36, 0.92, 0.56],
            Self::TianlongBrocade => [0.96, 0.78, 0.32],
            Self::JiangnanDrunken => [0.98, 0.56, 0.68],
        }
    }
}

/// Active `2pc / 4pc / 6pc` equipment suite resonance computed from equipped gear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ActiveSetSynergy {
    pub set: EquipSetId,
    pub pieces: u8,
    pub tier: u8,
    pub effect_zh: &'static str,
}

/// Thirteen expressive Song Dynasty living-world hero & NPC activities with bespoke 15-bone animation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum ActivityKind {
    #[default]
    None = 0,
    Eat = 1,
    Drink = 2,
    Sleep = 3,
    Purchased = 4,
    Greeting = 5,
    Chatting = 6,
    Hostile = 7,
    Humor = 8,
    Steal = 9,
    PickFruit = 10,
    Robbery = 11,
    Relax = 12,
    Entertainment = 13,
}

impl ActivityKind {
    pub const ALL_ACTIVE: [Self; 13] = [
        Self::Eat,
        Self::Drink,
        Self::Sleep,
        Self::Purchased,
        Self::Greeting,
        Self::Chatting,
        Self::Hostile,
        Self::Humor,
        Self::Steal,
        Self::PickFruit,
        Self::Robbery,
        Self::Relax,
        Self::Entertainment,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Eat,
            2 => Self::Drink,
            3 => Self::Sleep,
            4 => Self::Purchased,
            5 => Self::Greeting,
            6 => Self::Chatting,
            7 => Self::Hostile,
            8 => Self::Humor,
            9 => Self::Steal,
            10 => Self::PickFruit,
            11 => Self::Robbery,
            12 => Self::Relax,
            13 => Self::Entertainment,
            _ => Self::None,
        }
    }

    #[inline]
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Eat => "进食 · 品尝佳肴",
            Self::Drink => "饮酒 · 举杯品茗",
            Self::Sleep => "安枕 · 酣然入梦",
            Self::Purchased => "市集 · 银货两讫",
            Self::Greeting => "作揖 · 抱拳见礼",
            Self::Chatting => "寒暄 · 畅谈江湖",
            Self::Hostile => "挑衅 · 怒目相向",
            Self::Humor => "谐谑 · 开怀大笑",
            Self::Steal => "妙手 · 暗窃探囊",
            Self::PickFruit => "采果 · 摘取鲜果",
            Self::Robbery => "劫掠 · 拔刃拦路",
            Self::Relax => "闲憩 · 赏花听风",
            Self::Entertainment => "雅趣 · 抚琴观戏",
        }
    }

    #[inline]
    pub const fn bubble_zh(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Eat => "「热腾腾的宋味佳肴，真香！」",
            Self::Drink => "「好酒清茗，痛快！」",
            Self::Sleep => "「枕风入梦…… Zzz」",
            Self::Purchased => "「掌柜的，这一份我买下了！」",
            Self::Greeting => "「在下行者，有礼了！」",
            Self::Chatting => "「听闻姑苏醉仙楼近日名士云集？」",
            Self::Hostile => "「阁下好大的架子，可敢一战！」",
            Self::Humor => "「哈哈哈！这江湖趣事真叫人捧腹！」",
            Self::Steal => "「嘘……神不知鬼不觉，妙手空空！」",
            Self::PickFruit => "「枝头熟透的鲜果，正合采摘！」",
            Self::Robbery => "「此路是我开，留下买路财！」",
            Self::Relax => "「春风拂桃李，偷得浮生半日闲。」",
            Self::Entertainment => "「高山流水遇知音，妙哉！」",
        }
    }

    #[inline]
    pub const fn duration_ticks(self) -> u16 {
        match self {
            Self::None => 0,
            Self::Eat => 135,
            Self::Drink => 120,
            Self::Sleep => 180,
            Self::Purchased => 105,
            Self::Greeting => 95,
            Self::Chatting => 150,
            Self::Hostile => 110,
            Self::Humor => 125,
            Self::Steal => 105,
            Self::PickFruit => 120,
            Self::Robbery => 115,
            Self::Relax => 170,
            Self::Entertainment => 165,
        }
    }

    #[inline]
    pub const fn accent_rgb(self) -> [f32; 3] {
        match self {
            Self::None => [0.85, 0.85, 0.85],
            Self::Eat => [0.98, 0.72, 0.34],
            Self::Drink => [0.96, 0.82, 0.42],
            Self::Sleep => [0.58, 0.76, 0.98],
            Self::Purchased => [0.98, 0.84, 0.32],
            Self::Greeting => [0.54, 0.90, 0.78],
            Self::Chatting => [0.76, 0.92, 0.72],
            Self::Hostile => [0.98, 0.32, 0.24],
            Self::Humor => [1.0, 0.86, 0.38],
            Self::Steal => [0.68, 0.54, 0.96],
            Self::PickFruit => [0.98, 0.56, 0.64],
            Self::Robbery => [0.96, 0.24, 0.18],
            Self::Relax => [0.66, 0.92, 0.74],
            Self::Entertainment => [0.46, 0.88, 0.98],
        }
    }
}

/// Player-forged or dungeon-raided `1★–6★` tiered rarity equipment with maker/raid provenance & suit set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CraftedItem {
    pub slot: EquipSlot,
    pub rarity: ItemRarity,
    pub name_zh: String,
    pub maker_zh: &'static str,
    pub stars: u8,
    pub affixes: ItemAffixes,
    pub sockets: [JadeGem; MAX_JADE_SOCKETS],
    pub set_id: EquipSetId,
    pub dna: ItemDna,
}

impl CraftedItem {
    /// Forges a `2★–6★` Song artisan piece deterministically without failure or destruction.
    pub fn forge_with_rng(slot: EquipSlot, rng: &mut RngStream, maker_zh: &'static str) -> Self {
        let roll = rng.range_i32(1, 100);
        let stars: u8 = match roll {
            90..=100 => 6,
            66..=89 => 5,
            34..=65 => 4,
            10..=33 => 3,
            _ => 2,
        };
        Self::roll_with_stars(slot, stars, rng, maker_zh)
    }

    /// Generates a raid or field combat drop biased upward for stronghold bosses.
    pub fn drop_with_rng(is_boss: bool, rng: &mut RngStream, provenance_zh: &'static str) -> Self {
        let slot = EquipSlot::ALL[(rng.next_u32() as usize) % EQUIP_SLOT_COUNT];
        let roll = rng.range_i32(1, 100);
        let stars: u8 = if is_boss {
            match roll {
                76..=100 => 6,
                38..=75 => 5,
                _ => 4,
            }
        } else {
            match roll {
                95..=100 => 6,
                80..=94 => 5,
                50..=79 => 4,
                20..=49 => 3,
                _ => 2,
            }
        };
        let mut item = Self::roll_with_stars(slot, stars, rng, provenance_zh);
        // Raw field drops leave outer sockets open for enjoyable gem slotting & synthesis.
        item.sockets[1] = JadeGem::default();
        item.sockets[2] = JadeGem::default();
        item
    }

    fn roll_with_stars(
        slot: EquipSlot,
        stars: u8,
        rng: &mut RngStream,
        maker_zh: &'static str,
    ) -> Self {
        let rarity = ItemRarity::from_stars(stars);
        let scale = i32::from(stars);
        let axis = (rng.next_u32() % 4) as u8;
        let prefix = match rarity {
            ItemRarity::Mythic => "传世·",
            ItemRarity::Epic => "绝品·",
            ItemRarity::Rare => "百炼·",
            ItemRarity::Fine => "精工·",
            ItemRarity::Common => "粗铸·",
        };
        let base_name = match slot {
            EquipSlot::Weapon => {
                ["鸣霜雁翎刀", "赤焰环首刀", "紫微惊雷刃", "青篁破风刀"][axis as usize]
            }
            EquipSlot::Robe => "云纹素锦道袍",
            EquipSlot::Headgear => "青竹细编斗笠",
            EquipSlot::Bracers => "熟铁鎏金护臂",
            EquipSlot::Belt => "玄革双环腰带",
            EquipSlot::Boots => "踏雪云头快靴",
            EquipSlot::Pendant => "古岫蟠螭玉佩",
            EquipSlot::Codex => "清河剑意手抄",
        };
        let offensive = matches!(
            slot,
            EquipSlot::Weapon | EquipSlot::Bracers | EquipSlot::Pendant | EquipSlot::Codex
        );
        let affixes = ItemAffixes {
            hp_flat: if offensive {
                scale * 6 + rng.range_i32(0, 8)
            } else {
                scale * 13 + rng.range_i32(2, 12)
            },
            qi_flat: scale * 2 + rng.range_i32(0, 5),
            crit_bps: if offensive {
                scale * 92 + rng.range_i32(20, 95)
            } else {
                scale * 38
            },
            cdr_bps: scale * 44 + rng.range_i32(0, 36),
            elem_axis: axis,
            elem_atk_bps: if offensive {
                scale * 140 + rng.range_i32(45, 160)
            } else {
                scale * 62 + rng.range_i32(15, 70)
            },
            shred_bps: scale * 64 + rng.range_i32(12, 68),
        };
        let auto_jade = match ElemAxis::from_u8(axis) {
            ElemAxis::Ice => JadeInlay::ColdSpring,
            ElemAxis::Fire => JadeInlay::CinnabarCore,
            ElemAxis::Xuan => JadeInlay::AzureThunder,
            ElemAxis::Poison => JadeInlay::BambooVenom,
        };
        let base_tier = (stars / 2).clamp(1, 3);
        let sockets = [
            JadeGem::new(auto_jade, base_tier),
            if stars >= 4 {
                JadeGem::new(JadeInlay::ArmorPierce, base_tier)
            } else {
                JadeGem::default()
            },
            if stars >= 5 {
                JadeGem::new(JadeInlay::SwiftFeather, base_tier)
            } else {
                JadeGem::default()
            },
        ];
        let set_id = if stars >= 4 {
            EquipSetId::SETS[(rng.next_u32() as usize) % EquipSetId::SETS.len()]
        } else {
            EquipSetId::None
        };
        let dna = ItemDna::roll_for_slot(slot, stars, set_id, rng);
        let desc = dna.describe();
        let mut affixes = affixes;
        dna.apply_engraving_bonus(&mut affixes);
        let _ = (prefix, base_name);
        Self {
            slot,
            rarity,
            name_zh: desc.full_name_zh,
            maker_zh,
            stars,
            affixes,
            sockets,
            set_id,
            dna,
        }
    }

    /// Losslessly swaps a `灵玉` socket inlay, returning the previously seated gem intact.
    pub fn swap_socket(&mut self, socket_idx: usize, incoming: JadeGem) -> JadeGem {
        let idx = socket_idx.min(MAX_JADE_SOCKETS - 1);
        std::mem::replace(&mut self.sockets[idx], incoming)
    }
}

/// Deterministic drop outcome produced when felling bandits, beasts, or stronghold bosses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LootDrop {
    Gear(CraftedItem),
    Gem(JadeGem),
    Treasure(TreasureRelic),
}

/// Respec-free `经脉` meridian stances (`KeyM`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum MeridianStance {
    #[default]
    Balanced = 0,
    SwiftGale = 1,
    FlameBreaker = 2,
    IronBastion = 3,
}

impl MeridianStance {
    #[inline]
    pub const fn next(self) -> Self {
        match self {
            Self::Balanced => Self::SwiftGale,
            Self::SwiftGale => Self::FlameBreaker,
            Self::FlameBreaker => Self::IronBastion,
            Self::IronBastion => Self::Balanced,
        }
    }

    #[inline]
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Balanced => "衡脉 · 中正平和",
            Self::SwiftGale => "疾风脉 · 调息身法",
            Self::FlameBreaker => "破焰脉 · 极攻减抗",
            Self::IronBastion => "镇岳脉 · 护体全抗",
        }
    }

    #[inline]
    pub const fn short_zh(self) -> &'static str {
        match self {
            Self::Balanced => "衡脉",
            Self::SwiftGale => "疾风",
            Self::FlameBreaker => "破焰",
            Self::IronBastion => "镇岳",
        }
    }
}

/// Swappable hero sect uniforms (`KeyU`) re-theming modular Song coat/cloak/sash silhouettes
/// without modifying the underlying locomotion & combat skeleton rig (MFF uniform discipline).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum HeroUniformId {
    #[default]
    XingzheCloth = 0,
    MingFlameRobe = 1,
    SixDoorsFeiyu = 2,
    QixiaJade = 3,
    WindcliffIronGuard = 4,
    SilkRoadNomad = 5,
    JiangnanBlossom = 6,
}

impl HeroUniformId {
    #[inline]
    pub const fn next(self) -> Self {
        match self {
            Self::XingzheCloth => Self::MingFlameRobe,
            Self::MingFlameRobe => Self::SixDoorsFeiyu,
            Self::SixDoorsFeiyu => Self::QixiaJade,
            Self::QixiaJade => Self::WindcliffIronGuard,
            Self::WindcliffIronGuard => Self::SilkRoadNomad,
            Self::SilkRoadNomad => Self::JiangnanBlossom,
            Self::JiangnanBlossom => Self::XingzheCloth,
        }
    }

    #[inline]
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::XingzheCloth => "行者布衣",
            Self::MingFlameRobe => "明火法袍",
            Self::SixDoorsFeiyu => "飞鱼官服",
            Self::QixiaJade => "栖霞青衫",
            Self::WindcliffIronGuard => "镇关玄甲",
            Self::SilkRoadNomad => "大漠胡服",
            Self::JiangnanBlossom => "姑苏醉仙袍",
        }
    }

    #[inline]
    pub const fn epithet_zh(self) -> &'static str {
        match self {
            Self::XingzheCloth => "清河游侠",
            Self::MingFlameRobe => "光明圣火使",
            Self::SixDoorsFeiyu => "六扇门客卿",
            Self::QixiaJade => "栖霞剑客",
            Self::WindcliffIronGuard => "听风镇关将",
            Self::SilkRoadNomad => "西域驼铃客",
            Self::JiangnanBlossom => "桃花醉仙客",
        }
    }

    /// `(outer_coat_rgb, cloak_rgb, sash_rgb, trim_rgb)` tuned for `Tonemapping::AgX`.
    #[inline]
    pub const fn palette(self) -> ([f32; 3], [f32; 3], [f32; 3], [f32; 3]) {
        match self {
            Self::XingzheCloth => (
                [0.82, 0.80, 0.74],
                [0.11, 0.24, 0.32],
                [0.66, 0.14, 0.10],
                [0.82, 0.68, 0.36],
            ),
            Self::MingFlameRobe => (
                [0.44, 0.11, 0.09],
                [0.16, 0.08, 0.08],
                [0.88, 0.56, 0.14],
                [0.94, 0.72, 0.26],
            ),
            Self::SixDoorsFeiyu => (
                [0.12, 0.20, 0.36],
                [0.09, 0.13, 0.24],
                [0.78, 0.62, 0.24],
                [0.90, 0.76, 0.38],
            ),
            Self::QixiaJade => (
                [0.54, 0.70, 0.63],
                [0.16, 0.34, 0.28],
                [0.88, 0.85, 0.76],
                [0.64, 0.84, 0.74],
            ),
            Self::WindcliffIronGuard => (
                [0.22, 0.24, 0.27],
                [0.42, 0.12, 0.10],
                [0.68, 0.54, 0.24],
                [0.78, 0.68, 0.38],
            ),
            Self::SilkRoadNomad => (
                [0.66, 0.56, 0.42],
                [0.24, 0.36, 0.44],
                [0.72, 0.26, 0.14],
                [0.84, 0.72, 0.42],
            ),
            Self::JiangnanBlossom => (
                [0.86, 0.78, 0.74],
                [0.58, 0.16, 0.20],
                [0.22, 0.54, 0.46],
                [0.88, 0.72, 0.36],
            ),
        }
    }

    /// Subtle horizontal shoulder/mantle flair factor differentiating uniform silhouette width.
    #[inline]
    pub const fn shows_pauldrons(self) -> bool {
        matches!(
            self,
            Self::MingFlameRobe | Self::SixDoorsFeiyu | Self::WindcliffIronGuard
        )
    }

    /// Whether the crisp curved bamboo `douli` hat swaps to a high scholar/sect dark crest crown.
    #[inline]
    pub const fn uses_crest_crown(self) -> bool {
        matches!(
            self,
            Self::SixDoorsFeiyu
                | Self::QixiaJade
                | Self::WindcliffIronGuard
                | Self::JiangnanBlossom
        )
    }
}

/// Four iconic Northern Song `轻功` (Qinggong lightness-art) traversal traits mapped to sect schools.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum QinggongTrait {
    /// `踏雪无痕`: balanced rooftop stride & agile double cloud-step.
    #[default]
    SnowStride = 0,
    /// `梯云纵`: Wudang / scholar vertical cloud-ladder ascent (triple air-step + low-gravity cliff climb).
    CloudLadder = 1,
    /// `踏火凌波`: explosive forward flame-vault & wide high-rise window breach shockwave.
    FlameVault = 2,
    /// `飞鱼掠影`: imperial rooftop runner (`+42%` eaves speed & long flat boulevard leaps).
    ShadowRoof = 3,
}

impl QinggongTrait {
    #[inline]
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::SnowStride => "踏雪无痕",
            Self::CloudLadder => "梯云纵",
            Self::FlameVault => "踏火凌波",
            Self::ShadowRoof => "飞鱼掠影",
        }
    }

    #[inline]
    pub const fn desc_zh(self) -> &'static str {
        match self {
            Self::SnowStride => "二段踏空 · 屋脊疾走 · 破窗入阁",
            Self::CloudLadder => "三段登云 · 绝壁飞渡 · 凌虚缓落",
            Self::FlameVault => "烈焰凌波 · 远距冲跃 · 破窗震敌",
            Self::ShadowRoof => "飞檐疾行 · 长街跨阁 · 凌空破窗",
        }
    }

    #[inline]
    pub const fn vfx_rgb(self) -> [f32; 3] {
        match self {
            Self::SnowStride => [0.32, 0.92, 0.84],
            Self::CloudLadder => [0.76, 0.94, 1.0],
            Self::FlameVault => [1.0, 0.56, 0.22],
            Self::ShadowRoof => [0.98, 0.82, 0.34],
        }
    }
}

/// Deterministic fixed-point (`mm`, `mm/s`, `bps`) Qinggong vertical & rooftop traversal stats.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QinggongStats {
    pub trait_kind: QinggongTrait,
    pub jump_impulse_mm_s: i32,
    pub air_jump_impulse_mm_s: i32,
    pub air_surge_mm_s: i32,
    pub gravity_mm_s2: i32,
    pub rooftop_speed_bps: i32,
    pub max_air_jumps: u8,
    pub qi_cost_x10: i32,
    pub can_breach_window: bool,
}

/// Deterministic aggregated player combat attributes computed from `HeroBuild`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComputedStats {
    pub max_hp: i32,
    pub max_qi_x10: i32,
    pub crit_bps: i32,
    pub cdr_bps: i32,
    pub elem: [ElemTriple; 4],
    pub gear_stars_total: u16,
    pub qinggong: QinggongStats,
}

/// Classic retro wuxia MMORPG Menpai faction schools (`门派`) governing signature martial arts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum MenpaiId {
    /// `丐帮` — Beggar Sect: ground-roaring `天下无狗` & orbiting dragon sentinel `飞龙在天`.
    #[default]
    Gaibang = 0,
    /// `大理天龙` — Dali Tianlong: `六脉神剑` mobile shooter wave stream, `中冲剑` Qi cannon & `少商剑` control pulse.
    DaliTianlong = 1,
    /// `武当` — Wudang Mountain: `梯云纵`, `北斗神兽天象阵` astrology constellation & celestial swordfall.
    Wudang = 2,
    /// `逍遥` — Xiaoyao Pavilion: `溪山行旅` debuff arrays, flame/frost formations & nimble rooftop skirmish.
    Xiaoyao = 3,
}

impl MenpaiId {
    pub const ALL: [Self; 4] = [
        Self::Gaibang,
        Self::DaliTianlong,
        Self::Wudang,
        Self::Xiaoyao,
    ];

    #[inline]
    pub const fn next(self) -> Self {
        match self {
            Self::Gaibang => Self::DaliTianlong,
            Self::DaliTianlong => Self::Wudang,
            Self::Wudang => Self::Xiaoyao,
            Self::Xiaoyao => Self::Gaibang,
        }
    }

    #[inline]
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Gaibang => "丐帮",
            Self::DaliTianlong => "大理天龙",
            Self::Wudang => "武当派",
            Self::Xiaoyao => "逍遥派",
        }
    }

    #[inline]
    pub const fn title_zh(self) -> &'static str {
        match self {
            Self::Gaibang => "天下第一大帮 · 降龙打狗",
            Self::DaliTianlong => "枯荣一脉 · 六脉神剑",
            Self::Wudang => "紫霄仙观 · 梯云星象",
            Self::Xiaoyao => "凌波奇门 · 溪山八阵",
        }
    }

    #[inline]
    pub const fn accent_rgb(self) -> [f32; 3] {
        match self {
            Self::Gaibang => [0.24, 0.94, 0.64],
            Self::DaliTianlong => [0.98, 0.78, 0.30],
            Self::Wudang => [0.44, 0.84, 1.0],
            Self::Xiaoyao => [0.98, 0.46, 0.24],
        }
    }
}

/// Ten signature retro wuxia MMORPG + action-shooter Menpai martial skills (`Key4`–`Key9` + `F1`–`F4`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum MenpaiSkillId {
    /// `Key4` — `丐帮 · 天下无狗`: 3 articulated 3D emerald-gold Spirit Dragons roaring up through fractured Bagua ground.
    TianxiaWugou = 0,
    /// `Key5` — `丐帮 · 飞龙在天`: summons 2 orbiting 3D Chinese dragon illusions revolving around hero as sentry aura.
    FeilongZaitian = 1,
    /// `Key6` — `天龙 · 六脉神剑`: continuous mobile move-and-fire shooter emitting twin-stick meridian energy waves.
    LiumaiWaveStream = 2,
    /// `Key7` — `天龙 · 中冲剑`: high-caliber piercing Qi bazooka/railgun blast beam with heavy recoil & knockback.
    ZhongchongCannon = 3,
    /// `Key8` — `天龙 · 少商剑`: sleek low-profile control & debuff energy pulse (snare + chill + armor/posture shred).
    ShaoshangPulse = 4,
    /// `Key9` — `武当星宿 · 北斗神兽天象阵`: rotating astrology constellation chart + 3D mythic creature illusion + falling sky swords.
    StarChartMythic = 5,
    /// `F1` — `逍遥派 · 凌波洛神阵`: 5 jade-ink mirage clones + sweeping lotus wave & high-speed Qinggong surge.
    LingboMirage = 6,
    /// `F2` — `少林寺 · 达摩金钟掌`: colossal descending golden Buddha palm + resonant temple bell shockwave dome.
    GoldenPalmBell = 7,
    /// `F3` — `峨眉派 · 冰魄广寒莲`: sculpted translucent 3D frost-crystal lotus eruption & freezing domain.
    FrostLotusBloom = 8,
    /// `F4` — `姑苏醉仙 · 落英醉仙舞`: swirling peach-blossom petal tempest & dual ribbon sword dance cyclone.
    PeachBlossomTempest = 9,
    /// `F5` — `武当神兽 · 苍龙破九霄`: sculpted Mythic Azure-Gold Winged Dragon (`盘云应龙`) + volumetric storm vortex.
    AzureDragonDescent = 10,
}

impl MenpaiSkillId {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::FeilongZaitian,
            2 => Self::LiumaiWaveStream,
            3 => Self::ZhongchongCannon,
            4 => Self::ShaoshangPulse,
            5 => Self::StarChartMythic,
            6 => Self::LingboMirage,
            7 => Self::GoldenPalmBell,
            8 => Self::FrostLotusBloom,
            9 => Self::PeachBlossomTempest,
            10 => Self::AzureDragonDescent,
            _ => Self::TianxiaWugou,
        }
    }

    #[inline]
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::TianxiaWugou => "天下无狗",
            Self::FeilongZaitian => "飞龙在天",
            Self::LiumaiWaveStream => "六脉神剑",
            Self::ZhongchongCannon => "中冲重炮",
            Self::ShaoshangPulse => "少商断脉",
            Self::StarChartMythic => "北斗神兽阵",
            Self::LingboMirage => "凌波洛神阵",
            Self::GoldenPalmBell => "达摩金钟掌",
            Self::FrostLotusBloom => "冰魄广寒莲",
            Self::PeachBlossomTempest => "落英醉仙舞",
            Self::AzureDragonDescent => "苍龙破九霄",
        }
    }

    #[inline]
    pub const fn school_zh(self) -> &'static str {
        match self {
            Self::TianxiaWugou | Self::FeilongZaitian => "丐帮绝学",
            Self::LiumaiWaveStream | Self::ZhongchongCannon | Self::ShaoshangPulse => "大理天龙",
            Self::StarChartMythic | Self::AzureDragonDescent => "武当星象",
            Self::LingboMirage => "逍遥奇门",
            Self::GoldenPalmBell => "少林禅武",
            Self::FrostLotusBloom => "峨眉剑宗",
            Self::PeachBlossomTempest => "姑苏醉仙",
        }
    }

    #[inline]
    pub const fn hotkey_label(self) -> &'static str {
        match self {
            Self::TianxiaWugou => "4",
            Self::FeilongZaitian => "5",
            Self::LiumaiWaveStream => "6",
            Self::ZhongchongCannon => "7",
            Self::ShaoshangPulse => "8",
            Self::StarChartMythic => "9",
            Self::LingboMirage => "F1",
            Self::GoldenPalmBell => "F2",
            Self::FrostLotusBloom => "F3",
            Self::PeachBlossomTempest => "F4",
            Self::AzureDragonDescent => "0",
        }
    }
}

/// Complete player cultivation, equipment, suit synergies, weapons, gem hoard & curio stash (`SimWorld`-only).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HeroBuild {
    pub uniform: HeroUniformId,
    pub stance: MeridianStance,
    pub menpai: MenpaiId,
    pub weapon_class: WeaponClass,
    pub manuals: [XinfaManual; 4],
    pub gear: [CraftedItem; EQUIP_SLOT_COUNT],
    pub spare_jades: Vec<JadeGem>,
    pub stash_gear: Vec<CraftedItem>,
    pub treasures: Vec<TreasureRelic>,
    pub copper_wen: u32,
    pub reforge_count: u32,
    pub fuse_count: u32,
    pub pantry: HeroPantry,
}

impl HeroBuild {
    pub fn starter() -> Self {
        let manuals = [
            XinfaManual {
                id: "xinfa.qinghe.gale_blade",
                name_zh: "青篁断风诀",
                school_zh: "清河剑庐",
                axis: ElemAxis::Poison,
                rank: 4,
                insight: 120,
            },
            XinfaManual {
                id: "xinfa.mingjiao.shenghuo",
                name_zh: "明火焚心录",
                school_zh: "西域圣火",
                axis: ElemAxis::Fire,
                rank: 5,
                insight: 210,
            },
            XinfaManual {
                id: "xinfa.qixia.hanjiang",
                name_zh: "寒江映雪经",
                school_zh: "栖霞书院",
                axis: ElemAxis::Ice,
                rank: 3,
                insight: 150,
            },
            XinfaManual {
                id: "xinfa.jiuxiao.leiyin",
                name_zh: "九霄玄雷谱",
                school_zh: "终南道统",
                axis: ElemAxis::Xuan,
                rank: 4,
                insight: 85,
            },
        ];

        let g = JadeGem::new;
        let item = |slot: EquipSlot, name: &str, maker, stars, set_id, affixes, sockets| {
            let mut h = 0x9E37_79B9u64 ^ (slot as u64).wrapping_mul(0x517C_C1B7);
            for b in name.as_bytes() {
                h = h.wrapping_mul(131).wrapping_add(u64::from(*b));
            }
            CraftedItem {
                slot,
                rarity: ItemRarity::from_stars(stars),
                name_zh: name.to_owned(),
                maker_zh: maker,
                stars,
                affixes,
                sockets,
                set_id,
                dna: ItemDna::synthesize_legacy(slot, stars, set_id, h),
            }
        };

        let gear = [
            item(
                EquipSlot::Weapon,
                "绝品·青篁破风刀",
                "欧冶诚",
                5,
                EquipSetId::DagouRanger,
                ItemAffixes {
                    hp_flat: 30,
                    qi_flat: 12,
                    crit_bps: 480,
                    cdr_bps: 220,
                    elem_axis: ElemAxis::Fire as u8,
                    elem_atk_bps: 740,
                    shred_bps: 350,
                },
                [
                    g(JadeInlay::CinnabarCore, 4),
                    g(JadeInlay::ArmorPierce, 3),
                    g(JadeInlay::SwiftFeather, 3),
                ],
            ),
            item(
                EquipSlot::Robe,
                "百炼·素锦行者袍",
                "宋文德",
                4,
                EquipSetId::JiangnanDrunken,
                ItemAffixes {
                    hp_flat: 52,
                    qi_flat: 10,
                    crit_bps: 140,
                    cdr_bps: 180,
                    elem_axis: ElemAxis::Ice as u8,
                    elem_atk_bps: 280,
                    shred_bps: 220,
                },
                [
                    g(JadeInlay::VitalAmber, 3),
                    g(JadeInlay::CalmMirror, 2),
                    g(JadeInlay::ColdSpring, 3),
                ],
            ),
            item(
                EquipSlot::Headgear,
                "传世·细编青竹笠",
                "昭陵地宫",
                6,
                EquipSetId::DagouRanger,
                ItemAffixes {
                    hp_flat: 68,
                    qi_flat: 15,
                    crit_bps: 240,
                    cdr_bps: 290,
                    elem_axis: ElemAxis::Poison as u8,
                    elem_atk_bps: 420,
                    shred_bps: 340,
                },
                [
                    g(JadeInlay::SwiftFeather, 4),
                    g(JadeInlay::BambooVenom, 4),
                    g(JadeInlay::CalmMirror, 3),
                ],
            ),
            item(
                EquipSlot::Bracers,
                "百炼·熟铁鎏金腕",
                "青州废堡",
                4,
                EquipSetId::ZhenyueIron,
                ItemAffixes {
                    hp_flat: 26,
                    qi_flat: 8,
                    crit_bps: 360,
                    cdr_bps: 160,
                    elem_axis: ElemAxis::Xuan as u8,
                    elem_atk_bps: 540,
                    shred_bps: 260,
                },
                [
                    g(JadeInlay::AzureThunder, 3),
                    g(JadeInlay::ArmorPierce, 2),
                    JadeGem::default(),
                ],
            ),
            item(
                EquipSlot::Belt,
                "精工·玄革犀角带",
                "黑风外哨",
                3,
                EquipSetId::ZhenyueIron,
                ItemAffixes {
                    hp_flat: 38,
                    qi_flat: 8,
                    crit_bps: 110,
                    cdr_bps: 140,
                    elem_axis: ElemAxis::Fire as u8,
                    elem_atk_bps: 190,
                    shred_bps: 160,
                },
                [
                    g(JadeInlay::VitalAmber, 2),
                    g(JadeInlay::CalmMirror, 2),
                    JadeGem::default(),
                ],
            ),
            item(
                EquipSlot::Boots,
                "绝品·踏雪云头靴",
                "伏牛山寨",
                5,
                EquipSetId::XiaoyaoWave,
                ItemAffixes {
                    hp_flat: 48,
                    qi_flat: 12,
                    crit_bps: 210,
                    cdr_bps: 260,
                    elem_axis: ElemAxis::Ice as u8,
                    elem_atk_bps: 340,
                    shred_bps: 250,
                },
                [
                    g(JadeInlay::ColdSpring, 3),
                    g(JadeInlay::SwiftFeather, 3),
                    JadeGem::default(),
                ],
            ),
            item(
                EquipSlot::Pendant,
                "绝品·古岫蟠螭佩",
                "断碑古刹",
                5,
                EquipSetId::JiangnanDrunken,
                ItemAffixes {
                    hp_flat: 28,
                    qi_flat: 16,
                    crit_bps: 420,
                    cdr_bps: 220,
                    elem_axis: ElemAxis::Xuan as u8,
                    elem_atk_bps: 660,
                    shred_bps: 320,
                },
                [
                    g(JadeInlay::AzureThunder, 4),
                    g(JadeInlay::ArmorPierce, 3),
                    g(JadeInlay::CalmMirror, 2),
                ],
            ),
            item(
                EquipSlot::Codex,
                "百炼·清河剑意录",
                "汴渠暗城",
                4,
                EquipSetId::XiaoyaoWave,
                ItemAffixes {
                    hp_flat: 22,
                    qi_flat: 14,
                    crit_bps: 340,
                    cdr_bps: 200,
                    elem_axis: ElemAxis::Poison as u8,
                    elem_atk_bps: 580,
                    shred_bps: 270,
                },
                [
                    g(JadeInlay::BambooVenom, 3),
                    g(JadeInlay::SwiftFeather, 2),
                    JadeGem::default(),
                ],
            ),
        ];

        Self {
            uniform: HeroUniformId::XingzheCloth,
            stance: MeridianStance::Balanced,
            menpai: MenpaiId::Gaibang,
            weapon_class: WeaponClass::Jian,
            manuals,
            gear,
            spare_jades: vec![
                g(JadeInlay::CinnabarCore, 2),
                g(JadeInlay::CinnabarCore, 2),
                g(JadeInlay::CinnabarCore, 2),
                g(JadeInlay::ColdSpring, 3),
                g(JadeInlay::ArmorPierce, 3),
                g(JadeInlay::AzureThunder, 2),
            ],
            stash_gear: vec![item(
                EquipSlot::Weapon,
                "绝品·赤焰环首刀",
                "伏牛山寨",
                5,
                EquipSetId::DagouRanger,
                ItemAffixes {
                    hp_flat: 26,
                    qi_flat: 10,
                    crit_bps: 510,
                    cdr_bps: 200,
                    elem_axis: ElemAxis::Fire as u8,
                    elem_atk_bps: 790,
                    shred_bps: 310,
                },
                [
                    g(JadeInlay::CinnabarCore, 2),
                    JadeGem::default(),
                    JadeGem::default(),
                ],
            )],
            treasures: vec![
                TreasureRelic {
                    name_zh: "秘色青瓷莲盏",
                    provenance_zh: "汴渠暗城",
                    rarity: ItemRarity::Epic,
                    value_wen: 1_850,
                },
                TreasureRelic {
                    name_zh: "雁门玄铁残令",
                    provenance_zh: "青州废堡",
                    rarity: ItemRarity::Rare,
                    value_wen: 760,
                },
                TreasureRelic {
                    name_zh: "前朝海兽铜镜",
                    provenance_zh: "断碑古刹",
                    rarity: ItemRarity::Mythic,
                    value_wen: 4_200,
                },
            ],
            copper_wen: 6_420,
            reforge_count: 0,
            fuse_count: 0,
            pantry: HeroPantry::starter(),
        }
    }

    pub fn compute_stats(&self) -> ComputedStats {
        let mut s = ComputedStats {
            max_hp: 260,
            max_qi_x10: 900,
            crit_bps: 800,
            cdr_bps: 0,
            elem: [ElemTriple::default(); 4],
            gear_stars_total: 0,
            qinggong: QinggongStats::default(),
        };
        for m in &self.manuals {
            let r = i32::from(m.rank);
            s.max_hp += r * 10;
            s.max_qi_x10 += r * 15;
            let ch = &mut s.elem[m.axis as usize];
            ch.atk_bps += r * 165;
            ch.res_bps += r * 95;
            ch.shred_bps += r * 85;
        }
        for item in &self.gear {
            s.gear_stars_total += u16::from(item.stars);
            s.max_hp += item.affixes.hp_flat;
            s.max_qi_x10 += item.affixes.qi_flat * 10;
            s.crit_bps += item.affixes.crit_bps;
            s.cdr_bps += item.affixes.cdr_bps;
            let ax = (item.affixes.elem_axis as usize) % 4;
            s.elem[ax].atk_bps += item.affixes.elem_atk_bps;
            s.elem[ax].shred_bps += item.affixes.shred_bps;
            for j in item.sockets {
                j.apply_to(&mut s);
            }
        }
        // Uniform slight school resonance (cosmetic-first; modest non-P2W flavor)
        match self.uniform {
            HeroUniformId::XingzheCloth => s.cdr_bps += 150,
            HeroUniformId::MingFlameRobe => s.elem[ElemAxis::Fire as usize].atk_bps += 180,
            HeroUniformId::SixDoorsFeiyu => s.elem[ElemAxis::Xuan as usize].shred_bps += 180,
            HeroUniformId::QixiaJade => s.elem[ElemAxis::Ice as usize].atk_bps += 180,
            HeroUniformId::WindcliffIronGuard => {
                s.max_hp += 90;
                for ch in &mut s.elem {
                    ch.res_bps += 220;
                }
            }
            HeroUniformId::SilkRoadNomad => {
                s.crit_bps += 240;
                s.elem[ElemAxis::Poison as usize].atk_bps += 180;
            }
            HeroUniformId::JiangnanBlossom => {
                s.crit_bps += 220;
                s.cdr_bps += 180;
                s.elem[ElemAxis::Ice as usize].atk_bps += 160;
            }
        }
        // Weapon archetype passive martial resonance
        match self.weapon_class {
            WeaponClass::Jian => {
                s.crit_bps += 220;
                s.elem[ElemAxis::Xuan as usize].atk_bps += 150;
            }
            WeaponClass::Dadao => {
                s.max_hp += 35;
                s.elem[ElemAxis::Fire as usize].atk_bps += 320;
                s.elem[ElemAxis::Fire as usize].shred_bps += 280;
            }
            WeaponClass::Qiang => {
                s.elem[ElemAxis::Xuan as usize].atk_bps += 260;
                for ch in &mut s.elem {
                    ch.shred_bps += 180;
                }
            }
            WeaponClass::Tiegon => {
                s.max_hp += 45;
                s.cdr_bps += 240;
                s.elem[ElemAxis::Poison as usize].atk_bps += 280;
            }
            WeaponClass::Tieshan => {
                s.cdr_bps += 380;
                s.elem[ElemAxis::Ice as usize].atk_bps += 260;
            }
            WeaponClass::Shuangbi => {
                s.crit_bps += 520;
                s.elem[ElemAxis::Poison as usize].atk_bps += 300;
            }
        }
        // Equipment Suite Synergy (`套装共鸣`: 2pc / 4pc / 6pc) — bounded strictly under zero-P2W caps
        let mut suit_extra_air_jump: u8 = 0;
        for syn in self.active_set_bonuses() {
            match (syn.set, syn.tier) {
                (EquipSetId::ZhenyueIron, 2) => {
                    s.max_hp += 85;
                    for ch in &mut s.elem {
                        ch.res_bps += 450;
                    }
                }
                (EquipSetId::ZhenyueIron, 4) => {
                    s.elem[ElemAxis::Fire as usize].atk_bps += 550;
                    s.elem[ElemAxis::Xuan as usize].atk_bps += 550;
                    for ch in &mut s.elem {
                        ch.shred_bps += 300;
                    }
                }
                (EquipSetId::ZhenyueIron, 6) => {
                    s.max_hp += 150;
                    for ch in &mut s.elem {
                        ch.shred_bps += 650;
                    }
                }
                (EquipSetId::XiaoyaoWave, 2) => {
                    s.cdr_bps += 450;
                    s.crit_bps += 250;
                }
                (EquipSetId::XiaoyaoWave, 4) => {
                    s.elem[ElemAxis::Ice as usize].atk_bps += 550;
                    s.elem[ElemAxis::Poison as usize].atk_bps += 550;
                    suit_extra_air_jump = 1;
                }
                (EquipSetId::XiaoyaoWave, 6) => {
                    s.crit_bps += 680;
                    s.cdr_bps += 550;
                }
                (EquipSetId::TaijiXuanzhen, 2) => {
                    s.max_qi_x10 += 1_200;
                    s.elem[ElemAxis::Xuan as usize].atk_bps += 480;
                }
                (EquipSetId::TaijiXuanzhen, 4) => {
                    s.cdr_bps += 420;
                    for ch in &mut s.elem {
                        ch.res_bps += 520;
                    }
                }
                (EquipSetId::TaijiXuanzhen, 6) => {
                    s.elem[ElemAxis::Xuan as usize].atk_bps += 720;
                    for ch in &mut s.elem {
                        ch.shred_bps += 600;
                    }
                }
                (EquipSetId::DagouRanger, 2) => {
                    s.crit_bps += 420;
                    s.max_hp += 65;
                }
                (EquipSetId::DagouRanger, 4) => {
                    s.elem[ElemAxis::Fire as usize].atk_bps += 620;
                    s.elem[ElemAxis::Poison as usize].atk_bps += 620;
                    for ch in &mut s.elem {
                        ch.shred_bps += 360;
                    }
                }
                (EquipSetId::DagouRanger, 6) => {
                    s.crit_bps += 750;
                    s.elem[ElemAxis::Fire as usize].atk_bps += 720;
                }
                (EquipSetId::TianlongBrocade, 2) => {
                    s.elem[ElemAxis::Ice as usize].atk_bps += 520;
                    s.elem[ElemAxis::Xuan as usize].atk_bps += 520;
                }
                (EquipSetId::TianlongBrocade, 4) => {
                    s.crit_bps += 560;
                    s.cdr_bps += 360;
                }
                (EquipSetId::TianlongBrocade, 6) => {
                    s.elem[ElemAxis::Ice as usize].atk_bps += 680;
                    s.elem[ElemAxis::Xuan as usize].atk_bps += 680;
                    for ch in &mut s.elem {
                        ch.shred_bps += 720;
                    }
                }
                (EquipSetId::JiangnanDrunken, 2) => {
                    s.crit_bps += 420;
                    for ch in &mut s.elem {
                        ch.atk_bps += 200;
                    }
                }
                (EquipSetId::JiangnanDrunken, 4) => {
                    s.max_hp += 60;
                    for ch in &mut s.elem {
                        ch.atk_bps += 480;
                    }
                }
                (EquipSetId::JiangnanDrunken, 6) => {
                    s.crit_bps += 620;
                    for ch in &mut s.elem {
                        ch.atk_bps += 680;
                    }
                }
                _ => {}
            }
        }
        if self.pantry.meal_buff_ticks > 0 {
            s.max_hp += 60;
            for ch in &mut s.elem {
                ch.atk_bps += 300;
            }
        }
        if self.pantry.rest_buff_ticks > 0 {
            s.max_hp += 45;
            s.crit_bps += 250;
            for ch in &mut s.elem {
                ch.atk_bps += 250;
            }
        }
        // Respec-free meridian stance shift
        match self.stance {
            MeridianStance::Balanced => {
                s.max_hp += 40;
                s.crit_bps += 250;
            }
            MeridianStance::SwiftGale => {
                s.cdr_bps += 650;
                s.crit_bps += 600;
            }
            MeridianStance::FlameBreaker => {
                for ch in &mut s.elem {
                    ch.atk_bps += 420;
                    ch.shred_bps += 420;
                }
            }
            MeridianStance::IronBastion => {
                s.max_hp += 140;
                for ch in &mut s.elem {
                    ch.res_bps += 680;
                }
            }
        }
        // Bounded zero-P2W `奇珍阁` curio museum collection set bonuses (`2 / 4 / 6` provenances)
        let curio_bonus = self.curio_set_bonus();
        s.max_hp += curio_bonus.hp_flat;
        s.crit_bps += curio_bonus.crit_bps;
        s.cdr_bps += curio_bonus.cdr_bps;
        for ch in &mut s.elem {
            ch.atk_bps += curio_bonus.elem_atk_bps;
        }
        s.crit_bps = clamp_i32(s.crit_bps, 0, CRIT_CAP_BPS);
        s.cdr_bps = clamp_i32(s.cdr_bps, 0, CDR_CAP_BPS);
        for ch in &mut s.elem {
            *ch = ch.clamped();
        }
        // Compute deterministic trait-driven `轻功` stats from Uniform, Boots stars, SwiftGale stance & Wind manual
        let boots_stars = i32::from(self.gear[EquipSlot::Boots as usize].stars);
        let gale_rank = i32::from(self.manuals[0].rank);
        let stance_jump_bonus = if matches!(self.stance, MeridianStance::SwiftGale) {
            850
        } else {
            0
        };
        let stance_air_bonus = u8::from(matches!(self.stance, MeridianStance::SwiftGale));
        let (trait_kind, base_jump, base_air_jump, base_surge, grav, roof_bps, base_air_cnt, qi_c) =
            match self.uniform {
                HeroUniformId::XingzheCloth => (
                    QinggongTrait::SnowStride,
                    9_800,
                    8_800,
                    9_600,
                    22_500,
                    12_800,
                    2u8,
                    55,
                ),
                HeroUniformId::QixiaJade => (
                    QinggongTrait::CloudLadder,
                    11_200,
                    10_400,
                    10_200,
                    18_800,
                    13_200,
                    3u8,
                    45,
                ),
                HeroUniformId::MingFlameRobe => (
                    QinggongTrait::FlameVault,
                    10_200,
                    9_200,
                    12_400,
                    21_800,
                    13_400,
                    2u8,
                    60,
                ),
                HeroUniformId::SixDoorsFeiyu => (
                    QinggongTrait::ShadowRoof,
                    10_500,
                    9_600,
                    12_800,
                    21_200,
                    14_400,
                    2u8,
                    50,
                ),
                HeroUniformId::WindcliffIronGuard => (
                    QinggongTrait::FlameVault,
                    10_800,
                    9_600,
                    11_600,
                    20_600,
                    13_600,
                    3u8,
                    52,
                ),
                HeroUniformId::SilkRoadNomad => (
                    QinggongTrait::SnowStride,
                    10_400,
                    9_400,
                    12_200,
                    20_400,
                    14_200,
                    3u8,
                    44,
                ),
                HeroUniformId::JiangnanBlossom => (
                    QinggongTrait::CloudLadder,
                    11_000,
                    10_000,
                    11_800,
                    19_200,
                    14_000,
                    3u8,
                    42,
                ),
            };
        let fan_jump_bonus = if matches!(self.weapon_class, WeaponClass::Tieshan) {
            550
        } else {
            0
        };
        s.qinggong = QinggongStats {
            trait_kind,
            jump_impulse_mm_s: base_jump
                + boots_stars * 240
                + gale_rank * 120
                + stance_jump_bonus
                + fan_jump_bonus,
            air_jump_impulse_mm_s: base_air_jump + boots_stars * 200 + gale_rank * 100,
            air_surge_mm_s: base_surge + boots_stars * 260,
            gravity_mm_s2: grav,
            rooftop_speed_bps: roof_bps + boots_stars * 180,
            max_air_jumps: (base_air_cnt + stance_air_bonus + suit_extra_air_jump).min(4),
            qi_cost_x10: (qi_c - boots_stars * 3).max(25),
            can_breach_window: true,
        };
        s
    }

    /// Computes all active `2pc / 4pc / 6pc` equipment suite synergies (`套装共鸣`) across equipped gear.
    pub fn active_set_bonuses(&self) -> Vec<ActiveSetSynergy> {
        let mut counts = [0u8; 7];
        for item in &self.gear {
            let idx = (item.set_id as usize).min(6);
            if idx > 0 {
                counts[idx] = counts[idx].saturating_add(1);
            }
        }
        let mut out = Vec::new();
        for set in EquipSetId::SETS {
            let c = counts[set as usize];
            for tier in [2u8, 4, 6] {
                if c >= tier {
                    out.push(ActiveSetSynergy {
                        set,
                        pieces: c,
                        tier,
                        effect_zh: set.tier_effect_zh(tier),
                    });
                }
            }
        }
        out
    }

    /// Compact HUD badge string summarizing active equipment suit resonance (e.g. `醉仙桃花套 6/6`).
    pub fn suit_summary_zh(&self) -> String {
        let mut best_set = EquipSetId::None;
        let mut best_cnt = 0u8;
        for set in EquipSetId::SETS {
            let c = self.gear.iter().filter(|g| g.set_id == set).count() as u8;
            if c > best_cnt {
                best_cnt = c;
                best_set = set;
            }
        }
        if best_cnt >= 2 {
            format!("{} {best_cnt}件共鸣", best_set.name_zh())
        } else {
            "散件混搭".to_owned()
        }
    }

    /// Retunes 6 equipped slots into a cohesive martial suit family (respec-free zero-P2W showcase/preset).
    pub fn attune_suit_set(&mut self, set: EquipSetId) {
        if set == EquipSetId::None {
            return;
        }
        for slot_i in 0..6 {
            self.gear[slot_i].set_id = set;
        }
    }

    /// Bitmask over `STRONGHOLD_PROVENANCE` (`0..6`) marking collected stronghold curio origins.
    pub fn curio_provenance_mask(&self) -> u8 {
        let mut mask = 0u8;
        for r in &self.treasures {
            if let Some(pos) = STRONGHOLD_PROVENANCE
                .iter()
                .position(|&(site, _)| site == r.provenance_zh)
            {
                mask |= 1u8 << pos;
            }
        }
        mask
    }

    /// Computes active `奇珍阁` museum collection set bonus from unique stronghold provenances.
    pub fn curio_set_bonus(&self) -> CurioSetBonus {
        let unique = self.curio_provenance_mask().count_ones() as u8;
        if unique >= 8 {
            CurioSetBonus {
                unique_provenances: unique,
                tier_name_zh: "四海博物圣手",
                hp_flat: 165,
                elem_atk_bps: 950,
                crit_bps: 580,
                cdr_bps: 380,
            }
        } else if unique >= 6 {
            CurioSetBonus {
                unique_provenances: unique,
                tier_name_zh: "博物大宗师",
                hp_flat: 120,
                elem_atk_bps: 750,
                crit_bps: 450,
                cdr_bps: 300,
            }
        } else if unique >= 4 {
            CurioSetBonus {
                unique_provenances: unique,
                tier_name_zh: "博古通今",
                hp_flat: 70,
                elem_atk_bps: 450,
                crit_bps: 250,
                cdr_bps: 0,
            }
        } else if unique >= 2 {
            CurioSetBonus {
                unique_provenances: unique,
                tier_name_zh: "初窥门径",
                hp_flat: 30,
                elem_atk_bps: 200,
                crit_bps: 0,
                cdr_bps: 0,
            }
        } else {
            CurioSetBonus {
                unique_provenances: unique,
                tier_name_zh: "未成体系",
                hp_flat: 0,
                elem_atk_bps: 0,
                crit_bps: 0,
                cdr_bps: 0,
            }
        }
    }

    /// Serializes this `HeroBuild` into an owned serde DTO for JSON persistence.
    pub fn to_saved(&self) -> SavedHeroBuild {
        let save_item = |it: &CraftedItem| SavedItem {
            slot: it.slot,
            rarity: it.rarity,
            name_zh: it.name_zh.clone(),
            maker_zh: it.maker_zh.to_owned(),
            stars: it.stars,
            affixes: it.affixes,
            sockets: it.sockets,
            set_id: it.set_id,
            dna: it.dna,
        };
        SavedHeroBuild {
            uniform: self.uniform,
            stance: self.stance,
            manuals: self
                .manuals
                .iter()
                .map(|m| SavedManual {
                    id: m.id.to_owned(),
                    rank: m.rank,
                    insight: m.insight,
                })
                .collect(),
            gear: self.gear.iter().map(save_item).collect(),
            spare_jades: self.spare_jades.clone(),
            stash_gear: self.stash_gear.iter().map(save_item).collect(),
            treasures: self
                .treasures
                .iter()
                .map(|t| SavedTreasure {
                    name_zh: t.name_zh.to_owned(),
                    provenance_zh: t.provenance_zh.to_owned(),
                    rarity: t.rarity,
                    value_wen: t.value_wen,
                })
                .collect(),
            copper_wen: self.copper_wen,
            reforge_count: self.reforge_count,
            fuse_count: self.fuse_count,
            pantry: self.pantry,
            menpai: self.menpai,
            weapon_class: self.weapon_class,
        }
    }

    /// Reconstructs a validated `HeroBuild` from a deserialized JSON snapshot without leaking memory.
    pub fn from_saved(saved: &SavedHeroBuild) -> Self {
        let mut build = Self::starter();
        build.uniform = saved.uniform;
        build.stance = saved.stance;
        build.menpai = saved.menpai;
        build.weapon_class = saved.weapon_class;
        for sm in &saved.manuals {
            if let Some(target) = build.manuals.iter_mut().find(|m| m.id == sm.id) {
                target.rank = sm.rank.clamp(1, XinfaManual::MAX_RANK);
                target.insight = if target.rank >= XinfaManual::MAX_RANK {
                    0
                } else {
                    sm.insight.min(target.insight_to_next().saturating_sub(1))
                };
            }
        }
        let load_item = |si: &SavedItem| {
            let stars = si.stars.clamp(1, 6);
            let sockets = [
                JadeGem::new(si.sockets[0].kind, si.sockets[0].tier),
                JadeGem::new(si.sockets[1].kind, si.sockets[1].tier),
                JadeGem::new(si.sockets[2].kind, si.sockets[2].tier),
            ];
            let dna = if si.dna.is_valid() {
                si.dna
            } else {
                let mut h = 0x9E37_79B9u64 ^ (si.slot as u64);
                for b in si.name_zh.as_bytes() {
                    h = h.wrapping_mul(131).wrapping_add(u64::from(*b));
                }
                ItemDna::synthesize_legacy(si.slot, stars, si.set_id, h)
            };
            CraftedItem {
                slot: si.slot,
                // Tomb relics can have a higher rarity than their base star roll.
                rarity: si.rarity,
                name_zh: si.name_zh.clone(),
                maker_zh: intern_maker_or_provenance_zh(&si.maker_zh),
                stars,
                affixes: si.affixes,
                sockets,
                set_id: si.set_id,
                dna,
            }
        };
        for si in &saved.gear {
            let idx = (si.slot as usize).min(EQUIP_SLOT_COUNT - 1);
            build.gear[idx] = load_item(si);
        }
        build.spare_jades = saved
            .spare_jades
            .iter()
            .take(MAX_SPARE_JADES)
            .map(|g| JadeGem::new(g.kind, g.tier))
            .filter(|g| !g.is_empty())
            .collect();
        build.stash_gear = saved
            .stash_gear
            .iter()
            .take(MAX_STASH_GEAR)
            .map(load_item)
            .collect();
        // The common drop table stops at 36, but a tomb boss can grant a relic
        // beyond that number. Preserve every entry from the size-bounded slot.
        build.treasures = saved
            .treasures
            .iter()
            .map(|t| TreasureRelic {
                name_zh: intern_treasure_name_zh(&t.name_zh),
                provenance_zh: intern_maker_or_provenance_zh(&t.provenance_zh),
                rarity: t.rarity,
                value_wen: t.value_wen,
            })
            .collect();
        build.copper_wen = saved.copper_wen;
        build.reforge_count = saved.reforge_count;
        build.fuse_count = saved.fuse_count;
        build.pantry = saved.pantry;
        build
    }

    pub fn grant_combat_insight(
        &mut self,
        axis: ElemAxis,
        amount: u32,
    ) -> Option<(&'static str, u8)> {
        if let Some(manual) = self.manuals.iter_mut().find(|m| m.axis == axis)
            && manual.gain_insight(amount)
        {
            return Some((manual.name_zh, manual.rank));
        }
        None
    }

    pub fn reforge_slot(&mut self, slot_idx: usize, rng: &mut RngStream) -> &CraftedItem {
        let idx = slot_idx.min(EQUIP_SLOT_COUNT - 1);
        let slot = EquipSlot::ALL[idx];
        const MAKERS: [&str; 4] = ["欧冶诚", "宋文德", "苏怀远", "行者亲铸"];
        let maker = MAKERS[(self.reforge_count as usize) % MAKERS.len()];
        self.reforge_count = self.reforge_count.saturating_add(1);
        let old_sockets = self.gear[idx].sockets;
        let mut forged = CraftedItem::forge_with_rng(slot, rng, maker);
        // Preserve already-seated non-empty `灵玉` gems so reforging never destroys player inlays.
        for (slot_gem, &old_gem) in forged.sockets.iter_mut().zip(old_sockets.iter()) {
            if !old_gem.is_empty() {
                *slot_gem = old_gem;
            }
        }
        self.gear[idx] = forged;
        &self.gear[idx]
    }

    pub fn swap_inlay(&mut self, slot_idx: usize, socket_idx: usize, bag_idx: usize) {
        if self.spare_jades.is_empty() {
            return;
        }
        let si = slot_idx.min(EQUIP_SLOT_COUNT - 1);
        let bi = bag_idx.min(self.spare_jades.len() - 1);
        let prev = self.gear[si].swap_socket(socket_idx, self.spare_jades[bi]);
        if prev.is_empty() {
            self.spare_jades.remove(bi);
        } else {
            self.spare_jades[bi] = prev;
        }
    }

    /// Deterministic `三合一` (3-into-1) zero-break gem upgrade for the first matching triple in bag.
    pub fn fuse_first_jade_triple(&mut self) -> Option<JadeGem> {
        for i in 0..self.spare_jades.len() {
            let g = self.spare_jades[i];
            if g.is_empty() || g.tier >= MAX_JADE_TIER {
                continue;
            }
            let matches: Vec<usize> = self
                .spare_jades
                .iter()
                .enumerate()
                .filter_map(|(idx, &cand)| (cand == g).then_some(idx))
                .take(3)
                .collect();
            if matches.len() == 3 {
                for &rm in matches.iter().rev() {
                    self.spare_jades.remove(rm);
                }
                let upgraded = JadeGem::new(g.kind, g.tier + 1);
                self.spare_jades.push(upgraded);
                self.fuse_count = self.fuse_count.saturating_add(1);
                return Some(upgraded);
            }
        }
        None
    }

    /// Swaps a hoarded item from `stash_gear` into its matching equipped slot losslessly.
    pub fn equip_from_stash(&mut self, stash_idx: usize) -> Option<&CraftedItem> {
        if stash_idx >= self.stash_gear.len() {
            return None;
        }
        let incoming = self.stash_gear.remove(stash_idx);
        let slot_idx = incoming.slot as usize;
        let previous = std::mem::replace(&mut self.gear[slot_idx], incoming);
        self.stash_gear
            .insert(stash_idx.min(self.stash_gear.len()), previous);
        Some(&self.gear[slot_idx])
    }

    /// Zero-P2W artisan salvage smelter (`熔炼藏器`): melts a surplus stashed piece into copper
    /// coin plus one deterministic graded `灵玉` gem (drawn strictly from `RngStreamId::Loot`).
    pub fn salvage_stash_item(
        &mut self,
        stash_idx: usize,
        rng: &mut RngStream,
    ) -> Option<(String, u32, JadeGem)> {
        if stash_idx >= self.stash_gear.len() {
            return None;
        }
        let item = self.stash_gear.remove(stash_idx);
        let coins = u32::from(item.stars) * 180 + 120;
        self.copper_wen = self.copper_wen.saturating_add(coins);
        let kind = if rng.chance_bps(6_500) {
            match ElemAxis::from_u8(item.affixes.elem_axis) {
                ElemAxis::Ice => JadeInlay::ColdSpring,
                ElemAxis::Fire => JadeInlay::CinnabarCore,
                ElemAxis::Xuan => JadeInlay::AzureThunder,
                ElemAxis::Poison => JadeInlay::BambooVenom,
            }
        } else {
            JadeInlay::random_kind(rng.next_u32())
        };
        let tier = item.stars.div_ceil(2).clamp(1, 3);
        let gem = JadeGem::new(kind, tier);
        if self.spare_jades.len() < MAX_SPARE_JADES {
            self.spare_jades.push(gem);
        }
        Some((item.name_zh, coins, gem))
    }

    /// M15 Ore-Enhanced Master Forging: consumes 1 gathered ore (`寒铁矿石` or `赤铜精砂`) + `260 文`
    /// copper to guarantee an Artisan-to-Mythic `4★–6★` roll on `slot_idx` with zero breakage.
    pub fn ore_master_forge(
        &mut self,
        slot_idx: usize,
        rng: &mut RngStream,
    ) -> Option<(CraftedItem, MaterialKind)> {
        if slot_idx >= EQUIP_SLOT_COUNT || self.copper_wen < 260 {
            return None;
        }
        let ore = if self.pantry.counts[MaterialKind::StarIronShard as usize] > 0 {
            MaterialKind::StarIronShard
        } else if self.pantry.counts[MaterialKind::ColdIronOre as usize] > 0 {
            MaterialKind::ColdIronOre
        } else if self.pantry.counts[MaterialKind::CinnabarOre as usize] > 0 {
            MaterialKind::CinnabarOre
        } else {
            return None;
        };
        self.pantry.counts[ore as usize] -= 1;
        self.copper_wen -= 260;
        let roll = rng.range_i32(0, 99);
        let stars = if matches!(ore, MaterialKind::StarIronShard) {
            if roll < 42 { 6 } else { 5 }
        } else if roll < 18 {
            6
        } else if roll < 58 {
            5
        } else {
            4
        };
        let slot = EquipSlot::ALL[slot_idx];
        let prev_sockets = self.gear[slot_idx].sockets;
        let mut forged = CraftedItem::roll_with_stars(slot, stars, rng, "玄铁打铁铺");
        forged.sockets = prev_sockets;
        self.gear[slot_idx] = forged.clone();
        self.reforge_count = self.reforge_count.saturating_add(1);
        Some((forged, ore))
    }

    /// Sells 1 unit of `kind` at the local region's dynamic arbitrage price (zero P2W).
    pub fn sell_material(
        &mut self,
        kind: MaterialKind,
        region_u8: u8,
        daily_flux_bps: u16,
    ) -> Option<u32> {
        let slot = &mut self.pantry.counts[kind as usize];
        if *slot == 0 {
            return None;
        }
        *slot -= 1;
        let price = kind.regional_price_wen(region_u8, daily_flux_bps);
        self.copper_wen = self.copper_wen.saturating_add(price);
        self.pantry.trade_profit_wen = self.pantry.trade_profit_wen.saturating_add(price);
        Some(price)
    }

    /// Deterministic raid treasure chest payout: rich copper haul, guaranteed high-tier gear
    /// stamped with the raided site provenance, 2 graded `灵玉` gems, and 1 collectible curio.
    pub fn open_raid_chest(
        &mut self,
        provenance_zh: &'static str,
        min_stars: u8,
        rng: &mut RngStream,
    ) -> (u32, Vec<LootDrop>) {
        let floor = min_stars.clamp(3, 6);
        let coins = rng.range_i32(i32::from(floor) * 260, i32::from(floor) * 520) as u32;
        self.copper_wen = self.copper_wen.saturating_add(coins);
        let mut out = Vec::with_capacity(4);

        let slot = EquipSlot::ALL[(rng.next_u32() as usize) % EQUIP_SLOT_COUNT];
        let bonus = u8::from(rng.chance_bps(4_200));
        let stars = (floor + bonus).min(6);
        let mut item = CraftedItem::roll_with_stars(slot, stars, rng, provenance_zh);
        if stars < 6 {
            item.sockets[2] = JadeGem::default();
        }
        if self.stash_gear.len() >= MAX_STASH_GEAR {
            self.stash_gear.remove(0);
        }
        self.stash_gear.push(item.clone());
        out.push(LootDrop::Gear(item));

        let gem_floor = (floor.saturating_sub(1)).clamp(2, 5);
        for _ in 0..2 {
            let kind = JadeInlay::random_kind(rng.next_u32());
            let tier = (gem_floor + u8::from(rng.chance_bps(3_200))).min(MAX_JADE_TIER);
            let gem = JadeGem::new(kind, tier);
            if self.spare_jades.len() < MAX_SPARE_JADES {
                self.spare_jades.push(gem);
            }
            out.push(LootDrop::Gem(gem));
        }

        const RELICS: [(&str, u32); 10] = [
            ("昭陵蟠龙玉圭", 5_600),
            ("秘色青瓷莲盏", 2_400),
            ("前朝海兽铜镜", 1_950),
            ("西夏鎏金兵符", 3_800),
            ("敦煌飞天残卷", 2_900),
            ("南海夜明鲛珠", 6_200),
            ("凌霄镇关虎符", 5_900),
            ("定窑白釉刻花瓶", 3_400),
            ("焦尾断纹古琴", 4_800),
            ("天山寒玉如意", 6_800),
        ];
        let (name_zh, base_val) = RELICS[(rng.next_u32() as usize) % RELICS.len()];
        let relic = TreasureRelic {
            name_zh,
            provenance_zh,
            rarity: ItemRarity::from_stars(stars),
            value_wen: base_val,
        };
        if self.treasures.len() < 36 {
            self.treasures.push(relic.clone());
        }
        out.push(LootDrop::Treasure(relic));
        (coins, out)
    }

    /// Rolls a deterministic drop (`铜钱` + equipment / tiered `灵玉` / Song treasure curio).
    pub fn roll_enemy_loot(&mut self, is_boss: bool, rng: &mut RngStream) -> Option<LootDrop> {
        self.copper_wen = self.copper_wen.saturating_add(rng.range_i32(
            if is_boss { 420 } else { 45 },
            if is_boss { 960 } else { 140 },
        ) as u32);
        let drop_chance = if is_boss { 10_000 } else { 6_200 };
        if !rng.chance_bps(drop_chance) {
            return None;
        }
        let site = STRONGHOLD_PROVENANCE[(rng.next_u32() as usize) % STRONGHOLD_PROVENANCE.len()].0;
        let bucket = rng.range_i32(1, 100);
        if bucket <= 42 {
            let item = CraftedItem::drop_with_rng(is_boss, rng, site);
            if self.stash_gear.len() >= MAX_STASH_GEAR {
                self.stash_gear.remove(0);
            }
            self.stash_gear.push(item.clone());
            Some(LootDrop::Gear(item))
        } else if bucket <= 78 {
            let kind = JadeInlay::random_kind(rng.next_u32());
            let tier = if is_boss {
                rng.range_i32(2, 4) as u8
            } else {
                rng.range_i32(1, 2) as u8
            };
            let gem = JadeGem::new(kind, tier);
            if self.spare_jades.len() < MAX_SPARE_JADES {
                self.spare_jades.push(gem);
            }
            Some(LootDrop::Gem(gem))
        } else {
            const CURIOS: [(&str, ItemRarity, u32); 10] = [
                ("前朝海兽铜镜", ItemRarity::Rare, 820),
                ("秘色青瓷莲盏", ItemRarity::Epic, 1_850),
                ("敦煌飞天残卷", ItemRarity::Epic, 2_100),
                ("黑风寨密账", ItemRarity::Fine, 420),
                ("南海夜明鲛珠", ItemRarity::Mythic, 4_800),
                ("西夏鎏金残印", ItemRarity::Rare, 1_120),
                ("楼兰织锦残幅", ItemRarity::Epic, 2_350),
                ("武当七星古剑匣", ItemRarity::Mythic, 5_100),
                ("汴京清明长卷摹本", ItemRarity::Epic, 2_950),
                ("赤铜八卦炼丹鼎", ItemRarity::Rare, 1_680),
            ];
            let (name_zh, rarity, value_wen) = CURIOS[(rng.next_u32() as usize) % CURIOS.len()];
            let relic = TreasureRelic {
                name_zh,
                provenance_zh: site,
                rarity,
                value_wen,
            };
            if self.treasures.len() < 36 {
                self.treasures.push(relic.clone());
            }
            Some(LootDrop::Treasure(relic))
        }
    }

    /// M16 Site Investigation Case Resolution: awards deterministic copper bounty & `传世` Song curio.
    pub fn grant_investigation_reward(&mut self, case_id: u8) -> (&'static str, u32, &'static str) {
        self.pantry.cases_solved |= 1u8 << (case_id & 7);
        let (case_zh, bounty, relic_zh, relic_val) = match case_id {
            0 => ("清河漕运奇案", 1_200u32, "清明漕运玉玺", 3_600u32),
            _ => ("昭陵秘钥考据", 1_500u32, "昭陵星宿玉圭", 4_500u32),
        };
        self.copper_wen = self.copper_wen.saturating_add(bounty);
        if self.treasures.len() < 36 {
            self.treasures.push(TreasureRelic {
                name_zh: relic_zh,
                provenance_zh: "悬案告破",
                rarity: ItemRarity::Mythic,
                value_wen: relic_val,
            });
        }
        (case_zh, bounty, relic_zh)
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.uniform as u8)
            .u8(self.stance as u8)
            .u8(self.menpai as u8)
            .u8(self.weapon_class as u8)
            .u32(self.copper_wen)
            .u32(self.reforge_count)
            .u32(self.fuse_count)
            .u32(self.pantry.dishes_cooked)
            .u32(self.pantry.lodging_nights)
            .u32(self.pantry.trade_profit_wen)
            .u32(u32::from(self.pantry.meal_buff_ticks))
            .u32(u32::from(self.pantry.rest_buff_ticks))
            .u8(self.pantry.clues_found)
            .u8(self.pantry.cases_solved)
            .u32(self.stash_gear.len() as u32)
            .u32(self.spare_jades.len() as u32)
            .u32(self.treasures.len() as u32);
        if self.pantry.lotus_receipts > 0 {
            h.u32(u32::from(self.pantry.lotus_receipts));
        }
        for c in self.pantry.counts {
            h.u32(u32::from(c));
        }
        for m in &self.manuals {
            h.u8(m.rank).u32(m.insight);
        }
        for g in &self.gear {
            h.u8(g.stars)
                .u8(g.rarity as u8)
                .u8(g.set_id as u8)
                .i32(g.affixes.elem_atk_bps)
                .i32(g.affixes.shred_bps);
            for j in g.sockets {
                h.u8(j.kind as u8).u8(j.tier);
            }
        }
    }
}

#[inline]
const fn clamp_i32(v: i32, lo: i32, hi: i32) -> i32 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RngService;
    use crate::RngStreamId;

    #[test]
    fn elemental_stats_and_multiplier_stay_strictly_bounded() {
        let extreme = ElemTriple {
            atk_bps: 99_999,
            res_bps: 99_999,
            shred_bps: -400,
        }
        .clamped();
        assert_eq!(extreme.atk_bps, ELEM_STAT_CAP_BPS);
        assert_eq!(extreme.res_bps, ELEM_STAT_CAP_BPS);
        assert_eq!(extreme.shred_bps, 0);

        let low = ElemTriple::damage_multiplier_bps(0, 0, 40_000);
        let high = ElemTriple::damage_multiplier_bps(40_000, 40_000, 0);
        assert!(low >= 5_500);
        assert!(high <= 15_000);
    }

    #[test]
    fn forge_is_deterministic_and_inlay_swap_is_lossless() {
        let mut r1 = RngService::new(77);
        let mut r2 = RngService::new(77);
        let mut b1 = HeroBuild::starter();
        let mut b2 = HeroBuild::starter();
        b1.reforge_slot(0, r1.stream(RngStreamId::Loot));
        b2.reforge_slot(0, r2.stream(RngStreamId::Loot));
        assert_eq!(b1.gear[0], b2.gear[0]);
        assert!((2..=6).contains(&b1.gear[0].stars));

        let before_socket = b1.gear[0].sockets[0];
        let before_bag = b1.spare_jades[0];
        b1.swap_inlay(0, 0, 0);
        assert_eq!(b1.gear[0].sockets[0], before_bag);
        assert_eq!(b1.spare_jades[0], before_socket);

        // Starter satchel carries three CinnabarCore II gems ready for 3-into-1 synthesis.
        let fused = b2
            .fuse_first_jade_triple()
            .expect("expected 3-into-1 fusion");
        assert_eq!(fused, JadeGem::new(JadeInlay::CinnabarCore, 3));

        // Deterministic boss loot drop roll on isolated Loot stream.
        let drop1 = b1.roll_enemy_loot(true, r1.stream(RngStreamId::Loot));
        assert!(drop1.is_some());

        b1.stance = b1.stance.next();
        b1.uniform = b1.uniform.next();
        let st = b1.compute_stats();
        assert!(st.cdr_bps <= CDR_CAP_BPS);
        assert!(st.crit_bps <= CRIT_CAP_BPS);
        for ch in st.elem {
            assert!(ch.atk_bps <= ELEM_STAT_CAP_BPS);
            assert!(ch.res_bps <= ELEM_STAT_CAP_BPS);
            assert!(ch.shred_bps <= ELEM_STAT_CAP_BPS);
        }
    }

    #[test]
    fn curio_set_bonuses_and_json_save_roundtrip_preserve_build_state() {
        let mut build = HeroBuild::starter();
        // Starter has 3 distinct stronghold provenances -> `初窥门径` (tier 2)
        let b3 = build.curio_set_bonus();
        assert_eq!(b3.unique_provenances, 3);
        assert_eq!(b3.tier_name_zh, "初窥门径");
        let hp3 = build.compute_stats().max_hp;

        // Adding a 4th distinct provenance unlocks `博古通今`
        build.treasures.push(TreasureRelic {
            name_zh: "昭陵蟠龙玉圭",
            provenance_zh: "昭陵地宫",
            rarity: ItemRarity::Mythic,
            value_wen: 5_600,
        });
        let b4 = build.curio_set_bonus();
        assert_eq!(b4.unique_provenances, 4);
        assert_eq!(b4.tier_name_zh, "博古通今");
        assert!(build.compute_stats().max_hp > hp3);

        // Adding the remaining 2 unlocks `博物大宗师`
        for &(prov, name) in &[("伏牛山寨", "西夏鎏金兵符"), ("黑风外哨", "黑风寨密账")]
        {
            build.treasures.push(TreasureRelic {
                name_zh: name,
                provenance_zh: prov,
                rarity: ItemRarity::Epic,
                value_wen: 2_100,
            });
        }
        let b6 = build.curio_set_bonus();
        assert_eq!(b6.unique_provenances, 6);
        assert_eq!(b6.tier_name_zh, "博物大宗师");

        let snap = SaveSnapshot {
            format_version: SAVE_FORMAT_VERSION,
            world_seed: 42,
            tick: 1_234,
            player_kills: 19,
            raid_tier: 2,
            raid_clears: 3,
            chest_opened: vec![true, false, true, true, false, true, true],
            hero_build: build.to_saved(),
            world_v2: None,
        };
        let json = snap.to_json_pretty().expect("serialize snapshot");
        assert!(!json.contains("world_v2"));
        let loaded = SaveSnapshot::from_json(&json).expect("deserialize snapshot");
        assert_eq!(loaded, snap);
        assert!(!loaded.is_world_v2());
        let restored = HeroBuild::from_saved(&loaded.hero_build);
        assert_eq!(restored, build);
        assert_eq!(restored.compute_stats(), build.compute_stats());

        // Malformed v2 without world_v2 payload must be rejected cleanly.
        let mut malformed = snap.clone();
        malformed.format_version = SAVE_FORMAT_VERSION_V2;
        let malformed_json = malformed.to_json_pretty().expect("serialize malformed");
        assert!(SaveSnapshot::from_json(&malformed_json).is_err());

        // Valid v2 snapshot preserves world_v2 payload & RNG stream cursors losslessly.
        let mut rng = RngService::new(42);
        let _ = rng.stream(RngStreamId::Loot).next_u64();
        let _ = rng.stream(RngStreamId::World).next_u64();
        let snap_v2 = SaveSnapshot {
            format_version: SAVE_FORMAT_VERSION_V2,
            world_v2: Some(WorldSaveSnapshot {
                world_state_hash_hex: "0123456789abcdef".to_owned(),
                rng: rng.clone(),
                world: SavedWorldProgress {
                    active_region: 14,
                    day_count: 9,
                    solar_hour_bps: 4_320,
                    ..Default::default()
                },
                player: SavedPlayerWorldState {
                    x_mm: 1_852_000,
                    z_mm: 2_204_000,
                    yaw_u16: 16_384,
                    hp: 210,
                    max_hp: 260,
                    ..Default::default()
                },
                tomb: SavedTombState::default(),
                bounties: SavedBountyBoard::default(),
                banquet: SavedBanquetState::default(),
                culinary: SavedCulinaryState::default(),
                companions: SavedCompanionSquad::default(),
                story: SavedStoryLedger::default(),
                raids: SavedRaidsState::default(),
                living_campaign: SavedLivingCampaign::default(),
                outer_bosses: SavedOuterBossesCrypts::default(),
                narrative_exam: SavedNarrativeExam::default(),
            }),
            ..snap
        };
        let json_v2 = snap_v2.to_json_pretty().expect("serialize v2 snapshot");
        let loaded_v2 = SaveSnapshot::from_json(&json_v2).expect("deserialize v2 snapshot");
        assert_eq!(loaded_v2, snap_v2);
        assert!(loaded_v2.is_world_v2());
        assert_eq!(
            loaded_v2.world_v2.as_ref().unwrap().rng.all_states(),
            rng.all_states()
        );
    }
}
