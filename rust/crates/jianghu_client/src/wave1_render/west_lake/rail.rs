//! Dressed bridge rail. Keep one wood, one metal and one stone batch.
//! The rail follows the same deck stations as the paving and the end
//! posts occupy the surveyed circles, including on the two landings.
use super::{Batch, Vec3, lake, m};

/// Section perpendicular to the handrail. The metal replaces two strips
/// of wood on the sides. There are no faces between adjacent stations.
pub(super) fn handrail(wood: &mut Batch, bronze: &mut Batch, x: f32, a: (f32, f32), b: (f32, f32)) {
    const SIDE: [(f32, f32); 9] = [
        (0.044, 0.695),
        (0.056, 0.705),
        (0.056, 0.711),
        (0.058, 0.713),
        (0.058, 0.720),
        (0.056, 0.722),
        (0.056, 0.758),
        (0.049, 0.775),
        (0.032, 0.784),
    ];
    let edge = |sign: f32, (d, h): (f32, f32)| {
        [
            Vec3::new(x + d * sign, a.1 + h, a.0),
            Vec3::new(x + d * sign, b.1 + h, b.0),
        ]
    };
    let face = |batch: &mut Batch, p: [Vec3; 2], q: [Vec3; 2]| {
        batch.face(&[p[0], q[0], q[1], p[1]]);
    };
    face(wood, edge(-1., SIDE[0]), edge(1., SIDE[0]));
    for (j, pair) in SIDE.windows(2).enumerate() {
        let dest = if (2..=4).contains(&j) {
            &mut *bronze
        } else {
            &mut *wood
        };
        face(dest, edge(1., pair[0]), edge(1., pair[1]));
        face(dest, edge(-1., pair[1]), edge(-1., pair[0]));
    }
    let crown = edge(1., (0., 0.787));
    face(wood, edge(1., SIDE[8]), crown);
    face(wood, crown, edge(-1., SIDE[8]));
}

/// Carve eight recesses into the bud. Transfer the surface normals by
/// the inverse transpose of the radial deformation. The grain stays in
/// the original turned blank. Both ends and the stone seat stay fixed.
fn lotus(stone: &mut Batch, at: Vec3) {
    let start = stone.points.len();
    stone.turn(
        at,
        &[
            (0.877, 0.068),
            (0.892, 0.077),
            (0.916, 0.102),
            (0.945, 0.123),
            (0.968, 0.127),
            (0.989, 0.117),
            (1.021, 0.085),
            (1.046, 0.046),
            (1.062, 0.017),
            (1.069, 0.),
        ],
        32,
    );
    for (p, n) in stone.points[start..]
        .iter_mut()
        .zip(&mut stone.normals[start..])
    {
        let v = Vec3::from_array(*p) - at;
        let t = (v.y - 0.892) / 0.154;
        if !(0.0..1.0).contains(&t) || t < 1.0e-5 {
            continue;
        }
        let r = v.x.hypot(v.z);
        let radial = Vec3::new(v.x, 0., v.z) / r;
        let across = Vec3::new(-radial.z, 0., radial.x);
        let (s, c) = (std::f32::consts::PI * t).sin_cos();
        let (u, w) = (8. * v.z.atan2(v.x)).sin_cos();
        let pocket = 0.0065 * s * s * (1. + w);
        let angular = -0.0065 * s * s * 8. * u;
        let vertical = 0.013 * std::f32::consts::PI / 0.154 * s * c * (1. + w);
        let old = Vec3::from_array(*n);
        let slope = radial + across * (angular / (r - pocket)) + Vec3::Y * vertical;
        *n = (slope * old.dot(radial) + Vec3::Y * old.y)
            .normalize()
            .to_array();
        *p = (at + v - radial * pocket).to_array();
    }
}

pub(super) fn pier(stone: &mut Batch, bronze: &mut Batch, at: Vec3) {
    let radius = m(lake::RAIL_FOOT_RADIUS);
    // Sink the base into the landing. A raised start leaves daylight
    // under the projecting halves of the two terminal pairs.
    stone.post(
        at,
        &[
            (-0.014, radius),
            (0.163, radius),
            (0.188, 0.196),
            (0.207, 0.161),
            (0.231, 0.148),
            (0.245, 0.156),
            (0.255, 0.156),
            (0.284, 0.12),
            (0.758, 0.12),
            (0.799, 0.14),
            (0.818, 0.164),
            (0.85, 0.164),
            (0.866, 0.147),
            (0.888, 0.085),
        ],
    );
    bronze.post(
        at,
        &[
            (0.738, 0.123),
            (0.744, 0.132),
            (0.766, 0.132),
            (0.78, 0.128),
        ],
    );
    lotus(stone, at);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linan_post_carving_stays_in_the_collision_circle_and_meets_the_deck() {
        for x in [-1., 1.] {
            for i in [0, 8, 22] {
                let (z, y) = lake::section(i);
                let at = Vec3::new(x * m(lake::RAIL_CENTRE), m(y), m(z - lake::Z));
                let (mut stone, mut metal) = (Batch::default(), Batch::default());
                pier(&mut stone, &mut metal, at);
                let mut base = false;
                let mut pocket = [f32::INFINITY, 0.0_f32];
                for mesh in [&stone, &metal] {
                    for &[a, b, c] in &mesh.points {
                        let v = Vec3::new(a, b, c) - at;
                        let r = v.x.hypot(v.z);
                        assert!(r <= m(lake::RAIL_FOOT_RADIUS) + 0.000_002);
                        assert!(a.abs() >= m(lake::WALK_HALF) && a.abs() <= m(lake::DECK_HALF));
                        base |= v.y < 0. && r >= m(lake::RAIL_FOOT_RADIUS) - 0.000_002;
                        if (v.y - 0.968).abs() < 1.0e-5 {
                            pocket[0] = pocket[0].min(r);
                            pocket[1] = pocket[1].max(r);
                        }
                    }
                    for [a, b, c] in mesh.facets() {
                        assert!((b - a).cross(c - a).length() > 1.0e-6);
                    }
                    for &n in &mesh.normals {
                        assert!(Vec3::from_array(n).is_normalized());
                    }
                }
                assert!(base && (0.012..0.0131).contains(&(pocket[1] - pocket[0])));
            }
        }
    }

    #[test]
    fn linan_rail_has_no_open_or_doubled_edge_at_a_change_of_finish() {
        // Count section edges where only one panel is present. There
        // should be a single closed ring at each end and no loose edges.
        use std::collections::BTreeMap;
        let (mut wood, mut metal) = (Batch::default(), Batch::default());
        handrail(&mut wood, &mut metal, -2.175, (-1., 1.7), (-0.05, 2.));
        let mut edges = BTreeMap::new();
        for [a, b, c] in wood.facets().chain(metal.facets()) {
            let n = (b - a).cross(c - a);
            assert!(n.length() > 1.0e-5);
            let along = (a + b + c) / 3.;
            let axis = Vec3::new(-2.175, 1.7 + 0.741 + (along.z + 1.) * 0.30 / 0.95, along.z);
            assert!(n.dot(along - axis) > 0.);
            for (u, v) in [(a, b), (b, c), (c, a)] {
                let key = |q: Vec3| q.to_array().map(f32::to_bits);
                let mut e = [key(u), key(v)];
                e.sort_unstable();
                *edges.entry(e).or_insert(0) += 1;
            }
        }
        let mut ends = [0; 2];
        for ([a, b], count) in edges {
            if count == 2 {
                continue;
            }
            assert_eq!(count, 1);
            assert_eq!(a[2], b[2]);
            let j = usize::from(a[2] == (-0.05_f32).to_bits());
            ends[j] += 1;
        }
        assert_eq!(ends, [19; 2]);
    }
}
