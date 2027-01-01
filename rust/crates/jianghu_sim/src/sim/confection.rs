//! One participant, one quote and one authoritative sale. The input edge
//! belongs to the shop on the street side. Money changes only after the
//! reach finishes and the same buyer and server are still eligible.
use super::{PlayerIntent, SimWorld};
use crate::{
    agents::{AI_DEAD, AI_FLEE},
    gastronomy::SONG_MENU,
    life_sim::{CONFECTIONER, LiveActivityGoal, LivingResident, shop_shift},
    society::SongSocietyState,
};
use jianghu_core::hash::StateHasher;
use jianghu_world::{WorldRegionId, qinghe};

pub const PASTRY: u8 = 20;
pub const QUOTE_TICKS: u16 = 720;
pub const PRICE_TICK: u16 = 30;
pub const SLIDE_TICK: u16 = 35;
pub const GIVE_TICK: u16 = 108;
/// Ticks after settlement at which the first bite reaches the lips.
pub const TASTE_TICK: u16 = 60;
pub const THANKS_TICKS: u16 = 132;
pub const PLATE_TICK: u16 = 72;
pub const PREPARE_TICKS: u16 = 108;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Sale {
    #[default]
    Ready,
    Quote,
    Align,
    Handover,
    Thanks,
    SoldOut,
    ShortOfCash,
    Unable,
    /// Lift one of the remaining cakes onto an empty saucer.
    Replate,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Counter {
    pub phase: Sale,
    pub elapsed: u16,
    // Slot is a transient binding guard. The identity is always resident
    // twelve, independent of faction, rendering order and configured crowd.
    pub seller: Option<usize>,
    /// Point to the same piece throughout the lift even if another
    /// resident buys a cake. The actual stock is rechecked on every step.
    pub stock_at_pickup: u16,
}

/// Read-only projection for the subtitle, offer, refusal or receipt.
/// Recomputed from the current ledger. It cannot authorize a purchase.
/// A signed receipt remains valid even if the kitchen is now empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CounterReport {
    pub phase: Sale,
    pub spoken_zh: Option<&'static str>,
    pub can_confirm: bool,
    pub tasted: bool,
    pub price_wen: u32,
    pub purse_wen: u32,
    pub remaining: u16,
    pub receipts: u16,
    pub hunger_bps: u16,
}

impl Counter {
    fn confirmation_window(self) -> bool {
        self.phase == Sale::Quote && (PRICE_TICK..QUOTE_TICKS).contains(&self.elapsed)
    }
}

impl Counter {
    pub(crate) fn hash(self, h: &mut StateHasher) {
        if self.phase == Sale::Ready {
            return;
        }
        h.u8(self.phase as u8);
        h.u32(u32::from(self.elapsed));
        h.u64(self.seller.map_or(u64::MAX, |s| s as u64));
        if self.phase == Sale::Replate {
            h.u32(u32::from(self.stock_at_pickup));
        }
    }
}

#[derive(Default)]
pub(crate) struct OrderInput {
    asked: bool,
    cancelled: bool,
    heading: u16,
}

impl SimWorld {
    /// Only the paid handover removes a serving from kitchen stock.
    /// A rested cake remains in place if its buyer leaves before paying.
    pub fn pastry_plated(&self) -> bool {
        self.counter_plated && self.gastronomy.dish_stock[usize::from(PASTRY)] > 0
    }

    // Resolve this edge before generic V actions can open a nearby chest.
    // Moving away also releases the lens and head constraints on this
    // very tick. A settled sale stays settled when the player leaves.
    pub(crate) fn take_order(&self, intent: &mut PlayerIntent) -> OrderInput {
        let asked = intent.interact_pressed && self.in_shop_front();
        if asked {
            intent.interact_pressed = false;
        }
        if !asked && self.counter.phase == Sale::Ready {
            return OrderInput::default();
        }
        // Compare to explicitly permitted continuous input. This also
        // handles future menu commands and simultaneous changes to stock.
        let allowed = PlayerIntent {
            move_x: intent.move_x,
            move_z: intent.move_z,
            aim_x: intent.aim_x,
            aim_z: intent.aim_z,
            ..Default::default()
        };
        let leaving = i64::from(intent.move_x).pow(2) + i64::from(intent.move_z).pow(2) > 80 * 80;
        let cancelled =
            leaving || *intent != allowed || !self.available() || self.counter_server().is_none();
        OrderInput {
            asked,
            cancelled,
            heading: self.player.yaw_u16,
        }
    }

    // After confirmation take at most a short step to the working edge.
    // Never warp to the mark, override new movement, or walk through a fixture.
    pub(crate) fn approach_counter(&mut self, edge: &OrderInput) {
        if self.counter.phase != Sale::Align
            || edge.cancelled
            || !self.available()
            || self.counter.seller != self.counter_server()
        {
            return;
        }
        let p = &mut self.player;
        let (x, z) = qinghe::CUSTOMER;
        let (dx, dz) = (x - p.x_mm, z - p.z_mm);
        let d = (i64::from(dx).pow(2) + i64::from(dz).pow(2)).isqrt();
        let speed = |delta: i32| {
            let mm = if d <= 28 {
                delta
            } else {
                (i64::from(delta) * 28 / d) as i32
            };
            // Positive Q16 steps truncate toward zero. One unit here
            // makes the same distance as the negative step after rounding.
            mm * 60 + i32::from(mm > 0)
        };
        (p.vel_x_mm, p.vel_z_mm) = (speed(dx), speed(dz));
        if d > 0 {
            p.anim_state = super::ANIM_WALK;
            p.move_yaw_u16 = jianghu_core::atan2_u16(dz, dx);
        }
    }

    pub fn confectioner(&self) -> Option<&LivingResident> {
        let r = self
            .life_sim
            .residents
            .iter()
            .find(|r| r.resident_id == CONFECTIONER)?;
        let i = r.agent_idx;
        (r.is_confectioner()
            && i < self.agents.tier0_count
            && self
                .life_sim
                .resident_for_agent(i)
                .is_some_and(|bound| bound.resident_id == CONFECTIONER))
        .then_some(r)
    }

    pub fn counter_server(&self) -> Option<usize> {
        let r = self.confectioner()?;
        let i = r.agent_idx;
        (r.goal == LiveActivityGoal::WorkingCraft
            && r.target_venue == r.work_venue
            && shop_shift(SongSocietyState::shichen_index_from_solar(
                self.solar_hour_bps,
            ))
            && r.health_bps >= 7200
            && self.agents.hp[i] > 0
            && !matches!(self.agents.ai_state[i], AI_DEAD | AI_FLEE)
            && self.agents.stun_ticks[i] == 0
            && self.agents.hit_flash[i] == 0
            && (self.agents.rel_x_mm[i], self.agents.rel_z_mm[i]) == qinghe::WORK
            && self.agents.yaw_u16[i] == qinghe::FACE_STREET)
            .then_some(i)
    }

    /// Street-side approach shared by the baker's work schedule and shop labels.
    pub fn approaching_shop(&self) -> bool {
        let p = &self.player;
        self.active_region == WorldRegionId::QingheTown
            && p.hp > 0
            && p.floor_level == 0
            && !p.on_rooftop
            && !self.active_tomb.active_inside
            && p.active_building.is_none()
            && qinghe::approaches_counter(p.x_mm, p.z_mm)
    }

    pub fn in_shop_front(&self) -> bool {
        self.approaching_shop() && qinghe::at_counter(self.player.x_mm, self.player.z_mm)
    }

    fn available(&self) -> bool {
        let p = &self.player;
        self.in_shop_front()
            && p.mounted_horse_idx.is_none()
            && p.vel_y_mm == 0
            && p.elevation_mm == 0
            && p.hp > 0
            && p.action_ticks == 0
            && p.dash_ticks == 0
            && p.activity_ticks == 0
            && p.hit_flash == 0
            && p.guard_ticks == 0
            && p.interact_anim_ticks == 0
            && p.liumai_stream_ticks == 0
            && !self.deck.charging
            && self.hitstop_ticks == 0
    }
    fn denial(&self) -> Option<Sale> {
        let spec = &SONG_MENU[usize::from(PASTRY)];
        if self.gastronomy.dish_stock[usize::from(PASTRY)] == 0 {
            return Some(Sale::SoldOut);
        }
        if self.hero_build.copper_wen < u32::from(spec.base_price_wen) {
            return Some(Sale::ShortOfCash);
        }
        let g = &self.gastronomy;
        if self.hero_build.pantry.lotus_receipts == u16::MAX
            || g.dishes_served_total == u64::MAX
            || g.guild_kitchen_copper
                .checked_add(u32::from(spec.base_price_wen))
                .is_none()
            || self
                .life_sim
                .yamen_tax_treasury_wen
                .checked_add(crate::life_sim::food_tax(u32::from(spec.base_price_wen)))
                .is_none()
        {
            return Some(Sale::Unable);
        }
        None
    }

    fn serve_lotus(&mut self) -> Sale {
        if let Some(reason) = self.denial() {
            return reason;
        }
        let Some((paid, spec)) = self
            .gastronomy
            .serve_patron_dish(PASTRY, &mut self.hero_build.copper_wen)
        else {
            return Sale::Unable;
        };
        let tax = crate::life_sim::food_tax(paid);
        self.gastronomy.guild_kitchen_copper -= tax;
        self.life_sim.yamen_tax_treasury_wen += tax;
        self.hero_build.pantry.lotus_receipts += 1;
        self.last_local_receipt = self.hero_build.pantry.lotus_receipts;
        self.counter_plated = false;
        self.hero_build.pantry.meal_buff_ticks = self.hero_build.pantry.meal_buff_ticks.max(1800);
        self.recompute_hero_stats();
        self.open_road
            .survival
            .replenish(spec.satiety_bps, spec.hydration_bps);
        self.push_journal(
            format!("【糖酪茶果铺】{} · 付{}文 · 收好铺印", spec.name_zh, paid),
            [0.93, 0.79, 0.48],
        );
        Sale::Thanks
    }
    pub(crate) fn service_step(&mut self, edge: OrderInput) {
        // The last serving may also be taken by another patron. A
        // replenished kitchen cannot silently refill an empty saucer.
        if self.gastronomy.dish_stock[usize::from(PASTRY)] == 0 {
            self.counter_plated = false;
        }
        let previous = self.counter;
        let mut phase = previous.phase;
        if phase == Sale::Ready && !edge.asked {
            return;
        }
        let seller = self.counter_server();
        if edge.cancelled
            || !self.available()
            || seller.is_none()
            || (previous.seller.is_some() && previous.seller != seller)
        {
            self.counter = Counter::default();
            return;
        }
        let buyer = (self.player.x_mm, self.player.z_mm);
        if matches!(previous.phase, Sale::Replate | Sale::Handover) && buyer != qinghe::CUSTOMER {
            self.counter = Counter::default();
            return;
        }
        if matches!(phase, Sale::Align | Sale::Replate | Sale::Handover)
            || self.player.vel_x_mm.abs() + self.player.vel_z_mm.abs() < 50
        {
            let target = if buyer == qinghe::CUSTOMER {
                49_152
            } else {
                jianghu_core::atan2_u16(
                    qinghe::WORK_Z - self.player.z_mm,
                    qinghe::X - self.player.x_mm,
                )
            };
            self.player.yaw_u16 = crate::life_sim::turn_towards_u16(edge.heading, target, 1300);
        }
        let t = previous.elapsed.saturating_add(1);
        phase = match phase {
            Sale::Ready => self.denial().unwrap_or(Sale::Quote),
            // An input edge belongs to the offer seen on the previous
            // frame, including its final visible confirmation.
            Sale::Quote if previous.confirmation_window() && edge.asked => {
                self.denial().unwrap_or(Sale::Align)
            }
            Sale::Quote if t >= QUOTE_TICKS => Sale::Ready,
            Sale::Align if t >= 90 => Sale::Ready,
            Sale::Align
                if buyer == qinghe::CUSTOMER
                    && self.player.yaw_u16 == 49_152
                    && (self.player.vel_x_mm, self.player.vel_z_mm) == (0, 0) =>
            {
                self.denial().unwrap_or(if self.counter_plated {
                    Sale::Handover
                } else {
                    Sale::Replate
                })
            }
            Sale::Replate => {
                if let Some(reason) = self.denial() {
                    reason
                } else {
                    if t == PLATE_TICK {
                        self.counter_plated = true;
                    }
                    if t >= PREPARE_TICKS {
                        Sale::Handover
                    } else {
                        Sale::Replate
                    }
                }
            }
            Sale::Handover if t >= GIVE_TICK => self.serve_lotus(),
            Sale::Handover => self.denial().unwrap_or(Sale::Handover),
            Sale::Thanks | Sale::SoldOut | Sale::ShortOfCash | Sale::Unable
                if t >= THANKS_TICKS =>
            {
                Sale::Ready
            }
            _ => phase,
        };
        if phase == Sale::Ready {
            self.counter = Counter::default();
            return;
        }
        self.counter = Counter {
            phase,
            elapsed: if phase == previous.phase { t } else { 0 },
            seller,
            stock_at_pickup: match (phase, previous.phase) {
                (Sale::Replate, Sale::Replate) => previous.stock_at_pickup,
                (Sale::Replate, _) => self.gastronomy.dish_stock[usize::from(PASTRY)],
                _ => 0,
            },
        };
        use super::SimAudioKind;
        match (phase, self.counter.elapsed) {
            (Sale::Handover, SLIDE_TICK) => {
                self.emit_audio(SimAudioKind::PorcelainSlide, -0.14, 0.58)
            }
            (Sale::Thanks, 0) => self.emit_audio(SimAudioKind::CoinClink, 0.09, 0.44),
            (Sale::Thanks, TASTE_TICK) => self.emit_audio(SimAudioKind::PastryBite, 0., 0.56),
            _ => {}
        }
    }

    pub fn counter_report(&self) -> Option<CounterReport> {
        let c = self.counter;
        if c.phase == Sale::Ready
            || !self.available()
            || c.seller.is_none()
            || self.counter_server() != c.seller
        {
            return None;
        }
        let phase = if c.phase == Sale::Quote {
            self.denial().unwrap_or(Sale::Quote)
        } else {
            c.phase
        };
        let receipts = self.hero_build.pantry.lotus_receipts;
        let spoken_zh = match phase {
            Sale::Quote if receipts > 0 => Some("还照上回的？"),
            Sale::Quote => Some("刚出锅的，闻闻。"),
            Sale::Replate => Some("再给您拣一枚。"),
            Sale::Handover => Some("托稳了，酥皮薄。"),
            Sale::SoldOut => Some("卖完了，等下炉吧。"),
            Sale::Unable => Some("账簿满了，稍等。"),
            _ => None,
        };
        Some(CounterReport {
            phase,
            spoken_zh,
            can_confirm: phase == Sale::Quote && c.confirmation_window(),
            tasted: phase == Sale::Thanks && c.elapsed >= TASTE_TICK,
            price_wen: u32::from(SONG_MENU[usize::from(PASTRY)].base_price_wen),
            remaining: self.gastronomy.dish_stock[usize::from(PASTRY)],
            purse_wen: self.hero_build.copper_wen,
            receipts,
            hunger_bps: self.open_road.survival.hunger_bps,
        })
    }

    pub(super) fn counter_invitation(&self) -> Option<super::StreetCue> {
        use super::StreetCue;
        if !self.in_shop_front() {
            return None;
        }
        if self.counter_server().is_none() {
            return Some(StreetCue::Refused("糖酪茶果铺 · 掌柜不在柜前".into()));
        }
        if !self.available() {
            return Some(StreetCue::Refused("糖酪茶果铺 · 下马收势再问".into()));
        }
        (self.counter.phase == Sale::Ready).then_some(StreetCue::Counter {
            again: self.hero_build.pantry.lotus_receipts > 0,
        })
    }

    pub fn counter_prompt(&self) -> Option<(bool, String)> {
        if let Some(cue) = self.counter_invitation() {
            return Some(cue.keyboard());
        }
        let r = self.counter_report()?;
        let price = r.price_wen;
        let warning = matches!(r.phase, Sale::SoldOut | Sale::Unable | Sale::ShortOfCash);
        let line = match r.phase {
            Sale::Ready => return None,
            Sale::Align => "上前接酥 · 移步取消".into(),
            Sale::Thanks => {
                let action = if r.tasted {
                    "荷花酥入口"
                } else {
                    "接过荷花酥"
                };
                format!("{action} · −{price}文 · 第{}枚铺印", r.receipts)
            }
            Sale::ShortOfCash => format!("荷花酥 {price}文 · 盘缠不足"),
            _ => {
                let greeting = format!("张掌柜「{}」", r.spoken_zh?);
                if r.can_confirm {
                    format!("{greeting}   ［V］买荷花酥 {price}文 · 离柜作罢")
                } else {
                    greeting
                }
            }
        };
        Some((warning, line))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::ContentRegistry;
    const LOTUS: usize = PASTRY as usize;
    #[test]
    fn hud_quote_uses_current_stock_and_the_visible_price_window() {
        let mut s = station(42);
        assert!(s.counter_report().is_none());
        s.step(press());
        let r = s.counter_report().unwrap();
        assert_eq!(r.phase, Sale::Quote);
        assert!(!r.can_confirm);
        for _ in 0..PRICE_TICK {
            s.step(PlayerIntent::default())
        }
        let report = s.counter_report().unwrap();
        assert!(report.can_confirm);
        assert_eq!(report.price_wen, 38);
        s.hero_build.copper_wen = 37;
        let h = s.state_hash();
        let warning = s.counter_report().unwrap();
        assert_eq!(warning.phase, Sale::ShortOfCash);
        assert!(!warning.can_confirm);
        assert_eq!(warning.purse_wen, 37);
        assert!(s.counter_prompt().unwrap().0);
        assert_eq!(s.state_hash(), h);
        s.hero_build.copper_wen = 38;
        s.gastronomy.dish_stock[LOTUS] = 0;
        assert_eq!(s.counter_report().unwrap().phase, Sale::SoldOut);
        let before = ledger(&s);
        s.step(press());
        assert_eq!(s.counter.phase, Sale::SoldOut);
        assert_eq!(ledger(&s), before);
    }

    #[test]
    fn hud_last_sale_reports_payment_even_when_nothing_is_left() {
        let mut s = station(42);
        s.hero_build.copper_wen = 38;
        s.gastronomy.dish_stock[LOTUS] = 1;
        offered(&mut s);
        s.step(PlayerIntent::default());
        let r = s.counter_report().unwrap();
        assert_eq!(r.phase, Sale::Thanks);
        assert_eq!((r.purse_wen, r.receipts, r.remaining), (0, 1, 0));
        assert!(!r.can_confirm && !r.tasted);
        for _ in 0..TASTE_TICK {
            s.step(PlayerIntent::default())
        }
        assert!(s.counter_report().unwrap().tasted);
    }
    fn press() -> PlayerIntent {
        PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        }
    }
    fn station(seed: u64) -> SimWorld {
        let mut s = SimWorld::new(seed, 512, 96, &ContentRegistry::default());
        (s.player.x_mm, s.player.z_mm) = (qinghe::X - 347, 6450);
        s.step(PlayerIntent::default());
        assert!(s.counter_server().is_some(), "{:?}", s.confectioner());
        assert!(
            s.nearby_interact_prompt()
                .is_some_and(|(_, p)| p.contains("张掌柜"))
        );
        s
    }
    fn quote(s: &mut SimWorld) {
        s.step(press());
        assert_eq!(s.counter.phase, Sale::Quote);
        s.step(press());
        assert_eq!(s.counter.phase, Sale::Quote);
        for _ in 1..PRICE_TICK {
            s.step(PlayerIntent::default());
        }
        assert!(s.counter_prompt().unwrap().1.contains("38文"));
    }
    fn offered(s: &mut SimWorld) {
        let previous = s.hero_build.pantry.lotus_receipts;
        quote(s);
        s.step(press());
        assert_eq!(s.counter.phase, Sale::Align);
        for _ in 0..90 {
            let (x, z) = (s.player.x_mm, s.player.z_mm);
            s.step(PlayerIntent::default());
            let dist = (x - s.player.x_mm).pow(2) + (z - s.player.z_mm).pow(2);
            assert!(dist <= 29 * 29);
            if s.counter.phase == Sale::Handover {
                break;
            }
        }
        assert_eq!(s.counter.phase, Sale::Handover);
        assert_eq!((s.player.x_mm, s.player.z_mm), qinghe::CUSTOMER);
        for _ in 1..GIVE_TICK {
            s.step(PlayerIntent::default());
        }
        assert_eq!(s.counter.phase, Sale::Handover);
        assert_eq!(s.counter.elapsed, GIVE_TICK - 1);
        assert_eq!(s.hero_build.pantry.lotus_receipts, previous);
    }
    fn ledger(s: &SimWorld) -> (u32, u16, u32, u32, u64, u16) {
        (
            s.hero_build.copper_wen,
            s.gastronomy.dish_stock[LOTUS],
            s.gastronomy.guild_kitchen_copper,
            s.life_sim.yamen_tax_treasury_wen,
            s.gastronomy.dishes_served_total,
            s.hero_build.pantry.lotus_receipts,
        )
    }
    #[test]
    fn qinghe_character_import_preserves_live_accounts_and_rechecks_the_unpaid_edge() {
        let mut s = station(42);
        let before = s.export_save_snapshot();
        offered(&mut s);
        let unpaid = ledger(&s);
        // An invalid import is not a back door to cancel an order.
        let mut invalid = before.clone();
        invalid.world_seed ^= 1;
        let hash = s.state_hash();
        assert!(s.apply_save_snapshot(&invalid).is_err());
        assert_eq!(s.state_hash(), hash);
        s.apply_save_snapshot(&before).unwrap();
        assert_eq!(s.counter.phase, Sale::Ready);
        s.step(PlayerIntent::default());
        assert_eq!(ledger(&s), unpaid);
        offered(&mut s);
        s.step(PlayerIntent::default());
        let paid = ledger(&s);
        let stamp = s.export_save_snapshot();
        let tick = s.tick;
        let hunger = s.open_road.survival.hunger_bps;
        assert_eq!(paid.0 + 38, unpaid.0);
        assert_eq!(paid.5, 1);
        // Structurally valid so the player can still save into this slot.
        // Importing it here would refund the purchase and strand the tax.
        assert!(s.validate_save_snapshot(&before).is_ok());
        let hash = s.state_hash();
        let effects = (s.audio_queue.len(), s.counter);
        assert!(s.apply_save_snapshot(&before).unwrap_err().contains("铺印"));
        assert_eq!(s.state_hash(), hash);
        assert_eq!((s.audio_queue.len(), s.counter), effects);
        assert_eq!(ledger(&s), paid);
        assert_eq!(s.tick, tick);
        assert_eq!(s.open_road.survival.hunger_bps, hunger);
        s.apply_save_snapshot(&stamp).unwrap();
        assert_eq!(s.counter.phase, Sale::Ready);
        assert_eq!(ledger(&s), paid);
        let mut fresh = station(42);
        fresh.apply_save_snapshot(&before).unwrap();
        assert_eq!(fresh.hero_build.pantry.lotus_receipts, 0);
        fresh.apply_save_snapshot(&stamp).unwrap();
        assert_eq!(fresh.hero_build.pantry.lotus_receipts, 1);
        assert_eq!(fresh.gastronomy.dish_stock[LOTUS], unpaid.1);
        // Importing a character alone creates no settlement in this world.
        fresh.apply_save_snapshot(&before).unwrap();
        assert_eq!(fresh.hero_build.pantry.lotus_receipts, 0);
        // Load another stamp count into a new world. Its own next sale is
        // now stamp #2 and must close the boundary against the #1 slot.
        fresh.apply_save_snapshot(&stamp).unwrap();
        offered(&mut fresh);
        fresh.step(PlayerIntent::default());
        assert_eq!(fresh.hero_build.pantry.lotus_receipts, 2);
        assert!(fresh.apply_save_snapshot(&stamp).is_err());
    }

    #[test]
    fn qinghe_foley_requires_contact_payment_and_an_uninterrupted_bite() {
        use super::super::SimAudioKind::{CoinClink, PastryBite, PorcelainSlide};
        for leave in [false, true] {
            let mut s = station(42);
            offered(&mut s);
            s.step(PlayerIntent::default());
            assert!(s.counter_prompt().unwrap().1.contains("接过"));
            for i in 0..THANKS_TICKS {
                s.step(PlayerIntent {
                    move_z: if leave && i == 0 { 1000 } else { 0 },
                    ..Default::default()
                });
                if !leave && i + 1 == TASTE_TICK {
                    assert!(s.counter_prompt().unwrap().1.contains("入口"));
                }
            }
            let ticks = |kind| {
                s.audio_queue
                    .iter()
                    .filter(|x| x.kind == kind)
                    .map(|x| x.tick)
                    .collect::<Vec<_>>()
            };
            let paid = ticks(CoinClink);
            assert_eq!(paid.len(), 1);
            assert_eq!(
                ticks(PorcelainSlide),
                [paid[0] - u64::from(GIVE_TICK - SLIDE_TICK)]
            );
            if leave {
                assert!(ticks(PastryBite).is_empty());
            } else {
                assert_eq!(ticks(PastryBite), [paid[0] + u64::from(TASTE_TICK)]);
            }
        }
    }

    #[test]
    fn qinghe_cooking_and_buying_fill_the_same_reserves_only_on_success() {
        let cook = PlayerIntent {
            cook_song_dish: Some((PASTRY, 0)),
            ..Default::default()
        };
        for (have, supplies, expected) in [
            (5_300, 0, (5_300, 5_300)),
            (5_300, 1, (7_500, 5_700)),
            (9_900, 1, (10_000, 10_000)),
        ] {
            let mut s = station(42);
            s.open_road.survival.hunger_bps = have;
            s.open_road.survival.thirst_bps = have;
            for &(ing, _) in &SONG_MENU[LOTUS].ingredients {
                s.gastronomy.raw_stock[ing as usize] = supplies;
            }
            s.step(cook);
            let needs = &s.open_road.survival;
            assert_eq!((needs.hunger_bps, needs.thirst_bps), expected);
            let mut s = station(42);
            offered(&mut s);
            s.open_road.survival.hunger_bps = have;
            s.open_road.survival.thirst_bps = have;
            s.gastronomy.dish_stock[LOTUS] = supplies;
            s.step(PlayerIntent::default());
            let needs = &s.open_road.survival;
            assert_eq!((needs.hunger_bps, needs.thirst_bps), expected);
        }
    }

    #[test]
    fn qinghe_actual_purchase_pays_one_tax_and_remembers_customer_once() {
        for seed in [1, 42, 817] {
            let mut s = station(seed);
            let mut replay = station(seed);
            let copper = s.hero_build.copper_wen;
            offered(&mut s);
            offered(&mut replay);
            assert_eq!(s.hero_build.copper_wen, copper);
            for world in [&mut s, &mut replay] {
                world.open_road.survival.hunger_bps = 6400;
                world.open_road.survival.thirst_bps = 5800;
            }
            let (_, stock, guild, tax, meals, _) = ledger(&s);
            s.step(press());
            replay.step(press());
            assert_eq!(s.state_hash(), replay.state_hash());
            assert_eq!(s.counter.phase, Sale::Thanks);
            assert_eq!(
                ledger(&s),
                (copper - 38, stock - 1, guild + 37, tax + 1, meals + 1, 1)
            );
            let needs = &s.open_road.survival;
            // A simultaneous road tick can consume one food unit and two water units.
            assert!((8599..=8600).contains(&needs.hunger_bps));
            assert!((6198..=6200).contains(&needs.thirst_bps));
            for _ in 0..THANKS_TICKS {
                s.step(press());
            }
            assert_eq!(s.counter.phase, Sale::Ready);
            assert_eq!(s.hero_build.copper_wen, copper - 38);
            assert_eq!(s.hero_build.pantry.lotus_receipts, 1);
            assert!(s.counter_prompt().unwrap().1.contains("又来"));
            let saved = s.export_save_snapshot();
            s.step(press());
            let stock = s.gastronomy.dish_stock[LOTUS];
            s.apply_save_snapshot(&saved).unwrap();
            assert_eq!(s.counter, Counter::default());
            assert_eq!(s.gastronomy.dish_stock[LOTUS], stock);
            assert_eq!(s.hero_build.pantry.lotus_receipts, 1);
        }
    }

    fn paid_once() -> SimWorld {
        let mut s = station(42);
        assert!(s.pastry_plated());
        offered(&mut s);
        s.step(press());
        assert_eq!(s.counter.phase, Sale::Thanks);
        for _ in 0..THANKS_TICKS {
            assert!(!s.pastry_plated());
            s.step(PlayerIntent::default());
        }
        assert_eq!(s.counter, Counter::default());
        assert!(!s.pastry_plated());
        s
    }

    fn start_second(s: &mut SimWorld) {
        quote(s);
        assert!(!s.pastry_plated());
        s.step(press());
        for _ in 0..90 {
            if s.counter.phase != Sale::Align {
                break;
            }
            s.step(PlayerIntent::default());
        }
        assert_eq!(s.counter.phase, Sale::Replate);
        assert_eq!(s.counter.elapsed, 0);
    }

    #[test]
    fn qinghe_revisit_replates_after_confirmation_and_books_only_the_transfer() {
        let mut s = paid_once();
        // Other residents pay the same kitchen while we wait. Compare
        // with the same town and clock, without the second order.
        let mut control = paid_once();
        start_second(&mut s);
        catch_up(&mut control, s.tick);
        for t in 0..PREPARE_TICKS {
            assert_eq!(s.counter.phase, Sale::Replate);
            assert_eq!(s.pastry_plated(), t >= PLATE_TICK);
            assert_eq!(ledger(&s), ledger(&control));
            s.step(press());
            control.step(PlayerIntent::default());
        }
        for _ in 0..GIVE_TICK {
            assert_eq!(s.counter.phase, Sale::Handover);
            assert!(s.pastry_plated());
            assert_eq!(ledger(&s), ledger(&control));
            s.step(press());
            control.step(PlayerIntent::default());
        }
        let (money, stock, guild, tax, servings, stamps) = ledger(&control);
        assert_eq!(s.counter.phase, Sale::Thanks);
        assert!(!s.pastry_plated());
        assert_eq!(
            ledger(&s),
            (
                money - 38,
                stock - 1,
                guild + 37,
                tax + 1,
                servings + 1,
                stamps + 1
            )
        );
    }

    fn catch_up(control: &mut SimWorld, tick: u64) {
        for _ in control.tick..tick {
            control.step(PlayerIntent::default());
        }
        assert_eq!(control.tick, tick);
    }

    #[test]
    fn qinghe_cancelling_a_repeat_order_preserves_the_saucer_but_never_bills() {
        for until in [0, PLATE_TICK - 1, PLATE_TICK, PREPARE_TICKS + 16] {
            let mut s = paid_once();
            let mut control = paid_once();
            start_second(&mut s);
            for _ in 0..until {
                s.step(PlayerIntent::default());
            }
            s.step(PlayerIntent {
                move_z: 500,
                ..press()
            });
            assert_eq!(s.counter, Counter::default());
            assert_eq!(s.pastry_plated(), until >= PLATE_TICK);
            catch_up(&mut control, s.tick);
            let paid = ledger(&control);
            assert_eq!(ledger(&s), paid);
            let snap = s.export_save_snapshot();
            s.apply_save_snapshot(&snap).unwrap();
            assert_eq!(s.pastry_plated(), until >= PLATE_TICK);
            assert_eq!(ledger(&s), paid);
        }
        let mut s = paid_once();
        start_second(&mut s);
        let selected = s.counter.stock_at_pickup;
        assert!(selected > 1);
        s.gastronomy.dish_stock[LOTUS] -= 1;
        s.step(press());
        assert_eq!(s.counter.stock_at_pickup, selected);
        s.gastronomy.dish_stock[LOTUS] = 0;
        let paid = ledger(&s);
        s.step(press());
        assert_eq!(s.counter.phase, Sale::SoldOut);
        assert!(!s.pastry_plated());
        assert_eq!(paid, ledger(&s));
    }

    #[test]
    fn qinghe_one_step_releases_a_settled_sale_but_not_its_receipt() {
        let mut s = station(42);
        offered(&mut s);
        s.step(PlayerIntent::default());
        assert_eq!(s.counter.phase, Sale::Thanks);
        let paid = ledger(&s);
        s.step(PlayerIntent {
            move_z: 1000,
            ..press()
        });
        assert_eq!(s.counter, Counter::default());
        assert_eq!(ledger(&s), paid);
        assert!(s.in_shop_front());
    }

    #[test]
    fn qinghe_walkaway_or_interruption_even_on_the_transfer_tick_cannot_pay() {
        for reason in 0..10 {
            let mut s = station(42);
            offered(&mut s);
            let mut intent = PlayerIntent::default();
            match reason {
                0 => intent.move_x = 1000,
                1 => intent.cancel_charge = true,
                2 => intent.guard_held = true,
                3 => s.hitstop_ticks = 2,
                4 => s.agents.hp[s.counter.seller.unwrap()] = 0,
                5 => s.counter.seller = Some(usize::MAX),
                6 => s.gastronomy.dish_stock[LOTUS] = 0,
                7 => s.hero_build.copper_wen = 37,
                8 => s.hero_build.pantry.lotus_receipts = u16::MAX,
                _ => {
                    let snap = s.export_save_snapshot();
                    s.apply_save_snapshot(&snap).unwrap();
                }
            }
            let before = ledger(&s);
            s.step(intent);
            assert_ne!(s.counter.phase, Sale::Thanks);
            assert_eq!(ledger(&s), before, "cancel {reason}");
        }
    }
    #[test]
    fn qinghe_interrupt_honours_the_last_visible_confirmation() {
        for left in [2, 1] {
            let mut s = station(42);
            quote(&mut s);
            s.counter.elapsed = QUOTE_TICKS - left;
            assert!(s.counter_prompt().unwrap().1.contains("38文"));
            let before = ledger(&s);
            s.step(press());
            assert_eq!(s.counter.phase, Sale::Align, "remaining {left}");
            assert_eq!(ledger(&s), before);
        }
        let mut s = station(42);
        quote(&mut s);
        s.counter.elapsed = QUOTE_TICKS - 1;
        s.step(PlayerIntent::default());
        assert_eq!(s.counter.phase, Sale::Ready);
        s.step(press());
        assert_eq!(s.counter.phase, Sale::Quote);
    }

    #[test]
    fn qinghe_interrupt_stockout_during_handover_cancels_even_if_restocked() {
        let mut s = station(42);
        quote(&mut s);
        s.step(press());
        for _ in 0..90 {
            if s.counter.phase != Sale::Align {
                break;
            }
            s.step(PlayerIntent::default());
        }
        assert_eq!(s.counter.phase, Sale::Handover);
        for _ in 0..34 {
            s.step(PlayerIntent::default());
        }
        let before = ledger(&s);
        s.gastronomy.dish_stock[LOTUS] = 0;
        s.step(PlayerIntent::default());
        assert_eq!(s.counter.phase, Sale::SoldOut);
        s.gastronomy.dish_stock[LOTUS] = before.1;
        assert!(!s.pastry_plated());
        for _ in 0..THANKS_TICKS {
            s.step(PlayerIntent::default());
        }
        // Other residents can pay the same kitchen while we wait.
        let mut control = station(42);
        catch_up(&mut control, s.tick);
        assert_eq!(ledger(&s), ledger(&control));
        start_second(&mut s);
    }

    #[test]
    fn qinghe_interrupt_stockout_empties_a_newly_plated_serving() {
        let mut s = paid_once();
        start_second(&mut s);
        for _ in 0..PLATE_TICK {
            s.step(PlayerIntent::default());
        }
        assert!(s.pastry_plated());
        let before = ledger(&s);
        s.gastronomy.dish_stock[LOTUS] = 0;
        s.step(PlayerIntent::default());
        assert_eq!(s.counter.phase, Sale::SoldOut);
        s.gastronomy.dish_stock[LOTUS] = before.1;
        assert!(!s.pastry_plated());
        for _ in 0..THANKS_TICKS {
            s.step(PlayerIntent::default());
        }
        let mut control = paid_once();
        catch_up(&mut control, s.tick);
        assert_eq!(ledger(&s), ledger(&control));
        start_second(&mut s);
    }

    #[test]
    fn qinghe_offer_has_two_edges_and_expires() {
        let mut s = station(42);
        let mut idle = station(42);
        let before = s.hero_build.copper_wen;
        s.step(press());
        idle.step(PlayerIntent::default());
        assert_ne!(s.state_hash(), idle.state_hash());
        for _ in 0..QUOTE_TICKS {
            s.step(press().held_only());
        }
        assert_eq!(s.counter, Counter::default());
        assert_eq!(s.hero_build.copper_wen, before);
        assert_eq!(s.hero_build.pantry.lotus_receipts, 0);
        quote(&mut s);
        s.step(PlayerIntent {
            move_z: 1000,
            ..Default::default()
        });
        assert!(s.in_shop_front());
        assert_eq!(s.counter, Counter::default());
        assert_eq!(s.hero_build.copper_wen, before);
    }
    #[test]
    fn qinghe_negative_controls_reject_an_empty_shop_and_invalid_side() {
        let mut s = station(42);
        (s.player.x_mm, s.player.z_mm) = qinghe::WORK;
        let mut request = press();
        let event = s.take_order(&mut request);
        assert!(!event.asked && request.interact_pressed);
        (s.player.x_mm, s.player.z_mm) = qinghe::CUSTOMER;
        s.gastronomy.dish_stock[LOTUS] = 0;
        s.step(press());
        assert_eq!(s.counter.phase, Sale::SoldOut);
        let mut s = station(42);
        s.hero_build.copper_wen = 37;
        s.step(press());
        assert_eq!(s.counter.phase, Sale::ShortOfCash);
        let mut sparse = SimWorld::new(42, 256, 8, &ContentRegistry::default());
        sparse
            .life_sim
            .residents
            .truncate(usize::from(CONFECTIONER));
        (sparse.player.x_mm, sparse.player.z_mm) = qinghe::CUSTOMER;
        for _ in 0..=3_000 {
            sparse.step(press());
        }
        assert!(sparse.counter_server().is_none());
        assert_eq!(sparse.counter, Counter::default());
    }

    #[test]
    fn qinghe_baker_checks_the_shelf_and_returns_to_a_waiting_buyer() {
        for interrupt in [false, true] {
            let mut s = SimWorld::new(42, 512, 96, &ContentRegistry::default());
            let i = s.confectioner().unwrap().agent_idx;
            let mut last = qinghe::WORK;
            let mut reached = false;
            let mut returned = false;
            for _ in 0..300 {
                s.step(PlayerIntent::default());
                let pos = (s.agents.rel_x_mm[i], s.agents.rel_z_mm[i]);
                assert!(
                    (pos.0 - last.0).abs() + (pos.1 - last.1).abs() <= 30,
                    "{last:?} {pos:?}"
                );
                last = pos;
                if pos == qinghe::PREP && s.agents.yaw_u16[i] == qinghe::FACE_SHELF && !reached {
                    reached = true;
                    assert!(s.counter_server().is_none());
                    if interrupt {
                        (s.player.x_mm, s.player.z_mm) = qinghe::CUSTOMER;
                    }
                }
                if reached && s.counter_server() == Some(i) {
                    assert_eq!(pos, qinghe::WORK);
                    returned = true;
                    break;
                }
            }
            assert!(
                reached && returned,
                "station {last:?}, {:?}",
                s.confectioner()
            );
            if interrupt {
                quote(&mut s);
            }
        }
    }

    #[test]
    fn qinghe_shelf_work_consumes_real_ingredients_once_or_makes_nothing() {
        for stocked in [false, true] {
            let mut s = SimWorld::new(42, 512, 96, &ContentRegistry::default());
            let i = s.confectioner().unwrap().agent_idx;
            s.gastronomy.dish_stock[LOTUS] = 2;
            s.gastronomy.raw_stock.fill(if stocked { 55 } else { 0 });
            let recipe = SONG_MENU[LOTUS].ingredients;
            let mut expected = s.gastronomy.raw_stock;
            if stocked {
                for (item, n) in recipe {
                    expected[item as usize] -= u16::from(n);
                }
            }
            // Isolate production from other kitchens, their wages and diners.
            for r in &s.life_sim.residents {
                if r.agent_idx != i {
                    s.agents.ai_state[r.agent_idx] = crate::agents::AI_DEAD;
                }
            }
            for tick in 0..200 {
                s.life_sim
                    .step_tick(tick, 1, 1, &mut s.agents, &mut s.gastronomy, &mut s.rng);
                s.agents.rel_x_mm[i] += s.agents.vel_x_mm[i] / 60;
                s.agents.rel_z_mm[i] += s.agents.vel_z_mm[i] / 60;
            }
            assert_eq!(s.gastronomy.dish_stock[LOTUS], if stocked { 4 } else { 2 });
            assert_eq!(s.gastronomy.raw_stock, expected);
        }
    }

    #[test]
    fn qinghe_shopkeeper_has_one_assignment_and_walks_out_to_close_for_the_night() {
        for seed in [1, 42, 817] {
            let mut s = station(seed);
            let i = s.counter_server().unwrap();
            assert_eq!(s.confectioner().unwrap().name_zh, "张掌柜");
            assert!(
                s.supply_porters
                    .iter()
                    .all(|&(agent, _)| s.life_sim.resident_for_agent(agent).is_none())
            );
            let home = s.confectioner().unwrap().home_venue.pos_mm();
            quote(&mut s);
            for (hour, end) in [(6800, home), (1500, qinghe::WORK)] {
                s.solar_hour_bps = hour;
                let mut prev = (s.agents.rel_x_mm[i], s.agents.rel_z_mm[i]);
                let mut exit = false;
                for step in 0..470 {
                    s.step(PlayerIntent::default());
                    let now = (s.agents.rel_x_mm[i], s.agents.rel_z_mm[i]);
                    assert!(
                        (prev.0 - now.0).abs() + (prev.1 - now.1).abs() <= 30,
                        "{prev:?} -> {now:?}"
                    );
                    if (5100..=5900).contains(&now.1) {
                        assert!(now.0 >= qinghe::EXIT_X - 12);
                        exit = true;
                    }
                    if step == 0 {
                        assert!(s.counter_server().is_none());
                        assert_eq!(s.counter.phase, Sale::Ready);
                    }
                    prev = now;
                }
                assert!(exit, "{:?}", s.confectioner());
                assert_eq!(prev, end, "{:?}", s.confectioner());
                assert_eq!(s.counter_server(), (end == qinghe::WORK).then_some(i));
            }
            s.step(press());
            assert_eq!(s.counter.phase, Sale::Quote);
        }
    }

    #[test]
    fn qinghe_walk_from_the_regular_spawn_and_buy_from_each_side_of_the_service_window() {
        for (seed, offset) in [(1, -586), (42, 0), (817, 567)] {
            let mut s = SimWorld::new(seed, 512, 96, &ContentRegistry::default());
            let x = qinghe::X + offset;
            let start_hp = s.player.hp;
            let mut longest_step = 0;
            for t in 0..390 {
                let dx = x - s.player.x_mm;
                let vx = s.player.vel_x_mm.max(0);
                let brake_mm = ((i64::from(vx) * i64::from(vx)) / 30_000) as i32;
                let input = if (24..315).contains(&t) && dx > 20 && brake_mm + 20 < dx {
                    (dx / 2).clamp(140, 1000) as i16
                } else {
                    0
                };
                let start = s.player.x_mm;
                s.step(PlayerIntent {
                    move_x: input,
                    move_z: if t < 24 && s.player.z_mm < qinghe::STREET_Z {
                        550
                    } else if t >= 315 && s.player.z_mm > 6_430 {
                        -380
                    } else {
                        0
                    },
                    ..Default::default()
                });
                longest_step = longest_step.max((start - s.player.x_mm).abs());
            }
            assert!(longest_step <= 114);
            assert_eq!(s.player.hp, start_hp);
            assert!(
                (s.player.x_mm - x).abs() < 67,
                "{} {}",
                s.player.x_mm,
                s.player.z_mm
            );
            assert!(s.in_shop_front());
            offered(&mut s);
            s.step(PlayerIntent::default());
            assert_eq!(s.counter.phase, Sale::Thanks);
        }
    }

    #[test]
    fn qinghe_wine_court_defenders_still_engage_when_entered() {
        let mut s = SimWorld::new(42, 512, 96, &ContentRegistry::default());
        for _ in 0..210 {
            s.step(PlayerIntent::default());
        }
        assert_eq!(s.player.hp, s.player.max_hp);
        assert_eq!(s.boss_telegraphs_fired, 0);
        assert!(s.nearest_awake_boss(18_500).is_none());
        let r = s.confectioner().unwrap();
        assert_eq!(
            s.npc_display_title(r.agent_idx),
            Some((r.role_zh, "张掌柜"))
        );
        (s.player.x_mm, s.player.z_mm) = (460, 5_550);
        let boss = s.nearest_awake_boss(18_500).expect("inside the yard");
        s.player.z_mm = qinghe::STREET_Z;
        assert!(s.nearest_awake_boss(18_500).is_none());
        let i = boss.idx as usize;
        let previous = s.agents.ai_state[i];
        s.agents.ai_state[i] = crate::agents::AI_CHASE;
        assert_eq!(s.nearest_awake_boss(18_500).unwrap().idx, boss.idx);
        s.agents.ai_state[i] = previous;
        s.player.z_mm = 5_550;
        for _ in 0..140 {
            s.step(PlayerIntent::default());
        }
        assert!(s.boss_telegraphs_fired > 0);
        assert!(s.player.hp < s.player.max_hp);
    }
}
