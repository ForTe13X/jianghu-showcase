//! A moving portrait taken on the road, using the live peddler on his
//! regular route. Keep the lens on the approach when he turns for home.
use super::{ArchVizPose, ShotAnchor, SimWorld, Vec3, m};
use crate::showcase::ShowcaseStep;
use jianghu_sim::{RoadRole, SimRoadTraveler};

const PEDDLER: u8 = 3;

fn subject(world: &SimWorld, id: u8) -> Option<&SimRoadTraveler> {
    world
        .open_road
        .travelers
        .iter()
        .find(|t| t.id == id && t.alive && t.role == RoadRole::Peddler)
}

impl ShotAnchor {
    pub(in crate::showcase) fn on_road(
        frame: u32,
        world: &SimWorld,
        step: &mut ShowcaseStep,
    ) -> Self {
        if frame < 122 {
            // Compose in the same space as the hero and resolve again at
            // presentation time, including the very first arrival frame.
            let feet = crate::framing::HeroView::new(world, None).sole;
            let ease = |x: f32| {
                let t = x.clamp(0., 1.);
                t * t * (3. - 2. * t)
            };
            let f = frame as f32;
            let (offset, aim, field) = if frame < 30 {
                // Establish the shop from above the crossing porters. Cut
                // on the hero's turn, just as he catches the viewer's eye.
                let t = ease(f / 30.);
                (
                    Vec3::new(-1.18 - 0.22 * t, 4.21 - 0.34 * t, 2.96),
                    1.02,
                    42.,
                )
            } else if frame < 84 {
                // Stay inside the near foot traffic and face the silk
                // return on his right shoulder. Leave room for the knot.
                let t = ease((f - 30.) / 50.);
                (
                    Vec3::new(-1.10 + 0.085 * t, 1.66, 1.03 - 0.28 * t),
                    1.556 + 0.042 * t,
                    35.4,
                )
            } else {
                let t = ease((f - 84.) / 37.);
                (
                    Vec3::new(-3.38 + 0.24 * t, 1.64, 0.62 - 0.58 * t),
                    1.04,
                    43.,
                )
            };
            step.archviz_pose = Some(ArchVizPose {
                eye_pos: (feet + offset).to_array(),
                look_target: (feet + Vec3::Y * aim).to_array(),
                fov_deg: field,
            });
            return Self::Portrait {
                at_request: feet,
                greeting: ease((f - 28.) / 35.) * (1. - ease((f - 68.) / 16.)),
            };
        }
        if (290..430).contains(&frame) {
            // Resolve both travel lenses against the saddle after the
            // simulation step, including the 205 metre arrival cut.
            return Self::follow_hero(world);
        }
        if !(210..290).contains(&frame) || subject(world, PEDDLER).is_none() {
            return Self::World;
        }
        step.caption = "三 · 清河道上 · 走乡货郎周拨浪";
        step.controller_badge = Some("清河 · 下担歇脚前的最后几步");
        // Ease from a full-length view to a portrait, then hold the
        // composition as the carrier decelerates at his waypoint.
        let t = ((frame - 210) as f32 / 53.).min(1.);
        Self::Road {
            id: PEDDLER,
            progress: t * t * (3. - 2. * t),
        }
    }
}

pub(super) fn portrait(world: &SimWorld, id: u8, t: f32) -> Option<ArchVizPose> {
    let tr = subject(world, id)?;
    let height = f32::from(
        crate::chargen_v2::derive_dna_for_road_traveler(world.rng.root_seed(), id, tr.role)
            .height_mm,
    ) * 0.001;
    let ground =
        crate::open_road_render::sample_open_road_ground_y_m(&world.scene, tr.x_mm, tr.z_mm);
    let feet = Vec3::new(m(tr.x_mm), ground, m(tr.z_mm));
    let axis = Vec3::new(
        m(tr.patrol_x_mm - tr.home_x_mm),
        0.,
        m(tr.patrol_z_mm - tr.home_z_mm),
    )
    .normalize_or(Vec3::NEG_Z);
    // Open across both baskets, then approach the loaded shoulder.
    // Finish nearly along the road, opening a gap between the drum
    // and the near set of cords as he slows down.
    let toward_eye = (axis - Vec3::Y.cross(axis) * (1.40 - 1.36 * t)).normalize();
    let centre = feet + Vec3::Y * height * (0.50 + 0.315 * t);
    let eye = feet + height * (toward_eye * (2.10 - 1.04 * t) + Vec3::Y * (0.73 + 0.18 * t));
    Some(ArchVizPose {
        eye_pos: eye.to_array(),
        look_target: centre.to_array(),
        fov_deg: 43. - 8. * t,
    })
}

impl ShotAnchor {
    /// A brief acknowledgment before the scripted bow. The cue has no
    /// authority over the player's activity and no clock of its own.
    pub(crate) fn greeting(self) -> f32 {
        if let Self::Portrait { greeting, .. } = self {
            greeting
        } else {
            0.
        }
    }

    pub(crate) fn hero_portrait(self) -> bool {
        matches!(self, Self::Portrait { .. })
    }

    /// A portrait away from the party borrows the existing accent. Keep
    /// the source above the pole, just to the shaded side of the lens.
    pub(crate) fn road_fill(self, world: &SimWorld, eye: Option<Vec3>) -> Option<Vec3> {
        if self.hero_portrait() {
            let feet = crate::framing::HeroView::new(world, None).sole;
            let front = (eye? - feet).with_y(0.).try_normalize()?;
            return Some(feet + front * 0.77 - Vec3::Y.cross(front) * 0.38 + Vec3::Y * 2.02);
        }
        let Self::Road { id, progress } = self else {
            return None;
        };
        let aim = Vec3::from_array(portrait(world, id, progress)?.look_target);
        let front = (eye? - aim).with_y(0.).try_normalize()?;
        Some(aim + front * 0.82 - Vec3::Y.cross(front) * 0.14 + Vec3::Y * (0.95 - progress * 0.47))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::showcase::{ShowcaseDirector, ShowcaseKind};
    use bevy::prelude::Vec3Swizzles;

    #[test]
    fn portrait_prepares_the_bow_and_follows_the_arrival() {
        let mut w = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        let mut film = ShowcaseDirector::new(ShowcaseKind::ContinentCharactersM38);
        for f in [0, 27, 29, 30, 44, 64, 74, 83, 84, 92, 104, 121, 122] {
            let hash = w.state_hash();
            let step = film.evaluate(f, &w);
            let anchor = film.shot_anchor;
            assert_eq!(hash, w.state_hash());
            assert_eq!(
                step.intent.trigger_activity,
                (f == 74).then_some(jianghu_core::ActivityKind::Greeting as u8)
            );
            assert_eq!(step.intent.trigger_held, f == 92);
            assert_eq!(step.teleport_mm, (f == 0).then_some((-5500, 6500)));
            assert_eq!(anchor.tracks_hero(), f < 122);
            assert_eq!(anchor.hero_portrait(), f < 122);
            assert_eq!(anchor.greeting() > 0., (29..84).contains(&f));
            if f == 64 {
                assert_eq!(anchor.greeting(), 1.);
                assert!(
                    film.cinema_override
                        .as_ref()
                        .is_some_and(|x| x.active && x.hud_clean)
                );
                assert_eq!(step.keyframe_name.as_deref(), Some("m38_00.png"));
            }
            if f >= 122 {
                assert!(step.drawer_open);
                assert!(anchor.road_fill(&w, Some(Vec3::X)).is_none());
                continue;
            }
            let base = step.archviz_pose.unwrap();
            w.player.x_mm -= 762;
            w.player.z_mm += 92;
            let pose = anchor.resolve(base, &w);
            let feet = crate::framing::HeroView::new(&w, None).sole;
            let eye = Vec3::from_array(pose.eye_pos);
            let aim = Vec3::from_array(pose.look_target);
            assert!((aim - feet).xz().length() < 0.00001);
            let source = anchor.road_fill(&w, Some(eye)).unwrap() - feet;
            assert!(source.y > 1.80 && source.xz().dot((eye - feet).xz().normalize()) > 0.60);
            if f < 30 {
                assert!(eye.y - feet.y > 3.5);
            } else if f < 84 {
                let view = (eye - feet).xz();
                let facing = bevy::prelude::Vec2::new(-0.65, 0.76).normalize();
                assert!(view.normalize().dot(facing) > 0.95);
                assert!(view.length() < 1.55);
            }
            let aperture = eye.distance(aim) * (pose.fov_deg.to_radians() * 0.5).tan();
            let top = aim.y + aperture * (if f < 84 { 16. / (9. * 2.39) } else { 1. });
            assert!(top > feet.y + 1.87);
            if f >= 84 {
                assert!(aim.y - aperture < feet.y);
            }
        }
    }

    #[test]
    fn the_horseback_lens_is_at_the_gate_on_the_first_frame_and_stays_with_the_saddle() {
        for f in [290, 293, 336, 364, 365, 408, 429] {
            let mut world = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
            let mut director = ShowcaseDirector::new(ShowcaseKind::ContinentCharactersM38);
            let before = world.state_hash();
            let step = director.evaluate(f, &world);
            assert_eq!(world.state_hash(), before);
            assert!(director.shot_anchor.tracks_hero());
            assert_eq!(step.teleport_mm, (f == 290).then_some((0, 218_000)));
            assert_eq!(step.intent.toggle_mount, f == 293);
            let base = step.archviz_pose.unwrap();
            let p = &mut world.player;
            p.x_mm = 1_330;
            p.z_mm = if f == 290 { 218_007 } else { 236_516 };
            p.elevation_mm = 312;
            let view = director.shot_anchor.resolve(base, &world);
            let feet = super::super::actor(&world);
            let eye = Vec3::from_array(view.eye_pos);
            let aim = Vec3::from_array(view.look_target);
            if f < 365 {
                assert!(aim.distance(feet + Vec3::new(0.10, 1.45, 0.72)) < 0.001);
                assert!((eye - feet).x > 5.);
                let gaze = (aim - eye).normalize();
                let up = gaze.cross(Vec3::Y).normalize().cross(gaze);
                for y in [-0.04, 3.05] {
                    let ray = feet + Vec3::Y * y - eye;
                    let ndc = ray.dot(up) / ray.dot(gaze) / (view.fov_deg.to_radians() * 0.5).tan();
                    assert!(ndc.abs() < 0.78, "mounted extent {y} at {f}");
                }
            } else {
                assert!((aim.z - feet.z - 24.).abs() < 0.001);
            }
        }
    }

    #[test]
    fn road_lens_follows_the_walker_and_keeps_the_director_input() {
        let mut world = SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        let mut director = ShowcaseDirector::new(ShowcaseKind::ContinentCharactersM38);
        for f in [196, 210, 217, 256, 289, 290] {
            let before = world.state_hash();
            let step = director.evaluate(f, &world);
            assert_eq!(director.shot_anchor.tracks_hero(), f == 290);
            let base = step.archviz_pose.unwrap();
            let view = director.shot_anchor.resolve(base, &world);
            assert_eq!(world.state_hash(), before);
            if !(210..290).contains(&f) {
                assert_eq!(view.eye_pos, base.eye_pos);
                continue;
            }
            if f == 217 {
                assert_eq!(step.keyframe_name.as_deref(), Some("m38_03b.png"));
            }
            let focus = director
                .cinema_override
                .as_ref()
                .filter(|c| c.active && c.hud_clean)
                .and_then(|c| c.dof_focal_override)
                .unwrap();
            let eye = Vec3::from_array(view.eye_pos);
            assert!((eye.distance(Vec3::from_array(view.look_target)) - focus).abs() < 0.001);
            let light = director.shot_anchor.road_fill(&world, Some(eye)).unwrap();
            assert!(light.is_finite() && light.y > 1.65);
            let tr = subject(&world, PEDDLER).unwrap();
            assert!((view.look_target[0] - m(tr.x_mm)).abs() < 1e-5);
            assert!((view.look_target[2] - m(tr.z_mm)).abs() < 1e-5);
            assert!(step.teleport_mm.is_none());
            let actor = world
                .open_road
                .travelers
                .iter_mut()
                .find(|t| t.id == PEDDLER)
                .unwrap();
            actor.x_mm += 380;
            actor.yaw_u16 = actor.yaw_u16.wrapping_add(32_768);
            let next = director.shot_anchor.resolve(base, &world);
            assert!((next.eye_pos[0] - view.eye_pos[0] - 0.38).abs() < 0.001);
            assert!((next.look_target[0] - view.look_target[0] - 0.38).abs() < 0.001);
        }
        world.open_road.travelers.retain(|t| t.id != PEDDLER);
        let step = director.evaluate(256, &world);
        assert!(matches!(director.shot_anchor, ShotAnchor::World));
        assert_eq!(step.keyframe_name.as_deref(), Some("m38_04.png"));
    }
}
