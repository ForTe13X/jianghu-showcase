//! Counter stock is a view of the town kitchen. A sale leaves an
//! empty saucer. Only a later confirmed order starts another reach.
use super::{Counter, Sale, SimWorld, ease, point, shop};
use bevy::prelude::*;
use jianghu_sim::sim::confection::{PASTRY, PLATE_TICK, PREPARE_TICKS};

pub(super) const CELLS: u8 = 9;

/// Nine paper cups, filling the case from the guest's end. Take from
/// the nearest row first so the extended fingers clear the next row.
pub(super) fn cup(i: u8) -> Transform {
    // Slightly different turns of the folds on each paper. The working
    // hand takes this same angle, preserving the pinch through the lift.
    const YAW: [f32; CELLS as usize] = [
        -0.469, -0.306, -0.432, -0.33, -0.451, -0.248, -0.477, -0.367, -0.445,
    ];
    let x = shop::X - 500 + i32::from(i % 3) * 79;
    let z = shop::Z - 272 + i32::from(i / 3) * 89;
    Transform::from_translation(point(x, shop::CASE_TOP + 5 + 23, z))
        .with_rotation(Quat::from_rotation_y(YAW[usize::from(i)]))
}

#[derive(Clone, Copy)]
pub(super) struct Replate {
    pub slot: u8,
    pub elapsed: f32,
    pub progress: f32,
    pub reach: f32,
    pub pinch: f32,
    pub portion: Transform,
}

impl Replate {
    // Rotation from the seller's wrist to the folded edge held by
    // the thumb and index. Tilt about the pinch and settle flat.
    pub fn grip() -> Quat {
        Quat::from_xyzw(0.6063476, 0.3634909, 0.5077836, 0.4923137).normalize()
    }

    pub fn new(c: Counter) -> Option<Self> {
        if c.phase != Sale::Replate {
            return None;
        }
        let n = c.stock_at_pickup.clamp(1, u16::from(CELLS)) as u8;
        let slot = CELLS - n;
        let t = f32::from(c.elapsed);
        let set = f32::from(PLATE_TICK);
        let progress = ease(t, 38., set);
        let portion = Self::placement(slot, progress);
        Some(Self {
            slot,
            elapsed: t,
            progress,
            reach: ease(t, 0., 17.) * (1. - ease(t, 90., f32::from(PREPARE_TICKS) - 1.)),
            pinch: ease(t, 30., 38.) - ease(t, set, set + 7.),
            portion,
        })
    }

    fn placement(slot: u8, progress: f32) -> Transform {
        let start = cup(slot);
        let finish = point(shop::PLATE_X, shop::CASE_TOP + 44, shop::PLATE_START);
        let arc = 4. * progress * (1. - progress);
        let lift = 0.098 * arc;
        let tilt = Quat::from_axis_angle(Self::grip() * Vec3::Z, -0.123 * arc);
        Transform::from_translation(start.translation.lerp(finish, progress) + Vec3::Y * lift)
            .with_rotation(start.rotation.slerp(Quat::IDENTITY, progress) * tilt)
    }

    // On cancellation the previous pinch can retrace only the part
    // of the arc already covered. No replacement cup is selected.
    pub fn put_back(&mut self, amount: f32) {
        self.progress *= 1. - amount;
        self.portion = Self::placement(self.slot, self.progress);
    }

    pub fn hand_centre(self) -> Vec3 {
        let up = 1. - ease(self.elapsed, 17., 30.) + ease(self.elapsed, 79., 90.);
        self.portion.translation + Vec3::Y * (0.082 * up)
    }
}

pub(super) fn visible(s: &SimWorld) -> bool {
    if s.counter.phase == Sale::Thanks {
        // The last crumb and the remainder follow the pinch to the sash.
        s.counter.elapsed < 102
    } else {
        s.pastry_plated()
            || (s.counter.phase == Sale::Replate
                && s.gastronomy.dish_stock[usize::from(PASTRY)] > 0)
    }
}

pub(super) fn waiting(s: &SimWorld, taking: Option<Replate>, slot: u8) -> bool {
    // The moving cake is counted once, even on the exact frame at
    // which the seller lets go. Surplus stock stays in the kitchen.
    let stock = s.gastronomy.dish_stock[usize::from(PASTRY)];
    let out = taking.is_some() || s.pastry_plated();
    let available = stock.saturating_sub(u16::from(out));
    let mut after = CELLS - 1 - slot;
    if let Some(r) = taking {
        if r.slot == slot {
            return false;
        }
        after -= u8::from(r.slot > slot);
    }
    u16::from(after) < available
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qinghe_rack_counts_the_held_cake_once_and_leaves_an_empty_plate() {
        let mut s = SimWorld::new(42, 512, 96, &jianghu_core::ContentRegistry::default());
        for amount in 1..=u16::from(CELLS) {
            s.gastronomy.dish_stock[usize::from(PASTRY)] = amount;
            let c = Counter {
                phase: Sale::Replate,
                stock_at_pickup: amount,
                ..Default::default()
            };
            s.counter = c;
            for t in 0..PREPARE_TICKS {
                s.counter.elapsed = t;
                let r = Replate::new(s.counter).unwrap();
                assert!(visible(&s));
                assert!(!waiting(&s, Some(r), r.slot));
                let rest = (0..CELLS).filter(|&i| waiting(&s, Some(r), i)).count();
                assert_eq!(rest + 1, usize::from(amount));
                if t <= 38 {
                    assert_eq!(r.portion.translation, cup(r.slot).translation);
                } else if t >= PLATE_TICK {
                    assert_eq!(
                        r.portion.translation,
                        point(shop::PLATE_X, shop::CASE_TOP + 44, shop::PLATE_START)
                    );
                }
            }
            s.counter.phase = Sale::Thanks;
            s.gastronomy.dish_stock[usize::from(PASTRY)] -= 1;
            assert!(!visible(&s));
        }
    }
}
