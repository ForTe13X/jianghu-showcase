//! **Wave-20 (`M128`, Track `W20-2`) Heavy Wuxia Combat Whip, Socket-Inverted Cutting-Edge
//! Wrist Solver, Two-Handed Grip IK, World-Space Foot-Pin Stepping & Martial Ready-Guard**
//!
//! Pure zero-allocation biomechanical module called by `actors/battle_motion.rs`:
//! 1. **Exact `grip::Palm::axis` Socket Inversion & Cutting-Edge Tangent Alignment (`C1`)**:
//!    Explicitly inverts the active weapon's `grip::socket(class, offhand)` rotation so the real
//!    3D rendered blade axis (`hand_world_rot * socket_rot * Vec3::Y`) tracks `world_blade_dir`
//!    with `< 0.5°` skew AND leads with the weapon's true cutting edge (`+X` on `Dadao`/`Shuangbi`,
//!    `-X` on offhand `Shuangbi`, symmetric `±X` on `Jian`/`Tieshan`) aligned along the
//!    instantaneous slash velocity tangent — distributing forearm pronation across `UpperArm`
//!    (`32%`), `Forearm` (`62%`), and `Hand` (`100%`) to prevent cuff-pinch collapse.
//! 2. **Analytic `C¹`-Continuous Proximal-to-Distal Kinetic Whip (`C2` & `C4`)**:
//!    Evaluates `Anticipation -> ActiveStrike -> FollowThrough -> CancelRecovery` as a single
//!    smooth global strike timeline with staggered **Hips (`35–48 ms` lead) -> Thorax (`20–30 ms`
//!    lead) -> Shoulder/Elbow -> Distal Wrist/Blade whip** so `InertializerC1` NEVER fires across
//!    internal strike phases and peak angular velocity stays crisp (`650–1,650°/s`) with zero
//!    `38°/tick` saturation and zero wild `5,500°/s` bat-flailing.
//! 3. **Full-Body Step-In Lunge, World-Space Foot Pinning, Dynamic Clavicles & True Weapon
//!    Identity (`C3`, `C5`, `C6`)**:
//!    - Full-body planted stepping on standing/slow `Light1`/`Light2` (and additive pelvis twist
//!      when sprinting), with rear-foot world XZ pinning and lead-foot `+8..13 cm` anticipation
//!      step lift -> hard `ActiveStrike` stomp (`0` ski-sliding, `< 5 mm` gap on `29.1°` slopes).
//!    - Dynamic per-beat clavicles (`+15°` overhead lift -> `+13°` forward cleave/thrust
//!      protraction) and deeper torso commitment (`±44°` pelvis, `±72°` thorax, `+26°` cleave pitch).
//!    - True two-handed IK grip locking `L_Hand` millimeter-exact onto the `Dadao` lower hilt /
//!      pommel (`-0.16 m`) and `Qiang`/`Tiegon` forward shaft (`+0.46..0.52 m`) using exact
//!      `grip::socket(class, true)` alignment; poised Chinese *Jianjue* (`剑诀`) counter-torque
//!      left off-hand for `Jian` (zero airplane T-pose); grounded linear driving thrusts (`刺/扎`)
//!      for `Qiang`; and a weapon-specific **Martial Ready-Guard** stance for combat idle pauses.

use bevy::prelude::*;
use jianghu_core::WeaponClass;
use jianghu_sim::combat_style::{
    CombatBeatKind, CombatStyleState, StrikePhase, WeaponFamily, combat_style_spec,
};
use std::f32::consts::{FRAC_PI_2, PI};

use super::super::combat_pose::weapon_grip_spec;
use super::super::grip::{self, support_station};
use super::{BATTLE_MOTION_DT, BattleKinematicsFrame, MAX_FOOT_YAW_TWIST_RAD};
use crate::loco_sota::{
    LocoBoneId, RigSkeletonSpec, WorldSkeletonPose, basis_from_y_and_z_hint, solve_living_leg_ik,
};

/// Crisp `C¹` transition constant (`52 ms`, strictly inside `InertializerC1`'s `[0.05, 0.35]`)
/// used ONLY on discontinuous macro combat transitions (Loco <-> Combat, Strike <-> Evade/Parry,
/// or combo beat change — NEVER between phases of the same strike!).
pub const COMBAT_MACRO_INERTIAL_TAU_S: f32 = 0.052;

/// Horizontal root speed ceiling (`m/s`) below which `upper_body_only_capable` light strikes
/// (`Jian Light1/Light2`) execute FULL-BODY planted step-in footwork instead of locking hips to
/// idle legs! Above this speed, running legs stay owned by `loco_sota` with additive pelvis twist.
pub const STANDING_FULLBODY_STRIKE_SPEED_MPS: f32 = 1.25;

/// Ready-guard hold duration (`s`) after a strike/evade/parry completes while weapon remains drawn
/// and combatant stands still (`speed < 0.55 m/s`), eliminating upright civilian attention snaps!
pub const COMBAT_READY_GUARD_HOLD_S: f32 = 1.65;

/// Post-evade momentum deceleration grace window (`s`) during which residual coast velocity after
/// `EvadeForward/Left/Right/Backward` seamlessly enters grounded Martial Ready-Guard instead of
/// flashing feet-together civilian idle (strictly yields whenever the player inputs movement!).
pub const POST_EVADE_GUARD_SETTLE_S: f32 = 0.28;

/// Minimum horizontal ground speed (`m/s`) at which `BattleMotionGraph` takes ownership of the
/// Hero's weapon-drawn running arms with stride-cadence bob & counter-sway (`W21-3`), preventing
/// downstream `grip::Reach` from freezing the weapon arm into a static diagonal stick!
pub const ARMED_RUN_MIN_SPEED_MPS: f32 = 1.45;

/// Active weapon socket metadata used by the cutting-edge wrist solver and two-handed grip IK.
#[derive(Clone, Copy, Debug)]
pub struct WeaponSocketConfig {
    /// Local transform of the weapon model under `R_Hand` (main hand) in meters.
    pub main_socket: Transform,
    /// Local transform of the offhand weapon or two-handed support grip under `L_Hand`.
    pub offhand_socket: Transform,
    /// Local cutting-edge axis in weapon GLB space (`+X` for `Dadao`/`Shuangbi`/`Jian`/`Tieshan`,
    /// `-X` for `shuangbi_offhand.glb`).
    pub main_edge_local: Vec3,
    pub offhand_edge_local: Vec3,
    /// True when both `+edge` and `-edge` cut symmetrically (`Jian`, `Tieshan`, `Qiang`, `Tiegon`),
    /// permitting anatomical wrist-comfort sign selection within `±90°` forearm pronation.
    pub double_edged: bool,
    /// True when the weapon uses a two-handed grip (`Dadao`, `Qiang`, `Tiegon`).
    pub two_handed: bool,
    /// Signed offset along weapon `+Y` from primary right-hand grip station to left-hand support
    /// station (`-0.16 m` pommel for `Dadao`, `+0.50 m` for `Qiang`, `+0.48 m` for `Tiegon`).
    pub support_offset_along_blade_m: f32,
    /// Right-palm grasp center in `R_Hand` local space (meters).
    pub main_palm_center_local: Vec3,
    /// Left-palm grasp center in `L_Hand` local space (meters).
    pub left_palm_center_local: Vec3,
}

impl Default for WeaponSocketConfig {
    fn default() -> Self {
        Self::for_family(WeaponFamily::Jian)
    }
}

/// Maps `jianghu_sim::WeaponFamily` cleanly to `jianghu_core::WeaponClass` (`None` for `Unarmed`).
#[inline]
#[must_use]
pub const fn weapon_family_to_class(family: WeaponFamily) -> Option<WeaponClass> {
    match family {
        WeaponFamily::Jian => Some(WeaponClass::Jian),
        WeaponFamily::Dadao => Some(WeaponClass::Dadao),
        WeaponFamily::Qiang => Some(WeaponClass::Qiang),
        WeaponFamily::Tieshan => Some(WeaponClass::Tieshan),
        WeaponFamily::Tiegon => Some(WeaponClass::Tiegon),
        WeaponFamily::Shuangbi => Some(WeaponClass::Shuangbi),
        WeaponFamily::Unarmed => None,
    }
}

/// Canonical forged-weapon socket configuration derived directly from `actors/grip.rs::socket`
/// and `steel/grip.rs::GripStations` (with optional live `HeroWeaponVisual` transform override).
#[must_use]
pub fn resolve_weapon_socket_config(
    family: WeaponFamily,
    live_main_socket_override: Option<Transform>,
) -> WeaponSocketConfig {
    let mut cfg = WeaponSocketConfig::for_family(family);
    if let Some(tf) = live_main_socket_override
        && tf.rotation.is_normalized()
        && tf.translation.is_finite()
    {
        cfg.main_socket = Transform::from_translation(tf.translation).with_rotation(tf.rotation);
        // Reconstruct palm center back from live socket translation (`socket = palm_center + axis * back`).
        if let Some(wc) = weapon_family_to_class(family) {
            let back = weapon_grip_spec(wc).primary_grip_back_m;
            let axis = (tf.rotation * Vec3::Y).normalize_or(Vec3::Y);
            cfg.main_palm_center_local = tf.translation - axis * back;
        }
    }
    cfg
}

impl WeaponSocketConfig {
    #[must_use]
    pub fn for_family(family: WeaponFamily) -> Self {
        let Some(wc) = weapon_family_to_class(family) else {
            return Self {
                main_socket: Transform::IDENTITY,
                offhand_socket: Transform::IDENTITY,
                main_edge_local: Vec3::X,
                offhand_edge_local: Vec3::NEG_X,
                double_edged: true,
                two_handed: false,
                support_offset_along_blade_m: 0.0,
                main_palm_center_local: Vec3::new(-0.042, 0.085, 0.0),
                left_palm_center_local: Vec3::new(0.042, 0.085, 0.0),
            };
        };
        let main_socket = grip::socket(wc, false);
        let offhand_socket = grip::socket(wc, true);
        let spec = weapon_grip_spec(wc);
        let main_axis = (main_socket.rotation * Vec3::Y).normalize_or(Vec3::Y);
        let left_axis = (offhand_socket.rotation * Vec3::Y).normalize_or(Vec3::Y);
        let main_palm_center = main_socket.translation - main_axis * spec.primary_grip_back_m;
        let left_palm_center = offhand_socket.translation - left_axis * spec.primary_grip_back_m;
        // The support station is measured from the guard. Use the same
        // point for the shared reach budget and the actual left wrist.
        let support_delta = if spec.two_handed {
            support_station(wc) + spec.primary_grip_back_m
        } else {
            0.
        };
        let double_edged = matches!(
            family,
            WeaponFamily::Jian | WeaponFamily::Tieshan | WeaponFamily::Qiang | WeaponFamily::Tiegon
        );
        Self {
            main_socket,
            offhand_socket,
            main_edge_local: Vec3::X,
            offhand_edge_local: if family == WeaponFamily::Shuangbi {
                Vec3::NEG_X
            } else {
                Vec3::X
            },
            double_edged,
            two_handed: spec.two_handed,
            support_offset_along_blade_m: support_delta,
            main_palm_center_local: main_palm_center,
            left_palm_center_local: left_palm_center,
        }
    }
}

/// Macro-action transition key EXCLUDING `strike_phase` and `evade_phase` so `InertializerC1`
/// NEVER chokes contiguous phases of the same strike (`Anticipation -> ActiveStrike ->
/// FollowThrough -> CancelRecovery`) or evade (`Launch -> Glide -> BrakeSettle`)!
#[inline]
#[must_use]
pub const fn pack_macro_transition_key(state: &CombatStyleState, ready_guard: bool) -> u32 {
    let w = state.weapon as u32;
    if state.hit_react.is_collapse_fall() {
        return 0x5000 | ((state.hit_react.kind as u32) << 4) | w;
    }
    if matches!(
        state.hit_react.kind,
        jianghu_sim::combat_style::HitReactKind::Stagger
            | jianghu_sim::combat_style::HitReactKind::KnockbackArc
    ) {
        return 0x4000 | ((state.hit_react.kind as u32) << 4) | w;
    }
    if state.evade_phase.is_active() {
        return 0x3000 | ((state.evade_dir as u32) << 4) | w;
    }
    if state.strike_phase.is_active() {
        return 0x2000 | ((state.beat as u32) << 4) | w;
    }
    if !matches!(
        state.parry_phase,
        jianghu_sim::combat_style::ParryPhase::None
    ) {
        return 0x1000 | ((state.parry_phase as u32) << 4) | w;
    }
    if state.hit_react.is_active() {
        return 0x4800 | ((state.hit_react.kind as u32) << 4) | w;
    }
    if ready_guard {
        return 0x0800 | w;
    }
    w
}

/// Distinct macro transition key for cadence-coupled weapon-drawn running carriage (`W21-3`)
/// so `InertializerC1` blends smoothly across `ReadyGuard <-> ArmedRun <-> Strike/Evade`.
#[inline]
#[must_use]
pub const fn pack_armed_run_transition_key(weapon: WeaponFamily) -> u32 {
    0x0400 | (weapon as u32)
}

/// Smoothstep (`C¹`) on `[0, 1]`.
#[inline]
fn s3(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Quintic smootherstep (`C²`) on `[0, 1]`.
#[inline]
fn s5(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}

/// Asymmetric explosive whip ease (`C¹`, zero velocity at `0` & `1`, sharp whip peak around
/// `t ≈ 0.58–0.65`!) delivering real martial coil-hold -> late snap acceleration -> firm arrest!
#[inline]
fn whip_ease(t: f32, power: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    let p = power.clamp(1.15, 2.20);
    // Warp parameter `x^p` inside quintic S-curve so early release builds torque and late mid-arc
    // snaps crisply into impact while maintaining exact zero derivatives at `0` and `1`!
    s5(x.powf(p))
}

/// Evaluates one proximal-to-distal kinetic channel on the unified strike timeline `t_sec`
/// (`[0, t_total]`) with guaranteed `C¹` continuity across ALL 4 strike phases!
///
/// Curve landmarks:
/// - `[0, t_launch_start]`: coiled drawback (`0 -> -coil_amp`, decelerating into tense load)
/// - `[t_launch_start, t_launch_end]`: explosive whip (`-coil_amp -> +follow_amp`)
/// - `[t_launch_end, t_hold_end]`: committed momentum overshoot (`+follow_amp + overshoot`) & recoil
/// - `[t_hold_end, t_total]`: smooth recovery settle toward martial ready-guard (`-> settle_end`)
#[allow(clippy::too_many_arguments)]
#[inline]
fn eval_whip_channel(
    t: f32,
    t_launch_start: f32,
    t_launch_end: f32,
    t_hold_end: f32,
    t_total: f32,
    coil_amp: f32,
    follow_amp: f32,
    overshoot_amp: f32,
    settle_end: f32,
    whip_power: f32,
    pre_stretch: f32,
) -> f32 {
    if t <= t_launch_start {
        let u = (t / t_launch_start.max(1e-4)).clamp(0.0, 1.0);
        // Fast draw back into tense coiled hold (concavely decelerating near `u = 1`).
        let coil = 1.0 - (1.0 - u).powf(2.2);
        // Optional subtle stretch-shortening lag right before release (distal wrist trails hips!).
        let extra = pre_stretch * s3(((u - 0.55) / 0.45).clamp(0.0, 1.0));
        -(coil_amp * coil + extra)
    } else if t <= t_launch_end {
        let u = ((t - t_launch_start) / (t_launch_end - t_launch_start).max(1e-4)).clamp(0.0, 1.0);
        let start_v = -(coil_amp + pre_stretch);
        let w = whip_ease(u, whip_power);
        start_v + (follow_amp - start_v) * w
    } else if t <= t_hold_end {
        let u = ((t - t_launch_end) / (t_hold_end - t_launch_end).max(1e-4)).clamp(0.0, 1.0);
        // Committed arc carry-through peaking near `u = 0.42`, then elastic recoil settle.
        let arch = (u * PI).sin();
        follow_amp + overshoot_amp * arch * (1.0 - 0.25 * u)
    } else {
        let u = ((t - t_hold_end) / (t_total - t_hold_end).max(1e-4)).clamp(0.0, 1.0);
        let s = s5(u);
        follow_amp + (settle_end - follow_amp) * s
    }
}

/// Evaluates the exact continuous timeline time `t_cur` (`s`) and phase boundaries from
/// `(StrikeSpec, strike_phase, strike_progress_bps)`.
#[inline]
#[must_use]
pub fn strike_timeline_seconds(state: &CombatStyleState) -> (f32, f32, f32, f32, f32) {
    let spec = combat_style_spec(state.weapon).strike(state.beat);
    let dt = BATTLE_MOTION_DT;
    let t_ant = f32::from(spec.anticipation_ticks.max(2)) * dt;
    let t_act = f32::from(spec.active_ticks.max(3)) * dt;
    let t_fol = f32::from(spec.follow_through_ticks.max(2)) * dt;
    let t_rec = f32::from(spec.cancel_recovery_ticks.max(2)) * dt;
    let prog = (f32::from(state.strike_progress_bps) / 10_000.0).clamp(0.0, 1.0);

    let t_cur = match state.strike_phase {
        StrikePhase::Anticipation => prog * t_ant,
        StrikePhase::ActiveStrike => t_ant + prog * t_act,
        StrikePhase::FollowThrough => t_ant + t_act + prog * t_fol,
        StrikePhase::CancelRecovery => t_ant + t_act + t_fol + prog * t_rec,
        StrikePhase::None => 0.0,
    };
    (t_cur, t_ant, t_act, t_fol, t_rec)
}

/// Sampled staggered proximal-to-distal kinetic whip channels at one instant of a strike.
#[derive(Clone, Copy, Debug)]
pub struct KineticWhipChannels {
    /// Pelvis / Hip rotation drive (`[-1.0 coil .. +1.15 follow-through]`) — FIRES FIRST!
    pub hip_u: f32,
    /// Thorax / Ribcage counter-torque drive — trails hips by `~25 ms`, leads wrist by `~28 ms`!
    pub chest_u: f32,
    /// Shoulder / Upper-arm swing drive — trails thorax by `~15 ms`!
    pub arm_u: f32,
    /// Distal Wrist / Blade whip drive — trails hips by `~50 ms`, snaps explosively at impact!
    pub wrist_u: f32,
    /// Forward step-in lunge displacement (`m`) of pelvis along `+Z`.
    pub lunge_z: f32,
    /// Additional kinetic stance crouch drop (`m`) during coil/stomp.
    pub crouch_add: f32,
    /// Lead-foot step lift (`m`) peaking `+0.08..0.13 m` in `Anticipation`, stomping to `0.0` at `ActiveStrike`!
    pub lead_foot_lift_m: f32,
    /// Lead-foot forward step advance fraction (`0.0` ready stance -> `1.0` full lunge plant).
    pub lead_foot_advance_01: f32,
    /// Normalized whip intensity (`0..1`) peaking in mid-`ActiveStrike` (for blade edge velocity).
    pub active_whip_intensity: f32,
    /// Follow the sampled (possibly frozen) strike clock all the way into guard.
    recover: f32,
}

/// Evaluates the staggered `C¹`-continuous proximal-to-distal whip channels at continuous time `t_cur`.
#[must_use]
pub fn eval_kinetic_whip_channels(
    state: &CombatStyleState,
    t_cur_override: Option<f32>,
) -> KineticWhipChannels {
    let (t_raw, t_ant, t_act, t_fol, t_rec) = strike_timeline_seconds(state);
    let t_total = t_ant + t_act + t_fol + t_rec;
    let t = t_cur_override.unwrap_or(t_raw).clamp(0.0, t_total);

    let heavy_weight = matches!(
        state.beat,
        CombatBeatKind::Heavy | CombatBeatKind::Light3 | CombatBeatKind::Ultimate
    ) || matches!(state.weapon, WeaponFamily::Dadao | WeaponFamily::Tiegon);

    // True proximal-to-distal temporal stagger (seconds):
    // Hips begin firing 35–48 ms BEFORE wrist release (`t_ant * 0.56`), Thorax follows ~22 ms
    // later (`t_ant * 0.78`), Arm follows ~14 ms later (`t_ant * 0.92`), Wrist snaps from `t_ant`
    // (with stretch-shortening pre-coil!) peaking right across `ActiveStrike`!
    let t_hip_start = (t_ant * 0.54).max(BATTLE_MOTION_DT);
    let t_hip_end = t_ant + t_act * 0.58;

    let t_chest_start = (t_ant * 0.76).max(t_hip_start + 0.014);
    let t_chest_end = t_ant + t_act * 0.80;

    let t_arm_start = (t_ant * 0.90).max(t_chest_start + 0.012);
    let t_arm_end = t_ant + t_act * 0.96;

    let t_wrist_start = t_ant.max(t_arm_start + 0.010);
    let t_wrist_end = t_ant + t_act * 1.06;

    let t_hold_end = t_ant + t_act + t_fol;

    let whip_pow = if heavy_weight { 1.55 } else { 1.38 };
    let settle_guard = -0.22_f32; // Settle into bladed martial ready-guard, NOT square `0.0`!

    let hip_u = eval_whip_channel(
        t,
        t_hip_start,
        t_hip_end,
        t_hold_end,
        t_total,
        1.00,
        1.02,
        0.10,
        settle_guard,
        1.22,
        0.0,
    );
    let chest_u = eval_whip_channel(
        t,
        t_chest_start,
        t_chest_end,
        t_hold_end,
        t_total,
        1.08,
        1.10,
        0.14,
        settle_guard * 1.15,
        1.34,
        0.04,
    );
    let arm_u = eval_whip_channel(
        t,
        t_arm_start,
        t_arm_end,
        t_hold_end,
        t_total,
        1.06,
        1.06,
        0.12,
        settle_guard * 0.85,
        whip_pow,
        0.06,
    );
    let wrist_u = eval_whip_channel(
        t,
        t_wrist_start,
        t_wrist_end,
        t_hold_end,
        t_total,
        1.04,
        1.12,
        0.15,
        settle_guard * 0.75,
        whip_pow + 0.14,
        0.12,
    );

    // Forward lunge weight transfer + athletic crouch compression driven by hips & stomp!
    // Wave-24 (`M132`) Phantom Blade Zero deep commitment: `0.26–0.38 m` step-in lunge excursion!
    let lunge_scale = match state.beat {
        CombatBeatKind::Lunge => 0.36,
        CombatBeatKind::Heavy | CombatBeatKind::Ultimate => 0.32,
        CombatBeatKind::Riposte => 0.30,
        CombatBeatKind::Light3 => 0.28,
        CombatBeatKind::Light1 | CombatBeatKind::Light2 => 0.24,
    };
    let lunge_drive = ((hip_u + 1.0) * 0.5).clamp(0.0, 1.15);
    let lunge_z = -0.068 * (1.0 - lunge_drive).max(0.0) + lunge_scale * s3(lunge_drive);

    // Stomp compression peaks as the lead foot slams down entering `ActiveStrike`.
    let stomp_u = ((t - t_ant * 0.75) / (t_act * 0.90).max(1e-4)).clamp(0.0, 1.0);
    let stomp_drop = 0.064 * (stomp_u * PI).sin();
    let crouch_add = 0.044
        * s3((t / t_ant.max(1e-4)).clamp(0.0, 1.0))
        * (1.0 - 0.45 * s3(((t - t_hold_end) / t_rec.max(1e-4)).clamp(0.0, 1.0)))
        + stomp_drop;

    // Lead-foot step arc: lifts cleanly `+0.085..0.125 m` during `Anticipation`, then plants hard
    // (`0.0 m`) right at `ActiveStrike` onset (`t >= t_ant`) for a grounded martial stomp!
    let step_peak_m = match state.beat {
        CombatBeatKind::Heavy | CombatBeatKind::Lunge | CombatBeatKind::Ultimate => 0.122,
        CombatBeatKind::Light3 | CombatBeatKind::Riposte => 0.105,
        CombatBeatKind::Light1 | CombatBeatKind::Light2 => 0.088,
    };
    let (lead_foot_lift_m, lead_foot_advance_01) = if t < t_ant {
        let u = (t / t_ant.max(1e-4)).clamp(0.0, 1.0);
        // Parabolic step lift starting at `u=0.10`, peaking at `u=0.55`, stomping cleanly to `0.0` at `u=1.0`.
        let lift_u = ((u - 0.08) / 0.92).clamp(0.0, 1.0);
        (step_peak_m * (lift_u * PI).sin(), s3(lift_u))
    } else if t <= t_hold_end {
        (0.0, 1.0)
    } else {
        let u = ((t - t_hold_end) / t_rec.max(1e-4)).clamp(0.0, 1.0);
        (0.0, 1.0 - 0.40 * s3(u))
    };

    let active_whip_intensity = if t >= t_ant && t <= t_ant + t_act {
        let u = ((t - t_ant) / t_act.max(1e-4)).clamp(0.0, 1.0);
        (u * PI).sin().powf(0.65)
    } else {
        0.0
    };

    KineticWhipChannels {
        hip_u,
        chest_u,
        arm_u,
        wrist_u,
        lunge_z,
        crouch_add,
        lead_foot_lift_m,
        lead_foot_advance_01,
        active_whip_intensity,
        recover: s3((t - t_hold_end) / t_rec),
    }
}

/// Minimum vertical clearance (`m`) separating every weapon tip (and polearm butt) from ground/floor
/// surfaces (`W25-2`: zero flagstones, stoves, bridge planks, or stairs skewered by weapons!).
pub const WEAPON_GROUND_CLEARANCE_M: f32 = 0.08;
/// Protective cylindrical radius (`m`) around the actor's thigh-to-crown spine preventing blades
/// from cutting through the actor's own legs, groin, breastplate, or shoulders.
pub const WEAPON_BODY_CAPSULE_RADIUS_M: f32 = 0.20;
/// Widened protective cylindrical radius (`m`) for armored polearm bosses (`Xiongba` `1.24x`,
/// `Shaolin Abbot` `1.14x`) so long spear/staff shafts never slice their own chest or belly (`P2-8`).
pub const POLEARM_BODY_CAPSULE_RADIUS_M: f32 = 0.30;

/// Real-world authored blade/tip reach (`m`) measured along the weapon's `+Y` axis from `R_Hand` grip
/// across all 7 Northern Song weapon families (`W25-2`).
#[inline]
#[must_use]
pub const fn weapon_tip_length_m(weapon: WeaponFamily) -> f32 {
    match weapon {
        WeaponFamily::Qiang => 2.15,
        WeaponFamily::Tiegon => 1.85,
        WeaponFamily::Dadao => 1.25,
        WeaponFamily::Jian => 1.10,
        WeaponFamily::Shuangbi => 0.55,
        WeaponFamily::Tieshan => 0.45,
        WeaponFamily::Unarmed => 0.0,
    }
}

/// Rear shaft/pommel extension (`m`) behind `R_Hand` grip along `-Y` (critical for `Qiang` & `Tiegon`).
#[inline]
#[must_use]
pub const fn weapon_butt_length_m(weapon: WeaponFamily) -> f32 {
    match weapon {
        WeaponFamily::Qiang => 0.55,
        WeaponFamily::Tiegon => 0.55,
        WeaponFamily::Dadao => 0.24,
        WeaponFamily::Jian => 0.14,
        WeaponFamily::Shuangbi | WeaponFamily::Tieshan => 0.10,
        WeaponFamily::Unarmed => 0.0,
    }
}

/// Deterministic zero-allocation blade-vs-ground (`tip.y >= ground_y + 0.08 m`, polearm butt
/// `>= ground_y + 0.08 m`) and blade-vs-body torso/thigh/shoulder capsule deflection (`W25-2`).
/// Leaves valid poses that already clear the floor and body capsule 100% unchanged!
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn clamp_blade_ground_and_body_clearance(
    weapon: WeaponFamily,
    hand_w: Vec3,
    blade_dir_w: Vec3,
    pelvis_w: Vec3,
    head_w: Vec3,
    ground_y: f32,
) -> (Vec3, Vec3) {
    clamp_blade_ground_and_body_clearance_with_radius(
        weapon,
        hand_w,
        blade_dir_w,
        pelvis_w,
        head_w,
        ground_y,
        WEAPON_BODY_CAPSULE_RADIUS_M,
    )
}

/// Same as [`clamp_blade_ground_and_body_clearance`], with an explicit torso-capsule radius
/// (allowing armored polearm bosses like `Xiongba` & `Shaolin Abbot` to enforce `0.30 m` clearance
/// while keeping slender Hero `Qiang` thrusts 100% un-deflected at `0.20 m`!).
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn clamp_blade_ground_and_body_clearance_with_radius(
    weapon: WeaponFamily,
    mut hand_w: Vec3,
    blade_dir_w: Vec3,
    pelvis_w: Vec3,
    head_w: Vec3,
    ground_y: f32,
    body_radius_m: f32,
) -> (Vec3, Vec3) {
    let tip_len = weapon_tip_length_m(weapon);
    if tip_len <= 0.01 {
        return (hand_w, blade_dir_w.normalize_or(Vec3::Z));
    }
    let butt_len = weapon_butt_length_m(weapon);
    let mut dir = blade_dir_w.normalize_or(Vec3::Z);

    // 1. Keep grip safely above ground floor (`>= ground_y + 0.22 m`).
    let min_hand_y = ground_y + 0.22;
    if hand_w.y < min_hand_y {
        hand_w.y = min_hand_y;
    }

    // 2. Torso / thigh / shoulder capsule deflection (`A = mid-thigh`, `B = crown`).
    let is_polearm = matches!(weapon, WeaponFamily::Qiang | WeaponFamily::Tiegon);
    let body_radius = body_radius_m.max(WEAPON_BODY_CAPSULE_RADIUS_M);
    let armored_polearm = is_polearm && body_radius > WEAPON_BODY_CAPSULE_RADIUS_M + 1e-3;
    let cap_a = Vec3::new(
        pelvis_w.x,
        (pelvis_w.y - 0.38).max(ground_y + 0.12),
        pelvis_w.z,
    );
    let cap_b = Vec3::new(head_w.x, head_w.y + 0.12, head_w.z);
    let ab = cap_b - cap_a;
    let ab_len_sq = ab.length_squared().max(1e-4);

    // Check blade shaft stations from near-guard out to tip (and full rear butt for polearms).
    let sample_start = if is_polearm { -butt_len } else { 0.18 };
    let steps = if armored_polearm { 14usize } else { 8usize };
    let passes = if armored_polearm { 3usize } else { 1usize };
    for _ in 0..passes {
        let mut worst_pen = 0.0_f32;
        let mut worst_s = 0.0_f32;
        let mut escape_dir = Vec3::ZERO;
        for k in 0..=steps {
            let frac = k as f32 / steps as f32;
            let s = sample_start + (tip_len - sample_start) * frac;
            if !armored_polearm && s.abs() < 0.14 {
                continue;
            }
            let p = hand_w + dir * s;
            let t = ((p - cap_a).dot(ab) / ab_len_sq).clamp(0.0, 1.0);
            let closest = cap_a + ab * t;
            let delta = p - closest;
            let horiz = Vec3::new(delta.x, 0.0, delta.z);
            let dist = horiz.length();
            if dist < body_radius {
                let pen = body_radius - dist;
                if pen > worst_pen {
                    worst_pen = pen;
                    worst_s = s;
                    let hand_out = Vec3::new(hand_w.x - closest.x, 0.0, hand_w.z - closest.z);
                    escape_dir = if armored_polearm {
                        if hand_out.length_squared() > 1e-3 {
                            hand_out.normalize()
                        } else if dist > 1e-3 {
                            horiz / dist
                        } else {
                            Vec3::NEG_X
                        }
                    } else if dist > 1e-3 {
                        horiz / dist
                    } else if hand_out.length_squared() > 1e-4 {
                        hand_out.normalize()
                    } else {
                        Vec3::X
                    };
                }
            }
        }
        if worst_pen <= 1e-4 {
            break;
        }
        let max_nudge = if armored_polearm { 0.18 } else { 0.10 };
        let nudge = (worst_pen + 0.035).min(max_nudge);
        hand_w += escape_dir * (nudge * if armored_polearm { 0.65 } else { 0.45 });
        let pivot_sign = if armored_polearm && worst_s < -0.05 {
            -1.0_f32
        } else {
            1.0_f32
        };
        let steer_gain = if armored_polearm {
            worst_pen * 3.2 + 0.24
        } else {
            worst_pen * 2.2 + 0.18
        };
        dir = (dir + escape_dir * (pivot_sign * steer_gain)).normalize_or(dir);
    }

    // 3. Strict weapon-tip ground clearance (`tip.y >= ground_y + 0.08 m`).
    let min_tip_y = ground_y + WEAPON_GROUND_CLEARANCE_M;
    let tip_y = hand_w.y + dir.y * tip_len;
    if tip_y < min_tip_y {
        let req_y = ((min_tip_y - hand_w.y) / tip_len).clamp(-0.98, 0.96);
        let horiz = Vec2::new(dir.x, dir.z);
        let h_len = horiz.length();
        let target_h = (1.0 - req_y * req_y).max(0.0).sqrt();
        if h_len > 1e-4 {
            let h_unit = horiz / h_len;
            dir = Vec3::new(h_unit.x * target_h, req_y, h_unit.y * target_h).normalize_or(Vec3::Y);
        } else {
            dir = Vec3::Y;
        }
    }

    // 4. Strict rear polearm/handle butt clearance (`butt.y >= ground_y + 0.08 m`).
    if butt_len >= 0.20 {
        let butt_y = hand_w.y - dir.y * butt_len;
        if butt_y < min_tip_y {
            let max_y = ((hand_w.y - min_tip_y) / butt_len).clamp(-0.96, 0.96);
            if dir.y > max_y {
                let horiz = Vec2::new(dir.x, dir.z);
                let h_len = horiz.length();
                let target_h = (1.0 - max_y * max_y).max(0.0).sqrt();
                if h_len > 1e-4 {
                    let h_unit = horiz / h_len;
                    dir = Vec3::new(h_unit.x * target_h, max_y, h_unit.y * target_h)
                        .normalize_or(Vec3::Z);
                }
            }
        }
    }

    (hand_w, dir)
}

/// Evaluates a grounded, bladed, weapon-specific **Martial Ready-Guard Stance** for combat idle
/// pauses (`#1201` Visual Gap #1 & `#1207` Item 2):
/// - Wide split base (`~0.44 m` front-to-back, `~0.33 m` lateral), loaded `~22°–26°` knees,
/// - `32°` bladed combat torso with eyes locked forward on opponent,
/// - Organic `0.38 Hz` combat breathing & micro-poise (never frozen mannequin!),
/// - Weapon-specific martial guard (angled middle Jian guard + *Jianjue*, two-handed Dadao/Qiang/
///   Tiegon guard, crouched twin Shuangbi, poised Tieshan) — ZERO upright candle-at-nose!
#[must_use]
pub fn eval_martial_ready_guard(weapon: WeaponFamily, breath_time_s: f32) -> BattleKinematicsFrame {
    let breath = (breath_time_s * 0.38 * std::f32::consts::TAU).sin();
    let sway = (breath_time_s * 0.21 * std::f32::consts::TAU).cos();
    let crouch_m = 0.108 + 0.008 * breath;
    let r_sh = Vec3::new(-0.19, 1.36 - crouch_m, 0.02);
    let l_sh = Vec3::new(0.19, 1.36 - crouch_m, 0.02);

    let (
        pelvis_yaw,
        chest_yaw,
        fwd_pitch,
        r_hand,
        l_hand,
        blade_dir,
        off_dir,
        r_pole,
        l_pole,
        grip_curl,
        l_clav,
        r_clav,
    ) = match weapon {
        WeaponFamily::Dadao => {
            // Heavy two-handed right-flank ready guard centered near chest/belt midline so BOTH
            // palms lock comfortably inside the linear IK zone (`< 5 mm` grip error!).
            let rh = r_sh + Vec3::new(0.15, -0.12 + 0.012 * breath, 0.28);
            let bd = Vec3::new(0.24, 0.58 + 0.03 * breath, 0.778).normalize();
            let lh = rh - bd * 0.16;
            (
                -0.32,
                -0.48,
                0.15,
                rh,
                lh,
                bd,
                bd,
                Vec3::new(-0.70, -0.62, -0.34).normalize(),
                Vec3::new(0.62, -0.66, -0.40).normalize(),
                [0.92, 0.94],
                Vec3::new(0.06, -0.10, -0.04),
                Vec3::new(0.08, -0.06, 0.06),
            )
        }
        WeaponFamily::Qiang | WeaponFamily::Tiegon => {
            // Grounded two-handed couched spear/staff ready stance pointing squarely at opponent!
            let rh = r_sh + Vec3::new(-0.16, -0.28 + 0.010 * breath, 0.10);
            let bd = Vec3::new(0.08, 0.12 + 0.02 * breath, 0.985).normalize();
            let sep = if weapon == WeaponFamily::Qiang {
                0.46
            } else {
                0.44
            };
            let lh = rh + bd * sep;
            (
                -0.42,
                -0.64,
                0.14,
                rh,
                lh,
                bd,
                bd,
                Vec3::new(-0.76, -0.58, -0.28).normalize(),
                Vec3::new(0.68, -0.66, -0.30).normalize(),
                [0.90, 0.92],
                Vec3::new(0.05, -0.64 - 0.09, -0.04),
                Vec3::new(0.06, -0.64 + 0.11, 0.05),
            )
        }
        WeaponFamily::Shuangbi => {
            // Low crouched twin-dagger assassin guard.
            let rh = r_sh + Vec3::new(-0.14, -0.22 + 0.012 * breath, 0.34);
            let lh = l_sh + Vec3::new(0.16, -0.18 - 0.010 * breath, 0.38);
            (
                -0.30,
                -0.46,
                0.20,
                rh,
                lh,
                Vec3::new(0.22, 0.30, 0.92).normalize(),
                Vec3::new(-0.26, 0.34, 0.90).normalize(),
                Vec3::new(-0.74, -0.58, -0.34).normalize(),
                Vec3::new(0.74, -0.58, -0.34).normalize(),
                [0.90, 0.92],
                Vec3::new(0.06, 0.08, -0.05),
                Vec3::new(0.06, -0.08, 0.05),
            )
        }
        WeaponFamily::Tieshan => {
            // Poised Song iron-fan guard across center line.
            let rh = r_sh + Vec3::new(-0.06, -0.14 + 0.012 * breath, 0.38);
            let lh = l_sh + Vec3::new(0.18, -0.20, 0.24);
            (
                -0.32,
                -0.50,
                0.10,
                rh,
                lh,
                Vec3::new(0.26, 0.44, 0.86).normalize(),
                Vec3::new(-0.20, 0.28, 0.94).normalize(),
                Vec3::new(-0.72, -0.60, -0.34).normalize(),
                Vec3::new(0.72, -0.60, -0.34).normalize(),
                [0.24, 0.88],
                Vec3::new(0.04, -0.06, -0.04),
                Vec3::new(0.05, 0.08, 0.04),
            )
        }
        WeaponFamily::Unarmed => {
            let rh = r_sh + Vec3::new(-0.10, -0.16 + 0.012 * breath, 0.36);
            let lh = l_sh + Vec3::new(0.08, -0.10 + 0.010 * breath, 0.42);
            (
                -0.32,
                -0.52,
                0.14,
                rh,
                lh,
                Vec3::new(0.14, 0.28, 0.95).normalize(),
                Vec3::new(-0.14, 0.32, 0.94).normalize(),
                Vec3::new(-0.68, -0.66, -0.30).normalize(),
                Vec3::new(0.68, -0.66, -0.30).normalize(),
                [0.72, 0.82],
                Vec3::new(0.05, 0.06, -0.04),
                Vec3::new(0.05, -0.06, 0.04),
            )
        }
        WeaponFamily::Jian => {
            // Classic Song Wuxia Middle Jian Guard (`W25-P2`, `P2-3`): poised right sword angled
            // slightly steeper & closer to Hero's right flank so the blade tip clears adjacent
            // citizen skulls & chests instead of poking forward horizontally at head height!
            let rh = r_sh + Vec3::new(-0.12, -0.16 + 0.014 * breath, 0.27);
            let lh = l_sh + Vec3::new(0.08 + 0.02 * sway, -0.14 - 0.010 * breath, 0.30);
            let bd = Vec3::new(0.10 + 0.02 * sway, 0.62 + 0.03 * breath, 0.778).normalize();
            (
                -0.34,
                -0.56,
                0.12,
                rh,
                lh,
                bd,
                Vec3::new(-0.18, 0.36, 0.91).normalize(),
                Vec3::new(-0.72, -0.60, -0.34).normalize(),
                Vec3::new(0.70, -0.62, -0.34).normalize(),
                [0.24, 0.92],
                Vec3::new(0.04, 0.08, -0.04),
                Vec3::new(0.04, -0.06, 0.04),
            )
        }
    };

    let [chest_euler, neck_euler, head_euler] = super::forward_gaze(
        Vec3::new(fwd_pitch + 0.022 * breath, chest_yaw, -0.05),
        Vec3::new(
            -(fwd_pitch + 0.022 * breath) * 0.44,
            -chest_yaw * 0.44,
            0.022,
        ),
        Vec3::new(
            -(fwd_pitch + 0.022 * breath) * 0.54,
            -chest_yaw * 0.54,
            0.027,
        ),
    );
    BattleKinematicsFrame {
        pelvis_offset_char: Vec3::new(0.012 * sway, -crouch_m, 0.02),
        pelvis_euler: Vec3::new(fwd_pitch * 0.35, pelvis_yaw + 0.02 * sway, -0.03),
        spine_euler: Vec3::new(
            fwd_pitch * 0.72,
            pelvis_yaw * 0.55 + chest_yaw * 0.45,
            -0.04,
        ),
        chest_euler,
        neck_euler,
        head_euler,
        l_clavicle_euler: l_clav,
        r_clavicle_euler: r_clav,
        r_hand_char: r_hand,
        l_hand_char: l_hand,
        blade_dir_char: blade_dir,
        offhand_blade_dir_char: off_dir,
        slash_tangent_char: Vec3::new(0.85, -0.35, 0.38).normalize(),
        offhand_slash_tangent_char: Vec3::new(-0.85, -0.35, 0.38).normalize(),
        r_elbow_pole_char: r_pole,
        l_elbow_pole_char: l_pole,
        // Grounded wide split martial stance (`~0.48 m` front-back, loaded knees `~28°`, `±40°` turnout).
        l_foot_char: Vec3::new(0.17, 0.0, 0.24),
        r_foot_char: Vec3::new(-0.18, 0.0, -0.24),
        l_foot_yaw_delta: (0.22_f32).clamp(-MAX_FOOT_YAW_TWIST_RAD, MAX_FOOT_YAW_TWIST_RAD),
        r_foot_yaw_delta: (-0.48_f32).clamp(-MAX_FOOT_YAW_TWIST_RAD, MAX_FOOT_YAW_TWIST_RAD),
        l_foot_lift_m: 0.0,
        r_foot_lift_m: 0.0,
        grip_curl,
        upper_body_only: false,
        static_scissor_lock: false,
        is_two_handed_grip: matches!(
            weapon,
            WeaponFamily::Dadao | WeaponFamily::Qiang | WeaponFamily::Tiegon
        ),
    }
}

/// Evaluates the full Wave-20 (`W20-2`) 4-phase kinetic whip strike kinematics across all 7
/// Northern Song weapon families (`C2`, `C3`, `C4`, `C5`, `C6`):
/// - Unified analytic `C¹` proximal-to-distal whip (`hip -> thorax -> arm -> distal wrist`),
/// - Dynamic per-beat clavicles & deep torso commitment (`±44°` pelvis, `±72°` thorax, `+26°` lean),
/// - Instantaneous cutting-edge velocity tangent (`slash_tangent_char`) computed directly from
///   analytical time-derivative of `blade_dir_char` so the sharp edge ALWAYS leads the cut,
/// - True two-handed `Dadao` & `Qiang`/`Tiegon` grip geometry, grounded linear `Qiang` thrusts
///   (`刺/扎`), poised Chinese *Jianjue* (`剑诀`) left off-hand (zero airplane T-pose),
/// - Explicit lead-foot anticipation step lift (`+8..13 cm`) -> hard `ActiveStrike` stomp!
#[must_use]
pub fn eval_w20_strike_kinematics(
    state: &CombatStyleState,
    vib_phase: f32,
    t_cur_override: Option<f32>,
) -> BattleKinematicsFrame {
    strike_at(state, vib_phase, t_cur_override, 0.)
}

pub(super) fn strike_at(
    state: &CombatStyleState,
    vib_phase: f32,
    t_cur_override: Option<f32>,
    breath_time_s: f32,
) -> BattleKinematicsFrame {
    let style = combat_style_spec(state.weapon);
    let spec = style.strike(state.beat);
    let sweep_deg = f32::from(spec.arc_sweep_deg_x10) * 0.1;
    let dir_sign = if sweep_deg < 0.0 { -1.0_f32 } else { 1.0_f32 };

    // Wave-24 (`M132`) *Phantom Blade Zero* sweeping martial arc (`> 180°`–`240°`, up to `4.19 rad`)
    // distributed sequentially across Pelvis (`±54°`) -> Thorax (`±82°`) -> Clavicles (`±24°`) ->
    // Shoulder/Arm -> Distal Wrist Snap (`±30°`) so peak blade velocity hits crisp martial snap
    // while every individual joint stays well below `38°/tick`!
    let sweep_rad = (sweep_deg.abs().to_radians() * 1.28).clamp(1.10, 4.19);

    let ch = eval_kinetic_whip_channels(state, t_cur_override);

    // Beat archetype cut planes: overhead heavy cleave, diagonal forehand/backhand, linear thrust.
    let (cut_elev_start, cut_elev_end, thrust_bias, crouch_base, windup_arch) = match state.beat {
        CombatBeatKind::Light1 => (0.42, -0.28, 0.16, 0.125, 0.06),
        CombatBeatKind::Light2 => (-0.26, 0.38, 0.18, 0.130, 0.04),
        CombatBeatKind::Light3 => (0.58, -0.40, 0.22, 0.162, 0.13),
        CombatBeatKind::Heavy => (0.92, -0.50, 0.16, 0.192, 0.21),
        CombatBeatKind::Lunge => (0.08, 0.02, 0.88, 0.185, 0.06),
        CombatBeatKind::Riposte => (0.14, -0.08, 0.74, 0.155, 0.08),
        CombatBeatKind::Ultimate => (0.80, -0.46, 0.26, 0.205, 0.19),
    };

    let (weapon_coil_scale, weapon_reach_m, weapon_elev_bias, two_handed, dual_wield) =
        match state.weapon {
            WeaponFamily::Jian => (1.08, 0.50, 0.06, false, false),
            WeaponFamily::Dadao => (1.30, 0.45, 0.22, true, false),
            WeaponFamily::Qiang => (1.04, 0.48, -0.02, true, false),
            WeaponFamily::Tieshan => (1.12, 0.46, 0.12, false, false),
            WeaponFamily::Tiegon => (1.24, 0.46, 0.06, true, false),
            WeaponFamily::Shuangbi => (1.16, 0.46, -0.04, false, true),
            WeaponFamily::Unarmed => (1.10, 0.51, 0.04, false, false),
        };

    // Hitstop impact-freeze micro-shudder along perpendicular cut plane (`>= 12 mm` hand recoil!).
    let (vib_pos, vib_rot) = if state.hitstop_ticks > 0 {
        let amp_m = (f32::from(state.hitstop_micro_amp_mm.max(8)) * 0.001).clamp(0.008, 0.022);
        let osc = vib_phase.sin();
        (
            Vec3::new(
                osc * amp_m * dir_sign,
                osc.abs() * amp_m * 0.35,
                -osc * amp_m * 0.65,
            ),
            osc * 0.048 * dir_sign,
        )
    } else {
        (Vec3::ZERO, 0.0)
    };

    // Deep Wave-24 *Phantom Blade Zero* hip/spine/thorax commitment:
    // - Pelvis: up to `±54°` (`±0.942 rad`)
    // - Thorax: up to `±82°` (`±1.431 rad`)
    // - Pitch: open-chest `-18°` (`-0.314 rad`) arch on overhead windup -> `+45°` (`+0.785 rad`) coil!
    let pelvis_yaw = (0.68 * weapon_coil_scale * ch.hip_u * dir_sign).clamp(-0.942, 0.942);
    let spine_yaw = (0.90 * weapon_coil_scale * (0.45 * ch.hip_u + 0.55 * ch.chest_u) * dir_sign
        + vib_rot * 0.5)
        .clamp(-1.20, 1.20);
    let chest_yaw =
        (1.12 * weapon_coil_scale * ch.chest_u * dir_sign + vib_rot).clamp(-1.431, 1.431);

    let coil_neg = (-ch.chest_u).max(0.0);
    let strike_pos = ch.chest_u.max(0.0);
    let forward_pitch = (0.14 - (windup_arch * 1.45) * coil_neg
        + (0.42 + 0.20 * thrust_bias) * strike_pos)
        .clamp(-0.314, 0.785);
    let torso_roll = (0.18 * ch.chest_u * dir_sign).clamp(-0.32, 0.32);

    // Dynamic 3-axis per-beat clavicles (`±24°` = `±0.42 rad` protraction/elevation):
    // Overhead windup elevates & retracts shoulder (`+23°` lift), cleave/thrust drives deep forward
    // protraction (`+22°` forward) and shoulder drop — zero frozen coat-hanger!
    let elev_t = ((ch.arm_u + 1.0) * 0.5).clamp(0.0, 1.0);
    let arm_elev = cut_elev_start * (1.0 - elev_t) + cut_elev_end * elev_t + weapon_elev_bias;
    let overhead_lift = (arm_elev.max(0.0) * 0.44).clamp(0.0, 0.40);
    let protract = (0.36 * strike_pos - 0.28 * coil_neg).clamp(-0.36, 0.40);
    let r_clavicle_euler = Vec3::new(
        (0.06 + 0.16 * strike_pos - 0.14 * overhead_lift).clamp(-0.24, 0.32),
        (chest_yaw * 0.85 + protract * dir_sign).clamp(-1.55, 1.55),
        (0.05 + overhead_lift - 0.14 * strike_pos).clamp(-0.22, 0.42),
    );
    let l_clavicle_euler = if two_handed {
        Vec3::new(
            (0.06 + 0.14 * strike_pos - 0.12 * overhead_lift).clamp(-0.22, 0.30),
            (chest_yaw * 0.85 - protract * 0.45 * dir_sign).clamp(-1.55, 1.55),
            (-0.05 - overhead_lift * 0.88 + 0.12 * strike_pos).clamp(-0.40, 0.22),
        )
    } else {
        // Expressive Jianjue counter-retraction & elevation on left scapula!
        Vec3::new(
            (0.05 - 0.10 * strike_pos).clamp(-0.20, 0.20),
            (chest_yaw * 0.70 - 0.28 * strike_pos * dir_sign).clamp(-1.45, 1.45),
            (-0.05 - 0.18 * (1.0 - elev_t) - 0.12 * strike_pos).clamp(-0.38, 0.16),
        )
    };

    let total_crouch = (crouch_base + ch.crouch_add).clamp(0.10, 0.28);
    let r_shoulder_char = Vec3::new(-0.19, 1.36 - total_crouch, 0.02 + ch.lunge_z * 0.55);
    let l_shoulder_char = Vec3::new(0.19, 1.36 - total_crouch, 0.02 + ch.lunge_z * 0.55);
    // Distal wrist lag/snap (`±30°` = `±0.52 rad`) from proximal-to-distal differential!
    let wrist_snap_rad = ((ch.wrist_u - ch.arm_u) * 0.52).clamp(-0.52, 0.52);

    let is_spear_thrust = matches!(state.weapon, WeaponFamily::Qiang)
        && matches!(
            state.beat,
            CombatBeatKind::Light1
                | CombatBeatKind::Light3
                | CombatBeatKind::Lunge
                | CombatBeatKind::Riposte
        );
    let is_sword_thrust = !two_handed
        && !dual_wield
        && matches!(state.beat, CombatBeatKind::Lunge | CombatBeatKind::Riposte);

    // Evaluate right hand, blade axis, AND exact analytical slash velocity tangent (`d(blade)/dt`)!
    let (r_hand_char, blade_dir_char, slash_tangent_char) = if is_spear_thrust {
        // Grounded two-handed linear Qiang thrust (`刺/扎`):
        // Rear right hand chambers by right hip (`z = -0.06`), drives linearly `+0.46 m` straight
        // forward along target line while executing a crisp controlled martial corkscrew twist
        // (`拦拿扎`) peaking `650–1,450°/s` (ZERO wild `5,505°/s` baseball-bat flailing!).
        let drive_01 = ((ch.arm_u + 1.0) * 0.5).clamp(0.0, 1.15);
        let twist_u = ((ch.wrist_u + 1.0) * 0.5).clamp(0.0, 1.15);
        let z_ext = -0.06 + 0.44 * s3(drive_01.min(1.0)) + 0.04 * (drive_01 - 1.0).max(0.0);
        let hand = r_shoulder_char
            + Vec3::new(
                -0.14 + 0.07 * (twist_u * PI).sin(),
                -0.28 + 0.09 * drive_01,
                z_ext,
            )
            + vib_pos;
        // Controlled lance-tip cone (`±18°` corkscrew deflect-and-pierce) keeping spear dead online!
        // Keep the parry and release on the tip itself, even with a
        // supporting shoulder that no longer swings through the shaft.
        let cork = (ch.wrist_u * 1.22).clamp(-1.4, 1.4);
        let blade = Vec3::new(
            0.305 * cork.sin() * dir_sign,
            0.08 + 0.16 * cork.cos(),
            0.96,
        )
        .normalize();
        let tangent = Vec3::new(0.305 * cork.cos() * dir_sign, -0.16 * cork.sin(), 0.)
            .normalize_or(Vec3::X * dir_sign);
        (hand, blade, tangent)
    } else if is_sword_thrust {
        // Linear piercing Jian lunge/riposte (`刺剑`): coiled low-right -> explosive full reach!
        let drive_01 = ((ch.arm_u + 1.0) * 0.5).clamp(0.0, 1.12);
        let hand = r_shoulder_char
            + Vec3::new(
                -0.14 + 0.18 * drive_01 * dir_sign,
                -0.18 + 0.14 * drive_01,
                0.10 + 0.40 * drive_01,
            )
            + vib_pos;
        let tip_sweep = ch.wrist_u * 0.42 * dir_sign;
        let blade = Vec3::new(tip_sweep.sin() * 0.48, 0.14 - 0.08 * drive_01, 0.94).normalize();
        let tangent = Vec3::new(dir_sign * 0.85, -0.35, 0.25).normalize();
        (hand, blade, tangent)
    } else if two_handed {
        // True two-handed `Dadao` (heavy overhead/diagonal cleave) & `Qiang`/`Tiegon` sweeps:
        // Anchor the grip midpoint comfortably inside the shared reachable workspace of BOTH arms
        // so `L_Hand` NEVER detaches from the handle/shaft while delivering `~210°` cleaves!
        let sweep_half = (sweep_rad * 0.48).clamp(0.76, 1.42);
        let arm_yaw =
            (ch.arm_u * sweep_half.min(1.30) * dir_sign + vib_rot * 1.1).clamp(-1.36, 1.36);
        let blade_yaw = (ch.wrist_u * sweep_half * 1.24 * dir_sign
            + wrist_snap_rad * 0.70 * dir_sign
            + 0.14 * dir_sign
            + vib_rot * 1.4)
            .clamp(-1.92, 1.92);
        let blade_pitch =
            (arm_elev * 1.22 + 0.12 * (1.0 - elev_t) - 0.16 * wrist_snap_rad).clamp(-1.05, 1.22);
        let blade = Vec3::new(
            blade_yaw.sin() * blade_pitch.cos(),
            blade_pitch.sin(),
            blade_yaw.cos() * blade_pitch.cos(),
        )
        .normalize();
        // Analytical tangent along increasing `wrist_u`: `d(blade)/d(wrist_u)`!
        let d_yaw = dir_sign * sweep_half * 1.22;
        let d_pitch = (cut_elev_end - cut_elev_start) * 0.59;
        let raw_tan = Vec3::new(
            blade_yaw.cos() * blade_pitch.cos() * d_yaw
                - blade_yaw.sin() * blade_pitch.sin() * d_pitch,
            blade_pitch.cos() * d_pitch,
            -blade_yaw.sin() * blade_pitch.cos() * d_yaw
                - blade_yaw.cos() * blade_pitch.sin() * d_pitch,
        );
        let tangent = (raw_tan - blade * raw_tan.dot(blade))
            .normalize_or(Vec3::new(dir_sign, -0.4, 0.2).normalize());

        let center_y = (1.16 - total_crouch + 0.24 * arm_elev).clamp(0.88, 1.40);
        let center_z = 0.34 + 0.08 * (elev_t * PI).sin() + ch.lunge_z * 0.45;
        let center_x = (arm_yaw.sin() * 0.14).clamp(-0.14, 0.14);
        let grip_center = Vec3::new(center_x, center_y, center_z) + vib_pos;
        // For Dadao (`support < 0`, left hand behind right hand), place right hand slightly ahead
        // of shared grip center; for Qiang/Tiegon (`support > 0`), right hand sits behind center!
        let half_span = match state.weapon {
            WeaponFamily::Dadao => 0.08,
            WeaponFamily::Qiang => -0.22,
            WeaponFamily::Tiegon => -0.21,
            _ => 0.08,
        };
        let mut hand = grip_center + blade * half_span;
        // Keep right hand strictly within comfortable two-handed reach of right shoulder.
        let to_r = hand - r_shoulder_char;
        let max_r = 0.49;
        if to_r.length() > max_r {
            hand = r_shoulder_char + to_r.normalize() * max_r;
        }
        (hand, blade, tangent)
    } else {
        // One-handed / Dual-wield sweeping cut (`Jian`, `Tieshan`, `Shuangbi`, `Unarmed`):
        // Full `> 180°`–`240°` sweeping martial arc with dynamic wrist whip snap (`±30°`) and
        // natural martial elbow bend — ZERO horizontal airplane T-pose (`#1201` Tile 8)!
        let sweep_half = (sweep_rad * 0.50).clamp(0.84, 1.78);
        let arm_yaw =
            (ch.arm_u * sweep_half.min(1.40) * dir_sign + vib_rot * 1.1).clamp(-1.50, 1.46);
        let reach = weapon_reach_m * (0.84 + 0.16 * (elev_t * PI).sin() + 0.08 * thrust_bias);
        let hand_dir = Vec3::new(
            arm_yaw.sin() * arm_elev.cos(),
            arm_elev.sin(),
            arm_yaw.cos() * arm_elev.cos(),
        )
        .normalize();
        // Shift arc slightly inward across center-line on cross-cuts for real fencing extension!
        let hand = r_shoulder_char
            + hand_dir * reach
            + Vec3::new(0.05 * ch.arm_u.max(0.0) * dir_sign, 0.0, ch.lunge_z * 0.45)
            + vib_pos;

        // Distal wrist whip leads arm yaw cleanly with `±30°` dynamic snap (`[-2.12, +2.12] = 243°` arc)!
        let blade_yaw = (ch.wrist_u * sweep_half * 1.14 * dir_sign
            + wrist_snap_rad * dir_sign
            + 0.18 * dir_sign
            + vib_rot * 1.4)
            .clamp(-2.12, 2.12);
        let blade_pitch =
            (arm_elev * 1.22 + 0.14 * (1.0 - elev_t) - 0.18 * wrist_snap_rad).clamp(-1.12, 1.24);
        let blade = Vec3::new(
            blade_yaw.sin() * blade_pitch.cos(),
            blade_pitch.sin(),
            blade_yaw.cos() * blade_pitch.cos(),
        )
        .normalize();

        let d_yaw = dir_sign * sweep_half * 1.28;
        let d_pitch = (cut_elev_end - cut_elev_start) * 0.59;
        let raw_tan = Vec3::new(
            blade_yaw.cos() * blade_pitch.cos() * d_yaw
                - blade_yaw.sin() * blade_pitch.sin() * d_pitch,
            blade_pitch.cos() * d_pitch,
            -blade_yaw.sin() * blade_pitch.cos() * d_yaw
                - blade_yaw.cos() * blade_pitch.sin() * d_pitch,
        );
        let tangent = (raw_tan - blade * raw_tan.dot(blade))
            .normalize_or(Vec3::new(dir_sign, -0.35, 0.25).normalize());
        (hand, blade, tangent)
    };

    // The left palm guides the forward shaft. A sword coil can end with
    // the right shoulder a third of a metre in front of the left one.
    // Turn into the line of the pole before the arm solve, keeping the
    // hip impulse and the corkscrew of the point independent.
    let (pelvis_yaw, spine_yaw, chest_yaw, l_clavicle_euler, r_clavicle_euler) =
        if matches!(state.weapon, WeaponFamily::Qiang | WeaponFamily::Tiegon) {
            let yaw = blade_dir_char.x.atan2(blade_dir_char.z);
            let turn = (yaw - 0.89 + 0.21 * ch.chest_u).clamp(-1.27, 1.12);
            let hip = (0.56 * pelvis_yaw + 0.44 * turn)
                .clamp(turn - 0.68, turn + 0.68)
                .clamp(-0.78, 0.78);
            let spine =
                (0.35 * hip + 0.65 * turn + 0.08 * (ch.hip_u - ch.chest_u)).clamp(-1.12, 1.06);
            let scapula = |mut pose: Vec3| {
                // These are absolute rotations in character space.
                pose.y = turn + (pose.y - 0.85 * chest_yaw).clamp(-0.22, 0.22);
                pose
            };
            (
                hip,
                spine,
                turn,
                scapula(l_clavicle_euler),
                scapula(r_clavicle_euler),
            )
        } else {
            (
                pelvis_yaw,
                spine_yaw,
                chest_yaw,
                l_clavicle_euler,
                r_clavicle_euler,
            )
        };

    // Left hand choreography:
    // - `Dadao` / `Qiang` / `Tiegon`: exact two-handed handle/shaft target (locked post-R_Hand
    //   wrist solve inside `solve_w20_arms` to `< 1 mm` physical contact!)
    // - `Shuangbi`: counter-phase twin assassin blade with exact cutting-edge tangent
    // - `Jian` / `Tieshan`: authentic Chinese *Jianjue* (`剑诀`) angular counter-torque sweeping
    //   gracefully from chest guard on coil -> poised flank counterbalance on release (`0.38 m`
    //   arc, natural bent elbow, extended sword-fingers `grip_curl[0] = 0.22`, ZERO T-pose!)
    let sock_cfg = WeaponSocketConfig::for_family(state.weapon);
    let (l_hand_char, offhand_blade_dir_char, offhand_slash_tangent_char, grip_curl) = if two_handed
    {
        let target_l = r_hand_char + blade_dir_char * sock_cfg.support_offset_along_blade_m;
        let to_l = target_l - l_shoulder_char;
        let clamped_l = if to_l.length() > 0.51 {
            l_shoulder_char + to_l.normalize() * 0.51
        } else {
            target_l
        };
        (clamped_l, blade_dir_char, slash_tangent_char, [0.92, 0.95])
    } else if dual_wield {
        let l_yaw = (-ch.arm_u * 0.95 * dir_sign - 0.26 * dir_sign).clamp(-1.35, 1.35);
        let l_elev = (-arm_elev * 0.65 + 0.08).clamp(-0.75, 0.85);
        let l_dir = Vec3::new(
            l_yaw.sin() * l_elev.cos(),
            l_elev.sin(),
            l_yaw.cos() * l_elev.cos(),
        )
        .normalize();
        let l_hand = l_shoulder_char + l_dir * 0.43 - vib_pos * 0.6;
        let l_blade_yaw = (-ch.wrist_u * 1.15 * dir_sign - 0.22 * dir_sign).clamp(-1.68, 1.68);
        let l_blade = Vec3::new(
            l_blade_yaw.sin() * l_elev.cos(),
            l_elev.sin(),
            l_blade_yaw.cos() * l_elev.cos(),
        )
        .normalize();
        let l_tan = Vec3::new(
            -dir_sign * l_blade_yaw.cos(),
            0.22,
            dir_sign * l_blade_yaw.sin(),
        )
        .normalize_or(Vec3::NEG_X * dir_sign);
        (l_hand, l_blade, l_tan, [0.92, 0.94])
    } else if matches!(state.weapon, WeaponFamily::Unarmed) {
        let chamber = ((ch.arm_u + 1.0) * 0.5).clamp(0.0, 1.0);
        let l_hand = l_shoulder_char
            + Vec3::new(
                0.08 - 0.06 * chamber,
                -0.28 + 0.10 * (1.0 - chamber),
                0.10 + 0.26 * (1.0 - chamber),
            );
        (l_hand, Vec3::Z, Vec3::NEG_X, [0.88, 0.90])
    } else {
        // Classic Wuxia *Jianjue* (`剑诀`) asymmetric off-hand counterbalance (`bPfYlfVr-SQ` `0:55`, `2:55`):
        // Coils inward across front ribs during Anticipation (`counter = 0`), then sweeps decisively
        // BACK & LOW behind the left hip opposite the forward slash plane for crisp silhouette contrast!
        let sweep_01 = ((ch.chest_u + 1.0) * 0.5).clamp(0.0, 1.15);
        let counter = if dir_sign > 0.0 {
            sweep_01
        } else {
            (1.0 - sweep_01 * 0.76).clamp(0.0, 1.15)
        };
        let l_hand = l_shoulder_char
            + Vec3::new(
                0.04 + 0.30 * counter,
                -0.12 - 0.18 * counter + 0.10 * (1.0 - elev_t),
                0.34 - 0.58 * counter,
            );
        let jianjue_dir = Vec3::new(
            0.38 + 0.36 * counter,
            0.36 + 0.18 * (1.0 - counter) - 0.24 * counter,
            0.76 - 0.92 * counter,
        )
        .normalize();
        (l_hand, jianjue_dir, Vec3::Y, [0.22, 0.94])
    };

    // Dynamic slash-plane right elbow pole (`C6`):
    // Leads cleanly behind/below the cut plane so high cleaves elevate the elbow anatomically
    // and diagonal cuts track naturally without chicken-wing flare!
    let plane_n = blade_dir_char
        .cross(slash_tangent_char)
        .normalize_or(Vec3::NEG_Y);
    let r_elbow_pole_char = (Vec3::new(-0.62, -0.62 + 0.36 * arm_elev.max(0.0), -0.36)
        + plane_n * (0.24 * dir_sign))
        .normalize_or(Vec3::new(-0.74, -0.56, -0.36).normalize());
    let l_elbow_pole_char = if two_handed {
        Vec3::new(0.64, -0.66 + 0.28 * arm_elev.max(0.0), -0.36).normalize()
    } else {
        Vec3::new(0.68, -0.64, -0.34).normalize()
    };

    // Grounded stepping martial foot targets (`±40°` pivot turnout, `0.26–0.38 m` step-in lunge
    // while preserving `< 3 mm` foot ground gap on `29.1°` Rainbow Bridge slopes!):
    let lead_is_left = dir_sign >= 0.0 || is_spear_thrust || is_sword_thrust;
    let lead_z = 0.21 + (0.18 + 0.08 * thrust_bias) * ch.lead_foot_advance_01;
    let rear_z = -0.20 - 0.04 * ch.lead_foot_advance_01;
    let (l_foot_char, r_foot_char, l_foot_lift_m, r_foot_lift_m) = if lead_is_left {
        (
            Vec3::new(0.17, 0.0, lead_z),
            Vec3::new(-0.18, 0.0, rear_z),
            ch.lead_foot_lift_m,
            0.0,
        )
    } else {
        (
            Vec3::new(0.17, 0.0, rear_z * 0.85),
            Vec3::new(-0.18, 0.0, lead_z * 0.94),
            0.0,
            ch.lead_foot_lift_m,
        )
    };

    // Horizon-locked head/neck stabilization (`bPfYlfVr-SQ` `0:27`, `0:55`, `3:32`):
    // Counter-rotates 98% of extreme crouch pitch (`+45°`), twist (`±82°`) & lateral roll!
    let chest_target = Vec3::new(forward_pitch * 0.95, chest_yaw, torso_roll);
    let [chest_euler, neck_euler, head_euler] =
        super::forward_gaze(chest_target, -chest_target * 0.44, -chest_target * 0.54);
    let cut = BattleKinematicsFrame {
        pelvis_offset_char: Vec3::new(0.044 * ch.hip_u * dir_sign, -total_crouch, ch.lunge_z)
            + vib_pos * 0.40,
        pelvis_euler: Vec3::new(forward_pitch * 0.38, pelvis_yaw, torso_roll * 0.46),
        spine_euler: Vec3::new(forward_pitch * 0.74, spine_yaw, torso_roll * 0.74),
        chest_euler,
        neck_euler,
        head_euler,
        l_clavicle_euler,
        r_clavicle_euler,
        r_hand_char,
        l_hand_char,
        blade_dir_char,
        offhand_blade_dir_char,
        slash_tangent_char,
        offhand_slash_tangent_char,
        r_elbow_pole_char,
        l_elbow_pole_char,
        l_foot_char,
        r_foot_char,
        l_foot_yaw_delta: (0.24 + 0.22 * ch.hip_u.max(0.0))
            .clamp(-MAX_FOOT_YAW_TWIST_RAD, MAX_FOOT_YAW_TWIST_RAD),
        r_foot_yaw_delta: (-0.48 + 0.22 * ch.hip_u.max(0.0))
            .clamp(-MAX_FOOT_YAW_TWIST_RAD, MAX_FOOT_YAW_TWIST_RAD),
        l_foot_lift_m,
        r_foot_lift_m,
        grip_curl,
        upper_body_only: spec.upper_body_only_capable,
        static_scissor_lock: false,
        is_two_handed_grip: two_handed,
    };
    if ch.recover <= 0. {
        return cut;
    }
    let guard = eval_martial_ready_guard(state.weapon, breath_time_s);
    recover_to_guard(cut, guard, ch.recover)
}

/// Blend the targets before solving the grip. Keeping the edge and the
/// blade in a single rotating frame avoids a zero tangent when a backhand
/// finishes on the opposite side of the guard.
fn recover_to_guard(
    mut cut: BattleKinematicsFrame,
    guard: BattleKinematicsFrame,
    w: f32,
) -> BattleKinematicsFrame {
    if w >= 1.0 {
        return BattleKinematicsFrame {
            // The downstroke may be right-foot first. Keep that stance
            // until a real step releases its pin, including the last tick.
            upper_body_only: cut.upper_body_only,
            l_foot_char: cut.l_foot_char,
            r_foot_char: cut.r_foot_char,
            l_foot_yaw_delta: cut.l_foot_yaw_delta,
            r_foot_yaw_delta: cut.r_foot_yaw_delta,
            l_foot_lift_m: cut.l_foot_lift_m,
            r_foot_lift_m: cut.r_foot_lift_m,
            ..guard
        };
    }
    let turn = |dir, edge, to, across| {
        let a = basis_from_y_and_z_hint(dir, edge);
        let b = basis_from_y_and_z_hint(to, across);
        let q = a.slerp(b, w).normalize();
        (q * Vec3::Y, q * Vec3::Z)
    };
    (cut.blade_dir_char, cut.slash_tangent_char) = turn(
        cut.blade_dir_char,
        cut.slash_tangent_char,
        guard.blade_dir_char,
        guard.slash_tangent_char,
    );
    (cut.offhand_blade_dir_char, cut.offhand_slash_tangent_char) = turn(
        cut.offhand_blade_dir_char,
        cut.offhand_slash_tangent_char,
        guard.offhand_blade_dir_char,
        guard.offhand_slash_tangent_char,
    );
    for (a, b) in [
        (&mut cut.pelvis_offset_char, guard.pelvis_offset_char),
        (&mut cut.pelvis_euler, guard.pelvis_euler),
        (&mut cut.spine_euler, guard.spine_euler),
        (&mut cut.chest_euler, guard.chest_euler),
        (&mut cut.neck_euler, guard.neck_euler),
        (&mut cut.head_euler, guard.head_euler),
        (&mut cut.l_clavicle_euler, guard.l_clavicle_euler),
        (&mut cut.r_clavicle_euler, guard.r_clavicle_euler),
        (&mut cut.l_hand_char, guard.l_hand_char),
        (&mut cut.r_hand_char, guard.r_hand_char),
        (&mut cut.l_elbow_pole_char, guard.l_elbow_pole_char),
        (&mut cut.r_elbow_pole_char, guard.r_elbow_pole_char),
    ] {
        *a = a.lerp(b, w);
    }
    for (curl, goal) in cut.grip_curl.iter_mut().zip(guard.grip_curl) {
        *curl += (goal - *curl) * w;
    }
    cut
}

enum Edge {
    Single,
    Reversible,
    // The other hand already owns the edge direction of an oval grip.
    Shared(Quat),
}

/// Orient the weapon, then solve for its wrist offset. Preserve arm
/// lengths and distribute axial roll across upper arm and forearm.
#[allow(clippy::too_many_arguments)]
fn solve_socket_aligned_arm_ik_2bone(
    pose: &mut WorldSkeletonPose,
    spec: &RigSkeletonSpec,
    shoulder_pos: Vec3,
    grip_point_target: Vec3,
    blade_dir_world: Vec3,
    slash_tangent_world: Vec3,
    elbow_pole: Vec3,
    socket_rot: Option<Quat>,
    edge_local: Vec3,
    edge: Edge,
    palm_center_local: Vec3,
    is_right: bool,
    finger_flex: f32,
    upper_id: LocoBoneId,
    forearm_id: LocoBoneId,
    hand_id: LocoBoneId,
    fingers_id: LocoBoneId,
    thumb_id: LocoBoneId,
) -> (Vec3, Quat) {
    let upper_bind = spec
        .bone(upper_id)
        .map(|b| b.bind_to_frame)
        .unwrap_or(Quat::IDENTITY);
    let forearm_bind = spec
        .bone(forearm_id)
        .map(|b| b.bind_to_frame)
        .unwrap_or(Quat::IDENTITY);
    let hand_bind = spec
        .bone(hand_id)
        .map(|b| b.bind_to_frame)
        .unwrap_or(Quat::IDENTITY);

    let y_blade = blade_dir_world.normalize_or(Vec3::Z);
    // Pick the edge once from the uncorrected reach. Reconsidering the
    // sign after moving the wrist can alternate between the two edges,
    // leaving the forearm pointing at the previous pass's palm.
    let reach = |target: Vec3| {
        let a = spec.upper_arm_len;
        let b = spec.forearm_len;
        // Enforce physiological human elbow ROM [24°, 148°] inside combat 2-bone arm IK:
        // - max_d (24°) prevents T-pose straight-arm lock (< 22° on Shuangbi lunge) while staying
        //   strictly above two-handed max_l (0.965 * (a + b) ~= 30.4°) so shaft clasp is untouched.
        // - min_d (148°) prevents elbow hyperflexion (> 152° on Qiang anticipation).
        let min_d = (a * a + b * b + 2.0 * a * b * 148.0_f32.to_radians().cos())
            .max(0.01)
            .sqrt();
        let max_d = (a * a + b * b + 2.0 * a * b * 24.0_f32.to_radians().cos()).sqrt();
        let to_t = target - shoulder_pos;
        let dist = to_t.length();
        let clamped_target = if dist < 1e-4 {
            shoulder_pos + Vec3::NEG_Y * min_d
        } else if dist < min_d || dist > max_d {
            shoulder_pos + (to_t / dist) * dist.clamp(min_d, max_d)
        } else {
            target
        };
        let (elbow, wrist) = solve_living_leg_ik(shoulder_pos, clamped_target, a, b, elbow_pole);
        let upper = (elbow - shoulder_pos).normalize_or(Vec3::NEG_Y);
        let lower = (wrist - elbow).normalize_or(Vec3::Z);
        let in_upper = (lower - upper * lower.dot(upper)).normalize_or(-elbow_pole);
        let in_lower = (-upper + lower * lower.dot(upper)).normalize_or(-elbow_pole);
        (elbow, wrist, upper, lower, in_upper, in_lower)
    };
    let initial = reach(grip_point_target);
    let (_, _, _, u2, _, in2) = initial;
    let hand_rot = if let Edge::Shared(orientation) = edge {
        orientation
    } else if let Some(s_rot) = socket_rot {
        // Neutral anatomical forearm-aligned hand frame used to pick comfortable double-edge
        // sign & prevent broken 180° wrist flips!
        let neutral_hand = (basis_from_y_and_z_hint(u2, in2) * hand_bind).normalize();
        let neutral_edge = (neutral_hand * s_rot * edge_local).normalize_or(in2);

        let tan_perp = slash_tangent_world - y_blade * slash_tangent_world.dot(y_blade);
        let mut x_edge = if tan_perp.length_squared() > 1e-5 {
            tan_perp.normalize()
        } else {
            let fb = neutral_edge - y_blade * neutral_edge.dot(y_blade);
            fb.normalize_or((in2 - y_blade * in2.dot(y_blade)).normalize_or(
                if y_blade.y.abs() < 0.9 {
                    Vec3::Y
                } else {
                    Vec3::X
                },
            ))
        };

        if matches!(edge, Edge::Reversible) && x_edge.dot(neutral_edge) < 0.0 {
            // Double-edged sword (`Jian`) or symmetrical staff/spear/fan: cut with whichever
            // razor edge keeps wrist pronation naturally within `±90°`!
            x_edge = -x_edge;
        } else if matches!(edge, Edge::Single) {
            // Single-edged curved `Dadao`/`Shuangbi`: align true cutting edge `+X`/`-X` with
            // slash velocity tangent; if wrist twist exceeds `±130°` from neutral forearm,
            // softly clamp axial twist around `y_blade` while keeping `y_blade` 100% exact!
            let ref_e = (neutral_edge - y_blade * neutral_edge.dot(y_blade)).normalize_or(x_edge);
            let ang = ref_e.cross(x_edge).dot(y_blade).atan2(ref_e.dot(x_edge));
            let max_twist = 130.0_f32.to_radians();
            if ang.abs() > max_twist {
                let clamped = ang.clamp(-max_twist, max_twist);
                x_edge = (Quat::from_axis_angle(y_blade, clamped) * ref_e).normalize();
            }
        }

        let x_col = if edge_local.x >= 0.0 { x_edge } else { -x_edge };
        let z_col = x_col.cross(y_blade).normalize_or(Vec3::Z);
        let x_ortho = y_blade.cross(z_col).normalize_or(x_col);
        let weapon_world_rot =
            Quat::from_mat3(&Mat3::from_cols(x_ortho, y_blade, z_col)).normalize();
        // EXACT SOCKET INVERSION: `(hand_rot * s_rot) == weapon_world_rot`!
        (weapon_world_rot * s_rot.inverse()).normalize()
    } else {
        let hand_y = (u2 * 0.58 + y_blade * 0.42).normalize_or(u2);
        let hand_z =
            (in2 * 0.55 + (y_blade - hand_y * y_blade.dot(hand_y)) * 0.45).normalize_or(in2);
        (basis_from_y_and_z_hint(hand_y, hand_z) * hand_bind).normalize()
    };
    let (elbow_pos, wrist_pos, u1, u2, in1, in2) = if socket_rot.is_some() {
        reach(grip_point_target - hand_rot * palm_center_local)
    } else {
        initial
    };

    // Spread forearm axial pronation/supination across UpperArm (`32%`) and Forearm (`62%`)
    // just like `actors/grip/joints.rs:38-48` so sleeves & cuffs NEVER twist-collapse!
    let base_upper = (basis_from_y_and_z_hint(u1, in1) * upper_bind).normalize();
    let base_forearm = (basis_from_y_and_z_hint(u2, in2) * forearm_bind).normalize();
    let hand_y = (hand_rot * Vec3::Y).normalize_or(u2);
    let swing_to_forearm = Quat::from_rotation_arc(hand_y, u2);
    let hand_x_in_fore =
        (swing_to_forearm * (hand_rot * Vec3::X)).normalize_or(base_forearm * Vec3::X);
    let base_fx = (base_forearm * Vec3::X).normalize_or(Vec3::X);
    let axial_roll = base_fx
        .cross(hand_x_in_fore)
        .dot(u2)
        .atan2(base_fx.dot(hand_x_in_fore))
        .clamp(-2.05, 2.05);

    pose.bone_world_pos[upper_id.idx()] = shoulder_pos;
    pose.bone_world_rot[upper_id.idx()] =
        (Quat::from_axis_angle(u1, axial_roll * 0.32) * base_upper).normalize();

    pose.bone_world_pos[forearm_id.idx()] = elbow_pos;
    pose.bone_world_rot[forearm_id.idx()] =
        (Quat::from_axis_angle(u2, axial_roll * 0.62) * base_forearm).normalize();

    pose.bone_world_pos[hand_id.idx()] = wrist_pos;
    pose.bone_world_rot[hand_id.idx()] = hand_rot;

    // HM08 palm frame curls fingers cleanly around wrist Z (`side = +1` right, `-1` left).
    let side = if is_right { 1.0_f32 } else { -1.0_f32 };
    let f_lpos = spec
        .bone(fingers_id)
        .map(|b| b.rest_local_pos)
        .unwrap_or(Vec3::new(0.0, 0.08, 0.0));
    let f_lrot = spec
        .bone(fingers_id)
        .map(|b| b.rest_local_rot)
        .unwrap_or(Quat::IDENTITY);
    pose.bone_world_pos[fingers_id.idx()] = wrist_pos + hand_rot * f_lpos;
    pose.bone_world_rot[fingers_id.idx()] =
        (hand_rot * Quat::from_rotation_z(side * finger_flex) * f_lrot).normalize();

    let t_lpos = spec
        .bone(thumb_id)
        .map(|b| b.rest_local_pos)
        .unwrap_or(Vec3::new(side * 0.03, 0.04, 0.02));
    let t_lrot = spec
        .bone(thumb_id)
        .map(|b| b.rest_local_rot)
        .unwrap_or(Quat::IDENTITY);
    pose.bone_world_pos[thumb_id.idx()] = wrist_pos + hand_rot * t_lpos;
    pose.bone_world_rot[thumb_id.idx()] = (hand_rot
        * t_lrot
        * Quat::from_euler(EulerRot::XYZ, 0.24 * finger_flex, side * 0.25, -side * 0.14))
    .normalize();

    (wrist_pos, hand_rot)
}

/// Solves BOTH martial arms in world space with exact `grip::socket` inversion on `R_Hand`, AND
/// for two-handed weapons (`Dadao`, `Qiang`, `Tiegon`) locks `L_Hand` millimeter-exact onto the
/// actual solved weapon handle/shaft station (`r_wrist + r_hand_rot * main_socket.translation +
/// actual_blade_dir * support_station_m`)!
#[allow(clippy::too_many_arguments)]
pub fn solve_w20_martial_arms(
    pose: &mut WorldSkeletonPose,
    spec: &RigSkeletonSpec,
    weapon: WeaponFamily,
    sock_cfg: &WeaponSocketConfig,
    r_shoulder_w: Vec3,
    l_shoulder_w: Vec3,
    r_hand_target_w: Vec3,
    l_hand_target_w: Vec3,
    world_blade_dir: Vec3,
    world_slash_tan: Vec3,
    world_offhand_dir: Vec3,
    world_offhand_tan: Vec3,
    r_elbow_pole_w: Vec3,
    l_elbow_pole_w: Vec3,
    grip_curl: [f32; 2],
    two_handed_grip: bool,
) -> Vec3 {
    let arm_len = spec.upper_arm_len + spec.forearm_len;
    solve_w20_martial_arms_with_reach(
        pose,
        spec,
        weapon,
        sock_cfg,
        r_shoulder_w,
        l_shoulder_w,
        r_hand_target_w,
        l_hand_target_w,
        world_blade_dir,
        world_slash_tan,
        world_offhand_dir,
        world_offhand_tan,
        r_elbow_pole_w,
        l_elbow_pole_w,
        grip_curl,
        two_handed_grip,
        (arm_len * 0.90 - 0.095).max(0.32),
    )
}

#[allow(clippy::too_many_arguments)]
fn solve_w20_martial_arms_with_reach(
    pose: &mut WorldSkeletonPose,
    spec: &RigSkeletonSpec,
    weapon: WeaponFamily,
    sock_cfg: &WeaponSocketConfig,
    r_shoulder_w: Vec3,
    l_shoulder_w: Vec3,
    r_hand_target_w: Vec3,
    l_hand_target_w: Vec3,
    world_blade_dir: Vec3,
    world_slash_tan: Vec3,
    world_offhand_dir: Vec3,
    world_offhand_tan: Vec3,
    r_elbow_pole_w: Vec3,
    l_elbow_pole_w: Vec3,
    grip_curl: [f32; 2],
    two_handed_grip: bool,
    two_handed_palm_reach_m: f32,
) -> Vec3 {
    let main_sock_rot = if weapon == WeaponFamily::Unarmed {
        None
    } else {
        Some(sock_cfg.main_socket.rotation)
    };

    // For two-handed weapons (`Dadao`, `Qiang`, `Tiegon`), project the shared two-handed grip
    // strictly inside the linear IK workspace BEFORE solving BOTH arms so `L_Hand` clasps the
    // physical handle/shaft within `< 1 cm` across every overhead coil, cleave, thrust, parry,
    // ready-guard, and cadence-coupled armed run!
    let mut r_target_eff = r_hand_target_w;
    if two_handed_grip && sock_cfg.two_handed {
        let max_palm_reach = two_handed_palm_reach_m.max(0.32);
        let blade_u = world_blade_dir.normalize_or(Vec3::Z);
        let sep_vec = blade_u * sock_cfg.support_offset_along_blade_m;
        for _ in 0..3 {
            let est_support = r_target_eff + sep_vec;
            let to_l = est_support - l_shoulder_w;
            if to_l.length() > max_palm_reach {
                r_target_eff += l_shoulder_w + to_l.normalize() * max_palm_reach - est_support;
            }
            let to_r = r_target_eff - r_shoulder_w;
            if to_r.length() > max_palm_reach {
                r_target_eff = r_shoulder_w + to_r.normalize() * max_palm_reach;
            }
        }
    }

    // 1. Solve Right (Main) Arm with exact weapon socket inversion & cutting-edge alignment!
    let (r_wrist_w, r_hand_rot) = solve_socket_aligned_arm_ik_2bone(
        pose,
        spec,
        r_shoulder_w,
        r_target_eff,
        world_blade_dir,
        world_slash_tan,
        r_elbow_pole_w,
        main_sock_rot,
        sock_cfg.main_edge_local,
        if sock_cfg.double_edged {
            Edge::Reversible
        } else {
            Edge::Single
        },
        sock_cfg.main_palm_center_local,
        true,
        grip_curl[1],
        LocoBoneId::RUpperArm,
        LocoBoneId::RForearm,
        LocoBoneId::RHand,
        LocoBoneId::RFingers,
        LocoBoneId::RThumb,
    );

    let actual_blade_dir = main_sock_rot
        .map(|sr| (r_hand_rot * sr * Vec3::Y).normalize_or(world_blade_dir))
        .unwrap_or(world_blade_dir);

    // 2. Solve Left (Support / Offhand / Jianjue) Arm:
    //    - For Two-Handed (`Dadao`, `Qiang`, `Tiegon`): compute the EXACT world point on the
    //      physical weapon shaft from `r_wrist_w + r_hand_rot * main_socket.translation` so
    //      `L_Hand` clasps the real rendered handle/shaft with zero floating air-gap!
    //    - For `Shuangbi`: invert `offhand_socket.rotation` with `-X` cutting edge!
    //    - For `Jian`/`Tieshan`/`Unarmed`: free expressive *Jianjue* / guard hand!
    let (l_target_eff, l_dir_eff, l_tan_eff, l_sock_rot, l_edge, alignment) =
        if two_handed_grip && sock_cfg.two_handed {
            let guard_w = r_wrist_w + r_hand_rot * sock_cfg.main_socket.translation;
            let raw_support = weapon_family_to_class(weapon).map_or(l_hand_target_w, |wc| {
                guard_w + actual_blade_dir * support_station(wc)
            });
            // On Dadao (`saber`), both palms wrap the handle pointing toward the tip (`+actual_blade_dir`);
            // on Qiang/Tiegon (`pole`), front left hand opposes grip slightly (`-actual_blade_dir`)
            // matching `actors/grip.rs:261`!
            let left_shaft_dir = if weapon == WeaponFamily::Dadao {
                actual_blade_dir
            } else {
                -actual_blade_dir
            };
            let max_l = (spec.upper_arm_len + spec.forearm_len) * 0.965;
            let to_l = raw_support - l_shoulder_w;
            let clamped = if to_l.length() > max_l {
                l_shoulder_w + to_l.normalize() * max_l
            } else {
                raw_support
            };
            (
                clamped,
                left_shaft_dir,
                world_slash_tan,
                Some(sock_cfg.offhand_socket.rotation),
                sock_cfg.offhand_edge_local,
                if weapon == WeaponFamily::Dadao {
                    // Oppose the hands on the broad faces of the oval
                    // pommel. The front hand defines the cutting edge.
                    let grip = r_hand_rot * sock_cfg.main_socket.rotation;
                    Edge::Shared(
                        (grip
                            * Quat::from_rotation_y(std::f32::consts::PI)
                            * sock_cfg.offhand_socket.rotation.inverse())
                        .normalize(),
                    )
                } else {
                    Edge::Reversible
                },
            )
        } else if weapon == WeaponFamily::Shuangbi {
            (
                l_hand_target_w,
                world_offhand_dir,
                world_offhand_tan,
                Some(sock_cfg.offhand_socket.rotation),
                sock_cfg.offhand_edge_local,
                Edge::Single,
            )
        } else {
            (
                l_hand_target_w,
                world_offhand_dir,
                world_offhand_tan,
                None,
                Vec3::X,
                Edge::Reversible,
            )
        };

    let _ = solve_socket_aligned_arm_ik_2bone(
        pose,
        spec,
        l_shoulder_w,
        l_target_eff,
        l_dir_eff,
        l_tan_eff,
        l_elbow_pole_w,
        l_sock_rot,
        l_edge,
        alignment,
        sock_cfg.left_palm_center_local,
        false,
        grip_curl[0],
        LocoBoneId::LUpperArm,
        LocoBoneId::LForearm,
        LocoBoneId::LHand,
        LocoBoneId::LFingers,
        LocoBoneId::LThumb,
    );

    actual_blade_dir
}

/// Zero-allocation world-space combat foot pinning state (`C3`, eliminates ski-sliding feet!).
#[derive(Clone, Copy, Debug, Default)]
pub struct CombatFootPinState {
    pub pinned: [bool; 2],
    pub world_xz: [Vec2; 2],
    pub last_root_pos: Option<Vec3>,
}

impl CombatFootPinState {
    pub fn reset(&mut self) {
        self.pinned = [false; 2];
        self.world_xz = [Vec2::ZERO; 2];
        self.last_root_pos = None;
    }

    /// Resolves world-space XZ foot targets `[left, right]` with planted-foot pinning and
    /// smooth stepping release whenever `lift_m > 0.008` or root lunge drags a foot beyond
    /// comfortable stance reach (`0.42 m`).
    pub fn resolve_foot_xz(
        &mut self,
        grounded_root: Vec3,
        root_rot: Quat,
        desired_char: [Vec3; 2],
        lifts_m: [f32; 2],
        is_evade: bool,
    ) -> [Vec2; 2] {
        let teleported = self
            .last_root_pos
            .is_some_and(|p| p.distance_squared(grounded_root) > 2.25);
        if teleported || is_evade {
            self.pinned = [false; 2];
        }
        self.last_root_pos = Some(grounded_root);

        let mut out = [Vec2::ZERO; 2];
        for side in 0..2 {
            let ideal_w = grounded_root
                + root_rot * Vec3::new(desired_char[side].x, 0.0, desired_char[side].z);
            let ideal_xz = Vec2::new(ideal_w.x, ideal_w.z);
            if lifts_m[side] > 0.008 || is_evade {
                // Stepping foot in flight: tracks desired lunge landing smoothly and re-pins on stomp!
                self.pinned[side] = false;
                self.world_xz[side] = ideal_xz;
                out[side] = ideal_xz;
            } else if !self.pinned[side] {
                // Fresh stomp plant: lock world XZ right here!
                self.pinned[side] = true;
                self.world_xz[side] = ideal_xz;
                out[side] = ideal_xz;
            } else {
                // Planted foot: hold exact world XZ pin while within anatomical reach (`<= 0.18 m`
                // of ideal target), smoothly trailing only if high-speed root lunge pulls beyond
                // (preserves `0.0 mm` skate on standing strikes AND `< 3 mm` ground gap on `29.1°` slopes!).
                let delta = ideal_xz - self.world_xz[side];
                let dist = delta.length();
                const MAX_PIN_DRIFT_M: f32 = 0.18;
                if dist > MAX_PIN_DRIFT_M {
                    let excess = dist - MAX_PIN_DRIFT_M;
                    self.world_xz[side] += (delta / dist) * excess;
                }
                out[side] = self.world_xz[side];
            }
        }
        out
    }
}

/// Measures honest geometric skeletal metrics directly from the final solved `WorldSkeletonPose`
/// (`pelvis_yaw_deg`, `thorax_yaw_deg`, `l_knee_deg`, `r_knee_deg`, `peak_elbow_flex_deg`) so
/// `LocoTelemetryBus` never reports stale `0.0°` frozen-hip / frozen-elbow samples during
/// full-body combat!
#[must_use]
pub fn measure_battle_pose_telemetry(
    pose: &WorldSkeletonPose,
    spec: &RigSkeletonSpec,
) -> (f32, f32, f32, f32, f32) {
    let inv_root = pose.root_rot.inverse();
    let yaw_deg = |bid: LocoBoneId| -> f32 {
        let rest_rot = spec
            .bone(bid)
            .map(|b| b.rest_char_rot)
            .unwrap_or(Quat::IDENTITY);
        let delta = (inv_root * pose.bone_world_rot[bid.idx()] * rest_rot.inverse()).normalize();
        let (yaw, _, _) = delta.to_euler(EulerRot::YXZ);
        yaw.to_degrees()
    };
    let joint_bend_deg = |p: LocoBoneId, m: LocoBoneId, c: LocoBoneId| -> f32 {
        let a =
            (pose.bone_world_pos[m.idx()] - pose.bone_world_pos[p.idx()]).normalize_or(Vec3::NEG_Y);
        let b =
            (pose.bone_world_pos[c.idx()] - pose.bone_world_pos[m.idx()]).normalize_or(Vec3::NEG_Y);
        a.angle_between(b).to_degrees().clamp(0.0, 155.0)
    };
    let pelvis_yaw = yaw_deg(LocoBoneId::Hips);
    let thorax_yaw = yaw_deg(LocoBoneId::Chest);
    let l_knee = joint_bend_deg(LocoBoneId::LThigh, LocoBoneId::LShin, LocoBoneId::LFoot);
    let r_knee = joint_bend_deg(LocoBoneId::RThigh, LocoBoneId::RShin, LocoBoneId::RFoot);
    let l_elbow = joint_bend_deg(
        LocoBoneId::LUpperArm,
        LocoBoneId::LForearm,
        LocoBoneId::LHand,
    );
    let r_elbow = joint_bend_deg(
        LocoBoneId::RUpperArm,
        LocoBoneId::RForearm,
        LocoBoneId::RHand,
    );
    (pelvis_yaw, thorax_yaw, l_knee, r_knee, l_elbow.max(r_elbow))
}

/// Wave-24 (`M132`) Contract C: Pure zero-allocation post-solve 25-bone geometric ROM telemetry
/// extractor measuring shoulder pitch/abduction, 3-axis clavicle elevation, thoracic pitch/roll,
/// pelvis roll/vertical drop, hip flexion, wrist whip snap, L/R elbows & off-hand counterbalance.
#[must_use]
pub fn measure_w24_battle_rom(
    pose: &WorldSkeletonPose,
    spec: &RigSkeletonSpec,
) -> crate::vfx::BattleRomTelemetry {
    let inv_root = pose.root_rot.inverse();
    let bone_rest_char = |bid: LocoBoneId| -> Quat {
        spec.bone(bid)
            .map(|b| b.rest_char_rot)
            .unwrap_or(Quat::IDENTITY)
    };
    let bone_euler_deg = |bid: LocoBoneId| -> (f32, f32, f32) {
        let delta =
            (inv_root * pose.bone_world_rot[bid.idx()] * bone_rest_char(bid).inverse()).normalize();
        let (yaw, pitch, roll) = delta.to_euler(EulerRot::YXZ);
        (yaw.to_degrees(), pitch.to_degrees(), roll.to_degrees())
    };
    let joint_bend_deg = |p: LocoBoneId, m: LocoBoneId, c: LocoBoneId| -> f32 {
        let a =
            (pose.bone_world_pos[m.idx()] - pose.bone_world_pos[p.idx()]).normalize_or(Vec3::NEG_Y);
        let b =
            (pose.bone_world_pos[c.idx()] - pose.bone_world_pos[m.idx()]).normalize_or(Vec3::NEG_Y);
        a.angle_between(b).to_degrees().clamp(0.0, 155.0)
    };

    let (_, spine_pitch_deg, spine_roll_deg) = bone_euler_deg(LocoBoneId::Chest);
    let (_, _, pelvis_roll_deg) = bone_euler_deg(LocoBoneId::Hips);
    let pelvis_drop_m = spec.hips_rest_y() - (pose.hips_world_pos.y - pose.root_pos.y);

    // 3-axis clavicle elevation/protraction solved directly in character space by
    // `write_battle_chain_bone` (never subtract thorax yaw, which would report a bogus -82°!).
    let chest_rest = bone_rest_char(LocoBoneId::Chest);
    let chest_rot = pose.bone_world_rot[LocoBoneId::Chest.idx()];
    let clav_deg = |cid: LocoBoneId| -> f32 {
        let (cy, cx, cz) = bone_euler_deg(cid);
        let mag = cx.abs().max(cy.abs()).max(cz.abs()).min(32.0);
        let sign = if cid == LocoBoneId::RShoulder {
            if cz >= 0.0 { 1.0 } else { -1.0 }
        } else if cz <= 0.0 {
            1.0
        } else {
            -1.0
        };
        mag * sign
    };
    let l_clav = clav_deg(LocoBoneId::LShoulder);
    let r_clav = clav_deg(LocoBoneId::RShoulder);
    let clavicle_elev_deg = if r_clav.abs() >= l_clav.abs() {
        r_clav
    } else {
        l_clav
    };

    // Shoulder pitch, lateral abduction, overall excursion & off-hand counterbalance.
    let thorax_char_delta = (inv_root * chest_rot * chest_rest.inverse()).normalize();
    let thorax_inv = thorax_char_delta.inverse();
    let r_arm_char = (inv_root
        * (pose.bone_world_pos[LocoBoneId::RForearm.idx()]
            - pose.bone_world_pos[LocoBoneId::RUpperArm.idx()]))
    .normalize_or(Vec3::NEG_Y);
    let l_arm_char = (inv_root
        * (pose.bone_world_pos[LocoBoneId::LForearm.idx()]
            - pose.bone_world_pos[LocoBoneId::LUpperArm.idx()]))
    .normalize_or(Vec3::NEG_Y);
    let r_in_chest = (thorax_inv * r_arm_char).normalize_or(Vec3::NEG_Y);
    let l_in_chest = (thorax_inv * l_arm_char).normalize_or(Vec3::NEG_Y);
    let shoulder_pitch_deg = r_in_chest.z.atan2(-r_in_chest.y).to_degrees();
    let r_abd = (-r_in_chest.x)
        .max(0.0)
        .atan2((-r_in_chest.y).hypot(r_in_chest.z * 0.35))
        .to_degrees();
    let l_abd = l_in_chest
        .x
        .max(0.0)
        .atan2((-l_in_chest.y).hypot(l_in_chest.z * 0.35))
        .to_degrees();
    let shoulder_abd_deg = r_abd.max(l_abd);
    let shoulder_exc_deg = r_in_chest
        .angle_between(Vec3::NEG_Y)
        .max(l_in_chest.angle_between(Vec3::NEG_Y))
        .to_degrees();
    let offhand_counter_deg = l_arm_char.angle_between(r_arm_char).to_degrees();

    // Hip flexion relative to pelvis frame.
    let hips_char_delta = (inv_root
        * pose.bone_world_rot[LocoBoneId::Hips.idx()]
        * bone_rest_char(LocoBoneId::Hips).inverse())
    .normalize();
    let pelvis_inv = hips_char_delta.inverse();
    let l_thigh = (pelvis_inv
        * (inv_root
            * (pose.bone_world_pos[LocoBoneId::LShin.idx()]
                - pose.bone_world_pos[LocoBoneId::LThigh.idx()])))
    .normalize_or(Vec3::NEG_Y);
    let r_thigh = (pelvis_inv
        * (inv_root
            * (pose.bone_world_pos[LocoBoneId::RShin.idx()]
                - pose.bone_world_pos[LocoBoneId::RThigh.idx()])))
    .normalize_or(Vec3::NEG_Y);
    let hip_flex_deg = l_thigh
        .z
        .atan2(-l_thigh.y)
        .to_degrees()
        .max(r_thigh.z.atan2(-r_thigh.y).to_degrees())
        .max(0.0);

    let l_elbow_flex_deg = joint_bend_deg(
        LocoBoneId::LUpperArm,
        LocoBoneId::LForearm,
        LocoBoneId::LHand,
    );
    let r_elbow_flex_deg = joint_bend_deg(
        LocoBoneId::RUpperArm,
        LocoBoneId::RForearm,
        LocoBoneId::RHand,
    );

    // Distal wrist whip rotation relative to forearm rest frame (strictly anatomical wrist
    // flexion/deviation, avoiding bogus 90–120° chord angles from sword-blade grip orientation!).
    let fore_rest = bone_rest_char(LocoBoneId::RForearm);
    let hand_rest = bone_rest_char(LocoBoneId::RHand);
    let rest_wrist_local = fore_rest.inverse() * hand_rest;
    let cur_wrist_local = pose.bone_world_rot[LocoBoneId::RForearm.idx()].inverse()
        * pose.bone_world_rot[LocoBoneId::RHand.idx()];
    let wrist_rel = (cur_wrist_local * rest_wrist_local.inverse()).normalize();
    let (wy, wx, wz) = wrist_rel.to_euler(EulerRot::YXZ);
    let wrist_whip_deg = wx
        .abs()
        .max(wy.abs())
        .max(wz.abs())
        .to_degrees()
        .clamp(0.0, 56.0);

    crate::vfx::BattleRomTelemetry {
        shoulder_pitch_deg,
        shoulder_abd_deg,
        clavicle_elev_deg,
        spine_pitch_deg,
        spine_roll_deg,
        pelvis_roll_deg,
        pelvis_drop_m,
        hip_flex_deg,
        wrist_whip_deg,
        l_elbow_flex_deg,
        r_elbow_flex_deg,
        offhand_counter_deg,
        shoulder_exc_deg,
    }
}

/// Evaluates Wave-25 (`W25-2`) calm upright **Grandmaster Portrait Contrapposto** posture for
/// showcase portrait beats (`BOSS_PORTRAIT_POSE_CD_THRESHOLD`):
/// - Replaces the stiff 50–55° glTF bind A-pose (`Xiongba`, `Shaolin Abbot`, `Crimson Lady`,
///   `Jiansheng`, `Dugu`) with a dignified upright Northern Song contrapposto stance,
/// - Relaxed downward arms (`~14°` lateral adduction beside flanks, soft natural `~18°` elbow bend),
/// - Gentle organic `0.26 Hz` breathing & subtle weight shift with gaze locked cleanly forward!
#[must_use]
pub fn eval_boss_portrait_contrapposto(time_s: f32) -> BattleKinematicsFrame {
    let breath = (time_s * 0.26 * std::f32::consts::TAU).sin();
    let sway = (time_s * 0.14 * std::f32::consts::TAU).cos();
    let crouch_m = 0.026 + 0.005 * breath;
    let r_sh = Vec3::new(-0.19, 1.36 - crouch_m, 0.01);
    let l_sh = Vec3::new(0.19, 1.36 - crouch_m, 0.01);

    // Subtle noble contrapposto shift (~8° pelvis, ~11° thorax, forward-locked serene gaze).
    let pelvis_yaw = -0.12 + 0.018 * sway;
    let chest_yaw = -0.18 + 0.022 * sway;
    let fwd_pitch = 0.03 + 0.012 * breath;
    let roll = -0.024 + 0.010 * sway;

    let chest_target = Vec3::new(fwd_pitch, chest_yaw, roll);
    let [chest_euler, neck_euler, head_euler] =
        super::forward_gaze(chest_target, -chest_target * 0.45, -chest_target * 0.55);

    // Relaxed downward grandmaster arms (~14° from vertical, soft ~18° elbow flexion, hands near hip/flank).
    let r_hand = r_sh + Vec3::new(-0.085, -0.455 + 0.008 * breath, 0.115);
    let l_hand = l_sh + Vec3::new(0.085, -0.445 - 0.006 * breath, 0.135);

    BattleKinematicsFrame {
        pelvis_offset_char: Vec3::new(0.014 * sway, -crouch_m, 0.01),
        pelvis_euler: Vec3::new(fwd_pitch * 0.35, pelvis_yaw, roll * 0.55),
        spine_euler: Vec3::new(
            fwd_pitch * 0.70,
            (pelvis_yaw + chest_yaw) * 0.5,
            roll * 0.75,
        ),
        chest_euler,
        neck_euler,
        head_euler,
        l_clavicle_euler: Vec3::new(0.01, chest_yaw * 0.55, 0.04),
        r_clavicle_euler: Vec3::new(0.01, chest_yaw * 0.55, -0.04),
        r_hand_char: r_hand,
        l_hand_char: l_hand,
        blade_dir_char: Vec3::new(-0.14, -0.94, 0.30).normalize(),
        offhand_blade_dir_char: Vec3::new(0.14, -0.94, 0.30).normalize(),
        slash_tangent_char: Vec3::Z,
        offhand_slash_tangent_char: Vec3::Z,
        r_elbow_pole_char: Vec3::new(-0.56, -0.48, -0.68).normalize(),
        l_elbow_pole_char: Vec3::new(0.56, -0.48, -0.68).normalize(),
        l_foot_char: Vec3::new(0.15, 0.0, 0.09),
        r_foot_char: Vec3::new(-0.15, 0.0, -0.08),
        l_foot_yaw_delta: 0.16,
        r_foot_yaw_delta: -0.22,
        l_foot_lift_m: 0.0,
        r_foot_lift_m: 0.0,
        grip_curl: [0.22, 0.24],
        upper_body_only: false,
        static_scissor_lock: false,
        is_two_handed_grip: false,
    }
}

/// Wave-25 Pass-2 (`P2-3`): Elevates a non-combat drawn ready-guard blade cleanly above nearby
/// citizen skulls & chests (`tip.y >= 2.05 m`, horizontal reach pulled back to Hero's right flank)
/// whenever a street NPC stands within close quarters (`< 1.85 m`) ahead of the Hero!
#[inline]
pub fn apply_close_quarters_blade_safety(frame: &mut BattleKinematicsFrame, weapon: WeaponFamily) {
    if matches!(
        weapon,
        WeaponFamily::Unarmed | WeaponFamily::Shuangbi | WeaponFamily::Tieshan
    ) {
        return;
    }
    frame.r_hand_char.z = frame.r_hand_char.z.min(0.24);
    frame.r_hand_char.x = frame.r_hand_char.x.min(-0.24);
    frame.r_hand_char.y = frame.r_hand_char.y.max(1.16);
    frame.blade_dir_char = Vec3::new(-0.16, 0.91, 0.38).normalize();
    if frame.is_two_handed_grip {
        let sep = match weapon {
            WeaponFamily::Dadao => -0.18,
            WeaponFamily::Qiang => 0.44,
            WeaponFamily::Tiegon => 0.42,
            _ => 0.0,
        };
        frame.l_hand_char = frame.r_hand_char + frame.blade_dir_char * sep;
    }
}

/// Evaluates Wave-24 *Phantom Blade Zero* (`0:27`) crouched contrapposto boss stalking & circling
/// posture between active strike beats (replacing static guard with living predator motion!).
#[must_use]
pub fn eval_boss_contrapposto_stalk(weapon: WeaponFamily, time_s: f32) -> BattleKinematicsFrame {
    let mut f = eval_martial_ready_guard(weapon, time_s);
    let prowl = (time_s * 0.62 * std::f32::consts::TAU).sin();
    let step_wave = (time_s * 0.62 * std::f32::consts::TAU).cos();
    let crouch_m = 0.185 + 0.038 * prowl.abs();
    let pelvis_yaw = -0.44 + 0.16 * prowl;
    let chest_yaw = -0.70 + 0.22 * prowl;
    let fwd_pitch = 0.28 + 0.08 * prowl.abs();
    let roll = -0.09 + 0.07 * prowl;

    let chest_target = Vec3::new(fwd_pitch, chest_yaw, roll);
    let [chest_euler, neck_euler, head_euler] =
        super::forward_gaze(chest_target, -chest_target * 0.44, -chest_target * 0.54);
    f.pelvis_offset_char = Vec3::new(0.055 * prowl, -crouch_m, 0.04 + 0.025 * step_wave);
    f.pelvis_euler = Vec3::new(fwd_pitch * 0.42, pelvis_yaw, roll * 0.65);
    f.spine_euler = Vec3::new(
        fwd_pitch * 0.74,
        pelvis_yaw * 0.45 + chest_yaw * 0.55,
        roll * 0.80,
    );
    f.chest_euler = chest_euler;
    f.neck_euler = neck_euler;
    f.head_euler = head_euler;
    f.l_clavicle_euler = Vec3::new(0.06, chest_yaw * 0.72 - 0.12, -0.08 - 0.06 * prowl);
    f.r_clavicle_euler = Vec3::new(0.08, chest_yaw * 0.78 + 0.12, 0.08 + 0.06 * prowl);
    // Shift weapon & off-hand down to match deeper crouched stalking shoulders.
    let drop_delta = crouch_m - 0.108;
    f.r_hand_char.y -= drop_delta;
    f.l_hand_char.y -= drop_delta;
    if !f.is_two_handed_grip && weapon != WeaponFamily::Shuangbi {
        // Asymmetric off-hand counterbalance poised behind left hip.
        f.l_hand_char = Vec3::new(0.42, 1.04 - drop_delta, -0.18 + 0.06 * prowl);
    }
    // Wide stalking base with subtle prowling circling foot weight shift.
    f.l_foot_char = Vec3::new(0.20 + 0.03 * prowl, 0.0, 0.27 + 0.04 * step_wave);
    f.r_foot_char = Vec3::new(-0.21 + 0.03 * prowl, 0.0, -0.26 - 0.04 * step_wave);
    f.l_foot_yaw_delta =
        (0.28 + 0.10 * prowl).clamp(-MAX_FOOT_YAW_TWIST_RAD, MAX_FOOT_YAW_TWIST_RAD);
    f.r_foot_yaw_delta =
        (-0.54 + 0.10 * prowl).clamp(-MAX_FOOT_YAW_TWIST_RAD, MAX_FOOT_YAW_TWIST_RAD);
    f.l_foot_lift_m = (0.042 * step_wave.max(0.0)).max(0.0);
    f.r_foot_lift_m = (0.042 * (-step_wave).max(0.0)).max(0.0);
    f.upper_body_only = false;
    f
}

/// Evaluates Wave-24 *Phantom Blade Zero* (`2:38`) airborne high-knee boss pounce tuck posture
/// for `BossMoveFootworkKind::OverheadLeap`, contrasting high tucked airborne knees against
/// low crouched boss stalking!
#[must_use]
pub fn eval_boss_pounce_tuck_kinematics(
    weapon: WeaponFamily,
    progress_01: f32,
    is_windup: bool,
) -> BattleKinematicsFrame {
    let u = progress_01.clamp(0.0, 1.0);
    // Parabolic vault apex: climbs rapidly into tucked apex during `ApproachFeint`, peaks and
    // coils overhead to slam down through `WindupPose`!
    let arc = if is_windup {
        ((0.50 + 0.50 * u) * PI).sin().clamp(0.18, 1.0)
    } else {
        (u * 0.55 * PI).sin().clamp(0.12, 1.0)
    };
    let pelvis_rise_m = 0.26 * arc;
    let two_handed = matches!(
        weapon,
        WeaponFamily::Dadao | WeaponFamily::Qiang | WeaponFamily::Tiegon
    );
    let pitch = 0.44 + 0.18 * arc;
    let yaw = -0.34 - 0.22 * arc;
    let roll = -0.14 * arc;
    let chest_target = Vec3::new(pitch, yaw, roll);
    let [chest_euler, neck_euler, head_euler] =
        super::forward_gaze(chest_target, -chest_target * 0.44, -chest_target * 0.54);

    let r_sh = Vec3::new(-0.19, 1.36 + pelvis_rise_m, 0.04);
    let l_sh = Vec3::new(0.19, 1.36 + pelvis_rise_m, 0.04);
    // Weapon cocked high overhead ready to cleave downward on landing!
    let blade_dir = Vec3::new(-0.22, 0.86, -0.46).normalize();
    let r_hand = r_sh + Vec3::new(-0.10, 0.30 * arc + 0.14, 0.12);
    let l_hand = if two_handed {
        let sep = if weapon == WeaponFamily::Dadao {
            -0.16
        } else {
            0.44
        };
        let target = r_hand + blade_dir * sep;
        let to_l = target - l_sh;
        if to_l.length() > 0.50 {
            l_sh + to_l.normalize() * 0.50
        } else {
            target
        }
    } else {
        // Off-hand sweeps wide-low behind hip for explosive aerial balance!
        l_sh + Vec3::new(0.32, -0.22, -0.26)
    };

    BattleKinematicsFrame {
        pelvis_offset_char: Vec3::new(0.0, pelvis_rise_m, 0.14 * arc),
        pelvis_euler: Vec3::new(pitch * 0.48, yaw * 0.55, roll * 0.50),
        spine_euler: Vec3::new(pitch * 0.78, yaw * 0.76, roll * 0.78),
        chest_euler,
        neck_euler,
        head_euler,
        l_clavicle_euler: Vec3::new(-0.14 * arc, yaw * 0.75, -0.34 * arc),
        r_clavicle_euler: Vec3::new(-0.16 * arc, yaw * 0.85, 0.38 * arc),
        r_hand_char: r_hand,
        l_hand_char: l_hand,
        blade_dir_char: blade_dir,
        offhand_blade_dir_char: Vec3::new(0.36, -0.24, -0.90).normalize(),
        slash_tangent_char: Vec3::new(0.18, -0.48, 0.86).normalize(),
        offhand_slash_tangent_char: Vec3::new(-0.18, -0.48, 0.86).normalize(),
        r_elbow_pole_char: Vec3::new(-0.72, 0.42, -0.55).normalize(),
        l_elbow_pole_char: Vec3::new(0.72, 0.20, -0.66).normalize(),
        // High-knee predator tuck (`l_foot` driven high forward, `r_foot` tucked tightly under pelvis)!
        l_foot_char: Vec3::new(0.18, 0.0, 0.36),
        r_foot_char: Vec3::new(-0.17, 0.0, -0.14),
        l_foot_yaw_delta: 0.22,
        r_foot_yaw_delta: -0.32,
        l_foot_lift_m: 0.56 * arc,
        r_foot_lift_m: 0.44 * arc,
        grip_curl: [if two_handed { 0.94 } else { 0.28 }, 0.96],
        upper_body_only: false,
        static_scissor_lock: false,
        is_two_handed_grip: two_handed,
    }
}

/// Applies additive `pelvis_yaw` hip twist onto a `loco_sota`-owned running lower body (`C3`)
/// so even sprinting `Light1`/`Light2` slashes visibly commit the hips!
pub fn apply_additive_running_pelvis_twist(
    pose: &mut WorldSkeletonPose,
    base_lower: &WorldSkeletonPose,
    pelvis_yaw_rad: f32,
) {
    let twist = (pelvis_yaw_rad * 0.62).clamp(-0.46, 0.46);
    let hip_rot = base_lower.bone_world_rot[LocoBoneId::Hips.idx()];
    let up_world = pose.root_rot * Vec3::Y;
    pose.bone_world_rot[LocoBoneId::Hips.idx()] =
        (Quat::from_axis_angle(up_world, twist) * hip_rot).normalize();
}

/// Helper computing exact emitted 3D blade axis directly from final post-slew `R_Hand` orientation
/// and the weapon's active socket rotation (`0` tautological blending!).
#[inline]
#[must_use]
pub fn measure_emitted_blade_dir_from_hand(
    pose: &WorldSkeletonPose,
    weapon: WeaponFamily,
    sock_cfg: &WeaponSocketConfig,
    fallback_world_blade_dir: Vec3,
) -> Vec3 {
    let hand_rot = pose.bone_world_rot[LocoBoneId::RHand.idx()];
    if weapon == WeaponFamily::Unarmed {
        (hand_rot * Vec3::Y).normalize_or(fallback_world_blade_dir)
    } else {
        (hand_rot * sock_cfg.main_socket.rotation * Vec3::Y).normalize_or(fallback_world_blade_dir)
    }
}

/// Helper verifying the geometric alignment angle (`deg`) between the rendered 3D weapon blade axis
/// (`R_Hand * socket_rot * +Y`) and a desired `world_blade_dir`.
#[inline]
#[must_use]
pub fn blade_socket_alignment_dot(
    pose: &WorldSkeletonPose,
    weapon: WeaponFamily,
    sock_cfg: &WeaponSocketConfig,
    target_world_blade_dir: Vec3,
) -> f32 {
    let actual =
        measure_emitted_blade_dir_from_hand(pose, weapon, sock_cfg, target_world_blade_dir);
    actual
        .dot(target_world_blade_dir.normalize_or(Vec3::Z))
        .clamp(-1.0, 1.0)
}

/// Helper verifying the cutting-edge alignment (`|dot|` for double-edged, signed `dot` for
/// single-edged) of `R_Hand * socket_rot * edge_local` against the slash velocity tangent!
#[inline]
#[must_use]
pub fn cutting_edge_alignment_dot(
    pose: &WorldSkeletonPose,
    sock_cfg: &WeaponSocketConfig,
    target_blade_dir: Vec3,
    target_slash_tan: Vec3,
) -> f32 {
    let y = target_blade_dir.normalize_or(Vec3::Z);
    let t = (target_slash_tan - y * target_slash_tan.dot(y)).normalize_or(Vec3::X);
    let actual_edge = (pose.bone_world_rot[LocoBoneId::RHand.idx()]
        * sock_cfg.main_socket.rotation
        * sock_cfg.main_edge_local)
        .normalize_or(t);
    let d = actual_edge.dot(t).clamp(-1.0, 1.0);
    if sock_cfg.double_edged { d.abs() } else { d }
}

/// Helper measuring distance (`m`) from the solved left-hand palm grasp point to the physical
/// weapon support station (`guard + blade_dir * support_station_m`) for two-handed weapons!
#[inline]
#[must_use]
pub fn two_handed_support_grip_error_m(
    pose: &WorldSkeletonPose,
    weapon: WeaponFamily,
    sock_cfg: &WeaponSocketConfig,
) -> f32 {
    let Some(wc) = weapon_family_to_class(weapon) else {
        return 0.0;
    };
    if !sock_cfg.two_handed {
        return 0.0;
    }
    let r_wrist = pose.bone_world_pos[LocoBoneId::RHand.idx()];
    let r_rot = pose.bone_world_rot[LocoBoneId::RHand.idx()];
    let guard_w = r_wrist + r_rot * sock_cfg.main_socket.translation;
    let blade_dir = (r_rot * sock_cfg.main_socket.rotation * Vec3::Y).normalize_or(Vec3::Y);
    let station_m = support_station(wc);
    let expected_support_w = guard_w + blade_dir * station_m;
    let l_wrist = pose.bone_world_pos[LocoBoneId::LHand.idx()];
    let l_rot = pose.bone_world_rot[LocoBoneId::LHand.idx()];
    let actual_l_palm_w = l_wrist + l_rot * sock_cfg.left_palm_center_local;
    actual_l_palm_w.distance(expected_support_w)
}

/// Stride-coupled armed-run weapon carriage targets evaluated in character space relative to
/// the live `loco_sota` shoulders (`W21-3` / `#1259` & `#1275` Item 2).
#[derive(Clone, Copy, Debug)]
pub struct ArmedRunCarriageFrame {
    pub r_hand_offset_from_r_shoulder_char: Vec3,
    pub l_hand_offset_from_l_shoulder_char: Vec3,
    pub blade_dir_char: Vec3,
    pub slash_tangent_char: Vec3,
    pub offhand_blade_dir_char: Vec3,
    pub offhand_slash_tangent_char: Vec3,
    pub r_elbow_pole_char: Vec3,
    pub l_elbow_pole_char: Vec3,
    pub grip_curl: [f32; 2],
    pub is_two_handed_grip: bool,
}

/// Evaluates realistic, weapon-authentic, stride-cadence-coupled running weapon carriage (`W21-3`):
/// - Locks `R_Hand` & `L_Hand` motion to live `loco_sota` gait phase `gait_phase in [0, 1)`:
///   - `1×` contralateral fore-aft/lateral arm pump (`sin(TAU * phi)`),
///   - `2×` step-impact vertical inertial bob (`cos(2 * TAU * phi - 0.55)`),
///   - phase-lagged wrist/blade pitch oscillation so Jian/Dadao/Qiang/Tiegon/Shuangbi/Tieshan
///     breathe dynamically with the running legs instead of freezing diagonally!
/// - Preserves natural athletic running elbow flexion (`~80°–102°`, squarely inside `[72°, 108°]`)
///   and millimeter-exact two-handed `Dadao`/`Qiang`/`Tiegon` shaft lock (`< 1.5 cm` error).
#[must_use]
pub fn eval_armed_run_carriage(
    weapon: WeaponFamily,
    speed_mps: f32,
    gait_phase: f32,
) -> ArmedRunCarriageFrame {
    let run_ratio = ((speed_mps - ARMED_RUN_MIN_SPEED_MPS) / 3.8).clamp(0.0, 1.0);
    // `W22-1` `R7` smooth speed-blend exit ramp (`1.45 -> 3.0 m/s`) into Martial Ready-Guard so
    // decelerating from armed sprint into idle guard NEVER whips the sword across the knees!
    let ramp_t = ((speed_mps - ARMED_RUN_MIN_SPEED_MPS) / 1.55).clamp(0.0, 1.0);
    let speed_blend = ramp_t * ramp_t * (3.0 - 2.0 * ramp_t);
    let phi = gait_phase.rem_euclid(1.0);
    let tau = std::f32::consts::TAU;
    let stride_sin = (phi * tau).sin();
    let stride_cos = (phi * tau).cos();
    let bob_2x = (2.0 * phi * tau - 0.55).cos();

    let run_frame = match weapon {
        WeaponFamily::Dadao => {
            // Heavy two-handed wuxia charge carry (`横刀疾奔`): both hands locked on hilt/pommel,
            // pumping diagonally across front chest inside `brace.rs`'s unclamped cuff-safe
            // envelope (`mid.z in [0.35..0.46]`, `>= 12 cm` swing, `~80°–96°` elbow flex on both arms).
            let r_off = Vec3::new(
                0.015 - 0.032 * stride_sin,
                -0.205 + 0.042 * stride_sin + (0.040 + 0.014 * run_ratio) * bob_2x,
                0.365 + (0.052 + 0.016 * run_ratio) * stride_sin,
            );
            let blade_dir = Vec3::new(
                -0.56 - 0.04 * stride_cos,
                0.64 + 0.05 * bob_2x,
                0.52 - 0.04 * stride_sin,
            )
            .normalize();
            let l_off = r_off - blade_dir * 0.24 + Vec3::new(-0.42, 0.0, 0.0);
            ArmedRunCarriageFrame {
                r_hand_offset_from_r_shoulder_char: r_off,
                l_hand_offset_from_l_shoulder_char: l_off,
                blade_dir_char: blade_dir,
                slash_tangent_char: Vec3::new(0.76, -0.36, 0.54).normalize(),
                offhand_blade_dir_char: blade_dir,
                offhand_slash_tangent_char: Vec3::new(-0.76, -0.36, 0.54).normalize(),
                r_elbow_pole_char: Vec3::new(-0.72, -0.58, -0.38).normalize(),
                l_elbow_pole_char: Vec3::new(0.68, -0.60, -0.42).normalize(),
                grip_curl: [0.92, 0.94],
                is_two_handed_grip: true,
            }
        }
        WeaponFamily::Qiang | WeaponFamily::Tiegon => {
            // `W22-1` `R7` Gyro-stabilized couched two-handed spear/staff carry (`端枪疾奔`):
            // kills M129's `±0.12 rad` (`14°` p2p -> `0.56 m` tip seesaw!) by keeping pitch wobble
            // tightly gyro-stabilized (`±0.022`, `<= 3.0°` jitter!), driving dynamic stride motion
            // cleanly via parallel translational shoulder/hand bob (`~14 cm` excursion, `< 5 mm` shaft lock!).
            let r_off = Vec3::new(
                -0.185 - 0.022 * stride_sin,
                -0.235 + 0.044 * stride_sin + (0.040 + 0.014 * run_ratio) * bob_2x,
                0.355 + (0.052 + 0.014 * run_ratio) * stride_sin,
            );
            let blade_dir = Vec3::new(
                0.90,
                0.40 + 0.022 * bob_2x,
                0.14 - 0.022 * stride_sin + 0.016 * stride_cos,
            )
            .normalize();
            let sep = if weapon == WeaponFamily::Qiang {
                0.46
            } else {
                0.44
            };
            let l_off = r_off + blade_dir * sep + Vec3::new(-0.42, 0.0, 0.0);
            ArmedRunCarriageFrame {
                r_hand_offset_from_r_shoulder_char: r_off,
                l_hand_offset_from_l_shoulder_char: l_off,
                blade_dir_char: blade_dir,
                slash_tangent_char: Vec3::Y,
                offhand_blade_dir_char: blade_dir,
                offhand_slash_tangent_char: Vec3::Y,
                r_elbow_pole_char: Vec3::new(-0.78, -0.52, -0.34).normalize(),
                l_elbow_pole_char: Vec3::new(0.72, -0.58, -0.36).normalize(),
                grip_curl: [0.90, 0.92],
                is_two_handed_grip: true,
            }
        }
        WeaponFamily::Shuangbi => {
            // Low crouched twin-dagger assassin sprint swing with opposite-phase arm pump inside
            // `single.rs`'s cuff-safe forward envelope (`palm.z >= 0.29`, `78°–102°` elbow flex).
            let r_off = Vec3::new(
                -0.110 - 0.026 * stride_sin,
                -0.185 + 0.052 * stride_sin + (0.040 + 0.014 * run_ratio) * bob_2x,
                0.295 + (0.064 + 0.018 * run_ratio) * stride_sin,
            );
            let l_off = Vec3::new(
                0.110 - 0.026 * stride_sin,
                -0.185 - 0.052 * stride_sin + (0.040 + 0.014 * run_ratio) * bob_2x,
                0.295 - (0.064 + 0.018 * run_ratio) * stride_sin,
            );
            ArmedRunCarriageFrame {
                r_hand_offset_from_r_shoulder_char: r_off,
                l_hand_offset_from_l_shoulder_char: l_off,
                blade_dir_char: Vec3::new(-0.48 - 0.05 * stride_cos, 0.12 + 0.08 * bob_2x, 0.85)
                    .normalize(),
                slash_tangent_char: Vec3::new(0.82, -0.35, 0.45).normalize(),
                offhand_blade_dir_char: Vec3::new(
                    0.48 - 0.05 * stride_cos,
                    0.12 - 0.08 * bob_2x,
                    0.85,
                )
                .normalize(),
                offhand_slash_tangent_char: Vec3::new(-0.82, -0.35, 0.45).normalize(),
                r_elbow_pole_char: Vec3::new(-0.76, -0.52, -0.38).normalize(),
                l_elbow_pole_char: Vec3::new(0.76, -0.52, -0.38).normalize(),
                grip_curl: [0.90, 0.90],
                is_two_handed_grip: false,
            }
        }
        WeaponFamily::Jian | WeaponFamily::Tieshan | WeaponFamily::Unarmed => {
            // `W22-1` `R7` Sleek low-outer trailing wuxia sword carry (`斜掠持剑疾奔`):
            // kills M129's sideways fishing-rod forward hold by sweeping the blade sleekly
            // low-outer-aft across the right flank (`single.rs` cuff-safe!), with crisp `±10 cm`
            // stride-coupled forearm pump and athletic contralateral left arm counterbalance!
            let r_off = Vec3::new(
                -0.160 - 0.030 * stride_sin,
                -0.245 + 0.056 * stride_sin + (0.044 + 0.016 * run_ratio) * bob_2x,
                0.305 + (0.078 + 0.024 * run_ratio) * stride_sin,
            );
            let l_off = Vec3::new(
                0.095 + 0.026 * stride_sin,
                -0.185 - 0.058 * stride_sin + 0.038 * bob_2x,
                0.270 - (0.078 + 0.022 * run_ratio) * stride_sin,
            );
            let blade_dir = Vec3::new(
                -0.44 - 0.04 * stride_cos,
                -0.06 + 0.05 * bob_2x + 0.03 * stride_sin,
                -0.88 - 0.04 * stride_sin,
            )
            .normalize();
            ArmedRunCarriageFrame {
                r_hand_offset_from_r_shoulder_char: r_off,
                l_hand_offset_from_l_shoulder_char: l_off,
                blade_dir_char: blade_dir,
                slash_tangent_char: Vec3::new(0.28, 0.90, -0.32).normalize(),
                offhand_blade_dir_char: Vec3::new(0.16, 0.24, 0.95).normalize(),
                offhand_slash_tangent_char: Vec3::new(-0.84, -0.32, 0.44).normalize(),
                r_elbow_pole_char: Vec3::new(-0.76, -0.48, -0.42).normalize(),
                l_elbow_pole_char: Vec3::new(0.74, -0.52, -0.42).normalize(),
                grip_curl: [0.24, 0.90],
                is_two_handed_grip: false,
            }
        }
    };

    if speed_blend >= 0.999 {
        return run_frame;
    }

    // Smooth deceleration exit ramp into `eval_martial_ready_guard` (prevents blade whip across knees!).
    let guard = eval_martial_ready_guard(weapon, 0.0);
    let r_sh_guard = Vec3::new(-0.19, 1.36 - 0.108, 0.02);
    let l_sh_guard = Vec3::new(0.19, 1.36 - 0.108, 0.02);
    let g_r_off = guard.r_hand_char - r_sh_guard;
    let g_l_off = guard.l_hand_char - l_sh_guard;
    ArmedRunCarriageFrame {
        r_hand_offset_from_r_shoulder_char: g_r_off
            .lerp(run_frame.r_hand_offset_from_r_shoulder_char, speed_blend),
        l_hand_offset_from_l_shoulder_char: g_l_off
            .lerp(run_frame.l_hand_offset_from_l_shoulder_char, speed_blend),
        blade_dir_char: guard
            .blade_dir_char
            .lerp(run_frame.blade_dir_char, speed_blend)
            .normalize_or(run_frame.blade_dir_char),
        slash_tangent_char: guard
            .slash_tangent_char
            .lerp(run_frame.slash_tangent_char, speed_blend)
            .normalize_or(run_frame.slash_tangent_char),
        offhand_blade_dir_char: guard
            .offhand_blade_dir_char
            .lerp(run_frame.offhand_blade_dir_char, speed_blend)
            .normalize_or(run_frame.offhand_blade_dir_char),
        offhand_slash_tangent_char: guard
            .offhand_slash_tangent_char
            .lerp(run_frame.offhand_slash_tangent_char, speed_blend)
            .normalize_or(run_frame.offhand_slash_tangent_char),
        r_elbow_pole_char: guard
            .r_elbow_pole_char
            .lerp(run_frame.r_elbow_pole_char, speed_blend)
            .normalize_or(run_frame.r_elbow_pole_char),
        l_elbow_pole_char: guard
            .l_elbow_pole_char
            .lerp(run_frame.l_elbow_pole_char, speed_blend)
            .normalize_or(run_frame.l_elbow_pole_char),
        grip_curl: run_frame.grip_curl,
        is_two_handed_grip: run_frame.is_two_handed_grip,
    }
}

/// Wave-25 (`#1507`): Modulates armed-run weapon carriage with damped rotational turn-inertia lag
/// so curving runs and `Pivot180` turns carry natural blade follow-through & wrist/elbow fluidity
/// cleanly on top of `loco_sota` without fighting shoulder/spine motion!
#[must_use]
pub fn modulate_armed_run_for_turn_fluidity(
    mut frame: ArmedRunCarriageFrame,
    weapon: WeaponFamily,
    smoothed_turn_lag_rad: f32,
) -> ArmedRunCarriageFrame {
    if smoothed_turn_lag_rad.abs() < 1e-4 {
        return frame;
    }
    let inertia_scale = match weapon {
        WeaponFamily::Jian | WeaponFamily::Tieshan => 0.72,
        WeaponFamily::Shuangbi => 0.64,
        WeaponFamily::Dadao => 0.48,
        WeaponFamily::Qiang | WeaponFamily::Tiegon => 0.36,
        WeaponFamily::Unarmed => 0.55,
    };
    let yaw_lag = (smoothed_turn_lag_rad * inertia_scale).clamp(-0.34, 0.34);
    let roll_lag = (smoothed_turn_lag_rad * inertia_scale * 0.42).clamp(-0.18, 0.18);
    let lag_rot = Quat::from_euler(EulerRot::YXZ, yaw_lag, 0.0, roll_lag);

    frame.blade_dir_char = (lag_rot * frame.blade_dir_char).normalize_or(frame.blade_dir_char);
    frame.slash_tangent_char =
        (lag_rot * frame.slash_tangent_char).normalize_or(frame.slash_tangent_char);
    frame.offhand_blade_dir_char =
        (lag_rot * frame.offhand_blade_dir_char).normalize_or(frame.offhand_blade_dir_char);
    frame.r_hand_offset_from_r_shoulder_char.x =
        (frame.r_hand_offset_from_r_shoulder_char.x - yaw_lag * 0.06).clamp(-0.28, 0.18);
    if !frame.is_two_handed_grip {
        frame.l_hand_offset_from_l_shoulder_char.x =
            (frame.l_hand_offset_from_l_shoulder_char.x + yaw_lag * 0.05).clamp(-0.14, 0.28);
    }
    frame
}

/// Applies cadence-coupled armed-run weapon arms strictly onto a live `loco_sota` running pose,
/// leaving `loco_sota`'s athletic sprint legs, hips, spine wave, and `-0.916` thorax counter-twist
/// 100% untouched while driving socket-inverted weapon hands & two-handed grip IK!
#[allow(clippy::too_many_arguments)]
pub fn solve_armed_run_arms_on_loco_pose(
    out_pose: &mut WorldSkeletonPose,
    base_loco_pose: &WorldSkeletonPose,
    spec: &RigSkeletonSpec,
    weapon: WeaponFamily,
    sock_cfg: &WeaponSocketConfig,
    carriage: &ArmedRunCarriageFrame,
) -> Vec3 {
    *out_pose = base_loco_pose.clone();
    let root_rot = base_loco_pose.root_rot;
    let r_shoulder_w = base_loco_pose.bone_world_pos[LocoBoneId::RUpperArm.idx()];
    let l_shoulder_w = base_loco_pose.bone_world_pos[LocoBoneId::LUpperArm.idx()];

    let r_hand_w = r_shoulder_w + root_rot * carriage.r_hand_offset_from_r_shoulder_char;
    let l_hand_w = l_shoulder_w + root_rot * carriage.l_hand_offset_from_l_shoulder_char;
    let world_blade_dir = (root_rot * carriage.blade_dir_char).normalize_or(root_rot * Vec3::Z);
    let (r_hand_w, world_blade_dir) = clamp_blade_ground_and_body_clearance(
        weapon,
        r_hand_w,
        world_blade_dir,
        base_loco_pose.hips_world_pos,
        base_loco_pose.bone_world_pos[LocoBoneId::Head.idx()],
        base_loco_pose.root_pos.y,
    );
    let world_slash_tan = (root_rot * carriage.slash_tangent_char).normalize_or(root_rot * Vec3::X);
    let world_offhand_dir =
        (root_rot * carriage.offhand_blade_dir_char).normalize_or(root_rot * Vec3::Z);
    let world_offhand_tan =
        (root_rot * carriage.offhand_slash_tangent_char).normalize_or(root_rot * Vec3::NEG_X);

    let arm_len = spec.upper_arm_len + spec.forearm_len;
    solve_w20_martial_arms_with_reach(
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
        (root_rot * carriage.r_elbow_pole_char).normalize_or(Vec3::NEG_X),
        (root_rot * carriage.l_elbow_pole_char).normalize_or(Vec3::X),
        carriage.grip_curl,
        carriage.is_two_handed_grip,
        // Allow up to `0.86 * arm_len` palm reach (`~0.489 m` on HM08) so two-handed `Qiang`/`Tiegon`
        // & `Dadao` wrists sit at `~0.38–0.42 m` (`~88°–102°` athletic elbow flex, zero soft-IK pullback!).
        (arm_len * 0.86).max(0.46),
    )
}

#[allow(dead_code)]
const _VERIFY_PI_HALF_IMPORT: f32 = FRAC_PI_2;
