//! Exercise ordinary attacks through the reducer, including its handoff
//! to the weapon solver. Keep court guards and scripted bosses out of the
//! fixture. A guard waiting inside the inn cannot initiate a street fight.
use super::*;

fn encounter(count: usize, physics: bool) -> SimWorld {
    let mut sim = SimWorld::new(42, 128, 32, &jianghu_core::ContentRegistry::default());
    sim.set_combat_physics_v2_enabled(physics);
    sim.agents.tier0_count = count;
    // Test the same unpartitioned encounter for every seed. Keep the
    // crowd collision index in sync with this synthetic room.
    sim.aegis_wall_boxes.clear();
    reindex(&mut sim);
    for i in 0..count {
        sim.agents.faction[i] = Faction::BlackwindBandit as u8;
        sim.agents.hp[i] = 200;
        sim.agents.ai_state[i] = AI_CHASE;
        sim.agents.attack_cd[i] = 0;
        sim.agents.attack_windup[i] = 0;
        sim.agents.stun_ticks[i] = 0;
        sim.agents.rel_x_mm[i] = sim.player.x_mm + if i % 2 == 0 { 1300 } else { -1300 };
        sim.agents.rel_z_mm[i] = sim.player.z_mm + (i as i32 - 4) * 130;
        sim.agents.home_x_mm[i] = sim.agents.rel_x_mm[i];
        sim.agents.home_z_mm[i] = sim.agents.rel_z_mm[i];
        sim.agents.vel_x_mm[i] = 0;
        sim.agents.vel_z_mm[i] = 0;
        sim.agents.floor_level[i] = sim.player.floor_level;
        sim.agents.elevation_mm[i] = sim.player.elevation_mm;
        sim.agents.cold.remove(&(i as u32));
    }
    sim
}

fn windups(attackers: usize, physics: bool) -> SimWorld {
    let mut sim = encounter(attackers, physics);
    for i in 0..attackers {
        sim.agents.ai_state[i] = AI_ATTACK;
        sim.agents.attack_cd[i] = 60;
        sim.agents.attack_windup[i] = 2;
        sim.agents.rel_x_mm[i] = sim.player.x_mm + if i == 0 { 2040 } else { -2100 };
        sim.agents.rel_z_mm[i] = sim.player.z_mm;
        sim.agents.yaw_u16[i] = if i == 0 { 0 } else { 32768 };
        sim.agents.seed_id[i] = 0;
    }
    sim.step(PlayerIntent::default());
    for i in 0..attackers {
        assert_eq!(
            sim.agents.attack_windup[i],
            1,
            "agent {i}, state {}, cooldown {}, hitstop {}, position {:?}, player {:?}",
            sim.agents.ai_state[i],
            sim.agents.attack_cd[i],
            sim.hitstop_ticks,
            (sim.agents.rel_x_mm[i], sim.agents.rel_z_mm[i]),
            (sim.player.x_mm, sim.player.z_mm)
        );
    }
    sim.player.hp = 300;
    sim.player.guard_ticks = 0;
    sim.player.super_armor_ticks = 0;
    sim
}

#[test]
fn a_stale_clash_cannot_pay_for_a_new_attack_after_a_cut() {
    let mut sim = windups(1, true);
    let snap = &mut sim.combat_physics_v2.snapshot;
    snap.duelists[0].pos_mm[0] += 5000;
    snap.bind_active = true;
    for d in &mut snap.duelists[..2] {
        d.in_bind = true;
        d.parry_outcome = ParryOutcomeKind::ParryBind;
    }
    sim.step(PlayerIntent::default());
    assert!(!sim.combat_physics_snapshot().bind_active);
    assert_eq!(sim.player.hp, 290);
    assert_eq!(sim.agents.stun_ticks[0], 0);
    assert_eq!(sim.hitstop_ticks, 0);
}

#[test]
fn only_the_sword_caught_during_this_release_is_deflected() {
    let mut sim = windups(2, true);
    // Put agent 0 on the hero's blade at the start of this sweep. No
    // parry has yet been awarded. Agent 1 attacks from the other side.
    let snap = &mut sim.combat_physics_v2.snapshot;
    assert!(!snap.bind_active);
    let hero = snap.duelists[0];
    let other = snap
        .duelists
        .iter_mut()
        .find(|v| v.active && v.agent_idx == 0)
        .unwrap();
    other.blade_hilt_mm = hero.blade_hilt_mm;
    other.blade_tip_mm = hero.blade_tip_mm;
    other.crossguard_l_mm = hero.crossguard_l_mm;
    other.crossguard_r_mm = hero.crossguard_r_mm;
    sim.step(PlayerIntent::default());
    let snap = sim.combat_physics_snapshot();
    assert!(snap.deflects_agent(0));
    assert!(!snap.deflects_agent(1));
    assert_eq!(sim.player.hp, 290);
    assert_eq!(&sim.agents.stun_ticks[..2], &[45, 0]);
    let kinetic = crate::kernels::sum_kinetic_energy_scalar(
        &sim.agents.vel_x_mm[..2],
        &sim.agents.vel_z_mm[..2],
    );
    assert!(kinetic > 0);
    assert_eq!(sim.last_energy_checksum, kinetic);
    assert_eq!(sim.hitstop_ticks, 4);
    let reward = sim.player.qi_x10;
    let count = snap.bind_events_total;
    while sim.hitstop_ticks != 0 {
        sim.step(PlayerIntent::default());
        assert_eq!(sim.player.hp, 290);
        assert_eq!(sim.player.qi_x10, reward);
        assert_eq!(sim.combat_physics_snapshot().bind_events_total, count);
    }
    assert_eq!(&sim.agents.attack_windup[..2], &[0, 0]);
}

#[test]
fn a_tier_zero_blow_cannot_restore_an_already_wounded_hero() {
    let mut sim = windups(1, true);
    sim.player.hp = 17;
    sim.step(PlayerIntent::default());
    assert_eq!(sim.agents.attack_windup[0], 0);
    assert_eq!(sim.player.hp, 17);
}

#[test]
fn invulnerability_and_super_armor_are_evaluated_at_release() {
    for v2 in [true, false] {
        let mut sim = windups(1, v2);
        sim.player.ultimate_iframe_ticks = 4;
        sim.step(PlayerIntent::default());
        assert_eq!(sim.player.hp, 300);
        assert_eq!(sim.agents.attack_windup[0], 0);
        let mut sim = windups(1, v2);
        sim.player.super_armor_ticks = 4;
        sim.step(PlayerIntent::default());
        assert_eq!(sim.player.hp, 296);
    }
}

fn crowd(count: usize) -> SimWorld {
    encounter(count, true)
}

#[test]
fn peaceful_constables_and_upstairs_opponents_cannot_take_attack_slots() {
    let mut sim = crowd(3);
    sim.agents.faction[0] = Faction::SixDoorsConstable as u8;
    sim.crime_heat_bps = 0;
    sim.agents.floor_level[1] = sim.player.floor_level + 1;
    sim.agents.elevation_mm[1] += 3600;
    simulate_steel(&mut sim, &PlayerIntent::default());
    let snap = sim.combat_physics_snapshot();
    assert_eq!(snap.active_duelist_count, 2);
    assert_eq!(snap.duelists[1].agent_idx, 2);
    assert_eq!(sim.combat_physics_v2.active_token_agents, [2, -1]);
    sim.crime_heat_bps = 1500;
    simulate_steel(&mut sim, &PlayerIntent::default());
    let snap = sim.combat_physics_snapshot();
    assert_eq!(snap.active_duelist_count, 3);
    assert!(snap.duelists[..3].iter().any(|d| d.agent_idx == 0));
    assert!(!snap.duelists[..3].iter().any(|d| d.agent_idx == 1));
}

#[test]
fn crossing_to_the_upper_floor_cancels_a_downstairs_swing() {
    let mut sim = crowd(1);
    sim.agents.attack_windup[0] = 1;
    sim.agents.floor_level[0] = sim.player.floor_level + 1;
    sim.agents.elevation_mm[0] += 3600;
    let hp = sim.player.hp;
    let start = (sim.player.x_mm, sim.player.z_mm);
    let hits = sim.step_tier0_agents(start, (0, 0));
    assert!(hits.is_none());
    assert_eq!(sim.player.hp, hp);
    assert_eq!(sim.agents.attack_windup[0], 0);
}

#[test]
fn a_cold_start_cannot_arm_every_actor_in_the_room() {
    let mut sim = crowd(8);
    let mut peak = 0;
    for step in 0..13 {
        for i in 0..8 {
            let order = (step + i) % 8;
            // Rotate eligibility and proximity without advancing the hero.
            sim.agents.rel_x_mm[i] = sim.player.x_mm
                + if i % 2 == 0 {
                    1220 + order as i32 * 64
                } else {
                    -1220 - order as i32 * 64
                };
            sim.agents.rel_z_mm[i] = sim.player.z_mm + (i as i32 - 4) * 60;
        }
        sim.step(PlayerIntent::default());
        let pending = sim.agents.attack_windup[..8]
            .iter()
            .filter(|&&t| t > 0)
            .count();
        peak = peak.max(pending);
        assert!(
            pending <= usize::from(MAX_ACTIVE_ATTACK_TOKENS),
            "{step} / {pending}"
        );
    }
    assert_eq!(peak, usize::from(MAX_ACTIVE_ATTACK_TOKENS));
}

#[test]
fn the_nearest_fifteen_still_use_distance_then_actor_order() {
    let mut sim = crowd(32);
    for n in 0..12 {
        let mut order = vec![];
        for i in 0..32 {
            let r = if n == 0 {
                3500
            } else {
                ((31 - i + n * 3) * 7919 % 24_000) as i32
            };
            sim.agents.rel_x_mm[i] = sim.player.x_mm + r;
            sim.agents.rel_z_mm[i] = sim.player.z_mm;
            if r <= 18_000 {
                order.push((r, i as i32));
            }
        }
        order.sort_unstable();
        simulate_steel(&mut sim, &PlayerIntent::default());
        let snapshot = sim.combat_physics_snapshot();
        let ids: Vec<_> = snapshot.duelists[1..usize::from(snapshot.active_duelist_count)]
            .iter()
            .map(|v| v.agent_idx)
            .collect();
        assert_eq!(
            ids,
            order.into_iter().take(15).map(|v| v.1).collect::<Vec<_>>()
        );
    }
}

#[test]
fn two_committed_attacks_keep_their_blades_when_a_crowd_overtakes_them() {
    let mut sim = crowd(18);
    for i in 0..18 {
        sim.agents.rel_x_mm[i] =
            sim.player.x_mm + if i < 16 { 1200 + (i as i32) * 15 } else { 1950 };
        sim.agents.rel_z_mm[i] = sim.player.z_mm;
        sim.agents.attack_cd[i] = if i < 16 { 0 } else { 60 };
        sim.agents.attack_windup[i] = if i < 16 { 0 } else { 1 };
    }
    simulate_steel(&mut sim, &PlayerIntent::default());
    // Keep the closest available thirteen, then both swords in progress.
    assert_eq!(sim.combat_physics_v2.active_token_agents, [16, 17]);
    let snap = &mut sim.combat_physics_v2.snapshot;
    assert_eq!(snap.active_duelist_count, 16);
    for n in 1..=13 {
        assert_eq!(snap.duelists[n].agent_idx, n as i32 - 1);
    }
    assert_eq!(snap.duelists[14].agent_idx, 16);
    assert_eq!(snap.duelists[15].agent_idx, 17);
    for guard in &snap.duelists[14..] {
        assert_eq!(guard.guard_stance, GuardStanceV2::DiagonalSlash);
    }
    let hero = snap.duelists[0];
    let other = &mut snap.duelists[14];
    other.blade_hilt_mm = hero.blade_hilt_mm;
    other.blade_tip_mm = hero.blade_tip_mm;
    other.crossguard_l_mm = hero.crossguard_l_mm;
    other.crossguard_r_mm = hero.crossguard_r_mm;
    sim.player.guard_ticks = 0;
    sim.player.hp = 300;
    sim.step(PlayerIntent::default());
    let snap = sim.combat_physics_snapshot();
    assert!(snap.deflects_agent(16));
    assert_eq!(sim.agents.stun_ticks[16], 45);
    assert!(snap.duelists.iter().any(|d| d.active && d.agent_idx == 17));
}

#[test]
fn cooldown_does_not_resurrect_a_stunned_distant_or_peaceful_swing() {
    let mut sim = crowd(3);
    sim.agents.attack_windup[..3].fill(1);
    sim.agents.attack_cd[..3].fill(58);
    sim.agents.stun_ticks[0] = 2;
    sim.agents.rel_x_mm[1] = sim.player.x_mm + 32_000;
    sim.agents.faction[2] = Faction::SixDoorsConstable as u8;
    sim.crime_heat_bps = 0;
    sim.step(PlayerIntent::default());
    assert_eq!(&sim.agents.attack_windup[..3], &[0, 0, 0]);
    assert_eq!(&sim.agents.attack_cd[..3], &[57, 57, 57]);
    sim.player.hp = 300;
    sim.agents.rel_x_mm[1] = sim.player.x_mm + 1250;
    sim.crime_heat_bps = 1550;
    for _ in 0..4 {
        sim.step(PlayerIntent::default());
    }
    assert_eq!(sim.player.hp, 300);
}

#[test]
fn activation_boundaries_cut_trajectories_and_grants_without_replaying_old_hits() {
    let mut sim = crowd(2);
    simulate_steel(&mut sim, &PlayerIntent::default());
    assert_eq!(sim.combat_physics_snapshot().active_duelist_count, 3);
    let tokens = sim.combat_physics_v2.active_token_agents;
    assert!(tokens.into_iter().all(|v| v >= 0));
    sim.set_combat_physics_v2_enabled(true);
    assert_eq!(sim.combat_physics_v2.active_token_agents, tokens);
    sim.combat_physics_v2.snapshot.bind_events_total = 12;
    sim.combat_physics_v2.snapshot.bind_active = true;
    sim.set_combat_physics_v2_enabled(false);
    assert_eq!(sim.combat_physics_snapshot().active_duelist_count, 0);
    assert!(!sim.combat_physics_snapshot().bind_active);
    sim.set_combat_physics_v2_enabled(true);
    assert_eq!(sim.combat_physics_v2.active_token_agents, [-1, -1]);
    assert_eq!(sim.parity_ai_v2.director.active_count, 0);
    sim.player.x_mm += 480;
    sim.step(PlayerIntent::default());
    assert_eq!(&sim.agents.attack_windup[..2], &[0, 0]);
    let snap = sim.combat_physics_snapshot();
    assert_eq!(snap.bind_events_total, 12);
    assert_eq!(snap.duelists[0].blade_vel_tip_mm_s, [0; 3]);
}

#[test]
fn next_step_grants_are_part_of_the_enabled_physics_hash() {
    let mut sim = crowd(3);
    simulate_steel(&mut sim, &PlayerIntent::default());
    let before = sim.combat_physics_v2.state_hash();
    sim.combat_physics_v2.active_token_agents.fill(-1);
    assert_ne!(sim.combat_physics_v2.state_hash(), before);
}

fn reindex(sim: &mut SimWorld) {
    sim.scene_collision_accel = SceneCollisionAccel::build(&sim.scene, &sim.aegis_wall_boxes);
}

fn simulate_steel(sim: &mut SimWorld, intent: &PlayerIntent) {
    let command = sim.take_hero_command(intent);
    sim.step_combat_physics_v2_tick(command, None);
}

fn opponents(positions: &[(i32, i32)]) -> SimWorld {
    let mut sim = crowd(positions.len());
    sim.player.yaw_u16 = 0;
    for (i, &(x, z)) in positions.iter().enumerate() {
        sim.agents.rel_x_mm[i] = sim.player.x_mm + x;
        sim.agents.rel_z_mm[i] = sim.player.z_mm + z;
        sim.agents.attack_cd[i] = 30;
    }
    sim
}

fn push() -> PlayerIntent {
    PlayerIntent {
        freeform_shove_pressed: true,
        aim_x: i16::MAX,
        ..Default::default()
    }
}

fn issued(
    actor: u32,
    weapon: jianghu_core::WeaponClass,
    mask: u8,
    frozen: bool,
) -> ValidatedCombatCommand {
    ValidatedCombatCommand::validate(
        actor,
        CombatBodyIntent {
            commit_mask_u8: mask,
            guard_stance: GuardStanceV2::SideLeft,
            ..Default::default()
        },
        weapon,
        900,
        frozen,
    )
}

fn pushed(sim: &SimWorld) -> Vec<i32> {
    sim.combat_physics_snapshot()
        .duelists
        .iter()
        .filter(|d| d.active && d.zmp_event != combat_physics::ZmpBalanceEventKind::None)
        .map(|d| d.agent_idx)
        .collect()
}

#[test]
fn shove_chooses_the_nearest_reachable_opponent_in_front() {
    let mut sim = opponents(&[(-950, 0), (250, 1100), (1510, 0), (1500, 0)]);
    simulate_steel(&mut sim, &push());
    assert_eq!(pushed(&sim), [3]);
    assert_eq!(&sim.agents.stun_ticks[..4], &[0, 0, 0, 18]);
    assert_eq!(sim.agents.vel_x_mm[3], 3800);
    assert_eq!(sim.agents.vel_z_mm[3], 0);
    assert_eq!(sim.combat_physics_snapshot().duelists[1].agent_idx, 0);
}

#[test]
fn missing_a_shove_cannot_stun_an_enemy_or_move_distant_furniture() {
    for at in [(9_000, 0), (1_851, 0), (-700, 0), (600, 950), (0, 0)] {
        let mut sim = opponents(&[at]);
        let props = sim.scene.destroyed_prop_count();
        simulate_steel(&mut sim, &push());
        assert_eq!(sim.agents.stun_ticks[0], 0, "{at:?}");
        assert!(pushed(&sim).is_empty());
        assert_eq!(sim.scene.destroyed_prop_count(), props);
    }
}

#[test]
fn a_solid_wall_blocks_a_shove_as_well_as_an_ordinary_release() {
    let mut sim = opponents(&[(1_000, 0)]);
    let (x, z) = (sim.player.x_mm, sim.player.z_mm);
    sim.aegis_wall_boxes.push(crate::aegis_crowd::SolidBox2dMm {
        min_x_mm: x + 500,
        max_x_mm: x + 570,
        min_z_mm: z - 500,
        max_z_mm: z + 500,
    });
    reindex(&mut sim);
    simulate_steel(&mut sim, &push());
    assert!(pushed(&sim).is_empty());
    assert_eq!(sim.agents.stun_ticks[0], 0);
    sim.agents.attack_windup[0] = 1;
    let hp = sim.player.hp;
    assert!(sim.step_tier0_agents((x, z), (0, 0)).is_none());
    assert_eq!(sim.player.hp, hp);
    assert_eq!(sim.agents.attack_windup[0], 0);
}

#[test]
fn only_the_selected_command_can_authorize_a_shove() {
    let mut sim = opponents(&[(1_300, 0)]);
    let gear = sim.hero_build.weapon_class;
    let bit = CombatBodyIntent::BIND_PUSH_BIT;
    // Guard overrides a simultaneous raw edge.
    sim.submit_validated_combat_command(issued(0, gear, 0, false));
    simulate_steel(&mut sim, &push());
    assert!(pushed(&sim).is_empty());
    assert_eq!(
        sim.combat_physics_snapshot().duelists[0].guard_stance,
        GuardStanceV2::SideLeft
    );
    // A queued shove survives hitstop and is consumed exactly once.
    sim.submit_validated_combat_command(issued(0, gear, bit, false));
    sim.hitstop_ticks = 1;
    sim.step(PlayerIntent::default());
    assert!(pushed(&sim).is_empty());
    sim.step(PlayerIntent {
        aim_x: i16::MAX,
        ..Default::default()
    });
    assert_eq!(pushed(&sim), [0]);
    let check = crate::kernels::sum_kinetic_energy_scalar(
        &sim.agents.vel_x_mm[..1],
        &sim.agents.vel_z_mm[..1],
    );
    assert_eq!(sim.last_energy_checksum, check);
    assert!(check > 0);
    sim.step(PlayerIntent::default());
    assert!(pushed(&sim).is_empty());
}

#[test]
fn wrong_actor_stale_equipment_freeze_and_feint_cannot_authorize_a_shove() {
    let mut sim = opponents(&[(1_300, 0)]);
    let gear = sim.hero_build.weapon_class;
    let bit = CombatBodyIntent::BIND_PUSH_BIT;
    for command in [
        issued(7, gear, bit, false),
        issued(0, gear.next(), bit, false),
        issued(0, gear, bit, true),
        issued(0, gear, bit | CombatBodyIntent::FEINT_CANCEL_BIT, false),
    ] {
        sim.submit_validated_combat_command(command);
        simulate_steel(&mut sim, &PlayerIntent::default());
        assert!(pushed(&sim).is_empty());
        assert_eq!(sim.combat_physics_snapshot().duelists[0].weapon, gear);
    }
    simulate_steel(
        &mut sim,
        &PlayerIntent {
            freeform_feint_cancel: true,
            ..push()
        },
    );
    assert!(pushed(&sim).is_empty());
    sim.submit_validated_combat_command(issued(0, gear, bit, false));
    sim.set_combat_physics_v2_enabled(false);
    sim.set_combat_physics_v2_enabled(true);
    simulate_steel(&mut sim, &PlayerIntent::default());
    assert!(pushed(&sim).is_empty());
}

// Three foes are close. Only the one beyond the open side of the corner
// can take a turn. A blocked blade must not enter the parry solver either.
#[test]
fn opponents_in_a_closed_room_cannot_reserve_a_turn() {
    let mut sim = opponents(&[(900, 0), (1000, 50), (1350, 650)]);
    let (x, z) = (sim.player.x_mm, sim.player.z_mm);
    sim.agents.attack_cd[..3].fill(0);
    sim.aegis_wall_boxes.push(crate::aegis_crowd::SolidBox2dMm {
        min_x_mm: x + 500,
        max_x_mm: x + 570,
        min_z_mm: z - 150,
        max_z_mm: z + 150,
    });
    reindex(&mut sim);
    simulate_steel(&mut sim, &PlayerIntent::default());
    assert_eq!(sim.combat_physics_v2.active_token_agents, [2, -1]);
    assert_eq!(sim.combat_physics_snapshot().active_duelist_count, 2);
    assert!(sim.step_tier0_agents((x, z), (0, 0)).is_none());
    assert_eq!(sim.agents.attack_windup[..3], [0, 0, 16]);
}

#[test]
fn an_upstairs_partition_blocks_both_steel_and_impact_but_a_parapet_does_not() {
    let mut sim = opponents(&[(1300, 0)]);
    let (x, z) = (sim.player.x_mm, sim.player.z_mm);
    let mut panel = sim.scene.walls[0].clone();
    panel.floor_level = 1;
    panel.is_stone_parapet = false;
    panel.min_x = x + 500;
    panel.max_x = x + 580;
    panel.min_z = z - 500;
    panel.max_z = z + 500;
    sim.scene.walls = vec![panel];
    sim.player.floor_level = 1;
    sim.agents.floor_level[0] = 1;
    sim.agents.attack_cd[0] = 0;
    simulate_steel(&mut sim, &push());
    assert!(pushed(&sim).is_empty());
    assert_eq!(sim.combat_physics_snapshot().active_duelist_count, 1);
    assert_eq!(sim.combat_physics_v2.active_token_agents, [-1, -1]);
    sim.scene.walls[0].is_stone_parapet = true;
    simulate_steel(&mut sim, &push());
    assert_eq!(pushed(&sim), [0]);
}

fn table_beyond_wall(panel: i32) -> SimWorld {
    let mut sim = opponents(&[(1000, 0)]);
    let (x, z) = (sim.player.x_mm, sim.player.z_mm);
    sim.scene.props.truncate(1);
    let p = &mut sim.scene.props[0];
    p.id = 0;
    p.kind = jianghu_world::PropKind::TeaTable;
    p.is_destroyed = false;
    p.floor_level = 0;
    p.x_mm = x + 2250;
    p.y_mm = sim.player.elevation_mm;
    p.z_mm = z;
    p.hp = p.kind.max_hp();
    p.max_hp = p.hp;
    sim.set_combat_physics_v2_enabled(false);
    sim.set_combat_physics_v2_enabled(true);
    sim.aegis_wall_boxes.push(crate::aegis_crowd::SolidBox2dMm {
        min_x_mm: x + panel,
        max_x_mm: x + panel + 100,
        min_z_mm: z - 1600,
        max_z_mm: z + 1600,
    });
    reindex(&mut sim);
    sim
}

#[test]
fn the_wall_stops_the_shoved_opponent_and_the_secondary_furniture_hit() {
    for panel in [1350, 1950, 2600] {
        let mut sim = table_beyond_wall(panel);
        let hp = sim.scene.props[0].hp;
        simulate_steel(&mut sim, &push());
        assert_eq!(pushed(&sim), [0]);
        let p = &sim.scene.props[0];
        assert_eq!(p.hp < hp, panel > 2250, "panel {panel}");
        if panel < 2250 {
            assert_eq!(sim.destructibles_v2.awake_count(), 0);
            assert_eq!(sim.destructibles_v2.broken_total, 0);
        }
    }
}

fn empty_mezzanine() -> SimWorld {
    let mut sim = opponents(&[(1000, 0)]);
    sim.set_combat_physics_v2_enabled(false);
    // Keep the authored buildings and stairs. Isolate the walking surface
    // from furniture and walls in this fixture.
    sim.scene.walls.clear();
    sim.scene.props.clear();
    sim.set_combat_physics_v2_enabled(true);
    sim
}

fn push_expects(mut sim: SimWorld, x: i32, z: i32, y: i32, yaw: u16, fall: bool) {
    sim.player.yaw_u16 = yaw;
    sim.player.x_mm = x - cos_bps(yaw) / 10;
    sim.player.z_mm = z - sin_bps(yaw) / 10;
    sim.player.floor_level = 1;
    sim.player.elevation_mm = y;
    sim.agents.floor_level[0] = 1;
    sim.agents.rel_x_mm[0] = x;
    sim.agents.rel_z_mm[0] = z;
    sim.agents.elevation_mm[0] = y;
    simulate_steel(&mut sim, &push());
    let snap = sim.combat_physics_snapshot();
    assert_eq!(pushed(&sim), [0]);
    let expected = if fall {
        combat_physics::ZmpBalanceEventKind::StairDismount
    } else {
        combat_physics::ZmpBalanceEventKind::SlipStep
    };
    assert_eq!(snap.duelists[1].zmp_event, expected);
    assert_eq!(snap.zmp_stair_dismounts_total, u32::from(fall));
}

#[test]
fn shoving_along_a_gallery_uses_its_floor_instead_of_street_height() {
    let sim = empty_mezzanine();
    let (x, z, y) = sim
        .scene
        .buildings
        .iter()
        .find_map(|b| {
            if sim.scene.building_floors_count(b.id) < 2 || b.max_x - b.min_x < 4200 {
                return None;
            }
            let (x, z) = ((b.min_x + b.max_x) / 2, (b.min_z + b.max_z) / 2);
            let (level, y, on_stair) = sim.scene.sample_stair_and_elevation(Some(b.id), x, z, 1);
            if level != 1 || on_stair || y - sim.scene.ground_height_mm(x + 1200, z) < 450 {
                return None;
            }
            for px in [x - 1000, x, x + 1200] {
                if sim.scene.building_containing(px, z)?.id != b.id
                    || sim.scene.sample_stair_and_elevation(Some(b.id), px, z, 1) != (1, y, false)
                {
                    return None;
                }
            }
            Some((x, z, y))
        })
        .expect("flat gallery over a lower street");
    push_expects(sim, x, z, y, 0, false);
}

#[test]
fn shoving_down_an_authored_flight_of_stairs_still_causes_a_fall() {
    let sim = empty_mezzanine();
    let (x, z, y, yaw) = sim
        .scene
        .stairs
        .iter()
        .find_map(|st| {
            if st.to_floor != 1 {
                return None;
            }
            let cx = (st.min_x + st.max_x) / 2;
            let cz = (st.min_z + st.max_z) / 2;
            let (x, z, yaw) = match st.ascend_axis {
                0 => (st.max_x, cz, 32768),
                1 => (st.min_x, cz, 0),
                2 => (cx, st.max_z, 49152),
                _ => (cx, st.min_z, 16384),
            };
            let x2 = x + cos_bps(yaw) * 1200 / 10000;
            let z2 = z + sin_bps(yaw) * 1200 / 10000;
            let (level, y, true) =
                sim.scene
                    .sample_stair_and_elevation(Some(st.building_id), x, z, 1)
            else {
                return None;
            };
            if level != 1
                || sim.scene.building_containing(x, z)?.id != st.building_id
                || sim.scene.building_containing(x2, z2)?.id != st.building_id
            {
                return None;
            }
            let (_, bottom, true) =
                sim.scene
                    .sample_stair_and_elevation(Some(st.building_id), x2, z2, 1)
            else {
                return None;
            };
            (y - bottom >= 450).then_some((x, z, y, yaw))
        })
        .expect("descend at least 450 mm on one flight");
    push_expects(sim, x, z, y, yaw, true);
}

#[test]
fn distance_uses_height_and_a_stale_queued_weapon_cannot_push() {
    let mut sim = opponents(&[(1000, 0)]);
    sim.agents.elevation_mm[0] += 1800;
    simulate_steel(&mut sim, &push());
    assert!(pushed(&sim).is_empty());
    sim.agents.elevation_mm[0] = sim.player.elevation_mm;
    let gear = sim.hero_build.weapon_class;
    sim.submit_validated_combat_command(issued(0, gear, CombatBodyIntent::BIND_PUSH_BIT, false));
    sim.hero_build.weapon_class = gear.next();
    simulate_steel(&mut sim, &PlayerIntent::default());
    assert!(pushed(&sim).is_empty());
    assert_eq!(
        sim.combat_physics_snapshot().duelists[0].weapon,
        gear.next()
    );
}

#[test]
fn the_full_segment_uses_every_touched_cell_and_keeps_the_linear_fallback() {
    use crate::aegis_crowd::{SolidBox2dMm, has_clear_los_mm};
    let mut sim = opponents(&[(900, 0)]);
    // Deliberately put more than the four crowd constraints before the
    // one solid partition in the middle of a three-cell path.
    let mut walls = vec![
        SolidBox2dMm {
            min_x_mm: -600,
            max_x_mm: -400,
            min_z_mm: 30,
            max_z_mm: 300
        };
        9
    ];
    walls.push(SolidBox2dMm {
        min_x_mm: 510,
        max_x_mm: 680,
        min_z_mm: -300,
        max_z_mm: 300,
    });
    sim.aegis_wall_boxes = walls;
    reindex(&mut sim);
    assert!(sim.scene_collision_accel.aegis_all_in_grid);
    let test = |world: &SimWorld| {
        for x in [-320_000, -8050, -600, -1, 0, 1500, 8001, 300_000] {
            for z in [-4800, -301, -300, 0, 300, 301, 2300] {
                for end in [[9200, z], [18770, 0], [-9500, z], [-8750, -z], [x, z]] {
                    let query = world.clear_impact_path(0, [x, z], end);
                    assert_eq!(
                        query,
                        has_clear_los_mm(x, z, end[0], end[1], &world.aegis_wall_boxes)
                    );
                }
            }
        }
    };
    assert!(!sim.clear_impact_path(0, [-8010, 0], [8010, 0]));
    assert!(sim.clear_impact_path(0, [-8010, 301], [8010, 301]));
    test(&sim);
    sim.aegis_wall_boxes.pop();
    reindex(&mut sim);
    test(&sim);
    sim.aegis_wall_boxes.push(SolidBox2dMm {
        min_x_mm: 289_999,
        max_x_mm: 290_001,
        min_z_mm: -600,
        max_z_mm: 600,
    });
    reindex(&mut sim);
    assert!(!sim.scene_collision_accel.aegis_all_in_grid);
    test(&sim);
}
