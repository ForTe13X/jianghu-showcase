//! Present the two effect channels in source order within each fixed step.
//! The queue is produced by vfx::drain_and_spawn_vfx. It has one request per
//! high-level event. Physics cues belong to the same step as their skill.
use super::*;
use crate::frame_cues::FrameCues;
use jianghu_sim::{SimWorld, sim::SimCombatVfxEvent};

mod contacts;
mod skills;

#[derive(Clone, Copy)]
struct Origin {
    sim_time: f32,
    is_guoman: bool,
    is_indoors: bool,
    cam_pos: Vec3,
    weapon_profile: jianghu_vfx::battle_catalog::WeaponSpectralProfile,
}

pub(super) fn play(
    p: &mut SotaSyncParams,
    sim: &SimWorld,
    bridge: &mut SotaVfxBridge,
    cues: &FrameCues,
    previous: Option<u64>,
    is_guoman: bool,
) {
    let cam_pos = p.view.camera_position();
    let weapon_profile = battle_pools::hero_weapon_spectral_profile(sim);
    let mut delivered = dispatch::Counts::default();
    let mut requests = bridge.pending_requests.drain(..);
    for step in cues.steps() {
        let mut at_tick = requests.by_ref().take(step.requests.len());
        if previous.is_some_and(|prev| step.tick <= prev) {
            at_tick.for_each(drop);
            continue;
        }
        p.state.pom.begin(step.tick);
        delivered.steps += 1;
        let origin = Origin {
            sim_time: step.tick as f32 / 60.,
            is_guoman,
            is_indoors: step.indoors,
            cam_pos,
            weapon_profile,
        };
        for req in &mut at_tick {
            skills::emit(p, origin, req);
            delivered.requests += 1;
        }
        for ev in step.visuals {
            contacts::emit(p, origin, sim, ev);
            delivered.contacts += 1;
        }
    }
    p.telemetry.delivered = delivered;
    p.state.pom.begin(sim.tick);
    // Direct client requests can also be submitted while the clock is held.
    for req in requests {
        skills::emit(
            p,
            Origin {
                sim_time: sim.tick as f32 / 60.,
                is_guoman,
                is_indoors: sim.player.is_indoors,
                cam_pos,
                weapon_profile,
            },
            req,
        );
    }
}
