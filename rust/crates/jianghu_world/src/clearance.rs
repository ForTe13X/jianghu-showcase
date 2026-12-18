//! Relative motion of two circular footprints over a fixed step. The same
//! predicate governs the town, the lake and a stationary round obstacle.
type Point = (i32, i32);

/// Test the full paths a→b and c→d at equal times, in millimetres. Touching
/// is allowed. An old overlap may separate without first moving deeper.
pub fn people_clear(a: Point, b: Point, c: Point, d: Point, spacing: i32) -> bool {
    let relative = |p: Point, q: Point| {
        (
            i64::from(p.0) - i64::from(q.0),
            i64::from(p.1) - i64::from(q.1),
        )
    };
    let ((x, z), (u, w)) = (relative(a, c), relative(b, d));
    let gap = i64::from(spacing);
    if x.min(u) >= gap || x.max(u) <= -gap || z.min(w) >= gap || z.max(w) <= -gap {
        return true;
    }
    let (vx, vz) = (i128::from(u - x), i128::from(w - z));
    let (x, z) = (i128::from(x), i128::from(z));
    let limit = i128::from(gap).pow(2);
    let length = vx * vx + vz * vz;
    if length == 0 {
        return x * x + z * z >= limit;
    }
    let along = -(x * vx + z * vz);
    if along <= 0 {
        return true;
    }
    if along >= length {
        return (x + vx).pow(2) + (z + vz).pow(2) >= limit;
    }
    // In the interior the minimum squared distance is cross² / length.
    // Keep the fraction exact, including steps tangent by one millimetre.
    // An unrepresentable spacing times motion is outside the playable
    // world. Fail closed in that case, even on extreme external inputs.
    let cross = x * vz - z * vx;
    limit
        .checked_mul(length)
        .is_some_and(|bound| cross.saturating_mul(cross) >= bound)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn linan_relative_paths_are_symmetric_across_the_world_origin() {
        for x in [-1, 1] {
            for z in [-1, 1] {
                for offset in [0, 1_836_000] {
                    let t = |(a, b): (i32, i32)| (offset + x * a, offset + z * b);
                    for (n, ok) in [(764, false), (765, true), (766, true)] {
                        let [a, b, c, d] = [(-43, n), (60, n), (58, 0), (-48, 0)].map(t);
                        assert_eq!(people_clear(a, b, c, d, 765), ok);
                        assert_eq!(people_clear(c, d, a, b, 765), ok);
                        assert_eq!(people_clear(b, a, d, c, 765), ok);
                    }
                }
            }
        }
        let a = (i32::MAX, 1);
        let b = (i32::MIN, 1);
        assert!(!people_clear(a, b, b, a, 765));
        assert!(people_clear(a, a, b, b, 765));
    }
    #[test]
    fn linan_overlap_may_separate_but_may_not_travel_as_one_or_swap_sides() {
        let free = |x, y| people_clear((0, 0), (x, 0), (200, 0), (y, 0), 765);
        assert!(free(-3, 201));
        assert!(!free(300, -400));
        assert!(!free(2, 202));
        assert!(free(2, 203));
        assert!(!free(0, 200));
    }
}
