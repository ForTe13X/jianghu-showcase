//! Headless regression rig. Only the three production input systems run. No plugins,
//! task executors, audio devices, graphics contexts or live slot paths are needed.

use super::*;
use crate::{
    ActiveUiLocale, CameraMode, CameraRig, CinemaScopeState, ContentRegistry, FrameSimDelta,
    HudDebugState, LaunchConfig, M35OverlayState, MouseWheel, PerfCounter, PrimaryWindow, QuickBar,
    SimRes, TimeOfDay, WorldMapState, anatomy_hud::SongAnatomyHudState,
    handle_character_drawer_clicks, handle_world_map_input, step_interactive_live,
};
use bevy::prelude::*;
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

#[path = "live_input_tests/arcade.rs"]
mod arcade;
#[path = "live_input_tests/combat_app.rs"]
mod combat_app;
#[path = "live_input_tests/interactive_gameplay_e2e.rs"]
mod interactive_gameplay_e2e;

const TICK: u64 = 16_666_667;

#[test]
fn linan_walk_to_pier_and_press_v_once_across_catch_up_ticks() {
    use jianghu_world::{WorldRegionId, linan};
    let mut live = Client::new();
    live.world
        .resource_mut::<SimRes>()
        .0
        .travel_to_region(WorldRegionId::LinanWestLake);
    // Align the test camera with the causeway, then use real keyboard samples.
    let offset = crate::CAMERA_OFFSET;
    live.world.resource_mut::<CameraRig>().orbit_rad = -offset.x.atan2(offset.z);
    for _ in 0..160 {
        if live
            .sim()
            .nearby_interact_prompt()
            .is_some_and(|(_, label)| label.contains("登船"))
        {
            break;
        }
        live.frame(TICK, &[KeyCode::KeyA]);
    }
    assert!(
        live.sim()
            .nearby_interact_prompt()
            .unwrap()
            .1
            .contains("登船")
    );
    live.frame(TICK * 3, &[KeyCode::KeyV]);
    assert!(live.sim().festivals.west_pier.walking());
    assert_eq!(live.sim().festivals.boat_ride.boarded_boat_idx, None);
    live.frame(TICK, &[]);
    live.frame(TICK * 3, &[KeyCode::KeyV]);
    for _ in 0..80 {
        if !live.sim().festivals.west_pier.engaged() {
            break;
        }
        live.frame(TICK, &[]);
    }
    assert_eq!(live.sim().festivals.boat_ride.rides_completed, 0);
    assert!(!live.sim().festivals.west_pier.engaged());
    live.frame(TICK, &[]);
    live.frame(TICK * 3, &[KeyCode::KeyV]);
    for _ in 0..450 {
        if live.sim().festivals.boat_ride.boarded_boat_idx.is_some() {
            break;
        }
        live.frame(TICK, &[]);
    }
    assert_eq!(live.sim().festivals.boat_ride.boarded_boat_idx, Some(0));
    assert!(
        live.sim()
            .nearby_interact_prompt()
            .unwrap()
            .1
            .contains("返渡")
    );
    live.frame(TICK * 3, &[KeyCode::KeyV]);
    // [F5] writes a v2 full-world snapshot, while legacy v1 character imports on a moving deck
    // still preserve the ship's clock and the player's return request.
    use jianghu_sim::festivals::WestPier;
    live.frame(TICK, &[KeyCode::F5]);
    let saved_v2 = SaveSnapshot::read_from_path(&live.slot()).unwrap();
    assert!(saved_v2.is_world_v2());
    // Write a legacy v1 snapshot into the slot to verify backward-compatible v1 load on deck.
    let saved = live.sim().export_save_snapshot();
    saved.write_to_path(&live.slot()).unwrap();
    let berth = (live.sim().player.x_mm, live.sim().player.z_mm);
    for _ in 0..176 {
        live.frame(TICK, &[]);
    }
    live.frame(TICK, &[KeyCode::KeyC]);
    let tick = live.sim().tick;
    assert!(tick > saved.tick + 160);
    let WestPier::Sailing {
        elapsed,
        return_requested: true,
    } = live.sim().festivals.west_pier
    else {
        panic!("expected a reserved return")
    };
    live.frame(TICK, &[KeyCode::ControlLeft, KeyCode::KeyL]);
    assert_eq!(live.sim().tick, tick + 1);
    assert!(live.sim().log.iter().any(|e| e.text.contains("已读入角色")));
    assert_eq!(
        live.sim().festivals.west_pier,
        WestPier::Sailing {
            elapsed: elapsed + 1,
            return_requested: true
        }
    );
    assert_ne!((live.sim().player.x_mm, live.sim().player.z_mm), berth);
    live.frame(TICK, &[KeyCode::KeyC]);
    for _ in 0..1150 {
        if !live.sim().festivals.west_pier.engaged() {
            break;
        }
        live.frame(TICK, &[]);
    }
    let w = live.sim();
    assert_eq!(w.festivals.boat_ride.boarded_boat_idx, None);
    assert_eq!(w.festivals.boat_ride.rides_completed, 1);
    assert_eq!(
        (w.player.x_mm, w.player.z_mm),
        (linan::PIER_X, linan::RETURN_Z)
    );
}
#[test]
fn qinghe_live_keyboard_focus_camera_and_character_slot_follow_one_sale() {
    use KeyCode::*;
    use jianghu_sim::sim::confection::{GIVE_TICK, Sale};
    use jianghu_world::qinghe as shop;
    let mut live = Client::new();
    let offset = crate::CAMERA_OFFSET;
    {
        let mut rig = live.world.resource_mut::<CameraRig>();
        rig.orbit_rad = -offset.x.atan2(offset.z);
        rig.target_orbit_rad = rig.orbit_rad;
    }
    let initial = live.sim().hero_build.copper_wen;
    let alive = live.sim().player.hp;
    for _ in 0..32 {
        if live.sim().player.z_mm >= shop::STREET_Z {
            break;
        }
        live.frame(TICK, &[KeyS]);
    }
    for _ in 0..320 {
        if live.sim().player.x_mm >= shop::X - 850 {
            break;
        }
        live.frame(TICK, &[KeyD]);
    }
    for _ in 0..48 {
        if live.sim().player.z_mm <= 6_425 {
            break;
        }
        live.frame(TICK, &[KeyW]);
    }
    live.frame(TICK, &[]);
    let p = &live.sim().player;
    assert_eq!(p.hp, alive);
    assert!(live.sim().in_shop_front(), "{} {}", p.x_mm, p.z_mm);
    // Zero-tick queued edge, then three updates. Quoting never bills.
    live.frame(0, &[KeyV]);
    assert_eq!(live.sim().counter.phase, Sale::Ready);
    live.frame(50_000_000, &[]);
    assert_eq!(live.sim().counter.phase, Sale::Quote);
    assert_eq!(live.sim().hero_build.copper_wen, initial);
    assert!(live.world.resource::<CameraRig>().archviz_pose.is_none());
    live.frame(TICK, &[F9]);
    assert!(live.world.resource::<CameraRig>().archviz_pose.is_some());
    live.frame(TICK, &[F10]);
    assert!(live.world.resource::<CameraRig>().archviz_pose.is_none());
    for _ in 0..37 {
        live.frame(TICK, &[]);
    }
    assert!(live.world.resource::<CameraRig>().archviz_pose.is_none());
    live.frame(50_000_000, &[KeyV]);
    for _ in 0..205 {
        let c = live.sim().counter;
        if c.phase == Sale::Handover && c.elapsed == GIVE_TICK - 1 {
            break;
        }
        live.frame(TICK, &[]);
    }
    assert_eq!(live.sim().counter.elapsed, GIVE_TICK - 1);
    live.world.get_mut::<Window>(live.window).unwrap().focused = false;
    live.frame(50_000_000, &[KeyV]);
    assert_eq!(live.sim().counter.phase, Sale::Ready);
    assert_eq!(live.sim().hero_build.copper_wen, initial);
    live.world.get_mut::<Window>(live.window).unwrap().focused = true;
    live.frame(TICK, &[]);
    live.frame(TICK, &[KeyV]);
    assert!(live.world.resource::<CameraRig>().archviz_pose.is_some());
    for _ in 0..33 {
        live.frame(TICK, &[]);
    }
    live.frame(50_000_000, &[KeyV]);
    for _ in 0..143 {
        live.frame(TICK, &[]);
    }
    assert_eq!(live.sim().counter.phase, Sale::Thanks);
    live.frame(50_000_000, &[KeyV]);
    assert_eq!(live.sim().hero_build.copper_wen, initial - 38);
    assert_eq!(live.sim().hero_build.pantry.lotus_receipts, 1);
    live.frame(TICK, &[F5]);
    let path = live.slot();
    let saved = SaveSnapshot::read_from_path(&path).unwrap();
    assert_eq!(saved.hero_build.pantry.lotus_receipts, 1);
    for _ in 0..155 {
        live.frame(TICK, &[]);
    }
    assert!(!live.world.resource::<CameraMode>().is_archviz());
    assert!(live.world.resource::<CameraRig>().archviz_pose.is_none());
    live.frame(TICK, &[KeyV]);
    assert!(
        live.sim()
            .counter_prompt()
            .is_some_and(|(_, s)| s.contains("照上回"))
    );
    live.frame(TICK, &[KeyC]);
    live.frame(TICK, &[ControlLeft, KeyL]);
    assert_eq!(live.sim().counter.phase, Sale::Ready);
    assert_eq!(live.sim().hero_build.copper_wen, initial - 38);
    assert_eq!(live.sim().hero_build.pantry.lotus_receipts, 1);
    let legacy_v1 = live.sim().export_save_snapshot();
    let mut old = serde_json::to_value(&legacy_v1).unwrap();
    let pantry = old["hero_build"]["pantry"].as_object_mut().unwrap();
    assert!(pantry.remove("lotus_receipts").is_some());
    fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
    let migrated = SaveSnapshot::read_from_path(&path).unwrap();
    assert!(!migrated.is_world_v2());
    assert_eq!(migrated.hero_build.pantry.lotus_receipts, 0);
    assert_eq!(migrated.hero_build.copper_wen, initial - 38);
    live.frame(TICK, &[]);
    live.frame(TICK, &[ControlLeft, KeyL]);
    assert!(live.sim().log.iter().any(|e| e.text.contains("铺印早于")));
    assert_eq!(live.sim().hero_build.pantry.lotus_receipts, 1);
    assert_eq!(SaveSnapshot::read_from_path(&path).unwrap(), migrated);
    live.frame(TICK, &[F5]);
    let saved_again = SaveSnapshot::read_from_path(&path).unwrap();
    assert!(saved_again.is_world_v2());
    assert_eq!(saved_again.hero_build.pantry.lotus_receipts, 1);
}

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct SaveRoot(PathBuf);

impl SaveRoot {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "jianghu-input-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).expect("each test must own a new empty folder");
        Self(root)
    }

    fn saves(&self) -> PathBuf {
        self.0.join("rust/saves")
    }

    fn slot(&self) -> PathBuf {
        self.saves().join("slot_1.json")
    }
}

impl Drop for SaveRoot {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.slot());
        let _ = fs::remove_file(self.slot().with_extension("json.pending"));
        let _ = fs::remove_file(self.0.join("options.json"));
        let _ = fs::remove_dir(self.saves());
        let _ = fs::remove_dir(self.0.join("rust"));
        let _ = fs::remove_dir(&self.0);
    }
}

struct Client {
    world: World,
    root: SaveRoot,
    pad: Entity,
    window: Entity,
}

impl Client {
    fn new() -> Self {
        let mut world = World::new();
        let root = SaveRoot::new();
        let (pad, window) = Self::install(&mut world, &root);
        Self {
            world,
            root,
            pad,
            window,
        }
    }

    fn install(world: &mut World, root: &SaveRoot) -> (Entity, Entity) {
        let mut cfg = LaunchConfig::parse();
        cfg.repo_root = root.0.clone();
        let sim = SimWorld::new(42, 512, 24, &ContentRegistry::default());
        world.insert_resource(M35OverlayState {
            active_plate: None,
            cg_alpha: 0.0,
            archviz_mode: false,
            controller_badge: None,
            archviz_report: jianghu_world::audit_interior_archviz(&sim.scene),
        });
        world.insert_resource(cfg);
        world.insert_resource(SimRes(sim));
        world.insert_resource(CameraRig::new(Vec3::ZERO));
        world.init_resource::<Time>();
        world.init_resource::<TimeOfDay>();
        world.init_resource::<Messages<MouseWheel>>();
        world.init_resource::<ButtonInput<KeyCode>>();
        world.init_resource::<ButtonInput<MouseButton>>();
        world.init_resource::<PendingUiIntent>();
        world.init_resource::<crate::hud::Feedback>();
        world.init_resource::<CharacterDrawerState>();
        world.init_resource::<WorldMapState>();
        world.init_resource::<HudDebugState>();
        world.init_resource::<CameraMode>();
        world.init_resource::<CinemaScopeState>();
        world.init_resource::<FrameSimDelta>();
        world.init_resource::<crate::frame_cues::FrameCues>();
        world.init_resource::<PerfCounter>();
        world.init_resource::<QuickBar>();
        world.init_resource::<ActiveUiLocale>();
        world.init_resource::<SongAnatomyHudState>();
        let window = world
            .spawn((
                Window {
                    focused: true,
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        let pad = world.spawn(Gamepad::default()).id();
        (pad, window)
    }

    fn frame(&mut self, ns: u64, keys: &[KeyCode]) {
        let w = &mut self.world;
        let mut input = w.resource_mut::<ButtonInput<KeyCode>>();
        input.reset_all();
        for &key in keys {
            input.press(key);
        }
        self.advance(ns);
    }

    fn advance(&mut self, ns: u64) {
        let w = &mut self.world;
        w.resource_mut::<Time>()
            .advance_by(Duration::from_nanos(ns));
        w.run_system_cached(handle_world_map_input).unwrap();
        w.run_system_cached(handle_character_drawer_clicks).unwrap();
        w.run_system_cached(crate::frame_cues::begin_frame).unwrap();
        w.run_system_cached(step_interactive_live).unwrap();
        w.resource_mut::<ButtonInput<MouseButton>>().clear();
        w.get_mut::<Gamepad>(self.pad)
            .unwrap()
            .digital_mut()
            .clear();
    }

    fn sim(&self) -> &SimWorld {
        &self.world.resource::<SimRes>().0
    }

    fn slot(&self) -> PathBuf {
        self.root.slot()
    }

    fn same_as(&self, other: &Self) {
        let (a, b) = (self.sim(), other.sim());
        assert_eq!(a.state_hash(), b.state_hash());
        assert_eq!(a.export_save_snapshot(), b.export_save_snapshot());
        assert_eq!(a.rng.all_states(), b.rng.all_states());
        assert_eq!(a.deck.active_page, b.deck.active_page);
        assert_eq!(a.deck.active_slot, b.deck.active_slot);
        assert_eq!(a.deck.charging, b.deck.charging);
        assert_eq!(a.deck.charge_ticks, b.deck.charge_ticks);
        assert_eq!(a.deck.cooldowns, b.deck.cooldowns);
        assert_eq!(a.menpai_cd_ticks, b.menpai_cd_ticks);
        assert_eq!(a.active_tomb.run_counts, b.active_tomb.run_counts);
    }
}

#[test]
fn camera_cycle_never_imports_a_divergent_slot_and_save_does_not_change_festival() {
    use KeyCode::*;
    let mut live = Client::new();
    let mut idle = Client::new();
    let mut foreign = live.sim().export_save_snapshot();
    foreign.player_kills = 999;
    foreign.hero_build.copper_wen = 123_456;
    foreign.write_to_path(&live.slot()).unwrap();
    for (active, clean) in [(true, false), (true, true), (false, false)] {
        live.frame(TICK, &[F9]);
        idle.frame(TICK, &[]);
        let mode = live.world.resource::<CinemaScopeState>();
        assert_eq!((mode.active, mode.hud_clean), (active, clean));
        live.same_as(&idle);
        assert_eq!(live.sim().log.len(), idle.sim().log.len());
    }
    assert_eq!(SaveSnapshot::read_from_path(&live.slot()).unwrap(), foreign);
    let expected = live.sim().export_world_save_v2();
    live.frame(0, &[F5]);
    live.frame(50_000_000, &[]);
    idle.frame(50_000_000, &[]);
    assert_eq!(
        SaveSnapshot::read_from_path(&live.slot()).unwrap(),
        expected
    );
    assert_eq!(
        live.sim()
            .log
            .iter()
            .filter(|e| e.text.contains("已存角色"))
            .count(),
        1
    );
    live.same_as(&idle);

    // Live [Ctrl+L] works directly during Play without needing to open [C] Drawer first,
    // supporting both legacy v1 imports and v2 full-world snapshots.
    foreign.write_to_path(&live.slot()).unwrap();
    live.frame(TICK, &[ControlLeft, KeyL]);
    assert_eq!(live.sim().player.kills, 999);
    assert_eq!(live.sim().hero_build.copper_wen, 123_456);
    assert!(live.sim().tick > foreign.tick);
    // Loading inside [C] Drawer also remains supported.
    let mut drawer_v1 = foreign.clone();
    drawer_v1.player_kills = 777;
    drawer_v1.write_to_path(&live.slot()).unwrap();
    live.frame(TICK, &[KeyC]);
    live.frame(TICK, &[ControlRight, KeyL]);
    assert_eq!(live.sim().player.kills, 777);
}

#[test]
fn corrupt_foreign_or_busy_slots_are_preserved() {
    use KeyCode::*;
    let mut live = Client::new();
    let mut idle = Client::new();
    live.frame(TICK, &[KeyC]);
    idle.frame(TICK, &[]);
    let path = live.slot();
    let original = live.sim().export_save_snapshot();
    original.write_to_path(&path).unwrap();
    let staging = path.with_extension("json.pending");
    fs::write(&staging, b"another writer").unwrap();
    live.frame(TICK, &[F5]);
    idle.frame(TICK, &[]);
    assert_eq!(fs::read(&staging).unwrap(), b"another writer");
    assert_eq!(SaveSnapshot::read_from_path(&path).unwrap(), original);
    fs::remove_file(&staging).unwrap();
    let mut wrong_seed = original.clone();
    wrong_seed.world_seed += 1;
    wrong_seed.player_kills = 42;
    let mut invalid = original.clone();
    invalid.hero_build.gear.pop();
    for raw in [
        "{".to_owned(),
        wrong_seed.to_json_pretty().unwrap(),
        invalid.to_json_pretty().unwrap(),
    ] {
        fs::write(&path, &raw).unwrap();
        for keys in [&[ControlLeft, KeyL][..], &[F5], &[F5, ControlLeft, KeyL]] {
            live.frame(TICK, keys);
            idle.frame(TICK, &[]);
            live.same_as(&idle);
            assert_eq!(fs::read_to_string(&path).unwrap(), raw);
        }
    }
    fs::remove_file(&path).unwrap();
    live.frame(TICK, &[ControlLeft, KeyL]);
    assert!(live.sim().log.iter().any(|e| e.text.contains("为空")));
    assert!(!path.exists());
}

#[test]
fn street_order_and_drawer_reforge_have_disjoint_effects() {
    use KeyCode::*;
    let mut live = Client::new();
    let mut idle = Client::new();
    let start = live.sim().companion_squad.order as u8;
    live.frame(0, &[KeyG]);
    live.frame(50_000_000, &[]);
    idle.frame(50_000_000, &[]);
    let (a, b) = (live.sim(), idle.sim());
    assert_eq!(a.companion_squad.order as u8, (start + 1) % 4);
    assert_eq!(a.rng.all_states(), b.rng.all_states());
    assert_eq!(a.export_save_snapshot(), b.export_save_snapshot());
    assert_eq!(a.active_tomb.run_counts, b.active_tomb.run_counts);
    assert!(!a.active_tomb.active_inside);
    assert_eq!(
        (a.player.x_mm, a.player.z_mm),
        (b.player.x_mm, b.player.z_mm)
    );
    let before = a.hero_build.reforge_count;
    live.frame(TICK, &[KeyC]);
    live.frame(50_000_000, &[KeyG]);
    assert_eq!(live.sim().hero_build.reforge_count, before + 1);
    assert_eq!(live.sim().companion_squad.order as u8, (start + 1) % 4);
    live.world.resource_mut::<CharacterDrawerState>().tab = DrawerTab::Gems;
    live.frame(TICK, &[KeyG]);
    assert_eq!(live.sim().hero_build.reforge_count, before + 1);
    live.frame(TICK, &[KeyC]);
    live.frame(0, &[KeyG]);
    live.frame(0, &[KeyG]);
    live.frame(2 * TICK, &[]);
    assert_eq!(live.sim().companion_squad.order as u8, (start + 3) % 4);
}

#[test]
fn closing_a_menu_cannot_trigger_a_world_action_or_leak_a_held_button() {
    use KeyCode::*;
    let mut live = Client::new();
    let mut idle = Client::new();
    for keys in [
        &[KeyC][..],
        &[KeyE, KeyW, KeyV, KeyJ, Digit2, Space, KeyR],
        &[KeyC, KeyB, KeyG, KeyN],
        &[KeyM, KeyC],
        &[KeyW, KeyE, KeyG, KeyV, Tab, F5],
        &[Escape, KeyB, KeyG, KeyJ],
    ] {
        live.frame(TICK, keys);
        idle.frame(TICK, &[]);
        live.same_as(&idle);
    }
    assert!(!live.world.resource::<CharacterDrawerState>().open);
    assert!(!live.world.resource::<WorldMapState>().open);
    assert!(!live.slot().exists());

    live.frame(TICK, &[KeyC]);
    live.world
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    live.world
        .get_mut::<Gamepad>(live.pad)
        .unwrap()
        .digital_mut()
        .press(GamepadButton::East);
    live.frame(TICK, &[]);
    assert!(!live.world.resource::<CharacterDrawerState>().open);
    live.frame(TICK, &[]);
    assert_eq!(live.sim().deck.active_slot, idle.sim().deck.active_slot);
    assert!(!live.sim().deck.charging);
    live.world
        .resource_mut::<ButtonInput<MouseButton>>()
        .release(MouseButton::Left);
    live.frame(TICK, &[]);
    assert_eq!(live.sim().deck.cooldowns, idle.sim().deck.cooldowns);
}

#[test]
fn held_charge_cancels_on_focus_loss_even_during_hitstop() {
    let mut live = Client::new();
    live.world
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    live.frame(TICK, &[]);
    assert!(live.sim().deck.charging);
    live.world.resource_mut::<SimRes>().0.hitstop_ticks = 2;
    live.world.get_mut::<Window>(live.window).unwrap().focused = false;
    live.frame(TICK, &[KeyCode::KeyG, KeyCode::F5]);
    assert!(!live.sim().deck.charging);
    assert!(!live.slot().exists());
    live.world.get_mut::<Window>(live.window).unwrap().focused = true;
    live.frame(2 * TICK, &[]);
    assert!(!live.sim().deck.charging);
    live.world
        .resource_mut::<ButtonInput<MouseButton>>()
        .release(MouseButton::Left);
    live.frame(TICK, &[]);
    assert!(live.sim().deck.cooldowns.iter().all(|&v| v == 0));
    live.world
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    live.frame(TICK, &[]);
    assert!(live.sim().deck.charging);
}

#[test]
fn zero_one_two_three_tick_frames_and_rates_emit_the_same_commands() {
    use KeyCode::*;
    let mut one = Client::new();
    let mut two = Client::new();
    let mut half = Client::new();
    let mut stall = Client::new();
    // Each entry begins the same 100 ms interval, sampled at 60, 30 and 120 Hz.
    for key in [KeyE, KeyP, KeyG, KeyK, KeyI, KeyB] {
        for (client, frames) in [
            (&mut one, 6u64),
            (&mut two, 3),
            (&mut half, 12),
            (&mut stall, 2),
        ] {
            for i in 0..frames {
                let delta = (i + 1) * 100_000_000 / frames - i * 100_000_000 / frames;
                let keypress = [key];
                client.frame(delta, if i == 0 { &keypress } else { &[] });
            }
        }
        one.same_as(&two);
        one.same_as(&half);
        one.same_as(&stall);
    }
    assert_eq!(one.sim().tick, 36);
    assert_eq!(one.sim().deck.active_page, 1);
    assert_eq!(one.sim().deck.active_slot, 1);
    stall.frame(9_000_000_000, &[KeyE]);
    assert_eq!(stall.sim().tick, 39);
    assert_eq!(stall.sim().deck.active_page, 2);
    stall.frame(0, &[]);
    assert_eq!(stall.sim().tick, 39);
}

#[test]
fn modifiers_and_function_keys_are_exclusive() {
    use KeyCode::*;
    let mut drawer = CharacterDrawerState::default();
    let mut bind = |codes: &[KeyCode], context, anatomy| {
        let mut keys = ButtonInput::default();
        for &key in codes {
            keys.press(key);
        }
        keyboard(
            &keys,
            context,
            &mut drawer,
            PendingUiIntent::default(),
            anatomy,
            &[],
        )
        .intent
    };
    let play = Context::Play;
    let empty = PlayerIntent::default();
    for key in [F3, F5, F6, F7, F9, F10, F11, F12, KeyC, KeyM] {
        assert_eq!(bind(&[key], play, false), empty);
    }
    for (key, intent) in [
        (
            KeyB,
            PlayerIntent {
                culinary_action: Some(20),
                ..empty
            },
        ),
        (
            KeyJ,
            PlayerIntent {
                select_slot: Some(0),
                ..empty
            },
        ),
        (
            F4,
            PlayerIntent {
                cycle_weather: true,
                ..empty
            },
        ),
        (
            Backquote,
            PlayerIntent {
                cycle_festival: true,
                ..empty
            },
        ),
        (
            Minus,
            PlayerIntent {
                cast_menpai_skill: Some(8),
                ..empty
            },
        ),
        (
            Equal,
            PlayerIntent {
                cast_menpai_skill: Some(9),
                ..empty
            },
        ),
    ] {
        assert_eq!(bind(&[key], play, false), intent);
    }
    assert_eq!(
        bind(&[KeyB], Context::Drawer, false),
        PlayerIntent {
            cycle_meridian: true,
            ..empty
        }
    );
    assert_eq!(
        bind(&[ControlRight, KeyJ], play, false),
        PlayerIntent {
            bounty_action: Some(40),
            ..empty
        }
    );
    assert_eq!(
        bind(&[ControlLeft, KeyB], play, false),
        PlayerIntent {
            banquet_action: Some(20),
            ..empty
        }
    );
    for (i, key) in [
        Digit1,
        Digit2,
        Digit3,
        Digit4,
        Digit5,
        Digit6,
        Digit7,
        Digit8,
        Digit9,
        Digit0,
        Minus,
        Equal,
        BracketLeft,
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(
            bind(&[AltRight, key], play, false),
            PlayerIntent {
                trigger_activity: Some(i as u8 + 1),
                ..empty
            }
        );
        if i < 3 {
            assert_eq!(
                bind(&[ControlLeft, key], play, false),
                PlayerIntent {
                    companion_action: Some(i as u8 + 20),
                    ..empty
                }
            );
        }
    }
    assert_eq!(bind(&[AltLeft, BracketLeft], play, true), empty);
    assert_eq!(bind(&[AltLeft, F4], play, false), empty);
}

#[test]
fn salvage_targets_the_displayed_item_and_rejects_a_stale_second_request() {
    let mut live = Client::new();
    let build = &mut live
        .world
        .resource_mut::<SimRes>()
        .into_inner()
        .0
        .hero_build;
    let oldest = build.gear[0].clone();
    let newest = build.gear[1].clone();
    build.stash_gear = vec![oldest.clone(), newest];
    live.frame(TICK, &[KeyCode::KeyC]);
    live.world.resource_mut::<CharacterDrawerState>().tab = DrawerTab::Stash;
    live.frame(0, &[KeyCode::KeyX]);
    live.frame(0, &[KeyCode::KeyX]);
    live.frame(2 * TICK, &[]);
    assert_eq!(live.sim().hero_build.stash_gear, [oldest]);
    live.world
        .get_mut::<Gamepad>(live.pad)
        .unwrap()
        .digital_mut()
        .press(GamepadButton::West);
    live.frame(TICK, &[]);
    assert!(live.sim().hero_build.stash_gear.is_empty());
}

#[test]
fn hitstop_delays_an_edge_and_overflow_is_bounded() {
    let mut live = Client::new();
    live.world.resource_mut::<SimRes>().0.hitstop_ticks = 2;
    live.frame(2 * TICK, &[KeyCode::KeyE]);
    assert_eq!(live.sim().deck.active_page, 0);
    live.frame(2 * TICK, &[]);
    assert_eq!(live.sim().deck.active_page, 1);

    let mut buffer = InputBuffer::default();
    let edge = Sample {
        intent: PlayerIntent {
            page_delta: 1,
            ..default()
        },
        ..default()
    };
    for _ in 0..InputBuffer::CAPACITY {
        assert!(buffer.sample(edge, Context::Play, false));
    }
    assert!(!buffer.sample(edge, Context::Play, false));
    assert_eq!(buffer.pending.len(), InputBuffer::CAPACITY);
    buffer.sample(Sample::default(), Context::Map, false);
    assert!(buffer.pending.is_empty());
    assert!(buffer.cancel);
}

#[test]
fn hud_press_stays_captured_until_release() {
    let mut buffer = InputBuffer::default();
    let down = Sample {
        intent: PlayerIntent {
            trigger_held: true,
            ..default()
        },
        ..default()
    };
    buffer.sample(down, Context::Play, true);
    buffer.sample(down, Context::Play, false);
    assert!(!buffer.held.trigger_held);
    assert!(buffer.pending.is_empty());
    buffer.sample(Sample::default(), Context::Play, false);
    buffer.sample(down, Context::Play, false);
    assert!(buffer.held.trigger_held);
}

#[test]
fn deck_size_matches_the_protocol_and_report() {
    let pages = jianghu_sim::PAGE_COUNT;
    let label = format!("{pages}-page Offering Deck");
    let protocol = include_str!("../../../../docs/BLIND_PLAYTEST_PROTOCOL.md");
    assert!(protocol.contains(&label));
    let snapshot = jianghu_core::UnifiedProgressSnapshot::canonical();
    assert!(snapshot.to_markdown().contains(&label));
    assert!(snapshot.to_json().contains(&label));
}

#[test]
fn same_frame_mouse_tap_releases_once_and_never_sticks() {
    let mut live = Client::new();
    {
        let mut mouse = live.world.resource_mut::<ButtonInput<MouseButton>>();
        mouse.press(MouseButton::Left);
        mouse.release(MouseButton::Left);
    }
    live.frame(0, &[]);
    live.frame(TICK, &[]);
    assert!(live.sim().deck.charging);
    live.frame(TICK, &[]);
    assert!(!live.sim().deck.charging);
    assert_eq!(
        live.sim().deck.cooldowns.iter().filter(|&&n| n > 0).count(),
        1
    );
    live.frame(2 * TICK, &[]);
    assert!(!live.sim().deck.charging);
}

fn install_playback(live: &mut Client) {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .unwrap();
    let timeline = crate::spec_playback::SpecPlaybackState::from_launch(repo, None, false);
    live.world
        .insert_resource(crate::options_menu::UserOptionsState::from_options(
            jianghu_core::UserOptions::default(),
            live.root.0.join("options.json"),
        ));
    live.world.insert_resource(timeline);
}

fn playback_frame(live: &mut Client, ns: u64, keys: &[KeyCode]) {
    live.frame(ns, keys);
    live.world
        .run_system_cached(crate::spec_playback::sync_spec_hot_reload_and_playback)
        .unwrap();
}

// Select the next real cut away from the current location without applying
// it. Input/simulation and then playback run in that order on the same frame.
fn queue_away_shot(live: &mut Client, active: bool) {
    use crate::spec_playback::{SpecPlaybackMode, SpecPlaybackState};
    let home = live.sim().active_region;
    let mut p = live.world.resource_mut::<SpecPlaybackState>();
    let i = p
        .presets_cache
        .active_doc()
        .unwrap()
        .presets
        .iter()
        .position(|camera| jianghu_world::WorldRegionId::from_u8(camera.region_id) != home)
        .unwrap();
    p.mode = SpecPlaybackMode::CuratedPreset;
    p.active_preset_idx = i;
    p.active = active;
    p.was_active = active;
    if active {
        p.last_applied_preset_id = Some("prior".into());
        live.world.resource_mut::<CameraRig>().focus_override = Some(Vec2::ONE);
    }
}

#[test]
fn preview_yields_to_boarding_even_before_an_automatic_cut() {
    use crate::spec_playback::SpecPlaybackState;
    use KeyCode::*;
    use jianghu_world::WorldRegionId;
    let mut live = Client::new();
    install_playback(&mut live);
    live.world
        .resource_mut::<SimRes>()
        .0
        .travel_to_region(WorldRegionId::LinanWestLake);
    let offset = crate::CAMERA_OFFSET;
    live.world.resource_mut::<CameraRig>().orbit_rad = -offset.x.atan2(offset.z);
    for _ in 0..160 {
        if live
            .sim()
            .nearby_interact_prompt()
            .is_some_and(|(_, label)| label.contains("登船"))
        {
            break;
        }
        live.frame(TICK, &[KeyA]);
    }
    queue_away_shot(&mut live, true);
    playback_frame(&mut live, TICK, &[KeyV]);
    assert_eq!(
        live.sim().active_region,
        WorldRegionId::LinanWestLake,
        "cut stole pier"
    );
    assert!(live.sim().festivals.west_pier.walking());
    assert!(!live.world.resource::<SpecPlaybackState>().active);
    assert!(live.world.resource::<CameraRig>().focus_override.is_none());
    let before = live.sim().state_hash();
    queue_away_shot(&mut live, true);
    playback_frame(&mut live, 0, &[ControlLeft, ShiftLeft, F6]);
    assert_eq!(live.sim().state_hash(), before);
    assert!(!live.world.resource::<SpecPlaybackState>().active);
    playback_frame(&mut live, 3 * TICK, &[]);
    assert!(live.sim().festivals.west_pier.engaged());
}

fn by_pastry_counter() -> Client {
    let mut live = Client::new();
    install_playback(&mut live);
    {
        let mut sim = live.world.resource_mut::<SimRes>();
        (sim.0.player.x_mm, sim.0.player.z_mm) = jianghu_world::qinghe::CUSTOMER;
    }
    live.frame(TICK, &[]);
    live
}

#[test]
fn preview_yields_to_a_buffered_quote_before_the_first_tick() {
    use crate::spec_playback::SpecPlaybackState;
    use KeyCode::*;
    use jianghu_sim::sim::confection::Sale;
    let mut live = by_pastry_counter();
    let before = live.sim().state_hash();
    let money = live.sim().hero_build.copper_wen;
    let count = live.sim().hero_build.pantry.lotus_receipts;
    queue_away_shot(&mut live, false);
    playback_frame(&mut live, 0, &[KeyV]);
    playback_frame(&mut live, 0, &[ControlLeft, ShiftLeft, F6]);
    assert_eq!(
        live.sim().state_hash(),
        before,
        "cut stole the queued press"
    );
    assert!(!live.world.resource::<SpecPlaybackState>().active);
    playback_frame(&mut live, 50_000_000, &[]);
    assert_eq!(live.sim().counter.phase, Sale::Quote);
    assert_eq!(live.sim().hero_build.copper_wen, money);
    assert_eq!(live.sim().hero_build.pantry.lotus_receipts, count);
    playback_frame(&mut live, TICK, &[F9]);
    assert!(live.world.resource::<CameraRig>().archviz_pose.is_some());
}

#[test]
fn preview_yields_without_erasing_the_new_seller_lens() {
    use crate::spec_playback::SpecPlaybackState;
    use KeyCode::*;
    use jianghu_sim::sim::confection::Sale;
    let mut live = by_pastry_counter();
    playback_frame(&mut live, TICK, &[F9]);
    queue_away_shot(&mut live, true);
    playback_frame(&mut live, TICK, &[KeyV]);
    assert_eq!(live.sim().counter.phase, Sale::Quote);
    assert!(
        !live.world.resource::<SpecPlaybackState>().active,
        "preview ran across quote"
    );
    let rig = live.world.resource::<CameraRig>();
    assert!(rig.focus_override.is_none());
    let expected = crate::confectionery::lens::counter_pose(live.sim()).unwrap();
    assert_eq!(rig.archviz_pose.as_ref().unwrap().eye_pos, expected.eye_pos);
    playback_frame(&mut live, TICK, &[F10]);
    assert!(live.world.resource::<CameraRig>().archviz_pose.is_none());
    assert!(!live.slot().exists());
}

#[test]
fn f6_slot_selection_cannot_start_a_tour_or_abort_a_crossing() {
    use crate::spec_playback::SpecPlaybackState;
    use KeyCode::*;
    use jianghu_world::WorldRegionId;
    let mut live = Client::new();
    install_playback(&mut live);
    live.world
        .resource_mut::<SimRes>()
        .0
        .travel_to_region(WorldRegionId::LinanWestLake);
    let offset = crate::CAMERA_OFFSET;
    live.world.resource_mut::<CameraRig>().orbit_rad = -offset.x.atan2(offset.z);
    for _ in 0..160 {
        if live
            .sim()
            .nearby_interact_prompt()
            .is_some_and(|(_, label)| label.contains("登船"))
        {
            break;
        }
        live.frame(TICK, &[KeyA]);
    }
    live.frame(TICK, &[KeyV]);
    assert!(live.sim().festivals.west_pier.walking());
    let before = live.sim().state_hash();
    playback_frame(&mut live, 0, &[F6]);
    assert_eq!(live.world.resource::<CharacterDrawerState>().save_slot, 2);
    assert!(!live.world.resource::<SpecPlaybackState>().active);
    assert_eq!(live.sim().state_hash(), before);
    for keys in [
        &[ShiftLeft, F6][..],
        &[ControlLeft, F6],
        &[ControlRight, ShiftRight, F6],
    ] {
        playback_frame(&mut live, 0, keys);
        assert!(!live.world.resource::<SpecPlaybackState>().active);
        assert_eq!(live.world.resource::<CharacterDrawerState>().save_slot, 2);
        assert_eq!(live.sim().state_hash(), before);
    }
    playback_frame(&mut live, 3 * TICK, &[]);
    assert!(live.sim().festivals.west_pier.engaged());
    assert!(!live.slot().exists());
}

#[test]
fn f6_chords_leave_dismissed_menus_and_slot_requests_alone() {
    use crate::options_menu::UserOptionsState;
    use crate::spec_playback::{SpecPlaybackMode, SpecPlaybackState};
    use KeyCode::*;
    let mut live = Client::new();
    install_playback(&mut live);
    let id = live.window;
    let before = live.sim().state_hash();
    let ctrl = &[ControlLeft, F6];
    for (index, keys) in [
        &[AltLeft, F6][..],
        &[SuperRight, F6],
        &[ShiftRight, F6],
        ctrl,
        ctrl,
        ctrl,
        ctrl,
        ctrl,
    ]
    .into_iter()
    .enumerate()
    {
        match index {
            3 => live.world.get_mut::<Window>(id).unwrap().focused = false,
            4 => live.world.resource_mut::<CharacterDrawerState>().open = true,
            5 => live.world.resource_mut::<UserOptionsState>().open = true,
            6 => live.world.resource_mut::<SongAnatomyHudState>().open = true,
            7 => live.world.resource_mut::<WorldMapState>().open = true,
            _ => {}
        }
        playback_frame(&mut live, 0, keys);
        assert!(
            !live.world.resource::<SpecPlaybackState>().active,
            "chord {index}"
        );
        assert_eq!(live.world.resource::<CharacterDrawerState>().save_slot, 1);
        assert_eq!(live.sim().state_hash(), before);
        live.world.get_mut::<Window>(id).unwrap().focused = true;
        live.world.resource_mut::<CharacterDrawerState>().open = false;
        live.world.resource_mut::<UserOptionsState>().open = false;
        live.world.resource_mut::<SongAnatomyHudState>().open = false;
        live.world.resource_mut::<WorldMapState>().open = false;
    }
    playback_frame(&mut live, TICK, &[]);
    playback_frame(&mut live, 0, &[ControlRight, ShiftLeft, F6]);
    assert!(live.world.resource::<SpecPlaybackState>().active);
    assert_eq!(
        live.world.resource::<SpecPlaybackState>().mode,
        SpecPlaybackMode::CuratedPreset
    );
    live.world.resource_mut::<UserOptionsState>().open = true;
    playback_frame(&mut live, 0, ctrl);
    assert!(!live.world.resource::<SpecPlaybackState>().active);
    assert_eq!(live.world.resource::<CharacterDrawerState>().save_slot, 1);
    assert!(!live.slot().exists());
}

#[test]
fn ui_takeover_keeps_an_earlier_save_and_rejects_conflicting_slot_operations() {
    use KeyCode::*;
    let mut live = Client::new();
    let expected = live.sim().export_world_save_v2();
    live.frame(0, &[F5, KeyG]);
    live.frame(TICK, &[KeyC]);
    assert_eq!(
        SaveSnapshot::read_from_path(&live.slot()).unwrap(),
        expected
    );
    let mut different = expected;
    different.player_kills = 57;
    different.write_to_path(&live.slot()).unwrap();
    for keys in [&[F5, F6][..], &[ControlLeft, KeyL, F5]] {
        live.frame(TICK, keys);
        assert_eq!(live.world.resource::<CharacterDrawerState>().save_slot, 1);
        assert_ne!(live.sim().player.kills, different.player_kills);
        assert_eq!(
            SaveSnapshot::read_from_path(&live.slot()).unwrap(),
            different
        );
    }
    live.world.resource_mut::<PendingUiIntent>().load_snapshot = true;
    live.frame(TICK, &[]);
    assert_eq!(live.sim().player.kills, different.player_kills);
    live.frame(TICK, &[F6]);
    assert_eq!(live.world.resource::<CharacterDrawerState>().save_slot, 2);
}

#[test]
fn hud_last_real_input_sets_the_prompts_and_select_asks_once() {
    use GamepadButton::Select;
    use jianghu_sim::sim::confection::Sale;
    let mut live = Client::new();
    let shop = jianghu_world::qinghe::CUSTOMER;
    {
        let mut sim = live.world.resource_mut::<SimRes>();
        (sim.0.player.x_mm, sim.0.player.z_mm) = shop;
    }
    live.frame(TICK, &[]);
    assert!(
        !live.world.resource::<QuickBar>().pad,
        "a connected controller is idle"
    );
    live.world
        .get_mut::<Gamepad>(live.pad)
        .unwrap()
        .digital_mut()
        .press(Select);
    live.frame(3 * TICK, &[]);
    assert!(live.world.resource::<QuickBar>().pad);
    assert_eq!(live.sim().counter.phase, Sale::Quote);
    for _ in 0..15 {
        live.frame(3 * TICK, &[]);
    }
    assert_eq!(live.sim().counter.phase, Sale::Quote, "Select is an edge");
    let before = live.sim().hero_build.copper_wen;
    live.frame(TICK, &[KeyCode::KeyH]);
    assert!(live.world.resource::<QuickBar>().guide);
    assert!(
        live.world.resource::<QuickBar>().pad,
        "guide keeps the last device"
    );
    live.frame(TICK, &[KeyCode::KeyC]);
    assert!(!live.world.resource::<QuickBar>().guide);
    {
        let mut pad = live.world.get_mut::<Gamepad>(live.pad).unwrap();
        pad.digital_mut().release(Select);
        pad.digital_mut().press(Select);
    }
    live.frame(3 * TICK, &[]);
    assert_ne!(live.sim().counter.phase, Sale::Align);
    assert_eq!(live.sim().hero_build.copper_wen, before);
}

#[test]
fn hud_stick_drift_does_not_claim_keyboard_hints() {
    let mut live = Client::new();
    let axis = GamepadAxis::LeftStickX;
    for (magnitude, expected) in [(0.09, false), (0.43, true), (0., true)] {
        live.world
            .get_mut::<Gamepad>(live.pad)
            .unwrap()
            .analog_mut()
            .set(axis, magnitude);
        live.frame(TICK, &[]);
        assert_eq!(live.world.resource::<QuickBar>().pad, expected);
    }
    live.frame(TICK, &[KeyCode::Tab]);
    assert!(!live.world.resource::<QuickBar>().pad);
    live.world
        .get_mut::<Gamepad>(live.pad)
        .unwrap()
        .analog_mut()
        .set(GamepadButton::LeftTrigger2, 0.40);
    live.frame(TICK, &[]);
    assert!(live.world.resource::<QuickBar>().pad);
    live.world
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Right);
    live.frame(TICK, &[]);
    assert!(!live.world.resource::<QuickBar>().pad);
    live.frame(TICK, &[]);
    assert!(
        !live.world.resource::<QuickBar>().pad,
        "stale trigger must not steal the prompts"
    );
}

#[test]
fn drawer_buttons_route_to_the_same_world_slot_as_keyboard_commands() {
    use crate::character_ui::DrawerActionBtn;
    let mut live = Client::new();
    live.frame(TICK, &[KeyCode::KeyC]);
    live.world
        .get_mut::<Window>(live.window)
        .unwrap()
        .set_cursor_position(Some(Vec2::splat(8.)));
    let button = live
        .world
        .spawn((
            ComputedNode {
                size: Vec2::splat(80.),
                ..default()
            },
            UiGlobalTransform::default(),
        ))
        .id();
    let click = |live: &mut Client, action: DrawerActionBtn| {
        live.world.entity_mut(button).insert(action);
        live.world
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        live.frame(TICK, &[]);
        live.world
            .resource_mut::<ButtonInput<MouseButton>>()
            .release(MouseButton::Left);
        live.frame(TICK, &[]);
        assert!(!live.sim().deck.charging);
    };
    let expected = live.sim().export_world_save_v2();
    click(&mut live, DrawerActionBtn::Save);
    assert_eq!(
        SaveSnapshot::read_from_path(&live.slot()).unwrap(),
        expected
    );
    for _ in 0..8 {
        live.frame(TICK, &[]);
    }
    click(&mut live, DrawerActionBtn::Load);
    assert_eq!(live.sim().tick, expected.tick + 2);
    click(&mut live, DrawerActionBtn::Slot);
    assert_eq!(live.world.resource::<CharacterDrawerState>().save_slot, 2);
    live.frame(TICK, &[KeyCode::F6]);
    assert_eq!(live.world.resource::<CharacterDrawerState>().save_slot, 3);
    click(&mut live, DrawerActionBtn::Slot);
    assert_eq!(live.world.resource::<CharacterDrawerState>().save_slot, 1);
    assert_eq!(
        SaveSnapshot::read_from_path(&live.slot()).unwrap(),
        expected
    );
}

#[test]
fn hud_hidden_camera_control_does_not_absorb_a_tap() {
    for (visible, clean, clicked) in [
        (true, true, false),
        (false, false, false),
        (true, false, true),
    ] {
        let mut live = Client::new();
        let w = &mut live.world;
        w.resource_mut::<CinemaScopeState>().hud_clean = clean;
        w.get_mut::<Window>(live.window)
            .unwrap()
            .set_cursor_position(Some(Vec2::splat(8.)));
        w.spawn((
            crate::hud::HudViewModeBtn,
            ComputedNode {
                size: Vec2::splat(80.),
                ..default()
            },
            UiGlobalTransform::default(),
            if visible {
                InheritedVisibility::VISIBLE
            } else {
                InheritedVisibility::HIDDEN
            },
        ));
        w.resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        live.frame(TICK, &[]);
        assert_eq!(live.world.resource::<CameraMode>().is_archviz(), clicked);
        assert_eq!(live.sim().deck.charging, !clicked);
    }
}

#[test]
fn hud_dpad_cooks_the_recipe_that_was_shown_even_in_the_fourth_slot() {
    use GamepadButton::{DPadDown, LeftTrigger2};
    use jianghu_core::RecipeId;
    let mut live = Client::new();
    for i in 0..4 {
        let recipe = RecipeId::ALL[i];
        assert_eq!(live.world.resource::<QuickBar>().recipe(), recipe);
        {
            let mut sim = live.world.resource_mut::<SimRes>();
            let pantry = &mut sim.0.hero_build.pantry;
            pantry.counts.fill(0);
            let (a, b) = recipe.ingredients();
            pantry.add(a, 1);
            pantry.add(b, 1);
        }
        {
            let mut pad = live.world.get_mut::<Gamepad>(live.pad).unwrap();
            pad.digital_mut().press(LeftTrigger2);
            pad.digital_mut().press(DPadDown);
        }
        live.frame(3 * TICK, &[]);
        assert_eq!(live.sim().hero_build.pantry.dishes_cooked, i as u32 + 1);
        assert!(live.sim().hero_build.pantry.counts.iter().all(|&n| n == 0));
        live.world
            .get_mut::<Gamepad>(live.pad)
            .unwrap()
            .digital_mut()
            .release_all();
        live.frame(TICK, &[]);
        live.world
            .get_mut::<Gamepad>(live.pad)
            .unwrap()
            .digital_mut()
            .press(DPadDown);
        live.frame(TICK, &[]);
        live.world
            .get_mut::<Gamepad>(live.pad)
            .unwrap()
            .digital_mut()
            .release(DPadDown);
        live.frame(TICK, &[]);
    }
    assert_eq!(
        live.world.resource::<QuickBar>().recipe(),
        RecipeId::SteamedCarp
    );
}

#[test]
fn hud_a_pouch_gesture_never_changes_the_deck_slot() {
    use GamepadButton::{DPadDown, North};
    for separate in [false, true] {
        let mut live = Client::new();
        let initial = live.sim().deck.active_slot;
        assert_ne!(initial, 1);
        {
            let rec = live.world.resource::<QuickBar>().recipe();
            let mut sim = live.world.resource_mut::<SimRes>();
            let pantry = &mut sim.0.hero_build.pantry;
            let (a, b) = rec.ingredients();
            pantry.add(a, 1);
            pantry.add(b, 1);
        }
        live.world
            .get_mut::<Gamepad>(live.pad)
            .unwrap()
            .digital_mut()
            .press(North);
        if separate {
            live.frame(TICK, &[]);
        }
        live.world
            .get_mut::<Gamepad>(live.pad)
            .unwrap()
            .digital_mut()
            .press(DPadDown);
        live.frame(3 * TICK, &[]);
        assert_eq!(live.sim().hero_build.pantry.dishes_cooked, 1);
        live.world
            .get_mut::<Gamepad>(live.pad)
            .unwrap()
            .digital_mut()
            .release_all();
        live.frame(TICK, &[]);
        assert_eq!(live.sim().deck.active_slot, initial, "pouch changed deck");
        assert_eq!(live.sim().hero_build.pantry.dishes_cooked, 1);
    }
}

#[test]
fn hud_y_taps_choose_a_slot_but_are_cancelled_on_takeover() {
    use GamepadButton::{North, Start};
    let mut live = Client::new();
    let press = |live: &mut Client, btn| {
        live.world
            .get_mut::<Gamepad>(live.pad)
            .unwrap()
            .digital_mut()
            .press(btn)
    };
    let release = |live: &mut Client| {
        live.world
            .get_mut::<Gamepad>(live.pad)
            .unwrap()
            .digital_mut()
            .release_all()
    };
    press(&mut live, North);
    live.frame(TICK, &[]);
    press(&mut live, Start);
    live.frame(TICK, &[]);
    release(&mut live);
    live.frame(TICK, &[]);
    live.frame(TICK, &[KeyCode::Escape]);
    live.frame(TICK, &[]);
    assert_eq!(live.sim().deck.active_slot, 0);
    press(&mut live, North);
    live.frame(0, &[]);
    release(&mut live);
    live.frame(TICK, &[]);
    assert_eq!(live.sim().deck.active_slot, 1);
}

#[test]
fn hud_held_shoulders_preview_a_page_then_consume_only_one_chord() {
    use GamepadButton::{LeftTrigger, North, RightTrigger};
    let mut live = Client::new();
    let press = |live: &mut Client, btn| {
        live.world
            .get_mut::<Gamepad>(live.pad)
            .unwrap()
            .digital_mut()
            .press(btn)
    };
    let release = |live: &mut Client| {
        live.world
            .get_mut::<Gamepad>(live.pad)
            .unwrap()
            .digital_mut()
            .release_all()
    };
    let page = live.sim().deck.active_page;
    press(&mut live, RightTrigger);
    live.frame(TICK, &[]);
    assert_eq!(live.world.resource::<QuickBar>().shoulder_mod, 2);
    assert_eq!(live.sim().deck.active_page, page);
    press(&mut live, LeftTrigger);
    live.frame(2 * TICK, &[]);
    release(&mut live);
    live.frame(TICK, &[]);
    assert_eq!(
        live.sim().deck.active_page,
        page,
        "both shoulders must not turn a page"
    );
    press(&mut live, LeftTrigger);
    live.frame(TICK, &[]);
    press(&mut live, North);
    live.frame(2 * TICK, &[]);
    release(&mut live);
    live.frame(TICK, &[]);
    assert_eq!(
        (live.sim().deck.active_page, live.sim().deck.active_slot),
        (2, 1)
    );
    press(&mut live, RightTrigger);
    live.frame(TICK, &[]);
    release(&mut live);
    live.frame(TICK, &[]);
    assert_eq!(live.sim().deck.active_page, 0);
}

#[test]
fn m111_hotkey_ownership_separates_squad_story_scout_artstyle_recorder_and_modals() {
    use crate::{
        guoman_story_ui::{StoryOverlayState, handle_story_overlay_input},
        guoman_style::{ActiveArtStyle, GuomanArtStyleLibrary},
        options_menu::{UserOptionsState, handle_options_menu_input},
        playtest_recorder::{PlaytestRecorderState, sync_playtest_recorder},
    };
    use jianghu_core::{UserOptions, user_options::ArtStyleOption};

    let mut live = Client::new();
    let e_tmp = PathBuf::from(format!(
        r"E:\tmp\jianghu\m111_hotkey_test_{}",
        std::process::id()
    ));
    let _ = fs::create_dir_all(&e_tmp);
    let opts_path = e_tmp.join("user_options.json");
    let rec_path = e_tmp.join("playtest_rec.json");
    let _ = fs::remove_file(&opts_path);
    let _ = fs::remove_file(&rec_path);

    live.world.insert_resource(GuomanArtStyleLibrary::default());
    live.world
        .insert_resource(ActiveArtStyle::new(ArtStyleOption::GuomanHuijuan));
    live.world.insert_resource(StoryOverlayState::default());
    live.world.insert_resource(UserOptionsState::from_options(
        UserOptions::default(),
        opts_path.clone(),
    ));
    let mut rec_state =
        PlaytestRecorderState::from_launch(&e_tmp, None, false, jianghu_core::UiLocale::Zh);
    rec_state.output_path = rec_path.clone();
    live.world.insert_resource(rec_state);

    let step_full = |live: &mut Client, keys: &[KeyCode]| {
        let w = &mut live.world;
        {
            let mut input = w.resource_mut::<ButtonInput<KeyCode>>();
            input.reset_all();
            for &k in keys {
                input.press(k);
            }
        }
        w.resource_mut::<Time>()
            .advance_by(Duration::from_nanos(TICK));
        w.run_system_cached(handle_world_map_input).unwrap();
        w.run_system_cached(handle_character_drawer_clicks).unwrap();
        w.run_system_cached(handle_options_menu_input).unwrap();
        w.run_system_cached(handle_story_overlay_input).unwrap();
        w.run_system_cached(crate::frame_cues::begin_frame).unwrap();
        w.run_system_cached(step_interactive_live).unwrap();
        w.run_system_cached(sync_playtest_recorder).unwrap();
    };

    // 1. SYS-05: Plain [G] cycles M89 companion squad order without opening StoryOverlayState;
    //    [Ctrl+G] opens StoryOverlayState without mutating squad order.
    let order_before = live.sim().companion_squad.order;
    step_full(&mut live, &[KeyCode::KeyG]);
    assert!(
        !live.world.resource::<StoryOverlayState>().open,
        "plain [G] must not hijack gameplay into StoryOverlayState"
    );
    assert_ne!(
        live.sim().companion_squad.order,
        order_before,
        "plain [G] must reach M89 companion squad orders"
    );

    let order_after_plain_g = live.sim().companion_squad.order;
    step_full(&mut live, &[KeyCode::ControlLeft, KeyCode::KeyG]);
    assert!(
        live.world.resource::<StoryOverlayState>().open,
        "[Ctrl+G] must open StoryOverlayState"
    );
    assert_eq!(live.sim().companion_squad.order, order_after_plain_g);

    // 2. SYS-10: While StoryOverlayState is open, pressing [M] must NOT open WorldMapState.
    step_full(&mut live, &[KeyCode::KeyM]);
    assert!(
        !live.world.resource::<WorldMapState>().open,
        "[M] must respect active StoryOverlayState modal"
    );
    assert!(live.world.resource::<StoryOverlayState>().open);
    step_full(&mut live, &[KeyCode::Escape]);
    assert!(!live.world.resource::<StoryOverlayState>().open);

    // Also verify [O] Options modal blocks [M] World Map.
    step_full(&mut live, &[KeyCode::KeyO]);
    assert!(live.world.resource::<UserOptionsState>().open);
    step_full(&mut live, &[KeyCode::KeyM]);
    assert!(
        !live.world.resource::<WorldMapState>().open,
        "[M] must respect active UserOptionsState modal"
    );
    step_full(&mut live, &[KeyCode::Escape]);
    assert!(!live.world.resource::<UserOptionsState>().open);

    // 3. SYS-07: Plain [F8] triggers scout without toggling ActiveArtStyle;
    //    [Ctrl+F8] toggles ActiveArtStyle without firing scout.
    let style_before = live.world.resource::<ActiveArtStyle>().style;
    let log_before_f8 = live.sim().log.len();
    step_full(&mut live, &[KeyCode::F8]);
    assert_eq!(
        live.world.resource::<ActiveArtStyle>().style,
        style_before,
        "plain [F8] must not toggle ActiveArtStyle"
    );
    assert!(
        live.sim().log.len() > log_before_f8,
        "plain [F8] must trigger scout_pressed pulse & log"
    );

    let log_before_ctrl_f8 = live.sim().log.len();
    step_full(&mut live, &[KeyCode::ControlLeft, KeyCode::F8]);
    assert_eq!(
        live.world.resource::<ActiveArtStyle>().style,
        ArtStyleOption::SongPhotoreal,
        "[Ctrl+F8] must toggle ActiveArtStyle"
    );
    assert_eq!(
        live.sim().log.len(),
        log_before_ctrl_f8,
        "[Ctrl+F8] must NOT simultaneously fire scout_pressed"
    );

    // 4. SYS-06: [Shift+F12] toggles PlaytestRecorderState without opening [F12] Anatomy HUD;
    //    plain [F12] toggles Anatomy HUD without stopping/starting recorder.
    assert!(!live.world.resource::<SongAnatomyHudState>().open);
    assert!(!live.world.resource::<PlaytestRecorderState>().active);
    step_full(&mut live, &[KeyCode::ShiftLeft, KeyCode::F12]);
    assert!(
        live.world.resource::<PlaytestRecorderState>().active,
        "[Shift+F12] must start PlaytestRecorderState"
    );
    assert!(
        !live.world.resource::<SongAnatomyHudState>().open,
        "[Shift+F12] must NOT simultaneously open [F12] SongAnatomyHudState"
    );

    step_full(&mut live, &[KeyCode::F12]);
    assert!(
        live.world.resource::<SongAnatomyHudState>().open,
        "plain [F12] must open SongAnatomyHudState"
    );
    assert!(
        live.world.resource::<PlaytestRecorderState>().active,
        "plain [F12] must leave PlaytestRecorderState untouched"
    );

    // Stop recorder cleanly & remove scratch files on E:\tmp\jianghu
    step_full(&mut live, &[KeyCode::ShiftLeft, KeyCode::F12]);
    assert!(!live.world.resource::<PlaytestRecorderState>().active);
    let _ = fs::remove_dir_all(&e_tmp);
}

#[test]
fn live_ctrl_l_loads_world_v2_anywhere_and_ctrl_v_boards_convoy() {
    use KeyCode::*;
    use jianghu_world::WorldRegionId;

    let mut live = Client::new();
    {
        let sim = &mut live.world.resource_mut::<SimRes>().0;
        sim.travel_to_region(WorldRegionId::LinanWestLake);
        sim.day_count = 7;
        sim.solar_hour_bps = 3_400;
        sim.player.x_mm = 1_855_000;
        sim.player.z_mm = 2_206_000;
        sim.hero_build.copper_wen = 14_500;
    }
    live.frame(TICK, &[F5]);
    let saved = SaveSnapshot::read_from_path(&live.slot()).unwrap();
    assert!(saved.is_world_v2());
    let saved_coords = (live.sim().player.x_mm, live.sim().player.z_mm);

    // Move to a completely different region and spend money while drawer remains closed.
    {
        let sim = &mut live.world.resource_mut::<SimRes>().0;
        sim.travel_to_region(WorldRegionId::BianjingMetro);
        sim.day_count = 19;
        sim.hero_build.copper_wen = 100;
    }
    assert_eq!(live.sim().active_region, WorldRegionId::BianjingMetro);
    assert!(!live.world.resource::<CharacterDrawerState>().open);

    // Press [Ctrl+L] directly in Context::Play (no [C] drawer required) -> full v2 restore!
    live.frame(TICK, &[ControlLeft, KeyL]);
    assert_eq!(live.sim().active_region, WorldRegionId::LinanWestLake);
    assert_eq!(live.sim().day_count, 7);
    assert_eq!(live.sim().hero_build.copper_wen, 14_500);
    assert_eq!(
        (live.sim().player.x_mm, live.sim().player.z_mm),
        saved_coords
    );

    // Place player beside an active convoy and press [Ctrl+V] to board passage (`mode = 1`).
    {
        let sim = &mut live.world.resource_mut::<SimRes>().0;
        let c = &sim.empire_transit.convoys[0];
        let (cx, cz, anchor) = (c.local_x_mm, c.local_z_mm, c.anchor_region);
        sim.active_region = anchor;
        sim.player.x_mm = cx;
        sim.player.z_mm = cz;
    }
    let passages_before = live.sim().empire_transit.convoy_passages_taken;
    live.frame(TICK, &[ControlLeft, KeyV]);
    assert_eq!(
        live.sim().empire_transit.convoy_passages_taken,
        passages_before + 1
    );
}
