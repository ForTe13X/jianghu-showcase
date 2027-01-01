//! A world slot must have one outcome regardless of what was on screen before it.
use super::*;
use crate::PlayerIntent;
use jianghu_core::ContentRegistry;
use jianghu_world::PropKind;

fn world(physics: bool) -> SimWorld {
    let mut sim = SimWorld::new(42, 512, 48, &ContentRegistry::default());
    sim.set_combat_physics_v2_enabled(physics);
    sim
}

fn break_prop(sim: &mut SimWorld, kind: PropKind) {
    let index = sim
        .scene
        .props
        .iter()
        .position(|p| p.kind == kind && !p.is_destroyed)
        .unwrap();
    assert!(sim.damage_prop(index, 100_000, 0, false));
    assert!(sim.scene.props[index].is_destroyed);
}

#[test]
fn loading_discards_unsaved_hazards_and_rebuilds_physics_from_intact_props() {
    for enabled in [true, false] {
        let mut sim = world(enabled);
        sim.chest_opened[0] = true;
        sim.hero_build.pantry.lotus_receipts = 3;
        sim.last_local_receipt = 3;
        sim.windows_breached_total = 7;
        let snap = sim.export_world_save_v2();
        let before = snap.to_json_pretty().unwrap();
        let window = sim.scene.breakable_windows[0];
        sim.player.x_mm = window.x_mm;
        sim.player.z_mm = window.z_mm;
        sim.player.elevation_mm = window.base_y_mm;
        assert!(sim.try_breach_nearby_window());
        break_prop(&mut sim, PropKind::WineJar);
        break_prop(&mut sim, PropKind::PowderKeg);
        assert!(!sim.pending_keg_blasts.is_empty());
        assert!(!sim.substance_pools.is_empty());
        assert!(sim.debris.iter().any(|p| p.active));
        assert!(!sim.decals.is_empty());
        assert!(sim.scene.breakable_windows.iter().any(|w| w.is_broken));

        let mut fresh = world(enabled);
        fresh.apply_world_save_v2(&snap).unwrap();
        sim.apply_save_snapshot(&SaveSnapshot::from_json(&before).unwrap())
            .unwrap();
        assert_eq!(sim.world_loads(), 1);
        assert_eq!(sim.windows_breached_total, 7);
        assert_eq!(sim.hero_build.pantry.lotus_receipts, 3);
        assert_eq!(sim.last_local_receipt, 3);
        assert!(sim.chest_opened[0]);
        assert_eq!(sim.combat_physics_snapshot().enabled, enabled);
        assert!(
            sim.scene
                .props
                .iter()
                .all(|p| !p.is_destroyed && p.hp == p.max_hp && p.hit_flash == 0)
        );
        assert!(sim.scene.breakable_windows.iter().all(|w| !w.is_broken));
        assert!(sim.substance_pools.is_empty() && sim.pending_keg_blasts.is_empty());
        assert!(sim.decals.is_empty() && sim.debris.iter().all(|p| !p.active));
        assert_eq!(sim.debris_cursor, 0);
        assert!(sim.damage_popups.is_empty() && sim.vfx_queue.is_empty());
        assert_eq!(sim.audio_queue.len(), 1);
        assert_eq!(sim.destructibles_snapshot(), fresh.destructibles_snapshot());
        assert_eq!(sim.export_world_save_v2(), fresh.export_world_save_v2());
        assert_eq!(
            sim.rng.all_states(),
            snap.world_v2.as_ref().unwrap().rng.all_states()
        );
        assert_eq!(sim.state_hash(), fresh.state_hash());
    }
}

#[test]
fn a_used_world_and_a_cold_load_follow_the_same_commands_and_rng_streams() {
    let mut used = world(true);
    for step in 0..24 {
        used.step(PlayerIntent {
            move_x: 900,
            jump_pressed: step == 1,
            ..Default::default()
        });
    }
    let snap = used.export_world_save_v2();
    let mut cold = world(true);
    cold.apply_save_snapshot(&snap).unwrap();
    for _ in 0..36 {
        used.step(PlayerIntent {
            move_z: -480,
            ..Default::default()
        });
    }
    break_prop(&mut used, PropKind::WineJar);
    used.npc_nav.node_congestion.fill(12);
    used.npc_nav.mark_edge_blocked(0, 1, 90);
    used.npc_nav.occupancy.reservations_total += 100;
    used.npc_nav.graph.adj[0].clear();
    used.apply_save_snapshot(&snap).unwrap();
    assert_eq!(used.npc_nav.node_congestion, cold.npc_nav.node_congestion);
    assert_eq!(used.npc_nav.occupancy, cold.npc_nav.occupancy);
    assert_eq!(
        used.npc_nav.blocked_edges_recorded_total,
        cold.npc_nav.blocked_edges_recorded_total
    );
    assert_eq!(
        used.npc_nav.graph.adj[0].len(),
        cold.npc_nav.graph.adj[0].len()
    );
    let first = used.state_hash();
    used.apply_save_snapshot(&snap).unwrap();
    assert_eq!(used.world_loads(), 2);
    assert_eq!(used.state_hash(), first);
    assert_eq!(used.export_world_save_v2(), cold.export_world_save_v2());
    for t in 0..60 {
        let intent = PlayerIntent {
            move_x: 600,
            dash_pressed: t == 4,
            ..Default::default()
        };
        used.step(intent);
        cold.step(intent);
        assert_eq!(used.rng.all_states(), cold.rng.all_states(), "step {t}");
        assert_eq!(used.state_hash(), cold.state_hash(), "step {t}");
    }
}

#[test]
fn invalid_world_and_valid_character_imports_never_replace_the_current_scene() {
    let mut sim = world(true);
    let mut invalid = sim.export_world_save_v2();
    let v1 = sim.export_save_snapshot();
    invalid.world_seed += 1;
    break_prop(&mut sim, PropKind::WineJar);
    let before = sim.state_hash();
    let pending = sim.audio_queue.len();
    let streams = sim.rng.all_states();
    assert!(sim.apply_save_snapshot(&invalid).is_err());
    assert_eq!(sim.state_hash(), before);
    assert_eq!(sim.audio_queue.len(), pending);
    assert_eq!(sim.world_loads(), 0);
    sim.apply_save_snapshot(&v1).unwrap();
    assert_eq!(sim.world_loads(), 0);
    assert_eq!(sim.scene.destroyed_prop_count(), 1);
    assert!(!sim.substance_pools.is_empty());
    assert_eq!(sim.rng.all_states(), streams);
}
