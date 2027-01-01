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
fn a_moving_listener_hears_each_bind_once_and_the_eight_loudest_impacts() {
    use crate::{
        audio_synth::{LiveAudioBank, ShowcaseAudioRecorder, contact::bind},
        capture::OffscreenCapture,
        framing::PlayView,
    };
    use bevy::audio::PlaybackSettings;
    use jianghu_sim::sim::SimAcousticEventKind;
    let (mut sim, _) = setup();
    let mut cues = FrameCues::default();
    // Four simulation steps before one draw. Camera right points down -Z.
    for tick in 1..=4 {
        sim.step(default());
        assert!(sim.acoustic_combat_events().is_empty());
        sim.player.x_mm = 1_800;
        sim.player.z_mm = if tick < 3 { 2_500 } else { -1_500 };
        for n in 0..if tick == 3 { 10 } else { 1 } {
            let mut e = bind(tick);
            e.source_id = (10 * tick + n) as u16;
            if tick == 3 {
                e.kind = SimAcousticEventKind::WallClank;
                if n < 2 {
                    e.linear_gain_bps = 200;
                    e.pos_mm[2] = -3_500;
                }
            } else if tick == 4 {
                e.direct_lpf_hz = 1_600;
            }
            cues.sounds.push(e);
        }
        cues.collect(&sim);
    }
    let original = cues.sounds.clone();
    let mut assets = Assets::<AudioSource>::default();
    let bank = LiveAudioBank::ready_for_test(&mut assets);
    let mut capture = OffscreenCapture::new_for_test(
        640,
        360,
        15,
        8,
        default(),
        default(),
        default(),
        ShowcaseAudioRecorder::new(),
    );
    capture.audio.begin_frame(0, 15, 0, 4);
    let mut app = App::new();
    app.insert_resource(SimRes(sim))
        .insert_resource(cues)
        .insert_resource(PlayView {
            rotation: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
            ..default()
        })
        .insert_resource(bank)
        .insert_resource(capture)
        .init_resource::<Acoustics3dState>()
        .add_systems(Update, sync_acoustics_3d_readonly);
    app.update();
    app.update();
    let w = app.world_mut();
    let players = w
        .query::<(&AudioPlayer, &PlaybackSettings, &Transform)>()
        .iter(w)
        .collect::<Vec<_>>();
    assert_eq!(players.len(), 10);
    assert!(
        players
            .iter()
            .all(|(p, s, _)| assets.contains(p.0.id()) && s.spatial)
    );
    assert_eq!(
        players
            .iter()
            .filter(|(_, _, p)| p.translation.x > 5.99)
            .count(),
        1
    );
    assert_eq!(
        players
            .iter()
            .filter(|(_, _, p)| p.translation.x < -5.99)
            .count(),
        9
    );
    assert_eq!(
        players
            .iter()
            .map(|(p, _, _)| p.0.id())
            .collect::<std::collections::HashSet<_>>()
            .len(),
        3
    );
    assert_eq!(w.resource::<FrameCues>().sounds, original);
    let recorded = w.resource::<OffscreenCapture>().audio.recorded_contacts();
    assert_eq!(recorded.len(), original.len());
    for (&(rel, e), mut input) in recorded.iter().zip(original) {
        assert_eq!(rel, input.tick - 1);
        input.pan_bps = if input.tick < 3 || input.pos_mm[2] < 0 {
            10_000
        } else {
            -10_000
        };
        assert_eq!(e, input);
    }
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
