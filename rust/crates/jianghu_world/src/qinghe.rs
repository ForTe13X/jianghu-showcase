//! Qinghe confectionery on the north arcade of Long Street. Millimetres,
//! +Z towards the customer. The props, work position and interaction volume
//! use this one layout. The existing street and its buildings remain authoritative.

mod collision;
pub mod layout;
pub use crate::people_clear;
pub(crate) use collision::StreetGeometry;
pub use collision::on_market;

pub const X: i32 = 18_600;
pub const Z: i32 = 5_400;
pub const WORK_Z: i32 = Z - 726;
pub const WORK: (i32, i32) = (X, WORK_Z);
pub const EXIT_X: i32 = X + 1_570;
// Public circulation along the north bank passes below the wine stalls.
// The yards behind the shopfronts, including the inn, have distinct
// encounters. Acquisition uses this area, never the camera or order state.
pub fn wine_court(x: i32, z: i32) -> bool {
    (-11_600..=6_900).contains(&x) && (-10_500..=6_240).contains(&z)
}

pub const STREET_Z: i32 = 7_310;

pub fn cross_street(x: i32) -> i32 {
    if x < 0 { -13_100 } else { 20_485 }
}

/// Enter the crowd solver before entering Long Street. Two people may
/// already be less than a body width apart when the first one reaches
/// the arcade. Keep the back alleys and both bridgeheads in the queue.
pub fn traffic_area(x: i32, z: i32) -> bool {
    in_traffic_corridor((x, z), (x, z), 0)
}

/// Include each approach and a caller-supplied body width on both
/// banks. The path envelope admits someone entering on this very tick.
pub fn in_traffic_corridor(a: (i32, i32), b: (i32, i32), margin: i32) -> bool {
    let overlaps = |(left, right, north, south): (i32, i32, i32, i32)| {
        a.0.min(b.0) <= right + margin
            && a.0.max(b.0) >= left - margin
            && a.1.min(b.1) <= south + margin
            && a.1.max(b.1) >= north - margin
    };
    overlaps((-18_800, 29_800, -1_000, 14_100))
        || overlaps((-7_000, -1_800, 11_000, 22_250))
        || [-1, 1].into_iter().any(|bank| {
            let x = cross_street(bank);
            overlaps((x - 1_850, x + 1_850, -15_000, 2_100))
        })
}
pub const WINE_POSTS: [(i32, i32); 5] = [
    (540, 5_915),
    (1_110, 3_255),
    (4_065, 5_770),
    (6_510, 5_880),
    (-8_450, 5_875),
];

// Keep the lantern at the corner of the cart, clear of the staff entrance.
pub const LANTERN: (i32, i32) = (X + 2_665, 5_220);

pub const CART: (i32, i32) = (22_050, 3_850);
pub const CART_HEIGHT: i32 = 1_390;

/// The axle is the origin. The shafts project east of the wheels.
pub const fn cart_floor((x, z): (i32, i32)) -> Footprint {
    Footprint {
        centre: (x + 516, z),
        half: (1_476, 800),
    }
}
pub const FACE_STREET: u16 = 16_384;
pub const FACE_SHELF: u16 = 49_152;
pub const PREP: (i32, i32) = (X + 524, SHELF.centre.1 + SHELF.half.1 + 440);

/// A customer coming up from the street may interrupt shelf work.
/// No sight through the back of the shop, the roof or a building wall.
pub fn approaches_counter(x: i32, z: i32) -> bool {
    (X - 2_980..=X + 2_980).contains(&x) && (Z + TABLE_HALF.1..=STREET_Z + 980).contains(&z)
}

// Flat bearing plane. The lacquer, tray and pastry case meet here.
pub const TABLE_TOP: i32 = 817;
pub const TABLE_HALF: (i32, i32) = (850, 343);
pub const CASE_X: i32 = X - 264;
pub const CASE_Z: i32 = Z - 54;
pub const CASE_TOP: i32 = 1_012;
pub const CASE_HALF: (i32, i32) = (286, 286);
pub const PLATE_X: i32 = X - 190;
pub const PLATE_START: i32 = Z - 215;
pub const PLATE_END: i32 = Z + 28;
pub const CUSTOMER: (i32, i32) = (X, Z + TABLE_HALF.1 + 406);
pub const PLATE_HEIGHT: i32 = 32;
pub const PLATE_HALF: (i32, i32) = (93, 93);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Footprint {
    pub centre: (i32, i32),
    pub half: (i32, i32),
}

pub const TABLE: Footprint = Footprint {
    centre: (X, Z),
    half: TABLE_HALF,
};
pub const SHELF: Footprint = Footprint {
    centre: (X, 3_490),
    half: (1_330, 326),
};
pub const SIDE: Footprint = Footprint {
    centre: (X - 1_240, 4_475),
    half: (90, 659),
};
// Shelter and weighing desk face north from the south side of the
// street. Use the board's feet, not its overhanging roof, as its solid.
// Measured against the two original M95 assets in the shop's units.
pub const BOARD: Footprint = Footprint {
    centre: (12_450, 10_640),
    half: (1180, 390),
};
pub const SCALES: Footprint = Footprint {
    centre: (14_820, 10_640),
    half: (960, 450),
};
pub const SOLIDS: [Footprint; 5] = [TABLE, SHELF, SIDE, BOARD, SCALES];

pub fn long_street(x: i32, z: i32) -> bool {
    (-10_400..=24_500).contains(&x) && (5_743..=10_150).contains(&z) && !wine_court(x, z)
}

// A shared lane separates the arcade from the canal side. The order in
// each row is the order of arrival, not the order along the kerb.
#[derive(Clone, Copy)]
pub struct WaitingPlaces {
    arcade: [i32; 6],
    canal: [i32; 6],
}

impl WaitingPlaces {
    const fn paired(x: [i32; 6]) -> Self {
        Self {
            arcade: x,
            canal: x,
        }
    }

    pub fn at(self, slot: u8) -> (i32, i32) {
        let i = usize::from(slot % 12);
        if i < 6 {
            (self.arcade[i], 6_455)
        } else {
            (self.canal[i - 6], 9_162)
        }
    }
}

// The south side must clear the parasols and the three Hongqiao lanes.
// Mirroring the north row would put a guest on a fixture or in a doorway.
pub const WINE_GUESTS: WaitingPlaces = WaitingPlaces {
    arcade: [-6_148, -7_330, -4_935, -3_021, -1_616, -9_662],
    canal: [-6_148, -7_330, -11_680, -2_850, -1_616, -272],
};
pub const BREAKFAST_GUESTS: WaitingPlaces =
    WaitingPlaces::paired([7_431, 8_660, 5_830, 3_165, 1_863, 4_650]);
pub const TEA_GUESTS: WaitingPlaces =
    WaitingPlaces::paired([15_845, 14_615, 13_420, 12_246, 11_075, 9_900]);

// The middle bay is for ordering, stepping back and carrying a plate.
// The shop's east door and the adjacent teahouse need their own space.
const CAKE_GUESTS: WaitingPlaces =
    WaitingPlaces::paired([17_040, 21_105, 22_275, 23_460, 24_640, 25_820]);

pub fn market_slot(slot: u8) -> (i32, i32) {
    CAKE_GUESTS.at(slot)
}

/// The gap at the side is the staff access. A customer can only order from
/// the street side and within arm's length of the counter.
pub fn at_counter(x: i32, z: i32) -> bool {
    (X - 710..=X + 710).contains(&x) && (Z + TABLE_HALF.1..=Z + 1_416).contains(&z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settlement::{PropKind, SettlementScene};
    use jianghu_core::RngService;

    #[test]
    fn qinghe_waiting_areas_share_the_lane_without_sharing_a_place() {
        let mut guests = Vec::new();
        for group in [WINE_GUESTS, BREAKFAST_GUESTS, TEA_GUESTS, CAKE_GUESTS] {
            for i in 0..12 {
                let p = group.at(i);
                for &q in &guests {
                    assert!(
                        people_clear(p, p, q, q, 1150),
                        "shared waiting place {p:?} {q:?}"
                    );
                }
                for post in WINE_POSTS {
                    assert!(
                        people_clear(p, p, post, post, 850),
                        "occupied post {p:?} {post:?}"
                    );
                }
                assert!((p.1 - STREET_Z).abs() >= 760);
                assert!((p.1 - 8_215).abs() >= 760);
                assert!((p.0 - X).abs() >= 1_450 && (p.0 - EXIT_X).abs() >= 900);
                // A customer coming off the bridge needs all three lanes.
                assert!(p.1 < 8_215 || (p.0 - layout::ARCH.0).abs() >= 1_510);
                guests.push(p);
            }
        }
        assert_eq!(guests.len(), 48);
        for seed in [42, 1, 817, 5300, 6700] {
            let scene = SettlementScene::build_qinghe(&mut RngService::new(seed));
            for &p in &guests {
                assert!(
                    scene.market_clear((p.0, STREET_Z), p, 500, 0),
                    "access {p:?} seed {seed}"
                );
                let (mut x, mut z) = p;
                scene.resolve_circle_collision(&mut x, &mut z, 500, false);
                assert_eq!((x, z), p, "station moved at seed {seed}");
            }
        }
    }

    #[test]
    fn qinghe_plate_rests_on_lacquer_for_the_entire_slide() {
        assert_eq!(CASE_TOP - TABLE_TOP, 195);
        for z in PLATE_START..=PLATE_END {
            assert!((PLATE_X - CASE_X).abs() + PLATE_HALF.0 <= CASE_HALF.0);
            assert!((z - CASE_Z).abs() + PLATE_HALF.1 <= CASE_HALF.1);
        }
        assert!(at_counter(X, 6_450));
        assert!(!at_counter(X, WORK_Z));
        assert!(!at_counter(EXIT_X, Z));
    }

    #[test]
    fn qinghe_shift_has_an_entrance_and_counter_keeps_the_through_lane_clear() {
        for seed in [1, 42, 817] {
            let s = SettlementScene::build_qinghe(&mut RngService::new(seed));
            assert!(
                s.props
                    .iter()
                    .any(|p| p.kind == PropKind::MerchantCart && (p.x_mm, p.z_mm) == CART)
            );
            let resolve = |mut x, mut z, r, f| {
                s.resolve_circle_collision_at_floor(&mut x, &mut z, r, false, f, None);
                (x, z)
            };
            assert!(
                s.props
                    .iter()
                    .any(|p| p.kind == PropKind::StreetLantern && (p.x_mm, p.z_mm) == LANTERN)
            );
            for (x, z) in WINE_POSTS {
                assert!(wine_court(x, z));
                assert_eq!(resolve(x, z, 360, 0), (x, z), "wine post {x},{z}");
            }
            for x in (-4300..=EXIT_X).step_by(20) {
                assert_eq!(resolve(x, STREET_Z, 400, 0), (x, STREET_Z), "road at {x}");
                assert!(!wine_court(x, STREET_Z));
            }
            for item in [BOARD, SCALES] {
                let (x, z) = item.centre;
                let north = z - item.half.1;
                assert_eq!(resolve(x, north - 100, 400, 0), (x, north - 400));
                assert_eq!(resolve(x, north - 100, 400, 1), (x, north - 100));
                for xx in (x - item.half.0..=x + item.half.0).step_by(80) {
                    let zz = north - 535;
                    assert_eq!(resolve(xx, zz, 400, 0), (xx, zz), "approach {xx},{zz}");
                }
            }
            for x in (10_800..=16_300).step_by(40) {
                assert_eq!(resolve(x, 9_200, 400, 0), (x, 9_200));
            }
            assert!(long_street(CUSTOMER.0, CUSTOMER.1));
            assert!(!long_street(540, 5460));
            for k in 0..12 {
                let (x, z) = market_slot(k);
                assert_eq!(resolve(x, z, 360, 0), (x, z), "guest slot {k}");
            }
            assert_eq!(resolve(X, Z, 400, 1), (X, Z));
            assert_eq!(
                resolve(X, Z + TABLE_HALF.1 + 100, 400, 0),
                (X, Z + TABLE_HALF.1 + 400)
            );
            assert_eq!(
                resolve(X, Z - TABLE_HALF.1 - 100, 360, 0),
                (X, Z - TABLE_HALF.1 - 360)
            );
            for x in (X..=EXIT_X).step_by(20) {
                assert_eq!(
                    resolve(x, WORK_Z, 360, 0),
                    (x, WORK_Z),
                    "staff entrance {x}"
                );
            }
            for z in (WORK_Z..=6600).step_by(20) {
                assert_eq!(
                    resolve(EXIT_X, z, 360, 0),
                    (EXIT_X, z),
                    "east of counter at {z}"
                );
            }
            for x in (X - 1900..=EXIT_X).step_by(25) {
                for z in [6_450, 7_400, 8_300] {
                    assert_eq!(resolve(x, z, 400, 0), (x, z), "street at {x},{z}");
                }
            }
        }
    }
}
