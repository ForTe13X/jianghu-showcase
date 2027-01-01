//! U5 paused-host regression scenarios. This synthetic driver freezes time during menus and
//! load. The client keeps advancing the world. See `combat_app` for its production path.

use super::SaveRoot;
use crate::{
    CharacterDrawerState, PendingUiIntent, SimRes as E2eSimRes,
    live_input::{self, Context as LiveInputContext, Slot},
};
use bevy::prelude::*;
use jianghu_core::{ContentRegistry, SaveSnapshot};
use jianghu_sim::SimWorld;
use std::path::PathBuf;

#[derive(Resource)]
struct E2eModalState {
    focused: bool,
    drawer: CharacterDrawerState,
    map_open: bool,
    repo_root: PathBuf,
    last_context: LiveInputContext,
    ticks_executed: u32,
    save_count: u32,
    load_count: u32,
    last_slot_error: Option<String>,
}

impl E2eModalState {
    fn new(repo_root: PathBuf) -> Self {
        Self {
            focused: true,
            drawer: CharacterDrawerState::default(),
            map_open: false,
            repo_root,
            last_context: LiveInputContext::Play,
            ticks_executed: 0,
            save_count: 0,
            load_count: 0,
            last_slot_error: None,
        }
    }
}

fn sample_live_input_and_step(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut modal: ResMut<E2eModalState>,
    mut sim_res: ResMut<E2eSimRes>,
) {
    let plain = live_input::unmodified(&keys);
    let was_drawer_open = modal.drawer.open;
    let was_map_open = modal.map_open;

    if modal.focused && plain && keys.just_pressed(KeyCode::KeyC) && !modal.map_open {
        modal.drawer.open = !modal.drawer.open;
    } else if modal.focused && plain && keys.just_pressed(KeyCode::KeyM) && !modal.drawer.open {
        modal.map_open = !modal.map_open;
    }

    let context = if was_map_open != modal.map_open {
        LiveInputContext::Blocked
    } else {
        LiveInputContext::resolve(
            modal.focused,
            modal.map_open,
            was_drawer_open,
            modal.drawer.open,
        )
    };
    modal.last_context = context;

    let sample = live_input::keyboard(
        &keys,
        context,
        &mut modal.drawer,
        PendingUiIntent::default(),
        false,
        &sim_res.0.hero_build.stash_gear,
    );
    if let Some(slot) = sample.slot {
        let outcome = slot.apply(&modal.repo_root, &mut sim_res.0);
        match outcome {
            Ok(true) => modal.load_count += 1,
            Ok(false) if matches!(slot, Slot::Save(_)) => modal.save_count += 1,
            _ => {}
        }
        modal.last_slot_error = outcome.err();
        return;
    }

    // Modal overlay or focus loss pauses simulation progression & blocks gameplay leakage.
    if context != LiveInputContext::Play {
        return;
    }

    let mut intent = sample.resolve(&sim_res.0);
    let move_x = i16::from(keys.pressed(KeyCode::KeyD)) - i16::from(keys.pressed(KeyCode::KeyA));
    let move_z = i16::from(keys.pressed(KeyCode::KeyS)) - i16::from(keys.pressed(KeyCode::KeyW));
    intent.move_x = move_x * 1000;
    intent.move_z = move_z * 1000;
    if move_x != 0 || move_z != 0 {
        intent.aim_x = intent.move_x;
        intent.aim_z = intent.move_z;
    }
    intent.trigger_held = mouse.pressed(MouseButton::Left) || mouse.just_pressed(MouseButton::Left);
    intent.guard_held = mouse.pressed(MouseButton::Right) || mouse.just_pressed(MouseButton::Right);
    sim_res.0.step(intent);
    modal.ticks_executed += 1;
}

fn build_headless_e2e_app(root: &SaveRoot) -> App {
    let mut app = App::new();
    let mut sim = SimWorld::new(42, 512, 24, &ContentRegistry::default());
    sim.set_combat_physics_v2_enabled(true);
    app.insert_resource(E2eSimRes(sim));
    app.insert_resource(E2eModalState::new(root.0.clone()));
    app.init_resource::<ButtonInput<KeyCode>>();
    app.init_resource::<ButtonInput<MouseButton>>();
    app.add_systems(Update, sample_live_input_and_step);
    app
}

fn run_frame(
    app: &mut App,
    press_keys: &[KeyCode],
    release_keys: &[KeyCode],
    press_mouse: &[MouseButton],
    release_mouse: &[MouseButton],
) {
    {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.clear();
        for &k in press_keys {
            keys.press(k);
        }
        for &k in release_keys {
            keys.release(k);
        }
    }
    {
        let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        mouse.clear();
        for &b in press_mouse {
            mouse.press(b);
        }
        for &b in release_mouse {
            mouse.release(b);
        }
    }
    app.update();
}

#[test]
fn headless_ecs_real_input_combat_v2_modal_pause_and_world_save_v2_roundtrip() {
    let tmp = SaveRoot::new();
    let mut app = build_headless_e2e_app(&tmp);

    let start_pos = {
        let sim = &app.world().resource::<E2eSimRes>().0;
        assert!(
            sim.combat_physics_snapshot().enabled,
            "combat_physics_v2 must be enabled for Wave U5 E2E"
        );
        assert_ne!(
            sim.combat_physics_snapshot().elevation_datum_hash,
            0,
            "elevation datum BLAKE3 receipt must initialize on combat_physics_v2 activation"
        );
        (sim.player.x_mm, sim.player.z_mm)
    };

    // 1. Real keyboard movement (`KeyD` + `KeyS`) + mouse left-click charge/release + right-click guard.
    for frame in 0..18 {
        if frame == 0 {
            run_frame(
                &mut app,
                &[KeyCode::KeyD, KeyCode::KeyS],
                &[],
                &[MouseButton::Left],
                &[],
            );
        } else if frame == 6 {
            run_frame(
                &mut app,
                &[KeyCode::KeyI],
                &[],
                &[MouseButton::Right],
                &[MouseButton::Left],
            );
        } else if frame == 12 {
            run_frame(&mut app, &[], &[KeyCode::KeyI], &[], &[MouseButton::Right]);
        } else {
            run_frame(&mut app, &[], &[], &[], &[]);
        }
    }
    run_frame(&mut app, &[], &[KeyCode::KeyD, KeyCode::KeyS], &[], &[]);

    let moved_pos = {
        let sim = &app.world().resource::<E2eSimRes>().0;
        assert_eq!(sim.tick, 19);
        assert!(sim.combat_physics_snapshot().enabled);
        let pos = (sim.player.x_mm, sim.player.z_mm);
        assert_ne!(pos, start_pos, "WASD input must displace player");
        pos
    };

    // 2. Modal pause via `[C]` character drawer: opening transition + held combat inputs must NOT step sim.
    run_frame(&mut app, &[KeyCode::KeyC], &[], &[MouseButton::Left], &[]);
    assert_eq!(
        app.world().resource::<E2eModalState>().last_context,
        LiveInputContext::Blocked
    );
    assert!(app.world().resource::<E2eModalState>().drawer.open);

    let paused_tick = app.world().resource::<E2eSimRes>().0.tick;
    let paused_hash = app.world().resource::<E2eSimRes>().0.state_hash();
    for _ in 0..8 {
        run_frame(&mut app, &[KeyCode::KeyW], &[KeyCode::KeyC], &[], &[]);
    }
    assert_eq!(
        app.world().resource::<E2eModalState>().last_context,
        LiveInputContext::Drawer
    );
    assert_eq!(
        app.world().resource::<E2eSimRes>().0.tick,
        paused_tick,
        "character drawer modal must pause SimWorld::step"
    );
    assert_eq!(
        app.world().resource::<E2eSimRes>().0.state_hash(),
        paused_hash
    );
    assert_eq!(
        (
            app.world().resource::<E2eSimRes>().0.player.x_mm,
            app.world().resource::<E2eSimRes>().0.player.z_mm
        ),
        moved_pos
    );

    // Dismiss `[C]` drawer and also verify `[M]` world map pauses & resumes cleanly.
    run_frame(
        &mut app,
        &[KeyCode::KeyC],
        &[KeyCode::KeyW],
        &[],
        &[MouseButton::Left],
    );
    assert!(!app.world().resource::<E2eModalState>().drawer.open);
    run_frame(&mut app, &[KeyCode::KeyM], &[KeyCode::KeyC], &[], &[]);
    assert!(app.world().resource::<E2eModalState>().map_open);
    run_frame(&mut app, &[KeyCode::KeyD], &[KeyCode::KeyM], &[], &[]);
    assert_eq!(
        app.world().resource::<E2eModalState>().last_context,
        LiveInputContext::Map
    );
    assert_eq!(app.world().resource::<E2eSimRes>().0.tick, paused_tick);
    run_frame(&mut app, &[KeyCode::KeyM], &[KeyCode::KeyD], &[], &[]);
    assert!(!app.world().resource::<E2eModalState>().map_open);
    // First post-modal frame resumes normal simulation ticks.
    run_frame(&mut app, &[], &[KeyCode::KeyM], &[], &[]);
    assert_eq!(app.world().resource::<E2eSimRes>().0.tick, paused_tick + 1);

    // 3. Real `[F5]` save -> verify WorldSaveSnapshot v2 on disk -> advance combat -> `[Ctrl+L]` restore!
    let pre_save_state = {
        let sim = &app.world().resource::<E2eSimRes>().0;
        (
            sim.tick,
            sim.player.x_mm,
            sim.player.z_mm,
            sim.player.hp,
            sim.hero_build.copper_wen,
            sim.rng.all_states(),
            sim.state_hash(),
        )
    };
    run_frame(&mut app, &[KeyCode::F5], &[], &[], &[]);
    assert_eq!(app.world().resource::<E2eModalState>().save_count, 1);
    assert!(
        app.world()
            .resource::<E2eModalState>()
            .last_slot_error
            .is_none()
    );

    let saved_snap =
        SaveSnapshot::read_from_path(&tmp.slot()).expect("slot_1.json must be readable");
    assert!(
        saved_snap.is_world_v2(),
        "[F5] must emit a WorldSaveSnapshot v2"
    );

    // Advance 16 active combat/movement ticks away from the saved state.
    for i in 0..16 {
        if i == 0 {
            run_frame(
                &mut app,
                &[KeyCode::KeyW, KeyCode::KeyA],
                &[KeyCode::F5],
                &[MouseButton::Left],
                &[],
            );
        } else {
            run_frame(&mut app, &[], &[], &[], &[]);
        }
    }
    run_frame(
        &mut app,
        &[],
        &[KeyCode::KeyW, KeyCode::KeyA],
        &[],
        &[MouseButton::Left],
    );
    assert!(app.world().resource::<E2eSimRes>().0.tick >= pre_save_state.0 + 16);
    assert_ne!(
        app.world().resource::<E2eSimRes>().0.state_hash(),
        pre_save_state.6
    );

    // The paused driver restores this snapshot without executing a tick.
    run_frame(
        &mut app,
        &[KeyCode::ControlLeft, KeyCode::KeyL],
        &[],
        &[],
        &[],
    );
    assert_eq!(app.world().resource::<E2eModalState>().load_count, 1);
    assert!(
        app.world()
            .resource::<E2eModalState>()
            .last_slot_error
            .is_none()
    );

    {
        let restored = &app.world().resource::<E2eSimRes>().0;
        assert_eq!(restored.tick, pre_save_state.0);
        assert_eq!(restored.player.x_mm, pre_save_state.1);
        assert_eq!(restored.player.z_mm, pre_save_state.2);
        assert_eq!(restored.player.hp, pre_save_state.3);
        assert_eq!(restored.hero_build.copper_wen, pre_save_state.4);
        assert_eq!(restored.rng.all_states(), pre_save_state.5);
        assert!(restored.combat_physics_snapshot().enabled);
        assert!(
            restored.combat_vfx_events().is_empty()
                && restored.acoustic_combat_events().is_empty()
                && restored.destructible_break_events().is_empty(),
            "WorldSaveSnapshot v2 load must clear transient V2 combat/audio/break events"
        );
        let re_exported = restored.export_world_save_v2();
        let saved_v2 = saved_snap.world_v2.as_ref().unwrap();
        let re_v2 = re_exported.world_v2.as_ref().unwrap();
        assert_eq!(re_v2.rng, saved_v2.rng);
        assert_eq!(re_v2.player.x_mm, saved_v2.player.x_mm);
        assert_eq!(re_v2.player.z_mm, saved_v2.player.z_mm);
        assert_eq!(re_v2.world.active_region, saved_v2.world.active_region);
    }

    // 4. Independent dual-load continuation parity: two fresh headless Bevy Apps loading the
    //    same `slot_1.json` via simulated `[Ctrl+L]` and running 12 combat frames match bit-for-bit!
    let mut load_a = build_headless_e2e_app(&tmp);
    let mut load_b = build_headless_e2e_app(&tmp);
    for target in [&mut load_a, &mut load_b] {
        run_frame(
            target,
            &[KeyCode::ControlLeft, KeyCode::KeyL],
            &[],
            &[],
            &[],
        );
        assert_eq!(target.world().resource::<E2eModalState>().load_count, 1);
    }
    assert_eq!(
        load_a.world().resource::<E2eSimRes>().0.state_hash(),
        load_b.world().resource::<E2eSimRes>().0.state_hash(),
        "two fresh ECS worlds loading the same WorldSaveSnapshot v2 must share exact StateHash"
    );
    for target in [&mut load_a, &mut load_b] {
        run_frame(
            target,
            &[KeyCode::KeyD],
            &[KeyCode::ControlLeft, KeyCode::KeyL],
            &[MouseButton::Left],
            &[],
        );
        for _ in 0..11 {
            run_frame(target, &[], &[], &[], &[]);
        }
    }
    assert_eq!(
        load_a.world().resource::<E2eSimRes>().0.state_hash(),
        load_b.world().resource::<E2eSimRes>().0.state_hash(),
        "post-load combat_physics_v2 continuation must be bit-exact across independent ECS worlds"
    );
}

#[test]
fn headless_ecs_real_input_combat_v2_replay_is_bit_exact_deterministic() {
    let run_trace = || {
        let tmp = SaveRoot::new();
        let mut app = build_headless_e2e_app(&tmp);
        run_frame(&mut app, &[KeyCode::KeyD], &[], &[MouseButton::Left], &[]);
        for _ in 0..10 {
            run_frame(&mut app, &[], &[], &[], &[]);
        }
        run_frame(
            &mut app,
            &[KeyCode::KeyU],
            &[KeyCode::KeyD],
            &[MouseButton::Right],
            &[MouseButton::Left],
        );
        for _ in 0..10 {
            run_frame(&mut app, &[], &[KeyCode::KeyU], &[], &[]);
        }
        run_frame(&mut app, &[], &[], &[], &[MouseButton::Right]);
        let sim = &app.world().resource::<E2eSimRes>().0;
        (sim.tick, sim.player.x_mm, sim.player.z_mm, sim.state_hash())
    };

    let a = run_trace();
    let b = run_trace();
    assert_eq!(
        a, b,
        "identical synthetic input traces must yield bit-exact state hashes"
    );
}
