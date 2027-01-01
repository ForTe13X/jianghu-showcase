//! City hawkers display wares in a lacquered two-storey rack. Water
//! carriers use the same pole with cedar pails and fitted splash lids.
use super::{Batch, CANE, CORD, RED, ROPES, TAU, strand};
use bevy::prelude::*;

const CEDAR: Vec3 = Vec3::new(0.27, 0.102, 0.033);
const BRASS: Vec3 = Vec3::new(0.72, 0.39, 0.085);
const IRON: Vec3 = Vec3::new(0.055, 0.046, 0.032);
const BLUE: Vec3 = Vec3::new(0.036, 0.135, 0.205);
const GLAZE: Vec3 = Vec3::new(0.22, 0.437, 0.356);

fn knot(b: &mut Batch) {
    let first = b.points.len();
    b.turn(
        Vec3::ZERO,
        &[
            (ROPES - 0.042, 0.011),
            (ROPES - 0.027, 0.013),
            (ROPES - 0.014, 0.008),
            (ROPES + 0.005, 0.011),
        ],
        10,
    );
    b.glaze(first, |_, _| RED);
}

fn vase(b: &mut Batch, base: Vec3, tint: Vec3, tall: bool) {
    let first = b.points.len();
    let h = if tall { 0.138 } else { 0.103 };
    let profile = [
        (0., 0.027),
        (0.008, 0.031),
        (0.016, 0.029),
        (0.043, 0.048),
        (0.066, 0.046),
        (0.078, 0.038),
        (h - 0.011, 0.018),
        (h - 0.006, 0.022),
        (h, 0.021),
        (h, 0.014),
        (h - 0.006, 0.011),
        (h - 0.012, 0.),
    ];
    b.turn(base, &profile, 14);
    b.glaze(first, |p, _| {
        let y = p.y - base.y;
        if y < 0.015 || y > h - 0.008 {
            tint * 0.56
        } else if y > 0.066 && y < 0.078 {
            CORD * 0.82
        } else {
            tint
        }
    });
}

fn roll(b: &mut Batch, base: Vec3, tint: Vec3, h: f32) {
    let first = b.points.len();
    b.turn(
        base,
        &[
            (0., 0.041),
            (0.052, 0.043),
            (0.053, 0.044),
            (0.062, 0.044),
            (0.063, 0.043),
            (h - 0.006, 0.043),
            (h, 0.039),
            (h, 0.013),
            (h - 0.009, 0.011),
            (h - 0.010, 0.),
        ],
        14,
    );
    b.glaze(first, |p, _| {
        let y = p.y - base.y;
        if (y - 0.0575).abs() < 0.006 {
            BRASS
        } else if y > h - 0.001 {
            tint * 1.37
        } else {
            tint
        }
    });
}

pub(super) fn rack(front: bool) -> Mesh {
    let mut b = Batch::default();
    let x = 0.154;
    let z = 0.115;
    for (level, y) in [-0.191, 0.025].into_iter().enumerate() {
        let at = Vec3::Y * y;
        let start = b.points.len();
        b.block(at, Vec3::new(0.340, 0.018, 0.261));
        for side in [-1., 1.] {
            b.block(
                at + Vec3::new(0., 0.028, side * 0.127),
                Vec3::new(0.348, 0.041, 0.012),
            );
            b.block(
                at + Vec3::new(side * 0.168, 0.028, 0.),
                Vec3::new(0.012, 0.041, 0.246),
            );
        }
        b.glaze(start, |p, n| {
            let k = (p.y - y) * 1000.;
            if k >= 47. && n.y > 0. {
                BRASS
            } else if k > 10. {
                if level == 0 { CEDAR } else { RED }
            } else {
                CEDAR * 0.56
            }
        });
        for (col, off) in [-0.100, 0., 0.100].into_iter().enumerate() {
            let base = at + Vec3::new(off, 0.008, if col == 1 { 0.039 } else { -0.041 });
            if front == (level == 1) {
                vase(&mut b, base, [GLAZE, CORD, GLAZE * 0.72][col], col == 1);
            } else {
                roll(
                    &mut b,
                    base,
                    [BLUE, RED, CORD][col],
                    [0.158, 0.127, 0.145][col],
                );
            }
        }
    }
    let first = b.points.len();
    for sx in [-x, x] {
        for sz in [-z, z] {
            let p = Vec3::new(sx, 0., sz);
            b.turn(
                p,
                &[
                    (-0.217, 0.012),
                    (-0.202, 0.012),
                    (-0.187, 0.010),
                    (0.053, 0.010),
                    (0.058, 0.014),
                    (0.070, 0.014),
                    (0.074, 0.),
                ],
                8,
            );
        }
    }
    b.glaze(first, |p, _| {
        if p.y > 0.054 || p.y < -0.201 {
            BRASS
        } else {
            CEDAR
        }
    });
    let first = b.points.len();
    for sx in [-x, x] {
        for sz in [-z, z] {
            strand(&mut b, Vec3::new(sx, 0.065, sz), Vec3::Y * ROPES, 0.0055);
        }
    }
    b.glaze(first, |_, _| CORD);
    knot(&mut b);
    b.mesh()
}

pub(super) fn bucket() -> Mesh {
    let mut b = Batch::default();
    const STAVES: usize = 18;
    b.turn(
        Vec3::ZERO,
        &[
            (-0.194, 0.),
            (-0.194, 0.128),
            (-0.175, 0.132),
            (0.116, 0.158),
            (0.126, 0.158),
            (0.126, 0.145),
            (0.103, 0.145),
            (0.103, 0.),
        ],
        STAVES,
    );
    b.glaze(0, |p, _| {
        let a = p.z.atan2(p.x);
        let seam = (a * (STAVES as f32)).cos();
        let grain = (a * 83. + 2.3 * (a * 18. + 3. * p.y).cos()).sin();
        if p.y > 0.124 {
            CANE
        } else {
            CEDAR * (0.95 + 0.08 * grain - 0.18 * seam)
        }
    });
    let start = b.points.len();
    for y in [-0.15, 0.051, 0.089] {
        let r = 0.132 + (y + 0.175) * 0.026 / 0.291;
        b.turn(
            Vec3::ZERO,
            &[
                (y - 0.009, r - 0.002),
                (y - 0.008, r + 0.003),
                (y + 0.008, r + 0.004),
                (y + 0.009, r),
            ],
            STAVES,
        );
    }
    for side in [-1., 1.] {
        let base = Vec3::new(0.159 * side, 0.09, 0.);
        strand(
            &mut b,
            base - Vec3::X * 0.009,
            base + Vec3::X * 0.009,
            0.018,
        );
        strand(&mut b, base, base + Vec3::Y * 0.064, 0.009);
    }
    b.glaze(start, |_, _| IRON);
    let start = b.points.len();
    for side in [-1., 1.] {
        let base = Vec3::new(0.159 * side, 0.146, 0.);
        strand(&mut b, base, Vec3::Y * ROPES, 0.008);
    }
    b.glaze(start, |_, _| CORD);
    knot(&mut b);
    b.mesh()
}

pub(super) fn lid() -> Mesh {
    let mut b = Batch::default();
    b.turn(
        Vec3::ZERO,
        &[
            (0.103, 0.),
            (0.103, 0.139),
            (0.112, 0.142),
            (0.119, 0.138),
            (0.119, 0.),
        ],
        18,
    );
    for x in [-0.060, 0.060] {
        b.block(Vec3::new(x, 0.125, 0.), Vec3::new(0.018, 0.013, 0.224));
    }
    b.glaze(0, |p, _| {
        if p.y > 0.12 {
            CEDAR
        } else {
            CANE * (0.89 + 0.09 * (p.x * 513.).cos())
        }
    });
    let first = b.points.len();
    for i in 0..9 {
        let at = |i: usize| {
            let a = TAU * i as f32 / 18.;
            Vec3::new(0.060 * a.cos(), 0.126 + 0.043 * a.sin(), 0.)
        };
        strand(&mut b, at(i), at(i + 1), 0.006);
    }
    b.glaze(first, |_, _| CORD);
    b.mesh()
}
