use super::*;
use crate::{
    CameraMode, TimeOfDay,
    guoman_style::{ActiveArtStyle, GuomanArtStyleLibrary},
    interior_gi_m87::{
        AfterlightBounceLight, AfterlightGiState, ShaftKind, SongGiZone, SongVolumetricShaftExt,
        SongVolumetricShaftMaterial, SongVolumetricShaftParams, VolumetricShaftBeam,
        calibrated_chiaroscuro_ev100, resolve_room_light, solve_five_bounce_radiosity,
        sync_m87_afterlight_gi_and_shafts,
    },
    textures::SongWeatheredFacadeMaterial,
    world_render::WeatheredFacadeHandles,
};
use bevy::{camera::Exposure, light::AtmosphereEnvironmentMapLight, render::view::ColorGrading};
use jianghu_core::{ContentRegistry, user_options::ArtStyleOption};

fn scene() -> World {
    let mut world = World::new();
    let mut sim = jianghu_sim::SimWorld::new(42, 64, 8, &ContentRegistry::default());
    sim.player.x_mm = 48_000;
    sim.player.z_mm = 20_000;
    sim.player.is_indoors = false;
    sim.weather.regime = WeatherRegime::ClearSunlit;
    world.insert_resource(SimRes(sim));
    world.insert_resource(TimeOfDay {
        phase: 0.30,
        target_phase: 0.30,
    });
    world.insert_resource(CameraMode::ArchVizPerspective);
    world.init_resource::<AfterlightGiState>();
    world
}

#[test]
fn room_weather_and_tomb_change_on_the_first_step_with_a_paused_sun() {
    let mut world = scene();
    let mut schedule = Schedule::default();
    schedule.add_systems(resolve_room_light);
    for (indoors, height, tomb, weather, zone, comp) in [
        (
            false,
            0,
            false,
            WeatherRegime::ClearSunlit,
            SongGiZone::QixiaAcademyCourtyard,
            0.,
        ),
        (
            true,
            0,
            false,
            WeatherRegime::JiangnanRain,
            SongGiZone::QingheWinehouse1F,
            0.14,
        ),
        (
            true,
            2800,
            false,
            WeatherRegime::MountainMist,
            SongGiZone::QingheWinehouse2F,
            0.08,
        ),
        (
            true,
            2800,
            true,
            WeatherRegime::MountainMist,
            SongGiZone::UndergroundTombHall,
            0.08,
        ),
        (
            false,
            0,
            false,
            WeatherRegime::MonsoonSquall,
            SongGiZone::QixiaAcademyCourtyard,
            0.18,
        ),
    ] {
        let sim = &mut world.resource_mut::<SimRes>().0;
        sim.player.is_indoors = indoors;
        sim.player.elevation_mm = height;
        sim.weather.regime = weather;
        sim.active_tomb.active_inside = tomb;
        schedule.run(&mut world);
        let gi = world.resource::<AfterlightGiState>();
        assert_eq!(gi.active_zone, zone);
        let p = 0.30_f32;
        let lantern = 0.55 + (1.0 - ((p - 0.52) / 0.48).abs()) * 0.95 + p * p * 1.45;
        let fresh = solve_five_bounce_radiosity(&zone.build_spec(p, lantern));
        assert_eq!(gi.active_cube.lobes, fresh.cube.lobes);
        assert_eq!(gi.bounce_energy, fresh.bounce_energy);
        assert_eq!(
            gi.calibrated_ev100,
            calibrated_chiaroscuro_ev100(p, comp, indoors, tomb, fresh.cube.sky_occlusion)
        );
    }
}

#[test]
fn shaft_clock_and_light_follow_one_sixtieth_second_steps() {
    let mut world = scene();
    world.insert_resource(WeatheredFacadeHandles(Vec::new()));
    world.init_resource::<Assets<SongWeatheredFacadeMaterial>>();
    world.init_resource::<Assets<SongVolumetricShaftMaterial>>();
    let shaft = world
        .resource_mut::<Assets<SongVolumetricShaftMaterial>>()
        .add(SongVolumetricShaftMaterial {
            base: default(),
            extension: SongVolumetricShaftExt {
                shaft_cfg: SongVolumetricShaftParams {
                    tint_opacity: Vec4::ONE,
                    anim_params: Vec4::ZERO,
                },
            },
        });
    world.spawn(VolumetricShaftBeam {
        kind: ShaftKind::IncensePlume,
        base_opacity: 0.1,
        mat_handle: shaft.clone(),
    });
    let lamp = world
        .spawn((
            AfterlightBounceLight {
                zone: SongGiZone::QixiaAcademyCourtyard,
                base_lumens: 100.,
                phase: 0.,
            },
            PointLight::default(),
        ))
        .id();
    let mut schedule = Schedule::default();
    schedule.add_systems((resolve_room_light, sync_m87_afterlight_gi_and_shafts).chain());
    for (tick, p) in [(0, 0.), (60, 0.52), (60, 0.52), (120, 1.), (0, 0.)] {
        world.resource_mut::<SimRes>().0.tick = tick;
        world.resource_mut::<TimeOfDay>().phase = p;
        schedule.run(&mut world);
        let gi = world.resource::<AfterlightGiState>();
        let sunset = (1. - ((p - 0.52) / 0.48).abs()).clamp(0., 1.);
        let lantern = (0.55 + sunset * 0.95 + p * p * 1.45).clamp(0.45, 2.2);
        let fresh =
            solve_five_bounce_radiosity(&SongGiZone::QixiaAcademyCourtyard.build_spec(p, lantern));
        assert_eq!(gi.active_cube.lobes, fresh.cube.lobes);
        let flicker = 1. + (tick as f32 / 60. * 4.7).sin() * 0.055;
        let expected = 100. * (0.65 + fresh.cube.mean_luma() * 0.72).clamp(0.55, 1.45) * flicker;
        assert_eq!(world.get::<PointLight>(lamp).unwrap().intensity, expected);
        let material = world
            .resource::<Assets<SongVolumetricShaftMaterial>>()
            .get(&shaft)
            .unwrap();
        assert_eq!(
            material.extension.shaft_cfg.anim_params.x,
            tick as f32 / 60.
        );
    }
}

#[test]
fn camera_entry_uses_one_fresh_style_exposure_and_leaves_the_preview_alone() {
    for style in [ArtStyleOption::SongPhotoreal, ArtStyleOption::GuomanHuijuan] {
        let mut world = scene();
        world.init_resource::<GlobalAmbientLight>();
        world.init_resource::<GuomanArtStyleLibrary>();
        world.init_resource::<crate::FrameSimDelta>();
        world.init_resource::<crate::framing::PlayView>();
        world.insert_resource(ActiveArtStyle::new(style));
        world.insert_resource(CameraRig::new(Vec3::ZERO));
        world.insert_resource(ShowcaseDirector::new(ShowcaseKind::SotaCombatVfx));
        let view = || {
            (
                Camera3d::default(),
                crate::DistanceFog::default(),
                ColorGrading::default(),
                Exposure { ev100: 12. },
                AtmosphereEnvironmentMapLight::default(),
            )
        };
        let camera = world.spawn((view(), IsDefaultUiCamera)).id();
        let preview = world.spawn(view()).id();
        let lamp = world
            .spawn((
                SotaTavernLight {
                    active_intensity: 1200.,
                },
                PointLight::default(),
                Visibility::Hidden,
            ))
            .id();
        let mut schedule = Schedule::default();
        schedule.add_systems((resolve_room_light, crate::camera_and_cutaway()).chain());
        let scene = &world.resource::<SimRes>().0.scene;
        let b = &scene.buildings[0];
        let room = Vec3::new(
            crate::actors::m((b.min_x + b.max_x) / 2),
            crate::actors::m(scene.building_base_y_mm(b.id)) + 1.5,
            crate::actors::m((b.min_z + b.max_z) / 2),
        );
        let sky = room + Vec3::Y * 90.;
        let aim = |world: &mut World, eye: Vec3| {
            world.resource_mut::<CameraRig>().archviz_pose = Some(crate::ArchVizPose {
                eye_pos: eye.to_array(),
                look_target: (eye - Vec3::Z).to_array(),
                fov_deg: 48.,
            });
        };
        aim(&mut world, sky);
        let read = |world: &World, entity| {
            let grade = &world.get::<ColorGrading>(entity).unwrap().global;
            [
                world.get::<Exposure>(entity).unwrap().ev100,
                world
                    .get::<AtmosphereEnvironmentMapLight>(entity)
                    .unwrap()
                    .intensity,
                grade.post_saturation,
                grade.temperature,
                grade.tint,
            ]
        };
        schedule.run(&mut world);
        let plain = read(&world, preview);
        let outdoors = read(&world, camera);
        let ambient = world.resource::<GlobalAmbientLight>().brightness;
        assert_eq!(outdoors[0], plain[0] - 0.42);
        assert!(!world.resource::<SimRes>().0.player.is_indoors);
        aim(&mut world, room);
        schedule.run(&mut world);
        let inside = read(&world, camera);
        let w = if style == ArtStyleOption::GuomanHuijuan {
            1.0
        } else {
            0.0
        };
        assert_eq!(inside[0], plain[0] - 0.68);
        assert_eq!(inside[1], plain[1] * (0.48 - 0.02 * w));
        assert_eq!(inside[2], plain[2] * 0.97);
        for _ in 0..3 {
            schedule.run(&mut world);
            assert_eq!(read(&world, camera), inside);
            assert_eq!(read(&world, preview), plain);
            assert_eq!(
                world.resource::<GlobalAmbientLight>().brightness,
                ambient * (0.44 - 0.02 * w)
            );
            assert_eq!(world.get::<PointLight>(lamp).unwrap().intensity, 1200.);
            assert_eq!(world.get::<Visibility>(lamp), Some(&Visibility::Inherited));
        }
        aim(&mut world, sky);
        schedule.run(&mut world);
        assert_eq!(read(&world, camera), outdoors);
        assert_eq!(world.get::<PointLight>(lamp).unwrap().intensity, 0.);
        assert_eq!(world.get::<Visibility>(lamp), Some(&Visibility::Hidden));
        world.resource_mut::<SimRes>().0.weather.regime = WeatherRegime::JiangnanRain;
        schedule.run(&mut world);
        assert_eq!(read(&world, camera)[0], read(&world, preview)[0] - 0.54);
        world.remove_resource::<ShowcaseDirector>();
        schedule.run(&mut world);
        assert_eq!(read(&world, camera), read(&world, preview));
    }
}
