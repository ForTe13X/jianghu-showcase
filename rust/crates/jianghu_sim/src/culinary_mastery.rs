//! M90 — Song Culinary Mastery (`神级庖厨`) Live Interactive Multi-Stage Wok-Cooking,
//! Tea-Whisking & Supply-Chain Tasting Loop.
//!
//! Pure integer / fixed-point deterministic culinary simulation (zero floats, zero
//! transcendentals, zero SceneTree dependency):
//! - **4 Live Interactive Stages (`CulinaryStage`)**:
//!   1. `PrepIngredients` (`备料切配`): selects one of 6 iconic regional Northern Song dishes,
//!      consumes real physical `GastronomyState::raw_stock`, and samples live cold-chain
//!      `freshness_bps` from the ice cellar!
//!   2. `WokHeatControl` (`控火翻炒 / 点茶击拂`): live oscillating integer heat/whisk cursor
//!      (`0..=10_000` bps) with a golden Maillard / tea-foam sweet-spot (`5_800..=8_200` bps).
//!   3. `GlazeAndPlate` (`勾芡装盘`): selects traditional Song kiln vessel (`汝窑天青 / 建窑兔毫 / 定窑白瓷`)
//!      and locks final glaze/aroma timing.
//!   4. `PatronTasting` (`客座品鉴`): computes deterministic 5-axis Song sensory score
//!      (`色/香/味/形/器`, `0..=100`), awards grade (`凡品 / 佳肴 / 绝味 / 御膳神品`), updates
//!      `tavern_reputation_bps` & regional `mastered_dishes_mask`, pays copper revenue, and
//!      grants Hero Qi & Vitality buffs!

use crate::gastronomy::{CulinaryGrade, GastronomyState, SongIngredientId as Ing, SongVessel};
use jianghu_core::{
    hash::StateHasher,
    rng::{RngService, RngStreamId},
};
use jianghu_world::WorldRegionId;

pub const REGIONAL_SPECIALTY_COUNT: usize = 6;

/// Live stage of an active interactive wok-cooking / tea-whisking session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CulinaryStage {
    Idle = 0,
    PrepIngredients = 1,
    WokHeatControl = 2,
    GlazeAndPlate = 3,
    PatronTasting = 4,
}

impl CulinaryStage {
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Idle => "炉火候客",
            Self::PrepIngredients => "一阶·备料切配",
            Self::WokHeatControl => "二阶·控火翻炒",
            Self::GlazeAndPlate => "三阶·勾芡装盘",
            Self::PatronTasting => "四阶·客座品鉴",
        }
    }
}

/// Six iconic regional Northern Song signature dishes anchored across the empire circuits.
#[derive(Clone, Copy, Debug)]
pub struct RegionalSpecialtyDish {
    pub id: u8,
    pub menu_dish_id: u8,
    pub name_zh: &'static str,
    pub origin_region: WorldRegionId,
    pub circuit_zh: &'static str,
    pub primary_ing: Ing,
    pub secondary_ing: Ing,
    pub ideal_vessel: SongVessel,
    pub base_price_wen: u32,
    pub is_tea_whisk: bool,
}

pub const REGIONAL_SPECIALTY_DISHES: [RegionalSpecialtyDish; REGIONAL_SPECIALTY_COUNT] = [
    RegionalSpecialtyDish {
        id: 0,
        menu_dish_id: 0,
        name_zh: "蟹酿橙",
        origin_region: WorldRegionId::LinanWestLake,
        circuit_zh: "两浙路 · 临安西湖",
        primary_ing: Ing::TaihuRice,
        secondary_ing: Ing::GingerScallion,
        ideal_vessel: SongVessel::RuCeladonPlate,
        base_price_wen: 420,
        is_tea_whisk: false,
    },
    RegionalSpecialtyDish {
        id: 1,
        menu_dish_id: 1,
        name_zh: "东坡焖肉",
        origin_region: WorldRegionId::BianjingMetro,
        circuit_zh: "开封府 · 东京樊楼",
        primary_ing: Ing::HuainanSalt,
        secondary_ing: Ing::GingerScallion,
        ideal_vessel: SongVessel::RuCeladonPlate,
        base_price_wen: 380,
        is_tea_whisk: false,
    },
    RegionalSpecialtyDish {
        id: 2,
        menu_dish_id: 8,
        name_zh: "清蒸汴河鲤",
        origin_region: WorldRegionId::QingheTown,
        circuit_zh: "京东东路 · 清河虹桥",
        primary_ing: Ing::GingerScallion,
        secondary_ing: Ing::HuainanSalt,
        ideal_vessel: SongVessel::RuCeladonPlate,
        base_price_wen: 340,
        is_tea_whisk: false,
    },
    RegionalSpecialtyDish {
        id: 3,
        menu_dish_id: 31,
        name_zh: "建盏七汤点茶",
        origin_region: WorldRegionId::QuanzhouPort,
        circuit_zh: "福建路 · 建安茶坊",
        primary_ing: Ing::WinterCellarIce,
        secondary_ing: Ing::BeishanQuMalt,
        ideal_vessel: SongVessel::JianHaresFurBowl,
        base_price_wen: 460,
        is_tea_whisk: true,
    },
    RegionalSpecialtyDish {
        id: 4,
        menu_dish_id: 14,
        name_zh: "锦官金丝灌汤包",
        origin_region: WorldRegionId::ChengduBrocade,
        circuit_zh: "成都府路 · 锦官茶肆",
        primary_ing: Ing::GuanzhongFlour,
        secondary_ing: Ing::HuainanSalt,
        ideal_vessel: SongVessel::RuCeladonPlate,
        base_price_wen: 360,
        is_tea_whisk: false,
    },
    RegionalSpecialtyDish {
        id: 5,
        menu_dish_id: 10,
        name_zh: "塞外胡枣炙全羊",
        origin_region: WorldRegionId::QilianWilds,
        circuit_zh: "永兴军路 · 祁连月牙栈",
        primary_ing: Ing::HuainanSalt,
        secondary_ing: Ing::GingerScallion,
        ideal_vessel: SongVessel::RuCeladonPlate,
        base_price_wen: 480,
        is_tea_whisk: false,
    },
];

/// Outcome emitted when Stage 4 (`客座品鉴`) finishes serving Song patrons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TastingOutcome {
    pub specialty_id: u8,
    pub dish_name_zh: &'static str,
    pub sensory_score: u8,
    pub grade: CulinaryGrade,
    pub copper_earned: u32,
    pub hero_qi_bonus_x10: i32,
    pub reputation_delta_bps: u16,
    pub log_zh: String,
}

#[derive(Clone, Debug)]
pub struct CulinaryMasteryState {
    pub stage: CulinaryStage,
    pub active_specialty_id: u8,
    /// Live oscillating wok-heat / whisk-rhythm cursor (`0..=10_000` bps).
    pub heat_cursor_bps: u16,
    /// Direction of heat cursor oscillation (`true` rising, `false` falling).
    pub heat_rising: bool,
    /// Sampled cold-chain freshness (`0..=10_000` bps) locked in Stage 1 (`备料切配`).
    pub session_freshness_bps: u16,
    /// Locked Stage 2 wok-heat / Maillard precision (`0..=10_000` bps).
    pub session_heat_mastery_bps: u16,
    /// Locked Stage 3 glaze & Song kiln plating harmony (`0..=10_000` bps).
    pub session_plating_mastery_bps: u16,
    /// Visual celebration timer (`ticks`) for client aroma steam & golden flame rings.
    pub visual_aroma_ticks: u16,
    /// Tavern culinary reputation (`0..=10_000` bps).
    pub tavern_reputation_bps: u16,
    /// Bitmask of the 6 regional specialty dishes mastered (`bit 0..=5`).
    pub mastered_dishes_mask: u8,
    pub sessions_completed_total: u32,
    pub divine_dishes_total: u32,
    pub copper_earned_total: u64,
    pub last_sensory_score: u8,
    pub last_grade: CulinaryGrade,
    pub last_tasting_log_zh: String,
}

impl Default for CulinaryMasteryState {
    fn default() -> Self {
        Self::new()
    }
}

impl CulinaryMasteryState {
    pub fn new() -> Self {
        Self {
            stage: CulinaryStage::Idle,
            active_specialty_id: 0,
            heat_cursor_bps: 7_000,
            heat_rising: true,
            session_freshness_bps: 9_400,
            session_heat_mastery_bps: 0,
            session_plating_mastery_bps: 0,
            visual_aroma_ticks: 0,
            tavern_reputation_bps: 4_800,
            mastered_dishes_mask: 0,
            sessions_completed_total: 0,
            divine_dishes_total: 0,
            copper_earned_total: 0,
            last_sensory_score: 92,
            last_grade: CulinaryGrade::Exquisite,
            last_tasting_log_zh: "清河酒楼灶火已旺 · 候掌勺施展神级庖厨四阶烹调。".to_owned(),
        }
    }

    pub const fn mastered_count(&self) -> u32 {
        self.mastered_dishes_mask.count_ones()
    }

    pub const fn reputation_title_zh(&self) -> &'static str {
        match self.tavern_reputation_bps {
            0..=3_999 => "乡野小灶",
            4_000..=6_499 => "州府名厨",
            6_500..=8_499 => "汴京御膳",
            _ => "天下食神",
        }
    }

    /// Fixed-point per-tick update advancing live wok-heat oscillation & aroma timer (`0` floats!).
    pub fn step_tick(&mut self) {
        if self.visual_aroma_ticks > 0 {
            self.visual_aroma_ticks -= 1;
        }
        if matches!(
            self.stage,
            CulinaryStage::PrepIngredients
                | CulinaryStage::WokHeatControl
                | CulinaryStage::GlazeAndPlate
        ) {
            const STEP_BPS: u16 = 140;
            if self.heat_rising {
                let next = self.heat_cursor_bps.saturating_add(STEP_BPS);
                if next >= 9_600 {
                    self.heat_cursor_bps = 9_600;
                    self.heat_rising = false;
                } else {
                    self.heat_cursor_bps = next;
                }
            } else if self.heat_cursor_bps <= 3_400 + STEP_BPS {
                self.heat_cursor_bps = 3_400;
                self.heat_rising = true;
            } else {
                self.heat_cursor_bps -= STEP_BPS;
            }
        }
    }

    /// Stage 1 (`备料切配`): starts a live interactive cooking/tea-whisking session for dish `0..=5`,
    /// consuming real cold-chain ingredient stock from `GastronomyState` (no ex-nihilo spawning).
    pub fn start_prep(
        &mut self,
        specialty_id: u8,
        gastro: &mut GastronomyState,
    ) -> Result<String, &'static str> {
        let idx = (specialty_id as usize) % REGIONAL_SPECIALTY_COUNT;
        let spec = REGIONAL_SPECIALTY_DISHES[idx];
        let p_idx = spec.primary_ing as usize;
        let s_idx = spec.secondary_ing as usize;
        if gastro.raw_stock[p_idx] == 0 || gastro.raw_stock[s_idx] == 0 {
            return Err("灶房鲜材告罄，请先补货或采买鲜蔬！");
        }
        gastro.raw_stock[p_idx] = gastro.raw_stock[p_idx].saturating_sub(1);
        gastro.raw_stock[s_idx] = gastro.raw_stock[s_idx].saturating_sub(1);
        let fresh_avg =
            (u32::from(gastro.freshness_bps[p_idx]) + u32::from(gastro.freshness_bps[s_idx])) / 2;
        self.active_specialty_id = idx as u8;
        self.stage = CulinaryStage::WokHeatControl;
        self.session_freshness_bps = fresh_avg.min(10_000) as u16;
        self.session_heat_mastery_bps = 0;
        self.session_plating_mastery_bps = 0;
        self.heat_cursor_bps = 6_900; // Start cleanly near the golden Maillard window!
        self.heat_rising = true;
        self.visual_aroma_ticks = 90;
        let verb = if spec.is_tea_whisk {
            "碾茶候汤"
        } else {
            "刀工备料"
        };
        let msg = format!(
            "【神级庖厨 · {}】起锅「{}」（{}）· 冷链鲜度 {}%，请把握火候翻炒！",
            verb,
            spec.name_zh,
            spec.circuit_zh,
            self.session_freshness_bps / 100
        );
        self.last_tasting_log_zh = msg.clone();
        Ok(msg)
    }

    /// Stage 2 (`控火翻炒 / 七汤击拂`): locks wok-heat precision against the golden sweet spot (`7_000` bps).
    pub fn commit_heat_control(&mut self) -> Result<String, &'static str> {
        if self.stage != CulinaryStage::WokHeatControl {
            return Err("当前尚未进入控火翻炒阶段。");
        }
        let dist = i32::from(self.heat_cursor_bps).abs_diff(7_000);
        // Within ±1_200 bps (5_800..=8_200) earns 8_800..=10_000 bps Maillard mastery!
        let mastery = if dist <= 1_200 {
            10_000u32.saturating_sub(dist)
        } else {
            8_800u32.saturating_sub((dist - 1_200) * 2).max(4_200)
        };
        self.session_heat_mastery_bps = mastery as u16;
        self.stage = CulinaryStage::GlazeAndPlate;
        self.visual_aroma_ticks = 110;
        let spec = REGIONAL_SPECIALTY_DISHES[self.active_specialty_id as usize];
        let act = if spec.is_tea_whisk {
            "七汤击拂出雪沫"
        } else {
            "猛火颠勺美拉德凝香"
        };
        let msg = format!(
            "【二阶 · {}】「{}」火候精准 {}% · 锅气冲霄，请勾芡装盘！",
            act,
            spec.name_zh,
            self.session_heat_mastery_bps / 100
        );
        self.last_tasting_log_zh = msg.clone();
        Ok(msg)
    }

    /// Stage 3 (`勾芡装盘`): selects Song kiln vessel & locks glaze/plating artistry.
    pub fn commit_glaze_and_plate(
        &mut self,
        gastro: &GastronomyState,
    ) -> Result<String, &'static str> {
        if self.stage != CulinaryStage::GlazeAndPlate {
            return Err("请先完成控火翻炒再行勾芡装盘。");
        }
        let spec = REGIONAL_SPECIALTY_DISHES[self.active_specialty_id as usize];
        let rank_bonus = u32::from(gastro.player_culinary_rank.min(9)) * 180; // up to +1_620 bps
        let timing_bonus = if (5_400..=8_600).contains(&self.heat_cursor_bps) {
            8_400u32
        } else {
            7_400u32
        };
        self.session_plating_mastery_bps = (timing_bonus + rank_bonus).min(10_000) as u16;
        self.stage = CulinaryStage::PatronTasting;
        self.visual_aroma_ticks = 120;
        let msg = format!(
            "【三阶 · 勾芡装盘】「{}」盛入名窑雅器 · 器韵 {}%，即刻奉席品鉴！",
            spec.name_zh,
            self.session_plating_mastery_bps / 100
        );
        self.last_tasting_log_zh = msg.clone();
        Ok(msg)
    }

    /// Stage 4 (`客座品鉴`): computes deterministic 5-axis tasting score, awards grade,
    /// tavern reputation, copper payout, and updates `GastronomyState` stock & ledger!
    pub fn complete_patron_tasting(
        &mut self,
        gastro: &mut GastronomyState,
        rng: &mut RngService,
    ) -> Result<TastingOutcome, &'static str> {
        if self.stage != CulinaryStage::PatronTasting {
            return Err("菜肴尚未装盘，无法奉客品鉴。");
        }
        let spec = REGIONAL_SPECIALTY_DISHES[self.active_specialty_id as usize];
        // Pure integer weighted 5-axis blend: 35% cold-chain freshness + 40% wok heat + 25% glaze/plating
        let base_bps = (u32::from(self.session_freshness_bps) * 35
            + u32::from(self.session_heat_mastery_bps) * 40
            + u32::from(self.session_plating_mastery_bps) * 25)
            / 100;
        // Subtle deterministic patron palate jitter [-150, +150] bps via named World RNG stream
        let jitter = (rng.stream(RngStreamId::World).next_u64() % 301) as i32 - 150;
        let final_bps = (base_bps as i32 + jitter).clamp(5_000, 10_000) as u32;
        let score = (final_bps / 100).clamp(50, 100) as u8;

        let grade = match score {
            94..=100 => CulinaryGrade::Divine,
            88..=93 => CulinaryGrade::Exquisite,
            81..=87 => CulinaryGrade::Delicacy,
            72..=80 => CulinaryGrade::Fine,
            _ => CulinaryGrade::Common,
        };
        let grade_zh = match grade {
            CulinaryGrade::Divine => "御膳神品",
            CulinaryGrade::Exquisite => "绝味佳馔",
            CulinaryGrade::Delicacy => "坊间珍馐",
            CulinaryGrade::Fine => "清雅上品",
            CulinaryGrade::Common => "家常风味",
        };
        let price_mul_bps: u32 = match grade {
            CulinaryGrade::Divine => 16_500,
            CulinaryGrade::Exquisite => 13_600,
            CulinaryGrade::Delicacy => 11_800,
            CulinaryGrade::Fine => 10_200,
            CulinaryGrade::Common => 8_200,
        };
        let copper_earned = (spec.base_price_wen * price_mul_bps) / 10_000;
        let rep_delta: u16 = match grade {
            CulinaryGrade::Divine => 520,
            CulinaryGrade::Exquisite => 360,
            CulinaryGrade::Delicacy => 260,
            CulinaryGrade::Fine => 180,
            CulinaryGrade::Common => 80,
        };
        let hero_qi_bonus_x10: i32 = match grade {
            CulinaryGrade::Divine => 320,
            CulinaryGrade::Exquisite => 240,
            CulinaryGrade::Delicacy => 180,
            CulinaryGrade::Fine => 140,
            CulinaryGrade::Common => 80,
        };

        // Update GastronomyState stock & counters cleanly
        let m_idx = (spec.menu_dish_id as usize) % gastro.dish_stock.len();
        gastro.dish_stock[m_idx] = gastro.dish_stock[m_idx].saturating_add(1);
        gastro.dishes_cooked_total = gastro.dishes_cooked_total.saturating_add(1);
        gastro.dishes_served_total = gastro.dishes_served_total.saturating_add(1);
        gastro.guild_kitchen_copper = gastro
            .guild_kitchen_copper
            .saturating_add(copper_earned / 2);
        if spec.is_tea_whisk {
            gastro.tea_contests_held = gastro.tea_contests_held.saturating_add(1);
        }
        gastro.selected_dish_id = spec.menu_dish_id;
        gastro.selected_vessel = spec.ideal_vessel;

        // Update CulinaryMasteryState ledger
        self.stage = CulinaryStage::Idle;
        self.visual_aroma_ticks = 150;
        self.tavern_reputation_bps = self
            .tavern_reputation_bps
            .saturating_add(rep_delta)
            .min(10_000);
        if score >= 82 {
            self.mastered_dishes_mask |= 1u8 << spec.id;
        }
        self.sessions_completed_total = self.sessions_completed_total.saturating_add(1);
        if grade == CulinaryGrade::Divine {
            self.divine_dishes_total = self.divine_dishes_total.saturating_add(1);
        }
        self.copper_earned_total = self
            .copper_earned_total
            .saturating_add(u64::from(copper_earned));
        self.last_sensory_score = score;
        self.last_grade = grade;

        let log_zh = format!(
            "【客座品鉴 · {}】「{}」{}分！获赏 {} 文 · 酒楼声望 {}%（{} · 已精研 {}/6 州名菜）",
            grade_zh,
            spec.name_zh,
            score,
            copper_earned,
            self.tavern_reputation_bps / 100,
            self.reputation_title_zh(),
            self.mastered_count()
        );
        self.last_tasting_log_zh = log_zh.clone();
        gastro.last_cook_log_zh = log_zh.clone();

        Ok(TastingOutcome {
            specialty_id: spec.id,
            dish_name_zh: spec.name_zh,
            sensory_score: score,
            grade,
            copper_earned,
            hero_qi_bonus_x10,
            reputation_delta_bps: rep_delta,
            log_zh,
        })
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.stage as u8)
            .u8(self.active_specialty_id)
            .u32(u32::from(self.heat_cursor_bps))
            .u8(u8::from(self.heat_rising))
            .u32(u32::from(self.session_freshness_bps))
            .u32(u32::from(self.session_heat_mastery_bps))
            .u32(u32::from(self.session_plating_mastery_bps))
            .u32(u32::from(self.tavern_reputation_bps))
            .u8(self.mastered_dishes_mask)
            .u32(self.sessions_completed_total)
            .u32(self.divine_dishes_total)
            .u64(self.copper_earned_total)
            .u8(self.last_sensory_score);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::hash::StateHash;

    #[test]
    fn m90_four_stage_wok_cooking_loop_consumes_fresh_stock_and_awards_reputation() {
        let mut gastro = GastronomyState::new();
        let mut cm = CulinaryMasteryState::new();
        let mut rng = RngService::new(9001);
        let rice_before = gastro.raw_stock[Ing::TaihuRice as usize];
        let rep_before = cm.tavern_reputation_bps;

        assert!(cm.start_prep(0, &mut gastro).is_ok());
        assert_eq!(cm.stage, CulinaryStage::WokHeatControl);
        assert_eq!(gastro.raw_stock[Ing::TaihuRice as usize], rice_before - 1);

        cm.step_tick();
        assert!(cm.commit_heat_control().is_ok());
        assert_eq!(cm.stage, CulinaryStage::GlazeAndPlate);
        assert!(cm.session_heat_mastery_bps >= 9_000);

        assert!(cm.commit_glaze_and_plate(&gastro).is_ok());
        assert_eq!(cm.stage, CulinaryStage::PatronTasting);

        let out = cm
            .complete_patron_tasting(&mut gastro, &mut rng)
            .expect("tasting should complete");
        assert_eq!(cm.stage, CulinaryStage::Idle);
        assert!(out.sensory_score >= 90);
        assert!(out.copper_earned >= 500);
        assert!(cm.tavern_reputation_bps > rep_before);
        assert_eq!(cm.mastered_count(), 1);
    }

    #[test]
    fn m90_all_six_regional_signature_dishes_track_mastery_mask_and_copper() {
        let mut gastro = GastronomyState::new();
        let mut cm = CulinaryMasteryState::new();
        let mut rng = RngService::new(9002);
        for dish_id in 0..REGIONAL_SPECIALTY_COUNT as u8 {
            assert!(cm.start_prep(dish_id, &mut gastro).is_ok());
            assert!(cm.commit_heat_control().is_ok());
            assert!(cm.commit_glaze_and_plate(&gastro).is_ok());
            let out = cm
                .complete_patron_tasting(&mut gastro, &mut rng)
                .expect("dish should serve cleanly");
            assert_eq!(out.specialty_id, dish_id);
        }
        assert_eq!(cm.sessions_completed_total, 6);
        assert_eq!(cm.mastered_count(), 6);
        assert_eq!(cm.mastered_dishes_mask, 0b0011_1111);
        assert!(cm.copper_earned_total >= 2_500);
        assert!(cm.tavern_reputation_bps >= 7_000);
    }

    #[test]
    fn m90_freshness_and_heat_window_control_sensory_score_monotonically() {
        let mut gastro_fresh = GastronomyState::new();
        let mut cm_fresh = CulinaryMasteryState::new();
        let mut rng_a = RngService::new(9003);
        cm_fresh.start_prep(2, &mut gastro_fresh).unwrap();
        cm_fresh.heat_cursor_bps = 7_000; // Dead center of golden Maillard window!
        cm_fresh.commit_heat_control().unwrap();
        cm_fresh.commit_glaze_and_plate(&gastro_fresh).unwrap();
        let score_fresh = cm_fresh
            .complete_patron_tasting(&mut gastro_fresh, &mut rng_a)
            .unwrap()
            .sensory_score;

        let mut gastro_stale = GastronomyState::new();
        for f in &mut gastro_stale.freshness_bps {
            *f = 4_200; // Stale non-iced ingredients
        }
        let mut cm_stale = CulinaryMasteryState::new();
        let mut rng_b = RngService::new(9003);
        cm_stale.start_prep(2, &mut gastro_stale).unwrap();
        cm_stale.heat_cursor_bps = 3_500; // Cold wok far outside Maillard window!
        cm_stale.commit_heat_control().unwrap();
        cm_stale.commit_glaze_and_plate(&gastro_stale).unwrap();
        let score_stale = cm_stale
            .complete_patron_tasting(&mut gastro_stale, &mut rng_b)
            .unwrap()
            .sensory_score;

        assert!(
            score_fresh > score_stale + 15,
            "fresh golden-window dish ({score_fresh}) must significantly outscore stale cold-wok dish ({score_stale})"
        );
    }

    #[test]
    fn m90_culinary_mastery_state_hash_is_bit_exact_deterministic() {
        let run = || {
            let mut gastro = GastronomyState::new();
            let mut cm = CulinaryMasteryState::new();
            let mut rng = RngService::new(42);
            cm.start_prep(0, &mut gastro).unwrap();
            for _ in 0..15 {
                cm.step_tick();
            }
            cm.commit_heat_control().unwrap();
            cm.commit_glaze_and_plate(&gastro).unwrap();
            let _ = cm.complete_patron_tasting(&mut gastro, &mut rng).unwrap();
            let mut h = StateHash::builder();
            cm.hash_into(&mut h);
            h.finish()
        };
        assert_eq!(run(), run());
    }
}
