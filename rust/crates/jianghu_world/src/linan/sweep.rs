//! Horizontal support for one body sample. Closed slabs can meet at
//! a seam. Even a fraction of a millimetre of open water between them
//! breaks the walking path. The rail inset applies on both abutments.
use super::{ARCH, LANDINGS, Rect, SUBSTEP_MM, WALK_HALF, WATER, X, clear_point};

type Point = (i32, i32);

/// Clip each axis in the same parameter, measured in units of
/// 1 / (max(1, |dx|) * max(1, |dz|)). Both deltas are bounded by the
/// 8 m step limit. No division, rounding, per-mm march or heap storage.
fn covered(a: Point, b: Point) -> bool {
    if a == b {
        return clear_point(b.0, b.1);
    }
    if a.0.max(b.0) <= WATER.left
        || a.0.min(b.0) >= WATER.right
        || a.1.max(b.1) <= WATER.north
        || a.1.min(b.1) >= WATER.south
    {
        return true;
    }
    // Preserve one-substep recovery for an old point off the walk.
    if !clear_point(a.0, a.1) {
        return a.0.abs_diff(b.0).max(a.1.abs_diff(b.1)) <= SUBSTEP_MM as u32
            && clear_point(b.0, b.1);
    }

    let dx = i64::from(b.0) - i64::from(a.0);
    let dz = i64::from(b.1) - i64::from(a.1);
    let span = dx.abs().max(1) * dz.abs().max(1);
    let clip = |rect: Rect| {
        let (mut first, mut last) = (0, span);
        for (p, delta, min, max, scale) in [
            (a.0, dx, rect.left, rect.right, dz.abs().max(1)),
            (a.1, dz, rect.north, rect.south, dx.abs().max(1)),
        ] {
            if delta == 0 {
                if !(min..=max).contains(&p) {
                    return None;
                }
                continue;
            }
            let unit = delta.signum() * scale;
            let u = (i64::from(min) - i64::from(p)) * unit;
            let v = (i64::from(max) - i64::from(p)) * unit;
            first = first.max(u.min(v));
            last = last.min(u.max(v));
            if first > last {
                return None;
            }
        }
        Some((first, last))
    };
    let Some((mut reached, finish)) = clip(WATER) else {
        return true;
    };
    if reached == finish {
        return true;
    }
    let arch = clip(ARCH);
    if let Some((enter, exit)) = arch {
        // ARCH has priority at either shared edge, even at a single
        // instant. A crossing may touch the inside of the rail.
        let inside = |t: i64| {
            let x = (i64::from(a.0) - i64::from(X)) * span + t * dx;
            x.abs() <= i64::from(WALK_HALF) * span
        };
        if !inside(enter) || !inside(exit) {
            return false;
        }
    }

    let mut intervals = [(0, 0); LANDINGS.len() + 1];
    let mut count = 0;
    for (start, end) in arch
        .into_iter()
        .chain(LANDINGS.iter().filter_map(|s| clip(s.rect)))
    {
        if start <= reached && finish <= end {
            return true;
        }
        intervals[count] = (start, end);
        count += 1;
    }
    intervals[..count].sort_unstable();
    for &(start, end) in &intervals[..count] {
        if start > reached {
            return false;
        }
        reached = reached.max(end);
    }
    reached >= finish
}

pub(super) fn supported(a: Point, b: Point, radius: i32) -> bool {
    // Most steps stay on one face. Its convexity proves support
    // for all nine sample rays at once. Keep the shared end rows of
    // the arch out of the slab shortcut.
    let left = a.0.min(b.0).saturating_sub(radius);
    let right = a.0.max(b.0).saturating_add(radius);
    let north = a.1.min(b.1).saturating_sub(radius);
    let south = a.1.max(b.1).saturating_add(radius);
    if left >= X - WALK_HALF && right <= X + WALK_HALF && north >= ARCH.north && south <= ARCH.south
    {
        return true;
    }
    if (south < ARCH.north || north > ARCH.south || right < ARCH.left || left > ARCH.right)
        && LANDINGS
            .iter()
            .any(|s| s.rect.contains(left, north) && s.rect.contains(right, south))
    {
        return true;
    }
    [0, -radius, radius].into_iter().all(|x| {
        [0, -radius, radius].into_iter().all(|z| {
            let point = |p: Point| (p.0.saturating_add(x), p.1.saturating_add(z));
            covered(point(a), point(b))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linan::{CAUSEWAY, FORECOURT, PIER, TERRACE, Z};

    #[test]
    fn linan_support_joins_at_stone_and_rejects_open_water_between_dry_ends() {
        // The interval may begin on the bank, end on a slab and
        // contain water even when the two endpoints have support.
        let at = (WATER.left - 300, CAUSEWAY.rect.north + 580);
        let dry = (WATER.left + 600, at.1);
        let land = (at.0, CAUSEWAY.rect.north - 370);
        assert!(covered(at, dry) && covered(dry, at));
        assert!(!covered(land, dry) && !covered(dry, land));
        let across = (X, FORECOURT.rect.south + 3_700);
        let high = (X, FORECOURT.rect.south - 3_200);
        assert!(covered(across, high));
        assert!(covered(high, across));
        assert!(covered((X + WALK_HALF, Z), (X + WALK_HALF, Z + 8000)));
        let inner = (X - 14_000, PIER.rect.south - 4_900);
        assert!(covered(inner, (inner.0, PIER.rect.south + 1_000)));
        assert!(covered(
            (TERRACE.rect.right, WATER.south - 4_000),
            (TERRACE.rect.right, WATER.south + 1_000)
        ));
    }

    #[test]
    fn linan_support_acceptance_agrees_with_independent_samples_across_seams() {
        for (x, z) in [
            (WATER.left, CAUSEWAY.rect.north),
            (X + WALK_HALF, ARCH.north),
            (X - WALK_HALF, ARCH.south),
            (X + WALK_HALF, ARCH.south),
            (PIER.rect.left, PIER.rect.south),
            (PIER.rect.right, PIER.rect.south),
            (TERRACE.rect.left, CAUSEWAY.rect.south),
            (TERRACE.rect.right, WATER.south),
        ] {
            for u in -3..=3 {
                for v in -3..=3 {
                    let a = (x + u * 20, z + v * 20);
                    if !clear_point(a.0, a.1) {
                        continue;
                    }
                    for dx in -4..=4 {
                        for dz in -4..=4 {
                            let b = (a.0 + dx * 20, a.1 + dz * 20);
                            let allowed = covered(a, b);
                            if allowed {
                                for i in 0..=20 {
                                    assert!(
                                        clear_point(a.0 + i * dx, a.1 + i * dz),
                                        "{a:?} → {b:?} at {i}"
                                    );
                                }
                                assert!(covered(b, a));
                            }
                        }
                    }
                }
            }
        }
    }
}
