//! Integer rotation operations with identical rounding in both combat solvers.
use super::{isqrt_u64, isqrt_u128};

pub const Q30_ONE: i32 = 1 << 30;
pub const QUAT_IDENTITY_Q30: [i32; 4] = [0, 0, 0, Q30_ONE];

/// Normalize [x, y, z, w] using the floor of the length and signed division
/// toward zero. The sum of the component squares must fit in an i128.
#[inline]
pub fn quat_normalize_q30(x: i128, y: i128, z: i128, w: i128) -> [i32; 4] {
    let sq = x * x + y * y + z * z + w * w;
    if sq == 0 {
        return QUAT_IDENTITY_Q30;
    }
    // Every absolute component is at most the floored length. For a u64
    // squared norm, the length fits in 32 bits and scaling needs at most 62.
    if sq <= u64::MAX as i128 {
        let norm = isqrt_u64(sq as u64) as i64;
        return [x, y, z, w].map(|v| (v as i64 * i64::from(Q30_ONE) / norm) as i32);
    }
    let norm = isqrt_u128(sq as u128) as i128;
    [x, y, z, w].map(|v| (v * i128::from(Q30_ONE) / norm) as i32)
}

/// Hamilton product. Round each complete component before normalizing.
#[inline]
pub fn quat_mul_q30(a: [i32; 4], b: [i32; 4]) -> [i32; 4] {
    let [ax, ay, az, aw] = a.map(i128::from);
    let [bx, by, bz, bw] = b.map(i128::from);
    let rx = (aw * bx + ax * bw + ay * bz - az * by) >> 30;
    let ry = (aw * by - ax * bz + ay * bw + az * bx) >> 30;
    let rz = (aw * bz + ax * by - ay * bx + az * bw) >> 30;
    let rw = (aw * bw - ax * bx - ay * by - az * bz) >> 30;
    quat_normalize_q30(rx, ry, rz, rw)
}

/// Conjugate of a Q30 unit quaternion.
#[inline]
pub const fn quat_conj_q30(q: [i32; 4]) -> [i32; 4] {
    [-q[0], -q[1], -q[2], q[3]]
}

/// Exponential map of a world rotation vector, in microradians.
/// Keep signed components until after scaling. Rounding a component to
/// a whole milliradian here used to stall the last part of a guard.
pub fn quat_from_rotvec_urad(v: [i64; 3]) -> [i32; 4] {
    let squared = v
        .into_iter()
        .map(|a| u128::from(a.unsigned_abs()).pow(2))
        .sum::<u128>();
    if squared == 0 {
        return QUAT_IDENTITY_Q30;
    }
    let one = i64::from(Q30_ONE);
    if squared < 50_000 * 50_000 {
        // At half angles below 0.025 rad keep the first correction
        // to cos(x) and sin(x)/x. The squared length fits in 32 bits.
        let k = squared as i64 * one;
        let sinc = one - k / 24_000_000_000_000;
        let w = one - k / 8_000_000_000_000;
        let [x, y, z] = v.map(|a| i128::from(a * sinc / 2_000_000));
        return quat_normalize_q30(x, y, z, i128::from(w));
    }
    // Keep eight fractional bits in the length used by both the
    // phase and the axis. This also keeps ordinary turns on u64.
    let len_q8 = if squared <= u128::from(u64::MAX >> 16) {
        i128::from(isqrt_u64((squared as u64) << 16))
    } else if squared <= u128::MAX >> 16 {
        isqrt_u128(squared << 16) as i128
    } else {
        (isqrt_u128(squared) << 8) as i128
    };
    let (sin, cos) = half_angle(len_q8);
    let [x, y, z] = v.map(|a| ((i128::from(a) * i128::from(sin)) << 8) / len_q8);
    quat_normalize_q30(x, y, z, i128::from(cos))
}

fn half_angle(len_q8: i128) -> (i64, i64) {
    // Reduce the half angle to [0, pi/4] before polynomial evaluation.
    // The first omitted terms are below one Q30 unit on this interval.
    const PI: i64 = 3_373_259_426;
    let angle = (((len_q8 << 21) / 1_000_000) % i128::from(2 * PI)) as i64;
    let half = angle.min(2 * PI - angle);
    let quadrant = half.min(PI - half);
    let x = quadrant.min(PI / 2 - quadrant);
    let one = i64::from(Q30_ONE);
    let z = (x * x) >> 30;
    let polynomial = |d: [i64; 5]| {
        let mut y = 0;
        for divisor in d {
            y = one / divisor - ((z * y) >> 30);
        }
        one - ((z * y) >> 30)
    };
    let s = (x * polynomial([39_916_800, 362_880, 5040, 120, 6])) >> 30;
    let c = polynomial([3_628_800, 40_320, 720, 24, 2]);
    let (s, c) = if quadrant > PI / 4 { (c, s) } else { (s, c) };
    (
        if angle > PI { -s } else { s },
        if half > PI / 2 { -c } else { c },
    )
}

/// Axis is a Q16 unit vector. Positive angles follow the right hand rule.
pub fn quat_from_axis_angle_mrad(axis: [i32; 3], angle: i32) -> [i32; 4] {
    let scale = i128::from(angle) * 1000;
    quat_from_rotvec_urad(axis.map(|v| (i128::from(v) * scale / 65_536) as i64))
}

/// Compose Ry(yaw) * Rx(pitch) * Rz(roll), in milliradians.
pub fn quat_from_yxz_mrad(yaw: i32, pitch: i32, roll: i32) -> [i32; 4] {
    let qy = quat_from_rotvec_urad([0, i64::from(yaw) * 1_000, 0]);
    let qx = quat_from_rotvec_urad([i64::from(pitch) * 1_000, 0, 0]);
    let qz = quat_from_rotvec_urad([0, 0, i64::from(roll) * 1_000]);
    quat_mul_q30(quat_mul_q30(qy, qx), qz)
}

/// Integrate one 60 Hz tick with world angular velocity in mrad/s.
/// The signed division is symmetric even for a slow reversal.
pub fn quat_integrate_omega(q: [i32; 4], omega_mrad_s: [i32; 3]) -> [i32; 4] {
    let step = omega_mrad_s.map(|w| i64::from(w) * 1000 / 60);
    if step == [0; 3] {
        return q;
    }
    quat_mul_q30(quat_from_rotvec_urad(step), q)
}

/// Shortest rotation from current to target in world space, returned
/// as a rotation vector in microradians and an angle in millidegrees.
/// Inputs are unit quaternions with the scalar component last.
pub fn quat_error_urad_and_mdeg(target: [i32; 4], current: [i32; 4]) -> ([i64; 3], i32) {
    let mut diff = quat_mul_q30(target, quat_conj_q30(current));
    if diff[3] < 0 {
        diff = diff.map(|v| -v);
    }
    let [x, y, z, w] = diff.map(i64::from);
    let s = isqrt_u64((x * x + y * y + z * z) as u64) as i64;
    if s == 0 {
        return ([0; 3], 0);
    }
    let one = i64::from(Q30_ONE);
    let (urad, mdeg) = if s < one / 100 {
        // The linear term 2 sin(theta/2) is within 0.34 microradians
        // here. A wrapped 16-bit heading can turn a tiny positive
        // rotation rounded down to zero into two whole revolutions.
        let urad = 2 * s * 1_000_000 / one;
        // Keep sub-millidegree motion below the display threshold.
        // Use the upper end of the integer square root interval and
        // the cubic correction to 2 asin(s) before truncating. This
        // avoids dropping a millidegree twice at a boundary.
        let hi = s + 1;
        let cube = (((hi * hi) >> 30) * hi) >> 30;
        let mdeg = (2 * hi + (cube + 2) / 3) * 180_000 / 3_373_259_426;
        (urad, mdeg)
    } else {
        // Work in the nearer octant. Half-angle reduction gives
        // t = tan(angle/4) in [0, sqrt(2)-1]. The first omitted
        // term in 4 atan(t) is below 0.08 microradians.
        let t = (s.min(w) << 30) / (one + s.max(w));
        let sq = (t * t) >> 30;
        let mut factor = one / 15;
        for divisor in [13, 11, 9, 7, 5, 3, 1] {
            factor = one / divisor - ((sq * factor) >> 30);
        }
        let angle = (((t * factor) >> 30) * 4_000_000 + one / 2) / one;
        let urad = if s > w { 3_141_593 - angle } else { angle };
        (urad, (urad * 180_000 + 1_570_796) / 3_141_593)
    };
    ([x, y, z].map(|v| v * urad / s), mdeg as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tiny_positive_and_negative_turns_settle_symmetrically() {
        for omega in [1, 7, 15, 59, 60, 61, 90, 240, 3000, 45_000, 180_000] {
            let step = |w| quat_integrate_omega(QUAT_IDENTITY_Q30, [w, 0, 0]);
            let pos = step(omega);
            let neg = step(-omega);
            assert!(pos[0] > 0);
            assert_eq!(neg, quat_conj_q30(pos));
            let want = i64::from(omega) * 1000 / 60;
            let ([dx, dy, dz], _) = quat_error_urad_and_mdeg(pos, QUAT_IDENTITY_Q30);
            assert!((want - dx).abs() <= 2);
            assert_eq!((dy, dz), (0, 0));
        }
    }

    #[test]
    fn world_step_acts_on_the_left_and_uses_an_exact_sixtieth() {
        let initial = quat_from_yxz_mrad(123, 287, -2937);
        assert_eq!(quat_integrate_omega(initial, [0; 3]), initial);
        let step = [31_200, 0, 0];
        let turn = quat_from_axis_angle_mrad([65_536, 0, 0], 520);
        let moved = quat_integrate_omega(initial, step);
        assert_eq!(moved, quat_mul_q30(turn, initial));
        assert_ne!(moved, quat_mul_q30(initial, turn));
        let back = quat_integrate_omega(moved, [-31_200, 0, 0]);
        assert_eq!(quat_error_urad_and_mdeg(back, initial), ([0; 3], 0));
    }

    #[test]
    fn exponential_and_short_arc_agree_on_both_sides_of_each_octant() {
        let unit = QUAT_IDENTITY_Q30;
        for size in [
            1, 49999, 50000, 50001, 785398, 1570796, 1570797, 2356194, 3141592,
        ] {
            let q = quat_from_rotvec_urad([0, 0, size]);
            let ([x, y, z], _) = quat_error_urad_and_mdeg(q, unit);
            assert_eq!((x, y), (0, 0));
            assert!(z.abs_diff(size) <= 2, "{size} {z}");
            assert_eq!(quat_conj_q30(q), quat_from_rotvec_urad([0, 0, -size]));
        }
        let wrap = quat_from_rotvec_urad([6_283_185, 0, 0]);
        assert_eq!(quat_error_urad_and_mdeg(wrap, unit), ([0; 3], 0));
        for v in [[i64::MIN; 3], [i64::MAX; 3], [i64::MIN, 0, 1]] {
            let q = quat_from_rotvec_urad(v);
            let norm = q.into_iter().map(|v| i64::from(v).pow(2)).sum::<i64>();
            assert!(norm.abs_diff(1 << 60) < (1 << 33));
        }
    }

    #[test]
    fn sub_quantum_errors_cannot_ask_for_two_revolutions() {
        for v in [1, 128, 4096, 8192, 16383, 16384, 65535, 1 << 20] {
            let target = quat_normalize_q30(v, 0, 0, i128::from(Q30_ONE));
            let (r, a) = quat_error_urad_and_mdeg(target, QUAT_IDENTITY_Q30);
            assert!((0..=112).contains(&a));
            assert_eq!(r[0], (2 * v * 1_000_000 / i128::from(Q30_ONE)) as i64);
            assert_eq!([r[1], r[2]], [0; 2]);
            assert_eq!(
                quat_error_urad_and_mdeg(target.map(|v| -v), QUAT_IDENTITY_Q30),
                (r, a)
            );
            assert_eq!(
                quat_error_urad_and_mdeg(QUAT_IDENTITY_Q30, target),
                (r.map(|v| -v), a)
            );
        }
    }

    #[test]
    fn rotation_error_takes_the_shorter_arc_in_both_hemispheres() {
        for [x, y, z, w] in [
            [0, 0, 0, 1],
            [0, 1, 0, 1],
            [0, 1, 0, 0],
            [1, 0, 0, -1],
            [-1, 1, -1, -1],
        ] {
            let q = quat_normalize_q30(x, y, z, w);
            assert_eq!(quat_error_urad_and_mdeg(q, q), ([0; 3], 0));
            let (v, a) = quat_error_urad_and_mdeg(q, QUAT_IDENTITY_Q30);
            assert!((0..=180_000).contains(&a), "{a}");
            let intended = match (x, y, z, w) {
                (0, 0, 0, _) => 0,
                (_, _, _, 0) => 180_000,
                (-1, 1, -1, _) => 120_000,
                _ => 90_000,
            };
            assert!(a.abs_diff(intended) < 50);
            for (point, amount) in [x, y, z].into_iter().zip(v) {
                assert_eq!(
                    point.signum() * if w < 0 { -1 } else { 1 },
                    i128::from(amount.signum())
                );
            }
        }
    }

    #[test]
    fn narrow_and_wide_rotations_match_signed_division_at_the_boundary() {
        let edge = 1i128 << 32;
        assert_eq!(quat_normalize_q30(0, 0, 0, 0), QUAT_IDENTITY_Q30);
        for size in [1, 17, 1 << 30, edge - 1, edge, edge + 1, 1 << 60] {
            for sign in [-1, 1] {
                let x = size * sign;
                for [y, z, w] in [[0, 0, 0], [1, -3, 2], [-size, size / 2, 1]] {
                    let length = (x * x + y * y + z * z + w * w).isqrt();
                    let expected = [x, y, z, w].map(|v| ((v << 30) / length) as i32);
                    assert_eq!(quat_normalize_q30(x, y, z, w), expected);
                }
            }
        }
    }

    #[test]
    fn hamilton_product_keeps_order_and_conjugate() {
        let x = [Q30_ONE, 0, 0, 0];
        let y = [0, Q30_ONE, 0, 0];
        let z = [0, 0, Q30_ONE, 0];
        assert_eq!(quat_mul_q30(x, y), z);
        assert_eq!(quat_mul_q30(y, x), quat_conj_q30(z));
        let q = quat_normalize_q30(-12_345, 67_890, 5_432, -357_113);
        assert_eq!(quat_mul_q30(q, quat_conj_q30(q)), QUAT_IDENTITY_Q30);
    }
}
