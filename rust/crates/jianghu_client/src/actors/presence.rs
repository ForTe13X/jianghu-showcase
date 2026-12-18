//! A small performance layer for HM08. No camera input. Read the selected
//! character's neighbours, bind once, then pose the skeleton after sampling.
use crate::{FrameSimDelta, SimRes, wave1_render::LakeResident};
use bevy::prelude::*;
mod balance;

#[derive(Component, Default)]
pub(crate) struct Presence {
    channels: Vec<Entity>,
    drivers: Option<[Joint; 4]>,
    carriage: Option<Box<balance::Balance>>,
    swing: Option<balance::Swing>,
    fingers: Option<[Joint; 2]>,
    palm: Palm,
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

// Every fitted merchant instance has the same underlying mesh. The
// 12th channel is a likeness, so select it by actor, never by outfit
// alone. A different 12-target mesh must be left alone.
pub(crate) const SELLER_BODY: &str = "song_merchant_zhang_27j_BodyMesh";

pub(crate) fn known_face(count: usize, node: Option<&str>) -> bool {
    matches!(count, 10 | 11) || (count == 12 && node == Some(SELLER_BODY))
}

pub(super) fn apply_face(
    weights: &mut Mut<MorphWeights>,
    node: Option<&str>,
    expression: [f32; 10],
    grip: f32,
    boatman: bool,
) -> bool {
    let n = weights.weights().len();
    if !known_face(n, node) {
        return false;
    }
    let mut desired = [0.; 12];
    desired[..10].copy_from_slice(&expression);
    desired[10] = grip;
    desired[11] = if boatman { 1. } else { 0. };
    if weights.weights() != &desired[..n] {
        weights.weights_mut().copy_from_slice(&desired[..n]);
    }
    true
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
        let mut palm = None;
        self.channels.clear();
        for id in kids.iter_descendants(root) {
            if shapes
                .get(id)
                .is_ok_and(|w| known_face(w.weights().len(), names.get(id).ok().map(Name::as_str)))
            {
                self.channels.push(id);
            }
            if let Ok(n) = names.get(id) {
                let label = n.as_str();
                if let Some(binding) = Palm::of(label) {
                    palm = Some(binding);
                }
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
        self.palm = palm.unwrap_or_default();
        self.fingers = match digits {
            [Some(l), Some(r)] if palm.is_some() => {
                Some([l, r].map(|id| Joint { id, previous: None }))
            }
            _ => None,
        };
        if let [Some(n), Some(h), Some(l), Some(r)] = joints {
            self.drivers = Some([n, h, l, r]);
        }
    }

    fn expression(
        &mut self,
        weights: [f32; 10],
        shapes: &mut Query<&mut MorphWeights>,
        names: &Query<&Name>,
        boatman: bool,
    ) {
        self.channels.retain(|&id| {
            let Ok(mut w) = shapes.get_mut(id) else {
                return false;
            };
            apply_face(
                &mut w,
                names.get(id).ok().map(Name::as_str),
                weights,
                0.,
                boatman,
            )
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
        if who.0 == LakeResident::BOATMAN {
            if face.carriage.is_none() {
                face.carriage = balance::Balance::bind(root, &kids, &names);
            }
            face.swing.get_or_insert_default().dt = dt.seconds;
        }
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
            &names,
            who.0 == LakeResident::BOATMAN,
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
    let Ok((e, rig, mut face)) = heroes.single_mut() else {
        return;
    };
    if let Some(upper) = &mut face.carriage {
        upper.response = balance::Response::default();
    }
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
    let aim =
        if let jianghu_sim::festivals::WestPier::Sailing { elapsed, .. } = s.festivals.west_pier {
            if face.carriage.is_none() {
                face.carriage = balance::Balance::bind(e, &kids, &names);
            }
            let boat = crate::m76_atmosphere_wildlife::lake_skiff_transform(
                &s.festivals.lantern_boats[0],
                s.tick as f32 / 60.,
            );
            if let Some(upper) = &mut face.carriage {
                upper.response = balance::Response::aboard(elapsed, tf.rotation, boat.rotation);
            }
            balance::landmark(tf, elapsed)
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
    let head = face.gaze.head;
    let grip = if let Some(upper) = &mut face.carriage {
        let r = &mut upper.response;
        r.turn = 0.28 * head.x * r.ease;
        0.19 * r.ease + 0.42 * r.lean.length()
    } else {
        0.
    };
    face.grip = if p.anim_state == jianghu_sim::agents::ANIM_RUN {
        [0.66, 0.73]
    } else {
        [0.34 + grip, 0.37 + 0.72 * grip]
    };
}

// In the imported bind frame, a positive rotation about local Z takes
// local +Y (the optical axis) toward local -X, the character's +X.
fn eye_rotation(e: Vec2) -> Quat {
    Quat::from_rotation_z(e.x) * Quat::from_rotation_x(-e.y)
}

// The original walk twists the four fingers together about the long
// axis. In this rest frame the knuckles need flexion about wrist Z.
#[derive(Clone, Copy, Default)]
enum Palm {
    #[default]
    Service,
    Scholar,
    Constable,
}

impl Palm {
    fn of(name: &str) -> Option<Self> {
        match name {
            SELLER_BODY | "song_hero_xingzhe_27j_BodyMesh" => Some(Self::Service),
            "song_scholar_su_27j_BodyMesh" => Some(Self::Scholar),
            "song_constable_zhan_27j_BodyMesh" => Some(Self::Constable),
            _ => None,
        }
    }

    fn turn(self, left: bool, flex: f32) -> Quat {
        let side = if left { -1. } else { 1. };
        // Rest orientation of the proximal row in each exported palm.
        let [x, y, z, w] = match self {
            Self::Service => [-0.123_204, 0.176_767, 0.177_658, 0.960_214],
            Self::Scholar => [-0.122_615, 0.174_765, 0.175_561, 0.961_042],
            Self::Constable => [-0.122_226, 0.173_447, 0.174_184, 0.961_580],
        };
        let rest = Quat::from_xyzw(x, y * side, z * side, w).normalize();
        Quat::from_rotation_z(side * flex) * rest
    }
}
pub(crate) fn finger_rotation(left: bool, flex: f32) -> Quat {
    Palm::Service.turn(left, flex)
}

pub(crate) fn pose_gaze(mut faces: Query<&mut Presence>, mut joints: Query<&mut Transform>) {
    for mut face in &mut faces {
        let Presence {
            carriage,
            swing,
            grip,
            ..
        } = &mut *face;
        if let Some(upper) = carriage {
            upper.pose(&mut joints, swing.as_mut(), grip);
        }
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
        let palm = face.palm;
        if let Some(ids) = &mut face.fingers {
            for (i, joint) in ids.iter_mut().enumerate() {
                if let Ok(mut tf) = joints.get_mut(joint.id) {
                    joint.reset(&mut tf);
                    let raw = tf.rotation;
                    tf.rotation = palm.turn(i == 0, grip[i]);
                    joint.previous = Some((raw, tf.rotation));
                }
            }
        }
        let Gaze {
            head: mut h,
            eyes: e,
        } = face.gaze;
        let mut settle = 0.;
        // Share yaw with the chest, stabilise the horizon with the neck.
        if let Some(upper) = &face.carriage {
            h.x -= upper.response.turn;
            h.y -= 0.73 * upper.response.lean.y;
            settle = 0.79 * upper.response.lean.x;
        }
        let Some(drivers) = &mut face.drivers else {
            continue;
        };
        let turn = |w: f32| {
            Quat::from_rotation_z(settle * w)
                * Quat::from_rotation_y(h.x * w)
                * Quat::from_rotation_x(h.y * w)
        };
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
    fn linan_profile_is_local_and_independent_of_gaze_speech_and_grip() {
        let mut world = World::new();
        let mut mesh = |count| {
            world
                .spawn(MorphWeights::new(vec![0.; count], None).unwrap())
                .id()
        };
        let gu = mesh(12);
        let shop = mesh(12);
        let cloth = mesh(12);
        let older = mesh(11);
        let mut smile = [0.; 10];
        smile[0] = 0.83;
        smile[1] = 0.17;
        smile[2] = 0.12;
        let sample = |world: &World, id| world.get::<MorphWeights>(id).unwrap().weights().to_vec();
        let drive = |world: &mut World, id, name, hand, profile| {
            let mut weights = world.get_mut::<MorphWeights>(id).unwrap();
            apply_face(&mut weights, name, smile, hand, profile)
        };
        assert!(drive(&mut world, gu, Some(SELLER_BODY), 0., true));
        assert!(drive(&mut world, shop, Some(SELLER_BODY), 0.72, false));
        assert!(drive(&mut world, older, None, 0.6, false));
        assert!(!drive(&mut world, cloth, Some("SongRiverMantle"), 1., true));
        for id in [gu, shop, older] {
            assert_eq!(&sample(&world, id)[..10], &smile);
        }
        assert_eq!(&sample(&world, gu)[10..], &[0., 1.]);
        assert_eq!(&sample(&world, shop)[10..], &[0.72, 0.]);
        assert_eq!(&sample(&world, older)[10..], &[0.6]);
        assert_eq!(sample(&world, cloth), vec![0.; 12]);
        assert!(drive(&mut world, gu, Some(SELLER_BODY), 0., false));
        assert_eq!(&sample(&world, gu)[10..], &[0., 0.]);
    }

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
    fn linan_relaxed_fingers_match_both_sides_of_the_passing_rigs() {
        use std::io::Read;
        use std::path::Path;
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/models/m38_chars");
        for actor in ["scholar_su", "constable_zhan"] {
            let mut asset =
                std::fs::File::open(dir.join(format!("song_{actor}_27j_fit.glb"))).unwrap();
            let mut header = [0u8; 20];
            asset.read_exact(&mut header).unwrap();
            assert_eq!(&header[16..], b"JSON");
            let len = u32::from_le_bytes(header[12..16].try_into().unwrap()) as usize;
            assert!(len < 1_000_000);
            let mut data = vec![0u8; len];
            asset.read_exact(&mut data).unwrap();
            let doc: serde_json::Value = serde_json::from_slice(&data).unwrap();
            let nodes = doc["nodes"].as_array().unwrap();
            let body = format!("song_{actor}_27j_BodyMesh");
            assert!(nodes.iter().any(|n| n["name"] == body.as_str()));
            let palm = Palm::of(&body).unwrap();
            for (left, name) in [(true, "L_Fingers"), (false, "R_Fingers")] {
                let finger = nodes.iter().find(|n| n["name"] == name).unwrap();
                let rest =
                    Quat::from_array(serde_json::from_value(finger["rotation"].clone()).unwrap())
                        .normalize();
                assert!(palm.turn(left, 0.).abs_diff_eq(rest, 0.000_002));
                let movement = palm.turn(left, 0.35) * rest.inverse();
                let knuckle = movement * Vec3::Y;
                assert!((knuckle.x > 0.) == left && knuckle.y > 0.92 && knuckle.z.abs() < 0.000_01);
            }
        }
        assert!(Palm::of("song_scholar_su_27j_Cuff_L").is_none());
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
