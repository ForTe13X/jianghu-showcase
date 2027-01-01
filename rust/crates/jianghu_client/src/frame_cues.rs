//! One draw can contain several fixed steps. Keep the output of each step
//! until the visual and acoustic readers have both had a chance to use it.
//! Reuse storage at the next draw. Nothing here is saved or replayed.

use crate::{SimRes, acoustics_3d::AcousticVenueKind};
use bevy::prelude::{Res, ResMut, Resource};
use jianghu_sim::{
    SimWorld,
    sim::{SimAcousticCombatEvent, SimCombatVfxEvent},
};
use std::ops::Range;

#[cfg(test)]
mod tests;

#[derive(Resource, Default)]
pub(crate) struct FrameCues {
    loads: u64,
    tick: u64,
    visuals: Vec<SimCombatVfxEvent>,
    sounds: Vec<SimAcousticCombatEvent>,
    steps: Vec<Boundary>,
}

// Each channel is contiguous. Record offsets, even on silent steps, so the
// sound queue drains at the same rate and earlier flashes age correctly.
struct Boundary {
    tick: u64,
    listener_mm: [i32; 2],
    venue: AcousticVenueKind,
    indoors: bool,
    requests: usize,
    visuals: usize,
    sounds: usize,
}

pub(crate) struct Step<'a> {
    pub tick: u64,
    pub listener_mm: [i32; 2],
    pub venue: AcousticVenueKind,
    pub indoors: bool,
    pub requests: Range<usize>,
    pub visuals: &'a [SimCombatVfxEvent],
    pub sounds: &'a [SimAcousticCombatEvent],
}

/// Run once before any input, including on a camera warmup or readback hold.
pub(crate) fn begin_frame(sim: Res<SimRes>, mut cues: ResMut<FrameCues>) {
    cues.clear(sim.0.world_loads());
    cues.tick = sim.0.tick;
}

impl FrameCues {
    fn clear(&mut self, loads: u64) {
        self.loads = loads;
        self.visuals.clear();
        self.sounds.clear();
        self.steps.clear();
    }

    /// Observe before another fixed step could replace the current slices.
    /// The final dispatch also calls this for single-step story and spec input.
    pub fn collect(&mut self, world: &SimWorld) {
        if self.loads != world.world_loads() || world.tick < self.tick {
            // A slot import may replace the world even at the same tick.
            self.clear(world.world_loads());
        } else if world.tick == self.tick {
            return;
        }
        self.tick = world.tick;
        self.visuals.extend_from_slice(world.combat_vfx_events());
        self.sounds
            .extend_from_slice(world.acoustic_combat_events());
        self.steps.push(Boundary {
            tick: world.tick,
            listener_mm: [world.player.x_mm, world.player.z_mm],
            venue: AcousticVenueKind::at_player(world),
            indoors: world.player.is_indoors,
            // The high-level queue only appends until visual dispatch.
            requests: world.vfx_queue.len(),
            visuals: self.visuals.len(),
            sounds: self.sounds.len(),
        });
    }

    pub fn visuals(&self) -> &[SimCombatVfxEvent] {
        &self.visuals
    }

    pub fn steps(&self) -> impl Iterator<Item = Step<'_>> {
        let (mut requests, mut visuals, mut sounds) = (0, 0, 0);
        self.steps.iter().map(move |s| {
            let step = Step {
                tick: s.tick,
                listener_mm: s.listener_mm,
                venue: s.venue,
                indoors: s.indoors,
                requests: requests..s.requests,
                visuals: &self.visuals[visuals..s.visuals],
                sounds: &self.sounds[sounds..s.sounds],
            };
            (requests, visuals, sounds) = (s.requests, s.visuals, s.sounds);
            step
        })
    }
}
