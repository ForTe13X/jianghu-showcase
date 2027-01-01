//! Evidence for a draw. Keep the inputs separate from the consumer counters.
//! A dispatched cue may share an effect, be occluded, or fall outside the lens.
use super::*;
use crate::{acoustics_3d::Acoustics3dState, frame_cues::FrameCues};
use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub(super) struct Counts {
    pub steps: usize,
    pub requests: usize,
    pub contacts: usize,
}

#[derive(Serialize)]
pub(crate) struct DispatchSample {
    queued: Counts,
    delivered: Counts,
    sounds: usize,
    audio_tick: u64,
    ingested_total: u64,
    ribbons: usize,
    reported: u32,
    mismatched: usize,
}

#[derive(SystemParam)]
pub(crate) struct DispatchView<'w, 's> {
    sim: Res<'w, SimRes>,
    cues: Option<Res<'w, FrameCues>>,
    audio: Option<Res<'w, Acoustics3dState>>,
    telemetry: Option<Res<'w, SotaVfxTelemetry>>,
    materials: Option<Res<'w, Assets<WuxiaMaskedWpoMaterial>>>,
    ribbons: Query<
        'w,
        's,
        (
            &'static SotaTransientWpo,
            Option<&'static MeshMaterial3d<WuxiaMaskedWpoMaterial>>,
        ),
    >,
}

impl DispatchView<'_, '_> {
    pub(crate) fn sample(&self) -> Option<DispatchSample> {
        let audio = self.audio.as_deref()?;
        let telemetry = self.telemetry.as_deref()?;
        let materials = self.materials.as_deref()?;
        let mut queued = Counts::default();
        let mut sounds = 0;
        for step in self.cues.as_deref()?.steps() {
            queued.steps += 1;
            queued.contacts += step.visuals.len();
            queued.requests += step.requests.len();
            sounds += step.sounds.len();
        }
        let now = self.sim.0.tick as f32 / 60.;
        let (mut ribbons, mut mismatched) = (0, 0);
        for (ribbon, bound) in &self.ribbons {
            ribbons += 1;
            let age = now - ribbon.spawn_time_s;
            let current = bound
                .filter(|b| b.0 == ribbon.mat_handle)
                .and_then(|b| materials.get(&b.0))
                .is_some_and(|m| m.fx.wpo_params.w == now);
            if !current || !(0.0..ribbon.lifetime_s).contains(&age) {
                mismatched += 1;
            }
        }
        Some(DispatchSample {
            queued,
            delivered: telemetry.delivered,
            sounds,
            audio_tick: audio.last_sim_tick,
            ingested_total: audio.events_ingested_total,
            ribbons,
            reported: telemetry.masked_wpo_active,
            mismatched,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::SystemState;

    #[test]
    fn capture_distinguishes_queued_cues_from_delivery_and_bound_materials() {
        let mut sim = jianghu_sim::SimWorld::new(42, 128, 32, &default());
        let mut cues = FrameCues::default();
        for tick in [59, 60] {
            sim.tick = tick;
            cues.collect(&sim);
        }
        let mut world = World::new();
        world.insert_resource(SimRes(sim));
        world.insert_resource(cues);
        world.init_resource::<SotaVfxTelemetry>();
        world.init_resource::<Acoustics3dState>();
        let mut materials = Assets::default();
        let mat_handle = materials.add(WuxiaMaskedWpoMaterial {
            fx: default(),
            flow_tex: default(),
            caustics_tex: default(),
            flipbook_tex: default(),
            alpha_mode: AlphaMode::Mask(0.5),
        });
        world.insert_resource(materials);
        let entity = world
            .spawn((
                MeshMaterial3d(mat_handle.clone()),
                SotaTransientWpo {
                    spawn_time_s: 0.5,
                    lifetime_s: 1.,
                    mat_handle: mat_handle.clone(),
                    behavior: SotaTransientBehavior::WaterSplashRing {
                        origin: Vec3::ZERO,
                        start_scale: 1.,
                        end_scale: 2.,
                    },
                },
            ))
            .id();
        let mut view = SystemState::<DispatchView>::new(&mut world);
        let mut sample = |world: &World| view.get(world).unwrap().sample().unwrap();
        let first = sample(&world);
        assert_eq!((first.queued.steps, first.delivered.steps), (2, 0));
        assert_eq!((first.ribbons, first.reported, first.mismatched), (1, 0, 1));
        world
            .resource_mut::<Assets<WuxiaMaskedWpoMaterial>>()
            .get_mut(&mat_handle)
            .unwrap()
            .fx
            .wpo_params
            .w = 1.;
        assert_eq!(sample(&world).mismatched, 0);
        world
            .entity_mut(entity)
            .remove::<MeshMaterial3d<WuxiaMaskedWpoMaterial>>();
        assert_eq!(sample(&world).mismatched, 1);
        world.despawn(entity);
        assert_eq!(sample(&world).ribbons, 0);
    }
}
