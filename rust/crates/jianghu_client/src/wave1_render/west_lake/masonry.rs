//! Coping, stone flags and abutments in the same coordinate frame as
//! the bridge. Do not add a second walking height at the ends.
use super::*;

fn flags(b: &mut Batch, row: usize, x: (f32, f32), a: (f32, f32), c: (f32, f32), count: usize) {
    let width = (x.1 - x.0) / count as f32;
    let mut left = x.0;
    let stagger = if row.is_multiple_of(2) { 0. } else { 0.5 };
    let mut i = 0;
    while left < x.1 - 0.001 {
        let right = (x.0 + (i as f32 + 1. - stagger) * width).min(x.1);
        b.flag(
            [
                Vec3::new(left, a.1, a.0),
                Vec3::new(left, c.1, c.0),
                Vec3::new(right, c.1, c.0),
                Vec3::new(right, a.1, a.0),
            ],
            13 * row + i,
        );
        i += 1;
        left = right;
    }
}

pub(super) fn crown(b: &mut Batch, i: i32, a: (f32, f32), c: (f32, f32)) {
    let w = m(lake::DECK_HALF);
    let middle = (0.5 * (a.0 + c.0), 0.5 * (a.1 + c.1));
    for (j, (from, to)) in [(a, middle), (middle, c)].into_iter().enumerate() {
        flags(b, 2 * i as usize + j, (-w, w), from, to, 4);
    }
}

const APRON: i32 = 520;

// Cut the coarse surface back before laying the stone sill. It
// joins the boards or bridge exactly, with no coincident polygons.
pub(super) fn interior(s: lake::Slab) -> lake::Rect {
    let mut r = s.rect;
    match s.surface {
        lake::Surface::Causeway => r.north += APRON,
        lake::Surface::Forecourt => r.south -= APRON,
        _ => {}
    }
    r
}

pub(super) fn landings() -> (Batch, Batch) {
    let mut stone = Batch::default();
    let mut plinth = Batch::default();
    let w = m(lake::DECK_HALF);
    for (s, z, sign) in [
        (lake::FORECOURT, lake::ARCH_NORTH, -1.),
        (lake::CAUSEWAY, lake::ARCH_SOUTH, 1.),
    ] {
        let edge = m(z - lake::Z);
        let other = edge + sign * m(APRON);
        let (near, far) = (edge.min(other), edge.max(other));
        let (l, r) = (m(s.rect.left - lake::X), m(s.rect.right - lake::X));
        let h = m(s.top);
        let pier = lake::PIER.rect;
        let mut bounds = vec![l, -w, w, r];
        if sign > 0. {
            bounds.insert(1, m(pier.left - lake::X));
            bounds.insert(2, m(pier.right - lake::X));
        }
        for x in bounds.windows(2) {
            let n = ((x[1] - x[0]) / 1.62).round().max(1.) as usize;
            flags(&mut stone, 0, (x[0], x[1]), (near, h), (far, h), n);
        }
        stone.open_course(
            0.5 * (l + r),
            r - l,
            (near, h - m(s.thickness), h),
            (far, h - m(s.thickness), h),
            true,
        );
        // Buttress the outer spandrels. Keep the coping fully
        // under the masonry of the bridge. Only a submerged footing
        // extends beyond the surveyed walking surface.
        for side in [-1., 1.] {
            let inner = edge - sign * 0.89;
            let (a, b) = (edge.min(inner), edge.max(inner));
            let toe = m(lake::WATER_Y) - 0.033;
            plinth.course(
                side * (w - 0.04),
                0.63,
                (a, m(lake::BED_Y), toe),
                (b, m(lake::BED_Y), toe),
                true,
            );
            stone.course(
                side * (w - 0.18),
                0.36,
                (a, toe, h - 0.012),
                (b, toe, h - 0.012),
                true,
            );
        }
    }
    for r in lake::CURBS {
        let (l, d) = (m(r.left - lake::X), m(r.right - r.left));
        let (near, far) = (m(r.north - lake::Z), m(r.south - lake::Z));
        let h = m(lake::CAUSEWAY.top) + 0.18;
        let n = (d / 1.31).round() as usize;
        let stride = d / n as f32;
        for j in 0..n {
            let x = l + (j as f32 + 0.5) * stride;
            let width = stride - 0.006;
            stone.course(x, width, (near, h - 0.34, h), (far, h - 0.34, h), true);
        }
        // Mortar and a weathered toe continue down to the bed.
        plinth.course(
            l + d * 0.5,
            d,
            (near + 0.017, m(lake::BED_Y), h - 0.016),
            (far - 0.017, m(lake::BED_Y), h - 0.016),
            true,
        );
    }
    (stone, plinth)
}
