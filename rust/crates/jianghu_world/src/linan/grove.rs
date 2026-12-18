//! Trunks, exposed roots and cane clumps on the four banks. The soft
//! understory and overhead crowns do not occupy a pedestrian's lane.
use super::{WATER, X, Z};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Growth {
    Willow,
    Peach,
    Pine,
    Maple,
    WeepingWillow,
    Bamboo,
}

#[derive(Clone, Copy, Debug)]
pub struct Planting {
    pub growth: Growth,
    pub centre: (i32, i32),
    pub scale_permille: i32,
    pub yaw_mrad: i32,
    pub radius: i32,
}

use Growth::*;

const fn plant(growth: Growth, x: i32, z: i32, scale: i32, yaw: i32) -> Planting {
    // Horizontal reach at body height. The moving stands include a
    // root-pivot allowance for the strongest gust at shoulder height.
    let (mm, sway) = match growth {
        Willow => (375, 0),
        Peach => (485, 0),
        Pine | Maple => (355, 0),
        WeepingWillow => (945, 75),
        Bamboo => (1090, 105),
    };
    Planting {
        growth,
        centre: (X + x, Z + z),
        scale_permille: scale,
        yaw_mrad: yaw,
        radius: (mm * scale + 999) / 1000 + sway,
    }
}

// Keep the close trees in irregular groups with open sightlines to the
// forecourt and west pier. Coordinates are relative to the lake centre.
#[rustfmt::skip]
pub const BANK: [Planting;40] = [
    plant(Willow, -32_000, 24_300, 1440, 400),
    plant(Peach, -22_350, 25_150, 1040, 1200),
    plant(Willow, -14_500, 25_000, 1420, 2100),
    plant(Peach, -4_000, 26_000, 1040, 900),
    plant(Willow, 27_550, 24_100, 1480, 800),
    plant(Peach, 33_500, 23_700, 1060, 1900),
    plant(Willow, -28_000, -41_800, 1500, 600),
    plant(Peach, -18_500, -42_800, 1120, 2500),
    plant(Peach, 19_700, -44_250, 1090, 1100),
    plant(Willow, 26_850, -42_300, 1520, 2900),
    plant(Willow, -54_500, -6_000, 1560, 300),
    plant(Willow, 54_500, -6_000, 1540, 1700),
    plant(Pine, -42_000, -42_000, 1620, 500),
    plant(Maple, -29_350, -46_200, 1520, 1300),
    plant(Pine, -14_100, -47_650, 1640, 2200),
    plant(Pine, 15_400, -48_600, 1600, 800),
    plant(Maple, 31_400, -44_400, 1540, 1900),
    plant(Pine, 41_800, -42_600, 1640, 2700),
    plant(Maple, -53_500, -28_000, 1480, 1100),
    plant(Maple, 53_500, -29_350, 1500, 2400),
    plant(Pine, -56_000, 4_000, 1540, 200),
    plant(Pine, 56_000, 4_000, 1520, 1500),
    plant(WeepingWillow, -46_000, 23_400, 1180, 300),
    plant(WeepingWillow, -26_000, 24_800, 1120, 1600),
    plant(WeepingWillow, 24_000, 24_500, 1160, 2700),
    plant(WeepingWillow, 46_000, 23_500, 1200, 800),
    plant(WeepingWillow, -36_000, -48_000, 1280, 1100),
    plant(WeepingWillow, -15_700, -51_900, 1320, 2300),
    plant(WeepingWillow, 17_250, -52_000, 1300, 500),
    plant(WeepingWillow, 38_000, -48_000, 1260, 2900),
    plant(WeepingWillow, -62_000, -16_000, 1220, 1900),
    plant(WeepingWillow, 62_000, -16_000, 1220, 400),
    plant(Bamboo, -56_000, 26_000, 1180, 500),
    plant(Bamboo, -34_000, 34_000, 1220, 1400),
    plant(Bamboo, 34_000, 34_000, 1200, 2200),
    plant(Bamboo, 56_000, 26_000, 1180, 900),
    plant(Bamboo, -24_000, -48_000, 1250, 1700),
    plant(Bamboo, 24_000, -48_000, 1250, 2800),
    plant(Bamboo, -66_000, 4_000, 1240, 200),
    plant(Bamboo, 66_000, 4_000, 1240, 1600),
];

pub(super) fn clear(a: (i32, i32), b: (i32, i32), r: i32) -> bool {
    // Skip the entire stand on the busy paths over the water. Each
    // root disc lies wholly outside WATER, including its sway allowance.
    if a.0.min(b.0) >= WATER.left.saturating_add(r)
        && a.0.max(b.0) <= WATER.right.saturating_sub(r)
        && a.1.min(b.1) >= WATER.north.saturating_add(r)
        && a.1.max(b.1) <= WATER.south.saturating_sub(r)
    {
        return true;
    }
    BANK.iter().all(|t| {
        let gap = r.saturating_add(t.radius);
        let (x, z) = t.centre;
        x.abs_diff(x.clamp(a.0.min(b.0), a.0.max(b.0))) >= gap as u32
            || z.abs_diff(z.clamp(a.1.min(b.1), a.1.max(b.1))) >= gap as u32
            || super::clears_disc(a, b, t.centre, gap)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linan::{BODY, Surface, support, walkable};
    #[test]
    fn linan_every_trunk_stands_on_the_bank_and_has_a_swept_edge() {
        for (i, t) in BANK.iter().enumerate() {
            let (x, z) = t.centre;
            let r = t.radius;
            assert_eq!(support(x, z).unwrap().surface, Surface::Bank);
            assert!(
                x + r <= WATER.left
                    || x - r >= WATER.right
                    || z + r <= WATER.north
                    || z - r >= WATER.south,
                "{t:?}"
            );
            for other in &BANK[..i] {
                assert!(
                    super::super::clears_disc(
                        t.centre,
                        t.centre,
                        other.centre,
                        t.radius + other.radius + 800
                    ),
                    "{t:?} near {other:?}"
                );
            }
            for body in [BODY, 400] {
                assert!(!walkable(x, z, body), "{t:?}");
                // A chord can enter a root even if both endpoints clear it.
                let dz = r + body - 1;
                let a = (x - 69, z + dz);
                let b = (x + 69, z + dz);
                assert!(clear(a, a, body) && clear(b, b, body));
                assert!(!clear(a, b, body) && !clear(b, a, body));
            }
        }
    }
}
