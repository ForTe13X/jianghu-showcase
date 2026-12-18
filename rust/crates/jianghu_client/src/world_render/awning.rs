//! Linen roofs for the stalls on Long Street and the other markets.
//! A sheet is pieced on the two beams. Its folded edge hangs down locally.
//! All poses, including the hems, are inside the shared overhead spans.
use super::{OverworldGroundSlab, ProceduralTextures, m};
use crate::joinery::Batch;
use bevy::prelude::*;
use jianghu_world::{
    StallDef,
    qinghe::layout::{self, AwningSpan},
};

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
    timber: &Handle<StandardMaterial>,
    stalls: &[StallDef],
) {
    if stalls.is_empty() {
        return;
    }
    let linen = tex
        .linen_fabric
        .to_material(materials, Color::WHITE, 0.9, 0.);
    if let Some(mut mat) = materials.get_mut(&linen) {
        mat.cull_mode = None;
        mat.double_sided = true;
    }
    for stall in stalls {
        let (wood, cloth) = tailor(stall);
        for (batch, finish) in [(wood, timber), (cloth, &linen)] {
            commands.spawn((
                OverworldGroundSlab,
                Mesh3d(meshes.add(batch.mesh())),
                MeshMaterial3d(finish.clone()),
            ));
        }
    }
}

fn support(wood: &mut Batch, stall: &StallDef, width: f32) {
    for (post, height) in layout::stall_supports(stall) {
        let x = m(post.centre.0);
        let z = m(post.centre.1);
        let h = m(height);
        let r = m(post.half.0);
        let start = wood.points.len();
        wood.lantern(
            Vec3::new(x, 0., z),
            &[
                (0., r),
                (0.139, r),
                (0.166, r * 0.944),
                (h - 0.12, r * 0.944),
                (h - 0.095, r),
                (h, r),
            ],
            16,
        );
        wood.glaze(start, |p, _| {
            if p.y < 0.14 || p.y > h - 0.095 {
                Vec3::new(0.52, 0.56, 0.63)
            } else {
                Vec3::new(1.34, 0.97, 0.75)
            }
        });
        if post.centre.0 < stall.x_mm {
            wood.course(
                m(stall.x_mm),
                width - 0.004,
                (z - 0.046, h, h + 0.099),
                (z + 0.046, h, h + 0.082),
                true,
            );
        }
    }
}

struct Dye {
    base: Vec3,
    silk: Vec3,
    cord: Vec3,
}

impl Dye {
    fn from(st: &StallDef) -> Self {
        let pigment = |[r, g, b]: [f32; 3], k: f32| {
            let c = Color::srgb(k * r, k * g, k * b).to_linear();
            Vec3::new(c.red, c.green, c.blue)
        };
        Self {
            base: pigment(st.canopy_rgb, 0.81),
            silk: pigment(st.stripe_rgb, 0.90),
            cord: pigment([0.89, 0.76, 0.54], 0.91),
        }
    }

    fn panel(&self, u: f32, row: usize) -> Vec3 {
        let u = u.abs();
        if row == 8 || u > 0.95 {
            self.base * 0.49
        } else if (0.89..0.912).contains(&u) || (0.21..0.23).contains(&u) {
            self.cord
        } else if u < 0.165 || (0.838..0.89).contains(&u) {
            self.silk
        } else {
            self.base
        }
    }
}

fn sheet(span: &AwningSpan, t: f32, x: f32, stall: &StallDef, post_z: f32) -> Vec3 {
    let (z, depth) = (span.feet.centre.1, span.feet.half.1);
    let z = m(z - depth) * (1. - t) + m(z + depth) * t;
    let v = (z - m(stall.z_mm)) / post_z;
    let u = x - m(stall.x_mm);
    let pull = (1. - v * v).max(0.);
    let fold = 7.9 * u + 0.45 * (u * 3.26 + v).sin() + 0.43 * v;
    let drop = pull * (0.042 - 0.013 * fold.cos() - 0.009 * (2. * fold).cos());
    let h = m(span.north) * (1. - t) + m(span.south) * t;
    Vec3::new(x, h - drop, z)
}

// Drape the narrow tabs from the same edge as the top. Leave just the
// two cuts for the projecting sign brackets at the tea stall.
fn fringe(cloth: &mut Batch, line: [Vec3; 2], dye: &Dye, main: Vec3, x: f32) {
    let mut edge = line;
    for (t, ink) in [(0.73, main), (0.815, dye.cord), (1., main * 0.59)] {
        let next = line.map(|p| {
            let u = p.x - x;
            let crest = (8.3 * u).cos();
            let hem = 2.345 + 0.027 * crest - 0.013 * (16.6 * u).cos();
            let sway = 0.014 * (17.3 * u).sin() * t;
            Vec3::new(p.x, p.y * (1. - t) + hem * t, p.z - 0.021 * t + sway)
        });
        let old = cloth.points.len();
        cloth.face(&[edge[0], next[0], next[1], edge[1]]);
        cloth.glaze(old, |_, _| ink);
        edge = next;
    }
}

fn tailor(st: &StallDef) -> (Batch, Batch) {
    let mut wood = Batch::default();
    let mut cloth = Batch::default();
    let spans = layout::stall_awning(st);
    let dye = Dye::from(st);
    let mid = m(st.x_mm);
    let hw = m(spans[0].feet.half.0);
    let post_z = m(st.z_mm - layout::stall_posts(st)[0].centre.1);
    support(&mut wood, st, 2. * hw);
    // Cut every span on the same lines, even where the flagstaff takes
    // the last few centimetres. There is no stripe floating above the sail.
    let mut cuts: Vec<f32> = (-20..=20).map(|i| mid + hw * i as f32 / 20.).collect();
    for u in [0.165, 0.21, 0.23, 0.838, 0.89, 0.912] {
        cuts.extend([mid - hw * u, mid + hw * u]);
    }
    let board = st.x_mm == layout::TEA_SIGN.centre.0;
    if board {
        for s in [-1., 1.] {
            let u = mid + s * m(layout::TEA_ARM_X);
            cuts.extend([u - 0.062, u + 0.062]);
        }
    }
    for span in &spans {
        let (x, r) = (span.feet.centre.0, span.feet.half.0);
        cuts.extend([m(x - r), m(x + r)]);
    }
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 0.0002);
    for (i, span) in spans.iter().enumerate() {
        let (x, r) = (span.feet.centre.0, span.feet.half.0);
        for xs in cuts.windows(2) {
            let centre = (xs[0] + xs[1]) * 0.5;
            if centre < m(x - r) || centre > m(x + r) {
                continue;
            }
            let u = (centre - mid) / hw;
            let p = |k: usize, t| sheet(span, t, xs[k], st, post_z);
            let base = dye.panel(u, i);
            let first = cloth.points.len();
            let strip = [p(0, 0.), p(0, 1.), p(1, 1.), p(1, 0.)];
            cloth.face(&strip);
            cloth.glaze(first, |p, _| {
                let wear = 0.955
                    + 0.040 * (19. * p.x + 3. * p.z).cos()
                    + 0.052 * (5. * p.x - 1.84 * p.z).sin();
                base * wear
            });
            if i + 1 == spans.len() {
                if board && ((centre - mid).abs() - m(layout::TEA_ARM_X)).abs() < 0.062 {
                    continue;
                }
                fringe(&mut cloth, [strip[1], strip[2]], &dye, dye.panel(u, 3), mid);
            }
        }
    }
    (wood, cloth)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::RngService;
    use jianghu_world::SettlementScene;

    #[test]
    fn qinghe_the_whole_linen_face_fits_one_reserved_span() {
        let scene = SettlementScene::build_qinghe(&mut RngService::new(42));
        let mut count = 0;
        let mut scarf = false;
        for stall in &scene.stalls {
            let spans = layout::stall_awning(stall);
            let supports = layout::stall_supports(stall);
            let (wood, cloth) = tailor(stall);
            let total = wood.facets().count() + cloth.facets().count();
            assert!((1000..=2350).contains(&total), "{} {total}", stall.label);
            count += 1;
            let mut low = f32::INFINITY;
            for (frame, batch) in [(false, &cloth), (true, &wood)] {
                for tri in batch.facets() {
                    let [p, q, r] = tri;
                    assert!((q - p).cross(r - p).length() > 1.0e-7);
                    if !frame {
                        low = low.min(p.y).min(q.y).min(r.y);
                    }
                    // Each envelope is convex. All three corners must be
                    // inside the SAME one, especially on both sides of the cut.
                    let eps = 0.00005;
                    let covered = spans.iter().any(|span| {
                        let f = span.feet;
                        tri.iter().all(|p| {
                            (p.x - m(f.centre.0)).abs() <= m(f.half.0) + eps
                                && (p.z - m(f.centre.1)).abs() <= m(f.half.1) + eps
                                && p.y >= m(span.bottom) - eps
                                && p.y <= m(span.north) + eps
                        })
                    });
                    let post = frame
                        && supports.iter().any(|(foot, height)| {
                            let base = Vec2::new(m(foot.centre.0), m(foot.centre.1));
                            tri.iter().all(|p| {
                                p.y >= 0.
                                    && p.y <= m(*height) + eps
                                    && Vec2::new(p.x, p.z).distance(base) <= m(foot.half.0) + eps
                            })
                        });
                    assert!(covered || post, "{} {frame} {tri:?}", stall.label);
                }
            }
            assert!((2.282..2.335).contains(&low));
            for span in spans {
                let f = span.feet;
                scarf |= f.half.0 != spans[0].feet.half.0;
                for mast in layout::CLOTH_MASTS {
                    let dx = ((mast.foot.0 - f.centre.0).abs() - f.half.0).max(0);
                    let dz = ((mast.foot.1 - f.centre.1).abs() - f.half.1).max(0);
                    assert!(dx.max(dz) > layout::ClothMast::RADIUS);
                }
            }
        }
        assert!(count >= 6 && scarf);
    }
}
