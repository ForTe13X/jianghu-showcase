//! Ginkgo fans and weeping sprays start at a real fork. Each species still
//! uses a single pair of shared meshes, turned about the planted trunk.
use bevy::prelude::*;

pub(super) struct Spray {
    pub centre: Vec3,
    pub rotation: Quat,
    pub size: Vec2,
    pub bend: f32,
    pub focus: Vec3,
    pub radii: Vec3,
    pub pigment: [f32; 3],
}

struct Fork {
    root: Vec3,
    crook: Vec3,
    tip: Vec3,
    spread: f32,
    cluster: usize,
    hang: usize,
}

#[allow(clippy::approx_constant)]
fn forks(willow: bool) -> ([(Vec3, f32); 5], [Fork; 5]) {
    let trunk = if willow {
        [
            (Vec3::new(0., -0.08, 0.), 0.36),
            (Vec3::new(0.05, 0.65, 0.02), 0.25),
            (Vec3::new(0.14, 1.65, -0.05), 0.21),
            (Vec3::new(0.08, 2.75, 0.02), 0.16),
            (Vec3::new(-0.20, 3.76, 0.12), 0.08),
        ]
    } else {
        [
            (Vec3::new(0., -0.08, 0.), 0.34),
            (Vec3::new(-0.06, 0.72, 0.06), 0.24),
            (Vec3::new(0.069, 1.75, -0.08), 0.19),
            (Vec3::new(0.024, 2.85, 0.06), 0.13),
            (Vec3::new(0.14, 4.14, -0.08), 0.06),
        ]
    };
    // Limb foot along the trunk, reach in XZ, elevation, spray size and
    // counts. The lightest fork leaves a notch opposite the heavy limb.
    let shape = if willow {
        [
            (0.30, 1.74, -0.55, 3.14, 1.04, 8, 4),
            (0.61, 0.58, 1.19, 3.39, 0.80, 6, 2),
            (0.40, -1.56, 0.84, 3.24, 0.96, 7, 4),
            (0.74, -0.88, -1.20, 3.65, 0.86, 7, 3),
            (0.96, 0.42, -0.44, 4.19, 0.92, 7, 0),
        ]
    } else {
        [
            (0.29, 1.51, 0.60, 3.10, 0.87, 7, 0),
            (0.52, -0.43, 1.33, 3.43, 0.80, 7, 0),
            (0.64, -1.44, -0.54, 3.80, 1.03, 9, 0),
            (0.77, 0.87, -1.19, 3.88, 0.85, 8, 0),
            (0.93, 0.32, 0.33, 4.69, 1.06, 10, 0),
        ]
    };
    let limbs = shape.map(|(s, x, z, y, spread, cluster, hang)| {
        let root = trunk[2].0.lerp(trunk[3].0, s);
        let tip = Vec3::new(x, y, z);
        let rise = if willow { 0.31 } else { 0.12 };
        let crook = root.lerp(tip, 0.54) + Vec3::new(-0.13 * z, rise, 0.13 * x);
        Fork {
            root,
            crook,
            tip,
            spread,
            cluster,
            hang,
        }
    });
    (trunk, limbs)
}

pub(super) fn grow(
    willow: bool,
    mut limb: impl FnMut(&[(Vec3, f32)], usize),
    mut spray: impl FnMut(Spray),
) {
    let (trunk, branches) = forks(willow);
    limb(&trunk, 8);
    for (b, branch) in branches.iter().enumerate() {
        let Fork {
            root,
            crook,
            tip,
            spread,
            cluster,
            hang,
        } = *branch;
        limb(&[(root, 0.109), (crook, 0.067), (tip, 0.031)], 6);
        let outward = Vec3::new(tip.x, 0., tip.z).normalize();
        let tangent = outward.cross(Vec3::Y);
        let yaw = -outward.z.atan2(outward.x);
        let focus = tip.lerp(crook, 0.22) - Vec3::Y * 0.13;
        let radii = Vec3::new(1.12, if willow { 0.68 } else { 0.88 }, 1.12) * spread;
        // Alternate inclined sprays off the spine. The first two nest in the
        // crook. They fill the crown at its centre without closing the margin.
        for i in 0..cluster {
            let f = i as f32 / (cluster - 1) as f32;
            let side = if i % 2 == 0 { 1. } else { -1. };
            let fan = (0.31 + f * 0.76) * side;
            let pitch = -0.12 + f * 0.73;
            let size = (1.86 - f * 0.64) * spread;
            let pigment = if willow {
                [0.91, 1.04, 0.85]
            } else {
                [1.09, 1.02, 0.74]
            };
            let lift = (if willow { 0.57 } else { 0.69 }) * (1. - (f * 2. - 0.72).abs());
            let k = (0.85 + 0.32 * lift + 0.045 * side + (b % 3) as f32 * 0.04) * (0.9 + 0.1 * f);
            spray(Spray {
                centre: crook.lerp(tip, 0.24 + f * 1.20)
                    + (tangent * (fan * 0.51) + Vec3::Y * (lift + 0.11 + side * 0.075)) * spread,
                rotation: Quat::from_euler(EulerRot::YZX, yaw - fan * 0.56, -pitch, 0.53 * side),
                size: Vec2::new(size, size * 0.89),
                bend: 0.23 * spread,
                focus,
                radii,
                pigment: pigment.map(|v| v * k),
            });
        }
        // Vertical leaf sprays hang in loose groups at distinct heights.
        // Anchor the middle of the top edge after the card's camber is applied.
        for i in 0..hang {
            let f = i as f32 / (hang - 1) as f32 - 0.5;
            let k = ((i + 2 * b) % 4) as f32 / 3.;
            let anchor = tip
                + (tangent * (1.24 * f)
                    + outward * (0.24 - f.abs() * 0.55)
                    + Vec3::Y * (0.13 + 0.08 * k))
                    * spread;
            let rotation = Quat::from_euler(
                EulerRot::YXZ,
                yaw + std::f32::consts::FRAC_PI_2 - f * 0.63,
                1.29 + 0.25 * k,
                f * 0.22,
            );
            let bend = 0.13;
            let size = Vec2::new(0.79 + 0.24 * k, (1.68 + 0.79 * k) * spread);
            spray(Spray {
                centre: anchor - rotation * Vec3::new(0., -0.225 * bend, -0.5 * size.y),
                rotation,
                size,
                bend,
                focus: focus - Vec3::Y * 0.54,
                radii: Vec3::new(radii.x, 1.55, radii.z),
                pigment: [0.82 + k * 0.16, 0.94 + k * 0.14, 0.77 + k * 0.11],
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foliage_arch::{TreeKind, build_botanical_tree_meshes};
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn qinghe_river_branches_start_in_the_trunk_and_support_each_cluster() {
        for willow in [false, true] {
            let (trunk, forks) = forks(willow);
            let main = trunk[3].0 - trunk[2].0;
            let mut sprays = Vec::new();
            grow(willow, |_, _| {}, |card| sprays.push(card));
            let mut group = sprays.as_slice();
            for fork in &forks {
                let axis = fork.root - trunk[2].0;
                let t = axis.dot(main) / main.length_squared();
                assert!((0.0..=1.0).contains(&t) && axis.distance(t * main) < 0.0001);
                let (patch, tail) = group.split_at(fork.cluster + fork.hang);
                assert!(
                    patch
                        .iter()
                        .take(fork.cluster)
                        .any(|p| p.centre.distance(fork.tip) < 0.65)
                );
                for s in &patch[fork.cluster..] {
                    let attachment =
                        s.centre + s.rotation * Vec3::new(0., -0.225 * s.bend, -s.size.y * 0.5);
                    assert!(attachment.distance(fork.tip) < 0.73);
                    assert!(s.centre.y < attachment.y);
                }
                group = tail;
            }
            assert!(group.is_empty());
        }
    }

    #[test]
    fn qinghe_river_leaves_keep_the_bank_open_with_fewer_cards() {
        for (kind, limit) in [(TreeKind::Willow, 192), (TreeKind::Ginkgo, 164)] {
            let (wood, leaves) = build_botanical_tree_meshes(kind);
            assert!(leaves.indices().unwrap().len() <= 3 * limit);
            assert!(wood.indices().unwrap().len() <= 3 * 184);
            for m in [&wood, &leaves] {
                let Some(VertexAttributeValues::Float32x3(ns)) =
                    m.attribute(Mesh::ATTRIBUTE_NORMAL)
                else {
                    panic!()
                };
                assert!(ns.iter().all(|&n| Vec3::from(n).is_normalized()));
            }
            let Some(VertexAttributeValues::Float32x3(points)) =
                leaves.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!()
            };
            let mut radius = [0_f32; 12];
            for &p in points {
                let p = Vec3::from(p);
                assert!(p.is_finite() && (0.60..5.95).contains(&p.y), "{p:?}");
                let index = (p.z.atan2(p.x) * (6. / std::f32::consts::PI)).round() as i32;
                let r = &mut radius[index.rem_euclid(12) as usize];
                *r = r.max(p.xz().length());
            }
            let shortest = radius.into_iter().fold(f32::INFINITY, f32::min);
            let longest = radius.into_iter().fold(0_f32, f32::max);
            assert!(
                longest < 3.4 && longest > 2.35 && shortest < 0.78 * longest,
                "{radius:?}"
            );
        }
    }
}
