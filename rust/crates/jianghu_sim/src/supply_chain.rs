//! Wave-7 (`M115`) Unified Multi-Sector Economy, Conserved Treasuries & Physical Carrier Logistics
//! (`大宋百业供应链 · 七行库藏 · 实货转运`).
//!
//! Pure integer / basis-point deterministic simulation (`0` floats, `0` `.sqrt()`, `0` `HashMap`):
//! - **7 Conserved Sector Treasuries (`SectorTreasuries`)**: `Kitchen`, `Apothecary`, `Smithy`,
//!   `Textile`, `Bathhouse`, `Theater`, `YamenGranary` — every wage, purchase, bath fee, theater
//!   ticket, rent payment, and 2% `商税` commercial tax conserves copper bit-for-bit.
//! - **Mass-Conserving Multi-Sector BoM (`VenueStockLedger`)**: Grain -> Flour -> Meals,
//!   Carp -> Meals, Ore + Charcoal -> Steel -> Blades, Herbs + Water -> Elixirs, Silk -> Cloth ->
//!   Winter Cloaks — strictly checks & deducts inputs before emitting outputs (zero phantom goods).
//! - **Physical Carrier Logistics (`LogisticsJobBoard`)**: Real `CarrierOrder` lifecycle
//!   (`Open -> Claimed -> InTransit -> Delivered`, plus lossless `cancel_and_return_cargo`) unifying
//!   foot porters, takeout runners, nightsoil/water carriers, `open_road::SimTradeCoach` wagons,
//!   and `empire_transit::ImperialConvoy` barges/caravans.
//! - **Circular Toiletry & Sanitation (`SanitationCycleLedger`)**: Latrine use -> waste buildup ->
//!   `NightsoilSanitation` carrier order -> `WestGrainField` compost delivery -> `+45%` grain yield.
//! - **Public Bathhouse (`BathhouseResourceLedger`) & Household Pantry (`HouseholdPantryLedger`)**:
//!   Real charcoal + water + soapberry bath consumption, market-bought household pantry meals
//!   (zero ex-nihilo `HouseholdSupper`), and live weekly household rent.

use jianghu_core::{
    hash::StateHasher,
    ontology::{
        RAW_LAPIS_MINERAL, RAW_MUGWORT_HERB, RAW_RAPESEED_KERNEL, RAW_SANDALWOOD_BARK,
        RAW_ZIGONG_BRINE_SALT, SKU_BAMBOO_PAPER, SKU_HUZHOU_BRUSH_INK, SKU_JINGDE_CELADON_CUP,
        SKU_LAMP_OIL, SKU_LUAN_BRICK_TEA, SKU_MUGWORT_BATH_HERBS, SKU_SUMMER_SILK_GAUZE,
        SKU_TEMPLE_INCENSE, SKU_WORK_TUNIC, SKU_ZIGONG_WELL_SALT,
    },
};

use crate::{
    gastronomy::{GastronomyState, SongIngredientId},
    ontology_supply::OntologySupplyState,
    society::SongSocietyState,
    trade_supply::{EmpireTradeSupplyState, MacroCommodity},
};

pub const SECTOR_COUNT: usize = 7;
pub const SUPPLY_COMMODITY_COUNT: usize = 28;
pub const SECTOR_BOM_RECIPE_COUNT: usize = 16;
pub const SUPPLY_VENUE_COUNT: usize = 12;
pub const HOUSEHOLD_PANTRY_COUNT: usize = 10;
pub const MAX_CARRIER_ORDERS: usize = 64;

/// Optional mugwort herbal-bath recovery bonuses applied when `BathhouseResourceLedger` infuses
/// `SupplyCommodity::MugwortHerbs` (`艾草药浴包`).
pub const HERBAL_BATH_FATIGUE_BONUS_BPS: u16 = 900;
pub const HERBAL_BATH_HYGIENE_BONUS_BPS: u16 = 800;
/// Cleanliness bonus (`+450` bps) applied while `SanitationCycleLedger` stocks `BambooPaper`.
pub const BAMBOO_PAPER_CLEANLINESS_BONUS_BPS: u16 = 450;

/// Seven conserved Northern Song economic sector treasuries (`七行库藏`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SectorKind {
    Kitchen = 0,
    Apothecary = 1,
    Smithy = 2,
    Textile = 3,
    Bathhouse = 4,
    Theater = 5,
    YamenGranary = 6,
}

impl SectorKind {
    pub const ALL: [Self; SECTOR_COUNT] = [
        Self::Kitchen,
        Self::Apothecary,
        Self::Smithy,
        Self::Textile,
        Self::Bathhouse,
        Self::Theater,
        Self::YamenGranary,
    ];

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Kitchen => "庖厨酒肆行",
            Self::Apothecary => "回春药行",
            Self::Smithy => "玄铁作坊行",
            Self::Textile => "锦绣织染行",
            Self::Bathhouse => "清泉混堂行",
            Self::Theater => "瓦舍勾栏行",
            Self::YamenGranary => "官仓商税库",
        }
    }
}

/// Bit-exact copper-conserving ledger across all 7 Northern Song sector treasuries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectorTreasuries {
    pub copper_wen: [u32; SECTOR_COUNT],
    pub sector_wages_paid: [u64; SECTOR_COUNT],
    pub sector_revenue_wen: [u64; SECTOR_COUNT],
    pub total_tax_collected_wen: u64,
    pub initial_treasury_copper: u64,
}

impl Default for SectorTreasuries {
    fn default() -> Self {
        Self::new()
    }
}

impl SectorTreasuries {
    pub fn new() -> Self {
        // Seed opening working capital across all 7 guilds & Yamen Granary.
        let copper_wen = [
            8_400, // Kitchen (matches GastronomyState::guild_kitchen_copper opening seed)
            3_600, // Apothecary
            4_200, // Smithy
            3_800, // Textile
            2_400, // Bathhouse
            2_600, // Theater
            6_400, // YamenGranary
        ];
        let initial_treasury_copper = copper_wen.iter().map(|&c| u64::from(c)).sum();
        Self {
            copper_wen,
            sector_wages_paid: [0; SECTOR_COUNT],
            sector_revenue_wen: [0; SECTOR_COUNT],
            total_tax_collected_wen: 0,
            initial_treasury_copper,
        }
    }

    #[inline]
    pub fn balance(&self, sector: SectorKind) -> u32 {
        self.copper_wen[sector as usize]
    }

    #[inline]
    pub fn total_copper(&self) -> u64 {
        self.copper_wen.iter().map(|&c| u64::from(c)).sum()
    }

    /// Pays a worker strictly from `sector`'s balance into `worker_purse`, conserving every `wen`.
    pub fn pay_wage(&mut self, sector: SectorKind, worker_purse: &mut u32, wage_wen: u32) -> u32 {
        let idx = sector as usize;
        let paid = wage_wen.min(self.copper_wen[idx]);
        self.copper_wen[idx] -= paid;
        *worker_purse = worker_purse.saturating_add(paid);
        self.sector_wages_paid[idx] = self.sector_wages_paid[idx].saturating_add(u64::from(paid));
        paid
    }

    /// Collects a retail/service payment from `buyer_purse` into `sector`, routing `tax_bps`
    /// commercial tax (`商税`, e.g. `200` bps = 2%) straight into `YamenGranary` with zero drift.
    pub fn collect_revenue(
        &mut self,
        buyer_purse: &mut u32,
        sector: SectorKind,
        amount_wen: u32,
        tax_bps: u16,
    ) -> bool {
        if *buyer_purse < amount_wen {
            return false;
        }
        *buyer_purse -= amount_wen;
        let tax = if sector == SectorKind::YamenGranary || tax_bps == 0 || amount_wen == 0 {
            0
        } else {
            ((u64::from(amount_wen) * u64::from(tax_bps)) / 10_000)
                .max(1)
                .min(u64::from(amount_wen)) as u32
        };
        let net = amount_wen - tax;
        let idx = sector as usize;
        self.copper_wen[idx] = self.copper_wen[idx].saturating_add(net);
        self.sector_revenue_wen[idx] = self.sector_revenue_wen[idx].saturating_add(u64::from(net));
        if tax > 0 {
            let y_idx = SectorKind::YamenGranary as usize;
            self.copper_wen[y_idx] = self.copper_wen[y_idx].saturating_add(tax);
            self.total_tax_collected_wen =
                self.total_tax_collected_wen.saturating_add(u64::from(tax));
        }
        true
    }

    /// Transfers working capital between two sector treasuries bit-exact.
    pub fn transfer_between_sectors(
        &mut self,
        from: SectorKind,
        to: SectorKind,
        amount_wen: u32,
    ) -> u32 {
        if from == to {
            return 0;
        }
        let moved = amount_wen.min(self.copper_wen[from as usize]);
        self.copper_wen[from as usize] -= moved;
        self.copper_wen[to as usize] = self.copper_wen[to as usize].saturating_add(moved);
        moved
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        for i in 0..SECTOR_COUNT {
            h.u32(self.copper_wen[i])
                .u64(self.sector_wages_paid[i])
                .u64(self.sector_revenue_wen[i]);
        }
        h.u64(self.total_tax_collected_wen);
    }
}

/// Physical commodity tracked across Northern Song venues, carriers, and BoM recipes (`28` SKUs).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SupplyCommodity {
    RawGrain = 0,
    MilledFlour = 1,
    CookedMeals = 2,
    FreshCarp = 3,
    IronOre = 4,
    CharcoalFuel = 5,
    WroughtSteel = 6,
    ForgedBlades = 7,
    WildHerbs = 8,
    HealingElixirs = 9,
    RawSilk = 10,
    WovenCloth = 11,
    WinterCloaks = 12,
    CleanWater = 13,
    Soapberry = 14,
    NightsoilCompost = 15,
    // --- Wave-9 (`M117`) Expanded Daily Civic, Household & Regional Specialty SKUs (`16..=27`) ---
    TeaCakes = 16,
    AgedWine = 17,
    SpicesSalt = 18,
    SummerGauze = 19,
    WorkTunics = 20,
    MugwortHerbs = 21,
    BambooPaper = 22,
    LampOil = 23,
    TempleIncense = 24,
    CeladonWare = 25,
    StationeryScrolls = 26,
    MusicalLutes = 27,
}

impl SupplyCommodity {
    pub const ALL: [Self; SUPPLY_COMMODITY_COUNT] = [
        Self::RawGrain,
        Self::MilledFlour,
        Self::CookedMeals,
        Self::FreshCarp,
        Self::IronOre,
        Self::CharcoalFuel,
        Self::WroughtSteel,
        Self::ForgedBlades,
        Self::WildHerbs,
        Self::HealingElixirs,
        Self::RawSilk,
        Self::WovenCloth,
        Self::WinterCloaks,
        Self::CleanWater,
        Self::Soapberry,
        Self::NightsoilCompost,
        Self::TeaCakes,
        Self::AgedWine,
        Self::SpicesSalt,
        Self::SummerGauze,
        Self::WorkTunics,
        Self::MugwortHerbs,
        Self::BambooPaper,
        Self::LampOil,
        Self::TempleIncense,
        Self::CeladonWare,
        Self::StationeryScrolls,
        Self::MusicalLutes,
    ];

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::RawGrain => "稻麦原粮",
            Self::MilledFlour => "水磨麦面",
            Self::CookedMeals => "热烹餐食",
            Self::FreshCarp => "鲜活青鲤",
            Self::IronOre => "燕云铁砂",
            Self::CharcoalFuel => "松炭薪柴",
            Self::WroughtSteel => "百炼熟钢",
            Self::ForgedBlades => "锻造兵刃",
            Self::WildHerbs => "西山生药",
            Self::HealingElixirs => "回春丹药",
            Self::RawSilk => "湖州生丝",
            Self::WovenCloth => "宋锦布匹",
            Self::WinterCloaks => "寒衣大氅",
            Self::CleanWater => "井台清泉",
            Self::Soapberry => "澡豆皂角",
            Self::NightsoilCompost => "夜香农肥",
            Self::TeaCakes => "龙团砖茶",
            Self::AgedWine => "北山陈酿",
            Self::SpicesSalt => "井盐香料",
            Self::SummerGauze => "蝉翼暑纱",
            Self::WorkTunics => "青布工衣",
            Self::MugwortHerbs => "艾草浴药",
            Self::BambooPaper => "竹筹草纸",
            Self::LampOil => "菜籽灯油",
            Self::TempleIncense => "线香檀炷",
            Self::CeladonWare => "景德青瓷",
            Self::StationeryScrolls => "湖笔卷轴",
            Self::MusicalLutes => "雅乐琴瑟",
        }
    }

    pub const fn default_prop(self) -> CarrierPropKind {
        match self {
            Self::RawGrain | Self::MilledFlour => CarrierPropKind::GrainSack,
            Self::CookedMeals | Self::FreshCarp | Self::AgedWine => CarrierPropKind::FoodBox,
            Self::TeaCakes | Self::CeladonWare => CarrierPropKind::TeaTray,
            Self::IronOre | Self::CharcoalFuel | Self::WroughtSteel | Self::ForgedBlades => {
                CarrierPropKind::TimberCharcoal
            }
            Self::WildHerbs
            | Self::HealingElixirs
            | Self::Soapberry
            | Self::SpicesSalt
            | Self::MugwortHerbs
            | Self::TempleIncense
            | Self::BambooPaper => CarrierPropKind::HerbSatchel,
            Self::RawSilk
            | Self::WovenCloth
            | Self::WinterCloaks
            | Self::SummerGauze
            | Self::WorkTunics
            | Self::StationeryScrolls
            | Self::MusicalLutes => CarrierPropKind::SilkBolt,
            Self::CleanWater => CarrierPropKind::WaterBucket,
            Self::NightsoilCompost => CarrierPropKind::NightsoilBucket,
            Self::LampOil => CarrierPropKind::BroomLantern,
        }
    }

    pub const fn owning_sector(self) -> SectorKind {
        match self {
            Self::RawGrain
            | Self::MilledFlour
            | Self::CookedMeals
            | Self::FreshCarp
            | Self::TeaCakes
            | Self::AgedWine
            | Self::SpicesSalt => SectorKind::Kitchen,
            Self::IronOre
            | Self::CharcoalFuel
            | Self::WroughtSteel
            | Self::ForgedBlades
            | Self::CeladonWare => SectorKind::Smithy,
            Self::WildHerbs | Self::HealingElixirs | Self::TempleIncense => SectorKind::Apothecary,
            Self::RawSilk
            | Self::WovenCloth
            | Self::WinterCloaks
            | Self::SummerGauze
            | Self::WorkTunics => SectorKind::Textile,
            Self::CleanWater | Self::Soapberry | Self::MugwortHerbs => SectorKind::Bathhouse,
            Self::StationeryScrolls | Self::MusicalLutes => SectorKind::Theater,
            Self::NightsoilCompost | Self::BambooPaper | Self::LampOil => SectorKind::YamenGranary,
        }
    }

    /// Maps a local supply-chain commodity onto its corresponding `GastronomyState` raw ingredient
    /// when applicable.
    pub const fn to_gastronomy_ingredient(self) -> Option<SongIngredientId> {
        match self {
            Self::RawGrain => Some(SongIngredientId::TaihuRice),
            Self::MilledFlour => Some(SongIngredientId::GuanzhongFlour),
            Self::FreshCarp => Some(SongIngredientId::BianCarp),
            Self::WildHerbs => Some(SongIngredientId::PerillaLeaf),
            Self::TeaCakes => Some(SongIngredientId::JianxiTeaCake),
            Self::AgedWine => Some(SongIngredientId::BeishanQuMalt),
            Self::SpicesSalt => Some(SongIngredientId::HuainanSalt),
            _ => None,
        }
    }

    /// Maps a local supply-chain commodity onto its corresponding Layer-1 `jianghu_core::ontology`
    /// raw material id (`0..30`) when applicable.
    pub const fn to_ontology_raw_id(self) -> Option<u8> {
        match self {
            Self::RawSilk | Self::SummerGauze => Some(0), // 湖州辑里蚕茧
            Self::WorkTunics => Some(1),                  // 江南青苎麻
            Self::CeladonWare => Some(2),                 // 龙泉高岭瓷土
            Self::TeaCakes => Some(4),                    // 西湖明前茶青
            Self::BambooPaper => Some(5),                 // 天目青毛竹
            Self::MilledFlour => Some(8),                 // 关中上等麦粒
            Self::RawGrain | Self::AgedWine => Some(9),   // 太湖糯稻米
            Self::IronOre => Some(12),                    // 燕云赤铁矿砂
            Self::CharcoalFuel => Some(13),               // 石炭焦煤
            Self::MusicalLutes => Some(14),               // 巴蜀割树生漆
            Self::WildHerbs => Some(16),                  // 西山野山参
            Self::Soapberry => Some(19),                  // 温州明矾晶 / 洗涤料
            Self::FreshCarp => Some(22),                  // 太湖鲜青鲤
            Self::MugwortHerbs => Some(RAW_MUGWORT_HERB), // 蕲州端午艾草
            Self::LampOil => Some(RAW_RAPESEED_KERNEL),   // 江南冬油菜籽
            Self::TempleIncense => Some(RAW_SANDALWOOD_BARK), // 番舶檀香乳香
            Self::StationeryScrolls => Some(RAW_LAPIS_MINERAL), // 西域青金矿石
            Self::SpicesSalt => Some(RAW_ZIGONG_BRINE_SALT), // 巴蜀自贡卤盐
            _ => None,
        }
    }

    /// Maps a supply-chain commodity 1:1 onto its canonical Layer-4 `jianghu_core::ontology`
    /// `FINISHED_SUPPLIES` SKU index (`0..66`). Every crafted/retail SKU returns `Some(sku_id)`.
    pub const fn to_ontology_finished_id(self) -> Option<u8> {
        match self {
            Self::MilledFlour => Some(19),                  // sup.wuda_steamed_bun
            Self::CookedMeals => Some(16),                  // sup.mutton_soup_noodle
            Self::FreshCarp => Some(15),                    // sup.steamed_taihu_carp
            Self::WroughtSteel => Some(43),                 // sup.shanwenjia_cuirass
            Self::ForgedBlades => Some(42),                 // sup.qingshuang_sword
            Self::HealingElixirs => Some(24),               // sup.jinchuang_balm
            Self::WovenCloth => Some(0),                    // sup.beizi_celadon
            Self::WinterCloaks => Some(46),                 // sup.silk_rain_cloak
            Self::TeaCakes => Some(SKU_LUAN_BRICK_TEA),     // sup.luan_brick_tea (62)
            Self::AgedWine => Some(30),                     // sup.fanlou_amber_wine
            Self::SpicesSalt => Some(SKU_ZIGONG_WELL_SALT), // sup.zigong_well_salt (57)
            Self::SummerGauze => Some(SKU_SUMMER_SILK_GAUZE), // sup.summer_silk_gauze (52)
            Self::WorkTunics => Some(SKU_WORK_TUNIC),       // sup.work_tunic (53)
            Self::MugwortHerbs => Some(SKU_MUGWORT_BATH_HERBS), // sup.mugwort_bath_herbs (49)
            Self::BambooPaper => Some(SKU_BAMBOO_PAPER),    // sup.bamboo_paper (48)
            Self::LampOil => Some(SKU_LAMP_OIL),            // sup.lamp_oil (50)
            Self::TempleIncense => Some(SKU_TEMPLE_INCENSE), // sup.temple_incense (51)
            Self::CeladonWare => Some(SKU_JINGDE_CELADON_CUP), // sup.jingde_celadon_cup (55)
            Self::StationeryScrolls => Some(SKU_HUZHOU_BRUSH_INK), // sup.huzhou_brush_ink (63)
            Self::MusicalLutes => Some(36),                 // sup.rosewood_guzheng
            _ => None,
        }
    }

    /// Canonical Northern Song Yuanfeng base retail unit price in copper `wen`.
    pub const fn base_unit_price_wen(self) -> u32 {
        match self {
            Self::RawGrain => 8,
            Self::MilledFlour => 12,
            Self::CookedMeals => 24,
            Self::FreshCarp => 18,
            Self::IronOre => 20,
            Self::CharcoalFuel => 10,
            Self::WroughtSteel => 42,
            Self::ForgedBlades => 96,
            Self::WildHerbs => 16,
            Self::HealingElixirs => 45,
            Self::RawSilk => 28,
            Self::WovenCloth => 44,
            Self::WinterCloaks => 75,
            Self::CleanWater => 4,
            Self::Soapberry => 10,
            Self::NightsoilCompost => 6,
            Self::TeaCakes => 38,
            Self::AgedWine => 48,
            Self::SpicesSalt => 22,
            Self::SummerGauze => 64,
            Self::WorkTunics => 36,
            Self::MugwortHerbs => 18,
            Self::BambooPaper => 10,
            Self::LampOil => 14,
            Self::TempleIncense => 16,
            Self::CeladonWare => 68,
            Self::StationeryScrolls => 52,
            Self::MusicalLutes => 120,
        }
    }

    /// Wave-20 (`W20-4`): Target town-wide steady-state par stock used for scarcity pricing,
    /// adaptive workshop recipe prioritization, overproduction throttling, and trade demand caps.
    pub const fn target_par_units(self) -> u32 {
        match self {
            Self::RawGrain => 48,
            Self::MilledFlour => 36,
            Self::CookedMeals => 36,
            Self::FreshCarp => 24,
            Self::IronOre => 24,
            Self::CharcoalFuel => 48,
            Self::WroughtSteel => 18,
            Self::ForgedBlades => 14,
            Self::WildHerbs => 28,
            Self::HealingElixirs => 20,
            Self::RawSilk => 28,
            Self::WovenCloth => 24,
            Self::WinterCloaks => 14,
            Self::CleanWater => 48,
            Self::Soapberry => 24,
            Self::NightsoilCompost => 12,
            Self::TeaCakes => 20,
            Self::AgedWine => 20,
            Self::SpicesSalt => 24,
            Self::SummerGauze => 14,
            Self::WorkTunics => 16,
            Self::MugwortHerbs => 16,
            Self::BambooPaper => 24,
            Self::LampOil => 24,
            Self::TempleIncense => 20,
            Self::CeladonWare => 14,
            Self::StationeryScrolls => 14,
            Self::MusicalLutes => 10,
        }
    }
}

/// Economic venues participating in physical inventory storage and carrier logistics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SupplyVenueId {
    WestGrainField = 0,
    CanalWharf = 1,
    WatermillGranary = 2,
    TavernKitchen = 3,
    MarketStalls = 4,
    IronSmithy = 5,
    ApothecaryHall = 6,
    TextileWorkshop = 7,
    PublicBathhouse = 8,
    LatrineSanitation = 9,
    WaziTheater = 10,
    HouseholdQuarter = 11,
}

impl SupplyVenueId {
    pub const ALL: [Self; SUPPLY_VENUE_COUNT] = [
        Self::WestGrainField,
        Self::CanalWharf,
        Self::WatermillGranary,
        Self::TavernKitchen,
        Self::MarketStalls,
        Self::IronSmithy,
        Self::ApothecaryHall,
        Self::TextileWorkshop,
        Self::PublicBathhouse,
        Self::LatrineSanitation,
        Self::WaziTheater,
        Self::HouseholdQuarter,
    ];

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::WestGrainField => "杏花村农田",
            Self::CanalWharf => "运河官津码头",
            Self::WatermillGranary => "清河水磨粮仓",
            Self::TavernKitchen => "清河酒楼灶房",
            Self::MarketStalls => "清河长街市集",
            Self::IronSmithy => "玄铁打铁铺",
            Self::ApothecaryHall => "回春堂药坊",
            Self::TextileWorkshop => "锦绣织染布庄",
            Self::PublicBathhouse => "清泉混堂浴堂",
            Self::LatrineSanitation => "净房井台",
            Self::WaziTheater => "清河瓦舍勾栏",
            Self::HouseholdQuarter => "安居坊民居",
        }
    }

    pub const fn sector(self) -> SectorKind {
        match self {
            Self::WestGrainField
            | Self::CanalWharf
            | Self::WatermillGranary
            | Self::LatrineSanitation
            | Self::HouseholdQuarter => SectorKind::YamenGranary,
            Self::TavernKitchen | Self::MarketStalls => SectorKind::Kitchen,
            Self::IronSmithy => SectorKind::Smithy,
            Self::ApothecaryHall => SectorKind::Apothecary,
            Self::TextileWorkshop => SectorKind::Textile,
            Self::PublicBathhouse => SectorKind::Bathhouse,
            Self::WaziTheater => SectorKind::Theater,
        }
    }
}

/// Carried visual prop category bound to a physical `CarrierOrder`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CarrierPropKind {
    FoodBox = 0,
    GrainSack = 1,
    TimberCharcoal = 2,
    HerbSatchel = 3,
    SilkBolt = 4,
    WaterBucket = 5,
    NightsoilBucket = 6,
    BroomLantern = 7,
    TeaTray = 8,
}

impl CarrierPropKind {
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::FoodBox => "朱漆食盒",
            Self::GrainSack => "粗麻粮袋",
            Self::TimberCharcoal => "炭篓铁箱",
            Self::HerbSatchel => "百草药囊",
            Self::SilkBolt => "绫罗布匹",
            Self::WaterBucket => "清泉水桶担",
            Self::NightsoilBucket => "夜香木桶担",
            Self::BroomLantern => "更锣提灯",
            Self::TeaTray => "建盏茶盘",
        }
    }
}

/// Physical carrier channel fulfilling a `CarrierOrder`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CarrierKind {
    FootPorter = 0,
    TakeoutRunner = 1,
    SanitationCarrier = 2,
    TradeCoach = 3,
    ImperialConvoy = 4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CarrierOrderStatus {
    Open = 0,
    Claimed = 1,
    InTransit = 2,
    Delivered = 3,
    Cancelled = 4,
}

/// Concrete mass-conserving physical cargo order linking an origin venue to a destination venue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarrierOrder {
    pub id: u32,
    pub origin: SupplyVenueId,
    pub dest: SupplyVenueId,
    pub commodity: SupplyCommodity,
    pub qty: u16,
    pub carried_qty: u16,
    pub prop: CarrierPropKind,
    pub status: CarrierOrderStatus,
    pub carrier_id: Option<u32>,
    pub carrier_kind: CarrierKind,
    pub reward_wen: u32,
    pub created_tick: u64,
}

/// Bill-of-Materials craft recipe executed at a real Northern Song workshop (`16` recipes across all `7` sectors).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SectorBomRecipe {
    /// `WatermillGranary`: 2 RawGrain -> 2 MilledFlour
    MillGrainToFlour = 0,
    /// `TavernKitchen`: 1 MilledFlour + 1 CharcoalFuel -> 3 CookedMeals
    CookFlourMeals = 1,
    /// `TavernKitchen`: 1 FreshCarp + 1 CharcoalFuel -> 2 CookedMeals
    SteamCarpMeals = 2,
    /// `IronSmithy`: 1 IronOre + 1 CharcoalFuel -> 1 WroughtSteel
    SmeltWroughtSteel = 3,
    /// `IronSmithy`: 2 WroughtSteel -> 1 ForgedBlades
    ForgeMartialBlade = 4,
    /// `ApothecaryHall`: 2 WildHerbs + 1 CleanWater -> 2 HealingElixirs
    BrewHealingElixir = 5,
    /// `TextileWorkshop`: 2 RawSilk -> 2 WovenCloth
    WeaveSongCloth = 6,
    /// `TextileWorkshop`: 2 WovenCloth -> 1 WinterCloaks
    TailorWinterCloak = 7,
    // --- Wave-9 (`M117`) Expanded Multi-Sector BoM Recipes (`8..=15`) ---
    /// `TavernKitchen`: 1 WildHerbs + 1 CharcoalFuel -> 2 TeaCakes
    RoastTeaCakes = 8,
    /// `TavernKitchen`: 2 RawGrain + 1 CleanWater -> 2 AgedWine
    BrewAgedWine = 9,
    /// `TextileWorkshop`: 1 RawSilk + 1 WovenCloth -> 2 SummerGauze
    WeaveSummerGauze = 10,
    /// `TextileWorkshop`: 1 WovenCloth -> 2 WorkTunics
    TailorWorkTunic = 11,
    /// `PublicBathhouse`: 1 WildHerbs + 1 Soapberry -> 2 MugwortHerbs
    BlendMugwortBathHerbs = 12,
    /// `WatermillGranary`: 1 CleanWater + 1 CharcoalFuel -> 3 BambooPaper
    PressBambooPaper = 13,
    /// `ApothecaryHall`: 1 WildHerbs + 1 CharcoalFuel -> 2 TempleIncense
    RollTempleIncense = 14,
    /// `WaziTheater`: 1 RawSilk + 1 CharcoalFuel -> 1 MusicalLutes
    CraftMusicalLute = 15,
}

impl SectorBomRecipe {
    pub const ALL: [Self; SECTOR_BOM_RECIPE_COUNT] = [
        Self::MillGrainToFlour,
        Self::CookFlourMeals,
        Self::SteamCarpMeals,
        Self::SmeltWroughtSteel,
        Self::ForgeMartialBlade,
        Self::BrewHealingElixir,
        Self::WeaveSongCloth,
        Self::TailorWinterCloak,
        Self::RoastTeaCakes,
        Self::BrewAgedWine,
        Self::WeaveSummerGauze,
        Self::TailorWorkTunic,
        Self::BlendMugwortBathHerbs,
        Self::PressBambooPaper,
        Self::RollTempleIncense,
        Self::CraftMusicalLute,
    ];

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::MillGrainToFlour => "水磨碾面",
            Self::CookFlourMeals => "灶房炊膳",
            Self::SteamCarpMeals => "竹笼蒸鲤",
            Self::SmeltWroughtSteel => "百炼熟钢",
            Self::ForgeMartialBlade => "锻造兵刃",
            Self::BrewHealingElixir => "煎炼回春丹",
            Self::WeaveSongCloth => "宋锦织布",
            Self::TailorWinterCloak => "裁制寒衣氅",
            Self::RoastTeaCakes => "炭焙龙团茶",
            Self::BrewAgedWine => "北山曲酿酒",
            Self::WeaveSummerGauze => "织造蝉翼暑纱",
            Self::TailorWorkTunic => "缝制青布工衣",
            Self::BlendMugwortBathHerbs => "配伍艾草浴药",
            Self::PressBambooPaper => "水碓抄竹纸",
            Self::RollTempleIncense => "搓制檀炷线香",
            Self::CraftMusicalLute => "髹漆制琴瑟",
        }
    }

    pub const fn venue(self) -> SupplyVenueId {
        match self {
            Self::MillGrainToFlour | Self::PressBambooPaper => SupplyVenueId::WatermillGranary,
            Self::CookFlourMeals
            | Self::SteamCarpMeals
            | Self::RoastTeaCakes
            | Self::BrewAgedWine => SupplyVenueId::TavernKitchen,
            Self::SmeltWroughtSteel | Self::ForgeMartialBlade => SupplyVenueId::IronSmithy,
            Self::BrewHealingElixir | Self::RollTempleIncense => SupplyVenueId::ApothecaryHall,
            Self::WeaveSongCloth
            | Self::TailorWinterCloak
            | Self::WeaveSummerGauze
            | Self::TailorWorkTunic => SupplyVenueId::TextileWorkshop,
            Self::BlendMugwortBathHerbs => SupplyVenueId::PublicBathhouse,
            Self::CraftMusicalLute => SupplyVenueId::WaziTheater,
        }
    }

    pub const fn sector(self) -> SectorKind {
        match self {
            Self::MillGrainToFlour
            | Self::CookFlourMeals
            | Self::SteamCarpMeals
            | Self::RoastTeaCakes
            | Self::BrewAgedWine => SectorKind::Kitchen,
            Self::SmeltWroughtSteel | Self::ForgeMartialBlade => SectorKind::Smithy,
            Self::BrewHealingElixir | Self::RollTempleIncense => SectorKind::Apothecary,
            Self::WeaveSongCloth
            | Self::TailorWinterCloak
            | Self::WeaveSummerGauze
            | Self::TailorWorkTunic => SectorKind::Textile,
            Self::BlendMugwortBathHerbs => SectorKind::Bathhouse,
            Self::PressBambooPaper => SectorKind::YamenGranary,
            Self::CraftMusicalLute => SectorKind::Theater,
        }
    }

    pub const fn output(self) -> (SupplyCommodity, u32) {
        match self {
            Self::MillGrainToFlour => (SupplyCommodity::MilledFlour, 2),
            Self::CookFlourMeals => (SupplyCommodity::CookedMeals, 3),
            Self::SteamCarpMeals => (SupplyCommodity::CookedMeals, 2),
            Self::SmeltWroughtSteel => (SupplyCommodity::WroughtSteel, 1),
            Self::ForgeMartialBlade => (SupplyCommodity::ForgedBlades, 1),
            Self::BrewHealingElixir => (SupplyCommodity::HealingElixirs, 2),
            Self::WeaveSongCloth => (SupplyCommodity::WovenCloth, 2),
            Self::TailorWinterCloak => (SupplyCommodity::WinterCloaks, 1),
            Self::RoastTeaCakes => (SupplyCommodity::TeaCakes, 2),
            Self::BrewAgedWine => (SupplyCommodity::AgedWine, 2),
            Self::WeaveSummerGauze => (SupplyCommodity::SummerGauze, 2),
            Self::TailorWorkTunic => (SupplyCommodity::WorkTunics, 2),
            Self::BlendMugwortBathHerbs => (SupplyCommodity::MugwortHerbs, 2),
            Self::PressBambooPaper => (SupplyCommodity::BambooPaper, 3),
            Self::RollTempleIncense => (SupplyCommodity::TempleIncense, 2),
            Self::CraftMusicalLute => (SupplyCommodity::MusicalLutes, 1),
        }
    }

    pub const fn inputs(self) -> &'static [(SupplyCommodity, u32)] {
        match self {
            Self::MillGrainToFlour => &[(SupplyCommodity::RawGrain, 2)],
            Self::CookFlourMeals => &[
                (SupplyCommodity::MilledFlour, 1),
                (SupplyCommodity::CharcoalFuel, 1),
            ],
            Self::SteamCarpMeals => &[
                (SupplyCommodity::FreshCarp, 1),
                (SupplyCommodity::CharcoalFuel, 1),
            ],
            Self::SmeltWroughtSteel => &[
                (SupplyCommodity::IronOre, 1),
                (SupplyCommodity::CharcoalFuel, 1),
            ],
            Self::ForgeMartialBlade => &[(SupplyCommodity::WroughtSteel, 2)],
            Self::BrewHealingElixir => &[
                (SupplyCommodity::WildHerbs, 2),
                (SupplyCommodity::CleanWater, 1),
            ],
            Self::WeaveSongCloth => &[(SupplyCommodity::RawSilk, 2)],
            Self::TailorWinterCloak => &[(SupplyCommodity::WovenCloth, 2)],
            Self::RoastTeaCakes => &[
                (SupplyCommodity::WildHerbs, 1),
                (SupplyCommodity::CharcoalFuel, 1),
            ],
            Self::BrewAgedWine => &[
                (SupplyCommodity::RawGrain, 2),
                (SupplyCommodity::CleanWater, 1),
            ],
            Self::WeaveSummerGauze => &[
                (SupplyCommodity::RawSilk, 1),
                (SupplyCommodity::WovenCloth, 1),
            ],
            Self::TailorWorkTunic => &[(SupplyCommodity::WovenCloth, 1)],
            Self::BlendMugwortBathHerbs => &[
                (SupplyCommodity::WildHerbs, 1),
                (SupplyCommodity::Soapberry, 1),
            ],
            Self::PressBambooPaper => &[
                (SupplyCommodity::CleanWater, 1),
                (SupplyCommodity::CharcoalFuel, 1),
            ],
            Self::RollTempleIncense => &[
                (SupplyCommodity::WildHerbs, 1),
                (SupplyCommodity::CharcoalFuel, 1),
            ],
            Self::CraftMusicalLute => &[
                (SupplyCommodity::RawSilk, 1),
                (SupplyCommodity::CharcoalFuel, 1),
            ],
        }
    }

    pub const fn default_wage_wen(self) -> u32 {
        match self {
            Self::MillGrainToFlour => 20,
            Self::CookFlourMeals | Self::SteamCarpMeals => 24,
            Self::SmeltWroughtSteel => 28,
            Self::ForgeMartialBlade => 34,
            Self::BrewHealingElixir => 26,
            Self::WeaveSongCloth => 24,
            Self::TailorWinterCloak => 28,
            Self::RoastTeaCakes => 22,
            Self::BrewAgedWine => 24,
            Self::WeaveSummerGauze => 26,
            Self::TailorWorkTunic => 20,
            Self::BlendMugwortBathHerbs => 22,
            Self::PressBambooPaper => 18,
            Self::RollTempleIncense => 22,
            Self::CraftMusicalLute => 30,
        }
    }
}

/// Physical per-venue commodity storage ledger enforcing zero phantom goods.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VenueStockLedger {
    pub stock: [[u32; SUPPLY_COMMODITY_COUNT]; SUPPLY_VENUE_COUNT],
    pub sector_output_units: [u32; SECTOR_COUNT],
    pub bom_crafts_completed: u64,
    pub bom_stockout_refusals: u64,
    pub closed_loop_transfers: u64,
}

impl Default for VenueStockLedger {
    fn default() -> Self {
        Self::new()
    }
}

impl VenueStockLedger {
    pub fn new() -> Self {
        let mut stock = [[0u32; SUPPLY_COMMODITY_COUNT]; SUPPLY_VENUE_COUNT];
        // Opening-day realistic physical stocks across Qinghe venues
        stock[SupplyVenueId::WestGrainField as usize][SupplyCommodity::RawGrain as usize] = 44;
        stock[SupplyVenueId::WestGrainField as usize][SupplyCommodity::WildHerbs as usize] = 18;
        stock[SupplyVenueId::WestGrainField as usize][SupplyCommodity::RawSilk as usize] = 18;
        stock[SupplyVenueId::WestGrainField as usize][SupplyCommodity::Soapberry as usize] = 16;

        stock[SupplyVenueId::CanalWharf as usize][SupplyCommodity::RawGrain as usize] = 28;
        stock[SupplyVenueId::CanalWharf as usize][SupplyCommodity::FreshCarp as usize] = 22;
        stock[SupplyVenueId::CanalWharf as usize][SupplyCommodity::IronOre as usize] = 24;
        stock[SupplyVenueId::CanalWharf as usize][SupplyCommodity::CharcoalFuel as usize] = 36;
        stock[SupplyVenueId::CanalWharf as usize][SupplyCommodity::RawSilk as usize] = 14;

        stock[SupplyVenueId::WatermillGranary as usize][SupplyCommodity::RawGrain as usize] = 24;
        stock[SupplyVenueId::WatermillGranary as usize][SupplyCommodity::MilledFlour as usize] = 24;

        stock[SupplyVenueId::TavernKitchen as usize][SupplyCommodity::MilledFlour as usize] = 16;
        stock[SupplyVenueId::TavernKitchen as usize][SupplyCommodity::FreshCarp as usize] = 12;
        stock[SupplyVenueId::TavernKitchen as usize][SupplyCommodity::CharcoalFuel as usize] = 18;
        stock[SupplyVenueId::TavernKitchen as usize][SupplyCommodity::CookedMeals as usize] = 28;

        stock[SupplyVenueId::MarketStalls as usize][SupplyCommodity::MilledFlour as usize] = 14;
        stock[SupplyVenueId::MarketStalls as usize][SupplyCommodity::CookedMeals as usize] = 18;
        stock[SupplyVenueId::MarketStalls as usize][SupplyCommodity::CharcoalFuel as usize] = 16;

        stock[SupplyVenueId::IronSmithy as usize][SupplyCommodity::IronOre as usize] = 12;
        stock[SupplyVenueId::IronSmithy as usize][SupplyCommodity::CharcoalFuel as usize] = 14;
        stock[SupplyVenueId::IronSmithy as usize][SupplyCommodity::WroughtSteel as usize] = 10;
        stock[SupplyVenueId::IronSmithy as usize][SupplyCommodity::ForgedBlades as usize] = 6;

        stock[SupplyVenueId::ApothecaryHall as usize][SupplyCommodity::WildHerbs as usize] = 14;
        stock[SupplyVenueId::ApothecaryHall as usize][SupplyCommodity::CleanWater as usize] = 16;
        stock[SupplyVenueId::ApothecaryHall as usize][SupplyCommodity::HealingElixirs as usize] =
            12;

        stock[SupplyVenueId::TextileWorkshop as usize][SupplyCommodity::RawSilk as usize] = 14;
        stock[SupplyVenueId::TextileWorkshop as usize][SupplyCommodity::WovenCloth as usize] = 10;
        stock[SupplyVenueId::TextileWorkshop as usize][SupplyCommodity::WinterCloaks as usize] = 8;

        stock[SupplyVenueId::PublicBathhouse as usize][SupplyCommodity::CharcoalFuel as usize] = 14;
        stock[SupplyVenueId::PublicBathhouse as usize][SupplyCommodity::CleanWater as usize] = 26;
        stock[SupplyVenueId::PublicBathhouse as usize][SupplyCommodity::Soapberry as usize] = 14;
        stock[SupplyVenueId::PublicBathhouse as usize][SupplyCommodity::WildHerbs as usize] = 8;
        stock[SupplyVenueId::PublicBathhouse as usize][SupplyCommodity::MugwortHerbs as usize] = 10;

        stock[SupplyVenueId::LatrineSanitation as usize][SupplyCommodity::CleanWater as usize] = 32;
        stock[SupplyVenueId::LatrineSanitation as usize]
            [SupplyCommodity::NightsoilCompost as usize] = 2;
        stock[SupplyVenueId::LatrineSanitation as usize][SupplyCommodity::BambooPaper as usize] =
            16;

        // Wave-9 (`M117`) opening-day realistic stocks for the 12 new daily & regional SKUs
        stock[SupplyVenueId::CanalWharf as usize][SupplyCommodity::TeaCakes as usize] = 14;
        stock[SupplyVenueId::CanalWharf as usize][SupplyCommodity::SpicesSalt as usize] = 18;
        stock[SupplyVenueId::CanalWharf as usize][SupplyCommodity::LampOil as usize] = 16;
        stock[SupplyVenueId::CanalWharf as usize][SupplyCommodity::CeladonWare as usize] = 10;
        stock[SupplyVenueId::CanalWharf as usize][SupplyCommodity::StationeryScrolls as usize] = 10;

        stock[SupplyVenueId::WatermillGranary as usize][SupplyCommodity::CleanWater as usize] = 12;
        stock[SupplyVenueId::WatermillGranary as usize][SupplyCommodity::CharcoalFuel as usize] =
            10;
        stock[SupplyVenueId::WatermillGranary as usize][SupplyCommodity::BambooPaper as usize] = 18;

        stock[SupplyVenueId::TavernKitchen as usize][SupplyCommodity::RawGrain as usize] = 12;
        stock[SupplyVenueId::TavernKitchen as usize][SupplyCommodity::CleanWater as usize] = 12;
        stock[SupplyVenueId::TavernKitchen as usize][SupplyCommodity::WildHerbs as usize] = 8;
        stock[SupplyVenueId::TavernKitchen as usize][SupplyCommodity::TeaCakes as usize] = 12;
        stock[SupplyVenueId::TavernKitchen as usize][SupplyCommodity::AgedWine as usize] = 14;
        stock[SupplyVenueId::TavernKitchen as usize][SupplyCommodity::SpicesSalt as usize] = 14;

        stock[SupplyVenueId::MarketStalls as usize][SupplyCommodity::TeaCakes as usize] = 10;
        stock[SupplyVenueId::MarketStalls as usize][SupplyCommodity::SpicesSalt as usize] = 12;
        stock[SupplyVenueId::MarketStalls as usize][SupplyCommodity::BambooPaper as usize] = 14;
        stock[SupplyVenueId::MarketStalls as usize][SupplyCommodity::LampOil as usize] = 16;
        stock[SupplyVenueId::MarketStalls as usize][SupplyCommodity::TempleIncense as usize] = 14;
        stock[SupplyVenueId::MarketStalls as usize][SupplyCommodity::CeladonWare as usize] = 8;
        stock[SupplyVenueId::MarketStalls as usize][SupplyCommodity::StationeryScrolls as usize] =
            10;

        stock[SupplyVenueId::IronSmithy as usize][SupplyCommodity::CeladonWare as usize] = 6;

        stock[SupplyVenueId::ApothecaryHall as usize][SupplyCommodity::CharcoalFuel as usize] = 10;
        stock[SupplyVenueId::ApothecaryHall as usize][SupplyCommodity::MugwortHerbs as usize] = 12;
        stock[SupplyVenueId::ApothecaryHall as usize][SupplyCommodity::TempleIncense as usize] = 14;

        stock[SupplyVenueId::TextileWorkshop as usize][SupplyCommodity::SummerGauze as usize] = 10;
        stock[SupplyVenueId::TextileWorkshop as usize][SupplyCommodity::WorkTunics as usize] = 12;

        stock[SupplyVenueId::WaziTheater as usize][SupplyCommodity::RawSilk as usize] = 6;
        stock[SupplyVenueId::WaziTheater as usize][SupplyCommodity::CharcoalFuel as usize] = 6;
        stock[SupplyVenueId::WaziTheater as usize][SupplyCommodity::StationeryScrolls as usize] = 8;
        stock[SupplyVenueId::WaziTheater as usize][SupplyCommodity::MusicalLutes as usize] = 6;

        stock[SupplyVenueId::HouseholdQuarter as usize][SupplyCommodity::LampOil as usize] = 8;
        stock[SupplyVenueId::HouseholdQuarter as usize][SupplyCommodity::TempleIncense as usize] =
            6;

        Self {
            stock,
            sector_output_units: [0; SECTOR_COUNT],
            bom_crafts_completed: 0,
            bom_stockout_refusals: 0,
            closed_loop_transfers: 0,
        }
    }

    #[inline]
    pub fn venue_qty(&self, venue: SupplyVenueId, commodity: SupplyCommodity) -> u32 {
        self.stock[venue as usize][commodity as usize]
    }

    pub fn total_commodity(&self, commodity: SupplyCommodity) -> u32 {
        let ci = commodity as usize;
        self.stock.iter().map(|v| v[ci]).sum()
    }

    /// Deposits newly harvested/imported primary stock at a source venue.
    pub fn deposit(&mut self, venue: SupplyVenueId, commodity: SupplyCommodity, qty: u32) {
        let slot = &mut self.stock[venue as usize][commodity as usize];
        *slot = slot.saturating_add(qty);
    }

    /// Strictly consumes `qty` units from `venue` (returns `false` on shortage, zero negative stock).
    pub fn consume(&mut self, venue: SupplyVenueId, commodity: SupplyCommodity, qty: u32) -> bool {
        let slot = &mut self.stock[venue as usize][commodity as usize];
        if *slot < qty {
            return false;
        }
        *slot -= qty;
        true
    }

    /// Directly transfers up to `qty` units between two venues, conserving total stock exactly.
    pub fn transfer(
        &mut self,
        from: SupplyVenueId,
        to: SupplyVenueId,
        commodity: SupplyCommodity,
        qty: u32,
    ) -> u32 {
        if from == to || qty == 0 {
            return 0;
        }
        let avail = self.stock[from as usize][commodity as usize];
        let moved = qty.min(avail);
        if moved > 0 {
            self.stock[from as usize][commodity as usize] -= moved;
            self.stock[to as usize][commodity as usize] =
                self.stock[to as usize][commodity as usize].saturating_add(moved);
            self.closed_loop_transfers = self.closed_loop_transfers.saturating_add(1);
        }
        moved
    }

    /// Returns `true` if `recipe.venue()` currently holds every required BoM input.
    pub fn can_execute_bom(&self, recipe: SectorBomRecipe) -> bool {
        let vi = recipe.venue() as usize;
        recipe
            .inputs()
            .iter()
            .all(|&(inp, need)| self.stock[vi][inp as usize] >= need)
    }

    /// Wave-20 (`W20-4`): Selects the highest-deficit craftable BoM recipe from `candidates` while
    /// throttling outputs that already exceed `2× target_par_units` (eliminating single-SKU spam).
    pub fn select_adaptive_bom_recipe(
        &self,
        candidates: &[SectorBomRecipe],
    ) -> Option<SectorBomRecipe> {
        let mut best: Option<(u64, u64, usize, SectorBomRecipe)> = None;
        for (idx, &recipe) in candidates.iter().enumerate() {
            if !self.can_execute_bom(recipe) {
                continue;
            }
            let (out_c, _) = recipe.output();
            let par = out_c.target_par_units().max(1);
            let total_stock = self.total_commodity(out_c);
            if total_stock >= par.saturating_mul(2) {
                continue;
            }
            let venue_stock = self.venue_qty(recipe.venue(), out_c);
            let venue_ratio = (u64::from(venue_stock) * 10_000) / u64::from(par);
            let total_ratio = (u64::from(total_stock) * 10_000) / u64::from(par);
            let key = (venue_ratio, total_ratio, idx, recipe);
            if best.is_none_or(|b| (key.0, key.1, key.2) < (b.0, b.1, b.2)) {
                best = Some(key);
            }
        }
        best.map(|(_, _, _, r)| r)
    }

    /// Executes one atomic mass-conserving BoM craft step at `recipe.venue()`, paying the worker
    /// from the matching sector treasury when successful. Refuses phantom goods on any shortage!
    pub fn execute_bom_step(
        &mut self,
        recipe: SectorBomRecipe,
        treasuries: &mut SectorTreasuries,
        worker_purse: &mut u32,
    ) -> bool {
        self.execute_bom_step_with_wage_bps(recipe, treasuries, worker_purse, 10_000)
    }

    /// Executes one atomic mass-conserving BoM craft step with dynamic treasury-scaled `wage_bps`
    /// (`8_000..=14_000` bps). Refuses phantom goods on any input shortage!
    pub fn execute_bom_step_with_wage_bps(
        &mut self,
        recipe: SectorBomRecipe,
        treasuries: &mut SectorTreasuries,
        worker_purse: &mut u32,
        wage_bps: u16,
    ) -> bool {
        let venue = recipe.venue();
        let vi = venue as usize;
        for &(inp, need) in recipe.inputs() {
            if self.stock[vi][inp as usize] < need {
                self.bom_stockout_refusals = self.bom_stockout_refusals.saturating_add(1);
                return false;
            }
        }
        for &(inp, need) in recipe.inputs() {
            self.stock[vi][inp as usize] -= need;
        }
        let (out_c, out_qty) = recipe.output();
        self.stock[vi][out_c as usize] = self.stock[vi][out_c as usize].saturating_add(out_qty);
        let sec = recipe.sector();
        self.sector_output_units[sec as usize] =
            self.sector_output_units[sec as usize].saturating_add(out_qty);
        self.bom_crafts_completed = self.bom_crafts_completed.saturating_add(1);
        self.closed_loop_transfers = self.closed_loop_transfers.saturating_add(1);
        let scaled_wage = ((u64::from(recipe.default_wage_wen())
            * u64::from(wage_bps.clamp(8_000, 14_000)))
            / 10_000)
            .max(1) as u32;
        let _ = treasuries.pay_wage(sec, worker_purse, scaled_wage);
        true
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        for v in &self.stock {
            for &q in v {
                h.u32(q);
            }
        }
        for &o in &self.sector_output_units {
            h.u32(o);
        }
        h.u64(self.bom_crafts_completed)
            .u64(self.bom_stockout_refusals)
            .u64(self.closed_loop_transfers);
    }
}

/// Circular Northern Song toiletry & sanitation loop (`净房 -> 倾脚夫 -> 杏花农田肥效`)
/// upgraded in Wave-9 (`M117`) with optional `BambooPaper` (`竹筹草纸`) cleanliness replenishment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SanitationCycleLedger {
    pub latrine_waste_units: u32,
    pub latrine_capacity: u32,
    /// `0..=10_000` (`10_000` = spotless, declines as waste builds up, restored by nightsoil haul).
    pub latrine_cleanliness_bps: u16,
    /// `10_000` = unfertilized baseline (`1.00×`), up to `14_500` (`1.45×`) with compost deliveries.
    pub farm_fertility_bps: u16,
    pub total_latrine_uses: u64,
    pub nightsoil_hauled_total: u64,
    pub compost_delivered_total: u64,
    pub occupied_stalls_mask: u16,
    /// Optional `BambooPaper` (`竹筹草纸`) stall stock granting `+450` bps cleanliness bonus while > 0.
    pub bamboo_paper_units: u32,
    pub paper_assisted_uses_total: u64,
}

impl Default for SanitationCycleLedger {
    fn default() -> Self {
        Self::new()
    }
}

impl SanitationCycleLedger {
    pub fn new() -> Self {
        Self {
            latrine_waste_units: 2,
            latrine_capacity: 24,
            latrine_cleanliness_bps: 9_825,
            farm_fertility_bps: 10_000,
            total_latrine_uses: 0,
            nightsoil_hauled_total: 0,
            compost_delivered_total: 0,
            occupied_stalls_mask: 0,
            bamboo_paper_units: 12,
            paper_assisted_uses_total: 0,
        }
    }

    /// Pulls delivered `BambooPaper` from `VenueStockLedger[LatrineSanitation]` into active stalls.
    pub fn restock_bamboo_paper_from_venue(&mut self, ledger: &mut VenueStockLedger) -> u32 {
        let need = 24u32.saturating_sub(self.bamboo_paper_units);
        let avail = ledger.venue_qty(
            SupplyVenueId::LatrineSanitation,
            SupplyCommodity::BambooPaper,
        );
        let take = need.min(avail);
        if take > 0
            && ledger.consume(
                SupplyVenueId::LatrineSanitation,
                SupplyCommodity::BambooPaper,
                take,
            )
        {
            self.bamboo_paper_units += take;
            self.recompute_cleanliness();
            take
        } else {
            0
        }
    }

    /// Reserves a free privacy stall (`0..=7`) if unoccupied (strict privacy enforcement!).
    pub fn try_reserve_stall(&mut self, stall_idx: u8) -> bool {
        let bit = 1u16 << (stall_idx.min(15));
        if (self.occupied_stalls_mask & bit) != 0 {
            return false;
        }
        self.occupied_stalls_mask |= bit;
        true
    }

    /// Releases a stall and records real physiological waste entering the circular sanitation loop,
    /// consuming 1 optional `BambooPaper` unit when stocked for boosted hygiene/cleanliness.
    pub fn complete_latrine_use(&mut self, stall_idx: u8, ledger: &mut VenueStockLedger) {
        let bit = 1u16 << (stall_idx.min(15));
        self.occupied_stalls_mask &= !bit;
        self.total_latrine_uses = self.total_latrine_uses.saturating_add(1);
        if self.bamboo_paper_units == 0 {
            let _ = self.restock_bamboo_paper_from_venue(ledger);
        }
        if self.bamboo_paper_units > 0 {
            self.bamboo_paper_units -= 1;
            self.paper_assisted_uses_total = self.paper_assisted_uses_total.saturating_add(1);
        }
        if self.latrine_waste_units < self.latrine_capacity {
            self.latrine_waste_units += 1;
            ledger.deposit(
                SupplyVenueId::LatrineSanitation,
                SupplyCommodity::NightsoilCompost,
                1,
            );
        }
        self.recompute_cleanliness();
    }

    /// Called when a `SanitationCarrier` picks up nightsoil buckets from `LatrineSanitation`.
    pub fn on_nightsoil_picked_up(&mut self, qty: u32) {
        self.latrine_waste_units = self.latrine_waste_units.saturating_sub(qty);
        self.nightsoil_hauled_total = self.nightsoil_hauled_total.saturating_add(u64::from(qty));
        self.recompute_cleanliness();
    }

    /// Called when an in-transit nightsoil order is cancelled and its buckets return to
    /// `LatrineSanitation`, keeping waste, haul totals, and cleanliness in exact sync with
    /// `VenueStockLedger`.
    pub fn on_nightsoil_returned(&mut self, qty: u32) {
        self.latrine_waste_units = self.latrine_waste_units.saturating_add(qty);
        self.nightsoil_hauled_total = self.nightsoil_hauled_total.saturating_sub(u64::from(qty));
        self.recompute_cleanliness();
    }

    /// Called when nightsoil compost arrives at `WestGrainField`, raising grain harvest fertility!
    pub fn on_compost_delivered_to_farm(&mut self, qty: u32) {
        self.compost_delivered_total = self.compost_delivered_total.saturating_add(u64::from(qty));
        let boost = (qty.saturating_mul(450)).min(4_500) as u16;
        self.farm_fertility_bps = self.farm_fertility_bps.saturating_add(boost).min(14_500);
    }

    /// Computes fertilized grain harvest yield from `base_units` using `farm_fertility_bps`
    /// (`10_000` -> `1.00×`, `14_500` -> `1.45×`), consumes up to `4` real `NightsoilCompost`
    /// units stored at `WestGrainField` when available for an extra `+1..=+2` bushel yield
    /// (preventing infinite compost pileup), and deposits the harvest into `WestGrainField`.
    pub fn harvest_grain_with_fertility(
        &mut self,
        base_units: u32,
        ledger: &mut VenueStockLedger,
    ) -> u32 {
        let mut boosted = ((u64::from(base_units) * u64::from(self.farm_fertility_bps)) / 10_000)
            .max(u64::from(base_units)) as u32;
        let compost_avail = ledger.venue_qty(
            SupplyVenueId::WestGrainField,
            SupplyCommodity::NightsoilCompost,
        );
        let spread = compost_avail.min(10);
        if spread > 0
            && ledger.consume(
                SupplyVenueId::WestGrainField,
                SupplyCommodity::NightsoilCompost,
                spread,
            )
        {
            boosted = boosted.saturating_add(spread.min(2));
        }
        let grain_cap = SupplyCommodity::RawGrain
            .target_par_units()
            .saturating_mul(2);
        let grain_now = ledger.total_commodity(SupplyCommodity::RawGrain);
        let deposit_qty = if grain_now >= grain_cap {
            boosted.min(2)
        } else {
            boosted.min(grain_cap.saturating_sub(grain_now).max(2))
        };
        ledger.deposit(
            SupplyVenueId::WestGrainField,
            SupplyCommodity::RawGrain,
            deposit_qty,
        );
        // Gentle nutrient uptake per harvest so ongoing circular sanitation stays valuable
        self.farm_fertility_bps = self.farm_fertility_bps.saturating_sub(180).max(10_000);
        boosted
    }

    fn recompute_cleanliness(&mut self) {
        let cap = self.latrine_capacity.max(1);
        let fill_bps =
            ((u64::from(self.latrine_waste_units.min(cap)) * 7_500) / u64::from(cap)) as u16;
        let base = 10_000u16.saturating_sub(fill_bps).max(2_500);
        let paper_bonus = if self.bamboo_paper_units > 0 {
            BAMBOO_PAPER_CLEANLINESS_BONUS_BPS
        } else {
            0
        };
        self.latrine_cleanliness_bps = base.saturating_add(paper_bonus).min(10_000);
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u32(self.latrine_waste_units)
            .u32(u32::from(self.latrine_cleanliness_bps))
            .u32(u32::from(self.farm_fertility_bps))
            .u64(self.total_latrine_uses)
            .u64(self.nightsoil_hauled_total)
            .u64(self.compost_delivered_total)
            .u32(u32::from(self.occupied_stalls_mask))
            .u32(self.bamboo_paper_units)
            .u64(self.paper_assisted_uses_total);
    }
}

/// Public Song bathhouse (`清泉混堂`) resource & boiler ledger consuming charcoal, water & soapberry,
/// plus optional Wave-9 (`M117`) `MugwortHerbs` (`艾草药浴包`) herbal-soak infusion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BathhouseResourceLedger {
    pub charcoal_units: u32,
    pub water_units: u32,
    pub soapberry_units: u32,
    /// Optional herbal bath sachet units (`艾草药浴包`); when > 0, each bath infuses 1 sachet.
    pub mugwort_herb_units: u32,
    pub boiler_heat_bps: u16,
    pub bath_fee_wen: u32,
    pub bathers_served_total: u64,
    pub herbal_baths_served_total: u64,
    pub stockout_refusals: u64,
}

impl Default for BathhouseResourceLedger {
    fn default() -> Self {
        Self::new()
    }
}

impl BathhouseResourceLedger {
    pub fn new() -> Self {
        Self {
            charcoal_units: 10,
            water_units: 20,
            soapberry_units: 10,
            mugwort_herb_units: 6,
            boiler_heat_bps: 8_800,
            bath_fee_wen: 12,
            bathers_served_total: 0,
            herbal_baths_served_total: 0,
            stockout_refusals: 0,
        }
    }

    /// Pulls delivered charcoal, clean water, soapberry, and optional mugwort herbs from
    /// `VenueStockLedger[PublicBathhouse]`.
    pub fn restock_from_venue_ledger(&mut self, ledger: &mut VenueStockLedger) -> u32 {
        let mut pulled = 0u32;
        let c_need = 16u32.saturating_sub(self.charcoal_units);
        let c_avail = ledger.venue_qty(
            SupplyVenueId::PublicBathhouse,
            SupplyCommodity::CharcoalFuel,
        );
        let c_take = c_need.min(c_avail);
        if c_take > 0
            && ledger.consume(
                SupplyVenueId::PublicBathhouse,
                SupplyCommodity::CharcoalFuel,
                c_take,
            )
        {
            self.charcoal_units += c_take;
            pulled += c_take;
        }
        let w_need = 32u32.saturating_sub(self.water_units);
        let w_avail = ledger.venue_qty(SupplyVenueId::PublicBathhouse, SupplyCommodity::CleanWater);
        let w_take = w_need.min(w_avail);
        if w_take > 0
            && ledger.consume(
                SupplyVenueId::PublicBathhouse,
                SupplyCommodity::CleanWater,
                w_take,
            )
        {
            self.water_units += w_take;
            pulled += w_take;
        }
        let s_need = 16u32.saturating_sub(self.soapberry_units);
        let s_avail = ledger.venue_qty(SupplyVenueId::PublicBathhouse, SupplyCommodity::Soapberry);
        let s_take = s_need.min(s_avail);
        if s_take > 0
            && ledger.consume(
                SupplyVenueId::PublicBathhouse,
                SupplyCommodity::Soapberry,
                s_take,
            )
        {
            self.soapberry_units += s_take;
            pulled += s_take;
        }
        let m_need = 12u32.saturating_sub(self.mugwort_herb_units);
        let m_avail = ledger.venue_qty(
            SupplyVenueId::PublicBathhouse,
            SupplyCommodity::MugwortHerbs,
        );
        let m_take = m_need.min(m_avail);
        if m_take > 0
            && ledger.consume(
                SupplyVenueId::PublicBathhouse,
                SupplyCommodity::MugwortHerbs,
                m_take,
            )
        {
            self.mugwort_herb_units += m_take;
            pulled += m_take;
        }
        self.recompute_boiler_heat();
        pulled
    }

    /// Serves one bather strictly consuming `1 charcoal + 2 water + 1 soapberry` (plus 1 optional
    /// `mugwort_herb_units` herbal-soak sachet when stocked) and collecting `bath_fee_wen` with
    /// 2% `商税` into `SectorTreasuries` (bit-exact copper conservation).
    /// Returns `(served, used_mugwort_herbs)`.
    pub fn serve_bather_with_herbs(
        &mut self,
        bather_purse: &mut u32,
        treasuries: &mut SectorTreasuries,
    ) -> (bool, bool) {
        if self.charcoal_units < 1 || self.water_units < 2 || self.soapberry_units < 1 {
            self.stockout_refusals = self.stockout_refusals.saturating_add(1);
            self.recompute_boiler_heat();
            return (false, false);
        }
        if !treasuries.collect_revenue(bather_purse, SectorKind::Bathhouse, self.bath_fee_wen, 200)
        {
            return (false, false);
        }
        self.charcoal_units -= 1;
        self.water_units -= 2;
        self.soapberry_units -= 1;
        let used_herbs = if self.mugwort_herb_units > 0 {
            self.mugwort_herb_units -= 1;
            self.herbal_baths_served_total = self.herbal_baths_served_total.saturating_add(1);
            true
        } else {
            false
        };
        self.bathers_served_total = self.bathers_served_total.saturating_add(1);
        self.recompute_boiler_heat();
        (true, used_herbs)
    }

    /// Serves one bather strictly consuming `1 charcoal + 2 water + 1 soapberry` (and optional
    /// mugwort herbs when stocked), collecting `bath_fee_wen` with 2% `商税`.
    pub fn serve_bather(
        &mut self,
        bather_purse: &mut u32,
        treasuries: &mut SectorTreasuries,
    ) -> bool {
        self.serve_bather_with_herbs(bather_purse, treasuries).0
    }

    fn recompute_boiler_heat(&mut self) {
        self.boiler_heat_bps = if self.charcoal_units == 0 || self.water_units < 2 {
            3_200
        } else {
            (6_400 + self.charcoal_units.min(12) * 260).min(9_800) as u16
        };
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u32(self.charcoal_units)
            .u32(self.water_units)
            .u32(self.soapberry_units)
            .u32(self.mugwort_herb_units)
            .u32(u32::from(self.boiler_heat_bps))
            .u64(self.bathers_served_total)
            .u64(self.herbal_baths_served_total)
            .u64(self.stockout_refusals);
    }
}

/// Real household larder slot for one of Qinghe's `10` `SongHousehold` families (zero ex-nihilo meals),
/// tracking grain, tea, charcoal fuel, evening lamp oil (`菜籽灯油`), and ancestral incense (`线香檀炷`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HouseholdPantrySlot {
    pub grain_units: u16,
    pub tea_units: u16,
    pub fuel_units: u16,
    pub lamp_oil_units: u16,
    pub incense_units: u16,
    pub suppers_cooked: u32,
    pub rent_paid_count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HouseholdPantryLedger {
    pub slots: [HouseholdPantrySlot; HOUSEHOLD_PANTRY_COUNT],
    pub total_suppers_consumed: u64,
    pub total_pantry_stockouts: u64,
    pub total_rent_payments: u64,
    pub total_lamp_oil_consumed: u64,
    pub total_incense_burned: u64,
}

impl Default for HouseholdPantryLedger {
    fn default() -> Self {
        Self::new()
    }
}

impl HouseholdPantryLedger {
    pub fn new() -> Self {
        Self {
            slots: [HouseholdPantrySlot {
                grain_units: 6,
                tea_units: 3,
                fuel_units: 4,
                lamp_oil_units: 4,
                incense_units: 3,
                suppers_cooked: 0,
                rent_paid_count: 0,
            }; HOUSEHOLD_PANTRY_COUNT],
            total_suppers_consumed: 0,
            total_pantry_stockouts: 0,
            total_rent_payments: 0,
            total_lamp_oil_consumed: 0,
            total_incense_burned: 0,
        }
    }

    /// Buys real market flour & charcoal into household `hh_idx`'s pantry, conserving stock & copper.
    pub fn buy_pantry_provisions(
        &mut self,
        hh_idx: usize,
        buyer_purse: &mut u32,
        ledger: &mut VenueStockLedger,
        treasuries: &mut SectorTreasuries,
    ) -> bool {
        let idx = hh_idx % HOUSEHOLD_PANTRY_COUNT;
        const PROVISION_BUNDLE_WEN: u32 = 16;
        if *buyer_purse < PROVISION_BUNDLE_WEN {
            return false;
        }
        let has_flour =
            ledger.venue_qty(SupplyVenueId::MarketStalls, SupplyCommodity::MilledFlour) >= 2;
        let has_fuel =
            ledger.venue_qty(SupplyVenueId::MarketStalls, SupplyCommodity::CharcoalFuel) >= 1;
        if !has_flour || !has_fuel {
            return false;
        }
        if !treasuries.collect_revenue(buyer_purse, SectorKind::Kitchen, PROVISION_BUNDLE_WEN, 200)
        {
            return false;
        }
        let _ = ledger.consume(SupplyVenueId::MarketStalls, SupplyCommodity::MilledFlour, 2);
        let _ = ledger.consume(
            SupplyVenueId::MarketStalls,
            SupplyCommodity::CharcoalFuel,
            1,
        );
        self.slots[idx].grain_units = self.slots[idx].grain_units.saturating_add(4);
        self.slots[idx].fuel_units = self.slots[idx].fuel_units.saturating_add(2);
        self.slots[idx].tea_units = self.slots[idx].tea_units.saturating_add(1);
        true
    }

    /// Consumes real pantry grain (+ fuel) for a `HouseholdSupper` — strictly refuses ex-nihilo meals!
    pub fn consume_household_supper(&mut self, hh_idx: usize) -> bool {
        let idx = hh_idx % HOUSEHOLD_PANTRY_COUNT;
        let slot = &mut self.slots[idx];
        if slot.grain_units == 0 || slot.fuel_units == 0 {
            self.total_pantry_stockouts = self.total_pantry_stockouts.saturating_add(1);
            return false;
        }
        slot.grain_units -= 1;
        slot.fuel_units -= 1;
        slot.suppers_cooked = slot.suppers_cooked.saturating_add(1);
        self.total_suppers_consumed = self.total_suppers_consumed.saturating_add(1);
        true
    }

    /// Buys real market `LampOil` & `TempleIncense` into household `hh_idx`'s larder, conserving
    /// physical stock & copper bit-for-bit (`22`文 with 2% `商税` to `YamenGranary`).
    pub fn buy_household_essentials(
        &mut self,
        hh_idx: usize,
        buyer_purse: &mut u32,
        ledger: &mut VenueStockLedger,
        treasuries: &mut SectorTreasuries,
    ) -> bool {
        let idx = hh_idx % HOUSEHOLD_PANTRY_COUNT;
        const ESSENTIALS_BUNDLE_WEN: u32 = 22;
        if *buyer_purse < ESSENTIALS_BUNDLE_WEN {
            return false;
        }
        let has_oil = ledger.venue_qty(SupplyVenueId::MarketStalls, SupplyCommodity::LampOil) >= 1;
        let has_incense =
            ledger.venue_qty(SupplyVenueId::MarketStalls, SupplyCommodity::TempleIncense) >= 1;
        if !has_oil || !has_incense {
            return false;
        }
        if !treasuries.collect_revenue(
            buyer_purse,
            SectorKind::Apothecary,
            ESSENTIALS_BUNDLE_WEN,
            200,
        ) {
            return false;
        }
        let _ = ledger.consume(SupplyVenueId::MarketStalls, SupplyCommodity::LampOil, 1);
        let _ = ledger.consume(
            SupplyVenueId::MarketStalls,
            SupplyCommodity::TempleIncense,
            1,
        );
        self.slots[idx].lamp_oil_units = self.slots[idx].lamp_oil_units.saturating_add(3);
        self.slots[idx].incense_units = self.slots[idx].incense_units.saturating_add(2);
        true
    }

    /// Burns 1 real household evening lamp-oil unit (`菜籽灯油`) — strictly refuses ex-nihilo lighting!
    pub fn consume_lamp_oil(&mut self, hh_idx: usize) -> bool {
        let idx = hh_idx % HOUSEHOLD_PANTRY_COUNT;
        let slot = &mut self.slots[idx];
        if slot.lamp_oil_units == 0 {
            self.total_pantry_stockouts = self.total_pantry_stockouts.saturating_add(1);
            return false;
        }
        slot.lamp_oil_units -= 1;
        self.total_lamp_oil_consumed = self.total_lamp_oil_consumed.saturating_add(1);
        true
    }

    /// Burns 1 real household ancestral/shrine incense stick (`线香檀炷`) — strictly refuses ex-nihilo!
    pub fn consume_incense(&mut self, hh_idx: usize) -> bool {
        let idx = hh_idx % HOUSEHOLD_PANTRY_COUNT;
        let slot = &mut self.slots[idx];
        if slot.incense_units == 0 {
            self.total_pantry_stockouts = self.total_pantry_stockouts.saturating_add(1);
            return false;
        }
        slot.incense_units -= 1;
        self.total_incense_burned = self.total_incense_burned.saturating_add(1);
        true
    }

    /// Settles weekly household rent into `SectorKind::YamenGranary`, conserving copper bit-for-bit.
    pub fn pay_weekly_rent(
        &mut self,
        hh_idx: usize,
        payer_purse: &mut u32,
        treasuries: &mut SectorTreasuries,
        rent_wen: u32,
    ) -> bool {
        let idx = hh_idx % HOUSEHOLD_PANTRY_COUNT;
        if !treasuries.collect_revenue(payer_purse, SectorKind::YamenGranary, rent_wen, 0) {
            return false;
        }
        self.slots[idx].rent_paid_count = self.slots[idx].rent_paid_count.saturating_add(1);
        self.total_rent_payments = self.total_rent_payments.saturating_add(1);
        true
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        for s in &self.slots {
            h.u32(u32::from(s.grain_units))
                .u32(u32::from(s.tea_units))
                .u32(u32::from(s.fuel_units))
                .u32(u32::from(s.lamp_oil_units))
                .u32(u32::from(s.incense_units))
                .u32(s.suppers_cooked)
                .u32(s.rent_paid_count);
        }
        h.u64(self.total_suppers_consumed)
            .u64(self.total_pantry_stockouts)
            .u64(self.total_rent_payments)
            .u64(self.total_lamp_oil_consumed)
            .u64(self.total_incense_burned);
    }
}

/// Physical carrier dispatch board replacing cosmetic rail loops with real inventory transfers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogisticsJobBoard {
    pub orders: Vec<CarrierOrder>,
    pub next_order_id: u32,
    pub total_orders_created: u64,
    pub total_orders_delivered: u64,
    pub total_units_hauled: u64,
    pub total_orders_cancelled: u64,
}

impl Default for LogisticsJobBoard {
    fn default() -> Self {
        Self::new()
    }
}

impl LogisticsJobBoard {
    pub fn new() -> Self {
        Self {
            orders: Vec::with_capacity(MAX_CARRIER_ORDERS),
            next_order_id: 1,
            total_orders_created: 0,
            total_orders_delivered: 0,
            total_units_hauled: 0,
            total_orders_cancelled: 0,
        }
    }

    /// Posts a new physical `CarrierOrder` (deduplicating active identical `(origin, dest, commodity)`).
    #[allow(clippy::too_many_arguments)]
    pub fn create_order(
        &mut self,
        origin: SupplyVenueId,
        dest: SupplyVenueId,
        commodity: SupplyCommodity,
        qty: u16,
        carrier_kind: CarrierKind,
        reward_wen: u32,
        tick: u64,
    ) -> Option<u32> {
        if origin == dest || qty == 0 {
            return None;
        }
        // Evict completed/cancelled history first when full
        if self.orders.len() >= MAX_CARRIER_ORDERS {
            self.orders.retain(|o| {
                matches!(
                    o.status,
                    CarrierOrderStatus::Open
                        | CarrierOrderStatus::Claimed
                        | CarrierOrderStatus::InTransit
                )
            });
        }
        if self.orders.len() >= MAX_CARRIER_ORDERS {
            return None;
        }
        let dup = self.orders.iter().any(|o| {
            matches!(
                o.status,
                CarrierOrderStatus::Open
                    | CarrierOrderStatus::Claimed
                    | CarrierOrderStatus::InTransit
            ) && o.origin == origin
                && o.dest == dest
                && o.commodity == commodity
        });
        if dup {
            return None;
        }
        let id = self.next_order_id;
        self.next_order_id = self.next_order_id.saturating_add(1);
        self.orders.push(CarrierOrder {
            id,
            origin,
            dest,
            commodity,
            qty,
            carried_qty: 0,
            prop: commodity.default_prop(),
            status: CarrierOrderStatus::Open,
            carrier_id: None,
            carrier_kind,
            reward_wen,
            created_tick: tick,
        });
        self.total_orders_created = self.total_orders_created.saturating_add(1);
        Some(id)
    }

    /// Atomically claims an `Open` order matching `carrier_kind`.
    pub fn claim_order(
        &mut self,
        order_id: u32,
        carrier_id: u32,
        carrier_kind: CarrierKind,
    ) -> bool {
        let Some(o) = self.orders.iter_mut().find(|o| o.id == order_id) else {
            return false;
        };
        if o.status != CarrierOrderStatus::Open || o.carrier_kind != carrier_kind {
            return false;
        }
        o.status = CarrierOrderStatus::Claimed;
        o.carrier_id = Some(carrier_id);
        true
    }

    /// Claims the oldest open order for `carrier_kind`, returning its `order_id`.
    pub fn claim_next_open(&mut self, carrier_id: u32, carrier_kind: CarrierKind) -> Option<u32> {
        let o = self
            .orders
            .iter_mut()
            .find(|o| o.status == CarrierOrderStatus::Open && o.carrier_kind == carrier_kind)?;
        o.status = CarrierOrderStatus::Claimed;
        o.carrier_id = Some(carrier_id);
        Some(o.id)
    }

    /// Physically loads up to `order.qty` units out of `ledger[origin][commodity]` into carrier hands.
    /// Zero phantom cargo: if origin is empty, cancels cleanly and returns `0`.
    pub fn pickup_order(
        &mut self,
        order_id: u32,
        carrier_id: u32,
        ledger: &mut VenueStockLedger,
        sanitation: &mut SanitationCycleLedger,
    ) -> u16 {
        let Some(o) = self.orders.iter_mut().find(|o| o.id == order_id) else {
            return 0;
        };
        if o.status != CarrierOrderStatus::Claimed || o.carrier_id != Some(carrier_id) {
            return 0;
        }
        let avail = ledger.venue_qty(o.origin, o.commodity);
        let take = u32::from(o.qty).min(avail);
        if take == 0 || !ledger.consume(o.origin, o.commodity, take) {
            o.status = CarrierOrderStatus::Cancelled;
            self.total_orders_cancelled = self.total_orders_cancelled.saturating_add(1);
            return 0;
        }
        o.carried_qty = take as u16;
        o.status = CarrierOrderStatus::InTransit;
        if o.commodity == SupplyCommodity::NightsoilCompost
            && o.origin == SupplyVenueId::LatrineSanitation
        {
            sanitation.on_nightsoil_picked_up(take);
        }
        o.carried_qty
    }

    /// Physically unloads `order.carried_qty` into `ledger[dest][commodity]`, pays carrier wage
    /// strictly from the destination sector treasury, and updates sanitation/bathhouse ledgers.
    #[allow(clippy::too_many_arguments)]
    pub fn deliver_order(
        &mut self,
        order_id: u32,
        carrier_id: u32,
        ledger: &mut VenueStockLedger,
        sanitation: &mut SanitationCycleLedger,
        bathhouse: &mut BathhouseResourceLedger,
        treasuries: &mut SectorTreasuries,
        carrier_purse: &mut u32,
    ) -> u16 {
        let Some(o) = self.orders.iter_mut().find(|o| o.id == order_id) else {
            return 0;
        };
        if o.status != CarrierOrderStatus::InTransit || o.carrier_id != Some(carrier_id) {
            return 0;
        }
        let qty = o.carried_qty;
        if qty == 0 {
            o.status = CarrierOrderStatus::Cancelled;
            self.total_orders_cancelled = self.total_orders_cancelled.saturating_add(1);
            return 0;
        }
        ledger.deposit(o.dest, o.commodity, u32::from(qty));
        ledger.closed_loop_transfers = ledger.closed_loop_transfers.saturating_add(1);
        o.carried_qty = 0;
        o.status = CarrierOrderStatus::Delivered;
        self.total_orders_delivered = self.total_orders_delivered.saturating_add(1);
        self.total_units_hauled = self.total_units_hauled.saturating_add(u64::from(qty));

        if o.commodity == SupplyCommodity::NightsoilCompost
            && o.dest == SupplyVenueId::WestGrainField
        {
            sanitation.on_compost_delivered_to_farm(u32::from(qty));
        }
        if o.dest == SupplyVenueId::LatrineSanitation && o.commodity == SupplyCommodity::BambooPaper
        {
            let _ = sanitation.restock_bamboo_paper_from_venue(ledger);
        }
        if o.dest == SupplyVenueId::PublicBathhouse {
            let _ = bathhouse.restock_from_venue_ledger(ledger);
        }

        let payer_sector = o.dest.sector();
        let _ = treasuries.pay_wage(payer_sector, carrier_purse, o.reward_wen);
        qty
    }

    /// Losslessly cancels an active order, returning any in-transit `carried_qty` back to `origin`
    /// and rolling back `SanitationCycleLedger` when nightsoil returns to `LatrineSanitation`.
    pub fn cancel_and_return_cargo(
        &mut self,
        order_id: u32,
        ledger: &mut VenueStockLedger,
        sanitation: &mut SanitationCycleLedger,
    ) -> u16 {
        let Some(o) = self.orders.iter_mut().find(|o| o.id == order_id) else {
            return 0;
        };
        if matches!(
            o.status,
            CarrierOrderStatus::Delivered | CarrierOrderStatus::Cancelled
        ) {
            return 0;
        }
        let returned = o.carried_qty;
        if returned > 0 {
            ledger.deposit(o.origin, o.commodity, u32::from(returned));
            if o.commodity == SupplyCommodity::NightsoilCompost
                && o.origin == SupplyVenueId::LatrineSanitation
            {
                sanitation.on_nightsoil_returned(u32::from(returned));
            }
            o.carried_qty = 0;
        }
        o.status = CarrierOrderStatus::Cancelled;
        self.total_orders_cancelled = self.total_orders_cancelled.saturating_add(1);
        returned
    }

    /// Total physical units currently carried in transit for `commodity` (for exact mass audits).
    pub fn in_transit_commodity(&self, commodity: SupplyCommodity) -> u32 {
        self.orders
            .iter()
            .filter(|o| o.status == CarrierOrderStatus::InTransit && o.commodity == commodity)
            .map(|o| u32::from(o.carried_qty))
            .sum()
    }

    /// Scans real venue/sanitation/bathhouse shortages and posts concrete `CarrierOrder`s.
    pub fn auto_generate_replenishment_orders(
        &mut self,
        tick: u64,
        ledger: &VenueStockLedger,
        sanitation: &SanitationCycleLedger,
        bathhouse: &BathhouseResourceLedger,
    ) -> usize {
        let mut created = 0usize;
        // 1. Circular sanitation: haul nightsoil from LatrineSanitation -> WestGrainField promptly
        //    so latrine waste never piles up to 24/24 capacity or crashes cleanliness!
        let waste_avail = ledger.venue_qty(
            SupplyVenueId::LatrineSanitation,
            SupplyCommodity::NightsoilCompost,
        );
        if sanitation.latrine_waste_units >= 3 && waste_avail >= 3 {
            let haul_qty = if sanitation.latrine_waste_units >= 12 && waste_avail >= 6 {
                6u16
            } else {
                4u16.min(waste_avail as u16)
            };
            if self
                .create_order(
                    SupplyVenueId::LatrineSanitation,
                    SupplyVenueId::WestGrainField,
                    SupplyCommodity::NightsoilCompost,
                    haul_qty,
                    CarrierKind::SanitationCarrier,
                    14,
                    tick,
                )
                .is_some()
            {
                created += 1;
            }
        }
        // 2. Farm grain -> WatermillGranary -> TavernKitchen & MarketStalls
        if ledger.venue_qty(SupplyVenueId::WatermillGranary, SupplyCommodity::RawGrain) < 18
            && ledger.venue_qty(SupplyVenueId::WestGrainField, SupplyCommodity::RawGrain) >= 8
            && self
                .create_order(
                    SupplyVenueId::WestGrainField,
                    SupplyVenueId::WatermillGranary,
                    SupplyCommodity::RawGrain,
                    8,
                    CarrierKind::FootPorter,
                    16,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        if ledger.venue_qty(SupplyVenueId::TavernKitchen, SupplyCommodity::MilledFlour) < 14
            && ledger.venue_qty(
                SupplyVenueId::WatermillGranary,
                SupplyCommodity::MilledFlour,
            ) >= 6
            && self
                .create_order(
                    SupplyVenueId::WatermillGranary,
                    SupplyVenueId::TavernKitchen,
                    SupplyCommodity::MilledFlour,
                    6,
                    CarrierKind::FootPorter,
                    14,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        if ledger.venue_qty(SupplyVenueId::MarketStalls, SupplyCommodity::MilledFlour) < 12
            && ledger.venue_qty(
                SupplyVenueId::WatermillGranary,
                SupplyCommodity::MilledFlour,
            ) >= 6
            && self
                .create_order(
                    SupplyVenueId::WatermillGranary,
                    SupplyVenueId::MarketStalls,
                    SupplyCommodity::MilledFlour,
                    6,
                    CarrierKind::FootPorter,
                    12,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        // 3. Bathhouse & civic charcoal, clean water, soapberry, mugwort & bamboo paper replenishment
        let charcoal_origin =
            if ledger.venue_qty(SupplyVenueId::CanalWharf, SupplyCommodity::CharcoalFuel) >= 6 {
                Some(SupplyVenueId::CanalWharf)
            } else if ledger.venue_qty(SupplyVenueId::WestGrainField, SupplyCommodity::CharcoalFuel)
                >= 6
            {
                Some(SupplyVenueId::WestGrainField)
            } else {
                None
            };
        if let Some(c_src) = charcoal_origin {
            if bathhouse.charcoal_units < 8
                && self
                    .create_order(
                        c_src,
                        SupplyVenueId::PublicBathhouse,
                        SupplyCommodity::CharcoalFuel,
                        6,
                        CarrierKind::FootPorter,
                        14,
                        tick,
                    )
                    .is_some()
            {
                created += 1;
            }
            for &(dest, min_par, batch) in &[
                (SupplyVenueId::MarketStalls, 12u32, 6u16),
                (SupplyVenueId::IronSmithy, 10, 6),
                (SupplyVenueId::TavernKitchen, 12, 6),
                (SupplyVenueId::ApothecaryHall, 8, 6),
                (SupplyVenueId::WatermillGranary, 8, 6),
                (SupplyVenueId::WaziTheater, 6, 4),
            ] {
                if ledger.venue_qty(dest, SupplyCommodity::CharcoalFuel) < min_par
                    && ledger.venue_qty(c_src, SupplyCommodity::CharcoalFuel) >= u32::from(batch)
                    && self
                        .create_order(
                            c_src,
                            dest,
                            SupplyCommodity::CharcoalFuel,
                            batch,
                            CarrierKind::FootPorter,
                            14,
                            tick,
                        )
                        .is_some()
                {
                    created += 1;
                }
            }
        }
        if bathhouse.water_units < 16
            && ledger.venue_qty(
                SupplyVenueId::LatrineSanitation,
                SupplyCommodity::CleanWater,
            ) >= 8
            && self
                .create_order(
                    SupplyVenueId::LatrineSanitation,
                    SupplyVenueId::PublicBathhouse,
                    SupplyCommodity::CleanWater,
                    8,
                    CarrierKind::SanitationCarrier,
                    12,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        // Wave-20 (`W20-4`): CleanWater distribution from well depot -> Apothecary, Granary, Kitchen
        for &(dest, min_par, batch) in &[
            (SupplyVenueId::ApothecaryHall, 10u32, 6u16),
            (SupplyVenueId::WatermillGranary, 10, 6),
            (SupplyVenueId::TavernKitchen, 10, 6),
        ] {
            if ledger.venue_qty(dest, SupplyCommodity::CleanWater) < min_par
                && ledger.venue_qty(
                    SupplyVenueId::LatrineSanitation,
                    SupplyCommodity::CleanWater,
                ) >= u32::from(batch) + 4
                && self
                    .create_order(
                        SupplyVenueId::LatrineSanitation,
                        dest,
                        SupplyCommodity::CleanWater,
                        batch,
                        CarrierKind::SanitationCarrier,
                        12,
                        tick,
                    )
                    .is_some()
            {
                created += 1;
            }
        }
        if bathhouse.soapberry_units < 8
            && ledger.venue_qty(SupplyVenueId::WestGrainField, SupplyCommodity::Soapberry) >= 4
            && self
                .create_order(
                    SupplyVenueId::WestGrainField,
                    SupplyVenueId::PublicBathhouse,
                    SupplyCommodity::Soapberry,
                    4,
                    CarrierKind::FootPorter,
                    12,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        if bathhouse.mugwort_herb_units < 6
            && ledger.venue_qty(SupplyVenueId::ApothecaryHall, SupplyCommodity::MugwortHerbs) >= 4
            && self
                .create_order(
                    SupplyVenueId::ApothecaryHall,
                    SupplyVenueId::PublicBathhouse,
                    SupplyCommodity::MugwortHerbs,
                    4,
                    CarrierKind::FootPorter,
                    12,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        if sanitation.bamboo_paper_units < 10
            && ledger.venue_qty(
                SupplyVenueId::WatermillGranary,
                SupplyCommodity::BambooPaper,
            ) >= 4
            && self
                .create_order(
                    SupplyVenueId::WatermillGranary,
                    SupplyVenueId::LatrineSanitation,
                    SupplyCommodity::BambooPaper,
                    if ledger.venue_qty(
                        SupplyVenueId::WatermillGranary,
                        SupplyCommodity::BambooPaper,
                    ) >= 6
                    {
                        6
                    } else {
                        4
                    },
                    CarrierKind::FootPorter,
                    10,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        // 4. Industry & retail routes: ore -> IronSmithy, herbs -> Apothecary/Bathhouse/Kitchen,
        //    silk -> Textile/Theater, fish -> Kitchen, incense/cloth/meals/oil -> MarketStalls!
        if ledger.venue_qty(SupplyVenueId::IronSmithy, SupplyCommodity::IronOre) < 10
            && ledger.venue_qty(SupplyVenueId::CanalWharf, SupplyCommodity::IronOre) >= 6
            && self
                .create_order(
                    SupplyVenueId::CanalWharf,
                    SupplyVenueId::IronSmithy,
                    SupplyCommodity::IronOre,
                    6,
                    CarrierKind::FootPorter,
                    16,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        if ledger.venue_qty(SupplyVenueId::ApothecaryHall, SupplyCommodity::WildHerbs) < 12
            && ledger.venue_qty(SupplyVenueId::WestGrainField, SupplyCommodity::WildHerbs) >= 6
            && self
                .create_order(
                    SupplyVenueId::WestGrainField,
                    SupplyVenueId::ApothecaryHall,
                    SupplyCommodity::WildHerbs,
                    6,
                    CarrierKind::FootPorter,
                    14,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        if ledger.venue_qty(SupplyVenueId::PublicBathhouse, SupplyCommodity::WildHerbs) < 6
            && ledger.venue_qty(SupplyVenueId::WestGrainField, SupplyCommodity::WildHerbs) >= 4
            && self
                .create_order(
                    SupplyVenueId::WestGrainField,
                    SupplyVenueId::PublicBathhouse,
                    SupplyCommodity::WildHerbs,
                    4,
                    CarrierKind::FootPorter,
                    12,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        if ledger.venue_qty(SupplyVenueId::TavernKitchen, SupplyCommodity::FreshCarp) < 10
            && ledger.venue_qty(SupplyVenueId::CanalWharf, SupplyCommodity::FreshCarp) >= 6
            && self
                .create_order(
                    SupplyVenueId::CanalWharf,
                    SupplyVenueId::TavernKitchen,
                    SupplyCommodity::FreshCarp,
                    6,
                    CarrierKind::FootPorter,
                    14,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        if ledger.venue_qty(SupplyVenueId::TextileWorkshop, SupplyCommodity::RawSilk) < 12
            && ledger.venue_qty(SupplyVenueId::WestGrainField, SupplyCommodity::RawSilk) >= 6
            && self
                .create_order(
                    SupplyVenueId::WestGrainField,
                    SupplyVenueId::TextileWorkshop,
                    SupplyCommodity::RawSilk,
                    6,
                    CarrierKind::FootPorter,
                    14,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        if ledger.venue_qty(SupplyVenueId::WaziTheater, SupplyCommodity::RawSilk) < 6
            && ledger.venue_qty(SupplyVenueId::WestGrainField, SupplyCommodity::RawSilk) >= 4
            && self
                .create_order(
                    SupplyVenueId::WestGrainField,
                    SupplyVenueId::WaziTheater,
                    SupplyCommodity::RawSilk,
                    4,
                    CarrierKind::FootPorter,
                    14,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        if ledger.venue_qty(SupplyVenueId::MarketStalls, SupplyCommodity::TempleIncense) < 10
            && ledger.venue_qty(
                SupplyVenueId::ApothecaryHall,
                SupplyCommodity::TempleIncense,
            ) >= 6
            && self
                .create_order(
                    SupplyVenueId::ApothecaryHall,
                    SupplyVenueId::MarketStalls,
                    SupplyCommodity::TempleIncense,
                    6,
                    CarrierKind::FootPorter,
                    12,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        if ledger.venue_qty(SupplyVenueId::MarketStalls, SupplyCommodity::LampOil) < 10
            && ledger.venue_qty(SupplyVenueId::CanalWharf, SupplyCommodity::LampOil) >= 6
            && self
                .create_order(
                    SupplyVenueId::CanalWharf,
                    SupplyVenueId::MarketStalls,
                    SupplyCommodity::LampOil,
                    6,
                    CarrierKind::FootPorter,
                    12,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        if ledger.venue_qty(SupplyVenueId::MarketStalls, SupplyCommodity::CookedMeals) < 10
            && ledger.venue_qty(SupplyVenueId::TavernKitchen, SupplyCommodity::CookedMeals) >= 12
            && self
                .create_order(
                    SupplyVenueId::TavernKitchen,
                    SupplyVenueId::MarketStalls,
                    SupplyCommodity::CookedMeals,
                    6,
                    CarrierKind::FootPorter,
                    12,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        if ledger.venue_qty(SupplyVenueId::MarketStalls, SupplyCommodity::WovenCloth) < 8
            && ledger.venue_qty(SupplyVenueId::TextileWorkshop, SupplyCommodity::WovenCloth) >= 10
            && self
                .create_order(
                    SupplyVenueId::TextileWorkshop,
                    SupplyVenueId::MarketStalls,
                    SupplyCommodity::WovenCloth,
                    4,
                    CarrierKind::FootPorter,
                    12,
                    tick,
                )
                .is_some()
        {
            created += 1;
        }
        // 5. Wave-8 (`ODY-S5`): Auto-dispatch `CanalWharf` surplus (`> 24`) to town workshops,
        //    mill, kitchen, bathhouse, apothecary & stalls so maritime/convoy cargo never piles up
        //    at the wharf while urban venues starve!
        let wharf_dispatches: &[(SupplyCommodity, SupplyVenueId, u32, u16, u32)] = &[
            (
                SupplyCommodity::RawGrain,
                SupplyVenueId::WatermillGranary,
                48,
                10,
                16,
            ),
            (
                SupplyCommodity::CharcoalFuel,
                SupplyVenueId::PublicBathhouse,
                32,
                8,
                14,
            ),
            (
                SupplyCommodity::CharcoalFuel,
                SupplyVenueId::TavernKitchen,
                32,
                8,
                14,
            ),
            (
                SupplyCommodity::WildHerbs,
                SupplyVenueId::ApothecaryHall,
                32,
                8,
                14,
            ),
            (
                SupplyCommodity::RawSilk,
                SupplyVenueId::TextileWorkshop,
                32,
                8,
                14,
            ),
            (
                SupplyCommodity::WovenCloth,
                SupplyVenueId::MarketStalls,
                32,
                8,
                12,
            ),
            (
                SupplyCommodity::TeaCakes,
                SupplyVenueId::TavernKitchen,
                28,
                6,
                12,
            ),
            (
                SupplyCommodity::SpicesSalt,
                SupplyVenueId::TavernKitchen,
                28,
                6,
                12,
            ),
            (
                SupplyCommodity::LampOil,
                SupplyVenueId::MarketStalls,
                28,
                6,
                12,
            ),
            (
                SupplyCommodity::TempleIncense,
                SupplyVenueId::ApothecaryHall,
                28,
                6,
                12,
            ),
            (
                SupplyCommodity::CeladonWare,
                SupplyVenueId::MarketStalls,
                24,
                4,
                14,
            ),
            (
                SupplyCommodity::StationeryScrolls,
                SupplyVenueId::WaziTheater,
                24,
                4,
                14,
            ),
        ];
        for &(commodity, dest, dest_cap, batch_qty, wage_wen) in wharf_dispatches {
            if ledger.venue_qty(SupplyVenueId::CanalWharf, commodity) > 24
                && ledger.venue_qty(dest, commodity) < dest_cap
                && self
                    .create_order(
                        SupplyVenueId::CanalWharf,
                        dest,
                        commodity,
                        batch_qty,
                        CarrierKind::FootPorter,
                        wage_wen,
                        tick,
                    )
                    .is_some()
            {
                created += 1;
            }
        }
        created
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u32(self.next_order_id)
            .u64(self.total_orders_created)
            .u64(self.total_orders_delivered)
            .u64(self.total_units_hauled)
            .u64(self.total_orders_cancelled)
            .u32(self.orders.len() as u32);
        for o in &self.orders {
            h.u32(o.id)
                .u8(o.origin as u8)
                .u8(o.dest as u8)
                .u8(o.commodity as u8)
                .u32(u32::from(o.qty))
                .u32(u32::from(o.carried_qty))
                .u8(o.status as u8);
        }
    }
}

/// Top-level unified Wave-7 (`M115`) Northern Song multi-sector supply-chain & carrier state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupplyChainState {
    pub treasuries: SectorTreasuries,
    pub venues: VenueStockLedger,
    pub jobs: LogisticsJobBoard,
    pub sanitation: SanitationCycleLedger,
    pub bathhouse: BathhouseResourceLedger,
    pub pantries: HouseholdPantryLedger,
    pub theater_tickets_sold: u64,
    pub clinic_elixirs_dispensed: u64,
    pub winter_cloaks_sold: u64,
    pub summer_gauze_sold: u64,
    pub work_tunics_sold: u64,
    pub shrine_incense_offered: u64,
    pub household_skus_sold: u64,
    pub granary_relief_grain_issued: u64,
    pub convoy_cargo_units_received: u64,
    pub coach_cargo_units_received: u64,
    /// Wave-20 (`W20-4`): Pure-integer dynamic scarcity price index (`7_500..=15_000` bps) per SKU.
    pub price_bps: [u16; SUPPLY_COMMODITY_COUNT],
    /// Wave-20 (`W20-4`): Pure-integer treasury-responsive wage multiplier (`8_000..=14_000` bps) per sector.
    pub wage_bps: [u16; SECTOR_COUNT],
    /// Wave-20 (`W20-4`): Last real solar day stepped into `OntologySupplyState` (`1×/real solar day`).
    pub last_ontology_supply_day: u16,
}

impl Default for SupplyChainState {
    fn default() -> Self {
        Self::new()
    }
}

impl SupplyChainState {
    pub fn new() -> Self {
        Self {
            treasuries: SectorTreasuries::new(),
            venues: VenueStockLedger::new(),
            jobs: LogisticsJobBoard::new(),
            sanitation: SanitationCycleLedger::new(),
            bathhouse: BathhouseResourceLedger::new(),
            pantries: HouseholdPantryLedger::new(),
            theater_tickets_sold: 0,
            clinic_elixirs_dispensed: 0,
            winter_cloaks_sold: 0,
            summer_gauze_sold: 0,
            work_tunics_sold: 0,
            shrine_incense_offered: 0,
            household_skus_sold: 0,
            granary_relief_grain_issued: 0,
            convoy_cargo_units_received: 0,
            coach_cargo_units_received: 0,
            price_bps: [10_000; SUPPLY_COMMODITY_COUNT],
            wage_bps: [10_000; SECTOR_COUNT],
            last_ontology_supply_day: 0,
        }
    }

    /// Wave-20 (`W20-4`): Recomputes pure-integer dynamic scarcity prices (`7_500..=15_000` bps)
    /// from `(target_par / current_stock)` and treasury-responsive wages (`8_000..=14_000` bps).
    pub fn recompute_dynamic_market_rates(&mut self) {
        for &comm in &SupplyCommodity::ALL {
            let ci = comm as usize;
            let par = comm.target_par_units().max(1);
            let stock = self.venues.total_commodity(comm);
            let target: u16 = if stock == 0 {
                15_000
            } else {
                ((u64::from(par) * 10_000) / u64::from(stock)).clamp(7_500, 15_000) as u16
            };
            self.price_bps[ci] = ((u32::from(self.price_bps[ci]) + u32::from(target)) / 2)
                .clamp(7_500, 15_000) as u16;
        }
        for &sec in &SectorKind::ALL {
            let si = sec as usize;
            let par_copper: u32 = match sec {
                SectorKind::Kitchen => 6_000,
                SectorKind::YamenGranary => 5_000,
                _ => 3_400,
            };
            let bal = self.treasuries.balance(sec);
            let target =
                ((u64::from(bal) * 10_000) / u64::from(par_copper)).clamp(8_000, 14_000) as u16;
            self.wage_bps[si] = ((u32::from(self.wage_bps[si]) + u32::from(target)) / 2)
                .clamp(8_000, 14_000) as u16;
        }
    }

    #[inline]
    pub fn dynamic_price_wen(&self, commodity: SupplyCommodity, base_wen: u32) -> u32 {
        let bps = self.price_bps[commodity as usize].clamp(7_500, 15_000);
        ((u64::from(base_wen) * u64::from(bps)) / 10_000).max(1) as u32
    }

    #[inline]
    pub fn dynamic_wage_wen(&self, sector: SectorKind, base_wen: u32) -> u32 {
        let bps = self.wage_bps[sector as usize].clamp(8_000, 14_000);
        ((u64::from(base_wen) * u64::from(bps)) / 10_000).max(1) as u32
    }

    /// Wave-20 (`W20-4`): Recycles `gastronomy.guild_kitchen_copper` profit above working capital
    /// (`8_600` wen) bit-for-bit into `SectorTreasuries` (prioritizing under-capitalized producer
    /// sectors for wholesale food/fuel/craft procurement, conserving total copper with `Δcopper == 0`).
    pub fn rebalance_guild_kitchen_and_treasuries(
        &mut self,
        gastronomy: &mut GastronomyState,
    ) -> u32 {
        let surplus = gastronomy.drain_surplus_copper(8_600);
        if surplus == 0 {
            return 0;
        }
        let mut remaining = surplus;
        // 1. First top up any sector treasury below healthy working-capital floor (`3_200 wen`).
        for &sec in &[
            SectorKind::Kitchen,
            SectorKind::YamenGranary,
            SectorKind::Apothecary,
            SectorKind::Smithy,
            SectorKind::Textile,
            SectorKind::Bathhouse,
            SectorKind::Theater,
        ] {
            if remaining == 0 {
                break;
            }
            let target = match sec {
                SectorKind::Kitchen => 6_000,
                SectorKind::YamenGranary => 5_200,
                _ => 3_200,
            };
            let cur = self.treasuries.balance(sec);
            if cur < target {
                let grant = (target - cur).min(remaining);
                self.treasuries.copper_wen[sec as usize] =
                    self.treasuries.copper_wen[sec as usize].saturating_add(grant);
                remaining -= grant;
            }
        }
        // 2. Distribute any remaining wholesale profit proportionally across active guilds.
        if remaining > 0 {
            let weights: &[(SectorKind, u32)] = &[
                (SectorKind::Kitchen, 35),
                (SectorKind::YamenGranary, 20),
                (SectorKind::Apothecary, 10),
                (SectorKind::Smithy, 10),
                (SectorKind::Textile, 10),
                (SectorKind::Bathhouse, 8),
                (SectorKind::Theater, 7),
            ];
            let pool = remaining;
            for &(sec, pct) in weights {
                let share = ((u64::from(pool) * u64::from(pct)) / 100) as u32;
                let give = share.min(remaining);
                self.treasuries.copper_wen[sec as usize] =
                    self.treasuries.copper_wen[sec as usize].saturating_add(give);
                remaining -= give;
            }
            if remaining > 0 {
                self.treasuries.copper_wen[SectorKind::Kitchen as usize] =
                    self.treasuries.copper_wen[SectorKind::Kitchen as usize]
                        .saturating_add(remaining);
            }
        }
        surplus
    }

    /// Sells one `WaziTheater` (`勾栏瓦舍`) ticket, routing 2% `商税` to `YamenGranary`.
    pub fn sell_theater_ticket(&mut self, patron_purse: &mut u32, ticket_wen: u32) -> bool {
        if !self
            .treasuries
            .collect_revenue(patron_purse, SectorKind::Theater, ticket_wen, 200)
        {
            return false;
        }
        self.theater_tickets_sold = self.theater_tickets_sold.saturating_add(1);
        true
    }

    /// Dispenses one real `HealingElixirs` dose from `ApothecaryHall` to a clinic patient.
    pub fn dispense_clinic_elixir(&mut self, patient_purse: &mut u32, fee_wen: u32) -> bool {
        if self.venues.venue_qty(
            SupplyVenueId::ApothecaryHall,
            SupplyCommodity::HealingElixirs,
        ) == 0
        {
            return false;
        }
        if !self
            .treasuries
            .collect_revenue(patient_purse, SectorKind::Apothecary, fee_wen, 200)
        {
            return false;
        }
        let _ = self.venues.consume(
            SupplyVenueId::ApothecaryHall,
            SupplyCommodity::HealingElixirs,
            1,
        );
        self.clinic_elixirs_dispensed = self.clinic_elixirs_dispensed.saturating_add(1);
        true
    }

    /// Sells one real tailored `WinterCloaks` garment from `TextileWorkshop` to a resident.
    pub fn sell_winter_cloak(&mut self, buyer_purse: &mut u32, price_wen: u32) -> bool {
        if self.venues.venue_qty(
            SupplyVenueId::TextileWorkshop,
            SupplyCommodity::WinterCloaks,
        ) == 0
        {
            return false;
        }
        if !self
            .treasuries
            .collect_revenue(buyer_purse, SectorKind::Textile, price_wen, 200)
        {
            return false;
        }
        let _ = self.venues.consume(
            SupplyVenueId::TextileWorkshop,
            SupplyCommodity::WinterCloaks,
            1,
        );
        self.winter_cloaks_sold = self.winter_cloaks_sold.saturating_add(1);
        true
    }

    /// Sells one real woven `SummerGauze` (`蝉翼暑纱衣`) garment from `TextileWorkshop` to a resident.
    pub fn sell_summer_gauze(&mut self, buyer_purse: &mut u32, price_wen: u32) -> bool {
        if self
            .venues
            .venue_qty(SupplyVenueId::TextileWorkshop, SupplyCommodity::SummerGauze)
            == 0
        {
            return false;
        }
        if !self
            .treasuries
            .collect_revenue(buyer_purse, SectorKind::Textile, price_wen, 200)
        {
            return false;
        }
        let _ = self.venues.consume(
            SupplyVenueId::TextileWorkshop,
            SupplyCommodity::SummerGauze,
            1,
        );
        self.summer_gauze_sold = self.summer_gauze_sold.saturating_add(1);
        true
    }

    /// Sells one real tailored `WorkTunics` (`青布工衣`) garment from `TextileWorkshop` to a resident.
    pub fn sell_work_tunic(&mut self, buyer_purse: &mut u32, price_wen: u32) -> bool {
        if self
            .venues
            .venue_qty(SupplyVenueId::TextileWorkshop, SupplyCommodity::WorkTunics)
            == 0
        {
            return false;
        }
        if !self
            .treasuries
            .collect_revenue(buyer_purse, SectorKind::Textile, price_wen, 200)
        {
            return false;
        }
        let _ = self.venues.consume(
            SupplyVenueId::TextileWorkshop,
            SupplyCommodity::WorkTunics,
            1,
        );
        self.work_tunics_sold = self.work_tunics_sold.saturating_add(1);
        true
    }

    /// Offers 1 real `TempleIncense` (`线香檀炷`) at the town shrine, sourcing strictly from
    /// `ApothecaryHall` or `MarketStalls` and conserving copper bit-for-bit with 2% `商税`.
    pub fn offer_shrine_incense(&mut self, offerer_purse: &mut u32, fee_wen: u32) -> bool {
        let source = if self.venues.venue_qty(
            SupplyVenueId::ApothecaryHall,
            SupplyCommodity::TempleIncense,
        ) > 0
        {
            SupplyVenueId::ApothecaryHall
        } else if self
            .venues
            .venue_qty(SupplyVenueId::MarketStalls, SupplyCommodity::TempleIncense)
            > 0
        {
            SupplyVenueId::MarketStalls
        } else {
            return false;
        };
        if !self
            .treasuries
            .collect_revenue(offerer_purse, SectorKind::Apothecary, fee_wen, 200)
        {
            return false;
        }
        let _ = self
            .venues
            .consume(source, SupplyCommodity::TempleIncense, 1);
        self.shrine_incense_offered = self.shrine_incense_offered.saturating_add(1);
        true
    }

    /// Generic conserved retail purchase of 1 real unit of ANY of the 28 `SupplyCommodity` SKUs
    /// from `venue`, routing revenue to `commodity.owning_sector()` with 2% `商税`.
    pub fn sell_venue_commodity(
        &mut self,
        venue: SupplyVenueId,
        commodity: SupplyCommodity,
        buyer_purse: &mut u32,
        price_wen: u32,
    ) -> bool {
        if self.venues.venue_qty(venue, commodity) == 0 {
            return false;
        }
        if !self
            .treasuries
            .collect_revenue(buyer_purse, commodity.owning_sector(), price_wen, 200)
        {
            return false;
        }
        let _ = self.venues.consume(venue, commodity, 1);
        self.household_skus_sold = self.household_skus_sold.saturating_add(1);
        true
    }

    /// Issues real grain relief from `WatermillGranary` (`常平仓`) — strictly zero ex-nihilo relief!
    pub fn issue_granary_relief(&mut self, units: u32) -> bool {
        if !self.venues.consume(
            SupplyVenueId::WatermillGranary,
            SupplyCommodity::RawGrain,
            units,
        ) {
            return false;
        }
        self.granary_relief_grain_issued = self
            .granary_relief_grain_issued
            .saturating_add(u64::from(units));
        true
    }

    /// Ingests physical cargo unloaded by an `open_road::SimTradeCoach` arriving at Qinghe/Suzhou
    /// strictly into its physical destination venue in `VenueStockLedger` (single-source mass
    /// conservation — coupled kitchens pull from venues via `supply_coupled_gastronomy`).
    pub fn ingest_coach_delivery(&mut self, commodity: SupplyCommodity, qty: u16) {
        if qty == 0 {
            return;
        }
        let dest = match commodity {
            SupplyCommodity::RawGrain
            | SupplyCommodity::MilledFlour
            | SupplyCommodity::BambooPaper => SupplyVenueId::WatermillGranary,
            SupplyCommodity::RawSilk
            | SupplyCommodity::WovenCloth
            | SupplyCommodity::WinterCloaks
            | SupplyCommodity::SummerGauze
            | SupplyCommodity::WorkTunics => SupplyVenueId::TextileWorkshop,
            SupplyCommodity::WildHerbs
            | SupplyCommodity::HealingElixirs
            | SupplyCommodity::TempleIncense => SupplyVenueId::ApothecaryHall,
            SupplyCommodity::FreshCarp
            | SupplyCommodity::CookedMeals
            | SupplyCommodity::TeaCakes
            | SupplyCommodity::AgedWine
            | SupplyCommodity::SpicesSalt => SupplyVenueId::TavernKitchen,
            SupplyCommodity::MugwortHerbs
            | SupplyCommodity::Soapberry
            | SupplyCommodity::CleanWater => SupplyVenueId::PublicBathhouse,
            SupplyCommodity::IronOre
            | SupplyCommodity::WroughtSteel
            | SupplyCommodity::ForgedBlades
            | SupplyCommodity::CeladonWare => SupplyVenueId::IronSmithy,
            SupplyCommodity::StationeryScrolls | SupplyCommodity::MusicalLutes => {
                SupplyVenueId::WaziTheater
            }
            SupplyCommodity::LampOil => SupplyVenueId::MarketStalls,
            SupplyCommodity::CharcoalFuel | SupplyCommodity::NightsoilCompost => {
                SupplyVenueId::CanalWharf
            }
        };
        self.venues.deposit(dest, commodity, u32::from(qty));
        self.venues.closed_loop_transfers = self.venues.closed_loop_transfers.saturating_add(1);
        self.coach_cargo_units_received = self
            .coach_cargo_units_received
            .saturating_add(u64::from(qty));
    }

    /// Wave-20 (`W20-4`): Demand-throttled road coach intake used by live `SimWorld::step`.
    /// Accepts cargo strictly up to actual Qinghe town deficit (`stock < 1.5× par`) with conserved
    /// inter-sector wholesale clearing (`Δcopper == 0`) so trade never floods local stocks!
    pub fn ingest_coach_delivery_balanced(&mut self, commodity: SupplyCommodity, qty: u16) -> u16 {
        if qty == 0 {
            return 0;
        }
        let cap = (commodity.target_par_units().saturating_mul(3) / 2).max(16);
        let cur = self.venues.total_commodity(commodity);
        let deficit = cap.saturating_sub(cur);
        let accepted = u32::from(qty).min(deficit) as u16;
        if accepted == 0 {
            return 0;
        }
        self.ingest_coach_delivery(commodity, accepted);
        let clearing = u32::from(accepted).saturating_mul(2);
        let _ = self.treasuries.transfer_between_sectors(
            commodity.owning_sector(),
            SectorKind::YamenGranary,
            clearing,
        );
        accepted
    }

    /// Ingests physical cargo unloaded by an `empire_transit::ImperialConvoy` docking on a corridor
    /// strictly into `VenueStockLedger[CanalWharf]` (plus `EmpireTradeSupplyState` &
    /// `OntologySupplyState` mirrors). Wharf cargo must be hauled by carriers before reaching
    /// kitchens (zero wharf-to-kitchen teleportation or double-counting).
    pub fn ingest_convoy_delivery(
        &mut self,
        macro_commodity: MacroCommodity,
        supply_commodity: SupplyCommodity,
        qty: u16,
        is_export: bool,
        trade: Option<&mut EmpireTradeSupplyState>,
        ontology: Option<&mut OntologySupplyState>,
    ) {
        if qty == 0 {
            return;
        }
        if !is_export {
            self.venues
                .deposit(SupplyVenueId::CanalWharf, supply_commodity, u32::from(qty));
            self.venues.closed_loop_transfers = self.venues.closed_loop_transfers.saturating_add(1);
            self.convoy_cargo_units_received = self
                .convoy_cargo_units_received
                .saturating_add(u64::from(qty));
            if let Some(ont) = ontology
                && let Some(raw_id) = supply_commodity.to_ontology_raw_id()
            {
                ont.mirror_live_sector_throughput(
                    &self.venues.sector_output_units,
                    &[(raw_id, qty)],
                );
            }
        }
        if let Some(tr) = trade {
            let _ = tr.receive_convoy_cargo(macro_commodity, qty, is_export);
        }
    }

    /// Wave-20 (`W20-4`): Demand-throttled imperial convoy dock settlement used by live `SimWorld::step`.
    /// Caps wharf imports strictly to actual Qinghe deficits (`total_commodity < 1.5× par` and
    /// `CanalWharf < par`), exports genuine wharf surpluses, and settles wholesale tariffs inside
    /// `SectorTreasuries` (`Δcopper == 0`), ending the `+8,722` free wharf deluge!
    pub fn ingest_convoy_delivery_balanced(
        &mut self,
        macro_commodity: MacroCommodity,
        supply_commodity: SupplyCommodity,
        qty: u16,
        is_export: bool,
        trade: Option<&mut EmpireTradeSupplyState>,
        ontology: Option<&mut OntologySupplyState>,
    ) -> u16 {
        if qty == 0 {
            return 0;
        }
        let par = supply_commodity.target_par_units().max(12);
        if is_export {
            let wharf_qty = self
                .venues
                .venue_qty(SupplyVenueId::CanalWharf, supply_commodity);
            let exportable = wharf_qty.saturating_sub(par / 2);
            let shipped = u32::from(qty).min(exportable) as u16;
            if shipped > 0 {
                let _ = self.venues.consume(
                    SupplyVenueId::CanalWharf,
                    supply_commodity,
                    u32::from(shipped),
                );
                let _ = self.treasuries.transfer_between_sectors(
                    SectorKind::YamenGranary,
                    supply_commodity.owning_sector(),
                    u32::from(shipped).saturating_mul(2),
                );
            }
            if let Some(tr) = trade {
                let _ = tr.receive_convoy_cargo(macro_commodity, shipped, true);
            }
            return shipped;
        }
        let town_cap = (par.saturating_mul(3) / 2).max(16);
        let town_deficit = town_cap.saturating_sub(self.venues.total_commodity(supply_commodity));
        let wharf_deficit = par.saturating_sub(
            self.venues
                .venue_qty(SupplyVenueId::CanalWharf, supply_commodity),
        );
        let accepted = u32::from(qty).min(town_deficit).min(wharf_deficit) as u16;
        if accepted == 0 {
            return 0;
        }
        self.ingest_convoy_delivery(
            macro_commodity,
            supply_commodity,
            accepted,
            false,
            trade,
            ontology,
        );
        let _ = self.treasuries.transfer_between_sectors(
            supply_commodity.owning_sector(),
            SectorKind::YamenGranary,
            u32::from(accepted).saturating_mul(2),
        );
        accepted
    }

    /// Mirrors live `SupplyChainState` venue inventories & sector outputs into `OntologySupplyState`
    /// and `SongSocietyState` so every UI panel and critic reads one consistent economy (without
    /// altering `SongSocietyState`'s conserved copper balance!).
    pub fn mirror_to_ontology_and_society(
        &self,
        ontology: &mut OntologySupplyState,
        society: &mut SongSocietyState,
    ) {
        ontology.mirror_live_sector_throughput(&self.venues.sector_output_units, &[]);
        society.mirror_live_supply_chain(
            self.venues.total_commodity(SupplyCommodity::RawGrain) as i32,
            self.venues.total_commodity(SupplyCommodity::MilledFlour) as i32,
            self.venues.total_commodity(SupplyCommodity::CookedMeals) as i32,
            self.venues.total_commodity(SupplyCommodity::FreshCarp) as i32,
            self.venues.total_commodity(SupplyCommodity::IronOre) as i32,
            self.venues.total_commodity(SupplyCommodity::CharcoalFuel) as i32,
            self.venues.total_commodity(SupplyCommodity::WroughtSteel) as i32,
            self.venues.total_commodity(SupplyCommodity::ForgedBlades) as i32,
            self.venues.total_commodity(SupplyCommodity::WildHerbs) as i32,
            self.venues.total_commodity(SupplyCommodity::HealingElixirs) as i32,
            self.venues.total_commodity(SupplyCommodity::RawSilk) as i32,
            self.venues.total_commodity(SupplyCommodity::WovenCloth) as i32,
            self.venues.total_commodity(SupplyCommodity::WinterCloaks) as i32,
            self.venues.closed_loop_transfers,
        );
    }

    /// Transfers physically delivered kitchen ingredients out of `VenueStockLedger` into a coupled
    /// `GastronomyState` (strictly conserving total units across `venues + gastronomy`).
    /// Wave-20 (`W20-4`): Gated strictly on `gastronomy.raw_stock[ing] < target_par` (`24`) AND
    /// preserving a working reserve (`>= 6` units) at each source venue so workshops never starve!
    pub fn supply_coupled_gastronomy(&mut self, gastronomy: &mut GastronomyState) -> u32 {
        const GASTRO_TARGET_PAR: u32 = 24;
        const SOURCE_RESERVE: u32 = 6;
        let mut units = 0u32;
        for &(venue, comm, ing, max_batch) in &[
            (
                SupplyVenueId::TavernKitchen,
                SupplyCommodity::MilledFlour,
                SongIngredientId::GuanzhongFlour,
                6u32,
            ),
            (
                SupplyVenueId::WatermillGranary,
                SupplyCommodity::RawGrain,
                SongIngredientId::TaihuRice,
                6u32,
            ),
            (
                SupplyVenueId::TavernKitchen,
                SupplyCommodity::FreshCarp,
                SongIngredientId::BianCarp,
                4u32,
            ),
            (
                SupplyVenueId::ApothecaryHall,
                SupplyCommodity::WildHerbs,
                SongIngredientId::PerillaLeaf,
                4u32,
            ),
        ] {
            let current_raw = u32::from(gastronomy.raw_stock[ing as usize]);
            let need = GASTRO_TARGET_PAR.saturating_sub(current_raw);
            if need == 0 {
                continue;
            }
            let avail = self.venues.venue_qty(venue, comm);
            let surplus = avail.saturating_sub(SOURCE_RESERVE);
            let move_qty = surplus.min(need).min(max_batch);
            if move_qty > 0 && self.venues.consume(venue, comm, move_qty) {
                let _ = gastronomy.deliver_raw_stock(ing, move_qty as u16, 9_650);
                units += move_qty;
            }
        }
        units
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.bytes(b"jianghu.w7.supply_chain.v1");
        self.treasuries.hash_into(h);
        self.venues.hash_into(h);
        self.jobs.hash_into(h);
        self.sanitation.hash_into(h);
        self.bathhouse.hash_into(h);
        self.pantries.hash_into(h);
        h.u64(self.theater_tickets_sold)
            .u64(self.clinic_elixirs_dispensed)
            .u64(self.winter_cloaks_sold)
            .u64(self.summer_gauze_sold)
            .u64(self.work_tunics_sold)
            .u64(self.shrine_incense_offered)
            .u64(self.household_skus_sold)
            .u64(self.granary_relief_grain_issued)
            .u64(self.convoy_cargo_units_received)
            .u64(self.coach_cargo_units_received);
        for &p in &self.price_bps {
            h.u32(u32::from(p));
        }
        for &w in &self.wage_bps {
            h.u32(u32::from(w));
        }
        h.u32(u32::from(self.last_ontology_supply_day));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        empire_transit::EmpireTransitNetwork, open_road::OpenRoadWorldState, weather::WeatherRegime,
    };
    use jianghu_core::{RngService, hash::StateHash};

    #[test]
    fn w7_seven_sector_treasuries_conserve_copper_bit_exact_across_all_loops() {
        let mut sc = SupplyChainState::new();
        let mut worker_purses = [200u32; 8];
        let total_before =
            sc.treasuries.total_copper() + worker_purses.iter().map(|&c| u64::from(c)).sum::<u64>();

        // Wages across all 7 sectors, retail sales with 2% tax, bathhouse fees, theater tickets,
        // clinic elixirs, winter cloaks, pantry shopping, weekly rent & inter-sector transfers.
        for (i, &sec) in SectorKind::ALL.iter().enumerate() {
            let paid = sc.treasuries.pay_wage(sec, &mut worker_purses[i], 35);
            assert_eq!(paid, 35);
        }
        assert!(
            sc.bathhouse
                .serve_bather(&mut worker_purses[0], &mut sc.treasuries)
        );
        assert!(sc.sell_theater_ticket(&mut worker_purses[1], 20));
        assert!(sc.dispense_clinic_elixir(&mut worker_purses[2], 45));
        assert!(sc.sell_winter_cloak(&mut worker_purses[3], 75));
        assert!(sc.pantries.buy_pantry_provisions(
            0,
            &mut worker_purses[4],
            &mut sc.venues,
            &mut sc.treasuries,
        ));
        assert!(
            sc.pantries
                .pay_weekly_rent(0, &mut worker_purses[5], &mut sc.treasuries, 50)
        );
        assert_eq!(
            sc.treasuries
                .transfer_between_sectors(SectorKind::Kitchen, SectorKind::Bathhouse, 120),
            120
        );

        let total_after =
            sc.treasuries.total_copper() + worker_purses.iter().map(|&c| u64::from(c)).sum::<u64>();
        assert_eq!(
            total_before, total_after,
            "total copper across all 7 treasuries + resident purses must be bit-exact conserved"
        );
        assert!(sc.treasuries.total_tax_collected_wen > 0);
        assert_eq!(sc.pantries.slots[0].rent_paid_count, 1);
    }

    #[test]
    fn w7_all_sector_bom_chains_enforce_mass_conservation_and_block_phantom_goods() {
        let mut sc = SupplyChainState::new();
        let mut worker = 0u32;

        // Clear every venue stock to 0 -> every BoM recipe must strictly refuse!
        sc.venues.stock = [[0; SUPPLY_COMMODITY_COUNT]; SUPPLY_VENUE_COUNT];
        let all_recipes = [
            SectorBomRecipe::MillGrainToFlour,
            SectorBomRecipe::CookFlourMeals,
            SectorBomRecipe::SteamCarpMeals,
            SectorBomRecipe::SmeltWroughtSteel,
            SectorBomRecipe::ForgeMartialBlade,
            SectorBomRecipe::BrewHealingElixir,
            SectorBomRecipe::WeaveSongCloth,
            SectorBomRecipe::TailorWinterCloak,
        ];
        for r in all_recipes {
            assert!(
                !sc.venues
                    .execute_bom_step(r, &mut sc.treasuries, &mut worker),
                "recipe {r:?} must refuse phantom crafting at 0 inputs"
            );
        }
        assert_eq!(sc.venues.bom_stockout_refusals, all_recipes.len() as u64);
        assert_eq!(worker, 0);

        // Seed exact inputs for all 4 chains and verify exact input deduction -> output creation!
        // 1. Grain -> Flour -> Meals
        sc.venues.deposit(
            SupplyVenueId::WatermillGranary,
            SupplyCommodity::RawGrain,
            2,
        );
        assert!(sc.venues.execute_bom_step(
            SectorBomRecipe::MillGrainToFlour,
            &mut sc.treasuries,
            &mut worker,
        ));
        assert_eq!(
            sc.venues
                .venue_qty(SupplyVenueId::WatermillGranary, SupplyCommodity::RawGrain),
            0
        );
        assert_eq!(
            sc.venues.venue_qty(
                SupplyVenueId::WatermillGranary,
                SupplyCommodity::MilledFlour
            ),
            2
        );
        assert_eq!(
            sc.venues.transfer(
                SupplyVenueId::WatermillGranary,
                SupplyVenueId::TavernKitchen,
                SupplyCommodity::MilledFlour,
                1,
            ),
            1
        );
        sc.venues.deposit(
            SupplyVenueId::TavernKitchen,
            SupplyCommodity::CharcoalFuel,
            1,
        );
        assert!(sc.venues.execute_bom_step(
            SectorBomRecipe::CookFlourMeals,
            &mut sc.treasuries,
            &mut worker,
        ));
        assert_eq!(
            sc.venues
                .venue_qty(SupplyVenueId::TavernKitchen, SupplyCommodity::CookedMeals),
            3
        );

        // 2. Ore + Charcoal -> Steel -> Blades
        sc.venues
            .deposit(SupplyVenueId::IronSmithy, SupplyCommodity::IronOre, 2);
        sc.venues
            .deposit(SupplyVenueId::IronSmithy, SupplyCommodity::CharcoalFuel, 2);
        assert!(sc.venues.execute_bom_step(
            SectorBomRecipe::SmeltWroughtSteel,
            &mut sc.treasuries,
            &mut worker,
        ));
        assert!(sc.venues.execute_bom_step(
            SectorBomRecipe::SmeltWroughtSteel,
            &mut sc.treasuries,
            &mut worker,
        ));
        assert!(sc.venues.execute_bom_step(
            SectorBomRecipe::ForgeMartialBlade,
            &mut sc.treasuries,
            &mut worker,
        ));
        assert_eq!(
            sc.venues
                .venue_qty(SupplyVenueId::IronSmithy, SupplyCommodity::ForgedBlades),
            1
        );
        assert_eq!(
            sc.venues
                .venue_qty(SupplyVenueId::IronSmithy, SupplyCommodity::WroughtSteel),
            0
        );

        // 3. Herbs + Water -> Elixirs
        sc.venues
            .deposit(SupplyVenueId::ApothecaryHall, SupplyCommodity::WildHerbs, 2);
        sc.venues.deposit(
            SupplyVenueId::ApothecaryHall,
            SupplyCommodity::CleanWater,
            1,
        );
        assert!(sc.venues.execute_bom_step(
            SectorBomRecipe::BrewHealingElixir,
            &mut sc.treasuries,
            &mut worker,
        ));
        assert_eq!(
            sc.venues.venue_qty(
                SupplyVenueId::ApothecaryHall,
                SupplyCommodity::HealingElixirs
            ),
            2
        );

        // 4. Silk -> Cloth -> Winter Cloaks
        sc.venues
            .deposit(SupplyVenueId::TextileWorkshop, SupplyCommodity::RawSilk, 2);
        assert!(sc.venues.execute_bom_step(
            SectorBomRecipe::WeaveSongCloth,
            &mut sc.treasuries,
            &mut worker,
        ));
        assert!(sc.venues.execute_bom_step(
            SectorBomRecipe::TailorWinterCloak,
            &mut sc.treasuries,
            &mut worker,
        ));
        assert_eq!(
            sc.venues.venue_qty(
                SupplyVenueId::TextileWorkshop,
                SupplyCommodity::WinterCloaks
            ),
            1
        );
        assert!(worker > 0);
    }

    #[test]
    fn w7_circular_sanitation_nightsoil_boosts_farm_grain_yield() {
        let mut sc = SupplyChainState::new();
        let baseline_yield = {
            let mut base_san = SanitationCycleLedger::new();
            let mut base_v = VenueStockLedger::new();
            base_san.harvest_grain_with_fertility(20, &mut base_v)
        };
        assert_eq!(baseline_yield, 20);

        // Strict stall occupancy privacy check
        assert!(sc.sanitation.try_reserve_stall(0));
        assert!(
            !sc.sanitation.try_reserve_stall(0),
            "occupied latrine stall must block second user"
        );
        sc.sanitation.complete_latrine_use(0, &mut sc.venues);
        for _ in 0..5 {
            assert!(sc.sanitation.try_reserve_stall(0));
            sc.sanitation.complete_latrine_use(0, &mut sc.venues);
        }
        assert!(sc.sanitation.latrine_waste_units >= 6);
        assert!(sc.sanitation.latrine_cleanliness_bps < 9_200);

        // Auto-generate nightsoil carrier order, test mid-transit cancel rollback (exact sync!),
        // then re-generate & complete pickup -> delivery.
        let waste_before = sc.sanitation.latrine_waste_units;
        let hauled_before = sc.sanitation.nightsoil_hauled_total;
        let clean_before = sc.sanitation.latrine_cleanliness_bps;
        let ledger_before = sc.venues.venue_qty(
            SupplyVenueId::LatrineSanitation,
            SupplyCommodity::NightsoilCompost,
        );
        assert_eq!(waste_before, ledger_before);

        let created_first = sc.jobs.auto_generate_replenishment_orders(
            110,
            &sc.venues,
            &sc.sanitation,
            &sc.bathhouse,
        );
        assert!(created_first >= 1);
        let cancel_oid = sc
            .jobs
            .claim_next_open(98, CarrierKind::SanitationCarrier)
            .expect("must post SanitationCarrier order for latrine waste");
        assert_eq!(
            sc.jobs
                .pickup_order(cancel_oid, 98, &mut sc.venues, &mut sc.sanitation),
            4
        );
        assert_eq!(sc.sanitation.latrine_waste_units, waste_before - 4);
        assert_eq!(sc.sanitation.nightsoil_hauled_total, hauled_before + 4);
        assert!(sc.sanitation.latrine_cleanliness_bps > clean_before);

        // Cancel mid-transit -> both VenueStockLedger and SanitationCycleLedger roll back bit-exact!
        assert_eq!(
            sc.jobs
                .cancel_and_return_cargo(cancel_oid, &mut sc.venues, &mut sc.sanitation),
            4
        );
        assert_eq!(sc.sanitation.latrine_waste_units, waste_before);
        assert_eq!(sc.sanitation.nightsoil_hauled_total, hauled_before);
        assert_eq!(sc.sanitation.latrine_cleanliness_bps, clean_before);
        assert_eq!(
            sc.venues.venue_qty(
                SupplyVenueId::LatrineSanitation,
                SupplyCommodity::NightsoilCompost,
            ),
            ledger_before
        );

        // Dual guard stays synchronized, so auto-generation immediately re-posts the nightsoil haul!
        let created = sc.jobs.auto_generate_replenishment_orders(
            120,
            &sc.venues,
            &sc.sanitation,
            &sc.bathhouse,
        );
        assert!(created >= 1);
        let oid = sc
            .jobs
            .claim_next_open(99, CarrierKind::SanitationCarrier)
            .expect("must re-post SanitationCarrier order after rollback");
        let picked = sc
            .jobs
            .pickup_order(oid, 99, &mut sc.venues, &mut sc.sanitation);
        assert_eq!(picked, 4);
        let mut carrier_purse = 0u32;
        let delivered = sc.jobs.deliver_order(
            oid,
            99,
            &mut sc.venues,
            &mut sc.sanitation,
            &mut sc.bathhouse,
            &mut sc.treasuries,
            &mut carrier_purse,
        );
        assert_eq!(delivered, 4);
        assert!(carrier_purse > 0);
        assert!(sc.sanitation.farm_fertility_bps > 10_000);
        assert_eq!(sc.sanitation.compost_delivered_total, 4);

        let fertilized_yield = sc
            .sanitation
            .harvest_grain_with_fertility(20, &mut sc.venues);
        assert!(
            fertilized_yield > baseline_yield,
            "nightsoil compost delivery must increase grain harvest yield ({fertilized_yield} > {baseline_yield})"
        );
    }

    #[test]
    fn w7_bathhouse_depletes_refuses_restocks_and_pantry_blocks_ex_nihilo_suppers() {
        let mut sc = SupplyChainState::new();
        let mut purse = 1_000u32;
        let copper_start = sc.treasuries.total_copper() + u64::from(purse);

        // Drain bathhouse resources completely via real bathers
        let mut served = 0u32;
        while sc.bathhouse.serve_bather(&mut purse, &mut sc.treasuries) {
            served += 1;
            assert!(served <= 20);
        }
        assert_eq!(served, 10);
        assert_eq!(sc.bathhouse.charcoal_units, 0);
        assert_eq!(sc.bathhouse.water_units, 0);
        assert_eq!(sc.bathhouse.soapberry_units, 0);
        assert!(!sc.bathhouse.serve_bather(&mut purse, &mut sc.treasuries));
        assert!(sc.bathhouse.stockout_refusals >= 1);

        // Restock from venue stock -> bathhouse resumes service cleanly!
        let pulled = sc.bathhouse.restock_from_venue_ledger(&mut sc.venues);
        assert!(pulled >= 10);
        assert!(sc.bathhouse.serve_bather(&mut purse, &mut sc.treasuries));

        // Drain household 0 pantry -> must refuse ex-nihilo HouseholdSupper until market purchase!
        sc.pantries.slots[0].grain_units = 0;
        sc.pantries.slots[0].fuel_units = 0;
        assert!(!sc.pantries.consume_household_supper(0));
        assert_eq!(sc.pantries.total_pantry_stockouts, 1);
        assert!(sc.pantries.buy_pantry_provisions(
            0,
            &mut purse,
            &mut sc.venues,
            &mut sc.treasuries,
        ));
        assert!(sc.pantries.consume_household_supper(0));
        assert_eq!(sc.pantries.slots[0].suppers_cooked, 1);

        assert_eq!(
            sc.treasuries.total_copper() + u64::from(purse),
            copper_start,
            "bathhouse + pantry spending must conserve copper bit-exact"
        );
    }

    #[test]
    fn w7_logistics_job_board_conserves_physical_stock_on_delivery_and_cancellation() {
        let mut sc = SupplyChainState::new();
        let grain_before = sc.venues.total_commodity(SupplyCommodity::RawGrain);
        let oid = sc
            .jobs
            .create_order(
                SupplyVenueId::WestGrainField,
                SupplyVenueId::WatermillGranary,
                SupplyCommodity::RawGrain,
                8,
                CarrierKind::FootPorter,
                16,
                10,
            )
            .expect("create order");
        assert!(sc.jobs.claim_order(oid, 7, CarrierKind::FootPorter));
        assert_eq!(
            sc.jobs
                .pickup_order(oid, 7, &mut sc.venues, &mut sc.sanitation),
            8
        );
        // While in transit, venue stock + in_transit == exact initial total!
        assert_eq!(
            sc.venues.total_commodity(SupplyCommodity::RawGrain)
                + sc.jobs.in_transit_commodity(SupplyCommodity::RawGrain),
            grain_before
        );

        // Cancel mid-transit -> lossless cargo return back to origin!
        assert_eq!(
            sc.jobs
                .cancel_and_return_cargo(oid, &mut sc.venues, &mut sc.sanitation),
            8
        );
        assert_eq!(
            sc.venues.total_commodity(SupplyCommodity::RawGrain),
            grain_before
        );
        assert_eq!(sc.jobs.in_transit_commodity(SupplyCommodity::RawGrain), 0);

        // Re-order and deliver end-to-end
        let oid2 = sc
            .jobs
            .create_order(
                SupplyVenueId::WestGrainField,
                SupplyVenueId::WatermillGranary,
                SupplyCommodity::RawGrain,
                8,
                CarrierKind::FootPorter,
                16,
                20,
            )
            .expect("create second order");
        assert!(sc.jobs.claim_order(oid2, 7, CarrierKind::FootPorter));
        assert_eq!(
            sc.jobs
                .pickup_order(oid2, 7, &mut sc.venues, &mut sc.sanitation),
            8
        );
        let mut porter_wen = 0u32;
        assert_eq!(
            sc.jobs.deliver_order(
                oid2,
                7,
                &mut sc.venues,
                &mut sc.sanitation,
                &mut sc.bathhouse,
                &mut sc.treasuries,
                &mut porter_wen,
            ),
            8
        );
        assert_eq!(
            sc.venues.total_commodity(SupplyCommodity::RawGrain),
            grain_before
        );
        assert_eq!(porter_wen, 16);
        assert_eq!(sc.jobs.total_orders_delivered, 1);
        assert_eq!(sc.jobs.total_units_hauled, 8);
    }

    #[test]
    fn w7_unification_bridges_gastronomy_ontology_society_trade_coaches_and_convoys_deterministically()
     {
        let run = || {
            let mut sc = SupplyChainState::new();
            let mut gastro = GastronomyState::new();
            gastro.supply_chain_coupled = true;
            gastro.raw_stock.fill(0);
            let mut rng = RngService::new(7_115);

            // CharcoalFuel must NEVER map onto WinterCellarIce!
            assert_eq!(
                SupplyCommodity::CharcoalFuel.to_gastronomy_ingredient(),
                None
            );
            let ice_before = gastro.ice_cellar_blocks;

            // Coupled gastronomy does NOT conjure raw stock ex nihilo on shichen 0!
            gastro.step_shichen_supply_chain(0, 1, &mut rng);
            assert_eq!(
                gastro.total_raw_units(),
                0,
                "supply_chain_coupled gastronomy must not conjure raw ingredients ex nihilo"
            );

            // Real delivery from SupplyChainState transfers stock without duplication!
            let venues_food_before = sc.venues.total_commodity(SupplyCommodity::MilledFlour)
                + sc.venues.total_commodity(SupplyCommodity::RawGrain)
                + sc.venues.total_commodity(SupplyCommodity::FreshCarp)
                + sc.venues.total_commodity(SupplyCommodity::WildHerbs);
            let moved = sc.supply_coupled_gastronomy(&mut gastro);
            assert!(moved > 0);
            assert_eq!(gastro.total_raw_units(), moved);
            assert!(
                gastro.raw_stock[SongIngredientId::PerillaLeaf as usize] > 0,
                "supply_coupled_gastronomy must transfer WildHerbs -> PerillaLeaf"
            );
            let venues_food_after = sc.venues.total_commodity(SupplyCommodity::MilledFlour)
                + sc.venues.total_commodity(SupplyCommodity::RawGrain)
                + sc.venues.total_commodity(SupplyCommodity::FreshCarp)
                + sc.venues.total_commodity(SupplyCommodity::WildHerbs);
            assert_eq!(
                venues_food_after + moved,
                venues_food_before,
                "supply_coupled_gastronomy must conserve units strictly between venues and gastronomy"
            );

            // Drive OpenRoad coaches until >= 1 physical village->town cargo delivery occurs
            let mut road = OpenRoadWorldState::new();
            let mut coach_deliveries = 0usize;
            let gastro_before_coaches = gastro.total_raw_units();
            for t in 1..=900u64 {
                let _ = road.step_with_velocity(t, 0, 0, 0, 0, false, false, false);
                for (_cid, comm, qty) in road.drain_coach_deliveries() {
                    let before = sc.venues.total_commodity(comm);
                    sc.ingest_coach_delivery(comm, qty);
                    assert_eq!(
                        sc.venues.total_commodity(comm),
                        before + u32::from(qty),
                        "coach delivery must add exact qty to VenueStockLedger"
                    );
                    coach_deliveries += 1;
                }
            }
            assert!(
                coach_deliveries >= 1,
                "SimTradeCoach must unload real cargo into SupplyChainState"
            );
            assert!(sc.coach_cargo_units_received > 0);
            assert_eq!(
                gastro.total_raw_units(),
                gastro_before_coaches,
                "coach deliveries must NOT double-count directly into GastronomyState"
            );

            // Drive EmpireTransitNetwork convoys until >= 1 physical corridor cargo delivery occurs
            let mut transit = EmpireTransitNetwork::new();
            let mut trade = EmpireTradeSupplyState::new();
            let mut ontology = OntologySupplyState::new();
            let mut convoy_deliveries = 0usize;
            let gastro_before_convoys = gastro.total_raw_units();
            for _ in 0..900 {
                transit.step_tick(WeatherRegime::ClearSunlit);
                for (_id, _reg, mc, comm, qty, is_exp) in transit.drain_cargo_deliveries() {
                    let wharf_before = sc.venues.venue_qty(SupplyVenueId::CanalWharf, comm);
                    sc.ingest_convoy_delivery(
                        mc,
                        comm,
                        qty,
                        is_exp,
                        Some(&mut trade),
                        Some(&mut ontology),
                    );
                    if !is_exp {
                        assert_eq!(
                            sc.venues.venue_qty(SupplyVenueId::CanalWharf, comm),
                            wharf_before + u32::from(qty),
                            "import convoy must land strictly at CanalWharf"
                        );
                    }
                    convoy_deliveries += 1;
                }
            }
            assert!(
                convoy_deliveries >= 1,
                "ImperialConvoy must unload real cargo into Trade/Ontology/SupplyChain"
            );
            assert_eq!(
                gastro.total_raw_units(),
                gastro_before_convoys,
                "CanalWharf convoy cargo must NOT teleport into GastronomyState before porter haul"
            );
            assert_eq!(
                gastro.ice_cellar_blocks, ice_before,
                "charcoal/supply deliveries must never increment WinterCellarIce blocks"
            );
            assert_eq!(
                ontology.total_bullwhip_overshoots, 0,
                "live throughput mirroring must never induce bullwhip overshoots"
            );

            // Mirror live inventories into SongSocietyState while keeping society copper bit-exact!
            let mut society = SongSocietyState::new();
            let soc_copper = society.total_copper();
            sc.mirror_to_ontology_and_society(&mut ontology, &mut society);
            assert_eq!(society.total_copper(), soc_copper);
            assert_eq!(
                society.ledger.raw_grain,
                sc.venues.total_commodity(SupplyCommodity::RawGrain) as i32
            );

            let mut h = StateHash::builder();
            sc.hash_into(&mut h);
            h.finish()
        };
        assert_eq!(
            run(),
            run(),
            "unified Wave-7 supply chain must be 100% bit-exact deterministic"
        );
    }

    #[test]
    fn w9_all_28_commodities_and_16_bom_recipes_conserve_mass_copper_and_map_ontology() {
        use jianghu_core::ontology::{
            FINISHED_SUPPLY_COUNT, RAW_MATERIAL_COUNT, finished_supply_by_id,
        };

        assert_eq!(SUPPLY_COMMODITY_COUNT, 28);
        assert_eq!(SECTOR_BOM_RECIPE_COUNT, 16);
        assert_eq!(HOUSEHOLD_PANTRY_COUNT, 10);

        // Verify all 28 commodities have valid indices, prices, names, and 1:1 ontology mappings.
        for (idx, &comm) in SupplyCommodity::ALL.iter().enumerate() {
            assert_eq!(comm as usize, idx);
            assert!(!comm.name_zh().is_empty());
            assert!(comm.base_unit_price_wen() > 0);
            if let Some(raw_id) = comm.to_ontology_raw_id() {
                assert!(
                    usize::from(raw_id) < RAW_MATERIAL_COUNT,
                    "commodity {comm:?} raw_id {raw_id} out of bounds"
                );
            }
            if idx >= 16 {
                let fin_id = comm
                    .to_ontology_finished_id()
                    .expect("all 12 Wave-9 commodities must map 1:1 to a finished ontology SKU");
                assert!(usize::from(fin_id) < FINISHED_SUPPLY_COUNT);
                assert!(finished_supply_by_id(fin_id).is_some());
            } else if let Some(fin_id) = comm.to_ontology_finished_id() {
                assert!(usize::from(fin_id) < FINISHED_SUPPLY_COUNT);
            }
        }

        // Verify all 16 BoM recipes cover ALL 7 sectors, block phantom crafting at 0 inputs,
        // and strictly conserve mass + copper when exact inputs are seeded!
        let mut sc = SupplyChainState::new();
        let mut worker_purse = 0u32;
        let copper_before = sc.treasuries.total_copper() + u64::from(worker_purse);
        sc.venues.stock = [[0; SUPPLY_COMMODITY_COUNT]; SUPPLY_VENUE_COUNT];

        let mut sectors_mask = 0u8;
        for (idx, &recipe) in SectorBomRecipe::ALL.iter().enumerate() {
            assert_eq!(recipe as usize, idx);
            assert!(!recipe.name_zh().is_empty());
            sectors_mask |= 1u8 << (recipe.sector() as u8);
            assert!(
                !sc.venues
                    .execute_bom_step(recipe, &mut sc.treasuries, &mut worker_purse),
                "recipe {recipe:?} must strictly refuse phantom goods at 0 stock"
            );
        }
        assert_eq!(
            sectors_mask, 0b0111_1111,
            "all 7 SectorKinds must have at least one active BoM recipe"
        );
        assert_eq!(
            sc.venues.bom_stockout_refusals,
            SECTOR_BOM_RECIPE_COUNT as u64
        );
        assert_eq!(worker_purse, 0);

        for &recipe in &SectorBomRecipe::ALL {
            let venue = recipe.venue();
            let mut before_inputs = [0u32; 4];
            for (slot, &(inp, need)) in recipe.inputs().iter().enumerate() {
                before_inputs[slot] = sc.venues.venue_qty(venue, inp);
                sc.venues.deposit(venue, inp, need);
            }
            let (out_comm, out_qty) = recipe.output();
            let out_before = sc.venues.venue_qty(venue, out_comm);
            assert!(
                sc.venues
                    .execute_bom_step(recipe, &mut sc.treasuries, &mut worker_purse),
                "recipe {recipe:?} must succeed with exact seeded inputs"
            );
            for (slot, &(inp, _)) in recipe.inputs().iter().enumerate() {
                assert_eq!(
                    sc.venues.venue_qty(venue, inp),
                    before_inputs[slot],
                    "recipe {recipe:?} must deduct exact input {inp:?}"
                );
            }
            assert_eq!(
                sc.venues.venue_qty(venue, out_comm),
                out_before + out_qty,
                "recipe {recipe:?} must emit exact output {out_comm:?}"
            );
        }
        assert_eq!(
            sc.venues.bom_crafts_completed,
            SECTOR_BOM_RECIPE_COUNT as u64
        );
        assert_eq!(
            sc.treasuries.total_copper() + u64::from(worker_purse),
            copper_before,
            "all 16 BoM wages must conserve copper bit-for-bit"
        );
    }

    #[test]
    fn w9_herbal_bath_bamboo_paper_household_essentials_and_retail_skus_conserve_copper() {
        let mut sc = SupplyChainState::new();
        let mut purse = 2_000u32;
        let copper_start = sc.treasuries.total_copper() + u64::from(purse);

        // 1. Mugwort herbal bath upgrade + fallback when herbs run out + restock from venue
        assert_eq!(sc.bathhouse.mugwort_herb_units, 6);
        let (served, used_herbs) = sc
            .bathhouse
            .serve_bather_with_herbs(&mut purse, &mut sc.treasuries);
        assert!(served && used_herbs);
        assert_eq!(sc.bathhouse.mugwort_herb_units, 5);
        assert_eq!(sc.bathhouse.herbal_baths_served_total, 1);

        // Deplete herbs to 0 -> regular bath still succeeds without herbs!
        sc.bathhouse.mugwort_herb_units = 0;
        let (served2, used_herbs2) = sc
            .bathhouse
            .serve_bather_with_herbs(&mut purse, &mut sc.treasuries);
        assert!(served2 && !used_herbs2);
        let pulled = sc.bathhouse.restock_from_venue_ledger(&mut sc.venues);
        assert!(pulled > 0);
        assert!(
            sc.bathhouse.mugwort_herb_units > 0,
            "restock_from_venue_ledger must replenish MugwortHerbs from PublicBathhouse"
        );

        // 2. BambooPaper optional cleanliness bonus in SanitationCycleLedger
        let mut san_with_paper = SanitationCycleLedger::new();
        let mut san_no_paper = SanitationCycleLedger::new();
        let mut venues_a = VenueStockLedger::new();
        let mut venues_b = VenueStockLedger::new();
        san_no_paper.bamboo_paper_units = 0;
        venues_b.stock[SupplyVenueId::LatrineSanitation as usize]
            [SupplyCommodity::BambooPaper as usize] = 0;
        san_with_paper.complete_latrine_use(0, &mut venues_a);
        san_no_paper.complete_latrine_use(0, &mut venues_b);
        assert_eq!(san_with_paper.paper_assisted_uses_total, 1);
        assert_eq!(san_no_paper.paper_assisted_uses_total, 0);
        assert_eq!(
            san_with_paper.latrine_cleanliness_bps,
            san_no_paper.latrine_cleanliness_bps + BAMBOO_PAPER_CLEANLINESS_BONUS_BPS,
            "BambooPaper must grant exact +450 bps cleanliness bonus at equal latrine waste"
        );

        // 3. HouseholdPantryLedger (10 slots incl. slots 8 & 9): lamp oil & incense consumption + market buy
        for hh in [0usize, 8, 9] {
            sc.pantries.slots[hh].lamp_oil_units = 0;
            sc.pantries.slots[hh].incense_units = 0;
            assert!(!sc.pantries.consume_lamp_oil(hh));
            assert!(!sc.pantries.consume_incense(hh));
            let oil_before = sc
                .venues
                .venue_qty(SupplyVenueId::MarketStalls, SupplyCommodity::LampOil);
            let inc_before = sc
                .venues
                .venue_qty(SupplyVenueId::MarketStalls, SupplyCommodity::TempleIncense);
            assert!(sc.pantries.buy_household_essentials(
                hh,
                &mut purse,
                &mut sc.venues,
                &mut sc.treasuries,
            ));
            assert_eq!(
                sc.venues
                    .venue_qty(SupplyVenueId::MarketStalls, SupplyCommodity::LampOil),
                oil_before - 1
            );
            assert_eq!(
                sc.venues
                    .venue_qty(SupplyVenueId::MarketStalls, SupplyCommodity::TempleIncense),
                inc_before - 1
            );
            assert!(sc.pantries.consume_lamp_oil(hh));
            assert!(sc.pantries.consume_incense(hh));
        }
        assert_eq!(sc.pantries.total_lamp_oil_consumed, 3);
        assert_eq!(sc.pantries.total_incense_burned, 3);

        // 4. Conserved retail sales for SummerGauze, WorkTunics, ShrineIncense & generic SKU sale
        assert!(sc.sell_summer_gauze(&mut purse, 64));
        assert!(sc.sell_work_tunic(&mut purse, 36));
        assert!(sc.offer_shrine_incense(&mut purse, 16));
        assert!(sc.sell_venue_commodity(
            SupplyVenueId::MarketStalls,
            SupplyCommodity::CeladonWare,
            &mut purse,
            68,
        ));
        assert_eq!(sc.summer_gauze_sold, 1);
        assert_eq!(sc.work_tunics_sold, 1);
        assert_eq!(sc.shrine_incense_offered, 1);
        assert_eq!(sc.household_skus_sold, 1);

        assert_eq!(
            sc.treasuries.total_copper() + u64::from(purse),
            copper_start,
            "all Wave-9 bath/household/retail purchases must conserve copper bit-for-bit"
        );
    }

    #[test]
    fn w9_sim_sku_modules_have_zero_float_sqrt_and_zero_prod_hashmap() {
        let files: &[(&str, &str)] = &[
            ("supply_chain.rs", include_str!("supply_chain.rs")),
            ("gastronomy.rs", include_str!("gastronomy.rs")),
            ("ontology_supply.rs", include_str!("ontology_supply.rs")),
            ("trade_supply.rs", include_str!("trade_supply.rs")),
            ("open_road.rs", include_str!("open_road.rs")),
            ("empire_transit.rs", include_str!("empire_transit.rs")),
        ];
        for &(name, src) in files {
            let prod = src.split("#[cfg(test)]").next().unwrap_or(src);
            for (idx, line) in prod.lines().enumerate() {
                let code = line.split("//").next().unwrap_or("");
                assert!(
                    !code.contains(".sqrt(") && !code.contains("::sqrt("),
                    "{name}:{} must not call float sqrt",
                    idx + 1
                );
                assert!(
                    !code.contains("HashMap") && !code.contains("HashSet"),
                    "{name}:{} must not use non-deterministic HashMap/HashSet in production code",
                    idx + 1
                );
            }
        }
    }
}
