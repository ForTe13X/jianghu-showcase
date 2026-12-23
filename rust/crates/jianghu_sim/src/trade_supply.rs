//! M39 Realistic Northern Song Macro+Micro Supply Chain & Import/Export Trade Dynamics (`市舶司 · 丝路 · 漕运`).
//!
//! Connects our `67,108,864+` (`1B+` engraved) compositional `ItemDna` equipment space and `36`-creation
//! `GastronomyState` to a rational, conservation-enforcing Northern Song supply chain:
//! - **Local Production**: Qinghe/Bianjing domestic grain, wheat, carp, pork, hemp, wrought iron,
//!   charcoal, winter river ice (`冰窖冬冰`), bamboo, and apothecary herbs.
//! - **Rational Import / Export Corridors** (historically grounded Northern Song external trade
//!   for non-local commodities — eliminating illogical local fabrication of Khotan jade, Silk-Road
//!   pepper, Arabian frankincense, Xixia cold-forged steel, or Fujian dragon-phoenix tea!):
//!   1. `泉州/明州市舶司` (Maritime Silk Road Port): Imports Southeast Asian spices, agarwood,
//!      pearls; **Exports** Song porcelain (`五大名窑`), *Song Jin* silk brocade, copperware.
//!   2. `河西走廊·茶马丝路` (Overland Hexi Corridor): Imports Khotan sheep-fat jade, Xixia cold-forged
//!      steel, meteoric iron, steppe mutton, almonds; **Exports** Fujian tea cakes (`茶马互市`), silk, books.
//!   3. `江南大运河漕运` (Grand Canal Barge Fleet): Transports Taihu rice, Yangcheng river crabs,
//!      Dongting oranges, Suzhou brocade, Huai salt, Longquan steel north to Qinghe/Bianjing.
//!   4. `燕云北境矿林道` (Northern Frontier Mines & Ice): Delivers iron ore, pine charcoal, furs,
//!      chestnuts, and winter river ice blocks.
//! - **Dynamic Price Elasticity & Trade Balance**:
//!   - Each commodity tracks real inventory, target par stock, and dynamic price multiplier
//!     (`6500..=21000` bps = `0.65×..2.10×`) computed deterministically from scarcity/surplus.
//!   - Every `ItemDna` resolves its exact `SupplyChainTrace` (`原料来源 → 干线输运 → 精炼作坊 → 匠坊成器`)
//!     and real-time market valuation!

use jianghu_core::{ItemDna, MaterialDomain, hash::StateHasher};

pub const TRADE_CORRIDOR_COUNT: usize = 4;
pub const COMMODITY_COUNT: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TradeCorridor {
    MaritimeShibosi = 0,  // 泉州/明州市舶司 (海路进出口)
    HexiSilkRoad = 1,     // 河西走廊·茶马丝路 (西域进出口)
    GrandCanalBarge = 2,  // 江南大运河漕运 (南北转运)
    NorthernFrontier = 3, // 燕云北境矿林道 (矿炭冰畜)
}

impl TradeCorridor {
    pub const ALL: [Self; TRADE_CORRIDOR_COUNT] = [
        Self::MaritimeShibosi,
        Self::HexiSilkRoad,
        Self::GrandCanalBarge,
        Self::NorthernFrontier,
    ];

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::MaritimeShibosi => "明州市舶司·海舶",
            Self::HexiSilkRoad => "河西走廊·茶马商队",
            Self::GrandCanalBarge => "江南大运河·漕船",
            Self::NorthernFrontier => "燕云北境·矿炭驿道",
        }
    }

    pub const fn exports_zh(self) -> &'static str {
        match self {
            Self::MaritimeShibosi => "出口：汝定名瓷·宋锦绫罗",
            Self::HexiSilkRoad => "出口：建溪团茶·丝绸雕版",
            Self::GrandCanalBarge => "回运：关中麦粉·北地皮货",
            Self::NorthernFrontier => "回运：汴京铁器·淮盐布匹",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MacroCommodity {
    RefinedSteel = 0,      // 龙泉/灌钢百炼精钢 (Canal/Local)
    XixiaColdIron = 1,     // 西夏冷锻寒铁/陨铁 (Hexi Import)
    SuzhouSongJin = 2,     // 苏州宋锦/湖州素绫 (Canal Import)
    TianshanIceSilk = 3,   // 天山冰蚕丝 (Hexi Import)
    KhotanJade = 4,        // 和田羊脂玉 (Hexi Import)
    ImperialPorcelain = 5, // 五大名窑青白瓷 (Local/Canal -> Maritime Export!)
    SilkRoadSpices = 6,    // 西域胡椒/沉香香料 (Maritime/Hexi Import)
    FujianTeaCakes = 7,    // 建溪龙团茶饼 (Canal -> Hexi Tea-Horse Export!)
    SteppeMuttonHide = 8,  // 塞外绵羊与熟革 (Hexi/North Import)
    HuaiSaltGrain = 9,     // 淮盐与太湖粳米 (Canal Import)
    RiverCrabFish = 10,    // 阳澄河蟹与青鲤 (Canal/Local)
    WinterIceTimber = 11,  // 冰窖冬冰与炭木 (North/Local)
}

impl MacroCommodity {
    pub const ALL: [Self; COMMODITY_COUNT] = [
        Self::RefinedSteel,
        Self::XixiaColdIron,
        Self::SuzhouSongJin,
        Self::TianshanIceSilk,
        Self::KhotanJade,
        Self::ImperialPorcelain,
        Self::SilkRoadSpices,
        Self::FujianTeaCakes,
        Self::SteppeMuttonHide,
        Self::HuaiSaltGrain,
        Self::RiverCrabFish,
        Self::WinterIceTimber,
    ];

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::RefinedSteel => "百炼灌钢",
            Self::XixiaColdIron => "西夏寒铁",
            Self::SuzhouSongJin => "苏州宋锦",
            Self::TianshanIceSilk => "冰蚕灵丝",
            Self::KhotanJade => "和田玉料",
            Self::ImperialPorcelain => "名窑瓷器",
            Self::SilkRoadSpices => "番舶香料",
            Self::FujianTeaCakes => "建溪团茶",
            Self::SteppeMuttonHide => "塞外羊革",
            Self::HuaiSaltGrain => "淮盐漕粮",
            Self::RiverCrabFish => "河蟹鲜鲤",
            Self::WinterIceTimber => "冬冰松炭",
        }
    }

    pub const fn corridor(self) -> TradeCorridor {
        match self {
            Self::SilkRoadSpices => TradeCorridor::MaritimeShibosi,
            Self::XixiaColdIron | Self::TianshanIceSilk | Self::KhotanJade => {
                TradeCorridor::HexiSilkRoad
            }
            Self::RefinedSteel
            | Self::SuzhouSongJin
            | Self::ImperialPorcelain
            | Self::FujianTeaCakes
            | Self::HuaiSaltGrain
            | Self::RiverCrabFish => TradeCorridor::GrandCanalBarge,
            Self::SteppeMuttonHide | Self::WinterIceTimber => TradeCorridor::NorthernFrontier,
        }
    }

    pub const fn is_import_goods(self) -> bool {
        matches!(
            self,
            Self::XixiaColdIron
                | Self::TianshanIceSilk
                | Self::KhotanJade
                | Self::SilkRoadSpices
                | Self::SteppeMuttonHide
        )
    }

    pub const fn base_price_wen(self) -> u32 {
        match self {
            Self::RefinedSteel => 46,
            Self::XixiaColdIron => 128,
            Self::SuzhouSongJin => 68,
            Self::TianshanIceSilk => 156,
            Self::KhotanJade => 164,
            Self::ImperialPorcelain => 74,
            Self::SilkRoadSpices => 82,
            Self::FujianTeaCakes => 78,
            Self::SteppeMuttonHide => 42,
            Self::HuaiSaltGrain => 18,
            Self::RiverCrabFish => 34,
            Self::WinterIceTimber => 22,
        }
    }
}

/// Complete traceable supply-chain provenance for ANY of our `67,108,864+` `ItemDna` items!
#[derive(Clone, Debug)]
pub struct ItemSupplyChainTrace {
    pub commodity: MacroCommodity,
    pub corridor: TradeCorridor,
    pub imported: bool,
    pub dynamic_material_price_wen: u32,
    pub price_index_bps: u16,
    pub chain_summary_zh: String,
}

#[derive(Clone, Debug)]
pub struct CorridorShipmentState {
    pub corridor: TradeCorridor,
    pub cycle_shichen: u8,
    pub countdown_shichen: u8,
    pub shipments_completed: u32,
    pub last_manifest_zh: &'static str,
}

/// Rational macro+micro Northern Song economic & import/export supply-chain engine.
#[derive(Clone, Debug)]
pub struct EmpireTradeSupplyState {
    pub stock: [u16; COMMODITY_COUNT],
    pub target_par: [u16; COMMODITY_COUNT],
    /// Dynamic market price index (`10_000` bps = `1.00×` par, bounded `6_500..=21_000`).
    pub price_bps: [u16; COMMODITY_COUNT],
    pub corridors: [CorridorShipmentState; TRADE_CORRIDOR_COUNT],
    pub import_value_wen: u64,
    pub export_value_wen: u64,
    /// Northern Song commercial tax (`商税`: 2% transit `过税` + 3% shop `住税`) treasury!
    pub commercial_tax_treasury_wen: u64,
    pub total_items_supplied: u64,
    pub last_trade_headline_zh: String,
}

impl Default for EmpireTradeSupplyState {
    fn default() -> Self {
        Self::new()
    }
}

impl EmpireTradeSupplyState {
    pub fn new() -> Self {
        let target_par = [60, 26, 48, 22, 24, 52, 34, 44, 46, 90, 56, 72];
        let stock = [58, 22, 50, 19, 21, 64, 30, 52, 44, 88, 54, 70];
        let mut s = Self {
            stock,
            target_par,
            price_bps: [10_000; COMMODITY_COUNT],
            corridors: [
                CorridorShipmentState {
                    corridor: TradeCorridor::MaritimeShibosi,
                    cycle_shichen: 4,
                    countdown_shichen: 2,
                    shipments_completed: 3,
                    last_manifest_zh: "明州市舶司海舶抵岸：番舶胡椒沉香入库，宋瓷宋锦出海",
                },
                CorridorShipmentState {
                    corridor: TradeCorridor::HexiSilkRoad,
                    cycle_shichen: 5,
                    countdown_shichen: 3,
                    shipments_completed: 2,
                    last_manifest_zh: "河西茶马商队交割：和田玉与西夏寒铁入坊，建溪团茶西出",
                },
                CorridorShipmentState {
                    corridor: TradeCorridor::GrandCanalBarge,
                    cycle_shichen: 2,
                    countdown_shichen: 1,
                    shipments_completed: 8,
                    last_manifest_zh: "江南漕船过清河闸：太湖粳米·阳澄蟹·苏州宋锦满仓",
                },
                CorridorShipmentState {
                    corridor: TradeCorridor::NorthernFrontier,
                    cycle_shichen: 3,
                    countdown_shichen: 2,
                    shipments_completed: 5,
                    last_manifest_zh: "燕云矿炭冰车入北关：冬冰松炭与塞外羊革补给酒楼匠坊",
                },
            ],
            import_value_wen: 12_400,
            export_value_wen: 14_850,
            commercial_tax_treasury_wen: 1_260,
            total_items_supplied: 96,
            last_trade_headline_zh: "汴京市舶与茶马顺差 +2,450文 · 百炼钢/宋锦/香料价稳".to_owned(),
        };
        s.recompute_price_elasticity();
        s
    }

    /// Maps any of the `67,108,864+` `ItemDna` items onto its true physical raw-material commodity!
    #[inline]
    pub fn commodity_for_dna(dna: ItemDna) -> MacroCommodity {
        let exotic = dna.material() >= 5;
        match dna.domain() {
            MaterialDomain::BladeSteel | MaterialDomain::LamellarArmor => {
                if exotic {
                    MacroCommodity::XixiaColdIron
                } else {
                    MacroCommodity::RefinedSteel
                }
            }
            MaterialDomain::SongTextile => {
                if exotic {
                    MacroCommodity::TianshanIceSilk
                } else {
                    MacroCommodity::SuzhouSongJin
                }
            }
            MaterialDomain::LeatherFootwear => MacroCommodity::SteppeMuttonHide,
            MaterialDomain::JadePorcelain => {
                if exotic {
                    MacroCommodity::KhotanJade
                } else {
                    MacroCommodity::ImperialPorcelain
                }
            }
            MaterialDomain::WoodScroll => {
                if exotic {
                    MacroCommodity::SilkRoadSpices // Aged agarwood & cinnabar ink imports
                } else {
                    MacroCommodity::WinterIceTimber
                }
            }
        }
    }

    /// Traces the complete logical supply chain & live dynamic market price of any `ItemDna`!
    pub fn trace_item_supply(&self, dna: ItemDna) -> ItemSupplyChainTrace {
        let desc = dna.describe();
        let commodity = Self::commodity_for_dna(dna);
        let corridor = commodity.corridor();
        let imported = commodity.is_import_goods();
        let idx = commodity as usize;
        let price_index_bps = self.price_bps[idx];
        let dynamic_material_price_wen =
            (commodity.base_price_wen() * u32::from(price_index_bps)) / 10_000;
        let mode_zh = if imported {
            "舶来/西域进口"
        } else {
            "本朝漕运/官坊"
        };
        let chain_summary_zh = format!(
            "{}({}) → {} → {}({}) → {}",
            commodity.name_zh(),
            mode_zh,
            corridor.name_zh(),
            desc.temper_zh,
            desc.material_zh,
            desc.lineage_zh
        );
        ItemSupplyChainTrace {
            commodity,
            corridor,
            imported,
            dynamic_material_price_wen,
            price_index_bps,
            chain_summary_zh,
        }
    }

    /// Records real commodity consumption & Song commercial tax (`商税 3%`) when an item is forged!
    pub fn consume_for_item_craft(&mut self, dna: ItemDna) -> u32 {
        let c = Self::commodity_for_dna(dna);
        let idx = c as usize;
        let qty = if dna.stars() >= 5 { 2 } else { 1 };
        self.stock[idx] = self.stock[idx].saturating_sub(qty);
        self.total_items_supplied += 1;
        let cost = (c.base_price_wen() * u32::from(qty) * u32::from(self.price_bps[idx])) / 10_000;
        let tax = (cost * 3 / 100).max(1);
        self.commercial_tax_treasury_wen += u64::from(tax);
        self.recompute_price_elasticity();
        cost
    }

    /// Advances all 4 Northern Song import/export trade corridors every shichen, balancing exotic
    /// imports against Song porcelain/silk/tea exports, levying 2% `过税` customs duty, and updating
    /// dynamic scarcity prices!
    pub fn step_shichen_trade(&mut self, shichen_idx: u8) {
        // Domestic Song workshops continually generate exportable porcelain, silk, steel & tea
        if matches!(shichen_idx, 1 | 2 | 4 | 5) {
            self.stock[MacroCommodity::ImperialPorcelain as usize] =
                (self.stock[MacroCommodity::ImperialPorcelain as usize] + 4).min(120);
            self.stock[MacroCommodity::SuzhouSongJin as usize] =
                (self.stock[MacroCommodity::SuzhouSongJin as usize] + 3).min(110);
            self.stock[MacroCommodity::FujianTeaCakes as usize] =
                (self.stock[MacroCommodity::FujianTeaCakes as usize] + 3).min(100);
            self.stock[MacroCommodity::RefinedSteel as usize] =
                (self.stock[MacroCommodity::RefinedSteel as usize] + 3).min(110);
        }

        for ci in 0..TRADE_CORRIDOR_COUNT {
            if self.corridors[ci].countdown_shichen > 1 {
                self.corridors[ci].countdown_shichen -= 1;
                continue;
            }
            self.corridors[ci].countdown_shichen = self.corridors[ci].cycle_shichen;
            self.corridors[ci].shipments_completed += 1;
            let corr = self.corridors[ci].corridor;
            match corr {
                TradeCorridor::MaritimeShibosi => {
                    // Export Song porcelain & silk -> Import spices & luxury aromatics!
                    let exp_porc = self.stock[MacroCommodity::ImperialPorcelain as usize].min(8);
                    let exp_silk = self.stock[MacroCommodity::SuzhouSongJin as usize].min(6);
                    self.stock[MacroCommodity::ImperialPorcelain as usize] -= exp_porc;
                    self.stock[MacroCommodity::SuzhouSongJin as usize] -= exp_silk;
                    let exp_val = u64::from(exp_porc) * 74 + u64::from(exp_silk) * 68;
                    self.export_value_wen += exp_val;

                    let imp_spices = 10u16;
                    self.stock[MacroCommodity::SilkRoadSpices as usize] =
                        (self.stock[MacroCommodity::SilkRoadSpices as usize] + imp_spices).min(90);
                    let imp_val = u64::from(imp_spices) * 82;
                    self.import_value_wen += imp_val;
                    self.commercial_tax_treasury_wen += ((exp_val + imp_val) * 2) / 100;
                    self.last_trade_headline_zh = format!(
                        "明州市舶司清关：出瓷{}匹锦{}，进番舶香料{}箱（商税+{}文）",
                        exp_porc,
                        exp_silk,
                        imp_spices,
                        ((exp_val + imp_val) * 2) / 100
                    );
                }
                TradeCorridor::HexiSilkRoad => {
                    // Authentic Song Tea-Horse Trade (`茶马互市`): Export Jianxi tea cakes -> Import Khotan Jade, Xixia Cold Iron & Tianshan Ice-Silk!
                    let exp_tea = self.stock[MacroCommodity::FujianTeaCakes as usize].min(10);
                    self.stock[MacroCommodity::FujianTeaCakes as usize] -= exp_tea;
                    let exp_val = u64::from(exp_tea) * 92;
                    self.export_value_wen += exp_val;

                    self.stock[MacroCommodity::XixiaColdIron as usize] =
                        (self.stock[MacroCommodity::XixiaColdIron as usize] + 5).min(64);
                    self.stock[MacroCommodity::KhotanJade as usize] =
                        (self.stock[MacroCommodity::KhotanJade as usize] + 4).min(60);
                    self.stock[MacroCommodity::TianshanIceSilk as usize] =
                        (self.stock[MacroCommodity::TianshanIceSilk as usize] + 4).min(56);
                    let imp_val = 5 * 128 + 4 * 164 + 4 * 156;
                    self.import_value_wen += imp_val;
                    self.commercial_tax_treasury_wen += ((exp_val + imp_val) * 2) / 100;
                    self.last_trade_headline_zh = format!(
                        "河西茶马商队入关：易出团茶{}饼，换入寒铁/和田玉/冰蚕丝",
                        exp_tea
                    );
                }
                TradeCorridor::GrandCanalBarge => {
                    self.stock[MacroCommodity::HuaiSaltGrain as usize] =
                        (self.stock[MacroCommodity::HuaiSaltGrain as usize] + 14).min(160);
                    self.stock[MacroCommodity::RiverCrabFish as usize] =
                        (self.stock[MacroCommodity::RiverCrabFish as usize] + 10).min(110);
                    self.stock[MacroCommodity::RefinedSteel as usize] =
                        (self.stock[MacroCommodity::RefinedSteel as usize] + 6).min(110);
                    self.commercial_tax_treasury_wen += 28;
                }
                TradeCorridor::NorthernFrontier => {
                    self.stock[MacroCommodity::SteppeMuttonHide as usize] =
                        (self.stock[MacroCommodity::SteppeMuttonHide as usize] + 8).min(100);
                    self.stock[MacroCommodity::WinterIceTimber as usize] =
                        (self.stock[MacroCommodity::WinterIceTimber as usize] + 10).min(130);
                    self.commercial_tax_treasury_wen += 22;
                }
            }
        }
        self.recompute_price_elasticity();
    }

    pub fn recompute_price_elasticity(&mut self) {
        for i in 0..COMMODITY_COUNT {
            let par = u32::from(self.target_par[i]).max(1);
            let cur = u32::from(self.stock[i]).max(1);
            // Hyperbolic scarcity elasticity bounded cleanly in [0.65× .. 2.10×]
            let raw = (par * 10_000) / cur;
            self.price_bps[i] = raw.clamp(6_500, 21_000) as u16;
        }
    }

    /// Wave-7 (`M115`): Receives real cargo delivered by an `empire_transit::ImperialConvoy`,
    /// adjusting stock, import/export trade balance, 2% `过税` transit duty, and dynamic scarcity prices.
    pub fn receive_convoy_cargo(
        &mut self,
        commodity: MacroCommodity,
        qty: u16,
        is_export: bool,
    ) -> u64 {
        if qty == 0 {
            return 0;
        }
        let idx = commodity as usize;
        let moved = if is_export {
            let take = qty.min(self.stock[idx]);
            self.stock[idx] -= take;
            take
        } else {
            let cap = self.target_par[idx].saturating_mul(2).max(60);
            let room = cap.saturating_sub(self.stock[idx]);
            let add = qty.min(room);
            self.stock[idx] += add;
            add
        };
        if moved == 0 {
            return 0;
        }
        let val = u64::from(moved) * u64::from(commodity.base_price_wen());
        if is_export {
            self.export_value_wen = self.export_value_wen.saturating_add(val);
        } else {
            self.import_value_wen = self.import_value_wen.saturating_add(val);
        }
        let duty = (val * 2 / 100).max(1);
        self.commercial_tax_treasury_wen = self.commercial_tax_treasury_wen.saturating_add(duty);
        self.recompute_price_elasticity();
        val
    }

    pub fn trade_balance_wen(&self) -> i64 {
        self.export_value_wen as i64 - self.import_value_wen as i64
    }

    pub fn write_hash(&self, h: &mut StateHasher) {
        h.u64(self.import_value_wen);
        h.u64(self.export_value_wen);
        h.u64(self.commercial_tax_treasury_wen);
        h.u64(self.total_items_supplied);
        for i in 0..COMMODITY_COUNT {
            h.u32(u32::from(self.stock[i]));
            h.u32(u32::from(self.price_bps[i]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::{EquipSetId, EquipSlot, RngService, RngStreamId};

    #[test]
    fn million_item_space_resolves_rational_import_export_supply_chains_and_price_elasticity() {
        let mut trade = EmpireTradeSupplyState::new();
        let mut rng = RngService::new(0x5067_7788);
        let s = rng.stream(RngStreamId::Loot);

        let mut saw_import = false;
        let mut saw_domestic = false;
        let mut prev_xixia_price = trade.price_bps[MacroCommodity::XixiaColdIron as usize];

        for i in 0..48u32 {
            let slot = EquipSlot::ALL[(i as usize) % 8];
            let stars = if i % 2 == 0 { 6 } else { 2 };
            let dna = ItemDna::roll_for_slot(slot, stars, EquipSetId::None, s);
            let trace = trade.trace_item_supply(dna);
            assert!(!trace.chain_summary_zh.is_empty());
            if trace.imported {
                saw_import = true;
            } else {
                saw_domestic = true;
            }
            let cost = trade.consume_for_item_craft(dna);
            assert!(cost > 0);
        }
        assert!(saw_import && saw_domestic);
        // Consuming exotic iron raises scarcity price above initial par until Hexi caravan arrives!
        let peak_price = trade.price_bps[MacroCommodity::XixiaColdIron as usize];
        assert!(peak_price >= prev_xixia_price);

        // Stepping 12 shichen triggers Maritime Shibosi, Hexi Tea-Horse, Grand Canal & Frontier arrivals
        for sh in 0..12u8 {
            trade.step_shichen_trade(sh);
        }
        assert!(trade.export_value_wen > 14_850);
        assert!(trade.import_value_wen > 12_400);
        assert!(trade.commercial_tax_treasury_wen > 1_260);
        prev_xixia_price = trade.price_bps[MacroCommodity::XixiaColdIron as usize];
        assert!((6_500..=21_000).contains(&prev_xixia_price));
    }
}
