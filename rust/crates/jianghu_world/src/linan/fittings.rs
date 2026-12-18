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
        }
    }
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
    Fitting::on(Pagoda, FORECOURT, (X, PAGODA_Z), (6400, 6400), 0, 1180),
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
