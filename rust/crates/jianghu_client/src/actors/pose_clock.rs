//! Fixed-step poses can be drawn many times while input or GPU readback is waiting.
use super::*;
use crate::{FrameSimDelta, SimRes};
use jianghu_core::ContentRegistry;
use jianghu_sim::SimWorld;

pub(super) fn rig() -> App {
    let mut app = App::new();
    app.insert_resource(SimRes(SimWorld::new(
        42,
        32,
        4,
        &ContentRegistry::default(),
    )))
    .init_resource::<FrameSimDelta>()
    .init_resource::<HeroMotionSmoother>()
    .init_resource::<dead_blend::HeroDeadBlendController>()
    .init_resource::<dead_blend::HeroActiveRagdollController>()
    .init_resource::<SotaAnimClothTelemetry>()
    .add_systems(Update, sync_hero_activity_bones_and_weapons)
    .add_systems(PostUpdate, dead_blend::sync_combat_pose_pd_and_dead_blend);
    app
}

pub(super) fn bind(app: &mut App, bone: &'static str) -> Entity {
    app.world_mut()
        .spawn((
            HeroBoneJoint::new(bone, Vec3::Y * 0.9, Quat::IDENTITY),
            Transform::IDENTITY,
        ))
        .id()
}

#[derive(Debug, PartialEq)]
struct Pose(Vec3, Quat, Quat, f32, HeroBonePoseMode);

fn inspect(app: &App, id: Entity) -> Pose {
    let j = app.world().get::<HeroBoneJoint>(id).unwrap();
    Pose(
        j.cur_pos,
        j.cur_rot,
        j.additive_rot,
        j.override_weight,
        j.pose_mode,
    )
}

fn play(holds: usize) -> Vec<Vec<Pose>> {
    let mut app = rig();
    let joints = HERO_CANONICAL_BONE_SLOTS.map(|b| bind(&mut app, b));
    let read = |a: &App| joints.iter().map(|&e| inspect(a, e)).collect::<Vec<_>>();
    let mut sequence = Vec::new();
    for n in 0..24 {
        {
            let sim = &mut app.world_mut().resource_mut::<SimRes>().0;
            sim.tick += 1;
            sim.player.guard_ticks = if n < 3 { 2 } else { 0 };
            sim.player.action_total = 10;
            sim.player.action_ticks = if (3..13).contains(&n) { 13 - n } else { 0 };
        }
        app.world_mut().resource_mut::<FrameSimDelta>().seconds = 1. / 60.;
        app.update();
        let pose = read(&app);
        if n == 0 || n == 13 {
            assert!((0.001..0.999).contains(&pose[0].3));
        }
        app.world_mut().resource_mut::<FrameSimDelta>().seconds = 0.;
        for _ in 0..holds {
            app.update();
            assert_eq!(inspect(&app, joints[0]), pose[0], "pelvis, step {n}");
            assert_eq!(read(&app), pose, "step {n}");
        }
        sequence.push(pose);
    }
    sequence
}

#[test]
fn guard_swing_and_recovery_ignore_duplicate_draws() {
    let uninterrupted = play(0);
    assert_eq!(play(1), uninterrupted);
    assert_eq!(play(12), uninterrupted);
}

#[test]
fn a_held_pose_can_bind_a_new_joint_and_refresh_a_same_tick_load() {
    let mut app = rig();
    let prior = app.world().resource::<SimRes>().0.export_world_save_v2();
    let hip = bind(&mut app, "pelvis");
    app.world_mut()
        .resource_mut::<SimRes>()
        .0
        .player
        .guard_ticks = 4;
    app.world_mut().resource_mut::<FrameSimDelta>().seconds = 1. / 60.;
    app.update();
    let raised = inspect(&app, hip);
    assert_eq!(raised.4, HeroBonePoseMode::FullOverride);
    assert!((0.001..0.999).contains(&raised.3));
    app.world_mut().resource_mut::<FrameSimDelta>().seconds = 0.;
    let hand = bind(&mut app, "forearm_r");
    app.update();
    assert_eq!(inspect(&app, hip), raised);
    assert_eq!(inspect(&app, hand).4, HeroBonePoseMode::FullOverride);
    let sim = &mut app.world_mut().resource_mut::<SimRes>().0;
    let tick = sim.tick;
    sim.apply_world_save_v2(&prior).unwrap();
    assert_eq!(sim.tick, tick);
    app.update();
    for bone in [hip, hand] {
        let lower = inspect(&app, bone);
        assert_eq!(lower.4, HeroBonePoseMode::AnimationOwned);
        assert_eq!(lower.3, 0.);
    }
}

fn arm_track(order: &[&'static str], late: bool) -> Vec<[Pose; 4]> {
    let mut app = rig();
    let ids: Vec<_> = order.iter().map(|name| bind(&mut app, name)).collect();
    let arms = ["upper_arm_l", "forearm_l", "upper_arm_r", "forearm_r"]
        .map(|b| ids[order.iter().position(|&name| name == b).unwrap()]);
    let mut result = Vec::new();
    for step in 0..30 {
        {
            let sim = &mut app.world_mut().resource_mut::<SimRes>().0;
            sim.tick += 1;
            sim.player.guard_ticks = if step < 4 { 2 } else { 0 };
            sim.player.action_total = 14;
            sim.player.action_ticks = if (4..18).contains(&step) {
                18 - step
            } else {
                0
            };
            sim.deck.charging = step >= 19;
        }
        app.world_mut().resource_mut::<FrameSimDelta>().seconds = 1. / 60.;
        app.update();
        let pose = arms.map(|id| inspect(&app, id));
        if late && matches!(step, 1 | 6 | 21) {
            // Stream unrelated joints into a held frame.
            app.world_mut().resource_mut::<FrameSimDelta>().seconds = 0.;
            bind(
                &mut app,
                match step {
                    1 => "pelvis",
                    6 => "neck",
                    _ => "head",
                },
            );
            app.update();
            assert_eq!(pose, arms.map(|id| inspect(&app, id)));
        }
        result.push(pose);
    }
    result
}

#[test]
fn joint_query_order_cannot_steer_the_elbows() {
    let forward = arm_track(&HERO_CANONICAL_BONE_SLOTS, false);
    let mut order = HERO_CANONICAL_BONE_SLOTS;
    order.reverse();
    let reverse = arm_track(&order, false);
    for (i, (a, b)) in forward.iter().zip(reverse).enumerate() {
        assert_eq!(*a, b, "sample {i}");
    }
}

#[test]
fn a_partial_binding_and_late_sockets_leave_arm_history_alone() {
    let arms = ["upper_arm_l", "forearm_l", "upper_arm_r", "forearm_r"];
    let full = arm_track(&HERO_CANONICAL_BONE_SLOTS, false);
    let streamed = arm_track(&arms, true);
    for (i, (a, b)) in full.iter().zip(streamed).enumerate() {
        assert_eq!(*a, b, "sample {i}");
    }
}

#[test]
fn post_animation_corrections_cannot_drive_the_next_pose() {
    fn sample(inject: bool) -> Vec<Pose> {
        let mut app = rig();
        let neck = bind(&mut app, "neck");
        let mut poses = vec![];
        for n in 0..48 {
            let sim = &mut app.world_mut().resource_mut::<SimRes>().0;
            sim.tick += 1;
            sim.player.guard_ticks = 90;
            app.world_mut().resource_mut::<FrameSimDelta>().seconds = 1. / 60.;
            app.update();
            poses.push(inspect(&app, neck));
            if inject && n < 36 {
                let mut joint = app.world_mut().get_mut::<HeroBoneJoint>(neck).unwrap();
                joint.cur_rot *= Quat::from_rotation_y(0.35);
            }
        }
        poses
    }
    assert_eq!(sample(false), sample(true));
}
