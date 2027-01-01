use super::combat_physics::GuardStanceV2;
use super::{PlayerIntent, SimWorld};
use crate::wuxia_boss_gauntlet::WuxiaLegendBossId;
use jianghu_core::fixed::{cos_bps, sin_bps};
use jianghu_core::{ContentRegistry, Faction};

fn world(v2: bool) -> SimWorld {
    let mut sim = SimWorld::new(42, 128, 32, &ContentRegistry::default());
    sim.set_combat_physics_v2_enabled(v2);
    sim
}

#[test]
fn guard_follows_the_same_four_headings_as_shove_and_aim() {
    let mut sim = world(true);
    sim.wuxia_gauntlet.start_duel(WuxiaLegendBossId::from_u8(0));
    sim.agents.tier0_count = 1;
    sim.agents.faction[0] = Faction::BlackwindBandit as u8;
    sim.agents.hp[0] = 90;
    // Agent zero starts on sentry duty inside a court. Test the
    // heading of an engaged fighter on the player's floor.
    sim.agents.ai_state[0] = crate::AI_CHASE;
    sim.agents.floor_level[0] = sim.player.floor_level;
    sim.agents.elevation_mm[0] = sim.player.elevation_mm;
    sim.agents.rel_x_mm[0] = sim.player.x_mm + 4_500;
    sim.agents.rel_z_mm[0] = sim.player.z_mm;
    for (heading, boss_yaw, dx, dz) in [
        (0, 16_384, 1, 0),
        (16_384, 0, 0, 1),
        (32_768, 49_152, -1, 0),
        (49_152, 32_768, 0, -1),
    ] {
        sim.player.yaw_u16 = heading;
        sim.agents.yaw_u16[0] = heading;
        let b = sim.wuxia_gauntlet.active_boss_mut().unwrap();
        b.x_mm = sim.player.x_mm;
        b.z_mm = sim.player.z_mm + 4_500;
        b.yaw_u16 = boss_yaw;
        sim.combat_physics_v2.snapshot.enabled = false; // sample the settled target on entry
        let command = sim.take_hero_command(&PlayerIntent {
            freeform_guard_stance: Some(GuardStanceV2::CenterGuard as u8),
            ..Default::default()
        });
        sim.step_combat_physics_v2_tick(command, None);
        let snap = sim.combat_physics_snapshot();
        assert_eq!(snap.active_duelist_count, 3);
        for (i, id) in [-1, -2, 0].into_iter().enumerate() {
            let d = &snap.duelists[i];
            assert_eq!(d.agent_idx, id);
            let turn = (d.facing_yaw_mrad * 65_536 / 6_283) as u16;
            assert!(
                (sin_bps(turn) - 10_000 * dx).abs() < 32,
                "{heading} / {id} x"
            );
            assert!(
                (cos_bps(turn) - 10_000 * dz).abs() < 32,
                "{heading} / {id} z"
            );
            let (x, z) = match id {
                -1 => (sim.player.x_mm, sim.player.z_mm),
                -2 => (sim.player.x_mm, sim.player.z_mm + 4_500),
                _ => (sim.agents.rel_x_mm[0], sim.agents.rel_z_mm[0]),
            };
            let reach = (d.blade_hilt_mm[0] - x) * dx + (d.blade_hilt_mm[2] - z) * dz;
            assert!(reach > 0, "hilt behind {id} when facing {heading}");
        }
        let hero = &snap.duelists[0];
        let forward = (hero.blade_hilt_mm[0] - sim.player.x_mm) * dx
            + (hero.blade_hilt_mm[2] - sim.player.z_mm) * dz;
        assert!(
            (forward - 390).abs() <= 3,
            "guard forward {forward} at {heading}"
        );
    }
}

#[test]
fn arriving_at_a_duel_faces_the_opponent_only_in_v2() {
    for enabled in [false, true] {
        let mut sim = world(enabled);
        sim.step(PlayerIntent {
            start_legend_duel: Some(0),
            ..Default::default()
        });
        let b = sim.wuxia_gauntlet.active_boss().unwrap();
        if enabled {
            assert_eq!(sim.player.x_mm, b.x_mm);
            assert!(sim.player.z_mm > b.z_mm);
            assert!(sin_bps(sim.player.yaw_u16) <= -9_990);
        } else {
            assert_eq!(sim.player.yaw_u16, 32_768);
        }
    }
}
