//! Stationary freight cart outside the confectionery. The cargo, both
//! wheels and the shafts are children of one breakable prop.
use super::{ProceduralTextures, m};
use crate::joinery::Batch;
use bevy::prelude::*;
use jianghu_world::qinghe;
use std::f32::consts::{FRAC_PI_2, TAU};

fn wheel(timber: &mut Batch, iron: &mut Batch, side: f32) {
    let centre = Vec3::new(-0.068, 0.545, 0.68 * side);
    let roll = Quat::from_rotation_x(FRAC_PI_2 * side);
    timber.placed(centre, roll, |b| {
        b.turn(
            Vec3::ZERO,
            &[
                (-0.044, 0.486),
                (-0.044, 0.528),
                (0.044, 0.528),
                (0.044, 0.486),
                (0.036, 0.479),
                (-0.036, 0.479),
                (-0.044, 0.486),
            ],
            36,
        );
        for i in 0..14 {
            b.placed(
                Vec3::ZERO,
                Quat::from_rotation_y(TAU * i as f32 / 14. + 0.18),
                |spoke| {
                    spoke.block(Vec3::Z * 0.289, Vec3::new(0.031, 0.038, 0.405));
                },
            );
        }
        b.turn(
            Vec3::ZERO,
            &[
                (-0.128, 0.09),
                (-0.052, 0.116),
                (0.058, 0.116),
                (0.094, 0.085),
                (0.094, 0.),
            ],
            16,
        );
    });
    iron.placed(centre, roll, |b| {
        b.turn(
            Vec3::ZERO,
            &[
                (-0.039, 0.522),
                (-0.039, 0.539),
                (-0.033, 0.545),
                (0.033, 0.545),
                (0.039, 0.539),
                (0.039, 0.522),
            ],
            36,
        );
        b.turn(
            Vec3::ZERO,
            &[(0.045, 0.118), (0.066, 0.118), (0.067, 0.099)],
            16,
        );
        b.turn(
            Vec3::ZERO,
            &[(0.09, 0.059), (0.118, 0.047), (0.118, 0.)],
            12,
        );
    });
}

// Cords compress each bolt of cloth. The cross section flattens
// against the deck and the ends are drawn in at the side boards.
fn load_cloth(bundle: &mut Batch, rope: &mut Batch) {
    for j in 0..3 {
        let x = -0.581 + j as f32 * 0.517;
        let crown = [0.424, 0.549, 0.339][j];
        let at = Vec3::new(x, 0.799, 0.);
        let surface = |a: f32, t: f32| {
            let (s, c) = a.sin_cos();
            let curve = |v: f32| v.signum() * v.abs().powf(0.61);
            let cross = t.abs();
            let seam = (1. - (cross - 0.59).abs() / 0.13).max(0.);
            let scale = 1. - 0.108 * cross.powi(6) - 0.048 * seam
                + 0.015 * (a * 9. + t * 2.76).cos()
                + 0.011 * (15. * a + t).cos();
            at + Vec3::new(
                0.239 * curve(s) * scale,
                crown * 0.50 * (1. + curve(c) * scale),
                0.524 * t,
            )
        };
        let rows = [
            -1., -0.87, -0.66, -0.59, -0.52, -0.28, 0., 0.28, 0.52, 0.59, 0.66, 0.87, 1.,
        ];
        for i in 0..24 {
            let a = TAU * i as f32 / 24.;
            let b = TAU * (i + 1) as f32 / 24.;
            for t in rows.windows(2) {
                bundle.face(&[
                    surface(a, t[0]),
                    surface(a, t[1]),
                    surface(b, t[1]),
                    surface(b, t[0]),
                ]);
            }
            for sign in [-1., 1.] {
                let end = at + Vec3::new(0., 0.48 * crown, 0.525 * sign);
                let mut f = [end, surface(b, sign), surface(a, sign)];
                if sign < 0. {
                    f.swap(1, 2);
                }
                bundle.face(&f);
                let raised = |ang: f32, v: f32| {
                    let mid = at + Vec3::Y * crown * 0.5;
                    let mut q = surface(ang, 0.59 * sign) - mid;
                    q.z = (v * sign) / 1.022;
                    mid + q * 1.022
                };
                let u = 0.59 * 0.524;
                let v = u + 0.013;
                let mut belt = [
                    raised(a, u - 0.013),
                    raised(a, v),
                    raised(b, v),
                    raised(b, u - 0.013),
                ];
                if sign < 0. {
                    belt.reverse();
                }
                rope.face(&belt);
            }
        }
    }
}

fn build() -> [Batch; 4] {
    let [mut wood, mut steel, mut bundle, mut rope] = std::array::from_fn(|_| Batch::default());
    let foot = qinghe::cart_floor((0, 0));
    let rear = m(foot.centre.0 - foot.half.0);
    let front = m(foot.centre.0 + foot.half.0);
    let bed = 0.786;
    let axle = Vec3::new(-0.068, 0.545, 0.);
    wood.block(axle, Vec3::new(0.132, 0.131, 1.336));
    wood.block(
        Vec3::new((bed + rear) * 0.5, 0.76, 0.),
        Vec3::new(bed - rear, 0.08, 1.114),
    );
    for sign in [-1., 1.] {
        wheel(&mut wood, &mut steel, sign);
        let beam = |x, y| Vec3::new(x, y, 0.399 * sign);
        wood.block(
            beam((front + rear) * 0.5, 0.665),
            Vec3::new(front - rear, 0.117, 0.085),
        );
        wood.block(beam(1.145, 0.333), Vec3::new(0.063, 0.666, 0.067));
        steel.block(beam(1.145, 0.038), Vec3::new(0.068, 0.076, 0.074));
        for x in [1.765, 1.956, -0.068] {
            rope.block(beam(x, 0.666), Vec3::new(0.061, 0.125, 0.092));
        }
        for i in 0..3 {
            let h = 0.838 + 0.089 * i as f32;
            wood.block(
                Vec3::new(-0.086, h, 0.554 * sign),
                Vec3::new(bed - rear - 0.025, 0.08, 0.047),
            );
            wood.block(
                Vec3::new((bed + rear) * 0.5 + sign * 0.832, h, 0.),
                Vec3::new(0.04, 0.08, 1.08),
            );
        }
        for x in [-0.887, -0.442, 0.254, 0.712] {
            wood.block(
                Vec3::new(x, 0.917, sign * 0.583),
                Vec3::new(0.036, 0.38, 0.034),
            );
            steel.block(
                Vec3::new(x, 1.078, sign * 0.583),
                Vec3::new(0.041, 0.031, 0.039),
            );
        }
    }
    load_cloth(&mut bundle, &mut rope);
    [wood, steel, bundle, rope]
}

pub(super) fn cart(
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
) -> [(Batch, Handle<StandardMaterial>); 4] {
    let timber = tex
        .oak_timber
        .to_material(materials, Color::srgb(0.52, 0.35, 0.25), 0.86, 0.);
    let steel = tex
        .bare_steel
        .to_material(materials, Color::srgb(0.24, 0.265, 0.27), 0.65, 0.51);
    let cloth = tex
        .linen_fabric
        .to_material(materials, Color::srgb(0.27, 0.40, 0.43), 0.96, 0.);
    let rope = tex
        .woven_twill
        .to_material(materials, Color::srgb(0.75, 0.57, 0.33), 0.77, 0.);
    let [a, b, c, d] = build();
    [(a, timber), (b, steel), (c, cloth), (d, rope)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qinghe_cart_including_ties_and_wheel_caps_stays_in_the_occupied_space() {
        let b = build();
        let foot = qinghe::cart_floor((0, 0));
        let half = Vec2::new(m(foot.half.0), m(foot.half.1));
        let mut count = 0;
        for batch in &b {
            assert!(batch.normals.iter().flatten().all(|n| n.is_finite()));
            for &[x, y, z] in &batch.points {
                assert!((x - m(foot.centre.0)).abs() <= half.x + 1e-6 && z.abs() <= half.y);
                assert!((-0.00001..=m(qinghe::CART_HEIGHT)).contains(&y));
            }
            count += batch.facets().count();
        }
        for side in [-1., 1.] {
            assert!(
                b[1].points
                    .iter()
                    .any(|p| p[1].abs() < 0.00001 && p[2] * side > 0.5)
            );
        }
        assert!(count < 6200, "{count} cart faces");
    }
}
