//! Wave `U5` — Production Symmetrical `PARITY-4` Human-Bounded Combat AI (`jianghu_sim`).
//!
//! Architectural invariants:
//! - **100% pure integer** (`u8`, `i8`, `i16`, `u16`, `i32`, `i64`) inside all decision,
//!   perception, delay-buffer, emotional-blackboard, attack-token, and INT8 MLP paths:
//!   ZERO floats and ZERO transcendentals in authoritative simulation logic!
//! - Shared [`CombatBodyIntent`] minted strictly through Law-3 [`ValidatedCombatCommand`] drives
//!   BOTH human player and every NPC/boss through the exact same Layer-A physical controller.
//! - Strict **24-tick (`400 ms` @ 60 Hz) Hick-Hyman Perceptual Delay Buffer** enforcing a hard
//!   biological floor `MIN_HUMAN_DELAY_TICKS = 9` (`>= 150 ms`) -> `input_read_cheats_lt150ms == 0`.
//! - **4-Axis Emotional Blackboard** (`reflex_bps`, `perception_bps`, `fear_bps`, `aggression_bps`)
//!   + **GDC Attack-Token Director** (`<= 2` active simultaneous attackers in 1vN crowds).
//! - Wired directly into `crate::kernels::mlp64_int8_score` (`64 -> 64 -> 32 -> 8` Zen 5 AVX-512
//!   VNNI `vpdpbusd` + 100% bit-exact scalar fallback, `<= 15.0 µs` per 64 duelists).

use super::combat_physics::{
    CombatBodyIntent, CompoundTechniqueKind, GuardStanceV2, MAX_ACTIVE_DUELISTS,
    ValidatedCombatCommand,
};
use crate::kernels::{mlp64_int8_score, mlp64_int8_score_scalar};
use jianghu_core::{Faction, RngService, RngStreamId, StateHash, StateHasher, WeaponClass};
use std::time::Instant;

/// Fixed 24-tick (`400 ms` @ 60 Hz) perceptual observation ring buffer length.
pub const PERCEPTUAL_RING_LEN: usize = 24;
/// Biological human visual-motor reaction floor (`9 ticks @ 60 Hz == 150.0 ms`).
pub const MIN_HUMAN_DELAY_TICKS: u8 = 9;
/// GDC Attack-Token Director simultaneous pressure ceiling in 1vN encounters.
pub const MAX_ACTIVE_ATTACK_TOKENS: u8 = 2;
/// Basis points unity (`10_000 = 1.0`).
const BPS_ONE: i32 = 10_000;

/// Skill tier governing an NPC's Hick-Hyman reaction floor and perceptual fidelity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AiSkillTier {
    #[default]
    Novice = 0,
    Elite = 1,
    Boss = 2,
}

impl AiSkillTier {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Elite,
            2 => Self::Boss,
            _ => Self::Novice,
        }
    }

    /// Map live `SimWorld` enemy faction / boss status cleanly onto a `PARITY-4` skill tier.
    #[inline]
    pub const fn for_faction(faction: Faction, is_boss: bool) -> Self {
        if is_boss {
            return Self::Boss;
        }
        match faction {
            Faction::SixDoorsConstable => Self::Elite,
            Faction::BlackwindBandit
            | Faction::WildlingWolf
            | Faction::WildlingBoar
            | Faction::WildlingTiger => Self::Novice,
            _ => Self::Novice,
        }
    }
}

/// 8 discrete tactical actions scored by the L1-resident INT8 micro-MLP (`y: [i32; 8]`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum TacticalAction {
    #[default]
    HoldGuardMatch = 0,
    HighCutZwerchhau = 1,
    LowCutSweep = 2,
    AxialThrustBindWind = 3,
    FeintCancel = 4,
    ActiveParryDeflect = 5,
    SlipStepDodge = 6,
    DisengageSpacing = 7,
}

impl TacticalAction {
    #[inline]
    pub const fn from_index(idx: usize) -> Self {
        match idx {
            0 => Self::HoldGuardMatch,
            1 => Self::HighCutZwerchhau,
            2 => Self::LowCutSweep,
            3 => Self::AxialThrustBindWind,
            4 => Self::FeintCancel,
            5 => Self::ActiveParryDeflect,
            6 => Self::SlipStepDodge,
            _ => Self::DisengageSpacing,
        }
    }
}

/// Publicly observable opponent kinematics pushed into an NPC's 24-tick perceptual delay buffer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PerceptualSnapshot {
    pub observed_tick: u64,
    pub guard_sector: u8,
    pub attack_dir: u8,
    pub blade_tip_speed_mm_s: i32,
    /// Observable hip-twist kinetic commitment (`>= 6_500` real cut, `<= 3_000` arm-only feint!).
    pub hip_commit_bps: u16,
    pub windup_phase_bps: u16,
    pub distance_mm: i32,
    pub in_foveal_cone: bool,
    pub feint_in_progress: bool,
}

/// Strict 24-tick (`400 ms` @ 60 Hz) Hick-Hyman Perceptual Delay Ring Buffer.
/// Mathematically guarantees zero `< 150 ms` frame-0 input-reading cheats!
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PerceptualDelayBuffer {
    ring: [PerceptualSnapshot; PERCEPTUAL_RING_LEN],
    write_idx: usize,
    filled: usize,
}

impl Default for PerceptualDelayBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl PerceptualDelayBuffer {
    pub const fn new() -> Self {
        Self {
            ring: [PerceptualSnapshot {
                observed_tick: 0,
                guard_sector: 0,
                attack_dir: 0,
                blade_tip_speed_mm_s: 0,
                hip_commit_bps: 0,
                windup_phase_bps: 0,
                distance_mm: 2_000,
                in_foveal_cone: true,
                feint_in_progress: false,
            }; PERCEPTUAL_RING_LEN],
            write_idx: 0,
            filled: 0,
        }
    }

    pub fn push(&mut self, snap: PerceptualSnapshot) {
        self.ring[self.write_idx] = snap;
        self.write_idx = (self.write_idx + 1) % PERCEPTUAL_RING_LEN;
        if self.filled < PERCEPTUAL_RING_LEN {
            self.filled += 1;
        }
    }

    /// Retrieve ONLY the snapshot delayed by `max(delay_ticks, MIN_HUMAN_DELAY_TICKS)` ticks.
    pub fn read_delayed(&self, delay_ticks: u8) -> Option<PerceptualSnapshot> {
        let clamped = usize::from(delay_ticks.clamp(MIN_HUMAN_DELAY_TICKS, 23));
        if self.filled <= clamped {
            return None;
        }
        let idx = (self.write_idx + PERCEPTUAL_RING_LEN - 1 - clamped) % PERCEPTUAL_RING_LEN;
        Some(self.ring[idx])
    }
}

/// Pure-integer base-2 logarithm scaled by `256` (`Q8`, zero floats/transcendentals).
#[inline]
pub const fn ilog2_q8(n: u32) -> u32 {
    if n <= 1 {
        return 0;
    }
    let msb = 31 - n.leading_zeros();
    let frac = if msb >= 8 {
        (n >> (msb - 8)) & 0xFF
    } else {
        (n << (8 - msb)) & 0xFF
    };
    let concave = (frac * (256 - frac)) / 768;
    (msb << 8) + frac + concave
}

/// Pure-integer Hick-Hyman human reaction latency in 60 Hz ticks (`>= 9 ticks` = `>= 150 ms`):
/// - Novice (`reflex 3000`): `17..=23 ticks` (`283..383 ms`)
/// - Elite (`reflex 6500`): `13..=16 ticks` (`217..267 ms`)
/// - Master/Boss (`reflex 9200`): `9..=12 ticks` (`150..200 ms`)
pub const fn compute_hick_hyman_delay_ticks(
    reflex_bps: u16,
    fear_bps: u16,
    n_viable_choices: u8,
    peripheral: bool,
) -> u8 {
    let r = if reflex_bps > 10_000 {
        10_000i32
    } else {
        reflex_bps as i32
    };
    let f = if fear_bps > 10_000 {
        10_000i64
    } else {
        fear_bps as i64
    };
    let base = 21 - (r * 13) / 10_000;
    let base_clamped = if base < MIN_HUMAN_DELAY_TICKS as i32 {
        MIN_HUMAN_DELAY_TICKS as i32
    } else {
        base
    };
    let choices = if n_viable_choices == 0 {
        1u32
    } else {
        n_viable_choices as u32
    };
    let log2_q8 = ilog2_q8(1 + choices) as i64;
    let b_choice = (10_000i64 - (if r > 9_500 { 9_500 } else { r }) as i64) / 2;
    let hh_add = ((b_choice * log2_q8 * (10_000 + f / 2)) / 8_000_000_000) as i32;
    let periph_add = if peripheral { 3 } else { 0 };
    let total = base_clamped + hh_add + periph_add;
    if total < MIN_HUMAN_DELAY_TICKS as i32 {
        MIN_HUMAN_DELAY_TICKS
    } else if total > 23 {
        23
    } else {
        total as u8
    }
}

/// 4-Axis Cognitive & Emotional Blackboard governing human-like hesitation, feint resilience, and aggression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmotionalBlackboard {
    pub tier: AiSkillTier,
    pub reflex_bps: u16,
    pub perception_bps: u16,
    pub fear_bps: u16,
    pub aggression_bps: u16,
}

impl Default for EmotionalBlackboard {
    fn default() -> Self {
        Self::for_tier(AiSkillTier::Novice)
    }
}

impl EmotionalBlackboard {
    pub const fn for_tier(tier: AiSkillTier) -> Self {
        match tier {
            AiSkillTier::Novice => Self {
                tier,
                reflex_bps: 3_000,
                perception_bps: 3_200,
                fear_bps: 2_600,
                aggression_bps: 4_800,
            },
            AiSkillTier::Elite => Self {
                tier,
                reflex_bps: 6_500,
                perception_bps: 6_800,
                fear_bps: 1_800,
                aggression_bps: 6_400,
            },
            AiSkillTier::Boss => Self {
                tier,
                reflex_bps: 9_200,
                perception_bps: 9_400,
                fear_bps: 900,
                aggression_bps: 7_800,
            },
        }
    }

    pub const fn from_profile(
        tier_u8: u8,
        reflex_bps: u16,
        perception_bps: u16,
        fear_bps: u16,
        aggression_bps: u16,
    ) -> Self {
        Self {
            tier: AiSkillTier::from_u8(tier_u8),
            reflex_bps,
            perception_bps,
            fear_bps,
            aggression_bps,
        }
    }

    pub fn on_pressure(&mut self, dmg_bps: u16, lost_bind: bool, cornered: bool) {
        let mut fear_add = dmg_bps / 4;
        if lost_bind {
            fear_add = fear_add.saturating_add(450);
        }
        if cornered {
            fear_add = fear_add.saturating_add(600);
        }
        self.fear_bps = self.fear_bps.saturating_add(fear_add).min(9_500);
        self.aggression_bps = self.aggression_bps.saturating_sub(fear_add / 2).max(1_500);
    }

    pub fn on_advantage(&mut self, won_bind: bool, opponent_staggered: bool) {
        let boost = (if won_bind { 450 } else { 0 }) + (if opponent_staggered { 700 } else { 0 });
        self.fear_bps = self.fear_bps.saturating_sub(boost / 2);
        self.aggression_bps = self.aggression_bps.saturating_add(boost).min(9_500);
    }
}

/// Candidate NPC entry evaluated by the GDC Attack-Token Director in 1vN encounters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TokenCandidate {
    pub duelist_id: u16,
    pub distance_mm: i32,
    pub aggression_bps: u16,
    pub fear_bps: u16,
    pub in_ragdoll: bool,
}

/// Deterministic GDC Attack-Token Director enforcing `<= 2` active simultaneous attackers in 1vN.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AttackTokenDirector {
    pub active_holders: [u16; MAX_ACTIVE_ATTACK_TOKENS as usize],
    pub active_count: u8,
}

impl AttackTokenDirector {
    pub fn assign_tokens(&mut self, candidates: &[TokenCandidate]) -> u8 {
        self.assign_live(candidates.iter().map(|&c| (false, c)))
    }

    /// Finish committed swings before offering their places to closer
    /// challengers. The public stateless query supplies no commitments.
    #[allow(clippy::needless_range_loop)]
    pub(super) fn assign_live(
        &mut self,
        candidates: impl IntoIterator<Item = (bool, TokenCandidate)>,
    ) -> u8 {
        self.active_holders = [u16::MAX; MAX_ACTIVE_ATTACK_TOKENS as usize];
        self.active_count = 0;

        let mut best_scores = [(false, i64::MIN); MAX_ACTIVE_ATTACK_TOKENS as usize];
        for (committed, cand) in candidates {
            if cand.in_ragdoll {
                continue;
            }
            let proximity = (12_000i64 - i64::from(cand.distance_mm).clamp(0, 12_000)) * 2;
            let score = (
                committed,
                proximity + i64::from(cand.aggression_bps) - (i64::from(cand.fear_bps) / 2),
            );

            for slot in 0..(MAX_ACTIVE_ATTACK_TOKENS as usize) {
                let beats = score > best_scores[slot]
                    || (score == best_scores[slot] && cand.duelist_id < self.active_holders[slot]);
                if beats {
                    for shift in ((slot + 1)..(MAX_ACTIVE_ATTACK_TOKENS as usize)).rev() {
                        best_scores[shift] = best_scores[shift - 1];
                        self.active_holders[shift] = self.active_holders[shift - 1];
                    }
                    best_scores[slot] = score;
                    self.active_holders[slot] = cand.duelist_id;
                    break;
                }
            }
        }

        let mut count = 0u8;
        for &holder in &self.active_holders {
            if holder != u16::MAX {
                count += 1;
            }
        }
        self.active_count = count;
        count
    }

    #[inline]
    pub fn holds_token(&self, duelist_id: u16) -> bool {
        self.active_holders[..usize::from(self.active_count)].contains(&duelist_id)
    }
}

/// Compact `6.4 KB` L1-resident INT8 weight pack for `crate::kernels::mlp64_int8_score`.
#[derive(Clone, Debug)]
pub struct TacticalMlpWeights {
    pub w1: Box<[[i8; 64]; 64]>,
    pub w2: Box<[[i8; 64]; 32]>,
    pub w3: Box<[[i8; 32]; 8]>,
}

impl Default for TacticalMlpWeights {
    fn default() -> Self {
        Self::martial_default()
    }
}

impl TacticalMlpWeights {
    #[allow(clippy::needless_range_loop)]
    pub fn martial_default() -> Self {
        let mut w1 = Box::new([[0i8; 64]; 64]);
        let mut w2 = Box::new([[0i8; 64]; 32]);
        let mut w3 = Box::new([[0i8; 32]; 8]);

        for i in 0..16 {
            w1[i][i] = 127;
        }
        w1[16][0] = 64;
        w1[16][1] = 84;
        w1[16][3] = -40;

        w1[17][3] = 72;
        w1[17][4] = 60;
        w1[17][2] = -36;

        w1[18][7] = 96;
        w1[18][8] = 80;
        w1[18][2] = -48;

        w1[19][9] = 110;
        w1[19][7] = 48;

        w1[20][2] = 92;
        w1[20][10] = 72;

        for r in 21..64 {
            for c in 0..16 {
                w1[r][c] = (((r * 17 + c * 31) % 19) as i8) - 9;
            }
        }
        for i in 0..21 {
            w2[i][i] = 127;
        }
        for r in 21..32 {
            for c in 16..32 {
                w2[r][c] = (((r * 13 + c * 23) % 15) as i8) - 7;
            }
        }

        // Action 0: HoldGuardMatch (disciplined read — resists arm-only feints!)
        w3[0][3] = 18;
        w3[0][4] = 12;
        w3[0][5] = 73;

        // Action 1: HighCutZwerchhau
        w3[1][7] = 56;
        w3[1][8] = 64;
        w3[1][10] = 36;
        w3[1][18] = 48;

        // Action 2: LowCutSweep
        w3[2][7] = 44;
        w3[2][8] = 48;
        w3[2][10] = 42;

        // Action 3: AxialThrustBindWind
        w3[3][9] = 96;
        w3[3][8] = 52;
        w3[3][19] = 64;

        // Action 4: FeintCancel
        w3[4][3] = 36;
        w3[4][7] = 42;
        w3[4][8] = 44;

        // Action 5: ActiveParryDeflect (bites on feints when speed/commit/fear fool perception)
        w3[5][0] = 40;
        w3[5][1] = 90;
        w3[5][2] = 35;
        w3[5][6] = 45;

        // Action 6: SlipStepDodge
        w3[6][2] = 48;
        w3[6][11] = 76;
        w3[6][20] = 52;

        // Action 7: DisengageSpacing
        w3[7][2] = 64;
        w3[7][11] = 58;
        w3[7][8] = -40;

        Self { w1, w2, w3 }
    }
}

/// Encode delayed observable state + 4-axis blackboard into a 64-byte quantized INT8 feature vector.
pub fn encode_perceptual_features(
    delayed: &PerceptualSnapshot,
    bb: &EmotionalBlackboard,
    holds_token: bool,
    bind_adv_u8: u8,
    low_posture_u8: u8,
    noise_u1_bps: i32,
    noise_u2_bps: i32,
) -> [u8; 64] {
    let mut x = [0u8; 64];
    let speed_u8 = ((delayed.blade_tip_speed_mm_s.max(0) * 6) / 1_000).clamp(0, 120) as u8;
    let true_commit_u8 = ((i32::from(delayed.hip_commit_bps) * 120) / BPS_ONE).clamp(0, 120);
    let max_misread = ((BPS_ONE - i32::from(bb.perception_bps)).max(0)) / 125;
    let misread_add = (max_misread * noise_u1_bps.clamp(0, BPS_ONE)) / BPS_ONE;
    let perceived_commit_u8 = (true_commit_u8 + misread_add).clamp(0, 127) as u8;

    let fear_u8 = (i32::from(bb.fear_bps) / 80).clamp(0, 127) as u8;
    let perc_u8 = (i32::from(bb.perception_bps) / 80).clamp(0, 127) as u8;
    let reflex_u8 = (i32::from(bb.reflex_bps) / 80).clamp(0, 127) as u8;
    let aggr_u8 = (i32::from(bb.aggression_bps) / 80).clamp(0, 127) as u8;
    let urgency_u8 = if delayed.feint_in_progress || delayed.windup_phase_bps > 1_500 {
        ((noise_u2_bps.clamp(0, BPS_ONE) * 85) / BPS_ONE) as u8
    } else {
        12
    };
    let close_u8 = ((3_500 - delayed.distance_mm.clamp(500, 3_500)) / 25).clamp(0, 120) as u8;

    x[0] = speed_u8;
    x[1] = perceived_commit_u8;
    x[2] = fear_u8;
    x[3] = perc_u8;
    x[4] = reflex_u8;
    x[5] = 100;
    x[6] = urgency_u8;
    x[7] = aggr_u8;
    x[8] = if holds_token { 100 } else { 0 };
    x[9] = bind_adv_u8.min(127);
    x[10] = close_u8;
    x[11] = low_posture_u8.min(127);
    x[12] = delayed.guard_sector.min(127);
    x[13] = delayed.attack_dir.min(127);
    x[14] = ((i32::from(delayed.windup_phase_bps) * 100) / BPS_ONE).clamp(0, 100) as u8;
    x[15] = if delayed.in_foveal_cone { 100 } else { 30 };
    x
}

fn action_to_body_intent(
    action: TacticalAction,
    delayed: &PerceptualSnapshot,
    bb: &EmotionalBlackboard,
    weapon: WeaponClass,
) -> CombatBodyIntent {
    let effort = (6_500 + i32::from(bb.aggression_bps) / 3 - i32::from(bb.fear_bps) / 4)
        .clamp(3_500, 9_800) as u16;
    let compound = CompoundTechniqueKind::for_weapon(weapon);
    match action {
        TacticalAction::HoldGuardMatch => CombatBodyIntent {
            guard_yaw_rel_i16: 0,
            guard_pitch_i16: 120,
            attack_dir_u8: 0,
            commit_mask_u8: 0,
            posture_effort_bps: effort,
            guard_stance: GuardStanceV2::CenterGuard,
            compound_technique: CompoundTechniqueKind::None,
        },
        TacticalAction::HighCutZwerchhau => CombatBodyIntent {
            guard_yaw_rel_i16: 300,
            guard_pitch_i16: 650,
            attack_dir_u8: 10,
            commit_mask_u8: CombatBodyIntent::COMMIT_BIT,
            posture_effort_bps: effort,
            guard_stance: GuardStanceV2::ZwerchhauCrossCut,
            compound_technique: compound,
        },
        TacticalAction::LowCutSweep => CombatBodyIntent {
            guard_yaw_rel_i16: -280,
            guard_pitch_i16: -300,
            attack_dir_u8: 3,
            commit_mask_u8: CombatBodyIntent::COMMIT_BIT,
            posture_effort_bps: effort,
            guard_stance: GuardStanceV2::DiagonalSlash,
            compound_technique: compound,
        },
        TacticalAction::AxialThrustBindWind => CombatBodyIntent {
            guard_yaw_rel_i16: 0,
            guard_pitch_i16: 80,
            attack_dir_u8: 9,
            commit_mask_u8: CombatBodyIntent::COMMIT_BIT | CombatBodyIntent::BIND_PUSH_BIT,
            posture_effort_bps: effort,
            guard_stance: GuardStanceV2::Thrust,
            compound_technique: compound,
        },
        TacticalAction::FeintCancel => CombatBodyIntent {
            guard_yaw_rel_i16: 420,
            guard_pitch_i16: 540,
            attack_dir_u8: 2,
            commit_mask_u8: CombatBodyIntent::FEINT_CANCEL_BIT,
            posture_effort_bps: effort,
            guard_stance: GuardStanceV2::VomTagHigh,
            compound_technique: CompoundTechniqueKind::None,
        },
        TacticalAction::ActiveParryDeflect => CombatBodyIntent {
            guard_yaw_rel_i16: if delayed.guard_sector <= 4 { -480 } else { 480 },
            guard_pitch_i16: 520,
            attack_dir_u8: 0,
            commit_mask_u8: 0,
            posture_effort_bps: effort,
            guard_stance: GuardStanceV2::VomTagHigh,
            compound_technique: CompoundTechniqueKind::None,
        },
        TacticalAction::SlipStepDodge => CombatBodyIntent {
            guard_yaw_rel_i16: -420,
            guard_pitch_i16: 0,
            attack_dir_u8: 0,
            commit_mask_u8: CombatBodyIntent::SLIP_STEP_BIT,
            posture_effort_bps: effort,
            guard_stance: GuardStanceV2::SideLeft,
            compound_technique: CompoundTechniqueKind::None,
        },
        TacticalAction::DisengageSpacing => CombatBodyIntent {
            guard_yaw_rel_i16: 0,
            guard_pitch_i16: -520,
            attack_dir_u8: 0,
            commit_mask_u8: CombatBodyIntent::SLIP_STEP_BIT,
            posture_effort_bps: effort,
            guard_stance: GuardStanceV2::AlberLow,
            compound_technique: CompoundTechniqueKind::None,
        },
    }
}

/// Symmetrical per-NPC `PARITY-4` controller emitting Law-3 [`ValidatedCombatCommand`]s.
#[derive(Clone, Debug)]
pub struct ParityAiController {
    pub agent_idx: i32,
    pub blackboard: EmotionalBlackboard,
    pub buffer: PerceptualDelayBuffer,
    pub last_delay_ticks: u8,
    pub last_action: TacticalAction,
    pub last_intent: CombatBodyIntent,
    pub last_bit_on_feint: bool,
    pub input_read_cheats_lt150ms: u32,
}

impl Default for ParityAiController {
    fn default() -> Self {
        Self::new(AiSkillTier::Novice)
    }
}

impl ParityAiController {
    pub fn new(tier: AiSkillTier) -> Self {
        let bb = EmotionalBlackboard::for_tier(tier);
        Self {
            agent_idx: -1,
            blackboard: bb,
            buffer: PerceptualDelayBuffer::new(),
            last_delay_ticks: compute_hick_hyman_delay_ticks(bb.reflex_bps, bb.fear_bps, 4, false),
            last_action: TacticalAction::HoldGuardMatch,
            last_intent: CombatBodyIntent::default(),
            last_bit_on_feint: false,
            input_read_cheats_lt150ms: 0,
        }
    }

    pub fn bind_actor(&mut self, agent_idx: i32, bb: EmotionalBlackboard) {
        if self.agent_idx != agent_idx {
            self.agent_idx = agent_idx;
            self.blackboard = bb;
            self.buffer = PerceptualDelayBuffer::new();
            self.last_delay_ticks =
                compute_hick_hyman_delay_ticks(bb.reflex_bps, bb.fear_bps, 4, false);
            self.last_action = TacticalAction::HoldGuardMatch;
            self.last_intent = CombatBodyIntent::default();
            self.last_bit_on_feint = false;
        }
    }

    /// Observe player kinematics on `tick`, enforce `>= 150 ms` (`>= 9 ticks`) perceptual delay,
    /// score all 8 actions via `mlp64_int8_score`, and mint a Law-3 [`ValidatedCombatCommand`].
    #[allow(clippy::too_many_arguments)]
    pub fn step_decide_validated(
        &mut self,
        tick: u64,
        actor_id: u32,
        weapon: WeaponClass,
        holds_token: bool,
        player_snap: PerceptualSnapshot,
        bind_adv_u8: u8,
        low_posture_u8: u8,
        weights: &TacticalMlpWeights,
        noise_u1_bps: i32,
        noise_u2_bps: i32,
        in_hitstop: bool,
    ) -> ValidatedCombatCommand {
        self.buffer.push(player_snap);
        let delay = compute_hick_hyman_delay_ticks(
            self.blackboard.reflex_bps,
            self.blackboard.fear_bps,
            4,
            !player_snap.in_foveal_cone,
        );
        self.last_delay_ticks = delay;

        let Some(delayed) = self.buffer.read_delayed(delay) else {
            self.last_bit_on_feint = false;
            return ValidatedCombatCommand::validate(
                actor_id,
                self.last_intent,
                weapon,
                500,
                in_hitstop,
            );
        };

        if tick.saturating_sub(delayed.observed_tick) < u64::from(MIN_HUMAN_DELAY_TICKS) {
            self.input_read_cheats_lt150ms = self.input_read_cheats_lt150ms.saturating_add(1);
        }

        let x = encode_perceptual_features(
            &delayed,
            &self.blackboard,
            holds_token,
            bind_adv_u8,
            low_posture_u8,
            noise_u1_bps,
            noise_u2_bps,
        );
        let mut out = [[0i32; 8]; 1];
        mlp64_int8_score(&[x], &weights.w1, &weights.w2, &weights.w3, &mut out);
        let logits = out[0];

        let bit_on_feint = delayed.feint_in_progress && (logits[5] > logits[0]);
        self.last_bit_on_feint = bit_on_feint;

        let mut best_idx = 0usize;
        let mut best_val = logits[0];
        for (idx, &v) in logits.iter().enumerate().skip(1) {
            if v > best_val {
                best_val = v;
                best_idx = idx;
            }
        }
        let action = if bit_on_feint {
            TacticalAction::ActiveParryDeflect
        } else {
            TacticalAction::from_index(best_idx)
        };
        self.last_action = action;

        let raw = action_to_body_intent(action, &delayed, &self.blackboard, weapon);
        self.last_intent = raw;
        ValidatedCombatCommand::validate(actor_id, raw, weapon, 500, in_hitstop)
    }
}

/// Fixed 16-slot `PARITY-4` AI roster owned by `SimWorld` (zero per-tick heap allocations!).
#[derive(Clone, Debug)]
pub struct ParityAiRoster16 {
    pub controllers: [ParityAiController; MAX_ACTIVE_DUELISTS],
    pub director: AttackTokenDirector,
    pub weights: TacticalMlpWeights,
    pub max_tokens_observed: u8,
    pub total_decisions: u64,
    pub total_cheats_lt150ms: u32,
}

impl Default for ParityAiRoster16 {
    fn default() -> Self {
        Self::new()
    }
}

impl ParityAiRoster16 {
    pub fn new() -> Self {
        Self {
            controllers: std::array::from_fn(|_| ParityAiController::new(AiSkillTier::Novice)),
            director: AttackTokenDirector::default(),
            weights: TacticalMlpWeights::martial_default(),
            max_tokens_observed: 0,
            total_decisions: 0,
            total_cheats_lt150ms: 0,
        }
    }

    /// Find an existing slot for `agent_idx` (preserving its 24-tick perceptual history even as
    /// relative distances reorder) or bind a free/fallback slot cleanly with zero heap allocation.
    pub fn find_or_bind_slot(
        &mut self,
        agent_idx: i32,
        bb: EmotionalBlackboard,
        preferred_slot: usize,
    ) -> usize {
        if let Some(existing) = self
            .controllers
            .iter()
            .position(|c| c.agent_idx == agent_idx)
        {
            self.controllers[existing].blackboard.tier = bb.tier;
            return existing;
        }
        let free = self
            .controllers
            .iter()
            .enumerate()
            .skip(1)
            .find_map(|(i, c)| (c.agent_idx == -1).then_some(i))
            .unwrap_or_else(|| preferred_slot.clamp(1, MAX_ACTIVE_DUELISTS - 1));
        self.controllers[free].bind_actor(agent_idx, bb);
        free
    }

    /// Run one symmetrical `PARITY-4` decision for `agent_idx`, updating roster counters & minting
    /// a Law-3 [`ValidatedCombatCommand`] through `crate::kernels::mlp64_int8_score`.
    #[allow(clippy::too_many_arguments)]
    pub fn step_actor_validated(
        &mut self,
        tick: u64,
        agent_idx: i32,
        preferred_slot: usize,
        actor_id: u32,
        bb: EmotionalBlackboard,
        weapon: WeaponClass,
        holds_token: bool,
        player_snap: PerceptualSnapshot,
        bind_adv_u8: u8,
        low_posture_u8: u8,
        noise_u1_bps: i32,
        noise_u2_bps: i32,
        in_hitstop: bool,
    ) -> ValidatedCombatCommand {
        let slot = self.find_or_bind_slot(agent_idx, bb, preferred_slot);
        let prev_cheats = self.controllers[slot].input_read_cheats_lt150ms;
        let cmd = self.controllers[slot].step_decide_validated(
            tick,
            actor_id,
            weapon,
            holds_token,
            player_snap,
            bind_adv_u8,
            low_posture_u8,
            &self.weights,
            noise_u1_bps,
            noise_u2_bps,
            in_hitstop,
        );
        self.total_decisions = self.total_decisions.saturating_add(1);
        let delta_cheats = self.controllers[slot]
            .input_read_cheats_lt150ms
            .saturating_sub(prev_cheats);
        self.total_cheats_lt150ms = self.total_cheats_lt150ms.saturating_add(delta_cheats);
        cmd
    }

    /// Feed live steel-bind and hit-pressure events back into a bound actor's 4-axis
    /// [`EmotionalBlackboard`] so 1vN `PARITY-4` duelists adapt fear & aggression organically
    /// mid-bout while strictly preserving the `>= 150 ms` (`>= 9` tick) biological delay floor.
    pub fn apply_combat_feedback(
        &mut self,
        agent_idx: i32,
        dmg_bps: u16,
        lost_bind: bool,
        won_bind: bool,
        opponent_staggered: bool,
    ) {
        if let Some(c) = self
            .controllers
            .iter_mut()
            .find(|c| c.agent_idx == agent_idx)
        {
            if dmg_bps > 0 || lost_bind {
                c.blackboard.on_pressure(dmg_bps, lost_bind, false);
            }
            if won_bind || opponent_staggered {
                c.blackboard.on_advantage(won_bind, opponent_staggered);
            }
        }
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.bytes(b"jianghu.sim.u5.parity_ai16.v1")
            .u8(self.director.active_count)
            .u8(self.max_tokens_observed)
            .u64(self.total_decisions)
            .u32(self.total_cheats_lt150ms);
        for c in &self.controllers {
            h.i32(c.agent_idx)
                .u8(c.blackboard.tier as u8)
                .u8(c.last_delay_ticks)
                .u8(c.last_action as u8)
                .u8(c.last_intent.guard_stance as u8)
                .u8(u8::from(c.last_bit_on_feint));
        }
    }
}

/// Complete deterministic Wave `U5` `PARITY-4` AI audit report (`--u5-soak-audit`).
#[derive(Clone, Copy, Debug)]
pub struct ParityAiAuditReport {
    pub feint_bite_novice_pct: f64,
    pub feint_bite_elite_pct: f64,
    pub feint_bite_boss_pct: f64,
    pub input_read_cheats_lt150ms: u32,
    pub ai_inference_64_us: f64,
    pub ai_vnni_scalar_parity: bool,
    pub attack_token_cap_max_1v16: u8,
    pub bench_hash: StateHash,
}

/// Run `100` deterministic feint trials for `tier` through `PerceptualDelayBuffer` + `mlp64_int8_score`.
pub fn bench_feint_bite_tier(
    tier: AiSkillTier,
    weights: &TacticalMlpWeights,
    seed: u64,
) -> (i32, u32, u64) {
    const TRIALS: i32 = 100;
    let mut rng = RngService::new(seed);
    let mut bites = 0i32;
    let mut cheats = 0u32;
    let mut digest = 0x507A_A100_0000_0005u64;

    for trial in 0..TRIALS {
        let mut bb = EmotionalBlackboard::for_tier(tier);
        let battle = rng.stream(RngStreamId::Battle);
        let fear_delta = battle.range_i32(-500, 700);
        bb.fear_bps = (i32::from(bb.fear_bps) + fear_delta).clamp(200, 9_500) as u16;

        let mut buf = PerceptualDelayBuffer::new();
        let delay = compute_hick_hyman_delay_ticks(bb.reflex_bps, bb.fear_bps, 4, false);
        let feint_speed = battle.range_i32(12_000, 18_000);
        let feint_hip_commit = battle.range_i32(1_500, 2_250) as u16;
        let noise1 = battle.range_i32(0, BPS_ONE);
        let noise2 = battle.range_i32(0, BPS_ONE);

        for pre_t in 0u64..24 {
            buf.push(PerceptualSnapshot {
                observed_tick: pre_t,
                guard_sector: 0,
                attack_dir: 0,
                blade_tip_speed_mm_s: 400,
                hip_commit_bps: 800,
                windup_phase_bps: 0,
                distance_mm: 1_850,
                in_foveal_cone: true,
                feint_in_progress: false,
            });
        }

        let mut bit_this_trial = false;
        for step in 0u64..26 {
            let tick = 24 + step;
            let in_feint_window = step < 10;
            buf.push(PerceptualSnapshot {
                observed_tick: tick,
                guard_sector: if in_feint_window { 2 } else { 6 },
                attack_dir: if in_feint_window { 1 } else { 10 },
                blade_tip_speed_mm_s: if in_feint_window { feint_speed } else { 16_500 },
                hip_commit_bps: if in_feint_window {
                    feint_hip_commit
                } else {
                    8_600
                },
                windup_phase_bps: if in_feint_window {
                    ((step * 850) as u16).min(7_500)
                } else {
                    4_500
                },
                distance_mm: 1_620,
                in_foveal_cone: true,
                feint_in_progress: in_feint_window,
            });

            if let Some(delayed) = buf.read_delayed(delay) {
                if tick.saturating_sub(delayed.observed_tick) < u64::from(MIN_HUMAN_DELAY_TICKS) {
                    cheats = cheats.saturating_add(1);
                }
                if delayed.feint_in_progress && delayed.windup_phase_bps >= 3_400 {
                    let x = encode_perceptual_features(&delayed, &bb, true, 0, 20, noise1, noise2);
                    let mut out = [[0i32; 8]; 1];
                    mlp64_int8_score(&[x], &weights.w1, &weights.w2, &weights.w3, &mut out);
                    if out[0][5] > out[0][0] {
                        bit_this_trial = true;
                    }
                    digest = digest
                        .rotate_left(7)
                        .wrapping_add((out[0][5] ^ out[0][0]) as u64)
                        .wrapping_add(trial as u64);
                    break;
                }
            }
        }
        if bit_this_trial {
            bites += 1;
        }
    }

    ((bites * BPS_ONE) / TRIALS, cheats, digest)
}

/// Runs the complete Wave `U5` `PARITY-4` AI audit (`Novice >= 55%`, `Elite 25–40%`, `Boss < 20%`,
/// `0` `< 150 ms` cheats, `<= 15.0 µs` / 64 duelists, 100% VNNI == scalar, `<= 2` 1v16 tokens).
pub fn run_u5_parity_ai_audit(seed: u64) -> ParityAiAuditReport {
    let weights = TacticalMlpWeights::martial_default();
    let (nov_bps, nov_cheats, d_nov) =
        bench_feint_bite_tier(AiSkillTier::Novice, &weights, seed ^ 0xA101);
    let (eli_bps, eli_cheats, d_eli) =
        bench_feint_bite_tier(AiSkillTier::Elite, &weights, seed ^ 0xA102);
    let (bos_bps, bos_cheats, d_bos) =
        bench_feint_bite_tier(AiSkillTier::Boss, &weights, seed ^ 0xA103);
    let total_cheats = nov_cheats + eli_cheats + bos_cheats;

    let mut rng = RngService::new(seed ^ 0x6464_0005);
    let battle = rng.stream(RngStreamId::Battle);
    let mut xs = [[0u8; 64]; 64];
    for row in &mut xs {
        for lane in row {
            *lane = battle.range_i32(0, 127) as u8;
        }
    }
    let mut out_simd = [[0i32; 8]; 64];
    let mut out_scalar = [[0i32; 8]; 64];
    mlp64_int8_score(&xs, &weights.w1, &weights.w2, &weights.w3, &mut out_simd);
    mlp64_int8_score_scalar(&xs, &weights.w1, &weights.w2, &weights.w3, &mut out_scalar);
    let ai_vnni_scalar_parity = out_simd == out_scalar;

    let mut best_batch_us = f64::MAX;
    for _ in 0..8 {
        const PASSES: usize = 32;
        let t0 = Instant::now();
        for _ in 0..PASSES {
            mlp64_int8_score(
                std::hint::black_box(&xs),
                &weights.w1,
                &weights.w2,
                &weights.w3,
                std::hint::black_box(&mut out_simd),
            );
        }
        let us = (t0.elapsed().as_nanos() as f64) / (PASSES as f64 * 1_000.0);
        if us < best_batch_us {
            best_batch_us = us;
        }
    }

    let mut director = AttackTokenDirector::default();
    let mut swarm = [TokenCandidate {
        duelist_id: 0,
        distance_mm: 0,
        aggression_bps: 0,
        fear_bps: 0,
        in_ragdoll: false,
    }; 16];
    for (idx, c) in swarm.iter_mut().enumerate() {
        c.duelist_id = (idx + 1) as u16;
        c.distance_mm = 1_450 + (idx as i32) * 320;
        c.aggression_bps = 5_000 + ((idx as u16) * 290) % 4_200;
        c.fear_bps = 1_200 + ((idx as u16) * 310) % 3_000;
        c.in_ragdoll = idx == 0;
    }
    let active_max = director.assign_tokens(&swarm);

    let mut h = StateHash::builder();
    h.bytes(b"jianghu.sim.u5.parity_ai_audit.v1")
        .i32(nov_bps)
        .i32(eli_bps)
        .i32(bos_bps)
        .u32(total_cheats)
        .u8(u8::from(ai_vnni_scalar_parity))
        .u8(active_max)
        .u64(d_nov)
        .u64(d_eli)
        .u64(d_bos);
    for row in &out_simd {
        for &v in row {
            h.i32(v);
        }
    }

    ParityAiAuditReport {
        feint_bite_novice_pct: f64::from(nov_bps) * 0.01,
        feint_bite_elite_pct: f64::from(eli_bps) * 0.01,
        feint_bite_boss_pct: f64::from(bos_bps) * 0.01,
        input_read_cheats_lt150ms: total_cheats,
        ai_inference_64_us: best_batch_us,
        ai_vnni_scalar_parity,
        attack_token_cap_max_1v16: active_max,
        bench_hash: h.finish(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn u5_hick_hyman_floor_and_tier_bands_strictly_prevent_frame0_cheats() {
        let nov = compute_hick_hyman_delay_ticks(3_000, 2_600, 4, false);
        let eli = compute_hick_hyman_delay_ticks(6_500, 1_800, 4, false);
        let bos = compute_hick_hyman_delay_ticks(9_200, 900, 4, false);
        assert!((17..=23).contains(&nov));
        assert!((13..=16).contains(&eli));
        assert!((9..=12).contains(&bos));
        assert!(nov > eli && eli > bos && bos >= MIN_HUMAN_DELAY_TICKS);
        assert_eq!(
            compute_hick_hyman_delay_ticks(10_000, 0, 1, false),
            MIN_HUMAN_DELAY_TICKS
        );
    }

    #[test]
    fn u5_parity_ai_audit_hits_feint_curve_vnni_parity_zero_cheats_and_15us_budget() {
        let r1 = run_u5_parity_ai_audit(0x507A_F5C0_0000_0001);
        let r2 = run_u5_parity_ai_audit(0x507A_F5C0_0000_0001);
        assert_eq!(
            r1.bench_hash, r2.bench_hash,
            "PARITY-4 audit non-deterministic"
        );
        assert!(r1.ai_vnni_scalar_parity, "VNNI != scalar parity");
        assert_eq!(r1.input_read_cheats_lt150ms, 0, "detected < 150 ms cheat!");
        assert!(
            r1.feint_bite_novice_pct >= 55.0,
            "Novice feint-bite < 55%: {:.1}%",
            r1.feint_bite_novice_pct
        );
        assert!(
            (25.0..=40.0).contains(&r1.feint_bite_elite_pct),
            "Elite feint-bite outside [25, 40]: {:.1}%",
            r1.feint_bite_elite_pct
        );
        assert!(
            r1.feint_bite_boss_pct < 20.0,
            "Boss feint-bite >= 20%: {:.1}%",
            r1.feint_bite_boss_pct
        );
        assert_eq!(r1.attack_token_cap_max_1v16, MAX_ACTIVE_ATTACK_TOKENS);
        let budget_us = if cfg!(debug_assertions) { 45.0 } else { 15.0 };
        assert!(
            r1.ai_inference_64_us <= budget_us,
            "64-duelist MLP exceeded {budget_us:.0} us: {:.2} us",
            r1.ai_inference_64_us
        );
    }
}
