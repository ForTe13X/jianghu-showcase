//! Fit the held item's authored grip to the fitted hero's palms.
//!
//! Coordinates here are metres in the animated chest frame. The world
//! reducer continues to own weapon reach, contacts and damage.

mod brace;
mod joints;
mod line;
use super::HeroRightHandItem;
use super::combat_pose::weapon_grip_spec;
use super::presence::finger_rotation;
use crate::biomech_v11::SongHandPropKind;
use bevy::prelude::*;
pub(super) use brace::Wield;
use jianghu_core::WeaponClass;
use joints::Wrist;

/// Support point on the rendered shaft, relative to its guard.
/// Keep the forward hand inside the shoulder span during a thrust.
pub(super) fn support_station(weapon: WeaponClass) -> f32 {
    use jianghu_core::WeaponClass::{Dadao, Qiang, Tiegon};
    let station = weapon_grip_spec(weapon).secondary_along_blade_m;
    match weapon {
        Dadao => station.clamp(-0.26, -0.22),
        Qiang => station.clamp(0.42, 0.50),
        Tiegon => station.clamp(0.40, 0.48),
        _ => 0.,
    }
}

#[derive(Clone, Copy)]
struct Palm {
    center: Vec3,
    axis: Vec3,
    flex: f32,
    wrap: f32,
}

impl Palm {
    fn rein(left: bool) -> Self {
        let side = if left { 1. } else { -1. };
        Self {
            center: Vec3::new(0.03614 * side, 0.08875, 0.),
            axis: Vec3::new(0.6602 * side, 0.3274, 1.).normalize(),
            flex: 1.078,
            wrap: 0.80,
        }
    }

    fn new(item: Held, left: bool) -> Self {
        // Fit the actual handle surface against the palm, thumb and four
        // wrapped fingers. The slide along the shaft leaves room between
        // the thumb and the guard. Positions and slide are millimetres.
        let side = if left { 1. } else { -1. };
        let (x, y, slope, pitch, slide, flex, wrap) = match item {
            Held::Weapon(WeaponClass::Jian) => {
                (46.024, 76.726, 0.61827, 0.40006, 10.179, 1.12097, 0.8232)
            }
            Held::Weapon(WeaponClass::Tieshan) => {
                (45.947, 75.219, 0.66148, 0.35019, -4.822, 1.16235, 0.83242)
            }
            Held::Weapon(WeaponClass::Shuangbi) => {
                (42.576, 82.02, 0.58522, 0.50322, 9.524, 1.09276, 1.)
            }
            Held::Weapon(WeaponClass::Dadao) => {
                (52.046, 72.551, 0.57899, 0.35381, 7.182, 1.15615, 0.51021)
            }
            Held::Weapon(WeaponClass::Qiang) => {
                (47.611, 77.573, 0.59297, 0.43033, 0., 1.0563, 0.82599)
            }
            Held::Weapon(WeaponClass::Tiegon) => {
                (53.404, 74.34, 0.55525, 0.40601, 0., 1.03947, 0.62505)
            }
            Held::Lantern => (41.3, 89.7, 0.62, 0.132, 0., 1.189, 1.),
            Held::Umbrella => (42.72, 83.08, 0.6565, 0.2148, 0., 1.1529, 0.9122),
        };
        let axis = Vec3::new(side * slope, pitch, 1.).normalize();
        Self {
            center: (Vec3::new(side * x, y, 0.) + axis * slide) * 0.001,
            axis,
            flex,
            wrap,
        }
    }
}

/// Keep contact relative to the wrist, even when the arm passes from
/// the reach solver to a strike. The unused hand keeps its own gesture.
pub(super) fn grasp(weapon: WeaponClass, left: bool) -> Option<(Quat, f32)> {
    grasp_for(super::fitted::Model::Xingzhe, weapon, left)
}

pub(super) fn grasp_for(
    model: super::fitted::Model,
    weapon: WeaponClass,
    left: bool,
) -> Option<(Quat, f32)> {
    let held = Held::Weapon(weapon);
    if left && !held.both() {
        return None;
    }
    let palm = Palm::new(held, left);
    Some((model.turn(left, palm.flex), palm.wrap))
}

pub(super) fn finger_wrap(weapon: WeaponClass) -> [f32; 2] {
    Held::Weapon(weapon).closure().to_array()
}

pub(super) fn rein_wrap() -> f32 {
    Palm::rein(false).wrap
}

/// Only for a forged model whose immediate parent is the hand. A positive
/// grip_back means that the grasp lies on the negative side of local Y.
pub(super) fn socket(weapon: WeaponClass, left: bool) -> Transform {
    let palm = Palm::new(Held::Weapon(weapon), left);
    let back = weapon_grip_spec(weapon).primary_grip_back_m;
    // Lead with the outer rib instead of the thin edge. At this fixed
    // cant both tips sweep in front of the collar. Rotate about the
    // spindle so the grasp, wrist and direction of the thrust stay put.
    let mut rotation = Quat::from_rotation_arc(Vec3::Y, palm.axis);
    if weapon == WeaponClass::Tieshan {
        rotation *= Quat::from_rotation_y(1.04);
    }
    Transform::from_translation(palm.center + palm.axis * back).with_rotation(rotation)
}

/// One semantic arm solve, expressed relative to its own shoulders.
#[derive(Clone, Copy)]
pub(super) struct Guide {
    pub left: Vec3,
    pub right: Vec3,
    pub blade: Vec3,
}

/// The HM08 right hand is the only place a draw is issued. Its child
/// models carry no clocks. A protected activity can take over both arms.
#[derive(Component, Default)]
pub(crate) struct Hand {
    pub(super) draw: Option<Draw>,
    pub(super) blade: Option<WorldBlade>,
    pub(super) wield: Option<Wield>,
}

#[derive(Clone, Copy)]
pub(super) struct WorldBlade {
    root: Vec3,
    offsets: Measure,
}

/// Live sword or pole and any impact on the same step. Used in the
/// animated chest frame, or as root-relative offsets in WorldBlade.
#[derive(Clone, Copy)]
pub(super) struct Measure {
    pub(super) line: Line,
    contact: Option<Vec3>,
    phase_bps: u16,
}

// The forged ring saber curves away from the spindle towards local +X.
const SABER_TIP_X: f32 = 0.032;

#[derive(Clone, Copy)]
pub(super) struct Line {
    pub(super) hilt: Vec3,
    pub(super) tip: Vec3,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Held {
    Weapon(WeaponClass),
    Umbrella,
    Lantern,
}

#[derive(Clone, Copy)]
pub(super) struct Draw {
    stamp: (u64, u64),
    dt: f32,
    pub held: Option<Held>,
    guide: Option<Guide>,
}

impl Held {
    fn both(self) -> bool {
        matches!(self, Self::Weapon(class) if class.dual_wield() || weapon_grip_spec(class).two_handed)
    }

    fn closure(self) -> Vec2 {
        let wrap = Palm::new(self, false).wrap;
        Vec2::new(if self.both() { wrap } else { 0. }, wrap)
    }
}

impl Draw {
    pub(super) fn new(
        stamp: (u64, u64),
        dt: f32,
        item: HeroRightHandItem,
        weapon: WeaponClass,
        guide: Option<Guide>,
    ) -> Option<Self> {
        let held = match item {
            HeroRightHandItem::HandProp(SongHandPropKind::OiledPaperUmbrella) => {
                Some(Held::Umbrella)
            }
            HeroRightHandItem::HandProp(SongHandPropKind::SilkLotusLantern) => Some(Held::Lantern),
            HeroRightHandItem::HandProp(_) => return None,
            HeroRightHandItem::Weapon => Some(Held::Weapon(weapon)),
            HeroRightHandItem::None => guide.map(|_| Held::Weapon(weapon)),
        };
        Some(Self {
            stamp,
            dt,
            held,
            guide,
        })
    }
}

/// M85's fitted handle runs up through the fist. Its turned hook extends
/// along local -Z. Keep it forward while the hand rolls into its grasp.
/// Both rotations here are current, absolute world rotations.
pub(super) fn lantern(hand: Quat, chest: Quat, swing: f32) -> Option<(Transform, Quat)> {
    if !hand.is_normalized() || !chest.is_normalized() || !swing.is_finite() {
        return None;
    }
    let palm = Palm::new(Held::Lantern, false);
    let axis = (hand * palm.axis).try_normalize()?;
    let forward = chest * Vec3::Z;
    let right = forward.cross(axis).try_normalize().or_else(|| {
        (chest * Vec3::NEG_X)
            .reject_from_normalized(axis)
            .try_normalize()
    })?;
    let world = Quat::from_mat3(&Mat3::from_cols(right, axis, right.cross(axis))).normalize();
    let rotation = (hand.inverse() * world).normalize();
    let station = Vec3::new(0., 0.298, 0.242);
    let mount =
        Transform::from_translation(palm.center - rotation * station).with_rotation(rotation);
    let gravity = Quat::from_rotation_arc(Vec3::Y, world.inverse() * Vec3::Y);
    let joint = (gravity * Quat::from_rotation_x(swing)).normalize();
    Some((mount, joint))
}

/// The end cap flares to 20 mm and ends 42 mm up the shaft.
/// Keep the little finger above it at both display scales.
pub(super) fn shelter(scale: Vec3) -> Transform {
    let palm = Palm::new(Held::Umbrella, false);
    // The chase camera shrinks the 16 mm shaft along with the paper.
    // Seat that thinner shaft against the curved fingers in palm space.
    let radius_loss = 0.016 * (1.06 - scale.x);
    let seat = palm.center + Vec3::new(-0.272, 0.983, 0.) * radius_loss;
    Transform::from_translation(seat - palm.axis * (0.109 * scale.y))
        .with_rotation(Quat::from_rotation_arc(Vec3::Y, palm.axis))
        .with_scale(scale)
}

#[derive(Clone, Copy)]
struct Aim {
    left: Vec3,
    right: Vec3,
    blade: Vec3,
    shaft_y: f32,
}

impl Aim {
    fn new(guide: Option<Guide>) -> Self {
        let Some(guide) = guide else {
            return Self {
                left: Vec3::new(0.291, -0.09, 0.331),
                right: Vec3::new(-0.278, -0.094, 0.385),
                blade: Vec3::new(0.13, 0.70, 0.70),
                shaft_y: 0.027,
            };
        };
        // Keep the hands forward of the tunic and separated when a cross
        // cut takes the blade back through the model's sagittal plane.
        let l = Vec3::new(0.212, 0.214, 0.01) + guide.left * Vec3::new(0.37, 0.65, 0.75);
        let r = Vec3::new(-0.212, 0.22, 0.01) + guide.right * Vec3::new(0.67, 0.84, 0.76);
        Self {
            left: Vec3::new(l.x.clamp(0.146, 0.395), l.y, l.z.clamp(0.331, 0.461)),
            right: r.clamp(
                Vec3::new(-0.405, -0.185, 0.381),
                Vec3::new(-0.086, 0.518, 0.545),
            ),
            blade: guide.blade,
            shaft_y: 0.146 + 0.45 * guide.right.y,
        }
    }

    fn follow(self, next: Self, dt: f32) -> Self {
        let alpha = 1. - 0.65_f32.powf(60. * dt);
        Self {
            left: self.left.lerp(next.left, alpha),
            right: self.right.lerp(next.right, alpha),
            blade: self.blade.lerp(next.blade, alpha),
            shaft_y: self.shaft_y + (next.shaft_y - self.shaft_y) * alpha,
        }
    }

    fn targets(self, weapon: WeaponClass) -> [Target; 2] {
        let spec = weapon_grip_spec(weapon);
        let d = self.blade;
        let [left, right] = match weapon {
            WeaponClass::Qiang | WeaponClass::Tiegon | WeaponClass::Dadao => {
                // Fit a single shaft first. The hand targets share its line
                // and stay at the two exported stations as the weapon turns.
                let saber = weapon == WeaponClass::Dadao;
                let (center, dir) = if saber {
                    // Make room for the saber's long pommel and crossguard.
                    (
                        Vec3::new(
                            0.,
                            (0.105 + 0.55 * self.right.y).clamp(0.025, 0.316),
                            0.44 + (self.right.z - 0.38) * 0.38,
                        ),
                        Vec3::new(-0.62 + 0.54 * d.x, 0.86 * d.y, d.z.max(0.26)),
                    )
                } else {
                    (
                        Vec3::new(
                            0.,
                            self.shaft_y.clamp(-0.015, 0.279),
                            0.387 + (self.right.z - 0.38) * 0.25,
                        ),
                        Vec3::new(
                            0.8 + 0.22 * d.x,
                            0.42 * d.y,
                            (0.15 + 0.3 * d.z).clamp(-0.15, 0.37),
                        ),
                    )
                };
                let axis = dir.normalize();
                let half = 0.5 * (spec.secondary_along_blade_m + spec.primary_grip_back_m);
                [
                    (center + half * axis, if saber { axis } else { -axis }),
                    (center - half * axis, axis),
                ]
            }
            WeaponClass::Shuangbi => {
                let axis =
                    Vec3::new(0.16 * d.x - 0.26, 0.54 * d.y + 0.53, d.z.max(0.71)).normalize();
                [
                    (
                        self.left,
                        Vec3::new(-axis.x, axis.y + 0.23, axis.z).normalize(),
                    ),
                    (self.right, axis),
                ]
            }
            WeaponClass::Jian | WeaponClass::Tieshan => {
                let axis = if weapon == WeaponClass::Jian {
                    Vec3::new(d.x, d.y, d.z.max(0.27))
                } else {
                    Vec3::new(d.x * 0.5, d.y * 0.56 + 0.54, 0.72 + d.z * 0.3)
                };
                [
                    (self.left, Vec3::new(0.2, 0.51, 0.68).normalize()),
                    (self.right, axis.normalize()),
                ]
            }
        };
        [left, right].map(|(point, axis)| Target {
            point,
            axis,
            elbow: None,
        })
    }
}

#[derive(Clone, Copy)]
struct Target {
    point: Vec3,
    axis: Vec3,
    // Minimum lateral position for the elbow in the current chest frame.
    elbow: Option<f32>,
}

#[derive(Clone, Copy)]
pub(super) struct Arm {
    // Upper arm, forearm, hand and finger row in the same chest frame.
    pub joints: [Transform; 4],
}

pub(super) type Rotations = [Quat; 4];

impl Arm {
    fn rotations(self) -> Rotations {
        self.joints.map(|joint| joint.rotation)
    }
}

type Pair = [Rotations; 2];

/// The fitted skeleton keeps the history, so swapping the visible model
/// can blend from the last rendered arms without reusing another actor.
#[derive(Default)]
pub(super) struct Reach {
    brace: Option<brace::Brace>,
    stamp: Option<(u64, u64)>,
    held: Option<Held>,
    aim: Option<Aim>,
    start: Option<Pair>,
    last: Option<Pair>,
    start_wrap: Vec2,
    pub(super) wrap: Vec2,
    elapsed: f32,
}

impl Reach {
    pub(super) fn sample(
        &mut self,
        input: Draw,
        arms: [Arm; 2],
        measured: Option<Line>,
    ) -> Option<Pair> {
        self.brace = None;
        if input.dt == 0. && self.stamp == Some(input.stamp) && self.held == input.held {
            return self
                .last
                .filter(|_| self.held.is_some() || self.start.is_some());
        }
        if self
            .stamp
            .is_some_and(|(loads, tick)| loads != input.stamp.0 || tick > input.stamp.1)
        {
            *self = Self::default();
        }
        let raw = arms.map(Arm::rotations);
        if self.held != input.held {
            self.start = self.last.or(Some(raw));
            self.start_wrap = self.wrap;
            self.held = input.held;
            self.elapsed = 0.;
            self.aim = None;
        }
        self.stamp = Some(input.stamp);
        let mut output = match self.held {
            Some(item @ Held::Weapon(weapon)) => {
                let target = Aim::new(input.guide);
                let aim = self.aim.map_or(target, |old| old.follow(target, input.dt));
                self.aim = Some(aim);
                let fallback = aim.targets(weapon);
                let [left, right] = if let Some(pair) =
                    measured.and_then(|line| line.fit(weapon, arms[1], fallback))
                {
                    // A visible edge already carries the current draw and hit-stop
                    // timing. Do not add a second ten-frame delay at its wrist.
                    self.start = None;
                    pair
                } else {
                    fallback
                };
                let solve = || {
                    let l = arms[0].wrist(left, item, true)?;
                    let r = arms[1].wrist(right, item, false)?;
                    let shift = if weapon_grip_spec(weapon).two_handed {
                        line::common_shift(l, r)?
                    } else {
                        Vec3::ZERO
                    };
                    Some([arms[0].bend(l, shift)?, arms[1].bend(r, shift)?])
                };
                let Some(pair) = solve() else {
                    *self = Self::default();
                    return None;
                };
                pair
            }
            Some(item @ (Held::Umbrella | Held::Lantern)) => {
                // One hand keeps the canopy above the crown or the light
                // ahead of the coat. Leave the other free to balance.
                let station = if item == Held::Lantern {
                    Target {
                        point: Vec3::new(-0.291, 0.098, 0.409),
                        elbow: None,
                        axis: Vec3::new(0.12, 1., 0.04).normalize(),
                    }
                } else {
                    Target {
                        // The grip moved up 33 mm. Keep the canopy over the crown.
                        point: Vec3::new(-0.255, 0.283, 0.330),
                        elbow: None,
                        axis: Vec3::new(0.21, 1., -0.29).normalize(),
                    }
                };
                let Some(hand) = arms[1]
                    .wrist(station, item, false)
                    .and_then(|goal| arms[1].bend(goal, Vec3::ZERO))
                else {
                    *self = Self::default();
                    return None;
                };
                [raw[0], hand]
            }
            None => raw,
        };
        // A measured live edge has already advanced the draw. Close
        // immediately in that case, or blend with the same arm sample.
        self.wrap = self.held.map_or(Vec2::ZERO, Held::closure);
        if let Some(start) = self.start {
            // Interpolate absolute rotations in chest space. Interpolating
            // the individual local rotations compounds twist at the wrist.
            const DRAW_SECONDS: f32 = 10. / 60.;
            self.elapsed += input.dt;
            let t = (self.elapsed / DRAW_SECONDS).clamp(0., 1.);
            if t < 1. {
                let blend = t * t * (3. - 2. * t);
                self.wrap = self.start_wrap.lerp(self.wrap, blend);
                for (arm, from) in output.iter_mut().zip(start) {
                    for (goal, q) in arm.iter_mut().zip(from) {
                        *goal = q.slerp(*goal, blend).normalize();
                    }
                }
                if self.held == Some(Held::Umbrella) {
                    // Swing the open canopy in front of the body before
                    // lifting it past the other hand and the crown.
                    let palm = Palm::new(Held::Umbrella, false);
                    let axis = output[1][2] * palm.axis;
                    let forward = axis + Vec3::Z * (8.5 * t * (1. - t).powi(2));
                    let lift =
                        Quat::from_rotation_arc(axis.normalize(), forward.normalize_or(axis));
                    output[1][2] = (lift * output[1][2]).normalize();
                    // The shaft is already attached. Rotating the thumb
                    // in chest space independently of the wrist sweeps it
                    // through the bamboo. Seat the proximal joint in hand
                    // space and curl the tips across the clear part of the
                    // measured grip, even when starting from an empty hand.
                    output[1][3] = (output[1][2] * finger_rotation(false, palm.flex)).normalize();
                    let initial = self.start_wrap.y.clamp(0.70, palm.wrap);
                    self.wrap.y = initial + (palm.wrap - initial) * blend;
                }
            } else {
                self.start = None;
            }
        }
        self.last = Some(output);
        (self.held.is_some() || self.start.is_some()).then_some(output)
    }
}

#[cfg(test)]
mod tests;
