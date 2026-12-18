//! Measure the GLB at the actual placement, including each instance,
//! submesh and local transform. No render device, asset IO pool or
//! simulation geometry imported from a scene is required.
use super::{lake, m, place};
use bevy::{gltf::gltf, prelude::*};
use lake::fittings::{FITTINGS, Fitting, Footprint};
use std::path::Path;

fn visit(node: gltf::Node<'_>, parent: Mat4, bytes: &[u8], sample: &mut impl FnMut([Vec3; 3])) {
    let transform = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
    assert!(node.skin().is_none());
    if let Some(mesh) = node.mesh() {
        for primitive in mesh.primitives() {
            assert_eq!(primitive.mode(), gltf::mesh::Mode::Triangles);
            let read = primitive.reader(|b| (b.index() == 0).then_some(bytes));
            let points: Vec<_> = read
                .read_positions()
                .expect("positions")
                .map(|v| {
                    let p = transform.transform_point3(Vec3::from(v));
                    assert!(p.is_finite());
                    p
                })
                .collect();
            if let Some(indices) = read.read_indices() {
                let mut ids = indices.into_u32();
                while let Some(i) = ids.next() {
                    sample(
                        [i, ids.next().unwrap(), ids.next().unwrap()].map(|v| points[v as usize]),
                    );
                }
            } else {
                assert_eq!(points.len() % 3, 0);
                for corners in points.chunks_exact(3) {
                    sample([corners[0], corners[1], corners[2]]);
                }
            }
        }
    }
    for child in node.children() {
        visit(child, transform, bytes, sample);
    }
}

fn scene(path: &str, xf: Mat4, mut sample: impl FnMut([Vec3; 3])) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets")
        .join(path);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{} {e}", path.display()));
    let loaded =
        gltf::Gltf::from_slice(&bytes).unwrap_or_else(|e| panic!("{} {e}", path.display()));
    assert_eq!(loaded.buffers().len(), 1);
    let blob = loaded.blob.as_deref().expect("embedded GLB geometry");
    for root in loaded.scenes().next().expect("scene zero").nodes() {
        visit(root, xf, blob, &mut sample);
    }
}

fn margin(f: Fitting, p: Vec2) -> f32 {
    let (x, z) = f.centre;
    match f.footprint {
        Footprint::Box(rect) => (p.x - (rect.left - x) as f32)
            .min((rect.right - x) as f32 - p.x)
            .min(p.y - (rect.north - z) as f32)
            .min((rect.south - z) as f32 - p.y),
        Footprint::Round(r) => r as f32 - p.length(),
        Footprint::Hull(points) => {
            let v = |&(a, b): &(i32, i32)| Vec2::new(a as f32, b as f32);
            points
                .iter()
                .zip(points.iter().cycle().skip(1))
                .map(|(a, b)| {
                    let dir = (v(b) - v(a)).normalize();
                    dir.perp_dot(p - v(a))
                })
                .fold(f32::INFINITY, f32::min)
        }
    }
}

// Extrema of a triangle cut by two height planes occur at its surviving
// vertices or at the cuts of its edges. Overhanging eaves do not block
// a walker. A long pole may pierce both planes without a vertex inside.
fn cut(triangle: [Vec3; 3], mut point: impl FnMut(Vec3)) {
    let mut prev = triangle[2];
    for next in triangle {
        if (0.025..=1.840).contains(&next.y) {
            point(next);
        }
        for y in [0.025, 1.840] {
            if (prev.y < y) != (next.y < y) {
                point(prev.lerp(next, (y - prev.y) / (next.y - prev.y)));
            }
        }
        prev = next;
    }
}

#[test]
fn linan_every_installed_fixture_fits_its_walkers_exclusion() {
    let mut surveyed = 0usize;
    for f in FITTINGS {
        let path = crate::textures::lake_asset(f.fixture);
        let mut pose = place(f);
        assert_eq!(pose.translation.y, m(f.base_mm));
        let full = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets")
            .join(path);
        if path.starts_with("pbr/props/") && !full.exists() {
            continue;
        }
        surveyed += 1;
        // Stay local throughout the calculation. Adding the 2 km
        // world offset in f32 would itself introduce a 0.25 mm step.
        pose.translation = Vec3::ZERO;
        let mut min_y = f32::INFINITY;
        let mut worst = (f32::INFINITY, Vec3::ZERO);
        scene(path, pose.to_matrix(), |tri| {
            for p in tri {
                min_y = min_y.min(p.y);
            }
            cut(tri, |p| {
                let distance = margin(f, p.xz() * 1000.);
                if distance < worst.0 {
                    worst = (distance, p);
                }
            });
        });
        assert!(min_y.abs() < 0.0001, "{path} base at {min_y}");
        assert!(
            worst.0.is_finite() && worst.0 >= -0.1,
            "{path} margin {worst:?} mm at {f:?}"
        );
    }
    assert!(
        surveyed >= 10,
        "expected all tracked lake fixture GLBs to be surveyed, got {surveyed}"
    );
}

#[test]
fn linan_high_triangle_still_intersects_the_walker_band() {
    let mut heights = Vec::new();
    cut(
        [Vec3::ZERO, Vec3::new(1., 3., 0.), Vec3::new(0., 4., 1.)],
        |p| heights.push(p.y),
    );
    assert_eq!(heights.len(), 4);
    for y in [0.025, 1.840] {
        assert_eq!(heights.iter().filter(|&&h| (h - y).abs() < 1e-5).count(), 2);
    }
}

/// The arch is cut in two overhead nodes. Project samples of the installed
/// sections back to a possible walker's column. This catches a raised
/// finial or a low beam moving outside the camera's cheap rejection test.
#[test]
fn linan_boarding_arch_opens_over_both_lanes_and_every_overhead_section() {
    use super::skiff::blocks_gate;
    let gate = Vec3::new(m(lake::PIER_X), m(lake::PIER.top), m(lake::PIER_GATE_Z));
    let mut overhead = 0;
    let mut sides = 0u8;
    let scale = Mat4::from_scale(Vec3::new(1.32, 1., 1.));
    let rays = [
        Vec3::new(1., 1., 0.42),
        Vec3::new(-0.6, 1., 1.54),
        Vec3::new(-1.45, 1., -0.32),
        Vec3::new(0.28, 1., -1.65),
    ]
    .map(Vec3::normalize);
    scene("models/song_light/linan_pier.glb", scale, |tri| {
        cut(tri, |p| {
            let x = (p.x * 1000.).round() as i32;
            let z = (p.z * 1000.).round() as i32;
            assert!(
                !lake::walkable(lake::PIER_X + x, lake::PIER_GATE_Z + z, 0),
                "post {p:?}"
            );
            sides |= if x < 0 { 1 } else { 2 };
        });
        // Lamps remain lit. Both their shell and hanger sit at the side
        // of the passage, below the lintel. Each post continues to the top.
        if tri.iter().any(|v| v.y < 2.54) {
            return;
        }
        overhead += 1;
        let [a, b, c] = tri;
        for p in [a, b, c, (a + b + c) / 3.] {
            for (ray, h) in rays.into_iter().zip([0.041, 1.899, 1.72, 0.18]) {
                let feet = gate + p - ray * ((p.y - h) / ray.y) - Vec3::Y * h;
                assert!(blocks_gate(gate, feet, ray), "pier {p:?} ray {ray:?}");
            }
        }
    });
    assert!(overhead > 2_000);
    assert_eq!(sides, 3);
    for dx in [-900, 0, 900] {
        assert!(lake::walkable(
            lake::PIER_X + dx,
            lake::PIER_GATE_Z,
            lake::BODY
        ));
    }
}
