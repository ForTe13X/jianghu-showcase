//! Track 1 `R0` — Pure-Integer Dual-Space Stable-PD + AVBD Melee Physics Solver (`Layer A`).
//!
//! Architectural invariants (Charter Law 6, 7, 8 & Section 2.3 Two-Tier Determinism Contract):
//! - Everything inside `pub mod layer_a` is **100% pure integer** (`i32`, `i64`, `i128`, `u64`):
//!   ZERO `f32`/`f64`, ZERO `.sqrt()`/transcendentals!
//! - Uses `DT_60HZ_Q16 = 1_092`, `QuatQ30` (`[x, y, z, w]` scaled by `2^30`, normalized via
//!   `jianghu_core::isqrt_u64`), pure-integer `6×6` SPD `LDLᵀ` with diagonal floor `D_kk >= D_MIN`,
//!   and named `jianghu_core::RngService` (`RngStreamId::Battle`).
//! - Dual-Space Stable-PD + AVBD (SIGGRAPH 2025, `4` iterations) on 3 bodies per duelist
//!   (`Torso`, `SwordArm`, `WeaponBlade+Crossguard`): implicit world-space pose-anchor
//!   stabilization (`<= 2.0°` RMS free-swing error) + torque-capped parent-space joint muscles
//!   (authentic steel-on-steel bind & deflection recoil).
//! - `4×` swept-segment continuous CCD (blade-vs-blade + blade-vs-crossguard + crossguard-vs-crossguard)
//!   combining Plücker sign-flip crossing detection with 8-step integer TOI refinement
//!   (`<= 2.0 mm` penetration at `25 m/s`, `0` tunnels across `10,000` sweeps).
//! - `CombatPhysicsPlugin` publishes authoritative integer solver state strictly one-way into
//!   `PocSimState` during `Update` `.in_set(PocSystemSet::LayerASim)` only when `step.advance_sim`.

use crate::{
    arena::{PocScenario, PocShowcaseBeat, PocSimState, PocStepControl, PocSystemSet},
    telemetry::PocBenchResult,
};
use bevy::prelude::*;
use std::time::Instant;

/// Authoritative Layer-A pure-integer physics module (strictly ZERO floats and ZERO transcendentals).
pub mod layer_a {
    use crate::arena::{
        PocDuelistState, PocGuardStance, PocScenario, PocShowcaseBeat, PocVfxEvent,
        PocVfxEventKind, Q16_ONE, Q30_ONE, ZONE3_WINE_JAR_POS_MM, ZONE4_BAGUA_CENTER_MM,
        courtyard_floor_height_mm,
    };
    use jianghu_core::{
        RngService, RngStreamId, StateHash, StateHasher, atan2_u16, cos_bps, isqrt_u64, sin_bps,
    };

    /// Fixed-point 60 Hz timestep in Q16 (`round(65536 / 60) = 1092`).
    pub const DT_60HZ_Q16: i32 = 1_092;
    /// Basis points unity (`10_000 = 1.0`).
    pub const BPS_ONE: i32 = 10_000;
    /// Full turn in milliradians (`2 * pi * 1000`).
    pub const TAU_MRAD: i32 = 6_283;
    /// Half turn in milliradians (`pi * 1000`).
    pub const PI_MRAD: i32 = 3_142;

    /// Song steel longsword physical geometry (millimeters).
    pub const BLADE_LEN_MM: i32 = 1_050;
    pub const BLADE_RADIUS_MM: i32 = 20;
    pub const CROSSGUARD_HALF_MM: i32 = 115;
    pub const CROSSGUARD_RADIUS_MM: i32 = 16;

    /// AVBD solver configuration (SIGGRAPH 2025).
    pub const AVBD_ITERS: usize = 4;
    pub const CCD_SUBSTEPS: usize = 4;
    /// Minimum positive-definite diagonal floor `D_kk >= D_MIN` inside 6×6 integer `LDLᵀ`.
    pub const LDLT_D_MIN: i128 = 1_024;
    /// Fixed-point scale for lower-triangular entries `L[i][j]` (`2^20`).
    const LDLT_L_SCALE: i128 = 1 << 20;
    /// Output scaling factor converting Hessian solve to micrometer / microradian increments.
    const LDLT_SOL_SCALE: i128 = 1_000;

    /// Steel-on-steel Coulomb friction coefficient (`mu = 0.28`).
    const STEEL_MU_BPS: i64 = 2_800;
    /// AVBD warm-start multiplier decay (`gamma = 0.90`).
    const AVBD_GAMMA_BPS: i64 = 9_000;
    /// Adaptive penalty growth per millimeter of violation.
    const AVBD_BETA: i64 = 6_000;
    /// Maximum contact penalty preventing integer Hessian overflow.
    const AVBD_K_MAX: i64 = 12_000_000;

    /// Number of bodies per duelist: `0 = Torso`, `1 = SwordArm`, `2 = WeaponBlade+Crossguard`.
    pub const BODIES_PER_DUELIST: usize = 3;
    /// Total rigid bodies in the 2-duelist Layer-A solver.
    pub const TOTAL_BODIES: usize = 6;

    pub const BODY_TORSO: usize = 0;
    pub const BODY_SWORD_ARM: usize = 1;
    pub const BODY_WEAPON: usize = 2;

    /// Identity unit quaternion `[x, y, z, w]` in Q30.
    pub const QUAT_IDENTITY_Q30: [i32; 4] = [0, 0, 0, Q30_ONE];

    /// Pure-integer floor square root for `u128` using `jianghu_core::isqrt_u64` directly
    /// whenever `n <= u64::MAX` (including all Q30 unit-quaternion norms!).
    #[inline]
    pub const fn isqrt_u128(n: u128) -> u128 {
        if n <= u64::MAX as u128 {
            return isqrt_u64(n as u64) as u128;
        }
        // Reduce into u64 range by an even shift, seed with isqrt_u64, then polish via Newton.
        let excess = (128 - n.leading_zeros()).saturating_sub(62);
        let shift = (excess + 1) & !1;
        let mut x = (isqrt_u64((n >> shift) as u64) as u128) << (shift / 2);
        if x == 0 {
            x = 1;
        }
        let mut iter = 0;
        while iter < 4 {
            let next = (x + n / x) >> 1;
            if next >= x {
                break;
            }
            x = next;
            iter += 1;
        }
        while (x + 1) * (x + 1) <= n {
            x += 1;
        }
        while x * x > n {
            x -= 1;
        }
        x
    }

    #[inline]
    pub const fn mrad_to_u16(mrad: i32) -> u16 {
        let scaled = ((mrad as i64) * 65_536) / (TAU_MRAD as i64);
        scaled.rem_euclid(65_536) as u16
    }

    #[inline]
    pub fn sin_mrad_bps(mrad: i32) -> i32 {
        sin_bps(mrad_to_u16(mrad))
    }

    #[inline]
    pub fn cos_mrad_bps(mrad: i32) -> i32 {
        cos_bps(mrad_to_u16(mrad))
    }

    #[inline]
    pub const fn vec_add(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
        [
            a[0].saturating_add(b[0]),
            a[1].saturating_add(b[1]),
            a[2].saturating_add(b[2]),
        ]
    }

    #[inline]
    pub const fn vec_sub(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
        [
            a[0].saturating_sub(b[0]),
            a[1].saturating_sub(b[1]),
            a[2].saturating_sub(b[2]),
        ]
    }

    #[inline]
    pub const fn vec_scale_div(v: [i32; 3], num: i64, den: i64) -> [i32; 3] {
        if den == 0 {
            return [0, 0, 0];
        }
        [
            ((v[0] as i64 * num) / den) as i32,
            ((v[1] as i64 * num) / den) as i32,
            ((v[2] as i64 * num) / den) as i32,
        ]
    }

    #[inline]
    pub const fn vec_lerp_q16(a: [i32; 3], b: [i32; 3], t_q16: i32) -> [i32; 3] {
        let t = t_q16 as i64;
        [
            a[0] + ((((b[0] - a[0]) as i64) * t) >> 16) as i32,
            a[1] + ((((b[1] - a[1]) as i64) * t) >> 16) as i32,
            a[2] + ((((b[2] - a[2]) as i64) * t) >> 16) as i32,
        ]
    }

    #[inline]
    pub const fn vec_dot_i64(a: [i32; 3], b: [i32; 3]) -> i64 {
        (a[0] as i64) * (b[0] as i64)
            + (a[1] as i64) * (b[1] as i64)
            + (a[2] as i64) * (b[2] as i64)
    }

    #[inline]
    pub const fn vec_cross_i64(a: [i32; 3], b: [i32; 3]) -> [i64; 3] {
        [
            (a[1] as i64) * (b[2] as i64) - (a[2] as i64) * (b[1] as i64),
            (a[2] as i64) * (b[0] as i64) - (a[0] as i64) * (b[2] as i64),
            (a[0] as i64) * (b[1] as i64) - (a[1] as i64) * (b[0] as i64),
        ]
    }

    #[inline]
    pub const fn vec_len_mm(v: [i32; 3]) -> i32 {
        let sq = (v[0] as i64) * (v[0] as i64)
            + (v[1] as i64) * (v[1] as i64)
            + (v[2] as i64) * (v[2] as i64);
        isqrt_u64(sq as u64) as i32
    }

    /// Normalize a 3D integer vector into Q16 unit direction (`|v| == 65_536`).
    #[inline]
    pub fn vec_normalize_q16(v: [i32; 3]) -> [i32; 3] {
        let sq = (v[0] as i128) * (v[0] as i128)
            + (v[1] as i128) * (v[1] as i128)
            + (v[2] as i128) * (v[2] as i128);
        if sq == 0 {
            return [0, Q16_ONE, 0];
        }
        let len = isqrt_u128(sq as u128) as i128;
        if len == 0 {
            return [0, Q16_ONE, 0];
        }
        [
            (((v[0] as i128) * (Q16_ONE as i128)) / len) as i32,
            (((v[1] as i128) * (Q16_ONE as i128)) / len) as i32,
            (((v[2] as i128) * (Q16_ONE as i128)) / len) as i32,
        ]
    }

    /// Normalize a `[x, y, z, w]` quaternion into Q30 unit length using `isqrt_u64` / `isqrt_u128`.
    #[inline]
    pub fn quat_normalize_q30(x: i128, y: i128, z: i128, w: i128) -> [i32; 4] {
        let sq = x * x + y * y + z * z + w * w;
        if sq == 0 {
            return QUAT_IDENTITY_Q30;
        }
        let norm = isqrt_u128(sq as u128) as i128;
        if norm == 0 {
            return QUAT_IDENTITY_Q30;
        }
        let scale = Q30_ONE as i128;
        [
            ((x * scale) / norm).clamp(-scale, scale) as i32,
            ((y * scale) / norm).clamp(-scale, scale) as i32,
            ((z * scale) / norm).clamp(-scale, scale) as i32,
            ((w * scale) / norm).clamp(-scale, scale) as i32,
        ]
    }

    /// Hamilton product of two Q30 unit quaternions (`[x, y, z, w]`).
    #[inline]
    pub fn quat_mul_q30(a: [i32; 4], b: [i32; 4]) -> [i32; 4] {
        let (ax, ay, az, aw) = (a[0] as i128, a[1] as i128, a[2] as i128, a[3] as i128);
        let (bx, by, bz, bw) = (b[0] as i128, b[1] as i128, b[2] as i128, b[3] as i128);
        let rx = (aw * bx + ax * bw + ay * bz - az * by) >> 30;
        let ry = (aw * by - ax * bz + ay * bw + az * bx) >> 30;
        let rz = (aw * bz + ax * by - ay * bx + az * bw) >> 30;
        let rw = (aw * bw - ax * bx - ay * by - az * bz) >> 30;
        quat_normalize_q30(rx, ry, rz, rw)
    }

    /// Conjugate (inverse for unit quaternion) of a Q30 quaternion.
    #[inline]
    pub const fn quat_conj_q30(q: [i32; 4]) -> [i32; 4] {
        [-q[0], -q[1], -q[2], q[3]]
    }

    /// Rotate an integer 3D vector by a Q30 unit quaternion (`v' = q * v * q^-1`).
    #[inline]
    pub const fn quat_rotate_vec(q: [i32; 4], v: [i32; 3]) -> [i32; 3] {
        let (qx, qy, qz, qw) = (q[0] as i128, q[1] as i128, q[2] as i128, q[3] as i128);
        let (vx, vy, vz) = (v[0] as i128, v[1] as i128, v[2] as i128);
        // t = 2 * cross(q.xyz, v), scaled by 2^30
        let tx = 2 * (qy * vz - qz * vy);
        let ty = 2 * (qz * vx - qx * vz);
        let tz = 2 * (qx * vy - qy * vx);
        // cross(q.xyz, t), scaled by 2^60
        let cx = qy * tz - qz * ty;
        let cy = qz * tx - qx * tz;
        let cz = qx * ty - qy * tx;
        // v' = v + (qw * t + c) >> 60
        let rx = vx + ((qw * tx + cx) >> 60);
        let ry = vy + ((qw * ty + cy) >> 60);
        let rz = vz + ((qw * tz + cz) >> 60);
        [rx as i32, ry as i32, rz as i32]
    }

    /// Construct a Q30 unit quaternion from an axis (Q16 unit) and angle in milliradians.
    pub fn quat_from_axis_angle_mrad(axis_q16: [i32; 3], angle_mrad: i32) -> [i32; 4] {
        let half_u16 = mrad_to_u16(angle_mrad / 2);
        let s = sin_bps(half_u16) as i128; // [-10_000, 10_000]
        let c = cos_bps(half_u16) as i128;
        let ax = axis_q16[0] as i128;
        let ay = axis_q16[1] as i128;
        let az = axis_q16[2] as i128;
        // Scale by Q16_ONE so components share identical unit scale before normalizing to Q30.
        quat_normalize_q30(ax * s, ay * s, az * s, c * (Q16_ONE as i128))
    }

    /// Compose `Ry(yaw) * Rx(pitch) * Rz(roll)` in pure-integer Q30 (matches Bevy YXZ convention).
    pub fn quat_from_yxz_mrad(yaw_mrad: i32, pitch_mrad: i32, roll_mrad: i32) -> [i32; 4] {
        let qy = quat_from_axis_angle_mrad([0, Q16_ONE, 0], yaw_mrad);
        let qx = quat_from_axis_angle_mrad([Q16_ONE, 0, 0], pitch_mrad);
        let qz = quat_from_axis_angle_mrad([0, 0, Q16_ONE], roll_mrad);
        quat_mul_q30(quat_mul_q30(qy, qx), qz)
    }

    /// Exponential map `exp(0.5 * dtheta_urad)` from microradian rotation vector to Q30 quaternion.
    pub fn quat_from_rotvec_urad(rotvec_urad: [i64; 3]) -> [i32; 4] {
        let sq = (rotvec_urad[0] as i128) * (rotvec_urad[0] as i128)
            + (rotvec_urad[1] as i128) * (rotvec_urad[1] as i128)
            + (rotvec_urad[2] as i128) * (rotvec_urad[2] as i128);
        if sq == 0 {
            return QUAT_IDENTITY_Q30;
        }
        let theta_urad = isqrt_u128(sq as u128) as i128;
        // For small rotations (< 2.86 deg = 50_000 urad), exact 2-term Taylor exponential map
        // avoids integer mrad truncation and gives < 1e-8 precision with zero transcendentals!
        if theta_urad < 50_000 {
            let scale = Q30_ONE as i128;
            let half = theta_urad / 2; // urad (< 25_000)
            // cos(half) ~= 1 - half^2 / (2 * 1e12)
            let w_num = scale - (scale * half * half) / 2_000_000_000_000;
            // sin(half) / theta ~= 0.5 * (1 - half^2 / (6 * 1e12))
            let s_factor = 1_000_000_000_000 - (half * half) / 6;
            let qx =
                (((rotvec_urad[0] as i128) * scale) / 2_000_000 * s_factor) / 1_000_000_000_000;
            let qy =
                (((rotvec_urad[1] as i128) * scale) / 2_000_000 * s_factor) / 1_000_000_000_000;
            let qz =
                (((rotvec_urad[2] as i128) * scale) / 2_000_000 * s_factor) / 1_000_000_000_000;
            return quat_normalize_q30(qx, qy, qz, w_num);
        }
        let half_u16 = (((theta_urad * 65_536) / 12_566_370).rem_euclid(65_536)) as u16;
        let s = sin_bps(half_u16) as i128;
        let c = cos_bps(half_u16) as i128;
        let qx = ((rotvec_urad[0] as i128) * s * (Q16_ONE as i128)) / theta_urad;
        let qy = ((rotvec_urad[1] as i128) * s * (Q16_ONE as i128)) / theta_urad;
        let qz = ((rotvec_urad[2] as i128) * s * (Q16_ONE as i128)) / theta_urad;
        let qw = c * (Q16_ONE as i128);
        quat_normalize_q30(qx, qy, qz, qw)
    }

    /// Exact shortest-arc rotation error from `current` to `target`:
    /// returns `(rotvec_urad, angle_mdeg)`.
    pub fn quat_error_urad_and_mdeg(target: [i32; 4], current: [i32; 4]) -> ([i64; 3], i32) {
        let mut q_err = quat_mul_q30(target, quat_conj_q30(current));
        if q_err[3] < 0 {
            q_err = [-q_err[0], -q_err[1], -q_err[2], -q_err[3]];
        }
        let vx = q_err[0] as i128;
        let vy = q_err[1] as i128;
        let vz = q_err[2] as i128;
        let s_sq = vx * vx + vy * vy + vz * vz;
        if s_sq == 0 {
            return ([0, 0, 0], 0);
        }
        let s_q30 = isqrt_u128(s_sq as u128) as i128;
        let w_q30 = q_err[3] as i128;
        // For tiny angles (< ~0.5 deg), sin(theta/2) ~= theta/2 avoids atan2 quantization jitter!
        if s_q30 < (Q30_ONE as i128) / 100 {
            let theta_urad = (2 * s_q30 * 1_000_000) / (Q30_ONE as i128);
            let mdeg = ((theta_urad * 57_296) / 1_000_000) as i32;
            let rv = [
                ((vx * theta_urad) / s_q30) as i64,
                ((vy * theta_urad) / s_q30) as i64,
                ((vz * theta_urad) / s_q30) as i64,
            ];
            return (rv, mdeg);
        }
        let half_u16 = atan2_u16((s_q30 >> 14) as i32, (w_q30 >> 14) as i32);
        let half_u16_i128 = half_u16 as i128;
        // Full rotation angle in microradians (2 * half_angle * 2*pi*1e6 / 65536).
        let theta_urad = (2 * half_u16_i128 * 6_283_185) / 65_536;
        let mdeg = ((2 * half_u16_i128 * 360_000) / 65_536) as i32;
        let rv = [
            ((vx * theta_urad) / s_q30) as i64,
            ((vy * theta_urad) / s_q30) as i64,
            ((vz * theta_urad) / s_q30) as i64,
        ];
        (rv, mdeg)
    }

    /// Integrate orientation `q` by angular velocity `omega_mrad_s` over 1/60 s (`DT_60HZ_Q16`).
    #[inline]
    pub fn quat_integrate_omega(q: [i32; 4], omega_mrad_s: [i32; 3]) -> [i32; 4] {
        // omega_mrad_s * (1/60) * 1000 = urad step -> (omega * DT_60HZ_Q16 * 1000) >> 16
        let dtheta_urad = [
            ((omega_mrad_s[0] as i64) * (DT_60HZ_Q16 as i64) * 1_000) >> 16,
            ((omega_mrad_s[1] as i64) * (DT_60HZ_Q16 as i64) * 1_000) >> 16,
            ((omega_mrad_s[2] as i64) * (DT_60HZ_Q16 as i64) * 1_000) >> 16,
        ];
        let dq = quat_from_rotvec_urad(dtheta_urad);
        quat_mul_q30(dq, q)
    }

    /// Pure-integer `6×6` Symmetric Positive-Definite `LDLᵀ` linear solver (`H * x = -g`).
    ///
    /// Enforces a strict positive inertial diagonal floor `D_kk >= LDLT_D_MIN` so the factorization
    /// never divides by zero or loses positive-definiteness under extreme stiffness ratios.
    /// Returns `x` scaled by `LDLT_SOL_SCALE` (`1_000`, yielding micrometers / microradians).
    #[allow(clippy::needless_range_loop)]
    pub fn solve_spd_6x6_ldlt(h: &[[i64; 6]; 6], g: &[i64; 6]) -> [i64; 6] {
        let mut l = [[0i128; 6]; 6];
        let mut d = [LDLT_D_MIN; 6];

        for k in 0..6 {
            l[k][k] = LDLT_L_SCALE;
            let mut sum = 0i128;
            for j in 0..k {
                let lkj = l[k][j];
                let term = (lkj * lkj) / LDLT_L_SCALE;
                sum += (term * d[j]) / LDLT_L_SCALE;
            }
            let dk = (h[k][k] as i128) - sum;
            d[k] = if dk < LDLT_D_MIN { LDLT_D_MIN } else { dk };

            for i in (k + 1)..6 {
                let mut s = 0i128;
                for j in 0..k {
                    let prod = (l[i][j] * l[k][j]) / LDLT_L_SCALE;
                    s += (prod * d[j]) / LDLT_L_SCALE;
                }
                let num = (h[i][k] as i128) - s;
                l[i][k] = (num * LDLT_L_SCALE) / d[k];
            }
        }

        // Forward substitution: L * y = -g
        let mut y = [0i128; 6];
        for i in 0..6 {
            let mut s = -(g[i] as i128);
            for j in 0..i {
                s -= (l[i][j] * y[j]) / LDLT_L_SCALE;
            }
            y[i] = s;
        }

        // Diagonal scaling: z = (y * LDLT_SOL_SCALE) / D
        let mut z = [0i128; 6];
        for ((zi, &yi), &di) in z.iter_mut().zip(y.iter()).zip(d.iter()) {
            *zi = (yi * LDLT_SOL_SCALE) / di;
        }

        // Backward substitution: L^T * x = z
        let mut x = [0i128; 6];
        for i in (0..6).rev() {
            let mut s = z[i];
            for j in (i + 1)..6 {
                s -= (l[j][i] * x[j]) / LDLT_L_SCALE;
            }
            x[i] = s;
        }

        [
            x[0].clamp(i64::MIN as i128, i64::MAX as i128) as i64,
            x[1].clamp(i64::MIN as i128, i64::MAX as i128) as i64,
            x[2].clamp(i64::MIN as i128, i64::MAX as i128) as i64,
            x[3].clamp(i64::MIN as i128, i64::MAX as i128) as i64,
            x[4].clamp(i64::MIN as i128, i64::MAX as i128) as i64,
            x[5].clamp(i64::MIN as i128, i64::MAX as i128) as i64,
        ]
    }

    // -------------------------------------------------------------------------
    // Leaf SIMD Kernel (AVX2 + Bit-Exact Portable Scalar Fallback — Charter Law 7)
    // -------------------------------------------------------------------------

    /// Integrates 24 contiguous `i32` position lanes (`6 bodies × 3 axes + 6 pad`)
    /// via `pos[i] = pos[i].wrapping_add(vel[i].wrapping_mul(dt_q16) >> 16)`.
    /// AVX2 path and portable scalar fallback are 100% bit-identical.
    #[inline]
    pub fn integrate_bodies_q16_batch(
        pos: &mut [i32; 24],
        vel: &[i32; 24],
        dt_q16: i32,
        use_simd: bool,
    ) {
        if use_simd {
            #[cfg(target_arch = "x86_64")]
            {
                if std::arch::is_x86_feature_detected!("avx2") {
                    // SAFETY: AVX2 support verified above; arrays are fixed 24-lane slices (3×8).
                    unsafe {
                        integrate_bodies_q16_avx2(pos.as_mut_ptr(), vel.as_ptr(), dt_q16);
                    }
                    return;
                }
            }
        }
        integrate_bodies_q16_scalar(pos, vel, dt_q16);
    }

    #[inline]
    pub fn integrate_bodies_q16_scalar(pos: &mut [i32; 24], vel: &[i32; 24], dt_q16: i32) {
        for (p, &v) in pos.iter_mut().zip(vel.iter()) {
            *p = p.wrapping_add(v.wrapping_mul(dt_q16) >> 16);
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn integrate_bodies_q16_avx2(pos: *mut i32, vel: *const i32, dt_q16: i32) {
        use std::arch::x86_64::*;
        let dt = _mm256_set1_epi32(dt_q16);
        for chunk in 0..3 {
            let off = chunk * 8;
            // SAFETY: `off + 8 <= 24`, valid aligned/unaligned reads within the 24-element arrays.
            unsafe {
                let p = _mm256_loadu_si256(pos.add(off) as *const __m256i);
                let v = _mm256_loadu_si256(vel.add(off) as *const __m256i);
                let prod = _mm256_mullo_epi32(v, dt);
                let delta = _mm256_srai_epi32(prod, 16);
                let next = _mm256_add_epi32(p, delta);
                _mm256_storeu_si256(pos.add(off) as *mut __m256i, next);
            }
        }
    }

    /// Computes 4 pairs of 3D squared distances in exact `i64` (used for weapon-pair broadphase),
    /// with AVX2 `_mm256_mul_epi32` leaf path and bit-exact portable scalar fallback.
    #[inline]
    pub fn broadphase_dist_sq_4(
        ax: &[i32; 4],
        ay: &[i32; 4],
        az: &[i32; 4],
        bx: &[i32; 4],
        by: &[i32; 4],
        bz: &[i32; 4],
        use_simd: bool,
    ) -> [i64; 4] {
        if use_simd {
            #[cfg(target_arch = "x86_64")]
            {
                if std::arch::is_x86_feature_detected!("avx2") {
                    // SAFETY: AVX2 verified above; all slices have exact length 4.
                    return unsafe { broadphase_dist_sq_4_avx2(ax, ay, az, bx, by, bz) };
                }
            }
        }
        broadphase_dist_sq_4_scalar(ax, ay, az, bx, by, bz)
    }

    #[inline]
    pub fn broadphase_dist_sq_4_scalar(
        ax: &[i32; 4],
        ay: &[i32; 4],
        az: &[i32; 4],
        bx: &[i32; 4],
        by: &[i32; 4],
        bz: &[i32; 4],
    ) -> [i64; 4] {
        let mut out = [0i64; 4];
        for (i, slot) in out.iter_mut().enumerate() {
            let dx = (ax[i] as i64) - (bx[i] as i64);
            let dy = (ay[i] as i64) - (by[i] as i64);
            let dz = (az[i] as i64) - (bz[i] as i64);
            *slot = dx * dx + dy * dy + dz * dz;
        }
        out
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn broadphase_dist_sq_4_avx2(
        ax: &[i32; 4],
        ay: &[i32; 4],
        az: &[i32; 4],
        bx: &[i32; 4],
        by: &[i32; 4],
        bz: &[i32; 4],
    ) -> [i64; 4] {
        use std::arch::x86_64::*;
        // Sign-extend 4×i32 into 4×i64 lanes in a 256-bit register, subtract, and square via mul_epi32.
        // SAFETY: Valid 16-byte loads from `[i32; 4]` arrays.
        unsafe {
            let vax = _mm256_cvtepi32_epi64(_mm_loadu_si128(ax.as_ptr() as *const __m128i));
            let vbx = _mm256_cvtepi32_epi64(_mm_loadu_si128(bx.as_ptr() as *const __m128i));
            let dx = _mm256_sub_epi64(vax, vbx);
            let dx2 = _mm256_mul_epi32(dx, dx);

            let vay = _mm256_cvtepi32_epi64(_mm_loadu_si128(ay.as_ptr() as *const __m128i));
            let vby = _mm256_cvtepi32_epi64(_mm_loadu_si128(by.as_ptr() as *const __m128i));
            let dy = _mm256_sub_epi64(vay, vby);
            let dy2 = _mm256_mul_epi32(dy, dy);

            let vaz = _mm256_cvtepi32_epi64(_mm_loadu_si128(az.as_ptr() as *const __m128i));
            let vbz = _mm256_cvtepi32_epi64(_mm_loadu_si128(bz.as_ptr() as *const __m128i));
            let dz = _mm256_sub_epi64(vaz, vbz);
            let dz2 = _mm256_mul_epi32(dz, dz);

            let sum = _mm256_add_epi64(_mm256_add_epi64(dx2, dy2), dz2);
            let mut out = [0i64; 4];
            _mm256_storeu_si256(out.as_mut_ptr() as *mut __m256i, sum);
            out
        }
    }

    // -------------------------------------------------------------------------
    // Exact Pure-Integer 3D Segment-vs-Segment Closest Point & 4x Swept CCD
    // -------------------------------------------------------------------------

    /// Closest point pair between two 3D line segments `A = [p1, q1]` and `B = [p2, q2]` in mm.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct SegmentClosest {
        /// Parameter along segment A in basis points `[0, 10_000]`.
        pub s_bps: i32,
        /// Parameter along segment B in basis points `[0, 10_000]`.
        pub t_bps: i32,
        /// Closest point on segment A in mm.
        pub c1_mm: [i32; 3],
        /// Closest point on segment B in mm.
        pub c2_mm: [i32; 3],
        /// Euclidean distance in micrometers (`um`) for sub-millimeter penetration reporting.
        pub dist_um: i32,
    }

    /// Exact pure-integer closest points between two 3D segments (Ericson, *Real-Time Collision Detection*,
    /// implemented in overflow-free `i128` Q16 fixed-point).
    pub fn segment_segment_closest_mm(
        p1: [i32; 3],
        q1: [i32; 3],
        p2: [i32; 3],
        q2: [i32; 3],
    ) -> SegmentClosest {
        let d1 = [
            (q1[0] - p1[0]) as i128,
            (q1[1] - p1[1]) as i128,
            (q1[2] - p1[2]) as i128,
        ];
        let d2 = [
            (q2[0] - p2[0]) as i128,
            (q2[1] - p2[1]) as i128,
            (q2[2] - p2[2]) as i128,
        ];
        let r = [
            (p1[0] - p2[0]) as i128,
            (p1[1] - p2[1]) as i128,
            (p1[2] - p2[2]) as i128,
        ];
        let a = d1[0] * d1[0] + d1[1] * d1[1] + d1[2] * d1[2];
        let e = d2[0] * d2[0] + d2[1] * d2[1] + d2[2] * d2[2];
        let f = d2[0] * r[0] + d2[1] * r[1] + d2[2] * r[2];

        const S_ONE: i128 = 65_536;
        let (s_q16, t_q16): (i128, i128);

        if a == 0 && e == 0 {
            s_q16 = 0;
            t_q16 = 0;
        } else if a == 0 {
            s_q16 = 0;
            t_q16 = ((f * S_ONE) / e).clamp(0, S_ONE);
        } else {
            let c = d1[0] * r[0] + d1[1] * r[1] + d1[2] * r[2];
            if e == 0 {
                t_q16 = 0;
                s_q16 = ((-c * S_ONE) / a).clamp(0, S_ONE);
            } else {
                let b = d1[0] * d2[0] + d1[1] * d2[1] + d1[2] * d2[2];
                let denom = a * e - b * b;
                let mut s = if denom != 0 {
                    (((b * f - c * e) * S_ONE) / denom).clamp(0, S_ONE)
                } else {
                    0
                };
                // t = (b*s + f) / e
                let t_num = b * s + f * S_ONE;
                let t;
                if t_num < 0 {
                    t = 0;
                    s = ((-c * S_ONE) / a).clamp(0, S_ONE);
                } else if t_num > e * S_ONE {
                    t = S_ONE;
                    s = (((b - c) * S_ONE) / a).clamp(0, S_ONE);
                } else {
                    t = t_num / e;
                }
                s_q16 = s;
                t_q16 = t;
            }
        }

        // Compute exact micrometers difference directly in Q16 to preserve sub-mm accuracy!
        let c1_q16 = [
            (p1[0] as i128) * S_ONE + d1[0] * s_q16,
            (p1[1] as i128) * S_ONE + d1[1] * s_q16,
            (p1[2] as i128) * S_ONE + d1[2] * s_q16,
        ];
        let c2_q16 = [
            (p2[0] as i128) * S_ONE + d2[0] * t_q16,
            (p2[1] as i128) * S_ONE + d2[1] * t_q16,
            (p2[2] as i128) * S_ONE + d2[2] * t_q16,
        ];
        // Delta in micrometers (`1 mm = 1_000 um`)
        let dx_um = ((c1_q16[0] - c2_q16[0]) * 1_000) / S_ONE;
        let dy_um = ((c1_q16[1] - c2_q16[1]) * 1_000) / S_ONE;
        let dz_um = ((c1_q16[2] - c2_q16[2]) * 1_000) / S_ONE;
        let dist_sq_um2 = dx_um * dx_um + dy_um * dy_um + dz_um * dz_um;
        let dist_um = isqrt_u128(dist_sq_um2 as u128) as i32;

        let c1_mm = [
            (c1_q16[0] / S_ONE) as i32,
            (c1_q16[1] / S_ONE) as i32,
            (c1_q16[2] / S_ONE) as i32,
        ];
        let c2_mm = [
            (c2_q16[0] / S_ONE) as i32,
            (c2_q16[1] / S_ONE) as i32,
            (c2_q16[2] / S_ONE) as i32,
        ];

        SegmentClosest {
            s_bps: ((s_q16 * 10_000) / S_ONE) as i32,
            t_bps: ((t_q16 * 10_000) / S_ONE) as i32,
            c1_mm,
            c2_mm,
            dist_um,
        }
    }

    /// Swept segment-vs-segment CCD impact record.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct SweptCcdHit {
        /// Time of impact in Q16 `[0, 65_536]` across the 1/60 s step.
        pub toi_q16: i32,
        /// Closest point pair at time of impact.
        pub closest: SegmentClosest,
        /// Unit separation normal pointing from B toward A (Q16).
        pub normal_q16: [i32; 3],
        /// Penetration depth at TOI in micrometers (`> 0` when penetrating `r_sum`).
        pub pen_um: i32,
    }

    /// Signed tetrahedron orientation volume `(q1 - p1) · ((p2 - p1) × (q2 - p1))` (Plücker sign).
    #[inline]
    fn signed_tetra_orient(p1: [i32; 3], q1: [i32; 3], p2: [i32; 3], q2: [i32; 3]) -> i128 {
        let a = [
            (q1[0] - p1[0]) as i128,
            (q1[1] - p1[1]) as i128,
            (q1[2] - p1[2]) as i128,
        ];
        let b = [
            (p2[0] - p1[0]) as i128,
            (p2[1] - p1[1]) as i128,
            (p2[2] - p1[2]) as i128,
        ];
        let c = [
            (q2[0] - p1[0]) as i128,
            (q2[1] - p1[1]) as i128,
            (q2[2] - p1[2]) as i128,
        ];
        let cx = b[1] * c[2] - b[2] * c[1];
        let cy = b[2] * c[0] - b[0] * c[2];
        let cz = b[0] * c[1] - b[1] * c[0];
        a[0] * cx + a[1] * cy + a[2] * cz
    }

    /// `4×` swept-segment continuous CCD between moving capsules `A: [a0_p..a1_p, a0_q..a1_q]`
    /// and `B: [b0_p..b1_p, b0_q..b1_q]` with combined capsule radius `r_sum_mm`.
    ///
    /// Evaluates 4 uniform substeps across `t ∈ [0, 65_536]` AND detects continuous Plücker
    /// coplanarity sign-flips inside each substep + 8-step pure-integer ternary/bisection TOI
    /// minimization so `25 m/s` (`417 mm/tick`) thin steel blades NEVER tunnel!
    #[allow(clippy::too_many_arguments)]
    pub fn swept_segment_ccd_4x(
        a0_p: [i32; 3],
        a0_q: [i32; 3],
        a1_p: [i32; 3],
        a1_q: [i32; 3],
        b0_p: [i32; 3],
        b0_q: [i32; 3],
        b1_p: [i32; 3],
        b1_q: [i32; 3],
        r_sum_mm: i32,
    ) -> Option<SweptCcdHit> {
        let r_sum_um = r_sum_mm * 1_000;
        let eval_at = |t_q16: i32| -> ([i32; 3], [i32; 3], [i32; 3], [i32; 3], SegmentClosest) {
            let ap = vec_lerp_q16(a0_p, a1_p, t_q16);
            let aq = vec_lerp_q16(a0_q, a1_q, t_q16);
            let bp = vec_lerp_q16(b0_p, b1_p, t_q16);
            let bq = vec_lerp_q16(b0_q, b1_q, t_q16);
            let cl = segment_segment_closest_mm(ap, aq, bp, bq);
            (ap, aq, bp, bq, cl)
        };

        let mut best_toi: Option<i32> = None;
        let mut best_cl = SegmentClosest {
            s_bps: 0,
            t_bps: 0,
            c1_mm: a0_p,
            c2_mm: b0_p,
            dist_um: i32::MAX,
        };

        let step = Q16_ONE / (CCD_SUBSTEPS as i32); // 16_384 per substep
        let mut prev_t = 0i32;
        let (prev_ap, prev_aq, prev_bp, prev_bq, mut prev_cl) = eval_at(0);
        let mut prev_orient = signed_tetra_orient(prev_ap, prev_aq, prev_bp, prev_bq);

        if prev_cl.dist_um <= r_sum_um {
            best_toi = Some(0);
            best_cl = prev_cl;
        }

        for sub in 1..=CCD_SUBSTEPS {
            let cur_t = if sub == CCD_SUBSTEPS {
                Q16_ONE
            } else {
                step * (sub as i32)
            };
            let (cur_ap, cur_aq, cur_bp, cur_bq, cur_cl) = eval_at(cur_t);
            let cur_orient = signed_tetra_orient(cur_ap, cur_aq, cur_bp, cur_bq);

            // Check substep midpoint AND Plücker coplanarity crossing sign-flip!
            let mid_t = (prev_t + cur_t) / 2;
            let (_, _, _, _, mid_cl) = eval_at(mid_t);
            let sign_flipped = (prev_orient > 0 && cur_orient < 0)
                || (prev_orient < 0 && cur_orient > 0)
                || cur_orient == 0;

            let min_probe = prev_cl.dist_um.min(mid_cl.dist_um).min(cur_cl.dist_um);
            // If sign flipped OR distance dipped near contact range, run exact 8-step pure-integer
            // minimization (golden/ternary + Plücker bisection) over [prev_t, cur_t]!
            if sign_flipped || min_probe <= r_sum_um + 120_000 {
                // 1) If Plücker volume flipped sign, bisect the exact crossing instant directly!
                if sign_flipped {
                    let mut lo = prev_t;
                    let mut hi = cur_t;
                    let mut o_lo = prev_orient;
                    for _ in 0..10 {
                        let m = (lo + hi) / 2;
                        let (map, maq, mbp, mbq, mcl) = eval_at(m);
                        if mcl.dist_um <= r_sum_um && best_toi.is_none_or(|bt| m < bt) {
                            best_toi = Some(m);
                            best_cl = mcl;
                        }
                        let om = signed_tetra_orient(map, maq, mbp, mbq);
                        if (o_lo > 0 && om > 0) || (o_lo < 0 && om < 0) {
                            lo = m;
                            o_lo = om;
                        } else {
                            hi = m;
                        }
                    }
                    let m = (lo + hi) / 2;
                    let (_, _, _, _, mcl) = eval_at(m);
                    if mcl.dist_um <= r_sum_um && best_toi.is_none_or(|bt| m < bt) {
                        best_toi = Some(m);
                        best_cl = mcl;
                    }
                }

                // 2) Pure-integer ternary search minimizing `dist_um(t)` over `[prev_t, cur_t]`.
                let mut lo = prev_t;
                let mut hi = cur_t;
                for _ in 0..8 {
                    let m1 = lo + (hi - lo) / 3;
                    let m2 = hi - (hi - lo) / 3;
                    let (_, _, _, _, cl1) = eval_at(m1);
                    let (_, _, _, _, cl2) = eval_at(m2);
                    if cl1.dist_um <= r_sum_um && best_toi.is_none_or(|bt| m1 < bt) {
                        best_toi = Some(m1);
                        best_cl = cl1;
                    }
                    if cl2.dist_um <= r_sum_um && best_toi.is_none_or(|bt| m2 < bt) {
                        best_toi = Some(m2);
                        best_cl = cl2;
                    }
                    if cl1.dist_um <= cl2.dist_um {
                        hi = m2;
                    } else {
                        lo = m1;
                    }
                }
                let final_t = (lo + hi) / 2;
                let (_, _, _, _, fcl) = eval_at(final_t);
                if fcl.dist_um <= r_sum_um && best_toi.is_none_or(|bt| final_t < bt) {
                    best_toi = Some(final_t);
                    best_cl = fcl;
                }
            }

            if cur_cl.dist_um <= r_sum_um && best_toi.is_none_or(|bt| cur_t < bt) {
                best_toi = Some(cur_t);
                best_cl = cur_cl;
            }

            if best_toi.is_some() {
                // Earliest substep hit found; break immediately for earliest TOI!
                break;
            }

            prev_t = cur_t;
            prev_cl = cur_cl;
            prev_orient = cur_orient;
        }

        let toi = best_toi?;
        let sep = vec_sub(best_cl.c1_mm, best_cl.c2_mm);
        let normal_q16 = if vec_len_mm(sep) > 1 {
            vec_normalize_q16(sep)
        } else {
            // Exact center crossing: derive deterministic separation normal from pre-impact relative motion
            // or blade-axis cross product.
            let rel_v = vec_sub(vec_sub(a1_p, a0_p), vec_sub(b1_p, b0_p));
            if vec_len_mm(rel_v) > 1 {
                vec_normalize_q16([-rel_v[0], -rel_v[1], -rel_v[2]])
            } else {
                let da = vec_sub(a1_q, a1_p);
                let db = vec_sub(b1_q, b1_p);
                let c = vec_cross_i64(da, db);
                let c32 = [
                    (c[0] >> 10) as i32,
                    (c[1] >> 10) as i32,
                    (c[2] >> 10) as i32,
                ];
                if vec_len_mm(c32) > 0 {
                    vec_normalize_q16(c32)
                } else {
                    [0, Q16_ONE, 0]
                }
            }
        };

        let pen_um = (r_sum_um - best_cl.dist_um).max(0);
        Some(SweptCcdHit {
            toi_q16: toi,
            closest: best_cl,
            normal_q16,
            pen_um,
        })
    }

    // -------------------------------------------------------------------------
    // Dual-Space Stable-PD + AVBD 3-Body Rigid Solver (Pure Integer)
    // -------------------------------------------------------------------------

    /// One 6-DoF rigid body inside Layer-A AVBD (`Torso`, `SwordArm`, or `WeaponBlade+Crossguard`).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct RigidBody6D {
        /// World center position in millimeters.
        pub pos_mm: [i32; 3],
        /// Linear velocity in mm/s.
        pub vel_mm_s: [i32; 3],
        /// World orientation quaternion `[x, y, z, w]` in Q30.
        pub quat_q30: [i32; 4],
        /// Angular velocity in mrad/s.
        pub omega_mrad_s: [i32; 3],
        /// Previous-tick position (for `4×` swept CCD & implicit Euler velocity update).
        pub prev_pos_mm: [i32; 3],
        /// Previous-tick orientation.
        pub prev_quat_q30: [i32; 4],
        /// Inertial predicted position `tilde_p`.
        pub tilde_pos_mm: [i32; 3],
        /// Inertial predicted orientation `tilde_q`.
        pub tilde_quat_q30: [i32; 4],
        /// Inertial mass term `m / h^2` in Hessian units (`>= LDLT_D_MIN`).
        pub mass_h2: i64,
        /// Inertial angular term `I / h^2` in Hessian units (`>= LDLT_D_MIN`).
        pub inertia_h2: i64,
    }

    impl RigidBody6D {
        pub const fn new(
            pos_mm: [i32; 3],
            quat_q30: [i32; 4],
            mass_h2: i64,
            inertia_h2: i64,
        ) -> Self {
            Self {
                pos_mm,
                vel_mm_s: [0, 0, 0],
                quat_q30,
                omega_mrad_s: [0, 0, 0],
                prev_pos_mm: pos_mm,
                prev_quat_q30: quat_q30,
                tilde_pos_mm: pos_mm,
                tilde_quat_q30: quat_q30,
                mass_h2,
                inertia_h2,
            }
        }

        #[inline]
        pub fn snap(&mut self, pos_mm: [i32; 3], quat_q30: [i32; 4]) {
            self.pos_mm = pos_mm;
            self.prev_pos_mm = pos_mm;
            self.tilde_pos_mm = pos_mm;
            self.vel_mm_s = [0, 0, 0];
            self.quat_q30 = quat_q30;
            self.prev_quat_q30 = quat_q30;
            self.tilde_quat_q30 = quat_q30;
            self.omega_mrad_s = [0, 0, 0];
        }
    }

    /// World-space & parent-space Stable-PD pose targets for one duelist's 3 bodies.
    #[derive(Clone, Copy, Debug)]
    pub struct DuelistTargets {
        pub root_pos_mm: [i32; 3],
        pub facing_yaw_mrad: i32,
        pub torso_pos_mm: [i32; 3],
        pub torso_quat_q30: [i32; 4],
        pub arm_pos_mm: [i32; 3],
        pub arm_quat_q30: [i32; 4],
        pub weapon_pos_mm: [i32; 3],
        pub weapon_quat_q30: [i32; 4],
        pub weapon_vel_ff_mm_s: [i32; 3],
        pub weapon_omega_ff_mrad_s: [i32; 3],
        pub guard: PocGuardStance,
        pub attack_phase_bps: u16,
        pub tau_max_muscle: i64,
        pub force_snap: bool,
    }

    /// Active AVBD weapon-on-weapon contact constraint with Augmented Lagrangian dual & penalty.
    #[derive(Clone, Copy, Debug)]
    pub struct AvbdWeaponContact {
        pub active: bool,
        pub pair_kind: u8, // 0=blade-blade, 1=blade-guard, 2=guard-blade, 3=guard-guard
        pub r_sum_mm: i32,
        pub normal_q16: [i32; 3],
        pub tangent_q16: [i32; 3],
        pub point_mm: [i32; 3],
        pub s_a_bps: i32,
        pub s_b_bps: i32,
        pub lambda_n: i64,
        pub lambda_t: i64,
        pub k_n: i64,
        pub k_t: i64,
        pub residual_pen_um: i32,
    }

    impl Default for AvbdWeaponContact {
        fn default() -> Self {
            Self {
                active: false,
                pair_kind: 0,
                r_sum_mm: BLADE_RADIUS_MM * 2,
                normal_q16: [0, Q16_ONE, 0],
                tangent_q16: [Q16_ONE, 0, 0],
                point_mm: [0, 1_300, 0],
                s_a_bps: 5_000,
                s_b_bps: 5_000,
                lambda_n: 0,
                lambda_t: 0,
                k_n: 420_000,
                k_t: 120_000,
                residual_pen_um: 0,
            }
        }
    }

    /// Freeform directional melee command injected into a duelist's state machine.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct MartialCommand {
        pub guard_stance: PocGuardStance,
        pub attack_phase_bps: u16,
        pub root_pos_mm: [i32; 3],
        pub facing_yaw_mrad: i32,
        pub muscle_effort_bps: u16,
        pub snap_zone: bool,
    }

    /// Complete pure-integer Layer-A melee physics solver state.
    #[derive(Clone, Debug)]
    pub struct LayerASolver {
        pub scenario: PocScenario,
        pub tick: u64,
        pub rng: RngService,
        /// 6 rigid bodies: `[Hero Torso, Hero Arm, Hero Weapon, Opp Torso, Opp Arm, Opp Weapon]`.
        pub bodies: [RigidBody6D; TOTAL_BODIES],
        pub prev_weapon_target_pos: [[i32; 3]; 2],
        pub prev_weapon_target_quat: [[i32; 4]; 2],
        pub duelists: [PocDuelistState; 2],
        /// 4 canonical weapon contact slots (blade-blade, blade-guard, guard-blade, guard-guard).
        pub contacts: [AvbdWeaponContact; 4],
        pub bind_active: bool,
        pub bind_recovery_ticks: u8,
        pub bind_ticks_streak: u32,
        pub bind_events_total: u32,
        pub bind_point_mm: [i32; 3],
        pub max_penetration_um: i32,
        pub last_tick_penetration_um: i32,
        /// Accumulator for RMS free-swing PD pose tracking error (sum of squared millidegrees).
        pub free_swing_err_sq_sum: u128,
        pub free_swing_samples: u64,
        pub last_free_swing_err_mdeg: i32,
        pub stair_shove_triggered: bool,
        pub stair_shove_tick: u64,
        pub stair_shove_impulse_mm_s: [i32; 3],
        pub wine_jar_shattered: bool,
        pub wine_jar_break_tick: u64,
        pub chladni_mode_m: u32,
        pub chladni_mode_n: u32,
        pub chladni_freq_mhz: u32, // millihertz (1_400 = 1.4 Hz)
        /// Deterministic per-tick events emitted during the last `step_r0_tick`.
        pub last_events: [Option<PocVfxEvent>; 8],
        pub last_event_count: usize,
    }

    impl LayerASolver {
        pub fn new(scenario: PocScenario, seed: u64) -> Self {
            let hero = PocDuelistState::hero_default();
            let opp = PocDuelistState::opponent_default();
            let mut solver = Self {
                scenario,
                tick: 0,
                rng: RngService::new(seed),
                bodies: [
                    // Hero: Torso, SwordArm, WeaponBlade+Crossguard
                    RigidBody6D::new([-1_200, 1_000, 1_050], QUAT_IDENTITY_Q30, 18_000, 14_000),
                    RigidBody6D::new([-1_000, 1_160, 860], QUAT_IDENTITY_Q30, 3_600, 2_800),
                    RigidBody6D::new([-940, 1_180, 800], QUAT_IDENTITY_Q30, 1_800, 2_000),
                    // Opponent: Torso, SwordArm, WeaponBlade+Crossguard
                    RigidBody6D::new([1_200, 1_000, -1_050], QUAT_IDENTITY_Q30, 18_000, 14_000),
                    RigidBody6D::new([1_020, 1_540, -860], QUAT_IDENTITY_Q30, 3_600, 2_800),
                    RigidBody6D::new([980, 1_560, -820], QUAT_IDENTITY_Q30, 1_800, 2_000),
                ],
                prev_weapon_target_pos: [[-940, 1_180, 800], [980, 1_560, -820]],
                prev_weapon_target_quat: [QUAT_IDENTITY_Q30, QUAT_IDENTITY_Q30],
                duelists: [hero, opp],
                contacts: [AvbdWeaponContact::default(); 4],
                bind_active: false,
                bind_recovery_ticks: 0,
                bind_ticks_streak: 0,
                bind_events_total: 0,
                bind_point_mm: [0, 1_300, 0],
                max_penetration_um: 0,
                last_tick_penetration_um: 0,
                free_swing_err_sq_sum: 0,
                free_swing_samples: 0,
                last_free_swing_err_mdeg: 0,
                stair_shove_triggered: false,
                stair_shove_tick: 0,
                stair_shove_impulse_mm_s: [0, 0, 0],
                wine_jar_shattered: false,
                wine_jar_break_tick: 0,
                chladni_mode_m: 3,
                chladni_mode_n: 5,
                chladni_freq_mhz: 1_400,
                last_events: [None; 8],
                last_event_count: 0,
            };
            // Initialize clean tick-0 poses matching Beat 0 CenterGuard vs VomTagHigh.
            let (c0, c1) = r0_choreography_commands(0);
            let t0 = compute_duelist_targets(
                0,
                c0,
                solver.prev_weapon_target_pos[0],
                solver.prev_weapon_target_quat[0],
            );
            let t1 = compute_duelist_targets(
                1,
                c1,
                solver.prev_weapon_target_pos[1],
                solver.prev_weapon_target_quat[1],
            );
            solver.snap_duelist_bodies(0, &t0);
            solver.snap_duelist_bodies(1, &t1);
            solver.prev_weapon_target_pos = [t0.weapon_pos_mm, t1.weapon_pos_mm];
            solver.prev_weapon_target_quat = [t0.weapon_quat_q30, t1.weapon_quat_q30];
            solver.sync_duelist_snapshots(&[t0, t1]);
            solver
        }

        fn snap_duelist_bodies(&mut self, d: usize, t: &DuelistTargets) {
            let base = d * BODIES_PER_DUELIST;
            self.bodies[base + BODY_TORSO].snap(t.torso_pos_mm, t.torso_quat_q30);
            self.bodies[base + BODY_SWORD_ARM].snap(t.arm_pos_mm, t.arm_quat_q30);
            self.bodies[base + BODY_WEAPON].snap(t.weapon_pos_mm, t.weapon_quat_q30);
        }

        #[inline]
        fn push_ev(&mut self, ev: PocVfxEvent) {
            if self.last_event_count < self.last_events.len() {
                self.last_events[self.last_event_count] = Some(ev);
                self.last_event_count += 1;
            }
        }

        /// Advances the deterministic R0 showcase scenario by 1 fixed 60 Hz tick.
        pub fn step_r0_tick(&mut self, use_simd: bool, use_mt: bool) {
            self.tick += 1;
            let tick = self.tick;
            self.last_event_count = 0;
            for slot in &mut self.last_events {
                *slot = None;
            }

            let (cmd0, cmd1) = r0_choreography_commands(tick);
            self.step_with_commands([cmd0, cmd1], use_simd, use_mt);
            self.emit_r0_choreography_events(tick);
        }

        /// Advances the Layer-A Dual-Space Stable-PD AVBD solver for arbitrary player/NPC commands.
        pub fn step_with_commands(
            &mut self,
            cmds: [MartialCommand; 2],
            use_simd: bool,
            use_mt: bool,
        ) {
            let prev_p = self.prev_weapon_target_pos;
            let prev_q = self.prev_weapon_target_quat;

            // Step 1: Compute per-duelist pose targets (parallelizable with canonical merge order).
            let targets: [DuelistTargets; 2] = if use_mt {
                std::thread::scope(|s| {
                    let h0 = s.spawn(|| compute_duelist_targets(0, cmds[0], prev_p[0], prev_q[0]));
                    let h1 = s.spawn(|| compute_duelist_targets(1, cmds[1], prev_p[1], prev_q[1]));
                    [
                        h0.join().expect("duelist 0 thread"),
                        h1.join().expect("duelist 1 thread"),
                    ]
                })
            } else {
                [
                    compute_duelist_targets(0, cmds[0], prev_p[0], prev_q[0]),
                    compute_duelist_targets(1, cmds[1], prev_p[1], prev_q[1]),
                ]
            };

            self.prev_weapon_target_pos = [targets[0].weapon_pos_mm, targets[1].weapon_pos_mm];
            self.prev_weapon_target_quat = [targets[0].weapon_quat_q30, targets[1].weapon_quat_q30];

            // Handle clean zone-cut snaps without synthetic teleport velocity spikes.
            let mut any_snap = false;
            for (d, target) in targets.iter().enumerate() {
                if target.force_snap {
                    self.snap_duelist_bodies(d, target);
                    any_snap = true;
                }
            }
            if any_snap {
                for c in &mut self.contacts {
                    *c = AvbdWeaponContact::default();
                }
                self.bind_active = false;
                self.bind_recovery_ticks = 0;
                self.bind_ticks_streak = 0;
                self.last_tick_penetration_um = 0;
                self.sync_duelist_snapshots(&targets);
                return;
            }

            // Step 2: Inertial prediction (`tilde_x`) via bit-exact AVX2/scalar batch integration!
            let mut pos_batch = [0i32; 24];
            let mut vel_batch = [0i32; 24];
            for (b, body) in self.bodies.iter_mut().enumerate() {
                body.prev_pos_mm = body.pos_mm;
                body.prev_quat_q30 = body.quat_q30;
                pos_batch[b * 3] = body.pos_mm[0];
                pos_batch[b * 3 + 1] = body.pos_mm[1];
                pos_batch[b * 3 + 2] = body.pos_mm[2];
                vel_batch[b * 3] = body.vel_mm_s[0];
                vel_batch[b * 3 + 1] = body.vel_mm_s[1];
                vel_batch[b * 3 + 2] = body.vel_mm_s[2];
            }
            integrate_bodies_q16_batch(&mut pos_batch, &vel_batch, DT_60HZ_Q16, use_simd);
            for (b, body) in self.bodies.iter_mut().enumerate() {
                body.tilde_pos_mm = [pos_batch[b * 3], pos_batch[b * 3 + 1], pos_batch[b * 3 + 2]];
                body.tilde_quat_q30 = quat_integrate_omega(body.quat_q30, body.omega_mrad_s);
            }

            // Step 3: Warm-start AVBD dual multipliers & run 4x swept-segment CCD across all 4 weapon pairs!
            self.detect_weapon_contacts_swept_ccd(&targets, use_simd);

            // Step 4: SIGGRAPH 2025 AVBD — 4 iterations of 6×6 pure-integer LDLᵀ block descent!
            for _iter in 0..AVBD_ITERS {
                for b in 0..TOTAL_BODIES {
                    self.solve_avbd_body_block(b, &targets);
                }
                self.update_avbd_contact_duals();
            }

            // Step 5: Exact post-solve non-penetration audit & implicit Euler velocity update!
            let mut tick_max_pen_um = 0i32;
            let mut any_contact_active = false;
            let mut active_bind_point = self.bind_point_mm;

            for c in &mut self.contacts {
                if !c.active {
                    continue;
                }
                let ((a_p, a_q), (b_p, b_q)) = weapon_pair_segments(&self.bodies, c.pair_kind);
                let cl = segment_segment_closest_mm(a_p, a_q, b_p, b_q);
                let r_sum_um = c.r_sum_mm * 1_000;
                let pen_um = (r_sum_um - cl.dist_um).max(0);
                // If extreme impulse leaves > 400 um residual after 4 AVBD passes, apply a symmetric
                // exact projection directly onto the two weapon bodies (keeping residual strictly <= 0.4 mm!).
                if pen_um > 400 {
                    let sep_now = vec_sub(cl.c1_mm, cl.c2_mm);
                    let push_dir = if vec_len_mm(sep_now) > 1 {
                        vec_normalize_q16(sep_now)
                    } else {
                        c.normal_q16
                    };
                    let push_mm = ((pen_um + 1_600) / 2_000).max(1);
                    let delta = [
                        ((push_dir[0] as i64 * push_mm as i64) >> 16) as i32,
                        ((push_dir[1] as i64 * push_mm as i64) >> 16) as i32,
                        ((push_dir[2] as i64 * push_mm as i64) >> 16) as i32,
                    ];
                    let w0 = BODY_WEAPON;
                    let w1 = BODIES_PER_DUELIST + BODY_WEAPON;
                    self.bodies[w0].pos_mm = vec_add(self.bodies[w0].pos_mm, delta);
                    self.bodies[w1].pos_mm = vec_sub(self.bodies[w1].pos_mm, delta);
                    let ((a_p2, a_q2), (b_p2, b_q2)) =
                        weapon_pair_segments(&self.bodies, c.pair_kind);
                    let cl2 = segment_segment_closest_mm(a_p2, a_q2, b_p2, b_q2);
                    c.residual_pen_um = (r_sum_um - cl2.dist_um).max(0);
                    active_bind_point = [
                        (cl2.c1_mm[0] + cl2.c2_mm[0]) / 2,
                        (cl2.c1_mm[1] + cl2.c2_mm[1]) / 2,
                        (cl2.c1_mm[2] + cl2.c2_mm[2]) / 2,
                    ];
                } else {
                    c.residual_pen_um = pen_um;
                    active_bind_point = [
                        (cl.c1_mm[0] + cl.c2_mm[0]) / 2,
                        (cl.c1_mm[1] + cl.c2_mm[1]) / 2,
                        (cl.c1_mm[2] + cl.c2_mm[2]) / 2,
                    ];
                }
                tick_max_pen_um = tick_max_pen_um.max(c.residual_pen_um);
                any_contact_active = true;
            }

            // Implicit Euler velocity extraction (clamped for unconditional stability — RK-04).
            for body in &mut self.bodies {
                let dp = vec_sub(body.pos_mm, body.prev_pos_mm);
                body.vel_mm_s = [
                    (dp[0].saturating_mul(60)).clamp(-28_000, 28_000),
                    (dp[1].saturating_mul(60)).clamp(-28_000, 28_000),
                    (dp[2].saturating_mul(60)).clamp(-28_000, 28_000),
                ];
                let (dtheta_urad, _) = quat_error_urad_and_mdeg(body.quat_q30, body.prev_quat_q30);
                // omega_mrad_s = (dtheta_urad * 60) / 1000
                body.omega_mrad_s = [
                    ((dtheta_urad[0] * 60) / 1_000).clamp(-35_000, 35_000) as i32,
                    ((dtheta_urad[1] * 60) / 1_000).clamp(-35_000, 35_000) as i32,
                    ((dtheta_urad[2] * 60) / 1_000).clamp(-35_000, 35_000) as i32,
                ];
            }

            // Update bind counters & emit steel-on-steel spark event on fresh bind contact!
            let was_bind = self.bind_active;
            self.bind_active = any_contact_active;
            self.last_tick_penetration_um = tick_max_pen_um;
            if tick_max_pen_um > self.max_penetration_um {
                self.max_penetration_um = tick_max_pen_um;
            }
            if any_contact_active {
                self.bind_point_mm = active_bind_point;
                self.bind_ticks_streak += 1;
                self.bind_recovery_ticks = 0;
                if !was_bind {
                    self.bind_events_total += 1;
                    // Small deterministic spark jitter via named `RngStreamId::Battle` stream.
                    let battle_rng = self.rng.stream(RngStreamId::Battle);
                    let jx = battle_rng.range_i32(-12_000, 12_000);
                    let jy = battle_rng.range_i32(28_000, 56_000);
                    let jz = battle_rng.range_i32(-12_000, 12_000);
                    let spark_dir = vec_normalize_q16([jx, jy, jz]);
                    self.push_ev(PocVfxEvent {
                        tick: self.tick,
                        kind: PocVfxEventKind::BladeBindSpark,
                        origin_mm: active_bind_point,
                        dir_q16: spark_dir,
                        intensity_bps: 9_200,
                        target_duelist: 255,
                    });
                }
            } else {
                self.bind_ticks_streak = 0;
                if was_bind {
                    // Brief critically-damped recoil settle window after steel clash separation.
                    self.bind_recovery_ticks = 4;
                } else if self.bind_recovery_ticks > 0 {
                    self.bind_recovery_ticks -= 1;
                }
            }

            // Measure instantaneous Dual-Space Stable-PD free-swing pose tracking error
            // (strictly on unobstructed free-swing ticks, outside active bind & recoil recovery).
            let mut max_free_err_mdeg = 0i32;
            if !any_contact_active && self.bind_recovery_ticks == 0 {
                for (d, target) in targets.iter().enumerate() {
                    if matches!(target.guard, PocGuardStance::RagdollFalling) {
                        continue;
                    }
                    let wb = &self.bodies[d * BODIES_PER_DUELIST + BODY_WEAPON];
                    let (_, err_mdeg) =
                        quat_error_urad_and_mdeg(target.weapon_quat_q30, wb.quat_q30);
                    self.free_swing_err_sq_sum += (err_mdeg as u128) * (err_mdeg as u128);
                    self.free_swing_samples += 1;
                    if err_mdeg > max_free_err_mdeg {
                        max_free_err_mdeg = err_mdeg;
                    }
                }
            }
            self.last_free_swing_err_mdeg = max_free_err_mdeg;

            self.sync_duelist_snapshots(&targets);
        }

        /// Broadphase (AVX2/scalar bit-exact) + `4×` swept-segment CCD across all 4 weapon pairs.
        fn detect_weapon_contacts_swept_ccd(
            &mut self,
            targets: &[DuelistTargets; 2],
            use_simd: bool,
        ) {
            if matches!(targets[0].guard, PocGuardStance::RagdollFalling)
                || matches!(targets[1].guard, PocGuardStance::RagdollFalling)
            {
                for c in &mut self.contacts {
                    c.active = false;
                    c.lambda_n = 0;
                    c.lambda_t = 0;
                }
                return;
            }

            let w0 = &self.bodies[BODY_WEAPON];
            let w1 = &self.bodies[BODIES_PER_DUELIST + BODY_WEAPON];

            // Compute start (prev) and predicted end (target-guided sweep) segments for both weapons.
            let (a0_bp, a0_bq) = blade_segment_from_pose(w0.prev_pos_mm, w0.prev_quat_q30);
            let (a1_bp, a1_bq) =
                blade_segment_from_pose(targets[0].weapon_pos_mm, targets[0].weapon_quat_q30);
            let (a0_gp, a0_gq) = crossguard_segment_from_pose(w0.prev_pos_mm, w0.prev_quat_q30);
            let (a1_gp, a1_gq) =
                crossguard_segment_from_pose(targets[0].weapon_pos_mm, targets[0].weapon_quat_q30);

            let (b0_bp, b0_bq) = blade_segment_from_pose(w1.prev_pos_mm, w1.prev_quat_q30);
            let (b1_bp, b1_bq) =
                blade_segment_from_pose(targets[1].weapon_pos_mm, targets[1].weapon_quat_q30);
            let (b0_gp, b0_gq) = crossguard_segment_from_pose(w1.prev_pos_mm, w1.prev_quat_q30);
            let (b1_gp, b1_gq) =
                crossguard_segment_from_pose(targets[1].weapon_pos_mm, targets[1].weapon_quat_q30);

            // Pack 4 pair midpoints into AVX2/scalar broadphase check (`4` pairs in one SIMD pass!).
            let mid = |p: [i32; 3], q: [i32; 3]| {
                [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2, (p[2] + q[2]) / 2]
            };
            let ma_b = mid(a1_bp, a1_bq);
            let ma_g = mid(a1_gp, a1_gq);
            let mb_b = mid(b1_bp, b1_bq);
            let mb_g = mid(b1_gp, b1_gq);

            let ax = [ma_b[0], ma_b[0], ma_g[0], ma_g[0]];
            let ay = [ma_b[1], ma_b[1], ma_g[1], ma_g[1]];
            let az = [ma_b[2], ma_b[2], ma_g[2], ma_g[2]];
            let bx = [mb_b[0], mb_g[0], mb_b[0], mb_g[0]];
            let by = [mb_b[1], mb_g[1], mb_b[1], mb_g[1]];
            let bz = [mb_b[2], mb_g[2], mb_b[2], mb_g[2]];
            let pair_dist_sq = broadphase_dist_sq_4(&ax, &ay, &az, &bx, &by, &bz, use_simd);
            // Generous bounding radius per pair (blade half-len 550 + sweep 500 -> 1_650 mm cutoff).
            const BROADPHASE_LIMIT_SQ: [i64; 4] =
                [1_650 * 1_650, 1_250 * 1_250, 1_250 * 1_250, 700 * 700];
            let pair_specs = [
                (
                    0u8,
                    BLADE_RADIUS_MM + BLADE_RADIUS_MM,
                    a0_bp,
                    a0_bq,
                    a1_bp,
                    a1_bq,
                    b0_bp,
                    b0_bq,
                    b1_bp,
                    b1_bq,
                ),
                (
                    1u8,
                    BLADE_RADIUS_MM + CROSSGUARD_RADIUS_MM,
                    a0_bp,
                    a0_bq,
                    a1_bp,
                    a1_bq,
                    b0_gp,
                    b0_gq,
                    b1_gp,
                    b1_gq,
                ),
                (
                    2u8,
                    CROSSGUARD_RADIUS_MM + BLADE_RADIUS_MM,
                    a0_gp,
                    a0_gq,
                    a1_gp,
                    a1_gq,
                    b0_bp,
                    b0_bq,
                    b1_bp,
                    b1_bq,
                ),
                (
                    3u8,
                    CROSSGUARD_RADIUS_MM + CROSSGUARD_RADIUS_MM,
                    a0_gp,
                    a0_gq,
                    a1_gp,
                    a1_gq,
                    b0_gp,
                    b0_gq,
                    b1_gp,
                    b1_gq,
                ),
            ];

            for (idx, &(kind, r_sum, p0a, q0a, p1a, q1a, p0b, q0b, p1b, q1b)) in
                pair_specs.iter().enumerate()
            {
                if pair_dist_sq[idx] > BROADPHASE_LIMIT_SQ[idx] {
                    self.contacts[idx].active = false;
                    self.contacts[idx].lambda_n = 0;
                    self.contacts[idx].lambda_t = 0;
                    continue;
                }
                if let Some(hit) =
                    swept_segment_ccd_4x(p0a, q0a, p1a, q1a, p0b, q0b, p1b, q1b, r_sum)
                {
                    let c = &mut self.contacts[idx];
                    let was_active = c.active;
                    c.active = true;
                    c.pair_kind = kind;
                    c.r_sum_mm = r_sum;
                    c.normal_q16 = hit.normal_q16;
                    // Build deterministic orthogonal tangent along blade axis for Coulomb sliding friction.
                    let blade_dir = vec_normalize_q16(vec_sub(q1a, p1a));
                    let ndotb = (vec_dot_i64(hit.normal_q16, blade_dir) >> 16) as i32;
                    let tang_raw = [
                        blade_dir[0] - (((hit.normal_q16[0] as i64) * (ndotb as i64)) >> 16) as i32,
                        blade_dir[1] - (((hit.normal_q16[1] as i64) * (ndotb as i64)) >> 16) as i32,
                        blade_dir[2] - (((hit.normal_q16[2] as i64) * (ndotb as i64)) >> 16) as i32,
                    ];
                    c.tangent_q16 = vec_normalize_q16(tang_raw);
                    c.point_mm = [
                        (hit.closest.c1_mm[0] + hit.closest.c2_mm[0]) / 2,
                        (hit.closest.c1_mm[1] + hit.closest.c2_mm[1]) / 2,
                        (hit.closest.c1_mm[2] + hit.closest.c2_mm[2]) / 2,
                    ];
                    c.s_a_bps = hit.closest.s_bps;
                    c.s_b_bps = hit.closest.t_bps;
                    c.residual_pen_um = hit.pen_um;
                    // Earlier TOI inside the tick implies higher impact velocity -> stiffer initial penalty.
                    let toi_boost = ((Q16_ONE - hit.toi_q16).max(0) as i64 * 4) + 520_000;
                    if was_active {
                        // AVBD warm-start scaling `lambda^(0) = gamma * lambda_prev`
                        c.lambda_n = (c.lambda_n * AVBD_GAMMA_BPS) / (BPS_ONE as i64);
                        c.lambda_t = (c.lambda_t * AVBD_GAMMA_BPS) / (BPS_ONE as i64);
                        c.k_n = ((c.k_n * 8_500) / 10_000).max(toi_boost);
                    } else {
                        c.lambda_n = 0;
                        c.lambda_t = 0;
                        c.k_n = toi_boost;
                        c.k_t = 140_000;
                    }
                } else {
                    self.contacts[idx].active = false;
                    self.contacts[idx].lambda_n = 0;
                    self.contacts[idx].lambda_t = 0;
                }
            }
        }

        /// One local `6×6` AVBD block-coordinate descent update for body `b`:
        /// combines Inertial Prediction + Dual-Space Stable-PD (world-space anchor +
        /// torque-capped parent-space joint muscle) + Augmented Lagrangian Blade Contacts!
        #[allow(clippy::needless_range_loop)]
        fn solve_avbd_body_block(&mut self, b: usize, targets: &[DuelistTargets; 2]) {
            let duelist_idx = b / BODIES_PER_DUELIST;
            let part = b % BODIES_PER_DUELIST;
            let t = &targets[duelist_idx];
            let body = self.bodies[b];

            // 1. Inertial term: H = M / h^2, g = (M / h^2) * (x - tilde_x)
            let mut h = [[0i64; 6]; 6];
            let mut g = [0i64; 6];
            let m = body.mass_h2;
            let iner = body.inertia_h2;

            let dx_in = vec_sub(body.pos_mm, body.tilde_pos_mm);
            let (dth_in_urad, _) = quat_error_urad_and_mdeg(body.quat_q30, body.tilde_quat_q30);
            for a in 0..3 {
                h[a][a] = m;
                g[a] = m * (dx_in[a] as i64);
                h[3 + a][3 + a] = iner;
                // Convert urad -> mrad-scaled gradient matching LDLT_SOL_SCALE = 1000
                g[3 + a] = (iner * dth_in_urad[a]) / 1_000;
            }

            // Check if this duelist's weapon is currently constrained by an active blade/crossguard bind.
            let in_weapon_bind = self.contacts.iter().any(|c| c.active);

            // 2. Dual-Space Stable-PD World-Space Pose Anchor (Tan et al. 2011 implicit next-step PD)
            //    Gives razor-crisp free-swing authority (`<= 2.0°` RMS) while letting hard AVBD
            //    contact stiffness overpower muscle torque cleanly during steel-on-steel binds!
            let (target_pos, target_quat, kp_lin, kd_lin, kp_ang, kd_ang) = match part {
                BODY_TORSO => (
                    t.torso_pos_mm,
                    t.torso_quat_q30,
                    120_000i64,
                    42_000i64,
                    110_000i64,
                    38_000i64,
                ),
                BODY_SWORD_ARM => {
                    let scale = if in_weapon_bind { 24 } else { 100 };
                    (
                        t.arm_pos_mm,
                        t.arm_quat_q30,
                        (180_000 * scale) / 100,
                        (38_000 * scale) / 100,
                        (220_000 * scale) / 100,
                        (36_000 * scale) / 100,
                    )
                }
                _ => {
                    // WeaponBlade+Crossguard: stiff implicit world-space anchor when unobstructed
                    // (`<= 1.0 deg` tracking error), yielding cleanly under torque cap during steel binds!
                    let scale = if in_weapon_bind { 12 } else { 100 };
                    (
                        t.weapon_pos_mm,
                        t.weapon_quat_q30,
                        (180_000 * scale) / 100,
                        (44_000 * scale) / 100,
                        (260_000 * scale) / 100,
                        (48_000 * scale) / 100,
                    )
                }
            };

            let pos_err = vec_sub(body.pos_mm, target_pos);
            let (ang_err_urad, _) = quat_error_urad_and_mdeg(target_quat, body.quat_q30);
            let (cur_dth_urad, _) = quat_error_urad_and_mdeg(body.quat_q30, body.prev_quat_q30);
            let v_ff = if part == BODY_WEAPON {
                t.weapon_vel_ff_mm_s
            } else {
                [0, 0, 0]
            };
            let w_ff = if part == BODY_WEAPON {
                t.weapon_omega_ff_mrad_s
            } else {
                [0, 0, 0]
            };

            let tau_cap = t.tau_max_muscle;
            for a in 0..3 {
                // World-space linear Stable-PD
                let h_lin = kp_lin + kd_lin;
                let mut f_lin = kp_lin * (pos_err[a] as i64)
                    + kd_lin
                        * ((body.pos_mm[a] - body.prev_pos_mm[a]) as i64
                            - ((v_ff[a] as i64 * DT_60HZ_Q16 as i64) >> 16));
                if in_weapon_bind && part != BODY_TORSO {
                    f_lin = f_lin.clamp(-tau_cap, tau_cap);
                }
                h[a][a] += h_lin;
                g[a] += f_lin;

                // World-space angular Stable-PD (`ang_err = target - current`, velocity damping matches feedforward)
                let h_ang = kp_ang + kd_ang;
                let desired_dth_urad = ((w_ff[a] as i64) * (DT_60HZ_Q16 as i64) * 1_000) >> 16;
                let mut f_ang = -(kp_ang * ang_err_urad[a]) / 1_000
                    + (kd_ang * (cur_dth_urad[a] - desired_dth_urad)) / 1_000;
                if in_weapon_bind && part != BODY_TORSO {
                    f_ang = f_ang.clamp(-tau_cap, tau_cap);
                }
                h[3 + a][3 + a] += h_ang;
                g[3 + a] += f_ang;
            }

            // 3. Parent-Space Joint Muscle Coupling (Torso <-> SwordArm <-> WeaponBlade)
            //    Tracks exact target relative offset/orientation (zero unobstructed bias!) while
            //    transmitting steel-on-steel bind recoil physically from Blade -> SwordArm -> Torso!
            let base = duelist_idx * BODIES_PER_DUELIST;
            if part == BODY_SWORD_ARM {
                let torso = self.bodies[base + BODY_TORSO];
                let weapon = self.bodies[base + BODY_WEAPON];
                let expected_off = vec_sub(t.arm_pos_mm, t.torso_pos_mm);
                let actual_off = vec_sub(body.pos_mm, torso.pos_mm);
                let shoulder_err = vec_sub(actual_off, expected_off);
                let expected_grip = vec_sub(t.arm_pos_mm, t.weapon_pos_mm);
                let actual_grip = vec_sub(body.pos_mm, weapon.pos_mm);
                let grip_err = vec_sub(actual_grip, expected_grip);
                let k_shoulder = 44_000i64;
                let k_wrist = if in_weapon_bind { 72_000i64 } else { 20_000i64 };
                for a in 0..3 {
                    h[a][a] += k_shoulder + k_wrist;
                    g[a] += (k_shoulder * shoulder_err[a] as i64).clamp(-tau_cap, tau_cap)
                        + (k_wrist * grip_err[a] as i64).clamp(-tau_cap, tau_cap);
                }
            } else if part == BODY_WEAPON {
                let arm = self.bodies[base + BODY_SWORD_ARM];
                let expected_grip = vec_sub(t.weapon_pos_mm, t.arm_pos_mm);
                let actual_grip = vec_sub(body.pos_mm, arm.pos_mm);
                let grip_err = vec_sub(actual_grip, expected_grip);
                let k_grip = if in_weapon_bind { 54_000i64 } else { 18_000i64 };
                // Exact parent-space desired orientation: `q_parent = (target_w * conj(target_arm)) * arm_cur`
                let q_rel_target = quat_mul_q30(t.weapon_quat_q30, quat_conj_q30(t.arm_quat_q30));
                let q_parent_weapon = quat_mul_q30(q_rel_target, arm.quat_q30);
                let (rel_q_err, _) = quat_error_urad_and_mdeg(q_parent_weapon, body.quat_q30);
                let k_wrist_ang = if in_weapon_bind { 48_000i64 } else { 16_000i64 };
                for a in 0..3 {
                    h[a][a] += k_grip;
                    g[a] += (k_grip * grip_err[a] as i64).clamp(-tau_cap, tau_cap);
                    h[3 + a][3 + a] += k_wrist_ang;
                    g[3 + a] += (-(k_wrist_ang * rel_q_err[a]) / 1_000).clamp(-tau_cap, tau_cap);
                }
            }

            // 4. Hard AVBD Weapon-on-Weapon Contact & Crossguard Catch Constraints (`H += k * J^T J`)
            if part == BODY_WEAPON {
                let sign: i64 = if duelist_idx == 0 { 1 } else { -1 };
                for c in &self.contacts {
                    if !c.active {
                        continue;
                    }
                    let ((a_p, a_q), (b_p, b_q)) = weapon_pair_segments(&self.bodies, c.pair_kind);
                    let cl = segment_segment_closest_mm(a_p, a_q, b_p, b_q);
                    let r_sum_um = c.r_sum_mm * 1_000;
                    // Signed constraint violation C_n > 0 when penetrating (`r_sum - dist`, micrometer precision).
                    let pen_um_i64 = (r_sum_um - cl.dist_um) as i64;
                    let eff_force_n = (c.lambda_n + (c.k_n * pen_um_i64) / 1_000).max(0);
                    if pen_um_i64 <= 0 && eff_force_n == 0 {
                        continue;
                    }

                    // Generalized 6-vector Jacobian `J_n = [sign * n, sign * (r_arm × n)]`
                    // scaled cleanly to Q16 (`65_536 = 1.0`) for translation and lever-arm rotation!
                    let r_arm = vec_sub(c.point_mm, body.pos_mm); // mm from hilt to bind point
                    let rxn = vec_cross_i64(r_arm, c.normal_q16);
                    // Convert lever arm `mm * Q16 / 1000` -> Q16 angular Jacobian (meters * unit normal)
                    let j_n: [i64; 6] = [
                        sign * (c.normal_q16[0] as i64),
                        sign * (c.normal_q16[1] as i64),
                        sign * (c.normal_q16[2] as i64),
                        (sign * rxn[0]) / 1_000,
                        (sign * rxn[1]) / 1_000,
                        (sign * rxn[2]) / 1_000,
                    ];

                    // Add rank-1 SPD Hessian `k_n * J_n^T J_n` in exact `i128` before `>> 32`!
                    for row in 0..6 {
                        g[row] -= ((eff_force_n as i128 * j_n[row] as i128) >> 16) as i64;
                        for col in 0..6 {
                            let kh = ((c.k_n as i128 * j_n[row] as i128 * j_n[col] as i128) >> 32)
                                as i64;
                            h[row][col] = h[row][col].saturating_add(kh);
                        }
                    }

                    // Coulomb Tangential Friction along blade axis (`|lambda_t| <= mu * lambda_n`)
                    if c.lambda_t != 0 {
                        let rxt = vec_cross_i64(r_arm, c.tangent_q16);
                        let j_t: [i64; 6] = [
                            sign * (c.tangent_q16[0] as i64),
                            sign * (c.tangent_q16[1] as i64),
                            sign * (c.tangent_q16[2] as i64),
                            (sign * rxt[0]) / 1_000,
                            (sign * rxt[1]) / 1_000,
                            (sign * rxt[2]) / 1_000,
                        ];
                        for row in 0..6 {
                            g[row] += ((c.lambda_t as i128 * j_t[row] as i128) >> 16) as i64;
                            for col in 0..6 {
                                let kht = ((c.k_t as i128 * j_t[row] as i128 * j_t[col] as i128)
                                    >> 32) as i64;
                                h[row][col] = h[row][col].saturating_add(kht);
                            }
                        }
                    }
                }
            }

            // 5. Solve `H * dx = -g` via pure-integer `6×6` SPD `LDLᵀ`!
            let dx_scaled = solve_spd_6x6_ldlt(&h, &g);

            // Convert micrometer/microradian increments safely to millimeter / Q30 updates.
            let dp_mm = [
                (dx_scaled[0] / 1_000).clamp(-450, 450) as i32,
                (dx_scaled[1] / 1_000).clamp(-450, 450) as i32,
                (dx_scaled[2] / 1_000).clamp(-450, 450) as i32,
            ];
            let rot_lim = if in_weapon_bind { 300_000 } else { 1_100_000 };
            let dtheta_urad = [
                dx_scaled[3].clamp(-rot_lim, rot_lim),
                dx_scaled[4].clamp(-rot_lim, rot_lim),
                dx_scaled[5].clamp(-rot_lim, rot_lim),
            ];

            let b_mut = &mut self.bodies[b];
            b_mut.pos_mm = vec_add(b_mut.pos_mm, dp_mm);
            let dq = quat_from_rotvec_urad(dtheta_urad);
            b_mut.quat_q30 = quat_mul_q30(dq, b_mut.quat_q30);
        }

        /// AVBD dual multiplier + Coulomb friction cone projection + adaptive penalty update.
        fn update_avbd_contact_duals(&mut self) {
            let w0 = self.bodies[BODY_WEAPON];
            let w1 = self.bodies[BODIES_PER_DUELIST + BODY_WEAPON];
            let rel_dp = vec_sub(
                vec_sub(w0.pos_mm, w0.prev_pos_mm),
                vec_sub(w1.pos_mm, w1.prev_pos_mm),
            );

            for c in &mut self.contacts {
                if !c.active {
                    continue;
                }
                let ((a_p, a_q), (b_p, b_q)) = weapon_pair_segments(&self.bodies, c.pair_kind);
                let cl = segment_segment_closest_mm(a_p, a_q, b_p, b_q);
                let r_sum_um = c.r_sum_mm * 1_000;
                let pen_um = (r_sum_um - cl.dist_um) as i64;
                // Unilateral normal multiplier: lambda_n <- max(0, lambda_n + k_n * C_n)
                c.lambda_n = (c.lambda_n + (c.k_n * pen_um) / 1_000).clamp(0, 60_000_000);
                // Coulomb tangential slip projection: |lambda_t| <= mu * lambda_n
                let slip_t_mm = vec_dot_i64(rel_dp, c.tangent_q16) >> 16;
                let max_t = (c.lambda_n * STEEL_MU_BPS) / (BPS_ONE as i64);
                c.lambda_t = (c.lambda_t + c.k_t * slip_t_mm).clamp(-max_t, max_t);
                // Adaptive penalty growth: k_n <- min(k_max, k_n + beta * |C_n|)
                if pen_um > 0 {
                    c.k_n = (c.k_n + (AVBD_BETA * pen_um.max(1_000)) / 1_000).min(AVBD_K_MAX);
                }
            }
        }

        /// Emit deterministic R0 visual/audio triggers locked to the 5 showcase beats.
        fn emit_r0_choreography_events(&mut self, tick: u64) {
            let hero_tip = self.duelists[0].blade_tip_mm;
            let opp_pos = self.duelists[1].pos_mm;
            let hero_dir = vec_normalize_q16([
                sin_mrad_bps(self.duelists[0].facing_yaw_mrad),
                0,
                cos_mrad_bps(self.duelists[0].facing_yaw_mrad),
            ]);

            match tick {
                // Beat 0: Water Slash ribbon right before poc_01 (frame 44)
                42 => {
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::WaterSlashRibbon,
                        origin_mm: hero_tip,
                        dir_q16: hero_dir,
                        intensity_bps: 9_600,
                        target_duelist: 1,
                    });
                }
                // Beat 1: Zwerchhau Fire Spell arcs + Pyro 8x8 FlipBook detonation
                118 | 144 => {
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::FireSpellArc,
                        origin_mm: hero_tip,
                        dir_q16: hero_dir,
                        intensity_bps: 9_400,
                        target_duelist: 1,
                    });
                }
                176 => {
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::PyroDetonation,
                        origin_mm: [0, 180, 0],
                        dir_q16: [0, Q16_ONE, 0],
                        intensity_bps: 10_000,
                        target_duelist: 1,
                    });
                    self.duelists[1].hp_bps = self.duelists[1].hp_bps.saturating_sub(2_200);
                    self.duelists[1].posture_bps =
                        self.duelists[1].posture_bps.saturating_sub(4_600);
                }
                // Beat 2: Crawling Lightning + POM fissure + WineJar RBD VAT shatter + Wet Blood
                218 | 248 => {
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::LightningCrawl,
                        origin_mm: [opp_pos[0], opp_pos[1] + 950, opp_pos[2]],
                        dir_q16: [0, Q16_ONE, 0],
                        intensity_bps: 9_500,
                        target_duelist: 1,
                    });
                }
                262 => {
                    self.wine_jar_shattered = true;
                    self.wine_jar_break_tick = tick;
                    self.duelists[1].hp_bps = self.duelists[1].hp_bps.saturating_sub(2_600);
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::WineJarShatter,
                        origin_mm: [
                            ZONE3_WINE_JAR_POS_MM[0],
                            ZONE3_WINE_JAR_POS_MM[1] + 420,
                            ZONE3_WINE_JAR_POS_MM[2],
                        ],
                        dir_q16: hero_dir,
                        intensity_bps: 10_000,
                        target_duelist: 255,
                    });
                }
                266 => {
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::WetBloodSplatter,
                        origin_mm: [opp_pos[0], 15, opp_pos[2]],
                        dir_q16: hero_dir,
                        intensity_bps: 9_000,
                        target_duelist: 1,
                    });
                }
                296 => {
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::WaterSlashRibbon,
                        origin_mm: hero_tip,
                        dir_q16: hero_dir,
                        intensity_bps: 9_200,
                        target_duelist: 1,
                    });
                }
                // Beat 3: Zone 2 Staircase Shove -> 15-Body Active Ragdoll Auto-Roll
                372 => {
                    self.stair_shove_triggered = true;
                    self.stair_shove_tick = tick;
                    self.stair_shove_impulse_mm_s = [180, 1_150, 4_800];
                    self.duelists[1].in_ragdoll = true;
                    self.duelists[1].ragdoll_trigger_tick = tick;
                    self.duelists[1].ragdoll_impulse_mm_s = self.stair_shove_impulse_mm_s;
                    self.duelists[1].posture_bps = 0;
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::StairShoveImpact,
                        origin_mm: [opp_pos[0], opp_pos[1] + 1_050, opp_pos[2]],
                        dir_q16: [0, 14_000, 64_000],
                        intensity_bps: 9_800,
                        target_duelist: 1,
                    });
                }
                454 => {
                    self.duelists[1].in_ragdoll = false;
                    self.duelists[1].posture_bps = 6_500;
                }
                // Beat 4: Zone 4 Circle Divin Chladni Sand Resonance + Water/Fire Finale
                488 => {
                    self.chladni_mode_m = 3;
                    self.chladni_mode_n = 5;
                    self.chladni_freq_mhz = 1_600;
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::ChladniResonancePulse,
                        origin_mm: ZONE4_BAGUA_CENTER_MM,
                        dir_q16: [0, Q16_ONE, 0],
                        intensity_bps: 9_500,
                        target_duelist: 255,
                    });
                }
                502 => {
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::WaterSlashRibbon,
                        origin_mm: hero_tip,
                        dir_q16: hero_dir,
                        intensity_bps: 9_400,
                        target_duelist: 1,
                    });
                }
                526 => {
                    self.chladni_mode_m = 4;
                    self.chladni_mode_n = 7;
                    self.chladni_freq_mhz = 2_200;
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::ChladniResonancePulse,
                        origin_mm: ZONE4_BAGUA_CENTER_MM,
                        dir_q16: [0, Q16_ONE, 0],
                        intensity_bps: 10_000,
                        target_duelist: 255,
                    });
                }
                532 => {
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::FireSpellArc,
                        origin_mm: hero_tip,
                        dir_q16: hero_dir,
                        intensity_bps: 9_600,
                        target_duelist: 1,
                    });
                }
                574 => {
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::PyroDetonation,
                        origin_mm: ZONE4_BAGUA_CENTER_MM,
                        dir_q16: [0, Q16_ONE, 0],
                        intensity_bps: 9_800,
                        target_duelist: 255,
                    });
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::ChladniResonancePulse,
                        origin_mm: ZONE4_BAGUA_CENTER_MM,
                        dir_q16: [0, Q16_ONE, 0],
                        intensity_bps: 9_600,
                        target_duelist: 255,
                    });
                }
                _ => {}
            }
        }

        /// Mirror solved 3-body rigid state into `PocDuelistState` snapshots (strictly integer).
        fn sync_duelist_snapshots(&mut self, targets: &[DuelistTargets; 2]) {
            for (d, target) in targets.iter().enumerate() {
                let base = d * BODIES_PER_DUELIST;
                let torso = self.bodies[base + BODY_TORSO];
                let arm = self.bodies[base + BODY_SWORD_ARM];
                let weapon = self.bodies[base + BODY_WEAPON];
                let (hilt_mm, tip_mm) = blade_segment_from_pose(weapon.pos_mm, weapon.quat_q30);
                let (guard_l_mm, guard_r_mm) =
                    crossguard_segment_from_pose(weapon.pos_mm, weapon.quat_q30);
                let prev_tip = blade_segment_from_pose(weapon.prev_pos_mm, weapon.prev_quat_q30).1;
                let tip_vel = [
                    (tip_mm[0] - prev_tip[0]).saturating_mul(60),
                    (tip_mm[1] - prev_tip[1]).saturating_mul(60),
                    (tip_mm[2] - prev_tip[2]).saturating_mul(60),
                ];
                let (_, pd_err_mdeg) =
                    quat_error_urad_and_mdeg(target.weapon_quat_q30, weapon.quat_q30);

                let prev_root = self.duelists[d].pos_mm;
                let new_root = target.root_pos_mm;
                let root_vel = if target.force_snap {
                    [0, 0, 0]
                } else {
                    [
                        (new_root[0] - prev_root[0]).saturating_mul(60),
                        (new_root[1] - prev_root[1]).saturating_mul(60),
                        (new_root[2] - prev_root[2]).saturating_mul(60),
                    ]
                };

                let ds = &mut self.duelists[d];
                ds.pos_mm = new_root;
                ds.vel_mm_s = root_vel;
                ds.facing_yaw_mrad = target.facing_yaw_mrad;
                ds.torso_quat_q30 = torso.quat_q30;
                ds.sword_hand_pos_mm = arm.pos_mm;
                ds.sword_hand_quat_q30 = arm.quat_q30;
                ds.blade_hilt_mm = hilt_mm;
                ds.blade_tip_mm = tip_mm;
                ds.blade_quat_q30 = weapon.quat_q30;
                ds.crossguard_l_mm = guard_l_mm;
                ds.crossguard_r_mm = guard_r_mm;
                ds.blade_vel_tip_mm_s = tip_vel;
                let in_bind_or_recoil = self.bind_active || self.bind_recovery_ticks > 0;
                ds.guard = if in_bind_or_recoil && !ds.in_ragdoll {
                    PocGuardStance::BindRecoil
                } else {
                    target.guard
                };
                ds.attack_phase_bps = target.attack_phase_bps;
                ds.in_bind = self.bind_active && !ds.in_ragdoll;
                ds.pd_pose_err_mdeg = if in_bind_or_recoil { 0 } else { pd_err_mdeg };
                ds.blade_penetration_um = self.last_tick_penetration_um;
            }
        }

        /// Canonical `blake3` state digest hashing every authoritative body, contact, RNG cursor,
        /// and event counter (100% bit-exact across replays, threads, and AVX2 vs scalar!).
        pub fn state_hash(&self) -> StateHash {
            let mut h = StateHasher::from_domain(b"jianghu.poc.layer_a.avbd.r0.v1");
            h.u8(self.scenario as u8)
                .u64(self.tick)
                .u32(self.bind_events_total)
                .u32(self.bind_ticks_streak)
                .u8(u8::from(self.bind_active))
                .u8(self.bind_recovery_ticks)
                .i32(self.bind_point_mm[0])
                .i32(self.bind_point_mm[1])
                .i32(self.bind_point_mm[2])
                .i32(self.max_penetration_um)
                .u8(u8::from(self.stair_shove_triggered))
                .u8(u8::from(self.wine_jar_shattered))
                .u32(self.chladni_mode_m)
                .u32(self.chladni_mode_n);

            for body in &self.bodies {
                for v in body.pos_mm {
                    h.i32(v);
                }
                for v in body.vel_mm_s {
                    h.i32(v);
                }
                for q in body.quat_q30 {
                    h.i32(q);
                }
                for w in body.omega_mrad_s {
                    h.i32(w);
                }
            }
            for c in &self.contacts {
                h.u8(u8::from(c.active))
                    .i32(c.s_a_bps)
                    .i32(c.s_b_bps)
                    .i32(c.residual_pen_um)
                    .u64(c.lambda_n as u64);
            }
            for (st, dr) in self.rng.all_states() {
                h.u64(st).u64(dr);
            }
            h.finish()
        }

        /// RMS free-swing PD pose tracking error in millidegrees (pure integer via `isqrt_u128`).
        pub fn rms_free_swing_err_mdeg(&self) -> i32 {
            if self.free_swing_samples == 0 {
                return 0;
            }
            let mean_sq = self.free_swing_err_sq_sum / (self.free_swing_samples as u128);
            isqrt_u128(mean_sq) as i32
        }
    }

    trait StateHasherDomainExt {
        fn from_domain(domain: &[u8]) -> StateHasher;
    }

    impl StateHasherDomainExt for StateHasher {
        fn from_domain(domain: &[u8]) -> StateHasher {
            let mut h = StateHash::builder();
            h.bytes(domain);
            h
        }
    }

    /// Compute blade `[hilt, tip]` in world mm from weapon body pose (`local +Y` = blade axis).
    #[inline]
    pub const fn blade_segment_from_pose(
        pos_mm: [i32; 3],
        quat_q30: [i32; 4],
    ) -> ([i32; 3], [i32; 3]) {
        let axis = quat_rotate_vec(quat_q30, [0, BLADE_LEN_MM, 0]);
        (pos_mm, vec_add(pos_mm, axis))
    }

    /// Compute crossguard `[left, right]` in world mm (`local ±X` = crossguard bar).
    #[inline]
    pub const fn crossguard_segment_from_pose(
        pos_mm: [i32; 3],
        quat_q30: [i32; 4],
    ) -> ([i32; 3], [i32; 3]) {
        let half = quat_rotate_vec(quat_q30, [CROSSGUARD_HALF_MM, 0, 0]);
        (vec_sub(pos_mm, half), vec_add(pos_mm, half))
    }

    type Segment3Mm = ([i32; 3], [i32; 3]);
    type WeaponSegmentPair = (Segment3Mm, Segment3Mm);

    #[inline]
    fn weapon_pair_segments(
        bodies: &[RigidBody6D; TOTAL_BODIES],
        pair_kind: u8,
    ) -> WeaponSegmentPair {
        let w0 = &bodies[BODY_WEAPON];
        let w1 = &bodies[BODIES_PER_DUELIST + BODY_WEAPON];
        match pair_kind {
            0 => (
                blade_segment_from_pose(w0.pos_mm, w0.quat_q30),
                blade_segment_from_pose(w1.pos_mm, w1.quat_q30),
            ),
            1 => (
                blade_segment_from_pose(w0.pos_mm, w0.quat_q30),
                crossguard_segment_from_pose(w1.pos_mm, w1.quat_q30),
            ),
            2 => (
                crossguard_segment_from_pose(w0.pos_mm, w0.quat_q30),
                blade_segment_from_pose(w1.pos_mm, w1.quat_q30),
            ),
            _ => (
                crossguard_segment_from_pose(w0.pos_mm, w0.quat_q30),
                crossguard_segment_from_pose(w1.pos_mm, w1.quat_q30),
            ),
        }
    }

    /// Freeform directional guard / cut / thrust / *Zwerchhau* / shove pose generator
    /// mapping `MartialCommand` -> exact 3-body targets (`Torso`, `SwordArm`, `WeaponBlade`).
    pub fn compute_duelist_targets(
        _duelist_idx: usize,
        cmd: MartialCommand,
        prev_weapon_pos: [i32; 3],
        prev_weapon_quat: [i32; 4],
    ) -> DuelistTargets {
        let yaw = cmd.facing_yaw_mrad;
        let sy = sin_mrad_bps(yaw);
        let cy = cos_mrad_bps(yaw);
        // Right-handed Y-up: fwd = (sin(yaw), 0, cos(yaw)), right = (-cos(yaw), 0, sin(yaw))
        let local_to_world = |right_mm: i32, up_mm: i32, fwd_mm: i32| -> [i32; 3] {
            let wx = ((fwd_mm as i64 * sy as i64 - right_mm as i64 * cy as i64) / (BPS_ONE as i64))
                as i32;
            let wz = ((fwd_mm as i64 * cy as i64 + right_mm as i64 * sy as i64) / (BPS_ONE as i64))
                as i32;
            [
                cmd.root_pos_mm[0] + wx,
                cmd.root_pos_mm[1] + up_mm,
                cmd.root_pos_mm[2] + wz,
            ]
        };

        let p_bps = cmd.attack_phase_bps.min(10_000) as i32;
        // Smooth S-curve in bps: 3t^2 - 2t^3
        let smooth_bps = {
            let t = p_bps as i64;
            let t2 = (t * t) / 10_000;
            let t3 = (t2 * t) / 10_000;
            (3 * t2 - 2 * t3).clamp(0, 10_000) as i32
        };

        // Compute local torso twist, hilt offset `(right, up, fwd)`, and blade Euler `(yaw_rel, pitch, roll)` in mrad.
        let (torso_twist, torso_lean, hilt_r, hilt_u, hilt_f, w_yaw_rel, w_pitch, w_roll) =
            match cmd.guard_stance {
                PocGuardStance::CenterGuard => {
                    // Grounded forward-weighted Pflug/Center guard (Longmire Hero silhouette)
                    (120, 85, 110, 1_120, 390, -100, 960, -180)
                }
                PocGuardStance::VomTagHigh => {
                    // Coiled overhead roof guard (Longmire burgundy Opponent silhouette)
                    (-180, -40, 210, 1_560, 220, 160, -240, 260)
                }
                PocGuardStance::AlberLow => (80, 120, 80, 820, 360, 0, 2_180, 0),
                PocGuardStance::SideLeft => (-260, 60, -240, 1_240, 340, -460, 880, -820),
                PocGuardStance::SideRight => (260, 60, 280, 1_240, 340, 460, 880, 820),
                PocGuardStance::DiagonalSlash => {
                    // High-right Oberhau diagonal sweep across center line (`s: 0 -> 10_000`)
                    let twist = -340 + (680 * smooth_bps) / 10_000;
                    let hr = 320 - (620 * smooth_bps) / 10_000;
                    let hu = 1_560 - (480 * smooth_bps) / 10_000;
                    let hf = 240 + (320 * smooth_bps) / 10_000;
                    let wy = 520 - (1_040 * smooth_bps) / 10_000;
                    let wp = 180 + (1_420 * smooth_bps) / 10_000;
                    let wr = 520 - (1_040 * smooth_bps) / 10_000;
                    (twist, 110, hr, hu, hf, wy, wp, wr)
                }
                PocGuardStance::ZwerchhauCrossCut => {
                    // Compound HEMA/Wuxia Zwerchhau / 截剑:
                    // Raises forte & crossguard to brow height (`1_480 mm`) shielding the high line
                    // while whipping the blade horizontally across the opponent's temple/neck!
                    let twist = -420 + (860 * smooth_bps) / 10_000;
                    let hr = 240 - (520 * smooth_bps) / 10_000;
                    let hu = 1_460 + (60 * smooth_bps) / 10_000;
                    let hf = 360 + (180 * smooth_bps) / 10_000;
                    let wy = 720 - (1_480 * smooth_bps) / 10_000;
                    let wp = 1_260; // near-horizontal blade plane at brow/shoulder level
                    let wr = -1_420 + (240 * smooth_bps) / 10_000;
                    (twist, 75, hr, hu, hf, wy, wp, wr)
                }
                PocGuardStance::Thrust => {
                    let ext = (420 * smooth_bps) / 10_000;
                    (180, 140, 70, 1_240, 320 + ext, 0, 1_540, -140)
                }
                PocGuardStance::BindRecoil => {
                    // Absorbing steel clash recoil in mid-high guard
                    (40, 60, 140, 1_320, 410, -80, 1_120, -420)
                }
                PocGuardStance::ShoveImpulse => {
                    // Forward shoulder/pommel push off Zone 2 balcony landing
                    let surge = (280 * smooth_bps) / 10_000;
                    (220, 180, 120, 1_240, 340 + surge, -140, 1_180, -320)
                }
                PocGuardStance::RagdollFalling => {
                    // Layer B 15-body active ragdoll takes visual ownership; Layer A tracks CoM tumble cleanly
                    (0, 650, 160, 820, 200, 0, 1_750, 400)
                }
            };

        let torso_pos_mm = local_to_world(0, 1_020, 20);
        let torso_quat_q30 = quat_from_yxz_mrad(yaw + torso_twist, torso_lean, 0);

        let arm_pos_mm = local_to_world(hilt_r, hilt_u, hilt_f - 30);
        let arm_quat_q30 = quat_from_yxz_mrad(yaw + torso_twist / 2, w_pitch / 2, w_roll / 2);

        let weapon_pos_mm = local_to_world(hilt_r, hilt_u, hilt_f);
        let weapon_quat_q30 = quat_from_yxz_mrad(yaw + w_yaw_rel, w_pitch, w_roll);

        let (weapon_vel_ff_mm_s, weapon_omega_ff_mrad_s) = if cmd.snap_zone {
            ([0, 0, 0], [0, 0, 0])
        } else {
            let dp = vec_sub(weapon_pos_mm, prev_weapon_pos);
            let (dq_urad, _) = quat_error_urad_and_mdeg(weapon_quat_q30, prev_weapon_quat);
            (
                [
                    (dp[0].saturating_mul(60)).clamp(-60_000, 60_000),
                    (dp[1].saturating_mul(60)).clamp(-60_000, 60_000),
                    (dp[2].saturating_mul(60)).clamp(-60_000, 60_000),
                ],
                [
                    ((dq_urad[0] * 60) / 1_000).clamp(-160_000, 160_000) as i32,
                    ((dq_urad[1] * 60) / 1_000).clamp(-160_000, 160_000) as i32,
                    ((dq_urad[2] * 60) / 1_000).clamp(-160_000, 160_000) as i32,
                ],
            )
        };

        let effort = (cmd.muscle_effort_bps.max(2_500)) as i64;
        let tau_max_muscle = (3_200_000 * effort) / (BPS_ONE as i64);

        DuelistTargets {
            root_pos_mm: cmd.root_pos_mm,
            facing_yaw_mrad: yaw,
            torso_pos_mm,
            torso_quat_q30,
            arm_pos_mm,
            arm_quat_q30,
            weapon_pos_mm,
            weapon_quat_q30,
            weapon_vel_ff_mm_s,
            weapon_omega_ff_mrad_s,
            guard: cmd.guard_stance,
            attack_phase_bps: cmd.attack_phase_bps,
            tau_max_muscle,
            force_snap: cmd.snap_zone,
        }
    }

    #[inline]
    fn lerp_i32(a: i32, b: i32, num: i64, den: i64) -> i32 {
        if den <= 0 {
            return b;
        }
        let c = num.clamp(0, den);
        a + (((b - a) as i64 * c) / den) as i32
    }

    #[inline]
    fn lerp_pos3(a: [i32; 3], b: [i32; 3], num: i64, den: i64) -> [i32; 3] {
        [
            lerp_i32(a[0], b[0], num, den),
            lerp_i32(a[1], b[1], num, den),
            lerp_i32(a[2], b[2], num, den),
        ]
    }

    /// Deterministic 600-tick R0 showcase choreography matching `arena.rs` `PocShowcaseBeat` windows!
    pub fn r0_choreography_commands(tick: u64) -> (MartialCommand, MartialCommand) {
        let beat = PocShowcaseBeat::from_tick(tick);
        match beat {
            // Beat 0 (`0..100`): Zone 1 Center Guard vs Vom Tag -> Water Slash -> First Steel Bind!
            PocShowcaseBeat::GuardAndWaterSlash => {
                if tick < 38 {
                    (
                        MartialCommand {
                            guard_stance: PocGuardStance::CenterGuard,
                            attack_phase_bps: 0,
                            root_pos_mm: [-1_150, 0, 1_000],
                            facing_yaw_mrad: 2_356,
                            muscle_effort_bps: 8_500,
                            snap_zone: tick == 0,
                        },
                        MartialCommand {
                            guard_stance: PocGuardStance::VomTagHigh,
                            attack_phase_bps: 0,
                            root_pos_mm: [1_150, 0, -1_000],
                            facing_yaw_mrad: -785,
                            muscle_effort_bps: 8_500,
                            snap_zone: tick == 0,
                        },
                    )
                } else if tick < 70 {
                    // Close into Krieg measure & Hero executes sweeping Water Slash!
                    let t = (tick - 38) as i64;
                    let hero_pos = lerp_pos3([-1_150, 0, 1_000], [-740, 0, 640], t, 32);
                    let opp_pos = lerp_pos3([1_150, 0, -1_000], [740, 0, -640], t, 32);
                    let phase = ((t * 10_000) / 31).min(10_000) as u16;
                    (
                        MartialCommand {
                            guard_stance: PocGuardStance::DiagonalSlash,
                            attack_phase_bps: phase,
                            root_pos_mm: hero_pos,
                            facing_yaw_mrad: 2_356,
                            muscle_effort_bps: 9_200,
                            snap_zone: false,
                        },
                        MartialCommand {
                            guard_stance: PocGuardStance::VomTagHigh,
                            attack_phase_bps: (phase / 3),
                            root_pos_mm: opp_pos,
                            facing_yaw_mrad: -785,
                            muscle_effort_bps: 8_800,
                            snap_zone: false,
                        },
                    )
                } else {
                    // Opposing overhead cut into direct center steel-on-steel blade bind (`70..100`)!
                    // Both duelists sweep smoothly across `phase 2_000..8_500` so both blades cross dead-center
                    // around tick 76 (`poc_02`) and engage in authentic AVBD blade-on-blade contact!
                    let t = (tick - 70) as i64;
                    let phase = (2_000 + (t * 6_500) / 29).min(10_000) as u16;
                    (
                        MartialCommand {
                            guard_stance: PocGuardStance::DiagonalSlash,
                            attack_phase_bps: phase,
                            root_pos_mm: [-620, 0, 540],
                            facing_yaw_mrad: 2_356,
                            muscle_effort_bps: 9_000,
                            snap_zone: false,
                        },
                        MartialCommand {
                            guard_stance: PocGuardStance::DiagonalSlash,
                            attack_phase_bps: phase,
                            root_pos_mm: [620, 0, -540],
                            facing_yaw_mrad: -785,
                            muscle_effort_bps: 9_000,
                            snap_zone: false,
                        },
                    )
                }
            }

            // Beat 1 (`100..210`): Compound Zwerchhau/截剑 cross-cut, steel bind & Fire Spell!
            PocShowcaseBeat::ZwerchhauBindAndFire => {
                if tick < 138 {
                    let t = (tick - 100) as i64;
                    let phase = ((t * 10_000) / 36).min(10_000) as u16;
                    let opp_phase = (1_500 + (t * 7_000) / 36).min(10_000) as u16;
                    (
                        MartialCommand {
                            guard_stance: PocGuardStance::ZwerchhauCrossCut,
                            attack_phase_bps: phase,
                            root_pos_mm: [-600, 0, 520],
                            facing_yaw_mrad: 2_356,
                            muscle_effort_bps: 9_600,
                            snap_zone: false,
                        },
                        MartialCommand {
                            guard_stance: PocGuardStance::DiagonalSlash,
                            attack_phase_bps: opp_phase,
                            root_pos_mm: [600, 0, -520],
                            facing_yaw_mrad: -785,
                            muscle_effort_bps: 8_800,
                            snap_zone: false,
                        },
                    )
                } else if tick < 172 {
                    let t = (tick - 138) as i64;
                    let phase = ((t * 10_000) / 32).min(10_000) as u16;
                    (
                        MartialCommand {
                            guard_stance: PocGuardStance::Thrust,
                            attack_phase_bps: phase,
                            root_pos_mm: lerp_pos3([-640, 0, 560], [-560, 0, 490], t, 34),
                            facing_yaw_mrad: 2_356,
                            muscle_effort_bps: 9_500,
                            snap_zone: false,
                        },
                        MartialCommand {
                            guard_stance: PocGuardStance::SideLeft,
                            attack_phase_bps: phase,
                            root_pos_mm: lerp_pos3([640, 0, -560], [760, 0, -660], t, 34),
                            facing_yaw_mrad: -785,
                            muscle_effort_bps: 8_200,
                            snap_zone: false,
                        },
                    )
                } else {
                    // Pyro detonation recoil separation
                    let t = (tick - 172) as i64;
                    (
                        MartialCommand {
                            guard_stance: PocGuardStance::CenterGuard,
                            attack_phase_bps: 0,
                            root_pos_mm: lerp_pos3([-560, 0, 490], [-950, 0, 820], t, 38),
                            facing_yaw_mrad: 2_356,
                            muscle_effort_bps: 8_800,
                            snap_zone: false,
                        },
                        MartialCommand {
                            guard_stance: PocGuardStance::BindRecoil,
                            attack_phase_bps: 0,
                            root_pos_mm: lerp_pos3([760, 0, -660], [1_280, 0, -1_100], t, 38),
                            facing_yaw_mrad: -785,
                            muscle_effort_bps: 6_500,
                            snap_zone: false,
                        },
                    )
                }
            }

            // Beat 2 (`210..330`): Zone 1 -> Zone 3 Lightning Crawl + WineJar RBD VAT Shatter + Wet Blood!
            PocShowcaseBeat::LightningAndWineJarShatter => {
                let snap = tick == 210;
                let t = (tick - 210) as i64;
                let hero_pos = lerp_pos3([3_800, 0, -1_500], [5_250, 0, -2_050], t.min(48), 48);
                let opp_pos = lerp_pos3([5_600, 0, -2_100], [6_450, 0, -2_380], t.min(48), 48);
                if tick < 252 {
                    (
                        MartialCommand {
                            guard_stance: PocGuardStance::SideRight,
                            attack_phase_bps: ((t * 10_000) / 42).min(10_000) as u16,
                            root_pos_mm: hero_pos,
                            facing_yaw_mrad: 1_850,
                            muscle_effort_bps: 9_000,
                            snap_zone: snap,
                        },
                        MartialCommand {
                            guard_stance: PocGuardStance::CenterGuard,
                            attack_phase_bps: 0,
                            root_pos_mm: opp_pos,
                            facing_yaw_mrad: -1_290,
                            muscle_effort_bps: 7_800,
                            snap_zone: snap,
                        },
                    )
                } else if tick < 284 {
                    let s = (tick - 252) as i64;
                    let phase = ((s * 10_000) / 30).min(10_000) as u16;
                    (
                        MartialCommand {
                            guard_stance: PocGuardStance::DiagonalSlash,
                            attack_phase_bps: phase,
                            root_pos_mm: lerp_pos3([5_250, 0, -2_050], [5_650, 0, -2_180], s, 32),
                            facing_yaw_mrad: 1_850,
                            muscle_effort_bps: 9_800,
                            snap_zone: false,
                        },
                        MartialCommand {
                            guard_stance: PocGuardStance::BindRecoil,
                            attack_phase_bps: 0,
                            root_pos_mm: lerp_pos3([6_450, 0, -2_380], [6_650, 0, -2_450], s, 32),
                            facing_yaw_mrad: -1_290,
                            muscle_effort_bps: 6_200,
                            snap_zone: false,
                        },
                    )
                } else {
                    let s = (tick - 284) as i64;
                    let phase = ((s * 10_000) / 44).min(10_000) as u16;
                    (
                        MartialCommand {
                            guard_stance: PocGuardStance::ZwerchhauCrossCut,
                            attack_phase_bps: phase,
                            root_pos_mm: [5_550, 0, -2_140],
                            facing_yaw_mrad: 1_850,
                            muscle_effort_bps: 9_200,
                            snap_zone: false,
                        },
                        MartialCommand {
                            guard_stance: PocGuardStance::VomTagHigh,
                            attack_phase_bps: 0,
                            root_pos_mm: [6_750, 0, -2_520],
                            facing_yaw_mrad: -1_290,
                            muscle_effort_bps: 7_500,
                            snap_zone: false,
                        },
                    )
                }
            }

            // Beat 3 (`330..470`): Zone 2 10-Step 28° Timber Staircase Clash -> Shove -> Auto-Roll -> Get-up!
            PocShowcaseBeat::StairDismountAutoRoll => {
                let snap = tick == 330;
                if tick < 366 {
                    // Balcony clash right above the top stair edge (`y = 2_600 mm`)
                    let t = (tick - 330) as i64;
                    let phase = (2_000 + (t * 6_500) / 35).min(10_000) as u16;
                    (
                        MartialCommand {
                            guard_stance: PocGuardStance::DiagonalSlash,
                            attack_phase_bps: phase,
                            root_pos_mm: [-8_500, 2_600, -6_200],
                            facing_yaw_mrad: 0, // facing +Z down the stairs
                            muscle_effort_bps: 9_400,
                            snap_zone: snap,
                        },
                        MartialCommand {
                            guard_stance: PocGuardStance::DiagonalSlash,
                            attack_phase_bps: phase,
                            root_pos_mm: [-8_500, 2_600, -5_100],
                            facing_yaw_mrad: PI_MRAD, // facing -Z up toward Hero
                            muscle_effort_bps: 8_400,
                            snap_zone: snap,
                        },
                    )
                } else if tick < 454 {
                    // Shove impulse at tick 372 -> Opponent tumbles down all 10 steps (`z: -5_120 -> +1_050`)!
                    let t = (tick - 366) as i64;
                    let hero_z = if tick < 388 {
                        lerp_i32(-6_350, -5_450, t, 22)
                    } else {
                        lerp_i32(-5_450, -2_400, (tick - 388) as i64, 66)
                    };
                    let hero_y = courtyard_floor_height_mm(-8_500, hero_z);

                    let opp_z = if tick < 372 {
                        -5_120
                    } else {
                        lerp_i32(-5_120, 1_050, (tick - 372) as i64, 80)
                    };
                    let opp_x = -8_500 + lerp_i32(0, 140, (tick.saturating_sub(372)) as i64, 80);
                    let opp_y = courtyard_floor_height_mm(opp_x, opp_z);
                    let opp_guard = if tick >= 372 {
                        PocGuardStance::RagdollFalling
                    } else {
                        PocGuardStance::BindRecoil
                    };
                    let hero_guard = if tick < 384 {
                        PocGuardStance::ShoveImpulse
                    } else {
                        PocGuardStance::CenterGuard
                    };
                    (
                        MartialCommand {
                            guard_stance: hero_guard,
                            attack_phase_bps: ((t * 10_000) / 18).min(10_000) as u16,
                            root_pos_mm: [-8_500, hero_y, hero_z],
                            facing_yaw_mrad: 0,
                            muscle_effort_bps: 9_600,
                            snap_zone: false,
                        },
                        MartialCommand {
                            guard_stance: opp_guard,
                            attack_phase_bps: 0,
                            root_pos_mm: [opp_x, opp_y, opp_z],
                            facing_yaw_mrad: PI_MRAD,
                            muscle_effort_bps: 2_500,
                            snap_zone: false,
                        },
                    )
                } else {
                    // Opponent completes upright get-up back into crisp martial guard at courtyard floor!
                    let hero_z = lerp_i32(-2_400, -1_200, (tick - 454) as i64, 16);
                    let hero_y = courtyard_floor_height_mm(-8_500, hero_z);
                    (
                        MartialCommand {
                            guard_stance: PocGuardStance::CenterGuard,
                            attack_phase_bps: 0,
                            root_pos_mm: [-8_500, hero_y, hero_z],
                            facing_yaw_mrad: 0,
                            muscle_effort_bps: 9_000,
                            snap_zone: false,
                        },
                        MartialCommand {
                            guard_stance: PocGuardStance::CenterGuard,
                            attack_phase_bps: 0,
                            root_pos_mm: [-8_360, 0, 1_050],
                            facing_yaw_mrad: PI_MRAD,
                            muscle_effort_bps: 8_500,
                            snap_zone: false,
                        },
                    )
                }
            }

            // Beat 4 (`470..600`): Zone 4 Daoist Bagua Sand Plate Chladni PBD + Zwerchhau Finale!
            PocShowcaseBeat::CircleDivinChladniFinale => {
                let snap = tick == 470;
                if tick < 520 {
                    let t = (tick - 470) as i64;
                    let hero_x = lerp_i32(3_650, 4_120, t, 50);
                    let opp_x = lerp_i32(6_350, 5_880, t, 50);
                    let hero_guard = if tick >= 496 {
                        PocGuardStance::DiagonalSlash
                    } else {
                        PocGuardStance::CenterGuard
                    };
                    let phase = if tick >= 496 {
                        (((tick - 496) as i64 * 10_000) / 24).min(10_000) as u16
                    } else {
                        0
                    };
                    (
                        MartialCommand {
                            guard_stance: hero_guard,
                            attack_phase_bps: phase,
                            root_pos_mm: [hero_x, 60, 6_500],
                            facing_yaw_mrad: 1_571, // +X
                            muscle_effort_bps: 9_200,
                            snap_zone: snap,
                        },
                        MartialCommand {
                            guard_stance: PocGuardStance::VomTagHigh,
                            attack_phase_bps: 0,
                            root_pos_mm: [opp_x, 60, 6_500],
                            facing_yaw_mrad: -1_571, // -X
                            muscle_effort_bps: 8_800,
                            snap_zone: snap,
                        },
                    )
                } else if tick < 562 {
                    // Climactic Zwerchhau steel bind across the resonant Bagua Chladni sand ring!
                    let t = (tick - 520) as i64;
                    let phase = ((t * 10_000) / 40).min(10_000) as u16;
                    let opp_phase = (1_500 + (t * 7_000) / 40).min(10_000) as u16;
                    (
                        MartialCommand {
                            guard_stance: PocGuardStance::ZwerchhauCrossCut,
                            attack_phase_bps: phase,
                            root_pos_mm: [4_350, 60, 6_500],
                            facing_yaw_mrad: 1_571,
                            muscle_effort_bps: 9_600,
                            snap_zone: false,
                        },
                        MartialCommand {
                            guard_stance: PocGuardStance::DiagonalSlash,
                            attack_phase_bps: opp_phase,
                            root_pos_mm: [5_650, 60, 6_500],
                            facing_yaw_mrad: -1_571,
                            muscle_effort_bps: 9_000,
                            snap_zone: false,
                        },
                    )
                } else {
                    // Crisp closing guard stance framing the Bagua Chladni ridges on `poc_15`!
                    (
                        MartialCommand {
                            guard_stance: PocGuardStance::CenterGuard,
                            attack_phase_bps: 0,
                            root_pos_mm: [3_900, 60, 6_500],
                            facing_yaw_mrad: 1_571,
                            muscle_effort_bps: 9_000,
                            snap_zone: false,
                        },
                        MartialCommand {
                            guard_stance: PocGuardStance::VomTagHigh,
                            attack_phase_bps: 0,
                            root_pos_mm: [6_100, 60, 6_500],
                            facing_yaw_mrad: -1_571,
                            muscle_effort_bps: 8_800,
                            snap_zone: false,
                        },
                    )
                }
            }
        }
    }

    /// Execute `10,000` headless high-speed (`25 m/s` = `417 mm/tick`) swept blade & crossguard
    /// CCD crossing sweeps using `RngService` (`RngStreamId::Battle`). Returns tunnel count (`0` target).
    pub fn run_ccd_10k_tunnel_stress(seed: u64) -> u32 {
        let mut rng = RngService::new(seed);
        let battle = rng.stream(RngStreamId::Battle);
        let mut tunnels = 0u32;

        for case_idx in 0..10_000u32 {
            // Alternate blade-vs-blade (r_sum=40 mm) and blade-vs-crossguard (r_sum=36 mm).
            let is_guard_catch = (case_idx & 3) == 3;
            let r_sum_mm = if is_guard_catch {
                BLADE_RADIUS_MM + CROSSGUARD_RADIUS_MM
            } else {
                BLADE_RADIUS_MM + BLADE_RADIUS_MM
            };
            let len_b = if is_guard_catch {
                CROSSGUARD_HALF_MM * 2
            } else {
                BLADE_LEN_MM
            };

            // Randomize crossing orientation and exact guaranteed impact coordinate inside both segments.
            let yaw_a = battle.range_i32(-PI_MRAD, PI_MRAD);
            let pitch_a = battle.range_i32(-1_200, 1_200);
            let yaw_b = yaw_a + battle.range_i32(450, 2_650);
            let pitch_b = battle.range_i32(-1_100, 1_100);
            let qa = quat_from_yxz_mrad(yaw_a, pitch_a, 0);
            let qb = quat_from_yxz_mrad(yaw_b, pitch_b, 0);

            let dir_a = quat_rotate_vec(qa, [0, BLADE_LEN_MM, 0]);
            let dir_b = quat_rotate_vec(qb, [0, len_b, 0]);

            // Guaranteed crossing point at random arc parameters `u_a, u_b in [15%, 85%]`.
            let ua_bps = battle.range_i32(1_500, 8_500);
            let ub_bps = battle.range_i32(1_500, 8_500);
            let cross_pt = [
                battle.range_i32(-400, 400),
                1_200 + battle.range_i32(-300, 300),
                battle.range_i32(-400, 400),
            ];

            // Build transverse sweep velocity at `25 m/s` (`417 mm/tick` across normal to both segments!).
            let cn = vec_cross_i64(dir_a, dir_b);
            let cn32 = [
                (cn[0] >> 10) as i32,
                (cn[1] >> 10) as i32,
                (cn[2] >> 10) as i32,
            ];
            let sweep_n = if vec_len_mm(cn32) > 4 {
                vec_normalize_q16(cn32)
            } else {
                [Q16_ONE, 0, 0]
            };
            // Random crossing fraction `tau in [10%, 90%]` across the 417 mm tick sweep (`25 m/s`).
            let tau_bps = battle.range_i32(1_000, 9_000);
            const SWEEP_MM_25MPS: i32 = 417;
            let pre_mm = -(SWEEP_MM_25MPS * tau_bps) / BPS_ONE;
            let post_mm = SWEEP_MM_25MPS + pre_mm;
            let off_pre = vec_scale_div(sweep_n, pre_mm as i64, Q16_ONE as i64);
            let off_post = vec_scale_div(sweep_n, post_mm as i64, Q16_ONE as i64);

            // Segment A sweeps cleanly through `cross_pt` from `off_pre` to `off_post` at 25 m/s;
            // Segment B also counter-moves slightly to stress dual-moving CCD!
            let a_mid_p = vec_sub(
                cross_pt,
                vec_scale_div(dir_a, ua_bps as i64, BPS_ONE as i64),
            );
            let a_mid_q = vec_add(a_mid_p, dir_a);
            let a0_p = vec_add(a_mid_p, off_pre);
            let a0_q = vec_add(a_mid_q, off_pre);
            let a1_p = vec_add(a_mid_p, off_post);
            let a1_q = vec_add(a_mid_q, off_post);

            let b_mid_p = vec_sub(
                cross_pt,
                vec_scale_div(dir_b, ub_bps as i64, BPS_ONE as i64),
            );
            let b_mid_q = vec_add(b_mid_p, dir_b);
            let b_shift = vec_scale_div(sweep_n, -30, Q16_ONE as i64);
            let b0_p = vec_sub(b_mid_p, b_shift);
            let b0_q = vec_sub(b_mid_q, b_shift);
            let b1_p = vec_add(b_mid_p, b_shift);
            let b1_q = vec_add(b_mid_q, b_shift);

            if swept_segment_ccd_4x(a0_p, a0_q, a1_p, a1_q, b0_p, b0_q, b1_p, b1_q, r_sum_mm)
                .is_none()
            {
                tunnels += 1;
            }
        }
        tunnels
    }

    /// Measure input-to-motion latency in ticks (`<= 1` required): injects a fresh `ZwerchhauCrossCut`
    /// command from static `CenterGuard` and checks how many ticks until blade tip displaces `> 5 mm`.
    pub fn measure_input_to_motion_ticks() -> u32 {
        let mut solver = LayerASolver::new(PocScenario::R0, 0x000A_11CE_0001);
        let init_tip = solver.duelists[0].blade_tip_mm;
        let cmd_cut = MartialCommand {
            guard_stance: PocGuardStance::ZwerchhauCrossCut,
            attack_phase_bps: 2_500,
            root_pos_mm: [-1_150, 0, 1_000],
            facing_yaw_mrad: 2_356,
            muscle_effort_bps: 9_600,
            snap_zone: false,
        };
        let cmd_idle = MartialCommand {
            guard_stance: PocGuardStance::VomTagHigh,
            attack_phase_bps: 0,
            root_pos_mm: [1_150, 0, -1_000],
            facing_yaw_mrad: -785,
            muscle_effort_bps: 8_500,
            snap_zone: false,
        };
        for step in 1..=10u32 {
            solver.step_with_commands([cmd_cut, cmd_idle], true, false);
            let disp = vec_len_mm(vec_sub(solver.duelists[0].blade_tip_mm, init_tip));
            if disp > 5 {
                return step;
            }
        }
        10
    }
}

use layer_a::LayerASolver;

/// Bevy Resource wrapping the authoritative pure-integer `LayerASolver`.
#[derive(Resource)]
struct LayerASolverResource {
    solver: LayerASolver,
}

impl Default for LayerASolverResource {
    fn default() -> Self {
        Self {
            solver: LayerASolver::new(PocScenario::R0, 0x507A_F0C0_0000_0001),
        }
    }
}

/// Bevy Plugin driving authoritative Layer-A melee physics strictly inside `PocSystemSet::LayerASim`.
pub struct CombatPhysicsPlugin;

impl Plugin for CombatPhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LayerASolverResource>()
            .add_systems(Startup, init_combat_physics_layer_a)
            .add_systems(
                Update,
                step_combat_physics_layer_a.in_set(PocSystemSet::LayerASim),
            );
    }
}

fn init_combat_physics_layer_a(
    mut solver_res: ResMut<LayerASolverResource>,
    mut sim: ResMut<PocSimState>,
) {
    solver_res.solver.scenario = sim.scenario;
    project_layer_a_to_sim_state(&solver_res.solver, &mut sim, 0);
}

fn step_combat_physics_layer_a(
    step: Res<PocStepControl>,
    mut solver_res: ResMut<LayerASolverResource>,
    mut sim: ResMut<PocSimState>,
) {
    if !step.advance_sim {
        return;
    }
    sim.tick_events.clear();

    let t0 = Instant::now();
    solver_res.solver.step_r0_tick(true, false);
    let elapsed_us = t0.elapsed().as_micros() as u64;

    project_layer_a_to_sim_state(&solver_res.solver, &mut sim, elapsed_us);
}

/// Strictly ONE-WAY read-only projection from pure-integer `LayerASolver` to Bevy `PocSimState`.
fn project_layer_a_to_sim_state(solver: &LayerASolver, sim: &mut PocSimState, step_us: u64) {
    sim.tick = solver.tick;
    sim.sim_time_s = (solver.tick as f32) / 60.0;
    sim.current_beat = PocShowcaseBeat::from_tick(solver.tick);
    sim.duelists = solver.duelists;
    sim.bind_active = solver.bind_active;
    sim.bind_events_total = solver.bind_events_total;
    sim.bind_point_mm = solver.bind_point_mm;
    sim.blade_penetration_mm = (solver.last_tick_penetration_um as f32) * 0.001;
    sim.pd_pose_err_deg = (solver.last_free_swing_err_mdeg as f32) * 0.001;
    sim.last_layer_a_step_us = step_us;
    sim.state_hash_hex = solver.state_hash().short_hex();
    sim.stair_shove_triggered = solver.stair_shove_triggered;
    sim.stair_shove_tick = solver.stair_shove_tick;
    sim.stair_shove_impulse_mm_s = solver.stair_shove_impulse_mm_s;
    sim.wine_jar_shattered = solver.wine_jar_shattered;
    sim.wine_jar_break_tick = solver.wine_jar_break_tick;
    sim.chladni_mode_m = solver.chladni_mode_m;
    sim.chladni_mode_n = solver.chladni_mode_n;
    sim.chladni_freq_hz = (solver.chladni_freq_mhz as f32) * 0.001;

    for ev in solver.last_events[..solver.last_event_count]
        .iter()
        .flatten()
    {
        sim.push_event(*ev);
    }
}

/// Headless deterministic R0 benchmark certifying EVERY Layer-A hard gate for `bench_poc.json`:
/// - `3×` full 600-tick replay `blake3` parity
/// - `1T == MT` `blake3` parity
/// - `SIMD (AVX2) == scalar` `blake3` parity
/// - `10,000` high-speed (`25 m/s`) swept blade/crossguard CCD sweeps (`ccd_tunnels_10k == 0`)
/// - Measured `layer_a_step_us <= 80`, `blade_penetration_mm <= 2.0`, `pd_pose_err_deg <= 2.0`,
///   and `input_to_motion_ticks <= 1`.
pub fn run_r0_bench() -> PocBenchResult {
    const BENCH_SEED: u64 = 0x507A_F0C0_0000_0001;
    const BENCH_TICKS: usize = 600;

    let run_once = |use_simd: bool, use_mt: bool| -> (LayerASolver, f64, jianghu_core::StateHash) {
        let mut solver = LayerASolver::new(PocScenario::R0, BENCH_SEED);
        let t0 = Instant::now();
        for _ in 0..BENCH_TICKS {
            solver.step_r0_tick(use_simd, use_mt);
        }
        let avg_us = (t0.elapsed().as_nanos() as f64) / (BENCH_TICKS as f64 * 1_000.0);
        let h = solver.state_hash();
        (solver, avg_us, h)
    };

    // 1. 3x identical replays (SIMD, 1T) — also captures clean warm wall-clock average us/tick.
    let (_s1, _us1, h1) = run_once(true, false);
    let (s2, us2, h2) = run_once(true, false);
    let (_s3, us3, h3) = run_once(true, false);
    let replay_3x_hash_match = h1 == h2 && h2 == h3;

    // 2. Scalar fallback parity (SIMD == scalar).
    let (_s_scalar, _us_scalar, h_scalar) = run_once(false, false);
    let simd_scalar_hash_match = h1 == h_scalar;

    // 3. Multi-threaded parity (1T == MT).
    let (_s_mt, _us_mt, h_mt) = run_once(true, true);
    let mt_1t_hash_match = h1 == h_mt;

    // 4. 10,000 high-speed (25 m/s) swept blade & crossguard CCD sweeps.
    let ccd_tunnels_10k = layer_a::run_ccd_10k_tunnel_stress(BENCH_SEED ^ 0xCCD0_0001);

    // 5. Input-to-motion tick latency measurement.
    let input_to_motion_ticks = layer_a::measure_input_to_motion_ticks();

    let layer_a_step_us = us2.min(us3);
    let blade_penetration_mm = (s2.max_penetration_um as f64) * 0.001;
    let pd_pose_err_deg = (s2.rms_free_swing_err_mdeg() as f64) * 0.001;

    PocBenchResult {
        scenario: "r0".to_owned(),
        replay_3x_hash_match,
        mt_1t_hash_match,
        simd_scalar_hash_match,
        ccd_tunnels_10k,
        layer_a_step_us,
        blade_penetration_mm,
        pd_pose_err_deg,
        input_to_motion_ticks,
        state_hash_hex: h1.to_string(),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::layer_a::*;
    use super::*;
    use crate::arena::{PocGuardStance, PocVfxEventKind, Q16_ONE, Q30_ONE};

    #[test]
    fn ldlt_6x6_spd_accuracy_and_diagonal_floor() {
        // Coupled 6x6 symmetric positive-definite Hessian mirroring translational + rotational bind.
        let h = [
            [80_000, 12_000, -6_000, 4_000, -2_000, 1_500],
            [12_000, 95_000, 8_000, -3_000, 5_000, -1_200],
            [-6_000, 8_000, 72_000, 2_500, -4_000, 3_500],
            [4_000, -3_000, 2_500, 64_000, 6_000, -2_500],
            [-2_000, 5_000, -4_000, 6_000, 58_000, 4_000],
            [1_500, -1_200, 3_500, -2_500, 4_000, 68_000],
        ];
        let g = [420_000, -310_000, 250_000, -180_000, 145_000, -220_000];
        let x = solve_spd_6x6_ldlt(&h, &g);

        // Verify residual `H * (x / 1000) + g ≈ 0` within tight integer tolerance.
        for (r, row) in h.iter().enumerate() {
            let mut hx = 0i128;
            for (c, &hrc) in row.iter().enumerate() {
                hx += (hrc as i128) * (x[c] as i128);
            }
            let residual = (hx / 1_000 + g[r] as i128).abs();
            assert!(
                residual < 350,
                "row {r} residual too high: {residual} (x={x:?})"
            );
        }

        // Degenerate zero Hessian must safely clamp D_kk >= LDLT_D_MIN with zero panic.
        let zero_h = [[0i64; 6]; 6];
        let x_deg = solve_spd_6x6_ldlt(&zero_h, &g);
        assert_eq!(x_deg[0], -(g[0] * 1_000) / (LDLT_D_MIN as i64));
    }

    #[test]
    fn quat_q30_roundtrip_and_rotvec_error() {
        let q = quat_from_yxz_mrad(1_250, -420, 680);
        let norm_sq = (q[0] as i128).pow(2)
            + (q[1] as i128).pow(2)
            + (q[2] as i128).pow(2)
            + (q[3] as i128).pow(2);
        let expected_sq = (Q30_ONE as i128).pow(2);
        let diff_pct = ((norm_sq - expected_sq).abs() * 10_000) / expected_sq;
        assert!(diff_pct <= 1, "Q30 quat norm drift: {diff_pct} bps");

        // Error against self must be 0 mdeg.
        let (rv0, err0) = quat_error_urad_and_mdeg(q, q);
        assert_eq!(rv0, [0, 0, 0]);
        assert_eq!(err0, 0);

        // Rotate by 15 degrees around Y (`262 mrad`) and verify extracted angle error ≈ 15_000 mdeg.
        let q2 = quat_mul_q30(quat_from_axis_angle_mrad([0, Q16_ONE, 0], 262), q);
        let (_, err15) = quat_error_urad_and_mdeg(q2, q);
        assert!(
            (err15 - 15_000).abs() <= 250,
            "expected ~15000 mdeg, got {err15}"
        );
    }

    #[test]
    fn simd_and_scalar_leaf_kernels_are_bit_exact() {
        let mut pos_simd = [
            -1200, 1000, 1050, -1000, 1160, 860, -940, 1180, 800, 1200, 1000, -1050, 1020, 1540,
            -860, 980, 1560, -820, 0, 0, 0, 0, 0, 0,
        ];
        let mut pos_scalar = pos_simd;
        let vel = [
            1500, -240, 3200, -8500, 4200, 11200, 24500, -19800, 14300, -2100, 180, -3400, 9100,
            -5400, -12100, -23900, 18200, -15600, 0, 0, 0, 0, 0, 0,
        ];
        integrate_bodies_q16_batch(&mut pos_simd, &vel, DT_60HZ_Q16, true);
        integrate_bodies_q16_batch(&mut pos_scalar, &vel, DT_60HZ_Q16, false);
        assert_eq!(pos_simd, pos_scalar);

        let ax = [120, -450, 880, 1240];
        let ay = [1350, 1420, 1190, 1510];
        let az = [-220, 610, -910, 330];
        let bx = [-140, 510, -790, -1100];
        let by = [1290, 1380, 1210, 1480];
        let bz = [310, -480, 840, -290];
        assert_eq!(
            broadphase_dist_sq_4(&ax, &ay, &az, &bx, &by, &bz, true),
            broadphase_dist_sq_4(&ax, &ay, &az, &bx, &by, &bz, false)
        );
    }

    #[test]
    fn swept_ccd_zero_tunnels_across_10k_high_speed_swings() {
        let tunnels = run_ccd_10k_tunnel_stress(0x1234_5678_9ABC_DEF0);
        assert_eq!(tunnels, 0, "expected 0 CCD tunnels across 10,000 sweeps");
    }

    #[test]
    fn r0_bench_passes_all_hard_gates_and_parity_checks() {
        let res = run_r0_bench();
        assert!(res.replay_3x_hash_match, "3x replay hash mismatch");
        assert!(res.mt_1t_hash_match, "1T vs MT hash mismatch");
        assert!(res.simd_scalar_hash_match, "SIMD vs scalar hash mismatch");
        assert_eq!(
            res.ccd_tunnels_10k, 0,
            "CCD tunneled: {}",
            res.ccd_tunnels_10k
        );
        assert!(
            res.pd_pose_err_deg <= 2.0,
            "PD free-swing RMS error too high: {:.3} deg",
            res.pd_pose_err_deg
        );
        assert!(
            res.blade_penetration_mm <= 2.0,
            "Blade bind penetration too deep: {:.3} mm",
            res.blade_penetration_mm
        );
        assert!(
            res.layer_a_step_us <= 80.0,
            "Layer-A step budget exceeded: {:.2} us",
            res.layer_a_step_us
        );
        assert!(
            res.input_to_motion_ticks <= 1,
            "Input-to-motion latency exceeded: {} ticks",
            res.input_to_motion_ticks
        );
        assert!(!res.state_hash_hex.is_empty());
    }

    #[test]
    fn r0_scenario_exercises_binds_zwerchhau_wine_jar_and_stair_shove() {
        let mut solver = LayerASolver::new(PocScenario::R0, 0x507A_F0C0_0000_0001);
        let mut saw_zwerchhau = false;
        let mut saw_ragdoll = false;
        let mut saw_water = false;
        let mut saw_fire = false;
        let mut saw_pyro = false;
        let mut saw_lightning = false;
        let mut saw_blood = false;
        let mut saw_jar = false;
        let mut saw_chladni = false;
        let mut saw_shove = false;
        let mut max_tick_pd_err_mdeg = 0i32;

        for _ in 0..600 {
            solver.step_r0_tick(true, false);
            max_tick_pd_err_mdeg = max_tick_pd_err_mdeg.max(solver.last_free_swing_err_mdeg);
            if solver.duelists[0].guard == PocGuardStance::ZwerchhauCrossCut {
                saw_zwerchhau = true;
            }
            if solver.duelists[1].in_ragdoll {
                saw_ragdoll = true;
            }
            for ev in solver.last_events[..solver.last_event_count]
                .iter()
                .flatten()
            {
                match ev.kind {
                    PocVfxEventKind::WaterSlashRibbon => saw_water = true,
                    PocVfxEventKind::FireSpellArc => saw_fire = true,
                    PocVfxEventKind::PyroDetonation => saw_pyro = true,
                    PocVfxEventKind::LightningCrawl => saw_lightning = true,
                    PocVfxEventKind::WetBloodSplatter => saw_blood = true,
                    PocVfxEventKind::WineJarShatter => saw_jar = true,
                    PocVfxEventKind::ChladniResonancePulse => saw_chladni = true,
                    PocVfxEventKind::StairShoveImpact => saw_shove = true,
                    PocVfxEventKind::BladeBindSpark => {}
                }
            }
        }

        assert!(
            solver.bind_events_total >= 2,
            "expected multiple steel blade binds"
        );
        assert!(saw_zwerchhau, "expected ZwerchhauCrossCut execution");
        assert!(saw_ragdoll, "expected Zone 2 active ragdoll trigger");
        assert!(solver.stair_shove_triggered, "expected stair shove trigger");
        assert!(
            solver.wine_jar_shattered,
            "expected Zone 3 wine jar shatter"
        );
        assert!(
            solver.free_swing_samples >= 800,
            "expected >= 800 free-swing PD samples across 600 ticks, got {}",
            solver.free_swing_samples
        );
        assert!(
            max_tick_pd_err_mdeg <= 1_800,
            "max per-tick free-swing pd_pose_err_deg too high: {:.3} deg",
            (max_tick_pd_err_mdeg as f64) * 0.001
        );
        assert!(
            saw_water
                && saw_fire
                && saw_pyro
                && saw_lightning
                && saw_blood
                && saw_jar
                && saw_chladni
                && saw_shove
        );
    }
}
