//! The equipment drawer has a separate light budget and a posed copy of
//! the selected GLB. Only the animation graph and the asset are shared.
use super::CharacterDrawerState;
use crate::actors::{HeroRigController, presence::Presence};
use bevy::{
    camera::{ClearColorConfig, RenderTarget, visibility::RenderLayers},
    core_pipeline::tonemapping::Tonemapping,
    prelude::*,
    render::render_resource::TextureFormat,
    world_serialization::WorldInstanceReady,
};

const ORIGIN: Vec3 = Vec3::new(0.0, -140.0, 0.0);
const PORTRAIT: RenderLayers = RenderLayers::layer(1);

#[derive(Component)]
pub(crate) struct PreviewCamera;

/// World exposure and near-camera culling must ignore the portrait, even while open.
pub(crate) type WorldView = (With<Camera3d>, Without<PreviewCamera>);

#[derive(Component)]
pub(crate) struct Stage;
#[derive(Component, Default)]
pub(crate) struct Turntable {
    player: Option<Entity>,
}

pub(crate) fn spawn(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    hero_glb: Handle<WorldAsset>,
    backdrop_tex: Handle<Image>,
) -> Handle<Image> {
    // Leave space above the crown and below the shoes for the two plaques.
    let image = images.add(Image::new_target_texture(
        640,
        760,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    commands.spawn((
        PreviewCamera,
        PORTRAIT,
        Camera3d::default(),
        Camera {
            order: -2,
            clear_color: ClearColorConfig::Custom(Color::srgb(0.058, 0.048, 0.040)),
            is_active: false,
            ..default()
        },
        RenderTarget::Image(image.clone().into()),
        Msaa::Sample4,
        Tonemapping::AgX,
        // Outdoor bounce varies by weather and hour. The backdrop is
        // unlit, so keep the subject in the same range when the sky changes.
        bevy::light::AmbientLight {
            color: Color::srgb(0.89, 0.935, 1.),
            brightness: 245.,
            ..default()
        },
        bevy::camera::Exposure { ev100: 8.38 },
        Projection::Perspective(PerspectiveProjection {
            fov: 34.8_f32.to_radians(),
            near: 0.15,
            far: 24.,
            ..default()
        }),
        Transform::from_translation(ORIGIN + Vec3::new(0., 1.06, 3.92))
            .looking_at(ORIGIN + Vec3::new(0., 0.96, 0.), Vec3::Y),
    ));
    let stage = commands
        .spawn((
            Stage,
            PORTRAIT,
            Transform::from_translation(ORIGIN),
            Visibility::Hidden,
        ))
        .id();
    // Broad warm key, cool fill and a narrow rim across the hair and sleeves.
    // No stage light may compete for a slot among the town lanterns.
    for (position, color, intensity, radius) in [
        (
            Vec3::new(-1.45, 2.48, 1.86),
            Color::srgb(1., 0.91, 0.79),
            55_000.,
            0.43,
        ),
        (
            Vec3::new(1.16, 1.22, 2.00),
            Color::srgb(0.84, 0.92, 1.),
            32_000.,
            0.53,
        ),
        (
            Vec3::new(1.02, 2.20, -1.60),
            Color::srgb(1., 0.81, 0.56),
            48_000.,
            0.19,
        ),
    ] {
        commands.spawn((
            ChildOf(stage),
            PORTRAIT,
            PointLight {
                color,
                intensity,
                radius,
                range: 9.,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(position),
        ));
    }
    let mut prop = |mesh: Mesh, material: StandardMaterial, y: f32, z: f32| {
        commands.spawn((
            ChildOf(stage),
            PORTRAIT,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(material)),
            Transform::from_xyz(0., y, z),
        ));
    };
    prop(
        Rectangle::new(3.9, 3.9).into(),
        StandardMaterial {
            base_color_texture: Some(backdrop_tex),
            unlit: true,
            ..default()
        },
        1.06,
        -1.9,
    );
    let glaze = |base_color| StandardMaterial {
        base_color,
        unlit: true,
        ..default()
    };
    prop(
        Cylinder::new(0.76, 0.14).into(),
        glaze(Color::srgb(0.11, 0.145, 0.155)),
        -0.08,
        0.,
    );
    prop(
        Cylinder::new(0.56, 0.02).into(),
        glaze(Color::srgb(0.16, 0.21, 0.215)),
        -0.004,
        0.,
    );
    prop(
        Torus::new(0.71, 0.75).into(),
        glaze(Color::srgb(0.86, 0.70, 0.34)),
        -0.005,
        0.,
    );
    commands
        .spawn((
            Turntable::default(),
            Presence::default(),
            WorldAssetRoot(hero_glb),
            ChildOf(stage),
            PORTRAIT,
            Transform::from_xyz(0., 0.012, 0.),
            Visibility::Inherited,
        ))
        .observe(prepare);
    image
}

// Render layers are per mesh. Reapply them at instance readiness so
// asynchronous loads and replacement instances get the same isolation.
fn prepare(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    kids: Query<&Children>,
    meshes: Query<(), With<Mesh3d>>,
    mut tables: Query<&mut Turntable>,
    mut players: Query<&mut AnimationPlayer>,
    rig: Res<HeroRigController>,
) {
    let Ok(mut table) = tables.get_mut(ready.entity) else {
        return;
    };
    table.player = None;
    for e in kids.iter_descendants(ready.entity) {
        if meshes.contains(e) {
            commands.entity(e).try_insert(PORTRAIT);
        }
        if table.player.is_none()
            && let Ok(mut player) = players.get_mut(e)
        {
            commands
                .entity(e)
                .try_insert(AnimationGraphHandle(rig.graph.clone()));
            player.play(rig.nodes[0]).repeat().pause();
            table.player = Some(e);
        }
    }
}

pub(crate) fn sync_character_preview_studio(
    time: Res<Time>,
    gamepads: Query<&Gamepad>,
    mut drawer: ResMut<CharacterDrawerState>,
    mut cameras: Query<&mut Camera, With<PreviewCamera>>,
    mut stages: Query<&mut Visibility, With<Stage>>,
    mut tables: Query<(&Turntable, &mut Transform)>,
    mut players: Query<&mut AnimationPlayer>,
) {
    let (Ok(mut camera), Ok(mut stage), Ok((table, mut transform))) = (
        cameras.single_mut(),
        stages.single_mut(),
        tables.single_mut(),
    ) else {
        return;
    };
    let open = drawer.open;
    camera.is_active = open;
    stage.set_if_neq(if open {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if let Some(id) = table.player
        && let Ok(mut player) = players.get_mut(id)
        && player.all_paused() == open
    {
        if open {
            player.resume_all();
        } else {
            player.pause_all();
        }
    }
    if !open {
        return;
    }
    let stick = gamepads
        .iter()
        .next()
        .and_then(|gp| gp.get(GamepadAxis::RightStickX))
        .filter(|v| v.abs() > 0.12);
    drawer.preview_yaw += time.delta_secs().min(0.05) * stick.map_or(0.34, |x| x * 2.2);
    transform.rotation = Quat::from_rotation_y(drawer.preview_yaw);
}
