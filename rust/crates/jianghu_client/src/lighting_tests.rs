//! Exercise the camera, hierarchy and light budget in a headless Bevy schedule.
use super::*;
use bevy::{
    app::TaskPoolPlugin,
    camera::visibility::{RenderLayers, VisibilityPlugin, VisibilitySystems},
    mesh::MeshPlugin,
    transform::TransformSystems,
};

const EYE: Vec3 = Vec3::new(-4.4, 1.8, -4.);

fn room() -> (App, Entity) {
    let mut app = App::new();
    let mut sim = SimWorld::new(42, 64, 8, &ContentRegistry::default());
    sim.player.is_indoors = true;
    sim.player.x_mm = -4_400;
    sim.player.z_mm = -4_000;
    app.add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin::default(),
        MeshPlugin,
        TransformPlugin,
        VisibilityPlugin,
    ))
    .insert_resource(SimRes(sim))
    .add_systems(
        PostUpdate,
        cull_distant_point_lights
            .after(TransformSystems::Propagate)
            .before(VisibilitySystems::VisibilityPropagate),
    );
    let camera = app
        .world_mut()
        .spawn((
            Camera3d::default(),
            IsDefaultUiCamera,
            Transform::from_translation(EYE),
        ))
        .id();
    (app, camera)
}

fn lamp(app: &mut App, offset: Vec3, lumens: f32) -> Entity {
    app.world_mut()
        .spawn((
            PointLight {
                intensity: lumens,
                range: 14.,
                ..default()
            },
            Transform::from_translation(EYE + offset),
            Visibility::Inherited,
        ))
        .id()
}

fn power(app: &App, e: Entity) -> f32 {
    app.world().get::<PointLight>(e).unwrap().intensity
}

fn lit(app: &App, e: Entity) -> bool {
    power(app, e) > 0. && app.world().get::<InheritedVisibility>(e).unwrap().get()
}

#[test]
fn a_room_cut_returns_the_slots_of_its_hidden_descendants_on_the_same_frame() {
    let (mut app, _) = room();
    let ceiling = app
        .world_mut()
        .spawn((Visibility::Hidden, Transform::IDENTITY))
        .id();
    let hook = app
        .world_mut()
        .spawn((Visibility::Inherited, Transform::IDENTITY, ChildOf(ceiling)))
        .id();
    let mut indoor = Vec::new();
    for _ in 0..MAX_ACTIVE_POINT_LIGHTS {
        let lantern = lamp(&mut app, Vec3::NEG_Z, 10_000.);
        app.world_mut().entity_mut(lantern).insert(ChildOf(hook));
        indoor.push(lantern);
    }
    let street = lamp(&mut app, Vec3::Z * 10., 1_000.);
    for (mask, outside) in [
        (Visibility::Hidden, true),
        (Visibility::Inherited, false),
        (Visibility::Hidden, true),
    ] {
        app.world_mut().entity_mut(ceiling).insert(mask);
        app.update();
        assert_eq!(lit(&app, street), outside);
        assert!(indoor.iter().all(|&id| lit(&app, id) != outside));
    }
}

#[test]
fn a_lantern_broken_while_culled_stays_dark() {
    let (mut app, camera) = room();
    let prop_idx = app.world().resource::<SimRes>().0.scene.lights[0].prop_id as usize;
    let lantern = lamp(&mut app, Vec3::NEG_Z, 8_000.);
    app.world_mut()
        .entity_mut(lantern)
        .insert(world_render::LanternPointLight {
            prop_idx,
            base_intensity: 8_000.,
        });
    app.world_mut()
        .get_mut::<Transform>(camera)
        .unwrap()
        .translation
        .x += 100.;
    app.update();
    assert_eq!(power(&app, lantern), 0.);
    // No second zero-intensity write is needed when the prop breaks.
    app.world_mut().resource_mut::<SimRes>().0.scene.props[prop_idx].is_destroyed = true;
    app.world_mut()
        .get_mut::<Transform>(camera)
        .unwrap()
        .translation = EYE;
    app.update();
    assert_eq!(power(&app, lantern), 0.);
    assert!(!lit(&app, lantern));
}

#[test]
fn the_emitter_can_turn_off_or_change_power_during_suppression() {
    let (mut app, camera) = room();
    let flash = lamp(&mut app, Vec3::Z, 60_000.);
    let flame = lamp(&mut app, Vec3::X, 2_000.);
    let shutter = lamp(&mut app, Vec3::Y, 7_000.);
    app.world_mut()
        .get_mut::<Transform>(camera)
        .unwrap()
        .translation
        .x += 100.;
    app.update();
    assert_eq!(power(&app, flash), 0.);
    app.world_mut()
        .get_mut::<PointLight>(flash)
        .unwrap()
        .intensity = 0.;
    app.world_mut()
        .get_mut::<PointLight>(flame)
        .unwrap()
        .intensity = 4_000.;
    *app.world_mut().get_mut::<Visibility>(shutter).unwrap() = Visibility::Hidden;
    app.update();
    app.world_mut()
        .get_mut::<Transform>(camera)
        .unwrap()
        .translation = EYE;
    app.update();
    assert_eq!(power(&app, flash), 0.);
    assert!(!lit(&app, shutter));
    assert_eq!(power(&app, flame), 4_000.);
    app.world_mut()
        .entity_mut(shutter)
        .insert(Visibility::Inherited);
    app.update();
    assert_eq!(power(&app, shutter), 7_000.);
    assert!(lit(&app, shutter));
}

#[test]
fn equipment_lights_follow_the_drawer_outside_the_world_budget() {
    use crate::character_ui::{CharacterDrawerState, preview};
    let (mut app, world_camera) = room();
    app.init_resource::<Time>()
        .insert_resource(CharacterDrawerState::default())
        .add_systems(Update, preview::sync_character_preview_studio);
    let mut images = Assets::<Image>::default();
    let mut materials = Assets::<StandardMaterial>::default();
    let mut meshes = Assets::<Mesh>::default();
    preview::spawn(
        &mut app.world_mut().commands(),
        &mut images,
        &mut meshes,
        &mut materials,
        Handle::default(),
        Handle::default(),
    );
    app.world_mut().flush();
    let world = app.world_mut();
    let (cam, layers) = world
        .query_filtered::<(Entity, &RenderLayers), With<preview::PreviewCamera>>()
        .single(world)
        .map(|(e, l)| (e, l.clone()))
        .unwrap();
    assert!(!layers.intersects(&RenderLayers::layer(0)));
    assert_ne!(cam, world_camera);
    assert!(world.get::<bevy::light::AmbientLight>(cam).is_some());
    let mut views = world.query_filtered::<Entity, preview::WorldView>();
    assert_eq!(views.single(world).unwrap(), world_camera);
    let mut fixtures = world.query_filtered::<(Entity, &RenderLayers), With<PointLight>>();
    let lights: Vec<_> = fixtures
        .iter(world)
        .map(|(e, l)| {
            assert_eq!(l, &layers);
            e
        })
        .collect();
    assert_eq!(lights.len(), 3);
    let street = lamp(&mut app, Vec3::Z, 1200.);
    for open in [false, true, false, true] {
        app.world_mut().resource_mut::<CharacterDrawerState>().open = open;
        app.update();
        assert_eq!(app.world().get::<Camera>(cam).unwrap().is_active, open);
        for &e in &lights {
            assert!(power(&app, e) > 0.);
            assert_eq!(lit(&app, e), open);
        }
        assert!(lit(&app, street));
    }
}

#[test]
fn a_hidden_switch_and_a_preview_layer_are_owned_by_the_source() {
    let (mut app, _) = room();
    let studio = lamp(&mut app, Vec3::X * 81., 800.);
    let switch = lamp(&mut app, Vec3::X, 1_500.);
    app.world_mut()
        .entity_mut(switch)
        .insert(Visibility::Hidden);
    app.update();
    assert!(!lit(&app, switch));
    assert_eq!(power(&app, studio), 0.);
    app.world_mut()
        .entity_mut(studio)
        .insert(RenderLayers::layer(1));
    app.update();
    assert_eq!(power(&app, studio), 800.);
    assert!(lit(&app, studio));
    app.world_mut().entity_mut(studio).remove::<RenderLayers>();
    app.update();
    assert_eq!(power(&app, studio), 0.);
}

#[test]
fn an_explicitly_visible_child_keeps_its_mode_across_suppression() {
    let (mut app, camera) = room();
    let room = app
        .world_mut()
        .spawn((Visibility::Hidden, Transform::IDENTITY))
        .id();
    let light = lamp(&mut app, Vec3::Z, 30_000.);
    app.world_mut()
        .entity_mut(light)
        .insert((Visibility::Visible, ChildOf(room)));
    app.world_mut()
        .get_mut::<Transform>(camera)
        .unwrap()
        .translation
        .x += 100.;
    app.update();
    app.world_mut()
        .get_mut::<Transform>(camera)
        .unwrap()
        .translation = EYE;
    app.update();
    assert_eq!(
        app.world().get::<Visibility>(light),
        Some(&Visibility::Visible)
    );
    assert!(lit(&app, light));
}

#[test]
fn the_camera_budget_matches_a_full_sort_at_ties_and_range_boundaries() {
    let (mut app, camera) = room();
    let mut fixtures = Vec::new();
    for i in 0..512 {
        // Repeat positions and powers deliberately to exercise entity tie breaks.
        let delta = Vec3::new((i % 16) as f32 * 4., 0., -(i % 11) as f32 * 2.);
        let intensity = (i % 3 + 1) as f32 * 200.;
        let id = lamp(&mut app, delta, intensity);
        fixtures.push((id, EYE + delta, intensity, false));
    }
    let rim = lamp(&mut app, Vec3::Y, 0.1);
    app.world_mut().entity_mut(rim).insert(actors::HeroRimLight);
    fixtures.push((rim, EYE + Vec3::Y, 0.1, true));
    for x in [0., 7., 58., 118., 118.01, 0.] {
        let focus = EYE + Vec3::X * x;
        app.world_mut()
            .get_mut::<Transform>(camera)
            .unwrap()
            .translation = focus;
        app.update();
        let sim = &app.world().resource::<SimRes>().0;
        let room = active_indoor_camera_bounds_m(
            &sim.scene,
            sim.player.x_mm,
            sim.player.z_mm,
            sim.player.elevation_mm,
            sim.player.active_building,
        );
        let mut all = Vec::new();
        for &(id, pos, intensity, is_rim) in &fixtures {
            let distance = pos.distance_squared(focus);
            if !is_rim && distance > 58. * 58. {
                continue;
            }
            let score = AdaptiveLightNode32::evaluate(
                pos,
                intensity,
                14.,
                id.to_bits(),
                focus,
                Vec3::NEG_Z,
                true,
                room,
            )
            .importance_score;
            all.push((is_rim, score, distance, id));
        }
        all.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| b.1.total_cmp(&a.1))
                .then_with(|| a.2.total_cmp(&b.2))
                .then_with(|| a.3.to_bits().cmp(&b.3.to_bits()))
        });
        all.truncate(MAX_ACTIVE_POINT_LIGHTS);
        for &(id, _, intensity, _) in &fixtures {
            let chosen = all.iter().any(|r| r.3 == id);
            assert_eq!(chosen, lit(&app, id), "camera x={x}, light {id:?}");
            assert_eq!(power(&app, id), if chosen { intensity } else { 0. });
        }
    }
}

#[test]
fn steady_selection_leaves_both_in_range_and_suppressed_outputs_unchanged() {
    let (mut app, _) = room();
    let near = lamp(&mut app, Vec3::NEG_Z, 2_000.);
    let far = lamp(&mut app, Vec3::X * 100., 2_000.);
    let changes = |app: &App| {
        [near, far].map(|id| {
            let entity = app.world().entity(id);
            (
                entity.get_ref::<PointLight>().unwrap().last_changed(),
                entity.get_ref::<Visibility>().unwrap().last_changed(),
            )
        })
    };
    app.update();
    let first = changes(&app);
    for _ in 0..4 {
        app.update();
        assert_eq!(changes(&app), first);
    }
}
