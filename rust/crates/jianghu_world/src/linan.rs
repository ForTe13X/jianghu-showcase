//! West Lake's walkable faces and approach lanes, in absolute integer millimetres.
//! Draw the same section samples the reducer walks. The water bed is never a path.
use jianghu_core::{cos_bps, sin_bps};

pub mod fittings;
pub mod grove;
mod sweep;

const SUBSTEP_MM: i32 = 140;

pub const X: i32 = 1_850_000;
pub const Z: i32 = 2_200_000;
pub const SHORE_Y: i32 = 1_500;
// Dry court beyond the northern inlet. Its 22 x 19 m footprint and the
// 11.5 m activity radius must not overlap travel, trade or ferry access.
pub const WEST_COURT: (i32, i32, i32) = (X - 73_000, Z - 63_000, SHORE_Y);
pub const WATER_Y: i32 = 1_450;
pub const BED_Y: i32 = -350;
pub const PAGODA_Z: i32 = Z - 25_600;
pub const BRAZIER: (i32, i32) = (X - 8_600, Z - 18_200);
pub const EAST_BOAT_X: i32 = X + 18_000;
pub const EAST_BOAT_Z: i32 = Z + 1_750;
// The two West Lake hulls share sections (local Z, half breadth, top of
// rail above the keel). The +X boarding cut lies between the two jambs.
// The centre of the usable deck stays fixed under roll.
pub const SKIFF_FLOOR: i32 = 600;
pub const DECK_FLAT_HALF: i32 = 885;
pub const OPENING_HALF: i32 = 680;
pub const HULL: [(i32, i32, i32); 11] = [
    (-2_640, 90, 1_019),
    (-2_412, 427, 909),
    (-2_030, 728, 812),
    (-1_495, 885, 771),
    (-OPENING_HALF, 956, 753),
    (0, 956, 753),
    (OPENING_HALF, 956, 753),
    (1_495, 885, 771),
    (2_030, 766, 804),
    (2_422, 588, 875),
    (2_638, 420, 933),
];
pub const SKIFF_KEEL: i32 = WATER_Y - 240;
pub const EAST_STONE_LANTERN: (i32, i32) = (X + 12_800, Z - 7_200);
// Grain barges turn within an 8.5 m radius (14.39 x 3.2 m asset, scale
// 0.92, stern offset 8.43 m, with room for pitch, roll and rounding).
// The outer banks remain within the 9.5 m reach of convoy interactions.
pub const FREIGHT_WEST: i32 = X - 43_000;
pub const FREIGHT_EAST: i32 = X + 43_000;
pub const FREIGHT_NORTH: i32 = Z - 30_000;
pub const FREIGHT_SOUTH: i32 = Z - 1_800;
pub const HOUSEBOATS: [(i32, i32); 2] = [(X - 27_400, Z - 9_800), (X + 27_000, Z - 15_000)];

/// Closed footprint of a level surface or solid object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub right: i32,
    pub north: i32,
    pub south: i32,
}
impl Rect {
    const fn local(l: i32, r: i32, n: i32, s: i32) -> Self {
        Self {
            left: X + l,
            right: X + r,
            north: Z + n,
            south: Z + s,
        }
    }
    #[inline]
    pub const fn contains(self, x: i32, z: i32) -> bool {
        x >= self.left && x <= self.right && z >= self.north && z <= self.south
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Bank,
    Causeway,
    Crossing,
    Forecourt,
    Pier,
    Terrace,
}
impl Surface {
    pub fn label(self) -> &'static str {
        match self {
            Self::Bank => "西湖岸",
            Self::Causeway => "苏堤",
            Self::Crossing => "苏堤跨虹桥",
            Self::Forecourt => "南屏雷峰台",
            Self::Pier => "西湖画舫渡",
            Self::Terrace => "龙井品茗阁",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slab {
    pub rect: Rect,
    pub top: i32,
    pub thickness: i32,
    pub surface: Surface,
}
impl Slab {
    const fn bank(rect: Rect) -> Self {
        Self {
            rect,
            top: SHORE_Y,
            thickness: 650,
            surface: Surface::Bank,
        }
    }
}

pub const SITE: Rect = Rect::local(-96_000, 96_000, -96_000, 96_000);
pub const WATER: Rect = Rect::local(-52_000, 52_000, -40_000, 22_000);
pub const BANKS: [Slab; 4] = [
    Slab::bank(Rect {
        south: WATER.north,
        ..SITE
    }),
    Slab::bank(Rect {
        north: WATER.south,
        ..SITE
    }),
    Slab::bank(Rect {
        left: SITE.left,
        right: WATER.left,
        ..WATER
    }),
    Slab::bank(Rect {
        left: WATER.right,
        right: SITE.right,
        ..WATER
    }),
];
pub const CAUSEWAY: Slab = Slab {
    rect: Rect::local(-71_000, 71_000, 7_900, 16_100),
    top: 1_520,
    thickness: 380,
    surface: Surface::Causeway,
};
pub const FORECOURT: Slab = Slab {
    rect: Rect::local(-12_000, 12_000, -35_000, -13_000),
    top: 1_530,
    thickness: 590,
    surface: Surface::Forecourt,
};
pub const PIER: Slab = Slab {
    rect: Rect::local(-17_500, -10_500, 1_050, 7_900),
    top: 1_520,
    thickness: 230,
    surface: Surface::Pier,
};
pub const TERRACE: Slab = Slab {
    rect: Rect::local(8_000, 24_000, 8_500, 22_000),
    top: 1_530,
    thickness: 420,
    surface: Surface::Terrace,
};
pub const LANDINGS: [Slab; 4] = [CAUSEWAY, FORECOURT, PIER, TERRACE];

pub const DECK_HALF: i32 = 2_400;
pub const RAIL_INSET: i32 = 450;
pub const WALK_HALF: i32 = DECK_HALF - RAIL_INSET;
pub const RAIL_CENTRE: i32 = (DECK_HALF + WALK_HALF) / 2;
pub const RAIL_FOOT_RADIUS: i32 = 206;
pub const ARCH_NORTH: i32 = FORECOURT.rect.south;
pub const ARCH_SOUTH: i32 = CAUSEWAY.rect.north;
pub const SEGMENTS: i32 = 22;
pub const RUN: i32 = (ARCH_SOUTH - ARCH_NORTH) / SEGMENTS;
pub const RISE: i32 = 1_720;
pub const ARCH: Rect = Rect {
    left: X - DECK_HALF,
    right: X + DECK_HALF,
    north: ARCH_NORTH,
    south: ARCH_SOUTH,
};
// The intermediate shafts sit entirely within the reserved rail
// strips. Only the two pairs at the ends project onto a landing.
const END_POSTS: [(i32, i32); 4] = [
    (X - RAIL_CENTRE, ARCH_NORTH),
    (X + RAIL_CENTRE, ARCH_NORTH),
    (X - RAIL_CENTRE, ARCH_SOUTH),
    (X + RAIL_CENTRE, ARCH_SOUTH),
];
pub const CURBS: [Rect; 5] = [
    Rect::local(-71_000, -17_500, 7_840, 8_260),
    Rect::local(-10_500, -DECK_HALF, 7_840, 8_260),
    Rect::local(DECK_HALF, 71_000, 7_840, 8_260),
    Rect::local(-71_000, 8_000, 15_740, 16_160),
    Rect::local(24_000, 71_000, 15_740, 16_160),
];

pub const PIER_X: i32 = (PIER.rect.left + PIER.rect.right) / 2;
/// Mooring piles and the outer rim of their raised collars.
pub const PILE_RADIUS: i32 = 167;
pub const PIER_PILES: [(i32, i32); 4] = [
    (PIER.rect.left + 255, PIER.rect.north + 300),
    (PIER.rect.right - 255, PIER.rect.north + 300),
    (PIER.rect.left + 255, PIER.rect.south - 300),
    (PIER.rect.right - 255, PIER.rect.south - 300),
];
pub const PIER_GATE_Z: i32 = PIER.rect.south + 300;
// The return aisle fits between the eastbound residents and incoming
// pier traffic. Keep its centre more than one shoulder width from both.
const FROM_PIER_Z: i32 = Z + 11_450;
pub const RETURN_Z: i32 = FROM_PIER_Z + 930;
const TOWARD_PIER_Z: i32 = RETURN_Z + 940;
pub const BOARDING: Rect = Rect::local(-15_170, -12_830, 3_450, 12_460);
pub const BERTH_Z: i32 = Z - 2_180;
pub const PASSAGE_TICKS: u16 = 720;
pub const PIER_STEP_MM: i32 = 36;
pub const FOLD_TICKS: u16 = 40;
pub const GANGWAY_HALF: i32 = 475;
pub const WEST_STONE_LANTERNS: [(i32, i32); 2] = [(X - 5_350, Z + 3_700), (X - 5_400, Z - 10_600)];
// The shoe at the boat end bears on the centre deck. A short taper
// covers the plank thickness. Its outer end rests on the pier.
pub const PLANK: [(i32, i32); 4] = [
    (BERTH_Z + 460, SKIFF_KEEL + SKIFF_FLOOR),
    (BERTH_Z + 875, SKIFF_KEEL + SKIFF_FLOOR + 64),
    (BERTH_Z + 1050, SKIFF_KEEL + SKIFF_FLOOR + 64),
    (Z + 2_870, PIER.top),
];

pub fn passage_y(z: i32) -> i32 {
    for pair in PLANK.windows(2) {
        let (lo, y) = pair[0];
        let (hi, top) = pair[1];
        if z <= hi {
            return y + (top - y) * (z - lo).max(0) / (hi - lo);
        }
    }
    PIER.top
}

pub fn lap_progress(tick: u16) -> u16 {
    let n = i64::from(PASSAGE_TICKS - 2 * FOLD_TICKS);
    let t = i64::from(tick.saturating_sub(FOLD_TICKS)).min(n);
    ((10000 * t * t * (3 * n - 2 * t) / (n * n * n)) % 10000) as u16
}

pub fn passenger_skiff(progress_bps: u16) -> (i32, i32, i32) {
    let angle = (u32::from(progress_bps) * 65_536 / 10_000) as u16;
    const R: i32 = 3_510;
    (
        PIER_X + sin_bps(angle) * R / 10_000,
        SKIFF_KEEL + SKIFF_FLOOR,
        BERTH_Z + (cos_bps(angle) - 10_000) * R / 10_000,
    )
}
// The boarding threshold and the two arch jambs leave two traffic lanes.
const SOLIDS: [Rect; 3] = [
    Rect {
        left: PIER_X - GANGWAY_HALF,
        right: PIER_X + GANGWAY_HALF,
        north: PIER.rect.north,
        south: PLANK[3].0,
    },
    Rect::local(-16_554, -15_595, 7_600, 8_510),
    Rect::local(-12_405, -11_446, 7_600, 8_510),
];

/// A sampled parabolic crown. A faceted mesh and integer collision share knots,
/// endpoints and piecewise linear interpolation (at most 1 mm rounding).
pub const fn section(i: i32) -> (i32, i32) {
    let y = FORECOURT.top
        + (CAUSEWAY.top - FORECOURT.top) * i / SEGMENTS
        + (4 * RISE * i * (SEGMENTS - i)) / (SEGMENTS * SEGMENTS);
    (ARCH_NORTH + i * RUN, y)
}
pub fn deck_y(z: i32) -> i32 {
    let z = z.clamp(ARCH_NORTH, ARCH_SOUTH);
    let offset = z - ARCH_NORTH;
    let i = (offset / RUN).min(SEGMENTS - 1);
    let (start, y) = section(i);
    y + (section(i + 1).1 - y) * (z - start) / RUN
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Support {
    pub surface: Surface,
    pub y_mm: i32,
}

/// Outside the site other terrain systems keep authority. Inside the site,
/// the lake bed has no walking support. Props are checked separately.
#[inline]
pub fn support(x: i32, z: i32) -> Option<Support> {
    if !SITE.contains(x, z) {
        return None;
    }
    if ARCH.contains(x, z) {
        return Some(Support {
            surface: Surface::Crossing,
            y_mm: deck_y(z),
        });
    }
    for slab in [TERRACE, PIER, FORECOURT, CAUSEWAY] {
        if slab.rect.contains(x, z) {
            return Some(Support {
                surface: slab.surface,
                y_mm: slab.top,
            });
        }
    }
    if x <= WATER.left || x >= WATER.right || z <= WATER.north || z >= WATER.south {
        return Some(Support {
            surface: Surface::Bank,
            y_mm: SHORE_Y,
        });
    }
    None
}

fn clears_disc(a: (i32, i32), b: (i32, i32), centre: (i32, i32), gap: i32) -> bool {
    crate::people_clear(a, b, centre, centre, gap)
}
impl Rect {
    // Separate the segment and the expanded footprint on the two
    // cardinal axes and the segment normal. Boundaries are closed.
    fn blocks(self, a: (i32, i32), b: (i32, i32), radius: i32) -> bool {
        let (left, right) = (
            self.left.saturating_sub(radius),
            self.right.saturating_add(radius),
        );
        let (north, south) = (
            self.north.saturating_sub(radius),
            self.south.saturating_add(radius),
        );
        if a.0.max(b.0) < left
            || a.0.min(b.0) > right
            || a.1.max(b.1) < north
            || a.1.min(b.1) > south
        {
            return false;
        }
        let inside = |p: (i32, i32)| p.0 >= left && p.0 <= right && p.1 >= north && p.1 <= south;
        if inside(a) {
            // An older position can be deeper than a single stride inside
            // a newly surveyed display. Permit gradual escape, including a
            // lateral exit when a curb blocks the shorter way. Neither axis
            // may head toward or cross the centre. A stationary query is
            // still obstructed. Normal moves can never enter this branch.
            let inward = |p: i32, q: i32, lo: i32, hi: i32| {
                let side = i64::from(p) * 2 - i64::from(lo) - i64::from(hi);
                side.signum() * (i64::from(q) - i64::from(p)) < 0
            };
            return a == b || inward(a.0, b.0, left, right) || inward(a.1, b.1, north, south);
        }
        if inside(b) {
            return true;
        }
        let (dx, dz) = (
            i64::from(b.0) - i64::from(a.0),
            i64::from(b.1) - i64::from(a.1),
        );
        let x = i64::from(a.0) * 2 - i64::from(left) - i64::from(right);
        let z = i64::from(a.1) * 2 - i64::from(north) - i64::from(south);
        (x * dz - z * dx).abs()
            <= (i64::from(right) - i64::from(left)) * dz.abs()
                + (i64::from(south) - i64::from(north)) * dx.abs()
    }
}

fn clear_point(x: i32, z: i32) -> bool {
    if !SITE.contains(x, z) {
        return true;
    }
    if ARCH.contains(x, z) && (x - X).abs() > WALK_HALF {
        return false;
    }
    support(x, z).is_some()
}

/// The same nine body samples must stay over a continuous union of dry
/// surfaces. The sweeps against solid fittings also include both ends.
fn clear_substep(from: (i32, i32), to: (i32, i32), radius: i32) -> bool {
    let (x, z) = to;
    if !SITE.contains(x, z) {
        return true;
    }
    let (Some(gap), Some(foot_gap)) = (
        radius.checked_add(PILE_RADIUS),
        radius.checked_add(RAIL_FOOT_RADIUS),
    ) else {
        return false;
    };
    if radius < 0
        || CURBS
            .iter()
            .chain(&SOLIDS)
            .any(|r| r.blocks(from, to, radius))
        || !fittings::clear(from, to, radius)
        || !grove::clear(from, to, radius)
        || !PIER_PILES.iter().all(|&c| clears_disc(from, to, c, gap))
        || !END_POSTS
            .iter()
            .all(|&c| clears_disc(from, to, c, foot_gap))
    {
        return false;
    }
    sweep::supported(from, to, radius)
}

pub fn walkable(x: i32, z: i32, radius: i32) -> bool {
    clear_substep((x, z), (x, z), radius)
}

/// Single fixed step including short lunges. Reject long-range placement here.
/// Region travel and passenger boarding have their own explicit placement.
pub fn constrain_step(from: (i32, i32), to: (i32, i32), radius: i32) -> (i32, i32) {
    constrain_with(from, to, radius, |_, _| true)
}

/// Check both the incremental slide and the chord actually published as
/// this tick's displacement. The caller supplies clearance against the
/// people already committed for this tick, in simulation order.
pub fn constrain_with(
    from: (i32, i32),
    to: (i32, i32),
    radius: i32,
    clear: impl Fn((i32, i32), (i32, i32)) -> bool,
) -> (i32, i32) {
    let length = to.0.abs_diff(from.0).max(to.1.abs_diff(from.1));
    if length > 8000 {
        return from;
    }
    let length = length as i32;
    let (dx, dz) = (to.0 - from.0, to.1 - from.1);
    let count = (length + SUBSTEP_MM - 1) / SUBSTEP_MM;
    let mut p = from;
    for i in 1..=count {
        let x = p.0 + (dx * i / count - dx * (i - 1) / count);
        let z = p.1 + (dz * i / count - dz * (i - 1) / count);
        if let Some(q) = [(x, z), (p.0, z), (x, p.1)].into_iter().find(|&q| {
            q != p
                && clear_substep(p, q, radius)
                && clear(p, q)
                && (p == from || (clear_substep(from, q, radius) && clear(from, q)))
        }) {
            p = q;
        }
    }
    p
}

/// The lagoon centreline leaves the full rotating hull clear of the span
/// and shore. The renderer uses the same fixed-point centres as riders.
pub fn skiff(progress_bps: u16) -> (i32, i32, i32) {
    let angle = (u32::from(progress_bps) * 65_536 / 10_000) as u16;
    (
        EAST_BOAT_X + cos_bps(angle) * 7_600 / 10_000,
        SKIFF_KEEL + SKIFF_FLOOR,
        EAST_BOAT_Z + sin_bps(angle) * 2_400 / 10_000,
    )
}

/// Tangent waiting rows keep eight places on the actual pavement.
pub const fn station(venue: u8, slot: u8) -> (i32, i32) {
    let n = (slot % 8) as i32;
    match venue {
        0 => (X - 9_700 + n * 980, Z + 9_450),
        1 => (X - 4_200 + n * 1_200, Z - 17_820),
        2 => (X + 10_600 + n * 1_440, Z + 9_700),
        3 => (
            X + if n % 2 == 0 { -16_200 } else { -11_800 },
            Z + 3_500 + (n / 2) * 1_000,
        ),
        _ => panic!("unknown West Lake venue"),
    }
}

pub const SOUTH_GATE_Z: i32 = ARCH_SOUTH + 2_750;
pub const NORTH_GATE_Z: i32 = ARCH_NORTH - 1_410;
pub const LANE: i32 = 850;
pub const BODY: i32 = 365;

/// Successive corners of the 0 → 1 → 2 → 3 → 0 circuit. Two opposing
/// lanes continue past both abutments. The west pier has its own curb cut.
/// Only a cursor needs persisting. No path search or allocation each tick.
pub fn waypoint(venue: u8, slot: u8, step: u8) -> Option<(i32, i32)> {
    let origin = station((venue + 3) % 4, slot);
    let dest = station(venue, slot);
    let north = (X - LANE, NORTH_GATE_Z);
    let south = (X + LANE, SOUTH_GATE_Z);
    let pier = PIER_X;
    let point = match (venue, step) {
        (1, 0) => (origin.0, SOUTH_GATE_Z),
        (1, 1) => (X - LANE, SOUTH_GATE_Z),
        (1, 2) => north,
        (1, 3) => (dest.0, Z - 15_550),
        (2, 0) => (origin.0, Z - 16_550),
        (2, 1) => (X + LANE, NORTH_GATE_Z),
        (2, 2) => south,
        (2, 3) => (X + 3_000, Z + 11_730),
        (2, 4) => (dest.0, Z + 11_730),
        (3, 0) => (origin.0, TOWARD_PIER_Z),
        (3, 1) => (pier + 900, TOWARD_PIER_Z),
        (3, 2) => (pier + 900, Z + 8_900),
        (3, 3) => (pier + 900, dest.1),
        (0, 0) => (pier - 900, origin.1),
        (0, 1) => (pier - 900, FROM_PIER_Z),
        (0, 2) => (dest.0, FROM_PIER_Z),
        (0, 3) | (1, 4) | (2, 5) | (3, 4) => dest,
        _ => return None,
    };
    Some(point)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linan_the_four_end_posts_extend_past_the_last_bridge_row() {
        for edge in [-1, 1] {
            for (end, outward) in [(ARCH.north, -1), (ARCH.south, 1)] {
                let post = (X + edge * (DECK_HALF + WALK_HALF) / 2, end);
                for r in [BODY, 400] {
                    let x = X + edge * (DECK_HALF - r - 25);
                    let near = (x, end + outward * (r + 12));
                    let far = (x, end + outward * (r + 265));
                    // All samples lie on the landing and clear the curb.
                    // The corner of the stone base projects onto that landing.
                    assert!(clear_point(near.0, near.1));
                    assert!(walkable(far.0, far.1, r));
                    assert!(!walkable(near.0, near.1, r));
                    assert!(clears_disc(
                        far,
                        constrain_step(far, near, r),
                        post,
                        r + 206
                    ));
                    assert_eq!(constrain_step(near, far, r), far);
                }
                assert!(walkable(X + edge * (WALK_HALF - 400), end, 400));
            }
        }
    }

    #[test]
    fn linan_sliding_past_a_pile_reserves_the_recorded_chord() {
        // The three incremental moves all clear the same iron collar.
        // The velocity exposed to the next actor, however, is the single
        // vector from the start to the last point of the slide.
        for (post, side) in [(PIER_PILES[0], 1), (PIER_PILES[1], -1)] {
            let at = |x, z| (post.0 + side * x, post.1 + z);
            for (radius, h) in [(400, 550), (BODY, 515)] {
                let a = at(150, h);
                let goal = at(510, h - 400);
                let old = at(510, h - 267);
                let pieces = [a, at(270, h), at(390, h - 133), old];
                assert!(pieces.windows(2).all(|w| clear_substep(w[0], w[1], radius)));
                assert!(!clears_disc(a, old, post, radius + PILE_RADIUS));
                let end = constrain_step(a, goal, radius);
                assert_ne!(end, a);
                assert!(
                    clears_disc(a, end, post, radius + PILE_RADIUS),
                    "{post:?} {end:?}"
                );
                assert!(walkable(end.0, end.1, radius));
            }
        }
    }

    #[test]
    fn linan_sliding_past_a_neighbour_keeps_the_same_fixed_step_separation() {
        let at = |x, z| (X + x, Z + z);
        let a = at(300, 720);
        let goal = at(750, 240);
        let neighbour = at(0, 0);
        let clear = |p, q| clears_disc(p, q, neighbour, BODY + 400 + 12);
        let old = [a, at(412, 720), at(525, 600), at(637, 480), at(750, 360)];
        assert!(old.windows(2).all(|w| clear(w[0], w[1])));
        assert!(!clear(a, old[4]));
        let end = constrain_with(a, goal, 400, clear);
        assert_ne!(end, a);
        assert!(clear(a, end), "{end:?}");
    }

    #[test]
    fn linan_one_stride_cannot_nick_the_inset_at_an_abutment() {
        for side in [-1, 1] {
            for (z, direction) in [(ARCH.north, 1), (ARCH.south, -1)] {
                for r in [BODY, 400] {
                    let at = |x, d| (X + side * (WALK_HALF - r + x), z + direction * (d - r));
                    let a = at(-6, 12);
                    let b = at(12, -6);
                    let mid = at(3, 3);
                    assert!(walkable(a.0, a.1, r) && walkable(b.0, b.1, r));
                    assert!(!walkable(mid.0, mid.1, r));
                    assert_ne!(constrain_step(a, b, r), b);
                    assert_ne!(constrain_step(b, a, r), a);
                    // Touching the inner edge at one instant is allowed.
                    let tangent = at(6, -12);
                    assert_eq!(constrain_step(a, tangent, r), tangent);
                    assert_eq!(constrain_step(tangent, a, r), a);
                }
            }
        }
    }

    #[test]
    fn deck_has_no_unmodelled_step_or_supported_water() {
        assert_eq!(section(SEGMENTS), (CAUSEWAY.rect.north, CAUSEWAY.top));
        assert_eq!(section(0), (FORECOURT.rect.south, FORECOURT.top));
        assert!(deck_y(Z - 2_550) > 3_200);
        for i in 0..SEGMENTS {
            let (z, y) = section(i);
            assert_eq!(y, deck_y(z));
            for dz in 0..=RUN {
                let top = deck_y(z + dz);
                assert!((top * RUN - (y * (RUN - dz) + section(i + 1).1 * dz)).abs() < RUN);
                assert!((top - deck_y(z + dz - 1)).abs() <= 1);
            }
        }
        assert!(support(X + 4_000, Z - 3_800).is_none());
        assert_eq!(
            support(1_849_839, 2_196_213).unwrap().surface,
            Surface::Crossing
        );
        assert!(!walkable(X, PAGODA_Z, BODY));
        assert!(!walkable(X + WALK_HALF - 100, Z, BODY));
        assert!(!walkable(X - 5_000, ARCH_SOUTH + 150, BODY));
    }

    #[test]
    fn linan_south_bank_displays_block_ordinary_steps_and_lunges() {
        // Approach from the occupied east-west lane, perpendicular to
        // the front of each visible display. Also try starting a dash.
        let mut reached = Vec::new();
        for (dx, dz) in [
            (-21_500, 15_180), // awning and counter
            (-16_500, 14_800), // west crates
            (-9_800, 15_300),  // parasols
            (8_600, 15_200),   // east crates
            (12_200, 15_800),  // roaster
            (17_500, 17_000),  // raised pavilion
        ] {
            for r in [BODY, 400] {
                let from = (X + dx, TOWARD_PIER_Z);
                let to = (from.0, Z + dz);
                assert!(walkable(from.0, from.1, r));
                let dash = constrain_step(from, to, r);
                let mut step = from;
                for _ in 0..120 {
                    step = constrain_step(step, (step.0, (step.1 + 38).min(to.1)), r);
                }
                if walkable(to.0, to.1, r) || dash == to || step == to {
                    reached.push((dx, dz, r));
                }
            }
        }
        assert!(reached.is_empty(), "walked through {reached:?}");
    }

    #[test]
    fn linan_tea_corner_does_not_let_the_body_cut_the_judges_table() {
        // The south lip extends 430 mm toward the lane from the centre.
        let at = (X + 6_940, Z + 10_645);
        for r in [BODY, 400] {
            assert!(!walkable(at.0, at.1 + r, r));
        }
    }

    #[test]
    fn linan_anyone_already_inside_a_plinth_can_leave_without_crossing_it() {
        // The default 36 mm stride cannot reach the rim in one tick.
        // Travelling further into the stand must never be a way out.
        for r in [BODY, 400] {
            let (x, z) = (BRAZIER.0 + 270, BRAZIER.1);
            let mut p = (x, z);
            for _ in 0..40 {
                let next = constrain_step(p, (p.0 + 36, z), r);
                assert_eq!(next.1, z);
                assert!(next.0 > p.0 && next.0 <= p.0 + 36);
                p = next;
            }
            assert!(walkable(p.0, p.1, r));
            assert_eq!(constrain_step((x, z), (x - 2_200, z), r), (x, z));
            assert!(constrain_step(p, (x, z), r).0 > BRAZIER.0 + 540 + r);
        }
    }

    #[test]
    fn every_venue_slot_and_waypoint_segment_clears_the_lake_and_fixtures() {
        for id in 0..8 {
            for venue in 0..4 {
                let mut a = station((venue + 3) % 4, id);
                let mut i = 0;
                while let Some(b) = waypoint(venue, id, i) {
                    let n = ((a.0 - b.0).abs() + (a.1 - b.1).abs()) / 14 + 1;
                    for t in 0..=n {
                        let x = a.0 + (b.0 - a.0) * t / n;
                        let z = a.1 + (b.1 - a.1) * t / n;
                        assert!(walkable(x, z, BODY), "{id} to {venue} leg {i} x {x} z {z}");
                    }
                    a = b;
                    i += 1;
                }
                assert_eq!(a, station(venue, id));
            }
        }
    }

    #[test]
    fn linan_west_skiff_docks_and_clears_the_north_and_south_landings() {
        let dock = (PIER_X, SKIFF_KEEL + SKIFF_FLOOR, BERTH_Z);
        assert_eq!(passenger_skiff(0), dock);
        assert_eq!(passage_y(BERTH_Z), dock.1);
        assert_eq!(passage_y(RETURN_Z), PIER.top);
        assert_eq!(passage_y(BERTH_Z + 880), SKIFF_KEEL + SKIFF_FLOOR + 64);
        let mut last = dock;
        for tick in 0..=PASSAGE_TICKS {
            let (x, y, z) = passenger_skiff(lap_progress(tick));
            let d = (x - last.0).pow(2) + (z - last.2).pow(2);
            assert!(d < 60 * 60, "{tick} {d}");
            // Full 2.7m half-length and 1m lateral sweep, any yaw.
            for slab in LANDINGS {
                let r = slab.rect;
                let dx = x - x.clamp(r.left, r.right);
                let dz = z - z.clamp(r.north, r.south);
                assert!(i64::from(dx).pow(2) + i64::from(dz).pow(2) > 2_930 * 2_930);
            }
            for (lx, lz) in WEST_STONE_LANTERNS {
                assert!((x - lx).pow(2) + (z - lz).pow(2) > 3_600 * 3_600);
            }
            last = (x, y, z);
        }
        assert_eq!(last, dock);
    }

    #[test]
    fn skiff_swept_radius_misses_banks_span_and_lantern() {
        // Bounding radius of the 2 m × 5.4 m skiff and sway allowance.
        for t in 0..10_000 {
            let (x, _, z) = skiff(t);
            assert!(x - 3_000 > ARCH.right && z + 3_000 < CAUSEWAY.rect.north);
            assert!(z - 3_000 > FORECOURT.rect.south && x + 3_000 < WATER.right);
            let dx = x - EAST_STONE_LANTERN.0;
            let dz = z - EAST_STONE_LANTERN.1;
            assert!(dx * dx + dz * dz > 3_800 * 3_800);
        }
    }

    #[test]
    fn linan_slide_requires_free_space_for_body_and_people_on_the_same_candidate() {
        let x = BRAZIER.0 + 540 + BODY;
        let z = BRAZIER.1 + 540 + BODY;
        let a = (x + 65, z - 75);
        let b = (x - 75, z + 65);
        let exit = (a.0, b.1);
        assert_eq!(constrain_step(a, b, BODY), exit);
        assert_eq!(constrain_with(a, b, BODY, |_, q| q != exit), a);
        assert_eq!(constrain_step(a, (i32::MIN, i32::MAX), BODY), a);
        // Changing the signs of the input or using negative map axes
        // cannot change a circular sweep.
        for s in [-1, 1] {
            for t in [-1, 1] {
                let q = (s * 70, t * 776);
                let p = (-q.0, q.1);
                assert!(!clears_disc(p, q, (0, 0), 777));
                assert!(clears_disc(p, q, (0, 0), 776));
            }
        }
    }

    #[test]
    fn linan_diagonal_step_cannot_cut_the_corner_of_the_brazier() {
        for r in [BODY, 400] {
            let x = BRAZIER.0 + 540 + r;
            let z = BRAZIER.1 + 540 + r;
            let a = (x + 65, z - 75);
            let b = (x - 75, z + 65);
            assert!(walkable(a.0, a.1, r) && walkable(b.0, b.1, r));
            assert!(!walkable(x - 5, z - 5, r));
            assert_ne!(constrain_step(a, b, r), b);
            assert_ne!(constrain_step(b, a, r), a);
            let free = (x - 54, z + 65);
            assert_eq!(constrain_step(a, free, r), free);
        }
    }

    #[test]
    fn linan_do_not_graze_a_pier_post_even_between_clear_endpoints() {
        let r = PIER.rect;
        for (x, side) in [(r.left + 255, 1), (r.right - 255, -1)] {
            for (z, end) in [(r.north + 300, 1), (r.south - 300, -1)] {
                let at = |p: i32, q: i32| (x + side * p, z + end * q);
                // The same chord is usable beside the southern arch. Both
                // ends clear the collar by >2 mm, the midpoint cuts it.
                for (radius, n, dz) in [(BODY, 486, 26), (400, 524, 24)] {
                    let a = at(215 - 58, n + dz);
                    let b = at(215 + 58, n - dz);
                    assert!(walkable(a.0, a.1, radius) && walkable(b.0, b.1, radius));
                    assert_ne!(constrain_step(a, b, radius), b);
                    assert_ne!(constrain_step(b, a, radius), a);
                    let chord = at(215, n + 11);
                    let clear = at(215, n + 32);
                    assert_eq!(constrain_step(chord, clear, radius), clear);
                    let old = at(215, 230);
                    assert!(!walkable(old.0, old.1, radius));
                    assert_eq!(constrain_step(old, at(185, 213), radius), old);
                    assert_eq!(constrain_step(old, at(284, 291), radius), at(284, 291));
                    assert_eq!(constrain_step(old, clear, radius), clear);
                }
            }
        }
    }

    #[test]
    fn swept_motion_keeps_a_body_on_the_bridge_and_slides_at_a_rail() {
        let p = constrain_step((X, Z), (X + 3_500, Z + 1_000), 400);
        assert!(p.0 <= X + WALK_HALF - 400);
        assert_eq!(p.1, Z + 1_000);
        assert!(!walkable(X + 5_000, Z + 9_400, 400)); // contest stall
        let a = (X + 3_000, Z + 9_400);
        assert!(walkable(a.0, a.1, 400));
        let b = constrain_step(a, (a.0, Z + 3_200), 400);
        assert!(b.1 > Z + 8_260 && b.1 < a.1);
    }
}
