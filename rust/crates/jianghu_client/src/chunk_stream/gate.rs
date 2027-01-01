//! Interior of the streamed gate. The asset's stairs, jade strips and
//! keystone face -Z. The two lamps and the path stand on +Z.
use super::ProceduralTextures;
use crate::joinery::Batch;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

pub(super) fn arch() -> Transform {
    Transform::from_xyz(0., -0.06, 0.).with_rotation(Quat::from_rotation_y(PI))
}

pub(super) type Finish = (Handle<Mesh>, Handle<StandardMaterial>);

pub(super) fn build(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
) -> [Finish; 3] {
    let stone = tex
        .fortress_ashlar
        .to_material(materials, Color::srgb(0.24, 0.29, 0.32), 0.92, 0.);
    let bronze = tex
        .brass
        .to_material(materials, Color::srgb(0.78, 0.56, 0.28), 0.39, 0.74);
    let jade = materials.add(StandardMaterial {
        base_color: Color::srgb(0.19, 0.56, 0.48),
        emissive: LinearRgba::new(0.055, 0.65, 0.42, 1.),
        perceptual_roughness: 0.34,
        ..default()
    });
    let [stonework, metal, inlay] = relief();
    [
        (meshes.add(stonework.mesh()), stone),
        (meshes.add(metal.mesh()), bronze),
        (meshes.add(inlay.mesh()), jade),
    ]
}

fn door(side: f32) -> (Vec3, Quat) {
    // Centre of the outward face of each hinged leaf, in arch space.
    let facing = Quat::from_rotation_y(side * 0.52);
    let centre = Vec3::new(side * 0.86, 1.50, -0.32);
    (centre + facing * Vec3::Z * 0.09, facing)
}

fn relief() -> [Batch; 3] {
    let mut stone = Batch::default();
    let mut bronze = Batch::default();
    let mut jade = Batch::default();
    // Return walls, soffit, sill and recessed end wall all sit inside
    // the tomb's existing 2.5 m footprint. Keep the first steps visible.
    stone.block(Vec3::new(0., 1.60, -1.99), Vec3::new(3., 3.48, 0.26));
    stone.block(Vec3::new(0., 3.19, -1.08), Vec3::new(3.32, 0.32, 1.85));
    stone.block(Vec3::new(0., 0.04, -0.68), Vec3::new(2.12, 0.24, 2.90));
    for side in [-1., 1.] {
        stone.block(
            Vec3::new(1.35 * side, 1.49, -1.07),
            Vec3::new(0.61, 3.25, 1.76),
        );
        for (course, z) in [-1.74, -1.15, -0.55].into_iter().enumerate() {
            // Paired jambs step down in depth behind the gates.
            let x = (0.68 + 0.12 * course as f32) * side;
            stone.block(Vec3::new(x, 1.58, z), Vec3::new(0.31, 2.94, 0.19));
            stone.block(Vec3::new(x, 2.84, z), Vec3::new(0.46, 0.18, 0.26));
        }
        let (centre, rotation) = door(side);
        bronze.placed(centre, rotation, |b| {
            for sign in [-1., 1.] {
                b.block(
                    Vec3::new(sign * 0.379, 0., 0.006),
                    Vec3::new(0.037, 2.75, 0.024),
                );
                for y in [0.51, 1.34] {
                    b.block(
                        Vec3::new(0., sign * y, 0.006),
                        Vec3::new(0.72, 0.052, 0.025),
                    );
                }
                for y in [-1.10, -0.76, 0.78, 1.09] {
                    front(
                        b,
                        Vec3::new(sign * 0.19, y, 0.),
                        &[(0., 0.053), (0.034, 0.034), (0.047, 0.)],
                        10,
                    );
                }
            }
            let mount = Vec3::new(-side * 0.114, 0.017, 0.);
            front(
                b,
                mount,
                &[
                    (0., 0.168),
                    (0.033, 0.132),
                    (0.04, 0.062),
                    (0.108, 0.037),
                    (0.11, 0.),
                ],
                12,
            );
            // A closed pull ring suspended from the central boss.
            front(
                b,
                mount + Vec3::new(0., -0.159, 0.078),
                &[
                    (-0.019, 0.146),
                    (-0.019, 0.169),
                    (0., 0.183),
                    (0.019, 0.169),
                    (0.019, 0.146),
                    (0., 0.135),
                    (-0.019, 0.146),
                ],
                24,
            );
        });
    }
    // Two small concentric seals pick up the jade of the original arch.
    let panel = Vec3::new(0., 1.42, -1.853);
    front(
        &mut bronze,
        panel,
        &[(-0.02, 0.435), (0.06, 0.41), (0.06, 0.366), (0.02, 0.34)],
        24,
    );
    for radius in [0.32, 0.19] {
        front(
            &mut jade,
            panel,
            &[
                (0., radius + 0.027),
                (0.018, radius + 0.020),
                (0.018, radius),
                (0., radius - 0.007),
            ],
            36,
        );
    }
    for sign in [-1., 1.] {
        jade.block(
            panel + Vec3::new(0., sign * 0.73, 0.),
            Vec3::new(0.032, 0.52, 0.03),
        );
    }
    [stone, bronze, jade]
}

fn front(batch: &mut Batch, at: Vec3, profile: &[(f32, f32)], sides: usize) {
    batch.placed(at, Quat::from_rotation_x(FRAC_PI_2), |b| {
        b.turn(Vec3::ZERO, profile, sides)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_front_steps_keystone_and_both_pulls_face_the_lamps() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/models/tomb_portal_arch.glb");
        let bytes = std::fs::read(p).unwrap();
        let size = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        let model: serde_json::Value = serde_json::from_slice(&bytes[20..20 + size]).unwrap();
        let node = |name: &str| {
            model["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .find(|n| n["name"] == name)
                .unwrap()
        };
        let centre = |name: &str| {
            let t: [f32; 3] = serde_json::from_value(node(name)["translation"].clone()).unwrap();
            arch().transform_point(Vec3::from_array(t))
        };
        assert!(centre("keystone_plaque").z > 0.4);
        let mut last = Vec3::new(0., 0.3, 0.);
        for i in 0..3 {
            let step = centre(&format!("crypt_step_{i}"));
            assert!(step.z > last.z && step.y < last.y && step.y > -0.04);
            last = step;
        }
        for (name, side) in [("door_leaf_l", 1.), ("door_leaf_r", -1.)] {
            let leaf = node(name);
            let q: [f32; 4] = serde_json::from_value(leaf["rotation"].clone()).unwrap();
            let scale: [f32; 3] = serde_json::from_value(leaf["scale"].clone()).unwrap();
            let front = arch().rotation * Quat::from_array(q) * Vec3::NEG_Z;
            let (c, r) = door(side);
            assert!(front.dot(r * Vec3::Z) > 0.999);
            assert!(c.distance(centre(name) + front * (0.5 * scale[2])) < 0.001);
        }
        for finish in relief() {
            assert!(!finish.points.is_empty());
            for [a, b, c] in finish.facets() {
                assert!((a - b).cross(c - b).length() > 0.000001);
                for p in [a, b, c] {
                    assert!(p.x.abs() <= 2.5 && p.z.abs() <= 2.5);
                }
            }
        }
    }
}
