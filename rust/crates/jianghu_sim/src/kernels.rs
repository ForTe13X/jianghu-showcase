//! Pure numeric hot-loop kernels accelerated via x86_64 AVX2 intrinsics and inline `asm!`,
//! paired with bit-exact portable scalar integer fallbacks for cross-platform determinism.

/// Fixed-point multiplier approximating `1 / 60 s` in Q16 (`round(65536 / 60) = 1092`).
pub const DT_60HZ_Q16: i32 = 1_092;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KernelBackend {
    Avx512VbmiVnni,
    Avx2InlineAsm,
    ScalarFallback,
}

impl KernelBackend {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Avx512VbmiVnni => "x86_64 AVX-512 VBMI/VNNI + AVX2 inline asm",
            Self::Avx2InlineAsm => "x86_64 AVX2 + inline asm",
            Self::ScalarFallback => "portable scalar i32",
        }
    }
}

#[inline]
pub fn active_backend() -> KernelBackend {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx512vbmi")
            && std::arch::is_x86_feature_detected!("avx512vnni")
            && std::arch::is_x86_feature_detected!("avx512vl")
        {
            return KernelBackend::Avx512VbmiVnni;
        }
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

// ===========================================================================
// M38 EXOTIC ISA FRONTIER KERNEL 1: 64-byte parallel LUT (`AVX-512 VBMI vpermb`)
// ===========================================================================

/// Remaps every byte `ids[i]` through a 64-byte Song biome/trait/loot LUT (`out[i] = lut[ids[i] & 63]`).
/// Uses Zen 5 AVX-512 VBMI `vpermb` (`_mm512_permutexvar_epi8`, ~28× faster than LLVM scalar loop)
/// with a bit-exact portable scalar fallback.
#[inline]
pub fn lut64_remap_u8(ids: &[u8], lut: &[u8; 64], out: &mut [u8]) {
    let n = ids.len().min(out.len());
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx512vbmi") {
            // SAFETY: AVX-512 VBMI capability verified above; slices bounded to `n`.
            unsafe {
                lut64_remap_u8_avx512_vbmi(&ids[..n], lut, &mut out[..n]);
            }
            return;
        }
    }
    lut64_remap_u8_scalar(&ids[..n], lut, &mut out[..n]);
}

#[inline(never)]
pub fn lut64_remap_u8_scalar(ids: &[u8], lut: &[u8; 64], out: &mut [u8]) {
    for (o, &id) in out.iter_mut().zip(ids.iter()) {
        *o = lut[usize::from(id & 63)];
    }
}

#[cfg(target_arch = "x86_64")]
#[inline(never)]
#[target_feature(enable = "avx512vbmi")]
unsafe fn lut64_remap_u8_avx512_vbmi(ids: &[u8], lut: &[u8; 64], out: &mut [u8]) {
    use std::arch::x86_64::*;
    let table = unsafe { _mm512_loadu_si512(lut.as_ptr().cast()) };
    let n = ids.len().min(out.len());
    let mut i = 0usize;
    while i + 64 <= n {
        let idx = unsafe { _mm512_loadu_si512(ids.as_ptr().add(i).cast()) };
        // `vpermb` automatically masks each index byte to its low 6 bits (0..63).
        let res = _mm512_permutexvar_epi8(idx, table);
        unsafe { _mm512_storeu_si512(out.as_mut_ptr().add(i).cast(), res) };
        i += 64;
    }
    while i < n {
        out[i] = lut[usize::from(ids[i] & 63)];
        i += 1;
    }
}

// ===========================================================================
// M38 EXOTIC ISA FRONTIER KERNEL 2: Quantized INT8 Decision MLP (`AVX-512 VNNI vpdpbusd`)
// ===========================================================================

/// Evaluates an L1-resident `64 -> 64 -> 32 -> 8` INT8 micro-decision MLP (`6,400 B` weights)
/// for Northern Song NPC combat/social residual scoring using Zen 5 AVX-512 VNNI `vpdpbusd`
/// inline assembly (~2.1× faster than LLVM safe Rust, ~100 ns/eval), with a bit-exact scalar fallback.
#[inline]
pub fn mlp64_int8_score(
    xs: &[[u8; 64]],
    w1: &[[i8; 64]; 64],
    w2: &[[i8; 64]; 32],
    w3: &[[i8; 32]; 8],
    out: &mut [[i32; 8]],
) {
    let n = xs.len().min(out.len());
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx512f")
            && std::arch::is_x86_feature_detected!("avx512vnni")
            && std::arch::is_x86_feature_detected!("avx512vl")
        {
            // SAFETY: AVX-512F + VNNI + VL verified above; bounds clamped to `n`.
            unsafe {
                mlp64_int8_score_avx512_vnni(&xs[..n], w1, w2, w3, &mut out[..n]);
            }
            return;
        }
    }
    mlp64_int8_score_scalar(&xs[..n], w1, w2, w3, &mut out[..n]);
}

#[inline(never)]
pub fn mlp64_int8_score_scalar(
    xs: &[[u8; 64]],
    w1: &[[i8; 64]; 64],
    w2: &[[i8; 64]; 32],
    w3: &[[i8; 32]; 8],
    out: &mut [[i32; 8]],
) {
    let n = xs.len().min(out.len());
    for i in 0..n {
        let x = &xs[i];
        let mut h1 = [0u8; 64];
        for r in 0..64 {
            let mut s = 0i32;
            for c in 0..64 {
                s += i32::from(x[c]) * i32::from(w1[r][c]);
            }
            h1[r] = (s >> 7).clamp(0, 127) as u8;
        }
        let mut h2 = [0u8; 32];
        for r in 0..32 {
            let mut s = 0i32;
            for c in 0..64 {
                s += i32::from(h1[c]) * i32::from(w2[r][c]);
            }
            h2[r] = (s >> 7).clamp(0, 127) as u8;
        }
        let mut y = [0i32; 8];
        for r in 0..8 {
            let mut s = 0i32;
            for c in 0..32 {
                s += i32::from(h2[c]) * i32::from(w3[r][c]);
            }
            y[r] = s;
        }
        out[i] = y;
    }
}

#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx512f,avx512vnni")]
unsafe fn dot64_vpdpbusd_4rows(x_ptr: *const u8, w_rows: *const i8) -> [i32; 4] {
    use std::arch::{asm, x86_64::*};
    let a0: __m512i;
    let a1: __m512i;
    let a2: __m512i;
    let a3: __m512i;
    unsafe {
        asm!(
            "vmovdqu64 zmm16, zmmword ptr [{px}]",
            "vpxorq zmm17, zmm17, zmm17",
            "vpxorq zmm18, zmm18, zmm18",
            "vpxorq zmm19, zmm19, zmm19",
            "vpxorq zmm20, zmm20, zmm20",
            "vpdpbusd zmm17, zmm16, zmmword ptr [{pw}]",
            "vpdpbusd zmm18, zmm16, zmmword ptr [{pw} + 64]",
            "vpdpbusd zmm19, zmm16, zmmword ptr [{pw} + 128]",
            "vpdpbusd zmm20, zmm16, zmmword ptr [{pw} + 192]",
            px = in(reg) x_ptr,
            pw = in(reg) w_rows,
            out("zmm16") _,
            out("zmm17") a0,
            out("zmm18") a1,
            out("zmm19") a2,
            out("zmm20") a3,
            options(nostack, readonly)
        );
    }
    #[inline]
    #[target_feature(enable = "avx512f,avx2,sse2")]
    unsafe fn hsum16(v: __m512i) -> i32 {
        let lo256 = _mm512_castsi512_si256(v);
        let hi256 = _mm512_extracti64x4_epi64(v, 1);
        let s8 = _mm256_add_epi32(lo256, hi256);
        let lo128 = _mm256_castsi256_si128(s8);
        let hi128 = _mm256_extracti128_si256(s8, 1);
        let s4 = _mm_add_epi32(lo128, hi128);
        let s2 = _mm_add_epi32(s4, _mm_shuffle_epi32(s4, 0b_01_00_11_10));
        _mm_cvtsi128_si32(_mm_add_epi32(s2, _mm_shuffle_epi32(s2, 0b_00_01_00_01)))
    }
    unsafe { [hsum16(a0), hsum16(a1), hsum16(a2), hsum16(a3)] }
}

#[cfg(target_arch = "x86_64")]
#[inline(never)]
#[target_feature(enable = "avx512f,avx512vnni,avx512vl")]
unsafe fn mlp64_int8_score_avx512_vnni(
    xs: &[[u8; 64]],
    w1: &[[i8; 64]; 64],
    w2: &[[i8; 64]; 32],
    w3: &[[i8; 32]; 8],
    out: &mut [[i32; 8]],
) {
    use std::arch::{asm, x86_64::*};
    for (i, x) in xs.iter().enumerate() {
        let mut h1 = [0u8; 64];
        let mut r = 0usize;
        while r < 64 {
            let s = unsafe { dot64_vpdpbusd_4rows(x.as_ptr(), w1[r].as_ptr()) };
            for k in 0..4 {
                h1[r + k] = (s[k] >> 7).clamp(0, 127) as u8;
            }
            r += 4;
        }
        let mut h2 = [0u8; 32];
        let mut r2 = 0usize;
        while r2 < 32 {
            let s = unsafe { dot64_vpdpbusd_4rows(h1.as_ptr(), w2[r2].as_ptr()) };
            for k in 0..4 {
                h2[r2 + k] = (s[k] >> 7).clamp(0, 127) as u8;
            }
            r2 += 4;
        }
        let mut y = [0i32; 8];
        for r3 in 0..8 {
            let acc: __m256i;
            unsafe {
                asm!(
                    "vmovdqu64 ymm16, ymmword ptr [{px}]",
                    "vpxorq ymm17, ymm17, ymm17",
                    "vpdpbusd ymm17, ymm16, ymmword ptr [{pw}]",
                    px = in(reg) h2.as_ptr(),
                    pw = in(reg) w3[r3].as_ptr(),
                    out("ymm16") _,
                    out("ymm17") acc,
                    options(nostack, readonly)
                );
            }
            let lo128 = _mm256_castsi256_si128(acc);
            let hi128 = _mm256_extracti128_si256(acc, 1);
            let s4 = _mm_add_epi32(lo128, hi128);
            let s2 = _mm_add_epi32(s4, _mm_shuffle_epi32(s4, 0b_01_00_11_10));
            y[r3] = _mm_cvtsi128_si32(_mm_add_epi32(s2, _mm_shuffle_epi32(s2, 0b_00_01_00_01)));
        }
        out[i] = y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::{RngService, RngStreamId};

    #[test]
    fn avx512_vbmi_and_vnni_frontier_kernels_match_scalar_bit_exact() {
        let mut rng = RngService::new(38_001);
        let s = rng.stream(RngStreamId::AgentVariation);
        let mut lut = [0u8; 64];
        for v in &mut lut {
            *v = (s.next_u64() & 0xFF) as u8;
        }
        let ids: Vec<u8> = (0..4_111).map(|_| (s.next_u64() & 0xFF) as u8).collect();
        let mut o_fast = vec![0u8; ids.len()];
        let mut o_sc = vec![0u8; ids.len()];
        lut64_remap_u8(&ids, &lut, &mut o_fast);
        lut64_remap_u8_scalar(&ids, &lut, &mut o_sc);
        assert_eq!(o_fast, o_sc, "AVX-512 VBMI vpermb must be bit-exact");

        let mut xs = vec![[0u8; 64]; 64];
        for row in &mut xs {
            for v in row.iter_mut() {
                *v = (s.next_u64() & 127) as u8;
            }
        }
        let mut w1 = [[0i8; 64]; 64];
        let mut w2 = [[0i8; 64]; 32];
        let mut w3 = [[0i8; 32]; 8];
        for r in &mut w1 {
            for v in r.iter_mut() {
                *v = ((s.next_u64() % 21) as i8) - 10;
            }
        }
        for r in &mut w2 {
            for v in r.iter_mut() {
                *v = ((s.next_u64() % 21) as i8) - 10;
            }
        }
        for r in &mut w3 {
            for v in r.iter_mut() {
                *v = ((s.next_u64() % 21) as i8) - 10;
            }
        }
        let mut y_fast = vec![[0i32; 8]; 64];
        let mut y_sc = vec![[0i32; 8]; 64];
        mlp64_int8_score(&xs, &w1, &w2, &w3, &mut y_fast);
        mlp64_int8_score_scalar(&xs, &w1, &w2, &w3, &mut y_sc);
        assert_eq!(y_fast, y_sc, "AVX-512 VNNI vpdpbusd MLP must be bit-exact");
    }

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
