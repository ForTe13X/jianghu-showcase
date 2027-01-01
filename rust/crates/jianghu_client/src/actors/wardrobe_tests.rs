//! Exercise the same fitted actor and material systems as the viewport, without a renderer.
use super::*;
use crate::{
    SimRes, confectionery::performance::Performer, guoman_style::ActiveArtStyle,
    song_cloth::CharacterGarmentCloth,
};
use bevy::mesh::skinning::SkinnedMesh;
use jianghu_core::{ContentRegistry, HeroUniformId};

fn fixture() -> (App, Entity, Handle<Mesh>, Handle<StandardMaterial>) {
    let mut app = App::new();
    let mut sim = SimWorld::new(42, 64, 8, &ContentRegistry::default());
    sim.player_needs.has_winter_cloak = false;
    sim.player_needs.has_summer_gauze = false;
    sim.combat_physics_v2_enabled = false;
    sim.hero_build.uniform = HeroUniformId::XingzheCloth;

    let mut materials = Assets::<StandardMaterial>::default();
    let garment = materials.add(StandardMaterial::default());
    app.insert_resource(ActorMaterials {
        hero_coat_mat: materials.add(StandardMaterial::default()),
        hero_cloak_mat: materials.add(StandardMaterial::default()),
        hero_sash_mat: materials.add(StandardMaterial::default()),
        hero_trim_mat: materials.add(StandardMaterial::default()),
        ..default()
    });
    app.insert_resource(materials)
        .insert_resource(HeroRigController {
            graph: default(),
            nodes: [AnimationNodeIndex::new(0); 6],
            upper_combat_node: AnimationNodeIndex::new(0),
            mask_targets_registered: false,
            linked: true,
            active_clip: 0,
            clip_time: 0.,
        })
        .insert_resource(SimRes(sim))
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<skin::Skin>>()
        .init_resource::<ActiveArtStyle>()
        .add_message::<AssetEvent<StandardMaterial>>()
        .add_systems(Update, sync_hero_uniform_and_aura);
    install_fitted_materials(&mut app);
    let root = app
        .world_mut()
        .spawn((PlayerSkinnedRig, Performer::new(false)))
        .id();
    let mut mesh = Mesh::from(Cuboid::default());
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_COLOR,
        vec![[0.08_f32, 0.14, 0.20, 1.]; mesh.count_vertices()],
    );
    let mesh = app.world_mut().resource_mut::<Assets<Mesh>>().add(mesh);
    (app, root, mesh, garment)
}

fn part(
    app: &mut App,
    root: Entity,
    name: &str,
    model: &Handle<Mesh>,
    source: &Handle<StandardMaterial>,
) -> Entity {
    let parent = app
        .world_mut()
        .spawn((
            ChildOf(root),
            Name::new(format!("song_hero_xingzhe_27j_{name}")),
        ))
        .id();
    app.world_mut()
        .spawn((
            ChildOf(parent),
            SkinnedMesh::default(),
            Mesh3d(model.clone()),
            MeshMaterial3d(source.clone()),
            Visibility::Inherited,
        ))
        .id()
}

fn wear(app: &mut App, uniform: HeroUniformId) {
    app.world_mut()
        .resource_mut::<SimRes>()
        .0
        .hero_build
        .uniform = uniform;
    let before = app.world().resource::<SimRes>().0.state_hash();
    app.update();
    assert_eq!(before, app.world().resource::<SimRes>().0.state_hash());
}

#[test]
fn a_fitted_coat_keeps_its_cloth_shader_and_recovers_the_current_source() {
    let (mut app, root, mesh, source) = fixture();
    let coat = part(&mut app, root, "OuterGarment", &mesh, &source);
    app.update();
    let instance = app
        .world()
        .get::<MeshMaterial3d<skin::Skin>>(coat)
        .unwrap()
        .id();
    wear(&mut app, HeroUniformId::SixDoorsFeiyu);
    assert_eq!(
        app.world()
            .get::<MeshMaterial3d<skin::Skin>>(coat)
            .map(|m| m.id()),
        Some(instance)
    );
    assert!(
        app.world()
            .get::<MeshMaterial3d<StandardMaterial>>(coat)
            .is_none()
    );
    assert_ne!(
        app.world().get::<skin::Source>(coat).unwrap().id(),
        source.id()
    );
    let dyed = &app
        .world()
        .resource::<Assets<skin::Skin>>()
        .get(instance)
        .unwrap()
        .base;
    assert_eq!(dyed.base_color_channel, bevy::mesh::UvChannel::Uv1);
    assert_eq!(dyed.normal_map_channel, bevy::mesh::UvChannel::Uv0);
    assert_eq!(dyed.occlusion_channel, bevy::mesh::UvChannel::Uv0);
    assert_eq!(dyed.alpha_mode, AlphaMode::Opaque);
    let changed = Color::srgb(0.25, 0.49, 0.61);
    app.world_mut()
        .resource_mut::<Assets<StandardMaterial>>()
        .get_mut(source.id())
        .unwrap()
        .base_color = changed;
    wear(&mut app, HeroUniformId::XingzheCloth);
    assert_eq!(
        app.world().get::<skin::Source>(coat).unwrap().id(),
        source.id()
    );
    assert_eq!(app.world().get::<Mesh3d>(coat).unwrap().id(), mesh.id());
    assert_eq!(
        app.world()
            .resource::<Assets<skin::Skin>>()
            .get(instance)
            .unwrap()
            .base
            .base_color,
        changed
    );
}

#[test]
fn named_uniforms_reach_the_fitted_actor_in_the_same_frame() {
    let (mut app, root, mesh, source) = fixture();
    let coat = part(&mut app, root, "OuterGarment", &mesh, &source);
    let preview = app
        .world_mut()
        .spawn(crate::character_ui::preview::Turntable::default())
        .id();
    let portrait = part(&mut app, preview, "OuterGarment", &mesh, &source);
    let cuff = part(&mut app, root, "Cuff_R", &mesh, &source);
    let face = part(&mut app, root, "BodyMesh", &mesh, &source);
    for id in [
        HeroUniformId::MingFlameRobe,
        HeroUniformId::QixiaJade,
        HeroUniformId::WindcliffIronGuard,
        HeroUniformId::SilkRoadNomad,
        HeroUniformId::JiangnanBlossom,
    ] {
        wear(&mut app, id);
        let world = app.world();
        let actors = world.resource::<ActorMaterials>();
        let active = world.get::<MeshMaterial3d<skin::Skin>>(coat).unwrap();
        assert!(world.get::<yoke::FittedCoat>(coat).is_some());
        assert!(world.get::<yoke::FittedCoat>(portrait).is_none());
        assert_eq!(
            world.get::<skin::Source>(portrait).unwrap().id(),
            actors.hero_coat_mat.id()
        );
        let surface = &world
            .resource::<Assets<skin::Skin>>()
            .get(active.id())
            .unwrap()
            .base;
        assert_eq!(
            world.get::<skin::Source>(coat).unwrap().id(),
            actors.hero_coat_mat.id()
        );
        assert_eq!(
            surface.base_color,
            world
                .resource::<Assets<StandardMaterial>>()
                .get(actors.hero_coat_mat.id())
                .unwrap()
                .base_color
        );
        assert_eq!(
            world
                .get::<MeshMaterial3d<StandardMaterial>>(cuff)
                .unwrap()
                .id(),
            actors.hero_sash_mat.id()
        );
        assert_eq!(world.get::<Mesh3d>(face).unwrap().id(), mesh.id());
        assert_eq!(
            world
                .get::<MeshMaterial3d<StandardMaterial>>(face)
                .unwrap()
                .id(),
            source.id()
        );
    }
}

#[test]
fn summer_gauze_releases_the_authored_tunic_when_the_heat_passes() {
    use jianghu_sim::life_sim::AmbientWeather;
    let (mut app, root, mesh, source) = fixture();
    let coat = part(&mut app, root, "OuterGarment", &mesh, &source);
    app.update();
    let initial = app.world().resource::<SimRes>().0.life_sim.weather;
    {
        let sim = &mut app.world_mut().resource_mut::<SimRes>().0;
        sim.player_needs.has_summer_gauze = true;
        sim.life_sim.weather = AmbientWeather::SummerHeat;
    }
    wear(&mut app, HeroUniformId::XingzheCloth);
    assert_ne!(
        app.world().get::<skin::Source>(coat).unwrap().id(),
        source.id()
    );
    {
        let sim = &mut app.world_mut().resource_mut::<SimRes>().0;
        sim.player_needs.has_summer_gauze = false;
        sim.life_sim.weather = initial;
    }
    wear(&mut app, HeroUniformId::XingzheCloth);
    assert_eq!(
        app.world().get::<skin::Source>(coat).unwrap().id(),
        source.id()
    );
    assert_eq!(app.world().get::<Mesh3d>(coat).unwrap().id(), mesh.id());
}

#[test]
fn lake_robe_uses_the_fitted_uvs_and_restores_the_original_skirt_folds() {
    let (mut app, root, mesh, source) = fixture();
    let coat = part(&mut app, root, "OuterGarment", &mesh, &source);
    let cuff = part(&mut app, root, "Cuff_R", &mesh, &source);
    let silk = app
        .world_mut()
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            base_color_channel: bevy::mesh::UvChannel::Uv1,
            ..default()
        });
    app.world_mut().resource_mut::<ActorMaterials>().lake_robe = Some(silk.clone());
    wear(&mut app, HeroUniformId::XingzheCloth);
    assert_eq!(
        app.world().get::<skin::Source>(coat).unwrap().id(),
        source.id()
    );
    {
        let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
        let mut base = meshes.get_mut(mesh.id()).unwrap();
        let vertices = base.count_vertices();
        base.insert_attribute(Mesh::ATTRIBUTE_UV_1, vec![[0.5_f32, 0.59]; vertices]);
    }
    for _ in 0..2 {
        wear(&mut app, HeroUniformId::SixDoorsFeiyu);
        assert_ne!(app.world().get::<Mesh3d>(coat).unwrap().id(), mesh.id());
        wear(&mut app, HeroUniformId::XingzheCloth);
        let world = app.world();
        assert_eq!(world.get::<Mesh3d>(coat).unwrap().id(), mesh.id());
        assert_eq!(world.get::<skin::Source>(coat).unwrap().id(), silk.id());
        assert_eq!(
            world
                .get::<MeshMaterial3d<StandardMaterial>>(cuff)
                .unwrap()
                .id(),
            source.id()
        );
        let active = world.get::<MeshMaterial3d<skin::Skin>>(coat).unwrap();
        let material = &world
            .resource::<Assets<skin::Skin>>()
            .get(active.id())
            .unwrap()
            .base;
        assert_eq!(material.base_color_channel, bevy::mesh::UvChannel::Uv1);
    }
}

#[test]
fn a_late_cuff_reuses_one_untinted_copy_and_releases_the_shared_dye() {
    let (mut app, root, mesh, source) = fixture();
    wear(&mut app, HeroUniformId::SixDoorsFeiyu);
    let cuff = part(&mut app, root, "Cuff_L", &mesh, &source);
    let other = app.world_mut().spawn_empty().id();
    let bystander = part(&mut app, other, "Cuff_L", &mesh, &source);
    app.update();
    let derived = app.world().get::<Mesh3d>(cuff).unwrap().id();
    assert_ne!(derived, mesh.id());
    for _ in 0..3 {
        wear(&mut app, HeroUniformId::XingzheCloth);
        let world = app.world();
        assert_eq!(world.get::<Mesh3d>(cuff).unwrap().id(), mesh.id());
        assert_eq!(
            world
                .get::<MeshMaterial3d<StandardMaterial>>(cuff)
                .unwrap()
                .id(),
            source.id()
        );
        wear(&mut app, HeroUniformId::SixDoorsFeiyu);
        let world = app.world();
        let assets = world.resource::<Assets<Mesh>>();
        assert_eq!(assets.len(), 2);
        assert!(
            assets
                .get(mesh.id())
                .unwrap()
                .contains_attribute(Mesh::ATTRIBUTE_COLOR)
        );
        assert!(
            !assets
                .get(derived)
                .unwrap()
                .contains_attribute(Mesh::ATTRIBUTE_COLOR)
        );
        assert_eq!(world.get::<Mesh3d>(cuff).unwrap().id(), derived);
        assert_eq!(world.get::<Mesh3d>(bystander).unwrap().id(), mesh.id());
        assert_eq!(
            world
                .get::<MeshMaterial3d<StandardMaterial>>(bystander)
                .unwrap()
                .id(),
            source.id()
        );
    }
}

#[test]
fn static_mantle_only_yields_to_a_visible_player_cloth_and_recovers_visibility() {
    let (mut app, root, mesh, source) = fixture();
    let mantle = part(&mut app, root, "SongRiverMantle", &mesh, &source);
    let preview = app
        .world_mut()
        .spawn(crate::character_ui::preview::Turntable::default())
        .id();
    let still = part(&mut app, preview, "SongRiverMantle", &mesh, &source);
    app.world_mut()
        .resource_mut::<SimRes>()
        .0
        .combat_physics_v2_enabled = true;
    let cloth =
        |index| CharacterGarmentCloth::new(index, Vec3::ZERO, Quat::IDENTITY, Color::WHITE, 0.7);
    app.world_mut().spawn((
        cloth(1),
        Visibility::Visible,
        Mesh3d(mesh.clone()),
        MeshMaterial3d(source.clone()),
    ));
    app.update();
    assert_eq!(
        *app.world().get::<Visibility>(mantle).unwrap(),
        Visibility::Inherited
    );
    let flowing = app
        .world_mut()
        .spawn((
            cloth(-1),
            Visibility::Visible,
            Mesh3d(mesh),
            MeshMaterial3d(source),
        ))
        .id();
    app.update();
    assert_eq!(
        *app.world().get::<Visibility>(mantle).unwrap(),
        Visibility::Hidden
    );
    assert_eq!(
        *app.world().get::<Visibility>(still).unwrap(),
        Visibility::Inherited
    );
    *app.world_mut().get_mut::<Visibility>(flowing).unwrap() = Visibility::Hidden;
    app.update();
    assert_eq!(
        *app.world().get::<Visibility>(mantle).unwrap(),
        Visibility::Inherited
    );
    *app.world_mut().get_mut::<Visibility>(mantle).unwrap() = Visibility::Hidden;
    *app.world_mut().get_mut::<Visibility>(flowing).unwrap() = Visibility::Visible;
    app.update();
    app.world_mut().despawn(flowing);
    app.update();
    assert_eq!(
        *app.world().get::<Visibility>(mantle).unwrap(),
        Visibility::Hidden
    );
}

fn live_cloth() -> App {
    let (mut app, ..) = fixture();
    app.init_resource::<crate::FrameSimDelta>()
        .init_resource::<crate::frame_cues::FrameCues>()
        .init_resource::<crate::song_cloth::CharacterClothTelemetry>()
        .add_systems(PostUpdate, crate::song_cloth::sync_character_garment_cloth);
    let sim = &mut app.world_mut().resource_mut::<SimRes>().0;
    sim.combat_physics_v2_enabled = true;
    sim.weather.regime = jianghu_sim::weather::WeatherRegime::ClearSunlit;
    sim.life_sim.weather = jianghu_sim::life_sim::AmbientWeather::ClearMild;
    sim.weather.wetness_bps = 0;
    app
}

#[test]
fn the_river_badge_reuses_the_moving_mesh_and_follows_changes_of_uniform() {
    let mut app = live_cloth();
    let mut initial = None;
    for uniform in [
        HeroUniformId::SixDoorsFeiyu,
        HeroUniformId::QixiaJade,
        HeroUniformId::SixDoorsFeiyu,
    ] {
        wear(&mut app, uniform);
        let mantle = player_cloth(app.world_mut());
        let world = app.world();
        let id = world.get::<wardrobe::Applique>(mantle).unwrap().0;
        assert_eq!(*initial.get_or_insert(id), id);
        assert_eq!(world.get::<ChildOf>(id).unwrap().parent(), mantle);
        let cloth = world.get::<Mesh3d>(mantle).unwrap();
        assert_eq!(world.get::<Mesh3d>(id).unwrap().id(), cloth.id());
        let visible = if uniform == HeroUniformId::SixDoorsFeiyu {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        assert_eq!(world.get::<Visibility>(id), Some(&visible));
        let handle = world.get::<MeshMaterial3d<StandardMaterial>>(id).unwrap();
        let finish = world
            .resource::<Assets<StandardMaterial>>()
            .get(handle.id())
            .unwrap();
        assert_eq!(finish.base_color_channel, bevy::mesh::UvChannel::Uv1);
        assert!(matches!(finish.alpha_mode, AlphaMode::Blend));
        let mesh = world.resource::<Assets<Mesh>>().get(cloth.id()).unwrap();
        let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) =
            mesh.attribute(Mesh::ATTRIBUTE_UV_1)
        else {
            panic!("missing panel coordinates");
        };
        let n = uv.len() / 2;
        assert_eq!(n, 70);
        assert_eq!(uv[0], [1., 0.]);
        assert_eq!(uv[n - 1], [0., 1.]);
        assert_eq!(uv[n], [0., 0.]);
        assert_eq!(uv[2 * n - 1], [1., 1.]);
        assert!(world.get::<CharacterGarmentCloth>(id).is_none());
    }
    let id = initial.unwrap();
    let mantle = player_cloth(app.world_mut());
    app.world_mut().despawn(mantle);
    assert!(app.world().get_entity(id).is_err());
}

fn player_cloth(world: &mut World) -> Entity {
    let mut parts = world.query::<(Entity, &CharacterGarmentCloth)>();
    let mut matches = parts.iter(world).filter(|(_, c)| c.actor_idx == -1);
    let (id, _) = matches.next().expect("missing player cloth");
    assert!(matches.next().is_none());
    id
}

#[test]
fn a_wet_mantle_uses_the_current_dry_dye_from_the_first_frame() {
    let mut app = live_cloth();
    let mut first = None;
    for (uniform, wetness) in [
        (HeroUniformId::QixiaJade, 10_000),
        (HeroUniformId::SixDoorsFeiyu, 10_000),
        (HeroUniformId::SixDoorsFeiyu, 0),
        (HeroUniformId::XingzheCloth, 0),
    ] {
        app.world_mut()
            .resource_mut::<SimRes>()
            .0
            .weather
            .wetness_bps = wetness;
        wear(&mut app, uniform);
        let id = player_cloth(app.world_mut());
        let world = app.world();
        let cloak = &world.resource::<ActorMaterials>().hero_cloak_mat;
        let mats = world.resource::<Assets<StandardMaterial>>();
        let dye = mats.get(cloak).unwrap().base_color;
        let part = world.get::<CharacterGarmentCloth>(id).unwrap();
        let handle = world.get::<MeshMaterial3d<StandardMaterial>>(id).unwrap();
        assert_ne!(handle.id(), cloak.id());
        assert_eq!(*first.get_or_insert((id, handle.id())), (id, handle.id()));
        assert_eq!(part.dry_base_color, dye);
        assert_eq!(
            part.wet_params.wetness_01,
            if wetness > 0 { 1. } else { 0. }
        );
        let live = mats.get(handle.id()).unwrap();
        let c = dye.to_linear();
        let k = part.wet_params.wet_albedo_mul();
        assert_eq!(
            live.base_color.to_linear(),
            LinearRgba::rgb(c.red * k, c.green * k, c.blue * k)
        );
        assert_eq!(
            live.perceptual_roughness,
            part.wet_params.wet_roughness(part.dry_roughness)
        );
    }
}

#[test]
fn an_existing_rival_mantle_cannot_claim_the_player_slot() {
    let mut app = live_cloth();
    let npc_dye = Color::srgb(0.22, 0.31, 0.36);
    let cloth = CharacterGarmentCloth::new(1, Vec3::ZERO, Quat::IDENTITY, npc_dye, 0.6);
    let mesh = app
        .world_mut()
        .resource_mut::<Assets<Mesh>>()
        .add(cloth.build_render_mesh());
    let fabric = app
        .world_mut()
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial::default());
    let npc = app
        .world_mut()
        .spawn((
            cloth,
            Mesh3d(mesh),
            MeshMaterial3d(fabric),
            Visibility::Visible,
        ))
        .id();
    wear(&mut app, HeroUniformId::MingFlameRobe);
    let hero = player_cloth(app.world_mut());
    assert_ne!(npc, hero);
    assert_eq!(
        app.world().get::<Visibility>(npc),
        Some(&Visibility::Hidden)
    );
    assert_eq!(
        app.world()
            .resource::<crate::song_cloth::CharacterClothTelemetry>()
            .active_cloth_actors,
        1
    );
    wear(&mut app, HeroUniformId::JiangnanBlossom);
    assert_eq!(hero, player_cloth(app.world_mut()));
    assert_eq!(
        app.world()
            .get::<CharacterGarmentCloth>(npc)
            .unwrap()
            .dry_base_color,
        npc_dye
    );
}

#[test]
fn telemetry_matches_the_first_published_mesh_and_clears_when_disabled() {
    use crate::song_cloth::CharacterClothTelemetry;
    let mut app = live_cloth();
    app.world_mut()
        .resource_mut::<SimRes>()
        .0
        .weather
        .wetness_bps = 10_000;
    wear(&mut app, HeroUniformId::MingFlameRobe);
    let id = player_cloth(app.world_mut());
    let world = app.world();
    let cloth = world.get::<CharacterGarmentCloth>(id).unwrap();
    let report = world.resource::<CharacterClothTelemetry>();
    assert_eq!(report.active_cloth_actors, 1);
    assert_eq!(report.total_verts, 210);
    assert_eq!(report.wetness_01, 1.);
    assert_eq!(report.min_margin_mm, Some(cloth.last_min_margin_mm));
    assert!(report.min_margin_mm.unwrap() >= 0.8);
    let live = world
        .resource::<Assets<Mesh>>()
        .get(world.get::<Mesh3d>(id).unwrap().id())
        .unwrap();
    let expected = cloth.build_render_mesh();
    let vertices = |mesh: &Mesh| match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(bevy::mesh::VertexAttributeValues::Float32x3(v)) => v.clone(),
        _ => panic!("missing published mantle"),
    };
    assert_eq!(vertices(live), vertices(&expected));
    app.world_mut()
        .resource_mut::<SimRes>()
        .0
        .combat_physics_v2_enabled = false;
    app.update();
    let report = app.world().resource::<CharacterClothTelemetry>();
    assert_eq!(app.world().get::<Visibility>(id), Some(&Visibility::Hidden));
    assert_eq!(report.active_cloth_actors, 0);
    assert_eq!(report.total_verts, 0);
    assert_eq!(report.wetness_01, 0.);
    assert_eq!(report.cpu_us, 0.);
    assert_eq!(report.min_margin_mm, None);
    assert_eq!(report.min_shell_mm, None);
}
