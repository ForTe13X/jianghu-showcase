//! Presentation-only dynamics run in simulation ticks, independent of
//! repeated render passes, lens warmup, readback latency and display rate.
use super::{
    ClientXpbdDebrisSolver, SURFACE_ARC_WALKER_COUNT, SurfaceArcWalker, SurfaceFlowGraph,
    TRAIL_KNOTS, VISIBLE_ARC_TRAILS, spawn_surface_walkers, step_surface_walker,
};
use bevy::prelude::Vec3;

const DT: f32 = 1. / 60.;
// The longest directed step is 5x speed at 1 fps. Explicit overrides fit in a u8.
const MAX_FRAME_TICKS: u64 = 5 * 60;

#[derive(Default)]
pub(super) struct PlaybackClock {
    pub tick: Option<u64>,
    world_loads: u64,
}

impl PlaybackClock {
    pub fn sample(&mut self, tick: u64, world_loads: u64) -> Motion {
        if self.world_loads != world_loads {
            self.world_loads = world_loads;
            self.tick = Some(tick);
            return Motion {
                previous: None,
                ticks: 0,
                reset: true,
            };
        }
        Motion::sample(&mut self.tick, tick)
    }
}

pub(super) struct Motion {
    pub previous: Option<u64>,
    pub ticks: u32,
    pub reset: bool,
}

impl Motion {
    pub fn sample(last: &mut Option<u64>, tick: u64) -> Self {
        let previous = last.replace(tick);
        let delta = tick.checked_sub(previous.unwrap_or(0));
        let reset = previous.is_some() && delta.is_none_or(|n| n > MAX_FRAME_TICKS);
        Self {
            // At a seek discard the old event cursor. The visible world now
            // supplies the history, never a second simulation or RNG stream.
            previous: if reset { None } else { previous },
            ticks: delta.filter(|&n| n <= MAX_FRAME_TICKS).unwrap_or(0) as u32,
            reset,
        }
    }
}

pub(super) fn step_debris(solver: &mut ClientXpbdDebrisSolver, ticks: u32) -> bool {
    let mut moved = false;
    for _ in 0..ticks {
        moved |= solver.tick_settled_expiration();
        if !solver.has_awake() {
            continue;
        }
        solver.step(DT);
        moved = true;
    }
    moved
}

pub(super) struct SurfaceArcs {
    walkers: Vec<SurfaceArcWalker>,
    pub trails: [[Vec3; TRAIL_KNOTS]; VISIBLE_ARC_TRAILS],
    seeded: bool,
    stalls: u32,
}

impl SurfaceArcs {
    pub fn new(hero: &SurfaceFlowGraph, opponent: &SurfaceFlowGraph) -> Self {
        Self {
            walkers: spawn_surface_walkers(hero.nodes.len(), opponent.nodes.len()),
            trails: [[Vec3::ZERO; TRAIL_KNOTS]; VISIBLE_ARC_TRAILS],
            seeded: false,
            stalls: 0,
        }
    }

    pub fn advance(
        &mut self,
        ticks: u32,
        actors: [(&SurfaceFlowGraph, Vec3, f32); 2],
        visible: bool,
    ) -> u32 {
        for _ in 0..ticks {
            self.stalls = 0;
            for w in &mut self.walkers {
                let (graph, pos, yaw) = actors[usize::from(w.actor_slot != 0)];
                step_surface_walker(w, graph, pos, yaw, DT);
                self.stalls += u32::from(w.stalled);
            }
            if visible {
                for (i, knots) in self.trails.iter_mut().enumerate() {
                    let head =
                        self.walkers[i * (SURFACE_ARC_WALKER_COUNT / VISIBLE_ARC_TRAILS)].world_pos;
                    if !self.seeded || knots[0].distance_squared(head) > 4.0 {
                        knots.fill(head);
                    } else {
                        knots.copy_within(..TRAIL_KNOTS - 1, 1);
                        knots[0] = head;
                    }
                }
            }
            self.seeded = visible;
        }
        self.stalls
    }
}

#[cfg(test)]
mod tests {
    use super::super::{DebrisShardArchetype, build_procedural_surface_flow_graph};
    use super::*;

    #[test]
    fn held_render_passes_and_batched_ticks_leave_identical_motion() {
        let graph = build_procedural_surface_flow_graph();
        let run = |ticks: &[u64]| {
            let mut arcs = SurfaceArcs::new(&graph, &graph);
            let mut shards = ClientXpbdDebrisSolver::new(96);
            shards.emit_burst(
                Vec3::Y,
                Vec3::X,
                0.,
                DebrisShardArchetype::from_u8(0),
                8,
                73,
            );
            let mut last = None;
            for &tick in ticks {
                let step = Motion::sample(&mut last, tick);
                assert!(!step.reset);
                assert_eq!(step_debris(&mut shards, step.ticks), step.ticks > 0);
                arcs.advance(
                    step.ticks,
                    [(&graph, Vec3::X, 0.25), (&graph, Vec3::Z, 0.)],
                    true,
                );
            }
            assert!(shards.has_awake());
            assert!(arcs.seeded);
            assert_ne!(arcs.trails[0][0], arcs.trails[0][TRAIL_KNOTS - 1]);
            (
                shards.px,
                shards.py,
                shards.pz,
                shards.age_ticks,
                arcs.trails,
            )
        };
        let reference = run(&[0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(reference, run(&[0, 0, 1, 1, 1, 2, 2, 3, 4, 5, 6, 6]));
        assert_eq!(reference, run(&[0, 2, 6]));
    }

    #[test]
    fn a_replaced_world_resets_playback_once_even_without_a_seek() {
        for tick in [95, 100, 102] {
            let mut clock = PlaybackClock::default();
            clock.sample(100, 0);
            let load = clock.sample(tick, 1);
            assert!(load.reset);
            assert_eq!(load.ticks, 0);
            assert!(load.previous.is_none());
            let held = clock.sample(tick, 1);
            assert!(!held.reset);
            assert_eq!(held.previous, Some(tick));
            assert_eq!(clock.sample(tick + 2, 1).ticks, 2);
            assert!(clock.sample(tick + 2, 2).reset);
        }
    }

    #[test]
    fn seeks_release_the_event_cursor_without_unbounded_catch_up() {
        let mut last = Some(900);
        for tick in [17, u64::MAX - 1000, 220] {
            let seek = Motion::sample(&mut last, tick);
            assert!(seek.reset);
            assert_eq!(seek.previous, None);
            assert_eq!(seek.ticks, 0);
            let held = Motion::sample(&mut last, tick);
            assert_eq!(held.previous, Some(tick));
            assert!(!held.reset);
            assert_eq!(held.ticks, 0);
            assert_eq!(Motion::sample(&mut last, tick + 3).ticks, 3);
        }
    }
}
