//! Zhou's load. The shape of the bamboo and its fittings share one centreline.
//! One material, one mesh for the shoulder pole and one mesh per basket.
//! The rattle has its own mesh so it can follow the left hand.
use crate::joinery::Batch;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const LASH: f32 = 0.82;
const PAD_RADIUS: f32 = 0.037;
const PAD_SIDES: usize = 16;
const ROPES: f32 = 0.495;
const CANE: Vec3 = Vec3::new(0.44, 0.217, 0.063);
const CORD: Vec3 = Vec3::new(0.58, 0.391, 0.173);
const RED: Vec3 = Vec3::new(0.42, 0.065, 0.029);

fn cane_radius(z: f32) -> f32 {
    0.024 - 0.010 * z * z
}

fn wood(z: f32) -> Vec3 {
    Vec3::new(0., -0.061 * (z / LASH).powi(2), z)
}

fn strand(b: &mut Batch, a: Vec3, d: Vec3, r: f32) {
    let v = d - a;
    b.placed(a, Quat::from_rotation_arc(Vec3::Y, v.normalize()), |b| {
        b.turn(Vec3::ZERO, &[(0., r), (v.length(), r)], 6)
    });
}

// The left hand already performs the peddler's rotating call. Place
// the handle through its palm and let the wrist carry the whole drum.
pub(crate) const LEFT_GRIP: Vec3 = Vec3::new(0.010, -0.059, 0.003);
pub(crate) const DRUM_CENTER: Vec3 = Vec3::new(0., 0.192, 0.);
pub(super) fn rattle() -> Mesh {
    let mut b = Batch::default();
    let center = DRUM_CENTER;
    b.turn(
        Vec3::ZERO,
        &[
            (-0.101, 0.),
            (-0.097, 0.012),
            (-0.081, 0.012),
            (-0.078, 0.009),
            (0.063, 0.009),
            (0.068, 0.013),
            (0.081, 0.013),
            (0.084, 0.009),
            (0.143, 0.009),
            (0.143, 0.),
        ],
        10,
    );
    b.glaze(0, |p, _| if p.y.abs() > 0.065 { RED } else { CANE * 0.84 });
    let start = b.points.len();
    // Two stretched hides bounded by vermilion rims and brass nails.
    b.placed(center, Quat::from_rotation_x(FRAC_PI_2), |b| {
        b.turn(
            Vec3::ZERO,
            &[
                (-0.029, 0.),
                (-0.029, 0.053),
                (-0.032, 0.055),
                (-0.032, 0.061),
                (-0.028, 0.064),
                (-0.021, 0.064),
                (-0.018, 0.061),
                (0., 0.065),
                (0.018, 0.061),
                (0.021, 0.064),
                (0.028, 0.064),
                (0.032, 0.061),
                (0.032, 0.055),
                (0.029, 0.053),
                (0.029, 0.),
            ],
            24,
        )
    });
    b.glaze(start, |p, _| {
        let radius = (p - center).xy().length();
        if radius < 0.054 {
            Vec3::new(0.88, 0.62, 0.31)
        } else if radius < 0.056 {
            CORD
        } else {
            RED
        }
    });
    let first = b.points.len();
    for side in [-1., 1.] {
        for n in 0..12 {
            let (s, c) = (TAU * n as f32 / 12.).sin_cos();
            let p = center + Vec3::new(c * 0.063, s * 0.063, side * 0.023);
            b.turn(p, &[(-0.003, 0.), (0., 0.0035), (0.003, 0.)], 6);
        }
        let at = center + Vec3::X * (side * 0.061);
        let end = at + Vec3::new(0.025 * side, -0.038, 0.01 * side);
        strand(&mut b, at, end, 0.0019);
        b.turn(
            end,
            &[
                (-0.009, 0.),
                (-0.005, 0.007),
                (0., 0.008),
                (0.005, 0.007),
                (0.009, 0.),
            ],
            8,
        );
    }
    b.glaze(first, |p, _| {
        if (p - center).xy().length() > 0.080 {
            RED * 0.6
        } else {
            CORD
        }
    });
    b.mesh()
}

pub(super) fn bamboo() -> Mesh {
    let mut b = Batch::default();
    let mut profile = vec![(-0.922, 0.), (-0.922, 0.012)];
    for i in -10..=10 {
        let z = i as f32 * 0.091;
        profile.push((z, cane_radius(z)));
    }
    profile.extend([(0.922, 0.012), (0.922, 0.)]);
    b.placed(Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), |b| {
        b.turn(Vec3::ZERO, &profile, 10)
    });
    for &z in &[-0.858, -LASH, -0.59, -0.28, 0.28, 0.59, LASH, 0.858] {
        let r = 0.027 - 0.010 * z * z;
        let wide = if z.abs() == LASH { 0.022 } else { 0.007 };
        b.placed(Vec3::Z * z, Quat::from_rotation_x(FRAC_PI_2), |b| {
            b.turn(
                Vec3::ZERO,
                &[
                    (-wide, r * 0.8),
                    (-0.8 * wide, r),
                    (wide * 0.8, r),
                    (wide, r * 0.8),
                ],
                10,
            )
        });
    }
    for (pt, norm) in b.points.iter_mut().zip(&mut b.normals) {
        let z = pt[2];
        pt[1] = wood(z).y + pt[1] * 0.79;
        norm[1] /= 0.79;
        norm[2] += 0.122 * z / (LASH * LASH) * norm[1];
        *norm = Vec3::from(*norm).normalize().to_array();
    }
    b.glaze(0, |p, _| {
        let z = p.z.abs();
        if (z - LASH).abs() < 0.028 || z > 0.858 {
            RED
        } else if (z - 0.28).abs() < 0.01 || (z - 0.59).abs() < 0.01 {
            CANE * 0.62
        } else {
            CANE * (0.95 + 0.13 * (p.x * 1300.).sin())
        }
    });
    // A padded cloth sleeve takes the load at the shoulder. Wrap on
    // the same axis as the cane, with narrow bound ends.
    let start = b.points.len();
    b.placed(Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), |b| {
        b.turn(
            Vec3::ZERO,
            &[
                (-0.104, 0.018),
                (-0.102, 0.029),
                (-0.098, 0.032),
                (-0.089, 0.032),
                (-0.086, 0.030),
                (-0.075, 0.035),
                (-0.048, PAD_RADIUS),
                (0.048, PAD_RADIUS),
                (0.075, 0.035),
                (0.086, 0.030),
                (0.089, 0.032),
                (0.098, 0.032),
                (0.102, 0.029),
                (0.104, 0.018),
            ],
            PAD_SIDES,
        );
    });
    b.glaze(start, |p, _| {
        if p.z.abs() > 0.087 {
            CORD
        } else {
            Vec3::new(0.175, 0.044, 0.021)
        }
    });
    b.mesh()
}

pub(super) fn basket(front: bool) -> Mesh {
    let mut b = Batch::default();
    const N: usize = 24;
    // Sloping reed sides, inner lining and a bound foot. Alternate inside
    // and outside each stave from one course to the next.
    let profile = [
        (-0.161, 0.),
        (-0.161, 0.142),
        (-0.144, 0.142),
        (-0.13, 0.139),
        (0.114, 0.192),
        (0.126, 0.201),
        (0.143, 0.201),
        (0.149, 0.19),
        (0.144, 0.176),
        (-0.108, 0.122),
        (-0.108, 0.),
    ];
    b.turn(Vec3::ZERO, &profile, N);
    for i in 0..N {
        let a = i as f32 * TAU / N as f32;
        let unit = Vec3::new(a.cos(), 0., a.sin());
        strand(
            &mut b,
            0.139 * unit - 0.146 * Vec3::Y,
            0.195 * unit + 0.132 * Vec3::Y,
            0.006,
        );
    }
    b.glaze(0, |p, _| {
        if p.y > 0.11 || p.y < -0.138 {
            CANE * 0.74
        } else {
            CANE * 0.41
        }
    });
    for row in 0..14 {
        let y = -0.124 + row as f32 * 0.0173;
        let r = 0.146 + row as f32 * 0.00375;
        let first = b.points.len();
        b.turn(
            Vec3::ZERO,
            &[(y - 0.0075, r - 0.001), (y + 0.0075, r + 0.001)],
            N * 2,
        );
        let sign = if row % 2 == 0 { 1. } else { -1. };
        for p in &mut b.points[first..] {
            let k = 1. + 0.023 * sign * (p[2].atan2(p[0]) * 12.).cos();
            p[0] *= k;
            p[2] *= k;
        }
        b.glaze(first, |p, _| {
            let lit = 0.83 + 0.13 * sign * (p[2].atan2(p[0]) * 12.).cos();
            if row == 2 || row == 11 {
                RED * lit
            } else {
                CORD * lit
            }
        });
    }
    let first = b.points.len();
    for i in 0..4 {
        let a = TAU * (i as f32 + 0.5) / 4.;
        let u = Vec3::new(a.cos(), 0., a.sin());
        let knot = u * 0.19 + Vec3::Y * 0.135;
        strand(&mut b, knot, Vec3::Y * ROPES, 0.0052);
        strand(
            &mut b,
            knot + Vec3::Y * 0.01,
            u * 0.176 - Vec3::Y * 0.01,
            0.0057,
        );
    }
    b.turn(
        Vec3::ZERO,
        &[
            (ROPES - 0.056, 0.014),
            (ROPES - 0.036, 0.015),
            (ROPES - 0.022, 0.008),
            (ROPES + 0.005, 0.012),
        ],
        8,
    );
    b.glaze(
        first,
        |p, _| if p.y > ROPES - 0.06 { RED } else { CORD * 0.9 },
    );
    // Bolts of dyed cloth in the front, covered tea caddies in the rear.
    if front {
        for (x, z, h, col) in [
            (-0.076, -0.026, 0.189, Vec3::new(0.08, 0.21, 0.25)),
            (0.062, -0.046, 0.151, RED),
            (0.011, 0.078, 0.202, CORD),
        ] {
            let first = b.points.len();
            b.turn(
                Vec3::new(x, 0., z),
                &[
                    (-0.04, 0.054),
                    (h - 0.007, 0.060),
                    (h, 0.051),
                    (h, 0.013),
                    (h - 0.01, 0.012),
                    (h - 0.01, 0.),
                ],
                16,
            );
            b.glaze(first, |p, _| {
                if (p.y - h + 0.025).abs() < 0.007 {
                    CORD
                } else {
                    col
                }
            });
        }
    } else {
        for (x, col) in [
            (-0.081, Vec3::new(0.077, 0.166, 0.121)),
            (0.081, Vec3::new(0.34, 0.122, 0.048)),
        ] {
            let first = b.points.len();
            b.turn(
                Vec3::X * x,
                &[
                    (-0.022, 0.064),
                    (0.108, 0.083),
                    (0.152, 0.072),
                    (0.167, 0.049),
                    (0.178, 0.048),
                    (0.179, 0.055),
                    (0.19, 0.054),
                    (0.192, 0.014),
                    (0.202, 0.014),
                    (0.202, 0.),
                ],
                16,
            );
            b.glaze(first, |p, _| if p.y > 0.175 { col * 0.52 } else { col });
        }
    }
    b.mesh()
}

use super::{
    Live72JBonePart, Live72JBoneRig, Live72JGaitState, RoadRole, RoadTravelerPropKind as Part,
    RoadTravelerPropVis, RoadTravelerVis,
};

const HOLD: f32 = 0.36;
// A vertex on the crest of the 1.420 m ring. Its blend and morph
// deltas are checked against the shipped rig below. Evaluate one point
// in the live pose instead of skinning the entire robe on the CPU.
const CREST: Vec3 = Vec3::new(-0.135, 1.420, 0.);
fn seam(spine: Transform, clavicle: Transform, neck: Transform, broad: f32, stoop: f32) -> Vec3 {
    let p = CREST
        + Vec3::new(-0.014_086_413, 0., 0.) * broad
        + Vec3::new(0., -0.004_793_293, -0.004_360_565) * stoop;
    let back = spine.transform_point(p - Vec3::new(0., 1.300, 0.002));
    let arm = clavicle.transform_point(p - Vec3::new(-0.055, 1.405, 0.004));
    let collar = neck.transform_point(p - Vec3::new(0., 1.445, 0.002));
    back * 0.536_854_4 + arm * 0.256_663_17 + collar * 0.206_482_46
}

fn contact() -> Vec3 {
    // Seat the load on the inboard face of the padded sleeve. Work on
    // the same polygon as the mesh, allowing 0.2 mm of cloth compression.
    let (x, y) = (TAU / PAD_SIDES as f32).sin_cos();
    Vec3::NEG_Y.lerp(Vec3::new(x, -y, 0.), 0.92) * PAD_RADIUS + Vec3::Y * 0.0002
}

#[derive(Clone, Copy)]
struct Load {
    pole: Transform,
    baskets: [Transform; 2],
}
impl Load {
    fn new(support: Vec3, yaw: f32, phase: f32, env: f32) -> Self {
        // Pitch around the loaded seam, then suspend both baskets.
        let turn = Quat::from_rotation_y(yaw);
        let tilt = (phase * 2.).sin() * env * 0.023;
        let axis = turn * Quat::from_rotation_x(tilt);
        let pole = Transform::from_translation(support - axis * contact()).with_rotation(axis);
        let baskets = [-1i8, 1].map(|s| {
            let side = f32::from(s);
            let line = pole.transform_point(notch(s));
            let swing = turn
                * Quat::from_euler(
                    EulerRot::XYZ,
                    (phase + side * 0.6).sin() * 0.085 * env,
                    0.,
                    (2. * phase).sin() * 0.045 * side * env,
                );
            Transform::from_translation(line - swing * KNOT).with_rotation(swing)
        });
        Self { pole, baskets }
    }
    fn placement(self, part: Part) -> Option<Transform> {
        match part {
            Part::CarryingPole => Some(self.pole),
            Part::PeddlerBasket { side_z } => Some(self.baskets[usize::from(side_z > 0)]),
            _ => None,
        }
    }
}

pub(super) fn at_rest(part: Part) -> Transform {
    Load::new(CREST, 0., 0., 0.)
        .placement(part)
        .unwrap_or_default()
}

// Contact poses fitted to the weighted finger pads in citizen_hands.py.
// Both handles run along the width of the palm. The 18 mm drum stick
// takes much more closure than the flattened carrying pole.
pub(crate) fn grips() -> [Quat; 30] {
    let mut out = [Quat::IDENTITY; 30];
    let mut hand =
        |start: usize, sign: f32, [opposition, bend, thumb]: [f32; 3], fingers: [[f32; 3]; 4]| {
            out[start] = Quat::from_euler(EulerRot::YXZ, sign * opposition, bend, -sign * 0.73);
            out[start + 1] = Quat::from_euler(EulerRot::YXZ, 0., 0.14, sign * thumb);
            out[start + 2] = Quat::from_euler(EulerRot::YXZ, 0., 0.08, sign * 1.23);
            for (i, curl) in fingers.into_iter().flatten().enumerate() {
                out[start + 3 + i] = Quat::from_rotation_z(sign * curl);
            }
        };
    hand(
        0,
        -1.,
        [1.634, 0.288, 0.4],
        [
            [0.916, 1.162, 0.806],
            [1.290, 0.986, 0.892],
            [1.120, 0.818, 0.905],
            [0.741, 0.754, 0.656],
        ],
    );
    hand(
        15,
        1.,
        [1.70, 0., 0.054],
        [
            [0.752, 0.602, 0.482],
            [0.947, 0.502, 0.571],
            [0.870, 0.428, 0.384],
            [0.634, 0.246, 0.253],
        ],
    );
    out
}

// Approach from outside the pole with the thumb towards the shoulder.
// Reversing the thumb requires a near half-turn at the wrist and
// collapses the forearm skin even if the socket lands on the pole.
fn grasp() -> Quat {
    let tangent = (0.122 * HOLD / (LASH * LASH)).atan();
    Quat::from_rotation_x(tangent)
        * Quat::from_rotation_z(1.93)
        * Quat::from_rotation_y(std::f32::consts::PI)
}

// Right hand to the pole axis at HOLD in the rest frame.
pub(crate) const PALM: Vec3 = Vec3::new(-0.001, -0.065, 0.003);
pub(crate) fn grip() -> Vec3 {
    wood(HOLD)
}
pub(crate) fn notch(side: i8) -> Vec3 {
    wood(f32::from(side) * LASH)
}
pub(crate) const KNOT: Vec3 = Vec3::new(0., ROPES, 0.);

fn reach(
    load: Load,
    shoulder: Vec3,
    parent: Quat,
    upper: Vec3,
    lower: Vec3,
    twist: Quat,
) -> Option<[Quat; 3]> {
    let grip = load.pole.transform_point(grip());
    let palm = load.pole.rotation * grasp();
    let target = grip - palm * PALM;
    if upper.length() < 0.06 || lower.length() < 0.06 {
        return None;
    }
    let (elbow, wrist) = crate::loco_sota::solve_living_leg_ik(
        shoulder,
        target,
        upper.length(),
        lower.length(),
        Vec3::new(-0.74, -1., 0.),
    );
    let aim = |from: Vec3, to: Vec3| {
        Some(Quat::from_rotation_arc(
            from.try_normalize()?,
            to.try_normalize()?,
        ))
    };
    let arm = aim(upper, parent.inverse() * (elbow - shoulder))?;
    let elbow_parent = parent * arm;
    let fore = aim(lower, elbow_parent.inverse() * (wrist - elbow))?;
    let hand = (elbow_parent * fore * twist).inverse() * palm;
    Some([arm, fore, hand.normalize()])
}

// Sample current local transforms before Bevy propagates them. Using the
// previous frame's GlobalTransform would make the load lag on turns.
fn fit(
    b: &Live72JBoneRig,
    bones: &mut Query<&mut Transform, With<Live72JBonePart>>,
    shape: Option<&MorphWeights>,
    phase: f32,
    env: f32,
) -> Option<Load> {
    let mut spine = Transform::IDENTITY;
    for part in [b.pelvis, b.spine, b.spine02, b.spine03] {
        spine = spine.mul_transform(*bones.get(part?).ok()?);
    }
    let parent = spine.mul_transform(*bones.get(b.clav_r?).ok()?);
    let neck = spine.mul_transform(*bones.get(b.neck01?).ok()?);
    let (broad, stoop) = match shape.map(MorphWeights::weights) {
        Some([_, b, _, a, ..]) => (*b, *a),
        _ => (0., 0.),
    };
    let support = seam(spine, parent, neck, broad, stoop);
    let shoulder = parent.transform_point(bones.get(b.arm_r?).ok()?.translation);
    let forward = parent.rotation * Vec3::Z;
    let load = Load::new(support, forward.x.atan2(forward.z), phase, env);
    let twist = bones.get(b.wrist_twist_r?).ok()?;
    let upper = bones.get(b.fore_r?).ok()?.translation;
    let lower = twist.transform_point(bones.get(b.hand_r?).ok()?.translation);
    if let Some(rot) = reach(
        load,
        shoulder,
        parent.rotation,
        upper,
        lower,
        twist.rotation,
    ) {
        for (e, q) in [b.arm_r?, b.fore_r?, b.hand_r?].into_iter().zip(rot) {
            bones.get_mut(e).ok()?.rotation = q;
        }
    }
    Some(load)
}

// A load belongs to the actor's equipment. Its parts never leave that
// subtree, including the drum that follows the animated left palm.
mod street;

#[derive(Clone)]
#[cfg_attr(test, derive(Default))]
pub(crate) struct Fittings {
    pub(super) pole: Handle<Mesh>,
    pub(super) rattle: Handle<Mesh>,
    pub(super) surface: Handle<StandardMaterial>,
    racks: [Handle<Mesh>; 2],
    bucket: Handle<Mesh>,
    lid: Handle<Mesh>,
}

impl Fittings {
    pub(crate) fn new(meshes: &mut Assets<Mesh>, surface: Handle<StandardMaterial>) -> Self {
        Self {
            pole: meshes.add(bamboo()),
            rattle: meshes.add(rattle()),
            surface,
            racks: [false, true].map(|front| meshes.add(street::rack(front))),
            bucket: meshes.add(street::bucket()),
            lid: meshes.add(street::lid()),
        }
    }

    pub(crate) fn attach(&self, root: &mut EntityCommands, peddler: bool) {
        root.insert(CityLoad { peddler }).with_children(|p| {
            let mut place = |kind, model: &Handle<Mesh>| {
                let mut tf = at_rest(kind);
                tf.translation -= ORIGIN;
                p.spawn((
                    Mounted(kind),
                    Mesh3d(model.clone()),
                    MeshMaterial3d(self.surface.clone()),
                    tf,
                    if kind == Part::RattleDrum {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    },
                ));
            };
            place(Part::CarryingPole, &self.pole);
            if peddler {
                place(Part::RattleDrum, &self.rattle);
            }
            for side_z in [-1, 1] {
                let end = Part::PeddlerBasket { side_z };
                if peddler {
                    place(end, &self.racks[usize::from(side_z > 0)]);
                } else {
                    place(end, &self.bucket);
                    place(end, &self.lid);
                }
            }
        });
    }
}

#[derive(Component)]
pub(crate) struct CityLoad {
    peddler: bool,
}
#[derive(Component)]
pub(crate) struct Mounted(Part);

// The public socket is in the +X actor frame. Regional citizens already
// apply the opposite quarter-turn. Keep the swing entirely below this root.
const ORIGIN: Vec3 = Vec3::new(-0.21, 1.445, 0.);
pub(crate) fn mount() -> Transform {
    let rot = Quat::from_rotation_y(FRAC_PI_2);
    Transform::from_translation(rot * ORIGIN).with_rotation(rot)
}

pub(super) fn drum_grip() -> Transform {
    Transform::from_translation(LEFT_GRIP).with_rotation(Quat::from_rotation_x(FRAC_PI_2))
}

fn drum_pose(
    b: &Live72JBoneRig,
    bones: &Query<&mut Transform, With<Live72JBonePart>>,
) -> Option<Transform> {
    let mut hand = Transform::IDENTITY;
    for part in [
        b.pelvis,
        b.spine,
        b.spine02,
        b.spine03,
        b.clav_l,
        b.arm_l,
        b.fore_l,
        b.wrist_twist_l,
        b.hand_l,
    ] {
        hand = hand.mul_transform(*bones.get(part?).ok()?);
    }
    Some(hand.mul_transform(drum_grip()))
}

fn on_shoulder(
    gait: &Live72JGaitState,
    rig: Option<&Live72JBoneRig>,
    bones: &mut Query<&mut Transform, With<Live72JBonePart>>,
    shapes: &Query<&MorphWeights>,
) -> Load {
    let phase = gait.gait_phase_rad;
    let env = gait.stride_envelope;
    rig.and_then(|b| {
        let shape = b.shape.and_then(|e| shapes.get(e).ok());
        fit(b, bones, shape, phase, env)
    })
    .unwrap_or_else(|| Load::new(CREST, 0., phase, env))
}

pub(crate) fn city_carry(
    carriers: Query<(&Live72JGaitState, Option<&Live72JBoneRig>)>,
    loads: Query<(&ChildOf, &CityLoad, &Children)>,
    shapes: Query<&MorphWeights>,
    mut props: Query<(&Mounted, &mut Transform, &mut Visibility), Without<Live72JBonePart>>,
    mut bones: Query<&mut Transform, With<Live72JBonePart>>,
) {
    if loads.is_empty() {
        return;
    }
    let rest = Live72JGaitState::default();
    let fingers = grips();
    for (owner, kit, children) in &loads {
        let (gait, rig) = carriers.get(owner.parent()).unwrap_or((&rest, None));
        let load = on_shoulder(gait, rig, &mut bones, &shapes);
        let mut drum = None;
        if let Some(b) = rig {
            if kit.peddler {
                drum = drum_pose(b, &bones);
            }
            // Water carriers keep the free left hand in their current gesture.
            let start = if drum.is_some() { 0 } else { 15 };
            for (&finger, &turn) in b.fingers[start..].iter().zip(&fingers[start..]) {
                if let Some(e) = finger
                    && let Ok(mut bone) = bones.get_mut(e)
                {
                    bone.rotation = turn;
                }
            }
        }
        for child in children.iter() {
            let Ok((part, mut tf, mut vis)) = props.get_mut(child) else {
                continue;
            };
            let pose = if part.0 == Part::RattleDrum {
                drum
            } else {
                load.placement(part.0)
            };
            if let Some(mut place) = pose {
                place.translation -= ORIGIN;
                tf.set_if_neq(place);
                vis.set_if_neq(Visibility::Inherited);
            } else {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

pub(crate) fn carry(
    roots: Query<(
        &RoadTravelerVis,
        &Live72JGaitState,
        Option<&Live72JBoneRig>,
        &Children,
    )>,
    shapes: Query<&MorphWeights>,
    mut props: Query<(&RoadTravelerPropVis, &mut Transform), Without<Live72JBonePart>>,
    mut bones: Query<&mut Transform, With<Live72JBonePart>>,
) {
    for (actor, gait, rig, kids) in &roots {
        if actor.role != RoadRole::Peddler {
            continue;
        }
        let load = on_shoulder(gait, rig, &mut bones, &shapes);
        for child in kids.iter() {
            if let Ok((prop, mut tf)) = props.get_mut(child)
                && let Some(place) = load.placement(prop.kind)
            {
                *tf = place;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_rope_knots_and_the_palm_stay_on_the_bamboo() {
        let upper = Vec3::new(-0.157, -0.255, -0.003);
        let lower = Vec3::new(-0.144, -0.228, 0.018);
        for i in 0..120 {
            let phase = i as f32 * TAU / 60.;
            let yaw = 0.22 * phase.sin();
            let parent =
                Quat::from_euler(EulerRot::YXZ, yaw, phase.cos() * 0.17, phase.sin() * 0.11);
            let offset = Vec3::Y * (0.021 * (phase * 2.).cos());
            let shoulder = Vec3::new(-0.181, 1.395, -0.005) + offset;
            for env in [0., 0.5, 1.] {
                let support = CREST + offset;
                let load = Load::new(support, yaw, phase, env);
                assert!(load.pole.transform_point(contact()).distance(support) < 1e-6);
                for (s, basket) in [-1., 1.].into_iter().zip(load.baskets) {
                    let line = load.pole.transform_point(wood(s * LASH));
                    let knot = basket.transform_point(Vec3::Y * ROPES);
                    assert!(line.distance(knot) < 0.00001);
                    assert!(basket.translation.y > 0.70 && basket.translation.y < 1.0);
                    if env == 0. {
                        assert!((knot - basket.translation).xz().length() < 1e-5);
                    }
                }
                let [u, f, h] =
                    reach(load, shoulder, parent, upper, lower, Quat::IDENTITY).unwrap();
                // Prevent a correct grip location with a collapsed sleeve or wrist.
                for (q, limit) in [(u, 72.), (f, 110.), (h, 64.)] {
                    let turn = q.angle_between(Quat::IDENTITY).to_degrees();
                    assert!(turn < limit, "{turn}° at phase {phase}");
                }
                let arm = parent * u;
                let fore = arm * f;
                let palm = shoulder + arm * upper + fore * lower + fore * h * PALM;
                assert!(palm.distance(load.pole.transform_point(wood(HOLD))) < 0.00001);
            }
        }
    }
    // Check the shoulder seam and all ten digits on one GLB load. Bone centres
    // alone cannot tell a wrapped hand from a stick through the fingers.
    #[test]
    fn weighted_fingers_close_on_their_own_handle() {
        use crate::chargen_v2::{
            SONG_72J_FINGER_BONE_NAMES as NAMES, Song72JGestureClass, eval_72j_finger_rotations,
        };
        use bevy::gltf::gltf;
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/models/chargen_v2/song_citizen_72j_base.glb");
        let glb = gltf::Gltf::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let bytes = glb.blob.as_deref().unwrap();
        let skin = glb.skins().next().unwrap();
        let index = |name| skin.joints().position(|n| n.name() == Some(name)).unwrap();
        let inverse: Vec<_> = skin
            .reader(|_| Some(bytes))
            .read_inverse_bind_matrices()
            .unwrap()
            .map(|m| Mat4::from_cols_array_2d(&m))
            .collect();
        let bind = |i: usize| inverse[i].inverse();
        // Independent reconstruction from the GLB. A body rebake that
        // moves this seam or changes its shape influences must update
        // the attachment as well. Different rotations expose wrong weights.
        let robe = glb.meshes().next().unwrap().primitives().nth(1).unwrap();
        assert_eq!(robe.material().name(), Some("SongOuterSilkRobePBR"));
        let source = robe.reader(|_| Some(bytes));
        let (vertex, p) = source
            .read_positions()
            .unwrap()
            .map(Vec3::from)
            .enumerate()
            .find(|(_, p)| p.distance(CREST) < 1e-6)
            .unwrap();
        let palette = source
            .read_joints(0)
            .unwrap()
            .into_u16()
            .nth(vertex)
            .unwrap();
        let amounts = source
            .read_weights(0)
            .unwrap()
            .into_f32()
            .nth(vertex)
            .unwrap();
        let deltas = source
            .read_morph_targets()
            .map(|(points, _, _)| Vec3::from(points.unwrap().nth(vertex).unwrap()))
            .collect::<Vec<_>>();
        let [back, arm, collar] = ["Spine03", "ClavicleR", "Neck01"].map(index);
        for turn in [-0.12, 0., 0.18] {
            let mut posed = inverse
                .iter()
                .map(|m| Transform::from_matrix(m.inverse()))
                .collect::<Vec<_>>();
            posed[back].rotate_z(turn);
            posed[arm].rotate_y(-turn);
            posed[collar].rotate_x(turn);
            for (broad, stoop) in [(0., 0.), (1., 0.), (0., 1.), (0.4255, 0.518_678_2)] {
                let point = p + deltas[1] * broad + deltas[3] * stoop;
                let mut expected = Vec3::ZERO;
                for (id, weight) in palette.into_iter().zip(amounts) {
                    let id = usize::from(id);
                    expected +=
                        posed[id].transform_point(inverse[id].transform_point3(point)) * weight;
                }
                let support = seam(posed[back], posed[arm], posed[collar], broad, stoop);
                assert!(
                    support.distance(expected) < 1e-6,
                    "{support:?} != {expected:?}"
                );
            }
        }
        let q = eval_72j_finger_rotations(
            1.4,
            0.75,
            Song72JGestureClass::PeddlerRattleCall,
            false,
            false,
            0.,
        );
        let mut delta = vec![Mat4::IDENTITY; inverse.len()];
        let mut finger = vec![None; inverse.len()];
        let mut parent = Mat4::IDENTITY;
        for (slot, name) in NAMES.into_iter().enumerate() {
            if slot % 3 == 0 {
                parent = Mat4::IDENTITY;
            }
            let i = index(name);
            parent = parent * bind(i) * Mat4::from_quat(q[slot]) * inverse[i];
            delta[i] = parent;
            finger[i] = Some(slot / 3);
        }
        let wrists = [inverse[index("HandL")], inverse[index("HandR")]];
        let mut gaps = [f32::INFINITY; 10];
        let prim = glb.meshes().next().unwrap().primitives().next().unwrap();
        let data = prim.reader(|_| Some(bytes));
        let points = data.read_positions().unwrap();
        let ids = data.read_joints(0).unwrap().into_u16();
        let weights = data.read_weights(0).unwrap().into_f32();
        let mut skin_points = Vec::with_capacity(points.len());
        for ((point, joints), weights) in points.zip(ids).zip(weights) {
            let mut at = Vec3::ZERO;
            let mut digit = None;
            for (id, w) in joints.into_iter().zip(weights) {
                if w > 0. {
                    let j = usize::from(id);
                    at += delta[j].transform_point3(point.into()) * w;
                    digit = digit.or(finger[j]);
                }
            }
            skin_points.push((at, digit));
            let Some(i) = digit else { continue };
            let p = wrists[i / 5].transform_point3(at);
            // Smooth radial envelopes, allowing for the ten-sided mesh.
            let gap = if i < 5 {
                (p - LEFT_GRIP).xy().length() - 0.009
            } else {
                let on_cane = grip() + grasp() * (p - PALM);
                let v = on_cane - wood(on_cane.z);
                Vec2::new(v.x, v.y / 0.79).length() - cane_radius(on_cane.z)
            };
            gaps[i] = gaps[i].min(1000. * gap);
        }
        for (i, distance) in gaps.into_iter().enumerate() {
            assert!(
                (-2.6..=1.5).contains(&distance),
                "{}: {distance} mm",
                NAMES[3 * i]
            );
        }
        // A pad can cut through a stick between two well-placed vertices.
        // Measure the triangles against the ten flat faces, including the
        // linear taper and sag between consecutive bamboo rings.
        let faces: [Vec2; 10] =
            std::array::from_fn(|k| Vec2::from_angle(TAU * (k as f32 + 0.5) / 10.));
        let profile = |p: Vec3, i: usize| {
            let p = wrists[i / 5].transform_point3(p);
            let (xy, radius) = if i < 5 {
                ((p - LEFT_GRIP).xy(), 0.009)
            } else {
                let at = grip() + grasp() * (p - PALM);
                let t = at.z / 0.091;
                let z = t.floor() * 0.091;
                let next = z + 0.091;
                let v = at - wood(z).lerp(wood(next), t.fract());
                let r = cane_radius(z).lerp(cane_radius(next), t.fract());
                (Vec2::new(v.x, v.y / 0.79), r)
            };
            faces
                .iter()
                .map(|n| n.dot(xy))
                .fold(f32::NEG_INFINITY, f32::max)
                - radius * (TAU / 20.).cos()
        };
        let indices: Vec<_> = data.read_indices().unwrap().into_u32().collect();
        let mut pads = [f32::INFINITY; 10];
        for tri in indices.chunks_exact(3) {
            let [(a, x), (b, y), (c, z)] =
                [tri[0], tri[1], tri[2]].map(|k| skin_points[k as usize]);
            let Some(i) = x.or(y).or(z) else { continue };
            for j in 0..=8 {
                for k in 0..=8 - j {
                    let sample = a + (b - a) * (j as f32 / 8.) + (c - a) * (k as f32 / 8.);
                    pads[i] = pads[i].min(1000. * profile(sample, i));
                }
            }
        }
        for (i, distance) in pads.into_iter().enumerate() {
            assert!(
                (-0.65..=0.2).contains(&distance),
                "{} skin to handle: {distance} mm",
                NAMES[3 * i]
            );
        }
    }

    #[test]
    fn city_cargo_follows_live_bones_and_leaves_with_the_slot() {
        use bevy::ecs::system::RunSystemOnce;
        let mut meshes = Assets::default();
        let kit = Fittings::new(&mut meshes, Handle::default());
        for peddler in [false, true] {
            let mut w = World::new();
            let mut bone = |pos| {
                Some(
                    w.spawn((Live72JBonePart, Transform::from_translation(pos)))
                        .id(),
                )
            };
            let rig = Live72JBoneRig {
                pelvis: bone(Vec3::new(0., 0.91, 0.)),
                spine: bone(Vec3::Y * 0.12),
                spine02: bone(Vec3::Y * 0.12),
                spine03: bone(Vec3::new(0., 0.15, 0.002)),
                neck01: bone(Vec3::Y * 0.145),
                clav_r: bone(Vec3::new(-0.055, 0.105, 0.002)),
                arm_r: bone(Vec3::new(-0.126, -0.010, -0.009)),
                fore_r: bone(Vec3::new(-0.157, -0.255, -0.003)),
                wrist_twist_r: bone(Vec3::new(-0.091, -0.137, 0.010)),
                hand_r: bone(Vec3::new(-0.053, -0.091, 0.008)),
                clav_l: bone(Vec3::new(0.055, 0.105, 0.002)),
                arm_l: bone(Vec3::new(0.126, -0.010, -0.009)),
                fore_l: bone(Vec3::new(0.157, -0.255, -0.003)),
                wrist_twist_l: bone(Vec3::new(0.091, -0.137, 0.010)),
                hand_l: bone(Vec3::new(0.053, -0.091, 0.008)),
                fingers: std::array::from_fn(|_| bone(Vec3::ZERO)),
                ..default()
            };
            let owner = w
                .spawn(Live72JGaitState {
                    gait_phase_rad: 0.83,
                    stride_envelope: 0.85,
                    ..default()
                })
                .id();
            let pivot = if peddler {
                Transform::from_rotation(Quat::from_rotation_y(-FRAC_PI_2))
            } else {
                Transform::IDENTITY
            };
            let socket = pivot.mul_transform(mount());
            let root = w.spawn((ChildOf(owner), socket)).id();
            kit.attach(&mut w.commands().entity(root), peddler);
            w.flush();
            w.run_system_once(city_carry).unwrap();
            let mut parts = w.query::<(&Mounted, &Transform, &Visibility, &Mesh3d)>();
            for (part, _, vis, _) in parts.iter(&w) {
                assert_eq!(*vis == Visibility::Hidden, part.0 == Part::RattleDrum);
            }
            w.entity_mut(owner).insert(rig);
            let rotation = pivot.rotation * Quat::from_rotation_y(FRAC_PI_2);
            for yaw in [0.13, -0.17] {
                w.get_mut::<Transform>(rig.spine.unwrap()).unwrap().rotation =
                    Quat::from_rotation_y(yaw);
                w.get_mut::<Transform>(rig.wrist_twist_l.unwrap())
                    .unwrap()
                    .rotation = Quat::from_rotation_x(2. * yaw);
                w.run_system_once(city_carry).unwrap();
                let chain = |joints: &[Option<Entity>]| {
                    joints
                        .iter()
                        .fold(Transform::from_rotation(rotation), |tx, e| {
                            tx.mul_transform(*w.get::<Transform>(e.unwrap()).unwrap())
                        })
                };
                let palm = chain(&[
                    rig.pelvis,
                    rig.spine,
                    rig.spine02,
                    rig.spine03,
                    rig.clav_r,
                    rig.arm_r,
                    rig.fore_r,
                    rig.wrist_twist_r,
                    rig.hand_r,
                ])
                .transform_point(PALM);
                let left = chain(&[
                    rig.pelvis,
                    rig.spine,
                    rig.spine02,
                    rig.spine03,
                    rig.clav_l,
                    rig.arm_l,
                    rig.fore_l,
                    rig.wrist_twist_l,
                    rig.hand_l,
                ])
                .mul_transform(drum_grip());
                let pole = parts
                    .iter(&w)
                    .find(|(tag, _, _, _)| tag.0 == Part::CarryingPole)
                    .unwrap();
                assert_eq!(pole.3.0, kit.pole);
                let pole = socket.mul_transform(*pole.1);
                assert!(pole.transform_point(grip()).distance(palm) < 0.00001);
                let mut count = 0;
                for (part, tf, vis, mesh) in parts.iter(&w) {
                    count += 1;
                    assert_eq!(*vis, Visibility::Inherited);
                    let tf = socket.mul_transform(*tf);
                    match part.0 {
                        Part::RattleDrum => {
                            assert_eq!(mesh.0, kit.rattle);
                            assert!(tf.translation.distance(left.translation) < 1e-5);
                            assert!(tf.rotation.dot(left.rotation).abs() > 0.99999);
                        }
                        Part::PeddlerBasket { side_z } => assert!(
                            tf.transform_point(KNOT)
                                .distance(pole.transform_point(notch(side_z)))
                                < 1e-5
                        ),
                        Part::CarryingPole => (),
                        _ => panic!("unrelated road prop"),
                    }
                }
                assert_eq!(count, if peddler { 4 } else { 5 });
                for (i, (joint, q)) in rig.fingers.iter().zip(grips()).enumerate() {
                    let expected = if peddler || i >= 15 {
                        q
                    } else {
                        Quat::IDENTITY
                    };
                    assert_eq!(
                        w.get::<Transform>(joint.unwrap()).unwrap().rotation,
                        expected
                    );
                }
            }
            w.entity_mut(root).despawn();
            assert_eq!(parts.iter(&w).count(), 0);
            assert!(w.get_entity(rig.hand_l.unwrap()).is_ok());
        }
    }

    #[test]
    fn built_load_has_finite_geometry_and_tangents() {
        use bevy::mesh::VertexAttributeValues;
        for mesh in [
            bamboo(),
            basket(true),
            basket(false),
            rattle(),
            street::rack(true),
            street::rack(false),
            street::bucket(),
            street::lid(),
        ] {
            assert!(mesh.count_vertices() < 8000);
            for attr in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
                let Some(VertexAttributeValues::Float32x3(values)) = mesh.attribute(attr) else {
                    panic!("missing geometry")
                };
                assert!(values.iter().flatten().all(|v| v.is_finite()));
            }
            let Some(VertexAttributeValues::Float32x4(values)) =
                mesh.attribute(Mesh::ATTRIBUTE_TANGENT)
            else {
                panic!("missing tangents")
            };
            assert!(values.iter().flatten().all(|v| v.is_finite()));
        }
    }
}
