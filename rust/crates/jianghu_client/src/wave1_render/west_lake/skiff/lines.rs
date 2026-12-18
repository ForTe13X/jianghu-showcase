//! The floor, ends, strakes and wash share a section. Coordinates
//! are relative to the keel, with the bow towards negative Z.
use super::*;

const COURSES: usize = 7;
type Section = [Vec3; COURSES];

fn section(z: f32, width: f32, side: f32) -> Section {
    // A little rocker and a fine entry. Keep a positive draught
    // right up to both posts under the maximum roll of either hull.
    let t = z / 2.64;
    let end = t.powi(4);
    let rise = end * if z < 0. { 0.142 } else { 0.093 };
    let height = m(lake::SKIFF_FLOOR);
    let form = [
        (0., 0.49),
        (0.118, 0.713),
        (0.232, 0.855),
        (0.376, 0.948),
        (0.472, 0.981),
        (0.535, 0.994),
        (height, 1.),
    ];
    form.map(|(y, beam)| {
        let low = 1. - y / height;
        let x = width * (beam - 0.169 * end * low);
        Vec3::new(side * x, y + low * rise, z)
    })
}

pub(super) fn plank(s: &mut Skiff, spans: [(f32, f32); 2]) {
    let sides = [-1., 1.].map(|sign| spans.map(|(z, w)| section(z, w, sign)));
    let [[a, b], [c, d]] = sides;
    quad(&mut s.hull, [a[0], b[0], d[0], c[0]], Vec3::NEG_Y);
    for [near, far] in sides {
        let out = Vec3::X * near[0].x.signum();
        for i in 1..COURSES {
            let stain = [0.55, 0.68, 0.83, 0.93, 0.78, 0.72][i - 1];
            let first = s.hull.points.len();
            s.hull.timber(Vec3::Z, i + 16, stain, |wood| {
                quad(wood, [near[i - 1], far[i - 1], far[i], near[i]], out);
            });
            // A tide mark belongs to the timber. The actual water
            // contact and the wake still move with the rolled section.
            let tide = m(lake::WATER_Y - lake::SKIFF_KEEL);
            s.hull.glaze(first, |p, _| {
                let high = ((p.y - tide + 0.036) / 0.14).clamp(0., 1.);
                Vec3::new(0.24, 0.34, 0.35).lerp(Vec3::ONE, high)
            });
        }
        // Slim raised rubbing strake below the painted sheer.
        rail(&mut s.gunwale, near[4], far[4], 0.026, 0.033);
    }
}

pub(super) fn close(s: &mut Skiff, z: f32, w: f32, h: f32) {
    let [l, r] = [-1., 1.].map(|sign| section(z, w, sign));
    let normal = Vec3::Z * z.signum();
    for i in 1..COURSES {
        quad(&mut s.hull, [l[i - 1], r[i - 1], r[i], l[i]], normal);
    }
    quad(
        &mut s.gunwale,
        [
            l[COURSES - 1],
            r[COURSES - 1],
            Vec3::new(w, h, z),
            Vec3::new(-w, h, z),
        ],
        normal,
    );
}

// Intersect the rolled sections with the water plane. Work in
// metres about the deck centre to minimise roundoff at lake scale.
// The shader looks these up only inside the two small wake regions.
pub(super) fn waterline(rows: &mut [Vec4], tf: &Transform) {
    debug_assert_eq!(rows.len(), lake::HULL.len());
    let deck = Vec3::Y * m(lake::SKIFF_FLOOR);
    let level = m(lake::WATER_Y) - tf.transform_point(deck).y;
    let bow = tf.forward().xz().normalize_or(Vec2::NEG_Y);
    let side = bow.perp();
    for (out, &(z, w, _)) in rows.iter_mut().zip(&lake::HULL) {
        let at = |sign| {
            let points = section(m(z), m(w), sign).map(|v| tf.rotation * (v - deck));
            let mut p = points[0];
            for q in points.into_iter().skip(1) {
                if q.y >= level {
                    let t = ((level - p.y) / (q.y - p.y).max(0.00001)).clamp(0., 1.);
                    let xy = p.lerp(q, t).xz();
                    return Vec2::new(xy.dot(side), -xy.dot(bow));
                }
                p = q;
            }
            Vec2::new(p.xz().dot(side), -p.xz().dot(bow))
        };
        let [l, r] = [-1., 1.].map(at);
        *out = Vec4::new(l.x, l.y, r.x, r.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linan_wake_meets_the_finished_strakes_port_and_starboard() {
        let mut s = Skiff::default();
        super::super::hull(&mut s, true);
        let deck = Vec3::Y * m(lake::SKIFF_FLOOR);
        for (yaw, roll) in [(0., 0.), (0.93, -0.042), (2.13, 0.042)] {
            let mut tf =
                Transform::from_xyz(m(lake::PIER_X), m(lake::SKIFF_KEEL), m(lake::BERTH_Z));
            tf.rotate_y(yaw);
            tf.rotate_local_z(roll);
            tf.translation += deck - tf.rotation * deck;
            let mut rows = [Vec4::ZERO; lake::HULL.len()];
            waterline(&mut rows, &tf);
            let centre = tf.transform_point(deck);
            let dir = tf.forward().xz().normalize();
            let mut samples = 0;
            // Use the triangles that actually ship, including each
            // diagonal, independently of the profile equation.
            for tri in s.hull.facets() {
                let v = tri.map(|p| tf.transform_point(p));
                for i in 0..3 {
                    let (a, b) = (v[i], v[(i + 1) % 3]);
                    let y = m(lake::WATER_Y);
                    if (a.y > y) == (b.y > y) {
                        continue;
                    }
                    let p = (a.lerp(b, (y - a.y) / (b.y - a.y)) - centre).xz();
                    let (x, z) = (p.dot(dir.perp()), -p.dot(dir));
                    // The end caps span both rails.
                    if z <= rows[0].y + 0.001 || z >= rows.last().unwrap().y - 0.001 {
                        continue;
                    }
                    let take = |q: Vec4| if x < 0. { q.xy() } else { q.zw() };
                    let pair = rows.windows(2).find(|s| take(s[1]).y >= z).unwrap();
                    let (u, v) = (take(pair[0]), take(pair[1]));
                    let d = (z - u.y) / (v.y - u.y);
                    let error = (u.x + (v.x - u.x) * d - x).abs();
                    assert!(error < 0.020, "edge {error} m off hull, {x} {z} at {roll}");
                    samples += 1;
                }
            }
            assert!(samples >= 72);
            for (row, &(z, w, _)) in rows.iter().zip(&lake::HULL) {
                assert!(row.x < 0. && row.z > 0.);
                assert!(row.x.abs().max(row.z) < m(w));
                assert!((row.y - m(z)).abs() < 0.0004);
                assert!((row.w - m(z)).abs() < 0.0004);
            }
        }
    }
}
