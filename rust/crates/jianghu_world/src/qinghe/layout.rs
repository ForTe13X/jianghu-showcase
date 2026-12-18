//! Permanent shopfronts and the canal apron. Integer coordinates from occupied
//! mesh spans, in mm. All stalls are parallel to the road. The north curb looks
//! towards +Z, the canal curb towards -Z. No renderer-owned copy of the route.
use super::Footprint;
use crate::settlement::StallDef;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Furnishing {
    Feast,
    Tea,
    Breakfast,
    GateLamp,
    Lion,
    Cub,
    Silks,
    Cosmetics,
    HerbChest,
    Loom,
    Censer,
    Parasols,
    Banner,
    Dye,
    Roaster,
    Wok,
    Tureen,
    Produce,
    KilnRack,
    Judges,
    SpiceChest,
    Zither,
    Stand,
    Lathe,
}

#[derive(Clone, Copy, Debug)]
pub struct Pitch {
    pub piece: Furnishing,
    pub feet: Footprint,
    pub height: i32,
    pub quarter_turns: i8,
    /// Plan scale of the model. Retain the height of poles and furniture.
    pub span_bps: i32,
}

impl Pitch {
    const fn at(piece: Furnishing, x: i32, z: i32, hw: i32, hd: i32, height: i32) -> Self {
        Self {
            piece,
            feet: Footprint {
                centre: (x, z),
                half: (hw, hd),
            },
            height,
            quarter_turns: 0,
            span_bps: 10_000,
        }
    }

    const fn span(mut self, bps: i32) -> Self {
        self.span_bps = bps;
        self.feet.half = (
            (self.feet.half.0 * bps + 9_999) / 10_000,
            (self.feet.half.1 * bps + 9_999) / 10_000,
        );
        self
    }

    /// The pivot stays on the pole or axle. The occupied centre
    /// can differ from that placement.
    pub const fn footprint(self) -> Footprint {
        let mut p = self.feet;
        match self.piece {
            Furnishing::Produce => p.centre.0 += 356,
            Furnishing::Banner => {
                p.centre.1 += 240;
                p.half.1 += 240;
            }
            _ => {}
        }
        p
    }

    const fn north(self) -> Self {
        Self {
            quarter_turns: 2,
            ..self
        }
    }

    // Cloth starts just below a metre and overhangs the pole. Point
    // both banners over the apron and clear of the neighbouring stall.
    const fn over_apron(self) -> Self {
        Self {
            quarter_turns: -1,
            ..self
        }
    }
}

use Furnishing::*;

// Setback on both sides of the through lane. Nothing tall in the middle of
// the bridge mouth. Only the granite feet carry the high lantern arch.
pub const ARCH: (i32, i32) = (-4_400, 11_285);
// Arrivals step off on the land side of the arch. Leave the centre of
// the bridge open and the two display bays by the kiln free of roofs.
pub const WAYPOST: (i32, i32) = (ARCH.0 - 1_040, ARCH.1 - 520);
pub const ARCH_FEET: [Footprint; 2] = [
    Footprint {
        centre: (ARCH.0 - 2_300, ARCH.1),
        half: (440, 440),
    },
    Footprint {
        centre: (ARCH.0 + 2_300, ARCH.1),
        half: (440, 440),
    },
];

pub const WINE_FLAG: (i32, i32) = (-1_050, 2_880);
pub const BREAKFAST_FLAG: (i32, i32) = (9_958, 5_750);
pub const TEA_FLAG: (i32, i32) = (16_910, 5_725);
// Hung on the front beam of the tea awning, clear of the footway.
pub const TEA_SIGN: Footprint = Footprint {
    centre: (-10_400, 5_856),
    half: (1_100, 54),
};
pub const PLAQUE_BOTTOM: i32 = 2_290;
pub const PLAQUE_TOP: i32 = 3_030;
pub(super) const LAMP_EAVE: i32 = 2070;
pub(super) const LAMP_CAP: i32 = 3681;
pub const FLAG_OFFSET: i32 = 80;
pub const PITCHES: &[Pitch] = &[
    // North arcade. The feast and tea service occupy their own tables.
    Pitch::at(HerbChest, -15_550, 4_380, 980, 620, 2080),
    Pitch::at(Silks, -9_540, 1_640, 895, 290, 2088),
    Pitch::at(GateLamp, -7_472, 3_400, 330, 330, 3982),
    Pitch::at(Lion, -6_600, 1_850, 522, 655, 1953).north(),
    Pitch::at(Feast, -6_175, 3_800, 952, 810, 1221),
    Pitch::at(Cub, -2_200, 1_850, 522, 655, 1953).north(),
    Pitch::at(GateLamp, -980, 4_505, 330, 330, 3982),
    Pitch::at(Cosmetics, 3_200, 1_735, 1230, 706, 2419),
    Pitch::at(Breakfast, 8_000, 4_450, 1460, 943, 2537).north(),
    Pitch::at(Loom, 13_270, 2_380, 870, 720, 2390),
    Pitch::at(Tea, 16_405, 4_715, 850, 768, 1163),
    // Canal edge. A service gap separates the hearers from the arch.
    Pitch::at(Dye, -14_450, 10_730, 1230, 560, 2520).north(),
    Pitch::at(Roaster, -12_170, 10_595, 955, 590, 2170).north(),
    // The parasols stand on the 1.9 m apron between road and water.
    Pitch::at(Parasols, -9_610, 10_840, 1412, 1085, 2218)
        .span(8_300)
        .north(),
    Pitch::at(Banner, -7_580, 10_270, 340, 340, 4009).over_apron(),
    Pitch::at(Censer, -1_080, 10_540, 520, 520, 1761),
    Pitch::at(Banner, -160, 10_470, 340, 340, 4009).over_apron(),
    Pitch::at(Wok, 845, 10_650, 605, 430, 1500).north(),
    Pitch::at(Tureen, 1_990, 10_650, 470, 470, 1673).north(),
    // Produce cart shafts extend 1518 mm to the right; the box is offset
    // in collision so the extra space on the left stays walkable.
    Pitch::at(Produce, 3_430, 10_675, 1162, 600, 1060),
    Pitch::at(KilnRack, 6_205, 10_690, 1070, 390, 1930).north(),
    Pitch::at(Judges, 8_700, 10_665, 1150, 660, 1840).north(),
    Pitch::at(SpiceChest, 10_510, 10_495, 520, 400, 1020).north(),
    Pitch::at(Zither, 20_300, 10_700, 710, 340, 1650).north(),
    Pitch::at(Stand, 21_700, 10_665, 440, 440, 1880).north(),
    Pitch::at(Lathe, 23_215, 10_610, 810, 447, 1400).north(),
];

pub fn stall_posts(stall: &StallDef) -> [Footprint; 4] {
    let x = stall.half_w_mm * 92 / 100;
    let z = stall.half_d_mm * 88 / 100;
    [(-x, -z), (x, -z), (-x, z), (x, z)].map(|(dx, dz)| Footprint {
        centre: (stall.x_mm + dx, stall.z_mm + dz),
        half: (65, 65),
    })
}
