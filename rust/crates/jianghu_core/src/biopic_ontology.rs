//! M41 Culinary Master Biopic Narrative & Bergson × Spinoza Atomic Spatiotemporal Ontology.
//!
//! Pure deterministic integer/fixed-point core definitions (`zero` floats, `zero` scene-tree coupling)
//! uniting:
//! - **Seven Biopic Acts (`《味圣行纪 · 庖丁化境》`)** honoring eight global culinary cinema traditions
//!   (*The Taste of Things*, *中华小当家*, *食神*, *The Bear*, *Flux Gourmet*, *The Menu*,
//!   *The Cook, the Thief, His Wife & Her Lover*, and *Chef*).
//! - **Eight Extreme Ecological Frontiers** (**Desert, Wasteland, Glacier, Swamp, Tropic Rainforest,
//!   Volcano, Deep Ocean, Secluded Hermit Peaks**) yielding **16 Rare Atomic Ingredients** and
//!   **8 Hermit Anecdote Cooking Tricks**.
//! - **Four High-Security Vault & Viceroy Mansion Heists** liberating **8 Legendary Cookers** and
//!   hoarded imperial ingredients.
//! - **Ten Instrumental Disciplines** mastered as means to serve and protect the culinary quest.
//! - **Bergsonian Triad** (*Matter & Memory* inverted cone `S–AB`, qualitative *Durée*, and
//!   *Creative Evolution* combinatorial infinity via 64-bit `CulinaryEpiphanyHash`).
//! - **Spinoza Paradigm** (*Deus sive Natura* monism, *Conatus* striving, and five *Affects*:
//!   *Laetitia*, *Tristitia*, *Cupiditas*, *Invidia*, and *Amor Intellectualis*).

use crate::UiLocale;
use serde::{Deserialize, Serialize};

pub const EXTREME_FRONTIER_COUNT: usize = 8;
pub const RARE_INGREDIENT_COUNT: usize = 16;
pub const LEGENDARY_COOKER_COUNT: usize = 8;
pub const ANECDOTE_TRICK_COUNT: usize = 8;
pub const HIGH_SECURITY_VAULT_COUNT: usize = 4;
pub const INSTRUMENTAL_AXIS_COUNT: usize = 10;
pub const POWER_WEB_CAST_COUNT: usize = 10;
pub const BIOPIC_ACT_COUNT: usize = 7;

/// The 7 dramatic acts of `《味圣行纪 · 庖丁化境》`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum BiopicActId {
    /// Born in Apricot-Hearth Village; divine palate awakening; breaking free from village petty strife.
    #[default]
    VillageHearthAwakening = 0,
    /// Forging the kitchen brigade & sharpening all 10 instrumental means (martial, trade, rhetoric, strength, capital).
    BrigadeAndInstrumentalCraft = 1,
    /// Fanatical expeditions across all 8 extreme ecological frontiers for rare atomic ingredients & hermit tricks.
    EightExtremeFrontiers = 2,
    /// Manic nocturnal Qinggong infiltrations into High-Security Vaults & Viceroy Mansions for legendary cookers.
    ManiacVaultHeists = 3,
    /// Friendship, culinary romance & marriage colliding with Envy (*Invidia*) across the Power Web.
    RomanceAndPowerWeb = 4,
    /// Surreal aristocratic banquet trial pitting gilded vanity against honest memory-saturated charcoal cuisine.
    DecadentBanquetTrial = 5,
    /// Transcending worldly strife into saint-like Bergsonian Creative Evolution & infinite open-hearth legacy.
    SaintCreativeEvolution = 6,
}

impl BiopicActId {
    pub const ALL: [Self; BIOPIC_ACT_COUNT] = [
        Self::VillageHearthAwakening,
        Self::BrigadeAndInstrumentalCraft,
        Self::EightExtremeFrontiers,
        Self::ManiacVaultHeists,
        Self::RomanceAndPowerWeb,
        Self::DecadentBanquetTrial,
        Self::SaintCreativeEvolution,
    ];

    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::VillageHearthAwakening,
            1 => Self::BrigadeAndInstrumentalCraft,
            2 => Self::EightExtremeFrontiers,
            3 => Self::ManiacVaultHeists,
            4 => Self::RomanceAndPowerWeb,
            5 => Self::DecadentBanquetTrial,
            _ => Self::SaintCreativeEvolution,
        }
    }

    pub const fn next(self) -> Self {
        let n = self as u8;
        Self::from_u8(if n < 6 { n + 1 } else { 6 })
    }

    pub const fn title_zh(self) -> &'static str {
        match self {
            Self::VillageHearthAwakening => "第一幕 · 村灶启明",
            Self::BrigadeAndInstrumentalCraft => "第二幕 · 庖丁入世",
            Self::EightExtremeFrontiers => "第三幕 · 八极寻珍",
            Self::ManiacVaultHeists => "第四幕 · 窃鼎闯府",
            Self::RomanceAndPowerWeb => "第五幕 · 情火恩仇",
            Self::DecadentBanquetTrial => "第六幕 · 暗宴试炼",
            Self::SaintCreativeEvolution => "第七幕 · 庖丁化境",
        }
    }

    pub const fn title_en(self) -> &'static str {
        match self {
            Self::VillageHearthAwakening => "Act I · Apricot Hearth Awakening",
            Self::BrigadeAndInstrumentalCraft => "Act II · Brigade & Instrumental Means",
            Self::EightExtremeFrontiers => "Act III · Eight Extreme Frontiers",
            Self::ManiacVaultHeists => "Act IV · Maniac Viceroy Vault Heists",
            Self::RomanceAndPowerWeb => "Act V · Romance, Envy & Power Web",
            Self::DecadentBanquetTrial => "Act VI · Decadent Banquet Trial",
            Self::SaintCreativeEvolution => "Act VII · Saint-Like Creative Evolution",
        }
    }

    pub fn title(self, locale: UiLocale) -> String {
        locale.pick(self.title_zh(), self.title_en())
    }

    pub const fn cinema_motif_zh(self) -> &'static str {
        match self {
            Self::VillageHearthAwakening => "《味觉之爱》×《中华小当家》：陋灶生神味，天启破尘樊",
            Self::BrigadeAndInstrumentalCraft => {
                "《熊家餐馆》×《落魄大厨》：唯诺灶台，十艺皆为烹调之器"
            }
            Self::EightExtremeFrontiers => {
                "《中华小当家》×《山海经》：踏遍沙荒冰沼雨林火山海渊绝峰"
            }
            Self::ManiacVaultHeists => {
                "《食神》×《厨师、大盗、他的太太和她的情人》：夜闯节度地窖只为一口宝镬"
            }
            Self::RomanceAndPowerWeb => {
                "《味觉之爱》×《饮食无政府主义》：灶前结发恩爱，权网妒火暗涌"
            }
            Self::DecadentBanquetTrial => "《菜单》×《食神》：拆穿浮华暗宴，一碗炭火葱油黯然销魂",
            Self::SaintCreativeEvolution => {
                "柏格森《创造进化论》×斯宾诺莎《伦理学》：一碗藏宇宙，味极无穷"
            }
        }
    }

    pub const fn cinema_motif_en(self) -> &'static str {
        match self {
            Self::VillageHearthAwakening => {
                "Taste of Things x Cooking Master Boy: Humble clay hearth, divine palate breaks village chains"
            }
            Self::BrigadeAndInstrumentalCraft => {
                "The Bear x Chef: Relentless brigade discipline; 10 worldly arts forged as culinary tools"
            }
            Self::EightExtremeFrontiers => {
                "Eight Extreme Biomes: Desert, Wasteland, Glacier, Swamp, Rainforest, Volcano, Ocean, Peaks"
            }
            Self::ManiacVaultHeists => {
                "God of Cookery x The Cook, The Thief: Manic rooftop heists into Viceroy vaults for cookware"
            }
            Self::RomanceAndPowerWeb => {
                "Taste of Things x Flux Gourmet: Culinary marriage & brotherhood vs Envy (Invidia) plots"
            }
            Self::DecadentBanquetTrial => {
                "The Menu x God of Cookery: Shattering decadent elitist banquet with one honest charcoal bowl"
            }
            Self::SaintCreativeEvolution => {
                "Bergson Creative Evolution x Spinoza Amor Intellectualis: Infinite memory in every dish"
            }
        }
    }

    pub fn cinema_motif(self, locale: UiLocale) -> String {
        locale.pick(self.cinema_motif_zh(), self.cinema_motif_en())
    }
}

/// Spinoza's five foundational Affects (*Ethics*, Parts III–V) driving the Power Web & palate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SpinozaAffect {
    /// Joy: transition from lesser to greater perfection & power of acting.
    Laetitia = 0,
    /// Sadness: transition to lesser perfection, grief, burnt broth, betrayal.
    Tristitia = 1,
    /// Obsessive Conatus / Fanatical Desire: driving extreme terrain marches & manic vault heists.
    #[default]
    Cupiditas = 2,
    /// Envy: pain at another's culinary joy — fuels Viceroy & Imperial Chief conspiracies.
    Invidia = 3,
    /// Intellectual Love of Nature (*scientia intuitiva*): understanding causal unity of cosmos & hearth.
    AmorIntellectualis = 4,
}

impl SpinozaAffect {
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Laetitia => "欢悦 (Laetitia)",
            Self::Tristitia => "哀抑 (Tristitia)",
            Self::Cupiditas => "痴欲 (Cupiditas)",
            Self::Invidia => "嫉火 (Invidia)",
            Self::AmorIntellectualis => "理智之爱 (Amor)",
        }
    }

    pub const fn label_en(self) -> &'static str {
        match self {
            Self::Laetitia => "Joy (Laetitia)",
            Self::Tristitia => "Sadness (Tristitia)",
            Self::Cupiditas => "Obsessive Conatus (Cupiditas)",
            Self::Invidia => "Envy (Invidia)",
            Self::AmorIntellectualis => "Intellectual Love (Amor)",
        }
    }

    pub fn label(self, locale: UiLocale) -> String {
        locale.pick(self.label_zh(), self.label_en())
    }
}

/// All 8 Extreme Ecological Frontiers where rare atomic ingredients and hermit tricks originate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum ExtremeFrontier {
    Desert = 0,
    Wasteland = 1,
    Glacier = 2,
    Swamp = 3,
    TropicRainforest = 4,
    Volcano = 5,
    DeepOcean = 6,
    SecludedPeak = 7,
}

impl ExtremeFrontier {
    pub const ALL: [Self; EXTREME_FRONTIER_COUNT] = [
        Self::Desert,
        Self::Wasteland,
        Self::Glacier,
        Self::Swamp,
        Self::TropicRainforest,
        Self::Volcano,
        Self::DeepOcean,
        Self::SecludedPeak,
    ];

    pub const fn from_u8(v: u8) -> Self {
        match v % 8 {
            0 => Self::Desert,
            1 => Self::Wasteland,
            2 => Self::Glacier,
            3 => Self::Swamp,
            4 => Self::TropicRainforest,
            5 => Self::Volcano,
            6 => Self::DeepOcean,
            _ => Self::SecludedPeak,
        }
    }

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Desert => "祁连赤岩大漠",
            Self::Wasteland => "河西黑石荒原",
            Self::Glacier => "沧浪万载冰川",
            Self::Swamp => "云梦瘴雾大泽",
            Self::TropicRainforest => "岭南热带密林",
            Self::Volcano => "滇西硫火火山",
            Self::DeepOcean => "东海黑潮深海",
            Self::SecludedPeak => "武当幽谷绝峰",
        }
    }

    pub const fn name_en(self) -> &'static str {
        match self {
            Self::Desert => "Qilian Red-Rock Desert",
            Self::Wasteland => "Hexi Black-Gobi Wasteland",
            Self::Glacier => "Canglang Eternal Glacier",
            Self::Swamp => "Yunmeng Miasma Swamp",
            Self::TropicRainforest => "Lingnan Tropic Rainforest",
            Self::Volcano => "Dianxi Sulfur Volcano",
            Self::DeepOcean => "Kuroshio Abyssal Ocean",
            Self::SecludedPeak => "Wudang Secluded Peaks",
        }
    }

    /// Physical spatiotemporal signature `(elevation_m, ambient_temp_c10, humidity_bps, hazard_bps)`.
    pub const fn matter_envelope(self) -> (i16, i16, u16, u16) {
        match self {
            Self::Desert => (1420, 410, 1200, 6200),
            Self::Wasteland => (1680, 95, 1600, 5800),
            Self::Glacier => (4860, -145, 3800, 8400),
            Self::Swamp => (42, 285, 9400, 7400),
            Self::TropicRainforest => (310, 330, 9600, 7200),
            Self::Volcano => (2240, 640, 2900, 9100),
            Self::DeepOcean => (-180, 45, 10_000, 8800),
            Self::SecludedPeak => (1890, 110, 6800, 6600),
        }
    }
}

/// Bergsonian `MatterAtom`: concrete spatiotemporal physical provenance of an atomic ingredient.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatterAtom {
    pub id: u8,
    pub frontier: ExtremeFrontier,
    pub name_zh: &'static str,
    pub name_en: &'static str,
    pub flavor_note_zh: &'static str,
    pub elevation_m: i16,
    pub ambient_temp_c10: i16,
    pub humidity_bps: u16,
    pub umami_bps: u16,
    pub mineral_sig: u32,
}

/// All 16 Rare Atomic Ingredients across the 8 extreme frontiers (2 per extreme terrain).
pub const RARE_ATOMIC_INGREDIENTS: [MatterAtom; RARE_INGREDIENT_COUNT] = [
    MatterAtom {
        id: 0,
        frontier: ExtremeFrontier::Desert,
        name_zh: "瀚海赤岩盐晶",
        name_en: "Gobi Red-Rock Salt Crystal",
        flavor_note_zh: "极干旷野矿盐回甘",
        elevation_m: 1420,
        ambient_temp_c10: 410,
        humidity_bps: 1200,
        umami_bps: 8600,
        mineral_sig: 0xD5E1_0001,
    },
    MatterAtom {
        id: 1,
        frontier: ExtremeFrontier::Desert,
        name_zh: "鸣沙胡杨地炙羊脂",
        name_en: "Singing-Sand Pit-Roast Tallow",
        flavor_note_zh: "炽沙锁油脂香穿透",
        elevation_m: 1380,
        ambient_temp_c10: 435,
        humidity_bps: 1100,
        umami_bps: 8900,
        mineral_sig: 0xD5E1_0002,
    },
    MatterAtom {
        id: 2,
        frontier: ExtremeFrontier::Wasteland,
        name_zh: "风干戈壁赤蒿菌",
        name_en: "Wind-Cured Alkali Morel",
        flavor_note_zh: "朔风百日浓缩焦鲜",
        elevation_m: 1680,
        ambient_temp_c10: 95,
        humidity_bps: 1600,
        umami_bps: 9200,
        mineral_sig: 0xBA57_0003,
    },
    MatterAtom {
        id: 3,
        frontier: ExtremeFrontier::Wasteland,
        name_zh: "陨铁古井碱卤",
        name_en: "Meteor-Iron Well Brine",
        flavor_note_zh: "铁矿微苦激出千层甜",
        elevation_m: 1710,
        ambient_temp_c10: 80,
        humidity_bps: 1800,
        umami_bps: 8100,
        mineral_sig: 0xBA57_0004,
    },
    MatterAtom {
        id: 4,
        frontier: ExtremeFrontier::Glacier,
        name_zh: "万载玄冰雪莲蜜",
        name_en: "Glacial Snow-Lotus Nectar",
        flavor_note_zh: "冰锋透骨清冽花魂",
        elevation_m: 4860,
        ambient_temp_c10: -145,
        humidity_bps: 3800,
        umami_bps: 9500,
        mineral_sig: 0x61AC_0005,
    },
    MatterAtom {
        id: 5,
        frontier: ExtremeFrontier::Glacier,
        name_zh: "冰裂潭极寒裂腹鱼",
        name_en: "Sub-Glacial Ice-Cleft Trout",
        flavor_note_zh: "零下雪脂入口即化",
        elevation_m: 4420,
        ambient_temp_c10: -110,
        humidity_bps: 4200,
        umami_bps: 9400,
        mineral_sig: 0x61AC_0006,
    },
    MatterAtom {
        id: 6,
        frontier: ExtremeFrontier::Swamp,
        name_zh: "云梦黑泥松花莲实",
        name_en: "Peat-Bog Black Lotus Heart",
        flavor_note_zh: "泥沼微酵清苦化甘",
        elevation_m: 42,
        ambient_temp_c10: 285,
        humidity_bps: 9400,
        umami_bps: 8800,
        mineral_sig: 0x5BA0_0007,
    },
    MatterAtom {
        id: 7,
        frontier: ExtremeFrontier::Swamp,
        name_zh: "瘴雾千年黑松露汁",
        name_en: "Miasma Bog Black Truffle Dew",
        flavor_note_zh: "深泽腐殖幽暗奇香",
        elevation_m: 38,
        ambient_temp_c10: 270,
        humidity_bps: 9600,
        umami_bps: 9650,
        mineral_sig: 0x5BA0_0008,
    },
    MatterAtom {
        id: 8,
        frontier: ExtremeFrontier::TropicRainforest,
        name_zh: "岭南雨林红豆蔻花露",
        name_en: "Rainforest Red Cardamom Nectar",
        flavor_note_zh: "赤道雷雨辛烈芳韵",
        elevation_m: 310,
        ambient_temp_c10: 330,
        humidity_bps: 9600,
        umami_bps: 9100,
        mineral_sig: 0x7A09_0009,
    },
    MatterAtom {
        id: 9,
        frontier: ExtremeFrontier::TropicRainforest,
        name_zh: "青竹烟炙野蜂巢蜜",
        name_en: "Bamboo-Smoked Wild Honeycomb",
        flavor_note_zh: "青篁焦烟缠绕百花甜",
        elevation_m: 350,
        ambient_temp_c10: 320,
        humidity_bps: 9400,
        umami_bps: 8950,
        mineral_sig: 0x7A09_000A,
    },
    MatterAtom {
        id: 10,
        frontier: ExtremeFrontier::Volcano,
        name_zh: "玄武熔岩黑蒜椒",
        name_en: "Basalt-Vent Smoked Pepper",
        flavor_note_zh: "硫岩炽息激爆发汗快意",
        elevation_m: 2240,
        ambient_temp_c10: 640,
        humidity_bps: 2900,
        umami_bps: 9350,
        mineral_sig: 0xF01C_000B,
    },
    MatterAtom {
        id: 11,
        frontier: ExtremeFrontier::Volcano,
        name_zh: "地热硫泉溏心髓",
        name_en: "63C Geothermal Spring Egg-Marrow",
        flavor_note_zh: "天然恒温六十三度绸缎",
        elevation_m: 2180,
        ambient_temp_c10: 630,
        humidity_bps: 5400,
        umami_bps: 9550,
        mineral_sig: 0xF01C_000C,
    },
    MatterAtom {
        id: 12,
        frontier: ExtremeFrontier::DeepOcean,
        name_zh: "黑潮深渊紫海胆膏",
        name_en: "Abyssal Kuroshio Uni Roe",
        flavor_note_zh: "万顷潮汐凝成黄金奶油",
        elevation_m: -180,
        ambient_temp_c10: 45,
        humidity_bps: 10_000,
        umami_bps: 9800,
        mineral_sig: 0x0CEA_000D,
    },
    MatterAtom {
        id: 13,
        frontier: ExtremeFrontier::DeepOcean,
        name_zh: "海沟珊瑚昆布盐霜",
        name_en: "Deep-Trench Kombu Salt Frost",
        flavor_note_zh: "极压谷氨酸纯鲜之母",
        elevation_m: -240,
        ambient_temp_c10: 35,
        humidity_bps: 10_000,
        umami_bps: 9900,
        mineral_sig: 0x0CEA_000E,
    },
    MatterAtom {
        id: 14,
        frontier: ExtremeFrontier::SecludedPeak,
        name_zh: "武当绝壁云雾石耳",
        name_en: "Wudang Cliff Cloud Rock-Tripe",
        flavor_note_zh: "吞吐千丈云岚脆若琼瑶",
        elevation_m: 1890,
        ambient_temp_c10: 110,
        humidity_bps: 6800,
        umami_bps: 9450,
        mineral_sig: 0x9EA4_000F,
    },
    MatterAtom {
        id: 15,
        frontier: ExtremeFrontier::SecludedPeak,
        name_zh: "太极隐士百年松针老酵",
        name_en: "Hermit Century Pine-Needle Starter",
        flavor_note_zh: "百年活菌呼吸绵延不绝",
        elevation_m: 1940,
        ambient_temp_c10: 100,
        humidity_bps: 6500,
        umami_bps: 9700,
        mineral_sig: 0x9EA4_0010,
    },
];

/// Anecdotal hermit cooking techniques learned in the 8 extreme terrains.
#[derive(Clone, Copy, Debug)]
pub struct AnecdoteTrick {
    pub id: u8,
    pub frontier: ExtremeFrontier,
    pub name_zh: &'static str,
    pub name_en: &'static str,
    pub thermal_bonus_bps: u16,
    pub duree_mult_bps: u16,
}

pub const ANECDOTE_TRICKS: [AnecdoteTrick; ANECDOTE_TRICK_COUNT] = [
    AnecdoteTrick {
        id: 0,
        frontier: ExtremeFrontier::Desert,
        name_zh: "沙埋百热焖",
        name_en: "Hot-Sand Thermal Burial",
        thermal_bonus_bps: 1180,
        duree_mult_bps: 1220,
    },
    AnecdoteTrick {
        id: 1,
        frontier: ExtremeFrontier::Wasteland,
        name_zh: "冷风脱水凝鲜",
        name_en: "Gobi Dry-Wind Umami Desiccation",
        thermal_bonus_bps: 1140,
        duree_mult_bps: 1350,
    },
    AnecdoteTrick {
        id: 2,
        frontier: ExtremeFrontier::Glacier,
        name_zh: "冰火淬脆术",
        name_en: "Cryo-Thermal Shock Crisp",
        thermal_bonus_bps: 1280,
        duree_mult_bps: 1160,
    },
    AnecdoteTrick {
        id: 3,
        frontier: ExtremeFrontier::Swamp,
        name_zh: "泥封微酵锁香",
        name_en: "Clay-Seal Anaerobic Ferment",
        thermal_bonus_bps: 1150,
        duree_mult_bps: 1420,
    },
    AnecdoteTrick {
        id: 4,
        frontier: ExtremeFrontier::TropicRainforest,
        name_zh: "蕉叶蒸烟熏法",
        name_en: "Banana-Leaf Vapor Smoke",
        thermal_bonus_bps: 1240,
        duree_mult_bps: 1200,
    },
    AnecdoteTrick {
        id: 5,
        frontier: ExtremeFrontier::Volcano,
        name_zh: "地热恒温慢萃",
        name_en: "Geothermal Precision Confit",
        thermal_bonus_bps: 1320,
        duree_mult_bps: 1300,
    },
    AnecdoteTrick {
        id: 6,
        frontier: ExtremeFrontier::DeepOcean,
        name_zh: "潮汐活缔熟成",
        name_en: "Tidal Ikejime Cold-Aging",
        thermal_bonus_bps: 1260,
        duree_mult_bps: 1380,
    },
    AnecdoteTrick {
        id: 7,
        frontier: ExtremeFrontier::SecludedPeak,
        name_zh: "太极悬火无烟炙",
        name_en: "Taiji Suspended Smokeless Sear",
        thermal_bonus_bps: 1360,
        duree_mult_bps: 1450,
    },
];

/// High-security Viceroy Mansions & Sealed Vaults raided like a culinary maniac!
#[derive(Clone, Copy, Debug)]
pub struct HighSecurityVaultSpec {
    pub id: u8,
    pub name_zh: &'static str,
    pub name_en: &'static str,
    pub security_tier: u8,
    pub required_agility: u16,
    pub required_martial: u16,
    pub cooker_a: u8,
    pub cooker_b: u8,
    pub prize_lore_zh: &'static str,
}

pub const HIGH_SECURITY_VAULTS: [HighSecurityVaultSpec; HIGH_SECURITY_VAULT_COUNT] = [
    HighSecurityVaultSpec {
        id: 0,
        name_zh: "汴京盐铁节度使冰窖",
        name_en: "Salt-Viceroy Ice Vault",
        security_tier: 1,
        required_agility: 180,
        required_martial: 160,
        cooker_a: 0,
        cooker_b: 1,
        prize_lore_zh: "夜破飞檐琉璃窗，不窃金银，独夺玄铁龙纹镬与十年火腿心",
    },
    HighSecurityVaultSpec {
        id: 1,
        name_zh: "开封权相私藏秘库",
        name_en: "Grand Chancellor Sealed Cellar",
        security_tier: 2,
        required_agility: 260,
        required_martial: 240,
        cooker_a: 2,
        cooker_b: 3,
        prize_lore_zh: "潜越机关暗道，取走青铜九鼎微缩蒸盅与三十年兰陵冻酒",
    },
    HighSecurityVaultSpec {
        id: 2,
        name_zh: "听风悬城镇关铁帅秘窖",
        name_en: "Windcliff Iron-Marshal Armory-Pantry",
        security_tier: 3,
        required_agility: 340,
        required_martial: 340,
        cooker_a: 4,
        cooker_b: 5,
        prize_lore_zh: "悬崖踏风破铁闸，夺出陨铁庖丁解牛刀与西域贡品藏红花匣",
    },
    HighSecurityVaultSpec {
        id: 3,
        name_zh: "太湖水师提督翡翠冰殿",
        name_en: "Taihu Admiral Floating Jade Ice-Pavilion",
        security_tier: 4,
        required_agility: 420,
        required_martial: 400,
        cooker_a: 6,
        cooker_b: 7,
        prize_lore_zh: "踏波飞跃楼船阵，夺得龙泉冰裂煨坛与宫廷秘传炭窑火精",
    },
];

/// Legendary Cookers (`传世厨器`) prized more than imperial jade seals.
#[derive(Clone, Copy, Debug)]
pub struct LegendaryCookware {
    pub id: u8,
    pub name_zh: &'static str,
    pub name_en: &'static str,
    pub vault_id: u8,
    pub power_bps: u16,
    pub signature_hash: u32,
}

pub const LEGENDARY_COOKERS: [LegendaryCookware; LEGENDARY_COOKER_COUNT] = [
    LegendaryCookware {
        id: 0,
        name_zh: "宣和玄铁龙纹镬",
        name_en: "Xuanhe Black-Iron Dragon Wok",
        vault_id: 0,
        power_bps: 1380,
        signature_hash: 0xC004_0001,
    },
    LegendaryCookware {
        id: 1,
        name_zh: "赤铜双耳雪藏煨鼎",
        name_en: "Red-Copper Twin-Ear Frost Cauldron",
        vault_id: 0,
        power_bps: 1260,
        signature_hash: 0xC004_0002,
    },
    LegendaryCookware {
        id: 2,
        name_zh: "商周青铜九鼎微缩蒸盅",
        name_en: "Bronze Nine-Tripod Steam Vessel",
        vault_id: 1,
        power_bps: 1450,
        signature_hash: 0xC004_0003,
    },
    LegendaryCookware {
        id: 3,
        name_zh: "御窑天青冰裂注碗",
        name_en: "Ru-Ware Sky-Blue Crackle Bowl",
        vault_id: 1,
        power_bps: 1310,
        signature_hash: 0xC004_0004,
    },
    LegendaryCookware {
        id: 4,
        name_zh: "陨铁百锻庖丁解牛刀",
        name_en: "Meteor-Forged Paoding Cleaver",
        vault_id: 2,
        power_bps: 1520,
        signature_hash: 0xC004_0005,
    },
    LegendaryCookware {
        id: 5,
        name_zh: "西域赤砂回旋炙烤架",
        name_en: "Western-Regions Red-Sand Rotary Spit",
        vault_id: 2,
        power_bps: 1340,
        signature_hash: 0xC004_0006,
    },
    LegendaryCookware {
        id: 6,
        name_zh: "龙泉青瓷百岁老汤坛",
        name_en: "Longquan Celadon Century-Broth Urn",
        vault_id: 3,
        power_bps: 1480,
        signature_hash: 0xC004_0007,
    },
    LegendaryCookware {
        id: 7,
        name_zh: "宫廷白炭无烟凤凰炉",
        name_en: "Imperial Smokeless White-Charcoal Phoenix Stove",
        vault_id: 3,
        power_bps: 1560,
        signature_hash: 0xC004_0008,
    },
];

/// Ten Instrumental Means mastered not for ego, but to protect and fuel the culinary quest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum InstrumentalAxis {
    MartialKnife = 0,
    SocialRhetoric = 1,
    TradingNegotiation = 2,
    MerchandiseLogistics = 3,
    PhysicalStrength = 4,
    QinggongAgility = 5,
    CulinaryIntellect = 6,
    ThermalKnowledge = 7,
    CapitalPatronage = 8,
    BrigadeFollowers = 9,
}

impl InstrumentalAxis {
    pub const ALL: [Self; INSTRUMENTAL_AXIS_COUNT] = [
        Self::MartialKnife,
        Self::SocialRhetoric,
        Self::TradingNegotiation,
        Self::MerchandiseLogistics,
        Self::PhysicalStrength,
        Self::QinggongAgility,
        Self::CulinaryIntellect,
        Self::ThermalKnowledge,
        Self::CapitalPatronage,
        Self::BrigadeFollowers,
    ];

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::MartialKnife => "武道刀工",
            Self::SocialRhetoric => "交际辞令",
            Self::TradingNegotiation => "商道议价",
            Self::MerchandiseLogistics => "行货筹措",
            Self::PhysicalStrength => "臂力颠勺",
            Self::QinggongAgility => "轻身捷步",
            Self::CulinaryIntellect => "格物明智",
            Self::ThermalKnowledge => "火候天识",
            Self::CapitalPatronage => "银钱资本",
            Self::BrigadeFollowers => "灶台门徒",
        }
    }

    pub const fn label_en(self) -> &'static str {
        match self {
            Self::MartialKnife => "Martial & Knife",
            Self::SocialRhetoric => "Social & Rhetoric",
            Self::TradingNegotiation => "Trade & Bargain",
            Self::MerchandiseLogistics => "Supply & Goods",
            Self::PhysicalStrength => "Strength (Wok)",
            Self::QinggongAgility => "Agility & Vault",
            Self::CulinaryIntellect => "Intellect",
            Self::ThermalKnowledge => "Thermal Science",
            Self::CapitalPatronage => "Capital & Credit",
            Self::BrigadeFollowers => "Kitchen Brigade",
        }
    }
}

/// Bergsonian *Matter & Memory* Imprint stored inside the inverted Memory Cone `S–AB`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryImprint {
    pub day: u32,
    pub shichen: u8,
    pub act: BiopicActId,
    pub affect: SpinozaAffect,
    pub duree_weight: u16,
    pub matter_sig: u32,
    pub summary_zh: String,
    pub summary_en: String,
}

/// Unrepeatable Bergsonian *Creative Evolution* Dish synthesized by contracting the entire Memory Cone
/// into the live sensory moment `S` with two atomic ingredients, a legendary cooker, and an anecdote trick.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CulinaryEpiphanyDish {
    pub epiphany_hash: u64,
    pub day_created: u32,
    pub ingredient_a: u8,
    pub ingredient_b: u8,
    pub cookware_id: u8,
    pub trick_id: u8,
    pub dominant_affect: SpinozaAffect,
    pub memory_layers_contracted: u16,
    pub duree_depth_bps: u32,
    pub conatus_joy_bps: u16,
    pub title_zh: String,
    pub title_en: String,
}

/// Deterministic FNV-1a 64-bit mixer computing an unrepeatable Bergsonian `CulinaryEpiphanyHash`.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn compute_epiphany_hash(
    ing_a: u8,
    ing_b: u8,
    cooker: u8,
    trick: u8,
    affect: SpinozaAffect,
    memory_cone_hash: u64,
    duree_depth: u32,
    shichen: u8,
) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ memory_cone_hash;
    let sig_a = RARE_ATOMIC_INGREDIENTS[(ing_a as usize) % RARE_INGREDIENT_COUNT].mineral_sig;
    let sig_b = RARE_ATOMIC_INGREDIENTS[(ing_b as usize) % RARE_INGREDIENT_COUNT].mineral_sig;
    let sig_c = LEGENDARY_COOKERS[(cooker as usize) % LEGENDARY_COOKER_COUNT].signature_hash;
    for word in [
        u64::from(sig_a),
        u64::from(sig_b),
        u64::from(sig_c),
        u64::from(trick),
        u64::from(affect as u8),
        u64::from(duree_depth),
        u64::from(shichen),
    ] {
        h ^= word;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// Power Web Cast Archetype (friendship, romance/marriage, loyal brigade, envious elites, sonic cult).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum PowerWebRole {
    VillageMentor = 0,
    BlacksmithBrother = 1,
    CulinarySpouse = 2,
    BrigadeSousChef = 3,
    FrontierScout = 4,
    WineSommelier = 5,
    SaltViceroy = 6,
    ImperialKitchenChief = 7,
    AvantGardeSonicCult = 8,
    ScholarGourmetCritic = 9,
}

#[derive(Clone, Copy, Debug)]
pub struct PowerWebMemberSpec {
    pub role: PowerWebRole,
    pub name_zh: &'static str,
    pub name_en: &'static str,
    pub title_zh: &'static str,
    pub init_affinity: i16,
    pub init_envy: u16,
    pub init_affect: SpinozaAffect,
}

pub const POWER_WEB_CAST: [PowerWebMemberSpec; POWER_WEB_CAST_COUNT] = [
    PowerWebMemberSpec {
        role: PowerWebRole::VillageMentor,
        name_zh: "灶翁周老火",
        name_en: "Old Hearth-Keeper Zhou",
        title_zh: "杏花灶村启蒙师",
        init_affinity: 780,
        init_envy: 0,
        init_affect: SpinozaAffect::AmorIntellectualis,
    },
    PowerWebMemberSpec {
        role: PowerWebRole::BlacksmithBrother,
        name_zh: "铁砧陆大锤",
        name_en: "Lu Dachui (Iron Smith)",
        title_zh: "生死挚友·百锻锅匠",
        init_affinity: 690,
        init_envy: 0,
        init_affect: SpinozaAffect::Laetitia,
    },
    PowerWebMemberSpec {
        role: PowerWebRole::CulinarySpouse,
        name_zh: "苏青蘅",
        name_en: "Su Qingheng (Beloved & Spouse)",
        title_zh: "同灶知音·结发伴侣",
        init_affinity: 620,
        init_envy: 0,
        init_affect: SpinozaAffect::Laetitia,
    },
    PowerWebMemberSpec {
        role: PowerWebRole::BrigadeSousChef,
        name_zh: "阿烈",
        name_en: "A-Lie (Brigade Sous-Chef)",
        title_zh: "大弟子·唯诺灶台副厨",
        init_affinity: 540,
        init_envy: 90,
        init_affect: SpinozaAffect::Cupiditas,
    },
    PowerWebMemberSpec {
        role: PowerWebRole::FrontierScout,
        name_zh: "雪鹰阿布",
        name_en: "Abu the Snow-Hawk",
        title_zh: "八极采珍向导",
        init_affinity: 480,
        init_envy: 0,
        init_affect: SpinozaAffect::Cupiditas,
    },
    PowerWebMemberSpec {
        role: PowerWebRole::WineSommelier,
        name_zh: "花酿姑",
        name_en: "Lady Huaniang (Fermenter)",
        title_zh: "曲酿掌柜·百酒行家",
        init_affinity: 510,
        init_envy: 40,
        init_affect: SpinozaAffect::Laetitia,
    },
    PowerWebMemberSpec {
        role: PowerWebRole::SaltViceroy,
        name_zh: "节度使严嵩海",
        name_en: "Salt-Viceroy Yan Songhai",
        title_zh: "冰窖失主·盐铁巨蠹",
        init_affinity: -420,
        init_envy: 740,
        init_affect: SpinozaAffect::Invidia,
    },
    PowerWebMemberSpec {
        role: PowerWebRole::ImperialKitchenChief,
        name_zh: "御膳总管蔡金勺",
        name_en: "Imperial Chief Cai Jinshao",
        title_zh: "宫廷暗宴主谋",
        init_affinity: -360,
        init_envy: 820,
        init_affect: SpinozaAffect::Invidia,
    },
    PowerWebMemberSpec {
        role: PowerWebRole::AvantGardeSonicCult,
        name_zh: "听味社主·无声子",
        name_en: "Sonic-Gourmet Cultist Wushengzi",
        title_zh: "先锋听觉饮食教派",
        init_affinity: -120,
        init_envy: 460,
        init_affect: SpinozaAffect::Cupiditas,
    },
    PowerWebMemberSpec {
        role: PowerWebRole::ScholarGourmetCritic,
        name_zh: "东坡门人·林清赏",
        name_en: "Scholar Critic Lin Qingshang",
        title_zh: "天下食评宗师",
        init_affinity: 340,
        init_envy: 80,
        init_affect: SpinozaAffect::AmorIntellectualis,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn biopic_ontology_covers_all_eight_extreme_frontiers_and_unique_epiphanies() {
        assert_eq!(ExtremeFrontier::ALL.len(), 8);
        assert_eq!(RARE_ATOMIC_INGREDIENTS.len(), 16);
        assert_eq!(LEGENDARY_COOKERS.len(), 8);
        assert_eq!(ANECDOTE_TRICKS.len(), 8);
        assert_eq!(HIGH_SECURITY_VAULTS.len(), 4);
        assert_eq!(InstrumentalAxis::ALL.len(), 10);
        assert_eq!(POWER_WEB_CAST.len(), 10);
        assert_eq!(BiopicActId::ALL.len(), 7);

        // Verify every extreme frontier has exactly 2 rare atomic ingredients + 1 anecdote trick.
        for f in ExtremeFrontier::ALL {
            let ing_cnt = RARE_ATOMIC_INGREDIENTS
                .iter()
                .filter(|m| m.frontier == f)
                .count();
            let trk_cnt = ANECDOTE_TRICKS.iter().filter(|t| t.frontier == f).count();
            assert_eq!(ing_cnt, 2, "Frontier {:?} must have 2 rare ingredients", f);
            assert_eq!(trk_cnt, 1, "Frontier {:?} must have 1 anecdote trick", f);
        }

        // Bergsonian Durée: identical ingredients at different memory states produce distinct hashes!
        let h_day1 =
            compute_epiphany_hash(0, 4, 0, 2, SpinozaAffect::Cupiditas, 0x1111_2222, 100, 4);
        let h_day80 = compute_epiphany_hash(
            0,
            4,
            0,
            2,
            SpinozaAffect::AmorIntellectualis,
            0x9999_AAAA,
            4800,
            4,
        );
        assert_ne!(h_day1, h_day80);
    }
}
