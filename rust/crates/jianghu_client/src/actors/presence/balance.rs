//! Counterbalance over the skiff. The steering path and roll are
//! inputs. Nothing here advances a clock or moves a support point.
use super::*;
use jianghu_world::linan as lake;

// Centre differencing the quantized path one tick apart can produce
// implausible spikes. Measure a 600 ms arc around this instant, using
// integer differences before converting to metres.
fn acceleration(tick: u16) -> Vec3 {
    const H: u16 = 18;
    let at = |t| {
        let (x, _, z) = lake::passenger_skiff(lake::lap_progress(t));
        IVec2::new(x, z)
    };
    let delta = at(tick.saturating_sub(H)) - 2 * at(tick)
        + at(tick.saturating_add(H).min(lake::PASSAGE_TICKS));
    let acc = delta.as_vec2() * (0.001 * (60. / f32::from(H)).powi(2));
    Vec3::new(acc.x, 0., acc.y)
}

#[derive(Default, Clone, Copy)]
pub(super) struct Response {
    pub lean: Vec2,
    pub ease: f32,
    pub turn: f32,
}

impl Response {
    pub(super) fn aboard(elapsed: u16, body: Quat, deck: Quat) -> Self {
        // Resolve in the character's own axes. A straight acceleration
        // produces forward lean, a turn brings the inside shoulder down.
        // The pelvis is kept upright by the legs so include only part of
        // the tilt of the sole plane. Ease out before transferring to land.
        let u = f32::from(elapsed.min(lake::PASSAGE_TICKS.saturating_sub(elapsed)));
        let t = (u / 58.).min(1.);
        let ease = t * t * (3. - 2. * t);
        let accel = body.inverse() * acceleration(elapsed);
        let slope = body.inverse() * (deck * Vec3::Y - Vec3::Y);
        let lean = (accel.xz() * 0.028 + slope.xz() * 0.82).clamp_length_max(0.110) * ease;
        Self {
            lean,
            ease,
            turn: 0.,
        }
    }

    fn changes(self) -> [Quat; 10] {
        let (x, z) = (self.lean.x, self.lean.y);
        // Distribute the bend up the spine. Lift an arm a little on
        // the outside of the turn. The free elbows and wrists trail it.
        let q = Quat::from_scaled_axis;
        let arm = |side: f32| {
            let out = (0.085 * self.ease - side * x * 0.83).max(0.);
            let advance = 0.032 * self.ease + side * 0.49 * x - z;
            [
                q(Vec3::new(0., -side * advance * 0.34, side * out * 0.20)),
                q(Vec3::new(-advance, 0., side * out)),
                q(Vec3::new(
                    -0.124 * self.ease + z,
                    side * 0.051 * self.ease,
                    -side * out * 0.33,
                )),
                q(Vec3::new(0.098 * self.ease, 0., -side * out * 0.53)),
            ]
        };
        let [l0, l1, l2, l3] = arm(1.);
        let [r0, r1, r2, r3] = arm(-1.);
        [
            q(Vec3::new(0.60 * z, 0.45 * self.turn, -0.60 * x)),
            q(Vec3::new(0.40 * z, 0.55 * self.turn, -0.40 * x)),
            l0,
            l1,
            l2,
            l3,
            r0,
            r1,
            r2,
            r3,
        ]
    }
}

// Gu's export carries both hands as if he were still tending a tray.
// Follow the distance along the stride in body space instead of playing
// a second cycle. A damped hand follows the advancing elbow. Repeated
// renders without a step re-use the exact same correction.
#[derive(Default)]
pub(super) struct Swing {
    pub dt: f32,
    following: [Option<f32>; 2],
}

impl Swing {
    fn hand(&mut self, side: usize, reach: f32) -> ([Quat; 4], f32) {
        // On the fitted walk the wrists range from -0.062 to 0.310 m
        // forward of the respective shoulder. The idle breath is near
        // the midpoint. Avoid extrapolating through an abrupt turn.
        let phase = ((reach - 0.126) / 0.184).clamp(-1., 1.);
        let follower = self.following[side].get_or_insert(phase);
        *follower += (phase - *follower) * (1. - (-12. * self.dt.clamp(0., 0.2)).exp());
        let drag = (phase - *follower).clamp(-0.50, 0.50);
        let turn = Quat::from_rotation_x;
        let drop = 0.075 * phase + 0.016;
        // Keep the sampled shoulder rhythm. Reduce elbow flexion,
        // then let the palm pitch beyond the cuff at the forward limit.
        (
            [
                turn(0.25 * drop),
                turn(0.75 * drop),
                turn(0.398 + 0.042 * phase),
                turn(0.122 + 0.058 * phase + 0.218 * drag),
            ],
            0.587 - 0.060 * phase + 0.073 * drag + 0.021 * side as f32,
        )
    }
}

pub(super) struct Balance {
    hips: Entity,
    chain: [Joint; 10],
    pub response: Response,
}

const LINKS: [&str; 11] = [
    "Hips",
    "Spine",
    "Chest",
    "L_Shoulder",
    "L_UpperArm",
    "L_Forearm",
    "L_Hand",
    "R_Shoulder",
    "R_UpperArm",
    "R_Forearm",
    "R_Hand",
];

impl Balance {
    pub(super) fn bind(
        root: Entity,
        kids: &Query<&Children>,
        names: &Query<&Name>,
    ) -> Option<Box<Self>> {
        let mut found = [None; 11];
        for id in kids.iter_descendants(root) {
            if let Ok(n) = names.get(id)
                && let Some(index) = LINKS.iter().position(|&k| k == n.as_str())
            {
                found[index] = Some(id);
            }
        }
        if found.iter().any(Option::is_none) {
            return None;
        }
        Some(Box::new(Self {
            hips: found[0]?,
            chain: std::array::from_fn(|i| Joint {
                id: found[i + 1].unwrap(),
                previous: None,
            }),
            response: Response::default(),
        }))
    }

    pub(super) fn pose(
        &mut self,
        joints: &mut Query<&mut Transform>,
        swing: Option<&mut Swing>,
        grip: &mut [f32; 2],
    ) {
        let active = swing.is_some() || self.response.ease > 0.;
        if !active && self.chain[0].previous.is_none() {
            return;
        }
        let Ok(hips) = joints.get(self.hips) else {
            return;
        };
        let mut base = hips.rotation;
        let Ok(mut chain) = joints.get_many_mut(self.chain.map(|c| c.id)) else {
            return;
        };
        for (joint, tf) in self.chain.iter_mut().zip(&mut chain) {
            joint.reset(tf);
        }
        if !active {
            return;
        }
        let mut chest = base;
        let mut rotations = self.response.changes();
        if let Some(swing) = swing {
            let torso = base * chain[0].rotation * chain[1].rotation;
            for (side, start) in [2, 6].into_iter().enumerate() {
                let upper = torso * chain[start].rotation * chain[start + 1].rotation;
                let elbow = upper * chain[start + 2].translation;
                let wrist =
                    elbow + upper * chain[start + 2].rotation * chain[start + 3].translation;
                let (arm, curl) = swing.hand(side, wrist.z);
                rotations[start..start + 4].copy_from_slice(&arm);
                grip[side] = curl;
            }
        }
        for (i, joint) in self.chain.iter_mut().enumerate() {
            let tf = &mut chain[i];
            if i == 2 || i == 6 {
                base = chest
            }
            // Express a body-space turn about the actual sampled
            // joint axes including any upstream corrections.
            let rest = base * tf.rotation;
            let delta = rest.inverse() * rotations[i] * rest;
            joint.apply(tf, delta);
            base = (base * tf.rotation).normalize();
            if i == 1 {
                chest = base
            }
        }
    }
}

// The landmark ahead moves around the passenger as the bow turns.
// Let the western houseboat catch the eye after the arch slips past.
// Using the eye position matters on the crest of the high bridge.
pub(super) fn landmark(tf: Transform, elapsed: u16) -> Vec2 {
    let m = |x: i32| x as f32 * 0.001;
    let origin = tf.translation + Vec3::Y * 1.61;
    let aim = |(x, z): (i32, i32), height: f32| {
        let d = tf.rotation.inverse() * (Vec3::new(m(x), height, m(z)) - origin);
        let blend = ((d.z / d.length().max(0.01) - 0.04) / 0.49).clamp(0., 1.);
        let fade = blend * blend * (3. - 2. * blend);
        let pitch = (-d.y).atan2(d.xz().length());
        Vec2::new(
            d.x.atan2(d.z.max(0.6)).clamp(-0.78, 0.78),
            pitch.clamp(-0.18, 0.16),
        ) * fade
    };
    let (z, h) = lake::section(lake::SEGMENTS / 2);
    let bridge = aim((lake::X, z), m(h) + 1.36);
    let boat = aim(lake::HOUSEBOATS[0], m(lake::WATER_Y) + 1.24);
    let weight = (elapsed as f32 / 62.).min(1.)
        * (f32::from(lake::PASSAGE_TICKS.saturating_sub(elapsed)) / 72.).min(1.);
    // Choose a target by the swept arc. A sum of angles can point
    // past two landmarks or track the space between them.
    let arc = f32::from(lake::lap_progress(elapsed)) * 0.0001;
    let handoff = |a: f32| {
        let t = a.clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let west = handoff((arc - 0.18) / 0.08) * handoff((0.75 - arc) / 0.085);
    bridge.lerp(boat, west) * weight
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linan_balance_turns_into_acceleration_and_unwinds_at_both_landings() {
        let mut peak = 0_f32;
        let mut old = Vec2::ZERO;
        for t in 0..=lake::PASSAGE_TICKS {
            let arc = f32::from(lake::lap_progress(t)) * std::f32::consts::TAU / 10000.;
            let body = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 + arc);
            let deck = body * Quat::from_rotation_y(std::f32::consts::PI);
            let p = Response::aboard(t, body, deck);
            assert!(p.lean.distance(old) < 0.012, "sudden load at {t}");
            assert!(p.changes().into_iter().all(|q| q.is_normalized()));
            if t == 360 {
                assert!(p.lean.x > 0.06 && p.lean.y.abs() < 0.006);
            }
            if t == 0 || t == lake::PASSAGE_TICKS {
                assert_eq!(p.lean, Vec2::ZERO);
                assert!(p.changes().into_iter().all(|q| q == Quat::IDENTITY));
            }
            peak = peak.max(p.lean.length());
            old = p.lean;
        }
        assert!((0.070..=0.111).contains(&peak));
        let lee = |roll| Response::aboard(240, Quat::IDENTITY, Quat::from_rotation_z(roll));
        assert!((lee(-0.027).lean.x - lee(0.027).lean.x) > 0.036);
    }

    #[test]
    fn linan_look_reaches_both_landmarks_without_spinning_at_the_turn() {
        let mut old = Vec2::ZERO;
        let mut seen = [false; 2];
        for t in 0..=lake::PASSAGE_TICKS {
            let angle = f32::from(lake::lap_progress(t)) * std::f32::consts::TAU / 10000.;
            let (x, y, z) = lake::passenger_skiff(lake::lap_progress(t));
            let body = Transform::from_xyz(x as f32 * 0.001, y as f32 * 0.001, z as f32 * 0.001)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 + angle));
            let q = landmark(body, t);
            if matches!(t, 90 | 360 | 616) {
                let (z, h) = lake::section(lake::SEGMENTS / 2);
                let target = if t == 360 {
                    let (x, z) = lake::HOUSEBOATS[0];
                    Vec3::new(
                        x as f32 * 0.001,
                        lake::WATER_Y as f32 * 0.001 + 1.24,
                        z as f32 * 0.001,
                    )
                } else {
                    Vec3::new(
                        lake::X as f32 * 0.001,
                        h as f32 * 0.001 + 1.36,
                        z as f32 * 0.001,
                    )
                };
                let ray = body.rotation
                    * Quat::from_rotation_y(q.x)
                    * Quat::from_rotation_x(q.y)
                    * Vec3::Z;
                assert!(
                    ray.dot((target - body.translation - Vec3::Y * 1.61).normalize()) > 0.99999
                );
            }
            if q.y < -0.04 && q.x.abs() < 0.24 {
                seen[0] = true
            }
            if q.y > 0.034 && q.x.abs() < 0.24 {
                seen[1] = true
            }
            assert!(old.distance(q) < 0.075, "aim change {old:?}->{q:?} at {t}");
            old = q;
        }
        assert_eq!(seen, [true, true]);
        assert_eq!(old, Vec2::ZERO);
    }
    #[test]
    fn linan_boatman_drops_the_tending_pose_and_trails_the_elbow_on_a_stride() {
        let mut swing = Swing {
            dt: 1. / 60.,
            ..default()
        };
        let arm = Vec3::new(-0.034, -0.226, 0.082);
        let low = Vec3::new(0.023, -0.076, 0.228);
        let reach = arm.z + low.z;
        let (arm_turn, curl) = swing.hand(1, reach);
        let [a, b, c, d] = arm_turn;
        let palm = a * b * arm + a * b * c * low;
        assert!(
            palm.y < -0.385 && palm.z > 0.14 && palm.z < 0.23,
            "{palm:?}"
        );
        assert!((0.49..0.65).contains(&curl));
        assert!(((palm - a * b * arm).length() - low.length()).abs() < 1e-6);
        let rear = swing.hand(1, -0.06);
        assert!(rear.1 > curl);
        assert!(swing.hand(0, reach).0[3].abs_diff_eq(d, 1e-6));
        swing.dt = 0.;
        for _ in 0..16 {
            assert_eq!(swing.hand(1, -0.06), rear)
        }
        let mut slow = Swing {
            dt: 1. / 60.,
            ..default()
        };
        slow.hand(1, reach);
        let mut smooth = Swing {
            dt: 1. / 30.,
            ..default()
        };
        smooth.hand(1, reach);
        for _ in 0..15 {
            slow.hand(1, -0.06);
            let fine = slow.hand(1, -0.06);
            let coarse = smooth.hand(1, -0.06);
            assert!(fine.0[3].abs_diff_eq(coarse.0[3], 1e-6));
            assert!((fine.1 - coarse.1).abs() < 1e-6);
        }
    }

    #[test]
    fn linan_aboard_paused_chain_and_return_to_walk_preserve_the_sampled_rotations() {
        let mut world = World::new();
        // The fixed product of joint rotations is only valid when no
        // twist bones intervene. Test the actual fitted actor's hierarchy.
        use std::io::Read;
        let mut file = std::fs::File::open(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../assets/models/m38_chars/song_hero_xingzhe_27j_fit.glb"),
        )
        .unwrap();
        let mut head = [0u8; 20];
        file.read_exact(&mut head).unwrap();
        assert_eq!(&head[..4], b"glTF");
        let size = u32::from_le_bytes(head[12..16].try_into().unwrap()) as usize;
        assert!(size < 2_000_000);
        let mut payload = vec![0u8; size];
        file.read_exact(&mut payload).unwrap();
        let glb: serde_json::Value = serde_json::from_slice(&payload).unwrap();
        let nodes = glb["nodes"].as_array().unwrap();
        let idx = LINKS.map(|name| nodes.iter().position(|n| n["name"] == name).unwrap());
        let base = idx.map(|id| {
            Quat::from_array(serde_json::from_value(nodes[id]["rotation"].clone()).unwrap())
                .normalize()
        });
        let parent = [0, 1, 2, 3, 4, 5, 2, 7, 8, 9];
        let bones = base.map(|q| world.spawn(Transform::from_rotation(q)).id());
        let hips = bones[0];
        let ids: [Entity; 10] = std::array::from_fn(|i| bones[i + 1]);
        let rest: [Quat; 10] = base[1..].try_into().unwrap();
        for (i, &p) in parent.iter().enumerate() {
            assert!(
                nodes[idx[p]]["children"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|child| *child == idx[i + 1])
            );
            world.entity_mut(ids[i]).insert(ChildOf(bones[p]));
        }
        let response = Response {
            lean: Vec2::new(0.081, -0.042),
            ease: 1.,
            turn: 0.145,
        };
        let passenger = world
            .spawn(Presence {
                carriage: Some(Box::new(Balance {
                    hips,
                    chain: ids.map(|id| Joint { id, previous: None }),
                    response,
                })),
                ..default()
            })
            .id();
        let read = |world: &World| ids.map(|id| world.get::<Transform>(id).unwrap().rotation);
        world.run_system_cached(pose_gaze).unwrap();
        let first = read(&world);
        assert_ne!(rest, first);
        let changes = response.changes();
        let mut expected = [base[0]; 11];
        let mut corrected = [base[0]; 11];
        for (i, p) in parent.into_iter().enumerate() {
            expected[i + 1] = changes[i] * expected[p] * rest[i];
            corrected[i + 1] = corrected[p] * first[i];
            assert!(
                expected[i + 1].dot(corrected[i + 1]).abs() > 0.99999,
                "{}",
                LINKS[i + 1]
            );
        }
        for _ in 0..24 {
            world.run_system_cached(pose_gaze).unwrap();
            assert_eq!(first, read(&world));
        }
        // A fresh authored wrist key must survive the transition too.
        let wrist = Quat::from_rotation_z(-0.18);
        world.get_mut::<Transform>(ids[5]).unwrap().rotation = wrist;
        world
            .get_mut::<Presence>(passenger)
            .unwrap()
            .carriage
            .as_mut()
            .unwrap()
            .response = Response::default();
        world.run_system_cached(pose_gaze).unwrap();
        let mut expected = rest;
        expected[5] = wrist;
        assert_eq!(expected, read(&world));
    }
}
