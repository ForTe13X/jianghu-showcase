use super::*;
use crate::acoustics_3d::{Acoustics3dState, sync_acoustics_3d_readonly};
use bevy::prelude::*;
use jianghu_world::PropKind;

fn setup() -> (SimWorld, Vec<usize>) {
    let mut sim = SimWorld::new(42, 128, 32, &default());
    sim.set_combat_physics_v2_enabled(true);
    let mut jars: Vec<_> = sim
        .scene
        .props
        .iter()
        .enumerate()
        .filter(|(_, p)| p.kind == PropKind::WineJar && p.floor_level == 0)
        .map(|(i, p)| {
            (
                p.x_mm.abs_diff(sim.player.x_mm) + p.z_mm.abs_diff(sim.player.z_mm),
                i,
            )
        })
        .collect();
    jars.sort_unstable();
    let ids: Vec<_> = jars.into_iter().take(2).map(|(_, i)| i).collect();
    assert_eq!(ids.len(), 2);
    (sim, ids)
}

#[test]
fn sounds_and_visuals_keep_the_step_that_owns_them() {
    let (mut sim, jars) = setup();
    let mut cues = FrameCues::default();
    let mut expected = Vec::new();
    let mut prev = 0;
    for jar in jars.into_iter().map(Some).chain([None]) {
        sim.step(default());
        if let Some(i) = jar {
            assert!(sim.damage_prop(i, 160, 0, false));
            assert!(!sim.combat_vfx_events().is_empty());
            assert!(!sim.acoustic_combat_events().is_empty());
            assert!(sim.vfx_queue.len() > prev);
        }
        expected.push((
            sim.tick,
            prev..sim.vfx_queue.len(),
            sim.combat_vfx_events().to_vec(),
            sim.acoustic_combat_events().to_vec(),
        ));
        prev = sim.vfx_queue.len();
        cues.collect(&sim);
        cues.collect(&sim);
    }
    assert_eq!(cues.steps().count(), 3);
    for (actual, (tick, range, v, a)) in cues.steps().zip(&expected) {
        assert_eq!(actual.tick, *tick);
        assert_eq!(&actual.requests, range);
        assert_eq!(actual.visuals, v);
        assert_eq!(actual.sounds, a);
    }
    let audio_count = expected
        .iter()
        .map(|(_, _, _, a)| a.len() as u64)
        .sum::<u64>();
    let mut app = App::new();
    app.insert_resource(SimRes(sim))
        .insert_resource(cues)
        .init_resource::<Acoustics3dState>()
        .add_systems(Update, sync_acoustics_3d_readonly);
    for _ in 0..2 {
        app.update();
        let audio = app.world().resource::<Acoustics3dState>();
        assert_eq!(audio.events_ingested_total, audio_count);
        assert_eq!(audio.queue.dropped_total(), 0);
        assert_eq!(audio.last_sim_tick, 3);
    }
    app.add_systems(PreUpdate, begin_frame);
    app.update();
    assert!(app.world().resource::<FrameCues>().steps().next().is_none());
    assert_eq!(
        app.world()
            .resource::<Acoustics3dState>()
            .events_ingested_total,
        audio_count
    );
}

#[test]
fn a_same_tick_slot_swap_retires_both_channels_and_the_old_listener() {
    let (mut sim, jars) = setup();
    let save = sim.export_world_save_v2();
    let mut cues = FrameCues::default();
    sim.step(default());
    assert!(sim.damage_prop(jars[0], 160, 0, false));
    cues.collect(&sim);
    assert!(!cues.visuals().is_empty());
    let mut app = App::new();
    app.insert_resource(SimRes(sim))
        .insert_resource(cues)
        .init_resource::<Acoustics3dState>()
        .add_systems(Update, sync_acoustics_3d_readonly);
    app.update();
    assert!(
        app.world()
            .resource::<Acoustics3dState>()
            .events_ingested_total
            > 0
    );
    let world = app.world_mut();
    world.resource_scope(|w, mut sim: Mut<SimRes>| {
        sim.0.apply_world_save_v2(&save).unwrap();
        sim.0.step(default());
        assert!(sim.0.damage_prop(jars[1], 160, 0, false));
        let mut cues = w.resource_mut::<FrameCues>();
        cues.collect(&sim.0);
        assert_eq!(sim.0.tick, 1);
        assert_eq!(cues.steps().count(), 1);
        let only = cues.steps().next().unwrap();
        assert_eq!(only.requests, 0..sim.0.vfx_queue.len());
        assert_eq!(only.sounds, sim.0.acoustic_combat_events());
        assert_eq!(only.visuals, sim.0.combat_vfx_events());
    });
    app.update();
    let count = app
        .world()
        .resource::<SimRes>()
        .0
        .acoustic_combat_events()
        .len();
    assert!(count > 0);
    assert_eq!(
        app.world()
            .resource::<Acoustics3dState>()
            .events_ingested_total,
        count as u64
    );
}
