//! M92 — Seasonal Song Tavern Banquet & Imperial Culinary Tournament (`御宴食神大会`).
//!
//! Pure fixed-point deterministic state machine (ZERO floats, ZERO SceneTree, `RngService` streams
//! only, `StateHash` wired) uniting:
//! - **M90 Interactive Song Culinary Mastery** (`CulinaryMasteryState` dish plating & freshness),
//! - **M89 Companion Squad Synergy** (`林晚 青霜净切 +600 bps`, `苏书生 焦尾雅韵 +550 bps`,
//!   `展捕头 御厨护材 +500 bps`),
//! - **M60 Four-Season Northern Song Festivals** across 3 iconic regional tournament venues:
//!   1. `QingheWinehouseFeast` (`清河酒楼 · 春茗乡宴`) — Critic: `钱学士`
//!   2. `BianjingFanlouGrandCup` (`汴京樊楼 · 中秋御宴`) — Critic: `尚食局冯提举`
//!   3. `LinanWestLakeLotusGala` (`临安西湖 · 荷风斗茶宴`) — Critic: `两浙陆茶仙`
//!
//! Each tournament runs 3 judged courses (`开胃冷盘 → 压轴主菜 → 斗茶收官`) and awards
//! deterministic `BanquetTrophyRank`, copper purses (`800..=2,400` wen), tavern reputation boosts,
//! and rare heirloom spice / cookware artifacts (`heirloom_bitmask` across 3 unique Song treasures!).

use crate::{
    companion_squad::{CompanionId, CompanionSquadState},
    culinary_mastery::{CulinaryMasteryState, REGIONAL_SPECIALTY_COUNT, REGIONAL_SPECIALTY_DISHES},
    gastronomy::GastronomyState,
    weather::SongSeason,
};
use jianghu_core::{
    hash::StateHasher,
    rng::{RngService, RngStreamId},
};

/// Regional Song Banquet Tournament venue (`0..=2`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BanquetVenueId {
    #[default]
    QingheWinehouseFeast = 0,
    BianjingFanlouGrandCup = 1,
    LinanWestLakeLotusGala = 2,
}

impl BanquetVenueId {
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::BianjingFanlouGrandCup,
            2 => Self::LinanWestLakeLotusGala,
            _ => Self::QingheWinehouseFeast,
        }
    }

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::QingheWinehouseFeast => "清河酒楼 · 春茗乡宴",
            Self::BianjingFanlouGrandCup => "汴京樊楼 · 中秋御宴",
            Self::LinanWestLakeLotusGala => "临安西湖 · 荷风斗茶宴",
        }
    }

    pub const fn critic_name_zh(self) -> &'static str {
        match self {
            Self::QingheWinehouseFeast => "苏门钱学士",
            Self::BianjingFanlouGrandCup => "尚食局冯提举",
            Self::LinanWestLakeLotusGala => "两浙陆茶仙",
        }
    }

    /// Preferred specialty dish indices (`0..=5` from `CULINARY_SPECIALTIES`) granting critic-theme synergy.
    pub const fn preferred_dishes(self) -> [u8; 2] {
        match self {
            Self::QingheWinehouseFeast => [0, 1],   // 蟹酿橙 / 东坡焖肉
            Self::BianjingFanlouGrandCup => [2, 5], // 汴京莲花酥 / 塞外胡枣炙羊
            Self::LinanWestLakeLotusGala => [3, 4], // 建盏七汤点茶 / 蜀锦麻婆豆腐
        }
    }

    /// Preferred Song season giving an extra seasonal harvest freshness bonus (`+350 bps`).
    pub const fn festival_season(self) -> SongSeason {
        match self {
            Self::QingheWinehouseFeast => SongSeason::Spring,
            Self::BianjingFanlouGrandCup => SongSeason::Autumn,
            Self::LinanWestLakeLotusGala => SongSeason::Summer,
        }
    }

    pub const fn heirloom_name_zh(self) -> &'static str {
        match self {
            Self::QingheWinehouseFeast => "西域番红花御香匣",
            Self::BianjingFanlouGrandCup => "大宋玄铁龙纹御厨勺",
            Self::LinanWestLakeLotusGala => "汝窑天青冰裂斗茶盏",
        }
    }
}

/// Active phase inside a 3-course Song Banquet Tournament match.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum BanquetMatchPhase {
    #[default]
    Idle = 0,
    Course1Appetizer = 1,
    Course2MainDish = 2,
    Course3TeaFinale = 3,
    Awarded = 4,
}

impl BanquetMatchPhase {
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Idle => "未开席",
            Self::Course1Appetizer => "头道 · 江南冷馔",
            Self::Course2MainDish => "二道 · 猛火压轴",
            Self::Course3TeaFinale => "三道 · 七汤斗茶",
            Self::Awarded => "御榜揭晓 · 颁赐奇香",
        }
    }
}

/// Final tournament verdict tier based on 3-course average score (`0..=10_000` bps).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum BanquetTrophyRank {
    #[default]
    None = 0,
    TownshipLaurel = 1,  // >= 5_800 bps (乡宴嘉奖)
    PrefectureSpoon = 2, // >= 7_400 bps (州府金勺)
    ImperialChef = 3,    // >= 8_600 bps (御宴食神)
}

impl BanquetTrophyRank {
    pub const fn from_score_bps(score_bps: u16) -> Self {
        if score_bps >= 8_600 {
            Self::ImperialChef
        } else if score_bps >= 7_400 {
            Self::PrefectureSpoon
        } else {
            Self::TownshipLaurel
        }
    }

    pub const fn title_zh(self) -> &'static str {
        match self {
            Self::None => "待赛",
            Self::TownshipLaurel => "乡宴嘉奖",
            Self::PrefectureSpoon => "州府金勺",
            Self::ImperialChef => "御宴食神",
        }
    }
}

/// Deterministic payout returned upon completing Course 3 & receiving the critic tribunal verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BanquetVerdictOutcome {
    pub venue: BanquetVenueId,
    pub rank: BanquetTrophyRank,
    pub avg_score_bps: u16,
    pub copper_prize: u32,
    pub rep_gain_bps: u16,
    pub heirloom_unlocked: bool,
    pub heirloom_name_zh: &'static str,
    pub log_zh: String,
}

/// Persistent deterministic state for M92 Seasonal Song Banquet Tournaments.
#[derive(Clone, Debug)]
pub struct BanquetTournamentState {
    pub venue: BanquetVenueId,
    pub phase: BanquetMatchPhase,
    pub course_scores_bps: [u16; 3],
    pub last_companion_bonus_bps: u16,
    pub last_rank: BanquetTrophyRank,
    pub last_avg_score_bps: u16,
    pub tournaments_completed: u32,
    pub imperial_titles_won: u32,
    /// Bitmask over the 3 venues (`b0=Qinghe, b1=Bianjing, b2=Linan`) whose rare heirloom trophy was won.
    pub heirloom_bitmask: u8,
    pub visual_celebration_ticks: u16,
    pub last_verdict_zh: String,
}

impl Default for BanquetTournamentState {
    fn default() -> Self {
        Self::new()
    }
}

impl BanquetTournamentState {
    pub fn new() -> Self {
        Self {
            venue: BanquetVenueId::QingheWinehouseFeast,
            phase: BanquetMatchPhase::Idle,
            course_scores_bps: [0; 3],
            last_companion_bonus_bps: 0,
            last_rank: BanquetTrophyRank::None,
            last_avg_score_bps: 0,
            tournaments_completed: 0,
            imperial_titles_won: 0,
            heirloom_bitmask: 0,
            visual_celebration_ticks: 0,
            last_verdict_zh: "御宴食神大会筹备就绪 · 按 [Ctrl+B] 开席迎宾并携侠侣斗味".to_owned(),
        }
    }

    pub fn step_tick(&mut self) {
        if self.visual_celebration_ticks > 0 {
            self.visual_celebration_ticks -= 1;
        }
    }

    pub fn heirlooms_collected(&self) -> u32 {
        self.heirloom_bitmask.count_ones()
    }

    /// Computes total fixed-point companion synergy bonus (`0..=1,650` bps) from active M89 squad members.
    pub fn companion_synergy_bps(squad: &CompanionSquadState) -> u16 {
        let mut bonus: u16 = 0;
        for m in &squad.members {
            if !m.recruited {
                continue;
            }
            bonus = bonus.saturating_add(match m.id {
                CompanionId::LinWan => 600,     // 青霜净切: knife precision
                CompanionId::SuShusheng => 550, // 焦尾雅韵: guqin recital ambiance
                CompanionId::ZhanButou => 500,  // 御厨护材: cold-chain spice guard
            });
        }
        bonus
    }

    /// Starts a fresh 3-course Song Banquet Tournament at `venue`.
    pub fn open_tournament(&mut self, venue: BanquetVenueId) -> String {
        self.venue = venue;
        self.phase = BanquetMatchPhase::Course1Appetizer;
        self.course_scores_bps = [0; 3];
        self.visual_celebration_ticks = 90;
        let msg = format!(
            "【御宴开席 · {}】主评「{}」登座！三道佳肴品评开始，携侠侣助阵可获风雅加成！",
            venue.name_zh(),
            venue.critic_name_zh()
        );
        self.last_verdict_zh = msg.clone();
        msg
    }

    /// Presents a dish for the active course (`Course1..=Course3`). When Course 3 finishes,
    /// returns `Ok((course_log, Some(final_verdict)))`.
    pub fn serve_course(
        &mut self,
        dish_idx: u8,
        season: SongSeason,
        culinary: &mut CulinaryMasteryState,
        gastronomy: &GastronomyState,
        squad: &CompanionSquadState,
        rng: &mut RngService,
    ) -> Result<(String, Option<BanquetVerdictOutcome>), &'static str> {
        let course_idx = match self.phase {
            BanquetMatchPhase::Course1Appetizer => 0usize,
            BanquetMatchPhase::Course2MainDish => 1usize,
            BanquetMatchPhase::Course3TeaFinale => 2usize,
            _ => return Err("尚未开席，请先进入御宴大会开席！"),
        };
        let spec = &REGIONAL_SPECIALTY_DISHES[(dish_idx as usize) % REGIONAL_SPECIALTY_COUNT];
        // Base culinary craftsmanship: blends player's culinary reputation + cold-chain freshness + wok mastery
        let p_idx = spec.primary_ing as usize;
        let s_idx = spec.secondary_ing as usize;
        let fresh_bps = ((u32::from(gastronomy.freshness_bps[p_idx])
            + u32::from(gastronomy.freshness_bps[s_idx]))
            / 2)
        .clamp(5_000, 10_000) as u16;
        let rep_bonus = culinary.tavern_reputation_bps / 10; // up to +1,000 bps
        let base_craft: u32 = 5_200 + u32::from(fresh_bps) / 8 + u32::from(rep_bonus);
        let comp_bonus = Self::companion_synergy_bps(squad);
        self.last_companion_bonus_bps = comp_bonus;

        let pref = self.venue.preferred_dishes();
        let theme_bonus: u32 = if dish_idx == pref[0] || dish_idx == pref[1] {
            800
        } else {
            200
        };
        let season_bonus: u32 = if season == self.venue.festival_season() {
            350
        } else {
            100
        };
        let critic_roll = rng.stream(RngStreamId::Encounter).range_i32(-220, 320);
        let raw_score = (base_craft as i32
            + i32::from(comp_bonus)
            + theme_bonus as i32
            + season_bonus as i32
            + critic_roll)
            .clamp(4_800, 9_950) as u16;
        self.course_scores_bps[course_idx] = raw_score;
        self.visual_celebration_ticks = 120;

        let course_log = format!(
            "【{}】呈上「{}」· {}评定 {}.{}分（侠侣助阵 +{}分）",
            self.phase.name_zh(),
            spec.name_zh,
            self.venue.critic_name_zh(),
            raw_score / 100,
            (raw_score % 100) / 10,
            comp_bonus / 100
        );

        if course_idx < 2 {
            self.phase = if course_idx == 0 {
                BanquetMatchPhase::Course2MainDish
            } else {
                BanquetMatchPhase::Course3TeaFinale
            };
            self.last_verdict_zh = course_log.clone();
            return Ok((course_log, None));
        }

        // Course 3 complete -> finalize tribunal verdict & heirloom spice trophy!
        let avg_bps = ((u32::from(self.course_scores_bps[0])
            + u32::from(self.course_scores_bps[1])
            + u32::from(self.course_scores_bps[2]))
            / 3) as u16;
        let rank = BanquetTrophyRank::from_score_bps(avg_bps);
        self.phase = BanquetMatchPhase::Awarded;
        self.last_rank = rank;
        self.last_avg_score_bps = avg_bps;
        self.tournaments_completed = self.tournaments_completed.saturating_add(1);
        if rank == BanquetTrophyRank::ImperialChef {
            self.imperial_titles_won = self.imperial_titles_won.saturating_add(1);
        }
        let bit = 1u8 << (self.venue as u8);
        let heirloom_unlocked =
            (self.heirloom_bitmask & bit) == 0 && rank >= BanquetTrophyRank::PrefectureSpoon;
        if heirloom_unlocked {
            self.heirloom_bitmask |= bit;
        }
        let copper_prize: u32 = match rank {
            BanquetTrophyRank::ImperialChef => 2_400,
            BanquetTrophyRank::PrefectureSpoon => 1_500,
            _ => 800,
        };
        let rep_gain_bps: u16 = match rank {
            BanquetTrophyRank::ImperialChef => 1_200,
            BanquetTrophyRank::PrefectureSpoon => 750,
            _ => 400,
        };
        culinary.tavern_reputation_bps = culinary
            .tavern_reputation_bps
            .saturating_add(rep_gain_bps)
            .min(10_000);
        let heirloom_name = self.venue.heirloom_name_zh();
        let final_log = if heirloom_unlocked {
            format!(
                "【御宴揭榜 · {}】均分 {}.{}分 荣膺「{}」！赏银 {}文，御赐奇珍「{}」({}/3)！",
                self.venue.name_zh(),
                avg_bps / 100,
                (avg_bps % 100) / 10,
                rank.title_zh(),
                copper_prize,
                heirloom_name,
                self.heirlooms_collected(),
            )
        } else {
            format!(
                "【御宴揭榜 · {}】均分 {}.{}分 荣膺「{}」！赏银 {}文，酒楼声望跃升至 {}%！",
                self.venue.name_zh(),
                avg_bps / 100,
                (avg_bps % 100) / 10,
                rank.title_zh(),
                copper_prize,
                culinary.tavern_reputation_bps / 100,
            )
        };
        self.last_verdict_zh = final_log.clone();
        let outcome = BanquetVerdictOutcome {
            venue: self.venue,
            rank,
            avg_score_bps: avg_bps,
            copper_prize,
            rep_gain_bps,
            heirloom_unlocked,
            heirloom_name_zh: heirloom_name,
            log_zh: final_log,
        };
        Ok((course_log, Some(outcome)))
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.venue as u8)
            .u8(self.phase as u8)
            .u32(u32::from(self.course_scores_bps[0]))
            .u32(u32::from(self.course_scores_bps[1]))
            .u32(u32::from(self.course_scores_bps[2]))
            .u32(u32::from(self.last_companion_bonus_bps))
            .u8(self.last_rank as u8)
            .u32(u32::from(self.last_avg_score_bps))
            .u32(self.tournaments_completed)
            .u32(self.imperial_titles_won)
            .u8(self.heirloom_bitmask)
            .u32(u32::from(self.visual_celebration_ticks));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::hash::StateHash;
    use jianghu_world::WorldRegionId;

    #[test]
    fn m92_three_course_banquet_tournament_awards_trophy_and_heirloom_loot() {
        let mut rng = RngService::new(92_001);
        let mut bt = BanquetTournamentState::new();
        let mut cul = CulinaryMasteryState::new();
        let gastro = GastronomyState::new();
        let squad = CompanionSquadState::new(0, 0, WorldRegionId::QingheTown);

        bt.open_tournament(BanquetVenueId::QingheWinehouseFeast);
        assert_eq!(bt.phase, BanquetMatchPhase::Course1Appetizer);

        let (_, fin1) = bt
            .serve_course(0, SongSeason::Spring, &mut cul, &gastro, &squad, &mut rng)
            .expect("course 1");
        assert!(fin1.is_none());
        assert_eq!(bt.phase, BanquetMatchPhase::Course2MainDish);

        let (_, fin2) = bt
            .serve_course(1, SongSeason::Spring, &mut cul, &gastro, &squad, &mut rng)
            .expect("course 2");
        assert!(fin2.is_none());
        assert_eq!(bt.phase, BanquetMatchPhase::Course3TeaFinale);

        let (_, fin3) = bt
            .serve_course(3, SongSeason::Spring, &mut cul, &gastro, &squad, &mut rng)
            .expect("course 3");
        let out = fin3.expect("final verdict on course 3");
        assert_eq!(bt.phase, BanquetMatchPhase::Awarded);
        assert_eq!(bt.tournaments_completed, 1);
        assert!(
            out.avg_score_bps >= 8_600,
            "full 3-companion spring synergy should earn ImperialChef, got {}",
            out.avg_score_bps
        );
        assert_eq!(out.rank, BanquetTrophyRank::ImperialChef);
        assert!(out.heirloom_unlocked);
        assert_eq!(bt.heirlooms_collected(), 1);
        assert_eq!(out.copper_prize, 2_400);
    }

    #[test]
    fn m92_companion_synergy_and_critic_preference_boost_verdict_deterministically() {
        let squad_full = CompanionSquadState::new(0, 0, WorldRegionId::QingheTown);
        assert_eq!(
            BanquetTournamentState::companion_synergy_bps(&squad_full),
            1_650
        );

        let mut squad_solo = CompanionSquadState::new(0, 0, WorldRegionId::QingheTown);
        for m in &mut squad_solo.members {
            m.recruited = false;
        }
        assert_eq!(
            BanquetTournamentState::companion_synergy_bps(&squad_solo),
            0
        );

        let mut rng_a = RngService::new(92_002);
        let mut rng_b = RngService::new(92_002);
        let mut bt_full = BanquetTournamentState::new();
        let mut bt_solo = BanquetTournamentState::new();
        let mut cul_a = CulinaryMasteryState::new();
        let mut cul_b = CulinaryMasteryState::new();
        let gastro = GastronomyState::new();

        bt_full.open_tournament(BanquetVenueId::LinanWestLakeLotusGala);
        bt_solo.open_tournament(BanquetVenueId::LinanWestLakeLotusGala);

        bt_full
            .serve_course(
                3,
                SongSeason::Summer,
                &mut cul_a,
                &gastro,
                &squad_full,
                &mut rng_a,
            )
            .unwrap();
        bt_solo
            .serve_course(
                3,
                SongSeason::Summer,
                &mut cul_b,
                &gastro,
                &squad_solo,
                &mut rng_b,
            )
            .unwrap();
        assert!(
            bt_full.course_scores_bps[0] > bt_solo.course_scores_bps[0] + 1_000,
            "active 3-companion synergy must significantly lift judge score"
        );
    }

    #[test]
    fn m92_all_three_venues_and_heirloom_bitmask_complete() {
        let mut rng = RngService::new(92_003);
        let mut bt = BanquetTournamentState::new();
        let mut cul = CulinaryMasteryState::new();
        let gastro = GastronomyState::new();
        let squad = CompanionSquadState::new(0, 0, WorldRegionId::QingheTown);

        for (v_idx, venue) in [
            BanquetVenueId::QingheWinehouseFeast,
            BanquetVenueId::BianjingFanlouGrandCup,
            BanquetVenueId::LinanWestLakeLotusGala,
        ]
        .into_iter()
        .enumerate()
        {
            bt.open_tournament(venue);
            let pref = venue.preferred_dishes();
            for &dish in &[pref[0], pref[1], pref[0]] {
                bt.serve_course(
                    dish,
                    venue.festival_season(),
                    &mut cul,
                    &gastro,
                    &squad,
                    &mut rng,
                )
                .unwrap();
            }
            assert_eq!(bt.heirlooms_collected(), (v_idx + 1) as u32);
        }
        assert_eq!(bt.heirloom_bitmask, 0b111);
        assert_eq!(bt.tournaments_completed, 3);
    }

    #[test]
    fn m92_state_hash_bit_exact_across_replays() {
        let run = || {
            let mut rng = RngService::new(92_004);
            let mut bt = BanquetTournamentState::new();
            let mut cul = CulinaryMasteryState::new();
            let gastro = GastronomyState::new();
            let squad = CompanionSquadState::new(0, 0, WorldRegionId::QingheTown);
            bt.open_tournament(BanquetVenueId::BianjingFanlouGrandCup);
            for dish in [2u8, 5, 3] {
                let _ = bt.serve_course(
                    dish,
                    SongSeason::Autumn,
                    &mut cul,
                    &gastro,
                    &squad,
                    &mut rng,
                );
                bt.step_tick();
            }
            let mut h = StateHash::builder();
            bt.hash_into(&mut h);
            h.finish()
        };
        assert_eq!(run(), run());
    }
}
