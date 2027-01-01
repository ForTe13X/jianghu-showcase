//! Load the shipped glTF scenes and run the live socket, spawner, transform,
//! ribbon and visibility systems without a window or render device.
use super::*;
use crate::{
    FrameSimDelta, SimRes,
    vfx::{WuxiaVfxMaterial, trail},
};
use bevy::world_serialization::InstanceId;
use bevy::{
    app::TaskPoolPlugin, camera::visibility::VisibilityPlugin, gltf::GltfPlugin, mesh::MeshPlugin,
    world_serialization::WorldSerializationPlugin,
};
use jianghu_core::ContentRegistry;
use jianghu_sim::SimWorld;

fn fixture() -> App {
    let mut app = App::new();
    let mut sim = SimWorld::new(42, 64, 8, &ContentRegistry::default());
    sim.combat_physics_v2_enabled = false;
    sim.hero_build.uniform = HeroUniformId::XingzheCloth;
    sim.player.action_ticks = 1;
    app.add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin {
            file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets").into(),
            ..default()
        },
        WorldSerializationPlugin,
        MeshPlugin,
        GltfPlugin::default(),
        TransformPlugin,
        VisibilityPlugin,
    ))
    .init_asset::<Image>()
    .init_asset::<WuxiaVfxMaterial>()
    .insert_resource(SimRes(sim))
    .insert_resource(FrameSimDelta {
        seconds: 1. / 60.,
        ..default()
    })
    .add_systems(Update, switch_models);
    trail::install(&mut app);
    app.finish();
    app.cleanup();
    app.update();
    app
}

fn load(app: &mut App, path: &str) -> Handle<WorldAsset> {
    let server = app.world().resource::<AssetServer>().clone();
    let scene: Handle<WorldAsset> =
        server.load(GltfAssetLabel::Scene(0).from_asset(path.to_owned()));
    let start = std::time::Instant::now();
    while !server.is_loaded_with_dependencies(scene.id()) {
        let state = server.load_state(scene.id());
        assert!(
            !state.is_failed() && start.elapsed().as_secs() < 30,
            "{path} did not load with dependencies: {:?}",
            server.get_load_states(scene.id())
        );
        app.update();
        std::thread::yield_now();
    }
    scene
}

fn instance(app: &App, socket: Entity) -> InstanceId {
    **app.world().get::<WorldInstance>(socket).unwrap()
}

fn ribbon(app: &mut App) -> Option<[Vec3; 2]> {
    let w = app.world_mut();
    let (mesh, shown) = w
        .query_filtered::<(&Mesh3d, &InheritedVisibility), With<MeshMaterial3d<WuxiaVfxMaterial>>>()
        .single(w)
        .unwrap();
    if !shown.get() {
        return None;
    }
    let mesh = w.resource::<Assets<Mesh>>().get(mesh.id()).unwrap();
    let Some(VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
        panic!("missing ribbon positions");
    };
    assert_eq!(p.len(), 74);
    assert!(p.iter().flatten().all(|x| x.is_finite()));
    Some([Vec3::from_array(p[72]), Vec3::from_array(p[73])])
}

#[test]
fn delayed_replacement_restores_the_exact_grip_and_leaves_other_actors_alone() {
    let mut app = fixture();
    let normal = load(&mut app, "models/weapon_shuangbi.glb");
    let pose = Transform::from_xyz(0., 0.28, 0.)
        .with_rotation(Quat::from_rotation_x(0.72))
        .with_scale(Vec3::new(0.92, 1.06, 1.08));
    let npc = app
        .world_mut()
        .spawn((WorldAssetRoot(normal.clone()), pose))
        .id();
    let left = app
        .world_mut()
        .spawn((
            HeroWeaponVisual::new(WeaponClass::Shuangbi, true),
            WorldAssetRoot(normal.clone()),
            pose,
            Visibility::Visible,
        ))
        .id();
    app.update();
    let ordinary = instance(&app, left);
    let other = instance(&app, npc);
    app.world_mut()
        .resource_mut::<SimRes>()
        .0
        .hero_build
        .uniform = HeroUniformId::SixDoorsFeiyu;
    app.update();
    // The load began in Update. No asset delivery has run since the request.
    assert_eq!(instance(&app, left), ordinary);
    assert_eq!(app.world().get::<Transform>(left), Some(&pose));
    let forged = load(&mut app, "models/rbd_vat/weapons/shuangbi_offhand.glb");
    app.update();
    let equipped = instance(&app, left);
    assert_ne!(equipped, ordinary);
    assert_eq!(app.world().get::<WorldAssetRoot>(left).unwrap().0, forged);
    assert_eq!(
        app.world().get::<Transform>(left),
        Some(&pose.with_scale(Vec3::ONE))
    );
    let sim = &mut app.world_mut().resource_mut::<SimRes>().0;
    sim.combat_physics_v2_enabled = true;
    sim.hero_build.uniform = HeroUniformId::XingzheCloth;
    app.world_mut()
        .get_mut::<Transform>(left)
        .unwrap()
        .translation
        .y += 0.2;
    app.update();
    assert_eq!(instance(&app, left), equipped);
    assert!(
        ribbon(&mut app).is_none(),
        "offhand cannot emit a second trail"
    );
    app.world_mut()
        .resource_mut::<SimRes>()
        .0
        .combat_physics_v2_enabled = false;
    app.update();
    let restored = instance(&app, left);
    assert_ne!(restored, equipped);
    assert_eq!(app.world().get::<WorldAssetRoot>(left).unwrap().0, normal);
    assert_eq!(
        app.world().get::<Transform>(left),
        Some(&pose.with_translation(Vec3::new(0., 0.28 + 0.2, 0.)))
    );
    app.update();
    assert_eq!(instance(&app, left), restored);
    assert_eq!(instance(&app, npc), other);
    assert_eq!(app.world().get::<Transform>(npc), Some(&pose));
    let worlds = app.world().resource::<WorldInstanceSpawner>();
    assert!(!worlds.instance_is_ready(ordinary) && !worlds.instance_is_ready(equipped));
    assert!(worlds.instance_is_ready(restored) && worlds.instance_is_ready(other));
}

#[test]
fn pending_original_cannot_attach_after_a_faster_forged_scene() {
    let mut app = fixture();
    let forged = load(&mut app, "models/rbd_vat/weapons/jian.glb");
    let late = app
        .world()
        .resource::<Assets<WorldAsset>>()
        .reserve_handle();
    let grip = Transform::from_scale(Vec3::splat(1.06));
    let socket = app
        .world_mut()
        .spawn((
            WorldAssetRoot(late.clone()),
            grip,
            HeroWeaponVisual::new(WeaponClass::Jian, false),
        ))
        .id();
    app.update();
    let queued = instance(&app, socket);
    app.world_mut()
        .resource_mut::<SimRes>()
        .0
        .combat_physics_v2_enabled = true;
    app.update();
    assert_eq!(instance(&app, socket), queued);
    assert!(app.world().get::<Children>(socket).is_none());
    let mut world = World::new();
    world.spawn((
        Name::new("late original"),
        Transform::IDENTITY,
        Visibility::Inherited,
    ));
    app.world_mut()
        .resource_mut::<Assets<WorldAsset>>()
        .insert(late.id(), WorldAsset::new(world))
        .unwrap();
    app.update();
    app.update();
    assert_ne!(instance(&app, socket), queued);
    assert_eq!(app.world().get::<WorldAssetRoot>(socket).unwrap().0, forged);
    assert_eq!(app.world().get::<Children>(socket).unwrap().len(), 1);
    assert!(
        !app.world()
            .resource::<WorldInstanceSpawner>()
            .instance_is_ready(queued)
    );
    // A removed replacement should fall back even while the request is active.
    app.world_mut()
        .resource_mut::<Assets<WorldAsset>>()
        .remove(forged.id());
    app.update();
    assert_eq!(app.world().get::<WorldAssetRoot>(socket).unwrap().0, late);
    assert_eq!(app.world().get::<Transform>(socket), Some(&grip));
    assert_eq!(app.world().get::<Children>(socket).unwrap().len(), 1);
}

#[test]
fn two_opponents_can_exchange_weapons_and_leave_without_borrowing_the_hero_trail() {
    use crate::actors::opponents::Armory;
    use bevy::ecs::system::{RunSystemOnce, SystemState};
    let mut app = fixture();
    let _assets = ["shuangbi", "shuangbi_offhand", "qiang"]
        .map(|name| load(&mut app, &format!("models/rbd_vat/weapons/{name}.glb")));
    let mut wrists = |x: f32| {
        [-0.3_f32, 0.3].map(|offset| {
            app.world_mut()
                .spawn((Transform::from_xyz(x + offset, 1., 2.), Visibility::Visible))
                .id()
        })
    };
    let a = wrists(-1.);
    let b = wrists(2.);
    let display = |app: &mut App, hands, assignment| {
        app.world_mut()
            .run_system_once(move |mut rack: Armory| rack.display(hands, assignment))
            .unwrap();
        app.update();
        app.update();
    };
    let read = |app: &mut App, who| {
        let mut state = SystemState::<DrawnBlade>::new(app.world_mut());
        state
            .get(app.world())
            .unwrap()
            .opponent(app.world().resource::<Assets<Mesh>>(), who)
    };
    display(&mut app, a, Some((6, WeaponClass::Shuangbi)));
    display(&mut app, b, Some((3, WeaponClass::Qiang)));
    let twins = read(&mut app, 6).unwrap();
    assert!(twins.mate.is_some());
    let lance = read(&mut app, 3).unwrap();
    assert_eq!(lance.class, WeaponClass::Qiang);
    assert!((lance.grip.translation().distance(lance.tip) - 2.05).abs() < 0.0001);
    display(&mut app, a, Some((6, WeaponClass::Shuangbi)));
    assert_eq!(read(&mut app, 6).unwrap().generation, twins.generation);
    // Replace the same owner's pair with a single shaft. No left socket survives.
    display(&mut app, a, Some((6, WeaponClass::Qiang)));
    assert!(
        app.world()
            .get::<Children>(a[0])
            .is_none_or(|c| c.is_empty())
    );
    assert!(app.world().get_entity(twins.generation).is_err());
    assert_eq!(read(&mut app, 6).unwrap().class, WeaponClass::Qiang);
    assert_eq!(read(&mut app, 3).unwrap().generation, lance.generation);
    *app.world_mut().get_mut::<Visibility>(b[1]).unwrap() = Visibility::Hidden;
    app.update();
    assert!(read(&mut app, 3).is_none());
    display(&mut app, a, None);
    display(&mut app, b, None);
    assert!(read(&mut app, 6).is_none());
    assert!(ribbon(&mut app).is_none());
}

#[test]
fn a_rebound_socket_does_not_restore_another_owners_grip() {
    let mut app = fixture();
    let normal = load(&mut app, "models/weapon_jian.glb");
    let forged = load(&mut app, "models/rbd_vat/weapons/jian.glb");
    let replacement = load(&mut app, "models/weapon_tiegon.glb");
    app.world_mut()
        .resource_mut::<SimRes>()
        .0
        .combat_physics_v2_enabled = true;
    let slot = app
        .world_mut()
        .spawn((
            WorldAssetRoot(normal),
            HeroWeaponVisual::new(WeaponClass::Jian, false),
            Transform::from_scale(Vec3::splat(1.06)),
        ))
        .id();
    app.update();
    assert_eq!(app.world().get::<WorldAssetRoot>(slot).unwrap().0, forged);
    let pose = Transform::from_scale(Vec3::splat(0.85));
    app.world_mut()
        .entity_mut(slot)
        .insert((WorldAssetRoot(replacement.clone()), pose));
    app.world_mut()
        .resource_mut::<SimRes>()
        .0
        .combat_physics_v2_enabled = false;
    app.update();
    assert_eq!(
        app.world().get::<WorldAssetRoot>(slot).unwrap().0,
        replacement
    );
    assert_eq!(app.world().get::<Transform>(slot), Some(&pose));
}

#[test]
fn sheathing_ambiguous_ownership_and_teleports_break_the_stroke() {
    let mut app = fixture();
    let normal = load(&mut app, "models/weapon_jian.glb");
    let [a, b] = [Visibility::Visible, Visibility::Hidden].map(|vis| {
        app.world_mut()
            .spawn((
                HeroWeaponVisual::new(WeaponClass::Jian, false),
                WorldAssetRoot(normal.clone()),
                vis,
            ))
            .id()
    });
    app.update();
    let slide = |app: &mut App, distance| {
        app.world_mut()
            .get_mut::<Transform>(a)
            .unwrap()
            .translation
            .x += distance;
        app.update();
        ribbon(app)
    };
    assert!(slide(&mut app, 0.05).is_some());
    for (entity, change, restore) in [
        (a, Visibility::Hidden, Visibility::Visible),
        (b, Visibility::Visible, Visibility::Hidden),
    ] {
        app.world_mut().entity_mut(entity).insert(change);
        assert!(slide(&mut app, 0.05).is_none());
        app.world_mut().entity_mut(entity).insert(restore);
        assert!(slide(&mut app, 0.05).is_none());
        assert!(slide(&mut app, 0.05).is_some());
    }
    assert!(slide(&mut app, 8.).is_none());
    let now = slide(&mut app, 0.05).unwrap();
    app.world_mut().resource_mut::<FrameSimDelta>().seconds = 0.;
    assert_eq!(slide(&mut app, 0.05), Some(now));
    app.world_mut().resource_mut::<FrameSimDelta>().seconds = 0.30;
    app.world_mut()
        .resource_mut::<SimRes>()
        .0
        .player
        .action_ticks = 0;
    assert!(slide(&mut app, 0.05).is_none());
}

#[test]
fn only_the_visible_blade_closes_the_players_fingers() {
    use super::super::{HeroBoneJoint, sleeves};
    // With no clip or reach writer a held pose must still release
    // cleanly when the weapon is sheathed or the counter takes over.
    let mut app = App::new();
    let anim = Quat::from_rotation_x(0.37);
    let rest = Quat::from_rotation_y(0.16);
    let joints: [Entity; 27] =
        std::array::from_fn(|_| app.world_mut().spawn(Transform::from_rotation(anim)).id());
    for (id, name) in [(16, "thumb_l"), (26, "thumb_r")] {
        app.world_mut()
            .entity_mut(joints[id])
            .insert(HeroBoneJoint::new(name, Vec3::ZERO, rest));
    }
    let body = app
        .world_mut()
        .spawn((
            sleeves::Fingers::from_skin(&joints),
            MorphWeights::new(vec![0.; 13], None).unwrap(),
        ))
        .id();
    app.world_mut()
        .entity_mut(joints[24])
        .insert(grip::Hand::default());
    let mut blade = HeroWeaponVisual::new(WeaponClass::Jian, false).on_hand(true);
    blade.original = Some((default(), Transform::IDENTITY));
    let slot = app
        .world_mut()
        .spawn((blade, Visibility::Visible, ChildOf(joints[24])))
        .id();
    app.add_systems(Update, (sleeves::restore, sleeves::fit).chain());
    let rotation =
        |app: &App, id: usize| app.world().get::<Transform>(joints[id]).unwrap().rotation;
    for class in WeaponClass::ALL {
        app.world_mut()
            .get_mut::<HeroWeaponVisual>(slot)
            .unwrap()
            .class = class;
        app.update();
        app.update();
        let shape = app.world().get::<MorphWeights>(body).unwrap().weights();
        for (finger, left) in [(15, true), (25, false)] {
            if let Some((turn, wrap)) = grip::grasp(class, left) {
                assert_eq!(rotation(&app, finger), turn);
                assert_eq!(rotation(&app, finger + 1), rest);
                assert_eq!(shape[if left { 11 } else { 12 }], wrap);
            } else {
                assert_eq!(rotation(&app, finger), anim);
                assert_eq!(rotation(&app, finger + 1), anim);
            }
        }
        assert_eq!(rotation(&app, 24), anim);
    }
    app.world_mut()
        .get_mut::<MorphWeights>(body)
        .unwrap()
        .weights_mut()[10] = 1.;
    app.update();
    assert_eq!(rotation(&app, 25), anim);
    app.world_mut()
        .get_mut::<MorphWeights>(body)
        .unwrap()
        .weights_mut()[10] = 0.;
    app.update();
    assert_eq!(rotation(&app, 26), rest);
    *app.world_mut().get_mut::<Visibility>(slot).unwrap() = Visibility::Hidden;
    app.update();
    assert_eq!(rotation(&app, 25), anim);
    assert_eq!(rotation(&app, 26), anim);
}

#[test]
fn ribbon_uses_the_rendered_blade_and_final_hand_pose_for_all_six_classes() {
    let mut app = fixture();
    // Expected unscaled tip locations measured on the authored models, in metres.
    for (class, name, normal_tip, forged_tip) in [
        (WeaponClass::Jian, "jian", Vec3::Y * 1.36, Vec3::Y * 1.05),
        (
            WeaponClass::Dadao,
            "dadao",
            Vec3::new(0.1054, 1.319, 0.),
            Vec3::new(0.032, 1.26, 0.),
        ),
        (WeaponClass::Qiang, "qiang", Vec3::Y * 1.93, Vec3::Y * 2.05),
        (
            WeaponClass::Tiegon,
            "tiegon",
            Vec3::Y * 1.48,
            Vec3::Y * 1.85,
        ),
        (
            WeaponClass::Tieshan,
            "tieshan",
            Vec3::Y * 0.53,
            Vec3::Y * 0.48,
        ),
        (
            WeaponClass::Shuangbi,
            "shuangbi",
            Vec3::new(0.0278, 0.6048, 0.0042),
            Vec3::new(0.003, 0.52, 0.),
        ),
    ] {
        let normal = load(&mut app, &format!("models/weapon_{name}.glb"));
        let forged = load(&mut app, &format!("models/rbd_vat/weapons/{name}.glb"));
        let hand = app
            .world_mut()
            .spawn((Transform::from_xyz(3., 1., -5.), Visibility::Visible))
            .id();
        let local = Transform::from_scale(Vec3::splat(1.06));
        let slot = app
            .world_mut()
            .spawn((
                HeroWeaponVisual::new(class, false),
                WorldAssetRoot(normal.clone()),
                local,
                Visibility::Visible,
                ChildOf(hand),
            ))
            .id();
        for (active, model, tip) in [
            (false, &normal, normal_tip),
            (true, &forged, forged_tip),
            (false, &normal, normal_tip),
        ] {
            app.world_mut()
                .resource_mut::<SimRes>()
                .0
                .combat_physics_v2_enabled = active;
            app.update();
            assert_eq!(&app.world().get::<WorldAssetRoot>(slot).unwrap().0, model);
            assert!(ribbon(&mut app).is_none(), "stale connection to {name}");
            let mut pose = *app.world().get::<Transform>(hand).unwrap();
            pose.translation.x += 0.025;
            pose.rotate_z(0.05);
            *app.world_mut().get_mut::<Transform>(hand).unwrap() = pose;
            app.update();
            let [hilt, end] = ribbon(&mut app).expect("visible stroke");
            let expected = pose.transform_point(tip * if active { 1. } else { 1.06 });
            assert!(hilt.distance(pose.translation) < 0.0001);
            assert!(
                end.distance(expected) < 0.001,
                "{name} forged={active}: {end:?} vs {expected:?}"
            );
        }
        app.world_mut().despawn(hand);
        app.update();
        assert!(ribbon(&mut app).is_none());
    }
}

#[test]
fn a_fitted_offhand_replaces_the_transform_only_during_the_forged_draw() {
    use bevy::ecs::system::RunSystemOnce;
    let read = |app: &mut App| {
        app.world_mut()
            .run_system_once(|draw: DrawnBlade| draw.mate(WeaponClass::Shuangbi))
            .unwrap()
    };
    let mut app = fixture();
    let normal = load(&mut app, "models/weapon_shuangbi.glb");
    let forged = load(&mut app, "models/rbd_vat/weapons/shuangbi_offhand.glb");
    let old = Transform::from_xyz(0., 0.28, 0.)
        .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.72, 0., 0.12))
        .with_scale(Vec3::splat(1.06));
    let socket = app
        .world_mut()
        .spawn((
            HeroWeaponVisual::new(WeaponClass::Shuangbi, true).on_hand(true),
            WorldAssetRoot(normal.clone()),
            old,
            Visibility::Visible,
        ))
        .id();
    app.update();
    app.world_mut()
        .resource_mut::<SimRes>()
        .0
        .combat_physics_v2_enabled = true;
    app.update();
    app.update();
    let held = grip::socket(WeaponClass::Shuangbi, true);
    assert_eq!(app.world().get::<WorldAssetRoot>(socket).unwrap().0, forged);
    assert_eq!(app.world().get::<Transform>(socket), Some(&held));
    let draw = instance(&app, socket);
    app.update();
    assert_eq!(instance(&app, socket), draw);
    assert_eq!(
        read(&mut app),
        app.world().get::<GlobalTransform>(socket).copied()
    );
    *app.world_mut().get_mut::<Visibility>(socket).unwrap() = Visibility::Hidden;
    assert!(read(&mut app).is_none());
    *app.world_mut().get_mut::<Visibility>(socket).unwrap() = Visibility::Visible;
    app.world_mut()
        .resource_mut::<SimRes>()
        .0
        .combat_physics_v2_enabled = false;
    app.update();
    assert_eq!(app.world().get::<WorldAssetRoot>(socket).unwrap().0, normal);
    assert_eq!(app.world().get::<Transform>(socket), Some(&old));
    assert!(read(&mut app).is_none());
}
