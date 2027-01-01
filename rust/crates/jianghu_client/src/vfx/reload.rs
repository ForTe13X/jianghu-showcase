//! Retire the last slot's presentations after simulation and before
//! dispatching the new step's events. Never consume a simulation queue here.

use super::{ActiveVfx, FlashPointLight, VfxAssets, trail::HeroSwordTrailState};
use crate::{
    SimRes,
    gpu_pbd_client::GpuPbdClientPulseQueue,
    particles::ParticlePool,
    sku_anim_sfx::{LiveSkuAudioCursor, SkuAnimStateCache},
    sku_vfx_cgi::{SkuCgiPropVis, SkuVfxCgiCursor, SkuVfxRingVis},
    sota_vfx::SotaVfxBridge,
};
use bevy::{ecs::system::SystemParam, prelude::*};

pub(crate) fn world_changed(sim: Res<SimRes>, mut observed: Local<u64>) -> bool {
    let current = sim.0.world_loads();
    std::mem::replace(&mut *observed, current) != current
}

/// Only transient entities belong in this query. Pooled sprites and the
/// ribbon keep their mesh, material, and entity across loads.
type Transient = Or<(
    With<ActiveVfx>,
    With<FlashPointLight>,
    With<SkuCgiPropVis>,
    With<SkuVfxRingVis>,
)>;

/// Sequence numbers and pending work are local to the loaded world.
#[derive(SystemParam)]
pub(crate) struct Playback<'w> {
    animations: ResMut<'w, SkuAnimStateCache>,
    audio: ResMut<'w, LiveSkuAudioCursor>,
    interactions: ResMut<'w, SkuVfxCgiCursor>,
    bridge: Option<ResMut<'w, SotaVfxBridge>>,
    pulses: Option<ResMut<'w, GpuPbdClientPulseQueue>>,
}

impl Playback<'_> {
    fn clear(mut self) {
        self.animations.reset();
        self.audio.last_seq = 0;
        self.interactions.last_seq = 0;
        self.interactions.last_sim_tick = 0;
        self.interactions.last_region = None;
        self.interactions.active_cgi_count = 0;
        if let Some(mut bridge) = self.bridge {
            bridge.pending_requests.clear();
        }
        if let Some(mut pulses) = self.pulses {
            pulses.wakes.clear();
            pulses.shockwaves.clear();
            pulses.chladni_pulse = 0.;
        }
    }
}

pub(crate) fn retire(
    mut commands: Commands,
    ephemeral: Query<Entity, Transient>,
    mut trails: Query<&mut HeroSwordTrailState>,
    mut assets: ResMut<VfxAssets>,
    mut particles: ResMut<ParticlePool>,
    playback: Playback,
) {
    for entity in &ephemeral {
        commands.entity(entity).try_despawn();
    }
    // New worlds can immediately reuse the same numeric effect IDs.
    for (_, entity) in assets.spawned_decals.drain() {
        commands.entity(entity).try_despawn();
    }
    for (_, entity) in assets.spawned_fields.drain() {
        commands.entity(entity).try_despawn();
    }
    for (_, (entity, ..)) in assets.spawned_pools.drain() {
        commands.entity(entity).try_despawn();
    }
    for mut trail in &mut trails {
        trail.clear();
    }
    particles.clear_for_world_load();
    playback.clear();
}
