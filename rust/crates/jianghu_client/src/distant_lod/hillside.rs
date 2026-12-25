//! Woodland crowns on the dry ground beyond the West Lake banks.
//!
//! Sample the same two triangles that the terrain batch submits, including
//! a snapped border. One optional stand per inner cell. The coarse crowns
//! belong to the longer view, never to the collision survey or near field.
use super::{Indices, LodRing, Mesh, PrimitiveTopology, RenderAssetUsages, SongMacroBiome};
use bevy::prelude::{IVec2, Vec2, Vec3};
use jianghu_world::{EXPANSION_MACRO_DESCRIPTORS, linan, sample_imperial_road};

// Head of a copse in metres from the lake, direction and length of
// its shoulder, then its height at the fullest part. The gaps leave
// pale exposed rock between successive groups on the same ridge.
const COPSES: [[f32; 5]; 16] = [
    [228., -90., -9., 48., 8.],
    [211., -28., -19., 57., 7.],
    [207., 30., -18., 48., 10.],
    [193., 67., -15., 31., 5.],
    [166., 92., 14., 43., 7.],
    [178., 126., -22., 35., 11.],
    [154., 171., -32., 30., 6.],
    [106., 193., -44., 7., 8.],
    [52., 207., -65., -14., 6.],
    [-82., 212., -48., -27., 9.],
    [-151., 157., -44., -48., 7.],
    [-192., 38., -13., -63., 10.],
    [-174., -85., 34., -60., 8.],
    [-83., -178., 42., -15., 5.],
    [18., -193., 67., 12., 9.],
    [119., -152., 47., 28., 7.],
];

#[derive(Default)]
struct Grove {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    triangles: Vec<u32>,
}

fn sample(at: Vec2, heights: &[f32], biomes: &[SongMacroBiome]) -> Option<(f32, Vec2)> {
    let ring = LodRing::Ring2;
    let span = ring.cell_size_m() as f32;
    if !at.is_finite() || at.min_element() < 0. || at.max_element() >= span {
        return None;
    }
    let step = ring.step_m() as f32;
    let tile = (at / step)
        .floor()
        .min(Vec2::splat((super::RING2_SUBDIV - 1) as f32));
    let stride = super::RING2_SUBDIV + 1;
    let i = tile.y as usize * stride + tile.x as usize;
    let a = [i, i + 1, i + stride, i + stride + 1];
    let [x, z] = (at / step - tile).to_array();
    let (base, u, v, dx, dz) = if x + z <= 1. {
        (a[0], a[1], a[2], x, z)
    } else {
        (a[3], a[2], a[1], 1. - x, 1. - z)
    };
    if [base, u, v].into_iter().any(|k| {
        !matches!(
            biomes[k],
            SongMacroBiome::BambooHighland
                | SongMacroBiome::JiangnanAlluvial
                | SongMacroBiome::SubalpineConifer
        )
    }) {
        return None;
    }
    let h = heights[base];
    let gradient = Vec2::new(heights[u] - h, heights[v] - h);
    let y = h + gradient.dot(Vec2::new(dx, dz));
    let slope = gradient / if base == i { step } else { -step };
    (y > 9. && slope.length_squared() < 1.85).then_some((y, slope))
}

impl Grove {
    fn point(&mut self, p: Vec3, normal: Vec3) -> u32 {
        self.positions.push(p.to_array());
        self.normals.push(normal.normalize().to_array());
        self.uv.push([p.x * 0.085, p.z * 0.085]);
        self.positions.len() as u32 - 1
    }

    fn crown(&mut self, centre: Vec2, base: f32, slope: Vec2, height: f32, phase: f32) {
        // A low spreading skirt, an uneven shoulder and a displaced
        // top. Both the stem and the skirt penetrate the supporting
        // triangle. No ribbons, alpha masks or camera-facing planes.
        let root = Vec3::new(centre.x, base, centre.y);
        let foot = self.point(root - Vec3::Y * height * 0.41, -Vec3::Y);
        let lean = Vec2::from_angle(phase) * (height * 0.11);
        let width = height * (0.86 + 0.17 * phase.sin());
        let broad = (0.5 + 0.5 * (1.8 * phase).cos()).powi(2);
        const SIDES: u32 = 6;
        let first = foot + 1;
        for upper in [false, true] {
            for i in 0..SIDES {
                let t = std::f32::consts::TAU * i as f32 / SIDES as f32;
                let dir = Vec2::from_angle(t + phase);
                let lobe = (phase + 2. * t).sin();
                let radius = width * (1. + 0.124 * lobe);
                let (offset, y, dy) = if upper {
                    (
                        dir * radius * (0.62 + 0.19 * broad) + lean * 0.64,
                        height * (0.73 + 0.14 * broad + 0.10 * lobe),
                        0.76 + 0.25 * lobe,
                    )
                } else {
                    (dir * radius, -0.086 * height, 0.22)
                };
                let terrain = slope.dot(offset) * if upper { 0.46 } else { 1. };
                self.point(
                    root + Vec3::new(offset.x, y + terrain, offset.y),
                    Vec3::new(dir.x - 0.31 * slope.x, dy, dir.y - 0.31 * slope.y),
                );
            }
        }
        let tip = self.point(root + Vec3::new(lean.x, height, lean.y), Vec3::Y);
        for i in 0..SIDES {
            let a = first + i;
            let b = first + (i + 1) % SIDES;
            let (c, d) = (a + SIDES, b + SIDES);
            self.triangles
                .extend_from_slice(&[foot, a, b, a, c, b, b, c, d, tip, d, c]);
        }
    }

    fn pine(&mut self, centre: Vec2, base: f32, height: f32, phase: f32) {
        // Leave the trunk visible between the two horizontal tufts. The
        // changing lean and off-axis boughs read from the side as well.
        let root = Vec3::new(centre.x, base, centre.y);
        let dir = Vec2::from_angle(phase);
        let axis = Vec3::new(dir.x, 0., dir.y);
        let lean = axis * (0.117 * height);
        let first = self.positions.len() as u32;
        for end in [false, true] {
            for j in 0..3 {
                let n = Vec2::from_angle(phase + std::f32::consts::TAU * j as f32 / 3.);
                let radial = Vec3::new(n.x, 0., n.y);
                let point = if end {
                    root + Vec3::Y * (0.865 * height) + lean + radial * 0.113
                } else {
                    root - Vec3::Y * 0.62 + radial * 0.26
                };
                self.point(point, radial);
            }
        }
        for i in 0..3 {
            let a = first + i;
            let b = first + (i + 1) % 3;
            self.triangles
                .extend_from_slice(&[a, a + 3, b, b, a + 3, b + 3]);
        }
        let scale = phase.cos();
        for (level, offset, width, cap) in [
            (0.67 + 0.028 * scale, -0.054, 0.213 + 0.042 * scale, 0.117),
            (0.86, 0.045, 0.174 - 0.029 * scale, 0.14),
        ] {
            let at = root + (Vec3::Y * height + lean) * level + axis * (height * offset);
            let low = self.point(at - Vec3::Y * (0.053 * height), -Vec3::Y);
            let tip = self.point(at + Vec3::Y * (cap * height), Vec3::Y);
            for j in 0..6 {
                let n = Vec2::from_angle(phase + std::f32::consts::TAU * j as f32 / 6.);
                let flute = (2.4 * j as f32 + level * phase).sin();
                let offset = Vec3::new(n.x, 0., n.y) * (width * height * (1. + 0.216 * flute));
                self.point(
                    at + offset + Vec3::Y * (0.027 * flute * height),
                    Vec3::new(n.x, 0.36, n.y),
                );
            }
            for j in 0..6 {
                let a = tip + 1 + j;
                let b = tip + 1 + (j + 1) % 6;
                self.triangles.extend_from_slice(&[low, a, b, tip, b, a]);
            }
        }
    }

    fn finish(self) -> Option<(Mesh, usize)> {
        if self.positions.is_empty() {
            return None;
        }
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        // The opaque macro material reads alpha as the rock mask.
        // A steep side of a crown must keep its seasonal leaf colour.
        let tint = [0.12_f32, 0.24, 0.17, 0.];
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![tint; self.positions.len()]);
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uv);
        let tris = self.triangles.len() / 3;
        mesh.insert_indices(Indices::U32(self.triangles));
        Some((mesh, tris))
    }
}

#[inline]
fn cell_hash01(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x & 0x00FF_FFFF) as f32 / 16_777_216.0
}

#[inline]
fn clears_continental_forest_exclusions(wx: f32, wz: f32) -> bool {
    // 1. Keep handcrafted Qinghe hero hub (`±272 m`) clear
    if wx.abs() <= 272.0 && wz.abs() <= 272.0 {
        return false;
    }
    // 2. Keep all 18 outer macro-city leveled pads (+32 m vista skirt) clear
    for desc in &EXPANSION_MACRO_DESCRIPTORS {
        let ax = desc.anchor_mm.0 as f32 * 0.001;
        let az = desc.anchor_mm.1 as f32 * 0.001;
        let hx = desc.bounds_half_mm.0 as f32 * 0.001 + 32.0;
        let hz = desc.bounds_half_mm.1 as f32 * 0.001 + 32.0;
        if (wx - ax).abs() <= hx && (wz - az).abs() <= hz {
            return false;
        }
    }
    // 3. Keep imperial post-road corridors (`< 14.5 m`) unobstructed
    sample_imperial_road(wx, wz).0 >= 14.5
}

/// Wave-12 (`M120`): Populates Ring-2 distant hillside forest stands across ALL forested
/// continental slopes outside Lin'an (`BambooHighland`, `JiangnanAlluvial`, `SubalpineConifer`),
/// strictly clearing hero hub, macro-city pads, and imperial highway corridors within a lean
/// triangle budget (`<= 680` tris/cell).
fn continental_stand(
    origin: IVec2,
    heights: &[f32],
    biomes: &[SongMacroBiome],
) -> Option<(Mesh, usize)> {
    const MAX_CELL_TRIS: usize = 680;
    const GRID: i32 = 6;
    let span = LodRing::Ring2.cell_size_m() as f32;
    let cell_step = span / GRID as f32;
    let mut grove = Grove::default();

    for gz in 0..GRID {
        for gx in 0..GRID {
            if grove.triangles.len() / 3 >= MAX_CELL_TRIS - 36 {
                break;
            }
            let h_seed = (origin.x as u32).wrapping_mul(73_856_093)
                ^ (origin.y as u32).wrapping_mul(19_349_663)
                ^ ((gx as u32) * 374_761_393)
                ^ ((gz as u32) * 668_265_263);
            // Organic clumping leaves exposed Song granite ridges & saddles between stands
            if cell_hash01(h_seed) < 0.36 {
                continue;
            }
            let lx = (gx as f32 + 0.18 + cell_hash01(h_seed + 1) * 0.64) * cell_step;
            let lz = (gz as f32 + 0.18 + cell_hash01(h_seed + 2) * 0.64) * cell_step;
            let at = Vec2::new(lx, lz);
            let wx = origin.x as f32 + lx;
            let wz = origin.y as f32 + lz;
            if !clears_continental_forest_exclusions(wx, wz) {
                continue;
            }
            let Some((base, slope)) = sample(at, heights, biomes) else {
                continue;
            };
            let phase = cell_hash01(h_seed + 3) * std::f32::consts::TAU;
            let height = 5.2 + cell_hash01(h_seed + 4) * 4.4;
            grove.crown(at, base, slope, height, phase);
            if (gx + gz * 3) % 4 == 1 && grove.triangles.len() / 3 <= MAX_CELL_TRIS - 28 {
                let foot = at + 2.4 * Vec2::from_angle(phase + 1.1);
                let fwx = origin.x as f32 + foot.x;
                let fwz = origin.y as f32 + foot.y;
                if clears_continental_forest_exclusions(fwx, fwz)
                    && let Some((ground, _)) = sample(foot, heights, biomes)
                {
                    grove.pine(foot, ground, height * (1.06 + 0.10 * phase.sin()), phase);
                }
            }
        }
    }
    grove.finish()
}

pub(super) fn stand(
    origin: IVec2,
    heights: &[f32],
    biomes: &[SongMacroBiome],
) -> Option<(Mesh, usize)> {
    let offset = IVec2::new(
        (linan::X / 1000).saturating_sub(origin.x),
        (linan::Z / 1000).saturating_sub(origin.y),
    );
    let span = LodRing::Ring2.cell_size_m();
    if offset.x < -360 || offset.y < -360 || offset.max_element() > span + 360 {
        return continental_stand(origin, heights, biomes);
    }
    if offset.x < -256 || offset.y < -256 || offset.max_element() > span + 256 {
        return None;
    }
    let mut grove = Grove::default();
    for (i, [x, z, dx, dz, h]) in COPSES.into_iter().enumerate() {
        let head = offset.as_vec2() + Vec2::new(x, z);
        let chord = Vec2::new(dx, dz);
        let normal = chord.normalize().perp();
        let count = (chord.length() / 3.25).ceil() as i32;
        for k in 0..count {
            let t = (k as f32 + 0.5) / count as f32;
            let phase = k as f32 * 2.40 + i as f32 * 0.87;
            let at = head + t * chord + normal * (3.9 * phase.cos() + 1.7 * (6. * t).sin());
            let Some((base, slope)) = sample(at, heights, biomes) else {
                continue;
            };
            // An exposed saddle between the fuller shoulders. Avoid a
            // continuous frieze, including when a copse spans two cells.
            let gap = 0.5 + 0.19 * (1.71 * i as f32).sin();
            let clear = (t - gap).abs();
            if clear < 0.105 {
                continue;
            }
            let spread = 1. - (2. * t - 1.).powi(2);
            let screen = ((clear - 0.105) / 0.21).clamp(0., 1.);
            let height =
                h * (0.343 + 0.32 * spread + 0.115 * (phase * 0.66).sin()) * (0.62 + 0.38 * screen);
            grove.crown(at, base, slope, height, phase);
            // Put the tall line on a shoulder, slightly down the slope.
            // Resample in the owning cell so every foot meets its triangle.
            if (k + i as i32 * 3) % 7 == 1 {
                let foot = at + 2.2 * Vec2::from_angle(phase);
                if let Some((ground, _)) = sample(foot, heights, biomes) {
                    let high = h * (1.03 + 0.108 * phase.sin());
                    grove.pine(foot, ground, high, phase);
                }
            }
        }
    }
    grove.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::distant_lod::{DistantCellKey, build_distant_cell_cpu};
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn linan_woodland_sits_on_the_submitted_diagonal_and_avoids_water() {
        let mut heights = [17.; 81];
        heights[1] = 15.;
        heights[9] = 19.;
        heights[10] = 23.;
        let mut biomes = [SongMacroBiome::JiangnanAlluvial; 81];
        let y = |x, z| sample(Vec2::new(x, z), &heights, &biomes).unwrap().0;
        // Neither triangle uses bilinear interpolation over the quad.
        assert_eq!(y(3., 3.), 17.);
        assert_eq!(y(9., 9.), 20.);
        assert_eq!(y(6., 6.), 17.);
        assert_eq!(y(96. - 0.001, 90.), 17.);
        for p in [Vec2::new(-0.01, 0.), Vec2::splat(96.), Vec2::new(1., 96.)] {
            assert!(sample(p, &heights, &biomes).is_none());
        }
        biomes[10] = SongMacroBiome::RiverGorge;
        assert!(sample(Vec2::splat(9.), &heights, &biomes).is_none());
        assert!(sample(Vec2::splat(3.), &heights, &biomes).is_some());
        heights[0] = 0.;
        assert!(sample(Vec2::splat(0.2), &heights, &biomes).is_none());
    }

    #[test]
    fn linan_ridge_pines_link_both_boughs_to_the_ground() {
        for i in 0..32 {
            let mut grove = Grove::default();
            let h = 7.;
            let base = 13.;
            let phase = i as f32 * 2.4;
            grove.pine(Vec2::ZERO, base, h, phase);
            assert_eq!((grove.positions.len(), grove.triangles.len()), (22, 90));
            let points: Vec<_> = grove.positions.into_iter().map(Vec3::from_array).collect();
            assert!(points[..3].iter().all(|p| p.y < base));
            assert!(points[3..6].iter().all(|p| p.y > base + 0.85 * h));
            // At each tuft's midsection the trunk axis must be inside
            // the ring. A disconnected cap would float above the gap.
            for j in [6, 14] {
                let centre = points[j] + Vec3::Y * (0.053 * h);
                let top = (points[3] + points[4] + points[5]) / 3.;
                let trunk = Vec2::new(top.x, top.z) * ((centre.y - base) / (top.y - base));
                for i in 0..6 {
                    let side = |k: usize| {
                        let p = points[j + 2 + k % 6];
                        Vec2::new(p.x, p.z) - trunk
                    };
                    assert!(side(i).perp_dot(side(i + 1)) > 0.);
                }
            }
        }
    }

    #[test]
    fn linan_crowns_stay_outside_the_site_with_an_explicit_triangle_budget() {
        let heights = [34.; 81];
        let biomes = [SongMacroBiome::BambooHighland; 81];
        let centre = IVec2::new(linan::X / 1000, linan::Z / 1000);
        let ring = LodRing::Ring2;
        let mut cells = 0;
        let mut tris = 0;
        for z in 20..=25 {
            for x in 16..=22 {
                let origin = IVec2::new(x, z) * ring.cell_size_m();
                if let Some((mesh, count)) = stand(origin, &heights, &biomes) {
                    cells += 1;
                    tris += count;
                    let VertexAttributeValues::Float32x3(points) =
                        mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap()
                    else {
                        panic!("wrong woodland positions");
                    };
                    for &[x, y, z] in points {
                        let plan = Vec2::new(x, z) + (origin - centre).as_vec2();
                        assert!(plan.abs().max_element() > 110.);
                        assert!((27.0..47.).contains(&y));
                    }
                    let indices: Vec<_> = mesh.indices().unwrap().iter().collect();
                    assert_eq!(indices.len(), 3 * count);
                    // A crown has 14 points on 24 faces. A pine has
                    // 22 points on 30 faces, including its six stem points.
                    let n = points.len();
                    let crowns = (22 * count - 30 * n) / 108;
                    let pines = (24 * n - 14 * count) / 108;
                    assert_eq!(14 * crowns + 22 * pines, n);
                    assert_eq!(24 * crowns + 30 * pines, count);
                    for f in indices.chunks_exact(3) {
                        let [a, b, c] = [f[0], f[1], f[2]].map(|i| Vec3::from_array(points[i]));
                        assert!((b - a).cross(c - a).length() > 0.01);
                    }
                }
            }
        }
        assert!((11..=24).contains(&cells), "{cells}");
        assert!((4000..=8000).contains(&tris), "{tris}");
        // A city-level screen at the same height would leak across
        // the banks and ignore the seed. Flat water has no crowns.
        assert!(stand(IVec2::new(2016, 2208), &[1.5; 81], &biomes).is_none());
        let cell = build_distant_cell_cpu(
            42,
            DistantCellKey {
                ring,
                cell: IVec2::new(21, 23),
                border_mask: 0,
            },
        );
        assert!(cell.woodland.is_some());
        assert!(cell.triangle_count > 128);
    }

    #[test]
    fn w12_continental_hillside_forests_cover_distant_mountains_outside_linan() {
        let ring = LodRing::Ring2;
        let span = ring.cell_size_m();
        // Sample forested Ring-2 terrain cells around Lushan, Taishan, Jianmen, and Chengdu hills
        // strictly outside Lin'an's ±256 m copse box!
        let probe_anchors: [(i32, i32); 4] = [
            (3_400, 4_200),  // Lushan White Deer hills
            (3_400, -1_500), // Taishan Ascent flanks
            (-3_600, -200),  // Jianmen Pass slopes
            (-3_200, 1_650), // Chengdu Sichuan foothills
        ];
        let mut forested_cells = 0usize;
        let mut total_tris = 0usize;
        for (ax, az) in probe_anchors {
            let base_cx = ax.div_euclid(span);
            let base_cz = az.div_euclid(span);
            for dz in -4i32..=4 {
                for dx in -4i32..=4 {
                    if dx.abs() <= 1 && dz.abs() <= 1 {
                        continue;
                    }
                    let cell = build_distant_cell_cpu(
                        42,
                        DistantCellKey {
                            ring,
                            cell: IVec2::new(base_cx + dx, base_cz + dz),
                            border_mask: 0,
                        },
                    );
                    if let Some(wood) = cell.woodland {
                        let tris = wood.indices().unwrap().len() / 3;
                        assert!(
                            tris > 0 && tris <= 720,
                            "continental hillside cell tris {tris} must be positive and within lean cap"
                        );
                        forested_cells += 1;
                        total_tris += tris;
                    }
                }
            }
        }
        assert!(
            forested_cells >= 24 && total_tris >= 2_500,
            "continental Ring-2 hillside forests must populate distant mountains outside Lin'an (cells={forested_cells}, tris={total_tris})"
        );
    }
}
