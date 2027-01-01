//! Exercise the post-animation pass with fresh clip samples, including repeated draws.
use super::*;
use crate::FrameSimDelta;
use jianghu_core::ContentRegistry;
use jianghu_sim::SimWorld;
use std::time::Duration;

struct Walker {
    app: App,
    root: Entity,
    joints: Joints,
    player: Entity,
}

impl Walker {
    fn new() -> Self {
        let mut app = App::new();
        let sim = SimWorld::new(42, 32, 4, &ContentRegistry::default());
        app.insert_resource(SimRes(sim))
            .init_resource::<FrameSimDelta>()
            .init_resource::<Time>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<SkinnedMeshInverseBindposes>>()
            .add_systems(PostUpdate, plant_lake_feet);
        let world = app.world_mut();
        let root = world.spawn(Transform::IDENTITY).id();
        let hips = world.spawn((Transform::IDENTITY, ChildOf(root))).id();
        // HM08 left is positive X. At push-off the advancing toe is
        // close enough to the predicted footprint to be inherited.
        let legs = [0.08, -0.08].map(|x| {
            let mut parent = hips;
            [
                (x, 0., 0.),
                (0., -0.41, 0.04),
                (0., -0.43, -0.04),
                (0., -0.06, 0.13),
            ]
            .map(|(x, y, z)| {
                parent = world
                    .spawn((Transform::from_xyz(x, y, z), ChildOf(parent)))
                    .id();
                parent
            })
        });
        let joints = Joints {
            hips,
            legs,
            chest: None,
            head: None,
        };
        let mut feet = LakeFeet::actor(root);
        feet.joints = Some(joints);
        feet.soles = Some(std::array::from_fn(|_| {
            sole::Sole::fixture(&[Vec3::new(0., -0.075, -0.09), Vec3::new(0., -0.075, 0.19)])
        }));
        let walk = AnimationNodeIndex::new(0);
        let mut player = AnimationPlayer::default();
        let mut transitions = AnimationTransitions::new();
        transitions.play(&mut player, walk, Duration::ZERO).repeat();
        let player = world
            .spawn((
                feet,
                super::super::Hm08Gait(walk, None),
                player,
                transitions,
            ))
            .id();
        Self {
            app,
            root,
            joints,
            player,
        }
    }

    fn draw(&mut self, n: u32, advance: bool) -> (Vec3, [[Quat; 3]; 2]) {
        let world = self.app.world_mut();
        let dt = if advance { 1. / 60. } else { 0. };
        world.resource_mut::<FrameSimDelta>().seconds = dt;
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(dt));
        let z = 4.5 + (1.2 / 60.) * n as f32;
        let s = &mut world.resource_mut::<SimRes>().0;
        s.tick = u64::from(n) + 1;
        let y = s.scene.ground_height_mm(18_600, (z * 1000.).round() as i32) as f32 * 0.001;
        world.get_mut::<Transform>(self.root).unwrap().translation = Vec3::new(18.6, y, z);
        world
            .get_mut::<AnimationPlayer>(self.player)
            .unwrap()
            .animation_mut(AnimationNodeIndex::new(0))
            .unwrap()
            .set_weight((n as f32 / 16.8).min(1.))
            .set_seek_time(0.1 + n as f32 / 60.);
        world
            .get_mut::<Transform>(self.joints.hips)
            .unwrap()
            .translation = Vec3::Y * 0.91;
        for leg in self.joints.legs {
            for id in leg {
                world.get_mut::<Transform>(id).unwrap().rotation = Quat::IDENTITY;
            }
        }
        // A slightly lowered toe during the initial crossfade exposes
        // contact feedback that a level sole on a flat floor can hide.
        world
            .get_mut::<Transform>(self.joints.legs[0][2])
            .unwrap()
            .rotation = Quat::from_rotation_x(0.06);
        self.app.update();
        let world = self.app.world();
        assert!(world.get::<LakeFeet>(self.player).unwrap().before.is_some());
        let read = |id| world.get::<Transform>(id).unwrap();
        (
            read(self.joints.hips).translation,
            self.joints
                .legs
                .map(|[a, b, c, _]| [a, b, c].map(|id| read(id).rotation)),
        )
    }
}

#[test]
fn drawing_a_held_contact_reapplies_the_solved_pose_after_animation() {
    let mut walker = Walker::new();
    for n in 0..=48 {
        let placed = walker.draw(n, true);
        for _ in 0..3 {
            assert_eq!(walker.draw(n, false), placed, "held contact at step {n}");
        }
    }
}

#[test]
fn repeated_draws_cannot_change_the_following_steps() {
    let mut single = Walker::new();
    let mut held = Walker::new();
    for n in 0..=48 {
        assert_eq!(
            held.draw(n, true),
            single.draw(n, true),
            "next contact at step {n}"
        );
        held.draw(n, false);
    }
}

#[test]
fn late_boot_binding_and_a_same_tick_restore_do_not_replay_an_old_contact() {
    let mut walker = Walker::new();
    let gap = |w: &Walker| {
        w.app
            .world()
            .get::<LakeFeet>(w.player)
            .unwrap()
            .before
            .unwrap()
    };
    let adjust = |w: &mut Walker| {
        for leg in w.joints.legs {
            w.app
                .world_mut()
                .get_mut::<Transform>(leg[2])
                .unwrap()
                .translation
                .y += 0.02;
        }
    };
    walker.draw(0, false);
    let first = gap(&walker);
    adjust(&mut walker);
    walker.draw(0, false);
    assert!((gap(&walker) - first - 0.02).abs() < 0.00001);

    walker.draw(1, true);
    let prior = gap(&walker);
    let sim = &mut walker.app.world_mut().resource_mut::<SimRes>().0;
    let saved = sim.export_world_save_v2();
    sim.apply_world_save_v2(&saved).unwrap();
    adjust(&mut walker);
    walker.draw(1, false);
    assert!((gap(&walker) - prior - 0.02).abs() < 0.00001);
}
