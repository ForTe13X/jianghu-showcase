//! Small static mesh batches shared by the bridge, skiffs and shop.
//! A batch has one surface finish. Faces use local metre coordinates.
use crate::foliage_arch::with_tangents;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

#[derive(Default)]
pub(crate) struct Batch {
    pub(crate) points: Vec<[f32; 3]>,
    pub(crate) normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    tints: Vec<[f32; 4]>,
    indices: Vec<u32>,
}
impl Batch {
    // Project by the dominant axis to keep stone coursing continuous across
    // joints. Duplicate only at hard edges, never one entity per ornament.
    pub(crate) fn face(&mut self, p: &[Vec3]) {
        let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
        let n = normal.abs();
        let axis = if n.y >= n.x && n.y >= n.z {
            1
        } else if n.x > n.z {
            0
        } else {
            2
        };
        let first = self.points.len() as u32;
        for v in p {
            self.points.push(v.to_array());
            self.normals.push(normal.to_array());
            let uv = match axis {
                0 => [v.z, -v.y],
                1 => [v.x, v.z],
                _ => [v.x, -v.y],
            };
            self.uvs.push([uv[0] * 0.5, uv[1] * 0.5]);
        }
        for i in 2..p.len() as u32 {
            self.indices.extend([first, first + i - 1, first + i]);
        }
    }

    /// Sweep a section between stations. Each station is (z, bottom, top).
    pub(crate) fn course(
        &mut self,
        x: f32,
        width: f32,
        a: (f32, f32, f32),
        b: (f32, f32, f32),
        close: bool,
    ) {
        self.face(&[
            Vec3::new(x - width * 0.5, a.2, a.0),
            Vec3::new(x - width * 0.5, b.2, b.0),
            Vec3::new(x + width * 0.5, b.2, b.0),
            Vec3::new(x + width * 0.5, a.2, a.0),
        ]);
        self.open_course(x, width, a, b, close);
    }

    /// Four dressed edges and a continuous bearing plane. The seam
    /// darkens over the last 13 mm instead of stacking a second
    /// polygon above the paving. Input order is NW, SW, SE, NE.
    pub(crate) fn flag(&mut self, outer: [Vec3; 4], course: usize) {
        let mut inner = outer;
        for (i, p) in inner.iter_mut().enumerate() {
            let u = (outer[(i + 1) % 4] - outer[i]).normalize();
            let v = (outer[(i + 3) % 4] - outer[i]).normalize();
            *p += (u + v) * 0.013;
        }
        let start = self.points.len();
        self.face(&inner);
        let shade = 0.86 + 0.028 * ((course * 19 + course / 9) % 8) as f32;
        let base = [shade, shade, shade, 1.];
        self.tints.resize(start, [1.; 4]);
        self.tints.extend([base; 4]);
        let rim = [0.27, 0.25, 0.21, 1.];
        for i in 0..4 {
            let j = (i + 1) % 4;
            self.face(&[outer[i], outer[j], inner[j], inner[i]]);
            self.tints.extend([rim, rim, base, base]);
        }
        // Keep the brushing direction along X. Offset the stone
        // source for the next slab without changing texture scale.
        let u = ((course * 7) % 19) as f32 / 19.;
        let v = ((course * 13) % 23) as f32 / 23.;
        for uv in &mut self.uvs[start..] {
            uv[0] = u + uv[0] * 0.78;
            uv[1] = v + uv[1] * 0.78;
        }
    }

    /// Structural faces below the paving. Use the same stations
    /// for both to avoid cracks at the shoulder.
    pub(crate) fn open_course(
        &mut self,
        x: f32,
        width: f32,
        a: (f32, f32, f32),
        b: (f32, f32, f32),
        close: bool,
    ) {
        let edge = |dx, y, z| Vec3::new(x + dx * width, y, z);
        let [nw, ne, sw, se] = [
            edge(-0.5, a.2, a.0),
            edge(0.5, a.2, a.0),
            edge(-0.5, b.2, b.0),
            edge(0.5, b.2, b.0),
        ];
        let [nw0, ne0, sw0, se0] = [
            edge(-0.5, a.1, a.0),
            edge(0.5, a.1, a.0),
            edge(-0.5, b.1, b.0),
            edge(0.5, b.1, b.0),
        ];

        self.face(&[nw0, ne0, se0, sw0]);
        self.face(&[nw, nw0, sw0, sw]);
        self.face(&[ne, se, se0, ne0]);
        if close {
            self.face(&[nw, ne, ne0, nw0]);
            self.face(&[sw, sw0, se0, se]);
        }
    }

    /// Octagonal shafts, lotus-bud caps and bronze collars. Heights are
    /// relative to the local deck. A final horizontal fan seals the cap.
    pub(crate) fn post(&mut self, at: Vec3, profile: &[(f32, f32)]) {
        let pt = |j: usize, (y, r): (f32, f32)| {
            let (s, c) = ((j % 8) as f32 * std::f32::consts::FRAC_PI_4
                + std::f32::consts::FRAC_PI_8)
                .sin_cos();
            at + Vec3::new(c * r, y, s * r)
        };
        let top = profile[profile.len() - 1];
        for j in 0..8 {
            for pair in profile.windows(2) {
                self.face(&[
                    pt(j, pair[0]),
                    pt(j, pair[1]),
                    pt(j + 1, pair[1]),
                    pt(j + 1, pair[0]),
                ]);
            }
            self.face(&[at + Vec3::Y * top.0, pt(j + 1, top), pt(j, top)]);
        }
    }

    pub(crate) fn block(&mut self, at: Vec3, size: Vec3) {
        let b = at.y - 0.5 * size.y;
        let h = at.y + 0.5 * size.y;
        self.course(
            at.x,
            size.x,
            (at.z - size.z * 0.5, b, h),
            (at.z + size.z * 0.5, b, h),
            true,
        );
    }

    /// A body of revolution. Keep a hard turn at lips and cut edges,
    /// but share the slope at a gentle shoulder, including the UV seam.
    /// The exact rings also define the physical rim used by the grip.
    pub(crate) fn turn(&mut self, at: Vec3, profile: &[(f32, f32)], sides: usize) {
        let radial = |i: usize| {
            let (s, c) = (std::f32::consts::TAU * (i % sides) as f32 / sides as f32).sin_cos();
            Vec3::new(c, 0., s)
        };
        let slope = |i: usize| {
            let (y, r) = profile[i];
            let (h, w) = profile[i + 1];
            Vec2::new(h - y, r - w).normalize()
        };
        let normal = |axis: Vec3, n: Vec2| (axis * n.x + Vec3::Y * n.y).to_array();
        for (k, a) in profile.windows(2).enumerate() {
            let side = slope(k);
            let average = |other: Vec2| {
                if side.dot(other) > 0.66 {
                    (side + other).normalize()
                } else {
                    side
                }
            };
            let n0 = if k == 0 { side } else { average(slope(k - 1)) };
            let n1 = if k + 2 == profile.len() {
                side
            } else {
                average(slope(k + 1))
            };
            let p = |d: Vec3, (y, r): (f32, f32)| at + Vec3::Y * y + d * r;
            let mut d0 = radial(0);
            for i in 0..sides {
                let d1 = radial(i + 1);
                let first = self.normals.len();
                let q = [p(d0, a[0]), p(d0, a[1]), p(d1, a[1]), p(d1, a[0])];
                if a[0].1 == 0. {
                    self.face(&q[..3]);
                    self.normals[first..].copy_from_slice(&[
                        (Vec3::Y * n0.y.signum()).to_array(),
                        normal(d0, n1),
                        normal(d1, n1),
                    ]);
                } else if a[1].1 == 0. {
                    self.face(&[q[0], q[1], q[3]]);
                    self.normals[first..].copy_from_slice(&[
                        normal(d0, n0),
                        (Vec3::Y * n1.y.signum()).to_array(),
                        normal(d1, n0),
                    ]);
                } else {
                    self.face(&q);
                    self.normals[first..].copy_from_slice(&[
                        normal(d0, n0),
                        normal(d0, n1),
                        normal(d1, n1),
                        normal(d1, n0),
                    ]);
                }
                d0 = d1;
            }
        }
    }

    /// A paper shade has two open rims. Unwrap each panel
    /// around its axis so the ribs and light pass over the shoulder.
    pub(crate) fn lantern(&mut self, at: Vec3, profile: &[(f32, f32)], sides: usize) {
        debug_assert!(profile.len() >= 2 && profile.iter().all(|p| p.1 > 0.));
        let first = self.uvs.len();
        self.turn(at, profile, sides);
        let bottom = profile[0].0;
        let span = profile.last().unwrap().0 - bottom;
        for (i, uv) in self.uvs[first..].iter_mut().enumerate() {
            let j = (i / 4) % sides + usize::from(i % 4 >= 2);
            *uv = [
                j as f32 / sides as f32,
                (self.points[first + i][1] - at.y - bottom) / span,
            ];
        }
    }

    pub(crate) fn facets(&self) -> impl Iterator<Item = [Vec3; 3]> + '_ {
        self.indices
            .chunks_exact(3)
            .map(|ids| std::array::from_fn(|k| Vec3::from_array(self.points[ids[k] as usize])))
    }

    pub(crate) fn project_xz(&mut self, density: f32, offset: f32) {
        for ([x, _, z], uv) in self.points.iter().zip(&mut self.uvs) {
            *uv = [x * density + offset, z * density + offset];
        }
    }

    /// Orient the next component about its own origin, preserving
    /// texture directions along the cut faces.
    pub(crate) fn placed(&mut self, at: Vec3, q: Quat, build: impl FnOnce(&mut Self)) {
        let start = self.points.len();
        build(self);
        for v in &mut self.points[start..] {
            *v = (at + q * Vec3::from_array(*v)).to_array();
        }
        for n in &mut self.normals[start..] {
            *n = (q * Vec3::from_array(*n)).to_array();
        }
    }

    /// The siding scan contains parallel boards. Sample a strip inside
    /// one board so a printed seam never crosses a real one. The long
    /// grain follows the length of the piece, including its eased edges.
    pub(crate) fn timber(
        &mut self,
        along: Vec3,
        index: usize,
        stain: f32,
        build: impl FnOnce(&mut Self),
    ) {
        const STRIPS: [f32; 10] = [
            0.071, 0.144, 0.211, 0.279, 0.351, 0.425, 0.496, 0.565, 0.638, 0.853,
        ];
        let start = self.points.len();
        build(self);
        self.tints.resize(start, [1.; 4]);
        let mut bounds = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        for &pt in &self.points[start..] {
            let p = Vec3::from_array(pt);
            bounds = (bounds.0.min(p), bounds.1.max(p));
        }
        let center = (bounds.0 + bounds.1) * 0.5;
        let offset = Vec2::new(
            (index * 37 % 97) as f32 / 97.,
            STRIPS[index * 3 % STRIPS.len()],
        );
        let t = stain * (0.87 + 0.026 * (index * 11 % 9) as f32);
        for i in start..self.points.len() {
            let p = Vec3::from_array(self.points[i]);
            let n = Vec3::from_array(self.normals[i]);
            let u = (along - n * n.dot(along))
                .try_normalize()
                .unwrap_or_else(|| n.any_orthonormal_vector());
            let v = u.cross(n);
            let uv = offset + Vec2::new(u.dot(p) * 0.33, v.dot(p - center) * 0.22);
            self.uvs[i] = uv.to_array();
            self.tints.push([t, t, t, 1.]);
        }
    }

    /// Modulate the new vertices of a batch in linear light. Geometry,
    /// texture coordinates and prior stain variation stay in place.
    pub(crate) fn glaze(&mut self, first: usize, color: impl Fn(Vec3, Vec3) -> Vec3) {
        self.tints.resize(self.points.len(), [1.; 4]);
        for i in first..self.points.len() {
            let rgb = color(
                Vec3::from_array(self.points[i]),
                Vec3::from_array(self.normals[i]),
            );
            for (t, c) in self.tints[i][..3].iter_mut().zip(rgb.to_array()) {
                *t *= c;
            }
        }
    }

    pub(crate) fn mesh(mut self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        if !self.tints.is_empty() {
            self.tints.resize(self.points.len(), [1.; 4]);
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.tints);
        }
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.points);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_indices(Indices::U32(self.indices));
        with_tangents(mesh)
    }
}

/// The three service tables share construction and working height. Lay
/// the shoulder of the top below the bearing plane, including both end
/// caps. Neither crockery nor the shop's case needs a hidden offset.
pub(crate) fn tea_table([wood, lacquer, trim]: [&mut Batch; 3], centre: Vec3, half: Vec2) {
    let h = centre.y;
    let p = |x, y, z| Vec3::new(centre.x + x, y, centre.z + z);
    let (l, d) = (half.x, half.y);
    let (a, b) = (l - 0.097, d - 0.084);
    let block = |r: &mut Batch, y: f32, inset: f32, thickness: f32| {
        r.block(
            p(0., h - y, 0.),
            Vec3::new(2. * (l - inset), thickness, 2. * (d - inset)),
        );
    };
    block(wood, 0.061, 0.022, 0.057);
    block(wood, 0.031, 0.0015, 0.023);
    block(trim, 0.016, 0.003, 0.007);
    block(lacquer, 0.0065, 0.001, 0.013);
    for s in [-1., 1.] {
        // Stretchers, recessed apron, beaded lower rail.
        for (y, w, t) in [
            (0.183, 0.032, 0.041),
            (h - 0.127, 0.043, 0.106),
            (h - 0.181, 0.053, 0.017),
        ] {
            wood.block(p(0., y, b * s), Vec3::new(a * 2., t, w));
            wood.block(p(a * s, y, 0.), Vec3::new(w, t, b * 2.));
        }
        trim.block(
            p(0., h - 0.108, s * (b + 0.022)),
            Vec3::new(2. * a - 0.07, 0.003, 0.003),
        );
        for v in [-1., 1.] {
            let base = p(s * a, 0., v * b);
            wood.post(
                base,
                &[
                    (0., 0.049),
                    (0.032, 0.055),
                    (0.052, 0.045),
                    (0.215, 0.041),
                    (h - 0.217, 0.047),
                    (h - 0.195, 0.059),
                    (h - 0.081, 0.061),
                ],
            );
            trim.post(base, &[(0.025, 0.056), (0.039, 0.056)]);
            trim.post(base, &[(h - 0.209, 0.054), (h - 0.201, 0.059)]);
            // Small corner cleats, let into the rim.
            trim.block(
                p(s * (l - 0.056), h - 0.049, v * (d - 0.008)),
                Vec3::new(0.112, 0.073, 0.016),
            );
            trim.block(
                p(s * (l - 0.008), h - 0.049, v * (d - 0.061)),
                Vec3::new(0.016, 0.073, 0.090),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qinghe_table_top_matches_the_serving_plane() {
        use jianghu_world::qinghe::{TABLE_HALF, TABLE_TOP};
        let mut b: [Batch; 3] = std::array::from_fn(|_| Batch::default());
        let h = TABLE_TOP as f32 / 1000.;
        let half = Vec2::new(TABLE_HALF.0 as f32, TABLE_HALF.1 as f32) / 1000.;
        let [timber, top, corner] = &mut b;
        tea_table([timber, top, corner], Vec3::Y * h, half);
        for v in b.iter().flat_map(|a| &a.points) {
            assert!(v[0].abs() <= half.x + 1e-6 && v[2].abs() <= half.y + 1e-6);
            assert!(v[1] >= 0. && v[1] <= h + 1e-6);
        }
        assert!(
            b[1].points
                .iter()
                .filter(|v| (v[1] - h).abs() < 1e-6)
                .count()
                >= 4
        );
    }

    #[test]
    fn qinghe_glaze_shares_normals_at_the_seam_and_ends_at_the_lip() {
        let mut b = Batch::default();
        let n = 24;
        b.turn(
            Vec3::ZERO,
            &[(0., 0.06), (0.1, 0.091), (0.12, 0.090), (0.12, 0.)],
            n,
        );
        assert_eq!(b.facets().count(), n * 5);
        let dir = |i| Vec3::from_array(b.normals[i]);
        for i in 0..n {
            let j = (i + 1) % n;
            assert_eq!(dir(i * 4 + 2), dir(j * 4 + 1));
            assert_eq!(dir(i * 4 + 1), dir((i + n) * 4));
            assert!(dir((i + n) * 4 + 1).y.abs() < 0.10);
            assert_eq!(dir(8 * n + i * 3), Vec3::Y);
        }
    }
}
