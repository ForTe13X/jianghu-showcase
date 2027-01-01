//! A shove is a close frontal contact. Being on the duel roster alone
//! cannot authorize a knockback, a stun or a furniture impact.
use super::*;
use crate::sim::engagement::ATTACK_REACH_MM;

impl SimWorld {
    fn shove_target(&self, fx: i32, fz: i32) -> Option<usize> {
        let snap = &self.combat_physics_v2.snapshot;
        let limit = i64::from(ATTACK_REACH_MM).pow(2);
        let mut best = None;
        for (slot, d) in snap
            .duelists
            .iter()
            .enumerate()
            .take(usize::from(snap.active_duelist_count))
            .skip(1)
        {
            let [x, y, z] = d.pos_mm;
            let dx = i64::from(x) - i64::from(self.player.x_mm);
            let dz = i64::from(z) - i64::from(self.player.z_mm);
            let dy = i64::from(y) - i64::from(self.player.elevation_mm);
            if dx.abs().max(dy.abs()).max(dz.abs()) > i64::from(ATTACK_REACH_MM) {
                continue;
            }
            let distance = dx * dx + dy * dy + dz * dz;
            if distance > limit || best.is_some_and(|(near, _)| distance >= near) {
                continue;
            }
            // +/-45 degrees without normalizing or quantizing an angle.
            let forward = dx * i64::from(fx) + dz * i64::from(fz);
            let side = dz * i64::from(fx) - dx * i64::from(fz);
            if forward > 0 && side.abs() <= forward && self.clear_melee_path(x, z) {
                best = Some((distance, slot));
            }
        }
        best.map(|(_, slot)| slot)
    }

    pub(super) fn try_shove(&mut self, validated: ValidatedCombatCommand) {
        if validated.intent().commit_mask_u8 & CombatBodyIntent::BIND_PUSH_BIT == 0 {
            return;
        }
        let fx = cos_bps(self.player.yaw_u16);
        let fz = sin_bps(self.player.yaw_u16);
        let Some(slot) = self.shove_target(fx, fz) else {
            return;
        };
        let shove = [(fx * 3_800) / 10_000, 900, (fz * 3_800) / 10_000];
        let opp_pos = self.combat_physics_v2.snapshot.duelists[slot].pos_mm;
        let opp_agent_idx = self.combat_physics_v2.snapshot.duelists[slot].agent_idx;
        let origin = [opp_pos[0], opp_pos[2]];
        let ahead = [
            opp_pos[0] + (fx * 1_200) / 10_000,
            opp_pos[2] + (fz * 1_200) / 10_000,
        ];
        let floor = self.player.floor_level;
        let drop_mm = if self.clear_impact_path(floor, origin, ahead) {
            let from = self
                .scene
                .building_containing(opp_pos[0], opp_pos[2])
                .map(|b| b.id);
            let landing =
                crate::character_kernel::footing_at(&self.scene, ahead, opp_pos[1], from, floor);
            (opp_pos[1] - landing.elevation_mm).max(0)
        } else {
            0
        };
        let mut opp_posture_bps = 4_500i32;
        if opp_agent_idx >= 0 && (opp_agent_idx as usize) < self.agents.tier0_count {
            let ui = opp_agent_idx as usize;
            self.agents.vel_x_mm[ui] = shove[0];
            self.agents.vel_z_mm[ui] = shove[2];
            self.agents.attack_windup[ui] = 0;
            self.agents.stun_ticks[ui] = self.agents.stun_ticks[ui].max(18);
            self.agents.ai_state[ui] = AI_STUNNED;
            opp_posture_bps = (i32::from(self.agents.posture[ui]) * 100).clamp(1_000, 8_000);
            self.parity_ai_v2
                .apply_combat_feedback(opp_agent_idx, 1_200, true, false, false);
        }
        // Wake / shatter nearby tavern furniture behind the shoved enemy!
        let impact_x = opp_pos[0] + (fx * 750) / 10_000;
        let impact_z = opp_pos[2] + (fz * 750) / 10_000;
        let slammed_furniture = self.clear_impact_path(floor, origin, [impact_x, impact_z])
            && self.shove_furniture(
                [impact_x, opp_pos[1] + 550, impact_z],
                opp_agent_idx,
                validated.weapon(),
            );
        let (margin_mm, mut zmp_ev) =
            evaluate_zmp_balance_mm(opp_pos, shove, opp_posture_bps, drop_mm);
        if zmp_ev == ZmpBalanceEventKind::SlipStep && slammed_furniture && opp_posture_bps <= 3_500
        {
            zmp_ev = ZmpBalanceEventKind::StairDismount;
        }
        self.combat_physics_v2.snapshot.duelists[slot].zmp_margin_mm = margin_mm;
        self.combat_physics_v2.snapshot.duelists[slot].zmp_event = zmp_ev;
        self.combat_physics_v2.snapshot.duelists[slot].knockback_impulse_mm_s = shove;
        match zmp_ev {
            ZmpBalanceEventKind::SlipStep => {
                self.combat_physics_v2.snapshot.zmp_slip_steps_total = self
                    .combat_physics_v2
                    .snapshot
                    .zmp_slip_steps_total
                    .saturating_add(1);
            }
            ZmpBalanceEventKind::StairDismount => {
                self.combat_physics_v2.snapshot.zmp_stair_dismounts_total = self
                    .combat_physics_v2
                    .snapshot
                    .zmp_stair_dismounts_total
                    .saturating_add(1);
                self.combat_physics_v2.snapshot.duelists[slot].in_ragdoll = true;
                self.combat_physics_v2.snapshot.duelists[slot].guard_stance =
                    GuardStanceV2::RagdollFalling;
                self.push_combat_vfx_event(SimCombatVfxEvent {
                    cast: None,
                    tick: self.tick,
                    kind: CombatVfxEventKind::StairShoveImpact,
                    pos_mm: opp_pos,
                    dir_q16: [
                        (i64::from(fx) * i64::from(Q16_ONE) / 10_000) as i32,
                        Q16_ONE / 5,
                        (i64::from(fz) * i64::from(Q16_ONE) / 10_000) as i32,
                    ],
                    normal_q16: [0, Q16_ONE, 0],
                    intensity_bps: 9_400,
                    radius_mm: 2_000,
                    weapon: validated.weapon(),
                    prop_kind: DestructiblePropKind::WoodBench,
                    actor_idx: self.combat_physics_v2.snapshot.duelists[slot].agent_idx,
                });
                self.emit_acoustic_combat_event(
                    SimAcousticEventKind::ZmpStairTumble,
                    opp_pos,
                    1,
                    9_200,
                );
            }
            ZmpBalanceEventKind::None => {}
        }
    }
}
