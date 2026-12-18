//! Floating and emergent lotus on the sheltered side of the causeway.
//! Each station belongs to a staggered line of growth. A bed can end
//! with a bud, a cup, or a spent pod. Only the river lanterns glow.
use super::{lake, m};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use std::f32::consts::TAU;

// Centre relative to the survey, bearing, stations, scale. Leave a
// break through the centre and retain open water on the ferry side.
#[rustfmt::skip]
const BEDS: [(f32, f32, f32, usize, f32); 16] = [
    (-32.8, 4.62, -0.16, 12, 0.89),
    (-24.7, 5.67, 0.16, 14, 1.04),
    (-19.2, 6.66, -0.25, 6, 0.77),
    (31.76, 5.65, -0.16, 15, 1.02),
    (27.08, 6.69, -0.45, 5, 0.64),
    (-16.3, -15.46, -1.15, 7, 0.88),
    (14.14, -15.95, 1.12, 11, 0.96),
    (-21.1, -20.89, 0.19, 15, 1.12),
    (23.22, -29.1, -0.3, 14, 1.14),
    (-33.55, 20.19, 0.05, 18, 1.18),
    (-23.8, 20.2, 0.25, 11, 0.86),
    (-15.82, 19.59, -0.05, 20, 1.12),
    (-9., 20.59, -0.2, 9, 0.79),
    (-3.58, 19.46, 0.18, 12, 0.94),
    (4.8, 20.21, 0.15, 7, 0.81),
    (31.18, 19.81, 0.32, 16, 0.95),
];

struct Shoot {
    at: Vec3,
    radius: f32,
    rise: f32,
    phase: f32,
    kind: usize,
}

fn shoots() -> impl Iterator<Item = Shoot> {
    BEDS.into_iter()
        .enumerate()
        .flat_map(|(k, (x, z, yaw, n, scale))| {
            let (s, c) = yaw.sin_cos();
            let along = Vec3::new(c, 0., s);
            let out = Vec3::new(-s, 0., c);
            let base = Vec3::new(x, m(lake::WATER_Y), z);
            (0..n).map(move |i| {
                let phase = (i + 3 * k) as f32;
                let u = 0.487 * (i as f32 - (n - 1) as f32 * 0.5) + 0.041 * (phase * 2.3).sin();
                let v = (if i % 2 == 0 { -0.35 } else { 0.35 }) + 0.19 * (phase * 2.).cos();
                let kind = if (i + 4 * k) % 7 != 2 {
                    0
                } else {
                    1 + (i + k) % 3
                };
                let radius = scale
                    * if kind == 0 {
                        0.26 + 0.073 * (phase * 4.14).cos()
                    } else {
                        0.155
                    };
                let rise = if kind != 0 {
                    0.47 + 0.18 * (phase * 1.7).cos()
                } else if i % 3 == 0 {
                    0.355 + 0.145 * phase.sin()
                } else {
                    0.036
                };
                Shoot {
                    at: base + (u * along + v * out) * scale,
                    radius,
                    rise,
                    phase,
                    kind,
                }
            })
        })
}

#[derive(Default)]
struct Marsh {
    points: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

fn radial(angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    Vec3::new(c, 0., s)
}

impl Marsh {
    fn point(&mut self, p: Vec3, n: Vec3, rgb: Vec3) -> u32 {
        let id = self.points.len() as u32;
        self.points.push(p.to_array());
        self.normals.push(n.normalize().to_array());
        self.colors.push(rgb.extend(1.).to_array());
        id
    }

    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.indices.extend([a, b, c, a, c, d]);
    }

    fn plant(&mut self, t: &Shoot) {
        let axis = radial(t.phase * 2.4);
        let crown = t.at + Vec3::Y * t.rise;
        let stem = self.points.len() as u32;
        for j in 0..4 {
            let d = radial(j as f32 * TAU / 4.);
            let culm = Vec3::new(0.092, 0.193, 0.043);
            self.point(
                Vec3::new(t.at.x, m(lake::BED_Y), t.at.z) + d * 0.011,
                d,
                culm * 0.24,
            );
            self.point(crown + d * 0.007, d, culm);
        }
        for j in 0..4 {
            let a = stem + 2 * j;
            let b = stem + 2 * ((j + 1) % 4);
            self.quad(a, a + 1, b + 1, b);
        }
        if t.kind == 0 {
            self.leaf(t, crown, axis);
        } else {
            self.flower(t, crown);
        }
    }

    fn leaf(&mut self, t: &Shoot, crown: Vec3, axis: Vec3) {
        let high = t.rise > 0.1;
        let green = if high {
            Vec3::new(0.112, 0.31, 0.105)
        } else {
            Vec3::new(0.044, 0.175, 0.117)
        };
        let tint = green * (0.87 + 0.13 * (t.phase * 1.6).cos());
        let pole = self.point(crown, Vec3::Y, tint * 0.69);
        for j in 0..16 {
            let a = j as f32 * TAU / 16.;
            let r = radial(t.phase + a);
            let rr = t.radius * (0.938 + 0.055 * (3. * a + t.phase).sin());
            let rib = if j % 2 == 0 { 1.09 } else { 0.96 };
            let tilt = if high {
                0.20 * axis.dot(r)
            } else {
                0.035 * axis.dot(r)
            };
            let ripple = 0.067 * (4. * a + t.phase).cos();
            let lip = if high { 0.31 } else { 0.112 };
            let normal = Vec3::Y - axis * (if high { 0.20 } else { 0.035 });
            self.point(
                crown + (r + Vec3::Y * (tilt + lip * 0.46)) * rr * 0.58,
                normal - r * lip,
                tint * rib,
            );
            self.point(
                crown + (r + Vec3::Y * (tilt + lip + ripple)) * rr,
                normal - r * (1.72 * lip + ripple),
                tint * (rib * 1.15) + Vec3::new(0.025, 0.018, 0.002),
            );
        }
        for j in 0..16 {
            let a = pole + 1 + j * 2;
            let b = pole + 1 + ((j + 1) % 16) * 2;
            self.indices.extend([pole, b, a]);
            self.quad(a, b, b + 1, a + 1);
        }
    }

    fn flower(&mut self, t: &Shoot, at: Vec3) {
        let r = t.radius;
        let ivory = Vec3::new(0.96, 0.79, 0.595);
        let shell = Vec3::new(0.95, 0.49, 0.422);
        let edge = Vec3::new(0.705, 0.109, 0.155);
        // Interleave two ranks of folded petals. The first rank falls
        // outwards as the flower opens, exposing the yellow seed head.
        if t.kind != 3 {
            let bud = t.kind == 2;
            for (n, width, reach, rise, spin) in
                [(9, 0.325, 0.99, 0.485, 0.), (6, 0.288, 0.68, 0.902, 0.54)]
            {
                for j in 0..n {
                    let d = radial(t.phase + spin + TAU * j as f32 / n as f32);
                    let side = d.cross(Vec3::Y);
                    let open = if bud { 0.35 } else { 1. };
                    let depth = if bud { 0.125 } else { reach };
                    let h = if bud { 1.05 } else { rise };
                    let mid = at + r * (d * 0.57 * open + Vec3::Y * h * 0.45);
                    let s = side * width * open * r;
                    let base_n = Vec3::Y * open - d * h;
                    let a = self.point(at + d * (0.05 * r), Vec3::Y - d * 0.3, ivory * 0.68);
                    let b = self.point(mid + s, base_n + side * 0.34, shell);
                    let c = self.point(at + r * (d * depth + Vec3::Y * h), base_n - d * 0.47, edge);
                    let e = self.point(mid - s, base_n - side * 0.34, shell);
                    let f = self.point(mid - Vec3::Y * (0.125 * r), base_n, ivory);
                    self.indices.extend([a, b, f, b, c, f, c, e, f, e, a, f]);
                }
            }
        }
        if t.kind == 2 {
            return;
        }
        let pod = t.kind == 3;
        let seed = if pod {
            Vec3::new(0.246, 0.268, 0.063)
        } else {
            Vec3::new(0.935, 0.483, 0.037)
        };
        let top = at + Vec3::Y * r * 0.38;
        let mid = self.point(top, Vec3::Y, seed);
        for j in 0..9 {
            let d = radial(TAU * j as f32 / 9.);
            self.point(at + r * d * 0.06, d, seed * 0.44);
            self.point(top + d * r * 0.267, d + Vec3::Y * 0.62, seed);
        }
        for j in 0..9 {
            let a = mid + 1 + j * 2;
            let b = mid + 1 + ((j + 1) % 9) * 2;
            self.quad(a, a + 1, b + 1, b);
            self.indices.extend([mid, b + 1, a + 1]);
        }
    }
}

pub(super) fn lotus() -> Mesh {
    let mut bed = Marsh::default();
    for shoot in shoots() {
        bed.plant(&shoot);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, bed.points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, bed.normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, bed.colors)
    .with_inserted_indices(Indices::U32(bed.indices))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linan_beds_are_rooted_below_the_water_and_clear_of_working_routes() {
        let local = |x, z| Vec2::new(m(x - lake::X), m(z - lake::Z));
        let shoots: Vec<_> = shoots().collect();
        let mut ends = Vec::new();
        for t in &shoots {
            let at = Vec2::new(t.at.x, t.at.z);
            // This disk encloses the stem and every outer point of the
            // leaf or blossom, without relying on the renderer's bounds.
            let mut patch = Marsh::default();
            patch.plant(t);
            let mut rooted = false;
            for &[x, y, z] in &patch.points {
                rooted |= y <= m(lake::BED_Y);
                assert!(at.distance(Vec2::new(x, z)) <= t.radius + 0.0001);
                assert!(y <= m(lake::WATER_Y) + 0.86);
            }
            assert!(rooted);
            for (p, r) in &ends {
                assert!(at.distance(*p) > t.radius + *r + 0.02);
            }
            ends.push((at, t.radius));
            let w = lake::WATER;
            let border = Vec2::splat(t.radius + 0.35);
            assert!(
                at.cmpgt(local(w.left, w.north) + border).all()
                    && at.cmplt(local(w.right, w.south) - border).all()
            );
            for rect in lake::LANDINGS
                .map(|a| a.rect)
                .into_iter()
                .chain([lake::ARCH])
            {
                let q = at.clamp(local(rect.left, rect.north), local(rect.right, rect.south));
                assert!(at.distance(q) > t.radius + 0.5);
            }
            for x in [lake::FREIGHT_WEST, lake::FREIGHT_EAST] {
                let q = at.clamp(local(x, lake::FREIGHT_NORTH), local(x, lake::FREIGHT_SOUTH));
                assert!(at.distance(q) > t.radius + 8.5);
            }
            for (x, z) in lake::HOUSEBOATS {
                assert!(at.distance(local(x, z)) > t.radius + 10.);
            }
            for (x, z) in lake::WEST_STONE_LANTERNS
                .into_iter()
                .chain([lake::EAST_STONE_LANTERN])
            {
                assert!(at.distance(local(x, z)) > t.radius + 1.);
            }
        }
        assert!(ends.len() >= 160);
        for tick in 0..10_000 {
            for (x, _, z) in [lake::passenger_skiff(tick), lake::skiff(tick)] {
                for &(p, r) in &ends {
                    assert!(local(x, z).distance_squared(p) > (r + 3.25).powi(2));
                }
            }
        }
    }

    #[test]
    fn linan_lotus_surfaces_have_finite_normals_and_a_single_small_batch() {
        let mut bed = Marsh::default();
        let mut counts = [0; 4];
        for t in shoots() {
            counts[t.kind] += 1;
            bed.plant(&t);
        }
        assert!(counts.iter().all(|&n| n > 4));
        assert_eq!(bed.points.len(), bed.colors.len());
        assert_eq!(bed.points.len(), bed.normals.len());
        assert!(bed.indices.len() <= 3 * 12_000);
        for &c in &bed.colors {
            assert!(c.iter().all(|&v| (0.0..=1.0).contains(&v)));
        }
        for v in bed.indices.chunks_exact(3) {
            let [a, b, c] = [v[0], v[1], v[2]].map(|id| Vec3::from_array(bed.points[id as usize]));
            let n = (b - a).cross(c - a);
            assert!(n.length() > 1.0e-6);
            let normals = v
                .iter()
                .map(|&id| Vec3::from_array(bed.normals[id as usize]));
            assert!(normals.clone().all(|d| d.is_normalized()));
            assert!(normals.sum::<Vec3>().dot(n) > 0., "{v:?}");
        }
        assert_eq!(lotus().count_vertices(), bed.points.len());
    }
}
