//! Sleeve room in a fitted coat. Work in the rest frame of the pelvis,
//! after sampling and reaching. No queries against every other actor or
//! their triangles. Restoring the input first matters for held poses.
use super::{HeroWeaponVisual, fitted::Model, grip};
use crate::biomech_v11::{SongHandPropKind, SongHandPropVisual};
use bevy::{mesh::skinning::SkinnedMesh, prelude::*, transform::helper::TransformHelper};

pub(crate) mod flow;
pub(crate) mod lamp;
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
    model: Model,
    npc: Option<Entity>,
    gu: bool,
    /// True for the playable Hero rig so `open()` yields cleanly to `loco_sota` / `BattleMotionGraph`.
    hero: bool,
    hold: [f32; 2],
    last: [Option<(grip::Rotations, grip::Rotations)>; 2],
    reach: Option<Box<grip::Reach>>,
}

impl Sleeves {
    /// The customer works with his left hand, the merchant with his right.
    pub(crate) fn reserve(&mut self, right: bool, reach: f32) {
        self.hold[usize::from(right)] = smooth(0.65, 1., reach);
    }
}

// Body morphs live on the named parent of the skinned primitive.
#[derive(Component)]
pub(crate) struct Fingers {
    hips: Entity,
    right_hand: Entity,
    // Fingers then thumb on each side. These are children of the wrist.
    digits: [Entity; 4],
    previous: [Option<(Quat, Quat)>; 4],
}

impl Fingers {
    pub(super) fn from_skin(joints: &[Entity]) -> Self {
        Self {
            hips: joints[0],
            right_hand: joints[24],
            digits: [15, 16, 25, 26].map(|k| joints[k]),
            previous: [None; 4],
        }
    }

    // Apply the two bind-relative rotations and the distal shape as one
    // contact. Never move the wrist, which also controls the blade.
    fn close(
        &mut self,
        weapon: jianghu_core::WeaponClass,
        joints: &Query<&super::HeroBoneJoint>,
        transforms: &mut Query<&mut Transform>,
    ) -> [Option<f32>; 2] {
        [0, 1].map(|i| {
            let (flex, wrap) = grip::grasp(weapon, i == 0)?;
            let ids = [self.digits[2 * i], self.digits[2 * i + 1]];
            let thumb = joints.get(ids[1]).ok()?.rest_rot;
            let pair = transforms.get_many_mut(ids).ok()?;
            for (j, (mut tf, rotation)) in pair.into_iter().zip([flex, thumb]).enumerate() {
                self.previous[2 * i + j] = Some((tf.rotation, rotation));
                tf.rotation = rotation;
            }
            Some(wrap)
        })
    }
}

pub(crate) fn bind(
    mut commands: Commands,
    parts: Query<(&SkinnedMesh, &ChildOf), Added<SkinnedMesh>>,
    names: Query<&Name>,
    parents: Query<&ChildOf>,
    cast: Query<super::ActorRole>,
) {
    for (skin, parent) in &parts {
        if skin.joints.len() != 27 {
            continue;
        }
        let Ok(n) = names.get(parent.parent()) else {
            continue;
        };
        if n.as_str() == super::presence::HERO_BODY {
            // A turntable does not share the live player's weapon or grip.
            if !parents
                .iter_ancestors(skin.joints[0])
                .any(|e| cast.get(e).is_ok_and(|role| role.preview))
            {
                commands
                    .entity(parent.parent())
                    .try_insert(Fingers::from_skin(&skin.joints));
            }
            continue;
        }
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
        let Some((model, "Cuff_R")) = Model::part(n.as_str()) else {
            continue;
        };
        let apron = model == Model::Zhang;
        let chain = CHAIN.map(|j| skin.joints[j]);
        if chain
            .iter()
            .zip(NAMES)
            .all(|(&e, expected)| names.get(e).is_ok_and(|n| n.as_str() == expected))
        {
            let pelvis = model.pelvis();
            let mut player = model == Model::Xingzhe;
            let mut preview = false;
            let mut npc = None;
            let mut boatman = false;
            for e in parents.iter_ancestors(skin.joints[0]) {
                let Ok(role) = cast.get(e) else {
                    continue;
                };
                player |= role.player;
                preview |= role.preview;
                if (role.npc || role.companion) && !role.performer {
                    npc.get_or_insert(e);
                }
                boatman |= role
                    .resident
                    .is_some_and(|who| who.0 == crate::wave1_render::LakeResident::BOATMAN);
            }
            commands.entity(skin.joints[0]).try_insert(Sleeves {
                chain,
                pelvis,
                model,
                npc,
                gu: apron && boatman,
                hero: player && !preview,
                hold: [0.; 2],
                reach: None,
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

// The outer edge is rounded in plan. A free hand can swing in front
// of the lap even when the side panels are wide. Compute all distances
// in metres in the fitted pelvis frame, before the actor's world scale.
fn layer_open(points: [Vec3; 5], side: f32, model: Model, hold: f32) -> Option<[Quat; 2]> {
    if hold >= 1. {
        return None;
    }
    let [a, e, w, knuckle, tip] = points;
    let gap = |radius: f32, p: Vec3| farther(radius - side * p.x, 0.);
    let (upper, carried, [wrist, palm, end], limit) = match model {
        Model::Hu | Model::Xiongba => {
            // The split plates reach 351 mm from centre at rest (shared by Warlord Hu & Xiongba!).
            let reach = |p: Vec3, margin: f32| {
                let radius = 0.322 + 0.047 * smooth(1.24, 0.97, p.y);
                let width = (radius + margin) * smooth(0.575, 0.122, (p.z + 0.069).abs());
                gap(width, p) * smooth(1.41, 1.14, p.y)
            };
            let shoulder =
                gap(0.344, e) * smooth(1.47, 1.26, e.y) * smooth(0.394, 0.179, (e.z + 0.09).abs());
            let upper = nearer(shoulder, 0.121);
            let room = [reach(w, 0.026), reach(knuckle, 0.015), reach(tip, 0.022)];
            (upper, upper, room, 0.145)
        }
        Model::Lin | Model::CrimsonLady => {
            // The short upper arm follows the narrow bodice (shared by Lin Wan & Crimson Lady!).
            // At a table or walking, the wrist still needs to clear the flared bell skirt.
            let reach = |p: Vec3, margin: f32| {
                let radius = 0.205 + 0.088 * smooth(1.04, 0.74, p.y);
                let width = (radius + margin) * smooth(0.463, 0.074, (p.z + 0.055).abs());
                gap(width, p) * smooth(1.23, 1.01, p.y)
            };
            let shoulder =
                gap(0.221, e) * smooth(1.33, 1.06, e.y) * smooth(0.313, 0.134, (e.z + 0.06).abs());
            let upper = nearer(shoulder, 0.084);
            let room = [reach(w, 0.052), reach(knuckle, 0.038), reach(tip, 0.026)];
            (upper, upper * smooth(0.31, 0.12, w.z), room, 0.162)
        }
        Model::Zhang => return open(points, side, true, hold),
        Model::Xingzhe
        | Model::Dugu
        | Model::Su
        | Model::Jiansheng
        | Model::ShaolinAbbot
        | Model::Zhan
        | Model::BanditRaider => return open(points, side, false, hold),
    };
    // Subtract the clearance already carried by the elbow, then
    // account for the different lever arms to the hand and fingertips.
    let hand = farther(wrist - carried, 0.78 * (palm - carried));
    let lower = farther(hand, 0.67 * (end - carried));
    // A rounded max of two zero requests is positive. Fade that
    // margin out as the entire arm leaves the garment.
    let contact = smooth(0., 0.032, upper + wrist + palm + end);
    let lower = nearer(farther(lower, -0.049), limit) * contact;
    let amount = side * (1. - hold);
    let swing = tilt(e - a, upper * amount);
    let bend = tilt(w - e, lower * amount);
    (swing != Quat::IDENTITY || bend != Quat::IDENTITY).then_some([swing, bend])
}

/// Wave-25 (`W25-3`): Tight inner-coat penetration guard active even when `loco_sota` or
/// `BattleMotionGraph` owns Hero/combatants — zero wide invisible-lat shove on clean poses,
/// only nudging elbows/wrists outward when they actually pierce INSIDE the torso/coat wall!
fn inner_coat_guard(points: [Vec3; 5], side: f32, model: Model, hold: f32) -> Option<[Quat; 2]> {
    if hold >= 1.0 {
        return None;
    }
    let [a, e, w, knuckle, _] = points;
    let torso_r = match model {
        Model::Hu | Model::Xiongba => 0.245,
        Model::Lin | Model::CrimsonLady => 0.185,
        _ => 0.205,
    };
    let in_waist_band = |p: Vec3| -> f32 {
        smooth(1.34, 1.18, p.y) * smooth(0.70, 0.88, p.y) * smooth(0.18, 0.06, (p.z + 0.05).abs())
    };
    let e_pen = (torso_r - side * e.x).max(0.0) * in_waist_band(e);
    let w_pen = ((torso_r - 0.015) - side * w.x).max(0.0) * in_waist_band(w);
    let k_pen = ((torso_r - 0.020) - side * knuckle.x).max(0.0) * in_waist_band(knuckle);
    let upper = e_pen.min(0.065);
    let lower = w_pen
        .max(k_pen * 0.80)
        .saturating_sub_f32(upper * 0.5)
        .min(0.075);
    if upper < 0.004 && lower < 0.004 {
        return None;
    }
    let amount = side * (1.0 - hold);
    let swing = tilt(e - a, upper * amount);
    let bend = tilt(w - e, lower * amount);
    (swing != Quat::IDENTITY || bend != Quat::IDENTITY).then_some([swing, bend])
}

trait SaturatingSubF32 {
    fn saturating_sub_f32(self, rhs: f32) -> f32;
}
impl SaturatingSubF32 for f32 {
    #[inline]
    fn saturating_sub_f32(self, rhs: f32) -> f32 {
        (self - rhs).max(0.0)
    }
}

// A hard max changes hand velocity abruptly as the closest point on
// the coat moves between the wrist and fingers. Use a quadratic join
// within 32 mm. It gives up to 8 mm extra room, and is exact outside.
fn farther(a: f32, b: f32) -> f32 {
    const BLEND: f32 = 0.032;
    let overlap = (BLEND - (a - b).abs()).max(0.);
    a.max(b) + overlap * overlap * (0.25 / BLEND)
}

fn nearer(a: f32, b: f32) -> f32 {
    -farther(-a, -b)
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

// The new forearm is bend * parent. Re-express the hand in its new
// parent without erasing either the fitted elbow or the blade's turn.
fn carry_orientation(hand: Quat, parent: Quat, bend: Quat, grip: f32) -> Quat {
    if grip <= 0. || bend == Quat::IDENTITY {
        return hand;
    }
    let fitted = (bend * parent).inverse() * parent * hand;
    hand.slerp(fitted.normalize(), grip).normalize()
}

pub(crate) fn restore(
    mut rigs: Query<&mut Sleeves>,
    mut fingers: Query<&mut Fingers>,
    mut limbs: Query<&mut Transform>,
) {
    // Undo the last contact before the enclosing sleeve solve. Preserve
    // any newer rotation that another performance has already written.
    for mut hand in &mut fingers {
        for (id, saved) in hand.digits.into_iter().zip(&mut hand.previous) {
            if let Some((raw, fitted)) = saved.take()
                && let Ok(mut tf) = limbs.get_mut(id)
                && tf.rotation == fitted
            {
                tf.rotation = raw;
            }
        }
    }
    for mut rig in &mut rigs {
        if let Some((raw, applied)) = rig.reach.as_deref().and_then(grip::Reach::clavicles) {
            for (i, start) in [2, 7].into_iter().enumerate() {
                if raw[i] != applied[i]
                    && let Ok(mut tf) = limbs.get_mut(rig.chain[start])
                    && tf.rotation == applied[i]
                {
                    tf.rotation = raw[i];
                }
            }
        }
        for (arm, start) in [3, 8].into_iter().enumerate() {
            if let Some((raw, solved)) = rig.last[arm].take() {
                for k in 0..4 {
                    if raw[k] != solved[k]
                        && let Ok(mut t) = limbs.get_mut(rig.chain[start + k])
                        && t.rotation == solved[k]
                    {
                        t.rotation = raw[k];
                    }
                }
            }
        }
    }
}

/// Wave-17 (`W17-3`, `#993 H2`) + Wave-18 (`W18-P2B`, `#1080 P0-2`): Computes smooth speed- and
/// state-driven `L_Wrap`/`R_Wrap` morph target weights (`MorphWeights[11..13]`) for Hero's fitted
/// HM08 body mesh so fingers curl naturally through PIP+DIP instead of zeroing to a rigid flat
/// starfish rake or clenching into a stiff thumb-out sprint fist:
/// - `0.52` at idle / stroll / walk / turn-in-place (natural relaxed anatomical curve)
/// - `0.66` at jog ramping smoothly to `0.76` at sprint / evade (relaxed athletic half-cupped hand)
/// - `0.60` during unarmed peaceful guard-strafe
/// - `0.96` on armed weapon grip / strike / parry / armed guard.
#[must_use]
pub(crate) fn compute_hero_hand_wrap_weights(sim: &jianghu_sim::SimWorld) -> [f32; 2] {
    let p = &sim.player;
    if p.hp <= 0 {
        return [0.30, 0.30];
    }
    if super::courser::holding_reins(sim) {
        return [grip::rein_wrap(); 2];
    }
    let speed_mps = (p.vel_x_mm as f32 * 0.001).hypot(p.vel_z_mm as f32 * 0.001);
    let st = &p.combat_style_state;
    let unarmed_guard_suppressed =
        super::battle_motion::hero_unarmed_peaceful_guard_suppressed(sim);
    let active_combat = st.strike_phase.is_active()
        || (!unarmed_guard_suppressed
            && !matches!(st.parry_phase, jianghu_sim::combat_style::ParryPhase::None))
        || p.action_ticks > 0
        || sim.deck.charging;
    let armed_guard = super::hero_armed_guard_active(
        sim,
        super::resolve_hero_right_hand_item(sim, 0.35, speed_mps, false),
    );
    if active_combat || armed_guard {
        let two_hand_or_dual = matches!(
            st.weapon,
            jianghu_sim::combat_style::WeaponFamily::Dadao
                | jianghu_sim::combat_style::WeaponFamily::Qiang
                | jianghu_sim::combat_style::WeaponFamily::Tiegon
                | jianghu_sim::combat_style::WeaponFamily::Shuangbi
        );
        return if two_hand_or_dual {
            [0.96, 0.96]
        } else {
            [0.62, 0.96]
        };
    }
    if p.guard_ticks > 0 || unarmed_guard_suppressed {
        // Wave-18 (`W18-3` / `W18-P2B`, `#1080 P0-1`): Unarmed peaceful guard-strafe uses relaxed
        // poised finger curl (`0.60`, inside `0.58..=0.65`) instead of `0.96` sword-hilt fist grip!
        return [0.60, 0.60];
    }
    if st.evade_phase.is_active() || p.dash_ticks > 0 || speed_mps >= 4.6 {
        // Wave-18 (`W18-P2B`, `#1080 P0-2`): Relaxed athletic half-cupped runner hand (`0.76`, down
        // from `0.88`) matching `loco_sota`'s tucked thumb without stiff clenched sprint fists.
        return [0.76, 0.76];
    }
    if speed_mps >= 2.8 || p.anim_state == jianghu_sim::agents::ANIM_RUN {
        let t = ((speed_mps - 2.8) / 1.8).clamp(0.0, 1.0);
        let w = 0.66 + t * 0.10;
        return [w, w];
    }
    [0.52, 0.52]
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn fit(
    mut rigs: Query<(Entity, &mut Sleeves)>,
    faces: Query<&super::presence::Presence>,
    mut opponents: super::opponents::Armory,
    mut transforms: ParamSet<(TransformHelper, Query<&mut Transform>)>,
    mut cloth: Query<(&Pleats, &mut MorphWeights)>,
    mut fingers: Query<(&mut Fingers, &mut MorphWeights), Without<Pleats>>,
    bones: Query<&super::HeroBoneJoint>,
    hands: Query<(&grip::Hand, &Children)>,
    weapons: Query<(&HeroWeaponVisual, &Visibility)>,
    props: Query<(&SongHandPropVisual, &Visibility)>,
    sota_ctx: (
        Option<Res<crate::SimRes>>,
        Option<Res<super::dead_blend::HeroLocoSotaRuntime>>,
        Option<Res<super::battle_motion::BattleMotionRuntime>>,
    ),
) {
    let (sim_res, loco_rt, battle_rt) = sota_ctx;
    let steering = sim_res
        .as_deref()
        .is_some_and(|sim| super::courser::holding_reins(&sim.0));
    let hero_sota_owned = loco_rt.as_deref().is_some_and(|rt| rt.active_loco_sota)
        || battle_rt
            .as_deref()
            .is_some_and(|rt| rt.hero_active_last_frame);
    {
        let limbs = transforms.p1();
        for (panel, mut weights) in &mut cloth {
            panel.fit(&mut weights, &limbs);
        }
    }
    let mounted = |children: &Children| {
        children.iter().find_map(|e| {
            let (slot, vis) = weapons.get(e).ok()?;
            if *vis == Visibility::Hidden {
                return None;
            }
            slot.mounted_class()
        })
    };
    for (hips, mut rig) in &mut rigs {
        let protected = std::mem::take(&mut rig.hold);
        let rival = if !rig.hero
            && let (Some(model), Some(sim)) = (rig.npc, sim_res.as_deref())
        {
            opponents.equip(
                model,
                [rig.chain[5], rig.chain[10]],
                &sim.0,
                protected != [0.; 2],
            )
        } else {
            None
        };
        let issued = hands.get(rig.chain[10]).ok();
        // Transform propagation has not run yet. Read this tick's animated
        // parents, before borrowing either arm for sleeve clearance.
        let target = rival
            .as_ref()
            .or_else(|| issued.map(|(hand, _)| hand))
            .and_then(|hand| hand.blade)
            .filter(|_| protected == [0.; 2])
            .and_then(|b| {
                let chest = transforms
                    .p0()
                    .compute_global_transform(rig.chain[1])
                    .ok()?;
                b.in_chest(chest)
            });
        let mut limbs = transforms.p1();
        let rider = if steering && rig.hero && protected == [0.; 2] {
            limbs.get(hips).ok().copied()
        } else {
            None
        };
        let Ok(mut joints) = limbs.get_many_mut(rig.chain) else {
            rig.reach = None;
            continue;
        };
        if let Some(hips) = rider {
            rig.reach = None;
            rig.last = [None; 2];
            let chest = super::courser::seat_local()
                .mul_transform(hips)
                .mul_transform(*joints[0])
                .mul_transform(*joints[1]);
            let [l, r] = arm_chains(&joints);
            if let (Some(left), Some(right)) = (l.rein(chest, true), r.rein(chest, false)) {
                apply_grip(&mut rig, &mut joints, [left, right]);
            }
            continue;
        }
        // Wave-17 (`W17-3`, `#993`): Yield `sleeves::open()`'s wide `±0.351 m` (`70 cm` wingspan!)
        // arm-shove whenever `loco_sota` or `BattleMotionGraph` owns Hero (`loco_sota` already solves
        // torso-SDF arm clearance cleanly — killing "invisible lat syndrome"!).
        // A strike must keep the same arm and finger pose. The face
        // system has already resolved the current motion owner.
        let performer = rig.npc.and_then(|id| faces.get(id).ok());
        let occupied = rival.is_some() || performer.is_some_and(|face| face.yield_hands);
        let tight_guard_only = occupied || (rig.hero && hero_sota_owned);
        {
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
                let opening = if tight_guard_only {
                    inner_coat_guard(points, side, rig.model, protected[arm])
                } else {
                    layer_open(points, side, rig.model, protected[arm])
                };
                let [swing, bend] = if !tight_guard_only && rig.gu && protected[arm] == 0. {
                    walking(points, opening.unwrap_or([Quat::IDENTITY; 2]), side)
                } else if let Some(rotations) = opening {
                    rotations
                } else {
                    rig.last[arm] = None;
                    continue;
                };
                let raw: grip::Rotations = std::array::from_fn(|k| joints[start + k].rotation);
                let q = swing * upper.rotation;
                let grip = performer.map_or(0., |face| face.prop_grip(rig.chain[start + 2]));
                let solved = [
                    (shoulder.rotation.inverse() * q).normalize(),
                    (q.inverse() * bend * elbow.rotation).normalize(),
                    carry_orientation(raw[2], elbow.rotation, bend, grip),
                    raw[3],
                ];
                if solved.iter().all(|v| v.is_finite()) {
                    joints[start].rotation = solved[0];
                    joints[start + 1].rotation = solved[1];
                    if grip > 0. {
                        joints[start + 2].rotation = solved[2];
                    }
                    rig.last[arm] = Some((raw, solved));
                }
            }
        }
        let wielding = rival.as_ref().or_else(|| {
            let (hand, kids) = issued?;
            (rig.hero && mounted(kids) == Some(hand.wield?.class)).then_some(hand)
        });
        if protected == [0.; 2]
            && let Some(hand) = wielding
            && let Some(wield) = hand.wield
        {
            let arms = arm_chains(&joints);
            let pivots = [*joints[2], *joints[7]];
            let reach = rig.reach.get_or_insert_with(Default::default);
            if let Some((mut pose, turns)) = reach.mount(wield, arms, pivots, hand.draw, target) {
                // Each archetype has a different rest angle at the first knuckle.
                if rival.is_some() {
                    for (side, arm) in pose.iter_mut().enumerate() {
                        if let Some((bend, _)) = grip::grasp_for(rig.model, wield.class, side == 0)
                        {
                            arm[3] = (arm[2] * bend).normalize();
                        }
                    }
                }
                joints[2].rotation = turns[0];
                joints[7].rotation = turns[1];
                apply_grip(&mut rig, &mut joints, pose);
                continue;
            }
        }
        let Some((hand, children)) = issued else {
            rig.reach = None;
            continue;
        };
        let Some(draw) = hand.draw.filter(|_| protected == [0.; 2]) else {
            // Another activity or an interaction owns these hands.
            rig.reach = None;
            continue;
        };
        let mut cover = None;
        match draw.held {
            Some(grip::Held::Weapon(class)) => {
                if !children.iter().any(|e| {
                    weapons
                        .get(e)
                        .is_ok_and(|(v, _)| v.mounted_class() == Some(class))
                }) {
                    rig.reach = None;
                    continue;
                }
            }
            Some(item @ (grip::Held::Umbrella | grip::Held::Lantern)) => {
                let kind = if item == grip::Held::Lantern {
                    SongHandPropKind::SilkLotusLantern
                } else {
                    SongHandPropKind::OiledPaperUmbrella
                };
                let held = children.iter().find(|&e| {
                    props.get(e).is_ok_and(|(v, vis)| {
                        v.is_hero && v.kind == kind && *vis != Visibility::Hidden
                    })
                });
                if item == grip::Held::Umbrella {
                    cover = held;
                }
                if held.is_none() {
                    rig.reach = None;
                    continue;
                }
            }
            None if rig.reach.is_none() => continue,
            None => {}
        }
        if grasp(&mut rig, &mut joints, draw, target.map(|m| m.line))
            && let Some(id) = cover
            && let Ok(mut prop) = limbs.get_mut(id)
        {
            *prop = grip::shelter(prop.scale);
        }
    }
    let base_wrap = sim_res
        .as_deref()
        .map_or([0.52, 0.52], |s| compute_hero_hand_wrap_weights(&s.0));
    for (mut node, mut shapes) in &mut fingers {
        // Only the forged scene actually attached to this hand owns its
        // grip. A combat pose may bypass the ordinary reach solver.
        if shapes.weights().len() != 13 {
            continue;
        }
        let serving = shapes.weights()[10] > 0.0;
        let weapon = hands
            .get(node.right_hand)
            .ok()
            .filter(|_| !steering && !serving)
            .and_then(|(_, children)| mounted(children));
        let grasp = weapon.map_or([None; 2], |class| {
            node.close(class, &bones, &mut transforms.p1())
        });
        let target = if serving {
            [0.0, 0.0]
        } else {
            let reach_wrap = rigs
                .get(node.hips)
                .ok()
                .and_then(|(_, rig)| rig.reach.as_deref())
                .map_or([0.0, 0.0], |reach| reach.wrap.to_array());
            [
                base_wrap[0].max(reach_wrap[0]).clamp(0.0, 1.0),
                base_wrap[1].max(reach_wrap[1]).clamp(0.0, 1.0),
            ]
        };
        let cur = [shapes.weights()[11], shapes.weights()[12]];
        let next = [0, 1].map(|i| {
            if let Some(wrap) = grasp[i] {
                return wrap;
            }
            // Seed immediately from uninitialized `0.0` so frame 0 renders relaxed curled hands.
            if steering
                || (cur[i] <= 1e-4 && target[i] > 0.0)
                || (target[i] - cur[i]).abs() <= 0.002
            {
                target[i]
            } else {
                cur[i] + (target[i] - cur[i]) * 0.35
            }
        });
        if shapes.weights()[11..] != next {
            shapes.weights_mut()[11..].copy_from_slice(&next);
        }
    }
}

// Both arms must read the same pair of target points. Compute in the
// chest frame after the ordinary sleeve clearance, then convert the
// rotations back to the animated parent chain.
fn grasp(
    rig: &mut Sleeves,
    joints: &mut [Mut<Transform>; 12],
    input: grip::Draw,
    target: Option<grip::Line>,
) -> bool {
    let arms = arm_chains(joints);
    let Some(pair) = rig
        .reach
        .get_or_insert_with(Default::default)
        .sample(input, arms, target)
    else {
        return false;
    };
    apply_grip(rig, joints, pair);
    true
}

fn arm_chains(joints: &[Mut<Transform>; 12]) -> [grip::Arm; 2] {
    let starts = [3, 8];
    starts.map(|start| {
        let mut parent = *joints[start - 1];
        grip::Arm {
            joints: std::array::from_fn(|k| {
                parent = parent.mul_transform(*joints[start + k]);
                parent
            }),
        }
    })
}

fn apply_grip(rig: &mut Sleeves, joints: &mut [Mut<Transform>; 12], pair: [grip::Rotations; 2]) {
    for (arm, start) in [3, 8].into_iter().enumerate() {
        let mut parent = joints[start - 1].rotation;
        let solved = pair[arm].map(|absolute| {
            let q = (parent.inverse() * absolute).normalize();
            parent = absolute;
            q
        });
        let raw = rig.last[arm].map_or_else(
            || std::array::from_fn(|k| joints[start + k].rotation),
            |(before, _)| before,
        );
        for k in 0..4 {
            joints[start + k].rotation = solved[k];
        }
        rig.last[arm] = Some((raw, solved));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fitted_elbow_does_not_reverse_the_drawn_blade() {
        let hand = Quat::from_rotation_z(-1.01);
        let parent = Quat::from_euler(EulerRot::YXZ, 0.6, 0.2, -1.3);
        for angle in [-0.46, 0.18, 0.52] {
            let bend = Quat::from_rotation_y(angle);
            let after = |grip| carry_orientation(hand, parent, bend, grip);
            assert_eq!(after(0.), hand);
            for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                assert!((bend * parent * after(1.) * axis).abs_diff_eq(parent * hand * axis, 1e-5));
            }
            assert!((hand.angle_between(after(0.5)) - angle.abs() * 0.5).abs() < 2e-5);
        }
    }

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
    fn iron_tassets_leave_room_for_the_trailing_fingertips() {
        // Hu's Walk_Natural at the start of the passing step, in
        // metres relative to the fitted bind frame. Mirror the arm.
        for sign in [-1., 1.] {
            let [a, e, w, k, t] = [
                [0.228, 1.507, -0.152],
                [0.253, 1.250, -0.240],
                [0.225, 0.998, -0.136],
                [0.175, 0.905, -0.090],
                [0.118, 0.866, -0.113],
            ]
            .map(|[x, y, z]| Vec3::new(sign * x, y, z));
            let limb = [a, e, w, k, t];
            let [upper, lower] = layer_open(limb, sign, Model::Hu, 0.).unwrap();
            let moved = a + upper * (e - a);
            let tip = moved + lower * (t - e);
            assert!(sign * tip.x > 0.389 && sign * tip.x < 0.43);
            assert!((tip.distance(moved) - e.distance(t)).abs() < 1e-6);
            assert!(layer_open(limb, sign, Model::Hu, 1.).is_none());
            assert!(layer_open(limb.map(|p| p + Vec3::Z * 0.85), sign, Model::Hu, 0.).is_none());
        }
    }

    #[test]
    fn beizi_allows_a_low_elbow_without_resting_the_hand_inside_the_skirt() {
        // Linwan, Idle_Relaxed, first sample. Mirror both sides.
        for side in [-1., 1.] {
            let arm = [
                [0.1346, 1.2890, -0.0788],
                [0.1735, 1.0537, -0.0791],
                [0.1803, 0.8580, 0.0092],
                [0.1655, 0.7786, 0.0535],
                [0.1095, 0.7319, 0.0508],
            ]
            .map(|[x, y, z]| Vec3::new(side * x, y, z));
            let [a, e, _, _, t] = arm;
            let [swing, bend] = layer_open(arm, side, Model::Lin, 0.).unwrap();
            let elbow = a + swing * (e - a);
            let tip = elbow + bend * (t - e);
            assert!((0.20..0.24).contains(&(side * elbow.x)));
            assert!((0.29..0.35).contains(&(side * tip.x)));
            assert!((tip.distance(elbow) - t.distance(e)).abs() < 1e-6);
            assert!(layer_open(arm, side, Model::Lin, 1.).is_none());
            assert!(layer_open(arm.map(|p| p + Vec3::Z * 0.6), side, Model::Lin, 0.).is_none());
        }
        // As the closest landmark changes the hand cannot jerk outwards.
        let room = |x: f32| farther(0.10 + x, 0.10 - x);
        assert!((room(0.) - 0.108).abs() < 1e-6);
        assert!((room(0.001) - room(0.)).abs() < 0.0001);
        assert_eq!(room(0.03), 0.10 + 0.03);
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
        let actor = app
            .world_mut()
            .spawn(super::super::presence::Presence::default())
            .id();
        app.world_mut().spawn(Sleeves {
            chain,
            pelvis: Transform::IDENTITY,
            model: Model::Zhang,
            npc: Some(actor),
            gu: false,
            hero: false,
            hold: [0.; 2],
            reach: None,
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
        app.world_mut()
            .get_mut::<super::super::presence::Presence>(actor)
            .unwrap()
            .yield_hands = true;
        app.update();
        assert_eq!(rot(&app), Quat::IDENTITY);
        app.world_mut()
            .get_mut::<super::super::presence::Presence>(actor)
            .unwrap()
            .yield_hands = false;
        app.update();
        assert_eq!(rot(&app), q);
    }

    #[test]
    fn w17_sleeves_yields_to_loco_sota_and_drives_hero_hand_wrap_morphs() {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        // 1. Verify exact speed/state `L_Wrap`/`R_Wrap` ladder (`0.52 -> 0.66..0.76 -> 0.76 -> 0.96`).
        let idle = compute_hero_hand_wrap_weights(&sim);
        assert!((idle[0] - 0.52).abs() < 1e-4 && (idle[1] - 0.52).abs() < 1e-4);

        sim.player.vel_x_mm = 3_200;
        let jog = compute_hero_hand_wrap_weights(&sim);
        assert!(jog[0] >= 0.66 && jog[0] < 0.76 && (jog[0] - jog[1]).abs() < 1e-4);

        sim.player.vel_x_mm = 5_800;
        let sprint = compute_hero_hand_wrap_weights(&sim);
        assert!((sprint[0] - 0.76).abs() < 1e-4 && (sprint[1] - 0.76).abs() < 1e-4);

        sim.player.vel_x_mm = 0;
        sim.player.combat_style_state.start_strike(
            jianghu_sim::combat_style::WeaponFamily::Dadao,
            jianghu_sim::combat_style::CombatBeatKind::Heavy,
            0,
        );
        let grip_two_hand = compute_hero_hand_wrap_weights(&sim);
        assert!((grip_two_hand[0] - 0.96).abs() < 1e-4 && (grip_two_hand[1] - 0.96).abs() < 1e-4);

        // 2. Verify Hero `Sleeves` yields `open()` arm-shove when `HeroLocoSotaRuntime.active_loco_sota`
        //    is true AND drives `MorphWeights[11..13]` cleanly instead of zeroing to `[0.0, 0.0]`!
        let mut app = App::new();
        let mut sim_idle =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        sim_idle.player.vel_x_mm = 5_500; // Sprint -> 0.76 relaxed half-cupped wrap!
        app.insert_resource(crate::SimRes(sim_idle));
        let loco_rt = super::super::dead_blend::HeroLocoSotaRuntime {
            active_loco_sota: true,
            ..Default::default()
        };
        app.insert_resource(loco_rt);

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
        let rig_ent = app
            .world_mut()
            .spawn(Sleeves {
                chain,
                pelvis: Transform::IDENTITY,
                model: Model::Xingzhe,
                npc: None,
                gu: false,
                hero: true,
                hold: [0.; 2],
                reach: None,
                last: [None; 2],
            })
            .id();
        let body_morph_ent = app
            .world_mut()
            .spawn((
                Fingers {
                    hips: rig_ent,
                    right_hand: chain[10],
                    digits: [
                        chain[6],
                        Entity::PLACEHOLDER,
                        chain[11],
                        Entity::PLACEHOLDER,
                    ],
                    previous: [None; 4],
                },
                MorphWeights::new(vec![0.0; 13], None).unwrap(),
            ))
            .id();

        app.add_systems(Update, (restore, fit).chain());
        app.update();

        // Hero arm MUST NOT be shoved outward by `sleeves::open()` when `loco_sota` owns Hero!
        assert_eq!(
            app.world().get::<Transform>(chain[3]).unwrap().rotation,
            Quat::IDENTITY,
            "sleeves::open() must yield completely when HeroLocoSotaRuntime owns Hero"
        );
        let w = app
            .world()
            .get::<MorphWeights>(body_morph_ent)
            .unwrap()
            .weights();
        assert!(
            (w[11] - 0.76).abs() < 1e-4 && (w[12] - 0.76).abs() < 1e-4,
            "sleeves::fit must drive Hero L_Wrap/R_Wrap morphs to 0.76 at sprint (got {:?})",
            &w[11..]
        );
    }

    #[test]
    fn w18_unarmed_peaceful_strafe_uses_relaxed_hand_wrap_morphs() {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        // Peaceful unarmed guard-strafe (`guard_ticks > 0` + sim `GuardRaise`/`ActiveDeflect`,
        // no weapon in hand): MUST use relaxed 0.58..=0.65 (never 0.96 fist!).
        sim.player.guard_ticks = 14;
        sim.player.vel_x_mm = 1_800;
        sim.player.combat_style_state.update_guard(
            jianghu_sim::combat_style::WeaponFamily::Jian,
            true,
            14,
        );
        let unarmed_guard = compute_hero_hand_wrap_weights(&sim);
        assert!(
            (0.58..=0.65).contains(&unarmed_guard[0]) && (0.58..=0.65).contains(&unarmed_guard[1]),
            "unarmed peaceful GuardRaise strafe must use relaxed 0.58..=0.65 L/R_Wrap (not 0.96 fist!), got {unarmed_guard:?}"
        );
        // Also during initial passive guard-entry `ActiveDeflect` ticks while unarmed:
        sim.player.guard_ticks = 4;
        sim.player.combat_style_state.update_guard(
            jianghu_sim::combat_style::WeaponFamily::Jian,
            true,
            4,
        );
        let unarmed_deflect = compute_hero_hand_wrap_weights(&sim);
        assert!(
            (0.58..=0.65).contains(&unarmed_deflect[0])
                && (0.58..=0.65).contains(&unarmed_deflect[1]),
            "unarmed guard-entry ActiveDeflect must use relaxed 0.58..=0.65 L/R_Wrap, got {unarmed_deflect:?}"
        );
        // Armed combat guard (`combo_timer > 0` -> visible weapon): firm 0.96 grip on weapon hand!
        sim.player.combo_timer = 12;
        let armed_guard = compute_hero_hand_wrap_weights(&sim);
        assert!(
            (armed_guard[1] - 0.96).abs() < 1e-4,
            "armed combat guard must retain 0.96 sword-hand wrap, got {armed_guard:?}"
        );
    }
}
