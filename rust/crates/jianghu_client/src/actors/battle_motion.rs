//! **Wave-16 (`M124`, Track `W16-5`) Universal `BattleMotionGraph`** — Zero-Allocation
//! 7-Weapon 4-Phase Kinetic Strikes, 4-Way 3-Phase Qinggong Evades, Parry/Riposte Kinematics,
//! Shared Hero/NPC/Boss `HitReactImpulse` & Multi-Tick `CollapseFall`, and Seamless
//! `loco_sota <-> battle` `InertializerC1` Continuity (`< 50 us/fr`, `<= 28 m` active culling).
//!
//! Strictly ONE-WAY client animation layer (`PostUpdate`, zero mutation back into `SimWorld`):
//! - Reads `W16-1` authoritative `PlayerState::{combat_style_state, strike_phase, evade_dir,
//!   evade_phase, parry_phase, hitstop_ticks, hit_react}` and `SimWorld::combatant_styles` /
//!   `wuxia_gauntlet`.
//! - Zero per-frame heap/`Vec` allocations; full 25-bone combat solver executes strictly on
//!   Hero + active nearby combatants within `ACTIVE_COMBATANT_RADIUS_M = 28.0 m`.
//! - Keeps `loco_sota` lower-body zero-skate 3-rocker slope Foot-IK active underneath grounded
//!   guard strafes and `upper_body_only_capable` light strikes, while full-body heavy strikes
//!   and directional 3-phase evades run live `SceneGroundSampler` 2-bone slope Foot-IK with
//!   `InertializerC1` handoffs (`0` joint pops `> 45°`, `< 5 mm` foot gap on `29.1°` Rainbow Bridge).
//! - Publishes live non-tautological telemetry every frame into `crate::vfx::BattleTelemetryBus`.

#![allow(dead_code)]

pub mod kinetic_whip;

use bevy::prelude::*;
use jianghu_sim::combat_style::{
    BOSS_ACTOR_LEGEND, CombatBeatKind, CombatStyleState, EvadeDirection, EvadePhase,
    HitReactImpulse, HitReactKind, ParryPhase, StrikePhase, WeaponFamily, combat_style_spec,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::dead_blend::{
    HeroLocoSotaRuntime, SceneGroundSampler, map_sim_foot_surface,
    resolve_hero_loco_facing_and_omega,
};
use crate::{
    FrameSimDelta, SimRes,
    loco_sota::{
        BONE_COUNT, GroundSampler, Hm08JointLocalPose, InertializerC1, LocoBoneId, RigSkeletonSpec,
        WorldSkeletonPose, basis_from_y_and_z_hint, clamp_surface_normal, gait_3rocker::wrap_angle,
        solve_living_leg_ik,
    },
    vfx::BattleTelemetryBus,
};

/// Strict `W16-5` compute-efficiency active combatant radius (`28.0 m`, `#932`).
pub const ACTIVE_COMBATANT_RADIUS_M: f32 = 28.0;
/// Squared radius for allocation-free distance culling.
pub const ACTIVE_COMBATANT_RADIUS_SQ: f32 = ACTIVE_COMBATANT_RADIUS_M * ACTIVE_COMBATANT_RADIUS_M;
/// Fixed zero-heap slot capacity for nearby active NPC/Companion/Boss rigs (`<= 28 m`).
pub const MAX_ACTIVE_COMBATANT_SLOTS: usize = 32;
/// Fixed zero-heap slot capacity for smooth multi-tick visual `CollapseFall` tracking.
pub const MAX_COLLAPSE_TRACK_SLOTS: usize = 64;
/// Minimum multi-tick collapse duration (`24` ticks = `0.40 s` @ 60 Hz, strictly `>= 22` ticks).
pub const MIN_VISUAL_COLLAPSE_TICKS: u16 = 24;
/// Maximum allowed rear/planted foot yaw divergence from facing (`±40°` martial pivot turnout, `W24-3`).
pub const MAX_FOOT_YAW_TWIST_RAD: f32 = 40.0 * PI / 180.0;
/// Post-solve per-bone slew ceiling (`38°/tick`, strictly `< 45°/tick` -> `0` joint pops).
pub const MAX_BATTLE_JOINT_STEP_RAD: f32 = 38.0 * PI / 180.0;
/// Canonical 60 Hz fixed dt fallback for headless / micro-benchmark solves.
pub const BATTLE_MOTION_DT: f32 = 1.0 / 60.0;

#[inline]
fn smoothstep(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[inline]
fn smootherstep(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}

/// Exact telemetry token strings matching `tools/qa/battle_vfx_audit.py`.
#[inline]
#[must_use]
pub const fn weapon_family_token(w: WeaponFamily) -> &'static str {
    match w {
        WeaponFamily::Jian => "jian",
        WeaponFamily::Dadao => "dadao",
        WeaponFamily::Qiang => "qiang",
        WeaponFamily::Tieshan => "tieshan",
        WeaponFamily::Tiegon => "tiegon",
        WeaponFamily::Shuangbi => "shuangbi",
        WeaponFamily::Unarmed => "unarmed",
    }
}

#[inline]
#[must_use]
pub const fn strike_phase_token(p: StrikePhase) -> &'static str {
    match p {
        StrikePhase::None => "none",
        StrikePhase::Anticipation => "Anticipation",
        StrikePhase::ActiveStrike => "ActiveStrike",
        StrikePhase::FollowThrough => "FollowThrough",
        StrikePhase::CancelRecovery => "CancelRecovery",
    }
}

#[inline]
#[must_use]
pub const fn evade_dir_token(d: EvadeDirection, active: bool) -> &'static str {
    if !active {
        return "none";
    }
    match d {
        EvadeDirection::Forward => "Forward",
        EvadeDirection::Right => "Right",
        EvadeDirection::Backward => "Backward",
        EvadeDirection::Left => "Left",
    }
}

#[inline]
#[must_use]
pub const fn evade_phase_token(p: EvadePhase) -> &'static str {
    match p {
        EvadePhase::None => "none",
        EvadePhase::Launch => "Launch",
        EvadePhase::Glide => "Glide",
        EvadePhase::BrakeSettle => "BrakeSettle",
    }
}

#[inline]
#[must_use]
pub const fn parry_phase_token(p: ParryPhase) -> &'static str {
    match p {
        ParryPhase::None => "none",
        ParryPhase::GuardRaise => "GuardRaise",
        ParryPhase::ActiveDeflect => "ActiveDeflect",
        ParryPhase::ParryRecoil => "ParryRecoil",
        ParryPhase::RiposteWindow => "RiposteWindow",
    }
}

#[inline]
#[must_use]
pub const fn hit_react_token(k: HitReactKind) -> &'static str {
    match k {
        HitReactKind::None => "none",
        HitReactKind::Flinch => "Flinch",
        HitReactKind::Stagger => "Stagger",
        HitReactKind::KnockbackArc => "KnockbackArc",
        HitReactKind::CollapseFall => "CollapseFall",
    }
}

/// Returns `true` when `state` is driven by an active universal `BattleMotionGraph` action
/// (4-phase strike, 3-phase directional evade, parry state, hitstop, or hit reaction).
#[inline]
#[must_use]
pub const fn combat_style_is_active(state: &CombatStyleState) -> bool {
    state.strike_phase.is_active()
        || state.evade_phase.is_active()
        || !matches!(state.parry_phase, ParryPhase::None)
        || state.hit_react.is_active()
        || state.hit_react.is_collapse_fall()
}

/// Wave-18 (`W18-P2B`, `#1080 P0-1`): True when Hero's guard/parry state is an unarmed
/// peaceful guard-strafe hold (`ParryPhase::GuardRaise`, or passive guard-entry `ActiveDeflect`
/// / `None` driven solely by `p.guard_ticks > 0` while `hand_item != HeroRightHandItem::Weapon`).
/// Armed weapon combat (`GuardRaise`, `ActiveDeflect`, `ParryRecoil`, `RiposteWindow`, strikes,
/// evades, hit reactions) and real barehanded deflections (`ParryRecoil` / `RiposteWindow`) stay
/// 100% active in `BattleMotionGraph`.
#[inline]
#[must_use]
pub fn hero_unarmed_peaceful_guard_suppressed(sim: &jianghu_sim::SimWorld) -> bool {
    let p = &sim.player;
    let st = &p.combat_style_state;
    if st.strike_phase.is_active()
        || st.evade_phase.is_active()
        || st.hit_react.is_active()
        || st.hit_react.is_collapse_fall()
        || matches!(
            st.parry_phase,
            ParryPhase::ParryRecoil | ParryPhase::RiposteWindow
        )
    {
        return false;
    }
    let speed_mps = (p.vel_x_mm as f32 * 0.001).hypot(p.vel_z_mm as f32 * 0.001);
    let hand_item = super::resolve_hero_right_hand_item(sim, 0.35, speed_mps, false);
    if hand_item == super::HeroRightHandItem::Weapon {
        return false;
    }
    matches!(st.parry_phase, ParryPhase::GuardRaise)
        || (p.guard_ticks > 0
            && matches!(st.parry_phase, ParryPhase::ActiveDeflect | ParryPhase::None))
}

/// Returns `true` when `BattleMotionGraph` should own the protagonist's combat pose cleanly
/// (armed guarding, universal 4-phase strikes, directional 3-phase evades, parries, or hit reactions).
#[inline]
#[must_use]
pub fn hero_battle_motion_active(sim: &jianghu_sim::SimWorld) -> bool {
    let p = &sim.player;
    if p.mounted_horse_idx.is_some()
        || p.active_activity != jianghu_core::ActivityKind::None
        || p.ultimate_iframe_ticks > 0
        || sim.deck.charging
        || p.vel_y_mm.abs() > 240
    {
        return false;
    }
    if hero_unarmed_peaceful_guard_suppressed(sim) {
        return false;
    }
    let st = &p.combat_style_state;
    // Any active `W16-1` universal combat style state (4-phase strikes, 3-phase directional evades,
    // armed parries/ripostes, directional hit-reacts, or collapse-falls) runs through
    // `BattleMotionGraph` in BOTH live play / showcases (`combat_physics_v2_enabled == true`) and
    // non-v2 scenes!
    if combat_style_is_active(st) {
        return true;
    }
    if sim.combat_physics_v2_enabled {
        return false;
    }
    let speed_mps = (p.vel_x_mm as f32 * 0.001).hypot(p.vel_z_mm as f32 * 0.001);
    let hand_item = super::resolve_hero_right_hand_item(sim, 0.35, speed_mps, false);
    (p.action_ticks > 0 && p.action_total > 0) || super::hero_armed_guard_active(sim, hand_item)
}

/// Returns `true` when an active hero combat state can keep `loco_sota` lower-body 3-rocker
/// slope Foot-IK running underneath (`upper_body_only_capable` light strikes & guards/parries),
/// versus needing full-body `BattleMotionGraph` slope Foot-IK (heavy cleaves, lunges, evades, falls).
#[inline]
#[must_use]
pub fn hero_battle_keeps_loco_lower_body(sim: &jianghu_sim::SimWorld) -> bool {
    let st = &sim.player.combat_style_state;
    if st.evade_phase.is_active()
        || st.hit_react.is_collapse_fall()
        || matches!(
            st.hit_react.kind,
            HitReactKind::Stagger | HitReactKind::KnockbackArc
        )
        || matches!(
            st.parry_phase,
            ParryPhase::ActiveDeflect | ParryPhase::ParryRecoil | ParryPhase::RiposteWindow
        )
    {
        return false;
    }
    if st.strike_phase.is_active() {
        return combat_style_spec(st.weapon)
            .strike(st.beat)
            .upper_body_only_capable;
    }
    // Walking `GuardRaise` & light Flinch keep `loco_sota` lower-body zero-skate Foot-IK active!
    true
}

/// Smooth 3-stage biomechanical fall parameters (`CollapseFall`, strictly `>= 22` ticks, zero snap).
#[derive(Clone, Copy, Debug, Default)]
pub struct CollapseFallRootPose {
    /// Progress `0.0..=1.0` across `>= 22` ticks (`0.0` upright, `1.0` settled on ground).
    pub progress_01: f32,
    /// Root pitch rotation around local X (`0.0 -> 1.48 rad`, smooth gravity topple).
    pub pitch_rad: f32,
    /// Subtle shoulder roll (`±0.14 rad`) so falls look organic, never wooden boards.
    pub roll_rad: f32,
    /// Vertical root height offset relative to `ground_y` (`0.0 -> +0.24 m` resting height).
    pub y_offset_m: f32,
    /// Directional horizontal knockback drift `(dx, dz)` along impact vector (`<= 0.45 m`).
    pub knock_xz_m: Vec2,
    /// True once ground settle is complete.
    pub settled: bool,
}

/// Evaluates the 3-stage biomechanical collapse curve from normalized progress `u in [0, 1]`.
#[inline]
#[must_use]
pub fn eval_collapse_fall_root_pose(
    progress_01: f32,
    impact_yaw_rad: f32,
    knock_scale_m: f32,
) -> CollapseFallRootPose {
    let u = progress_01.clamp(0.0, 1.0);
    // Stage 1 (0.00..0.28): impact jolt & knee buckle (`0 -> 0.34 rad`).
    // Stage 2 (0.28..0.82): accelerating gravity topple (`0.34 -> 1.44 rad`).
    // Stage 3 (0.82..1.00): ground impact cushion & settle (`1.44 -> 1.48 rad`).
    let pitch_rad = if u < 0.28 {
        let s = smoothstep(u / 0.28);
        0.34 * s
    } else if u < 0.82 {
        let t = (u - 0.28) / 0.54;
        // Gravity-accelerated fall curve (slow crest, brisk impact).
        let g = t * t * (2.2 - 1.2 * t);
        0.34 + 1.10 * g.clamp(0.0, 1.0)
    } else {
        let s = smoothstep((u - 0.82) / 0.18);
        let bounce = ((1.0 - s) * PI).sin() * 0.035;
        1.44 + 0.04 * s - bounce
    };
    let roll_rad = 0.13 * smoothstep((u - 0.15) / 0.65);
    let y_offset_m = if u < 0.28 {
        -0.14 * smoothstep(u / 0.28)
    } else {
        let s = smoothstep((u - 0.28) / 0.58);
        -0.14 * (1.0 - s) + 0.24 * s
    };
    let drift = knock_scale_m.clamp(0.0, 0.48) * smoothstep((u / 0.72).clamp(0.0, 1.0));
    let knock_xz_m = Vec2::new(impact_yaw_rad.cos() * drift, impact_yaw_rad.sin() * drift);
    CollapseFallRootPose {
        progress_01: u,
        pitch_rad,
        roll_rad,
        y_offset_m,
        knock_xz_m,
        settled: u >= 0.999,
    }
}

/// Complete character-space martial kinematics produced by one zero-alloc `BattleMotionGraph` step.
#[derive(Clone, Copy, Debug)]
pub struct BattleKinematicsFrame {
    pub pelvis_offset_char: Vec3,
    pub pelvis_euler: Vec3, // (pitch_x, yaw_y, roll_z)
    pub spine_euler: Vec3,
    pub chest_euler: Vec3,
    pub neck_euler: Vec3,
    pub head_euler: Vec3,
    /// Dynamic left/right clavicle Euler `(pitch_x, yaw_y, roll_z)` (`W20-2 C5`).
    pub l_clavicle_euler: Vec3,
    pub r_clavicle_euler: Vec3,
    pub r_hand_char: Vec3,
    pub l_hand_char: Vec3,
    pub blade_dir_char: Vec3,
    pub offhand_blade_dir_char: Vec3,
    /// Instantaneous character-space cutting-edge velocity tangent (`W20-2 C1`).
    pub slash_tangent_char: Vec3,
    pub offhand_slash_tangent_char: Vec3,
    pub r_elbow_pole_char: Vec3,
    pub l_elbow_pole_char: Vec3,
    pub l_foot_char: Vec3,
    pub r_foot_char: Vec3,
    pub l_foot_yaw_delta: f32,
    pub r_foot_yaw_delta: f32,
    pub l_foot_lift_m: f32,
    pub r_foot_lift_m: f32,
    pub grip_curl: [f32; 2],
    pub upper_body_only: bool,
    pub static_scissor_lock: bool,
    /// True when the active weapon grip locks `L_Hand` onto the primary weapon's handle/shaft.
    pub is_two_handed_grip: bool,
}

/// The animator splits one counterturn across neck and skull. Both
/// corrections use the same pitch, yaw and roll channels as the chest.
/// Accumulate them before the solver converts each absolute orientation
/// to a bone transform. Recoil has its own absolute targets.
fn forward_gaze(chest: Vec3, neck_offset: Vec3, head_offset: Vec3) -> [Vec3; 3] {
    let neck = chest + neck_offset;
    [chest, neck, neck + head_offset]
}

impl Default for BattleKinematicsFrame {
    fn default() -> Self {
        Self {
            pelvis_offset_char: Vec3::ZERO,
            pelvis_euler: Vec3::ZERO,
            spine_euler: Vec3::ZERO,
            chest_euler: Vec3::ZERO,
            neck_euler: Vec3::ZERO,
            head_euler: Vec3::ZERO,
            l_clavicle_euler: Vec3::new(0.04, 0.0, -0.04),
            r_clavicle_euler: Vec3::new(0.04, 0.0, 0.04),
            r_hand_char: Vec3::new(-0.26, 1.12, 0.34),
            l_hand_char: Vec3::new(0.24, 1.10, 0.28),
            blade_dir_char: Vec3::new(0.10, 0.45, 0.88).normalize(),
            offhand_blade_dir_char: Vec3::new(-0.12, 0.42, 0.90).normalize(),
            slash_tangent_char: Vec3::new(0.85, -0.35, 0.38).normalize(),
            offhand_slash_tangent_char: Vec3::new(-0.85, -0.35, 0.38).normalize(),
            r_elbow_pole_char: Vec3::new(-0.76, -0.58, -0.28).normalize(),
            l_elbow_pole_char: Vec3::new(0.78, -0.56, -0.26).normalize(),
            l_foot_char: Vec3::new(0.14, 0.0, 0.18),
            r_foot_char: Vec3::new(-0.14, 0.0, -0.18),
            l_foot_yaw_delta: 0.14,
            r_foot_yaw_delta: -0.24,
            l_foot_lift_m: 0.0,
            r_foot_lift_m: 0.0,
            grip_curl: [0.42, 0.86],
            upper_body_only: false,
            static_scissor_lock: false,
            is_two_handed_grip: false,
        }
    }
}

/// Evaluates the exact 4-phase kinetic strike kinematics across all 7 Northern Song weapon families
/// (`Anticipation -> ActiveStrike -> FollowThrough -> CancelRecovery`) plus `hitstop` micro-vibration!
///
/// Delegates to Wave-20 (`W20-2`) [`kinetic_whip::eval_w20_strike_kinematics`] for `C¹`-continuous
/// proximal-to-distal hip->thorax->arm->wrist whip, dynamic clavicles, two-handed Dadao/Qiang grip,
/// *Jianjue* counter-torque, and lead-foot stomp stepping!
#[must_use]
pub fn eval_strike_kinematics(state: &CombatStyleState, vib_phase: f32) -> BattleKinematicsFrame {
    kinetic_whip::eval_w20_strike_kinematics(state, vib_phase, None)
}

/// Evaluates directional 4-way (`Forward/Right/Backward/Left`) × 3-phase (`Launch -> Glide ->
/// BrakeSettle`) athletic Qinggong evade kinematics (`static_scissor_lock == false` always!).
#[must_use]
pub fn eval_evade_kinematics(state: &CombatStyleState) -> BattleKinematicsFrame {
    let prog = (f32::from(state.evade_progress_bps) / 10_000.0).clamp(0.0, 1.0);
    let s = smoothstep(prog);

    // Continuous 3-phase *Phantom Blade Zero* (`1:50`) low trailing-blade evade envelope:
    // - `Launch`: deep explosive crouch push-off (`-0.21..-0.28 m` drop, lead foot drives).
    // - `Glide`: near-knee-level crouched skim (`-0.28..-0.30 m` drop, `28°` directional bank,
    //   near-horizontal trailing blade arm behind hip!).
    // - `BrakeSettle`: planted braking stride absorbing momentum smoothly back into ready guard.
    let (crouch_m, lean_gain, stride_phase, foot_lift) = match state.evade_phase {
        EvadePhase::Launch => (0.21 + 0.07 * s, 0.65 + 0.35 * s, 0.20 + 0.38 * s, 0.07 * s),
        EvadePhase::Glide => (
            0.296 - 0.022 * (s * PI).sin(),
            1.0,
            0.58 + 0.42 * s,
            0.135 * (s * PI).sin().max(0.30),
        ),
        EvadePhase::BrakeSettle => (
            0.285 - 0.165 * s,
            1.0 - 0.78 * s,
            0.98 - 0.56 * s,
            0.036 * (1.0 - s),
        ),
        EvadePhase::None => (0.04, 0.0, 0.0, 0.0),
    };

    let (pitch, yaw, roll, shift_lat, shift_fwd, l_foot, r_foot, l_lift, r_lift) =
        match state.evade_dir {
            EvadeDirection::Forward => {
                let p = if state.evade_phase == EvadePhase::BrakeSettle {
                    0.66 * (1.0 - s) + 0.14 * s
                } else {
                    0.68 * lean_gain
                };
                let split = 0.31 * (0.45 + 0.55 * stride_phase);
                (
                    p,
                    -0.28 * lean_gain,
                    -0.09 * lean_gain,
                    0.0,
                    0.15 * lean_gain,
                    Vec3::new(0.16, 0.0, split),
                    Vec3::new(-0.16, 0.0, -split * 0.95),
                    if state.evade_phase == EvadePhase::Glide {
                        foot_lift * 0.42
                    } else {
                        0.0
                    },
                    foot_lift,
                )
            }
            EvadeDirection::Backward => {
                let p = if state.evade_phase == EvadePhase::BrakeSettle {
                    -0.34 * (1.0 - s) + 0.12 * s
                } else {
                    -0.40 * lean_gain
                };
                let split = 0.30 * (0.45 + 0.55 * stride_phase);
                (
                    p,
                    0.24 * lean_gain,
                    0.08 * lean_gain,
                    0.0,
                    -0.14 * lean_gain,
                    Vec3::new(0.16, 0.0, split * 0.92),
                    Vec3::new(-0.16, 0.0, -split),
                    foot_lift,
                    if state.evade_phase == EvadePhase::BrakeSettle {
                        0.0
                    } else {
                        foot_lift * 0.36
                    },
                )
            }
            EvadeDirection::Left => {
                // Sharp leftward slip: low-CoM crouched glide with deep directional bank (`-29°`)!
                let bank = -0.50 * lean_gain;
                let slip_yaw = 0.46 * lean_gain;
                let step = 0.28 * (0.38 + 0.62 * stride_phase);
                (
                    0.42 * lean_gain,
                    slip_yaw,
                    bank,
                    0.13 * lean_gain,
                    0.05 * lean_gain,
                    Vec3::new(0.16 + step, 0.0, 0.12),
                    Vec3::new(-0.12 + step * 0.35, 0.0, -0.14),
                    if state.evade_phase == EvadePhase::BrakeSettle {
                        0.0
                    } else {
                        foot_lift
                    },
                    foot_lift * 0.34,
                )
            }
            EvadeDirection::Right => {
                // Sharp rightward slip: low-CoM crouched glide with deep directional bank (`+29°`)!
                let bank = 0.50 * lean_gain;
                let slip_yaw = -0.46 * lean_gain;
                let step = 0.28 * (0.38 + 0.62 * stride_phase);
                (
                    0.42 * lean_gain,
                    slip_yaw,
                    bank,
                    -0.13 * lean_gain,
                    0.05 * lean_gain,
                    Vec3::new(0.12 - step * 0.35, 0.0, -0.14),
                    Vec3::new(-0.16 - step, 0.0, 0.12),
                    foot_lift * 0.34,
                    if state.evade_phase == EvadePhase::BrakeSettle {
                        0.0
                    } else {
                        foot_lift
                    },
                )
            }
        };

    // Weapon-aware low trailing-blade athletic carry during evade (`1:50` silhouette!).
    let r_sh = Vec3::new(-0.19, 1.35 - crouch_m, 0.02);
    let l_sh = Vec3::new(0.19, 1.35 - crouch_m, 0.02);
    let two_handed = matches!(
        state.weapon,
        WeaponFamily::Dadao | WeaponFamily::Qiang | WeaponFamily::Tiegon
    );
    let (r_hand_char, l_hand_char, blade_dir_char, grip_curl) = match state.weapon {
        WeaponFamily::Dadao | WeaponFamily::Qiang | WeaponFamily::Tiegon => {
            let rh = r_sh + Vec3::new(-0.14, -0.26, 0.24 - 0.18 * lean_gain);
            let bdir = Vec3::new(-0.24, 0.12, 0.963).normalize();
            let sep = if state.weapon == WeaponFamily::Dadao {
                -0.16
            } else {
                0.44
            };
            let lh = (rh + bdir * sep).clamp(
                l_sh + Vec3::new(-0.28, -0.40, 0.08),
                l_sh + Vec3::new(0.28, 0.25, 0.44),
            );
            (rh, lh, bdir, [0.90, 0.94])
        }
        WeaponFamily::Shuangbi => (
            r_sh + Vec3::new(-0.22, -0.28, -0.24 * lean_gain + 0.06),
            l_sh + Vec3::new(0.22, -0.18, 0.28 * lean_gain + 0.10),
            Vec3::new(-0.34, -0.10, -0.935).normalize(),
            [0.90, 0.90],
        ),
        _ => {
            let is_back = state.evade_dir == EvadeDirection::Backward;
            let rh = if is_back {
                r_sh + Vec3::new(-0.16, -0.22, 0.30)
            } else {
                // Near-horizontal trailing blade arm swept low behind the right hip!
                r_sh + Vec3::new(-0.22, -0.30, -0.04 - 0.28 * lean_gain)
            };
            // Asymmetric off-hand counterbalance extended forward-low opposite the trailing blade!
            let lh = l_sh + Vec3::new(0.24, -0.16, 0.32 * lean_gain + 0.10);
            let bdir = if is_back {
                Vec3::new(0.24, 0.34, 0.91).normalize()
            } else {
                Vec3::new(-0.34, -0.10, -0.935).normalize()
            };
            (rh, lh, bdir, [0.28, 0.88])
        }
    };

    // Horizon-locked head/neck stabilization (`98%` counter-rotation across pitch/yaw/roll!).
    let chest_target = Vec3::new(pitch, yaw, roll);
    let [chest_euler, neck_euler, head_euler] =
        forward_gaze(chest_target, -chest_target * 0.44, -chest_target * 0.54);
    BattleKinematicsFrame {
        pelvis_offset_char: Vec3::new(shift_lat, -crouch_m, shift_fwd),
        pelvis_euler: Vec3::new(pitch * 0.46, yaw * 0.48, roll * 0.58),
        spine_euler: Vec3::new(pitch * 0.78, yaw * 0.74, roll * 0.82),
        chest_euler,
        neck_euler,
        head_euler,
        l_clavicle_euler: Vec3::new(
            0.10 * lean_gain,
            yaw * 0.78 + 0.18 * lean_gain,
            -0.10 + roll * 0.34,
        ),
        r_clavicle_euler: Vec3::new(
            -0.08 * lean_gain,
            yaw * 0.78 - 0.22 * lean_gain,
            0.08 + roll * 0.34,
        ),
        r_hand_char,
        l_hand_char,
        blade_dir_char,
        offhand_blade_dir_char: Vec3::new(0.28, 0.22, 0.93).normalize(),
        slash_tangent_char: Vec3::new(0.82, -0.42, 0.38).normalize(),
        offhand_slash_tangent_char: Vec3::new(-0.82, -0.42, 0.38).normalize(),
        r_elbow_pole_char: Vec3::new(-0.78, -0.50, -0.34).normalize(),
        l_elbow_pole_char: Vec3::new(0.78, -0.50, -0.34).normalize(),
        l_foot_char: l_foot,
        r_foot_char: r_foot,
        l_foot_yaw_delta: (0.24_f32).clamp(-MAX_FOOT_YAW_TWIST_RAD, MAX_FOOT_YAW_TWIST_RAD),
        r_foot_yaw_delta: (-0.34_f32).clamp(-MAX_FOOT_YAW_TWIST_RAD, MAX_FOOT_YAW_TWIST_RAD),
        l_foot_lift_m: l_lift,
        r_foot_lift_m: r_lift,
        grip_curl,
        upper_body_only: false,
        static_scissor_lock: false,
        is_two_handed_grip: two_handed,
    }
}

/// Evaluates parry / guard kinematics (`GuardRaise`, `ActiveDeflect`, `ParryRecoil`, `RiposteWindow`).
/// Wave-24 (`3:15`): `ActiveDeflect`, `ParryRecoil`, and `RiposteWindow` drop into full-body
/// lower-leg braced stances (`upper_body_only = false`) absorbing heavy blade shock!
#[must_use]
pub fn eval_parry_kinematics(state: &CombatStyleState, vib_phase: f32) -> BattleKinematicsFrame {
    let (coil_yaw, brace_pitch, lift_y, vib, crouch_m, brace_z, stance_w, upper_only) =
        match state.parry_phase {
            ParryPhase::GuardRaise => (-0.26, 0.12, 0.0, 0.0, 0.12, 0.0, 0.16, true),
            ParryPhase::ActiveDeflect => (-0.44, 0.20, 0.08, 0.0, 0.185, -0.04, 0.20, false),
            ParryPhase::ParryRecoil => {
                let osc = if state.hitstop_ticks > 0 {
                    vib_phase.sin() * 0.055
                } else {
                    0.0
                };
                (0.42 + osc, -0.24, 0.05, osc, 0.235, -0.10, 0.22, false)
            }
            ParryPhase::RiposteWindow => (-0.58, 0.24, -0.03, 0.0, 0.205, 0.04, 0.20, false),
            ParryPhase::None => (0.0, 0.0, 0.0, 0.0, 0.08, 0.0, 0.16, true),
        };

    let r_sh = Vec3::new(-0.19, 1.35 - crouch_m, 0.02 + brace_z * 0.4);
    let l_sh = Vec3::new(0.19, 1.35 - crouch_m, 0.02 + brace_z * 0.4);
    let two_handed = matches!(
        state.weapon,
        WeaponFamily::Dadao | WeaponFamily::Qiang | WeaponFamily::Tiegon
    );
    let r_hand_char = r_sh + Vec3::new(0.06 + vib, -0.04 + lift_y, 0.38);
    let blade_dir_char = Vec3::new(0.42 + vib * 2.0, 0.64, 0.64).normalize();
    let l_hand_char = if two_handed {
        let sep = if state.weapon == WeaponFamily::Dadao {
            -0.16
        } else {
            0.44
        };
        r_hand_char + blade_dir_char * sep
    } else if matches!(state.weapon, WeaponFamily::Shuangbi) {
        l_sh + Vec3::new(-0.04, -0.02 + lift_y, 0.38)
    } else if matches!(
        state.parry_phase,
        ParryPhase::ParryRecoil | ParryPhase::RiposteWindow
    ) {
        // Asymmetric off-hand swept back-low behind hip to anchor recoil torque!
        l_sh + Vec3::new(0.26, -0.22, -0.18)
    } else {
        l_sh + Vec3::new(0.14, -0.08, 0.30)
    };

    let chest_target = Vec3::new(
        brace_pitch,
        coil_yaw,
        if upper_only { -0.06 } else { -0.14 },
    );
    let [chest_euler, neck_euler, head_euler] =
        forward_gaze(chest_target, -chest_target * 0.44, -chest_target * 0.54);
    let split_z = if upper_only { 0.21 } else { 0.29 };
    BattleKinematicsFrame {
        pelvis_offset_char: Vec3::new(0.0, -crouch_m, brace_z),
        pelvis_euler: Vec3::new(brace_pitch * 0.42, coil_yaw * 0.58, -0.08),
        spine_euler: Vec3::new(brace_pitch * 0.72, coil_yaw * 0.80, -0.10),
        chest_euler,
        neck_euler,
        head_euler,
        l_clavicle_euler: Vec3::new(0.08, coil_yaw * 0.82 - 0.14, -0.14),
        r_clavicle_euler: Vec3::new(0.10, coil_yaw * 0.86 + 0.16, 0.16 + lift_y * 0.9),
        r_hand_char,
        l_hand_char,
        blade_dir_char,
        offhand_blade_dir_char: Vec3::new(-0.42, 0.62, 0.66).normalize(),
        slash_tangent_char: Vec3::new(-0.55, 0.30, 0.78).normalize(),
        offhand_slash_tangent_char: Vec3::new(0.55, 0.30, 0.78).normalize(),
        r_elbow_pole_char: Vec3::new(-0.74, -0.56, -0.36).normalize(),
        l_elbow_pole_char: Vec3::new(0.74, -0.56, -0.36).normalize(),
        l_foot_char: Vec3::new(stance_w, 0.0, split_z),
        r_foot_char: Vec3::new(-stance_w - 0.01, 0.0, -split_z),
        l_foot_yaw_delta: (if upper_only { 0.18_f32 } else { 0.28_f32 })
            .clamp(-MAX_FOOT_YAW_TWIST_RAD, MAX_FOOT_YAW_TWIST_RAD),
        r_foot_yaw_delta: (if upper_only { -0.32_f32 } else { -0.52_f32 })
            .clamp(-MAX_FOOT_YAW_TWIST_RAD, MAX_FOOT_YAW_TWIST_RAD),
        l_foot_lift_m: 0.0,
        r_foot_lift_m: 0.0,
        grip_curl: [if two_handed { 0.92 } else { 0.34 }, 0.94],
        upper_body_only: upper_only,
        static_scissor_lock: false,
        is_two_handed_grip: two_handed,
    }
}

/// Evaluates directional multi-tick `HitReactImpulse` kinematics (`Flinch`, `Stagger`, `KnockbackArc`,
/// and multi-tick `CollapseFall`) shared identically by Hero, NPCs, Companions & Bosses!
#[must_use]
pub fn eval_hit_react_kinematics(
    hit: &HitReactImpulse,
    actor_facing_yaw_rad: f32,
) -> BattleKinematicsFrame {
    let u = (f32::from(hit.progress_bps()) / 10_000.0).clamp(0.0, 1.0);
    let sev = (f32::from(hit.severity_bps) / 10_000.0).clamp(0.35, 1.0);
    let impact_yaw = super::sim_yaw_rad(hit.impact_yaw_u16) + FRAC_PI_2;
    let rel_yaw = wrap_angle(impact_yaw - actor_facing_yaw_rad);
    // Direction of hit recoil in character space: hit coming from front pushes chest backward (`-pitch`).
    let push_fwd = rel_yaw.cos();
    let push_lat = rel_yaw.sin();

    // Impact-onset bell envelope (`u=0` immediately jolts at ~45%, peaks cleanly at `u≈0.35`,
    // decays to `0` at `u=1.0`) for non-lethal reactions; monotonic collapse for `CollapseFall`.
    let (recoil_pitch, recoil_roll, recoil_yaw, crouch_m, arm_flail, upper_only) = match hit.kind {
        HitReactKind::Flinch => {
            let env = ((u * 0.85 + 0.15) * PI).sin().powf(0.75) * sev;
            (
                -0.30 * env,
                0.15 * push_lat * env,
                -0.20 * push_lat * env,
                0.03 * env,
                0.18 * env,
                true,
            )
        }
        HitReactKind::Stagger => {
            let env = ((u * 0.85 + 0.15) * PI).sin().powf(0.65) * sev;
            (
                -0.52 * env,
                0.24 * push_lat * env,
                -0.32 * push_lat * env,
                0.08 * env,
                0.38 * env,
                false,
            )
        }
        HitReactKind::KnockbackArc => {
            let env = ((u * 0.85 + 0.15) * PI).sin().powf(0.55) * sev;
            (
                -0.72 * env * push_fwd.signum().max(0.5),
                0.30 * push_lat * env,
                -0.36 * push_lat * env,
                0.11 * env,
                0.52 * env,
                false,
            )
        }
        HitReactKind::CollapseFall => {
            let buckle = smoothstep((u / 0.35).clamp(0.0, 1.0));
            let limp = smoothstep(((u - 0.25) / 0.75).clamp(0.0, 1.0));
            (
                -0.38 * buckle + 0.52 * limp,
                0.24 * push_lat * buckle + 0.14 * limp,
                -0.22 * push_lat * buckle,
                0.12 * buckle,
                0.55 * buckle * (1.0 - 0.55 * limp),
                false,
            )
        }
        HitReactKind::None => (0.0, 0.0, 0.0, 0.0, 0.0, true),
    };

    // Wave-25 Pass-2 (`P2-3`/`P2-7`): Keep defensive hit-react arms tucked protectively forward
    // of the chest/guard instead of flinging hands out horizontally into 90° T-pose airplane arms!
    let r_sh = Vec3::new(-0.19, 1.34 - crouch_m, 0.0);
    let l_sh = Vec3::new(0.19, 1.34 - crouch_m, 0.0);
    let r_hand_char = r_sh
        + Vec3::new(
            -0.10 - 0.06 * arm_flail,
            -0.22 + 0.12 * arm_flail,
            0.25 + 0.05 * arm_flail,
        );
    let l_hand_char = l_sh
        + Vec3::new(
            0.10 + 0.06 * arm_flail,
            -0.20 + 0.12 * arm_flail,
            0.27 + 0.05 * arm_flail,
        );

    // Wave-24/25 directional stumble backstep on `Stagger` & `KnockbackArc`:
    // Rear foot lifts cleanly and plants back within anatomical reach so knees NEVER drop into stone!
    let (l_foot_char, r_foot_char, l_foot_lift_m, r_foot_lift_m, back_shift) = match hit.kind {
        HitReactKind::Stagger | HitReactKind::KnockbackArc => {
            let is_kb = hit.kind == HitReactKind::KnockbackArc;
            let step_u = ((u - 0.08) / 0.64).clamp(0.0, 1.0);
            let lift = (if is_kb { 0.14 } else { 0.105 }) * sev * (step_u * PI).sin();
            let reach = (if is_kb { 0.26 } else { 0.20 }) * sev * smoothstep(step_u);
            let lat_drift = -push_lat * 0.08 * sev * smoothstep(step_u);
            let step_right = push_lat >= 0.0;
            if step_right {
                (
                    Vec3::new(0.16, 0.0, 0.10 - reach * 0.20),
                    Vec3::new(-0.17 + lat_drift, 0.0, -0.18 - reach),
                    0.0,
                    lift,
                    -0.08 * sev * smoothstep(step_u),
                )
            } else {
                (
                    Vec3::new(0.17 + lat_drift, 0.0, 0.08 - reach),
                    Vec3::new(-0.16, 0.0, -0.18 - reach * 0.20),
                    lift,
                    0.0,
                    -0.08 * sev * smoothstep(step_u),
                )
            }
        }
        _ => (
            Vec3::new(0.15, 0.0, 0.10),
            Vec3::new(-0.15, 0.0, -0.14),
            0.0,
            0.0,
            -0.04 * crouch_m,
        ),
    };

    BattleKinematicsFrame {
        pelvis_offset_char: Vec3::new(0.04 * push_lat * crouch_m, -crouch_m, back_shift),
        pelvis_euler: Vec3::new(recoil_pitch * 0.35, recoil_yaw * 0.35, recoil_roll * 0.40),
        spine_euler: Vec3::new(recoil_pitch * 0.75, recoil_yaw * 0.70, recoil_roll * 0.75),
        chest_euler: Vec3::new(recoil_pitch, recoil_yaw, recoil_roll),
        neck_euler: Vec3::new(recoil_pitch * 0.55, recoil_yaw * 0.45, recoil_roll * 0.35),
        head_euler: Vec3::new(recoil_pitch * 0.65, recoil_yaw * 0.50, recoil_roll * 0.40),
        l_clavicle_euler: Vec3::new(0.06, recoil_yaw * 0.72, -0.04 - 0.10 * arm_flail),
        r_clavicle_euler: Vec3::new(0.06, recoil_yaw * 0.72, 0.04 + 0.10 * arm_flail),
        r_hand_char,
        l_hand_char,
        // Angle weapon cleanly forward-upward (`+X` slightly positive so polearm rear butt points
        // outward `-X` past the right hip instead of `+X` straight across the belly — `P2-8`!).
        blade_dir_char: Vec3::new(0.10, 0.62, 0.78).normalize(),
        offhand_blade_dir_char: Vec3::new(-0.10, 0.62, 0.78).normalize(),
        slash_tangent_char: Vec3::new(0.80, -0.30, 0.52).normalize(),
        offhand_slash_tangent_char: Vec3::new(-0.80, -0.30, 0.52).normalize(),
        r_elbow_pole_char: Vec3::new(-0.85, -0.40, -0.34).normalize(),
        l_elbow_pole_char: Vec3::new(0.85, -0.40, -0.34).normalize(),
        l_foot_char,
        r_foot_char,
        l_foot_yaw_delta: 0.18,
        r_foot_yaw_delta: -0.26,
        l_foot_lift_m,
        r_foot_lift_m,
        grip_curl: [0.32, 0.60],
        upper_body_only: upper_only,
        static_scissor_lock: false,
        is_two_handed_grip: false,
    }
}

/// Evaluates the active universal `BattleKinematicsFrame` for any combatant (`Hero`, `NPC`, `Boss`).
#[must_use]
pub fn evaluate_combatant_kinematics(
    state: &CombatStyleState,
    actor_facing_yaw_rad: f32,
    vib_phase: f32,
) -> BattleKinematicsFrame {
    // Priority: lethal/heavy hit react -> directional 3-phase evade -> 4-phase strike -> parry/guard.
    if state.hit_react.is_collapse_fall()
        || matches!(
            state.hit_react.kind,
            HitReactKind::Stagger | HitReactKind::KnockbackArc
        )
    {
        eval_hit_react_kinematics(&state.hit_react, actor_facing_yaw_rad)
    } else if state.evade_phase.is_active() {
        eval_evade_kinematics(state)
    } else if state.strike_phase.is_active() {
        let mut frame = eval_strike_kinematics(state, vib_phase);
        if state.hit_react.is_active() {
            // Subtle additive flinch overlay during hyper-armor / trade strike.
            let flinch = eval_hit_react_kinematics(&state.hit_react, actor_facing_yaw_rad);
            frame.chest_euler += flinch.chest_euler * 0.35;
            frame.head_euler += flinch.head_euler * 0.45;
        }
        frame
    } else if !matches!(state.parry_phase, ParryPhase::None) {
        eval_parry_kinematics(state, vib_phase)
    } else if state.hit_react.is_active() {
        eval_hit_react_kinematics(&state.hit_react, actor_facing_yaw_rad)
    } else {
        BattleKinematicsFrame::default()
    }
}

/// Solves a complete 25-bone `WorldSkeletonPose` from `BattleKinematicsFrame` with zero heap
/// allocations, exact socket-inverted 2-bone arm IK (`W20-2 C1`), dynamic clavicles (`C5`),
/// two-handed `Dadao`/`Qiang`/`Tiegon` shaft lock (`C6`), and live `GroundSampler` 2-bone slope
/// Foot-IK (`< 3 mm` ground gap on `29.1°` Rainbow Bridge, rear-foot yaw clamped within `±28°`)!
///
/// Returns `(foot_ground_gap_mm, world_blade_dir)`.
pub fn solve_battle_world_pose(
    out_pose: &mut WorldSkeletonPose,
    base_lower_pose: Option<&WorldSkeletonPose>,
    frame: &BattleKinematicsFrame,
    spec: &RigSkeletonSpec,
    root_pos: Vec3,
    facing_yaw: f32,
    ground: &dyn GroundSampler,
) -> (f32, Vec3) {
    let sock_cfg = kinetic_whip::WeaponSocketConfig::default();
    solve_battle_world_pose_w20(
        out_pose,
        base_lower_pose,
        frame,
        spec,
        root_pos,
        facing_yaw,
        ground,
        WeaponFamily::Jian,
        &sock_cfg,
        None,
        false,
    )
}

/// Full Wave-20 (`W20-2`) 25-bone battle pose solver with weapon-specific `grip::socket`
/// inversion, cutting-edge tangent alignment, world-space foot pinning, and two-handed shaft lock.
#[allow(clippy::too_many_arguments)]
pub fn solve_battle_world_pose_w20(
    out_pose: &mut WorldSkeletonPose,
    base_lower_pose: Option<&WorldSkeletonPose>,
    frame: &BattleKinematicsFrame,
    spec: &RigSkeletonSpec,
    root_pos: Vec3,
    facing_yaw: f32,
    ground: &dyn GroundSampler,
    weapon: WeaponFamily,
    sock_cfg: &kinetic_whip::WeaponSocketConfig,
    foot_pins: Option<&mut kinetic_whip::CombatFootPinState>,
    is_evade: bool,
) -> (f32, Vec3) {
    let root_rot = Quat::from_rotation_y(facing_yaw);
    let g_root = ground.sample_ground(root_pos.x, root_pos.z, root_pos.y);
    let grounded_root = Vec3::new(root_pos.x, g_root.height_y, root_pos.z);

    let keep_lower = frame.upper_body_only && base_lower_pose.is_some();
    if let Some(base) = base_lower_pose.filter(|_| keep_lower) {
        *out_pose = base.clone();
        // Preserve running legs while still committing additive hip twist into running slashes!
        kinetic_whip::apply_additive_running_pelvis_twist(out_pose, base, frame.pelvis_euler.y);
    } else {
        out_pose.root_pos = grounded_root;
        out_pose.root_rot = root_rot;
    }

    let hips_rest_rot = spec
        .bone(LocoBoneId::Hips)
        .map(|b| b.rest_char_rot)
        .unwrap_or(Quat::IDENTITY);
    let pelvis_delta = Quat::from_euler(
        EulerRot::YXZ,
        frame.pelvis_euler.y,
        frame.pelvis_euler.x,
        frame.pelvis_euler.z,
    );

    let min_pelvis_local_y = if is_evade {
        0.46
    } else {
        (spec.hips_rest_y() * 0.74).max(0.66)
    };
    if !keep_lower {
        let base_hips_y = spec.hips_rest_y();
        let hips_local = Vec3::new(
            frame.pelvis_offset_char.x,
            (base_hips_y + frame.pelvis_offset_char.y).max(min_pelvis_local_y),
            frame.pelvis_offset_char.z,
        );
        out_pose.hips_world_pos = grounded_root + root_rot * hips_local;
        out_pose.bone_world_pos[LocoBoneId::Hips.idx()] = out_pose.hips_world_pos;
        out_pose.bone_world_rot[LocoBoneId::Hips.idx()] =
            (root_rot * pelvis_delta * hips_rest_rot).normalize();
    }

    // Upper-body kinematic chain: Spine -> Chest -> Neck -> Head -> Dynamic Clavicles (`C5`).
    let spine_delta = Quat::from_euler(
        EulerRot::YXZ,
        frame.spine_euler.y,
        frame.spine_euler.x,
        frame.spine_euler.z,
    );
    let chest_delta = Quat::from_euler(
        EulerRot::YXZ,
        frame.chest_euler.y,
        frame.chest_euler.x,
        frame.chest_euler.z,
    );
    let neck_delta = Quat::from_euler(
        EulerRot::YXZ,
        frame.neck_euler.y,
        frame.neck_euler.x,
        frame.neck_euler.z,
    );
    let head_delta = Quat::from_euler(
        EulerRot::YXZ,
        frame.head_euler.y,
        frame.head_euler.x,
        frame.head_euler.z,
    );

    write_battle_chain_bone(out_pose, spec, LocoBoneId::Spine, root_rot, spine_delta);
    write_battle_chain_bone(out_pose, spec, LocoBoneId::Chest, root_rot, chest_delta);
    write_battle_chain_bone(out_pose, spec, LocoBoneId::Neck, root_rot, neck_delta);
    write_battle_chain_bone(out_pose, spec, LocoBoneId::Head, root_rot, head_delta);

    let l_sh_delta = Quat::from_euler(
        EulerRot::YXZ,
        frame.l_clavicle_euler.y,
        frame.l_clavicle_euler.x,
        frame.l_clavicle_euler.z,
    );
    let r_sh_delta = Quat::from_euler(
        EulerRot::YXZ,
        frame.r_clavicle_euler.y,
        frame.r_clavicle_euler.x,
        frame.r_clavicle_euler.z,
    );
    write_battle_chain_bone(out_pose, spec, LocoBoneId::LShoulder, root_rot, l_sh_delta);
    write_battle_chain_bone(out_pose, spec, LocoBoneId::RShoulder, root_rot, r_sh_delta);

    // Analytical 2-bone arm IK with exact `grip::socket` inversion, cutting-edge velocity tangent,
    // `32%/62%` forearm pronation sharing, and millimeter-exact two-handed Dadao/Qiang lock!
    let l_sh_off = spec.bone_offset(
        LocoBoneId::LShoulder,
        LocoBoneId::LUpperArm,
        Vec3::new(0.14, -0.02, 0.0),
    );
    let r_sh_off = spec.bone_offset(
        LocoBoneId::RShoulder,
        LocoBoneId::RUpperArm,
        Vec3::new(-0.14, -0.02, 0.0),
    );
    let l_shoulder_w =
        out_pose.bone_world_pos[LocoBoneId::LShoulder.idx()] + (root_rot * l_sh_delta) * l_sh_off;
    let r_shoulder_w =
        out_pose.bone_world_pos[LocoBoneId::RShoulder.idx()] + (root_rot * r_sh_delta) * r_sh_off;

    let hips_base_y = out_pose.hips_world_pos.y - spec.hips_rest_y();
    let origin_w = Vec3::new(grounded_root.x, hips_base_y, grounded_root.z);
    let r_hand_w = origin_w + root_rot * frame.r_hand_char;
    let l_hand_w = origin_w + root_rot * frame.l_hand_char;
    let world_blade_dir = (root_rot * frame.blade_dir_char).normalize_or(root_rot * Vec3::Z);
    // Wave-25 (`W25-2`/`P2-8`): Enforce weapon-tip & polearm-butt floor clearance (`>= ground_y + 0.08 m`)
    // and torso/thigh/shoulder capsule deflection across all 7 weapon families BEFORE arm IK.
    // Armored polearm bosses (`spec.stature_scale > 1.02` or wide polearm stance) enforce `0.30 m`
    // torso clearance while slender Hero thrusts stay 100% un-deflected at `0.20 m`!
    let body_radius_m = if matches!(weapon, WeaponFamily::Qiang | WeaponFamily::Tiegon)
        && spec.stature_scale > 1.02
    {
        kinetic_whip::POLEARM_BODY_CAPSULE_RADIUS_M
    } else {
        kinetic_whip::WEAPON_BODY_CAPSULE_RADIUS_M
    };
    let (r_hand_w, world_blade_dir) =
        kinetic_whip::clamp_blade_ground_and_body_clearance_with_radius(
            weapon,
            r_hand_w,
            world_blade_dir,
            out_pose.hips_world_pos,
            out_pose.bone_world_pos[LocoBoneId::Head.idx()],
            grounded_root.y,
            body_radius_m,
        );
    let world_slash_tan = (root_rot * frame.slash_tangent_char).normalize_or(root_rot * Vec3::X);
    let world_offhand_dir =
        (root_rot * frame.offhand_blade_dir_char).normalize_or(root_rot * Vec3::Z);
    let world_offhand_tan =
        (root_rot * frame.offhand_slash_tangent_char).normalize_or(root_rot * Vec3::NEG_X);

    let solved_blade_dir = kinetic_whip::solve_w20_martial_arms(
        out_pose,
        spec,
        weapon,
        sock_cfg,
        r_shoulder_w,
        l_shoulder_w,
        r_hand_w,
        l_hand_w,
        world_blade_dir,
        world_slash_tan,
        world_offhand_dir,
        world_offhand_tan,
        (root_rot * frame.r_elbow_pole_char).normalize_or(Vec3::NEG_X),
        (root_rot * frame.l_elbow_pole_char).normalize_or(Vec3::X),
        frame.grip_curl,
        frame.is_two_handed_grip,
    );

    // Lower body: if upper_body_only (high-speed running slash), legs stay owned by `loco_sota`!
    // Otherwise solve world-pinned 2-bone slope Foot-IK with `±0.45 m` pelvis drop (`< 3 mm` gap).
    let mut foot_gap_mm = 0.0_f32;
    if !keep_lower {
        let leg_total = spec.thigh_len + spec.shin_len;
        let max_leg_reach = leg_total * 0.996;
        let ankle_h = spec.ankle_height;
        let char_left = root_rot * Vec3::X;
        let l_thigh_local = spec.bone_offset(
            LocoBoneId::Hips,
            LocoBoneId::LThigh,
            Vec3::new(spec.stance_half_width, 0.0, -0.01),
        );
        let r_thigh_local = spec.bone_offset(
            LocoBoneId::Hips,
            LocoBoneId::RThigh,
            Vec3::new(-spec.stance_half_width, 0.0, -0.01),
        );

        let resolved_xz = if let Some(pins) = foot_pins {
            pins.resolve_foot_xz(
                grounded_root,
                root_rot,
                [frame.l_foot_char, frame.r_foot_char],
                [frame.l_foot_lift_m, frame.r_foot_lift_m],
                is_evade,
            )
        } else {
            [frame.l_foot_char, frame.r_foot_char].map(|fc| {
                let f_w = grounded_root + root_rot * Vec3::new(fc.x, 0.0, fc.z);
                Vec2::new(f_w.x, f_w.z)
            })
        };

        let foot_specs = [
            (
                0usize,
                LocoBoneId::LThigh,
                LocoBoneId::LShin,
                LocoBoneId::LFoot,
                LocoBoneId::LToe,
                l_thigh_local,
                resolved_xz[0],
                frame.l_foot_yaw_delta,
                frame.l_foot_lift_m,
                0.06_f32,
            ),
            (
                1usize,
                LocoBoneId::RThigh,
                LocoBoneId::RShin,
                LocoBoneId::RFoot,
                LocoBoneId::RToe,
                r_thigh_local,
                resolved_xz[1],
                frame.r_foot_yaw_delta,
                frame.r_foot_lift_m,
                -0.06_f32,
            ),
        ];

        let mut target_ankles = [Vec3::ZERO; 2];
        let mut anchors = [Vec3::ZERO; 2];
        let mut normals = [Vec3::Y; 2];
        let mut allowed_hips_y = out_pose.hips_world_pos.y;

        for (side, _, _, _, _, thigh_off, f_xz, _, lift_m, _) in foot_specs {
            let gs = ground.sample_ground(f_xz.x, f_xz.y, grounded_root.y);
            let gn = clamp_surface_normal(gs.normal);
            let anchor = Vec3::new(f_xz.x, gs.height_y, f_xz.y);
            let ankle = anchor + gn * ankle_h + Vec3::Y * lift_m;
            target_ankles[side] = ankle;
            anchors[side] = anchor;
            normals[side] = gn;

            if lift_m <= 0.005 {
                let hip_off_w = (root_rot * pelvis_delta) * thigh_off;
                let hip_xz = Vec2::new(
                    out_pose.hips_world_pos.x + hip_off_w.x,
                    out_pose.hips_world_pos.z + hip_off_w.z,
                );
                let h_dist = Vec2::new(ankle.x - hip_xz.x, ankle.z - hip_xz.y)
                    .length()
                    .min(max_leg_reach * 0.985);
                let max_dy = (max_leg_reach * max_leg_reach - h_dist * h_dist)
                    .max(0.0)
                    .sqrt();
                allowed_hips_y = allowed_hips_y.min(ankle.y + max_dy - hip_off_w.y - 0.008);
            }
        }

        // Smooth `±0.56 m` slope pelvis drop so deep lunges on `29.1°` bridges & flat wide combat
        // stances NEVER lift off (`foot_ground_gap_mm < 3.0 mm`, `P3-5`), while `min_anchor_y + 0.48`
        // (paired with `min_pelvis_local_y = 0.66` above) still keeps reacting NPCs cleanly above
        // flat cobblestones (`P2-3`)!
        let min_anchor_y = anchors[0].y.min(anchors[1].y);
        let floor_clamped_hips_y = if is_evade {
            allowed_hips_y
        } else {
            allowed_hips_y.max(min_anchor_y + 0.48)
        };
        let slope_drop = (out_pose.hips_world_pos.y - floor_clamped_hips_y).clamp(0.0, 0.56);
        if slope_drop > 0.0001 {
            let shift = Vec3::new(0.0, -slope_drop, 0.0);
            out_pose.hips_world_pos += shift;
            for bid in LocoBoneId::ALL {
                if !bid.is_leg_bone() {
                    out_pose.bone_world_pos[bid.idx()] += shift;
                }
            }
        }

        let mut gap_sum = 0.0_f32;
        let mut gap_cnt = 0.0_f32;
        for (side, thigh_id, shin_id, foot_id, toe_id, thigh_off, _, yaw_delta, lift_m, knee_out) in
            foot_specs
        {
            let hip_socket = out_pose.hips_world_pos + (root_rot * pelvis_delta) * thigh_off;
            let clamped_yaw =
                facing_yaw + yaw_delta.clamp(-MAX_FOOT_YAW_TWIST_RAD, MAX_FOOT_YAW_TWIST_RAD);
            let foot_dir = (Quat::from_rotation_y(clamped_yaw) * Vec3::Z).normalize();
            let knee_pole = (foot_dir * 0.94 + char_left * knee_out).normalize();

            let (knee_pos, ankle_pos) = solve_living_leg_ik(
                hip_socket,
                target_ankles[side],
                spec.thigh_len,
                spec.shin_len,
                knee_pole,
            );
            let thigh_dir = (knee_pos - hip_socket).normalize_or(Vec3::NEG_Y);
            let shin_dir = (ankle_pos - knee_pos).normalize_or(Vec3::NEG_Y);
            let leg_dir = (ankle_pos - hip_socket).normalize_or(Vec3::NEG_Y);
            let x_leg = leg_dir.cross(knee_pole).normalize_or(-char_left);
            let thigh_z = x_leg.cross(thigh_dir).normalize_or(knee_pole);
            let shin_z = x_leg.cross(shin_dir).normalize_or(knee_pole);

            let thigh_bind = spec
                .bone(thigh_id)
                .map(|b| b.bind_to_frame)
                .unwrap_or(Quat::IDENTITY);
            let shin_bind = spec
                .bone(shin_id)
                .map(|b| b.bind_to_frame)
                .unwrap_or(Quat::IDENTITY);

            out_pose.bone_world_pos[thigh_id.idx()] = hip_socket;
            out_pose.bone_world_rot[thigh_id.idx()] =
                (basis_from_y_and_z_hint(thigh_dir, thigh_z) * thigh_bind).normalize();
            out_pose.bone_world_pos[shin_id.idx()] = knee_pos;
            out_pose.bone_world_rot[shin_id.idx()] =
                (basis_from_y_and_z_hint(shin_dir, shin_z) * shin_bind).normalize();

            let gn = normals[side];
            let slope_tilt = Quat::from_rotation_arc(Vec3::Y, gn);
            let foot_rest_char = spec
                .bone(foot_id)
                .map(|b| b.rest_char_rot)
                .unwrap_or(Quat::IDENTITY);
            let foot_frame = slope_tilt * Quat::from_rotation_y(clamped_yaw);
            out_pose.bone_world_pos[foot_id.idx()] = ankle_pos;
            out_pose.bone_world_rot[foot_id.idx()] = (foot_frame * foot_rest_char).normalize();

            let toe_off = spec.bone_offset(foot_id, toe_id, Vec3::new(0.0, -0.054, 0.140));
            let toe_rest_local = spec
                .bone(toe_id)
                .map(|b| b.rest_local_rot)
                .unwrap_or(Quat::IDENTITY);
            out_pose.bone_world_pos[toe_id.idx()] = ankle_pos + foot_frame * toe_off;
            out_pose.bone_world_rot[toe_id.idx()] =
                (foot_frame * foot_rest_char * toe_rest_local).normalize();

            if lift_m <= 0.005 {
                let solved_sole = ankle_pos - gn * ankle_h;
                let signed_gap = (solved_sole - anchors[side]).dot(gn);
                gap_sum += signed_gap.abs() * 1_000.0;
                gap_cnt += 1.0;
            }
        }
        if gap_cnt > 0.0 {
            foot_gap_mm = gap_sum / gap_cnt;
        }
    }

    (foot_gap_mm, solved_blade_dir)
}

fn write_battle_chain_bone(
    pose: &mut WorldSkeletonPose,
    spec: &RigSkeletonSpec,
    bone_id: LocoBoneId,
    root_rot: Quat,
    char_delta: Quat,
) {
    let Some(parent_id) = bone_id.parent() else {
        return;
    };
    let p_pos = pose.bone_world_pos[parent_id.idx()];
    let p_rot = pose.bone_world_rot[parent_id.idx()];
    let p_rest = spec.bone(parent_id).unwrap_or_default();
    let rest = spec.bone(bone_id).unwrap_or_default();
    let local_from_parent =
        p_rest.rest_char_rot.inverse() * (rest.rest_char_pos - p_rest.rest_char_pos);
    pose.bone_world_pos[bone_id.idx()] = p_pos + p_rot * local_from_parent;
    pose.bone_world_rot[bone_id.idx()] = (root_rot * char_delta * rest.rest_char_rot).normalize();
}

/// Optional Wave-24/25 boss posture overlay passed to [`CombatantBattleSolver::step_boss`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum BossMotionMode {
    #[default]
    Standard,
    /// Engaged between beats: low crouched contrapposto predator stalking & circling (`0:27`).
    ContrappostoStalk,
    /// `BossMoveFootworkKind::OverheadLeap` (`ApproachFeint` / `WindupPose`): airborne high-knee
    /// pounce tuck contrasting against low crouched stalking (`2:38`).
    AirbornePounceTuck { progress_01: f32, is_windup: bool },
    /// Wave-25 (`W25-2`): Calm upright Song grandmaster contrapposto breathing (`~14°` relaxed
    /// arms, zero stiff 50° glTF bind A-pose!) during `BOSS_PORTRAIT_POSE_CD_THRESHOLD` portraits.
    PortraitContrapposto,
}

/// Resolves the Wave-24 boss posture overlay directly from a boss's live `BossPhaseDomainState`.
#[must_use]
pub fn resolve_boss_motion_mode(
    engaged: bool,
    hp: i32,
    hit_flash: u8,
    stagger_ticks: u16,
    deathblow_ticks: u16,
    windup_ticks: u16,
    domain: &jianghu_sim::wuxia_boss_gauntlet::BossPhaseDomainState,
) -> BossMotionMode {
    use jianghu_sim::wuxia_boss_gauntlet::{BossChoreoBeat, BossMoveFootworkKind};
    if hp <= 0 || deathblow_ticks > 0 || stagger_ticks > 0 {
        return BossMotionMode::Standard;
    }
    let choreo = &domain.choreo;
    let footwork = choreo.active_move.spec().footwork;
    let prog = (f32::from(choreo.beat_progress_bps()) / 10_000.0).clamp(0.0, 1.0);
    match choreo.beat {
        BossChoreoBeat::ApproachFeint if footwork == BossMoveFootworkKind::OverheadLeap => {
            BossMotionMode::AirbornePounceTuck {
                progress_01: prog,
                is_windup: false,
            }
        }
        BossChoreoBeat::WindupPose if footwork == BossMoveFootworkKind::OverheadLeap => {
            BossMotionMode::AirbornePounceTuck {
                progress_01: prog,
                is_windup: true,
            }
        }
        BossChoreoBeat::Idle if engaged && hit_flash == 0 && windup_ticks == 0 => {
            BossMotionMode::ContrappostoStalk
        }
        _ => BossMotionMode::Standard,
    }
}

/// Zero-allocation persistent per-combatant `BattleMotionGraph` solver state (reused across Hero,
/// nearby NPCs, Companions & Wuxia Legend Bosses within `<= 28 m`).
#[derive(Clone, Debug)]
pub struct CombatantBattleSolver {
    pub spec: RigSkeletonSpec,
    pub inertializer: InertializerC1,
    pub last_pose: WorldSkeletonPose,
    pub prev_mode_key: u32,
    pub prev_blade_dir: Vec3,
    pub has_prev_blade: bool,
    last_metrics: BattleStepMetrics,
    pub vib_phase: f32,
    pub active_last_frame: bool,
    /// World-space combat foot pinning tracker (`W20-2 C3`, zero ski-sliding!).
    pub foot_pins: kinetic_whip::CombatFootPinState,
    /// Optional live main-hand `HeroWeaponVisual` local transform override (exact forged or legacy socket).
    pub live_main_socket: Option<Transform>,
    prev_root_pos: Option<Vec3>,
    strike_origin_root_pos: Vec3,
    hitstop_frozen_t_sec: Option<f32>,
    breath_time_s: f32,
    prev_strike_active: bool,
    armed_run_turn_lag_rad: f32,
}

impl Default for CombatantBattleSolver {
    fn default() -> Self {
        Self::new(RigSkeletonSpec::canonical_hm08(1.0))
    }
}

impl CombatantBattleSolver {
    #[must_use]
    pub fn new(spec: RigSkeletonSpec) -> Self {
        Self {
            spec,
            inertializer: InertializerC1::new(kinetic_whip::COMBAT_MACRO_INERTIAL_TAU_S, true),
            last_pose: WorldSkeletonPose::default(),
            prev_mode_key: 0,
            prev_blade_dir: Vec3::Z,
            has_prev_blade: false,
            last_metrics: BattleStepMetrics::default(),
            vib_phase: 0.0,
            active_last_frame: false,
            foot_pins: kinetic_whip::CombatFootPinState::default(),
            live_main_socket: None,
            prev_root_pos: None,
            strike_origin_root_pos: Vec3::ZERO,
            hitstop_frozen_t_sec: None,
            breath_time_s: 0.0,
            prev_strike_active: false,
            armed_run_turn_lag_rad: 0.0,
        }
    }

    #[inline]
    fn pack_mode_key(state: &CombatStyleState, ready_guard: bool) -> u32 {
        kinetic_whip::pack_macro_transition_key(state, ready_guard)
    }

    /// Executes ONE zero-allocation `BattleMotionGraph` frame (`< 15 us/fr` per active combatant):
    /// 1. Evaluates analytic `C¹` 4-phase kinetic whip / 3-phase evade / parry / hit-react kinematics.
    /// 2. Solves 25-bone skeleton with exact `grip::socket` cutting-edge inversion, two-handed
    ///    `Dadao`/`Qiang`/`Tiegon` shaft lock, and world-space foot-pinning slope Foot-IK.
    /// 3. Triggers `InertializerC1` ONLY on discontinuous macro state transitions (`0` triggers
    ///    across `Anticipation -> ActiveStrike -> FollowThrough -> CancelRecovery`!).
    /// 4. Measures honest non-tautological socket-transformed blade angular velocity (`dps`),
    ///    pelvis/thorax commitment, lunge excursion, elbow flexion, and foot ground gap (`mm`).
    pub fn step(
        &mut self,
        state: &CombatStyleState,
        root_pos: Vec3,
        facing_yaw: f32,
        dt_s: f32,
        base_lower_pose: Option<&WorldSkeletonPose>,
        ground: &dyn GroundSampler,
    ) -> (&WorldSkeletonPose, BattleStepMetrics) {
        self.step_internal(
            state,
            root_pos,
            facing_yaw,
            dt_s,
            base_lower_pose,
            ground,
            false,
            None,
            BossMotionMode::Standard,
            false,
        )
    }

    /// Steps the solver with an explicit simulation ground speed (`m/s`) so standing/slow `Light1`/`Light2`
    /// commits full-body step-in footwork while high-speed sprinting slashes keep running legs.
    #[allow(clippy::too_many_arguments)]
    pub fn step_with_speed(
        &mut self,
        state: &CombatStyleState,
        root_pos: Vec3,
        facing_yaw: f32,
        dt_s: f32,
        sim_speed_mps: f32,
        base_lower_pose: Option<&WorldSkeletonPose>,
        ground: &dyn GroundSampler,
    ) -> (&WorldSkeletonPose, BattleStepMetrics) {
        self.step_internal(
            state,
            root_pos,
            facing_yaw,
            dt_s,
            base_lower_pose,
            ground,
            false,
            Some(sim_speed_mps),
            BossMotionMode::Standard,
            false,
        )
    }

    /// Steps the solver in grounded, weapon-specific **Martial Ready-Guard Stance** during combat
    /// idle pauses (`#1201` Visual Gap #1 & `#1207` Item 2).
    ///
    /// Pass `allow_pin_release = true` during post-evade momentum coast (`speed > 0.12 m/s` with
    /// zero player movement input) so feet settle smoothly without dragging before pinning!
    pub fn step_ready_guard(
        &mut self,
        weapon: WeaponFamily,
        root_pos: Vec3,
        facing_yaw: f32,
        dt_s: f32,
        base_lower_pose: Option<&WorldSkeletonPose>,
        ground: &dyn GroundSampler,
    ) -> (&WorldSkeletonPose, BattleStepMetrics) {
        self.step_ready_guard_with_settle(
            weapon,
            root_pos,
            facing_yaw,
            dt_s,
            base_lower_pose,
            ground,
            false,
        )
    }

    /// Wave-25 Pass-2 (`P2-3`): Ready-guard step with optional close-quarters NPC blade elevation
    /// so Hero's drawn sword never pokes or stabs an adjacent bystander's skull or chest!
    #[allow(clippy::too_many_arguments)]
    pub fn step_ready_guard_with_safety(
        &mut self,
        weapon: WeaponFamily,
        root_pos: Vec3,
        facing_yaw: f32,
        dt_s: f32,
        base_lower_pose: Option<&WorldSkeletonPose>,
        ground: &dyn GroundSampler,
        release_foot_pins: bool,
        close_npc_ahead: bool,
    ) -> (&WorldSkeletonPose, BattleStepMetrics) {
        let ready_state = CombatStyleState::new(weapon);
        if release_foot_pins {
            self.foot_pins.reset();
        }
        self.step_internal(
            &ready_state,
            root_pos,
            facing_yaw,
            dt_s,
            base_lower_pose,
            ground,
            true,
            None,
            BossMotionMode::Standard,
            close_npc_ahead,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn step_ready_guard_with_settle(
        &mut self,
        weapon: WeaponFamily,
        root_pos: Vec3,
        facing_yaw: f32,
        dt_s: f32,
        base_lower_pose: Option<&WorldSkeletonPose>,
        ground: &dyn GroundSampler,
        release_foot_pins: bool,
    ) -> (&WorldSkeletonPose, BattleStepMetrics) {
        self.step_ready_guard_with_safety(
            weapon,
            root_pos,
            facing_yaw,
            dt_s,
            base_lower_pose,
            ground,
            release_foot_pins,
            false,
        )
    }

    /// Steps a boss combatant with full-body Wave-24 ROM (crouched contrapposto stalking between
    /// beats, airborne high-knee pounce tuck on `OverheadLeap`, and deep kinetic strikes!).
    #[allow(clippy::too_many_arguments)]
    pub fn step_boss(
        &mut self,
        state: &CombatStyleState,
        mode: BossMotionMode,
        root_pos: Vec3,
        facing_yaw: f32,
        dt_s: f32,
        ground: &dyn GroundSampler,
    ) -> (&WorldSkeletonPose, BattleStepMetrics) {
        self.step_internal(
            state, root_pos, facing_yaw, dt_s, None, ground, false, None, mode, false,
        )
    }

    /// Steps ONLY the Hero's weapon-drawn running arms on top of `loco_sota`'s live athletic
    /// running pose (`W21-3`), keeping `loco_sota`'s spring-mass legs, hips, spine wave, and
    /// `-0.916` thorax counter-twist 100% intact while driving socket-inverted cadence-coupled
    /// weapon carriage (`Jian`/`Dadao`/`Qiang`/`Tiegon`/`Shuangbi`/`Tieshan`) with `0` pops!
    #[allow(clippy::too_many_arguments)]
    pub fn step_armed_run_carriage(
        &mut self,
        weapon: WeaponFamily,
        speed_mps: f32,
        gait_phase: f32,
        dt_s: f32,
        base_loco_pose: &WorldSkeletonPose,
    ) -> (&WorldSkeletonPose, BattleStepMetrics) {
        self.step_armed_run_carriage_with_turn(
            weapon,
            speed_mps,
            gait_phase,
            0.0,
            dt_s,
            base_loco_pose,
        )
    }

    /// Wave-25 (`#1507`): Steps Hero's armed-run carriage with critically-damped turn-inertia lag
    /// (`yaw_omega_rad_s`) so curved runs & `Pivot180` turns flow fluidly with `loco_sota`!
    #[allow(clippy::too_many_arguments)]
    pub fn step_armed_run_carriage_with_turn(
        &mut self,
        weapon: WeaponFamily,
        speed_mps: f32,
        gait_phase: f32,
        yaw_omega_rad_s: f32,
        dt_s: f32,
        base_loco_pose: &WorldSkeletonPose,
    ) -> (&WorldSkeletonPose, BattleStepMetrics) {
        if dt_s == 0. && self.active_last_frame {
            return (&self.last_pose, self.last_metrics);
        }
        let dt = dt_s.clamp(1.0 / 240.0, 1.0 / 15.0);
        self.breath_time_s = (self.breath_time_s + dt) % 600.0;
        self.vib_phase = 0.0;
        self.hitstop_frozen_t_sec = None;
        self.prev_strike_active = false;
        self.prev_root_pos = Some(base_loco_pose.root_pos);
        self.foot_pins.reset();

        // Smooth critically-damped rotational blade drag lag (`tau = 0.14 s`) on turns/pivots.
        let target_lag = (-yaw_omega_rad_s * 0.11).clamp(-0.42, 0.42);
        let lag_alpha = 1.0 - (-dt / 0.14).exp();
        self.armed_run_turn_lag_rad += (target_lag - self.armed_run_turn_lag_rad) * lag_alpha;

        let raw_carriage = kinetic_whip::eval_armed_run_carriage(weapon, speed_mps, gait_phase);
        let carriage = kinetic_whip::modulate_armed_run_for_turn_fluidity(
            raw_carriage,
            weapon,
            self.armed_run_turn_lag_rad,
        );
        let sock_cfg = kinetic_whip::resolve_weapon_socket_config(weapon, self.live_main_socket);
        let mut solved = WorldSkeletonPose::default();
        let world_blade_dir = kinetic_whip::solve_armed_run_arms_on_loco_pose(
            &mut solved,
            base_loco_pose,
            &self.spec,
            weapon,
            &sock_cfg,
            &carriage,
        );

        let mode_key = kinetic_whip::pack_armed_run_transition_key(weapon);
        let mode_changed = mode_key != self.prev_mode_key;
        self.prev_mode_key = mode_key;

        if !self.inertializer.initialized || !self.active_last_frame {
            self.inertializer.reset(base_loco_pose);
            self.inertializer.trigger_transition(&solved, dt);
        } else if mode_changed {
            self.inertializer.trigger_transition(&solved, dt);
        }

        let _ = self.inertializer.apply(&mut solved, dt);
        // Preserve `loco_sota`'s athletic running torso, head, hips & legs verbatim — ONLY arms
        // & hands belong to armed-run weapon carriage!
        for bid in LocoBoneId::ALL {
            if !is_arm_or_hand_bone(bid) {
                let i = bid.idx();
                solved.bone_world_pos[i] = base_loco_pose.bone_world_pos[i];
                solved.bone_world_rot[i] = base_loco_pose.bone_world_rot[i];
            }
        }
        solved.hips_world_pos = base_loco_pose.hips_world_pos;

        let (max_pop_deg, _) = self
            .inertializer
            .clamp_post_ik_pose(&mut solved, &self.spec);

        let emitted_blade_dir = kinetic_whip::measure_emitted_blade_dir_from_hand(
            &solved,
            weapon,
            &sock_cfg,
            world_blade_dir,
        );
        let blade_ang_vel_dps = if self.has_prev_blade {
            let dot = self.prev_blade_dir.dot(emitted_blade_dir).clamp(-1.0, 1.0);
            dot.acos().to_degrees() / dt
        } else {
            0.0
        };
        self.prev_blade_dir = emitted_blade_dir;
        self.has_prev_blade = true;

        let (pelvis_yaw_deg, thorax_yaw_deg, l_knee_deg, r_knee_deg, elbow_flex_deg) =
            kinetic_whip::measure_battle_pose_telemetry(&solved, &self.spec);
        let rom = kinetic_whip::measure_w24_battle_rom(&solved, &self.spec);

        self.last_pose = solved;
        self.active_last_frame = true;
        self.last_metrics = BattleStepMetrics {
            blade_tip_ang_vel_dps: blade_ang_vel_dps,
            max_joint_pop_deg: max_pop_deg,
            foot_ground_gap_mm: 0.0,
            upper_body_only: true,
            static_scissor_lock: false,
            emitted_blade_dir,
            pelvis_yaw_deg,
            thorax_yaw_deg,
            l_knee_deg,
            r_knee_deg,
            elbow_flex_deg,
            lunge_disp_m: 0.0,
            rom,
        };
        (&self.last_pose, self.last_metrics)
    }

    #[allow(clippy::too_many_arguments)]
    fn step_internal(
        &mut self,
        state: &CombatStyleState,
        root_pos: Vec3,
        facing_yaw: f32,
        dt_s: f32,
        base_lower_pose: Option<&WorldSkeletonPose>,
        ground: &dyn GroundSampler,
        ready_guard: bool,
        sim_speed_override_mps: Option<f32>,
        boss_mode: BossMotionMode,
        close_npc_ahead: bool,
    ) -> (&WorldSkeletonPose, BattleStepMetrics) {
        // A zero-duration redraw still has to put the hands back after
        // AnimationPlayer. Keep its original IK, shock phase and blade speed.
        if dt_s == 0. && self.active_last_frame {
            return (&self.last_pose, self.last_metrics);
        }
        let dt = dt_s.clamp(1.0 / 240.0, 1.0 / 15.0);
        self.breath_time_s = (self.breath_time_s + dt) % 600.0;

        let inferred_speed_mps = self.prev_root_pos.map_or(0.0, |prev| {
            Vec2::new(root_pos.x - prev.x, root_pos.z - prev.z).length() / dt
        });
        let root_speed_mps = sim_speed_override_mps.unwrap_or(inferred_speed_mps);
        self.prev_root_pos = Some(root_pos);

        if state.hitstop_ticks > 0 {
            self.vib_phase = (self.vib_phase + dt * TAU * 42.0).rem_euclid(TAU);
            if state.strike_phase.is_active() && self.hitstop_frozen_t_sec.is_none() {
                let (t_cur, _, _, _, _) = kinetic_whip::strike_timeline_seconds(state);
                self.hitstop_frozen_t_sec = Some(t_cur);
            }
        } else {
            self.vib_phase = 0.0;
            self.hitstop_frozen_t_sec = None;
        }

        let strike_active = !ready_guard && state.strike_phase.is_active();
        if strike_active && !self.prev_strike_active {
            self.strike_origin_root_pos = root_pos;
        }
        self.prev_strike_active = strike_active;

        let effective_weapon = if matches!(boss_mode, BossMotionMode::PortraitContrapposto) {
            WeaponFamily::Unarmed
        } else {
            state.weapon
        };
        let mut frame = match boss_mode {
            BossMotionMode::PortraitContrapposto => {
                kinetic_whip::eval_boss_portrait_contrapposto(self.breath_time_s)
            }
            BossMotionMode::ContrappostoStalk => {
                kinetic_whip::eval_boss_contrapposto_stalk(state.weapon, self.breath_time_s)
            }
            BossMotionMode::AirbornePounceTuck {
                progress_01,
                is_windup,
            } => {
                kinetic_whip::eval_boss_pounce_tuck_kinematics(state.weapon, progress_01, is_windup)
            }
            BossMotionMode::Standard => {
                if ready_guard {
                    let mut rg =
                        kinetic_whip::eval_martial_ready_guard(state.weapon, self.breath_time_s);
                    if close_npc_ahead {
                        kinetic_whip::apply_close_quarters_blade_safety(&mut rg, state.weapon);
                    }
                    rg
                } else if state.strike_phase.is_active()
                    && !state.hit_react.is_collapse_fall()
                    && !matches!(
                        state.hit_react.kind,
                        HitReactKind::Stagger | HitReactKind::KnockbackArc
                    )
                    && !state.evade_phase.is_active()
                {
                    let mut f = kinetic_whip::strike_at(
                        state,
                        self.vib_phase,
                        self.hitstop_frozen_t_sec,
                        self.breath_time_s,
                    );
                    if state.hit_react.is_active() {
                        let flinch = eval_hit_react_kinematics(&state.hit_react, facing_yaw);
                        f.chest_euler += flinch.chest_euler * 0.35;
                        f.head_euler += flinch.head_euler * 0.45;
                    }
                    f
                } else {
                    evaluate_combatant_kinematics(state, facing_yaw, self.vib_phase)
                }
            }
        };

        // `W20-2 C3`: Standing/slow `Light1`/`Light2` MUST run FULL-BODY planted step-in footwork
        // (NEVER let `upper_body_only` erase pelvis twist, crouch drop, or step-in lunge when
        // standing!). Only blend to upper-body-only when actively running (`>= 1.25 m/s`).
        if frame.upper_body_only
            && (root_speed_mps < kinetic_whip::STANDING_FULLBODY_STRIKE_SPEED_MPS
                || base_lower_pose.is_none())
            && state.strike_phase.is_active()
        {
            frame.upper_body_only = false;
        }

        let sock_cfg =
            kinetic_whip::resolve_weapon_socket_config(effective_weapon, self.live_main_socket);
        let mut solved = WorldSkeletonPose::default();
        let is_airborne_or_evade = (!ready_guard && state.evade_phase.is_active())
            || matches!(boss_mode, BossMotionMode::AirbornePounceTuck { .. });
        let (foot_gap_mm, world_blade_dir) = solve_battle_world_pose_w20(
            &mut solved,
            base_lower_pose,
            &frame,
            &self.spec,
            root_pos,
            facing_yaw,
            ground,
            effective_weapon,
            &sock_cfg,
            Some(&mut self.foot_pins),
            is_airborne_or_evade,
        );

        let mode_key = match boss_mode {
            BossMotionMode::PortraitContrapposto => 0x6800,
            BossMotionMode::ContrappostoStalk => 0x6000 | (state.weapon as u32),
            BossMotionMode::AirbornePounceTuck { .. } => 0x7000 | (state.weapon as u32),
            BossMotionMode::Standard => Self::pack_mode_key(state, ready_guard),
        };
        let mode_changed = mode_key != self.prev_mode_key;
        self.prev_mode_key = mode_key;

        if !self.inertializer.initialized {
            if let Some(seed) = base_lower_pose {
                self.inertializer.reset(seed);
                self.inertializer.trigger_transition(&solved, dt);
            } else {
                self.inertializer.reset(&solved);
            }
        } else if !self.active_last_frame {
            if let Some(seed) = base_lower_pose {
                self.inertializer.reset(seed);
            }
            self.inertializer.trigger_transition(&solved, dt);
        } else if mode_changed {
            self.inertializer.trigger_transition(&solved, dt);
        }

        let _ = self.inertializer.apply(&mut solved, dt);
        // Preserve `loco_sota` running legs when `upper_body_only` is active (running slash or
        // moving parry), while keeping additive hip twist committed into running strikes!
        if frame.upper_body_only
            && let Some(base) = base_lower_pose
        {
            solved.hips_world_pos = base.hips_world_pos;
            solved.bone_world_pos[LocoBoneId::Hips.idx()] =
                base.bone_world_pos[LocoBoneId::Hips.idx()];
            if strike_active {
                kinetic_whip::apply_additive_running_pelvis_twist(
                    &mut solved,
                    base,
                    frame.pelvis_euler.y,
                );
            } else {
                solved.bone_world_rot[LocoBoneId::Hips.idx()] =
                    base.bone_world_rot[LocoBoneId::Hips.idx()];
            }
            for bid in LocoBoneId::ALL {
                if bid.is_leg_bone() {
                    let i = bid.idx();
                    solved.bone_world_pos[i] = base.bone_world_pos[i];
                    solved.bone_world_rot[i] = base.bone_world_rot[i];
                }
            }
        }

        let (max_pop_deg, _) = self
            .inertializer
            .clamp_post_ik_pose(&mut solved, &self.spec);

        // Measure REAL blade-tip angular velocity strictly from the final post-slew socket-transformed
        // 3D blade axis (`R_Hand * socket_rot * +Y` — ZERO tautological blending!).
        let emitted_blade_dir = kinetic_whip::measure_emitted_blade_dir_from_hand(
            &solved,
            state.weapon,
            &sock_cfg,
            world_blade_dir,
        );
        let blade_ang_vel_dps = if self.has_prev_blade {
            let dot = self.prev_blade_dir.dot(emitted_blade_dir).clamp(-1.0, 1.0);
            dot.acos().to_degrees() / dt
        } else {
            0.0
        };
        self.prev_blade_dir = emitted_blade_dir;
        self.has_prev_blade = true;

        // Honest geometric skeletal telemetry measured directly from final post-slew `solved`!
        let (pelvis_yaw_deg, thorax_yaw_deg, l_knee_deg, r_knee_deg, elbow_flex_deg) =
            kinetic_whip::measure_battle_pose_telemetry(&solved, &self.spec);
        let rom = kinetic_whip::measure_w24_battle_rom(&solved, &self.spec);
        let root_disp_xz = Vec2::new(
            root_pos.x - self.strike_origin_root_pos.x,
            root_pos.z - self.strike_origin_root_pos.z,
        )
        .length();
        let inv_root = solved.root_rot.inverse();
        let hips_fwd_m = (inv_root * (solved.hips_world_pos - solved.root_pos))
            .z
            .max(0.0);
        let lf_fwd_m =
            (inv_root * (solved.bone_world_pos[LocoBoneId::LFoot.idx()] - solved.root_pos)).z;
        let rf_fwd_m =
            (inv_root * (solved.bone_world_pos[LocoBoneId::RFoot.idx()] - solved.root_pos)).z;
        let foot_step_lunge_m = (lf_fwd_m.max(rf_fwd_m) - 0.16).max(0.0);
        let lunge_disp_m = if strike_active {
            root_disp_xz.max(hips_fwd_m + foot_step_lunge_m * 0.65)
        } else {
            0.0
        };

        self.last_pose = solved;
        self.active_last_frame = true;

        self.last_metrics = BattleStepMetrics {
            blade_tip_ang_vel_dps: blade_ang_vel_dps,
            max_joint_pop_deg: max_pop_deg,
            foot_ground_gap_mm: foot_gap_mm,
            upper_body_only: frame.upper_body_only,
            static_scissor_lock: frame.static_scissor_lock,
            emitted_blade_dir,
            pelvis_yaw_deg,
            thorax_yaw_deg,
            l_knee_deg,
            r_knee_deg,
            elbow_flex_deg,
            lunge_disp_m,
            rom,
        };
        (&self.last_pose, self.last_metrics)
    }

    #[must_use]
    pub fn current_hm08_pose(&self) -> Hm08JointLocalPose {
        self.last_pose.to_hm08_local_pose(&self.spec)
    }
}

/// Per-frame diagnostic readings returned by [`CombatantBattleSolver::step`].
#[derive(Clone, Copy, Debug, Default)]
pub struct BattleStepMetrics {
    pub blade_tip_ang_vel_dps: f32,
    pub max_joint_pop_deg: f32,
    pub foot_ground_gap_mm: f32,
    pub upper_body_only: bool,
    pub static_scissor_lock: bool,
    pub emitted_blade_dir: Vec3,
    pub pelvis_yaw_deg: f32,
    pub thorax_yaw_deg: f32,
    pub l_knee_deg: f32,
    pub r_knee_deg: f32,
    pub elbow_flex_deg: f32,
    pub lunge_disp_m: f32,
    /// Wave-24 (`M132`) Contract C honest post-solve geometric ROM metrics.
    pub rom: crate::vfx::BattleRomTelemetry,
}

/// Fixed-capacity zero-heap slot tracking one active nearby NPC or Wuxia Legend Boss (`<= 28 m`).
#[derive(Clone, Debug)]
struct ActiveCombatantSlot {
    occupied: bool,
    rig_entity: Entity,
    actor_id: i32,
    bones_bound: bool,
    bones: [Option<Entity>; BONE_COUNT],
    last_touch_tick: u64,
    solver: CombatantBattleSolver,
}

fn hm08_bones(
    root: Entity,
    kids: &Query<&Children>,
    names: &Query<&Name>,
) -> [Option<Entity>; BONE_COUNT] {
    let mut bones = [None; BONE_COUNT];
    for ent in kids.iter_descendants(root) {
        if let Ok(name) = names.get(ent)
            && let Some(id) = LocoBoneId::from_gltf_name(name.as_str())
        {
            bones[id.idx()].get_or_insert(ent);
        }
    }
    bones
}

impl ActiveCombatantSlot {
    fn bind_if_needed(&mut self, kids: &Query<&Children>, names: &Query<&Name>) {
        let stale = self.bones[LocoBoneId::Chest.idx()].is_none_or(|e| !names.contains(e));
        if !self.bones_bound || stale {
            self.bones = hm08_bones(self.rig_entity, kids, names);
            self.bones_bound = self.bones[LocoBoneId::Chest.idx()].is_some();
        }
    }
}

impl Default for ActiveCombatantSlot {
    fn default() -> Self {
        Self {
            occupied: false,
            rig_entity: Entity::PLACEHOLDER,
            actor_id: i32::MIN,
            bones_bound: false,
            bones: [None; BONE_COUNT],
            last_touch_tick: 0,
            solver: CombatantBattleSolver::default(),
        }
    }
}

/// Fixed-capacity visual collapse progression record guaranteeing `>= 22`-tick smooth falls
/// for EVERY slain Tier-0 NPC and Wuxia Legend Boss (zero 1-frame instant corpse teleports!).
#[derive(Clone, Copy, Debug)]
struct CollapseTrackSlot {
    occupied: bool,
    actor_id: i32,
    elapsed_ticks: u16,
    total_ticks: u16,
    impact_yaw_rad: f32,
    last_seen_tick: u64,
}

impl Default for CollapseTrackSlot {
    fn default() -> Self {
        Self {
            occupied: false,
            actor_id: i32::MIN,
            elapsed_ticks: 0,
            total_ticks: MIN_VISUAL_COLLAPSE_TICKS,
            impact_yaw_rad: 0.0,
            last_seen_tick: 0,
        }
    }
}

/// Zero-allocation fixed-capacity visual collapse progression table (`MAX_COLLAPSE_TRACK_SLOTS = 64`).
/// Used both inside `BattleMotionRuntime` and as a conflict-free `Local<CollapseTracker>` inside
/// `sync_npcs_and_projectiles` & `sync_wuxia_legend_bosses` so slain actors smoothly play `>= 22`-tick
/// `CollapseFall` trajectories with ZERO 1-frame corpse teleports and ZERO ECS schedule conflicts.
#[derive(Clone, Debug)]
pub struct CollapseTracker {
    slots: [CollapseTrackSlot; MAX_COLLAPSE_TRACK_SLOTS],
}

impl Default for CollapseTracker {
    fn default() -> Self {
        Self {
            slots: [CollapseTrackSlot::default(); MAX_COLLAPSE_TRACK_SLOTS],
        }
    }
}

impl CollapseTracker {
    /// Clears all visual collapse slots (e.g. on region switch or world reload).
    pub fn reset(&mut self) {
        self.slots = [CollapseTrackSlot::default(); MAX_COLLAPSE_TRACK_SLOTS];
    }

    /// Advances or queries smooth `>= 22`-tick visual `CollapseFall` pose for any slain actor
    /// (`actor_id >= 0` for Tier-0 NPCs, negative `BOSS_ACTOR_LEGEND - idx` for Legend Bosses),
    /// preferring `W16-1`'s authoritative `HitReactImpulse` whenever active!
    pub fn sample_collapse_pose(
        &mut self,
        actor_id: i32,
        sim_tick: u64,
        sim_hit: Option<HitReactImpulse>,
        fallback_yaw_rad: f32,
    ) -> CollapseFallRootPose {
        if let Some(hit) = sim_hit.filter(|h| h.is_collapse_fall()) {
            let u = f32::from(hit.progress_bps()) / 10_000.0;
            let yaw = super::sim_yaw_rad(hit.impact_yaw_u16) + FRAC_PI_2;
            let slot = self.get_or_alloc_collapse(actor_id, sim_tick, yaw);
            slot.total_ticks = u16::from(hit.total_ticks).max(MIN_VISUAL_COLLAPSE_TICKS);
            slot.elapsed_ticks = u16::from(hit.total_ticks.saturating_sub(hit.ticks_remaining))
                .max(slot.elapsed_ticks);
            slot.last_seen_tick = sim_tick;
            return eval_collapse_fall_root_pose(u, yaw, 0.32);
        }
        let slot = self.get_or_alloc_collapse(actor_id, sim_tick, fallback_yaw_rad);
        if sim_tick > slot.last_seen_tick {
            let dt_ticks = (sim_tick - slot.last_seen_tick).min(4) as u16;
            slot.elapsed_ticks = slot
                .elapsed_ticks
                .saturating_add(dt_ticks)
                .min(slot.total_ticks);
            slot.last_seen_tick = sim_tick;
        }
        let u = f32::from(slot.elapsed_ticks) / f32::from(slot.total_ticks.max(1));
        eval_collapse_fall_root_pose(u, slot.impact_yaw_rad, 0.28)
    }

    /// Releases a collapse slot if an actor respawns alive (`ai_state != AI_DEAD` / `b.hp > 0`).
    pub fn clear(&mut self, actor_id: i32) {
        for slot in &mut self.slots {
            if slot.occupied && slot.actor_id == actor_id {
                *slot = CollapseTrackSlot::default();
                return;
            }
        }
    }

    /// Returns `true` if `actor_id` is still playing its multi-tick `CollapseFall` or ground settle.
    #[must_use]
    pub fn is_animating(&self, actor_id: i32, settle_grace_ticks: u16) -> bool {
        self.slots.iter().any(|s| {
            s.occupied
                && s.actor_id == actor_id
                && s.elapsed_ticks < s.total_ticks.saturating_add(settle_grace_ticks)
        })
    }

    fn get_or_alloc_collapse(
        &mut self,
        actor_id: i32,
        sim_tick: u64,
        impact_yaw_rad: f32,
    ) -> &mut CollapseTrackSlot {
        if let Some(pos) = self
            .slots
            .iter()
            .position(|s| s.occupied && s.actor_id == actor_id)
        {
            return &mut self.slots[pos];
        }
        let target = if let Some(free) = self.slots.iter().position(|s| !s.occupied) {
            free
        } else {
            self.slots
                .iter()
                .enumerate()
                .min_by_key(|(_, s)| s.last_seen_tick)
                .map_or(0, |(i, _)| i)
        };
        self.slots[target] = CollapseTrackSlot {
            occupied: true,
            actor_id,
            elapsed_ticks: 0,
            total_ticks: MIN_VISUAL_COLLAPSE_TICKS,
            impact_yaw_rad,
            last_seen_tick: sim_tick,
        };
        &mut self.slots[target]
    }
}

/// Global zero-per-frame-allocation Bevy `Resource` owning `BattleMotionGraph` runtime state for
/// Hero plus a fixed pre-allocated pool of `32` active nearby NPCs/Companions/Bosses (`<= 28 m`)
/// and `64` collapse tracks (`slots` allocated once on resource init -> tiny stack footprint,
/// strictly `0` per-frame heap allocations!).
#[derive(Resource)]
pub struct BattleMotionRuntime {
    pub hero_solver: Box<CombatantBattleSolver>,
    pub hero_rig_root: Option<Entity>,
    pub hero_bones: [Option<Entity>; BONE_COUNT],
    pub hero_active_last_frame: bool,
    pub hero_world_blade_dir: Vec3,
    pub combat_ready_hold_s: f32,
    /// Post-evade momentum coast grace (`s`) so all 4 evade directions settle seamlessly into
    /// wide Martial Ready-Guard without flashing feet-together civilian idle (`W21-3`).
    pub post_evade_settle_s: f32,
    pub last_combat_weapon: WeaponFamily,
    pub target_react_frames: u32,
    pub active_combatant_count: usize,
    pub last_step_us: f32,
    last_draw: Option<(u64, u64)>,
    slots: Box<[ActiveCombatantSlot]>,
    collapses: CollapseTracker,
}

impl Default for BattleMotionRuntime {
    fn default() -> Self {
        let mut pool = Vec::with_capacity(MAX_ACTIVE_COMBATANT_SLOTS);
        for _ in 0..MAX_ACTIVE_COMBATANT_SLOTS {
            pool.push(ActiveCombatantSlot::default());
        }
        Self {
            hero_solver: Box::new(CombatantBattleSolver::default()),
            hero_rig_root: None,
            hero_bones: [None; BONE_COUNT],
            hero_active_last_frame: false,
            hero_world_blade_dir: Vec3::Z,
            combat_ready_hold_s: 0.0,
            post_evade_settle_s: 0.0,
            last_combat_weapon: WeaponFamily::Jian,
            target_react_frames: 0,
            active_combatant_count: 0,
            last_step_us: 0.0,
            last_draw: None,
            slots: pool.into_boxed_slice(),
            collapses: CollapseTracker::default(),
        }
    }
}

impl BattleMotionRuntime {
    /// Clears all visual collapse slots (e.g. on region switch or world reload).
    pub fn reset_collapses(&mut self) {
        self.collapses.reset();
    }

    /// Delegates to [`CollapseTracker::sample_collapse_pose`].
    pub fn sample_collapse_pose(
        &mut self,
        actor_id: i32,
        sim_tick: u64,
        sim_hit: Option<HitReactImpulse>,
        fallback_yaw_rad: f32,
    ) -> CollapseFallRootPose {
        self.collapses
            .sample_collapse_pose(actor_id, sim_tick, sim_hit, fallback_yaw_rad)
    }

    /// Releases a collapse slot if an actor respawns alive (`ai_state != AI_DEAD` / `b.hp > 0`).
    pub fn clear_collapse(&mut self, actor_id: i32) {
        self.collapses.clear(actor_id);
    }

    /// Returns `true` if `actor_id` is still playing its multi-tick `CollapseFall` or ground settle.
    #[must_use]
    pub fn is_collapse_animating(&self, actor_id: i32, settle_grace_ticks: u16) -> bool {
        self.collapses.is_animating(actor_id, settle_grace_ticks)
    }

    fn begin_draw(&mut self, sim: &jianghu_sim::SimWorld, dt: f32) -> bool {
        let stamp = (sim.world_loads(), sim.tick);
        if self.last_draw == Some(stamp) && dt == 0. {
            return true;
        }
        if self
            .last_draw
            .is_some_and(|(loads, tick)| loads != stamp.0 || tick > stamp.1)
        {
            // A save can restore the exact tick of an unrelated swing.
            *self.hero_solver = CombatantBattleSolver::default();
            self.hero_active_last_frame = false;
            self.combat_ready_hold_s = 0.;
            self.post_evade_settle_s = 0.;
            self.last_combat_weapon = WeaponFamily::Jian;
            self.hero_world_blade_dir = Vec3::Z;
            self.target_react_frames = 0;
            self.hero_rig_root = None;
            for slot in &mut self.slots {
                slot.occupied = false;
            }
            self.reset_collapses();
        }
        self.last_draw = Some(stamp);
        false
    }

    fn bind_hero_bones_if_needed(
        &mut self,
        rig_root: Entity,
        kids: &Query<&Children>,
        names: &Query<&Name>,
    ) -> bool {
        if self.hero_rig_root == Some(rig_root)
            && self.hero_bones[LocoBoneId::Hips.idx()].is_some()
            && self.hero_bones[LocoBoneId::Chest.idx()].is_some()
            && self.hero_bones[LocoBoneId::RHand.idx()].is_some()
        {
            return true;
        }
        self.hero_rig_root = Some(rig_root);
        self.hero_bones = hm08_bones(rig_root, kids, names);
        self.hero_bones[LocoBoneId::Hips.idx()].is_some()
            && self.hero_bones[LocoBoneId::Chest.idx()].is_some()
    }

    fn get_or_alloc_npc_slot(
        &mut self,
        rig_entity: Entity,
        actor_id: i32,
        sim_tick: u64,
        archetype: u8,
    ) -> &mut ActiveCombatantSlot {
        if let Some(pos) = self
            .slots
            .iter()
            .position(|s| s.occupied && s.rig_entity == rig_entity)
        {
            if sim_tick > self.slots[pos].last_touch_tick.saturating_add(2) {
                self.slots[pos].solver.foot_pins.reset();
            }
            self.slots[pos].actor_id = actor_id;
            self.slots[pos].last_touch_tick = sim_tick;
            return &mut self.slots[pos];
        }
        let target = if let Some(free) = self.slots.iter().position(|s| !s.occupied) {
            free
        } else {
            self.slots
                .iter()
                .enumerate()
                .min_by_key(|(_, s)| s.last_touch_tick)
                .map_or(0, |(i, _)| i)
        };
        let stature = archetype_stature_scale(archetype);
        self.slots[target] = ActiveCombatantSlot {
            occupied: true,
            rig_entity,
            actor_id,
            bones_bound: false,
            bones: [None; BONE_COUNT],
            last_touch_tick: sim_tick,
            solver: CombatantBattleSolver::new(RigSkeletonSpec::canonical_hm08(stature)),
        };
        &mut self.slots[target]
    }

    fn apply_hm08_bones(
        bones: &[Option<Entity>; BONE_COUNT],
        hm08: &Hm08JointLocalPose,
        upper_body_only: bool,
        include_hips_twist: bool,
        tfs: &mut Query<&mut Transform>,
    ) {
        for bid in LocoBoneId::ALL {
            let skip_lower = upper_body_only
                && if include_hips_twist {
                    matches!(
                        bid,
                        LocoBoneId::LShin
                            | LocoBoneId::LFoot
                            | LocoBoneId::LToe
                            | LocoBoneId::RShin
                            | LocoBoneId::RFoot
                            | LocoBoneId::RToe
                    )
                } else {
                    bid == LocoBoneId::Hips || bid.is_leg_bone()
                };
            if skip_lower {
                continue;
            }
            let Some(ent) = bones[bid.idx()] else {
                continue;
            };
            if let Ok(mut tf) = tfs.get_mut(ent) {
                if bid == LocoBoneId::Hips && !upper_body_only {
                    tf.translation = hm08.hips_local_pos;
                }
                tf.rotation = hm08.local_rot[bid.idx()];
            }
        }
    }

    fn apply_hm08_arms_only(
        bones: &[Option<Entity>; BONE_COUNT],
        hm08: &Hm08JointLocalPose,
        tfs: &mut Query<&mut Transform>,
    ) {
        for bid in LocoBoneId::ALL {
            if !is_arm_or_hand_bone(bid) {
                continue;
            }
            let Some(ent) = bones[bid.idx()] else {
                continue;
            };
            if let Ok(mut tf) = tfs.get_mut(ent) {
                tf.rotation = hm08.local_rot[bid.idx()];
            }
        }
    }
}

#[inline]
const fn is_arm_or_hand_bone(bid: LocoBoneId) -> bool {
    matches!(
        bid,
        LocoBoneId::LUpperArm
            | LocoBoneId::LForearm
            | LocoBoneId::LHand
            | LocoBoneId::LFingers
            | LocoBoneId::LThumb
            | LocoBoneId::RUpperArm
            | LocoBoneId::RForearm
            | LocoBoneId::RHand
            | LocoBoneId::RFingers
            | LocoBoneId::RThumb
    )
}

/// Maps a Wave-23 `BossSkillMoveId` and sequential strike beat index (`0..total`) onto a distinct
/// `CombatBeatKind` so multi-beat flurries visually chain varied overhead, sweeping, and piercing
/// strikes rather than replaying one static stance-swap!
#[inline]
#[must_use]
pub fn boss_move_combat_beat_kind(
    move_id: jianghu_sim::wuxia_boss_gauntlet::BossSkillMoveId,
    strike_idx: u8,
    phase: u8,
) -> CombatBeatKind {
    use jianghu_sim::wuxia_boss_gauntlet::BossSkillMoveId;
    match move_id {
        BossSkillMoveId::JianshengSixtyFourVolley
        | BossSkillMoveId::XiangmoVajraBellDome
        | BossSkillMoveId::TianmoSoulShatterTide => CombatBeatKind::Ultimate,
        BossSkillMoveId::BawangDelayedCleave
        | BossSkillMoveId::BawangMoltenFissure
        | BossSkillMoveId::LeitingLeapQuake
        | BossSkillMoveId::XiangmoPoleVaultSlam => {
            if strike_idx.is_multiple_of(2) {
                CombatBeatKind::Heavy
            } else {
                CombatBeatKind::Lunge
            }
        }
        BossSkillMoveId::DuguFeintPoJian
        | BossSkillMoveId::BainiaoSpiralDrill
        | BossSkillMoveId::YingmeiInkBlinkFlank
        | BossSkillMoveId::LuoriCloudPiercerShot => {
            if strike_idx == 0 {
                CombatBeatKind::Lunge
            } else {
                CombatBeatKind::Riposte
            }
        }
        BossSkillMoveId::BainiaoFiveThrustFlurry => match strike_idx % 4 {
            0 => CombatBeatKind::Light1,
            1 => CombatBeatKind::Light2,
            2 => CombatBeatKind::Lunge,
            _ => CombatBeatKind::Heavy,
        },
        BossSkillMoveId::JianshengQingyiCadence
        | BossSkillMoveId::DuguZongJueChain
        | BossSkillMoveId::YingmeiTwinCrossCut
        | BossSkillMoveId::ChilianCoiledLashArc
        | BossSkillMoveId::TianmoThreeChordWall => match strike_idx % 4 {
            0 => CombatBeatKind::Light1,
            1 => CombatBeatKind::Light2,
            2 => CombatBeatKind::Light3,
            _ => CombatBeatKind::Heavy,
        },
        _ => {
            if strike_idx == 0 && phase >= 2 {
                CombatBeatKind::Heavy
            } else {
                CombatBeatKind::from_combo_step(strike_idx)
            }
        }
    }
}

/// Shared Wave-23 (`W23-5`) multi-beat choreography-to-`CombatStyleState` synthesizer driving ALL
/// 21 live 3D bosses (`8` Legend + `10` Outer Frontier + `3` Sacred Mountain) cleanly through
/// `BattleMotionGraph` using `BossMartialStyleId::profile().weapon_family` & `BossChoreoBeat`!
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn resolve_boss_choreo_combat_style(
    style_id: jianghu_sim::wuxia_boss_gauntlet::BossMartialStyleId,
    yaw_u16: u16,
    hp: i32,
    phase: u8,
    engaged: bool,
    hit_flash: u8,
    stagger_ticks: u16,
    deathblow_ticks: u16,
    windup_ticks: u16,
    windup_total: u16,
    domain: &jianghu_sim::wuxia_boss_gauntlet::BossPhaseDomainState,
    existing: Option<CombatStyleState>,
) -> CombatStyleState {
    use jianghu_sim::wuxia_boss_gauntlet::{BossChoreoBeat, BossMoveFootworkKind};

    let weapon = style_id.profile().weapon_family;
    let mut st = existing.unwrap_or_else(|| CombatStyleState::new(weapon));
    st.weapon = weapon;

    if hp <= 0 {
        if !st.hit_react.is_collapse_fall() {
            st.apply_hit_react(HitReactKind::CollapseFall, yaw_u16, 3_600, 9_000);
        }
        return st;
    }
    if deathblow_ticks > 0 {
        if !st.hit_react.is_active() {
            st.apply_hit_react(HitReactKind::Stagger, yaw_u16, 2_200, 9_200);
        }
        return st;
    }

    let choreo = &domain.choreo;
    let move_spec = choreo.active_move.spec();
    let beat_prog = choreo.beat_progress_bps();

    match choreo.beat {
        BossChoreoBeat::ClashBind { ticks_left } => {
            // Physical blade-lock clash bind with crisp hitstop vibration!
            st.strike_phase = StrikePhase::None;
            st.evade_phase = EvadePhase::None;
            st.parry_phase = ParryPhase::ActiveDeflect;
            st.hitstop_ticks = ticks_left.min(10) as u8;
            return st;
        }
        BossChoreoBeat::GuardRecoil { .. } => {
            st.strike_phase = StrikePhase::None;
            st.parry_phase = ParryPhase::None;
            st.apply_hit_react(HitReactKind::Stagger, yaw_u16, 2_000, 8_400);
            return st;
        }
        BossChoreoBeat::PhaseShiftStance => {
            st.parry_phase = ParryPhase::None;
            st.beat = CombatBeatKind::Ultimate;
            st.strike_phase = StrikePhase::Anticipation;
            st.strike_progress_bps = beat_prog.clamp(2_200, 9_400);
            return st;
        }
        BossChoreoBeat::ApproachFeint => {
            st.parry_phase = ParryPhase::None;
            match move_spec.footwork {
                BossMoveFootworkKind::BackstepThenLunge => {
                    st.evade_dir = EvadeDirection::Backward;
                    st.evade_phase = EvadePhase::Launch;
                    st.evade_progress_bps = beat_prog;
                }
                BossMoveFootworkKind::BlinkFlankSide => {
                    st.evade_dir = if choreo.transitions_total.is_multiple_of(2) {
                        EvadeDirection::Left
                    } else {
                        EvadeDirection::Right
                    };
                    st.evade_phase = EvadePhase::Glide;
                    st.evade_progress_bps = beat_prog;
                }
                _ => {
                    st.beat = boss_move_combat_beat_kind(
                        choreo.active_move,
                        choreo.current_strike_idx,
                        phase,
                    );
                    st.strike_phase = StrikePhase::Anticipation;
                    st.strike_progress_bps = (beat_prog / 3).clamp(400, 3_600);
                }
            }
            return st;
        }
        BossChoreoBeat::WindupPose => {
            st.parry_phase = ParryPhase::None;
            st.evade_phase = EvadePhase::None;
            st.beat =
                boss_move_combat_beat_kind(choreo.active_move, choreo.current_strike_idx, phase);
            st.strike_phase = StrikePhase::Anticipation;
            let eff_prog = if beat_prog > 0 {
                beat_prog
            } else if windup_ticks > 0 {
                let tot = windup_total.max(1);
                let el = tot.saturating_sub(windup_ticks);
                ((u32::from(el) * 10_000) / u32::from(tot)).min(10_000) as u16
            } else {
                5_000
            };
            st.strike_progress_bps = eff_prog.clamp(1_200, 9_800);
            if hit_flash > 0 && !st.hit_react.is_active() {
                st.apply_hit_react(HitReactKind::Flinch, yaw_u16, 900, 4_200);
            }
            return st;
        }
        BossChoreoBeat::ActiveStrikeBeat { idx, .. } => {
            st.parry_phase = ParryPhase::None;
            st.evade_phase = EvadePhase::None;
            st.beat = boss_move_combat_beat_kind(choreo.active_move, idx, phase);
            if beat_prog < 7_200 {
                st.strike_phase = StrikePhase::ActiveStrike;
                st.strike_progress_bps =
                    ((u32::from(beat_prog) * 10_000) / 7_200).min(10_000) as u16;
            } else {
                st.strike_phase = StrikePhase::FollowThrough;
                st.strike_progress_bps =
                    ((u32::from(beat_prog - 7_200) * 10_000) / 2_800).min(10_000) as u16;
            }
            return st;
        }
        BossChoreoBeat::RecoveryPunish => {
            st.parry_phase = ParryPhase::None;
            st.evade_phase = EvadePhase::None;
            st.beat =
                boss_move_combat_beat_kind(choreo.active_move, choreo.current_strike_idx, phase);
            st.strike_phase = StrikePhase::CancelRecovery;
            st.strike_progress_bps = beat_prog;
            return st;
        }
        BossChoreoBeat::Idle => {}
    }

    if stagger_ticks > 0 && !st.hit_react.is_active() {
        st.apply_hit_react(HitReactKind::Stagger, yaw_u16, 1_800, 7_200);
        return st;
    }
    if hit_flash > 0 && !st.hit_react.is_active() {
        st.apply_hit_react(HitReactKind::Flinch, yaw_u16, 1_200, 5_600);
        return st;
    }
    if windup_ticks > 0 && !st.strike_phase.is_active() {
        let total = windup_total.max(1);
        let elapsed = total.saturating_sub(windup_ticks);
        let u = (f32::from(elapsed) / f32::from(total)).clamp(0.0, 1.0);
        st.beat = boss_move_combat_beat_kind(choreo.active_move, choreo.current_strike_idx, phase);
        if u < 0.58 {
            st.strike_phase = StrikePhase::Anticipation;
            st.strike_progress_bps = ((u / 0.58) * 10_000.0) as u16;
        } else if u < 0.86 {
            st.strike_phase = StrikePhase::ActiveStrike;
            st.strike_progress_bps = (((u - 0.58) / 0.28) * 10_000.0) as u16;
        } else {
            st.strike_phase = StrikePhase::FollowThrough;
            st.strike_progress_bps = (((u - 0.86) / 0.14) * 10_000.0) as u16;
        }
        return st;
    }
    // Engaged boss always holds an active weapon-true martial guard — NEVER frozen A-pose!
    if engaged && st.is_idle() {
        st.parry_phase = ParryPhase::GuardRaise;
    }
    st
}

/// Synthesizes a multi-beat boss `CombatStyleState` for any of the 8 Wuxia Legend Bosses strictly
/// via `b.kind.martial_style()` (zero hardcoded `boss_idx` spear mismatches!) & `BossChoreoBeat`.
#[must_use]
pub fn resolve_legend_boss_combat_style(
    sim: &jianghu_sim::SimWorld,
    boss_idx: usize,
) -> CombatStyleState {
    let b = &sim.wuxia_gauntlet.bosses[boss_idx];
    let style_id = b.kind.martial_style();
    let existing = sim.combat_style_for_boss(BOSS_ACTOR_LEGEND);
    resolve_boss_choreo_combat_style(
        style_id,
        b.yaw_u16,
        b.hp,
        b.phase,
        b.engaged,
        b.hit_flash,
        b.stagger_ticks,
        b.deathblow_window_ticks,
        b.active_windup_ticks,
        b.active_windup_total,
        &b.domain,
        existing,
    )
}

/// Synthesizes a multi-beat boss `CombatStyleState` for any of the 10 Outer Regional Frontier
/// Bosses (`R22–R31`) via `BossMartialStyleId::for_outer_boss_region(ob.region)` & `ob.domain`.
#[must_use]
pub fn resolve_outer_boss_combat_style(
    sim: &jianghu_sim::SimWorld,
    outer_idx: usize,
) -> CombatStyleState {
    let ob = &sim.outer_bosses_crypts.bosses[outer_idx];
    let style_id =
        jianghu_sim::wuxia_boss_gauntlet::BossMartialStyleId::for_outer_boss_region(ob.region);
    let dx = sim.player.x_mm - ob.x_mm;
    let dz = sim.player.z_mm - ob.z_mm;
    let yaw_u16 = jianghu_core::atan2_u16(dx, dz);
    resolve_boss_choreo_combat_style(
        style_id,
        yaw_u16,
        if ob.defeated { 0 } else { ob.hp },
        ob.phase,
        ob.engaged,
        0,
        0,
        0,
        ob.windup_ticks,
        ob.windup_total,
        &ob.domain,
        None,
    )
}

/// Synthesizes a multi-beat boss `CombatStyleState` for any of the 3 Sacred Mountain Grandmasters
/// (`Huashan`, `Emei`, `Shaolin`) via `mb.kind.martial_style()` & `mb.domain`.
#[must_use]
pub fn resolve_mountain_boss_combat_style(
    sim: &jianghu_sim::SimWorld,
    mt_idx: usize,
) -> CombatStyleState {
    let mb = &sim.mountain_trials.bosses[mt_idx];
    let style_id = mb.kind.martial_style();
    let windup_ticks = if mb.cast_anim_ticks > 0 {
        u16::from(mb.cast_anim_ticks)
    } else if mb.sparring_active && mb.attack_cd_ticks <= 16 {
        mb.attack_cd_ticks
    } else {
        0
    };
    let windup_total = if mb.cast_anim_ticks > 0 { 42 } else { 16 };
    resolve_boss_choreo_combat_style(
        style_id,
        mb.yaw_u16,
        mb.hp,
        mb.phase,
        mb.sparring_active,
        mb.hit_flash_ticks,
        mb.stagger_ticks,
        0,
        windup_ticks,
        windup_total,
        &mb.domain,
        None,
    )
}

/// Calibrates canonical HM08 skeleton stature scale to each of the 5 authored MakeHuman archetypes
/// (`0=LinWan 162.5cm`, `1=Su 176cm`, `2=Zhang 171.5cm`, `3=Zhan/Bandit 183cm`, `4=Hu/Xiongba 191cm`)
/// so `BattleMotionGraph` never writes short `0.94 m` Hero hips onto taller `0.97–1.02 m` rigs (`P2-3`).
#[inline]
#[must_use]
pub(crate) fn archetype_stature_scale(archetype: u8) -> f32 {
    match archetype {
        0 => 0.94,
        1 => 0.99,
        2 => 0.97,
        3 => 1.025,
        _ => 1.075,
    }
}

/// Checks whether any living Tier-0 street NPC stands within `max_dist_m` inside Hero's forward
/// `±55°` cone so non-combat drawn swords automatically elevate clear of bystander skulls (`P2-3`).
#[must_use]
pub fn has_close_npc_in_front_arc(
    sim: &jianghu_sim::SimWorld,
    hero_facing_yaw_rad: f32,
    max_dist_m: f32,
) -> bool {
    let hx = super::m(sim.player.x_mm);
    let hz = super::m(sim.player.z_mm);
    let fwd = Vec2::new(hero_facing_yaw_rad.sin(), hero_facing_yaw_rad.cos());
    let max_sq = max_dist_m * max_dist_m;
    let limit = sim.agents.tier0_count.min(256);
    for i in 0..limit {
        if sim.agents.ai_state[i] == super::AI_DEAD
            || sim.agents.anim_state[i] == super::ANIM_DEAD
            || jianghu_core::Faction::from_u8(sim.agents.faction[i]).is_wildling()
        {
            continue;
        }
        let dx = super::m(sim.agents.rel_x_mm[i]) - hx;
        let dz = super::m(sim.agents.rel_z_mm[i]) - hz;
        let d_sq = dx * dx + dz * dz;
        if d_sq > 0.01 && d_sq <= max_sq {
            let dir = Vec2::new(dx, dz) / d_sq.sqrt();
            if fwd.dot(dir) >= 0.50 {
                return true;
            }
        }
    }
    false
}

/// Ground sampler wrapper for outer regional frontier plazas (`Cangzhou` `3.2 m`, `Wuchang` `8.4 m`):
/// when `SceneGroundSampler` falls back to Qinghe `y = 0.0 m` (`|sampled - boss_y| > 1.25 m`),
/// anchors the boss's Foot-IK cleanly at the boss's authoritative regional plaza elevation (`P2-1`).
struct OuterPlazaGroundSampler<'a> {
    inner: &'a SceneGroundSampler<'a>,
    fallback_y: f32,
}

impl GroundSampler for OuterPlazaGroundSampler<'_> {
    fn sample_ground(&self, x: f32, z: f32, ref_y: f32) -> crate::loco_sota::GroundSample {
        let mut s = self.inner.sample_ground(x, z, ref_y);
        if (s.height_y - self.fallback_y).abs() > 1.25 {
            s.height_y = self.fallback_y;
            s.normal = Vec3::Y;
        }
        s
    }
}

/// Wave-16 (`W16-5`) `PostUpdate` Universal `BattleMotionGraph` system:
/// - Runs strictly after `sync_hero_loco_sota_post_anim` and before `plant_lake_feet` &
///   `TransformSystems::Propagate`.
/// - Drives Hero 4-phase kinetic strikes, 4-way 3-phase Qinggong evades, parries & hit-reacts
///   with seamless `loco_sota <-> battle` `InertializerC1` handoff (`0` pops `> 45°`, `< 5 mm` gap).
/// - Drives active nearby HM08 NPCs & Wuxia Legend Bosses (`<= 28 m`, zero heap allocations).
/// - Publishes live frame readings into `BattleTelemetryBus::record_motion_sample(...)`.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_battle_motion_graph_post_anim(
    sim_res: Res<SimRes>,
    dt_step: Res<FrameSimDelta>,
    smoother: Option<Res<super::HeroMotionSmoother>>,
    bvh_cache: Option<Res<crate::zeroclip_runtime::ZeroClipSceneCache>>,
    mut loco_rt: ResMut<HeroLocoSotaRuntime>,
    mut battle_rt: ResMut<BattleMotionRuntime>,
    mut battle_tel: Option<ResMut<BattleTelemetryBus>>,
    mut loco_tel: Option<ResMut<crate::loco_sota::LocoTelemetryBus>>,
    hero_rigs: Query<Entity, With<super::PlayerSkinnedRig>>,
    npc_rigs: Query<
        (
            Entity,
            &super::Hm08NpcRig,
            Option<&super::WuxiaLegendBossRig>,
            Option<&super::OuterRegionBossRig>,
            Option<&super::MountainTrialBossRig>,
        ),
        Without<super::PlayerSkinnedRig>,
    >,
    hero_weapons: Query<(Entity, &super::HeroWeaponVisual, &Visibility)>,
    mut grip_hands: Query<&mut super::grip::Hand>,
    mut lake_feet_q: Query<&mut super::footing::LakeFeet>,
    mut owned_npc_roots: Local<Vec<Entity>>,
    (kids, names): (Query<&Children>, Query<&Name>),
    mut tfs: Query<&mut Transform>,
) {
    let t_start = std::time::Instant::now();
    let sim = &sim_res.0;
    let p = &sim.player;
    let dt = dt_step.seconds.clamp(0.0, 0.05);
    let held = battle_rt.begin_draw(sim, dt);
    let eff_dt = if held {
        0.
    } else if dt > 1e-6 {
        dt
    } else {
        BATTLE_MOTION_DT
    };

    let scene_bvh = bvh_cache
        .as_deref()
        .filter(|c| c.scene.bvh.tri_count() > 0)
        .map(|c| &c.scene.bvh);
    let surface = map_sim_foot_surface(p.foot_surface);
    let sampler = SceneGroundSampler::new(sim, scene_bvh, surface, p.on_stairs);

    let hero_pos = Vec3::new(
        super::m(p.x_mm),
        super::resolve_player_render_base_y_m(sim),
        super::m(p.z_mm),
    );
    let hero_speed_mps = (p.vel_x_mm as f32 * 0.001).hypot(p.vel_z_mm as f32 * 0.001);
    let (hero_facing_yaw, hero_yaw_omega) =
        resolve_hero_loco_facing_and_omega(p, smoother.as_deref());

    // Resolve effective hero `CombatStyleState`: under `combat_physics_v2_enabled` (live play &
    // showcases), `p.combat_style_state` is the single source of truth so lingering legacy
    // `action_ticks` timers after `CancelRecovery` NEVER synthesize fake `0.0 dps` `ActiveStrike`
    // telemetry frames (`W16 R2-2 #977`).
    let mut hero_style = p.combat_style_state;
    if hero_unarmed_peaceful_guard_suppressed(sim) {
        hero_style.parry_phase = ParryPhase::None;
    }
    if !sim.combat_physics_v2_enabled
        && !hero_style.strike_phase.is_active()
        && !hero_style.evade_phase.is_active()
        && p.action_ticks > 0
        && p.action_total > 0
    {
        let elapsed = p.action_total.saturating_sub(p.action_ticks);
        let u = (f32::from(elapsed) / f32::from(p.action_total)).clamp(0.0, 1.0);
        hero_style.weapon = sim.player_weapon_family();
        hero_style.strike_phase = if u < 0.24 {
            StrikePhase::Anticipation
        } else if u < 0.56 {
            StrikePhase::ActiveStrike
        } else if u < 0.78 {
            StrikePhase::FollowThrough
        } else {
            StrikePhase::CancelRecovery
        };
        let phase_u = match hero_style.strike_phase {
            StrikePhase::Anticipation => u / 0.24,
            StrikePhase::ActiveStrike => (u - 0.24) / 0.32,
            StrikePhase::FollowThrough => (u - 0.56) / 0.22,
            StrikePhase::CancelRecovery => (u - 0.78) / 0.22,
            StrikePhase::None => 0.0,
        };
        hero_style.strike_progress_bps = (phase_u.clamp(0.0, 1.0) * 10_000.0) as u16;
    }

    let hero_battle_on = hero_battle_motion_active(sim) && combat_style_is_active(&hero_style);
    if hero_battle_on {
        battle_rt.combat_ready_hold_s = kinetic_whip::COMBAT_READY_GUARD_HOLD_S;
        battle_rt.last_combat_weapon = hero_style.weapon;
        if hero_style.evade_phase.is_active() {
            battle_rt.post_evade_settle_s = kinetic_whip::POST_EVADE_GUARD_SETTLE_S;
        } else {
            battle_rt.post_evade_settle_s = (battle_rt.post_evade_settle_s - eff_dt).max(0.0);
        }
    } else {
        battle_rt.combat_ready_hold_s = (battle_rt.combat_ready_hold_s - eff_dt).max(0.0);
        if dt_step.move_requested {
            battle_rt.post_evade_settle_s = 0.0;
        } else {
            battle_rt.post_evade_settle_s = (battle_rt.post_evade_settle_s - eff_dt).max(0.0);
        }
    }

    // Grounded weapon-specific Martial Ready-Guard stance during combat idle pauses (`#1201` Gap #1
    // & `W21-3` unified 4-way post-evade guard):
    // - Holds wide coiled martial guard for `1.65 s` after EVERY strike, parry, AND all 4 directional
    //   evades (`EvadeForward`, `EvadeBack`, `EvadeLeft`, `EvadeRight`), even in peaceful towns where
    //   `combo_timer` just expired (`hero_hand_item == None` while `combat_ready_hold_s > 0`, never
    //   overriding civic hand props like Umbrella/Lantern!).
    // - Immediately releases foot pins on player movement input or walking (`speed * dt > 2 mm`), while
    //   absorbing residual post-evade momentum coast (`!move_requested && post_evade_settle_s > 0`).
    let hero_hand_item = super::resolve_hero_right_hand_item(sim, 0.35, hero_speed_mps, false);
    let ready_guard_posture_ok = !hero_battle_on
        && p.mounted_horse_idx.is_none()
        && p.active_activity == jianghu_core::ActivityKind::None
        && p.ultimate_iframe_ticks == 0
        && !sim.deck.charging
        && p.vel_y_mm.abs() <= 240;
    let in_post_evade_coast =
        !dt_step.move_requested && battle_rt.post_evade_settle_s > 0.0 && hero_speed_mps <= 1.65;
    let ready_guard_weapon_ok = hero_hand_item == super::HeroRightHandItem::Weapon
        || (hero_hand_item == super::HeroRightHandItem::None
            && battle_rt.combat_ready_hold_s > 0.0);
    let ready_guard_still_ok = (hero_speed_mps * BATTLE_MOTION_DT <= 0.002
        && hero_yaw_omega.abs() < 0.35)
        || (in_post_evade_coast && hero_yaw_omega.abs() < 2.4);
    let hero_ready_guard_on = ready_guard_posture_ok
        && ready_guard_weapon_ok
        && ready_guard_still_ok
        && (battle_rt.combat_ready_hold_s > 0.0 || p.combo_timer > 0);

    // `W21-3` Cadence-Coupled Armed-Run Carriage (`battle 18.3–19.6s, 23.6–24.8s`):
    // When running (`>= 1.45 m/s`) with a drawn weapon outside active strikes/evades/parries,
    // drive stride-phase-coupled weapon arms directly on top of `loco_sota`'s athletic running
    // legs/spine and clear `grip::Hand::draw` so `actors/grip.rs` cannot freeze the arm diagonally!
    let hero_armed_run_on = ready_guard_posture_ok
        && !hero_ready_guard_on
        && hero_hand_item == super::HeroRightHandItem::Weapon
        && hero_speed_mps >= kinetic_whip::ARMED_RUN_MIN_SPEED_MPS;

    // Sample live main-hand weapon socket transform (exact forged `grip::socket` or legacy socket)
    // so `R_Hand` socket inversion aligns the rendered 3D blade to `0°` skew!
    let live_hero_socket = hero_weapons
        .iter()
        .find(|(_, wv, vis)| {
            !wv.offhand && **vis == Visibility::Visible && wv.class == sim.hero_build.weapon_class
        })
        .and_then(|(ent, _, _)| tfs.get(ent).ok().copied());
    battle_rt.hero_solver.live_main_socket = live_hero_socket;

    let mut hero_metrics = BattleStepMetrics {
        blade_tip_ang_vel_dps: 0.0,
        max_joint_pop_deg: loco_rt.controller.last_sample.max_joint_pop_deg,
        foot_ground_gap_mm: loco_rt.latest_foot_gap_m * 1_000.0,
        upper_body_only: true,
        static_scissor_lock: false,
        emitted_blade_dir: battle_rt.hero_world_blade_dir,
        pelvis_yaw_deg: loco_rt.controller.last_sample.pelvis_yaw_deg,
        thorax_yaw_deg: loco_rt.controller.last_sample.thorax_yaw_deg,
        l_knee_deg: loco_rt.controller.last_sample.l_knee_deg,
        r_knee_deg: loco_rt.controller.last_sample.r_knee_deg,
        elbow_flex_deg: loco_rt.controller.last_sample.sprint_elbow_flex_deg,
        lunge_disp_m: 0.0,
        rom: kinetic_whip::measure_w24_battle_rom(
            &loco_rt.controller.last_pose,
            &battle_rt.hero_solver.spec,
        ),
    };

    let mut active_count = 0usize;

    // 1. Hero Universal `BattleMotionGraph` Solve (Active Combat, Martial Ready-Guard, OR Armed-Run Carriage)!
    if hero_battle_on || hero_ready_guard_on || hero_armed_run_on {
        active_count += 1;
        let base_pose_opt = Some(&loco_rt.controller.last_pose);
        let (emitted_pose, metrics) = if hero_battle_on {
            battle_rt.hero_solver.step_with_speed(
                &hero_style,
                hero_pos,
                hero_facing_yaw,
                eff_dt,
                hero_speed_mps,
                base_pose_opt,
                &sampler,
            )
        } else if hero_ready_guard_on {
            let ready_weapon = if hero_hand_item == super::HeroRightHandItem::Weapon {
                if sim.player_weapon_family() != WeaponFamily::Unarmed {
                    sim.player_weapon_family()
                } else {
                    battle_rt.last_combat_weapon
                }
            } else {
                // Weapon sheathed on back in peaceful settlement right after an evade: hold the
                // same wide coiled martial stance with authentic open-hand guard (no phantom blade!).
                WeaponFamily::Unarmed
            };
            let release_pins = hero_speed_mps * BATTLE_MOTION_DT > 0.002;
            let close_npc = has_close_npc_in_front_arc(sim, hero_facing_yaw, 1.85);
            battle_rt.hero_solver.step_ready_guard_with_safety(
                ready_weapon,
                hero_pos,
                hero_facing_yaw,
                eff_dt,
                base_pose_opt,
                &sampler,
                release_pins,
                close_npc,
            )
        } else {
            let run_weapon = sim.player_weapon_family();
            let gait_phase = loco_rt.controller.gait.gait_phase;
            battle_rt.hero_solver.step_armed_run_carriage_with_turn(
                run_weapon,
                hero_speed_mps,
                gait_phase,
                hero_yaw_omega,
                eff_dt,
                &loco_rt.controller.last_pose,
            )
        };
        // Carry the actual released pose, including the whip, ready guard, and armed-run arms.
        loco_rt.controller.accept_battle_pose(emitted_pose);
        hero_metrics = metrics;
        if metrics.upper_body_only && loco_rt.active_loco_sota {
            hero_metrics.foot_ground_gap_mm = loco_rt.latest_foot_gap_m * 1_000.0;
        }
        battle_rt.hero_world_blade_dir = metrics.emitted_blade_dir;
        if !hero_armed_run_on {
            loco_rt.latest_foot_gap_m = hero_metrics.foot_ground_gap_mm * 0.001;
        }

        // Clear weapon `grip::Hand::draw` while `BattleMotionGraph` owns the Hero's armed combat,
        // martial ready-guard, or cadence-coupled armed-run pose so downstream `sleeves::fit` never
        // overwrites our socket-aligned arms back into a frozen diagonal stick! (Leaves Umbrella/Lantern untouched!)
        for mut hand in &mut grip_hands {
            if hand
                .draw
                .is_some_and(|d| matches!(d.held, Some(super::grip::Held::Weapon(_))))
            {
                hand.draw = None;
            }
        }

        if let Ok(rig_root) = hero_rigs.single()
            && battle_rt.bind_hero_bones_if_needed(rig_root, &kids, &names)
        {
            let hm08 = battle_rt.hero_solver.current_hm08_pose();
            if hero_armed_run_on {
                BattleMotionRuntime::apply_hm08_arms_only(&battle_rt.hero_bones, &hm08, &mut tfs);
            } else {
                let keep_loco_lower = metrics.upper_body_only && loco_rt.active_loco_sota;
                let include_hips_twist = keep_loco_lower && hero_style.strike_phase.is_active();
                BattleMotionRuntime::apply_hm08_bones(
                    &battle_rt.hero_bones,
                    &hm08,
                    keep_loco_lower,
                    include_hips_twist,
                    &mut tfs,
                );
            }
            // Tell `plant_lake_feet` that `loco_sota`/`BattleMotionGraph` owns the 25-bone pose
            // cleanly this frame so legacy Euler `HeroBoneJoint` cannot overwrite it!
            loco_rt.active_loco_sota = true;
        }

        // Only overlay the pose sampled on this step. Full-body actions
        // and streaming holds can leave just a ground reading on the bus.
        if let Some(ref mut lt) = loco_tel
            && let Some(crate::loco_sota::telemetry::HeroTelemetry::Pose(latest)) =
                lt.latest_hero.as_mut()
            && latest.tick == sim.tick
        {
            if hero_armed_run_on {
                // Armed-run carriage preserves `loco_sota`'s athletic legs, hips & thorax
                // counter-twist verbatim; update only arm elbow flexion & joint-pop bound.
                latest.sprint_elbow_flex_deg = hero_metrics.elbow_flex_deg;
                latest.max_joint_pop_deg =
                    latest.max_joint_pop_deg.max(hero_metrics.max_joint_pop_deg);
            } else {
                latest.speed_mps = hero_speed_mps;
                latest.pelvis_yaw_deg = hero_metrics.pelvis_yaw_deg;
                latest.thorax_yaw_deg = hero_metrics.thorax_yaw_deg;
                latest.l_knee_deg = hero_metrics.l_knee_deg;
                latest.r_knee_deg = hero_metrics.r_knee_deg;
                latest.sprint_elbow_flex_deg = hero_metrics.elbow_flex_deg;
                latest.wrist_whip_deg = hero_metrics.rom.wrist_whip_deg;
                latest.max_joint_pop_deg = hero_metrics.max_joint_pop_deg;
                latest.foot_ground_gap_mm = hero_metrics.foot_ground_gap_mm;
            }
        }

        battle_rt.hero_active_last_frame = true;
    } else {
        if battle_rt.hero_active_last_frame {
            battle_rt.hero_solver.active_last_frame = false;
            battle_rt.hero_solver.has_prev_blade = false;
            battle_rt.hero_solver.last_metrics = BattleStepMetrics::default();
            battle_rt.hero_solver.vib_phase = 0.;
            battle_rt.hero_solver.foot_pins.reset();
            battle_rt.hero_solver.prev_root_pos = None;
            battle_rt.hero_solver.hitstop_frozen_t_sec = None;
            battle_rt.hero_solver.prev_strike_active = false;
            battle_rt.hero_active_last_frame = false;
        }
        // Keep `hero_solver` seeded with `loco_sota`'s live pose for instant C1 combat entry!
        battle_rt.hero_solver.last_pose = loco_rt.controller.last_pose.clone();
    }

    // 2. Nearby Active NPCs, Companions & Wuxia Legend Bosses (`<= 28 m` strict culling!).
    let mut best_target_react = HitReactKind::None;
    let mut best_target_dist_sq = ACTIVE_COMBATANT_RADIUS_SQ;
    let mut best_boss_dist_sq = ACTIVE_COMBATANT_RADIUS_SQ;
    let mut best_boss_rom: Option<(f32, f32, f32, f32)> = None;
    let mut frozen_apose_boss_anomaly = false;
    owned_npc_roots.clear();

    for (rig_ent, rig, boss_tag, outer_tag, mt_tag) in &npc_rigs {
        if let Some(boss) = boss_tag {
            let b = &sim.wuxia_gauntlet.bosses[boss.idx];
            if !b.engaged && b.hp > 0 {
                continue;
            }
            let bx = super::m(b.x_mm);
            let bz = super::m(b.z_mm);
            let dist_sq = (bx - hero_pos.x).powi(2) + (bz - hero_pos.z).powi(2);
            if dist_sq > ACTIVE_COMBATANT_RADIUS_SQ {
                continue;
            }
            let is_portrait =
                b.hp > 0 && b.attack_cd_ticks >= crate::showcase::BOSS_PORTRAIT_POSE_CD_THRESHOLD;
            let boss_style = resolve_legend_boss_combat_style(sim, boss.idx);
            let boss_mode = if is_portrait {
                BossMotionMode::PortraitContrapposto
            } else {
                resolve_boss_motion_mode(
                    b.engaged,
                    b.hp,
                    b.hit_flash,
                    b.stagger_ticks,
                    b.deathblow_window_ticks,
                    b.active_windup_ticks,
                    &b.domain,
                )
            };
            let boss_actor_id = BOSS_ACTOR_LEGEND - boss.idx as i32;
            let boss_yaw = super::sim_yaw_rad(b.yaw_u16) + FRAC_PI_2;
            let boss_pos = Vec3::new(bx, super::m(b.elevation_mm), bz);
            let boss_ground = OuterPlazaGroundSampler {
                inner: &sampler,
                fallback_y: boss_pos.y,
            };

            if (boss_style.hit_react.is_active() || boss_style.hit_react.is_collapse_fall())
                && dist_sq <= best_target_dist_sq
            {
                best_target_react = boss_style.hit_react.kind;
                best_target_dist_sq = dist_sq;
            }

            let slot = battle_rt.get_or_alloc_npc_slot(
                rig_ent,
                boss_actor_id,
                sim.tick,
                rig.archetype.max(3),
            );
            slot.bind_if_needed(&kids, &names);
            let wc = super::boss_weapon_class_from_family(boss_style.weapon);
            slot.solver.live_main_socket = Some(super::boss_weapon_hand_socket_transform(wc, 1.0));
            let (_, b_metrics) = slot.solver.step_boss(
                &boss_style,
                boss_mode,
                boss_pos,
                boss_yaw,
                eff_dt,
                &boss_ground,
            );
            if dist_sq <= best_boss_dist_sq {
                best_boss_dist_sq = dist_sq;
                best_boss_rom = Some((
                    b_metrics.thorax_yaw_deg.abs(),
                    b_metrics.rom.pelvis_drop_m,
                    b_metrics.rom.shoulder_exc_deg,
                    b_metrics.l_knee_deg.max(b_metrics.r_knee_deg),
                ));
            }
            if slot.bones_bound {
                let hm08 = slot.solver.current_hm08_pose();
                // Wave-24: Unlock full-body ROM (`upper_only = false`, `include_hips_twist = true`)
                // across ALL 8 Wuxia Legend Bosses!
                BattleMotionRuntime::apply_hm08_bones(&slot.bones, &hm08, false, true, &mut tfs);
                owned_npc_roots.push(rig_ent);
            } else if b.hit_flash > 0 {
                // Rig not yet spawned/bound during a hit flash — never false-report A-pose.
                frozen_apose_boss_anomaly = false;
            }
            active_count += 1;
            continue;
        }

        // Wave-23/24/25 (`P2-1`): All 10 Outer Regional Frontier Bosses (`R22–R31`) driven live
        // full-body through `BattleMotionGraph` whenever engaged, active, or in-region, with
        // `OuterPlazaGroundSampler` preserving elevated regional plazas (`3.2 m` Cangzhou, `8.4 m` Wuchang)!
        if let Some(outer) = outer_tag {
            let Some(ob) = sim.outer_bosses_crypts.bosses.get(outer.idx) else {
                continue;
            };
            let is_active = sim.outer_bosses_crypts.active_boss_idx == Some(ob.idx);
            let in_region = sim.active_region == ob.region;
            if ob.defeated || (!ob.engaged && !is_active && !in_region && ob.hp > 0) {
                continue;
            }
            let bx = super::m(ob.x_mm);
            let bz = super::m(ob.z_mm);
            let dist_sq = (bx - hero_pos.x).powi(2) + (bz - hero_pos.z).powi(2);
            if dist_sq > ACTIVE_COMBATANT_RADIUS_SQ {
                continue;
            }
            let boss_style = resolve_outer_boss_combat_style(sim, outer.idx);
            let boss_mode = resolve_boss_motion_mode(
                ob.engaged || is_active || in_region,
                if ob.defeated { 0 } else { ob.hp },
                0,
                0,
                0,
                ob.windup_ticks,
                &ob.domain,
            );
            let boss_actor_id = BOSS_ACTOR_LEGEND - 100 - outer.idx as i32;
            let boss_yaw = (hero_pos.x - bx).atan2(hero_pos.z - bz) + FRAC_PI_2;
            let boss_pos = Vec3::new(bx, super::m(ob.elev_mm), bz);
            let outer_ground = OuterPlazaGroundSampler {
                inner: &sampler,
                fallback_y: boss_pos.y,
            };

            if (boss_style.hit_react.is_active() || boss_style.hit_react.is_collapse_fall())
                && dist_sq <= best_target_dist_sq
            {
                best_target_react = boss_style.hit_react.kind;
                best_target_dist_sq = dist_sq;
            }

            let slot = battle_rt.get_or_alloc_npc_slot(
                rig_ent,
                boss_actor_id,
                sim.tick,
                rig.archetype.max(3),
            );
            slot.bind_if_needed(&kids, &names);
            let wc = super::boss_weapon_class_from_family(boss_style.weapon);
            slot.solver.live_main_socket = Some(super::boss_weapon_hand_socket_transform(wc, 1.0));
            let (_, b_metrics) = slot.solver.step_boss(
                &boss_style,
                boss_mode,
                boss_pos,
                boss_yaw,
                eff_dt,
                &outer_ground,
            );
            if dist_sq <= best_boss_dist_sq {
                best_boss_dist_sq = dist_sq;
                best_boss_rom = Some((
                    b_metrics.thorax_yaw_deg.abs(),
                    b_metrics.rom.pelvis_drop_m,
                    b_metrics.rom.shoulder_exc_deg,
                    b_metrics.l_knee_deg.max(b_metrics.r_knee_deg),
                ));
            }
            if slot.bones_bound {
                let hm08 = slot.solver.current_hm08_pose();
                // Wave-24: Unlock full-body ROM across ALL 10 Outer Frontier Bosses!
                BattleMotionRuntime::apply_hm08_bones(&slot.bones, &hm08, false, true, &mut tfs);
                owned_npc_roots.push(rig_ent);
            }
            active_count += 1;
            continue;
        }

        // Wave-23/24: All 3 Sacred Mountain Grandmasters (`Huashan`, `Emei`, `Shaolin`)
        // driven live full-body through `BattleMotionGraph` via `mb.domain.choreo`!
        if let Some(mt) = mt_tag {
            let Some(mb) = sim.mountain_trials.bosses.get(mt.idx) else {
                continue;
            };
            let is_portrait =
                mb.hp > 0 && mb.attack_cd_ticks >= crate::showcase::BOSS_PORTRAIT_POSE_CD_THRESHOLD;
            if !mb.sparring_active && !is_portrait && mb.hp > 0 {
                continue;
            }
            let bx = super::m(mb.x_mm);
            let bz = super::m(mb.z_mm);
            let dist_sq = (bx - hero_pos.x).powi(2) + (bz - hero_pos.z).powi(2);
            if dist_sq > ACTIVE_COMBATANT_RADIUS_SQ {
                continue;
            }
            let boss_style = resolve_mountain_boss_combat_style(sim, mt.idx);
            let mt_windup = if mb.cast_anim_ticks > 0 {
                u16::from(mb.cast_anim_ticks)
            } else if mb.sparring_active && mb.attack_cd_ticks <= 16 {
                mb.attack_cd_ticks
            } else {
                0
            };
            let boss_mode = if is_portrait {
                BossMotionMode::PortraitContrapposto
            } else {
                resolve_boss_motion_mode(
                    mb.sparring_active,
                    mb.hp,
                    mb.hit_flash_ticks,
                    mb.stagger_ticks,
                    0,
                    mt_windup,
                    &mb.domain,
                )
            };
            let boss_actor_id = BOSS_ACTOR_LEGEND - 200 - mt.idx as i32;
            let boss_yaw = super::sim_yaw_rad(mb.yaw_u16) + FRAC_PI_2;
            let boss_pos = Vec3::new(bx, super::m(mb.elevation_mm), bz);
            let mt_ground = OuterPlazaGroundSampler {
                inner: &sampler,
                fallback_y: boss_pos.y,
            };

            if (boss_style.hit_react.is_active() || boss_style.hit_react.is_collapse_fall())
                && dist_sq <= best_target_dist_sq
            {
                best_target_react = boss_style.hit_react.kind;
                best_target_dist_sq = dist_sq;
            }

            let slot = battle_rt.get_or_alloc_npc_slot(
                rig_ent,
                boss_actor_id,
                sim.tick,
                rig.archetype.max(3),
            );
            slot.bind_if_needed(&kids, &names);
            let wc = super::boss_weapon_class_from_family(boss_style.weapon);
            slot.solver.live_main_socket = Some(super::boss_weapon_hand_socket_transform(wc, 1.0));
            let (_, b_metrics) = slot.solver.step_boss(
                &boss_style,
                boss_mode,
                boss_pos,
                boss_yaw,
                eff_dt,
                &mt_ground,
            );
            if dist_sq <= best_boss_dist_sq {
                best_boss_dist_sq = dist_sq;
                best_boss_rom = Some((
                    b_metrics.thorax_yaw_deg.abs(),
                    b_metrics.rom.pelvis_drop_m,
                    b_metrics.rom.shoulder_exc_deg,
                    b_metrics.l_knee_deg.max(b_metrics.r_knee_deg),
                ));
            }
            if slot.bones_bound {
                let hm08 = slot.solver.current_hm08_pose();
                // Wave-24: Unlock full-body ROM across ALL 3 Sacred Mountain Grandmasters!
                BattleMotionRuntime::apply_hm08_bones(&slot.bones, &hm08, false, true, &mut tfs);
                owned_npc_roots.push(rig_ent);
            }
            active_count += 1;
            continue;
        }

        // Tier-0 HM08 NPC / Bandit / Guard within `<= 28 m`!
        let idx = rig.sim_idx;
        if idx >= sim.agents.tier0_count {
            continue;
        }
        let nx = super::m(sim.agents.rel_x_mm[idx]);
        let nz = super::m(sim.agents.rel_z_mm[idx]);
        let dist_sq = (nx - hero_pos.x).powi(2) + (nz - hero_pos.z).powi(2);
        if dist_sq > ACTIVE_COMBATANT_RADIUS_SQ {
            continue;
        }
        let sim_style = sim.combat_style_for_agent(idx);
        let dead = sim.agents.ai_state[idx] == super::AI_DEAD
            || sim.agents.anim_state[idx] == super::ANIM_DEAD;
        let attacking = !dead
            && (sim.agents.anim_state[idx] == super::ANIM_ATTACK
                || sim.agents.attack_windup[idx] > 0);
        let hit_react_live =
            sim_style.is_some_and(|s| s.hit_react.is_active() || s.hit_react.is_collapse_fall());
        let style_active = sim_style.is_some_and(|s| combat_style_is_active(&s));
        if !style_active && !attacking && !hit_react_live && sim.agents.hit_flash[idx] == 0 {
            continue;
        }

        let mut npc_style = sim_style.unwrap_or_else(|| {
            let wf = match rig.archetype {
                4 => WeaponFamily::Dadao,
                3 => WeaponFamily::Jian,
                1 => WeaponFamily::Tieshan,
                _ => WeaponFamily::Unarmed,
            };
            CombatStyleState::new(wf)
        });
        if !npc_style.hit_react.is_active() && !npc_style.hit_react.is_collapse_fall() {
            if dead {
                npc_style.apply_hit_react(
                    HitReactKind::CollapseFall,
                    sim.agents.yaw_u16[idx],
                    2_600,
                    8_500,
                );
            } else if sim.agents.stun_ticks[idx] > 0 {
                npc_style.apply_hit_react(
                    HitReactKind::Stagger,
                    sim.agents.yaw_u16[idx],
                    1_800,
                    6_800,
                );
            } else if sim.agents.hit_flash[idx] > 0 {
                npc_style.apply_hit_react(
                    HitReactKind::Flinch,
                    sim.agents.yaw_u16[idx],
                    1_200,
                    4_800,
                );
            }
        }
        if !dead && attacking && !npc_style.strike_phase.is_active() {
            let w = sim.agents.attack_windup[idx];
            if w > 0 {
                npc_style.strike_phase = StrikePhase::Anticipation;
                npc_style.strike_progress_bps =
                    (((16u16.saturating_sub(u16::from(w.min(16)))) as f32 / 16.0) * 10_000.0)
                        as u16;
            } else {
                npc_style.strike_phase = StrikePhase::ActiveStrike;
                npc_style.strike_progress_bps =
                    ((f32::from(sim.agents.anim_phase[idx]) / 65_536.0) * 10_000.0) as u16;
            }
        }

        if (npc_style.hit_react.is_active() || npc_style.hit_react.is_collapse_fall())
            && dist_sq <= best_target_dist_sq
        {
            best_target_react = npc_style.hit_react.kind;
            best_target_dist_sq = dist_sq;
        }

        let npc_yaw = super::sim_yaw_rad(sim.agents.yaw_u16[idx]) + FRAC_PI_2;
        let npc_pos = Vec3::new(nx, super::resolve_npc_render_y_m(sim, idx), nz);
        let slot = battle_rt.get_or_alloc_npc_slot(rig_ent, idx as i32, sim.tick, rig.archetype);
        slot.bind_if_needed(&kids, &names);
        // Reset stale combat foot pins if the NPC was displaced > 0.35 m by sim physics (`P2-3`).
        if slot
            .solver
            .prev_root_pos
            .is_some_and(|prev| prev.xz().distance_squared(npc_pos.xz()) > 0.35 * 0.35)
        {
            slot.solver.foot_pins.reset();
        }
        let (_, _) = slot
            .solver
            .step(&npc_style, npc_pos, npc_yaw, eff_dt, None, &sampler);
        if slot.bones_bound {
            let hm08 = slot.solver.current_hm08_pose();
            // Wave-25 Pass-2 (`P2-3`): When an NPC is slain (`AI_DEAD`), `sync_npcs_and_projectiles`
            // already smoothly tilts `NpcRoot` supine via `CollapseTracker`; keep lower-body legs
            // untouched (`upper_body_only = true`) so slain bandits lie flat cleanly instead of
            // buckling knee-deep into solid flagstones!
            let upper_only_npc = dead;
            BattleMotionRuntime::apply_hm08_bones(
                &slot.bones,
                &hm08,
                upper_only_npc,
                !upper_only_npc,
                &mut tfs,
            );
            if !upper_only_npc {
                owned_npc_roots.push(rig_ent);
            }
        }
        active_count += 1;
    }

    // Coordinate `LakeFeet` ownership strictly for `npc_rigs` (leaving Hero & Companions untouched!)
    // so `plant_lake_feet` never double-drops `Hips` on top of `BattleMotionGraph` (`P2-3`).
    for mut feet in &mut lake_feet_q {
        let root = feet.root();
        if !feet.is_hero() && npc_rigs.contains(root) {
            feet.set_companion_loco_owned(owned_npc_roots.contains(&root));
        }
    }

    // Reaction streaks and telemetry count samples, not idle render passes.
    if held {
        return;
    }

    // Also scan `SimWorld::combatant_styles` in headless tests (when no NPC rig entities are spawned)
    // so `target_hit_react` & `target_hit_react_frames` are always accurately observed!
    if best_target_react == HitReactKind::None {
        if let Some(bs) = sim.combat_style_for_boss(BOSS_ACTOR_LEGEND)
            && (bs.hit_react.is_active() || bs.hit_react.is_collapse_fall())
        {
            best_target_react = bs.hit_react.kind;
        } else {
            let limit = sim.agents.tier0_count.min(256);
            for i in 0..limit {
                let dx = super::m(sim.agents.rel_x_mm[i] - p.x_mm);
                let dz = super::m(sim.agents.rel_z_mm[i] - p.z_mm);
                if dx * dx + dz * dz > ACTIVE_COMBATANT_RADIUS_SQ {
                    continue;
                }
                if let Some(ns) = sim.combat_style_for_agent(i)
                    && (ns.hit_react.is_active() || ns.hit_react.is_collapse_fall())
                {
                    best_target_react = ns.hit_react.kind;
                    break;
                }
            }
        }
    }

    if best_target_react != HitReactKind::None {
        battle_rt.target_react_frames = battle_rt.target_react_frames.saturating_add(1);
    } else {
        battle_rt.target_react_frames = 0;
    }

    battle_rt.active_combatant_count = active_count;
    battle_rt.last_step_us = t_start.elapsed().as_secs_f64() as f32 * 1_000_000.0;

    // 3. Publish live non-tautological telemetry into `BattleTelemetryBus`!
    if let Some(ref mut bus) = battle_tel {
        let hitstop_ticks = u16::from(sim.hitstop_ticks.max(hero_style.hitstop_ticks));
        let evade_active = hero_style.evade_phase.is_active();
        bus.record_motion_sample(
            weapon_family_token(hero_style.weapon),
            strike_phase_token(hero_style.strike_phase),
            evade_dir_token(hero_style.evade_dir, evade_active),
            evade_phase_token(hero_style.evade_phase),
            parry_phase_token(hero_style.parry_phase),
            hero_metrics.static_scissor_lock,
            hero_metrics.blade_tip_ang_vel_dps,
            hitstop_ticks,
            hit_react_token(best_target_react),
            battle_rt.target_react_frames,
            hero_metrics.max_joint_pop_deg,
            hero_metrics.foot_ground_gap_mm,
        );
        bus.record_post_combat_pose(
            hero_metrics.pelvis_yaw_deg,
            hero_metrics.thorax_yaw_deg,
            hero_metrics.lunge_disp_m,
            hero_metrics.elbow_flex_deg,
        );
        bus.record_w24_rom_sample(hero_metrics.rom);
        if let Some((
            boss_spine_twist_deg,
            boss_pelvis_drop_m,
            boss_shoulder_exc_deg,
            boss_knee_flex_deg,
        )) = best_boss_rom
        {
            bus.record_w24_boss_rom(
                boss_spine_twist_deg,
                boss_pelvis_drop_m,
                boss_shoulder_exc_deg,
                boss_knee_flex_deg,
            );
        }
        if frozen_apose_boss_anomaly {
            bus.record_anomaly(false, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loco_sota::{
        FlatGroundSampler, LocoInput, LocoIntent, LocoSotaController, MotionDatabase,
        SlopedBridgeSampler,
    };

    #[test]
    fn w16_all_seven_weapon_families_hit_4phase_and_exceed_450_dps_with_hitstop_vibration() {
        let flat = FlatGroundSampler::default();
        for family in WeaponFamily::ALL {
            let mut solver = CombatantBattleSolver::default();
            let mut st = CombatStyleState::new(family);
            let mut peak_dps = 0.0_f32;
            let mut saw_phases = [false; 4];

            let bones = [LocoBoneId::Chest, LocoBoneId::Neck, LocoBoneId::Head];
            let bind = bones.map(|id| solver.spec.bone(id).unwrap().rest_char_rot.inverse());
            let mut last_look: Option<Quat> = None;

            // Exercise Light1, Heavy, and Lunge across every weapon family.
            for beat in [
                CombatBeatKind::Light1,
                CombatBeatKind::Heavy,
                CombatBeatKind::Lunge,
            ] {
                st.start_strike(family, beat, 0);
                let total = st.strike_total_ticks;
                for tick in 0..total {
                    match st.strike_phase {
                        StrikePhase::Anticipation => saw_phases[0] = true,
                        StrikePhase::ActiveStrike => saw_phases[1] = true,
                        StrikePhase::FollowThrough => saw_phases[2] = true,
                        StrikePhase::CancelRecovery => saw_phases[3] = true,
                        StrikePhase::None => {}
                    }
                    let (pose, m) =
                        solver.step(&st, Vec3::ZERO, 0.0, BATTLE_MOTION_DT, None, &flat);
                    // Adjacent world-space slew limits can allow opposite
                    // turns to add up to a much larger local neck snap.
                    let [chest, neck, face] = std::array::from_fn(|i| {
                        (pose.bone_world_rot[bones[i].idx()] * bind[i]).normalize()
                    });
                    let look = (chest.inverse() * face).normalize();
                    let step = last_look
                        .replace(look)
                        .map_or(0., |q| q.angle_between(look));
                    assert!(
                        step.to_degrees() <= 45.,
                        "{family:?}/{beat:?} tick {tick} head step {}",
                        step.to_degrees()
                    );
                    assert!(
                        chest.angle_between(neck).to_degrees() < 50.
                            && neck.angle_between(face).to_degrees() < 55.,
                        "{family:?}/{beat:?} unshared turn at {tick}"
                    );
                    assert!(
                        face.angle_between(pose.root_rot).to_degrees() < 12.,
                        "{family:?}/{beat:?} lost the forward target at {tick}"
                    );
                    if st.strike_phase == StrikePhase::ActiveStrike {
                        peak_dps = peak_dps.max(m.blade_tip_ang_vel_dps);
                    }
                    assert!(
                        m.max_joint_pop_deg <= 45.0,
                        "{family:?}/{beat:?} tick {tick} pop {:.2}° exceeded 45°",
                        m.max_joint_pop_deg
                    );
                    assert!(
                        m.foot_ground_gap_mm < 5.0,
                        "{family:?}/{beat:?} foot gap {:.2} mm >= 5 mm",
                        m.foot_ground_gap_mm
                    );
                    let _ = st.step_tick();
                }
            }
            assert_eq!(
                saw_phases, [true; 4],
                "{family:?} must visit all 4 StrikePhases"
            );
            assert!(
                peak_dps >= 450.0,
                "{family:?} peak blade-tip angular velocity {peak_dps:.1} dps must be >= 450 dps"
            );

            // Verify hitstop micro-vibration produces measurable non-zero high-frequency tremor!
            st.start_strike(family, CombatBeatKind::Heavy, 0);
            st.strike_phase = StrikePhase::ActiveStrike;
            st.strike_progress_bps = 5_000;
            st.trigger_strike_hitstop(3, 14);
            let f_a = eval_strike_kinematics(&st, 0.5);
            let f_b = eval_strike_kinematics(&st, 0.5 + PI);
            assert!(
                (f_a.r_hand_char - f_b.r_hand_char).length() >= 0.010,
                "{family:?} hitstop micro-vibration must visibly oscillate the struck hand"
            );
        }
    }

    #[test]
    fn w16_4way_3phase_directional_evades_are_distinct_dynamic_and_zero_static_scissor() {
        let bridge = SlopedBridgeSampler::rainbow_bridge_29_1_deg();
        let dirs = [
            (0u16, EvadeDirection::Forward),
            (16_384u16, EvadeDirection::Right),
            (32_768u16, EvadeDirection::Backward),
            (49_152u16, EvadeDirection::Left),
        ];
        let mut glide_chest = [Vec3::ZERO; 4];
        let mut glide_pelvis_y = [0.0_f32; 4];

        for (i, &(dash_yaw, expected_dir)) in dirs.iter().enumerate() {
            let mut solver = CombatantBattleSolver::default();
            let mut st = CombatStyleState::new(WeaponFamily::Jian);
            let total = st.start_evade(WeaponFamily::Jian, dash_yaw, 0);
            assert_eq!(st.evade_dir, expected_dir);

            let mut saw_launch = false;
            let mut saw_glide = false;
            let mut saw_brake = false;
            let mut glide_feet_min_z = f32::INFINITY;
            let mut glide_feet_max_z = f32::NEG_INFINITY;

            for t in 0..total {
                let z = 2.0 + t as f32 * 0.12;
                let y = bridge.sample_ground(0.0, z, 0.0).height_y;
                let frame = eval_evade_kinematics(&st);
                assert!(!frame.static_scissor_lock);
                match st.evade_phase {
                    EvadePhase::Launch => saw_launch = true,
                    EvadePhase::Glide => {
                        saw_glide = true;
                        glide_chest[i] = frame.chest_euler;
                        glide_pelvis_y[i] = glide_pelvis_y[i].min(frame.pelvis_offset_char.y);
                        glide_feet_min_z = glide_feet_min_z.min(frame.l_foot_char.z);
                        glide_feet_max_z = glide_feet_max_z.max(frame.l_foot_char.z);
                    }
                    EvadePhase::BrakeSettle => saw_brake = true,
                    EvadePhase::None => {}
                }
                let (_, m) = solver.step(
                    &st,
                    Vec3::new(0.0, y, z),
                    0.0,
                    BATTLE_MOTION_DT,
                    None,
                    &bridge,
                );
                assert!(!m.static_scissor_lock);
                assert!(
                    m.max_joint_pop_deg <= 45.0,
                    "{expected_dir:?} tick {t} pop {:.2}° > 45°",
                    m.max_joint_pop_deg
                );
                assert!(
                    m.foot_ground_gap_mm < 5.0,
                    "{expected_dir:?} on 29.1° bridge gap {:.2} mm >= 5 mm",
                    m.foot_ground_gap_mm
                );
                let _ = st.step_tick();
            }
            assert!(saw_launch && saw_glide && saw_brake);
            assert!(
                glide_pelvis_y[i] <= -0.14 && glide_pelvis_y[i] >= -0.32,
                "{expected_dir:?} athletic evade crouch {:.3} m must sit in -0.14..-0.32 m",
                glide_pelvis_y[i]
            );
        }

        // Forward pitches forward (+X), Backward leans back (-X >= 18°), Left/Right bank >= 18°!
        assert!(glide_chest[0].x > 0.35, "Forward evade must pitch forward");
        assert!(
            glide_chest[2].x <= -0.31,
            "Backward evade must counter-lean back >= 18° (got {:.3} rad)",
            glide_chest[2].x
        );
        assert!(
            glide_chest[3].z <= -0.31,
            "Left evade must bank left >= 18° (got {:.3} rad)",
            glide_chest[3].z
        );
        assert!(
            glide_chest[1].z >= 0.31,
            "Right evade must bank right >= 18° (got {:.3} rad)",
            glide_chest[1].z
        );
    }

    #[test]
    fn w16_npc_and_boss_hit_reacts_and_collapse_fall_span_at_least_22_ticks_with_zero_snap() {
        let mut rt = BattleMotionRuntime::default();
        let mut prev_pitch = 0.0_f32;
        let mut max_pitch_step = 0.0_f32;
        let mut sim_hit = HitReactImpulse::new(HitReactKind::CollapseFall, 8_192, 4_200, 9_000);
        assert!(sim_hit.total_ticks >= 22);

        let mut frame_count = 0u32;
        for tick in 1..=u64::from(sim_hit.total_ticks) {
            let p = rt.sample_collapse_pose(7, tick, Some(sim_hit), 0.0);
            let step = (p.pitch_rad - prev_pitch).abs();
            max_pitch_step = max_pitch_step.max(step);
            prev_pitch = p.pitch_rad;
            frame_count += 1;
            let _ = sim_hit.step_tick();
        }
        assert!(frame_count >= 22);
        assert!(
            max_pitch_step < 0.20,
            "CollapseFall must topple smoothly (max step {max_pitch_step:.3} rad/tick, ZERO 1-frame 1.48 rad snap!)"
        );
        assert!(
            prev_pitch > 1.35,
            "CollapseFall must finish settled on the ground (final pitch {prev_pitch:.2} rad)"
        );

        // Verify Wuxia Legend Boss never stands in frozen A-pose when engaged or struck.
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        sim.wuxia_gauntlet.bosses[0].engaged = true;
        sim.wuxia_gauntlet.bosses[0].hp = 500;
        let ready_st = resolve_legend_boss_combat_style(&sim, 0);
        assert_eq!(ready_st.parry_phase, ParryPhase::GuardRaise);

        sim.wuxia_gauntlet.bosses[0].hit_flash = 6;
        let hit_st = resolve_legend_boss_combat_style(&sim, 0);
        assert_eq!(hit_st.hit_react.kind, HitReactKind::Flinch);
        let kf = evaluate_combatant_kinematics(&hit_st, 0.0, 0.0);
        assert!(
            kf.chest_euler.length() > 0.05,
            "Struck Legend Boss must visibly recoil (zero frozen A-pose)"
        );
    }

    #[test]
    fn render_holds_reapply_the_same_hitstop_and_reaction_without_advancing() {
        use crate::actors::{Hm08NpcRig, PlayerSkinnedRig};
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        sim.set_combat_physics_v2_enabled(true);
        let rest = sim.export_world_save_v2();
        let st = &mut sim.player.combat_style_state;
        st.start_strike(WeaponFamily::Jian, CombatBeatKind::Heavy, 0);
        st.strike_phase = StrikePhase::ActiveStrike;
        st.strike_progress_bps = 4_800;
        st.hitstop_ticks = 3;
        sim.agents.rel_x_mm[0] = sim.player.x_mm + 1_000;
        sim.agents.rel_z_mm[0] = sim.player.z_mm;
        sim.agents.hit_flash[0] = 6;
        let mut app = App::new();
        app.insert_resource(SimRes(sim))
            .init_resource::<FrameSimDelta>()
            .init_resource::<HeroLocoSotaRuntime>()
            .init_resource::<BattleMotionRuntime>()
            .add_systems(PostUpdate, sync_battle_motion_graph_post_anim);
        let hero = app.world_mut().spawn(PlayerSkinnedRig).id();
        let actor = app
            .world_mut()
            .spawn(Hm08NpcRig {
                sim_idx: 0,
                archetype: 3,
                mood: 2,
                active_clip: 0,
                clip_time: 0.0,
                seed_phase: 0.0,
            })
            .id();
        let rigs = [hero, actor].map(|root| {
            LocoBoneId::ALL.map(|bone| {
                app.world_mut()
                    .spawn((
                        Name::new(bone.hm08_name()),
                        Transform::IDENTITY,
                        ChildOf(root),
                    ))
                    .id()
            })
        });
        let sample = |app: &App| {
            rigs.map(|bones| bones.map(|ent| app.world().get::<Transform>(ent).unwrap().rotation))
        };
        app.world_mut().resource_mut::<FrameSimDelta>().seconds = 1.0 / 30.0;
        app.update();
        let rendered = sample(&app);
        let runtime = |app: &App| {
            let rt = app.world().resource::<BattleMotionRuntime>();
            (
                rt.hero_solver.vib_phase,
                rt.hero_world_blade_dir,
                rt.target_react_frames,
                rt.hero_solver.last_metrics.lunge_disp_m,
                rt.hero_solver.last_metrics.thorax_yaw_deg,
                rt.combat_ready_hold_s,
                rt.hero_solver.breath_time_s,
            )
        };
        let first = runtime(&app);
        assert_ne!(first.0, 0.0);
        assert_eq!(first.2, 1);
        assert!(first.5 > 0. && first.6 > 0.);
        assert!(
            rendered
                .iter()
                .all(|r| r[LocoBoneId::RHand.idx()] != Quat::IDENTITY)
        );

        // Redrawing the sword cannot turn a terrain reading into a pose.
        let mut bus = crate::loco_sota::LocoTelemetryBus::default();
        let tick = app.world().resource::<SimRes>().0.tick;
        bus.record_ground_only(tick, 7.);
        app.insert_resource(bus);

        // AnimationPlayer can replace both hands between draws. A held
        // frame must reapply the local transforms without stepping IK.
        app.world_mut().resource_mut::<FrameSimDelta>().seconds = 0.0;
        for _ in 0..3 {
            for rig in rigs {
                let id = rig[LocoBoneId::RHand.idx()];
                app.world_mut().get_mut::<Transform>(id).unwrap().rotation = Quat::IDENTITY;
            }
            app.update();
            assert_eq!(runtime(&app), first);
            assert_eq!(sample(&app), rendered);
            assert!(
                matches!(app.world().resource::<crate::loco_sota::LocoTelemetryBus>().latest_hero,
                Some(crate::loco_sota::telemetry::HeroTelemetry::GroundOnly{ tick:observed,slope_deg })
                if observed==tick && slope_deg==7.)
            );
        }
        let sim = &mut app.world_mut().resource_mut::<SimRes>().0;
        sim.apply_world_save_v2(&rest).unwrap();
        app.update();
        assert!(
            !app.world()
                .resource::<BattleMotionRuntime>()
                .hero_active_last_frame
        );
        assert_eq!(runtime(&app).0, 0.);
        assert_eq!(runtime(&app).5, 0.);
    }

    #[test]
    fn a_released_strike_is_continuous_in_rendered_frames_at_both_cadences() {
        // The ground solver can keep running beneath a sword swing, or
        // yield the entire body. Its private last sample isn't the pose
        // the audience saw. Compare consecutive outputs independently.
        let db = MotionDatabase::build();
        let flat = FlatGroundSampler::default();
        for stride in [1, 2] {
            for beat in [CombatBeatKind::Light1, CombatBeatKind::Heavy] {
                let mut loco = LocoSotaController::default();
                let mut solver = CombatantBattleSolver::default();
                let mut state = CombatStyleState::new(WeaponFamily::Jian);
                let input = LocoInput {
                    dt_s: stride as f32 * BATTLE_MOTION_DT,
                    ..default()
                };
                let rest = loco.step(&input, &db, &flat).0.clone();
                // Idle is a moving target. A separate unarmed controller at
                // the same gait time keeps its own breathing and weight shift.
                let mut idle = loco.clone();
                state.start_strike(WeaponFamily::Jian, beat, 0);
                while state.strike_phase.is_active() {
                    if beat == CombatBeatKind::Light1 {
                        loco.step(&input, &db, &flat);
                        idle.step(&input, &db, &flat);
                    }
                    let (pose, _) = solver.step(
                        &state,
                        Vec3::ZERO,
                        0.,
                        input.dt_s,
                        Some(&loco.last_pose),
                        &flat,
                    );
                    loco.accept_battle_pose(pose);
                    for _ in 0..stride {
                        let _ = state.step_tick();
                    }
                }
                let mut last = loco.last_pose.clone();
                let mut peak = 0.0_f32;
                let distance = |a: &WorldSkeletonPose, b: &WorldSkeletonPose| {
                    LocoBoneId::ALL
                        .into_iter()
                        .filter(|&id| id != LocoBoneId::Hips && !id.is_leg_bone())
                        .map(|id| {
                            a.bone_world_rot[id.idx()]
                                .angle_between(b.bone_world_rot[id.idx()])
                                .to_degrees()
                        })
                        .fold(0.0_f32, f32::max)
                };
                assert!(
                    distance(&last, &rest) > 60.,
                    "fixture must exercise a large return"
                );
                for tick in 1..=60 / stride {
                    let next = LocoInput {
                        tick: tick * stride,
                        ..input
                    };
                    idle.step(&next, &db, &flat);
                    let (pose, sample) = loco.step(&next, &db, &flat);
                    let turn = distance(&last, pose);
                    peak = peak.max(turn);
                    assert!(
                        turn <= 38.1,
                        "{stride} ticks {beat:?} return {tick} jumped {turn}°"
                    );
                    assert!(
                        turn <= sample.max_joint_pop_deg + 0.1,
                        "unreported return step {turn}° vs {:.2}°",
                        sample.max_joint_pop_deg
                    );
                    last = pose.clone();
                }
                let residual = distance(&last, &idle.last_pose);
                let sway = distance(&idle.last_pose, &rest);
                assert!(
                    peak > 1. && residual < 1.,
                    "{stride} ticks {beat:?} must settle into idle, error {residual}°, normal sway {sway}°, peak turn {peak}°"
                );
            }
        }
    }

    #[test]
    fn w16_loco_sota_to_battle_to_loco_sota_on_rainbow_bridge_zero_pops_and_sub_5mm_gap() {
        let db = MotionDatabase::build();
        let bridge = SlopedBridgeSampler::rainbow_bridge_29_1_deg();
        let mut loco = LocoSotaController::for_hm08(1.0);
        let mut battle = CombatantBattleSolver::default();
        let mut st = CombatStyleState::new(WeaponFamily::Dadao);

        let mut pos = Vec3::new(0.0, 0.0, 0.5);
        let mut max_pop = 0.0_f32;
        let mut max_gap = 0.0_f32;

        // 0..45: Walk onto 29.1° Rainbow Bridge (`loco_sota`)
        // 45..66: Full-body Heavy Dadao cleave (`BattleMotionGraph` with slope Foot-IK)
        // 66..78: Left 3-phase Qinggong Evade (`BattleMotionGraph` with slope Foot-IK)
        // 78..120: Resume walking up 29.1° Rainbow Bridge (`loco_sota` C1 return)
        for tick in 0..120u64 {
            if tick == 45 {
                st.start_strike(WeaponFamily::Dadao, CombatBeatKind::Heavy, 0);
            } else if tick == 66 {
                let _ = st.start_evade(WeaponFamily::Dadao, 49_152, 0);
            }

            let in_battle = combat_style_is_active(&st);
            let spd = if in_battle { 1.1 } else { 1.45 };
            pos.z += spd * BATTLE_MOTION_DT;
            pos.y = bridge.sample_ground(pos.x, pos.z, pos.y).height_y;

            if in_battle {
                let (bpose, m) = battle.step(
                    &st,
                    pos,
                    0.0,
                    BATTLE_MOTION_DT,
                    Some(&loco.last_pose),
                    &bridge,
                );
                loco.accept_battle_pose(bpose);
                max_pop = max_pop.max(m.max_joint_pop_deg);
                max_gap = max_gap.max(m.foot_ground_gap_mm);
                let _ = st.step_tick();
            } else {
                if tick == 78 {
                    let seed = loco.last_pose.clone();
                    loco.inertializer
                        .trigger_transition(&seed, BATTLE_MOTION_DT);
                    for ft in &mut loco.gait.feet {
                        ft.initialized = false;
                    }
                    battle.active_last_frame = false;
                }
                let inp = LocoInput {
                    tick,
                    dt_s: BATTLE_MOTION_DT,
                    root_pos: pos,
                    vel_world: Vec3::new(0.0, 0.0, spd),
                    facing_yaw: 0.0,
                    desired_facing_yaw: 0.0,
                    intent: LocoIntent::Walk,
                    ..default()
                };
                let (_, sample) = loco.step(&inp, &db, &bridge);
                max_pop = max_pop.max(sample.max_joint_pop_deg);
                max_gap = max_gap.max(sample.foot_ground_gap_mm);
            }
        }

        assert!(
            max_pop <= 45.0,
            "loco_sota <-> battle on 29.1° Rainbow Bridge must emit 0 pops > 45° (max={max_pop:.2}°)"
        );
        assert!(
            max_gap < 5.0,
            "loco_sota <-> battle on 29.1° Rainbow Bridge foot gap {max_gap:.2} mm must be < 5.0 mm"
        );
    }

    #[test]
    fn w16_battle_motion_graph_micro_benchmark_under_50_us_per_active_combatant() {
        let flat = FlatGroundSampler::default();
        let mut solver = CombatantBattleSolver::default();
        let mut st = CombatStyleState::new(WeaponFamily::Jian);
        st.start_strike(WeaponFamily::Jian, CombatBeatKind::Heavy, 0);

        // Warm caches
        for _ in 0..32 {
            let _ = solver.step(&st, Vec3::ZERO, 0.0, BATTLE_MOTION_DT, None, &flat);
        }

        let iters = 600usize;
        let t0 = std::time::Instant::now();
        let mut accum = 0.0_f32;
        for i in 0..iters {
            if !st.strike_phase.is_active() {
                st.start_strike(
                    WeaponFamily::ALL[i % WeaponFamily::ALL.len()],
                    CombatBeatKind::ALL[i % CombatBeatKind::ALL.len()],
                    0,
                );
            }
            let (_, m) = solver.step(&st, Vec3::ZERO, 0.0, BATTLE_MOTION_DT, None, &flat);
            accum += m.blade_tip_ang_vel_dps;
            let _ = st.step_tick();
        }
        let avg_us = (t0.elapsed().as_secs_f64() * 1_000_000.0) / iters as f64;
        assert!(accum.is_finite() && accum > 0.0);
        // `#932` mandate: `< 50 us/frame` per active combatant (allow 2× headroom only in unoptimized debug).
        let budget_us = if cfg!(debug_assertions) { 100.0 } else { 50.0 };
        assert!(
            avg_us < budget_us,
            "BattleMotionGraph avg {avg_us:.2} us/frame exceeded budget {budget_us:.1} us/frame"
        );
    }

    #[test]
    fn w16_post_update_system_publishes_live_battle_telemetry_bus_samples() {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        sim.player
            .combat_style_state
            .start_strike(WeaponFamily::Jian, CombatBeatKind::Heavy, 0);
        sim.player.strike_phase = sim.player.combat_style_state.strike_phase;
        sim.hitstop_ticks = 3;
        sim.combatant_styles
            .get_or_insert_mut(0, WeaponFamily::Dadao, 1)
            .apply_hit_react(HitReactKind::Stagger, 0, 2_000, 7_000);
        if sim.agents.tier0_count > 0 {
            sim.agents.rel_x_mm[0] = sim.player.x_mm + 2_000;
            sim.agents.rel_z_mm[0] = sim.player.z_mm;
        }

        let mut app = App::new();
        app.insert_resource(SimRes(sim))
            .insert_resource(FrameSimDelta {
                seconds: BATTLE_MOTION_DT,
                move_requested: false,
            })
            .init_resource::<HeroLocoSotaRuntime>()
            .init_resource::<BattleMotionRuntime>()
            .init_resource::<BattleTelemetryBus>()
            .add_systems(Update, sync_battle_motion_graph_post_anim);

        let mut saw_phases = [false; 4];
        let mut peak_dps = 0.0_f32;
        for tick in 1..=36u64 {
            app.update();
            let bus = app.world().resource::<BattleTelemetryBus>();
            match bus.latest.strike_phase {
                "Anticipation" => saw_phases[0] = true,
                "ActiveStrike" => {
                    saw_phases[1] = true;
                    peak_dps = peak_dps.max(bus.latest.blade_tip_ang_vel_dps);
                }
                "FollowThrough" => saw_phases[2] = true,
                "CancelRecovery" => saw_phases[3] = true,
                _ => {}
            }
            assert!(!bus.latest.static_scissor_lock);
            assert!(bus.latest.max_joint_pop_deg <= 45.0);
            assert!(bus.latest.foot_ground_gap_mm < 5.0);
            if tick == 1 {
                assert_eq!(bus.latest.hitstop_ticks, 3);
                assert_eq!(bus.latest.target_hit_react, "Stagger");
            }
            let mut s = app.world_mut().resource_mut::<SimRes>();
            s.0.tick = tick;
            s.0.hitstop_ticks = s.0.hitstop_ticks.saturating_sub(1);
            let _ = s.0.player.combat_style_state.step_tick();
            s.0.player.strike_phase = s.0.player.combat_style_state.strike_phase;
            s.0.combatant_styles.step_all(tick as u32);
        }
        assert_eq!(saw_phases, [true; 4]);
        assert!(
            peak_dps >= 450.0,
            "BattleTelemetryBus peak ActiveStrike dps {peak_dps:.1} must be >= 450"
        );
    }

    #[test]
    fn w16_battle_motion_active_and_publishes_450_dps_when_combat_physics_v2_enabled() {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        sim.set_combat_physics_v2_enabled(true);

        // Idle under v2 must still yield cleanly to v2 idle/equipment fixtures.
        assert!(
            !hero_battle_motion_active(&sim),
            "idle v2 hero with inactive CombatStyleState must yield to v2 stance/equipment fixtures"
        );

        // Active parry under v2 must run through BattleMotionGraph!
        sim.player
            .combat_style_state
            .update_guard(WeaponFamily::Jian, true, 4);
        assert_eq!(
            sim.player.combat_style_state.parry_phase,
            ParryPhase::ActiveDeflect
        );
        assert!(
            hero_battle_motion_active(&sim),
            "active ParryPhase under combat_physics_v2_enabled=true must activate BattleMotionGraph"
        );

        // Active 4-phase strike under v2 must activate BattleMotionGraph and publish >= 300/450 dps!
        sim.player
            .combat_style_state
            .start_strike(WeaponFamily::Jian, CombatBeatKind::Heavy, 0);
        sim.player.strike_phase = sim.player.combat_style_state.strike_phase;
        assert!(
            hero_battle_motion_active(&sim),
            "active 4-phase strike under combat_physics_v2_enabled=true must activate BattleMotionGraph"
        );

        let mut app = App::new();
        app.insert_resource(SimRes(sim))
            .insert_resource(FrameSimDelta {
                seconds: BATTLE_MOTION_DT,
                move_requested: false,
            })
            .init_resource::<HeroLocoSotaRuntime>()
            .init_resource::<BattleMotionRuntime>()
            .init_resource::<BattleTelemetryBus>()
            .add_systems(Update, sync_battle_motion_graph_post_anim);

        let mut saw_phases = [false; 4];
        let mut peak_dps = 0.0_f32;
        for tick in 1..=32u64 {
            app.update();
            let bus = app.world().resource::<BattleTelemetryBus>();
            match bus.latest.strike_phase {
                "Anticipation" => saw_phases[0] = true,
                "ActiveStrike" => {
                    saw_phases[1] = true;
                    peak_dps = peak_dps.max(bus.latest.blade_tip_ang_vel_dps);
                }
                "FollowThrough" => saw_phases[2] = true,
                "CancelRecovery" => saw_phases[3] = true,
                _ => {}
            }
            assert!(!bus.latest.static_scissor_lock);
            assert!(bus.latest.max_joint_pop_deg <= 45.0);
            assert!(bus.latest.foot_ground_gap_mm < 5.0);
            let mut s = app.world_mut().resource_mut::<SimRes>();
            s.0.tick = tick;
            let _ = s.0.player.combat_style_state.step_tick();
            s.0.player.strike_phase = s.0.player.combat_style_state.strike_phase;
        }
        assert_eq!(
            saw_phases, [true; 4],
            "v2 active strike must publish all 4 StrikePhases"
        );
        assert!(
            peak_dps >= 450.0,
            "v2 BattleTelemetryBus peak ActiveStrike dps {peak_dps:.1} must be >= 450.0 (>= 300.0 audit gate)"
        );

        // Regression (#977): Once `combat_style_state.strike_phase` finishes (`StrikePhase::None`)
        // under `combat_physics_v2_enabled == true`, a lingering legacy `action_ticks` timer MUST
        // NOT synthesize a fake `0.0 dps` `"ActiveStrike"` frame in `BattleTelemetryBus`!
        {
            let mut s = app.world_mut().resource_mut::<SimRes>();
            s.0.player.combat_style_state.strike_phase = StrikePhase::None;
            s.0.player.combat_style_state.strike_elapsed_ticks = 0;
            s.0.player.combat_style_state.strike_total_ticks = 0;
            s.0.player.strike_phase = StrikePhase::None;
            s.0.player.action_total = 24;
            s.0.player.action_ticks = 14; // progress = 0.417 (would have tripped legacy ActiveStrike window)
            s.0.tick += 1;
        }
        app.update();
        let bus = app.world().resource::<BattleTelemetryBus>();
        assert_eq!(
            bus.latest.strike_phase, "none",
            "v2 strike_phase == None with lingering legacy action_ticks must NOT publish fake ActiveStrike"
        );
    }

    #[test]
    fn w18_unarmed_guard_yields_battle_motion_while_armed_guard_activates_guard_raise() {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        sim.set_combat_physics_v2_enabled(true);
        sim.player.guard_ticks = 18;
        sim.player.loco_intent = jianghu_sim::LocomotionIntentState::Strafe;
        sim.player
            .combat_style_state
            .update_guard(WeaponFamily::Jian, true, 18);
        assert_eq!(
            sim.player.combat_style_state.parry_phase,
            ParryPhase::GuardRaise
        );
        // Unarmed peaceful strafe/backpedal (`GuardRaise` + `guard_ticks > 0`): MUST yield!
        assert!(
            hero_unarmed_peaceful_guard_suppressed(&sim),
            "unarmed GuardRaise in peaceful town must be suppressed"
        );
        assert!(
            !hero_battle_motion_active(&sim),
            "unarmed peaceful GuardRaise must yield cleanly to loco_sota"
        );

        // Also during initial 10 ticks of unarmed guard-strafe (`ActiveDeflect` with `guard_ticks > 0`):
        sim.player.guard_ticks = 4;
        sim.player
            .combat_style_state
            .update_guard(WeaponFamily::Jian, true, 4);
        assert_eq!(
            sim.player.combat_style_state.parry_phase,
            ParryPhase::ActiveDeflect
        );
        assert!(
            !hero_battle_motion_active(&sim),
            "unarmed peaceful guard-entry ActiveDeflect must yield cleanly to loco_sota"
        );

        // Non-v2 legacy path also yields when unarmed!
        sim.set_combat_physics_v2_enabled(false);
        assert!(
            !hero_battle_motion_active(&sim),
            "unarmed non-v2 guard_ticks must NOT hijack BattleMotionGraph"
        );
        sim.set_combat_physics_v2_enabled(true);

        // Run ECS post-anim pass while unarmed `GuardRaise`: `hero_active_last_frame == false` & parry == "none".
        sim.player.guard_ticks = 18;
        sim.player
            .combat_style_state
            .update_guard(WeaponFamily::Jian, true, 18);
        let mut app = App::new();
        app.insert_resource(SimRes(sim))
            .insert_resource(FrameSimDelta {
                seconds: BATTLE_MOTION_DT,
                move_requested: true,
            })
            .init_resource::<HeroLocoSotaRuntime>()
            .init_resource::<BattleMotionRuntime>()
            .init_resource::<BattleTelemetryBus>()
            .add_systems(Update, sync_battle_motion_graph_post_anim);
        app.update();
        assert!(
            !app.world()
                .resource::<BattleMotionRuntime>()
                .hero_active_last_frame,
            "unarmed GuardRaise must NOT activate BattleMotionRuntime"
        );
        assert_eq!(
            app.world()
                .resource::<BattleTelemetryBus>()
                .latest
                .parry_phase,
            "none",
            "unarmed GuardRaise must publish parry_phase == none"
        );

        // Armed combat (`combo_timer > 0` -> `HeroRightHandItem::Weapon`): MUST activate GuardRaise!
        {
            let mut s = app.world_mut().resource_mut::<SimRes>();
            s.0.player.combo_timer = 14;
            s.0.tick += 1;
            assert!(
                !hero_unarmed_peaceful_guard_suppressed(&s.0),
                "armed GuardRaise must NOT be suppressed"
            );
            assert!(
                hero_battle_motion_active(&s.0),
                "armed GuardRaise must activate BattleMotionGraph"
            );
        }
        app.update();
        assert!(
            app.world()
                .resource::<BattleMotionRuntime>()
                .hero_active_last_frame,
            "armed GuardRaise must activate BattleMotionRuntime"
        );
        assert_eq!(
            app.world()
                .resource::<BattleTelemetryBus>()
                .latest
                .parry_phase,
            "GuardRaise",
            "armed GuardRaise must publish parry_phase == GuardRaise"
        );
    }

    #[test]
    fn w20_kinetic_whip_socket_alignment_and_cutting_edge_zero_skew() {
        let flat = FlatGroundSampler::default();
        let spec = RigSkeletonSpec::canonical_hm08(1.0);
        for weapon in [
            WeaponFamily::Jian,
            WeaponFamily::Dadao,
            WeaponFamily::Qiang,
            WeaponFamily::Tieshan,
            WeaponFamily::Tiegon,
            WeaponFamily::Shuangbi,
        ] {
            let sock = kinetic_whip::WeaponSocketConfig::for_family(weapon);
            for beat in [CombatBeatKind::Light1, CombatBeatKind::Heavy] {
                let mut st = CombatStyleState::new(weapon);
                st.start_strike(weapon, beat, 0);
                st.strike_phase = StrikePhase::ActiveStrike;
                st.strike_progress_bps = 5_000;
                let frame = kinetic_whip::eval_w20_strike_kinematics(&st, 0.0, None);
                let mut pose = WorldSkeletonPose::default();
                let facing = 0.65_f32;
                let root_rot = Quat::from_rotation_y(facing);
                let (_, _) = solve_battle_world_pose_w20(
                    &mut pose,
                    None,
                    &frame,
                    &spec,
                    Vec3::ZERO,
                    facing,
                    &flat,
                    weapon,
                    &sock,
                    None,
                    false,
                );
                let target_blade_w = (root_rot * frame.blade_dir_char).normalize();
                let target_tan_w = (root_rot * frame.slash_tangent_char).normalize();
                let axis_dot =
                    kinetic_whip::blade_socket_alignment_dot(&pose, weapon, &sock, target_blade_w);
                assert!(
                    axis_dot > 0.99,
                    "{weapon:?}/{beat:?} rendered blade axis dot {axis_dot:.4} must be > 0.99 (0° socket skew!)"
                );
                let edge_dot = kinetic_whip::cutting_edge_alignment_dot(
                    &pose,
                    &sock,
                    target_blade_w,
                    target_tan_w,
                );
                assert!(
                    edge_dot > 0.75,
                    "{weapon:?}/{beat:?} cutting-edge tangent dot {edge_dot:.3} must lead the cut (not flat-slap!)"
                );
            }
        }
    }

    #[test]
    fn w20_kinetic_whip_proximal_to_distal_lag_and_zero_phase_inertializer_choke() {
        let flat = FlatGroundSampler::default();
        // 1. Verify strict proximal-to-distal temporal order: Hips lead Thorax lead Arm lead Wrist!
        for (weapon, beat) in [
            (WeaponFamily::Jian, CombatBeatKind::Light1),
            (WeaponFamily::Jian, CombatBeatKind::Heavy),
            (WeaponFamily::Dadao, CombatBeatKind::Heavy),
            (WeaponFamily::Qiang, CombatBeatKind::Light1),
        ] {
            let mut st = CombatStyleState::new(weapon);
            st.start_strike(weapon, beat, 0);
            let (_, t_ant, t_act, t_fol, t_rec) = kinetic_whip::strike_timeline_seconds(&st);
            let t_total = t_ant + t_act + t_fol + t_rec;
            let samples = 240usize;
            let mut cross_t = [f32::INFINITY; 4];
            let mut prev = [0.0_f32; 4];
            for k in 0..=samples {
                let t = (k as f32 / samples as f32) * t_total;
                let ch = kinetic_whip::eval_kinetic_whip_channels(&st, Some(t));
                let vals = [ch.hip_u, ch.chest_u, ch.arm_u, ch.wrist_u];
                if k > 0 && t >= t_ant * 0.45 && t <= t_ant + t_act * 1.15 {
                    for c in 0..4 {
                        if cross_t[c].is_infinite() && prev[c] <= 0.0 && vals[c] > 0.0 {
                            cross_t[c] = t;
                        }
                    }
                }
                prev = vals;
            }
            assert!(
                cross_t[0] < cross_t[1] && cross_t[1] < cross_t[2] && cross_t[2] < cross_t[3],
                "{weapon:?}/{beat:?} must fire strictly proximal-to-distal (hip={:.4}s < chest={:.4}s < arm={:.4}s < wrist={:.4}s)",
                cross_t[0],
                cross_t[1],
                cross_t[2],
                cross_t[3]
            );
        }

        // 2. Verify ZERO `InertializerC1` transition triggers across `Anticipation -> ActiveStrike
        //    -> FollowThrough -> CancelRecovery` of a single strike, AND crisp peak angular velocity
        //    with Qiang capped cleanly `<= 2,800°/s` (killing M127's `5,505°/s` baseball-bat flail!).
        for (weapon, beat) in [
            (WeaponFamily::Jian, CombatBeatKind::Light1),
            (WeaponFamily::Jian, CombatBeatKind::Heavy),
            (WeaponFamily::Dadao, CombatBeatKind::Heavy),
            (WeaponFamily::Qiang, CombatBeatKind::Light1),
            (WeaponFamily::Qiang, CombatBeatKind::Light2),
        ] {
            let mut solver = CombatantBattleSolver::default();
            let mut st = CombatStyleState::new(weapon);
            st.start_strike(weapon, beat, 0);
            let total = st.strike_total_ticks;
            let mut transitions_after_start = 0u32;
            let mut base_transitions = 0u32;
            let mut peak_active_dps = 0.0_f32;

            for tick in 0..total {
                let (_, m) = solver.step(&st, Vec3::ZERO, 0.0, BATTLE_MOTION_DT, None, &flat);
                if tick == 0 {
                    base_transitions = solver.inertializer.transition_count;
                } else {
                    transitions_after_start = solver
                        .inertializer
                        .transition_count
                        .saturating_sub(base_transitions);
                }
                if st.strike_phase == StrikePhase::ActiveStrike {
                    peak_active_dps = peak_active_dps.max(m.blade_tip_ang_vel_dps);
                }
                assert!(
                    m.max_joint_pop_deg <= 45.0,
                    "{weapon:?}/{beat:?} tick {tick} pop {:.2}° exceeded 45°",
                    m.max_joint_pop_deg
                );
                let _ = st.step_tick();
            }
            assert_eq!(
                transitions_after_start, 0,
                "{weapon:?}/{beat:?} must fire 0 InertializerC1 triggers across contiguous strike phases!"
            );
            assert!(
                peak_active_dps >= 480.0,
                "{weapon:?}/{beat:?} peak ActiveStrike dps {peak_active_dps:.1} must be >= 480"
            );
            if weapon == WeaponFamily::Qiang {
                assert!(
                    peak_active_dps <= 2_800.0,
                    "Qiang {beat:?} peak dps {peak_active_dps:.1} must stay <= 2,800 (no wild 5505 dps bat-whip!)"
                );
            }
        }
    }

    #[test]
    fn spear_drive_keeps_the_forward_shoulder_behind_the_guiding_palm() {
        use jianghu_sim::combat_style::CombatBeatKind::{Light1, Light3, Lunge, Riposte};
        let family = WeaponFamily::Qiang;
        for beat in [Light1, Light3, Lunge, Riposte] {
            let mut st = CombatStyleState::new(family);
            st.start_strike(family, beat, 0);
            let (_, anticipation, active, follow, recover) =
                kinetic_whip::strike_timeline_seconds(&st);
            let end = anticipation + active + follow + recover;
            let mut nearest = f32::INFINITY;
            let mut farthest = f32::NEG_INFINITY;
            let mut coil = f32::INFINITY;
            let mut release = f32::NEG_INFINITY;
            for step in 0..=60 {
                let pose = kinetic_whip::strike_at(&st, 0., Some(end * step as f32 / 60.), 0.);
                let c = pose.chest_euler;
                let dir =
                    Quat::from_euler(EulerRot::YXZ, c.y, c.x, c.z).inverse() * pose.blade_dir_char;
                assert!(dir.x > 0.34, "{beat:?} at {step} crossed the hands {dir:?}");
                assert!(
                    pose.blade_dir_char.z > 0.91,
                    "{beat:?} lost its line at {step}"
                );
                for clavicle in [pose.l_clavicle_euler, pose.r_clavicle_euler] {
                    assert!((clavicle.y - c.y).abs() < 0.24);
                }
                coil = coil.min(c.y);
                release = release.max(c.y);
                nearest = nearest.min(pose.r_hand_char.z);
                farthest = farthest.max(pose.r_hand_char.z);
            }
            assert!(
                farthest - nearest > 0.35 && release - coil > 0.24,
                "{beat:?} needs a drive and a turn"
            );
        }
    }

    #[test]
    fn recovery_arrives_at_the_live_weapon_guard_on_the_strike_clock() {
        let breath = 1.37;
        for weapon in WeaponFamily::ALL {
            let guard = kinetic_whip::eval_martial_ready_guard(weapon, breath);
            for beat in [
                CombatBeatKind::Light1,
                CombatBeatKind::Light2,
                CombatBeatKind::Heavy,
            ] {
                let mut st = CombatStyleState::new(weapon);
                st.start_strike(weapon, beat, 0);
                st.strike_phase = StrikePhase::CancelRecovery;
                st.strike_progress_bps = 10_000;
                let (end, ant, active, follow, recovery) =
                    kinetic_whip::strike_timeline_seconds(&st);
                let held = ant + active + follow + 0.4 * recovery;
                let before = kinetic_whip::strike_at(&st, 0., Some(held), breath);
                let settled = kinetic_whip::strike_at(&st, 0., None, breath);
                for (a, b) in [
                    (settled.pelvis_offset_char, guard.pelvis_offset_char),
                    (settled.chest_euler, guard.chest_euler),
                    (settled.neck_euler, guard.neck_euler),
                    (settled.head_euler, guard.head_euler),
                    (settled.r_clavicle_euler, guard.r_clavicle_euler),
                    (settled.r_hand_char, guard.r_hand_char),
                    (settled.l_hand_char, guard.l_hand_char),
                    (settled.blade_dir_char, guard.blade_dir_char),
                    (settled.offhand_blade_dir_char, guard.offhand_blade_dir_char),
                ] {
                    assert!(a.distance(b) < 1e-5, "{weapon:?} {beat:?} at {end}");
                }
                st.strike_progress_bps = 7000;
                let frozen = kinetic_whip::strike_at(&st, 0., Some(held), breath);
                assert_eq!(before.r_hand_char, frozen.r_hand_char);
                assert_eq!(before.blade_dir_char, frozen.blade_dir_char);
                assert!(before.blade_dir_char.is_normalized());
                assert!(before.slash_tangent_char.is_normalized());
                assert!(before.blade_dir_char.dot(before.slash_tangent_char).abs() < 1e-5);
                assert!(before.r_hand_char.distance(settled.r_hand_char) > 0.001);
            }
        }
    }

    #[test]
    fn w20_kinetic_whip_standing_light_fullbody_step_lunge_clavicles_and_ready_guard() {
        let flat = FlatGroundSampler::default();
        let db = MotionDatabase::build();
        let mut loco = LocoSotaController::for_hm08(1.0);
        let (idle_pose, _) = loco.step(&LocoInput::default(), &db, &flat);
        let base_idle = idle_pose.clone();

        // 1. Standing `Jian Light1` & `Light2` (`speed == 0.0` with `base_lower_pose = Some(...)`)
        //    MUST execute FULL-BODY (`upper_body_only == false`) with pelvis torque, lunge step-in,
        //    lead-foot lift -> stomp, dynamic clavicles, and zero straight-arm elbow lock!
        for beat in [CombatBeatKind::Light1, CombatBeatKind::Light2] {
            let mut solver = CombatantBattleSolver::default();
            let mut st = CombatStyleState::new(WeaponFamily::Jian);
            st.start_strike(WeaponFamily::Jian, beat, 0);
            let mut max_pelvis_yaw = 0.0_f32;
            let mut max_thorax_yaw = 0.0_f32;
            let mut max_lunge_m = 0.0_f32;
            let mut max_step_lift = 0.0_f32;
            let mut active_min_elbow = f32::INFINITY;
            let mut active_max_elbow = 0.0_f32;
            let mut rear_foot_origin: Option<Vec2> = None;
            let mut max_rear_drift = 0.0_f32;

            for _ in 0..st.strike_total_ticks {
                let f = eval_strike_kinematics(&st, 0.0);
                max_step_lift = max_step_lift.max(f.l_foot_lift_m.max(f.r_foot_lift_m));
                let (pose, m) = solver.step_with_speed(
                    &st,
                    Vec3::ZERO,
                    0.0,
                    BATTLE_MOTION_DT,
                    0.0,
                    Some(&base_idle),
                    &flat,
                );
                assert!(
                    !m.upper_body_only,
                    "standing Jian {beat:?} must run FULL-BODY (never upper_body_only!)"
                );
                max_pelvis_yaw = max_pelvis_yaw.max(m.pelvis_yaw_deg.abs());
                max_thorax_yaw = max_thorax_yaw.max(m.thorax_yaw_deg.abs());
                max_lunge_m = max_lunge_m.max(m.lunge_disp_m);
                if st.strike_phase == StrikePhase::ActiveStrike {
                    active_min_elbow = active_min_elbow.min(m.elbow_flex_deg);
                    active_max_elbow = active_max_elbow.max(m.elbow_flex_deg);
                }
                let rear_id = if beat == CombatBeatKind::Light1 {
                    LocoBoneId::RFoot
                } else {
                    LocoBoneId::LFoot
                };
                let rp = pose.bone_world_pos[rear_id.idx()];
                let rxz = Vec2::new(rp.x, rp.z);
                if let Some(orig) = rear_foot_origin {
                    max_rear_drift = max_rear_drift.max(orig.distance(rxz));
                } else {
                    rear_foot_origin = Some(rxz);
                }
                let _ = st.step_tick();
            }
            assert!(
                max_pelvis_yaw >= 14.0,
                "standing Jian {beat:?} pelvis yaw {max_pelvis_yaw:.1}° must commit >= 14°"
            );
            assert!(
                max_thorax_yaw >= 24.0,
                "standing Jian {beat:?} thorax yaw {max_thorax_yaw:.1}° must commit >= 24°"
            );
            assert!(
                max_lunge_m >= 0.16,
                "standing Jian {beat:?} step-in lunge {max_lunge_m:.3} m must be >= 0.16 m"
            );
            assert!(
                max_step_lift >= 0.06,
                "standing Jian {beat:?} lead foot must lift >= 6 cm before stomp (got {max_step_lift:.3} m)"
            );
            assert!(
                active_min_elbow >= 22.0 && (active_max_elbow - active_min_elbow) >= 0.5,
                "standing Jian {beat:?} elbows must flex dynamically without T-pose lock (min={active_min_elbow:.1}°, max={active_max_elbow:.1}°)"
            );
            assert!(
                max_rear_drift < 0.015,
                "standing Jian {beat:?} planted rear foot must stay pinned in world XZ (drift={max_rear_drift:.4} m)"
            );
        }

        // 2. Running `Jian Light1` (`speed = 3.5 m/s` with `base_lower_pose = Some(...)`) keeps
        //    `upper_body_only == true` AND still applies additive pelvis yaw twist onto Hips!
        let mut run_solver = CombatantBattleSolver::default();
        let mut st_run = CombatStyleState::new(WeaponFamily::Jian);
        st_run.start_strike(WeaponFamily::Jian, CombatBeatKind::Light1, 0);
        st_run.strike_phase = StrikePhase::ActiveStrike;
        st_run.strike_progress_bps = 8_500;
        let (_, m_run) = run_solver.step_with_speed(
            &st_run,
            Vec3::ZERO,
            0.0,
            BATTLE_MOTION_DT,
            3.5,
            Some(&base_idle),
            &flat,
        );
        assert!(m_run.upper_body_only);
        assert!(
            m_run.pelvis_yaw_deg.abs() >= 6.0,
            "running Jian Light1 must preserve additive pelvis twist (got {:.2}°)",
            m_run.pelvis_yaw_deg
        );

        // 3. Martial Ready-Guard stance holds bladed combat posture + loaded knees + organic breath!
        let mut rg_solver = CombatantBattleSolver::default();
        let (_, m_rg0) = rg_solver.step_ready_guard(
            WeaponFamily::Jian,
            Vec3::ZERO,
            0.0,
            BATTLE_MOTION_DT,
            None,
            &flat,
        );
        for _ in 0..40 {
            let _ = rg_solver.step_ready_guard(
                WeaponFamily::Jian,
                Vec3::ZERO,
                0.0,
                BATTLE_MOTION_DT,
                None,
                &flat,
            );
        }
        let (_, m_rg1) = rg_solver.step_ready_guard(
            WeaponFamily::Jian,
            Vec3::ZERO,
            0.0,
            BATTLE_MOTION_DT,
            None,
            &flat,
        );
        assert!(
            m_rg0.pelvis_yaw_deg.abs() >= 15.0 && m_rg0.thorax_yaw_deg.abs() >= 25.0,
            "Martial Ready-Guard must hold bladed torso (py={:.1}°, ty={:.1}°)",
            m_rg0.pelvis_yaw_deg,
            m_rg0.thorax_yaw_deg
        );
        assert!(
            m_rg0.l_knee_deg.max(m_rg0.r_knee_deg) >= 18.0,
            "Martial Ready-Guard must load knees >= 18° (lk={:.1}°, rk={:.1}°)",
            m_rg0.l_knee_deg,
            m_rg0.r_knee_deg
        );
        assert!(
            (m_rg1.emitted_blade_dir - m_rg0.emitted_blade_dir).length() > 1e-3,
            "Martial Ready-Guard must carry living combat breathing motion"
        );
    }

    #[test]
    fn w20_kinetic_whip_two_handed_dadao_and_qiang_lock_left_hand_to_physical_shaft() {
        let flat = FlatGroundSampler::default();
        let spec = RigSkeletonSpec::canonical_hm08(1.0);
        for weapon in [
            WeaponFamily::Dadao,
            WeaponFamily::Qiang,
            WeaponFamily::Tiegon,
        ] {
            let sock = kinetic_whip::WeaponSocketConfig::for_family(weapon);
            assert!(sock.two_handed, "{weapon:?} must be two-handed");

            // Check the ready guard and all four phases before final angular limiting.
            let rg = kinetic_whip::eval_martial_ready_guard(weapon, 0.0);
            let mut rg_pose = WorldSkeletonPose::default();
            let _ = solve_battle_world_pose_w20(
                &mut rg_pose,
                None,
                &rg,
                &spec,
                Vec3::ZERO,
                0.0,
                &flat,
                weapon,
                &sock,
                None,
                false,
            );
            let rg_err = kinetic_whip::two_handed_support_grip_error_m(&rg_pose, weapon, &sock);
            assert!(
                rg_err < 0.035,
                "{weapon:?} Ready-Guard left palm drifted {:.3} m from physical handle/shaft!",
                rg_err
            );

            for beat in [CombatBeatKind::Light1, CombatBeatKind::Heavy] {
                for phase in [
                    StrikePhase::Anticipation,
                    StrikePhase::ActiveStrike,
                    StrikePhase::FollowThrough,
                    StrikePhase::CancelRecovery,
                ] {
                    let mut st = CombatStyleState::new(weapon);
                    st.start_strike(weapon, beat, 0);
                    st.strike_phase = phase;
                    st.strike_progress_bps = 5_000;
                    let f = kinetic_whip::eval_w20_strike_kinematics(&st, 0.0, None);
                    assert!(f.is_two_handed_grip);
                    let mut pose = WorldSkeletonPose::default();
                    let _ = solve_battle_world_pose_w20(
                        &mut pose,
                        None,
                        &f,
                        &spec,
                        Vec3::ZERO,
                        0.0,
                        &flat,
                        weapon,
                        &sock,
                        None,
                        false,
                    );
                    if weapon == WeaponFamily::Dadao {
                        let main = pose.bone_world_rot[LocoBoneId::RHand.idx()]
                            * sock.main_socket.rotation;
                        let rear = pose.bone_world_rot[LocoBoneId::LHand.idx()]
                            * sock.offhand_socket.rotation;
                        assert!(
                            (main * Vec3::X).dot(rear * Vec3::X) < -0.9999,
                            "unseated pommel"
                        );
                        assert!((main * Vec3::Y).dot(rear * Vec3::Y) > 0.9999);
                    }
                    let err_m = kinetic_whip::two_handed_support_grip_error_m(&pose, weapon, &sock);
                    assert!(
                        err_m < 0.045,
                        "{weapon:?}/{beat:?}/{phase:?} left palm drifted {:.3} m from physical handle/shaft!",
                        err_m
                    );
                }
            }
        }
    }

    #[test]
    fn w20_kinetic_whip_post_combat_telemetry_publishes_to_battle_and_loco_buses() {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        sim.set_combat_physics_v2_enabled(true);
        sim.player
            .combat_style_state
            .start_strike(WeaponFamily::Dadao, CombatBeatKind::Heavy, 0);
        sim.player.strike_phase = sim.player.combat_style_state.strike_phase;

        use crate::loco_sota::{
            LocoTelemetryBus, LocomotionTelemetrySample, telemetry::HeroTelemetry,
        };

        let mut app = App::new();
        app.insert_resource(SimRes(sim))
            .insert_resource(FrameSimDelta {
                seconds: BATTLE_MOTION_DT,
                move_requested: false,
            })
            .init_resource::<HeroLocoSotaRuntime>()
            .init_resource::<BattleMotionRuntime>()
            .init_resource::<BattleTelemetryBus>()
            .init_resource::<LocoTelemetryBus>()
            .add_systems(Update, sync_battle_motion_graph_post_anim);

        let mut peak_py = 0.0_f32;
        let mut peak_ty = 0.0_f32;
        let mut peak_lunge = 0.0_f32;
        let mut peak_elbow = 0.0_f32;
        let mut loco_peak_py = 0.0_f32;

        for tick in 1..=32u64 {
            let current = app.world().resource::<SimRes>().0.tick;
            app.world_mut()
                .resource_mut::<LocoTelemetryBus>()
                .record_hero_sample(LocomotionTelemetrySample {
                    tick: current,
                    ..default()
                });
            app.update();
            let bbus = app.world().resource::<BattleTelemetryBus>();
            if bbus.latest.strike_phase == "ActiveStrike" {
                peak_py = peak_py.max(bbus.latest.pelvis_yaw_deg.abs());
                peak_ty = peak_ty.max(bbus.latest.thorax_yaw_deg.abs());
                peak_lunge = peak_lunge.max(bbus.latest.lunge_disp_m);
                peak_elbow = peak_elbow.max(bbus.latest.elbow_flex_deg);
                let json = serde_json::to_string(&bbus.latest).expect("serialize battle sample");
                for key in [
                    "\"pelvis_yaw_deg\"",
                    "\"thorax_yaw_deg\"",
                    "\"lunge_disp_m\"",
                    "\"elbow_flex_deg\"",
                ] {
                    assert!(
                        json.contains(key),
                        "BattleTelemetrySample JSON missing required W20-5 key {key}"
                    );
                }
                let Some(HeroTelemetry::Pose(ls)) =
                    app.world().resource::<LocoTelemetryBus>().latest_hero
                else {
                    panic!("combat discarded the current skeleton")
                };
                assert_eq!(ls.tick, current);
                assert_eq!(ls.pelvis_yaw_deg, bbus.latest.pelvis_yaw_deg);
                assert_eq!(ls.thorax_yaw_deg, bbus.latest.thorax_yaw_deg);
                loco_peak_py = loco_peak_py.max(ls.pelvis_yaw_deg.abs());
            }
            let mut s = app.world_mut().resource_mut::<SimRes>();
            s.0.tick = tick;
            let _ = s.0.player.combat_style_state.step_tick();
            s.0.player.strike_phase = s.0.player.combat_style_state.strike_phase;
        }
        assert!(
            peak_py >= 12.0,
            "post-combat pelvis_yaw_deg {peak_py:.1}° must be >= 12°"
        );
        assert!(
            peak_ty >= 22.0,
            "post-combat thorax_yaw_deg {peak_ty:.1}° must be >= 22°"
        );
        assert!(
            peak_lunge >= 0.16,
            "post-combat lunge_disp_m {peak_lunge:.3} m must be >= 0.16 m"
        );
        assert!(
            peak_elbow >= 24.0,
            "post-combat elbow_flex_deg {peak_elbow:.1}° must be >= 24°"
        );
        assert!(
            loco_peak_py >= 12.0,
            "LocoTelemetryBus::latest_hero must mirror live post-combat pelvis_yaw_deg ({loco_peak_py:.1}°)"
        );
    }

    #[test]
    fn w21_post_evade_guard_holds_for_all_four_evade_directions_and_releases_on_move() {
        for (dash_yaw, dir) in [
            (0u16, EvadeDirection::Forward),
            (16_384u16, EvadeDirection::Right),
            (32_768u16, EvadeDirection::Backward),
            (49_152u16, EvadeDirection::Left),
        ] {
            let mut sim =
                jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
            sim.set_combat_physics_v2_enabled(true);
            // Peaceful Qinghe with expired `combo_timer == 0` reproduces Beat 2 (`battle 07.17–10.08s`)
            // where `resolve_hero_right_hand_item` drops to `None` after Beat 1!
            sim.player.combo_timer = 0;
            let total = sim
                .player
                .combat_style_state
                .start_evade(WeaponFamily::Jian, dash_yaw, 0);
            assert_eq!(sim.player.combat_style_state.evade_dir, dir);

            let mut app = App::new();
            app.insert_resource(SimRes(sim))
                .insert_resource(FrameSimDelta {
                    seconds: BATTLE_MOTION_DT,
                    move_requested: false,
                })
                .init_resource::<HeroLocoSotaRuntime>()
                .init_resource::<BattleMotionRuntime>()
                .init_resource::<BattleTelemetryBus>()
                .add_systems(Update, sync_battle_motion_graph_post_anim);

            // 1. Step through the entire 3-phase directional evade.
            let mut tick = 0u64;
            for _ in 0..=total {
                tick += 1;
                app.world_mut().resource_mut::<SimRes>().0.tick = tick;
                app.update();
                let mut s = app.world_mut().resource_mut::<SimRes>();
                let _ = s.0.player.combat_style_state.step_tick();
            }
            assert!(
                !app.world()
                    .resource::<SimRes>()
                    .0
                    .player
                    .combat_style_state
                    .evade_phase
                    .is_active(),
                "{dir:?} evade should complete before post-evade guard check"
            );

            // 2. Residual post-evade momentum coast (`0.8 -> 0.0 m/s`, `move_requested == false`)
            //    followed by 20 standing pause ticks MUST hold Martial Ready-Guard continuously
            //    with ZERO drop to feet-together civilian idle!
            for coast_idx in 0..26u32 {
                tick += 1;
                let vel_mm = if coast_idx < 6 {
                    800 - (coast_idx as i32) * 140
                } else {
                    0
                };
                {
                    let mut s = app.world_mut().resource_mut::<SimRes>();
                    s.0.tick = tick;
                    s.0.player.vel_x_mm = vel_mm.max(0);
                    s.0.player.vel_z_mm = 0;
                    s.0.player.combo_timer = 0;
                }
                app.update();
                let brt = app.world().resource::<BattleMotionRuntime>();
                assert!(
                    brt.hero_active_last_frame,
                    "{dir:?} dropped out of Martial Ready-Guard on post-evade tick {coast_idx} (vel={vel_mm} mm/s)"
                );
                assert!(brt.combat_ready_hold_s > 0.0);
                let btel = &app.world().resource::<BattleTelemetryBus>().latest;
                assert!(
                    btel.max_joint_pop_deg <= 45.0,
                    "{dir:?} post-evade tick {coast_idx} popped {:.1}° (> 45°)",
                    btel.max_joint_pop_deg
                );
                if coast_idx >= 12 {
                    let pose = &brt.hero_solver.last_pose;
                    let foot_sep = pose.bone_world_pos[LocoBoneId::LFoot.idx()]
                        .distance(pose.bone_world_pos[LocoBoneId::RFoot.idx()]);
                    let (py, _, lk, rk, _) =
                        kinetic_whip::measure_battle_pose_telemetry(pose, &brt.hero_solver.spec);
                    assert!(
                        lk.max(rk) >= 18.0,
                        "{dir:?} ready-guard knee load collapsed to {:.1}° / {:.1}°",
                        lk,
                        rk
                    );
                    assert!(
                        py.abs() >= 14.0,
                        "{dir:?} ready-guard lost bladed pelvis yaw ({py:.1}°)"
                    );
                    assert!(
                        foot_sep >= 0.36,
                        "{dir:?} reverted to feet-together stance (sep={foot_sep:.3} m)"
                    );
                }
            }

            // 3. Active player locomotion input (`move_requested = true`, walking `1.0 m/s`) MUST
            //    release ready-guard cleanly immediately (zero skating!).
            tick += 1;
            {
                let mut s = app.world_mut().resource_mut::<SimRes>();
                s.0.tick = tick;
                s.0.player.vel_x_mm = 1_000;
                s.0.player.vel_z_mm = 0;
            }
            app.world_mut()
                .resource_mut::<FrameSimDelta>()
                .move_requested = true;
            app.update();
            assert!(
                !app.world()
                    .resource::<BattleMotionRuntime>()
                    .hero_active_last_frame,
                "{dir:?} ready-guard must release immediately when player walks away"
            );
        }

        // 4. Peaceful town idle with ZERO recent combat (`combat_ready_hold_s == 0`) or civic
        //    hand props (`OiledPaperUmbrella`) must NEVER falsely activate ready-guard!
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        sim.set_combat_physics_v2_enabled(true);
        sim.player.combo_timer = 0;
        let mut app = App::new();
        app.insert_resource(SimRes(sim))
            .insert_resource(FrameSimDelta {
                seconds: BATTLE_MOTION_DT,
                move_requested: false,
            })
            .init_resource::<HeroLocoSotaRuntime>()
            .init_resource::<BattleMotionRuntime>()
            .add_systems(Update, sync_battle_motion_graph_post_anim);
        app.update();
        assert!(
            !app.world()
                .resource::<BattleMotionRuntime>()
                .hero_active_last_frame,
            "ordinary peaceful idle must not trigger post-evade ready-guard"
        );
    }

    #[test]
    fn w21_armed_run_carriage_modulates_weapon_hand_with_cadence_and_preserves_loco_legs() {
        let flat = FlatGroundSampler::default();
        let db = MotionDatabase::build();
        let mut loco = LocoSotaController::for_hm08(1.0);

        // Warm up `LocoSotaController` to steady athletic sprinting (`4.5 m/s`) so `gait_phase`
        // and `last_pose` represent real live running legs + `-0.916` pelvis/thorax counter-twist.
        let mut loco_frames: Vec<(WorldSkeletonPose, f32)> = Vec::with_capacity(60);
        let mut pos = Vec3::ZERO;
        for step in 0..90u64 {
            let inp = LocoInput {
                tick: step + 1,
                dt_s: BATTLE_MOTION_DT,
                root_pos: pos,
                vel_world: Vec3::new(0.0, 0.0, 4.5),
                facing_yaw: 0.0,
                intent: LocoIntent::Sprint,
                ..default()
            };
            loco.step(&inp, &db, &flat);
            pos.z += 4.5 * BATTLE_MOTION_DT;
            if step >= 30 {
                loco_frames.push((loco.last_pose.clone(), loco.gait.gait_phase));
            }
        }

        for weapon in [
            WeaponFamily::Jian,
            WeaponFamily::Dadao,
            WeaponFamily::Qiang,
            WeaponFamily::Tiegon,
            WeaponFamily::Shuangbi,
            WeaponFamily::Tieshan,
        ] {
            let mut solver = CombatantBattleSolver::default();
            let sock = kinetic_whip::WeaponSocketConfig::for_family(weapon);
            let mut min_r = Vec3::splat(f32::INFINITY);
            let mut max_r = Vec3::splat(f32::NEG_INFINITY);
            let mut max_pop = 0.0_f32;
            let mut elbow_sum = 0.0_f32;
            let mut max_raw_2h_err = 0.0_f32;
            let mut max_settled_2h_err = 0.0_f32;
            let mut max_2h_err_idx = 0usize;

            for (idx, (base_pose, gait_phase)) in loco_frames.iter().enumerate() {
                let (pose, metrics) = solver.step_armed_run_carriage(
                    weapon,
                    4.5,
                    *gait_phase,
                    BATTLE_MOTION_DT,
                    base_pose,
                );
                assert!(metrics.upper_body_only);
                if idx > 0 {
                    max_pop = max_pop.max(metrics.max_joint_pop_deg);
                }
                elbow_sum += metrics.elbow_flex_deg;

                // Legs, hips, spine, and chest must match `loco_sota` bit-exact!
                for bid in [
                    LocoBoneId::Hips,
                    LocoBoneId::Spine,
                    LocoBoneId::Chest,
                    LocoBoneId::LThigh,
                    LocoBoneId::LShin,
                    LocoBoneId::LFoot,
                    LocoBoneId::RThigh,
                    LocoBoneId::RShin,
                    LocoBoneId::RFoot,
                ] {
                    assert!(
                        pose.bone_world_pos[bid.idx()]
                            .distance(base_pose.bone_world_pos[bid.idx()])
                            < 1e-5,
                        "{weapon:?} armed-run altered loco_sota bone {bid:?}!"
                    );
                }

                // Track character-space `R_Hand` excursion relative to `RUpperArm`!
                let rel_r = base_pose.root_rot.inverse()
                    * (pose.bone_world_pos[LocoBoneId::RHand.idx()]
                        - pose.bone_world_pos[LocoBoneId::RUpperArm.idx()]);
                min_r = min_r.min(rel_r);
                max_r = max_r.max(rel_r);

                if sock.two_handed {
                    if idx >= 15 {
                        let settled_err =
                            kinetic_whip::two_handed_support_grip_error_m(pose, weapon, &sock);
                        if settled_err > max_settled_2h_err {
                            max_settled_2h_err = settled_err;
                            max_2h_err_idx = idx;
                        }
                    }
                    // Verify raw cadence-coupled IK locks the physical shaft on EVERY frame
                    // (`0..60`), and verify the post-inertializer output holds `< 4.5 cm` once
                    // the smooth C1 entry blend from unarmed sprint arms completes (`idx >= 15`)!
                    let carriage = kinetic_whip::eval_armed_run_carriage(weapon, 4.5, *gait_phase);
                    let mut raw_pose = WorldSkeletonPose::default();
                    let _ = kinetic_whip::solve_armed_run_arms_on_loco_pose(
                        &mut raw_pose,
                        base_pose,
                        &solver.spec,
                        weapon,
                        &sock,
                        &carriage,
                    );
                    let raw_err =
                        kinetic_whip::two_handed_support_grip_error_m(&raw_pose, weapon, &sock);
                    max_raw_2h_err = max_raw_2h_err.max(raw_err);
                }
            }

            let excursion_m = (max_r - min_r).length();
            let mean_elbow = elbow_sum / loco_frames.len() as f32;
            let max_2h_err = max_raw_2h_err.max(max_settled_2h_err);
            assert!(
                excursion_m >= 0.08,
                "{weapon:?} armed-run R_Hand excursion {excursion_m:.3} m must be >= 0.08 m (non-frozen!)"
            );
            assert!(
                max_pop <= 45.0,
                "{weapon:?} armed-run max joint pop {max_pop:.1}° exceeded 45°"
            );
            assert!(
                (72.0..=120.0).contains(&mean_elbow),
                "{weapon:?} armed-run mean elbow flex {mean_elbow:.1}° outside athletic [72°, 120°]"
            );
            if sock.two_handed {
                assert!(
                    max_2h_err < 0.045,
                    "{weapon:?} armed-run two-handed shaft error {max_2h_err:.3} m (raw={max_raw_2h_err:.3}, settled={max_settled_2h_err:.3} at idx={max_2h_err_idx}) exceeded 4.5 cm"
                );
            }

            // Smooth handoff into an active strike (`ArmedRun -> Strike`) must produce zero pops > 45°!
            let (last_base, _) = loco_frames.last().unwrap();
            let mut st = CombatStyleState::new(weapon);
            st.start_strike(weapon, CombatBeatKind::Light1, 0);
            let (_, m_strike) = solver.step_with_speed(
                &st,
                last_base.root_pos,
                0.0,
                BATTLE_MOTION_DT,
                4.5,
                Some(last_base),
                &flat,
            );
            assert!(
                m_strike.max_joint_pop_deg <= 45.0,
                "{weapon:?} ArmedRun -> Strike handoff popped {:.1}° (> 45°)",
                m_strike.max_joint_pop_deg
            );
        }
    }

    #[test]
    fn w21_armed_run_clears_weapon_grip_draw_without_touching_hand_props() {
        let mut sim =
            jianghu_sim::SimWorld::new(42, 32, 4, &jianghu_core::ContentRegistry::default());
        sim.set_combat_physics_v2_enabled(true);
        sim.player.combo_timer = 30;
        sim.player.vel_x_mm = 4_500;
        sim.player.vel_z_mm = 0;

        let mut app = App::new();
        app.insert_resource(SimRes(sim))
            .insert_resource(FrameSimDelta {
                seconds: BATTLE_MOTION_DT,
                move_requested: true,
            })
            .init_resource::<HeroLocoSotaRuntime>()
            .init_resource::<BattleMotionRuntime>()
            .add_systems(Update, sync_battle_motion_graph_post_anim);

        // Spawn a weapon `grip::Hand` and a separate Umbrella `grip::Hand` to verify ONLY weapon
        // draw is cleared while civic hand props remain 100% untouched.
        let weapon_draw = super::super::grip::Draw::new(
            (0, 1),
            BATTLE_MOTION_DT,
            super::super::HeroRightHandItem::Weapon,
            jianghu_core::WeaponClass::Jian,
            None,
        );
        let umbrella_draw = super::super::grip::Draw::new(
            (0, 1),
            BATTLE_MOTION_DT,
            super::super::HeroRightHandItem::HandProp(
                crate::biomech_v11::SongHandPropKind::OiledPaperUmbrella,
            ),
            jianghu_core::WeaponClass::Jian,
            None,
        );
        let e_weapon = app
            .world_mut()
            .spawn(super::super::grip::Hand {
                draw: weapon_draw,
                blade: None,
                wield: None,
            })
            .id();
        let e_umbrella = app
            .world_mut()
            .spawn(super::super::grip::Hand {
                draw: umbrella_draw,
                blade: None,
                wield: None,
            })
            .id();

        app.update();

        assert!(
            app.world()
                .resource::<BattleMotionRuntime>()
                .hero_active_last_frame,
            "armed running hero (>= 1.45 m/s with drawn weapon) must activate armed-run carriage"
        );
        assert!(
            app.world()
                .get::<super::super::grip::Hand>(e_weapon)
                .unwrap()
                .draw
                .is_none(),
            "weapon grip::Hand::draw must be cleared during armed-run so grip::Aim::new(None) cannot freeze the arm diagonally"
        );
        assert!(
            app.world()
                .get::<super::super::grip::Hand>(e_umbrella)
                .unwrap()
                .draw
                .is_some(),
            "civic HandProp (Umbrella) grip::Hand::draw must remain untouched"
        );
    }

    #[test]
    fn w23_boss_choreo_universal_21_bosses_correct_weapon_and_multibeat_poses() {
        use jianghu_sim::{
            WuxiaLegendBossId,
            wuxia_boss_gauntlet::{BossChoreoBeat, BossMartialStyleId, BossSkillMoveId},
        };

        let mut sim =
            jianghu_sim::SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());

        // 1. All 8 Legend Bosses (especially DuguJiujian #6 & Jiansheng #7!) MUST resolve to their
        //    true `martial_style().profile().weapon_family` — NEVER hardcoded `Qiang` spear!
        for id in WuxiaLegendBossId::ALL {
            let st = resolve_legend_boss_combat_style(&sim, id.index());
            assert_eq!(
                st.weapon,
                id.martial_style().profile().weapon_family,
                "Legend Boss {id:?} weapon mismatch!"
            );
        }
        assert_eq!(
            resolve_legend_boss_combat_style(&sim, WuxiaLegendBossId::DuguJiujian.index()).weapon,
            WeaponFamily::Jian
        );
        assert_eq!(
            resolve_legend_boss_combat_style(&sim, WuxiaLegendBossId::Jiansheng.index()).weapon,
            WeaponFamily::Jian
        );

        // 2. All 10 Outer Frontier Bosses (`R22–R31`) & all 3 Sacred Mountain Grandmasters resolve cleanly!
        for idx in 0..sim.outer_bosses_crypts.bosses.len() {
            let expected = BossMartialStyleId::for_outer_boss_region(
                sim.outer_bosses_crypts.bosses[idx].region,
            )
            .profile()
            .weapon_family;
            assert_eq!(resolve_outer_boss_combat_style(&sim, idx).weapon, expected);
        }
        for idx in 0..sim.mountain_trials.bosses.len() {
            let expected = sim.mountain_trials.bosses[idx]
                .kind
                .martial_style()
                .profile()
                .weapon_family;
            assert_eq!(
                resolve_mountain_boss_combat_style(&sim, idx).weapon,
                expected
            );
        }

        // 3. Verify every `BossChoreoBeat` drives distinct martial postures (zero static stance-swap!).
        let idx = WuxiaLegendBossId::Jiansheng.index();
        sim.wuxia_gauntlet.bosses[idx].engaged = true;
        sim.wuxia_gauntlet.bosses[idx]
            .domain
            .choreo
            .begin_move(BossSkillMoveId::JianshengQingyiCadence, 0);
        let feint_st = resolve_legend_boss_combat_style(&sim, idx);
        assert!(feint_st.strike_phase.is_active() || feint_st.evade_phase.is_active());

        sim.wuxia_gauntlet.bosses[idx]
            .domain
            .choreo
            .enter_active_strike_beat(0, 4, 12);
        let b0 = resolve_legend_boss_combat_style(&sim, idx);
        sim.wuxia_gauntlet.bosses[idx]
            .domain
            .choreo
            .enter_active_strike_beat(1, 4, 12);
        let b1 = resolve_legend_boss_combat_style(&sim, idx);
        assert_eq!(b0.strike_phase, StrikePhase::ActiveStrike);
        assert_ne!(
            b0.beat, b1.beat,
            "Multi-beat cadence must cycle distinct CombatBeatKind across strike beats"
        );

        sim.wuxia_gauntlet.bosses[idx]
            .domain
            .choreo
            .enter_clash_bind(8, 22);
        let clash_st = resolve_legend_boss_combat_style(&sim, idx);
        assert_eq!(clash_st.parry_phase, ParryPhase::ActiveDeflect);
        assert!(clash_st.hitstop_ticks >= 6);

        sim.wuxia_gauntlet.bosses[idx].domain.choreo.beat =
            BossChoreoBeat::GuardRecoil { ticks_left: 18 };
        let recoil_st = resolve_legend_boss_combat_style(&sim, idx);
        assert_eq!(recoil_st.hit_react.kind, HitReactKind::Stagger);
    }

    #[test]
    fn w23_active_combatant_slot_rebinds_after_scene_root_hot_swap() {
        let mut world = World::new();
        let rig_ent = world.spawn_empty().id();
        let old_chest = world.spawn(Name::new("Chest")).id();
        world.entity_mut(rig_ent).add_child(old_chest);

        let mut slot = ActiveCombatantSlot {
            occupied: true,
            rig_entity: rig_ent,
            actor_id: BOSS_ACTOR_LEGEND - 6,
            ..Default::default()
        };

        let mut state =
            bevy::ecs::system::SystemState::<(Query<&Children>, Query<&Name>)>::new(&mut world);
        {
            let (kids, names) = state.get(&world).unwrap();
            slot.bind_if_needed(&kids, &names);
        }
        assert!(slot.bones_bound);
        assert_eq!(slot.bones[LocoBoneId::Chest.idx()], Some(old_chest));

        // Simulate `SceneRoot` hot-swap (`hero_xingzhe` despawned, `song_boss_dugu_27j_fit` spawned).
        world.entity_mut(old_chest).despawn();
        let new_chest = world.spawn(Name::new("Chest")).id();
        world.entity_mut(rig_ent).add_child(new_chest);

        {
            let (kids, names) = state.get(&world).unwrap();
            slot.bind_if_needed(&kids, &names);
        }
        assert!(slot.bones_bound);
        assert_eq!(
            slot.bones[LocoBoneId::Chest.idx()],
            Some(new_chest),
            "ActiveCombatantSlot::bind_if_needed must automatically re-bind after SceneRoot hot-swap"
        );
    }

    #[test]
    fn w24_phantom_blade_strike_rom_hits_deep_pelvis_thorax_pitch_lunge_clavicle_wrist_and_offhand()
    {
        let flat = FlatGroundSampler::default();
        for (weapon, beat) in [
            (WeaponFamily::Jian, CombatBeatKind::Heavy),
            (WeaponFamily::Jian, CombatBeatKind::Ultimate),
            (WeaponFamily::Dadao, CombatBeatKind::Heavy),
        ] {
            let mut solver = CombatantBattleSolver::default();
            let mut st = CombatStyleState::new(weapon);
            st.beat = beat;
            let mut peak_pelvis = 0.0_f32;
            let mut peak_thorax = 0.0_f32;
            let mut peak_pitch = 0.0_f32;
            let mut peak_lunge = 0.0_f32;
            let mut peak_clav = 0.0_f32;
            let mut peak_offhand = 0.0_f32;
            let mut max_pop = 0.0_f32;
            let mut blade_arc_deg = 0.0_f32;
            let mut prev_blade: Option<Vec3> = None;

            for (phase, ticks) in [
                (StrikePhase::Anticipation, 14usize),
                (StrikePhase::ActiveStrike, 12usize),
                (StrikePhase::FollowThrough, 10usize),
                (StrikePhase::CancelRecovery, 8usize),
            ] {
                st.strike_phase = phase;
                for i in 0..ticks {
                    st.strike_progress_bps = (((i as f32 + 0.5) / ticks as f32) * 10_000.0) as u16;
                    let head_rest = solver
                        .spec
                        .bone(LocoBoneId::Head)
                        .map(|b| b.rest_char_rot)
                        .unwrap_or(Quat::IDENTITY);
                    let (pose, m) =
                        solver.step(&st, Vec3::ZERO, 0.0, BATTLE_MOTION_DT, None, &flat);
                    peak_pelvis = peak_pelvis.max(m.pelvis_yaw_deg.abs());
                    peak_thorax = peak_thorax.max(m.thorax_yaw_deg.abs());
                    peak_pitch = peak_pitch.max(m.rom.spine_pitch_deg);
                    peak_lunge = peak_lunge.max(m.lunge_disp_m);
                    peak_clav = peak_clav.max(m.rom.clavicle_elev_deg.abs());
                    peak_offhand = peak_offhand.max(m.rom.offhand_counter_deg);
                    max_pop = max_pop.max(m.max_joint_pop_deg);
                    if matches!(
                        phase,
                        StrikePhase::ActiveStrike | StrikePhase::FollowThrough
                    ) {
                        if let Some(prev) = prev_blade {
                            blade_arc_deg += prev
                                .dot(m.emitted_blade_dir)
                                .clamp(-1.0, 1.0)
                                .acos()
                                .to_degrees();
                        }
                        prev_blade = Some(m.emitted_blade_dir);
                    }
                    // Horizon-locked head stabilization check: head stays steady near level!
                    let head_delta = (pose.bone_world_rot[LocoBoneId::Head.idx()]
                        * head_rest.inverse())
                    .normalize();
                    let (_, head_pitch, _) = head_delta.to_euler(EulerRot::YXZ);
                    assert!(
                        head_pitch.to_degrees().abs() <= 10.0,
                        "{weapon:?}/{beat:?} head pitch {:.1}° must stay horizon-locked",
                        head_pitch.to_degrees()
                    );
                }
            }

            assert!(
                (36.0..=56.0).contains(&peak_pelvis),
                "{weapon:?}/{beat:?} peak_pelvis {peak_pelvis:.1}° out of deep ROM band"
            );
            assert!(
                (58.0..=85.0).contains(&peak_thorax),
                "{weapon:?}/{beat:?} peak_thorax {peak_thorax:.1}° out of deep ROM band"
            );
            assert!(
                (24.0..=48.0).contains(&peak_pitch),
                "{weapon:?}/{beat:?} peak_pitch {peak_pitch:.1}° out of deep coil band"
            );
            assert!(
                peak_lunge >= 0.25,
                "{weapon:?}/{beat:?} peak_lunge {peak_lunge:.3} m must reach >= 0.25 m"
            );
            assert!(
                peak_clav >= 14.0,
                "{weapon:?}/{beat:?} peak_clav {peak_clav:.1}° must engage 3-axis clavicle ROM"
            );
            assert!(
                blade_arc_deg >= 145.0,
                "{weapon:?}/{beat:?} active+follow sweep arc {blade_arc_deg:.1}° too shallow"
            );
            if weapon == WeaponFamily::Jian {
                assert!(
                    peak_offhand >= 90.0,
                    "Jian asymmetric off-hand counterbalance {peak_offhand:.1}° must sweep >= 90°"
                );
            }
            assert!(
                max_pop < 45.0,
                "{weapon:?}/{beat:?} max_joint_pop_deg {max_pop:.1}° must stay < 45°/tick"
            );
        }
    }

    #[test]
    fn w24_low_trailing_blade_evade_braced_parry_recoil_stumble_backstep_and_40deg_turnout() {
        assert!((MAX_FOOT_YAW_TWIST_RAD.to_degrees() - 40.0).abs() < 1e-3);

        // 1. Low trailing-blade lateral evade (`1:50`): deep crouch `-0.27..-0.30 m`, trailing blade behind hip.
        for dir in [
            EvadeDirection::Left,
            EvadeDirection::Right,
            EvadeDirection::Forward,
        ] {
            let mut st = CombatStyleState::new(WeaponFamily::Jian);
            st.evade_dir = dir;
            st.evade_phase = EvadePhase::Glide;
            st.evade_progress_bps = 5_000;
            let frame = eval_evade_kinematics(&st);
            assert!(!frame.static_scissor_lock);
            assert!(
                -frame.pelvis_offset_char.y >= 0.265,
                "evade {dir:?} crouch {:.3} m must drop deeply toward -0.30 m",
                -frame.pelvis_offset_char.y
            );
            assert!(
                frame.blade_dir_char.z < -0.80 && frame.blade_dir_char.y.abs() < 0.25,
                "evade {dir:?} blade {:?} must trail near-horizontally behind hip",
                frame.blade_dir_char
            );
        }

        // 2. Full-body braced `ParryRecoil` (`3:15`): `upper_body_only = false`, deep braced drop.
        let mut sim =
            jianghu_sim::SimWorld::new(2026, 64, 8, &jianghu_core::ContentRegistry::default());
        sim.player.combat_style_state.weapon = WeaponFamily::Jian;
        sim.player.combat_style_state.parry_phase = ParryPhase::ParryRecoil;
        let recoil = eval_parry_kinematics(&sim.player.combat_style_state, 0.5);
        assert!(
            !recoil.upper_body_only,
            "ParryRecoil must be full-body braced"
        );
        assert!(-recoil.pelvis_offset_char.y >= 0.22);
        assert!(
            !hero_battle_keeps_loco_lower_body(&sim),
            "ParryRecoil must own full lower-body braced stance"
        );
        sim.player.combat_style_state.parry_phase = ParryPhase::GuardRaise;
        assert!(
            hero_battle_keeps_loco_lower_body(&sim),
            "Walking GuardRaise must remain compatible with loco_sota legs"
        );

        // 3. Directional stumble backstep on `Stagger` and `KnockbackArc`.
        for kind in [HitReactKind::Stagger, HitReactKind::KnockbackArc] {
            let mut st = CombatStyleState::new(WeaponFamily::Jian);
            st.apply_hit_react(kind, 0, 2_000, 9_000);
            st.hit_react.ticks_remaining = st.hit_react.total_ticks / 2;
            let frame = eval_hit_react_kinematics(&st.hit_react, 0.0);
            assert!(!frame.upper_body_only);
            let peak_lift = frame.l_foot_lift_m.max(frame.r_foot_lift_m);
            assert!(
                peak_lift >= 0.075,
                "{kind:?} must lift rear foot during directional stumble backstep (got {peak_lift:.3} m)"
            );
            assert!(
                frame.r_foot_char.z < -0.25 || frame.l_foot_char.z < -0.05,
                "{kind:?} must displace stumble foot backward"
            );
        }
    }

    #[test]
    fn w24_boss_airborne_pounce_tuck_contrapposto_stalk_and_full_body_contract_c_telemetry() {
        let flat = FlatGroundSampler::default();
        let mut solver = CombatantBattleSolver::default();
        let st = CombatStyleState::new(WeaponFamily::Dadao);

        // 1. Low crouched contrapposto stalking vs airborne high-knee pounce tuck contrast (`0:27` vs `2:38`)!
        let mut stalk_drop = 0.0_f32;
        for _ in 0..20 {
            let (_, m) = solver.step_boss(
                &st,
                BossMotionMode::ContrappostoStalk,
                Vec3::ZERO,
                0.0,
                BATTLE_MOTION_DT,
                &flat,
            );
            stalk_drop = stalk_drop.max(m.rom.pelvis_drop_m);
        }
        assert!(
            stalk_drop >= 0.16,
            "Boss contrapposto stalking must drop pelvis deeply (got {stalk_drop:.3} m)"
        );

        let mut pounce_min_drop = 1.0_f32;
        let mut pounce_peak_knee = 0.0_f32;
        for i in 0..16 {
            let u = (i as f32 + 0.5) / 16.0;
            let (_, m) = solver.step_boss(
                &st,
                BossMotionMode::AirbornePounceTuck {
                    progress_01: u,
                    is_windup: true,
                },
                Vec3::ZERO,
                0.0,
                BATTLE_MOTION_DT,
                &flat,
            );
            pounce_min_drop = pounce_min_drop.min(m.rom.pelvis_drop_m);
            pounce_peak_knee = pounce_peak_knee.max(m.l_knee_deg.max(m.r_knee_deg));
        }
        assert!(
            pounce_min_drop <= -0.14,
            "Boss airborne pounce must lift pelvis above standing height (got {pounce_min_drop:.3} m)"
        );
        assert!(
            stalk_drop - pounce_min_drop >= 0.34,
            "Boss vertical pelvis travel contrast must span >= 0.34 m (got {:.3} m)",
            stalk_drop - pounce_min_drop
        );
        assert!(
            pounce_peak_knee >= 65.0,
            "Boss airborne pounce tuck must drive high-knee flexion >= 65° (got {pounce_peak_knee:.1}°)"
        );
    }

    #[test]
    fn w25_blade_ground_body_clearance_and_boss_portrait_contrapposto() {
        let flat = FlatGroundSampler::default();
        let pelvis = Vec3::new(0.0, 0.94, 0.0);
        let head = Vec3::new(0.0, 1.66, 0.0);
        let ground_y = 0.0;

        // 1. All 7 weapon families strictly enforce tip.y >= ground_y + 0.08 m and polearm butt clearance!
        for weapon in [
            WeaponFamily::Jian,
            WeaponFamily::Dadao,
            WeaponFamily::Qiang,
            WeaponFamily::Tiegon,
            WeaponFamily::Shuangbi,
            WeaponFamily::Tieshan,
            WeaponFamily::Unarmed,
        ] {
            let tip_len = kinetic_whip::weapon_tip_length_m(weapon);
            let butt_len = kinetic_whip::weapon_butt_length_m(weapon);
            // Adversarial downward floor plunge aimed straight into the cobblestones!
            let (hand_c, dir_c) = kinetic_whip::clamp_blade_ground_and_body_clearance(
                weapon,
                Vec3::new(-0.28, 0.65, 0.25),
                Vec3::new(0.10, -0.92, 0.38).normalize(),
                pelvis,
                head,
                ground_y,
            );
            if tip_len > 0.01 {
                let tip_y = hand_c.y + dir_c.y * tip_len;
                assert!(
                    tip_y >= ground_y + kinetic_whip::WEAPON_GROUND_CLEARANCE_M - 1e-3,
                    "{weapon:?} tip_y={tip_y:.3} plunged below ground clearance"
                );
                if butt_len >= 0.20 {
                    let butt_y = hand_c.y - dir_c.y * butt_len;
                    assert!(
                        butt_y >= ground_y + kinetic_whip::WEAPON_GROUND_CLEARANCE_M - 1e-3,
                        "{weapon:?} butt_y={butt_y:.3} plunged below ground clearance"
                    );
                }
            }

            // Adversarial inward slash aimed directly across actor's groin/thigh/chest!
            let (hand_b, dir_b) = kinetic_whip::clamp_blade_ground_and_body_clearance(
                weapon,
                Vec3::new(-0.26, 0.92, 0.04),
                Vec3::new(0.95, -0.15, -0.02).normalize(),
                pelvis,
                head,
                ground_y,
            );
            if tip_len > 0.01 {
                let mid_p = hand_b + dir_b * (tip_len * 0.35).min(0.40);
                let d_axis = Vec2::new(mid_p.x - pelvis.x, mid_p.z - pelvis.z).length();
                assert!(
                    d_axis >= 0.14,
                    "{weapon:?} shaft must deflect clear of torso centerline (got {d_axis:.3} m)"
                );
            }
        }

        // 2. Boss PortraitContrapposto holds calm upright stance with relaxed arms (< 28° abd, NOT 50° A-pose!).
        let mut solver = CombatantBattleSolver::default();
        let st = CombatStyleState::new(WeaponFamily::Qiang);
        let mut last_rom = None;
        for _ in 0..24 {
            let (_, m) = solver.step_boss(
                &st,
                BossMotionMode::PortraitContrapposto,
                Vec3::ZERO,
                0.0,
                BATTLE_MOTION_DT,
                &flat,
            );
            last_rom = Some(m.rom);
        }
        let rom = last_rom.expect("portrait contrapposto metrics");
        assert!(
            rom.shoulder_abd_deg < 28.0,
            "Portrait boss arms must relax downward (~14°, < 28°), NOT rigid 50° bind A-pose (got {:.1}°)",
            rom.shoulder_abd_deg
        );
        assert!(
            rom.pelvis_drop_m < 0.08,
            "Portrait contrapposto must remain upright & dignified (pelvis_drop={:.3} m)",
            rom.pelvis_drop_m
        );

        // 3. Fluid curved armed-run turn inertia (`#1507`): blade lags smoothly during turns with 0 joint pops!
        let db = crate::loco_sota::motion_match::MotionDatabase::build();
        let mut loco = crate::loco_sota::LocoSotaController::for_hm08(1.0);
        for tick in 1..=20u64 {
            let inp = crate::loco_sota::LocoInput {
                tick,
                dt_s: BATTLE_MOTION_DT,
                root_pos: Vec3::new(0.0, 0.0, tick as f32 * 4.6 * BATTLE_MOTION_DT),
                vel_world: Vec3::new(0.0, 0.0, 4.6),
                facing_yaw: 0.0,
                intent: crate::loco_sota::LocoIntent::Sprint,
                ..default()
            };
            loco.step(&inp, &db, &flat);
        }
        let base_pose = &loco.last_pose;
        let mut run_solver = CombatantBattleSolver::default();
        let mut straight_dir = Vec3::Z;
        let mut curved_dir = Vec3::Z;
        for step in 0..16 {
            let phase = (step as f32 / 16.0).fract();
            let (_, m_s) = run_solver.step_armed_run_carriage_with_turn(
                WeaponFamily::Jian,
                4.6,
                phase,
                0.0,
                BATTLE_MOTION_DT,
                base_pose,
            );
            straight_dir = m_s.emitted_blade_dir;
        }
        for step in 0..16 {
            let phase = (step as f32 / 16.0).fract();
            let (_, m_c) = run_solver.step_armed_run_carriage_with_turn(
                WeaponFamily::Jian,
                4.6,
                phase,
                3.2,
                BATTLE_MOTION_DT,
                base_pose,
            );
            assert!(
                m_c.max_joint_pop_deg < 42.0,
                "Fluid armed-run turning must stay pop-free (got {:.1}°)",
                m_c.max_joint_pop_deg
            );
            curved_dir = m_c.emitted_blade_dir;
        }
        let lag_angle_deg = straight_dir.angle_between(curved_dir).to_degrees();
        assert!(
            (4.0..=32.0).contains(&lag_angle_deg),
            "Armed-run turn inertia must produce fluid blade lag/follow-through (got {lag_angle_deg:.1}°)"
        );
    }

    #[test]
    fn w25p2_reacting_npcs_never_sink_knees_and_hero_guard_clears_adjacent_skulls() {
        let flat = FlatGroundSampler::default();
        // 1. Stagger / KnockbackArc / CollapseFall on a tall BanditRaider (archetype 3, 1.025x)
        //    must keep hips >= 0.68 m and both knees >= 0.25 m above stone (zero knee-deep burial!)
        //    AND tuck arms protectively forward (zero 90° T-pose lateral airplane flail!).
        let mut solver =
            CombatantBattleSolver::new(RigSkeletonSpec::canonical_hm08(archetype_stature_scale(3)));
        for kind in [
            HitReactKind::Flinch,
            HitReactKind::Stagger,
            HitReactKind::KnockbackArc,
            HitReactKind::CollapseFall,
        ] {
            let mut st = CombatStyleState::new(WeaponFamily::Jian);
            st.apply_hit_react(kind, 0, 2_400, 9_000);
            for tick in 0..20 {
                st.hit_react.ticks_remaining = st.hit_react.total_ticks.saturating_sub(tick);
                let (pose, _) = solver.step(&st, Vec3::ZERO, 0.0, BATTLE_MOTION_DT, None, &flat);
                assert!(
                    pose.hips_world_pos.y >= 0.66,
                    "{kind:?} dropped hips into stone: y={:.3} m",
                    pose.hips_world_pos.y
                );
                let l_knee_y = pose.bone_world_pos[LocoBoneId::LShin.idx()].y;
                let r_knee_y = pose.bone_world_pos[LocoBoneId::RShin.idx()].y;
                assert!(
                    l_knee_y >= 0.24 && r_knee_y >= 0.24,
                    "{kind:?} sunk knees into cobblestones: L={l_knee_y:.3}, R={r_knee_y:.3}"
                );
                let l_hand_x = pose.bone_world_pos[LocoBoneId::LHand.idx()].x.abs();
                let r_hand_x = pose.bone_world_pos[LocoBoneId::RHand.idx()].x.abs();
                assert!(
                    l_hand_x <= 0.44 && r_hand_x <= 0.44,
                    "{kind:?} flung arms into wide 90° T-pose: Lx={l_hand_x:.3}, Rx={r_hand_x:.3}"
                );
            }
        }

        // 2. Hero drawn ready-guard near an adjacent NPC elevates blade safely above skull height!
        let mut sim =
            jianghu_sim::SimWorld::new(2027, 64, 8, &jianghu_core::ContentRegistry::default());
        sim.player.x_mm = 0;
        sim.player.z_mm = 0;
        sim.agents.rel_x_mm[0] = 0;
        sim.agents.rel_z_mm[0] = 1_100; // 1.1 m directly ahead along +Z (facing_yaw = 0)
        sim.agents.ai_state[0] = 0;
        sim.agents.anim_state[0] = 0;
        sim.agents.faction[0] = jianghu_core::Faction::Civilian as u8;
        assert!(has_close_npc_in_front_arc(&sim, 0.0, 1.85));

        let mut hero_solver = CombatantBattleSolver::default();
        let (_, safe_m) = hero_solver.step_ready_guard_with_safety(
            WeaponFamily::Jian,
            Vec3::ZERO,
            0.0,
            BATTLE_MOTION_DT,
            None,
            &flat,
            false,
            true,
        );
        assert!(
            safe_m.emitted_blade_dir.y >= 0.78,
            "Close-quarters drawn Jian must elevate steeply clear of adjacent skulls (y={:.3})",
            safe_m.emitted_blade_dir.y
        );
    }

    #[test]
    fn w25p2_xiongba_spear_and_shaolin_staff_clear_boss_torso_and_outer_plazas_stay_grounded() {
        let pelvis = Vec3::new(0.0, 1.02, 0.0);
        let head = Vec3::new(0.0, 1.82, 0.0);
        // 1. Adversarial Xiongba spear & Shaolin staff crossing chest/belly must deflect >= 0.24 m clear!
        for weapon in [WeaponFamily::Qiang, WeaponFamily::Tiegon] {
            let (hand_c, dir_c) = kinetic_whip::clamp_blade_ground_and_body_clearance_with_radius(
                weapon,
                Vec3::new(-0.24, 1.04, 0.08),
                Vec3::new(0.86, -0.18, -0.46).normalize(),
                pelvis,
                head,
                0.0,
                kinetic_whip::POLEARM_BODY_CAPSULE_RADIUS_M,
            );
            let butt = kinetic_whip::weapon_butt_length_m(weapon);
            let tip = kinetic_whip::weapon_tip_length_m(weapon);
            for k in 0..=12 {
                let s = -butt + (tip + butt) * (k as f32 / 12.0);
                let p = hand_c + dir_c * s;
                if p.y >= 0.40 && p.y <= 1.88 {
                    let d_axis = Vec2::new(p.x - pelvis.x, p.z - pelvis.z).length();
                    assert!(
                        d_axis >= 0.24,
                        "{weapon:?} shaft at s={s:.2} pierced boss torso (dist={d_axis:.3} m < 0.24 m)"
                    );
                }
            }
        }

        // 2. Outer plaza ground sampler preserves Cangzhou (3.2 m) & Wuchang (8.4 m) boss elevations!
        let sim =
            jianghu_sim::SimWorld::new(2027, 64, 8, &jianghu_core::ContentRegistry::default());
        let base_sampler =
            SceneGroundSampler::new(&sim, None, crate::loco_sota::FootSurface::Stone, false);
        for (bx, bz, elev) in [(1_550.0_f32, -3_740.0_f32, 3.2_f32), (-398.0, 1_755.0, 8.4)] {
            let outer_sampler = OuterPlazaGroundSampler {
                inner: &base_sampler,
                fallback_y: elev,
            };
            let mut solver = CombatantBattleSolver::new(RigSkeletonSpec::canonical_hm08(1.075));
            let st = CombatStyleState::new(WeaponFamily::Qiang);
            let hips_y = {
                let (pose, _) = solver.step_boss(
                    &st,
                    BossMotionMode::ContrappostoStalk,
                    Vec3::new(bx, elev, bz),
                    0.0,
                    BATTLE_MOTION_DT,
                    &outer_sampler,
                );
                pose.hips_world_pos.y
            };
            let hm08 = solver.current_hm08_pose();
            assert!(
                (hips_y - elev) >= 0.72,
                "Outer boss at ({bx}, {elev}, {bz}) sank below plaza (hips_y={hips_y:.3})",
            );
            assert!(
                hm08.hips_local_pos.y >= 0.72,
                "Outer boss local Hips.y sank underground (hips_local_y={:.3})",
                hm08.hips_local_pos.y
            );
        }
    }
}
