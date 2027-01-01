use super::*;

fn furniture(kinds: &[(PropKind, i32, u8)]) -> SimWorld {
    let mut world = SimWorld::new(42, 128, 32, &ContentRegistry::default());
    world.player.floor_level = 0;
    let (x, z) = (world.player.x_mm, world.player.z_mm);
    let y = world.scene.ground_height_mm(x, z);
    world.player.elevation_mm = y;
    world.scene.props.truncate(kinds.len());
    assert_eq!(world.scene.props.len(), kinds.len());
    for (i, &(kind, dx, level)) in kinds.iter().enumerate() {
        let p = &mut world.scene.props[i];
        p.id = i as u16;
        p.kind = kind;
        p.is_destroyed = false;
        p.floor_level = level;
        p.x_mm = x + dx;
        p.z_mm = z;
        p.y_mm = y + 3100 * i32::from(level);
        p.hp = kind.max_hp();
        p.max_hp = p.hp;
        p.hit_flash = 0;
    }
    world.set_combat_physics_v2_enabled(true);
    assert_eq!(world.destructibles_v2.count, kinds.len());
    world
}

#[test]
fn a_keg_blast_keeps_the_jars_cue_through_the_late_physics_pass() {
    // A full step also walks the market's compiled prop indices.
    let mut w = SimWorld::new(42, 128, 32, &ContentRegistry::default());
    w.set_combat_physics_v2_enabled(true);
    let (index, p) = w
        .scene
        .props
        .iter()
        .enumerate()
        .filter(|(_, p)| p.kind == PropKind::WineJar && p.floor_level == 0)
        .min_by_key(|(_, p)| p.x_mm.abs_diff(w.player.x_mm) + p.z_mm.abs_diff(w.player.z_mm))
        .unwrap();
    w.pending_keg_blasts.push(PendingKegBlast {
        floor_level: 0,
        base_y_mm: p.y_mm,
        x_mm: p.x_mm,
        z_mm: p.z_mm,
        delay_ticks: 0,
        chain_depth: 0,
    });
    w.step(PlayerIntent::default());
    let hit = w
        .destructible_break_events()
        .iter()
        .find(|hit| hit.scene_prop_idx == index as i32)
        .unwrap();
    let pos = hit.pos_mm;
    let cues = w
        .combat_vfx_events()
        .iter()
        .filter(|e| e.kind == CombatVfxEventKind::PropShatterCeramic && e.pos_mm == pos)
        .collect::<Vec<_>>();
    assert_eq!(cues.len(), 1);
    assert_eq!(cues[0].tick, w.tick);
    assert_eq!(cues[0].prop_kind, hit.kind);
    assert_eq!(cues[0].pos_mm, hit.pos_mm);
    assert_eq!(cues[0].dir_q16, hit.shatter_dir_q16);
    w.step(PlayerIntent::default());
    assert!(
        w.combat_vfx_events()
            .iter()
            .all(|e| e.kind != CombatVfxEventKind::PropShatterCeramic || e.pos_mm != pos)
    );
    let history = w.destructible_break_history();
    assert_eq!(
        (0..history.len())
            .filter_map(|i| history.get(i))
            .filter(|hit| hit.scene_prop_idx == index as i32)
            .count(),
        1
    );
}

#[test]
fn hitstop_and_disabled_physics_discard_only_transient_cues() {
    for enabled in [true, false] {
        let mut w = furniture(&[(PropKind::WoodBench, 200, 0)]);
        assert!(w.damage_prop(0, 160, 0, false));
        assert_eq!(w.combat_vfx_events().len(), 1);
        assert_eq!(w.destructible_break_events().len(), 1);
        w.set_combat_physics_v2_enabled(enabled);
        w.hitstop_ticks = 2;
        w.step(PlayerIntent::default());
        assert_eq!(w.hitstop_ticks, 1);
        assert!(w.combat_vfx_events().is_empty());
        assert!(w.acoustic_combat_events_v2.is_empty());
        assert!(w.destructible_break_events().is_empty());
        assert!(w.scene.props[0].is_destroyed);
        assert_eq!(w.destructible_break_history().len(), 1);
    }
}

#[test]
fn a_chip_survives_recentring_and_a_lethal_hit_fractures_exactly_once() {
    let mut w = furniture(&[(PropKind::WineJar, 200, 0)]);
    let slot = w.destructibles_v2.scene_slot(0).unwrap();
    // A reinforced jar keeps the same geometry and ceramic material.
    w.scene.props[0].max_hp = 96;
    w.scene.props[0].hp = 96;
    for (hp, expected) in [(68, 2267), (40, 1334), (12, 400)] {
        assert!(!w.damage_prop(0, 28, 0, false));
        assert_eq!(w.scene.props[0].hp, hp);
        assert_eq!(w.destructibles_v2.hp_bps[slot], expected);
        assert!(!w.destructibles_v2.shattered[slot]);
        assert_eq!(w.destructibles_v2.awake_count(), 1);
        assert!(w.destructible_break_history.is_empty());
        assert!(w.destructible_break_events_v2.is_empty());
    }
    w.sync_destructibles_v2_from_scene();
    assert_eq!(w.destructibles_v2.hp_bps[slot], 400);
    assert_eq!(w.destructibles_v2.awake_count(), 0);
    assert!(w.damage_prop(0, 12, 0, true));
    assert!(!w.damage_prop(0, 12, 0, false));
    assert!(w.scene.props[0].is_destroyed);
    assert_eq!(w.destructibles_v2.hp_bps[slot], 0);
    assert!(w.destructibles_v2.shattered[slot]);
    assert_eq!(w.destructibles_v2.broken_total, 1);
    assert_eq!(w.destructible_break_events_v2.len(), 1);
    assert!(w.destructible_break_events_v2[0].fiery);
    assert_eq!(w.destructible_break_history.len(), 1);
    w.sync_destructibles_v2_from_scene();
    assert!(w.destructibles_v2.scene_slot(0).is_none());
}

#[test]
fn a_narrow_strike_chips_only_the_front_while_the_wave_moves_the_rear() {
    let mut w = furniture(&[
        (PropKind::TeaTable, 1700, 0),
        (PropKind::TeaTable, -1700, 0),
        (PropKind::TeaTable, 1700, 1),
    ]);
    let y = w.player.elevation_mm + 900;
    let b = &w.destructibles_v2;
    let upper = b.scene_slot(2).unwrap();
    assert!(b.pos_y[upper].abs_diff(y) <= 3500);
    let max = w.scene.props[0].max_hp;
    let (x, z) = (w.player.x_mm, w.player.z_mm);
    let (_, smashed) = w.apply_area_effect(crate::sim::AreaStrike {
        center_mm: [x, z],
        aim_yaw: 0,
        radius_mm: 3000,
        arc_half_u16: 4096,
        damage: 8,
        knock_speed: 0,
        stun: 0,
        chill: 0,
        burn: 0,
        fiery: false,
        axis: ElemAxis::Ice,
        cast: None,
    });
    assert_eq!(smashed, 0);
    assert!((1..max).contains(&w.scene.props[0].hp));
    for _ in 0..12 {
        w.wake_area_props([x, y, z], 3000, 2400);
    }
    let b = &w.destructibles_v2;
    assert_eq!(b.awake_count(), 2);
    assert_eq!(b.active_mask[upper], 0);
    for (i, p) in w.scene.props.iter().enumerate() {
        let slot = b.scene_slot(i).unwrap();
        if i != 0 {
            assert_eq!(p.hp, max);
        }
        assert_eq!(b.hp_bps[slot], durability(p));
        assert!(!b.shattered[slot]);
    }
    assert_eq!(b.broken_total, 0);
    assert!(w.destructible_break_history.is_empty());
}

#[test]
fn a_shove_on_the_upper_storey_arms_only_its_own_keg_once() {
    let mut w = furniture(&[(PropKind::PowderKeg, 100, 0), (PropKind::PowderKeg, 100, 1)]);
    assert!(w.agents.tier0_count > 0);
    w.agents.floor_level[0] = 1;
    let origin = [w.player.x_mm, w.scene.props[1].y_mm + 300, w.player.z_mm];
    let top = w.destructibles_v2.scene_slot(1).unwrap();
    let bottom = w.destructibles_v2.scene_slot(0).unwrap();
    assert!(w.destructibles_v2.pos_y[bottom].abs_diff(origin[1]) <= 3500);
    assert!(!w.shove_furniture(origin, 0, WeaponClass::Qiang));
    assert!(w.scene.props[1].hp < w.scene.props[1].max_hp);
    assert_eq!(
        w.destructibles_v2.hp_bps[top],
        durability(&w.scene.props[1])
    );
    assert!(w.pending_keg_blasts.is_empty());
    let mut breaks = 0;
    for _ in 0..10 {
        if w.shove_furniture(origin, 0, WeaponClass::Qiang) {
            breaks += 1;
        }
    }
    assert_eq!(breaks, 1);
    assert!(w.scene.props[1].is_destroyed);
    assert!(w.destructibles_v2.shattered[top]);
    assert_eq!(w.destructibles_v2.active_mask[bottom], 0);
    assert_eq!(w.scene.props[0].hp, w.scene.props[0].max_hp);
    assert_eq!(w.pending_keg_blasts.len(), 1);
    assert_eq!(w.destructible_break_history.len(), 1);
    assert_eq!(w.destructible_break_events_v2.len(), 1);
    let ev = w.destructible_break_events_v2[0];
    assert_eq!(ev.scene_prop_idx, 1);
    assert_eq!(ev.shatter_dir_q16, [Q16_ONE, Q16_ONE / 4, 0]);
    let fx = w.combat_vfx_events().last().unwrap();
    assert_eq!(fx.actor_idx, 0);
    assert_eq!(fx.weapon, WeaponClass::Qiang);
}

#[test]
fn a_ritual_success_is_not_a_furniture_break() {
    let mut w = furniture(&[(PropKind::BronzeBrazier, 100, 0)]);
    let (x, z) = TOMB_RITUAL_BRAZIERS[0];
    w.player.x_mm = x;
    w.player.z_mm = z;
    let y = w.scene.ground_height_mm(x, z);
    let p = &mut w.scene.props[0];
    (p.x_mm, p.y_mm, p.z_mm) = (x, y, z);
    w.sync_destructibles_v2_from_scene();
    for _ in 0..8 {
        assert!(!w.shove_furniture([x, y, z], -1, WeaponClass::Jian));
    }
    assert_eq!(w.tomb_braziers_lit, 1);
    assert!(!w.scene.props[0].is_destroyed);
    assert_eq!(w.destructibles_v2.broken_total, 0);
    assert!(w.destructible_break_history.is_empty());
}

#[test]
fn switching_off_the_bubble_leaves_scene_only_damage() {
    let mut w = furniture(&[(PropKind::TeaTable, 0, 0)]);
    w.set_combat_physics_v2_enabled(false);
    assert!(w.damage_prop(0, 1000, 0, false));
    assert!(w.scene.props[0].is_destroyed);
    assert!(w.destructible_break_history.is_empty());
    assert!(w.destructible_break_events_v2.is_empty());
}

#[test]
fn a_standalone_wave_keeps_material_damage_and_rejects_remote_coordinates() {
    let mut b = DestructibleBubble192::empty();
    b.count = 2;
    b.pos_x[0] = i32::MIN;
    b.pos_x[1] = i32::MAX - 1000;
    b.hp_bps[1] = 2000;
    let mut breaks = Vec::new();
    b.apply_radial_shockwave(1, i32::MAX, 0, 0, 2000, 4000, 2000, false, &mut breaks);
    assert_eq!(b.hp_bps[1], 1000);
    assert_eq!(b.awake_count(), 1);
    assert!(breaks.is_empty());
    b.apply_radial_shockwave(2, i32::MAX, 0, 0, 2000, 4000, 2000, true, &mut breaks);
    assert_eq!(breaks.len(), 1);
    assert_eq!(breaks[0].impulse_mm_s, 2000);
    assert!(breaks[0].fiery);
    assert!(!b.shattered[0]);
}

#[test]
fn a_displaced_solver_body_cannot_swap_targets_or_move_a_scene_fracture() {
    let mut w = furniture(&[(PropKind::TeaTable, 200, 0), (PropKind::WineJar, 4200, 0)]);
    let (x, z) = (w.player.x_mm, w.player.z_mm);
    let near = w.destructibles_v2.scene_slot(0).unwrap();
    let far = w.destructibles_v2.scene_slot(1).unwrap();
    w.destructibles_v2.pos_x.swap(near, far);
    w.destructibles_v2.pos_y[near] += 450;
    let y = w.player.elevation_mm + 500;
    assert!(!w.shove_furniture([x, y, z], -1, WeaponClass::Jian));
    assert!(w.scene.props[0].hp < w.scene.props[0].max_hp);
    assert_eq!(w.scene.props[1].hp, w.scene.props[1].max_hp);
    assert!(w.damage_prop(0, 999, 0, false));
    let event = w.destructible_break_events()[0];
    assert_eq!([event.pos_mm[0], event.pos_mm[2]], [x + 200, z]);
    assert_eq!(event.pos_mm[1], w.destructibles_v2.pos_y[near]);
    assert_eq!(
        event.base_y_mm,
        placed_base_y_mm(&w.scene, &w.scene.props[0])
    );
    assert_eq!(w.combat_vfx_events().last().unwrap().pos_mm, event.pos_mm);
}
