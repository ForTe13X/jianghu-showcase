//! Synthetic device samples through the client's actual input systems. Drive the clock manually,
//! including frames with no simulation step. No test-side hotkey map or save implementation.

use super::*;
use KeyCode::*;

fn app(root: &SaveRoot) -> App {
    let mut app = App::new();
    Client::install(app.world_mut(), root);
    app.world_mut()
        .resource_mut::<SimRes>()
        .0
        .set_combat_physics_v2_enabled(true);
    app.add_systems(PreUpdate, crate::frame_cues::begin_frame);
    app.add_systems(
        Update,
        (
            handle_world_map_input,
            handle_character_drawer_clicks,
            step_interactive_live,
        )
            .chain(),
    );
    app
}

fn sim(app: &App) -> &SimWorld {
    &app.world().resource::<SimRes>().0
}

fn frame(app: &mut App, ns: u64, held: &[KeyCode], attack: bool) {
    let world = app.world_mut();
    world
        .resource_mut::<Time>()
        .advance_by(Duration::from_nanos(ns));
    let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
    keys.clear();
    let previous: Vec<_> = keys.get_pressed().copied().collect();
    for key in previous {
        if !held.contains(&key) {
            keys.release(key);
        }
    }
    for &key in held {
        keys.press(key);
    }
    let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
    mouse.clear();
    if attack {
        mouse.press(MouseButton::Left);
    } else {
        mouse.release(MouseButton::Left);
    }
    app.update();
}

fn assert_parity(a: &App, b: &App) {
    let (a, b) = (sim(a), sim(b));
    assert_eq!(a.tick, b.tick);
    assert_eq!(a.player.x_mm, b.player.x_mm);
    assert_eq!(a.player.z_mm, b.player.z_mm);
    assert_eq!(a.player.yaw_u16, b.player.yaw_u16);
    assert_eq!(a.state_hash(), b.state_hash());
    assert_eq!(a.rng.all_states(), b.rng.all_states());
    assert_eq!(a.deck.charging, b.deck.charging);
    assert_eq!(a.deck.charge_ticks, b.deck.charge_ticks);
    assert_eq!(a.deck.cooldowns, b.deck.cooldowns);
    assert_eq!(a.companion_squad.order as u8, b.companion_squad.order as u8);
}

#[test]
fn a_live_draw_exposes_exactly_the_steps_that_ran() {
    let root = SaveRoot::new();
    let mut live = app(&root);
    for (time, n) in [
        (0, 0),
        (TICK, 1),
        (0, 0),
        (3 * TICK, 3),
        (2 * TICK, 2),
        (0, 0),
    ] {
        let start = sim(&live).tick;
        frame(&mut live, time, &[KeyW], true);
        assert_eq!(sim(&live).tick, start + n);
        let cues = live.world().resource::<crate::frame_cues::FrameCues>();
        assert!(cues.steps().map(|s| s.tick).eq(start + 1..=start + n));
        if n == 0 {
            assert!(cues.visuals().is_empty());
        }
    }
}

#[test]
fn only_successful_world_loads_retire_the_previous_slots_effects() {
    use crate::{
        gpu_pbd_client::GpuPbdClientPulseQueue,
        particles::{ParticleEntity, ParticlePool},
        sku_anim_sfx::{LiveSkuAudioCursor, SkuAnimStateCache},
        sku_vfx_cgi::{SkuVfxCgiCursor, SkuVfxRingVis},
        sota_vfx::{SotaVfxBridge, SotaVfxRequest},
        vfx::{ActiveVfx, FlashPointLight, VfxAssets, VfxMotion, reload},
    };
    use jianghu_core::sku_fx::SkuVfxClass;
    use jianghu_sim::{SimVfxKind, SubstancePoolKind};

    let root = SaveRoot::new();
    let mut live = app(&root);
    let class = SkuVfxClass::ALL[0];
    let mut particles = ParticlePool::headless_default();
    particles.burst_for_sku_vfx(class, Vec3::ZERO, 0., 8_200);
    assert!(particles.active_count() > 0);
    live.insert_resource(particles)
        .init_resource::<VfxAssets>()
        .init_resource::<SkuAnimStateCache>()
        .init_resource::<LiveSkuAudioCursor>()
        .init_resource::<SkuVfxCgiCursor>()
        .init_resource::<GpuPbdClientPulseQueue>()
        .init_resource::<SotaVfxBridge>()
        .add_systems(
            Update,
            reload::retire
                .run_if(reload::world_changed)
                .after(step_interactive_live),
        );
    let world = live.world_mut();
    let region = world.resource::<SimRes>().0.active_region;
    let sprite = world.spawn(ParticleEntity(0)).id();
    let ring = world
        .spawn(SkuVfxRingVis {
            start_tick: 0,
            duration_ticks: 20,
            vfx_class: class,
            region,
            base_scale: 1.,
        })
        .id();
    let flash = || FlashPointLight {
        age: 0.,
        lifetime: 1.,
        peak_intensity: 1.,
    };
    let light = world.spawn(flash()).id();
    let arc = world
        .spawn(ActiveVfx {
            age: 0.,
            lifetime: 1.,
            motion: VfxMotion::FadeGhost,
        })
        .id();
    let decal = world.spawn_empty().id();
    let field = world.spawn_empty().id();
    let pool = world.spawn_empty().id();
    let old = [light, arc, ring, decal, field, pool];
    let mut assets = world.resource_mut::<VfxAssets>();
    assets.spawned_decals.insert(1, decal);
    assets.spawned_fields.insert(1, field);
    assets.spawned_pools.insert(
        1,
        (pool, SubstancePoolKind::FireSea, Handle::default(), None),
    );
    let mut audio = world.resource_mut::<LiveSkuAudioCursor>();
    audio.last_seq = 30;
    audio.total_dispatched = 5;
    world.resource_mut::<GpuPbdClientPulseQueue>().chladni_pulse = 1.;
    world
        .resource_mut::<SotaVfxBridge>()
        .pending_requests
        .push(SotaVfxRequest {
            kind: SimVfxKind::BladeArcWave,
            pos: Vec3::ZERO,
            yaw_rad: 0.,
            radius_m: 1.,
            hdr_rgb: [1.; 3],
            charge_stage: 0,
        });

    frame(&mut live, TICK, &[ControlLeft, KeyL], false); // Empty slot.
    frame(&mut live, TICK, &[], false);
    sim(&live)
        .export_save_snapshot()
        .write_to_path(&root.slot())
        .unwrap();
    frame(&mut live, TICK, &[ControlLeft, KeyL], false); // Character import.
    frame(&mut live, TICK, &[F5], false);
    assert!(
        SaveSnapshot::read_from_path(&root.slot())
            .unwrap()
            .is_world_v2()
    );
    frame(&mut live, 0, &[ControlRight, KeyL], false);
    assert_eq!(sim(&live).world_loads(), 0);
    assert!(old.iter().all(|&id| live.world().entities().contains(id)));
    assert!(live.world().resource::<ParticlePool>().active_count() > 0);

    frame(&mut live, TICK, &[], false);
    assert_eq!(sim(&live).world_loads(), 1);
    let world = live.world();
    assert!(old.iter().all(|&id| !world.entities().contains(id)));
    assert!(world.entities().contains(sprite));
    assert_eq!(world.resource::<ParticlePool>().active_count(), 0);
    assert_eq!(world.resource::<GpuPbdClientPulseQueue>().chladni_pulse, 0.);
    assert!(
        world
            .resource::<SotaVfxBridge>()
            .pending_requests
            .is_empty()
    );
    let assets = world.resource::<VfxAssets>();
    assert!(
        assets.spawned_decals.is_empty()
            && assets.spawned_fields.is_empty()
            && assets.spawned_pools.is_empty()
    );
    let audio = world.resource::<LiveSkuAudioCursor>();
    assert_eq!(audio.last_seq, 0);
    assert_eq!(audio.total_dispatched, 5);
    let new_light = live.world_mut().spawn(flash()).id();
    frame(&mut live, TICK, &[], false);
    assert!(live.world().entities().contains(new_light));
}

#[test]
fn modal_capture_cancels_unsent_combat_but_keeps_the_world_clock_running() {
    let root = SaveRoot::new();
    let (mut live, mut control) = (app(&root), app(&root));
    for toggle in [KeyC, KeyM] {
        let tick = sim(&live).tick;
        // A new press would cast on the next tick unless the UI takes ownership first.
        frame(&mut live, 0, &[KeyG], true);
        frame(&mut live, 0, &[toggle, KeyW], true);
        // Both clients open the same screen. An idle play camera still submits aim,
        // which changes the physics pose even while the player stands still.
        frame(&mut control, 0, &[toggle], false);
        assert_eq!(sim(&live).tick, tick);
        assert_eq!(
            live.world().resource::<CharacterDrawerState>().open,
            toggle == KeyC
        );
        assert_eq!(
            live.world().resource::<WorldMapState>().open,
            toggle == KeyM
        );
        for (ns, keys, held, ui) in [
            (3 * TICK, &[KeyW][..], true, &[][..]),
            (TICK, &[Escape, KeyW, F5], true, &[Escape]),
            (2 * TICK, &[], true, &[]),
            (TICK, &[], false, &[]),
        ] {
            frame(&mut live, ns, keys, held);
            frame(&mut control, ns, ui, false);
            assert_parity(&live, &control);
            assert!(!sim(&live).deck.charging);
        }
        assert_eq!(sim(&live).tick, tick + 7);
        assert!(!live.world().resource::<CharacterDrawerState>().open);
        assert!(!live.world().resource::<WorldMapState>().open);
        assert!(!root.slot().exists());
    }
    frame(&mut live, TICK, &[], true);
    assert!(sim(&live).deck.charging);
}

#[test]
fn world_slot_edges_commit_once_and_load_flushes_queued_combat() {
    let root = SaveRoot::new();
    let mut live = app(&root);
    for _ in 0..8 {
        frame(&mut live, TICK, &[KeyD], false);
    }
    let expected = sim(&live).export_world_save_v2();
    frame(&mut live, 0, &[F5], false);
    assert!(!root.slot().exists());
    frame(&mut live, 3 * TICK, &[F5], false);
    frame(&mut live, TICK, &[F5], false);
    let saved = SaveSnapshot::read_from_path(&root.slot()).unwrap();
    assert!(saved.is_world_v2());
    assert_eq!(saved, expected);
    assert_eq!(sim(&live).tick, saved.tick + 4);
    let bytes = fs::read(root.slot()).unwrap();

    {
        let mut resource = live.world_mut().resource_mut::<SimRes>();
        let active = &mut resource.0;
        let jar = active
            .scene
            .props
            .iter()
            .position(|p| p.kind == jianghu_world::PropKind::WineJar)
            .unwrap();
        assert!(active.damage_prop(jar, 100_000, 0, false));
        assert!(active.scene.props[jar].is_destroyed);
    }
    for _ in 0..16 {
        frame(&mut live, TICK, &[KeyW], false);
    }
    let before = sim(&live).tick;
    frame(&mut live, TICK, &[ControlLeft, KeyL, F5], false);
    assert_eq!(sim(&live).tick, before + 1);
    assert_eq!(sim(&live).world_loads(), 0);
    assert_eq!(sim(&live).scene.destroyed_prop_count(), 1);
    assert!(
        sim(&live)
            .log
            .iter()
            .any(|row| row.text.contains("档位操作冲突"))
    );
    assert_eq!(fs::read(root.slot()).unwrap(), bytes);
    frame(&mut live, TICK, &[], false);
    frame(&mut live, TICK, &[ControlLeft, KeyL], false);
    assert_eq!(sim(&live).tick, saved.tick + 1);
    assert_eq!(sim(&live).world_loads(), 1);
    assert_eq!(sim(&live).scene.destroyed_prop_count(), 0);

    // Two fresh worlds load on the same tick. Only one has extra zero-tick commands queued.
    let (mut direct, mut queued) = (app(&root), app(&root));
    frame(&mut direct, TICK, &[ControlLeft, KeyL], false);
    frame(&mut queued, 0, &[ControlRight, KeyL], false);
    frame(&mut queued, 0, &[KeyG], true);
    frame(&mut queued, TICK, &[], false);
    assert_eq!(sim(&direct).tick, saved.tick + 1);
    assert_parity(&live, &direct);
    assert_parity(&direct, &queued);
    for step in 0..16 {
        let keys = if step < 2 { &[][..] } else { &[KeyD][..] };
        for target in [&mut direct, &mut queued] {
            frame(target, TICK, keys, (3..12).contains(&step));
        }
        assert_parity(&direct, &queued);
    }
    assert_eq!(fs::read(root.slot()).unwrap(), bytes);
    assert!(!root.slot().with_extension("json.pending").exists());
}
