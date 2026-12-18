//! Sleeve room in a fitted coat. Work in the rest frame of the pelvis,
//! after sampling and reaching. No queries against every other actor or
//! their triangles. Restoring the input first matters for held poses.
use bevy::{mesh::skinning::SkinnedMesh, prelude::*};

pub(crate) mod flow;
pub(crate) mod pleats;
use pleats::Pleats;

const CHAIN: [usize; 12] = [9, 10, 11, 12, 13, 14, 15, 21, 22, 23, 24, 25];
const NAMES: [&str; 12] = [
    "Spine",
    "Chest",
    "L_Shoulder",
    "L_UpperArm",
    "L_Forearm",
    "L_Hand",
    "L_Fingers",
    "R_Shoulder",
    "R_UpperArm",
    "R_Forearm",
    "R_Hand",
    "R_Fingers",
];

#[derive(Component)]
pub(crate) struct Sleeves {
    chain: [Entity; 12],
    pelvis: Transform,
    apron: bool,
    gu: bool,
    hold: [f32; 2],
    last: [Option<([Quat; 2], [Quat; 2])>; 2],
}

impl Sleeves {
    /// The customer works with his left hand, the merchant with his right.
    pub(crate) fn reserve(&mut self, right: bool, reach: f32) {
        self.hold[usize::from(right)] = smooth(0.65, 1., reach);
    }
}

pub(crate) fn bind(
    mut commands: Commands,
    parts: Query<(&SkinnedMesh, &ChildOf), Added<SkinnedMesh>>,
    names: Query<&Name>,
    parents: Query<&ChildOf>,
    residents: Query<&crate::wave1_render::LakeResident>,
) {
    for (skin, parent) in &parts {
        if skin.joints.len() != 27 {
            continue;
        }
        let Ok(n) = names.get(parent.parent()) else {
            continue;
        };
        if n.as_str() == flow::NODE {
            if let Some(&head) = skin
                .joints
                .iter()
                .find(|&&e| names.get(e).is_ok_and(|n| n.as_str() == "Head"))
            {
                commands.entity(parent.parent()).try_insert(flow::Ties {
                    head,
                    swing: default(),
                });
            }
            continue;
        }
        if let Some(panel) = Pleats::bind(n.as_str(), skin, &names) {
            commands.entity(parent.parent()).try_insert(panel);
            continue;
        }
        // A single right cuff per fitted actor. Dimensions are in metres,
        // independent of where and at what scale the instance was placed.
        let (height, depth, pitch, apron) = match n.as_str() {
            "song_merchant_zhang_27j_Cuff_R" => (0.9150, -0.1087, -0.34706, true),
            "song_hero_xingzhe_27j_Cuff_R" => (0.9440, -0.1175, -0.34563, false),
            "song_scholar_su_27j_Cuff_R" => (0.9341, -0.1130, -0.3464, false),
            "song_constable_zhan_27j_Cuff_R" => (0.9681, -0.1185, -0.3460, false),
            _ => continue,
        };
        let chain = CHAIN.map(|j| skin.joints[j]);
        if chain
            .iter()
            .zip(NAMES)
            .all(|(&e, expected)| names.get(e).is_ok_and(|n| n.as_str() == expected))
        {
            let pelvis =
                Transform::from_xyz(0., height, depth).with_rotation(Quat::from_rotation_x(pitch));
            commands.entity(skin.joints[0]).try_insert(Sleeves {
                chain,
                pelvis,
                apron,
                gu: apron
                    && parents.iter_ancestors(skin.joints[0]).any(|e| {
                        residents
                            .get(e)
                            .is_ok_and(|who| who.0 == crate::wave1_render::LakeResident::BOATMAN)
                    }),
                hold: [0.; 2],
                last: [None; 2],
            });
        }
    }
}

fn smooth(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Smooth the last few mm of opening to avoid a hinge at the edge.
fn space(limit: f32, p: Vec3, side: f32) -> f32 {
    let d = limit - side * p.x;
    if d <= -0.038 {
        return 0.;
    }
    0.5 * (d + d.hypot(0.01))
}

fn cuff(p: Vec3, side: f32, apron: bool) -> f32 {
    let width = if apron { 0.315 } else { 0.310 };
    // The outside fingers trail the wrist as a stride passes the hip.
    let at_skirt = 0.041 * smooth(1.01, 0.84, p.y);
    space(width + at_skirt, p, side).min(0.126)
        * smooth(1.25, 1.05, p.y)
        * smooth(0.284, 0.115, (p.z + 0.07).abs())
}

// Keep the fore/aft swing. Tilt a segment sideways and let the change in
// vertical drop follow from its length. The wrist may turn back inward.
fn tilt(v: Vec3, dx: f32) -> Quat {
    let sagittal = Vec3::new(0., v.y, v.z);
    let len = sagittal.length();
    let dx = dx * smooth(0.028, 0.092, len);
    if dx.abs() < 0.00001 {
        return Quat::IDENTITY;
    }
    let r = v.length();
    let target = (v.x + dx).clamp(-0.85 * r, 0.85 * r);
    if (target - v.x) * dx <= 0. {
        return Quat::IDENTITY;
    }
    let to = sagittal * ((r * r - target * target).sqrt() / len) + Vec3::X * target;
    Quat::from_rotation_arc(v / r, to / r)
}

// A wrist clear of a sash can still leave the curled fingers or the
// back of a cuff inside the coat. Check them in the bent pose. Fade
// this extra turn away above the waist and away from the torso.
fn trailing(elbow: Vec3, wrist: Vec3, tip: Vec3, side: f32, apron: bool, hold: f32) -> Quat {
    let at_sash = space(if apron { 0.315 } else { 0.310 }, wrist, side)
        * smooth(0.275, 0.137, (wrist.z + 0.043).abs())
        * smooth(1.180, 1.040, wrist.y);
    let at_hem = space(0.302, tip, side)
        * smooth(1.02, 0.9, tip.y)
        * smooth(0.237, 0.148, (tip.z + 0.032).abs());
    let extra = at_sash.max(0.76 * at_hem).min(0.126);
    tilt(wrist - elbow, side * (1. - hold) * extra)
}

fn open(
    [a, e, w, knuckle, tip]: [Vec3; 5],
    side: f32,
    apron: bool,
    hold: f32,
) -> Option<[Quat; 2]> {
    if hold >= 1. {
        return None;
    }
    let upper = space(if apron { 0.314 } else { 0.300 }, e, side).min(0.128)
        * smooth(1.36, 1.11, e.y)
        * smooth(0.302, 0.096, (e.z + 0.07).abs());
    let lower = cuff(w, side, apron)
        .max(0.78 * cuff(knuckle, side, apron))
        .max(0.22 * upper);
    let amount = side * (1. - hold);
    let swing = tilt(e - a, upper * amount);
    let bend = tilt(w - e, (lower - upper) * amount);
    let elbow = a + swing * (e - a);
    let after = |v: Vec3| elbow + bend * (v - e);
    let bend = trailing(elbow, after(w), after(tip), side, apron, hold) * bend;
    (swing != Quat::IDENTITY || bend != Quat::IDENTITY).then_some([swing, bend])
}

// Gu carries his arms close until the cuff actually approaches the
// travelling hand or the pouch. Work on the already-opened chain so
// the fingers get to keep their clearance on the backswing.
fn walking([a, e, w, f, _]: [Vec3; 5], [swing, bend]: [Quat; 2], side: f32) -> [Quat; 2] {
    let elbow = a + swing * (e - a);
    let wrist = elbow + bend * (w - e);
    let fingers = elbow + bend * (f - e);
    let away = smooth(0.039, 0.132, (elbow.z + 0.063).abs());
    let tuck = 0.030 + away * 0.012;
    let follow =
        (0.64 * (side * wrist.x - 0.317)).clamp(0., 0.016) * smooth(0.295, 0.342, side * fingers.x);
    [
        tilt(elbow - a, -side * tuck) * swing,
        tilt(wrist - elbow, side * (tuck - follow)) * bend,
    ]
}

pub(crate) fn restore(mut rigs: Query<&mut Sleeves>, mut limbs: Query<&mut Transform>) {
    for mut rig in &mut rigs {
        for (arm, start) in [3, 8].into_iter().enumerate() {
            if let Some((raw, solved)) = rig.last[arm].take() {
                for k in 0..2 {
                    if let Ok(mut t) = limbs.get_mut(rig.chain[start + k])
                        && t.rotation == solved[k]
                    {
                        t.rotation = raw[k];
                    }
                }
            }
        }
    }
}

pub(crate) fn fit(
    mut rigs: Query<&mut Sleeves>,
    mut limbs: Query<&mut Transform>,
    mut cloth: Query<(&Pleats, &mut MorphWeights)>,
) {
    for (panel, mut weights) in &mut cloth {
        panel.fit(&mut weights, &limbs);
    }
    for mut rig in &mut rigs {
        let protected = std::mem::take(&mut rig.hold);
        let Ok(mut joints) = limbs.get_many_mut(rig.chain) else {
            continue;
        };
        let chest = rig
            .pelvis
            .mul_transform(*joints[0])
            .mul_transform(*joints[1]);
        for (arm, start) in [3, 8].into_iter().enumerate() {
            if protected[arm] >= 1. {
                continue;
            }
            let shoulder = chest.mul_transform(*joints[start - 1]);
            let upper = shoulder.mul_transform(*joints[start]);
            let elbow = upper.mul_transform(*joints[start + 1]);
            let wrist = elbow.mul_transform(*joints[start + 2]);
            let fingers = wrist.mul_transform(*joints[start + 3]);
            let points = [
                upper.translation,
                elbow.translation,
                wrist.translation,
                fingers.translation,
                fingers.transform_point(Vec3::Y * 0.073),
            ];
            let side = if arm == 0 { 1. } else { -1. };
            let opening = open(points, side, rig.apron, protected[arm]);
            let [swing, bend] = if rig.gu && protected[arm] == 0. {
                walking(points, opening.unwrap_or([Quat::IDENTITY; 2]), side)
            } else if let Some(rotations) = opening {
                rotations
            } else {
                continue;
            };
            let raw = [joints[start].rotation, joints[start + 1].rotation];
            let q = swing * upper.rotation;
            let solved = [
                (shoulder.rotation.inverse() * q).normalize(),
                (q.inverse() * bend * elbow.rotation).normalize(),
            ];
            if solved.iter().all(|v| v.is_finite()) {
                joints[start].rotation = solved[0];
                joints[start + 1].rotation = solved[1];
                rig.last[arm] = Some((raw, solved));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qinghe_sleeve_opens_on_either_side_but_never_overrides_the_grip() {
        let left = [
            Vec3::new(0.170, 1.362, -0.102),
            Vec3::new(0.210, 1.126, -0.064),
            Vec3::new(0.221, 0.966, 0.117),
            Vec3::new(0.213, 0.907, 0.199),
            Vec3::new(0.193, 0.839, 0.216),
        ];
        for side in [-1., 1.] {
            let p = left.map(|p| p * Vec3::new(side, 1., 1.));
            let [a, e, w, ..] = p;
            assert!(open(p, side, true, 1.).is_none());
            let [swing, bend] = open(p, side, true, 0.).unwrap();
            let e1 = a + swing * (e - a);
            let w1 = e1 + bend * (w - e);
            assert!(e1.x * side > 0.310 && w1.x * side > 0.275);
            assert!((a.distance(e) - a.distance(e1)).abs() < 1e-6);
            assert!((e.distance(w) - e1.distance(w1)).abs() < 1e-6);
            assert!(open(p.map(|v| v + Vec3::Z * 0.45), side, true, 0.).is_none());
        }
        assert_eq!(tilt(Vec3::X, 0.1), Quat::IDENTITY);
        assert_eq!(tilt(Vec3::ZERO, -0.1), Quat::IDENTITY);
    }

    #[test]
    fn linan_gu_walks_with_lower_elbows_and_keeps_the_fingers_clear() {
        // Near the sash on a forward step. At full reach there is
        // room to bring the hand in. No scaling of the forearm.
        let step = [
            Vec3::new(0.190, 1.342, -0.063),
            Vec3::new(0.314, 1.134, -0.045),
            Vec3::new(0.372, 0.914, 0.035),
            Vec3::new(0.363, 0.814, 0.053),
            Vec3::ZERO,
        ];
        for side in [-1., 1.] {
            let p = step.map(|v| v * Vec3::new(side, 1., 1.));
            let [a, e, w, f, _] = p;
            let [q, d] = walking(p, [Quat::IDENTITY; 2], side);
            let elbow = a + q * (e - a);
            let wrist = elbow + d * (w - e);
            let fingers = elbow + d * (f - e);
            assert!((side * elbow.x - 0.284).abs() < 1e-5);
            assert!((side * wrist.x - 0.356).abs() < 1e-5);
            assert!(elbow.y < e.y && side * fingers.x > 0.330);
            assert!((elbow.distance(wrist) - e.distance(w)).abs() < 1e-6);
        }
    }

    #[test]
    fn qinghe_trailing_curl_and_fold_clear_their_own_side() {
        let elbow = Vec3::new(0.292, 1.158, -0.202);
        let wrist = Vec3::new(0.334, 0.917, -0.086);
        let tip = Vec3::new(0.271, 0.778, -0.081);
        for side in [-1., 1.] {
            let mirror = Vec3::new(side, 1., 1.);
            let [e, w, f] = [elbow, wrist, tip].map(|v| v * mirror);
            let d = trailing(e, w, f, side, false, 0.);
            let q = e + d * (f - e);
            assert!(side * q.x > 0.300);
            assert!((q.distance(e) - f.distance(e)).abs() < 1e-6);
            assert_eq!(trailing(e, w, f, side, false, 1.), Quat::IDENTITY);
        }
        let e = Vec3::new(0.314, 1.137, -0.059);
        let w = Vec3::new(0.179, 1.036, 0.113);
        let f = Vec3::new(0.044, 1.009, 0.155);
        let d = trailing(e, w, f, 1., true, 0.);
        assert!((e + d * (w - e)).x > 0.300);
    }

    #[test]
    fn qinghe_trailing_fingers_clear_the_coat_before_an_order() {
        let low = Vec3::new(0.310, 0.845, 0.034);
        let lifted = low + Vec3::Y * 0.41;
        assert!(0.78 * cuff(low, 1., false) > 0.031);
        assert_eq!(cuff(lifted, 1., false), 0.);
    }

    #[test]
    fn qinghe_repeated_pose_cannot_accumulate_sleeve_corrections() {
        let mut app = App::new();
        let chain = std::array::from_fn(|i| {
            let p = match i {
                2 => Vec3::new(0.17, 1.36, -0.1),
                4 => Vec3::new(0.04, -0.23, 0.04),
                5 => Vec3::new(0.01, -0.16, 0.18),
                6 => Vec3::new(-0.01, -0.06, 0.08),
                _ => Vec3::ZERO,
            };
            app.world_mut().spawn(Transform::from_translation(p)).id()
        });
        app.world_mut().spawn(Sleeves {
            chain,
            pelvis: Transform::IDENTITY,
            apron: true,
            gu: false,
            hold: [0.; 2],
            last: [None; 2],
        });
        app.add_systems(Update, (restore, fit).chain());
        let rot = |a: &App| a.world().get::<Transform>(chain[3]).unwrap().rotation;
        app.update();
        let q = rot(&app);
        assert_ne!(q, Quat::IDENTITY);
        for _ in 0..8 {
            app.update();
            assert_eq!(rot(&app), q);
        }
    }
}
