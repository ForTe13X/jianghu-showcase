//! Sleeve room in a fitted coat. Work in the rest frame of the pelvis,
//! after sampling and reaching. No queries against every other actor or
//! their triangles. Restoring the input first matters for held poses.
use super::{HeroWeaponVisual, grip};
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
    apron: bool,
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
pub(crate) struct Fingers(Entity);

pub(crate) fn bind(
    mut commands: Commands,
    parts: Query<(&SkinnedMesh, &ChildOf), Added<SkinnedMesh>>,
    names: Query<&Name>,
    parents: Query<&ChildOf>,
    residents: Query<&crate::wave1_render::LakeResident>,
    heroes: Query<(), With<super::PlayerSkinnedRig>>,
) {
    for (skin, parent) in &parts {
        if skin.joints.len() != 27 {
            continue;
        }
        let Ok(n) = names.get(parent.parent()) else {
            continue;
        };
        if n.as_str() == super::presence::HERO_BODY {
            commands
                .entity(parent.parent())
                .try_insert(Fingers(skin.joints[0]));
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
            let is_hero = n.as_str() == "song_hero_xingzhe_27j_Cuff_R"
                || parents
                    .iter_ancestors(skin.joints[0])
                    .any(|e| heroes.contains(e));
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
                hero: is_hero,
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
    mut rigs: Query<&mut Sleeves>,
    mut transforms: ParamSet<(TransformHelper, Query<&mut Transform>)>,
    mut cloth: Query<(&Pleats, &mut MorphWeights)>,
    mut fingers: Query<(&Fingers, &mut MorphWeights), Without<Pleats>>,
    hands: Query<(&grip::Hand, &Children)>,
    weapons: Query<&HeroWeaponVisual>,
    props: Query<(&SongHandPropVisual, &Visibility)>,
    sota_ctx: (
        Option<Res<crate::SimRes>>,
        Option<Res<super::dead_blend::HeroLocoSotaRuntime>>,
        Option<Res<super::battle_motion::BattleMotionRuntime>>,
    ),
) {
    let (sim_res, loco_rt, battle_rt) = sota_ctx;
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
    for mut rig in &mut rigs {
        let protected = std::mem::take(&mut rig.hold);
        let issued = hands.get(rig.chain[10]).ok();
        // Transform propagation has not run yet. Read this tick's animated
        // parents, before borrowing either arm for sleeve clearance.
        let target = issued
            .and_then(|(hand, _)| hand.blade)
            .filter(|_| protected == [0.; 2])
            .and_then(|b| {
                let chest = transforms
                    .p0()
                    .compute_global_transform(rig.chain[1])
                    .ok()?;
                b.in_chest(chest)
            });
        let mut limbs = transforms.p1();
        let Ok(mut joints) = limbs.get_many_mut(rig.chain) else {
            rig.reach = None;
            continue;
        };
        // Wave-17 (`W17-3`, `#993`): Yield `sleeves::open()`'s wide `±0.351 m` (`70 cm` wingspan!)
        // arm-shove whenever `loco_sota` or `BattleMotionGraph` owns Hero (`loco_sota` already solves
        // torso-SDF arm clearance cleanly — killing "invisible lat syndrome"!).
        if !(rig.hero && hero_sota_owned) {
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
                let raw: grip::Rotations = std::array::from_fn(|k| joints[start + k].rotation);
                let q = swing * upper.rotation;
                let solved = [
                    (shoulder.rotation.inverse() * q).normalize(),
                    (q.inverse() * bend * elbow.rotation).normalize(),
                    raw[2],
                    raw[3],
                ];
                if solved.iter().all(|v| v.is_finite()) {
                    joints[start].rotation = solved[0];
                    joints[start + 1].rotation = solved[1];
                    rig.last[arm] = Some((raw, solved));
                }
            }
        } else {
            rig.last = [None; 2];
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
                if !children
                    .iter()
                    .any(|e| weapons.get(e).is_ok_and(|v| v.mounted_on_hand(class)))
                {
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
        if grasp(&mut rig, &mut joints, draw, target)
            && let Some(id) = cover
            && let Ok(mut prop) = limbs.get_mut(id)
        {
            *prop = grip::shelter(prop.scale);
        }
    }
    let base_wrap = sim_res
        .as_deref()
        .map_or([0.52, 0.52], |s| compute_hero_hand_wrap_weights(&s.0));
    for (node, mut shapes) in &mut fingers {
        // Counter service (`weights[10] > 0`) owns the hand while serving at the confectionery
        // counter; outside counter service, drive `L_Wrap`/`R_Wrap` (`weights[11..13]`) smoothly
        // across `[0.52..0.96]` (and take max with any active `grip::Reach` wrap) so HM08 fingers
        // ALWAYS flex naturally through PIP+DIP instead of hard-zeroing to `[0.0, 0.0]`!
        if shapes.weights().len() != 13 {
            continue;
        }
        let target = if shapes.weights()[10] > 0.0 {
            [0.0, 0.0]
        } else {
            let reach_wrap = rigs
                .get(node.0)
                .ok()
                .and_then(|rig| rig.reach.as_deref())
                .map_or([0.0, 0.0], |reach| reach.wrap.to_array());
            [
                base_wrap[0].max(reach_wrap[0]).clamp(0.0, 1.0),
                base_wrap[1].max(reach_wrap[1]).clamp(0.0, 1.0),
            ]
        };
        let cur = [shapes.weights()[11], shapes.weights()[12]];
        let next = [0, 1].map(|i| {
            // Seed immediately from uninitialized `0.0` so frame 0 renders relaxed curled hands.
            if (cur[i] <= 1e-4 && target[i] > 0.0) || (target[i] - cur[i]).abs() <= 0.002 {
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
    let starts = [3, 8];
    let arms = starts.map(|start| {
        let mut parent = *joints[start - 1];
        grip::Arm {
            joints: std::array::from_fn(|k| {
                parent = parent.mul_transform(*joints[start + k]);
                parent
            }),
        }
    });
    let Some(pair) = rig
        .reach
        .get_or_insert_with(Default::default)
        .sample(input, arms, target)
    else {
        return false;
    };
    for (arm, start) in starts.into_iter().enumerate() {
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
    true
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
                apron: false,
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
                Fingers(rig_ent),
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
