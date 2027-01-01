//! Resolve a director's request against the world actually being presented.
use super::ArchVizPose;
use crate::actors::m;
use crate::world_render::hongqiao;
use bevy::prelude::Vec3;
use jianghu_sim::SimWorld;

mod approach;
mod road;
mod squad;
mod stops;
pub(super) use stops::Stops;

fn actor(world: &SimWorld) -> Vec3 {
    let p = &world.player;
    Vec3::new(m(p.x_mm), m(p.elevation_mm), m(p.z_mm))
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum ShotAnchor {
    World,
    Portrait {
        at_request: Vec3,
        greeting: f32,
    },
    Road {
        id: u8,
        progress: f32,
    },
    Hero {
        at_request: Vec3,
    },
    Squad {
        partner: Option<jianghu_sim::CompanionId>,
        view: Vec3,
        setting: squad::Setting,
    },
}

impl ShotAnchor {
    pub fn follow_hero(world: &SimWorld) -> Self {
        Self::Hero {
            at_request: actor(world),
        }
    }

    pub fn tracks_hero(self) -> bool {
        matches!(
            self,
            Self::Hero { .. } | Self::Squad { .. } | Self::Portrait { .. }
        )
    }

    pub fn resolve(self, mut pose: ArchVizPose, world: &SimWorld) -> ArchVizPose {
        let at_request = match self {
            Self::World => return pose,
            Self::Portrait { at_request, .. } => {
                let delta = crate::framing::HeroView::new(world, None).sole - at_request;
                pose.eye_pos = (Vec3::from_array(pose.eye_pos) + delta).to_array();
                pose.look_target = (Vec3::from_array(pose.look_target) + delta).to_array();
                return pose;
            }
            Self::Road { id, progress } => {
                return road::portrait(world, id, progress).unwrap_or(pose);
            }
            Self::Squad {
                partner,
                view,
                setting,
            } => {
                return squad::frame(world, partner, view, setting, pose.fov_deg);
            }
            Self::Hero { at_request } => at_request,
        };
        let current = actor(world);
        // Resolve both ends together. This also covers ordinary motion and
        // multi-tick traversal. No frame number, timer or teleport flag.
        let delta = current - at_request;
        let mut eye = Vec3::from_array(pose.eye_pos) + delta;
        let look = Vec3::from_array(pose.look_target) + delta;
        for span in hongqiao::spans(&world.scene) {
            if (current.z - span.origin.z).abs() > hongqiao::DECK_HALF_SPAN {
                eye = approach::clear_feet(eye, look, current);
            } else if (current.x - span.origin.x).abs() <= span.half_width
                && (eye.x - span.origin.x).abs() >= span.half_width - hongqiao::POST_RADIUS
            {
                eye = clear_bridge_lamps(eye, look, span.side_shot_window());
                break;
            }
        }
        pose.eye_pos = eye.to_array();
        pose.look_target = look.to_array();
        pose
    }
}

/// Swing a side tracking shot inside the lamp line, keeping the same
/// magnification, height and subject. Ease into the limit over half a metre.
fn clear_bridge_lamps(eye: Vec3, look: Vec3, (lo, hi): (f32, f32)) -> Vec3 {
    let mid = (lo + hi) * 0.5;
    let limit = (hi - lo) * 0.5;
    let z = eye.z - mid;
    let Some(safe) = soft_limit(z.abs(), limit) else {
        return eye;
    };
    swing(eye, look, mid + z.signum() * safe)
}

fn soft_limit(d: f32, limit: f32) -> Option<f32> {
    let ease = 0.5_f32.min(limit);
    if d <= limit - ease {
        return None;
    }
    // Integrate a quintic ease-out in *velocity*. At the two ends of
    // the transition the velocity is 1 and 0, with zero acceleration
    // and jerk. Position alone determines the result even on a seek.
    let t = ((d - limit + ease) / (2. * ease)).min(1.);
    let travel = t - t.powi(4) * (2.5 - t * (3. - t));
    Some(limit - ease + 2. * ease * travel)
}

fn swing(eye: Vec3, look: Vec3, safe_z: f32) -> Vec3 {
    let dx = eye.x - look.x;
    let reach_sq = dx * dx + (eye.z - look.z).powi(2) - (safe_z - look.z).powi(2);
    if reach_sq <= 0. {
        return eye;
    }
    Vec3::new(look.x + dx.signum() * reach_sq.sqrt(), eye.y, safe_z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::showcase::{ShowcaseDirector, ShowcaseKind};

    #[test]
    fn trailing_lens_clears_the_near_foot_before_the_actor_reaches_the_bridge() {
        let mut world = SimWorld::new(42, 256, 32, &jianghu_core::ContentRegistry::default());
        // Request while moving, then resolve at the next presented position.
        world.player.x_mm = 874;
        world.player.z_mm = 7274;
        world.player.elevation_mm = 0;
        let mut director = ShowcaseDirector::new(ShowcaseKind::SotaCombatVfx);
        let pose = director.evaluate(155, &world).archviz_pose.unwrap();
        let previous = actor(&world);
        world.player.x_mm = 1159;
        world.player.z_mm = 7407;
        let hash = world.state_hash();
        let chest = crate::framing::HeroView::new(&world, None).chest();
        let delta = actor(&world) - previous;
        let eye = Vec3::from(pose.eye_pos) + delta;
        let aim = Vec3::from(pose.look_target) + delta;
        let obstruction = |eye| crate::camera_collision::bridge_blocker(&world.scene, eye, chest);
        assert_eq!(obstruction(eye), Some("HONGQIAO_FOOT"));
        let safe = director.shot_anchor.resolve(pose, &world);
        let adjusted = Vec3::from(safe.eye_pos);
        assert_eq!(obstruction(adjusted), None);
        assert_eq!(safe.look_target, aim.to_array());
        assert_eq!(adjusted.y, eye.y);
        assert!((adjusted.distance(aim) - eye.distance(aim)).abs() < 1e-5);
        assert_eq!(safe.fov_deg, pose.fov_deg);
        assert_eq!(
            ShotAnchor::World.resolve(pose, &world).eye_pos,
            pose.eye_pos
        );
        assert_eq!(hash, world.state_hash());
    }

    #[test]
    fn both_approaches_clear_each_foot_and_release_the_lens_continuously() {
        let mut world = SimWorld::new(42, 256, 32, &jianghu_core::ContentRegistry::default());
        world.player.elevation_mm = 0;
        let origin = hongqiao::spans(&world.scene).next().unwrap().origin;
        for (lo, hi) in hongqiao::arch_feet() {
            let center = (lo + hi) * 0.5;
            let side = (center.x - origin.x).signum();
            let toward = (origin.z - center.z).signum();
            let mut last = None;
            for i in 0..=320 {
                let t = i as f32 * 0.01;
                world.player.x_mm = ((center.x + side * (2.2 + t)) * 1000.).round() as i32;
                world.player.z_mm = ((center.z - toward * (4.4 - t * 0.47)) * 1000.).round() as i32;
                let aim = actor(&world) + Vec3::Y * 1.4;
                let eye = actor(&world) + Vec3::new(-side * 2.95, 2., toward * 3.5);
                let pose = ArchVizPose {
                    eye_pos: eye.to_array(),
                    look_target: aim.to_array(),
                    fov_deg: 46.,
                };
                let anchor = ShotAnchor::follow_hero(&world);
                let safe = Vec3::from(anchor.resolve(pose, &world).eye_pos);
                let chest = crate::framing::HeroView::new(&world, None).chest();
                assert_eq!(
                    crate::camera_collision::bridge_blocker(&world.scene, safe, chest),
                    None
                );
                assert!((safe.distance(aim) - eye.distance(aim)).abs() < 1e-5);
                if let Some(prior) = last {
                    assert!(
                        safe.distance(prior) < 0.04,
                        "discontinuity at {center:?}, {i}"
                    );
                }
                if i == 320 {
                    assert_eq!(safe, eye);
                }
                last = Some(safe);
            }
        }
    }

    #[test]
    fn bridge_limit_eases_out_and_retraces_without_velocity_steps() {
        let aim = Vec3::ZERO;
        let adjusted = |z| clear_bridge_lamps(Vec3::new(4., 2., z), aim, (-3., 3.)).z;
        let slope = |z| (adjusted(z + 0.01) - adjusted(z)) * 100.;
        assert!((slope(2.5) - 1.).abs() < 1e-4);
        assert!(slope(3.49).abs() < 1e-4);
        for i in 0..100 {
            let z = 2.5 + i as f32 * 0.01;
            let v = slope(z);
            assert!((-1e-4..=1.0001).contains(&v));
            assert!(slope(z + 0.01) <= v + 1e-4);
            assert!((adjusted(z) + adjusted(-z)).abs() < 1e-5);
        }
    }

    #[test]
    fn late_binding_matches_direct_framing_for_the_entire_combat_edit() {
        // An independent evaluation at the final position is the reference.
        // In the client the input script must run exactly once, before stepping.
        let content = jianghu_core::ContentRegistry::default();
        let mut before = SimWorld::new(42, 128, 16, &content);
        let mut after = SimWorld::new(42, 128, 16, &content);
        before.player.x_mm = -4000;
        before.player.z_mm = -4200;
        after.player.x_mm = 1250;
        after.player.elevation_mm = 1380;
        after.player.z_mm = 6200;
        let mut requested = ShowcaseDirector::new(ShowcaseKind::SotaCombatVfx);
        let mut reference = ShowcaseDirector::new(ShowcaseKind::SotaCombatVfx);
        let mut tracked = 0;
        for frame in 0..requested.total_frames {
            let pose = requested.evaluate(frame, &before).archviz_pose.unwrap();
            let expected = reference.evaluate(frame, &after).archviz_pose.unwrap();
            let resolved = requested.shot_anchor.resolve(pose, &after);
            tracked += u32::from(requested.shot_anchor.tracks_hero());
            assert!(
                Vec3::from(resolved.eye_pos).distance(expected.eye_pos.into()) < 1e-5,
                "eye at frame {frame}"
            );
            assert!(
                Vec3::from(resolved.look_target).distance(expected.look_target.into()) < 1e-5,
                "aim at frame {frame}"
            );
            assert_eq!(resolved.fov_deg, expected.fov_deg);
        }
        assert!(tracked > 0 && tracked < requested.total_frames);
        requested.evaluate(0, &before);
        assert!(!requested.shot_anchor.tracks_hero());
    }

    #[test]
    fn inn_cut_relocates_eye_and_aim_together_without_advancing_the_world() {
        let mut world = SimWorld::new(42, 256, 32, &jianghu_core::ContentRegistry::default());
        world.player.x_mm = -4000;
        world.player.z_mm = -4200;
        world.player.elevation_mm = 0;
        let previous = Vec3::new(0.63, 1.25, 5.87);
        let arm = Vec3::new(-1.55, 2.15, 3.92);
        let target = Vec3::new(0.32, 1.22, -0.65);
        let pose = ArchVizPose {
            eye_pos: (previous + arm).to_array(),
            look_target: (previous + target).to_array(),
            fov_deg: 54.,
        };
        let hash = world.state_hash();
        assert_eq!(
            ShotAnchor::World.resolve(pose, &world).eye_pos,
            pose.eye_pos
        );
        let pose = ShotAnchor::Hero {
            at_request: previous,
        }
        .resolve(pose, &world);
        assert!(Vec3::from(pose.eye_pos).distance(actor(&world) + arm) < 1e-5);
        assert!(Vec3::from(pose.look_target).distance(actor(&world) + target) < 1e-5);
        assert_eq!(pose.fov_deg, 54.);
        assert_eq!(world.state_hash(), hash);
    }

    #[test]
    fn side_tracking_shot_clears_both_lamps_and_keeps_the_crane_continuous() {
        let mut world = SimWorld::new(42, 256, 32, &jianghu_core::ContentRegistry::default());
        world.player.x_mm = -4400;
        world.player.z_mm = 12400;
        world.player.elevation_mm = 820;
        let previous = Vec3::new(-5.4, 0., -6.39);
        let focus = Vec3::new(0.15, 1.32, 0.);
        let pose = ArchVizPose {
            eye_pos: (previous + Vec3::new(-3.35, 2.05, -2.15)).to_array(),
            look_target: (previous + focus).to_array(),
            fov_deg: 46.,
        };
        let span = hongqiao::spans(&world.scene).next().unwrap();
        let window = span.side_shot_window();
        let subject = actor(&world) + focus;
        let blocked_eye = actor(&world) + Vec3::new(-3.35, 2.05, -2.15);
        assert_eq!(
            crate::camera_collision::bridge_blocker(&world.scene, blocked_eye, subject),
            Some("HONGQIAO_ARCH")
        );
        let pose = ShotAnchor::Hero {
            at_request: previous,
        }
        .resolve(pose, &world);
        assert!(pose.eye_pos[2] >= window.0 - 1e-5);
        assert_eq!(
            crate::camera_collision::bridge_blocker(&world.scene, pose.eye_pos.into(), subject),
            None
        );
        assert!(Vec3::from(pose.look_target).distance(actor(&world) + focus) < 1e-5);
        for side in [-1., 1.] {
            let look = Vec3::new(-4.25, 2.7, 15.7);
            let mut last = None;
            for frame in 0..=1100 {
                let eye = Vec3::new(look.x + side * 3.5, 3.6, 10.2 + frame as f32 * 0.01);
                let safe = clear_bridge_lamps(eye, look, window);
                assert!((window.0 - 1e-5..=window.1 + 1e-5).contains(&safe.z));
                assert_eq!(
                    crate::camera_collision::bridge_blocker(&world.scene, safe, look),
                    None
                );
                assert!((safe.distance(look) - eye.distance(look)).abs() < 1e-5);
                if let Some(prior) = last {
                    assert!(safe.distance(prior) < 0.022);
                }
                last = Some(safe);
            }
            let crane = look + Vec3::new(7.5 * side, 2., 1.85);
            assert_eq!(clear_bridge_lamps(crane, look, window), crane);
        }
    }
}
