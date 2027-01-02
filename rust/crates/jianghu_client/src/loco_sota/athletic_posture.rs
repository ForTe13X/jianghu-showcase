//! **Wave-20 (`M128`) + Wave-24 (`M132`, Track `W24-2`) Parameterized Full-Body ROM Posture Engine**
//!
//! Isolated biomechanical parameter & wave curves cleanly delegated from `gait_3rocker.rs`
//! (zero heap allocations, 100% deterministic, minimal conflict footprint):
//! 1. **Parameterized `ActorRomClass` & `RomEnvelope`**: unlocks distinct, anatomically grounded
//!    full-body Range-of-Motion envelopes across `Hero`, `Boss`, `Companion`, `Citizen72j`, and
//!    `StreetNpc27j` (*Phantom Blade Zero* vertical pelvis travel, contrapposto idle, aggressive
//!    turn banking, 3-axis clavicles, `118°` sprint cheek-drive elbows, `±30°` wrist whip, and
//!    horizon-locked head stabilization).
//! 2. **Spring-Mass Running Bounce, Deep Martial Coil & Living Organic Idle**: tall spring-mass
//!    oscillation (`+2.4 cm` flight apex / `-2.5 cm` mid-stance), optional deep coil crouch
//!    (`-0.24..-0.34 m`, `40–45°` thoracic pitch with horizon-locked neck counter-pitch), bold
//!    contrapposto Idle (`pelvis_lat 2.2 cm`, `pelvis_roll ±2.4°`, breath clavicle wave, organic
//!    gaze), and crisp `TurnInPlace`/`Pivot180` inside banking (`up to ±22°`).
//! 3. **Forward-Balanced Athletic Arm Pump & Distal Whip**: `[-42°, +58°]` shoulder ROM envelope,
//!    cheek-drive elbow flexion up to `118°`, dynamic 3-axis clavicles (`±22°`), and distal wrist
//!    follow-through (`±30°`) while keeping hands strictly below shoulder height & zero pops.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

use super::gait_3rocker::smoothstep;

/// Parameterized actor ROM class driving distinct anatomical range-of-motion envelopes across
/// protagonists, bosses, companions, 72J regional citizens, and 27J street NPCs (`W24-2`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActorRomClass {
    #[default]
    Hero,
    Boss,
    Companion,
    Citizen72j,
    StreetNpc27j,
}

/// Complete anatomically grounded Range-of-Motion envelope for one [`ActorRomClass`].
/// Zero-alloc `Copy` POD evaluated directly inside `gait_3rocker` & `npc_rom`.
#[derive(Clone, Copy, Debug)]
pub struct RomEnvelope {
    pub class: ActorRomClass,
    // Expressive contrapposto idle amplitudes
    pub idle_pelvis_lat_m: f32,
    pub idle_pelvis_roll_rad: f32,
    pub idle_thorax_roll_rad: f32,
    pub idle_pelvis_pitch_rad: f32,
    pub idle_thorax_pitch_rad: f32,
    pub idle_clavicle_elev_rad: f32,
    pub idle_head_yaw_rad: f32,
    pub idle_head_pitch_rad: f32,
    // Deep vertical pelvis coil & stalking crouch
    pub max_coil_drop_m: f32,
    pub max_coil_thorax_pitch_rad: f32,
    pub stalk_crouch_bias_m: f32,
    // Spine, pelvic list, turn & centripetal banking
    pub walk_pelvis_roll_rad: f32,
    pub run_pelvis_roll_add_rad: f32,
    pub turn_roll_rad: f32,
    pub turn_lat_shift_m: f32,
    pub centripetal_max_rad: f32,
    pub pivot_bank_max_rad: f32,
    pub pelvis_yaw_walk_rad: f32,
    pub pelvis_yaw_run_add_rad: f32,
    pub thorax_yaw_walk_rad: f32,
    pub thorax_yaw_run_add_rad: f32,
    pub head_roll_leak_gain: f32,
    // Shoulder, elbow, clavicle & wrist full-body ROM ceilings
    pub shoulder_fwd_walk_rad: f32,
    pub shoulder_fwd_jog_add_rad: f32,
    pub shoulder_fwd_sprint_add_rad: f32,
    pub shoulder_fwd_uphill_add_rad: f32,
    pub shoulder_fwd_max_rad: f32,
    pub shoulder_back_walk_rad: f32,
    pub shoulder_back_jog_add_rad: f32,
    pub shoulder_back_sprint_add_rad: f32,
    pub shoulder_back_uphill_add_rad: f32,
    pub shoulder_back_max_rad: f32,
    pub sprint_elbow_soft_hi_rad: f32,
    pub sprint_elbow_max_hi_rad: f32,
    pub clavicle_elev_min_rad: f32,
    pub clavicle_elev_max_rad: f32,
    pub clavicle_protract_gain: f32,
    pub wrist_whip_max_rad: f32,
    pub wrist_whip_gain: f32,
    pub arm_abd_sway_min_rad: f32,
    pub arm_abd_sway_max_rad: f32,
}

impl Default for RomEnvelope {
    fn default() -> Self {
        Self::for_class(ActorRomClass::Hero)
    }
}

impl RomEnvelope {
    #[inline]
    #[must_use]
    pub fn hero() -> Self {
        Self::for_class(ActorRomClass::Hero)
    }

    #[inline]
    #[must_use]
    pub fn for_class(class: ActorRomClass) -> Self {
        match class {
            ActorRomClass::Hero => Self {
                class,
                idle_pelvis_lat_m: 0.022,
                idle_pelvis_roll_rad: 2.4_f32.to_radians(),
                idle_thorax_roll_rad: -1.85_f32.to_radians(),
                idle_pelvis_pitch_rad: 0.95_f32.to_radians(),
                idle_thorax_pitch_rad: 2.85_f32.to_radians(),
                idle_clavicle_elev_rad: 3.4_f32.to_radians(),
                idle_head_yaw_rad: 3.4_f32.to_radians(),
                idle_head_pitch_rad: 1.75_f32.to_radians(),
                max_coil_drop_m: 0.32,
                max_coil_thorax_pitch_rad: 44.0_f32.to_radians(),
                stalk_crouch_bias_m: 0.0,
                walk_pelvis_roll_rad: 4.15_f32.to_radians(),
                run_pelvis_roll_add_rad: 2.15_f32.to_radians(),
                turn_roll_rad: 3.6_f32.to_radians(),
                turn_lat_shift_m: 0.024,
                centripetal_max_rad: 22.0_f32.to_radians(),
                pivot_bank_max_rad: 16.0_f32.to_radians(),
                pelvis_yaw_walk_rad: 4.5_f32.to_radians(),
                pelvis_yaw_run_add_rad: 3.3_f32.to_radians(),
                thorax_yaw_walk_rad: 6.9_f32.to_radians(),
                thorax_yaw_run_add_rad: 8.4_f32.to_radians(),
                head_roll_leak_gain: 0.032,
                shoulder_fwd_walk_rad: 19.5_f32.to_radians(),
                shoulder_fwd_jog_add_rad: 11.5_f32.to_radians(),
                shoulder_fwd_sprint_add_rad: 9.0_f32.to_radians(),
                shoulder_fwd_uphill_add_rad: 12.0_f32.to_radians(),
                shoulder_fwd_max_rad: 58.0_f32.to_radians(),
                shoulder_back_walk_rad: 37.5_f32.to_radians(),
                shoulder_back_jog_add_rad: 7.5_f32.to_radians(),
                shoulder_back_sprint_add_rad: 9.0_f32.to_radians(),
                shoulder_back_uphill_add_rad: 4.0_f32.to_radians(),
                shoulder_back_max_rad: 58.0_f32.to_radians(),
                sprint_elbow_soft_hi_rad: 113.5_f32.to_radians(),
                sprint_elbow_max_hi_rad: 118.0_f32.to_radians(),
                clavicle_elev_min_rad: -10.0_f32.to_radians(),
                clavicle_elev_max_rad: 22.0_f32.to_radians(),
                clavicle_protract_gain: 0.42,
                wrist_whip_max_rad: 29.0_f32.to_radians(),
                wrist_whip_gain: 0.92,
                arm_abd_sway_min_rad: -0.020,
                arm_abd_sway_max_rad: 0.16,
            },
            ActorRomClass::Boss => Self {
                class,
                idle_pelvis_lat_m: 0.024,
                idle_pelvis_roll_rad: 2.6_f32.to_radians(),
                idle_thorax_roll_rad: -2.0_f32.to_radians(),
                idle_pelvis_pitch_rad: 1.15_f32.to_radians(),
                idle_thorax_pitch_rad: 3.4_f32.to_radians(),
                idle_clavicle_elev_rad: 4.0_f32.to_radians(),
                idle_head_yaw_rad: 2.6_f32.to_radians(),
                idle_head_pitch_rad: 1.4_f32.to_radians(),
                max_coil_drop_m: 0.36,
                max_coil_thorax_pitch_rad: 48.0_f32.to_radians(),
                stalk_crouch_bias_m: 0.09,
                walk_pelvis_roll_rad: 4.6_f32.to_radians(),
                run_pelvis_roll_add_rad: 2.4_f32.to_radians(),
                turn_roll_rad: 4.2_f32.to_radians(),
                turn_lat_shift_m: 0.028,
                centripetal_max_rad: 22.0_f32.to_radians(),
                pivot_bank_max_rad: 21.0_f32.to_radians(),
                pelvis_yaw_walk_rad: 5.4_f32.to_radians(),
                pelvis_yaw_run_add_rad: 5.2_f32.to_radians(),
                thorax_yaw_walk_rad: 7.8_f32.to_radians(),
                thorax_yaw_run_add_rad: 9.8_f32.to_radians(),
                head_roll_leak_gain: 0.026,
                shoulder_fwd_walk_rad: 21.0_f32.to_radians(),
                shoulder_fwd_jog_add_rad: 12.5_f32.to_radians(),
                shoulder_fwd_sprint_add_rad: 10.5_f32.to_radians(),
                shoulder_fwd_uphill_add_rad: 12.0_f32.to_radians(),
                shoulder_fwd_max_rad: 58.0_f32.to_radians(),
                shoulder_back_walk_rad: 39.0_f32.to_radians(),
                shoulder_back_jog_add_rad: 8.5_f32.to_radians(),
                shoulder_back_sprint_add_rad: 9.5_f32.to_radians(),
                shoulder_back_uphill_add_rad: 4.0_f32.to_radians(),
                shoulder_back_max_rad: 60.0_f32.to_radians(),
                sprint_elbow_soft_hi_rad: 114.0_f32.to_radians(),
                sprint_elbow_max_hi_rad: 118.0_f32.to_radians(),
                clavicle_elev_min_rad: -11.0_f32.to_radians(),
                clavicle_elev_max_rad: 22.0_f32.to_radians(),
                clavicle_protract_gain: 0.46,
                wrist_whip_max_rad: 29.0_f32.to_radians(),
                wrist_whip_gain: 0.96,
                arm_abd_sway_min_rad: -0.020,
                arm_abd_sway_max_rad: 0.18,
            },
            ActorRomClass::Companion => Self {
                class,
                idle_pelvis_lat_m: 0.020,
                idle_pelvis_roll_rad: 2.2_f32.to_radians(),
                idle_thorax_roll_rad: -1.7_f32.to_radians(),
                idle_pelvis_pitch_rad: 0.90_f32.to_radians(),
                idle_thorax_pitch_rad: 2.6_f32.to_radians(),
                idle_clavicle_elev_rad: 3.0_f32.to_radians(),
                idle_head_yaw_rad: 3.6_f32.to_radians(),
                idle_head_pitch_rad: 1.6_f32.to_radians(),
                max_coil_drop_m: 0.28,
                max_coil_thorax_pitch_rad: 40.0_f32.to_radians(),
                stalk_crouch_bias_m: 0.0,
                walk_pelvis_roll_rad: 4.0_f32.to_radians(),
                run_pelvis_roll_add_rad: 2.0_f32.to_radians(),
                turn_roll_rad: 3.2_f32.to_radians(),
                turn_lat_shift_m: 0.022,
                centripetal_max_rad: 20.0_f32.to_radians(),
                pivot_bank_max_rad: 17.0_f32.to_radians(),
                pelvis_yaw_walk_rad: 4.6_f32.to_radians(),
                pelvis_yaw_run_add_rad: 4.0_f32.to_radians(),
                thorax_yaw_walk_rad: 6.6_f32.to_radians(),
                thorax_yaw_run_add_rad: 7.8_f32.to_radians(),
                head_roll_leak_gain: 0.034,
                shoulder_fwd_walk_rad: 19.0_f32.to_radians(),
                shoulder_fwd_jog_add_rad: 11.0_f32.to_radians(),
                shoulder_fwd_sprint_add_rad: 8.5_f32.to_radians(),
                shoulder_fwd_uphill_add_rad: 10.0_f32.to_radians(),
                shoulder_fwd_max_rad: 54.0_f32.to_radians(),
                shoulder_back_walk_rad: 37.0_f32.to_radians(),
                shoulder_back_jog_add_rad: 7.5_f32.to_radians(),
                shoulder_back_sprint_add_rad: 8.5_f32.to_radians(),
                shoulder_back_uphill_add_rad: 3.5_f32.to_radians(),
                shoulder_back_max_rad: 54.0_f32.to_radians(),
                sprint_elbow_soft_hi_rad: 109.0_f32.to_radians(),
                sprint_elbow_max_hi_rad: 115.0_f32.to_radians(),
                clavicle_elev_min_rad: -9.0_f32.to_radians(),
                clavicle_elev_max_rad: 20.0_f32.to_radians(),
                clavicle_protract_gain: 0.40,
                wrist_whip_max_rad: 26.0_f32.to_radians(),
                wrist_whip_gain: 0.86,
                arm_abd_sway_min_rad: -0.020,
                arm_abd_sway_max_rad: 0.14,
            },
            ActorRomClass::Citizen72j => Self {
                class,
                idle_pelvis_lat_m: 0.020,
                idle_pelvis_roll_rad: 2.2_f32.to_radians(),
                idle_thorax_roll_rad: -1.65_f32.to_radians(),
                idle_pelvis_pitch_rad: 0.85_f32.to_radians(),
                idle_thorax_pitch_rad: 2.5_f32.to_radians(),
                idle_clavicle_elev_rad: 2.8_f32.to_radians(),
                idle_head_yaw_rad: 3.8_f32.to_radians(),
                idle_head_pitch_rad: 1.8_f32.to_radians(),
                max_coil_drop_m: 0.22,
                max_coil_thorax_pitch_rad: 34.0_f32.to_radians(),
                stalk_crouch_bias_m: 0.0,
                walk_pelvis_roll_rad: 4.1_f32.to_radians(),
                run_pelvis_roll_add_rad: 1.7_f32.to_radians(),
                turn_roll_rad: 3.0_f32.to_radians(),
                turn_lat_shift_m: 0.020,
                centripetal_max_rad: 16.0_f32.to_radians(),
                pivot_bank_max_rad: 14.0_f32.to_radians(),
                pelvis_yaw_walk_rad: 4.6_f32.to_radians(),
                pelvis_yaw_run_add_rad: 3.4_f32.to_radians(),
                thorax_yaw_walk_rad: 6.6_f32.to_radians(),
                thorax_yaw_run_add_rad: 6.8_f32.to_radians(),
                head_roll_leak_gain: 0.036,
                shoulder_fwd_walk_rad: 18.5_f32.to_radians(),
                shoulder_fwd_jog_add_rad: 9.5_f32.to_radians(),
                shoulder_fwd_sprint_add_rad: 6.5_f32.to_radians(),
                shoulder_fwd_uphill_add_rad: 6.0_f32.to_radians(),
                shoulder_fwd_max_rad: 48.0_f32.to_radians(),
                shoulder_back_walk_rad: 36.5_f32.to_radians(),
                shoulder_back_jog_add_rad: 7.0_f32.to_radians(),
                shoulder_back_sprint_add_rad: 7.5_f32.to_radians(),
                shoulder_back_uphill_add_rad: 3.0_f32.to_radians(),
                shoulder_back_max_rad: 50.0_f32.to_radians(),
                sprint_elbow_soft_hi_rad: 103.5_f32.to_radians(),
                sprint_elbow_max_hi_rad: 108.0_f32.to_radians(),
                clavicle_elev_min_rad: -8.0_f32.to_radians(),
                clavicle_elev_max_rad: 18.0_f32.to_radians(),
                clavicle_protract_gain: 0.36,
                wrist_whip_max_rad: 22.0_f32.to_radians(),
                wrist_whip_gain: 0.78,
                arm_abd_sway_min_rad: -0.020,
                arm_abd_sway_max_rad: 0.11,
            },
            ActorRomClass::StreetNpc27j => Self {
                class,
                idle_pelvis_lat_m: 0.018,
                idle_pelvis_roll_rad: 2.1_f32.to_radians(),
                idle_thorax_roll_rad: -1.6_f32.to_radians(),
                idle_pelvis_pitch_rad: 0.85_f32.to_radians(),
                idle_thorax_pitch_rad: 2.4_f32.to_radians(),
                idle_clavicle_elev_rad: 2.8_f32.to_radians(),
                idle_head_yaw_rad: 4.0_f32.to_radians(),
                idle_head_pitch_rad: 1.8_f32.to_radians(),
                max_coil_drop_m: 0.20,
                max_coil_thorax_pitch_rad: 32.0_f32.to_radians(),
                stalk_crouch_bias_m: 0.0,
                walk_pelvis_roll_rad: 4.0_f32.to_radians(),
                run_pelvis_roll_add_rad: 1.6_f32.to_radians(),
                turn_roll_rad: 2.8_f32.to_radians(),
                turn_lat_shift_m: 0.018,
                centripetal_max_rad: 14.0_f32.to_radians(),
                pivot_bank_max_rad: 14.0_f32.to_radians(),
                pelvis_yaw_walk_rad: 4.5_f32.to_radians(),
                pelvis_yaw_run_add_rad: 3.2_f32.to_radians(),
                thorax_yaw_walk_rad: 6.4_f32.to_radians(),
                thorax_yaw_run_add_rad: 6.4_f32.to_radians(),
                head_roll_leak_gain: 0.038,
                shoulder_fwd_walk_rad: 18.0_f32.to_radians(),
                shoulder_fwd_jog_add_rad: 9.0_f32.to_radians(),
                shoulder_fwd_sprint_add_rad: 6.0_f32.to_radians(),
                shoulder_fwd_uphill_add_rad: 6.0_f32.to_radians(),
                shoulder_fwd_max_rad: 46.0_f32.to_radians(),
                shoulder_back_walk_rad: 36.0_f32.to_radians(),
                shoulder_back_jog_add_rad: 7.0_f32.to_radians(),
                shoulder_back_sprint_add_rad: 7.0_f32.to_radians(),
                shoulder_back_uphill_add_rad: 3.0_f32.to_radians(),
                shoulder_back_max_rad: 48.0_f32.to_radians(),
                sprint_elbow_soft_hi_rad: 102.0_f32.to_radians(),
                sprint_elbow_max_hi_rad: 106.0_f32.to_radians(),
                clavicle_elev_min_rad: -8.0_f32.to_radians(),
                clavicle_elev_max_rad: 16.0_f32.to_radians(),
                clavicle_protract_gain: 0.34,
                wrist_whip_max_rad: 20.0_f32.to_radians(),
                wrist_whip_gain: 0.72,
                arm_abd_sway_min_rad: -0.020,
                arm_abd_sway_max_rad: 0.10,
            },
        }
    }
}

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
    eval_idle_organic_with_env(
        t_s,
        gb,
        turning_in_place,
        real_slope_deg,
        2.5,
        &RomEnvelope::hero(),
    )
}

/// Parameterized Wave-24 contrapposto idle evaluator (`pelvis_lat 2.2 cm`, `pelvis_roll ±2.4°`,
/// breath clavicle wave, organic gaze) scaled cleanly by [`RomEnvelope`].
///
/// `idle_dwell_s` melts lateral hip contrapposto smoothly in after feet finish planting (`1.0..1.85 s`),
/// so abrupt stops and turns settle BOTH knees rock-solid tall (`<= 13°`) first before relaxing
/// into a natural full contrapposto stance!
#[inline]
pub fn eval_idle_organic_with_env(
    t_s: f32,
    gb: f32,
    turning_in_place: bool,
    real_slope_deg: f32,
    idle_dwell_s: f32,
    env: &RomEnvelope,
) -> IdleOrganicSample {
    let idle_w = if turning_in_place {
        0.0
    } else {
        (1.0 - smoothstep(gb / 0.35)).clamp(0.0, 1.0)
    };
    let flat_w = 1.0 - smoothstep((real_slope_deg - 6.0) / 10.0);
    // Smoothly melt full contrapposto hip shift/tilt in after stopping (`0.38` immediate poise ->
    // `1.00` full `2.2 cm / ±2.4°` contrapposto over `1.05..1.85 s` of settled Idle!).
    let contrapposto_w = 0.35 + 0.65 * smoothstep((idle_dwell_s - 1.05) / 0.80);
    // Calm ~4.5 s thoracic breath (gentle inhale peak, soft exhale settle) + ~6.7 s weight shift.
    let breath = (t_s * TAU * 0.22).sin() + 0.20 * (t_s * TAU * 0.44 - 0.55).sin();
    let sway = (t_s * TAU * 0.15 + 0.35).sin();
    let micro = (t_s * TAU * 0.33 + 1.10).sin();

    // Fade lateral contrapposto roll/shift smoothly on steep slopes so sloped Idle settles both
    // knees evenly tall (`<= 12°` on 20.5° bridge) while flat Idle shows rich `2.2 cm` contrapposto!
    let pelvis_lat_m = (-0.004 + env.idle_pelvis_lat_m * contrapposto_w * sway) * idle_w * flat_w;
    let pelvis_roll_rad = (env.idle_pelvis_roll_rad * contrapposto_w * sway) * idle_w * flat_w;
    let thorax_roll_rad = (env.idle_thorax_roll_rad * contrapposto_w * sway) * idle_w * flat_w;
    let pelvis_pitch_rad = env.idle_pelvis_pitch_rad * breath * idle_w
        + 0.30_f32.to_radians() * breath * (1.0 - idle_w);
    let thorax_pitch_rad = env.idle_thorax_pitch_rad * breath * idle_w
        + 0.55_f32.to_radians() * breath * (1.0 - idle_w);
    // Strictly positive-centered micro-lift at Idle so settled knees stay tall (`<= 12.5°`).
    let hips_lift_m =
        (0.0022 + 0.0036 * (0.5 + 0.5 * breath)) * idle_w + 0.0020 * breath * (1.0 - idle_w);
    let clavicle_elev_rad =
        (env.idle_clavicle_elev_rad * breath + 0.65_f32.to_radians() * sway * flat_w) * idle_w
            + 0.014 * breath * (1.0 - idle_w);
    let head_pitch_rad = (env.idle_head_pitch_rad * breath + 0.45_f32.to_radians() * micro)
        * idle_w
        + 0.014 * breath * (1.0 - idle_w);
    let head_yaw_rad = (env.idle_head_yaw_rad * (0.78 * sway + 0.22 * micro)) * idle_w;

    // Gentle expressive shoulder poise (`<= 0.036 rad`, safely under `0.05 rad` idle settle ceiling).
    let l_sh_sway = (0.022 * breath + 0.012 * sway) * idle_w;
    let r_sh_sway = (0.024 * breath - 0.012 * sway) * idle_w;

    // Shared breath core + subtle contrapposto asymmetry centered around `+15°` (`~23°` total
    // idle elbow flex, comfortably below `d_soft = 0.975 * l_sum`) -> `std ≈ 1.8–2.6°` unarmed
    // and `>= 0.55°` armed (`P2-9`)!
    let l_el_relax =
        (14.0_f32.to_radians() + 4.4_f32.to_radians() * breath + 1.3_f32.to_radians() * micro)
            * idle_w;
    let r_el_relax = (15.4_f32.to_radians()
        + 5.0_f32.to_radians() * breath
        + 1.7_f32.to_radians() * sway
        + 1.1_f32.to_radians() * micro)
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
    eval_athletic_spine_with_env(
        phi,
        speed,
        gb,
        speed_amp,
        run_ratio,
        turning_in_place,
        is_starting,
        is_pivoting,
        pivot_w,
        carry_load,
        smoothed_slope_pitch_rad,
        smoothed_accel_fwd,
        smoothed_centripetal_rad,
        smoothed_vor_yaw_rad,
        idle,
        0.0,
        &RomEnvelope::hero(),
    )
}

/// Parameterized Wave-24 spine solver supporting full [`RomEnvelope`] amplitudes, deep martial
/// `crouch_coil_01` thoracic flexion (up to `44–48°`), aggressive inside-banked `Pivot180` /
/// cornering roll (`up to ±22°`), rich `TurnInPlace` weight transfer, and horizon-locked neck
/// pitch compensation!
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn eval_athletic_spine_with_env(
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
    crouch_coil_01: f32,
    env: &RomEnvelope,
) -> AthleticSpineSample {
    let coil = crouch_coil_01.clamp(0.0, 1.0);
    // 1. Dynamic running pelvic list scaled by `RomEnvelope` (kept cleanly inside clinical
    //    `3.0..=7.5°` Trendelenburg range on flat Walk/Sprint while delivering bold athletic drive!),
    //    plus expressive `TurnInPlace` weight shift & inside-banked `Pivot180` lean (`up to ±21°`)!
    let trendelenburg_rad = ((phi - 0.04) * TAU).sin()
        * (env.walk_pelvis_roll_rad + env.run_pelvis_roll_add_rad * run_ratio)
        * gb;
    let turn_weight_wave = if turning_in_place {
        (phi * TAU).sin() * gb
    } else {
        0.0
    };
    let turn_lat_shift_m = env.turn_lat_shift_m * turn_weight_wave;
    let turn_roll_rad = env.turn_roll_rad * turn_weight_wave;
    let pivot_bank_sign = if is_pivoting && smoothed_vor_yaw_rad.abs() > 0.04 {
        smoothed_vor_yaw_rad.signum()
    } else {
        0.0
    };
    let pivot_bank_rad = -pivot_bank_sign * env.pivot_bank_max_rad * pivot_w;
    // Blend centripetal lean into pivot bank so Pivot180 reaches crisp ~20–22° total inside bank
    // instead of double-stacking centripetal + pivot_bank to ~38°!
    let eff_centripetal = smoothed_centripetal_rad * (1.0 - 0.65 * pivot_w);
    let pelvis_roll = trendelenburg_rad
        + eff_centripetal * 0.54
        + pivot_bank_rad * 0.56
        + idle.pelvis_roll_rad
        + turn_roll_rad;

    // 2. Proximal-to-distal spinal wave (`Hips -> Spine -> Chest`):
    //    Expanded athletic counter-twist while preserving strong anti-correlation (`<= -0.80`)!
    let turn_pelvis_lag = if turning_in_place {
        -smoothed_vor_yaw_rad * 0.18
    } else {
        0.0
    };
    let pelvis_yaw = -(phi * TAU).cos()
        * (env.pelvis_yaw_walk_rad + env.pelvis_yaw_run_add_rad * run_ratio)
        * speed_amp.min(1.14)
        + turn_pelvis_lag;

    let thorax_vor_gain = if turning_in_place {
        0.48
    } else if is_pivoting {
        0.42
    } else {
        0.14
    };
    let thorax_phase_lag = 0.048 + 0.034 * run_ratio;
    let thorax_yaw = ((phi - thorax_phase_lag) * TAU).cos()
        * (env.thorax_yaw_walk_rad + env.thorax_yaw_run_add_rad * run_ratio)
        * speed_amp.min(1.16)
        + smoothed_vor_yaw_rad * thorax_vor_gain;

    // 3. Athletic forward trunk lean ladder + deep Phantom Blade Zero martial coil (`crouch_coil_01`):
    let slope_lean_rad = if smoothed_slope_pitch_rad >= 0.0 {
        smoothed_slope_pitch_rad * 0.24
    } else {
        smoothed_slope_pitch_rad * 0.14
    };
    let accel_lean_rad =
        (smoothed_accel_fwd * 0.013).clamp(-6.5_f32.to_radians(), 7.5_f32.to_radians());
    let stroll_t = (speed / 1.55).clamp(0.0, 1.0);
    let walk_t = ((speed - 1.55) / 0.95).clamp(0.0, 1.0);
    let jog_t = smoothstep((speed - 2.40) / 1.65);
    let sprint_t = smoothstep((speed - 4.05) / 1.75);
    let speed_lean_rad = if turning_in_place {
        0.0
    } else {
        (1.0_f32.to_radians() * stroll_t
            + 2.0_f32.to_radians() * walk_t
            + 9.5_f32.to_radians() * jog_t
            + 6.5_f32.to_radians() * sprint_t)
            * gb
            * (1.0 - pivot_w)
    };
    let load_lean_rad = 3.5_f32.to_radians() * carry_load.clamp(0.0, 1.0);
    let pivot_lean_back_rad = -8.2_f32.to_radians() * pivot_w;
    let start_lean_fwd_rad = if is_starting {
        4.6_f32.to_radians() * gb
    } else {
        0.0
    };
    let coil_thorax_rad = env.max_coil_thorax_pitch_rad * coil;
    let coil_pelvis_rad = coil_thorax_rad * 0.42;

    let pelvis_pitch = (speed_lean_rad * 0.46
        + slope_lean_rad * 0.42
        + accel_lean_rad * 0.44
        + load_lean_rad * 0.42
        + pivot_lean_back_rad * 0.48
        + start_lean_fwd_rad * 0.46
        + idle.pelvis_pitch_rad
        + coil_pelvis_rad)
        .clamp(-10.5_f32.to_radians(), 24.0_f32.to_radians());

    let thorax_pitch = (speed_lean_rad * 0.98
        + slope_lean_rad * 0.78
        + accel_lean_rad * 0.76
        + load_lean_rad
        + pivot_lean_back_rad
        + start_lean_fwd_rad
        + idle.thorax_pitch_rad
        + coil_thorax_rad)
        .clamp(
            -12.0_f32.to_radians(),
            env.max_coil_thorax_pitch_rad.max(24.0_f32.to_radians()),
        );

    let thorax_roll = -trendelenburg_rad * 0.72
        + eff_centripetal * 0.92
        + pivot_bank_rad * 0.92
        + idle.thorax_roll_rad
        - turn_roll_rad * 0.62;

    // 4. Proximal-to-distal lumbar->thoracic spine wave:
    let lumbar_phase_lag = 0.025 + 0.022 * run_ratio;
    let spine_wave_yaw = ((phi - lumbar_phase_lag) * TAU).cos()
        * (2.4_f32.to_radians() + 3.6_f32.to_radians() * run_ratio)
        * speed_amp.min(1.14);
    let spine_yaw = pelvis_yaw * 0.20 + thorax_yaw * 0.44 + spine_wave_yaw * 0.40;
    let spine_bounce_pitch =
        (2.0 * TAU * (phi - 0.24)).sin() * 1.9_f32.to_radians() * run_ratio * gb * (1.0 - pivot_w);
    let spine_pitch = pelvis_pitch * 0.48 + thorax_pitch * 0.52 + spine_bounce_pitch;
    let spine_roll = pelvis_roll * 0.36 + thorax_roll * 0.46;

    // Horizon-locked neck counter-pitch: decouples deep 44-48° martial coil & sprint forward lean
    // from neck/head aim so the character locks eyes level on the horizon/opponent!
    let comp_gain = (0.28 + 0.30 * run_ratio + 0.42 * coil).clamp(0.24, 0.86);
    let neck_pitch_comp =
        (-thorax_pitch * comp_gain).clamp(-34.0_f32.to_radians(), 10.0_f32.to_radians());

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

/// Applies Wave-25 (`W25-6`) weapon-mass spinal counterbalance (pelvis/thorax forward pitch,
/// contralateral thoracic roll, martial quarter-turn yaw, and compensating neck stabilization)
/// cleanly onto an evaluated [`AthleticSpineSample`] while respecting [`RomEnvelope`] bounds.
#[inline]
pub fn apply_weapon_spine_counterbalance(
    spine: &mut AthleticSpineSample,
    pelvis_pitch_add: f32,
    thorax_pitch_add: f32,
    thorax_roll_add: f32,
    thorax_yaw_add: f32,
    env: &RomEnvelope,
) {
    if pelvis_pitch_add.abs() <= 1e-6
        && thorax_pitch_add.abs() <= 1e-6
        && thorax_roll_add.abs() <= 1e-6
        && thorax_yaw_add.abs() <= 1e-6
    {
        return;
    }
    let pitch_hi = env.max_coil_thorax_pitch_rad.max(24.0_f32.to_radians());
    spine.pelvis_pitch = (spine.pelvis_pitch + pelvis_pitch_add)
        .clamp(-10.5_f32.to_radians(), 24.0_f32.to_radians());
    spine.thorax_pitch =
        (spine.thorax_pitch + thorax_pitch_add).clamp(-12.0_f32.to_radians(), pitch_hi);
    spine.thorax_roll =
        (spine.thorax_roll + thorax_roll_add).clamp(-24.0_f32.to_radians(), 24.0_f32.to_radians());
    spine.thorax_yaw =
        (spine.thorax_yaw + thorax_yaw_add).clamp(-28.0_f32.to_radians(), 28.0_f32.to_radians());
    spine.spine_pitch = (spine.spine_pitch + (pelvis_pitch_add * 0.45 + thorax_pitch_add * 0.55))
        .clamp(-12.0_f32.to_radians(), pitch_hi);
    spine.spine_roll = (spine.spine_roll + thorax_roll_add * 0.48)
        .clamp(-18.0_f32.to_radians(), 18.0_f32.to_radians());
    spine.spine_yaw = (spine.spine_yaw + thorax_yaw_add * 0.44)
        .clamp(-22.0_f32.to_radians(), 22.0_f32.to_radians());
    // Decouple extra weapon forward lean from horizon-locked neck gaze!
    spine.neck_pitch_comp = (spine.neck_pitch_comp - thorax_pitch_add * 0.62)
        .clamp(-36.0_f32.to_radians(), 12.0_f32.to_radians());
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
    eval_athletic_arm_params_with_env(
        walk_w,
        jog_blend,
        sprint_blend,
        uphill_drive,
        arm_mod,
        active_arm_w,
        pivot_w,
        &RomEnvelope::hero(),
    )
}

#[allow(clippy::too_many_arguments)]
#[inline]
pub fn eval_athletic_arm_params_with_env(
    walk_w: f32,
    jog_blend: f32,
    sprint_blend: f32,
    uphill_drive: f32,
    arm_mod: f32,
    active_arm_w: f32,
    pivot_w: f32,
    env: &RomEnvelope,
) -> AthleticArmParams {
    // Wave-24 full athletic shoulder ROM envelope (`[-42°, +58°]` forward-balanced drive):
    let fwd_max_rad = ((env.shoulder_fwd_walk_rad * walk_w
        + env.shoulder_fwd_jog_add_rad * jog_blend
        + env.shoulder_fwd_sprint_add_rad * sprint_blend
        + env.shoulder_fwd_uphill_add_rad * uphill_drive)
        * arm_mod)
        .min(env.shoulder_fwd_max_rad);
    let back_max_rad = ((env.shoulder_back_walk_rad * walk_w
        + env.shoulder_back_jog_add_rad * jog_blend
        + env.shoulder_back_sprint_add_rad * sprint_blend
        + env.shoulder_back_uphill_add_rad * uphill_drive)
        * arm_mod)
        .min(env.shoulder_back_max_rad);

    // Retain passive distal elbow lag (`38%`) & clean running forearm coupling (`6%`, paired with
    // live `±30°` distal wrist follow-through in `solve_loco_arm_ik`).
    let active_elbow_lag_blend = 0.62 * active_arm_w;
    let active_wrist_lag_blend = 0.94 * active_arm_w;
    let el_wn = (35.0 - 11.0 * active_arm_w) * (1.0 - pivot_w) + 12.0 * pivot_w;

    AthleticArmParams {
        fwd_max_rad,
        back_max_rad,
        active_elbow_lag_blend,
        active_wrist_lag_blend,
        el_wn,
    }
}

/// Dynamic athletic pendulum elbow-flexion curve (`W22-1` `R4` + `W24-2` full cheek-drive up to `118°`).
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
    eval_athletic_elbow_bend_with_env(
        phase_sig,
        walk_gb,
        jog_blend,
        sprint_blend,
        run_ratio,
        uphill_drive,
        pivot_w,
        idle_elbow_rad,
        &RomEnvelope::hero(),
    )
}

#[allow(clippy::too_many_arguments)]
#[inline]
pub fn eval_athletic_elbow_bend_with_env(
    phase_sig: f32,
    walk_gb: f32,
    jog_blend: f32,
    sprint_blend: f32,
    run_ratio: f32,
    uphill_drive: f32,
    pivot_w: f32,
    idle_elbow_rad: f32,
    env: &RomEnvelope,
) -> f32 {
    // Symmetric zero-DC-bias `phase_sig in [-1, 1]` with C2 flat-slope `u^2` crossover so
    // Sprint `max(L, R)` swings boldly `~64° <-> ~116°` (`mean ≈ 90–96°`, `max <= 118°`,
    // `exc >= 36°`, `std >= 10°`) with ZERO V-cusp elbow-jerk spike (`ejerk <= 2.2M`)!
    let fwd_drive = phase_sig.clamp(-1.0, 1.0);
    let base = 8.0_f32.to_radians()
        + idle_elbow_rad
        + 4.0_f32.to_radians() * walk_gb
        + 30.0_f32.to_radians() * jog_blend
        + 26.5_f32.to_radians() * sprint_blend
        + 6.0_f32.to_radians() * uphill_drive;
    let pos_gain = 12.5_f32.to_radians() * walk_gb
        + 28.0_f32.to_radians() * jog_blend
        + 42.5_f32.to_radians() * sprint_blend;
    let neg_gain = 8.5_f32.to_radians() * walk_gb
        + 8.5_f32.to_radians() * jog_blend
        + 12.0_f32.to_radians() * sprint_blend;
    let pos_curve = fwd_drive.max(0.0);
    let neg_curve = (-fwd_drive).max(0.0);
    let pos_shaped = pos_curve.lerp(pos_curve * pos_curve, run_ratio);
    let neg_shaped = neg_curve.lerp(neg_curve * neg_curve, run_ratio);
    let mod_ang = pos_gain * pos_shaped - neg_gain * neg_shaped;
    let raw = (base + mod_ang).max(4.5_f32.to_radians());
    let soft_hi =
        (env.sprint_elbow_soft_hi_rad - 2.0_f32.to_radians() * pivot_w).max(60.0_f32.to_radians());
    let max_hi = (env.sprint_elbow_max_hi_rad - 2.5_f32.to_radians() * pivot_w)
        .max(soft_hi + 2.0_f32.to_radians());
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
    let flat_stance_h = 0.31 + 0.032 * jog_leg_t + 0.116 * sprint_leg_t;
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
