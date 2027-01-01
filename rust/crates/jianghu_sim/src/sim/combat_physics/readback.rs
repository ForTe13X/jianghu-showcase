use super::*;

/// A hero-opponent impact on the current simulation step. The endpoints
/// on the opponent are the published pose after resolving the contact.
/// The point and normal are from the sweep, before separation.
#[derive(Clone, Copy, Debug)]
pub struct WeaponContact<'a> {
    pub opponent: &'a DuelistCombatSnapshot,
    /// Time in the advancing step, in 1/65536ths.
    pub toi_q16: i32,
    pub point_mm: [i32; 3],
    pub normal_q16: [i32; 3],
}

impl SimCombatPhysicsSnapshot {
    /// Slot zero is reserved for the hero. Ignore stale poses during a reset.
    pub fn hero(&self) -> Option<&DuelistCombatSnapshot> {
        let d = &self.duelists[0];
        (self.enabled && self.active_duelist_count > 0 && d.active && d.agent_idx == -1)
            .then_some(d)
    }
}

impl CombatPhysicsV2State {
    pub(super) fn current_contacts(&self) -> impl Iterator<Item = WeaponContact<'_>> {
        let s = &self.snapshot;
        let count = if s.bind_active && s.hero().is_some_and(|h| h.in_bind) {
            usize::from(s.active_duelist_count) - 1
        } else {
            0
        };
        self.contacts
            .iter()
            .zip(&s.duelists[1..])
            .take(count)
            .filter_map(|(hit, opponent)| {
                (hit.active
                    && opponent.active
                    && opponent.in_bind
                    && opponent.agent_idx == hit.other_agent)
                    .then_some(WeaponContact {
                        opponent,
                        toi_q16: hit.toi_q16,
                        point_mm: hit.point_mm,
                        normal_q16: hit.normal_q16,
                    })
            })
    }
}

impl SimWorld {
    /// All contacts in roster order, including simultaneous impacts.
    /// Reading again during hit stop returns the same step, not new events.
    pub fn weapon_contacts(&self) -> impl Iterator<Item = WeaponContact<'_>> {
        self.combat_physics_v2.current_contacts()
    }
}
