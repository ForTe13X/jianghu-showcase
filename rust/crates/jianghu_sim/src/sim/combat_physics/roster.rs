//! A slot denotes a rank in this tick's query. The fighter owns the
//! bodies, stance and recoveries even when somebody else moves closer.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Motion {
    Enter,
    Reequip,
    Continue,
}

impl DuelistTargetPose {
    pub(super) fn motion(&self, prior: &DuelistCombatSnapshot) -> Motion {
        if self.force_snap || !prior.active || prior.agent_idx != self.agent_idx {
            return Motion::Enter;
        }
        // Reject a single long axis before squaring. Even a jump
        // between opposite limits of the world cannot wrap here.
        let mut distance = 0u32;
        for (a, b) in self.root_pos_mm.into_iter().zip(prior.pos_mm) {
            let d = a.abs_diff(b);
            if d > 2500 {
                return Motion::Enter;
            }
            distance += d * d;
        }
        if distance > 2500 * 2500 {
            Motion::Enter
        } else if prior.weapon != self.weapon {
            Motion::Reequip
        } else {
            Motion::Continue
        }
    }
}

impl CombatPhysicsV2State {
    /// Keep publication, attack-token priority and RNG draws in the
    /// caller's order. Match only the prior state by actor. A new actor
    /// has no match, so its slot can still hold a later actor until the
    /// permutation finishes. Classify all trajectories after the swaps.
    pub(super) fn align_duelists(
        &mut self,
        targets: &[DuelistTargetPose],
    ) -> [Motion; MAX_ACTIVE_DUELISTS] {
        let prior = &mut self.snapshot.duelists;
        for (i, t) in targets.iter().enumerate() {
            if prior[i].active && prior[i].agent_idx == t.agent_idx {
                continue;
            }
            if let Some(from) = prior
                .iter()
                .position(|d| d.active && d.agent_idx == t.agent_idx)
            {
                prior.swap(i, from);
                self.prev_guard.swap(i, from);
                for b in 0..BODIES_PER_DUELIST {
                    self.bodies
                        .swap(i * BODIES_PER_DUELIST + b, from * BODIES_PER_DUELIST + b);
                }
            }
        }
        let mut motion = [Motion::Enter; MAX_ACTIVE_DUELISTS];
        for (i, t) in targets.iter().enumerate() {
            motion[i] = t.motion(&prior[i]);
        }
        motion
    }
}

const OPPONENTS: usize = MAX_ACTIVE_DUELISTS - 1;
#[derive(Default, Clone, Copy)]
pub(super) struct Opponent {
    pub(super) actor: usize,
    pub(super) distance_mm: i32,
    pub(super) mind: EmotionalBlackboard,
}
#[derive(Default)]
pub(super) struct Nearby {
    slots: [Opponent; OPPONENTS],
    len: usize,
}

impl Nearby {
    pub(super) fn members(&self) -> &[Opponent] {
        &self.slots[..self.len]
    }
}

impl SimWorld {
    /// Windups and releases have first claim on a body. Publish the
    /// retained set in (distance, actor) order. Reuse the same distances,
    /// blackboards and identities for attack priority and pose prediction.
    pub(super) fn nearby_opponents(
        &mut self,
        legend: Option<(bool, TokenCandidate)>,
        incoming: Option<&super::super::incoming::Incoming>,
    ) -> Nearby {
        const REACH: u32 = 18_000;
        let wanted = self.wanted_stars();
        let mut selected = [(true, u32::MAX, usize::MAX); OPPONENTS];
        let slots = &mut selected[..OPPONENTS - usize::from(legend.is_some())];
        for i in 0..self.agents.tier0_count {
            if self.agents.ai_state[i] == AI_DEAD || self.agents.hp[i] <= 0 {
                continue;
            }
            let dx = self.agents.rel_x_mm[i].abs_diff(self.player.x_mm);
            let dz = self.agents.rel_z_mm[i].abs_diff(self.player.z_mm);
            if dx > REACH || dz > REACH {
                continue;
            }
            let d2 = dx * dx + dz * dz;
            if d2 > REACH * REACH {
                continue;
            }
            let committed =
                self.agents.attack_windup[i] != 0 || incoming.is_some_and(|v| v.releasing(i));
            let entry = (!committed, d2, i);
            if entry >= slots[slots.len() - 1] {
                continue;
            }
            let fac = Faction::from_u8(self.agents.faction[i]);
            if !super::super::engagement::hostile(fac, wanted) || !self.can_engage(i, fac) {
                continue;
            }
            if !self.clear_melee_path(self.agents.rel_x_mm[i], self.agents.rel_z_mm[i]) {
                continue;
            }
            let rank = slots.partition_point(|&key| key < entry);
            slots[rank..].rotate_right(1);
            slots[rank] = entry;
        }

        let mut roster = Nearby::default();
        if !slots[0].0 {
            slots.sort_unstable_by_key(|&(_, d2, i)| (d2, i));
        }
        for &(_, d2, actor) in slots.iter().take_while(|e| e.2 != usize::MAX) {
            let faction = Faction::from_u8(self.agents.faction[actor]);
            let boss = self
                .agents
                .cold
                .get(&(actor as u32))
                .is_some_and(|c| c.is_boss);
            roster.slots[roster.len] = Opponent {
                actor,
                distance_mm: isqrt_u64(u64::from(d2)) as i32,
                mind: EmotionalBlackboard::for_tier(AiSkillTier::for_faction(faction, boss)),
            };
            roster.len += 1;
        }
        let agents = &self.agents;
        let tickets = roster.members().iter().enumerate().filter_map(|(rank, d)| {
            let actor = d.actor;
            if agents.attack_cd[actor] > 0 && agents.attack_windup[actor] == 0 {
                return None;
            }
            Some((
                agents.attack_windup[actor] != 0,
                TokenCandidate {
                    duelist_id: (rank + 1) as u16,
                    distance_mm: d.distance_mm,
                    aggression_bps: d.mind.aggression_bps,
                    fear_bps: d.mind.fear_bps,
                    in_ragdoll: agents.stun_ticks[actor] > 0,
                },
            ))
        });
        let director = &mut self.parity_ai_v2.director;
        let count = director.assign_live(legend.into_iter().chain(tickets));
        self.parity_ai_v2.max_tokens_observed = self.parity_ai_v2.max_tokens_observed.max(count);
        let grants = &mut self.combat_physics_v2.active_token_agents;
        grants.fill(-1);
        let holders = roster
            .members()
            .iter()
            .enumerate()
            .filter(|(rank, _)| director.holds_token((*rank + 1) as u16));
        for (slot, (_, member)) in grants.iter_mut().zip(holders) {
            *slot = member.actor as i32;
        }
        roster
    }
}
