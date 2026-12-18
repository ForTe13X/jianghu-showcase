//! Keep the free boot outside the supporting one during a pivot.
//! Work relative to the ankles so comparisons retain precision away
//! from the origin. No change to either root, the floor or the clip.
use super::*;

// The HM08 boot is 311 mm long across its bottom ring and 140 mm
// wide at the welt. Approximate each with a short, rounded segment.
// Taper the ends less than half a width for diagonal approaches.
const WIDTH: f32 = 0.150;

fn core([heel, toe]: [Vec2; 2]) -> [Vec2; 2] {
    let along = (toe - heel).normalize_or_zero();
    [heel + 0.042 * along, toe - 0.044 * along]
}

fn gap(foot: [[Vec2; 2]; 2], n: Vec2) -> f32 {
    let [[a, b], [c, d]] = foot.map(|p| p.map(|x| x.dot(n)));
    a.min(b) - c.max(d)
}

fn separate(ends: [[Vec2; 2]; 2], hips: Vec2, ankles: Vec2, free: [bool; 2]) -> [Vec2; 2] {
    if !free[0] && !free[1] {
        return [Vec2::ZERO; 2];
    }
    let side = hips.normalize_or(Vec2::X);
    let mut foot = ends.map(core);
    // A hard reversal with both feet aloft can cross the shins
    // without touching either sole. Restore their order first.
    let lateral = ankles.dot(side);
    let uncross = if free == [true; 2] && lateral < 0. {
        side * (0.055 - lateral).min(0.39)
    } else {
        Vec2::ZERO
    };
    foot[0] = foot[0].map(|v| v + uncross);
    let [a, b] = foot;
    // Closest features are either endpoint to endpoint or an
    // endpoint against the other segment. When they intersect,
    // prefer the outside of the supporting leg on a near tie.
    let mut best = f32::NEG_INFINITY;
    let mut delta = Vec2::ZERO;
    'axes: for axis in [
        side,
        (a[1] - a[0]).perp(),
        (b[1] - b[0]).perp(),
        a[0] - b[0],
        a[0] - b[1],
        a[1] - b[0],
        a[1] - b[1],
    ] {
        let Some(n) = axis.try_normalize() else {
            continue;
        };
        for dir in [n, -n] {
            let g = gap(foot, dir);
            if g >= WIDTH {
                delta = Vec2::ZERO;
                break 'axes;
            }
            let score = g + 0.045 * side.dot(dir);
            if score > best {
                delta = (WIDTH - g) * dir;
                best = score;
            }
        }
    }
    let d = uncross + delta;
    match free {
        [true, true] => {
            let half = (d * 0.5).clamp_length_max(0.27);
            [half, -half]
        }
        [true, false] => [d.clamp_length_max(0.225), Vec2::ZERO],
        _ => [Vec2::ZERO, (-d).clamp_length_max(0.225)],
    }
}

pub(super) fn avoid(
    legs: [Leg; 2],
    mut targets: [(Vec3, Quat); 2],
    plants: &mut [Plant; 2],
    floor: Floor,
) -> [(Vec3, Quat); 2] {
    let free = plants.map(|p| p.last.is_some_and(|c| c.lift > 0.));
    if !free[0] && !free[1] {
        return targets;
    }
    let turns = [0, 1].map(|i| targets[i].1 * legs[i].rotations[2].inverse());
    let span = targets[0].0 - targets[1].0;
    let soles = [0, 1].map(|i| {
        let offset = if i == 0 { span } else { Vec3::ZERO };
        let leg = legs[i];
        leg.skin.ends().map(|p| offset + turns[i] * (p - leg.ankle))
    });
    let [[l0, l1], [r0, r1]] = soles;
    if l0.y.min(l1.y) > 0.15 + r0.y.max(r1.y) || r0.y.min(r1.y) > 0.15 + l0.y.max(l1.y) {
        return targets;
    }
    let shifts = separate(
        soles.map(|s| s.map(|v| v.xz())),
        (legs[0].hip - legs[1].hip).xz(),
        span.xz(),
        free,
    );
    let mut moves = [Vec3::ZERO; 2];
    for (i, dx) in shifts.into_iter().enumerate() {
        if dx.length_squared() < 1e-10 {
            continue;
        }
        let leg = legs[i];
        let planar = Vec3::new(dx.x, 0., dx.y);
        let proposed = targets[i].0 + planar;
        // A lateral step on a ramp changes height. Preserve the
        // measured clearance of the *whole* sole. Abandon the
        // displacement if it would carry the boot off the walkway.
        let mut old = f32::INFINITY;
        let mut new = f32::INFINITY;
        for v in leg.skin.vertices() {
            let rel = turns[i] * (v - leg.ankle);
            let (Some(a), Some(b)) = (floor.gap(targets[i].0 + rel), floor.gap(proposed + rel))
            else {
                return targets;
            };
            old = old.min(a);
            new = new.min(b);
        }
        moves[i] = planar + Vec3::Y * (old - new);
    }
    for (i, delta) in moves.into_iter().enumerate() {
        if delta != Vec3::ZERO
            && let Some(last) = &mut plants[i].last
        {
            targets[i].0 += delta;
            last.pivot += delta.xz();
        }
    }
    targets
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mm(x: i32, z: i32) -> Vec2 {
        Vec2::new(x as f32, z as f32) * 0.001
    }

    #[test]
    fn linan_pivot_keeps_weight_on_the_original_boot_and_clears_its_toe() {
        // Two walking turns. Once the pivot changes sides the other
        // boot has to pass over the *opposite* end of the footprint.
        for (sole, hips, ankles, loaded) in [
            (
                [
                    [mm(-58, -340), mm(-23, -31)],
                    [mm(-36, -149), mm(-346, -171)],
                ],
                mm(168, -147),
                mm(67, -105),
                1,
            ),
            (
                [
                    [mm(-422, -11), mm(-121, -84)],
                    [mm(-91, -41), mm(-398, -91)],
                ],
                mm(-52, -217),
                mm(-160, 23),
                0,
            ),
            (
                [[mm(54, -291), mm(147, 5)], [mm(-171, -139), mm(139, -117)]],
                mm(218, -50),
                mm(161, -68),
                1,
            ),
        ] {
            let shift = separate(sole, hips, ankles, [loaded != 0, loaded != 1]);
            assert_eq!(shift[loaded], Vec2::ZERO);
            let delta = shift[0] - shift[1];
            assert!(delta.length() < 0.225 && delta.dot(hips) > 0.);
            let moved = std::array::from_fn(|i| core(sole[i]).map(|p| p + shift[i]));
            assert!(gap(moved, delta.normalize()) >= WIDTH - 0.0001);
            // Reflect and exchange legs. The same foot keeps the load.
            let mirror = |v: Vec2| Vec2::new(-v.x, v.y);
            let reflected = separate(
                [sole[1].map(mirror), sole[0].map(mirror)],
                -mirror(hips),
                -mirror(ankles),
                [loaded == 0, loaded == 1],
            );
            for i in 0..2 {
                assert!(reflected[1 - i].distance(mirror(shift[i])) < 0.0001);
            }
        }
    }

    #[test]
    fn linan_free_legs_uncross_in_flight_without_moving_their_midpoint() {
        let hips = mm(210, 76);
        let ankles = mm(-196, -176);
        let sole = [[mm(21, -190), mm(10, 120)], [mm(121, 44), mm(405, 167)]];
        let [l, r] = separate(sole, hips, ankles, [true; 2]);
        assert_eq!(l, -r);
        assert!(l.length() <= 0.27);
        assert!((ankles + l - r).dot(hips.normalize()) >= 0.10);
        assert_eq!(separate(sole, hips, ankles, [false; 2]), [Vec2::ZERO; 2]);
    }

    #[test]
    fn linan_pair_preserves_ordinary_strides_and_handles_parallel_soles() {
        let foot = [mm(0, -100), mm(0, 211)];
        for w in [0, 50, 148, 155, 224, 310] {
            let across = mm(w, 0);
            let sole = [foot.map(|p| p + across), foot];
            let [left, right] = separate(sole, Vec2::X, across, [true, false]);
            assert_eq!(right, Vec2::ZERO);
            assert!(left.distance(Vec2::X * (WIDTH - across.x).max(0.)) < 0.0001);
        }
    }
}
