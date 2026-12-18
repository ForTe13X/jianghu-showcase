//! Survey for the fixed fittings at Lin'an. Positions and extents are
//! millimetres. Each solid below is also a placement for the renderer.
//! The raised tea pavilion includes its plinth, hearth and furniture.
use super::{BRAZIER, CAUSEWAY, FORECOURT, PAGODA_Z, Rect, Slab, TERRACE, X, Z};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fixture {
    Crates,
    NightStall,
    Parasols,
    Roaster,
    Pavilion,
    TeaBooth,
    JudgingTable,
    Pagoda,
    Lion,
    Lantern,
    Incense,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fitting {
    pub fixture: Fixture,
    pub centre: (i32, i32),
    pub base_mm: i32,
    pub yaw_mrad: i32,
    pub scale_permille: i32,
    pub footprint: Footprint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Footprint {
    Box(Rect),
    Round(i32),
    /// Convex local XZ vertices in millimetres at the final placement scale.
    Hull(&'static [(i32, i32)]),
}

impl Fitting {
    const fn on(
        fixture: Fixture,
        floor: Slab,
        centre: (i32, i32),
        half: (i32, i32),
        yaw_mrad: i32,
        scale_permille: i32,
    ) -> Self {
        let (x, z) = centre;
        let footprint = Footprint::Box(Rect {
            left: x - half.0,
            right: x + half.0,
            north: z - half.1,
            south: z + half.1,
        });
        Self {
            fixture,
            centre,
            base_mm: floor.top,
            yaw_mrad,
            scale_permille,
            footprint,
        }
    }

    fn blocks(self, a: (i32, i32), b: (i32, i32), radius: i32) -> bool {
        match self.footprint {
            Footprint::Box(r) => r.blocks(a, b, radius),
            Footprint::Round(r) => !super::clears_disc(a, b, self.centre, radius.saturating_add(r)),
            Footprint::Hull(vertices) => hull_blocks(vertices, self.centre, a, b, radius),
        }
    }
}

// The vertices are counter-clockwise in the XZ survey. Clip the whole
// step against the outward-offset supporting lines. Using a rounded-up
// length keeps the offset conservative by less than a millimetre here.
// A pair (n,d) denotes the fraction n/d and d is always positive.
fn hull_blocks(
    vertices: &[(i32, i32)],
    centre: (i32, i32),
    a: (i32, i32),
    b: (i32, i32),
    radius: i32,
) -> bool {
    let before = |(n, d): (i64, i64), (p, q): (i64, i64)| {
        i128::from(n) * i128::from(q) < i128::from(p) * i128::from(d)
    };
    let (mut enter, mut leave) = ((0, 1), (1, 1));
    let mut shallowest = (i64::MAX, 1);
    let mut escaping = false;
    let mut starts_inside = true;
    let mut u = vertices[vertices.len() - 1];
    for &v in vertices {
        let (dx, dz) = (i64::from(v.0 - u.0), i64::from(v.1 - u.1));
        let length = 1 + (dx * dx + dz * dz - 1).isqrt();
        let side = |p: (i32, i32)| {
            let x = i64::from(p.0) - i64::from(centre.0) - i64::from(u.0);
            let z = i64::from(p.1) - i64::from(centre.1) - i64::from(u.1);
            dx * z - dz * x + i64::from(radius) * length
        };
        let (s, t) = (side(a), side(b));
        u = v;
        if s < 0 {
            if t < 0 {
                return false;
            }
            starts_inside = false;
            let cut = (-s, t - s);
            if before(enter, cut) {
                enter = cut;
            }
        } else {
            if t < 0 {
                let cut = (s, s - t);
                if before(cut, leave) {
                    leave = cut;
                }
            }
            // Preserve an old position's ability to leave. Reduce
            // penetration at a nearest face, including an exact tie.
            let depth = (s, length);
            if before(depth, shallowest) {
                shallowest = depth;
                escaping = t < s;
            } else if !before(shallowest, depth) {
                escaping |= t < s;
            }
        }
        if before(leave, enter) {
            return false;
        }
    }
    !starts_inside || !escaping
}

use Fixture::*;

pub const JUDGING_CENTRE: (i32, i32) = (X + 6200, Z + 10_250);

/// The light rig supplies the bronze vessel, its glow and the plume.
/// Use the same point and causeway height for all three.
pub const CENSER: (i32, i32) = (X + 4100, Z + 14_200);
pub const CENSER_RADIUS: i32 = 322;

// The stone drum has an octagonal base, 2.35 m radius before scaling.
// The eaves above the walker's head do not enlarge the exclusion area.
const PAVILION: Fitting = Fitting {
    fixture: Pavilion,
    centre: (X + 17_500, Z + 17_000),
    base_mm: TERRACE.top,
    yaw_mrad: -350,
    scale_permille: 1080,
    footprint: Footprint::Round(2540),
};

// The lowest ring has a 5.65 m radius at source scale. The front
// steps at +Z extend beyond two of the eight sloping faces. Measured
// in millimetres after the 1.18x placement, rounded outwards.
const PAGODA: Fitting = Fitting {
    fixture: Pagoda,
    centre: (X, PAGODA_Z),
    base_mm: FORECOURT.top,
    yaw_mrad: 0,
    scale_permille: 1180,
    footprint: Footprint::Hull(&[
        (-6669, 0),
        (-4716, -4716),
        (0, -6669),
        (4716, -4716),
        (6669, 0),
        (4716, 4716),
        (1394, 6386),
        (0, 6669),
        (-1394, 6386),
        (-4716, 4716),
    ]),
};

// Box extents enclose the finished, rotated silhouettes between the
// platform and head height. This includes the parasol rims and tea bowls.
#[rustfmt::skip]
pub const FITTINGS: [Fitting; 14] = [
    Fitting::on(Crates, CAUSEWAY, (X - 16_500, Z + 14_800), (430, 360), -300, 1050),
    Fitting::on(Crates, TERRACE, (X + 8_600, Z + 15_200), (440, 380), 400, 1050),
    Fitting::on(NightStall, CAUSEWAY, (X - 21_500, Z + 14_670), (1390, 790), 0, 1020),
    Fitting::on(Parasols, CAUSEWAY, (X - 9_800, Z + 14_900), (1500, 1160), 0, 1050),
    Fitting::on(Roaster, TERRACE, (X + 12_200, Z + 15_800), (980, 750), 280, 1050),
    PAVILION,
    Fitting::on(TeaBooth, CAUSEWAY, (X + 6_200, Z + 9_160), (1360, 600), 3142, 1000),
    Fitting::on(JudgingTable, CAUSEWAY, JUDGING_CENTRE, (835, 445), 3142, 1000),
    PAGODA,
    Fitting::on(Lion, FORECOURT, (X - 5_800, Z - 16_200), (550, 650), 0, 940),
    Fitting::on(Lion, FORECOURT, (X + 5_800, Z - 16_200), (550, 650), 0, 940),
    Fitting::on(Lantern, FORECOURT, (X - 8_410, Z - 14_800), (450, 450), 0, 1000),
    Fitting::on(Lantern, FORECOURT, (X + 8_410, Z - 14_800), (450, 450), 0, 1000),
    Fitting::on(Incense, FORECOURT, BRAZIER, (540, 540), 0, 950),
];

// A lit brazier occupies the middle of the plinth. The tea tray sits
// on its own table, toward the lane, with room for all four feet.
pub const TRAY_CENTRE: (i32, i32) = (PAVILION.centre.0, PAVILION.centre.1 - 1150);
pub const TRAY_FLOOR: i32 = PAVILION.base_mm + (360 * PAVILION.scale_permille + 500) / 1000;
pub const TRAY_HEIGHT: i32 = 760;
pub const TABLE_HALF: (i32, i32) = (560, 360);

/// Three stationary festival performers. The central judge stands beside
/// the table, clear of the apron and the walking lane.
pub const PERFORMERS: [(i32, i32); 3] = [
    (X + 4100, Z + 10_500),
    (X + 8300, Z + 10_300),
    (X + 4980, Z + 10_900),
];

pub(super) fn clear(a: (i32, i32), b: (i32, i32), radius: i32) -> bool {
    let Some(gap) = radius.checked_add(super::BODY) else {
        return false;
    };
    !FITTINGS.iter().any(|item| item.blocks(a, b, radius))
        && super::clears_disc(a, b, CENSER, radius.saturating_add(CENSER_RADIUS))
        && PERFORMERS.iter().all(|&p| super::clears_disc(a, b, p, gap))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linan::{BODY, CURBS, constrain_step, support, walkable};

    #[test]
    fn linan_hull_clips_interval_and_preserves_separating_motion() {
        let Footprint::Hull(points) = PAGODA.footprint else {
            unreachable!()
        };
        let (x, z) = PAGODA.centre;
        // Every edge must support the full, consistently wound outline.
        for (&u, &v) in points.iter().zip(points.iter().cycle().skip(1)) {
            assert_ne!(u, v);
            for &p in points {
                assert!((v.0 - u.0) * (p.1 - u.1) >= (v.1 - u.1) * (p.0 - u.0));
            }
        }
        for r in [0, BODY, 400] {
            for side in [-1, 1] {
                let a = (x - 3900, z + side * (6590 + r));
                let b = (x + 3900, a.1);
                assert!(!PAGODA.blocks(a, a, r) && !PAGODA.blocks(b, b, r));
                assert!(PAGODA.blocks(a, b, r) && PAGODA.blocks(b, a, r));
                let safe = [
                    (x - 4500, z + side * (6900 + r)),
                    (x + 3200, z + side * (6900 + r)),
                ];
                assert!(!PAGODA.blocks(safe[0], safe[1], r));
                // Different sides can exclude the two endpoints of a
                // diagonal that still skirts the intervening corner.
                let a = (x + side * 8400, z);
                let b = (x + side * 3200, z + 8000);
                assert_eq!(PAGODA.blocks(a, b, r), PAGODA.blocks(b, a, r));
                assert!(!PAGODA.blocks(a, b, r));
            }
        }
    }

    #[test]
    fn linan_displays_stand_on_their_own_floors_and_leave_the_lanes_open() {
        assert_eq!(support(CENSER.0, CENSER.1).unwrap().y_mm, CAUSEWAY.top);
        assert!(!walkable(CENSER.0, CENSER.1, 0));
        assert!(!walkable(CENSER.0 + CENSER_RADIUS + 399, CENSER.1, 400));
        assert!(walkable(CENSER.0 + CENSER_RADIUS + 400, CENSER.1, 400));
        for item in FITTINGS {
            let (x, z) = item.centre;
            assert_eq!(support(x, z).unwrap().y_mm, item.base_mm);
            assert!(!walkable(x, z, 0));
        }
        for (i, &p) in PERFORMERS.iter().enumerate() {
            assert!(support(p.0, p.1).is_some());
            assert!(!walkable(p.0, p.1, 0));
            for f in FITTINGS {
                assert!(!f.blocks(p, p, BODY), "{i} intersects {f:?}");
            }
            for &q in &PERFORMERS[..i] {
                assert!(crate::people_clear(p, p, q, q, 2 * BODY));
            }
        }
        for z in [11_730, 13_320] {
            for x in (-24_000..=21_000).step_by(15) {
                assert!(walkable(X + x, Z + z, BODY), "blocked {x} {z}");
            }
        }
    }

    #[test]
    fn linan_pagoda_edges_steps_and_older_positions_share_one_boundary() {
        let centre = (X, PAGODA_Z);
        for radius in [BODY, 400] {
            for direction in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let at = |d: i32| (centre.0 + d * direction.0, centre.1 + d * direction.1);
                let tip = at(6645 + radius);
                assert!(!walkable(tip.0, tip.1, radius), "{tip:?} in the stone base");
                let outside = at(6760 + radius);
                assert!(walkable(outside.0, outside.1, radius));
                let stopped = constrain_step(outside, at(1010), radius);
                assert!(walkable(stopped.0, stopped.1, radius));
                // The old box left some positions inside the new plinth.
                let old = at(6470 + radius);
                assert_eq!(constrain_step(old, at(6400 + radius), radius), old);
                assert_eq!(constrain_step(old, outside, radius), outside);
                assert_ne!(constrain_step(outside, old, radius), old);
            }
            // Diagonal walkways were inside the old square. The stair
            // treads at +Z protrude beyond the regular octagon.
            for sign in [-1, 1] {
                assert!(walkable(X + sign * 5410, PAGODA_Z + 5310, radius));
                assert!(!walkable(X + sign * 1360, PAGODA_Z + 6350 + radius, radius));
                assert!(walkable(X + sign * 1360, PAGODA_Z - 6200 - radius, radius));
            }
        }
    }

    #[test]
    fn linan_a_dash_cannot_cross_a_trunk_or_a_bamboo_stand() {
        let mut cuts = Vec::new();
        for (dx, dz) in [(-32_000, 24_300), (-46_000, 23_400), (24_000, -48_000)] {
            let (x, z) = (X + dx, Z + dz);
            for r in [BODY, 400] {
                let (from, to) = ((x - 2150, z), (x + 2150, z));
                assert!(walkable(from.0, from.1, r) && walkable(to.0, to.1, r));
                if constrain_step(from, to, r).0 >= x || constrain_step(to, from, r).0 <= x {
                    cuts.push((dx, dz, r));
                }
            }
        }
        assert!(cuts.is_empty(), "crossed {cuts:?}");
    }

    #[test]
    fn linan_south_curb_allows_a_lateral_exit_but_never_a_new_entry() {
        // The narrow space behind the west crates was valid when the
        // renderer alone knew about them. The bank blocks a radial exit.
        for r in [BODY, 400] {
            let p = (X - 16_400, CURBS[3].north - r - 8);
            assert!(!walkable(p.0, p.1, r));
            assert_eq!(constrain_step(p, (p.0 - 80, p.1), r), p);
            let side = (p.0 + 1200, p.1);
            assert_eq!(constrain_step(p, side, r), side);
            assert!(walkable(side.0, side.1, r));
            let back = constrain_step(side, p, r);
            assert!(walkable(back.0, back.1, r));
            assert!(back.0 > p.0);
            assert_eq!(constrain_step(p, (p.0, p.1 + 40), r), p);
        }
    }
}
