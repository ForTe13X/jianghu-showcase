//! One eligibility decision for ordinary Tier 0 melee. A pursuit may
//! continue across the scene, but a sword cannot strike through a floor.
use super::*;

pub(super) fn hostile(faction: Faction, wanted: u8) -> bool {
    matches!(
        faction,
        Faction::BlackwindBandit
            | Faction::WildlingWolf
            | Faction::WildlingBoar
            | Faction::WildlingTiger
    ) || (faction == Faction::SixDoorsConstable && wanted > 0)
}

impl SimWorld {
    pub(super) fn shares_melee_floor(&self, i: usize) -> bool {
        !self.player.on_rooftop
            && !self.active_tomb.active_inside
            && self.outer_bosses_crypts.active_crypt_idx.is_none()
            && self.agents.floor_level[i] == self.player.floor_level
    }

    pub(super) fn can_engage(&self, i: usize, faction: Faction) -> bool {
        self.shares_melee_floor(i) && self.may_engage_from_home(i, faction)
    }

    /// Token grants are computed on the last advancing step. Committed
    /// attacks still occupy places even if proximity changes or a fighter
    /// falls outside the next set of fifteen. A scripted cast can reserve
    /// space, but the ordinary sword queue never cancels a scripted boss.
    pub(super) fn melee_openings(&self) -> usize {
        let count = self.agents.tier0_count;
        let active = self.agents.attack_windup[..count]
            .iter()
            .enumerate()
            .filter(|&(i, &t)| {
                t != 0 && self.agents.ai_state[i] != AI_DEAD && self.shares_melee_floor(i)
            })
            .count();
        let legend = self
            .wuxia_gauntlet
            .active_boss()
            .is_some_and(|b| b.active_windup_ticks != 0);
        usize::from(MAX_ACTIVE_ATTACK_TOKENS)
            .saturating_sub(active + self.boss_telegraphs.len() + usize::from(legend))
    }
}

pub(super) const ATTACK_REACH_MM: i32 = 1_850;

use crate::aegis_crowd::{SolidBox2dMm, segment_hits_aabb_mm};

impl SimWorld {
    pub(super) fn clear_melee_path(&self, x: i32, z: i32) -> bool {
        self.clear_impact_path(
            self.player.floor_level,
            [self.player.x_mm, self.player.z_mm],
            [x, z],
        )
    }

    /// Apply the same wall test to an attack, a pushed body and the
    /// short secondary path from the collision point to a scene prop.
    pub(super) fn clear_impact_path(
        &self,
        level: u8,
        [x0, z0]: [i32; 2],
        [x1, z1]: [i32; 2],
    ) -> bool {
        let blocked = |w: &SolidBox2dMm| segment_hits_aabb_mm(x0, z0, x1, z1, w);
        if level != 0 {
            return !self
                .scene
                .walls
                .iter()
                .filter(|w| w.floor_level == level && !w.is_stone_parapet)
                .any(|w| {
                    blocked(&SolidBox2dMm {
                        min_x_mm: w.min_x,
                        max_x_mm: w.max_x,
                        min_z_mm: w.min_z,
                        max_z_mm: w.max_z,
                    })
                });
        }
        self.scene_collision_accel
            .clear_ground_path([x0, z0], [x1, z1], &self.aegis_wall_boxes)
    }
}
