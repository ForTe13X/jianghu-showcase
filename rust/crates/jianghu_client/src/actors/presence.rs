//! A small performance layer for HM08. No camera input. Read the selected
//! character's neighbours, bind once, then pose the skeleton after sampling.
use crate::{FrameSimDelta, SimRes, wave1_render::LakeResident};
use bevy::prelude::*;

#[derive(Component, Default)]
pub(crate) struct Presence {
    channels: Vec<Entity>,
    drivers: Option<[Joint; 4]>,
    fingers: Option<[Joint; 2]>,
    idle: bool,
    pub(super) grip: [f32; 2],
    pub(super) gaze: Gaze,
}

#[derive(Default, Clone, Copy)]
pub(super) struct Gaze {
    // (yaw, pitch down) around the head's axes, in radians.
    pub head: Vec2,
    pub eyes: Vec2,
}

impl Gaze {
    pub(super) fn follow(&mut self, aim: Vec2, dt: f32) {
        // Eyes acquire the target first. Unwind their contribution as
        // the head catches up. An extra render of a tick cannot add motion.
        let bounded = |v: Vec2, yaw, pitch| {
            let cap = Vec2::new(yaw, pitch);
            v.clamp(-cap, cap)
        };
        self.head = self
            .head
            .lerp(bounded(0.67 * aim, 0.52, 0.26), 1. - (-6.8 * dt).exp());
        self.eyes = self
            .eyes
            .lerp(bounded(aim - self.head, 0.29, 0.18), 1. - (-28. * dt).exp());
    }
}

#[derive(Clone, Copy)]
struct Joint {
    id: Entity,
    previous: Option<(Quat, Quat)>,
}

impl Joint {
    // Some clips contain constant channels that need not be written every
    // render. Never accumulate our own correction in a paused pose.
    fn reset(&mut self, tf: &mut Transform) {
        if let Some((raw, last)) = self.previous.take()
            && tf.rotation == last
        {
            tf.rotation = raw;
        }
    }

    fn apply(&mut self, tf: &mut Transform, delta: Quat) {
        let original = self
            .previous
            .filter(|(_, last)| *last == tf.rotation)
            .map_or(tf.rotation, |(raw, _)| raw);
        tf.rotation = (original * delta).normalize();
        self.previous = Some((original, tf.rotation));
    }
}

impl Presence {
    fn bind(
        &mut self,
        root: Entity,
        kids: &Query<&Children>,
        names: &Query<&Name>,
        shapes: &Query<&mut MorphWeights>,
    ) {
        if self.drivers.is_some() && !self.channels.is_empty() {
            return;
        }
        let mut joints = [None; 4];
        let mut digits = [None; 2];
        let mut can_grip = false;
        self.channels.clear();
        for id in kids.iter_descendants(root) {
            if shapes
                .get(id)
                .is_ok_and(|w| matches!(w.weights().len(), 10 | 11))
            {
                self.channels.push(id);
            }
            if let Ok(n) = names.get(id) {
                let label = n.as_str();
                can_grip |= matches!(
                    label,
                    "song_merchant_zhang_27j_BodyMesh" | "song_hero_xingzhe_27j_BodyMesh"
                );
                if let Some(k) = ["Neck", "Head", "Eye.L", "Eye.R"]
                    .iter()
                    .position(|&s| s == label)
                {
                    joints[k] = Some(Joint { id, previous: None });
                }
                if let Some(k) = ["L_Fingers", "R_Fingers"].iter().position(|&s| s == label) {
                    digits[k] = Some(id);
                }
            }
        }
        self.fingers = match digits {
            [Some(l), Some(r)] if can_grip => Some([l, r].map(|id| Joint { id, previous: None })),
            _ => None,
        };
        if let [Some(n), Some(h), Some(l), Some(r)] = joints {
            self.drivers = Some([n, h, l, r]);
        }
    }

    fn expression(&mut self, weights: [f32; 10], shapes: &mut Query<&mut MorphWeights>) {
        self.channels.retain(|&id| {
            let Ok(mut w) = shapes.get_mut(id) else {
                return false;
            };
            if !matches!(w.weights().len(), 10 | 11) {
                return false;
            }
            if w.weights()[..10] != weights {
                w.weights_mut()[..10].copy_from_slice(&weights);
            }
            if w.weights().get(10).is_some_and(|v| *v != 0.) {
                w.weights_mut()[10] = 0.;
            }
            true
        });
    }
}

pub(crate) fn blink(t: u64, seed: u64) -> f32 {
    // Two unequal intervals, 50 ms closing, a short hold and slower release.
    match (t + seed * 83) % 419 {
        0 | 181 => 0.24,
        1 | 182 => 0.79,
        2..=3 | 183..=184 => 1.,
        4 | 185 => 0.81,
        5 | 186 => 0.51,
        6 | 187 => 0.26,
        7 | 188 => 0.08,
        _ => 0.,
    }
}

fn passing_look(root: &Transform, peer: Vec3) -> Option<(f32, Vec2)> {
    let p = root.rotation.inverse() * (peer - root.translation);
    if p.z < -0.45 || p.z > 6.5 || p.x.abs() > 3. || p.y.abs() > 1.7 {
        return None;
    }
    let lead = ((6.5 - p.z) / 1.8).clamp(0., 1.) * ((p.z + 0.45) / 1.45).clamp(0., 1.);
    let aim = Vec2::new(
        p.x.atan2(p.z.max(0.5)),
        (-p.y).atan2(p.xz().length().max(0.5)),
    );
    Some((p.length_squared(), aim * lead))
}

pub(crate) fn lake_faces(
    sim: Res<SimRes>,
    dt: Res<FrameSimDelta>,
    kids: Query<&Children>,
    names: Query<&Name>,
    mut actors: Query<(Entity, &LakeResident, &Transform, &mut Presence)>,
    mut shapes: Query<&mut MorphWeights>,
) {
    if sim.0.active_region != jianghu_world::WorldRegionId::LinanWestLake {
        return;
    }
    let s = &sim.0;
    for (root, who, tf, mut face) in &mut actors {
        face.bind(root, &kids, &names, &shapes);
        let actor = |x, y, z| Vec3::new(super::m(x), super::m(y), super::m(z));
        let p = &s.player;
        let nearest = s
            .life_sim
            .regional_citizens
            .iter()
            .filter(|r| r.region == s.active_region && r.id != who.0)
            .map(|r| actor(r.x_mm, r.y_mm, r.z_mm))
            .chain([actor(p.x_mm, p.elevation_mm, p.z_mm)])
            .filter_map(|peer| passing_look(tf, peer))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let aim = nearest.map_or(Vec2::new(0., 0.048), |(_, v)| v);
        face.gaze.follow(aim, dt.seconds);
        face.grip = [0.35, 0.38];
        let nod = face.gaze.head.x.abs().min(0.36);
        // Several exports persist a broad grin and open jaw as defaults.
        // A greeting here is a glance, never a spoken line.
        face.expression(
            [
                blink(s.tick, u64::from(who.0)),
                0.035 + 0.27 * nod,
                0.,
                0.12 * nod,
                0.,
                0.,
                0.,
                0.,
                0.,
                0.,
            ],
            &mut shapes,
        );
    }
}

// Look toward the next person on the approach. Once aboard, use the
// visible crossing as a landmark. Never steer the simulation or the lens.
pub(crate) fn lake_hero(
    sim: Res<SimRes>,
    dt: Res<FrameSimDelta>,
    players: Query<&Transform, With<super::PlayerRoot>>,
    mut heroes: Query<(Entity, &Transform, &mut Presence), With<super::PlayerSkinnedRig>>,
    kids: Query<&Children>,
    names: Query<&Name>,
    shapes: Query<&mut MorphWeights>,
) {
    use jianghu_world::linan as lake;
    let Ok((e, rig, mut face)) = heroes.single_mut() else {
        return;
    };
    let s = &sim.0;
    let p = &s.player;
    if s.active_region != jianghu_world::WorldRegionId::LinanWestLake
        || p.action_ticks > 0
        || p.hp <= 0
    {
        face.gaze = Gaze::default();
        face.idle = true;
        return;
    }
    let Ok(root) = players.single() else {
        return;
    };
    face.idle = false;
    face.bind(e, &kids, &names, &shapes);
    let tf = root.mul_transform(*rig);
    let aim = if let jianghu_sim::festivals::WestPier::Sailing { elapsed, .. } =
        s.festivals.west_pier
    {
        let q = Vec3::new(
            super::m(lake::X),
            super::m(lake::PIER.top) + 1.5,
            super::m(lake::Z),
        );
        let d = tf.rotation.inverse() * (q - tf.translation);
        let weight = (elapsed as f32 / 62.).min(1.) * ((720. - elapsed as f32) / 72.).clamp(0., 1.);
        // Track only while the landmark is forward. Fade out behind the
        // shoulders so the head never snaps through an angle wrap.
        let ahead = ((d.z / d.length().max(0.01) + 0.4) * 2.).clamp(0., 1.);
        Vec2::new(d.x.atan2(d.z.max(0.6)).clamp(-0.78, 0.78) * ahead, -0.061) * weight
    } else {
        s.life_sim
            .regional_citizens
            .iter()
            .filter(|r| r.region == s.active_region)
            .filter_map(|r| {
                passing_look(
                    &tf,
                    Vec3::new(super::m(r.x_mm), super::m(r.y_mm), super::m(r.z_mm)),
                )
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(Vec2::new(0., 0.05), |(_, aim)| aim)
    };
    face.gaze.follow(aim, dt.seconds);
    face.grip = if p.anim_state == jianghu_sim::agents::ANIM_RUN {
        [0.66, 0.73]
    } else {
        [0.34, 0.37]
    };
}

// In the imported bind frame, a positive rotation about local Z takes
// local +Y (the optical axis) toward local -X, the character's +X.
fn eye_rotation(e: Vec2) -> Quat {
    Quat::from_rotation_z(e.x) * Quat::from_rotation_x(-e.y)
}

// The original walk twists the four fingers together about the long
// axis. In this rest frame the knuckles need flexion about wrist Z.
pub(crate) fn finger_rotation(left: bool, flex: f32) -> Quat {
    let side = if left { -1. } else { 1. };
    let rest =
        Quat::from_xyzw(-0.123_204, 0.176_767 * side, 0.177_658 * side, 0.960_214).normalize();
    Quat::from_rotation_z(side * flex) * rest
}

pub(crate) fn pose_gaze(mut faces: Query<&mut Presence>, mut joints: Query<&mut Transform>) {
    for mut face in &mut faces {
        if face.idle {
            for joint in face.fingers.iter_mut().flatten() {
                if let Ok(mut tf) = joints.get_mut(joint.id) {
                    joint.reset(&mut tf);
                }
            }
            for joint in face.drivers.iter_mut().flatten() {
                if let Ok(mut tf) = joints.get_mut(joint.id) {
                    joint.reset(&mut tf);
                }
            }
            continue;
        }
        let grip = face.grip;
        if let Some(ids) = &mut face.fingers {
            for (i, joint) in ids.iter_mut().enumerate() {
                if let Ok(mut tf) = joints.get_mut(joint.id) {
                    joint.reset(&mut tf);
                    let raw = tf.rotation;
                    tf.rotation = finger_rotation(i == 0, grip[i]);
                    joint.previous = Some((raw, tf.rotation));
                }
            }
        }
        let Gaze { head: h, eyes: e } = face.gaze;
        let Some(drivers) = &mut face.drivers else {
            continue;
        };
        let turn = |w: f32| Quat::from_rotation_y(h.x * w) * Quat::from_rotation_x(h.y * w);
        // Head looks along +Z. The two eye bones look along +Y, with +Z up.
        let eye = eye_rotation(e);
        for (driver, delta) in drivers.iter_mut().zip([turn(0.32), turn(0.68), eye, eye]) {
            if let Ok(mut tf) = joints.get_mut(driver.id) {
                driver.apply(&mut tf, delta);
            } else {
                face.drivers = None;
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn linan_neighbour_pass_leads_with_eyes_and_only_acknowledges_people_ahead() {
        let body = Transform::IDENTITY;
        let (_, aim) = passing_look(&body, Vec3::new(1.7, 0.3, 3.)).unwrap();
        assert!(aim.x > 0.4 && aim.y < 0.);
        assert!(passing_look(&body, Vec3::new(1.7, 0., -2.)).is_none());
        assert!(passing_look(&body, Vec3::new(1.7, 2.5, 2.)).is_none());
        let mut g = Gaze::default();
        g.follow(aim, 1. / 30.);
        assert!(g.eyes.x > g.head.x);
        let start = g.eyes;
        g.follow(Vec2::ZERO, 0.);
        assert_eq!(start, g.eyes);
        for _ in 0..24 {
            g.follow(aim, 1. / 30.);
        }
        assert!(g.head.x > g.eyes.x);
    }

    #[test]
    fn linan_eyes_follow_a_turn_on_the_imported_joint_axes() {
        let bind = Mat3::from_cols(Vec3::NEG_X, Vec3::Z, Vec3::Y);
        for direction in [-0.16, 0.16] {
            let axis = bind * (eye_rotation(Vec2::new(direction, 0.10)) * Vec3::Y);
            assert_eq!(axis.x.signum(), direction.signum());
            assert!(axis.y < -0.09 && axis.z > 0.96);
        }
        assert_eq!(bind * (eye_rotation(Vec2::ZERO) * Vec3::Y), Vec3::Z);
    }

    #[test]
    fn linan_repeated_frame_does_not_wind_up_a_head_turn() {
        let mut tf = Transform::IDENTITY;
        let mut joint = Joint {
            id: Entity::PLACEHOLDER,
            previous: None,
        };
        let turn = Quat::from_rotation_y(0.17);
        for _ in 0..30 {
            joint.apply(&mut tf, turn);
        }
        assert!(tf.rotation.abs_diff_eq(turn, 1e-6));
        joint.apply(&mut tf, Quat::IDENTITY);
        assert_eq!(tf.rotation, Quat::IDENTITY);
    }
}
