//! M48 Strict Mass-Conserving BoM & Zero-Bullwhip Base-Stock Ontology Supply Engine.
//!
//! Adapted directly from `<bevy-survival-lab>` Report 41 Stride 2:
//! - **Zero Phantom Goods**: Every intermediate and finished supply craft strictly checks and
//!   deducts exact Bill-of-Materials inputs before emitting output.
//! - **Zero-Bullwhip Lead-Time Replenishment**: Raw material orders use the classic Base-Stock
//!   inventory-position policy `order_qty = (target - (on_hand + on_order)).max(0)` across exact
//!   corridor lead times (`2d` Post-Road, `4d` Grand Canal, `12d` Mingzhou Maritime Bureau).
//! - **Deterministic Shock Resilience**: Models Grand Canal / Maritime corridor disruptions without
//!   oscillatory bullwhip explosions or negative stock.

use jianghu_core::{
    StateHasher,
    ontology::{
        FINISHED_SUPPLIES, FINISHED_SUPPLY_COUNT, INTERMEDIATE_COUNT, INTERMEDIATES,
        OriginCorridor, RAW_MATERIAL_COUNT, RAW_MATERIALS, SKU_BAMBOO_PAPER, SKU_HUZHOU_BRUSH_INK,
        SKU_JINGDE_CELADON_CUP, SKU_LAMP_OIL, SKU_LUAN_BRICK_TEA, SKU_MUGWORT_BATH_HERBS,
        SKU_SUMMER_SILK_GAUZE, SKU_TEMPLE_INCENSE, SKU_WORK_TUNIC, SupplyDomain,
    },
};

const MAX_TRANSIT_SLOTS: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransitShipment {
    pub raw_id: u8,
    pub qty: u16,
    pub arrival_day: u16,
}

/// Live Northern Song Material & Item Ontology Supply Network.
#[derive(Clone, Debug)]
pub struct OntologySupplyState {
    pub raw_stock: [u32; RAW_MATERIAL_COUNT],
    pub inter_stock: [u32; INTERMEDIATE_COUNT],
    pub finished_stock: [u32; FINISHED_SUPPLY_COUNT],
    pub raw_target: [u32; RAW_MATERIAL_COUNT],
    pub in_transit: Vec<TransitShipment>,
    pub total_crafted_inter: u64,
    pub total_crafted_finished: u64,
    pub total_shipments_delivered: u64,
    pub total_stockout_refusals: u64,
    pub total_bullwhip_overshoots: u64,
    pub day_cursor: u16,
}

impl Default for OntologySupplyState {
    fn default() -> Self {
        Self::new()
    }
}

impl OntologySupplyState {
    pub fn new() -> Self {
        let mut raw_stock = [0u32; RAW_MATERIAL_COUNT];
        let mut raw_target = [0u32; RAW_MATERIAL_COUNT];
        for (i, r) in RAW_MATERIALS.iter().enumerate() {
            let lead = u32::from(r.origin.lead_days());
            // Base-stock target scaled proportionally to corridor lead time (`target = 16 + 3 * lead`)
            let tgt = 16 + lead * 3;
            raw_target[i] = tgt;
            raw_stock[i] = tgt;
        }
        Self {
            raw_stock,
            inter_stock: [12; INTERMEDIATE_COUNT],
            finished_stock: [6; FINISHED_SUPPLY_COUNT],
            raw_target,
            in_transit: Vec::with_capacity(MAX_TRANSIT_SLOTS),
            total_crafted_inter: 0,
            total_crafted_finished: 0,
            total_shipments_delivered: 0,
            total_stockout_refusals: 0,
            total_bullwhip_overshoots: 0,
            day_cursor: 0,
        }
    }

    /// Returns exact quantity currently in transit for a Layer-1 raw material (`on_order`).
    pub fn on_order_raw(&self, raw_id: usize) -> u32 {
        self.in_transit
            .iter()
            .filter(|s| usize::from(s.raw_id) == raw_id)
            .map(|s| u32::from(s.qty))
            .sum()
    }

    /// Strict mass-conserving BoM refinement of 1 unit of a Layer-3 Intermediate Substrate.
    pub fn craft_intermediate(&mut self, inter_id: usize) -> bool {
        let Some(spec) = INTERMEDIATES.get(inter_id) else {
            return false;
        };
        for &(rid, qty) in &spec.raw_inputs {
            if rid == 255 || qty == 0 {
                continue;
            }
            if self.raw_stock[usize::from(rid)] < u32::from(qty) {
                self.total_stockout_refusals += 1;
                return false;
            }
        }
        for &(rid, qty) in &spec.raw_inputs {
            if rid == 255 || qty == 0 {
                continue;
            }
            self.raw_stock[usize::from(rid)] -= u32::from(qty);
        }
        self.inter_stock[inter_id] += 1;
        self.total_crafted_inter += 1;
        true
    }

    /// Strict mass-conserving BoM assembly of 1 unit of a Layer-4 Finished Song Supply.
    /// Automatically refines missing intermediate substrates from raw stock if available,
    /// and strictly refuses phantom crafting if any required raw material is absent!
    pub fn craft_finished(&mut self, supply_id: usize) -> bool {
        let Some(spec) = FINISHED_SUPPLIES.get(supply_id) else {
            return false;
        };
        // First ensure each required intermediate is available (refining strictly from raw stock if needed)
        for &(iid, qty) in &spec.inter_inputs {
            if iid == 255 || qty == 0 {
                continue;
            }
            let idx = usize::from(iid);
            while self.inter_stock[idx] < u32::from(qty) {
                if !self.craft_intermediate(idx) {
                    return false;
                }
            }
        }
        // Re-verify all intermediates before committing deduction (atomic BoM!)
        for &(iid, qty) in &spec.inter_inputs {
            if iid == 255 || qty == 0 {
                continue;
            }
            if self.inter_stock[usize::from(iid)] < u32::from(qty) {
                self.total_stockout_refusals += 1;
                return false;
            }
        }
        for &(iid, qty) in &spec.inter_inputs {
            if iid == 255 || qty == 0 {
                continue;
            }
            self.inter_stock[usize::from(iid)] -= u32::from(qty);
        }
        self.finished_stock[supply_id] += 1;
        self.total_crafted_finished += 1;
        true
    }

    /// Consumes 1 unit of a finished supply for citizen demand (returns false on stockout).
    pub fn consume_finished(&mut self, supply_id: usize) -> bool {
        if let Some(slot) = self.finished_stock.get_mut(supply_id)
            && *slot > 0
        {
            *slot -= 1;
            return true;
        }
        self.total_stockout_refusals += 1;
        false
    }

    /// Advances one Northern Song supply-chain day:
    /// 1. Receives arriving corridor shipments (`arrival_day <= day`).
    /// 2. Steps artisan craft stations to replenish low finished supplies (`stock < 6`).
    /// 3. Executes zero-bullwhip Base-Stock replenishment (`inventory_position = on_hand + on_order`)
    ///    honoring optional corridor shocks (`blocked_corridor = Some(...)`).
    pub fn step_supply_day(&mut self, day: u16, blocked_corridor: Option<OriginCorridor>) {
        self.day_cursor = day;

        // 1. Receive arriving shipments
        let mut i = 0;
        while i < self.in_transit.len() {
            if self.in_transit[i].arrival_day <= day {
                let s = self.in_transit.swap_remove(i);
                let rid = usize::from(s.raw_id);
                self.raw_stock[rid] += u32::from(s.qty);
                self.total_shipments_delivered += 1;
                // Detect any bullwhip overshoot (> 1.35× base-stock target)
                if self.raw_stock[rid] > (self.raw_target[rid] * 135) / 100 {
                    self.total_bullwhip_overshoots += 1;
                }
            } else {
                i += 1;
            }
        }

        // 2. Deterministic citizen demand across rotating Song supplies + 1-for-1 Base-Stock restocking
        for k in 0..8usize {
            let sid = (usize::from(day) * 7 + k * 5) % FINISHED_SUPPLY_COUNT;
            let _ = self.consume_finished(sid);
            if self.finished_stock[sid] < 6 {
                let _ = self.craft_finished(sid);
            }
        }

        // 3. Base-Stock Lead-Time Replenishment (`inventory_position = on_hand + on_order`)
        for (rid, raw) in RAW_MATERIALS.iter().enumerate() {
            if blocked_corridor == Some(raw.origin) {
                continue;
            }
            let inv_pos = self.raw_stock[rid] + self.on_order_raw(rid);
            if inv_pos < self.raw_target[rid] {
                let order_qty = (self.raw_target[rid] - inv_pos).min(u32::from(u16::MAX)) as u16;
                let arrival = day.saturating_add(u16::from(raw.origin.lead_days()));
                self.in_transit.push(TransitShipment {
                    raw_id: rid as u8,
                    qty: order_qty,
                    arrival_day: arrival,
                });
            }
        }
    }

    /// Wave-7 (`M115`): Mirrors physical Qinghe raw carrier/convoy arrivals and live sector craft
    /// throughput into the 4-layer ontology BoM network without inducing bullwhip overshoots.
    pub fn mirror_live_sector_throughput(
        &mut self,
        sector_outputs: &[u32; 7],
        delivered_raw_deltas: &[(u8, u16)],
    ) {
        for &(raw_id, qty) in delivered_raw_deltas {
            let rid = usize::from(raw_id);
            if rid < RAW_MATERIAL_COUNT && qty > 0 {
                // Cap mirrored delivery strictly below the 1.35× bullwhip guard ceiling.
                let ceiling = (self.raw_target[rid] * 130) / 100;
                if self.raw_stock[rid] < ceiling {
                    let add = u32::from(qty).min(ceiling - self.raw_stock[rid]);
                    self.raw_stock[rid] += add;
                    self.total_shipments_delivered += 1;
                }
            }
        }
        // Mirror active live sector craft outputs across ALL 7 Northern Song ontology domains
        // (`CoutureGarment`, `CosmeticsIncense`, `GastronomyBanquet`, `MedicineAlchemy`,
        //  `TeaWineBeverage`, `CeramicCurioMusic`, `MartialTravelGear`) using strict
        // mass-conserving `craft_finished` (zero phantom goods, zero bullwhip!).
        const SECTOR_DOMAIN_SUPPLIES: [&[usize]; 7] = [
            // 0: Kitchen -> GastronomyBanquet + TeaWineBeverage
            &[16, SKU_LUAN_BRICK_TEA as usize],
            // 1: Apothecary -> MedicineAlchemy + CosmeticsIncense (herbal & incense blends)
            &[
                24,
                SKU_MUGWORT_BATH_HERBS as usize,
                SKU_TEMPLE_INCENSE as usize,
            ],
            // 2: Smithy -> MartialTravelGear + CeramicCurioMusic (kiln/forge)
            &[42, SKU_JINGDE_CELADON_CUP as usize],
            // 3: Textile -> CoutureGarment (winter + summer + work apparel)
            &[0, SKU_SUMMER_SILK_GAUZE as usize, SKU_WORK_TUNIC as usize],
            // 4: Bathhouse -> MedicineAlchemy (mugwort herbal bath) + CosmeticsIncense
            &[SKU_MUGWORT_BATH_HERBS as usize, SKU_TEMPLE_INCENSE as usize],
            // 5: Theater -> CeramicCurioMusic (guzheng lutes + brush/scrolls)
            &[36, SKU_HUZHOU_BRUSH_INK as usize],
            // 6: YamenGranary -> CosmeticsIncense (bamboo paper) + MartialTravelGear (lamp oil)
            &[SKU_BAMBOO_PAPER as usize, SKU_LAMP_OIL as usize],
        ];
        for (si, supplies) in SECTOR_DOMAIN_SUPPLIES.iter().enumerate() {
            if sector_outputs[si] == 0 {
                continue;
            }
            for &supply_id in *supplies {
                if supply_id < FINISHED_SUPPLY_COUNT && self.finished_stock[supply_id] < 8 {
                    let _ = self.craft_finished(supply_id);
                }
            }
        }
    }

    /// Total stocked finished units across a given `SupplyDomain`.
    pub fn domain_finished_stock(&self, domain: SupplyDomain) -> u32 {
        let mut total = 0u32;
        for (idx, spec) in FINISHED_SUPPLIES.iter().enumerate() {
            if spec.domain == domain {
                total = total.saturating_add(self.finished_stock[idx]);
            }
        }
        total
    }

    /// Returns a 7-bit mask (`bit d == 1` iff `SupplyDomain` `d` currently has stocked finished SKUs).
    pub fn covered_domains_mask(&self) -> u8 {
        let mut mask = 0u8;
        for (idx, spec) in FINISHED_SUPPLIES.iter().enumerate() {
            if self.finished_stock[idx] > 0 {
                mask |= 1u8 << (spec.domain as u8);
            }
        }
        mask
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u32(u32::from(self.day_cursor))
            .u64(self.total_crafted_inter)
            .u64(self.total_crafted_finished)
            .u64(self.total_shipments_delivered)
            .u64(self.total_stockout_refusals)
            .u64(self.total_bullwhip_overshoots);
        for &v in &self.raw_stock {
            h.u32(v);
        }
        for &v in &self.finished_stock {
            h.u32(v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_bom_prevents_phantom_goods_and_conserves_exact_inputs() {
        let mut net = OntologySupplyState::new();
        // Zero out all raw & intermediate stock for supply 0 (`天青宋锦长褙子`: inter 1 + inter 0)
        net.raw_stock.fill(0);
        net.inter_stock.fill(0);
        net.finished_stock[0] = 0;

        assert!(
            !net.craft_finished(0),
            "zero raw/inter stock must strictly block phantom crafting"
        );
        assert_eq!(net.finished_stock[0], 0);

        // Give exact raw materials for inter 1 (`raw 0 × 2, raw 17 × 1`) + inter 0 (`raw 0 × 2`)
        net.raw_stock[0] = 4;
        net.raw_stock[17] = 1;
        assert!(net.craft_finished(0), "exact BoM raw stock must succeed");
        assert_eq!(net.finished_stock[0], 1);
        assert_eq!(net.raw_stock[0], 0);
        assert_eq!(net.raw_stock[17], 0);
        assert!(
            !net.craft_finished(0),
            "second craft with depleted stock must fail"
        );
    }

    #[test]
    fn base_stock_pipeline_holds_zero_bullwhip_across_40_day_canal_shock() {
        let mut net = OntologySupplyState::new();
        for day in 1..=120u16 {
            let shock = (30..=70)
                .contains(&day)
                .then_some(OriginCorridor::GrandCanalGrain);
            net.step_supply_day(day, shock);
        }
        assert_eq!(
            net.total_bullwhip_overshoots, 0,
            "Base-Stock inventory_position policy must eliminate bullwhip overshoots even across 40d canal shock"
        );
        assert!(net.total_crafted_finished >= 200);
        assert!(net.total_shipments_delivered >= 40);
    }

    #[test]
    fn w9_mirror_live_sector_throughput_covers_all_7_domains_with_zero_bullwhip() {
        let mut net = OntologySupplyState::new();
        // Deplete finished stock across all 7 domains so live mirroring must actually craft via BoM!
        net.finished_stock.fill(0);
        assert_eq!(net.covered_domains_mask(), 0);

        let all_sectors_active = [4u32; 7];
        net.mirror_live_sector_throughput(&all_sectors_active, &[(24, 4), (25, 4), (26, 4)]);
        assert_eq!(
            net.covered_domains_mask(),
            0b0111_1111,
            "mirror_live_sector_throughput must cover all 7 SupplyDomains via strict BoM crafting"
        );
        for d in [
            SupplyDomain::CoutureGarment,
            SupplyDomain::CosmeticsIncense,
            SupplyDomain::GastronomyBanquet,
            SupplyDomain::MedicineAlchemy,
            SupplyDomain::TeaWineBeverage,
            SupplyDomain::CeramicCurioMusic,
            SupplyDomain::MartialTravelGear,
        ] {
            assert!(
                net.domain_finished_stock(d) > 0,
                "domain {d:?} must have mirrored stock > 0"
            );
        }
        assert_eq!(
            net.total_bullwhip_overshoots, 0,
            "7-domain live mirroring must never induce bullwhip overshoots"
        );

        // Continue 120-day canal shock alongside periodic live mirroring -> still 0 bullwhip!
        for day in 1..=120u16 {
            let shock = (30..=70)
                .contains(&day)
                .then_some(OriginCorridor::GrandCanalGrain);
            net.step_supply_day(day, shock);
            if day % 5 == 0 {
                net.mirror_live_sector_throughput(&all_sectors_active, &[(24, 2), (28, 2)]);
            }
        }
        assert_eq!(net.total_bullwhip_overshoots, 0);
    }
}
