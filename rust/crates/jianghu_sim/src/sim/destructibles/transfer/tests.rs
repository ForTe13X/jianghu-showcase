use super::*;

fn town(rows: &[(PropKind, i32, u8)]) -> SimWorld {
    let mut w = SimWorld::new(42, 128, 32, &ContentRegistry::default());
    w.player.x_mm = 0;
    w.player.z_mm = 0;
    w.player.floor_level = 0;
    w.scene.props.truncate(rows.len());
    assert_eq!(w.scene.props.len(), rows.len());
    for (i, &(kind, x, level)) in rows.iter().enumerate() {
        let p = &mut w.scene.props[i];
        p.kind = kind;
        p.id = i as u16;
        p.is_destroyed = false;
        p.floor_level = level;
        p.x_mm = x;
        p.y_mm = i32::from(level) * 3450;
        p.z_mm = 0;
        p.building_id = None;
        p.max_hp = kind.max_hp();
        p.hp = p.max_hp;
        p.hit_flash = 0;
    }
    w.set_combat_physics_v2_enabled(true);
    w
}

#[test]
fn crossing_the_boundary_rebinds_by_scene_index_and_keeps_the_survivors_motion() {
    let mut w = town(&[
        (PropKind::WineJar, 1000, 0),
        (PropKind::TeaTable, 9200, 0),
        (PropKind::WoodBench, 26000, 0),
    ]);
    assert!(w.destructibles_v2.scene_slot(2).is_none());
    assert!(!w.damage_prop(1, 5, 0, false));
    assert!(w.damage_prop(0, 1000, 0, false));
    let b = &mut w.destructibles_v2;
    let j = b.scene_slot(1).unwrap();
    b.pos_x[j] += 100;
    b.quiet_ticks[j] = 3;
    b.dual_penalty_k[j] += 99;
    let old = b.clone();
    w.player.x_mm = 7999;
    w.follow_scene_props();
    assert_eq!(w.destructibles_v2.center_x_mm, 0);
    w.player.x_mm = 8000;
    w.follow_scene_props();
    let b = &w.destructibles_v2;
    let i = b.scene_slot(1).unwrap();
    assert_ne!(i, j);
    assert!(b.scene_slot(0).is_none());
    assert!(b.scene_slot(2).is_some());
    assert_eq!(b.pos_x[i], old.pos_x[j]);
    assert_eq!(b.vel_x[i], old.vel_x[j]);
    assert_ne!(b.vel_x[i], 0);
    assert_eq!(b.omega_y[i], old.omega_y[j]);
    assert_eq!(b.quiet_ticks[i], 3);
    assert_eq!(b.active_mask[i], 1);
    assert_eq!(b.dual_penalty_k[i], old.dual_penalty_k[j]);
    assert_eq!(b.hp_bps[i], old.hp_bps[j]);
    assert_eq!(b.broken_total, 1);
    assert_eq!(w.destructibles_snapshot().props[i].scene_prop_idx, 1);

    // Leave the whole district, and return. The body rests again, still chipped.
    w.player.x_mm = 60000;
    w.follow_scene_props();
    assert_eq!(w.destructibles_v2.count, 0);
    w.player.x_mm = 0;
    w.follow_scene_props();
    let b = &w.destructibles_v2;
    assert!(b.scene_slot(0).is_none());
    let i = b.scene_slot(1).unwrap();
    assert_eq!(b.active_mask[i], 0);
    assert_eq!(b.hp_bps[i], old.hp_bps[j]);
    assert_eq!(w.destructible_break_history.len(), 1);
}

#[test]
fn a_strike_on_arrival_uses_the_destination_even_before_the_next_physics_step() {
    let mut w = town(&[(PropKind::WineJar, 0, 0), (PropKind::TeaTable, 36100, 0)]);
    assert!(w.destructibles_v2.scene_slot(1).is_none());
    w.player.x_mm = 36000;
    w.apply_area_effect(crate::sim::AreaStrike {
        center_mm: [36000, 0],
        aim_yaw: 0,
        radius_mm: 1200,
        arc_half_u16: 32767,
        damage: 4,
        knock_speed: 0,
        stun: 0,
        chill: 0,
        burn: 0,
        fiery: false,
        axis: ElemAxis::Ice,
        cast: None,
    });
    let b = &w.destructibles_v2;
    assert!(b.scene_slot(0).is_none());
    let i = b.scene_slot(1).unwrap();
    assert_eq!(b.active_mask[i], 1);
    assert!(w.scene.props[1].hp < w.scene.props[1].max_hp);
    assert_eq!(b.hp_bps[i], impacts::durability(&w.scene.props[1]));
}

#[test]
fn raid_reset_rearms_only_the_frontier_and_preserves_a_moving_table() {
    let mut w = town(&[
        (PropKind::PowderKeg, 50000, 0),
        (PropKind::PowderKeg, 45000, 0),
        (PropKind::TeaTable, 51900, 0),
    ]);
    w.player.x_mm = 50000;
    w.follow_scene_props();
    assert!(w.damage_prop(0, 1000, 0, true));
    assert!(w.damage_prop(1, 1000, 0, true));
    assert!(!w.damage_prop(2, 3, 0, false));
    let j = w.destructibles_v2.scene_slot(2).unwrap();
    let v = w.destructibles_v2.vel_x[j];
    assert_ne!(v, 0);
    assert_eq!(w.pending_keg_blasts.len(), 2);
    w.reset_raid_zones();
    assert!(w.pending_keg_blasts.is_empty());
    assert!(!w.scene.props[0].is_destroyed);
    assert!(w.scene.props[1].is_destroyed);
    let b = &w.destructibles_v2;
    assert!(b.scene_slot(1).is_none());
    let k = b.scene_slot(0).unwrap();
    assert!(!b.shattered[k]);
    assert_eq!(b.active_mask[k], 0);
    assert_eq!(b.hp_bps[k], b.kind[k].base_hp_bps());
    assert_eq!(b.vel_x[b.scene_slot(2).unwrap()], v);
    assert!(w.damage_prop(0, 1000, 0, true));
    assert_eq!(w.pending_keg_blasts.len(), 1);
    assert_eq!(w.destructible_break_history.len(), 3);
}

#[test]
fn a_delayed_chain_keeps_its_original_floor_after_the_player_leaves() {
    let mut w = town(&[
        (PropKind::PowderKeg, 200, 1),
        (PropKind::PowderKeg, 200, 0),
        (PropKind::PowderKeg, 1600, 1),
        (PropKind::WineJar, 5100, 1),
        (PropKind::WineJar, 5100, 0),
    ]);
    w.player.floor_level = 1;
    assert!(w.damage_prop(0, 1000, 0, true));
    w.player.floor_level = 0;
    assert_eq!(w.pending_keg_blasts[0].base_y_mm, 3450);
    for _ in 0..3 {
        w.step_keg_blasts();
    }
    assert_eq!(w.keg_explosions_total, 1);
    assert!(w.scene.props[2].is_destroyed);
    assert!(!w.scene.props[1].is_destroyed);
    assert!(!w.scene.props[3].is_destroyed);
    assert_eq!(w.pending_keg_blasts.len(), 1);
    assert_eq!(w.pending_keg_blasts[0].floor_level, 1);
    assert_eq!(w.pending_keg_blasts[0].chain_depth, 1);
    for _ in 0..10 {
        w.step_keg_blasts();
    }
    assert_eq!(w.keg_explosions_total, 2);
    assert!(w.scene.props[3].is_destroyed);
    assert!(!w.scene.props[4].is_destroyed);
    assert_eq!(w.destructible_break_history.len(), 3);
    assert!(w.pending_keg_blasts.is_empty());
}

#[test]
fn v2_hash_distinguishes_remote_damage_and_ordered_fuses_only_when_enabled() {
    let mut w = town(&[(PropKind::WineJar, 35000, 0), (PropKind::WineJar, 39000, 0)]);
    assert_eq!(w.destructibles_v2.count, 0);
    let clean = w.state_hash();
    w.scene.props[0].hp -= 1;
    let chipped = w.state_hash();
    assert_ne!(clean, chipped);
    w.scene.props[0].hp += 1;
    w.scene.props[1].hp -= 1;
    assert_ne!(chipped, w.state_hash());
    w.scene.props[1].hp += 1;
    assert_eq!(w.state_hash(), clean);
    for floor_level in [0, 1] {
        w.pending_keg_blasts.push(PendingKegBlast {
            floor_level,
            x_mm: 0,
            base_y_mm: 0,
            z_mm: 0,
            delay_ticks: 2,
            chain_depth: 0,
        });
    }
    let first = w.state_hash();
    w.pending_keg_blasts.reverse();
    assert_ne!(first, w.state_hash());
    w.set_combat_physics_v2_enabled(false);
    let disabled = w.state_hash();
    w.pending_keg_blasts.reverse();
    w.scene.props[1].hp -= 1;
    assert_eq!(disabled, w.state_hash());
}

#[test]
fn a_dense_district_uses_distance_then_scene_order_and_never_exceeds_the_capacity() {
    let mut w = town(&[(PropKind::TeaTable, 0, 0)]);
    let template = w.scene.props[0].clone();
    w.scene.props.resize(MAX_DESTRUCTIBLE_BODIES + 48, template);
    w.scene.props[0].x_mm = i32::MIN;
    w.scene.props[1].x_mm = i32::MAX;
    w.player.x_mm = 8600;
    w.follow_scene_props();
    let b = &w.destructibles_v2;
    assert_eq!(b.count, MAX_DESTRUCTIBLE_BODIES);
    for (i, &link) in b.scene_prop_idx.iter().enumerate() {
        assert_eq!(link, i as i32 + 2);
    }
}
