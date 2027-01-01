//! Establish the setting, then come close to the person who lives there.
//! The seed and placement are those of the streamed chunk. Keep only the
//! framing points for the current stop, never a second crowd or a new RNG.
use super::{ArchVizPose, SimWorld, Vec3};
use jianghu_world::{
    CONTINENT_CHUNK_M, SONG_HERO_STAMPS, generate_song_continent_chunk,
    sample_continent_ground_height_m,
};

#[derive(Default)]
pub(in crate::showcase) struct Stops(Option<Setting>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Visit {
    Tea,
    Village,
    Gate,
}

struct Setting {
    seed: u64,
    visit: Visit,
    at: Vec3,
    resident: Option<(Vec3, f32)>,
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Setting {
    fn locate(seed: u64, visit: Visit) -> Option<Self> {
        let (id, role) = match visit {
            Visit::Tea => ("stamp.cuiping_teashed", 2),
            Visit::Village => ("stamp.xinghuagang_village", 0),
            Visit::Gate => ("stamp.xuanling_outer_tomb", 4),
        };
        let stamp = SONG_HERO_STAMPS.iter().find(|s| s.id == id)?;
        let (x, z) = (stamp.center_x_m, stamp.center_z_m);
        let cell = |v: f32| (v / CONTINENT_CHUNK_M as f32).floor() as i32;
        let chunk = generate_song_continent_chunk(seed, cell(x), cell(z));
        let resident = chunk
            .travelers
            .iter()
            .find(|t| t.archetype == role)
            .map(|t| {
                let y = crate::chunk_stream::resolve_chunk_traveler_ground_y(t, &chunk.structures);
                (Vec3::new(t.x_m, y, t.z_m), -t.yaw_rad)
            });
        let at = Vec3::new(x, sample_continent_ground_height_m(seed, x, z), z);
        Some(Self {
            seed,
            visit,
            at,
            resident,
        })
    }

    fn wide(&self, t: f32) -> ArchVizPose {
        let (eye, focus, angle) = match self.visit {
            Visit::Tea => (
                [-5.15 + 2.7 * t, 3.09 - 0.57 * t, 12.8 - 2.15 * t],
                [-0.05, 1.88, 1.72],
                43.,
            ),
            Visit::Village => (
                [3.75 - 1.87 * t, 3.92 - 0.61 * t, 15.6 - 1.5 * t],
                [-1.49, 2.06, 2.65],
                48.,
            ),
            Visit::Gate => (
                [5.67 - 1.14 * t, 2.08 - 0.24 * t, 12.45 - 1.5 * t],
                [2.48, 1.66, 3.33],
                42.,
            ),
        };
        ArchVizPose {
            eye_pos: (self.at + Vec3::from_array(eye)).to_array(),
            look_target: (self.at + Vec3::from_array(focus)).to_array(),
            fov_deg: angle,
        }
    }
    fn close(&self, t: f32) -> ArchVizPose {
        let Some((feet, yaw)) = self.resident else {
            return self.wide(1.);
        };
        // Eye line from the fitted mesh. Keep the headdress clear of
        // both bars, with space on the side toward which the eyes turn.
        let (height, side, distance, lead) = match self.visit {
            Visit::Tea => (1.599, 0.38, 1.91, -0.20),
            Visit::Village => (1.517, -0.44, 1.78, 0.19),
            Visit::Gate => (1.782, -0.53, 2.04, 0.24),
        };
        let angle = yaw + side * (1. - 0.41 * t);
        let (s, c) = angle.sin_cos();
        let front = Vec3::new(s, 0., c);
        let right = Vec3::new(c, 0., -s);
        let eye = feet + front * (distance - 0.28 * t) + Vec3::Y * (height - 0.02 + 0.055 * t);
        let focus = feet + Vec3::Y * (height - 0.145) + right * lead;
        ArchVizPose {
            eye_pos: eye.to_array(),
            look_target: focus.to_array(),
            fov_deg: 35.,
        }
    }
}

/// Keep the simulation cuts on the same timeline as each pair of lenses.
pub(in crate::showcase) struct Stop {
    pub caption: &'static str,
    pub time_of_day: f32,
    pub arrival: Option<(i32, i32)>,
    pub pose: Option<ArchVizPose>,
}

impl Stops {
    pub(in crate::showcase) fn frame(&mut self, frame: u32, world: &SimWorld) -> Option<Stop> {
        let (visit, start, cut, end, arrival, time_of_day, caption) = match frame {
            430..560 => (
                Visit::Tea,
                430,
                500,
                560,
                (7500, 315000),
                0.30,
                "五 · 翠屏茶寮 · 歇脚的行商",
            ),
            560..700 => (
                Visit::Village,
                560,
                636,
                700,
                (334000, 31000),
                0.34,
                "六 · 杏花岗村 · 花下人家",
            ),
            700..830 => (
                Visit::Gate,
                700,
                767,
                830,
                (394000, -135000),
                0.44,
                "七 · 青城古墓 · 守门人",
            ),
            _ => return None,
        };
        let seed = world.rng.root_seed();
        if self
            .0
            .as_ref()
            .is_none_or(|s| (s.seed, s.visit) != (seed, visit))
        {
            self.0 = Setting::locate(seed, visit);
        }
        let pose = self.0.as_ref().map(|setting| {
            if frame < cut {
                setting.wide(ease((frame - start) as f32 / (cut - start - 1) as f32))
            } else {
                setting.close(ease((frame - cut) as f32 / (end - cut - 1) as f32))
            }
        });
        Some(Stop {
            caption,
            time_of_day,
            arrival: (frame == start).then_some(arrival),
            pose,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::showcase::{ShowcaseDirector, ShowcaseKind};

    #[test]
    fn the_road_visits_the_actual_merchant_villager_and_sentinel() {
        // Fitted model eye lines and the tops of the hat, bun and helmet.
        let world = SimWorld::new(42, 128, 16, &jianghu_core::ContentRegistry::default());
        let before = world.state_hash();
        let mut director = ShowcaseDirector::new(ShowcaseKind::ContinentCharactersM38);
        for (start, cut, end, visit, eye, hat, target) in [
            (430, 500, 560, Visit::Tea, 1.599, 1.756, (7500, 315000)),
            (560, 636, 700, Visit::Village, 1.517, 1.682, (334000, 31000)),
            (700, 767, 830, Visit::Gate, 1.782, 1.992, (394000, -135000)),
        ] {
            let scene = Setting::locate(world.rng.root_seed(), visit).unwrap();
            let (feet, yaw) = scene.resident.unwrap();
            let facing = Vec3::new(yaw.sin(), 0., yaw.cos());
            for f in start..end {
                let step = director.evaluate(f, &world);
                assert_eq!(step.teleport_mm, (f == start).then_some(target));
                let pose = step.archviz_pose.unwrap();
                let camera = Vec3::from_array(pose.eye_pos);
                let aim = Vec3::from_array(pose.look_target);
                let clean = director
                    .cinema_override
                    .as_ref()
                    .filter(|s| s.hud_clean)
                    .unwrap();
                assert!((clean.dof_focal_override.unwrap() - camera.distance(aim)).abs() < 1e-4);
                let look = (aim - camera).normalize();
                let right = look.cross(Vec3::Y).normalize();
                let up = right.cross(look);
                let project = |p: Vec3| {
                    let d = p - camera;
                    let z = d.dot(look);
                    assert!(z > 0.);
                    let radius = z * (pose.fov_deg.to_radians() * 0.5).tan();
                    (d.dot(right) * 9. / 16. / radius, d.dot(up) / radius)
                };
                let face = feet + Vec3::Y * eye;
                let (x, y) = project(face);
                assert!(x.abs() < 0.81 && y.abs() < 0.62, "frame {f}: {x}, {y}");
                if f >= cut {
                    assert!(camera.distance(face) < 2.15);
                    assert!(facing.dot((camera - face).normalize()) > 0.82);
                    assert!(project(feet + Vec3::Y * hat).1 < 0.73, "headdress at {f}");
                } else {
                    assert!(camera.distance(face) > 5.);
                    assert!(project(scene.at + Vec3::Y * 1.5).0.abs() < 0.87);
                }
            }
        }
        assert_eq!(world.state_hash(), before);
    }
}
