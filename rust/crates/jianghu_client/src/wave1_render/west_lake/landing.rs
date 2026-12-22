//! Timber at the berth. The platform is fixed. Every moving piece is
//! measured from the landward hinge, including the two tapered ends.
use super::{Batch, lake, m};
use bevy::prelude::*;

#[derive(Default)]
pub(super) struct Work {
    pub boards: Batch,
    pub wet: Batch,
    pub metal: Batch,
}

/// Physically plausible stowed hoist rest angle (~61.9°) where the departed gangplank
/// leans firmly against the twin wooden pier stanchions & hoist rigging (never floating 90° vertical).
pub(super) const STOWED_ANGLE_RAD: f32 = 1.08;

pub(super) fn fold(portion: f32) -> Quat {
    let t = portion.clamp(0., 1.);
    Quat::from_rotation_x(t * t * (3. - 2. * t) * STOWED_ANGLE_RAD)
}

type Station = (f32, f32, f32); // local z, bottom y, walking y

fn strip(b: &mut Batch, x: [f32; 2], a: Station, d: Station) {
    let [lo, hi] = x;
    let edge = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let [nw, ne, sw, se] = [
        edge(lo, a.2, a.0),
        edge(hi, a.2, a.0),
        edge(lo, d.2, d.0),
        edge(hi, d.2, d.0),
    ];
    let [nw0, ne0, sw0, se0] = [
        edge(lo, a.1, a.0),
        edge(hi, a.1, a.0),
        edge(lo, d.1, d.0),
        edge(hi, d.1, d.0),
    ];
    if a.1 == a.2 || d.1 == d.2 {
        b.face(&[nw, sw, se, ne]);
    } else {
        // Cut two narrow shoulders for the caulking. All three strips
        // are exactly on the surveyed plane, even when the ramp folds.
        let rim = 0.015 / (hi - lo);
        for [l, r] in [[0., rim], [rim, 1. - rim], [1. - rim, 1.]] {
            b.face(&[
                nw.lerp(ne, l),
                sw.lerp(se, l),
                sw.lerp(se, r),
                nw.lerp(ne, r),
            ]);
        }
    }
    b.face(&[nw0, ne0, se0, sw0]);
    // Taper to a real edge on the boat and on the pier. Both runs
    // end in a triangle. No coincident end caps at the inner seams.
    if a.1 == a.2 {
        b.face(&[nw, sw0, sw]);
        b.face(&[ne, se, se0]);
    } else if d.1 == d.2 {
        b.face(&[nw, nw0, sw]);
        b.face(&[ne, se, ne0]);
    } else {
        b.face(&[nw, nw0, sw0, sw]);
        b.face(&[ne, se, se0, ne0]);
    }
}

pub(super) fn ramp() -> Work {
    const DEPTH: f32 = 0.061;
    let mut s = Work::default();
    let (z0, y0) = lake::PLANK[3];
    let [nose, crest, outer, hinge] = lake::PLANK.map(|(z, y)| (m(z - z0), m(y - y0)));
    let top = |z: f32| outer.1 * (z - hinge.0) / (outer.0 - hinge.0);
    let taper = -0.75;
    let stations = [
        (nose.0, nose.1, nose.1),
        (
            nose.0 + 0.085,
            nose.1,
            nose.1 + 0.085 * (crest.1 - nose.1) / (crest.0 - nose.0),
        ),
        (crest.0, crest.1 - DEPTH, crest.1),
        (outer.0, outer.1 - DEPTH, outer.1),
        (taper, top(taper) - DEPTH, top(taper)),
        (-0.186, (top(taper) - DEPTH) * (-0.186 / taper), top(-0.186)),
        (hinge.0, hinge.1, hinge.1),
    ];
    let w = m(lake::GANGWAY_HALF);
    let width = 2. * w / 5.;
    for i in 0..5 {
        let lo = -w + width * i as f32;
        let edges = [
            lo + if i == 0 { 0. } else { 0.002 },
            lo + width - if i == 4 { 0. } else { 0.002 },
        ];
        strip(&mut s.metal, edges, stations[0], stations[1]);
        let first = s.boards.points.len();
        s.boards.timber(Vec3::Z, 26 + i, 0.89, |b| {
            for pair in stations[1..6].windows(2) {
                strip(b, edges, pair[0], pair[1]);
            }
        });
        s.boards.glaze(first, |p, n| {
            if n.y < 0.5 {
                return Vec3::new(0.30, 0.28, 0.25);
            }
            let distance = (p.x - edges[0]).min(edges[1] - p.x);
            if distance < 0.001 {
                return Vec3::new(0.23, 0.21, 0.20);
            }
            // Foot traffic wears the centre boards pale.
            Vec3::splat([0.70, 0.91, 1.05, 0.95, 0.72][i])
        });
        strip(&mut s.metal, edges, stations[5], stations[6]);
    }
    // The ribs stop at the inner edge of both supports. The complete
    // assembly turns about the same bearing as the plank.
    let at = |z: f32| (z, top(z) - DEPTH - 0.055, top(z) - DEPTH + 0.002);
    let a = at(outer.0);
    let d = at(m(lake::PIER.rect.north - z0));
    for dir in [-1., 1.] {
        s.wet.timber(Vec3::Z, 5, 0.61, |b| {
            b.course(dir * 0.306, 0.064, a, d, true)
        });
    }
    s
}

// An eased edge catches skylight without moving the walking plane.
fn board(b: &mut Batch, x0: f32, x1: f32, z: f32, width: f32) {
    let h = width * 0.5;
    let cut = [
        (-0.054, -h),
        (-0.003, -h),
        (0., -h + 0.004),
        (0., h - 0.004),
        (-0.003, h),
        (-0.054, h),
    ];
    let at = |x: f32| cut.map(|(y, dz)| Vec3::new(x, y, z + dz));
    let mut a = at(x0);
    let d = at(x1);
    for i in 0..cut.len() {
        let j = (i + 1) % cut.len();
        b.face(&[a[i], a[j], d[j], d[i]]);
    }
    a.reverse();
    b.face(&a);
    b.face(&d);
}

pub(super) fn platform() -> Work {
    let mut s = Work::default();
    let pier = lake::PIER;
    let w = m(pier.rect.right - pier.rect.left);
    let length = m(pier.rect.south - pier.rect.north);
    let edge = 0.185;
    let half = w * 0.5 - edge;
    let run = length - 2. * edge;
    let depth = m(pier.thickness);
    s.wet.block(
        Vec3::NEG_Y * (depth + 0.012) * 0.5,
        Vec3::new(w - 0.028, depth - 0.012, length - 0.028),
    );
    for sign in [-1., 1.] {
        let z = sign * (length - edge) * 0.5;
        s.wet
            .timber(Vec3::X, usize::from(sign > 0.) + 10, 0.68, |b| {
                board(b, -w * 0.5, w * 0.5, z, edge)
            });
        let centre = Vec3::X * sign * (w - edge) * 0.5;
        s.boards
            .timber(Vec3::Z, usize::from(sign > 0.) + 23, 0.65, |b| {
                b.placed(
                    centre,
                    Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
                    |b| board(b, -run * 0.5 + 0.003, run * 0.5 - 0.003, 0., edge),
                );
            });
    }
    // Stagger the joints over the same transverse supports in every
    // course. Dark backing visible in the reveals lies 12 mm below.
    const ROWS: usize = 34;
    let pitch = run / ROWS as f32;
    let joists = [-1.935, -0.645, 0.645, 1.935];
    for i in 0..ROWS {
        let z = -0.5 * run + (i as f32 + 0.5) * pitch;
        let cuts = match i % 5 {
            0 => [-half, joists[0], joists[2], half],
            1 => [-half, joists[1], half, half],
            2 => [-half, joists[3], half, half],
            3 => [-half, joists[0], half, half],
            _ => [-half, joists[2], half, half],
        };
        for (j, ab) in cuts.windows(2).enumerate() {
            if ab[0] == ab[1] {
                continue;
            }
            let first = s.boards.points.len();
            s.boards.timber(Vec3::X, 3 * i + j, 0.94, |b| {
                board(b, ab[0] + 0.002, ab[1] - 0.002, z, pitch - 0.004)
            });
            s.boards.glaze(first, |_, n| {
                // Dark end grain and the lower edge of each reveal.
                Vec3::splat(if n.y > 0.94 { 1. } else { 0.36 })
            });
            for x in [ab[0] + 0.041, ab[1] - 0.041] {
                let ring: [Vec3; 8] = std::array::from_fn(|n| {
                    let (sn, cs) = (n as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                    Vec3::new(x + cs * 0.009, 0.0006, z - sn * 0.009)
                });
                s.wet.face(&ring);
            }
        }
    }
    let origin_z = (pier.rect.north + pier.rect.south) / 2;
    let radius = m(lake::PILE_RADIUS);
    for (x, z) in lake::PIER_PILES {
        let p = Vec3::new(m(x - lake::PIER_X), 0., m(z - origin_z));
        s.wet
            .turn(p, &[(-1.97, 0.158), (0.086, 0.158), (0.117, 0.149)], 16);
        s.boards.turn(
            p,
            &[
                (0.1, 0.148),
                (0.39, 0.149),
                (0.43, 0.142),
                (0.45, 0.125),
                (0.45, 0.),
            ],
            16,
        );
        for h in [0.08, 0.365] {
            s.metal.turn(
                p,
                &[
                    (h - 0.004, 0.147),
                    (h, radius),
                    (h + 0.022, radius),
                    (h + 0.026, 0.145),
                ],
                16,
            );
        }
    }
    // The two bearings straddle the clear width of the gangway. Their
    // common axis passes through the last point of the walk survey.
    let hinge_z = m(lake::PLANK[3].0 - origin_z);
    for dir in [-1., 1.] {
        let p = Vec3::new(dir * m(lake::GANGWAY_HALF), 0., hinge_z);
        s.metal.placed(
            p,
            Quat::from_rotation_z(-dir * std::f32::consts::FRAC_PI_2),
            |b| {
                b.turn(
                    Vec3::ZERO,
                    &[
                        (0., 0.),
                        (0., 0.022),
                        (0.018, 0.022),
                        (0.021, 0.036),
                        (0.091, 0.036),
                        (0.099, 0.022),
                        (0.10, 0.),
                    ],
                    16,
                );
            },
        );
    }

    // Helper: sweep a taut cylindrical rope/strut segment from `a` to `b` cleanly.
    let add_cylinder_span = |batch: &mut Batch, a: Vec3, b: Vec3, rad: f32, sides: usize| {
        let delta = b - a;
        let len = delta.length();
        if len < 1e-4 {
            return;
        }
        let rot = Quat::from_rotation_arc(Vec3::Y, delta / len);
        batch.placed(a, rot, |seg| {
            seg.turn(
                Vec3::ZERO,
                &[(0., 0.), (0., rad), (len, rad), (len, 0.)],
                sides,
            );
        });
    };

    // 1. Twin Song timber hoist stanchions (`起桥木架柱`), shoreward knee braces, and forward
    //    angled gangplank rest chocks flanking the ±1.17 m boarding lane cleanly.
    let stanchion_z = hinge_z - 0.36;
    let chock_z = hinge_z - 0.62;
    for dir in [-1.0f32, 1.0] {
        let sx = dir * 1.32;
        // Main mortised octagonal stanchion post (`0.006..1.52 m`)
        s.boards.post(
            Vec3::new(sx, 0., stanchion_z),
            &[
                (0.006, 0.096),
                (0.16, 0.094),
                (0.20, 0.082),
                (1.38, 0.078),
                (1.44, 0.092),
                (1.52, 0.074),
            ],
        );
        // Cast-bronze binding collars & top pulley sheave bracket on each stanchion
        for h in [0.15, 1.36] {
            s.metal.turn(
                Vec3::new(sx, 0., stanchion_z),
                &[
                    (h - 0.004, 0.082),
                    (h, 0.098),
                    (h + 0.024, 0.098),
                    (h + 0.028, 0.082),
                ],
                12,
            );
        }
        // Shoreward diagonal timber knee-brace anchoring the stanchion to the deck
        add_cylinder_span(
            &mut s.boards,
            Vec3::new(sx, 0.04, hinge_z + 0.44),
            Vec3::new(sx, 1.16, stanchion_z + 0.04),
            0.056,
            8,
        );
        // Forward timber rest chock cradling the stowed gangplank just outside its ±0.475 m rails
        let chock_x = dir * 0.64;
        s.boards.post(
            Vec3::new(chock_x, 0., chock_z),
            &[(0.006, 0.072), (0.12, 0.068), (0.76, 0.064), (0.84, 0.074)],
        );
        // Horizontal tie-beam joining outer stanchion to inner gangway rest chock
        add_cylinder_span(
            &mut s.boards,
            Vec3::new(sx, 0.74, stanchion_z),
            Vec3::new(chock_x, 0.74, chock_z),
            0.048,
            8,
        );
        // Bronze pulley ring at the top of the stanchion & tie-off ring on the rest chock
        s.metal.turn(
            Vec3::new(chock_x, 0., chock_z),
            &[(0.74, 0.068), (0.76, 0.082), (0.80, 0.082), (0.82, 0.068)],
            12,
        );
        // Taut braided hoist rope from stanchion sheave to gangplank rest-chock tie-ring
        add_cylinder_span(
            &mut s.wet,
            Vec3::new(sx - dir * 0.04, 1.38, stanchion_z),
            Vec3::new(chock_x, 0.78, chock_z),
            0.020,
            8,
        );
        // Shoreward mooring cleat + stay hawser on outer deck bay (clear of `PIER_PILES`)
        let cleat_x = dir * 2.25;
        let cleat_z = hinge_z + 0.35;
        s.metal.block(
            Vec3::new(cleat_x, 0.046, cleat_z),
            Vec3::new(0.26, 0.078, 0.085),
        );
        add_cylinder_span(
            &mut s.wet,
            Vec3::new(sx, 1.36, stanchion_z),
            Vec3::new(cleat_x, 0.08, cleat_z),
            0.019,
            8,
        );
    }

    // 2. Starboard Song timber windlass winch (`绞盘`) with bronze ratchet gears & wound hawser
    let winch_z = stanchion_z;
    for wx in [1.62f32, 2.24] {
        s.boards.post(
            Vec3::new(wx, 0., winch_z),
            &[(0.006, 0.074), (0.72, 0.066), (0.86, 0.072)],
        );
    }
    // Horizontal windlass drum axle & coiled hawser wrap
    add_cylinder_span(
        &mut s.boards,
        Vec3::new(1.56, 0.66, winch_z),
        Vec3::new(2.30, 0.66, winch_z),
        0.046,
        12,
    );
    add_cylinder_span(
        &mut s.wet,
        Vec3::new(1.69, 0.66, winch_z),
        Vec3::new(2.17, 0.66, winch_z),
        0.105,
        14,
    );
    // Bronze ratchet gear drums & crank arm on outboard winch cheek
    for gx in [1.67f32, 2.19] {
        add_cylinder_span(
            &mut s.metal,
            Vec3::new(gx - 0.016, 0.66, winch_z),
            Vec3::new(gx + 0.016, 0.66, winch_z),
            0.125,
            12,
        );
    }
    add_cylinder_span(
        &mut s.metal,
        Vec3::new(2.30, 0.66, winch_z),
        Vec3::new(2.32, 0.94, winch_z + 0.14),
        0.020,
        8,
    );
    add_cylinder_span(
        &mut s.boards,
        Vec3::new(2.32, 0.94, winch_z + 0.14),
        Vec3::new(2.46, 0.94, winch_z + 0.14),
        0.024,
        8,
    );
    // Main taut hauling line running from winch drum up to starboard stanchion pulley
    add_cylinder_span(
        &mut s.wet,
        Vec3::new(1.93, 0.76, winch_z),
        Vec3::new(1.32, 1.38, stanchion_z),
        0.021,
        8,
    );
    // Coiled reserve mooring rope resting neatly on the pier deck beside the winch (y >= 0.008)
    let coil_center = Vec3::new(2.26, 0.032, hinge_z - 0.92);
    for seg in 0..12 {
        let a0 = (seg as f32 / 12.0) * std::f32::consts::TAU;
        let a1 = ((seg + 1) as f32 / 12.0) * std::f32::consts::TAU;
        let r = 0.22;
        add_cylinder_span(
            &mut s.wet,
            coil_center + Vec3::new(a0.cos() * r, 0., a0.sin() * r),
            coil_center + Vec3::new(a1.cos() * r, 0., a1.sin() * r),
            0.024,
            6,
        );
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;
    #[test]
    fn linan_gangway_follows_the_survey_and_folds_clear_of_both_landings() {
        let arm = ramp();
        let (z0, y0) = lake::PLANK[3];
        let boat = m(lake::BERTH_Z - z0);
        let limit = boat + m(lake::HULL.iter().map(|p| p.1).max().unwrap());
        let height = m(lake::SKIFF_KEEL + lake::SKIFF_FLOOR - y0);
        let edge = m(lake::PIER.rect.north - z0);
        let mut area = 0.;
        for batch in [&arm.boards, &arm.metal, &arm.wet] {
            for tri in batch.facets() {
                let [a, b, c] = tri;
                let n = (b - a).cross(c - a);
                assert!(n.length_squared() > 1e-12);
                for p in tri {
                    assert!(p.x.abs() <= m(lake::GANGWAY_HALF) + 1e-5);
                }
                if n.y > 0. && !std::ptr::eq(batch, &arm.wet) {
                    area += n.y * 0.5;
                    for p in [a, b, c, (a + b + c) / 3.] {
                        let y = m(lake::passage_y(z0 + (p.z * 1000.).round() as i32) - y0);
                        assert!((p.y - y).abs() <= 0.0012, "{p:?} {y}");
                    }
                }
                for i in 0..=lake::FOLD_TICKS {
                    let rot = fold(f32::from(i) / f32::from(lake::FOLD_TICKS));
                    let v = tri.map(|p| rot * p);
                    // A linear face can reach its minimum in the overlap
                    // at a vertex or where an edge crosses the boundary.
                    for j in 0..3 {
                        let p = v[j];
                        let q = v[(j + 1) % 3];
                        if p.z <= limit {
                            assert!(p.y >= height - 0.0001, "boat {i} {p:?}");
                        }
                        if p.z >= edge {
                            assert!(p.y >= -0.0001, "pier {i} {p:?}");
                        }
                        for (z, y) in [(limit, height), (edge, 0.)] {
                            if (p.z - z) * (q.z - z) < 0. {
                                let fraction = (z - p.z) / (q.z - p.z);
                                assert!(
                                    p.lerp(q, fraction).y >= y - 0.0001,
                                    "edge {i} {p:?} {q:?}"
                                );
                            }
                        }
                        if i == lake::FOLD_TICKS {
                            assert!(p.z - boat > 2.90, "hull at departure");
                        }
                    }
                }
            }
        }
        let expected = m(z0 - lake::PLANK[0].0) * (2. * m(lake::GANGWAY_HALF) - 0.004 * 4.);
        assert!((area - expected).abs() < 0.0008);
    }

    #[test]
    fn linan_caulk_and_wear_follow_the_five_moving_boards() {
        let m = ramp().boards.mesh();
        let Some(VertexAttributeValues::Float32x4(color)) = m.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("missing plank stains");
        };
        let Some(VertexAttributeValues::Float32x3(points)) = m.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("missing board positions");
        };
        let Some(VertexAttributeValues::Float32x3(normals)) = m.attribute(Mesh::ATTRIBUTE_NORMAL)
        else {
            panic!("missing board normals");
        };
        let w = lake::GANGWAY_HALF as f32 * 0.001;
        let mut dark = [0; 5];
        let mut worn = [0; 5];
        for ((p, n), c) in points.iter().zip(normals).zip(color) {
            assert_eq!(c[3], 1.);
            assert!(c.iter().all(|v| v.is_finite() && *v > 0.));
            if n[1] < 0.5 {
                continue;
            }
            let pitch = (p[0] + w) * 2.5 / w;
            let i = (pitch as usize).min(4);
            if (pitch - pitch.round()).abs() < 0.012 {
                assert!(c[0] < 0.3);
                dark[i] += 1;
            } else {
                assert!(c[0] > 0.5);
                worn[i] += 1;
            }
        }
        assert!(dark.iter().all(|n| *n >= 8));
        assert!(worn.iter().all(|n| *n >= 8));
    }

    #[test]
    fn linan_wet_sill_frames_the_passage_without_a_second_floor() {
        let fixed = platform();
        let pier = lake::PIER;
        let half = m(pier.rect.south - pier.rect.north) * 0.5;
        // The weathered end board extends across the berth. There is a
        // matching one at the foot of the shore gate. Neither changes
        // the survey. Fasteners on the planks sit above this cut.
        let area = |b: &Batch, side: f32| {
            b.facets()
                .filter_map(|[a, b, c]| {
                    let normal = (b - a).cross(c - a);
                    (normal.y > 0.
                        && [a, b, c]
                            .iter()
                            .all(|v| v.y == 0. && v.z * side >= half - 0.185))
                    .then_some(normal.y * 0.5)
                })
                .sum::<f32>()
        };
        for side in [-1., 1.] {
            let top = m(pier.rect.right - pier.rect.left) * (0.185 - 0.008);
            assert!((area(&fixed.wet, side) - top).abs() < 0.0001);
            assert_eq!(area(&fixed.boards, side), 0.);
        }
    }

    #[test]
    fn linan_pier_collars_match_the_solid_footprints_and_timbers_take_normal_maps() {
        let pier = platform();
        let midpoint = (lake::PIER.rect.north + lake::PIER.rect.south) / 2;
        for (x, z) in lake::PIER_PILES {
            let p = Vec2::new(m(x - lake::PIER_X), m(z - midpoint));
            let cap = pier
                .metal
                .points
                .iter()
                .map(|q| Vec3::from_array(*q))
                .filter(|q| q.y > 0.07 && q.xz().distance(p) < 0.2)
                .map(|q| q.xz().distance(p))
                .reduce(f32::max)
                .unwrap();
            assert!((cap - m(lake::PILE_RADIUS)).abs() < 1e-5);
        }
        assert!(pier.boards.points.iter().filter(|v| v[1] == 0.).count() >= 34 * 8);
        for s in [pier, ramp()] {
            for b in [s.boards, s.wet, s.metal] {
                assert!(
                    b.normals
                        .iter()
                        .all(|n| Vec3::from_array(*n).is_normalized())
                );
                let mesh = b.mesh();
                let Some(VertexAttributeValues::Float32x4(t)) =
                    mesh.attribute(Mesh::ATTRIBUTE_TANGENT)
                else {
                    panic!("no tangents")
                };
                assert!(t.iter().flatten().all(|q| q.is_finite()));
            }
        }
    }

    #[test]
    fn linan_pier_has_stanchions_winch_rigging_and_plausible_stowed_angle() {
        // Stowed angle must stay physically braced (~55°..69°), never floating ~90° vertical!
        assert!(
            (0.95..=1.20).contains(&STOWED_ANGLE_RAD),
            "stowed gangplank angle {STOWED_ANGLE_RAD} rad outside plausible braced range"
        );
        let pier = platform();
        // Verify wooden stanchions rise >= 1.40 m cleanly on both port and starboard sides
        let port_stanchion_h = pier
            .boards
            .points
            .iter()
            .filter(|p| p[0] < -1.15)
            .map(|p| p[1])
            .fold(0.0f32, f32::max);
        let stbd_stanchion_h = pier
            .boards
            .points
            .iter()
            .filter(|p| p[0] > 1.15)
            .map(|p| p[1])
            .fold(0.0f32, f32::max);
        assert!(
            port_stanchion_h >= 1.45 && stbd_stanchion_h >= 1.45,
            "expected wooden hoist stanchions >= 1.45m on both sides (got {port_stanchion_h}, {stbd_stanchion_h})"
        );
        // Verify mooring rope / winch hawser rigging reaches stanchion pulley height (`>= 1.30 m`)
        let max_rope_y = pier.wet.points.iter().map(|p| p[1]).fold(0.0f32, f32::max);
        assert!(
            max_rope_y >= 1.30,
            "expected hoist rope rigging reaching stanchion sheaves >= 1.30m (got {max_rope_y})"
        );
    }
}
