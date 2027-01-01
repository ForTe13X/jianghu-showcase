use super::*;
use bevy::mesh::VertexAttributeValues;

pub(super) fn fresh() -> CharacterGarmentCloth {
    CharacterGarmentCloth::new(-1, Vec3::ZERO, Quat::IDENTITY, Color::WHITE, 0.7)
}

fn tick(c: &mut CharacterGarmentCloth, dt: f32) {
    c.step_multilayer_ogc_runtime(Vec3::ZERO, Quat::IDENTITY, 0., dt, 0., Vec3::ZERO, &[]);
}

#[test]
fn a_hem_pressed_into_a_leg_recovers_from_inside_out_without_moving_the_seam() {
    let mut cloth = fresh();
    cloth.anchor = Some(drape::Anchor::from(&pose(Vec3::ZERO, 0.)));
    let body = [SdfObstacle::capsule(
        1,
        "leg",
        ZcVec3::new(0., 0., 0.),
        ZcVec3::new(0., 1., 0.),
        0.082,
    )];
    for panel in &mut cloth.panels {
        for i in 0..panel.positions.len() {
            let x = (i % panel.nx) as f32 - 3.;
            let y = 1.3 - (i / panel.nx) as f32 * 0.08;
            let p = Vec3::new(x * 0.080, y, -0.081);
            panel.positions[i] = p;
            panel.prev_positions[i] = p;
        }
    }
    let pinned = cloth.panels[0].positions[..STITCHES].to_vec();
    cloth.finish_layers(&body, None);
    cloth.measure(&body, None, 0);
    assert!(cloth.last_min_margin_mm >= 3.99);
    for (i, panel) in cloth.panels.iter().enumerate() {
        assert_eq!(panel.positions[..STITCHES], pinned);
        let hem = panel.positions[panel.idx(3, panel.ny - 1)];
        assert!(hem.z <= -0.086 + 1e-5 - i as f32 * OGC_LAYER_GAP_M);
    }
}

#[test]
fn layer_corrections_cannot_become_unbounded_motion_on_the_next_tick() {
    let mut cloth = fresh();
    cloth.anchor = Some(drape::Anchor::from(&pose(Vec3::ZERO, 0.)));
    let i = cloth.panels[0].idx(3, 6);
    let mut displaced = cloth.panels[0].positions[i];
    displaced.z += 0.13;
    for panel in &mut cloth.panels[1..] {
        panel.positions[i] = displaced;
        panel.prev_positions[i] = displaced;
    }
    cloth.finish_layers(&[], None);
    for pair in cloth.panels.windows(2) {
        let n = pair[0].compute_normals()[i];
        let p = pair[1].positions[i];
        assert!((p - pair[0].positions[i]).dot(n) >= OGC_LAYER_GAP_M - 1e-6);
        assert!(p.distance(pair[1].prev_positions[i]) <= 0.04001);
    }
}

#[test]
fn final_measurement_keeps_submillimetre_and_negative_clearance_even_on_a_held_frame() {
    let mut cloth = fresh();
    assert!(!cloth.last_min_margin_mm.is_finite());
    tick(&mut cloth, 1. / 60.);
    assert!(cloth.last_min_margin_mm >= 0.8);
    // Move a free vertex against the standing torso after all constraints.
    // A sample taken from the preceding solve would still report a pass.
    for mm in [0.37, -34.] {
        let p = Vec3::new(0., 1.2, -0.156 - 0.001 * mm);
        cloth.panels[0].positions[25] = p;
        tick(&mut cloth, 0.);
        assert_eq!(cloth.panels[0].positions[25], p);
        assert!(
            (cloth.last_min_margin_mm - mm).abs() < 0.001,
            "expected {mm} mm, measured {}",
            cloth.last_min_margin_mm
        );
        assert!(cloth.last_shell_margin_mm > cloth.last_min_margin_mm);
    }
    cloth.panels[0].positions[25].z = f32::NAN;
    tick(&mut cloth, 0.);
    assert!(!cloth.last_min_margin_mm.is_finite());
}

#[test]
fn clearance_covers_both_sides_of_the_published_mesh() {
    let mut cloth = fresh();
    let body = CharacterGarmentCloth::build_body_obstacles(Vec3::ZERO, Quat::IDENTITY);
    for wetness in [0., 1.] {
        cloth.wet_params.wetness_01 = wetness;
        for _ in 0..12 {
            tick(&mut cloth, 1. / 60.);
            let mesh = cloth.build_render_mesh();
            let Some(VertexAttributeValues::Float32x3(v)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!("missing shell")
            };
            assert_eq!(v.len(), 140);
            let mut distance = f32::INFINITY;
            for &[x, y, z] in v {
                for capsule in &body {
                    let sd = capsule.signed_dist_and_normal(ZcVec3::new(x, y, z)).0;
                    distance = distance.min(sd);
                }
            }
            assert_eq!(distance * 1000., cloth.last_shell_margin_mm);
            assert!(cloth.last_shell_margin_mm >= cloth.last_min_margin_mm);
            assert!(cloth.last_min_margin_mm >= 0.8);
        }
    }
}

pub(super) fn pose(origin: Vec3, angle: f32) -> Yoke {
    let rotation = Quat::from_rotation_y(angle) * Quat::from_rotation_x(0.27);
    let p = |x, y, z| origin + Vec3::Y * 1.17 + rotation * Vec3::new(x, y, z);
    Yoke {
        seam: std::array::from_fn(|i| {
            let t = i as f32 / 3. - 1.;
            p(
                0.2 * t,
                0.33 - 0.042 * t * t,
                -0.065 - 0.06 * t * t * (1. - t * t),
            )
        }),
        rotation,
        chest: p(0., 0., 0.),
        neck: p(0., 0.356, 0.),
        head: p(0., 0.46, 0.03),
        pelvis: p(0., -0.22, 0.06),
        arms: [1., -1.].map(|s| [p(s * 0.214, 0.25, 0.02), p(s * 0.31, 0.04, 0.18)]),
        legs: [1., -1.].map(|s| [p(s * 0.11, -0.22, 0.05), p(s * 0.15, -0.63, 0.09)]),
    }
}

#[test]
fn a_held_spawn_a_turn_and_a_cut_keep_the_sewn_edge_on_the_animated_coat() {
    let mut cloth = fresh();
    for i in 0..66 {
        let root = if i < 32 {
            Vec3::ZERO
        } else {
            Vec3::new(158., 0., -214.)
        };
        let yoke = pose(root, 0.05 * i as f32);
        let dt = if i == 0 || i == 32 { 0. } else { 1. / 60. };
        cloth.step_multilayer_ogc_runtime_anchored(
            root,
            Quat::IDENTITY,
            Some(&yoke),
            0.,
            dt,
            i as f32 / 60.,
            Vec3::new(1., 0., -2.),
            &[],
        );
        assert!(cloth.anchor.is_some());
        assert!(
            cloth.last_min_margin_mm >= 0.8,
            "frame {i} margin {}",
            cloth.last_min_margin_mm
        );
        for (layer, panel) in cloth.panels.iter().enumerate() {
            for (j, pin) in yoke.seam.iter().enumerate() {
                let p = *pin + yoke.rotation * Vec3::NEG_Z * (0.006 * layer as f32);
                assert!(p.distance(panel.positions[j]) < 1e-5);
            }
            assert!(panel.positions.iter().all(|p| p.distance(root) < 2.));
        }
    }
    tick(&mut cloth, 0.);
    assert!(cloth.anchor.is_none());
    assert!(cloth.last_min_margin_mm >= 0.8);
}
