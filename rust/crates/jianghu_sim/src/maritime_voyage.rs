//! M60 Deterministic Northern Song Maritime Silk Road Voyage & Sea-Trade Arbitrage Engine.
//!
//! Players and autonomous bots can charter ocean-going *Fuchuan* merchant junks (`大宋福船`) from
//! Region 12 `泉州刺桐港 · 市舶司` across four historically grounded Song Dynasty sea routes:
//!   0. `明州东渡线` (Quanzhou ↔ Mingzhou / Ningbo)
//!   1. `广州蕃坊线` (Quanzhou ↔ Guangzhou Canton Foreign Quarter)
//!   2. `高丽碧瓷线` (Quanzhou ↔ Goryeo / Kaesong)
//!   3. `三佛齐香料线` (Quanzhou ↔ Srivijaya / Palembang)
//!
//! Coupled deterministically to `weather.rs` monsoon tailwinds (`125%` speed in SE/NE trade winds),
//! `RngStreamId::Encounter` pirate ambushes (`海盗劫船`), and authentic Northern Song `市舶司`
//! `10%` customs tariff (`抽分一成`) conservation — zero floats, zero scene-tree coupling.

use jianghu_core::{RngService, RngStreamId, StateHash, StateHasher};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MaritimeRouteId {
    MingzhouCoastal = 0,
    GuangzhouFanfang = 1,
    GoryeoCeladon = 2,
    SrivijayaSpice = 3,
}

impl MaritimeRouteId {
    pub const ALL: [Self; 4] = [
        Self::MingzhouCoastal,
        Self::GuangzhouFanfang,
        Self::GoryeoCeladon,
        Self::SrivijayaSpice,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v % 4 {
            0 => Self::MingzhouCoastal,
            1 => Self::GuangzhouFanfang,
            2 => Self::GoryeoCeladon,
            _ => Self::SrivijayaSpice,
        }
    }

    #[inline]
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::MingzhouCoastal => "明州东渡线",
            Self::GuangzhouFanfang => "广州蕃坊线",
            Self::GoryeoCeladon => "高丽碧瓷线",
            Self::SrivijayaSpice => "三佛齐香料线",
        }
    }

    #[inline]
    pub const fn cargo_zh(self) -> &'static str {
        match self {
            Self::MingzhouCoastal => "龙泉青瓷 · 湖州生丝",
            Self::GuangzhouFanfang => "铁器团茶 ⇄ 乳香胡椒",
            Self::GoryeoCeladon => "宋版典籍 ⇄ 高丽人参白银",
            Self::SrivijayaSpice => "青瓷铜钱 ⇄ 龙涎香丁香青金石",
        }
    }

    #[inline]
    pub const fn charter_cost_wen(self) -> u32 {
        match self {
            Self::MingzhouCoastal => 280,
            Self::GuangzhouFanfang => 420,
            Self::GoryeoCeladon => 560,
            Self::SrivijayaSpice => 720,
        }
    }

    #[inline]
    pub const fn gross_profit_wen(self) -> u32 {
        match self {
            Self::MingzhouCoastal => 980,
            Self::GuangzhouFanfang => 1_380,
            Self::GoryeoCeladon => 1_780,
            Self::SrivijayaSpice => 2_320,
        }
    }

    /// Base voyage distance in fixed-point nautical units (`100` units/tick at `100%` calm wind).
    #[inline]
    pub const fn distance_units(self) -> u32 {
        match self {
            Self::MingzhouCoastal => 24_000,
            Self::GuangzhouFanfang => 30_000,
            Self::GoryeoCeladon => 36_000,
            Self::SrivijayaSpice => 42_000,
        }
    }

    /// Base pirate ambush probability in `0..=100`.
    #[inline]
    pub const fn pirate_risk_pct(self) -> u32 {
        match self {
            Self::MingzhouCoastal => 22,
            Self::GuangzhouFanfang => 28,
            Self::GoryeoCeladon => 34,
            Self::SrivijayaSpice => 42,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ActiveVoyage {
    pub route: MaritimeRouteId,
    pub progress_units: u32,
    pub total_units: u32,
    pub pirate_checked: bool,
    pub pirate_repelled: bool,
    pub monsoon_boosted_ticks: u32,
}

#[derive(Clone, Debug, Default)]
pub struct VoyageStepOutcome {
    pub copper_delta: i32,
    pub log: Option<(String, [f32; 3])>,
    pub completed: bool,
    pub pirate_repelled: bool,
}

#[derive(Clone, Debug)]
pub struct MaritimeVoyageState {
    pub active: Option<ActiveVoyage>,
    pub voyages_completed: u32,
    pub pirates_repelled: u32,
    pub gross_trade_wen: u64,
    pub shibosi_tariffs_paid_wen: u64,
    pub routes_completed_mask: u8,
    pub next_route_cursor: u8,
}

impl Default for MaritimeVoyageState {
    fn default() -> Self {
        Self::new()
    }
}

/// Return tuple when a *Fuchuan* voyage launches cleanly: `(charter_cost_wen, log_msg, rgb)`.
pub type VoyageLaunchOk = (u32, String, [f32; 3]);
/// Return tuple when a *Fuchuan* voyage launch is rejected: `(reason_msg, rgb)`.
pub type VoyageLaunchErr = (&'static str, [f32; 3]);

impl MaritimeVoyageState {
    pub const fn new() -> Self {
        Self {
            active: None,
            voyages_completed: 0,
            pirates_repelled: 0,
            gross_trade_wen: 0,
            shibosi_tariffs_paid_wen: 0,
            routes_completed_mask: 0,
            next_route_cursor: 0,
        }
    }

    #[inline]
    pub fn progress_pct(&self) -> u8 {
        match self.active {
            Some(v) => ((u64::from(v.progress_units) * 100) / u64::from(v.total_units.max(1)))
                .min(100) as u8,
            None => 0,
        }
    }

    /// Charter a *Fuchuan* merchant junk for `route`. Returns `(charter_cost_wen, log_msg, rgb)`.
    pub fn launch_voyage(
        &mut self,
        route: MaritimeRouteId,
        available_copper: u32,
    ) -> Result<VoyageLaunchOk, VoyageLaunchErr> {
        if self.active.is_some() {
            return Err((
                "【市舶海丝】福船正在远航途中，待返港清关后再发新航。",
                [0.86, 0.80, 0.56],
            ));
        }
        let cost = route.charter_cost_wen();
        if available_copper < cost {
            return Err((
                "【市舶海丝】船资铜钱不足，暂未能备齐出海货柜。",
                [0.92, 0.58, 0.42],
            ));
        }
        self.active = Some(ActiveVoyage {
            route,
            progress_units: 0,
            total_units: route.distance_units(),
            pirate_checked: false,
            pirate_repelled: false,
            monsoon_boosted_ticks: 0,
        });
        self.next_route_cursor = ((route as u8) + 1) % 4;
        Ok((
            cost,
            format!(
                "【福船启航】乘「{}」出刺桐港（{}）· 押金 {} 文",
                route.name_zh(),
                route.cargo_zh(),
                cost
            ),
            [0.42, 0.88, 0.96],
        ))
    }

    /// Advance active maritime voyage by 1 deterministic 60 Hz tick using live monsoon wind speed.
    pub fn step_tick(
        &mut self,
        monsoon_tailwind_bps: u16,
        hero_martial_rating: u32,
        rng: &mut RngService,
    ) -> VoyageStepOutcome {
        let mut out = VoyageStepOutcome::default();
        let Some(mut v) = self.active else {
            return out;
        };
        let speed_units = (100u32 * u32::from(monsoon_tailwind_bps.clamp(7_500, 14_000))) / 10_000;
        if monsoon_tailwind_bps >= 11_500 {
            v.monsoon_boosted_ticks = v.monsoon_boosted_ticks.saturating_add(1);
        }
        v.progress_units = v.progress_units.saturating_add(speed_units.max(75));

        // Mid-voyage pirate ambush encounter roll (deterministic Encounter stream)
        if !v.pirate_checked && v.progress_units * 2 >= v.total_units {
            v.pirate_checked = true;
            let roll = rng.stream(RngStreamId::Encounter).next_u32() % 100;
            if roll < v.route.pirate_risk_pct() {
                // Hero martial prestige repels sea raiders for a maritime bounty!
                if hero_martial_rating >= 80 || (roll & 1) == 0 {
                    v.pirate_repelled = true;
                    self.pirates_repelled = self.pirates_repelled.saturating_add(1);
                    out.pirate_repelled = true;
                    out.copper_delta += 320;
                    out.log = Some((
                        format!(
                            "【海疆靖寇】「{}」途中击退南洋海寇，水师赏银 +320 文！",
                            v.route.name_zh()
                        ),
                        [1.0, 0.82, 0.34],
                    ));
                } else {
                    out.log = Some((
                        format!(
                            "【乘风避寇】「{}」遇南洋海寇袭扰，借季风急帆脱险。",
                            v.route.name_zh()
                        ),
                        [0.94, 0.72, 0.44],
                    ));
                }
            }
        }

        if v.progress_units >= v.total_units {
            let gross = v.route.gross_profit_wen();
            // Authentic Northern Song `市舶司` 10% customs tariff (`抽分一成`)
            let tariff = gross / 10;
            let net_return = v.route.charter_cost_wen() + gross - tariff;
            self.voyages_completed = self.voyages_completed.saturating_add(1);
            self.gross_trade_wen = self.gross_trade_wen.saturating_add(u64::from(gross));
            self.shibosi_tariffs_paid_wen = self
                .shibosi_tariffs_paid_wen
                .saturating_add(u64::from(tariff));
            self.routes_completed_mask |= 1u8 << (v.route as u8);
            self.active = None;
            out.completed = true;
            out.copper_delta += net_return as i32;
            out.log = Some((
                format!(
                    "【市舶清关】「{}」满载归刺桐港！毛利 {} 文 · 抽分一成 {} 文 · 实入 {} 文",
                    v.route.name_zh(),
                    gross,
                    tariff,
                    net_return
                ),
                [0.48, 0.96, 0.78],
            ));
        } else {
            self.active = Some(v);
        }
        out
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u32(self.voyages_completed)
            .u32(self.pirates_repelled)
            .u64(self.gross_trade_wen)
            .u64(self.shibosi_tariffs_paid_wen)
            .u8(self.routes_completed_mask)
            .u8(self.next_route_cursor);
        if let Some(v) = self.active {
            h.u8(1)
                .u8(v.route as u8)
                .u32(v.progress_units)
                .u8(u8::from(v.pirate_checked))
                .u8(u8::from(v.pirate_repelled));
        } else {
            h.u8(0);
        }
    }

    pub fn state_hash(&self) -> StateHash {
        let mut h = StateHash::builder();
        self.hash_into(&mut h);
        h.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m60_maritime_silk_road_voyage_monsoon_tariff_and_pirates_are_deterministic() {
        let run = || {
            let mut st = MaritimeVoyageState::new();
            let mut rng = RngService::new(6001);
            let mut copper = 2_000u32;
            for r in MaritimeRouteId::ALL {
                let (cost, msg, _) = st.launch_voyage(r, copper).expect("charter succeeds");
                assert!(msg.contains(r.name_zh()));
                copper -= cost;
                let mut done = false;
                for _ in 0..600 {
                    let out = st.step_tick(12_500, 120, &mut rng); // Monsoon tailwind 125%!
                    if out.copper_delta > 0 {
                        copper = copper.saturating_add(out.copper_delta as u32);
                    }
                    if out.completed {
                        done = true;
                        break;
                    }
                }
                assert!(done, "route {:?} must complete within 600 ticks", r);
            }
            assert_eq!(st.voyages_completed, 4);
            assert_eq!(st.routes_completed_mask, 0b1111);
            assert_eq!(st.shibosi_tariffs_paid_wen * 10, st.gross_trade_wen);
            assert!(copper > 7_000, "all 4 voyages yield positive net profit");
            st.state_hash()
        };
        assert_eq!(run(), run());
    }
}
