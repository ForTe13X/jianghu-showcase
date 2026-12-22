//! Both surfaces of a swept roof share the same profile and triangle
//! diagonal. The gallery and main ridge sit over a closed centre.
use super::{
    Indices, Mesh, PrimitiveTopology, RenderAssetUsages, Vec3, push_quad_normal,
    song_roof_ring_point, with_tangents,
};
use bevy::prelude::Vec3Swizzles;

const ROWS: usize = 8;
const SLICES: usize = 12;
const RIM: f32 = 0.14;
const REPEAT: f32 = 0.96;

#[derive(Default)]
struct Sheet {
    points: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    tex: Vec<[f32; 2]>,
    tile: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl Sheet {
    fn quad(&mut self, [a, b, c, d]: [Vec3; 4]) {
        push_quad_normal(
            &mut self.points,
            &mut self.normals,
            &mut self.tex,
            &mut self.indices,
            a,
            b,
            c,
            d,
            a.distance(b) / REPEAT,
            a.distance(d) / REPEAT,
        );
    }

    fn finish(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.points);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.tex);
        if !self.tile.is_empty() {
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, self.tile);
        }
        mesh.insert_indices(Indices::U32(self.indices));
        with_tangents(mesh)
    }

    fn close(&mut self, outline: &[Vec3], lower: bool) {
        let shift = if lower { Vec3::NEG_Y * RIM } else { Vec3::ZERO };
        let centre = Vec3::Y * outline[0].y;
        let base = self.points.len() as u32;
        let count = outline.len() as u32;
        for p in outline.iter().copied().chain([centre]) {
            self.points.push((p + shift).into());
            self.normals.push(if lower {
                Vec3::NEG_Y.into()
            } else {
                Vec3::Y.into()
            });
            self.tex.push((p.xz() / REPEAT).into());
            self.tile.push([0., 0.]);
        }
        for i in 0..count {
            let a = base + i;
            let b = base + (i + 1) % count;
            self.indices.extend(if lower {
                [b, a, base + count]
            } else {
                [a, b, base + count]
            });
        }
    }
}

#[derive(Clone, Copy)]
struct Roof {
    width: f32,
    depth: f32,
    height: f32,
    ridge: bool,
}

impl Roof {
    fn sample(self, face: usize, row: usize, slice: usize) -> Vec3 {
        // Sample both ends of a seam through exactly one expression.
        let (side, i) = if slice == SLICES {
            ((face + 1) % 4, 0)
        } else {
            (face, slice)
        };
        song_roof_ring_point(
            self.width,
            self.depth,
            self.height,
            self.ridge,
            side,
            row as f32 / ROWS as f32,
            i as f32 / SLICES as f32,
        )
    }

    fn slope(self, face: usize, s: &mut Sheet, centre: &mut Vec<Vec3>) {
        let across = |p: Vec3| if face.is_multiple_of(2) { p.x } else { p.z };
        let stride = SLICES + 1;
        let mut grid = Vec::with_capacity(stride * (ROWS + 1));
        let mut runs = [0.; ROWS + 1];
        for row in 0..=ROWS {
            for col in 0..=SLICES {
                grid.push(self.sample(face, row, col));
            }
            if row > 0 {
                let mid = row * stride + SLICES / 2;
                runs[row] = runs[row - 1] + grid[mid].distance(grid[mid - stride]);
            }
        }
        centre.extend_from_slice(&grid[ROWS * stride..ROWS * stride + SLICES]);

        for lower in [false, true] {
            let base = s.points.len();
            for (r, &run) in runs.iter().enumerate() {
                for i in 0..=SLICES {
                    let p = grid[r * stride + i];
                    let dx = grid[r * stride + (i + 1).min(SLICES)]
                        - grid[r * stride + i.saturating_sub(1)];
                    let dy = grid[(r + 1).min(ROWS) * stride + i]
                        - grid[r.saturating_sub(1) * stride + i];
                    let n = dx.cross(dy).normalize_or(Vec3::Y);
                    let lane = across(p);
                    let (q, normal, tile) = if lower {
                        (p - Vec3::Y * RIM, -n, [0., 0.])
                    } else {
                        (p, n, [lane, run])
                    };
                    s.points.push(q.into());
                    s.normals.push(normal.into());
                    s.tex.push([lane / REPEAT, run / REPEAT]);
                    s.tile.push(tile);
                    if r < ROWS && i < SLICES {
                        let a = (base + r * stride + i) as u32;
                        let b = a + 1;
                        let c = b + stride as u32;
                        let d = a + stride as u32;
                        s.indices.extend(if lower {
                            [a, c, b, a, d, c]
                        } else {
                            [a, b, c, a, c, d]
                        });
                    }
                }
            }
        }
        for edge in grid[..stride].windows(2) {
            let (a, b) = (edge[0], edge[1]);
            s.quad([a - Vec3::Y * RIM, b - Vec3::Y * RIM, b, a]);
            // Keep the clay rolls lined up with their end tiles at the rim.
            s.tile.extend([
                [across(a), -RIM],
                [across(b), -RIM],
                [across(b), 0.],
                [across(a), 0.],
            ]);
        }
    }
}

pub fn build_curved_song_roof_mesh(width: f32, depth: f32, height: f32, with_ridge: bool) -> Mesh {
    let roof = Roof {
        width,
        depth,
        height,
        ridge: with_ridge,
    };
    let mut shell = Sheet::default();
    let mut outline = Vec::with_capacity(4 * SLICES);
    for face in 0..4 {
        roof.slope(face, &mut shell, &mut outline);
    }
    shell.close(&outline, false);
    shell.close(&outline, true);
    shell.finish()
}

/// Extend an individual rafter from the cornice to the actual rendered
/// underside. Interpolate on the rim polyline so the ends follow the flare.
fn seat(roof: Roof, face: usize, f: f32) -> (Vec3, Vec3) {
    let t = SLICES as f32 * f;
    let i = (t.floor() as usize).min(SLICES - 1);
    let outer = roof
        .sample(face, 0, i)
        .lerp(roof.sample(face, 0, i + 1), t - i as f32);
    let x = 0.5 * roof.width - 0.68;
    let z = 0.5 * roof.depth - 0.68;
    let run = 2. * f - 1.;
    let inner = match face {
        0 => Vec3::new(x * run, -RIM, z),
        1 => Vec3::new(x, -RIM, -z * run),
        2 => Vec3::new(-x * run, -RIM, -z),
        _ => Vec3::new(-x, -RIM, z * run),
    };
    (inner, outer - RIM * Vec3::Y)
}

pub fn rafter_mesh(width: f32, depth: f32, height: f32, ridge: bool) -> Mesh {
    let roof = Roof {
        width,
        depth,
        height,
        ridge,
    };
    let mut beams = Sheet::default();
    for face in 0usize..4 {
        let span = if face.is_multiple_of(2) { width } else { depth };
        let count = ((span - 0.7) / 0.84).round().clamp(4., 16.) as usize;
        for i in 0..count {
            let (a, b) = seat(roof, face, (i as f32 + 0.5) / count as f32);
            let axis = (b - a).normalize();
            let right = Vec3::Y.cross(axis).normalize() * 0.056;
            let down = -Vec3::Y * 0.116;
            let e = b - axis * 0.065;
            let [l, r, u, v] = [a - right, a + right, e + right, e - right];
            beams.quad([l, v, u, r]);
            beams.quad([l + down, r + down, u + down, v + down]);
            for [p, q] in [[l, r], [r, u], [u, v], [v, l]] {
                beams.quad([p, q, q + down, p + down]);
            }
        }
    }
    beams.finish()
}

/// Paired closed-soffit curved tile shell + 4-side seated timber rafter bank for multi-region
/// *Yingzao Fashi* roofs across `R01–R31` (preventing open underside gaps on outer buildings).
#[allow(dead_code)]
pub struct ClosedSoffitRoofMeshes {
    pub roof_tiles: Mesh,
    pub rafters: Mesh,
}

/// Builds both the watertight closed-soffit tile mesh (with `UV_1` drip-lip tile coordinates)
/// and the matching 4-face seated timber rafter mesh for any rectangular Song hall or pavilion.
#[allow(dead_code)]
pub fn build_closed_soffit_roof_pair(
    width: f32,
    depth: f32,
    height: f32,
    with_ridge: bool,
) -> ClosedSoffitRoofMeshes {
    ClosedSoffitRoofMeshes {
        roof_tiles: build_curved_song_roof_mesh(width, depth, height, with_ridge),
        rafters: rafter_mesh(width, depth, height, with_ridge),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    use std::collections::HashMap;

    fn points(mesh: &Mesh) -> &[[f32; 3]] {
        match mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap() {
            VertexAttributeValues::Float32x3(p) => p,
            _ => unreachable!(),
        }
    }

    fn closed(mesh: &Mesh, budget: usize) {
        let p = points(mesh);
        let key = |i: usize| p[i].map(|n| if n == 0. { 0 } else { n.to_bits() });
        let ids: Vec<_> = mesh.indices().unwrap().iter().collect();
        assert!(ids.len() <= budget * 3);
        let mut edges = HashMap::new();
        for t in ids.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]];
            let [x, y, z] = [a, b, c].map(|i| Vec3::from(p[i]));
            assert!((y - x).cross(z - x).length_squared() > 1e-12);
            for (start, end) in [(key(a), key(b)), (key(b), key(c)), (key(c), key(a))] {
                assert_ne!(start, end);
                assert!(edges.insert((start, end), ()).is_none(), "duplicate edge");
            }
        }
        assert!(edges.keys().all(|&(a, b)| edges.contains_key(&(b, a))));
        let Some(VertexAttributeValues::Float32x4(tangents)) =
            mesh.attribute(Mesh::ATTRIBUTE_TANGENT)
        else {
            panic!("missing tangent frame")
        };
        assert!(tangents.iter().flatten().all(|n| n.is_finite()));
    }

    const SHAPES: [(f32, f32, f32, bool); 4] = [
        (10., 9., 2.25, true),
        (7.7, 18., 2.35, true),
        (16., 7.5, 1.32, false),
        (6.3, 6.3, 2.15, true),
    ];

    #[test]
    fn qinghe_roof_lining_tracks_the_outer_tiles_to_a_closed_crown() {
        for (w, d, h, ridge) in SHAPES {
            let roof = build_curved_song_roof_mesh(w, d, h, ridge);
            closed(&roof, 1728);
            let p = points(&roof);
            let Some(VertexAttributeValues::Float32x2(uv)) = roof.attribute(Mesh::ATTRIBUTE_UV_1)
            else {
                panic!("missing cover tile coordinates")
            };
            assert_eq!(p.len(), uv.len());
            let n = (SLICES + 1) * (ROWS + 1);
            for face in 0..4 {
                let base = face * (2 * n + 4 * SLICES);
                for i in base..base + n {
                    let below = Vec3::from(p[i]) - Vec3::Y * RIM;
                    assert_eq!(below.to_array(), p[i + n]);
                    assert_eq!(uv[i + n], [0., 0.]);
                    if i > base + SLICES {
                        assert!(uv[i][1] > uv[i - SLICES - 1][1]);
                    }
                }
                for i in 0..SLICES {
                    let end = base + 2 * n + 4 * i;
                    assert_eq!(uv[end + 3], uv[base + i]);
                    assert_eq!(uv[end + 2], uv[base + i + 1]);
                }
            }
        }
    }

    #[test]
    fn qinghe_eaves_have_seated_timber_on_both_sides_of_the_street() {
        for (width, depth, height, ridge) in SHAPES {
            let roof = Roof {
                width,
                depth,
                height,
                ridge,
            };
            let mesh = rafter_mesh(width, depth, height, ridge);
            closed(&mesh, 768);
            assert!(mesh.attribute(Mesh::ATTRIBUTE_UV_1).is_none());
            for face in 0..4 {
                for t in [0.04, 0.23, 0.5, 0.96] {
                    let (a, b) = seat(roof, face, t);
                    assert!(a.x.abs() < width / 2. - 0.57 && a.z.abs() < depth / 2. - 0.57);
                    assert!((b - a).xz().length() >= 0.65);
                    assert!(b.y >= a.y && (t == 0.5 || b.y > a.y));
                }
            }
        }
    }

    #[test]
    fn multi_region_closed_soffit_4_rafter_roofs_stay_watertight_across_outer_city_spans() {
        // Representative Northern Song building spans across Qinghe, West Lake, Chengdu,
        // Jianmen Pass, Jingdezhen, and M102 outer macro cutaway eaves (`R14–R31`).
        let multi_region_spans = [
            (13.96_f32, 4.92_f32, 1.55_f32, true),
            (16.36, 4.78, 1.65, true),
            (15.56, 3.84, 1.48, true),
            (8.6, 8.6, 2.20, true),
            (12.4, 6.2, 1.75, false),
        ];
        for (w, d, h, ridge) in multi_region_spans {
            let pair = build_closed_soffit_roof_pair(w, d, h, ridge);
            closed(&pair.roof_tiles, 1728);
            closed(&pair.rafters, 768);
            assert!(pair.roof_tiles.attribute(Mesh::ATTRIBUTE_UV_1).is_some());
            assert!(pair.rafters.attribute(Mesh::ATTRIBUTE_UV_1).is_none());
        }
    }
}
