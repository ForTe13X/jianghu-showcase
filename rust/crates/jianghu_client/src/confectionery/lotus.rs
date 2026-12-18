//! Lotus pastry with material-separated layers and a first bite.
//! Build both silhouettes at stall setup. The pads stay on the same
//! lip of pastry as the mouth breaks off the far side.
use crate::joinery::Batch;
use bevy::prelude::*;

/// Toast the exposed tips, keep the fold in shade and pick out the cut
/// face with a lighter crumb. Object coordinates survive the bite and the
/// turn of the hand. All the cups can still instance the same three meshes.
pub(super) fn baked(b: Batch) -> Mesh {
    let colors: Vec<_> = b
        .points
        .iter()
        .zip(&b.normals)
        .map(|(&p, &n)| {
            let p = Vec3::from_array(p) * 1000.;
            let n = Vec3::from_array(n);
            let h = super::ease(p.y, -18., 12.);
            let seed = p.y > 20.4 && p.xz().length_squared() < 42.;
            let score =
                (p.x * 0.73 + p.z * 0.41 + p.y * 1.22).sin() * (p.y * 0.91 - p.x * 0.44).cos();
            let ember = (p.z * 0.21 + p.x * 0.41 - p.y * 0.096).sin();
            let edge = super::ease(p.xz().length() + 0.84 * p.y, 23., 36.);
            let toast = (0.14 + 0.47 * edge + 0.22 * score + 0.21 * ember).clamp(0., 1.);
            let q = if seed {
                Vec3::new(1., 0.96, 0.82)
            } else {
                let shadow = 0.67 + 0.29 * h + 0.09 * n.y;
                let base = Vec3::new(1., 0.98, 0.84).lerp(Vec3::new(0.66, 0.31, 0.11), toast);
                base * shadow
            };
            q.extend(1.).to_array()
        })
        .collect();
    let mut mesh = b.mesh();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh
}

pub(super) fn lotus() -> [Batch; 3] {
    let mut crust = Batch::default();
    let mut edge = Batch::default();
    let mut heart = Batch::default();
    // Concave layers surround a low bean centre. On a full ball the
    // crests disappeared into the core. Each lip has its own thickness.
    crust.turn(
        Vec3::ZERO,
        &[
            (-0.023, 0.),
            (-0.023, 0.011),
            (-0.019, 0.018),
            (-0.014, 0.021),
            (-0.010, 0.022),
            (-0.003, 0.020),
            (0.006, 0.015),
            (0.009, 0.),
        ],
        48,
    );
    heart.turn(
        Vec3::ZERO,
        &[
            (0.003, 0.),
            (0.005, 0.013),
            (0.012, 0.0125),
            (0.017, 0.009),
            (0.020, 0.006),
            (0.021, 0.),
        ],
        28,
    );
    for layer in 0..4 {
        let h = layer as f32;
        let count = 10 - layer;
        for i in 0..count {
            let angle = (i as f32 + 0.40 * h) * std::f32::consts::TAU / count as f32 + 0.24;
            let reach = 0.029 - 0.0046 * h;
            let petal = |u: f32, v: f32, inner: bool| {
                let curl = 0.18 * (u * u) + 0.124 * h;
                let t = angle
                    + (u * (1.12 - 0.30 * v.powi(3)) + v * 0.10) * std::f32::consts::PI
                        / count as f32;
                let radius = reach
                    - (1. - v).powi(2) * (0.010 - 0.0019 * h)
                    - 0.002 * u * u
                    - 0.0013 * v.powi(3) * curl
                    - if inner { 0.0025 - 0.0013 * v } else { 0. };
                let y = -0.016 + 0.006 * h + v * (0.022 - 0.001 * h + 0.0035 * (1. - h / 3.))
                    - 0.0043 * u * u * v
                    + if inner { 0.0013 } else { 0. };
                let radius = radius - 22. * y.max(0.).powi(2) * (1. - h / 3.);
                let (s, c) = t.sin_cos();
                Vec3::new(radius * c, y, radius * s)
            };
            for j in 0..6 {
                let a = j as f32 / 3. - 1.;
                let b = a + 1. / 3.;
                for k in 0..5 {
                    let v = k as f32 / 5.;
                    let w = v + 1. / 5.;
                    crust.face(&[
                        petal(a, v, false),
                        petal(a, w, false),
                        petal(b, w, false),
                        petal(b, v, false),
                    ]);
                    edge.face(&[
                        petal(a, v, true),
                        petal(b, v, true),
                        petal(b, w, true),
                        petal(a, w, true),
                    ]);
                    if k == 4 {
                        edge.face(&[
                            petal(a, w, false),
                            petal(a, w, true),
                            petal(b, w, true),
                            petal(b, w, false),
                        ]);
                    }
                    if j == 0 {
                        crust.face(&[
                            petal(a, v, false),
                            petal(a, v, true),
                            petal(a, w, true),
                            petal(a, w, false),
                        ]);
                    }
                    if j == 5 {
                        crust.face(&[
                            petal(b, v, false),
                            petal(b, w, false),
                            petal(b, w, true),
                            petal(b, v, true),
                        ]);
                    }
                }
            }
        }
    }
    // Toasted seeds inside the curled centre.
    for i in 0..8 {
        let a = i as f32 * 2.39996;
        let r = 0.00062 * i as f32;
        edge.turn(
            Vec3::new(r * a.cos(), 0.0205, r * a.sin()),
            &[(0., 0.001), (0.0012, 0.0007), (0.0015, 0.)],
            6,
        );
    }
    [crust, edge, heart]
}

// From the measured orientation at the mouth in pastry coordinates.
// The cut runs between the line of contact and the outer flake.
const OUT: Vec3 = Vec3::new(0.8, 0., -0.6);
const CUT: f32 = 0.0093;

fn section(original: &Batch) -> Batch {
    let mut part = Batch::default();
    for tri in original.facets() {
        let mut poly = [Vec3::ZERO; 4];
        let mut len = 0;
        for j in 0..3 {
            let a = tri[j];
            let b = tri[(j + 1) % 3];
            let da = OUT.dot(a) - CUT;
            let db = OUT.dot(b) - CUT;
            if da <= 0. {
                poly[len] = a;
                len += 1;
            }
            if da * db < 0. {
                poly[len] = a.lerp(b, da / (da - db));
                len += 1;
            }
        }
        for i in 2..len {
            let face = [poly[0], poly[i - 1], poly[i]];
            if (face[1] - face[0])
                .cross(face[2] - face[0])
                .length_squared()
                > 1e-21
            {
                part.face(&face);
            }
        }
    }
    part
}

pub(super) fn bitten(layers: &[Batch; 3]) -> [Batch; 3] {
    let mut cut = layers.each_ref().map(section);
    // Fresh crumb enclosing bean paste. A curved break recessed
    // between the torn flakes preserves the thickness of each layer.
    let side = OUT.cross(Vec3::Y);
    for j in 0..12 {
        let face = |k: usize, h: f32, w: f32| {
            let s = k as f32 / 6. - 1.;
            let ripple = (k as f32 * 3.71 + h * 370.).sin();
            OUT * (CUT - 0.00042 * (1. + ripple)) + Vec3::Y * h + side * s * w
        };
        let rim = [
            (-0.023, 0.0059),
            (-0.019, 0.0154),
            (-0.012, 0.0196),
            (-0.002, 0.0176),
            (0.006, 0.0118),
            (0.012, 0.0083),
            (0.016, 0.0022),
        ];
        for (i, pair) in rim.windows(2).enumerate() {
            let [(h, w), (y, b)] = pair else {
                unreachable!()
            };
            let layer = if i > 1 && (2..10).contains(&j) { 2 } else { 1 };
            cut[layer].face(&[
                face(j, *h, *w),
                face(j, *y, *b),
                face(j + 1, *y, *b),
                face(j + 1, *h, *w),
            ]);
        }
    }
    cut
}

// A few baked slivers. They separate in flight under gravity and
// vanish below the hand. All share one mesh and material.
pub(super) fn flake() -> Batch {
    let mut b = Batch::default();
    b.turn(
        Vec3::ZERO,
        &[
            (-0.0007, 0.),
            (-0.0002, 0.0019),
            (0.0006, 0.0008),
            (0.0008, 0.),
        ],
        5,
    );
    b
}
