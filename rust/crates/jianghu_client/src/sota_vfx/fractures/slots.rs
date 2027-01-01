//! One pass over the current entities, then the ordered break events.
//! Bevy applies the queued spawns and removals after the system returns.
use bevy::prelude::Entity;
use std::cmp::Reverse;

pub(super) const OUTDOOR_LIMIT: usize = 3;

#[derive(Clone, Copy)]
struct Resident {
    prop: i32,
    /// Only clips past their last animation tick can yield.
    held: Option<(u64, Entity)>,
}

pub(super) struct Slots {
    limit: usize,
    entries: [Option<Resident>; OUTDOOR_LIMIT],
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Admission {
    Skip,
    Start,
    Replace(Entity),
}

impl Slots {
    pub(super) fn new(indoors: bool) -> Self {
        Self {
            limit: if indoors { 1 } else { OUTDOOR_LIMIT },
            entries: [None; OUTDOOR_LIMIT],
        }
    }

    pub(super) fn len(&self) -> u32 {
        self.entries.iter().flatten().count() as u32
    }

    pub(super) fn keep(&mut self, prop: i32, entity: Entity, elapsed: u64, frames: u32) -> bool {
        let held = elapsed
            .checked_sub(u64::from(frames))
            .map(|age| (age, entity));
        let entries = &mut self.entries[..self.limit];
        if let Some(slot) = entries.iter_mut().find(|s| s.is_none()) {
            *slot = Some(Resident { prop, held });
            true
        } else {
            false
        }
    }

    pub(super) fn admit(&mut self, prop: i32, delay: u64) -> Admission {
        let entries = &mut self.entries[..self.limit];
        if entries.iter().flatten().any(|e| e.prop == prop) {
            return Admission::Skip;
        }
        let incoming = Resident { prop, held: None };
        if let Some(slot) = entries.iter_mut().find(|s| s.is_none()) {
            *slot = Some(incoming);
            return Admission::Start;
        }
        // The clip must have been settled when the incoming prop broke.
        // The scene index breaks ties without relying on ECS iteration order.
        let oldest = entries
            .iter_mut()
            .flatten()
            .filter_map(|e| {
                e.held
                    .filter(|(age, _)| *age >= delay)
                    .map(|(age, entity)| ((age, Reverse(e.prop)), entity, e))
            })
            .max_by_key(|(order, _, _)| *order);
        let Some((_, entity, slot)) = oldest else {
            return Admission::Skip;
        };
        *slot = incoming;
        Admission::Replace(entity)
    }
}

#[cfg(test)]
mod tests {
    use super::{Admission::*, *};
    use bevy::prelude::World;

    #[test]
    fn an_indoor_break_cannot_cut_a_clip_short_or_replace_its_own_hold() {
        for frames in [63, 64, 127] {
            let mut slots = Slots::new(true);
            let entity = Entity::PLACEHOLDER;
            assert!(slots.keep(33, entity, u64::from(frames) - 1, frames));
            assert_eq!(slots.admit(343, 0), Skip);
            let mut slots = Slots::new(true);
            assert!(slots.keep(33, entity, u64::from(frames), frames));
            assert_eq!(slots.admit(33, 0), Skip);
            assert_eq!(slots.admit(343, 0), Replace(entity));
            assert_eq!(slots.admit(343, 0), Skip);
            assert_eq!(slots.admit(49, 0), Skip);
            assert_eq!(slots.len(), 1);
        }
    }

    #[test]
    fn the_bench_pair_can_replace_settled_jars_in_either_query_order() {
        let mut world = World::new();
        let actors: [_; 3] = std::array::from_fn(|_| world.spawn_empty().id());
        for order in [[0, 1, 2], [2, 1, 0], [2, 0, 1]] {
            let mut slots = Slots::new(false);
            for k in order {
                assert!(slots.keep(106 + k as i32, actors[k], 345 - 81, 127));
            }
            assert_eq!(slots.admit(113, 0), Replace(actors[0]));
            assert_eq!(slots.admit(114, 0), Replace(actors[1]));
            assert_eq!(slots.admit(113, 0), Skip);
            assert_eq!(slots.len(), 3);
        }
    }

    #[test]
    fn fresh_breaks_take_free_space_before_the_longest_hold() {
        let mut world = World::new();
        let a = world.spawn_empty().id();
        let b = world.spawn_empty().id();
        let mut slots = Slots::new(false);
        assert!(slots.keep(2, a, 133, 127));
        assert!(slots.keep(3, b, 105, 63));
        assert_eq!(slots.admit(4, 0), Start);
        assert_eq!(slots.admit(5, 0), Replace(b));
        assert_eq!(slots.admit(6, 0), Replace(a));
        assert_eq!(slots.admit(7, 0), Skip);
        assert_eq!(slots.len(), 3);
    }

    #[test]
    fn a_late_frame_cannot_retroactively_free_a_moving_clip() {
        let entity = Entity::PLACEHOLDER;
        let mut slots = Slots::new(true);
        assert!(slots.keep(106, entity, 210 - 81, 127));
        // Tick 210 sees a hold but the clip still moved at ticks 151 and 207.
        assert_eq!(slots.admit(112, 210 - 151), Skip);
        assert_eq!(slots.admit(112, 210 - 207), Skip);
        assert_eq!(slots.admit(112, 210 - 208), Replace(entity));
    }
}
