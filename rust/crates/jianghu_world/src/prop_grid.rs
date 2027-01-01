//! Conservative XZ contact candidates shared by the two integer prop solvers.
//! The solver owns movement, sleeping, damage and the final overlap test.

pub const MAX_DESTRUCTIBLE_BODIES: usize = 192;
const WORDS: usize = MAX_DESTRUCTIBLE_BODIES.div_ceil(64);
const STRIPS: usize = 64;
const CELL_MM: i64 = 512;
type Mask = [u64; WORDS];

struct Axis {
    start_mm: i64,
    slots: [Mask; STRIPS],
}

impl Axis {
    fn new(center_mm: i32) -> Self {
        Self {
            start_mm: i64::from(center_mm) - (STRIPS as i64 / 2) * CELL_MM,
            slots: [[0; WORDS]; STRIPS],
        }
    }

    /// Return the slots already covering any part of this span.
    #[inline]
    fn insert(&mut self, slot: usize, pos_mm: i32, half_mm: i32) -> Mask {
        debug_assert!(half_mm >= 0);
        let center = i64::from(pos_mm) - self.start_mm;
        let extent = i64::from(half_mm);
        // Clamp to the outer strips so even contacts outside the courtyard
        // remain visible. Widen before subtracting world coordinates.
        let strip = |v: i64| v.div_euclid(CELL_MM).clamp(0, STRIPS as i64 - 1) as usize;
        let lo = strip(center - extent);
        let hi = strip(center + extent);
        let bit = 1 << (slot % 64);
        let mut seen = self.slots[lo];
        self.slots[lo][slot / 64] |= bit;
        for group in &mut self.slots[lo + 1..hi + 1] {
            for (hits, bits) in seen.iter_mut().zip(group.iter()) {
                *hits |= *bits;
            }
            group[slot / 64] |= bit;
        }
        seen
    }
}

/// A snapshot for one sweep. Each pair belongs to its lower awake slot.
/// The snapshot keeps this order stable when an impulse wakes a neighbor
/// midway through a reverse sweep.
pub struct PropGrid {
    pairs: [Mask; MAX_DESTRUCTIBLE_BODIES],
}

impl PropGrid {
    /// Index intact props with `[x, z, half width, half depth]` in millimetres.
    /// Intersect X and Z strip masks so large props still occur only once.
    #[inline]
    pub fn build(
        center_x_mm: i32,
        center_z_mm: i32,
        count: usize,
        active: &[i32; MAX_DESTRUCTIBLE_BODIES],
        shattered: &[bool; MAX_DESTRUCTIBLE_BODIES],
        bounds: impl Fn(usize) -> [i32; 4],
    ) -> Self {
        let mut x = Axis::new(center_x_mm);
        let mut z = Axis::new(center_z_mm);
        let mut pairs = [[0; WORDS]; MAX_DESTRUCTIBLE_BODIES];
        // Insert sleepers first. Each awake body then sees all sleepers and
        // only the higher awake slots. Skip sleeper-sleeper contacts.
        for awake in [false, true] {
            for i in (0..count).rev() {
                if shattered[i] || (active[i] != 0) != awake {
                    continue;
                }
                let [px, pz, hx, hz] = bounds(i);
                let xs = x.insert(i, px, hx);
                let zs = z.insert(i, pz, hz);
                if awake {
                    pairs[i] = std::array::from_fn(|j| xs[j] & zs[j]);
                }
            }
        }
        Self { pairs }
    }

    /// Descending slot order matches head-first cell traversal.
    #[inline]
    pub fn contacts(&self, slot: usize) -> impl Iterator<Item = usize> {
        let hits = self.pairs[slot];
        let mut group = WORDS - 1;
        let mut bits = hits[group];
        std::iter::from_fn(move || {
            while bits == 0 {
                group = group.checked_sub(1)?;
                bits = hits[group];
            }
            let bit = 63 - bits.leading_zeros() as usize;
            bits ^= 1 << bit;
            Some(group * 64 + bit)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_overlapping_footprint_appears_once_in_descending_slot_order() {
        let bounds: [[i32; 4]; MAX_DESTRUCTIBLE_BODIES] = std::array::from_fn(|i| {
            let n = i as i32;
            let x = 3_500 + (n * 2_013 % 23_331) - 11_000;
            let z = -17_000 + (n * 3_207 % 21_111) - 10_500;
            let hx = 120 + n * 391 % 3_100;
            let hz = 170 + n * 701 % 1_980;
            [x, z, hx, hz]
        });
        let active = std::array::from_fn(|i| i32::from(i % 4 != 0));
        let shattered = std::array::from_fn(|i| i % 19 == 0);
        let grid = PropGrid::build(3500, -17000, bounds.len(), &active, &shattered, |i| {
            bounds[i]
        });
        for (i, [x, z, hx, hz]) in bounds.iter().copied().enumerate() {
            let found: Vec<_> = grid.contacts(i).collect();
            assert!(found.windows(2).all(|w| w[0] > w[1]));
            for (j, [px, pz, wx, wz]) in bounds.iter().copied().enumerate() {
                let owns =
                    !shattered[i] && !shattered[j] && active[i] != 0 && (j > i || active[j] == 0);
                if !owns {
                    assert!(!found.contains(&j));
                } else if (px - x).abs() < hx + wx && (pz - z).abs() < hz + wz {
                    assert!(found.contains(&j));
                }
            }
        }
    }

    #[test]
    fn extreme_positions_and_a_courtyard_wide_body_stay_indexable() {
        let grid = PropGrid::build(
            i32::MIN,
            i32::MAX,
            3,
            &[1; MAX_DESTRUCTIBLE_BODIES],
            &[false; MAX_DESTRUCTIBLE_BODIES],
            |i| match i {
                0 => [i32::MIN, i32::MAX, 40000, 40000],
                1 => [i32::MAX, i32::MIN, 1, 1],
                _ => [i32::MIN, i32::MAX, 0, 0],
            },
        );
        assert_eq!(grid.contacts(0).collect::<Vec<_>>(), [2, 1]);
        assert_eq!(grid.contacts(1).count(), 0);
    }

    #[test]
    fn sleeping_slots_receive_contacts_across_word_boundaries() {
        let mut shattered = [true; MAX_DESTRUCTIBLE_BODIES];
        for i in [0, 63, 64, 127, 128, 191] {
            shattered[i] = false;
        }
        let active = std::array::from_fn(|i| i32::from(i % 2 == 0));
        let grid = PropGrid::build(0, 0, MAX_DESTRUCTIBLE_BODIES, &active, &shattered, |_| {
            [0, 0, 5400, 4800]
        });
        assert_eq!(grid.contacts(128).collect::<Vec<_>>(), [191, 127, 63]);
        assert_eq!(grid.contacts(64).collect::<Vec<_>>(), [191, 128, 127, 63]);
        assert_eq!(
            grid.contacts(0).collect::<Vec<_>>(),
            [191, 128, 127, 64, 63]
        );
        for slot in [63, 127, 191] {
            assert_eq!(grid.contacts(slot).count(), 0);
        }
    }
}
