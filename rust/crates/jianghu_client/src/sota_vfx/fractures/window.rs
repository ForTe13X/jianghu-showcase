//! Recover the part of the ordered shatter log covered by this presentation step.
use super::super::{ClientXpbdDebrisSolver, motion::step_debris};
use super::{
    DebrisShardArchetype, DestructiblePropKind, Motion, SimDestructibleBreakEvent as Break, Vec3,
    slots::OUTDOOR_LIMIT,
};
use jianghu_sim::sim::Xar;

/// Inspect only the tail. A load, backward seek or jump beyond the catch-up
/// limit has zero elapsed ticks and can only present a new hit at 'now'.
pub(super) fn pending<'a>(
    history: &'a Xar<Break>,
    now: u64,
    motion: &Motion,
) -> impl Iterator<Item = &'a Break> {
    let first = now.saturating_sub(u64::from(motion.ticks.saturating_sub(1)));
    let end = history.len();
    let mut start = end;
    if motion.previous != Some(now) {
        while start > 0 && history.get(start - 1).is_some_and(|b| b.tick >= first) {
            start -= 1;
        }
    }
    (start..end)
        .filter_map(|i| history.get(i))
        .filter(move |b| b.tick <= now)
}

pub(super) struct Burst {
    pub delay: u32,
    pub pos: Vec3,
    pub dir: Vec3,
    pub ground_y: f32,
    pub kind: DestructiblePropKind,
    pub seed: u32,
    pub is_indoors: bool,
}

impl Burst {
    fn emit(&self, solver: &mut ClientXpbdDebrisSolver) {
        let (count, scale, life) = if self.is_indoors {
            (6, 0.48, 150)
        } else {
            (14, 0.78, 320)
        };
        solver.emit_burst_scaled(
            self.pos,
            self.dir,
            self.ground_y,
            DebrisShardArchetype::from_destructible_kind(self.kind),
            count,
            self.seed,
            scale,
            life,
        );
    }
}

/// Only newly admitted clips have shard bursts. A slot cannot be recycled
/// twice during a single update, so no allocation is needed even on a stall.
#[derive(Default)]
pub(in crate::sota_vfx) struct Frame {
    pub active: u32,
    bursts: [Option<Burst>; OUTDOOR_LIMIT],
}

impl Frame {
    pub(super) fn push(&mut self, hit: Burst) {
        let free = self
            .bursts
            .iter_mut()
            .find(|b| b.is_none())
            .expect("one burst per admitted clip");
        *free = Some(hit);
    }

    /// Split the existing steps at the original hit ticks. The caller owns
    /// the final solver step, after this tick's other effects have spawned.
    pub fn catch_up(&self, solver: &mut ClientXpbdDebrisSolver, ticks: u32) -> bool {
        let mut left = ticks.saturating_sub(1);
        let mut dirty = false;
        for hit in self.bursts.iter().flatten().filter(|b| b.delay > 0) {
            debug_assert!(hit.delay <= left);
            step_debris(solver, left - hit.delay);
            hit.emit(solver);
            dirty = true;
            left = hit.delay;
        }
        step_debris(solver, left) || dirty
    }

    pub fn impacts(&self) -> impl Iterator<Item = (Vec3, u32)> + '_ {
        self.bursts.iter().flatten().map(|hit| (hit.pos, hit.delay))
    }

    pub fn emit_current(&self, solver: &mut ClientXpbdDebrisSolver) -> bool {
        let mut emitted = false;
        for hit in self.bursts.iter().flatten().filter(|b| b.delay == 0) {
            hit.emit(solver);
            emitted = true;
        }
        emitted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sota_vfx::motion::PlaybackClock;

    fn event(tick: u64, prop: i32) -> Break {
        Break {
            tick,
            prop_id: 7,
            scene_prop_idx: prop,
            kind: DestructiblePropKind::WineJar,
            pos_mm: [0; 3],
            base_y_mm: 0,
            shatter_dir_q16: [65536, 0, 0],
            surface_normal_q16: [0, 65536, 0],
            impulse_mm_s: 500,
            fiery: false,
        }
    }

    #[test]
    fn slower_draws_observe_each_hit_once_in_simulation_order_across_log_buckets() {
        for step in [1, 2, 3, 4, 5, 7, 10, 15, 30, 60, 255, 300] {
            let mut history = Xar::new();
            let mut clock = PlaybackClock::default();
            let mut seen = Vec::new();
            for tick in 1..=600 {
                if tick % 3 == 1 {
                    for _ in 0..2 {
                        history.push(event(tick, history.len() as i32));
                    }
                }
                if tick % step == 0 || tick == 600 {
                    let sample = clock.sample(tick, 0);
                    seen.extend(pending(&history, tick, &sample).map(|e| e.scene_prop_idx));
                    assert_eq!(pending(&history, tick, &clock.sample(tick, 0)).count(), 0);
                }
            }
            assert_eq!(seen, (0..400).collect::<Vec<_>>(), "step {step}");
        }
    }

    #[test]
    fn a_load_or_discontinuity_does_not_replay_the_previous_fight() {
        let mut log = Xar::new();
        for t in [7, 8, 9, 309, 310, 311] {
            log.push(event(t, t as i32));
        }
        let mut clock = PlaybackClock::default();
        let mut ids = |tick, loads| {
            pending(&log, tick, &clock.sample(tick, loads))
                .map(|e| e.scene_prop_idx)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(310, 0), [310]);
        assert_eq!(ids(8, 0), [8]);
        assert_eq!(ids(309, 0), [309]);
        assert_eq!(ids(311, 1), [311]);
        assert!(ids(311, 1).is_empty());
        assert!(ids(315, 1).is_empty());
    }

    #[test]
    fn burst_positions_and_ages_match_single_steps_even_when_two_hits_share_a_tick() {
        let run = |draws: &[u32]| {
            let mut solver = ClientXpbdDebrisSolver::new(64);
            let mut last = 0;
            for &now in draws {
                let mut frame = Frame::default();
                for (tick, seed) in [(1, 73), (1, 91), (6, 20)] {
                    if tick > last && tick <= now {
                        frame.push(Burst {
                            delay: now - tick,
                            pos: Vec3::Y,
                            dir: Vec3::X,
                            ground_y: 0.,
                            kind: DestructiblePropKind::WineJar,
                            is_indoors: false,
                            seed,
                        });
                    }
                }
                let ticks = now - last;
                frame.catch_up(&mut solver, ticks);
                frame.emit_current(&mut solver);
                step_debris(&mut solver, ticks.min(1));
                last = now;
            }
            assert!(solver.has_awake());
            (solver.px, solver.py, solver.pz, solver.age_ticks)
        };
        let reference = run(&[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(run(&[2, 4, 4, 6, 8]), reference);
        assert_eq!(run(&[6, 8]), reference);
        assert_eq!(run(&[8]), reference);
    }
}
