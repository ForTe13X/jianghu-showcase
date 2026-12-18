//! A stretched cover on hooped timber ribs. The hanging edge shares
//! vertices with the cloth instead of approximating it with a rail.
use super::*;

const HOOPS: [f32; 7] = [-1.59, -1.41, -0.62, 0., 0.62, 1.41, 1.59];
const PANELS: usize = 24;
const SLICES: usize = 5;
const END: usize = (HOOPS.len() - 1) * SLICES;
const SEAM: f32 = 0.012;

fn sample(i: usize, j: usize) -> Vec3 {
    let u = 2. * i as f32 / PANELS as f32 - 1.;
    let k = (j / SLICES).min(HOOPS.len() - 2);
    let a = HOOPS[k];
    let span = HOOPS[k + 1] - a;
    let t = (j - k * SLICES) as f32 / SLICES as f32;
    let z = a + t * span;
    let sag = 4. * t * (1. - t) * span * span;
    let arch = 2.821 + 0.385 * (1. - u * u) + 0.019 * z * z;
    Vec3::new(0.984 * u, arch - sag * (0.035 + 0.012 * u * u), z)
}

fn normal(i: usize, j: usize) -> Vec3 {
    let u = sample((i + 1).min(PANELS), j) - sample(i.saturating_sub(1), j);
    let v = sample(i, (j + 1).min(END)) - sample(i, j.saturating_sub(1));
    v.cross(u).normalize()
}

fn hem(i: usize, j: usize) -> [Vec3; 4] {
    let p = sample(i, j);
    let t = (j % SLICES) as f32 / SLICES as f32;
    // Turn up the lower edge over the gangway. Keep the lining,
    // including the dip between the two ribs, above the opening.
    let rise = (1. - (p.z.abs() - 0.54) / 0.47).clamp(0., 1.);
    let fall = Vec3::Y * (0.109 + 0.011 * 4. * t * (1. - t) - rise * 0.036);
    let q = p - fall;
    [p, q, q - Vec3::Y * 0.014, q - Vec3::Y * 0.027]
}

// The lining turns in at the hanging sides. Both the end binding
// and the hem use exactly the same positions at their shared seams.
fn fold(i: usize) -> Vec3 {
    let side = match i {
        0 => -1.,
        PANELS => 1.,
        _ => 0.,
    };
    Vec3::new(side, 1., 0.) * SEAM
}

fn valance(s: &mut Skiff, i: usize) {
    let out = if i == 0 { Vec3::NEG_X } else { Vec3::X };
    let lining = fold(i);
    for j in 0..END {
        let a = hem(i, j);
        let b = hem(i, j + 1);
        for k in 0..3 {
            let face = [a[k], a[k + 1], b[k + 1], b[k]];
            let mat = if k == 1 { &mut s.trim } else { &mut s.awning };
            quad(mat, face, out);
            quad(mat, face.map(|p| p - lining), -out);
        }
        quad(
            &mut s.awning,
            [a[3], b[3], b[3] - lining, a[3] - lining],
            Vec3::NEG_Y,
        );
    }
    for j in [0, END] {
        let p = hem(i, j);
        for k in 0..3 {
            let layer = if k == 1 { &mut s.trim } else { &mut s.awning };
            quad(
                layer,
                [p[k], p[k + 1], p[k + 1] - lining, p[k] - lining],
                Vec3::Z * p[0].z,
            );
        }
    }
}

fn cloth(s: &mut Skiff) {
    for i in 0..PANELS {
        for j in 0..END {
            let idx = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)];
            // Share the differential across folds, keeping hard
            // normals at the binding. Give the lining its own faces.
            for underside in [false, true] {
                let mut ring = idx;
                if underside {
                    ring.reverse();
                }
                let sign = if underside { -1. } else { 1. };
                let b = &mut s.awning;
                let first = b.normals.len();
                b.face(
                    &ring.map(|(x, z)| sample(x, z) - if underside { fold(x) } else { Vec3::ZERO }),
                );
                b.normals[first..]
                    .copy_from_slice(&ring.map(|(x, z)| (sign * normal(x, z)).to_array()));
            }
        }
        for j in [0, END] {
            let (a, b) = (sample(i, j), sample(i + 1, j));
            quad(
                &mut s.trim,
                [a, b, b - fold(i + 1), a - fold(i)],
                Vec3::Z * a.z,
            );
        }
    }
    for i in [0, PANELS] {
        valance(s, i)
    }
}

// Sweep a continuous strip along a hoop. Shared vertical stations
// keep the crown tight without exposed mitres between adjacent rails.
fn sweep(layer: &mut Batch, profile: impl Fn(usize) -> Vec3, width: f32, top: f32, bottom: f32) {
    let ring = |i| {
        let p = profile(i);
        let edge = Vec3::Z * (0.5 * width);
        let a = p + Vec3::Y * top;
        let b = p + Vec3::Y * bottom;
        [a - edge, a + edge, b + edge, b - edge]
    };
    let mut a = ring(0);
    quad(layer, a, Vec3::NEG_X);
    for i in 1..=PANELS {
        let b = ring(i);
        for (k, out) in [Vec3::Y, Vec3::Z, Vec3::NEG_Y, Vec3::NEG_Z]
            .into_iter()
            .enumerate()
        {
            let l = (k + 1) % 4;
            quad(layer, [a[k], a[l], b[l], b[k]], out);
        }
        a = b;
    }
    quad(layer, a, Vec3::X);
}

// A raised tie crosses the open ends of the covered deck. It bears on
// the stringers at the old height, then rises between them. The inlay
// follows the same profile and continues around both exposed ends.
fn tie(i: usize, sign: f32) -> Vec3 {
    let u = 2. * i as f32 / PANELS as f32 - 1.;
    let a = (1. - (u / 0.801).powi(2)).max(0.);
    Vec3::new(0.901 * u, 2.835 + 0.163 * a * a, sign * 1.35)
}

pub(super) fn crosshead(s: &mut Skiff, sign: f32) {
    let profile = |i| tie(i, sign);
    sweep(&mut s.header, profile, 0.090, 0.046, -0.050);
    let bead = |i| {
        let p = profile(i);
        if i == 0 || i == PANELS {
            p + Vec3::X * 0.004 * p.x.signum()
        } else {
            p
        }
    };
    sweep(&mut s.trim, bead, 0.098, -0.021, -0.035);
}

// Never cap a timber rib on the plane of the silk valance. Recess it
// inside the lining. The binding outside wraps over the same seam with
// a shallow return just proud of it. Match the rise of the edge panel.
fn edge(i: usize, j: usize, offset: f32) -> Vec3 {
    let p = sample(i, j * SLICES);
    if i != 0 && i != PANELS {
        return p;
    }
    let next = sample(if i == 0 { 1 } else { PANELS - 1 }, j * SLICES);
    p + (p - next) * (offset / (p.x - next.x).abs())
}

fn bearing(j: usize, sign: f32) -> [Vec3; 4] {
    // The seat bridges the gap from the 1.55 m stringer to the
    // projecting end hoops. Cut the top face to the adjacent rib,
    // including its rise toward the ends of the boat.
    let z = HOOPS[j].clamp(-1.527, 1.527);
    let corner = |i, dz| {
        let a = sample(i, j * SLICES);
        Vec3::new(sign * a.x, a.y - 0.051, z + dz)
    };
    [
        corner(21, -0.058),
        corner(22, -0.058),
        corner(22, 0.058),
        corner(21, 0.058),
    ]
}

pub(super) fn cover(s: &mut Skiff) {
    cloth(s);
    for (j, z) in HOOPS.into_iter().enumerate() {
        let binding = if z.abs() > 1.4 {
            &mut s.trim
        } else {
            &mut s.awning
        };
        sweep(binding, |i| edge(i, j, 0.008), 0.033, 0.014, -0.028);
        sweep(&mut s.header, |i| edge(i, j, -0.020), 0.046, -0.024, -0.080);
        for sign in [-1., 1.] {
            let top = bearing(j, sign);
            let bottom = top.map(|p| p.with_y(2.818));
            quad(&mut s.header, top, Vec3::Y);
            quad(&mut s.header, bottom, Vec3::NEG_Y);
            for (i, out) in [Vec3::NEG_Z, Vec3::X * sign, Vec3::Z, Vec3::NEG_X * sign]
                .into_iter()
                .enumerate()
            {
                let k = (i + 1) % 4;
                quad(&mut s.header, [top[i], top[k], bottom[k], bottom[i]], out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linan_valance_has_no_coplanar_rib_end_caps() {
        let mut s = Skiff::default();
        cover(&mut s);
        // Side faces of the hem belong here. No timber end cap should.
        for [a, b, c] in s.header.facets() {
            assert!(![a, b, c].iter().all(|p| (p.x.abs() - 0.984).abs() < 0.001));
        }
        for j in 0..HOOPS.len() {
            for i in [0, PANELS] {
                let shell = sample(i, j * SLICES);
                let inner = shell - fold(i);
                let outer = edge(i, j, 0.008);
                assert!(outer.x.abs() > shell.x.abs() + 0.006);
                assert!(edge(i, j, -0.020).x.abs() < inner.x.abs() - 0.006);
            }
        }
    }

    #[test]
    fn linan_cross_ties_rest_on_both_stringers_and_clear_the_lining() {
        let mut s = Skiff::default();
        for sign in [-1., 1.] {
            crosshead(&mut s, sign);
            // The centre line lies on the 785 mm stringer. Its cap is
            // at 2.8575 m. Check either side of the bearing.
            for i in [1, 2, PANELS - 2, PANELS - 1] {
                let p = tie(i, sign);
                assert!((p.x.abs() - 0.785).abs() < 0.055);
                assert!(p.y - 0.050 < 2.8575 && p.y + 0.046 > 2.8575);
            }
            for i in 0..=PANELS {
                let p = tie(i, sign);
                // Compare against a conservative lower bound on the
                // surface between the second hoop and its neighbour.
                let u = p.x / 0.984;
                let min_lining =
                    2.821 + 0.385 * (1. - u * u) + 0.019 * 1.30 * 1.30 - 0.014 - SEAM - 0.002;
                assert!(p.y + 0.046 < min_lining, "{p:?} lining {min_lining}");
            }
            assert!(tie(PANELS / 2, sign).y - 0.050 > 2.94);
        }
        assert!(
            s.header
                .normals
                .iter()
                .chain(&s.trim.normals)
                .flatten()
                .all(|v| v.is_finite())
        );
    }

    #[test]
    fn linan_hoop_feet_engage_the_stringers_without_breaking_the_cover() {
        let mut s = Skiff::default();
        cover(&mut s);
        for (j, z) in HOOPS.into_iter().enumerate() {
            for sign in [-1., 1.] {
                let corners = bearing(j, sign);
                let lo = corners[0].z;
                let hi = corners[2].z;
                assert!(hi.min(z + 0.023) - lo.max(z - 0.023) > 0.017);
                assert!(hi.min(1.55) - lo.max(-1.55) > 0.078);
                for p in corners {
                    assert!((p.x.abs() - 0.785).abs() < 0.055);
                    let i = if p.x.abs() < 0.78 { 21 } else { 22 };
                    let underside = sample(i, j * SLICES).y - SEAM;
                    assert!(p.y > 2.858 && p.y < underside - 0.027 && p.y > underside - 0.068);
                    assert!(s.header.points.contains(&p.to_array()));
                }
            }
        }
        assert!(s.header.normals.iter().flatten().all(|v| v.is_finite()));
    }

    #[test]
    fn linan_cloth_binding_and_hem_are_one_closed_shell() {
        let mut s = Skiff::default();
        cloth(&mut s);
        let point = |v: Vec3| v.to_array().map(f32::to_bits);
        let mut pairs = std::collections::BTreeMap::new();
        for tri in s.awning.facets().chain(s.trim.facets()) {
            let [a, b, c] = tri;
            let n = (b - a).cross(c - a);
            assert!(n.is_finite() && n.length_squared() > 1e-12);
            for (x, y) in [(a, b), (b, c), (c, a)] {
                let (a, b) = (point(x), point(y));
                let key = (a.min(b), a.max(b));
                pairs.entry(key).or_insert([0u8; 2])[usize::from(a > b)] += 1;
            }
        }
        assert!(pairs.len() > 4000);
        for ((x, y), n) in pairs {
            assert_eq!(
                n,
                [1, 1],
                "unmatched edge {:?} to {:?}",
                x.map(f32::from_bits),
                y.map(f32::from_bits)
            );
        }
    }
}
