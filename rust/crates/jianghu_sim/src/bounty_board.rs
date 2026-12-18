//! M95 — Dynamic Imperial Bounty, Merchant Guild & Maritime Commission Board
//! (`御榜悬赏 · 行商海舶委任榜`).
//!
//! Pure fixed-point deterministic reducer (zero floats, zero SceneTree, all rotations driven
//! exclusively by `RngService::encounter`, hashed cleanly into `SimWorld::state_hash`):
//! - Maintains 4 simultaneous Northern Song Yamen & Merchant Guild commission slots across
//!   4 distinct archetypes (`ConvoyEscort`, `TombBossBounty`, `ImperialBanquetOrder`,
//!   `MaritimeTariffCharter`), tiered across `Copper`, `Silver`, `Gold`, and `ImperialJade`.
//! - Supports explicit accept (`0..=3`), field objective progress (`10..=13`), purse & guild
//!   reputation claim + deterministic replacement rotation (`20..=23`), full board refresh (`30`),
//!   plus passive cross-system coupling when the player completes banquets, tomb runs, or convoys.

use jianghu_core::{RngService, RngStreamId, StateHasher};
use jianghu_world::WorldRegionId;

/// Fixed count of live posted commissions on the Imperial Bounty Notice Board.
pub const BOUNTY_SLOT_COUNT: usize = 4;

/// Archetype of a Northern Song Imperial Yamen or Merchant Guild commission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BountyKind {
    /// Grand Canal & Post-Road escort warrant (`漕运押镖`).
    ConvoyEscort = 0,
    /// Subterranean tomb & outlaw warlord bounty (`秘窟伏魔`).
    TombBossBounty = 1,
    /// Imperial Pantry culinary banquet decree (`尚食御膳`).
    ImperialBanquetOrder = 2,
    /// Maritime Silk Road tariff & porcelain charter (`市舶海商`).
    MaritimeTariffCharter = 3,
}

impl BountyKind {
    pub const ALL: [Self; 4] = [
        Self::ConvoyEscort,
        Self::TombBossBounty,
        Self::ImperialBanquetOrder,
        Self::MaritimeTariffCharter,
    ];

    pub const fn from_u8(v: u8) -> Self {
        match v % 4 {
            0 => Self::ConvoyEscort,
            1 => Self::TombBossBounty,
            2 => Self::ImperialBanquetOrder,
            _ => Self::MaritimeTariffCharter,
        }
    }

    pub const fn name_en(self) -> &'static str {
        match self {
            Self::ConvoyEscort => "Grand Canal Escort",
            Self::TombBossBounty => "Crypt Warlord Warrant",
            Self::ImperialBanquetOrder => "Imperial Pantry Decree",
            Self::MaritimeTariffCharter => "Maritime Silk Charter",
        }
    }

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::ConvoyEscort => "漕运押镖令",
            Self::TombBossBounty => "秘窟伏魔榜",
            Self::ImperialBanquetOrder => "尚食御膳令",
            Self::MaritimeTariffCharter => "市舶海商契",
        }
    }

    pub const fn glyph(self) -> &'static str {
        match self {
            Self::ConvoyEscort => "镖",
            Self::TombBossBounty => "剿",
            Self::ImperialBanquetOrder => "宴",
            Self::MaritimeTariffCharter => "舶",
        }
    }
}

/// Difficulty & reward tier of a posted commission (`铜/银/金/御玉`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BountyRank {
    Copper = 0,
    Silver = 1,
    Gold = 2,
    ImperialJade = 3,
}

impl BountyRank {
    pub const fn from_u8(v: u8) -> Self {
        match v % 4 {
            0 => Self::Copper,
            1 => Self::Silver,
            2 => Self::Gold,
            _ => Self::ImperialJade,
        }
    }

    pub const fn label_en(self) -> &'static str {
        match self {
            Self::Copper => "Copper",
            Self::Silver => "Silver",
            Self::Gold => "Gold",
            Self::ImperialJade => "Imperial",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Copper => "铜牌",
            Self::Silver => "银牌",
            Self::Gold => "金牌",
            Self::ImperialJade => "御玉",
        }
    }

    pub const fn reward_mult_bps(self) -> u32 {
        match self {
            Self::Copper => 10_000,
            Self::Silver => 13_500,
            Self::Gold => 17_500,
            Self::ImperialJade => 22_500,
        }
    }
}

/// Lifecycle stage of a single commission contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BountyStatus {
    Open = 0,
    Active = 1,
    ReadyToClaim = 2,
}

impl BountyStatus {
    pub const fn label_en(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Active => "Active",
            Self::ReadyToClaim => "Ready",
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Open => "待揭",
            Self::Active => "行中",
            Self::ReadyToClaim => "可领",
        }
    }
}

/// Single deterministic Northern Song Imperial Bounty or Merchant Guild Commission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BountyContract {
    pub contract_id: u32,
    pub kind: BountyKind,
    pub rank: BountyRank,
    pub target_region: WorldRegionId,
    pub status: BountyStatus,
    pub progress_cur: u8,
    pub progress_req: u8,
    pub reward_wen: u32,
    pub reward_rep_bps: u16,
}

/// Outcome returned by `BountyBoardState` reducer transitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BountyActionOutcome {
    pub changed: bool,
    pub slot: u8,
    pub credited_wen: u32,
    pub credited_rep_bps: u16,
    pub status_msg_en: &'static str,
}

/// Authoritative Imperial Bounty & Merchant Guild Commission Board state.
#[derive(Clone, Debug)]
pub struct BountyBoardState {
    pub contracts: [BountyContract; BOUNTY_SLOT_COUNT],
    pub active_slot: Option<u8>,
    pub next_contract_id: u32,
    pub completed_total: u32,
    pub total_bounty_wen: u32,
    pub guild_reputation_bps: u16,
    pub board_refresh_epoch: u32,
    pub visual_seal_flash_ticks: u16,
}

impl BountyBoardState {
    /// Seeds all 4 initial imperial commission slots deterministically from `RngService`.
    pub fn new(rng: &mut RngService) -> Self {
        let mut state = Self {
            contracts: [BountyContract {
                contract_id: 1,
                kind: BountyKind::ConvoyEscort,
                rank: BountyRank::Copper,
                target_region: WorldRegionId::JingdezhenKiln,
                status: BountyStatus::Open,
                progress_cur: 0,
                progress_req: 2,
                reward_wen: 320,
                reward_rep_bps: 400,
            }; BOUNTY_SLOT_COUNT],
            active_slot: None,
            next_contract_id: 1,
            completed_total: 0,
            total_bounty_wen: 0,
            guild_reputation_bps: 1_200, // Starting 12.0% Junior Guild Clerk standing
            board_refresh_epoch: 1,
            visual_seal_flash_ticks: 0,
        };
        for slot in 0..BOUNTY_SLOT_COUNT {
            state.contracts[slot] = state.roll_contract(BountyKind::from_u8(slot as u8), rng);
        }
        state
    }

    fn roll_contract(&mut self, kind: BountyKind, rng: &mut RngService) -> BountyContract {
        let cid = self.next_contract_id;
        self.next_contract_id = self.next_contract_id.saturating_add(1);
        let r0 = rng.stream(RngStreamId::Encounter).next_u32();
        let r1 = rng.stream(RngStreamId::Encounter).next_u32();

        // Guild standing unlocks higher-tier imperial gold & jade commissions deterministically
        let max_tier: u32 = if self.guild_reputation_bps >= 6_000 {
            4
        } else if self.guild_reputation_bps >= 3_000 {
            3
        } else {
            2
        };
        let rank = BountyRank::from_u8((r0 % max_tier) as u8);

        let target_region = match kind {
            BountyKind::ConvoyEscort => match r1 % 5 {
                0 => WorldRegionId::JingdezhenKiln,
                1 => WorldRegionId::YangzhouCanal,
                2 => WorldRegionId::WuchangYellowCrane,
                3 => WorldRegionId::BianheCanalLock,
                _ => WorldRegionId::ChengduBrocade,
            },
            BountyKind::TombBossBounty => match r1 % 5 {
                0 => WorldRegionId::YanyunPass,
                1 => WorldRegionId::HuashanPrecipice,
                2 => WorldRegionId::SongshanShaolin,
                3 => WorldRegionId::ZigongSaltWell,
                _ => WorldRegionId::JianmenPass,
            },
            BountyKind::ImperialBanquetOrder => match r1 % 5 {
                0 => WorldRegionId::QingheTown,
                1 => WorldRegionId::BianjingMetro,
                2 => WorldRegionId::LinanWestLake,
                3 => WorldRegionId::LuzhouTeaPost,
                _ => WorldRegionId::LushanWhiteDeer,
            },
            BountyKind::MaritimeTariffCharter => match r1 % 5 {
                0 => WorldRegionId::QuanzhouPort,
                1 => WorldRegionId::GuangzhouFanfang,
                2 => WorldRegionId::BaidiThreeGorges,
                3 => WorldRegionId::CangzhouSaltGranary,
                _ => WorldRegionId::SuzhouPeachTerrace,
            },
        };

        let (base_wen, base_rep, req): (u32, u32, u8) = match kind {
            BountyKind::ConvoyEscort => (320, 400, 2),
            BountyKind::TombBossBounty => (480, 550, 2),
            BountyKind::ImperialBanquetOrder => (380, 450, 2),
            BountyKind::MaritimeTariffCharter => (440, 500, 2),
        };
        let mult = rank.reward_mult_bps();
        let reward_wen = (base_wen * mult) / 10_000;
        let reward_rep_bps = ((base_rep * mult) / 10_000).min(1_500) as u16;

        BountyContract {
            contract_id: cid,
            kind,
            rank,
            target_region,
            status: BountyStatus::Open,
            progress_cur: 0,
            progress_req: req,
            reward_wen,
            reward_rep_bps,
        }
    }

    /// Accepts an `Open` commission in `slot` (`0..4`), activating it for field tracking.
    pub fn accept_slot(&mut self, slot: usize) -> BountyActionOutcome {
        if slot >= BOUNTY_SLOT_COUNT {
            return BountyActionOutcome {
                changed: false,
                slot: 0,
                credited_wen: 0,
                credited_rep_bps: 0,
                status_msg_en: "Invalid bounty slot",
            };
        }
        let c = &mut self.contracts[slot];
        if c.status != BountyStatus::Open {
            self.active_slot = Some(slot as u8);
            return BountyActionOutcome {
                changed: false,
                slot: slot as u8,
                credited_wen: 0,
                credited_rep_bps: 0,
                status_msg_en: "Bounty already accepted",
            };
        }
        c.status = BountyStatus::Active;
        self.active_slot = Some(slot as u8);
        self.visual_seal_flash_ticks = 60;
        BountyActionOutcome {
            changed: true,
            slot: slot as u8,
            credited_wen: 0,
            credited_rep_bps: 0,
            status_msg_en: "Imperial commission sealed & accepted",
        }
    }

    /// Advances an `Active` commission by `delta` steps, transitioning to `ReadyToClaim` once filled.
    pub fn record_progress(&mut self, slot: usize, delta: u8) -> BountyActionOutcome {
        if slot >= BOUNTY_SLOT_COUNT || delta == 0 {
            return BountyActionOutcome {
                changed: false,
                slot: 0,
                credited_wen: 0,
                credited_rep_bps: 0,
                status_msg_en: "Invalid bounty progress",
            };
        }
        let c = &mut self.contracts[slot];
        if c.status != BountyStatus::Active {
            return BountyActionOutcome {
                changed: false,
                slot: slot as u8,
                credited_wen: 0,
                credited_rep_bps: 0,
                status_msg_en: "Contract not active",
            };
        }
        c.progress_cur = c.progress_cur.saturating_add(delta).min(c.progress_req);
        if c.progress_cur >= c.progress_req {
            c.status = BountyStatus::ReadyToClaim;
            self.visual_seal_flash_ticks = 90;
            BountyActionOutcome {
                changed: true,
                slot: slot as u8,
                credited_wen: 0,
                credited_rep_bps: 0,
                status_msg_en: "Commission objective complete - return to claim purse",
            }
        } else {
            BountyActionOutcome {
                changed: true,
                slot: slot as u8,
                credited_wen: 0,
                credited_rep_bps: 0,
                status_msg_en: "Commission objective progressed",
            }
        }
    }

    /// Passive cross-system hook: advances any active contract matching `kind` by 1 step.
    pub fn note_matching_activity(&mut self, kind: BountyKind) -> bool {
        let mut any = false;
        for slot in 0..BOUNTY_SLOT_COUNT {
            if self.contracts[slot].kind == kind
                && self.contracts[slot].status == BountyStatus::Active
            {
                let out = self.record_progress(slot, 1);
                any |= out.changed;
            }
        }
        any
    }

    /// Claims a `ReadyToClaim` contract, paying out Wen & Guild Reputation and rotating a fresh warrant.
    pub fn claim_slot(&mut self, slot: usize, rng: &mut RngService) -> BountyActionOutcome {
        if slot >= BOUNTY_SLOT_COUNT {
            return BountyActionOutcome {
                changed: false,
                slot: 0,
                credited_wen: 0,
                credited_rep_bps: 0,
                status_msg_en: "Invalid bounty claim slot",
            };
        }
        let c = self.contracts[slot];
        if c.status != BountyStatus::ReadyToClaim {
            return BountyActionOutcome {
                changed: false,
                slot: slot as u8,
                credited_wen: 0,
                credited_rep_bps: 0,
                status_msg_en: "Commission not ready to claim",
            };
        }
        self.completed_total = self.completed_total.saturating_add(1);
        self.total_bounty_wen = self.total_bounty_wen.saturating_add(c.reward_wen);
        self.guild_reputation_bps = self
            .guild_reputation_bps
            .saturating_add(c.reward_rep_bps)
            .min(10_000);
        self.contracts[slot] = self.roll_contract(c.kind, rng);
        if self.active_slot == Some(slot as u8) {
            self.active_slot = self
                .contracts
                .iter()
                .position(|x| x.status != BountyStatus::Open)
                .map(|i| i as u8);
        }
        self.visual_seal_flash_ticks = 120;
        BountyActionOutcome {
            changed: true,
            slot: slot as u8,
            credited_wen: c.reward_wen,
            credited_rep_bps: c.reward_rep_bps,
            status_msg_en: "Imperial purse & guild reputation awarded",
        }
    }

    /// Refreshes all currently `Open` slots deterministically (leaves `Active`/`ReadyToClaim` untouched!).
    pub fn refresh_open_slots(&mut self, rng: &mut RngService) -> u8 {
        let mut refreshed = 0u8;
        for slot in 0..BOUNTY_SLOT_COUNT {
            if self.contracts[slot].status == BountyStatus::Open {
                let kind = BountyKind::from_u8(slot as u8);
                self.contracts[slot] = self.roll_contract(kind, rng);
                refreshed += 1;
            }
        }
        if refreshed > 0 {
            self.board_refresh_epoch = self.board_refresh_epoch.saturating_add(1);
            self.visual_seal_flash_ticks = 60;
        }
        refreshed
    }

    /// Returns the number of currently active or ready-to-claim commissions.
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.contracts
            .iter()
            .filter(|c| c.status != BountyStatus::Open)
            .count()
    }

    /// Returns the Guild Standing title in EN + ZH based on `guild_reputation_bps`.
    #[must_use]
    pub const fn standing_title(&self) -> (&'static str, &'static str) {
        if self.guild_reputation_bps >= 8_000 {
            ("Imperial Envoy", "御前特使")
        } else if self.guild_reputation_bps >= 5_000 {
            ("Grand Commissioner", "市舶总判")
        } else if self.guild_reputation_bps >= 2_500 {
            ("Guild Warden", "行商掌令")
        } else {
            ("Board Runner", "揭榜游侠")
        }
    }

    /// Advances transient visual flash timer cleanly on every 60 Hz sim tick.
    pub fn step_tick(&mut self) {
        self.visual_seal_flash_ticks = self.visual_seal_flash_ticks.saturating_sub(1);
    }

    /// Deterministically hashes full Bounty Board state into `SimWorld::state_hash`.
    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u32(self.next_contract_id)
            .u32(self.completed_total)
            .u32(self.total_bounty_wen)
            .u32(u32::from(self.guild_reputation_bps))
            .u32(self.board_refresh_epoch)
            .u8(self.active_slot.unwrap_or(255));
        for c in &self.contracts {
            h.u32(c.contract_id)
                .u8(c.kind as u8)
                .u8(c.rank as u8)
                .u8(c.target_region as u8)
                .u8(c.status as u8)
                .u8(c.progress_cur)
                .u8(c.progress_req)
                .u32(c.reward_wen)
                .u32(u32::from(c.reward_rep_bps));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m95_bounty_lifecycle_accept_progress_claim_credits_and_rotates() {
        let mut rng = RngService::new(9501);
        let mut board = BountyBoardState::new(&mut rng);
        assert_eq!(board.completed_total, 0);
        assert_eq!(board.active_count(), 0);
        let id0 = board.contracts[0].contract_id;
        let expected_wen = board.contracts[0].reward_wen;
        let rep_before = board.guild_reputation_bps;

        // 1. Accept slot 0
        let a = board.accept_slot(0);
        assert!(a.changed);
        assert_eq!(board.contracts[0].status, BountyStatus::Active);
        assert_eq!(board.active_slot, Some(0));

        // 2. Progress 1/2 -> still Active, then 2/2 -> ReadyToClaim
        assert!(board.record_progress(0, 1).changed);
        assert_eq!(board.contracts[0].status, BountyStatus::Active);
        assert!(board.record_progress(0, 1).changed);
        assert_eq!(board.contracts[0].status, BountyStatus::ReadyToClaim);

        // 3. Claim purse & reputation -> rotates fresh warrant with new contract_id
        let cl = board.claim_slot(0, &mut rng);
        assert!(cl.changed);
        assert_eq!(cl.credited_wen, expected_wen);
        assert_eq!(board.completed_total, 1);
        assert_eq!(board.total_bounty_wen, expected_wen);
        assert!(board.guild_reputation_bps > rep_before);
        assert_ne!(board.contracts[0].contract_id, id0);
        assert_eq!(board.contracts[0].status, BountyStatus::Open);
    }

    #[test]
    fn m95_bounty_invalid_and_duplicate_guards_preserve_state() {
        let mut rng = RngService::new(9502);
        let mut board = BountyBoardState::new(&mut rng);
        assert!(!board.accept_slot(99).changed);
        assert!(!board.record_progress(0, 1).changed); // Cannot progress Open contract
        assert!(!board.claim_slot(0, &mut rng).changed); // Cannot claim Open contract
        assert!(board.accept_slot(1).changed);
        assert!(!board.accept_slot(1).changed); // Duplicate accept is idempotent
        assert!(!board.claim_slot(1, &mut rng).changed); // Cannot claim incomplete Active contract
        assert_eq!(board.completed_total, 0);
    }

    #[test]
    fn m95_bounty_rng_rotation_and_state_hash_are_bit_exact_deterministic() {
        let run = || {
            let mut rng = RngService::new(9503);
            let mut b = BountyBoardState::new(&mut rng);
            b.accept_slot(0);
            b.record_progress(0, 2);
            b.claim_slot(0, &mut rng);
            b.accept_slot(2);
            b.refresh_open_slots(&mut rng);
            let mut h = jianghu_core::StateHash::builder();
            b.hash_into(&mut h);
            h.finish()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn m95_passive_activity_coupling_advances_matching_active_contract_only() {
        let mut rng = RngService::new(9504);
        let mut board = BountyBoardState::new(&mut rng);
        board.accept_slot(2); // ImperialBanquetOrder
        assert!(!board.note_matching_activity(BountyKind::ConvoyEscort));
        assert!(board.note_matching_activity(BountyKind::ImperialBanquetOrder));
        assert_eq!(board.contracts[2].progress_cur, 1);
        assert!(board.note_matching_activity(BountyKind::ImperialBanquetOrder));
        assert_eq!(board.contracts[2].status, BountyStatus::ReadyToClaim);
    }
}
