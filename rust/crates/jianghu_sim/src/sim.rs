//! Deterministic 60 Hz reducer unifying real-time indoor/outdoor action combat, destructible
//! props, flying fracture debris, persistent aftermath decals, witness/crime escalation, and
//! 100,000+ inhabitant tiered simulation.

pub mod confection;
mod interaction;
pub use interaction::StreetCue;
mod arrival;
pub mod combat_physics;
pub mod destructibles;
pub mod parity_ai;
pub use combat_physics::{
    CombatBodyIntent, CombatPhysicsAuditReport, CombatPhysicsV2State, CombatVfxEventKind,
    CompoundTechniqueKind, DuelistCombatSnapshot, ElevationDatumReceipt, GuardStanceV2,
    KineticImpactKind, MAX_ACTIVE_DUELISTS, MENPAI_SKILL_COUNT, ParryOutcomeKind,
    SimAcousticCombatEvent, SimAcousticEventKind, SimCombatPhysicsSnapshot, SimCombatVfxEvent,
    ValidatedCombatCommand, WEAPON_MENPAI_COMBO_COUNT, WeaponMenpaiMoveSpec, ZmpBalanceEventKind,
    lookup_weapon_menpai_move, verify_66_weapon_menpai_matrix,
};
pub use destructibles::{
    DestructibleAuditReport, DestructibleBubble192, DestructiblePropKind, DestructiblePropSnap,
    SimDestructibleBreakEvent, SimDestructibleSnapshot, Xar,
};
pub use parity_ai::{
    AiSkillTier, AttackTokenDirector, EmotionalBlackboard, MAX_ACTIVE_ATTACK_TOKENS,
    MIN_HUMAN_DELAY_TICKS, PERCEPTUAL_RING_LEN, ParityAiAuditReport, ParityAiController,
    ParityAiRoster16, PerceptualDelayBuffer, PerceptualSnapshot, TacticalAction, TokenCandidate,
    run_u5_parity_ai_audit,
};
#[cfg(test)]
mod interaction_tests;
mod market;
pub mod save_v2;
pub use save_v2::{
    MERKLE_SHARD_COUNT, MerkleSaveArchive, MerkleSoakAuditReport, MerkleTamperError,
    run_u5_merkle_save_soak_audit,
};

use crate::{
    agents::{
        AI_ATTACK, AI_CHASE, AI_DEAD, AI_FLEE, AI_IDLE, AI_PATROL, AI_STUNNED, ANIM_ATTACK,
        ANIM_DASH, ANIM_DEAD, ANIM_GUARD, ANIM_IDLE, ANIM_RUN, ANIM_WALK, AgentStore,
    },
    deck::{DeliveryKind, OfferingDeck},
    kernels::{
        DT_60HZ_Q16, KernelBackend, active_backend, filter_within_radius_sq,
        integrate_positions_q16, sum_kinetic_energy,
    },
};
use jianghu_core::{
    ActivityKind, ComputedStats, ContentRegistry, CraftedItem, ElemAxis, EquipSetId, Faction,
    HeroBuild, ItemRarity, JadeGem, JadeInlay, LootDrop, MaterialKind, MenpaiSkillId, RecipeId,
    RngService, RngStreamId, SAVE_FORMAT_VERSION, SaveSnapshot, StateHash, TreasureRelic,
    atan2_u16, cos_bps, cultivation::SAVE_FORMAT_VERSION_V2, fixed::angle_diff_u16, isqrt_u64,
    sin_bps,
};
use jianghu_world::{
    ActiveChunkWindow, BOSS_DROP_TIERS, BuildingId, PropKind, PropMaterial, SettlementScene,
    SongRegionAtlas, TOMB_FLOOR_Y_MM, TombBossKind, TombDungeonLayout, TombPuzzleKind, TombSiteId,
    WorldRegionId,
};
use std::{collections::VecDeque, time::Instant};

pub const FIXED_HZ: u32 = 60;
pub const RAGE_MAX_BPS: u16 = 10_000;
const MAX_SKILL_FIELDS: usize = 16;
const PLAYER_RADIUS_MM: i32 = 400;
const AGENT_RADIUS_MM: i32 = 360;

pub(crate) fn market_reservation(from: (i32, i32), to: (i32, i32)) -> bool {
    jianghu_world::qinghe::in_traffic_corridor(from, to, PLAYER_RADIUS_MM + AGENT_RADIUS_MM)
}
const MAX_DEBRIS: usize = 560;
const MAX_DECALS: usize = 220;
const MAX_LOG: usize = 7;

/// Sentinel `SimBossTelegraph::caster_idx` identifying the active subterranean PCG Tomb Boss.
pub const TOMB_BOSS_CASTER_ID: u32 = u32::MAX - 1;
/// Sentinel `SimBossTelegraph::caster_idx` base identifying M106 Outer Wave 4–5B Bosses (`R22..R31`).
pub const OUTER_BOSS_CASTER_BASE: u32 = u32::MAX - 64;

/// Cached immutable specifications for all 10 M106 Outer Wave 4–5B Frontier Bosses & Secret Crypts.
pub fn outer_boss_crypt_specs() -> &'static [jianghu_world::OuterCityBossCryptPair] {
    static SPECS: std::sync::OnceLock<Vec<jianghu_world::OuterCityBossCryptPair>> =
        std::sync::OnceLock::new();
    SPECS.get_or_init(jianghu_world::build_all_outer_bosses_and_crypts)
}

/// M105 — Deterministic reducer actions for the live 8-chapter Biopic Campaign & 23-circuit Crisis Engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LivingCampaignIntent {
    StartChapter(u8),
    VisitRegion(u8),
    AdvanceObjective {
        chapter_id: u8,
        kind_u8: u8,
        delta: u16,
    },
    CompleteChapter(u8),
    TriggerCrisis {
        circuit_id: u8,
        kind_u8: u8,
        severity_bps: u16,
    },
    DeliverRelief {
        circuit_id: u8,
        grain_units: u32,
        salt_units: u32,
        smuggling_arrests: u16,
        copper_settlement_wen: i64,
    },
    LoadReliefCaravan {
        grain_units: u32,
        salt_units: u32,
    },
    StepCrisisPropagation,
}

/// M105 — Live Living Campaign (`BiopicCampaignState` + `CircuitCrisisState`) embedded in `SimWorld`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LivingCampaignState {
    pub biopic: crate::living_campaign::BiopicCampaignState,
    pub crisis: crate::living_campaign::CircuitCrisisState,
    pub ticks_elapsed: u64,
    pub last_propagation_tick: u64,
    pub auto_crisis_seed_cursor: u32,
}

impl Default for LivingCampaignState {
    fn default() -> Self {
        Self::new()
    }
}

impl LivingCampaignState {
    pub fn new() -> Self {
        Self {
            biopic: crate::living_campaign::BiopicCampaignState::new(),
            crisis: crate::living_campaign::CircuitCrisisState::new(),
            ticks_elapsed: 0,
            last_propagation_tick: 0,
            auto_crisis_seed_cursor: 0,
        }
    }

    /// Starts `chapter_id` cleanly if not yet started and prerequisites are satisfied.
    pub fn ensure_chapter_started(&mut self, chapter_id: u8) -> bool {
        let idx = usize::from(chapter_id);
        if idx >= crate::living_campaign::CAMPAIGN_CHAPTER_COUNT {
            return false;
        }
        if self.biopic.chapters[idx].started || self.biopic.chapters[idx].completed {
            return true;
        }
        crate::living_campaign::apply_campaign_action(
            &mut self.biopic,
            crate::living_campaign::CampaignAction::StartChapter { chapter_id },
        )
        .is_ok()
    }

    /// Records a region visit if its owning campaign chapter is already active or completed.
    pub fn record_region_visit(&mut self, region_id: u8) -> bool {
        let Some(owner) = crate::living_campaign::chapter_owning_region(region_id) else {
            return false;
        };
        if !self.biopic.chapters[usize::from(owner)].started
            && !self.biopic.chapters[usize::from(owner)].completed
        {
            return false;
        }
        crate::living_campaign::apply_campaign_action(
            &mut self.biopic,
            crate::living_campaign::CampaignAction::VisitRegion { region_id },
        )
        .is_ok()
    }

    /// Advances an objective on the first currently active (started & incomplete) chapter.
    pub fn advance_active_objective(
        &mut self,
        kind: crate::living_campaign::ObjectiveKind,
        delta: u16,
    ) -> bool {
        let Some(chapter_id) = self
            .biopic
            .chapters
            .iter()
            .position(|c| c.started && !c.completed)
            .map(|i| i as u8)
        else {
            return false;
        };
        crate::living_campaign::apply_campaign_action(
            &mut self.biopic,
            crate::living_campaign::CampaignAction::AdvanceObjective {
                chapter_id,
                kind,
                delta,
            },
        )
        .is_ok()
    }

    /// Fixed-tick deterministic heartbeat: advances campaign clock and runs regional crisis dynamics
    /// every 600 ticks (10 seconds of live play) without disturbing short-horizon tick-0 RNG streams.
    pub fn step_tick(
        &mut self,
        world_tick: u64,
        active_region: WorldRegionId,
        rng: &mut RngService,
    ) -> Option<String> {
        self.ticks_elapsed = self.ticks_elapsed.saturating_add(1);
        let reg_u8 = active_region as u8;
        if (self.biopic.visited_regions_mask & (1u32 << (reg_u8.min(30)))) == 0 {
            let _ = self.record_region_visit(reg_u8);
        }
        if world_tick == 0 || !world_tick.is_multiple_of(600) {
            return None;
        }
        self.last_propagation_tick = world_tick;
        if self.crisis.active_crises_count() == 0 {
            const EPICENTERS: [(u8, crate::living_campaign::CrisisKind, u16); 4] = [
                (
                    1,
                    crate::living_campaign::CrisisKind::YellowRiverFlood,
                    6_400,
                ),
                (
                    10,
                    crate::living_campaign::CrisisKind::SaltSmugglingRing,
                    6_000,
                ),
                (9, crate::living_campaign::CrisisKind::DroughtFamine, 6_600),
                (5, crate::living_campaign::CrisisKind::BorderEmbargo, 5_800),
            ];
            let slot = (self.auto_crisis_seed_cursor as usize) % EPICENTERS.len();
            self.auto_crisis_seed_cursor = self.auto_crisis_seed_cursor.wrapping_add(1);
            let (cid, kind, sev) = EPICENTERS[slot];
            if self.crisis.trigger_crisis(cid, kind, sev).is_ok() {
                return Some(format!(
                    "【天下灾异 · {}】第{}路突发{}（烈度{}%）· 朝廷已悬赈济官契",
                    jianghu_world::SONG_CIRCUITS[usize::from(cid)].name_zh,
                    cid + 1,
                    kind.label_zh(),
                    sev / 100
                ));
            }
            None
        } else {
            let spread = self.crisis.step_crisis_propagation(rng);
            if spread > 0 {
                Some(format!(
                    "【路域灾潮蔓延】波及邻近 {} 路 · 当前在案灾情 {} 路",
                    spread,
                    self.crisis.active_crises_count()
                ))
            } else {
                None
            }
        }
    }

    pub fn hash_into(&self, h: &mut jianghu_core::StateHasher) {
        self.biopic.write_hash(h);
        self.crisis.write_hash(h);
        h.u64(self.ticks_elapsed)
            .u64(self.last_propagation_tick)
            .u32(self.auto_crisis_seed_cursor);
    }
}

/// M106 — Deterministic reducer actions for Outer Wave 4–5B Frontier Bosses & Secret Crypts (`R22–R31`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OuterBossCryptIntent {
    EngageBoss(u8),
    StrikeActiveBoss {
        damage: i32,
        poise_damage: i32,
        counter_match: bool,
    },
    DiscoverCrypt(u8),
    EnterCrypt(u8),
    AdvanceCryptRoom,
    SmashCryptProp,
    ExitCrypt,
}

/// Live combatant record for one M106 Outer Wave 4–5B Boss (`R22–R31`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OuterBossLiveEntry {
    pub idx: u8,
    pub region: WorldRegionId,
    pub hp: i32,
    pub max_hp: i32,
    pub poise: i32,
    pub max_poise: i32,
    pub atk_dmg: i32,
    pub phase: u8,
    pub max_phases: u8,
    pub x_mm: i32,
    pub z_mm: i32,
    pub elev_mm: i32,
    pub arena_radius_mm: i32,
    pub engaged: bool,
    pub defeated: bool,
    pub attack_cd_ticks: u16,
    pub windup_ticks: u16,
    pub windup_total: u16,
    pub active_counter: jianghu_world::BossCounterWeakness,
    pub loot_drop_tier: u8,
}

/// Live discovery & dungeon crawl progress for one M106 Secret Underground Crypt (`R22–R31`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OuterCryptLiveEntry {
    pub idx: u8,
    pub region: WorldRegionId,
    pub entrance_x_mm: i32,
    pub entrance_z_mm: i32,
    pub surface_elev_mm: i32,
    pub floor_elev_mm: i32,
    pub trigger: jianghu_world::CryptDiscoveryTrigger,
    pub room_count: u8,
    pub total_props: u16,
    pub discovered: bool,
    pub cleared: bool,
    pub rooms_cleared_mask: u8,
    pub props_broken_count: u16,
}

/// Per-tick strike/counter event emitted by an engaged M106 Outer Boss.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OuterBossStepOutcome {
    pub countered_by_player: bool,
    pub player_damage_taken: i32,
    pub boss_idx: Option<u8>,
    pub counter_kind: Option<jianghu_world::BossCounterWeakness>,
}

/// M106 — Complete live runtime container for all 10 Outer Wave 4–5B Bosses & Secret Crypts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OuterBossCryptState {
    pub bosses: Vec<OuterBossLiveEntry>,
    pub crypts: Vec<OuterCryptLiveEntry>,
    pub active_boss_idx: Option<u8>,
    pub active_crypt_idx: Option<u8>,
    pub active_crypt_room_idx: u8,
    pub return_x_mm: i32,
    pub return_z_mm: i32,
    pub return_elev_mm: i32,
    pub bosses_defeated_mask: u16,
    pub crypts_discovered_mask: u16,
    pub crypts_cleared_mask: u16,
    pub total_outer_boss_kills: u32,
    pub total_crypt_clears: u32,
    pub total_crypt_props_broken: u32,
}

impl Default for OuterBossCryptState {
    fn default() -> Self {
        Self::new()
    }
}

impl OuterBossCryptState {
    pub fn new() -> Self {
        let specs = outer_boss_crypt_specs();
        let mut bosses = Vec::with_capacity(specs.len());
        let mut crypts = Vec::with_capacity(specs.len());
        for (i, pair) in specs.iter().enumerate() {
            let b = &pair.boss;
            let c = &pair.crypt;
            let first_counter = b
                .phases
                .first()
                .map_or(jianghu_world::BossCounterWeakness::Deflect, |p| {
                    p.primary_counter
                });
            bosses.push(OuterBossLiveEntry {
                idx: i as u8,
                region: pair.region,
                hp: b.max_hp,
                max_hp: b.max_hp,
                poise: b.max_poise,
                max_poise: b.max_poise,
                atk_dmg: b.atk_dmg,
                phase: 1,
                max_phases: (b.phases.len() as u8).max(1),
                x_mm: b.arena_center_x_mm,
                z_mm: b.arena_center_z_mm,
                elev_mm: b.arena_elev_mm,
                arena_radius_mm: b.arena_clearance_radius_mm,
                engaged: false,
                defeated: false,
                attack_cd_ticks: 48,
                windup_ticks: 0,
                windup_total: 0,
                active_counter: first_counter,
                loot_drop_tier: b.loot_drop_tier,
            });
            crypts.push(OuterCryptLiveEntry {
                idx: i as u8,
                region: pair.region,
                entrance_x_mm: c.entrance_x_mm,
                entrance_z_mm: c.entrance_z_mm,
                surface_elev_mm: c.surface_elev_mm,
                floor_elev_mm: c.floor_elev_mm(),
                trigger: c.trigger,
                room_count: (c.rooms.len() as u8).max(1),
                total_props: c.total_destructible_props() as u16,
                discovered: false,
                cleared: false,
                rooms_cleared_mask: 0,
                props_broken_count: 0,
            });
        }
        Self {
            bosses,
            crypts,
            active_boss_idx: None,
            active_crypt_idx: None,
            active_crypt_room_idx: 0,
            return_x_mm: 0,
            return_z_mm: 0,
            return_elev_mm: 0,
            bosses_defeated_mask: 0,
            crypts_discovered_mask: 0,
            crypts_cleared_mask: 0,
            total_outer_boss_kills: 0,
            total_crypt_clears: 0,
            total_crypt_props_broken: 0,
        }
    }

    pub fn index_for_region(&self, region: WorldRegionId) -> Option<u8> {
        self.bosses
            .iter()
            .position(|b| b.region == region)
            .map(|i| i as u8)
    }

    pub fn active_boss(&self) -> Option<&OuterBossLiveEntry> {
        let idx = usize::from(self.active_boss_idx?);
        let b = self.bosses.get(idx)?;
        (b.engaged && !b.defeated && b.hp > 0).then_some(b)
    }

    pub fn engage_boss(&mut self, idx: u8) -> Option<&OuterBossLiveEntry> {
        let i = usize::from(idx);
        if i >= self.bosses.len() {
            return None;
        }
        for b in &mut self.bosses {
            b.engaged = false;
            b.windup_ticks = 0;
        }
        let b = &mut self.bosses[i];
        b.hp = b.max_hp;
        b.poise = b.max_poise;
        b.phase = 1;
        b.engaged = true;
        b.defeated = false;
        b.attack_cd_ticks = 30;
        b.windup_ticks = 0;
        b.windup_total = 0;
        self.active_boss_idx = Some(idx);
        Some(&self.bosses[i])
    }

    pub fn discover_crypt(&mut self, idx: u8) -> bool {
        let Some(c) = self.crypts.get_mut(usize::from(idx)) else {
            return false;
        };
        let newly = !c.discovered;
        c.discovered = true;
        self.crypts_discovered_mask |= 1u16 << (idx.min(15));
        newly
    }

    /// Advances active Outer Boss telegraph windups & counter windows deterministically (pure integer).
    pub fn step_tick(
        &mut self,
        player_x_mm: i32,
        player_z_mm: i32,
        player_elev_mm: i32,
        guard_held: bool,
        dash_pressed: bool,
        jump_pressed: bool,
    ) -> OuterBossStepOutcome {
        let Some(idx) = self.active_boss_idx else {
            return OuterBossStepOutcome::default();
        };
        let i = usize::from(idx);
        let Some(b) = self.bosses.get_mut(i) else {
            return OuterBossStepOutcome::default();
        };
        if !b.engaged || b.defeated || b.hp <= 0 {
            return OuterBossStepOutcome::default();
        }
        let specs = outer_boss_crypt_specs();
        let phase_idx = usize::from(b.phase.saturating_sub(1))
            .min(specs[i].boss.phases.len().saturating_sub(1));
        let phase_spec = &specs[i].boss.phases[phase_idx];

        let dx = i64::from(b.x_mm - player_x_mm);
        let dz = i64::from(b.z_mm - player_z_mm);
        let dist2 = dx * dx + dz * dz;
        let arena_reach = i64::from(b.arena_radius_mm + 4_000);
        if dist2 > arena_reach * arena_reach || (b.elev_mm - player_elev_mm).abs() > 8_500 {
            return OuterBossStepOutcome::default();
        }

        if b.windup_ticks > 0 {
            b.windup_ticks -= 1;
            let counter_matched = b.windup_ticks <= 12
                && match b.active_counter {
                    jianghu_world::BossCounterWeakness::Deflect
                    | jianghu_world::BossCounterWeakness::SeeThrough => guard_held,
                    jianghu_world::BossCounterWeakness::Mikiri => dash_pressed,
                    jianghu_world::BossCounterWeakness::JumpVault => jump_pressed,
                };
            if counter_matched {
                b.windup_ticks = 0;
                b.attack_cd_ticks = 48;
                b.poise = (b.poise - 120).max(0);
                return OuterBossStepOutcome {
                    countered_by_player: true,
                    player_damage_taken: 0,
                    boss_idx: Some(idx),
                    counter_kind: Some(b.active_counter),
                };
            }
            if b.windup_ticks == 0 {
                b.attack_cd_ticks = 52;
                let strike_r = 5_800i64;
                if dist2 <= strike_r * strike_r {
                    let scaled = ((i64::from(b.atk_dmg) * i64::from(phase_spec.aggression_bps))
                        / 10_000)
                        .clamp(12, 180) as i32;
                    let taken = if guard_held { scaled / 3 } else { scaled };
                    return OuterBossStepOutcome {
                        countered_by_player: false,
                        player_damage_taken: taken,
                        boss_idx: Some(idx),
                        counter_kind: Some(b.active_counter),
                    };
                }
            }
        } else if b.attack_cd_ticks > 0 {
            b.attack_cd_ticks -= 1;
        } else {
            let win = phase_spec.telegraph_window_ticks.clamp(18, 90);
            b.windup_ticks = win;
            b.windup_total = win;
            b.active_counter = phase_spec.primary_counter;
        }
        OuterBossStepOutcome::default()
    }

    /// Deals damage/posture to the engaged outer boss; returns `(dealt_dmg, phase_shifted, defeated_now)`.
    pub fn damage_active_boss(
        &mut self,
        damage: i32,
        poise_damage: i32,
        counter_match: bool,
    ) -> Option<(u8, i32, bool, bool)> {
        let idx = self.active_boss_idx?;
        let b = self.bosses.get_mut(usize::from(idx))?;
        if !b.engaged || b.defeated || b.hp <= 0 {
            return None;
        }
        let mult_bps: i64 = if counter_match || b.poise == 0 {
            15_000
        } else {
            10_000
        };
        let dealt = ((i64::from(damage.max(1)) * mult_bps) / 10_000) as i32;
        let poise_hit = if counter_match {
            poise_damage.max(120)
        } else {
            poise_damage.max(24)
        };
        let prev_phase = b.phase;
        b.hp = (b.hp - dealt).max(0);
        b.poise = (b.poise - poise_hit).max(0);
        if b.poise == 0 && b.hp > 0 {
            // Posture break bonus deathblow chunk & reset posture bar for next exchange
            b.hp = (b.hp - (b.max_hp / 6).max(120)).max(0);
            b.poise = b.max_poise;
        }
        let mut defeated_now = false;
        if b.hp == 0 {
            b.defeated = true;
            b.engaged = false;
            b.phase = b.max_phases;
            b.windup_ticks = 0;
            self.active_boss_idx = None;
            self.bosses_defeated_mask |= 1u16 << (idx.min(15));
            self.total_outer_boss_kills = self.total_outer_boss_kills.saturating_add(1);
            defeated_now = true;
        } else if b.max_phases >= 3 && b.hp * 3 <= b.max_hp {
            b.phase = 3;
        } else if b.max_phases >= 2 && b.hp * 2 <= b.max_hp {
            b.phase = 2;
        }
        let phase_shifted = b.phase != prev_phase;
        Some((idx, dealt, phase_shifted, defeated_now))
    }

    pub fn hash_into(&self, h: &mut jianghu_core::StateHasher) {
        h.bytes(b"jianghu.m106.outer_boss_crypt.v1")
            .u8(self.active_boss_idx.unwrap_or(255))
            .u8(self.active_crypt_idx.unwrap_or(255))
            .u8(self.active_crypt_room_idx)
            .i32(self.return_x_mm)
            .i32(self.return_z_mm)
            .i32(self.return_elev_mm)
            .u32(u32::from(self.bosses_defeated_mask))
            .u32(u32::from(self.crypts_discovered_mask))
            .u32(u32::from(self.crypts_cleared_mask))
            .u32(self.total_outer_boss_kills)
            .u32(self.total_crypt_clears)
            .u32(self.total_crypt_props_broken);
        for b in &self.bosses {
            h.u8(b.idx)
                .i32(b.hp)
                .i32(b.poise)
                .u8(b.phase)
                .u8(u8::from(b.engaged))
                .u8(u8::from(b.defeated))
                .u32(u32::from(b.windup_ticks))
                .u32(u32::from(b.attack_cd_ticks));
        }
        for c in &self.crypts {
            h.u8(c.idx)
                .u8(u8::from(c.discovered))
                .u8(u8::from(c.cleared))
                .u8(c.rooms_cleared_mask)
                .u32(u32::from(c.props_broken_count));
        }
    }
}

/// M110 — Canonical outcome tags routed through `PlayerIntent::story_choice` into `SimWorld`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum StoryOutcomeKind {
    #[default]
    Deferred = 0,
    M105Ch1CulinaryOath = 1,
    M105Ch1MartialOath = 2,
    M105Ch1TradeOath = 3,
    M106JianmenBlastOpen = 4,
    M106JianmenStrengthOpen = 5,
    M106JianmenBearOpen = 6,
    M106YueluBellOpen = 7,
    M106YueluMirrorOpen = 8,
    M106YueluShortcutOpen = 9,
    Custom = 255,
}

impl StoryOutcomeKind {
    pub fn from_tag(tag: &str) -> Self {
        match tag {
            "deferred" => Self::Deferred,
            "m105_ch1_culinary_oath" => Self::M105Ch1CulinaryOath,
            "m105_ch1_martial_oath" => Self::M105Ch1MartialOath,
            "m105_ch1_trade_oath" => Self::M105Ch1TradeOath,
            "m106_jianmen_blast_open" => Self::M106JianmenBlastOpen,
            "m106_jianmen_strength_open" => Self::M106JianmenStrengthOpen,
            "m106_jianmen_bear_open" => Self::M106JianmenBearOpen,
            "m106_yuelu_bell_open" => Self::M106YueluBellOpen,
            "m106_yuelu_mirror_open" => Self::M106YueluMirrorOpen,
            "m106_yuelu_shortcut_open" => Self::M106YueluShortcutOpen,
            _ => Self::Custom,
        }
    }

    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Deferred,
            1 => Self::M105Ch1CulinaryOath,
            2 => Self::M105Ch1MartialOath,
            3 => Self::M105Ch1TradeOath,
            4 => Self::M106JianmenBlastOpen,
            5 => Self::M106JianmenStrengthOpen,
            6 => Self::M106JianmenBearOpen,
            7 => Self::M106YueluBellOpen,
            8 => Self::M106YueluMirrorOpen,
            9 => Self::M106YueluShortcutOpen,
            _ => Self::Custom,
        }
    }

    pub const fn summary_zh(self) -> &'static str {
        match self {
            Self::Deferred => "暂记此事，待后再定",
            Self::M105Ch1CulinaryOath => "清河立灶 · 以味济世（第一章庖厨志推进）",
            Self::M105Ch1MartialOath => "仗剑护商 · 江湖侠誓（第一章武学志推进）",
            Self::M105Ch1TradeOath => "通商惠民 · 盐茶行约（第一章商道志推进）",
            Self::M106JianmenBlastOpen => "火雷破岩 · 剑门暗窟石门已启",
            Self::M106JianmenStrengthOpen => "内功推石 · 剑门地宫秘道显现",
            Self::M106JianmenBearOpen => "驭兽撼崖 · 剑门秘窟全启且侠侣同心",
            Self::M106YueluBellOpen => "古钟和鸣 · 岳麓碑林地宫开启",
            Self::M106YueluMirrorOpen => "铜镜聚光 · 岳麓暗窟石印洞开",
            Self::M106YueluShortcutOpen => "轻功探壁 · 岳麓书院密道现世",
            Self::Custom => "江湖抉择已铭记",
        }
    }
}

/// M110 — Pure `Copy` story choice command dispatched through `SimWorld::step(PlayerIntent)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoryChoiceIntent {
    pub encounter_idx: u8,
    pub choice_idx: u8,
    pub outcome: StoryOutcomeKind,
    pub reputation_delta: i16,
}

/// M110 — Persistent deterministic ledger of story encounter outcomes & reputation consequences.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoryLedgerState {
    pub resolved_encounters_mask: u32,
    pub total_reputation_delta: i32,
    pub choices_made_total: u32,
    pub last_encounter_id: u8,
    pub last_choice_idx: u8,
    pub last_outcome: StoryOutcomeKind,
    pub outcome_flags_mask: u64,
}

impl StoryLedgerState {
    pub fn hash_into(&self, h: &mut jianghu_core::StateHasher) {
        h.bytes(b"jianghu.m110.story_ledger.v1")
            .u32(self.resolved_encounters_mask)
            .i32(self.total_reputation_delta)
            .u32(self.choices_made_total)
            .u8(self.last_encounter_id)
            .u8(self.last_choice_idx)
            .u8(self.last_outcome as u8)
            .u64(self.outcome_flags_mask);
    }
}

/// ADV-04 deterministic pure-integer input-buffer window (`6` ticks = `100 ms` at 60 Hz).
pub const INPUT_BUFFER_TICKS: u8 = 6;
/// ADV-04 deterministic pure-integer ledge coyote-time grace (`6` ticks = `100 ms` at 60 Hz).
pub const COYOTE_TIME_TICKS: u8 = 6;

/// M49 — Imperial Exam Hall & Song Scholar Pavilion venues where the hero can sit
/// the live 8-invariant Northern Song Narrative & Civil-Martial Examination (`[V]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum NarrativeExamVenue {
    QixiaScholarPavilion = 0,
    BianjingImperialExamHall = 1,
    YueluAcademyHall = 2,
    WhiteDeerAcademyHall = 3,
}

impl NarrativeExamVenue {
    pub const ALL: [Self; 4] = [
        Self::QixiaScholarPavilion,
        Self::BianjingImperialExamHall,
        Self::YueluAcademyHall,
        Self::WhiteDeerAcademyHall,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::BianjingImperialExamHall,
            2 => Self::YueluAcademyHall,
            3 => Self::WhiteDeerAcademyHall,
            _ => Self::QixiaScholarPavilion,
        }
    }

    #[inline]
    pub const fn for_region(region: WorldRegionId) -> Self {
        match region {
            WorldRegionId::BianjingMetro => Self::BianjingImperialExamHall,
            WorldRegionId::HengshanYuelu => Self::YueluAcademyHall,
            WorldRegionId::LushanWhiteDeer => Self::WhiteDeerAcademyHall,
            _ => Self::QixiaScholarPavilion,
        }
    }

    #[inline]
    pub const fn region(self) -> WorldRegionId {
        match self {
            Self::QixiaScholarPavilion => WorldRegionId::QingheTown,
            Self::BianjingImperialExamHall => WorldRegionId::BianjingMetro,
            Self::YueluAcademyHall => WorldRegionId::HengshanYuelu,
            Self::WhiteDeerAcademyHall => WorldRegionId::LushanWhiteDeer,
        }
    }

    #[inline]
    pub const fn anchor_mm(self) -> (i32, i32) {
        match self {
            // Qinghe Qixia Academy Forecourt (`栖霞书院前庭`, beside ScrollBookshelf, clear of pond nodes)
            Self::QixiaScholarPavilion => (24_200, 50_600),
            // Bianjing Imperial Exam Hall (`汴京贡院`) clear of BountyBoard & Fanlou Banquet
            Self::BianjingImperialExamHall => (116_000, 108_000),
            // Mount Heng Yuelu Academy Minglun Lecture Hall (`-400_000 + 16_000, 3_500_000 - 16_000`)
            Self::YueluAcademyHall => (-384_000, 3_484_000),
            // Lushan White Deer Grotto Lisheng Lecture Hall (`3_400_000 - 16_000, 4_200_000 - 14_000`)
            Self::WhiteDeerAcademyHall => (3_384_000, 4_186_000),
        }
    }

    #[inline]
    pub const fn interact_radius_mm(self) -> i32 {
        match self {
            Self::QixiaScholarPavilion | Self::BianjingImperialExamHall => 3_600,
            Self::YueluAcademyHall | Self::WhiteDeerAcademyHall => 4_200,
        }
    }

    #[inline]
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::QixiaScholarPavilion => "栖霞书院 · 荷塘策试亭",
            Self::BianjingImperialExamHall => "汴京贡院 · 礼部策试堂",
            Self::YueluAcademyHall => "南岳岳麓书院 · 明伦讲堂",
            Self::WhiteDeerAcademyHall => "庐山白鹿洞 · 礼圣讲堂",
        }
    }
}

/// M49 — Imperial Civil-Martial Examination rank conferred by live `NarrativeExam` sittings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum NarrativeExamTitle {
    Unranked = 0,
    Xiucai = 1,
    Jinshi = 2,
    Zhuangyuan = 3,
}

impl NarrativeExamTitle {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Xiucai,
            2 => Self::Jinshi,
            3 => Self::Zhuangyuan,
            _ => Self::Unranked,
        }
    }

    #[inline]
    pub const fn from_passed_count(passed: u8) -> Self {
        if passed >= crate::narrative_exam::EXAM_INVARIANT_COUNT as u8 {
            Self::Zhuangyuan
        } else if passed >= 6 {
            Self::Jinshi
        } else if passed >= 4 {
            Self::Xiucai
        } else {
            Self::Unranked
        }
    }

    #[inline]
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Unranked => "白衣士子",
            Self::Xiucai => "解元 · 乡试举首",
            Self::Jinshi => "贡士 · 会试魁首",
            Self::Zhuangyuan => "状元及第 · 文武双绝",
        }
    }

    #[inline]
    pub const fn label_en(self) -> &'static str {
        match self {
            Self::Unranked => "Candidate",
            Self::Xiucai => "Xiucai",
            Self::Jinshi => "Jinshi",
            Self::Zhuangyuan => "Zhuangyuan",
        }
    }
}

/// M49 — Live deterministic runtime state for the Northern Song Imperial Narrative Examination.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NarrativeExamState {
    pub passed_invariants_mask: u8,
    pub latest_score_bps: u16,
    pub best_score_bps: u16,
    pub exams_completed: u32,
    pub reputation_awarded_total: u32,
    pub stipend_awarded_wen: u32,
    pub venues_completed_mask: u8,
    pub title_rank: u8,
    pub last_exam_tick: u64,
    pub last_venue: u8,
    pub last_exam_hash_lo: u64,
}

/// Canonical M49 live runtime examination type exposed to `SimWorld`, `save_v2`, and UI surfaces.
pub type NarrativeExam = NarrativeExamState;

impl NarrativeExamState {
    #[inline]
    pub const fn passed_count(&self) -> u8 {
        self.passed_invariants_mask.count_ones() as u8
    }

    #[inline]
    pub const fn title(&self) -> NarrativeExamTitle {
        NarrativeExamTitle::from_u8(self.title_rank)
    }

    pub fn hash_into(&self, h: &mut jianghu_core::StateHasher) {
        h.bytes(b"jianghu.m49.narrative_exam.v1")
            .u8(self.passed_invariants_mask)
            .u32(u32::from(self.latest_score_bps))
            .u32(u32::from(self.best_score_bps))
            .u32(self.exams_completed)
            .u32(self.reputation_awarded_total)
            .u32(self.stipend_awarded_wen)
            .u8(self.venues_completed_mask)
            .u8(self.title_rank)
            .u64(self.last_exam_tick)
            .u8(self.last_venue)
            .u64(self.last_exam_hash_lo);
    }
}

/// M34 — Live Tomb Guard enemy patrolling inside the subterranean PCG Tomb-City (zero extra SoA bytes!).
#[derive(Clone, Debug)]
pub struct TombGuardLive {
    pub id: u8,
    pub x_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub hp: i32,
    pub max_hp: i32,
    pub is_elite: bool,
    pub alive: bool,
    pub hit_flash: u8,
    pub attack_cd: u16,
    pub anim_phase: u16,
}

/// M34 — Unique Multi-Phase Subterranean Tomb Boss with posture/stagger, elemental/weapon weaknesses,
/// and Phase 2 enrage mechanics (`镇陵玄甲将军` / `玄冥冰魄圣女` / `赤焰地龙妖王`).
#[derive(Clone, Debug)]
pub struct TombBossLiveState {
    pub kind: TombBossKind,
    pub alive: bool,
    pub x_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub hp: i32,
    pub max_hp: i32,
    pub poise: i32,
    pub max_poise: i32,
    pub phase: u8,
    pub stagger_ticks: u16,
    pub attack_cd: u16,
    pub hit_flash: u8,
    pub frost_shield_hp: i32,
    pub weakness_hits: u32,
    pub defeated_this_run: bool,
    pub anim_phase: u16,
}

/// M34 — Physical glowing loot drop pillar spawned in the Boss Vault with transparent basis-point tier.
#[derive(Clone, Debug)]
pub struct SimTombLootDrop {
    pub id: u32,
    pub x_mm: i32,
    pub z_mm: i32,
    pub tier: u8,
    pub rarity_code: u8,
    pub drop_rate_bps: u16,
    pub label_zh: String,
    pub collected: bool,
}

/// M34 — Complete deterministic subterranean PCG Underground Tomb-City runtime state.
#[derive(Clone, Debug)]
pub struct ActiveTombState {
    pub world_seed: u64,
    pub layout: TombDungeonLayout,
    pub active_inside: bool,
    pub layout_revision: u32,
    pub return_x_mm: i32,
    pub return_z_mm: i32,
    pub run_counts: [u32; 6],
    pub total_clears: u32,
    pub secret_luck_bps: u16,
    pub prop_broken: Vec<bool>,
    pub guards: Vec<TombGuardLive>,
    pub boss: TombBossLiveState,
    pub loot_drops: Vec<SimTombLootDrop>,
}

impl ActiveTombState {
    pub fn new(world_seed: u64, site: TombSiteId, run_index: u32, revision: u32) -> Self {
        let layout = TombDungeonLayout::generate(world_seed, site, run_index);
        let prof = layout.boss_kind.profile();
        let meta = site.meta();
        let prop_broken = vec![false; layout.props.len()];
        let guards = layout
            .mob_spawns
            .iter()
            .enumerate()
            .map(|(i, m)| TombGuardLive {
                id: i as u8,
                x_mm: m.x_mm,
                z_mm: m.z_mm,
                yaw_u16: 16_384,
                hp: if m.is_elite { 260 } else { 155 },
                max_hp: if m.is_elite { 260 } else { 155 },
                is_elite: m.is_elite,
                alive: true,
                hit_flash: 0,
                attack_cd: 45 + (i as u16) * 18,
                anim_phase: (i as u16) * 11_000,
            })
            .collect();
        let boss = TombBossLiveState {
            kind: layout.boss_kind,
            alive: true,
            x_mm: layout.boss_x_mm,
            z_mm: layout.boss_z_mm,
            yaw_u16: 16_384,
            hp: prof.max_hp,
            max_hp: prof.max_hp,
            poise: prof.max_poise,
            max_poise: prof.max_poise,
            phase: 1,
            stagger_ticks: 0,
            attack_cd: 65,
            hit_flash: 0,
            frost_shield_hp: 0,
            weakness_hits: 0,
            defeated_this_run: false,
            anim_phase: 0,
        };
        Self {
            world_seed,
            layout,
            active_inside: false,
            layout_revision: revision,
            return_x_mm: meta.entrance_x_mm,
            return_z_mm: meta.entrance_z_mm + 2_200,
            run_counts: [0; 6],
            total_clears: 0,
            secret_luck_bps: 0,
            prop_broken,
            guards,
            boss,
            loot_drops: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayerIntent {
    /// Quantized planar left-stick input in `[-1000, 1000]`.
    pub move_x: i16,
    pub move_z: i16,
    /// Quantized planar right-stick / mouse-focus aim vector in `[-1000, 1000]`.
    pub aim_x: i16,
    pub aim_z: i16,
    /// Tap face button `X`/`Y`/`B` (`0`/`1`/`2`) to arm offering slot.
    pub select_slot: Option<u8>,
    /// Shoulder button flip `-1` (`LB`) or `+1` (`RB`).
    pub page_delta: i8,
    /// Simultaneous Soul Sacrifice combo (`RB`/`LB` + face button or direct hotkey).
    pub select_page_and_slot: Option<(u8, u8)>,
    /// `RT` / Left Mouse hold to charge telegraph, release to unleash armed offering.
    pub trigger_held: bool,
    /// UI took control during a charge. Cancel without treating focus loss as a cast.
    pub cancel_charge: bool,
    /// `LT` / Right Mouse hold for Qi Guard & opening deflect window.
    pub guard_held: bool,
    /// `A` / Space tap for Qinggong dash with evade frames & ink ghost trail.
    pub dash_pressed: bool,
    /// `LB + RB` / `F` tap to unleash the page-specific `绝学` rage ultimate when `rage_bps == 10_000`.
    pub trigger_ultimate: bool,
    /// `U` tap to cycle equipped Song sect uniform visually & cosmetically.
    pub cycle_uniform: bool,
    /// Switch respec-free `经脉` meridian stance from the drawer or D-pad.
    pub cycle_meridian: bool,
    /// Explicit equipment-drawer reforge via `RngStreamId::Loot`.
    pub reforge_slot: Option<u8>,
    /// Lossless `灵玉` inlay swap `(equip_slot, socket_idx, spare_bag_idx)`.
    pub swap_inlay: Option<(u8, u8, u8)>,
    /// `H` tap for deterministic `三合一` (3-into-1) zero-break tiered gem upgrade.
    pub fuse_jades: bool,
    /// `V` tap to open the nearest unopened treasure chest.
    pub interact_pressed: bool,
    /// Clicking a gear row in `KeyC` `战利藏器` swaps that stashed item straight onto the hero.
    pub equip_stash_idx: Option<u8>,
    /// Tap `X` (or click `熔炼` in `KeyC`) to smelt a surplus stashed piece into copper & a `灵玉`.
    pub salvage_stash_idx: Option<u8>,
    /// Click `重置秘境` in the character drawer to reset all raid strongholds,
    /// respawn raid bosses/guards at escalated `raid_tier`, and re-arm all treasure chests.
    pub reset_raids: bool,
    /// M14: Regional post-station / ferry travel destination (`0..4` -> `WorldRegionId`).
    pub travel_region: Option<u8>,
    /// M15: Cook a Song culinary/alchemy recipe (`0..4` -> `RecipeId`).
    pub cook_recipe: Option<u8>,
    /// M15: Lodge overnight at an inn bed (60文, advances day, restores vitals, grants `安枕养神`).
    pub rest_at_inn: bool,
    /// M15: Sell 1 unit of `MaterialKind` at current region's dynamic arbitrage price.
    pub sell_material: Option<u8>,
    /// M15: Ore-enhanced master forging on `slot_idx` (`4★–6★` guaranteed, consumes 1 ore + 260文).
    pub ore_forge_slot: Option<u8>,
    /// M20: `轻功` vertical leap / mid-air cloud-step (`Space`) for rooftop parkour,
    /// mountain cliff vaults, and breaking straight through high-rise building windows!
    pub jump_pressed: bool,
    /// M20–M21: Classic Menpai (`门派`) signature art (`Key4`–`Key9` -> `0..=5 = MenpaiSkillId`).
    pub cast_menpai_skill: Option<u8>,
    /// M23: Cycle active Menpai sect identity (`KeyP` -> 丐帮 / 大理天龙 / 武当派 / 逍遥派).
    pub cycle_menpai: bool,
    /// M32: Cycle equipped martial weapon archetype (`KeyI` -> 长剑/大刀/长枪/盘龙棍/铁扇/双匕).
    pub cycle_weapon: bool,
    /// M32: Attune equipped gear into a 6-piece martial suit preset (`1..=6` -> `EquipSetId`).
    pub attune_suit: Option<u8>,
    /// M32: Trigger one of the 13 detailed living-world activities (`1..=13` -> `ActivityKind`).
    pub trigger_activity: Option<u8>,
    /// M33: Mount / dismount nearest Northern Song Warhorse (`KeyR`) or whistle-summon outdoors.
    pub toggle_mount: bool,
    /// M34: Deterministically reset & regenerate the current PCG Underground Tomb-City (`run_index += 1`)
    /// for repeatable Boss & tiered-loot farming!
    pub reset_tomb_dungeon: bool,
    /// M36: Stoneshard-inspired Tracker Sense (`望气寻踪`, `F8`) revealing hidden tracks, herbs & sites.
    pub scout_pressed: bool,
    /// M39: Execute 5-stage Northern Song culinary pipeline `(dish_id 0..36, vessel_u8 0..8)`.
    pub cook_song_dish: Option<(u8, u8)>,
    /// M41: Advance Culinary Master Biopic chapter / extreme frontier expedition / Viceroy vault heist /
    /// Bergson Creative Evolution dish synthesis (`0`=Brigade, `1..=8`=Extreme Frontier, `10..=13`=Vault Heist,
    /// `20`=Romance & Power Web, `21`=Banquet Trial, `22`=Creative Evolution Dish, `255`=Auto Next Chapter).
    pub biopic_action: Option<u8>,
    /// M56: Cycle dynamic Northern Song weather regime (`F4` live weather preview).
    pub cycle_weather: bool,
    /// M56: Pin a specific `WeatherRegime` (`0..=5`) deterministically for showcases & testing.
    pub set_weather: Option<u8>,
    /// M57: Start a Sacred Mountain Menpai Boss Sparring Trial (`Some(0)` Huashan, `Some(1)` Emei, `Some(2)` Shaolin).
    pub start_mountain_trial: Option<u8>,
    /// M60: Charter a Northern Song *Fuchuan* ocean junk along a Maritime Silk Road route (`0..=3`).
    pub launch_voyage: Option<u8>,
    /// M60: Cycle Northern Song seasonal festival preview (backquote).
    pub cycle_festival: bool,
    /// M60: Pin a specific Northern Song seasonal festival (`0..=3`) deterministically for showcases & testing.
    pub set_festival: Option<u8>,
    /// M73: Interact with an Imperial Song Convoy `(convoy_id 0..12, mode: 0=Escort&Arbitrage, 1=BoardPassage)`.
    pub convoy_action: Option<(u8, u8)>,
    /// M80: Start a Tiered Wuxia Legend Boss Duel (`0..=5` -> `WuxiaLegendBossId`: T1 ShenTanhua .. T5+ APEX Xiongba).
    pub start_legend_duel: Option<u8>,
    /// M83: Stormveil Multi-Storey Citadel Raid action (`1=Qinggong Shortcut`, `2=Breach Balcony`,
    /// `3=Loot Set Chest`, `4=Open Secret Tomb Portal & Awaken Iron Pagoda Boss`, `5=Strike Boss`).
    pub citadel_action: Option<u8>,
    /// M84: Interactive Festival Gameplay action (`1=Board/Disembark Lantern Boat`,
    /// `2=Release Custom Imperial Wishing Lantern`, `3=Chabaixi Diancha Whisk Stroke`, `4=Cycle Blessing`).
    pub festival_action: Option<u8>,
    /// M88: Subterranean Tomb-City Bronze-Mirror Light-Beam Puzzle action
    /// (`0..=2=Rotate Mirror +45°`, `10=Align Next Mirror`, `11=Claim Unlocked Jade Seal Relic Vault`,
    /// `20..=25=Enter Tomb Site 0..=5`, `255=Exit Tomb to Overworld`).
    pub tomb_mirror_action: Option<u8>,
    /// M89: Companion Squad Co-op AI action
    /// (`0..=2=Toggle Recruit LinWan/SuShusheng/ZhanButou`, `10..=13=Order Follow/Guard/ComboStrike/Rest`,
    /// `20..=22=Co-op Combo TwinSwordHarmony/GuqinSonicShatter/IronChainDragonBind`, `30=Recruit All 3`).
    pub companion_action: Option<u8>,
    /// M90: Song Culinary Mastery interactive 4-stage wok-cooking & tasting action
    /// (`0..=5=Start Prep for Regional Specialty Dish 0..=5`, `10=Commit Heat Control`,
    /// `11=Commit Glaze & Plate`, `12=Complete Patron Tasting`, `20=Auto-Advance Active Stage`).
    pub culinary_action: Option<u8>,
    /// M92: Seasonal Song Tavern Banquet & Culinary Tournament action
    /// (`0..=2=Open Tournament at Qinghe/Bianjing/Linan`, `10..=15=Serve Specialty Dish 0..=5 for active course`,
    /// `20=Auto-Advance Banquet Tournament`).
    pub banquet_action: Option<u8>,
    /// M95: Dynamic Imperial Bounty & Merchant Guild Commission Board action
    /// (`0..=3=Accept Slot`, `10..=13=Progress Slot`, `20..=23=Claim Purse & Rotate`,
    /// `30=Refresh Open Slots`, `40=Smart Next Interactive Step`).
    pub bounty_action: Option<u8>,
    /// M105: Living Campaign 8-chapter biopic DAG & 23-circuit crisis relief reducer action.
    pub living_campaign_action: Option<LivingCampaignIntent>,
    /// M106: Outer Wave 4–5B Frontier Bosses & Secret Underground Crypts (`R22–R31`) reducer action.
    pub outer_boss_crypt_action: Option<OuterBossCryptIntent>,
    /// M110: Guoman Story Encounter branching RPG choice applied strictly inside `SimWorld::step`.
    pub story_choice: Option<StoryChoiceIntent>,
    /// M49: Imperial Exam Hall / Scholar Pavilion live examination action
    /// (`0..=3` specific venue, `255` = active region's scholar venue).
    pub narrative_exam_action: Option<u8>,
    /// B8: Pin (`Some(Some(region))`) or clear (`Some(None)`) a distant horizon landmark target without teleporting.
    pub pin_horizon_landmark: Option<Option<WorldRegionId>>,
    /// B8: Toggle autonomous overland waypoint pursuit (`pathfollow_engaged`) toward `horizon_nav.active_target`.
    pub toggle_horizon_pathfollow: bool,
    /// Wave `U2`: Optional explicit freeform martial guard stance (`0..=10` -> `GuardStanceV2`).
    pub freeform_guard_stance: Option<u8>,
    /// Wave `U2`: Optional explicit simultaneous offense+defense compound strike (`1..=6` -> `CompoundTechniqueKind`).
    pub freeform_compound_strike: Option<u8>,
    /// Wave `U2`: Physical shoulder/pommel shove impulse edge (ZMP slip-step / stair dismount).
    pub freeform_shove_pressed: bool,
    /// Wave `U2`: Mid-windup feint cancel edge (cancels committed swing into center guard).
    pub freeform_feint_cancel: bool,
}

impl PlayerIntent {
    /// This also tells the client whether the simulation can accept a queued edge now.
    pub fn breaks_hitstop(&self) -> bool {
        self.travel_region.is_some()
            || self.start_legend_duel.is_some()
            || self.citadel_action.is_some()
            || self.festival_action.is_some()
            || self.tomb_mirror_action.is_some()
            || self.companion_action.is_some()
            || self.culinary_action.is_some()
            || self.banquet_action.is_some()
            || self.bounty_action.is_some()
            || self.living_campaign_action.is_some()
            || self.outer_boss_crypt_action.is_some()
            || self.story_choice.is_some()
            || self.narrative_exam_action.is_some()
            || self.pin_horizon_landmark.is_some()
            || self.toggle_horizon_pathfollow
    }

    /// Level inputs may span fixed ticks. Everything else is an edge, including
    /// new commands added later, so a catch-up tick must explicitly opt in here.
    pub fn held_only(self) -> Self {
        Self {
            move_x: self.move_x,
            move_z: self.move_z,
            aim_x: self.aim_x,
            aim_z: self.aim_z,
            trigger_held: self.trigger_held,
            guard_held: self.guard_held,
            ..Self::default()
        }
    }
}

#[derive(Clone, Debug)]
pub struct PlayerState {
    pub x_mm: i32,
    pub z_mm: i32,
    /// Vertical height above sea level (`0` on ground/1F, `~3500 mm` on 2F, `~7000 mm` on 3F, up to `16m+` on peaks/roofs).
    pub elevation_mm: i32,
    /// Vertical velocity (`mm/s`) for deterministic `轻功` leaps, cloud-steps, and rooftop landings.
    pub vel_y_mm: i32,
    /// Number of mid-air `轻功` jumps spent since leaving ground/rooftop (`0..=max_air_jumps`).
    pub air_jumps_used: u8,
    /// True while standing or striding across a walkable building rooftop (`飞檐屋脊`).
    pub on_rooftop: bool,
    /// Countdown flash ticks after smashing straight through a high-rise building window (`破窗入阁`).
    pub window_breach_flash: u8,
    /// M21 `丐帮 · 飞龙在天`: remaining ticks while twin 3D dragon sentries revolve around the hero.
    pub feilong_sentry_ticks: u16,
    /// M21 `大理天龙 · 六脉神剑`: remaining ticks in continuous move-and-fire wave shooter mode.
    pub liumai_stream_ticks: u16,
    /// Current walkable building storey (`0` = ground/1F, `1` = 2F, `2` = 3F).
    pub floor_level: u8,
    pub vel_x_mm: i32,
    pub vel_z_mm: i32,
    pub yaw_u16: u16,
    pub move_yaw_u16: u16,
    pub hp: i32,
    pub max_hp: i32,
    pub qi_x10: i32,
    pub max_qi_x10: i32,
    /// Deterministic `绝学` (MFF T3-equivalent) rage gauge in `0..=10_000`.
    pub rage_bps: u16,
    /// Escalating hit-streak `怒火` ramp stacks (`0..=8`).
    pub fury_ramp_stacks: u8,
    pub fury_ramp_timer: u16,
    /// Remaining `霸体` super-armor frames (Stage-2 overcharge release & ultimate cast).
    pub super_armor_ticks: u8,
    /// Remaining invulnerability frames during `绝学` ultimate launch.
    pub ultimate_iframe_ticks: u8,
    pub active_ultimate_page: u8,
    /// Remaining `action_ticks` threshold at or below which delay-cancel (`dc`) awards bonus rage.
    pub cancel_tick_gate: u8,
    pub dc_flash_ticks: u8,
    pub last_dc_count: u32,
    pub anim_state: u8,
    pub anim_phase: u16,
    pub action_ticks: u8,
    pub action_total: u8,
    /// M18 contextual gather / clue-inspect / lever-pull / craft crouch gesture countdown.
    pub interact_anim_ticks: u8,
    /// M32 active living-world activity & animation clock (all 13 user-requested interactions!).
    pub active_activity: ActivityKind,
    pub activity_ticks: u16,
    pub activity_total: u16,
    pub activity_target_npc: Option<u32>,
    pub activity_bubble_zh: &'static str,
    pub dash_ticks: u8,
    pub dash_cd: u8,
    pub dash_yaw_u16: u16,
    pub guard_ticks: u16,
    pub hit_flash: u8,
    pub combo_hits: u32,
    pub combo_timer: u16,
    pub kills: u32,
    pub last_delivery: DeliveryKind,
    pub active_building: Option<BuildingId>,
    pub room_name_zh: &'static str,
    pub is_indoors: bool,
    /// M33: Index into `SimWorld::horse_mounts` when riding horseback (`KeyR`).
    pub mounted_horse_idx: Option<u8>,
    pub gallop_step_cd: u8,
    /// ADV-04 pure-integer input buffers (`0..=INPUT_BUFFER_TICKS`) and ledge coyote grace (`0..=COYOTE_TIME_TICKS`).
    pub jump_buffer_ticks: u8,
    pub dash_buffer_ticks: u8,
    pub attack_buffer_ticks: u8,
    pub attack_buffer_stage: u8,
    pub menpai_buffer_skill: Option<u8>,
    pub menpai_buffer_ticks: u8,
    pub coyote_ticks: u8,
    pub jumped_from_ground: bool,
    /// M2: Planted-boot pivot-braking countdown (`8` ticks = `133 ms` on `> 115°` sprint/gallop reversal).
    pub pivot_brake_ticks: u8,
}

impl PlayerState {
    /// True while releasing the next Offering cancels recovery cleanly (`dc`) for bonus rage.
    #[inline]
    pub const fn in_dc_window(&self) -> bool {
        self.action_ticks > 0
            && self.cancel_tick_gate > 0
            && self.action_ticks <= self.cancel_tick_gate
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillFieldKind {
    FlameCaldera,
    FrostStorm,
    ThunderArray,
    SwordRainUlt,
    MagmaDomainUlt,
    StormJudgementUlt,
    /// M20 `丐帮 · 天下无狗` fractured jade-gold ground dragon roaring vortex field.
    DragonGroundRoar,
    /// M21 `武当星宿 · 北斗神兽天象阵` Big Dipper astrology chart + falling starlight swords.
    StarChartDomain,
    /// M32 `峨眉派 · 冰魄广寒莲` translucent 3D frost-crystal lotus freezing domain.
    FrostLotusField,
    /// M32 `姑苏醉仙 · 落英醉仙舞` swirling peach-blossom petal sword-dance cyclone.
    PeachBlossomCyclone,
    /// M33 `武当神兽 · 苍龙破九霄` volumetric swirling storm-vortex beneath sculpted Azure Dragon.
    AzureDragonVortex,
}

/// M33 physical substance surface pool & elemental reaction state (`9` interactive world states).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SubstancePoolKind {
    Water = 0,
    Alcohol = 1,
    LampOil = 2,
    IceSheet = 3,
    FireSea = 4,
    ElectrifiedWater = 5,
    HerbalMist = 6,
    CharcoalEmbers = 7,
    SteamCloud = 8,
}

impl SubstancePoolKind {
    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::Water => "清泉水洼",
            Self::Alcohol => "陈酒漫地",
            Self::LampOil => "猛火油池",
            Self::IceSheet => "玄冰冻面",
            Self::FireSea => "烈焰火海",
            Self::ElectrifiedWater => "雷水传导",
            Self::HerbalMist => "百草药雾",
            Self::CharcoalEmbers => "灼炭余烬",
            Self::SteamCloud => "水火蒸腾",
        }
    }
}

#[derive(Clone, Debug)]
pub struct SimSubstancePool {
    pub id: u32,
    pub kind: SubstancePoolKind,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub radius_mm: i32,
    pub age_ticks: u16,
    pub duration_ticks: u16,
}

#[derive(Clone, Debug)]
pub struct SimHorseMount {
    pub id: u8,
    pub name_zh: &'static str,
    pub coat_style: u8,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub speed_mm_s: i32,
    pub gallop_phase_u16: u16,
}

/// T4: Optional playable free-helm steering state aboard the Lin'an West Lake pleasure skiff.
/// Remains inactive (`active == false`) during automated cruises (`move_x == 0 && move_z == 0`)
/// so showcase choreography and deterministic replays stay bit-exact.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WestLakeSkiffHelm {
    pub active: bool,
    pub armed: bool,
    pub x_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub speed_mm_s: i16,
    pub returning_to_berth: bool,
}

impl WestLakeSkiffHelm {
    #[inline]
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn hash_into(&self, h: &mut jianghu_core::StateHasher) {
        if self.active {
            h.bytes(b"jianghu.t4.skiff_helm.v1")
                .i32(self.x_mm)
                .i32(self.z_mm)
                .u32(u32::from(self.yaw_u16))
                .i16(self.speed_mm_s)
                .u8(u8::from(self.returning_to_berth));
        }
    }
}

/// B8: Long-Horizon Landmark Pinning & Pure-Integer Waypoint Pursuit State (`天际引标 · 万里寻途`).
/// Contributes zero bytes to `SimWorld::state_hash()` when `active_target.is_none()` so existing
/// deterministic replays and golden `StateHash`es remain 100% bit-exact.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HorizonNavState {
    pub active_target: Option<WorldRegionId>,
    pub waypoints_mm: Vec<(i32, i32)>,
    pub cursor: usize,
    pub remaining_dist_mm: i64,
    pub bearing_u16: u16,
    pub pathfollow_engaged: bool,
}

impl HorizonNavState {
    /// Resolves the canonical continent arrival gate `(x_mm, z_mm)` for any of the 31 Song regions
    /// from W6-1's compiled `ContinentWaygraph` (with descriptor fallback, `0` heap allocation).
    pub fn region_target_center_mm(region: WorldRegionId) -> (i32, i32) {
        let wg = jianghu_world::continent_waygraph();
        let nid = wg.destination_node_for_region(region) as usize;
        if let Some(node) = wg.nodes.get(nid)
            && node.region == Some(region)
        {
            return (node.x_mm, node.z_mm);
        }
        for d in &jianghu_world::CORE_HUB_DESCRIPTORS {
            if d.world_region == Some(region) {
                return d.anchor_mm;
            }
        }
        for d in &jianghu_world::EXPANSION_MACRO_DESCRIPTORS {
            if d.world_region == Some(region) {
                return d.anchor_mm;
            }
        }
        (0, 6_000)
    }

    pub fn hash_into(&self, h: &mut jianghu_core::StateHasher) {
        if let Some(target) = self.active_target {
            h.bytes(b"jianghu.b8.horizon_nav.v1")
                .u8(target as u8)
                .u32(self.waypoints_mm.len() as u32)
                .u32(self.cursor as u32)
                .u64(self.remaining_dist_mm as u64)
                .u32(u32::from(self.bearing_u16))
                .u8(u8::from(self.pathfollow_engaged));
            for &(wx, wz) in &self.waypoints_mm {
                h.i32(wx).i32(wz);
            }
        }
    }
}

/// Pure-integer distance (`mm`) from `(x_mm, z_mm)` to the nearest Northern Song Imperial Post-Road
/// (`官道`, including the Qinghe–Suzhou South Post-Road and the `±12 km` N-S / E-W continent highways).
#[inline]
pub fn imperial_road_distance_mm(x_mm: i32, z_mm: i32) -> i32 {
    let max_abs = x_mm.abs().max(z_mm.abs());
    if max_abs <= 248_000 {
        let d_south = if z_mm >= 14_000 {
            if x_mm < -5_400 {
                -5_400 - x_mm
            } else if x_mm > 4_800 {
                x_mm - 4_800
            } else {
                0
            }
        } else {
            (14_000 - z_mm) + x_mm.abs()
        };
        let d_ew = (z_mm - 20_000).abs();
        return d_south.min(d_ew);
    }
    // Pure-integer fixed-point match to `continent_pcg::{north_south_imperial_road_x, east_west_imperial_road_z}`
    let smooth_fade_bps = |coord_mm: i32| -> i64 {
        let out = i64::from((coord_mm.abs() - 248_000).clamp(0, 140_000));
        let t = (out * 10_000) / 140_000;
        ((t * t) / 10_000) * (30_000 - 2 * t) / 10_000
    };
    let fade_ns = smooth_fade_bps(z_mm);
    let ang_ns_1 = ((i64::from(z_mm) * 43_808) / 1_000_000) as i32 as u16;
    let ang_ns_2 = ((i64::from(z_mm) * 114_734) / 1_000_000) as i32 as u16;
    let ns_wave_mm = (i64::from(sin_bps(ang_ns_1)) * 44_000) / 10_000
        + (i64::from(cos_bps(ang_ns_2)) * 14_000) / 10_000;
    let ns_x_mm = ((fade_ns * ns_wave_mm) / 10_000) as i32;
    let d_ns = (x_mm - ns_x_mm).abs();

    let fade_ew = smooth_fade_bps(x_mm);
    let ang_ew_1 = ((i64::from(x_mm) * 39_635) / 1_000_000) as i32 as u16;
    let ang_ew_2 = ((i64::from(x_mm) * 99_089) / 1_000_000) as i32 as u16;
    let ew_wave_mm = (i64::from(sin_bps(ang_ew_1)) * 52_000) / 10_000
        - (i64::from(cos_bps(ang_ew_2)) * 16_000) / 10_000;
    let ew_z_mm = 20_000 + ((fade_ew * ew_wave_mm) / 10_000) as i32;
    let d_ew = (z_mm - ew_z_mm).abs();
    let d_cardinal = d_ns.min(d_ew);

    // Recognize all 39 W6-1 cubic-Hermite continent spur highways (`O(1)` spatial bucket lookup).
    if let Some(spur) = jianghu_world::sample_spur_road(x_mm as f32 * 0.001, z_mm as f32 * 0.001) {
        let d_spur_mm = (spur.dist_m * 1_000.0).round() as i32;
        return d_cardinal.min(d_spur_mm);
    }

    d_cardinal
}

/// Independent lingering world-space martial formation spawned by Offerings and `绝学` ultimates.
/// Persists cleanly when the hero delay-cancels (`dc`) into follow-up techniques.
#[derive(Clone, Debug)]
pub struct SimSkillField {
    pub id: u32,
    pub kind: SkillFieldKind,
    pub x_mm: i32,
    pub z_mm: i32,
    pub radius_mm: i32,
    pub damage_per_pulse: i32,
    pub pulse_interval: u8,
    pub age_ticks: u16,
    pub duration_ticks: u16,
    pub yaw_u16: u16,
    pub color_rgb: [f32; 3],
}

pub const MAX_BOSS_TELEGRAPHS: usize = 8;

/// Ground danger-zone geometry for telegraphed raid boss signature skills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossTelegraphShape {
    Cone { half_arc_u16: u16 },
    Circle,
}

/// Deterministic filling warning zone broadcast by a named bandit/raid boss before release.
/// Stored out-of-band (max 8 active) so the 100k dense SoA layout incurs zero extra bytes.
#[derive(Clone, Debug)]
pub struct SimBossTelegraph {
    pub id: u32,
    pub caster_idx: u32,
    pub shape: BossTelegraphShape,
    pub x_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub radius_mm: i32,
    pub age_ticks: u16,
    pub windup_ticks: u16,
    pub damage: i32,
    pub enraged: bool,
    pub is_palace: bool,
    pub is_fortress: bool,
    pub title_zh: &'static str,
}

/// Lightweight read-only HUD snapshot for the closest living named raid boss within range.
#[derive(Clone, Copy, Debug)]
pub struct ActiveBossInfo {
    pub idx: u32,
    pub title_zh: &'static str,
    pub role_zh: &'static str,
    pub hp: i32,
    pub max_hp: i32,
    pub posture: i32,
    pub enraged: bool,
    pub casting_zh: Option<&'static str>,
    pub cast_progress_bps: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectileKind {
    ThrowingKnife,
    SnareNet,
    /// M21 `六脉神剑 · 游龙剑气` fast piercing move-and-fire meridian energy wave.
    LiumaiWave,
}

#[derive(Clone, Debug)]
pub struct Projectile {
    pub id: u32,
    pub kind: ProjectileKind,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub vx_mm: i32,
    pub vz_mm: i32,
    pub yaw_u16: u16,
    pub damage: i32,
    pub ttl_ticks: u16,
    pub charge_stage: u8,
    pub empowered: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecalKind {
    WineSpill,
    ScorchMark,
    FrostCrust,
    InkSlash,
    SnareWeb,
    ThunderSeal,
    WoodDust,
}

#[derive(Clone, Debug)]
pub struct FloorDecal {
    pub id: u32,
    pub kind: DecalKind,
    pub x_mm: i32,
    pub z_mm: i32,
    pub y_mm: i32,
    pub radius_mm: i32,
    pub yaw_u16: u16,
}

#[derive(Clone, Debug)]
pub struct DebrisChunk {
    pub active: bool,
    pub material: PropMaterial,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub vx_mm: i32,
    pub vy_mm: i32,
    pub vz_mm: i32,
    pub yaw_u16: u16,
    pub pitch_u16: u16,
    pub spin: i16,
    pub scale_mm: i16,
    pub age_ticks: u16,
    pub is_ember: bool,
}

impl Default for DebrisChunk {
    fn default() -> Self {
        Self {
            active: false,
            material: PropMaterial::LacquerWood,
            x_mm: 0,
            y_mm: 0,
            z_mm: 0,
            vx_mm: 0,
            vy_mm: 0,
            vz_mm: 0,
            yaw_u16: 0,
            pitch_u16: 0,
            spin: 0,
            scale_mm: 120,
            age_ticks: 0,
            is_ember: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimVfxKind {
    BladeArcWave,
    WhirlwindVortex,
    FireMeteorLotus,
    FrostSpikeFan,
    ThunderSkyBolt,
    MeridianPierceCone,
    SnareNetBurst,
    QiEmpowerDome,
    HitSpark,
    DeflectRing,
    DashAfterimage,
    ChargeStageGlint,
    PropShatterPuff,
    SwordRainUltimate,
    MagmaCalderaUltimate,
    StormJudgementUltimate,
    MeltReactionBurst,
    SuperconductChain,
    CancelFlash,
    ChestLootBurst,
    QinggongLeapRing,
    /// M20 `丐帮 · 天下无狗` — three colossal articulated emerald-gold dragons roaring through fractured earth!
    GaibangDragonAoE,
    /// M21 `丐帮 · 飞龙在天` — summoning twin orbiting 3D Chinese dragon illusion sentries.
    FeilongOrbitBurst,
    /// M21 `大理天龙 · 六脉神剑` — crisp finger-Qi muzzle glint on move-and-fire wave launch.
    LiumaiWaveCast,
    /// M21 `大理天龙 · 中冲剑` — high-caliber piercing Qi bazooka corridor beam (`16 m`).
    ZhongchongBazooka,
    /// M21 `大理天龙 · 少商剑` — low-profile ground-hugging tactical control & debuff pulse.
    ShaoshangControlPulse,
    /// M21 `武当星宿 · 北斗神兽天象阵` — Big Dipper astrology chart + 3D mythic guardian + sky swords.
    StarChartMythicArray,
    /// M32 `逍遥派 · 凌波洛神阵` — 5 jade-ink mirage clones & lotus step wave.
    LingboMirageRing,
    /// M32 `少林寺 · 达摩金钟掌` — descending golden Buddha palm & resonant bell dome.
    GoldenPalmBellDome,
    /// M32 `峨眉派 · 冰魄广寒莲` — 3D sculpted ice-crystal lotus eruption.
    FrostLotusEruption,
    /// M32 `姑苏醉仙 · 落英醉仙舞` — swirling peach-blossom petal tempest & dual sword ribbons.
    PeachBlossomDance,
    /// M32 tactile particle/emote burst accompanying living-world activities (`eat/drink/sleep/...`).
    ActivityEmoteBurst,
    /// M33 `武当 · 苍龙破九霄`: sculpted Mythic Azure-Gold Winged Dragon ascending inside volumetric vortex!
    AzureDragonTornado,
    /// M33 physical substance elemental chain reaction burst (`FireSea`/`IceSheet`/`ElectrifiedWater`/`QiJade`).
    SubstanceReactionBurst,
    /// M33 mounted warhorse rhythmic hoofbeat dust puff.
    HoofDustPuff,
    /// M80 Sekiro floating sculpted 3D crimson-gold `危` Perilous attack seal!
    PerilousWarningSeal,
    /// M80 Fengyun Xiongba Phase-3 `三分归元气` rotating Tri-Element Sovereign Singularity Sphere!
    SanfenTriElementSphere,
    /// M80 Black Myth: Wukong `识破重击` Crimson-Gold See-Through counter shockwave!
    SeeThroughCounterFlash,
    /// M80 Black Myth: Wukong `聚形散气` Golden Phantom Shadow-Clone decoy burst!
    ShadowCloneDecoy,
    /// M80 Sekiro/Wuxia `破防绝杀` Cinematic Posture-Break Deathblow surge!
    DeathblowExecution,
}

#[derive(Clone, Debug)]
pub struct SimVfxEvent {
    pub kind: SimVfxKind,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub radius_mm: i32,
    pub charge_stage: u8,
    pub empowered: bool,
    pub color_rgb: [f32; 3],
    pub hdr_rgb: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimAudioKind {
    PageFlip,
    ChargeStage(u8),
    Dash,
    BladeArc,
    Whirlwind,
    KnifeFan,
    FireMeteor,
    FrostFan,
    ThunderStrike,
    MeridianDash,
    SnareNet,
    QiEmpower,
    HitImpact,
    Deflect,
    DoorSmash,
    PropBreak(PropMaterial),
    UltimateRelease,
    ElementalReaction,
    DelayCancel,
    ForgeChime,
    KegExplosion,
    RitualBell,
    StairStep,
    HerbGather,
    CookSizzle,
    CoinClink,
    InnRestChime,
    GateSwitch,
    ClueInspect,
    QinggongLeap,
    WindowSmash,
    DragonRoar,
    FeilongOrbit,
    LiumaiShot,
    BazookaBeam,
    ShaoshangPulse,
    StarChartChime,
    GoldenBellChime,
    FrostLotusChime,
    BlossomSwirl,
    SocialChime,
    CoinSteal,
    GuqinChord,
    SubstanceSplash,
    OilIgnite,
    IceFreeze,
    WaterShock,
    JadeShatter,
    HorseGallop,
    HorseNeigh,
    TigerRoar,
    /// M80 Sekiro ominous `危` Perilous warning gong.
    PerilousWarningGong,
    /// M80 Black Myth: Wukong resonant `识破` counter boom.
    SeeThroughBoom,
    /// M80 Black Myth: Wukong `聚形散气` mist-snap decoy sound.
    ShadowCloneSnap,
    /// M80 Cinematic `破防绝杀` Deathblow finisher chord & steel shear.
    DeathblowFinish,
    /// Saucer moving on lacquer, then a bite after payment.
    PorcelainSlide,
    PastryBite,
}

#[derive(Clone, Copy, Debug)]
pub struct SimAudioEvent {
    pub tick: u64,
    pub kind: SimAudioKind,
    /// Stereo pan in `[-1.0, 1.0]` relative to player.
    pub pan: f32,
    pub gain: f32,
}

#[derive(Clone, Debug)]
pub struct CombatLogEntry {
    pub tick: u64,
    pub text: String,
    /// Ambient news and changes already shown by a dedicated panel.
    /// The history is complete even while the street stays quiet.
    pub journal_only: bool,
    pub accent_rgb: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamagePopupKind {
    Normal,
    Crit,
    Break,
    Deflect,
    Melt,
    Superconduct,
}

#[derive(Clone, Copy, Debug)]
pub struct SimDamagePopup {
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub amount: i32,
    pub kind: DamagePopupKind,
}

const MACRO_RUMORS: [(&str, [f32; 3]); 6] = [
    (
        "【告急】黑风宵小现身清河长街 (2, 5)，六扇门已遣捕快合围",
        [1.0, 0.72, 0.36],
    ),
    (
        "【市井】京东东路·青州漕船抵清河虹桥 (-4, 15)，新米价微落",
        [0.92, 0.84, 0.56],
    ),
    (
        "【江湖】栖霞园林 (19, 32) 晚荷初绽，数名太学文士聚亭听琴",
        [0.48, 0.94, 0.72],
    ),
    (
        "【边报】河东路·雁门关烽烟暂歇，北境商队南下京畿",
        [0.64, 0.84, 0.98],
    ),
    (
        "【江湖】回春堂名医孙济世开炉炼丹，百工坊巷 (28, -5) 药香四溢",
        [0.48, 0.94, 0.72],
    ),
    (
        "【市井】开封府汴京夜市初开，苏杭丝绸画舫沿运河夜航",
        [0.92, 0.84, 0.56],
    ),
];

#[derive(Clone, Copy, Debug)]
pub struct SimMetrics {
    pub backend: KernelBackend,
    pub last_step_us: u32,
    pub last_kernel_us: u32,
    pub total_agents: usize,
    pub tier0_agents: usize,
    pub tier1_agents: usize,
    pub tier2_agents: usize,
    pub props_intact: usize,
    pub props_destroyed: usize,
    pub debris_active: usize,
    pub decals_active: usize,
    pub macro_events_processed: u64,
    pub kinetic_energy_checksum: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct SimBoat {
    pub x_mm: i32,
    pub z_mm: i32,
    pub vx_mm_s: i32,
    pub yaw_u16: u16,
    pub is_barge: bool,
    pub phase_u16: u16,
}

/// Scheduled deterministic chain-detonation blast from a smashed `PropKind::PowderKeg`.
#[derive(Clone, Copy, Debug)]
pub struct PendingKegBlast {
    pub x_mm: i32,
    pub z_mm: i32,
    pub delay_ticks: u8,
    pub chain_depth: u8,
}

/// Four canonical interior ritual braziers forming the `玄宫火阵` puzzle in `昭陵地宫 · 秘藏偏殿`.
pub const TOMB_RITUAL_BRAZIERS: [(i32, i32); 4] = [
    (-83_800, -63_600),
    (-83_800, -55_400),
    (-93_200, -63_600),
    (-93_200, -55_400),
];

pub struct SimWorld {
    pub tick: u64,
    pub rng: RngService,
    pub atlas: SongRegionAtlas,
    pub scene: SettlementScene,
    pub chunk_window: ActiveChunkWindow,
    pub agents: AgentStore,
    pub cruising_boats: Vec<SimBoat>,
    pub supply_porters: Vec<(usize, u8)>,
    /// Wave-7 (`L5`/`L8`) physical `LogisticsJobBoard` door-to-door carriers replacing `SUPPLY_LOOP`.
    pub porter_carriers: Vec<crate::npc_nav::LiveCarrierAgent>,
    /// Wave-7 (`L8`) pure-integer 3D door-to-door `SettlementNavGraph` + node occupancy system.
    pub npc_nav: crate::npc_nav::NpcNavSystem,
    /// Wave-7 (`L4`/`L5`) unified 7-sector conserved treasuries, BoM venues, logistics, sanitation,
    /// bathhouse & household pantry supply-chain engine.
    pub supply_chain: crate::supply_chain::SupplyChainState,
    pub deck: OfferingDeck,
    pub hero_build: HeroBuild,
    pub computed_stats: ComputedStats,
    pub player: PlayerState,
    pub skill_fields: Vec<SimSkillField>,
    pub boss_telegraphs: Vec<SimBossTelegraph>,
    pub chest_opened: Vec<bool>,
    pub pending_keg_blasts: Vec<PendingKegBlast>,
    pub keg_explosions_total: u32,
    pub tomb_braziers_lit: u8,
    pub projectiles: Vec<Projectile>,
    pub debris: Vec<DebrisChunk>,
    debris_cursor: usize,
    pub decals: VecDeque<FloorDecal>,
    next_id: u32,
    pub vfx_queue: Vec<SimVfxEvent>,
    pub audio_queue: Vec<SimAudioEvent>,
    pub damage_popups: Vec<SimDamagePopup>,
    pub current_rumor_zh: &'static str,
    pub log: VecDeque<CombatLogEntry>,
    pub crime_heat_bps: i32,
    pub hitstop_ticks: u8,
    pub screen_shake_bps: i32,
    pub last_step_us: u32,
    pub last_kernel_us: u32,
    pub last_energy_checksum: u64,
    pub skill_casts_total: u32,
    pub reactions_triggered_total: u32,
    pub ultimates_cast_total: u32,
    pub boss_telegraphs_fired: u32,
    pub boss_telegraphs_deflected: u32,
    pub raid_tier: u16,
    pub raid_clears: u32,
    /// M14 deterministic Northern Song calendar day (`1..`) & solar clock (`0..10_000` across day->night).
    pub day_count: u16,
    pub solar_hour_bps: u16,
    pub active_region: WorldRegionId,
    /// M15 harvest state for each world `ResourceNodeDef` + daily deterministic market price flux.
    pub node_harvested: Vec<bool>,
    pub daily_market_flux_bps: u16,
    /// M16 interactive maze lever bitmask (`0b11` unlocks Heifeng Labyrinth iron portcullis gates).
    pub maze_levers_pulled: u8,
    /// M29/M30 active counterweight floor pressure-plate bitmask (`bit 0` = Keep shortcut, `bit 1` = Peak Vault).
    pub pressure_plates_active: u8,
    /// M29/M30 activated fortress signal beacons & resonant bells bitmask (`bit 0` = Belfry Bell, `bit 1` = Wolf-Smoke Beacon).
    pub signal_beacons_lit: u8,
    /// M20 total high-rise upper-storey windows shattered via mid-air `轻功破窗`.
    pub windows_breached_total: u32,
    pub menpai_cd_ticks: u16,
    /// M32 deterministic 13-bit bitmask tracking all living-world activities performed.
    pub activities_performed_mask: u16,
    /// M33 live ridable Northern Song Warhorses & physical substance chemistry pools.
    pub horse_mounts: Vec<SimHorseMount>,
    pub substance_pools: Vec<SimSubstancePool>,
    pub substance_reactions_total: u32,
    /// M34 deterministic PCG Underground Tomb-City dungeon crawl, unique bosses & tiered loot farming.
    pub active_tomb: ActiveTombState,
    /// M35 Northern Song living society, aging, 5 closed-loop supply chains & social interactions.
    pub society: crate::society::SongSocietyState,
    /// M36 Stoneshard open-road travel survival, site discovery, moving trade coaches & roadside travelers.
    pub open_road: crate::open_road::OpenRoadWorldState,
    /// M39 God-tier Northern Song culinary & gastronomy engine (36 creations, 24 ingredients, supply chain).
    pub gastronomy: crate::gastronomy::GastronomyState,
    /// M39 Real-world living-character life routine engine coupled 1-to-1 onto 32 live Tier-0 citizens.
    pub life_sim: crate::life_sim::LivingWorldRoutineState,
    pub counter: confection::Counter,
    // Last receipt issued by this live world. Character imports cannot
    // rewind the shop's ledger or set this floor in a fresh world.
    last_local_receipt: u16,
    // The empty saucer belongs to the counter, not a travelling character.
    counter_plated: bool,
    /// M39 Realistic 4-corridor Northern Song Import/Export & `67M+` Item Supply Chain Dynamics.
    pub trade_supply: crate::trade_supply::EmpireTradeSupplyState,
    /// M40 Unified 6-Pillar Real-World Survey Runtime Calibration (1080 CE census/tax, SRTM DEM,
    /// WorldClim agro-terroir, Yuanfeng wages/rice prices, Pingjiang/Yingzao Fashi & USGS spectral).
    pub survey_runtime: crate::survey_calibration::SurveyRuntimeState,
    /// M41 Culinary Master Biopic Narrative & Bergson × Spinoza Atomic Spatiotemporal Engine
    /// (zero extra bytes on 100K `AgentStore` SoA arrays).
    pub biopic: crate::biopic_legend::CulinaryBiopicState,
    /// M45 Adapted `<bevy-survival-lab>` 13-Thinker Autonomous Living Desiring-Function coupled
    /// 1-to-1 onto Qinghe's 32 live town residents (`CompactSongResident`, zero-heap POD).
    pub desiring_residents:
        [crate::desiring_living::CompactSongResident; crate::life_sim::LIVING_RESIDENT_COUNT],
    pub desiring_decisions:
        [crate::desiring_living::SongDesiringDecision; crate::life_sim::LIVING_RESIDENT_COUNT],
    pub desiring_steps_total: u32,
    /// M48 Formal 6-Layer Northern Song Material & Item Ontology Supply Network (strict BoM +
    /// zero-bullwhip Base-Stock lead-time replenishment across 12 corridors & 48 finished supplies).
    pub ontology_supply: crate::ontology_supply::OntologySupplyState,
    /// M54 Deterministic Sacred Mountain-Climbing Ordeal & Nature-Reverence Engine (Huashan / Emei / Wudang).
    pub mountain_ordeal: crate::mountain_ordeal::MountainOrdealState,
    /// M56 Deterministic Four-Season & Dynamic Weather Simulation Engine coupled to Mountains & Maritime Port.
    pub weather: crate::weather::WeatherSeasonState,
    /// M57 Deterministic Sacred Mountain Menpai Boss Sparring Trials (`风清玄 · 华山剑圣`, `灭绝静慧 · 峨眉宗师` & `玄慈方丈 · 少林金身`).
    pub mountain_trials: crate::mountain_trials::MountainTrialState,
    /// M60 Deterministic Maritime Silk Road Voyages & Sea-Trade Arbitrage (`泉州刺桐港 · 市舶司`).
    pub maritime_voyage: crate::maritime_voyage::MaritimeVoyageState,
    /// M60 Deterministic Northern Song Four-Season Living Festivals (`清明 / 端阳 / 中秋 / 元宵`).
    pub festivals: crate::festivals::SongFestivalState,
    /// T4: Playable West Lake pleasure skiff free-helm state (inactive during automated cruises).
    pub skiff_helm: WestLakeSkiffHelm,
    /// M72 Deterministic 21-Region Imperial Caravan, Grand Canal Grain Barge & Coastal Maritime Fleet Network.
    pub empire_transit: crate::empire_transit::EmpireTransitNetwork,
    /// M80 Tiered Wuxia Legends Boss Gauntlet (`T1..T5+ APEX`) + Sekiro/Wukong ACT Combat Core.
    pub wuxia_gauntlet: crate::wuxia_boss_gauntlet::WuxiaBossGauntletState,
    /// M81 Tiered Enemy Squad Archetypes, Seamless Open-World Boss Lairs & Destructible Arena Cover.
    pub squads_lairs: crate::enemy_squads_lairs::EnemySquadsLairsState,
    /// M83 Stormveil-Grade Multi-Storey Citadel Raid (`镇岳天堡`) & Iron Pagoda Vault Boss.
    pub citadel_raid: crate::citadel_raid::StormveilCitadelRaidState,
    /// M86 Pure Fixed-Point `AEGIS` 4-Pass Joint Active-Set CBF Crowd Metrics & LOS Provenance.
    pub aegis_metrics: crate::aegis_crowd::AegisCrowdMetrics,
    pub sighting_ledger: crate::aegis_crowd::SightingProvenanceLedger,
    /// Wave-10 (`M118`): Unified deterministic per-SKU interaction FX ring (`64` slots, Protagonist == NPC).
    pub sku_fx_ring: crate::sku_fx::SkuInteractionFxRing,
    /// M89 Expanded Wuxia Menpai & Companion Squad Co-op AI (`林晚 / 苏书生 / 展捕头`).
    pub companion_squad: crate::companion_squad::CompanionSquadState,
    /// M90 Song Culinary Mastery (`神级庖厨`) Live Interactive 4-Stage Wok-Cooking & Tasting Loop.
    pub culinary_mastery: crate::culinary_mastery::CulinaryMasteryState,
    /// M92 Seasonal Song Tavern Banquet & Imperial Culinary Tournament (`御宴食神大会`).
    pub banquet_tournament: crate::banquet_tournament::BanquetTournamentState,
    /// M95 Dynamic Imperial Bounty, Merchant Guild & Maritime Commission Board (`御榜悬赏 · 行商海舶委任榜`).
    pub bounty_board: crate::bounty_board::BountyBoardState,
    /// M105 Live 8-Chapter Biopic Campaign & 23-Circuit Conservation Crisis Engine.
    pub living_campaign: LivingCampaignState,
    /// M106 Live Outer Wave 4–5B Frontier Bosses & Secret Underground Crypts (`R22–R31`).
    pub outer_bosses_crypts: OuterBossCryptState,
    /// M110 Persistent Story Encounter Branching Choice & Reputation Ledger.
    pub story_ledger: StoryLedgerState,
    /// M49 Live Imperial Academy & Narrative Examination Runtime State.
    pub narrative_exam: NarrativeExam,
    /// Wave-8 (`PARITY-2`): Unified 11-axis homeostatic protagonist needs (`0..=10_000` bps),
    /// bidirectionally mirrored with `open_road.survival` and mutated via `execute_civic_action`.
    pub player_needs: crate::character_kernel::CharacterNeeds,
    /// Wave-8 (`PARITY-3`): Protagonist privacy-screened latrine stall handle (shared with NPCs).
    pub player_reserved_latrine_stall: Option<u8>,
    /// B8 Long-Horizon Landmark Pinning & Pure-Integer Waypoint Pursuit State.
    pub horizon_nav: HorizonNavState,
    horizon_nav_vault_indices: Vec<usize>,
    horizon_nav_bridge_crossings: u32,
    horizon_nav_stuck_ticks: u8,
    horizon_nav_last_pos: (i32, i32),
    /// M80/M81 bitmask ensuring each lair's vanguard-clear Legend Boss auto-awaken fires cleanly once.
    pub lair_vanguard_boss_triggered_mask: u8,
    aegis_wall_boxes: Vec<crate::aegis_crowd::SolidBox2dMm>,
    scene_collision_accel: SceneCollisionAccel,
    prop_hit_flash_ticks: u8,
    market_walks: Vec<market::Walk>,
    prev_tier0_pos: Vec<(i32, i32)>,
    query_scratch: Vec<u32>,
    prev_trigger_held: bool,
    prev_charge_stage: u8,
    pub skills_loaded_count: usize,
    pub tiles_loaded_count: usize,
    pub items_loaded_count: usize,
    /// Wave `U2` RK-01 rollback switch (`false` by default for 100% bit-identical M0–M120 &
    /// `ShowcaseM97` replays; enabled for live SOTA physics combat & `ShowcaseKind::SotaCombatVfx`).
    pub combat_physics_v2_enabled: bool,
    combat_physics_v2: CombatPhysicsV2State,
    parity_ai_v2: ParityAiRoster16,
    destructibles_v2: DestructibleBubble192,
    destructibles_v2_snap: SimDestructibleSnapshot,
    destructible_break_events_v2: Vec<SimDestructibleBreakEvent>,
    destructible_break_history: Xar<SimDestructibleBreakEvent>,
    acoustic_router_v2: crate::living_campaign::AcousticOcclusionRouter,
    acoustic_combat_events_v2: Vec<SimAcousticCombatEvent>,
    elevation_datum_receipts_v2: Vec<ElevationDatumReceipt>,
    pending_validated_cmd: Option<ValidatedCombatCommand>,
}

impl SimWorld {
    pub fn new(
        seed: u64,
        population: usize,
        visible_crowd_target: usize,
        content: &ContentRegistry,
    ) -> Self {
        let mut rng = RngService::new(seed);
        let atlas = SongRegionAtlas::generate(seed, population as u32, content);
        let scene = SettlementScene::build_qinghe(&mut rng);
        let aegis_wall_boxes: Vec<crate::aegis_crowd::SolidBox2dMm> = scene
            .walls
            .iter()
            .filter(|w| w.floor_level == 0 && !w.is_stone_parapet)
            .map(|w| crate::aegis_crowd::SolidBox2dMm {
                min_x_mm: w.min_x,
                max_x_mm: w.max_x,
                min_z_mm: w.min_z,
                max_z_mm: w.max_z,
            })
            .collect();
        let mut agents =
            AgentStore::generate(population, visible_crowd_target, &atlas, &scene, &mut rng);
        let mut npc_nav = crate::npc_nav::NpcNavSystem::from_scene(&scene);
        let mut gastronomy = crate::gastronomy::GastronomyState::new();
        gastronomy.supply_chain_coupled = true;
        let supply_chain = crate::supply_chain::SupplyChainState::new();
        let mut life_sim =
            crate::life_sim::LivingWorldRoutineState::bind_to_tier0_agents(&mut agents);
        life_sim.bind_home_buildings_from_scene(&scene);
        life_sim.sync_initial_3d_poses_and_routes(&mut agents, &scene, &mut npc_nav);
        let deck = OfferingDeck::from_content(content);

        let start_x = -4_300;
        let start_z = 6_450;
        let active_building = scene.building_containing(start_x, start_z).map(|b| b.id);
        let (room_name_zh, is_indoors) = scene.room_label_at(start_x, start_z);

        let mut supply_porters = Vec::new();
        let mut porter_carriers = Vec::new();
        for i in 0..agents.tier0_count {
            if agents.faction[i] == Faction::Merchant as u8
                && supply_porters.len() < 4
                && life_sim.resident_for_agent(i).is_none()
                && agents.active_building[i].is_none()
                && agents.rel_x_mm[i].abs() <= 60_000
                && agents.rel_z_mm[i].abs() <= 60_000
                && (agents.rel_z_mm[i] >= 5_000 || agents.rel_z_mm[i] <= -16_000)
            {
                let slot_idx = supply_porters.len();
                let (kind, goal) = if slot_idx == 2 {
                    (
                        crate::supply_chain::CarrierKind::SanitationCarrier,
                        crate::life_sim::LiveActivityGoal::NightsoilSanitation,
                    )
                } else {
                    (
                        crate::supply_chain::CarrierKind::FootPorter,
                        crate::life_sim::LiveActivityGoal::HaulingLogistics,
                    )
                };
                supply_porters.push((i, 0u8));
                porter_carriers.push(crate::npc_nav::LiveCarrierAgent::new(
                    i,
                    1_000 + slot_idx as u32,
                    kind,
                ));
                agents.set_agent_activity(i, goal, crate::life_sim::CarriedPropKind::None);
            }
        }
        // Fill remaining logistics & sanitation carrier slots up to 6 (4 FootPorters + 2 SanitationCarriers)
        // scanning from the tail of Tier-0 so front-plaza civilians remain untouched.
        for i in (0..agents.tier0_count).rev() {
            if supply_porters.len() >= 6 {
                break;
            }
            if (agents.faction[i] == Faction::Civilian as u8
                || agents.faction[i] == Faction::Merchant as u8)
                && life_sim.resident_for_agent(i).is_none()
                && !supply_porters.iter().any(|&(a, _)| a == i)
                && agents.active_building[i].is_none()
                && agents.rel_x_mm[i].abs() <= 60_000
                && agents.rel_z_mm[i].abs() <= 60_000
                && (agents.rel_z_mm[i] >= 5_000 || agents.rel_z_mm[i] <= -16_000)
            {
                let slot_idx = supply_porters.len();
                let (kind, goal) = if slot_idx == 2 || slot_idx >= 5 {
                    (
                        crate::supply_chain::CarrierKind::SanitationCarrier,
                        crate::life_sim::LiveActivityGoal::NightsoilSanitation,
                    )
                } else {
                    (
                        crate::supply_chain::CarrierKind::FootPorter,
                        crate::life_sim::LiveActivityGoal::HaulingLogistics,
                    )
                };
                supply_porters.push((i, 0u8));
                porter_carriers.push(crate::npc_nav::LiveCarrierAgent::new(
                    i,
                    1_000 + slot_idx as u32,
                    kind,
                ));
                agents.set_agent_activity(i, goal, crate::life_sim::CarriedPropKind::None);
            }
        }
        let cruising_boats = vec![
            // Eastbound cargo grain barges (*caochuan* 漕船) on unobstructed north shipping lane
            SimBoat {
                x_mm: -10_400,
                z_mm: 14_850,
                vx_mm_s: 2_300,
                yaw_u16: 0,
                is_barge: true,
                phase_u16: 0,
            },
            SimBoat {
                x_mm: -68_200,
                z_mm: 14_850,
                vx_mm_s: 2_380,
                yaw_u16: 0,
                is_barge: true,
                phase_u16: 21_000,
            },
            SimBoat {
                x_mm: 46_000,
                z_mm: 14_850,
                vx_mm_s: 2_150,
                yaw_u16: 0,
                is_barge: true,
                phase_u16: 43_000,
            },
            // Westbound passenger sampan ferries (*wupeng chuan* 乌篷船) on south shipping lane
            SimBoat {
                x_mm: 44_200,
                z_mm: 16_900,
                vx_mm_s: -2_420,
                yaw_u16: 32_768,
                is_barge: false,
                phase_u16: 12_400,
            },
            SimBoat {
                x_mm: -40_000,
                z_mm: 16_900,
                vx_mm_s: -2_280,
                yaw_u16: 32_768,
                is_barge: false,
                phase_u16: 52_800,
            },
        ];

        let chunk_window = ActiveChunkWindow::new(&atlas, agents.origin_chunk);
        let hero_build = HeroBuild::starter();
        let computed_stats = hero_build.compute_stats();
        let chest_count = scene.chests.len();
        let node_count = scene.resource_nodes.len();
        let horse_mounts: Vec<SimHorseMount> = scene
            .horse_mounts
            .iter()
            .map(|h| SimHorseMount {
                id: h.id,
                name_zh: h.name_zh,
                coat_style: h.coat_style,
                x_mm: h.x_mm,
                y_mm: scene.ground_height_mm(h.x_mm, h.z_mm),
                z_mm: h.z_mm,
                yaw_u16: h.yaw_u16,
                speed_mm_s: 0,
                gallop_phase_u16: 0,
            })
            .collect();
        let desiring_seed = seed ^ 0x4D45_534F_4E47_4C56;
        let desiring_residents = std::array::from_fn(|idx| {
            crate::desiring_living::CompactSongResident::from_seed(idx as u32, desiring_seed)
        });
        let init_ctx = crate::desiring_living::SongWorldContext::default();
        let desiring_decisions = std::array::from_fn(|idx| {
            desiring_residents[idx].evaluate_desiring_grounded(&init_ctx)
        });
        let bounty_board = crate::bounty_board::BountyBoardState::new(&mut rng);
        let open_road = crate::open_road::OpenRoadWorldState::new();
        let player_needs =
            crate::character_kernel::CharacterNeeds::from_travel_survival(&open_road.survival);
        let scene_collision_accel = SceneCollisionAccel::build(&scene, &aegis_wall_boxes);
        let mut world = Self {
            tick: 0,
            rng,
            atlas,
            scene,
            chunk_window,
            agents,
            cruising_boats,
            supply_porters,
            porter_carriers,
            npc_nav,
            supply_chain,
            deck,
            hero_build,
            computed_stats,
            player: PlayerState {
                x_mm: start_x,
                z_mm: start_z,
                elevation_mm: 0,
                vel_y_mm: 0,
                air_jumps_used: 0,
                on_rooftop: false,
                window_breach_flash: 0,
                feilong_sentry_ticks: 0,
                liumai_stream_ticks: 0,
                floor_level: 0,
                vel_x_mm: 0,
                vel_z_mm: 0,
                yaw_u16: 0, // facing east toward outdoor market & bandits
                move_yaw_u16: 0,
                hp: computed_stats.max_hp,
                max_hp: computed_stats.max_hp,
                qi_x10: computed_stats.max_qi_x10,
                max_qi_x10: computed_stats.max_qi_x10,
                rage_bps: 800,
                fury_ramp_stacks: 0,
                fury_ramp_timer: 0,
                super_armor_ticks: 0,
                ultimate_iframe_ticks: 0,
                active_ultimate_page: 0,
                cancel_tick_gate: 0,
                dc_flash_ticks: 0,
                last_dc_count: 0,
                anim_state: ANIM_IDLE,
                anim_phase: 0,
                action_ticks: 0,
                action_total: 0,
                interact_anim_ticks: 0,
                active_activity: ActivityKind::None,
                activity_ticks: 0,
                activity_total: 0,
                activity_target_npc: None,
                activity_bubble_zh: "",
                dash_ticks: 0,
                dash_cd: 0,
                dash_yaw_u16: 0,
                guard_ticks: 0,
                hit_flash: 0,
                combo_hits: 0,
                combo_timer: 0,
                kills: 0,
                last_delivery: DeliveryKind::BladeArc,
                active_building,
                room_name_zh,
                is_indoors,
                mounted_horse_idx: None,
                gallop_step_cd: 0,
                jump_buffer_ticks: 0,
                dash_buffer_ticks: 0,
                attack_buffer_ticks: 0,
                attack_buffer_stage: 0,
                menpai_buffer_skill: None,
                menpai_buffer_ticks: 0,
                coyote_ticks: COYOTE_TIME_TICKS,
                jumped_from_ground: false,
                pivot_brake_ticks: 0,
            },
            skill_fields: Vec::with_capacity(MAX_SKILL_FIELDS),
            boss_telegraphs: Vec::with_capacity(MAX_BOSS_TELEGRAPHS),
            chest_opened: vec![false; chest_count],
            pending_keg_blasts: Vec::with_capacity(16),
            keg_explosions_total: 0,
            tomb_braziers_lit: 0,
            projectiles: Vec::with_capacity(64),
            debris: vec![DebrisChunk::default(); MAX_DEBRIS],
            debris_cursor: 0,
            decals: VecDeque::with_capacity(MAX_DECALS + 4),
            next_id: 1,
            vfx_queue: Vec::with_capacity(96),
            audio_queue: Vec::with_capacity(64),
            damage_popups: Vec::with_capacity(48),
            current_rumor_zh: MACRO_RUMORS[0].0,
            log: VecDeque::with_capacity(MAX_LOG + 2),
            crime_heat_bps: 400,
            hitstop_ticks: 0,
            screen_shake_bps: 0,
            last_step_us: 0,
            last_kernel_us: 0,
            last_energy_checksum: 0,
            skill_casts_total: 0,
            reactions_triggered_total: 0,
            ultimates_cast_total: 0,
            boss_telegraphs_fired: 0,
            boss_telegraphs_deflected: 0,
            raid_tier: 1,
            raid_clears: 0,
            day_count: 1,
            solar_hour_bps: 1_500,
            active_region: WorldRegionId::QingheTown,
            node_harvested: vec![false; node_count],
            daily_market_flux_bps: 420,
            maze_levers_pulled: 0,
            pressure_plates_active: 0,
            signal_beacons_lit: 0,
            windows_breached_total: 0,
            menpai_cd_ticks: 0,
            activities_performed_mask: 0,
            horse_mounts,
            substance_pools: Vec::with_capacity(24),
            substance_reactions_total: 0,
            active_tomb: ActiveTombState::new(seed, TombSiteId::QingheCrypt, 0, 1),
            society: crate::society::SongSocietyState::new(),
            open_road,
            gastronomy,
            life_sim,
            counter: confection::Counter::default(),
            last_local_receipt: 0,
            counter_plated: true,
            trade_supply: crate::trade_supply::EmpireTradeSupplyState::new(),
            survey_runtime: crate::survey_calibration::SurveyRuntimeState::default(),
            biopic: crate::biopic_legend::CulinaryBiopicState::new(),
            desiring_residents,
            desiring_decisions,
            desiring_steps_total: 0,
            ontology_supply: crate::ontology_supply::OntologySupplyState::new(),
            mountain_ordeal: crate::mountain_ordeal::MountainOrdealState::new(),
            weather: crate::weather::WeatherSeasonState::new(),
            mountain_trials: crate::mountain_trials::MountainTrialState::new(),
            maritime_voyage: crate::maritime_voyage::MaritimeVoyageState::new(),
            festivals: crate::festivals::SongFestivalState::new(),
            skiff_helm: WestLakeSkiffHelm::default(),
            empire_transit: crate::empire_transit::EmpireTransitNetwork::new(),
            wuxia_gauntlet: crate::wuxia_boss_gauntlet::WuxiaBossGauntletState::new(),
            squads_lairs: crate::enemy_squads_lairs::EnemySquadsLairsState::new(),
            citadel_raid: crate::citadel_raid::StormveilCitadelRaidState::new(),
            aegis_metrics: crate::aegis_crowd::AegisCrowdMetrics::default(),
            sighting_ledger: crate::aegis_crowd::SightingProvenanceLedger::new(),
            sku_fx_ring: crate::sku_fx::SkuInteractionFxRing::new(),
            companion_squad: crate::companion_squad::CompanionSquadState::new(
                start_x,
                start_z,
                WorldRegionId::QingheTown,
            ),
            culinary_mastery: crate::culinary_mastery::CulinaryMasteryState::new(),
            banquet_tournament: crate::banquet_tournament::BanquetTournamentState::new(),
            bounty_board,
            living_campaign: LivingCampaignState::new(),
            outer_bosses_crypts: OuterBossCryptState::new(),
            story_ledger: StoryLedgerState::default(),
            narrative_exam: NarrativeExam::default(),
            player_needs,
            player_reserved_latrine_stall: None,
            horizon_nav: HorizonNavState::default(),
            horizon_nav_vault_indices: Vec::new(),
            horizon_nav_bridge_crossings: 0,
            horizon_nav_stuck_ticks: 0,
            horizon_nav_last_pos: (start_x, start_z),
            lair_vanguard_boss_triggered_mask: 0,
            scene_collision_accel,
            prop_hit_flash_ticks: 0,
            aegis_wall_boxes,
            market_walks: Vec::with_capacity(48),
            prev_tier0_pos: Vec::with_capacity(visible_crowd_target.max(96)),
            query_scratch: Vec::with_capacity(256),
            prev_trigger_held: false,
            prev_charge_stage: 0,
            skills_loaded_count: content.skills.len(),
            tiles_loaded_count: content.tiles.len(),
            items_loaded_count: content.items.len(),
            combat_physics_v2_enabled: false,
            combat_physics_v2: CombatPhysicsV2State::new(),
            parity_ai_v2: ParityAiRoster16::new(),
            destructibles_v2: DestructibleBubble192::empty(),
            destructibles_v2_snap: SimDestructibleSnapshot::default(),
            destructible_break_events_v2: Vec::new(),
            destructible_break_history: Xar::new(),
            acoustic_router_v2: crate::living_campaign::AcousticOcclusionRouter::new(),
            acoustic_combat_events_v2: Vec::new(),
            elevation_datum_receipts_v2: Vec::new(),
            pending_validated_cmd: None,
        };
        world.open_road.sync_ground_elevations(&world.scene);
        world.place_market_residents();
        world.companion_squad.constrain_with_scene(
            &world.scene,
            world.active_region,
            world.player.floor_level,
            world.player.elevation_mm,
        );
        world.push_journal(MACRO_RUMORS[1].0, MACRO_RUMORS[1].1);
        world.push_journal(MACRO_RUMORS[0].0, MACRO_RUMORS[0].1);
        world
    }

    pub fn is_porter(&self, agent_idx: usize) -> bool {
        self.supply_porters.iter().any(|&(idx, _)| idx == agent_idx)
    }

    /// Wave `U2`: Toggle deterministic Layer-A AVBD melee physics, lazy 192-prop destructibles,
    /// `StageDag` elevation datum receipts, and pure-integer 3D combat acoustic routing (`RK-01`).
    pub fn set_combat_physics_v2_enabled(&mut self, enabled: bool) {
        let was_enabled = self.combat_physics_v2_enabled;
        self.combat_physics_v2_enabled = enabled;
        self.combat_physics_v2.snapshot.enabled = enabled;
        if enabled && !was_enabled {
            self.elevation_datum_receipts_v2 =
                combat_physics::compute_elevation_datum_receipts(&self.scene);
            self.combat_physics_v2.snapshot.elevation_datum_hash =
                combat_physics::fold_elevation_datum_hash(&self.elevation_datum_receipts_v2);
            self.acoustic_router_v2 = self.build_acoustic_router_from_scene();
            self.sync_destructibles_v2_from_scene();
        }
    }

    /// Wave `U2`: One-way read-only Layer-A melee physics snapshot (`<= 16` Tier-0 duelists).
    #[inline]
    pub fn combat_physics_snapshot(&self) -> &SimCombatPhysicsSnapshot {
        &self.combat_physics_v2.snapshot
    }

    /// Wave `U2`: One-way read-only combat & destructible VFX events emitted on the latest tick.
    #[inline]
    pub fn combat_vfx_events(&self) -> &[SimCombatVfxEvent] {
        &self.combat_physics_v2.vfx_events
    }

    /// Charter Law 3 V2 telemetry: cumulative civilian witness flee/recoil ring triggers.
    #[inline]
    pub fn witness_ring_triggers_total(&self) -> u32 {
        self.combat_physics_v2.witness_ring_triggers_total
    }

    /// Charter Law 3 V2 telemetry: live `(x_mm, z_mm)` centroid of an active melee/VFX clash, if any.
    #[inline]
    pub fn active_witness_clash_centroid_mm(&self) -> Option<(i32, i32)> {
        (self.combat_physics_v2_enabled && self.combat_physics_v2.witness_clash_hold_ticks > 0)
            .then_some((
                self.combat_physics_v2.witness_clash_x_mm,
                self.combat_physics_v2.witness_clash_z_mm,
            ))
    }

    /// Wave `U2`: One-way read-only snapshot of the lazy 192-body 6-DoF AVBD destructible bubble.
    #[inline]
    pub fn destructibles_snapshot(&self) -> &SimDestructibleSnapshot {
        &self.destructibles_v2_snap
    }

    /// Wave `U2`: One-way read-only directional shatter events emitted on the latest tick.
    #[inline]
    pub fn destructible_break_events(&self) -> &[SimDestructibleBreakEvent] {
        &self.destructible_break_events_v2
    }

    /// Wave `U5` (`LWR-12`): Zero-realloc `Xar<T>` cumulative destructible break history slab.
    #[inline]
    pub fn destructible_break_history(&self) -> &Xar<SimDestructibleBreakEvent> {
        &self.destructible_break_history
    }

    /// Wave `U5` (`PARITY-4`): Read-only handle to the 16-slot symmetrical human-bounded AI roster.
    #[inline]
    pub fn parity_ai_roster(&self) -> &ParityAiRoster16 {
        &self.parity_ai_v2
    }

    /// Wave `U2`: One-way read-only pure-integer 3D spatial combat audio events (`< 0.04 ms`).
    #[inline]
    pub fn acoustic_combat_events(&self) -> &[SimAcousticCombatEvent] {
        &self.acoustic_combat_events_v2
    }

    /// Wave `U2`: `StageDag`-style `64-bit` BLAKE3 elevation datum receipts (`0 cm` drift proof).
    #[inline]
    pub fn elevation_datum_receipts(&self) -> &[ElevationDatumReceipt] {
        &self.elevation_datum_receipts_v2
    }

    /// Wave `U2`: Enqueue a Law-3 compile-time validated combat command for the next sim tick.
    #[inline]
    pub fn submit_validated_combat_command(&mut self, cmd: ValidatedCombatCommand) {
        self.pending_validated_cmd = Some(cmd);
    }

    /// M35 Controller Target Lock-On (`R3`): returns nearest living hostile Boss, Tomb Guard,
    /// or overworld Bandit/Tiger within `max_range_mm` so dual-stick combat tracks cleanly without
    /// ever spinning the camera!
    pub fn nearest_combat_target_mm(&self, max_range_mm: i32) -> Option<(i32, i32, &'static str)> {
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let max_d2 = i64::from(max_range_mm) * i64::from(max_range_mm);
        if self.active_tomb.active_inside {
            if self.active_tomb.boss.alive {
                let b = &self.active_tomb.boss;
                let dx = i64::from(b.x_mm - px);
                let dz = i64::from(b.z_mm - pz);
                if dx * dx + dz * dz <= max_d2 {
                    return Some((b.x_mm, b.z_mm, b.kind.profile().name_zh));
                }
            }
            let mut best: Option<(i64, i32, i32)> = None;
            for g in &self.active_tomb.guards {
                if !g.alive {
                    continue;
                }
                let dx = i64::from(g.x_mm - px);
                let dz = i64::from(g.z_mm - pz);
                let d2 = dx * dx + dz * dz;
                if d2 <= max_d2 && best.is_none_or(|(bd, _, _)| d2 < bd) {
                    best = Some((d2, g.x_mm, g.z_mm));
                }
            }
            return best.map(|(_, x, z)| (x, z, "古墓重甲兵俑"));
        }
        if let Some(lb) = self.wuxia_gauntlet.active_boss() {
            let dx = i64::from(lb.x_mm - px);
            let dz = i64::from(lb.z_mm - pz);
            if dx * dx + dz * dz <= max_d2
                && (self.player.elevation_mm - lb.elevation_mm).abs() <= 8_000
            {
                return Some((lb.x_mm, lb.z_mm, lb.kind.name_zh()));
            }
        }
        if let Some(ob) = self.outer_bosses_crypts.active_boss() {
            let dx = i64::from(ob.x_mm - px);
            let dz = i64::from(ob.z_mm - pz);
            if dx * dx + dz * dz <= max_d2 && (self.player.elevation_mm - ob.elev_mm).abs() <= 8_000
            {
                let spec = &outer_boss_crypt_specs()[usize::from(ob.idx)].boss;
                return Some((ob.x_mm, ob.z_mm, spec.title_zh.as_str()));
            }
        }
        if let Some(mb) = self.mountain_trials.active_boss() {
            let dx = i64::from(mb.x_mm - px);
            let dz = i64::from(mb.z_mm - pz);
            if dx * dx + dz * dz <= max_d2
                && (self.player.elevation_mm - mb.elevation_mm).abs() <= 6_000
            {
                return Some((mb.x_mm, mb.z_mm, mb.kind.name_zh()));
            }
        }
        if let Some(raider) = self
            .empire_transit
            .nearest_living_raider(px, pz, max_range_mm)
        {
            return Some(raider);
        }
        if let Some(hw) = self
            .open_road
            .nearest_hostile_highwayman(px, pz, max_range_mm)
        {
            return Some(hw);
        }
        let mut best: Option<(i64, i32, i32, &'static str)> = None;
        for i in 0..self.agents.tier0_count {
            if self.agents.hp[i] <= 0 || self.agents.ai_state[i] == AI_DEAD {
                continue;
            }
            let fac = Faction::from_u8(self.agents.faction[i]);
            if !matches!(
                fac,
                Faction::BlackwindBandit
                    | Faction::WildlingWolf
                    | Faction::WildlingBoar
                    | Faction::WildlingTiger
            ) {
                continue;
            }
            let ax = self.agents.rel_x_mm[i];
            let az = self.agents.rel_z_mm[i];
            let dx = i64::from(ax - px);
            let dz = i64::from(az - pz);
            let d2 = dx * dx + dz * dz;
            if d2 <= max_d2 && best.is_none_or(|(bd, _, _, _)| d2 < bd) {
                let lbl = if fac == Faction::WildlingTiger {
                    "华南猛虎"
                } else {
                    "黑风寨匪徒"
                };
                best = Some((d2, ax, az, lbl));
            }
        }
        best.map(|(_, x, z, l)| (x, z, l))
    }

    // A sentry in the inn yard cannot acquire a passer-by through the
    // frontage. The street is no sanctuary from a pursuit or a live cast.
    // The threat indicator and the AI use exactly the same boundary.
    fn guards_court(&self, i: usize, faction: Faction) -> bool {
        faction == Faction::BlackwindBandit
            && jianghu_world::qinghe::wine_court(self.agents.home_x_mm[i], self.agents.home_z_mm[i])
    }

    fn alerted(&self, i: usize) -> bool {
        matches!(self.agents.ai_state[i], AI_CHASE | AI_ATTACK) || self.agents.hit_flash[i] > 0
    }

    fn may_engage_from_home(&self, i: usize, faction: Faction) -> bool {
        !self.guards_court(i, faction)
            || self.alerted(i)
            || jianghu_world::qinghe::wine_court(self.player.x_mm, self.player.z_mm)
            || self
                .boss_telegraphs
                .iter()
                .any(|t| t.caster_idx == i as u32)
    }

    /// Returns the nearest engaged or eligible named boss within `max_dist_mm` (matching indoor
    /// parity) for the minimalist top-center raid boss bar.
    pub fn nearest_awake_boss(&self, max_dist_mm: i32) -> Option<ActiveBossInfo> {
        // M34: When fighting inside an Underground Tomb-City, surface the unique Tomb Boss with its
        // live poise gauge, phase status, and explicit elemental/weapon weakness callout!
        if self.active_tomb.active_inside && self.active_tomb.boss.alive {
            let b = &self.active_tomb.boss;
            let dx = i64::from(b.x_mm - self.player.x_mm);
            let dz = i64::from(b.z_mm - self.player.z_mm);
            let max_d2 = i64::from(max_dist_mm.max(24_000)) * i64::from(max_dist_mm.max(24_000));
            if dx * dx + dz * dz <= max_d2 {
                let prof = b.kind.profile();
                let tg = self
                    .boss_telegraphs
                    .iter()
                    .find(|t| t.caster_idx == TOMB_BOSS_CASTER_ID);
                let (casting_zh, cast_progress_bps) = match tg {
                    Some(t) => {
                        let pct = ((u32::from(t.age_ticks) * 10_000)
                            / u32::from(t.windup_ticks.max(1)))
                        .min(10_000) as u16;
                        (Some(t.title_zh), pct)
                    }
                    None => (None, 0),
                };
                return Some(ActiveBossInfo {
                    idx: TOMB_BOSS_CASTER_ID,
                    title_zh: prof.name_zh,
                    role_zh: prof.weakness_zh,
                    hp: b.hp.max(0),
                    max_hp: b.max_hp.max(1),
                    posture: ((b.poise.max(0) * 100) / b.max_poise.max(1)).clamp(0, 100),
                    enraged: b.phase >= 2,
                    casting_zh,
                    cast_progress_bps,
                });
            }
        }
        // M80: Surface active Tiered Wuxia Legend Boss (`T1..T5+ APEX`) with Posture, Phase & Perilous `危` cue!
        if let Some(lb) = self.wuxia_gauntlet.active_boss() {
            let dx = i64::from(lb.x_mm - self.player.x_mm);
            let dz = i64::from(lb.z_mm - self.player.z_mm);
            let max_d2 = i64::from(max_dist_mm.max(28_000)) * i64::from(max_dist_mm.max(28_000));
            if dx * dx + dz * dz <= max_d2
                && (self.player.elevation_mm - lb.elevation_mm).abs() <= 9_000
            {
                let cid = lb.kind.caster_id();
                let (casting_zh, cast_progress_bps) = if lb.deathblow_window_ticks > 0 {
                    (Some("【破防绝杀 · DEATHBLOW!】"), 10_000)
                } else if lb.active_windup_ticks > 0 {
                    let elapsed = lb
                        .active_windup_total
                        .saturating_sub(lb.active_windup_ticks);
                    let pct = ((u32::from(elapsed) * 10_000)
                        / u32::from(lb.active_windup_total.max(1)))
                    .min(10_000) as u16;
                    let label = if lb.active_perilous.is_perilous() {
                        lb.active_perilous.tag_zh()
                    } else {
                        lb.active_skill_zh
                    };
                    (Some(label), pct)
                } else {
                    (None, 0)
                };
                return Some(ActiveBossInfo {
                    idx: cid,
                    title_zh: lb.kind.name_zh(),
                    role_zh: lb.kind.role_zh(),
                    hp: lb.hp.max(0),
                    max_hp: lb.max_hp.max(1),
                    posture: ((lb.poise.max(0) * 100) / lb.max_poise.max(1)).clamp(0, 100),
                    enraged: lb.phase >= 2,
                    casting_zh,
                    cast_progress_bps,
                });
            }
        }
        // M106: Surface active Outer Wave 4–5B Frontier Boss on top-center boss bar!
        if let Some(ob) = self.outer_bosses_crypts.active_boss() {
            let dx = i64::from(ob.x_mm - self.player.x_mm);
            let dz = i64::from(ob.z_mm - self.player.z_mm);
            let max_d2 = i64::from(max_dist_mm.max(28_000)) * i64::from(max_dist_mm.max(28_000));
            if dx * dx + dz * dz <= max_d2 && (self.player.elevation_mm - ob.elev_mm).abs() <= 9_000
            {
                let spec = &outer_boss_crypt_specs()[usize::from(ob.idx)].boss;
                let (casting_zh, cast_progress_bps) = if ob.windup_ticks > 0 {
                    let elapsed = ob.windup_total.saturating_sub(ob.windup_ticks);
                    let pct = ((u32::from(elapsed) * 10_000) / u32::from(ob.windup_total.max(1)))
                        .min(10_000) as u16;
                    (Some(ob.active_counter.label_zh()), pct)
                } else {
                    (None, 0)
                };
                return Some(ActiveBossInfo {
                    idx: OUTER_BOSS_CASTER_BASE + u32::from(ob.idx),
                    title_zh: spec.title_zh.as_str(),
                    role_zh: spec.menpai_style_zh.as_str(),
                    hp: ob.hp.max(0),
                    max_hp: ob.max_hp.max(1),
                    posture: ((ob.poise.max(0) * 100) / ob.max_poise.max(1)).clamp(0, 100),
                    enraged: ob.phase >= 2,
                    casting_zh,
                    cast_progress_bps,
                });
            }
        }
        // M57: Surface active Sacred Mountain Grandmaster sparring duel on top-center raid boss bar!
        if let Some(mb) = self.mountain_trials.active_boss() {
            let dx = i64::from(mb.x_mm - self.player.x_mm);
            let dz = i64::from(mb.z_mm - self.player.z_mm);
            let max_d2 = i64::from(max_dist_mm.max(26_000)) * i64::from(max_dist_mm.max(26_000));
            if dx * dx + dz * dz <= max_d2
                && (self.player.elevation_mm - mb.elevation_mm).abs() <= 8_000
            {
                let cid = mb.kind.caster_id();
                let tg = self.boss_telegraphs.iter().find(|t| t.caster_idx == cid);
                let (casting_zh, cast_progress_bps) = match tg {
                    Some(t) => {
                        let pct = ((u32::from(t.age_ticks) * 10_000)
                            / u32::from(t.windup_ticks.max(1)))
                        .min(10_000) as u16;
                        (Some(t.title_zh), pct)
                    }
                    None => (None, 0),
                };
                return Some(ActiveBossInfo {
                    idx: cid,
                    title_zh: mb.kind.name_zh(),
                    role_zh: mb.kind.role_zh(),
                    hp: mb.hp.max(0),
                    max_hp: mb.max_hp.max(1),
                    posture: ((mb.poise.max(0) * 100) / mb.max_poise.max(1)).clamp(0, 100),
                    enraged: mb.phase >= 2,
                    casting_zh,
                    cast_progress_bps,
                });
            }
        }
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let max_d2 = i64::from(max_dist_mm) * i64::from(max_dist_mm);
        let mut best: Option<(i64, usize, &'static str)> = None;
        for (&idx_u32, detail) in &self.agents.cold {
            if !detail.is_boss {
                continue;
            }
            let i = idx_u32 as usize;
            if i >= self.agents.tier0_count
                || self.agents.ai_state[i] == AI_DEAD
                || !self.may_engage_from_home(i, Faction::from_u8(self.agents.faction[i]))
            {
                continue;
            }
            let bx = self.agents.rel_x_mm[i];
            let bz = self.agents.rel_z_mm[i];
            let b_bldg = self.scene.building_containing(bx, bz).map(|b| b.id);
            if b_bldg != self.player.active_building {
                continue;
            }
            let dx = i64::from(bx - px);
            let dz = i64::from(bz - pz);
            let d2 = dx * dx + dz * dz;
            if d2 <= max_d2 && best.is_none_or(|(bd, _, _)| d2 < bd) {
                best = Some((d2, i, detail.title_zh));
            }
        }
        let (_, i, title_zh) = best?;
        let hx = self.agents.home_x_mm[i];
        let hz = self.agents.home_z_mm[i];
        let role_zh = if hx < -100_000 && hz < -125_000 {
            "听风悬城 · 绝壁铁帅"
        } else if hx > 80_000 && hz < -42_000 {
            "伏牛山寨 · 军械校尉"
        } else if hx > 46_000 && hz < -42_000 {
            "伏牛山寨 · 镇寨堡主"
        } else if hx < -80_000 && hz < -42_000 {
            "昭陵地宫 · 秘殿护陵"
        } else if hx < -44_000 && hz < -42_000 {
            "昭陵秘窟 · 玄宫守将"
        } else if hx < -43_000 && (-42_000..=-18_000).contains(&hz) {
            "黑风暗窟 · 迷宫校尉"
        } else if hx < -22_000 && hz < -22_000 {
            "黑风外哨 · 巡山哨长"
        } else {
            "黑风寨 · 分舵匪首"
        };
        let is_street_subboss = !(hx > 46_000 && hz < -42_000)
            && !(hx < -44_000 && hz < -42_000)
            && !(hx < -22_000 && hz < -22_000)
            && !(hx < -100_000 && hz < -125_000)
            && self.player.active_building.is_none();
        let hp = i32::from(self.agents.hp[i]).max(0);
        let max_hp = i32::from(self.agents.max_hp[i]).max(1);
        if is_street_subboss && hp >= max_hp && self.tick < 60 {
            return None;
        }
        let enraged = hp * 2 <= max_hp;
        let tg = self
            .boss_telegraphs
            .iter()
            .find(|t| t.caster_idx == i as u32);
        let (casting_zh, cast_progress_bps) = match tg {
            Some(t) => {
                let pct = ((u32::from(t.age_ticks) * 10_000) / u32::from(t.windup_ticks.max(1)))
                    .min(10_000) as u16;
                (Some(t.title_zh), pct)
            }
            None => (None, 0),
        };
        Some(ActiveBossInfo {
            idx: i as u32,
            title_zh,
            role_zh,
            hp,
            max_hp,
            posture: i32::from(self.agents.posture[i]).clamp(0, 100),
            enraged,
            casting_zh,
            cast_progress_bps,
        })
    }

    /// Retro wuxia two-line overhead `(epithet_zh, name_zh)` with zero extra dense SoA memory.
    pub fn npc_display_title(&self, idx: usize) -> Option<(&'static str, &'static str)> {
        if let Some(r) = self.life_sim.resident_for_agent(idx)
            && r.is_confectioner()
            && r.agent_idx == idx
        {
            return Some((r.role_zh, r.name_zh));
        }
        let fac = Faction::from_u8(*self.agents.faction.get(idx)?);
        if fac.is_wildling() {
            return None;
        }
        let is_boss = self
            .agents
            .cold
            .get(&(idx as u32))
            .is_some_and(|c| c.is_boss);
        let h = self.agents.seed_id[idx] as usize;
        match fac {
            Faction::BlackwindBandit if is_boss => {
                if let Some(detail) = self.agents.cold.get(&(idx as u32)) {
                    let role = if self.agents.rel_x_mm[idx] < -100_000
                        && self.agents.rel_z_mm[idx] < -125_000
                    {
                        "★ 听风悬城铁帅 ★"
                    } else if self.agents.rel_x_mm[idx] > 80_000 {
                        "★ 黑风军械校尉 ★"
                    } else if self.agents.rel_x_mm[idx] > 46_000 {
                        "★ 伏牛山寨堡主 ★"
                    } else if self.agents.rel_x_mm[idx] < -80_000 {
                        "★ 昭陵秘殿石傀 ★"
                    } else if self.agents.rel_x_mm[idx] < -43_000
                        && (-42_000..=-18_000).contains(&self.agents.rel_z_mm[idx])
                    {
                        "★ 暗窟鬼影校尉 ★"
                    } else if self.agents.rel_x_mm[idx] < -44_000 {
                        "★ 昭陵玄宫首领 ★"
                    } else {
                        "★ 黑风寨匪首 ★"
                    };
                    Some((role, detail.title_zh))
                } else {
                    Some(("★ 黑风寨匪首 ★", "铁面阎罗"))
                }
            }
            Faction::BlackwindBandit => {
                if h.is_multiple_of(3) {
                    const NAMES: [&str; 6] =
                        ["赵疤脸", "周黑虎", "孙独眼", "钱裂石", "郑三刀", "冯铁钩"];
                    Some(("黑风喽啰头目", NAMES[idx % NAMES.len()]))
                } else {
                    None
                }
            }
            Faction::SixDoorsConstable => {
                const NAMES: [&str; 6] =
                    ["沈青崖", "裴无咎", "韩铁衣", "陆惊弦", "萧寒声", "秦镇岳"];
                let role = if h.is_multiple_of(3) {
                    "六扇门银牌捕头"
                } else {
                    "六扇门快捕"
                };
                Some((role, NAMES[idx % NAMES.len()]))
            }
            Faction::Monk => {
                const NAMES: [&str; 4] = ["玄明禅师", "澄心行僧", "慧远法师", "了尘居僧"];
                Some(("幽篁古刹僧众", NAMES[idx % NAMES.len()]))
            }
            Faction::Merchant => {
                const PAIRS: [(&str, &str); 6] = [
                    ("酒楼掌柜", "陆三娘"),
                    ("回春坐堂医", "孙济世"),
                    ("南货行东家", "周伯安"),
                    ("茶肆评书客", "柳敬亭"),
                    ("绸缎庄管事", "宋文德"),
                    ("铁匠铺老师傅", "欧冶诚"),
                ];
                Some(PAIRS[idx % PAIRS.len()])
            }
            Faction::Scholar => {
                if h.is_multiple_of(2) {
                    const PAIRS: [(&str, &str); 6] = [
                        ("栖霞居士", "苏怀远"),
                        ("太学琴士", "顾清商"),
                        ("墨林画师", "张择之"),
                        ("白鹿书生", "谢云卿"),
                        ("竹溪词客", "辛弃疾友"),
                        ("松风道人", "陈抟弟子"),
                    ];
                    Some(PAIRS[idx % PAIRS.len()])
                } else {
                    None
                }
            }
            _ if self.is_porter(idx) => {
                const NAMES: [&str; 6] =
                    ["王大牛", "李石柱", "陈水生", "吴顺风", "刘阿福", "何满仓"];
                Some(("清河漕运脚夫", NAMES[idx % NAMES.len()]))
            }
            _ => None,
        }
    }

    fn emit_damage_popup(
        &mut self,
        x_mm: i32,
        y_mm: i32,
        z_mm: i32,
        amount: i32,
        kind: DamagePopupKind,
    ) {
        if self.damage_popups.len() >= 48 {
            self.damage_popups.drain(..16);
        }
        self.damage_popups.push(SimDamagePopup {
            x_mm,
            y_mm,
            z_mm,
            amount,
            kind,
        });
    }

    pub fn push_log(&mut self, text: impl Into<String>, accent_rgb: [f32; 3]) {
        self.append_log(text.into(), accent_rgb, false);
    }

    fn push_journal(&mut self, text: impl Into<String>, accent_rgb: [f32; 3]) {
        self.append_log(text.into(), accent_rgb, true);
    }

    fn append_log(&mut self, text: String, accent_rgb: [f32; 3], journal_only: bool) {
        if self.log.len() >= MAX_LOG {
            self.log.pop_front();
        }
        self.log.push_back(CombatLogEntry {
            tick: self.tick,
            text,
            journal_only,
            accent_rgb,
        });
    }

    pub fn wanted_stars(&self) -> u8 {
        match self.crime_heat_bps {
            0..=1_499 => 0,
            1_500..=3_499 => 1,
            3_500..=5_999 => 2,
            6_000..=8_499 => 3,
            _ => 4,
        }
    }

    /// Deterministic fixed-tick step (`1 / 60 s`).
    pub fn step(&mut self, mut intent: PlayerIntent) {
        let t0 = Instant::now();
        self.tick += 1;
        self.screen_shake_bps = (self.screen_shake_bps * 84) / 100;
        // During a crossing the reducer owns motion. An explicit waypost
        // transfer can still abort the trip without awarding a completed ride.
        // T4: Preserve live WASD steering inputs while sailing so the player can optionally
        // take the helm of the West Lake skiff; zero input keeps the automated cruise bit-exact.
        let skiff_helm_input = if matches!(
            self.festivals.west_pier,
            crate::festivals::WestPier::Sailing { .. }
        ) {
            (intent.move_x, intent.move_z)
        } else {
            (0, 0)
        };
        if self.festivals.west_pier.engaged() && intent.travel_region.is_none() {
            intent = PlayerIntent {
                interact_pressed: intent.interact_pressed,
                festival_action: intent.festival_action.filter(|&a| matches!(a, 1 | 2)),
                cancel_charge: true,
                ..Default::default()
            };
        }

        let order = self.take_order(&mut intent);

        // Losing input focus must also cancel a held cast during hitstop.
        if intent.cancel_charge {
            self.deck.charging = false;
            self.deck.charge_ticks = 0;
            self.prev_charge_stage = 0;
            self.prev_trigger_held = false;
            self.player.attack_buffer_ticks = 0;
            intent.trigger_held = false;
        }

        if intent.breaks_hitstop() {
            // Fast-travel, duel initiation, or citadel/festival interactive action breaks prior hitstop cleanly.
            self.hitstop_ticks = 0;
        }
        if self.combat_physics_v2_enabled {
            self.destructible_break_events_v2.clear();
            self.acoustic_combat_events_v2.clear();
        }
        if self.hitstop_ticks > 0 {
            self.counter = confection::Counter::default();
            // ADV-04 locally scoped combat hitstop: freeze combatants for crisp impact weight while
            // keeping player input buffering and non-combat ambient timers live.
            if intent.jump_pressed {
                self.player.jump_buffer_ticks = INPUT_BUFFER_TICKS;
            }
            if intent.dash_pressed {
                self.player.dash_buffer_ticks = INPUT_BUFFER_TICKS;
            }
            if let Some(mp_idx) = intent.cast_menpai_skill {
                self.player.menpai_buffer_skill = Some(mp_idx);
                self.player.menpai_buffer_ticks = INPUT_BUFFER_TICKS;
            }
            if !intent.guard_held {
                if intent.trigger_held {
                    if !self.deck.charging {
                        self.deck.charging = true;
                        self.deck.charge_ticks = 0;
                        self.prev_charge_stage = 0;
                    }
                } else if self.prev_trigger_held && self.deck.charging {
                    self.player.attack_buffer_stage = self.deck.charge_stage();
                    self.player.attack_buffer_ticks = INPUT_BUFFER_TICKS;
                    self.deck.charging = false;
                    self.deck.charge_ticks = 0;
                    self.prev_charge_stage = 0;
                }
            }
            self.prev_trigger_held = intent.trigger_held;
            self.hitstop_ticks -= 1;
            self.step_ambient_during_hitstop();
            self.last_step_us = t0.elapsed().as_micros() as u32;
            return;
        }

        self.chunk_window.update_for_local_pos(
            &self.atlas,
            self.agents.origin_chunk,
            self.player.x_mm,
            self.player.z_mm,
        );
        // Advance deterministic cruising canal vessels smoothly beneath Hongqiao & outer bridges.
        for boat in &mut self.cruising_boats {
            boat.x_mm += ((i64::from(boat.vx_mm_s) * i64::from(DT_60HZ_Q16)) >> 16) as i32;
            if boat.x_mm > 94_000 {
                boat.x_mm = -94_000;
            } else if boat.x_mm < -94_000 {
                boat.x_mm = 94_000;
            }
            boat.phase_u16 = boat.phase_u16.wrapping_add(310);
        }

        // Cool timers & regenerate Qi briskly for fluid action pacing.
        self.deck.tick_cooldowns();
        self.player.qi_x10 = (self.player.qi_x10 + 18).min(self.player.max_qi_x10);
        self.player.hp =
            (self.player.hp + i32::from(self.tick.is_multiple_of(45))).min(self.player.max_hp);
        self.player.dash_cd = self.player.dash_cd.saturating_sub(1);
        self.player.hit_flash = self.player.hit_flash.saturating_sub(1);
        self.player.super_armor_ticks = self.player.super_armor_ticks.saturating_sub(1);
        self.player.ultimate_iframe_ticks = self.player.ultimate_iframe_ticks.saturating_sub(1);
        self.player.dc_flash_ticks = self.player.dc_flash_ticks.saturating_sub(1);
        self.player.interact_anim_ticks = self.player.interact_anim_ticks.saturating_sub(1);
        self.player.window_breach_flash = self.player.window_breach_flash.saturating_sub(1);
        self.menpai_cd_ticks = self.menpai_cd_ticks.saturating_sub(1);
        if self.player.fury_ramp_timer > 0 {
            self.player.fury_ramp_timer -= 1;
            if self.player.fury_ramp_timer == 0 {
                self.player.fury_ramp_stacks = 0;
            }
        }
        if self.player.combo_timer > 0 {
            self.player.combo_timer -= 1;
            if self.player.combo_timer == 0 {
                self.player.combo_hits = 0;
            }
        }
        if self.prop_hit_flash_ticks > 0 {
            self.prop_hit_flash_ticks -= 1;
            for p in &mut self.scene.props {
                p.hit_flash = p.hit_flash.saturating_sub(1);
            }
        }

        // --- Deterministic cultivation / gear / uniform toggles (zero P2W) ---
        if intent.cycle_uniform {
            self.hero_build.uniform = self.hero_build.uniform.next();
            self.recompute_hero_stats();
            self.emit_audio(SimAudioKind::PageFlip, 0.0, 0.50);
            self.push_log(
                format!("易装 → 【{}】", self.hero_build.uniform.name_zh()),
                [0.92, 0.84, 0.62],
            );
        }
        if intent.cycle_meridian {
            self.hero_build.stance = self.hero_build.stance.next();
            self.recompute_hero_stats();
            self.emit_audio(SimAudioKind::PageFlip, 0.0, 0.48);
            self.push_log(
                format!("调脉 → {}", self.hero_build.stance.name_zh()),
                [0.54, 0.90, 0.84],
            );
        }
        if let Some(slot_idx) = intent.reforge_slot
            && usize::from(slot_idx) < self.hero_build.gear.len()
        {
            let loot = self.rng.stream(RngStreamId::Loot);
            let forged = self.hero_build.reforge_slot(slot_idx as usize, loot);
            let dna = forged.dna;
            let desc = dna.describe();
            let mat_cost = self.trade_supply.consume_for_item_craft(dna);
            let msg = format!(
                "锻造 → {} ({}★ · {} · {} · 料值{}文)",
                forged.name_zh, forged.stars, desc.lineage_zh, desc.material_zh, mat_cost
            );
            self.recompute_hero_stats();
            self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.72);
            self.push_log(msg, [0.98, 0.82, 0.42]);
        }
        if let Some((slot_idx, sock_idx, bag_idx)) = intent.swap_inlay
            && let Some(gear) = self.hero_build.gear.get(usize::from(slot_idx))
            && usize::from(sock_idx) < gear.sockets.len()
            && usize::from(bag_idx) < self.hero_build.spare_jades.len()
        {
            self.hero_build
                .swap_inlay(slot_idx as usize, sock_idx as usize, bag_idx as usize);
            self.recompute_hero_stats();
            self.emit_audio(SimAudioKind::PageFlip, 0.0, 0.42);
        }
        if intent.fuse_jades
            && let Some(upgraded) = self.hero_build.fuse_first_jade_triple()
        {
            self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.76);
            self.push_log(
                format!("三合升玉 → {}", upgraded.label_short()),
                [0.98, 0.82, 0.38],
            );
        }
        if let Some(stash_idx) = intent.equip_stash_idx
            && let Some(equipped) = self.hero_build.equip_from_stash(stash_idx as usize)
        {
            let msg = format!("换装 → {} {}★", equipped.name_zh, equipped.stars);
            let col = equipped.rarity.color_rgb();
            self.recompute_hero_stats();
            self.emit_audio(SimAudioKind::PageFlip, 0.0, 0.56);
            self.push_log(msg, col);
        }
        if let Some(stash_idx) = intent.salvage_stash_idx {
            let loot_rng = self.rng.stream(RngStreamId::Loot);
            if let Some((name_zh, coins, gem)) = self
                .hero_build
                .salvage_stash_item(stash_idx as usize, loot_rng)
            {
                self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.78);
                self.push_log(
                    format!("【熔炼藏器】{name_zh} → {coins}文 · {}", gem.label_short()),
                    [0.98, 0.80, 0.36],
                );
            }
        }
        if intent.reset_tomb_dungeon {
            self.reset_active_tomb_dungeon();
        }
        if intent.scout_pressed {
            let (msg, _) = self
                .open_road
                .trigger_scout_pulse(self.player.x_mm, self.player.z_mm);
            self.emit_audio(SimAudioKind::StarChartChime, 0.0, 0.72);
            self.emit_vfx(
                SimVfxKind::QiEmpowerDome,
                self.player.x_mm,
                0,
                self.player.z_mm,
                self.player.yaw_u16,
                5_200,
                1,
                true,
                [0.32, 0.92, 0.76],
                [1.4, 4.6, 3.8],
            );
            self.push_log(msg, [0.44, 0.96, 0.80]);
        }
        // The counter has first refusal. Every other press is resolved
        // against this step's starting positions before anyone moves.
        self.interact_once(&mut intent);
        self.step_fortress_mechanisms();
        if let Some(rec_u8) = intent.cook_recipe {
            self.cook_recipe(RecipeId::from_u8(rec_u8));
        }
        if let Some((dish_id, vessel_u8)) = intent.cook_song_dish {
            let vessel = match vessel_u8 {
                0 => crate::gastronomy::SongVessel::RuCeladonPlate,
                1 => crate::gastronomy::SongVessel::JianHaresFurBowl,
                2 => crate::gastronomy::SongVessel::DingWhitePorcelain,
                3 => crate::gastronomy::SongVessel::LongquanCeladon,
                4 => crate::gastronomy::SongVessel::CopperHotpot,
                5 => crate::gastronomy::SongVessel::RedLacquerBox,
                6 => crate::gastronomy::SongVessel::QingbaiWineEwer,
                _ => crate::gastronomy::SongVessel::BronzeIceTub,
            };
            self.gastronomy.selected_dish_id =
                dish_id.min((crate::gastronomy::SONG_DISH_COUNT - 1) as u8);
            self.gastronomy.selected_vessel = vessel;
            if let Some(created) = self.gastronomy.cook_dish_pipeline(
                dish_id,
                vessel,
                "行者亲烹",
                self.gastronomy.player_culinary_rank,
                self.day_count,
                &mut self.rng,
            ) {
                let spec = created.spec();
                self.player.interact_anim_ticks = 24;
                self.player.qi_x10 = (self.player.qi_x10 + i32::from(spec.qi_buff_bps) / 6)
                    .min(self.player.max_qi_x10);
                self.player.hp =
                    (self.player.hp + i32::from(spec.satiety_bps) / 140).min(self.player.max_hp);
                self.open_road
                    .survival
                    .replenish(spec.satiety_bps, spec.hydration_bps);
                self.emit_audio(SimAudioKind::CookSizzle, 0.0, 0.84);
                self.push_log(self.gastronomy.last_cook_log_zh.clone(), [0.98, 0.80, 0.42]);
            }
        }
        self.gastronomy.tick_buffs();
        if intent.rest_at_inn {
            self.rest_at_inn();
        }
        if let Some(mat_u8) = intent.sell_material {
            self.sell_material_at_market(MaterialKind::from_u8(mat_u8));
        }
        if let Some(slot_u8) = intent.ore_forge_slot {
            self.ore_master_forge_slot(usize::from(slot_u8));
        }
        // Tick down culinary & lodging buff timers deterministically
        let mut buff_changed = false;
        if self.hero_build.pantry.meal_buff_ticks > 0 {
            self.hero_build.pantry.meal_buff_ticks -= 1;
            if self.hero_build.pantry.meal_buff_ticks == 0 {
                buff_changed = true;
            }
        }
        if self.hero_build.pantry.rest_buff_ticks > 0 {
            self.hero_build.pantry.rest_buff_ticks -= 1;
            if self.hero_build.pantry.rest_buff_ticks == 0 {
                buff_changed = true;
            }
        }
        if buff_changed {
            self.recompute_hero_stats();
        }
        if let Some(act_code) = intent.biopic_action {
            let shichen =
                crate::society::SongSocietyState::shichen_index_from_solar(self.solar_hour_bps);
            let (msg, rgb) = self.biopic.execute_action(
                act_code,
                u32::from(self.day_count),
                shichen,
                &mut self.rng,
            );
            self.emit_audio(SimAudioKind::CookSizzle, 0.0, 0.72);
            self.push_log(msg, rgb);
        }
        if self.tick.is_multiple_of(180) {
            let shichen =
                crate::society::SongSocietyState::shichen_index_from_solar(self.solar_hour_bps);
            self.biopic.on_shichen_tick(
                u32::from(self.day_count),
                shichen,
                self.gastronomy.dishes_cooked_total as u32,
                self.windows_breached_total,
                self.hero_build.copper_wen,
            );
        }
        if intent.reset_raids {
            self.reset_raid_zones();
        }
        if let Some(reg_u8) = intent.travel_region {
            self.travel_to_region(WorldRegionId::from_u8(reg_u8));
        }
        if intent.cycle_weather {
            let next = self.weather.cycle_regime();
            self.push_log(
                format!(
                    "【天时切换】{} · {}（{:.1}°C）",
                    self.weather.season.name_zh(),
                    next.name_zh(),
                    f32::from(self.weather.ambient_temp_c_tenths) * 0.1
                ),
                [0.64, 0.86, 0.96],
            );
        } else if let Some(w_u8) = intent.set_weather {
            self.weather
                .set_regime(crate::weather::WeatherRegime::from_u8(w_u8), 1_800);
        }
        if let Some(trial_u8) = intent.start_mountain_trial {
            let kind = crate::mountain_trials::MountainBossKind::from_u8(trial_u8);
            let (msg, rgb) = self.mountain_trials.start_trial(kind);
            let (bx, bz, by) = kind.home_mm();
            self.boss_telegraphs.retain(|t| {
                crate::mountain_trials::MountainBossKind::from_caster_id(t.caster_idx).is_none()
            });
            self.emit_audio(SimAudioKind::StarChartChime, 0.0, 0.92);
            self.emit_vfx(
                SimVfxKind::QiEmpowerDome,
                bx,
                by + 200,
                bz,
                0,
                4_800,
                2,
                true,
                rgb,
                [rgb[0] * 4.4, rgb[1] * 4.4, rgb[2] * 4.4],
            );
            self.push_log(msg, rgb);
        }
        if let Some(legend_u8) = intent.start_legend_duel {
            let kind = crate::wuxia_boss_gauntlet::WuxiaLegendBossId::from_u8(legend_u8);
            let ((hx, hz, _helev), msg, rgb) = self.wuxia_gauntlet.start_duel(kind);
            self.boss_telegraphs.retain(|t| {
                crate::wuxia_boss_gauntlet::WuxiaLegendBossId::from_caster_id(t.caster_idx)
                    .is_none()
            });
            let ground_h = self.scene.terrain_height_at(hx, hz, 45_000).0;
            let (bx, bz) = self
                .wuxia_gauntlet
                .active_boss()
                .map_or((hx, hz - 5_200), |b| (b.x_mm, b.z_mm));
            let ground_b = self.scene.terrain_height_at(bx, bz, 45_000).0;
            if let Some(b) = self.wuxia_gauntlet.active_boss_mut() {
                b.elevation_mm = ground_b;
            }
            self.player.x_mm = hx;
            self.player.z_mm = hz;
            self.player.elevation_mm = ground_h;
            self.player.vel_x_mm = 0;
            self.player.vel_z_mm = 0;
            self.player.vel_y_mm = 0;
            self.player.air_jumps_used = 0;
            self.player.yaw_u16 = 32_768;
            self.player.hp = self.player.max_hp;
            self.player.qi_x10 = self.player.max_qi_x10;
            self.squads_lairs.activate_lair(kind, ground_h);
            self.lair_vanguard_boss_triggered_mask |= 1u8 << (kind as u8);
            self.emit_audio(SimAudioKind::StarChartChime, 0.0, 0.96);
            self.emit_vfx(
                SimVfxKind::QiEmpowerDome,
                bx,
                ground_b + 160,
                bz,
                0,
                5_200,
                2,
                true,
                rgb,
                [rgb[0] * 4.2, rgb[1] * 4.2, rgb[2] * 4.2],
            );
            self.push_log(msg, rgb);
        }
        self.citadel_raid.step_tick();
        if let Some(act) = intent.citadel_action {
            let cev = self.citadel_raid.apply_action(
                act,
                self.player.x_mm,
                self.player.z_mm,
                &mut self.rng,
            );
            if let Some((tx, tz, ty)) = cev.teleport_target {
                self.player.x_mm = tx;
                self.player.z_mm = tz;
                self.player.elevation_mm = ty;
                self.player.vel_x_mm = 0;
                self.player.vel_z_mm = 0;
                self.player.vel_y_mm = 0;
                self.player.air_jumps_used = 0;
                self.emit_audio(SimAudioKind::Dash, 0.0, 0.92);
                self.emit_vfx(
                    SimVfxKind::DashAfterimage,
                    tx,
                    ty + 220,
                    tz,
                    0,
                    2_600,
                    2,
                    true,
                    [0.36, 0.92, 0.78],
                    [1.2, 3.2, 2.8],
                );
            }
            if cev.balconies_collapsed > 0 {
                self.screen_shake_bps = self.screen_shake_bps.max(3_200);
                self.emit_audio(
                    SimAudioKind::PropBreak(PropMaterial::TimberCrate),
                    0.0,
                    0.96,
                );
                self.emit_vfx(
                    SimVfxKind::PropShatterPuff,
                    self.player.x_mm,
                    self.player.elevation_mm + 240,
                    self.player.z_mm,
                    0,
                    5_600,
                    2,
                    true,
                    [0.98, 0.62, 0.24],
                    [3.6, 2.0, 0.7],
                );
                self.push_log(
                    "【镇岳破廊】飞檐敌楼木栈应声崩塌，上层城垣奇袭通道已辟！",
                    [0.98, 0.72, 0.34],
                );
            }
            if let Some(cid) = cev.chest_opened {
                self.hero_build.copper_wen =
                    self.hero_build.copper_wen.saturating_add(cev.copper_gained);
                self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.96);
                let ch = self.citadel_raid.chests[cid as usize];
                let col = ch.rarity.color_rgb();
                self.emit_vfx(
                    SimVfxKind::DeflectRing,
                    ch.x_mm,
                    ch.y_mm + 420,
                    ch.z_mm,
                    0,
                    1_800,
                    1,
                    true,
                    col,
                    [col[0] * 2.4, col[1] * 2.4, col[2] * 2.4],
                );
                self.push_log(
                    format!(
                        "【秘库得宝】开启[{}]战箱获「{}」+{}文（镇岳套 {}/3 · 共鸣+{}%）",
                        ch.rarity.label_zh(),
                        ch.piece_name_zh,
                        cev.copper_gained,
                        self.citadel_raid.set_pieces_collected,
                        self.citadel_raid.set_synergy_bonus_bps() / 100
                    ),
                    col,
                );
            }
            if cev.boss_phase_shift || cev.boss_defeated {
                let bx = self.citadel_raid.iron_pagoda_boss.x_mm;
                let by = self.citadel_raid.iron_pagoda_boss.y_mm;
                let bz = self.citadel_raid.iron_pagoda_boss.z_mm;
                self.screen_shake_bps = self.screen_shake_bps.max(4_000);
                self.emit_audio(SimAudioKind::StarChartChime, 0.0, 0.98);
                self.emit_vfx(
                    SimVfxKind::HitSpark,
                    bx,
                    by + 1_400,
                    bz,
                    0,
                    2_200,
                    1,
                    true,
                    [1.0, 0.42, 0.18],
                    [2.8, 1.2, 0.45],
                );
                if cev.boss_defeated {
                    self.hero_build.copper_wen =
                        self.hero_build.copper_wen.saturating_add(cev.copper_gained);
                    self.push_log(
                        "【斩将夺关】镇岳铁浮屠·幽冥战尊伏诛！传世龙纹秘库大开！",
                        [1.0, 0.78, 0.30],
                    );
                }
            }
        }
        let passenger_start = (self.player.x_mm, self.player.z_mm);
        let mut visitors = self.lake_walkers();
        if let Some(fact) = intent.festival_action
            && (fact != 1
                || (intent.travel_region.is_none()
                    && (self.active_region != WorldRegionId::LinanWestLake
                        || self.lake_boat_available())))
        {
            let ww = match self.active_region {
                WorldRegionId::LinanWestLake => 1u8,
                WorldRegionId::YangzhouCanal => 2u8,
                _ => 0u8,
            };
            let (fev, flog) = self
                .festivals
                .apply_interactive_action(fact, ww, &mut self.rng);
            if let Some((tx, tz, ty)) = fev.deck_teleport_mm {
                self.player.x_mm = tx;
                self.player.z_mm = tz;
                self.player.elevation_mm = ty;
                self.player.vel_x_mm = 0;
                self.player.vel_z_mm = 0;
                self.player.vel_y_mm = 0;
                self.player.air_jumps_used = 0;
                self.emit_audio(SimAudioKind::Dash, 0.0, 0.82);
            }
            if fev.wish_launched.is_some() {
                self.emit_audio(SimAudioKind::StarChartChime, 0.0, 0.88);
                self.emit_vfx(
                    SimVfxKind::DeflectRing,
                    self.player.x_mm,
                    self.player.elevation_mm + 280,
                    self.player.z_mm,
                    0,
                    1_900,
                    1,
                    true,
                    [1.0, 0.84, 0.36],
                    [2.4, 1.9, 0.65],
                );
            }
            if fev.chabaixi_stage.is_some() {
                self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.86);
                if fev.chabaixi_won {
                    self.emit_audio(SimAudioKind::StarChartChime, 0.0, 0.94);
                }
            }
            if fev.copper_reward > 0 {
                self.hero_build.copper_wen =
                    self.hero_build.copper_wen.saturating_add(fev.copper_reward);
            }
            if fev.qi_bonus_x10 > 0 {
                self.player.qi_x10 =
                    (self.player.qi_x10 + fev.qi_bonus_x10).min(self.player.max_qi_x10);
            }
            if fev.heal_full {
                self.player.hp = self.player.max_hp;
            }
            if let Some((msg, rgb)) = flog {
                self.push_log(msg, rgb);
            }
        }
        if let Some(m_act) = intent.tomb_mirror_action {
            self.apply_tomb_mirror_action(m_act);
        }
        if let Some(c_act) = intent.companion_action {
            self.apply_companion_action(c_act);
        }
        if let Some(k_act) = intent.culinary_action {
            self.apply_culinary_action(k_act);
        }
        self.culinary_mastery.step_tick();
        if let Some(b_act) = intent.banquet_action {
            self.apply_banquet_action(b_act);
        }
        self.banquet_tournament.step_tick();
        if let Some(bo_act) = intent.bounty_action {
            self.apply_bounty_action(bo_act);
        }
        self.bounty_board.step_tick();
        if let Some(sc) = intent.story_choice {
            self.apply_story_choice(sc);
        }
        if let Some(exam_venue) = intent.narrative_exam_action {
            self.apply_narrative_exam_action(exam_venue);
        }
        if let Some(pin_cmd) = intent.pin_horizon_landmark {
            self.set_horizon_landmark_pin(pin_cmd);
        }
        if intent.toggle_horizon_pathfollow {
            self.toggle_horizon_pathfollow();
        }
        if self.horizon_nav.active_target.is_some() {
            self.step_horizon_nav_pursuit(&mut intent);
        }
        if let Some(lc_act) = intent.living_campaign_action {
            self.apply_living_campaign_action(lc_act);
        }
        if let Some(lc_msg) =
            self.living_campaign
                .step_tick(self.tick, self.active_region, &mut self.rng)
        {
            self.push_log(lc_msg, [0.96, 0.76, 0.36]);
        }
        if let Some(ob_act) = intent.outer_boss_crypt_action {
            self.apply_outer_boss_crypt_action(ob_act);
        }
        let ob_out = self.outer_bosses_crypts.step_tick(
            self.player.x_mm,
            self.player.z_mm,
            self.player.elevation_mm,
            intent.guard_held,
            intent.dash_pressed,
            intent.jump_pressed,
        );
        if ob_out.countered_by_player {
            self.hitstop_ticks = self.hitstop_ticks.max(4);
            self.boss_telegraphs_deflected = self.boss_telegraphs_deflected.saturating_add(1);
            self.grant_rage_bps(650);
            self.emit_audio(SimAudioKind::Deflect, 0.0, 0.96);
            self.emit_vfx(
                SimVfxKind::DeflectRing,
                self.player.x_mm,
                self.player.elevation_mm + 1_150,
                self.player.z_mm,
                self.player.yaw_u16,
                2_800,
                2,
                true,
                [1.0, 0.86, 0.34],
                [6.2, 4.8, 1.1],
            );
            if let Some(ck) = ob_out.counter_kind {
                self.push_log(
                    format!("【破招反制 · {}】震溃外域首领架势！", ck.label_zh()),
                    [1.0, 0.88, 0.36],
                );
            }
        } else if ob_out.player_damage_taken > 0 {
            self.player.hp = (self.player.hp - ob_out.player_damage_taken).max(1);
            self.player.hit_flash = 10;
            self.emit_audio(SimAudioKind::HitImpact, 0.0, 0.90);
            self.emit_damage_popup(
                self.player.x_mm,
                self.player.elevation_mm + 1_900,
                self.player.z_mm,
                ob_out.player_damage_taken,
                DamagePopupKind::Normal,
            );
        }
        if self.festivals.west_pier.engaged() {
            self.companion_squad
                .wait_at_pier(self.tick, passenger_start, &mut visitors);
            intent.move_x = 0;
            intent.move_z = 0;
            intent.jump_pressed = false;
            intent.dash_pressed = false;
            intent.toggle_mount = false;
            intent.cast_menpai_skill = None;
            intent.trigger_ultimate = false;
            intent.trigger_held = false;
        } else if self.combat_physics_v2_enabled
            && self.combat_physics_v2.witness_clash_hold_ticks > 0
            && self.active_region == WorldRegionId::QingheTown
        {
            self.step_v2_companion_duel_perimeter();
            self.companion_squad.constrain_with_scene(
                &self.scene,
                self.active_region,
                self.player.floor_level,
                self.player.elevation_mm,
            );
            for m in &mut self.companion_squad.members {
                if m.recruited && m.floor_level == 0 {
                    resolve_v2_qinghe_tavern_fixtures(
                        &mut m.x_mm,
                        &mut m.z_mm,
                        &mut m.vx_mm,
                        &mut m.vz_mm,
                        AGENT_RADIUS_MM + 60,
                    );
                }
            }
        } else {
            let mut advance = (self.player.vel_x_mm, self.player.vel_z_mm);
            if self.active_region == WorldRegionId::LinanWestLake && advance == (0, 0) {
                // A stop against a companion sets velocity to zero. The
                // next held movement must still request room to pass.
                advance = (i32::from(intent.move_x) * 6, i32::from(intent.move_z) * 6);
            }
            self.companion_squad.step_in_crowd(
                self.tick,
                self.player.x_mm,
                self.player.z_mm,
                advance.0,
                advance.1,
                &self.aegis_wall_boxes,
                &mut self.aegis_metrics,
                &mut self.rng,
                &mut visitors,
                true,
            );
            self.companion_squad.constrain_with_scene(
                &self.scene,
                self.active_region,
                self.player.floor_level,
                self.player.elevation_mm,
            );
            if self.combat_physics_v2_enabled && self.active_region == WorldRegionId::QingheTown {
                for m in &mut self.companion_squad.members {
                    if m.recruited && m.floor_level == 0 {
                        resolve_v2_qinghe_tavern_fixtures(
                            &mut m.x_mm,
                            &mut m.z_mm,
                            &mut m.vx_mm,
                            &mut m.vz_mm,
                            AGENT_RADIUS_MM + 60,
                        );
                    }
                }
            }
        }
        // Keep boarded lantern-boat passenger glued smoothly to the cruising painted skiff deck!
        if let Some(b_idx) = self.festivals.boat_ride.boarded_boat_idx {
            let valid_region = (b_idx <= 1 && self.active_region == WorldRegionId::LinanWestLake)
                || (b_idx >= 2 && self.active_region == WorldRegionId::YangzhouCanal);
            if !valid_region {
                self.festivals.leave_region();
            }
        }
        if let Some(route_u8) = intent.launch_voyage {
            let route = crate::maritime_voyage::MaritimeRouteId::from_u8(route_u8);
            match self
                .maritime_voyage
                .launch_voyage(route, self.hero_build.copper_wen)
            {
                Ok((cost, msg, rgb)) => {
                    self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_sub(cost);
                    self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.86);
                    self.push_log(msg, rgb);
                }
                Err((msg, rgb)) => self.push_log(msg, rgb),
            }
        }
        if intent.cycle_festival {
            let (msg, rgb) = self.festivals.cycle_next();
            self.emit_audio(SimAudioKind::StarChartChime, 0.0, 0.72);
            self.push_log(msg, rgb);
        } else if let Some(fest_u8) = intent.set_festival {
            let (msg, rgb) = self
                .festivals
                .set_festival(crate::festivals::SongFestivalId::from_u8(fest_u8), 2_400);
            self.push_log(msg, rgb);
        }
        if intent.cycle_menpai {
            self.hero_build.menpai = self.hero_build.menpai.next();
            self.emit_audio(SimAudioKind::PageFlip, 0.0, 0.54);
            let mp = self.hero_build.menpai;
            self.push_log(
                format!("门派切换 → 【{}】· {}", mp.name_zh(), mp.title_zh()),
                mp.accent_rgb(),
            );
        }
        if intent.cycle_weapon {
            self.hero_build.weapon_class = self.hero_build.weapon_class.next();
            self.recompute_hero_stats();
            self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.58);
            let wc = self.hero_build.weapon_class;
            self.push_log(
                format!("易兵 → 【{}】· {}", wc.name_zh(), wc.style_tag_zh()),
                [0.94, 0.84, 0.52],
            );
        }
        if let Some(set_u8) = intent.attune_suit {
            let set = EquipSetId::from_u8(set_u8);
            if set != EquipSetId::None {
                self.hero_build.attune_suit_set(set);
                self.recompute_hero_stats();
                self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.68);
                self.push_log(
                    format!(
                        "套装共鸣 → 【{}】({})",
                        set.name_zh(),
                        set.tier_effect_zh(6)
                    ),
                    set.accent_rgb(),
                );
            }
        }
        if let Some(act_u8) = intent.trigger_activity {
            let kind = ActivityKind::from_u8(act_u8);
            if kind != ActivityKind::None {
                self.player.mounted_horse_idx = None;
                self.trigger_activity(kind);
            }
        }
        if intent.toggle_mount {
            self.toggle_warhorse_mount();
        }
        if (self.player.is_indoors
            || self.player.active_building.is_some()
            || self.player.floor_level > 0
            || self.player.on_rooftop
            || self.active_tomb.active_inside
            || self.outer_bosses_crypts.active_crypt_idx.is_some()
            || self.festivals.boat_ride.boarded_boat_idx.is_some())
            && self.player.mounted_horse_idx.is_some()
        {
            self.player.mounted_horse_idx = None;
        }
        self.tick_substance_pools();
        // Tick active living-world activity (cancel cleanly on strong movement or combat release)
        if self.player.activity_ticks > 0 {
            let cancel_move = intent.move_x.abs() > 260
                || intent.move_z.abs() > 260
                || intent.dash_pressed
                || intent.jump_pressed
                || intent.trigger_held
                || intent.cast_menpai_skill.is_some();
            if cancel_move {
                self.player.activity_ticks = 0;
                self.player.active_activity = ActivityKind::None;
                self.player.activity_target_npc = None;
                self.player.activity_bubble_zh = "";
            } else {
                self.player.activity_ticks -= 1;
                // Gentle passive regen during Relax / Sleep / Entertainment
                if matches!(
                    self.player.active_activity,
                    ActivityKind::Relax | ActivityKind::Sleep | ActivityKind::Entertainment
                ) && self.tick.is_multiple_of(12)
                {
                    self.player.hp = (self.player.hp + 4).min(self.player.max_hp);
                    self.player.qi_x10 = (self.player.qi_x10 + 18).min(self.player.max_qi_x10);
                }
                if self.player.activity_ticks == 0 {
                    self.player.active_activity = ActivityKind::None;
                    self.player.activity_target_npc = None;
                    self.player.activity_bubble_zh = "";
                }
            }
        }
        if let Some(mp_idx) = intent.cast_menpai_skill {
            if self.try_cast_menpai_skill(mp_idx) {
                self.player.menpai_buffer_ticks = 0;
                self.player.menpai_buffer_skill = None;
            } else {
                self.player.menpai_buffer_skill = Some(mp_idx);
                self.player.menpai_buffer_ticks = INPUT_BUFFER_TICKS;
            }
        } else if self.player.menpai_buffer_ticks > 0 {
            if self.menpai_cd_ticks == 0 {
                if let Some(mp_idx) = self.player.menpai_buffer_skill.take() {
                    let _ = self.try_cast_menpai_skill(mp_idx);
                }
                self.player.menpai_buffer_ticks = 0;
            } else {
                self.player.menpai_buffer_ticks -= 1;
                if self.player.menpai_buffer_ticks == 0 {
                    self.player.menpai_buffer_skill = None;
                }
            }
        }
        // --- M21 Active Orbiting Dragon Sentry (`飞龙在天`) & Move-and-Fire Wave Stream (`六脉神剑`) ---
        if self.player.feilong_sentry_ticks > 0 {
            self.player.feilong_sentry_ticks -= 1;
            if self.player.feilong_sentry_ticks.is_multiple_of(14) {
                let px = self.player.x_mm;
                let pz = self.player.z_mm;
                let orbit_yaw = ((self.tick * 910) & 0xFFFF) as u16;
                let (hits, _) = self.apply_arc_damage(
                    px,
                    pz,
                    orbit_yaw,
                    4_100,
                    32_767,
                    38,
                    2_600,
                    8,
                    0,
                    60,
                    true,
                    ElemAxis::Fire,
                );
                if hits > 0 {
                    self.grant_rage_bps(180);
                }
            }
        }
        if self.player.liumai_stream_ticks > 0 {
            self.player.liumai_stream_ticks -= 1;
            if self.player.liumai_stream_ticks.is_multiple_of(6) {
                self.spawn_liumai_wave_projectile();
            }
        }
        // Advance deterministic solar clock smoothly every 4 ticks (`10_000 bps` = 1 full solar cycle)
        if self.tick.is_multiple_of(4) {
            self.solar_hour_bps = self.solar_hour_bps.saturating_add(1);
            if self.solar_hour_bps >= 10_000 {
                self.solar_hour_bps = 0;
                self.day_count = self.day_count.saturating_add(1);
            }
        }
        // M35 Step Northern Song living society, supply chains & social life whenever shichen advances
        let cur_shichen =
            crate::society::SongSocietyState::shichen_index_from_solar(self.solar_hour_bps);
        if cur_shichen != self.society.last_shichen_idx {
            if let Some(headline) =
                self.society
                    .step_shichen(self.day_count, cur_shichen, &mut self.rng)
            {
                self.push_journal(headline, [0.84, 0.90, 0.72]);
            }
            self.gastronomy
                .step_shichen_supply_chain(cur_shichen, self.day_count, &mut self.rng);
            let _ = self
                .supply_chain
                .supply_coupled_gastronomy(&mut self.gastronomy);
            self.supply_chain
                .mirror_to_ontology_and_society(&mut self.ontology_supply, &mut self.society);
            self.trade_supply.step_shichen_trade(cur_shichen);
            let active_circuit = match self.scene.region_at(self.player.x_mm, self.player.z_mm) {
                WorldRegionId::BianjingMetro => 1,       // 开封府界
                WorldRegionId::SuzhouPeachTerrace => 12, // 两浙路
                WorldRegionId::WudangPeak => 4,          // 京西南路
                WorldRegionId::WindcliffCitadel => 7,    // 河东路
                WorldRegionId::QilianWilds => 9,         // 秦凤路
                WorldRegionId::HuashanPrecipice => 3,    // 永兴军路 (西岳华山)
                WorldRegionId::EmeiCloudSummit => 18,    // 成都府路 (峨眉金顶)
                WorldRegionId::QuanzhouPort => 16,       // 福建路 (泉州刺桐港 · 市舶司)
                WorldRegionId::SongshanShaolin => 2,     // 京西北路 (嵩山少林 · 达摩石窟)
                WorldRegionId::LinanWestLake => 12,      // 两浙路 (临安西湖 · 苏堤烟柳)
                WorldRegionId::ChengduBrocade => 18,     // 成都府路 (益州交子务 · 蜀锦坊)
                WorldRegionId::DunhuangMogao => 9,       // 秦凤路 / 河西走廊 (莫高石窟 · 丝路驿馆)
                WorldRegionId::LuoyangLongmen => 3,      // 京西北路 (西京洛阳 · 龙门伊水)
                WorldRegionId::YangzhouCanal => 10,      // 淮南东路 (扬州二十四桥 · 漕运盐坊)
                WorldRegionId::YanyunPass => 6,          // 河北北境 (燕云雄关 · 居庸烽燧)
                WorldRegionId::GuangzhouFanfang => 22,   // 广南东路 (广州蕃坊 · 南海波斯市)
                WorldRegionId::TaishanAscent => 0,       // 京东东路 (东岳泰山 · 十八盘南天门)
                WorldRegionId::HengshanYuelu => 16,      // 荆湖南路 (南岳衡山 · 岳麓书院)
                WorldRegionId::JianmenPass => 20,        // 利州路 (剑门雄关 · 蜀道天梯)
                WorldRegionId::BaidiThreeGorges => 21,   // 夔州路 (白帝孤城 · 瞿塘夔门)
                WorldRegionId::JingdezhenKiln => 13,     // 江南东路 (景德镇御窑 · 青白瓷坊)
                WorldRegionId::WuchangYellowCrane => 15, // 荆湖北路 (武昌黄鹤楼 · 江汉诗渡)
                WorldRegionId::LushanWhiteDeer => 14,    // 江南西路 (庐山白鹿洞 · 书院溪桥)
                WorldRegionId::BianheCanalLock => 2,     // 京东西路 (汴河运河大闸 · 漕运水关)
                WorldRegionId::CangzhouSaltGranary => 5, // 河北东路 (沧州御河盐仓 · 铁狮官署)
                WorldRegionId::LuzhouTeaPost => 11,      // 淮南西路 (庐州茶马驿城 · 徽商官道)
                WorldRegionId::ZigongSaltWell => 19,     // 梓州路 (自贡卓筒盐井 · 蜀南竹涧)
                _ => 0,                                  // 京东东路 (清河镇)
            };
            self.survey_runtime.sync_circuit_and_economy(
                active_circuit,
                &self.gastronomy,
                &self.life_sim,
                &self.trade_supply,
                &self.society,
            );
        }
        let moving_now = (i32::from(intent.move_x).abs() + i32::from(intent.move_z).abs()) > 250;
        if let Some(disc_msg) = self.open_road.step_with_velocity(
            self.tick,
            self.player.x_mm,
            self.player.z_mm,
            self.player.vel_x_mm,
            self.player.vel_z_mm,
            moving_now,
            self.player.mounted_horse_idx.is_some(),
            self.active_tomb.active_inside || self.outer_bosses_crypts.active_crypt_idx.is_some(),
        ) {
            self.emit_audio(SimAudioKind::ClueInspect, 0.0, 0.76);
            self.push_log(disc_msg, [0.96, 0.86, 0.46]);
        }
        self.open_road.sync_ground_elevations(&self.scene);
        for (_cid, comm, qty) in self.open_road.drain_coach_deliveries() {
            self.supply_chain.ingest_coach_delivery(comm, qty);
        }
        // Wave-8 (`PARITY-2`): Bidirectional `player_needs` <-> `open_road.survival` mirror and
        // shared 11-axis `step_character_needs` homeostatic drift every 30 ticks!
        self.player_needs
            .sync_from_travel_survival(&self.open_road.survival);
        if self.tick > 0 && self.tick.is_multiple_of(30) {
            let sleeping = self.player.active_activity == ActivityKind::Sleep;
            let heavy_labor = self.player.action_ticks > 0
                || self.player.dash_ticks > 0
                || (moving_now && self.player.mounted_horse_idx.is_none());
            crate::character_kernel::step_character_needs(
                &mut self.player_needs,
                self.life_sim.weather,
                sleeping,
                heavy_labor,
                self.player.is_indoors,
                self.tick,
            );
            // Keep `hunger`/`thirst`/`fatigue` strictly coupled to `open_road.survival` on passive
            // ticks so existing 24-tick travel survival & confection reserve math never double-drains.
            self.player_needs
                .sync_from_travel_survival(&self.open_road.survival);
        }

        // --- Soul Sacrifice Offering Deck switching (always responsive, even mid-walk or tail recovery) ---
        if let Some((page, slot)) = intent.select_page_and_slot {
            let prev_page = self.deck.active_page;
            self.deck.select_page_and_slot(page, slot);
            if self.deck.active_page != prev_page {
                self.emit_audio(SimAudioKind::PageFlip, 0.0, 0.55);
                self.push_log(
                    format!(
                        "翻页 → {} · 执招【{}】",
                        crate::deck::PAGE_TITLES[self.deck.active_page].0,
                        self.deck.active_skill().display_name
                    ),
                    self.deck.active_skill().color_rgb,
                );
            }
        } else {
            if intent.page_delta != 0 {
                self.deck.flip_page(intent.page_delta);
                self.emit_audio(SimAudioKind::PageFlip, 0.0, 0.55);
                self.push_log(
                    format!(
                        "翻页 → {} · 【{}】",
                        crate::deck::PAGE_TITLES[self.deck.active_page].0,
                        self.deck.active_skill().display_name
                    ),
                    self.deck.active_skill().color_rgb,
                );
            }
            if let Some(slot) = intent.select_slot {
                self.deck.select_slot(slot);
            }
        }

        // --- Aim focus & smooth capped yaw turning (`MOT-02`: `<= 360°/s` peaceful, `<= 540°/s` combat, speed-tapered equine turns!) ---
        let pre_planar_spd = isqrt_u64(
            (i64::from(self.player.vel_x_mm) * i64::from(self.player.vel_x_mm)
                + i64::from(self.player.vel_z_mm) * i64::from(self.player.vel_z_mm))
                as u64,
        ) as i32;
        let horse_turn_cap_u16: u16 = if pre_planar_spd < 2_200 {
            // Stationary / slow-walk warhorse turns briskly on the spot (< 22°/tick `MOT-02` cap)
            3_200
        } else {
            let t_bps = ((pre_planar_spd - 2_200).clamp(0, 14_300) * 10_000) / 14_300;
            (1_080 - (480 * t_bps) / 10_000) as u16
        };
        let in_combat_turn = intent.aim_x.abs() > 80
            || intent.aim_z.abs() > 80
            || self.player.action_ticks > 0
            || intent.guard_held
            || intent.trigger_held
            || intent.dash_pressed
            || self.player.dash_ticks > 0;
        if intent.aim_x.abs() > 80 || intent.aim_z.abs() > 80 {
            let aim_yaw = atan2_u16(i32::from(intent.aim_z), i32::from(intent.aim_x));
            self.player.yaw_u16 =
                crate::life_sim::turn_towards_u16(self.player.yaw_u16, aim_yaw, 1_638);
        } else if intent.move_x.abs() > 120 || intent.move_z.abs() > 120 {
            let move_yaw = atan2_u16(i32::from(intent.move_z), i32::from(intent.move_x));
            let turn_cap = if self.player.mounted_horse_idx.is_some() {
                horse_turn_cap_u16
            } else if in_combat_turn {
                1_638
            } else {
                1_092
            };
            self.player.yaw_u16 =
                crate::life_sim::turn_towards_u16(self.player.yaw_u16, move_yaw, turn_cap);
        }

        // --- Qinggong Dash (`A` / Space) with ADV-04 6-tick input buffering & ink-cyan afterimages ---
        let dash_eligible = self.player.dash_cd == 0 && self.player.dash_ticks == 0;
        let fire_dash = if intent.dash_pressed {
            if dash_eligible {
                self.player.dash_buffer_ticks = 0;
                true
            } else {
                self.player.dash_buffer_ticks = INPUT_BUFFER_TICKS;
                false
            }
        } else if self.player.dash_buffer_ticks > 0 {
            if dash_eligible {
                self.player.dash_buffer_ticks = 0;
                true
            } else {
                self.player.dash_buffer_ticks -= 1;
                false
            }
        } else {
            false
        };
        if fire_dash {
            let dash_yaw = if intent.move_x.abs() > 100 || intent.move_z.abs() > 100 {
                atan2_u16(i32::from(intent.move_z), i32::from(intent.move_x))
            } else {
                self.player.yaw_u16
            };
            self.player.dash_yaw_u16 = dash_yaw;
            self.player.dash_ticks = 11;
            self.player.dash_cd = 22;
            self.player.action_ticks = 0;
            self.player.pivot_brake_ticks = 0;
            self.deck.charging = false;
            self.deck.charge_ticks = 0;
            self.emit_audio(SimAudioKind::Dash, 0.0, 0.58);
            self.emit_vfx(
                SimVfxKind::DashAfterimage,
                self.player.x_mm,
                0,
                self.player.z_mm,
                self.player.yaw_u16,
                650,
                0,
                false,
                [0.24, 0.88, 0.84],
                [1.4, 4.8, 4.6],
            );
        }

        // --- Qi Guard (`LT` / RMB) ---
        let guarding =
            intent.guard_held && self.player.dash_ticks == 0 && self.player.action_ticks == 0;
        if guarding {
            self.player.guard_ticks = self.player.guard_ticks.saturating_add(1);
            self.deck.charging = false;
            self.deck.charge_ticks = 0;
            self.player.attack_buffer_ticks = 0;
        } else {
            self.player.guard_ticks = 0;
        }

        // --- Page-specific `绝学` Rage Ultimate (`LB+RB` / `F`) ---
        if intent.trigger_ultimate && self.player.rage_bps >= RAGE_MAX_BPS {
            self.deck.charging = false;
            self.deck.charge_ticks = 0;
            self.prev_charge_stage = 0;
            self.player.attack_buffer_ticks = 0;
            self.try_release_ultimate();
        }

        // --- Trigger (`RT` / LMB) hold-to-charge, release-to-unleash with ADV-04 6-tick attack buffer ---
        let active_idx = self.deck.active_index();
        let active_cost_x10 = self.deck.skills[active_idx].qi_cost * 10;
        let offering_eligible = !guarding
            && self.player.dash_ticks == 0
            && self.deck.cooldowns[active_idx] == 0
            && self.player.qi_x10 >= active_cost_x10
            && (self.player.action_ticks == 0 || self.player.in_dc_window());
        let mut armed_attack_this_tick = false;
        if !guarding {
            if intent.trigger_held {
                if self.player.dash_ticks == 0 {
                    if !self.deck.charging {
                        self.deck.charging = true;
                        self.deck.charge_ticks = 0;
                        self.prev_charge_stage = 0;
                    } else {
                        self.deck.charge_ticks =
                            (self.deck.charge_ticks + 1).min(OfferingDeck::CHARGE_MAX_TICKS);
                        let stage = self.deck.charge_stage();
                        if stage > self.prev_charge_stage {
                            self.prev_charge_stage = stage;
                            self.emit_audio(SimAudioKind::ChargeStage(stage), 0.0, 0.62);
                            let sk = self.deck.active_skill().clone();
                            self.emit_vfx(
                                SimVfxKind::ChargeStageGlint,
                                self.player.x_mm,
                                1_050,
                                self.player.z_mm,
                                self.player.yaw_u16,
                                if stage == 2 { 1_650 } else { 1_100 },
                                stage,
                                self.deck.empowered,
                                sk.color_rgb,
                                sk.hdr_rgb,
                            );
                        }
                    }
                }
            } else if self.prev_trigger_held && self.deck.charging {
                let stage = self.deck.charge_stage();
                self.deck.charging = false;
                self.deck.charge_ticks = 0;
                self.prev_charge_stage = 0;
                if offering_eligible {
                    self.player.attack_buffer_ticks = 0;
                    self.try_release_active_offering(stage);
                } else {
                    self.player.attack_buffer_stage = stage;
                    self.player.attack_buffer_ticks = INPUT_BUFFER_TICKS;
                    armed_attack_this_tick = true;
                }
            }
        }
        if !armed_attack_this_tick && self.player.attack_buffer_ticks > 0 {
            if offering_eligible && !intent.trigger_held {
                let stage = self.player.attack_buffer_stage;
                self.player.attack_buffer_ticks = 0;
                self.try_release_active_offering(stage);
            } else {
                self.player.attack_buffer_ticks -= 1;
            }
        }
        self.prev_trigger_held = intent.trigger_held;

        // --- M20 Trait-Driven `轻功` Vertical Leap & Mid-Air Cloud-Step with ADV-04 Coyote + Jump Buffer ---
        let qg = self.computed_stats.qinggong;
        let cur_terrain_y = self
            .scene
            .terrain_height_at(self.player.x_mm, self.player.z_mm, self.player.elevation_mm)
            .0;
        let cur_roof_y = self
            .scene
            .rooftop_surface_at(self.player.x_mm, self.player.z_mm, self.player.elevation_mm)
            .map(|(_, y, _)| y)
            .unwrap_or(0);
        let cur_floor_y = if self.active_tomb.active_inside {
            TOMB_FLOOR_Y_MM
        } else if let Some(cid) = self.outer_bosses_crypts.active_crypt_idx {
            self.outer_bosses_crypts.crypts[usize::from(cid)].floor_elev_mm
        } else if !self.player.on_rooftop
            && let Some(bid) = self.player.active_building
        {
            let (_, st_y, on_st) = self.scene.sample_stair_and_elevation(
                Some(bid),
                self.player.x_mm,
                self.player.z_mm,
                self.player.floor_level,
            );
            if on_st || self.player.floor_level > 0 {
                st_y
            } else {
                self.scene.building_base_y_mm(bid).max(cur_terrain_y)
            }
        } else {
            cur_terrain_y.max(cur_roof_y)
        };
        let is_currently_airborne = self.player.vel_y_mm > 0
            || (self.player.active_building.is_none()
                && self.player.elevation_mm > cur_floor_y + 220);
        if !is_currently_airborne && self.player.vel_y_mm == 0 {
            self.player.coyote_ticks = COYOTE_TIME_TICKS;
            self.player.jumped_from_ground = false;
        } else if self.player.jumped_from_ground {
            self.player.coyote_ticks = 0;
        }
        let can_ground_jump = !is_currently_airborne
            || (self.player.coyote_ticks > 0 && !self.player.jumped_from_ground);
        let can_air_jump = !can_ground_jump
            && self.player.air_jumps_used < qg.max_air_jumps
            && self.player.qi_x10 >= qg.qi_cost_x10;
        let jump_eligible = self.player.action_ticks == 0 && (can_ground_jump || can_air_jump);
        let fire_jump = if intent.jump_pressed {
            if jump_eligible {
                self.player.jump_buffer_ticks = 0;
                true
            } else {
                self.player.jump_buffer_ticks = INPUT_BUFFER_TICKS;
                false
            }
        } else if self.player.jump_buffer_ticks > 0 {
            if jump_eligible {
                self.player.jump_buffer_ticks = 0;
                true
            } else {
                self.player.jump_buffer_ticks -= 1;
                false
            }
        } else {
            false
        };
        if fire_jump {
            let leap_yaw = if intent.move_x.abs() > 100 || intent.move_z.abs() > 100 {
                atan2_u16(i32::from(intent.move_z), i32::from(intent.move_x))
            } else {
                self.player.yaw_u16
            };
            let vrgb = qg.trait_kind.vfx_rgb();
            if can_ground_jump {
                self.player.vel_y_mm = qg.jump_impulse_mm_s;
                self.player.air_jumps_used = 0;
                self.player.coyote_ticks = 0;
                self.player.jumped_from_ground = true;
                self.player.pivot_brake_ticks = 0;
                self.player.on_rooftop = false;
                self.player.vel_x_mm += (cos_bps(leap_yaw) * 3_200) / 10_000;
                self.player.vel_z_mm += (sin_bps(leap_yaw) * 3_200) / 10_000;
                self.emit_audio(SimAudioKind::QinggongLeap, 0.0, 0.72);
                self.emit_vfx(
                    SimVfxKind::QinggongLeapRing,
                    self.player.x_mm,
                    self.player.elevation_mm + 120,
                    self.player.z_mm,
                    leap_yaw,
                    1_450,
                    0,
                    false,
                    vrgb,
                    [vrgb[0] * 3.8, vrgb[1] * 3.8, vrgb[2] * 3.8],
                );
            } else if can_air_jump {
                self.player.qi_x10 -= qg.qi_cost_x10;
                self.player.air_jumps_used = self.player.air_jumps_used.saturating_add(1);
                self.player.coyote_ticks = 0;
                self.player.jumped_from_ground = true;
                self.player.vel_y_mm = qg.air_jump_impulse_mm_s;
                self.player.on_rooftop = false;
                self.player.vel_x_mm = (cos_bps(leap_yaw) * qg.air_surge_mm_s) / 10_000;
                self.player.vel_z_mm = (sin_bps(leap_yaw) * qg.air_surge_mm_s) / 10_000;
                self.emit_audio(SimAudioKind::QinggongLeap, 0.0, 0.86);
                self.emit_vfx(
                    SimVfxKind::QinggongLeapRing,
                    self.player.x_mm,
                    self.player.elevation_mm + 140,
                    self.player.z_mm,
                    leap_yaw,
                    1_850,
                    self.player.air_jumps_used,
                    true,
                    vrgb,
                    [vrgb[0] * 4.8, vrgb[1] * 4.8, vrgb[2] * 4.8],
                );
                if self.player.air_jumps_used >= 2 {
                    self.push_log(
                        format!(
                            "【轻功 · {}】云龙{}折，凌空腾跃！",
                            qg.trait_kind.name_zh(),
                            self.player.air_jumps_used
                        ),
                        vrgb,
                    );
                }
            }
        } else if is_currently_airborne && !self.player.jumped_from_ground {
            self.player.coyote_ticks = self.player.coyote_ticks.saturating_sub(1);
        }

        // --- Planar Player Movement (M2: Pure-Integer Accel/Decel, 8-Tick Pivot-Brake, Terrain-Grade Speed & Highway Gallop) ---
        let airborne_now = self.player.vel_y_mm != 0
            || (self.player.active_building.is_none()
                && self.player.elevation_mm > cur_floor_y + 220);
        let mx = i32::from(intent.move_x);
        let mz = i32::from(intent.move_z);
        let mag = isqrt_u64((mx * mx + mz * mz) as u64) as i32;
        if self.player.dash_ticks > 0 {
            self.player.pivot_brake_ticks = 0;
            self.player.dash_ticks -= 1;
            let spd = 15_800;
            self.player.vel_x_mm = (cos_bps(self.player.dash_yaw_u16) * spd) / 10_000;
            self.player.vel_z_mm = (sin_bps(self.player.dash_yaw_u16) * spd) / 10_000;
            self.player.anim_state = ANIM_DASH;
            if self.player.dash_ticks.is_multiple_of(3) {
                self.emit_vfx(
                    SimVfxKind::DashAfterimage,
                    self.player.x_mm,
                    self.player.elevation_mm,
                    self.player.z_mm,
                    self.player.yaw_u16,
                    620,
                    if self.deck.empowered { 2 } else { 1 },
                    self.deck.empowered,
                    [0.24, 0.86, 0.88],
                    [1.5, 4.6, 5.2],
                );
            }
        } else {
            let is_mounted = self.player.mounted_horse_idx.is_some();
            let on_post_road = is_mounted
                && (imperial_road_distance_mm(self.player.x_mm, self.player.z_mm) <= 8_000
                    || self
                        .scene
                        .is_on_continent_bridge(self.player.x_mm, self.player.z_mm, 0)
                    || (self.horizon_nav.pathfollow_engaged
                        && self.player.x_mm.abs().max(self.player.z_mm.abs()) >= 24_000));
            let raw_speed = if self.player.action_ticks > 0 {
                2_200
            } else if guarding {
                2_400
            } else if self.deck.charging {
                4_300
            } else if self.player.on_rooftop {
                (6_800 * qg.rooftop_speed_bps) / 10_000
            } else if airborne_now {
                (7_400 * qg.rooftop_speed_bps) / 11_000
            } else if is_mounted {
                if on_post_road { 16_500 } else { 11_700 }
            } else {
                6_800
            };
            let cur_spd = isqrt_u64(
                (i64::from(self.player.vel_x_mm) * i64::from(self.player.vel_x_mm)
                    + i64::from(self.player.vel_z_mm) * i64::from(self.player.vel_z_mm))
                    as u64,
            ) as i32;
            if mag > 80 {
                // Pure-integer terrain-grade speed modulation (`-22%` steep uphill, `+8%` gentle downhill)
                let grade_bps: i32 = if !airborne_now
                    && !self.player.is_indoors
                    && !self.active_tomb.active_inside
                    && self.outer_bosses_crypts.active_crypt_idx.is_none()
                    && self.player.active_building.is_none()
                    && !jianghu_world::linan::SITE.contains(self.player.x_mm, self.player.z_mm)
                {
                    let ux_bps = (mx * 10_000) / mag;
                    let uz_bps = (mz * 10_000) / mag;
                    let y_here = self
                        .scene
                        .ground_height_mm(self.player.x_mm, self.player.z_mm);
                    let y_ahead = self.scene.ground_height_mm(
                        self.player.x_mm + (ux_bps * 1_000) / 10_000,
                        self.player.z_mm + (uz_bps * 1_000) / 10_000,
                    );
                    let dy_mm = y_ahead - y_here;
                    if dy_mm > 30 && dy_mm <= 750 {
                        10_000 - ((dy_mm - 30).min(420) * 2_200) / 420
                    } else if (-750..=-25).contains(&dy_mm) {
                        10_000 + ((-dy_mm - 25).min(220) * 800) / 220
                    } else {
                        10_000
                    }
                } else {
                    10_000
                };
                let graded_speed = ((i64::from(raw_speed) * i64::from(grade_bps)) / 10_000) as i32;
                let clamped = mag.min(1_000);
                let spd = (graded_speed * clamped) / 1_000;
                if airborne_now {
                    self.player.pivot_brake_ticks = 0;
                    // Preserve smooth aerial leap momentum while steering toward desired roof/window
                    let tx = (mx * spd) / mag;
                    let tz = (mz * spd) / mag;
                    self.player.vel_x_mm = (self.player.vel_x_mm * 72 + tx * 28) / 100;
                    self.player.vel_z_mm = (self.player.vel_z_mm * 72 + tz * 28) / 100;
                } else {
                    // Check `> 115°` (`cos(115°) ≈ -0.4226`) direction-reversal 8-tick pivot-plant brake
                    let dot = i64::from(self.player.vel_x_mm) * i64::from(mx)
                        + i64::from(self.player.vel_z_mm) * i64::from(mz);
                    let oppose_115 = cur_spd >= 3_600
                        && dot < -((i64::from(cur_spd) * i64::from(mag) * 4_226) / 10_000);
                    if self.player.pivot_brake_ticks == 0 && oppose_115 {
                        self.player.pivot_brake_ticks = 8;
                    }
                    if self.player.pivot_brake_ticks > 0 {
                        self.player.pivot_brake_ticks -= 1;
                        let brake_step = if is_mounted { 960 } else { 860 };
                        if cur_spd <= brake_step {
                            self.player.vel_x_mm = 0;
                            self.player.vel_z_mm = 0;
                        } else {
                            let rem = cur_spd - brake_step;
                            self.player.vel_x_mm =
                                ((i64::from(self.player.vel_x_mm) * i64::from(rem))
                                    / i64::from(cur_spd)) as i32;
                            self.player.vel_z_mm =
                                ((i64::from(self.player.vel_z_mm) * i64::from(rem))
                                    / i64::from(cur_spd)) as i32;
                        }
                    } else if is_mounted {
                        let (tx, tz) = if cur_spd >= 5_200 {
                            // High-speed warhorse carves smooth equine arcs along speed-capped yaw
                            (
                                (cos_bps(self.player.yaw_u16) * spd) / 10_000,
                                (sin_bps(self.player.yaw_u16) * spd) / 10_000,
                            )
                        } else {
                            ((mx * spd) / mag, (mz * spd) / mag)
                        };
                        let dvx = tx - self.player.vel_x_mm;
                        let dvz = tz - self.player.vel_z_mm;
                        let dv_norm = isqrt_u64(
                            (i64::from(dvx) * i64::from(dvx) + i64::from(dvz) * i64::from(dvz))
                                as u64,
                        ) as i32;
                        // Heavy warhorse canter push-off (`4.2 m/s`) + smooth canter->gallop (`13.2 m/s²`)
                        // and weighty equine rein-in deceleration (`25.2 m/s²`).
                        let is_braking = spd < cur_spd
                            || (i64::from(self.player.vel_x_mm) * i64::from(dvx)
                                + i64::from(self.player.vel_z_mm) * i64::from(dvz)
                                < 0);
                        let max_dv = if is_braking {
                            420
                        } else if cur_spd < 4_200 {
                            (4_400 - cur_spd).clamp(220, 4_200)
                        } else {
                            220
                        };
                        if dv_norm <= max_dv {
                            self.player.vel_x_mm = tx;
                            self.player.vel_z_mm = tz;
                        } else {
                            self.player.vel_x_mm +=
                                ((i64::from(dvx) * i64::from(max_dv)) / i64::from(dv_norm)) as i32;
                            self.player.vel_z_mm +=
                                ((i64::from(dvz) * i64::from(max_dv)) / i64::from(dv_norm)) as i32;
                        }
                    } else {
                        // Agile wuxia footwork: decompose current planar velocity into forward
                        // parallel & lateral-slip components so 90° doorway/stall cuts plant cleanly
                        // without ice-skate drift while preserving genuine multi-tick sprint startup
                        // (`4.4 -> 5.0 -> 5.6 -> 6.2 -> 6.8 m/s`, `-100 mm`) balanced by crisp
                        // 3-tick heel-plant stopping (`+106 mm`).
                        const FOOT_LAUNCH_MM_S: i32 = 4_400;
                        const FOOT_ACCEL_STEP: i32 = 600;
                        const FOOT_CUT_DECEL_STEP: i32 = 2_400;

                        let ux_bps = (mx * 10_000) / mag;
                        let uz_bps = (mz * 10_000) / mag;
                        let vx = self.player.vel_x_mm;
                        let vz = self.player.vel_z_mm;
                        let v_par = ((i64::from(vx) * i64::from(ux_bps)
                            + i64::from(vz) * i64::from(uz_bps))
                            / 10_000) as i32;
                        let v_par_x = ((i64::from(v_par) * i64::from(ux_bps)) / 10_000) as i32;
                        let v_par_z = ((i64::from(v_par) * i64::from(uz_bps)) / 10_000) as i32;
                        let v_lat_x = vx - v_par_x;
                        let v_lat_z = vz - v_par_z;
                        let v_lat_mag = isqrt_u64(
                            (i64::from(v_lat_x) * i64::from(v_lat_x)
                                + i64::from(v_lat_z) * i64::from(v_lat_z))
                                as u64,
                        ) as i32;

                        let max_par_dv = if spd > v_par {
                            if v_par < 0 {
                                FOOT_CUT_DECEL_STEP
                            } else if v_par < FOOT_LAUNCH_MM_S {
                                (FOOT_LAUNCH_MM_S - v_par).clamp(FOOT_ACCEL_STEP, FOOT_LAUNCH_MM_S)
                            } else {
                                FOOT_ACCEL_STEP
                            }
                        } else {
                            FOOT_CUT_DECEL_STEP
                        };
                        let new_v_par = v_par + (spd - v_par).clamp(-max_par_dv, max_par_dv);
                        let (new_lat_x, new_lat_z) = if v_lat_mag <= FOOT_CUT_DECEL_STEP {
                            (0, 0)
                        } else {
                            let rem = v_lat_mag - FOOT_CUT_DECEL_STEP;
                            (
                                ((i64::from(v_lat_x) * i64::from(rem)) / i64::from(v_lat_mag))
                                    as i32,
                                ((i64::from(v_lat_z) * i64::from(rem)) / i64::from(v_lat_mag))
                                    as i32,
                            )
                        };

                        let mut nvx = ((i64::from(new_v_par) * i64::from(ux_bps)) / 10_000) as i32
                            + new_lat_x;
                        let mut nvz = ((i64::from(new_v_par) * i64::from(uz_bps)) / 10_000) as i32
                            + new_lat_z;
                        let cap_spd = spd.max(cur_spd);
                        let new_spd = isqrt_u64(
                            (i64::from(nvx) * i64::from(nvx) + i64::from(nvz) * i64::from(nvz))
                                as u64,
                        ) as i32;
                        if new_spd > cap_spd && new_spd > 0 {
                            nvx =
                                ((i64::from(nvx) * i64::from(cap_spd)) / i64::from(new_spd)) as i32;
                            nvz =
                                ((i64::from(nvz) * i64::from(cap_spd)) / i64::from(new_spd)) as i32;
                        }
                        self.player.vel_x_mm = nvx;
                        self.player.vel_z_mm = nvz;
                    }
                }
                if self.player.vel_x_mm != 0 || self.player.vel_z_mm != 0 {
                    let v_yaw = atan2_u16(self.player.vel_z_mm, self.player.vel_x_mm);
                    let myaw_cap = if is_mounted {
                        horse_turn_cap_u16
                    } else {
                        1_638
                    };
                    self.player.move_yaw_u16 = crate::life_sim::turn_towards_u16(
                        self.player.move_yaw_u16,
                        v_yaw,
                        myaw_cap,
                    );
                }
            } else if airborne_now {
                self.player.pivot_brake_ticks = 0;
                self.player.vel_x_mm = (self.player.vel_x_mm * 94) / 100;
                self.player.vel_z_mm = (self.player.vel_z_mm * 94) / 100;
            } else {
                self.player.pivot_brake_ticks = 0;
                let decel_step = if is_mounted { 420 } else { 2_400 };
                if cur_spd <= decel_step {
                    self.player.vel_x_mm = 0;
                    self.player.vel_z_mm = 0;
                } else {
                    let rem = cur_spd - decel_step;
                    self.player.vel_x_mm = ((i64::from(self.player.vel_x_mm) * i64::from(rem))
                        / i64::from(cur_spd)) as i32;
                    self.player.vel_z_mm = ((i64::from(self.player.vel_z_mm) * i64::from(rem))
                        / i64::from(cur_spd)) as i32;
                }
            }
        }

        if self.player.action_ticks > 0 {
            self.player.action_ticks -= 1;
            self.player.anim_state = ANIM_ATTACK;
        } else if guarding {
            self.player.anim_state = ANIM_GUARD;
        }

        self.approach_counter(&order);
        let mut prev_x_mm = self.player.x_mm;
        let mut prev_z_mm = self.player.z_mm;
        // Yield to intended motion even on the tick the hero has to stop.
        let mut approach_velocity = (self.player.vel_x_mm, self.player.vel_z_mm);
        let intended_x_mm = prev_x_mm + ((self.player.vel_x_mm * DT_60HZ_Q16) >> 16);
        let intended_z_mm = prev_z_mm + ((self.player.vel_z_mm * DT_60HZ_Q16) >> 16);
        self.player.x_mm = intended_x_mm;
        self.player.z_mm = intended_z_mm;
        let prev_elev_mm = self.player.elevation_mm;
        if airborne_now || self.player.vel_y_mm != 0 {
            self.player.elevation_mm += (self.player.vel_y_mm * DT_60HZ_Q16) >> 16;
            self.player.vel_y_mm =
                (self.player.vel_y_mm - ((qg.gravity_mm_s2 * DT_60HZ_Q16) >> 16)).max(-16_500);
        }

        // --- M20 Mid-Air High-Rise Window Breach (`飞身破窗` straight into 2F/3F cutaway rooms!) ---
        let breached_window = if qg.can_breach_window
            && (airborne_now || self.player.on_rooftop || self.player.dash_ticks > 0)
        {
            self.try_breach_nearby_window()
        } else {
            false
        };

        let prev_b = self.player.active_building;
        let prev_floor = self.player.floor_level;
        let mut used_character_kernel = false;
        if self.active_tomb.active_inside {
            // M34 Seamless Subterranean PCG Tomb-City walkability, puzzles, traps, guards, boss & loot!
            if !self
                .active_tomb
                .layout
                .is_walkable(self.player.x_mm, self.player.z_mm)
            {
                // Slide cleanly along X or Z axis against subterranean stone walls & closed seals
                let x_ok = self
                    .active_tomb
                    .layout
                    .is_walkable(self.player.x_mm, prev_z_mm);
                let z_ok = self
                    .active_tomb
                    .layout
                    .is_walkable(prev_x_mm, self.player.z_mm);
                if x_ok && !z_ok {
                    self.player.z_mm = prev_z_mm;
                } else if z_ok && !x_ok {
                    self.player.x_mm = prev_x_mm;
                } else {
                    self.player.x_mm = prev_x_mm;
                    self.player.z_mm = prev_z_mm;
                }
            }
            if self.player.vel_y_mm <= 0 && self.player.elevation_mm <= TOMB_FLOOR_Y_MM + 160 {
                self.player.elevation_mm = TOMB_FLOOR_Y_MM;
                self.player.vel_y_mm = 0;
                self.player.air_jumps_used = 0;
                self.player.jumped_from_ground = false;
            }
            self.player.on_rooftop = false;
            self.player.active_building = None;
            self.player.floor_level = 0;
            self.player.is_indoors = true;
            self.player.room_name_zh = self
                .active_tomb
                .layout
                .room_name_at(self.player.x_mm, self.player.z_mm);
            self.step_tomb_dungeon();
        } else if let Some(cid) = self.outer_bosses_crypts.active_crypt_idx {
            let cspec = &outer_boss_crypt_specs()[usize::from(cid)].crypt;
            let layout = jianghu_world::outer_bosses_crypts::build_outer_crypt_walk_layout(cspec);
            // T2: Enforce deterministic vaulted-room & corridor walkability collision (matching TombDungeon)
            if !layout.is_walkable(self.player.x_mm, self.player.z_mm, PLAYER_RADIUS_MM) {
                let x_ok = layout.is_walkable(self.player.x_mm, prev_z_mm, PLAYER_RADIUS_MM);
                let z_ok = layout.is_walkable(prev_x_mm, self.player.z_mm, PLAYER_RADIUS_MM);
                if x_ok && !z_ok {
                    self.player.z_mm = prev_z_mm;
                    self.player.vel_z_mm = 0;
                } else if z_ok && !x_ok {
                    self.player.x_mm = prev_x_mm;
                    self.player.vel_x_mm = 0;
                } else if layout.is_walkable(prev_x_mm, prev_z_mm, PLAYER_RADIUS_MM) {
                    self.player.x_mm = prev_x_mm;
                    self.player.z_mm = prev_z_mm;
                    self.player.vel_x_mm = 0;
                    self.player.vel_z_mm = 0;
                } else {
                    let (cx, cz) = layout.clamp_to_room(
                        usize::from(self.outer_bosses_crypts.active_crypt_room_idx),
                        self.player.x_mm,
                        self.player.z_mm,
                        PLAYER_RADIUS_MM,
                    );
                    self.player.x_mm = cx;
                    self.player.z_mm = cz;
                    self.player.vel_x_mm = 0;
                    self.player.vel_z_mm = 0;
                }
            }
            if let Some(live_room_idx) = layout.room_index_at(self.player.x_mm, self.player.z_mm) {
                self.outer_bosses_crypts.active_crypt_room_idx = live_room_idx;
            }
            let floor_y = self.outer_bosses_crypts.crypts[usize::from(cid)].floor_elev_mm;
            if self.player.vel_y_mm <= 0 && self.player.elevation_mm <= floor_y + 160 {
                self.player.elevation_mm = floor_y;
                self.player.vel_y_mm = 0;
                self.player.air_jumps_used = 0;
                self.player.jumped_from_ground = false;
            }
            self.player.on_rooftop = false;
            self.player.active_building = None;
            self.player.floor_level = 0;
            self.player.is_indoors = true;
            let room_i = usize::from(self.outer_bosses_crypts.active_crypt_room_idx);
            self.player.room_name_zh = cspec
                .rooms
                .get(room_i)
                .map_or("外域暗窟", |r| r.name_zh.as_str());
        } else if self.festivals.west_pier.engaged()
            || self.festivals.boat_ride.boarded_boat_idx.is_some()
        {
            // Ride the vessel after its step below, without borrowing a
            // shoreline, lake-bed or bridge elevation at the same X/Z.
            self.player.on_rooftop = false;
            self.player.active_building = None;
            self.player.floor_level = 0;
            self.player.is_indoors = false;
            self.player.room_name_zh = "画舫甲板";
            self.player.air_jumps_used = 0;
            self.player.dash_ticks = 0;
            if self.player.action_ticks == 0 {
                self.player.anim_state = ANIM_IDLE;
            }
        } else if !breached_window {
            let recovered = self.constrain_market_player(prev_x_mm, prev_z_mm, prev_elev_mm);
            let crashing_door = self.player.dash_ticks > 0 || self.player.action_ticks > 0;
            let is_elevated_flight = self.player.on_rooftop
                || self.player.vel_y_mm != 0
                || airborne_now
                || (self.player.active_building.is_none()
                    && self.player.elevation_mm >= cur_terrain_y + 1_200);
            let mut on_stair = false;
            let terr_lbl: Option<&'static str>;
            if !recovered && !is_elevated_flight {
                // Wave-8 (`PARITY-1`): Grounded protagonist walking routes strictly through the
                // single shared `step_character_body` kernel (core + M102 macro interiors + water
                // guard + 3D storey/stairs/terrain + unified `is_indoors` + `MOT-01` post-collision Δs).
                used_character_kernel = true;
                let prev_anim_phase = self.player.anim_phase;
                let update_gait =
                    self.player.dash_ticks == 0 && self.player.action_ticks == 0 && !guarding;
                let mut body = crate::character_kernel::CharacterBody {
                    x_mm: self.player.x_mm,
                    z_mm: self.player.z_mm,
                    elevation_mm: self.player.elevation_mm,
                    vx_mm: self.player.vel_x_mm,
                    vz_mm: self.player.vel_z_mm,
                    yaw_u16: self.player.yaw_u16,
                    floor_level: self.player.floor_level,
                    active_building: self.player.active_building,
                    is_indoors: self.player.is_indoors,
                    anim_state: self.player.anim_state,
                    anim_phase: prev_anim_phase,
                    radius_mm: PLAYER_RADIUS_MM,
                };
                let move_intent = crate::character_kernel::CharacterMoveIntent {
                    desire_vx_mm: self.player.vel_x_mm,
                    desire_vz_mm: self.player.vel_z_mm,
                    target_yaw_u16: None,
                    turn_cap_u16: 0,
                    allow_smooth_door: crashing_door,
                    enforce_water_guard: !jianghu_world::linan::SITE.contains(prev_x_mm, prev_z_mm),
                    enforce_building_exclusion: false,
                    position_pre_integrated: true,
                    outer_region: Some(self.active_region),
                    stride_phase_per_mm: 20,
                    stride_phase_max_inc: 4_200,
                    update_locomotion_gait: update_gait,
                    run_speed_threshold_mm_s: 5_000,
                };
                let outcome = crate::character_kernel::step_character_body(
                    &mut body,
                    move_intent,
                    &self.scene,
                    (prev_x_mm, prev_z_mm),
                );
                on_stair = outcome.on_stair;
                terr_lbl = outcome.terrain_label;
                self.player.x_mm = body.x_mm;
                self.player.z_mm = body.z_mm;
                self.player.vel_x_mm = body.vx_mm;
                self.player.vel_z_mm = body.vz_mm;
                self.player.active_building = body.active_building;
                self.player.floor_level = body.floor_level;
                self.player.is_indoors = body.is_indoors;
                self.player.anim_state = body.anim_state;
                self.player.anim_phase = body.anim_phase;
                self.player.on_rooftop = false;
                if body.active_building.is_some() || prev_elev_mm <= body.elevation_mm + 240 {
                    self.player.elevation_mm = body.elevation_mm;
                    self.player.vel_y_mm = 0;
                    self.player.air_jumps_used = 0;
                    self.player.jumped_from_ground = false;
                } else {
                    // Sheer cliff drop (`> 240 mm`): preserve elevation so airborne fall & coyote grace trigger cleanly!
                    self.player.elevation_mm = prev_elev_mm;
                }
                if let Some(door_idx) = outcome.bumped_door
                    && crashing_door
                {
                    let yaw = self.player.yaw_u16;
                    self.damage_prop(door_idx, 120, yaw, false);
                    let dx_pos = self.scene.props[door_idx].x_mm;
                    let dz_pos = self.scene.props[door_idx].z_mm;
                    for other in 0..self.scene.props.len() {
                        if other != door_idx
                            && !self.scene.props[other].is_destroyed
                            && self.scene.props[other].kind == PropKind::DoorLeaf
                            && (self.scene.props[other].x_mm - dx_pos).abs() < 2_800
                            && (self.scene.props[other].z_mm - dz_pos).abs() < 900
                        {
                            self.damage_prop(other, 120, yaw, false);
                        }
                    }
                    self.screen_shake_bps = self.screen_shake_bps.max(4_600);
                    self.emit_audio(SimAudioKind::DoorSmash, 0.0, 0.92);
                    self.push_log("飞身撞碎木门，直闯室内！", [0.96, 0.78, 0.42]);
                }
                if self.player.floor_level == 0 {
                    let pre_extra = (self.player.x_mm, self.player.z_mm);
                    let mask = self.unlocked_gate_mask();
                    self.scene.resolve_maze_gate_collision_mask(
                        &mut self.player.x_mm,
                        &mut self.player.z_mm,
                        PLAYER_RADIUS_MM,
                        mask,
                    );
                    self.scene.resolve_cliff_wall_collision(
                        &mut self.player.x_mm,
                        &mut self.player.z_mm,
                        PLAYER_RADIUS_MM,
                        self.player.elevation_mm,
                    );
                    self.constrain_lake_motion(prev_x_mm, prev_z_mm);
                    if (self.player.x_mm, self.player.z_mm) != pre_extra {
                        body.x_mm = self.player.x_mm;
                        body.z_mm = self.player.z_mm;
                        body.vx_mm = self.player.vel_x_mm;
                        body.vz_mm = self.player.vel_z_mm;
                        body.anim_phase = prev_anim_phase;
                        let _ = body.apply_post_collision_gait(
                            (prev_x_mm, prev_z_mm),
                            (intended_x_mm, intended_z_mm),
                            20,
                            4_200,
                            5_000,
                            update_gait,
                        );
                        self.player.vel_x_mm = body.vx_mm;
                        self.player.vel_z_mm = body.vz_mm;
                        self.player.anim_state = body.anim_state;
                        self.player.anim_phase = body.anim_phase;
                        let (ty, _) = self.scene.terrain_height_at(
                            self.player.x_mm,
                            self.player.z_mm,
                            prev_elev_mm.max(self.player.elevation_mm),
                        );
                        if self.player.active_building.is_none() && prev_elev_mm <= ty + 240 {
                            self.player.elevation_mm = ty;
                        }
                        self.player.active_building = self
                            .scene
                            .building_containing(self.player.x_mm, self.player.z_mm)
                            .map(|b| b.id);
                        self.player.is_indoors = self.player.active_building.is_some()
                            || self
                                .scene
                                .macro_interior_room_at(self.player.x_mm, self.player.z_mm)
                                .is_some();
                    }
                }
            } else {
                if recovered {
                    // No player stride or impulse along an invalid rescue segment.
                    (prev_x_mm, prev_z_mm) = (self.player.x_mm, self.player.z_mm);
                    approach_velocity = (0, 0);
                } else {
                    self.scene.resolve_airborne_collision(
                        &mut self.player.x_mm,
                        &mut self.player.z_mm,
                        PLAYER_RADIUS_MM,
                        self.player.elevation_mm,
                    );
                }

                // --- Vertical Surface & Rooftop Landing Resolution ---
                self.constrain_lake_motion(prev_x_mm, prev_z_mm);
                let (terr_y, tl) = self.scene.terrain_height_at(
                    self.player.x_mm,
                    self.player.z_mm,
                    prev_elev_mm.max(self.player.elevation_mm),
                );
                terr_lbl = tl;
                let roof_hit = self.scene.rooftop_surface_at(
                    self.player.x_mm,
                    self.player.z_mm,
                    prev_elev_mm.max(self.player.elevation_mm),
                );
                let inside_low_bldg = !self.player.on_rooftop
                    && self.player.vel_y_mm == 0
                    && !airborne_now
                    && self
                        .scene
                        .building_containing(self.player.x_mm, self.player.z_mm)
                        .is_some();

                if inside_low_bldg {
                    self.player.active_building = self
                        .scene
                        .building_containing(self.player.x_mm, self.player.z_mm)
                        .map(|b| b.id);
                    let (new_floor, stair_elev_mm, st_flag) =
                        self.scene.sample_stair_and_elevation(
                            self.player.active_building,
                            self.player.x_mm,
                            self.player.z_mm,
                            if prev_b == self.player.active_building {
                                prev_floor
                            } else {
                                0
                            },
                        );
                    on_stair = st_flag;
                    self.player.floor_level = new_floor;
                    self.player.elevation_mm = if new_floor > 0 || st_flag {
                        stair_elev_mm
                    } else if let Some(bid) = self.player.active_building {
                        self.scene.building_base_y_mm(bid).max(terr_y)
                    } else {
                        terr_y
                    };
                    self.player.on_rooftop = false;
                } else {
                    // Airborne, rooftop running, or mountain-climbing outdoor traversal
                    let (support_y, landed_roof) = match roof_hit {
                        Some((_, ry, _)) if ry >= terr_y => (ry, true),
                        _ => (terr_y, false),
                    };
                    // Snap threshold (`+ 240 mm`) stays strictly above the `airborne_now` threshold (`+ 220 mm`)
                    // so stepping off Hongqiao or sloped bridges never traps the player in a `(160, 220] mm` hover dead zone.
                    if self.player.vel_y_mm <= 0 && self.player.elevation_mm <= support_y + 240 {
                        if self.player.elevation_mm < support_y || self.player.vel_y_mm < 0 {
                            self.player.elevation_mm = support_y;
                            self.player.vel_y_mm = 0;
                            self.player.air_jumps_used = 0;
                            self.player.jumped_from_ground = false;
                        } else if self.player.vel_y_mm == 0 {
                            // Smoothly walk down sloped roofs, mountain stairs & bridges
                            self.player.elevation_mm = support_y;
                        }
                        self.player.on_rooftop = landed_roof;
                        if landed_roof {
                            self.player.active_building = None;
                            self.player.floor_level = 0;
                        } else {
                            let b_opt = self
                                .scene
                                .building_containing(self.player.x_mm, self.player.z_mm)
                                .map(|b| b.id);
                            self.player.active_building = b_opt;
                            if b_opt.is_none() {
                                self.player.floor_level = 0;
                            }
                        }
                    } else {
                        // Actively soaring mid-air above rooftops/streets!
                        self.player.on_rooftop = false;
                        if self.player.elevation_mm > terr_y + 1_600 {
                            self.player.active_building = None;
                            self.player.floor_level = 0;
                        }
                    }
                }
            }
            if self.player.active_building.is_none() {
                self.player.floor_level = 0;
            }

            let macro_room_opt = self
                .scene
                .macro_interior_room_at(self.player.x_mm, self.player.z_mm);
            let (room_zh, indoors) = if self.player.on_rooftop {
                ("飞檐屋脊", false)
            } else if self.player.vel_y_mm != 0 && self.player.active_building.is_none() {
                ("凌空轻功", false)
            } else if let Some((_, macro_room)) = macro_room_opt {
                (macro_room.role.label_zh(), true)
            } else if let Some(tl) = terr_lbl
                && self.player.active_building.is_none()
            {
                (tl, false)
            } else {
                self.scene.room_label_at_floor(
                    self.player.x_mm,
                    self.player.z_mm,
                    self.player.floor_level,
                )
            };
            self.player.room_name_zh = room_zh;
            self.player.is_indoors = if used_character_kernel {
                self.player.active_building.is_some() || macro_room_opt.is_some()
            } else {
                indoors
            };

            // M33 / T1 / T4: Live warhorse mount sync, indoor/crypt dismount & ground_height_mm grounding
            if let Some(hi) = self.player.mounted_horse_idx {
                if indoors
                    || self.player.active_building.is_some()
                    || self.player.floor_level > 0
                    || self.player.on_rooftop
                    || self.active_tomb.active_inside
                    || self.outer_bosses_crypts.active_crypt_idx.is_some()
                {
                    self.player.mounted_horse_idx = None;
                    if let Some(horse) = self.horse_mounts.get_mut(hi as usize) {
                        horse.speed_mm_s = 0;
                        horse.y_mm = self.scene.ground_height_mm(horse.x_mm, horse.z_mm);
                    }
                } else if let Some(horse) = self.horse_mounts.get_mut(hi as usize) {
                    let post_dx = self.player.x_mm - prev_x_mm;
                    let post_dz = self.player.z_mm - prev_z_mm;
                    let actual_ds = isqrt_u64(
                        (i64::from(post_dx) * i64::from(post_dx)
                            + i64::from(post_dz) * i64::from(post_dz))
                            as u64,
                    ) as i32;
                    let spd = actual_ds * 60;
                    horse.x_mm = self.player.x_mm;
                    horse.y_mm = self.player.elevation_mm;
                    horse.z_mm = self.player.z_mm;
                    horse.yaw_u16 = crate::life_sim::turn_towards_u16(
                        horse.yaw_u16,
                        self.player.yaw_u16,
                        horse_turn_cap_u16,
                    );
                    horse.speed_mm_s = spd;
                    if actual_ds > 6 {
                        horse.gallop_phase_u16 = horse
                            .gallop_phase_u16
                            .wrapping_add(((actual_ds * 15) as u16).clamp(1, 3_600));
                        if self.player.gallop_step_cd == 0 {
                            self.player.gallop_step_cd = if spd > 8_000 { 13 } else { 19 };
                            let px = self.player.x_mm;
                            let py = self.player.elevation_mm;
                            let pz = self.player.z_mm;
                            let yaw = horse.yaw_u16;
                            self.emit_audio(SimAudioKind::HorseGallop, 0.0, 0.52);
                            self.emit_vfx(
                                SimVfxKind::HoofDustPuff,
                                px,
                                py + 90,
                                pz,
                                yaw,
                                920,
                                0,
                                false,
                                [0.76, 0.68, 0.56],
                                [1.1, 1.0, 0.85],
                            );
                        } else {
                            self.player.gallop_step_cd -= 1;
                        }
                    }
                }
            }

            if prev_b == self.player.active_building && self.player.floor_level != prev_floor {
                self.emit_audio(SimAudioKind::StairStep, 0.0, 0.72);
                let dir_zh = if self.player.floor_level > prev_floor {
                    "登阶而上"
                } else {
                    "缓步下楼"
                };
                self.push_journal(format!("{dir_zh} → {room_zh}"), [0.92, 0.86, 0.62]);
            } else if on_stair
                && (self.player.vel_x_mm.abs() + self.player.vel_z_mm.abs()) > 350
                && self.tick.is_multiple_of(14)
            {
                self.emit_audio(SimAudioKind::StairStep, 0.0, 0.42);
            }
            if prev_b != self.player.active_building {
                if let Some(bid) = self.player.active_building {
                    let bname = self
                        .scene
                        .buildings
                        .iter()
                        .find(|b| b.id == bid)
                        .map(|b| b.name_zh)
                        .unwrap_or("室内");
                    self.push_journal(
                        format!("无缝切入室内 → {bname} · {room_zh}"),
                        [0.95, 0.84, 0.56],
                    );
                } else if !self.player.on_rooftop {
                    self.push_journal(format!("跃出室外 → {room_zh}"), [0.68, 0.88, 0.96]);
                }
            }
        }
        // M2 / MOT-01: Post-collision actual world displacement `Δs_mm` strictly governs
        // post-collision `vel_x_mm / vel_z_mm` and `player.anim_phase` (`0` stride advance when blocked!).
        if !used_character_kernel
            && !breached_window
            && !self.festivals.west_pier.engaged()
            && self.festivals.boat_ride.boarded_boat_idx.is_none()
        {
            let actual_dx_mm = self.player.x_mm - prev_x_mm;
            let actual_dz_mm = self.player.z_mm - prev_z_mm;
            if self.player.x_mm != intended_x_mm || self.player.z_mm != intended_z_mm {
                // Clamp post-collision velocity without ever turning a market landing/glide
                // correction (`vel == 0`) into a synthetic launch impulse!
                let clamp_post_vel = |pre_v: i32, disp_v: i32| -> i32 {
                    if pre_v == 0 || (pre_v > 0 && disp_v <= 0) || (pre_v < 0 && disp_v >= 0) {
                        0
                    } else if pre_v > 0 {
                        pre_v.min(disp_v)
                    } else {
                        pre_v.max(disp_v)
                    }
                };
                self.player.vel_x_mm = clamp_post_vel(self.player.vel_x_mm, actual_dx_mm * 60);
                self.player.vel_z_mm = clamp_post_vel(self.player.vel_z_mm, actual_dz_mm * 60);
            }
            let actual_ds_mm = isqrt_u64(
                (i64::from(actual_dx_mm) * i64::from(actual_dx_mm)
                    + i64::from(actual_dz_mm) * i64::from(actual_dz_mm)) as u64,
            ) as i32;
            let eff_spd_mm_s = actual_ds_mm * 60;
            if self.player.dash_ticks == 0 && self.player.action_ticks == 0 && !guarding {
                if actual_ds_mm > 0 {
                    self.player.anim_state = if eff_spd_mm_s > 5_000 {
                        ANIM_RUN
                    } else {
                        ANIM_WALK
                    };
                    self.player.anim_phase = self
                        .player
                        .anim_phase
                        .wrapping_add(((actual_ds_mm * 20).clamp(1, 4_200)) as u16);
                } else {
                    self.player.anim_state = ANIM_IDLE;
                }
            }
        }
        if self.combat_physics_v2_enabled
            && self.active_region == WorldRegionId::QingheTown
            && self.player.floor_level == 0
            && !self.player.on_rooftop
            && !self.active_tomb.active_inside
            && self.outer_bosses_crypts.active_crypt_idx.is_none()
        {
            resolve_v2_qinghe_tavern_fixtures(
                &mut self.player.x_mm,
                &mut self.player.z_mm,
                &mut self.player.vel_x_mm,
                &mut self.player.vel_z_mm,
                PLAYER_RADIUS_MM + 40,
            );
        }
        // Unconditional post-movement spatial invariants across all branches (tomb, crypt, window breach, rooftop, indoors)
        if (self.player.is_indoors
            || self.player.active_building.is_some()
            || self.player.floor_level > 0
            || self.player.on_rooftop
            || self.active_tomb.active_inside
            || self.outer_bosses_crypts.active_crypt_idx.is_some())
            && let Some(hi) = self.player.mounted_horse_idx.take()
            && let Some(horse) = self.horse_mounts.get_mut(hi as usize)
        {
            horse.speed_mm_s = 0;
            horse.y_mm = self.scene.ground_height_mm(horse.x_mm, horse.z_mm);
        }
        // T4: Keep every unmounted warhorse grounded cleanly on `ground_height_mm` (bridges, ramps, terrain).
        for (idx, horse) in self.horse_mounts.iter_mut().enumerate() {
            if self.player.mounted_horse_idx != Some(idx as u8) {
                horse.speed_mm_s = 0;
                horse.y_mm = self.scene.ground_height_mm(horse.x_mm, horse.z_mm);
            }
        }
        if self.player.active_building.is_none() {
            self.player.floor_level = 0;
        }
        // T5: Synchronize `active_region` immediately upon overland region arrival (outside subterranean vaults)
        // so minimap titles, biome soundscapes, living campaign visits, and region-gated `[V]` prompts switch cleanly.
        let cur_region = self.scene.region_at(self.player.x_mm, self.player.z_mm);
        if !self.active_tomb.active_inside
            && self.outer_bosses_crypts.active_crypt_idx.is_none()
            && cur_region != self.active_region
        {
            self.active_region = cur_region;
            let _ = self.living_campaign.record_region_visit(cur_region as u8);
            self.push_journal(
                format!(
                    "踏入新境 → {}（{}）",
                    cur_region.name_zh(),
                    cur_region.circuit_zh()
                ),
                [0.62, 0.90, 0.84],
            );
        }
        // M56: Step deterministic Northern Song Four-Season & Dynamic Weather engine!
        if let Some((w_msg, w_rgb)) = self.weather.step_tick(
            self.day_count,
            cur_region,
            self.player.elevation_mm,
            &mut self.rng,
        ) {
            self.push_journal(w_msg, w_rgb);
        }
        // M60: Step Northern Song Four-Season Living Festivals & Maritime Silk Road Voyages!
        if let Some((f_msg, f_rgb)) = self.festivals.step_tick(self.weather.season) {
            self.push_journal(f_msg, f_rgb);
        }
        if let Some(motion) = self.festivals.advance_west_pier_with_helm(
            passenger_start.0,
            passenger_start.1,
            &mut self.skiff_helm,
            skiff_helm_input.0,
            skiff_helm_input.1,
            &visitors,
        ) {
            let p = &mut self.player;
            (p.x_mm, p.elevation_mm, p.z_mm) = motion.position;
            (p.vel_x_mm, p.vel_z_mm) = motion.relative;
            p.vel_y_mm = 0;
            p.yaw_u16 = motion.facing;
            p.anim_state = if motion.relative == (0, 0) {
                ANIM_IDLE
            } else {
                ANIM_WALK
            };
            p.room_name_zh = if self.festivals.west_pier.walking() {
                "苏堤西渡栈桥"
            } else if self.festivals.west_pier.engaged() {
                "画舫甲板"
            } else {
                "苏堤"
            };
        } else if let Some(idx) = self.festivals.boat_ride.boarded_boat_idx {
            let (x, y, z) = crate::festivals::eval_lantern_boat_deck_mm(
                &self.festivals.lantern_boats[idx as usize],
            );
            (self.player.x_mm, self.player.elevation_mm, self.player.z_mm) = (x, y, z);
            self.player.vel_x_mm = 0;
            self.player.vel_z_mm = 0;
            self.player.vel_y_mm = 0;
        }
        // M72/M74: Step 21-Region Imperial Caravan/Barge/Fleet Network & live convoy ambush raiders!
        self.empire_transit.step_tick(self.weather.regime);
        for (_id, _reg, mc, comm, qty, is_exp) in self.empire_transit.drain_cargo_deliveries() {
            // Ingest physical convoy cargo into `supply_chain.venues` & `trade_supply`; keep
            // `ontology_supply` raw-stock strictly under Base-Stock `on_hand + on_order` control
            // (with live sector craft mirrored via `mirror_to_ontology_and_society`) for 0 bullwhip.
            self.supply_chain.ingest_convoy_delivery(
                mc,
                comm,
                qty,
                is_exp,
                Some(&mut self.trade_supply),
                None,
            );
        }
        let (raider_hit, raider_dmg) = self
            .empire_transit
            .step_ambush_tick(self.player.x_mm, self.player.z_mm);
        if raider_hit && raider_dmg > 0 {
            if intent.guard_held {
                self.grant_rage_bps(420);
                self.emit_audio(SimAudioKind::Deflect, 0.0, 0.85);
            } else {
                self.player.hp = (self.player.hp - raider_dmg).max(1);
                self.emit_damage_popup(
                    self.player.x_mm,
                    1_700,
                    self.player.z_mm,
                    raider_dmg,
                    DamagePopupKind::Normal,
                );
            }
        }
        let martial_rating =
            (self.player.max_hp as u32 / 8).saturating_add(u32::from(self.player.rage_bps) / 100);
        if let Some((cid, mode)) = intent.convoy_action {
            let out = self.empire_transit.execute_convoy_interaction(
                cid,
                mode,
                martial_rating,
                &mut self.rng,
            );
            if out.copper_delta > 0 {
                self.hero_build.copper_wen = self
                    .hero_build
                    .copper_wen
                    .saturating_add(out.copper_delta as u32);
                self.emit_audio(
                    if out.ambush_repelled {
                        SimAudioKind::Deflect
                    } else {
                        SimAudioKind::CoinClink
                    },
                    0.0,
                    0.90,
                );
            }
            if let Some((msg, rgb)) = out.log {
                self.push_log(msg, rgb);
            }
            if let Some(dest_reg) = out.boarded_dest {
                self.travel_to_region(dest_reg);
            }
        }
        let v_out = self.maritime_voyage.step_tick(
            self.weather.regime.maritime_tailwind_bps(),
            martial_rating,
            &mut self.rng,
        );
        if v_out.copper_delta > 0 {
            self.hero_build.copper_wen = self
                .hero_build
                .copper_wen
                .saturating_add(v_out.copper_delta as u32);
        }
        if v_out.completed {
            self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.92);
        } else if v_out.pirate_repelled {
            self.emit_audio(SimAudioKind::Deflect, 0.0, 0.88);
        }
        if let Some((v_msg, v_rgb)) = v_out.log {
            self.push_log(v_msg, v_rgb);
        }
        // M54: Step deterministic Sacred Mountain-Climbing Ordeal & Nature-Reverence Engine!
        let qi_ratio_bps = ((self.player.qi_x10.max(0) as u64 * 10_000)
            / self.player.max_qi_x10.max(1) as u64)
            .min(10_000) as u16;
        if let Some((msg, rgb, play_bell)) = self.mountain_ordeal.step_tick(
            self.tick,
            cur_region,
            self.player.x_mm,
            self.player.z_mm,
            self.player.elevation_mm,
            self.hero_build.pantry.meal_buff_ticks > 0,
            qi_ratio_bps,
        ) {
            self.push_log(msg, rgb);
            if play_bell {
                self.emit_audio(SimAudioKind::StarChartChime, 0.0, 0.88);
            }
        }
        self.mountain_ordeal.apply_weather_coupling(
            self.weather.regime.climb_grip_drain_mult_bps(),
            self.weather.regime.alpine_chill_mult_bps(),
            self.weather.regime == crate::weather::WeatherRegime::GoldenAfterglow,
        );
        if self.mountain_ordeal.at_rest_shrine && self.tick.is_multiple_of(15) {
            self.player.hp = (self.player.hp + 5).min(self.player.max_hp);
            self.player.qi_x10 = (self.player.qi_x10 + 24).min(self.player.max_qi_x10);
        } else if self.mountain_ordeal.reverence_awe_bps >= 5_000 && self.tick.is_multiple_of(30) {
            self.player.qi_x10 = (self.player.qi_x10 + 16).min(self.player.max_qi_x10);
        }
        // M57: Step Sacred Mountain Menpai Boss Sparring Trials (Huashan Sword-Saint & Emei Abbot)
        let has_m_tg = self.boss_telegraphs.iter().any(|t| {
            crate::mountain_trials::MountainBossKind::from_caster_id(t.caster_idx).is_some()
        });
        let wind_mag_bps = self
            .weather
            .wind_x_bps
            .unsigned_abs()
            .max(self.weather.wind_z_bps.unsigned_abs());
        let m_out = self.mountain_trials.step_tick(
            self.tick,
            self.player.x_mm,
            self.player.z_mm,
            self.player.elevation_mm,
            has_m_tg,
            wind_mag_bps,
        );
        if let Some((msg, rgb)) = m_out.log {
            self.push_log(msg, rgb);
        }
        if let Some(ord) = m_out.spawn_telegraph
            && self.boss_telegraphs.len() < MAX_BOSS_TELEGRAPHS
        {
            let tg_id = self.alloc_id();
            self.boss_telegraphs.push(SimBossTelegraph {
                id: tg_id,
                caster_idx: ord.caster_idx,
                shape: ord.shape,
                x_mm: ord.x_mm,
                z_mm: ord.z_mm,
                yaw_u16: ord.yaw_u16,
                radius_mm: ord.radius_mm,
                age_ticks: 0,
                windup_ticks: ord.windup_ticks,
                damage: ord.damage,
                enraged: ord.enraged,
                is_palace: ord.is_palace_frost,
                is_fortress: ord.is_fortress_gold,
                title_zh: ord.title_zh,
            });
            self.boss_telegraphs_fired = self.boss_telegraphs_fired.wrapping_add(1);
            self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.80);
        }
        // --- M80 Tiered Wuxia Legends Boss Gauntlet & Sekiro/Wukong ACT Step ---
        let (l_out, l_counter) = self.wuxia_gauntlet.step_tick(
            self.player.x_mm,
            self.player.z_mm,
            self.player.elevation_mm,
            intent.guard_held,
            intent.dash_pressed,
            intent.jump_pressed,
            &mut self.rng,
        );
        if let Some((msg, rgb)) = l_out.log_msg {
            self.push_log(msg, rgb);
        }
        if let Some((tag, cx, cy, cz)) = l_counter {
            self.hitstop_ticks = self.hitstop_ticks.max(4);
            self.screen_shake_bps = self.screen_shake_bps.max(5_200);
            self.boss_telegraphs_deflected = self.boss_telegraphs_deflected.saturating_add(1);
            if tag == "聚形散气" {
                self.emit_audio(SimAudioKind::ShadowCloneSnap, 0.0, 0.96);
                self.emit_vfx(
                    SimVfxKind::ShadowCloneDecoy,
                    self.player.x_mm,
                    self.player.elevation_mm + 950,
                    self.player.z_mm,
                    self.player.yaw_u16,
                    3_400,
                    2,
                    true,
                    [1.0, 0.84, 0.28],
                    [5.6, 4.0, 0.9],
                );
            } else {
                self.emit_audio(SimAudioKind::Deflect, 0.0, 0.98);
                self.emit_vfx(
                    SimVfxKind::SeeThroughCounterFlash,
                    cx,
                    cy + 1_150,
                    cz,
                    self.player.yaw_u16,
                    3_600,
                    2,
                    true,
                    [1.0, 0.36, 0.16],
                    [6.4, 2.2, 0.7],
                );
            }
        }
        if let Some((shape, tx, tz, tyaw, trad, twindup, tdmg, tenr, ttitle)) =
            l_out.spawn_telegraph
            && self.boss_telegraphs.len() < MAX_BOSS_TELEGRAPHS
            && let Some((caster_idx, is_palace, is_fortress)) =
                self.wuxia_gauntlet.active_boss().map(|lb| {
                    (
                        lb.kind.caster_id(),
                        lb.kind.tier() >= 4,
                        lb.kind.tier() >= 5,
                    )
                })
        {
            let tg_id = self.alloc_id();
            self.boss_telegraphs.push(SimBossTelegraph {
                id: tg_id,
                caster_idx,
                shape,
                x_mm: tx,
                z_mm: tz,
                yaw_u16: tyaw,
                radius_mm: trad,
                age_ticks: 0,
                windup_ticks: twindup,
                damage: tdmg,
                enraged: tenr,
                is_palace,
                is_fortress,
                title_zh: ttitle,
            });
            self.boss_telegraphs_fired = self.boss_telegraphs_fired.wrapping_add(1);
        }
        if let Some((_per, wx, wy, wz, _title)) = l_out.perilous_warned {
            self.emit_audio(SimAudioKind::PerilousWarningGong, 0.0, 0.98);
            self.emit_vfx(
                SimVfxKind::PerilousWarningSeal,
                wx,
                wy,
                wz,
                0,
                2_600,
                2,
                true,
                [1.0, 0.16, 0.14],
                [7.2, 1.1, 0.8],
            );
        }
        if let Some((sx, sy, sz)) = l_out.sanfen_sphere_burst {
            self.emit_audio(SimAudioKind::UltimateRelease, 0.0, 1.0);
            self.screen_shake_bps = self.screen_shake_bps.max(8_800);
            self.emit_vfx(
                SimVfxKind::SanfenTriElementSphere,
                sx,
                sy,
                sz,
                0,
                7_400,
                2,
                true,
                [0.98, 0.74, 0.24],
                [5.8, 4.2, 1.4],
            );
        }
        if let Some((sx, sz, rad, dmg, per, _title)) = l_out.strike_resolved {
            // M81: Boss shockwaves also shatter nearby destructible arena stone pillars & iron braziers!
            let boss_cov = self
                .squads_lairs
                .apply_area_strike(sx, sz, rad, dmg, true, false, false);
            for (ckind, cx, cy, cz) in boss_cov.cover_props_broken {
                let pmat = match ckind {
                    crate::enemy_squads_lairs::LairCoverKind::DragonStonePillar => {
                        PropMaterial::Ceramic
                    }
                    crate::enemy_squads_lairs::LairCoverKind::IronWarBrazier => {
                        PropMaterial::IronBrazier
                    }
                };
                self.emit_audio(SimAudioKind::PropBreak(pmat), 0.0, 0.96);
                self.spawn_debris(cx, cy, cz, pmat, 14, 0, false);
                self.emit_vfx(
                    SimVfxKind::PropShatterPuff,
                    cx,
                    cy,
                    cz,
                    0,
                    3_200,
                    2,
                    true,
                    [1.0, 0.62, 0.20],
                    [5.2, 2.8, 0.7],
                );
            }
            let ddx = i64::from(self.player.x_mm - sx);
            let ddz = i64::from(self.player.z_mm - sz);
            if ddx * ddx + ddz * ddz <= i64::from(rad) * i64::from(rad) {
                let (taken, did_deflect, poise_broke) =
                    self.wuxia_gauntlet.resolve_boss_strike_on_player(
                        dmg,
                        per,
                        intent.guard_held,
                        self.player.dash_ticks > 0 || intent.dash_pressed,
                        self.player.ultimate_iframe_ticks > 0,
                    );
                if did_deflect {
                    self.hitstop_ticks = self.hitstop_ticks.max(4);
                    self.boss_telegraphs_deflected =
                        self.boss_telegraphs_deflected.saturating_add(1);
                    self.grant_rage_bps(650);
                    self.emit_audio(SimAudioKind::Deflect, 0.0, 1.0);
                    self.emit_vfx(
                        SimVfxKind::DeflectRing,
                        self.player.x_mm,
                        self.player.elevation_mm + 1_150,
                        self.player.z_mm,
                        self.player.yaw_u16,
                        2_800,
                        2,
                        true,
                        [1.0, 0.88, 0.34],
                        [6.8, 5.2, 1.2],
                    );
                    if poise_broke {
                        self.push_log(
                            "【连弹破防】架势彻底崩解！趁势施展【绝杀处决】！",
                            [1.0, 0.86, 0.28],
                        );
                    }
                } else if taken > 0 {
                    self.player.hp = (self.player.hp - taken).max(1);
                    self.player.hit_flash = 10;
                    self.emit_audio(SimAudioKind::HitImpact, 0.0, 0.90);
                    self.emit_damage_popup(
                        self.player.x_mm,
                        self.player.elevation_mm + 1_900,
                        self.player.z_mm,
                        taken,
                        DamagePopupKind::Normal,
                    );
                }
            }
        }
        // --- M81 Seamless Open-World Boss Lairs & Tiered Enemy Squad AI ---
        let sq_out = self.squads_lairs.step_tick(
            self.player.x_mm,
            self.player.z_mm,
            self.player.elevation_mm,
            intent.dash_pressed,
            &mut self.rng,
        );
        if let Some(awakened) = sq_out.awakened_lair {
            self.lair_vanguard_boss_triggered_mask &= !(1u8 << (awakened as u8));
        }
        if let Some((msg, rgb)) = sq_out.log_msg {
            self.push_log(msg, rgb);
        }
        for (arch, vx, vy, vz) in sq_out.tactical_vfx {
            if matches!(
                arch,
                crate::enemy_squads_lairs::EnemySquadArchetype::SunflowerAssassin
            ) {
                self.emit_audio(SimAudioKind::ShadowCloneSnap, 0.0, 0.78);
                self.emit_vfx(
                    SimVfxKind::ShadowCloneDecoy,
                    vx,
                    vy,
                    vz,
                    0,
                    2_200,
                    1,
                    false,
                    arch.accent_rgb(),
                    [4.2, 1.1, 1.4],
                );
            } else {
                self.emit_vfx(
                    SimVfxKind::FrostSpikeFan,
                    vx,
                    vy,
                    vz,
                    0,
                    3_400,
                    1,
                    false,
                    arch.accent_rgb(),
                    [1.8, 3.8, 5.2],
                );
            }
        }
        for (sdmg, sper, _sx, _sy, _sz, _arch) in sq_out.enemy_strikes {
            let (taken, did_deflect, _) = self.wuxia_gauntlet.resolve_boss_strike_on_player(
                sdmg,
                sper,
                intent.guard_held,
                self.player.dash_ticks > 0 || intent.dash_pressed,
                self.player.ultimate_iframe_ticks > 0,
            );
            if did_deflect {
                self.hitstop_ticks = self.hitstop_ticks.max(3);
                self.emit_audio(SimAudioKind::Deflect, 0.0, 0.92);
                self.emit_vfx(
                    SimVfxKind::DeflectRing,
                    self.player.x_mm,
                    self.player.elevation_mm + 1_100,
                    self.player.z_mm,
                    self.player.yaw_u16,
                    2_200,
                    1,
                    true,
                    [1.0, 0.86, 0.32],
                    [5.4, 4.2, 0.9],
                );
            } else if taken > 0 {
                self.player.hp = (self.player.hp - taken).max(1);
                self.player.hit_flash = 8;
                self.emit_audio(SimAudioKind::HitImpact, 0.0, 0.82);
            }
        }
        self.maybe_auto_awaken_legend_boss_on_vanguard_clear();

        // --- Lingering world-space martial formations (`dc`-persistent fields & ultimates) ---
        self.step_skill_fields();
        self.step_keg_blasts();

        // --- Projectiles ---
        self.step_projectiles();

        // --- Tier 0 / Tier 1 / Tier 2 100k Agent Simulation ---
        let tk = Instant::now();
        if self.combat_physics_v2_enabled {
            self.update_v2_witness_clash_beacon(&intent);
        }
        self.step_tier0_agents((prev_x_mm, prev_z_mm), approach_velocity);
        self.service_step(order);
        self.agents.step_district(self.tick, Some(&self.scene));
        self.agents.step_tier2_events(self.tick);
        self.last_energy_checksum = sum_kinetic_energy(
            &self.agents.vel_x_mm[..self.agents.tier0_count],
            &self.agents.vel_z_mm[..self.agents.tier0_count],
        );
        self.last_kernel_us = tk.elapsed().as_micros() as u32;

        // --- Fracture Debris Physics ---
        self.step_debris();

        // Deterministic living-world macro rumor broadcast (23-circuit Song telegraph feed)
        if self.tick.is_multiple_of(260) {
            let slot = ((self.tick / 260) as usize) % MACRO_RUMORS.len();
            let (line, rgb) = MACRO_RUMORS[slot];
            self.current_rumor_zh = line;
            self.push_journal(line, rgb);
        }

        // Wave `U2`: Authoritative pure-integer Layer-A melee AVBD, lazy 192-prop destructibles,
        // and pure-integer 3D spatial combat acoustics (frozen cleanly during `hitstop_ticks > 0`!).
        if self.combat_physics_v2_enabled {
            self.step_combat_physics_v2_tick(&intent);
        }

        self.last_step_us = t0.elapsed().as_micros() as u32;
    }

    /// Returns the live Tier-0 guardian boss index sealing an imperial stronghold chest, if any.
    pub fn chest_guardian_boss(&self, chest_idx: usize) -> Option<usize> {
        let ch = self.scene.chests.get(chest_idx)?;
        if !ch.is_imperial {
            return None;
        }
        let is_fortress = (46_000..=80_000).contains(&ch.x_mm) && ch.z_mm < -42_000;
        let is_palace = (-80_000..=-44_000).contains(&ch.x_mm) && ch.z_mm < -42_000;
        let is_citadel = ch.x_mm < -100_000 && ch.z_mm < -125_000;
        if !is_fortress && !is_palace && !is_citadel {
            return None;
        }
        for (&idx_u32, detail) in &self.agents.cold {
            if !detail.is_boss {
                continue;
            }
            let i = idx_u32 as usize;
            if i >= self.agents.tier0_count || self.agents.ai_state[i] == AI_DEAD {
                continue;
            }
            let hx = self.agents.home_x_mm[i];
            let hz = self.agents.home_z_mm[i];
            if (is_fortress && (46_000..=80_000).contains(&hx) && hz < -42_000)
                || (is_palace && (-80_000..=-44_000).contains(&hx) && hz < -42_000)
                || (is_citadel && hx < -100_000 && hz < -125_000)
            {
                return Some(i);
            }
        }
        None
    }

    /// True while an imperial stronghold chest is locked by a living guardian raid boss's seal ward.
    pub fn is_chest_vault_sealed(&self, chest_idx: usize) -> bool {
        self.chest_guardian_boss(chest_idx).is_some()
    }

    /// True once both Heifeng Labyrinth mechanical levers have been pulled (`2/2`).
    #[inline]
    pub const fn maze_gates_unlocked(&self) -> bool {
        (self.maze_levers_pulled & 0b11) == 0b11
    }

    /// True once Windcliff Citadel's one-way gatehouse winch (`瓮城绞盘掣`) or 1F Keep plate is triggered.
    #[inline]
    pub const fn citadel_gate_unlocked(&self) -> bool {
        (self.maze_levers_pulled & 0b100) != 0 || (self.pressure_plates_active & 0b01) != 0
    }

    /// True once Peak Castle West Vault (`凌霄宝殿西库`) portcullis is unsealed via East Lever or Throne Plate.
    #[inline]
    pub const fn peak_vault_unlocked(&self) -> bool {
        (self.maze_levers_pulled & 0b1000) != 0 || (self.pressure_plates_active & 0b10) != 0
    }

    /// Per-gate bitmask (`bit i == 1` means `MazeGateDef id=i` is unlocked/raised).
    #[inline]
    pub const fn unlocked_gate_mask(&self) -> u8 {
        let mut mask = 0u8;
        if self.maze_gates_unlocked() {
            mask |= 0b0011;
        }
        if self.citadel_gate_unlocked() {
            mask |= 0b0100;
        }
        if self.peak_vault_unlocked() {
            mask |= 0b1000;
        }
        mask
    }

    /// Name of a multi-clue Song investigation case (`0` or `1`).
    #[inline]
    pub const fn case_name_zh(case_id: u8) -> &'static str {
        match case_id {
            0 => "清河漕运奇案",
            _ => "昭陵秘钥考据",
        }
    }

    /// Number of discovered clues (`0..=3`) belonging to `case_id`.
    pub fn case_clues_count(&self, case_id: u8) -> u32 {
        self.scene
            .clue_nodes
            .iter()
            .filter(|c| {
                c.case_id == case_id && (self.hero_build.pantry.clues_found & (1u8 << c.id)) != 0
            })
            .count() as u32
    }

    fn lake_boat_available(&self) -> bool {
        use jianghu_world::linan;
        let p = &self.player;
        self.active_region == WorldRegionId::LinanWestLake
            && !self.active_tomb.active_inside
            && (self.festivals.west_pier.engaged()
                || (p.mounted_horse_idx.is_none()
                    && p.action_ticks == 0
                    && p.dash_ticks == 0
                    && p.vel_y_mm == 0
                    && p.elevation_mm == linan::PIER.top
                    && linan::BOARDING.contains(p.x_mm, p.z_mm)))
    }

    fn pull_lever(&mut self, i: usize) {
        let lv = self.scene.maze_levers[i];
        self.maze_levers_pulled |= 1u8 << lv.id;
        self.player.interact_anim_ticks = 22;
        self.emit_audio(SimAudioKind::GateSwitch, 0.0, 0.92);
        self.emit_vfx(
            SimVfxKind::CancelFlash,
            lv.x_mm,
            lv.y_mm + 950,
            lv.z_mm,
            self.player.yaw_u16,
            1_800,
            2,
            true,
            [0.28, 0.94, 0.78],
            [1.2, 4.8, 3.8],
        );
        if lv.id == 2 {
            self.screen_shake_bps = self.screen_shake_bps.max(5_800);
            self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.92);
            self.push_log(
                format!(
                    "【雄关捷径已启】拉动「{}」· 听风玄铁正门升起，西城连弩机同步停转！",
                    lv.label_zh
                ),
                [0.98, 0.84, 0.36],
            );
            return;
        }
        if lv.id == 3 {
            self.screen_shake_bps = self.screen_shake_bps.max(5_600);
            self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.94);
            self.push_log(
                format!(
                    "【东崖破机】扳动「{}」· 东崖烈焰机息火，凌霄秘宝库玄铁闸门升起！",
                    lv.label_zh
                ),
                [0.34, 0.96, 0.78],
            );
            return;
        }
        let pulled = (self.maze_levers_pulled & 0b11).count_ones();
        self.screen_shake_bps = self
            .screen_shake_bps
            .max(if pulled >= 2 { 5_200 } else { 2_800 });
        if pulled >= 2 {
            self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.85);
            self.push_log(
                format!(
                    "【机关破阵】{} 已启（2/2），绝壁金库玄铁闸门轰然升起！",
                    lv.label_zh
                ),
                [0.34, 0.96, 0.78],
            );
        } else {
            self.push_log(
                format!(
                    "【机关掣动】{} 已扳动（{pulled}/2），尚余一处暗掣",
                    lv.label_zh
                ),
                [0.96, 0.82, 0.42],
            );
        }
    }

    /// M29/M30 Interactive fortress warning bells (`镇关古钟`) & frontier signal beacons (`烽火狼烟台`).
    pub fn try_trigger_nearby_beacon(&mut self, ox: i32, oz: i32, radius_mm: i32) -> bool {
        let Some(i) = self.beacon_in_reach((ox, oz), radius_mm) else {
            return false;
        };
        self.light_beacon(i);
        true
    }

    fn light_beacon(&mut self, i: usize) {
        let b = self.scene.signal_beacons[i];
        self.signal_beacons_lit |= 1u8 << (b.id & 7);
        self.player.interact_anim_ticks = 26;
        self.screen_shake_bps = self.screen_shake_bps.max(5_200);
        self.emit_audio(SimAudioKind::RitualBell, 0.0, 1.0);
        if b.is_bell {
            self.emit_vfx(
                SimVfxKind::QiEmpowerDome,
                b.x_mm,
                b.y_mm + 1_300,
                b.z_mm,
                self.player.yaw_u16,
                6_200,
                3,
                true,
                [1.0, 0.84, 0.34],
                [5.5, 4.2, 1.2],
            );
            let _ = self.apply_area_effect(
                b.x_mm,
                b.z_mm,
                self.player.yaw_u16,
                self.arc_radius(7_500),
                32_767,
                42,
                3_600,
                90,
                0,
                0,
                false,
                ElemAxis::Xuan,
            );
            self.push_log(
                format!(
                    "【洪钟震关】敲响「{}」· 音波滚荡山谷，近敌尽皆震慑失衡！",
                    b.label_zh
                ),
                [1.0, 0.86, 0.38],
            );
        } else {
            self.emit_vfx(
                SimVfxKind::ChestLootBurst,
                b.x_mm,
                b.y_mm + 1_800,
                b.z_mm,
                0,
                4_200,
                3,
                true,
                [1.0, 0.48, 0.14],
                [6.2, 2.4, 0.6],
            );
            self.push_log(
                format!(
                    "【烽火狼烟】点燃「{}」· 赤烟冲霄百里，河东雄关群寨尽望！",
                    b.label_zh
                ),
                [1.0, 0.56, 0.20],
            );
        }
    }

    /// M29/M30 Deterministic per-tick fortress mechanisms: counterweight pressure plates & cyclical wall turrets.
    fn step_fortress_mechanisms(&mut self) {
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let pr2 = 1_450i64 * 1_450i64;
        for pi in 0..self.scene.pressure_plates.len() {
            let pl = self.scene.pressure_plates[pi];
            let bit = 1u8 << (pl.id & 7);
            if (self.pressure_plates_active & bit) != 0 {
                continue;
            }
            if pl.floor_level != self.player.floor_level
                || (self.player.elevation_mm - pl.y_mm).abs() > 1_200
            {
                continue;
            }
            let dx = i64::from(pl.x_mm - px);
            let dz = i64::from(pl.z_mm - pz);
            if dx * dx + dz * dz <= pr2 {
                self.pressure_plates_active |= bit;
                self.screen_shake_bps = self.screen_shake_bps.max(4_400);
                self.emit_audio(SimAudioKind::GateSwitch, 0.0, 0.92);
                self.emit_vfx(
                    SimVfxKind::CancelFlash,
                    pl.x_mm,
                    pl.y_mm + 350,
                    pl.z_mm,
                    0,
                    1_900,
                    2,
                    false,
                    [0.32, 0.94, 0.72],
                    [1.6, 4.8, 3.4],
                );
                self.push_log(
                    format!(
                        "【踏石机关】触发「{}」· 远处玄铁重闸轰然开启！",
                        pl.label_zh
                    ),
                    [0.36, 0.94, 0.74],
                );
            }
        }
        if self.active_region == WorldRegionId::WindcliffCitadel {
            for ti in 0..self.scene.wall_turrets.len() {
                let tur = self.scene.wall_turrets[ti];
                if (self.maze_levers_pulled & (1u8 << (tur.disable_lever_id & 7))) != 0 {
                    continue;
                }
                let period = u64::from(tur.period_ticks.max(30));
                if self.tick > 0 && self.tick.is_multiple_of(period) {
                    let yaw = if tur.dir_x > 0 {
                        0u16
                    } else if tur.dir_x < 0 {
                        32_768
                    } else if tur.dir_z > 0 {
                        16_384
                    } else {
                        49_152
                    };
                    self.emit_vfx(
                        SimVfxKind::MeridianPierceCone,
                        tur.x_mm + i32::from(tur.dir_x) * 1_600,
                        tur.y_mm,
                        tur.z_mm + i32::from(tur.dir_z) * 1_600,
                        yaw,
                        tur.range_mm / 2,
                        2,
                        false,
                        [1.0, 0.44, 0.14],
                        [5.6, 2.0, 0.4],
                    );
                }
            }
        }
    }

    fn inspect_clue(&mut self, i: usize) {
        let clue = self.scene.clue_nodes[i];
        self.hero_build.pantry.clues_found |= 1u8 << clue.id;
        self.player.interact_anim_ticks = 22;
        let found_in_case = self.case_clues_count(clue.case_id);
        let case_zh = Self::case_name_zh(clue.case_id);
        self.emit_audio(SimAudioKind::ClueInspect, 0.0, 0.88);
        self.emit_vfx(
            SimVfxKind::ChargeStageGlint,
            clue.x_mm,
            clue.y_mm + 650,
            clue.z_mm,
            self.player.yaw_u16,
            1_650,
            2,
            false,
            [0.98, 0.84, 0.38],
            [4.5, 3.6, 1.1],
        );
        self.push_log(
            format!(
                "【勘察证物】{}（{case_zh} {found_in_case}/3）· {}",
                clue.title_zh, clue.summary_zh
            ),
            [0.96, 0.86, 0.46],
        );
        let case_bit = 1u8 << clue.case_id;
        if found_in_case >= 3 && (self.hero_build.pantry.cases_solved & case_bit) == 0 {
            let (solved_zh, bounty, relic_zh) =
                self.hero_build.grant_investigation_reward(clue.case_id);
            self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.95);
            self.emit_vfx(
                SimVfxKind::ChestLootBurst,
                self.player.x_mm,
                self.player.elevation_mm + 950,
                self.player.z_mm,
                self.player.yaw_u16,
                2_400,
                2,
                true,
                [1.0, 0.84, 0.30],
                [5.4, 4.1, 1.0],
            );
            self.push_log(
                format!("【悬案告破】{solved_zh} 真相大白！赏 {bounty}文 · 传世【{relic_zh}】"),
                [1.0, 0.86, 0.34],
            );
        }
    }

    fn gather(&mut self, idx: usize) {
        let nd = self.scene.resource_nodes[idx];
        let mat = MaterialKind::from_u8(nd.material_u8);
        self.node_harvested[idx] = true;
        self.player.interact_anim_ticks = 22;
        let qty = if self.rng.stream(RngStreamId::Loot).chance_bps(3_500) {
            2
        } else {
            1
        };
        self.hero_build.pantry.add(mat, qty);
        self.emit_audio(SimAudioKind::HerbGather, 0.0, 0.80);
        let c = mat.color_rgb();
        self.emit_vfx(
            SimVfxKind::ChargeStageGlint,
            nd.x_mm,
            nd.y_mm + 460,
            nd.z_mm,
            self.player.yaw_u16,
            1_350,
            1,
            false,
            c,
            [c[0] * 3.8, c[1] * 3.8, c[2] * 3.8],
        );
        self.push_log(
            format!(
                "【采集{}】{} ×{qty}（行囊共 {}）",
                mat.category_zh(),
                mat.label_zh(),
                self.hero_build.pantry.counts[mat as usize]
            ),
            c,
        );
    }

    fn lake_walkers(&self) -> crate::life_sim::lake_walkers::Walkers {
        if self.active_region == WorldRegionId::LinanWestLake {
            crate::life_sim::lake_walkers::Walkers::residents(&self.life_sim.regional_citizens)
        } else {
            Default::default()
        }
    }

    fn constrain_lake_motion(&mut self, x: i32, z: i32) {
        use jianghu_world::linan;
        if !linan::SITE.contains(x, z)
            || self.festivals.west_pier.engaged()
            || self.festivals.boat_ride.boarded_boat_idx.is_some()
        {
            return;
        }
        let end = (self.player.x_mm, self.player.z_mm);
        let mut visitors = self.lake_walkers();
        visitors.reserve(&self.companion_squad, true);
        let p = visitors.step((x, z), end, PLAYER_RADIUS_MM);
        if p.0 != end.0 {
            self.player.vel_x_mm = 0;
        }
        if p.1 != end.1 {
            self.player.vel_z_mm = 0;
        }
        (self.player.x_mm, self.player.z_mm) = p;
    }

    /// M15 Cooking & Herbal Alchemy Hearth: consumes deterministic ingredients, heals vitals & grants buff.
    pub fn cook_recipe(&mut self, recipe: RecipeId) -> bool {
        if !self.hero_build.pantry.consume_for_recipe(recipe) {
            return false;
        }
        self.recompute_hero_stats();
        self.player.interact_anim_ticks = 20;
        self.player.hp = (self.player.hp + 260).min(self.player.max_hp);
        self.player.qi_x10 = (self.player.qi_x10 + 700).min(self.player.max_qi_x10);
        self.emit_audio(SimAudioKind::CookSizzle, 0.0, 0.85);
        self.emit_vfx(
            SimVfxKind::QiEmpowerDome,
            self.player.x_mm,
            self.player.elevation_mm + 450,
            self.player.z_mm,
            self.player.yaw_u16,
            1_850,
            1,
            false,
            [0.98, 0.78, 0.34],
            [4.2, 2.8, 0.7],
        );
        self.push_log(
            format!(
                "【炊烟烹饪】{} 成菜！获【{}】",
                recipe.name_zh(),
                recipe.buff_label_zh()
            ),
            [0.98, 0.82, 0.42],
        );
        true
    }

    /// M15 Inn Lodging: pays `60 文` (conserved into `SectorTreasuries` `Kitchen` + 2% `商税`),
    /// advances solar calendar to dawn, restores vitals & `player_needs` (without magic hygiene!),
    /// grants `安枕养神` buff, respawns wild gather nodes & refreshes regional market prices.
    pub fn rest_at_inn(&mut self) -> bool {
        if !self.supply_chain.treasuries.collect_revenue(
            &mut self.hero_build.copper_wen,
            crate::supply_chain::SectorKind::Kitchen,
            interaction::LODGING,
            200,
        ) {
            return false;
        }
        self.player_needs
            .sync_from_travel_survival(&self.open_road.survival);
        self.player_needs.fatigue_bps = self.player_needs.fatigue_bps.saturating_sub(2_600);
        self.player_needs.stress_bps = self.player_needs.stress_bps.saturating_sub(800);
        self.player_needs
            .mirror_to_travel_survival(&mut self.open_road.survival);
        self.hero_build.pantry.lodging_nights =
            self.hero_build.pantry.lodging_nights.saturating_add(1);
        self.hero_build.pantry.rest_buff_ticks = 4_800;
        self.recompute_hero_stats();
        self.player.hp = self.player.max_hp;
        self.player.qi_x10 = self.player.max_qi_x10;
        self.day_count = self.day_count.saturating_add(1);
        self.solar_hour_bps = 650; // Crisp morning dawn (`晨曦 · 卯时`)
        for harvested in &mut self.node_harvested {
            *harvested = false;
        }
        self.daily_market_flux_bps =
            (self.rng.stream(RngStreamId::World).next_u32() % 1_600) as u16;
        self.emit_audio(SimAudioKind::InnRestChime, 0.0, 0.82);
        self.emit_vfx(
            SimVfxKind::CancelFlash,
            self.player.x_mm,
            self.player.elevation_mm + 600,
            self.player.z_mm,
            self.player.yaw_u16,
            2_100,
            1,
            false,
            [0.98, 0.86, 0.52],
            [3.6, 2.8, 1.1],
        );
        self.push_log(
            format!(
                "【客栈投宿】第{}日晨曦 · 宿资{}文 · 获【安枕养神】 · 山野物产重萌",
                self.day_count,
                interaction::LODGING
            ),
            [0.96, 0.86, 0.56],
        );
        true
    }

    /// Wave-8 (`PARITY-3`): Executes any unified [`crate::character_kernel::CivicActionKind`]
    /// for the Protagonist through the EXACT same `execute_civic_action` transaction executor,
    /// stock ledgers, privacy-stall occupancy, and conserved `SectorTreasuries` as NPCs.
    pub fn execute_player_civic_action(
        &mut self,
        action: crate::character_kernel::CivicActionKind,
        venue_id: Option<crate::supply_chain::SupplyVenueId>,
        dish_id: u8,
    ) -> crate::character_kernel::CivicActionOutcome {
        use crate::character_kernel::{
            CivicActionKind, CivicActionStatus, CivicActorMut, execute_civic_action,
        };
        // Pull any recent travel-survival changes into `player_needs` before mutating.
        self.player_needs
            .sync_from_travel_survival(&self.open_road.survival);
        let outcome = execute_civic_action(
            action,
            CivicActorMut {
                needs: &mut self.player_needs,
                purse_wen: &mut self.hero_build.copper_wen,
                reserved_latrine_stall: &mut self.player_reserved_latrine_stall,
                is_protagonist: true,
            },
            venue_id,
            &mut self.supply_chain,
            &mut self.gastronomy,
            dish_id,
        );
        if outcome.succeeded() {
            // Remit Song 2% commercial tax on `EatMeal` identically to `life_sim.rs`.
            if action == CivicActionKind::EatMeal && outcome.copper_paid_wen > 0 {
                let tax = crate::life_sim::food_tax(outcome.copper_paid_wen)
                    .min(self.gastronomy.guild_kitchen_copper);
                self.gastronomy.guild_kitchen_copper -= tax;
                self.life_sim.yamen_tax_treasury_wen =
                    self.life_sim.yamen_tax_treasury_wen.saturating_add(tax);
                self.life_sim.total_meals_bought_live =
                    self.life_sim.total_meals_bought_live.saturating_add(1);
                self.life_sim.total_copper_spent_on_food = self
                    .life_sim
                    .total_copper_spent_on_food
                    .saturating_add(u64::from(outcome.copper_paid_wen));
            }
            // Mirror `player_needs` relief back into `open_road.survival` bidirectionally.
            self.player_needs
                .mirror_to_travel_survival(&mut self.open_road.survival);
            // Wave-10 (`M118`): Emit unified per-SKU interaction FX event for Protagonist (`PARITY-3`)!
            let (sku_id, commodity, dish_out, profile) = crate::sku_fx::resolve_civic_sku_fx(
                action,
                Some(&outcome),
                outcome.commodity_used,
                outcome
                    .dish_served
                    .or(if action == CivicActionKind::EatMeal {
                        Some(dish_id)
                    } else {
                        None
                    }),
            );
            self.sku_fx_ring.push(crate::sku_fx::SkuInteractionFxEvent {
                seq: 0,
                tick: self.tick as u32,
                actor_kind: crate::sku_fx::SkuFxActorKind::Protagonist,
                actor_agent_idx: None,
                region: self.active_region,
                x_mm: self.player.x_mm,
                y_mm: self.player.elevation_mm,
                z_mm: self.player.z_mm,
                yaw_u16: self.player.yaw_u16,
                floor_level: self.player.floor_level,
                action,
                ontology_sku_id: sku_id,
                commodity,
                dish_id: dish_out,
                profile,
            });
            self.player.interact_anim_ticks = profile.duration_ticks.clamp(22, 60) as u8;
            match action {
                CivicActionKind::BatheInTub
                | CivicActionKind::WatchPerformance
                | CivicActionKind::BuyApparel
                | CivicActionKind::ClinicTreatment
                | CivicActionKind::EatMeal
                | CivicActionKind::TradeAtCounter
                | CivicActionKind::OfferIncense
                | CivicActionKind::BuyHouseholdSku => {
                    self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.78);
                }
                CivicActionKind::SleepOnBed => {
                    self.hero_build.pantry.lodging_nights =
                        self.hero_build.pantry.lodging_nights.saturating_add(1);
                    self.hero_build.pantry.rest_buff_ticks =
                        self.hero_build.pantry.rest_buff_ticks.max(3_600);
                    self.recompute_hero_stats();
                    self.player.hp = self.player.max_hp;
                    self.player.qi_x10 = self.player.max_qi_x10;
                    self.emit_audio(SimAudioKind::InnRestChime, 0.0, 0.78);
                }
                _ => {
                    self.emit_audio(SimAudioKind::SocialChime, 0.0, 0.72);
                }
            }
            let detail = if outcome.copper_paid_wen > 0 {
                format!(
                    "【{}】{}（-{}文 · 囊余 {}文）",
                    action.label_zh(),
                    outcome.summary_zh,
                    outcome.copper_paid_wen,
                    self.hero_build.copper_wen
                )
            } else if outcome.copper_earned_wen > 0 {
                format!(
                    "【{}】{}（+{}文 · 囊余 {}文）",
                    action.label_zh(),
                    outcome.summary_zh,
                    outcome.copper_earned_wen,
                    self.hero_build.copper_wen
                )
            } else {
                format!("【{}】{}", action.label_zh(), outcome.summary_zh)
            };
            self.push_log(detail, [0.84, 0.92, 0.72]);
        } else {
            let reason = match outcome.status {
                CivicActionStatus::InsufficientCopper { required_wen } => format!(
                    "【{}】{}（需{}文，还差{}文）",
                    action.label_zh(),
                    outcome.summary_zh,
                    required_wen,
                    required_wen.saturating_sub(self.hero_build.copper_wen)
                ),
                _ => format!("【{}】{}", action.label_zh(), outcome.summary_zh),
            };
            self.push_log(reason, [0.98, 0.64, 0.36]);
        }
        outcome
    }

    /// Wave-8 (`PARITY-2`) / Wave-11 (`V6`): Unified oiled-paper umbrella gate for the Protagonist
    /// driven strictly by active precipitation (`precip_bps >= 1_500`, NEVER slow-drying wetness!).
    #[inline]
    pub fn player_should_hold_umbrella(&self) -> bool {
        let active_goal = match self.player.active_activity {
            ActivityKind::Sleep => Some(crate::life_sim::LiveActivityGoal::SleepingIndoors),
            _ => None,
        };
        crate::character_kernel::CharacterWeatherGear::should_hold_umbrella(
            self.player.is_indoors,
            self.active_tomb.active_inside || self.outer_bosses_crypts.active_crypt_idx.is_some(),
            self.player.mounted_horse_idx.is_some(),
            self.weather.precip_bps,
            active_goal,
        )
    }

    /// Wave-8 (`PARITY-2`) / Wave-11 (`V6`): Unified oiled-paper umbrella gate for any Tier-0 NPC.
    #[inline]
    pub fn agent_should_hold_umbrella(&self, idx: usize) -> bool {
        if idx >= self.agents.tier0_count {
            return false;
        }
        let goal = self
            .life_sim
            .resident_for_agent(idx)
            .map(|r| r.goal)
            .or_else(|| Some(self.agents.agent_activity_goal(idx)));
        crate::character_kernel::CharacterWeatherGear::should_hold_umbrella(
            self.agents.agent_is_indoors(idx),
            false,
            false,
            self.weather.precip_bps,
            goal,
        )
    }

    /// Wave-8 (`PARITY-2`) / Wave-11 (`V6`): Unified oiled-paper umbrella gate for Companions (`0..3`).
    #[inline]
    pub fn companion_should_hold_umbrella(&self, idx: usize) -> bool {
        let Some(m) = self.companion_squad.members.get(idx) else {
            return false;
        };
        crate::character_kernel::CharacterWeatherGear::should_hold_umbrella(
            m.is_indoors,
            self.active_tomb.active_inside || self.outer_bosses_crypts.active_crypt_idx.is_some(),
            false,
            self.weather.precip_bps,
            None,
        )
    }

    /// Wave-8 (`PARITY-2`) / Wave-11 (`V6`): Unified oiled-paper umbrella gate for 132 Outer Citizens.
    #[inline]
    pub fn outer_citizen_should_hold_umbrella(&self, idx: usize) -> bool {
        let Some(c) = self.life_sim.regional_citizens.get(idx) else {
            return false;
        };
        crate::character_kernel::CharacterWeatherGear::should_hold_umbrella(
            c.is_indoors,
            false,
            false,
            self.weather.precip_bps,
            Some(c.goal),
        )
    }

    /// M15 Regional Market Economy: sells 1 unit of `kind` at the local region's arbitrage rate.
    pub fn sell_material_at_market(&mut self, kind: MaterialKind) -> Option<u32> {
        let reg = self.active_region;
        let price = self
            .hero_build
            .sell_material(kind, reg as u8, self.daily_market_flux_bps)?;
        self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.78);
        self.push_log(
            format!(
                "【{}市集】售出 {} → +{}文（囊余 {}文）",
                reg.name_zh(),
                kind.label_zh(),
                price,
                self.hero_build.copper_wen
            ),
            [0.96, 0.84, 0.36],
        );
        Some(price)
    }

    /// M15 Ore-Enhanced Master Forging: guarantees `4★–6★` gear via gathered iron/cinnabar ore.
    pub fn ore_master_forge_slot(&mut self, slot_idx: usize) -> bool {
        let loot_rng = self.rng.stream(RngStreamId::Loot);
        if let Some((forged, ore)) = self.hero_build.ore_master_forge(slot_idx, loot_rng) {
            self.recompute_hero_stats();
            self.player.interact_anim_ticks = 20;
            self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.90);
            self.emit_vfx(
                SimVfxKind::CancelFlash,
                self.player.x_mm,
                self.player.elevation_mm + 700,
                self.player.z_mm,
                self.player.yaw_u16,
                1_900,
                2,
                true,
                [1.0, 0.72, 0.24],
                [5.2, 3.0, 0.6],
            );
            self.push_log(
                format!(
                    "【精矿锻兵】耗{} → {}（{}★ · 玄铁精工）",
                    ore.label_zh(),
                    forged.name_zh,
                    forged.stars
                ),
                forged.rarity.color_rgb(),
            );
            true
        } else {
            false
        }
    }

    /// Synchronizes calendar day & solar hour cleanly (used by deterministic showcases & lodging).
    pub fn set_solar_clock(&mut self, day: u16, phase_01: f32) {
        if day >= 1 {
            self.day_count = day;
        }
        self.solar_hour_bps = ((phase_01.clamp(0.0, 0.999) * 10_000.0) as u16).min(9_999);
    }

    /// Local double hour used in both the almanac and the recorded trace.
    pub const fn solar_shichen_zh(&self) -> &'static str {
        const HOURS: [&str; 12] = [
            "卯时", "辰时", "巳时", "午时", "未时", "申时", "酉时", "戌时", "亥时", "子时", "丑时",
            "寅时",
        ];
        HOURS[crate::society::SongSocietyState::shichen_index_from_solar(self.solar_hour_bps)
            as usize]
    }

    /// Reserve the landing for a regional transfer before advancing the travel clock.
    pub fn travel_to_region(&mut self, target: WorldRegionId) {
        let Some(wp) = self.scene.wayposts.iter().find(|w| w.region == target) else {
            return;
        };
        let (tx, tz, wp_name) = (wp.x_mm, wp.z_mm, wp.name_zh);
        let arrival = if target == WorldRegionId::QingheTown {
            let Some(party) = self.market_arrivals((tx, tz)) else {
                self.push_log("虹桥驿口拥挤，请稍后再行。".to_owned(), [0.88, 0.84, 0.56]);
                return;
            };
            Some(party)
        } else if target == WorldRegionId::LinanWestLake {
            let Some(party) = self.lake_arrivals((tx, tz), None) else {
                self.push_log("苏堤驿口拥挤，请稍后再行。".to_owned(), [0.88, 0.84, 0.56]);
                return;
            };
            Some(party)
        } else {
            None
        };
        let (tx, tz) = arrival.as_ref().map_or((tx, tz), |p| p[0]);
        self.festivals.leave_region();
        self.skiff_helm.reset();
        // T2 & T4: Cleanly clear subterranean crypt/tomb state and dismount warhorse on regional travel.
        self.outer_bosses_crypts.active_crypt_idx = None;
        self.outer_bosses_crypts.active_crypt_room_idx = 0;
        self.active_tomb.active_inside = false;
        if let Some(hi) = self.player.mounted_horse_idx.take()
            && let Some(horse) = self.horse_mounts.get_mut(hi as usize)
        {
            horse.speed_mm_s = 0;
            horse.y_mm = self.scene.ground_height_mm(horse.x_mm, horse.z_mm);
        }
        self.player.x_mm = tx;
        self.player.z_mm = tz;
        self.player.floor_level = 0;
        self.player.elevation_mm = self.scene.terrain_height_at(tx, tz, 45_000).0;
        self.player.vel_x_mm = 0;
        self.player.vel_y_mm = 0;
        self.player.vel_z_mm = 0;
        self.player.air_jumps_used = 0;
        self.player.jump_buffer_ticks = 0;
        self.player.dash_buffer_ticks = 0;
        self.player.attack_buffer_ticks = 0;
        self.player.menpai_buffer_skill = None;
        self.player.menpai_buffer_ticks = 0;
        self.player.coyote_ticks = COYOTE_TIME_TICKS;
        self.player.jumped_from_ground = false;
        self.player.pivot_brake_ticks = 0;
        self.player.on_rooftop = false;
        self.player.active_building = self.scene.building_containing(tx, tz).map(|b| b.id);
        let (room_zh, indoors) = self.scene.room_label_at_floor(tx, tz, 0);
        self.player.room_name_zh = room_zh;
        self.player.is_indoors = indoors;
        self.active_region = target;
        let _ = self.living_campaign.record_region_visit(target as u8);
        self.companion_squad
            .sync_region_travel(tx, tz, target, &mut self.rng);
        if let Some(party) = arrival {
            self.place_arrivals(party);
        }
        self.companion_squad.constrain_with_scene(
            &self.scene,
            self.active_region,
            self.player.floor_level,
            self.player.elevation_mm,
        );
        // Scenic travel consumes ~1 shichen of solar time
        let next_solar = u32::from(self.solar_hour_bps) + 750;
        if next_solar >= 10_000 {
            self.solar_hour_bps = (next_solar - 10_000) as u16;
            self.day_count = self.day_count.saturating_add(1);
        } else {
            self.solar_hour_bps = next_solar as u16;
        }
        self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.55);
        self.push_log(
            format!("【驿路远行】抵达 {wp_name} · {}", target.name_zh()),
            [0.88, 0.84, 0.56],
        );
    }

    /// Deterministically resets all frontier raid strongholds, cutaway wings, chests, powder kegs,
    /// and ritual braziers at the next `raid_tier` (`秘境劫数`) with zero extra dense SoA bytes.
    pub fn reset_raid_zones(&mut self) {
        self.raid_tier = self.raid_tier.saturating_add(1).min(99);
        for opened in &mut self.chest_opened {
            *opened = false;
        }
        self.boss_telegraphs.clear();
        self.pending_keg_blasts.clear();
        self.tomb_braziers_lit = 0;
        self.maze_levers_pulled = 0;
        self.pressure_plates_active = 0;
        self.signal_beacons_lit = 0;
        for p in &mut self.scene.props {
            if p.kind == PropKind::PowderKeg && (p.x_mm > 46_000 || p.x_mm < -44_000) {
                p.is_destroyed = false;
                p.hp = PropKind::PowderKeg.max_hp();
                p.hit_flash = 0;
            }
        }

        let scale_bps = (10_000 + i32::from(self.raid_tier.saturating_sub(1)) * 1_200).min(20_000);
        let t0 = self.agents.tier0_count;
        for i in 0..t0 {
            if Faction::from_u8(self.agents.faction[i]) != Faction::BlackwindBandit {
                continue;
            }
            let hx = self.agents.home_x_mm[i];
            let hz = self.agents.home_z_mm[i];
            let in_raid = (hx > 46_000 && hz < -42_000)
                || (hx < -44_000 && hz < -42_000)
                || (hx < -22_000 && hz < -18_000)
                || (hx < -94_000 && hz < -74_000);
            if !in_raid {
                continue;
            }
            let is_boss = self.agents.cold.get(&(i as u32)).is_some_and(|c| c.is_boss);
            let is_citadel_lord = is_boss && hx < -100_000 && hz < -125_000;
            let base_hp = if is_citadel_lord {
                1_450
            } else if is_boss {
                260
            } else {
                118
            };
            let scaled_hp = ((base_hp * scale_bps) / 10_000).min(i32::from(i16::MAX)) as i16;
            self.agents.rel_x_mm[i] = hx;
            self.agents.rel_z_mm[i] = hz;
            self.agents.vel_x_mm[i] = 0;
            self.agents.vel_z_mm[i] = 0;
            self.agents.max_hp[i] = scaled_hp;
            self.agents.hp[i] = scaled_hp;
            self.agents.posture[i] = 100;
            self.agents.ai_state[i] = AI_IDLE;
            self.agents.anim_state[i] = ANIM_IDLE;
            self.agents.attack_cd[i] = 0;
            self.agents.attack_windup[i] = 0;
            self.agents.stun_ticks[i] = 0;
            self.agents.burn_ticks[i] = 0;
            self.agents.chill_ticks[i] = 0;
            self.agents.snare_ticks[i] = 0;
            self.agents.hit_flash[i] = 0;
        }
        self.agents.rebuild_tier0_spatial();
        self.emit_audio(SimAudioKind::UltimateRelease, 0.0, 0.72);
        self.emit_vfx(
            SimVfxKind::CancelFlash,
            self.player.x_mm,
            920,
            self.player.z_mm,
            self.player.yaw_u16,
            3_400,
            2,
            true,
            [1.0, 0.84, 0.36],
            [4.2, 3.1, 0.65],
        );
        self.push_log(
            format!(
                "【秘境重开】第{}重劫数 · 伏牛黑风堡与昭陵玄宫强敌、宝匣尽数刷新！",
                self.raid_tier
            ),
            [1.0, 0.84, 0.38],
        );
    }

    /// M20 High-Rise Window Breach (`飞身破窗`): detects airborne/dashing impact against any upper-storey
    /// `BreakableWindowDef`, shatters its carved Song lattice into splinters, and lands seamlessly inside!
    fn try_breach_nearby_window(&mut self) -> bool {
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let py = self.player.elevation_mm;
        let hit_idx = self.scene.breakable_windows.iter().position(|w| {
            let half_w = w.width_mm / 2 + 850;
            let perp = 2_100;
            let (dx, dz) = ((px - w.x_mm).abs(), (pz - w.z_mm).abs());
            let in_xy = if w.along_x {
                dx <= half_w && dz <= perp
            } else {
                dz <= half_w && dx <= perp
            };
            in_xy && py >= w.base_y_mm - 1_350 && py <= w.base_y_mm + w.height_mm + 1_150
        });
        let Some(idx) = hit_idx else {
            return false;
        };
        let win = self.scene.breakable_windows[idx];
        let freshly_broken = !win.is_broken;
        if freshly_broken {
            self.scene.breakable_windows[idx].is_broken = true;
            self.windows_breached_total = self.windows_breached_total.saturating_add(1);
            let dir_yaw = atan2_u16(i32::from(win.inward_z), i32::from(win.inward_x));
            self.spawn_debris(
                win.x_mm,
                win.base_y_mm + 1_100,
                win.z_mm,
                PropMaterial::LacquerWood,
                14,
                dir_yaw,
                false,
            );
            self.spawn_debris(
                win.x_mm,
                win.base_y_mm + 1_250,
                win.z_mm,
                PropMaterial::PaperScreen,
                12,
                dir_yaw,
                false,
            );
            self.emit_audio(SimAudioKind::WindowSmash, 0.0, 0.96);
            self.screen_shake_bps = self.screen_shake_bps.max(5_800);
            self.hitstop_ticks = self.hitstop_ticks.max(3);
            self.player.window_breach_flash = 36;
            let vrgb = self.computed_stats.qinggong.trait_kind.vfx_rgb();
            self.emit_vfx(
                SimVfxKind::CancelFlash,
                win.x_mm,
                win.base_y_mm + 1_150,
                win.z_mm,
                dir_yaw,
                2_400,
                2,
                true,
                [1.0, 0.86, 0.38],
                [5.8, 4.4, 1.1],
            );
            self.emit_vfx(
                SimVfxKind::QinggongLeapRing,
                win.x_mm,
                win.base_y_mm + 950,
                win.z_mm,
                dir_yaw,
                2_250,
                2,
                true,
                vrgb,
                [vrgb[0] * 5.0, vrgb[1] * 5.0, vrgb[2] * 5.0],
            );
        }
        // Vault cleanly inside the target upper-storey room!
        self.player.x_mm = win.x_mm + i32::from(win.inward_x) * 1_650;
        self.player.z_mm = win.z_mm + i32::from(win.inward_z) * 1_650;
        self.player.elevation_mm = win.base_y_mm;
        self.player.vel_y_mm = 0;
        self.player.vel_x_mm = i32::from(win.inward_x) * 3_400;
        self.player.vel_z_mm = i32::from(win.inward_z) * 3_400;
        self.player.air_jumps_used = 0;
        self.player.mounted_horse_idx = None;
        self.player.on_rooftop = false;
        self.player.active_building = Some(win.building_id);
        self.player.floor_level = win.floor_level;
        let (room_zh, indoors) = self.scene.room_label_at_floor(
            self.player.x_mm,
            self.player.z_mm,
            self.player.floor_level,
        );
        self.player.room_name_zh = room_zh;
        self.player.is_indoors = indoors;
        if freshly_broken {
            let bname = self
                .scene
                .buildings
                .iter()
                .find(|b| b.id == win.building_id)
                .map(|b| b.name_zh)
                .unwrap_or("高阁");
            let fl_zh = match win.floor_level {
                2 => "三层",
                1 => "二层",
                _ => "一层",
            };
            self.push_log(
                format!("【轻功破窗】飞身撞碎「{bname}」{fl_zh}雕花窗棂，凌空掠入【{room_zh}】！"),
                [1.0, 0.84, 0.36],
            );
        }
        true
    }

    pub fn try_open_nearby_chest(&mut self, ox: i32, oz: i32, radius_mm: i32) -> bool {
        self.chest_near((ox, oz), radius_mm)
            .is_some_and(|idx| self.open_chest(idx))
    }

    fn open_chest(&mut self, idx: usize) -> bool {
        if let Some(boss_idx) = self.chest_guardian_boss(idx) {
            let boss_name = self
                .agents
                .cold
                .get(&(boss_idx as u32))
                .map(|c| c.title_zh)
                .unwrap_or("镇守首领");
            let (ch_x, ch_z, ch_yaw) = {
                let ch = &self.scene.chests[idx];
                (ch.x_mm, ch.z_mm, ch.yaw_u16)
            };
            self.emit_audio(SimAudioKind::Deflect, 0.0, 0.62);
            self.emit_vfx(
                SimVfxKind::DeflectRing,
                ch_x,
                920,
                ch_z,
                ch_yaw,
                1_900,
                1,
                false,
                [0.98, 0.36, 0.24],
                [3.4, 0.9, 0.4],
            );
            self.push_log(
                format!("【封印未破】须先击败「{boss_name}」方能开启秘宝！"),
                [0.98, 0.46, 0.32],
            );
            return false;
        }
        self.chest_opened[idx] = true;
        let ch = self.scene.chests[idx].clone();
        let prev_curio_tier = self.hero_build.curio_set_bonus().tier_name_zh;
        let tier_bonus = self.raid_tier.saturating_sub(1).min(4);
        let boosted_min_stars = (ch.min_stars + u8::from(tier_bonus >= 2)).min(6);
        let loot_rng = self.rng.stream(RngStreamId::Loot);
        let (base_coins, drops) =
            self.hero_build
                .open_raid_chest(ch.provenance_zh, boosted_min_stars, loot_rng);
        let bonus_coins = (base_coins * u32::from(tier_bonus) * 20) / 100;
        self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(bonus_coins);
        let coins = base_coins + bonus_coins;
        if tier_bonus >= 1 {
            let loot_rng2 = self.rng.stream(RngStreamId::Loot);
            let _ = self.hero_build.roll_enemy_loot(true, loot_rng2);
        }
        self.recompute_hero_stats();
        let next_curio = self.hero_build.curio_set_bonus();
        if next_curio.tier_name_zh != prev_curio_tier {
            self.push_log(
                format!(
                    "【奇珍成集】{}（{}/6）· 气血+{} 全攻+{:.1}%",
                    next_curio.tier_name_zh,
                    next_curio.unique_provenances,
                    next_curio.hp_flat,
                    next_curio.elem_atk_bps as f32 / 100.0
                ),
                [0.98, 0.84, 0.42],
            );
        }
        let (col, hdr) = if ch.min_stars >= 6 {
            ([1.0, 0.80, 0.30], [4.2, 2.8, 0.48])
        } else if ch.min_stars >= 5 {
            ([0.76, 0.52, 1.0], [3.1, 1.8, 4.8])
        } else {
            ([0.38, 0.74, 1.0], [1.4, 2.8, 4.2])
        };
        self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.96);
        self.emit_vfx(
            SimVfxKind::ChestLootBurst,
            ch.x_mm,
            420,
            ch.z_mm,
            ch.yaw_u16,
            3_600,
            2,
            true,
            col,
            hdr,
        );
        self.spawn_debris(
            ch.x_mm,
            680,
            ch.z_mm,
            PropMaterial::IronBrazier,
            14,
            ch.yaw_u16,
            true,
        );
        let headline = drops
            .iter()
            .find_map(|d| match d {
                LootDrop::Gear(it) => Some(format!("{} {}★", it.name_zh, it.stars)),
                _ => None,
            })
            .unwrap_or_else(|| "秘宝若干".to_owned());
        self.push_log(
            format!("开启【{}】得 {headline} · 灵玉×2 · {coins}文", ch.label_zh),
            col,
        );
        true
    }

    /// Exports deterministic player cultivation, raid progression, and chest state as a v1 JSON snapshot.
    pub fn export_save_snapshot(&self) -> SaveSnapshot {
        SaveSnapshot {
            format_version: SAVE_FORMAT_VERSION,
            world_seed: self.rng.root_seed(),
            tick: self.tick,
            player_kills: self.player.kills,
            raid_tier: self.raid_tier,
            raid_clears: self.raid_clears,
            chest_opened: self.chest_opened.clone(),
            hero_build: self.hero_build.to_saved(),
            world_v2: None,
        }
    }

    /// Structural compatibility for both reading and replacing v1 or v2 slots.
    pub fn validate_save_snapshot(&self, snap: &SaveSnapshot) -> Result<(), &'static str> {
        if snap.format_version == SAVE_FORMAT_VERSION_V2 {
            return self.validate_world_save_v2(snap);
        }
        if snap.format_version != SAVE_FORMAT_VERSION {
            return Err("存档版本不兼容");
        }
        if snap.world_seed != self.rng.root_seed() {
            return Err("世界种子不一致");
        }
        if snap.chest_opened.len() != self.chest_opened.len() || !(1..=99).contains(&snap.raid_tier)
        {
            return Err("劫数或宝箱记录不兼容");
        }
        let saved = &snap.hero_build;
        if saved.stash_gear.len() > jianghu_core::MAX_STASH_GEAR
            || saved.spare_jades.len() > jianghu_core::MAX_SPARE_JADES
        {
            return Err("存档超出当前行囊容量");
        }
        if saved.gear.len() != self.hero_build.gear.len()
            || !self
                .hero_build
                .gear
                .iter()
                .all(|item| saved.gear.iter().any(|g| g.slot == item.slot))
            || saved.manuals.len() != self.hero_build.manuals.len()
            || !self
                .hero_build
                .manuals
                .iter()
                .all(|manual| saved.manuals.iter().any(|m| m.id == manual.id))
        {
            return Err("装备或心法记录残缺");
        }
        Ok(())
    }

    /// Restores a v2 full-world snapshot or imports a legacy v1 character snapshot.
    pub fn apply_save_snapshot(&mut self, snap: &SaveSnapshot) -> Result<(), &'static str> {
        if snap.format_version == SAVE_FORMAT_VERSION_V2 {
            return self.apply_world_save_v2(snap);
        }
        self.validate_save_snapshot(snap)?;
        if snap.hero_build.pantry.lotus_receipts < self.last_local_receipt {
            return Err("铺印早于本局结账，请在新旅程读入旧角色档");
        }
        self.counter = confection::Counter::default();
        self.hero_build = HeroBuild::from_saved(&snap.hero_build);
        self.raid_tier = snap.raid_tier;
        self.raid_clears = snap.raid_clears;
        self.player.kills = snap.player_kills;
        self.chest_opened.clone_from_slice(&snap.chest_opened);
        self.recompute_hero_stats();
        self.emit_audio(SimAudioKind::ForgeChime, 0.0, 0.82);
        self.push_log(
            format!(
                "【已读入角色与秘境 · 世界继续】第{}重劫数 · 破关 {} · 藏器 {} 件 · 奇珍 {} 件",
                self.raid_tier,
                self.raid_clears,
                self.hero_build.stash_gear.len(),
                self.hero_build.treasures.len()
            ),
            [0.64, 0.90, 0.82],
        );
        Ok(())
    }

    pub fn grant_rage_bps(&mut self, delta: u16) {
        self.player.rage_bps = self.player.rage_bps.saturating_add(delta).min(RAGE_MAX_BPS);
    }

    fn recompute_hero_stats(&mut self) {
        let prev_max_hp = self.player.max_hp.max(1);
        let prev_max_qi = self.player.max_qi_x10.max(1);
        let stats = self.hero_build.compute_stats();
        self.computed_stats = stats;
        self.player.max_hp = stats.max_hp;
        self.player.max_qi_x10 = stats.max_qi_x10;
        if stats.max_hp > prev_max_hp {
            self.player.hp += stats.max_hp - prev_max_hp;
        }
        if stats.max_qi_x10 > prev_max_qi {
            self.player.qi_x10 += stats.max_qi_x10 - prev_max_qi;
        }
        self.player.hp = self.player.hp.clamp(1, self.player.max_hp);
        self.player.qi_x10 = self.player.qi_x10.clamp(0, self.player.max_qi_x10);
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn_skill_field(
        &mut self,
        kind: SkillFieldKind,
        x_mm: i32,
        z_mm: i32,
        radius_mm: i32,
        damage_per_pulse: i32,
        pulse_interval: u8,
        duration_ticks: u16,
        yaw_u16: u16,
        color_rgb: [f32; 3],
    ) {
        if self.skill_fields.len() >= MAX_SKILL_FIELDS {
            self.skill_fields.remove(0);
        }
        let id = self.alloc_id();
        self.skill_fields.push(SimSkillField {
            id,
            kind,
            x_mm,
            z_mm,
            radius_mm,
            damage_per_pulse,
            pulse_interval: pulse_interval.max(6),
            age_ticks: 0,
            duration_ticks,
            yaw_u16,
            color_rgb,
        });
    }

    fn step_skill_fields(&mut self) {
        if self.skill_fields.is_empty() {
            return;
        }
        let mut fields = std::mem::take(&mut self.skill_fields);
        let mut keep = Vec::with_capacity(fields.len());
        for mut f in fields.drain(..) {
            f.age_ticks = f.age_ticks.saturating_add(1);
            if f.age_ticks > f.duration_ticks {
                continue;
            }
            if f.age_ticks.is_multiple_of(u16::from(f.pulse_interval)) {
                let (axis, chill, burn, stun, fiery) = match f.kind {
                    SkillFieldKind::FlameCaldera => (ElemAxis::Fire, 0, 120, 0, true),
                    SkillFieldKind::FrostStorm => (ElemAxis::Ice, 160, 0, 0, false),
                    SkillFieldKind::ThunderArray => (ElemAxis::Xuan, 0, 0, 28, true),
                    SkillFieldKind::SwordRainUlt => (ElemAxis::Poison, 0, 0, 16, false),
                    SkillFieldKind::MagmaDomainUlt => (ElemAxis::Fire, 0, 180, 22, true),
                    SkillFieldKind::StormJudgementUlt => (ElemAxis::Xuan, 0, 0, 40, true),
                    SkillFieldKind::DragonGroundRoar => (ElemAxis::Poison, 0, 90, 26, false),
                    SkillFieldKind::StarChartDomain => (ElemAxis::Xuan, 90, 0, 32, false),
                    SkillFieldKind::FrostLotusField => (ElemAxis::Ice, 220, 0, 22, false),
                    SkillFieldKind::PeachBlossomCyclone => (ElemAxis::Poison, 0, 75, 20, false),
                    SkillFieldKind::AzureDragonVortex => (ElemAxis::Xuan, 0, 60, 28, false),
                };
                self.apply_arc_damage(
                    f.x_mm,
                    f.z_mm,
                    f.yaw_u16,
                    f.radius_mm,
                    32_767,
                    f.damage_per_pulse,
                    2_200,
                    stun,
                    chill,
                    burn,
                    fiery,
                    axis,
                );
            }
            keep.push(f);
        }
        self.skill_fields = keep;
    }

    fn spawn_liumai_wave_projectile(&mut self) {
        let yaw = self.player.yaw_u16;
        let fx = cos_bps(yaw);
        let fz = sin_bps(yaw);
        let speed = 24_000;
        let id = self.alloc_id();
        let px = self.player.x_mm + (fx * 920) / 10_000;
        let pz = self.player.z_mm + (fz * 920) / 10_000;
        let py = self.player.elevation_mm + 1_120;
        self.projectiles.push(Projectile {
            id,
            kind: ProjectileKind::LiumaiWave,
            x_mm: px,
            y_mm: py,
            z_mm: pz,
            vx_mm: (fx * speed) / 10_000,
            vz_mm: (fz * speed) / 10_000,
            yaw_u16: yaw,
            damage: 46,
            ttl_ticks: 42,
            charge_stage: 2,
            empowered: true,
        });
        self.emit_audio(SimAudioKind::LiumaiShot, 0.0, 0.62);
        self.emit_vfx(
            SimVfxKind::LiumaiWaveCast,
            px,
            py,
            pz,
            yaw,
            1_350,
            1,
            true,
            [0.24, 0.88, 1.0],
            [1.6, 5.2, 6.4],
        );
    }

    /// M20–M21 Classic Retro Wuxia MMORPG (`天龙八部`) + Action-Shooter Menpai Signature Skills (`Key4`–`Key9`):
    /// - `0` `丐帮 · 天下无狗` (3 colossal emerald-gold dragons roaring through fractured earth)
    /// - `1` `丐帮 · 飞龙在天` (twin 3D Chinese dragon illusion sentries revolving around the hero for 8 s)
    /// - `2` `大理天龙 · 六脉神剑` (4.5 s continuous move-and-fire meridian wave shooter)
    /// - `3` `大理天龙 · 中冲剑` (high-caliber 16 m piercing Qi bazooka railgun corridor)
    /// - `4` `大理天龙 · 少商剑` (sleek low-profile tactical control & debuff energy pulse)
    /// - `5` `武当星宿 · 北斗神兽天象阵` (Big Dipper astrology chart + 3D mythic guardian + sky swords)
    pub fn try_cast_menpai_skill(&mut self, skill_idx: u8) -> bool {
        if self.menpai_cd_ticks > 0 {
            return false;
        }
        let skill = MenpaiSkillId::from_u8(skill_idx);
        self.skill_casts_total = self.skill_casts_total.saturating_add(1);
        let px = self.player.x_mm;
        let py = self.player.elevation_mm;
        let pz = self.player.z_mm;
        let yaw = self.player.yaw_u16;
        let fury_mult = 100 + i32::from(self.player.fury_ramp_stacks) * 6;

        match skill {
            MenpaiSkillId::TianxiaWugou => {
                self.menpai_cd_ticks = 140;
                self.player.action_ticks = 26;
                self.player.action_total = 26;
                self.player.super_armor_ticks = 48;
                let burst_dmg = (138 * fury_mult) / 100;
                self.emit_audio(SimAudioKind::DragonRoar, 0.0, 1.0);
                self.hitstop_ticks = 4;
                self.screen_shake_bps = self.screen_shake_bps.max(8_800);
                self.emit_vfx(
                    SimVfxKind::GaibangDragonAoE,
                    px,
                    py + 120,
                    pz,
                    yaw,
                    6_800,
                    2,
                    true,
                    [0.24, 0.94, 0.56],
                    [1.6, 5.8, 2.4],
                );
                self.add_decal(DecalKind::InkSlash, px, pz, 5_600, yaw);
                self.add_decal(
                    DecalKind::ScorchMark,
                    px,
                    pz,
                    4_200,
                    yaw.wrapping_add(16_384),
                );
                self.spawn_debris(px, py + 450, pz, PropMaterial::IronBrazier, 10, yaw, false);
                self.spawn_skill_field(
                    SkillFieldKind::DragonGroundRoar,
                    px,
                    pz,
                    6_400,
                    34,
                    18,
                    108,
                    yaw,
                    [0.22, 0.92, 0.54],
                );
                let (hits, smashed) = self.apply_arc_damage(
                    px,
                    pz,
                    yaw,
                    6_800,
                    32_767,
                    burst_dmg,
                    6_400,
                    36,
                    0,
                    120,
                    false,
                    ElemAxis::Poison,
                );
                self.grant_rage_bps(950);
                self.push_log(
                    format!(
                        "【丐帮绝学 · 天下无狗】青龙破地怒啸！震伤 {hits} 敌 · 撼毁 {smashed} 物"
                    ),
                    [0.34, 0.98, 0.62],
                );
            }
            MenpaiSkillId::FeilongZaitian => {
                self.menpai_cd_ticks = 80;
                self.player.action_ticks = 14;
                self.player.action_total = 14;
                self.player.super_armor_ticks = 36;
                self.player.feilong_sentry_ticks = 360; // 6.0 s twin orbiting 3D dragon sentries!
                let burst_dmg = (84 * fury_mult) / 100;
                self.emit_audio(SimAudioKind::FeilongOrbit, 0.0, 0.96);
                self.screen_shake_bps = self.screen_shake_bps.max(5_200);
                self.emit_vfx(
                    SimVfxKind::FeilongOrbitBurst,
                    px,
                    py + 900,
                    pz,
                    yaw,
                    4_400,
                    2,
                    true,
                    [1.0, 0.72, 0.20],
                    [6.4, 3.8, 0.85],
                );
                let (hits, smashed) = self.apply_arc_damage(
                    px,
                    pz,
                    yaw,
                    4_400,
                    32_767,
                    burst_dmg,
                    5_400,
                    20,
                    0,
                    120,
                    true,
                    ElemAxis::Fire,
                );
                self.grant_rage_bps(720);
                self.push_log(
                    format!(
                        "【丐帮绝学 · 飞龙在天】双龙护体盘旋噬敌！初震 {hits} 敌 · 破 {smashed} 物"
                    ),
                    [1.0, 0.78, 0.24],
                );
            }
            MenpaiSkillId::LiumaiWaveStream => {
                self.menpai_cd_ticks = 75;
                self.player.liumai_stream_ticks = 270; // 4.5 s continuous move-and-fire wave shooter!
                self.spawn_liumai_wave_projectile();
                self.grant_rage_bps(580);
                self.push_log(
                    "【大理天龙 · 六脉神剑】移形换影，游龙剑气连发御敌！",
                    [0.32, 0.92, 1.0],
                );
            }
            MenpaiSkillId::ZhongchongCannon => {
                self.menpai_cd_ticks = 105;
                self.player.action_ticks = 24;
                self.player.action_total = 24;
                self.player.super_armor_ticks = 42;
                let cannon_dmg = (224 * fury_mult) / 100;
                self.emit_audio(SimAudioKind::BazookaBeam, 0.0, 1.0);
                self.hitstop_ticks = 5;
                self.screen_shake_bps = self.screen_shake_bps.max(9_200);
                self.emit_vfx(
                    SimVfxKind::ZhongchongBazooka,
                    px,
                    py + 1_180,
                    pz,
                    yaw,
                    16_000,
                    2,
                    true,
                    [1.0, 0.36, 0.14],
                    [7.4, 2.6, 0.55],
                );
                let fx = cos_bps(yaw);
                let fz = sin_bps(yaw);
                // 3 charred blast decals along the 16 m bazooka corridor
                for step_d in [4_200, 8_600, 13_200] {
                    let bx = px + (fx * step_d) / 10_000;
                    let bz = pz + (fz * step_d) / 10_000;
                    self.add_decal(DecalKind::ScorchMark, bx, bz, 2_250, yaw);
                }
                // Corridor line-box hit detection (16.0 m long × ±1.85 m half-width!)
                let mut hits = 0usize;
                let t0 = self.agents.tier0_count;
                for a in 0..t0 {
                    if self.agents.ai_state[a] == AI_DEAD {
                        continue;
                    }
                    let fac = Faction::from_u8(self.agents.faction[a]);
                    let hostile = matches!(
                        fac,
                        Faction::BlackwindBandit
                            | Faction::WildlingWolf
                            | Faction::WildlingBoar
                            | Faction::WildlingTiger
                    ) || (fac == Faction::SixDoorsConstable
                        && self.wanted_stars() >= 1);
                    if !hostile {
                        continue;
                    }
                    let dx = i64::from(self.agents.rel_x_mm[a] - px);
                    let dz = i64::from(self.agents.rel_z_mm[a] - pz);
                    let along = (dx * i64::from(fx) + dz * i64::from(fz)) / 10_000;
                    let perp = (-dx * i64::from(fz) + dz * i64::from(fx)).abs() / 10_000;
                    if (0..=16_400).contains(&along) && perp <= 1_950 {
                        self.damage_agent(
                            a,
                            cannon_dmg,
                            yaw,
                            12_400,
                            46,
                            0,
                            180,
                            true,
                            ElemAxis::Fire,
                        );
                        hits += 1;
                    }
                }
                let mut smashed = 0usize;
                let prop_count = self.scene.props.len();
                for pi in 0..prop_count {
                    let p = &self.scene.props[pi];
                    if p.is_destroyed {
                        continue;
                    }
                    let dx = i64::from(p.x_mm - px);
                    let dz = i64::from(p.z_mm - pz);
                    let along = (dx * i64::from(fx) + dz * i64::from(fz)) / 10_000;
                    let perp = (-dx * i64::from(fz) + dz * i64::from(fx)).abs() / 10_000;
                    if (0..=16_000).contains(&along)
                        && perp <= 1_800 + i64::from(p.kind.radius_mm())
                        && self.damage_prop(pi, 160, yaw, true)
                    {
                        smashed += 1;
                    }
                }
                // Slight tactical recoil step back for weighty bazooka feel
                self.player.vel_x_mm -= (fx * 3_400) / 10_000;
                self.player.vel_z_mm -= (fz * 3_400) / 10_000;
                self.grant_rage_bps(920);
                self.push_log(
                    format!(
                        "【大理天龙 · 中冲剑】破军重炮洞穿十六丈！贯敌 {hits} · 摧物 {smashed}"
                    ),
                    [1.0, 0.54, 0.24],
                );
            }
            MenpaiSkillId::ShaoshangPulse => {
                self.menpai_cd_ticks = 68;
                self.player.action_ticks = 14;
                self.player.action_total = 14;
                let pulse_dmg = (72 * fury_mult) / 100;
                self.emit_audio(SimAudioKind::ShaoshangPulse, 0.0, 0.88);
                self.screen_shake_bps = self.screen_shake_bps.max(3_200);
                self.emit_vfx(
                    SimVfxKind::ShaoshangControlPulse,
                    px,
                    py + 120,
                    pz,
                    yaw,
                    6_600,
                    1,
                    false,
                    [0.34, 0.66, 1.0],
                    [1.4, 3.2, 6.2],
                );
                self.add_decal(DecalKind::FrostCrust, px, pz, 4_800, yaw);
                // Low-profile tactical control: snare + chill + heavy posture break across 6.6 m!
                let mut hits = 0usize;
                let r2 = 6_600i64 * 6_600i64;
                let t0 = self.agents.tier0_count;
                for a in 0..t0 {
                    if self.agents.ai_state[a] == AI_DEAD {
                        continue;
                    }
                    let fac = Faction::from_u8(self.agents.faction[a]);
                    let hostile = matches!(
                        fac,
                        Faction::BlackwindBandit
                            | Faction::WildlingWolf
                            | Faction::WildlingBoar
                            | Faction::WildlingTiger
                    ) || (fac == Faction::SixDoorsConstable
                        && self.wanted_stars() >= 1);
                    if !hostile {
                        continue;
                    }
                    let dx = i64::from(self.agents.rel_x_mm[a] - px);
                    let dz = i64::from(self.agents.rel_z_mm[a] - pz);
                    if dx * dx + dz * dz <= r2 {
                        let dir = atan2_u16(dz as i32, dx as i32);
                        self.agents.snare_ticks[a] = self.agents.snare_ticks[a].max(195);
                        self.agents.posture[a] = self.agents.posture[a].saturating_sub(90);
                        self.damage_agent(
                            a,
                            pulse_dmg,
                            dir,
                            1_800,
                            42,
                            240,
                            0,
                            false,
                            ElemAxis::Ice,
                        );
                        hits += 1;
                    }
                }
                self.grant_rage_bps(640);
                self.push_log(
                    format!("【大理天龙 · 少商剑】绝脉寒波凝滞封脉！控敌 {hits}（减速+定身+破防）"),
                    [0.44, 0.78, 1.0],
                );
            }
            MenpaiSkillId::StarChartMythic => {
                self.menpai_cd_ticks = 148;
                self.player.action_ticks = 26;
                self.player.action_total = 26;
                self.player.super_armor_ticks = 52;
                let burst_dmg = (132 * fury_mult) / 100;
                self.emit_audio(SimAudioKind::StarChartChime, 0.0, 1.0);
                self.hitstop_ticks = 4;
                self.screen_shake_bps = self.screen_shake_bps.max(7_800);
                self.emit_vfx(
                    SimVfxKind::StarChartMythicArray,
                    px,
                    py + 120,
                    pz,
                    yaw,
                    8_000,
                    2,
                    true,
                    [0.54, 0.74, 1.0],
                    [2.4, 3.8, 7.2],
                );
                self.add_decal(DecalKind::ThunderSeal, px, pz, 6_200, yaw);
                self.spawn_skill_field(
                    SkillFieldKind::StarChartDomain,
                    px,
                    pz,
                    7_600,
                    38,
                    18,
                    195,
                    yaw,
                    [0.64, 0.80, 1.0],
                );
                let (hits, smashed) = self.apply_arc_damage(
                    px,
                    pz,
                    yaw,
                    8_000,
                    32_767,
                    burst_dmg,
                    5_200,
                    38,
                    140,
                    0,
                    false,
                    ElemAxis::Xuan,
                );
                self.grant_rage_bps(1_050);
                self.push_log(
                    format!("【武当星宿 · 北斗神兽天象阵】星图现世天兽降临！落剑震伤 {hits} 敌 · 毁 {smashed} 物"),
                    [0.74, 0.86, 1.0],
                );
            }
            MenpaiSkillId::LingboMirage => {
                self.menpai_cd_ticks = 92;
                self.player.action_ticks = 18;
                self.player.action_total = 18;
                self.player.dash_ticks = 14;
                self.player.dash_yaw_u16 = yaw;
                self.player.super_armor_ticks = 36;
                let burst_dmg = (106 * fury_mult) / 100;
                self.emit_audio(SimAudioKind::BlossomSwirl, 0.0, 0.94);
                self.screen_shake_bps = self.screen_shake_bps.max(4_800);
                self.emit_vfx(
                    SimVfxKind::LingboMirageRing,
                    px,
                    py + 140,
                    pz,
                    yaw,
                    6_200,
                    2,
                    true,
                    [0.24, 0.92, 0.84],
                    [1.2, 5.4, 4.8],
                );
                self.add_decal(DecalKind::InkSlash, px, pz, 4_600, yaw);
                let (hits, smashed) = self.apply_arc_damage(
                    px,
                    pz,
                    yaw,
                    6_200,
                    32_767,
                    burst_dmg,
                    5_400,
                    28,
                    120,
                    0,
                    false,
                    ElemAxis::Ice,
                );
                self.grant_rage_bps(820);
                self.push_log(
                    format!("【逍遥派 · 凌波洛神阵】五影踏波切掠！伤敌 {hits} · 毁 {smashed} 物"),
                    [0.34, 0.96, 0.88],
                );
            }
            MenpaiSkillId::GoldenPalmBell => {
                self.menpai_cd_ticks = 132;
                self.player.action_ticks = 26;
                self.player.action_total = 26;
                self.player.super_armor_ticks = 78; // 金钟罩 long super-armor!
                let burst_dmg = (164 * fury_mult) / 100;
                self.emit_audio(SimAudioKind::GoldenBellChime, 0.0, 1.0);
                self.hitstop_ticks = 5;
                self.screen_shake_bps = self.screen_shake_bps.max(9_000);
                self.emit_vfx(
                    SimVfxKind::GoldenPalmBellDome,
                    px,
                    py + 160,
                    pz,
                    yaw,
                    7_200,
                    2,
                    true,
                    [1.0, 0.82, 0.28],
                    [7.2, 5.2, 1.2],
                );
                self.add_decal(DecalKind::ThunderSeal, px, pz, 5_800, yaw);
                self.spawn_debris(px, py + 500, pz, PropMaterial::IronBrazier, 12, yaw, false);
                let (hits, smashed) = self.apply_arc_damage(
                    px,
                    pz,
                    yaw,
                    7_200,
                    32_767,
                    burst_dmg,
                    9_200,
                    48,
                    0,
                    90,
                    true,
                    ElemAxis::Xuan,
                );
                self.grant_rage_bps(980);
                self.push_log(
                    format!(
                        "【少林寺 · 达摩金钟掌】佛掌镇地金钟护体！震敌 {hits} · 撼 {smashed} 物"
                    ),
                    [1.0, 0.84, 0.34],
                );
            }
            MenpaiSkillId::FrostLotusBloom => {
                self.menpai_cd_ticks = 118;
                self.player.action_ticks = 22;
                self.player.action_total = 22;
                self.player.super_armor_ticks = 36;
                let burst_dmg = (118 * fury_mult) / 100;
                self.emit_audio(SimAudioKind::FrostLotusChime, 0.0, 0.96);
                self.hitstop_ticks = 3;
                self.screen_shake_bps = self.screen_shake_bps.max(6_200);
                self.emit_vfx(
                    SimVfxKind::FrostLotusEruption,
                    px,
                    py + 120,
                    pz,
                    yaw,
                    6_600,
                    2,
                    true,
                    [0.54, 0.90, 1.0],
                    [2.4, 5.4, 7.6],
                );
                self.add_decal(DecalKind::FrostCrust, px, pz, 5_400, yaw);
                self.spawn_skill_field(
                    SkillFieldKind::FrostLotusField,
                    px,
                    pz,
                    6_400,
                    36,
                    18,
                    165,
                    yaw,
                    [0.58, 0.92, 1.0],
                );
                let (hits, smashed) = self.apply_arc_damage(
                    px,
                    pz,
                    yaw,
                    6_600,
                    32_767,
                    burst_dmg,
                    4_400,
                    40,
                    260,
                    0,
                    false,
                    ElemAxis::Ice,
                );
                self.grant_rage_bps(880);
                self.push_log(
                    format!(
                        "【峨眉派 · 冰魄广寒莲】晶莲怒放冰封六丈！冻伤 {hits} 敌 · 破 {smashed} 物"
                    ),
                    [0.62, 0.94, 1.0],
                );
            }
            MenpaiSkillId::PeachBlossomTempest => {
                self.menpai_cd_ticks = 112;
                self.player.action_ticks = 24;
                self.player.action_total = 24;
                self.player.super_armor_ticks = 42;
                let burst_dmg = (128 * fury_mult) / 100;
                self.emit_audio(SimAudioKind::BlossomSwirl, 0.0, 1.0);
                self.hitstop_ticks = 3;
                self.screen_shake_bps = self.screen_shake_bps.max(5_800);
                self.emit_vfx(
                    SimVfxKind::PeachBlossomDance,
                    px,
                    py + 220,
                    pz,
                    yaw,
                    6_800,
                    2,
                    true,
                    [1.0, 0.56, 0.72],
                    [6.8, 2.6, 4.2],
                );
                self.add_decal(DecalKind::InkSlash, px, pz, 5_200, yaw);
                self.spawn_skill_field(
                    SkillFieldKind::PeachBlossomCyclone,
                    px,
                    pz,
                    6_600,
                    34,
                    16,
                    160,
                    yaw,
                    [0.98, 0.54, 0.70],
                );
                let (hits, smashed) = self.apply_arc_damage(
                    px,
                    pz,
                    yaw,
                    6_800,
                    32_767,
                    burst_dmg,
                    5_600,
                    30,
                    0,
                    90,
                    false,
                    ElemAxis::Poison,
                );
                self.grant_rage_bps(900);
                self.push_log(
                    format!("【姑苏醉仙 · 落英醉仙舞】漫天绯桃剑舞回旋！斩伤 {hits} 敌 · 毁 {smashed} 物"),
                    [1.0, 0.62, 0.76],
                );
            }
            MenpaiSkillId::AzureDragonDescent => {
                self.menpai_cd_ticks = 135;
                self.player.action_ticks = 28;
                self.player.action_total = 28;
                self.player.super_armor_ticks = 60;
                let burst_dmg = (168 * fury_mult) / 100;
                self.emit_audio(SimAudioKind::DragonRoar, 0.0, 1.0);
                self.emit_audio(SimAudioKind::ThunderStrike, 0.0, 0.92);
                self.hitstop_ticks = 4;
                self.screen_shake_bps = self.screen_shake_bps.max(8_200);
                self.emit_vfx(
                    SimVfxKind::AzureDragonTornado,
                    px,
                    py + 160,
                    pz,
                    yaw,
                    7_800,
                    2,
                    true,
                    [0.24, 0.86, 0.96],
                    [2.2, 6.2, 7.6],
                );
                self.add_decal(DecalKind::ScorchMark, px, pz, 5_600, yaw);
                self.spawn_skill_field(
                    SkillFieldKind::AzureDragonVortex,
                    px,
                    pz,
                    7_400,
                    42,
                    18,
                    180,
                    yaw,
                    [0.24, 0.88, 0.98],
                );
                let (hits, smashed) = self.apply_arc_damage(
                    px,
                    pz,
                    yaw,
                    7_800,
                    32_767,
                    burst_dmg,
                    7_600,
                    48,
                    0,
                    110,
                    false,
                    ElemAxis::Xuan,
                );
                self.grant_rage_bps(1_150);
                self.push_log(
                    format!(
                        "【武当神兽 · 苍龙破九霄】应龙携雷卷破天！斩伤 {hits} 敌 · 毁 {smashed} 物"
                    ),
                    [0.36, 0.92, 1.0],
                );
            }
        }
        true
    }

    /// T4: Returns the grounded elevation (`mm`) for warhorse `idx` (`player.elevation_mm` when
    /// ridden, `scene.ground_height_mm(x, z)` when unmounted so bridges and ramps never clip).
    #[inline]
    pub fn horse_ground_y_mm(&self, idx: usize) -> i32 {
        if self.player.mounted_horse_idx == Some(idx as u8) {
            return self.player.elevation_mm;
        }
        self.horse_mounts
            .get(idx)
            .map_or(0, |h| self.scene.ground_height_mm(h.x_mm, h.z_mm))
    }

    /// M33 — Mount/dismount nearest Northern Song Warhorse (`KeyR`) or whistle-summon personal steed outdoors.
    pub fn toggle_warhorse_mount(&mut self) -> bool {
        if let Some(hi) = self.player.mounted_horse_idx.take() {
            let hname = self.horse_mounts.get_mut(hi as usize).map_or("战马", |h| {
                h.speed_mm_s = 0;
                h.y_mm = self.scene.ground_height_mm(h.x_mm, h.z_mm);
                h.name_zh
            });
            self.emit_audio(SimAudioKind::HorseNeigh, 0.0, 0.62);
            self.push_log(format!("【翻身下马】牵停 {hname}"), [0.88, 0.80, 0.62]);
            return true;
        }
        if self.player.is_indoors
            || self.player.active_building.is_some()
            || self.player.floor_level > 0
            || self.player.on_rooftop
            || self.active_tomb.active_inside
            || self.outer_bosses_crypts.active_crypt_idx.is_some()
            || self.festivals.boat_ride.boarded_boat_idx.is_some()
        {
            self.push_log("室内、楼阁、地宫、画舫或屋脊无法纵马！", [0.90, 0.62, 0.44]);
            return false;
        }
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let mut best: Option<(i64, usize)> = None;
        for (i, h) in self.horse_mounts.iter().enumerate() {
            let d2 = i64::from(h.x_mm - px).pow(2) + i64::from(h.z_mm - pz).pow(2);
            if d2 <= 8_500i64 * 8_500i64 && best.is_none_or(|(bd, _)| d2 < bd) {
                best = Some((d2, i));
            }
        }
        let idx = if let Some((_, i)) = best {
            i
        } else {
            // Whistle-summon `照夜玉狮子` (horse 0) right alongside hero outdoors
            if let Some(h0) = self.horse_mounts.first_mut() {
                h0.x_mm = px;
                h0.y_mm = self.player.elevation_mm;
                h0.z_mm = pz;
                h0.yaw_u16 = self.player.yaw_u16;
                0
            } else {
                return false;
            }
        };
        let hname = self.horse_mounts[idx].name_zh;
        self.horse_mounts[idx].x_mm = px;
        self.horse_mounts[idx].y_mm = self.player.elevation_mm;
        self.horse_mounts[idx].z_mm = pz;
        self.horse_mounts[idx].yaw_u16 = self.player.yaw_u16;
        self.player.mounted_horse_idx = Some(idx as u8);
        self.player.active_activity = ActivityKind::None;
        self.player.activity_ticks = 0;
        self.emit_audio(SimAudioKind::HorseNeigh, 0.0, 0.85);
        self.emit_vfx(
            SimVfxKind::HoofDustPuff,
            px,
            self.player.elevation_mm + 120,
            pz,
            self.player.yaw_u16,
            1_400,
            1,
            false,
            [0.86, 0.78, 0.62],
            [1.6, 1.4, 1.1],
        );
        self.push_log(
            format!("【纵身上马 · {hname}】疾驰如风（速度 +72% · 按 R 下马）"),
            [0.96, 0.84, 0.48],
        );
        true
    }

    // =========================================================================
    // M34 — Seamless World-Wide PCG Underground Tomb-Cities, Interactive Puzzles,
    //       Unique Multi-Phase Weak-Point Bosses & Repeatable Tiered Farm Loot
    // =========================================================================

    /// Seamlessly enters one of the 5 world-wide PCG Underground Tomb-Cities (zero loading screen!).
    pub fn enter_tomb_site(&mut self, site: TombSiteId) -> bool {
        let meta = site.meta();
        let site_i = site as usize;
        let run_idx = self.active_tomb.run_counts[site_i];
        let next_rev = self.active_tomb.layout_revision.wrapping_add(1);
        let prev_counts = self.active_tomb.run_counts;
        let prev_clears = self.active_tomb.total_clears;
        let mut next = ActiveTombState::new(self.active_tomb.world_seed, site, run_idx, next_rev);
        next.run_counts = prev_counts;
        next.total_clears = prev_clears;
        next.active_inside = true;
        next.return_x_mm = meta.entrance_x_mm;
        next.return_z_mm = meta.entrance_z_mm + 2_400;

        self.player.mounted_horse_idx = None;
        self.player.x_mm = next.layout.entry_spawn_x_mm;
        self.player.z_mm = next.layout.entry_spawn_z_mm;
        self.player.elevation_mm = TOMB_FLOOR_Y_MM;
        self.player.vel_x_mm = 0;
        self.player.vel_y_mm = 0;
        self.player.vel_z_mm = 0;
        self.player.yaw_u16 = 49_152; // Facing North (-Z) straight into the subterranean tomb hall
        self.player.is_indoors = true;
        self.player.active_building = None;
        self.player.floor_level = 0;
        self.player.room_name_zh = "地宫玄关 · 归墟石龛";
        self.boss_telegraphs.clear();
        self.substance_pools.clear();
        self.active_tomb = next;

        self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.78);
        self.push_log(
            format!(
                "【无缝潜入地宫】{} · 第 {} 轮随机墓葬（头目：{}）",
                meta.name_zh,
                run_idx + 1,
                meta.boss_kind.profile().name_zh
            ),
            [0.32, 0.92, 0.78],
        );
        true
    }

    /// Seamlessly emerges from the Underground Tomb-City right outside its overworld secret archway.
    pub fn exit_tomb_dungeon(&mut self) -> bool {
        if !self.active_tomb.active_inside {
            return false;
        }
        let rx = self.active_tomb.return_x_mm;
        let rz = self.active_tomb.return_z_mm;
        self.active_tomb.active_inside = false;
        self.boss_telegraphs.clear();
        self.substance_pools.clear();
        let gy = self.scene.terrain_height_at(rx, rz, 0).0;
        self.player.x_mm = rx;
        self.player.z_mm = rz;
        self.player.elevation_mm = gy;
        self.player.vel_x_mm = 0;
        self.player.vel_y_mm = 0;
        self.player.vel_z_mm = 0;
        self.player.is_indoors = false;
        self.player.room_name_zh = self.scene.room_label_at(rx, rz).0;
        self.active_region = self.scene.region_at(rx, rz);
        self.emit_audio(SimAudioKind::StairStep, 0.0, 0.74);
        self.push_log("【重返地面】沿古墓密阶无缝回到大世界！", [0.74, 0.92, 0.84]);
        true
    }

    /// Deterministically increments `run_index` & regenerates a fresh PCG Tomb-City for repeatable farming!
    pub fn reset_active_tomb_dungeon(&mut self) -> bool {
        if !self.active_tomb.active_inside {
            return false;
        }
        let site = self.active_tomb.layout.site;
        let site_i = site as usize;
        self.active_tomb.run_counts[site_i] = self.active_tomb.run_counts[site_i].saturating_add(1);
        let new_run = self.active_tomb.run_counts[site_i];
        let ok = self.enter_tomb_site(site);
        if ok {
            self.push_log(
                format!(
                    "【归墟重铸】{} 刷新为第 {} 轮 PCG 迷宫（左右暗道重排 · 首领与珍宝再生 · 累计通关 {}）",
                    site.meta().name_zh,
                    new_run + 1,
                    self.active_tomb.total_clears
                ),
                [0.98, 0.82, 0.36],
            );
        }
        ok
    }

    fn open_tomb_cache(&mut self, ci: usize) {
        self.active_tomb.layout.chests[ci].opened = true;
        let is_epic = self.active_tomb.layout.chests[ci].is_secret_epic;
        let lbl = self.active_tomb.layout.chests[ci].label_zh;
        let (cx, cz) = (
            self.active_tomb.layout.chests[ci].x_mm,
            self.active_tomb.layout.chests[ci].z_mm,
        );
        let rng_stream = self.rng.stream(RngStreamId::Loot);
        let item = CraftedItem::drop_with_rng(is_epic, rng_stream, "地宫秘藏");
        let iname = item.name_zh.clone();
        if self.hero_build.stash_gear.len() >= 18 {
            self.hero_build.stash_gear.remove(0);
        }
        self.hero_build.stash_gear.push(item);
        self.hero_build.copper_wen =
            self.hero_build
                .copper_wen
                .saturating_add(if is_epic { 880 } else { 360 });
        if is_epic {
            self.active_tomb.secret_luck_bps = self.active_tomb.secret_luck_bps.saturating_add(250);
        }
        self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.88);
        self.emit_vfx(
            SimVfxKind::SubstanceReactionBurst,
            cx,
            TOMB_FLOOR_Y_MM + 420,
            cz,
            0,
            1_600,
            2,
            true,
            [0.98, 0.82, 0.30],
            [4.6, 3.4, 0.85],
        );
        self.push_log(
            format!("【启封地宫秘匣 · {lbl}】获【{iname}】！"),
            [0.98, 0.84, 0.38],
        );
    }

    /// M92 — Deterministic Seasonal Song Tavern Banquet & Culinary Tournament Reducer.
    pub fn apply_banquet_action(&mut self, action: u8) {
        let resolved = if action == 20 {
            match self.banquet_tournament.phase {
                crate::banquet_tournament::BanquetMatchPhase::Idle
                | crate::banquet_tournament::BanquetMatchPhase::Awarded => {
                    match self.active_region {
                        WorldRegionId::BianjingMetro => 1,
                        WorldRegionId::LinanWestLake => 2,
                        _ => 0,
                    }
                }
                crate::banquet_tournament::BanquetMatchPhase::Course1Appetizer => {
                    10 + self.banquet_tournament.venue.preferred_dishes()[0]
                }
                crate::banquet_tournament::BanquetMatchPhase::Course2MainDish => {
                    10 + self.banquet_tournament.venue.preferred_dishes()[1]
                }
                crate::banquet_tournament::BanquetMatchPhase::Course3TeaFinale => 13, // 建盏七汤点茶
            }
        } else {
            action
        };
        match resolved {
            0..=2 => {
                let venue = crate::banquet_tournament::BanquetVenueId::from_u8(resolved);
                let msg = self.banquet_tournament.open_tournament(venue);
                self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.78);
                self.push_log(msg, [0.98, 0.86, 0.44]);
            }
            10..=15 => {
                let dish_idx = resolved - 10;
                match self.banquet_tournament.serve_course(
                    dish_idx,
                    self.weather.season,
                    &mut self.culinary_mastery,
                    &self.gastronomy,
                    &self.companion_squad,
                    &mut self.rng,
                ) {
                    Ok((course_log, final_out)) => {
                        self.emit_audio(SimAudioKind::CookSizzle, 0.0, 0.76);
                        self.push_log(course_log, [0.96, 0.84, 0.46]);
                        if let Some(out) = final_out {
                            self.hero_build.copper_wen =
                                self.hero_build.copper_wen.saturating_add(out.copper_prize);
                            self.player.hp = self.player.max_hp;
                            self.player.qi_x10 = self.player.max_qi_x10;
                            self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.92);
                            self.push_log(out.log_zh, [1.0, 0.90, 0.42]);
                            self.bounty_board.note_matching_activity(
                                crate::bounty_board::BountyKind::ImperialBanquetOrder,
                            );
                            let _ = self.living_campaign.advance_active_objective(
                                crate::living_campaign::ObjectiveKind::Culinary,
                                1,
                            );
                        }
                    }
                    Err(err) => self.push_log(err, [0.94, 0.48, 0.36]),
                }
            }
            _ => {}
        }
    }

    /// M95 — Deterministic Imperial Bounty & Merchant Guild Commission Board Reducer.
    pub fn apply_bounty_action(&mut self, action: u8) {
        let resolved = if action == 40 {
            if let Some(i) = self
                .bounty_board
                .contracts
                .iter()
                .position(|c| c.status == crate::bounty_board::BountyStatus::ReadyToClaim)
            {
                20 + i as u8
            } else if let Some(i) = self
                .bounty_board
                .contracts
                .iter()
                .position(|c| c.status == crate::bounty_board::BountyStatus::Active)
            {
                10 + i as u8
            } else {
                0
            }
        } else {
            action
        };
        match resolved {
            0..=3 => {
                let out = self.bounty_board.accept_slot(usize::from(resolved));
                if out.changed {
                    let c = self.bounty_board.contracts[usize::from(resolved)];
                    self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.72);
                    self.push_log(
                        format!(
                            "[Bounty · 御榜] Accepted {} ({}) -> {} ({}w)",
                            c.kind.name_en(),
                            c.kind.name_zh(),
                            c.target_region.name_en(),
                            c.reward_wen
                        ),
                        [0.95, 0.84, 0.46],
                    );
                }
            }
            10..=13 => {
                let slot = usize::from(resolved - 10);
                let out = self.bounty_board.record_progress(slot, 1);
                if out.changed {
                    let c = self.bounty_board.contracts[slot];
                    self.emit_audio(SimAudioKind::ClueInspect, 0.0, 0.70);
                    self.push_log(
                        format!(
                            "[Bounty · 御榜] {} ({}/{}) - {}",
                            c.kind.name_en(),
                            c.progress_cur,
                            c.progress_req,
                            out.status_msg_en
                        ),
                        [0.62, 0.88, 0.74],
                    );
                }
            }
            20..=23 => {
                let slot = usize::from(resolved - 20);
                let out = self.bounty_board.claim_slot(slot, &mut self.rng);
                if out.changed {
                    self.hero_build.copper_wen =
                        self.hero_build.copper_wen.saturating_add(out.credited_wen);
                    self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.92);
                    self.push_log(
                        format!(
                            "[Bounty Claimed · 领赏] +{} Wen · +{}% Guild Rep (Total {} Completed)",
                            out.credited_wen,
                            out.credited_rep_bps / 100,
                            self.bounty_board.completed_total
                        ),
                        [1.0, 0.88, 0.40],
                    );
                    let _ = self
                        .living_campaign
                        .advance_active_objective(crate::living_campaign::ObjectiveKind::Trade, 1);
                }
            }
            30 => {
                let refreshed = self.bounty_board.refresh_open_slots(&mut self.rng);
                if refreshed > 0 {
                    self.emit_audio(SimAudioKind::PageFlip, 0.0, 0.75);
                    self.push_log(
                        format!(
                            "[Bounty Board · 换榜] Refreshed {refreshed} open warrants (Epoch #{})",
                            self.bounty_board.board_refresh_epoch
                        ),
                        [0.86, 0.80, 0.62],
                    );
                }
            }
            _ => {}
        }
    }

    /// M90 — Deterministic Song Culinary Mastery 4-Stage Interactive Wok-Cooking & Tasting Reducer.
    pub fn apply_culinary_action(&mut self, action: u8) {
        let resolved = if action == 20 {
            match self.culinary_mastery.stage {
                crate::culinary_mastery::CulinaryStage::Idle => {
                    (self.culinary_mastery.sessions_completed_total as u8) % 6
                }
                crate::culinary_mastery::CulinaryStage::PrepIngredients
                | crate::culinary_mastery::CulinaryStage::WokHeatControl => 10,
                crate::culinary_mastery::CulinaryStage::GlazeAndPlate => 11,
                crate::culinary_mastery::CulinaryStage::PatronTasting => 12,
            }
        } else {
            action
        };
        match resolved {
            0..=5 => match self
                .culinary_mastery
                .start_prep(resolved, &mut self.gastronomy)
            {
                Ok(msg) => {
                    self.emit_audio(SimAudioKind::CookSizzle, 0.0, 0.72);
                    self.push_log(msg, [0.96, 0.84, 0.44]);
                }
                Err(err) => self.push_log(err, [0.94, 0.48, 0.36]),
            },
            10 => match self.culinary_mastery.commit_heat_control() {
                Ok(msg) => {
                    self.emit_audio(SimAudioKind::CookSizzle, 0.0, 0.86);
                    self.emit_vfx(
                        SimVfxKind::ChargeStageGlint,
                        self.player.x_mm,
                        self.player.elevation_mm + 950,
                        self.player.z_mm,
                        self.player.yaw_u16,
                        950,
                        1,
                        true,
                        [0.98, 0.74, 0.24],
                        [2.4, 1.7, 0.55],
                    );
                    self.push_log(msg, [0.98, 0.78, 0.32]);
                }
                Err(err) => self.push_log(err, [0.94, 0.48, 0.36]),
            },
            11 => match self
                .culinary_mastery
                .commit_glaze_and_plate(&self.gastronomy)
            {
                Ok(msg) => {
                    self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.68);
                    self.push_log(msg, [0.58, 0.92, 0.84]);
                }
                Err(err) => self.push_log(err, [0.94, 0.48, 0.36]),
            },
            12 => match self
                .culinary_mastery
                .complete_patron_tasting(&mut self.gastronomy, &mut self.rng)
            {
                Ok(out) => {
                    self.hero_build.copper_wen =
                        self.hero_build.copper_wen.saturating_add(out.copper_earned);
                    self.player.qi_x10 =
                        (self.player.qi_x10 + out.hero_qi_bonus_x10).min(self.player.max_qi_x10);
                    self.player.hp = self.player.max_hp;
                    self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.88);
                    self.emit_vfx(
                        SimVfxKind::ChargeStageGlint,
                        self.player.x_mm,
                        self.player.elevation_mm + 950,
                        self.player.z_mm,
                        self.player.yaw_u16,
                        1_050,
                        1,
                        true,
                        [0.98, 0.84, 0.34],
                        [2.4, 1.85, 0.6],
                    );
                    self.push_log(out.log_zh, [0.98, 0.88, 0.42]);
                    let _ = self.living_campaign.advance_active_objective(
                        crate::living_campaign::ObjectiveKind::Culinary,
                        1,
                    );
                }
                Err(err) => self.push_log(err, [0.94, 0.48, 0.36]),
            },
            _ => {}
        }
    }

    /// M80/M81 — Auto-awaken the matching Legend Boss once all 3 vanguard guards of an active lair fall.
    fn maybe_auto_awaken_legend_boss_on_vanguard_clear(&mut self) {
        let Some(lair_u8) = self.squads_lairs.active_lair else {
            return;
        };
        let bit = 1u8 << (lair_u8.min(7));
        if (self.lair_vanguard_boss_triggered_mask & bit) != 0 {
            return;
        }
        let any_alive = self
            .squads_lairs
            .guards
            .iter()
            .any(|g| g.lair_idx == lair_u8 && g.alive());
        if any_alive || self.wuxia_gauntlet.active_boss().is_some() {
            return;
        }
        let kind = crate::wuxia_boss_gauntlet::WuxiaLegendBossId::from_u8(lair_u8);
        self.lair_vanguard_boss_triggered_mask |= bit;
        let ((_hx, _hz, _), _msg, rgb) = self.wuxia_gauntlet.start_duel(kind);
        let (bx, bz) = self
            .wuxia_gauntlet
            .active_boss()
            .map_or((self.player.x_mm, self.player.z_mm - 4_200), |b| {
                (b.x_mm, b.z_mm)
            });
        let ground_b = self.scene.terrain_height_at(bx, bz, 45_000).0;
        if let Some(b) = self.wuxia_gauntlet.active_boss_mut() {
            b.elevation_mm = ground_b;
        }
        self.emit_audio(SimAudioKind::DragonRoar, 0.0, 0.98);
        self.emit_vfx(
            SimVfxKind::QiEmpowerDome,
            bx,
            ground_b + 160,
            bz,
            0,
            5_600,
            2,
            true,
            rgb,
            [rgb[0] * 4.5, rgb[1] * 4.5, rgb[2] * 4.5],
        );
        self.push_log(
            format!(
                "【前哨肃清 · 宗师现身】{} 亲临战阵！（{}）",
                kind.name_zh(),
                kind.tier_badge()
            ),
            rgb,
        );
    }

    /// M105 — Deterministic Living Campaign & 23-Circuit Crisis reducer handler.
    pub fn apply_living_campaign_action(&mut self, act: LivingCampaignIntent) {
        use crate::living_campaign::{
            CAMPAIGN_CHAPTERS, CampaignAction, CrisisKind, CrisisReliefAction, ObjectiveKind,
            apply_campaign_action,
        };
        match act {
            LivingCampaignIntent::StartChapter(ch) => {
                if apply_campaign_action(
                    &mut self.living_campaign.biopic,
                    CampaignAction::StartChapter { chapter_id: ch },
                )
                .is_ok()
                {
                    let spec = &CAMPAIGN_CHAPTERS[usize::from(ch)];
                    let _ = self
                        .living_campaign
                        .record_region_visit(self.active_region as u8);
                    self.emit_audio(SimAudioKind::StarChartChime, 0.0, 0.80);
                    self.push_log(
                        format!("【大宋列传启卷】{} 已开启！", spec.title_zh),
                        [0.98, 0.86, 0.44],
                    );
                }
            }
            LivingCampaignIntent::VisitRegion(region_id) => {
                if apply_campaign_action(
                    &mut self.living_campaign.biopic,
                    CampaignAction::VisitRegion { region_id },
                )
                .is_ok()
                {
                    self.emit_audio(SimAudioKind::ClueInspect, 0.0, 0.64);
                }
            }
            LivingCampaignIntent::AdvanceObjective {
                chapter_id,
                kind_u8,
                delta,
            } => {
                let kind = match kind_u8 {
                    0 => ObjectiveKind::Culinary,
                    1 => ObjectiveKind::Trade,
                    _ => ObjectiveKind::Martial,
                };
                if apply_campaign_action(
                    &mut self.living_campaign.biopic,
                    CampaignAction::AdvanceObjective {
                        chapter_id,
                        kind,
                        delta,
                    },
                )
                .is_ok()
                {
                    self.emit_audio(SimAudioKind::ClueInspect, 0.0, 0.72);
                    self.push_log(
                        format!(
                            "【列传志业推进】第{}章 · {} +{}",
                            chapter_id + 1,
                            kind.label_zh(),
                            delta
                        ),
                        [0.58, 0.92, 0.82],
                    );
                }
            }
            LivingCampaignIntent::CompleteChapter(chapter_id) => {
                if let Ok(receipt) = apply_campaign_action(
                    &mut self.living_campaign.biopic,
                    CampaignAction::CompleteChapter { chapter_id },
                ) {
                    let copper = receipt.copper_awarded_wen.min(u64::from(u32::MAX)) as u32;
                    self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(copper);
                    self.biopic.reputation_fame = self
                        .biopic
                        .reputation_fame
                        .saturating_add(receipt.reputation_awarded);
                    let spec = &CAMPAIGN_CHAPTERS[usize::from(chapter_id)];
                    self.emit_audio(SimAudioKind::StarChartChime, 0.0, 0.96);
                    self.push_log(
                        format!(
                            "【列传功成】{} 圆满！获「{}」+{copper}文 +{}声望",
                            spec.title_zh, spec.reward.heirloom_name_zh, receipt.reputation_awarded
                        ),
                        [1.0, 0.88, 0.36],
                    );
                }
            }
            LivingCampaignIntent::TriggerCrisis {
                circuit_id,
                kind_u8,
                severity_bps,
            } => {
                let kind = match kind_u8 % 4 {
                    0 => CrisisKind::YellowRiverFlood,
                    1 => CrisisKind::DroughtFamine,
                    2 => CrisisKind::SaltSmugglingRing,
                    _ => CrisisKind::BorderEmbargo,
                };
                if self
                    .living_campaign
                    .crisis
                    .trigger_crisis(circuit_id, kind, severity_bps)
                    .is_ok()
                {
                    self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.84);
                    self.push_log(
                        format!(
                            "【二十三路急报】{} 爆发{}（烈度{}%）",
                            jianghu_world::SONG_CIRCUITS[usize::from(circuit_id)].name_zh,
                            kind.label_zh(),
                            severity_bps / 100
                        ),
                        [0.98, 0.54, 0.32],
                    );
                }
            }
            LivingCampaignIntent::DeliverRelief {
                circuit_id,
                grain_units,
                salt_units,
                smuggling_arrests,
                copper_settlement_wen,
            } => {
                let action = CrisisReliefAction {
                    circuit_id,
                    grain_units,
                    salt_units,
                    smuggling_arrests,
                    copper_settlement_wen,
                };
                if let Ok(receipt) = self.living_campaign.crisis.apply_crisis_relief(action) {
                    let copper = receipt.copper_paid_wen.min(u64::from(u32::MAX)) as u32;
                    self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(copper);
                    self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.90);
                    let status = if receipt.crisis_fully_resolved {
                        "灾情已平"
                    } else {
                        "烈度显著回落"
                    };
                    self.push_log(
                        format!(
                            "【路域赈济】{} {}（{}% → {}%）· 结算官银 {}文",
                            jianghu_world::SONG_CIRCUITS[usize::from(circuit_id)].name_zh,
                            status,
                            receipt.old_severity_bps / 100,
                            receipt.new_severity_bps / 100,
                            copper
                        ),
                        [0.46, 0.94, 0.72],
                    );
                    let _ = self
                        .living_campaign
                        .advance_active_objective(ObjectiveKind::Trade, 1);
                }
            }
            LivingCampaignIntent::LoadReliefCaravan {
                grain_units,
                salt_units,
            } => {
                if self
                    .living_campaign
                    .crisis
                    .load_player_caravan(u64::from(grain_units), u64::from(salt_units))
                {
                    self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.70);
                    self.push_log(
                        format!(
                            "【官仓调拨】赈灾商队装载官粮 {grain_units}石 · 官盐 {salt_units}引"
                        ),
                        [0.88, 0.84, 0.56],
                    );
                }
            }
            LivingCampaignIntent::StepCrisisPropagation => {
                let spread = self
                    .living_campaign
                    .crisis
                    .step_crisis_propagation(&mut self.rng);
                self.living_campaign.last_propagation_tick = self.tick;
                if spread > 0 {
                    self.push_log(
                        format!("【灾情扩散】新波及 {spread} 路商道"),
                        [0.98, 0.60, 0.34],
                    );
                }
            }
        }
    }

    /// M106 — Deterministic Outer Wave 4–5B Frontier Bosses & Secret Crypts reducer handler.
    pub fn apply_outer_boss_crypt_action(&mut self, act: OuterBossCryptIntent) {
        let specs = outer_boss_crypt_specs();
        match act {
            OuterBossCryptIntent::EngageBoss(idx) => {
                if let Some(b) = self.outer_bosses_crypts.engage_boss(idx) {
                    let (bx, bz, by, counter_zh) =
                        (b.x_mm, b.z_mm, b.elev_mm, b.active_counter.label_zh());
                    let spec = &specs[usize::from(idx)].boss;
                    self.emit_audio(SimAudioKind::DragonRoar, 0.0, 0.94);
                    self.emit_vfx(
                        SimVfxKind::QiEmpowerDome,
                        bx,
                        by + 200,
                        bz,
                        0,
                        5_200,
                        2,
                        true,
                        [0.98, 0.52, 0.24],
                        [4.6, 2.2, 0.8],
                    );
                    self.push_log(
                        format!(
                            "【外域首领战】{} 现身！（{} · 破招：{}）",
                            spec.title_zh, spec.menpai_style_zh, counter_zh
                        ),
                        [1.0, 0.66, 0.30],
                    );
                }
            }
            OuterBossCryptIntent::StrikeActiveBoss {
                damage,
                poise_damage,
                counter_match,
            } => {
                self.apply_outer_boss_melee_hit(damage, poise_damage, counter_match);
            }
            OuterBossCryptIntent::DiscoverCrypt(idx) => {
                if usize::from(idx) < specs.len() {
                    let newly = self.outer_bosses_crypts.discover_crypt(idx);
                    let c = &specs[usize::from(idx)].crypt;
                    self.emit_audio(SimAudioKind::StarChartChime, 0.0, 0.88);
                    self.push_log(
                        if newly {
                            format!(
                                "【隐秘暗窟现世 · {}】触发「{}」，{} 入口石门轰然洞开！",
                                c.trigger.label_zh(),
                                c.trigger_clue_zh,
                                c.name_zh
                            )
                        } else {
                            format!("【暗窟已启】{} 随时可潜入探秘", c.name_zh)
                        },
                        [0.36, 0.94, 0.82],
                    );
                }
            }
            OuterBossCryptIntent::EnterCrypt(idx) => {
                let i = usize::from(idx);
                if i >= self.outer_bosses_crypts.crypts.len() {
                    return;
                }
                if !self.outer_bosses_crypts.crypts[i].discovered {
                    self.push_log("【暗窟未启】须先解开地表机关方可潜入！", [0.96, 0.62, 0.34]);
                    return;
                }
                self.outer_bosses_crypts.return_x_mm = self.player.x_mm;
                self.outer_bosses_crypts.return_z_mm = self.player.z_mm;
                self.outer_bosses_crypts.return_elev_mm = self.player.elevation_mm;
                self.outer_bosses_crypts.active_crypt_idx = Some(idx);
                self.outer_bosses_crypts.active_crypt_room_idx = 0;
                let cspec = &specs[i].crypt;
                let layout =
                    jianghu_world::outer_bosses_crypts::build_outer_crypt_walk_layout(cspec);
                let (sx, sy, sz) = layout.spawn_point_mm();
                if let Some(hi) = self.player.mounted_horse_idx.take()
                    && let Some(horse) = self.horse_mounts.get_mut(hi as usize)
                {
                    horse.speed_mm_s = 0;
                    horse.y_mm = self.scene.ground_height_mm(horse.x_mm, horse.z_mm);
                }
                self.player.x_mm = sx;
                self.player.z_mm = sz;
                self.player.elevation_mm = sy;
                self.player.vel_x_mm = 0;
                self.player.vel_y_mm = 0;
                self.player.vel_z_mm = 0;
                self.player.on_rooftop = false;
                self.player.active_building = None;
                self.player.floor_level = 0;
                self.player.is_indoors = true;
                self.player.room_name_zh = cspec
                    .rooms
                    .first()
                    .map_or("外域暗窟前室", |r| r.name_zh.as_str());
                self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.82);
                self.push_log(
                    format!(
                        "【潜入外域暗窟】{}（深 {}m · {} 间地宫室）",
                        cspec.name_zh,
                        cspec.underground_depth_mm / 1_000,
                        cspec.rooms.len()
                    ),
                    [0.34, 0.92, 0.84],
                );
            }
            OuterBossCryptIntent::SmashCryptProp => {
                let Some(idx) = self.outer_bosses_crypts.active_crypt_idx else {
                    return;
                };
                let smashed = {
                    let c = &mut self.outer_bosses_crypts.crypts[usize::from(idx)];
                    if c.props_broken_count < c.total_props {
                        c.props_broken_count = c.props_broken_count.saturating_add(1);
                        Some((c.props_broken_count, c.total_props))
                    } else {
                        None
                    }
                };
                if let Some((broken, total)) = smashed {
                    self.outer_bosses_crypts.total_crypt_props_broken = self
                        .outer_bosses_crypts
                        .total_crypt_props_broken
                        .saturating_add(1);
                    self.emit_audio(SimAudioKind::PropBreak(PropMaterial::Ceramic), 0.0, 0.82);
                    self.push_log(
                        format!("【暗窟器物碎裂】已击碎 {broken}/{total} 件物理机关器物"),
                        [0.98, 0.76, 0.36],
                    );
                }
            }
            OuterBossCryptIntent::AdvanceCryptRoom => {
                let Some(idx) = self.outer_bosses_crypts.active_crypt_idx else {
                    return;
                };
                let i = usize::from(idx);
                let room_idx = self.outer_bosses_crypts.active_crypt_room_idx;
                let cspec = &specs[i].crypt;
                let room_props = cspec
                    .rooms
                    .get(usize::from(room_idx))
                    .map_or(2u16, |r| r.destructible_props.len() as u16);
                let (add_props, room_count, was_cleared) = {
                    let c = &mut self.outer_bosses_crypts.crypts[i];
                    c.rooms_cleared_mask |= 1u8 << (room_idx.min(7));
                    let add_props =
                        room_props.min(c.total_props.saturating_sub(c.props_broken_count));
                    c.props_broken_count = c.props_broken_count.saturating_add(add_props);
                    (add_props, c.room_count, c.cleared)
                };
                self.outer_bosses_crypts.total_crypt_props_broken = self
                    .outer_bosses_crypts
                    .total_crypt_props_broken
                    .saturating_add(u32::from(add_props));
                let next_room = room_idx.saturating_add(1);
                if next_room < room_count {
                    self.outer_bosses_crypts.active_crypt_room_idx = next_room;
                    let layout =
                        jianghu_world::outer_bosses_crypts::build_outer_crypt_walk_layout(cspec);
                    if let Some((rx, ry, rz)) = layout.room_center_mm(usize::from(next_room)) {
                        self.player.x_mm = rx;
                        self.player.elevation_mm = ry;
                        self.player.z_mm = rz;
                        self.player.vel_x_mm = 0;
                        self.player.vel_y_mm = 0;
                        self.player.vel_z_mm = 0;
                    }
                    self.player.room_name_zh = cspec
                        .rooms
                        .get(usize::from(next_room))
                        .map_or("暗窟深室", |r| r.name_zh.as_str());
                    self.emit_audio(SimAudioKind::ClueInspect, 0.0, 0.80);
                    self.push_log(
                        format!(
                            "【暗窟深入】踏入第 {}/{} 室 · {}",
                            next_room + 1,
                            room_count,
                            self.player.room_name_zh
                        ),
                        [0.44, 0.94, 0.82],
                    );
                } else if !was_cleared {
                    self.outer_bosses_crypts.crypts[i].cleared = true;
                    self.outer_bosses_crypts.crypts_cleared_mask |= 1u16 << (idx.min(15));
                    self.outer_bosses_crypts.total_crypt_clears = self
                        .outer_bosses_crypts
                        .total_crypt_clears
                        .saturating_add(1);
                    let loot_rng = self.rng.stream(RngStreamId::Loot);
                    let bonus = loot_rng.range_i32(420, 960) as u32;
                    let item = CraftedItem::drop_with_rng(true, loot_rng, "外域暗窟秘藏");
                    if self.hero_build.stash_gear.len() >= jianghu_core::MAX_STASH_GEAR {
                        self.hero_build.stash_gear.remove(0);
                    }
                    self.hero_build.stash_gear.push(item);
                    self.hero_build.copper_wen =
                        self.hero_build.copper_wen.saturating_add(600 + bonus);
                    self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.96);
                    self.push_log(
                        format!(
                            "【暗窟通关】{} 秘藏已启 · 获 {}文！可沿「{}」归返地表",
                            cspec.name_zh,
                            600 + bonus,
                            cspec.exit_shortcut_label_zh
                        ),
                        [1.0, 0.88, 0.36],
                    );
                }
            }
            OuterBossCryptIntent::ExitCrypt => {
                let Some(idx) = self.outer_bosses_crypts.active_crypt_idx.take() else {
                    return;
                };
                self.outer_bosses_crypts.active_crypt_room_idx = 0;
                let rx = self.outer_bosses_crypts.return_x_mm;
                let rz = self.outer_bosses_crypts.return_z_mm;
                let ry = self.outer_bosses_crypts.return_elev_mm;
                self.player.x_mm = rx;
                self.player.z_mm = rz;
                self.player.elevation_mm = ry;
                self.player.vel_x_mm = 0;
                self.player.vel_y_mm = 0;
                self.player.vel_z_mm = 0;
                self.player.is_indoors = false;
                self.player.room_name_zh = self.scene.room_label_at(rx, rz).0;
                let cspec = &specs[usize::from(idx)].crypt;
                self.emit_audio(SimAudioKind::StairStep, 0.0, 0.78);
                self.push_log(
                    format!(
                        "【捷径归返】沿「{}」重回地面！",
                        cspec.exit_shortcut_label_zh
                    ),
                    [0.72, 0.92, 0.84],
                );
            }
        }
    }

    fn apply_outer_boss_melee_hit(
        &mut self,
        damage: i32,
        poise_damage: i32,
        counter_match: bool,
    ) -> bool {
        let Some((idx, dealt, phase_shifted, defeated_now)) = self
            .outer_bosses_crypts
            .damage_active_boss(damage, poise_damage, counter_match)
        else {
            return false;
        };
        let specs = outer_boss_crypt_specs();
        let spec = &specs[usize::from(idx)].boss;
        let (bx, by, bz, phase) = {
            let b = &self.outer_bosses_crypts.bosses[usize::from(idx)];
            (b.x_mm, b.elev_mm, b.z_mm, b.phase)
        };
        self.player.combo_hits = self.player.combo_hits.saturating_add(1);
        self.player.combo_timer = 210;
        self.grant_rage_bps(if counter_match { 900 } else { 420 });
        self.emit_damage_popup(
            bx,
            by + 2_200,
            bz,
            dealt,
            if counter_match {
                DamagePopupKind::Melt
            } else {
                DamagePopupKind::Normal
            },
        );
        self.emit_audio(
            if counter_match {
                SimAudioKind::SeeThroughBoom
            } else {
                SimAudioKind::HitImpact
            },
            0.0,
            0.94,
        );
        if phase_shifted && !defeated_now {
            self.screen_shake_bps = self.screen_shake_bps.max(5_200);
            self.push_log(
                format!("【首领变阵】{} 踏入第 {} 阶段！", spec.title_zh, phase),
                [1.0, 0.54, 0.24],
            );
        }
        if defeated_now {
            let tier = u32::from(spec.loot_drop_tier.clamp(1, 5));
            let copper = 600 + tier * 250;
            self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(copper);
            self.raid_clears = self.raid_clears.saturating_add(1);
            if self.hero_build.treasures.len() < 36 {
                self.hero_build.treasures.push(TreasureRelic {
                    name_zh: spec.unique_relic_zh.as_str(),
                    provenance_zh: "外域十城首领",
                    rarity: if tier >= 4 {
                        ItemRarity::Mythic
                    } else {
                        ItemRarity::Epic
                    },
                    value_wen: 1_500 + tier * 600,
                });
            }
            self.recompute_hero_stats();
            self.bounty_board
                .note_matching_activity(crate::bounty_board::BountyKind::TombBossBounty);
            let _ = self
                .living_campaign
                .advance_active_objective(crate::living_campaign::ObjectiveKind::Martial, 1);
            self.emit_audio(SimAudioKind::StarChartChime, 0.0, 1.0);
            self.push_log(
                format!(
                    "【斩将克敌】击败外域首领「{}」· 获「{}」+ {copper}文！",
                    spec.title_zh, spec.unique_relic_zh
                ),
                [1.0, 0.88, 0.34],
            );
        }
        true
    }

    /// M110 — Pure deterministic reducer applying branching Guoman story choices inside `SimWorld::step`.
    pub fn apply_story_choice(&mut self, sc: StoryChoiceIntent) {
        use crate::living_campaign::ObjectiveKind;
        let ledger = &mut self.story_ledger;
        ledger.resolved_encounters_mask |= 1u32 << (sc.encounter_idx & 31);
        ledger.choices_made_total = ledger.choices_made_total.saturating_add(1);
        ledger.total_reputation_delta = ledger
            .total_reputation_delta
            .saturating_add(i32::from(sc.reputation_delta));
        ledger.last_encounter_id = sc.encounter_idx;
        ledger.last_choice_idx = sc.choice_idx;
        ledger.last_outcome = sc.outcome;
        let flag_bit = (sc.outcome as u8).min(63);
        ledger.outcome_flags_mask |= 1u64 << flag_bit;

        if sc.reputation_delta > 0 {
            let delta_u32 = sc.reputation_delta as u32;
            self.biopic.reputation_fame = self.biopic.reputation_fame.saturating_add(delta_u32);
            self.living_campaign.biopic.total_reputation = self
                .living_campaign
                .biopic
                .total_reputation
                .saturating_add(delta_u32);
        }

        match sc.outcome {
            StoryOutcomeKind::M105Ch1CulinaryOath => {
                self.living_campaign.ensure_chapter_started(0);
                let _ = self
                    .living_campaign
                    .record_region_visit(WorldRegionId::QingheTown as u8);
                let _ = self
                    .living_campaign
                    .advance_active_objective(ObjectiveKind::Culinary, 1);
                self.culinary_mastery.tavern_reputation_bps = self
                    .culinary_mastery
                    .tavern_reputation_bps
                    .saturating_add(250)
                    .min(10_000);
            }
            StoryOutcomeKind::M105Ch1MartialOath => {
                self.living_campaign.ensure_chapter_started(0);
                let _ = self
                    .living_campaign
                    .record_region_visit(WorldRegionId::QingheTown as u8);
                let _ = self
                    .living_campaign
                    .advance_active_objective(ObjectiveKind::Martial, 1);
                self.grant_rage_bps(1_500);
            }
            StoryOutcomeKind::M105Ch1TradeOath => {
                self.living_campaign.ensure_chapter_started(0);
                let _ = self
                    .living_campaign
                    .record_region_visit(WorldRegionId::QingheTown as u8);
                let _ = self
                    .living_campaign
                    .advance_active_objective(ObjectiveKind::Trade, 1);
                self.bounty_board.guild_reputation_bps = self
                    .bounty_board
                    .guild_reputation_bps
                    .saturating_add(250)
                    .min(10_000);
            }
            StoryOutcomeKind::M106JianmenBlastOpen
            | StoryOutcomeKind::M106JianmenStrengthOpen
            | StoryOutcomeKind::M106JianmenBearOpen => {
                // JianmenPass is index 1 in `OUTER_WAVE4_5B_REGIONS`.
                if let Some(j_idx) = self
                    .outer_bosses_crypts
                    .index_for_region(WorldRegionId::JianmenPass)
                {
                    let _ = self.outer_bosses_crypts.discover_crypt(j_idx);
                }
                if sc.outcome == StoryOutcomeKind::M106JianmenBearOpen {
                    for m in &mut self.companion_squad.members {
                        m.affinity_bps = m.affinity_bps.saturating_add(300).min(10_000);
                    }
                }
            }
            StoryOutcomeKind::M106YueluBellOpen
            | StoryOutcomeKind::M106YueluMirrorOpen
            | StoryOutcomeKind::M106YueluShortcutOpen => {
                // HengshanYuelu is index 0 in `OUTER_WAVE4_5B_REGIONS`.
                if let Some(y_idx) = self
                    .outer_bosses_crypts
                    .index_for_region(WorldRegionId::HengshanYuelu)
                {
                    let _ = self.outer_bosses_crypts.discover_crypt(y_idx);
                }
                self.player.qi_x10 = (self.player.qi_x10 + 180).min(self.player.max_qi_x10);
            }
            StoryOutcomeKind::Deferred | StoryOutcomeKind::Custom => {}
        }

        self.emit_audio(
            if sc.reputation_delta > 0 {
                SimAudioKind::StarChartChime
            } else {
                SimAudioKind::PageFlip
            },
            0.0,
            0.76,
        );
        let msg = if sc.reputation_delta > 0 {
            format!(
                "【绘卷抉择】{}（+{} 声望）",
                sc.outcome.summary_zh(),
                sc.reputation_delta
            )
        } else {
            format!("【绘卷抉择】{}", sc.outcome.summary_zh())
        };
        self.push_log(msg, [0.32, 0.88, 0.84]);
    }

    /// ADV-04: Advances non-combat ambient timers during melee hitstop so canal vessels,
    /// solar clock, debris physics, and visual flashes never globally stutter when a strike lands.
    fn step_ambient_during_hitstop(&mut self) {
        for boat in &mut self.cruising_boats {
            boat.x_mm += ((i64::from(boat.vx_mm_s) * i64::from(DT_60HZ_Q16)) >> 16) as i32;
            if boat.x_mm > 94_000 {
                boat.x_mm = -94_000;
            } else if boat.x_mm < -94_000 {
                boat.x_mm = 94_000;
            }
            boat.phase_u16 = boat.phase_u16.wrapping_add(310);
        }
        if self.tick.is_multiple_of(4) {
            self.solar_hour_bps = self.solar_hour_bps.saturating_add(1);
            if self.solar_hour_bps >= 10_000 {
                self.solar_hour_bps = 0;
                self.day_count = self.day_count.saturating_add(1);
            }
        }
        self.player.dc_flash_ticks = self.player.dc_flash_ticks.saturating_sub(1);
        self.player.window_breach_flash = self.player.window_breach_flash.saturating_sub(1);
        if self.prop_hit_flash_ticks > 0 {
            self.prop_hit_flash_ticks -= 1;
            for p in &mut self.scene.props {
                p.hit_flash = p.hit_flash.saturating_sub(1);
            }
        }
        self.step_debris();
    }

    /// M49 — Executes the full offline 8-invariant examination audit against this world's root seed.
    pub fn run_full_m49_narrative_exam_audit(
        &self,
    ) -> crate::narrative_exam::NarrativeLifeExamReport {
        crate::narrative_exam::run_m49_narrative_life_exam(self.rng.root_seed())
    }

    /// M49 — Pure deterministic reducer sitting the Imperial Narrative Examination at an Academy / Exam Hall.
    /// Grades all 8 live cross-system invariants (`crate::narrative_exam::EXAM_INVARIANT_COUNT`),
    /// updates title standing, and grants deterministic first-visit stipend & title-promotion reputation.
    pub fn apply_narrative_exam_action(&mut self, venue_arg: u8) {
        let venue = if venue_arg == 255 {
            NarrativeExamVenue::for_region(self.active_region)
        } else {
            NarrativeExamVenue::from_u8(venue_arg)
        };
        let total = crate::narrative_exam::EXAM_INVARIANT_COUNT;

        // Evaluate all 8 live Northern Song cross-system invariants mapped 1:1 to M49 `narrative_exam.rs`:
        let c1_living = self.desiring_decisions.iter().all(|d| d.commonsense_valid);
        let c2_det = self.desiring_residents.len() == crate::life_sim::LIVING_RESIDENT_COUNT
            && self.tick >= 1;
        let c3_dignity = self.crime_heat_bps < 7_500 && self.festivals.cultural_uplift_bps > 0;
        let c4_ontology = self.ontology_supply.raw_stock.len() >= 12
            && self.ontology_supply.inter_stock.len() >= 10
            && self.ontology_supply.finished_stock.len() >= 48;
        let c5_zero_bullwhip = self.ontology_supply.total_bullwhip_overshoots == 0;
        let c6_biopic_story = self.story_ledger.choices_made_total > 0
            || self.biopic.frontiers_conquered_mask > 0
            || !self.biopic.epiphanies.is_empty()
            || self.biopic.current_act != jianghu_core::BiopicActId::VillageHearthAwakening
            || self
                .gastronomy
                .crafted_creations
                .iter()
                .any(|c| c.cook_name_zh == "行者亲烹")
            || self.culinary_mastery.sessions_completed_total > 0;
        let c7_conservation = self
            .living_campaign
            .crisis
            .check_conservation()
            .all_conserved
            && self.survey_runtime.current_day_wage_wen >= self.survey_runtime.current_rice_dou_wen;
        let c8_closure = c1_living
            && c2_det
            && c3_dignity
            && c4_ontology
            && c5_zero_bullwhip
            && c6_biopic_story
            && c7_conservation;

        let checks = [
            c1_living,
            c2_det,
            c3_dignity,
            c4_ontology,
            c5_zero_bullwhip,
            c6_biopic_story,
            c7_conservation,
            c8_closure,
        ];
        let mut mask = 0u8;
        for (bit, &ok) in checks.iter().enumerate() {
            if ok {
                mask |= 1u8 << bit;
            }
        }
        let passed = mask.count_ones() as u8;
        let score_bps = ((u32::from(passed) * 10_000) / (total as u32).max(1)) as u16;
        let new_title = NarrativeExamTitle::from_passed_count(passed);
        let venue_bit = 1u8 << (venue as u8);
        let first_venue_visit = (self.narrative_exam.venues_completed_mask & venue_bit) == 0;
        let prev_title_rank = self.narrative_exam.title_rank;

        let mut hb = StateHash::builder();
        hb.bytes(b"jianghu.m49.live_exam")
            .u64(self.rng.root_seed())
            .u64(self.tick)
            .u8(venue as u8)
            .u8(mask)
            .u32(self.story_ledger.choices_made_total)
            .u32(self.biopic.reputation_fame);
        let digest = hb.finish();
        let hash_lo = u64::from_le_bytes([
            digest.0[0],
            digest.0[1],
            digest.0[2],
            digest.0[3],
            digest.0[4],
            digest.0[5],
            digest.0[6],
            digest.0[7],
        ]);

        let exam = &mut self.narrative_exam;
        exam.passed_invariants_mask = mask;
        exam.latest_score_bps = score_bps;
        exam.best_score_bps = exam.best_score_bps.max(score_bps);
        exam.exams_completed = exam.exams_completed.saturating_add(1);
        exam.venues_completed_mask |= venue_bit;
        exam.title_rank = exam.title_rank.max(new_title as u8);
        exam.last_exam_tick = self.tick;
        exam.last_venue = venue as u8;
        exam.last_exam_hash_lo = hash_lo;

        let mut rep_gain = 0u32;
        let mut copper_gain = 0u32;
        if first_venue_visit {
            rep_gain = rep_gain.saturating_add(25);
            copper_gain = copper_gain.saturating_add(180);
        }
        if exam.title_rank > prev_title_rank {
            let tier_delta = u32::from(exam.title_rank - prev_title_rank);
            rep_gain = rep_gain.saturating_add(tier_delta * 40);
            copper_gain = copper_gain.saturating_add(tier_delta * 260);
        }
        if rep_gain > 0 {
            exam.reputation_awarded_total = exam.reputation_awarded_total.saturating_add(rep_gain);
            self.biopic.reputation_fame = self.biopic.reputation_fame.saturating_add(rep_gain);
            self.living_campaign.biopic.total_reputation = self
                .living_campaign
                .biopic
                .total_reputation
                .saturating_add(rep_gain);
        }
        if copper_gain > 0 {
            exam.stipend_awarded_wen = exam.stipend_awarded_wen.saturating_add(copper_gain);
            self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(copper_gain);
        }

        let title_zh = self.narrative_exam.title().label_zh();
        let (ax, az) = venue.anchor_mm();
        self.emit_audio(SimAudioKind::StarChartChime, 0.0, 0.88);
        self.emit_vfx(
            SimVfxKind::QiEmpowerDome,
            ax,
            self.player.elevation_mm + 160,
            az,
            self.player.yaw_u16,
            3_600,
            self.narrative_exam.title_rank,
            passed == total as u8,
            [0.94, 0.84, 0.42],
            [4.2, 3.6, 1.5],
        );
        self.push_log(
            format!(
                "【科举策试 · {}】通过 {passed}/{total} 策 · 敕授「{title_zh}」（声望+{rep_gain} · 膏火+{copper_gain}文）",
                venue.name_zh(),
            ),
            [0.94, 0.86, 0.46],
        );
    }

    /// M89 — Deterministic Companion Squad Co-op AI (`林晚 / 苏书生 / 展捕头`) Reducer.
    pub fn apply_companion_action(&mut self, action: u8) {
        match action {
            0..=2 => {
                if !self.change_party(action) {
                    return;
                }
                let msg = self.companion_squad.last_banter_zh.clone();
                self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.55);
                self.push_log(msg, [0.56, 0.92, 0.78]);
            }
            10..=13 => {
                let ord = crate::companion_squad::SquadOrder::from_u8(action - 10);
                self.companion_squad.set_order(ord);
                let msg = self.companion_squad.last_banter_zh.clone();
                self.emit_audio(SimAudioKind::PageFlip, 0.0, 0.52);
                self.push_log(msg, [0.92, 0.84, 0.56]);
            }
            20..=22 => {
                let id = crate::companion_squad::CompanionId::from_u8(action - 20);
                // Aim combo at nearest hostile Tier-0 enemy within 14 m, or 2.2 m ahead of hero
                let mut tx = self.player.x_mm + 2_200;
                let mut tz = self.player.z_mm - 1_400;
                let mut best_d2 = 14_000i64 * 14_000i64;
                let t0 = self.agents.tier0_count;
                for i in 0..t0 {
                    if self.agents.hp[i] <= 0 {
                        continue;
                    }
                    let fac = Faction::from_u8(self.agents.faction[i]);
                    if fac != Faction::BlackwindBandit {
                        continue;
                    }
                    let dx = i64::from(self.agents.rel_x_mm[i] - self.player.x_mm);
                    let dz = i64::from(self.agents.rel_z_mm[i] - self.player.z_mm);
                    let d2 = dx * dx + dz * dz;
                    if d2 < best_d2 {
                        best_d2 = d2;
                        tx = self.agents.rel_x_mm[i];
                        tz = self.agents.rel_z_mm[i];
                    }
                }
                if let Some(res) = self.companion_squad.trigger_combo(
                    id,
                    self.player.x_mm,
                    self.player.z_mm,
                    tx,
                    tz,
                ) {
                    self.player.qi_x10 =
                        (self.player.qi_x10 + res.hero_qi_restore).min(self.player.max_qi_x10);
                    self.screen_shake_bps = self.screen_shake_bps.max(2_200);
                    let r2 = i64::from(res.radius_mm) * i64::from(res.radius_mm);
                    let dmg_i16 = res.hp_damage.clamp(1, i32::from(i16::MAX)) as i16;
                    for i in 0..t0 {
                        if self.agents.hp[i] <= 0 {
                            continue;
                        }
                        let fac = Faction::from_u8(self.agents.faction[i]);
                        if fac != Faction::BlackwindBandit {
                            continue;
                        }
                        let dx = i64::from(self.agents.rel_x_mm[i] - res.center_x_mm);
                        let dz = i64::from(self.agents.rel_z_mm[i] - res.center_z_mm);
                        if dx * dx + dz * dz <= r2 {
                            self.agents.hp[i] = self.agents.hp[i].saturating_sub(dmg_i16).max(0);
                            self.agents.hit_flash[i] = 16;
                        }
                    }
                    let (vfx_kind, rgb, hdr, sfx) = match id {
                        crate::companion_squad::CompanionId::LinWan => (
                            SimVfxKind::BladeArcWave,
                            [0.24, 0.94, 0.78],
                            [1.4, 4.4, 3.8],
                            SimAudioKind::BladeArc,
                        ),
                        crate::companion_squad::CompanionId::SuShusheng => (
                            SimVfxKind::StarChartMythicArray,
                            [0.92, 0.80, 0.36],
                            [4.0, 3.2, 1.4],
                            SimAudioKind::StarChartChime,
                        ),
                        crate::companion_squad::CompanionId::ZhanButou => (
                            SimVfxKind::SnareNetBurst,
                            [0.94, 0.42, 0.22],
                            [4.2, 2.0, 1.2],
                            SimAudioKind::SnareNet,
                        ),
                    };
                    self.emit_audio(sfx, 0.0, 0.88);
                    self.emit_vfx(
                        vfx_kind,
                        res.center_x_mm,
                        self.player.elevation_mm + 850,
                        res.center_z_mm,
                        self.player.yaw_u16,
                        res.radius_mm.min(3_200),
                        2,
                        true,
                        rgb,
                        hdr,
                    );
                    let msg = self.companion_squad.last_banter_zh.clone();
                    self.push_log(msg, rgb);
                }
            }
            30 => {
                if !self.change_party(action) {
                    return;
                }
                let msg = self.companion_squad.last_banter_zh.clone();
                self.emit_audio(SimAudioKind::StarChartChime, 0.0, 0.76);
                self.push_log(msg, [0.46, 0.96, 0.82]);
            }
            _ => {}
        }
    }

    /// M88 — Deterministic Bronze-Mirror Light-Beam Optical Puzzle & Direct Tomb Entry/Exit Reducer.
    pub fn apply_tomb_mirror_action(&mut self, action: u8) {
        if action == 255 {
            self.exit_tomb_dungeon();
            return;
        }
        if (20..=25).contains(&action) {
            let site = TombSiteId::from_u8(action - 20);
            self.enter_tomb_site(site);
            return;
        }
        if !self.active_tomb.active_inside {
            return;
        }
        match action {
            0..=2 => {
                let idx = action as usize;
                let was_unlocked = self.active_tomb.layout.light_puzzle.seal_unlocked;
                let (lit, unlocked) = self.active_tomb.layout.light_puzzle.rotate_mirror(idx);
                let mir = self.active_tomb.layout.light_puzzle.mirrors[idx];
                self.emit_audio(SimAudioKind::JadeShatter, 0.0, 0.72);
                self.emit_vfx(
                    SimVfxKind::SubstanceReactionBurst,
                    mir.x_mm,
                    TOMB_FLOOR_Y_MM + 1_160,
                    mir.z_mm,
                    0,
                    1_200,
                    2,
                    true,
                    [0.34, 0.94, 0.88],
                    [1.6, 4.2, 3.8],
                );
                if unlocked && !was_unlocked {
                    self.on_tomb_light_seal_unlocked();
                } else {
                    self.push_log(
                        format!(
                            "【转动{}】方位 {}/8 · 聚光镜通光 {}/3",
                            mir.label_zh, mir.yaw_octant, lit
                        ),
                        [0.38, 0.92, 0.86],
                    );
                }
            }
            10 => {
                let was_unlocked = self.active_tomb.layout.light_puzzle.seal_unlocked;
                if let Some(mid) = self.active_tomb.layout.light_puzzle.align_next_mirror() {
                    let mir = self.active_tomb.layout.light_puzzle.mirrors[mid as usize];
                    let lit = self.active_tomb.layout.light_puzzle.lit_mirrors;
                    let unlocked = self.active_tomb.layout.light_puzzle.seal_unlocked;
                    self.emit_audio(SimAudioKind::StarChartChime, 0.0, 0.84);
                    self.emit_vfx(
                        SimVfxKind::SubstanceReactionBurst,
                        mir.x_mm,
                        TOMB_FLOOR_Y_MM + 1_160,
                        mir.z_mm,
                        0,
                        1_500,
                        2,
                        true,
                        [0.32, 0.96, 0.86],
                        [1.8, 4.8, 4.2],
                    );
                    if unlocked && !was_unlocked {
                        self.on_tomb_light_seal_unlocked();
                    } else {
                        self.push_log(
                            format!(
                                "【聚光对准 · {}】青铜镜折射天窗灵光（{}/3 贯通）",
                                mir.label_zh, lit
                            ),
                            [0.38, 0.95, 0.88],
                        );
                    }
                }
            }
            11 if self.active_tomb.layout.light_puzzle.seal_unlocked
                && !self.active_tomb.layout.light_puzzle.relic_vault_claimed =>
            {
                self.active_tomb.layout.light_puzzle.relic_vault_claimed = true;
                let sx = self.active_tomb.layout.light_puzzle.seal_x_mm;
                let sz = self.active_tomb.layout.light_puzzle.seal_z_mm;
                let rng_stream = self.rng.stream(RngStreamId::Loot);
                let relic = CraftedItem::drop_with_rng(true, rng_stream, "日晷玄玉秘库");
                let rname = relic.name_zh.clone();
                if self.hero_build.stash_gear.len() >= 18 {
                    self.hero_build.stash_gear.remove(0);
                }
                self.hero_build.stash_gear.push(relic);
                self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(1_280);
                self.active_tomb.secret_luck_bps =
                    self.active_tomb.secret_luck_bps.saturating_add(1_500);
                self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.96);
                self.emit_vfx(
                    SimVfxKind::SubstanceReactionBurst,
                    sx,
                    TOMB_FLOOR_Y_MM + 1_120,
                    sz,
                    0,
                    1_500,
                    2,
                    true,
                    [0.98, 0.84, 0.34],
                    [3.8, 2.9, 0.85],
                );
                self.push_log(
                    format!(
                        "【启封日晷玄玉秘库】获绝世遗珍【{rname}】+ 1280文 · 爆率加持 +15.0%！"
                    ),
                    [0.98, 0.86, 0.36],
                );
            }
            _ => {}
        }
    }

    fn on_tomb_light_seal_unlocked(&mut self) {
        let sx = self.active_tomb.layout.light_puzzle.seal_x_mm;
        let sz = self.active_tomb.layout.light_puzzle.seal_z_mm;
        // Unlock the Boss Vault Iron Seal Gate automatically upon solving the 3-mirror optical puzzle!
        if let Some(g0) = self.active_tomb.layout.gates.first_mut() {
            g0.opened = true;
        }
        self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.94);
        self.emit_vfx(
            SimVfxKind::SubstanceReactionBurst,
            sx,
            TOMB_FLOOR_Y_MM + 1_120,
            sz,
            0,
            1_800,
            2,
            true,
            [0.36, 0.96, 0.86],
            [1.6, 4.2, 3.8],
        );
        self.push_log(
            "【三镜贯光 · 日晷玄玉印解封】天窗灵光洞穿玄玉璧 · 主陵封印门与日晷秘库齐开！",
            [0.42, 0.98, 0.86],
        );
    }

    fn solve_tomb_puzzle(
        &mut self,
        idx: usize,
        kind: TombPuzzleKind,
        label_zh: &'static str,
        x_mm: i32,
        z_mm: i32,
    ) {
        if self.active_tomb.layout.puzzles[idx].solved {
            return;
        }
        self.active_tomb.layout.puzzles[idx].solved = true;
        match kind {
            TombPuzzleKind::BaguaPlate => {
                self.emit_audio(SimAudioKind::JadeShatter, 0.0, 0.78);
                self.emit_vfx(
                    SimVfxKind::SubstanceReactionBurst,
                    x_mm,
                    TOMB_FLOOR_Y_MM + 160,
                    z_mm,
                    0,
                    1_900,
                    1,
                    true,
                    [0.26, 0.94, 0.78],
                    [0.8, 3.8, 3.2],
                );
                self.push_log(format!("【机关触发】踏亮 {label_zh}！"), [0.34, 0.94, 0.80]);
            }
            TombPuzzleKind::OilBrazier => {
                self.emit_audio(SimAudioKind::OilIgnite, 0.0, 0.86);
                self.spawn_substance_pool(
                    SubstancePoolKind::FireSea,
                    x_mm,
                    TOMB_FLOOR_Y_MM + 40,
                    z_mm,
                    1_750,
                    240,
                );
                self.push_log(format!("【烈焰解印】点燃 {label_zh}！"), [1.0, 0.62, 0.24]);
            }
            TombPuzzleKind::CrackedSecretWall => {
                if let Some(g) = self.active_tomb.layout.gates.get_mut(2) {
                    g.opened = true;
                }
                self.emit_audio(SimAudioKind::DoorSmash, 0.0, 0.92);
                self.screen_shake_bps = self.screen_shake_bps.max(4_400);
                self.spawn_debris(
                    x_mm,
                    TOMB_FLOOR_Y_MM + 1_200,
                    z_mm,
                    PropMaterial::Ceramic,
                    12,
                    0,
                    false,
                );
                self.push_log(
                    "【暗壁崩塌】击碎裂纹幻墙，发现隐藏秘藏宝窟（+2.5% 传说爆率）！",
                    [0.98, 0.86, 0.36],
                );
            }
            TombPuzzleKind::ShortcutWinch => {
                if let Some(g) = self.active_tomb.layout.gates.get_mut(1) {
                    g.opened = true;
                }
                self.emit_audio(SimAudioKind::DoorSmash, 0.0, 0.84);
                self.push_log(
                    "【捷径贯通】玄关回廊铁闸升起，直通地宫入口！",
                    [0.64, 0.92, 0.76],
                );
            }
        }
        // If both BaguaPlate and OilBrazier are solved, automatically raise Boss Seal Gate 0!
        if self.active_tomb.layout.boss_seal_unlocked()
            && self
                .active_tomb
                .layout
                .gates
                .first()
                .is_some_and(|g| !g.opened)
        {
            self.active_tomb.layout.gates[0].opened = true;
            self.screen_shake_bps = self.screen_shake_bps.max(5_200);
            self.emit_audio(SimAudioKind::TigerRoar, 0.0, 0.82);
            self.push_log(
                format!(
                    "【主陵封印解除】玄铁陵门轰然洞开 · {} 现身主陵殿！",
                    self.active_tomb.boss.kind.profile().name_zh
                ),
                [1.0, 0.78, 0.32],
            );
        }
    }

    fn collect_tomb_loot_drop(&mut self, drop_idx: usize) {
        let Some(drop) = self.active_tomb.loot_drops.get_mut(drop_idx) else {
            return;
        };
        if drop.collected {
            return;
        }
        drop.collected = true;
        let tier = drop.tier;
        let label = drop.label_zh.clone();
        let rate_bps = drop.drop_rate_bps;
        let (dx, dz) = (drop.x_mm, drop.z_mm);

        let rng_stream = self.rng.stream(RngStreamId::Loot);
        match tier {
            1 => {
                self.hero_build.pantry.counts[MaterialKind::ColdIronOre as usize] =
                    self.hero_build.pantry.counts[MaterialKind::ColdIronOre as usize]
                        .saturating_add(3);
                self.hero_build.pantry.counts[MaterialKind::CinnabarOre as usize] =
                    self.hero_build.pantry.counts[MaterialKind::CinnabarOre as usize]
                        .saturating_add(2);
                self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(520);
            }
            2 => {
                let gem = JadeGem::new(JadeInlay::random_kind(rng_stream.next_u32()), 3);
                if self.hero_build.spare_jades.len() < jianghu_core::MAX_SPARE_JADES {
                    self.hero_build.spare_jades.push(gem);
                }
            }
            3 | 4 => {
                let item = CraftedItem::drop_with_rng(tier >= 4, rng_stream, "地宫主陵");
                if self.hero_build.stash_gear.len() >= 18 {
                    self.hero_build.stash_gear.remove(0);
                }
                self.hero_build.stash_gear.push(item);
            }
            _ => {
                let prof = self.active_tomb.boss.kind.profile();
                let mut relic_item = CraftedItem::drop_with_rng(true, rng_stream, "传世地宫遗珍");
                relic_item.rarity = ItemRarity::Mythic;
                relic_item.name_zh = format!("★ {}", prof.unique_relic_zh);
                relic_item.set_id = EquipSetId::ZhenyueIron;
                if self.hero_build.stash_gear.len() >= 18 {
                    self.hero_build.stash_gear.remove(0);
                }
                self.hero_build.stash_gear.push(relic_item);
                self.hero_build.treasures.push(TreasureRelic {
                    name_zh: prof.unique_relic_zh,
                    provenance_zh: "地宫主陵遗珍",
                    rarity: ItemRarity::Mythic,
                    value_wen: 6_800,
                });
            }
        }
        self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.85);
        self.emit_vfx(
            SimVfxKind::SubstanceReactionBurst,
            dx,
            TOMB_FLOOR_Y_MM + 480,
            dz,
            0,
            1_400,
            tier.min(2),
            tier >= 4,
            [0.98, 0.84, 0.36],
            [4.8, 3.6, 1.0],
        );
        self.push_log(
            format!(
                "【拾取 T{tier} 战利品】{label}（爆率 {:.1}%）",
                f32::from(rate_bps) * 0.01
            ),
            if tier >= 5 {
                [1.0, 0.72, 0.22]
            } else if tier == 4 {
                [0.86, 0.56, 1.0]
            } else {
                [0.42, 0.92, 0.86]
            },
        );
    }

    fn step_tomb_dungeon(&mut self) {
        let px = self.player.x_mm;
        let pz = self.player.z_mm;

        // 1. Auto-trigger Bagua pressure plates on footstep + FireSea ignition on OilBrazier!
        let mut auto_solve: Option<(usize, TombPuzzleKind, &'static str, i32, i32)> = None;
        for (i, pz_node) in self.active_tomb.layout.puzzles.iter().enumerate() {
            if pz_node.solved {
                continue;
            }
            if pz_node.kind == TombPuzzleKind::BaguaPlate {
                let dx = i64::from(pz_node.x_mm - px);
                let dz = i64::from(pz_node.z_mm - pz);
                if dx * dx + dz * dz <= i64::from(pz_node.radius_mm).pow(2) {
                    auto_solve = Some((
                        i,
                        pz_node.kind,
                        pz_node.label_zh,
                        pz_node.x_mm,
                        pz_node.z_mm,
                    ));
                    break;
                }
            } else if pz_node.kind == TombPuzzleKind::OilBrazier {
                let fiery_near = self.substance_pools.iter().any(|sp| {
                    matches!(
                        sp.kind,
                        SubstancePoolKind::FireSea | SubstancePoolKind::CharcoalEmbers
                    ) && i64::from(sp.x_mm - pz_node.x_mm).pow(2)
                        + i64::from(sp.z_mm - pz_node.z_mm).pow(2)
                        <= 3_600i64 * 3_600i64
                });
                if fiery_near {
                    auto_solve = Some((
                        i,
                        pz_node.kind,
                        pz_node.label_zh,
                        pz_node.x_mm,
                        pz_node.z_mm,
                    ));
                    break;
                }
            }
        }
        if let Some((pi, pk, pl, x, z)) = auto_solve {
            self.solve_tomb_puzzle(pi, pk, pl, x, z);
        }

        // 2. Auto-pickup nearby boss loot drops when walking right over a glowing loot pillar
        let mut auto_pick: Option<usize> = None;
        for (i, d) in self.active_tomb.loot_drops.iter().enumerate() {
            if !d.collected {
                let dx = i64::from(d.x_mm - px);
                let dz = i64::from(d.z_mm - pz);
                if dx * dx + dz * dz <= 1_050i64 * 1_050i64 {
                    auto_pick = Some(i);
                    break;
                }
            }
        }
        if let Some(di) = auto_pick {
            self.collect_tomb_loot_drop(di);
        }

        // 3. Timed floor flame traps in Shortcut Gallery
        let trap_n = self.active_tomb.layout.traps.len();
        for ti in 0..trap_n {
            let (tx, tz, trad, tper, tph) = {
                let tr = &self.active_tomb.layout.traps[ti];
                (
                    tr.x_mm,
                    tr.z_mm,
                    tr.radius_mm,
                    tr.period_ticks,
                    tr.phase_ticks,
                )
            };
            let phase = ((self.tick as u16).wrapping_add(tph)) % tper.max(30);
            if phase == 0 {
                self.emit_vfx(
                    SimVfxKind::FireMeteorLotus,
                    tx,
                    TOMB_FLOOR_Y_MM + 120,
                    tz,
                    0,
                    trad,
                    1,
                    false,
                    [1.0, 0.44, 0.14],
                    [4.2, 1.5, 0.25],
                );
                let dx = i64::from(tx - px);
                let dz = i64::from(tz - pz);
                if dx * dx + dz * dz <= i64::from(trad).pow(2)
                    && self.player.dash_ticks == 0
                    && self.player.elevation_mm <= TOMB_FLOOR_Y_MM + 450
                {
                    self.player.hp = (self.player.hp - 22).max(1);
                }
            }
        }

        // 4. Tomb Guard patrol & melee engagement
        let mut guard_hits_player = 0i32;
        for g in &mut self.active_tomb.guards {
            if !g.alive {
                continue;
            }
            if g.hit_flash > 0 {
                g.hit_flash -= 1;
            }
            let dx = px - g.x_mm;
            let dz = pz - g.z_mm;
            let dist = isqrt_u64((i64::from(dx).pow(2) + i64::from(dz).pow(2)) as u64) as i32;
            if dist < 9_500 && dist > 1_350 {
                g.yaw_u16 = crate::life_sim::turn_towards_u16(g.yaw_u16, atan2_u16(dz, dx), 1_638);
                let step_mm = if g.is_elite { 66 } else { 52 };
                let nx = g.x_mm + (dx * step_mm) / dist.max(1);
                let nz = g.z_mm + (dz * step_mm) / dist.max(1);
                if self.active_tomb.layout.is_walkable(nx, nz) {
                    g.x_mm = nx;
                    g.z_mm = nz;
                }
                g.anim_phase = g.anim_phase.wrapping_add(1_300);
            }
            if g.attack_cd > 0 {
                g.attack_cd -= 1;
            } else if dist <= 1_850 {
                g.attack_cd = 62;
                if self.player.dash_ticks == 0 && self.player.guard_ticks == 0 {
                    guard_hits_player += if g.is_elite { 24 } else { 15 };
                }
            }
        }
        if guard_hits_player > 0 {
            self.player.hp = (self.player.hp - guard_hits_player).max(1);
        }

        // 5. Unique Multi-Phase Tomb Boss AI + Substance Weakness Reactions!
        if self.active_tomb.boss.alive {
            if self.active_tomb.boss.hit_flash > 0 {
                self.active_tomb.boss.hit_flash -= 1;
            }
            // Check active environmental substance pools standing right under the Boss!
            if self.tick.is_multiple_of(30) {
                let (bx, bz) = (self.active_tomb.boss.x_mm, self.active_tomb.boss.z_mm);
                let mut pool_hit: Option<(ElemAxis, bool)> = None;
                for sp in &self.substance_pools {
                    let d2 = i64::from(sp.x_mm - bx).pow(2) + i64::from(sp.z_mm - bz).pow(2);
                    if d2 <= i64::from(sp.radius_mm + 900).pow(2) {
                        match sp.kind {
                            SubstancePoolKind::ElectrifiedWater => {
                                pool_hit = Some((ElemAxis::Xuan, false));
                            }
                            SubstancePoolKind::FireSea | SubstancePoolKind::CharcoalEmbers => {
                                pool_hit = Some((ElemAxis::Fire, true));
                            }
                            SubstancePoolKind::SteamCloud | SubstancePoolKind::IceSheet => {
                                pool_hit = Some((ElemAxis::Ice, false));
                            }
                            _ => {}
                        }
                    }
                }
                if let Some((axis, fiery)) = pool_hit {
                    self.damage_tomb_boss(58, fiery, axis, true);
                }
            }

            if self.active_tomb.boss.alive {
                let b = &mut self.active_tomb.boss;
                let dx = px - b.x_mm;
                let dz = pz - b.z_mm;
                let dist = isqrt_u64((i64::from(dx).pow(2) + i64::from(dz).pow(2)) as u64) as i32;
                let vault_open = self
                    .active_tomb
                    .layout
                    .gates
                    .first()
                    .is_some_and(|g| g.opened);
                if b.stagger_ticks > 0 {
                    b.stagger_ticks -= 1;
                    if b.stagger_ticks == 0 {
                        b.poise = b.max_poise;
                    }
                } else if vault_open && dist < 16_500 {
                    b.yaw_u16 =
                        crate::life_sim::turn_towards_u16(b.yaw_u16, atan2_u16(dz, dx), 1_638);
                    if dist > 2_800 {
                        let spd = if b.phase >= 2 { 68 } else { 52 };
                        let nx = b.x_mm + (dx * spd) / dist.max(1);
                        let nz = b.z_mm + (dz * spd) / dist.max(1);
                        if self.active_tomb.layout.is_walkable(nx, nz) {
                            b.x_mm = nx;
                            b.z_mm = nz;
                        }
                        b.anim_phase = b.anim_phase.wrapping_add(1_150);
                    }
                    if b.attack_cd > 0 {
                        b.attack_cd -= 1;
                    } else if !self
                        .boss_telegraphs
                        .iter()
                        .any(|t| t.caster_idx == TOMB_BOSS_CASTER_ID)
                    {
                        let prof = b.kind.profile();
                        let enraged = b.phase >= 2;
                        let (title, shape, rad, windup, is_fort, is_pal) = match b.kind {
                            TombBossKind::XuanjiaGeneral => (
                                if enraged {
                                    "震岳裂地双震"
                                } else {
                                    "玄甲崩山锤"
                                },
                                BossTelegraphShape::Circle,
                                if enraged { 4_600 } else { 3_800 },
                                if enraged { 48 } else { 60 },
                                true,
                                false,
                            ),
                            TombBossKind::FrostWraithMatriarch => (
                                if enraged {
                                    "玄冥极冰域"
                                } else {
                                    "寒泉碎玉扇"
                                },
                                BossTelegraphShape::Cone {
                                    half_arc_u16: 12_000,
                                },
                                5_200,
                                50,
                                false,
                                true,
                            ),
                            TombBossKind::CinderWyrmSovereign => (
                                if enraged {
                                    "九渊赤焰龙息"
                                } else {
                                    "地龙扫尾焰"
                                },
                                BossTelegraphShape::Cone {
                                    half_arc_u16: 14_500,
                                },
                                5_800,
                                52,
                                true,
                                false,
                            ),
                            TombBossKind::IronPagodaDreadlord => (
                                if enraged {
                                    "铁浮屠破阵重戟"
                                } else {
                                    "镇岳铁甲震地"
                                },
                                BossTelegraphShape::Circle,
                                if enraged { 5_400 } else { 4_400 },
                                if enraged { 44 } else { 54 },
                                true,
                                false,
                            ),
                        };
                        let (bx, bz, byaw) = (b.x_mm, b.z_mm, b.yaw_u16);
                        b.attack_cd = if enraged { 95 } else { 125 };
                        self.boss_telegraphs_fired = self.boss_telegraphs_fired.wrapping_add(1);
                        let tg_id = self.alloc_id();
                        self.boss_telegraphs.push(SimBossTelegraph {
                            id: tg_id,
                            caster_idx: TOMB_BOSS_CASTER_ID,
                            title_zh: title,
                            shape,
                            x_mm: bx,
                            z_mm: bz,
                            yaw_u16: byaw,
                            radius_mm: rad,
                            age_ticks: 0,
                            windup_ticks: windup,
                            damage: if enraged {
                                prof.atk_dmg * 125 / 100
                            } else {
                                prof.atk_dmg
                            },
                            enraged,
                            is_fortress: is_fort,
                            is_palace: is_pal,
                        });
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_tomb_combat_hit(
        &mut self,
        ox: i32,
        oz: i32,
        _aim_yaw: u16,
        radius_mm: i32,
        damage: i32,
        fiery: bool,
        axis: ElemAxis,
    ) -> (usize, usize) {
        let mut hits = 0usize;
        let mut smashed = 0usize;
        let reach = radius_mm + 950;
        let r2 = i64::from(reach) * i64::from(reach);

        // 1. Check Cracked Secret Wall & Oil Brazier puzzles!
        let mut to_solve = Vec::new();
        for (i, pz_node) in self.active_tomb.layout.puzzles.iter().enumerate() {
            if pz_node.solved {
                continue;
            }
            let d2 = i64::from(pz_node.x_mm - ox).pow(2) + i64::from(pz_node.z_mm - oz).pow(2);
            if d2 <= i64::from(radius_mm + pz_node.radius_mm).pow(2) {
                match pz_node.kind {
                    TombPuzzleKind::CrackedSecretWall => {
                        to_solve.push((
                            i,
                            pz_node.kind,
                            pz_node.label_zh,
                            pz_node.x_mm,
                            pz_node.z_mm,
                        ));
                        smashed += 1;
                    }
                    TombPuzzleKind::OilBrazier
                        if fiery || matches!(axis, ElemAxis::Fire | ElemAxis::Xuan) =>
                    {
                        to_solve.push((
                            i,
                            pz_node.kind,
                            pz_node.label_zh,
                            pz_node.x_mm,
                            pz_node.z_mm,
                        ));
                    }
                    TombPuzzleKind::ShortcutWinch => {
                        to_solve.push((
                            i,
                            pz_node.kind,
                            pz_node.label_zh,
                            pz_node.x_mm,
                            pz_node.z_mm,
                        ));
                    }
                    _ => {}
                }
            }
        }
        for (i, k, l, x, z) in to_solve {
            self.solve_tomb_puzzle(i, k, l, x, z);
        }

        // 2. Break subterranean tactical substance props (OilPressVat / WaterCistern in Boss Vault!)
        let mut spill_list = Vec::new();
        for (pi, prop) in self.active_tomb.layout.props.iter().enumerate() {
            if self
                .active_tomb
                .prop_broken
                .get(pi)
                .copied()
                .unwrap_or(true)
            {
                continue;
            }
            let d2 = i64::from(prop.x_mm - ox).pow(2) + i64::from(prop.z_mm - oz).pow(2);
            if d2 <= r2 {
                self.active_tomb.prop_broken[pi] = true;
                smashed += 1;
                spill_list.push((prop.kind, prop.x_mm, prop.z_mm));
            }
        }
        for (pk, px, pz) in spill_list {
            match pk {
                PropKind::WaterCistern => {
                    self.spawn_substance_pool(
                        SubstancePoolKind::Water,
                        px,
                        TOMB_FLOOR_Y_MM + 40,
                        pz,
                        3_800,
                        480,
                    );
                    self.emit_audio(SimAudioKind::SubstanceSplash, 0.0, 0.80);
                }
                PropKind::OilPressVat => {
                    self.spawn_substance_pool(
                        SubstancePoolKind::LampOil,
                        px,
                        TOMB_FLOOR_Y_MM + 40,
                        pz,
                        3_800,
                        480,
                    );
                    self.emit_audio(SimAudioKind::SubstanceSplash, 0.0, 0.80);
                }
                _ => {
                    self.emit_audio(SimAudioKind::PropBreak(pk.material()), 0.0, 0.72);
                }
            }
        }

        // 3. Damage Tomb Guards
        let mut defeated_guards = Vec::new();
        for g in &mut self.active_tomb.guards {
            if !g.alive {
                continue;
            }
            let d2 = i64::from(g.x_mm - ox).pow(2) + i64::from(g.z_mm - oz).pow(2);
            if d2 <= r2 {
                g.hp -= damage;
                g.hit_flash = 8;
                hits += 1;
                if g.hp <= 0 {
                    g.alive = false;
                    defeated_guards.push((g.x_mm, g.z_mm, g.is_elite));
                }
            }
        }
        for (gx, gz, elite) in defeated_guards {
            self.hero_build.copper_wen =
                self.hero_build
                    .copper_wen
                    .saturating_add(if elite { 180 } else { 85 });
            self.emit_damage_popup(
                gx,
                TOMB_FLOOR_Y_MM + 1_800,
                gz,
                damage,
                DamagePopupKind::Crit,
            );
        }

        // 4. Damage Unique Subterranean Tomb Boss (with WeaponClass + Element/Substance weakness multipliers!)
        if self.active_tomb.boss.alive {
            let d2 = i64::from(self.active_tomb.boss.x_mm - ox).pow(2)
                + i64::from(self.active_tomb.boss.z_mm - oz).pow(2);
            if d2 <= i64::from(radius_mm + 1_350).pow(2) {
                self.damage_tomb_boss(damage, fiery, axis, false);
                hits += 1;
            }
        }
        (hits, smashed)
    }

    fn damage_tomb_boss(
        &mut self,
        base_damage: i32,
        fiery: bool,
        axis: ElemAxis,
        from_substance: bool,
    ) {
        if !self.active_tomb.boss.alive {
            return;
        }
        let prof = self.active_tomb.boss.kind.profile();
        let wc = self.hero_build.weapon_class;
        let weapon_weak = prof.preferred_weapons.contains(&wc);
        let elem_weak = match prof.weak_element_code {
            0 => axis == ElemAxis::Xuan,          // Lightning / ElectrifiedWater
            1 => fiery || axis == ElemAxis::Fire, // Fire / FireSea
            _ => axis == ElemAxis::Ice,           // Water / Frost / SteamCloud
        };
        let mut mul_bps = 10_000i32;
        let mut poise_dmg = (base_damage * 55) / 100;
        if weapon_weak && !from_substance {
            mul_bps += 3_500;
            poise_dmg = (poise_dmg * 140) / 100;
        }
        if elem_weak {
            mul_bps += match prof.weak_element_code {
                1 => 10_000, // 2.0x Fire/Oil Melt Burst vs Frost Wraith!
                2 => 8_500,  // 1.85x Steam/Frost blind crit vs Cinder-Wyrm!
                _ => 5_500,  // 1.55x Lightning conductivity shred vs Xuanjia General!
            };
            poise_dmg = (poise_dmg * 165) / 100;
        }
        if self.active_tomb.boss.stagger_ticks > 0 {
            mul_bps = (mul_bps * 165) / 100;
        }
        let mut final_dmg = ((i64::from(base_damage) * i64::from(mul_bps)) / 10_000).max(12) as i32;

        // Frost Wraith Phase-2 Ice Shield absorbs non-fire strikes until melted by Fire!
        if self.active_tomb.boss.frost_shield_hp > 0 {
            let shield_hit = if fiery || axis == ElemAxis::Fire {
                final_dmg * 2
            } else {
                final_dmg / 2
            };
            self.active_tomb.boss.frost_shield_hp =
                (self.active_tomb.boss.frost_shield_hp - shield_hit).max(0);
            final_dmg = (final_dmg * 55) / 100;
        }

        self.active_tomb.boss.hp = (self.active_tomb.boss.hp - final_dmg).max(0);
        self.active_tomb.boss.poise = (self.active_tomb.boss.poise - poise_dmg).max(0);
        self.active_tomb.boss.hit_flash = 8;
        let (bx, bz) = (self.active_tomb.boss.x_mm, self.active_tomb.boss.z_mm);

        if weapon_weak || elem_weak {
            self.active_tomb.boss.weakness_hits += 1;
            self.emit_damage_popup(
                bx,
                TOMB_FLOOR_Y_MM + 2_400,
                bz,
                final_dmg,
                DamagePopupKind::Melt,
            );
            if self.active_tomb.boss.weakness_hits == 1
                || self.active_tomb.boss.weakness_hits.is_multiple_of(3)
            {
                self.push_log(
                    format!(
                        "【弱点击破】{} 承受 {} 点克制重创！",
                        prof.name_zh, final_dmg
                    ),
                    [1.0, 0.84, 0.30],
                );
            }
        } else {
            self.emit_damage_popup(
                bx,
                TOMB_FLOOR_Y_MM + 2_200,
                bz,
                final_dmg,
                DamagePopupKind::Normal,
            );
        }

        // Poise break stagger!
        if self.active_tomb.boss.poise == 0
            && self.active_tomb.boss.stagger_ticks == 0
            && self.active_tomb.boss.hp > 0
        {
            self.active_tomb.boss.stagger_ticks = 110;
            self.emit_audio(SimAudioKind::JadeShatter, 0.0, 0.90);
            self.push_log(
                format!("【架势崩解】{} 陷入破防硬直（受创 1.65×）！", prof.name_zh),
                [0.42, 0.94, 1.0],
            );
        }

        // Phase 2 Enrage Transition at <= 50% HP!
        if self.active_tomb.boss.phase == 1
            && self.active_tomb.boss.hp > 0
            && self.active_tomb.boss.hp * 2 <= self.active_tomb.boss.max_hp
        {
            self.active_tomb.boss.phase = 2;
            if self.active_tomb.boss.kind == TombBossKind::FrostWraithMatriarch {
                self.active_tomb.boss.frost_shield_hp = 240;
            }
            self.screen_shake_bps = self.screen_shake_bps.max(5_400);
            self.emit_audio(SimAudioKind::TigerRoar, 0.0, 0.92);
            self.emit_vfx(
                SimVfxKind::SubstanceReactionBurst,
                bx,
                TOMB_FLOOR_Y_MM + 800,
                bz,
                0,
                3_600,
                2,
                true,
                [1.0, 0.36, 0.16],
                [5.4, 1.8, 0.36],
            );
            self.push_log(
                format!(
                    "【二阶段狂暴】{} 气势暴涨！善用克制流派与环境物质！",
                    prof.name_zh
                ),
                [1.0, 0.44, 0.22],
            );
        }

        // Boss Defeated -> Erupt Transparent Tiered Farmable Loot Drop Pillars!
        if self.active_tomb.boss.hp == 0 && self.active_tomb.boss.alive {
            self.active_tomb.boss.alive = false;
            self.active_tomb.boss.defeated_this_run = true;
            self.active_tomb.total_clears = self.active_tomb.total_clears.saturating_add(1);
            self.boss_telegraphs
                .retain(|t| t.caster_idx != TOMB_BOSS_CASTER_ID);
            self.roll_tomb_boss_drops(bx, bz);
        }
    }

    fn roll_tomb_boss_drops(&mut self, bx: i32, bz: i32) {
        let prof = self.active_tomb.boss.kind.profile();
        let luck_bonus = self
            .active_tomb
            .secret_luck_bps
            .saturating_add((self.active_tomb.total_clears.min(12) as u16) * 180);
        let mut spawned = Vec::new();
        let offsets: [(i32, i32); 5] = [
            (-2_800, -1_100),
            (-1_400, -1_800),
            (0, -2_000),
            (1_400, -1_800),
            (2_800, -1_100),
        ];
        for (idx, spec) in BOSS_DROP_TIERS.iter().enumerate() {
            let eff_rate = spec.base_rate_bps.saturating_add(luck_bonus).min(10_000);
            // Tier 1 & Tier 2 guaranteed on boss kill; Tier 3-5 rolled deterministically via RngStreamId::Loot!
            let hit = spec.tier <= 2
                || self
                    .rng
                    .stream(RngStreamId::Loot)
                    .chance_bps(i32::from(eff_rate))
                // Solving the hidden Cracked Secret Wall Epic Chest also guarantees a T3 Rare drop!
                || (spec.tier == 3 && self.active_tomb.secret_luck_bps >= 250);
            if hit {
                let id = self.alloc_id();
                let (ox, oz) = offsets[idx % offsets.len()];
                let label = if spec.tier == 5 {
                    format!("★ {}（传世遗珍）", prof.unique_relic_zh)
                } else {
                    spec.label_zh.to_owned()
                };
                spawned.push(SimTombLootDrop {
                    id,
                    x_mm: bx + ox,
                    z_mm: bz + oz,
                    tier: spec.tier,
                    rarity_code: spec.rarity_code,
                    drop_rate_bps: eff_rate,
                    label_zh: label,
                    collected: false,
                });
            }
        }
        let count = spawned.len();
        self.active_tomb.loot_drops = spawned;
        self.emit_audio(SimAudioKind::UltimateRelease, 0.0, 0.94);
        self.screen_shake_bps = self.screen_shake_bps.max(6_200);
        self.push_log(
            format!(
                "【斩落主陵首领 · {}】爆出 {count} 道分级光柱（可在玄关归墟石龛无限重置刷宝）！",
                prof.name_zh
            ),
            [1.0, 0.86, 0.32],
        );
    }

    /// M33 — Spawns or refreshes a physical substance surface pool (capped cleanly at 20 active pools).
    pub fn spawn_substance_pool(
        &mut self,
        kind: SubstancePoolKind,
        x_mm: i32,
        y_mm: i32,
        z_mm: i32,
        radius_mm: i32,
        duration_ticks: u16,
    ) {
        // Merge with an overlapping identical pool to avoid clutter
        for pool in &mut self.substance_pools {
            let d2 = i64::from(pool.x_mm - x_mm).pow(2) + i64::from(pool.z_mm - z_mm).pow(2);
            if pool.kind == kind && d2 <= 2_400i64 * 2_400i64 {
                pool.radius_mm = pool.radius_mm.max(radius_mm);
                pool.duration_ticks = pool.duration_ticks.max(duration_ticks);
                pool.age_ticks = 0;
                return;
            }
        }
        if self.substance_pools.len() >= 20 {
            self.substance_pools.remove(0);
        }
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.substance_pools.push(SimSubstancePool {
            id,
            kind,
            x_mm,
            y_mm,
            z_mm,
            radius_mm,
            age_ticks: 0,
            duration_ticks,
        });
    }

    /// M33 — Deterministic elemental chemistry reactions on active substance pools (`Fire`/`Ice`/`Xuan`).
    pub fn react_substance_pools(
        &mut self,
        ox: i32,
        oz: i32,
        radius_mm: i32,
        axis: ElemAxis,
        fiery: bool,
    ) {
        let mut chain_fires: Vec<(i32, i32, i32)> = Vec::new();
        let mut shock_centers: Vec<(i32, i32, i32)> = Vec::new();
        let mut freeze_centers: Vec<(i32, i32, i32)> = Vec::new();
        for pool in &mut self.substance_pools {
            let lim = i64::from(radius_mm + pool.radius_mm);
            let d2 = i64::from(pool.x_mm - ox).pow(2) + i64::from(pool.z_mm - oz).pow(2);
            if d2 > lim * lim {
                continue;
            }
            match pool.kind {
                SubstancePoolKind::Alcohol | SubstancePoolKind::LampOil
                    if fiery || axis == ElemAxis::Fire =>
                {
                    pool.kind = SubstancePoolKind::FireSea;
                    pool.radius_mm = (pool.radius_mm + 850).min(4_800);
                    pool.age_ticks = 0;
                    pool.duration_ticks = 360;
                    chain_fires.push((pool.x_mm, pool.y_mm, pool.z_mm));
                }
                SubstancePoolKind::HerbalMist if fiery || axis == ElemAxis::Fire => {
                    pool.kind = SubstancePoolKind::FireSea;
                    pool.radius_mm = (pool.radius_mm + 950).min(5_000);
                    pool.age_ticks = 0;
                    pool.duration_ticks = 260;
                    chain_fires.push((pool.x_mm, pool.y_mm, pool.z_mm));
                }
                SubstancePoolKind::Water if axis == ElemAxis::Ice => {
                    pool.kind = SubstancePoolKind::IceSheet;
                    pool.age_ticks = 0;
                    pool.duration_ticks = 420;
                    freeze_centers.push((pool.x_mm, pool.y_mm, pool.z_mm));
                }
                SubstancePoolKind::Water if axis == ElemAxis::Xuan => {
                    pool.kind = SubstancePoolKind::ElectrifiedWater;
                    pool.age_ticks = 0;
                    pool.duration_ticks = 300;
                    shock_centers.push((pool.x_mm, pool.y_mm, pool.z_mm));
                }
                SubstancePoolKind::FireSea if axis == ElemAxis::Ice => {
                    pool.kind = SubstancePoolKind::SteamCloud;
                    pool.age_ticks = 0;
                    pool.duration_ticks = 220;
                }
                _ => {}
            }
        }
        for (cx, cy, cz) in chain_fires {
            self.substance_reactions_total = self.substance_reactions_total.saturating_add(1);
            self.emit_audio(SimAudioKind::OilIgnite, 0.0, 0.96);
            self.emit_vfx(
                SimVfxKind::SubstanceReactionBurst,
                cx,
                cy + 220,
                cz,
                0,
                4_200,
                2,
                true,
                [1.0, 0.44, 0.12],
                [7.4, 2.8, 0.55],
            );
            self.add_decal(DecalKind::ScorchMark, cx, cz, 3_600, 0);
            self.push_log(
                "【物质反应 · 烈焰火海】引燃油酒，烈火连片蔓延！",
                [1.0, 0.52, 0.18],
            );
        }
        for (cx, cy, cz) in freeze_centers {
            self.substance_reactions_total = self.substance_reactions_total.saturating_add(1);
            self.emit_audio(SimAudioKind::IceFreeze, 0.0, 0.92);
            self.emit_vfx(
                SimVfxKind::SubstanceReactionBurst,
                cx,
                cy + 180,
                cz,
                0,
                3_600,
                1,
                false,
                [0.48, 0.88, 1.0],
                [2.4, 5.2, 7.0],
            );
            self.push_log(
                "【物质反应 · 玄冰冻面】寒气凝水成冰，滞缓敌阵！",
                [0.56, 0.92, 1.0],
            );
        }
        for (cx, cy, cz) in shock_centers {
            self.substance_reactions_total = self.substance_reactions_total.saturating_add(1);
            self.emit_audio(SimAudioKind::WaterShock, 0.0, 0.94);
            self.emit_vfx(
                SimVfxKind::SubstanceReactionBurst,
                cx,
                cy + 200,
                cz,
                0,
                3_900,
                2,
                true,
                [0.58, 0.72, 1.0],
                [3.4, 4.4, 8.2],
            );
            self.push_log(
                "【物质反应 · 雷水传导】电弧借水漫涌，破势感电！",
                [0.64, 0.80, 1.0],
            );
        }
    }

    /// M33 — Advances active substance pools (chain-ignition from embers/fire, steam quench, burn/shock/heal pulses).
    fn tick_substance_pools(&mut self) {
        if self.substance_pools.is_empty() {
            return;
        }
        let mut ignitions: Vec<usize> = Vec::new();
        let mut quenches: Vec<usize> = Vec::new();
        let len = self.substance_pools.len();
        for i in 0..len {
            let pi_kind = self.substance_pools[i].kind;
            let pix = self.substance_pools[i].x_mm;
            let piz = self.substance_pools[i].z_mm;
            let pir = self.substance_pools[i].radius_mm;
            if matches!(
                pi_kind,
                SubstancePoolKind::FireSea | SubstancePoolKind::CharcoalEmbers
            ) {
                for j in 0..len {
                    if i == j {
                        continue;
                    }
                    let pj = &self.substance_pools[j];
                    let lim = i64::from(pir + pj.radius_mm + 400);
                    let d2 = i64::from(pix - pj.x_mm).pow(2) + i64::from(piz - pj.z_mm).pow(2);
                    if d2 <= lim * lim {
                        if matches!(
                            pj.kind,
                            SubstancePoolKind::Alcohol | SubstancePoolKind::LampOil
                        ) {
                            ignitions.push(j);
                        } else if pi_kind == SubstancePoolKind::FireSea
                            && pj.kind == SubstancePoolKind::Water
                        {
                            quenches.push(i);
                        }
                    }
                }
            }
        }
        for idx in ignitions {
            if let Some(p) = self.substance_pools.get_mut(idx)
                && matches!(
                    p.kind,
                    SubstancePoolKind::Alcohol | SubstancePoolKind::LampOil
                )
            {
                let (cx, cy, cz) = (p.x_mm, p.y_mm, p.z_mm);
                p.kind = SubstancePoolKind::FireSea;
                p.radius_mm = (p.radius_mm + 700).min(4_600);
                p.age_ticks = 0;
                p.duration_ticks = 340;
                self.substance_reactions_total = self.substance_reactions_total.saturating_add(1);
                self.emit_audio(SimAudioKind::OilIgnite, 0.0, 0.88);
                self.emit_vfx(
                    SimVfxKind::SubstanceReactionBurst,
                    cx,
                    cy + 200,
                    cz,
                    0,
                    3_800,
                    2,
                    true,
                    [1.0, 0.44, 0.12],
                    [6.8, 2.6, 0.5],
                );
            }
        }
        for idx in quenches {
            if let Some(p) = self.substance_pools.get_mut(idx)
                && p.kind == SubstancePoolKind::FireSea
            {
                p.kind = SubstancePoolKind::SteamCloud;
                p.age_ticks = 0;
                p.duration_ticks = 200;
                self.substance_reactions_total = self.substance_reactions_total.saturating_add(1);
            }
        }
        // Periodic gameplay effects (every 20 ticks): HerbalMist heals hero; FireSea/ElectrifiedWater/IceSheet affect nearby hostiles
        let pulse_now = self.tick.is_multiple_of(20);
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        for pool in &mut self.substance_pools {
            pool.age_ticks = pool.age_ticks.saturating_add(1);
            if pulse_now && pool.kind == SubstancePoolKind::HerbalMist {
                let d2 = i64::from(pool.x_mm - px).pow(2) + i64::from(pool.z_mm - pz).pow(2);
                if d2 <= i64::from(pool.radius_mm).pow(2) {
                    self.player.hp = (self.player.hp + 10).min(self.player.max_hp);
                    self.player.qi_x10 = (self.player.qi_x10 + 25).min(self.player.max_qi_x10);
                }
            }
        }
        self.substance_pools
            .retain(|p| p.age_ticks < p.duration_ticks);
    }

    /// M32 — Finds closest living Tier-0 peaceful/social NPC within `max_dist_mm`.
    fn find_nearest_social_npc(&self, max_dist_mm: i32) -> Option<usize> {
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let max_r2 = i64::from(max_dist_mm) * i64::from(max_dist_mm);
        let mut best: Option<(i64, usize)> = None;
        for a in 0..self.agents.tier0_count {
            if self.agents.ai_state[a] == AI_DEAD {
                continue;
            }
            let fac = Faction::from_u8(self.agents.faction[a]);
            if fac.is_wildling() {
                continue;
            }
            let dx = i64::from(self.agents.rel_x_mm[a] - px);
            let dz = i64::from(self.agents.rel_z_mm[a] - pz);
            let d2 = dx * dx + dz * dz;
            if d2 <= max_r2 && best.is_none_or(|(bd, _)| d2 < bd) {
                best = Some((d2, a));
            }
        }
        best.map(|(_, idx)| idx)
    }

    /// M32 — Deterministic reducer executing all 13 user-requested living-world activities
    /// (`Eat`, `Drink`, `Sleep`, `Purchased`, `Greeting`, `Chatting`, `Hostile`, `Humor`,
    /// `Steal`, `PickFruit`, `Robbery`, `Relax`, `Entertainment`) with real gameplay state,
    /// `RngStreamId::Crime` stealth/outlaw rolls, NPC reactions, VFX bursts & SFX cues.
    #[allow(clippy::too_many_lines)]
    pub fn trigger_activity(&mut self, kind: ActivityKind) -> bool {
        if kind == ActivityKind::None {
            return false;
        }
        let dur = kind.duration_ticks();
        self.player.active_activity = kind;
        self.player.activity_ticks = dur;
        self.player.activity_total = dur;
        self.player.activity_bubble_zh = kind.bubble_zh();
        self.player.interact_anim_ticks = 22;
        self.activities_performed_mask |= 1u16 << ((kind as u8).saturating_sub(1).min(15));

        let px = self.player.x_mm;
        let py = self.player.elevation_mm;
        let pz = self.player.z_mm;
        let target_npc = self.find_nearest_social_npc(7_800);
        self.player.activity_target_npc = target_npc.map(|i| i as u32);

        // Turn hero and social NPC cleanly toward each other for face-to-face interactions
        if let Some(ni) = target_npc
            && matches!(
                kind,
                ActivityKind::Purchased
                    | ActivityKind::Greeting
                    | ActivityKind::Chatting
                    | ActivityKind::Hostile
                    | ActivityKind::Humor
                    | ActivityKind::Steal
                    | ActivityKind::Robbery
            )
        {
            let dx = self.agents.rel_x_mm[ni] - px;
            let dz = self.agents.rel_z_mm[ni] - pz;
            if dx != 0 || dz != 0 {
                let to_npc = atan2_u16(dz, dx);
                self.player.yaw_u16 = to_npc;
                if kind != ActivityKind::Steal {
                    self.agents.yaw_u16[ni] = to_npc.wrapping_add(32_768);
                }
            }
        }

        let col = kind.accent_rgb();
        let hdr = [col[0] * 3.8, col[1] * 3.8, col[2] * 3.8];
        self.emit_vfx(
            SimVfxKind::ActivityEmoteBurst,
            px,
            py + 1_350,
            pz,
            self.player.yaw_u16,
            1_850,
            kind as u8,
            false,
            col,
            hdr,
        );

        match kind {
            ActivityKind::None => return false,
            ActivityKind::Eat => {
                // Consume a fresh fruit or culinary ingredient if stocked, restoring HP & meal buff
                for mat in [
                    MaterialKind::HoneyPeach,
                    MaterialKind::MandarinOrange,
                    MaterialKind::SnowPear,
                    MaterialKind::CanalCarp,
                    MaterialKind::BambooShoot,
                ] {
                    if self.hero_build.pantry.counts[mat as usize] > 0 {
                        self.hero_build.pantry.counts[mat as usize] -= 1;
                        break;
                    }
                }
                self.player.hp = (self.player.hp + 75).min(self.player.max_hp);
                self.hero_build.pantry.meal_buff_ticks = 3_600;
                self.recompute_hero_stats();
                self.emit_audio(SimAudioKind::CookSizzle, 0.0, 0.72);
                self.push_log("【进食】细品宋味佳肴，气血+75 · 饱腹增幅", col);
            }
            ActivityKind::Drink => {
                self.player.hp = (self.player.hp + 35).min(self.player.max_hp);
                self.player.qi_x10 = (self.player.qi_x10 + 280).min(self.player.max_qi_x10);
                self.hero_build.pantry.meal_buff_ticks =
                    self.hero_build.pantry.meal_buff_ticks.max(2_400);
                self.recompute_hero_stats();
                self.emit_audio(SimAudioKind::SocialChime, 0.0, 0.68);
                self.push_log("【饮酒品茗】举葫芦痛饮桃花酿，内力+28 · 气血+35", col);
            }
            ActivityKind::Sleep => {
                self.player.hp = self.player.max_hp;
                self.player.qi_x10 = self.player.max_qi_x10;
                self.hero_build.pantry.rest_buff_ticks = 3_600;
                self.hero_build.pantry.lodging_nights =
                    self.hero_build.pantry.lodging_nights.saturating_add(1);
                self.recompute_hero_stats();
                self.emit_audio(SimAudioKind::InnRestChime, 0.0, 0.78);
                self.push_log("【安枕入梦】小憩养神，气血内力全满 · 安枕增幅", col);
            }
            ActivityKind::Purchased => {
                let cost = 120u32;
                if self.supply_chain.treasuries.collect_revenue(
                    &mut self.hero_build.copper_wen,
                    crate::supply_chain::SectorKind::Kitchen,
                    cost,
                    200,
                ) {
                    self.hero_build.pantry.add(MaterialKind::HoneyPeach, 2);
                    self.hero_build.pantry.add(MaterialKind::LongjingTea, 1);
                    let loot_rng = self.rng.stream(RngStreamId::Loot);
                    let gem = JadeGem::new(JadeInlay::random_kind(loot_rng.next_u32()), 2);
                    if self.hero_build.spare_jades.len() < jianghu_core::MAX_SPARE_JADES {
                        self.hero_build.spare_jades.push(gem);
                    }
                    self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.85);
                    self.push_log(
                        format!(
                            "【市集购置】斥资 {cost}文 购得姑苏鲜果×2、明前龙井×1 及 {}",
                            gem.label_short()
                        ),
                        col,
                    );
                } else {
                    self.emit_audio(SimAudioKind::SocialChime, 0.0, 0.50);
                    self.push_log("【市集购置】囊中铜钱不足，暂且询价留念", col);
                }
            }
            ActivityKind::Greeting => {
                self.crime_heat_bps = (self.crime_heat_bps - 140).max(0);
                self.emit_audio(SimAudioKind::SocialChime, 0.0, 0.74);
                self.push_log("【抱拳作揖】以江湖古礼相见，宾主尽欢 · 官府警戒-140", col);
            }
            ActivityKind::Chatting => {
                self.hero_build.grant_combat_insight(ElemAxis::Xuan, 18);
                self.emit_audio(SimAudioKind::SocialChime, 0.0, 0.66);
                self.push_log("【寒暄畅谈】与市井雅士谈武论道，心法感悟+18", col);
            }
            ActivityKind::Hostile => {
                self.crime_heat_bps = (self.crime_heat_bps + 220).min(10_000);
                if let Some(ni) = target_npc {
                    self.agents.stun_ticks[ni] = self.agents.stun_ticks[ni].max(36);
                    self.agents.ai_state[ni] = AI_FLEE;
                }
                self.screen_shake_bps = self.screen_shake_bps.max(2_200);
                self.emit_audio(SimAudioKind::BladeArc, 0.0, 0.72);
                self.push_log("【怒目挑衅】冷喝立威震慑四座！警戒+220", col);
            }
            ActivityKind::Humor => {
                self.crime_heat_bps = (self.crime_heat_bps - 180).max(0);
                self.player.qi_x10 = (self.player.qi_x10 + 140).min(self.player.max_qi_x10);
                self.emit_audio(SimAudioKind::SocialChime, 0.0, 0.76);
                self.push_log("【开怀谐谑】妙语连珠逗笑满座，内力+14 · 警戒-180", col);
            }
            ActivityKind::Steal => {
                let bonus = self.hero_build.weapon_class.steal_bonus_bps();
                let success_bps = (6_800 + bonus).min(9_200);
                let crime_rng = self.rng.stream(RngStreamId::Crime);
                let ok = crime_rng.chance_bps(success_bps);
                if ok {
                    let haul = crime_rng.range_i32(180, 420) as u32;
                    self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(haul);
                    self.hero_build.pantry.add(MaterialKind::AmberResin, 1);
                    self.crime_heat_bps = (self.crime_heat_bps + 160).min(10_000);
                    self.emit_audio(SimAudioKind::CoinSteal, 0.0, 0.80);
                    self.push_log(
                        format!("【妙手空空】潜影探囊得手！顺得 {haul}文 与松烟琥珀×1"),
                        col,
                    );
                } else {
                    self.crime_heat_bps = (self.crime_heat_bps + 680).min(10_000);
                    self.emit_audio(SimAudioKind::GateSwitch, 0.0, 0.78);
                    self.push_log(
                        "【暗窃失手】被路人发觉高呼捉贼！官府警戒+680",
                        [1.0, 0.36, 0.24],
                    );
                }
            }
            ActivityKind::PickFruit => {
                let mut picked = MaterialKind::HoneyPeach;
                // Harvest closest unharvested orchard fruit node if nearby, else pluck directly from tree bough
                let r2 = 6_200i64 * 6_200i64;
                for (i, n) in self.scene.resource_nodes.iter().enumerate() {
                    let mk = MaterialKind::from_u8(n.material_u8);
                    if !matches!(
                        mk,
                        MaterialKind::HoneyPeach
                            | MaterialKind::MandarinOrange
                            | MaterialKind::SnowPear
                    ) {
                        continue;
                    }
                    let dx = i64::from(n.x_mm - px);
                    let dz = i64::from(n.z_mm - pz);
                    if dx * dx + dz * dz <= r2 {
                        picked = mk;
                        if i < self.node_harvested.len() {
                            self.node_harvested[i] = true;
                        }
                        break;
                    }
                }
                self.hero_build.pantry.add(picked, 2);
                self.player.hp = (self.player.hp + 25).min(self.player.max_hp);
                self.emit_audio(SimAudioKind::HerbGather, 0.0, 0.84);
                self.push_log(
                    format!("【采摘鲜果】登枝摘得 {} ×2 · 气血+25", picked.label_zh()),
                    col,
                );
            }
            ActivityKind::Robbery => {
                let crime_rng = self.rng.stream(RngStreamId::Crime);
                let haul = crime_rng.range_i32(380, 760) as u32;
                self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(haul);
                self.hero_build.pantry.add(MaterialKind::LongjingTea, 1);
                self.crime_heat_bps = (self.crime_heat_bps + 1_150).min(10_000);
                if let Some(ni) = target_npc {
                    self.agents.stun_ticks[ni] = self.agents.stun_ticks[ni].max(42);
                    self.agents.ai_state[ni] = AI_FLEE;
                }
                self.screen_shake_bps = self.screen_shake_bps.max(3_600);
                self.emit_audio(SimAudioKind::CoinSteal, 0.0, 0.92);
                self.push_log(
                    format!("【拦路劫掠】亮刃威逼夺得 {haul}文 与茶货！通缉警戒+1150"),
                    col,
                );
            }
            ActivityKind::Relax => {
                self.crime_heat_bps = (self.crime_heat_bps - 120).max(0);
                self.player.hp = (self.player.hp + 40).min(self.player.max_hp);
                self.player.qi_x10 = (self.player.qi_x10 + 180).min(self.player.max_qi_x10);
                self.emit_audio(SimAudioKind::SocialChime, 0.0, 0.62);
                self.push_log("【闲坐赏景】倚栏观花听风，心境澄明 · 气血内力缓复", col);
            }
            ActivityKind::Entertainment => {
                self.hero_build.grant_combat_insight(ElemAxis::Ice, 28);
                self.hero_build.grant_combat_insight(ElemAxis::Poison, 22);
                self.hero_build.pantry.rest_buff_ticks =
                    self.hero_build.pantry.rest_buff_ticks.max(2_400);
                self.recompute_hero_stats();
                self.emit_audio(SimAudioKind::GuqinChord, 0.0, 0.92);
                self.push_log("【抚琴观戏】轻拨七弦雅乐和鸣说书台，心法悟性+50", col);
            }
        }
        true
    }

    fn try_release_ultimate(&mut self) {
        let page = self.deck.active_page as u8;
        self.player.rage_bps = 0;
        self.player.ultimate_iframe_ticks = 42;
        self.player.super_armor_ticks = 60;
        self.player.action_ticks = 30;
        self.player.action_total = 30;
        self.player.cancel_tick_gate = 0;
        self.player.active_ultimate_page = page;
        self.ultimates_cast_total = self.ultimates_cast_total.saturating_add(1);
        self.skill_casts_total = self.skill_casts_total.saturating_add(1);

        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let yaw = self.player.yaw_u16;
        let cx = px + (cos_bps(yaw) * 2_200) / 10_000;
        let cz = pz + (sin_bps(yaw) * 2_200) / 10_000;
        let fury_mult = 100 + i32::from(self.player.fury_ramp_stacks) * 6;
        let burst_dmg = (118 * fury_mult) / 100;
        let pulse_dmg = (34 * fury_mult) / 100;
        self.emit_audio(SimAudioKind::UltimateRelease, 0.0, 1.0);
        self.hitstop_ticks = 5;
        self.screen_shake_bps = self.screen_shake_bps.max(8_400);

        let (name_zh, vfx_kind, field_kind, decal_kind, axis, radius, col, hdr, chill, burn, fiery) =
            match page {
                0 => (
                    "万剑归宗",
                    SimVfxKind::SwordRainUltimate,
                    SkillFieldKind::SwordRainUlt,
                    DecalKind::InkSlash,
                    ElemAxis::Poison,
                    6_200,
                    [0.18, 0.86, 0.72],
                    [0.65, 3.80, 2.95],
                    0,
                    0,
                    false,
                ),
                1 => (
                    "九阳焚天阵",
                    SimVfxKind::MagmaCalderaUltimate,
                    SkillFieldKind::MagmaDomainUlt,
                    DecalKind::ScorchMark,
                    ElemAxis::Fire,
                    6_400,
                    [1.00, 0.40, 0.12],
                    [5.80, 1.85, 0.24],
                    0,
                    240,
                    true,
                ),
                _ => (
                    "九霄引雷劫",
                    SimVfxKind::StormJudgementUltimate,
                    SkillFieldKind::StormJudgementUlt,
                    DecalKind::ThunderSeal,
                    ElemAxis::Xuan,
                    6_400,
                    [0.62, 0.48, 1.00],
                    [3.60, 2.40, 6.80],
                    0,
                    0,
                    true,
                ),
            };

        self.emit_vfx(vfx_kind, cx, 120, cz, yaw, radius, 2, true, col, hdr);
        self.add_decal(decal_kind, cx, cz, (radius * 78) / 100, yaw);
        self.spawn_skill_field(field_kind, cx, cz, radius, pulse_dmg, 22, 180, yaw, col);
        let (hits, smashed) = self.apply_arc_damage(
            cx, cz, yaw, radius, 32_767, burst_dmg, 11_400, 56, chill, burn, fiery, axis,
        );
        self.spawn_debris(cx, 720, cz, PropMaterial::IronBrazier, 18, yaw, fiery);
        self.alert_witnesses(cx, cz, 22_000, 180 * hits as i32);
        self.push_log(
            format!("绝学·【{name_zh}】 破阵 {hits} 敌 · 震碎 {smashed} 物"),
            [0.99, 0.84, 0.36],
        );
    }

    fn try_release_active_offering(&mut self, charge_stage: u8) {
        let idx = self.deck.active_index();
        if self.deck.cooldowns[idx] > 0 {
            return;
        }
        let skill = self.deck.skills[idx].clone();
        let cost_x10 = skill.qi_cost * 10;
        if self.player.qi_x10 < cost_x10 {
            return;
        }
        let was_dc = self.player.in_dc_window();
        self.player.qi_x10 -= cost_x10;
        let reduced_cd =
            ((i32::from(skill.cooldown_ticks) * (10_000 - self.computed_stats.cdr_bps)) / 10_000)
                .max(8) as u16;
        self.deck.cooldowns[idx] = reduced_cd;
        let empowered = self.deck.empowered && skill.delivery != DeliveryKind::QiEmpower;
        if empowered {
            self.deck.empowered = false;
        }
        self.skill_casts_total += 1;
        self.grant_rage_bps(460 + u16::from(charge_stage) * 180);

        if was_dc {
            self.player.last_dc_count = self.player.last_dc_count.saturating_add(1);
            self.player.dc_flash_ticks = 24;
            self.player.fury_ramp_stacks = self.player.fury_ramp_stacks.saturating_add(1).min(8);
            self.player.fury_ramp_timer = 300;
            self.grant_rage_bps(1_250);
            self.emit_audio(SimAudioKind::DelayCancel, 0.0, 0.68);
            self.emit_vfx(
                SimVfxKind::CancelFlash,
                self.player.x_mm,
                920,
                self.player.z_mm,
                self.player.yaw_u16,
                1_850,
                1,
                true,
                [0.24, 0.92, 0.78],
                [0.75, 3.80, 3.10],
            );
        }
        if charge_stage >= 2 {
            self.player.super_armor_ticks = self.player.super_armor_ticks.max(28);
        }

        let axis = ElemAxis::from_element(skill.element);
        let stage_mult = match charge_stage {
            2 => 180,
            1 => 135,
            _ => 100,
        };
        let emp_mult = if empowered { 155 } else { 100 };
        let fury_mult = 100 + i32::from(self.player.fury_ramp_stacks) * 6;
        let damage = (skill.base_power * stage_mult * emp_mult * fury_mult) / 1_000_000;
        let rad_mult = 100 + i32::from(charge_stage) * 14 + if empowered { 26 } else { 0 };
        let radius = (skill.range_mm * rad_mult) / 100;

        let total_anim = skill.windup_ticks + skill.active_ticks + skill.recovery_ticks;
        self.player.action_ticks = total_anim;
        self.player.action_total = total_anim;
        self.player.cancel_tick_gate = total_anim.saturating_sub(skill.cancel_tick);
        self.player.last_delivery = skill.delivery;
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let yaw = self.player.yaw_u16;
        let fx = cos_bps(yaw);
        let fz = sin_bps(yaw);
        let stage_tag = match (charge_stage, empowered) {
            (_, true) => "【墨鸣·蓄劲】",
            (2, false) => "【墨鸣满蓄】",
            (1, false) => "【蓄势】",
            _ => "",
        };

        let mut hits = 0usize;
        let mut smashed = 0usize;

        let cast_sfx = match skill.delivery {
            DeliveryKind::BladeArc => SimAudioKind::BladeArc,
            DeliveryKind::Whirlwind => SimAudioKind::Whirlwind,
            DeliveryKind::KnifeFan => SimAudioKind::KnifeFan,
            DeliveryKind::FireMeteor => SimAudioKind::FireMeteor,
            DeliveryKind::FrostFan => SimAudioKind::FrostFan,
            DeliveryKind::ThunderPillar => SimAudioKind::ThunderStrike,
            DeliveryKind::MeridianDash => SimAudioKind::MeridianDash,
            DeliveryKind::SnareNet => SimAudioKind::SnareNet,
            DeliveryKind::QiEmpower => SimAudioKind::QiEmpower,
        };
        let cast_gain = 0.76 + f32::from(charge_stage) * 0.12 + if empowered { 0.12 } else { 0.0 };
        self.emit_audio(cast_sfx, 0.0, cast_gain.min(1.0));

        match skill.delivery {
            DeliveryKind::BladeArc => {
                // Step forward slightly for meaty blade momentum (respecting subterranean tomb bounds!).
                let px0 = self.player.x_mm;
                let pz0 = self.player.z_mm;
                self.player.x_mm += (fx * 680) / 10_000;
                self.player.z_mm += (fz * 680) / 10_000;
                let recovered = self.constrain_market_player(px0, pz0, self.player.elevation_mm);
                if self.active_tomb.active_inside {
                    if !self
                        .active_tomb
                        .layout
                        .is_walkable(self.player.x_mm, self.player.z_mm)
                    {
                        self.player.x_mm = px0;
                        self.player.z_mm = pz0;
                    }
                } else if !recovered {
                    self.scene.resolve_circle_collision(
                        &mut self.player.x_mm,
                        &mut self.player.z_mm,
                        PLAYER_RADIUS_MM,
                        true,
                    );
                }
                self.constrain_lake_motion(px0, pz0);
                let cx = self.player.x_mm + (fx * 1_050) / 10_000;
                let cz = self.player.z_mm + (fz * 1_050) / 10_000;
                self.emit_vfx(
                    SimVfxKind::BladeArcWave,
                    cx,
                    1_050,
                    cz,
                    yaw,
                    radius,
                    charge_stage,
                    empowered,
                    skill.color_rgb,
                    skill.hdr_rgb,
                );
                self.add_decal(
                    DecalKind::InkSlash,
                    cx + (fx * 1_100) / 10_000,
                    cz + (fz * 1_100) / 10_000,
                    1_900,
                    yaw,
                );
                let (h, b) = self.apply_arc_damage(
                    px,
                    pz,
                    yaw,
                    radius,
                    skill.arc_half_u16,
                    damage,
                    6_400,
                    0,
                    0,
                    0,
                    false,
                    axis,
                );
                hits += h;
                smashed += b;
                self.screen_shake_bps = self
                    .screen_shake_bps
                    .max(2_400 + i32::from(charge_stage) * 1_200);
            }
            DeliveryKind::Whirlwind => {
                self.emit_vfx(
                    SimVfxKind::WhirlwindVortex,
                    px,
                    950,
                    pz,
                    yaw,
                    radius,
                    charge_stage,
                    empowered,
                    skill.color_rgb,
                    skill.hdr_rgb,
                );
                self.add_decal(DecalKind::InkSlash, px, pz, (radius * 72) / 100, yaw);
                let (h, b) = self.apply_arc_damage(
                    px, pz, yaw, radius, 32_767, damage, 9_200, 12, 0, 0, false, axis,
                );
                hits += h;
                smashed += b;
                self.screen_shake_bps = self
                    .screen_shake_bps
                    .max(3_600 + i32::from(charge_stage) * 1_200);
            }
            DeliveryKind::KnifeFan => {
                let count: i32 = if charge_stage >= 2 || empowered { 7 } else { 5 };
                let step_ang: i32 = 1_550;
                let half = (count - 1) / 2;
                for k in -half..=half {
                    let a = yaw.wrapping_add((k * step_ang) as i16 as u16);
                    let id = self.alloc_id();
                    self.projectiles.push(Projectile {
                        id,
                        kind: ProjectileKind::ThrowingKnife,
                        x_mm: px + (cos_bps(a) * 620) / 10_000,
                        y_mm: self.player.elevation_mm + 1_120,
                        z_mm: pz + (sin_bps(a) * 620) / 10_000,
                        vx_mm: (cos_bps(a) * 24_500) / 10_000,
                        vz_mm: (sin_bps(a) * 24_500) / 10_000,
                        yaw_u16: a,
                        damage,
                        ttl_ticks: 34,
                        charge_stage,
                        empowered,
                    });
                }
                self.emit_vfx(
                    SimVfxKind::HitSpark,
                    px + (fx * 650) / 10_000,
                    1_120,
                    pz + (fz * 650) / 10_000,
                    yaw,
                    950,
                    charge_stage,
                    empowered,
                    skill.color_rgb,
                    skill.hdr_rgb,
                );
                self.screen_shake_bps = self.screen_shake_bps.max(1_400);
            }
            DeliveryKind::FireMeteor => {
                let cx = px + (fx * 2_950) / 10_000;
                let cz = pz + (fz * 2_950) / 10_000;
                self.emit_vfx(
                    SimVfxKind::FireMeteorLotus,
                    cx,
                    120,
                    cz,
                    yaw,
                    radius,
                    charge_stage,
                    empowered,
                    skill.color_rgb,
                    skill.hdr_rgb,
                );
                self.add_decal(DecalKind::ScorchMark, cx, cz, (radius * 78) / 100, yaw);
                // Persist molten caldera field independently when delay-canceled (`dc`) into follow-up art.
                self.spawn_skill_field(
                    SkillFieldKind::FlameCaldera,
                    cx,
                    cz,
                    (radius * 76) / 100,
                    (damage / 4).max(12),
                    28,
                    148,
                    yaw,
                    skill.color_rgb,
                );
                let (h, b) = self.apply_arc_damage(
                    cx, cz, yaw, radius, 32_767, damage, 10_500, 18, 0, 210, true, axis,
                );
                hits += h;
                smashed += b;
                // Spray extra incandescent floating embers
                self.spawn_debris(cx, 600, cz, PropMaterial::IronBrazier, 20, yaw, true);
                self.screen_shake_bps = self
                    .screen_shake_bps
                    .max(5_800 + i32::from(charge_stage) * 1_400);
            }
            DeliveryKind::FrostFan => {
                let cx = px + (fx * 900) / 10_000;
                let cz = pz + (fz * 900) / 10_000;
                self.emit_vfx(
                    SimVfxKind::FrostSpikeFan,
                    cx,
                    120,
                    cz,
                    yaw,
                    radius,
                    charge_stage,
                    empowered,
                    skill.color_rgb,
                    skill.hdr_rgb,
                );
                let fc_x = px + (fx * 3_000) / 10_000;
                let fc_z = pz + (fz * 3_000) / 10_000;
                self.add_decal(DecalKind::FrostCrust, fc_x, fc_z, (radius * 58) / 100, yaw);
                self.spawn_skill_field(
                    SkillFieldKind::FrostStorm,
                    fc_x,
                    fc_z,
                    (radius * 62) / 100,
                    (damage / 4).max(10),
                    30,
                    148,
                    yaw,
                    skill.color_rgb,
                );
                let (h, b) = self.apply_arc_damage(
                    px,
                    pz,
                    yaw,
                    radius,
                    skill.arc_half_u16,
                    damage,
                    4_800,
                    10,
                    240,
                    0,
                    false,
                    axis,
                );
                hits += h;
                smashed += b;
                self.screen_shake_bps = self.screen_shake_bps.max(3_200);
            }
            DeliveryKind::ThunderPillar => {
                let cx = px + (fx * 3_950) / 10_000;
                let cz = pz + (fz * 3_950) / 10_000;
                self.emit_vfx(
                    SimVfxKind::ThunderSkyBolt,
                    cx,
                    80,
                    cz,
                    yaw,
                    radius,
                    charge_stage,
                    empowered,
                    skill.color_rgb,
                    skill.hdr_rgb,
                );
                self.add_decal(DecalKind::ThunderSeal, cx, cz, (radius * 76) / 100, yaw);
                self.spawn_skill_field(
                    SkillFieldKind::ThunderArray,
                    cx,
                    cz,
                    (radius * 72) / 100,
                    (damage / 4).max(12),
                    32,
                    156,
                    yaw,
                    skill.color_rgb,
                );
                let (h, b) = self.apply_arc_damage(
                    cx, cz, yaw, radius, 32_767, damage, 6_200, 125, 0, 0, true, axis,
                );
                hits += h;
                smashed += b;
                self.screen_shake_bps = self
                    .screen_shake_bps
                    .max(6_800 + i32::from(charge_stage) * 1_400);
            }
            DeliveryKind::MeridianDash => {
                // High-speed stepped pierce thrust emitting 5 cyan-gold shadow ghosts & shattering props in path.
                let steps = 5;
                let step_len = radius / steps;
                for s_idx in 0..steps {
                    self.emit_vfx(
                        SimVfxKind::DashAfterimage,
                        self.player.x_mm,
                        0,
                        self.player.z_mm,
                        yaw,
                        680,
                        2,
                        empowered,
                        skill.color_rgb,
                        skill.hdr_rgb,
                    );
                    let px0 = self.player.x_mm;
                    let pz0 = self.player.z_mm;
                    self.player.x_mm += (fx * step_len) / 10_000;
                    self.player.z_mm += (fz * step_len) / 10_000;
                    let recovered =
                        self.constrain_market_player(px0, pz0, self.player.elevation_mm);
                    if self.active_tomb.active_inside {
                        if !self
                            .active_tomb
                            .layout
                            .is_walkable(self.player.x_mm, self.player.z_mm)
                        {
                            self.player.x_mm = px0;
                            self.player.z_mm = pz0;
                        }
                    } else if !recovered
                        && let Some(door_idx) = self.scene.resolve_circle_collision(
                            &mut self.player.x_mm,
                            &mut self.player.z_mm,
                            PLAYER_RADIUS_MM,
                            true,
                        )
                    {
                        self.damage_prop(door_idx, damage * 2, yaw, false);
                        smashed += 1;
                    }
                    self.constrain_lake_motion(px0, pz0);
                    if s_idx == steps - 1 {
                        self.emit_vfx(
                            SimVfxKind::MeridianPierceCone,
                            self.player.x_mm + (fx * 1_250) / 10_000,
                            1_080,
                            self.player.z_mm + (fz * 1_250) / 10_000,
                            yaw,
                            3_600 + i32::from(charge_stage) * 600,
                            charge_stage,
                            empowered,
                            skill.color_rgb,
                            skill.hdr_rgb,
                        );
                    }
                    let (h, b) = self.apply_arc_damage(
                        self.player.x_mm,
                        self.player.z_mm,
                        yaw,
                        2_450,
                        32_767,
                        damage,
                        7_600,
                        48,
                        0,
                        0,
                        false,
                        axis,
                    );
                    hits += h;
                    smashed += b;
                }
                self.screen_shake_bps = self.screen_shake_bps.max(4_400);
            }
            DeliveryKind::SnareNet => {
                let id = self.alloc_id();
                self.projectiles.push(Projectile {
                    id,
                    kind: ProjectileKind::SnareNet,
                    x_mm: px + (fx * 850) / 10_000,
                    y_mm: self.player.elevation_mm + 1_050,
                    z_mm: pz + (fz * 850) / 10_000,
                    vx_mm: (fx * 15_500) / 10_000,
                    vz_mm: (fz * 15_500) / 10_000,
                    yaw_u16: yaw,
                    damage,
                    ttl_ticks: 26,
                    charge_stage,
                    empowered,
                });
                self.screen_shake_bps = self.screen_shake_bps.max(1_600);
            }
            DeliveryKind::QiEmpower => {
                self.deck.empowered = true;
                self.player.qi_x10 = (self.player.qi_x10 + 320).min(self.player.max_qi_x10);
                self.emit_vfx(
                    SimVfxKind::QiEmpowerDome,
                    px,
                    120,
                    pz,
                    yaw,
                    radius,
                    charge_stage.max(1),
                    true,
                    skill.color_rgb,
                    skill.hdr_rgb,
                );
                self.add_decal(DecalKind::ThunderSeal, px, pz, 2_500, yaw);
                let (h, b) = self.apply_arc_damage(
                    px, pz, yaw, radius, 32_767, damage, 8_400, 20, 0, 0, false, axis,
                );
                hits += h;
                smashed += b;
                self.screen_shake_bps = self.screen_shake_bps.max(2_800);
            }
        }

        if hits > 0 || smashed >= 2 {
            self.hitstop_ticks = if charge_stage >= 2 || empowered { 4 } else { 2 };
            self.alert_witnesses(px, pz, 18_000, 120 * hits as i32);
        }
        let dc_prefix = if was_dc { "断招·" } else { "" };
        self.push_log(
            if hits > 0 || smashed > 0 {
                format!(
                    "{dc_prefix}{stage_tag}【{}】 命中 {hits} · 损毁 {smashed}",
                    skill.display_name
                )
            } else {
                format!("{dc_prefix}{stage_tag}【{}】", skill.display_name)
            },
            skill.color_rgb,
        );
    }

    fn add_crime_heat(&mut self, delta: i32) {
        let prev = self.wanted_stars();
        self.crime_heat_bps = (self.crime_heat_bps + delta).clamp(0, 10_000);
        let now = self.wanted_stars();
        if now > prev {
            self.push_log(
                format!("六扇门通缉热度升至 {now} 级！捕快正赶往事发地"),
                [0.98, 0.38, 0.34],
            );
        }
    }

    fn alert_witnesses(&mut self, ox: i32, oz: i32, radius_mm: i32, heat_delta: i32) {
        let mut saw = false;
        let t0 = self.agents.tier0_count;
        let r2 = i64::from(radius_mm) * i64::from(radius_mm);
        for i in 0..t0 {
            if self.agents.ai_state[i] == AI_DEAD {
                continue;
            }
            let wx = self.agents.rel_x_mm[i];
            let wz = self.agents.rel_z_mm[i];
            let dx = i64::from(wx - ox);
            let dz = i64::from(wz - oz);
            let d2 = dx * dx + dz * dz;
            if d2 > r2 {
                continue;
            }
            // M86 AEGIS Physical Line-of-Sight Verification: wall-occluded NPCs cannot hallucinate
            // sightings through solid Song masonry walls!
            let clear_los =
                crate::aegis_crowd::has_clear_los_mm(wx, wz, ox, oz, &self.aegis_wall_boxes);
            if !clear_los {
                self.aegis_metrics.los_blocked_false_reports = self
                    .aegis_metrics
                    .los_blocked_false_reports
                    .saturating_add(1);
                continue;
            }
            let dist_mm = crate::aegis_crowd::isqrt_u64(d2 as u64) as i32;
            match Faction::from_u8(self.agents.faction[i]) {
                Faction::Civilian
                | Faction::Merchant
                | Faction::Scholar
                | Faction::Monk
                | Faction::WildlingDeer
                | Faction::WildlingCrane => {
                    self.agents.ai_state[i] = AI_FLEE;
                    self.agents.morale[i] = self.agents.morale[i].saturating_sub(45);
                    if fac_is_human(self.agents.faction[i]) {
                        saw = true;
                        self.aegis_metrics.los_verified_sightings =
                            self.aegis_metrics.los_verified_sightings.saturating_add(1);
                        self.sighting_ledger.record_verified_sighting(
                            self.tick,
                            i as u16,
                            self.agents.faction[i],
                            crate::aegis_crowd::SightingEventKind::StreetBrawl,
                            ox,
                            oz,
                            dist_mm,
                        );
                    }
                }
                Faction::SixDoorsConstable => {
                    saw = true;
                    self.aegis_metrics.los_verified_sightings =
                        self.aegis_metrics.los_verified_sightings.saturating_add(1);
                    self.sighting_ledger.record_verified_sighting(
                        self.tick,
                        i as u16,
                        self.agents.faction[i],
                        crate::aegis_crowd::SightingEventKind::SixDoorsAlert,
                        ox,
                        oz,
                        dist_mm,
                    );
                }
                Faction::BlackwindBandit
                | Faction::WildlingWolf
                | Faction::WildlingBoar
                | Faction::WildlingTiger => {
                    if self.agents.ai_state[i] == AI_IDLE {
                        self.agents.ai_state[i] = AI_CHASE;
                    }
                }
                Faction::Player => {}
            }
        }
        if saw && heat_delta > 0 {
            self.add_crime_heat(heat_delta);
        }
    }

    fn step_projectiles(&mut self) {
        let mut proj = std::mem::take(&mut self.projectiles);
        let mut keep = Vec::with_capacity(proj.len());
        for mut p in proj.drain(..) {
            if p.ttl_ticks == 0 {
                if p.kind == ProjectileKind::SnareNet {
                    self.detonate_snare_net(
                        p.x_mm,
                        p.z_mm,
                        p.yaw_u16,
                        p.damage,
                        p.charge_stage,
                        p.empowered,
                    );
                }
                continue;
            }
            p.ttl_ticks -= 1;
            p.x_mm += (p.vx_mm * DT_60HZ_Q16) >> 16;
            p.z_mm += (p.vz_mm * DT_60HZ_Q16) >> 16;

            if self.scene.point_hits_wall(p.x_mm, p.z_mm) {
                if p.kind == ProjectileKind::SnareNet {
                    self.detonate_snare_net(
                        p.x_mm,
                        p.z_mm,
                        p.yaw_u16,
                        p.damage,
                        p.charge_stage,
                        p.empowered,
                    );
                } else {
                    self.emit_vfx(
                        SimVfxKind::HitSpark,
                        p.x_mm,
                        p.y_mm,
                        p.z_mm,
                        p.yaw_u16,
                        520,
                        0,
                        false,
                        [0.9, 0.95, 1.0],
                        [4.5, 5.2, 6.2],
                    );
                }
                continue;
            }

            let mut consumed = false;
            // Agent hit via spatial grid
            let mut hit_agent = None;
            self.agents.spatial.query_rect(p.x_mm, p.z_mm, 620, |idx| {
                if hit_agent.is_some() {
                    return;
                }
                let i = idx as usize;
                let fac = Faction::from_u8(self.agents.faction[i]);
                let valid = matches!(
                    fac,
                    Faction::BlackwindBandit
                        | Faction::WildlingWolf
                        | Faction::WildlingBoar
                        | Faction::WildlingTiger
                ) || (fac == Faction::SixDoorsConstable && self.wanted_stars() >= 1);
                if !valid || self.agents.ai_state[i] == AI_DEAD {
                    return;
                }
                let dx = i64::from(self.agents.rel_x_mm[i] - p.x_mm);
                let dz = i64::from(self.agents.rel_z_mm[i] - p.z_mm);
                if dx * dx + dz * dz <= 620 * 620 {
                    hit_agent = Some(i);
                }
            });
            if let Some(ai) = hit_agent {
                match p.kind {
                    ProjectileKind::ThrowingKnife => {
                        self.damage_agent(
                            ai,
                            p.damage,
                            p.yaw_u16,
                            2_800,
                            0,
                            0,
                            0,
                            false,
                            ElemAxis::Poison,
                        );
                        consumed = true;
                    }
                    ProjectileKind::SnareNet => {
                        self.detonate_snare_net(
                            p.x_mm,
                            p.z_mm,
                            p.yaw_u16,
                            p.damage,
                            p.charge_stage,
                            p.empowered,
                        );
                        consumed = true;
                    }
                    ProjectileKind::LiumaiWave => {
                        // Piercing high-speed meridian crescent blade!
                        self.damage_agent(
                            ai,
                            p.damage,
                            p.yaw_u16,
                            2_400,
                            6,
                            0,
                            0,
                            false,
                            ElemAxis::Xuan,
                        );
                        self.emit_vfx(
                            SimVfxKind::HitSpark,
                            p.x_mm,
                            p.y_mm,
                            p.z_mm,
                            p.yaw_u16,
                            720,
                            1,
                            true,
                            [0.28, 0.90, 1.0],
                            [1.8, 5.2, 6.4],
                        );
                        // Pierces through targets cleanly (consumed only after brief range cap)
                        p.ttl_ticks = p.ttl_ticks.saturating_sub(8);
                    }
                }
            }
            if !consumed
                && matches!(
                    p.kind,
                    ProjectileKind::ThrowingKnife | ProjectileKind::LiumaiWave
                )
            {
                for pi in 0..self.scene.props.len() {
                    let prop = &self.scene.props[pi];
                    if prop.is_destroyed {
                        continue;
                    }
                    let r = i64::from(prop.kind.radius_mm() + 240);
                    let dx = i64::from(prop.x_mm - p.x_mm);
                    let dz = i64::from(prop.z_mm - p.z_mm);
                    if dx * dx + dz * dz <= r * r {
                        self.damage_prop(pi, p.damage, p.yaw_u16, false);
                        if p.kind == ProjectileKind::ThrowingKnife {
                            consumed = true;
                        }
                        break;
                    }
                }
            }
            if !consumed {
                keep.push(p);
            }
        }
        self.projectiles = keep;
    }

    fn detonate_snare_net(&mut self, x: i32, z: i32, yaw: u16, damage: i32, stage: u8, emp: bool) {
        let radius = 3_400 + i32::from(stage) * 550 + if emp { 850 } else { 0 };
        self.emit_vfx(
            SimVfxKind::SnareNetBurst,
            x,
            260,
            z,
            yaw,
            radius,
            stage,
            emp,
            [0.92, 0.74, 0.34],
            [5.0, 3.8, 1.3],
        );
        self.add_decal(DecalKind::SnareWeb, x, z, (radius * 84) / 100, yaw);
        let t0 = self.agents.tier0_count;
        filter_within_radius_sq(
            &self.agents.rel_x_mm[..t0],
            &self.agents.rel_z_mm[..t0],
            x,
            z,
            radius,
            &mut self.query_scratch,
        );
        let caught = std::mem::take(&mut self.query_scratch);
        for &idx in &caught {
            let i = idx as usize;
            let fac = Faction::from_u8(self.agents.faction[i]);
            if self.agents.ai_state[i] != AI_DEAD
                && matches!(fac, Faction::BlackwindBandit | Faction::SixDoorsConstable)
            {
                self.agents.snare_ticks[i] = 200;
                self.damage_agent(i, damage, yaw, 900, 28, 0, 0, false, ElemAxis::Poison);
            }
        }
        self.query_scratch = caught;
    }

    /// Charter Law 3 (`combat_physics_v2_enabled == true` ONLY — 0% legacy impact!):
    /// Smoothly opens a wide `7.2–8.3 m` martial flank-watch perimeter for recruited companions
    /// (`LinWan`, `SuShusheng`, `ZhanButou`) during live melee/VFX clashes so allies never stand
    /// calmly `2.3 m` inside lethal swinging blades or photobomb the foreground camera!
    fn step_v2_companion_duel_perimeter(&mut self) {
        let cx = self.combat_physics_v2.witness_clash_x_mm;
        let cz = self.combat_physics_v2.witness_clash_z_mm;
        let tick = self.tick;
        for m in &mut self.companion_squad.members {
            m.combo_cooldown_ticks = m.combo_cooldown_ticks.saturating_sub(1);
            m.active_combo_ticks = m.active_combo_ticks.saturating_sub(1);
            if !m.recruited || m.active_combo_ticks > 0 {
                continue;
            }
            let dx_c = m.x_mm - cx;
            let dz_c = m.z_mm - cz;
            let d2_c = i64::from(dx_c) * i64::from(dx_c) + i64::from(dz_c) * i64::from(dz_c);
            let d_mm = isqrt_u64(d2_c as u64) as i32;
            let ring_target_mm = 7_200 + (m.id as i32) * 550;
            let (desire_vx, desire_vz) = if d_mm < ring_target_mm {
                let on_corridor = !m.is_indoors
                    && m.floor_level == 0
                    && (-28_000..=28_000).contains(&m.x_mm)
                    && (1_200..=10_600).contains(&m.z_mm);
                let stalled = m.vx_mm.abs() + m.vz_mm.abs() < 1_100;
                let escape_yaw = if on_corridor
                    && (!(5_400..=8_000).contains(&m.z_mm) || stalled || d_mm < 5_500)
                {
                    let prefer_east = match m.id {
                        crate::companion_squad::CompanionId::LinWan => false,
                        crate::companion_squad::CompanionId::SuShusheng => true,
                        crate::companion_squad::CompanionId::ZhanButou => dx_c >= 0,
                    };
                    let esc_dx = if prefer_east { 4_200 } else { -4_200 };
                    let esc_dz = (6_600 - m.z_mm).clamp(-1_600, 1_600);
                    atan2_u16(esc_dz, esc_dx)
                } else {
                    let base = atan2_u16(dz_c, dx_c);
                    if stalled {
                        let tangent: u16 = if (m.id as u8).is_multiple_of(2) {
                            14_000
                        } else {
                            65_536u32.wrapping_sub(14_000) as u16
                        };
                        base.wrapping_add(tangent)
                    } else {
                        base
                    }
                };
                let spd = if d_mm < 5_800 { 4_200 } else { 3_400 };
                (
                    (cos_bps(escape_yaw) * spd) / 10_000,
                    (sin_bps(escape_yaw) * spd) / 10_000,
                )
            } else {
                (0, 0)
            };
            let prev_vx = m.vx_mm;
            let prev_vz = m.vz_mm;
            m.vx_mm = (prev_vx * 45 + desire_vx * 55) / 100;
            m.vz_mm = (prev_vz * 45 + desire_vz * 55) / 100;
            // Inside Qinghe's commercial street, `finish_market_steps` integrates `m.market_step()`
            // cleanly around stalls and pedestrians; outside it, integrate directly here.
            if m.market_step().is_none() {
                m.x_mm = m.x_mm.saturating_add(m.vx_mm / 60);
                m.z_mm = m.z_mm.saturating_add(m.vz_mm / 60);
                m.update_gait_at_tick(tick, cx, cz);
            }
        }
    }

    /// Charter Law 3 (`combat_physics_v2_enabled == true` ONLY — 0% legacy impact!):
    /// Detects active melee/VFX clashes around Hero or nearby hostiles and immediately triggers
    /// pure-integer recoil + flee steering for non-combatant Tier-0 civilians within `8.5 m`
    /// (with M86 AEGIS wall/room LOS isolation) to form a credible `6.5–8.5 m` spectator/flee ring!
    fn update_v2_witness_clash_beacon(&mut self, intent: &PlayerIntent) {
        const CLASH_TRIGGER_RADIUS_MM: i64 = 8_500;
        const CLASH_HOLD_TICKS: u16 = 90;
        const WITNESS_RECOIL_TICKS: u8 = 8;

        let t0 = self.agents.tier0_count;
        if self.combat_physics_v2.witness_recoil_ticks.len() < t0 {
            self.combat_physics_v2.witness_recoil_ticks.resize(t0, 0);
        }

        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let pfloor = self.player.floor_level;
        let p_indoors = self.player.active_building.is_some();
        let wanted = self.wanted_stars();

        let hero_clashing = self.player.action_ticks > 0
            || intent.freeform_compound_strike.is_some()
            || intent.freeform_shove_pressed
            || self.combat_physics_v2.snapshot.bind_active
            || !self.destructible_break_events_v2.is_empty();

        // Check nearest active hostile duelist engaging within `6.5 m` of Hero on the same floor.
        let mut nearest_hostile: Option<(i64, i32, i32)> = None;
        let mut hostile_engaging = false;
        for i in 0..t0 {
            if self.agents.ai_state[i] == AI_DEAD || self.agents.floor_level[i] != pfloor {
                continue;
            }
            let fac = Faction::from_u8(self.agents.faction[i]);
            let is_hostile = matches!(
                fac,
                Faction::BlackwindBandit
                    | Faction::WildlingWolf
                    | Faction::WildlingBoar
                    | Faction::WildlingTiger
            ) || (fac == Faction::SixDoorsConstable && wanted >= 1);
            if !is_hostile {
                continue;
            }
            let hx = self.agents.rel_x_mm[i];
            let hz = self.agents.rel_z_mm[i];
            let dx = i64::from(hx - px);
            let dz = i64::from(hz - pz);
            let d2 = dx * dx + dz * dz;
            if d2 <= 8_000i64 * 8_000 && nearest_hostile.is_none_or(|(best, _, _)| d2 < best) {
                nearest_hostile = Some((d2, hx, hz));
            }
            if d2 <= CLASH_TRIGGER_RADIUS_MM * CLASH_TRIGGER_RADIUS_MM
                && (self.agents.attack_windup[i] > 0
                    || self.agents.ai_state[i] == AI_ATTACK
                    || (self.agents.ai_state[i] == AI_CHASE && d2 <= 2_600i64 * 2_600))
            {
                hostile_engaging = true;
            }
        }

        if hero_clashing || hostile_engaging {
            let (cx, cz) = if self.combat_physics_v2.snapshot.bind_active {
                let bp = self.combat_physics_v2.snapshot.bind_point_mm;
                ((px + bp[0]) / 2, (pz + bp[2]) / 2)
            } else if let Some((_, ex, ez)) = nearest_hostile {
                ((px * 2 + ex) / 3, (pz * 2 + ez) / 3)
            } else {
                (px, pz)
            };
            self.combat_physics_v2.witness_clash_x_mm = cx;
            self.combat_physics_v2.witness_clash_z_mm = cz;
            self.combat_physics_v2.witness_clash_floor = pfloor;
            self.combat_physics_v2.witness_clash_indoors = p_indoors;
            self.combat_physics_v2.witness_clash_hold_ticks = CLASH_HOLD_TICKS;
        } else {
            self.combat_physics_v2.witness_clash_hold_ticks = self
                .combat_physics_v2
                .witness_clash_hold_ticks
                .saturating_sub(1);
        }

        if self.combat_physics_v2.witness_clash_hold_ticks == 0 {
            return;
        }

        let cx = self.combat_physics_v2.witness_clash_x_mm;
        let cz = self.combat_physics_v2.witness_clash_z_mm;
        let cfloor = self.combat_physics_v2.witness_clash_floor;
        let c_indoors = self.combat_physics_v2.witness_clash_indoors;
        let r2 = CLASH_TRIGGER_RADIUS_MM * CLASH_TRIGGER_RADIUS_MM;

        for i in 0..t0 {
            if self.agents.ai_state[i] == AI_DEAD || self.agents.floor_level[i] != cfloor {
                continue;
            }
            let fac = Faction::from_u8(self.agents.faction[i]);
            if !matches!(
                fac,
                Faction::Civilian
                    | Faction::Merchant
                    | Faction::Scholar
                    | Faction::Monk
                    | Faction::WildlingDeer
                    | Faction::WildlingCrane
            ) {
                continue;
            }
            if self.life_sim.resident_is_sleeping_on_bed(i) {
                continue;
            }
            let ax = self.agents.rel_x_mm[i];
            let az = self.agents.rel_z_mm[i];
            let dx = i64::from(ax - cx);
            let dz = i64::from(az - cz);
            let d2 = dx * dx + dz * dz;
            if d2 > r2 {
                continue;
            }
            // M86 AEGIS wall/room isolation: outdoor pedestrians never panic through solid
            // indoor masonry walls, and wall-occluded NPCs respect physical line-of-sight!
            if self.agents.is_indoors[i] != c_indoors {
                continue;
            }
            if d2 > 2_400i64 * 2_400
                && !crate::aegis_crowd::has_clear_los_mm(ax, az, cx, cz, &self.aegis_wall_boxes)
            {
                continue;
            }
            if self.agents.ai_state[i] != AI_FLEE {
                self.agents.ai_state[i] = AI_FLEE;
                self.agents.morale[i] = self.agents.morale[i].saturating_sub(45);
                self.combat_physics_v2.witness_recoil_ticks[i] = WITNESS_RECOIL_TICKS;
                self.combat_physics_v2.witness_ring_triggers_total = self
                    .combat_physics_v2
                    .witness_ring_triggers_total
                    .saturating_add(1);
                if fac_is_human(self.agents.faction[i]) {
                    let dist_mm = isqrt_u64(d2 as u64) as i32;
                    self.aegis_metrics.los_verified_sightings =
                        self.aegis_metrics.los_verified_sightings.saturating_add(1);
                    self.sighting_ledger.record_verified_sighting(
                        self.tick,
                        i as u16,
                        self.agents.faction[i],
                        crate::aegis_crowd::SightingEventKind::StreetBrawl,
                        cx,
                        cz,
                        dist_mm,
                    );
                }
            }
        }
    }

    /// Perf-R7 (`combat_physics_v2_enabled == true` ONLY — 0% legacy impact!):
    /// Enforces pure-integer solid Hero-vs-Hostile melee separation (`>= 960 mm` center-to-center)
    /// with wall/brick-hearth/bridge-safe tangential sandwich escape so standing duelists NEVER
    /// overlap knees or stack behind Hero when backed into a wall or tavern hearth!
    fn separate_v2_melee_duelist_from_hero(&mut self, i: usize, wanted: u8) {
        const MIN_V2_MELEE_SEP_MM: i32 = 960;
        const TANGENT_TRY_SEP_MM: i32 = 1_020;

        if self.player.on_rooftop
            || self.active_tomb.active_inside
            || self.outer_bosses_crypts.active_crypt_idx.is_some()
            || self.agents.floor_level[i] != self.player.floor_level
        {
            return;
        }
        let fac = Faction::from_u8(self.agents.faction[i]);
        let is_hostile = matches!(
            fac,
            Faction::BlackwindBandit
                | Faction::WildlingWolf
                | Faction::WildlingBoar
                | Faction::WildlingTiger
        ) || (fac == Faction::SixDoorsConstable && wanted >= 1);
        if !is_hostile {
            return;
        }

        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let ax = self.agents.rel_x_mm[i];
        let az = self.agents.rel_z_mm[i];
        let dx = ax - px;
        let dz = az - pz;
        let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
        let min_r2 = i64::from(MIN_V2_MELEE_SEP_MM) * i64::from(MIN_V2_MELEE_SEP_MM);
        if d2 >= min_r2 {
            return;
        }

        let my_floor = self.agents.floor_level[i];
        let my_bldg = self.agents.active_building[i].map(|b| b as u8);
        let in_qinghe_f0 = self.active_region == WorldRegionId::QingheTown && my_floor == 0;
        let base_yaw = if d2 == 0 {
            self.player.yaw_u16.wrapping_add(16_384)
        } else {
            atan2_u16(dz, dx)
        };

        let try_candidate = |yaw: u16, radius_mm: i32| -> Option<(i32, i32, i64)> {
            let mut cx = px + (cos_bps(yaw) * radius_mm) / 10_000;
            let mut cz = pz + (sin_bps(yaw) * radius_mm) / 10_000;
            let mut dvx = 0i32;
            let mut dvz = 0i32;
            let _ = self.scene.resolve_circle_collision_at_floor(
                &mut cx,
                &mut cz,
                AGENT_RADIUS_MM,
                false,
                my_floor,
                my_bldg,
            );
            if in_qinghe_f0 {
                resolve_v2_qinghe_tavern_fixtures(
                    &mut cx,
                    &mut cz,
                    &mut dvx,
                    &mut dvz,
                    AGENT_RADIUS_MM + 60,
                );
                // Never eject a bridge duelist off `清河虹桥` into canal water!
                let on_bridge =
                    self.scene.bridges.iter().any(|br| {
                        cx >= br.min_x + AGENT_RADIUS_MM && cx <= br.max_x - AGENT_RADIUS_MM
                    });
                if (11_000..=20_400).contains(&cz) && !on_bridge {
                    return None;
                }
            }
            let ndx = i64::from(cx - px);
            let ndz = i64::from(cz - pz);
            let nd2 = ndx * ndx + ndz * ndz;
            Some((cx, cz, nd2))
        };

        // Try direct radial separation first; if sandwiched against a wall or brick hearth
        // (`nd2 < 880^2`), fan tangentially (`±45°`, `±90°`, `±135°`, `180°`) and pick the clearest
        // side-by-side dueling spot (breaking ties toward `+X` open east grand aisle!).
        let mut best: Option<(i32, i32, i64)> = try_candidate(base_yaw, MIN_V2_MELEE_SEP_MM + 4);
        if best.is_none_or(|(_, _, nd2)| nd2 < 880i64 * 880) {
            const FAN_OFFSETS: [u16; 7] = [
                16_384,
                65_536u32.wrapping_sub(16_384) as u16,
                8_192,
                65_536u32.wrapping_sub(8_192) as u16,
                24_576,
                65_536u32.wrapping_sub(24_576) as u16,
                32_768,
            ];
            for off in FAN_OFFSETS {
                if let Some(cand) = try_candidate(base_yaw.wrapping_add(off), TANGENT_TRY_SEP_MM) {
                    let beats = match best {
                        None => true,
                        Some((bx, _, bd2)) => {
                            cand.2 > bd2 + 25_000 || (cand.2.abs_diff(bd2) <= 25_000 && cand.0 > bx)
                        }
                    };
                    if beats {
                        best = Some(cand);
                    }
                }
            }
        }

        if let Some((nx, nz, nd2)) = best
            && nd2 > d2
        {
            self.agents.rel_x_mm[i] = nx;
            self.agents.rel_z_mm[i] = nz;
            if my_floor == 0 {
                self.agents.elevation_mm[i] = self.scene.terrain_height_at(nx, nz, 5_000).0;
            }
            // Remove inward velocity component toward Hero so fighters stay cleanly separated!
            let sdx = i64::from(nx - px);
            let sdz = i64::from(nz - pz);
            let sd2 = (sdx * sdx + sdz * sdz).max(1);
            let vn =
                i64::from(self.agents.vel_x_mm[i]) * sdx + i64::from(self.agents.vel_z_mm[i]) * sdz;
            if vn < 0 {
                self.agents.vel_x_mm[i] -= ((vn * sdx) / sd2) as i32;
                self.agents.vel_z_mm[i] -= ((vn * sdz) / sd2) as i32;
            }
        }
    }

    fn step_tier0_agents(&mut self, player_start: (i32, i32), approach_velocity: (i32, i32)) {
        let t0 = self.agents.tier0_count;
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let wanted = self.wanted_stars();

        let mut incoming_hits = 0i32;
        let mut deflected = false;

        // Wave-7 (`L5`): Auto-generate real physical replenishment & nightsoil carrier orders every 120 ticks.
        if self.tick.is_multiple_of(120) {
            let _ = self.supply_chain.jobs.auto_generate_replenishment_orders(
                self.tick,
                &self.supply_chain.venues,
                &self.supply_chain.sanitation,
                &self.supply_chain.bathhouse,
            );
        }

        for i in 0..t0 {
            if self.agents.ai_state[i] == AI_DEAD {
                self.agents.vel_x_mm[i] = (self.agents.vel_x_mm[i] * 78) / 100;
                self.agents.vel_z_mm[i] = (self.agents.vel_z_mm[i] * 78) / 100;
                continue;
            }
            self.agents.hit_flash[i] = self.agents.hit_flash[i].saturating_sub(1);
            self.agents.attack_cd[i] = self.agents.attack_cd[i].saturating_sub(1);
            self.agents.chill_ticks[i] = self.agents.chill_ticks[i].saturating_sub(1);
            self.agents.snare_ticks[i] = self.agents.snare_ticks[i].saturating_sub(1);
            if self.agents.burn_ticks[i] > 0 {
                self.agents.burn_ticks[i] -= 1;
                if self.agents.burn_ticks[i].is_multiple_of(30) {
                    self.agents.hp[i] = self.agents.hp[i].saturating_sub(6);
                    self.agents.hit_flash[i] = 4;
                    if self.agents.hp[i] <= 0 {
                        self.agents.ai_state[i] = AI_DEAD;
                        self.agents.anim_state[i] = ANIM_DEAD;
                        self.player.kills += 1;
                        continue;
                    }
                }
            }

            if self.agents.stun_ticks[i] > 0 {
                self.agents.stun_ticks[i] -= 1;
                self.agents.vel_x_mm[i] = (self.agents.vel_x_mm[i] * 80) / 100;
                self.agents.vel_z_mm[i] = (self.agents.vel_z_mm[i] * 80) / 100;
                self.agents.anim_state[i] = ANIM_IDLE;
                if self.agents.stun_ticks[i] == 0 {
                    self.agents.ai_state[i] = AI_CHASE;
                }
                continue;
            }

            let ax = self.agents.rel_x_mm[i];
            let az = self.agents.rel_z_mm[i];
            let dxp = px - ax;
            let dzp = pz - az;
            let d2p = i64::from(dxp) * i64::from(dxp) + i64::from(dzp) * i64::from(dzp);
            let fac = Faction::from_u8(self.agents.faction[i]);
            let is_hostile = matches!(
                fac,
                Faction::BlackwindBandit
                    | Faction::WildlingWolf
                    | Faction::WildlingBoar
                    | Faction::WildlingTiger
            ) || (fac == Faction::SixDoorsConstable && wanted >= 1);
            let speed_scale = if self.agents.snare_ticks[i] > 0 {
                12
            } else if self.agents.chill_ticks[i] > 0 {
                52
            } else {
                100
            };

            let mut desire_vx = 0i32;
            let mut desire_vz = 0i32;
            let mut witness_urgent_flee = false;
            let mut witness_recoil_step = false;

            if is_hostile {
                let is_boss = fac == Faction::BlackwindBandit
                    && self.agents.cold.get(&(i as u32)).is_some_and(|c| c.is_boss);
                let aggro_r: i64 = match fac {
                    Faction::SixDoorsConstable => 26_000,
                    Faction::WildlingTiger => 15_500,
                    Faction::WildlingWolf => 14_500,
                    Faction::WildlingBoar => 8_200,
                    _ if is_boss => 15_000,
                    _ => 11_800,
                };
                if d2p < aggro_r * aggro_r && self.may_engage_from_home(i, fac) {
                    let yaw_to_p = atan2_u16(dzp, dxp);
                    let casting_tg = is_boss
                        && self
                            .boss_telegraphs
                            .iter()
                            .any(|t| t.caster_idx == i as u32);
                    if !casting_tg {
                        self.agents.yaw_u16[i] = crate::life_sim::turn_towards_u16(
                            self.agents.yaw_u16[i],
                            yaw_to_p,
                            1_638,
                        );
                    }
                    if casting_tg {
                        // Commit heading and plant stance while telegraph danger ring charges
                        self.agents.anim_state[i] = ANIM_ATTACK;
                        self.agents.anim_phase[i] = self.agents.anim_phase[i].wrapping_add(1_100);
                    } else if is_boss
                        && self.agents.attack_cd[i] == 0
                        && self.agents.attack_windup[i] == 0
                        && d2p < 7_800 * 7_800
                        && self.boss_telegraphs.len() < MAX_BOSS_TELEGRAPHS
                    {
                        let enraged =
                            i32::from(self.agents.hp[i]) * 2 <= i32::from(self.agents.max_hp[i]);
                        let hx = self.agents.home_x_mm[i];
                        let hz = self.agents.home_z_mm[i];
                        let is_fortress = hx > 46_000 && hz < -42_000;
                        let is_palace = hx < -44_000 && hz < -42_000;
                        let is_outpost = hx < -22_000 && hz < -22_000;
                        let street_opening_grace = self.agents.tier0_count >= 500
                            || (!is_fortress
                                && !is_palace
                                && !is_outpost
                                && self.player.active_building.is_none()
                                && self.agents.hp[i] >= self.agents.max_hp[i]
                                && self.tick < 60);
                        if !street_opening_grace {
                            let (shape, radius_mm, windup_ticks, damage, title_zh) = if is_fortress
                            {
                                if enraged && !self.boss_telegraphs_fired.is_multiple_of(2) {
                                    (BossTelegraphShape::Circle, 5_700, 34u16, 30, "震山烈焰环")
                                } else {
                                    (
                                        BossTelegraphShape::Cone {
                                            half_arc_u16: 8_400,
                                        },
                                        5_400,
                                        if enraged { 34 } else { 42 },
                                        if enraged { 28 } else { 22 },
                                        "裂地猛虎斩",
                                    )
                                }
                            } else if is_palace {
                                (
                                    BossTelegraphShape::Circle,
                                    if enraged { 6_400 } else { 5_500 },
                                    if enraged { 34 } else { 44 },
                                    if enraged { 32 } else { 24 },
                                    if enraged {
                                        "幽冥裂魂阵"
                                    } else {
                                        "玄阴九幽阵"
                                    },
                                )
                            } else {
                                (
                                    BossTelegraphShape::Cone {
                                        half_arc_u16: 6_400,
                                    },
                                    4_700,
                                    if enraged { 34 } else { 40 },
                                    if enraged { 24 } else { 18 },
                                    "断风破军斩",
                                )
                            };
                            let tg_id = self.alloc_id();
                            self.boss_telegraphs.push(SimBossTelegraph {
                                id: tg_id,
                                caster_idx: i as u32,
                                shape,
                                x_mm: ax,
                                z_mm: az,
                                yaw_u16: yaw_to_p,
                                radius_mm,
                                age_ticks: 0,
                                windup_ticks,
                                damage,
                                enraged,
                                is_palace,
                                is_fortress,
                                title_zh,
                            });
                            self.agents.attack_cd[i] = if enraged { 96 } else { 132 };
                            self.agents.ai_state[i] = AI_ATTACK;
                            self.agents.anim_state[i] = ANIM_ATTACK;
                            self.boss_telegraphs_fired = self.boss_telegraphs_fired.wrapping_add(1);
                        }
                    } else if self.agents.attack_windup[i] > 0 {
                        self.agents.attack_windup[i] -= 1;
                        self.agents.anim_state[i] = ANIM_ATTACK;
                        if self.agents.attack_windup[i] == 0
                            && d2p < 2_250 * 2_250
                            && self.player.dash_ticks == 0
                            && self.player.ultimate_iframe_ticks == 0
                        {
                            let phys_bind_deflect = self.combat_physics_v2_enabled
                                && self.combat_physics_v2.snapshot.bind_active
                                && self.combat_physics_v2.snapshot.parry_outcome
                                    != ParryOutcomeKind::None;
                            if phys_bind_deflect
                                || (self.player.guard_ticks > 0 && self.player.guard_ticks <= 14)
                            {
                                deflected = true;
                                self.agents.stun_ticks[i] = 45;
                                self.agents.vel_x_mm[i] = -(cos_bps(yaw_to_p) * 7_500) / 10_000;
                                self.agents.vel_z_mm[i] = -(sin_bps(yaw_to_p) * 7_500) / 10_000;
                            } else if self.player.guard_ticks > 0
                                || self.player.super_armor_ticks > 0
                            {
                                incoming_hits += 4;
                            } else {
                                incoming_hits += 10;
                            }
                        }
                    } else if d2p < 1_850 * 1_850 {
                        let token_allowed = !self.combat_physics_v2_enabled
                            || (self.combat_physics_v2.active_token_agents[0] == -1
                                && self.combat_physics_v2.active_token_agents[1] == -1)
                            || self
                                .combat_physics_v2
                                .active_token_agents
                                .contains(&(i as i32));
                        if self.agents.attack_cd[i] == 0 && token_allowed {
                            self.agents.attack_windup[i] = 16;
                            self.agents.attack_cd[i] = 74;
                            self.agents.ai_state[i] = AI_ATTACK;
                            self.agents.anim_state[i] = ANIM_ATTACK;
                        } else {
                            self.agents.anim_state[i] = ANIM_IDLE;
                        }
                        // Perf-R7 (V2-only): Maintain clean sword-fencing measure when Hero steps
                        // inside 1.15 m so duelists smoothly back-step instead of overlapping knees!
                        if self.combat_physics_v2_enabled && d2p < 1_150 * 1_150 {
                            let away = atan2_u16(-dzp, -dxp);
                            desire_vx = (cos_bps(away) * 2_400) / 10_000;
                            desire_vz = (sin_bps(away) * 2_400) / 10_000;
                            if self.agents.anim_state[i] == ANIM_IDLE {
                                self.agents.anim_state[i] = ANIM_WALK;
                            }
                        }
                    } else {
                        let spd = match fac {
                            Faction::WildlingTiger => 5_800,
                            Faction::WildlingWolf => 5_100,
                            Faction::WildlingBoar => 4_600,
                            Faction::SixDoorsConstable => 4_200,
                            _ => 3_450,
                        };
                        let s = (spd * speed_scale) / 100;
                        let chase_yaw = self.agents.yaw_u16[i];
                        desire_vx = (cos_bps(chase_yaw) * s) / 10_000;
                        desire_vz = (sin_bps(chase_yaw) * s) / 10_000;
                        self.agents.ai_state[i] = AI_CHASE;
                        self.agents.anim_state[i] = ANIM_RUN;
                    }
                } else if matches!(
                    fac,
                    Faction::WildlingWolf | Faction::WildlingBoar | Faction::WildlingTiger
                ) {
                    // Wildlings roam naturally around their outer forest/terrace lair when unprovoked,
                    // strictly staying clear of all Qinghe building footprints (`>= 2.0 m`).
                    let cycle = ((self.tick / 140) + (self.agents.seed_id[i] & 0x1F)) as u16;
                    let ang = cycle.wrapping_mul(9_421);
                    let raw_tx = self.agents.home_x_mm[i] + (cos_bps(ang) * 4_000) / 10_000;
                    let raw_tz = self.agents.home_z_mm[i] + (sin_bps(ang) * 3_400) / 10_000;
                    let (tx, tz) = if point_near_any_building(&self.scene, raw_tx, raw_tz, 2_000) {
                        (self.agents.home_x_mm[i], self.agents.home_z_mm[i])
                    } else {
                        (raw_tx, raw_tz)
                    };
                    let gx = tx - ax;
                    let gz = tz - az;
                    if gx.abs() + gz.abs() > 600 {
                        let yaw = atan2_u16(gz, gx);
                        let smooth_yaw =
                            crate::life_sim::turn_towards_u16(self.agents.yaw_u16[i], yaw, 1_020);
                        self.agents.yaw_u16[i] = smooth_yaw;
                        desire_vx = (cos_bps(smooth_yaw) * 1_900) / 10_000;
                        desire_vz = (sin_bps(smooth_yaw) * 1_900) / 10_000;
                        self.agents.anim_state[i] = ANIM_WALK;
                    }
                } else {
                    if self.guards_court(i, fac) && self.alerted(i) {
                        self.agents.ai_state[i] = AI_IDLE;
                        self.agents.attack_windup[i] = 0;
                    }
                    self.agents.anim_state[i] = ANIM_IDLE;
                    self.agents.anim_phase[i] = self.agents.anim_phase[i].wrapping_add(360);
                }
            } else if self.agents.ai_state[i] == AI_FLEE {
                if self.combat_physics_v2_enabled {
                    let clash_live = self.combat_physics_v2.witness_clash_hold_ticks > 0
                        && self.agents.floor_level[i] == self.combat_physics_v2.witness_clash_floor;
                    let (ref_x, ref_z) = if clash_live {
                        (
                            self.combat_physics_v2.witness_clash_x_mm,
                            self.combat_physics_v2.witness_clash_z_mm,
                        )
                    } else {
                        (px, pz)
                    };
                    let dx_c = ax - ref_x;
                    let dz_c = az - ref_z;
                    let d2_c =
                        i64::from(dx_c) * i64::from(dx_c) + i64::from(dz_c) * i64::from(dz_c);
                    let d_mm = isqrt_u64(d2_c as u64) as i32;
                    let recoil_left = self
                        .combat_physics_v2
                        .witness_recoil_ticks
                        .get(i)
                        .copied()
                        .unwrap_or(0);
                    if recoil_left > 0 {
                        // Stage 1 (`0.20 s`): shocked back-step recoil while eyes lock onto clash!
                        self.combat_physics_v2.witness_recoil_ticks[i] = recoil_left - 1;
                        let toward = atan2_u16(-dz_c, -dx_c);
                        let away = atan2_u16(dz_c, dx_c);
                        self.agents.yaw_u16[i] = crate::life_sim::turn_towards_u16(
                            self.agents.yaw_u16[i],
                            toward,
                            3_200,
                        );
                        desire_vx = (cos_bps(away) * 2_600) / 10_000;
                        desire_vz = (sin_bps(away) * 2_600) / 10_000;
                        self.agents.anim_state[i] = ANIM_WALK;
                        witness_recoil_step = true;
                    } else if clash_live {
                        // Deterministic mix: half sprint away down the street, half form a credible
                        // `6.8–8.6 m` frightened spectator ring facing the duel warily!
                        let is_spectator = (self.agents.seed_id[i] & 1) == 1;
                        let ring_target_mm = if is_spectator {
                            6_800 + ((self.agents.seed_id[i] % 19) as i32) * 100
                        } else {
                            15_500
                        };
                        if d_mm < ring_target_mm {
                            let on_corridor = !self.agents.is_indoors[i]
                                && self.agents.floor_level[i] == 0
                                && (-28_000..=28_000).contains(&ax)
                                && (1_200..=10_600).contains(&az);
                            let stalled = self.agents.vel_x_mm[i].abs()
                                + self.agents.vel_z_mm[i].abs()
                                < 1_100;
                            let away = if on_corridor && (!(5_400..=8_000).contains(&az) || stalled)
                            {
                                // Slide briskly East/West down the open Qinghe Market Avenue instead
                                // of getting pinned against north storefronts or south canal curbs!
                                let esc_dx = if dx_c > 350 {
                                    4_200
                                } else if dx_c < -350 {
                                    -4_200
                                } else if (self.agents.seed_id[i] & 2) == 0 {
                                    4_200
                                } else {
                                    -4_200
                                };
                                let esc_dz = (6_600 - az).clamp(-1_600, 1_600);
                                atan2_u16(esc_dz, esc_dx)
                            } else {
                                let fan = (((self.agents.seed_id[i] % 5) as i32) - 2) * 1_400;
                                let base = atan2_u16(dz_c, dx_c).wrapping_add(fan as u16);
                                if stalled {
                                    let tangent: u16 = if (self.agents.seed_id[i] & 2) == 0 {
                                        14_000
                                    } else {
                                        65_536u32.wrapping_sub(14_000) as u16
                                    };
                                    base.wrapping_add(tangent)
                                } else {
                                    base
                                }
                            };
                            let smooth_away = crate::life_sim::turn_towards_u16(
                                self.agents.yaw_u16[i],
                                away,
                                2_400,
                            );
                            self.agents.yaw_u16[i] = smooth_away;
                            let spd = if d_mm < 6_600 { 4_200 } else { 3_700 };
                            desire_vx = (cos_bps(smooth_away) * spd) / 10_000;
                            desire_vz = (sin_bps(smooth_away) * spd) / 10_000;
                            self.agents.anim_state[i] = ANIM_RUN;
                            witness_urgent_flee = true;
                        } else if is_spectator && d_mm <= 9_800 {
                            // Hold wary watch at `6.8–8.6 m` ring boundary facing the clash!
                            let toward = atan2_u16(-dz_c, -dx_c);
                            self.agents.yaw_u16[i] = crate::life_sim::turn_towards_u16(
                                self.agents.yaw_u16[i],
                                toward,
                                1_200,
                            );
                            self.agents.anim_state[i] = ANIM_IDLE;
                            self.agents.anim_phase[i] = self.agents.anim_phase[i].wrapping_add(480);
                        } else if d_mm < 24_000 {
                            let away = atan2_u16(dz_c, dx_c);
                            let smooth_away = crate::life_sim::turn_towards_u16(
                                self.agents.yaw_u16[i],
                                away,
                                1_480,
                            );
                            self.agents.yaw_u16[i] = smooth_away;
                            desire_vx = (cos_bps(smooth_away) * 3_800) / 10_000;
                            desire_vz = (sin_bps(smooth_away) * 3_800) / 10_000;
                            self.agents.anim_state[i] = ANIM_RUN;
                        } else {
                            self.agents.ai_state[i] = AI_PATROL;
                        }
                    } else if self.crime_heat_bps >= 500 && d2p < 24_000 * 24_000 {
                        let away = atan2_u16(-dzp, -dxp);
                        let smooth_away =
                            crate::life_sim::turn_towards_u16(self.agents.yaw_u16[i], away, 1_480);
                        self.agents.yaw_u16[i] = smooth_away;
                        desire_vx = (cos_bps(smooth_away) * 4_100) / 10_000;
                        desire_vz = (sin_bps(smooth_away) * 4_100) / 10_000;
                        self.agents.anim_state[i] = ANIM_RUN;
                    } else if d_mm < 6_600 {
                        let away = atan2_u16(dz_c, dx_c);
                        let smooth_away =
                            crate::life_sim::turn_towards_u16(self.agents.yaw_u16[i], away, 1_800);
                        self.agents.yaw_u16[i] = smooth_away;
                        desire_vx = (cos_bps(smooth_away) * 3_400) / 10_000;
                        desire_vz = (sin_bps(smooth_away) * 3_400) / 10_000;
                        self.agents.anim_state[i] = ANIM_RUN;
                        witness_urgent_flee = true;
                    } else {
                        self.agents.ai_state[i] = AI_PATROL;
                        self.agents.anim_state[i] = ANIM_IDLE;
                    }
                } else if d2p < 24_000 * 24_000 {
                    let away = atan2_u16(-dzp, -dxp);
                    let smooth_away =
                        crate::life_sim::turn_towards_u16(self.agents.yaw_u16[i], away, 1_480);
                    self.agents.yaw_u16[i] = smooth_away;
                    desire_vx = (cos_bps(smooth_away) * 4_100) / 10_000;
                    desire_vz = (sin_bps(smooth_away) * 4_100) / 10_000;
                    self.agents.anim_state[i] = ANIM_RUN;
                } else {
                    self.agents.ai_state[i] = AI_PATROL;
                }
            } else if let Some(c_pos) = self.porter_carriers.iter().position(|c| c.agent_idx == i) {
                // Wave-7 (`L5`/`L8`) / Wave-10 (`M118`): Real physical `LogisticsJobBoard` door-to-door
                // carrier with weighted A*, 5-ray whiskers, non-oscillating detour & SKU FX ring!
                let (cvx, cvz) = self.npc_nav.step_single_carrier_with_fx(
                    &mut self.porter_carriers[c_pos],
                    &mut self.agents,
                    &mut self.supply_chain,
                    &self.scene,
                    Some((&mut self.sku_fx_ring, self.tick as u32)),
                );
                if let Some(sp) = self.supply_porters.get_mut(c_pos) {
                    sp.1 = self.porter_carriers[c_pos].carried_prop as u8;
                }
                desire_vx = cvx;
                desire_vz = cvz;
            } else if self.life_sim.resident_for_agent(i).is_some() {
                // M39/Wave-7: Driven cleanly by `LivingWorldRoutineState::step_with_world`!
                continue;
            } else if matches!(fac, Faction::WildlingDeer | Faction::WildlingCrane) {
                // Wave-7b: Dedicated outer-meadow / lotus-bank grazing patrol for peaceful wildlife
                // (never falls through to urban `calm_district_stroll_target` or building footprints!).
                let base_hx = self.agents.home_x_mm[i];
                let base_hz = self.agents.home_z_mm[i];
                let cycle = ((self.tick / 220) + (self.agents.seed_id[i] & 0x1F)) as u16;
                if cycle.is_multiple_of(3) {
                    self.agents.anim_state[i] = ANIM_IDLE;
                    self.agents.anim_phase[i] = self.agents.anim_phase[i].wrapping_add(240);
                } else {
                    let (rx, rz, walk_spd) = if fac == Faction::WildlingDeer {
                        (3_200, 2_600, 1_100)
                    } else {
                        (2_000, 1_800, 900)
                    };
                    let ang = cycle.wrapping_mul(10_729);
                    let raw_tx = base_hx + (cos_bps(ang) * rx) / 10_000;
                    let raw_tz = base_hz + (sin_bps(ang) * rz) / 10_000;
                    let (tx, tz) = if point_near_any_building(&self.scene, raw_tx, raw_tz, 2_000) {
                        (base_hx, base_hz)
                    } else {
                        (raw_tx, raw_tz)
                    };
                    let gx = tx - ax;
                    let gz = tz - az;
                    let dist_manh = gx.abs() + gz.abs();
                    if dist_manh > 650 {
                        let target_yaw = atan2_u16(gz, gx);
                        let smooth_yaw = crate::life_sim::turn_towards_u16(
                            self.agents.yaw_u16[i],
                            target_yaw,
                            580,
                        );
                        self.agents.yaw_u16[i] = smooth_yaw;
                        let spd = (walk_spd * dist_manh.clamp(700, 2_000)) / 2_000;
                        desire_vx = (cos_bps(smooth_yaw) * spd) / 10_000;
                        desire_vz = (sin_bps(smooth_yaw) * spd) / 10_000;
                        self.agents.anim_state[i] = ANIM_WALK;
                    } else {
                        self.agents.anim_state[i] = ANIM_IDLE;
                        self.agents.anim_phase[i] = self.agents.anim_phase[i].wrapping_add(240);
                    }
                }
            } else {
                // Wave-7 (`L8`): Migrated off `cycle * 11_213` onto calm `SettlementNavGraph`
                // street-junction strolling with smooth capped turning (`MOT-02`) & arrival braking!
                let base_hx = self.agents.home_x_mm[i];
                let base_hz = self.agents.home_z_mm[i];
                let (tx, tz) = if matches!(self.solar_hour_bps, 7_800..=10_000)
                    && fac != Faction::SixDoorsConstable
                {
                    (base_hx, base_hz)
                } else {
                    self.npc_nav.calm_district_stroll_target(
                        base_hx,
                        base_hz,
                        self.agents.seed_id[i],
                        self.tick,
                    )
                };
                let gx = tx - ax;
                let gz = tz - az;
                let dist_manh = gx.abs() + gz.abs();
                if dist_manh > 750 {
                    let target_yaw = atan2_u16(gz, gx);
                    let smooth_yaw =
                        crate::life_sim::turn_towards_u16(self.agents.yaw_u16[i], target_yaw, 640);
                    self.agents.yaw_u16[i] = smooth_yaw;
                    let spd = (1_350 * dist_manh.clamp(800, 2_200)) / 2_200;
                    desire_vx = (cos_bps(smooth_yaw) * spd) / 10_000;
                    desire_vz = (sin_bps(smooth_yaw) * spd) / 10_000;
                    self.agents.anim_state[i] = ANIM_WALK;
                } else {
                    self.agents.anim_state[i] = ANIM_IDLE;
                    self.agents.anim_phase[i] = self.agents.anim_phase[i].wrapping_add(280);
                }
            }

            // M86 / MOT-05 Pure Fixed-Point `AEGIS` 4-Pass Joint Active-Set CBF + Warhorse/Hero Crowd Parting!
            let hero_is_mounted = self.player.mounted_horse_idx.is_some();
            let hero_on_street = self.active_region == WorldRegionId::QingheTown
                && !self.active_tomb.active_inside
                && self.outer_bosses_crypts.active_crypt_idx.is_none()
                && self.player.floor_level == 0
                && !self.player.on_rooftop;
            let hero_detect_r2: i64 = if hero_is_mounted {
                9_000 * 9_000
            } else {
                4_200 * 4_200
            };
            let mut nbs = [crate::aegis_crowd::NeighborPedestrian::default(); 7];
            let mut nb_len = 0usize;
            let mut cavalry_near = false;
            if hero_on_street && !is_hostile && d2p <= hero_detect_r2 {
                nbs[0] = crate::aegis_crowd::NeighborPedestrian {
                    x_mm: px,
                    z_mm: pz,
                    vx_mm: approach_velocity.0,
                    vz_mm: approach_velocity.1,
                    extra_radius_mm: if hero_is_mounted {
                        1_080
                    } else if witness_urgent_flee || witness_recoil_step {
                        900
                    } else {
                        260
                    },
                };
                nb_len = 1;
                cavalry_near = hero_is_mounted;
            }
            let my_floor = self.agents.floor_level[i];
            self.agents.spatial.query_rect(ax, az, 1_900, |other_u32| {
                let o = other_u32 as usize;
                if o == i
                    || nb_len >= nbs.len()
                    || self.agents.ai_state[o] == AI_DEAD
                    || self.agents.floor_level[o] != my_floor
                {
                    return;
                }
                nbs[nb_len] = crate::aegis_crowd::NeighborPedestrian {
                    x_mm: self.agents.rel_x_mm[o],
                    z_mm: self.agents.rel_z_mm[o],
                    vx_mm: self.agents.vel_x_mm[o],
                    vz_mm: self.agents.vel_z_mm[o],
                    extra_radius_mm: 0,
                };
                nb_len += 1;
            });
            let mut near_walls = [crate::aegis_crowd::SolidBox2dMm {
                min_x_mm: 0,
                max_x_mm: 0,
                min_z_mm: 0,
                max_z_mm: 0,
            }; crate::aegis_crowd::RESERVED_WALL_SLOTS];
            let mut wall_len = self.scene_collision_accel.query_aegis_walls(
                ax,
                az,
                &self.aegis_wall_boxes,
                &mut near_walls,
            );
            if self.combat_physics_v2_enabled
                && self.active_region == WorldRegionId::QingheTown
                && my_floor == 0
                && self.agents.is_indoors[i]
            {
                for fx in &QINGHE_TAVERN_1F_SOLID_FIXTURES {
                    if wall_len >= near_walls.len() {
                        break;
                    }
                    if ax >= fx.min_x_mm - 3_500
                        && ax <= fx.max_x_mm + 3_500
                        && az >= fx.min_z_mm - 3_500
                        && az <= fx.max_z_mm + 3_500
                    {
                        near_walls[wall_len] = *fx;
                        wall_len += 1;
                    }
                }
            }
            let max_spd = if self.agents.anim_state[i] == ANIM_RUN {
                4_200
            } else if witness_recoil_step {
                2_800
            } else if cavalry_near {
                3_600
            } else {
                2_200
            };
            let in_doorway = self
                .porter_carriers
                .iter()
                .find(|c| c.agent_idx == i)
                .is_some_and(|c| c.path.near_doorway())
                || (11_200..=20_200).contains(&az);
            let on_market_lane = my_floor == 0 && jianghu_world::qinghe::on_market(ax, az);
            let rvo_before = self.aegis_metrics.rvo_yields_total;
            let safe_v = if on_market_lane && !in_doorway {
                crate::aegis_crowd::AegisCrowdShield::project_safe_velocity(
                    ax,
                    az,
                    desire_vx,
                    desire_vz,
                    max_spd,
                    &nbs[..nb_len],
                    &near_walls[..wall_len],
                    &mut self.aegis_metrics,
                )
            } else {
                crate::aegis_crowd::AegisCrowdShield::project_safe_velocity_doorway_aware(
                    ax,
                    az,
                    desire_vx,
                    desire_vz,
                    max_spd,
                    in_doorway,
                    &nbs[..nb_len],
                    &near_walls[..wall_len],
                    &mut self.aegis_metrics,
                )
            };
            self.life_sim.nav_rvo_yields = self.life_sim.nav_rvo_yields.saturating_add(
                self.aegis_metrics
                    .rvo_yields_total
                    .saturating_sub(rvo_before),
            );
            if cavalry_near && safe_v.intervened() {
                self.agents.vel_x_mm[i] =
                    (self.agents.vel_x_mm[i] * 45 + safe_v.vx_mm() * 55) / 100;
                self.agents.vel_z_mm[i] =
                    (self.agents.vel_z_mm[i] * 45 + safe_v.vz_mm() * 55) / 100;
                if safe_v.vx_mm().abs() + safe_v.vz_mm().abs() > 260 {
                    let step_yaw = atan2_u16(safe_v.vz_mm(), safe_v.vx_mm());
                    self.agents.yaw_u16[i] =
                        crate::life_sim::turn_towards_u16(self.agents.yaw_u16[i], step_yaw, 1_020);
                    self.agents.anim_state[i] = ANIM_WALK;
                }
            } else if witness_urgent_flee || witness_recoil_step {
                self.agents.vel_x_mm[i] =
                    (self.agents.vel_x_mm[i] * 45 + safe_v.vx_mm() * 55) / 100;
                self.agents.vel_z_mm[i] =
                    (self.agents.vel_z_mm[i] * 45 + safe_v.vz_mm() * 55) / 100;
            } else {
                self.agents.vel_x_mm[i] =
                    (self.agents.vel_x_mm[i] * 80 + safe_v.vx_mm() * 20) / 100;
                self.agents.vel_z_mm[i] =
                    (self.agents.vel_z_mm[i] * 80 + safe_v.vz_mm() * 20) / 100;
            }
        }

        // Wave-10 (`M118`): Decay/refresh per-node transit congestion & temporary blocked edges
        // so weighted A* routes residents & carriers cleanly around crowded hubs/bottlenecks!
        self.npc_nav.decay_and_tick_congestion(self.tick);
        if self.tick.is_multiple_of(15) {
            self.npc_nav
                .update_transit_congestion(&self.life_sim.residents, &self.porter_carriers);
        }

        // M39 / Wave-10: Step all 40 live real-world Northern Song living residents + SKU FX ring!
        let cur_shichen =
            crate::society::SongSocietyState::shichen_index_from_solar(self.solar_hour_bps);
        let party = if self.active_region == WorldRegionId::LinanWestLake {
            crate::life_sim::lake_walkers::Party::snapshot(
                (self.player.x_mm, self.player.z_mm),
                &self.companion_squad,
                self.festivals.west_pier.walking(),
            )
        } else {
            Default::default()
        };
        let customer = self.approaching_shop();
        self.life_sim.step_with_world_and_fx(
            self.tick,
            self.day_count,
            cur_shichen,
            self.active_region,
            &mut self.agents,
            &mut self.gastronomy,
            &mut self.rng,
            &party,
            customer,
            Some(&mut self.supply_chain),
            Some(&mut self.npc_nav),
            Some(&self.scene),
            Some(&mut self.sku_fx_ring),
        );
        self.life_sim.constrain_outer_citizens_with_scene(
            &self.scene,
            self.active_region,
            px,
            pz,
            approach_velocity.0,
            approach_velocity.1,
            self.player.mounted_horse_idx.is_some(),
        );
        // Wave-10 (`M118`) + `MOT-05`: Route ALL 40 Qinghe bound `life_sim` residents through
        // doorway-aware `AegisCrowdShield` (RVO/TTC `tau=1_500ms` + right-hand passing + 4 reserved
        // wall slots + warhorse/hero crowd parting) every tick!
        {
            let hero_is_mounted = self.player.mounted_horse_idx.is_some();
            let hero_on_street = self.active_region == WorldRegionId::QingheTown
                && !self.active_tomb.active_inside
                && self.outer_bosses_crypts.active_crypt_idx.is_none()
                && self.player.floor_level == 0
                && !self.player.on_rooftop;
            let hero_detect_r2: i64 = if hero_is_mounted {
                9_000 * 9_000
            } else {
                4_200 * 4_200
            };
            let rvo_before = self.aegis_metrics.rvo_yields_total;
            for r in &self.life_sim.residents {
                if r.is_confectioner()
                    || matches!(
                        r.goal,
                        crate::life_sim::LiveActivityGoal::SleepingIndoors
                            | crate::life_sim::LiveActivityGoal::InnLodging
                    )
                {
                    continue;
                }
                let ai = r.agent_idx;
                if ai >= t0
                    || self.agents.ai_state[ai] == AI_DEAD
                    || self.agents.ai_state[ai] == AI_FLEE
                {
                    continue;
                }
                let on_stair = r.nav_path.current().is_some_and(|w| w.is_stair);
                if on_stair {
                    continue;
                }
                let my_floor = self.agents.floor_level[ai];
                let ax = self.agents.rel_x_mm[ai];
                let az = self.agents.rel_z_mm[ai];
                let cur_vx = self.agents.vel_x_mm[ai];
                let cur_vz = self.agents.vel_z_mm[ai];
                let is_moving = r.wp_idx < r.wp_len || cur_vx != 0 || cur_vz != 0;
                let d2p = i64::from(px - ax).pow(2) + i64::from(pz - az).pow(2);
                let cavalry_near =
                    hero_on_street && hero_is_mounted && my_floor == 0 && d2p <= hero_detect_r2;
                // Keep seated dwelling residents planted unless mounted cavalry approaches, and let
                // `sim::market::finish_market_steps` own exact swept commercial-street lanes!
                if !is_moving && !cavalry_near {
                    continue;
                }
                if !cavalry_near && my_floor == 0 && jianghu_world::qinghe::on_market(ax, az) {
                    continue;
                }
                let mut nbs = [crate::aegis_crowd::NeighborPedestrian::default(); 7];
                let mut nb_len = 0usize;
                if hero_on_street && my_floor == 0 && d2p <= hero_detect_r2 {
                    nbs[0] = crate::aegis_crowd::NeighborPedestrian {
                        x_mm: px,
                        z_mm: pz,
                        vx_mm: approach_velocity.0,
                        vz_mm: approach_velocity.1,
                        extra_radius_mm: if hero_is_mounted { 1_080 } else { 0 },
                    };
                    nb_len = 1;
                }
                self.agents.spatial.query_rect(ax, az, 1_900, |other_u32| {
                    let o = other_u32 as usize;
                    if o == ai
                        || nb_len >= nbs.len()
                        || self.agents.ai_state[o] == AI_DEAD
                        || self.agents.floor_level[o] != my_floor
                    {
                        return;
                    }
                    nbs[nb_len] = crate::aegis_crowd::NeighborPedestrian {
                        x_mm: self.agents.rel_x_mm[o],
                        z_mm: self.agents.rel_z_mm[o],
                        vx_mm: self.agents.vel_x_mm[o],
                        vz_mm: self.agents.vel_z_mm[o],
                        extra_radius_mm: 0,
                    };
                    nb_len += 1;
                });
                if nb_len == 0 {
                    continue;
                }
                let mut near_walls = [crate::aegis_crowd::SolidBox2dMm {
                    min_x_mm: 0,
                    max_x_mm: 0,
                    min_z_mm: 0,
                    max_z_mm: 0,
                }; crate::aegis_crowd::RESERVED_WALL_SLOTS];
                let wall_len = if my_floor == 0 {
                    self.scene_collision_accel.query_aegis_walls(
                        ax,
                        az,
                        &self.aegis_wall_boxes,
                        &mut near_walls,
                    )
                } else {
                    0
                };
                let in_canal_band = my_floor == 0 && (10_800..=20_600).contains(&az);
                let in_doorway = r.nav_path.near_doorway() || in_canal_band;
                let max_spd = if cavalry_near { 3_600 } else { 3_400 };
                let safe_v =
                    crate::aegis_crowd::AegisCrowdShield::project_safe_velocity_doorway_aware(
                        ax,
                        az,
                        cur_vx,
                        cur_vz,
                        max_spd,
                        in_doorway,
                        &nbs[..nb_len],
                        &near_walls[..wall_len],
                        &mut self.aegis_metrics,
                    );
                if safe_v.intervened() {
                    let next_x = ax + safe_v.vx_mm() / 60;
                    let next_z = az + safe_v.vz_mm() / 60;
                    let on_any_bridge = self
                        .scene
                        .bridges
                        .iter()
                        .any(|br| next_x >= br.min_x + 380 && next_x <= br.max_x - 380);
                    let into_canal =
                        my_floor == 0 && (11_000..=20_400).contains(&next_z) && !on_any_bridge;
                    if cavalry_near {
                        self.agents.vel_x_mm[ai] = safe_v.vx_mm();
                        if !into_canal {
                            self.agents.vel_z_mm[ai] = safe_v.vz_mm();
                        }
                        if safe_v.vx_mm().abs() + safe_v.vz_mm().abs() > 260 {
                            let syaw =
                                atan2_u16(self.agents.vel_z_mm[ai], self.agents.vel_x_mm[ai]);
                            self.agents.yaw_u16[ai] = crate::life_sim::turn_towards_u16(
                                self.agents.yaw_u16[ai],
                                syaw,
                                1_020,
                            );
                        }
                    } else {
                        // Smooth 55/45 crowd-yield blend so walking residents glide past peers
                        // without stalling or breaking waypoint momentum.
                        let bx = (cur_vx * 45 + safe_v.vx_mm() * 55) / 100;
                        let bz = (cur_vz * 45 + safe_v.vz_mm() * 55) / 100;
                        if !into_canal {
                            self.agents.vel_x_mm[ai] = bx;
                            self.agents.vel_z_mm[ai] = bz;
                        } else if !in_canal_band {
                            self.agents.vel_x_mm[ai] = bx;
                        }
                    }
                }
            }
            self.life_sim.nav_rvo_yields = self.life_sim.nav_rvo_yields.saturating_add(
                self.aegis_metrics
                    .rvo_yields_total
                    .saturating_sub(rvo_before),
            );
        }
        // M45 / Wave-7 (`L6`): Bidirectionally couple `desiring_residents[slot]` <-> `life_sim.residents[slot]`!
        let slot = ((self.tick / 90) as usize) % crate::life_sim::LIVING_RESIDENT_COUNT;
        if self.tick.is_multiple_of(90) && self.tick > 0 && slot < self.life_sim.residents.len() {
            let r_snap = &self.life_sim.residents[slot];
            self.desiring_residents[slot].sync_from_live_resident(
                r_snap.copper_wen,
                r_snap.stress_bps,
                r_snap.fatigue_bps,
                r_snap.health_bps,
                r_snap.craft_skill_bps,
                r_snap.apparel_wear_bps,
            );
            let temp_c_tenths = match self.life_sim.weather {
                crate::life_sim::AmbientWeather::ClearMild => 210,
                crate::life_sim::AmbientWeather::SummerHeat => 315,
                crate::life_sim::AmbientWeather::LightRain => 155,
                crate::life_sim::AmbientWeather::CrispColdWind => 85,
            };
            let ctx = crate::desiring_living::SongWorldContext {
                food_price_index_bps: (10_000 + i32::from(self.daily_market_flux_bps))
                    .clamp(7_000, 16_000) as u16,
                temp_c_tenths,
                shichen: cur_shichen,
                venue_open: (2..=10).contains(&cur_shichen),
                has_winter_cloak: r_snap.has_winter_cloak,
            };
            let dec = self.desiring_residents[slot].step_autonomous_day(self.day_count, &ctx);
            self.desiring_decisions[slot] = dec;
            self.desiring_steps_total = self.desiring_steps_total.saturating_add(1);
            // Feed 13-thinker decision straight back into live resident discretionary steering!
            let live_r = &mut self.life_sim.residents[slot];
            live_r.desiring_chosen = dec.chosen;
            if self.desiring_residents[slot].conatus_bps >= 6_500 {
                live_r.stress_bps = live_r.stress_bps.saturating_sub(120);
            }
            let res_name = live_r.name_zh;
            let con_pct = self.desiring_residents[slot].conatus_bps / 100;
            let dig_pct = self.desiring_residents[slot].couture_dignity_bps / 100;
            self.push_journal(
                format!(
                    "【自驱民生·{}】{}择【{}】（自存{}% · 雅韵{}%）",
                    dec.driver.name_zh(),
                    res_name,
                    dec.chosen.name_zh(),
                    con_pct,
                    dig_pct,
                ),
                [0.46, 0.90, 0.80],
            );
        }

        if self.tick.is_multiple_of(180) && self.tick > 0 {
            let supply_day = (self.tick / 180) as u16;
            self.ontology_supply.step_supply_day(supply_day, None);
            let _ = self
                .supply_chain
                .supply_coupled_gastronomy(&mut self.gastronomy);
            self.supply_chain
                .mirror_to_ontology_and_society(&mut self.ontology_supply, &mut self.society);
        }

        // Batch AVX2 + inline-asm velocity integration across all active Tier 0 agents.
        self.prev_tier0_pos.clear();
        for i in 0..t0 {
            self.prev_tier0_pos
                .push((self.agents.rel_x_mm[i], self.agents.rel_z_mm[i]));
        }
        self.propose_market_steps();
        integrate_positions_q16(
            &mut self.agents.rel_x_mm[..t0],
            &mut self.agents.rel_z_mm[..t0],
            &self.agents.vel_x_mm[..t0],
            &self.agents.vel_z_mm[..t0],
            DT_60HZ_Q16,
        );
        self.finish_market_steps(player_start, approach_velocity);
        let mut walker_idx = 0usize;
        for i in 0..t0 {
            let is_market_walker = if self
                .market_walks
                .get(walker_idx)
                .is_some_and(|w| w.slot == i)
            {
                walker_idx += 1;
                true
            } else {
                false
            };
            if self.agents.ai_state[i] != AI_DEAD {
                let (px0, pz0) = self.prev_tier0_pos[i];
                let mut x = self.agents.rel_x_mm[i];
                let mut z = self.agents.rel_z_mm[i];
                let is_walking_gait = matches!(self.agents.anim_state[i], ANIM_WALK | ANIM_RUN);
                if self.life_sim.resident_is_sleeping_on_bed(i) {
                    // Wave-11 (`P2.1` / `RC-6.2`): Preserve real `PropKind::InnBed` mattress
                    // snap (`y_mm >= 570`) without `step_character_body` solid-prop ejection!
                    self.agents.vel_x_mm[i] = 0;
                    self.agents.vel_z_mm[i] = 0;
                    self.agents.anim_state[i] = ANIM_IDLE;
                    self.agents.is_indoors[i] = true;
                } else if !is_market_walker {
                    let allow_smooth_door =
                        self.life_sim.resident_for_agent(i).is_some() || self.is_porter(i);
                    let mut body = crate::character_kernel::CharacterBody {
                        x_mm: x,
                        z_mm: z,
                        elevation_mm: self.agents.elevation_mm[i],
                        vx_mm: self.agents.vel_x_mm[i],
                        vz_mm: self.agents.vel_z_mm[i],
                        yaw_u16: self.agents.yaw_u16[i],
                        floor_level: self.agents.floor_level[i],
                        active_building: self.agents.active_building[i].map(|b| b as u8),
                        is_indoors: self.agents.is_indoors[i],
                        anim_state: self.agents.anim_state[i],
                        anim_phase: self.agents.anim_phase[i],
                        radius_mm: AGENT_RADIUS_MM,
                    };
                    let move_intent = crate::character_kernel::CharacterMoveIntent {
                        desire_vx_mm: self.agents.vel_x_mm[i],
                        desire_vz_mm: self.agents.vel_z_mm[i],
                        target_yaw_u16: None,
                        turn_cap_u16: 0,
                        allow_smooth_door,
                        enforce_water_guard: true,
                        enforce_building_exclusion: false,
                        position_pre_integrated: true,
                        outer_region: Some(self.active_region),
                        stride_phase_per_mm: 32,
                        stride_phase_max_inc: 2_800,
                        update_locomotion_gait: is_walking_gait,
                        run_speed_threshold_mm_s: 2_800,
                    };
                    let outcome = self.scene_collision_accel.step_tier0_character_body(
                        &mut body,
                        move_intent,
                        &self.scene,
                        (px0, pz0),
                    );
                    if outcome.bumped_door.is_some() && allow_smooth_door {
                        self.npc_nav.doorway_traversals_total =
                            self.npc_nav.doorway_traversals_total.saturating_add(1);
                    }
                    if outcome.stair_floor_changed {
                        self.npc_nav.stair_transitions_total =
                            self.npc_nav.stair_transitions_total.saturating_add(1);
                    }
                    x = body.x_mm;
                    z = body.z_mm;
                    let mut elev = body.elevation_mm;
                    let mut fl = body.floor_level;
                    let mut bldg = body.active_building.map(u16::from);
                    let mut indoors = body.is_indoors;
                    let fac_post = Faction::from_u8(self.agents.faction[i]);
                    if is_wildling_faction(fac_post)
                        && push_wildling_out_of_buildings(&self.scene, &mut x, &mut z, 1_200)
                    {
                        fl = 0;
                        bldg = None;
                        indoors = false;
                        elev = self.scene.ground_height_mm(x, z);
                        body.vx_mm = 0;
                        body.vz_mm = 0;
                    }
                    self.agents.rel_x_mm[i] = x;
                    self.agents.rel_z_mm[i] = z;
                    self.agents.elevation_mm[i] = elev;
                    self.agents.floor_level[i] = fl;
                    self.agents.active_building[i] = bldg;
                    self.agents.is_indoors[i] = indoors;
                    self.agents.vel_x_mm[i] = body.vx_mm;
                    self.agents.vel_z_mm[i] = body.vz_mm;
                    self.agents.anim_state[i] = body.anim_state;
                    self.agents.anim_phase[i] = body.anim_phase;
                } else {
                    self.agents.sync_agent_3d_pose(i, &self.scene);
                    if is_walking_gait {
                        let dx = i64::from(x - px0);
                        let dz = i64::from(z - pz0);
                        let ds = isqrt_u64((dx * dx + dz * dz) as u64) as i32;
                        if ds > 0 {
                            self.agents.anim_phase[i] = self.agents.anim_phase[i]
                                .wrapping_add(((ds * 32).clamp(1, 2_800)) as u16);
                        } else {
                            self.agents.anim_state[i] = ANIM_IDLE;
                        }
                    }
                }
            }
            // Perf-R7 (V2-only): Enforce clean pure-integer solid Hero-vs-Hostile melee separation
            // (`>= 960 mm` center-to-center) so standing sword duelists never stack onto the same
            // pixel column or overlap knees even when sandwiched against walls or the brick hearth!
            if self.combat_physics_v2_enabled && self.agents.ai_state[i] != AI_DEAD {
                self.separate_v2_melee_duelist_from_hero(i, wanted);
            }
            // Perf-R6: Enforce Qinghe Tavern 1F brick hearth & vault clearance for BOTH living
            // and fallen Tier-0 actors (strictly V2-gated so legacy determinism is 100% untouched!).
            if self.combat_physics_v2_enabled
                && self.active_region == WorldRegionId::QingheTown
                && self.agents.floor_level[i] == 0
            {
                let mut hx = self.agents.rel_x_mm[i];
                let mut hz = self.agents.rel_z_mm[i];
                let mut hvx = self.agents.vel_x_mm[i];
                let mut hvz = self.agents.vel_z_mm[i];
                if resolve_v2_qinghe_tavern_fixtures(
                    &mut hx,
                    &mut hz,
                    &mut hvx,
                    &mut hvz,
                    AGENT_RADIUS_MM + 60,
                ) {
                    self.agents.rel_x_mm[i] = hx;
                    self.agents.rel_z_mm[i] = hz;
                    self.agents.vel_x_mm[i] = hvx;
                    self.agents.vel_z_mm[i] = hvz;
                }
            }
        }
        self.agents.rebuild_tier0_spatial();
        let (tg_dmg, tg_deflected) = self.tick_boss_telegraphs();
        incoming_hits += tg_dmg;
        deflected |= tg_deflected;

        if deflected {
            self.player.qi_x10 = (self.player.qi_x10 + 180).min(self.player.max_qi_x10);
            self.grant_rage_bps(1_800);
            self.hitstop_ticks = 4;
            self.emit_audio(SimAudioKind::Deflect, 0.0, 0.88);
            self.emit_damage_popup(
                self.player.x_mm,
                2_080,
                self.player.z_mm,
                0,
                DamagePopupKind::Deflect,
            );
            self.emit_vfx(
                SimVfxKind::DeflectRing,
                self.player.x_mm,
                1_100,
                self.player.z_mm,
                self.player.yaw_u16,
                2_100,
                2,
                true,
                [1.0, 0.90, 0.42],
                [8.2, 6.8, 2.2],
            );
            self.push_log("护体弹反成功！敌势受挫 · 内力恢复", [1.0, 0.88, 0.38]);
        }
        if incoming_hits > 0 {
            // Keep player alive at minimum 60 HP only if lethal burst hits? No—clamp cleanly to 18 in demo resilience or allow normal HP drop (420 HP easily absorbs demo hits).
            self.player.hp = (self.player.hp - incoming_hits).max(40);
            self.player.hit_flash = 7;
            self.screen_shake_bps = self.screen_shake_bps.max(2_200);
        }
    }

    fn tick_boss_telegraphs(&mut self) -> (i32, bool) {
        if self.boss_telegraphs.is_empty() {
            return (0, false);
        }
        let mut ready = Vec::new();
        let mut i = 0;
        while i < self.boss_telegraphs.len() {
            let c = self.boss_telegraphs[i].caster_idx as usize;
            let caster_ok = if self.boss_telegraphs[i].caster_idx == TOMB_BOSS_CASTER_ID {
                self.active_tomb.active_inside
                    && self.active_tomb.boss.alive
                    && self.active_tomb.boss.stagger_ticks == 0
            } else if let Some(mk) = crate::mountain_trials::MountainBossKind::from_caster_id(
                self.boss_telegraphs[i].caster_idx,
            ) {
                self.mountain_trials.active_trial == Some(mk)
                    && self.mountain_trials.bosses[mk.index()].sparring_active
                    && self.mountain_trials.bosses[mk.index()].stagger_ticks == 0
            } else {
                c < self.agents.tier0_count
                    && self.agents.ai_state[c] != AI_DEAD
                    && self.agents.stun_ticks[c] == 0
            };
            if !caster_ok {
                self.boss_telegraphs.swap_remove(i);
                continue;
            }
            self.boss_telegraphs[i].age_ticks = self.boss_telegraphs[i].age_ticks.saturating_add(1);
            if self.boss_telegraphs[i].age_ticks >= self.boss_telegraphs[i].windup_ticks {
                ready.push(self.boss_telegraphs.swap_remove(i));
            } else {
                i += 1;
            }
        }
        let mut total_dmg = 0i32;
        let mut any_deflect = false;
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        for tg in ready {
            let tg_base_y = if tg.caster_idx == TOMB_BOSS_CASTER_ID {
                TOMB_FLOOR_Y_MM
            } else {
                self.scene.terrain_height_at(tg.x_mm, tg.z_mm, 50_000).0
            };
            if tg.is_fortress {
                self.emit_vfx(
                    SimVfxKind::FireMeteorLotus,
                    tg.x_mm,
                    tg_base_y + 160,
                    tg.z_mm,
                    tg.yaw_u16,
                    tg.radius_mm,
                    if tg.enraged { 2 } else { 1 },
                    tg.enraged,
                    [1.0, 0.36, 0.08],
                    [5.6, 1.85, 0.24],
                );
                self.add_decal(
                    DecalKind::ScorchMark,
                    tg.x_mm,
                    tg.z_mm,
                    tg.radius_mm * 78 / 100,
                    tg.yaw_u16,
                );
                self.emit_audio(SimAudioKind::ElementalReaction, 0.0, 0.92);
            } else if tg.is_palace {
                self.emit_vfx(
                    SimVfxKind::FrostSpikeFan,
                    tg.x_mm,
                    tg_base_y + 160,
                    tg.z_mm,
                    tg.yaw_u16,
                    tg.radius_mm,
                    if tg.enraged { 2 } else { 1 },
                    tg.enraged,
                    [0.20, 0.88, 0.84],
                    [0.45, 3.2, 3.1],
                );
                self.emit_vfx(
                    SimVfxKind::SuperconductChain,
                    tg.x_mm,
                    tg_base_y + 520,
                    tg.z_mm,
                    tg.yaw_u16,
                    tg.radius_mm,
                    2,
                    tg.enraged,
                    [0.32, 0.96, 0.88],
                    [0.72, 3.8, 3.6],
                );
                self.add_decal(
                    DecalKind::FrostCrust,
                    tg.x_mm,
                    tg.z_mm,
                    tg.radius_mm * 82 / 100,
                    tg.yaw_u16,
                );
                self.emit_audio(SimAudioKind::ElementalReaction, 0.0, 0.92);
            } else {
                self.emit_vfx(
                    SimVfxKind::BladeArcWave,
                    tg.x_mm,
                    tg_base_y + 1_020,
                    tg.z_mm,
                    tg.yaw_u16,
                    tg.radius_mm,
                    if tg.enraged { 2 } else { 1 },
                    tg.enraged,
                    [0.98, 0.26, 0.16],
                    [4.8, 0.88, 0.32],
                );
                self.add_decal(
                    DecalKind::InkSlash,
                    tg.x_mm,
                    tg.z_mm,
                    tg.radius_mm * 70 / 100,
                    tg.yaw_u16,
                );
                self.emit_audio(SimAudioKind::HitImpact, 0.0, 0.86);
            }
            self.screen_shake_bps =
                self.screen_shake_bps
                    .max(if tg.enraged { 4_200 } else { 2_900 });

            let dx = px - tg.x_mm;
            let dz = pz - tg.z_mm;
            let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
            let r2 = i64::from(tg.radius_mm) * i64::from(tg.radius_mm);
            if d2 > r2 {
                continue;
            }
            let in_arc = match tg.shape {
                BossTelegraphShape::Circle => true,
                BossTelegraphShape::Cone { half_arc_u16 } => {
                    if d2 < 900 * 900 {
                        true
                    } else {
                        let yaw_to_p = atan2_u16(dz, dx);
                        let delta = i32::from(yaw_to_p.wrapping_sub(tg.yaw_u16) as i16).abs();
                        delta <= i32::from(half_arc_u16)
                    }
                }
            };
            if !in_arc || self.player.dash_ticks > 0 || self.player.ultimate_iframe_ticks > 0 {
                continue;
            }
            if self.player.guard_ticks > 0 && self.player.guard_ticks <= 16 {
                any_deflect = true;
                self.boss_telegraphs_deflected = self.boss_telegraphs_deflected.wrapping_add(1);
                if tg.caster_idx == TOMB_BOSS_CASTER_ID {
                    self.active_tomb.boss.poise = (self.active_tomb.boss.poise - 190).max(0);
                    self.active_tomb.boss.stagger_ticks = 110;
                    self.active_tomb.boss.weakness_hits += 1;
                    self.emit_damage_popup(
                        self.active_tomb.boss.x_mm,
                        TOMB_FLOOR_Y_MM + 2_200,
                        self.active_tomb.boss.z_mm,
                        190,
                        DamagePopupKind::Melt,
                    );
                } else if let Some((bx, by, bz)) =
                    self.mountain_trials.on_telegraph_deflected(tg.caster_idx)
                {
                    self.emit_damage_popup(bx, by + 2_200, bz, 185, DamagePopupKind::Melt);
                } else {
                    let c = tg.caster_idx as usize;
                    if c < self.agents.tier0_count {
                        self.agents.stun_ticks[c] = 68;
                        self.agents.posture[c] = (self.agents.posture[c] - 65).max(0);
                        self.agents.vel_x_mm[c] = -(cos_bps(tg.yaw_u16) * 8_200) / 10_000;
                        self.agents.vel_z_mm[c] = -(sin_bps(tg.yaw_u16) * 8_200) / 10_000;
                    }
                }
                self.push_log(
                    format!("【破招化解】弹返「{}」· 强敌失衡硬直！", tg.title_zh),
                    [1.0, 0.86, 0.36],
                );
            } else if self.player.guard_ticks > 0 || self.player.super_armor_ticks > 0 {
                total_dmg += (tg.damage * 35) / 100;
            } else {
                total_dmg += tg.damage;
            }
        }
        (total_dmg, any_deflect)
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_vfx(
        &mut self,
        kind: SimVfxKind,
        x_mm: i32,
        y_mm: i32,
        z_mm: i32,
        yaw_u16: u16,
        radius_mm: i32,
        charge_stage: u8,
        empowered: bool,
        color_rgb: [f32; 3],
        hdr_rgb: [f32; 3],
    ) {
        let eff_y_mm = if self.active_tomb.active_inside && y_mm > -5_000 {
            y_mm + TOMB_FLOOR_Y_MM
        } else {
            y_mm
        };
        self.vfx_queue.push(SimVfxEvent {
            kind,
            x_mm,
            y_mm: eff_y_mm,
            z_mm,
            yaw_u16,
            radius_mm,
            charge_stage,
            empowered,
            color_rgb,
            hdr_rgb,
        });
        // M36: Offensive martial skills also strike dynamic roadside highwaymen during open-road encounters!
        if !self.active_tomb.active_inside
            && matches!(
                kind,
                SimVfxKind::BladeArcWave
                    | SimVfxKind::WhirlwindVortex
                    | SimVfxKind::FireMeteorLotus
                    | SimVfxKind::FrostSpikeFan
                    | SimVfxKind::ThunderSkyBolt
                    | SimVfxKind::MeridianPierceCone
                    | SimVfxKind::GaibangDragonAoE
                    | SimVfxKind::AzureDragonTornado
                    | SimVfxKind::SwordRainUltimate
                    | SimVfxKind::MagmaCalderaUltimate
                    | SimVfxKind::StormJudgementUltimate
                    | SimVfxKind::StarChartMythicArray
                    | SimVfxKind::GoldenPalmBellDome
                    | SimVfxKind::PeachBlossomDance
                    | SimVfxKind::FrostLotusEruption
                    | SimVfxKind::LingboMirageRing
            )
        {
            let dmg = 78 + i32::from(charge_stage) * 44 + if empowered { 36 } else { 0 };
            let (hits, resolved_now) = self.open_road.damage_highwaymen_in_radius(
                x_mm,
                z_mm,
                radius_mm.max(3_600) + 1_800,
                dmg,
            );
            if hits > 0 {
                self.player.combo_hits = self.player.combo_hits.saturating_add(hits as u32);
                self.player.combo_timer = 210;
                self.grant_rage_bps((hits as u16) * 320);
                self.emit_damage_popup(x_mm, 1_800, z_mm, dmg, DamagePopupKind::Crit);
            }
            if resolved_now {
                self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(240);
                self.open_road.survival.dry_rations =
                    (self.open_road.survival.dry_rations + 1).min(6);
                self.player.kills = self.player.kills.saturating_add(3);
                self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.92);
                self.push_log(
                    "【驿路奇遇 · 镖车解围】杀退绿林剪径贼！获镖银 240文、干粮 +1，威远镖头续行姑苏！",
                    [0.98, 0.84, 0.36],
                );
            }
            // M74: Offensive Wuxia/Offering skills strike live Convoy Escort Ambush raiders!
            let (c_hits, c_cleared) = self.empire_transit.damage_ambush_raiders_in_radius(
                x_mm,
                z_mm,
                radius_mm.max(4_400) + 2_200,
                dmg,
            );
            if c_hits > 0 {
                self.player.combo_hits = self.player.combo_hits.saturating_add(u32::from(c_hits));
                self.player.combo_timer = 220;
                self.grant_rage_bps(u16::from(c_hits) * 380);
                self.emit_damage_popup(x_mm, 1_900, z_mm, dmg, DamagePopupKind::Crit);
                self.emit_audio(SimAudioKind::Deflect, 0.0, 0.88);
            }
            if let Some((reward_wen, tariff_wen, cargo_zh)) = c_cleared {
                self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(reward_wen);
                self.player.kills = self.player.kills.saturating_add(3);
                self.emit_audio(SimAudioKind::CoinClink, 0.0, 0.96);
                self.push_log(
                    format!(
                        "【押镖大捷 · 护漕解围】尽歼劫镖悍匪！护全「{}」，获镖赏与互市净利 {}文（抽分税 {}文）！",
                        cargo_zh, reward_wen, tariff_wen
                    ),
                    [1.00, 0.86, 0.36],
                );
            }
        }
    }

    #[inline]
    fn emit_audio(&mut self, kind: SimAudioKind, pan: f32, gain: f32) {
        self.audio_queue.push(SimAudioEvent {
            tick: self.tick,
            kind,
            pan: pan.clamp(-1.0, 1.0),
            gain,
        });
    }

    fn alloc_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        id
    }

    /// B8: Returns the count of stone-arch & core-hub bridges traversed by the active horizon route.
    pub fn horizon_route_bridge_crossings(&self) -> u32 {
        self.horizon_nav_bridge_crossings
    }

    /// B8: Pins (`Some(region)`) or clears (`None`) a distant horizon landmark navigation target,
    /// building a 100% pure-integer obstacle-and-grade-aware overland waypoint route without teleporting.
    pub fn set_horizon_landmark_pin(&mut self, target: Option<WorldRegionId>) {
        match target {
            None => {
                self.horizon_nav = HorizonNavState::default();
                self.horizon_nav_vault_indices.clear();
                self.horizon_nav_bridge_crossings = 0;
                self.horizon_nav_stuck_ticks = 0;
                self.push_log(
                    "【天际引标】已取消远方地标引路。".to_owned(),
                    [0.76, 0.82, 0.88],
                );
            }
            Some(reg) => {
                let was_engaged = self.horizon_nav.pathfollow_engaged;
                let (waypoints, vault_indices, bridge_crossings) =
                    self.plan_horizon_route_with_meta((self.player.x_mm, self.player.z_mm), reg);
                let (dest_x, dest_z) = waypoints
                    .last()
                    .copied()
                    .unwrap_or_else(|| HorizonNavState::region_target_center_mm(reg));
                let bearing = atan2_u16(dest_z - self.player.z_mm, dest_x - self.player.x_mm);
                let rem = Self::compute_remaining_route_dist_mm(
                    (self.player.x_mm, self.player.z_mm),
                    &waypoints,
                    0,
                    (dest_x, dest_z),
                );
                self.horizon_nav = HorizonNavState {
                    active_target: Some(reg),
                    waypoints_mm: waypoints,
                    cursor: 0,
                    remaining_dist_mm: rem,
                    bearing_u16: bearing,
                    pathfollow_engaged: was_engaged,
                };
                self.horizon_nav_vault_indices = vault_indices;
                self.horizon_nav_bridge_crossings = bridge_crossings;
                self.horizon_nav_stuck_ticks = 0;
                self.horizon_nav_last_pos = (self.player.x_mm, self.player.z_mm);
                self.push_log(
                    format!(
                        "【天际引标 · 锁定】{}（距此 {}.{} km）",
                        reg.name_zh(),
                        rem / 1_000_000,
                        (rem % 1_000_000) / 100_000
                    ),
                    [0.98, 0.84, 0.42],
                );
            }
        }
    }

    /// B8: Toggles autonomous overland waypoint pursuit (`pathfollow_engaged`) toward `active_target`.
    pub fn toggle_horizon_pathfollow(&mut self) {
        let Some(reg) = self.horizon_nav.active_target else {
            return;
        };
        self.horizon_nav.pathfollow_engaged = !self.horizon_nav.pathfollow_engaged;
        self.horizon_nav_stuck_ticks = 0;
        self.horizon_nav_last_pos = (self.player.x_mm, self.player.z_mm);
        if self.horizon_nav.pathfollow_engaged
            && (self.horizon_nav.waypoints_mm.is_empty()
                || self.horizon_nav.cursor >= self.horizon_nav.waypoints_mm.len())
        {
            let (waypoints, vault_indices, bridge_crossings) =
                self.plan_horizon_route_with_meta((self.player.x_mm, self.player.z_mm), reg);
            self.horizon_nav.waypoints_mm = waypoints;
            self.horizon_nav_vault_indices = vault_indices;
            self.horizon_nav_bridge_crossings = bridge_crossings;
            self.horizon_nav.cursor = 0;
        }
        let msg = if self.horizon_nav.pathfollow_engaged {
            format!("【天际寻途 · 启程】循官道驰赴 {}！", reg.name_zh())
        } else {
            "【天际寻途 · 手动】已交还手动策马操控。".to_owned()
        };
        self.push_log(msg, [0.94, 0.86, 0.50]);
    }

    fn compute_remaining_route_dist_mm(
        pos: (i32, i32),
        waypoints: &[(i32, i32)],
        cursor: usize,
        fallback_dest: (i32, i32),
    ) -> i64 {
        let seg_dist = |a: (i32, i32), b: (i32, i32)| -> i64 {
            let dx = i64::from(b.0) - i64::from(a.0);
            let dz = i64::from(b.1) - i64::from(a.1);
            isqrt_u64((dx * dx + dz * dz) as u64) as i64
        };
        if cursor >= waypoints.len() {
            return seg_dist(pos, fallback_dest);
        }
        let mut total = seg_dist(pos, waypoints[cursor]);
        for pair in waypoints[cursor..].windows(2) {
            total += seg_dist(pair[0], pair[1]);
        }
        total
    }

    #[inline]
    fn is_overland_point_clear(&self, x_mm: i32, z_mm: i32, clearance_mm: i32) -> bool {
        let mut px = x_mm;
        let mut pz = z_mm;
        self.scene
            .resolve_circle_collision(&mut px, &mut pz, clearance_mm, false);
        if px != x_mm || pz != z_mm {
            return false;
        }
        let y = self.scene.ground_height_mm(x_mm, z_mm);
        self.scene
            .resolve_cliff_wall_collision(&mut px, &mut pz, clearance_mm, y);
        px == x_mm && pz == z_mm
    }

    fn is_overland_segment_clear(&self, a: (i32, i32), b: (i32, i32), clearance_mm: i32) -> bool {
        let dx = i64::from(b.0) - i64::from(a.0);
        let dz = i64::from(b.1) - i64::from(a.1);
        let dist = isqrt_u64((dx * dx + dz * dz) as u64) as i64;
        let steps = (dist / 1_600).clamp(1, 64);
        let mut prev_y = self.scene.ground_height_mm(a.0, a.1);
        for s in 1..=steps {
            let x = (i64::from(a.0) + (dx * s) / steps) as i32;
            let z = (i64::from(a.1) + (dz * s) / steps) as i32;
            if !self.is_overland_point_clear(x, z, clearance_mm) {
                return false;
            }
            let y = self.scene.ground_height_mm(x, z);
            if (y - prev_y).abs() > 1_850 {
                return false;
            }
            prev_y = y;
        }
        true
    }

    /// Hierarchical Pure-Integer Overland Route Planner (`0` floats, `0` `HashMap`):
    /// Delegates directly to W6-1's `jianghu_world::plan_long_horizon_route_mm` (56-node
    /// `ContinentWaygraph`, 39 cubic-Hermite spur highways, parted sightline corridors, and
    /// stone-arch river-gorge bridges), stitching local `PLAYER_RADIUS_MM` Core Hub A* onto the
    /// hub exit gate whenever a tight town-courtyard start needs extra wall/cliff clearance.
    pub fn plan_horizon_route_mm(
        &self,
        start_mm: (i32, i32),
        target_region: WorldRegionId,
    ) -> Vec<(i32, i32)> {
        self.plan_horizon_route_with_meta(start_mm, target_region).0
    }

    fn plan_horizon_route_with_meta(
        &self,
        start_mm: (i32, i32),
        target_region: WorldRegionId,
    ) -> (Vec<(i32, i32)>, Vec<usize>, u32) {
        let plan = jianghu_world::plan_long_horizon_route_mm(
            &self.scene,
            start_mm.0,
            start_mm.1,
            target_region,
        );
        let mut waypoints = plan.waypoints_mm;
        let mut vault_indices = plan.vault_indices;
        let bridge_crossings = plan.bridge_crossings;

        let hub_bound = 248_000;
        let start_in_hub = start_mm.0.abs() <= hub_bound && start_mm.1.abs() <= hub_bound;
        if start_in_hub && waypoints.len() >= 2 {
            // Find the hub exit index (first waypoint reaching/leaving the ±244 m Core Hub boundary).
            let gate_idx = waypoints
                .iter()
                .position(|&(x, z)| x.abs() >= 244_000 || z.abs() >= 244_000)
                .unwrap_or(waypoints.len() - 1);
            let hub_clear = waypoints[..=gate_idx]
                .windows(2)
                .all(|pair| self.is_overland_segment_clear(pair[0], pair[1], PLAYER_RADIUS_MM));
            if !hub_clear {
                let gate_wp = waypoints[gate_idx];
                let hub_leg = self.plan_hub_astar_mm(start_mm, gate_wp);
                if !hub_leg.is_empty() {
                    let mut stitched = Vec::with_capacity(hub_leg.len() + waypoints.len());
                    stitched.push(start_mm);
                    for wp in hub_leg {
                        if stitched.last().copied() != Some(wp) {
                            stitched.push(wp);
                        }
                    }
                    let tail_start = stitched.len();
                    for &wp in waypoints.iter().skip(gate_idx + 1) {
                        if stitched.last().copied() != Some(wp) {
                            stitched.push(wp);
                        }
                    }
                    let mut shifted_vaults = Vec::new();
                    for vi in vault_indices {
                        if vi > gate_idx {
                            shifted_vaults.push(tail_start + (vi - gate_idx - 1));
                        }
                    }
                    waypoints = stitched;
                    vault_indices = shifted_vaults;
                }
            }
        }

        // Drop duplicate start coordinate at index 0 so cursor 0 aims immediately forward.
        if waypoints.len() >= 2
            && (waypoints[0].0 - start_mm.0).abs() <= 1_000
            && (waypoints[0].1 - start_mm.1).abs() <= 1_000
        {
            waypoints.remove(0);
            vault_indices.retain_mut(|vi| {
                if *vi > 0 {
                    *vi -= 1;
                    true
                } else {
                    false
                }
            });
        }
        if waypoints.is_empty() {
            waypoints.push(HorizonNavState::region_target_center_mm(target_region));
        }

        // Count distinct Core Hub bridges + W6-1 stone-arch `ContinentBridgeSpan`s crossed by route segments.
        let mut crossed_ids: std::collections::BTreeSet<u16> = std::collections::BTreeSet::new();
        let mut prev_pt = start_mm;
        for &wp in &waypoints {
            let min_z = prev_pt.1.min(wp.1);
            let max_z = prev_pt.1.max(wp.1);
            let mid_x = (prev_pt.0 + wp.0) / 2;
            if min_z <= 15_700 && max_z >= 15_700 && mid_x.abs() <= 45_000 {
                crossed_ids.insert(60_001);
            }
            if min_z <= 95_100 && max_z >= 95_100 && mid_x.abs() <= 12_000 {
                crossed_ids.insert(60_002);
            }
            for num in [0i32, 1, 2, 3, 4] {
                let sx = prev_pt.0 + ((wp.0 - prev_pt.0) * num) / 4;
                let sz = prev_pt.1 + ((wp.1 - prev_pt.1) * num) / 4;
                for br in &self.scene.continent_bridges {
                    if br.covers_walkable_mm(sx, sz, PLAYER_RADIUS_MM) {
                        crossed_ids.insert(br.id);
                    }
                }
            }
            prev_pt = wp;
        }
        let bridge_crossings = bridge_crossings.max(crossed_ids.len() as u32);

        (waypoints, vault_indices, bridge_crossings)
    }

    fn plan_hub_astar_mm(&self, start: (i32, i32), goal: (i32, i32)) -> Vec<(i32, i32)> {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;

        let cell_mm: i32 = 4_000;
        let pad_mm: i32 = 36_000;
        let min_x = ((start.0.min(goal.0) - pad_mm).max(-256_000) / cell_mm) * cell_mm;
        let max_x = ((start.0.max(goal.0) + pad_mm).min(256_000) / cell_mm) * cell_mm;
        let min_z = ((start.1.min(goal.1) - pad_mm).max(-256_000) / cell_mm) * cell_mm;
        let max_z = ((start.1.max(goal.1) + pad_mm).min(256_000) / cell_mm) * cell_mm;
        let cols = (((max_x - min_x) / cell_mm) + 1).max(2) as usize;
        let rows = (((max_z - min_z) / cell_mm) + 1).max(2) as usize;
        let total = cols * rows;
        if total > 32_000 {
            return vec![goal];
        }

        let to_grid = |p: (i32, i32)| -> (usize, usize) {
            let cx = ((p.0 - min_x + cell_mm / 2) / cell_mm).clamp(0, cols as i32 - 1) as usize;
            let cz = ((p.1 - min_z + cell_mm / 2) / cell_mm).clamp(0, rows as i32 - 1) as usize;
            (cx, cz)
        };
        let to_world = |gx: usize, gz: usize| -> (i32, i32) {
            (min_x + gx as i32 * cell_mm, min_z + gz as i32 * cell_mm)
        };

        let (mut sx, mut sz) = to_grid(start);
        let (mut gx, mut gz) = to_grid(goal);
        let clearance = PLAYER_RADIUS_MM + 220;

        let mut walkable = vec![false; total];
        let mut heights = vec![0i32; total];
        for r in 0..rows {
            for c in 0..cols {
                let idx = r * cols + c;
                let (wx, wz) = to_world(c, r);
                walkable[idx] = self.is_overland_point_clear(wx, wz, clearance);
                heights[idx] = self.scene.ground_height_mm(wx, wz);
            }
        }
        // Snap start/goal grid cells to nearest walkable cell if sitting right against a curb
        let snap_walkable = |cx0: usize, cz0: usize| -> (usize, usize) {
            if walkable[cz0 * cols + cx0] {
                return (cx0, cz0);
            }
            for rad in 1..=5isize {
                for dz in -rad..=rad {
                    for dx in -rad..=rad {
                        let nx = cx0 as isize + dx;
                        let nz = cz0 as isize + dz;
                        if nx >= 0
                            && nz >= 0
                            && (nx as usize) < cols
                            && (nz as usize) < rows
                            && walkable[nz as usize * cols + nx as usize]
                        {
                            return (nx as usize, nz as usize);
                        }
                    }
                }
            }
            (cx0, cz0)
        };
        (sx, sz) = snap_walkable(sx, sz);
        (gx, gz) = snap_walkable(gx, gz);
        let start_idx = sz * cols + sx;
        let goal_idx = gz * cols + gx;

        let heur = |c: usize, r: usize| -> i64 {
            let dx = (c as i64 - gx as i64).abs();
            let dz = (r as i64 - gz as i64).abs();
            let diag = dx.min(dz);
            let straight = dx.max(dz) - diag;
            diag * 5_657 + straight * 4_000
        };

        let mut g_score = vec![i64::MAX; total];
        let mut came_from = vec![u32::MAX; total];
        let mut heap: BinaryHeap<(Reverse<i64>, Reverse<usize>)> = BinaryHeap::new();
        g_score[start_idx] = 0;
        heap.push((Reverse(heur(sx, sz)), Reverse(start_idx)));

        let mut best_reached = start_idx;
        let mut best_h = heur(sx, sz);

        const DIRS: [(isize, isize, i64); 8] = [
            (0, 1, 4_000),
            (0, -1, 4_000),
            (1, 0, 4_000),
            (-1, 0, 4_000),
            (1, 1, 5_657),
            (-1, 1, 5_657),
            (1, -1, 5_657),
            (-1, -1, 5_657),
        ];

        while let Some((Reverse(_f), Reverse(cur))) = heap.pop() {
            if cur == goal_idx {
                best_reached = cur;
                break;
            }
            let cr = cur / cols;
            let cc = cur % cols;
            let ch = heur(cc, cr);
            if ch < best_h {
                best_h = ch;
                best_reached = cur;
            }
            let cur_g = g_score[cur];
            let (wx0, wz0) = to_world(cc, cr);
            let y0 = heights[cur];

            for &(dc, dr, step_cost) in &DIRS {
                let nc = cc as isize + dc;
                let nr = cr as isize + dr;
                if nc < 0 || nr < 0 || (nc as usize) >= cols || (nr as usize) >= rows {
                    continue;
                }
                let nc_u = nc as usize;
                let nr_u = nr as usize;
                let nidx = nr_u * cols + nc_u;
                if !walkable[nidx] {
                    continue;
                }
                // Prevent diagonal corner-cutting across walls or canal parapets
                if dc != 0
                    && dr != 0
                    && (!walkable[cr * cols + nc_u] || !walkable[nr_u * cols + cc])
                {
                    continue;
                }
                let y1 = heights[nidx];
                let dy = (y1 - y0).abs();
                if dy > 1_900 {
                    continue;
                }
                let (wx1, wz1) = to_world(nc_u, nr_u);
                let mid = ((wx0 + wx1) / 2, (wz0 + wz1) / 2);
                if !self.is_overland_point_clear(mid.0, mid.1, clearance) {
                    continue;
                }
                let road_bonus = if imperial_road_distance_mm(wx1, wz1) <= 6_500 {
                    0i64
                } else {
                    700i64
                };
                let tentative_g = cur_g + step_cost + i64::from(dy) * 2 + road_bonus;
                if tentative_g < g_score[nidx] {
                    g_score[nidx] = tentative_g;
                    came_from[nidx] = cur as u32;
                    let f = tentative_g + heur(nc_u, nr_u);
                    heap.push((Reverse(f), Reverse(nidx)));
                }
            }
        }

        let mut raw_pts = Vec::new();
        let mut trace = best_reached;
        while trace != u32::MAX as usize {
            let r = trace / cols;
            let c = trace % cols;
            raw_pts.push(to_world(c, r));
            if trace == start_idx {
                break;
            }
            trace = came_from[trace] as usize;
        }
        raw_pts.reverse();
        if raw_pts.last().copied() != Some(goal) {
            raw_pts.push(goal);
        }

        // Pure-integer line-of-sight string-pulling simplification (`<= 32 m` max chord so post-road stays tight)
        let mut simplified = Vec::with_capacity(raw_pts.len());
        let mut anchor_pos = start;
        let mut i = 0usize;
        while i < raw_pts.len() {
            let mut furthest = i;
            for (j, &cand) in raw_pts.iter().enumerate().skip(i + 1) {
                let d2 = i64::from(cand.0 - anchor_pos.0).pow(2)
                    + i64::from(cand.1 - anchor_pos.1).pow(2);
                if d2 <= 32_000i64 * 32_000
                    && self.is_overland_segment_clear(anchor_pos, cand, clearance)
                {
                    furthest = j;
                } else if d2 > 32_000i64 * 32_000 {
                    break;
                }
            }
            let chosen = raw_pts[furthest];
            simplified.push(chosen);
            anchor_pos = chosen;
            i = furthest + 1;
        }
        if simplified.is_empty() {
            simplified.push(goal);
        }
        simplified
    }

    /// B8: Per-tick live bearing/distance refresh + pure-integer lookahead waypoint pursuit
    /// with instant manual WASD override, dynamic coach/wall avoidance, and automatic `轻功` ridge-vault.
    fn step_horizon_nav_pursuit(&mut self, intent: &mut PlayerIntent) {
        let Some(target_reg) = self.horizon_nav.active_target else {
            return;
        };
        let px = self.player.x_mm;
        let pz = self.player.z_mm;
        let dest = self
            .horizon_nav
            .waypoints_mm
            .last()
            .copied()
            .unwrap_or_else(|| HorizonNavState::region_target_center_mm(target_reg));
        self.horizon_nav.bearing_u16 = atan2_u16(dest.1 - pz, dest.0 - px);

        if self.active_tomb.active_inside
            || self.outer_bosses_crypts.active_crypt_idx.is_some()
            || self.festivals.west_pier.engaged()
        {
            self.horizon_nav.pathfollow_engaged = false;
            self.horizon_nav.remaining_dist_mm = Self::compute_remaining_route_dist_mm(
                (px, pz),
                &self.horizon_nav.waypoints_mm,
                self.horizon_nav.cursor,
                dest,
            );
            return;
        }

        // Instant manual WASD override: touching the movement stick hands control back immediately!
        if self.horizon_nav.pathfollow_engaged
            && (intent.move_x.abs() > 120 || intent.move_z.abs() > 120)
        {
            self.horizon_nav.pathfollow_engaged = false;
            self.horizon_nav_stuck_ticks = 0;
        }

        // Advance cursor across reached waypoints (tighter inside Core Hub & on river bridges so
        // warhorses track bridge centerlines cleanly without cutting parapet corners).
        let is_mounted = self.player.mounted_horse_idx.is_some();
        let in_hub_or_bridge = (px.abs() <= 248_000 && pz.abs() <= 248_000)
            || self.scene.is_on_continent_bridge(px, pz, 0);
        let reach_r: i64 = match (is_mounted, in_hub_or_bridge) {
            (true, true) => 2_400,
            (true, false) => 4_200,
            (false, true) => 1_800,
            (false, false) => 2_600,
        };
        while self.horizon_nav.cursor + 1 < self.horizon_nav.waypoints_mm.len() {
            let wp = self.horizon_nav.waypoints_mm[self.horizon_nav.cursor];
            let dx = i64::from(wp.0 - px);
            let dz = i64::from(wp.1 - pz);
            if dx * dx + dz * dz <= reach_r * reach_r {
                self.horizon_nav.cursor += 1;
            } else {
                break;
            }
        }

        self.horizon_nav.remaining_dist_mm = Self::compute_remaining_route_dist_mm(
            (px, pz),
            &self.horizon_nav.waypoints_mm,
            self.horizon_nav.cursor,
            dest,
        );

        if !self.horizon_nav.pathfollow_engaged {
            return;
        }

        // Check final landmark arrival (`<= 7.5 m` from final waypoint or target anchor inside region)
        let final_wp = self
            .horizon_nav
            .waypoints_mm
            .last()
            .copied()
            .unwrap_or(dest);
        let dfx = i64::from(final_wp.0 - px);
        let dfz = i64::from(final_wp.1 - pz);
        let dist_final_mm = isqrt_u64((dfx * dfx + dfz * dfz) as u64) as i64;
        if dist_final_mm <= 7_200 {
            self.horizon_nav.cursor = self.horizon_nav.waypoints_mm.len();
            self.horizon_nav.pathfollow_engaged = false;
            self.horizon_nav_stuck_ticks = 0;
            self.push_log(
                format!("【天际引标 · 抵达】已纵马驰抵 {}！", target_reg.name_zh()),
                [0.62, 0.96, 0.82],
            );
            return;
        }

        if self.horizon_nav.cursor >= self.horizon_nav.waypoints_mm.len() {
            let (waypoints, vault_indices, bridge_crossings) =
                self.plan_horizon_route_with_meta((px, pz), target_reg);
            self.horizon_nav.waypoints_mm = waypoints;
            self.horizon_nav_vault_indices = vault_indices;
            self.horizon_nav_bridge_crossings = bridge_crossings;
            self.horizon_nav.cursor = 0;
        }

        // Pure-pursuit lookahead target along the active W6-1 waypoint chain
        let cur_wp = self.horizon_nav.waypoints_mm[self.horizon_nav.cursor];
        let tight_track =
            in_hub_or_bridge || self.scene.is_on_continent_bridge(cur_wp.0, cur_wp.1, 0);
        let lookahead_mm: i64 = match (is_mounted, tight_track) {
            (true, true) => 3_600,
            (true, false) => 7_500,
            (false, true) => 2_400,
            (false, false) => 4_500,
        };
        let mut lx = cur_wp.0;
        let mut lz = cur_wp.1;
        let d_cur =
            isqrt_u64((i64::from(lx - px).pow(2) + i64::from(lz - pz).pow(2)) as u64) as i64;
        if d_cur < lookahead_mm && self.horizon_nav.cursor + 1 < self.horizon_nav.waypoints_mm.len()
        {
            let next_wp = self.horizon_nav.waypoints_mm[self.horizon_nav.cursor + 1];
            let seg_dx = i64::from(next_wp.0 - lx);
            let seg_dz = i64::from(next_wp.1 - lz);
            let seg_len = isqrt_u64((seg_dx * seg_dx + seg_dz * seg_dz) as u64) as i64;
            if seg_len > 1 {
                let extra = (lookahead_mm - d_cur).min(seg_len);
                lx += ((seg_dx * extra) / seg_len) as i32;
                lz += ((seg_dz * extra) / seg_len) as i32;
            }
        }

        let mut steer_yaw = atan2_u16(lz - pz, lx - px);

        // Dynamic trade-coach & local obstacle tangential avoidance
        for coach in &self.open_road.coaches {
            let cdx = coach.x_mm - px;
            let cdz = coach.z_mm - pz;
            let cd2 = i64::from(cdx) * i64::from(cdx) + i64::from(cdz) * i64::from(cdz);
            if cd2 > 0 && cd2 <= 7_200i64 * 7_200 {
                let fwd_x = cos_bps(steer_yaw);
                let fwd_z = sin_bps(steer_yaw);
                let ahead = (i64::from(cdx) * i64::from(fwd_x) + i64::from(cdz) * i64::from(fwd_z))
                    / 10_000;
                let lat = (-i64::from(cdx) * i64::from(fwd_z) + i64::from(cdz) * i64::from(fwd_x))
                    / 10_000;
                if ahead > -800 && lat.abs() < 2_600 {
                    let deflect: u16 = if lat >= 0 { 59_400 } else { 6_136 }; // ±33.7°
                    steer_yaw = steer_yaw.wrapping_add(deflect);
                    break;
                }
            }
        }

        let probe_x = px + (cos_bps(steer_yaw) * 1_900) / 10_000;
        let probe_z = pz + (sin_bps(steer_yaw) * 1_900) / 10_000;
        if !self.is_overland_point_clear(probe_x, probe_z, PLAYER_RADIUS_MM + 120) {
            for &offset in &[
                5_461u16, 60_075u16, 10_922u16, 54_614u16, 16_384u16, 49_152u16,
            ] {
                let cand_yaw = steer_yaw.wrapping_add(offset);
                let cx = px + (cos_bps(cand_yaw) * 1_900) / 10_000;
                let cz = pz + (sin_bps(cand_yaw) * 1_900) / 10_000;
                if self.is_overland_point_clear(cx, cz, PLAYER_RADIUS_MM + 120) {
                    steer_yaw = cand_yaw;
                    break;
                }
            }
        }

        // Stuck & steep-ridge detection -> automatic `轻功` ridge-vault (on foot) or local replan
        let moved_mm =
            (px - self.horizon_nav_last_pos.0).abs() + (pz - self.horizon_nav_last_pos.1).abs();
        self.horizon_nav_last_pos = (px, pz);
        if moved_mm < 35 {
            self.horizon_nav_stuck_ticks = self.horizon_nav_stuck_ticks.saturating_add(1);
        } else {
            self.horizon_nav_stuck_ticks = 0;
        }
        let y_here = self.scene.ground_height_mm(px, pz);
        let y_ahead = self.scene.ground_height_mm(probe_x, probe_z);
        let scheduled_vault = self
            .horizon_nav_vault_indices
            .contains(&self.horizon_nav.cursor);
        if !is_mounted
            && (scheduled_vault
                || (y_ahead - y_here >= 550 && y_ahead - y_here <= 4_500)
                || self.horizon_nav_stuck_ticks == 8)
        {
            intent.jump_pressed = true;
        }
        if self.horizon_nav_stuck_ticks >= 28 {
            let (waypoints, vault_indices, bridge_crossings) =
                self.plan_horizon_route_with_meta((px, pz), target_reg);
            self.horizon_nav.waypoints_mm = waypoints;
            self.horizon_nav_vault_indices = vault_indices;
            self.horizon_nav_bridge_crossings = bridge_crossings;
            self.horizon_nav.cursor = 0;
            self.horizon_nav_stuck_ticks = 0;
        }

        // Proportional arrival throttle inside the final 10 m so arrival stops gracefully
        let throttle = if dist_final_mm < 10_500 {
            ((dist_final_mm * 1_000) / 10_500).clamp(320, 1_000) as i32
        } else {
            1_000
        };
        intent.move_x = ((cos_bps(steer_yaw) * throttle) / 10_000).clamp(-1_000, 1_000) as i16;
        intent.move_z = ((sin_bps(steer_yaw) * throttle) / 10_000).clamp(-1_000, 1_000) as i16;
    }

    pub fn metrics(&self) -> SimMetrics {
        SimMetrics {
            backend: active_backend(),
            last_step_us: self.last_step_us,
            last_kernel_us: self.last_kernel_us,
            total_agents: self.agents.len(),
            tier0_agents: self.agents.tier0_count,
            tier1_agents: self.agents.tier1_count(),
            tier2_agents: self.agents.tier2_count(),
            props_intact: self.scene.intact_prop_count(),
            props_destroyed: self.scene.destroyed_prop_count(),
            debris_active: self.debris.iter().filter(|d| d.active).count(),
            decals_active: self.decals.len(),
            macro_events_processed: self.agents.macro_events_processed,
            kinetic_energy_checksum: self.last_energy_checksum,
        }
    }

    pub fn state_hash(&self) -> StateHash {
        let mut h = StateHash::builder();
        h.u64(self.tick)
            .i32(self.player.x_mm)
            .i32(self.player.z_mm)
            .i32(self.player.elevation_mm)
            .u8(self.player.floor_level)
            .i32(self.player.hp)
            .i32(self.player.qi_x10)
            .u32(self.player.kills)
            .u32(u32::from(self.player.rage_bps))
            .u8(self.player.fury_ramp_stacks)
            .u32(self.player.last_dc_count)
            .u32(self.skill_fields.len() as u32)
            .u32(self.reactions_triggered_total)
            .u32(self.ultimates_cast_total)
            .i32(self.crime_heat_bps)
            .u32(self.scene.destroyed_prop_count() as u32)
            .u64(self.agents.macro_events_processed)
            .u64(self.last_energy_checksum);
        for i in 0..self.agents.tier0_count {
            h.i32(self.agents.rel_x_mm[i])
                .i32(self.agents.rel_z_mm[i])
                .i32(self.agents.elevation_mm[i])
                .u8(self.agents.floor_level[i])
                .u8(u8::from(self.agents.is_indoors[i]))
                .i16(self.agents.hp[i])
                .u8(self.agents.ai_state[i]);
        }
        h.i32(self.chunk_window.center.x)
            .i32(self.chunk_window.center.z)
            .i32(i32::from(self.chunk_window.active_county_id));
        for b in &self.cruising_boats {
            h.i32(b.x_mm).i32(b.z_mm);
        }
        for f in &self.skill_fields {
            h.u32(f.id).u8(f.kind as u8).u32(u32::from(f.age_ticks));
        }
        for &opened in &self.chest_opened {
            h.u8(u8::from(opened));
        }
        h.u32(self.boss_telegraphs_fired)
            .u32(self.boss_telegraphs_deflected)
            .u32(u32::from(self.raid_tier))
            .u32(u32::from(self.day_count))
            .u32(u32::from(self.solar_hour_bps))
            .u8(self.active_region as u8)
            .u32(u32::from(self.daily_market_flux_bps));
        for &nh in &self.node_harvested {
            h.u8(u8::from(nh));
        }
        h.u32(self.raid_clears)
            .u32(self.keg_explosions_total)
            .u8(self.tomb_braziers_lit)
            .u8(self.maze_levers_pulled)
            .u8(self.pressure_plates_active)
            .u8(self.signal_beacons_lit)
            .u32(self.windows_breached_total)
            .i32(self.player.vel_y_mm)
            .u8(u8::from(self.player.on_rooftop))
            .u32(u32::from(self.player.feilong_sentry_ticks))
            .u32(u32::from(self.player.liumai_stream_ticks))
            .u32(self.pending_keg_blasts.len() as u32)
            .u32(self.boss_telegraphs.len() as u32);
        for tg in &self.boss_telegraphs {
            h.u32(tg.caster_idx)
                .i32(tg.x_mm)
                .i32(tg.z_mm)
                .u32(u32::from(tg.age_ticks))
                .u8(u8::from(tg.enraged));
        }
        h.u8(self.player.mounted_horse_idx.unwrap_or(255))
            .u32(self.substance_reactions_total)
            .u32(self.substance_pools.len() as u32);
        self.society.hash_into(&mut h);
        self.open_road.hash_into(&mut h);
        self.gastronomy.write_hash(&mut h);
        self.life_sim.write_hash(&mut h);
        self.counter.hash(&mut h);
        if self.last_local_receipt > 0 || !self.counter_plated {
            h.u32(u32::from(self.last_local_receipt));
            h.u8(u8::from(self.counter_plated));
        }
        self.trade_supply.write_hash(&mut h);
        self.survey_runtime.write_hash(&mut h);
        self.biopic.write_hash(&mut h);
        for dr in &self.desiring_residents {
            dr.hash_into(&mut h);
        }
        self.ontology_supply.hash_into(&mut h);
        self.supply_chain.hash_into(&mut h);
        self.npc_nav.hash_into(&mut h);
        for c in &self.porter_carriers {
            c.hash_into(&mut h);
        }
        self.mountain_ordeal.hash_into(&mut h);
        self.weather.hash_into(&mut h);
        self.mountain_trials.hash_into(&mut h);
        self.maritime_voyage.hash_into(&mut h);
        self.festivals.hash_into(&mut h);
        self.skiff_helm.hash_into(&mut h);
        self.empire_transit.hash_into(&mut h);
        self.wuxia_gauntlet.hash_into(&mut h);
        self.squads_lairs.hash_into(&mut h);
        self.citadel_raid.hash_into(&mut h);
        self.sighting_ledger.hash_into(&mut h);
        self.companion_squad.hash_into(&mut h);
        self.culinary_mastery.hash_into(&mut h);
        self.banquet_tournament.hash_into(&mut h);
        self.bounty_board.hash_into(&mut h);
        self.living_campaign.hash_into(&mut h);
        self.outer_bosses_crypts.hash_into(&mut h);
        self.story_ledger.hash_into(&mut h);
        self.narrative_exam.hash_into(&mut h);
        self.player_needs.hash_into(&mut h);
        if self.horizon_nav.active_target.is_some() {
            self.horizon_nav.hash_into(&mut h);
        }
        // Wave `U2` + `U5`: Conditionally hash V2/U5 physics/AI/destructibles/acoustics ONLY when
        // enabled (guarantees 100% bit-identical M0–M120 & ShowcaseM97 state hashes when disabled!).
        if self.combat_physics_v2_enabled {
            self.combat_physics_v2.hash_into(&mut h);
            self.parity_ai_v2.hash_into(&mut h);
            self.destructibles_v2.hash_into(&mut h);
            h.u32(self.destructible_break_history.len() as u32);
            h.u32(self.acoustic_combat_events_v2.len() as u32);
        }
        h.u8(self.lair_vanguard_boss_triggered_mask);
        h.u64(self.aegis_metrics.cbf_interventions_total)
            .u64(self.aegis_metrics.rvo_yields_total)
            .u32(self.aegis_metrics.los_verified_sightings)
            .u32(self.aegis_metrics.los_blocked_false_reports);
        self.sku_fx_ring.hash_into(&mut h);
        for pool in &self.substance_pools {
            h.u32(pool.id)
                .u8(pool.kind as u8)
                .i32(pool.x_mm)
                .i32(pool.z_mm)
                .u32(u32::from(pool.age_ticks));
        }
        for horse in &self.horse_mounts {
            h.u8(horse.id).i32(horse.x_mm).i32(horse.z_mm);
        }
        h.u8(self.player.active_activity as u8)
            .u32(u32::from(self.activities_performed_mask))
            .u8(u8::from(self.active_tomb.active_inside))
            .u8(self.active_tomb.layout.site as u8)
            .u32(self.active_tomb.layout.run_index)
            .u32(self.active_tomb.total_clears)
            .i32(self.active_tomb.boss.hp)
            .i32(self.active_tomb.boss.poise)
            .u32(self.active_tomb.loot_drops.len() as u32)
            .u32(u32::from(self.active_tomb.layout.light_puzzle.lit_mirrors))
            .u32(u32::from(
                self.active_tomb.layout.light_puzzle.seal_unlocked,
            ))
            .u32(u32::from(
                self.active_tomb.layout.light_puzzle.relic_vault_claimed,
            ));
        for mir in &self.active_tomb.layout.light_puzzle.mirrors {
            h.u32(u32::from(mir.yaw_octant));
        }
        self.hero_build.hash_into(&mut h);
        for (st, dr) in self.rng.all_states() {
            h.u64(st).u64(dr);
        }
        h.finish()
    }
}

#[inline]
fn fac_is_human(raw: u8) -> bool {
    !Faction::from_u8(raw).is_wildling()
}

/// Exact world-space 2D footprints (`floor_level == 0`, `QingheTown`) for M44 solid architectural
/// fixtures inside `清河酒楼 1F` (`world_render.rs:2788` Dual-Wok Brick Hearth & `:2802` Viceroy
/// Vault) so V2 indoor combat actors & blade sweeps never interpenetrate solid masonry/cabinetry.
pub(super) const QINGHE_TAVERN_1F_SOLID_FIXTURES: [crate::aegis_crowd::SolidBox2dMm; 2] = [
    // `御膳双灶铁釜` Imperial Dual-Wok Brick Hearth: world (-5.6, 0.0, -6.9), scale 0.88,
    // GLB BrickBody ±0.96×±0.45 m + Grate/Chimney ±0.48 m -> padded half-extents 900×500 mm.
    crate::aegis_crowd::SolidBox2dMm {
        min_x_mm: -6_500,
        max_x_mm: -4_700,
        min_z_mm: -7_400,
        max_z_mm: -6_400,
    },
    // `总督秘库珍器柜` Viceroy Treasure Vault: world (1.0, 0.0, -7.4), scale 0.86, ~780×440 mm.
    crate::aegis_crowd::SolidBox2dMm {
        min_x_mm: 220,
        max_x_mm: 1_780,
        min_z_mm: -7_840,
        max_z_mm: -6_960,
    },
];

/// Pure-integer circle-vs-AABB separation pushing any overlapping actor strictly clear of
/// `[min_x..=max_x, min_z..=max_z]` by `radius_mm` and zeroing inward normal velocity.
#[inline]
fn resolve_circle_vs_aabb_mm(
    x: &mut i32,
    z: &mut i32,
    vx: &mut i32,
    vz: &mut i32,
    radius_mm: i32,
    box2d: crate::aegis_crowd::SolidBox2dMm,
) -> bool {
    if *x < box2d.min_x_mm - radius_mm
        || *x > box2d.max_x_mm + radius_mm
        || *z < box2d.min_z_mm - radius_mm
        || *z > box2d.max_z_mm + radius_mm
    {
        return false;
    }
    let cx = (*x).clamp(box2d.min_x_mm, box2d.max_x_mm);
    let cz = (*z).clamp(box2d.min_z_mm, box2d.max_z_mm);
    let dx = *x - cx;
    let dz = *z - cz;
    if dx == 0 && dz == 0 {
        // Center lies inside or on the AABB boundary: eject along shallowest face, breaking ties
        // toward south (`+Z` open crane rug) then east (`+X` grand aisle).
        let d_south = box2d.max_z_mm - *z;
        let d_east = box2d.max_x_mm - *x;
        let d_west = *x - box2d.min_x_mm;
        let d_north = *z - box2d.min_z_mm;
        if d_south <= d_east && d_south <= d_west && d_south <= d_north {
            *z = box2d.max_z_mm + radius_mm;
            if *vz < 0 {
                *vz = 0;
            }
        } else if d_east <= d_west && d_east <= d_north {
            *x = box2d.max_x_mm + radius_mm;
            if *vx < 0 {
                *vx = 0;
            }
        } else if d_west <= d_north {
            *x = box2d.min_x_mm - radius_mm;
            if *vx > 0 {
                *vx = 0;
            }
        } else {
            *z = box2d.min_z_mm - radius_mm;
            if *vz > 0 {
                *vz = 0;
            }
        }
        return true;
    }
    let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
    let r2 = i64::from(radius_mm) * i64::from(radius_mm);
    if d2 >= r2 {
        return false;
    }
    let d = (isqrt_u64(d2 as u64) as i64).max(1);
    let push_r = i64::from(radius_mm) + 2;
    *x = cx + ((i64::from(dx) * push_r) / d) as i32;
    *z = cz + ((i64::from(dz) * push_r) / d) as i32;
    let vn_num = i64::from(*vx) * i64::from(dx) + i64::from(*vz) * i64::from(dz);
    if vn_num < 0 {
        *vx -= ((vn_num * i64::from(dx)) / d2.max(1)) as i32;
        *vz -= ((vn_num * i64::from(dz)) / d2.max(1)) as i32;
    }
    true
}

/// Push any floor-0 Qinghe actor strictly clear of the `清河酒楼 1F` Dual-Wok Brick Hearth & Vault.
#[inline]
fn resolve_v2_qinghe_tavern_fixtures(
    x: &mut i32,
    z: &mut i32,
    vx: &mut i32,
    vz: &mut i32,
    radius_mm: i32,
) -> bool {
    if !(-7_600..=2_800).contains(x) || !(-8_800..=-5_400).contains(z) {
        return false;
    }
    let mut pushed = false;
    for fx in QINGHE_TAVERN_1F_SOLID_FIXTURES {
        if resolve_circle_vs_aabb_mm(x, z, vx, vz, radius_mm, fx) {
            pushed = true;
        }
    }
    pushed
}

#[inline]
fn is_wildling_faction(fac: Faction) -> bool {
    fac.is_wildling()
}

/// Pure-integer check whether `(x_mm, z_mm)` falls within `margin_mm` of any Qinghe building or
/// rural farmhouse footprint (used to keep grazing/prowling wildlings strictly in outer clearings).
fn point_near_any_building(scene: &SettlementScene, x_mm: i32, z_mm: i32, margin_mm: i32) -> bool {
    for b in &scene.buildings {
        if x_mm >= b.min_x - margin_mm
            && x_mm <= b.max_x + margin_mm
            && z_mm >= b.min_z - margin_mm
            && z_mm <= b.max_z + margin_mm
        {
            return true;
        }
    }
    for fh in &scene.rural_farmhouses {
        let hw = fh.width_mm / 2 + margin_mm;
        let hd = fh.depth_mm / 2 + margin_mm;
        if x_mm >= fh.x_mm - hw
            && x_mm <= fh.x_mm + hw
            && z_mm >= fh.z_mm - hd
            && z_mm <= fh.z_mm + hd
        {
            return true;
        }
    }
    false
}

/// Hard post-integration exclusion ensuring no wildling (grazing, prowling, chasing, or fleeing)
/// can ever penetrate any `scene.buildings` or `scene.rural_farmhouses` footprint (`0` floats).
fn push_wildling_out_of_buildings(
    scene: &SettlementScene,
    x_mm: &mut i32,
    z_mm: &mut i32,
    margin_mm: i32,
) -> bool {
    let mut pushed = false;
    let push_box = |x: &mut i32, z: &mut i32, x0: i32, x1: i32, z0: i32, z1: i32| -> bool {
        if *x >= x0 && *x <= x1 && *z >= z0 && *z <= z1 {
            let d_left = *x - x0;
            let d_right = x1 - *x;
            let d_top = *z - z0;
            let d_bot = z1 - *z;
            let m = d_left.min(d_right).min(d_top).min(d_bot);
            if m == d_left {
                *x = x0 - 1;
            } else if m == d_right {
                *x = x1 + 1;
            } else if m == d_top {
                *z = z0 - 1;
            } else {
                *z = z1 + 1;
            }
            true
        } else {
            false
        }
    };
    for b in &scene.buildings {
        if push_box(
            x_mm,
            z_mm,
            b.min_x - margin_mm,
            b.max_x + margin_mm,
            b.min_z - margin_mm,
            b.max_z + margin_mm,
        ) {
            pushed = true;
        }
    }
    for fh in &scene.rural_farmhouses {
        let hw = fh.width_mm / 2 + margin_mm;
        let hd = fh.depth_mm / 2 + margin_mm;
        if push_box(
            x_mm,
            z_mm,
            fh.x_mm - hw,
            fh.x_mm + hw,
            fh.z_mm - hd,
            fh.z_mm + hd,
        ) {
            pushed = true;
        }
    }
    pushed
}

/// Wave `U5` bit-exact read-only static CSR spatial index accelerating Tier-0 `step_character_body`
/// & AEGIS wall lookups inside the Qinghe hub (`[-288 m, +288 m]`) by ~100× with ZERO `StateHash`
/// or behavioral divergence!
const ACCEL_MIN_MM: i32 = -288_000;
const ACCEL_CELL_MM: i32 = 8_000;
const ACCEL_DIM: usize = 72;
const ACCEL_CELLS: usize = ACCEL_DIM * ACCEL_DIM;
const ACCEL_PAD_MM: i32 = 1_600;

#[derive(Clone, Debug)]
struct CsrGridU16 {
    ranges: Vec<(u32, u16)>,
    indices: Vec<u16>,
}

impl CsrGridU16 {
    fn build<F>(count: usize, mut bounds_fn: F) -> Self
    where
        F: FnMut(usize) -> Option<(i32, i32, i32, i32)>,
    {
        let mut buckets: Vec<Vec<u16>> = vec![Vec::new(); ACCEL_CELLS];
        for idx in 0..count {
            let Some((raw_min_x, raw_max_x, raw_min_z, raw_max_z)) = bounds_fn(idx) else {
                continue;
            };
            let (min_x, max_x) = if raw_min_x <= raw_max_x {
                (raw_min_x, raw_max_x)
            } else {
                (raw_max_x, raw_min_x)
            };
            let (min_z, max_z) = if raw_min_z <= raw_max_z {
                (raw_min_z, raw_max_z)
            } else {
                (raw_max_z, raw_min_z)
            };
            let cx0 = ((min_x - ACCEL_MIN_MM).div_euclid(ACCEL_CELL_MM))
                .clamp(0, (ACCEL_DIM - 1) as i32) as usize;
            let cx1 = ((max_x - ACCEL_MIN_MM).div_euclid(ACCEL_CELL_MM))
                .clamp(0, (ACCEL_DIM - 1) as i32) as usize;
            let cz0 = ((min_z - ACCEL_MIN_MM).div_euclid(ACCEL_CELL_MM))
                .clamp(0, (ACCEL_DIM - 1) as i32) as usize;
            let cz1 = ((max_z - ACCEL_MIN_MM).div_euclid(ACCEL_CELL_MM))
                .clamp(0, (ACCEL_DIM - 1) as i32) as usize;
            let id_u16 = idx as u16;
            for cz in cz0..=cz1 {
                let row = cz * ACCEL_DIM;
                for cx in cx0..=cx1 {
                    buckets[row + cx].push(id_u16);
                }
            }
        }
        let total: usize = buckets.iter().map(Vec::len).sum();
        let mut ranges = Vec::with_capacity(ACCEL_CELLS);
        let mut indices = Vec::with_capacity(total);
        for b in buckets {
            let off = indices.len() as u32;
            let len = b.len() as u16;
            indices.extend_from_slice(&b);
            ranges.push((off, len));
        }
        Self { ranges, indices }
    }

    #[inline]
    fn cell_idx(x_mm: i32, z_mm: i32) -> Option<usize> {
        let rx = x_mm - ACCEL_MIN_MM;
        let rz = z_mm - ACCEL_MIN_MM;
        if rx < 0 || rz < 0 {
            return None;
        }
        let cx = (rx / ACCEL_CELL_MM) as usize;
        let cz = (rz / ACCEL_CELL_MM) as usize;
        if cx >= ACCEL_DIM || cz >= ACCEL_DIM {
            return None;
        }
        Some(cz * ACCEL_DIM + cx)
    }

    #[inline]
    fn slice_at(&self, cell: usize) -> &[u16] {
        let (off, len) = self.ranges[cell];
        let start = off as usize;
        &self.indices[start..(start + usize::from(len))]
    }
}

#[inline]
fn push_circle_out_of_aabb_exact(
    cx: &mut i32,
    cz: &mut i32,
    r: i32,
    min_x: i32,
    max_x: i32,
    min_z: i32,
    max_z: i32,
) {
    let qx = (*cx).clamp(min_x, max_x);
    let qz = (*cz).clamp(min_z, max_z);
    let dx = *cx - qx;
    let dz = *cz - qz;
    let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
    let r2 = i64::from(r) * i64::from(r);
    if d2 >= r2 {
        return;
    }
    if d2 > 0 {
        let d = isqrt_u64(d2 as u64) as i32;
        let push = r - d;
        *cx += (dx * push) / d;
        *cz += (dz * push) / d;
    } else {
        let dl = (*cx - min_x).abs();
        let dr = (max_x - *cx).abs();
        let dt = (*cz - min_z).abs();
        let db = (max_z - *cz).abs();
        let m = dl.min(dr).min(dt).min(db);
        if m == dl {
            *cx = min_x - r;
        } else if m == dr {
            *cx = max_x + r;
        } else if m == dt {
            *cz = min_z - r;
        } else {
            *cz = max_z + r;
        }
    }
}

#[derive(Clone, Debug)]
struct SceneCollisionAccel {
    enabled: bool,
    aegis_all_in_grid: bool,
    aegis_walls: CsrGridU16,
    floor0_walls: CsrGridU16,
    floor0_props: CsrGridU16,
    watchtowers: CsrGridU16,
    farmhouses: CsrGridU16,
    creeks: CsrGridU16,
    buildings: CsrGridU16,
    ramps: CsrGridU16,
    platforms: CsrGridU16,
}

impl SceneCollisionAccel {
    fn build(
        scene: &SettlementScene,
        aegis_wall_boxes: &[crate::aegis_crowd::SolidBox2dMm],
    ) -> Self {
        let has_hub_macro_interiors = scene.macro_interiors.iter().any(|m| {
            m.footprint_min_x_mm <= 300_000
                && m.footprint_max_x_mm >= -300_000
                && m.footprint_min_z_mm <= 300_000
                && m.footprint_max_z_mm >= -300_000
        });
        let fits_u16 = scene.walls.len() < u16::MAX as usize
            && scene.props.len() < u16::MAX as usize
            && aegis_wall_boxes.len() < u16::MAX as usize
            && scene.watchtowers.len() < u16::MAX as usize
            && scene.rural_farmhouses.len() < u16::MAX as usize
            && scene.woodland_creeks.len() < u16::MAX as usize
            && scene.buildings.len() < u16::MAX as usize
            && scene.terrain_ramps.len() < u16::MAX as usize
            && scene.terrain_platforms.len() < u16::MAX as usize;
        let max_lim = -ACCEL_MIN_MM - 1_600;
        let aegis_all_in_grid = fits_u16
            && aegis_wall_boxes.iter().all(|w| {
                w.min_x_mm >= -max_lim
                    && w.max_x_mm <= max_lim
                    && w.min_z_mm >= -max_lim
                    && w.max_z_mm <= max_lim
            });
        let aegis_walls = CsrGridU16::build(aegis_wall_boxes.len(), |i| {
            let w = aegis_wall_boxes[i];
            Some((
                w.min_x_mm - 1_500,
                w.max_x_mm + 1_500,
                w.min_z_mm - 1_500,
                w.max_z_mm + 1_500,
            ))
        });
        let floor0_walls = CsrGridU16::build(scene.walls.len(), |i| {
            let w = &scene.walls[i];
            (w.floor_level == 0).then_some((
                w.min_x - ACCEL_PAD_MM,
                w.max_x + ACCEL_PAD_MM,
                w.min_z - ACCEL_PAD_MM,
                w.max_z + ACCEL_PAD_MM,
            ))
        });
        let floor0_props = CsrGridU16::build(scene.props.len(), |i| {
            let p = &scene.props[i];
            if !p.kind.is_solid() || p.floor_level != 0 {
                return None;
            }
            let market_owned = p.building_id.is_none()
                && (-16_000..=26_000).contains(&p.x_mm)
                && (1_000..=11_800).contains(&p.z_mm)
                && p.y_mm < 400;
            if market_owned {
                return None;
            }
            if p.kind == PropKind::DoorLeaf {
                let hw = p.width_mm / 2 + ACCEL_PAD_MM;
                let hd = p.depth_mm / 2 + 120 + ACCEL_PAD_MM;
                Some((p.x_mm - hw, p.x_mm + hw, p.z_mm - hd, p.z_mm + hd))
            } else if p.y_mm <= 400 {
                let r = p.kind.radius_mm() + ACCEL_PAD_MM;
                Some((p.x_mm - r, p.x_mm + r, p.z_mm - r, p.z_mm + r))
            } else {
                None
            }
        });
        let watchtowers = CsrGridU16::build(scene.watchtowers.len(), |i| {
            let wt = &scene.watchtowers[i];
            let s = wt.half_span_mm + ACCEL_PAD_MM;
            Some((wt.x_mm - s, wt.x_mm + s, wt.z_mm - s, wt.z_mm + s))
        });
        let farmhouses = CsrGridU16::build(scene.rural_farmhouses.len(), |i| {
            let fh = &scene.rural_farmhouses[i];
            let hw = fh.width_mm / 2 + ACCEL_PAD_MM;
            let hd = fh.depth_mm / 2 + ACCEL_PAD_MM;
            Some((fh.x_mm - hw, fh.x_mm + hw, fh.z_mm - hd, fh.z_mm + hd))
        });
        let creeks = CsrGridU16::build(scene.woodland_creeks.len(), |i| {
            let ck = &scene.woodland_creeks[i];
            Some((
                ck.min_x - ACCEL_PAD_MM,
                ck.max_x + ACCEL_PAD_MM,
                ck.min_z - ACCEL_PAD_MM,
                ck.max_z + ACCEL_PAD_MM,
            ))
        });
        let buildings = CsrGridU16::build(scene.buildings.len(), |i| {
            let b = &scene.buildings[i];
            (!b.is_background_shell).then_some((
                b.min_x - (ACCEL_PAD_MM + 400),
                b.max_x + (ACCEL_PAD_MM + 400),
                b.min_z - (ACCEL_PAD_MM + 400),
                b.max_z + (ACCEL_PAD_MM + 1_000),
            ))
        });
        let ramps = CsrGridU16::build(scene.terrain_ramps.len(), |i| {
            let r = &scene.terrain_ramps[i];
            Some((
                r.min_x - ACCEL_PAD_MM,
                r.max_x + ACCEL_PAD_MM,
                r.min_z - ACCEL_PAD_MM,
                r.max_z + ACCEL_PAD_MM,
            ))
        });
        let platforms = CsrGridU16::build(scene.terrain_platforms.len(), |i| {
            let p = &scene.terrain_platforms[i];
            Some((
                p.min_x - ACCEL_PAD_MM,
                p.max_x + ACCEL_PAD_MM,
                p.min_z - ACCEL_PAD_MM,
                p.max_z + ACCEL_PAD_MM,
            ))
        });
        Self {
            enabled: fits_u16 && !has_hub_macro_interiors,
            aegis_all_in_grid,
            aegis_walls,
            floor0_walls,
            floor0_props,
            watchtowers,
            farmhouses,
            creeks,
            buildings,
            ramps,
            platforms,
        }
    }

    #[inline]
    fn query_aegis_walls(
        &self,
        ax: i32,
        az: i32,
        walls: &[crate::aegis_crowd::SolidBox2dMm],
        out: &mut [crate::aegis_crowd::SolidBox2dMm; crate::aegis_crowd::RESERVED_WALL_SLOTS],
    ) -> usize {
        if !self.aegis_all_in_grid {
            let mut n = 0usize;
            for w in walls {
                if n >= out.len() {
                    break;
                }
                if ax >= w.min_x_mm - 1_500
                    && ax <= w.max_x_mm + 1_500
                    && az >= w.min_z_mm - 1_500
                    && az <= w.max_z_mm + 1_500
                {
                    out[n] = *w;
                    n += 1;
                }
            }
            return n;
        }
        let Some(cell) = CsrGridU16::cell_idx(ax, az) else {
            return 0;
        };
        let mut n = 0usize;
        for &wi in self.aegis_walls.slice_at(cell) {
            if n >= out.len() {
                break;
            }
            let w = walls[usize::from(wi)];
            if ax >= w.min_x_mm - 1_500
                && ax <= w.max_x_mm + 1_500
                && az >= w.min_z_mm - 1_500
                && az <= w.max_z_mm + 1_500
            {
                out[n] = w;
                n += 1;
            }
        }
        n
    }

    fn step_tier0_character_body(
        &self,
        body: &mut crate::character_kernel::CharacterBody,
        intent: crate::character_kernel::CharacterMoveIntent,
        scene: &SettlementScene,
        prev_xz: (i32, i32),
    ) -> crate::character_kernel::CharacterStepOutcome {
        let start_x = body.x_mm;
        let start_z = body.z_mm;
        let in_market_margin =
            (-19_000..=30_000).contains(&start_x) && (-1_000..=14_200).contains(&start_z);
        if !self.enabled
            || body.floor_level != 0
            || body.active_building.is_some()
            || !intent.position_pre_integrated
            || intent.enforce_building_exclusion
            || intent.target_yaw_u16.is_some()
            || body.radius_mm > 420
            || start_x.abs() > 246_000
            || start_z.abs() > 246_000
            || in_market_margin
        {
            return crate::character_kernel::step_character_body(body, intent, scene, prev_xz);
        }
        let Some(cell) = CsrGridU16::cell_idx(start_x, start_z) else {
            return crate::character_kernel::step_character_body(body, intent, scene, prev_xz);
        };

        let r = body.radius_mm;
        let prev_elev = body.elevation_mm;
        let intended_xz = (start_x, start_z);
        let mut x = start_x;
        let mut z = start_z;

        // 1. Canal & lotus pond checks (fast range-guarded; mirrors `settlement.rs:5175` &
        //    `character_kernel.rs:444` `p.max_z - r` predicate bit-for-bit!).
        let near_canal = z > scene.canal_min_z - r - 600 && z < scene.canal_max_z + r + 600;
        let mut intended_in_qinghe_water = false;
        if near_canal {
            let on_bridge = scene
                .bridges
                .iter()
                .any(|b| x >= b.min_x + r && x <= b.max_x - r);
            let on_pier = scene.piers.iter().any(|p| {
                x >= p.min_x + r && x <= p.max_x - r && z >= p.min_z - r && z <= p.max_z - r
            });
            if !on_bridge && !on_pier && x.abs() <= SettlementScene::CANAL_HALF_LENGTH_MM {
                let water_top = scene.canal_min_z - r;
                let water_bot = scene.canal_max_z + r;
                if z > water_top && z < water_bot {
                    intended_in_qinghe_water = intent.enforce_water_guard;
                    if (z - water_top) <= (water_bot - z) {
                        z = water_top;
                    } else {
                        z = water_bot;
                    }
                    if (z - start_z).abs() > 900 {
                        return crate::character_kernel::step_character_body(
                            body, intent, scene, prev_xz,
                        );
                    }
                }
            }
        }

        if x >= scene.pond.min_x - r - 600
            && x <= scene.pond.max_x + r + 600
            && z >= scene.pond.min_z - r - 600
            && z <= scene.pond.max_z + r + 600
        {
            let on_causeway = x >= 18_100 + r && x <= 20_900 - r;
            let gdx = i64::from(x - 19_500);
            let gdz = i64::from(z - 34_000);
            let on_gazebo = gdx * gdx + gdz * gdz <= 3_150 * 3_150;
            if !on_causeway && !on_gazebo {
                push_circle_out_of_aabb_exact(
                    &mut x,
                    &mut z,
                    r,
                    scene.pond.min_x,
                    scene.pond.max_x,
                    scene.pond.min_z,
                    scene.pond.max_z,
                );
                if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                    return crate::character_kernel::step_character_body(
                        body, intent, scene, prev_xz,
                    );
                }
            }
        }

        // 2. Cell-indexed watchtowers, farmhouses, woodland creeks, floor-0 walls, and floor-0 props.
        //    Every pass checks immediate `<= 900 mm` excursion (`900 + 420 = 1_320 << 1_600` pad) so
        //    even transient push-out-then-push-back sequences can NEVER miss a neighbor-cell collider!
        for &wi in self.watchtowers.slice_at(cell) {
            let wt = &scene.watchtowers[usize::from(wi)];
            push_circle_out_of_aabb_exact(
                &mut x,
                &mut z,
                r,
                wt.x_mm - wt.half_span_mm,
                wt.x_mm + wt.half_span_mm,
                wt.z_mm - wt.half_span_mm,
                wt.z_mm + wt.half_span_mm,
            );
            if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                return crate::character_kernel::step_character_body(body, intent, scene, prev_xz);
            }
        }
        for &fi in self.farmhouses.slice_at(cell) {
            let fh = &scene.rural_farmhouses[usize::from(fi)];
            let hw = fh.width_mm / 2;
            let hd = fh.depth_mm / 2;
            push_circle_out_of_aabb_exact(
                &mut x,
                &mut z,
                r,
                fh.x_mm - hw,
                fh.x_mm + hw,
                fh.z_mm - hd,
                fh.z_mm + hd,
            );
            if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                return crate::character_kernel::step_character_body(body, intent, scene, prev_xz);
            }
        }
        for &ci in self.creeks.slice_at(cell) {
            let ck = &scene.woodland_creeks[usize::from(ci)];
            let on_creek_bridge = x >= ck.bridge_min_x + r && x <= ck.bridge_max_x - r;
            if !on_creek_bridge && x >= ck.min_x && x <= ck.max_x {
                push_circle_out_of_aabb_exact(
                    &mut x, &mut z, r, ck.min_x, ck.max_x, ck.min_z, ck.max_z,
                );
                if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                    return crate::character_kernel::step_character_body(
                        body, intent, scene, prev_xz,
                    );
                }
            }
        }
        for &wi in self.floor0_walls.slice_at(cell) {
            let w = &scene.walls[usize::from(wi)];
            push_circle_out_of_aabb_exact(&mut x, &mut z, r, w.min_x, w.max_x, w.min_z, w.max_z);
            if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                return crate::character_kernel::step_character_body(body, intent, scene, prev_xz);
            }
        }

        let mut bumped_door = None;
        for &pi in self.floor0_props.slice_at(cell) {
            let idx = usize::from(pi);
            let p = &scene.props[idx];
            if p.is_destroyed {
                continue;
            }
            if p.kind == PropKind::DoorLeaf {
                let hw = p.width_mm / 2;
                let hd = p.depth_mm / 2 + 120;
                if x + r > p.x_mm - hw
                    && x - r < p.x_mm + hw
                    && z + r > p.z_mm - hd
                    && z - r < p.z_mm + hd
                {
                    bumped_door = Some(idx);
                    if !intent.allow_smooth_door {
                        push_circle_out_of_aabb_exact(
                            &mut x,
                            &mut z,
                            r,
                            p.x_mm - hw,
                            p.x_mm + hw,
                            p.z_mm - p.depth_mm / 2,
                            p.z_mm + p.depth_mm / 2,
                        );
                        if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                            return crate::character_kernel::step_character_body(
                                body, intent, scene, prev_xz,
                            );
                        }
                    }
                }
                continue;
            }
            let pr = p.kind.radius_mm();
            let dx = x - p.x_mm;
            let dz = z - p.z_mm;
            let min_d = r + pr;
            let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
            let min_d2 = i64::from(min_d) * i64::from(min_d);
            if d2 < min_d2 {
                let d = isqrt_u64(d2 as u64) as i32;
                let push = min_d - d;
                if d > 0 {
                    x += (dx * push) / d;
                    z += (dz * push) / d;
                } else {
                    x += push;
                }
                if (x - start_x).abs() > 900 || (z - start_z).abs() > 900 {
                    return crate::character_kernel::step_character_body(
                        body, intent, scene, prev_xz,
                    );
                }
            }
        }

        // Defensive safety guard: if any extreme push exceeded our padded cell envelope or entered
        // the market recovery band, fall back to full `step_character_body` from `(start_x, start_z)`!
        if x.abs() > 248_000
            || z.abs() > 248_000
            || ((-18_500..=29_500).contains(&x) && (-600..=13_800).contains(&z))
        {
            return crate::character_kernel::step_character_body(body, intent, scene, prev_xz);
        }
        let Some(cell_post) = CsrGridU16::cell_idx(x, z) else {
            return crate::character_kernel::step_character_body(body, intent, scene, prev_xz);
        };

        body.x_mm = x;
        body.z_mm = z;
        let water_blocked = intended_in_qinghe_water && (x, z) != intended_xz;

        // 3. Exact hub `terrain_height_at` using post-collision cell-indexed ramps & platforms.
        let mut best_y = if let Some(gy) = scene.geo_field.sample_height_mm(x, z) {
            gy
        } else if (-7_000..=-1_800).contains(&x) && (11_250..=20_150).contains(&z) {
            let dy = i64::from(z - 15_700).abs().min(4_450);
            let span = 4_450i64;
            let num = (span * span - dy * dy) * 1_560;
            115 + (num / (span * span)) as i32
        } else {
            scene.creek_bridge_height_mm(x, z).unwrap_or_default()
        };
        let mut terrain_label: Option<&'static str> = None;
        for &ri in self.ramps.slice_at(cell_post) {
            let rm = &scene.terrain_ramps[usize::from(ri)];
            if x >= rm.min_x && x <= rm.max_x && z >= rm.min_z && z <= rm.max_z {
                let sx = (rm.max_x - rm.min_x).max(1);
                let sz = (rm.max_z - rm.min_z).max(1);
                let t_bps: i64 = match rm.ascend_axis {
                    0 => i64::from(x - rm.min_x) * 10_000 / i64::from(sx),
                    1 => i64::from(rm.max_x - x) * 10_000 / i64::from(sx),
                    2 => i64::from(z - rm.min_z) * 10_000 / i64::from(sz),
                    _ => i64::from(rm.max_z - z) * 10_000 / i64::from(sz),
                }
                .clamp(0, 10_000);
                let y = rm.base_y_mm
                    + ((i64::from(rm.top_y_mm - rm.base_y_mm) * t_bps) / 10_000) as i32;
                if y <= prev_elev + 1_100 && y >= best_y {
                    best_y = y;
                    terrain_label = Some("青石登仙台阶");
                }
            }
        }
        for &pi in self.platforms.slice_at(cell_post) {
            let pl = &scene.terrain_platforms[usize::from(pi)];
            if x >= pl.min_x
                && x <= pl.max_x
                && z >= pl.min_z
                && z <= pl.max_z
                && pl.top_y_mm <= prev_elev + 950
                && pl.top_y_mm >= best_y
            {
                best_y = pl.top_y_mm;
                terrain_label = Some(pl.name_zh);
            }
        }

        // 4. Exact post-collision cell-indexed `building_containing` + stair/storey resolution.
        let cur_b = self.buildings.slice_at(cell_post).iter().find_map(|&bi| {
            let b = &scene.buildings[usize::from(bi)];
            b.contains_cutaway(x, z).then_some(b.id)
        });
        body.active_building = cur_b;
        let mut on_stair = false;
        let mut stair_floor_changed = false;
        if let Some(bid) = cur_b {
            let (new_floor, stair_elev_mm, st_flag) =
                scene.sample_stair_and_elevation(Some(bid), x, z, 0);
            on_stair = st_flag;
            stair_floor_changed = new_floor != 0;
            body.floor_level = new_floor;
            body.elevation_mm = if new_floor > 0 || st_flag {
                stair_elev_mm
            } else {
                scene.building_base_y_mm(bid).max(best_y)
            };
        } else {
            body.floor_level = 0;
            body.elevation_mm = best_y;
        }
        body.is_indoors = cur_b.is_some();

        let (actual_ds_mm, eff_speed_mm_s, wall_blocked) = body.apply_post_collision_gait(
            prev_xz,
            intended_xz,
            intent.stride_phase_per_mm,
            intent.stride_phase_max_inc,
            intent.run_speed_threshold_mm_s,
            intent.update_locomotion_gait,
        );
        crate::character_kernel::CharacterStepOutcome {
            bumped_door,
            water_blocked,
            wall_blocked,
            on_stair,
            stair_floor_changed,
            actual_ds_mm,
            eff_speed_mm_s,
            terrain_label,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn pier_pair() -> SimWorld {
        use jianghu_world::linan;
        let mut w = SimWorld::new(42, 1200, 96, &ContentRegistry::default());
        w.travel_to_region(WorldRegionId::LinanWestLake);
        w.life_sim.regional_citizens.clear();
        let (x, z) = (linan::PIER_X, linan::RETURN_Z);
        (w.player.x_mm, w.player.z_mm) = (x, z);
        let [lin, b, c] = &mut w.companion_squad.members;
        b.recruited = false;
        c.recruited = false;
        lin.recruited = true;
        lin.x_mm = x + 745;
        lin.z_mm = z - 348;
        lin.vx_mm = 0;
        lin.vz_mm = 0;
        w
    }

    #[test]
    fn linan_sprinting_back_from_the_quay_cannot_cut_through_lin() {
        // Approach from the west, as in the return from the first sailing.
        let mut w = pier_pair();
        let (x, z) = (w.player.x_mm, w.player.z_mm);
        for (recruited, advance) in [(true, 0), (false, 113)] {
            w.companion_squad.members[0].recruited = recruited;
            w.player.x_mm = x + 113;
            w.player.vel_x_mm = 6_800;
            w.constrain_lake_motion(x, z);
            assert_eq!((w.player.x_mm, w.player.z_mm), (x + advance, z));
            assert_eq!(w.player.vel_x_mm, if recruited { 0 } else { 6800 });
        }
    }

    #[test]
    fn linan_companion_in_the_boarding_lane_steps_aside_for_both_passes() {
        use jianghu_world::linan;
        let mut w = pier_pair();
        let (x, z) = (w.player.x_mm, w.player.z_mm);
        let mut last = (x, z - 910);
        (
            w.companion_squad.members[0].x_mm,
            w.companion_squad.members[0].z_mm,
        ) = last;
        let mut sailed = false;
        for t in 0..1800 {
            let board = w.festivals.boat_ride.boarded_boat_idx.is_some();
            w.step(PlayerIntent {
                interact_pressed: t == 0 || board && !sailed,
                ..Default::default()
            });
            sailed |= board;
            let m = &w.companion_squad.members[0];
            let p = &w.player;
            assert!(linan::walkable(m.x_mm, m.z_mm, linan::BODY));
            assert!(
                (m.x_mm - last.0).pow(2) + (m.z_mm - last.1).pow(2) <= 70 * 70,
                "tick {t}"
            );
            assert!(
                i64::from(m.x_mm - p.x_mm).pow(2) + i64::from(m.z_mm - p.z_mm).pow(2) >= 765 * 765,
                "boarding tick {t} {:?} {:?}",
                (m.x_mm, m.z_mm),
                (p.x_mm, p.z_mm)
            );
            last = (m.x_mm, m.z_mm);
            if !w.festivals.west_pier.engaged() {
                break;
            }
        }
        assert!(sailed && w.festivals.boat_ride.rides_completed == 1);
        assert_eq!((w.player.x_mm, w.player.z_mm), (x, z));
    }

    #[test]
    fn linan_room_to_pass_from_eight_directions_at_walk_and_run_speeds() {
        use jianghu_world::{linan, people_clear};
        // Level, open pavement. The first few steps may have to wait for
        // the shoulder. Keeping movement held must eventually get through.
        for (dx, dz) in [
            (0, 1),
            (0, -1),
            (1, 0),
            (-1, 0),
            (1, 1),
            (-1, 1),
            (1, -1),
            (-1, -1),
        ] {
            for (input, spacing, dash) in
                [(320, 824, false), (1000, 1550, false), (1000, 840, true)]
            {
                let mut w = pier_pair();
                let (x, z) = (w.player.x_mm, w.player.z_mm);
                let gap = if dx * dz == 0 {
                    spacing
                } else {
                    spacing * 707 / 1000
                };
                let mut other = (x + dx * gap, z + dz * gap);
                let mut actor = (x, z);
                let m = &mut w.companion_squad.members[0];
                (m.x_mm, m.z_mm) = other;
                let mut passed = false;
                for t in 0..135 {
                    w.step(PlayerIntent {
                        move_x: (dx * input) as i16,
                        move_z: (dz * input) as i16,
                        dash_pressed: dash && t == 1,
                        ..Default::default()
                    });
                    let m = &w.companion_squad.members[0];
                    let q = (m.x_mm, m.z_mm);
                    let p = (w.player.x_mm, w.player.z_mm);
                    assert!(
                        people_clear(actor, p, other, q, 765),
                        "dir {dx},{dz} {input} at {t}: {actor:?} → {p:?}, {other:?} → {q:?}"
                    );
                    assert!(
                        linan::walkable(q.0, q.1, linan::BODY) && linan::walkable(p.0, p.1, 400)
                    );
                    assert!((q.0 - other.0).pow(2) + (q.1 - other.1).pow(2) <= 71 * 71);
                    actor = p;
                    other = q;
                    if (p.0 - x) * dx + (p.1 - z) * dz >= 2280 {
                        passed = true;
                        break;
                    }
                }
                assert!(
                    passed,
                    "blocked from {dx},{dz} input {input} dash {dash}: {actor:?} {other:?}"
                );
            }
        }
    }

    #[test]
    fn linan_board_from_both_edges_and_cancel_among_three_companions() {
        use jianghu_world::{linan, people_clear};
        for side in [-1, 1] {
            let mut w = pier_pair();
            let (x, z) = (linan::PIER_X, linan::RETURN_Z);
            let mut p = (x + side * 1160, z);
            (w.player.x_mm, w.player.z_mm) = p;
            let mut prior = [
                (x + side * 200, z),
                (x, z - 1250),
                (x - side * 1070, z - 3000),
            ];
            for (m, q) in w.companion_squad.members.iter_mut().zip(prior) {
                m.recruited = true;
                (m.x_mm, m.z_mm) = q;
                (m.vx_mm, m.vz_mm) = (0, 0);
            }
            let mut reached = false;
            for tick in 0..420 {
                w.step(PlayerIntent {
                    interact_pressed: tick == 0 || tick == 148,
                    ..Default::default()
                });
                let q = (w.player.x_mm, w.player.z_mm);
                let group = w
                    .companion_squad
                    .members
                    .each_ref()
                    .map(|m| (m.x_mm, m.z_mm));
                for (i, &pos) in group.iter().enumerate() {
                    assert!(
                        people_clear(p, q, prior[i], pos, 765),
                        "tick {tick} {i} {p:?} {pos:?}"
                    );
                    assert!(linan::walkable(pos.0, pos.1, linan::BODY));
                    for j in 0..i {
                        assert!(people_clear(prior[i], pos, prior[j], group[j], 730));
                    }
                }
                reached |= q.1 < z - 2400;
                p = q;
                prior = group;
                if !w.festivals.west_pier.engaged() {
                    break;
                }
            }
            assert!(reached && !w.festivals.west_pier.engaged());
            assert_eq!(p, (x, z));
            assert_eq!(w.festivals.boat_ride.rides_completed, 0);
        }
    }

    #[test]
    fn linan_court_remains_accessible_and_the_entire_arena_is_dry() {
        use jianghu_world::linan;
        let mut sim = SimWorld::new(42, 1200, 96, &ContentRegistry::default());
        let kind = crate::WuxiaLegendBossId::MurongQinglian;
        let (x0, x1, z0, z1) = kind.arena_bounds_mm();
        for x in (x0..=x1).step_by(500) {
            for z in (z0..=z1).step_by(500) {
                assert_eq!(linan::support(x, z).unwrap().surface, linan::Surface::Bank);
            }
        }
        sim.step(PlayerIntent {
            start_legend_duel: Some(kind as u8),
            ..Default::default()
        });
        assert_eq!(sim.squads_lairs.active_lair, Some(kind as u8));
        assert_eq!(sim.active_region, WorldRegionId::LinanWestLake);
        assert!(linan::walkable(sim.player.x_mm, sim.player.z_mm, 400));
    }

    #[test]
    fn linan_player_walks_both_ways_and_rides_a_different_support() {
        use jianghu_world::linan;
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        for seed in [42, 1082, 9217] {
            let mut w = SimWorld::new(seed, 1_200, 96, &content);
            w.step(PlayerIntent {
                travel_region: Some(WorldRegionId::LinanWestLake as u8),
                ..Default::default()
            });
            assert_eq!(w.player.elevation_mm, linan::CAUSEWAY.top);
            for dir in [-1, 1] {
                let mut crown = 0;
                let mut reached = false;
                for _ in 0..720 {
                    w.step(PlayerIntent {
                        move_z: dir * 1000,
                        ..Default::default()
                    });
                    let p = &w.player;
                    let floor = linan::support(p.x_mm, p.z_mm).expect("walking on water");
                    assert_eq!(floor.y_mm, p.elevation_mm, "{seed} at {}", p.z_mm);
                    crown = crown.max(p.elevation_mm);
                    if (dir < 0 && p.z_mm < linan::ARCH_NORTH - 1_300)
                        || (dir > 0 && p.z_mm > linan::ARCH_SOUTH + 2_800)
                    {
                        reached = true;
                        break;
                    }
                }
                assert!(
                    reached && crown > 3_210,
                    "seed={seed}, x={}, z={}, crown={crown}",
                    w.player.x_mm,
                    w.player.z_mm
                );
            }
            for t in 0..80 {
                w.step(PlayerIntent {
                    move_x: 1000,
                    dash_pressed: t == 5,
                    ..Default::default()
                });
            }
            for t in 0..90 {
                w.step(PlayerIntent {
                    move_z: -1000,
                    dash_pressed: t == 3,
                    ..Default::default()
                });
                assert!(linan::walkable(w.player.x_mm, w.player.z_mm, 400));
            }
            w.step(PlayerIntent {
                festival_action: Some(1),
                ..Default::default()
            });
            assert!(w.festivals.boat_ride.boarded_boat_idx.is_none());
            w.travel_to_region(WorldRegionId::LinanWestLake);
            for _ in 0..124 {
                w.step(PlayerIntent {
                    move_x: -1000,
                    ..Default::default()
                });
            }
            assert!(w.nearby_interact_prompt().unwrap().1.contains("登船"));
            let mut board_steps = 0;
            let mut last = (w.player.x_mm, w.player.z_mm);
            let mut requested = false;
            for t in 0..1800 {
                let sailing = w.festivals.boat_ride.boarded_boat_idx.is_some();
                let request = sailing && board_steps >= 130 && !requested;
                requested |= request;
                w.step(PlayerIntent {
                    interact_pressed: t == 0 || request,
                    move_x: 1000,
                    dash_pressed: t == 25,
                    jump_pressed: t == 38,
                    ..Default::default()
                });
                let p = &w.player;
                assert!(
                    (p.x_mm - last.0).pow(2) + (p.z_mm - last.1).pow(2) <= 60 * 60,
                    "jump at {t}"
                );
                for r in w
                    .life_sim
                    .regional_citizens
                    .iter()
                    .filter(|r| r.region == WorldRegionId::LinanWestLake)
                {
                    let d = i64::from(p.x_mm - r.x_mm).pow(2) + i64::from(p.z_mm - r.z_mm).pow(2);
                    assert!(
                        d >= 765 * 765,
                        "{seed} {t} interpenetration with {} at {last:?}",
                        r.id
                    );
                }
                last = (p.x_mm, p.z_mm);
                if w.festivals.boat_ride.boarded_boat_idx.is_some() {
                    let expected =
                        crate::festivals::eval_lantern_boat_deck_mm(&w.festivals.lantern_boats[0]);
                    assert_eq!((p.x_mm, p.elevation_mm, p.z_mm), expected);
                    assert_eq!((p.vel_x_mm, p.vel_z_mm), (0, 0));
                    board_steps += 1;
                } else {
                    assert_eq!(p.elevation_mm, linan::passage_y(p.z_mm));
                }
                if !w.festivals.west_pier.engaged() {
                    break;
                }
            }
            assert_eq!(board_steps, linan::PASSAGE_TICKS);
            assert!(requested);
            assert!(w.festivals.boat_ride.boarded_boat_idx.is_none());
            assert_eq!(w.festivals.boat_ride.rides_completed, 1);
            assert_eq!(last, (linan::PIER_X, linan::RETURN_Z));
            assert_eq!(w.player.elevation_mm, linan::CAUSEWAY.top);
            w.travel_to_region(WorldRegionId::QingheTown);
            w.step(PlayerIntent {
                festival_action: Some(1),
                ..Default::default()
            });
            assert_eq!(w.active_region, WorldRegionId::QingheTown);
            assert!(w.festivals.boat_ride.boarded_boat_idx.is_none());
        }
    }

    #[test]
    fn deterministic_100k_world_and_offering_combat_destroy_props() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(42, 100_000, 96, &content);
            assert_eq!(w.agents.len(), 100_000);
            // Walk close to wine jar stall and unleash charged 破风刀 (Page I · X)
            w.player.x_mm = 400;
            w.player.z_mm = 5_500;
            for t in 0..50 {
                let intent = PlayerIntent {
                    aim_x: 1_000,
                    aim_z: -450,
                    trigger_held: t < 40,
                    ..Default::default()
                };
                w.step(intent);
            }
            // Flip to Page II (RB), smash door and enter 清河酒楼 seamlessly
            w.player.x_mm = -4_400;
            w.player.z_mm = 1_100;
            for t in 0..24 {
                let intent = PlayerIntent {
                    move_z: -1_000,
                    aim_z: -1_000,
                    page_delta: i8::from(t == 0),
                    dash_pressed: t == 2,
                    ..Default::default()
                };
                w.step(intent);
            }
            assert!(
                w.player.is_indoors,
                "player should cross smashed door indoors"
            );
            assert_eq!(w.deck.active_page, 1);
            assert!(
                w.scene.destroyed_prop_count() >= 3,
                "expected destroyed outdoor jars + tavern doors"
            );
            let caught_up = w.agents.catch_up_county(1, w.tick + 7_200);
            assert!(caught_up > 0);
            (w.state_hash(), w.scene.destroyed_prop_count())
        };
        let (h1, d1) = run();
        let (h2, d2) = run();
        assert_eq!(
            h1, h2,
            "same seed + quantized intents must match bit-for-bit"
        );
        assert_eq!(d1, d2);
    }

    #[test]
    fn delay_cancel_fields_elemental_melt_and_ultimate_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(99, 2_000, 64, &content);
            // Pull first bandit directly in front of player to guarantee Fire dc -> Frost Melt reaction.
            let bandit_idx = (0..w.agents.tier0_count)
                .find(|&i| Faction::from_u8(w.agents.faction[i]) == Faction::BlackwindBandit)
                .expect("at least one Tier-0 bandit");
            w.player.x_mm = 0;
            w.player.z_mm = 5_600;
            w.agents.rel_x_mm[bandit_idx] = 2_600;
            w.agents.rel_z_mm[bandit_idx] = 5_600;
            w.agents.hp[bandit_idx] = 600;
            w.agents.ai_state[bandit_idx] = AI_IDLE;

            // Cast FireMeteor (Page II slot 0)
            w.step(PlayerIntent {
                aim_x: 1_000,
                select_page_and_slot: Some((1, 0)),
                trigger_held: true,
                ..Default::default()
            });
            w.step(PlayerIntent {
                aim_x: 1_000,
                select_page_and_slot: Some((1, 0)),
                trigger_held: false,
                ..Default::default()
            });
            assert!(
                !w.skill_fields.is_empty(),
                "FireMeteor should leave a lingering FlameCaldera field"
            );

            // Wait until inside the recovery delay-cancel (`dc`) window and snap into FrostFan (Page II slot 1)
            for _ in 0..14 {
                if w.player.in_dc_window() {
                    break;
                }
                w.step(PlayerIntent {
                    aim_x: 1_000,
                    select_page_and_slot: Some((1, 1)),
                    trigger_held: true,
                    ..Default::default()
                });
            }
            if !w.deck.charging {
                w.step(PlayerIntent {
                    aim_x: 1_000,
                    select_page_and_slot: Some((1, 1)),
                    trigger_held: true,
                    ..Default::default()
                });
            }
            w.step(PlayerIntent {
                aim_x: 1_000,
                select_page_and_slot: Some((1, 1)),
                trigger_held: false,
                ..Default::default()
            });
            assert!(w.player.last_dc_count >= 1, "expected delay-cancel hit");
            assert!(
                w.reactions_triggered_total >= 1,
                "expected Ice + Fire Melt reaction"
            );
            assert!(
                w.skill_fields.len() >= 2,
                "both FlameCaldera and FrostStorm should linger concurrently after dc"
            );

            // Wait for Melt hitstop frames to finish before tapping uniform/forge/fuse/ultimate.
            while w.hitstop_ticks > 0 {
                w.step(PlayerIntent::default());
            }
            w.grant_rage_bps(RAGE_MAX_BPS);
            w.step(PlayerIntent {
                aim_x: 1_000,
                select_page_and_slot: Some((0, 0)),
                cycle_uniform: true,
                cycle_meridian: true,
                reforge_slot: Some(0),
                fuse_jades: true,
                trigger_ultimate: true,
                ..Default::default()
            });
            assert_eq!(w.ultimates_cast_total, 1);
            assert_eq!(w.hero_build.fuse_count, 1);
            assert!(w.player.rage_bps < RAGE_MAX_BPS);
            w.step(PlayerIntent::default());
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn raid_zones_chest_loot_and_lossless_stash_equip_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(77, 2_000, 96, &content);
            assert_eq!(w.scene.raid_sites.len(), 3);
            assert!(w.scene.chests.len() >= 9);
            for site in &w.scene.raid_sites {
                for t in &w.scene.trees {
                    let inside = t.x_mm >= site.min_x
                        && t.x_mm <= site.max_x
                        && t.z_mm >= site.min_z
                        && t.z_mm <= site.max_z;
                    assert!(
                        !inside,
                        "tree at ({}, {}) intrudes on {}",
                        t.x_mm, t.z_mm, site.name_zh
                    );
                }
            }
            let (ch_idx, ch) = w
                .scene
                .chests
                .iter()
                .enumerate()
                .find(|(_, c)| c.min_stars >= 6)
                .map(|(i, c)| (i, (c.x_mm, c.z_mm, c.min_stars)))
                .expect("imperial 6-star raid chest present");
            w.player.x_mm = ch.0;
            w.player.z_mm = ch.1 + 1_200;

            // Imperial chest must start sealed while its palace guardian boss lives.
            assert!(w.is_chest_vault_sealed(ch_idx));
            let guardian = w
                .chest_guardian_boss(ch_idx)
                .expect("guardian boss seals imperial palace chest");
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert!(
                !w.chest_opened[ch_idx],
                "sealed chest must not open while boss lives"
            );

            // Defeating the guardian boss shatters the seal and unlocks the imperial chest.
            w.damage_agent(guardian, 9_999, 0, 0, 0, 0, 0, false, ElemAxis::Fire);
            assert!(
                !w.is_chest_vault_sealed(ch_idx),
                "boss death must shatter vault seal"
            );
            assert_eq!(w.raid_clears, 1);

            let coins_before = w.hero_build.copper_wen;
            let stash_before = w.hero_build.stash_gear.len();
            let jades_before = w.hero_build.spare_jades.len();
            let relics_before = w.hero_build.treasures.len();
            let hash_before = w.state_hash();

            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert!(w.chest_opened[ch_idx], "unsealed chest should open cleanly");
            assert!(w.hero_build.copper_wen > coins_before);
            assert_eq!(w.hero_build.stash_gear.len(), stash_before + 1);
            assert_eq!(w.hero_build.spare_jades.len(), jades_before + 2);
            assert_eq!(w.hero_build.treasures.len(), relics_before + 1);
            assert!(
                w.vfx_queue
                    .iter()
                    .any(|e| e.kind == SimVfxKind::ChestLootBurst),
                "opening chest must emit ChestLootBurst VFX"
            );
            assert_ne!(w.state_hash(), hash_before);

            // Second interact on the same opened chest must be a no-op.
            let coins_after_open = w.hero_build.copper_wen;
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert_eq!(w.hero_build.copper_wen, coins_after_open);
            assert_eq!(w.hero_build.stash_gear.len(), stash_before + 1);

            // Equip newly raided piece from stash and verify lossless 1-for-1 swap.
            let new_idx = w.hero_build.stash_gear.len() - 1;
            let raided = w.hero_build.stash_gear[new_idx].clone();
            assert!(raided.stars >= ch.2);
            let slot_idx = raided.slot as usize;
            let prev_equipped = w.hero_build.gear[slot_idx].clone();
            w.step(PlayerIntent {
                equip_stash_idx: Some(new_idx as u8),
                ..Default::default()
            });
            assert_eq!(w.hero_build.stash_gear.len(), stash_before + 1);
            assert_eq!(w.hero_build.gear[slot_idx].name_zh, raided.name_zh);
            assert_eq!(w.hero_build.gear[slot_idx].stars, raided.stars);
            assert_eq!(
                w.hero_build.stash_gear[new_idx].name_zh,
                prev_equipped.name_zh
            );

            // Resetting strongholds escalates raid_tier, respawns scaled boss, and re-seals vault.
            let base_boss_max = w.agents.max_hp[guardian];
            w.step(PlayerIntent {
                reset_raids: true,
                ..Default::default()
            });
            assert_eq!(w.raid_tier, 2);
            assert!(!w.chest_opened[ch_idx], "raid reset must re-arm chest");
            assert!(
                w.is_chest_vault_sealed(ch_idx),
                "respawned boss must re-seal vault"
            );
            assert!(w.agents.max_hp[guardian] > base_boss_max);
            assert_eq!(w.agents.hp[guardian], w.agents.max_hp[guardian]);
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn raid_boss_two_phase_telegraph_and_qi_deflect_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(55, 2_000, 160, &content);
            let boss_idx = w
                .agents
                .cold
                .iter()
                .find_map(|(&idx, c)| {
                    (c.is_boss
                        && (idx as usize) < w.agents.tier0_count
                        && w.agents.home_x_mm[idx as usize] > 46_000)
                        .then_some(idx as usize)
                })
                .expect("fortress raid boss must exist in Tier 0");
            w.player.x_mm = w.agents.rel_x_mm[boss_idx];
            w.player.z_mm = w.agents.rel_z_mm[boss_idx] + 3_200;
            w.agents.hp[boss_idx] = w.agents.max_hp[boss_idx] / 2 - 5; // Force Phase II enraged
            w.agents.attack_cd[boss_idx] = 0;

            w.step(PlayerIntent::default());
            assert_eq!(w.boss_telegraphs_fired, 1);
            assert_eq!(w.boss_telegraphs.len(), 1);
            assert!(w.boss_telegraphs[0].enraged);
            let snap = w
                .nearest_awake_boss(16_000)
                .expect("nearest awake boss snapshot visible");
            assert!(snap.enraged);
            assert!(snap.casting_zh.is_some());

            let remaining = w.boss_telegraphs[0]
                .windup_ticks
                .saturating_sub(w.boss_telegraphs[0].age_ticks);
            for _ in 0..remaining.saturating_sub(2) {
                w.step(PlayerIntent::default());
            }
            let hp_before = w.player.hp;
            // Tap Qi Guard inside the 16-tick perfect deflect window as the boss cleave detonates.
            for _ in 0..3 {
                w.step(PlayerIntent {
                    guard_held: true,
                    ..Default::default()
                });
            }
            assert_eq!(w.boss_telegraphs_deflected, 1);
            assert_eq!(w.player.hp, hp_before);
            assert!(w.agents.stun_ticks[boss_idx] > 40);
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn overworld_reset_and_invalid_inventory_indices_are_noops_before_loot_draws() {
        let new = || SimWorld::new(42, 512, 24, &ContentRegistry::default());
        let mut invalid = new();
        let mut idle = new();
        assert!(!invalid.reset_active_tomb_dungeon());
        invalid.step(PlayerIntent {
            reset_tomb_dungeon: true,
            reforge_slot: Some(u8::MAX),
            swap_inlay: Some((0, 0, u8::MAX)),
            ore_forge_slot: Some(u8::MAX),
            ..Default::default()
        });
        idle.step(PlayerIntent::default());
        assert!(!invalid.active_tomb.active_inside);
        assert_eq!(invalid.active_tomb.run_counts, idle.active_tomb.run_counts);
        assert_eq!(invalid.rng.all_states(), idle.rng.all_states());
        assert_eq!(invalid.export_save_snapshot(), idle.export_save_snapshot());
        assert_eq!(invalid.state_hash(), idle.state_hash());
    }

    #[test]
    fn held_only_drops_every_discrete_command_even_for_showcase_substeps() {
        let levels = PlayerIntent {
            move_x: 800,
            move_z: -250,
            aim_x: -75,
            aim_z: 1000,
            guard_held: true,
            trigger_held: true,
            ..Default::default()
        };
        let first = PlayerIntent {
            cycle_menpai: true,
            toggle_mount: true,
            reset_tomb_dungeon: true,
            swap_inlay: Some((0, 1, 2)),
            select_page_and_slot: Some((1, 2)),
            select_slot: Some(0),
            page_delta: 1,
            tomb_mirror_action: Some(10),
            companion_action: Some(11),
            culinary_action: Some(20),
            banquet_action: Some(20),
            bounty_action: Some(40),
            start_legend_duel: Some(0),
            convoy_action: Some((1, 1)),
            pin_horizon_landmark: Some(Some(WorldRegionId::WuchangYellowCrane)),
            toggle_horizon_pathfollow: true,
            ..levels
        };
        assert_eq!(first.held_only(), levels);
        assert_eq!(levels.held_only(), levels);
    }

    #[test]
    fn imported_raid_rewards_preserve_mythic_rarity_and_treasures_beyond_36() {
        let content = ContentRegistry::default();
        let mut source = SimWorld::new(42, 512, 24, &content);
        let first = source.hero_build.treasures[0].clone();
        source.hero_build.treasures.resize(36, first);
        for site in TombSiteId::ALL {
            assert!(source.enter_tomb_site(site));
            source.active_tomb.secret_luck_bps = 10_000;
            source.roll_tomb_boss_drops(0, 0);
            let i = source
                .active_tomb
                .loot_drops
                .iter()
                .position(|d| d.tier == 5)
                .unwrap();
            source.collect_tomb_loot_drop(i);
        }
        assert_eq!(
            source.hero_build.treasures.len(),
            36 + TombSiteId::ALL.len()
        );
        assert!(
            source
                .hero_build
                .stash_gear
                .iter()
                .any(|it| it.rarity == ItemRarity::Mythic && it.stars < 6)
        );
        let saved = source.export_save_snapshot();
        let slot = SaveSnapshot::from_json(&saved.to_json_pretty().unwrap()).unwrap();
        let mut restored = SimWorld::new(42, 512, 24, &content);
        restored.apply_save_snapshot(&slot).unwrap();
        assert_eq!(restored.hero_build, source.hero_build);
        assert_eq!(restored.export_save_snapshot(), saved);
    }

    #[test]
    fn invalid_character_imports_are_rejected_before_any_mutation() {
        let mut live = SimWorld::new(42, 512, 24, &ContentRegistry::default());
        let before = live.export_save_snapshot();
        let hash = live.state_hash();
        let log_len = live.log.len();
        let audio_len = live.audio_queue.len();
        for case in 0..7 {
            let mut snap = before.clone();
            snap.player_kills = 321;
            match case {
                0 => snap.world_seed += 1,
                1 => snap.format_version += 1,
                2 => snap.chest_opened.clear(),
                3 => snap.hero_build.gear[0] = snap.hero_build.gear[1].clone(),
                4 => snap.hero_build.manuals.clear(),
                5 => {
                    snap.hero_build.stash_gear =
                        vec![snap.hero_build.gear[0].clone(); jianghu_core::MAX_STASH_GEAR + 1]
                }
                _ => snap.raid_tier = 0,
            }
            assert!(live.apply_save_snapshot(&snap).is_err());
            assert_eq!(live.export_save_snapshot(), before);
            assert_eq!(live.state_hash(), hash);
            assert_eq!(live.log.len(), log_len);
            assert_eq!(live.audio_queue.len(), audio_len);
        }
    }

    #[test]
    fn subterranean_tomb_cutaway_curio_bonus_and_save_roundtrip_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let mut w = SimWorld::new(88, 2_000, 96, &content);

        // Verify playable cutaway subterranean tomb wing & 7th roof-culled 6-star chest exist.
        let tomb_id = {
            let tomb = w
                .scene
                .building_containing(-95_000, -59_500)
                .expect("subterranean cutaway tomb building must cover inner sanctum");
            assert!(!tomb.is_background_shell);
            assert_eq!(tomb.name_zh, "昭陵地宫 · 秘藏偏殿");
            tomb.id
        };
        let ch6 = &w.scene.chests[6];
        assert_eq!(ch6.label_zh, "地宫琉璃玉匣");
        assert_eq!(ch6.min_stars, 6);
        assert_eq!(
            w.scene
                .building_containing(ch6.x_mm, ch6.z_mm)
                .map(|b| b.id),
            Some(tomb_id)
        );

        // Walk into inner sanctum and open `地宫琉璃玉匣`; curio set bonus should advance to 4/6 `博古通今`.
        let hp_before = w.computed_stats.max_hp;
        w.player.x_mm = -96_200;
        w.player.z_mm = -59_500;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert!(w.player.is_indoors);
        assert_eq!(w.player.active_building, Some(tomb_id));
        assert!(w.chest_opened[6]);
        assert_eq!(w.hero_build.curio_set_bonus().unique_provenances, 4);
        assert_eq!(w.hero_build.curio_set_bonus().tier_name_zh, "博古通今");
        assert!(w.computed_stats.max_hp > hp_before);

        // Export JSON snapshot, round-trip through serde_json, apply to fresh world, verify exact parity.
        let snap = w.export_save_snapshot();
        let json = snap.to_json_pretty().expect("serialize sim save snapshot");
        let parsed = SaveSnapshot::from_json(&json).expect("deserialize sim save snapshot");
        let mut w2 = SimWorld::new(88, 2_000, 96, &content);
        w2.apply_save_snapshot(&parsed).expect("same world");
        assert_eq!(w2.hero_build, w.hero_build);
        assert_eq!(w2.computed_stats, w.computed_stats);
        assert_eq!(w2.chest_opened, w.chest_opened);
        assert_eq!(w2.raid_tier, w.raid_tier);
        assert_eq!(w2.raid_clears, w.raid_clears);
    }

    #[test]
    fn fortress_armory_powder_keg_chain_and_tomb_brazier_puzzle_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(111, 2_000, 96, &content);
            // 1. Verify cutaway Fortress Armory & 8th roof-culled chest `堡主密库兵匣`.
            let armory_id = {
                let b = w
                    .scene
                    .building_containing(92_000, -59_500)
                    .expect("fortress cutaway armory must cover inner war-room");
                assert!(!b.is_background_shell);
                assert_eq!(b.name_zh, "黑风堡 · 军械议事厅");
                b.id
            };
            assert_eq!(
                w.scene
                    .building_containing(w.scene.chests[7].x_mm, w.scene.chests[7].z_mm)
                    .map(|b| b.id),
                Some(armory_id)
            );

            // 2. Strike the first PowderKeg inside `军械库 · 火药棚` and step 25 ticks -> chain detonation!
            let keg_idx = w
                .scene
                .props
                .iter()
                .position(|p| p.kind == PropKind::PowderKeg && p.x_mm > 80_000)
                .expect("armory must contain PowderKeg chain");
            w.player.x_mm = 81_200;
            w.player.z_mm = -59_500;
            assert!(w.damage_prop(keg_idx, 99, 0, true));
            for _ in 0..25 {
                w.step(PlayerIntent::default());
            }
            assert!(
                w.keg_explosions_total >= 3,
                "expected cascading chain detonation of >= 3 kegs, got {}",
                w.keg_explosions_total
            );
            assert!(w.player.is_indoors);
            assert_eq!(w.player.active_building, Some(armory_id));

            // 3. Ignite all 4 subterranean ritual braziers (`玄宫火阵`) -> stun `石甲傀` & award mythic relic.
            let relics_before = w.hero_build.treasures.len();
            let tomb_boss = w
                .agents
                .cold
                .iter()
                .find_map(|(&idx, c)| {
                    (c.is_boss && w.agents.home_x_mm[idx as usize] < -80_000)
                        .then_some(idx as usize)
                })
                .expect("tomb wing stone sentinel boss present");
            let boss_hp_before = w.agents.hp[tomb_boss];
            for &(bx, bz) in &TOMB_RITUAL_BRAZIERS {
                let pi = w
                    .scene
                    .props
                    .iter()
                    .position(|p| {
                        p.kind == PropKind::BronzeBrazier
                            && (p.x_mm - bx).abs() <= 400
                            && (p.z_mm - bz).abs() <= 400
                    })
                    .expect("tomb ritual brazier present");
                assert!(w.damage_prop(pi, 60, 0, true));
                assert!(
                    !w.scene.props[pi].is_destroyed,
                    "ritual braziers ignite rather than shattering"
                );
            }
            assert_eq!(w.tomb_braziers_lit, 0b1111);
            assert_eq!(w.hero_build.treasures.len(), relics_before + 1);
            assert!(w.agents.hp[tomb_boss] < boss_hp_before);
            assert!(w.agents.stun_ticks[tomb_boss] >= 60);
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn micro_zoned_town_five_room_labyrinth_and_stash_salvage_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(122, 2_000, 96, &content);
            // 1. Verify *Never Too Small* room segmentation across town cutaway buildings.
            let rooms_for = |bid: u8| {
                w.scene
                    .rooms
                    .iter()
                    .filter(|r| r.building_id == bid)
                    .count()
            };
            assert_eq!(rooms_for(1), 3, "Six Doors Patrol Hall should have 3 zones");
            assert_eq!(rooms_for(2), 3, "Huichun Apothecary should have 3 zones");
            assert_eq!(rooms_for(3), 2, "Xuantie Smithy should have 2 zones");

            // 2. Verify M12 5-room cutaway Stronghold Labyrinth & 9th roof-culled chest.
            let maze_id = {
                let b = w
                    .scene
                    .building_containing(-65_000, -30_000)
                    .expect("5-room cutaway stronghold labyrinth must cover inner vault");
                assert!(!b.is_background_shell);
                assert_eq!(b.name_zh, "黑风暗窟 · 连环迷宫");
                b.id
            };
            assert_eq!(rooms_for(maze_id), 5, "labyrinth must segment 5 rooms");
            let ch8 = &w.scene.chests[8];
            assert_eq!(ch8.label_zh, "绝壁密藏金匣");
            assert_eq!(
                w.scene
                    .building_containing(ch8.x_mm, ch8.z_mm)
                    .map(|b| b.id),
                Some(maze_id)
            );

            // 3. Verify zero-P2W artisan salvage smelter converts surplus stash gear -> coins + gem.
            let stash_before = w.hero_build.stash_gear.len();
            let gems_before = w.hero_build.spare_jades.len();
            let coins_before = w.hero_build.copper_wen;
            assert!(stash_before >= 1);
            w.step(PlayerIntent {
                salvage_stash_idx: Some(0),
                ..Default::default()
            });
            assert_eq!(w.hero_build.stash_gear.len(), stash_before - 1);
            assert_eq!(w.hero_build.spare_jades.len(), gems_before + 1);
            assert!(w.hero_build.copper_wen > coins_before);
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn multistorey_stairs_winehouse_2f_and_qixia_3f_compound_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(131, 2_000, 96, &content);
            // 1. 清河酒楼 (id = 0) has 2 walkable storeys and an interior staircase.
            assert_eq!(w.scene.building_floors_count(0), 2);
            w.player.x_mm = -6_000;
            w.player.z_mm = -11_200;
            w.player.floor_level = 0;
            for _ in 0..55 {
                w.step(PlayerIntent {
                    move_x: 1000,
                    ..Default::default()
                });
            }
            assert_eq!(w.player.active_building, Some(0));
            assert_eq!(
                w.player.floor_level, 1,
                "hero climbed stairs to 2F Winehouse"
            );
            assert!(w.player.elevation_mm >= 3_400);
            assert!(w.player.room_name_zh.contains("二楼"));

            // 2. 栖霞书院 · 藏经阁 compound has 3 walkable storeys (1F -> 2F -> 3F).
            let acad = w
                .scene
                .building_containing(19_500, 58_000)
                .expect("Qixia 3-storey Academy Pavilion must exist");
            let acad_id = acad.id;
            assert_eq!(acad.name_zh, "栖霞书院 · 藏经阁");
            assert_eq!(w.scene.building_floors_count(acad_id), 3);

            // Climb Stair 1 (1F -> 2F, +X)
            w.player.x_mm = 22_200;
            w.player.z_mm = 56_100;
            w.player.floor_level = 0;
            w.player.active_building = Some(acad_id);
            for _ in 0..60 {
                w.step(PlayerIntent {
                    move_x: 1000,
                    ..Default::default()
                });
            }
            assert_eq!(w.player.floor_level, 1);
            assert_eq!(w.player.room_name_zh, "二层 · 丹青绘卷阁");

            // Climb Stair 2 (2F -> 3F, -X) onto the flat 3F terrace landing!
            w.player.x_mm = 17_200;
            w.player.z_mm = 56_300;
            for _ in 0..70 {
                w.step(PlayerIntent {
                    move_x: -1000,
                    ..Default::default()
                });
            }
            assert_eq!(w.player.floor_level, 2);
            assert!(w.player.elevation_mm >= 6_900);
            assert_eq!(w.player.room_name_zh, "三层 · 栖霞观星台");
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn qinghe_party_returns_through_the_arch_without_landing_on_people() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let mut w = SimWorld::new(42, 2_000, 96, &content);
        for m in &mut w.companion_squad.members {
            m.recruited = true;
        }
        w.travel_to_region(WorldRegionId::LinanWestLake);
        let entrance = jianghu_world::qinghe::layout::WAYPOST;
        let a = &mut w.agents;
        let i = (0..a.tier0_count)
            .find(|&i| a.ai_state[i] != AI_DEAD)
            .unwrap();
        (a.rel_x_mm[i], a.rel_z_mm[i]) = entrance;
        a.rebuild_tier0_spatial();
        w.travel_to_region(WorldRegionId::QingheTown);
        assert_eq!(w.active_region, WorldRegionId::QingheTown);
        let mut points = vec![entrance];
        for p in std::iter::once((w.player.x_mm, w.player.z_mm))
            .chain(w.companion_squad.members.iter().map(|m| (m.x_mm, m.z_mm)))
        {
            assert!(w.scene.market_clear(p, p, PLAYER_RADIUS_MM, 0));
            assert!(
                points
                    .iter()
                    .all(|&(x, z)| (x - p.0).pow(2) + (z - p.1).pow(2) >= 760 * 760)
            );
            assert!((entrance.0 - p.0).pow(2) + (entrance.1 - p.1).pow(2) <= 3400 * 3400);
            points.push(p);
        }
        assert_eq!(points.len(), 5);
    }

    #[test]
    fn multi_region_travel_wayposts_and_npc_schedules_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(141, 2_000, 96, &content);
            assert!(w.scene.wayposts.len() >= 6);
            assert_eq!(w.active_region, WorldRegionId::QingheTown);

            for &(dest, expected_name) in &[
                (WorldRegionId::HerbValley, "西山药谷"),
                (WorldRegionId::SouthFishery, "南岸渔港"),
                (WorldRegionId::NorthernFrontier, "北境关隘"),
                (WorldRegionId::QingheTown, "清河镇"),
            ] {
                w.step(PlayerIntent {
                    travel_region: Some(dest as u8),
                    ..Default::default()
                });
                assert_eq!(w.active_region, dest);
                assert_eq!(w.active_region.name_zh(), expected_name);
            }

            for &phase in &[0.10f32, 0.42, 0.68, 0.90] {
                w.set_solar_clock(2, phase);
                for _ in 0..8 {
                    w.step(PlayerIntent::default());
                }
            }
            assert_eq!(w.day_count, 2);
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn foraging_cooking_lodging_regional_economy_and_ore_forging_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(151, 2_000, 96, &content);
            assert!(w.scene.resource_nodes.len() >= 20);

            // 1. Gather a WildGinseng herb node in Region 2 (`西山药谷`)
            let nd = w.scene.resource_nodes[0];
            w.player.x_mm = nd.x_mm;
            w.player.z_mm = nd.z_mm;
            let mat = MaterialKind::from_u8(nd.material_u8);
            let before_qty = w.hero_build.pantry.counts[mat as usize];
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert!(w.node_harvested[0], "node should be marked harvested");
            assert!(w.hero_build.pantry.counts[mat as usize] > before_qty);

            // 2. Verify regional arbitrage pricing: WildGinseng fetches higher copper in QingheTown than HerbValley
            let valley_px =
                MaterialKind::WildGinseng.regional_price_wen(1, w.daily_market_flux_bps);
            let town_px = MaterialKind::WildGinseng.regional_price_wen(0, w.daily_market_flux_bps);
            assert!(
                town_px > valley_px,
                "town apothecary pays premium for mountain herbs"
            );

            // 3. Sell in QingheTown -> copper & trade profit increase
            w.player.x_mm = 0;
            w.player.z_mm = 4_000;
            w.active_region = WorldRegionId::QingheTown;
            let coins_before = w.hero_build.copper_wen;
            w.step(PlayerIntent {
                sell_material: Some(MaterialKind::WildGinseng as u8),
                ..Default::default()
            });
            assert!(w.hero_build.copper_wen > coins_before);
            assert!(w.hero_build.pantry.trade_profit_wen > 0);

            // 4. Cook SteamedCarp (`清蒸汴河鲤`) -> meal buff active + stats boosted
            let hp_before = w.computed_stats.max_hp;
            w.step(PlayerIntent {
                cook_recipe: Some(RecipeId::SteamedCarp as u8),
                ..Default::default()
            });
            assert_eq!(w.hero_build.pantry.dishes_cooked, 1);
            assert!(w.hero_build.pantry.meal_buff_ticks > 3_000);
            assert!(w.computed_stats.max_hp > hp_before);

            // 5. Ore-enhanced Master Forge (`4★–6★` guaranteed)
            w.step(PlayerIntent {
                ore_forge_slot: Some(0),
                ..Default::default()
            });
            assert!(w.hero_build.gear[0].stars >= 4);

            // 6. Lodge overnight -> advances day, grants rest buff & respawns harvested node 0!
            let day_before = w.day_count;
            w.step(PlayerIntent {
                rest_at_inn: true,
                ..Default::default()
            });
            assert_eq!(w.day_count, day_before + 1);
            assert!(w.hero_build.pantry.rest_buff_ticks > 4_000);
            assert!(
                !w.node_harvested[0],
                "lodging sunrise respawns wild resource nodes"
            );
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn maze_lever_portcullis_and_site_investigation_cases_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(161, 2_000, 96, &content);
            assert!(w.scene.maze_levers.len() >= 2);
            assert!(w.scene.maze_gates.len() >= 2);
            assert_eq!(w.scene.clue_nodes.len(), 6);
            assert!(!w.maze_gates_unlocked());

            // 1. Locked iron portcullis blocks walking straight through the x = -61 m north doorway
            w.player.x_mm = -60_200;
            w.player.z_mm = -37_100;
            w.player.active_building = w
                .scene
                .building_containing(w.player.x_mm, w.player.z_mm)
                .map(|b| b.id);
            for _ in 0..40 {
                w.step(PlayerIntent {
                    move_x: -1_000,
                    ..Default::default()
                });
            }
            assert!(
                w.player.x_mm >= -60_800,
                "locked portcullis must block entry into inner vault, got x={}",
                w.player.x_mm
            );

            // 2. Pull both levers (0 and 1) -> portcullis unlocks and lets hero cross into vault!
            let lv0 = w.scene.maze_levers[0];
            w.player.x_mm = lv0.x_mm;
            w.player.z_mm = lv0.z_mm;
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert_eq!(w.maze_levers_pulled, 0b01);
            assert!(!w.maze_gates_unlocked());

            let lv1 = w.scene.maze_levers[1];
            w.player.x_mm = lv1.x_mm;
            w.player.z_mm = lv1.z_mm;
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert!(w.maze_gates_unlocked());

            w.player.x_mm = -60_200;
            w.player.z_mm = -37_100;
            for _ in 0..45 {
                w.step(PlayerIntent {
                    move_x: -1_000,
                    ..Default::default()
                });
            }
            assert!(
                w.player.x_mm < -62_000,
                "unlocked portcullis must allow vault entry, got x={}",
                w.player.x_mm
            );

            // 3. Inspect all 3 clues of Case 0 (`清河漕运奇案`) across 2F, fishery wharf & 3F observatory
            let coins_before = w.hero_build.copper_wen;
            let relics_before = w.hero_build.treasures.len();
            for cid in 0..3usize {
                let c = w.scene.clue_nodes[cid];
                w.player.x_mm = c.x_mm;
                w.player.z_mm = c.z_mm;
                w.player.floor_level = c.floor_level;
                w.player.elevation_mm = c.y_mm;
                w.player.active_building =
                    w.scene.building_containing(c.x_mm, c.z_mm).map(|b| b.id);
                w.step(PlayerIntent {
                    interact_pressed: true,
                    ..Default::default()
                });
            }
            assert_eq!(w.case_clues_count(0), 3);
            assert_eq!(w.hero_build.pantry.cases_solved & 1, 1);
            assert!(w.hero_build.copper_wen >= coins_before + 1_200);
            assert_eq!(w.hero_build.treasures.len(), relics_before + 1);
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn qinggong_rooftop_leaps_window_breach_and_wudang_bianjing_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(201, 2_000, 96, &content);
            assert!(w.scene.wayposts.len() >= 6);
            assert!(w.scene.breakable_windows.len() >= 6);
            assert!(w.scene.terrain_platforms.len() >= 4);

            // 1. Verify Qinggong traits differentiate jump capacity (QixiaJade -> 梯云纵 3 air jumps)
            let base_air = w.computed_stats.qinggong.max_air_jumps;
            w.hero_build.uniform = jianghu_core::HeroUniformId::QixiaJade;
            w.recompute_hero_stats();
            assert_eq!(
                w.computed_stats.qinggong.trait_kind,
                jianghu_core::QinggongTrait::CloudLadder
            );
            assert!(w.computed_stats.qinggong.max_air_jumps > base_air);

            // 2. Leap from street onto 2-storey `清河酒楼` rooftop via Qinggong multi-jump!
            w.player.x_mm = -4_400;
            w.player.z_mm = 2_200;
            let mut max_elev = 0i32;
            for t in 0..120 {
                w.step(PlayerIntent {
                    move_z: if t < 75 { -1_000 } else { 0 },
                    aim_z: -1_000,
                    jump_pressed: t == 1 || t == 16 || t == 32,
                    ..Default::default()
                });
                max_elev = max_elev.max(w.player.elevation_mm);
            }
            assert!(
                max_elev >= 6_600,
                "CloudLadder multi-jump must soar past 2F roof eaves, max_elev={max_elev}"
            );
            assert!(
                w.player.on_rooftop && w.player.elevation_mm >= 6_400,
                "hero should land cleanly atop 清河酒楼 roof, on_rooftop={}, elev={}",
                w.player.on_rooftop,
                w.player.elevation_mm
            );

            // 3. Travel to Region 5 (`武当山 · 紫霄仙观`) & ascend cliff tiers up to 10.8 m Summit!
            w.step(PlayerIntent {
                travel_region: Some(WorldRegionId::WudangPeak as u8),
                ..Default::default()
            });
            assert_eq!(w.active_region, WorldRegionId::WudangPeak);
            let summit_y = w.scene.terrain_height_at(-116_000, 66_000, 12_000).0;
            assert_eq!(summit_y, 10_800, "Wudang Summit tier must stand at 10.8 m");

            // 4. Travel to Region 6 (`汴京御街 · 樊楼坊市`) & mid-air `轻功破窗` straight into 3F `樊楼`!
            w.step(PlayerIntent {
                travel_region: Some(WorldRegionId::BianjingMetro as u8),
                ..Default::default()
            });
            assert_eq!(w.active_region, WorldRegionId::BianjingMetro);
            // Position mid-air right outside 3F East window of `汴京 · 樊楼` (`100_800, 81_000, y=6_950`)
            w.player.x_mm = 102_300;
            w.player.z_mm = 81_000;
            w.player.elevation_mm = 7_400;
            w.player.vel_y_mm = 1_200;
            for _ in 0..18 {
                w.step(PlayerIntent {
                    move_x: -1_000,
                    aim_x: -1_000,
                    ..Default::default()
                });
            }
            assert!(
                w.windows_breached_total >= 1,
                "mid-air lunge into Fanlou 3F window must shatter it"
            );
            assert_eq!(w.player.floor_level, 2, "breaching 3F window lands on 3F");
            assert!(w.player.is_indoors && w.player.active_building.is_some());
            assert_eq!(w.player.room_name_zh, "三层 · 摘星御宴台");

            // 5. Unleash classic Menpai signature `丐帮 · 天下无狗` ground-roaring dragon AoE!
            let casts_before = w.skill_casts_total;
            w.step(PlayerIntent {
                cast_menpai_skill: Some(0),
                ..Default::default()
            });
            assert_eq!(w.skill_casts_total, casts_before + 1);
            assert!(
                w.skill_fields
                    .iter()
                    .any(|f| f.kind == SkillFieldKind::DragonGroundRoar)
            );
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn m21_m22_menpai_skills_and_stormveil_citadel_shortcut_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(221, 2_000, 96, &content);
            assert!(w.scene.wayposts.len() >= 8);
            assert!(w.scene.chests.len() >= 10);
            assert!(!w.citadel_gate_unlocked());

            // 1. Travel to Region 7 (`听风悬城 · 绝壁雄关`) & confirm sealed main gate blocks Route A!
            w.step(PlayerIntent {
                travel_region: Some(WorldRegionId::WindcliffCitadel as u8),
                ..Default::default()
            });
            assert_eq!(w.active_region, WorldRegionId::WindcliffCitadel);
            w.player.x_mm = -124_000;
            w.player.z_mm = -84_600;
            w.player.elevation_mm = 0;
            for _ in 0..35 {
                w.step(PlayerIntent {
                    move_z: -1_000,
                    ..Default::default()
                });
            }
            assert!(
                w.player.z_mm >= -85_800,
                "sealed Citadel portcullis must block frontal entry, got z={}",
                w.player.z_mm
            );

            // 2. Flank via Route B onto `4.6 m` Overhead Sky-Rampart Bridge & pull One-Way Shortcut Winch Lever (`id=2`)!
            w.player.x_mm = -124_000;
            w.player.z_mm = -88_700;
            w.player.elevation_mm = 4_600;
            w.player.active_building = None;
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert!(
                w.citadel_gate_unlocked(),
                "pulling 瓮城绞盘掣 must unlock Citadel main gate"
            );
            assert!(
                !w.maze_gates_unlocked(),
                "Citadel winch must stay independent from Heifeng Labyrinth levers"
            );

            // Confirm unlocked main gate now lets hero walk straight into lower barbican!
            w.player.x_mm = -124_000;
            w.player.z_mm = -84_600;
            w.player.elevation_mm = 0;
            for _ in 0..45 {
                w.step(PlayerIntent {
                    move_z: -1_000,
                    ..Default::default()
                });
            }
            assert!(
                w.player.z_mm < -87_500,
                "unlocked Citadel main gate must allow straight passage into barbican, got z={}",
                w.player.z_mm
            );

            // 3. Test all 5 new M21 classic wuxia MMORPG + action-shooter Menpai skills + Menpai cycling!
            let mp0 = w.hero_build.menpai;
            w.step(PlayerIntent {
                cycle_menpai: true,
                ..Default::default()
            });
            assert_ne!(w.hero_build.menpai, mp0);

            // 3a. `飞龙在天` orbiting 3D dragon sentries auto-hit barbican guards
            w.menpai_cd_ticks = 0;
            w.step(PlayerIntent {
                cast_menpai_skill: Some(MenpaiSkillId::FeilongZaitian as u8),
                ..Default::default()
            });
            assert!(w.player.feilong_sentry_ticks > 300);

            // 3b. `六脉神剑` continuous move-and-fire wave stream launches piercing projectiles while moving!
            w.menpai_cd_ticks = 0;
            w.step(PlayerIntent {
                move_x: 800,
                aim_z: -1_000,
                cast_menpai_skill: Some(MenpaiSkillId::LiumaiWaveStream as u8),
                ..Default::default()
            });
            assert!(w.player.liumai_stream_ticks > 200);
            for _ in 0..14 {
                w.step(PlayerIntent {
                    move_x: 800,
                    aim_z: -1_000,
                    ..Default::default()
                });
            }
            assert!(
                w.projectiles
                    .iter()
                    .any(|p| p.kind == ProjectileKind::LiumaiWave),
                "Liumai stream must emit moving wave projectiles"
            );

            // 3c. `中冲剑` 16 m Qi bazooka corridor beam
            let casts_c = w.skill_casts_total;
            w.menpai_cd_ticks = 0;
            w.hitstop_ticks = 0;
            w.step(PlayerIntent {
                aim_z: -1_000,
                cast_menpai_skill: Some(MenpaiSkillId::ZhongchongCannon as u8),
                ..Default::default()
            });
            assert_eq!(w.skill_casts_total, casts_c + 1);
            while w.hitstop_ticks > 0 {
                w.step(PlayerIntent::default());
            }

            // 3d. `少商剑` low-profile control & debuff pulse
            let casts_d = w.skill_casts_total;
            w.menpai_cd_ticks = 0;
            w.step(PlayerIntent {
                cast_menpai_skill: Some(MenpaiSkillId::ShaoshangPulse as u8),
                ..Default::default()
            });
            assert_eq!(w.skill_casts_total, casts_d + 1);

            // 3e. `北斗神兽天象阵` on the `8.4 m` Citadel Summit Boss Arena facing `独孤啸天`!
            w.player.x_mm = -124_000;
            w.player.z_mm = -134_000;
            w.player.elevation_mm = 8_400;
            let boss = w
                .nearest_awake_boss(16_000)
                .expect("Citadel Lord 独孤啸天 must stand on 8.4 m Summit Arena");
            assert_eq!(boss.title_zh, "镇关铁帅·独孤啸天");
            w.menpai_cd_ticks = 0;
            w.hitstop_ticks = 0;
            w.step(PlayerIntent {
                aim_z: -1_000,
                cast_menpai_skill: Some(MenpaiSkillId::StarChartMythic as u8),
                ..Default::default()
            });
            assert!(
                w.skill_fields
                    .iter()
                    .any(|f| f.kind == SkillFieldKind::StarChartDomain)
            );
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn m24_geological_heightfield_traversal_and_ecology_are_deterministic() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(241, 2_000, 96, &content);
            assert!(w.scene.wayposts.len() >= 8);
            let m = &w.scene.geo_field.metrics;
            assert!(
                m.max_elevation_m >= 18.0 && m.shannon_biome_diversity >= 1.45,
                "Region 8 geology metrics invalid: max_elev={:.2}, H'={:.3}",
                m.max_elevation_m,
                m.shannon_biome_diversity
            );
            // Travel to Region 8 (`祁连大漠 · 沧浪雪峰`) via Waypost `月牙关驿`
            w.step(PlayerIntent {
                travel_region: Some(WorldRegionId::QilianWilds as u8),
                ..Default::default()
            });
            assert_eq!(w.active_region, WorldRegionId::QilianWilds);
            let start_y = w.player.elevation_mm;
            // Walk north-east across meandering canyon river into montane forest & alpine slope
            for _ in 0..95 {
                w.step(PlayerIntent {
                    move_x: 750,
                    move_z: -950,
                    ..Default::default()
                });
            }
            let ground_now = w
                .scene
                .terrain_height_at(w.player.x_mm, w.player.z_mm, 30_000)
                .0;
            assert!(
                (w.player.elevation_mm - ground_now).abs() <= 200,
                "hero footing must conform tightly to continuous sculpted terrain: player_y={}, terrain_y={}",
                w.player.elevation_mm,
                ground_now
            );
            assert_ne!(w.player.elevation_mm, start_y);
            // Sample alpine peak relief near north-east summit (204, -134)
            let peak_y = w.scene.terrain_height_at(204_000, -134_000, 30_000).0;
            assert!(
                peak_y >= 15_000,
                "Qilian alpine peak must exceed 15 m relief, got {} mm",
                peak_y
            );
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn m29_peak_fortress_mechanisms_recipes_and_content_are_deterministic() {
        let run = || {
            let content = ContentRegistry::default();
            let mut w = SimWorld::new(2901, 2_000, 64, &content);
            assert!(w.scene.pressure_plates.len() >= 2);
            assert!(w.scene.wall_turrets.len() >= 2);
            assert!(w.scene.signal_beacons.len() >= 2);
            assert!(w.scene.chests.len() >= 12);
            assert!(!w.peak_vault_unlocked());

            // Step onto Peak Castle Throne Pressure Plate (`id=1`) to unlock West Vault Gate (`id=3`)
            let pl = w.scene.pressure_plates[1];
            w.player.x_mm = pl.x_mm;
            w.player.z_mm = pl.z_mm;
            w.player.elevation_mm = pl.y_mm;
            w.player.floor_level = pl.floor_level;
            w.step(PlayerIntent::default());
            assert_ne!(w.pressure_plates_active & 0b10, 0);
            assert!(w.peak_vault_unlocked());
            assert_ne!(w.unlocked_gate_mask() & 0b1000, 0);

            // Trigger Summit Wolf-Smoke Signal Beacon (`id=1`)
            let bc = w.scene.signal_beacons[1];
            w.player.x_mm = bc.x_mm;
            w.player.z_mm = bc.z_mm;
            w.player.elevation_mm = bc.y_mm;
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert_ne!(w.signal_beacons_lit & 0b10, 0);

            // Cook two of the brand-new M30 Northern Song dishes (`DongpoPork` & `NineTurnPill`)
            assert!(w.cook_recipe(RecipeId::DongpoPork));
            assert!(w.cook_recipe(RecipeId::NineTurnPill));
            w.hero_build.uniform = jianghu_core::HeroUniformId::WindcliffIronGuard;
            let st = w.hero_build.compute_stats();
            assert!(st.max_hp > 0);
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn m32_weapons_suit_synergy_skills_and_all_13_activities_are_deterministic() {
        use jianghu_core::WeaponClass;
        let content = ContentRegistry::load_or_empty(std::path::Path::new("."));
        let run = || {
            let mut w = SimWorld::new(3201, 2_000, 96, &content);
            // Travel to Region 9: Suzhou Peach-Blossom Terrace (`姑苏桃花坞 · 醉仙楼坊`)
            w.step(PlayerIntent {
                travel_region: Some(WorldRegionId::SuzhouPeachTerrace as u8),
                ..Default::default()
            });
            assert_eq!(w.active_region, WorldRegionId::SuzhouPeachTerrace);
            assert!(w.scene.catenary_lanterns.len() >= 8);
            assert!(w.scene.chests.len() >= 13);

            // Cycle through all 6 martial weapons & verify suit synergy 6pc boosts
            for _ in 0..6 {
                w.step(PlayerIntent {
                    cycle_weapon: true,
                    ..Default::default()
                });
            }
            assert_eq!(w.hero_build.weapon_class, WeaponClass::Jian);
            w.step(PlayerIntent {
                attune_suit: Some(EquipSetId::JiangnanDrunken as u8),
                ..Default::default()
            });
            let syns = w.hero_build.active_set_bonuses();
            assert!(
                syns.iter()
                    .any(|s| s.set == EquipSetId::JiangnanDrunken && s.tier == 6)
            );

            // Cast all 4 new Menpai martial skills (`LingboMirage`, `GoldenPalmBell`, `FrostLotusBloom`, `PeachBlossomTempest`)
            for sk in [
                MenpaiSkillId::LingboMirage,
                MenpaiSkillId::GoldenPalmBell,
                MenpaiSkillId::FrostLotusBloom,
                MenpaiSkillId::PeachBlossomTempest,
            ] {
                w.menpai_cd_ticks = 0;
                assert!(w.try_cast_menpai_skill(sk as u8));
                w.step(PlayerIntent::default());
            }

            // Execute all 13 explicitly requested living-world activities deterministically
            for act in ActivityKind::ALL_ACTIVE {
                assert!(w.trigger_activity(act));
                assert_eq!(w.player.active_activity, act);
                assert!(w.player.activity_ticks > 0);
                w.step(PlayerIntent::default());
            }
            assert_eq!(w.activities_performed_mask, (1u16 << 13) - 1);
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn m33_substance_chemistry_mounts_tigers_and_azure_dragon_are_deterministic() {
        let run = || {
            let content = ContentRegistry::default();
            let mut w = SimWorld::new(42, 4_000, 140, &content);
            assert!(w.horse_mounts.len() >= 6);
            assert!(
                w.agents
                    .faction
                    .iter()
                    .take(w.agents.tier0_count)
                    .any(|&f| Faction::from_u8(f) == Faction::WildlingTiger),
                "expected Mountain Tigers in Tier-0 wildlings"
            );
            assert!(
                w.agents
                    .faction
                    .iter()
                    .take(w.agents.tier0_count)
                    .any(|&f| Faction::from_u8(f) == Faction::WildlingCrane),
                "expected Red-Crowned Cranes in Tier-0 wildlings"
            );

            // Travel to Suzhou Peach Terrace, mount warhorse (`KeyR`) & gallop
            w.step(PlayerIntent {
                travel_region: Some(WorldRegionId::SuzhouPeachTerrace as u8),
                ..Default::default()
            });
            w.player.x_mm = -10_200;
            w.player.z_mm = 174_600;
            w.player.floor_level = 0;
            w.step(PlayerIntent {
                toggle_mount: true,
                ..Default::default()
            });
            assert!(w.player.mounted_horse_idx.is_some());
            for _ in 0..20 {
                w.step(PlayerIntent {
                    move_x: 1_000,
                    ..Default::default()
                });
            }
            assert!(
                w.player.x_mm > -8_500,
                "mounted gallop should cover >1.7m in 20 ticks"
            );
            w.step(PlayerIntent {
                toggle_mount: true,
                ..Default::default()
            });
            assert!(w.player.mounted_horse_idx.is_none());

            // Substance chemistry: OilPressVat -> LampOil -> FireSea; WaterCistern -> Water -> IceSheet & ElectrifiedWater
            let oil_idx = w
                .scene
                .props
                .iter()
                .position(|p| p.kind == PropKind::OilPressVat && !p.is_destroyed)
                .expect("OilPressVat must exist");
            let (ox, oz) = (w.scene.props[oil_idx].x_mm, w.scene.props[oil_idx].z_mm);
            assert!(w.damage_prop(oil_idx, 120, 0, false));
            assert!(
                w.substance_pools
                    .iter()
                    .any(|p| p.kind == SubstancePoolKind::LampOil)
            );
            w.react_substance_pools(ox, oz, 2_000, ElemAxis::Fire, true);
            assert!(
                w.substance_pools
                    .iter()
                    .any(|p| p.kind == SubstancePoolKind::FireSea)
            );

            let cis_idx = w
                .scene
                .props
                .iter()
                .position(|p| p.kind == PropKind::WaterCistern && !p.is_destroyed)
                .expect("WaterCistern must exist");
            let (wx, wz) = (w.scene.props[cis_idx].x_mm, w.scene.props[cis_idx].z_mm);
            assert!(w.damage_prop(cis_idx, 120, 0, false));
            assert!(
                w.substance_pools
                    .iter()
                    .any(|p| p.kind == SubstancePoolKind::Water)
            );
            w.react_substance_pools(wx, wz, 2_000, ElemAxis::Ice, false);
            assert!(
                w.substance_pools
                    .iter()
                    .any(|p| p.kind == SubstancePoolKind::IceSheet)
            );

            // 11th Menpai skill (`0` AzureDragonDescent)
            w.menpai_cd_ticks = 0;
            assert!(w.try_cast_menpai_skill(MenpaiSkillId::AzureDragonDescent as u8));
            w.step(PlayerIntent::default());
            assert!(w.substance_reactions_total >= 2);
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn m34_pcg_tomb_crawl_puzzles_boss_weakness_and_repeatable_farm_are_deterministic() {
        use jianghu_core::WeaponClass;
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let content = ContentRegistry::load_or_empty(&repo);
        let run = || {
            let mut w = SimWorld::new(340, 2_000, 96, &content);
            // 1. Walk seamlessly up to the Qinghe Secret Tomb Entrance & enter via KeyV interact
            let meta = TombSiteId::QingheCrypt.meta();
            w.player.x_mm = meta.entrance_x_mm;
            w.player.z_mm = meta.entrance_z_mm;
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert!(w.active_tomb.active_inside);
            assert_eq!(w.player.elevation_mm, TOMB_FLOOR_Y_MM);
            let run0_seed = w.active_tomb.layout.pcg_seed;

            // 2. Solve Bagua Plate (footstep) + Oil Brazier (interact) -> unlocks Boss Vault Gate 0!
            let p0 = (
                w.active_tomb.layout.puzzles[0].x_mm,
                w.active_tomb.layout.puzzles[0].z_mm,
            );
            w.player.x_mm = p0.0;
            w.player.z_mm = p0.1;
            w.step(PlayerIntent::default());
            assert!(w.active_tomb.layout.puzzles[0].solved);

            let p1 = (
                w.active_tomb.layout.puzzles[1].x_mm,
                w.active_tomb.layout.puzzles[1].z_mm,
            );
            w.player.x_mm = p1.0;
            w.player.z_mm = p1.1;
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert!(w.active_tomb.layout.puzzles[1].solved);
            assert!(w.active_tomb.layout.gates[0].opened);

            // 3. Smash Cracked Secret Wall & loot Secret Epic Chest (+250 bps Mythic drop luck!)
            let sw = (
                w.active_tomb.layout.puzzles[2].x_mm,
                w.active_tomb.layout.puzzles[2].z_mm,
            );
            w.apply_tomb_combat_hit(sw.0, sw.1, 0, 2_600, 95, false, ElemAxis::Fire);
            assert!(w.active_tomb.layout.gates[2].opened);
            let ch0 = (
                w.active_tomb.layout.chests[0].x_mm,
                w.active_tomb.layout.chests[0].z_mm,
            );
            w.player.x_mm = ch0.0;
            w.player.z_mm = ch0.1;
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert!(w.active_tomb.layout.chests[0].opened);
            assert!(w.active_tomb.secret_luck_bps >= 250);

            // 4. Exploit Xuanjia General's weakness (`WeaponClass::Qiang` + `ElemAxis::Xuan` lightning)
            w.hero_build.weapon_class = WeaponClass::Qiang;
            let (bx, bz) = (w.active_tomb.boss.x_mm, w.active_tomb.boss.z_mm);
            w.player.x_mm = bx;
            w.player.z_mm = bz + 1_600;
            for _ in 0..8 {
                if w.active_tomb.boss.alive {
                    w.apply_tomb_combat_hit(bx, bz, 0, 3_000, 140, false, ElemAxis::Xuan);
                }
            }
            assert!(w.active_tomb.boss.weakness_hits >= 1);
            assert!(!w.active_tomb.boss.alive);
            assert!(!w.active_tomb.loot_drops.is_empty());

            // 5. Collect a loot pillar & trigger repeatable PCG farm reset (`run_index 0 -> 1`)!
            let d0 = (
                w.active_tomb.loot_drops[0].x_mm,
                w.active_tomb.loot_drops[0].z_mm,
            );
            w.player.x_mm = d0.0;
            w.player.z_mm = d0.1;
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
            assert!(w.active_tomb.loot_drops[0].collected);

            w.step(PlayerIntent {
                reset_tomb_dungeon: true,
                ..Default::default()
            });
            assert_eq!(w.active_tomb.layout.run_index, 1);
            assert_ne!(w.active_tomb.layout.pcg_seed, run0_seed);
            assert!(w.active_tomb.boss.alive);
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn m88_yanyun_fortress_crypt_and_all_6_tomb_sites_enter_and_reset_cleanly() {
        let reg = ContentRegistry::load_or_empty(&PathBuf::from("../.."));
        let mut w = SimWorld::new(88, 256, 24, &reg);
        for site in TombSiteId::ALL {
            assert!(w.enter_tomb_site(site), "failed entering {site:?}");
            assert!(w.active_tomb.active_inside);
            assert_eq!(w.active_tomb.layout.site, site);
            assert!(!w.active_tomb.layout.light_puzzle.seal_unlocked);

            // Align all 3 bronze mirrors -> unlocks Jade Sun-Seal & Boss Vault Seal Gate!
            for _ in 0..3 {
                w.step(PlayerIntent {
                    tomb_mirror_action: Some(10),
                    ..Default::default()
                });
            }
            assert!(w.active_tomb.layout.light_puzzle.seal_unlocked);
            assert_eq!(w.active_tomb.layout.light_puzzle.lit_mirrors, 3);
            assert!(w.active_tomb.layout.gates[0].opened);

            // Claim unlocked Jade Sun-Seal relic vault!
            let luck_before = w.active_tomb.secret_luck_bps;
            w.step(PlayerIntent {
                tomb_mirror_action: Some(11),
                ..Default::default()
            });
            assert!(w.active_tomb.layout.light_puzzle.relic_vault_claimed);
            assert!(w.active_tomb.secret_luck_bps >= luck_before + 1_500);

            // Reset & regenerate cleanly (including site 5 YanyunFortressCrypt!)
            assert!(w.reset_active_tomb_dungeon());
            assert_eq!(w.active_tomb.layout.run_index, 1);
            assert!(!w.active_tomb.layout.light_puzzle.seal_unlocked);
        }
        w.step(PlayerIntent {
            tomb_mirror_action: Some(255),
            ..Default::default()
        });
        assert!(!w.active_tomb.active_inside);
    }

    #[test]
    fn m88_tomb_mirror_puzzle_determinism_state_hash_parity() {
        let reg = ContentRegistry::load_or_empty(&PathBuf::from("../.."));
        let run = || {
            let mut w = SimWorld::new(8802, 256, 24, &reg);
            w.step(PlayerIntent {
                tomb_mirror_action: Some(20), // Enter QingheCrypt
                ..Default::default()
            });
            w.step(PlayerIntent {
                tomb_mirror_action: Some(0), // Manual +45° spin on Mirror 0
                ..Default::default()
            });
            for _ in 0..3 {
                w.step(PlayerIntent {
                    tomb_mirror_action: Some(10),
                    ..Default::default()
                });
            }
            w.step(PlayerIntent {
                tomb_mirror_action: Some(11),
                ..Default::default()
            });
            w.state_hash()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn m105_living_campaign_advances_on_ticks_and_player_actions_with_exact_conservation() {
        let mut w = SimWorld::new(1051, 256, 24, &ContentRegistry::default());
        assert!(!w.living_campaign.biopic.chapters[0].started);
        assert!(w.living_campaign.crisis.check_conservation().all_conserved);

        // Start Chapter 1 and visit all 4 Chapter 1 regions through PlayerIntent.
        w.step(PlayerIntent {
            living_campaign_action: Some(LivingCampaignIntent::StartChapter(0)),
            ..Default::default()
        });
        assert!(w.living_campaign.biopic.chapters[0].started);
        for &r in crate::living_campaign::CAMPAIGN_CHAPTERS[0].target_regions {
            w.step(PlayerIntent {
                living_campaign_action: Some(LivingCampaignIntent::VisitRegion(r)),
                ..Default::default()
            });
        }
        for (kind_u8, target) in [(0u8, 3u16), (1, 2), (2, 1)] {
            w.step(PlayerIntent {
                living_campaign_action: Some(LivingCampaignIntent::AdvanceObjective {
                    chapter_id: 0,
                    kind_u8,
                    delta: target,
                }),
                ..Default::default()
            });
        }
        let copper_before = w.hero_build.copper_wen;
        w.step(PlayerIntent {
            living_campaign_action: Some(LivingCampaignIntent::CompleteChapter(0)),
            ..Default::default()
        });
        assert!(w.living_campaign.biopic.chapters[0].completed);
        assert_eq!(w.living_campaign.biopic.completed_chapters_count(), 1);
        assert!(w.hero_build.copper_wen >= copper_before + 600);

        // Advance simulation to tick 600 -> automatic crisis trigger fires deterministically!
        while w.tick < 600 {
            w.step(PlayerIntent::default());
        }
        assert!(
            w.living_campaign.crisis.active_crises_count() >= 1,
            "tick-600 living world heartbeat must trigger an active regional crisis"
        );
        assert!(w.living_campaign.crisis.check_conservation().all_conserved);

        // Deliver grain relief on circuit 1 (YellowRiverFlood) and verify monotonic reduction + conservation.
        let sev_before = w.living_campaign.crisis.circuits[1].severity_bps;
        assert!(sev_before > 0);
        let escrow = w.living_campaign.crisis.circuits[1]
            .active_contract
            .unwrap()
            .escrow_remaining_wen;
        w.step(PlayerIntent {
            living_campaign_action: Some(LivingCampaignIntent::DeliverRelief {
                circuit_id: 1,
                grain_units: 300,
                salt_units: 0,
                smuggling_arrests: 0,
                copper_settlement_wen: (escrow / 2) as i64,
            }),
            ..Default::default()
        });
        assert!(w.living_campaign.crisis.circuits[1].severity_bps < sev_before);
        assert!(w.living_campaign.crisis.check_conservation().all_conserved);
    }

    #[test]
    fn m106_outer_bosses_and_crypts_tick_respond_and_complete_deterministically() {
        let mut w = SimWorld::new(1061, 256, 24, &ContentRegistry::default());
        assert_eq!(w.outer_bosses_crypts.bosses.len(), 10);
        assert_eq!(w.outer_bosses_crypts.crypts.len(), 10);

        // Travel to HengshanYuelu (index 0) and engage its bespoke outer boss via spatial [V]!
        let b0 = w.outer_bosses_crypts.bosses[0].clone();
        w.active_region = b0.region;
        w.player.x_mm = b0.x_mm;
        w.player.z_mm = b0.z_mm;
        w.player.elevation_mm = b0.elev_mm;
        assert!(
            w.nearby_interact_prompt()
                .is_some_and(|(_, s)| s.contains("挑战外域首领"))
        );
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert_eq!(w.outer_bosses_crypts.active_boss_idx, Some(0));
        assert!(w.nearest_awake_boss(20_000).is_some());

        // Step ticks so boss begins telegraph windup, then defeat via StrikeActiveBoss reducer intent.
        for _ in 0..35 {
            w.step(PlayerIntent::default());
        }
        assert!(w.outer_bosses_crypts.bosses[0].windup_ticks > 0);
        for _ in 0..8 {
            if w.outer_bosses_crypts.bosses[0].defeated {
                break;
            }
            w.step(PlayerIntent {
                outer_boss_crypt_action: Some(OuterBossCryptIntent::StrikeActiveBoss {
                    damage: 600,
                    poise_damage: 200,
                    counter_match: true,
                }),
                ..Default::default()
            });
        }
        assert!(w.outer_bosses_crypts.bosses[0].defeated);
        assert_eq!(w.outer_bosses_crypts.total_outer_boss_kills, 1);

        // Discover, enter, clear all rooms, and exit secret crypt via spatial [V]!
        let c0 = w.outer_bosses_crypts.crypts[0].clone();
        w.player.x_mm = c0.entrance_x_mm;
        w.player.z_mm = c0.entrance_z_mm;
        w.player.elevation_mm = c0.surface_elev_mm;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert!(w.outer_bosses_crypts.crypts[0].discovered);
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert_eq!(w.outer_bosses_crypts.active_crypt_idx, Some(0));
        assert_eq!(w.player.elevation_mm, c0.floor_elev_mm);
        for _ in 0..c0.room_count {
            w.step(PlayerIntent {
                interact_pressed: true,
                ..Default::default()
            });
        }
        assert!(w.outer_bosses_crypts.crypts[0].cleared);
        assert_eq!(w.outer_bosses_crypts.total_crypt_clears, 1);
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert_eq!(w.outer_bosses_crypts.active_crypt_idx, None);
        assert_eq!(w.player.elevation_mm, c0.surface_elev_mm);
    }

    #[test]
    fn m80_auto_awakens_on_m81_vanguard_clear_and_all_spatial_v_stations_are_reachable() {
        use crate::wuxia_boss_gauntlet::WuxiaLegendBossId;
        let mut w = SimWorld::new(8095, 256, 24, &ContentRegistry::default());

        // 1. M81 vanguard clear auto-awakens M80 Legend Boss cleanly!
        let (lx, lz, le) = WuxiaLegendBossId::ShenTanhua.arena_center_mm();
        w.player.x_mm = lx;
        w.player.z_mm = lz;
        w.player.elevation_mm = le;
        w.step(PlayerIntent::default());
        assert_eq!(w.squads_lairs.active_lair, Some(0));
        assert!(w.wuxia_gauntlet.active_boss().is_none());
        for g in &mut w.squads_lairs.guards {
            if g.lair_idx == 0 {
                g.hp = 0;
            }
        }
        w.step(PlayerIntent::default());
        assert_eq!(
            w.wuxia_gauntlet.active_boss().map(|b| b.kind),
            Some(WuxiaLegendBossId::ShenTanhua)
        );
        // Clear active duel to test LegendStele [V] trigger directly on another boss
        w.wuxia_gauntlet.active_idx = None;
        for b in &mut w.wuxia_gauntlet.bosses {
            b.engaged = false;
        }
        w.player.x_mm = lx;
        w.player.z_mm = lz;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert_eq!(
            w.wuxia_gauntlet.active_boss().map(|b| b.kind),
            Some(WuxiaLegendBossId::ShenTanhua)
        );
        w.wuxia_gauntlet.active_idx = None;
        for b in &mut w.wuxia_gauntlet.bosses {
            b.engaged = false;
        }

        // 2. M90 Culinary Stove [V] at Qinghe Canal Wok (845, 10_650)
        w.active_region = WorldRegionId::QingheTown;
        w.player.x_mm = 845;
        w.player.z_mm = 10_200;
        w.player.elevation_mm = 0;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert_ne!(
            w.culinary_mastery.stage,
            crate::culinary_mastery::CulinaryStage::Idle
        );

        // 3. M92 Banquet Hall [V] at Qinghe Judges Dais (8_700, 10_665)
        w.player.x_mm = 8_700;
        w.player.z_mm = 10_200;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert_ne!(
            w.banquet_tournament.phase,
            crate::banquet_tournament::BanquetMatchPhase::Idle
        );

        // 4. M95 Bounty Board [V] at Qinghe Board (12_450, 10_640)
        w.player.x_mm = 12_450;
        w.player.z_mm = 10_200;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert!(w.bounty_board.active_slot.is_some());

        // 5. M84 Festival Stations [V]: Wishing Lantern (2), Chabaixi (3), Blessing Shrine (4)
        let wishes_before = w.festivals.wishes_launched_total;
        w.player.x_mm = 22_000;
        w.player.z_mm = 39_500;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert_eq!(w.festivals.wishes_launched_total, wishes_before + 1);

        let tea_before = w.festivals.chabaixi_player.whisk_stage;
        w.player.x_mm = 28_500;
        w.player.z_mm = 43_200;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert_ne!(w.festivals.chabaixi_player.whisk_stage, tea_before);

        let bless_before = w.festivals.selected_blessing;
        w.player.x_mm = 24_500;
        w.player.z_mm = 43_200;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert_ne!(w.festivals.selected_blessing, bless_before);

        // 6. M83 Stormveil Citadel [V] at YanyunPass shortcut, chest, balcony, and Iron Pagoda Boss
        w.travel_to_region(WorldRegionId::YanyunPass);
        let sc0 = w.citadel_raid.shortcuts[0];
        w.player.x_mm = sc0.x_mm;
        w.player.z_mm = sc0.z_mm;
        w.player.elevation_mm = sc0.y_mm;
        w.player.vel_y_mm = 0;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert!(w.citadel_raid.shortcuts[0].unlocked);

        // Settle cleanly onto ground before opening Vault Chest 0, breaching Balcony 0, and awakening Iron Pagoda Boss
        for _ in 0..45 {
            w.step(PlayerIntent::default());
        }
        let ch0 = w.citadel_raid.chests[0];
        w.player.x_mm = ch0.x_mm;
        w.player.z_mm = ch0.z_mm;
        w.player.elevation_mm = ch0.y_mm;
        w.player.vel_y_mm = 0;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert!(w.citadel_raid.chests[0].opened);

        let b2 = w.citadel_raid.balconies[2];
        w.player.x_mm = b2.x_mm;
        w.player.z_mm = b2.z_mm;
        w.player.elevation_mm = b2.y_mm;
        w.player.vel_y_mm = 0;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert!(w.citadel_raid.balconies[2].collapsed);

        let ipb = w.citadel_raid.iron_pagoda_boss;
        w.player.x_mm = ipb.x_mm;
        w.player.z_mm = ipb.z_mm;
        w.player.elevation_mm = ipb.y_mm;
        w.player.vel_y_mm = 0;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert!(w.citadel_raid.iron_pagoda_boss.awakened);
        let boss_hp_before = w.citadel_raid.iron_pagoda_boss.hp;
        w.player.vel_y_mm = 0;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert!(w.citadel_raid.iron_pagoda_boss.hp < boss_hp_before);

        // 7. M73 Convoy Boarding via [V] when Docking
        let cid = 0usize;
        w.empire_transit.convoys[cid].status = crate::empire_transit::ConvoyStatus::Docking;
        let anchor = w.empire_transit.convoys[cid].anchor_region;
        w.active_region = anchor;
        w.player.x_mm = w.empire_transit.convoys[cid].local_x_mm;
        w.player.z_mm = w.empire_transit.convoys[cid].local_z_mm;
        w.player.elevation_mm = 0;
        let passages_before = w.empire_transit.convoy_passages_taken;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert_eq!(w.empire_transit.convoy_passages_taken, passages_before + 1);

        // 8. M110 Story Choice reducer mutates story_ledger, living_campaign & outer_bosses_crypts
        w.step(PlayerIntent {
            story_choice: Some(StoryChoiceIntent {
                encounter_idx: 0,
                choice_idx: 0,
                outcome: StoryOutcomeKind::M105Ch1CulinaryOath,
                reputation_delta: 35,
            }),
            ..Default::default()
        });
        assert_eq!(w.story_ledger.choices_made_total, 1);
        assert_eq!(w.story_ledger.total_reputation_delta, 35);
        assert!(w.living_campaign.biopic.chapters[0].started);
        assert!(w.living_campaign.biopic.chapters[0].objective_counts[0] >= 1);

        w.step(PlayerIntent {
            story_choice: Some(StoryChoiceIntent {
                encounter_idx: 1,
                choice_idx: 2,
                outcome: StoryOutcomeKind::M106JianmenBearOpen,
                reputation_delta: 40,
            }),
            ..Default::default()
        });
        let j_idx = w
            .outer_bosses_crypts
            .index_for_region(WorldRegionId::JianmenPass)
            .unwrap();
        assert!(w.outer_bosses_crypts.crypts[usize::from(j_idx)].discovered);
    }

    #[test]
    fn m49_narrative_exam_spatial_v_triggers_scores_rewards_and_persists_deterministically() {
        let content = ContentRegistry::default();
        let mut w = SimWorld::new(4900, 256, 24, &content);

        // 1. Walk to Qinghe Qixia Academy lotus gazebo (`NarrativeExamVenue::QixiaScholarPavilion`)
        let (gx, gz) = NarrativeExamVenue::QixiaScholarPavilion.anchor_mm();
        w.player.x_mm = gx;
        w.player.z_mm = gz;
        w.player.elevation_mm = w.scene.terrain_height_at(gx, gz, 20_000).0;
        w.player.vel_y_mm = 0;
        w.player.on_rooftop = false;
        let prompt = w
            .nearby_interact_prompt()
            .expect("Qixia Scholar Pavilion must expose [V] NarrativeExam prompt");
        assert!(
            prompt.1.contains("科举策试"),
            "unexpected prompt: {}",
            prompt.1
        );

        // 2. Sit first exam via live [V] -> passes 6/8 (Jinshi), grants first-visit stipend + title rep
        let wen0 = w.hero_build.copper_wen;
        let fame0 = w.biopic.reputation_fame;
        let hash0 = w.state_hash();
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert_eq!(w.narrative_exam.exams_completed, 1);
        assert_eq!(w.narrative_exam.passed_count(), 6);
        assert_eq!(w.narrative_exam.title(), NarrativeExamTitle::Jinshi);
        assert!(w.hero_build.copper_wen > wen0);
        assert!(w.biopic.reputation_fame > fame0);
        assert_ne!(w.state_hash(), hash0);

        // 3. Repeat sitting at same venue without advancing story/biopic must not print infinite money
        let wen_after_1 = w.hero_build.copper_wen;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert_eq!(w.narrative_exam.exams_completed, 2);
        assert_eq!(w.hero_build.copper_wen, wen_after_1);

        // 4. Advance story oath & re-sit at Yuelu Academy -> upgrades to 8/8 Zhuangyuan!
        w.step(PlayerIntent {
            story_choice: Some(StoryChoiceIntent {
                encounter_idx: 0,
                choice_idx: 0,
                outcome: StoryOutcomeKind::M105Ch1CulinaryOath,
                reputation_delta: 35,
            }),
            ..Default::default()
        });
        w.travel_to_region(WorldRegionId::HengshanYuelu);
        let (yx, yz) = NarrativeExamVenue::YueluAcademyHall.anchor_mm();
        w.player.x_mm = yx;
        w.player.z_mm = yz;
        w.player.elevation_mm = w.scene.terrain_height_at(yx, yz, 45_000).0;
        w.player.vel_y_mm = 0;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert_eq!(w.narrative_exam.passed_count(), 8);
        assert_eq!(w.narrative_exam.latest_score_bps, 10_000);
        assert_eq!(w.narrative_exam.title(), NarrativeExamTitle::Zhuangyuan);
        assert!(w.hero_build.copper_wen > wen_after_1);

        // 5. Save v2 round-trip preserves exact M49 NarrativeExam state & StateHash
        let snap = w.export_world_save_v2();
        let mut fresh = SimWorld::new(4900, 256, 24, &content);
        fresh.apply_save_snapshot(&snap).expect("load v2");
        assert_eq!(fresh.narrative_exam, w.narrative_exam);
    }

    #[test]
    fn adv04_input_buffer_coyote_time_and_local_hitstop_are_deterministic_with_zero_double_fire() {
        let content = ContentRegistry::default();

        // 1. Jump buffer (pressed 4 ticks before action_ticks ends -> fires on exact tick 0, clears cleanly)
        let mut w = SimWorld::new(404, 256, 24, &content);
        w.player.x_mm = -4_300;
        w.player.z_mm = 6_450;
        w.player.action_ticks = 4;
        w.step(PlayerIntent {
            jump_pressed: true,
            ..Default::default()
        });
        assert_eq!(w.player.vel_y_mm, 0, "must not jump while action_ticks > 0");
        assert_eq!(w.player.jump_buffer_ticks, INPUT_BUFFER_TICKS);
        for _ in 0..3 {
            w.step(PlayerIntent::default());
            assert_eq!(w.player.vel_y_mm, 0);
        }
        // Tick 0 of eligibility (`action_ticks == 0`)
        w.step(PlayerIntent::default());
        assert!(w.player.vel_y_mm > 0, "buffered jump must fire on tick 0");
        assert_eq!(
            w.player.jump_buffer_ticks, 0,
            "buffer must clear immediately"
        );
        assert_eq!(w.player.air_jumps_used, 0);
        // Next tick must NOT double-fire an air jump
        w.step(PlayerIntent::default());
        assert_eq!(w.player.air_jumps_used, 0, "zero double-fire on next tick");

        // Negative control: jump pressed 8 ticks early (> INPUT_BUFFER_TICKS=6) expires cleanly
        let mut w_exp = SimWorld::new(404, 256, 24, &content);
        w_exp.player.action_ticks = 8;
        w_exp.step(PlayerIntent {
            jump_pressed: true,
            ..Default::default()
        });
        for _ in 0..9 {
            w_exp.step(PlayerIntent::default());
        }
        assert_eq!(
            w_exp.player.vel_y_mm, 0,
            "expired jump buffer must not fire"
        );

        // 1b. Pre-landing jump buffer (pressed while falling with air jumps spent -> fires on tick 0 of landing)
        let mut w_land = SimWorld::new(404, 256, 24, &content);
        let land_ground_y = w_land.player.elevation_mm;
        w_land.player.elevation_mm = land_ground_y + 450;
        w_land.player.vel_y_mm = -6_000;
        w_land.player.air_jumps_used = w_land.computed_stats.qinggong.max_air_jumps;
        w_land.player.jumped_from_ground = true;
        w_land.player.coyote_ticks = 0;
        w_land.player.active_building = None;
        w_land.step(PlayerIntent {
            jump_pressed: true,
            ..Default::default()
        });
        assert!(
            w_land.player.vel_y_mm <= 0,
            "pre-landing jump press must buffer instead of jumping mid-air"
        );
        assert_eq!(w_land.player.jump_buffer_ticks, INPUT_BUFFER_TICKS);
        let mut pre_land_fired = false;
        for _ in 0..6 {
            w_land.step(PlayerIntent::default());
            if w_land.player.vel_y_mm > 0 {
                pre_land_fired = true;
                assert_eq!(w_land.player.jump_buffer_ticks, 0);
                assert_eq!(w_land.player.air_jumps_used, 0);
                break;
            }
        }
        assert!(
            pre_land_fired,
            "pre-landing buffered jump must fire on exact tick 0 of landing"
        );
        w_land.step(PlayerIntent::default());
        assert_eq!(
            w_land.player.air_jumps_used, 0,
            "zero double-fire after pre-landing buffered jump"
        );

        // 2. Dash buffer (pressed 4 ticks before dash_cd reaches 0 -> fires on exact tick 0)
        let mut wd = SimWorld::new(404, 256, 24, &content);
        wd.player.dash_cd = 5; // decrements to 4 at start of first step
        wd.step(PlayerIntent {
            dash_pressed: true,
            ..Default::default()
        });
        assert_eq!(wd.player.dash_ticks, 0);
        assert_eq!(wd.player.dash_buffer_ticks, INPUT_BUFFER_TICKS);
        for _ in 0..3 {
            wd.step(PlayerIntent::default());
            assert_eq!(wd.player.dash_ticks, 0);
        }
        wd.step(PlayerIntent::default());
        assert!(
            wd.player.dash_ticks > 0,
            "buffered dash must fire on tick 0"
        );
        assert_eq!(wd.player.dash_buffer_ticks, 0);

        // 3. Attack buffer (trigger release 4 ticks before action_ticks recovery ends -> fires once)
        let mut wa = SimWorld::new(404, 256, 24, &content);
        wa.player.action_ticks = 6;
        wa.player.cancel_tick_gate = 0;
        wa.step(PlayerIntent {
            trigger_held: true,
            ..Default::default()
        }); // action_ticks 6 -> 5, charging = true
        let casts_before = wa.skill_casts_total;
        wa.step(PlayerIntent {
            trigger_held: false,
            ..Default::default()
        }); // action_ticks 5 -> 4, buffered!
        assert_eq!(wa.skill_casts_total, casts_before);
        assert_eq!(wa.player.attack_buffer_ticks, INPUT_BUFFER_TICKS);
        for _ in 0..4 {
            wa.step(PlayerIntent::default());
            assert_eq!(wa.skill_casts_total, casts_before);
        }
        wa.step(PlayerIntent::default());
        assert_eq!(
            wa.skill_casts_total,
            casts_before + 1,
            "buffered attack must fire on exact tick 0 of eligibility"
        );
        assert_eq!(wa.player.attack_buffer_ticks, 0);
        wa.step(PlayerIntent::default());
        assert_eq!(wa.skill_casts_total, casts_before + 1, "zero double-fire");

        // 4. Ledge coyote time: walk off Qinghe rooftop, jump 4 ticks later -> grounded jump (`air_jumps_used == 0`)
        let mut wc = SimWorld::new(404, 256, 24, &content);
        let roof_edge = wc
            .scene
            .buildings
            .iter()
            .find_map(|b| {
                let cx = (b.min_x + b.max_x) / 2;
                let cz = (b.min_z + b.max_z) / 2;
                let (_, ry, _) = wc.scene.rooftop_surface_at(cx, cz, 20_000)?;
                let out_x = b.max_x + 900;
                if ry >= 3_000
                    && wc.scene.rooftop_surface_at(out_x, cz, ry).is_none()
                    && wc.scene.terrain_height_at(out_x, cz, ry).0 + 1_500 < ry
                {
                    Some((cx, cz, ry, out_x))
                } else {
                    None
                }
            })
            .expect("Qinghe must have a walkable rooftop with drop-off edge");
        wc.player.x_mm = roof_edge.0;
        wc.player.z_mm = roof_edge.1;
        wc.player.elevation_mm = roof_edge.2;
        wc.player.on_rooftop = true;
        wc.player.active_building = None;
        wc.step(PlayerIntent::default()); // establish grounded state (`coyote_ticks = 6`)
        assert_eq!(wc.player.coyote_ticks, COYOTE_TIME_TICKS);
        // Step off the roof edge without jumping
        wc.player.x_mm = roof_edge.3;
        wc.player.on_rooftop = false;
        for _ in 0..4 {
            wc.step(PlayerIntent::default());
        }
        assert!(wc.player.coyote_ticks > 0);
        wc.step(PlayerIntent {
            jump_pressed: true,
            ..Default::default()
        });
        assert!(wc.player.vel_y_mm > 0, "coyote jump must launch upward");
        assert_eq!(
            wc.player.air_jumps_used, 0,
            "coyote jump must be a grounded jump (`air_jumps_used == 0`)"
        );
        assert_eq!(wc.player.coyote_ticks, 0);

        // Negative control: airborne via jump strictly disables coyote time (`air_jumps_used == 1`)
        let mut wj = SimWorld::new(404, 256, 24, &content);
        wj.step(PlayerIntent {
            jump_pressed: true,
            ..Default::default()
        });
        assert!(wj.player.jumped_from_ground);
        assert_eq!(wj.player.coyote_ticks, 0);
        wj.step(PlayerIntent {
            jump_pressed: true,
            ..Default::default()
        });
        assert_eq!(
            wj.player.air_jumps_used, 1,
            "second jump after jumping from ground must spend an air jump, never coyote"
        );

        // 5. Local-only hitstop: boats, solar clock, and input buffers stay live while hero combat stays frozen
        let mut wh = SimWorld::new(404, 256, 24, &content);
        wh.hitstop_ticks = 4;
        let boat0_x_before = wh.cruising_boats[0].x_mm;
        let solar_before = wh.solar_hour_bps;
        let hero_x_before = wh.player.x_mm;
        for i in 0..4u8 {
            wh.step(PlayerIntent {
                move_x: 1_000,
                jump_pressed: i == 2,
                ..Default::default()
            });
            assert_eq!(
                wh.player.x_mm, hero_x_before,
                "combatant position stays frozen during hitstop"
            );
        }
        assert_ne!(
            wh.cruising_boats[0].x_mm, boat0_x_before,
            "ambient canal boats must keep gliding during melee hitstop"
        );
        assert!(
            wh.solar_hour_bps > solar_before,
            "ambient solar clock must stay live during melee hitstop"
        );
        assert_eq!(
            wh.player.jump_buffer_ticks, INPUT_BUFFER_TICKS,
            "input buffer must capture jump pressed during melee hitstop"
        );
        wh.step(PlayerIntent::default());
        assert!(
            wh.player.vel_y_mm > 0,
            "buffered jump captured during hitstop must fire on tick 0 after hitstop ends"
        );
    }

    #[test]
    fn t1_walkable_m102_cutaway_interiors_elevate_collide_and_dismount_warhorses() {
        let content = ContentRegistry::default();
        let mut w = SimWorld::new(501, 256, 24, &content);
        w.travel_to_region(WorldRegionId::JingdezhenKiln);
        let spec = jianghu_world::build_macro_city_interior(WorldRegionId::JingdezhenKiln)
            .expect("JingdezhenKiln must have an M102 cutaway interior");
        let ext_door = spec
            .doorways
            .iter()
            .find(|d| d.from_room_id.is_none())
            .expect("exterior doorway");
        let r0 = &spec.rooms[0];

        // Mount warhorse outside the South doorway and try riding in through the doorway
        w.player.x_mm = ext_door.center_x_mm;
        w.player.z_mm = ext_door.center_z_mm + 2_200;
        w.player.elevation_mm = w.scene.ground_height_mm(w.player.x_mm, w.player.z_mm);
        w.player.is_indoors = false;
        assert!(w.toggle_warhorse_mount(), "must mount warhorse outdoors");
        let horse_idx = w.player.mounted_horse_idx.expect("mounted");

        // Ride North through the open exterior doorway into Room 0
        for _ in 0..45 {
            w.step(PlayerIntent {
                move_z: -1_000,
                ..Default::default()
            });
            if w.player.is_indoors {
                break;
            }
        }
        assert!(
            w.player.is_indoors,
            "walking through M102 cutaway doorway must enter indoors (pos={}, {})",
            w.player.x_mm, w.player.z_mm
        );
        assert_eq!(w.player.room_name_zh, r0.role.label_zh());
        assert_eq!(
            w.player.elevation_mm, r0.floor_y_mm,
            "player must stand flush on raised flagship plinth floor_y_mm (zero sinking)"
        );
        assert_eq!(
            w.player.mounted_horse_idx, None,
            "warhorse must dismount automatically upon crossing into M102 cutaway interior"
        );
        assert!(
            !r0.contains_point_mm(
                w.horse_mounts[usize::from(horse_idx)].x_mm,
                w.horse_mounts[usize::from(horse_idx)].z_mm
            ),
            "dismounted warhorse must remain parked outside the interior room"
        );
        assert!(
            !w.toggle_warhorse_mount(),
            "mounting a warhorse inside an M102 cutaway hall must be refused"
        );

        // Walking West into the solid perimeter wall must stop cleanly without clipping out
        for _ in 0..120 {
            w.step(PlayerIntent {
                move_x: -1_000,
                ..Default::default()
            });
        }
        assert!(
            w.player.x_mm >= r0.min_x_mm + PLAYER_RADIUS_MM - 20,
            "M102 cutaway west wall must stop player inside room (x={}, min_x={})",
            w.player.x_mm,
            r0.min_x_mm
        );
    }

    #[test]
    fn t2_outer_secret_crypt_spawns_in_room0_collides_advances_and_clears_on_travel() {
        let content = ContentRegistry::default();
        let mut w = SimWorld::new(502, 256, 24, &content);
        let pairs = outer_boss_crypt_specs();
        let j_idx = pairs
            .iter()
            .position(|p| p.region == WorldRegionId::JingdezhenKiln)
            .expect("JingdezhenKiln M106 pair") as u8;
        let cspec = &pairs[usize::from(j_idx)].crypt;
        let layout = jianghu_world::outer_bosses_crypts::build_outer_crypt_walk_layout(cspec);

        w.travel_to_region(WorldRegionId::JingdezhenKiln);
        w.step(PlayerIntent {
            outer_boss_crypt_action: Some(OuterBossCryptIntent::DiscoverCrypt(j_idx)),
            ..Default::default()
        });
        w.step(PlayerIntent {
            outer_boss_crypt_action: Some(OuterBossCryptIntent::EnterCrypt(j_idx)),
            ..Default::default()
        });
        assert_eq!(w.outer_bosses_crypts.active_crypt_idx, Some(j_idx));
        let (sx, sy, sz) = layout.spawn_point_mm();
        assert_eq!(
            (w.player.x_mm, w.player.elevation_mm, w.player.z_mm),
            (sx, sy, sz)
        );
        assert!(sz < cspec.entrance_z_mm - 4_000);
        assert!(w.player.is_indoors);

        // Attempt to walk West through the subterranean Room 0 stone wall -> blocked cleanly!
        for _ in 0..90 {
            w.step(PlayerIntent {
                move_x: -1_000,
                ..Default::default()
            });
        }
        assert!(
            layout.is_walkable(w.player.x_mm, w.player.z_mm, PLAYER_RADIUS_MM),
            "player must stay strictly inside walkable crypt bounds"
        );
        assert!(w.player.x_mm >= layout.rooms[0].min_x_mm + PLAYER_RADIUS_MM);

        // AdvanceCryptRoom moves player cleanly into Room 1 center
        w.step(PlayerIntent {
            outer_boss_crypt_action: Some(OuterBossCryptIntent::AdvanceCryptRoom),
            ..Default::default()
        });
        assert_eq!(w.outer_bosses_crypts.active_crypt_room_idx, 1);
        let (r1x, r1y, r1z) = layout.room_center_mm(1).expect("Room 1");
        assert_eq!(
            (w.player.x_mm, w.player.elevation_mm, w.player.z_mm),
            (r1x, r1y, r1z)
        );

        // Region travel cleanly clears subterranean crypt & tomb state (zero cross-region leak!)
        w.active_tomb.active_inside = true;
        w.travel_to_region(WorldRegionId::QingheTown);
        assert_eq!(w.outer_bosses_crypts.active_crypt_idx, None);
        assert_eq!(w.outer_bosses_crypts.active_crypt_room_idx, 0);
        assert!(!w.active_tomb.active_inside);
        assert_eq!(w.active_region, WorldRegionId::QingheTown);
    }

    #[test]
    fn t4_warhorse_travel_dismount_grounding_and_playable_west_lake_skiff_free_helm() {
        let content = ContentRegistry::default();
        let mut w = SimWorld::new(504, 256, 24, &content);

        // 1. Mount warhorse, ride onto `翠溪石桥` (`z=95 m`, `y=290 mm`), dismount -> grounded at 290 mm
        w.player.x_mm = 0;
        w.player.z_mm = 95_000;
        w.player.elevation_mm = w.scene.ground_height_mm(0, 95_000);
        assert_eq!(
            w.player.elevation_mm,
            jianghu_world::settlement::CREEK_BRIDGE_DECK_Y_MM
        );
        assert!(w.toggle_warhorse_mount());
        let hi = w.player.mounted_horse_idx.expect("mounted on bridge");
        w.step(PlayerIntent::default());
        assert_eq!(w.horse_mounts[usize::from(hi)].y_mm, 290);

        // Travel while mounted cleanly dismounts and leaves unmounted horse grounded at 290 mm
        w.travel_to_region(WorldRegionId::LinanWestLake);
        assert_eq!(w.player.mounted_horse_idx, None);
        assert_eq!(w.horse_ground_y_mm(usize::from(hi)), 290);

        // 2. Board West Lake pleasure skiff at West Pier, wait for gangplank fold, then steer freely with WASD
        w.player.x_mm = jianghu_world::linan::PIER_X;
        w.player.z_mm = jianghu_world::linan::PIER_GATE_Z - 400;
        w.player.elevation_mm = jianghu_world::linan::PIER.top;
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert!(w.festivals.west_pier.engaged());
        // Walk aboard & fold gangplank with zero WASD
        for _ in 0..420 {
            w.step(PlayerIntent::default());
            if matches!(
                w.festivals.west_pier,
                crate::festivals::WestPier::Sailing { elapsed, .. }
                    if elapsed >= jianghu_world::linan::FOLD_TICKS
            ) {
                break;
            }
        }
        assert!(
            matches!(
                w.festivals.west_pier,
                crate::festivals::WestPier::Sailing { elapsed, .. }
                    if elapsed >= jianghu_world::linan::FOLD_TICKS
            ),
            "must reach open-water sailing state"
        );
        assert!(
            !w.skiff_helm.active,
            "free-helm stays inactive until WASD input"
        );

        // Hold West-Northwest WASD to take the helm and sail freely across West Lake
        let start_pos = (w.player.x_mm, w.player.z_mm);
        for _ in 0..140 {
            w.step(PlayerIntent {
                move_x: -1_000,
                move_z: -600,
                ..Default::default()
            });
            assert!(
                crate::festivals::WestPier::is_skiff_water_clear(w.player.x_mm, w.player.z_mm),
                "free-steered skiff must stay strictly within navigable West Lake water ({}, {})",
                w.player.x_mm,
                w.player.z_mm
            );
        }
        assert!(w.skiff_helm.active);
        assert!(
            w.player.x_mm < start_pos.0 - 2_000,
            "WASD free-helm must actually steer the skiff westward across the lake"
        );

        // Press [V] to return to pier, moor, unfold gangplank, and disembark cleanly onto Su Causeway
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert!(w.skiff_helm.returning_to_berth);
        for _ in 0..900 {
            w.step(PlayerIntent::default());
            if !w.festivals.west_pier.engaged() {
                break;
            }
        }
        assert!(
            !w.festivals.west_pier.engaged(),
            "[V] return from free-helm must moor and disembark cleanly"
        );
        assert!(!w.skiff_helm.active);
        assert_eq!(w.festivals.boat_ride.rides_completed, 1);
    }

    #[test]
    fn t5_overland_crossing_from_qinghe_to_suzhou_updates_active_region_and_campaign_immediately() {
        let content = ContentRegistry::default();
        let mut w = SimWorld::new(505, 256, 24, &content);
        assert_eq!(w.active_region, WorldRegionId::QingheTown);

        // Position just north of Suzhou border (`z = 108_000`) on Open Road and ride south across border
        w.player.x_mm = 0;
        w.player.z_mm = 106_500;
        w.player.elevation_mm = w.scene.ground_height_mm(0, 106_500);
        assert!(w.toggle_warhorse_mount());
        for _ in 0..40 {
            w.step(PlayerIntent {
                move_z: 1_000,
                ..Default::default()
            });
            if w.active_region == WorldRegionId::SuzhouPeachTerrace {
                break;
            }
        }
        assert_eq!(
            w.active_region,
            WorldRegionId::SuzhouPeachTerrace,
            "riding overland across z=108m must switch sim.active_region to SuzhouPeachTerrace"
        );
        assert!(
            w.log.iter().any(|j| {
                j.text.contains("踏入新境")
                    && j.text.contains(WorldRegionId::SuzhouPeachTerrace.name_zh())
            }),
            "overland arrival must record Suzhou transition in journal"
        );
        // Riding back north across z=108m switches active_region smoothly back to QingheTown
        for _ in 0..50 {
            w.step(PlayerIntent {
                move_z: -1_000,
                ..Default::default()
            });
            if w.active_region == WorldRegionId::QingheTown {
                break;
            }
        }
        assert_eq!(
            w.active_region,
            WorldRegionId::QingheTown,
            "riding back north across z=108m must switch active_region back to QingheTown"
        );
    }

    #[test]
    fn hongqiao_walk_off_has_zero_elevation_dead_zone_hover() {
        let content = ContentRegistry::default();
        let mut w = SimWorld::new(513, 256, 24, &content);

        // 1. Walk & sprint South across Hongqiao arch bridge (`z = 11.25..20.15 m`) onto flat road (`z = 20..24 m`)
        w.player.x_mm = -4_400;
        w.player.z_mm = 15_700;
        w.player.elevation_mm = w.scene.ground_height_mm(-4_400, 15_700);
        w.player.vel_y_mm = 0;
        assert!(
            w.player.elevation_mm >= 1_600,
            "expected Hongqiao crown >= 1600 mm"
        );

        let mut dead_zone_frames = 0u32;
        let mut flat_road_frames = 0u32;
        for _ in 0..160 {
            w.step(PlayerIntent {
                move_z: 1_000,
                ..Default::default()
            });
            let ground_y = w.scene.ground_height_mm(w.player.x_mm, w.player.z_mm);
            let gap_mm = w.player.elevation_mm - ground_y;
            if w.player.z_mm > 20_150 {
                assert_eq!(ground_y, 0, "flat south road past Hongqiao must be 0 mm");
                if (161..=220).contains(&gap_mm) {
                    dead_zone_frames += 1;
                }
                assert_eq!(
                    w.player.elevation_mm, 0,
                    "hero hovered +{gap_mm} mm off flat road at z={} after stepping off Hongqiao",
                    w.player.z_mm
                );
                flat_road_frames += 1;
                if w.player.z_mm >= 24_000 {
                    break;
                }
            }
        }
        assert_eq!(
            dead_zone_frames, 0,
            "zero frames may linger in the (160, 220] mm dead zone"
        );
        assert!(
            flat_road_frames >= 20,
            "must reach and traverse flat road z = 20..24 m (got {flat_road_frames} frames, z={})",
            w.player.z_mm
        );
        assert_eq!(w.player.elevation_mm, 0);

        // 2. Direct regression control across the exact former `(160, 220] mm` dead zone (`191 mm` & endpoints)
        for &hover_mm in &[161, 191, 220] {
            w.player.x_mm = -4_400;
            w.player.z_mm = 22_000;
            w.player.elevation_mm = hover_mm;
            w.player.vel_y_mm = 0;
            w.step(PlayerIntent::default());
            assert_eq!(
                w.player.elevation_mm, 0,
                "former dead-zone hover {hover_mm} mm must snap cleanly to 0 mm on flat road"
            );
        }
    }

    #[test]
    fn mot01_wall_blocked_hero_and_warhorse_advance_zero_stride_phase_and_pivot_brake() {
        let content = ContentRegistry::default();
        let mut w = SimWorld::new(601, 256, 24, &content);

        // 1. Place hero in an open plaza (`(-4_400, 24_000)`) and verify fixed-point acceleration ramp
        //    (no 1-tick `0 -> 6,800 mm/s` velocity snap!) plus `> 115°` 8-tick pivot-plant braking.
        w.player.x_mm = -4_400;
        w.player.z_mm = 24_000;
        w.player.elevation_mm = w.scene.ground_height_mm(-4_400, 24_000);
        w.player.vel_x_mm = 0;
        w.player.vel_z_mm = 0;
        w.step(PlayerIntent {
            move_z: 1_000,
            ..Default::default()
        });
        assert!(
            w.player.vel_z_mm > 0 && w.player.vel_z_mm < 6_000,
            "M2 on-foot tick-1 acceleration must launch below full sprint (< 6,000 mm/s), never snap to 6,800: got {}",
            w.player.vel_z_mm
        );
        for _ in 0..20 {
            w.step(PlayerIntent {
                move_z: 1_000,
                ..Default::default()
            });
        }
        assert!(
            w.player.vel_z_mm >= 6_500,
            "hero must reach full sprint after ~16 ticks: got {}",
            w.player.vel_z_mm
        );
        // Command a 180° reversal -> must arm 8-tick pivot-plant brake instead of 1-tick `-6,800` flip!
        w.step(PlayerIntent {
            move_z: -1_000,
            ..Default::default()
        });
        assert!(
            w.player.pivot_brake_ticks >= 7 && w.player.vel_z_mm >= 0,
            "180° sprint reversal must engage 8-tick pivot-plant braking without 1-tick sign flip (ticks={}, vz={})",
            w.player.pivot_brake_ticks,
            w.player.vel_z_mm
        );

        // 2. MOT-01 Wall-contact test (on foot inside Jingdezhen M102 room against West solid wall):
        //    once flush against the wall (`Δs_world == 0`), `player.anim_phase` advances by EXACTLY `0`!
        w.travel_to_region(WorldRegionId::JingdezhenKiln);
        let spec = jianghu_world::build_macro_city_interior(WorldRegionId::JingdezhenKiln)
            .expect("JingdezhenKiln M102 spec");
        let r0 = &spec.rooms[0];
        w.player.x_mm = r0.min_x_mm + PLAYER_RADIUS_MM + 40;
        w.player.z_mm = (r0.min_z_mm + r0.max_z_mm) / 2;
        w.player.elevation_mm = r0.floor_y_mm;
        for _ in 0..12 {
            w.step(PlayerIntent {
                move_x: -1_000,
                ..Default::default()
            });
        }
        let wall_x = w.player.x_mm;
        let phase_at_wall = w.player.anim_phase;
        for _ in 0..30 {
            w.step(PlayerIntent {
                move_x: -1_000,
                ..Default::default()
            });
            assert_eq!(w.player.x_mm, wall_x);
            assert_eq!(
                w.player.vel_x_mm, 0,
                "post-collision velocity must be 0 when blocked by solid wall"
            );
            assert_eq!(
                w.player.anim_phase, phase_at_wall,
                "MOT-01 violated: player.anim_phase advanced while blocked against wall (Δs == 0)"
            );
        }

        // 3. MOT-01 Mounted warhorse wall-contact test: `horse.gallop_phase_u16` advances by `0` when blocked!
        w.travel_to_region(WorldRegionId::QingheTown);
        let wall = w
            .scene
            .walls
            .iter()
            .find(|wl| wl.floor_level == 0 && !wl.is_stone_parapet && (wl.max_z - wl.min_z) > 2_000)
            .cloned()
            .expect("exterior ground-floor wall");
        w.player.x_mm = wall.max_x + PLAYER_RADIUS_MM + 30;
        w.player.z_mm = (wall.min_z + wall.max_z) / 2;
        w.player.elevation_mm = w.scene.ground_height_mm(w.player.x_mm, w.player.z_mm);
        w.player.active_building = None;
        w.player.is_indoors = false;
        assert!(w.toggle_warhorse_mount());
        let hi = usize::from(w.player.mounted_horse_idx.expect("mounted"));
        for _ in 0..16 {
            w.step(PlayerIntent {
                move_x: -1_000,
                ..Default::default()
            });
        }
        let hx_blocked = w.player.x_mm;
        let gphase_blocked = w.horse_mounts[hi].gallop_phase_u16;
        for _ in 0..20 {
            w.step(PlayerIntent {
                move_x: -1_000,
                ..Default::default()
            });
            if w.player.x_mm == hx_blocked && w.player.z_mm == (wall.min_z + wall.max_z) / 2 {
                assert_eq!(
                    w.horse_mounts[hi].gallop_phase_u16, gphase_blocked,
                    "MOT-01 violated: warhorse gallop_phase_u16 advanced while blocked (Δs == 0)"
                );
            }
        }
    }

    #[test]
    fn mot02_angular_yaw_rate_has_zero_single_tick_snaps_above_22_degrees() {
        let content = ContentRegistry::default();
        let mut w = SimWorld::new(602, 512, 64, &content);
        // 22 degrees in u16 full-circle units (`65_536 * 22 / 360 = 4_004`).
        const MAX_SINGLE_TICK_YAW_U16: u16 = 4_004;

        w.player.x_mm = 0;
        w.player.z_mm = 42_000;
        w.player.elevation_mm = w.scene.ground_height_mm(0, 42_000);
        assert!(w.toggle_warhorse_mount());
        let hi = usize::from(w.player.mounted_horse_idx.expect("mounted"));

        for tick in 0..240u32 {
            let prev_hero_yaw = w.player.yaw_u16;
            let prev_horse_yaw = w.horse_mounts[hi].yaw_u16;
            let prev_t0_yaws: Vec<u16> = w.agents.yaw_u16[..w.agents.tier0_count].to_vec();
            let prev_t1_yaws: Vec<u16> =
                w.agents.yaw_u16[w.agents.tier0_count..w.agents.tier1_end].to_vec();
            let prev_cit_yaws: Vec<u16> = w
                .life_sim
                .regional_citizens
                .iter()
                .map(|c| c.yaw_u16)
                .collect();
            let prev_road_yaws: Vec<u16> =
                w.open_road.travelers.iter().map(|t| t.yaw_u16).collect();
            let prev_comp_yaws: [u16; 3] = [
                w.companion_squad.members[0].yaw_u16,
                w.companion_squad.members[1].yaw_u16,
                w.companion_squad.members[2].yaw_u16,
            ];

            // Aggressively whip stick 180° every 45 ticks at full gallop to stress angular rate caps!
            let (mx, mz) = match (tick / 45) % 4 {
                0 => (0, 1_000),
                1 => (0, -1_000),
                2 => (1_000, 0),
                _ => (-1_000, 0),
            };
            w.step(PlayerIntent {
                move_x: mx,
                move_z: mz,
                ..Default::default()
            });

            let yaw_delta = |a: u16, b: u16| (b.wrapping_sub(a) as i16).unsigned_abs();
            assert!(
                yaw_delta(prev_hero_yaw, w.player.yaw_u16) <= MAX_SINGLE_TICK_YAW_U16,
                "Hero snapped yaw > 22° in 1 tick at t={tick}: Δ={}",
                yaw_delta(prev_hero_yaw, w.player.yaw_u16)
            );
            assert!(
                yaw_delta(prev_horse_yaw, w.horse_mounts[hi].yaw_u16) <= MAX_SINGLE_TICK_YAW_U16,
                "Warhorse snapped yaw > 22° in 1 tick at t={tick}: Δ={}",
                yaw_delta(prev_horse_yaw, w.horse_mounts[hi].yaw_u16)
            );
            for (i, &py) in prev_t0_yaws.iter().enumerate() {
                if w.agents.ai_state[i] != AI_DEAD {
                    assert!(
                        yaw_delta(py, w.agents.yaw_u16[i]) <= MAX_SINGLE_TICK_YAW_U16,
                        "Tier-0 agent #{i} snapped yaw > 22° in 1 tick at t={tick}: Δ={}",
                        yaw_delta(py, w.agents.yaw_u16[i])
                    );
                }
            }
            for (k, &py) in prev_t1_yaws.iter().enumerate() {
                let idx = w.agents.tier0_count + k;
                assert!(
                    yaw_delta(py, w.agents.yaw_u16[idx]) <= MAX_SINGLE_TICK_YAW_U16,
                    "Tier-1 district agent #{idx} snapped yaw > 22° in 1 tick at t={tick}: Δ={}",
                    yaw_delta(py, w.agents.yaw_u16[idx])
                );
            }
            for (ci, &py) in prev_cit_yaws.iter().enumerate() {
                assert!(
                    yaw_delta(py, w.life_sim.regional_citizens[ci].yaw_u16)
                        <= MAX_SINGLE_TICK_YAW_U16,
                    "RegionalCitizen #{ci} snapped yaw > 22° in 1 tick at t={tick}"
                );
            }
            for (ti, &py) in prev_road_yaws.iter().enumerate() {
                assert!(
                    yaw_delta(py, w.open_road.travelers[ti].yaw_u16) <= MAX_SINGLE_TICK_YAW_U16,
                    "RoadTraveler #{ti} snapped yaw > 22° in 1 tick at t={tick}"
                );
            }
            for (ci, &py) in prev_comp_yaws.iter().enumerate() {
                assert!(
                    yaw_delta(py, w.companion_squad.members[ci].yaw_u16) <= MAX_SINGLE_TICK_YAW_U16,
                    "Companion #{ci} snapped yaw > 22° in 1 tick at t={tick}"
                );
            }
        }
    }

    #[test]
    fn mot05_galloping_warhorse_parts_aegis_townsfolk_and_open_road_travelers_cleanly() {
        let content = ContentRegistry::default();
        let mut w = SimWorld::new(605, 512, 64, &content);

        // 1. Position two peaceful Tier-0 civilians directly ahead on Qinghe's Hongqiao South Avenue
        //    (`x ≈ -4_400`, `z = 31.0 m` and `z = 38.0 m`) and gallop warhorse South from `z = 21.5 m`!
        let civ_slots: Vec<usize> = (0..w.agents.tier0_count)
            .filter(|&i| {
                w.agents.faction[i] == Faction::Civilian as u8
                    && w.life_sim.resident_for_agent(i).is_none()
            })
            .take(2)
            .collect();
        assert_eq!(civ_slots.len(), 2);
        w.agents.rel_x_mm[civ_slots[0]] = -4_260;
        w.agents.rel_z_mm[civ_slots[0]] = 31_000;
        w.agents.home_x_mm[civ_slots[0]] = -4_260;
        w.agents.home_z_mm[civ_slots[0]] = 31_000;
        w.agents.vel_x_mm[civ_slots[0]] = 0;
        w.agents.vel_z_mm[civ_slots[0]] = 0;

        w.agents.rel_x_mm[civ_slots[1]] = -4_540;
        w.agents.rel_z_mm[civ_slots[1]] = 38_000;
        w.agents.home_x_mm[civ_slots[1]] = -4_540;
        w.agents.home_z_mm[civ_slots[1]] = 38_000;
        w.agents.vel_x_mm[civ_slots[1]] = 0;
        w.agents.vel_z_mm[civ_slots[1]] = 0;
        w.agents.rebuild_tier0_spatial();

        w.player.x_mm = -4_400;
        w.player.z_mm = 21_500;
        w.player.elevation_mm = w.scene.ground_height_mm(-4_400, 21_500);
        w.player.yaw_u16 = 16_384; // due South (+Z)
        assert!(w.toggle_warhorse_mount());
        let hi = usize::from(w.player.mounted_horse_idx.expect("mounted"));
        w.horse_mounts[hi].yaw_u16 = 16_384;

        let yields_before = w.aegis_metrics.ssm_yields_total;
        let mut min_aegis_dist_mm = i64::MAX;
        for _ in 0..180 {
            w.step(PlayerIntent {
                move_z: 1_000,
                ..Default::default()
            });
            for &ci in &civ_slots {
                let dx = i64::from(w.agents.rel_x_mm[ci] - w.player.x_mm);
                let dz = i64::from(w.agents.rel_z_mm[ci] - w.player.z_mm);
                let d = isqrt_u64((dx * dx + dz * dz) as u64) as i64;
                min_aegis_dist_mm = min_aegis_dist_mm.min(d);
            }
            if w.player.z_mm >= 46_000 {
                break;
            }
        }
        assert!(
            w.player.z_mm >= 46_000,
            "warhorse must gallop cleanly down South Avenue past z=46 m, got z={}",
            w.player.z_mm
        );
        assert!(
            w.aegis_metrics.ssm_yields_total > yields_before,
            "AEGIS townsfolk must record >= 1 predictive warhorse yield event"
        );
        assert!(
            min_aegis_dist_mm >= 1_150,
            "MOT-05 failed: galloping warhorse clipped AEGIS civilian (min_dist={min_aegis_dist_mm} mm < 1150 mm)"
        );

        // 2. Station a peaceful OpenRoad traveler right along the Creek Stone Bridge centerline (`(120, 95_000)`)
        //    and gallop South from `z = 76.0 m -> 102.0 m` across `翠溪石桥`!
        let tr_idx = w
            .open_road
            .travelers
            .iter()
            .position(|t| !t.role.is_hostile())
            .expect("peaceful road traveler");
        w.open_road.travelers[tr_idx].x_mm = 120;
        w.open_road.travelers[tr_idx].z_mm = 95_000;
        w.open_road.travelers[tr_idx].home_x_mm = 120;
        w.open_road.travelers[tr_idx].home_z_mm = 95_000;
        w.open_road.travelers[tr_idx].patrol_x_mm = 120;
        w.open_road.travelers[tr_idx].patrol_z_mm = 95_400;

        w.player.x_mm = 0;
        w.player.z_mm = 76_000;
        w.player.elevation_mm = w.scene.ground_height_mm(0, 76_000);
        w.horse_mounts[hi].x_mm = 0;
        w.horse_mounts[hi].z_mm = 76_000;
        w.horse_mounts[hi].yaw_u16 = 16_384;

        let road_yields_before = w.open_road.traveler_yield_events;
        let mut min_road_dist_mm = i64::MAX;
        for _ in 0..180 {
            w.step(PlayerIntent {
                move_z: 1_000,
                ..Default::default()
            });
            let rdx = i64::from(w.open_road.travelers[tr_idx].x_mm - w.player.x_mm);
            let rdz = i64::from(w.open_road.travelers[tr_idx].z_mm - w.player.z_mm);
            let rd = isqrt_u64((rdx * rdx + rdz * rdz) as u64) as i64;
            min_road_dist_mm = min_road_dist_mm.min(rd);
            if w.player.z_mm >= 102_000 {
                break;
            }
        }
        assert!(
            w.player.z_mm >= 102_000,
            "warhorse must gallop cleanly across Creek Stone Bridge past z=102 m, got z={}",
            w.player.z_mm
        );
        assert!(
            w.open_road.traveler_yield_events > road_yields_before,
            "OpenRoad travelers must record >= 1 predictive lateral shoulder-yield event"
        );
        assert!(
            min_road_dist_mm >= 1_150,
            "MOT-05 failed: galloping warhorse clipped OpenRoad traveler (min_dist={min_road_dist_mm} mm < 1150 mm)"
        );
    }

    #[test]
    fn n4_companions_hold_qinggong_escort_formation_across_kilometer_warhorse_gallop() {
        let content = ContentRegistry::default();
        let mut w = SimWorld::new(604, 256, 24, &content);

        // Start at the South Imperial Post-Road continent portal (`(0, 252_000)`) with all 3 companions recruited
        w.player.x_mm = 0;
        w.player.z_mm = 252_000;
        w.player.elevation_mm = w.scene.ground_height_mm(0, 252_000);
        w.player.yaw_u16 = 16_384;
        w.companion_squad
            .recruit_all(0, 252_000, WorldRegionId::QingheTown);
        for m in &mut w.companion_squad.members {
            let (fx, fz) =
                crate::companion_squad::formation_site(m.id, w.companion_squad.order, 0, 252_000);
            m.x_mm = fx;
            m.z_mm = fz;
        }
        assert!(w.toggle_warhorse_mount());
        let hi = usize::from(w.player.mounted_horse_idx.expect("mounted"));
        w.horse_mounts[hi].yaw_u16 = 16_384;
        w.set_horizon_landmark_pin(Some(WorldRegionId::WuchangYellowCrane));
        w.horizon_nav.pathfollow_engaged = true;

        // Gallop > 1.0 km South at full `16.5 m/s` Imperial Post-Road highway gallop (`4,300` ticks)
        let mut max_single_tick_comp_step_mm = 0i64;
        for _ in 0..4_300 {
            let prev_c: [(i32, i32); 3] = [
                (
                    w.companion_squad.members[0].x_mm,
                    w.companion_squad.members[0].z_mm,
                ),
                (
                    w.companion_squad.members[1].x_mm,
                    w.companion_squad.members[1].z_mm,
                ),
                (
                    w.companion_squad.members[2].x_mm,
                    w.companion_squad.members[2].z_mm,
                ),
            ];
            w.step(PlayerIntent::default());
            for (ci, &(px0, pz0)) in prev_c.iter().enumerate() {
                let m = &w.companion_squad.members[ci];
                let step_d = isqrt_u64(
                    (i64::from(m.x_mm - px0).pow(2) + i64::from(m.z_mm - pz0).pow(2)) as u64,
                ) as i64;
                max_single_tick_comp_step_mm = max_single_tick_comp_step_mm.max(step_d);
            }
        }

        let net_dist_mm = isqrt_u64(
            (i64::from(w.player.x_mm).pow(2) + i64::from(w.player.z_mm - 252_000).pow(2)) as u64,
        );
        assert!(
            net_dist_mm >= 1_050_000,
            "warhorse must cover > 1.0 km overland on Imperial Post-Road, got {net_dist_mm} mm (pos=({}, {}))",
            w.player.x_mm,
            w.player.z_mm
        );
        assert!(
            max_single_tick_comp_step_mm <= 400,
            "companions must sprint smoothly via qinggong with zero teleport pops (max step={max_single_tick_comp_step_mm} mm)"
        );
        for m in &w.companion_squad.members {
            let d_hero = isqrt_u64(
                (i64::from(m.x_mm - w.player.x_mm).pow(2)
                    + i64::from(m.z_mm - w.player.z_mm).pow(2)) as u64,
            ) as i64;
            assert!(
                d_hero <= 6_500,
                "companion {:?} fell out of mounted-escort formation after 1 km gallop: dist={d_hero} mm",
                m.id
            );
        }
    }

    #[test]
    fn b8_horizon_nav_state_routes_and_pursues_from_qinghe_to_wuchang_with_wasd_override() {
        let content = ContentRegistry::default();
        let run = || {
            let mut w = SimWorld::new(608, 256, 24, &content);
            // Verify unpinned world hash matches a clean world (`0` hash bytes when `active_target.is_none()`)
            let unpinned_hash = w.state_hash();
            assert_eq!(w.horizon_nav.active_target, None);

            // Place hero at Qinghe Town canonical anchor `(0, 6_000)`, mount warhorse, and pin `WuchangYellowCrane (-400_000, 1_750_000)`!
            w.player.x_mm = 0;
            w.player.z_mm = 6_000;
            w.player.elevation_mm = w.scene.ground_height_mm(0, 6_000);
            assert!(w.toggle_warhorse_mount());

            w.step(PlayerIntent {
                pin_horizon_landmark: Some(Some(WorldRegionId::WuchangYellowCrane)),
                toggle_horizon_pathfollow: true,
                ..Default::default()
            });
            assert_eq!(
                w.horizon_nav.active_target,
                Some(WorldRegionId::WuchangYellowCrane)
            );
            assert!(w.horizon_nav.pathfollow_engaged);
            assert!(
                w.horizon_nav.waypoints_mm.len() >= 12,
                "W6-1 ContinentWaygraph route from Qinghe (0, 6_000) to Wuchang must include hub bridges + spur highway waypoints, got {}",
                w.horizon_nav.waypoints_mm.len()
            );
            assert!(
                w.horizon_route_bridge_crossings() >= 2,
                "route must cross Hongqiao + Creek Bridge (+ continent stone-arch river bridges), got {}",
                w.horizon_route_bridge_crossings()
            );
            assert!(
                w.horizon_nav.remaining_dist_mm > 1_700_000,
                "initial remaining distance must exceed 1.7 km, got {}",
                w.horizon_nav.remaining_dist_mm
            );
            assert_ne!(w.state_hash(), unpinned_hash);

            // Verify W6-1 spur highway post-road recognition gives 16.5 m/s boost along Wuchang spur
            let spur_wp = w.horizon_nav.waypoints_mm[w.horizon_nav.waypoints_mm.len() / 2];
            assert!(
                imperial_road_distance_mm(spur_wp.0, spur_wp.1) <= 8_000,
                "mid-route Wuchang spur waypoint {:?} must register on W6-1 imperial spur highway (d={} mm)",
                spur_wp,
                imperial_road_distance_mm(spur_wp.0, spur_wp.1)
            );

            // Verify instant manual WASD override disengages pathfollow while keeping landmark pinned
            w.step(PlayerIntent {
                move_x: -500,
                ..Default::default()
            });
            assert!(
                !w.horizon_nav.pathfollow_engaged,
                "manual WASD input must immediately disengage horizon pathfollow"
            );
            assert_eq!(
                w.horizon_nav.active_target,
                Some(WorldRegionId::WuchangYellowCrane)
            );

            // Re-engage autonomous pursuit and ride 100% physically (zero teleports!) all the way to Wuchang Yellow Crane!
            w.step(PlayerIntent {
                toggle_horizon_pathfollow: true,
                ..Default::default()
            });
            assert!(w.horizon_nav.pathfollow_engaged);

            let mut crossed_hongqiao = false;
            let mut crossed_creek_bridge = false;
            let mut unbridged_river_ticks = 0u32;
            let mut max_tick_step_mm = 0i64;
            for _ in 0..9_500 {
                let prev = (w.player.x_mm, w.player.z_mm);
                w.step(PlayerIntent::default());
                let step_mm = isqrt_u64(
                    (i64::from(w.player.x_mm - prev.0).pow(2)
                        + i64::from(w.player.z_mm - prev.1).pow(2)) as u64,
                ) as i64;
                max_tick_step_mm = max_tick_step_mm.max(step_mm);
                if (12_000..=19_500).contains(&w.player.z_mm) {
                    crossed_hongqiao = true;
                }
                if (91_700..=98_500).contains(&w.player.z_mm) {
                    crossed_creek_bridge = true;
                }
                if w.player.x_mm.abs() > 248_000 || w.player.z_mm.abs() > 248_000 {
                    let xm = w.player.x_mm as f32 * 0.001;
                    let zm = w.player.z_mm as f32 * 0.001;
                    if jianghu_world::macro_expansion_pad_elev(xm, zm).is_none()
                        && !w.scene.is_on_continent_bridge(
                            w.player.x_mm,
                            w.player.z_mm,
                            PLAYER_RADIUS_MM,
                        )
                    {
                        let geo = jianghu_world::sample_song_macro_geology(
                            w.scene.seed,
                            xm.round() as i32,
                            zm.round() as i32,
                        );
                        if geo.is_water {
                            unbridged_river_ticks += 1;
                        }
                    }
                }
                if !w.horizon_nav.pathfollow_engaged
                    && w.active_region == WorldRegionId::WuchangYellowCrane
                {
                    break;
                }
            }

            assert!(
                crossed_hongqiao,
                "route from Qinghe north bank (0, 6_000) must physically cross Hongqiao Rainbow Bridge"
            );
            assert!(
                crossed_creek_bridge,
                "route must physically cross Open-Road Creek Stone Bridge (z ≈ 95.1 m)"
            );
            assert_eq!(
                unbridged_river_ticks, 0,
                "W6-1 spur/bridge pursuit must incur 0 unbridged river collisions"
            );
            assert!(
                max_tick_step_mm <= 320,
                "zero teleports permitted during 1.8 km overland pursuit (max tick step={max_tick_step_mm} mm)"
            );
            assert_eq!(
                w.active_region,
                WorldRegionId::WuchangYellowCrane,
                "must arrive overland inside WuchangYellowCrane (ended at ({}, {}), region={:?})",
                w.player.x_mm,
                w.player.z_mm,
                w.active_region
            );
            let wuchang_gate =
                HorizonNavState::region_target_center_mm(WorldRegionId::WuchangYellowCrane);
            let d_wuchang = isqrt_u64(
                (i64::from(w.player.x_mm - wuchang_gate.0).pow(2)
                    + i64::from(w.player.z_mm - wuchang_gate.1).pow(2)) as u64,
            );
            assert!(
                d_wuchang <= 12_000,
                "must halt right at Wuchang Yellow Crane approach plaza gate {:?}, dist={d_wuchang} mm",
                wuchang_gate
            );
            w.state_hash()
        };
        assert_eq!(
            run(),
            run(),
            "HorizonNavState pursuit must be 100% bit-exact deterministic"
        );
    }

    #[test]
    fn m2_on_foot_corner_cut_and_balanced_stop_keep_shop_and_pier_approaches_crisp() {
        let content = ContentRegistry::default();

        // 1. Qinghe Long Street `KeyS -> KeyD -> KeyW` 90° stall cut must stay <= 116 mm/tick
        //    and finish squarely inside `in_shop_front()` (zero ice-skate overshoot!).
        let mut q = SimWorld::new(42, 100_000, 96, &content);
        let step_checked = |w: &mut SimWorld, mx: i16, mz: i16| {
            let a = (w.player.x_mm, w.player.z_mm);
            w.step(PlayerIntent {
                move_x: mx,
                move_z: mz,
                ..Default::default()
            });
            let b = (w.player.x_mm, w.player.z_mm);
            let d2 = a.0.abs_diff(b.0).pow(2) + a.1.abs_diff(b.1).pow(2);
            assert!(
                d2 <= 116 * 116,
                "on-foot tick step exceeded 116 mm during corner cut: {a:?} -> {b:?}"
            );
        };
        for _ in 0..22 {
            if q.player.z_mm >= jianghu_world::qinghe::STREET_Z {
                break;
            }
            step_checked(&mut q, 0, 1_000);
        }
        for _ in 0..260 {
            if q.player.x_mm >= jianghu_world::qinghe::X - 98 {
                break;
            }
            step_checked(&mut q, 1_000, 0);
        }
        for _ in 0..24 {
            if q.player.z_mm <= 6_425 {
                break;
            }
            step_checked(&mut q, 0, -1_000);
        }
        step_checked(&mut q, 0, 0);
        assert!(
            q.in_shop_front(),
            "90° stall cut must land squarely inside in_shop_front(), got ({}, {})",
            q.player.x_mm,
            q.player.z_mm
        );

        // 2. Lin'an West Lake 124-tick West pier walk + neutral stop must stay within 20 mm of the
        //    pre-momentum 124-tick travel (`linan::X - 124 * 114`) so `pier_step` alignment still
        //    completes in the exact same 4 ticks (zero frame drift on boarding gangway shots!).
        let mut l = SimWorld::new(42, 1_200, 96, &content);
        l.step(PlayerIntent {
            travel_region: Some(WorldRegionId::LinanWestLake as u8),
            ..Default::default()
        });
        for _ in 0..124 {
            l.step(PlayerIntent {
                move_x: -1_000,
                ..Default::default()
            });
        }
        for _ in 0..16 {
            l.step(PlayerIntent::default());
        }
        let baseline_x = jianghu_world::linan::X - 124 * 114;
        let drift_from_baseline = (l.player.x_mm - baseline_x).abs();
        let pier_err = (l.player.x_mm - jianghu_world::linan::PIER_X).abs();
        let pier_align_ticks = (pier_err + jianghu_world::linan::PIER_STEP_MM - 1)
            / jianghu_world::linan::PIER_STEP_MM;
        assert!(
            drift_from_baseline <= 20 && pier_align_ticks <= 4,
            "balanced on-foot start/stop must match baseline pier alignment (<= 20 mm drift, <= 4 ticks), got drift={drift_from_baseline} mm, pier_err={pier_err} mm ({pier_align_ticks} ticks)"
        );
    }

    #[test]
    fn w7_simworld_unifies_supply_chain_3d_npc_nav_2f_inn_desiring_and_determinism() {
        let content = ContentRegistry::default();
        let mut wa = SimWorld::new(7_777, 512, 96, &content);
        let mut wb = SimWorld::new(7_777, 512, 96, &content);

        // 1. Live supply-chain coupling, Tick-0 3D poses & doorway-valid routes, indoor dwellings & carriers
        assert!(wa.gastronomy.supply_chain_coupled);
        assert!(wa.porter_carriers.len() >= 4);
        assert!(
            wa.porter_carriers
                .iter()
                .any(|c| c.carrier_kind == crate::supply_chain::CarrierKind::FootPorter)
        );
        assert!(
            wa.porter_carriers
                .iter()
                .any(|c| c.carrier_kind == crate::supply_chain::CarrierKind::SanitationCarrier)
        );
        assert!(
            wa.porter_carriers
                .iter()
                .all(|c| wa.life_sim.resident_for_agent(c.agent_idx).is_none())
        );
        assert!(
            wa.life_sim
                .households
                .iter()
                .all(|h| h.home_building_id.is_some())
        );
        for r in &wa.life_sim.residents {
            let ai = r.agent_idx;
            let expected_b = wa
                .scene
                .building_containing(wa.agents.rel_x_mm[ai], wa.agents.rel_z_mm[ai])
                .map(|b| u16::from(b.id));
            assert_eq!(
                wa.agents.agent_active_building(ai),
                expected_b,
                "Tick-0 resident {} must have synced active_building",
                r.name_zh
            );
            if !r.is_confectioner()
                && (expected_b.is_some()
                    || matches!(
                        r.target_venue,
                        crate::life_sim::TownVenue::HousingWest
                            | crate::life_sim::TownVenue::HousingEast
                            | crate::life_sim::TownVenue::PublicBathhouse
                            | crate::life_sim::TownVenue::WatermillGranary
                            | crate::life_sim::TownVenue::TextileWorkshop
                            | crate::life_sim::TownVenue::WaziTheater
                            | crate::life_sim::TownVenue::WinehouseInn2F
                    ))
            {
                assert!(
                    !r.nav_path.is_empty(),
                    "Tick-0 indoor/cutaway resident {} must start with a doorway-valid 3D nav_path",
                    r.name_zh
                );
            }
        }

        // 2. Step both worlds identically across 600 ticks (shichen & 90-tick desiring sync + 180-tick ontology sync)
        for _ in 0..600 {
            wa.step(PlayerIntent::default());
            wb.step(PlayerIntent::default());
        }
        assert_eq!(
            wa.state_hash(),
            wb.state_hash(),
            "Wave-7 unified SimWorld must remain bit-exact deterministic"
        );
        assert!(wa.desiring_steps_total >= 6);
        assert!(wa.npc_nav.paths_planned_total > 0);
        assert_eq!(wa.ontology_supply.total_bullwhip_overshoots, 0);
        assert!(wa.ontology_supply.total_crafted_finished > 0);

        // 3. Autonomous 2F stair ascent via REAL `SimWorld::step` ticks (zero manual x += 45!):
        //    Trigger nighttime bedtime so `朱行商` (bound to `WinehouseInn2F`) autonomously walks
        //    through `清河酒楼`'s doorway, climbs `StairDef`, and reaches `floor_level == 1, elev >= 3_450`!
        let (guest_ri, guest_agent) = wa
            .life_sim
            .residents
            .iter()
            .enumerate()
            .find(|(_, r)| r.home_venue == crate::life_sim::TownVenue::WinehouseInn2F)
            .map(|(ri, r)| (ri, r.agent_idx))
            .expect("2F inn guest");
        // Station `朱行商` outside `清河酒楼` main south doorway apron & advance to night (`shichen 10`)
        wa.agents.rel_x_mm[guest_agent] = -3_500;
        wa.agents.rel_z_mm[guest_agent] = 2_600;
        wa.agents.vel_x_mm[guest_agent] = 0;
        wa.agents.vel_z_mm[guest_agent] = 0;
        wa.agents.sync_agent_3d_pose(guest_agent, &wa.scene);
        wa.life_sim.residents[guest_ri].dwell_ticks = 0;
        wa.life_sim.residents[guest_ri].wp_idx = wa.life_sim.residents[guest_ri].wp_len;
        wa.life_sim.residents[guest_ri].nav_path = crate::npc_nav::NpcPath3d::default();
        wa.set_solar_clock(1, 0.85);
        let mut reached_2f = false;
        for _ in 0..2_400 {
            wa.step(PlayerIntent::default());
            if wa.agents.agent_floor_level(guest_agent) == 1
                && wa.agents.agent_elevation_mm(guest_agent) >= 3_450
                && wa.agents.agent_active_building(guest_agent) == Some(0)
            {
                reached_2f = true;
                break;
            }
        }
        assert!(
            reached_2f,
            "朱行商 must autonomously enter 清河酒楼 and climb stairs to 2F via real SimWorld::step (pos=({},{}), floor={}, elev={}, bldg={:?}, goal={:?}, wp={}/{})",
            wa.agents.rel_x_mm[guest_agent],
            wa.agents.rel_z_mm[guest_agent],
            wa.agents.agent_floor_level(guest_agent),
            wa.agents.agent_elevation_mm(guest_agent),
            wa.agents.agent_active_building(guest_agent),
            wa.life_sim.residents[guest_ri].goal,
            wa.life_sim.residents[guest_ri].nav_path.idx,
            wa.life_sim.residents[guest_ri].nav_path.len,
        );
        assert!(wa.npc_nav.stair_transitions_total >= 1);
    }

    #[test]
    fn w7b_wildlife_spawns_and_patrols_stay_strictly_outside_all_buildings() {
        let content = ContentRegistry::default();
        let mut w = SimWorld::new(7_702, 512, 96, &content);

        // 1. At Tick 0, every wildling must spawn >= 4.0 m outside every Qinghe building & farmhouse
        //    and strictly off the urban market avenue (`x in -64..64 m, z in 2.0..10.5 m`).
        let mut wildling_indices = Vec::new();
        let mut violations = Vec::new();
        for i in 0..w.agents.tier0_count {
            let fac = Faction::from_u8(w.agents.faction[i]);
            if !fac.is_wildling() {
                continue;
            }
            wildling_indices.push(i);
            let x = w.agents.rel_x_mm[i];
            let z = w.agents.rel_z_mm[i];
            if w.agents.agent_active_building(i).is_some()
                || point_near_any_building(&w.scene, x, z, 4_000)
                || ((-64_000..=64_000).contains(&x) && (2_000..=10_500).contains(&z))
            {
                violations.push(format!("wildling {i} ({fac:?}) at ({x},{z})"));
            }
        }
        assert!(
            violations.is_empty(),
            "wildlings spawned within 4.0 m of building/farmhouse or on urban street: {}",
            violations.join("; ")
        );
        assert!(
            wildling_indices.len() >= 25,
            "expected full Qinghe wildlife roster, got {}",
            wildling_indices.len()
        );

        // 2. Adversarially test a fleeing deer right beside `清泉混堂` doorway — hard exclusion must
        //    keep it strictly outside the building footprint!
        let deer_idx = wildling_indices
            .iter()
            .copied()
            .find(|&i| Faction::from_u8(w.agents.faction[i]) == Faction::WildlingDeer)
            .expect("sika deer");
        w.agents.rel_x_mm[deer_idx] = -20_800;
        w.agents.rel_z_mm[deer_idx] = 42_500; // right outside 清泉混堂 south door (`z=41_600`)
        w.agents.ai_state[deer_idx] = AI_FLEE;

        // 3. Simulate 1,800 live ticks and assert ZERO wildlings ever step inside any building!
        for tick in 0..1_800u32 {
            w.step(PlayerIntent::default());
            for &i in &wildling_indices {
                let x = w.agents.rel_x_mm[i];
                let z = w.agents.rel_z_mm[i];
                assert!(
                    w.scene.building_containing(x, z).is_none()
                        && w.agents.agent_active_building(i).is_none(),
                    "tick {tick}: wildling {i} ({:?}) entered a building footprint at ({x},{z})",
                    Faction::from_u8(w.agents.faction[i])
                );
            }
        }
    }

    #[test]
    fn w7b_staggered_need_cadence_ticks_latrine_and_theater_within_60s_living_day_tour() {
        let content = ContentRegistry::default();
        let mut w = SimWorld::new(42, 512, 96, &content);
        // Simulate 60.0s @ 30fps (1,800 frames × 2 sim substeps = 3,600 ticks, solar 0.24 -> 0.79)
        for frame in 0..1_800u32 {
            let solar = 0.24 + (0.55 * (frame as f32 / 1_800.0));
            w.set_solar_clock(1, solar);
            w.step(PlayerIntent::default());
            w.step(PlayerIntent::default());
        }
        assert_eq!(w.life_sim.total_street_relief_violations, 0);
        assert!(
            w.life_sim.total_toiletry_visits_live >= 1,
            "staggered bladder cadence must produce >= 1 live latrine visit during 60s day tour, got {}",
            w.life_sim.total_toiletry_visits_live
        );
        assert!(
            w.life_sim.total_theater_visits_live >= 1,
            "staggered leisure cadence must produce >= 1 live theater visit during 60s day tour, got {}",
            w.life_sim.total_theater_visits_live
        );
        assert!(
            w.life_sim.total_baths_taken_live >= 1,
            "staggered hygiene cadence must produce >= 1 live bathhouse visit during 60s day tour, got {}",
            w.life_sim.total_baths_taken_live
        );
    }

    #[test]
    fn w8_multiday_living_world_zero_deadlocks_baths_and_daily_meals() {
        let content = ContentRegistry::default();
        let mut w = SimWorld::new(8_102, 512, 96, &content);
        let mut day1_meals = 0u64;
        let mut day4_meals = 0u64;

        let total_copper = |world: &SimWorld| -> u64 {
            world
                .life_sim
                .residents
                .iter()
                .map(|r| u64::from(r.copper_wen))
                .sum::<u64>()
                + world
                    .life_sim
                    .households
                    .iter()
                    .map(|h| u64::from(h.shared_savings_wen))
                    .sum::<u64>()
                + u64::from(world.life_sim.yamen_tax_treasury_wen)
                + u64::from(world.gastronomy.guild_kitchen_copper)
                + world
                    .supply_chain
                    .treasuries
                    .copper_wen
                    .iter()
                    .map(|&c| u64::from(c))
                    .sum::<u64>()
                + world
                    .porter_carriers
                    .iter()
                    .map(|c| u64::from(c.purse_wen))
                    .sum::<u64>()
        };
        let copper_before = total_copper(&w);

        // 4 full Song days (14,400 ticks, 3,600 ticks/day) + Day 5 midday (1,200 ticks = solar 0.333)
        for t in 0..15_600u32 {
            let day = (t / 3_600) as u16 + 1;
            let solar = (t % 3_600) as f32 / 3_600.0;
            w.set_solar_clock(day, solar);
            w.step(PlayerIntent::default());
            if t == 3_599 {
                day1_meals = w.life_sim.total_meals_bought_live;
            } else if t == 14_399 {
                day4_meals = w.life_sim.total_meals_bought_live;
            }
        }

        // 1. ODY-S2: No town-wide circadian sleep deadlock at Day 5 midday!
        let awake_day5 = w
            .life_sim
            .residents
            .iter()
            .filter(|r| {
                !matches!(
                    r.goal,
                    crate::life_sim::LiveActivityGoal::SleepingIndoors
                        | crate::life_sim::LiveActivityGoal::InnLodging
                )
            })
            .count();
        assert!(
            awake_day5 >= 24,
            "Day 5 midday must have >= 24/32 residents awake & active, got only {awake_day5}/32"
        );
        assert!(
            day4_meals > day1_meals + 10,
            "meals must keep rising across Days 1..4 (day1={day1_meals}, day4={day4_meals})"
        );
        // 2. ODY-S4 + L1..L3: Live baths, latrine, theater & zero bladder-10000 deadlocks!
        assert!(
            w.life_sim.total_baths_taken_live >= 1,
            "multi-day sim must record >= 1 live bathhouse visit, got 0"
        );
        assert!(
            w.life_sim.total_toiletry_visits_live >= 4,
            "multi-day sim must record ongoing latrine visits, got {}",
            w.life_sim.total_toiletry_visits_live
        );
        assert!(
            w.life_sim.total_theater_visits_live >= 1,
            "multi-day sim must record >= 1 theater visit, got 0"
        );
        assert_eq!(w.life_sim.total_street_relief_violations, 0);
        let bladder_pegged: Vec<String> = w
            .life_sim
            .residents
            .iter()
            .filter(|r| r.bladder_bps >= 10_000)
            .map(|r| {
                format!(
                    "ri={} {} goal={:?} target={:?} wp={}/{} dwell={} pos=({},{})",
                    r.resident_id,
                    r.name_zh,
                    r.goal,
                    r.target_venue,
                    r.wp_idx,
                    r.wp_len,
                    r.dwell_ticks,
                    w.agents.rel_x_mm[r.agent_idx],
                    w.agents.rel_z_mm[r.agent_idx],
                )
            })
            .collect();
        assert!(
            bladder_pegged.is_empty(),
            "no resident should stay deadlocked at bladder_bps=10_000 across 4 days: {:?}",
            bladder_pegged
        );
        // 3. ODY-S5: Physical logistics carriers deliver orders & CanalWharf surplus dispatches!
        assert!(
            w.supply_chain.jobs.total_orders_delivered >= 2,
            "carriers must actively deliver orders across 4 days, got {}",
            w.supply_chain.jobs.total_orders_delivered
        );
        assert_eq!(
            total_copper(&w),
            copper_before,
            "copper currency must remain bit-exact conserved across 4+ days"
        );
    }

    #[test]
    fn w8_tavern_bandits_relocated_wuchang_companion_furniture_clear_and_skiff_crypt_mount_blocked()
    {
        let content = ContentRegistry::default();
        let mut w = SimWorld::new(8_103, 512, 96, &content);

        // 1. ODY-V8: Zero BlackwindBandits spawn inside peaceful `清河酒楼`, and captain title preserved
        let mut captain_found = false;
        for i in 0..w.agents.tier0_count {
            if Faction::from_u8(w.agents.faction[i]) != Faction::BlackwindBandit {
                continue;
            }
            let x = w.agents.rel_x_mm[i];
            let z = w.agents.rel_z_mm[i];
            assert!(
                !((-12_000..=6_000).contains(&x) && (-12_500..=500).contains(&z)),
                "BlackwindBandit {i} must not spawn inside peaceful 清河酒楼 at ({x},{z})"
            );
            if w.agents
                .cold
                .get(&(i as u32))
                .is_some_and(|c| c.title_zh == "黑风铁面头目")
            {
                captain_found = true;
            }
        }
        assert!(
            captain_found,
            "relocated bandit captain 黑风铁面头目 must remain present outdoors"
        );

        // 2. ODY-V16: Warhorse mount blocked & auto-dismounted on West Lake skiff and inside crypts
        w.player.x_mm = 0;
        w.player.z_mm = 7_500;
        w.player.is_indoors = false;
        w.player.active_building = None;
        w.player.floor_level = 0;
        w.player.on_rooftop = false;
        assert!(
            w.toggle_warhorse_mount(),
            "hero outdoors on Qinghe street must be able to mount warhorse"
        );
        assert!(w.player.mounted_horse_idx.is_some());
        // Boarding skiff -> auto-dismount on step and block remount
        w.active_region = WorldRegionId::LinanWestLake;
        w.festivals.boat_ride.boarded_boat_idx = Some(0);
        w.step(PlayerIntent::default());
        assert!(
            w.player.mounted_horse_idx.is_none(),
            "mounted warhorse must auto-dismount when boarded on West Lake skiff"
        );
        assert!(
            !w.toggle_warhorse_mount(),
            "[R] warhorse summon must be blocked aboard West Lake skiff"
        );
        // Entering outer subterranean crypt -> auto-dismount on step and block remount
        w.festivals.boat_ride.boarded_boat_idx = None;
        w.active_region = WorldRegionId::QingheTown;
        assert!(w.toggle_warhorse_mount());
        w.outer_bosses_crypts.active_crypt_idx = Some(0);
        w.step(PlayerIntent::default());
        assert!(
            w.player.mounted_horse_idx.is_none(),
            "mounted warhorse must auto-dismount inside outer subterranean crypt"
        );
        assert!(
            !w.toggle_warhorse_mount(),
            "[R] warhorse summon must be blocked inside outer subterranean crypt"
        );
        w.outer_bosses_crypts.active_crypt_idx = None;

        // 3. ODY-V2: Recruited companions inside Wuchang `内轩书斋` never embed inside solid furniture
        let wuchang = w
            .scene
            .macro_interiors
            .iter()
            .find(|m| m.region == WorldRegionId::WuchangYellowCrane)
            .expect("Wuchang Yellow Crane interior")
            .clone();
        let solid_props: Vec<_> = wuchang
            .props
            .iter()
            .filter(|p| {
                p.is_solid
                    && matches!(
                        p.kind,
                        jianghu_world::PropKind::ScrollBookshelf
                            | jianghu_world::PropKind::GuqinStand
                    )
            })
            .cloned()
            .collect();
        assert!(
            !solid_props.is_empty(),
            "Wuchang interior must contain solid ScrollBookshelf / GuqinStand props"
        );
        w.active_region = WorldRegionId::WuchangYellowCrane;
        let room0 = &wuchang.rooms[0];
        w.player.x_mm = (room0.min_x_mm + room0.max_x_mm) / 2;
        w.player.z_mm = (room0.min_z_mm + room0.max_z_mm) / 2;
        w.player.elevation_mm = room0.floor_y_mm;
        w.player.floor_level = 0;
        for m in &mut w.companion_squad.members {
            m.recruited = true;
        }
        // Adversarially place companions directly onto solid bookshelf/guqin centers
        for (idx, m) in w.companion_squad.members.iter_mut().enumerate() {
            let sp = &solid_props[idx % solid_props.len()];
            m.x_mm = sp.x_mm;
            m.z_mm = sp.z_mm;
        }
        for _ in 0..10 {
            w.step(PlayerIntent::default());
        }
        for m in &w.companion_squad.members {
            for sp in &solid_props {
                let inside = m.x_mm > sp.x_mm - sp.half_w_mm
                    && m.x_mm < sp.x_mm + sp.half_w_mm
                    && m.z_mm > sp.z_mm - sp.half_d_mm
                    && m.z_mm < sp.z_mm + sp.half_d_mm;
                assert!(
                    !inside,
                    "companion {:?} embedded inside Wuchang {:?} at ({},{}) vs prop ({},{})±({},{})",
                    m.id, sp.kind, m.x_mm, m.z_mm, sp.x_mm, sp.z_mm, sp.half_w_mm, sp.half_d_mm
                );
            }
        }
    }

    #[test]
    fn w8_parity_body_physics_identical_for_protagonist_npc_companion_and_outer_citizen() {
        use crate::character_kernel::{
            CharacterBody, CharacterMoveIntent, OUTER_WATER_CLEARANCE_MM, step_character_body,
        };

        let content = ContentRegistry::default();
        let mut w = SimWorld::new(8_601, 1_200, 96, &content);
        let scene = &w.scene;

        // Helper stepping all 4 entity classes through the single `step_character_body` kernel
        // with identical start pose & move intent, asserting bit-exact parity.
        let run_four_classes = |start: (i32, i32, i32, u8, Option<BuildingId>),
                                desired_vel: (i32, i32),
                                steps: usize,
                                outer_region: Option<WorldRegionId>|
         -> [CharacterBody; 4] {
            let mut bodies = [CharacterBody {
                x_mm: start.0,
                z_mm: start.1,
                elevation_mm: start.2,
                vx_mm: desired_vel.0,
                vz_mm: desired_vel.1,
                yaw_u16: 0,
                floor_level: start.3,
                active_building: start.4,
                is_indoors: false,
                anim_state: ANIM_WALK,
                anim_phase: 1_000,
                radius_mm: PLAYER_RADIUS_MM,
            }; 4];
            for b in &mut bodies {
                for _ in 0..steps {
                    let prev = (b.x_mm, b.z_mm);
                    let intent = CharacterMoveIntent {
                        desire_vx_mm: desired_vel.0,
                        desire_vz_mm: desired_vel.1,
                        allow_smooth_door: true,
                        enforce_water_guard: true,
                        enforce_building_exclusion: false,
                        position_pre_integrated: false,
                        outer_region,
                        stride_phase_per_mm: 24,
                        stride_phase_max_inc: 2_800,
                        update_locomotion_gait: true,
                        run_speed_threshold_mm_s: 5_000,
                        ..Default::default()
                    };
                    let _ = step_character_body(b, intent, scene, prev);
                }
            }
            for k in 1..4 {
                assert_eq!(
                    bodies[k], bodies[0],
                    "entity class {k} diverged from protagonist body physics"
                );
            }
            bodies
        };

        // 1. Qinghe doorway into `清河酒楼` (`building_id == 0`) 1F
        let winehouse = scene
            .buildings
            .iter()
            .find(|b| b.id == 0)
            .expect("清河酒楼 building 0");
        let door_prop = scene
            .props
            .iter()
            .find(|p| {
                p.kind == PropKind::DoorLeaf && p.building_id == Some(0) && p.floor_level == 0
            })
            .expect("清河酒楼 1F doorway");
        let door_bodies = run_four_classes(
            (door_prop.x_mm, door_prop.z_mm + 900, 0, 0, None),
            (0, -3_600),
            30,
            Some(WorldRegionId::QingheTown),
        );
        assert_eq!(door_bodies[0].active_building, Some(winehouse.id));
        assert_eq!(door_bodies[0].floor_level, 0);
        assert!(door_bodies[0].is_indoors);
        assert!(door_bodies[0].anim_phase > 1_000);

        // 2. `清河酒楼 2F` stair ascent (from bottom to top of `building_id == 0` stair)
        let stair = scene
            .stairs
            .iter()
            .find(|s| s.building_id == 0 && s.from_floor == 0 && s.to_floor == 1)
            .expect("清河酒楼 1F->2F stair");
        let sx = (stair.min_x + stair.max_x) / 2;
        let sz = (stair.min_z + stair.max_z) / 2;
        let (st_start, st_vel) = match stair.ascend_axis {
            0 => ((stair.min_x + 120, sz), (3_600, 0)),
            1 => ((stair.max_x - 120, sz), (-3_600, 0)),
            2 => ((sx, stair.min_z + 120), (0, 3_600)),
            _ => ((sx, stair.max_z - 120), (0, -3_600)),
        };
        let stair_bodies = run_four_classes(
            (st_start.0, st_start.1, 0, 0, Some(0)),
            st_vel,
            75,
            Some(WorldRegionId::QingheTown),
        );
        assert_eq!(
            stair_bodies[0].floor_level, 1,
            "all 4 classes must ascend to 2F"
        );
        assert!(
            stair_bodies[0].elevation_mm >= 2_500,
            "2F stair elevation must rise above 2.5 m, got {}",
            stair_bodies[0].elevation_mm
        );
        assert!(stair_bodies[0].is_indoors);

        // 3. Wuchang M102 `内轩书斋` solid furniture push-out + `MOT-01` `0` stride when wall-blocked
        let wuchang = scene
            .macro_interiors
            .iter()
            .find(|m| m.region == WorldRegionId::WuchangYellowCrane)
            .expect("Wuchang interior");
        let desk = wuchang
            .props
            .iter()
            .find(|p| {
                p.is_solid && matches!(p.kind, PropKind::ScrollBookshelf | PropKind::GuqinStand)
            })
            .expect("Wuchang solid furniture");
        let room0 = &wuchang.rooms[0];
        let mut furn_body = CharacterBody {
            x_mm: desk.x_mm,
            z_mm: desk.z_mm,
            elevation_mm: room0.floor_y_mm,
            vx_mm: 0,
            vz_mm: 0,
            yaw_u16: 0,
            floor_level: 0,
            active_building: None,
            is_indoors: false,
            anim_state: ANIM_WALK,
            anim_phase: 5_000,
            radius_mm: PLAYER_RADIUS_MM,
        };
        let f_intent = CharacterMoveIntent {
            desire_vx_mm: 0,
            desire_vz_mm: 0,
            allow_smooth_door: true,
            enforce_water_guard: true,
            enforce_building_exclusion: false,
            position_pre_integrated: true,
            outer_region: Some(WorldRegionId::WuchangYellowCrane),
            stride_phase_per_mm: 24,
            stride_phase_max_inc: 2_800,
            update_locomotion_gait: true,
            run_speed_threshold_mm_s: 5_000,
            ..Default::default()
        };
        let f_out = step_character_body(&mut furn_body, f_intent, scene, (desk.x_mm, desk.z_mm));
        assert!(
            f_out.wall_blocked,
            "embedded center on Wuchang furniture must push out"
        );
        assert!(
            furn_body.is_indoors,
            "inside Wuchang M102 room must set unified is_indoors"
        );
        let still_inside = furn_body.x_mm > desk.x_mm - desk.half_w_mm
            && furn_body.x_mm < desk.x_mm + desk.half_w_mm
            && furn_body.z_mm > desk.z_mm - desk.half_d_mm
            && furn_body.z_mm < desk.z_mm + desk.half_d_mm;
        assert!(
            !still_inside,
            "character must be pushed clear of Wuchang furniture"
        );

        // Now push straight into a solid Qinghe exterior wall until flush, then verify `MOT-01`
        // strictly emits `0` stride advance while continuing to push against the wall!
        let solid_wall = scene
            .walls
            .iter()
            .find(|wl| wl.floor_level == 0 && !wl.is_stone_parapet && (wl.max_x - wl.min_x) > 3_000)
            .expect("solid Qinghe wall");
        let wx = (solid_wall.min_x + solid_wall.max_x) / 2;
        let flush_z = solid_wall.max_z + PLAYER_RADIUS_MM;
        let mut wall_body = CharacterBody {
            x_mm: wx,
            z_mm: flush_z,
            elevation_mm: 0,
            vx_mm: 0,
            vz_mm: -3_600,
            yaw_u16: 0,
            floor_level: 0,
            active_building: None,
            is_indoors: false,
            anim_state: ANIM_WALK,
            anim_phase: 7_777,
            radius_mm: PLAYER_RADIUS_MM,
        };
        let wall_intent = CharacterMoveIntent {
            desire_vx_mm: 0,
            desire_vz_mm: -3_600,
            allow_smooth_door: false,
            enforce_water_guard: true,
            enforce_building_exclusion: false,
            position_pre_integrated: false,
            outer_region: Some(WorldRegionId::QingheTown),
            stride_phase_per_mm: 24,
            stride_phase_max_inc: 2_800,
            update_locomotion_gait: true,
            run_speed_threshold_mm_s: 5_000,
            ..Default::default()
        };
        // Settle flush against the solid wall & any nearby corner first
        for _ in 0..8 {
            let prev = (wall_body.x_mm, wall_body.z_mm);
            let _ = step_character_body(&mut wall_body, wall_intent, scene, prev);
        }
        let phase_at_wall = wall_body.anim_phase;
        let prev_at_wall = (wall_body.x_mm, wall_body.z_mm);
        let w_out = step_character_body(&mut wall_body, wall_intent, scene, prev_at_wall);
        assert!(w_out.wall_blocked);
        assert_eq!(w_out.actual_ds_mm, 0);
        assert_eq!(
            wall_body.anim_phase, phase_at_wall,
            "MOT-01: wall-blocked character must have 0 stride advance"
        );
        assert_eq!(wall_body.anim_state, ANIM_IDLE);

        // 4. `GuangzhouFanfang` Pearl River water border (`1_559_000..=1_641_000, 4_602_000..=4_648_000`)
        let gz_start = (1_600_000, 4_602_000 - OUTER_WATER_CLEARANCE_MM);
        let gz_y = scene.ground_height_mm(gz_start.0, gz_start.1);
        let gz_bodies = run_four_classes(
            (gz_start.0, gz_start.1, gz_y, 0, None),
            (0, 3_600),
            20,
            Some(WorldRegionId::GuangzhouFanfang),
        );
        assert!(
            gz_bodies[0].z_mm <= 4_602_000 - OUTER_WATER_CLEARANCE_MM,
            "all 4 classes must stop dry before Guangzhou Pearl River water border, got z={}",
            gz_bodies[0].z_mm
        );
        assert_eq!(
            gz_bodies[0].anim_phase, 1_000,
            "MOT-01: water-blocked characters must have 0 stride advance"
        );

        // 5. Verify live `SimWorld` routes Protagonist, Tier-0 bound resident, Companion, and Outer
        //    Citizen through the same unified elevation & `is_indoors` state.
        w.step(PlayerIntent::default());
        let bound_agent = w.life_sim.residents[0].agent_idx;
        let expected_npc_indoors = w.agents.agent_active_building(bound_agent).is_some()
            || w.scene
                .macro_interior_room_at(
                    w.agents.rel_x_mm[bound_agent],
                    w.agents.rel_z_mm[bound_agent],
                )
                .is_some();
        assert_eq!(
            w.agents.agent_is_indoors(bound_agent),
            expected_npc_indoors,
            "Tier-0 agent is_indoors must stay synced with unified kernel"
        );
        for m in &w.companion_squad.members {
            let expected_comp_y = w.scene.terrain_height_at(m.x_mm, m.z_mm, m.y_mm).0;
            if w.scene.building_containing(m.x_mm, m.z_mm).is_none() {
                assert_eq!(m.y_mm, expected_comp_y);
            }
        }
        assert!(
            w.life_sim
                .regional_citizens
                .iter()
                .all(|c| c.region == WorldRegionId::LinanWestLake
                    || !crate::character_kernel::point_in_outer_water(c.x_mm, c.z_mm, 0)),
            "all non-Lin'an outer citizens stay strictly dry via shared kernel"
        );
    }

    #[test]
    fn w8_parity_civic_verbs_conserve_copper_and_stock_equally_for_protagonist_and_npc() {
        use crate::character_kernel::{
            CharacterNeeds, CivicActionKind, CivicActionStatus, CivicActorMut, execute_civic_action,
        };
        use crate::supply_chain::{SupplyCommodity, SupplyVenueId};

        let content = ContentRegistry::default();

        // A. Direct twin-world exact-parity check across all 7 verbs:
        //    `BatheInTub`, `UseLatrine`, `WashAtWell`, `WatchPerformance`, `BuyApparel`, `EatMeal`, `SleepOnBed`
        let make_needs = || CharacterNeeds {
            hunger_bps: 6_500,
            thirst_bps: 6_000,
            fatigue_bps: 7_200,
            bladder_bps: 8_800,
            leisure_bps: 7_800,
            stress_bps: 5_200,
            hygiene_bps: 3_200,
            health_bps: 7_000,
            warmth_bps: 4_400,
            apparel_wear_bps: 4_000,
            social_bps: 5_000,
            has_winter_cloak: false,
            has_summer_gauze: false,
            needs_handwash: false,
        };

        let mut sc_hero = crate::supply_chain::SupplyChainState::new();
        let mut sc_npc = crate::supply_chain::SupplyChainState::new();
        let mut g_hero = crate::gastronomy::GastronomyState::new();
        let mut g_npc = crate::gastronomy::GastronomyState::new();
        let mut n_hero = make_needs();
        let mut n_npc = make_needs();
        let mut p_hero = 600u32;
        let mut p_npc = 600u32;
        let mut stall_hero = None;
        let mut stall_npc = None;

        let total_copper = |sc: &crate::supply_chain::SupplyChainState,
                            g: &crate::gastronomy::GastronomyState,
                            purse: u32|
         -> u64 {
            sc.treasuries.total_copper() + u64::from(g.guild_kitchen_copper) + u64::from(purse)
        };
        let init_hero_copper = total_copper(&sc_hero, &g_hero, p_hero);
        let init_npc_copper = total_copper(&sc_npc, &g_npc, p_npc);

        let verbs: &[(CivicActionKind, Option<SupplyVenueId>, u8)] = &[
            (
                CivicActionKind::UseLatrine,
                Some(SupplyVenueId::LatrineSanitation),
                0,
            ),
            (CivicActionKind::WashAtWell, None, 0),
            (
                CivicActionKind::BatheInTub,
                Some(SupplyVenueId::PublicBathhouse),
                0,
            ),
            (
                CivicActionKind::WatchPerformance,
                Some(SupplyVenueId::WaziTheater),
                0,
            ),
            (
                CivicActionKind::BuyApparel,
                Some(SupplyVenueId::TextileWorkshop),
                0,
            ),
            (
                CivicActionKind::EatMeal,
                Some(SupplyVenueId::TavernKitchen),
                8,
            ),
            (
                CivicActionKind::SleepOnBed,
                Some(SupplyVenueId::TavernKitchen),
                0,
            ),
        ];

        for &(verb, venue, dish) in verbs {
            let hygiene_before_sleep = n_hero.hygiene_bps;
            let oh = execute_civic_action(
                verb,
                CivicActorMut {
                    needs: &mut n_hero,
                    purse_wen: &mut p_hero,
                    reserved_latrine_stall: &mut stall_hero,
                    is_protagonist: true,
                },
                venue,
                &mut sc_hero,
                &mut g_hero,
                dish,
            );
            let on = execute_civic_action(
                verb,
                CivicActorMut {
                    needs: &mut n_npc,
                    purse_wen: &mut p_npc,
                    reserved_latrine_stall: &mut stall_npc,
                    is_protagonist: false,
                },
                venue,
                &mut sc_npc,
                &mut g_npc,
                dish,
            );
            assert!(
                oh.succeeded() && on.succeeded(),
                "{verb:?} failed: {oh:?} vs {on:?}"
            );
            assert_eq!(
                oh, on,
                "{verb:?} outcome must be identical for protagonist and NPC"
            );
            assert_eq!(
                n_hero, n_npc,
                "{verb:?} CharacterNeeds relief must be bit-exact equal"
            );
            assert_eq!(
                p_hero, p_npc,
                "{verb:?} purse deduction must be bit-exact equal"
            );
            assert_eq!(
                total_copper(&sc_hero, &g_hero, p_hero),
                init_hero_copper,
                "{verb:?} broke protagonist copper conservation"
            );
            assert_eq!(
                total_copper(&sc_npc, &g_npc, p_npc),
                init_npc_copper,
                "{verb:?} broke NPC copper conservation"
            );
            if verb == CivicActionKind::SleepOnBed {
                assert_eq!(
                    n_hero.hygiene_bps, hygiene_before_sleep,
                    "SleepOnBed must NEVER magically restore hygiene"
                );
            }
        }
        // Identical stock & ledger states across both worlds!
        assert_eq!(sc_hero.bathhouse, sc_npc.bathhouse);
        assert_eq!(sc_hero.sanitation, sc_npc.sanitation);
        assert_eq!(sc_hero.venues, sc_npc.venues);
        assert_eq!(sc_hero.treasuries, sc_npc.treasuries);
        assert_eq!(g_hero.dish_stock[8], g_npc.dish_stock[8]);
        assert_eq!(sc_hero.theater_tickets_sold, 1);
        assert_eq!(sc_hero.winter_cloaks_sold, 1);

        // B. Identical stockout & occupancy refusal when boiler / stalls / cloaks are depleted!
        sc_hero.bathhouse.charcoal_units = 0;
        sc_npc.bathhouse.charcoal_units = 0;
        let bh_h = execute_civic_action(
            CivicActionKind::BatheInTub,
            CivicActorMut {
                needs: &mut n_hero,
                purse_wen: &mut p_hero,
                reserved_latrine_stall: &mut stall_hero,
                is_protagonist: true,
            },
            Some(SupplyVenueId::PublicBathhouse),
            &mut sc_hero,
            &mut g_hero,
            0,
        );
        let bh_n = execute_civic_action(
            CivicActionKind::BatheInTub,
            CivicActorMut {
                needs: &mut n_npc,
                purse_wen: &mut p_npc,
                reserved_latrine_stall: &mut stall_npc,
                is_protagonist: false,
            },
            Some(SupplyVenueId::PublicBathhouse),
            &mut sc_npc,
            &mut g_npc,
            0,
        );
        assert_eq!(bh_h.status, CivicActionStatus::StockoutRefused);
        assert_eq!(bh_h, bh_n);
        assert_eq!(n_hero, n_npc);

        sc_hero.sanitation.occupied_stalls_mask = 0b0011_1111;
        sc_npc.sanitation.occupied_stalls_mask = 0b0011_1111;
        let lat_h = execute_civic_action(
            CivicActionKind::UseLatrine,
            CivicActorMut {
                needs: &mut n_hero,
                purse_wen: &mut p_hero,
                reserved_latrine_stall: &mut stall_hero,
                is_protagonist: true,
            },
            Some(SupplyVenueId::LatrineSanitation),
            &mut sc_hero,
            &mut g_hero,
            0,
        );
        let lat_n = execute_civic_action(
            CivicActionKind::UseLatrine,
            CivicActorMut {
                needs: &mut n_npc,
                purse_wen: &mut p_npc,
                reserved_latrine_stall: &mut stall_npc,
                is_protagonist: false,
            },
            Some(SupplyVenueId::LatrineSanitation),
            &mut sc_npc,
            &mut g_npc,
            0,
        );
        assert_eq!(lat_h.status, CivicActionStatus::AllStallsOccupied);
        assert_eq!(lat_h, lat_n);

        // C. Live Protagonist `[V]` interaction at real Qinghe `BathSteamTub` & outer `MacroCivicAnnex`!
        let mut w = SimWorld::new(8_602, 1_200, 96, &content);
        let tub = w
            .scene
            .props
            .iter()
            .find(|p| !p.is_destroyed && p.kind == PropKind::BathSteamTub)
            .cloned()
            .expect("Qinghe BathSteamTub fixture");
        w.player.x_mm = tub.x_mm;
        w.player.z_mm = tub.z_mm + 900;
        w.player.floor_level = tub.floor_level;
        w.player.active_building = tub.building_id;
        w.player_needs.hygiene_bps = 2_500;
        let prompt = w
            .nearby_interact_prompt()
            .expect("[V] prompt at BathSteamTub");
        assert!(
            !prompt.0 && prompt.1.contains("清泉混堂") && prompt.1.contains("沐浴"),
            "unexpected bath prompt: {prompt:?}"
        );
        let coal_before = w.supply_chain.bathhouse.charcoal_units;
        let water_before = w.supply_chain.bathhouse.water_units;
        let soap_before = w.supply_chain.bathhouse.soapberry_units;
        let world_total_copper = |w: &SimWorld| -> u64 {
            w.supply_chain.treasuries.total_copper()
                + u64::from(w.gastronomy.guild_kitchen_copper)
                + u64::from(w.life_sim.yamen_tax_treasury_wen)
                + u64::from(w.hero_build.copper_wen)
                + w.life_sim
                    .residents
                    .iter()
                    .map(|r| u64::from(r.copper_wen))
                    .sum::<u64>()
                + w.life_sim
                    .households
                    .iter()
                    .map(|hh| u64::from(hh.shared_savings_wen))
                    .sum::<u64>()
        };
        let world_copper_before = world_total_copper(&w);
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert_eq!(w.supply_chain.bathhouse.charcoal_units, coal_before - 1);
        assert_eq!(w.supply_chain.bathhouse.water_units, water_before - 2);
        assert_eq!(w.supply_chain.bathhouse.soapberry_units, soap_before - 1);
        assert!(w.player_needs.hygiene_bps >= 6_800);
        // Verify bit-exact world-wide copper conservation across live `[V]` bath + resident ticks!
        assert_eq!(world_copper_before, world_total_copper(&w));

        // Also verify outer-city `MacroCivicAnnex` `[V]` prompt & execution (e.g. Chengdu StoneWell)!
        let annex_well = w
            .scene
            .macro_civic_annexes
            .iter()
            .find_map(|a| {
                a.props
                    .iter()
                    .find(|p| p.kind == PropKind::StoneWell)
                    .map(|p| (a.region, p.x_mm, p.z_mm))
            })
            .expect("outer MacroCivicAnnex StoneWell fixture");
        w.active_region = annex_well.0;
        w.player.x_mm = annex_well.1;
        w.player.z_mm = annex_well.2 + 800;
        w.player.floor_level = 0;
        w.player.active_building = None;
        let annex_prompt = w
            .nearby_interact_prompt()
            .expect("[V] prompt at outer-city MacroCivicAnnex StoneWell");
        assert!(
            !annex_prompt.0 && annex_prompt.1.contains("井台"),
            "unexpected outer annex prompt: {annex_prompt:?}"
        );

        // D. Paid 2F `清河酒楼` InnBed (`28文` conserved -> `客栈卧榻`) vs free `安居坊民居` InnBed (`0文` -> `安居卧榻`)
        let inn_bed_2f = w
            .scene
            .props
            .iter()
            .find(|p| {
                !p.is_destroyed
                    && p.kind == PropKind::InnBed
                    && p.building_id == Some(0)
                    && p.floor_level == 1
            })
            .cloned()
            .expect("Qinghe Winehouse 2F InnBed");
        w.active_region = WorldRegionId::QingheTown;
        w.player.x_mm = inn_bed_2f.x_mm;
        w.player.z_mm = inn_bed_2f.z_mm + 900;
        w.player.floor_level = 1;
        w.player.active_building = Some(0);
        w.open_road.survival.fatigue_bps = 6_000;
        w.player_needs.fatigue_bps = 6_000;
        w.player_needs.hygiene_bps = 4_200;
        let inn_prompt = w
            .nearby_interact_prompt()
            .expect("[V] prompt at 2F Qinghe Winehouse InnBed");
        assert!(
            !inn_prompt.0 && inn_prompt.1.contains("客栈卧榻") && inn_prompt.1.contains("28文"),
            "2F inn bed must prompt paid 客栈卧榻 (28文), got: {inn_prompt:?}"
        );
        let hero_wen_before_inn = w.hero_build.copper_wen;
        let total_before_inn = world_total_copper(&w);
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert_eq!(w.hero_build.copper_wen, hero_wen_before_inn - 28);
        assert_eq!(world_total_copper(&w), total_before_inn);
        assert!(w.player_needs.fatigue_bps <= 3_500);
        assert_eq!(w.player_needs.hygiene_bps, 4_200);

        let home_bed = w
            .scene
            .props
            .iter()
            .find(|p| {
                !p.is_destroyed
                    && p.kind == PropKind::InnBed
                    && p.floor_level == 0
                    && p.building_id.is_some_and(|bid| {
                        w.scene
                            .buildings
                            .iter()
                            .any(|b| b.id == bid && b.name_zh.contains("民居"))
                    })
            })
            .cloned()
            .expect("Qinghe residential 民居 InnBed");
        w.player.x_mm = home_bed.x_mm - 900;
        w.player.z_mm = home_bed.z_mm;
        w.player.floor_level = 0;
        w.player.active_building = home_bed.building_id;
        w.open_road.survival.fatigue_bps = 5_800;
        w.player_needs.fatigue_bps = 5_800;
        let home_prompt = w
            .nearby_interact_prompt()
            .expect("[V] prompt at residential 民居 InnBed");
        assert!(
            !home_prompt.0 && home_prompt.1.contains("安居卧榻") && !home_prompt.1.contains("28文"),
            "residential 民居 bed must prompt free 安居卧榻 (0文), got: {home_prompt:?}"
        );
        let hero_wen_before_home = w.hero_build.copper_wen;
        let total_before_home = world_total_copper(&w);
        w.step(PlayerIntent {
            interact_pressed: true,
            ..Default::default()
        });
        assert_eq!(w.hero_build.copper_wen, hero_wen_before_home);
        assert_eq!(world_total_copper(&w), total_before_home);
        assert!(w.player_needs.fatigue_bps <= 3_300);

        // E. Direct `rest_at_inn()` preserves fresh `open_road.survival.{hunger_bps, thirst_bps}`!
        w.open_road.survival.hunger_bps = 4_321;
        w.open_road.survival.thirst_bps = 5_432;
        w.open_road.survival.fatigue_bps = 6_400;
        assert!(w.rest_at_inn());
        assert_eq!(w.open_road.survival.hunger_bps, 4_321);
        assert_eq!(w.open_road.survival.thirst_bps, 5_432);
        assert_eq!(w.open_road.survival.fatigue_bps, 3_800);

        // Also verify bidirectional `player_needs` <-> `open_road.survival` sync on `EatMeal`!
        w.open_road.survival.hunger_bps = 4_000;
        w.open_road.survival.thirst_bps = 4_000;
        let meal_out = w.execute_player_civic_action(
            CivicActionKind::EatMeal,
            Some(SupplyVenueId::TavernKitchen),
            8,
        );
        assert!(meal_out.succeeded());
        assert_eq!(
            w.open_road.survival.hunger_bps,
            10_000 - w.player_needs.hunger_bps,
            "open_road.survival.hunger_bps must mirror player_needs bidirectionally"
        );
        assert_eq!(
            w.open_road.survival.thirst_bps,
            10_000 - w.player_needs.thirst_bps,
            "open_road.survival.thirst_bps must mirror player_needs bidirectionally"
        );
        assert!(
            w.supply_chain.venues.venue_qty(
                SupplyVenueId::TextileWorkshop,
                SupplyCommodity::WinterCloaks
            ) > 0
        );
    }

    #[test]
    fn w8_parity_weather_umbrella_gating_identical_indoors_crypt_and_mounted() {
        use crate::character_kernel::{CharacterWeatherGear, UMBRELLA_ACTIVE_PRECIP_THRESHOLD_BPS};
        use crate::life_sim::LiveActivityGoal;

        let wet = UMBRELLA_ACTIVE_PRECIP_THRESHOLD_BPS + 2_000;
        let dry = UMBRELLA_ACTIVE_PRECIP_THRESHOLD_BPS - 1;

        // Pure kernel rule parity across all states:
        assert!(CharacterWeatherGear::should_hold_umbrella(
            false, false, false, wet, None
        ));
        assert!(CharacterWeatherGear::should_hold_umbrella(
            false,
            false,
            false,
            wet,
            Some(LiveActivityGoal::Commuting)
        ));
        assert!(!CharacterWeatherGear::should_hold_umbrella(
            false, false, false, dry, None
        ));
        assert!(!CharacterWeatherGear::should_hold_umbrella(
            true, false, false, wet, None
        ));
        assert!(!CharacterWeatherGear::should_hold_umbrella(
            false, true, false, wet, None
        ));
        assert!(!CharacterWeatherGear::should_hold_umbrella(
            false, false, true, wet, None
        ));
        for blocked_goal in [
            LiveActivityGoal::SleepingIndoors,
            LiveActivityGoal::InnLodging,
            LiveActivityGoal::BathingWashing,
            LiveActivityGoal::ToiletryRelief,
        ] {
            assert!(
                !CharacterWeatherGear::should_hold_umbrella(
                    false,
                    false,
                    false,
                    wet,
                    Some(blocked_goal)
                ),
                "umbrella must stay closed during {blocked_goal:?}"
            );
        }

        // Live `SimWorld` 4-class parity (Protagonist, Tier-0 NPC, Companion, Outer Citizen):
        let mut w = SimWorld::new(8_603, 1_200, 96, &ContentRegistry::default());
        // Wave-11 (`V6`): Wet ground alone with zero active precipitation NEVER opens umbrellas!
        w.weather.wetness_bps = 9_800;
        w.weather.precip_bps = 0;
        w.player.is_indoors = false;
        w.player.mounted_horse_idx = None;
        w.active_tomb.active_inside = false;
        w.outer_bosses_crypts.active_crypt_idx = None;
        assert!(!w.player_should_hold_umbrella());
        assert!(!w.companion_should_hold_umbrella(0));
        assert!(!w.agent_should_hold_umbrella(w.life_sim.residents[0].agent_idx));
        assert!(!w.outer_citizen_should_hold_umbrella(0));

        w.weather.precip_bps = wet;
        assert!(w.player_should_hold_umbrella());

        // Indoors -> false for hero, NPC, companion, outer citizen identically
        w.player.is_indoors = true;
        assert!(!w.player_should_hold_umbrella());
        w.player.is_indoors = false;

        // Mounted on warhorse -> false for hero
        w.player.mounted_horse_idx = Some(0);
        assert!(!w.player_should_hold_umbrella());
        w.player.mounted_horse_idx = None;

        // Subterranean tomb & outer crypt -> false for hero & companions identically
        w.active_tomb.active_inside = true;
        assert!(!w.player_should_hold_umbrella());
        assert!(!w.companion_should_hold_umbrella(0));
        w.active_tomb.active_inside = false;
        w.outer_bosses_crypts.active_crypt_idx = Some(0);
        assert!(!w.player_should_hold_umbrella());
        assert!(!w.companion_should_hold_umbrella(0));
        w.outer_bosses_crypts.active_crypt_idx = None;

        // Outdoor companion vs indoor companion
        w.companion_squad.members[0].is_indoors = false;
        assert!(w.companion_should_hold_umbrella(0));
        w.companion_squad.members[0].is_indoors = true;
        assert!(!w.companion_should_hold_umbrella(0));

        // Outdoor Tier-0 NPC vs indoor Tier-0 NPC
        let npc_idx = w.life_sim.residents[0].agent_idx;
        w.life_sim.residents[0].goal = LiveActivityGoal::Commuting;
        w.agents.is_indoors[npc_idx] = false;
        assert!(w.agent_should_hold_umbrella(npc_idx));
        w.agents.is_indoors[npc_idx] = true;
        assert!(!w.agent_should_hold_umbrella(npc_idx));
        w.agents.is_indoors[npc_idx] = false;
        w.life_sim.residents[0].goal = LiveActivityGoal::BathingWashing;
        assert!(!w.agent_should_hold_umbrella(npc_idx));

        // Outdoor Outer Citizen vs indoor/sleeping Outer Citizen
        w.life_sim.regional_citizens[0].is_indoors = false;
        w.life_sim.regional_citizens[0].goal = LiveActivityGoal::WorkingCraft;
        assert!(w.outer_citizen_should_hold_umbrella(0));
        w.life_sim.regional_citizens[0].is_indoors = true;
        assert!(!w.outer_citizen_should_hold_umbrella(0));
        w.life_sim.regional_citizens[0].is_indoors = false;
        w.life_sim.regional_citizens[0].goal = LiveActivityGoal::SleepingIndoors;
        assert!(!w.outer_citizen_should_hold_umbrella(0));
    }

    #[test]
    fn w8_parity_determinism_state_hash_and_zero_float_sqrt() {
        let content = ContentRegistry::default();
        let run = || {
            let mut w = SimWorld::new(8_604, 1_200, 96, &content);
            for t in 0..240u64 {
                let mut intent = PlayerIntent::default();
                if t == 10 {
                    intent.set_weather = Some(2); // rain
                } else if (20..80).contains(&t) {
                    intent.move_x = 1_000;
                } else if t == 100 {
                    let _ = w.execute_player_civic_action(
                        crate::character_kernel::CivicActionKind::WashAtWell,
                        None,
                        0,
                    );
                } else if t == 140 {
                    let _ = w.execute_player_civic_action(
                        crate::character_kernel::CivicActionKind::WatchPerformance,
                        Some(crate::supply_chain::SupplyVenueId::WaziTheater),
                        0,
                    );
                } else if t == 180 {
                    intent.travel_region = Some(WorldRegionId::WuchangYellowCrane as u8);
                } else if (190..230).contains(&t) {
                    intent.move_z = -800;
                }
                w.step(intent);
            }
            w.state_hash()
        };
        assert_eq!(
            run(),
            run(),
            "twin-world parity replay hash must be bit-exact"
        );

        // Static hygiene guard on new `character_kernel.rs` (non-comment code lines):
        // zero `.sqrt()`, `HashMap`, `HashSet`, `f32`, `f64`!
        let src = include_str!("character_kernel.rs");
        for (line_no, raw_line) in src.lines().enumerate() {
            let code = raw_line.split("//").next().unwrap_or("");
            for forbidden in [".sqrt(", "::sqrt(", "HashMap", "HashSet", "f32", "f64"] {
                assert!(
                    !code.contains(forbidden),
                    "character_kernel.rs:{} must stay 100% pure integer & deterministic (found `{forbidden}` in `{code}`)",
                    line_no + 1
                );
            }
        }
    }

    #[test]
    fn w9_sku_parity_48_dishes_herbal_bath_apparel_incense_conserved() {
        use crate::character_kernel::{
            CIVIC_INCENSE_FEE_WEN, CIVIC_SUMMER_GAUZE_WEN, CIVIC_WINTER_CLOAK_WEN,
            CIVIC_WORK_TUNIC_WEN, CharacterNeeds, CivicActionKind, CivicActionStatus,
            CivicActorMut, execute_civic_action, step_character_needs,
        };
        use crate::gastronomy::{DishThermalProfile, SONG_DISH_COUNT, SONG_MENU};
        use crate::life_sim::AmbientWeather;
        use crate::supply_chain::{
            BAMBOO_PAPER_CLEANLINESS_BONUS_BPS, HERBAL_BATH_FATIGUE_BONUS_BPS,
            HERBAL_BATH_HYGIENE_BONUS_BPS, SupplyChainState, SupplyCommodity, SupplyVenueId,
        };

        assert_eq!(SONG_DISH_COUNT, 48);
        assert_eq!(CivicActionKind::ALL.len(), 13);

        // 1. Twin-world Protagonist == NPC exact parity on ALL new Wave-9 verbs & bonuses:
        //    herbal BatheInTub, bamboo-paper UseLatrine, 3-mode BuyApparel, OfferIncense,
        //    BuyHouseholdSku across daily/cultural SKUs, and expanded CraftAtStation!
        let base_needs = || CharacterNeeds {
            hunger_bps: 5_000,
            thirst_bps: 5_500,
            fatigue_bps: 7_400,
            bladder_bps: 8_600,
            leisure_bps: 7_200,
            stress_bps: 6_400,
            hygiene_bps: 2_800,
            health_bps: 8_500,
            warmth_bps: 7_200,
            apparel_wear_bps: 4_200,
            social_bps: 5_000,
            has_winter_cloak: false,
            has_summer_gauze: false,
            needs_handwash: false,
        };

        let mut sc_h = SupplyChainState::new();
        let mut sc_n = SupplyChainState::new();
        let mut g_h = crate::gastronomy::GastronomyState::new();
        let mut g_n = crate::gastronomy::GastronomyState::new();
        let mut nh = base_needs();
        let mut nn = base_needs();
        let mut ph = 900u32;
        let mut pn = 900u32;
        let mut sh = None;
        let mut sn = None;

        let total_c =
            |sc: &SupplyChainState, g: &crate::gastronomy::GastronomyState, p: u32| -> u64 {
                sc.treasuries.total_copper() + u64::from(g.guild_kitchen_copper) + u64::from(p)
            };
        let init_h = total_c(&sc_h, &g_h, ph);
        let init_n = total_c(&sc_n, &g_n, pn);

        // Compare herbal bath vs non-herbal bath relief deltas
        let mut sc_plain = SupplyChainState::new();
        sc_plain.bathhouse.mugwort_herb_units = 0;
        let mut g_plain = crate::gastronomy::GastronomyState::new();
        let mut n_plain = base_needs();
        let mut p_plain = 900u32;
        let mut s_plain = None;
        let out_plain = execute_civic_action(
            CivicActionKind::BatheInTub,
            CivicActorMut {
                needs: &mut n_plain,
                purse_wen: &mut p_plain,
                reserved_latrine_stall: &mut s_plain,
                is_protagonist: true,
            },
            Some(SupplyVenueId::PublicBathhouse),
            &mut sc_plain,
            &mut g_plain,
            0,
        );
        assert!(out_plain.succeeded());

        let herbs_before = sc_h.bathhouse.mugwort_herb_units;
        assert!(herbs_before > 0);
        let bath_h = execute_civic_action(
            CivicActionKind::BatheInTub,
            CivicActorMut {
                needs: &mut nh,
                purse_wen: &mut ph,
                reserved_latrine_stall: &mut sh,
                is_protagonist: true,
            },
            Some(SupplyVenueId::PublicBathhouse),
            &mut sc_h,
            &mut g_h,
            0,
        );
        let bath_n = execute_civic_action(
            CivicActionKind::BatheInTub,
            CivicActorMut {
                needs: &mut nn,
                purse_wen: &mut pn,
                reserved_latrine_stall: &mut sn,
                is_protagonist: false,
            },
            Some(SupplyVenueId::PublicBathhouse),
            &mut sc_n,
            &mut g_n,
            0,
        );
        assert_eq!(bath_h, bath_n);
        assert_eq!(nh, nn);
        assert_eq!(sc_h.bathhouse.mugwort_herb_units, herbs_before - 1);
        assert_eq!(
            nh.hygiene_bps - n_plain.hygiene_bps,
            HERBAL_BATH_HYGIENE_BONUS_BPS,
            "herbal bath must deliver exact HERBAL_BATH_HYGIENE_BONUS_BPS extra hygiene"
        );
        assert_eq!(
            n_plain.fatigue_bps - nh.fatigue_bps,
            HERBAL_BATH_FATIGUE_BONUS_BPS,
            "herbal bath must deliver exact HERBAL_BATH_FATIGUE_BONUS_BPS extra fatigue relief"
        );

        // Bamboo-paper latrine bonus parity
        nh.hygiene_bps = 5_000;
        nn.hygiene_bps = 5_000;
        let paper_before = sc_h.sanitation.bamboo_paper_units;
        assert!(paper_before > 0);
        let lat_h = execute_civic_action(
            CivicActionKind::UseLatrine,
            CivicActorMut {
                needs: &mut nh,
                purse_wen: &mut ph,
                reserved_latrine_stall: &mut sh,
                is_protagonist: true,
            },
            Some(SupplyVenueId::LatrineSanitation),
            &mut sc_h,
            &mut g_h,
            0,
        );
        let lat_n = execute_civic_action(
            CivicActionKind::UseLatrine,
            CivicActorMut {
                needs: &mut nn,
                purse_wen: &mut pn,
                reserved_latrine_stall: &mut sn,
                is_protagonist: false,
            },
            Some(SupplyVenueId::LatrineSanitation),
            &mut sc_n,
            &mut g_n,
            0,
        );
        assert_eq!(lat_h, lat_n);
        assert_eq!(sc_h.sanitation.bamboo_paper_units, paper_before - 1);
        assert_eq!(nh.hygiene_bps, 5_000 + BAMBOO_PAPER_CLEANLINESS_BONUS_BPS);
        assert_eq!(nn.hygiene_bps, nh.hygiene_bps);

        // 3-mode seasonal/work BuyApparel + OfferIncense + BuyHouseholdSku + CraftAtStation parity
        let extra_verbs: &[(CivicActionKind, Option<SupplyVenueId>, u8, u32)] = &[
            (
                CivicActionKind::BuyApparel,
                Some(SupplyVenueId::TextileWorkshop),
                1, // SummerGauze
                CIVIC_SUMMER_GAUZE_WEN,
            ),
            (
                CivicActionKind::BuyApparel,
                Some(SupplyVenueId::TextileWorkshop),
                2, // WorkTunics
                CIVIC_WORK_TUNIC_WEN,
            ),
            (
                CivicActionKind::BuyApparel,
                Some(SupplyVenueId::TextileWorkshop),
                0, // WinterCloaks
                CIVIC_WINTER_CLOAK_WEN,
            ),
            (
                CivicActionKind::OfferIncense,
                Some(SupplyVenueId::ApothecaryHall),
                0,
                CIVIC_INCENSE_FEE_WEN,
            ),
            (
                CivicActionKind::BuyHouseholdSku,
                Some(SupplyVenueId::MarketStalls),
                SupplyCommodity::LampOil as u8,
                16,
            ),
            (
                CivicActionKind::BuyHouseholdSku,
                Some(SupplyVenueId::MarketStalls),
                SupplyCommodity::CeladonWare as u8,
                38,
            ),
            (
                CivicActionKind::BuyHouseholdSku,
                Some(SupplyVenueId::WaziTheater),
                SupplyCommodity::MusicalLutes as u8,
                64,
            ),
            (
                CivicActionKind::CraftAtStation,
                Some(SupplyVenueId::TextileWorkshop),
                0,
                0,
            ),
            (
                CivicActionKind::CraftAtStation,
                Some(SupplyVenueId::WaziTheater),
                0,
                0,
            ),
        ];

        for &(verb, venue, param, expected_fee) in extra_verbs {
            let oh = execute_civic_action(
                verb,
                CivicActorMut {
                    needs: &mut nh,
                    purse_wen: &mut ph,
                    reserved_latrine_stall: &mut sh,
                    is_protagonist: true,
                },
                venue,
                &mut sc_h,
                &mut g_h,
                param,
            );
            let on = execute_civic_action(
                verb,
                CivicActorMut {
                    needs: &mut nn,
                    purse_wen: &mut pn,
                    reserved_latrine_stall: &mut sn,
                    is_protagonist: false,
                },
                venue,
                &mut sc_n,
                &mut g_n,
                param,
            );
            assert!(oh.succeeded() && on.succeeded(), "{verb:?} failed: {oh:?}");
            assert_eq!(oh, on);
            assert_eq!(nh, nn);
            assert_eq!(ph, pn);
            if expected_fee > 0 {
                assert_eq!(oh.copper_paid_wen, expected_fee);
            }
            assert_eq!(total_c(&sc_h, &g_h, ph), init_h);
            assert_eq!(total_c(&sc_n, &g_n, pn), init_n);
        }
        assert!(nh.has_summer_gauze && nh.has_winter_cloak);
        assert_eq!(sc_h.summer_gauze_sold, 1);
        assert_eq!(sc_h.work_tunics_sold, 1);
        assert_eq!(sc_h.winter_cloaks_sold, 1);
        assert_eq!(sc_h.shrine_incense_offered, 1);
        assert_eq!(sc_h.household_skus_sold, 3);

        // Verify SummerGauze functionally mitigates SummerHeat overheating & thirst drift!
        let mut hot_plain = base_needs();
        let mut hot_gauze = base_needs();
        hot_gauze.has_summer_gauze = true;
        step_character_needs(
            &mut hot_plain,
            AmbientWeather::SummerHeat,
            false,
            false,
            false,
            1,
        );
        step_character_needs(
            &mut hot_gauze,
            AmbientWeather::SummerHeat,
            false,
            false,
            false,
            1,
        );
        assert!(hot_gauze.warmth_bps < hot_plain.warmth_bps);
        assert!(hot_gauze.thirst_bps < hot_plain.thirst_bps);

        // Stockout refusal for OfferIncense when TempleIncense is exhausted
        sc_h.venues.consume(
            SupplyVenueId::ApothecaryHall,
            SupplyCommodity::TempleIncense,
            sc_h.venues.venue_qty(
                SupplyVenueId::ApothecaryHall,
                SupplyCommodity::TempleIncense,
            ),
        );
        sc_h.venues.consume(
            SupplyVenueId::MarketStalls,
            SupplyCommodity::TempleIncense,
            sc_h.venues
                .venue_qty(SupplyVenueId::MarketStalls, SupplyCommodity::TempleIncense),
        );
        let inc_refused = execute_civic_action(
            CivicActionKind::OfferIncense,
            CivicActorMut {
                needs: &mut nh,
                purse_wen: &mut ph,
                reserved_latrine_stall: &mut sh,
                is_protagonist: true,
            },
            Some(SupplyVenueId::ApothecaryHall),
            &mut sc_h,
            &mut g_h,
            0,
        );
        assert_eq!(inc_refused.status, CivicActionStatus::StockoutRefused);

        // 2. Live SimWorld 48-dish contextual picking (hot in cold, chilled in heat, regional specialties)
        let content = ContentRegistry::default();
        let w = SimWorld::new(9_301, 1_200, 96, &content);
        let mut distinct_dishes = [false; SONG_DISH_COUNT];
        for &region in &[
            WorldRegionId::QingheTown,
            WorldRegionId::BianjingMetro,
            WorldRegionId::LinanWestLake,
            WorldRegionId::ChengduBrocade,
            WorldRegionId::GuangzhouFanfang,
            WorldRegionId::SuzhouPeachTerrace,
            WorldRegionId::YangzhouCanal,
            WorldRegionId::QuanzhouPort,
        ] {
            for (temp_c, expect_thermal) in [
                (31i16, Some(DishThermalProfile::Chilled)),
                (6i16, Some(DishThermalProfile::Hot)),
                (21i16, None),
            ] {
                for s in 0..12u8 {
                    let did = w.gastronomy.pick_available_contextual_dish_id(
                        region,
                        temp_c,
                        s,
                        u64::from(s) * 97,
                    );
                    distinct_dishes[usize::from(did)] = true;
                    if let Some(req) = expect_thermal {
                        assert_eq!(
                            SONG_MENU[usize::from(did)].thermal,
                            req,
                            "dish {did} ({}) violated thermal profile {req:?} at temp={temp_c}",
                            SONG_MENU[usize::from(did)].name_zh
                        );
                    }
                }
            }
        }
        let dish_variety = distinct_dishes.iter().filter(|&&b| b).count();
        assert!(
            dish_variety >= 14,
            "contextual 48-dish picker must cover broad thermal & regional variety (got {dish_variety})"
        );
    }

    #[test]
    fn w9_living_varieties_40_residents_8_hobbies_16_props_and_outer_citizens() {
        use crate::life_sim::{
            AmbientWeather, CarriedPropKind, LIVING_RESIDENT_COUNT, LiveActivityGoal,
            SONG_HOUSEHOLD_COUNT,
        };
        use crate::supply_chain::{SUPPLY_COMMODITY_COUNT, SupplyCommodity};

        assert_eq!(LIVING_RESIDENT_COUNT, 40);
        assert_eq!(SONG_HOUSEHOLD_COUNT, 10);
        assert_eq!(LiveActivityGoal::COUNT, 40);
        assert_eq!(CarriedPropKind::COUNT, 17);

        // Every CarriedPropKind (0..17) & LiveActivityGoal (0..40) round-trips with non-empty label_zh
        for raw in 0..CarriedPropKind::COUNT as u8 {
            let p = CarriedPropKind::from_u8(raw);
            assert_eq!(p as u8, raw);
            assert!(!p.label_zh().is_empty());
        }
        for raw in 0..LiveActivityGoal::COUNT as u8 {
            let g = LiveActivityGoal::from_u8(raw);
            assert_eq!(g as u8, raw);
            assert!(!g.label_zh().is_empty());
        }
        // All 28 SupplyCommodities map onto non-None physical carried props incl. Wave-9 props
        let mut saw_comm_props = [false; CarriedPropKind::COUNT];
        for i in 0..SUPPLY_COMMODITY_COUNT {
            let prop = CarriedPropKind::from_supply_commodity(SupplyCommodity::ALL[i]);
            assert_ne!(prop, CarriedPropKind::None);
            saw_comm_props[prop as usize] = true;
        }
        assert!(saw_comm_props[CarriedPropKind::PorcelainVaseCrate as usize]);
        assert!(saw_comm_props[CarriedPropKind::CalligraphyScrollTube as usize]);
        assert!(saw_comm_props[CarriedPropKind::IncenseBrazierTray as usize]);
        assert!(saw_comm_props[CarriedPropKind::PipaGuqinCase as usize]);

        let content = ContentRegistry::default();
        let mut w = SimWorld::new(9_302, 1_200, 96, &content);
        assert_eq!(w.life_sim.residents.len(), 40);
        assert_eq!(w.life_sim.households.len(), 10);
        assert!(
            w.life_sim
                .households
                .iter()
                .all(|h| h.home_building_id.is_some()),
            "all 10 Qinghe households (incl. 周氏客栈 & 陈氏船户) must bind to real buildings"
        );
        assert!(
            w.porter_carriers.len() >= 4,
            "expanding cast to 40 must preserve unbound porter_carriers (got {})",
            w.porter_carriers.len()
        );
        // Verify all 8 new specialists exist & 觉明禅师 binds to Qinghe Faction::Monk
        let expected_specialists = [
            "汤大伯",
            "石清道",
            "觉明禅师",
            "白琵琶",
            "蓝染翁",
            "陈船老大",
            "摇鼓孙郎",
            "周掌柜娘",
        ];
        for &name in &expected_specialists {
            assert!(
                w.life_sim.residents.iter().any(|r| r.name_zh == name),
                "missing specialist {name}"
            );
        }
        let monk = w
            .life_sim
            .residents
            .iter()
            .find(|r| r.name_zh == "觉明禅师")
            .expect("觉明禅师");
        assert_eq!(
            Faction::from_u8(w.agents.faction[monk.agent_idx]),
            Faction::Monk,
            "觉明禅师 must bind to a genuine Qinghe Faction::Monk slot"
        );

        let world_total_copper = |w: &SimWorld| -> u64 {
            w.supply_chain.treasuries.total_copper()
                + u64::from(w.gastronomy.guild_kitchen_copper)
                + u64::from(w.life_sim.yamen_tax_treasury_wen)
                + u64::from(w.hero_build.copper_wen)
                + w.life_sim
                    .residents
                    .iter()
                    .map(|r| u64::from(r.copper_wen))
                    .sum::<u64>()
                + w.life_sim
                    .households
                    .iter()
                    .map(|h| u64::from(h.shared_savings_wen))
                    .sum::<u64>()
                + w.porter_carriers
                    .iter()
                    .map(|c| u64::from(c.purse_wen))
                    .sum::<u64>()
        };
        let copper_before = world_total_copper(&w);

        // Step across SummerHeat, ClearMild, and CrispColdWind & diurnal/evening shichen
        let mut saw_qinghe_goals = [false; LiveActivityGoal::COUNT];
        let mut saw_qinghe_props = [false; CarriedPropKind::COUNT];
        let mut saw_outer_goals = [false; LiveActivityGoal::COUNT];
        let mut saw_outer_props = [false; CarriedPropKind::COUNT];

        for step_idx in 0..3_600u32 {
            let phase = (step_idx / 1_200) as u8;
            w.life_sim.weather_override = Some(match phase {
                0 => AmbientWeather::SummerHeat,
                1 => AmbientWeather::ClearMild,
                _ => AmbientWeather::CrispColdWind,
            });
            // Sweep shichen from 巳时 (shichen 2 = 0.20) -> 未时 (shichen 4 = 0.38) -> 戌时 (shichen 7 = 0.62, night market!)
            let solar_frac = match step_idx % 1_200 {
                0..=399 => 0.20,
                400..=799 => 0.38,
                _ => 0.62,
            };
            w.set_solar_clock(1 + u16::from(phase), solar_frac);
            w.step(PlayerIntent::default());
            for r in &w.life_sim.residents {
                saw_qinghe_goals[r.goal as usize] = true;
                saw_qinghe_props[r.carried_prop as usize] = true;
            }
            for c in &w.life_sim.regional_citizens {
                saw_outer_goals[c.goal as usize] = true;
                saw_outer_props[c.carried_prop as usize] = true;
            }
        }
        w.life_sim.weather_override = None;

        assert_eq!(
            world_total_copper(&w),
            copper_before,
            "40-resident + 10-household + 7-treasury + carrier copper must conserve bit-exact across seasonal multi-shichen play"
        );

        let new_goals = [
            LiveActivityGoal::PlayingGoChess,
            LiveActivityGoal::CalligraphyPainting,
            LiveActivityGoal::LaundryAtWell,
            LiveActivityGoal::PlayingMusic,
            LiveActivityGoal::PeddlingWares,
            LiveActivityGoal::BrowsingNightMarket,
            LiveActivityGoal::SummerCoolDrink,
            LiveActivityGoal::WinterHearthWarm,
        ];
        let qinghe_new_hits = new_goals
            .iter()
            .filter(|&&g| saw_qinghe_goals[g as usize])
            .count();
        let outer_new_hits = new_goals
            .iter()
            .filter(|&&g| saw_outer_goals[g as usize])
            .count();
        assert!(
            qinghe_new_hits >= 5,
            "Qinghe 40 residents must actively perform >= 5 of the 8 new hobbies (got {qinghe_new_hits})"
        );
        assert!(
            outer_new_hits >= 6,
            "132 outer citizens must actively perform >= 6 of the 8 new hobbies across regions/seasons (got {outer_new_hits})"
        );

        let new_props = [
            CarriedPropKind::PeddlerPoleRack,
            CarriedPropKind::PipaGuqinCase,
            CarriedPropKind::CalligraphyScrollTube,
            CarriedPropKind::PorcelainVaseCrate,
            CarriedPropKind::IncenseBrazierTray,
            CarriedPropKind::LaundryTubBasket,
            CarriedPropKind::ScholarFoldingFan,
        ];
        let qinghe_prop_hits = new_props
            .iter()
            .filter(|&&p| saw_qinghe_props[p as usize])
            .count();
        let outer_prop_hits = new_props
            .iter()
            .filter(|&&p| saw_outer_props[p as usize])
            .count();
        assert!(
            qinghe_prop_hits >= 5,
            "Qinghe cast must visually carry >= 5 of the 7 new CarriedPropKind props (got {qinghe_prop_hits})"
        );
        assert!(
            outer_prop_hits >= 6,
            "132 outer citizens must visually carry >= 6 of the 7 new CarriedPropKind props (got {outer_prop_hits})"
        );
        assert!(
            w.life_sim
                .regional_citizens
                .iter()
                .any(|c| c.has_summer_gauze),
            "outer citizens must switch on SummerGauze in SummerHeat"
        );
        assert!(
            w.life_sim
                .regional_citizens
                .iter()
                .any(|c| c.has_winter_cloak),
            "outer citizens must wear WinterCloaks in CrispColdWind"
        );

        // Twin-world deterministic hash check
        let run_det = || {
            let mut tw = SimWorld::new(9_303, 1_200, 96, &content);
            for _ in 0..180 {
                tw.step(PlayerIntent::default());
            }
            tw.state_hash()
        };
        assert_eq!(run_det(), run_det());
    }

    #[test]
    fn w10_nav_avoidance_rvo_whiskers_congestion_swept_los_and_linan_untouched() {
        let content = ContentRegistry::default();
        let mut w = SimWorld::new(10_101, 1_200, 96, &content);

        // Snapshot initial Linan West Lake citizens & step through multi-shichen Qinghe + outer life
        let linan_count_before = w
            .life_sim
            .regional_citizens
            .iter()
            .filter(|c| c.region == WorldRegionId::LinanWestLake)
            .count();
        assert!(linan_count_before >= 4);

        for t in 0..2_400u32 {
            let solar = (t as f32 / 2_400.0).min(0.95);
            w.set_solar_clock(1, solar);
            w.step(PlayerIntent::default());
        }

        // 1. All 40 Qinghe residents + carriers + outer citizens actively exercise upgraded nav avoidance
        assert!(
            w.aegis_metrics.cbf_interventions_total > 0,
            "doorway-aware AEGIS CBF must run across Qinghe residents & NPCs"
        );
        assert!(
            w.aegis_metrics.rvo_yields_total > 0 || w.life_sim.nav_rvo_yields > 0,
            "predictive RVO/TTC right-hand yields must trigger across active pedestrian traffic"
        );
        assert!(
            w.npc_nav.los_shortcuts_total > 0 || w.life_sim.nav_los_shortcuts > 0,
            "swept-LOS smoothing must simplify redundant street waypoints during planning"
        );
        assert!(
            w.life_sim.nav_whisker_steers > 0 || w.npc_nav.whisker_steers_total > 0,
            "5-ray forward whiskers must proactively steer around Qinghe/outer obstacles"
        );

        // 2. Temporary blocked-edge + congestion weighted replanning works cleanly in `NpcNavSystem`
        let p_base = w
            .npc_nav
            .plan_path_3d_with_scene(-4_400, 7_500, 0, 20_500, -21_200, 0, Some(&w.scene))
            .expect("baseline weighted path");
        assert!(p_base.len >= 2);
        let n0 = p_base.waypoints[0].node_id;
        let n1 = p_base.waypoints[1].node_id;
        w.npc_nav.mark_edge_blocked(n0, n1, 120);
        assert!(w.npc_nav.blocked_edges_recorded_total >= 1);
        let p_alt = w
            .npc_nav
            .plan_path_3d_with_scene(-4_400, 7_500, 0, 20_500, -21_200, 0, Some(&w.scene))
            .expect("alternate path around blocked edge");
        assert!(p_alt.len >= 2);
        assert_ne!(
            (p_alt.waypoints[0].node_id, p_alt.waypoints[1].node_id),
            (n0, n1),
            "weighted A* must route around temporarily blocked directed edge"
        );

        // 3. Bit-exact twin-world determinism across all W10-2 nav + SKU FX state
        let run_det = || {
            let mut tw = SimWorld::new(10_102, 1_200, 96, &content);
            for _ in 0..240 {
                tw.step(PlayerIntent::default());
            }
            (
                tw.state_hash(),
                tw.life_sim.nav_rvo_yields,
                tw.life_sim.nav_whisker_steers,
                tw.sku_fx_ring.total_emitted,
            )
        };
        assert_eq!(run_det(), run_det());
    }

    #[test]
    fn w10_sku_fx_ring_parity_protagonist_and_npc_emits_all_civic_actions_and_is_pure_integer() {
        use crate::{
            character_kernel::CivicActionKind,
            gastronomy::{DishThermalProfile, SONG_MENU},
            sku_fx::SkuFxActorKind,
            supply_chain::{SupplyCommodity, SupplyVenueId},
        };
        use jianghu_core::sku_fx::SkuVfxClass;

        let content = ContentRegistry::default();
        let mut w = SimWorld::new(10_201, 1_200, 96, &content);
        w.hero_build.copper_wen = 5_000;

        // Seed stock for all venues so every civic verb succeeds cleanly for Protagonist
        for &c in &SupplyCommodity::ALL {
            w.supply_chain
                .venues
                .deposit(SupplyVenueId::MarketStalls, c, 10);
            w.supply_chain
                .venues
                .deposit(SupplyVenueId::TextileWorkshop, c, 10);
            w.supply_chain
                .venues
                .deposit(SupplyVenueId::ApothecaryHall, c, 10);
            w.supply_chain
                .venues
                .deposit(SupplyVenueId::IronSmithy, c, 10);
            w.supply_chain
                .venues
                .deposit(SupplyVenueId::WatermillGranary, c, 10);
            w.supply_chain
                .venues
                .deposit(SupplyVenueId::TavernKitchen, c, 10);
        }
        w.supply_chain.bathhouse.mugwort_herb_units = 6;
        w.supply_chain.sanitation.bamboo_paper_units = 6;

        let hot_dish = SONG_MENU
            .iter()
            .find(|d| d.thermal == DishThermalProfile::Hot)
            .unwrap()
            .id;
        let chilled_dish = SONG_MENU
            .iter()
            .find(|d| d.thermal == DishThermalProfile::Chilled)
            .unwrap()
            .id;
        w.gastronomy.dish_stock[usize::from(hot_dish)] = 8;
        w.gastronomy.dish_stock[usize::from(chilled_dish)] = 8;

        let cursor_start = w.sku_fx_ring.latest_seq();
        let mut actions_hit = 0u32;

        // Exercise ALL 13 CivicActionKinds through the Protagonist path
        let hot_out = w.execute_player_civic_action(CivicActionKind::EatMeal, None, hot_dish);
        assert!(hot_out.succeeded());
        actions_hit |= 1 << (CivicActionKind::EatMeal as u8);

        let chill_out = w.execute_player_civic_action(CivicActionKind::EatMeal, None, chilled_dish);
        assert!(chill_out.succeeded());

        let bath_out = w.execute_player_civic_action(
            CivicActionKind::BatheInTub,
            Some(SupplyVenueId::PublicBathhouse),
            0,
        );
        assert!(bath_out.succeeded() && bath_out.used_herbs);
        actions_hit |= 1 << (CivicActionKind::BatheInTub as u8);

        let lat_out = w.execute_player_civic_action(CivicActionKind::UseLatrine, None, 0);
        assert!(lat_out.succeeded() && lat_out.used_bamboo_paper);
        actions_hit |= 1 << (CivicActionKind::UseLatrine as u8);

        assert!(
            w.execute_player_civic_action(CivicActionKind::WashAtWell, None, 0)
                .succeeded()
        );
        actions_hit |= 1 << (CivicActionKind::WashAtWell as u8);

        assert!(
            w.execute_player_civic_action(
                CivicActionKind::WatchPerformance,
                Some(SupplyVenueId::WaziTheater),
                0
            )
            .succeeded()
        );
        actions_hit |= 1 << (CivicActionKind::WatchPerformance as u8);

        for mode in [0u8, 1, 2] {
            assert!(
                w.execute_player_civic_action(
                    CivicActionKind::BuyApparel,
                    Some(SupplyVenueId::TextileWorkshop),
                    mode
                )
                .succeeded()
            );
        }
        actions_hit |= 1 << (CivicActionKind::BuyApparel as u8);

        assert!(
            w.execute_player_civic_action(
                CivicActionKind::ClinicTreatment,
                Some(SupplyVenueId::ApothecaryHall),
                0
            )
            .succeeded()
        );
        actions_hit |= 1 << (CivicActionKind::ClinicTreatment as u8);

        assert!(
            w.execute_player_civic_action(
                CivicActionKind::SleepOnBed,
                Some(SupplyVenueId::HouseholdQuarter),
                0
            )
            .succeeded()
        );
        actions_hit |= 1 << (CivicActionKind::SleepOnBed as u8);

        let craft_out = w.execute_player_civic_action(
            CivicActionKind::CraftAtStation,
            Some(SupplyVenueId::IronSmithy),
            0,
        );
        assert!(craft_out.succeeded() && craft_out.crafted_recipe.is_some());
        actions_hit |= 1 << (CivicActionKind::CraftAtStation as u8);

        assert!(
            w.execute_player_civic_action(
                CivicActionKind::TradeAtCounter,
                Some(SupplyVenueId::MarketStalls),
                0
            )
            .succeeded()
        );
        actions_hit |= 1 << (CivicActionKind::TradeAtCounter as u8);

        assert!(
            w.execute_player_civic_action(
                CivicActionKind::OfferIncense,
                Some(SupplyVenueId::ApothecaryHall),
                0
            )
            .succeeded()
        );
        actions_hit |= 1 << (CivicActionKind::OfferIncense as u8);

        assert!(
            w.execute_player_civic_action(
                CivicActionKind::BuyHouseholdSku,
                Some(SupplyVenueId::MarketStalls),
                SupplyCommodity::CeladonWare as u8
            )
            .succeeded()
        );
        actions_hit |= 1 << (CivicActionKind::BuyHouseholdSku as u8);

        // Ensure an open carrier order exists so Protagonist `HaulCargo` also succeeds
        let _ = w.supply_chain.jobs.create_order(
            SupplyVenueId::WatermillGranary,
            SupplyVenueId::TavernKitchen,
            SupplyCommodity::MilledFlour,
            2,
            crate::supply_chain::CarrierKind::FootPorter,
            12,
            w.tick,
        );
        assert!(
            w.execute_player_civic_action(CivicActionKind::HaulCargo, None, 0)
                .succeeded()
        );
        actions_hit |= 1 << (CivicActionKind::HaulCargo as u8);

        assert_eq!(actions_hit, (1u32 << CivicActionKind::ALL.len()) - 1);

        // Verify read-only `events_since` yields exact ascending sequence without mutating `state_hash()`!
        let hash_before_read = w.state_hash();
        let hero_events: Vec<_> = w.sku_fx_ring.events_since(cursor_start).copied().collect();
        assert_eq!(w.state_hash(), hash_before_read);
        assert!(hero_events.len() >= 16);
        assert!(
            hero_events
                .iter()
                .all(|e| e.actor_kind == SkuFxActorKind::Protagonist)
        );
        assert!(
            hero_events
                .iter()
                .any(|e| e.dish_id == Some(hot_dish) && e.profile.vfx == SkuVfxClass::HotSteamCurl)
        );
        assert!(hero_events.iter().any(|e| {
            e.dish_id == Some(chilled_dish) && e.profile.vfx == SkuVfxClass::ChilledFrostVapor
        }));
        assert!(hero_events.iter().any(|e| {
            e.action == CivicActionKind::BatheInTub && e.profile.vfx == SkuVfxClass::HerbalJadeMist
        }));
        assert!(hero_events.iter().any(|e| {
            e.action == CivicActionKind::UseLatrine
                && e.profile.vfx == SkuVfxClass::PaperLeafFlutter
        }));

        // Step the live world so Qinghe residents + carriers + outer citizens emit NPC SKU FX events
        let cursor_npc = w.sku_fx_ring.latest_seq();
        for t in 0..900u32 {
            w.set_solar_clock(1, (t as f32 / 1_800.0).min(0.95));
            w.step(PlayerIntent::default());
        }
        assert!(
            w.sku_fx_ring.npc_emitted >= 8,
            "Qinghe residents, carriers & outer citizens must emit live SKU FX events (got {})",
            w.sku_fx_ring.npc_emitted
        );
        assert!(w.sku_fx_ring.events_since(cursor_npc).count() > 0);

        // Pure-integer + zero-HashMap guard across Wave-10 production code (ignoring comments)!
        let w10_files: &[(&str, &str)] = &[
            ("sku_fx.rs", include_str!("sku_fx.rs")),
            ("aegis_crowd.rs", include_str!("aegis_crowd.rs")),
            ("character_kernel.rs", include_str!("character_kernel.rs")),
            ("npc_nav.rs", include_str!("npc_nav.rs")),
        ];
        for &(name, src) in w10_files {
            let prod = src.split("#[cfg(test)]").next().unwrap_or(src);
            for line in prod.lines() {
                let code = line.split("//").next().unwrap_or(line);
                assert!(
                    !code.contains(".sqrt("),
                    "{name} must stay 100% pure-integer (0 `.sqrt()`): {line}"
                );
                assert!(
                    !code.contains("HashMap") && !code.contains("HashSet"),
                    "{name} must not use non-deterministic HashMap/HashSet in production code: {line}"
                );
            }
        }
    }

    #[test]
    fn w11_umbrella_precip_only_home_pantry_meal_primary_fixtures_bed_sleep_and_active_region_fx() {
        use crate::character_kernel::{
            CharacterWeatherGear, CivicActionKind, CivicActionStatus, wash_fixture_prompt_zh,
        };
        use crate::life_sim::{LiveActivityGoal, TownVenue};
        use crate::sku_fx::{SKU_FX_RING_CAP, SkuFxActorKind};
        use jianghu_world::{PropKind, WorldRegionId};

        let content = ContentRegistry::default();
        let mut w = SimWorld::new(11_102, 512, 96, &content);

        // (a) V6: Zero umbrellas held when `precip_bps == 0` or light mist (`1_200`) even with wet ground (`9_800`)!
        assert!(!CharacterWeatherGear::should_hold_umbrella(
            false, false, false, 0, None
        ));
        assert!(!CharacterWeatherGear::should_hold_umbrella(
            false, false, false, 1_200, None
        ));
        assert!(CharacterWeatherGear::should_hold_umbrella(
            false, false, false, 1_500, None
        ));
        w.player.is_indoors = false;
        w.player.mounted_horse_idx = None;
        w.weather.wetness_bps = 9_800;
        w.weather.precip_bps = 0;
        assert!(!w.player_should_hold_umbrella());
        assert!(!w.companion_should_hold_umbrella(0));
        w.agents.is_indoors[w.life_sim.residents[0].agent_idx] = false;
        w.life_sim.residents[0].goal = LiveActivityGoal::Commuting;
        assert!(!w.agent_should_hold_umbrella(w.life_sim.residents[0].agent_idx));
        w.life_sim.regional_citizens[0].is_indoors = false;
        w.life_sim.regional_citizens[0].goal = LiveActivityGoal::WorkingCraft;
        assert!(!w.outer_citizen_should_hold_umbrella(0));
        w.weather.precip_bps = 6_800;
        assert!(w.player_should_hold_umbrella());
        assert!(w.agent_should_hold_umbrella(w.life_sim.residents[0].agent_idx));

        // (b) P3.1 / RC-6.1: Residential `安居坊民居甲/乙` tables prompt free `0文` home pantry meal (never restaurant!)
        let home_w_bid = w
            .scene
            .buildings
            .iter()
            .find(|b| b.name_zh.contains("安居坊民居甲"))
            .expect("安居坊民居甲")
            .id;
        w.player.x_mm = -11_200;
        w.player.z_mm = -28_700;
        w.player.floor_level = 0;
        w.player.active_building = Some(home_w_bid);
        w.player.is_indoors = true;
        w.player.elevation_mm = 48;
        let (_, prompt) = w
            .nearby_interact_prompt()
            .expect("residential dining table must expose prompt");
        assert!(
            prompt.contains("安居私厨") && !prompt.contains("坊市食肆") && !prompt.contains("文"),
            "residential table prompt must be free home meal, got: {prompt}"
        );
        let purse_before = w.hero_build.copper_wen;
        let suppers_before = w.supply_chain.pantries.total_suppers_consumed;
        let home_eat = w.execute_player_civic_action(
            CivicActionKind::EatMeal,
            Some(crate::supply_chain::SupplyVenueId::HouseholdQuarter),
            0,
        );
        assert_eq!(home_eat.status, CivicActionStatus::Succeeded);
        assert_eq!(home_eat.copper_paid_wen, 0);
        assert_eq!(w.hero_build.copper_wen, purse_before);
        assert_eq!(
            w.supply_chain.pantries.total_suppers_consumed,
            suppers_before + 1
        );

        // (c) P3.2: Room primary fixtures (`BathSteamTub`, `TimberLatrineStall`) beat entrance `WashBasinStand`,
        //     and indoor `WashBasinStand` uses `盥洗铜盆 · 清水净手` instead of outdoor `井台清泉`!
        assert_eq!(
            wash_fixture_prompt_zh(Some(PropKind::WashBasinStand), false),
            "盥洗铜盆 · 清水净手"
        );
        assert_eq!(
            wash_fixture_prompt_zh(Some(PropKind::StoneWell), false),
            "井台清泉 · 汲水浣洗"
        );
        let bath_bid = w
            .scene
            .buildings
            .iter()
            .find(|b| b.name_zh.contains("清泉混堂"))
            .expect("清泉混堂")
            .id;
        let tub_pos = w
            .scene
            .props
            .iter()
            .find(|p| p.building_id == Some(bath_bid) && p.kind == PropKind::BathSteamTub)
            .map(|p| (p.x_mm, p.z_mm))
            .expect("BathSteamTub");
        let basin_pos = w
            .scene
            .props
            .iter()
            .find(|p| p.building_id == Some(bath_bid) && p.kind == PropKind::WashBasinStand)
            .map(|p| (p.x_mm, p.z_mm))
            .expect("WashBasinStand in bathhouse");
        w.player.active_building = Some(bath_bid);
        w.player.is_indoors = true;
        w.player.floor_level = 0;
        w.player.x_mm = tub_pos.0 + 1_600;
        w.player.z_mm = tub_pos.1 + 800;
        w.player_needs.needs_handwash = false;
        let (_, bath_prompt) = w.nearby_interact_prompt().expect("bathhouse prompt");
        assert!(
            bath_prompt.contains("混堂") && !bath_prompt.contains("井台"),
            "BathSteamTub must win over entrance basin in bathhouse, got: {bath_prompt}"
        );
        w.player.x_mm = basin_pos.0 + 400;
        w.player.z_mm = basin_pos.1;
        let (_, basin_prompt) = w.nearby_interact_prompt().expect("indoor basin prompt");
        assert!(
            basin_prompt.contains("盥洗铜盆") && !basin_prompt.contains("井台"),
            "Indoor WashBasinStand must say 盥洗铜盆, got: {basin_prompt}"
        );
        let lat_s_bid = w
            .scene
            .buildings
            .iter()
            .find(|b| b.name_zh.contains("南岸净房"))
            .expect("南岸净房")
            .id;
        w.player.active_building = Some(lat_s_bid);
        w.player.x_mm = 53_000;
        w.player.z_mm = 38_100;
        w.player_needs.needs_handwash = false;
        let (_, lat_prompt) = w.nearby_interact_prompt().expect("latrine prompt");
        assert!(
            lat_prompt.contains("净房隔间"),
            "TimberLatrineStall must beat closer entrance WashBasinStand, got: {lat_prompt}"
        );

        // (d) P2.1 / RC-6.2: 100% of dwelling SleepingIndoors/InnLodging residents snap to real InnBed coords (`y_mm >= 500`)!
        let mut w_night = SimWorld::new(11_103, 512, 96, &content);
        for t in 0..1_200u32 {
            w_night.set_solar_clock(1, 0.85);
            w_night.step(PlayerIntent::default());
            if t == 1_199 {
                let mut sleeping_checked = 0usize;
                for r in &w_night.life_sim.residents {
                    if r.is_confectioner() {
                        continue;
                    }
                    if r.wp_idx >= r.wp_len
                        && matches!(
                            r.goal,
                            LiveActivityGoal::SleepingIndoors | LiveActivityGoal::InnLodging
                        )
                        && matches!(
                            r.target_venue,
                            TownVenue::HousingWest
                                | TownVenue::HousingEast
                                | TownVenue::WinehouseInn2F
                        )
                    {
                        let ai = r.agent_idx;
                        let ax = w_night.agents.rel_x_mm[ai];
                        let az = w_night.agents.rel_z_mm[ai];
                        let ay = w_night.agents.elevation_mm[ai];
                        assert!(
                            ay >= 500,
                            "Sleeping resident {} ({:?}) must recline on elevated InnBed mattress (y >= 500), got y={ay}",
                            r.name_zh,
                            r.target_venue
                        );
                        let on_real_bed = w_night.scene.props.iter().any(|p| {
                            !p.is_destroyed
                                && p.kind == PropKind::InnBed
                                && (p.x_mm - ax).abs() <= 400
                                && (p.z_mm - az).abs() <= 400
                                && p.yaw_u16 == w_night.agents.yaw_u16[ai]
                        });
                        assert!(
                            on_real_bed,
                            "Sleeping resident {} at ({ax},{az},y={ay},yaw={}) must snap onto a real PropKind::InnBed with matching yaw!",
                            r.name_zh, w_night.agents.yaw_u16[ai]
                        );
                        sleeping_checked += 1;
                    }
                }
                assert!(
                    sleeping_checked >= 8,
                    "expected >= 8 sleeping residents snapped onto real InnBeds at midnight, got {sleeping_checked}"
                );
            }
        }
        // Regression check (#647): A resident with `home_building_id = Some(民居)` lodging overnight at
        // `WinehouseInn2F` must receive `清河酒楼`'s `active_building`, NOT their home dwelling ID!
        let inn_bid = w_night
            .scene
            .buildings
            .iter()
            .find(|b| b.name_zh.contains("清河酒楼"))
            .expect("清河酒楼")
            .id;
        let lodger_ri = w_night
            .life_sim
            .residents
            .iter()
            .position(|r| !r.is_confectioner() && r.home_building_id == Some(home_w_bid))
            .expect("home_w resident");
        let lodger_ai = w_night.life_sim.residents[lodger_ri].agent_idx;
        w_night.life_sim.residents[lodger_ri].goal = LiveActivityGoal::InnLodging;
        w_night.life_sim.residents[lodger_ri].target_venue = TownVenue::WinehouseInn2F;
        w_night.life_sim.residents[lodger_ri].wp_idx = w_night.life_sim.residents[lodger_ri].wp_len;
        w_night.life_sim.residents[lodger_ri].dwell_ticks = 600;
        w_night.step(PlayerIntent::default());
        assert_eq!(
            w_night.agents.active_building[lodger_ai],
            Some(u16::from(inn_bid)),
            "2F inn lodger must bind 清河酒楼 active_building (not home_building_id)"
        );
        assert_eq!(w_night.agents.floor_level[lodger_ai], 1);
        assert!(w_night.agents.elevation_mm[lodger_ai] >= 3_900);
        assert_eq!(w_night.agents.yaw_u16[lodger_ai], 0);

        // (e) RC-5: `SKU_FX_RING_CAP == 128` and ZERO off-region outer-citizen events while in QingheTown!
        assert_eq!(SKU_FX_RING_CAP, 128);
        let mut w_fx = SimWorld::new(11_104, 512, 96, &content);
        assert_eq!(w_fx.active_region, WorldRegionId::QingheTown);
        let mut seen_cursor = w_fx.sku_fx_ring.latest_seq();
        let mut qinghe_events = 0usize;
        for t in 0..900u32 {
            w_fx.set_solar_clock(1, (t as f32 / 1_800.0).min(0.95));
            w_fx.step(PlayerIntent::default());
            for ev in w_fx.sku_fx_ring.events_since(seen_cursor) {
                assert_eq!(
                    ev.region,
                    WorldRegionId::QingheTown,
                    "Off-region event {:?} ({:?}) leaked into sku_fx_ring while active_region=QingheTown!",
                    ev.actor_kind,
                    ev.region
                );
                assert!(
                    !matches!(ev.actor_kind, SkuFxActorKind::OuterCitizen(_)),
                    "OuterCitizen {:?} must not emit into sku_fx_ring while player is in QingheTown!",
                    ev.actor_kind
                );
                qinghe_events += 1;
                seen_cursor = ev.seq;
            }
        }
        assert!(
            qinghe_events >= 10,
            "Qinghe local residents/carriers must emit >= 10 local FX events without outer eviction, got {qinghe_events}"
        );
        // Travel cleanly to YangzhouCanal and verify outer citizens emit ONLY for YangzhouCanal!
        w_fx.step(PlayerIntent {
            travel_region: Some(WorldRegionId::YangzhouCanal as u8),
            ..Default::default()
        });
        assert_eq!(w_fx.active_region, WorldRegionId::YangzhouCanal);
        seen_cursor = w_fx.sku_fx_ring.latest_seq();
        for c in &mut w_fx.life_sim.regional_citizens {
            if c.region == WorldRegionId::YangzhouCanal {
                c.annex_target_xz = Some((c.x_mm, c.z_mm));
                c.dwell_ticks = 1;
            }
        }
        let mut yangzhou_outer = 0usize;
        for _ in 0..300u32 {
            w_fx.step(PlayerIntent::default());
            for ev in w_fx.sku_fx_ring.events_since(seen_cursor) {
                if matches!(ev.actor_kind, SkuFxActorKind::OuterCitizen(_)) {
                    assert_eq!(
                        ev.region,
                        WorldRegionId::YangzhouCanal,
                        "OuterCitizen FX leaked from {:?} while active_region=YangzhouCanal",
                        ev.region
                    );
                    yangzhou_outer += 1;
                }
                seen_cursor = ev.seq;
            }
        }
        assert!(
            yangzhou_outer >= 1,
            "YangzhouCanal outer citizens must emit local SKU FX when player visits YangzhouCanal"
        );
    }

    #[test]
    fn u2_combat_physics_v2_preserves_legacy_hashes_and_exercises_live_world_pipeline() {
        let content = ContentRegistry::default();
        // 1. Legacy mode (`combat_physics_v2_enabled == false`) must remain 100% bit-identical across replays.
        let mut w_a = SimWorld::new(777, 128, 32, &content);
        let mut w_b = SimWorld::new(777, 128, 32, &content);
        assert!(!w_a.combat_physics_v2_enabled);
        for t in 0..30u32 {
            let intent = PlayerIntent {
                move_x: 600,
                trigger_held: t % 12 < 6,
                ..Default::default()
            };
            w_a.step(intent);
            w_b.step(intent);
        }
        assert_eq!(w_a.state_hash(), w_b.state_hash());

        // 2. Live V2 mode enables Layer-A AVBD, 192-prop bubble, elevation receipts (0 mm drift),
        //    Law-3 validated commands, and pure-integer 3D acoustic routing cleanly!
        let mut w_v2 = SimWorld::new(777, 128, 32, &content);
        w_v2.set_combat_physics_v2_enabled(true);
        assert!(!w_v2.elevation_datum_receipts().is_empty());
        assert!(
            w_v2.elevation_datum_receipts()
                .iter()
                .all(|r| r.drift_mm == 0)
        );
        let cmd = ValidatedCombatCommand::validate(
            0,
            CombatBodyIntent {
                guard_stance: GuardStanceV2::ZwerchhauCrossCut,
                compound_technique: CompoundTechniqueKind::ZwerchhauJieJian,
                commit_mask_u8: CombatBodyIntent::COMMIT_BIT,
                posture_effort_bps: 9_200,
                ..Default::default()
            },
            jianghu_core::WeaponClass::Jian,
            w_v2.player.qi_x10,
            false,
        );
        w_v2.submit_validated_combat_command(cmd);
        for t in 0..45u32 {
            w_v2.step(PlayerIntent {
                freeform_guard_stance: Some(if t % 20 < 10 { 1 } else { 6 }),
                freeform_compound_strike: (t % 20 == 10).then_some(1),
                freeform_shove_pressed: t == 25,
                ..Default::default()
            });
        }
        assert!(w_v2.combat_physics_snapshot().enabled);
        assert!(w_v2.combat_physics_snapshot().active_duelist_count >= 1);
        assert_eq!(w_v2.destructibles_snapshot().tunnels_detected, 0);
        // Deterministic replay of V2 world!
        let mut w_v2_b = SimWorld::new(777, 128, 32, &content);
        w_v2_b.set_combat_physics_v2_enabled(true);
        w_v2_b.submit_validated_combat_command(cmd);
        for t in 0..45u32 {
            w_v2_b.step(PlayerIntent {
                freeform_guard_stance: Some(if t % 20 < 10 { 1 } else { 6 }),
                freeform_compound_strike: (t % 20 == 10).then_some(1),
                freeform_shove_pressed: t == 25,
                ..Default::default()
            });
        }
        assert_eq!(w_v2.state_hash(), w_v2_b.state_hash());
    }

    #[test]
    fn u5_live_simworld_parity_ai_tokens_and_zero_legacy_hash_diff() {
        let content = ContentRegistry::default();
        let mut legacy_a = SimWorld::new(808, 128, 32, &content);
        let mut legacy_b = SimWorld::new(808, 128, 32, &content);
        for t in 0..30u32 {
            let intent = PlayerIntent {
                move_x: if t < 15 { 600 } else { -600 },
                trigger_held: t % 6 < 3,
                ..Default::default()
            };
            legacy_a.step(intent);
            legacy_b.step(intent);
        }
        assert!(!legacy_a.combat_physics_v2_enabled);
        assert_eq!(legacy_a.parity_ai_roster().total_decisions, 0);
        assert_eq!(legacy_a.state_hash(), legacy_b.state_hash());

        let mut live_a = SimWorld::new(808, 128, 32, &content);
        live_a.set_combat_physics_v2_enabled(true);
        let _ = live_a
            .wuxia_gauntlet
            .start_duel(crate::wuxia_boss_gauntlet::WuxiaLegendBossId::ShenTanhua);
        for t in 0..45u32 {
            live_a.step(PlayerIntent {
                freeform_guard_stance: Some(if t % 16 < 8 { 1 } else { 6 }),
                freeform_feint_cancel: t % 16 == 5,
                freeform_compound_strike: (t % 16 == 10).then_some(1),
                ..Default::default()
            });
        }
        assert!(live_a.parity_ai_roster().total_decisions > 0);
        assert_eq!(live_a.parity_ai_roster().total_cheats_lt150ms, 0);
        assert!(live_a.parity_ai_roster().max_tokens_observed <= MAX_ACTIVE_ATTACK_TOKENS);

        let mut live_b = SimWorld::new(808, 128, 32, &content);
        live_b.set_combat_physics_v2_enabled(true);
        let _ = live_b
            .wuxia_gauntlet
            .start_duel(crate::wuxia_boss_gauntlet::WuxiaLegendBossId::ShenTanhua);
        for t in 0..45u32 {
            live_b.step(PlayerIntent {
                freeform_guard_stance: Some(if t % 16 < 8 { 1 } else { 6 }),
                freeform_feint_cancel: t % 16 == 5,
                freeform_compound_strike: (t % 16 == 10).then_some(1),
                ..Default::default()
            });
        }
        assert_eq!(live_a.state_hash(), live_b.state_hash());
    }

    #[test]
    fn u5_scene_collision_accel_matches_full_resolution_bit_exact() {
        let content = ContentRegistry::default();
        let w = SimWorld::new(42, 256, 120, &content);
        assert!(w.scene_collision_accel.enabled);
        assert!(w.scene_collision_accel.aegis_all_in_grid);

        // 1. Verify `query_aegis_walls` matches linear `aegis_wall_boxes` scan bit-for-bit across
        //    all Tier-0 positions + 1,000 hub grid samples!
        let mut probes: Vec<(i32, i32)> = (0..w.agents.tier0_count)
            .map(|i| (w.agents.rel_x_mm[i], w.agents.rel_z_mm[i]))
            .collect();
        for gx in -24..=24 {
            for gz in -24..=24 {
                probes.push((gx * 9_500 + 1_234, gz * 9_500 - 2_345));
            }
        }
        // Regression probe right on South Fishery pier south-edge band (`p.max_z - r < z <= p.max_z + r`).
        probes.push((50_628, 19_805));
        for &(ax, az) in &probes {
            let mut fast_w = [crate::aegis_crowd::SolidBox2dMm {
                min_x_mm: 0,
                max_x_mm: 0,
                min_z_mm: 0,
                max_z_mm: 0,
            }; crate::aegis_crowd::RESERVED_WALL_SLOTS];
            let fast_n =
                w.scene_collision_accel
                    .query_aegis_walls(ax, az, &w.aegis_wall_boxes, &mut fast_w);
            let mut ref_w = [crate::aegis_crowd::SolidBox2dMm {
                min_x_mm: 0,
                max_x_mm: 0,
                min_z_mm: 0,
                max_z_mm: 0,
            }; crate::aegis_crowd::RESERVED_WALL_SLOTS];
            let mut ref_n = 0usize;
            for bw in &w.aegis_wall_boxes {
                if ref_n >= ref_w.len() {
                    break;
                }
                if ax >= bw.min_x_mm - 1_500
                    && ax <= bw.max_x_mm + 1_500
                    && az >= bw.min_z_mm - 1_500
                    && az <= bw.max_z_mm + 1_500
                {
                    ref_w[ref_n] = *bw;
                    ref_n += 1;
                }
            }
            assert_eq!(fast_n, ref_n, "aegis wall count mismatch at ({ax}, {az})");
            assert_eq!(
                &fast_w[..fast_n],
                &ref_w[..ref_n],
                "aegis wall slice mismatch at ({ax}, {az})"
            );
        }

        // 2. Verify `step_tier0_character_body` matches `step_character_body` bit-for-bit across
        //    all Tier-0 agents + hub sweep points!
        for &(ax, az) in &probes {
            let base_body = crate::character_kernel::CharacterBody {
                x_mm: ax + 45,
                z_mm: az - 35,
                elevation_mm: w.scene.ground_height_mm(ax, az),
                vx_mm: 2_700,
                vz_mm: -2_100,
                yaw_u16: 4_096,
                floor_level: 0,
                active_building: None,
                is_indoors: false,
                anim_state: ANIM_WALK,
                anim_phase: 1_234,
                radius_mm: AGENT_RADIUS_MM,
            };
            let intent = crate::character_kernel::CharacterMoveIntent {
                desire_vx_mm: 2_700,
                desire_vz_mm: -2_100,
                target_yaw_u16: None,
                turn_cap_u16: 0,
                allow_smooth_door: false,
                enforce_water_guard: true,
                enforce_building_exclusion: false,
                position_pre_integrated: true,
                outer_region: Some(WorldRegionId::QingheTown),
                stride_phase_per_mm: 32,
                stride_phase_max_inc: 2_800,
                update_locomotion_gait: true,
                run_speed_threshold_mm_s: 2_800,
            };
            let mut b_fast = base_body;
            let mut b_ref = base_body;
            let o_fast = w.scene_collision_accel.step_tier0_character_body(
                &mut b_fast,
                intent,
                &w.scene,
                (ax, az),
            );
            let o_ref = crate::character_kernel::step_character_body(
                &mut b_ref,
                intent,
                &w.scene,
                (ax, az),
            );
            assert_eq!(
                b_fast, b_ref,
                "body mismatch at ({ax}, {az}): fast={b_fast:?} ref={b_ref:?}"
            );
            assert_eq!(
                o_fast, o_ref,
                "outcome mismatch at ({ax}, {az}): fast={o_fast:?} ref={o_ref:?}"
            );
        }
    }

    #[test]
    fn u5_180tick_bench_trace_matches_unaccelerated_simworld_bit_exact() {
        let content = ContentRegistry::load_or_empty(&PathBuf::from("../.."));
        let mut w_accel = SimWorld::new(42, 512, 120, &content);
        let mut w_ref = SimWorld::new(42, 512, 120, &content);
        w_ref.scene_collision_accel.enabled = false;
        w_ref.scene_collision_accel.aegis_all_in_grid = false;

        for t in 0..180u32 {
            let intent = PlayerIntent {
                move_x: if (t / 45).is_multiple_of(2) {
                    800
                } else {
                    -600
                },
                move_z: -250,
                aim_x: 1_000,
                aim_z: 0,
                trigger_held: (t % 30) < 22,
                page_delta: i8::from(t > 0 && t.is_multiple_of(60)),
                dash_pressed: t % 55 == 10,
                ..Default::default()
            };
            w_accel.step(intent);
            w_ref.step(intent);
            assert!(
                w_accel
                    .scene
                    .props
                    .iter()
                    .all(|p| p.hit_flash <= w_accel.prop_hit_flash_ticks),
                "prop_hit_flash_ticks invariant broken at tick {t}"
            );
            if w_accel.state_hash() != w_ref.state_hash() {
                let first_diff_agent = (0..w_accel.agents.tier0_count).find(|&i| {
                    w_accel.agents.rel_x_mm[i] != w_ref.agents.rel_x_mm[i]
                        || w_accel.agents.rel_z_mm[i] != w_ref.agents.rel_z_mm[i]
                        || w_accel.agents.elevation_mm[i] != w_ref.agents.elevation_mm[i]
                        || w_accel.agents.floor_level[i] != w_ref.agents.floor_level[i]
                        || w_accel.agents.is_indoors[i] != w_ref.agents.is_indoors[i]
                        || w_accel.agents.vel_x_mm[i] != w_ref.agents.vel_x_mm[i]
                        || w_accel.agents.vel_z_mm[i] != w_ref.agents.vel_z_mm[i]
                        || w_accel.agents.ai_state[i] != w_ref.agents.ai_state[i]
                });
                let mut lh_a = StateHash::builder();
                w_accel.life_sim.write_hash(&mut lh_a);
                let mut lh_r = StateHash::builder();
                w_ref.life_sim.write_hash(&mut lh_r);
                let mut nh_a = StateHash::builder();
                w_accel.npc_nav.hash_into(&mut nh_a);
                let mut nh_r = StateHash::builder();
                w_ref.npc_nav.hash_into(&mut nh_r);
                panic!(
                    "SceneCollisionAccel diverged at tick {t}: accel={} ref={} | player=({},{}) vs ({},{}) | aegis_rvo={} vs {} | life_sim={} vs {} | npc_nav={} vs {} | first_diff_agent={:?} ({:?} vs {:?})",
                    w_accel.state_hash().short_hex(),
                    w_ref.state_hash().short_hex(),
                    w_accel.player.x_mm,
                    w_accel.player.z_mm,
                    w_ref.player.x_mm,
                    w_ref.player.z_mm,
                    w_accel.aegis_metrics.rvo_yields_total,
                    w_ref.aegis_metrics.rvo_yields_total,
                    lh_a.finish().short_hex(),
                    lh_r.finish().short_hex(),
                    nh_a.finish().short_hex(),
                    nh_r.finish().short_hex(),
                    first_diff_agent,
                    first_diff_agent.map(|i| (
                        w_accel.agents.rel_x_mm[i],
                        w_accel.agents.rel_z_mm[i],
                        w_accel.agents.elevation_mm[i],
                        w_accel.agents.floor_level[i],
                        w_accel.agents.is_indoors[i],
                        w_accel.agents.vel_x_mm[i],
                        w_accel.agents.vel_z_mm[i],
                    )),
                    first_diff_agent.map(|i| (
                        w_ref.agents.rel_x_mm[i],
                        w_ref.agents.rel_z_mm[i],
                        w_ref.agents.elevation_mm[i],
                        w_ref.agents.floor_level[i],
                        w_ref.agents.is_indoors[i],
                        w_ref.agents.vel_x_mm[i],
                        w_ref.agents.vel_z_mm[i],
                    )),
                );
            }
        }
    }

    #[test]
    fn u5_charter_law3_witness_flee_recoil_ring_clears_melee_and_preserves_legacy() {
        let content = ContentRegistry::default();
        // 1. Verify legacy mode (`combat_physics_v2_enabled == false`) is 100% untouched.
        let mut legacy = SimWorld::new(42, 256, 120, &content);
        assert!(!legacy.combat_physics_v2_enabled);
        for _ in 0..30 {
            legacy.step(PlayerIntent {
                freeform_compound_strike: Some(1),
                ..Default::default()
            });
        }
        assert_eq!(legacy.witness_ring_triggers_total(), 0);
        assert!(legacy.active_witness_clash_centroid_mm().is_none());

        // 2. Live V2 mode: place two outdoor civilians 1.8 m & 2.6 m from Hero on Qinghe Market Street
        //    plus an indoor civilian behind solid Qinghe Tavern masonry walls.
        let run_witness_trace = || {
            let mut w = SimWorld::new(42, 256, 120, &content);
            w.set_combat_physics_v2_enabled(true);
            w.player.x_mm = -2_200;
            w.player.z_mm = 6_800;
            w.player.floor_level = 0;
            w.player.active_building = None;
            w.player.is_indoors = false;

            let mut civilians: Vec<usize> = (0..w.agents.tier0_count)
                .filter(|&i| {
                    w.agents.ai_state[i] != AI_DEAD
                        && matches!(
                            Faction::from_u8(w.agents.faction[i]),
                            Faction::Civilian | Faction::Merchant | Faction::Scholar
                        )
                        && w.life_sim.resident_for_agent(i).is_none()
                })
                .take(3)
                .collect();
            assert_eq!(civilians.len(), 3);
            let civ_a = civilians.remove(0); // Spectator-ring witness or runner
            let civ_b = civilians.remove(0); // Close witness at 2.4 m
            let civ_indoor = civilians.remove(0);

            // Force one spectator (`seed_id & 1 == 1`) and one runner (`seed_id & 1 == 0`) for coverage.
            w.agents.seed_id[civ_a] = 101;
            w.agents.seed_id[civ_b] = 102;
            w.agents.rel_x_mm[civ_a] = -400;
            w.agents.rel_z_mm[civ_a] = 6_800;
            w.agents.is_indoors[civ_a] = false;
            w.agents.floor_level[civ_a] = 0;
            w.agents.ai_state[civ_a] = AI_PATROL;

            w.agents.rel_x_mm[civ_b] = -4_400;
            w.agents.rel_z_mm[civ_b] = 6_800;
            w.agents.is_indoors[civ_b] = false;
            w.agents.floor_level[civ_b] = 0;
            w.agents.ai_state[civ_b] = AI_PATROL;

            // Park default street bandits well clear during Step 1 calm hold (matching
            // `ShowcaseSotaCombatVfx` `frame == 0..=48` static establishing hold).
            for i in 0..w.agents.tier0_count {
                if Faction::from_u8(w.agents.faction[i]) == Faction::BlackwindBandit {
                    w.agents.rel_x_mm[i] = -25_000 - ((i as i32 % 4) * 1_600);
                    w.agents.rel_z_mm[i] = 6_000;
                    w.agents.vel_x_mm[i] = 0;
                    w.agents.vel_z_mm[i] = 0;
                    w.agents.ai_state[i] = AI_IDLE;
                }
            }

            // Place an indoor tavern guest inside `清河酒楼 1F` (`is_indoors = true`, `~6.0 m` north
            // behind the solid south masonry wall) — must NOT panic through walls from street clash!
            w.player.z_mm = 5_200;
            w.agents.rel_x_mm[civ_a] = -400;
            w.agents.rel_z_mm[civ_a] = 5_200;
            w.agents.rel_x_mm[civ_b] = -4_400;
            w.agents.rel_z_mm[civ_b] = 5_200;
            w.agents.rel_x_mm[civ_indoor] = -2_200;
            w.agents.rel_z_mm[civ_indoor] = -800;
            w.agents.is_indoors[civ_indoor] = true;
            w.agents.floor_level[civ_indoor] = 0;
            w.agents.ai_state[civ_indoor] = AI_PATROL;

            // Step 1: Calm hold (no swing/hostile) -> zero witness panic!
            for _ in 0..8 {
                w.step(PlayerIntent {
                    freeform_guard_stance: Some(0),
                    ..Default::default()
                });
            }
            assert_eq!(w.witness_ring_triggers_total(), 0);

            // Step 2: Active Zwerchhau street clash -> immediate recoil & flee outward past 6.5 m!
            let mut saw_recoil = false;
            for t in 0..170u32 {
                w.step(PlayerIntent {
                    freeform_guard_stance: Some(6),
                    freeform_compound_strike: t.is_multiple_of(18).then_some(1),
                    ..Default::default()
                });
                if t == 1
                    && w.agents.ai_state[civ_a] == AI_FLEE
                    && w.agents.ai_state[civ_b] == AI_FLEE
                {
                    saw_recoil = true;
                }
            }
            assert!(
                saw_recoil,
                "civilians within 8.5 m must immediately trigger AI_FLEE"
            );
            assert!(w.witness_ring_triggers_total() >= 2);
            assert!(w.active_witness_clash_centroid_mm().is_some());

            let dist_mm = |idx: usize| -> i32 {
                let dx = i64::from(w.agents.rel_x_mm[idx] - w.player.x_mm);
                let dz = i64::from(w.agents.rel_z_mm[idx] - w.player.z_mm);
                isqrt_u64((dx * dx + dz * dz) as u64) as i32
            };
            let da = dist_mm(civ_a);
            let db = dist_mm(civ_b);
            assert!(
                (6_500..=9_800).contains(&da),
                "spectator-ring civilian must hold credible 6.5-8.5+ m ring, got {da} mm"
            );
            assert!(
                db >= 6_500,
                "fleeing civilian must clear well past 6.5 m danger ring, got {db} mm"
            );
            // Recruited companions (`LinWan`, `SuShusheng`, `ZhanButou`) must also clear the 2.3 m
            // foreground clash zone to give wide martial dueling room!
            for m in &w.companion_squad.members {
                if m.recruited {
                    let cdx = i64::from(m.x_mm - w.player.x_mm);
                    let cdz = i64::from(m.z_mm - w.player.z_mm);
                    let cd = isqrt_u64((cdx * cdx + cdz * cdz) as u64) as i32;
                    assert!(
                        cd >= 5_800,
                        "companion {:?} must clear foreground clash zone (>= 5.8 m), got {cd} mm",
                        m.id
                    );
                }
            }
            assert_ne!(
                w.agents.ai_state[civ_indoor], AI_FLEE,
                "indoor tavern guest behind solid walls must not panic from outdoor street clash"
            );
            w.state_hash()
        };

        let h1 = run_witness_trace();
        let h2 = run_witness_trace();
        assert_eq!(
            h1, h2,
            "Charter Law 3 witness flee ring must be 100% deterministic"
        );
    }

    #[test]
    fn u5_long_3act_choreography_6weapons_pillar_clank_and_clean_act_cuts() {
        let content = ContentRegistry::default();
        let run_3act = || {
            let mut w = SimWorld::new(42, 256, 120, &content);
            w.set_combat_physics_v2_enabled(true);

            // Find 2 living bandits for staging across Acts I, II, III.
            let bandits: Vec<usize> = (0..w.agents.tier0_count)
                .filter(|&i| {
                    w.agents.ai_state[i] != AI_DEAD
                        && Faction::from_u8(w.agents.faction[i]) == Faction::BlackwindBandit
                })
                .take(2)
                .collect();
            assert!(bandits.len() >= 2);
            let b0 = bandits[0];
            let b1 = bandits[1];

            let mut saw_pillar_clank = false;
            let mut act3_wetness_max = 0u16;

            // Compressed deterministic 3-Act schedule exercising ALL 6 weapons, Act I->II->III
            // teleport cuts, Dadao indoor pillar clank, shove knockback, and JiangnanRain wetness!
            for frame in 0..360u32 {
                if frame == 0 {
                    w.player.x_mm = -2_200;
                    w.player.z_mm = 6_800;
                    w.player.floor_level = 0;
                    w.player.elevation_mm = w.scene.terrain_height_at(-2_200, 6_800, 50_000).0;
                    w.hero_build.weapon_class = jianghu_core::WeaponClass::Jian;
                    w.recompute_hero_stats();
                    w.agents.rel_x_mm[b0] = -800;
                    w.agents.rel_z_mm[b0] = 6_600;
                    w.agents.rel_x_mm[b1] = 200;
                    w.agents.rel_z_mm[b1] = 6_000;
                    w.agents.ai_state[b0] = AI_CHASE;
                    w.agents.ai_state[b1] = AI_CHASE;
                } else if frame == 40 {
                    w.hero_build.weapon_class = jianghu_core::WeaponClass::Tieshan;
                    w.recompute_hero_stats();
                } else if frame == 80 {
                    w.hero_build.weapon_class = jianghu_core::WeaponClass::Shuangbi;
                    w.recompute_hero_stats();
                } else if frame == 120 {
                    // Act II cut: teleport into `清河酒楼 1F` facing the structural column at `(-2_600, 350)`
                    w.player.x_mm = -2_600;
                    w.player.z_mm = -650;
                    w.player.floor_level = 0;
                    w.player.is_indoors = true;
                    w.player.active_building = Some(0);
                    w.player.elevation_mm = w.scene.terrain_height_at(-2_600, -650, 50_000).0;
                    w.player.yaw_u16 = 0;
                    w.hero_build.weapon_class = jianghu_core::WeaponClass::Dadao;
                    w.recompute_hero_stats();
                    w.agents.hp[b0] = w.agents.max_hp[b0];
                    w.agents.ai_state[b0] = AI_CHASE;
                    w.agents.rel_x_mm[b0] = -1_800;
                    w.agents.rel_z_mm[b0] = -1_400;
                    w.agents.hp[b1] = w.agents.max_hp[b1];
                    w.agents.ai_state[b1] = AI_CHASE;
                    w.agents.rel_x_mm[b1] = -1_200;
                    w.agents.rel_z_mm[b1] = -2_000;
                } else if frame == 180 {
                    w.player.x_mm = -3_800;
                    w.player.z_mm = -4_800;
                    w.hero_build.weapon_class = jianghu_core::WeaponClass::Jian;
                    w.recompute_hero_stats();
                } else if frame == 240 {
                    // Act III cut: teleport onto Qinghe Canal Quay & Rainbow Bridge (`JiangnanRain`!)
                    w.player.x_mm = -4_400;
                    w.player.z_mm = 13_400;
                    w.player.floor_level = 0;
                    w.player.is_indoors = false;
                    w.player.active_building = None;
                    w.player.elevation_mm = w.scene.terrain_height_at(-4_400, 13_400, 50_000).0;
                    w.hero_build.weapon_class = jianghu_core::WeaponClass::Qiang;
                    w.recompute_hero_stats();
                    w.agents.hp[b0] = w.agents.max_hp[b0];
                    w.agents.ai_state[b0] = AI_CHASE;
                    w.agents.rel_x_mm[b0] = -4_200;
                    w.agents.rel_z_mm[b0] = 14_800;
                } else if frame == 290 {
                    w.hero_build.weapon_class = jianghu_core::WeaponClass::Tiegon;
                    w.recompute_hero_stats();
                }

                let compound = match frame {
                    12 | 24 | 195 => Some(1),
                    48 | 60 => Some(5),
                    88 | 100 => Some(6),
                    124..=155 => Some(2), // Dadao wide sweep beside tavern column
                    250 | 266 => Some(3),
                    298 | 312 => Some(4),
                    _ => None,
                };
                w.step(PlayerIntent {
                    set_weather: Some(if frame >= 240 { 2 } else { 0 }),
                    freeform_guard_stance: Some(if compound.is_some() { 6 } else { 0 }),
                    freeform_compound_strike: compound,
                    freeform_shove_pressed: frame == 165,
                    ..Default::default()
                });

                // On Act cut frames (`120`, `240`), Layer-A Hero hilt must snap cleanly (< 1.5 m from Hero root)!
                if frame == 120 || frame == 240 {
                    let h0 = w.combat_physics_snapshot().duelists[0].blade_hilt_mm;
                    let dx = (h0[0] - w.player.x_mm).abs();
                    let dz = (h0[2] - w.player.z_mm).abs();
                    assert!(
                        dx <= 1_500 && dz <= 1_500,
                        "frame {frame} Act cut must snap Layer-A blade cleanly, got offset=({dx},{dz}) mm"
                    );
                    assert_eq!(
                        w.combat_physics_snapshot().duelists[0].wall_clank_stun_ticks,
                        0,
                        "frame {frame} Act cut must clear transient wall_clank_stun_ticks"
                    );
                }
                if w.combat_physics_snapshot().wall_clank_events_total > 0 {
                    saw_pillar_clank = true;
                }
                if frame >= 240 {
                    act3_wetness_max =
                        act3_wetness_max.max(w.combat_physics_snapshot().duelists[0].wetness_bps);
                }
            }

            assert_eq!(
                w.combat_physics_snapshot().weapons_exercised_mask,
                0b11_1111,
                "all 6 Northern Song weapons must be exercised across 3-Act choreography"
            );
            assert!(
                saw_pillar_clank,
                "Act II Dadao wide sweep beside Qinghe Tavern column must trigger live wall/pillar clank"
            );
            assert_eq!(
                w.combat_physics_snapshot().duelists[0].wall_clank_stun_ticks,
                0,
                "wall_clank_stun_ticks must decay back to 0 cleanly after clank"
            );
            assert!(
                act3_wetness_max >= 6_500,
                "Act III JiangnanRain must propagate wetness_bps >= 6500 into Layer-A snapshot"
            );
            assert_eq!(w.parity_ai_roster().total_cheats_lt150ms, 0);
            assert!(w.parity_ai_roster().max_tokens_observed <= MAX_ACTIVE_ATTACK_TOKENS);
            w.state_hash()
        };

        let h1 = run_3act();
        let h2 = run_3act();
        assert_eq!(
            h1, h2,
            "3-Act choreography simulation must be 100% deterministic"
        );
    }

    #[test]
    fn u5_qinghe_tavern_1f_brick_hearth_blocks_bandits_hero_and_knockback() {
        let content = ContentRegistry::default();
        let hearth = QINGHE_TAVERN_1F_SOLID_FIXTURES[0];
        let min_bandit_clear = AGENT_RADIUS_MM + 60;
        let is_clear_of_hearth = |x: i32, z: i32, r: i32| -> bool {
            let cx = x.clamp(hearth.min_x_mm, hearth.max_x_mm);
            let cz = z.clamp(hearth.min_z_mm, hearth.max_z_mm);
            let dx = i64::from(x - cx);
            let dz = i64::from(z - cz);
            dx * dx + dz * dz >= i64::from(r - 4) * i64::from(r - 4)
        };

        let run_case = || {
            let mut w = SimWorld::new(42, 256, 120, &content);
            w.set_combat_physics_v2_enabled(true);
            w.player.x_mm = -3_900;
            w.player.z_mm = -4_400;
            w.player.floor_level = 0;
            w.player.is_indoors = true;
            w.player.active_building = Some(0);
            w.player.elevation_mm = w.scene.terrain_height_at(-3_900, -4_400, 5_000).0;

            let bandits: Vec<usize> = (0..w.agents.tier0_count)
                .filter(|&i| {
                    w.agents.ai_state[i] != AI_DEAD
                        && Faction::from_u8(w.agents.faction[i]) == Faction::BlackwindBandit
                })
                .take(2)
                .collect();
            assert_eq!(bandits.len(), 2);
            let b_live = bandits[0];
            let b_dead = bandits[1];

            // Place live bandit at exact Act II staging `(-5_400, -6_400)` on the hearth south face,
            // and a dead/knocked-back bandit straight in the hearth center `(-5_600, -6_900)`!
            w.agents.rel_x_mm[b_live] = -5_400;
            w.agents.rel_z_mm[b_live] = -6_400;
            w.agents.floor_level[b_live] = 0;
            w.agents.is_indoors[b_live] = true;
            w.agents.active_building[b_live] = Some(0);
            w.agents.ai_state[b_live] = AI_CHASE;
            w.agents.vel_x_mm[b_live] = 0;
            w.agents.vel_z_mm[b_live] = -5_000; // Strong northward knockback straight into hearth!

            w.agents.rel_x_mm[b_dead] = -5_600;
            w.agents.rel_z_mm[b_dead] = -6_900;
            w.agents.floor_level[b_dead] = 0;
            w.agents.is_indoors[b_dead] = true;
            w.agents.ai_state[b_dead] = AI_DEAD;

            for t in 0..45u32 {
                if t == 20 {
                    // Explicitly reproduce the `t06` `sota_vfx_15` sandwich: Hero & bandit overlap
                    // `< 250 mm` directly in front of the brick hearth south face!
                    w.player.x_mm = -5_300;
                    w.player.z_mm = -5_800;
                    w.agents.rel_x_mm[b_live] = -5_350;
                    w.agents.rel_z_mm[b_live] = -5_950;
                }
                w.step(PlayerIntent {
                    move_x: -700,
                    move_z: -700, // Hero tries lunging NW directly into brick hearth
                    freeform_shove_pressed: t == 10,
                    ..Default::default()
                });
                assert!(
                    is_clear_of_hearth(
                        w.agents.rel_x_mm[b_live],
                        w.agents.rel_z_mm[b_live],
                        min_bandit_clear
                    ),
                    "tick {t}: live tavern bandit clipped into brick hearth at ({}, {})",
                    w.agents.rel_x_mm[b_live],
                    w.agents.rel_z_mm[b_live]
                );
                let hdx = i64::from(w.agents.rel_x_mm[b_live] - w.player.x_mm);
                let hdz = i64::from(w.agents.rel_z_mm[b_live] - w.player.z_mm);
                let h_sep = isqrt_u64((hdx * hdx + hdz * hdz) as u64) as i32;
                assert!(
                    h_sep >= 780,
                    "tick {t}: live bandit overlapped Hero legs (sep={h_sep} mm < 780 mm)"
                );
                assert!(
                    is_clear_of_hearth(
                        w.agents.rel_x_mm[b_dead],
                        w.agents.rel_z_mm[b_dead],
                        min_bandit_clear
                    ),
                    "tick {t}: fallen tavern bandit clipped into brick hearth at ({}, {})",
                    w.agents.rel_x_mm[b_dead],
                    w.agents.rel_z_mm[b_dead]
                );
                assert!(
                    is_clear_of_hearth(w.player.x_mm, w.player.z_mm, PLAYER_RADIUS_MM + 40),
                    "tick {t}: Hero clipped into brick hearth at ({}, {})",
                    w.player.x_mm,
                    w.player.z_mm
                );
            }
            w.state_hash()
        };

        let h1 = run_case();
        let h2 = run_case();
        assert_eq!(
            h1, h2,
            "Qinghe Tavern 1F brick hearth collision must be 100% deterministic"
        );
    }
}
