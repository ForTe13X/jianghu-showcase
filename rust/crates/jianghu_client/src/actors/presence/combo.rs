//! Companion upper-body actions. The imported gait still owns the pelvis and feet.
//! All timing comes from the current simulation state, including after a seek.
use super::{Joint, Presence};
use bevy::prelude::*;
use jianghu_sim::{CompanionId, companion_squad::COMBO_GESTURE_TICKS};

// The forged jian has its guard at local Y=0. Lin's knuckle is
// 92 mm from the wrist. Fit her own palm section and thumb, then
// grow the qi blade about the grip so the hilt cannot slide.
fn spindle() -> Vec3 {
    Vec3::new(-0.515, 0.452, 1.).normalize()
}

pub(super) fn hand_weight(remaining: u16) -> f32 {
    let hold = remaining.min(COMBO_GESTURE_TICKS.saturating_sub(remaining));
    ease(f32::from(hold) / 8.)
}

pub(crate) fn jian(server: &AssetServer) -> Handle<WorldAsset> {
    super::super::equipment::load_forged(server, jianghu_core::WeaponClass::Jian, false)
}

pub(crate) fn mount(remaining: u16) -> Option<Transform> {
    let grip = hand_weight(remaining);
    if grip <= 0. {
        return None;
    }
    let axis = spindle();
    let center = Vec3::new(-0.034_189, 0.067_883, 0.);
    let r = Quat::from_rotation_arc(Vec3::Y, axis) * Quat::from_rotation_y(-0.212);
    let along = 0.794 * grip;
    let width = 0.794 * ease(2. * grip);
    let back = super::super::combat_pose::weapon_grip_spec(jianghu_core::WeaponClass::Jian)
        .primary_grip_back_m;
    Some(
        Transform::from_translation(center + axis * (back * along))
            .with_rotation(r)
            .with_scale(Vec3::new(width, along, width)),
    )
}

#[derive(Clone, Copy)]
struct Cut {
    grip: f32,
    // Desired direction of the blade in the chest frame.
    direction: Vec3,
}

impl Cut {
    fn new(id: CompanionId, remaining: u16, follow: f32) -> Option<Self> {
        (id == CompanionId::LinWan).then(|| Self {
            grip: hand_weight(remaining),
            direction: Vec3::new(-0.52 + 0.98 * follow, 0.72 - 0.98 * follow, 0.88).normalize(),
        })
    }
}

#[derive(Clone, Copy)]
struct Pose {
    id: CompanionId,
    show: f32,
    follow: f32,
    cut: Option<Cut>,
    weight: f32,
    chest: Vec3,
    // Left and right targets relative to the shoulders in chest axes.
    // A unit is the length of this arm, measured on the loaded skeleton.
    reach: [Vec3; 2],
}

fn ease(value: f32) -> f32 {
    let s = value.clamp(0., 1.);
    s * s * s * (10. + s * (6. * s - 15.))
}

fn beat(id: CompanionId, remaining: u16) -> Option<Pose> {
    if !(1..COMBO_GESTURE_TICKS).contains(&remaining) {
        return None;
    }
    let t = f32::from(COMBO_GESTURE_TICKS - remaining) / f32::from(COMBO_GESTURE_TICKS);
    let weight = ease(t / 0.38) * ease((1. - t) / 0.39);
    let follow = ease((t - 0.23) / 0.52);
    let (chest, reach) = match id {
        CompanionId::LinWan => (
            // Right arm describes the cut, left hand opens to counterbalance.
            Vec3::new(0.085, -0.32 + 0.63 * follow, -0.11 + 0.20 * follow),
            [
                Vec3::new(0.23 + 0.45 * follow, -0.43, 0.40 - 0.30 * follow),
                Vec3::new(
                    -0.49 + 0.80 * follow,
                    0.19 - 0.46 * follow,
                    0.65 + 0.20 * follow,
                ),
            ],
        ),
        CompanionId::SuShusheng => (
            // Place the left hand over the strings and pluck with the right.
            Vec3::new(0.14, -0.14 + 0.24 * follow, -0.025),
            [
                Vec3::new(0.34 - 0.12 * follow, -0.49, 0.56),
                // Pluck across the strings at the bridge. Keep the wrist
                // high enough for the thumb to pass over the lacquer.
                Vec3::new(
                    -0.04 - 0.11 * follow,
                    -0.45 + 0.018 * (2. * follow - 1.).powi(2),
                    0.54 + 0.046 * follow,
                ),
            ],
        ),
        CompanionId::ZhanButou => (
            // Cast to full extension and haul back past the opposite palm.
            Vec3::new(0.19 - 0.25 * follow, 0.29 - 0.56 * follow, 0.04),
            [
                Vec3::new(-0.19 + 0.35 * follow, -0.33, 0.52 + 0.15 * follow),
                Vec3::new(
                    -0.09 - 0.32 * follow,
                    -0.12 - 0.31 * follow,
                    0.94 - 0.54 * follow,
                ),
            ],
        ),
    };
    Some(Pose {
        id,
        follow,
        show: ease((t - 0.255) / 0.12) * ease((0.745 - t) / 0.12),
        cut: Cut::new(id, remaining, follow),
        weight,
        chest,
        reach,
    })
}

pub(super) struct UpperBody {
    // Chest, left upper arm and elbow, right upper arm and elbow.
    joints: [Joint; 5],
    shoulders: [Entity; 2],
    wrists: [Entity; 2],
    current: Option<Pose>,
    thumb: Option<Joint>,
    cues: [Option<Cue>; 2],
}

impl UpperBody {
    fn bind(root: Entity, kids: &Query<&Children>, names: &Query<&Name>) -> Option<Self> {
        let mut parts = [None; 10];
        const BONES: [&str; 10] = [
            "Chest",
            "L_UpperArm",
            "L_Forearm",
            "R_UpperArm",
            "R_Forearm",
            "L_Shoulder",
            "R_Shoulder",
            "L_Hand",
            "R_Hand",
            "R_Thumb",
        ];
        for id in kids.iter_descendants(root) {
            if let Ok(name) = names.get(id)
                && let Some(index) = BONES.iter().position(|&part| part == name.as_str())
            {
                parts[index] = Some(id);
            }
        }
        let [
            Some(c),
            Some(l),
            Some(el),
            Some(r),
            Some(er),
            Some(sl),
            Some(sr),
            Some(wl),
            Some(wr),
            thumb,
        ] = parts
        else {
            return None;
        };
        Some(Self {
            joints: [c, l, el, r, er].map(|id| Joint { id, previous: None }),
            shoulders: [sl, sr],
            wrists: [wl, wr],
            current: None,
            thumb: thumb.map(|id| Joint { id, previous: None }),
            cues: [None; 2],
        })
    }

    /// Restore before applying. A constant animation channel may never be
    /// written again, even after dismissal. A newly sampled channel wins.
    pub(super) fn pose(&mut self, bones: &mut Query<&mut Transform>) -> bool {
        self.cues = [None; 2];
        if self.current.is_none() && self.joints[0].previous.is_none() {
            return true;
        }
        let mut complete = true;
        for part in &mut self.joints {
            if let Ok(mut tf) = bones.get_mut(part.id) {
                part.reset(&mut tf);
            } else {
                complete = false;
            }
        }
        if let Some(thumb) = &mut self.thumb {
            let Ok(mut tf) = bones.get_mut(thumb.id) else {
                return false;
            };
            thumb.reset(&mut tf);
            if let Some(cut) = self.current.and_then(|a| a.cut) {
                let original = tf.rotation;
                let angle = Quat::from_euler(EulerRot::ZYX, 0.183, -0.017, 0.041);
                tf.rotation = (Quat::IDENTITY.slerp(angle, cut.grip) * original).normalize();
                thumb.previous = Some((original, tf.rotation));
            }
        }
        if !complete {
            return false;
        }
        let Some(pose) = self.current else {
            return true;
        };
        let mut targets = [Quat::IDENTITY; 5];
        for side in 0..2 {
            let k = 1 + 2 * side;
            let Ok(shoulder) = bones.get(self.shoulders[side]) else {
                return false;
            };
            let Ok(wrist) = bones.get(self.wrists[side]) else {
                return false;
            };
            let elbow = bones.get(self.joints[k + 1].id).unwrap();
            let Some([arm, forearm]) = sleeve(
                shoulder.rotation,
                elbow.translation.length(),
                wrist.translation.length(),
                pose.reach[side],
                side == 0,
            ) else {
                return true;
            };
            targets[k] = arm;
            targets[k + 1] = forearm;
        }
        for (i, part) in self.joints.iter_mut().enumerate() {
            let mut tf = bones.get_mut(part.id).unwrap();
            let target = if i == 0 {
                let r = pose.chest;
                tf.rotation * Quat::from_euler(EulerRot::YXZ, r.y, r.x, r.z)
            } else {
                targets[i]
            };
            let raw = tf.rotation;
            tf.rotation = raw.slerp(target, pose.weight).normalize();
            part.previous = Some((raw, tf.rotation));
        }
        for side in 0..2 {
            let k = 1 + 2 * side;
            let shoulder = bones.get(self.shoulders[side]).unwrap().rotation;
            let forearm = shoulder * targets[k] * targets[k + 1];
            self.cues[side] = match pose.id {
                CompanionId::SuShusheng => {
                    let aim = (forearm.inverse() * palms(side)).normalize();
                    Some(Cue::Palm(aim, pose.weight))
                }
                CompanionId::ZhanButou => {
                    Some(Cue::Palm(brace(side, forearm, pose.follow), pose.weight))
                }
                CompanionId::LinWan if side == 1 => pose.cut.map(|cut| {
                    let current = shoulder
                        * bones.get(self.joints[k].id).unwrap().rotation
                        * bones.get(self.joints[k + 1].id).unwrap().rotation;
                    Cue::Edge(current.inverse() * cut.direction, cut.grip)
                }),
                _ => None,
            };
        }
        true
    }

    pub(super) fn fingertips(&self) -> f32 {
        match self.current {
            Some(p) if p.id == CompanionId::SuShusheng => 1. - ease(p.weight / 0.85),
            _ => 1.,
        }
    }

    /// The upper-body controller owns local rotations, including constant
    /// channels. A new animation sample still wins when we release a hand.
    pub(super) fn cues(&self) -> [Option<Cue>; 2] {
        self.cues
    }
}

#[derive(Clone, Copy)]
pub(super) enum Cue {
    Edge(Vec3, f32),
    Palm(Quat, f32),
}

impl Cue {
    fn weight(self) -> f32 {
        match self {
            Self::Edge(_, t) | Self::Palm(_, t) => t,
        }
    }

    pub(super) fn apply(self, joint: &mut Joint, tf: &mut Transform) {
        joint.reset(tf);
        let raw = tf.rotation;
        let delta = match self {
            Self::Edge(target, _) => Quat::from_rotation_arc(raw * spindle(), target.normalize()),
            Self::Palm(aim, _) => (aim * raw.inverse()).normalize(),
        };
        tf.rotation = (Quat::IDENTITY.slerp(delta, self.weight()) * raw).normalize();
        joint.previous = Some((raw, tf.rotation));
    }
}

// Tilt the stop in Zhan's left hand away from the tether, and turn
// the long hook from a forward cast back into an upright guard. The
// wrist starts from his measured rotation relative to the lower arm.
fn brace(side: usize, forearm: Quat, follow: f32) -> Quat {
    let (sign, roll, pitch) = if side == 0 {
        (-1., -0.24, 0.18)
    } else {
        (1., 0.445, 0.57 - 0.38 * follow)
    };
    let wrist = Quat::from_xyzw(0.05633, sign * 0.044052, sign * 0.038445, 0.996699);
    let tilt = Quat::from_rotation_z(roll) * Quat::from_rotation_x(pitch);
    (forearm.inverse() * tilt * forearm * wrist).normalize()
}

// The palm normal in Su's hand frame, measured at the left thumb and
// right middle finger. Keep the other fingers clear of the string plane.
fn palms(side: usize) -> Quat {
    let (down, yaw) = if side == 0 {
        (Vec3::new(1., 0.08, 0.095), -0.30)
    } else {
        (Vec3::new(-1., 0.265, -0.13), 0.36)
    };
    let up = -down.normalize();
    let along = (Vec3::Y - up.y * up).normalize();
    let basis = Mat3::from_cols(up.cross(along), up, along);
    (Quat::from_rotation_y(yaw) * Quat::from_mat3(&basis.transpose())).normalize()
}

// HM08 runs down local Y with X as the elbow hinge. Solve once in chest
// space, then remove the sampled clavicle so it isn't counted twice.
fn sleeve(shoulder: Quat, a: f32, b: f32, reach: Vec3, left: bool) -> Option<[Quat; 2]> {
    if a.min(b) < 0.04 || !(a + b).is_finite() {
        return None;
    }
    let pole = Vec3::new(if left { 0.85 } else { -0.85 }, -1., -0.35);
    let (elbow, wrist) =
        crate::loco_sota::solve_living_leg_ik(Vec3::ZERO, reach * (a + b), a, b, pole);
    let upper = elbow.try_normalize()?;
    let lower = (wrist - elbow).try_normalize()?;
    let hinge = upper.cross(lower).try_normalize()?;
    let parent = Quat::from_mat3(&Mat3::from_cols(hinge, upper, hinge.cross(upper))).normalize();
    Some([
        (shoulder.inverse() * parent).normalize(),
        Quat::from_rotation_x(upper.angle_between(lower)),
    ])
}

impl Presence {
    /// Sleeve clearance can change the elbow angle after this pass. Keep
    /// the posed wrist aligned to the blade or the string plane.
    pub(crate) fn prop_grip(&self, hand: Entity) -> f32 {
        let Some(body) = self.combo.as_deref() else {
            return 0.;
        };
        body.wrists
            .iter()
            .position(|&id| hand == id)
            .and_then(|i| body.cues[i])
            .map_or(0., Cue::weight)
    }

    /// Use the final four local transforms after sleeve clearance. At
    /// distant stops two world positions can lose the width of a string
    /// to floating point cancellation.
    pub(crate) fn paired_hands(
        &self,
        id: CompanionId,
        chest: Entity,
        bone: impl Fn(Entity) -> Option<Transform>,
    ) -> Option<([Transform; 2], f32)> {
        let rig = self.combo.as_deref()?;
        let pose = rig.current?;
        if pose.id != id || rig.joints[0].id != chest || pose.show <= 0. {
            return None;
        }
        let hand = |i: usize| {
            Some(
                bone(rig.shoulders[i])?
                    .mul_transform(bone(rig.joints[1 + 2 * i].id)?)
                    .mul_transform(bone(rig.joints[2 + 2 * i].id)?)
                    .mul_transform(bone(rig.wrists[i])?),
            )
        };
        Some(([hand(0)?, hand(1)?], pose.show))
    }

    pub(super) fn direct_combo(
        &mut self,
        id: CompanionId,
        remaining: u16,
        root: Entity,
        kids: &Query<&Children>,
        names: &Query<&Name>,
    ) -> f32 {
        let action = beat(id, remaining);
        if action.is_some() && self.combo.is_none() {
            self.combo = UpperBody::bind(root, kids, names).map(Box::new);
        }
        if let Some(rig) = &mut self.combo {
            rig.current = action;
        }
        action.map_or(0., |a| a.weight)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frost_blade_uses_lins_grip_even_while_forming() {
        let palm = Vec3::new(-0.034_189, 0.067_883, 0.);
        assert!(mount(COMBO_GESTURE_TICKS).is_none() && mount(0).is_none());
        for ticks in 1..COMBO_GESTURE_TICKS {
            let sword = mount(ticks).unwrap();
            assert!(sword.transform_point(-0.090 * Vec3::Y).distance(palm) < 1e-6);
            assert!(sword.rotation.is_normalized() && sword.scale.min_element() > 0.);
        }
        let full = mount(COMBO_GESTURE_TICKS / 2).unwrap();
        assert!(full.scale.abs_diff_eq(Vec3::splat(0.794), 1e-5));
    }
}
