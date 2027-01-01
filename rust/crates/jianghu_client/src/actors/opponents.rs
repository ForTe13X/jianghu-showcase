//! The combat roster already chose each weapon. Keep one matching scene
//! at each occupied wrist for as long as that fighter owns the slot.
//! Never treat an opponent as the player's weapon, trail or hand controller.

use super::{Hm08NpcRig, equipment, grip};
use bevy::{ecs::system::SystemParam, prelude::*};
use jianghu_core::WeaponClass;
use jianghu_sim::{SimWorld, sim::DuelistCombatSnapshot};

/// Ranks can swap on every step. Only match a living agent by identity.
/// Heroes and visiting legends have negative IDs and their own sockets.
pub(super) fn fighter(sim: &SimWorld, index: usize) -> Option<&DuelistCombatSnapshot> {
    if !sim.combat_physics_v2_enabled
        || index >= sim.agents.tier0_count
        || sim.agents.ai_state[index] == super::AI_DEAD
        || sim.agents.anim_state[index] == super::ANIM_DEAD
        || sim.agents.hp[index] <= 0
    {
        return None;
    }
    active(sim.combat_physics_snapshot(), index)
}

fn active(
    snap: &jianghu_sim::sim::SimCombatPhysicsSnapshot,
    index: usize,
) -> Option<&DuelistCombatSnapshot> {
    snap.hero()?;
    snap.duelists
        .iter()
        .take(usize::from(snap.active_duelist_count))
        .skip(1)
        .find(|d| d.active && usize::try_from(d.agent_idx) == Ok(index))
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Mounted {
    pub(super) agent: i32,
    pub(super) class: WeaponClass,
    pub(super) offhand: bool,
}

#[derive(SystemParam)]
pub(crate) struct Armory<'w, 's> {
    commands: Commands<'w, 's>,
    server: Option<Res<'w, AssetServer>>,
    delta: Option<Res<'w, crate::FrameSimDelta>>,
    sku: Option<Res<'w, crate::sku_anim_sfx::SkuAnimStateCache>>,
    npcs: Query<'w, 's, &'static Hm08NpcRig, Without<crate::confectionery::performance::Performer>>,
    children: Query<'w, 's, &'static Children>,
    models: Query<'w, 's, &'static Mounted>,
}

impl Armory<'_, '_> {
    /// The hand hierarchy owns the model. A released grip, change of
    /// class, death or hot reload cannot leave a second blade behind.
    fn socket(&mut self, wrist: Entity, mut want: Option<Mounted>) {
        if let Ok(kids) = self.children.get(wrist) {
            for entity in kids.iter() {
                if let Ok(old) = self.models.get(entity) {
                    if Some(*old) == want {
                        want = None;
                    } else {
                        self.commands.entity(entity).try_despawn();
                    }
                }
            }
        }
        if let Some(item) = want
            && let Some(server) = self.server.as_deref()
        {
            self.commands.spawn((
                item,
                ChildOf(wrist),
                WorldAssetRoot(equipment::load_forged(server, item.class, item.offhand)),
                grip::socket(item.class, item.offhand),
                Visibility::Inherited,
            ));
        }
    }

    pub(super) fn display(&mut self, wrists: [Entity; 2], assignment: Option<(i32, WeaponClass)>) {
        let wanted = assignment.map(|(agent, class)| Mounted {
            agent,
            class,
            offhand: false,
        });
        self.socket(wrists[1], wanted);
        self.socket(
            wrists[0],
            wanted
                .filter(|item| item.class.dual_wield())
                .map(|item| Mounted {
                    offhand: true,
                    ..item
                }),
        );
    }

    pub(super) fn equip(
        &mut self,
        model: Entity,
        wrists: [Entity; 2],
        sim: &SimWorld,
        reserved: bool,
    ) -> Option<grip::Hand> {
        let actor = self.npcs.get(model).ok().and_then(|rig| {
            if reserved
                || self.server.is_none()
                || self
                    .sku
                    .as_deref()
                    .is_some_and(|c| c.has_active_cgi_prop_for_agent(rig.sim_idx, sim.tick))
            {
                return None;
            }
            fighter(sim, rig.sim_idx)
        });
        if actor.is_none() && self.models.is_empty() {
            return None;
        }
        self.display(wrists, actor.map(|d| (d.agent_idx, d.weapon)));
        let d = actor?;
        let point = if d.in_bind {
            sim.weapon_contacts()
                .find(|hit| hit.opponent.agent_idx == d.agent_idx)
                .map(|hit| hit.point_mm)
        } else {
            None
        };
        let dt = self.delta.as_deref().map_or(0., |step| step.seconds);
        Some(grip::Hand::opponent(
            d,
            point,
            (sim.world_loads(), sim.tick),
            dt,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_duelist_owns_the_weapon_even_when_the_nearer_fighter_changes() {
        let mut s = jianghu_sim::sim::SimCombatPhysicsSnapshot {
            enabled: true,
            active_duelist_count: 3,
            ..default()
        };
        for (d, (id, weapon)) in s.duelists.iter_mut().zip([
            (-1, WeaponClass::Dadao),
            (9, WeaponClass::Shuangbi),
            (7, WeaponClass::Tieshan),
            (3, WeaponClass::Qiang),
        ]) {
            d.agent_idx = id;
            d.active = true;
            d.weapon = weapon;
        }
        for _ in 0..2 {
            s.duelists.swap(1, 2);
            assert_eq!(active(&s, 7).unwrap().weapon, WeaponClass::Tieshan);
            assert_eq!(active(&s, 9).unwrap().weapon, WeaponClass::Shuangbi);
            assert!(active(&s, 3).is_none());
            assert!(active(&s, usize::MAX).is_none());
        }
        s.duelists[2].active = false;
        assert!(active(&s, 7).is_none());
        s.enabled = false;
        assert!(active(&s, 9).is_none());
    }
}
