//! Fixed-point math (basis points) and jitter-free millimeter world addressing.

use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

mod rotation;
pub use rotation::{
    Q30_ONE, QUAT_IDENTITY_Q30, quat_conj_q30, quat_error_urad_and_mdeg, quat_from_axis_angle_mrad,
    quat_from_rotvec_urad, quat_from_yxz_mrad, quat_integrate_omega, quat_mul_q30,
    quat_normalize_q30,
};

/// Unity multiplier in ten-thousandths (万分比).
pub const BPS_ONE: i32 = 10_000;
/// Square streaming chunk width in metres (matches `survival-lab-audit` 24 m grain).
pub const CHUNK_SIZE_M: i32 = 24;
/// Square streaming chunk width in millimetres.
pub const CHUNK_SIZE_MM: i32 = CHUNK_SIZE_M * 1_000;

/// Fixed-point ratio scaled by `10_000`.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct Bps(pub i32);

impl Bps {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(BPS_ONE);

    #[inline]
    pub const fn mul_i32(self, value: i32) -> i32 {
        (((value as i64) * (self.0 as i64)) / (BPS_ONE as i64)) as i32
    }

    #[inline]
    pub const fn clamp(self, lo: i32, hi: i32) -> Self {
        if self.0 < lo {
            Self(lo)
        } else if self.0 > hi {
            Self(hi)
        } else {
            self
        }
    }
}

/// Macro 24 m chunk coordinate supporting up to ±51 million km without precision loss.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
pub struct ChunkCoord {
    pub x: i32,
    pub z: i32,
}

impl ChunkCoord {
    #[inline]
    pub const fn new(x: i32, z: i32) -> Self {
        Self { x, z }
    }
}

/// Authoritative floating-origin address with 1 mm resolution everywhere in the Song world.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorldPosMm {
    pub chunk: ChunkCoord,
    /// `0..24_000` mm within `chunk`.
    pub local_x: i16,
    /// `0..24_000` mm within `chunk`.
    pub local_z: i16,
    pub storey: i8,
}

impl WorldPosMm {
    pub fn from_origin_offset(origin: ChunkCoord, dx_mm: i64, dz_mm: i64, storey: i8) -> Self {
        let span = i64::from(CHUNK_SIZE_MM);
        let cx = origin.x.wrapping_add(dx_mm.div_euclid(span) as i32);
        let cz = origin.z.wrapping_add(dz_mm.div_euclid(span) as i32);
        let lx = dx_mm.rem_euclid(span) as i16;
        let lz = dz_mm.rem_euclid(span) as i16;
        Self {
            chunk: ChunkCoord { x: cx, z: cz },
            local_x: lx,
            local_z: lz,
            storey,
        }
    }

    #[inline]
    pub fn offset_from_mm(self, origin: ChunkCoord) -> [i64; 2] {
        let span = i64::from(CHUNK_SIZE_MM);
        let dx = i64::from(self.chunk.x - origin.x) * span + i64::from(self.local_x);
        let dz = i64::from(self.chunk.z - origin.z) * span + i64::from(self.local_z);
        [dx, dz]
    }
}

/// Exact floor of a nonnegative integer square root, including the largest input.
#[inline]
pub const fn isqrt_u64(n: u64) -> u64 {
    n.isqrt()
}

/// Fixed-point rotations have wide intermediates. Keep ordinary Q30 norms
/// on the same path as distances, without truncating longer vectors.
#[inline]
pub const fn isqrt_u128(n: u128) -> u128 {
    if n <= u64::MAX as u128 {
        isqrt_u64(n as u64) as u128
    } else {
        n.isqrt()
    }
}

// Deterministic quarter-turn sine table (1025 entries, scaled to BPS_ONE = 10_000) generated via
// pure integer Bhaskara-refined polynomial / fixed Cordic so runtime math uses zero libm trig.
const QUARTER: usize = 1024;
static SIN_QUARTER_LUT: OnceLock<[i16; QUARTER + 1]> = OnceLock::new();

fn quarter_lut() -> &'static [i16; QUARTER + 1] {
    SIN_QUARTER_LUT.get_or_init(|| {
        // 5-term minimax Taylor polynomial in fixed-point Q30 over theta in [0, pi/2].
        const PI_HALF_Q30: i64 = 1_686_629_713; // round((pi / 2) * 2^30)
        const ONE_Q30: i64 = 1 << 30;
        let mut table = [0i16; QUARTER + 1];
        for (i, slot) in table.iter_mut().enumerate() {
            if i == QUARTER {
                *slot = BPS_ONE as i16;
                continue;
            }
            let x = (PI_HALF_Q30 * i as i64) / QUARTER as i64;
            let x2 = ((x as i128 * x as i128) >> 30) as i64;
            let x3 = ((x2 as i128 * x as i128) >> 30) as i64;
            let x5 = ((x3 as i128 * x2 as i128) >> 30) as i64;
            let x7 = ((x5 as i128 * x2 as i128) >> 30) as i64;
            let x9 = ((x7 as i128 * x2 as i128) >> 30) as i64;
            let s_q30 = x - x3 / 6 + x5 / 120 - x7 / 5_040 + x9 / 362_880;
            let scaled = ((s_q30 as i128 * i128::from(BPS_ONE) + i128::from(ONE_Q30 / 2))
                / i128::from(ONE_Q30))
            .clamp(0, i128::from(BPS_ONE));
            *slot = scaled as i16;
        }
        table
    })
}

/// Deterministic sine for angle mapped across `0..=65535` (full circle), returned in `[-10_000, 10_000]`.
#[inline]
pub fn sin_bps(angle_u16: u16) -> i32 {
    let lut = quarter_lut();
    let idx = (angle_u16 >> 4) as usize; // 0..4096
    let quadrant = idx / QUARTER;
    let offset = idx % QUARTER;
    match quadrant {
        0 => i32::from(lut[offset]),
        1 => i32::from(lut[QUARTER - offset]),
        2 => -i32::from(lut[offset]),
        _ => -i32::from(lut[QUARTER - offset]),
    }
}

/// Deterministic cosine for angle mapped across `0..=65535` (full circle), returned in `[-10_000, 10_000]`.
#[inline]
pub fn cos_bps(angle_u16: u16) -> i32 {
    sin_bps(angle_u16.wrapping_add(16_384))
}

/// Exchange X and Z as the reference axis of a turn. A world heading
/// (cos, sin) becomes a +Z-forward yaw (sin, cos), or vice versa.
/// This reflection is its own inverse including at the wrap boundary.
#[inline]
pub const fn swap_yaw_axes(angle: u16) -> u16 {
    16_384u16.wrapping_sub(angle)
}

/// Deterministic integer `atan2(dz, dx)` mapped to `0..=65535` via fixed-point CORDIC (14 iterations).
pub fn atan2_u16(dz: i32, dx: i32) -> u16 {
    const ATAN_LUT: [i32; 14] = [
        8192, 4836, 2555, 1297, 651, 326, 163, 81, 41, 20, 10, 5, 3, 1,
    ];
    if dx == 0 && dz == 0 {
        return 0;
    }
    let mut x = i64::from(dx) << 8;
    let mut y = i64::from(dz) << 8;
    let mut angle: i32 = 0;
    if x < 0 {
        x = -x;
        y = -y;
        angle = 32_768;
    }
    for (shift, &step) in ATAN_LUT.iter().enumerate() {
        let next_x;
        let next_y;
        if y > 0 {
            next_x = x + (y >> shift);
            next_y = y - (x >> shift);
            angle += step;
        } else {
            next_x = x - (y >> shift);
            next_y = y + (x >> shift);
            angle -= step;
        }
        x = next_x;
        y = next_y;
    }
    angle.rem_euclid(65_536) as u16
}

/// Signed angular difference wrapped into `[-32768, 32767]`.
#[inline]
pub const fn angle_diff_u16(target: u16, current: u16) -> i32 {
    target.wrapping_sub(current) as i16 as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_floor(n: u128) {
        let root = isqrt_u128(n);
        // Check root² <= n < (root + 1)² without overflowing at u128::MAX.
        assert!(root <= u128::from(u64::MAX));
        assert!(root == 0 || root <= n / root);
        assert!(n / (root + 1) <= root);
        if let Ok(small) = u64::try_from(n) {
            assert_eq!(u128::from(isqrt_u64(small)), root);
        }
    }

    #[test]
    fn integer_lengths_cover_the_full_range_and_width_transition() {
        const LARGEST: u128 = isqrt_u128(u128::MAX);
        assert_eq!(LARGEST, u128::from(u64::MAX));
        check_floor(u128::MAX);
        for bit in 0..128 {
            let power = 1u128 << bit;
            check_floor(power - 1);
            check_floor(power);
            check_floor(power + 1);
        }
    }

    #[test]
    fn integer_lengths_round_down_on_both_sides_of_a_square() {
        let lengths = (1u128..=4096).chain([
            50_000,
            1 << 30,
            u128::from(u32::MAX),
            1 << 32,
            (1 << 32) + 1,
            u128::from(u64::MAX),
        ]);
        for r in lengths {
            let sq = r * r;
            for n in [sq - 1, sq, sq + 1] {
                check_floor(n);
            }
            assert_eq!(isqrt_u128(sq), r);
            assert_eq!(isqrt_u128(sq - 1), r - 1);
        }
    }

    #[test]
    fn exchanging_yaw_axes_preserves_a_full_turn() {
        for heading in 0..=u16::MAX {
            let yaw = swap_yaw_axes(heading);
            assert_eq!(swap_yaw_axes(yaw), heading);
            // The 4096-entry lookup drops the low four bits before sampling.
            let sample = swap_yaw_axes(heading & !15);
            assert_eq!(cos_bps(heading), sin_bps(sample));
            assert_eq!(sin_bps(heading), cos_bps(sample));
        }
    }

    #[test]
    fn trig_cardinals_and_atan2_match() {
        assert_eq!(sin_bps(0), 0);
        assert_eq!(cos_bps(0), BPS_ONE);
        assert_eq!(sin_bps(16_384), BPS_ONE);
        assert_eq!(cos_bps(16_384), 0);
        assert_eq!(sin_bps(32_768), 0);
        assert_eq!(cos_bps(32_768), -BPS_ONE);
        assert!((angle_diff_u16(atan2_u16(1000, 0), 16_384)).abs() <= 4);
        assert!((angle_diff_u16(atan2_u16(1000, 1000), 8_192)).abs() <= 4);
        assert!((angle_diff_u16(atan2_u16(0, -1000), 32_768)).abs() <= 4);
    }

    #[test]
    fn world_pos_roundtrips_across_song_span() {
        let origin = ChunkCoord::new(41_200, 27_600);
        let pos = WorldPosMm::from_origin_offset(origin, -37_500, 52_123, 1);
        assert_eq!(pos.offset_from_mm(origin), [-37_500, 52_123]);
        assert!(pos.local_x >= 0 && i32::from(pos.local_x) < CHUNK_SIZE_MM);
        assert!(pos.local_z >= 0 && i32::from(pos.local_z) < CHUNK_SIZE_MM);
    }
}
