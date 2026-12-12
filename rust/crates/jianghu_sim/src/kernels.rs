//! Pure numeric hot-loop kernels accelerated via x86_64 AVX2 intrinsics and inline `asm!`,
//! paired with bit-exact portable scalar integer fallbacks for cross-platform determinism.

/// Fixed-point multiplier approximating `1 / 60 s` in Q16 (`round(65536 / 60) = 1092`).
pub const DT_60HZ_Q16: i32 = 1_092;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KernelBackend {
    Avx2InlineAsm,
    ScalarFallback,
}

impl KernelBackend {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Avx2InlineAsm => "x86_64 AVX2 + inline asm",
            Self::ScalarFallback => "portable scalar i32",
        }
    }
}

#[inline]
pub fn active_backend() -> KernelBackend {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx2") {
            return KernelBackend::Avx2InlineAsm;
        }
    }
    KernelBackend::ScalarFallback
}

/// Integrates `pos[i] += (vel[i] * dt_q16) >> 16` across contiguous X/Z slices.
#[inline]
pub fn integrate_positions_q16(
    pos_x: &mut [i32],
    pos_z: &mut [i32],
    vel_x: &[i32],
    vel_z: &[i32],
    dt_q16: i32,
) {
    let n = pos_x
        .len()
        .min(pos_z.len())
        .min(vel_x.len())
        .min(vel_z.len());
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: AVX2 availability verified above; loop bounds strictly clamped to `n`.
            unsafe {
                integrate_positions_q16_avx2(
                    pos_x.as_mut_ptr(),
                    pos_z.as_mut_ptr(),
                    vel_x.as_ptr(),
                    vel_z.as_ptr(),
                    n,
                    dt_q16,
                );
            }
            return;
        }
    }
    integrate_positions_q16_scalar(
        &mut pos_x[..n],
        &mut pos_z[..n],
        &vel_x[..n],
        &vel_z[..n],
        dt_q16,
    );
}

pub fn integrate_positions_q16_scalar(
    pos_x: &mut [i32],
    pos_z: &mut [i32],
    vel_x: &[i32],
    vel_z: &[i32],
    dt_q16: i32,
) {
    let n = pos_x
        .len()
        .min(pos_z.len())
        .min(vel_x.len())
        .min(vel_z.len());
    for i in 0..n {
        pos_x[i] = pos_x[i].wrapping_add(vel_x[i].wrapping_mul(dt_q16) >> 16);
        pos_z[i] = pos_z[i].wrapping_add(vel_z[i].wrapping_mul(dt_q16) >> 16);
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn integrate_positions_q16_avx2(
    pos_x: *mut i32,
    pos_z: *mut i32,
    vel_x: *const i32,
    vel_z: *const i32,
    n: usize,
    dt_q16: i32,
) {
    use std::arch::{asm, x86_64::*};
    let dt = _mm256_set1_epi32(dt_q16);
    let mut i = 0usize;
    let vec_end = n & !7;
    while i < vec_end {
        if i + 64 < vec_end {
            let pf_px = unsafe { pos_x.add(i + 64) };
            let pf_vx = unsafe { vel_x.add(i + 64) };
            // SAFETY: Hardware prefetch hint ignores faults on valid/in-bounds stream offsets.
            unsafe {
                asm!(
                    "prefetcht0 [{p0}]",
                    "prefetcht0 [{p1}]",
                    p0 = in(reg) pf_px,
                    p1 = in(reg) pf_vx,
                    options(nostack, preserves_flags),
                );
            }
        }
        unsafe {
            let vx = _mm256_loadu_si256(vel_x.add(i).cast::<__m256i>());
            let vz = _mm256_loadu_si256(vel_z.add(i).cast::<__m256i>());
            let dx = _mm256_srai_epi32::<16>(_mm256_mullo_epi32(vx, dt));
            let dz = _mm256_srai_epi32::<16>(_mm256_mullo_epi32(vz, dt));
            let px = _mm256_loadu_si256(pos_x.add(i).cast::<__m256i>());
            let pz = _mm256_loadu_si256(pos_z.add(i).cast::<__m256i>());
            _mm256_storeu_si256(pos_x.add(i).cast::<__m256i>(), _mm256_add_epi32(px, dx));
            _mm256_storeu_si256(pos_z.add(i).cast::<__m256i>(), _mm256_add_epi32(pz, dz));
        }
        i += 8;
    }
    while i < n {
        unsafe {
            let dx = (*vel_x.add(i)).wrapping_mul(dt_q16) >> 16;
            let dz = (*vel_z.add(i)).wrapping_mul(dt_q16) >> 16;
            *pos_x.add(i) = (*pos_x.add(i)).wrapping_add(dx);
            *pos_z.add(i) = (*pos_z.add(i)).wrapping_add(dz);
        }
        i += 1;
    }
}

/// Applies exponential-like integer drag `vel[i] = (vel[i] * keep_q14) >> 14` (`16384 = 1.0`).
#[inline]
pub fn apply_damping_q14(vel_x: &mut [i32], vel_z: &mut [i32], keep_q14: i32) {
    let n = vel_x.len().min(vel_z.len());
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx2") {
            unsafe {
                apply_damping_q14_avx2(vel_x.as_mut_ptr(), vel_z.as_mut_ptr(), n, keep_q14);
            }
            return;
        }
    }
    apply_damping_q14_scalar(&mut vel_x[..n], &mut vel_z[..n], keep_q14);
}

pub fn apply_damping_q14_scalar(vel_x: &mut [i32], vel_z: &mut [i32], keep_q14: i32) {
    let n = vel_x.len().min(vel_z.len());
    for i in 0..n {
        vel_x[i] = vel_x[i].wrapping_mul(keep_q14) >> 14;
        vel_z[i] = vel_z[i].wrapping_mul(keep_q14) >> 14;
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn apply_damping_q14_avx2(vel_x: *mut i32, vel_z: *mut i32, n: usize, keep_q14: i32) {
    use std::arch::x86_64::*;
    let k = _mm256_set1_epi32(keep_q14);
    let mut i = 0usize;
    let vec_end = n & !7;
    while i < vec_end {
        unsafe {
            let vx = _mm256_loadu_si256(vel_x.add(i).cast::<__m256i>());
            let vz = _mm256_loadu_si256(vel_z.add(i).cast::<__m256i>());
            _mm256_storeu_si256(
                vel_x.add(i).cast::<__m256i>(),
                _mm256_srai_epi32::<14>(_mm256_mullo_epi32(vx, k)),
            );
            _mm256_storeu_si256(
                vel_z.add(i).cast::<__m256i>(),
                _mm256_srai_epi32::<14>(_mm256_mullo_epi32(vz, k)),
            );
        }
        i += 8;
    }
    while i < n {
        unsafe {
            *vel_x.add(i) = (*vel_x.add(i)).wrapping_mul(keep_q14) >> 14;
            *vel_z.add(i) = (*vel_z.add(i)).wrapping_mul(keep_q14) >> 14;
        }
        i += 1;
    }
}

/// Pushes indices `i` where `(pos_x[i] - ox)^2 + (pos_z[i] - oz)^2 <= radius_mm^2` (order preserved).
pub fn filter_within_radius_sq(
    pos_x: &[i32],
    pos_z: &[i32],
    ox: i32,
    oz: i32,
    radius_mm: i32,
    out: &mut Vec<u32>,
) {
    out.clear();
    if radius_mm < 0 {
        return;
    }
    let n = pos_x.len().min(pos_z.len());
    #[cfg(target_arch = "x86_64")]
    {
        if radius_mm <= 32_000 && std::arch::is_x86_feature_detected!("avx2") {
            unsafe {
                filter_within_radius_sq_avx2(
                    pos_x.as_ptr(),
                    pos_z.as_ptr(),
                    n,
                    ox,
                    oz,
                    radius_mm,
                    out,
                );
            }
            return;
        }
    }
    filter_within_radius_sq_scalar(&pos_x[..n], &pos_z[..n], ox, oz, radius_mm, out);
}

pub fn filter_within_radius_sq_scalar(
    pos_x: &[i32],
    pos_z: &[i32],
    ox: i32,
    oz: i32,
    radius_mm: i32,
    out: &mut Vec<u32>,
) {
    out.clear();
    if radius_mm < 0 {
        return;
    }
    let r2 = i64::from(radius_mm) * i64::from(radius_mm);
    let n = pos_x.len().min(pos_z.len());
    for i in 0..n {
        let dx = i64::from(pos_x[i]) - i64::from(ox);
        let dz = i64::from(pos_z[i]) - i64::from(oz);
        if dx * dx + dz * dz <= r2 {
            out.push(i as u32);
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn filter_within_radius_sq_avx2(
    pos_x: *const i32,
    pos_z: *const i32,
    n: usize,
    ox: i32,
    oz: i32,
    radius_mm: i32,
    out: &mut Vec<u32>,
) {
    use std::arch::{asm, x86_64::*};
    let v_ox = _mm256_set1_epi32(ox);
    let v_oz = _mm256_set1_epi32(oz);
    // Clamp abs deltas to 32_700 so ax^2 + az^2 <= 2_138_580_000 < i32::MAX (exact for radius <= 32_000).
    let v_cap = _mm256_set1_epi32(32_700);
    // Use `_mm256_cmpgt_epi32(r2_plus_1, d2)` to express `d2 <= r2` in one SIMD instruction.
    let v_r2_p1 = _mm256_set1_epi32(radius_mm * radius_mm + 1);
    let mut i = 0usize;
    let vec_end = n & !7;
    while i < vec_end {
        let mask: u32 = unsafe {
            let px = _mm256_loadu_si256(pos_x.add(i).cast::<__m256i>());
            let pz = _mm256_loadu_si256(pos_z.add(i).cast::<__m256i>());
            // Use saturating-safe absolute difference via max(a,b) - min(a,b) clamped inside range.
            let max_x = _mm256_max_epi32(px, v_ox);
            let min_x = _mm256_min_epi32(px, v_ox);
            let max_z = _mm256_max_epi32(pz, v_oz);
            let min_z = _mm256_min_epi32(pz, v_oz);
            let dx = _mm256_sub_epi32(max_x, min_x);
            let dz = _mm256_sub_epi32(max_z, min_z);
            // Guard rare signed wrap when |px - ox| > i32::MAX by treating negative diff as > cap.
            let neg_x = _mm256_cmpgt_epi32(_mm256_setzero_si256(), dx);
            let neg_z = _mm256_cmpgt_epi32(_mm256_setzero_si256(), dz);
            let ax = _mm256_min_epi32(_mm256_blendv_epi8(dx, v_cap, neg_x), v_cap);
            let az = _mm256_min_epi32(_mm256_blendv_epi8(dz, v_cap, neg_z), v_cap);
            let d2 = _mm256_add_epi32(_mm256_mullo_epi32(ax, ax), _mm256_mullo_epi32(az, az));
            let inside = _mm256_cmpgt_epi32(v_r2_p1, d2);
            _mm256_movemask_ps(_mm256_castsi256_ps(inside)) as u32
        };
        let mut bits = mask;
        while bits != 0 {
            let bit_idx: u32;
            // SAFETY: `bits != 0`, so `bsf` yields a deterministic lowest-set-bit index in 0..8.
            unsafe {
                asm!("bsf {dst:e}, {src:e}", src = in(reg) bits, dst = lateout(reg) bit_idx, options(pure, nomem, nostack));
            }
            out.push((i as u32) + bit_idx);
            bits &= bits - 1;
        }
        i += 8;
    }
    let r2 = i64::from(radius_mm) * i64::from(radius_mm);
    while i < n {
        let dx = i64::from(unsafe { *pos_x.add(i) }) - i64::from(ox);
        let dz = i64::from(unsafe { *pos_z.add(i) }) - i64::from(oz);
        if dx * dx + dz * dz <= r2 {
            out.push(i as u32);
        }
        i += 1;
    }
}

/// Computes `sum(vx[i]^2 + vz[i]^2)` in wrapping `u64` using an inline x86_64 `asm!` inner loop.
pub fn sum_kinetic_energy(vel_x: &[i32], vel_z: &[i32]) -> u64 {
    let n = vel_x.len().min(vel_z.len());
    if n == 0 {
        return 0;
    }
    #[cfg(target_arch = "x86_64")]
    {
        let mut acc = 0u64;
        // SAFETY: `n > 0` and both pointers are readable for `n` contiguous `i32` elements.
        unsafe {
            std::arch::asm!(
                "2:",
                "movsxd {tx}, dword ptr [{px} + {i}*4]",
                "imul {tx}, {tx}",
                "movsxd {tz}, dword ptr [{pz} + {i}*4]",
                "imul {tz}, {tz}",
                "add {acc}, {tx}",
                "add {acc}, {tz}",
                "inc {i}",
                "cmp {i}, {n}",
                "jb 2b",
                px = in(reg) vel_x.as_ptr(),
                pz = in(reg) vel_z.as_ptr(),
                n = in(reg) n,
                i = inout(reg) 0usize => _,
                acc = inout(reg) acc,
                tx = out(reg) _,
                tz = out(reg) _,
                options(pure, readonly, nostack),
            );
        }
        acc
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        sum_kinetic_energy_scalar(&vel_x[..n], &vel_z[..n])
    }
}

pub fn sum_kinetic_energy_scalar(vel_x: &[i32], vel_z: &[i32]) -> u64 {
    let n = vel_x.len().min(vel_z.len());
    let mut acc = 0u64;
    for i in 0..n {
        let vx = i64::from(vel_x[i]);
        let vz = i64::from(vel_z[i]);
        acc = acc.wrapping_add((vx * vx + vz * vz) as u64);
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::{RngService, RngStreamId};

    #[test]
    fn avx2_and_inline_asm_match_scalar_bit_exact() {
        let mut rng = RngService::new(12_345);
        let s = rng.stream(RngStreamId::AgentVariation);
        let n = 4_099; // non-multiple of 8 to exercise tail loop
        let mut px_a = Vec::with_capacity(n);
        let mut pz_a = Vec::with_capacity(n);
        let mut vx_a = Vec::with_capacity(n);
        let mut vz_a = Vec::with_capacity(n);
        for _ in 0..n {
            px_a.push(s.range_i32(-50_000, 50_000));
            pz_a.push(s.range_i32(-50_000, 50_000));
            vx_a.push(s.range_i32(-12_000, 12_000));
            vz_a.push(s.range_i32(-12_000, 12_000));
        }
        let mut px_b = px_a.clone();
        let mut pz_b = pz_a.clone();
        let mut vx_b = vx_a.clone();
        let mut vz_b = vz_a.clone();

        integrate_positions_q16(&mut px_a, &mut pz_a, &vx_a, &vz_a, DT_60HZ_Q16);
        integrate_positions_q16_scalar(&mut px_b, &mut pz_b, &vx_b, &vz_b, DT_60HZ_Q16);
        assert_eq!(px_a, px_b);
        assert_eq!(pz_a, pz_b);

        apply_damping_q14(&mut vx_a, &mut vz_a, 14_400);
        apply_damping_q14_scalar(&mut vx_b, &mut vz_b, 14_400);
        assert_eq!(vx_a, vx_b);
        assert_eq!(vz_a, vz_b);

        let mut hits_a = Vec::new();
        let mut hits_b = Vec::new();
        filter_within_radius_sq(&px_a, &pz_a, 3_200, -4_800, 11_500, &mut hits_a);
        filter_within_radius_sq_scalar(&px_b, &pz_b, 3_200, -4_800, 11_500, &mut hits_b);
        assert_eq!(hits_a, hits_b);
        assert!(!hits_a.is_empty());

        assert_eq!(
            sum_kinetic_energy(&vx_a, &vz_a),
            sum_kinetic_energy_scalar(&vx_b, &vz_b)
        );
    }
}
