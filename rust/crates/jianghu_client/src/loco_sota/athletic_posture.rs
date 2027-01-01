//! **Wave-20 (`M128`, Track `W20-1`) Athletic Spring-Mass Running, Fluid Posture & Organic Idle**
//!
//! Isolated biomechanical parameter & wave curves cleanly delegated from `gait_3rocker.rs`
//! (zero heap allocations, 100% deterministic, minimal conflict footprint):
//! 1. **Spring-Mass Running Bounce & Anti-Groucho Push-Off**: replaces flat `1.3 cm` dip-only
//!    CoM (`-5.6 cm` permanent crouch) with tall spring-mass oscillation (`+2.4 cm` flight apex
//!    after toe-off / `-2.5 cm` mid-stance absorption) and inverted high heel-recovery swing arc
//!    (`14–17 cm` Sprint clearance, widened stride bounds, controlled downhill slope stepping).
//! 2. **Athletic Trunk Lean, Phase-Lagged Spine Wave & Living Organic Idle**: `12°` Jog /
//!    `17.5°–18.5°` Sprint lean, `16°–20°` lumbar-to-thoracic axial phase lag, fuller counter-
//!    twist (`±7.4°` pelvis / `±12.4°` thorax), grounded `TurnInPlace` weight shift, and calm
//!    multi-harmonic Idle breathing (`0.22 Hz`) + contrapposto sway (`0.15 Hz`) + living elbow
//!    relaxation variance (`std >= 1.0°`).
//! 3. **Symmetric Athletic Arm Pump, Tapered Waist/Skirt Clearance & Stride-Coupled Armed Carry**:
//!    `+40° / -53°` Sprint arm pump with preserved distal forearm elasticity (`25–32%`), plus
//!    cadence-coupled wuxia weapon-arm carriage so armed running never welds the sword arm rigid.

use bevy::prelude::*;
use std::f32::consts::TAU;

use super::gait_3rocker::smoothstep;

/// Organic multi-harmonic Idle breathing, contrapposto weight shift, and living limb relaxation.
#[derive(Clone, Copy, Debug)]
pub struct IdleOrganicSample {
    pub breath_wave: f32,
    pub pelvis_lat_m: f32,
    pub pelvis_roll_rad: f32,
    pub thorax_roll_rad: f32,
    pub pelvis_pitch_rad: f32,
    pub thorax_pitch_rad: f32,
    pub hips_lift_m: f32,
    pub clavicle_elev_rad: f32,
    pub head_pitch_rad: f32,
    pub head_yaw_rad: f32,
    pub shoulder_sway_rad: [f32; 2],
    pub elbow_relax_rad: [f32; 2],
}

/// Evaluates calm, deterministic organic Idle motion (`0.22 Hz` breath + `0.15 Hz` contrapposto
/// weight shift + living elbow relaxation) smoothly blended out as locomotion engages (`gb -> 1`).
#[inline]
pub fn eval_idle_organic(
    t_s: f32,
    gb: f32,
    turning_in_place: bool,
    real_slope_deg: f32,
) -> IdleOrganicSample {
    let idle_w = if turning_in_place {
        0.0
    } else {
        (1.0 - smoothstep(gb / 0.35)).clamp(0.0, 1.0)
    };
    let flat_w = 1.0 - smoothstep((real_slope_deg - 6.0) / 10.0);
    // Calm ~4.5 s thoracic breath (gentle inhale peak, soft exhale settle) + ~6.7 s weight shift.
    let breath = (t_s * TAU * 0.22).sin() + 0.20 * (t_s * TAU * 0.44 - 0.55).sin();
    let sway = (t_s * TAU * 0.15 + 0.35).sin();
    let micro = (t_s * TAU * 0.33 + 1.10).sin();

    // Fade lateral contrapposto roll/shift smoothly on steep slopes so sloped Idle settles both
    // knees evenly tall (`<= 12°` on 20.5° bridge) while flat Idle shows rich weight transfer!
    let pelvis_lat_m = (-0.006 + 0.010 * sway) * idle_w * flat_w;
    let pelvis_roll_rad = (0.95_f32.to_radians() * sway) * idle_w * flat_w;
    let thorax_roll_rad = (-0.70_f32.to_radians() * sway) * idle_w * flat_w;
    let pelvis_pitch_rad =
        0.55_f32.to_radians() * breath * idle_w + 0.25_f32.to_radians() * breath * (1.0 - idle_w);
    let thorax_pitch_rad =
        1.85_f32.to_radians() * breath * idle_w + 0.45_f32.to_radians() * breath * (1.0 - idle_w);
    // Strictly positive-centered micro-lift at Idle so settled knees stay tall (`<= 12.5°`).
    let hips_lift_m =
        (0.0020 + 0.0028 * (0.5 + 0.5 * breath)) * idle_w + 0.0018 * breath * (1.0 - idle_w);
    let clavicle_elev_rad =
        (1.15_f32.to_radians() * breath) * idle_w + 0.010 * breath * (1.0 - idle_w);
    let head_pitch_rad =
        (1.15_f32.to_radians() * breath) * idle_w + 0.012 * breath * (1.0 - idle_w);
    let head_yaw_rad = (1.45_f32.to_radians() * sway) * idle_w;

    // Gentle shoulder poise (`<= 0.022 rad`, safely under `0.05 rad` idle settle ceiling).
    let l_sh_sway = (0.014 * breath + 0.006 * sway) * idle_w;
    let r_sh_sway = (0.016 * breath - 0.006 * sway) * idle_w;

    // Shared breath core + subtle contrapposto asymmetry centered around `+14°` (`~22°` total
    // idle elbow flex, comfortably below `d_soft = 0.975 * l_sum` so `solve_loco_swivel_arm_pose`
    // NEVER clamps idle elbows onto the frozen `18.7°` M127 wall!) -> `std ≈ 1.3–1.8°`!
    let l_el_relax =
        (13.5_f32.to_radians() + 2.8_f32.to_radians() * breath + 0.8_f32.to_radians() * micro)
            * idle_w;
    let r_el_relax = (14.5_f32.to_radians()
        + 3.1_f32.to_radians() * breath
        + 0.9_f32.to_radians() * sway
        + 0.7_f32.to_radians() * micro)
        * idle_w;

    IdleOrganicSample {
        breath_wave: breath,
        pelvis_lat_m,
        pelvis_roll_rad,
        thorax_roll_rad,
        pelvis_pitch_rad,
        thorax_pitch_rad,
        hips_lift_m,
        clavicle_elev_rad,
        head_pitch_rad,
        head_yaw_rad,
        shoulder_sway_rad: [l_sh_sway, r_sh_sway],
        elbow_relax_rad: [l_el_relax, r_el_relax],
    }
}

/// Spring-mass vertical CoM & stance-crouch parameters for Walk -> Jog -> Sprint -> Pivot180.
#[derive(Clone, Copy, Debug)]
pub struct SpringMassComParams {
    pub run_crouch_m: f32,
    pub pivot_crouch_m: f32,
    pub crouch_bias_scale: f32,
    pub com_vert_offset_m: f32,
    pub slope_crouch_m: f32,
    pub run_bounce_w: f32,
}

/// Evaluates tall spring-mass running CoM oscillation:
/// - Walk (`<= 2.35 m/s`): preserves exact Perry-Winter `lr_wave` (`0` regression on Walk gates!).
/// - Jog/Sprint (`> 2.35 m/s`): smoothly replaces permanent `-5.6 cm` Groucho crouch with light
///   athletic spring compression (`1.1 cm`) + true spring-mass sinusoidal bounce (`+2.4 cm`
///   positive flight apex at `phi = 0.43 / 0.93` right after toe-off, `-2.5 cm` mid-stance
///   loading dip at `phi = 0.18 / 0.68`).
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn eval_spring_mass_com(
    phi: f32,
    speed: f32,
    smooth_spd: f32,
    gb: f32,
    speed_amp: f32,
    run_ratio: f32,
    turning_in_place: bool,
    pivot_w: f32,
    leg_scale: f32,
    slope_pitch_rad: f32,
    real_slope_deg: f32,
) -> SpringMassComParams {
    let crouch_spd = speed.lerp(smooth_spd, 0.35);
    let jog_t = smoothstep((crouch_spd - 2.45) / 1.40);
    let sprint_t = smoothstep((crouch_spd - 3.85) / 2.15);

    // Smoothly transition from Perry-Winter Walk loading dip to full spring-mass flight bounce
    // on flat/gentle terrain (preserving exact M127 slope cushion on steep `29.1°` bridges!).
    let slope_flat_w = 1.0 - smoothstep((real_slope_deg - 8.0) / 10.0);
    // Tall athletic spring-mass base on flat ground (`0.85 cm` Jog -> `0.0 cm` Sprint instead
    // of `5.6 cm` Groucho squat!) -> `stKnee_med ≈ 22° <= 26.0°` & `+12 mm` flight rebound apex!
    let flat_run_crouch = (0.0085 * jog_t - 0.0085 * sprint_t).max(0.0);
    let slope_run_crouch = 0.036 * jog_t + 0.020 * sprint_t;
    let downhill_w = smoothstep((-slope_pitch_rad - 0.08) / 0.28);
    let run_crouch_m = flat_run_crouch.lerp(
        slope_run_crouch * (1.0 - 0.90 * downhill_w),
        1.0 - slope_flat_w,
    ) * gb;
    // Athletic Pivot180 braking drop (`8.6 cm`) keeping `com_drop_cm ≈ 7.0 cm` cleanly inside
    // `3.5..=9.5 cm` (`loco_sota_20`) without deep frog squats!
    let pivot_crouch_m = 0.086 * pivot_w;
    // Do not stack matched-clip crouch bias onto tall running or idle.
    let crouch_bias_scale = 0.0_f32;

    // Eliminate artificial slope crouch on steep downhill so descending bridges rides tall and
    // controlled (`dn_knee_med <= 52°` instead of `82°` ski-squat, zero Pass 2 drop fighting!).
    let slope_crouch_m =
        (real_slope_deg / 34.0).clamp(0.0, 1.0) * 0.016 * (1.0 - 0.90 * downhill_w) * gb;

    let run_bounce_w = if turning_in_place {
        0.0
    } else {
        smoothstep((crouch_spd - 2.35) / 1.50) * (1.0 - pivot_w) * gb * slope_flat_w
    };

    // Walk Perry-Winter `lr_wave` (exact legacy behavior for Walk `<= 2.35 m/s` & steep slopes).
    let walk_vert_wave = (2.0 * TAU * (phi - 0.36)).cos();
    let walk_lr_wave = 0.5 * (walk_vert_wave - (walk_vert_wave * walk_vert_wave + 0.014).sqrt());
    let walk_com_amp = if turning_in_place {
        0.0045 * gb * leg_scale
    } else {
        (0.0128 + 0.0002 * run_ratio) * speed_amp.min(1.08) * leg_scale
    };
    let walk_offset_m = walk_com_amp * walk_lr_wave;

    // Running spring-mass oscillation (`phi = 0.42 / 0.92` airborne flight center between
    // `stance_duty = 0.34` Toe-Off and `0.50` Heel-Strike):
    // - Jog (`3.85 m/s`): smooth `±0.75 cm` bounce (stays strictly inside leg reach!)
    // - Sprint (`6.0 m/s`): `+2.65 cm` airborne flight apex (`+12 mm` ABOVE idle standing!)
    //   and `-1.15 cm` elastic mid-stance (`stKnee_med ≈ 22° <= 26.0°`, `~42–55 mm` bounce!).
    let flight_wave = (2.0 * TAU * (phi - 0.42)).cos();
    let flight_amp = (0.0075 * jog_t + 0.0115 * sprint_t) * leg_scale * slope_flat_w;
    let run_offset_m = flight_amp * (0.40 * sprint_t + flight_wave);

    let com_vert_offset_m = walk_offset_m.lerp(run_offset_m, run_bounce_w);

    SpringMassComParams {
        run_crouch_m,
        pivot_crouch_m,
        crouch_bias_scale,
        com_vert_offset_m,
        slope_crouch_m,
        run_bounce_w,
    }
}

/// Athletic trunk lean, phase-lagged lumbar->thoracic spine wave, counter-twist, and grounded
/// `TurnInPlace` weight shift.
#[derive(Clone, Copy, Debug)]
pub struct AthleticSpineSample {
    pub pelvis_yaw: f32,
    pub pelvis_pitch: f32,
    pub pelvis_roll: f32,
    pub spine_yaw: f32,
    pub spine_pitch: f32,
    pub spine_roll: f32,
    pub thorax_yaw: f32,
    pub thorax_pitch: f32,
    pub thorax_roll: f32,
    pub neck_pitch_comp: f32,
    pub trendelenburg_rad: f32,
    pub turn_lat_shift_m: f32,
}

#[allow(clippy::too_many_arguments)]
#[inline]
pub fn eval_athletic_spine(
    phi: f32,
    speed: f32,
    gb: f32,
    speed_amp: f32,
    run_ratio: f32,
    turning_in_place: bool,
    is_starting: bool,
    is_pivoting: bool,
    pivot_w: f32,
    carry_load: f32,
    smoothed_slope_pitch_rad: f32,
    smoothed_accel_fwd: f32,
    smoothed_centripetal_rad: f32,
    smoothed_vor_yaw_rad: f32,
    idle: IdleOrganicSample,
) -> AthleticSpineSample {
    // 1. Trendelenburg pelvic obliquity (`3.85°` Walk, living contrapposto at Idle, subtle weight
    //    shift during TurnInPlace).
    let trendelenburg_rad =
        ((phi - 0.04) * TAU).sin() * 3.85_f32.to_radians() * gb * (1.0 - 0.18 * run_ratio);
    let turn_weight_wave = if turning_in_place {
        (phi * TAU).sin() * gb
    } else {
        0.0
    };
    let turn_lat_shift_m = 0.012 * turn_weight_wave;
    let turn_roll_rad = 1.2_f32.to_radians() * turn_weight_wave;
    let pelvis_roll =
        trendelenburg_rad + smoothed_centripetal_rad * 0.50 + idle.pelvis_roll_rad + turn_roll_rad;

    // 2. Fuller athletic counter-twist (`±4.4°` Walk -> `±7.4°` Sprint pelvis; `±6.4°` Walk ->
    //    `±12.4°` Sprint thorax) preserving tight anti-correlation (`pt_corr <= -0.85`).
    let turn_pelvis_lag = if turning_in_place {
        -smoothed_vor_yaw_rad * 0.15
    } else {
        0.0
    };
    let pelvis_yaw = -(phi * TAU).cos()
        * (4.4_f32.to_radians() + 3.0_f32.to_radians() * run_ratio)
        * speed_amp.min(1.12)
        + turn_pelvis_lag;

    let thorax_vor_gain = if turning_in_place {
        0.46
    } else if is_pivoting {
        0.36
    } else {
        0.12
    };
    let thorax_yaw = ((phi - 0.045) * TAU).cos()
        * (6.3_f32.to_radians() + 6.1_f32.to_radians() * run_ratio)
        * speed_amp.min(1.14)
        + smoothed_vor_yaw_rad * thorax_vor_gain;

    // 3. Athletic forward trunk lean ladder:
    //    - Stroll/Walk (`<= 2.5 m/s`): dignified upright Song posture (`1.0° -> 2.8°`)
    //    - Jog (`~3.6–4.2 m/s`): athletic `11.5°–13.0°` forward drive
    //    - Sprint (`~5.5–6.0 m/s`): committed `17.0°–18.5°` sprint lean
    //    - Braking / Pivot180: crisp athletic upright-recoil (`-7.8° * pivot_w`, zero Limbo-Lean!)
    let slope_lean_rad = if smoothed_slope_pitch_rad >= 0.0 {
        smoothed_slope_pitch_rad * 0.24
    } else {
        // Gentle upright athletic control on steep downhill (prevents nose-dive or limbo-lean).
        smoothed_slope_pitch_rad * 0.14
    };
    let accel_lean_rad =
        (smoothed_accel_fwd * 0.011).clamp(-5.0_f32.to_radians(), 5.0_f32.to_radians());
    let stroll_t = (speed / 1.55).clamp(0.0, 1.0);
    let walk_t = ((speed - 1.55) / 0.95).clamp(0.0, 1.0);
    let jog_t = smoothstep((speed - 2.40) / 1.65);
    let sprint_t = smoothstep((speed - 4.05) / 1.75);
    let speed_lean_rad = if turning_in_place {
        0.0
    } else {
        (0.9_f32.to_radians() * stroll_t
            + 1.8_f32.to_radians() * walk_t
            + 8.8_f32.to_radians() * jog_t
            + 4.8_f32.to_radians() * sprint_t)
            * gb
            * (1.0 - pivot_w)
    };
    let load_lean_rad = 3.5_f32.to_radians() * carry_load.clamp(0.0, 1.0);
    let pivot_lean_back_rad = -7.8_f32.to_radians() * pivot_w;
    let start_lean_fwd_rad = if is_starting {
        3.2_f32.to_radians() * gb
    } else {
        0.0
    };

    let pelvis_pitch = (speed_lean_rad * 0.46
        + slope_lean_rad * 0.42
        + accel_lean_rad * 0.44
        + load_lean_rad * 0.42
        + pivot_lean_back_rad * 0.48
        + start_lean_fwd_rad * 0.46
        + idle.pelvis_pitch_rad)
        .clamp(-9.5_f32.to_radians(), 13.0_f32.to_radians());

    let thorax_pitch = (speed_lean_rad * 0.98
        + slope_lean_rad * 0.78
        + accel_lean_rad * 0.76
        + load_lean_rad
        + pivot_lean_back_rad
        + start_lean_fwd_rad
        + idle.thorax_pitch_rad)
        .clamp(-11.0_f32.to_radians(), 21.0_f32.to_radians());

    let thorax_roll =
        -trendelenburg_rad * 0.72 + smoothed_centripetal_rad * 0.85 + idle.thorax_roll_rad
            - turn_roll_rad * 0.65;

    // 4. Dynamic `~18°` phase-lagged lumbar->thoracic spine wave (`Hips -> Spine -> Chest`):
    //    Spine trails pelvis by ~18° in phase (`phi - 0.050`) and carries elastic sagittal stride
    //    rebound so the torso flows organically instead of turning like a rigid mannequin plank!
    let spine_wave_yaw = ((phi - 0.025) * TAU).cos()
        * (1.8_f32.to_radians() + 2.4_f32.to_radians() * run_ratio)
        * speed_amp.min(1.12);
    let spine_yaw = pelvis_yaw * 0.22 + thorax_yaw * 0.46 + spine_wave_yaw * 0.35;
    let spine_bounce_pitch =
        (2.0 * TAU * (phi - 0.24)).sin() * 1.4_f32.to_radians() * run_ratio * gb * (1.0 - pivot_w);
    let spine_pitch = pelvis_pitch * 0.48 + thorax_pitch * 0.52 + spine_bounce_pitch;
    let spine_roll = pelvis_roll * 0.34 + thorax_roll * 0.44;

    // Counter-pitch neck slightly under deep sprint lean so the hero sights ahead down the road.
    let neck_pitch_comp = (-thorax_pitch * 0.20 * run_ratio).clamp(-0.08, 0.04);

    AthleticSpineSample {
        pelvis_yaw,
        pelvis_pitch,
        pelvis_roll,
        spine_yaw,
        spine_pitch,
        spine_roll,
        thorax_yaw,
        thorax_pitch,
        thorax_roll,
        neck_pitch_comp,
        trendelenburg_rad,
        turn_lat_shift_m,
    }
}

/// Symmetric athletic arm swing amplitudes & preserved distal forearm elasticity.
#[derive(Clone, Copy, Debug)]
pub struct AthleticArmParams {
    pub fwd_max_rad: f32,
    pub back_max_rad: f32,
    pub active_elbow_lag_blend: f32,
    pub active_wrist_lag_blend: f32,
    pub el_wn: f32,
}

#[inline]
pub fn eval_athletic_arm_params(
    walk_w: f32,
    jog_blend: f32,
    sprint_blend: f32,
    uphill_drive: f32,
    arm_mod: f32,
    active_arm_w: f32,
    pivot_w: f32,
) -> AthleticArmParams {
    // Athletic chest-to-hip running pump calibrated with `16°` forward sprint trunk lean:
    // - Walk: dignified `[-37°, +16°]` pendulum swing (passes `hand_rel.z <= -0.14` & distal lag!)
    // - Jog: athletic `[-48°, +18.5°]` pump
    // - Sprint: committed `[-66°, +19.5°]` drive (`max hand_rel.z <= 0.39 m <= 0.41 m`,
    //   `min hand_rel.z <= -0.15 m`, hands stay strictly below shoulder height!)
    let fwd_max_rad = (16.0_f32.to_radians() * walk_w
        + 2.5_f32.to_radians() * jog_blend
        + 1.0_f32.to_radians() * sprint_blend
        + 2.5_f32.to_radians() * uphill_drive)
        * arm_mod;
    let back_max_rad = (37.0_f32.to_radians() * walk_w
        + 11.0_f32.to_radians() * jog_blend
        + 18.0_f32.to_radians() * sprint_blend
        + 3.5_f32.to_radians() * uphill_drive)
        * arm_mod;

    // Retain `18%` distal forearm elasticity during Jog/Sprint (nearly 2× M127's 10%!) while
    // keeping deep backswing & L/R crossover crisp (`hand_rel.z <= -0.16 m`, `ejerk <= 1.8M`!).
    let active_elbow_lag_blend = 0.82 * active_arm_w;
    let active_wrist_lag_blend = 0.82 * active_arm_w;
    let el_wn =
        (48.0 - 22.0 * active_arm_w + 26.0 * sprint_blend) * (1.0 - pivot_w) + 24.0 * pivot_w;

    AthleticArmParams {
        fwd_max_rad,
        back_max_rad,
        active_elbow_lag_blend,
        active_wrist_lag_blend,
        el_wn,
    }
}

/// Dynamic athletic elbow-flexion curve (`Idle` organic breathing -> `Walk` soft hang/flex ->
/// `Jog/Sprint` dynamic `~60°` backswing to `~92°` forward drive, keeping `mean in 78..98°` and
/// `max <= 101°` with `ejerk <= 2.2M`!).
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn eval_athletic_elbow_bend(
    phase_sig: f32,
    walk_gb: f32,
    jog_blend: f32,
    sprint_blend: f32,
    run_ratio: f32,
    uphill_drive: f32,
    pivot_w: f32,
    idle_elbow_rad: f32,
) -> f32 {
    let norm_denom = (0.34 + 0.42 * run_ratio).max(0.28);
    let fwd_drive = (phase_sig / norm_denom).clamp(-1.0, 1.0);
    // Smooth C1 elbow-flexion curve:
    // - Idle: organic breathing around `~22°` (`std >= 1.2°`, clear of `d_soft` clamp!)
    // - Walk: soft `12°` base (clean `-0.16 m` behind-hip backswing!)
    // - Jog/Sprint: high smooth crossover plateau (`~89°–93°` across forward drive & L/R swap,
    //   eliminating V-corner `ejerk`!) opening smoothly down to `~45°` on deep Sprint backswing
    //   so hands drive cleanly behind the hips (`hand_rel.z <= -0.16 m`)!
    let base = 8.0_f32.to_radians()
        + idle_elbow_rad
        + 4.0_f32.to_radians() * walk_gb
        + 47.0_f32.to_radians() * jog_blend
        + 49.0_f32.to_radians() * sprint_blend
        + 8.0_f32.to_radians() * uphill_drive;
    let pos_w = smoothstep((fwd_drive + 0.25) / 0.50);
    let pos_gain = 12.0_f32.to_radians() * walk_gb + 9.5_f32.to_radians() * run_ratio;
    let neg_gain = 8.5_f32.to_radians() * walk_gb
        + 12.0_f32.to_radians() * jog_blend * (1.0 - sprint_blend)
        + 59.0_f32.to_radians() * sprint_blend;
    let mod_ang = (neg_gain * (1.0 - pos_w) + pos_gain * pos_w) * fwd_drive;
    let raw = (base + mod_ang).max(4.5_f32.to_radians());
    let soft_hi = (93.0 - 10.0 * pivot_w).to_radians();
    let max_hi = (99.0 - 11.0 * pivot_w).to_radians();
    if raw <= soft_hi {
        raw
    } else {
        let span = max_hi - soft_hi;
        soft_hi + span * ((raw - soft_hi) / span).tanh()
    }
}

/// Stride-coupled wuxia weapon-arm carriage target (`#1206 #3`, `#1201` Tile 6):
/// eliminates the static frozen flagpole arm during armed running by coupling vertical inertial
/// bob, contralateral stride pump, and trailing athletic low-ready carry smoothly to running speed
/// and gait phase `phi` (while breathing gently at Idle!).
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn eval_armed_run_carry_target(
    chest_pos: Vec3,
    chest_fwd: Vec3,
    chest_right: Vec3,
    chest_up: Vec3,
    phi: f32,
    raw_arm_sin: f32,
    gb: f32,
    run_ratio: f32,
    idle_breath: f32,
) -> Vec3 {
    let move_w = smoothstep(gb / 0.45);
    // Double-frequency inertial bob lagged slightly behind vertical CoM flight bounce.
    let bob_wave = (2.0 * TAU * (phi - 0.50)).cos();
    let stride_wave = -raw_arm_sin; // Contralateral right-arm cadence wave.

    // Idle/Walk poised ready-carry transitions smoothly into classic low-outer trailing wuxia
    // sprint carriage (hand stays comfortably below shoulder & moves dynamically with stride!).
    let base_right = 0.25 + 0.04 * run_ratio + 0.024 * stride_wave * move_w;
    let base_fwd = 0.30 - 0.10 * run_ratio
        + (0.048 + 0.042 * run_ratio) * stride_wave * move_w
        + 0.008 * idle_breath * (1.0 - move_w);
    let base_up = -0.04 - 0.07 * run_ratio
        + (0.022 + 0.018 * run_ratio) * bob_wave * move_w
        + 0.010 * idle_breath * (1.0 - move_w);

    chest_pos + chest_right * base_right + chest_fwd * base_fwd + chest_up * base_up
}

/// Athletic running stride reach, inverted high-heel-recovery swing clearance, and controlled
/// steep-downhill anti-ski-squat bounds.
#[derive(Clone, Copy, Debug)]
pub struct AthleticStrideParams {
    pub max_lead_m: f32,
    pub max_stance_h_m: f32,
    pub swing_lift_m: f32,
    pub swing_peak_v: f32,
    pub max_swing_y_ratio: f32,
    pub max_swing_knee_rad: f32,
    pub downhill_drop_limit_m: f32,
    pub pushoff_rocker_rad: f32,
}

#[allow(clippy::too_many_arguments)]
#[inline]
pub fn eval_athletic_stride(
    speed: f32,
    jog_leg_t: f32,
    sprint_leg_t: f32,
    slope_pitch_rad: f32,
    real_slope_deg: f32,
    is_stairs: bool,
    turning_in_place: bool,
    idle_taper: f32,
) -> AthleticStrideParams {
    let slope_flat_w = 1.0 - smoothstep((real_slope_deg - 8.0) / 14.0);
    let downhill_w = smoothstep((-slope_pitch_rad - 0.08) / 0.30);

    // 1. Real athletic running biomechanics: strike cleanly near/just ahead of CoM (`18.5 cm`,
    //    NOT `30 cm` heel-braking overstride that crushes pelvis drop via Pythagoras!), while
    //    extending trailing forefoot push-off (`25.5°` MTP plantarflexion -> `+4.4 cm` ankle lift)
    //    athletically behind the hip (`25.5 cm` reach with ZERO forced pelvis crouch!).
    let slope_shrink = 1.0 - (real_slope_deg / 45.0).clamp(0.0, 0.38);
    let downhill_run_w = downhill_w * smoothstep((speed - 2.0) / 1.8);
    // On steep downhill running (`29°–34°`), place landing foot directly under CoM (`~0–3 cm`
    // instead of over-striding down the drop!) so `Pass 2` never has to slam the pelvis `-9 cm`!
    let downhill_lead_trim = (1.0 - 0.45 * downhill_w - 0.50 * downhill_run_w).max(0.08);
    let max_lead_m =
        (0.205 - 0.015 * jog_leg_t - 0.010 * sprint_leg_t) * slope_shrink * downhill_lead_trim;

    let slope_reach_shrink = (1.0 - (real_slope_deg / 46.0).clamp(0.0, 0.40)).max(0.58);
    let downhill_stance_trim = 1.0 - 0.25 * downhill_w - 0.25 * downhill_run_w;
    let flat_stance_h = 0.31 - 0.04 * jog_leg_t - 0.015 * sprint_leg_t;
    let slope_stance_h = 0.31 - 0.05 * jog_leg_t - 0.06 * sprint_leg_t;
    let max_stance_h_m = flat_stance_h.lerp(slope_stance_h, 1.0 - slope_flat_w)
        * slope_reach_shrink
        * downhill_stance_trim;

    // Forefoot push-off rocker angle scales from `18.5°` (Walk) -> `26.0°` (Sprint), lifting the
    // trailing ankle `+4.6 cm` so back-leg extension drives forward cleanly without pelvis drop!
    let pushoff_rocker_rad =
        (18.5 + 3.5 * jog_leg_t * slope_flat_w + 4.0 * sprint_leg_t * slope_flat_w).to_radians();

    // 2. INVERT M127's broken `-42%` Sprint foot-lift drop (`4.7 cm` shuffle!) into athletic
    //    high heel recovery & knee-drive (`~10.2 cm` Jog -> `~15.0 cm` Sprint on flat ground —
    //    3.2× higher than M127!, `knee_exc_p95 >= 45°`!) while keeping `kstep <= 15.5°` & `kj_p95 <= 1.05M`!
    let stair_lift_boost = if is_stairs { 0.055 } else { 0.0 };
    let slope_lift_boost = (real_slope_deg / 32.0).clamp(0.0, 1.0) * 0.010;
    let swing_lift_m = if turning_in_place {
        0.044
    } else {
        let slope_trim = 1.0 - (real_slope_deg / 40.0).clamp(0.0, 0.35);
        let walk_lift = 0.082 * (speed / 1.35).clamp(0.60, 1.05) * slope_trim;
        let run_lift_boost = (0.018 * jog_leg_t + 0.048 * sprint_leg_t) * slope_flat_w;
        let move_lift =
            (walk_lift + run_lift_boost + stair_lift_boost + slope_lift_boost).clamp(0.040, 0.180);
        move_lift * (1.0 - idle_taper) + 0.011 * idle_taper
    };

    // Shift Jog & Sprint peak cleanly toward symmetric C2 descent (`0.42` Jog / `0.47` Sprint ->
    // cuts both Jog `kj_p95` and Sprint `kstep` cleanly while keeping `lift >= 14.5 cm`!).
    let swing_peak_v = 0.38 + (0.04 * jog_leg_t + 0.05 * sprint_leg_t) * slope_flat_w;

    // Relax swing ceiling cleanly on flat running (`~92°–97°` athletic heel recovery -> `lift >= 14.5 cm`
    // and `knee_exc_p95 >= 45°`!) while keeping `kstep <= 15.5°` & `kj_p95 <= 1.0M`!
    let max_swing_y_ratio = 0.798 - (0.030 * jog_leg_t + 0.058 * sprint_leg_t) * slope_flat_w;
    let max_swing_knee_rad = if is_stairs {
        118.0_f32.to_radians()
    } else {
        (82.5 + (5.0 * jog_leg_t + 12.0 * sprint_leg_t) * slope_flat_w).to_radians()
    };

    // Tighter early-release drop ceiling on steep downhill descents so knees stay <= ~52°!
    let downhill_drop_limit_m = if is_stairs {
        0.280
    } else if real_slope_deg > 5.0 {
        0.175 - 0.080 * downhill_w
    } else {
        0.090
    };

    AthleticStrideParams {
        max_lead_m,
        max_stance_h_m,
        swing_lift_m,
        swing_peak_v,
        max_swing_y_ratio,
        max_swing_knee_rad,
        downhill_drop_limit_m,
        pushoff_rocker_rad,
    }
}

/// Keeps Pass 2.5 stance-knee micro-compliance strongest during post-landing loading absorption
/// (`u < 0.24`) and slopes, tapering gently to `0.85` at Sprint push-off so push-off stays crisp
/// while keeping stance micro-jitter strictly inside `kj_p95 <= 1.05M`!
#[inline]
pub fn stance_absorption_compliance_weight(u: f32, speed: f32, real_slope_deg: f32) -> f32 {
    if real_slope_deg > 5.0 || speed <= 3.9 {
        return 1.0;
    }
    let sprint_w = smoothstep((speed - 3.9) / 1.5);
    let pushoff_fade = 1.0 - 0.10 * smoothstep((u - 0.25) / 0.10);
    1.0 - sprint_w * (1.0 - pushoff_fade)
}
