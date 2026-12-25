//! Wave-10 (`M118`) Per-SKU Interaction FX Taxonomy (`jianghu_core::sku_fx`).
//!
//! Pure `Copy`, `#[repr(u8)]`, zero-float, zero-`HashMap` SSOT binding all `66/66`
//! `FINISHED_SUPPLIES` SKUs in `jianghu_core::ontology` onto concrete, historically grounded
//! Northern Song animation, procedural foley SFX, diegetic VFX, and transient 3D CGI prop
//! profiles shared identically across Protagonist and NPCs.

use crate::ontology::FINISHED_SUPPLY_COUNT;
use serde::{Deserialize, Serialize};

/// Twelve kinematic interaction animation archetypes driven on both HM08 (Protagonist)
/// and 72-joint Song rigs (Qinghe residents, carriers, outer citizens).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SkuAnimClass {
    /// Raising a celadon tea bowl or amber wine cup to sip (`品茗酌酒`)
    SipTeaWine = 0,
    /// Holding a steaming bowl and lifting chopsticks (`执箸食羹`)
    EatBowlChopsticks = 1,
    /// Bringing a crisp Song pastry or steamed bun to bite (`品尝糕饼`)
    BitePastrySnack = 2,
    /// Holding lit incense sticks with a reverent two-handed bow (`拈香稽首`)
    OfferIncenseBow = 3,
    /// Scooping warm mugwort herbal water with a wooden bath ladle (`舀汤沐浴`)
    PourScoopBath = 4,
    /// Rinsing hands/face or using bamboo paper & rosewater (`净手盥洗`)
    WashSanitize = 5,
    /// Draping silk brocade, gauze robe, cloak, or adjusting headgear (`整衣披锦`)
    DrapeEquipGarment = 6,
    /// Striking forge anvil or throwing silk-loom shuttle (`锻铁织锦`)
    CraftHammerLoom = 7,
    /// Grinding mortar pestle & compounding medicinal pills (`研药配伍`)
    GrindBrewApothecary = 8,
    /// Unrolling a scroll and brushing ink calligraphy (`展卷挥毫`)
    BrushCalligraphyScroll = 9,
    /// Plucking guqin/guzheng/pipa strings (`抚琴拨弦`)
    StrumPlayInstrument = 10,
    /// Exchanging copper coin pouch, jiaozi notes, or trade parcel (`交子易货`)
    CoinParcelTrade = 11,
}

impl SkuAnimClass {
    pub const COUNT: usize = 12;

    pub const ALL: [Self; Self::COUNT] = [
        Self::SipTeaWine,
        Self::EatBowlChopsticks,
        Self::BitePastrySnack,
        Self::OfferIncenseBow,
        Self::PourScoopBath,
        Self::WashSanitize,
        Self::DrapeEquipGarment,
        Self::CraftHammerLoom,
        Self::GrindBrewApothecary,
        Self::BrushCalligraphyScroll,
        Self::StrumPlayInstrument,
        Self::CoinParcelTrade,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        Self::ALL[(v as usize) % Self::COUNT]
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::SipTeaWine => "品茗酌酒",
            Self::EatBowlChopsticks => "执箸食羹",
            Self::BitePastrySnack => "品尝糕饼",
            Self::OfferIncenseBow => "拈香稽首",
            Self::PourScoopBath => "舀汤沐浴",
            Self::WashSanitize => "净手盥洗",
            Self::DrapeEquipGarment => "整衣披锦",
            Self::CraftHammerLoom => "锻铁织锦",
            Self::GrindBrewApothecary => "研药配伍",
            Self::BrushCalligraphyScroll => "展卷挥毫",
            Self::StrumPlayInstrument => "抚琴拨弦",
            Self::CoinParcelTrade => "交子易货",
        }
    }
}

/// Sixteen procedural pure-Rust stereo Song acoustic foley classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SkuSfxClass {
    /// Delicate Longquan/Jingdezhen porcelain cup clink & liquid pour (`瓷盏斟茗`)
    CeramicClinkPour = 0,
    /// Hot broth sizzle and bowl slurp (`热羹沸声`)
    HotSizzleSlurp = 1,
    /// Crisp Song lotus pastry or shaobing crunch (`酥饼脆响`)
    CrispPastryCrunch = 2,
    /// Soft silk brocade, gauze, or ramie garment rustle (`绫罗拂袖`)
    SilkClothRustle = 3,
    /// Warm cast-bronze chime, mirror ring, or patrol bell (`青铜清鸣`)
    BronzeChimeBell = 4,
    /// Delicate sandalwood/agarwood incense spark crackle (`沉香初燃`)
    IncenseSparkCrackle = 5,
    /// Warm wooden ladle & bathhouse water splash (`温汤舀水`)
    WarmWaterSplash = 6,
    /// Dry bamboo-pulp paper & mulberry sheet rustle (`竹纸沙沙`)
    BambooPaperRustle = 7,
    /// Crisp tempered steel & iron forge hammer ring (`玄铁锻鸣`)
    IronForgeRing = 8,
    /// Rhythmic wooden Song silk-loom shuttle clack (`机杼梭响`)
    LoomShuttleClack = 9,
    /// Deep granite millstone or apothecary mortar grind (`石磨研药`)
    StoneMillGrind = 10,
    /// Bright Northern Song copper-cash coin cascade (`铜钱清落`)
    CopperCoinCascade = 11,
    /// Silk scroll unroll & soft wolf-hair ink brush sweep (`展轴落墨`)
    InkBrushScrollUnroll = 12,
    /// Resonant silk-string guzheng/guqin/pipa pluck (`丝弦清越`)
    PipaGuqinPluck = 13,
    /// Crisp hardwood theatrical clapper & lacquer lid tap (`醒木漆匣`)
    WoodenClapperOpera = 14,
    /// Solid timber crate & lacquer travel-pack thud (`木匣落案`)
    CrateTimberThud = 15,
}

impl SkuSfxClass {
    pub const COUNT: usize = 16;

    pub const ALL: [Self; Self::COUNT] = [
        Self::CeramicClinkPour,
        Self::HotSizzleSlurp,
        Self::CrispPastryCrunch,
        Self::SilkClothRustle,
        Self::BronzeChimeBell,
        Self::IncenseSparkCrackle,
        Self::WarmWaterSplash,
        Self::BambooPaperRustle,
        Self::IronForgeRing,
        Self::LoomShuttleClack,
        Self::StoneMillGrind,
        Self::CopperCoinCascade,
        Self::InkBrushScrollUnroll,
        Self::PipaGuqinPluck,
        Self::WoodenClapperOpera,
        Self::CrateTimberThud,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        Self::ALL[(v as usize) % Self::COUNT]
    }
}

/// Fourteen diegetic Northern Song visual-effect archetypes for SKU interactions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SkuVfxClass {
    /// Rising warm culinary broth / tea steam curls (`热气袅袅`)
    HotSteamCurl = 0,
    /// Cool summer sherbet / chilled perilla ice vapor (`冰雪凉雾`)
    ChilledFrostVapor = 1,
    /// Gentle jade-tinted apothecary herbal vapor (`百草药雾`)
    HerbalJadeMist = 2,
    /// Warm billowing bathhouse mugwort steam cloud (`汤池氤氲`)
    BathSteamCloud = 3,
    /// Slender curling sandalwood/peony incense smoke ribbon (`篆香青烟`)
    IncenseSmokeRibbon = 4,
    /// Warm rapeseed oil-lamp & brazier amber ember glow (`灯火微芒`)
    WarmLampEmber = 5,
    /// Subtle satin/floral petal shimmer on silk & rouge (`锦绣花影`)
    SilkPetalShimmer = 6,
    /// Crisp dragon-kiln / forge orange-gold ember sparks (`炉火火星`)
    KilnForgeSparks = 7,
    /// Warm brass/copper coin glint on trade & jiaozi settlement (`铜钱微光`)
    GoldCopperGlint = 8,
    /// Drifting pine-soot ink & mineral lapis pigment motes (`水墨丹青`)
    InkWashMotes = 9,
    /// Concentric pale ink-ring acoustic ripple on music (`余音墨涟`)
    AcousticInkRipple = 10,
    /// Crisp translucent water droplets on rinse/wash (`清波水珠`)
    WaterSplashDroplets = 11,
    /// Light fluttering bamboo paper & tea-leaf motes (`竹叶素笺`)
    PaperLeafFlutter = 12,
    /// Fine pale wheat-flour / salt / mineral grind puff (`麦粉细尘`)
    FlourDustPuff = 13,
}

impl SkuVfxClass {
    pub const COUNT: usize = 14;

    pub const ALL: [Self; Self::COUNT] = [
        Self::HotSteamCurl,
        Self::ChilledFrostVapor,
        Self::HerbalJadeMist,
        Self::BathSteamCloud,
        Self::IncenseSmokeRibbon,
        Self::WarmLampEmber,
        Self::SilkPetalShimmer,
        Self::KilnForgeSparks,
        Self::GoldCopperGlint,
        Self::InkWashMotes,
        Self::AcousticInkRipple,
        Self::WaterSplashDroplets,
        Self::PaperLeafFlutter,
        Self::FlourDustPuff,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        Self::ALL[(v as usize) % Self::COUNT]
    }
}

/// Sixteen transient sculpted 3D diegetic CGI prop assemblies staged during SKU interactions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum SkuCgiPropClass {
    /// Celadon tea bowl & bamboo whisk pour (`青瓷茶盏`)
    CeladonTeaBowlPour = 0,
    /// Glazed amber wine ewer & cup (`青瓷酒壶杯`)
    WineJugCup = 1,
    /// Lacquer/porcelain steaming soup & noodle bowl (`热气汤碗`)
    SteamingSoupBowl = 2,
    /// Tiered Song pastry & steamed-bun platter box (`点心食盒`)
    PastryPlatterBox = 3,
    /// Three lit sandalwood/agarwood incense sticks (`燃香三炷`)
    LitIncenseSticks = 4,
    /// Cedar bath ladle & mugwort herbal sachet (`艾草木瓢`)
    MugwortBathLadle = 5,
    /// Rolled bamboo-pulp paper & tally bundle (`竹筹草纸卷`)
    BambooPaperRoll = 6,
    /// Folded Northern Song brocade / silk-gauze swatch (`锦缎罗纱`)
    SilkGarmentSwatch = 7,
    /// Forging hammer & steel/shuttle craft piece (`锻锤器胚`)
    CraftHammerAnvil = 8,
    /// Ceramic apothecary mortar, pestle & herb vial (`百草药臼`)
    ApothecaryMortar = 9,
    /// Mounted shanshui scroll & Huzhou brush-ink set (`画轴笔墨`)
    CalligraphyScrollBrush = 10,
    /// Rosewood thirteen-string guzheng / pipa (`桐木雅乐`)
    PipaGuqinInstrument = 11,
    /// Braided Song copper-coin pouch & jiaozi note (`钱袋交子`)
    CopperCoinPouchArc = 12,
    /// Longquan meiping vase / celadon kiln vessel (`青瓷梅瓶`)
    PorcelainVasePiece = 13,
    /// Glazed rapeseed-oil wick lamp & warm flame (`油灯明盏`)
    OilLampLanternGlow = 14,
    /// Yangzhou lacquered Go/chess & curio box (`漆木棋匣`)
    GoChessLacquerBowl = 15,
}

impl SkuCgiPropClass {
    pub const COUNT: usize = 16;

    pub const ALL: [Self; Self::COUNT] = [
        Self::CeladonTeaBowlPour,
        Self::WineJugCup,
        Self::SteamingSoupBowl,
        Self::PastryPlatterBox,
        Self::LitIncenseSticks,
        Self::MugwortBathLadle,
        Self::BambooPaperRoll,
        Self::SilkGarmentSwatch,
        Self::CraftHammerAnvil,
        Self::ApothecaryMortar,
        Self::CalligraphyScrollBrush,
        Self::PipaGuqinInstrument,
        Self::CopperCoinPouchArc,
        Self::PorcelainVasePiece,
        Self::OilLampLanternGlow,
        Self::GoChessLacquerBowl,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        Self::ALL[(v as usize) % Self::COUNT]
    }
}

/// Complete deterministic per-SKU interaction FX profile (`Copy`, zero floats, zero heap).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SkuFxProfile {
    pub anim: SkuAnimClass,
    pub sfx: SkuSfxClass,
    pub vfx: SkuVfxClass,
    pub cgi_prop: SkuCgiPropClass,
    /// Calibrated Song natural/mineral RGB accent (`0..=255`, zero neon saturation).
    pub accent_rgb_u8: [u8; 3],
    /// Transient interaction FX envelope duration in `60 Hz` ticks (`30..=96`).
    pub duration_ticks: u16,
    /// Visual/audio intensity scaling in basis points (`0..=10_000`).
    pub intensity_bps: u16,
}

// Calibrated Northern Song mineral & botanical RGB accents (strictly non-neon).
const RGB_CELADON: [u8; 3] = [132, 168, 174]; // 天青汝窑
const RGB_SILK_BLUSH: [u8; 3] = [194, 146, 152]; // 藕荷粉
const RGB_INDIGO: [u8; 3] = [62, 92, 134]; // 靛青蓝
const RGB_JADE_CREAM: [u8; 3] = [212, 214, 198]; // 羊脂白玉
const RGB_BAMBOO_GREEN: [u8; 3] = [108, 146, 108]; // 竹青
const RGB_VERMILION: [u8; 3] = [174, 72, 58]; // 朱砂红
const RGB_SANDALWOOD: [u8; 3] = [176, 144, 104]; // 檀香褐
const RGB_BRONZE_GOLD: [u8; 3] = [192, 156, 88]; // 鎏金铜
const RGB_WARM_BROTH: [u8; 3] = [214, 186, 136]; // 热汤暖色
const RGB_WHEAT_CREAM: [u8; 3] = [218, 202, 168]; // 麦粉米色
const RGB_HERB_JADE: [u8; 3] = [102, 152, 118]; // 百草青
const RGB_AMBER_WINE: [u8; 3] = [196, 136, 68]; // 琥珀酒
const RGB_ICE_MIST: [u8; 3] = [182, 210, 218]; // 冰雪凉雾
const RGB_TEA_JADE: [u8; 3] = [122, 158, 106]; // 明前茶青
const RGB_INK_PINE: [u8; 3] = [66, 76, 84]; // 松烟墨
const RGB_LAPIS_MINERAL: [u8; 3] = [68, 108, 158]; // 西域青金
const RGB_FORGE_EMBER: [u8; 3] = [216, 128, 62]; // 炉火暖橙
const RGB_PAPER_IVORY: [u8; 3] = [220, 212, 192]; // 宣纸素
const RGB_LAMP_AMBER: [u8; 3] = [224, 174, 92]; // 灯火暖黄
const RGB_LACQUER_PLUM: [u8; 3] = [138, 64, 72]; // 扬州大漆

#[inline]
const fn fx(
    anim: SkuAnimClass,
    sfx: SkuSfxClass,
    vfx: SkuVfxClass,
    cgi_prop: SkuCgiPropClass,
    accent_rgb_u8: [u8; 3],
    duration_ticks: u16,
    intensity_bps: u16,
) -> SkuFxProfile {
    SkuFxProfile {
        anim,
        sfx,
        vfx,
        cgi_prop,
        accent_rgb_u8,
        duration_ticks,
        intensity_bps,
    }
}

/// Canonical 1:1 interaction FX table covering ALL `66/66` `FINISHED_SUPPLIES` SKUs (`0..=65`).
pub const FINISHED_SKU_FX: [SkuFxProfile; FINISHED_SUPPLY_COUNT] = [
    // --- Domain 0: Couture & Garments (0..=7) ---
    // 0: sup.beizi_celadon ("天青宋锦长褙子")
    fx(
        SkuAnimClass::DrapeEquipGarment,
        SkuSfxClass::SilkClothRustle,
        SkuVfxClass::SilkPetalShimmer,
        SkuCgiPropClass::SilkGarmentSwatch,
        RGB_CELADON,
        54,
        7_400,
    ),
    // 1: sup.pibo_iridescent ("流霞双色真丝披帛")
    fx(
        SkuAnimClass::DrapeEquipGarment,
        SkuSfxClass::SilkClothRustle,
        SkuVfxClass::SilkPetalShimmer,
        SkuCgiPropClass::SilkGarmentSwatch,
        RGB_SILK_BLUSH,
        56,
        7_800,
    ),
    // 2: sup.baidie_skirt ("百迭流云褶裙")
    fx(
        SkuAnimClass::CraftHammerLoom,
        SkuSfxClass::LoomShuttleClack,
        SkuVfxClass::SilkPetalShimmer,
        SkuCgiPropClass::SilkGarmentSwatch,
        RGB_CELADON,
        58,
        7_200,
    ),
    // 3: sup.scholar_lanshan ("素雅青苎襕衫")
    fx(
        SkuAnimClass::DrapeEquipGarment,
        SkuSfxClass::SilkClothRustle,
        SkuVfxClass::PaperLeafFlutter,
        SkuCgiPropClass::SilkGarmentSwatch,
        RGB_INDIGO,
        52,
        6_600,
    ),
    // 4: sup.buyao_hairpin ("羊脂玉南珠步摇")
    fx(
        SkuAnimClass::DrapeEquipGarment,
        SkuSfxClass::BronzeChimeBell,
        SkuVfxClass::GoldCopperGlint,
        SkuCgiPropClass::SilkGarmentSwatch,
        RGB_JADE_CREAM,
        50,
        7_900,
    ),
    // 5: sup.jade_belt_pendant ("蹀躞玉带禁步")
    fx(
        SkuAnimClass::CoinParcelTrade,
        SkuSfxClass::BronzeChimeBell,
        SkuVfxClass::GoldCopperGlint,
        SkuCgiPropClass::CopperCoinPouchArc,
        RGB_JADE_CREAM,
        50,
        7_600,
    ),
    // 6: sup.westlake_parasol ("西湖绘桃油纸伞")
    fx(
        SkuAnimClass::DrapeEquipGarment,
        SkuSfxClass::BambooPaperRustle,
        SkuVfxClass::SilkPetalShimmer,
        SkuCgiPropClass::BambooPaperRoll,
        RGB_SILK_BLUSH,
        54,
        7_400,
    ),
    // 7: sup.silk_tuanshan_fan ("素罗绘荷团扇")
    fx(
        SkuAnimClass::DrapeEquipGarment,
        SkuSfxClass::SilkClothRustle,
        SkuVfxClass::PaperLeafFlutter,
        SkuCgiPropClass::SilkGarmentSwatch,
        RGB_BAMBOO_GREEN,
        48,
        6_900,
    ),
    // --- Domain 1: Cosmetics & Incense (8..=14) ---
    // 8: sup.rose_dew_flask ("青瓷蔷薇花露瓶")
    fx(
        SkuAnimClass::WashSanitize,
        SkuSfxClass::CeramicClinkPour,
        SkuVfxClass::WaterSplashDroplets,
        SkuCgiPropClass::PorcelainVasePiece,
        RGB_SILK_BLUSH,
        52,
        7_200,
    ),
    // 9: sup.vermilion_rouge_box ("红蓝花胭脂漆盒")
    fx(
        SkuAnimClass::WashSanitize,
        SkuSfxClass::WoodenClapperOpera,
        SkuVfxClass::SilkPetalShimmer,
        SkuCgiPropClass::GoChessLacquerBowl,
        RGB_VERMILION,
        48,
        7_000,
    ),
    // 10: sup.eli_tent_incense ("鹅梨帐中奇楠香")
    fx(
        SkuAnimClass::OfferIncenseBow,
        SkuSfxClass::IncenseSparkCrackle,
        SkuVfxClass::IncenseSmokeRibbon,
        SkuCgiPropClass::LitIncenseSticks,
        RGB_SANDALWOOD,
        66,
        8_200,
    ),
    // 11: sup.jade_comb_set ("羊脂玉雕花梳")
    fx(
        SkuAnimClass::WashSanitize,
        SkuSfxClass::CeramicClinkPour,
        SkuVfxClass::SilkPetalShimmer,
        SkuCgiPropClass::SilkGarmentSwatch,
        RGB_JADE_CREAM,
        48,
        6_800,
    ),
    // 12: sup.bronze_lotus_mirror ("菱花鎏金铜镜")
    fx(
        SkuAnimClass::DrapeEquipGarment,
        SkuSfxClass::BronzeChimeBell,
        SkuVfxClass::GoldCopperGlint,
        SkuCgiPropClass::PorcelainVasePiece,
        RGB_BRONZE_GOLD,
        52,
        7_500,
    ),
    // 13: sup.orchid_silk_sachet ("幽兰锦绣香囊")
    fx(
        SkuAnimClass::DrapeEquipGarment,
        SkuSfxClass::SilkClothRustle,
        SkuVfxClass::IncenseSmokeRibbon,
        SkuCgiPropClass::SilkGarmentSwatch,
        RGB_SILK_BLUSH,
        50,
        7_100,
    ),
    // 14: sup.pearl_face_powder ("南珠玉容散")
    fx(
        SkuAnimClass::WashSanitize,
        SkuSfxClass::StoneMillGrind,
        SkuVfxClass::FlourDustPuff,
        SkuCgiPropClass::ApothecaryMortar,
        RGB_JADE_CREAM,
        50,
        6_900,
    ),
    // --- Domain 2: Gastronomy & Banquet (15..=22) ---
    // 15: sup.steamed_taihu_carp ("清蒸太湖青鲤")
    fx(
        SkuAnimClass::EatBowlChopsticks,
        SkuSfxClass::HotSizzleSlurp,
        SkuVfxClass::HotSteamCurl,
        SkuCgiPropClass::SteamingSoupBowl,
        RGB_WARM_BROTH,
        62,
        7_800,
    ),
    // 16: sup.mutton_soup_noodle ("汴京胡椒汤饼")
    fx(
        SkuAnimClass::EatBowlChopsticks,
        SkuSfxClass::HotSizzleSlurp,
        SkuVfxClass::HotSteamCurl,
        SkuCgiPropClass::SteamingSoupBowl,
        RGB_WARM_BROTH,
        64,
        8_100,
    ),
    // 17: sup.lotus_blossom_pastry ("江南荷花酥")
    fx(
        SkuAnimClass::BitePastrySnack,
        SkuSfxClass::CrispPastryCrunch,
        SkuVfxClass::SilkPetalShimmer,
        SkuCgiPropClass::PastryPlatterBox,
        RGB_SILK_BLUSH,
        50,
        7_300,
    ),
    // 18: sup.osmanthus_lotus_soup ("桂花白莲藕粉羹")
    fx(
        SkuAnimClass::EatBowlChopsticks,
        SkuSfxClass::CeramicClinkPour,
        SkuVfxClass::HotSteamCurl,
        SkuCgiPropClass::SteamingSoupBowl,
        RGB_WHEAT_CREAM,
        58,
        7_200,
    ),
    // 19: sup.wuda_steamed_bun ("晓市武大炊饼")
    fx(
        SkuAnimClass::BitePastrySnack,
        SkuSfxClass::CrispPastryCrunch,
        SkuVfxClass::FlourDustPuff,
        SkuCgiPropClass::PastryPlatterBox,
        RGB_WHEAT_CREAM,
        48,
        6_800,
    ),
    // 20: sup.carp_wine_braise ("糟溜太湖鱼脍")
    fx(
        SkuAnimClass::EatBowlChopsticks,
        SkuSfxClass::HotSizzleSlurp,
        SkuVfxClass::HotSteamCurl,
        SkuCgiPropClass::SteamingSoupBowl,
        RGB_AMBER_WINE,
        62,
        7_900,
    ),
    // 21: sup.lacquer_takeout_box ("朱漆三层食盒宴")
    fx(
        SkuAnimClass::BitePastrySnack,
        SkuSfxClass::CrateTimberThud,
        SkuVfxClass::HotSteamCurl,
        SkuCgiPropClass::PastryPlatterBox,
        RGB_VERMILION,
        60,
        7_700,
    ),
    // 22: sup.ginseng_imperial_broth ("雪参玉液御膳盅")
    fx(
        SkuAnimClass::EatBowlChopsticks,
        SkuSfxClass::HotSizzleSlurp,
        SkuVfxClass::HerbalJadeMist,
        SkuCgiPropClass::SteamingSoupBowl,
        RGB_HERB_JADE,
        66,
        8_400,
    ),
    // --- Domain 3: Medicine & Alchemy (23..=28) ---
    // 23: sup.ginseng_elixir ("西山雪参回春丹")
    fx(
        SkuAnimClass::GrindBrewApothecary,
        SkuSfxClass::StoneMillGrind,
        SkuVfxClass::HerbalJadeMist,
        SkuCgiPropClass::ApothecaryMortar,
        RGB_HERB_JADE,
        60,
        8_000,
    ),
    // 24: sup.jinchuang_balm ("金疮玉露止血膏")
    fx(
        SkuAnimClass::GrindBrewApothecary,
        SkuSfxClass::CeramicClinkPour,
        SkuVfxClass::HerbalJadeMist,
        SkuCgiPropClass::ApothecaryMortar,
        RGB_HERB_JADE,
        54,
        7_600,
    ),
    // 25: sup.antidote_tea_pill ("清心解毒茗茶丸")
    fx(
        SkuAnimClass::GrindBrewApothecary,
        SkuSfxClass::StoneMillGrind,
        SkuVfxClass::HerbalJadeMist,
        SkuCgiPropClass::ApothecaryMortar,
        RGB_TEA_JADE,
        56,
        7_500,
    ),
    // 26: sup.agarwood_calming_pill ("沉香安神养心丹")
    fx(
        SkuAnimClass::GrindBrewApothecary,
        SkuSfxClass::IncenseSparkCrackle,
        SkuVfxClass::IncenseSmokeRibbon,
        SkuCgiPropClass::ApothecaryMortar,
        RGB_SANDALWOOD,
        60,
        7_800,
    ),
    // 27: sup.pearl_eye_salve ("合浦明目珍珠膏")
    fx(
        SkuAnimClass::GrindBrewApothecary,
        SkuSfxClass::CeramicClinkPour,
        SkuVfxClass::HerbalJadeMist,
        SkuCgiPropClass::ApothecaryMortar,
        RGB_JADE_CREAM,
        54,
        7_400,
    ),
    // 28: sup.warming_pepper_tonic ("驱寒胡椒参酒饮")
    fx(
        SkuAnimClass::SipTeaWine,
        SkuSfxClass::CeramicClinkPour,
        SkuVfxClass::HotSteamCurl,
        SkuCgiPropClass::WineJugCup,
        RGB_AMBER_WINE,
        58,
        7_700,
    ),
    // --- Domain 4: Tea, Wine & Beverages (29..=34) ---
    // 29: sup.dragon_cake_tea ("龙团胜雪点茶饼")
    fx(
        SkuAnimClass::SipTeaWine,
        SkuSfxClass::CeramicClinkPour,
        SkuVfxClass::HotSteamCurl,
        SkuCgiPropClass::CeladonTeaBowlPour,
        RGB_TEA_JADE,
        60,
        8_000,
    ),
    // 30: sup.fanlou_amber_wine ("樊楼流霞眉寿酒")
    fx(
        SkuAnimClass::SipTeaWine,
        SkuSfxClass::CeramicClinkPour,
        SkuVfxClass::HotSteamCurl,
        SkuCgiPropClass::WineJugCup,
        RGB_AMBER_WINE,
        58,
        8_100,
    ),
    // 31: sup.rose_snow_sherbet ("蔷薇冰雪冷元子")
    fx(
        SkuAnimClass::SipTeaWine,
        SkuSfxClass::CeramicClinkPour,
        SkuVfxClass::ChilledFrostVapor,
        SkuCgiPropClass::CeladonTeaBowlPour,
        RGB_ICE_MIST,
        56,
        7_600,
    ),
    // 32: sup.celadon_tea_caddy ("龙泉青瓷茗茶罐")
    fx(
        SkuAnimClass::CoinParcelTrade,
        SkuSfxClass::CeramicClinkPour,
        SkuVfxClass::PaperLeafFlutter,
        SkuCgiPropClass::PorcelainVasePiece,
        RGB_CELADON,
        54,
        7_300,
    ),
    // 33: sup.spiced_autumn_wine ("椒柏岁酒青瓷樽")
    fx(
        SkuAnimClass::SipTeaWine,
        SkuSfxClass::CeramicClinkPour,
        SkuVfxClass::HotSteamCurl,
        SkuCgiPropClass::WineJugCup,
        RGB_AMBER_WINE,
        58,
        7_600,
    ),
    // 34: sup.bamboo_tea_whisk ("西湖七汤竹茶筅")
    fx(
        SkuAnimClass::SipTeaWine,
        SkuSfxClass::WarmWaterSplash,
        SkuVfxClass::HotSteamCurl,
        SkuCgiPropClass::CeladonTeaBowlPour,
        RGB_TEA_JADE,
        58,
        7_800,
    ),
    // --- Domain 5: Ceramics, Curios & Music (35..=41) ---
    // 35: sup.longquan_meiping ("龙泉粉青梅瓶")
    fx(
        SkuAnimClass::CoinParcelTrade,
        SkuSfxClass::CeramicClinkPour,
        SkuVfxClass::KilnForgeSparks,
        SkuCgiPropClass::PorcelainVasePiece,
        RGB_CELADON,
        60,
        8_200,
    ),
    // 36: sup.rosewood_guzheng ("桐木生漆十三弦古筝")
    fx(
        SkuAnimClass::StrumPlayInstrument,
        SkuSfxClass::PipaGuqinPluck,
        SkuVfxClass::AcousticInkRipple,
        SkuCgiPropClass::PipaGuqinInstrument,
        RGB_SANDALWOOD,
        72,
        8_600,
    ),
    // 37: sup.shanshui_scroll ("青绿山水装裱画轴")
    fx(
        SkuAnimClass::BrushCalligraphyScroll,
        SkuSfxClass::InkBrushScrollUnroll,
        SkuVfxClass::InkWashMotes,
        SkuCgiPropClass::CalligraphyScrollBrush,
        RGB_CELADON,
        66,
        8_300,
    ),
    // 38: sup.jade_bi_medallion ("昆仑羊脂玉璧")
    fx(
        SkuAnimClass::CoinParcelTrade,
        SkuSfxClass::BronzeChimeBell,
        SkuVfxClass::GoldCopperGlint,
        SkuCgiPropClass::GoChessLacquerBowl,
        RGB_JADE_CREAM,
        56,
        8_200,
    ),
    // 39: sup.boshan_censer ("鎏金博山铜香炉")
    fx(
        SkuAnimClass::OfferIncenseBow,
        SkuSfxClass::BronzeChimeBell,
        SkuVfxClass::IncenseSmokeRibbon,
        SkuCgiPropClass::LitIncenseSticks,
        RGB_BRONZE_GOLD,
        68,
        8_400,
    ),
    // 40: sup.song_woodblock_book ("宋版《东京梦华录》")
    fx(
        SkuAnimClass::BrushCalligraphyScroll,
        SkuSfxClass::WoodenClapperOpera,
        SkuVfxClass::PaperLeafFlutter,
        SkuCgiPropClass::CalligraphyScrollBrush,
        RGB_PAPER_IVORY,
        62,
        7_800,
    ),
    // 41: sup.celadon_tea_bowl ("建盏兔毫青瓷碗")
    fx(
        SkuAnimClass::SipTeaWine,
        SkuSfxClass::CeramicClinkPour,
        SkuVfxClass::HotSteamCurl,
        SkuCgiPropClass::PorcelainVasePiece,
        RGB_INK_PINE,
        56,
        7_700,
    ),
    // --- Domain 6: Martial & Travel Gear (42..=47) ---
    // 42: sup.qingshuang_sword ("百炼青霜长剑")
    fx(
        SkuAnimClass::CraftHammerLoom,
        SkuSfxClass::IronForgeRing,
        SkuVfxClass::KilnForgeSparks,
        SkuCgiPropClass::CraftHammerAnvil,
        RGB_FORGE_EMBER,
        64,
        8_800,
    ),
    // 43: sup.shanwenjia_cuirass ("北宋山文铁甲")
    fx(
        SkuAnimClass::CraftHammerLoom,
        SkuSfxClass::IronForgeRing,
        SkuVfxClass::KilnForgeSparks,
        SkuCgiPropClass::CraftHammerAnvil,
        RGB_FORGE_EMBER,
        66,
        8_600,
    ),
    // 44: sup.iron_war_fan ("玄铁逍遥折扇")
    fx(
        SkuAnimClass::DrapeEquipGarment,
        SkuSfxClass::IronForgeRing,
        SkuVfxClass::InkWashMotes,
        SkuCgiPropClass::CraftHammerAnvil,
        RGB_INK_PINE,
        54,
        8_100,
    ),
    // 45: sup.lacquer_travel_pack ("生漆防雨行囊")
    fx(
        SkuAnimClass::CoinParcelTrade,
        SkuSfxClass::CrateTimberThud,
        SkuVfxClass::GoldCopperGlint,
        SkuCgiPropClass::CopperCoinPouchArc,
        RGB_LACQUER_PLUM,
        54,
        7_000,
    ),
    // 46: sup.silk_rain_cloak ("桐油细麻行旅蓑衣")
    fx(
        SkuAnimClass::DrapeEquipGarment,
        SkuSfxClass::SilkClothRustle,
        SkuVfxClass::WaterSplashDroplets,
        SkuCgiPropClass::SilkGarmentSwatch,
        RGB_BAMBOO_GREEN,
        54,
        7_100,
    ),
    // 47: sup.bronze_signal_bell ("驿路青铜巡防铃")
    fx(
        SkuAnimClass::CoinParcelTrade,
        SkuSfxClass::BronzeChimeBell,
        SkuVfxClass::AcousticInkRipple,
        SkuCgiPropClass::CopperCoinPouchArc,
        RGB_BRONZE_GOLD,
        56,
        7_900,
    ),
    // --- Wave-9 (`M117`) Daily Civic, Household, Seasonal & Regional SKUs (48..=65) ---
    // 48: sup.bamboo_paper ("竹筹草纸")
    fx(
        SkuAnimClass::WashSanitize,
        SkuSfxClass::BambooPaperRustle,
        SkuVfxClass::PaperLeafFlutter,
        SkuCgiPropClass::BambooPaperRoll,
        RGB_PAPER_IVORY,
        46,
        6_400,
    ),
    // 49: sup.mugwort_bath_herbs ("艾草药浴包")
    fx(
        SkuAnimClass::PourScoopBath,
        SkuSfxClass::WarmWaterSplash,
        SkuVfxClass::BathSteamCloud,
        SkuCgiPropClass::MugwortBathLadle,
        RGB_HERB_JADE,
        68,
        8_200,
    ),
    // 50: sup.lamp_oil ("菜籽灯油")
    fx(
        SkuAnimClass::OfferIncenseBow,
        SkuSfxClass::IncenseSparkCrackle,
        SkuVfxClass::WarmLampEmber,
        SkuCgiPropClass::OilLampLanternGlow,
        RGB_LAMP_AMBER,
        60,
        7_600,
    ),
    // 51: sup.temple_incense ("线香檀炷")
    fx(
        SkuAnimClass::OfferIncenseBow,
        SkuSfxClass::IncenseSparkCrackle,
        SkuVfxClass::IncenseSmokeRibbon,
        SkuCgiPropClass::LitIncenseSticks,
        RGB_SANDALWOOD,
        68,
        8_300,
    ),
    // 52: sup.summer_silk_gauze ("蝉翼暑纱衣")
    fx(
        SkuAnimClass::DrapeEquipGarment,
        SkuSfxClass::SilkClothRustle,
        SkuVfxClass::SilkPetalShimmer,
        SkuCgiPropClass::SilkGarmentSwatch,
        RGB_CELADON,
        54,
        7_500,
    ),
    // 53: sup.work_tunic ("青布短打工衣")
    fx(
        SkuAnimClass::CraftHammerLoom,
        SkuSfxClass::LoomShuttleClack,
        SkuVfxClass::PaperLeafFlutter,
        SkuCgiPropClass::SilkGarmentSwatch,
        RGB_INDIGO,
        54,
        6_900,
    ),
    // 54: sup.bamboo_hat ("斗笠竹笠")
    fx(
        SkuAnimClass::DrapeEquipGarment,
        SkuSfxClass::BambooPaperRustle,
        SkuVfxClass::PaperLeafFlutter,
        SkuCgiPropClass::BambooPaperRoll,
        RGB_BAMBOO_GREEN,
        50,
        6_800,
    ),
    // 55: sup.jingde_celadon_cup ("景德影青盏")
    fx(
        SkuAnimClass::SipTeaWine,
        SkuSfxClass::CeramicClinkPour,
        SkuVfxClass::HotSteamCurl,
        SkuCgiPropClass::PorcelainVasePiece,
        RGB_CELADON,
        58,
        8_100,
    ),
    // 56: sup.shu_brocade_paper ("蜀锦交子纸")
    fx(
        SkuAnimClass::CoinParcelTrade,
        SkuSfxClass::CopperCoinCascade,
        SkuVfxClass::GoldCopperGlint,
        SkuCgiPropClass::CopperCoinPouchArc,
        RGB_BRONZE_GOLD,
        54,
        8_000,
    ),
    // 57: sup.zigong_well_salt ("自贡井雪盐")
    fx(
        SkuAnimClass::CraftHammerLoom,
        SkuSfxClass::StoneMillGrind,
        SkuVfxClass::FlourDustPuff,
        SkuCgiPropClass::PastryPlatterBox,
        RGB_WHEAT_CREAM,
        56,
        7_100,
    ),
    // 58: sup.luoyang_peony_incense ("洛阳牡丹香")
    fx(
        SkuAnimClass::OfferIncenseBow,
        SkuSfxClass::IncenseSparkCrackle,
        SkuVfxClass::IncenseSmokeRibbon,
        SkuCgiPropClass::LitIncenseSticks,
        RGB_SILK_BLUSH,
        66,
        8_400,
    ),
    // 59: sup.yangzhou_lacquer_box ("扬州漆食匣")
    fx(
        SkuAnimClass::CoinParcelTrade,
        SkuSfxClass::WoodenClapperOpera,
        SkuVfxClass::GoldCopperGlint,
        SkuCgiPropClass::GoChessLacquerBowl,
        RGB_LACQUER_PLUM,
        56,
        7_900,
    ),
    // 60: sup.maritime_frankincense ("番舶乳香珠")
    fx(
        SkuAnimClass::OfferIncenseBow,
        SkuSfxClass::IncenseSparkCrackle,
        SkuVfxClass::IncenseSmokeRibbon,
        SkuCgiPropClass::LitIncenseSticks,
        RGB_LAMP_AMBER,
        64,
        8_300,
    ),
    // 61: sup.dunhuang_lapis_pigment ("西域青金颜料")
    fx(
        SkuAnimClass::BrushCalligraphyScroll,
        SkuSfxClass::StoneMillGrind,
        SkuVfxClass::InkWashMotes,
        SkuCgiPropClass::CalligraphyScrollBrush,
        RGB_LAPIS_MINERAL,
        62,
        8_400,
    ),
    // 62: sup.luan_brick_tea ("六安瓜片砖茶")
    fx(
        SkuAnimClass::SipTeaWine,
        SkuSfxClass::CeramicClinkPour,
        SkuVfxClass::HotSteamCurl,
        SkuCgiPropClass::CeladonTeaBowlPour,
        RGB_TEA_JADE,
        58,
        7_700,
    ),
    // 63: sup.huzhou_brush_ink ("湖州紫毫笔墨")
    fx(
        SkuAnimClass::BrushCalligraphyScroll,
        SkuSfxClass::InkBrushScrollUnroll,
        SkuVfxClass::InkWashMotes,
        SkuCgiPropClass::CalligraphyScrollBrush,
        RGB_INK_PINE,
        64,
        8_200,
    ),
    // 64: sup.ginger_tea ("汴河驱寒姜茶")
    fx(
        SkuAnimClass::SipTeaWine,
        SkuSfxClass::HotSizzleSlurp,
        SkuVfxClass::HotSteamCurl,
        SkuCgiPropClass::CeladonTeaBowlPour,
        RGB_AMBER_WINE,
        58,
        7_800,
    ),
    // 65: sup.cool_perilla_drink ("紫苏冰饮冷元子")
    fx(
        SkuAnimClass::SipTeaWine,
        SkuSfxClass::CeramicClinkPour,
        SkuVfxClass::ChilledFrostVapor,
        SkuCgiPropClass::CeladonTeaBowlPour,
        RGB_ICE_MIST,
        56,
        7_800,
    ),
];

/// Bounds-safe `const fn` lookup resolving any `0..66` Layer-4 Finished Supply SKU ID to its `SkuFxProfile`.
#[inline]
pub const fn sku_fx_profile(finished_sku_id: u8) -> SkuFxProfile {
    let idx = finished_sku_id as usize;
    if idx < FINISHED_SUPPLY_COUNT {
        FINISHED_SKU_FX[idx]
    } else {
        FINISHED_SKU_FX[0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ontology::{
        FINISHED_SUPPLIES, SKU_BAMBOO_PAPER, SKU_COOL_PERILLA_DRINK, SKU_LAMP_OIL,
        SKU_MUGWORT_BATH_HERBS, SKU_SHU_BROCADE_PAPER,
    };

    #[test]
    fn w10_core_sku_fx_covers_all_66_finished_skus_and_classes() {
        assert_eq!(FINISHED_SKU_FX.len(), FINISHED_SUPPLY_COUNT);
        assert_eq!(FINISHED_SKU_FX.len(), 66);
        assert_eq!(SkuAnimClass::ALL.len(), SkuAnimClass::COUNT);
        assert_eq!(SkuSfxClass::ALL.len(), SkuSfxClass::COUNT);
        assert_eq!(SkuVfxClass::ALL.len(), SkuVfxClass::COUNT);
        assert_eq!(SkuCgiPropClass::ALL.len(), SkuCgiPropClass::COUNT);

        let mut anim_seen = [false; SkuAnimClass::COUNT];
        let mut sfx_seen = [false; SkuSfxClass::COUNT];
        let mut vfx_seen = [false; SkuVfxClass::COUNT];
        let mut cgi_seen = [false; SkuCgiPropClass::COUNT];

        for sup in &FINISHED_SUPPLIES {
            let p = sku_fx_profile(sup.id);
            assert_eq!(p, FINISHED_SKU_FX[usize::from(sup.id)]);
            assert!(
                (30..=96).contains(&p.duration_ticks),
                "SKU {} ({}) duration {} out of [30..=96]",
                sup.id,
                sup.code,
                p.duration_ticks
            );
            assert!(
                (4_500..=10_000).contains(&p.intensity_bps),
                "SKU {} ({}) intensity {} out of [4500..=10000]",
                sup.id,
                sup.code,
                p.intensity_bps
            );
            // Verify calibrated Song natural/mineral RGB (zero harsh neon saturation)
            let [r, g, b] = p.accent_rgb_u8;
            let max_c = r.max(g).max(b);
            let min_c = r.min(g).min(b);
            assert!(
                max_c <= 235 && min_c >= 40,
                "SKU {} ({}) accent {:?} must stay within calibrated Song mineral range",
                sup.id,
                sup.code,
                p.accent_rgb_u8
            );

            anim_seen[p.anim as usize] = true;
            sfx_seen[p.sfx as usize] = true;
            vfx_seen[p.vfx as usize] = true;
            cgi_seen[p.cgi_prop as usize] = true;
        }

        assert!(
            anim_seen.iter().all(|&b| b),
            "All 12 SkuAnimClass variants must be covered across FINISHED_SKU_FX: {:?}",
            anim_seen
        );
        assert!(
            sfx_seen.iter().all(|&b| b),
            "All 16 SkuSfxClass variants must be covered across FINISHED_SKU_FX: {:?}",
            sfx_seen
        );
        assert!(
            vfx_seen.iter().all(|&b| b),
            "All 14 SkuVfxClass variants must be covered across FINISHED_SKU_FX: {:?}",
            vfx_seen
        );
        assert!(
            cgi_seen.iter().all(|&b| b),
            "All 16 SkuCgiPropClass variants must be covered across FINISHED_SKU_FX: {:?}",
            cgi_seen
        );

        // Bounds-safe fallback on out-of-range IDs
        assert_eq!(sku_fx_profile(66), FINISHED_SKU_FX[0]);
        assert_eq!(sku_fx_profile(255), FINISHED_SKU_FX[0]);

        // Spot-check domain-accurate mappings on key civic/seasonal SKUs
        assert_eq!(
            sku_fx_profile(SKU_MUGWORT_BATH_HERBS).vfx,
            SkuVfxClass::BathSteamCloud
        );
        assert_eq!(
            sku_fx_profile(SKU_BAMBOO_PAPER).cgi_prop,
            SkuCgiPropClass::BambooPaperRoll
        );
        assert_eq!(
            sku_fx_profile(SKU_LAMP_OIL).cgi_prop,
            SkuCgiPropClass::OilLampLanternGlow
        );
        assert_eq!(
            sku_fx_profile(SKU_COOL_PERILLA_DRINK).vfx,
            SkuVfxClass::ChilledFrostVapor
        );
        assert_eq!(
            sku_fx_profile(SKU_SHU_BROCADE_PAPER).sfx,
            SkuSfxClass::CopperCoinCascade
        );
    }
}
