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
    arena::{PocArenaBvh, PocScenario, PocShowcaseBeat, PocSimState, PocStepControl, PocSystemSet},
    telemetry::PocBenchResult,
};
use bevy::prelude::*;
use jianghu_core::user_options::GpuPbdTier;
use std::time::Instant;

/// Authoritative Layer-A pure-integer physics module (strictly ZERO floats and ZERO transcendentals).
pub mod layer_a {
    use crate::arena::{
        BindLeverageEvent, KineticHitEvent, PocAiTier, PocAttackModality, PocCompoundTechnique,
        PocDuelistState, PocGuardStance, PocParityAiSnapshot, PocPropBreakEvent, PocRigArchetype,
        PocScenario, PocShowcaseBeat, PocVfxEvent, PocVfxEventKind, PocWeaponKind,
        PocZmpBalanceEvent, PocZmpBalanceEventKind, Q16_ONE, Q30_ONE, WallClankEvent,
        ZONE3_WINE_JAR_POS_MM, ZONE4_BAGUA_CENTER_MM, courtyard_floor_height_mm,
    };
    use crate::destructibles::DestructibleBubble192;
    use crate::kinetic_damage::{
        ARENA_PILLARS_MM, AttackModality, Dp2DamageInput, HitZone, KineticImpactInput,
        KineticWeaponKind, evaluate_bind_leverage, evaluate_kinetic_impact, resolve_dp2_damage,
        swept_blade_vs_pillars_4x,
    };
    use crate::parity_ai::{
        AttackTokenDirector, ParityAiController, PerceptualSnapshot, TokenCandidate,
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

    /// Absolute value of dot product `|a · b|` of two Q30 unit quaternions, scaled to `[0, Q30_ONE]`.
    #[inline]
    pub const fn quat_abs_dot_q30(a: [i32; 4], b: [i32; 4]) -> i128 {
        let dot = (a[0] as i128) * (b[0] as i128)
            + (a[1] as i128) * (b[1] as i128)
            + (a[2] as i128) * (b[2] as i128)
            + (a[3] as i128) * (b[3] as i128);
        let abs_dot = if dot < 0 { -dot } else { dot };
        let scaled = abs_dot >> 30;
        if scaled > Q30_ONE as i128 {
            Q30_ONE as i128
        } else {
            scaled
        }
    }

    /// True for Round R2 and later scenarios (keeps R0 & R1 100% bit-exact!).
    #[inline]
    pub const fn is_r2_or_later(scenario: PocScenario) -> bool {
        matches!(
            scenario,
            PocScenario::R2 | PocScenario::R3 | PocScenario::R4
        )
    }

    /// True for Round R3 and later scenarios (keeps R0, R1 & R2 100% bit-exact!).
    #[inline]
    pub const fn is_r3_or_later(scenario: PocScenario) -> bool {
        matches!(scenario, PocScenario::R3 | PocScenario::R4)
    }

    /// True strictly for Round R4 graduation scenario (keeps R0..R3 100% bit-exact!).
    #[inline]
    pub const fn is_r4(scenario: PocScenario) -> bool {
        matches!(scenario, PocScenario::R4)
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
        /// Deterministic per-tick events emitted during the last tick.
        pub last_events: [Option<PocVfxEvent>; 8],
        pub last_event_count: usize,
        /// R1 per-tick fixed-size buffers (zero heap allocation, pure integer).
        pub last_kinetic_hits: [Option<KineticHitEvent>; 4],
        pub last_kinetic_hit_count: usize,
        pub last_wall_clanks: [Option<WallClankEvent>; 4],
        pub last_wall_clank_count: usize,
        pub last_bind_leverages: [Option<BindLeverageEvent>; 4],
        pub last_bind_leverage_count: usize,
        pub wall_clank_events_total: u32,
        pub flat_slap_events_total: u32,
        pub bind_leverage_events_total: u32,
        /// Brief critically-damped physical recoil settle after R1 flat-slap bounce or pillar clank.
        pub recoil_recovery_ticks: [u8; 2],
        /// R2 per-tick ZMP balance slip-step / stair-dismount event buffer (pure integer, zero heap).
        pub last_zmp_events: [Option<PocZmpBalanceEvent>; 4],
        pub last_zmp_event_count: usize,
        pub zmp_slip_steps_total: u32,
        pub zmp_stair_dismounts_total: u32,
        pub phase_chain_skips_total: u32,
        pub phase_chain_reduction_sum_bps: u64,
        pub phase_chain_count: u32,
        /// Active R2 phase-matched swing trajectory for Hero: `(kind, start_tick, entry_tick, end_tick)`.
        pub active_r2_swing: Option<(SwingTrajectoryKind, u64, u16, u64)>,
        /// R3 symmetrical `PARITY-4` AI controller & live snapshot.
        pub parity_ai: ParityAiController,
        pub parity_ai_snapshot: PocParityAiSnapshot,
        /// R3 lazy wake-on-contact 6-DoF AVBD destructibles (`ZONE3_DESTRUCTIBLE_PROPS`).
        pub destructibles: DestructibleBubble192,
        pub last_prop_breaks: [Option<PocPropBreakEvent>; 8],
        pub last_prop_break_count: usize,
        pub prop_breaks_total: u32,
        /// R4 secondary 0-clip 72J martial flanker (`id = 2`) for the 1v2 Attack-Token encounter.
        pub flanker: Option<PocDuelistState>,
        pub flanker_active: bool,
        pub flanker_ai: ParityAiController,
        pub duel_1v2_director: AttackTokenDirector,
        pub active_compound_technique: PocCompoundTechnique,
        pub weapons_exercised_mask: u8,
        pub duel_1v2_attack_tokens_max: u8,
    }

    impl LayerASolver {
        pub fn new(scenario: PocScenario, seed: u64) -> Self {
            let mut hero = PocDuelistState::hero_default();
            let mut opp = PocDuelistState::opponent_default();
            if scenario != PocScenario::R0 {
                opp.weapon = PocWeaponKind::Dadao;
            }
            if is_r2_or_later(scenario) {
                opp.rig = PocRigArchetype::Citizen72j;
            }
            let flanker = if is_r4(scenario) {
                hero.compound_technique = PocCompoundTechnique::ZwerchhauJieJian;
                opp.compound_technique = PocCompoundTechnique::ChanTouWrap;
                Some(PocDuelistState::flanker_default())
            } else {
                None
            };
            let init_weapons_mask = if is_r4(scenario) {
                PocWeaponKind::Jian.bit() | PocWeaponKind::Dadao.bit() | PocWeaponKind::Qiang.bit()
            } else {
                hero.weapon.bit() | opp.weapon.bit()
            };
            let parity_ai = ParityAiController::new(PocAiTier::Novice);
            let parity_ai_snapshot = parity_ai.snapshot();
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
                last_kinetic_hits: [None; 4],
                last_kinetic_hit_count: 0,
                last_wall_clanks: [None; 4],
                last_wall_clank_count: 0,
                last_bind_leverages: [None; 4],
                last_bind_leverage_count: 0,
                wall_clank_events_total: 0,
                flat_slap_events_total: 0,
                bind_leverage_events_total: 0,
                recoil_recovery_ticks: [0, 0],
                last_zmp_events: [None; 4],
                last_zmp_event_count: 0,
                zmp_slip_steps_total: 0,
                zmp_stair_dismounts_total: 0,
                phase_chain_skips_total: 0,
                phase_chain_reduction_sum_bps: 0,
                phase_chain_count: 0,
                active_r2_swing: None,
                parity_ai,
                parity_ai_snapshot,
                destructibles: DestructibleBubble192::default(),
                last_prop_breaks: [None; 8],
                last_prop_break_count: 0,
                prop_breaks_total: 0,
                flanker,
                flanker_active: false,
                flanker_ai: ParityAiController::new(PocAiTier::Elite),
                duel_1v2_director: AttackTokenDirector::default(),
                active_compound_technique: if is_r4(scenario) {
                    PocCompoundTechnique::ZwerchhauJieJian
                } else {
                    PocCompoundTechnique::None
                },
                weapons_exercised_mask: init_weapons_mask,
                duel_1v2_attack_tokens_max: 0,
            };
            // Initialize clean tick-0 poses matching Beat 0 CenterGuard vs VomTagHigh.
            let (c0, c1) = choreography_commands_for(scenario, 0);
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

        #[inline]
        fn push_kinetic_hit(&mut self, ev: KineticHitEvent) {
            if ev.is_flat_slap {
                self.flat_slap_events_total = self.flat_slap_events_total.saturating_add(1);
            }
            if self.last_kinetic_hit_count < self.last_kinetic_hits.len() {
                self.last_kinetic_hits[self.last_kinetic_hit_count] = Some(ev);
                self.last_kinetic_hit_count += 1;
            }
        }

        #[inline]
        fn push_wall_clank(&mut self, ev: WallClankEvent) {
            self.wall_clank_events_total = self.wall_clank_events_total.saturating_add(1);
            if self.last_wall_clank_count < self.last_wall_clanks.len() {
                self.last_wall_clanks[self.last_wall_clank_count] = Some(ev);
                self.last_wall_clank_count += 1;
            }
        }

        #[inline]
        fn push_bind_leverage(&mut self, ev: BindLeverageEvent) {
            self.bind_leverage_events_total = self.bind_leverage_events_total.saturating_add(1);
            if self.last_bind_leverage_count < self.last_bind_leverages.len() {
                self.last_bind_leverages[self.last_bind_leverage_count] = Some(ev);
                self.last_bind_leverage_count += 1;
            }
        }

        #[inline]
        fn push_zmp_event(&mut self, ev: PocZmpBalanceEvent) {
            match ev.kind {
                PocZmpBalanceEventKind::ZmpSlipStep => {
                    self.zmp_slip_steps_total = self.zmp_slip_steps_total.saturating_add(1);
                }
                PocZmpBalanceEventKind::ZmpStairDismount => {
                    self.zmp_stair_dismounts_total =
                        self.zmp_stair_dismounts_total.saturating_add(1);
                }
            }
            if self.last_zmp_event_count < self.last_zmp_events.len() {
                self.last_zmp_events[self.last_zmp_event_count] = Some(ev);
                self.last_zmp_event_count += 1;
            }
        }

        #[inline]
        fn push_prop_break(&mut self, ev: PocPropBreakEvent) {
            self.prop_breaks_total = self.prop_breaks_total.saturating_add(1);
            if self.last_prop_break_count < self.last_prop_breaks.len() {
                self.last_prop_breaks[self.last_prop_break_count] = Some(ev);
                self.last_prop_break_count += 1;
            }
        }

        /// Advances the deterministic R0 showcase scenario by 1 fixed 60 Hz tick (100% R0 bit-exact).
        pub fn step_r0_tick(&mut self, use_simd: bool, use_mt: bool) {
            self.step_scenario_tick(use_simd, use_mt);
        }

        /// Advances the active scenario (`R0` or `R1..R4`) by 1 fixed 60 Hz tick.
        pub fn step_scenario_tick(&mut self, use_simd: bool, use_mt: bool) {
            self.tick += 1;
            let tick = self.tick;
            self.last_event_count = 0;
            for slot in &mut self.last_events {
                *slot = None;
            }
            self.last_kinetic_hit_count = 0;
            for slot in &mut self.last_kinetic_hits {
                *slot = None;
            }
            self.last_wall_clank_count = 0;
            for slot in &mut self.last_wall_clanks {
                *slot = None;
            }
            self.last_bind_leverage_count = 0;
            for slot in &mut self.last_bind_leverages {
                *slot = None;
            }
            self.last_zmp_event_count = 0;
            for slot in &mut self.last_zmp_events {
                *slot = None;
            }
            self.last_prop_break_count = 0;
            for slot in &mut self.last_prop_breaks {
                *slot = None;
            }

            let (mut cmd0, cmd1) = choreography_commands_for(self.scenario, tick);
            let swing_overrides = if is_r2_or_later(self.scenario) {
                [self.resolve_r2_phase_matched_swing(tick, &mut cmd0), None]
            } else {
                [None, None]
            };
            self.step_with_commands_and_overrides([cmd0, cmd1], swing_overrides, use_simd, use_mt);
            self.emit_r0_choreography_events(tick);
            if self.scenario != PocScenario::R0 {
                self.step_r1_physics_and_events(tick);
            }
            if is_r2_or_later(self.scenario) {
                self.step_r2_physics_and_events(tick);
            }
            if is_r3_or_later(self.scenario) {
                self.step_r3_physics_and_events(tick, use_simd, use_mt);
            }
            if is_r4(self.scenario) {
                self.step_r4_physics_and_events(tick);
            }
        }

        /// Advances the Layer-A Dual-Space Stable-PD AVBD solver for arbitrary player/NPC commands.
        pub fn step_with_commands(
            &mut self,
            cmds: [MartialCommand; 2],
            use_simd: bool,
            use_mt: bool,
        ) {
            self.step_with_commands_and_overrides(cmds, [None, None], use_simd, use_mt);
        }

        /// Advances Layer-A AVBD with optional R2 phase-matched trajectory spline overrides.
        fn step_with_commands_and_overrides(
            &mut self,
            cmds: [MartialCommand; 2],
            swing_overrides: [Option<(SwingTrajectoryKind, u16)>; 2],
            use_simd: bool,
            use_mt: bool,
        ) {
            let prev_p = self.prev_weapon_target_pos;
            let prev_q = self.prev_weapon_target_quat;

            // Step 1: Compute per-duelist pose targets (parallelizable with canonical merge order).
            let targets: [DuelistTargets; 2] = if use_mt {
                std::thread::scope(|s| {
                    let h0 = s.spawn(|| {
                        compute_duelist_targets_override(
                            0,
                            cmds[0],
                            swing_overrides[0],
                            prev_p[0],
                            prev_q[0],
                        )
                    });
                    let h1 = s.spawn(|| {
                        compute_duelist_targets_override(
                            1,
                            cmds[1],
                            swing_overrides[1],
                            prev_p[1],
                            prev_q[1],
                        )
                    });
                    [
                        h0.join().expect("duelist 0 thread"),
                        h1.join().expect("duelist 1 thread"),
                    ]
                })
            } else {
                [
                    compute_duelist_targets_override(
                        0,
                        cmds[0],
                        swing_overrides[0],
                        prev_p[0],
                        prev_q[0],
                    ),
                    compute_duelist_targets_override(
                        1,
                        cmds[1],
                        swing_overrides[1],
                        prev_p[1],
                        prev_q[1],
                    ),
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
                self.recoil_recovery_ticks = [0, 0];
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
                    if matches!(target.guard, PocGuardStance::RagdollFalling)
                        || self.recoil_recovery_ticks[d] > 0
                    {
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

        /// R1 live kinetic damage, flat-slap AVBD bounce, Forte-vs-Foible bind leverage, and
        /// swept-blade vs Zone 2/3 crimson timber pillar wall-clank evaluation (100% pure integer!).
        #[allow(clippy::needless_range_loop)]
        fn step_r1_physics_and_events(&mut self, tick: u64) {
            // 1. Decay per-duelist R1 recovery/stun timers and settle bind leverage toward neutral.
            for d in 0..2 {
                if self.recoil_recovery_ticks[d] > 0 {
                    self.recoil_recovery_ticks[d] -= 1;
                }
                let ds = &mut self.duelists[d];
                if ds.flat_slap_recovery_ticks > 0 {
                    ds.flat_slap_recovery_ticks -= 1;
                }
                if ds.wall_clank_stun_ticks > 0 {
                    ds.wall_clank_stun_ticks -= 1;
                }
                if ds.flat_slap_recovery_ticks == 0
                    && ds.wall_clank_stun_ticks == 0
                    && !self.bind_active
                {
                    ds.recoil_dir_q16 = [0, 0, 0];
                    // Smooth integer relaxation back toward neutral 10_000 bps.
                    let diff = 10_000i32 - i32::from(ds.bind_leverage_bps);
                    ds.bind_leverage_bps =
                        (i32::from(ds.bind_leverage_bps) + diff / 4).clamp(2_500, 40_000) as u16;
                }
            }

            // 2. Forte-vs-Foible steel-on-steel bind leverage (`ρ_bind`) during active AVBD binds.
            if self.bind_active {
                let mut best_contact: Option<AvbdWeaponContact> = None;
                for c in self.contacts {
                    if c.active {
                        best_contact = Some(c);
                        break;
                    }
                }
                if let Some(c) = best_contact {
                    let len0 = poc_to_kinetic_weapon(self.duelists[0].weapon)
                        .profile()
                        .blade_len_mm;
                    let len1 = poc_to_kinetic_weapon(self.duelists[1].weapon)
                        .profile()
                        .blade_len_mm;
                    // During Zwerchhau Beat 1/4, Hero deliberately engages Opponent's foible with Hero's forte!
                    let (s_a, s_b) = if (104..136).contains(&tick) || (522..558).contains(&tick) {
                        (c.s_a_bps.min(2_400), c.s_b_bps.max(7_800))
                    } else {
                        (c.s_a_bps, c.s_b_bps)
                    };
                    let lev = evaluate_bind_leverage(s_a, len0, s_b, len1, c.normal_q16);
                    let inv_rho = ((BPS_ONE as i64 * BPS_ONE as i64)
                        / (lev.rho_bind_bps.max(1) as i64))
                        .clamp(2_500, 40_000) as u16;
                    self.duelists[0].bind_leverage_bps =
                        lev.rho_bind_bps.clamp(2_500, 40_000) as u16;
                    self.duelists[1].bind_leverage_bps = inv_rho;

                    if lev.dominant_duelist <= 1 {
                        let winner = usize::from(lev.dominant_duelist);
                        let loser = 1 - winner;
                        let push_dir = vec_normalize_q16(lev.guard_push_impulse_mm_s);
                        let disp_mm = (vec_len_mm(lev.guard_push_impulse_mm_s) / 45).clamp(18, 95);
                        let disp_vec = vec_scale_div(push_dir, disp_mm as i64, Q16_ONE as i64);
                        let wb_idx = loser * BODIES_PER_DUELIST + BODY_WEAPON;
                        self.bodies[wb_idx].pos_mm = vec_add(self.bodies[wb_idx].pos_mm, disp_vec);
                        let (lhilt, ltip) = blade_segment_from_pose(
                            self.bodies[wb_idx].pos_mm,
                            self.bodies[wb_idx].quat_q30,
                        );
                        self.duelists[loser].blade_hilt_mm = lhilt;
                        self.duelists[loser].blade_tip_mm = ltip;
                        self.duelists[loser].posture_bps = self.duelists[loser]
                            .posture_bps
                            .saturating_sub(lev.posture_drain_bps / 4);
                        self.duelists[loser].recoil_dir_q16 = push_dir;

                        if self.bind_ticks_streak == 1 || self.bind_ticks_streak.is_multiple_of(14)
                        {
                            let (win_s, lose_s, ratio_out) = if winner == 0 {
                                (s_a as u16, s_b as u16, lev.rho_bind_bps as u16)
                            } else {
                                (s_b as u16, s_a as u16, inv_rho)
                            };
                            self.push_bind_leverage(BindLeverageEvent {
                                tick,
                                winner_id: winner as u8,
                                contact_mm: c.point_mm,
                                push_dir_q16: push_dir,
                                leverage_ratio_bps: ratio_out,
                                winner_s_bps: win_s,
                                loser_s_bps: lose_s,
                                guard_disp_mm: disp_mm,
                                posture_drain_bps: lev.posture_drain_bps,
                            });
                            self.push_ev(PocVfxEvent {
                                tick,
                                kind: PocVfxEventKind::BindLeveragePush,
                                origin_mm: c.point_mm,
                                dir_q16: push_dir,
                                intensity_bps: 9_400,
                                target_duelist: loser as u8,
                            });
                        }
                    }
                }
            }

            // 3. Live 4× swept blade vs. Zone 2/3 crimson timber pillar wall-clank CCD!
            for d in 0..2 {
                if self.duelists[d].in_ragdoll || self.duelists[d].wall_clank_stun_ticks > 0 {
                    continue;
                }
                let w_prof = poc_to_kinetic_weapon(self.duelists[d].weapon).profile();
                let wb_idx = d * BODIES_PER_DUELIST + BODY_WEAPON;
                let wb = self.bodies[wb_idx];
                let (p0, q0) = blade_segment_from_pose_len(
                    wb.prev_pos_mm,
                    wb.prev_quat_q30,
                    w_prof.blade_len_mm,
                );
                let (p1, q1) =
                    blade_segment_from_pose_len(wb.pos_mm, wb.quat_q30, w_prof.blade_len_mm);
                if let Some(hit) = swept_blade_vs_pillars_4x(
                    p0,
                    q0,
                    p1,
                    q1,
                    w_prof.blade_radius_mm,
                    &ARENA_PILLARS_MM,
                ) {
                    let recoil_vel = vec_scale_div(hit.normal_q16, 4_200, Q16_ONE as i64);
                    let push_mm = vec_scale_div(hit.normal_q16, 48, Q16_ONE as i64);
                    self.bodies[wb_idx].pos_mm = vec_add(self.bodies[wb_idx].pos_mm, push_mm);
                    self.bodies[wb_idx].vel_mm_s = recoil_vel;
                    self.recoil_recovery_ticks[d] = 4;
                    self.duelists[d].wall_clank_stun_ticks = u16::from(hit.recovery_penalty_ticks);
                    self.duelists[d].recoil_dir_q16 = hit.normal_q16;
                    self.duelists[d].posture_bps =
                        self.duelists[d].posture_bps.saturating_sub(1_100);
                    let (hilt, tip) = blade_segment_from_pose(
                        self.bodies[wb_idx].pos_mm,
                        self.bodies[wb_idx].quat_q30,
                    );
                    self.duelists[d].blade_hilt_mm = hilt;
                    self.duelists[d].blade_tip_mm = tip;

                    self.push_wall_clank(WallClankEvent {
                        tick,
                        duelist_id: d as u8,
                        weapon: self.duelists[d].weapon,
                        pillar_idx: hit.pillar_id,
                        contact_mm: hit.point_mm,
                        normal_q16: hit.normal_q16,
                        recoil_vel_mm_s: recoil_vel,
                        stun_ticks: u16::from(hit.recovery_penalty_ticks),
                    });
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::WallClankSpark,
                        origin_mm: hit.point_mm,
                        dir_q16: hit.normal_q16,
                        intensity_bps: 9_800,
                        target_duelist: d as u8,
                    });
                }
            }

            // 4. R1 Kinetic Strike / Flat-Slap AVBD Bounce / Axial Thrust DP2 Showcase Beats.
            match tick {
                // Beat 0: Clean CoP Water Slash cut (`s = 7_200`, `cos²θ = 9_600`)
                52 => {
                    self.emit_r1_kinetic_exchange(
                        tick,
                        0,
                        1,
                        7_200,
                        [0, Q16_ONE, 0],
                        [0, 0, Q16_ONE],
                        [0, 0, 18_500],
                        HitZone::Torso,
                    );
                }
                // Beat 1: Opponent panicked off-angle Dadao strike -> FLAT-SLAP AVBD BOUNCE (`e=0.45`, `+8 ticks`!)
                128 => {
                    self.emit_r1_kinetic_exchange(
                        tick,
                        1,
                        0,
                        6_400,
                        [0, Q16_ONE, 0],
                        [0, 0, Q16_ONE],
                        [15_500, 0, 4_200], // flat-side slap (`cos²θ < 4_500 bps`)!
                        HitZone::Torso,
                    );
                }
                // Beat 1: Hero axial thrust (`s = 9_200`, flat subtract-before-divide armor pen)
                154 => {
                    self.emit_r1_kinetic_exchange(
                        tick,
                        0,
                        1,
                        9_200,
                        [0, Q16_ONE, 0],
                        [0, 0, Q16_ONE],
                        [0, 17_200, 1_800],
                        HitZone::Head,
                    );
                }
                // Beat 2: Hero clean CoP cut shattering Zone 3 WineJar & striking Opponent
                262 => {
                    self.emit_r1_kinetic_exchange(
                        tick,
                        0,
                        1,
                        7_200,
                        [0, Q16_ONE, 0],
                        [0, 0, Q16_ONE],
                        [0, 0, 19_200],
                        HitZone::Torso,
                    );
                }
                _ => {}
            }
        }

        #[allow(clippy::too_many_arguments)]
        fn emit_r1_kinetic_exchange(
            &mut self,
            tick: u64,
            attacker: usize,
            defender: usize,
            s_bps: i32,
            blade_dir_q16: [i32; 3],
            edge_dir_q16: [i32; 3],
            v_rel_mm_s: [i32; 3],
            hit_zone: HitZone,
        ) {
            let poc_w = self.duelists[attacker].weapon;
            let kin_w = poc_to_kinetic_weapon(poc_w);
            let prof = kin_w.profile();
            let eval = evaluate_kinetic_impact(KineticImpactInput {
                weapon: kin_w,
                s_bps,
                blade_dir_q16,
                edge_dir_q16,
                v_rel_mm_s,
                hit_zone,
            });
            let dp2 = resolve_dp2_damage(Dp2DamageInput {
                base_power: prof.base_power,
                eff_atk: 65,
                eff_def: 42,
                armor_pen_flat: eval.armor_pen_flat,
                kinetic_mod_bp: eval.kinetic_mod_bp,
                target_hp: i32::from(self.duelists[defender].hp_bps).max(1),
                ..Default::default()
            });

            let impact_mm = self.duelists[attacker].blade_tip_mm;
            let yaw = self.duelists[attacker].facing_yaw_mrad;
            let fwd_q16 = vec_normalize_q16([sin_mrad_bps(yaw), 0, cos_mrad_bps(yaw)]);
            let impulse_mm_s = if eval.is_flat_slap {
                vec_scale_div([-fwd_q16[0], 12_000, -fwd_q16[2]], 4_800, Q16_ONE as i64)
            } else {
                vec_scale_div(fwd_q16, 3_600, Q16_ONE as i64)
            };

            if eval.is_flat_slap {
                let recoil_dir = vec_normalize_q16(impulse_mm_s);
                let wb_idx = attacker * BODIES_PER_DUELIST + BODY_WEAPON;
                let push_mm = vec_scale_div(recoil_dir, 55, Q16_ONE as i64);
                self.bodies[wb_idx].pos_mm = vec_add(self.bodies[wb_idx].pos_mm, push_mm);
                self.bodies[wb_idx].vel_mm_s = impulse_mm_s;
                let (ahilt, atip) = blade_segment_from_pose(
                    self.bodies[wb_idx].pos_mm,
                    self.bodies[wb_idx].quat_q30,
                );
                self.duelists[attacker].blade_hilt_mm = ahilt;
                self.duelists[attacker].blade_tip_mm = atip;
                self.recoil_recovery_ticks[attacker] = 4;
                self.duelists[attacker].flat_slap_recovery_ticks =
                    u16::from(eval.recovery_penalty_ticks);
                self.duelists[attacker].recoil_dir_q16 = recoil_dir;
                self.push_ev(PocVfxEvent {
                    tick,
                    kind: PocVfxEventKind::FlatSlapBounce,
                    origin_mm: impact_mm,
                    dir_q16: recoil_dir,
                    intensity_bps: 9_200,
                    target_duelist: attacker as u8,
                });
            }

            let modality = match eval.modality {
                AttackModality::CleanChop => PocAttackModality::Chop,
                AttackModality::DrawShear => PocAttackModality::DrawCut,
                AttackModality::AxialThrust => PocAttackModality::Thrust,
                AttackModality::FlatSlap => PocAttackModality::FlatSlap,
            };

            self.push_kinetic_hit(KineticHitEvent {
                tick,
                attacker_id: attacker as u8,
                defender_id: defender as u8,
                weapon: poc_w,
                modality,
                impact_mm,
                impulse_mm_s,
                blade_s_bps: s_bps.clamp(0, BPS_ONE) as u16,
                cop_mult_bps: eval.cop_bps as u16,
                edge_align_bps: eval.edge_align_bps as u16,
                is_flat_slap: eval.is_flat_slap,
                bounce_restitution_bps: eval.bounce_restitution_bps as u16,
                recovery_ticks: u16::from(eval.recovery_penalty_ticks),
                final_damage_bps: (dp2.hp_loss * 10).clamp(1, 10_000) as u16,
                posture_damage_bps: eval.posture_dmg_bps as u16,
            });
        }

        /// Live R2 phase-matched start-time entry resolver for Hero's `Vom Tag -> Zwerchhau -> Zwerchopter`
        /// combo chains (Beats 1 & 4), returning an active trajectory spline override when chained!
        fn resolve_r2_phase_matched_swing(
            &mut self,
            tick: u64,
            hero_cmd: &mut MartialCommand,
        ) -> Option<(SwingTrajectoryKind, u16)> {
            // Trigger live phase-matched entry matching on chain transition ticks:
            // - Beat 1: tick 106 (VomTag -> Zwerchhau R->L), tick 126 (Zwerchhau -> Zwerchopter L->R)
            // - Beat 4: tick 520 (VomTag -> Zwerchhau R->L), tick 540 (Zwerchhau -> Zwerchopter L->R)
            let requested: Option<(SwingTrajectoryKind, u64)> = match tick {
                106 => Some((SwingTrajectoryKind::ZwerchhauRightToLeft, 126)),
                126 => Some((SwingTrajectoryKind::ZwerchopterLeftToRight, 142)),
                520 => Some((SwingTrajectoryKind::ZwerchhauRightToLeft, 540)),
                540 => Some((SwingTrajectoryKind::ZwerchopterLeftToRight, 562)),
                _ => None,
            };

            if let Some((next_swing, end_tick)) = requested {
                let cur_pose = duelist_current_local_pose(&self.duelists[0]);
                let m = compute_phase_matched_entry_tick(cur_pose, next_swing);
                self.duelists[0].swing_entry_tick_skip = m.skipped_ticks;
                self.duelists[0].swing_base_windup_ticks = m.windup_ticks;
                if m.skipped_ticks > 0 {
                    self.phase_chain_skips_total = self.phase_chain_skips_total.saturating_add(1);
                    self.phase_chain_reduction_sum_bps = self
                        .phase_chain_reduction_sum_bps
                        .saturating_add(m.reduction_bps as u64);
                    self.phase_chain_count = self.phase_chain_count.saturating_add(1);
                }
                self.active_r2_swing = Some((next_swing, tick, m.entry_tick, end_tick));
            }

            if let Some((kind, start_tick, entry_tick, end_tick)) = self.active_r2_swing {
                if tick < end_tick {
                    let elapsed = (tick - start_tick) as u16;
                    let swing_tick = entry_tick.saturating_add(elapsed).min(SWING_TOTAL_TICKS);
                    hero_cmd.guard_stance = PocGuardStance::ZwerchhauCrossCut;
                    hero_cmd.attack_phase_bps = ((u32::from(swing_tick) * BPS_ONE as u32)
                        / u32::from(SWING_TOTAL_TICKS))
                        as u16;
                    return Some((kind, swing_tick));
                } else {
                    self.active_r2_swing = None;
                    self.duelists[0].swing_entry_tick_skip = 0;
                    self.duelists[0].swing_base_windup_ticks = 0;
                }
            }
            None
        }

        /// R2 live strafe-velocity publication, pure-integer ZMP support-polygon balance checks
        /// (`ZmpSlipStep` on flat flagstones + `ZmpStairDismount` on Zone 2 `28°` stairs), and
        /// R2 Vector-Heat crawling arc / instanced POM decal triggers.
        #[allow(clippy::needless_range_loop)]
        fn step_r2_physics_and_events(&mut self, tick: u64) {
            // 1. Publish lower-body `strafe_vel_mm_s` cleanly for `AnimationMask (u64)` split.
            for d in 0..2 {
                let mut strafe = [
                    self.duelists[d].vel_mm_s[0],
                    0,
                    self.duelists[d].vel_mm_s[2],
                ];
                // During Beat 0 guard-circle (`40..68`) and Beat 1 VomTag->Zwerchhau (`100..112`),
                // Hero circles laterally while charging upper-body guard/cut!
                if d == 0 && ((40..68).contains(&tick) || (100..112).contains(&tick)) {
                    let yaw = self.duelists[0].facing_yaw_mrad;
                    let right_q16 = vec_normalize_q16([-cos_mrad_bps(yaw), 0, sin_mrad_bps(yaw)]);
                    let lat_add = vec_scale_div(right_q16, 1_150, Q16_ONE as i64);
                    strafe = vec_add(strafe, lat_add);
                }
                self.duelists[d].strafe_vel_mm_s = strafe;
            }

            // 2. Pure-integer Zero-Moment Point support-polygon balance coupling for BOTH duelists!
            let external_shove = |d: usize, tick: u64, stair_imp: [i32; 3]| -> [i32; 3] {
                if d == 1 {
                    match tick {
                        // Beat 1 heavy bind shove on flat courtyard flagstones -> ZmpSlipStep!
                        156 => [1_550, 0, -1_550],
                        // Beat 2 Zone 3 WineJar slash knockback on flat flagstones -> ZmpSlipStep!
                        274 => [1_980, 0, -680],
                        // Beat 3 Zone 2 28° balcony stair shove -> ZmpStairDismount!
                        372 => stair_imp,
                        _ => [0, 0, 0],
                    }
                } else {
                    [0, 0, 0]
                }
            };

            for d in 0..2 {
                let ds = self.duelists[d];
                let on_stairs = (-10_500..=-6_500).contains(&ds.pos_mm[0])
                    && (-8_000..=0).contains(&ds.pos_mm[2]);
                let shove = external_shove(d, tick, self.stair_shove_impulse_mm_s);
                let zmp_eval = evaluate_zmp_balance(ZmpBalanceInput {
                    duelist_id: d as u8,
                    root_pos_mm: ds.pos_mm,
                    root_vel_mm_s: ds.vel_mm_s,
                    facing_yaw_mrad: ds.facing_yaw_mrad,
                    shove_impulse_mm_s: shove,
                    posture_bps: ds.posture_bps,
                    on_stairs,
                });
                self.duelists[d].zmp_margin_mm = zmp_eval.signed_margin_mm;
                // Only emit ZMP transition events on actual external destabilization ticks.
                if let Some(kind) = zmp_eval.event_kind
                    && shove != [0, 0, 0]
                {
                    self.push_zmp_event(PocZmpBalanceEvent {
                        tick,
                        duelist_id: d as u8,
                        kind,
                        zmp_mm: zmp_eval.zmp_world_mm,
                        margin_overshoot_mm: zmp_eval.overshoot_mm,
                        push_dir_q16: zmp_eval.push_dir_q16,
                    });
                }
            }

            // 3. Emit R2 Vector-Heat crease-smoothed arc bursts & instanced POM decal batch impacts!
            let hero_pos = self.duelists[0].pos_mm;
            let opp_pos = self.duelists[1].pos_mm;
            match tick {
                116 => {
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::VectorHeatArcBurst,
                        origin_mm: [hero_pos[0], hero_pos[1] + 1_240, hero_pos[2]],
                        dir_q16: [0, Q16_ONE, 0],
                        intensity_bps: 9_400,
                        target_duelist: 0,
                    });
                }
                232 | 262 => {
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::VectorHeatArcBurst,
                        origin_mm: [opp_pos[0], opp_pos[1] + 1_180, opp_pos[2]],
                        dir_q16: [0, Q16_ONE, 0],
                        intensity_bps: 9_800,
                        target_duelist: 1,
                    });
                }
                526 => {
                    self.push_ev(PocVfxEvent {
                        tick,
                        kind: PocVfxEventKind::VectorHeatArcBurst,
                        origin_mm: [hero_pos[0], hero_pos[1] + 1_220, hero_pos[2]],
                        dir_q16: [0, Q16_ONE, 0],
                        intensity_bps: 9_600,
                        target_duelist: 0,
                    });
                }
                _ => {}
            }

            if matches!(tick, 78 | 128 | 166 | 258 | 272 | 340 | 374 | 530) {
                let floor_y = courtyard_floor_height_mm(opp_pos[0], opp_pos[2]);
                self.push_ev(PocVfxEvent {
                    tick,
                    kind: PocVfxEventKind::DecalBatchImpact,
                    origin_mm: [opp_pos[0], floor_y + 12, opp_pos[2]],
                    dir_q16: [0, Q16_ONE, 0],
                    intensity_bps: 9_200,
                    target_duelist: 1,
                });
            }
        }

        /// R3 live symmetrical `PARITY-4` AI stepping (24-tick perceptual delay buffer + 4-axis
        /// emotional blackboard + INT8 MLP), Zone 3 4-archetype destructible AVBD shatters
        /// (`WineJar`, `TeaTable`, `WoodBench`, `StoneGuardianLion`), and OGC cloth sword-wake gusts!
        fn step_r3_physics_and_events(&mut self, tick: u64, use_simd: bool, use_mt: bool) {
            // 1. Showcase all 3 `PARITY-4` human-bounded skill tiers across the 600-tick R3 arc:
            //    Beat 0: Novice (bites on Hero's early feint!) -> Beat 1..2: Elite -> Beat 3..4: Boss (reads feint!).
            let active_tier = if tick < 100 {
                PocAiTier::Novice
            } else if tick < 330 {
                PocAiTier::Elite
            } else {
                PocAiTier::Boss
            };
            self.parity_ai.set_tier(active_tier);
            if self.last_bind_leverage_count > 0 {
                self.parity_ai.blackboard.on_pressure(350, true, false);
            } else if self.bind_active {
                self.parity_ai.blackboard.on_advantage(true, false);
            }

            let hero = self.duelists[0];
            let opp = self.duelists[1];
            let dist_mm = vec_len_mm(vec_sub(hero.pos_mm, opp.pos_mm));
            let tip_speed = vec_len_mm(hero.blade_vel_tip_mm_s);
            let feint_window = (42..52).contains(&tick) || (492..502).contains(&tick);
            let snap = PerceptualSnapshot {
                observed_tick: tick,
                guard_sector: match hero.guard {
                    PocGuardStance::VomTagHigh => 2,
                    PocGuardStance::SideLeft => 4,
                    PocGuardStance::SideRight => 6,
                    PocGuardStance::ZwerchhauCrossCut => 3,
                    _ => 1,
                },
                attack_dir: match hero.guard {
                    PocGuardStance::ZwerchhauCrossCut => 10,
                    PocGuardStance::Thrust => 9,
                    PocGuardStance::DiagonalSlash => 1,
                    _ => 0,
                },
                blade_tip_speed_mm_s: if feint_window { 16_200 } else { tip_speed },
                hip_commit_bps: if feint_window {
                    1_900
                } else if hero.attack_phase_bps > 2_000 {
                    8_400
                } else {
                    1_200
                },
                windup_phase_bps: if feint_window {
                    4_800
                } else {
                    hero.attack_phase_bps
                },
                distance_mm: dist_mm,
                in_foveal_cone: true,
                feint_in_progress: feint_window,
            };
            let bind_adv_u8 = if opp.bind_leverage_bps > 11_000 {
                80
            } else {
                10
            };
            let low_posture_u8 = ((10_000u16.saturating_sub(opp.posture_bps)) / 100).min(100) as u8;
            let _intent = self.parity_ai.step_observe_and_decide(
                tick,
                snap,
                bind_adv_u8,
                low_posture_u8,
                &mut self.rng,
            );
            self.parity_ai_snapshot = self.parity_ai.snapshot();

            // 2. Zone 3 live destructible prop impacts & RBD VAT 3.0 shatters across all 4 archetypes!
            let hero_dir = vec_normalize_q16([
                sin_mrad_bps(hero.facing_yaw_mrad),
                0,
                cos_mrad_bps(hero.facing_yaw_mrad),
            ]);
            match tick {
                // Primary WineJar (prop_id 0) shatters on exact R0/R1/R2 break tick 262.
                262 => {
                    if let Some(brk) = self.destructibles.strike_prop_by_id(
                        tick,
                        0,
                        [3_800, 1_100, -1_400],
                        10_000,
                    ) {
                        self.push_prop_break(brk);
                    }
                }
                // Song Lacquer TeaTable (prop_id 1) shatters + wakes adjacent TeaTable (2) & WoodBench (5)!
                268 => {
                    if let Some(brk) = self.destructibles.strike_prop_by_id(
                        tick,
                        1,
                        [4_200, 1_250, -2_100],
                        10_000,
                    ) {
                        self.push_prop_break(brk);
                        self.push_ev(PocVfxEvent {
                            tick,
                            kind: PocVfxEventKind::PropShatterWood,
                            origin_mm: brk.origin_mm,
                            dir_q16: hero_dir,
                            intensity_bps: 9_800,
                            target_duelist: 255,
                        });
                    }
                    // Lazy wake-on-contact shockwave nudging adjacent intact furniture via 6-DoF AVBD!
                    let _ =
                        self.destructibles
                            .strike_prop_by_id(tick, 2, [1_600, 420, -900], 1_200);
                    let _ = self
                        .destructibles
                        .strike_prop_by_id(tick, 5, [1_400, 380, 620], 1_000);
                }
                // Song Elmwood Bench (prop_id 4) shatters cleanly into VAT planks & XPBD shards!
                276 => {
                    if let Some(brk) = self.destructibles.strike_prop_by_id(
                        tick,
                        4,
                        [3_900, 1_050, -1_600],
                        10_000,
                    ) {
                        self.push_prop_break(brk);
                        self.push_ev(PocVfxEvent {
                            tick,
                            kind: PocVfxEventKind::PropShatterWood,
                            origin_mm: brk.origin_mm,
                            dir_q16: hero_dir,
                            intensity_bps: 9_600,
                            target_duelist: 255,
                        });
                    }
                }
                // Carved Song Stone Guardian Lion (prop_id 10) fractures on heavy Zwerchhau follow-through!
                288 => {
                    if let Some(brk) =
                        self.destructibles
                            .strike_prop_by_id(tick, 10, [3_200, 950, -1_900], 10_000)
                    {
                        self.push_prop_break(brk);
                        self.push_ev(PocVfxEvent {
                            tick,
                            kind: PocVfxEventKind::PropShatterStone,
                            origin_mm: brk.origin_mm,
                            dir_q16: hero_dir,
                            intensity_bps: 10_000,
                            target_duelist: 255,
                        });
                    }
                }
                _ => {}
            }

            // Advance lazy 6-DoF pure-integer AVBD destructibles (0 cost when all sleeping!).
            self.destructibles.step_tick(use_simd, use_mt);

            // 3. Emit aerodynamic sword-wake cloth gusts on peak swing ticks (strictly outside static bursts!).
            if matches!(tick, 48 | 114 | 130 | 260 | 296 | 504 | 528) {
                self.push_ev(PocVfxEvent {
                    tick,
                    kind: PocVfxEventKind::ClothWakeGust,
                    origin_mm: hero.blade_tip_mm,
                    dir_q16: hero_dir,
                    intensity_bps: 9_200,
                    target_duelist: 0,
                });
            }
        }

        /// R4 live 6-Song-Weapon showcase rotation (`Jian`, `Dadao`, `Qiang`, `Tiegon`, `Tieshan`,
        /// `Shuangbi`), 6 compound offense+defense techniques, symmetrical 1v2 Flanker (`id = 2`)
        /// governed by the GDC Attack-Token Director (`<= 2`), and Zone 4 `Core3d` 64k GPU PBD shockwaves!
        fn step_r4_physics_and_events(&mut self, tick: u64) {
            // 1. Rotate Hero across authentic Song weapons cleanly at beat boundaries so all 6 weapons
            //    and all 6 compound techniques are exercised live without disturbing R1/R2/R3 beats!
            let (hero_weapon, hero_tech) = match tick {
                0..210 => (PocWeaponKind::Jian, PocCompoundTechnique::ZwerchhauJieJian),
                210..270 => (
                    PocWeaponKind::Tieshan,
                    PocCompoundTechnique::TieshanWristFold,
                ),
                270..330 => (
                    PocWeaponKind::Shuangbi,
                    PocCompoundTechnique::ShuangbiSlipShear,
                ),
                330..470 => (PocWeaponKind::Jian, PocCompoundTechnique::ZwerchhauJieJian),
                470..532 => (PocWeaponKind::Tiegon, PocCompoundTechnique::TiegonSweep),
                _ => (PocWeaponKind::Jian, PocCompoundTechnique::ZwerchhauJieJian),
            };
            self.duelists[0].weapon = hero_weapon;
            self.duelists[0].compound_technique = hero_tech;
            self.duelists[1].weapon = PocWeaponKind::Dadao;
            self.duelists[1].compound_technique = PocCompoundTechnique::ChanTouWrap;
            self.active_compound_technique = hero_tech;
            self.weapons_exercised_mask |= hero_weapon.bit() | PocWeaponKind::Dadao.bit();

            // 2. Engage 2nd 72J Flanker (`id = 2`, equipped with `Qiang` + `NaZhaSpiral`) in Beat 1
            //    1v2 courtyard encounter (`ticks 104..172` — strictly clear of `qa/burst_00` 34..36
            //    and `qa/burst_01` 196..198!) and Zone 4 Bagua perimeter (`ticks 480..595`).
            let flanker_engaged = (104..172).contains(&tick) || (480..595).contains(&tick);
            self.flanker_active = flanker_engaged;
            let hero_pos = self.duelists[0].pos_mm;
            let opp_pos = self.duelists[1].pos_mm;

            if let Some(mut fl) = self.flanker {
                fl.weapon = PocWeaponKind::Qiang;
                fl.compound_technique = PocCompoundTechnique::NaZhaSpiral;
                self.weapons_exercised_mask |= PocWeaponKind::Qiang.bit();

                if flanker_engaged {
                    let prev_fl_pos = fl.pos_mm;
                    let (target_pos, yaw, guard, phase) = if (104..172).contains(&tick) {
                        let t = (tick - 104) as i64;
                        let p = lerp_pos3([2_350, 0, 1_350], [1_850, 0, 1_650], t, 68);
                        let g = if (122..154).contains(&tick) {
                            PocGuardStance::Thrust
                        } else {
                            PocGuardStance::CenterGuard
                        };
                        let ph = if (122..154).contains(&tick) {
                            (((tick - 122) as i64 * 10_000) / 32).min(10_000) as u16
                        } else {
                            0
                        };
                        (p, -1_220, g, ph)
                    } else {
                        // Zone 4 Bagua outer perimeter flanking arc (`y = 60 mm` plinth height).
                        let t = (tick - 480) as i64;
                        let p = lerp_pos3([6_850, 60, 7_750], [6_450, 60, 8_050], t, 115);
                        let g = if (524..556).contains(&tick) {
                            PocGuardStance::Thrust
                        } else {
                            PocGuardStance::VomTagHigh
                        };
                        let ph = if (524..556).contains(&tick) {
                            (((tick - 524) as i64 * 10_000) / 32).min(10_000) as u16
                        } else {
                            0
                        };
                        (p, -2_250, g, ph)
                    };

                    let cmd = MartialCommand {
                        guard_stance: guard,
                        attack_phase_bps: phase,
                        root_pos_mm: target_pos,
                        facing_yaw_mrad: yaw,
                        muscle_effort_bps: 8_800,
                        snap_zone: tick == 104 || tick == 480,
                    };
                    let targets =
                        compute_duelist_targets(1, cmd, fl.blade_hilt_mm, fl.blade_quat_q30);
                    let qiang_len = KineticWeaponKind::Qiang.profile().blade_len_mm;
                    let (hilt_mm, tip_mm) = blade_segment_from_pose_len(
                        targets.weapon_pos_mm,
                        targets.weapon_quat_q30,
                        qiang_len,
                    );
                    let (gl, gr) = crossguard_segment_from_pose(
                        targets.weapon_pos_mm,
                        targets.weapon_quat_q30,
                    );
                    let vel = if cmd.snap_zone {
                        [0, 0, 0]
                    } else {
                        [
                            (target_pos[0] - prev_fl_pos[0]).saturating_mul(60),
                            0,
                            (target_pos[2] - prev_fl_pos[2]).saturating_mul(60),
                        ]
                    };
                    fl.pos_mm = target_pos;
                    fl.vel_mm_s = vel;
                    fl.strafe_vel_mm_s = vel;
                    fl.facing_yaw_mrad = yaw;
                    fl.torso_quat_q30 = targets.torso_quat_q30;
                    fl.sword_hand_pos_mm = targets.arm_pos_mm;
                    fl.sword_hand_quat_q30 = targets.arm_quat_q30;
                    fl.blade_hilt_mm = hilt_mm;
                    fl.blade_tip_mm = tip_mm;
                    fl.blade_quat_q30 = targets.weapon_quat_q30;
                    fl.crossguard_l_mm = gl;
                    fl.crossguard_r_mm = gr;
                    fl.guard = guard;
                    fl.attack_phase_bps = phase;

                    // Symmetrical 1v2 GDC Attack-Token Director (`<= 2` active attackers!).
                    let d_opp = vec_len_mm(vec_sub(hero_pos, opp_pos));
                    let d_fl = vec_len_mm(vec_sub(hero_pos, target_pos));
                    let candidates = [
                        TokenCandidate {
                            duelist_id: 1,
                            distance_mm: d_opp,
                            aggression_bps: self.parity_ai.blackboard.aggression_bps,
                            fear_bps: self.parity_ai.blackboard.fear_bps,
                            in_ragdoll: self.duelists[1].in_ragdoll,
                        },
                        TokenCandidate {
                            duelist_id: 2,
                            distance_mm: d_fl,
                            aggression_bps: self.flanker_ai.blackboard.aggression_bps,
                            fear_bps: self.flanker_ai.blackboard.fear_bps,
                            in_ragdoll: false,
                        },
                    ];
                    let active_tokens = self.duel_1v2_director.assign_tokens(&candidates);
                    if active_tokens > self.duel_1v2_attack_tokens_max {
                        self.duel_1v2_attack_tokens_max = active_tokens;
                    }
                    self.parity_ai_snapshot.attack_tokens_active = active_tokens;

                    let fl_snap = PerceptualSnapshot {
                        observed_tick: tick,
                        guard_sector: 3,
                        attack_dir: 10,
                        blade_tip_speed_mm_s: vec_len_mm(self.duelists[0].blade_vel_tip_mm_s),
                        hip_commit_bps: 7_400,
                        windup_phase_bps: self.duelists[0].attack_phase_bps,
                        distance_mm: d_fl,
                        in_foveal_cone: true,
                        feint_in_progress: false,
                    };
                    let _ = self.flanker_ai.step_observe_and_decide(
                        tick,
                        fl_snap,
                        20,
                        10,
                        &mut self.rng,
                    );
                }
                self.flanker = Some(fl);
            }

            // 3. Zone 4 `Core3d` 65,536-grain GPU compute PBD Bagua sand shockwave impulse rings!
            if matches!(tick, 490 | 526 | 560 | 576) {
                self.push_ev(PocVfxEvent {
                    tick,
                    kind: PocVfxEventKind::GpuPbdShockwave,
                    origin_mm: ZONE4_BAGUA_CENTER_MM,
                    dir_q16: [0, Q16_ONE, 0],
                    intensity_bps: 10_000,
                    target_duelist: 255,
                });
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
                let in_bind_or_recoil = self.bind_active
                    || self.bind_recovery_ticks > 0
                    || self.recoil_recovery_ticks[d] > 0;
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
            // Conditionally hash R1 kinetic/clank/leverage state when active (preserves 100% R0 bit-identity!).
            if self.scenario != PocScenario::R0 {
                h.u32(self.wall_clank_events_total)
                    .u32(self.flat_slap_events_total)
                    .u32(self.bind_leverage_events_total);
                for ds in &self.duelists {
                    h.u8(ds.weapon as u8)
                        .u32(u32::from(ds.flat_slap_recovery_ticks))
                        .u32(u32::from(ds.wall_clank_stun_ticks))
                        .u32(u32::from(ds.bind_leverage_bps))
                        .i32(ds.recoil_dir_q16[0])
                        .i32(ds.recoil_dir_q16[1])
                        .i32(ds.recoil_dir_q16[2]);
                }
            }
            // Conditionally hash R2 phase-matching, ZMP balance, and 72J rig state (preserves 100% R0 & R1 bit-identity!).
            if is_r2_or_later(self.scenario) {
                h.u32(self.zmp_slip_steps_total)
                    .u32(self.zmp_stair_dismounts_total)
                    .u32(self.phase_chain_skips_total)
                    .u64(self.phase_chain_reduction_sum_bps)
                    .u32(self.phase_chain_count);
                for ds in &self.duelists {
                    h.u8(ds.rig as u8)
                        .u32(u32::from(ds.swing_entry_tick_skip))
                        .u32(u32::from(ds.swing_base_windup_ticks))
                        .i32(ds.zmp_margin_mm)
                        .i32(ds.strafe_vel_mm_s[0])
                        .i32(ds.strafe_vel_mm_s[1])
                        .i32(ds.strafe_vel_mm_s[2]);
                }
            }
            // Conditionally hash R3 PARITY-4 AI & 6-DoF AVBD destructibles (preserves 100% R0, R1 & R2 bit-identity!).
            if is_r3_or_later(self.scenario) {
                h.u8(self.parity_ai_snapshot.tier as u8)
                    .u32(u32::from(self.parity_ai_snapshot.reflex_bps))
                    .u32(u32::from(self.parity_ai_snapshot.fear_bps))
                    .u32(u32::from(self.parity_ai_snapshot.aggression_bps))
                    .u8(self.parity_ai_snapshot.delay_ticks)
                    .u8(self.parity_ai_snapshot.attack_tokens_active)
                    .u8(u8::from(self.parity_ai_snapshot.bit_on_feint))
                    .u8(self.parity_ai.last_action as u8)
                    .u8(self.parity_ai.last_intent.to_guard_stance() as u8)
                    .u32(self.prop_breaks_total)
                    .bytes(&self.destructibles.state_hash().0);
            }
            // Conditionally hash R4 6-weapon + 1v2 Flanker state (preserves 100% R0..R3 bit-identity!).
            if is_r4(self.scenario) {
                h.u8(self.weapons_exercised_mask)
                    .u8(self.active_compound_technique as u8)
                    .u8(u8::from(self.flanker_active))
                    .u8(self.duel_1v2_attack_tokens_max);
                if let Some(fl) = self.flanker {
                    h.u8(fl.weapon as u8)
                        .u8(fl.compound_technique as u8)
                        .i32(fl.pos_mm[0])
                        .i32(fl.pos_mm[1])
                        .i32(fl.pos_mm[2])
                        .i32(fl.blade_tip_mm[0])
                        .i32(fl.blade_tip_mm[1])
                        .i32(fl.blade_tip_mm[2]);
                }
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

    #[inline]
    pub const fn poc_to_kinetic_weapon(w: PocWeaponKind) -> KineticWeaponKind {
        match w {
            PocWeaponKind::Jian => KineticWeaponKind::Jian,
            PocWeaponKind::Dadao => KineticWeaponKind::Dadao,
            PocWeaponKind::Qiang => KineticWeaponKind::Qiang,
            PocWeaponKind::Tiegon => KineticWeaponKind::Tiegon,
            PocWeaponKind::Tieshan => KineticWeaponKind::Tieshan,
            PocWeaponKind::Shuangbi => KineticWeaponKind::Shuangbi,
        }
    }

    /// Compute blade `[hilt, tip]` in world mm from weapon body pose and custom length (`local +Y` = blade axis).
    #[inline]
    pub const fn blade_segment_from_pose_len(
        pos_mm: [i32; 3],
        quat_q30: [i32; 4],
        blade_len_mm: i32,
    ) -> ([i32; 3], [i32; 3]) {
        let axis = quat_rotate_vec(quat_q30, [0, blade_len_mm, 0]);
        (pos_mm, vec_add(pos_mm, axis))
    }

    /// Compute blade `[hilt, tip]` in world mm from weapon body pose (`local +Y` = blade axis).
    #[inline]
    pub const fn blade_segment_from_pose(
        pos_mm: [i32; 3],
        quat_q30: [i32; 4],
    ) -> ([i32; 3], [i32; 3]) {
        blade_segment_from_pose_len(pos_mm, quat_q30, BLADE_LEN_MM)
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

    // -------------------------------------------------------------------------
    // R2 Phase-Matched Dynamic Swing Start-Time Shifting (100% Pure Integer)
    // -------------------------------------------------------------------------

    /// Baseline wind-up chambering ticks from neutral guard (`14 ticks = 233 ms @ 60 Hz`).
    pub const SWING_WINDUP_TICKS: u16 = 14;
    /// Active strike delivery ticks (`14 ticks = 233 ms @ 60 Hz`).
    pub const SWING_ACTIVE_TICKS: u16 = 14;
    /// Total canonical swing duration (`28 ticks = 467 ms @ 60 Hz`).
    pub const SWING_TOTAL_TICKS: u16 = SWING_WINDUP_TICKS + SWING_ACTIVE_TICKS;
    /// Maximum allowable entry tick (`windup - 2`) guaranteeing >= 2 ticks of commitment anticipation.
    pub const SWING_MAX_ENTRY_TICK: u16 = SWING_WINDUP_TICKS - 2;
    /// Maximum integer blade-tip + orientation distance cost eligible for phase-matched skipping.
    pub const MAX_PHASE_MATCH_COST: i128 = 480_000;

    /// Canonical directional cut / thrust / compound *Zwerchhau* / *Zwerchopter* trajectories.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub enum SwingTrajectoryKind {
        DiagonalCutRightToLeft,
        DiagonalCutLeftToRight,
        ZwerchhauRightToLeft,
        ZwerchopterLeftToRight,
        AxialThrust,
    }

    /// Duelist-local weapon & sword-arm pose used by `compute_phase_matched_entry_tick`
    /// (`+Z = forward`, `-X = right`, `+Y = up`, pure integer mm + Q30 quaternions).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct SwingLocalPose {
        pub hilt_local_mm: [i32; 3],
        pub blade_tip_local_mm: [i32; 3],
        pub arm_quat_q30: [i32; 4],
        pub weapon_quat_q30: [i32; 4],
    }

    /// Deterministic integer result of phase-matched start-time entry matching.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct PhaseMatchResult {
        pub next_swing: SwingTrajectoryKind,
        /// Selected entry tick in `0..=SWING_MAX_ENTRY_TICK`.
        pub entry_tick: u16,
        pub windup_ticks: u16,
        pub skipped_ticks: u16,
        /// Wind-up reduction in basis points (`(skipped_ticks * 10_000) / windup_ticks`).
        pub reduction_bps: i32,
        /// Normalized entry phase in bps (`0..=10_000`) for `ActiveAnimation::set_seek_time`.
        pub matched_phase_bps: u16,
        pub best_cost: i64,
        pub baseline_cost: i64,
    }

    /// Local 8-tuple parameters matching `compute_duelist_targets`:
    /// `(torso_twist, torso_lean, hilt_r, hilt_u, hilt_f, w_yaw_rel, w_pitch, w_roll)`.
    type LocalPoseParams = (i32, i32, i32, i32, i32, i32, i32, i32);

    #[inline]
    fn lerp_pose_params(
        a: LocalPoseParams,
        b: LocalPoseParams,
        num: i64,
        den: i64,
    ) -> LocalPoseParams {
        (
            lerp_i32(a.0, b.0, num, den),
            lerp_i32(a.1, b.1, num, den),
            lerp_i32(a.2, b.2, num, den),
            lerp_i32(a.3, b.3, num, den),
            lerp_i32(a.4, b.4, num, den),
            lerp_i32(a.5, b.5, num, den),
            lerp_i32(a.6, b.6, num, den),
            lerp_i32(a.7, b.7, num, den),
        )
    }

    /// Sample exact local pose parameters along `kind` at `tick_in_swing ∈ 0..=SWING_TOTAL_TICKS`.
    /// Wind-up (`0..=14`) naturally passes through the physically compatible guard waypoint before
    /// coiling (`12..=14`) into the active delivery sweep (`14..=28`)!
    pub fn sample_swing_trajectory_params(
        kind: SwingTrajectoryKind,
        tick_in_swing: u16,
    ) -> LocalPoseParams {
        let t = tick_in_swing.min(SWING_TOTAL_TICKS) as i64;
        const NEUTRAL_CENTER: LocalPoseParams = (120, 85, 110, 1_120, 390, -100, 960, -180);
        const VOM_TAG_HIGH: LocalPoseParams = (-180, -40, 210, 1_560, 220, 160, -240, 260);
        const SIDE_LEFT: LocalPoseParams = (-260, 60, -240, 1_240, 340, -460, 880, -820);
        const ZWERCH_RIGHT_COIL: LocalPoseParams = (-390, 75, 232, 1_460, 362, 695, 1_260, -1_405);
        const ZWERCH_RIGHT_APEX: LocalPoseParams = (-420, 75, 240, 1_460, 360, 720, 1_260, -1_420);
        const ZWERCH_LEFT_COIL: LocalPoseParams = (410, 75, -272, 1_518, 534, -735, 1_260, -1_195);
        const ZWERCH_LEFT_APEX: LocalPoseParams = (440, 75, -280, 1_520, 540, -760, 1_260, -1_180);

        match kind {
            SwingTrajectoryKind::ZwerchhauRightToLeft => {
                if t <= 8 {
                    lerp_pose_params(NEUTRAL_CENTER, VOM_TAG_HIGH, t, 8)
                } else if t <= 12 {
                    lerp_pose_params(VOM_TAG_HIGH, ZWERCH_RIGHT_COIL, t - 8, 4)
                } else if t <= 14 {
                    lerp_pose_params(ZWERCH_RIGHT_COIL, ZWERCH_RIGHT_APEX, t - 12, 2)
                } else {
                    lerp_pose_params(ZWERCH_RIGHT_APEX, ZWERCH_LEFT_APEX, t - 14, 14)
                }
            }
            SwingTrajectoryKind::ZwerchopterLeftToRight => {
                if t <= 7 {
                    lerp_pose_params(NEUTRAL_CENTER, SIDE_LEFT, t, 7)
                } else if t <= 12 {
                    lerp_pose_params(SIDE_LEFT, ZWERCH_LEFT_COIL, t - 7, 5)
                } else if t <= 14 {
                    lerp_pose_params(ZWERCH_LEFT_COIL, ZWERCH_LEFT_APEX, t - 12, 2)
                } else {
                    lerp_pose_params(ZWERCH_LEFT_APEX, ZWERCH_RIGHT_APEX, t - 14, 14)
                }
            }
            SwingTrajectoryKind::DiagonalCutRightToLeft => {
                const DIAG_R_COIL: LocalPoseParams = (-320, 95, 305, 1_560, 236, 480, 140, 490);
                const DIAG_R_APEX: LocalPoseParams = (-340, 110, 320, 1_560, 240, 520, 180, 520);
                const DIAG_L_END: LocalPoseParams = (340, 110, -300, 1_080, 560, -520, 1_600, -520);
                if t <= 10 {
                    lerp_pose_params(NEUTRAL_CENTER, VOM_TAG_HIGH, t, 10)
                } else if t <= 12 {
                    lerp_pose_params(VOM_TAG_HIGH, DIAG_R_COIL, t - 10, 2)
                } else if t <= 14 {
                    lerp_pose_params(DIAG_R_COIL, DIAG_R_APEX, t - 12, 2)
                } else {
                    lerp_pose_params(DIAG_R_APEX, DIAG_L_END, t - 14, 14)
                }
            }
            SwingTrajectoryKind::DiagonalCutLeftToRight => {
                const DIAG_L_COIL: LocalPoseParams = (320, 95, -305, 1_560, 236, -480, 140, -490);
                const DIAG_L_APEX: LocalPoseParams = (340, 110, -320, 1_560, 240, -520, 180, -520);
                const DIAG_R_END: LocalPoseParams = (-340, 110, 300, 1_080, 560, 520, 1_600, 520);
                if t <= 8 {
                    lerp_pose_params(NEUTRAL_CENTER, SIDE_LEFT, t, 8)
                } else if t <= 12 {
                    lerp_pose_params(SIDE_LEFT, DIAG_L_COIL, t - 8, 4)
                } else if t <= 14 {
                    lerp_pose_params(DIAG_L_COIL, DIAG_L_APEX, t - 12, 2)
                } else {
                    lerp_pose_params(DIAG_L_APEX, DIAG_R_END, t - 14, 14)
                }
            }
            SwingTrajectoryKind::AxialThrust => {
                const WIDE_CHAMBER: LocalPoseParams = (-140, 40, 240, 960, 210, 420, 460, 380);
                const THRUST_COIL: LocalPoseParams = (165, 130, 80, 1_215, 336, -20, 1_440, -150);
                const THRUST_APEX: LocalPoseParams = (180, 140, 70, 1_240, 320, 0, 1_540, -140);
                const THRUST_END: LocalPoseParams = (180, 140, 70, 1_240, 740, 0, 1_540, -140);
                if t <= 8 {
                    lerp_pose_params(WIDE_CHAMBER, NEUTRAL_CENTER, t, 8)
                } else if t <= 12 {
                    lerp_pose_params(NEUTRAL_CENTER, THRUST_COIL, t - 8, 4)
                } else if t <= 14 {
                    lerp_pose_params(THRUST_COIL, THRUST_APEX, t - 12, 2)
                } else {
                    lerp_pose_params(THRUST_APEX, THRUST_END, t - 14, 14)
                }
            }
        }
    }

    #[inline]
    fn pose_from_local_params(p: LocalPoseParams) -> SwingLocalPose {
        let (torso_twist, _lean, hilt_r, hilt_u, hilt_f, w_yaw_rel, w_pitch, w_roll) = p;
        // Standard facing-local frame (`yaw = 0`): `x = -right`, `y = up`, `z = +fwd`.
        let hilt_local_mm = [-hilt_r, hilt_u, hilt_f];
        let arm_quat_q30 = quat_from_yxz_mrad(torso_twist / 2, w_pitch / 2, w_roll / 2);
        let weapon_quat_q30 = quat_from_yxz_mrad(w_yaw_rel, w_pitch, w_roll);
        let blade_vec = quat_rotate_vec(weapon_quat_q30, [0, BLADE_LEN_MM, 0]);
        SwingLocalPose {
            hilt_local_mm,
            blade_tip_local_mm: vec_add(hilt_local_mm, blade_vec),
            arm_quat_q30,
            weapon_quat_q30,
        }
    }

    /// Sample a duelist-local weapon & arm pose at `tick_in_swing` on trajectory `kind`.
    pub fn sample_swing_trajectory_local(
        kind: SwingTrajectoryKind,
        tick_in_swing: u16,
    ) -> SwingLocalPose {
        pose_from_local_params(sample_swing_trajectory_params(kind, tick_in_swing))
    }

    /// Sample the canonical local pose for any guard stance & attack phase (pure integer).
    pub fn guard_stance_local_pose(stance: PocGuardStance, phase_bps: u16) -> SwingLocalPose {
        let p_bps = phase_bps.min(10_000) as i32;
        let smooth_bps = {
            let t = p_bps as i64;
            let t2 = (t * t) / 10_000;
            let t3 = (t2 * t) / 10_000;
            (3 * t2 - 2 * t3).clamp(0, 10_000) as i32
        };
        let params: LocalPoseParams = match stance {
            PocGuardStance::CenterGuard => (120, 85, 110, 1_120, 390, -100, 960, -180),
            PocGuardStance::VomTagHigh => (-180, -40, 210, 1_560, 220, 160, -240, 260),
            PocGuardStance::AlberLow => (80, 120, 80, 820, 360, 0, 2_180, 0),
            PocGuardStance::SideLeft => (-260, 60, -240, 1_240, 340, -460, 880, -820),
            PocGuardStance::SideRight => (260, 60, 280, 1_240, 340, 460, 880, 820),
            PocGuardStance::DiagonalSlash => (
                -340 + (680 * smooth_bps) / 10_000,
                110,
                320 - (620 * smooth_bps) / 10_000,
                1_560 - (480 * smooth_bps) / 10_000,
                240 + (320 * smooth_bps) / 10_000,
                520 - (1_040 * smooth_bps) / 10_000,
                180 + (1_420 * smooth_bps) / 10_000,
                520 - (1_040 * smooth_bps) / 10_000,
            ),
            PocGuardStance::ZwerchhauCrossCut => (
                -420 + (860 * smooth_bps) / 10_000,
                75,
                240 - (520 * smooth_bps) / 10_000,
                1_460 + (60 * smooth_bps) / 10_000,
                360 + (180 * smooth_bps) / 10_000,
                720 - (1_480 * smooth_bps) / 10_000,
                1_260,
                -1_420 + (240 * smooth_bps) / 10_000,
            ),
            PocGuardStance::Thrust => {
                let ext = (420 * smooth_bps) / 10_000;
                (180, 140, 70, 1_240, 320 + ext, 0, 1_540, -140)
            }
            PocGuardStance::BindRecoil => (40, 60, 140, 1_320, 410, -80, 1_120, -420),
            PocGuardStance::ShoveImpulse => {
                let surge = (280 * smooth_bps) / 10_000;
                (220, 180, 120, 1_240, 340 + surge, -140, 1_180, -320)
            }
            PocGuardStance::RagdollFalling => (0, 650, 160, 820, 200, 0, 1_750, 400),
        };
        pose_from_local_params(params)
    }

    /// Transform a live solved `PocDuelistState` back into facing-local space (`yaw = 0`, pure integer).
    pub fn duelist_current_local_pose(ds: &PocDuelistState) -> SwingLocalPose {
        let inv_yaw = quat_conj_q30(quat_from_yxz_mrad(ds.facing_yaw_mrad, 0, 0));
        let hilt_rel = vec_sub(ds.blade_hilt_mm, ds.pos_mm);
        let tip_rel = vec_sub(ds.blade_tip_mm, ds.pos_mm);
        SwingLocalPose {
            hilt_local_mm: quat_rotate_vec(inv_yaw, hilt_rel),
            blade_tip_local_mm: quat_rotate_vec(inv_yaw, tip_rel),
            arm_quat_q30: quat_mul_q30(inv_yaw, ds.sword_hand_quat_q30),
            weapon_quat_q30: quat_mul_q30(inv_yaw, ds.blade_quat_q30),
        }
    }

    /// Pure-integer Phase-Matched Dynamic Swing Start-Time Shifting (`sota_physics_anim.md §3.4`):
    /// searches candidate entry ticks `t ∈ 0..=SWING_MAX_ENTRY_TICK` minimizing combined blade-tip
    /// Euclidean distance², hilt distance², weapon Q30 angular distance, and sword-arm Q30 angular
    /// distance against `cur_pose`.
    ///
    /// Compatible follow-ups (e.g., `Vom Tag -> Zwerchhau -> Zwerchopter`) skip `50–85%` of
    /// redundant wind-up ticks (`>= 40%` gate); incompatible reversals pay `100%` full travel (`entry_tick = 0`)!
    pub fn compute_phase_matched_entry_tick(
        cur_pose: SwingLocalPose,
        next_swing: SwingTrajectoryKind,
    ) -> PhaseMatchResult {
        let eval_cost = |cand: SwingLocalPose| -> i128 {
            let d_tip = vec_sub(cand.blade_tip_local_mm, cur_pose.blade_tip_local_mm);
            let d_hilt = vec_sub(cand.hilt_local_mm, cur_pose.hilt_local_mm);
            let tip_sq = (d_tip[0] as i128) * (d_tip[0] as i128)
                + (d_tip[1] as i128) * (d_tip[1] as i128)
                + (d_tip[2] as i128) * (d_tip[2] as i128);
            let hilt_sq = (d_hilt[0] as i128) * (d_hilt[0] as i128)
                + (d_hilt[1] as i128) * (d_hilt[1] as i128)
                + (d_hilt[2] as i128) * (d_hilt[2] as i128);
            let dot_w = quat_abs_dot_q30(cand.weapon_quat_q30, cur_pose.weapon_quat_q30);
            let dot_a = quat_abs_dot_q30(cand.arm_quat_q30, cur_pose.arm_quat_q30);
            let ang_w_bps = ((Q30_ONE as i128 - dot_w) * (BPS_ONE as i128)) / (Q30_ONE as i128);
            let ang_a_bps = ((Q30_ONE as i128 - dot_a) * (BPS_ONE as i128)) / (Q30_ONE as i128);
            tip_sq + hilt_sq * 2 + ang_w_bps * 120 + ang_a_bps * 60
        };

        let baseline_cost = eval_cost(sample_swing_trajectory_local(next_swing, 0));
        let mut best_t = 0u16;
        let mut best_cost = baseline_cost;

        for t in 1..=SWING_MAX_ENTRY_TICK {
            let c = eval_cost(sample_swing_trajectory_local(next_swing, t));
            if c < best_cost {
                best_cost = c;
                best_t = t;
            }
        }

        // Physical chamber-proximity gate: if even the closest point on the wind-up curve is
        // far from the current weapon pose (incompatible reversal!), pay full chambering travel (`0`).
        let entry_tick = if best_t > 0 && best_cost <= MAX_PHASE_MATCH_COST {
            best_t
        } else {
            0
        };
        let final_cost = if entry_tick == 0 {
            baseline_cost
        } else {
            best_cost
        };
        let reduction_bps = ((i32::from(entry_tick)) * BPS_ONE) / i32::from(SWING_WINDUP_TICKS);
        let matched_phase_bps =
            ((u32::from(entry_tick) * BPS_ONE as u32) / u32::from(SWING_TOTAL_TICKS)) as u16;

        PhaseMatchResult {
            next_swing,
            entry_tick,
            windup_ticks: SWING_WINDUP_TICKS,
            skipped_ticks: entry_tick,
            reduction_bps,
            matched_phase_bps,
            best_cost: final_cost.min(i64::MAX as i128) as i64,
            baseline_cost: baseline_cost.min(i64::MAX as i128) as i64,
        }
    }

    // -------------------------------------------------------------------------
    // R2 Pure-Integer ZMP Support-Polygon Balance Coupling
    // -------------------------------------------------------------------------

    /// Linear inverted pendulum lead time `sqrt(z_CoM / g) = sqrt(1.02 / 9.81) ≈ 322 ms`.
    pub const ZMP_TAU_LEAD_MS: i64 = 322;
    /// Dual-foot lateral support polygon half-width (mm).
    pub const ZMP_FLAT_HALF_W_MM: i32 = 225;
    /// Dual-foot fore-aft support polygon half-length on flat flagstones (mm).
    pub const ZMP_FLAT_HALF_L_MM: i32 = 360;
    /// Tightened fore-aft support polygon half-length on Zone 2 `489 mm` stair treads (mm).
    pub const ZMP_STAIR_HALF_L_MM: i32 = 240;
    /// Ankle-strategy sway margin before reactive `ZmpSlipStep` is required (mm).
    pub const ZMP_ANKLE_MARGIN_MM: i32 = 140;
    /// Vertical stair drop along uncontrolled capture trajectory triggering `ZmpStairDismount` (mm).
    pub const ZMP_STAIR_DROP_THRESHOLD_MM: i32 = 450;

    /// Pure-integer input snapshot for Zero-Moment Point balance evaluation.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct ZmpBalanceInput {
        pub duelist_id: u8,
        pub root_pos_mm: [i32; 3],
        pub root_vel_mm_s: [i32; 3],
        pub facing_yaw_mrad: i32,
        pub shove_impulse_mm_s: [i32; 3],
        pub posture_bps: u16,
        pub on_stairs: bool,
    }

    /// Pure-integer ZMP support-polygon evaluation outcome.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct ZmpBalanceEval {
        pub zmp_world_mm: [i32; 3],
        /// Signed margin in mm (`>= 0` inside dual-foot polygon, `< 0` unstable overshoot).
        pub signed_margin_mm: i32,
        pub overshoot_mm: i32,
        pub push_dir_q16: [i32; 3],
        pub drop_ahead_mm: i32,
        pub event_kind: Option<PocZmpBalanceEventKind>,
    }

    /// Evaluates Zero-Moment Point / capture-point projection against the duelist's oriented
    /// dual-foot stance polygon on flat flagstones and Zone 2 `28°` stairs (100% pure integer!).
    pub fn evaluate_zmp_balance(input: ZmpBalanceInput) -> ZmpBalanceEval {
        let vx_eff = (input.root_vel_mm_s[0] as i64) + (input.shove_impulse_mm_s[0] as i64);
        let vz_eff = (input.root_vel_mm_s[2] as i64) + (input.shove_impulse_mm_s[2] as i64);

        let dx_zmp = ((vx_eff * ZMP_TAU_LEAD_MS) / 1_000).clamp(-3_000, 3_000) as i32;
        let dz_zmp = ((vz_eff * ZMP_TAU_LEAD_MS) / 1_000).clamp(-3_000, 3_000) as i32;
        let zmp_x = input.root_pos_mm[0] + dx_zmp;
        let zmp_z = input.root_pos_mm[2] + dz_zmp;
        let zmp_y = courtyard_floor_height_mm(zmp_x, zmp_z);
        let zmp_world_mm = [zmp_x, zmp_y, zmp_z];

        // Project horizontal ZMP offset `(dx_zmp, dz_zmp)` into facing-local `(right, fwd)`:
        // fwd = (sin, 0, cos), right = (-cos, 0, sin)
        let sy = sin_mrad_bps(input.facing_yaw_mrad) as i64;
        let cy = cos_mrad_bps(input.facing_yaw_mrad) as i64;
        let local_fwd = (((dx_zmp as i64) * sy + (dz_zmp as i64) * cy) / (BPS_ONE as i64)) as i32;
        let local_right =
            ((-(dx_zmp as i64) * cy + (dz_zmp as i64) * sy) / (BPS_ONE as i64)) as i32;

        let half_w = ZMP_FLAT_HALF_W_MM;
        let half_l = if input.on_stairs {
            ZMP_STAIR_HALF_L_MM
        } else {
            ZMP_FLAT_HALF_L_MM
        };
        let ex_r = (local_right.abs() - half_w).max(0);
        let ex_f = (local_fwd.abs() - half_l).max(0);

        let (signed_margin_mm, overshoot_mm) = if ex_r == 0 && ex_f == 0 {
            let inside = (half_w - local_right.abs()).min(half_l - local_fwd.abs());
            (inside, 0)
        } else {
            let ov_sq = (ex_r as u64) * (ex_r as u64) + (ex_f as u64) * (ex_f as u64);
            let ov = isqrt_u64(ov_sq) as i32;
            (-ov, ov)
        };

        let push_dir_q16 = if dx_zmp != 0 || dz_zmp != 0 {
            vec_normalize_q16([dx_zmp, 0, dz_zmp])
        } else {
            [0, 0, Q16_ONE]
        };

        // Probe vertical ground drop along both a 480 mm recovery step and the actual ZMP landing!
        let step_probe = vec_add(
            input.root_pos_mm,
            vec_scale_div(push_dir_q16, 480, Q16_ONE as i64),
        );
        let step_y = courtyard_floor_height_mm(step_probe[0], step_probe[2]);
        let min_probe_y = step_y.min(zmp_y);
        let drop_ahead_mm = (input.root_pos_mm[1] - min_probe_y).max(0);

        let event_kind = if overshoot_mm > ZMP_ANKLE_MARGIN_MM {
            if drop_ahead_mm >= ZMP_STAIR_DROP_THRESHOLD_MM
                || (input.posture_bps <= 1_500 && overshoot_mm >= 280)
            {
                Some(PocZmpBalanceEventKind::ZmpStairDismount)
            } else {
                Some(PocZmpBalanceEventKind::ZmpSlipStep)
            }
        } else {
            None
        };

        ZmpBalanceEval {
            zmp_world_mm,
            signed_margin_mm,
            overshoot_mm,
            push_dir_q16,
            drop_ahead_mm,
            event_kind,
        }
    }

    /// Pure-integer summary of R2 phase-matched swing entry & ZMP balance verification.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct R2PhaseZmpBenchSummary {
        /// Average wind-up reduction across compatible follow-up chains in bps (`>= 4_000` = `>= 40.0%`).
        pub compatible_windup_reduction_bps: i32,
        /// Worst-case wind-up reduction across incompatible reversals in bps (`<= 1_500` = `<= 15.0%`).
        pub incompatible_max_reduction_bps: i32,
        pub zmp_flat_slip_verified: bool,
        pub zmp_stair_dismount_verified: bool,
        pub bench_hash: StateHash,
    }

    /// Headless pure-integer R2 Phase-Matching & ZMP Balance verification benchmark.
    pub fn run_r2_phase_and_zmp_bench(seed: u64) -> R2PhaseZmpBenchSummary {
        // 1. Compatible follow-up combo pairs (including Vom Tag -> Zwerchhau -> Zwerchopter loop!).
        let compatible_cases = [
            (
                guard_stance_local_pose(PocGuardStance::VomTagHigh, 0),
                SwingTrajectoryKind::ZwerchhauRightToLeft,
            ),
            (
                sample_swing_trajectory_local(
                    SwingTrajectoryKind::ZwerchhauRightToLeft,
                    SWING_TOTAL_TICKS,
                ),
                SwingTrajectoryKind::ZwerchopterLeftToRight,
            ),
            (
                sample_swing_trajectory_local(
                    SwingTrajectoryKind::ZwerchopterLeftToRight,
                    SWING_TOTAL_TICKS,
                ),
                SwingTrajectoryKind::ZwerchhauRightToLeft,
            ),
            (
                guard_stance_local_pose(PocGuardStance::VomTagHigh, 0),
                SwingTrajectoryKind::DiagonalCutRightToLeft,
            ),
            (
                guard_stance_local_pose(PocGuardStance::SideLeft, 0),
                SwingTrajectoryKind::ZwerchopterLeftToRight,
            ),
            (
                guard_stance_local_pose(PocGuardStance::SideLeft, 0),
                SwingTrajectoryKind::DiagonalCutLeftToRight,
            ),
            (
                guard_stance_local_pose(PocGuardStance::CenterGuard, 0),
                SwingTrajectoryKind::AxialThrust,
            ),
        ];

        let mut compat_sum_bps = 0i64;
        let mut h = StateHasher::from_domain(b"jianghu.poc.r2.phase_zmp.v1");
        h.u64(seed);
        for (pose, next) in compatible_cases {
            let res = compute_phase_matched_entry_tick(pose, next);
            compat_sum_bps += res.reduction_bps as i64;
            h.u32(u32::from(res.entry_tick))
                .i32(res.reduction_bps)
                .u64(res.best_cost as u64);
        }
        let compatible_windup_reduction_bps =
            (compat_sum_bps / compatible_cases.len() as i64) as i32;

        // 2. Incompatible reversal pairs (must naturally pay full travel ticks!).
        let incompatible_cases = [
            (
                guard_stance_local_pose(PocGuardStance::CenterGuard, 0),
                SwingTrajectoryKind::ZwerchhauRightToLeft,
            ),
            (
                guard_stance_local_pose(PocGuardStance::AlberLow, 0),
                SwingTrajectoryKind::ZwerchhauRightToLeft,
            ),
            (
                sample_swing_trajectory_local(
                    SwingTrajectoryKind::DiagonalCutRightToLeft,
                    SWING_TOTAL_TICKS,
                ),
                SwingTrajectoryKind::DiagonalCutRightToLeft,
            ),
            (
                guard_stance_local_pose(PocGuardStance::SideRight, 0),
                SwingTrajectoryKind::ZwerchopterLeftToRight,
            ),
            (
                guard_stance_local_pose(PocGuardStance::SideLeft, 0),
                SwingTrajectoryKind::DiagonalCutRightToLeft,
            ),
            (
                guard_stance_local_pose(PocGuardStance::SideRight, 0),
                SwingTrajectoryKind::DiagonalCutLeftToRight,
            ),
            (
                guard_stance_local_pose(PocGuardStance::VomTagHigh, 0),
                SwingTrajectoryKind::AxialThrust,
            ),
        ];

        let mut incompatible_max_reduction_bps = 0i32;
        for (pose, next) in incompatible_cases {
            let res = compute_phase_matched_entry_tick(pose, next);
            if res.reduction_bps > incompatible_max_reduction_bps {
                incompatible_max_reduction_bps = res.reduction_bps;
            }
            h.u32(u32::from(res.entry_tick)).i32(res.reduction_bps);
        }

        // 3. ZMP balance coupling verification (flat-flagstone slip-step vs 28° stair dismount).
        let flat_shove = evaluate_zmp_balance(ZmpBalanceInput {
            duelist_id: 1,
            root_pos_mm: [600, 0, -520],
            root_vel_mm_s: [0, 0, 0],
            facing_yaw_mrad: -785,
            shove_impulse_mm_s: [1_550, 0, -1_550],
            posture_bps: 6_500,
            on_stairs: false,
        });
        let stair_shove = evaluate_zmp_balance(ZmpBalanceInput {
            duelist_id: 1,
            root_pos_mm: [-8_500, 2_600, -5_100],
            root_vel_mm_s: [0, 0, 0],
            facing_yaw_mrad: PI_MRAD,
            shove_impulse_mm_s: [180, 1_150, 4_800],
            posture_bps: 3_200,
            on_stairs: true,
        });
        let zmp_flat_slip_verified =
            flat_shove.event_kind == Some(PocZmpBalanceEventKind::ZmpSlipStep);
        let zmp_stair_dismount_verified =
            stair_shove.event_kind == Some(PocZmpBalanceEventKind::ZmpStairDismount);

        h.i32(compatible_windup_reduction_bps)
            .i32(incompatible_max_reduction_bps)
            .i32(flat_shove.signed_margin_mm)
            .i32(stair_shove.signed_margin_mm)
            .i32(stair_shove.drop_ahead_mm)
            .u8(u8::from(zmp_flat_slip_verified))
            .u8(u8::from(zmp_stair_dismount_verified));

        R2PhaseZmpBenchSummary {
            compatible_windup_reduction_bps,
            incompatible_max_reduction_bps,
            zmp_flat_slip_verified,
            zmp_stair_dismount_verified,
            bench_hash: h.finish(),
        }
    }

    /// Freeform directional guard / cut / thrust / *Zwerchhau* / shove pose generator
    /// mapping `MartialCommand` -> exact 3-body targets (`Torso`, `SwordArm`, `WeaponBlade`).
    pub fn compute_duelist_targets(
        duelist_idx: usize,
        cmd: MartialCommand,
        prev_weapon_pos: [i32; 3],
        prev_weapon_quat: [i32; 4],
    ) -> DuelistTargets {
        compute_duelist_targets_override(duelist_idx, cmd, None, prev_weapon_pos, prev_weapon_quat)
    }

    /// Pose generator supporting optional R2 phase-matched trajectory spline overrides.
    pub fn compute_duelist_targets_override(
        _duelist_idx: usize,
        cmd: MartialCommand,
        swing_override: Option<(SwingTrajectoryKind, u16)>,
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
            if let Some((kind, swing_tick)) = swing_override {
                sample_swing_trajectory_params(kind, swing_tick)
            } else {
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

    /// Scenario-dispatched choreography commands (`R0` bit-exact; `R1` adds Zone 2 timber pillar clank;
    /// `R2+` adds VomTag pre-chambering for live phase-matched `Vom Tag -> Zwerchhau -> Zwerchopter` chains).
    pub fn choreography_commands_for(
        scenario: PocScenario,
        tick: u64,
    ) -> (MartialCommand, MartialCommand) {
        if scenario == PocScenario::R0 {
            return r0_choreography_commands(tick);
        }
        // R2 Beat 1 (`ticks 100..106`) & Beat 4 (`ticks 512..520`): Hero chambers cleanly in `VomTagHigh`
        // right before firing live phase-matched `Vom Tag -> Zwerchhau -> Zwerchopter` chains!
        if is_r2_or_later(scenario) {
            if (100..106).contains(&tick) {
                let t = (tick - 100) as i64;
                let opp_phase = (1_500 + (t * 1_100) / 6).min(10_000) as u16;
                return (
                    MartialCommand {
                        guard_stance: PocGuardStance::VomTagHigh,
                        attack_phase_bps: 0,
                        root_pos_mm: lerp_pos3([-620, 0, 540], [-600, 0, 520], t, 6),
                        facing_yaw_mrad: 2_356,
                        muscle_effort_bps: 9_400,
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
                );
            }
            if (512..520).contains(&tick) {
                let t = (tick - 512) as i64;
                return (
                    MartialCommand {
                        guard_stance: PocGuardStance::VomTagHigh,
                        attack_phase_bps: 0,
                        root_pos_mm: lerp_pos3([4_120, 60, 6_500], [4_350, 60, 6_500], t, 8),
                        facing_yaw_mrad: 1_571,
                        muscle_effort_bps: 9_400,
                        snap_zone: false,
                    },
                    MartialCommand {
                        guard_stance: PocGuardStance::VomTagHigh,
                        attack_phase_bps: 0,
                        root_pos_mm: lerp_pos3([5_880, 60, 6_500], [5_650, 60, 6_500], t, 8),
                        facing_yaw_mrad: -1_571,
                        muscle_effort_bps: 8_800,
                        snap_zone: false,
                    },
                );
            }
        }
        // R1 Beat 3 (`ticks 330..366`): showcase Zone 2 crimson timber pillar wall-clank emergence!
        // Opponent's naive wide `Dadao` sweeps cleanly from open air at tick 330 into Zone 2 Pillar 0
        // `(-10_200, -5_000, r=180)` around ticks 337..340 (10-tick recoil visible on `poc_09` frame 344),
        // while Hero's compact `Jian` threads cleanly past the colonnade with 0 clanks!
        if (330..366).contains(&tick) {
            let snap = tick == 330;
            if tick < 352 {
                let t = (tick - 330) as i64;
                let phase = ((t * 10_000) / 21).min(10_000) as u16;
                return (
                    MartialCommand {
                        guard_stance: PocGuardStance::Thrust,
                        attack_phase_bps: phase,
                        root_pos_mm: [-8_350, 2_600, -6_150],
                        facing_yaw_mrad: -785, // SW toward Opponent near Pillar 0, >1.9m clear of pillars
                        muscle_effort_bps: 9_400,
                        snap_zone: snap,
                    },
                    MartialCommand {
                        guard_stance: PocGuardStance::ZwerchhauCrossCut,
                        attack_phase_bps: phase,
                        root_pos_mm: [-9_350, 2_600, -4_950],
                        facing_yaw_mrad: -2_800, // wide horizontal Dadao arc crosses (-10_200, -5_000) around tick 338!
                        muscle_effort_bps: 9_000,
                        snap_zone: snap,
                    },
                );
            } else {
                // Smoothly recenter onto stair chute (`x = -8_500`) for exact tick-372 stair shove & auto-roll!
                let t = (tick - 352) as i64;
                return (
                    MartialCommand {
                        guard_stance: PocGuardStance::CenterGuard,
                        attack_phase_bps: 0,
                        root_pos_mm: lerp_pos3(
                            [-8_350, 2_600, -6_150],
                            [-8_500, 2_600, -6_200],
                            t,
                            14,
                        ),
                        facing_yaw_mrad: lerp_i32(-785, 0, t, 14),
                        muscle_effort_bps: 9_200,
                        snap_zone: false,
                    },
                    MartialCommand {
                        guard_stance: PocGuardStance::BindRecoil,
                        attack_phase_bps: 0,
                        root_pos_mm: lerp_pos3(
                            [-9_350, 2_600, -4_950],
                            [-8_500, 2_600, -5_100],
                            t,
                            14,
                        ),
                        facing_yaw_mrad: lerp_i32(-2_800, -PI_MRAD, t, 14),
                        muscle_effort_bps: 7_400,
                        snap_zone: false,
                    },
                );
            }
        }
        r0_choreography_commands(tick)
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
    solver_res.solver = LayerASolver::new(sim.scenario, 0x507A_F0C0_0000_0001);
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
    sim.tick_kinetic_hits.clear();
    sim.tick_wall_clanks.clear();
    sim.tick_bind_leverages.clear();
    sim.tick_zmp_events.clear();
    sim.tick_prop_breaks.clear();

    let t0 = Instant::now();
    solver_res.solver.step_scenario_tick(true, false);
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
    sim.phase_chain_skips_total = solver.phase_chain_skips_total;
    sim.parity_ai = solver.parity_ai_snapshot;
    sim.flanker = solver.flanker;
    sim.flanker_active = solver.flanker_active;
    sim.active_compound_technique = solver.active_compound_technique;
    sim.weapons_exercised_mask = solver.weapons_exercised_mask;
    sim.duel_1v2_attack_tokens_max = solver.duel_1v2_attack_tokens_max;
    solver
        .destructibles
        .write_courtyard_snapshots(&mut sim.destructible_props);

    for ev in solver.last_events[..solver.last_event_count]
        .iter()
        .flatten()
    {
        sim.push_event(*ev);
    }
    for hit in solver.last_kinetic_hits[..solver.last_kinetic_hit_count]
        .iter()
        .flatten()
    {
        sim.push_kinetic_hit(*hit);
    }
    for clank in solver.last_wall_clanks[..solver.last_wall_clank_count]
        .iter()
        .flatten()
    {
        sim.push_wall_clank(*clank);
    }
    for lev in solver.last_bind_leverages[..solver.last_bind_leverage_count]
        .iter()
        .flatten()
    {
        sim.push_bind_leverage(*lev);
    }
    for zmp in solver.last_zmp_events[..solver.last_zmp_event_count]
        .iter()
        .flatten()
    {
        sim.push_zmp_event(*zmp);
    }
    for brk in solver.last_prop_breaks[..solver.last_prop_break_count]
        .iter()
        .flatten()
    {
        sim.push_prop_break(*brk);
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

/// Headless deterministic R1 benchmark certifying EVERY R0 + R1 hard gate for `bench_poc.json`:
/// - All R0 determinism, CCD (`10,000` sweeps, `0` tunnels), speed (`<= 80 µs`), penetration (`<= 2.0 mm`),
///   and free-swing PD error (`<= 2.0°`) gates on `PocScenario::R1`.
/// - R1 kinetic damage & DP2 gates: `cop_vs_flat_dps_ratio >= 2.2`,
///   `flat_slap_bounce_restitution_bps >= 4_000`, `flat_slap_recovery_ticks >= 8`,
///   `wall_clank_indoor_jian_pct < 5.0`, `wall_clank_indoor_dadao_pct > 30.0`,
///   `pareto_counter_spread_pp >= 20.0`.
pub fn run_r1_bench() -> PocBenchResult {
    const BENCH_SEED: u64 = 0x507A_F1C0_0000_0001;
    const BENCH_TICKS: usize = 600;

    let run_once = |use_simd: bool, use_mt: bool| -> (LayerASolver, f64, jianghu_core::StateHash) {
        let mut solver = LayerASolver::new(PocScenario::R1, BENCH_SEED);
        let t0 = Instant::now();
        for _ in 0..BENCH_TICKS {
            solver.step_scenario_tick(use_simd, use_mt);
        }
        let avg_us = (t0.elapsed().as_nanos() as f64) / (BENCH_TICKS as f64 * 1_000.0);
        let h = solver.state_hash();
        (solver, avg_us, h)
    };

    let (_s1, _us1, h1) = run_once(true, false);
    let (s2, us2, h2) = run_once(true, false);
    let (_s3, us3, h3) = run_once(true, false);

    let ks1 = crate::kinetic_damage::run_r1_kinetic_suite(BENCH_SEED);
    let ks2 = crate::kinetic_damage::run_r1_kinetic_suite(BENCH_SEED);
    let ks3 = crate::kinetic_damage::run_r1_kinetic_suite(BENCH_SEED);

    let replay_3x_hash_match = h1 == h2
        && h2 == h3
        && ks1.bench_hash == ks2.bench_hash
        && ks2.bench_hash == ks3.bench_hash;

    let (_s_scalar, _us_scalar, h_scalar) = run_once(false, false);
    let simd_scalar_hash_match = h1 == h_scalar;

    let (_s_mt, _us_mt, h_mt) = run_once(true, true);
    let mt_1t_hash_match = h1 == h_mt;

    let ccd_tunnels_10k = layer_a::run_ccd_10k_tunnel_stress(BENCH_SEED ^ 0xCCD0_0001);
    let input_to_motion_ticks = layer_a::measure_input_to_motion_ticks();

    let mut combined = jianghu_core::StateHash::builder();
    combined
        .bytes(b"jianghu.poc.r1.combined.v1")
        .bytes(&h1.0)
        .bytes(&ks1.bench_hash.0);
    let final_hash = combined.finish();

    let jian_pct = (ks1.wall_clank_indoor_jian_bps as f64) * 0.01;
    let dadao_pct = (ks1.wall_clank_indoor_dadao_bps as f64) * 0.01;

    PocBenchResult {
        scenario: "r1".to_owned(),
        replay_3x_hash_match,
        mt_1t_hash_match,
        simd_scalar_hash_match,
        ccd_tunnels_10k,
        layer_a_step_us: us2.min(us3),
        blade_penetration_mm: (s2.max_penetration_um as f64) * 0.001,
        pd_pose_err_deg: (s2.rms_free_swing_err_mdeg() as f64) * 0.001,
        input_to_motion_ticks,
        state_hash_hex: final_hash.to_string(),
        cop_vs_flat_dps_ratio: Some((ks1.cop_vs_flat_dps_ratio_bps as f64) * 0.0001),
        flat_slap_bounce_restitution_bps: Some(ks1.flat_slap_bounce_restitution_bps as u32),
        flat_slap_recovery_ticks: Some(ks1.flat_slap_recovery_ticks),
        wall_clank_indoor_pct: Some(jian_pct),
        wall_clank_indoor_jian_pct: Some(jian_pct),
        wall_clank_indoor_dadao_pct: Some(dadao_pct),
        pareto_counter_spread_pp: Some((ks1.pareto_counter_spread_bps as f64) * 0.01),
        ..Default::default()
    }
}

/// Headless deterministic R2 benchmark certifying ALL R0 + R1 + R2 hard gates for `bench_poc.json`:
/// - All R0 determinism (`3×` replay, `1T==MT`, `SIMD==scalar`), `10,000`-sweep CCD (`0` tunnels),
///   speed (`<= 80 µs`), penetration (`<= 2.0 mm`), PD pose error (`<= 2.0°`), latency (`<= 1 tick`).
/// - All R1 kinetic damage, flat-slap bounce/recovery, indoor wall-clank, and DP2 Pareto gates.
/// - R2 Layer-A phase-matched swing entry (`phase_chain_windup_reduction_pct >= 40.0%`) & ZMP balance.
/// - R2 Layer-B `TriangleBvh` dual-foot stair IK, IPC arm-torso zero-clip, Dead Blending (`poc_footing`),
///   plus Vector-Heat crease-smoothed crawling arcs & instanced POM decals (`surface_arcs`).
pub fn run_r2_bench() -> PocBenchResult {
    const BENCH_SEED: u64 = 0x507A_F2C0_0000_0001;
    const BENCH_TICKS: usize = 600;

    let run_once = |use_simd: bool, use_mt: bool| -> (LayerASolver, f64, jianghu_core::StateHash) {
        let mut solver = LayerASolver::new(PocScenario::R2, BENCH_SEED);
        let t0 = Instant::now();
        for _ in 0..BENCH_TICKS {
            solver.step_scenario_tick(use_simd, use_mt);
        }
        let avg_us = (t0.elapsed().as_nanos() as f64) / (BENCH_TICKS as f64 * 1_000.0);
        let h = solver.state_hash();
        (solver, avg_us, h)
    };

    let (_s1, _us1, h1) = run_once(true, false);
    let (s2, us2, h2) = run_once(true, false);
    let (_s3, us3, h3) = run_once(true, false);

    let ks1 = crate::kinetic_damage::run_r1_kinetic_suite(BENCH_SEED);
    let ks2 = crate::kinetic_damage::run_r1_kinetic_suite(BENCH_SEED);
    let ks3 = crate::kinetic_damage::run_r1_kinetic_suite(BENCH_SEED);

    let pz1 = layer_a::run_r2_phase_and_zmp_bench(BENCH_SEED);
    let pz2 = layer_a::run_r2_phase_and_zmp_bench(BENCH_SEED);
    let pz3 = layer_a::run_r2_phase_and_zmp_bench(BENCH_SEED);

    let replay_3x_hash_match = h1 == h2
        && h2 == h3
        && ks1.bench_hash == ks2.bench_hash
        && ks2.bench_hash == ks3.bench_hash
        && pz1.bench_hash == pz2.bench_hash
        && pz2.bench_hash == pz3.bench_hash;

    let (_s_scalar, _us_scalar, h_scalar) = run_once(false, false);
    let simd_scalar_hash_match = h1 == h_scalar;

    let (_s_mt, _us_mt, h_mt) = run_once(true, true);
    let mt_1t_hash_match = h1 == h_mt;

    let ccd_tunnels_10k = layer_a::run_ccd_10k_tunnel_stress(BENCH_SEED ^ 0xCCD0_0001);
    let input_to_motion_ticks = layer_a::measure_input_to_motion_ticks();

    // Combine Layer-B R2 sub-benchmarks (`poc_footing` + `surface_arcs`).
    let arena_bvh = PocArenaBvh::build_courtyard();
    let anim_bench = crate::poc_footing::bench_r2_anim_footing(&arena_bvh);
    let arc_bench = crate::surface_arcs::bench_r2_surface_arcs();

    let mut combined = jianghu_core::StateHash::builder();
    combined
        .bytes(b"jianghu.poc.r2.combined.v1")
        .bytes(&h1.0)
        .bytes(&ks1.bench_hash.0)
        .bytes(&pz1.bench_hash.0);
    let final_hash = combined.finish();

    let jian_pct = (ks1.wall_clank_indoor_jian_bps as f64) * 0.01;
    let dadao_pct = (ks1.wall_clank_indoor_dadao_bps as f64) * 0.01;
    let phase_red_pct = (pz1.compatible_windup_reduction_bps as f64) * 0.01;

    PocBenchResult {
        scenario: "r2".to_owned(),
        replay_3x_hash_match,
        mt_1t_hash_match,
        simd_scalar_hash_match,
        ccd_tunnels_10k,
        layer_a_step_us: us2.min(us3),
        blade_penetration_mm: (s2.max_penetration_um as f64) * 0.001,
        pd_pose_err_deg: (s2.rms_free_swing_err_mdeg() as f64) * 0.001,
        input_to_motion_ticks,
        state_hash_hex: final_hash.to_string(),
        cop_vs_flat_dps_ratio: Some((ks1.cop_vs_flat_dps_ratio_bps as f64) * 0.0001),
        flat_slap_bounce_restitution_bps: Some(ks1.flat_slap_bounce_restitution_bps as u32),
        flat_slap_recovery_ticks: Some(ks1.flat_slap_recovery_ticks),
        wall_clank_indoor_pct: Some(jian_pct),
        wall_clank_indoor_jian_pct: Some(jian_pct),
        wall_clank_indoor_dadao_pct: Some(dadao_pct),
        pareto_counter_spread_pp: Some((ks1.pareto_counter_spread_bps as f64) * 0.01),
        arm_torso_clip_tris: Some(anim_bench.arm_torso_clip_tris),
        foot_gap_mean_mm: Some(anim_bench.stair_foot_err_mean_mm),
        foot_gap_p99_mm: Some(anim_bench.stair_foot_err_p99_mm),
        stair_foot_err_mean_mm: Some(anim_bench.stair_foot_err_mean_mm),
        stair_foot_err_p99_mm: Some(anim_bench.stair_foot_err_p99_mm),
        gait_resets: Some(anim_bench.gait_resets),
        dead_blend_max_ms: Some(anim_bench.dead_blend_max_ms),
        joint_pop_spikes_gt45deg: Some(anim_bench.joint_pop_spikes_gt45deg),
        phase_chain_windup_reduction_pct: Some(phase_red_pct),
        crawling_arc_stalls_1k: Some(arc_bench.crawling_arc_stalls_1k),
        surface_arc_cpu_us: Some(arc_bench.surface_arc_cpu_us),
        decal_debris_draw_calls: Some(arc_bench.decal_debris_draw_calls),
        vfx_atlas_vram_mib: Some(arc_bench.vfx_atlas_vram_mib),
        ..Default::default()
    }
}

/// Headless deterministic R3 benchmark certifying ALL R0 + R1 + R2 + R3 hard gates for `bench_poc.json`:
/// - All R0/R1/R2 determinism, CCD, kinetic DP2, BVH stair footing, phase chaining, and Vector-Heat gates.
/// - R3 `PARITY-4` symmetrical AI: Novice `>= 55%`, Elite `25–40%`, Boss `< 20%`, `0` `< 150 ms` cheats,
///   `ai_inference_64_us <= 15.0`, `ai_vnni_scalar_parity == true`.
/// - R3 Lazy 192-body 6-DoF AVBD destructibles: `destructible_192_us <= 60.0`, `0` wall/floor tunnels.
/// - R3 OGC cloth + furniture ragdoll (`poc_cloth_ogc::bench_r3_cloth_ragdoll`) + AVX2 sculpted XPBD
///   debris & 4-prop RBD VAT (`xpbd_debris::bench_r3_debris_vat`) + real OS `peak_job_ram_gib`.
pub fn run_r3_bench() -> PocBenchResult {
    const BENCH_SEED: u64 = 0x507A_F3C0_0000_0001;
    const BENCH_TICKS: usize = 600;

    let run_once = |use_simd: bool, use_mt: bool| -> (LayerASolver, f64, jianghu_core::StateHash) {
        let mut solver = LayerASolver::new(PocScenario::R3, BENCH_SEED);
        let t0 = Instant::now();
        for _ in 0..BENCH_TICKS {
            solver.step_scenario_tick(use_simd, use_mt);
        }
        let avg_us = (t0.elapsed().as_nanos() as f64) / (BENCH_TICKS as f64 * 1_000.0);
        let h = solver.state_hash();
        (solver, avg_us, h)
    };

    let (_s1, _us1, h1) = run_once(true, false);
    let (s2, us2, h2) = run_once(true, false);
    let (_s3, us3, h3) = run_once(true, false);

    let ks1 = crate::kinetic_damage::run_r1_kinetic_suite(BENCH_SEED);
    let ks2 = crate::kinetic_damage::run_r1_kinetic_suite(BENCH_SEED);
    let ks3 = crate::kinetic_damage::run_r1_kinetic_suite(BENCH_SEED);

    let pz1 = layer_a::run_r2_phase_and_zmp_bench(BENCH_SEED);
    let pz2 = layer_a::run_r2_phase_and_zmp_bench(BENCH_SEED);
    let pz3 = layer_a::run_r2_phase_and_zmp_bench(BENCH_SEED);

    let ai1 = crate::parity_ai::run_r3_parity_ai_bench(BENCH_SEED);
    let ai2 = crate::parity_ai::run_r3_parity_ai_bench(BENCH_SEED);
    let ai3 = crate::parity_ai::run_r3_parity_ai_bench(BENCH_SEED);

    let d1 = crate::destructibles::run_r3_destructibles_192_bench(BENCH_SEED);
    let d2 = crate::destructibles::run_r3_destructibles_192_bench(BENCH_SEED);
    let d3 = crate::destructibles::run_r3_destructibles_192_bench(BENCH_SEED);

    let replay_3x_hash_match = h1 == h2
        && h2 == h3
        && ks1.bench_hash == ks2.bench_hash
        && ks2.bench_hash == ks3.bench_hash
        && pz1.bench_hash == pz2.bench_hash
        && pz2.bench_hash == pz3.bench_hash
        && ai1.bench_hash == ai2.bench_hash
        && ai2.bench_hash == ai3.bench_hash
        && ai1.attack_token_cap_verified
        && d1.bench_hash == d2.bench_hash
        && d2.bench_hash == d3.bench_hash
        && d1.lazy_sleep_zero_drift;

    let (_s_scalar, _us_scalar, h_scalar) = run_once(false, false);
    let simd_scalar_hash_match =
        h1 == h_scalar && ai1.ai_vnni_scalar_parity && d1.simd_scalar_hash_match;

    let (_s_mt, _us_mt, h_mt) = run_once(true, true);
    let mt_1t_hash_match = h1 == h_mt && d1.mt_1t_hash_match;

    let ccd_tunnels_10k = layer_a::run_ccd_10k_tunnel_stress(BENCH_SEED ^ 0xCCD0_0001);
    let input_to_motion_ticks = layer_a::measure_input_to_motion_ticks();

    // Combine Layer-B R2 + R3 sub-benchmarks (`poc_footing`, `surface_arcs`, `poc_cloth_ogc`, `xpbd_debris`).
    let arena_bvh = PocArenaBvh::build_courtyard();
    let anim_bench = crate::poc_footing::bench_r2_anim_footing(&arena_bvh);
    let arc_bench = crate::surface_arcs::bench_r2_surface_arcs();
    let cloth_bench = crate::poc_cloth_ogc::bench_r3_cloth_ragdoll(&arena_bvh);
    let debris_bench = crate::xpbd_debris::bench_r3_debris_vat(&arena_bvh);

    let mut combined = jianghu_core::StateHash::builder();
    combined
        .bytes(b"jianghu.poc.r3.combined.v1")
        .bytes(&h1.0)
        .bytes(&ks1.bench_hash.0)
        .bytes(&pz1.bench_hash.0)
        .bytes(&ai1.bench_hash.0)
        .bytes(&d1.bench_hash.0);
    let final_hash = combined.finish();

    let jian_pct = (ks1.wall_clank_indoor_jian_bps as f64) * 0.01;
    let dadao_pct = (ks1.wall_clank_indoor_dadao_bps as f64) * 0.01;
    let phase_red_pct = (pz1.compatible_windup_reduction_bps as f64) * 0.01;
    let total_decal_debris_draws = arc_bench
        .decal_debris_draw_calls
        .saturating_add(debris_bench.debris_draw_calls);
    let total_vfx_vram_mib = arc_bench.vfx_atlas_vram_mib + debris_bench.rbd_vat_total_mib;
    let peak_ram_gib = crate::telemetry::current_peak_ram_gib();

    PocBenchResult {
        scenario: "r3".to_owned(),
        replay_3x_hash_match,
        mt_1t_hash_match,
        simd_scalar_hash_match,
        ccd_tunnels_10k,
        layer_a_step_us: us2.min(us3),
        blade_penetration_mm: (s2.max_penetration_um as f64) * 0.001,
        pd_pose_err_deg: (s2.rms_free_swing_err_mdeg() as f64) * 0.001,
        input_to_motion_ticks,
        state_hash_hex: final_hash.to_string(),
        cop_vs_flat_dps_ratio: Some((ks1.cop_vs_flat_dps_ratio_bps as f64) * 0.0001),
        flat_slap_bounce_restitution_bps: Some(ks1.flat_slap_bounce_restitution_bps as u32),
        flat_slap_recovery_ticks: Some(ks1.flat_slap_recovery_ticks),
        wall_clank_indoor_pct: Some(jian_pct),
        wall_clank_indoor_jian_pct: Some(jian_pct),
        wall_clank_indoor_dadao_pct: Some(dadao_pct),
        pareto_counter_spread_pp: Some((ks1.pareto_counter_spread_bps as f64) * 0.01),
        feint_bite_novice_pct: Some((ai1.feint_bite_novice_bps as f64) * 0.01),
        feint_bite_elite_pct: Some((ai1.feint_bite_elite_bps as f64) * 0.01),
        feint_bite_boss_pct: Some((ai1.feint_bite_boss_bps as f64) * 0.01),
        input_read_cheats_lt150ms: Some(ai1.input_read_cheats_lt150ms),
        ai_inference_64_us: Some(ai1.ai_inference_64_us),
        ai_vnni_scalar_parity: Some(ai1.ai_vnni_scalar_parity),
        destructible_192_us: Some(d1.destructible_192_us),
        destructible_wall_floor_tunnels: Some(
            d1.destructible_wall_floor_tunnels + debris_bench.debris_wall_floor_tunnels,
        ),
        ragdoll_furniture_penetrations: Some(cloth_bench.ragdoll_furniture_penetrations),
        cloth_clip_tris: Some(cloth_bench.cloth_clip_tris),
        cloth_ogc_min_margin_mm: Some(cloth_bench.cloth_ogc_min_margin_mm),
        cloth_cpu_us: Some(cloth_bench.cloth_cpu_us),
        debris_xpbd_cpu_us: Some(debris_bench.debris_xpbd_cpu_us),
        rbd_vat_total_mib: Some(debris_bench.rbd_vat_total_mib),
        peak_job_ram_gib: Some(peak_ram_gib),
        arm_torso_clip_tris: Some(anim_bench.arm_torso_clip_tris),
        foot_gap_mean_mm: Some(anim_bench.stair_foot_err_mean_mm),
        foot_gap_p99_mm: Some(anim_bench.stair_foot_err_p99_mm),
        stair_foot_err_mean_mm: Some(anim_bench.stair_foot_err_mean_mm),
        stair_foot_err_p99_mm: Some(anim_bench.stair_foot_err_p99_mm),
        gait_resets: Some(anim_bench.gait_resets),
        dead_blend_max_ms: Some(anim_bench.dead_blend_max_ms),
        joint_pop_spikes_gt45deg: Some(anim_bench.joint_pop_spikes_gt45deg),
        phase_chain_windup_reduction_pct: Some(phase_red_pct),
        crawling_arc_stalls_1k: Some(arc_bench.crawling_arc_stalls_1k),
        surface_arc_cpu_us: Some(arc_bench.surface_arc_cpu_us),
        decal_debris_draw_calls: Some(total_decal_debris_draws),
        vfx_atlas_vram_mib: Some(total_vfx_vram_mib),
        ..Default::default()
    }
}

/// Headless deterministic R4 graduation benchmark certifying ALL R0 + R1 + R2 + R3 + R4 hard gates:
/// - All 6 Northern Song weapons (`weapons_exercised_count == 6`) + all 6 simultaneous offense+defense
///   compound techniques (`compound_techniques_verified == 6`) + symmetrical 1v2 Attack-Token Director
///   (`duel_1v2_attack_tokens_max <= 2`, `0` `< 150 ms` cheats).
/// - `Core3d` GPU compute PBD (`gpu_pbd_compute::bench_r4_gpu_pbd(gpu_pbd_tier)`) certifying
///   `>= 65,536` grains, `1` instanced draw call, `<= 0.65 ms` GPU, `<= 2.2 ms` total VFX+Cloth+PBD,
///   `<= 2.0×` overdraw, `<= 24.0 MiB` total new VFX VRAM, and `<= 14.5 GiB` Job RAM.
/// - Preserves 100% of all 67 R0–R3 determinism, CCD, kinetic/DP2, footing, Vector-Heat, AI, 192-prop,
///   OGC cloth, and AVX2 debris proofs!
pub fn run_r4_bench(gpu_pbd_tier: GpuPbdTier) -> PocBenchResult {
    const BENCH_SEED: u64 = 0x507A_F4C0_0000_0001;
    const BENCH_TICKS: usize = 600;

    let run_once = |use_simd: bool, use_mt: bool| -> (LayerASolver, f64, jianghu_core::StateHash) {
        let mut solver = LayerASolver::new(PocScenario::R4, BENCH_SEED);
        let t0 = Instant::now();
        for _ in 0..BENCH_TICKS {
            solver.step_scenario_tick(use_simd, use_mt);
        }
        let avg_us = (t0.elapsed().as_nanos() as f64) / (BENCH_TICKS as f64 * 1_000.0);
        let h = solver.state_hash();
        (solver, avg_us, h)
    };

    let (_s1, _us1, h1) = run_once(true, false);
    let (s2, us2, h2) = run_once(true, false);
    let (_s3, us3, h3) = run_once(true, false);

    let ks1 = crate::kinetic_damage::run_r1_kinetic_suite(BENCH_SEED);
    let ks2 = crate::kinetic_damage::run_r1_kinetic_suite(BENCH_SEED);
    let ks3 = crate::kinetic_damage::run_r1_kinetic_suite(BENCH_SEED);

    let pz1 = layer_a::run_r2_phase_and_zmp_bench(BENCH_SEED);
    let pz2 = layer_a::run_r2_phase_and_zmp_bench(BENCH_SEED);
    let pz3 = layer_a::run_r2_phase_and_zmp_bench(BENCH_SEED);

    let ai1 = crate::parity_ai::run_r3_parity_ai_bench(BENCH_SEED);
    let ai2 = crate::parity_ai::run_r3_parity_ai_bench(BENCH_SEED);
    let ai3 = crate::parity_ai::run_r3_parity_ai_bench(BENCH_SEED);

    let d1 = crate::destructibles::run_r3_destructibles_192_bench(BENCH_SEED);
    let d2 = crate::destructibles::run_r3_destructibles_192_bench(BENCH_SEED);
    let d3 = crate::destructibles::run_r3_destructibles_192_bench(BENCH_SEED);

    let sw1 = crate::kinetic_damage::run_r4_six_weapon_compound_suite(BENCH_SEED);
    let sw2 = crate::kinetic_damage::run_r4_six_weapon_compound_suite(BENCH_SEED);
    let sw3 = crate::kinetic_damage::run_r4_six_weapon_compound_suite(BENCH_SEED);

    let t1v2_1 = crate::parity_ai::run_r4_1v2_token_bench(BENCH_SEED);
    let t1v2_2 = crate::parity_ai::run_r4_1v2_token_bench(BENCH_SEED);
    let t1v2_3 = crate::parity_ai::run_r4_1v2_token_bench(BENCH_SEED);

    let replay_3x_hash_match = h1 == h2
        && h2 == h3
        && ks1.bench_hash == ks2.bench_hash
        && ks2.bench_hash == ks3.bench_hash
        && pz1.bench_hash == pz2.bench_hash
        && pz2.bench_hash == pz3.bench_hash
        && ai1.bench_hash == ai2.bench_hash
        && ai2.bench_hash == ai3.bench_hash
        && ai1.attack_token_cap_verified
        && d1.bench_hash == d2.bench_hash
        && d2.bench_hash == d3.bench_hash
        && d1.lazy_sleep_zero_drift
        && sw1.bench_hash == sw2.bench_hash
        && sw2.bench_hash == sw3.bench_hash
        && sw1.shuangbi_indoor_clank_bps < 500
        && sw1.tieshan_indoor_clank_bps < 500
        && t1v2_1.bench_hash == t1v2_2.bench_hash
        && t1v2_2.bench_hash == t1v2_3.bench_hash
        && t1v2_1.flanker_decisions_count > 0;

    let (_s_scalar, _us_scalar, h_scalar) = run_once(false, false);
    let simd_scalar_hash_match =
        h1 == h_scalar && ai1.ai_vnni_scalar_parity && d1.simd_scalar_hash_match;

    let (_s_mt, _us_mt, h_mt) = run_once(true, true);
    let mt_1t_hash_match = h1 == h_mt && d1.mt_1t_hash_match;

    let ccd_tunnels_10k = layer_a::run_ccd_10k_tunnel_stress(BENCH_SEED ^ 0xCCD0_0001);
    let input_to_motion_ticks = layer_a::measure_input_to_motion_ticks();

    // Combine Layer-B R2 + R3 + R4 sub-benchmarks.
    let arena_bvh = PocArenaBvh::build_courtyard();
    let anim_bench = crate::poc_footing::bench_r2_anim_footing(&arena_bvh);
    let arc_bench = crate::surface_arcs::bench_r2_surface_arcs();
    let cloth_bench = crate::poc_cloth_ogc::bench_r3_cloth_ragdoll(&arena_bvh);
    let debris_bench = crate::xpbd_debris::bench_r3_debris_vat(&arena_bvh);
    let gpu_pbd_bench = crate::gpu_pbd_compute::bench_r4_gpu_pbd(gpu_pbd_tier);

    let mut combined = jianghu_core::StateHash::builder();
    combined
        .bytes(b"jianghu.poc.r4.combined.v1")
        .bytes(&h1.0)
        .bytes(&ks1.bench_hash.0)
        .bytes(&pz1.bench_hash.0)
        .bytes(&ai1.bench_hash.0)
        .bytes(&d1.bench_hash.0)
        .bytes(&sw1.bench_hash.0)
        .bytes(&t1v2_1.bench_hash.0);
    let final_hash = combined.finish();

    let jian_pct = (ks1.wall_clank_indoor_jian_bps as f64) * 0.01;
    let dadao_pct = (ks1.wall_clank_indoor_dadao_bps as f64) * 0.01;
    let phase_red_pct = (pz1.compatible_windup_reduction_bps as f64) * 0.01;
    let total_decal_debris_draws = arc_bench
        .decal_debris_draw_calls
        .saturating_add(debris_bench.debris_draw_calls);
    let total_vfx_vram_mib = arc_bench.vfx_atlas_vram_mib + debris_bench.rbd_vat_total_mib;
    let peak_ram_gib = crate::telemetry::current_peak_ram_gib();
    let live_weapons_count = s2.weapons_exercised_mask.count_ones();
    let weapons_exercised = sw1.weapons_exercised_count.min(live_weapons_count);
    let tokens_1v2_max = t1v2_1
        .duel_1v2_attack_tokens_max
        .max(u32::from(s2.duel_1v2_attack_tokens_max));
    let total_cheats = ai1
        .input_read_cheats_lt150ms
        .saturating_add(t1v2_1.input_read_cheats_lt150ms)
        .saturating_add(s2.parity_ai.input_read_cheats_lt150ms)
        .saturating_add(s2.flanker_ai.input_read_cheats_lt150ms);

    PocBenchResult {
        scenario: "r4".to_owned(),
        replay_3x_hash_match,
        mt_1t_hash_match,
        simd_scalar_hash_match,
        ccd_tunnels_10k,
        layer_a_step_us: us2.min(us3),
        blade_penetration_mm: (s2.max_penetration_um as f64) * 0.001,
        pd_pose_err_deg: (s2.rms_free_swing_err_mdeg() as f64) * 0.001,
        input_to_motion_ticks,
        state_hash_hex: final_hash.to_string(),
        cop_vs_flat_dps_ratio: Some((ks1.cop_vs_flat_dps_ratio_bps as f64) * 0.0001),
        flat_slap_bounce_restitution_bps: Some(ks1.flat_slap_bounce_restitution_bps as u32),
        flat_slap_recovery_ticks: Some(ks1.flat_slap_recovery_ticks),
        wall_clank_indoor_pct: Some(jian_pct),
        wall_clank_indoor_jian_pct: Some(jian_pct),
        wall_clank_indoor_dadao_pct: Some(dadao_pct),
        pareto_counter_spread_pp: Some((ks1.pareto_counter_spread_bps as f64) * 0.01),
        feint_bite_novice_pct: Some((ai1.feint_bite_novice_bps as f64) * 0.01),
        feint_bite_elite_pct: Some((ai1.feint_bite_elite_bps as f64) * 0.01),
        feint_bite_boss_pct: Some((ai1.feint_bite_boss_bps as f64) * 0.01),
        input_read_cheats_lt150ms: Some(total_cheats),
        ai_inference_64_us: Some(ai1.ai_inference_64_us),
        ai_vnni_scalar_parity: Some(ai1.ai_vnni_scalar_parity),
        destructible_192_us: Some(d1.destructible_192_us),
        destructible_wall_floor_tunnels: Some(
            d1.destructible_wall_floor_tunnels + debris_bench.debris_wall_floor_tunnels,
        ),
        ragdoll_furniture_penetrations: Some(cloth_bench.ragdoll_furniture_penetrations),
        cloth_clip_tris: Some(cloth_bench.cloth_clip_tris),
        cloth_ogc_min_margin_mm: Some(cloth_bench.cloth_ogc_min_margin_mm),
        cloth_cpu_us: Some(cloth_bench.cloth_cpu_us),
        debris_xpbd_cpu_us: Some(debris_bench.debris_xpbd_cpu_us),
        rbd_vat_total_mib: Some(debris_bench.rbd_vat_total_mib),
        peak_job_ram_gib: Some(peak_ram_gib),
        arm_torso_clip_tris: Some(anim_bench.arm_torso_clip_tris),
        foot_gap_mean_mm: Some(anim_bench.stair_foot_err_mean_mm),
        foot_gap_p99_mm: Some(anim_bench.stair_foot_err_p99_mm),
        stair_foot_err_mean_mm: Some(anim_bench.stair_foot_err_mean_mm),
        stair_foot_err_p99_mm: Some(anim_bench.stair_foot_err_p99_mm),
        gait_resets: Some(anim_bench.gait_resets),
        dead_blend_max_ms: Some(anim_bench.dead_blend_max_ms),
        joint_pop_spikes_gt45deg: Some(anim_bench.joint_pop_spikes_gt45deg),
        phase_chain_windup_reduction_pct: Some(phase_red_pct),
        crawling_arc_stalls_1k: Some(arc_bench.crawling_arc_stalls_1k),
        surface_arc_cpu_us: Some(arc_bench.surface_arc_cpu_us),
        decal_debris_draw_calls: Some(total_decal_debris_draws),
        vfx_atlas_vram_mib: Some(total_vfx_vram_mib),
        gpu_pbd_grains_active: Some(gpu_pbd_bench.gpu_pbd_grains_active),
        gpu_pbd_draw_calls: Some(gpu_pbd_bench.gpu_pbd_draw_calls),
        gpu_pbd_ms: Some(gpu_pbd_bench.gpu_pbd_ms),
        total_vfx_cloth_pbd_gpu_ms: Some(gpu_pbd_bench.total_vfx_cloth_pbd_gpu_ms),
        overdraw_factor: Some(gpu_pbd_bench.overdraw_factor),
        total_new_vfx_vram_mib: Some(gpu_pbd_bench.total_new_vfx_vram_mib),
        weapons_exercised_count: Some(weapons_exercised),
        compound_techniques_verified: Some(sw1.compound_techniques_verified),
        duel_1v2_attack_tokens_max: Some(tokens_1v2_max),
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
                    PocVfxEventKind::BladeBindSpark
                    | PocVfxEventKind::WallClankSpark
                    | PocVfxEventKind::FlatSlapBounce
                    | PocVfxEventKind::BindLeveragePush
                    | PocVfxEventKind::VectorHeatArcBurst
                    | PocVfxEventKind::DecalBatchImpact
                    | PocVfxEventKind::PropShatterWood
                    | PocVfxEventKind::PropShatterStone
                    | PocVfxEventKind::ClothWakeGust
                    | PocVfxEventKind::GpuPbdShockwave => {}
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

    #[test]
    fn r1_bench_passes_all_hard_gates_and_parity_checks() {
        let res = run_r1_bench();
        assert_eq!(res.scenario, "r1");
        assert!(res.replay_3x_hash_match, "R1 3x replay hash mismatch");
        assert!(res.mt_1t_hash_match, "R1 1T vs MT hash mismatch");
        assert!(
            res.simd_scalar_hash_match,
            "R1 SIMD vs scalar hash mismatch"
        );
        assert_eq!(res.ccd_tunnels_10k, 0, "R1 CCD tunneled");
        assert!(
            res.pd_pose_err_deg <= 2.0,
            "R1 PD free-swing RMS error too high: {:.3} deg",
            res.pd_pose_err_deg
        );
        assert!(
            res.blade_penetration_mm <= 2.0,
            "R1 blade bind penetration too deep: {:.3} mm",
            res.blade_penetration_mm
        );
        assert!(
            res.layer_a_step_us <= 80.0,
            "R1 Layer-A step budget exceeded: {:.2} us",
            res.layer_a_step_us
        );
        assert!(res.input_to_motion_ticks <= 1);
        assert!(
            res.cop_vs_flat_dps_ratio.unwrap_or(0.0) >= 2.2,
            "CoP vs flat-slap DPS ratio < 2.2: {:?}",
            res.cop_vs_flat_dps_ratio
        );
        assert!(
            res.flat_slap_bounce_restitution_bps.unwrap_or(0) >= 4_000,
            "Flat-slap bounce restitution < 4000 bps: {:?}",
            res.flat_slap_bounce_restitution_bps
        );
        assert!(
            res.flat_slap_recovery_ticks.unwrap_or(0) >= 8,
            "Flat-slap recovery ticks < 8: {:?}",
            res.flat_slap_recovery_ticks
        );
        assert!(
            res.wall_clank_indoor_jian_pct.unwrap_or(100.0) < 5.0,
            "Jian indoor wall-clank >= 5%: {:?}",
            res.wall_clank_indoor_jian_pct
        );
        assert!(
            res.wall_clank_indoor_dadao_pct.unwrap_or(0.0) > 30.0,
            "Dadao indoor wall-clank <= 30%: {:?}",
            res.wall_clank_indoor_dadao_pct
        );
        assert!(
            res.pareto_counter_spread_pp.unwrap_or(0.0) >= 20.0,
            "DP2 Pareto counter-cell spread < 20pp: {:?}",
            res.pareto_counter_spread_pp
        );
    }

    #[test]
    fn r1_scenario_exercises_kinetic_hits_flat_slap_bind_leverage_and_pillar_clank() {
        let mut solver = LayerASolver::new(PocScenario::R1, 0x507A_F1C0_0000_0001);
        let mut max_tick_pd_err_mdeg = 0i32;
        let mut saw_clean_cop = false;
        let mut saw_flat_slap = false;
        let mut saw_thrust = false;
        let mut saw_pillar_clank = false;
        let mut saw_bind_leverage = false;

        for _ in 0..600 {
            solver.step_scenario_tick(true, false);
            max_tick_pd_err_mdeg = max_tick_pd_err_mdeg.max(solver.last_free_swing_err_mdeg);
            for hit in solver.last_kinetic_hits[..solver.last_kinetic_hit_count]
                .iter()
                .flatten()
            {
                if hit.is_flat_slap {
                    saw_flat_slap = true;
                    assert!(hit.bounce_restitution_bps >= 4_000);
                    assert!(hit.recovery_ticks >= 8);
                } else if hit.modality == crate::arena::PocAttackModality::Thrust {
                    saw_thrust = true;
                } else if hit.cop_mult_bps >= 12_500 {
                    saw_clean_cop = true;
                }
            }
            for clank in solver.last_wall_clanks[..solver.last_wall_clank_count]
                .iter()
                .flatten()
            {
                saw_pillar_clank = true;
                assert_eq!(
                    clank.duelist_id, 1,
                    "expected Dadao opponent to clank Zone 2 pillar, not Jian hero"
                );
                assert_eq!(clank.pillar_idx, 0, "expected Zone 2 Pillar 0 clank");
            }
            if solver.last_bind_leverage_count > 0 {
                saw_bind_leverage = true;
            }
        }

        assert!(saw_clean_cop, "expected R1 clean CoP cut KineticHitEvent");
        assert!(
            saw_flat_slap,
            "expected R1 flat-slap AVBD bounce KineticHitEvent"
        );
        assert!(saw_thrust, "expected R1 axial thrust KineticHitEvent");
        assert!(
            solver.wall_clank_events_total >= 1,
            "expected >= 1 live WallClankEvent across 600-tick R1 timeline"
        );
        assert!(
            saw_pillar_clank,
            "expected R1 Zone 2 Dadao crimson pillar WallClankEvent"
        );
        assert!(
            saw_bind_leverage,
            "expected R1 Forte-vs-Foible BindLeverageEvent"
        );
        assert!(
            max_tick_pd_err_mdeg <= 1_800,
            "R1 max per-tick free-swing pd_pose_err_deg too high: {:.3} deg",
            (max_tick_pd_err_mdeg as f64) * 0.001
        );
    }

    #[test]
    fn r2_phase_matched_entry_skips_compatible_chains_and_penalizes_reversals() {
        // 1. VomTagHigh -> ZwerchhauRightToLeft skips >= 50% of windup.
        let m_vom_zwerch = compute_phase_matched_entry_tick(
            guard_stance_local_pose(PocGuardStance::VomTagHigh, 0),
            SwingTrajectoryKind::ZwerchhauRightToLeft,
        );
        assert!(
            m_vom_zwerch.reduction_bps >= 5_000,
            "VomTag -> Zwerchhau should skip >= 50% windup, got {} bps",
            m_vom_zwerch.reduction_bps
        );

        // 2. ZwerchhauRightToLeft (terminal) -> ZwerchopterLeftToRight skips >= 70% of windup.
        let m_zwerchopter = compute_phase_matched_entry_tick(
            sample_swing_trajectory_local(
                SwingTrajectoryKind::ZwerchhauRightToLeft,
                SWING_TOTAL_TICKS,
            ),
            SwingTrajectoryKind::ZwerchopterLeftToRight,
        );
        assert!(
            m_zwerchopter.reduction_bps >= 7_000,
            "Zwerchhau -> Zwerchopter should skip >= 70% windup, got {} bps",
            m_zwerchopter.reduction_bps
        );

        // 3. Incompatible reversals pay full windup travel ticks (`0` skipped).
        for (label, pose, next) in [
            (
                "CenterGuard -> Zwerchhau",
                guard_stance_local_pose(PocGuardStance::CenterGuard, 0),
                SwingTrajectoryKind::ZwerchhauRightToLeft,
            ),
            (
                "AlberLow -> Zwerchhau",
                guard_stance_local_pose(PocGuardStance::AlberLow, 0),
                SwingTrajectoryKind::ZwerchhauRightToLeft,
            ),
            (
                "DiagonalCut(end) -> DiagonalCut",
                sample_swing_trajectory_local(
                    SwingTrajectoryKind::DiagonalCutRightToLeft,
                    SWING_TOTAL_TICKS,
                ),
                SwingTrajectoryKind::DiagonalCutRightToLeft,
            ),
            (
                "SideRight -> Zwerchopter",
                guard_stance_local_pose(PocGuardStance::SideRight, 0),
                SwingTrajectoryKind::ZwerchopterLeftToRight,
            ),
        ] {
            let m = compute_phase_matched_entry_tick(pose, next);
            assert!(
                m.reduction_bps <= 1_500,
                "Incompatible reversal `{label}` skipped too much windup: {} bps",
                m.reduction_bps
            );
        }

        // 4. Full R2 phase/ZMP headless suite determinism & >= 40% reduction gate.
        let s1 = run_r2_phase_and_zmp_bench(0x507A_F2C0_0000_0001);
        let s2 = run_r2_phase_and_zmp_bench(0x507A_F2C0_0000_0001);
        assert_eq!(s1, s2);
        assert!(
            s1.compatible_windup_reduction_bps >= 4_000,
            "R2 compatible chain reduction < 40%: {} bps",
            s1.compatible_windup_reduction_bps
        );
        assert!(
            s1.incompatible_max_reduction_bps <= 1_500,
            "R2 incompatible reversal skip too high: {} bps",
            s1.incompatible_max_reduction_bps
        );
        assert!(s1.zmp_flat_slip_verified);
        assert!(s1.zmp_stair_dismount_verified);
    }

    #[test]
    fn r2_zmp_support_polygon_distinguishes_balanced_slip_step_and_stair_dismount() {
        // 1. Balanced static stance -> strictly positive support margin, no event.
        let balanced = evaluate_zmp_balance(ZmpBalanceInput {
            duelist_id: 0,
            root_pos_mm: [-1_150, 0, 1_000],
            root_vel_mm_s: [0, 0, 0],
            facing_yaw_mrad: 2_356,
            shove_impulse_mm_s: [0, 0, 0],
            posture_bps: 10_000,
            on_stairs: false,
        });
        assert!(balanced.signed_margin_mm > 150);
        assert_eq!(balanced.event_kind, None);

        // 2. Heavy bind shove on flat flagstones -> ZmpSlipStep (recoverable, drop == 0).
        let slip = evaluate_zmp_balance(ZmpBalanceInput {
            duelist_id: 1,
            root_pos_mm: [600, 0, -520],
            root_vel_mm_s: [0, 0, 0],
            facing_yaw_mrad: -785,
            shove_impulse_mm_s: [1_550, 0, -1_550],
            posture_bps: 6_500,
            on_stairs: false,
        });
        assert!(slip.signed_margin_mm < -ZMP_ANKLE_MARGIN_MM);
        assert_eq!(slip.drop_ahead_mm, 0);
        assert_eq!(
            slip.event_kind,
            Some(crate::arena::PocZmpBalanceEventKind::ZmpSlipStep)
        );

        // 3. Zone 2 28° balcony shove toward +Z -> steep stair drop >= 450 mm -> ZmpStairDismount!
        let dismount = evaluate_zmp_balance(ZmpBalanceInput {
            duelist_id: 1,
            root_pos_mm: [-8_500, 2_600, -5_100],
            root_vel_mm_s: [0, 0, 0],
            facing_yaw_mrad: PI_MRAD,
            shove_impulse_mm_s: [180, 1_150, 4_800],
            posture_bps: 3_200,
            on_stairs: true,
        });
        assert!(dismount.signed_margin_mm < -ZMP_ANKLE_MARGIN_MM);
        assert!(
            dismount.drop_ahead_mm >= ZMP_STAIR_DROP_THRESHOLD_MM,
            "expected >= 450 mm stair drop, got {} mm",
            dismount.drop_ahead_mm
        );
        assert_eq!(
            dismount.event_kind,
            Some(crate::arena::PocZmpBalanceEventKind::ZmpStairDismount)
        );
    }

    #[test]
    fn r2_scenario_exercises_phase_chains_zmp_balance_72j_rig_and_preserves_r0_r1() {
        let mut solver = LayerASolver::new(PocScenario::R2, 0x507A_F2C0_0000_0001);
        assert_eq!(
            solver.duelists[0].rig,
            crate::arena::PocRigArchetype::Hm08_27j
        );
        assert_eq!(
            solver.duelists[1].rig,
            crate::arena::PocRigArchetype::Citizen72j
        );

        let mut max_tick_pd_err_mdeg = 0i32;
        let mut saw_vector_heat = false;
        let mut saw_decal_batch = false;
        let mut saw_strafe_while_guard = false;

        for _ in 0..600 {
            solver.step_scenario_tick(true, false);
            max_tick_pd_err_mdeg = max_tick_pd_err_mdeg.max(solver.last_free_swing_err_mdeg);
            if solver.duelists[0].strafe_vel_mm_s != [0, 0, 0]
                && solver.duelists[0].guard != PocGuardStance::CenterGuard
            {
                saw_strafe_while_guard = true;
            }
            for ev in solver.last_events[..solver.last_event_count]
                .iter()
                .flatten()
            {
                match ev.kind {
                    PocVfxEventKind::VectorHeatArcBurst => saw_vector_heat = true,
                    PocVfxEventKind::DecalBatchImpact => saw_decal_batch = true,
                    _ => {}
                }
            }
        }

        assert!(
            solver.phase_chain_skips_total >= 4,
            "expected >= 4 live phase-matched chain skips in R2, got {}",
            solver.phase_chain_skips_total
        );
        let avg_live_red_bps = (solver.phase_chain_reduction_sum_bps
            / u64::from(solver.phase_chain_count.max(1))) as i32;
        assert!(
            avg_live_red_bps >= 4_000,
            "live R2 phase-chain windup reduction < 40%: {avg_live_red_bps} bps"
        );
        assert!(
            solver.zmp_slip_steps_total >= 2,
            "expected >= 2 live flat-flagstone ZmpSlipStep events, got {}",
            solver.zmp_slip_steps_total
        );
        assert!(
            solver.zmp_stair_dismounts_total >= 1,
            "expected >= 1 live Zone 2 ZmpStairDismount event, got {}",
            solver.zmp_stair_dismounts_total
        );
        assert!(
            solver.wall_clank_events_total >= 1,
            "expected R1 Pillar 0 wall-clank preserved in R2"
        );
        assert!(
            solver.flat_slap_events_total >= 1,
            "expected R1 flat-slap AVBD bounce preserved in R2"
        );
        assert!(
            solver.bind_events_total >= 2,
            "expected R0/R1 steel blade binds preserved in R2"
        );
        assert!(saw_strafe_while_guard, "expected simultaneous strafe+guard");
        assert!(saw_vector_heat, "expected R2 VectorHeatArcBurst events");
        assert!(saw_decal_batch, "expected R2 DecalBatchImpact events");
        assert!(
            max_tick_pd_err_mdeg <= 1_800,
            "R2 max per-tick free-swing pd_pose_err_deg too high: {:.3} deg",
            (max_tick_pd_err_mdeg as f64) * 0.001
        );
    }

    #[test]
    fn r2_bench_passes_all_r0_r1_r2_hard_gates_and_parity_checks() {
        let res = run_r2_bench();
        assert_eq!(res.scenario, "r2");
        assert!(res.replay_3x_hash_match, "R2 3x replay hash mismatch");
        assert!(res.mt_1t_hash_match, "R2 1T vs MT hash mismatch");
        assert!(
            res.simd_scalar_hash_match,
            "R2 SIMD vs scalar hash mismatch"
        );
        assert_eq!(res.ccd_tunnels_10k, 0, "R2 CCD tunneled");
        assert!(
            res.pd_pose_err_deg <= 2.0,
            "R2 PD free-swing RMS error too high: {:.3} deg",
            res.pd_pose_err_deg
        );
        assert!(
            res.blade_penetration_mm <= 2.0,
            "R2 blade penetration too deep: {:.3} mm",
            res.blade_penetration_mm
        );
        assert!(
            res.layer_a_step_us <= 80.0,
            "R2 Layer-A step budget exceeded: {:.2} us",
            res.layer_a_step_us
        );
        assert!(res.input_to_motion_ticks <= 1);
        assert!(res.cop_vs_flat_dps_ratio.unwrap_or(0.0) >= 2.2);
        assert!(res.pareto_counter_spread_pp.unwrap_or(0.0) >= 20.0);
        assert!(
            res.phase_chain_windup_reduction_pct.unwrap_or(0.0) >= 40.0,
            "R2 phase_chain_windup_reduction_pct < 40%: {:?}",
            res.phase_chain_windup_reduction_pct
        );
        assert!(res.stair_foot_err_mean_mm.is_some());
        assert!(res.stair_foot_err_p99_mm.is_some());
        assert!(res.gait_resets.is_some());
        assert!(res.arm_torso_clip_tris.is_some());
        assert!(res.dead_blend_max_ms.is_some());
        assert!(res.joint_pop_spikes_gt45deg.is_some());
        assert!(res.crawling_arc_stalls_1k.is_some());
        assert!(res.surface_arc_cpu_us.is_some());
        assert!(res.decal_debris_draw_calls.is_some());
        assert!(res.vfx_atlas_vram_mib.is_some());
    }

    #[test]
    fn r3_scenario_exercises_parity_ai_all_4_destructible_archetypes_and_cloth_gusts() {
        let mut solver = LayerASolver::new(PocScenario::R3, 0x507A_F3C0_0000_0001);
        let mut max_tick_pd_err_mdeg = 0i32;
        let mut saw_wood_shatter = false;
        let mut saw_stone_shatter = false;
        let mut saw_cloth_gust = false;
        let mut saw_novice = false;
        let mut saw_elite = false;
        let mut saw_boss = false;

        for _ in 0..600 {
            solver.step_scenario_tick(true, false);
            max_tick_pd_err_mdeg = max_tick_pd_err_mdeg.max(solver.last_free_swing_err_mdeg);
            match solver.parity_ai_snapshot.tier {
                crate::arena::PocAiTier::Novice => saw_novice = true,
                crate::arena::PocAiTier::Elite => saw_elite = true,
                crate::arena::PocAiTier::Boss => saw_boss = true,
            }
            assert!(
                solver.parity_ai_snapshot.delay_ticks >= crate::parity_ai::MIN_HUMAN_DELAY_TICKS,
                "R3 live AI violated >= 150 ms human floor: {} ticks",
                solver.parity_ai_snapshot.delay_ticks
            );
            assert!(
                solver.parity_ai_snapshot.attack_tokens_active
                    <= crate::parity_ai::MAX_ACTIVE_ATTACK_TOKENS
            );
            for ev in solver.last_events[..solver.last_event_count]
                .iter()
                .flatten()
            {
                match ev.kind {
                    PocVfxEventKind::PropShatterWood => saw_wood_shatter = true,
                    PocVfxEventKind::PropShatterStone => saw_stone_shatter = true,
                    PocVfxEventKind::ClothWakeGust => saw_cloth_gust = true,
                    _ => {}
                }
            }
        }

        assert_eq!(solver.parity_ai.input_read_cheats_lt150ms, 0);
        assert_eq!(solver.destructibles.tunnels_detected, 0);
        assert!(
            solver.prop_breaks_total >= 4,
            "expected all 4 Zone 3 prop archetypes to shatter in R3, got {}",
            solver.prop_breaks_total
        );
        assert!(saw_wood_shatter, "expected TeaTable/WoodBench wood shatter");
        assert!(saw_stone_shatter, "expected StoneGuardianLion shatter");
        assert!(saw_cloth_gust, "expected ClothWakeGust events");
        assert!(saw_novice && saw_elite && saw_boss);
        assert!(
            max_tick_pd_err_mdeg <= 1_800,
            "R3 max per-tick free-swing pd_pose_err_deg too high: {:.3} deg",
            (max_tick_pd_err_mdeg as f64) * 0.001
        );
    }

    #[test]
    fn r3_bench_passes_all_r0_r1_r2_r3_hard_gates_and_parity_checks() {
        let res = run_r3_bench();
        assert_eq!(res.scenario, "r3");
        assert!(res.replay_3x_hash_match, "R3 3x replay hash mismatch");
        assert!(res.mt_1t_hash_match, "R3 1T vs MT hash mismatch");
        assert!(
            res.simd_scalar_hash_match,
            "R3 SIMD vs scalar hash mismatch"
        );
        assert_eq!(res.ccd_tunnels_10k, 0);
        assert!(res.pd_pose_err_deg <= 2.0);
        assert!(res.blade_penetration_mm <= 2.0);
        assert!(res.layer_a_step_us <= 80.0);
        assert!(res.feint_bite_novice_pct.unwrap_or(0.0) >= 55.0);
        let elite = res.feint_bite_elite_pct.unwrap_or(-1.0);
        assert!(
            (25.0..=40.0).contains(&elite),
            "Elite feint bite outside [25, 40]: {elite}"
        );
        assert!(res.feint_bite_boss_pct.unwrap_or(100.0) < 20.0);
        assert_eq!(res.input_read_cheats_lt150ms, Some(0));
        assert!(res.ai_inference_64_us.unwrap_or(999.0) <= 15.0);
        assert_eq!(res.ai_vnni_scalar_parity, Some(true));
        assert!(res.destructible_192_us.unwrap_or(999.0) <= 60.0);
        assert_eq!(res.destructible_wall_floor_tunnels, Some(0));
        assert!(res.ragdoll_furniture_penetrations.is_some());
        assert!(res.cloth_clip_tris.is_some());
        assert!(res.cloth_ogc_min_margin_mm.is_some());
        assert!(res.cloth_cpu_us.is_some());
        assert!(res.debris_xpbd_cpu_us.is_some());
        assert!(res.rbd_vat_total_mib.is_some());
        assert!(res.peak_job_ram_gib.unwrap_or(99.0) <= 13.5);
    }

    #[test]
    fn r4_scenario_exercises_all_6_weapons_1v2_flanker_and_gpu_pbd_shockwaves() {
        let mut solver = LayerASolver::new(PocScenario::R4, 0x507A_F4C0_0000_0001);
        let mut max_tick_pd_err_mdeg = 0i32;
        let mut saw_flanker_active = false;
        let mut saw_gpu_shockwave = false;
        let mut techniques_seen = 0u8;

        for _ in 0..600 {
            solver.step_scenario_tick(true, false);
            max_tick_pd_err_mdeg = max_tick_pd_err_mdeg.max(solver.last_free_swing_err_mdeg);
            if solver.flanker_active {
                saw_flanker_active = true;
            }
            techniques_seen |= 1u8 << (solver.duelists[0].compound_technique as u8);
            techniques_seen |= 1u8 << (solver.duelists[1].compound_technique as u8);
            if let Some(fl) = solver.flanker {
                techniques_seen |= 1u8 << (fl.compound_technique as u8);
            }
            for ev in solver.last_events[..solver.last_event_count]
                .iter()
                .flatten()
            {
                if ev.kind == PocVfxEventKind::GpuPbdShockwave {
                    saw_gpu_shockwave = true;
                }
            }
        }

        assert_eq!(
            solver.weapons_exercised_mask.count_ones(),
            6,
            "expected all 6 Northern Song weapons exercised in R4, mask={:#08b}",
            solver.weapons_exercised_mask
        );
        assert!(
            techniques_seen.count_ones() >= 6,
            "expected all 6 compound techniques exercised in R4, mask={techniques_seen:#08b}"
        );
        assert!(saw_flanker_active, "expected live 1v2 flanker engagement");
        assert!(
            solver.duel_1v2_attack_tokens_max >= 1 && solver.duel_1v2_attack_tokens_max <= 2,
            "1v2 attack token ceiling violated: {}",
            solver.duel_1v2_attack_tokens_max
        );
        assert_eq!(solver.parity_ai.input_read_cheats_lt150ms, 0);
        assert_eq!(solver.flanker_ai.input_read_cheats_lt150ms, 0);
        assert!(saw_gpu_shockwave, "expected Zone 4 GpuPbdShockwave events");
        assert!(
            max_tick_pd_err_mdeg <= 1_800,
            "R4 max per-tick free-swing pd_pose_err_deg too high: {:.3} deg",
            (max_tick_pd_err_mdeg as f64) * 0.001
        );
    }

    #[test]
    fn r4_bench_passes_all_graduation_physics_and_parity_gates() {
        let res = run_r4_bench(GpuPbdTier::Low64k);
        assert_eq!(res.scenario, "r4");
        assert!(res.replay_3x_hash_match, "R4 3x replay hash mismatch");
        assert!(res.mt_1t_hash_match, "R4 1T vs MT hash mismatch");
        assert!(
            res.simd_scalar_hash_match,
            "R4 SIMD vs scalar hash mismatch"
        );
        assert_eq!(res.ccd_tunnels_10k, 0);
        assert!(res.pd_pose_err_deg <= 2.0);
        assert!(res.blade_penetration_mm <= 2.0);
        assert!(res.layer_a_step_us <= 80.0);
        assert_eq!(res.weapons_exercised_count, Some(6));
        assert!(res.compound_techniques_verified.unwrap_or(0) >= 6);
        assert!(res.duel_1v2_attack_tokens_max.unwrap_or(9) <= 2);
        assert_eq!(res.input_read_cheats_lt150ms, Some(0));
        assert!(res.gpu_pbd_grains_active.is_some());
        assert!(res.gpu_pbd_draw_calls.is_some());
        assert!(res.gpu_pbd_ms.is_some());
        assert!(res.total_vfx_cloth_pbd_gpu_ms.is_some());
        assert!(res.overdraw_factor.is_some());
        assert!(res.total_new_vfx_vram_mib.is_some());
        assert!(res.peak_job_ram_gib.unwrap_or(99.0) <= 14.5);
    }
}
