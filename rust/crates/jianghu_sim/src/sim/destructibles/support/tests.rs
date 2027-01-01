use super::*;
use jianghu_world::StairDef;

fn rooms() -> SimWorld {
    let mut w = SimWorld::new(42, 128, 32, &ContentRegistry::default());
    let (x, z) = (w.player.x_mm, w.player.z_mm);
    let base = height_mm(&w.scene, x, z, 700, 700, None) + 1000;
    w.scene.floors.truncate(2);
    w.scene.walls.truncate(1);
    w.scene.stairs.clear();
    w.scene.props.truncate(2);
    for i in 0..2 {
        let f = &mut w.scene.floors[i];
        f.floor_level = i as u8;
        f.building_id = Some(0);
        f.y_mm = base + i as i32 * 3100;
        f.min_x = x - 3200;
        f.max_x = x + 3200;
        f.min_z = z - 3200;
        f.max_z = z + 3200;
        let p = &mut w.scene.props[i];
        p.kind = PropKind::WineJar;
        p.is_destroyed = false;
        p.x_mm = x;
        p.z_mm = z;
        p.y_mm = f.y_mm;
        p.building_id = f.building_id;
        p.floor_level = f.floor_level;
        p.hp = p.kind.max_hp();
        p.max_hp = p.hp;
    }
    let wall = &mut w.scene.walls[0];
    wall.floor_level = 1;
    wall.base_y_mm = base + 3100;
    wall.height_mm = 2700;
    wall.is_stone_parapet = false;
    wall.min_x = x + 1600;
    wall.max_x = x + 1900;
    wall.min_z = z - 3000;
    wall.max_z = z + 3000;
    w.sync_destructibles_v2_from_scene();
    w
}

#[test]
fn a_hit_upstairs_settles_on_the_slab_with_the_same_simd_and_scalar_results() {
    let w = rooms();
    let plate = w.scene.floors[1].y_mm;
    let mut b = w.destructibles_v2;
    let i = b.scene_slot(1).unwrap();
    let down = b.scene_slot(0).unwrap();
    b.wake_slot(i, [0, Q16_ONE / 5, 0], 1600);
    let mut scalar = b.clone();
    for _ in 0..180 {
        b.step_in_scene(&w.scene, &[], true);
        scalar.step_in_scene(&w.scene, &[], false);
        assert_eq!(b.pos_y, scalar.pos_y);
        assert_eq!(b.vel_y, scalar.vel_y);
        assert!(b.pos_y[i] - b.hy[i] >= plate);
        assert_eq!(b.active_mask[down], 0);
    }
    assert_eq!(b.pos_y[i] - b.hy[i], plate);
    assert_eq!(b.tunnels_detected, 0);
    assert_eq!(b.awake_count(), 0);
}

#[test]
fn a_wall_only_blocks_its_own_vertical_span() {
    let w = rooms();
    let mut b = w.destructibles_v2;
    let i = b.scene_slot(1).unwrap();
    let wall = &w.scene.walls[0];
    let phantom = SolidBox2dMm {
        min_x_mm: wall.min_x - 1500,
        max_x_mm: wall.min_x + 500,
        min_z_mm: wall.min_z,
        max_z_mm: wall.max_z,
    };
    let initial = wall.min_x - 100;
    b.pos_x[i] = initial;
    b.pos_y[i] += 100;
    b.vel_x[i] = 4000;
    b.clamp_scene_bounds_single(i, &w.scene, &[phantom], 1);
    assert_eq!(b.pos_x[i] + b.hx[i], wall.min_x);
    assert_eq!(b.vel_x[i], -1400);
    // Against the same wall at rest height, the slab also supplies friction.
    b.pos_x[i] = initial;
    b.pos_y[i] = wall.base_y_mm + b.hy[i];
    b.vel_x[i] = 4000;
    b.clamp_scene_bounds_single(i, &w.scene, &[phantom], 1);
    assert_eq!(b.pos_x[i] + b.hx[i], wall.min_x);
    assert_eq!(b.vel_x[i], -1204);
    b.pos_x[i] = initial;
    b.pos_y[i] = wall.base_y_mm + wall.height_mm + b.hy[i] + 1;
    b.clamp_scene_bounds_single(i, &w.scene, &[phantom], 1);
    assert_eq!(b.pos_x[i], initial);
    b.pos_y[i] = w.scene.floors[0].y_mm + b.hy[i];
    b.clamp_scene_bounds_single(i, &w.scene, &[], 0);
    assert_eq!(b.pos_x[i], initial);
}

#[test]
fn an_overlapping_footprint_never_wakes_furniture_through_the_ceiling() {
    let w = rooms();
    let mut b = w.destructibles_v2;
    let a = b.scene_slot(0).unwrap();
    let other = b.scene_slot(1).unwrap();
    b.pos_y[a] = b.pos_y[other];
    b.pos_x[a] -= 100;
    b.wake_slot(a, [Q16_ONE, 0, 0], 1100);
    b.step_in_scene(&w.scene, &[], true);
    assert_eq!(b.active_mask[other], 0);
    assert_eq!(b.pos_x[other], w.player.x_mm);
    assert_eq!(b.vel_x[other], 0);
    assert_eq!(b.pos_y[other], w.scene.floors[1].y_mm + b.hy[other]);
}

#[test]
fn a_partial_slab_supports_the_box_and_a_disconnected_stair_does_not() {
    let mut w = rooms();
    let (x, z) = (w.player.x_mm, w.player.z_mm);
    let ground = w.scene.floors[0].y_mm;
    let upper = w.scene.floors[1].y_mm;
    w.scene.floors[1].min_x = x + 100;
    assert_eq!(height_mm(&w.scene, x, z, 101, 100, Some(1)), upper);
    assert!(height_mm(&w.scene, x, z, 99, 100, Some(1)) < upper);
    for axis in 0..=3 {
        w.scene.stairs = vec![StairDef {
            building_id: 0,
            min_x: x - 500,
            max_x: x + 500,
            min_z: z - 500,
            max_z: z + 500,
            base_y_mm: upper,
            top_y_mm: upper + 3100,
            from_floor: 1,
            to_floor: 2,
            ascend_axis: axis,
        }];
        assert_eq!(height_mm(&w.scene, x, z, 220, 220, Some(0)), ground);
        for storey in [Some(1), Some(2), None] {
            assert_eq!(height_mm(&w.scene, x, z, 220, 220, storey), upper + 1550);
        }
    }
}
