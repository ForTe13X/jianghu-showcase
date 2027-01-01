//! A small performance layer for HM08. No camera input. Read the selected
//! character's neighbours, bind once, then pose the skeleton after sampling.
use crate::{FrameSimDelta, SimRes, wave1_render::LakeResident};
use bevy::prelude::*;
mod balance;
pub(crate) mod expression;

#[derive(Component, Default)]
pub(crate) struct Presence {
    channels: Vec<Entity>,
    drivers: Option<[Joint; 4]>,
    carriage: Option<Box<balance::Balance>>,
    swing: Option<balance::Swing>,
    fingers: Option<[Joint; 2]>,
    wrists: Option<[Joint; 2]>,
    palm: Palm,
    idle: bool,
    /// Yields hand/finger posing when `BattleMotionGraph` or active counter `Performer` owns an NPC.
    yield_hands: bool,
    /// Marks a loaded non-27J skeleton (e.g. 72J `CharGenResidentV2`) for O(1) skip.
    non_27j_skeleton: bool,
    wrist_pronate: f32,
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
pub(crate) const HERO_BODY: &str = "song_hero_xingzhe_27j_BodyMesh";
pub(crate) const SELLER_BODY: &str = "song_merchant_zhang_27j_BodyMesh";

// Ten expression channels followed by eight signed resident coordinates.
// An unrelated garment can have the same number of shape keys.
pub(crate) fn resident_face(count: usize, node: Option<&str>) -> bool {
    count == 18
        && matches!(
            node,
            Some(
                "song_constable_zhan_27j_BodyMesh"
                    | "song_constable_zhan_27j_LashesAndBrowsMesh"
                    | "song_scholar_su_27j_BodyMesh"
                    | "song_scholar_su_27j_LashesAndBrowsMesh"
                    | "song_scholar_su_27j_SongFacialHair"
            )
        )
}

pub(crate) fn known_face(count: usize, node: Option<&str>) -> bool {
    matches!(count, 10 | 11)
        || (count == 12 && node == Some(SELLER_BODY))
        || (count == 13 && node == Some(HERO_BODY))
        || resident_face(count, node)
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
    // The hero's two grasp channels belong to the posed hands. Keep the
    // previous sample until the arm solver has evaluated this draw.
    // A resident keeps the profile fitted by chargen_v2, even for a
    // full blink, a changed mood or an interrupted conversation.
    let n = match n {
        13 => 11,
        18 => 10,
        _ => n,
    };
    if weights.weights()[..n] != desired[..n] {
        weights.weights_mut()[..n].copy_from_slice(&desired[..n]);
    }
    true
}

impl Presence {
    pub(crate) fn eye_nodes(&self) -> Option<[Entity; 2]> {
        let [_, _, l, r] = self.drivers.as_ref()?;
        Some([l.id, r.id])
    }

    fn bind(
        &mut self,
        root: Entity,
        kids: &Query<&Children>,
        names: &Query<&Name>,
        shapes: &Query<&mut MorphWeights>,
    ) {
        // Body, lashes, teeth and tongue can arrive separately. Su's
        // beard needs its own expression sample, even on a late load.
        let expected = if matches!(self.palm, Palm::Scholar) {
            6
        } else {
            5
        };
        if self.drivers.is_some()
            && self.fingers.is_some()
            && self.wrists.is_some()
            && self.channels.len() >= expected
        {
            return;
        }
        let mut joints = [None; 4];
        let mut digits = [None; 2];
        let mut hands = [None; 2];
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
                    joints[k] = Some(id);
                }
                if let Some(k) = ["L_Fingers", "R_Fingers"].iter().position(|&s| s == label) {
                    digits[k] = Some(id);
                }
                if let Some(k) = ["L_Hand", "R_Hand"].iter().position(|&s| s == label) {
                    hands[k] = Some(id);
                }
            }
        }
        self.palm = palm.unwrap_or_default();
        // W16 R2-2 (`P0-3`): Bind `self.fingers` unconditionally whenever `["L_Fingers", "R_Fingers"]`
        // exist (defaulting `self.palm` to `Palm::Service`), so Six Doors Crimson Brocade and any
        // custom HM08 hero outfit mesh ALWAYS receive natural relaxed knuckle curl!
        if let [Some(l), Some(r)] = digits {
            let same = self
                .fingers
                .as_ref()
                .is_some_and(|cur| cur[0].id == l && cur[1].id == r);
            if !same {
                self.fingers = Some([l, r].map(|id| Joint { id, previous: None }));
            }
        } else {
            self.fingers = None;
        }
        if let [Some(l), Some(r)] = hands {
            let same = self
                .wrists
                .as_ref()
                .is_some_and(|cur| cur[0].id == l && cur[1].id == r);
            if !same {
                self.wrists = Some([l, r].map(|id| Joint { id, previous: None }));
            }
        } else {
            self.wrists = None;
        }
        if let [Some(n), Some(h), Some(l), Some(r)] = joints {
            let same = self.drivers.as_ref().is_some_and(|cur| {
                cur[0].id == n && cur[1].id == h && cur[2].id == l && cur[3].id == r
            });
            if !same {
                self.drivers = Some([n, h, l, r].map(|id| Joint { id, previous: None }));
            }
        }
    }

    /// Binds ONLY the 27J `L_Fingers`/`R_Fingers`, `L_Hand`/`R_Hand`, and `Palm` archetype for
    /// Qinghe & outer-region street/town 27J NPCs without touching head/eye `drivers` or FACS
    /// `channels` (already owned by `sync_hm08_facs_and_npc_clips`). Zero per-frame heap allocs
    /// and O(1) early-out once bound or once a 72J `CharGenResidentV2` skeleton is detected.
    fn bind_hands_only(&mut self, root: Entity, kids: &Query<&Children>, names: &Query<&Name>) {
        if self.non_27j_skeleton || (self.fingers.is_some() && self.wrists.is_some()) {
            return;
        }
        if kids.get(root).is_err() {
            return;
        }
        let mut digits = [None; 2];
        let mut hands = [None; 2];
        let mut palm = None;
        let mut saw_72j = false;
        for id in kids.iter_descendants(root) {
            if let Ok(n) = names.get(id) {
                let label = n.as_str();
                if matches!(label, "Index01L" | "Index01R" | "HandL" | "HandR") {
                    saw_72j = true;
                    break;
                }
                if let Some(binding) = Palm::of(label) {
                    palm = Some(binding);
                }
                if let Some(k) = ["L_Fingers", "R_Fingers"].iter().position(|&s| s == label) {
                    digits[k] = Some(id);
                }
                if let Some(k) = ["L_Hand", "R_Hand"].iter().position(|&s| s == label) {
                    hands[k] = Some(id);
                }
            }
        }
        if saw_72j {
            self.non_27j_skeleton = true;
            self.fingers = None;
            self.wrists = None;
            return;
        }
        if let Some(binding) = palm {
            self.palm = binding;
        }
        if let [Some(l), Some(r)] = digits {
            let same = self
                .fingers
                .as_ref()
                .is_some_and(|cur| cur[0].id == l && cur[1].id == r);
            if !same {
                self.fingers = Some([l, r].map(|id| Joint { id, previous: None }));
            }
        }
        if let [Some(l), Some(r)] = hands {
            let same = self
                .wrists
                .as_ref()
                .is_some_and(|cur| cur[0].id == l && cur[1].id == r);
            if !same {
                self.wrists = Some([l, r].map(|id| Joint { id, previous: None }));
            }
        }
    }

    /// Read the displayed body after animation, including the optional
    /// hand shapes. Reject incomplete or divergent facial surfaces.
    pub(crate) fn displayed_body<'a>(&self, shapes: &'a Query<&MorphWeights>) -> Option<&'a [f32]> {
        let mut body = None;
        let mut shared = None;
        for &id in &self.channels {
            let weights = shapes.get(id).ok()?.weights();
            let face = weights.get(..10)?;
            if shared.is_some_and(|s: &[f32]| s != face) {
                return None;
            }
            shared = Some(face);
            if matches!(weights.len(), 11 | 13) && body.replace(weights).is_some() {
                return None;
            }
        }
        if self.channels.len() == 5 { body } else { None }
    }

    fn expression(
        &mut self,
        weights: [f32; 10],
        shapes: &mut Query<&mut MorphWeights>,
        names: &Query<&Name>,
        boatman: bool,
        grip: f32,
    ) {
        self.channels.retain(|&id| {
            let Ok(mut w) = shapes.get_mut(id) else {
                return false;
            };
            apply_face(
                &mut w,
                names.get(id).ok().map(Name::as_str),
                weights,
                grip,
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

/// Wave-17 Pass #2 (`#1017 P1-5`): Computes natural relaxed knuckle curl (`~0.46 rad`) and
/// subtle inward wrist ease (`0.14 rad`) for non-Hero 27J street/town & regional NPCs across
/// all 31 regions, while yielding cleanly (`yield_hands = true`) whenever `BattleMotionGraph`
/// owns a combatant/boss or `confectionery::performance` actively serves at the counter.
#[inline]
pub(crate) fn compute_npc_relaxed_hand_pose(
    sim: &jianghu_sim::SimWorld,
    hm08_rig: Option<&super::Hm08NpcRig>,
    is_legend_boss: bool,
    has_performer: bool,
) -> ([f32; 2], f32, bool) {
    if is_legend_boss {
        return ([0.0, 0.0], 0.0, true);
    }
    if has_performer && sim.counter.phase != jianghu_sim::sim::confection::Sale::Ready {
        return ([0.0, 0.0], 0.0, true);
    }
    if let Some(rig) = hm08_rig
        && rig.sim_idx < sim.agents.tier0_count
    {
        let i = rig.sim_idx;
        let sim_style = sim.combat_style_for_agent(i);
        let dead = sim.agents.ai_state[i] == super::AI_DEAD
            || sim.agents.anim_state[i] == super::ANIM_DEAD;
        let hit_react_live =
            sim_style.is_some_and(|s| s.hit_react.is_active() || s.hit_react.is_collapse_fall());
        let style_active = sim_style.is_some_and(|s| {
            s.strike_phase.is_active()
                || !matches!(s.parry_phase, jianghu_sim::combat_style::ParryPhase::None)
                || s.evade_phase.is_active()
                || s.hit_react.is_active()
                || s.hit_react.is_collapse_fall()
        });
        let attacking = !dead
            && (sim.agents.anim_state[i] == super::ANIM_ATTACK || sim.agents.attack_windup[i] > 0);
        if style_active
            || attacking
            || hit_react_live
            || sim.agents.hit_flash[i] > 0
            || sim.agents.stun_ticks[i] > 0
        {
            return ([0.0, 0.0], 0.0, true);
        }
        if dead {
            return ([0.30, 0.30], 0.0, false);
        }
        let speed_mps = super::m(sim.agents.vel_x_mm[i]).hypot(super::m(sim.agents.vel_z_mm[i]));
        if sim.agents.anim_state[i] == super::ANIM_RUN || speed_mps > 2.2 {
            return ([0.52, 0.56], 0.14, false);
        }
    }
    ([0.45, 0.48], 0.14, false)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn lake_faces(
    mut commands: Commands,
    sim: Res<SimRes>,
    dt: Res<FrameSimDelta>,
    kids: Query<&Children>,
    names: Query<&Name>,
    mut actors: Query<(Entity, &LakeResident, &Transform, &mut Presence)>,
    untagged_npcs: Query<
        Entity,
        (
            Or<(
                With<super::Hm08NpcRig>,
                With<crate::wave1_render::Wave1RegionalCitizenVis>,
            )>,
            Without<Presence>,
            Without<LakeResident>,
            Without<super::PlayerSkinnedRig>,
            Without<crate::chargen_v2::LiveSong72JRigSpawned>,
        ),
    >,
    mut street_npcs: Query<
        (
            Entity,
            &mut Presence,
            Option<&super::Hm08NpcRig>,
            Has<super::WuxiaLegendBossRig>,
            Has<crate::confectionery::performance::Performer>,
            Has<crate::chargen_v2::LiveSong72JRigSpawned>,
        ),
        (
            Or<(
                With<super::Hm08NpcRig>,
                With<crate::wave1_render::Wave1RegionalCitizenVis>,
            )>,
            Without<LakeResident>,
            Without<super::PlayerSkinnedRig>,
        ),
    >,
    mut shapes: Query<&mut MorphWeights>,
) {
    let s = &sim.0;

    // Wave-17 Pass #2 (`#1017 P1-5`): Extend natural relaxed ~0.46 rad finger curl + subtle
    // inward wrist ease to ALL non-Hero 27J street/town & regional NPCs across all 31 regions.
    for root in &untagged_npcs {
        commands.entity(root).insert(Presence {
            idle: true,
            ..default()
        });
    }
    for (root, mut face, hm08_rig, is_legend_boss, has_performer, is_live_72j) in &mut street_npcs {
        if is_live_72j {
            face.non_27j_skeleton = true;
            face.fingers = None;
            face.wrists = None;
            continue;
        }
        face.bind_hands_only(root, &kids, &names);
        if face.non_27j_skeleton {
            continue;
        }
        let (grip, wrist_pronate, yield_hands) =
            compute_npc_relaxed_hand_pose(s, hm08_rig, is_legend_boss, has_performer);
        face.idle = true;
        face.grip = grip;
        face.wrist_pronate = wrist_pronate;
        face.yield_hands = yield_hands;
    }

    if s.active_region != jianghu_world::WorldRegionId::LinanWestLake {
        return;
    }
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
        if who.0 == LakeResident::BOATMAN {
            face.grip = [0.35, 0.38];
            face.wrist_pronate = 0.0;
        } else {
            face.grip = [0.45, 0.48];
            face.wrist_pronate = 0.12;
        }
        face.yield_hands = false;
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
            0.,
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
    // W16-5 (`L1`): Bind HM08 hero palm/finger joints across ALL 31 regions (not just West Lake!)
    // so hands carry natural anatomical finger curl during idle/walk/jog/sprint/combat instead of
    // flat-splayed bind-pose palms (`#905 L1`).
    face.bind(e, &kids, &names, &shapes);
    let speed_mps = super::m(p.vel_x_mm).hypot(super::m(p.vel_z_mm));
    let natural_grip = compute_hero_relaxed_grip(s, speed_mps);
    let combat_busy = p.combat_style_state.strike_phase.is_active()
        || !matches!(
            p.combat_style_state.parry_phase,
            jianghu_sim::combat_style::ParryPhase::None
        )
        || p.combat_style_state.evade_phase.is_active()
        || p.action_ticks > 0
        || p.guard_ticks > 0
        || p.active_activity != jianghu_core::ActivityKind::None
        || p.hp <= 0;
    face.wrist_pronate = if combat_busy { 0.0 } else { 0.18 };
    if s.active_region != jianghu_world::WorldRegionId::LinanWestLake
        || p.action_ticks > 0
        || p.hp <= 0
    {
        face.gaze = Gaze::default();
        face.grip = natural_grip;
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
        [0.48 + grip, 0.52 + 0.72 * grip]
    };
}

/// Computes natural physiological HM08 knuckle flexion `[left, right]` (`rad`) across all 31
/// regions so idle/walk/turn/brake hands hang with soft anatomical curvature (`0.48..0.52 rad`),
/// athletic jog/sprint/evade hands gently close (`0.58..0.72 rad`), and combat grips stay firm.
#[inline]
pub(crate) fn compute_hero_relaxed_grip(sim: &jianghu_sim::SimWorld, speed_mps: f32) -> [f32; 2] {
    let p = &sim.player;
    if p.hp <= 0 {
        return [0.28, 0.28];
    }
    let st = &p.combat_style_state;
    if st.strike_phase.is_active()
        || !matches!(st.parry_phase, jianghu_sim::combat_style::ParryPhase::None)
        || p.action_ticks > 0
        || p.guard_ticks > 0
    {
        let two_hand_or_dual = matches!(
            st.weapon,
            jianghu_sim::combat_style::WeaponFamily::Dadao
                | jianghu_sim::combat_style::WeaponFamily::Qiang
                | jianghu_sim::combat_style::WeaponFamily::Tiegon
                | jianghu_sim::combat_style::WeaponFamily::Shuangbi
        );
        return if two_hand_or_dual {
            [0.88, 0.92]
        } else {
            [0.54, 0.90]
        };
    }
    if st.evade_phase.is_active() || p.dash_ticks > 0 || speed_mps > 3.8 {
        return [0.66, 0.72];
    }
    if speed_mps > 2.2 || p.anim_state == jianghu_sim::agents::ANIM_RUN {
        return [0.58, 0.62];
    }
    [0.48, 0.52]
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
    Heroine,
    Warlord,
}

impl Palm {
    fn of(name: &str) -> Option<Self> {
        match name {
            SELLER_BODY | HERO_BODY => Some(Self::Service),
            "song_scholar_su_27j_BodyMesh" => Some(Self::Scholar),
            "song_constable_zhan_27j_BodyMesh" => Some(Self::Constable),
            "song_heroine_linwan_27j_BodyMesh" => Some(Self::Heroine),
            "song_warlord_hu_27j_BodyMesh" => Some(Self::Warlord),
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
            Self::Heroine => [-0.129_878, 0.145_699, 0.171_739, 0.965_613],
            Self::Warlord => [-0.122_861, 0.176_044, 0.176_865, 0.960_537],
        };
        let rest = Quat::from_xyzw(x, y * side, z * side, w).normalize();
        Quat::from_rotation_z(side * flex) * rest
    }
}
pub(crate) fn finger_rotation(left: bool, flex: f32) -> Quat {
    Palm::Service.turn(left, flex)
}

#[allow(clippy::type_complexity)]
pub(crate) fn pose_gaze(
    mut faces: Query<(&mut Presence, Has<super::PlayerSkinnedRig>)>,
    mut joints: Query<&mut Transform>,
    combat: Option<Res<super::dead_blend::HeroDeadBlendController>>,
    sota_rt: (
        Option<Res<super::dead_blend::HeroLocoSotaRuntime>>,
        Option<Res<super::battle_motion::BattleMotionRuntime>>,
    ),
) {
    let (loco_rt, battle_rt) = sota_rt;
    let hero_sota_owned = loco_rt.as_deref().is_some_and(|rt| rt.active_loco_sota)
        || battle_rt
            .as_deref()
            .is_some_and(|rt| rt.hero_active_last_frame);
    for (mut face, hero) in &mut faces {
        let yield_hand_to_sota = hero && hero_sota_owned;
        let yield_npc_hands = !hero && face.yield_hands;
        let Presence {
            carriage,
            swing,
            grip,
            ..
        } = &mut *face;
        if let Some(upper) = carriage {
            upper.pose(&mut joints, swing.as_mut(), grip);
        }
        let pronate = face.wrist_pronate;
        let mut drop_wrists = false;
        if let Some(wrists) = &mut face.wrists {
            if yield_hand_to_sota {
                // Wave-17 (`W17-3`, `#993`): Never stack a 2nd `wrist_pronate` onto `loco_sota`
                // or `BattleMotionGraph`'s authoritative inward-palm wrist pose!
                for joint in wrists.iter_mut() {
                    joint.previous = None;
                }
            } else if yield_npc_hands {
                for joint in wrists.iter_mut() {
                    if let Ok(mut tf) = joints.get_mut(joint.id) {
                        joint.reset(&mut tf);
                    } else {
                        drop_wrists = true;
                        break;
                    }
                }
            } else {
                for (i, joint) in wrists.iter_mut().enumerate() {
                    if let Ok(mut tf) = joints.get_mut(joint.id) {
                        if pronate > 0.001 {
                            let sign = if i == 0 { 1.0 } else { -1.0 };
                            let delta = Quat::from_rotation_y(sign * pronate)
                                * Quat::from_rotation_z(-sign * pronate * 0.45);
                            joint.apply(&mut tf, delta);
                        } else {
                            joint.reset(&mut tf);
                        }
                    } else {
                        drop_wrists = true;
                        break;
                    }
                }
            }
        }
        if drop_wrists {
            face.wrists = None;
        }
        if face.idle {
            let grip = face.grip;
            let palm = face.palm;
            let mut drop_fingers = false;
            if let Some(ids) = &mut face.fingers {
                if yield_hand_to_sota {
                    // Let `loco_sota` / `BattleMotionGraph` + `sleeves.rs` `L_Wrap`/`R_Wrap`
                    // morphs own Hero's fingers cleanly without duplicate overwrites.
                    for joint in ids.iter_mut() {
                        joint.previous = None;
                    }
                } else if yield_npc_hands {
                    for joint in ids.iter_mut() {
                        if let Ok(mut tf) = joints.get_mut(joint.id) {
                            joint.reset(&mut tf);
                        } else {
                            drop_fingers = true;
                            break;
                        }
                    }
                } else {
                    let apply_curl = grip[0] > 0.01 || grip[1] > 0.01;
                    for (i, joint) in ids.iter_mut().enumerate() {
                        if let Ok(mut tf) = joints.get_mut(joint.id) {
                            joint.reset(&mut tf);
                            if apply_curl {
                                let raw = tf.rotation;
                                tf.rotation = palm.turn(i == 0, grip[i]);
                                joint.previous = Some((raw, tf.rotation));
                            }
                        } else {
                            drop_fingers = true;
                            break;
                        }
                    }
                }
            }
            if drop_fingers {
                face.fingers = None;
            }
            let eyes = combat
                .as_ref()
                .filter(|_| hero)
                .map_or(Vec2::ZERO, |c| c.vor_gaze.eyes());
            for (index, joint) in face.drivers.iter_mut().flatten().enumerate() {
                if let Ok(mut tf) = joints.get_mut(joint.id) {
                    joint.reset(&mut tf);
                    if index >= 2 && eyes != Vec2::ZERO {
                        joint.apply(&mut tf, eye_rotation(eyes));
                    }
                }
            }
            continue;
        }
        let grip = face.grip;
        let palm = face.palm;
        let mut drop_fingers = false;
        if let Some(ids) = &mut face.fingers {
            if yield_hand_to_sota {
                for joint in ids.iter_mut() {
                    joint.previous = None;
                }
            } else if yield_npc_hands {
                for joint in ids.iter_mut() {
                    if let Ok(mut tf) = joints.get_mut(joint.id) {
                        joint.reset(&mut tf);
                    } else {
                        drop_fingers = true;
                        break;
                    }
                }
            } else {
                for (i, joint) in ids.iter_mut().enumerate() {
                    if let Ok(mut tf) = joints.get_mut(joint.id) {
                        joint.reset(&mut tf);
                        let raw = tf.rotation;
                        tf.rotation = palm.turn(i == 0, grip[i]);
                        joint.previous = Some((raw, tf.rotation));
                    } else {
                        drop_fingers = true;
                        break;
                    }
                }
            }
        }
        if drop_fingers {
            face.fingers = None;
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
        let hero = mesh(13);
        let constable = mesh(18);
        let profile = [-1., 0.4, 0., 0.13, -0.91, -0.65, 0.22, 1.];
        world
            .get_mut::<MorphWeights>(constable)
            .unwrap()
            .weights_mut()[10..]
            .copy_from_slice(&profile);
        world.get_mut::<MorphWeights>(hero).unwrap().weights_mut()[11..]
            .copy_from_slice(&[0.31, 0.95]);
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
        assert!(!drive(&mut world, hero, Some(SELLER_BODY), 0., true));
        assert!(drive(&mut world, hero, Some(HERO_BODY), 0.15, true));
        assert_eq!(&sample(&world, hero)[10..], &[0.15, 0.31, 0.95]);
        assert!(!drive(&mut world, constable, Some(HERO_BODY), 1., false));
        assert!(drive(
            &mut world,
            constable,
            Some("song_constable_zhan_27j_BodyMesh"),
            1.,
            false
        ));
        assert_eq!(&sample(&world, constable)[10..], &profile);
        for id in [gu, shop, older, hero, constable] {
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
    fn linan_profiles_and_relaxed_fingers_match_the_passing_rigs() {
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
            let meshes = doc["meshes"].as_array().unwrap();
            let mut surfaces = vec!["BodyMesh", "LashesAndBrowsMesh"];
            if actor == "scholar_su" {
                surfaces.push("SongFacialHair");
            }
            for part in surfaces {
                let name = format!("song_{actor}_27j_{part}");
                let node = nodes.iter().find(|n| n["name"] == name).unwrap();
                let mesh = &meshes[node["mesh"].as_u64().unwrap() as usize];
                let keys = mesh["extras"]["targetNames"].as_array().unwrap();
                assert!(resident_face(keys.len(), Some(&name)));
                assert!(
                    keys[10..]
                        .iter()
                        .map(|v| v.as_str().unwrap())
                        .eq(jianghu_core::resident_dna::FACE_PCA_AXIS_NAMES)
                );
                assert_eq!(
                    mesh["primitives"][0]["targets"].as_array().unwrap().len(),
                    keys.len()
                );
                assert!(
                    mesh["weights"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .all(|n| n.as_f64() == Some(0.))
                );
            }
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

    #[test]
    fn w16_l1_relaxed_finger_curl_applies_across_all_31_regions_outside_west_lake() {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        sim.active_region = jianghu_world::WorldRegionId::QingheTown;
        let idle_grip = compute_hero_relaxed_grip(&sim, 0.0);
        assert!(
            idle_grip[0] >= 0.30 && idle_grip[1] >= 0.30,
            "idle/walk grip in Qinghe must stay naturally curled (not 0.0 flat palm), got {idle_grip:?}"
        );
        let sprint_grip = compute_hero_relaxed_grip(&sim, 5.2);
        assert!(
            sprint_grip[0] > idle_grip[0] && sprint_grip[1] > idle_grip[1],
            "sprint grip must close tighter than idle grip"
        );
        sim.player.combat_style_state.start_strike(
            jianghu_sim::combat_style::WeaponFamily::Dadao,
            jianghu_sim::combat_style::CombatBeatKind::Heavy,
            0,
        );
        let combat_grip = compute_hero_relaxed_grip(&sim, 1.5);
        assert!(
            combat_grip[0] >= 0.85 && combat_grip[1] >= 0.88,
            "two-handed Dadao combat grip must close firmly on both hands"
        );

        // Verify pose_gaze applies relaxed palm curl even when `face.idle == true` outside West Lake!
        let mut app = App::new();
        let l_finger = app.world_mut().spawn(Transform::IDENTITY).id();
        let r_finger = app.world_mut().spawn(Transform::IDENTITY).id();
        app.world_mut().spawn((
            super::super::PlayerSkinnedRig,
            Presence {
                fingers: Some([
                    Joint {
                        id: l_finger,
                        previous: None,
                    },
                    Joint {
                        id: r_finger,
                        previous: None,
                    },
                ]),
                palm: Palm::Service,
                idle: true,
                grip: idle_grip,
                ..Default::default()
            },
        ));
        app.add_systems(Update, pose_gaze);
        app.update();
        let l_rot = app.world().get::<Transform>(l_finger).unwrap().rotation;
        let r_rot = app.world().get::<Transform>(r_finger).unwrap().rotation;
        let l_flat = Palm::Service.turn(true, 0.0);
        let r_flat = Palm::Service.turn(false, 0.0);
        assert!(
            l_rot.angle_between(l_flat).to_degrees() > 15.0
                && r_rot.angle_between(r_flat).to_degrees() > 15.0,
            "pose_gaze must curl fingers outside West Lake instead of resetting to flat palm"
        );
    }

    #[test]
    fn w16_r2_six_doors_crimson_brocade_hero_binds_fingers_and_applies_relaxed_curl_and_pronation()
    {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        sim.active_region = jianghu_world::WorldRegionId::QingheTown;
        let idle_grip = compute_hero_relaxed_grip(&sim, 0.0);
        assert!(
            (0.48..=0.55).contains(&idle_grip[0]) && (0.48..=0.55).contains(&idle_grip[1]),
            "relaxed idle/walk curl must sit in 0.48..=0.55 rad, got {idle_grip:?}"
        );

        // Simulate the Six Doors Crimson Brocade hero mesh whose body mesh name is NOT in
        // `Palm::of(...)` (`Palm::of == None`), verifying unconditional `self.fingers` +
        // `self.wrists` binding and soft relaxed anatomical curl + inward wrist pronation!
        let unknown_body = "six_doors_crimson_brocade_hero_BodyMesh";
        assert!(Palm::of(unknown_body).is_none());

        let mut app = App::new();
        app.insert_resource(crate::SimRes(sim));
        app.insert_resource(crate::FrameSimDelta {
            seconds: 1.0 / 60.0,
            ..default()
        });
        let rig_root = app
            .world_mut()
            .spawn((
                super::super::PlayerSkinnedRig,
                Transform::IDENTITY,
                Presence::default(),
            ))
            .id();
        let l_hand = app
            .world_mut()
            .spawn((Name::new("L_Hand"), Transform::IDENTITY))
            .id();
        let r_hand = app
            .world_mut()
            .spawn((Name::new("R_Hand"), Transform::IDENTITY))
            .id();
        let l_finger = app
            .world_mut()
            .spawn((Name::new("L_Fingers"), Transform::IDENTITY))
            .id();
        let r_finger = app
            .world_mut()
            .spawn((Name::new("R_Fingers"), Transform::IDENTITY))
            .id();
        let body_mesh = app
            .world_mut()
            .spawn((Name::new(unknown_body), Transform::IDENTITY))
            .id();
        app.world_mut()
            .entity_mut(rig_root)
            .add_children(&[body_mesh, l_hand, r_hand, l_finger, r_finger]);

        app.add_systems(Update, (lake_hero, pose_gaze).chain());
        app.update();
        // Run a second frame to confirm zero wrist/finger accumulation wind-up!
        let l_hand_rot_1 = app.world().get::<Transform>(l_hand).unwrap().rotation;
        let r_hand_rot_1 = app.world().get::<Transform>(r_hand).unwrap().rotation;
        app.update();

        let presence = app.world().get::<Presence>(rig_root).unwrap();
        assert!(
            presence.fingers.is_some(),
            "Six Doors Crimson Brocade hero MUST bind self.fingers even when Palm::of is None"
        );
        assert!(
            presence.wrists.is_some(),
            "Six Doors Crimson Brocade hero MUST bind self.wrists for soft inward pronation"
        );

        let l_rot = app.world().get::<Transform>(l_finger).unwrap().rotation;
        let r_rot = app.world().get::<Transform>(r_finger).unwrap().rotation;
        let l_flat = Palm::Service.turn(true, 0.0);
        let r_flat = Palm::Service.turn(false, 0.0);
        assert!(
            l_rot.angle_between(l_flat).to_degrees() >= 25.0
                && r_rot.angle_between(r_flat).to_degrees() >= 25.0,
            "Six Doors hero fingers must visibly curl >= 25° from flat mannequin palm (L={:.1}°, R={:.1}°)",
            l_rot.angle_between(l_flat).to_degrees(),
            r_rot.angle_between(r_flat).to_degrees(),
        );

        let l_hand_rot_2 = app.world().get::<Transform>(l_hand).unwrap().rotation;
        let r_hand_rot_2 = app.world().get::<Transform>(r_hand).unwrap().rotation;
        assert!(
            l_hand_rot_1.angle_between(Quat::IDENTITY).to_degrees() >= 8.0
                && r_hand_rot_1.angle_between(Quat::IDENTITY).to_degrees() >= 8.0,
            "idle/walk wrists must receive soft inward pronation"
        );
        assert!(
            l_hand_rot_1.abs_diff_eq(l_hand_rot_2, 1e-5)
                && r_hand_rot_1.abs_diff_eq(r_hand_rot_2, 1e-5),
            "repeated frames must NOT wind up wrist pronation"
        );
    }

    #[test]
    fn w17_presence_yields_hero_hand_and_wrist_to_loco_sota_while_curling_hm08_npcs() {
        let mut app = App::new();
        let loco_rt = super::super::dead_blend::HeroLocoSotaRuntime {
            active_loco_sota: true,
            ..Default::default()
        };
        app.insert_resource(loco_rt);

        let hero_sota_hand = Quat::from_rotation_y(0.31);
        let hero_sota_finger = Quat::from_rotation_z(-0.42);
        let h_lh = app
            .world_mut()
            .spawn(Transform::from_rotation(hero_sota_hand))
            .id();
        let h_rh = app
            .world_mut()
            .spawn(Transform::from_rotation(hero_sota_hand))
            .id();
        let h_lf = app
            .world_mut()
            .spawn(Transform::from_rotation(hero_sota_finger))
            .id();
        let h_rf = app
            .world_mut()
            .spawn(Transform::from_rotation(hero_sota_finger))
            .id();
        app.world_mut().spawn((
            super::super::PlayerSkinnedRig,
            Presence {
                wrists: Some([
                    Joint {
                        id: h_lh,
                        previous: None,
                    },
                    Joint {
                        id: h_rh,
                        previous: None,
                    },
                ]),
                fingers: Some([
                    Joint {
                        id: h_lf,
                        previous: None,
                    },
                    Joint {
                        id: h_rf,
                        previous: None,
                    },
                ]),
                palm: Palm::Service,
                idle: true,
                wrist_pronate: 0.18,
                grip: [0.52, 0.52],
                ..Default::default()
            },
        ));

        // Non-loco_sota HM08 NPC MUST still receive relaxed knuckle curl!
        let npc_lf = app.world_mut().spawn(Transform::IDENTITY).id();
        let npc_rf = app.world_mut().spawn(Transform::IDENTITY).id();
        app.world_mut().spawn(Presence {
            fingers: Some([
                Joint {
                    id: npc_lf,
                    previous: None,
                },
                Joint {
                    id: npc_rf,
                    previous: None,
                },
            ]),
            palm: Palm::Scholar,
            idle: false,
            grip: [0.42, 0.44],
            ..Default::default()
        });

        app.add_systems(Update, pose_gaze);
        app.update();

        assert_eq!(
            app.world().get::<Transform>(h_lh).unwrap().rotation,
            hero_sota_hand,
            "pose_gaze must NOT stack a 2nd wrist_pronate onto loco_sota Hero L_Hand"
        );
        assert_eq!(
            app.world().get::<Transform>(h_lf).unwrap().rotation,
            hero_sota_finger,
            "pose_gaze must NOT overwrite loco_sota Hero L_Fingers"
        );
        let npc_rot = app.world().get::<Transform>(npc_lf).unwrap().rotation;
        let npc_flat = Palm::Scholar.turn(true, 0.0);
        assert!(
            npc_rot.angle_between(npc_flat).to_degrees() >= 20.0,
            "HM08 NPCs must retain relaxed finger curl in pose_gaze"
        );
    }

    #[test]
    fn w17_r2_qinghe_and_regional_27j_street_npcs_receive_relaxed_curl_and_wrist_ease() {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        sim.active_region = jianghu_world::WorldRegionId::QingheTown;

        // Verify all 5 27J GLB rest rotations (including Heroine & Warlord) match `Palm::turn(0.0)`
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/models/m38_chars");
        for (file, body_name) in [
            ("song_merchant_zhang_27j_fit.glb", SELLER_BODY),
            (
                "song_heroine_linwan_27j.glb",
                "song_heroine_linwan_27j_BodyMesh",
            ),
            ("song_warlord_hu_27j.glb", "song_warlord_hu_27j_BodyMesh"),
        ] {
            use std::io::Read;
            let mut f = std::fs::File::open(dir.join(file)).unwrap();
            let mut hdr = [0u8; 20];
            f.read_exact(&mut hdr).unwrap();
            let len = u32::from_le_bytes(hdr[12..16].try_into().unwrap()) as usize;
            let mut buf = vec![0u8; len];
            f.read_exact(&mut buf).unwrap();
            let doc: serde_json::Value = serde_json::from_slice(&buf).unwrap();
            let nodes = doc["nodes"].as_array().unwrap();
            let palm = Palm::of(body_name).unwrap();
            for (left, jname) in [(true, "L_Fingers"), (false, "R_Fingers")] {
                let node = nodes.iter().find(|n| n["name"] == jname).unwrap();
                let rest =
                    Quat::from_array(serde_json::from_value(node["rotation"].clone()).unwrap())
                        .normalize();
                assert!(
                    palm.turn(left, 0.0).abs_diff_eq(rest, 0.000_002),
                    "{file} {jname} rest mismatch"
                );
            }
        }

        // Verify ECS schedule: `lake_faces`, `lake_hero`, and `pose_gaze` initialize with 0 B0001
        // conflicts AND attach relaxed ~0.46 rad curl + inward wrist ease to Qinghe `Hm08NpcRig`
        // AND outer-region `Wave1RegionalCitizenVis`, while yielding for active combatants & 72J!
        let mut world = World::new();
        // Make agent 1 actively attacking so we prove `BattleMotionGraph` combatants yield cleanly
        if sim.agents.tier0_count > 1 {
            sim.agents.anim_state[1] = super::super::ANIM_ATTACK;
        }
        world.insert_resource(crate::SimRes(sim));
        world.insert_resource(crate::FrameSimDelta {
            seconds: 1.0 / 60.0,
            move_requested: false,
        });

        let spawn_27j = |world: &mut World, body: &str| {
            let l_hand = world.spawn((Name::new("L_Hand"), Transform::IDENTITY)).id();
            let r_hand = world.spawn((Name::new("R_Hand"), Transform::IDENTITY)).id();
            let l_fin = world
                .spawn((Name::new("L_Fingers"), Transform::IDENTITY))
                .id();
            let r_fin = world
                .spawn((Name::new("R_Fingers"), Transform::IDENTITY))
                .id();
            let mesh = world
                .spawn((Name::new(body.to_owned()), Transform::IDENTITY))
                .id();
            (l_hand, r_hand, l_fin, r_fin, mesh)
        };

        // 1. Qinghe pink-robed 27J street merchant (`Hm08NpcRig`, ambient `Sale::Ready`)
        let (m_lh, m_rh, m_lf, m_rf, m_body) = spawn_27j(&mut world, SELLER_BODY);
        let merchant_root = world
            .spawn((
                super::super::Hm08NpcRig {
                    sim_idx: 0,
                    archetype: 2,
                    mood: 1,
                    active_clip: 0,
                    clip_time: 0.0,
                    seed_phase: 0.0,
                },
                crate::confectionery::performance::Performer::new(true),
                Transform::IDENTITY,
            ))
            .add_children(&[m_body, m_lh, m_rh, m_lf, m_rf])
            .id();

        // 2. Outer-region 27J citizen (`Wave1RegionalCitizenVis`, heroine archetype)
        let (r_lh, r_rh, r_lf, r_rf, r_body) =
            spawn_27j(&mut world, "song_heroine_linwan_27j_BodyMesh");
        let regional_root = world
            .spawn((
                crate::wave1_render::Wave1RegionalCitizenVis {
                    citizen_idx: 0,
                    archetype: 0,
                    base_y: 0.0,
                    last_x: 0.0,
                    last_z: 0.0,
                    anim_bound: true,
                    last_walking: false,
                },
                Transform::IDENTITY,
            ))
            .add_children(&[r_body, r_lh, r_rh, r_lf, r_rf])
            .id();

        // 3. Actively attacking combatant (`sim_idx = 1`) must yield cleanly without overwriting
        let battle_hand = Quat::from_rotation_x(0.41);
        let battle_fin = Quat::from_rotation_z(-0.77);
        let c_lh = world
            .spawn((Name::new("L_Hand"), Transform::from_rotation(battle_hand)))
            .id();
        let c_rh = world
            .spawn((Name::new("R_Hand"), Transform::from_rotation(battle_hand)))
            .id();
        let c_lf = world
            .spawn((Name::new("L_Fingers"), Transform::from_rotation(battle_fin)))
            .id();
        let c_rf = world
            .spawn((Name::new("R_Fingers"), Transform::from_rotation(battle_fin)))
            .id();
        let c_body = world
            .spawn((
                Name::new("song_constable_zhan_27j_BodyMesh"),
                Transform::IDENTITY,
            ))
            .id();
        let combat_root = world
            .spawn((
                super::super::Hm08NpcRig {
                    sim_idx: 1,
                    archetype: 3,
                    mood: 2,
                    active_clip: 0,
                    clip_time: 0.0,
                    seed_phase: 0.0,
                },
                Transform::IDENTITY,
            ))
            .add_children(&[c_body, c_lh, c_rh, c_lf, c_rf])
            .id();

        // 4. 72J regional citizen with real `song_citizen_72j_base.glb` bone names (`Index01L`,
        //    `HandL`) must be skipped in O(1) (`non_27j_skeleton = true`), and a tagged
        //    `LiveSong72JRigSpawned` citizen must never receive `Presence` at all!
        let idx72 = world
            .spawn((
                Name::new(crate::chargen_v2::SONG_72J_FINGER_BONE_NAMES[3]),
                Transform::IDENTITY,
            ))
            .id();
        let hand72 = world.spawn((Name::new("HandL"), Transform::IDENTITY)).id();
        let citizen_72j = world
            .spawn((
                crate::wave1_render::Wave1RegionalCitizenVis {
                    citizen_idx: 1,
                    archetype: 1,
                    base_y: 0.0,
                    last_x: 0.0,
                    last_z: 0.0,
                    anim_bound: true,
                    last_walking: false,
                },
                Transform::IDENTITY,
            ))
            .add_children(&[hand72, idx72])
            .id();
        let live_72j = world
            .spawn((
                crate::wave1_render::Wave1RegionalCitizenVis {
                    citizen_idx: 2,
                    archetype: 1,
                    base_y: 0.0,
                    last_x: 0.0,
                    last_z: 0.0,
                    anim_bound: true,
                    last_walking: false,
                },
                crate::chargen_v2::LiveSong72JRigSpawned,
                Transform::IDENTITY,
            ))
            .id();

        let mut sched = Schedule::default();
        sched.add_systems((lake_faces, lake_hero, pose_gaze).chain());
        sched
            .initialize(&mut world)
            .expect("presence systems must initialize with 0 B0001 conflicts");

        // Tick 1 inserts `Presence`; Tick 2 binds + poses; Tick 3 verifies zero wrist wind-up!
        sched.run(&mut world);
        sched.run(&mut world);
        let m_lh_rot_2 = world.get::<Transform>(m_lh).unwrap().rotation;
        let m_rh_rot_2 = world.get::<Transform>(m_rh).unwrap().rotation;
        sched.run(&mut world);

        let m_pres = world.get::<Presence>(merchant_root).unwrap();
        assert!((0.44..=0.50).contains(&m_pres.grip[0]) && (0.44..=0.50).contains(&m_pres.grip[1]));
        let m_lf_rot = world.get::<Transform>(m_lf).unwrap().rotation;
        let m_rf_rot = world.get::<Transform>(m_rf).unwrap().rotation;
        assert!(
            m_lf_rot
                .angle_between(Palm::Service.turn(true, 0.0))
                .to_degrees()
                >= 24.0
                && m_rf_rot
                    .angle_between(Palm::Service.turn(false, 0.0))
                    .to_degrees()
                    >= 24.0,
            "Qinghe 27J merchant fingers must curl ~26° (~0.46 rad) naturally"
        );
        assert!(
            m_lh_rot_2.angle_between(Quat::IDENTITY).to_degrees() >= 6.0
                && m_rh_rot_2.angle_between(Quat::IDENTITY).to_degrees() >= 6.0,
            "Qinghe 27J merchant wrists must receive subtle inward ease"
        );
        assert!(
            m_lh_rot_2.abs_diff_eq(world.get::<Transform>(m_lh).unwrap().rotation, 1e-5),
            "repeated frames must NOT wind up NPC wrist ease"
        );

        let r_lf_rot = world.get::<Transform>(r_lf).unwrap().rotation;
        assert!(
            r_lf_rot
                .angle_between(Palm::Heroine.turn(true, 0.0))
                .to_degrees()
                >= 24.0,
            "regional 27J heroine citizen must receive relaxed curl using Heroine rest frame"
        );
        assert!(
            world
                .get::<Presence>(regional_root)
                .unwrap()
                .fingers
                .is_some()
        );

        // Active attacking combatant must retain its BattleMotionGraph hand & finger pose untouched
        assert!(world.get::<Presence>(combat_root).unwrap().yield_hands);
        assert_eq!(world.get::<Transform>(c_lh).unwrap().rotation, battle_hand);
        assert_eq!(world.get::<Transform>(c_lf).unwrap().rotation, battle_fin);

        // 72J citizen must be flagged `non_27j_skeleton` and leave its 72J bone untouched
        let p72 = world.get::<Presence>(citizen_72j).unwrap();
        assert!(p72.non_27j_skeleton && p72.fingers.is_none());
        assert_eq!(
            world.get::<Transform>(idx72).unwrap().rotation,
            Quat::IDENTITY
        );
        assert!(
            world.get::<Presence>(live_72j).is_none(),
            "LiveSong72JRigSpawned citizens must never receive a Presence component"
        );
    }
}
