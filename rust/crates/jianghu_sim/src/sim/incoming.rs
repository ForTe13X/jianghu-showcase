//! Resolve Tier 0 releases once. A perfect guard can interrupt the windup
//! immediately. A steel parry needs the actual pair on the releasing step.
use super::*;

struct Strike {
    actor: usize,
    yaw: u16,
    damage: i32,
}

/// Local to one advancing SimWorld::step. No work survives hitstop or reload.
#[derive(Default)]
pub(super) struct Incoming {
    strikes: Vec<Strike>,
    damage: i32,
    deflected: bool,
}

impl Incoming {
    pub(super) fn release(&mut self, world: &mut SimWorld, actor: usize, yaw: u16) {
        if (1..=14).contains(&world.player.guard_ticks) {
            recoil(world, actor, yaw);
            self.deflected = true;
            return;
        }
        let damage = if world.player.guard_ticks > 0 || world.player.super_armor_ticks > 0 {
            4
        } else {
            10
        };
        if world.combat_physics_v2_enabled {
            self.strikes.push(Strike { actor, yaw, damage });
        } else {
            self.damage += damage;
        }
    }

    pub(super) fn releasing(&self, actor: usize) -> bool {
        self.strikes.iter().any(|hit| hit.actor == actor)
    }

    /// Keep the original ordering when there is no pending weapon pair.
    pub(super) fn after_agents(mut self, world: &mut SimWorld) -> Option<Self> {
        let (damage, deflected) = world.tick_boss_telegraphs();
        self.damage += damage;
        self.deflected |= deflected;
        if self.strikes.is_empty() {
            self.settle(world);
            None
        } else {
            Some(self)
        }
    }

    /// One award per step even if two blades and a boss attack coincide.
    pub(super) fn settle(mut self, world: &mut SimWorld) {
        for hit in self.strikes {
            let snap = &world.combat_physics_v2.snapshot;
            if snap.tick == world.tick && snap.deflects_agent(hit.actor) {
                recoil(world, hit.actor, hit.yaw);
                self.deflected = true;
            } else {
                self.damage += hit.damage;
            }
        }
        if self.deflected {
            world.player.qi_x10 = (world.player.qi_x10 + 180).min(world.player.max_qi_x10);
            world.grant_rage_bps(1_800);
            world.hitstop_ticks = if world.combat_physics_v2_enabled {
                world.hitstop_ticks.max(4)
            } else {
                4
            };
            world.emit_audio(SimAudioKind::Deflect, 0.0, 0.88);
            world.emit_damage_popup(
                world.player.x_mm,
                2_080,
                world.player.z_mm,
                0,
                DamagePopupKind::Deflect,
            );
            world.emit_vfx(
                SimVfxKind::DeflectRing,
                world.player.x_mm,
                1_100,
                world.player.z_mm,
                world.player.yaw_u16,
                2_100,
                2,
                true,
                [1.0, 0.90, 0.42],
                [8.2, 6.8, 2.2],
            );
            world.push_log("护体弹反成功！敌势受挫 · 内力恢复", [1.0, 0.88, 0.38]);
        }
        if self.damage > 0 {
            // The encounter's protection at 40 hp cannot heal a hero who
            // was already wounded below it by a different source.
            let hp = world.player.hp;
            let floor = if world.combat_physics_v2_enabled {
                hp.min(40)
            } else {
                40
            };
            world.player.hp = hp.saturating_sub(self.damage).max(floor);
            world.player.hit_flash = 7;
            world.screen_shake_bps = world.screen_shake_bps.max(2_200);
        }
    }
}

fn recoil(world: &mut SimWorld, actor: usize, yaw: u16) {
    world.agents.stun_ticks[actor] = 45;
    world.agents.vel_x_mm[actor] = -(cos_bps(yaw) * 7_500) / 10_000;
    world.agents.vel_z_mm[actor] = -(sin_bps(yaw) * 7_500) / 10_000;
}
