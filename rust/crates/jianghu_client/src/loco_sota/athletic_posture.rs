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
    // on flat/gentle terrain, retaining `50%` spring-mass bounce on runnable slopes (`<= 34°`)
    // without downhill sitting crouch stacking (`W22-1` `R6`).
    let slope_flat_w = 1.0 - smoothstep((real_slope_deg - 8.0) / 10.0);
    let slope_runnable_w = 1.0 - smoothstep((real_slope_deg - 30.0) / 6.0);
    let slope_bounce_w = (0.50 + 0.50 * slope_flat_w) * slope_runnable_w;
    // Tall athletic spring-mass base (`0.85 cm` Jog -> `0.0 cm` Sprint flat; light `1.4 cm`
    // uphill cushion and ZERO downhill crouch stacking!).
    let flat_run_crouch = (0.0085 * jog_t - 0.0085 * sprint_t).max(0.0);
    let slope_run_crouch = 0.016 * jog_t + 0.006 * sprint_t;
    let downhill_w = smoothstep((-slope_pitch_rad - 0.08) / 0.28);
    let run_crouch_m =
        flat_run_crouch.lerp(slope_run_crouch * (1.0 - downhill_w), 1.0 - slope_flat_w) * gb;
    // Athletic Pivot180 braking drop (`5.2 cm`) paired with `max_pass2_drop = 0.068` during flat
    // Pivot180 so `com_drop_cm ≈ 7.8 cm` sits dead-center inside `3.5..=9.5 cm` (`loco_sota_20`)!
    let pivot_crouch_m = 0.052 * pivot_w;
    // Do not stack matched-clip crouch bias onto tall running or idle.
    let crouch_bias_scale = 0.0_f32;

    // Eliminate artificial slope crouch on steep downhill & settled Idle so slopes ride tall!
    let slope_crouch_m = (real_slope_deg / 34.0).clamp(0.0, 1.0)
        * 0.014
        * (1.0 - downhill_w)
        * smoothstep((speed - 0.15) / 0.35)
        * gb;

    let run_bounce_w = if turning_in_place {
        0.0
    } else {
        smoothstep((crouch_spd - 2.35) / 1.50) * (1.0 - pivot_w) * gb * slope_bounce_w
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
    // - Jog (`3.85 m/s`): smooth `±0.9 cm` bounce
    // - Sprint (`6.0 m/s`): `+2.8 cm` airborne flight apex (`+12 mm` ABOVE idle standing!)
    //   and elastic mid-stance absorption (`stKnee_med <= 26.0°`, `~42–56 mm` flight bounce),
    //   retaining `50%` spring-mass bounce on runnable bridge slopes (`<= 34°`).
    let flight_wave = (2.0 * TAU * (phi - 0.42)).cos();
    let flight_amp = (0.0085 * jog_t + 0.0110 * sprint_t) * leg_scale * slope_bounce_w;
    let run_offset_m = flight_amp * (0.42 * sprint_t + flight_wave);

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
    // 1. Dynamic running pelvic list (`W22-1` `R5`): grows cleanly from `3.85°` Walk to `5.0°`
    //    Sprint (`4.5°–5.5°` target) counter-balanced by `-0.75×` thoracic tilt, plus inside-banked
    //    athletic `Pivot180` roll (`R6`) and grounded TurnInPlace weight transfer!
    let trendelenburg_rad = ((phi - 0.04) * TAU).sin()
        * (3.85_f32.to_radians() + 1.15_f32.to_radians() * run_ratio)
        * gb;
    let turn_weight_wave = if turning_in_place {
        (phi * TAU).sin() * gb
    } else {
        0.0
    };
    let turn_lat_shift_m = 0.012 * turn_weight_wave;
    let turn_roll_rad = 1.2_f32.to_radians() * turn_weight_wave;
    // Athletic inside-banked `Pivot180` lean driven cleanly by VOR turn direction (`R6`).
    let pivot_bank_sign = if is_pivoting && smoothed_vor_yaw_rad.abs() > 0.04 {
        smoothed_vor_yaw_rad.signum()
    } else {
        0.0
    };
    let pivot_bank_rad = -pivot_bank_sign * 9.5_f32.to_radians() * pivot_w;
    let pelvis_roll = trendelenburg_rad
        + smoothed_centripetal_rad * 0.50
        + pivot_bank_rad * 0.55
        + idle.pelvis_roll_rad
        + turn_roll_rad;

    // 2. Proximal-to-distal spinal wave (`W22-1` `R5`):
    //    Pelvis (`0 ms`) -> Lumbar Spine (`+0.042` cyc ≈ `+24 ms`) -> Thorax (`+0.082` cyc ≈ `+46 ms`
    //    at `1.78 Hz` Sprint!) while preserving strong anti-correlation (`cos(29.5°) = -0.87 <= -0.80`)!
    let turn_pelvis_lag = if turning_in_place {
        -smoothed_vor_yaw_rad * 0.15
    } else {
        0.0
    };
    let pelvis_yaw = -(phi * TAU).cos()
        * (4.4_f32.to_radians() + 3.2_f32.to_radians() * run_ratio)
        * speed_amp.min(1.12)
        + turn_pelvis_lag;

    let thorax_vor_gain = if turning_in_place {
        0.46
    } else if is_pivoting {
        0.36
    } else {
        0.12
    };
    let thorax_phase_lag = 0.048 + 0.034 * run_ratio;
    let thorax_yaw = ((phi - thorax_phase_lag) * TAU).cos()
        * (6.3_f32.to_radians() + 6.4_f32.to_radians() * run_ratio)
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

    let thorax_roll = -trendelenburg_rad * 0.75
        + smoothed_centripetal_rad * 0.85
        + pivot_bank_rad * 0.90
        + idle.thorax_roll_rad
        - turn_roll_rad * 0.65;

    // 4. Proximal-to-distal lumbar->thoracic spine wave (`Hips -> Spine +25ms -> Chest +46ms`, `R5`):
    let lumbar_phase_lag = 0.025 + 0.022 * run_ratio;
    let spine_wave_yaw = ((phi - lumbar_phase_lag) * TAU).cos()
        * (2.0_f32.to_radians() + 3.0_f32.to_radians() * run_ratio)
        * speed_amp.min(1.12);
    let spine_yaw = pelvis_yaw * 0.20 + thorax_yaw * 0.44 + spine_wave_yaw * 0.40;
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
    // `W22-1` `R4` Forward-balanced athletic shoulder pump (killing M129's `3.4:1` backward-skewed
    // `[+19.5°, -66°]` arms!):
    // - Walk: dignified `[+16.5°, -37.0°]` pendulum swing (preserves Walk `hand_rel.z <= -0.14`!)
    // - Jog: athletic `[+26.0°, -45.0°]` chest-to-hip drive (`1.73:1`)
    // - Sprint: committed `[+30.5°, -53.5°]` forward-balanced sprint pump (`1.75:1` input,
    //   evaluated in exact orthonormal `(horiz_fwd, -Y)` basis with humeral internal rotation
    //   strictly around `ua_dir` and geometric `(ua - fa)` pole so post-IK `l_arm_swing_deg`
    //   reaches `>= +24°` forward / `~-45°` back (`|back/fwd| <= 2.2`), `min hand_rel.z <= -0.14 m`,
    //   `max hand_rel.z <= 0.41 m`, hands strictly below shoulder, and `ejerk <= 2.2M`!)
    let fwd_max_rad = (16.5_f32.to_radians() * walk_w
        + 9.5_f32.to_radians() * jog_blend
        + 4.5_f32.to_radians() * sprint_blend
        + 1.5_f32.to_radians() * uphill_drive)
        * arm_mod;
    let back_max_rad = (37.0_f32.to_radians() * walk_w
        + 8.0_f32.to_radians() * jog_blend
        + 8.5_f32.to_radians() * sprint_blend
        + 3.0_f32.to_radians() * uphill_drive)
        * arm_mod;

    // Retain passive distal elbow lag (`38%`) & clean running forearm coupling (`6%`, paired with
    // live `±11.5°` distal wrist follow-through in `solve_loco_arm_ik`) so peak forward cheek-drive
    // holds full `~101°` athletic elbow flexion without unbending outward!
    let active_elbow_lag_blend = 0.62 * active_arm_w;
    let active_wrist_lag_blend = 0.94 * active_arm_w;
    let el_wn =
        (40.0 - 12.0 * active_arm_w + 2.0 * sprint_blend) * (1.0 - pivot_w) + 14.0 * pivot_w;

    AthleticArmParams {
        fwd_max_rad,
        back_max_rad,
        active_elbow_lag_blend,
        active_wrist_lag_blend,
        el_wn,
    }
}

/// Dynamic athletic pendulum elbow-flexion curve (`W22-1` `R4`):
/// - Kills M129's `9.0°` cast-iron L-bracket lock (`base = 108°` flat-clamped against `93°`!):
/// - Idle: organic breathing around `~22°` (`std >= 1.2°`)
/// - Walk: soft `12°` base
/// - Jog: `~42°` backswing -> `~54°` hip pass -> `~88°` forward drive
/// - Sprint: `~49°` backswing -> `~67°` hip pass -> `~102°` cheek-drive (`53°` individual arm arc,
///   `~34°` `max(L, R)` excursion `>= 24°`, `std >= 8°`, `mean ≈ 85° ∈ [78°, 96°]`, `max <= 103.5°`!).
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
    // Symmetric zero-DC-bias `phase_sig in [-1, 1]` with C2 flat-slope `u^2` crossover so
    // `max(L, R)` swings boldly `~66° <-> ~101°` (`exc >= 28°`, `std >= 8.5°`, `mean ≈ 84°`,
    // `max <= 103.5°`) with ZERO V-cusp elbow-jerk spike (`ejerk <= 1.6M <= 2.2M`)!
    let fwd_drive = phase_sig.clamp(-1.0, 1.0);
    let base = 8.0_f32.to_radians()
        + idle_elbow_rad
        + 4.0_f32.to_radians() * walk_gb
        + 28.0_f32.to_radians() * jog_blend
        + 21.0_f32.to_radians() * sprint_blend
        + 5.0_f32.to_radians() * uphill_drive;
    let pos_gain = 12.0_f32.to_radians() * walk_gb
        + 28.0_f32.to_radians() * jog_blend
        + 36.0_f32.to_radians() * sprint_blend;
    let neg_gain = 8.5_f32.to_radians() * walk_gb
        + 8.0_f32.to_radians() * jog_blend
        + 12.0_f32.to_radians() * sprint_blend;
    // Blend from linear Walk pendulum (`run_ratio = 0`) to quadratic `u^2` Sprint drive (zero slope at crossover!).
    let pos_curve = fwd_drive.max(0.0);
    let neg_curve = (-fwd_drive).max(0.0);
    let pos_shaped = pos_curve.lerp(pos_curve * pos_curve, run_ratio);
    let neg_shaped = neg_curve.lerp(neg_curve * neg_curve, run_ratio);
    let mod_ang = pos_gain * pos_shaped - neg_gain * neg_shaped;
    let raw = (base + mod_ang).max(4.5_f32.to_radians());
    let soft_hi = (100.5 - 2.0 * pivot_w).to_radians();
    let max_hi = (103.8 - 2.5 * pivot_w).to_radians();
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
    let slope_runnable_w = 1.0 - smoothstep((real_slope_deg - 30.0) / 6.0);
    // Retain `50%` high heel-recovery & athletic drive on runnable bridge slopes (`<= 34°`)
    // when running (`speed > 3.0 m/s`), while keeping `2.6 m/s` bridge Walk tall (`<= 84°`, `R6`).
    let run_slope_w = (slope_flat_w
        + 0.50 * (1.0 - slope_flat_w) * smoothstep((speed - 2.9) / 1.1))
    .clamp(0.0, 1.0)
        * slope_runnable_w;
    let downhill_w = smoothstep((-slope_pitch_rad - 0.08) / 0.30);

    // 1. `W22-1` `R1` True Athletic Running Stride Envelope:
    //    Keep landing compact under CoM (`flat_lead = 0.210 m`, zero braking over-stride!) while
    //    widening trailing Sprint stance extension (`flat_stance_h = 0.425 m`, `0.26 m` on slopes)
    //    so trailing feet drive cleanly into `>= 18.4°` P90 real rear hip extension with Rocker-3
    //    heel rise and airborne flight glide instead of premature `0.255 m` hamster-wheel toe-off!
    let slope_shrink = 1.0 - (real_slope_deg / 45.0).clamp(0.0, 0.38);
    let downhill_run_w = downhill_w * smoothstep((speed - 2.0) / 1.8);
    let downhill_lead_trim = (1.0 - 0.45 * downhill_w - 0.48 * downhill_run_w).max(0.10);
    let flat_lead = 0.205 + 0.005 * jog_leg_t;
    let slope_lead = 0.205 - 0.015 * jog_leg_t - 0.010 * sprint_leg_t;
    let max_lead_m =
        flat_lead.lerp(slope_lead, 1.0 - slope_flat_w) * slope_shrink * downhill_lead_trim;

    let slope_reach_shrink = (1.0 - (real_slope_deg / 46.0).clamp(0.0, 0.40)).max(0.58);
    let downhill_stance_trim = 1.0 - 0.22 * downhill_w - 0.22 * downhill_run_w;
    let flat_stance_h = 0.31 + 0.032 * jog_leg_t + 0.096 * sprint_leg_t;
    let slope_stance_h = 0.26 - 0.02 * jog_leg_t - 0.02 * sprint_leg_t;
    let max_stance_h_m = flat_stance_h.lerp(slope_stance_h, 1.0 - slope_flat_w)
        * slope_reach_shrink
        * downhill_stance_trim;

    // 2. `W22-1` `R3` Real Rocker-3 Toe-Off Plantarflexion:
    //    Scales from `18.5°` Walk -> `26.5°` Jog -> `34.5°` Sprint (`28°–36°` toe-off push-off!).
    let pushoff_rocker_rad =
        (18.5 + 8.0 * jog_leg_t * run_slope_w + 8.0 * sprint_leg_t * run_slope_w).to_radians();

    // 3. `W22-1` `R2` Ballistic Double-Pendulum Heel Kick-Up & High Swing Clearance:
    //    - Walk: `~8.2 cm` (`52..=72°`)
    //    - Jog: `~18.5 cm` (`0.16–0.21 m`, `~85°–95°` swing knee)
    //    - Sprint: `~28.0 cm` (`0.24–0.31 m`, `~105°–118°` heel kick toward glutes!)
    let stair_lift_boost = if is_stairs { 0.055 } else { 0.0 };
    let slope_lift_boost = (real_slope_deg / 32.0).clamp(0.0, 1.0) * 0.010;
    let swing_lift_m = if turning_in_place {
        0.044
    } else {
        let slope_trim = 1.0 - (real_slope_deg / 40.0).clamp(0.0, 0.35);
        let walk_lift = 0.082 * (speed / 1.35).clamp(0.60, 1.05) * slope_trim;
        let run_lift_boost = (0.105 * jog_leg_t + 0.095 * sprint_leg_t) * run_slope_w;
        let move_lift =
            (walk_lift + run_lift_boost + stair_lift_boost + slope_lift_boost).clamp(0.040, 0.320);
        move_lift * (1.0 - idle_taper) + 0.011 * idle_taper
    };

    // Early-mid swing ballistic heel-fold peak (`v = 0.35` Sprint / `0.36` Jog / `0.38` Walk).
    let swing_peak_v = 0.38 - (0.015 * jog_leg_t + 0.015 * sprint_leg_t) * run_slope_w;

    // Lower swing-height ceiling ratio on Jog/Sprint (`0.585` Sprint, inside `0.56–0.62`!) and
    // unlock ballistic heel-kick knee flexion (`116°` Sprint, `92°` Jog, keeping `82.5°` Walk).
    let max_swing_y_ratio = 0.798 - (0.105 * jog_leg_t + 0.108 * sprint_leg_t) * run_slope_w;
    let max_swing_knee_rad = if is_stairs {
        118.0_f32.to_radians()
    } else {
        (82.5 + (9.5 * jog_leg_t + 24.0 * sprint_leg_t) * run_slope_w).to_radians()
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
