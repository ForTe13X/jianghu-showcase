//! The playing camera and the hero as presented in one frame.
//! Only the root play camera supplies a view. Preview and UI cameras are unrelated.
use crate::{PlayCamera, SimRes, actors};
use bevy::prelude::*;
use jianghu_sim::SimWorld;

mod follow;
pub(crate) use follow::{ChaseFocus, ChaseFrame, target_eye, target_look};

const TORSO_MIN: f32 = 0.96;
const TORSO_MAX: f32 = 1.50;

/// The main camera decides whether the outdoor style may contribute fog.
/// Its eye can enter a room while the player is still outside.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum ViewAir {
    #[default]
    Outdoors,
    Room,
    Underground,
}

impl ViewAir {
    pub fn resolve(
        &mut self,
        sim: &SimWorld,
        eye: Vec3,
        exterior: crate::FogFalloff,
        fog: &mut crate::DistanceFog,
        volume: Option<&mut crate::VolumetricFog>,
    ) {
        *self = if crate::tomb_render::uses_subterranean_fog(sim) {
            Self::Underground
        } else if crate::is_viewer_or_camera_indoors(sim, eye) {
            Self::Room
        } else {
            Self::Outdoors
        };
        match self {
            Self::Outdoors => {
                fog.falloff = exterior;
                fog.color.set_alpha(1.);
            }
            Self::Room => {
                fog.falloff = crate::FogFalloff::Linear {
                    start: 800.,
                    end: 3_600.,
                };
                fog.color.set_alpha(0.);
            }
            Self::Underground => {
                let dark = crate::tomb_render::subterranean_fog_config();
                fog.falloff = dark.falloff;
                fog.color = dark.color;
                // No sunlight below ground. Leave the lens's outdoor
                // scattering exponent intact for the next exterior shot.
                fog.directional_light_color = dark.directional_light_color;
            }
        }
        if let Some(volume) = volume {
            volume.ambient_intensity = if *self == Self::Outdoors { 0.055 } else { 0. };
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct HeroView {
    pub eye: Option<Vec3>,
    pub sole: Vec3,
}

/// Inputs common to wall cutaways, billboards, smoke, ground materials and rim lighting.
/// These are presentation data, never a second clock or a simulation input.
#[derive(Resource)]
pub(crate) struct PlayView {
    pub hero: HeroView,
    pub rotation: Quat,
    pub toward_sun: Vec3,
}

impl Default for PlayView {
    fn default() -> Self {
        Self {
            hero: HeroView::default(),
            rotation: Quat::IDENTITY,
            toward_sun: Vec3::new(-0.42, 0.78, 0.46).normalize(),
        }
    }
}

impl PlayView {
    pub fn camera_position(&self) -> Vec3 {
        self.hero.eye.unwrap_or(Vec3::new(0., 12., 14.))
    }
}

impl HeroView {
    pub fn new(sim: &SimWorld, eye: Option<Vec3>) -> Self {
        let p = &sim.player;
        Self {
            eye,
            sole: Vec3::new(
                actors::m(p.x_mm),
                actors::resolve_player_render_base_y_m(sim),
                actors::m(p.z_mm),
            ),
        }
    }

    pub fn chest(self) -> Vec3 {
        self.sole + Vec3::Y * ((TORSO_MIN + TORSO_MAX) * 0.5)
    }

    /// Preserve the wall cutaway target 1.15 m above the visible base.
    pub fn wall_target(self) -> Vec3 {
        self.sole + Vec3::Y * 1.15
    }
}

/// Runs after the final camera and daylight writes in Update. For the root
/// entities the local transform is already world space. GlobalTransform will
/// still describe the *previous* shot until PostUpdate propagation.
pub(crate) fn resolve_view(
    sim: Res<SimRes>,
    camera: Query<&Transform, (PlayCamera, Without<ChildOf>)>,
    sun: Query<&Transform, (With<crate::SunLight>, Without<ChildOf>)>,
    mut view: ResMut<PlayView>,
) {
    let camera = camera.single().ok();
    *view = PlayView {
        hero: HeroView::new(&sim.0, camera.map(|t| t.translation)),
        rotation: camera.map_or(Quat::IDENTITY, |t| t.rotation),
        toward_sun: sun
            .single()
            .map_or_else(|_| PlayView::default().toward_sun, |t| t.back().as_vec3()),
    };
}

/// Projects Hero's world-space upper-torso AABB centered on `torso_center` (`±0.13 m` XZ,
/// `y + y_lo..y_hi`) onto exact screen-space pixels `[x0, y0, x1, y1]` for `sota_visual_critic.py`
/// (`hero_box_source = "explicit"`), returning `None` cleanly whenever Hero is off-screen or tiny.
pub(crate) fn hero_screen_box(
    camera: &Camera,
    cam_tf: &GlobalTransform,
    torso_center: Vec3,
    y_lo: f32,
    y_hi: f32,
    width: u32,
    height: u32,
) -> Option<[f32; 4]> {
    if width < 16 || height < 16 {
        return None;
    }
    const HALF_R: f32 = 0.13;
    let corners = [
        torso_center + Vec3::new(-HALF_R, y_lo, -HALF_R),
        torso_center + Vec3::new(HALF_R, y_lo, -HALF_R),
        torso_center + Vec3::new(-HALF_R, y_lo, HALF_R),
        torso_center + Vec3::new(HALF_R, y_lo, HALF_R),
        torso_center + Vec3::new(-HALF_R, y_hi, -HALF_R),
        torso_center + Vec3::new(HALF_R, y_hi, -HALF_R),
        torso_center + Vec3::new(-HALF_R, y_hi, HALF_R),
        torso_center + Vec3::new(HALF_R, y_hi, HALF_R),
    ];
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    let mut projected = 0u32;
    for pt in corners {
        if let Ok(vp) = camera.world_to_viewport(cam_tf, pt)
            && vp.is_finite()
        {
            min_x = min_x.min(vp.x);
            min_y = min_y.min(vp.y);
            max_x = max_x.max(vp.x);
            max_y = max_y.max(vp.y);
            projected += 1;
        }
    }
    if projected < 2 {
        return None;
    }
    let wf = width as f32;
    let hf = height as f32;
    if max_x <= 0.0 || min_x >= wf || max_y <= 0.0 || min_y >= hf {
        return None;
    }
    let x0 = min_x.clamp(0.0, wf - 2.0);
    let y0 = min_y.clamp(0.0, hf - 2.0);
    let x1 = max_x.clamp(x0 + 2.0, wf);
    let y1 = max_y.clamp(y0 + 2.0, hf);
    if (x1 - x0) < 12.0 || (y1 - y0) < 16.0 {
        return None;
    }
    let r1 = |v: f32| (v * 10.0).round() * 0.1;
    Some([r1(x0), r1(y0), r1(x1), r1(y1)])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera_world() -> (World, Schedule, Entity) {
        let sim = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        let mut world = World::new();
        world.insert_resource(crate::CameraRig::new(Vec3::ZERO));
        world.insert_resource(crate::CameraMode::ArchVizPerspective);
        world.insert_resource(SimRes(sim));
        world.init_resource::<crate::FrameSimDelta>();
        world.init_resource::<crate::guoman_style::GuomanArtStyleLibrary>();
        world.init_resource::<crate::guoman_style::ActiveArtStyle>();
        world.init_resource::<PlayView>();
        let camera = world
            .spawn((
                Camera3d::default(),
                IsDefaultUiCamera,
                crate::DistanceFog {
                    directional_light_exponent: 12.,
                    ..default()
                },
                crate::VolumetricFog::default(),
            ))
            .id();
        let mut schedule = Schedule::default();
        schedule.add_systems(crate::camera_and_cutaway());
        (world, schedule, camera)
    }

    fn aim(world: &mut World, eye: Vec3) {
        world.resource_mut::<crate::CameraRig>().archviz_pose = Some(crate::ArchVizPose {
            eye_pos: eye.to_array(),
            look_target: (eye - Vec3::Z).to_array(),
            fov_deg: 48.,
        });
    }

    #[test]
    fn camera_inside_a_building_blocks_both_kinds_of_exterior_fog_after_styling() {
        let (mut world, mut schedule, camera) = camera_world();
        let preview = world
            .spawn((
                Camera3d::default(),
                crate::DistanceFog::default(),
                crate::VolumetricFog::default(),
            ))
            .id();
        let sim = &world.resource::<SimRes>().0;
        let b = &sim.scene.buildings[0];
        let room = Vec3::new(
            actors::m((b.min_x + b.max_x) / 2),
            actors::m(sim.scene.building_base_y_mm(b.id)) + 1.5,
            actors::m((b.min_z + b.max_z) / 2),
        );
        let sky = room + Vec3::Y * 90.;
        assert!(!sim.player.is_indoors);
        assert!(crate::is_viewer_or_camera_indoors(sim, room));
        assert!(!crate::is_viewer_or_camera_indoors(sim, sky));
        for (eye, player_inside, chase, mode) in [
            (
                Some(room),
                false,
                false,
                crate::CameraMode::ArchVizPerspective,
            ),
            (
                Some(sky),
                true,
                false,
                crate::CameraMode::ArchVizPerspective,
            ),
            (None, true, true, crate::CameraMode::ArchVizPerspective),
            (None, true, false, crate::CameraMode::IsometricOrtho),
        ] {
            world.insert_resource(mode);
            world
                .resource_mut::<crate::CameraRig>()
                .horizon_chase_active = chase;
            if let Some(eye) = eye {
                aim(&mut world, eye);
            } else {
                world.resource_mut::<crate::CameraRig>().archviz_pose = None;
            }
            world.resource_mut::<SimRes>().0.player.is_indoors = player_inside;
            schedule.run(&mut world);
            let fog = world.get::<crate::DistanceFog>(camera).unwrap();
            assert_eq!(fog.color.alpha(), 0.);
            assert!(matches!(
                fog.falloff,
                crate::FogFalloff::Linear {
                    start: 800.,
                    end: 3600.
                }
            ));
            assert_eq!(
                world
                    .get::<crate::VolumetricFog>(camera)
                    .unwrap()
                    .ambient_intensity,
                0.
            );
        }
        assert!(
            world
                .get::<crate::DistanceFog>(preview)
                .unwrap()
                .color
                .alpha()
                > 0.
        );
        assert!(
            world
                .get::<crate::VolumetricFog>(preview)
                .unwrap()
                .ambient_intensity
                > 0.
        );
        world.insert_resource(crate::CameraMode::ArchVizPerspective);
        aim(&mut world, sky);
        world.resource_mut::<SimRes>().0.player.is_indoors = false;
        schedule.run(&mut world);
        assert!(
            world
                .get::<crate::DistanceFog>(camera)
                .unwrap()
                .color
                .alpha()
                > 0.
        );
        assert!(
            world
                .get::<crate::VolumetricFog>(camera)
                .unwrap()
                .ambient_intensity
                > 0.
        );
    }

    #[test]
    fn crypt_haze_leaves_with_the_current_camera_without_replaying_an_old_sky() {
        let (mut world, mut schedule, camera) = camera_world();
        aim(&mut world, Vec3::new(0., 96., 24.));
        schedule.run(&mut world);
        let entering_color = world.get::<crate::DistanceFog>(camera).unwrap().color;
        let dark = crate::tomb_render::subterranean_fog_config();
        for tomb in [true, false] {
            let sim = &mut world.resource_mut::<SimRes>().0;
            sim.active_tomb.active_inside = tomb;
            sim.outer_bosses_crypts.active_crypt_idx = (!tomb).then_some(0);
            schedule.run(&mut world);
            let fog = world.get::<crate::DistanceFog>(camera).unwrap();
            assert_eq!(fog.color, dark.color);
            assert_eq!(fog.directional_light_color, Color::NONE);
            assert!(matches!(
                fog.falloff,
                crate::FogFalloff::Linear {
                    start: 145.,
                    end: 360.
                }
            ));
            assert_eq!(
                world
                    .get::<crate::VolumetricFog>(camera)
                    .unwrap()
                    .ambient_intensity,
                0.
            );
        }
        // Switch style during the cut. Reusing the entry frame would
        // restore a Guoman sky instead of the current photoreal one.
        world
            .resource_mut::<crate::guoman_style::ActiveArtStyle>()
            .toggle();
        world
            .resource_mut::<SimRes>()
            .0
            .outer_bosses_crypts
            .active_crypt_idx = None;
        schedule.run(&mut world);
        let fog = world.get::<crate::DistanceFog>(camera).unwrap();
        let (mut control, mut direct, other) = camera_world();
        aim(&mut control, Vec3::new(0., 96., 24.));
        control
            .resource_mut::<crate::guoman_style::ActiveArtStyle>()
            .toggle();
        direct.run(&mut control);
        let exterior = control.get::<crate::DistanceFog>(other).unwrap();
        assert_ne!(entering_color, exterior.color);
        assert_eq!(fog.color, exterior.color);
        assert_eq!(
            fog.directional_light_color,
            exterior.directional_light_color
        );
        assert_eq!(
            fog.directional_light_exponent,
            exterior.directional_light_exponent
        );
    }

    #[test]
    fn live_camera_chain_keeps_the_selected_rim_light_through_room_changes() {
        let (mut world, mut schedule, camera) = camera_world();
        let light = world
            .spawn((actors::HeroRimLight, PointLight::default()))
            .id();
        let sun = world
            .spawn((crate::SunLight, DirectionalLight::default()))
            .id();
        schedule.run(&mut world);
        let frame = world.resource::<PlayView>();
        assert_eq!(
            frame.hero.eye,
            Some(world.get::<Transform>(camera).unwrap().translation)
        );
        assert_eq!(
            frame.toward_sun,
            world.get::<Transform>(sun).unwrap().back().as_vec3()
        );
        let output = |w: &World| w.get::<PointLight>(light).unwrap().intensity;
        let outside = output(&world);
        assert!((45_000.0..85_000.0).contains(&outside));
        world.resource_mut::<SimRes>().0.player.is_indoors = true;
        schedule.run(&mut world);
        let inside = output(&world);
        assert!(inside < outside && inside > 2_800.);
        world.resource_mut::<SimRes>().0.active_tomb.active_inside = true;
        schedule.run(&mut world);
        assert_eq!(output(&world), 2_800.);
        world.resource_mut::<SimRes>().0.active_tomb.active_inside = false;
        world.resource_mut::<SimRes>().0.player.is_indoors = false;
        schedule.run(&mut world);
        assert_eq!(output(&world), outside);
    }

    #[test]
    fn camera_cut_lights_the_new_shoulder_before_transform_propagation() {
        let mut sim = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        let ground = sim.scene.ground_height_mm(sim.player.x_mm, sim.player.z_mm);
        sim.player.elevation_mm = ground - 800;
        let sole = HeroView::new(&sim, None).sole;
        assert_eq!(sole.y, actors::m(ground));
        let mut world = World::new();
        world.insert_resource(SimRes(sim));
        world.init_resource::<PlayView>();
        let old = sole - 6. * Vec3::X;
        let camera = world
            .spawn((
                Camera3d::default(),
                IsDefaultUiCamera,
                Transform::from_translation(old),
                GlobalTransform::from_translation(old),
            ))
            .id();
        let light = world
            .spawn((
                actors::HeroRimLight,
                Transform::default(),
                PointLight::default(),
            ))
            .id();
        world.spawn((Camera3d::default(), Transform::from_translation(old)));
        let sun = world.spawn((crate::SunLight, Transform::IDENTITY)).id();
        let mut schedule = Schedule::default();
        schedule.add_systems((resolve_view, actors::sync_hero_rim_light).chain());
        for dx in [-6., 6.] {
            let eye = sole + Vec3::X * dx;
            let orientation = Quat::from_rotation_y(dx);
            *world.get_mut::<Transform>(camera).unwrap() =
                Transform::from_translation(eye).with_rotation(orientation);
            world.get_mut::<Transform>(sun).unwrap().rotation = orientation;
            schedule.run(&mut world);
            let frame = world.resource::<PlayView>();
            assert_eq!(frame.camera_position(), eye);
            assert_eq!(frame.rotation, orientation);
            assert!(frame.toward_sun.distance(orientation * Vec3::Z) < 1e-5);
            let view = frame.hero;
            assert_eq!(view.eye, Some(eye));
            assert_eq!(view.chest(), sole + Vec3::Y * 1.23);
            assert_eq!(
                world.get::<GlobalTransform>(camera).unwrap().translation(),
                old
            );
            let rim = world.get::<Transform>(light).unwrap().translation;
            assert!((rim.x - sole.x) * dx < 0.);
            assert_eq!(rim.y, sole.y + actors::HERO_RIM_LIGHT_HEIGHT_M);
        }
        world.despawn(camera);
        world.despawn(sun);
        schedule.run(&mut world);
        let frame = world.resource::<PlayView>();
        assert!(frame.hero.eye.is_none());
        assert_eq!(frame.rotation, Quat::IDENTITY);
        assert_eq!(frame.toward_sun, PlayView::default().toward_sun);
    }
}
