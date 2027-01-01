//! Shared fixed-step world contacts for the two courtyard prop solvers.
//! Each caller supplies its own floor, pillar layout and vertical bounce.

use jianghu_core::isqrt_u64;

/// Integer contacts in the 28 m courtyards. The four separated columns are
/// away from the walls. Body plus column radii are under 2 m.
pub struct CourtyardBounds {
    pub wall_limit_mm: i32,
    /// X, Z, radius and top height in millimetres.
    pub pillars_mm: [[i32; 4]; 4],
    pub min_bounce_mm_s: i32,
    pub bounce_percent: i32,
}

impl CourtyardBounds {
    /// Match the five support probes used by the prop tunnel audit.
    #[inline]
    pub fn support_height_mm(
        x: i32,
        z: i32,
        hx: i32,
        hz: i32,
        floor: impl Fn(i32, i32) -> i32,
    ) -> i32 {
        floor(x, z)
            .max(floor(x - hx, z - hz))
            .max(floor(x + hx, z - hz))
            .max(floor(x - hx, z + hz))
            .max(floor(x + hx, z + hz))
    }

    /// Project one intact body in wall, pillar, floor order. Return its grounded state.
    #[inline]
    pub fn project(
        &self,
        [x, y, z]: [&mut i32; 3],
        [vx, vy, vz]: [&mut i32; 3],
        [hx, hy, hz]: [i32; 3],
        floor: impl Fn(i32, i32) -> i32,
    ) -> bool {
        clamp_wall(x, vx, self.wall_limit_mm - hx);
        clamp_wall(z, vz, self.wall_limit_mm - hz);
        let radius = hx.max(hz);
        for &[cx, cz, r, top] in &self.pillars_mm {
            if *y - hy > top {
                continue;
            }
            let dx = i64::from(*x - cx);
            let dz = i64::from(*z - cz);
            let distance_sq = dx * dx + dz * dz;
            let span = r + radius;
            if distance_sq < i64::from(span) * i64::from(span) {
                separate_pillar([x, z], [vx, vz], [dx, dz], distance_sq, span);
            }
        }
        let min_y = Self::support_height_mm(*x, *z, hx, hz, floor) + hy;
        if *y > min_y {
            return false;
        }
        *y = min_y;
        if *vy < -self.min_bounce_mm_s {
            *vy = (-i64::from(*vy) * i64::from(self.bounce_percent) / 100) as i32;
        } else if *vy < 0 {
            *vy = 0;
        }
        *vx = (i64::from(*vx) * 88 / 100) as i32;
        *vz = (i64::from(*vz) * 88 / 100) as i32;
        true
    }
}

#[inline]
fn rebound(speed: i32) -> i32 {
    (-i64::from(speed) * 35 / 100) as i32
}

#[inline]
fn clamp_wall(pos: &mut i32, vel: &mut i32, limit: i32) {
    if *pos < -limit {
        *pos = -limit;
        if *vel < 0 {
            *vel = rebound(*vel);
        }
    } else if *pos > limit {
        *pos = limit;
        if *vel > 0 {
            *vel = rebound(*vel);
        }
    }
}

fn separate_pillar(
    [x, z]: [&mut i32; 2],
    [vx, vz]: [&mut i32; 2],
    [dx, dz]: [i64; 2],
    distance_sq: i64,
    span: i32,
) {
    if distance_sq == 0 {
        // There is no radial normal on the axis. Back out along the larger
        // incoming component. Ties use X and a stationary body exits toward +X.
        let (pos, speed) = if vx.unsigned_abs() >= vz.unsigned_abs() {
            (x, vx)
        } else {
            (z, vz)
        };
        *pos += if *speed > 0 { -span } else { span };
        *speed = rebound(*speed);
        return;
    }
    // Round each projected coordinate away from the axis. For a positive
    // numerator n, ceil(n / sqrt(d)) = 1 + floor(sqrt((n*n - 1) / d)).
    // Keeping d squared avoids huge steps when a short diagonal rounds down.
    let outward = |axis: i64| -> i32 {
        if axis == 0 {
            return 0;
        }
        let n = axis * i64::from(span);
        let magnitude = 1 + isqrt_u64(((n * n - 1) / distance_sq) as u64) as i32;
        axis.signum() as i32 * magnitude - axis as i32
    };
    *x += outward(dx);
    *z += outward(dz);

    // Reflect the inward component with e = 0.35. Divide once at the end
    // so truncation cannot increase the outgoing horizontal speed.
    let dot = i64::from(*vx) * dx + i64::from(*vz) * dz;
    if dot < 0 {
        let scale = distance_sq * 100;
        let reflect =
            |v: i32, axis: i64| ((i64::from(v) * scale - 135 * dot * axis) / scale) as i32;
        *vx = reflect(*vx, dx);
        *vz = reflect(*vz, dz);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagonal_projection_stops_on_the_outside_without_gaining_speed() {
        for r in [340, 480, 840] {
            let r2 = i64::from(r).pow(2);
            for dx in -32_i64..=32 {
                for dz in -32_i64..=32 {
                    let d2 = dx * dx + dz * dz;
                    let (mut x, mut z) = (dx as i32, dz as i32);
                    let (mut vx, mut vz) = (1379, -852);
                    separate_pillar([&mut x, &mut z], [&mut vx, &mut vz], [dx, dz], d2, r);
                    let final_sq = i64::from(x).pow(2) + i64::from(z).pow(2);
                    assert!((r2..i64::from(r + 2).pow(2)).contains(&final_sq));
                    assert!(
                        i64::from(vx).pow(2) + i64::from(vz).pow(2)
                            <= 1379_i64.pow(2) + 852_i64.pow(2)
                    );
                    if d2 > 0 && dx * 1379 - dz * 852 >= 0 {
                        assert_eq!([vx, vz], [1379, -852]);
                    }
                }
            }
        }
    }

    #[test]
    fn a_three_four_five_contact_is_exact_and_idempotent() {
        let bounds = CourtyardBounds {
            wall_limit_mm: 13_800,
            pillars_mm: [[600, -900, 320, 4800]; 4],
            min_bounce_mm_s: 650,
            bounce_percent: 25,
        };
        let (mut x, mut y, mut z) = (603, 400, -904);
        let (mut vx, mut vy, mut vz) = (-300, 0, 400);
        for _ in 0..2 {
            assert!(!bounds.project(
                [&mut x, &mut y, &mut z],
                [&mut vx, &mut vy, &mut vz],
                [140, 120, 180],
                |_, _| 0
            ));
            assert_eq!([x, y, z], [900, 400, -1300]);
            assert_eq!([vx, vy, vz], [105, 0, -140]);
        }
    }

    #[test]
    fn walls_correct_the_footprint_before_choosing_support_and_bounce() {
        for (threshold, percent, bounce) in [(550, 28, 168), (650, 25, 0)] {
            let bounds = CourtyardBounds {
                wall_limit_mm: 13_800,
                pillars_mm: [[600, -900, 320, 4800]; 4],
                min_bounce_mm_s: threshold,
                bounce_percent: percent,
            };
            let (mut x, mut y, mut z) = (-14_100, -50, 14_100);
            let (mut vx, mut vy, mut vz) = (-1000, -600, 1000);
            assert!(bounds.project(
                [&mut x, &mut y, &mut z],
                [&mut vx, &mut vy, &mut vz],
                [140, 120, 180],
                |x, z| if (x, z) == (-13_800, 13_440) { 240 } else { 0 }
            ));
            assert_eq!([x, y, z], [-13_660, 360, 13_620]);
            assert_eq!([vx, vy, vz], [308, bounce, -308]);
        }
    }
}
