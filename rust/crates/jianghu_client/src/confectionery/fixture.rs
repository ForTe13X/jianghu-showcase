//! Open-front shop on Long Street. All dimensions are in metres here,
//! converted from the same counter plan as the collision solver.
use super::lotus::{baked, bitten, flake, lotus};
use super::{Beat, Sale, WorldRegionId, ease, metres as m, point, reserve, shop};
use crate::{
    SimRes, joinery::Batch, textures::ProceduralTextures, world_render::OverworldGroundSlab,
};
use bevy::prelude::*;

#[derive(Default)]
struct Shop {
    frame: Batch,
    oak: Batch,
    gilt: Batch,
    cinnabar: Batch,
    lacquer: Batch,
    celadon: Batch,
    ink: Batch,
    linen: Batch,
    linen_tint: Vec<[f32; 4]>,
    paper: Batch,
    patina: Batch,
    canopy: Batch,
}

// Align the head rail over the existing street lantern, with an
// independent support. The sun angle shades the working faces, the
// steeper sight line from the street clears the full width of the case.
fn shade_point(u: f32, v: f32) -> Vec3 {
    let sag = (u * std::f32::consts::PI).sin();
    let fold = (v * std::f32::consts::TAU * 6.).sin();
    Vec3::new(
        m(shop::LANTERN.0) + 1.731 * u,
        3.725 - 0.532 * u - sag * (0.044 + 0.039 * fold),
        m(shop::SHELF.centre.1) + 0.15 + v * 4.318,
    )
}

// A pair of projecting beams from the cupboard post carry the head
// rail past the passage. The lantern below is a breakable world prop.
// Its removal must leave the roof supported and the doorway clear.
fn bracket(batch: &mut Batch, a: Vec3, b: Vec3, width: f32) {
    let d = (b - a).normalize();
    let x = d.cross(Vec3::Y).normalize() * width * 0.5;
    let y = d.cross(x);
    let end = [x + y, -x + y, -x - y, x - y];
    batch.face(&end.map(|p| b + p));
    let mut back = end.map(|p| a + p);
    back.reverse();
    batch.face(&back);
    for i in 0..4 {
        let (u, v) = (end[i], end[(i + 1) % 4]);
        batch.face(&[a + u, a + v, b + v, b + u]);
    }
}

fn supports(s: &mut Shop, hinge: Vec3, free: Vec3) {
    let post = Vec3::new(
        m(shop::X + shop::SHELF.half.0 - 87),
        0.,
        m(shop::SHELF.centre.1) + 0.19,
    );
    let arm = hinge - Vec3::Y * 0.054;
    let toe = free - Vec3::Y * 0.039;
    bracket(&mut s.frame, post.with_y(2.532), arm, 0.102);
    bracket(&mut s.frame, post.with_y(2.281), toe, 0.082);
    // One knee under the rail and one diagonal up the back. Keep
    // the walkway and the hollow of the sail clear of the braces.
    let rail = arm + Vec3::Z * 1.931;
    bracket(&mut s.oak, post.with_y(2.318), rail, 0.076);
    bracket(&mut s.oak, post.with_y(2.54), arm.lerp(toe, 0.48), 0.052);
    s.gilt.block(arm, Vec3::new(0.121, 0.127, 0.115));
    s.cinnabar.block(rail, Vec3::new(0.093, 0.105, 0.076));
}

fn sun_blind(s: &mut Shop) {
    let hinge = shade_point(0., 0.);
    let free = shade_point(1., 0.);
    let run = shade_point(0., 1.).z - hinge.z;
    let north = hinge.z;
    for (origin, thick) in [(hinge, 0.068), (free, 0.034)] {
        s.frame.block(
            origin + Vec3::new(0., -0.021, run * 0.5),
            Vec3::new(thick, thick, run + 0.106),
        );
        for sign in [north, north + run] {
            s.gilt.block(
                Vec3::new(origin.x, origin.y - 0.021, sign),
                Vec3::new(thick + 0.009, thick + 0.009, 0.026),
            );
        }
    }
    supports(s, hinge, free);
    for t in [0., 0.5, 1.] {
        let rail = |u: f32, d: f32, n: f32| shade_point(u, t) + Vec3::new(0., d - 0.049, n * 0.016);
        for i in 0..6 {
            let u = i as f32 / 6.;
            let w = (i + 1) as f32 / 6.;
            s.frame.face(&[
                rail(u, 0., -1.),
                rail(w, 0., -1.),
                rail(w, 0., 1.),
                rail(u, 0., 1.),
            ]);
            s.frame.face(&[
                rail(u, 0.034, -1.),
                rail(u, 0.034, 1.),
                rail(w, 0.034, 1.),
                rail(w, 0.034, -1.),
            ]);
            for n in [-1., 1.] {
                let mut p = [
                    rail(u, 0., n),
                    rail(w, 0., n),
                    rail(w, 0.034, n),
                    rail(u, 0.034, n),
                ];
                if n < 0. {
                    p.reverse();
                }
                s.frame.face(&p);
            }
        }
    }
    // Pieced cloth, a narrow double selvedge, then the reinforced hem.
    // Preserve the continuous sheet on the underside as well as above.
    let stations = [
        0., 0.11, 0.24, 0.38, 0.51, 0.64, 0.78, 0.88, 0.89, 0.906, 0.927, 0.971, 1.,
    ];
    for (i, us) in stations.windows(2).enumerate() {
        for j in 0..48 {
            let p = |a: usize, b: usize| shade_point(us[a], (b + j) as f32 / 48.);
            let tint = if i == 11 || j == 0 || j == 47 {
                &mut s.ink
            } else if i == 7 || i == 9 {
                &mut s.linen
            } else {
                &mut s.canopy
            };
            let face = [p(0, 0), p(0, 1), p(1, 1), p(1, 0)];
            tint.face(&face);
            // Two-sided fabric with a sewn hem. Offset the underside
            // slightly so the folds don't show through one another.
            let underside = face.map(|k| k - Vec3::Y * 0.003);
            tint.face(&[underside[3], underside[2], underside[1], underside[0]]);
        }
    }
    s.canopy.project_xz(1.16, 0.);
}

// A silk tie pins a narrow paper seal to the stopper. Its lower end
// follows the turned shoulder. Leave some jars open to the glaze.
fn seal(s: &mut Shop, at: Vec3, h: f32, angle: f32) {
    let toward = Vec3::new(angle.sin(), 0., angle.cos());
    let side = Vec3::Y.cross(toward);
    let strip = |y: f32, r: f32, w: f32, x: f32| {
        let mid = at + toward * r + Vec3::Y * y + side * x;
        [mid - side * w, mid + side * w]
    };
    // Bottom to top, seen from the street. Turn the paper over the lid.
    let edge = [
        strip(h - 0.121, 0.104, 0.016, -0.006),
        strip(h - 0.071, 0.103, 0.017, -0.003),
        strip(h - 0.042, 0.091, 0.017, -0.001),
        strip(h - 0.023, 0.075, 0.017, 0.),
        strip(h - 0.016, 0.076, 0.017, 0.),
        strip(h + 0.011, 0.059, 0.017, 0.),
        strip(h + 0.011, 0.006, 0.017, 0.),
    ];
    for pair in edge.windows(2) {
        let [a, b] = pair[0];
        let [d, c] = pair[1];
        s.linen.face(&[a, b, c, d]);
    }
    let stamp = at + toward * 0.105 + Vec3::Y * (h - 0.101) - side * 0.005;
    s.cinnabar.face(&[
        stamp - side * 0.013,
        stamp - Vec3::Y * 0.012,
        stamp + side * 0.013,
        stamp + Vec3::Y * 0.012,
    ]);
    for i in 0..2 {
        let y = h - 0.087 + i as f32 * 0.009;
        let [a, b] = strip(y, 0.104, 0.011, -0.004);
        s.ink
            .face(&[a, b, b + Vec3::Y * 0.003, a + Vec3::Y * 0.003]);
    }
}

// Six planks per tile of the timber map. Centre the single lid on
// one plank. A rolled arris catches light without moving its flat top.
fn lid(timber: &mut Batch, w: f32, d: f32) {
    let rim = |inset: f32, y: f32| {
        let (a, b) = (0.5 * w - inset, 0.5 * d - inset);
        let cut = 0.006;
        [
            [-a + cut, -b],
            [-a, -b + cut],
            [-a, b - cut],
            [-a + cut, b],
            [a - cut, b],
            [a, b - cut],
            [a, -b + cut],
            [a - cut, -b],
        ]
        .map(|[x, z]| Vec3::new(x, y, z))
    };
    let rings = [
        rim(0.004, 0.),
        rim(0.001, -0.0013),
        rim(0., -0.004),
        rim(0., -0.027),
        rim(0.003, -0.030),
    ];
    timber.face(&rings[0]);
    for pair in rings.windows(2) {
        for i in 0..8 {
            let j = (i + 1) % 8;
            timber.face(&[pair[0][i], pair[1][i], pair[1][j], pair[0][j]]);
        }
    }
    let mut underside = rings[4];
    underside.reverse();
    timber.face(&underside);
}

// The same opening lotus as the cake, with a line of lacquer down
// each petal. Keep the entire stroke outside the saucer and either grip.
fn inlay(gold: &mut Batch, hw: f32, hd: f32) {
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            let base = Vec3::new(x * (hw - 0.034), 0.00032, z * (hd - 0.034));
            let axis = Vec3::new(-x, 0., -z).normalize();
            for i in -2i32..=2 {
                let a = axis * (0.079 - i.unsigned_abs() as f32 * 0.014);
                let long = Quat::from_rotation_y(i as f32 * 0.389) * a;
                let width = Vec3::Y.cross(long) * 0.098;
                let p = base + long * 0.15;
                let q = base + long;
                let mid = base + long * 0.61;
                let neck = base + long * 0.33;
                let head = base + long * 0.81;
                let vein = width * 0.16;
                gold.face(&[p, neck - width * 0.55, mid - width, mid - vein]);
                gold.face(&[mid - vein, mid - width, head - width * 0.72, q]);
                gold.face(&[p, mid + vein, mid + width, neck + width * 0.55]);
                gold.face(&[q, head + width * 0.72, mid + width, mid + vein]);
            }
            let across = Vec3::Y.cross(axis);
            gold.face(&[
                base - axis * 0.004,
                base - across * 0.007,
                base + axis * 0.009,
                base + across * 0.007,
            ]);
        }
    }
}

// A darker oil print stays on the paper when a cake is lifted. Keep
// the centre perfectly flat at the serving height. Only the thin rim
// curls and the cut varies between rounds, all in the same linen batch.
fn wrapper(s: &mut Shop, i: u8) {
    let base = reserve::cup(i).translation - Vec3::Y * 0.024;
    let start = s.linen.points.len();
    s.linen_tint.resize(start, [1.; 4]);
    s.linen.turn(
        base,
        &[
            (0., 0.030),
            (0.00068, 0.032),
            (0.001, 0.032),
            (0.001, 0.027),
            (0.001, 0.012),
            (0.001, 0.),
        ],
        24,
    );
    let angle = f32::from(i) * 2.39996;
    for p in &mut s.linen.points[start..] {
        let d = Vec3::from_array(*p) - base;
        let r = d.xz().length();
        let a = d.z.atan2(d.x) + angle;
        let rim = ease(r, 0.025, 0.032);
        let wave = (a * 3.).sin() + 0.45 * (a * 7. - angle).cos();
        let high = ease(d.y, 0., 0.0007);
        let lift = 0.00017 * (1. + 0.65 * wave) * high;
        *p = (base + d + d.with_y(0.) * (0.027 * wave * rim) + Vec3::Y * lift * rim).to_array();
        let tint = Vec3::new(0.44, 0.27, 0.13).lerp(Vec3::new(1., 1., 1.04), ease(r, 0.006, 0.026));
        let tone = (0.65 + 0.35 * high) * (1. + rim * wave * 0.066);
        s.linen_tint.push((tint * tone).extend(1.).to_array());
    }
}

// The street runs immediately behind the shopkeeper's west screen. Let the
// head rail breathe, but back the middle with a painted silk leaf so the
// hand and the small pastry have a quiet field during the exchange.
// Both sides share the existing paper batch with the seals and wrappers.
fn west_screen(s: &mut Shop) {
    let side = shop::SIDE;
    let x = m(side.centre.0);
    let z = m(side.centre.1);
    let half = m(side.half.1);
    let at = |u: f32, v: f32| Vec3::new(x, v, z + u);
    s.frame.block(
        at(0., 0.39),
        Vec3::new(2. * m(side.half.0), 0.78, 2. * half),
    );
    let stiles = half - 0.037;
    for hand in [-1., 1.] {
        let line = stiles * hand;
        s.frame.block(at(line, 1.55), Vec3::new(0.088, 1.54, 0.074));
        s.gilt
            .block(at(line, 0.823), Vec3::new(0.095, 0.020, 0.065));
    }
    for y in [0.816, 1.973] {
        s.oak.block(at(0., y), Vec3::new(0.073, 0.072, 2. * stiles));
    }
    s.cinnabar
        .block(at(0., 2.365), Vec3::new(0.128, 0.089, 2. * half));
    // A narrow upper light. Alternate long and short returns at its
    // corners. No bar crosses either face at conversation height.
    for k in -2..=2 {
        let u = 0.226 * k as f32;
        s.oak.block(at(u, 2.165), Vec3::new(0.044, 0.313, 0.031));
        for hand in [-1., 1.] {
            let a = u + hand * 0.080;
            let y = if (k + 2) % 2 == 0 { 2.09 } else { 2.24 };
            s.oak
                .block(at(u + hand * 0.047, y), Vec3::new(0.032, 0.021, 0.071));
            s.oak.block(at(a, 2.165), Vec3::new(0.032, 0.172, 0.018));
        }
    }

    // Paint a near bank, two ridges and the light between them as
    // continuous strips. Leave the top third open and keep the nearest
    // bank low. Vary height and pigment independently along each line.
    let course = |u: f32| {
        let near = 0.976 + 0.044 * (3.9 * u + 0.37).cos() + 0.009 * (14.2 * u).sin();
        let far = 1.247 - 0.123 * (3.8 * u).sin()
            + 0.026 * (13.3 * u + 0.2).cos()
            + 0.011 * (30.9 * u - 0.37).sin();
        let high = 1.536
            + 0.115 * (5.4 * u - 1.37).cos()
            + 0.032 * (13.7 * u).sin()
            + 0.010 * (40.3 * u).cos();
        let shade = 0.91 + 0.08 * (5.1 * u).cos() + 0.018 * (57.7 * u + 0.1).sin();
        let wash = |height: f32, col: [f32; 3]| {
            (
                height,
                (Vec3::from_array(col) * shade).extend(1.).to_array(),
            )
        };
        [
            wash(0.844, [0.064, 0.155, 0.268]),
            wash(near, [0.10, 0.235, 0.395]),
            wash(near + 0.008, [0.54, 0.71, 1.13]),
            wash(1.074, [0.39, 0.61, 1.12]),
            wash(far, [0.12, 0.32, 0.55]),
            wash(far + 0.018, [0.56, 0.73, 1.16]),
            wash(high, [0.245, 0.49, 0.86]),
            wash(high + 0.031, [0.61, 0.782, 1.22]),
            wash(1.952, [0.413, 0.565, 0.96]),
        ]
    };
    s.linen_tint.resize(s.linen.points.len(), [1.; 4]);
    let span = half - 0.064;
    let mut u = -span;
    let mut left = course(u);
    for i in 1..=30 {
        let v = span * (2. * (i as f32 / 30.) - 1.);
        let right = course(v);
        for j in 0..left.len() - 1 {
            let patch = [
                (at(u, left[j].0), left[j].1),
                (at(u, left[j + 1].0), left[j + 1].1),
                (at(v, right[j + 1].0), right[j + 1].1),
                (at(v, right[j].0), right[j].1),
            ];
            for sign in [1., -1.] {
                let mut quad = patch.map(|(p, colour)| (p + Vec3::X * (0.006 * sign), colour));
                if sign < 0. {
                    quad.reverse();
                }
                s.linen.face(&quad.map(|(p, _)| p));
                s.linen_tint.extend(quad.map(|(_, colour)| colour));
            }
        }
        u = v;
        left = right;
    }
}

fn build() -> Shop {
    let mut s = Shop::default();
    sun_blind(&mut s);
    let x = m(shop::X);
    let z = m(shop::Z);
    let shelf = shop::SHELF;
    let back = m(shelf.centre.1);
    let width = m(shelf.half.0) * 2.;
    // A framed cupboard with a recessed tongue-and-groove back. Leave
    // the eastern opening to the lane clear for the walk home.
    for k in -7..=7 {
        let center = Vec3::new(x + k as f32 * 0.168, 1.28, back - 0.243);
        let timber = if k % 3 == 0 { &mut s.frame } else { &mut s.oak };
        timber.block(center, Vec3::new(0.165, 2.42, 0.043));
    }
    for sign in [-1., 1.] {
        let post = Vec3::new(x + sign * (m(shelf.half.0) - 0.087), 0., back + 0.19);
        s.frame.post(
            post,
            &[(0., 0.115), (0.112, 0.114), (0.14, 0.083), (2.59, 0.081)],
        );
        for y in [0.145, 2.30] {
            s.gilt.post(post, &[(y, 0.087), (y + 0.027, 0.087)]);
        }
        let wing = Vec3::new(x + sign * 1.171, 1.19, back - 0.03);
        s.cinnabar.block(wing, Vec3::new(0.048, 2.30, 0.473));
        for k in 0..3 {
            let q = Vec3::new(x + sign * (0.191 + k as f32 * 0.374), 0., back + 0.243);
            for j in 0..3 {
                let slot = q + Vec3::Y * (0.175 + j as f32 * 0.213);
                s.oak.block(slot, Vec3::new(0.363, 0.202, 0.117));
                s.frame
                    .block(slot + Vec3::Z * 0.060, Vec3::new(0.28, 0.122, 0.012));
                s.cinnabar
                    .block(slot + Vec3::Z * 0.068, Vec3::new(0.266, 0.105, 0.010));
                s.gilt
                    .block(slot + Vec3::Z * 0.081, Vec3::new(0.054, 0.021, 0.021));
            }
        }
    }
    // Leave the dark timber between tiers behind Zhang's eyes in
    // both seated-height views. The low tier stays within his reach.
    let tiers = [0.715, 1.145, 1.811];
    for h in [0.04, tiers[0], tiers[1], tiers[2], 2.202, 2.435] {
        s.frame.block(
            Vec3::new(x, h, back),
            Vec3::new(width, 0.045, m(shelf.half.1) * 2.),
        );
        s.gilt.block(
            Vec3::new(x, h, back + m(shelf.half.1)),
            Vec3::new(width - 0.018, 0.006, 0.004),
        );
    }
    // Porcelain storage, foot rings and stopper lids, with a few open
    // spaces rather than a single repeated row.
    for (row, tier) in tiers.into_iter().enumerate() {
        for k in -4i32..=4 {
            if matches!((row, k), (0, -3) | (1, 3) | (1, -1) | (1, 1) | (2, -2..=2)) {
                continue;
            }
            let at = Vec3::new(
                x + 0.243 * k as f32,
                0.0225 + tier,
                back + if k % 2 == 0 { 0.079 } else { 0.026 },
            );
            // A shallow tray at the end of the high shelf keeps the
            // two close views clear of a jar on Zhang's head.
            if row == 2 && k == -4 {
                s.oak.turn(
                    at,
                    &[
                        (0., 0.078),
                        (0.009, 0.078),
                        (0.028, 0.106),
                        (0.031, 0.102),
                        (0.012, 0.067),
                        (0.012, 0.),
                    ],
                    20,
                );
                s.gilt.turn(at, &[(0.026, 0.104), (0.030, 0.107)], 20);
                continue;
            }
            if (row + k.unsigned_abs() as usize) % 4 == 1 {
                let layers = if row == 2 {
                    1
                } else if k == 0 || k == -2 {
                    2
                } else {
                    3
                };
                for i in 0..layers {
                    let q = at + Vec3::Y * (0.074 * i as f32);
                    s.oak.turn(
                        q,
                        &[(0., 0.087), (0.065, 0.099), (0.074, 0.095), (0.074, 0.)],
                        20,
                    );
                    s.patina.turn(q, &[(0.048, 0.099), (0.061, 0.101)], 20);
                }
                continue;
            }
            let paint = if (k + row as i32) % 3 == 0 {
                &mut s.ink
            } else {
                &mut s.celadon
            };
            let h = 0.212 + 0.034 * ((row * 2 + k.unsigned_abs() as usize) % 4) as f32;
            paint.turn(
                at,
                &[
                    (0., 0.063),
                    (0.012, 0.068),
                    (0.030, 0.067),
                    (0.07, 0.091),
                    (h - 0.072, 0.101),
                    (h - 0.045, 0.089),
                    (h - 0.025, 0.053),
                    (h, 0.054),
                ],
                24,
            );
            s.cinnabar.turn(
                at,
                &[
                    (h - 0.027, 0.068),
                    (h - 0.018, 0.074),
                    (h + 0.008, 0.058),
                    (h + 0.009, 0.),
                ],
                16,
            );
            s.gilt
                .turn(at, &[(h - 0.018, 0.0745), (h - 0.013, 0.072)], 16);
            let slot = row as i32 * 9 + k;
            if slot.rem_euclid(3) != 2 {
                let angle = slot.rem_euclid(5) as f32 * 0.22 - 0.59;
                seal(&mut s, at, h, angle);
            } else {
                s.gilt.turn(at, &[(0.037, 0.072), (0.042, 0.0755)], 24);
            }
        }
    }
    west_screen(&mut s);
    // Deep eaves above the cupboard, well behind the working edge.
    s.frame.block(
        Vec3::new(x, 2.515, back + 0.305),
        Vec3::new(3.12, 0.11, 1.35),
    );
    for k in -6..=6 {
        let r = Vec3::new(x + k as f32 * 0.231, 2.416, back + 0.412);
        s.cinnabar.block(r, Vec3::new(0.073, 0.087, 1.32));
        s.gilt
            .block(r + Vec3::Z * 0.664, Vec3::new(0.062, 0.063, 0.010));
    }
    crate::joinery::tea_table(
        [&mut s.frame, &mut s.cinnabar, &mut s.gilt],
        point(shop::X, shop::TABLE_TOP, shop::Z),
        Vec2::new(m(shop::TABLE_HALF.0), m(shop::TABLE_HALF.1)),
    );
    // Work case supported on the flat centre of the lacquer table.
    let cx = m(shop::CASE_X);
    let cz = m(shop::CASE_Z);
    let top = m(shop::CASE_TOP);
    let h = m(shop::CASE_TOP - shop::TABLE_TOP);
    let w = m(shop::CASE_HALF.0) * 2.;
    let depth = m(shop::CASE_HALF.1) * 2.;
    let c = Vec3::new(cx, top - h * 0.5, cz);
    // Stop under the lacquer slab. Coplanar wood shimmered through it.
    s.frame.block(
        c - Vec3::Y * 0.015,
        Vec3::new(w - 0.018, h - 0.030, depth - 0.018),
    );
    // Twin narrow bands laid into the lacquer. Leave the slide free.
    for rim in [-1., 1.] {
        s.patina.block(
            Vec3::new(cx + rim * (w * 0.5 - 0.009), top, cz),
            Vec3::new(0.003, 0.001, depth - 0.014),
        );
        s.patina.block(
            Vec3::new(cx, top, cz + rim * (depth * 0.5 - 0.009)),
            Vec3::new(w - 0.022, 0.001, 0.003),
        );
    }
    let origin = Vec3::new(cx, top, cz);
    // A dark, shallow tray and nine oiled paper rounds, sitting on the
    // same lacquer that supports the gilded saucer.
    let middle = reserve::cup(4).translation.with_y(top);
    s.frame
        .block(middle + Vec3::Y * 0.0025, Vec3::new(0.232, 0.003, 0.254));
    for i in 0..reserve::CELLS {
        wrapper(&mut s, i);
    }
    s.lacquer
        .placed(origin, Quat::IDENTITY, |b| lid(b, w, depth));
    s.patina
        .placed(origin, Quat::IDENTITY, |b| inlay(b, w * 0.5, depth * 0.5));
    for y in [top - 0.026, top - h + 0.016] {
        s.gilt.block(
            Vec3::new(cx, y, cz),
            Vec3::new(w + 0.002, 0.005, depth + 0.002),
        );
    }
    for k in [-1., 1.] {
        let front = c + Vec3::new(k * 0.133, -0.007, depth * 0.5 - 0.008);
        s.cinnabar.block(front, Vec3::new(0.255, 0.098, 0.012));
        s.gilt
            .block(front + Vec3::Z * 0.012, Vec3::new(0.039, 0.012, 0.020));
    }
    // One warm lantern lights the left side of the counter.
    let glow = Vec3::new(m(shop::SIDE.centre.0), 1.94, z - 0.862);
    s.frame.block(
        glow + Vec3::new(0., 0.338, 0.),
        Vec3::new(0.017, 0.192, 0.016),
    );
    s.paper.turn(
        glow,
        &[
            (-0.228, 0.107),
            (-0.19, 0.147),
            (-0.09, 0.169),
            (0.09, 0.169),
            (0.19, 0.147),
            (0.228, 0.107),
        ],
        24,
    );
    for sign in [-1., 1.] {
        let y = 0.236 * sign;
        s.ink.turn(
            glow,
            &[(y - 0.018, 0.112), (y + 0.018, 0.112), (y + 0.018, 0.)],
            24,
        );
        s.patina
            .turn(glow, &[(y - 0.003, 0.114), (y + 0.003, 0.114)], 24);
    }
    for y in [-0.184, -0.092, 0., 0.092, 0.184] {
        let r = if !(-0.12..=0.12).contains(&y) {
            0.151
        } else {
            0.170
        };
        s.cinnabar.turn(glow, &[(y - 0.005, r), (y + 0.005, r)], 24);
    }
    s.linen_tint.resize(s.linen.points.len(), [1.; 4]);
    s
}

fn dish() -> [Batch; 2] {
    let mut glaze = Batch::default();
    let mut rim = Batch::default();
    let radius = m(shop::PLATE_HALF.0);
    let h = m(shop::PLATE_HEIGHT);
    glaze.turn(
        Vec3::ZERO,
        &[
            (0.004, 0.),
            (0.004, 0.035),
            (0., 0.036),
            (0., 0.042),
            (0.006, 0.044),
            (0.008, 0.050),
            (0.012, 0.067),
            (0.022, 0.084),
            (h - 0.003, radius),
            (h, radius - 0.002),
            (h, radius - 0.005),
            (0.026, 0.082),
            (0.022, 0.070),
            (0.021, 0.061),
            (0.021, 0.),
        ],
        56,
    );
    rim.turn(
        Vec3::ZERO,
        &[
            (h - 0.003, radius + 0.0004),
            (h + 0.0003, radius - 0.0015),
            (h + 0.0004, radius - 0.006),
        ],
        56,
    );
    rim.turn(Vec3::ZERO, &[(0.0212, 0.058), (0.0212, 0.057)], 56);
    [glaze, rim]
}

#[derive(Component, Clone, Copy)]
pub(crate) enum Serving {
    Plate,
    Reserve(u8),
    Pastry,
    Bitten,
    Crumb(u8),
}

fn enamel(col: [f32; 3], rough: f32, metal: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(col[0], col[1], col[2]),
        perceptual_roughness: rough,
        metallic: metal,
        clearcoat: if rough < 0.40 { 0.31 } else { 0. },
        clearcoat_perceptual_roughness: 0.26,
        ..default()
    }
}

// A wide specular source at each end of the stall. The screen catches
// daylight over the passage. Keep a little of the paper lamp at night.
// Both use the world's sun even with the player camera and HUD active.
#[derive(Component)]
pub(crate) struct Bounce {
    lamp: f32,
    gain: f32,
}

pub(crate) fn reflected_light(
    sun: Query<&DirectionalLight, With<crate::SunLight>>,
    mut lights: Query<(&Bounce, &mut PointLight)>,
    mut key: Query<(&Bounce, &mut SpotLight)>,
) {
    let Ok(sun) = sun.single() else {
        return;
    };
    let flux = |r: &Bounce| r.lamp + sun.illuminance.min(38000.) * r.gain;
    for (reflector, mut p) in &mut lights {
        let lumens = flux(reflector);
        if (p.intensity - lumens).abs() > 12. {
            p.intensity = lumens;
        }
    }
    for (reflector, mut p) in &mut key {
        let lumens = flux(reflector);
        if (p.intensity - lumens).abs() > 12. {
            p.intensity = lumens;
        }
    }
}

pub(crate) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    tex: &ProceduralTextures,
) {
    let s = build();
    let wood = |materials: &mut Assets<StandardMaterial>, c| {
        tex.oak_timber.to_material(materials, c, 0.91, 0.)
    };
    let oak = wood(materials, Color::srgb(0.69, 0.46, 0.31));
    let dark = wood(materials, Color::srgb(0.52, 0.337, 0.275));
    let plank = &tex.aged_wood;
    let lacquer = materials.add(StandardMaterial {
        base_color_texture: Some(plank.diffuse.clone()),
        metallic_roughness_texture: Some(plank.arm.clone()),
        occlusion_texture: Some(plank.arm.clone()),
        // The coating softens relief while leaving the grain visible.
        base_color: Color::linear_rgb(3.27, 0.86, 0.90),
        uv_transform: bevy::math::Affine2::from_scale_angle_translation(
            Vec2::new(0.51, 1.86),
            0.,
            Vec2::new(0.25, 0.54),
        ),
        perceptual_roughness: 0.79,
        clearcoat: 0.37,
        clearcoat_perceptual_roughness: 0.31,
        ..default()
    });
    let brass = tex
        .brass
        .to_material(materials, Color::srgb(0.83, 0.62, 0.27), 0.37, 0.69);
    let gold = materials.add(enamel([0.94, 0.70, 0.31], 0.27, 0.75));
    let jade = materials.add(enamel([0.36, 0.62, 0.54], 0.28, 0.02));
    let iron = materials.add(enamel([0.085, 0.16, 0.16], 0.34, 0.05));
    let red = materials.add(enamel([0.47, 0.102, 0.068], 0.35, 0.02));
    let celadon = materials.add(enamel([0.64, 0.82, 0.72], 0.21, 0.015));
    let cream = materials.add(enamel([0.88, 0.76, 0.49], 0.68, 0.));
    let paper = materials.add(StandardMaterial {
        emissive: LinearRgba::new(1.8, 0.73, 0.185, 1.),
        ..enamel([0.98, 0.65, 0.27], 0.81, 0.)
    });
    let pastry = [
        materials.add(enamel([0.986, 0.619, 0.248], 0.48, 0.)),
        materials.add(enamel([1., 0.911, 0.66], 0.54, 0.)),
        materials.add(enamel([0.59, 0.157, 0.092], 0.39, 0.)),
    ];
    let top = point(shop::X, shop::TABLE_TOP, shop::Z);
    commands
        .spawn((
            OverworldGroundSlab,
            Transform::default(),
            Visibility::Inherited,
        ))
        .with_children(|shopfront| {
            for (batch, material) in [
                (s.frame, dark),
                (s.oak, oak),
                (s.cinnabar, red),
                (s.lacquer, lacquer),
                (s.gilt, brass),
                (s.patina, gold.clone()),
                (
                    s.canopy,
                    tex.linen_fabric
                        .to_material(materials, Color::srgb_u8(38, 77, 81), 0.91, 0.),
                ),
                (s.celadon, jade),
                (s.ink, iron),
                (s.paper, paper),
            ] {
                shopfront.spawn((Mesh3d(meshes.add(batch.mesh())), MeshMaterial3d(material)));
            }
            let mut wraps = s.linen.mesh();
            wraps.insert_attribute(Mesh::ATTRIBUTE_COLOR, s.linen_tint);
            shopfront.spawn((Mesh3d(meshes.add(wraps)), MeshMaterial3d(cream)));
            shopfront.spawn((
                WorldAssetRoot(tex.glb_m39_diancha_tea.clone()),
                Transform::from_translation(top + Vec3::new(0.42, 0., -0.032))
                    .with_scale(Vec3::splat(1.02)),
            ));
            // Light through the street opening casts the contact shadow.
            // The weaker sky reflection is slightly cooler. Separate them
            // spatially so the hand, plate and pastry receive distinct light.
            // The lamp stays lit after sunset.
            let east = Vec3::new(1.108, 1.305, 0.137);
            let shade = Color::srgb(1., 0.923, 0.815);
            for (lamp, gain, offset, radius, color) in [
                (
                    4300.,
                    1.45,
                    Vec3::new(-0.882, 1.147, -1.096),
                    0.287,
                    Color::srgb(1., 0.865, 0.723),
                ),
                (
                    0.,
                    1.69,
                    Vec3::new(-0.57, 1.235, 1.158),
                    0.425,
                    Color::srgb(0.79, 0.89, 1.),
                ),
                // Light off the cream awning and lacquer, into the
                // customer's eyes. It falls with the light on the street.
                (
                    430.,
                    0.81,
                    Vec3::new(-0.275, 1.141, -0.145),
                    0.359,
                    Color::srgb(1., 0.958, 0.892),
                ),
            ] {
                shopfront.spawn((
                    Bounce { lamp, gain },
                    PointLight {
                        color,
                        intensity: lamp,
                        range: 3.51,
                        radius,
                        shadow_maps_enabled: false,
                        contact_shadows_enabled: false,
                        ..default()
                    },
                    Transform::from_translation(top + offset),
                ));
            }
            shopfront.spawn((
                Bounce {
                    lamp: 0.,
                    gain: 7.87,
                },
                SpotLight {
                    color: shade,
                    intensity: 0.,
                    range: 2.816,
                    radius: 0.244,
                    inner_angle: 0.632,
                    outer_angle: 0.876,
                    shadow_maps_enabled: false,
                    contact_shadows_enabled: false,
                    shadow_depth_bias: 0.00072,
                    shadow_normal_bias: 1.21,
                    shadow_map_near_z: 0.18,
                    ..default()
                },
                Transform::from_translation(top + east)
                    .looking_at(top + Vec3::new(-0.086, 0.527, -0.059), Vec3::Y),
            ));
            shopfront
                .spawn((Serving::Plate, Transform::default(), Visibility::Inherited))
                .with_children(|p| {
                    for (batch, material) in dish().into_iter().zip([celadon, gold]) {
                        p.spawn((Mesh3d(meshes.add(batch.mesh())), MeshMaterial3d(material)));
                    }
                });
            let whole = lotus();
            let half = bitten(&whole);
            let flake = meshes.add(flake().mesh());
            for i in 0..4 {
                shopfront.spawn((
                    Serving::Crumb(i),
                    Mesh3d(flake.clone()),
                    MeshMaterial3d(pastry[1].clone()),
                    Transform::default(),
                    Visibility::Hidden,
                ));
            }
            let models = [whole, half].map(|parts| parts.map(|p| meshes.add(baked(p))));
            let mut place = |kind, pose, index: usize| {
                shopfront
                    .spawn((kind, pose, Visibility::Hidden))
                    .with_children(|root| {
                        for (mesh, material) in models[index].iter().zip(&pastry) {
                            root.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone())));
                        }
                    });
            };
            place(Serving::Pastry, Transform::default(), 0);
            place(Serving::Bitten, Transform::default(), 1);
            for i in 0..reserve::CELLS {
                place(Serving::Reserve(i), reserve::cup(i), 0);
            }
        });
}

type MovingDish = (
    &'static Serving,
    &'static mut Transform,
    &'static mut Visibility,
);

pub(crate) fn show_serving(
    sim: Res<SimRes>,
    actors: Query<&super::performance::Performer>,
    mut transforms: ParamSet<(bevy::transform::helper::TransformHelper, Query<MovingDish>)>,
) {
    let s = &sim.0;
    if s.active_region != WorldRegionId::QingheTown {
        return;
    }
    // A cancelled refill returns to its source until the first plate
    // tick. Thereafter the dish comes back without moving the cake to
    // a different cup. The reducer alone owns availability and payment.
    let restoring = actors.iter().find_map(|p| p.setting_down(s.tick));
    let beat = restoring.unwrap_or_else(|| Beat::new(s.counter));
    let sold = s.counter.phase == Sale::Thanks;
    let taken = sold && s.counter.elapsed > 0;
    let display = reserve::visible(s)
        || (restoring.is_some()
            && beat.replate.is_some()
            && s.gastronomy.dish_stock[usize::from(jianghu_sim::sim::confection::PASTRY)] > 0);
    let lifted = if taken {
        let helper = transforms.p0();
        actors
            .iter()
            .find(|p| !p.seller)
            .and_then(|r| r.cake(&helper))
    } else {
        None
    };
    for (obj, mut tf, mut vis) in &mut transforms.p1() {
        match obj {
            Serving::Plate => {
                tf.translation = beat.plate;
            }
            Serving::Reserve(i) => {
                vis.set_if_neq(if reserve::waiting(s, beat.replate, *i) {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
            Serving::Pastry | Serving::Bitten => {
                let elapsed = s.counter.elapsed;
                let cut = sold && elapsed >= super::TASTE_TICK + 4;
                let active = display && cut == matches!(obj, Serving::Bitten);
                vis.set_if_neq(if active {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
                if active {
                    *tf = if let Some(r) = beat.replate {
                        r.portion
                    } else {
                        lifted.map_or_else(|| Transform::from_translation(beat.pastry()), |p| p.0)
                    };
                }
            }
            Serving::Crumb(i) => {
                let index = f32::from(*i);
                let age =
                    (f32::from(s.counter.elapsed) - f32::from(super::TASTE_TICK + 3) - index * 1.4)
                        / 60.;
                if let Some((_, mouth)) = lifted
                    && (0.0..0.29).contains(&age)
                {
                    let speed = Vec3::new(
                        -0.12 + index * 0.062,
                        0.126 - index * 0.040,
                        -0.105 - index * 0.018,
                    );
                    let drift = speed * age - Vec3::Y * (4.905 * age * age);
                    tf.translation =
                        mouth + Vec3::new(-0.012 + 0.005 * index, -0.003, -0.024) + drift;
                    tf.rotation =
                        Quat::from_euler(EulerRot::YXZ, index + age * 19., age * 23., index);
                    let size = 1. - ease(age, 0.18, 0.29);
                    tf.scale = Vec3::new(1.15, 0.93, 0.64) * size;
                    vis.set_if_neq(Visibility::Inherited);
                } else {
                    vis.set_if_neq(Visibility::Hidden);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    #[test]
    fn qinghe_blind_shades_the_two_faces_and_keeps_the_iso_view_open() {
        // The old centre ray cleared the folded screen by centimetres
        // while its timber rail cut across the plate. Trace the built
        // triangles (including the braces) and bound the whole sweep.
        let mut screen = Shop::default();
        sun_blind(&mut screen);
        let faces: Vec<_> = [
            &screen.frame,
            &screen.oak,
            &screen.gilt,
            &screen.cinnabar,
            &screen.ink,
            &screen.linen,
            &screen.canopy,
        ]
        .into_iter()
        .flat_map(Batch::facets)
        .collect();
        assert!(faces.len() > 1_700);
        let sun = Quat::from_rotation_y(0.46 * 0.65) * Vec3::new(42., 36. - 0.46 * 15., 26.);
        let shaded = |origin: Vec3| {
            faces.iter().any(|&[a, b, c]| {
                let e = b - a;
                let f = c - a;
                let h = sun.cross(f);
                let det = e.dot(h);
                if det.abs() < 1e-6 {
                    return false;
                }
                let q = origin - a;
                let u = q.dot(h) / det;
                let r = q.cross(e);
                let v = sun.dot(r) / det;
                u >= 0. && v >= 0. && u + v <= 1. && f.dot(r) / det > 0.
            })
        };
        for (height, z) in [(1600, shop::WORK_Z), (1673, shop::CUSTOMER.1)] {
            for x in [-342, -180, 0, 180, 342] {
                for y in [-178, 0, 112] {
                    assert!(shaded(point(shop::X + x, height + y, z)), "{x} {y} {z}");
                }
            }
        }
        // Orthographic projection is affine. If a triangle's projected
        // bounds miss this rectangle, every point inside it is clear from
        // case height to 1.95 m, for any amount of player zoom.
        let view = crate::CAMERA_OFFSET;
        for tri in faces {
            let p = tri.map(|v| v - view * ((v.y - m(shop::CASE_TOP)) / view.y));
            assert!(tri.iter().all(|v| v.y > 2.10));
            assert!(
                p.iter().all(|v| v.x > m(shop::X + 222))
                    || tri
                        .iter()
                        .all(|v| v.z - view.z * ((v.y - 1.95) / view.y) < m(shop::WORK_Z - 218)),
                "screen crosses handoff {tri:?} -> {p:?}"
            );
        }
    }

    #[test]
    fn qinghe_lacquer_stays_flat_and_ornament_clears_the_entire_slide() {
        let mut cap = Batch::default();
        let mut gold = Batch::default();
        let hw = m(shop::CASE_HALF.0);
        let hd = m(shop::CASE_HALF.1);
        lid(&mut cap, 2. * hw, 2. * hd);
        inlay(&mut gold, hw, hd);
        for &[x, y, z] in &cap.points {
            assert!(x.abs() <= hw && z.abs() <= hd && (-0.030..=0.).contains(&y));
        }
        assert!(cap.normals[..8].iter().all(|&n| n == Vec3::Y.to_array()));
        assert!(gold.normals.iter().all(|n| n[1] > 0.999));
        let slide = m(shop::PLATE_X - shop::CASE_X);
        for tri in gold.facets() {
            let side = (tri[0].x - slide).signum();
            for p in tri {
                assert!(
                    (p.x - slide) * side > m(shop::PLATE_HALF.0) + 0.013,
                    "{p:?}"
                );
                assert!(p.x.abs() < hw - 0.011 && p.z.abs() < hd - 0.011);
            }
        }
    }

    #[test]
    fn qinghe_painted_screen_covers_the_reach_and_stays_within_the_west_side() {
        let mut s = Shop::default();
        west_screen(&mut s);
        let side = shop::SIDE;
        let (x, z) = (m(side.centre.0), m(side.centre.1));
        let mut area = [0.; 2];
        for batch in [&s.frame, &s.gilt, &s.oak, &s.cinnabar, &s.linen] {
            for [a, b, c] in batch.facets() {
                for q in [a, b, c] {
                    assert!(
                        (q.x - x).abs() <= m(side.half.0) + 1e-5
                            && (q.z - z).abs() <= m(side.half.1) + 1e-5
                    );
                    assert!((-1e-5..=2.41).contains(&q.y));
                }
                if std::ptr::eq(batch, &s.linen) {
                    let normal = (b - a).cross(c - a);
                    assert!(normal.x.abs() > 0.00001 && normal.x * (a.x - x) > 0.);
                    area[usize::from(normal.x > 0.)] += normal.x.abs() * 0.5;
                }
            }
        }
        // Sample from the counter side. The top should still pass light.
        let covered = |y: f32, dz: f32| {
            let p = Vec2::new(y, z + dz);
            s.linen.facets().any(|tri| {
                let [a, b, c] = tri.map(|q| q.yz());
                [(a, b), (b, c), (c, a)]
                    .iter()
                    .all(|&(a, b)| (b - a).perp_dot(p - a) >= -1e-7)
            })
        };
        for j in -25..=25 {
            for y in [0.88, 1.06, 1.375, 1.52, 1.73, 1.91] {
                assert!(covered(y, j as f32 * 0.023));
            }
            assert!(!covered(2.14, j as f32 * 0.023));
        }
        let expected = (1.952 - 0.844) * 2. * (m(side.half.1) - 0.064);
        assert!(area.iter().all(|&v| (v - expected).abs() < 0.0001));
        assert_eq!(s.linen.points.len(), s.linen_tint.len());
    }

    #[test]
    fn qinghe_shop_fits_the_render_budget_and_porcelain_has_no_invalid_surfaces() {
        let s = build();
        assert_eq!(s.linen_tint.len(), s.linen.points.len());
        assert!(
            s.linen_tint
                .iter()
                .all(|c| c[3] == 1. && c.iter().all(|u| u.is_finite()))
        );
        let mut faces = 0;
        for b in [
            s.frame, s.oak, s.cinnabar, s.celadon, s.gilt, s.ink, s.linen, s.paper, s.patina,
            s.lacquer, s.canopy,
        ]
        .into_iter()
        .chain(dish())
        .chain(lotus())
        .chain(bitten(&lotus()))
        .chain([flake()])
        {
            assert!(b.normals.iter().flatten().all(|v| v.is_finite()));
            let mesh = b.mesh();
            let Some(VertexAttributeValues::Float32x4(t)) = mesh.attribute(Mesh::ATTRIBUTE_TANGENT)
            else {
                panic!("no tangents")
            };
            assert!(t.iter().flatten().all(|a| a.is_finite()));
            faces += mesh.indices().unwrap().len() / 3;
        }
        assert!(faces < 35_000, "shop has {faces} triangles");
    }
}
