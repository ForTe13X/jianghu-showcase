use super::super::tests_live::{fresh, pose};
use super::*;
use bevy::mesh::VertexAttributeValues;

fn step(cloth: &mut CharacterGarmentCloth, root: Vec3, pose: &Yoke, time: f32, dt: f32) {
    cloth.step_multilayer_ogc_runtime_anchored(
        root,
        pose.rotation,
        Some(pose),
        0.,
        dt,
        time,
        Vec3::new(-1.6, 0., 1.2),
        &[],
    );
}

#[test]
fn a_turn_carries_both_verlet_samples_without_injecting_the_translation() {
    let mut cloth = fresh();
    let source = pose(Vec3::ZERO, 0.);
    let target = pose(Vec3::new(0.7, 0., 0.45), 1.45);
    let turn = target.rotation * source.rotation.inverse();
    let i = cloth.panels[2].idx(3, 6);
    let current = cloth.panels[2].positions[i];
    let motion = Vec3::new(-0.017, 0.008, 0.009);
    cloth.panels[2].prev_positions[i] = current - motion;
    let seam = cloth.panels[2].positions[0];
    Anchor::from(&source).carry(&mut cloth.panels, Anchor::from(&target), 1. / 60.);
    let p = &cloth.panels[2];
    let mapped = target.chest + turn * (current - source.chest);
    let lag = p.positions[i].distance(mapped);
    assert!(lag > 0.01 && lag < 0.038);
    assert!((p.positions[i] - p.prev_positions[i]).distance(turn * motion) < 1e-6);
    assert_eq!(p.positions[0], seam);
}

#[test]
fn relaxation_cannot_move_the_binding_while_opening_a_rolled_edge() {
    let mut p = [Vec3::ZERO, Vec3::new(-0.2, -0.3, 0.45)];
    edge(&mut p, 0, 1, 1, true);
    assert_eq!(p[0], Vec3::ZERO);
    assert!(p[1].y >= MIN_SPAN - 1e-6);
    assert!(p[1].x.abs() <= p[1].y * SHEAR + 1e-6);
    assert!(p[1].z.abs() <= 0.103001);
    let sum = p[0] + p[1];
    edge(&mut p, 0, 1, 0, false);
    assert!(p[0].distance(Vec3::ZERO) > 0.);
    assert!((p[0] + p[1]).distance(sum) < 1e-6);
}

#[test]
fn the_rendered_hem_preserves_both_sheets_through_opposite_pivots() {
    let mut cloth = fresh();
    for (f, yaw) in [0., 2.35, -1.41, 0.35, 3.11, -2.75, -1.2, 1.44]
        .into_iter()
        .enumerate()
    {
        let p = Vec3::new(f as f32 * 0.09, 0., -0.08 * (f % 2) as f32);
        let body = pose(p, yaw);
        step(&mut cloth, p, &body, f as f32 / 60., 1. / 60.);
        let back = body.rotation * Vec3::NEG_Z;
        let sheet = cloth.build_render_mesh();
        let Some(VertexAttributeValues::Float32x3(points)) =
            sheet.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no mantle")
        };
        for side in points.chunks_exact(70) {
            let at = |i: usize| Vec3::from_array(side[i]);
            for y in 0..9 {
                for x in 0..STITCHES - 1 {
                    let i = y * STITCHES + x;
                    let (a, b, c, d) = (at(i), at(i + 1), at(i + STITCHES + 1), at(i + STITCHES));
                    for area in [(b - a).cross(c - a), (c - a).cross(d - a)] {
                        assert!(area.dot(back) > 1e-6, "step {f} row {y} column {x}");
                    }
                }
            }
        }
        for i in 0..70 {
            let outside = Vec3::from_array(points[i]);
            let lining = Vec3::from_array(points[i + 70]);
            assert!((outside.distance(lining) - 0.004).abs() < 1e-6);
        }
    }
}

#[test]
fn reattaching_on_a_held_frame_does_not_spend_the_next_turn_twice() {
    let root = Vec3::ZERO;
    let first = pose(root, 0.);
    let last = pose(root, 1.43);
    let mut direct = fresh();
    step(&mut direct, root, &first, 0., 0.);
    let mut delayed = direct.clone();
    for _ in 0..5 {
        step(&mut delayed, root, &last, 0., 0.);
    }
    for p in [&mut direct, &mut delayed] {
        step(p, root, &last, 1. / 60., 1. / 60.);
    }
    for (a, b) in direct.panels.iter().zip(&delayed.panels) {
        assert_eq!(a.positions, b.positions);
        assert_eq!(a.prev_positions, b.prev_positions);
    }
}
