use super::*;

fn post() -> SdfObstacle {
    SdfObstacle::capsule(
        1,
        "post",
        Vec3::new(0., -0.05, 0.),
        Vec3::new(0., 0.05, 0.),
        0.085,
    )
}

fn triangle(z: f32) -> TriangleMesh {
    TriangleMesh::new(
        vec![
            Vec3::new(-0.22, 0., z),
            Vec3::new(0.22, 0., z),
            Vec3::new(0., 0.4, z),
        ],
        vec![[0, 1, 2]],
    )
}

#[test]
fn an_edge_can_hit_when_every_vertex_is_clear() {
    let mut mesh = triangle(0.04);
    let initial = min_cloth_clearance_m(&mesh.vertices, &[post()]);
    assert!(initial > 0.10);
    let middle = |m: &TriangleMesh| {
        post()
            .signed_dist_and_normal(m.vertices[0].lerp(m.vertices[1], 0.5))
            .0
    };
    assert!(middle(&mesh) < 0.);
    let result = OgcWorkspace::default().resolve(&mut mesh, &[post()], 0.004, 4);
    assert_eq!(result.initial_min_clearance_mm, initial * 1000.);
    assert_eq!(result.vertices_pushed, 2);
    assert!(middle(&mesh) >= 0.004);
    assert!(result.passed);
}

#[test]
fn an_untouched_panel_needs_no_scratch_or_position_updates() {
    let mut mesh = triangle(0.12);
    let before = mesh.vertices.clone();
    let mut scratch = OgcWorkspace::default();
    let result = scratch.resolve(&mut mesh, &[post()], 0.016, 6);
    assert_eq!(mesh.vertices, before);
    assert_eq!(result.vertices_pushed, 0);
    assert_eq!(
        result.initial_min_clearance_mm,
        result.final_min_clearance_mm
    );
    assert!(result.passed && scratch.topology.is_empty() && scratch.snapshot.is_empty());
    assert!(scratch.bounds.is_empty());
}

#[test]
fn capsule_bounds_preserve_contacts_at_the_limits_of_each_pose() {
    let offset = 0.012;
    let radius = 0.085;
    let mut both = [0; 2];
    for x in [0., -0.4, 81., -1800., 34_500.] {
        let a = Vec3::new(x, x * 0.1, -x);
        for b in [a, a.add(Vec3::new(0.002, 0.77, -0.26)), Vec3::ZERO] {
            let body = SdfObstacle::capsule(1, "arm", a, b, radius);
            let bounds = contact_bounds(&body, offset);
            for origin in [a, b, a.lerp(b, 0.5)] {
                for dir in [Vec3::X, Vec3::Y, Vec3::Z] {
                    for sign in [-1., 1.] {
                        for extra in [-0.005, -1e-7, 0., 1e-7, 0.005, 1.] {
                            let p = origin.add(dir.scale(sign * (radius + offset + extra)));
                            if outside(p, &bounds) {
                                assert!(body.signed_dist_and_normal(p).0 >= offset);
                                both[0] += 1;
                            } else if body.signed_dist_and_normal(p).0 < offset {
                                both[1] += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(both[0] > 0 && both[1] > 0);
}

#[test]
fn alternating_topologies_and_pose_changes_match_a_fresh_solve() {
    let mut scratch = OgcWorkspace::default();
    for i in 0..48 {
        let mut mesh = triangle(0.01 + (i % 7) as f32 * 0.01);
        mesh.vertices.push(Vec3::new(0., 0., 0.03));
        mesh.indices = if i % 5 < 2 {
            vec![[0, 1, 3], [0, 3, 2]]
        } else {
            vec![[1, 3, 2], [0, 1, 2]]
        };
        if i % 3 == 0 {
            mesh.indices.reverse();
        }
        if i % 7 == 0 {
            mesh.vertices.push(Vec3::Y);
        }
        let bounds = compute_ogc_safety_bubbles(&mesh.vertices, &mesh.indices);
        let mut fresh = mesh.clone();
        let reference = ogc_resolve_single_sided_cloth(&mut fresh, &[post()], 0.008, 6);
        assert!(reference.vertices_pushed > 0);
        let result = scratch.resolve(&mut mesh, &[post()], 0.008, 6);
        assert_eq!(result, reference);
        assert_eq!(mesh.vertices, fresh.vertices);
        assert_eq!(scratch.topology, mesh.indices);
        assert_eq!(scratch.neighbours.len(), mesh.vertices.len());
        assert_eq!(scratch.bubbles, bounds);
    }
}
