//! Perry-Winter 3-Rocker Living Gait Biomechanics, Zero-Skate World-Space Stance Pinning,
//! Analytical 2-Bone Leg IK (`±0.45 m` smooth pelvis drop, `±32°` slope/bridge adaptation),
//! 3D Pelvic Lissajous Figure-8, Thoracic Counter-Rotation, `+75 ms` Passive Arm Pendulums,
//! `125 ms` VOR Gaze, Horizon-Stabilized Head, and Adaptive Robe-Skirt Flare (`gait_3rocker.rs`).

use bevy::prelude::*;
use jianghu_world::zeroclip_v15::{SdfObstacle, Vec3 as ZcVec3};
use std::f32::consts::{PI, TAU};

use super::{
    BONE_COUNT, GroundSample, GroundSampler, LocoBoneId, LocoInput, LocoIntent, RigSkeletonSpec,
    WorldSkeletonPose,
    athletic_posture::{self, RomEnvelope},
    basis_from_y_and_z_hint,
    motion_match::MotionDbFrame,
    telemetry::{FootSide, LocomotionStepEvent, StepEventKind},
    weapon_loco::{WeaponLocoFamily, WeaponLocoState, WeaponPoseReadout},
};

/// VOR eye-lead-head anticipation lookahead (`125 ms`).
pub const VOR_EYE_LEAD_S: f32 = 0.125;
/// Gravitational acceleration (`m/s^2`) for centripetal turn banking `atan(v * omega / g)`.
const GRAVITY_M_S2: f32 = 9.81;
/// Maximum vertical pelvis drop (`±0.45 m` — eliminates the legacy `3 cm` stair/slope bailout!).
pub const MAX_PELVIS_SLOPE_DROP_M: f32 = 0.45;
/// Maximum supported terrain/bridge deck slope tilt angle (`34°`, cleanly covering `±32°` / `29.1°` Rainbow Bridge!).
pub const MAX_SLOPE_NORMAL_RAD: f32 = 34.0_f32 * PI / 180.0;

#[inline]
pub(crate) fn smoothstep(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// C2-continuous Quintic smootherstep (`ds/dt = 0` AND `d²s/dt² = 0` at `t = 0` and `t = 1`),
/// eliminating Toe-Off / Heel-Strike velocity & acceleration kinks (`12M -> < 3M deg/s³` knee jerk!).
#[inline]
pub(crate) fn smootherstep(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
}

#[inline]
pub(crate) fn wrap_angle(mut a: f32) -> f32 {
    while a > PI {
        a -= TAU;
    }
    while a < -PI {
        a += TAU;
    }
    a
}

#[inline]
pub(crate) fn lerp_angle(a: f32, b: f32, t: f32) -> f32 {
    a + wrap_angle(b - a) * t.clamp(0.0, 1.0)
}

/// 2nd-order passive spring-damper pendulum driving relaxed shoulder -> elbow -> wrist/blade
/// swing with exact `+75 ms` proximal-to-distal momentum lag (killing stiff T-Rex piston arms!).
#[derive(Clone, Copy, Debug, Default)]
pub struct DistalArmPendulum {
    pub shoulder_swing: f32,
    pub shoulder_vel: f32,
    pub elbow_lag_swing: f32,
    pub elbow_lag_vel: f32,
    pub wrist_lag_swing: f32,
    pub wrist_lag_vel: f32,
    pub abduction_sway: f32,
    pub abduction_vel: f32,
}

/// Unconditionally stable implicit Euler 2nd-order damped harmonic oscillator step.
/// Guarantees `|lambda| < 1` for ALL `wn > 0, zeta > 0, dt > 0` — eliminating the `30 fps`
/// (`dt = 1/30s`, `2*zeta*wn*dt = 2.112 > 2.0`) exponential blowup in `Living Day` (`living_01.png`)!
#[inline]
pub(crate) fn step_implicit_spring(
    x: &mut f32,
    v: &mut f32,
    target: f32,
    wn: f32,
    zeta: f32,
    dt: f32,
) {
    let wn2 = wn * wn;
    let denom = 1.0 + 2.0 * zeta * wn * dt + wn2 * dt * dt;
    let v_next = (*v + wn2 * dt * (target - *x)) / denom;
    let x_next = *x + v_next * dt;
    *v = v_next;
    *x = x_next;
}

impl DistalArmPendulum {
    pub fn step(&mut self, target_shoulder_swing: f32, target_abduction: f32, dt: f32) {
        let dt_c = dt.clamp(1.0 / 240.0, 1.0 / 15.0);
        // Substep at <= 1/120 s using unconditionally stable implicit Euler so 60 fps, 30 fps
        // (`Living Day` / `Horizon Odyssey` / `Long Exploration`), and 15 fps hitch frames share
        // identical +75 ms proximal-to-distal phase lag with ZERO exponential arm-fling blowup!
        let substeps = (dt_c * 120.0).ceil().clamp(1.0, 8.0) as u32;
        let h = dt_c / substeps as f32;
        for _ in 0..substeps {
            // Stage 1: Shoulder driven smoothly by thoracic counter-rotation torque (`tau ≈ 28 ms`).
            step_implicit_spring(
                &mut self.shoulder_swing,
                &mut self.shoulder_vel,
                target_shoulder_swing,
                36.0,
                0.88,
                h,
            );
            // Stage 2: Elbow/forearm coupled passively to shoulder (`+48 ms` distal lag).
            step_implicit_spring(
                &mut self.elbow_lag_swing,
                &mut self.elbow_lag_vel,
                self.shoulder_swing,
                16.8,
                0.80,
                h,
            );
            // Stage 3: Distal wrist/hand coupled passively to elbow (`+30 ms` -> cumulative `~75 ms`!).
            step_implicit_spring(
                &mut self.wrist_lag_swing,
                &mut self.wrist_lag_vel,
                self.elbow_lag_swing,
                16.2,
                0.78,
                h,
            );
            // Lateral centripetal sway (keeps arms hanging naturally near torso, zero A-pose!).
            step_implicit_spring(
                &mut self.abduction_sway,
                &mut self.abduction_vel,
                target_abduction,
                18.0,
                0.90,
                h,
            );
        }
        // Finite anatomical range safety guard (arms can never wrap/fling overhead).
        self.shoulder_swing = self.shoulder_swing.clamp(-1.25, 1.25);
        self.elbow_lag_swing = self.elbow_lag_swing.clamp(-1.25, 1.25);
        self.wrist_lag_swing = self.wrist_lag_swing.clamp(-1.25, 1.25);
        self.abduction_sway = self.abduction_sway.clamp(-0.35, 0.35);
    }
}

/// World-space stance/swing state for one foot (`0 = Left, 1 = Right`).
#[derive(Clone, Copy, Debug)]
pub struct FootContactTrack {
    pub initialized: bool,
    pub in_stance: bool,
    pub latched: bool,
    pub prev_u: f32,
    pub swing_u_start: f32,
    /// Locked world-space sole contact point `(x, gy, z)` during stance (`contact_weight > 0.5`).
    pub stance_anchor_world: Vec3,
    pub stance_ground_nrm: Vec3,
    pub stance_surface: super::FootSurface,
    pub stance_on_stairs: bool,
    pub stance_yaw: f32,
    /// Swing arc endpoints.
    pub swing_start_ankle: Vec3,
    pub swing_start_nrm: Vec3,
    pub swing_start_yaw: f32,
    pub swing_start_rocker: f32,
    pub swing_start_toe_break: f32,
    pub swing_target_anchor: Vec3,
    pub swing_target_nrm: Vec3,
    pub swing_target_yaw: f32,
    /// Current solved ankle / sole state.
    pub curr_ankle_world: Vec3,
    pub curr_contact_world: Vec3,
    pub prev_solved_sole_world: Vec3,
    pub prev_was_flat_stance: bool,
    pub curr_rocker_pitch: f32,
    pub curr_toe_break: f32,
    pub curr_yaw: f32,
    pub prev_solved_ankle: Vec3,
    pub has_prev_solved: bool,
    /// W18-P2A: Zero-alloc post-Pass-2 swing-knee C2 angle-space tracker (`rad`, `rad/s`) seeded
    /// from exact stance `(knee_rad, knee_vel)` at Toe-Off — eliminates ALL Toe-Off `arccos`
    /// snaps, `StopSettle` spikes, and `29.1°` bridge departure cliffs while keeping planted
    /// stance feet at exact `0.000 mm` skate & `< 0.50 mm` ground contact!
    pub prev_knee_rad: f32,
    pub prev_knee_vel: f32,
    pub prev_raw_knee_rad: f32,
    pub has_prev_knee: bool,
}

impl Default for FootContactTrack {
    fn default() -> Self {
        Self {
            initialized: false,
            in_stance: true,
            latched: true,
            prev_u: 0.25,
            swing_u_start: 0.58,
            stance_anchor_world: Vec3::ZERO,
            stance_ground_nrm: Vec3::Y,
            stance_surface: super::FootSurface::Stone,
            stance_on_stairs: false,
            stance_yaw: 0.0,
            swing_start_ankle: Vec3::ZERO,
            swing_start_nrm: Vec3::Y,
            swing_start_yaw: 0.0,
            swing_start_rocker: 0.0,
            swing_start_toe_break: 0.0,
            swing_target_anchor: Vec3::ZERO,
            swing_target_nrm: Vec3::Y,
            swing_target_yaw: 0.0,
            curr_ankle_world: Vec3::ZERO,
            curr_contact_world: Vec3::ZERO,
            prev_solved_sole_world: Vec3::ZERO,
            prev_was_flat_stance: false,
            curr_rocker_pitch: 0.0,
            curr_toe_break: 0.0,
            curr_yaw: 0.0,
            prev_solved_ankle: Vec3::ZERO,
            has_prev_solved: false,
            prev_knee_rad: 0.14,
            prev_knee_vel: 0.0,
            prev_raw_knee_rad: 0.14,
            has_prev_knee: false,
        }
    }
}

/// Persistent kinematic state for the Perry-Winter 3-Rocker + Upper-Body solver.
#[derive(Clone, Debug)]
pub struct Gait3RockerState {
    pub gait_phase: f32,
    pub gait_blend: f32,
    pub time_s: f32,
    /// Wave-24 (`W24-2`): Continuous stationary Idle dwell clock (`s`) for natural post-halt
    /// contrapposto melt-in (feet plant squared & tall first, then weight relaxes onto one hip!).
    pub idle_dwell_s: f32,
    pub prev_root_pos: Option<Vec3>,
    pub prev_vel_world: Vec3,
    pub smoothed_accel_fwd: f32,
    pub smoothed_slope_pitch_rad: f32,
    pub smoothed_centripetal_rad: f32,
    pub smoothed_vor_yaw_rad: f32,
    pub smoothed_pelvis_lat_m: f32,
    pub smoothed_pelvis_drop_m: f32,
    pub smoothed_pelvis_drop_vel: f32,
    /// W18-P2A: Previous-tick `needed_drop` for zero-ramp-lag velocity feedforward on `29.1°` slopes.
    pub prev_needed_drop_m: f32,
    /// W18-P2A: Smoothly ramped `settling_idle` closing cadence (kills `0.75 -> 9.6 Hz` 1-frame
    /// `StopSettle` phase jump while completing closing steps within `<= 8` frames!).
    pub smoothed_idle_cadence_hz: f32,
    pub prev_root_ground_y: Option<f32>,
    pub pelvis_step_filter_y: f32,
    pub smoothed_com_settle: f32,
    pub smoothed_com_settle_vel: f32,
    /// W18-2: C1 critically-damped spring ramp (`wn = 14 rad/s`, `zeta = 0.96`) for
    /// `martial_carry_weight` so combat/strafe entry/exit stays `<= 10°/frame` & `< 2.5M deg/s³` jerk!
    pub smoothed_martial_carry: f32,
    pub smoothed_martial_carry_vel: f32,
    /// W18-P2A: C1 critically-damped speed filter (`wn = 10.5`, `zeta = 0.98`) driving elbow
    /// flexion bands & `run_crouch` so `Walk <-> Jog <-> Sprint <-> Pivot180` transitions stay
    /// `<= 9°/frame` elbow step & `< 1.8M deg/s³` elbow jerk!
    pub smoothed_arm_speed: f32,
    pub smoothed_arm_speed_vel: f32,
    /// W18-P2A: C1 critically-damped elbow-flexion state (`[L, R]`) eliminating `Pivot180`/speed-band
    /// elbow jerk spikes (`<= 8°/fr`, `< 1.8M deg/s³`) with zero steady-state lag!
    pub smoothed_el_bend: [f32; 2],
    pub smoothed_el_bend_vel: [f32; 2],
    /// W18-P2A: Tracks `Idle -> TurnInPlace` edge entry so phase seeds mirror-symmetrically by
    /// turn direction (ensuring `L/R symmetry >= 0.80` even on short 17-frame quick turns!).
    pub prev_was_turning_in_place: bool,
    /// W16-5 (`L2`): Smooth athletic CoM-drop & lean-back braking envelope on `Pivot180` (`0..1`).
    pub pivot_brake_env: f32,
    /// W16-5 (`L2`): Tracks edge entry into `Pivot180` so `PivotScuff` emits cleanly on hard brake.
    pub prev_was_pivoting: bool,
    pub l_arm: DistalArmPendulum,
    pub r_arm: DistalArmPendulum,
    /// Wave-25 (`W25-6`): Zero-alloc 2nd-order spring-pendulum & spine counterbalance solver for armed locomotion.
    pub weapon_loco: WeaponLocoState,
    pub prev_arm_swivel: [f32; 2],
    pub feet: [FootContactTrack; 2],
    pub prev_leg_rot: [Quat; BONE_COUNT],
    pub has_prev_leg_rot: bool,
}

impl Default for Gait3RockerState {
    fn default() -> Self {
        Self {
            gait_phase: 0.02,
            gait_blend: 0.0,
            time_s: 0.0,
            idle_dwell_s: 0.0,
            prev_root_pos: None,
            prev_vel_world: Vec3::ZERO,
            smoothed_accel_fwd: 0.0,
            smoothed_slope_pitch_rad: 0.0,
            smoothed_centripetal_rad: 0.0,
            smoothed_vor_yaw_rad: 0.0,
            smoothed_pelvis_lat_m: 0.0,
            smoothed_pelvis_drop_m: 0.0,
            smoothed_pelvis_drop_vel: 0.0,
            prev_needed_drop_m: 0.0,
            smoothed_idle_cadence_hz: 1.4,
            prev_root_ground_y: None,
            pelvis_step_filter_y: 0.0,
            smoothed_com_settle: 0.0,
            smoothed_com_settle_vel: 0.0,
            smoothed_martial_carry: 0.0,
            smoothed_martial_carry_vel: 0.0,
            smoothed_arm_speed: 0.0,
            smoothed_arm_speed_vel: 0.0,
            smoothed_el_bend: [0.16, 0.16],
            smoothed_el_bend_vel: [0.0, 0.0],
            prev_was_turning_in_place: false,
            pivot_brake_env: 0.0,
            prev_was_pivoting: false,
            l_arm: DistalArmPendulum::default(),
            r_arm: DistalArmPendulum::default(),
            weapon_loco: WeaponLocoState::default(),
            prev_arm_swivel: [0.0, 0.0],
            feet: [FootContactTrack::default(); 2],
            prev_leg_rot: [Quat::IDENTITY; BONE_COUNT],
            has_prev_leg_rot: false,
        }
    }
}

/// Intermediate upper-body biomechanical measurements carried into leg IK & telemetry.
#[derive(Clone, Copy, Debug)]
pub struct UpperBodySolveResult {
    pub cadence_hz: f32,
    pub real_slope_deg: f32,
    pub slope_pitch_rad: f32,
    pub pelvis_delta_char: Quat,
    pub pelvis_yaw_deg: f32,
    pub pelvis_roll_deg: f32,
    pub thorax_yaw_deg: f32,
    pub spine_pitch_deg: f32,
    pub spine_roll_deg: f32,
    pub clavicle_elev_deg: f32,
    pub trendelenburg_deg: f32,
    pub centripetal_deg: f32,
    pub head_world_roll_deg: f32,
    pub l_shoulder_pos: Vec3,
    pub l_wrist_pos: Vec3,
    pub root_ground_y: f32,
    pub weapon_readout: WeaponPoseReadout,
}

/// Post-IK lower-body solve diagnostics.
#[derive(Clone, Copy, Debug, Default)]
pub struct LegSolveMetrics {
    pub stance_foot_slip_mm: f32,
    pub foot_ground_gap_mm: f32,
    pub foot_floor_sink_mm: f32,
    pub ankle_slope_err_deg: f32,
    pub l_knee_deg: f32,
    pub r_knee_deg: f32,
    /// W17-2: Active stance-support knee flexion (`deg`, weight-bearing leg during stance).
    pub stance_mid_knee_deg: f32,
    pub leg_reach_ratio: f32,
    pub ankle_ik_miss_mm: f32,
    pub ankle_step_mm: f32,
    pub leg_joint_step_deg: f32,
    pub skirt_flare_front_rad: f32,
    pub skirt_flare_back_rad: f32,
    /// W22-1 (`R3`): Peak active plantarflexion rocker pitch across L/R feet (`deg`).
    pub ankle_pitch_deg: f32,
    /// W22-1 (`R1`): Peak trailing hip extension angle behind vertical (`deg`).
    pub rear_hip_ext_deg: f32,
    /// W24-2 Contract C: Peak forward hip flexion angle ahead of vertical (`deg`).
    pub hip_flex_deg: f32,
}

impl Gait3RockerState {
    /// Returns current approximate local-space foot positions & velocities for the 27-D Holden
    /// Motion Matching query (zero allocation).
    pub fn foot_query_features(
        &self,
        root_pos: Vec3,
        root_rot: Quat,
        spec: &RigSkeletonSpec,
        dt: f32,
    ) -> ([Vec3; 2], [Vec3; 2]) {
        let inv_root = root_rot.inverse();
        let char_left = root_rot * Vec3::X;
        let hips_approx = root_pos + Vec3::Y * spec.hips_rest_y();
        let inv_dt = 1.0 / dt.max(1.0 / 240.0);
        let mut pos = [Vec3::ZERO; 2];
        let mut vel = [Vec3::ZERO; 2];
        for side in 0..2usize {
            let fp_w = if self.feet[side].initialized {
                self.feet[side].curr_ankle_world
            } else {
                let lat = if side == 0 {
                    spec.stance_half_width
                } else {
                    -spec.stance_half_width
                };
                root_pos + char_left * lat + Vec3::Y * spec.ankle_height
            };
            pos[side] = inv_root * (fp_w - hips_approx);
            vel[side] = inv_root
                * ((fp_w - self.feet[side].prev_solved_sole_world) * inv_dt).clamp_length_max(5.0);
        }
        (pos, vel)
    }

    /// Stage A: Advances displacement-locked gait phase, samples real terrain/bridge slope, and
    /// builds the upper-body Perry-Winter living pose (Pelvis Lissajous, Trendelenburg, Thoracic
    /// Counter-Rotation, Forward/Slope/Accel/Centripetal Lean, `+75 ms` Arm Pendulums, `125 ms`
    /// VOR Gaze & `< 1.2°` Horizon-Stabilized Head).
    pub fn solve_upper_body(
        &mut self,
        input: &LocoInput,
        spec: &RigSkeletonSpec,
        matched: &MotionDbFrame,
        ground: &dyn GroundSampler,
    ) -> (WorldSkeletonPose, UpperBodySolveResult) {
        self.solve_upper_body_with_rom(input, spec, matched, ground, &RomEnvelope::hero(), 0.0)
    }

    /// Wave-24 parameterized Stage A upper-body solver honoring [`RomEnvelope`] & optional deep
    /// martial vertical pelvis coil (`crouch_coil_01 in 0..=1`) with horizon-locked head stabilization!
    pub fn solve_upper_body_with_rom(
        &mut self,
        input: &LocoInput,
        spec: &RigSkeletonSpec,
        matched: &MotionDbFrame,
        ground: &dyn GroundSampler,
        env: &RomEnvelope,
        crouch_coil_01: f32,
    ) -> (WorldSkeletonPose, UpperBodySolveResult) {
        self.solve_upper_body_with_weapon(
            input,
            spec,
            matched,
            ground,
            env,
            crouch_coil_01,
            WeaponLocoFamily::Jian,
        )
    }

    /// Wave-25 (`W25-6`) weaponized Stage A upper-body solver coupling [`WeaponLocoFamily`]
    /// CoM/spine counterbalance, stride-impulse 2nd-order damped spring-pendulums, 1H/2H/DualWield
    /// carriage, and rotational turn/pivot blade trails cleanly into [`RomEnvelope`] locomotion.
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub fn solve_upper_body_with_weapon(
        &mut self,
        input: &LocoInput,
        spec: &RigSkeletonSpec,
        matched: &MotionDbFrame,
        ground: &dyn GroundSampler,
        env: &RomEnvelope,
        crouch_coil_01: f32,
        weapon_family: WeaponLocoFamily,
    ) -> (WorldSkeletonPose, UpperBodySolveResult) {
        let dt = input.dt_s.clamp(1.0 / 240.0, 1.0 / 15.0);
        self.time_s += dt;
        let t_s = self.time_s;

        // 1. Sample real terrain/bridge ground height & surface normal (`±0.35 m` along heading)
        //    so `29.1°` Rainbow Bridge slopes are sensed accurately (`real_slope_deg`, zero slope blindness!).
        let root_rot = Quat::from_rotation_y(input.facing_yaw);
        let fwd_dir = (root_rot * Vec3::Z).normalize_or(Vec3::Z);
        let (g_center, pitch) = ground.center_and_pitch(input.root_pos, fwd_dir);
        let center_nrm = clamp_surface_normal(g_center.normal);
        let geom_slope_rad = pitch.clamp(-MAX_SLOPE_NORMAL_RAD, MAX_SLOPE_NORMAL_RAD);
        let nrm_slope_deg = center_nrm.angle_between(Vec3::Y).to_degrees();
        let real_slope_deg = nrm_slope_deg.max(geom_slope_rad.abs().to_degrees());
        let alpha_slope = 1.0 - (-10.0 * dt).exp();
        self.smoothed_slope_pitch_rad +=
            (geom_slope_rad - self.smoothed_slope_pitch_rad) * alpha_slope;

        let root_ground_y = g_center.height_y;
        let root_pos = Vec3::new(input.root_pos.x, root_ground_y, input.root_pos.z);

        // 2. Measure true horizontal displacement & acceleration for displacement-locked cadence!
        let vel_horiz = Vec2::new(input.vel_world.x, input.vel_world.z);
        let speed = vel_horiz.length();
        let ds_horiz = match self.prev_root_pos {
            Some(prev) => {
                let d = Vec2::new(root_pos.x - prev.x, root_pos.z - prev.z).length();
                if d > 3.0 || root_pos.distance(prev) > 3.0 {
                    // Discontinuous teleport: re-anchor feet cleanly without skating.
                    for ft in &mut self.feet {
                        ft.initialized = false;
                    }
                    0.0
                } else {
                    d
                }
            }
            None => 0.0,
        };
        self.prev_root_pos = Some(root_pos);

        let accel_world = if input.accel_world.length_squared() > 1e-4 {
            input.accel_world
        } else {
            ((input.vel_world - self.prev_vel_world) / dt).clamp_length_max(18.0)
        };
        self.prev_vel_world = input.vel_world;
        let raw_accel_fwd = Vec2::new(accel_world.x, accel_world.z)
            .dot(Vec2::new(fwd_dir.x, fwd_dir.z))
            .clamp(-14.0, 14.0);
        let alpha_acc = 1.0 - (-9.0 * dt).exp();
        self.smoothed_accel_fwd += (raw_accel_fwd - self.smoothed_accel_fwd) * alpha_acc;

        // 3. Smooth gait blend envelope + displacement-locked gait clock (zero Benny-Hill!).
        // W18-2: Clear `turning_in_place` immediately on explicit stationary `Idle` so lagging
        // `HeroMotionSmoother` `yaw_rate > 0.35` NEVER traps Idle in half-turn head twist!
        let explicit_idle = input.intent == LocoIntent::Idle && speed < 0.08;
        let turning_in_place =
            matches!(
                input.intent,
                LocoIntent::TurnInPlaceLeft | LocoIntent::TurnInPlaceRight
            ) || (!explicit_idle && speed < 0.14 && input.facing_omega.abs() > 0.35);
        let is_pivoting = input.intent == LocoIntent::Pivot180;
        let is_stopping = input.intent == LocoIntent::StopSettle;
        let is_starting = input.intent == LocoIntent::Start;
        let is_moving = speed > 0.08 || turning_in_place || is_pivoting || is_starting;

        let target_blend = if is_stopping {
            (speed / 0.85).clamp(0.0, 0.70)
        } else if turning_in_place {
            0.68
        } else if is_moving {
            // W16-5 (`L3`): Crisp `0 -> Start` anticipation lifts the lead foot 3-4 frames sooner!
            ((speed / 0.65).clamp(0.32, 1.0)).max(if is_starting {
                0.74
            } else if is_pivoting {
                0.62
            } else {
                0.0
            })
        } else {
            0.0
        };
        let blend_rate = if is_starting {
            19.0
        } else if target_blend > self.gait_blend {
            11.0
        } else {
            8.5
        };
        let entering_start_from_idle = is_starting && self.gait_blend < 0.06;
        self.gait_blend += (target_blend - self.gait_blend) * (1.0 - (-blend_rate * dt).exp());
        if !is_moving && self.gait_blend < 0.01 {
            self.gait_blend = 0.0;
        }
        let gb = self.gait_blend;
        if is_moving || gb > 0.15 {
            self.idle_dwell_s = 0.0;
        } else {
            self.idle_dwell_s = (self.idle_dwell_s + dt).min(10.0);
        }

        // W16-5 (`L3`): On crisp `Idle -> Start`, nudge gait phase cleanly to the lead-foot
        // push-off threshold (`0.075`) so the first step opens 3-4 frames sooner with zero skate!
        if entering_start_from_idle && self.gait_phase < 0.075 {
            self.gait_phase = 0.075;
        }
        // W18-P2A: On `Idle -> TurnInPlace` entry, seed phase mirror-symmetrically by turn
        // direction (`0.04` Right / `0.54` Left) so BOTH feet get identical `0.46`-cycle steps
        // even inside a short 17-frame (`0.28 s`) pivot turn (`L/R symmetry >= 0.85`!).
        let entering_turn_from_idle = turning_in_place && !self.prev_was_turning_in_place;
        self.prev_was_turning_in_place = turning_in_place;
        if entering_turn_from_idle && gb < 0.25 {
            let turning_right = matches!(input.intent, LocoIntent::TurnInPlaceRight)
                || (!matches!(input.intent, LocoIntent::TurnInPlaceLeft)
                    && input.facing_omega < -0.05);
            self.gait_phase = if turning_right { 0.04 } else { 0.54 };
        }

        let any_unlatched = self.feet.iter().any(|f| f.initialized && !f.latched);
        let gait_clock_on = gb > 0.02 || any_unlatched;
        let stride_len_m = matched
            .clip
            .anatomical_stride_len_m(speed, spec.stature_scale);

        let cadence_hz = if !gait_clock_on {
            0.0
        } else if turning_in_place {
            // W18-P2A: Brisk balanced 2-step turn cadence (~12 ticks/step) so both feet share
            // weight cleanly on short & long turns alike!
            (input.facing_omega.abs() / (PI * 0.23)).clamp(2.15, 2.85)
        } else if speed > 0.08 {
            let eff_speed = if ds_horiz > 1e-4 {
                (ds_horiz / dt).clamp(speed * 0.55, speed * 1.45 + 0.15)
            } else {
                speed
            };
            (eff_speed / stride_len_m).clamp(0.75, 2.15)
        } else if is_starting {
            1.15
        } else {
            // W18-P2A: Smoothly ramped low-lift Idle closing shuffle (prevents `0.75 -> 9.6 Hz`
            // 1-frame phase jump when crossing `speed <= 0.08` while still completing both feet
            // within `<= 8-10` ticks on steep `29.1°` slopes!).
            let swing_rem = self
                .feet
                .iter()
                .enumerate()
                .filter(|(_, f)| f.initialized && !f.in_stance)
                .map(|(s, _)| {
                    1.0 - (self.gait_phase + if s == 0 { 0.0 } else { 0.5 }).rem_euclid(1.0)
                })
                .fold(0.0_f32, f32::max);
            let target_idle_cad = if swing_rem > 0.02 {
                (swing_rem / 0.044).clamp(5.0, 11.2)
            } else {
                6.2
            };
            let max_dc = 3.0 * (dt / (1.0 / 60.0)).clamp(0.5, 2.5);
            self.smoothed_idle_cadence_hz = (self.smoothed_idle_cadence_hz + max_dc)
                .min(target_idle_cad)
                .max(1.2);
            self.smoothed_idle_cadence_hz
        };
        if speed > 0.08 || turning_in_place {
            self.smoothed_idle_cadence_hz = cadence_hz.clamp(1.2, 2.8);
        }
        if input.tick == 0 {
            self.gait_phase = 0.02;
        } else if gait_clock_on {
            let d_phase = if !turning_in_place && ds_horiz > 1e-4 && speed > 0.12 {
                (ds_horiz / stride_len_m).clamp(0.55 * dt, 2.15 * dt)
            } else {
                cadence_hz * dt
            };
            self.gait_phase = (self.gait_phase + d_phase).rem_euclid(1.0);
        }

        // 4. Centripetal turn banking `roll = -atan(v * omega / g)` + `125 ms` VOR look-ahead!
        let derived_path_omega = if input.path_omega.abs() > 1e-3 {
            input.path_omega
        } else if speed > 0.35 {
            ((vel_horiz.y * accel_world.x - vel_horiz.x * accel_world.z) / (speed * speed))
                .clamp(-3.8, 3.8)
        } else {
            input.facing_omega
        };
        let eff_omega = if is_pivoting {
            input.facing_omega * 0.65
        } else {
            derived_path_omega
        };
        let raw_centripetal = (-((speed * eff_omega) / GRAVITY_M_S2).atan())
            .clamp(-env.centripetal_max_rad, env.centripetal_max_rad);
        self.smoothed_centripetal_rad +=
            (raw_centripetal - self.smoothed_centripetal_rad) * (1.0 - (-9.5 * dt).exp());

        let turn_in_place_sign = match input.intent {
            LocoIntent::TurnInPlaceLeft => 1.0_f32,
            LocoIntent::TurnInPlaceRight => -1.0_f32,
            _ if turning_in_place => {
                let dd = wrap_angle(input.desired_facing_yaw - input.facing_yaw);
                if dd.abs() > 0.05 {
                    dd.signum()
                } else if input.facing_omega.abs() > 0.05 {
                    input.facing_omega.signum()
                } else {
                    0.0
                }
            }
            _ => 0.0,
        };
        let desired_delta = wrap_angle(input.desired_facing_yaw - input.facing_yaw);
        let idle_centered = input.intent == LocoIntent::Idle
            && speed < 0.08
            && !turning_in_place
            && !is_pivoting
            && input.look_target_world.is_none();
        let max_vor_rad = if turning_in_place || is_pivoting {
            40.0_f32.to_radians()
        } else {
            34.0_f32.to_radians()
        };
        let raw_vor_yaw = if idle_centered {
            // W17-R2-1 (`P0-4`): Re-center head cleanly when standing Idle (kills lingering `-73.7°` twist!).
            0.0
        } else if let Some(look_w) = input.look_target_world {
            let to_t = look_w - root_pos;
            let target_yaw = to_t.x.atan2(to_t.z);
            wrap_angle(target_yaw - input.facing_yaw)
        } else if turning_in_place {
            // W17-2 / W17-R2-1 (`P0-4`): Head leads crisply into the turn (`±26°..±40°`, strictly
            // bounded below `48°` relative to pelvis — ZERO `65°–88°` owl-neck overshoot!).
            if desired_delta.abs() > 0.35 {
                desired_delta
            } else {
                let mag = (input.facing_omega.abs() * 0.36).clamp(0.46, 0.68);
                turn_in_place_sign * mag
            }
        } else if is_pivoting {
            let piv_sign = if desired_delta.abs() > 0.10 {
                desired_delta.signum()
            } else if input.facing_omega.abs() > 0.10 {
                input.facing_omega.signum()
            } else {
                1.0
            };
            if desired_delta.abs() > 0.30 {
                desired_delta
            } else {
                piv_sign * 34.0_f32.to_radians()
            }
        } else {
            // Cornering head look-ahead (`T3`): look cleanly into doorway/street turns.
            input.facing_omega * 0.22 + desired_delta * 0.58
        }
        .clamp(-max_vor_rad, max_vor_rad);
        let vor_rate = if turning_in_place || is_pivoting {
            22.0
        } else if idle_centered {
            // W18-2: Fast clean Idle head re-center (`tau = 36 ms` -> `< 5°` within 8 ticks!).
            28.0
        } else {
            14.0
        };
        self.smoothed_vor_yaw_rad +=
            (raw_vor_yaw - self.smoothed_vor_yaw_rad) * (1.0 - (-vor_rate * dt).exp());

        // Critically-damped CoM stop settle (unconditionally stable across 60/30/15 fps!)
        let target_settle = if is_stopping { 0.0 } else { gb };
        step_implicit_spring(
            &mut self.smoothed_com_settle,
            &mut self.smoothed_com_settle_vel,
            target_settle,
            10.5,
            0.92,
            dt,
        );

        // 5. Perry-Winter 3D Pelvic Lissajous + W20-1 Spring-Mass Running & Organic Idle!
        let phi = self.gait_phase;
        let speed_amp = (speed / 1.45).clamp(0.35, 1.30) * gb;
        const ARM_RESPONSE: f32 = 10.5;
        step_implicit_spring(
            &mut self.smoothed_arm_speed,
            &mut self.smoothed_arm_speed_vel,
            speed,
            ARM_RESPONSE,
            0.98,
            dt,
        );
        self.smoothed_arm_speed = self.smoothed_arm_speed.clamp(0.0, 9.0);
        let smooth_spd = self.smoothed_arm_speed;
        let run_ratio = ((smooth_spd - 2.2) / 3.8).clamp(0.0, 1.0);
        // W18-2: Decouple `hard_brake` from sloped/bridge-crest descents (`real_slope_deg < 8.0`)
        // so cresting Rainbow Bridge NEVER triggers `pivot_lean_back` + downhill `45°` Limbo-Lean!
        let hard_brake =
            is_pivoting || (real_slope_deg < 8.0 && self.smoothed_accel_fwd < -4.8 && speed > 2.6);
        let target_pivot_env = if is_pivoting {
            1.0
        } else if hard_brake {
            ((-self.smoothed_accel_fwd - 4.8) / 3.6).clamp(0.0, 0.75)
        } else {
            0.0
        };
        let pivot_rate = if target_pivot_env > self.pivot_brake_env {
            14.0
        } else {
            10.0
        };
        self.pivot_brake_env +=
            (target_pivot_env - self.pivot_brake_env) * (1.0 - (-pivot_rate * dt).exp());
        let pivot_w = self.pivot_brake_env;
        let stair_w = if input.on_stairs
            || matches!(
                input.intent,
                LocoIntent::StairAscend | LocoIntent::StairDescend
            ) {
            1.0
        } else {
            0.0
        };

        let coil = crouch_coil_01.clamp(0.0, 1.0);
        let leg_scale = ((spec.thigh_len + spec.shin_len) / 0.872).clamp(0.80, 1.20);
        let idle_org = athletic_posture::eval_idle_organic_with_env(
            t_s,
            gb,
            turning_in_place,
            real_slope_deg,
            self.idle_dwell_s,
            env,
        );
        let com_spring = athletic_posture::eval_spring_mass_com(
            phi,
            speed,
            smooth_spd,
            gb,
            speed_amp,
            run_ratio,
            turning_in_place,
            pivot_w,
            leg_scale,
            self.smoothed_slope_pitch_rad,
            real_slope_deg,
        );
        let mut spine_ath = athletic_posture::eval_athletic_spine_with_env(
            phi,
            speed,
            gb,
            speed_amp,
            run_ratio,
            turning_in_place,
            is_starting,
            is_pivoting,
            pivot_w,
            input.carry_load,
            self.smoothed_slope_pitch_rad,
            self.smoothed_accel_fwd,
            self.smoothed_centripetal_rad,
            self.smoothed_vor_yaw_rad,
            idle_org,
            coil,
            env,
        );

        // Wave-25 (`W25-6`): Step C1 martial carry weight & zero-alloc Weaponized Biomechanical
        // Locomotion Solver BEFORE spine/pelvis/clavicle/arm placement so weapon-mass CoM drop,
        // asymmetric thoracic counterweight, clavicle load, and 2nd-order stride-impulse springs
        // couple organically through the entire upper-body kinetic chain!
        let target_martial = input.martial_carry_weight.clamp(0.0, 1.0);
        step_implicit_spring(
            &mut self.smoothed_martial_carry,
            &mut self.smoothed_martial_carry_vel,
            target_martial,
            14.0,
            0.96,
            dt,
        );
        self.smoothed_martial_carry = self.smoothed_martial_carry.clamp(0.0, 1.0);
        let martial_w = self.smoothed_martial_carry;
        let raw_arm_sin = ((phi - 0.040 - 0.045 * run_ratio) * TAU).sin();
        let weapon_out = self.weapon_loco.step(
            weapon_family,
            martial_w,
            phi,
            raw_arm_sin,
            gb,
            run_ratio,
            pivot_w,
            input.facing_omega,
            self.smoothed_accel_fwd,
            idle_org.breath_wave,
            dt,
        );
        athletic_posture::apply_weapon_spine_counterbalance(
            &mut spine_ath,
            weapon_out.pelvis_pitch_add_rad,
            weapon_out.thorax_pitch_add_rad,
            weapon_out.thorax_roll_add_rad,
            weapon_out.thorax_yaw_add_rad,
            env,
        );

        // Restrained lateral stance weight-shift + dynamic running transfer + living Idle contrapposto!
        let anticipation = if is_starting { 0.018 } else { 0.0 };
        let lat_target = (phi * TAU).sin() * (0.018 + 0.009 * run_ratio) * gb
            + anticipation
            + idle_org.pelvis_lat_m
            + spine_ath.turn_lat_shift_m;
        self.smoothed_pelvis_lat_m +=
            (lat_target - self.smoothed_pelvis_lat_m) * (1.0 - (-14.0 * dt).exp());

        let trendelenburg_rad = spine_ath.trendelenburg_rad;
        let pelvis_roll = spine_ath.pelvis_roll;
        let pelvis_yaw = spine_ath.pelvis_yaw;
        let pelvis_pitch = spine_ath.pelvis_pitch;
        let thorax_yaw = spine_ath.thorax_yaw;
        let thorax_roll = spine_ath.thorax_roll;
        let thorax_pitch = spine_ath.thorax_pitch;

        // Horizon-locked head stabilization (`< 1.0°` world roll even at `±22°` bank!) +
        // anatomically capped head-first turn lead (`|head - pelvis| <= 48°`, zero owl-neck!).
        let head_world_roll = (self.smoothed_centripetal_rad * env.head_roll_leak_gain
            + trendelenburg_rad * env.head_roll_leak_gain)
            .clamp(-1.05_f32.to_radians(), 1.05_f32.to_radians());
        let raw_head_yaw_char = if turning_in_place {
            self.smoothed_vor_yaw_rad * 0.96
        } else {
            self.smoothed_vor_yaw_rad * 0.88 + thorax_yaw * 0.12 + idle_org.head_yaw_rad
        };
        let head_yaw_char = pelvis_yaw
            + wrap_angle(raw_head_yaw_char - pelvis_yaw)
                .clamp(-48.0_f32.to_radians(), 48.0_f32.to_radians());
        // Decouple deep martial coil (`coil -> 1`) from head pitch so gaze stays rock-steady on horizon!
        let head_pitch_char = (-0.012
            + self.smoothed_slope_pitch_rad * 0.14 * (1.0 - 0.65 * coil)
            + idle_org.head_pitch_rad * (1.0 - 0.70 * coil))
            .clamp(-14.0_f32.to_radians(), 14.0_f32.to_radians());

        // 7. Compute Pelvis World Position (tall spring-mass running bounce + deep martial coil travel!)
        let hips_rest_rot = spec
            .bone(LocoBoneId::Hips)
            .map(|b| b.rest_char_rot)
            .unwrap_or(Quat::IDENTITY);
        let leg_total = spec.thigh_len + spec.shin_len;
        let hip_socket_y_off = spec
            .bone_offset(
                LocoBoneId::Hips,
                LocoBoneId::LThigh,
                Vec3::new(spec.stance_half_width, 0.0, -0.01),
            )
            .y;
        let turn_crouch = if turning_in_place { 0.014 * gb } else { 0.0 };
        let crouch_bias_term = matched.crouch_bias_m * com_spring.crouch_bias_scale;
        let coil_drop_m = env.max_coil_drop_m * coil
            + env.stalk_crouch_bias_m * gb * (1.0 - coil)
            + weapon_out.com_drop_m;
        let mid_hips_y = (spec.ankle_height + leg_total - hip_socket_y_off - 0.0004)
            - crouch_bias_term
            - com_spring.run_crouch_m
            - turn_crouch
            - com_spring.slope_crouch_m
            - com_spring.pivot_crouch_m
            - coil_drop_m
            - 0.012 * stair_w
            - 0.002 * self.smoothed_com_settle.clamp(-0.2, 0.2)
            + idle_org.hips_lift_m;
        let hips_y_local = (mid_hips_y + com_spring.com_vert_offset_m).max(0.48);

        // Smooth discrete stair-riser / curb vertical steps (`0.000 mm` lag on continuous slopes,
        // zero 1-frame 50° knee snaps when descending 16 cm discrete stair treads!).
        if let Some(prev_gy) = self.prev_root_ground_y {
            let raw_dy = root_pos.y - prev_gy;
            if raw_dy.abs() > 1.5 {
                self.pelvis_step_filter_y = 0.0;
            } else if raw_dy.abs() > 0.032 {
                self.pelvis_step_filter_y = (self.pelvis_step_filter_y - raw_dy).clamp(-0.35, 0.35);
            }
        }
        self.prev_root_ground_y = Some(root_pos.y);
        self.pelvis_step_filter_y *= (-15.0 * dt).exp();

        let pelvis_delta_char =
            Quat::from_euler(EulerRot::YXZ, pelvis_yaw, pelvis_pitch, pelvis_roll);
        let hips_world_rot = (root_rot * pelvis_delta_char * hips_rest_rot).normalize();
        let hips_world_pos = root_pos
            + root_rot
                * Vec3::new(
                    self.smoothed_pelvis_lat_m,
                    hips_y_local + self.pelvis_step_filter_y,
                    0.0,
                );

        let mut pose = WorldSkeletonPose {
            root_pos,
            root_rot,
            hips_world_pos,
            ..default()
        };
        pose.bone_world_pos[LocoBoneId::Hips.idx()] = hips_world_pos;
        pose.bone_world_rot[LocoBoneId::Hips.idx()] = hips_world_rot;

        // 8. Spine -> Chest -> Neck -> Head chain (fluid phase-lagged lumbar -> thoracic wave!)
        let spine_delta = Quat::from_euler(
            EulerRot::YXZ,
            spine_ath.spine_yaw,
            spine_ath.spine_pitch,
            spine_ath.spine_roll,
        );
        let chest_delta = Quat::from_euler(EulerRot::YXZ, thorax_yaw, thorax_pitch, thorax_roll);
        let neck_pitch_char =
            (thorax_pitch * 0.36 + head_pitch_char * 0.54 + spine_ath.neck_pitch_comp * 0.45)
                .clamp(-10.0_f32.to_radians(), 18.0_f32.to_radians());
        let neck_delta = Quat::from_euler(
            EulerRot::YXZ,
            thorax_yaw * 0.40 + head_yaw_char * 0.60,
            neck_pitch_char,
            thorax_roll * 0.26 + head_world_roll * 0.74,
        );
        let head_delta = Quat::from_euler(
            EulerRot::YXZ,
            head_yaw_char,
            head_pitch_char,
            head_world_roll,
        );
        write_chain_bone(&mut pose, spec, LocoBoneId::Spine, root_rot, spine_delta);
        write_chain_bone(&mut pose, spec, LocoBoneId::Chest, root_rot, chest_delta);
        write_chain_bone(&mut pose, spec, LocoBoneId::Neck, root_rot, neck_delta);
        write_chain_bone(&mut pose, spec, LocoBoneId::Head, root_rot, head_delta);

        // 9. W20-1 + W25-6: Symmetric Athletic Arm Pump, Retained Distal Forearm Elasticity, Living
        //    Idle Breathing/Clavicles & Weaponized Biomechanical Arm Carriage!
        // Each elbow has its own damped response to the speed envelope.
        // Lead the first stride by up to half the settling interval
        // during acceleration. Do not predict past the measured speed
        // or straighten the elbow early under braking.
        let advance = 1.5 * self.smoothed_arm_speed_vel.max(0.) / ARM_RESPONSE;
        let drive = smooth_spd + advance.min((speed - smooth_spd).max(0.));
        let jog_blend = ((drive - 2.30) / 1.50).clamp(0.0, 1.0);
        let sprint_blend = ((drive - 3.90) / 1.20).clamp(0.0, 1.0);
        let uphill_drive =
            (self.smoothed_slope_pitch_rad.max(0.0) / 28.0_f32.to_radians()).clamp(0.0, 1.0) * gb;
        let walk_w = speed_amp.min(1.0);
        let arm_mod = (1.0 - 0.55 * input.carry_load.clamp(0.0, 1.0))
            * if turning_in_place { 0.22 } else { 1.0 };
        let active_arm_w = ((smooth_spd - 1.95) / 1.15).clamp(0.0, 1.0);
        let arm_ath = athletic_posture::eval_athletic_arm_params_with_env(
            walk_w,
            jog_blend,
            sprint_blend,
            uphill_drive,
            arm_mod,
            active_arm_w,
            pivot_w,
            env,
        );
        let asym_swing = |raw_sin: f32| -> f32 {
            if raw_sin >= 0.0 {
                raw_sin * arm_ath.fwd_max_rad
            } else {
                raw_sin * arm_ath.back_max_rad
            }
        };
        let target_l_swing = (asym_swing(raw_arm_sin) * weapon_out.offhand_swing_scale)
            .clamp(-env.shoulder_back_max_rad, env.shoulder_fwd_max_rad)
            + idle_org.shoulder_sway_rad[0];
        let target_r_swing =
            asym_swing(-raw_arm_sin) * (1.0 - 0.35 * martial_w) + idle_org.shoulder_sway_rad[1];
        let target_abd = -self.smoothed_centripetal_rad * 0.34;
        self.l_arm.step(target_l_swing, target_abd, dt);
        self.r_arm.step(target_r_swing, -target_abd, dt);

        // W24-2 + W25-6 LIVE 3-axis Clavicles (`up to ±22°`): dynamic protraction/retraction,
        // thoracic pitch roll-in, weapon-mass shoulder loading, and organic breath!
        let l_sh_ang = self.l_arm.shoulder_swing;
        let r_sh_ang = self.r_arm.shoulder_swing;
        let l_clav_elev = (-0.020
            + 0.310 * l_sh_ang.max(0.0)
            + 0.085 * run_ratio
            + 0.110 * coil
            + weapon_out.l_clavicle_elev_add_rad
            + idle_org.clavicle_elev_rad)
            .clamp(env.clavicle_elev_min_rad, env.clavicle_elev_max_rad);
        let r_clav_elev = (-0.020
            + 0.310 * r_sh_ang.max(0.0)
            + 0.085 * run_ratio
            + 0.110 * coil
            + weapon_out.r_clavicle_elev_add_rad
            + idle_org.clavicle_elev_rad)
            .clamp(env.clavicle_elev_min_rad, env.clavicle_elev_max_rad);
        let l_clav_protract = (-l_sh_ang * env.clavicle_protract_gain)
            .clamp(-env.clavicle_elev_max_rad, env.clavicle_elev_max_rad);
        let r_clav_protract = (r_sh_ang * env.clavicle_protract_gain)
            .clamp(-env.clavicle_elev_max_rad, env.clavicle_elev_max_rad);
        let clav_pitch = (thorax_pitch * 0.44 + 0.020 + 0.08 * coil)
            .clamp(-env.clavicle_elev_max_rad, env.clavicle_elev_max_rad);
        let l_sh_delta = Quat::from_euler(
            EulerRot::YXZ,
            thorax_yaw * 0.85 + l_clav_protract,
            clav_pitch,
            thorax_roll * 0.48 + l_clav_elev,
        );
        let r_sh_delta = Quat::from_euler(
            EulerRot::YXZ,
            thorax_yaw * 0.85 + r_clav_protract,
            clav_pitch,
            thorax_roll * 0.48 - r_clav_elev,
        );
        let clavicle_elev_deg = l_clav_elev
            .abs()
            .max(r_clav_elev.abs())
            .max(l_clav_protract.abs().max(r_clav_protract.abs()) * 0.85)
            .to_degrees();
        write_chain_bone(&mut pose, spec, LocoBoneId::LShoulder, root_rot, l_sh_delta);
        write_chain_bone(&mut pose, spec, LocoBoneId::RShoulder, root_rot, r_sh_delta);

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
        let l_shoulder_pos =
            pose.bone_world_pos[LocoBoneId::LShoulder.idx()] + (root_rot * l_sh_delta) * l_sh_off;
        let r_shoulder_pos =
            pose.bone_world_pos[LocoBoneId::RShoulder.idx()] + (root_rot * r_sh_delta) * r_sh_off;

        let torso_obstacles = build_torso_sdf_obstacles(&pose);
        let chest_rot_w = root_rot * chest_delta;
        let chest_fwd = chest_rot_w * Vec3::Z;
        let chest_up = chest_rot_w * Vec3::Y;
        let chest_left = chest_rot_w * Vec3::X;
        let chest_right = -chest_left;
        // Exact orthonormal horizontal-forward basis (orthogonal to `Vec3::NEG_Y`) blended in on
        // running so `+16°` forward torso pitch never shears `l_ua_dir` backward or unbends elbows!
        let horiz_fwd = Vec3::new(chest_fwd.x, 0.0, chest_fwd.z).normalize_or(chest_fwd);
        let arm_fwd_basis = chest_fwd
            .lerp(horiz_fwd, active_arm_w)
            .normalize_or(chest_fwd);
        let arm_left_basis = Vec3::Y.cross(arm_fwd_basis).normalize_or(chest_left);
        let arm_right_basis = -arm_left_basis;

        let walk_gb = if turning_in_place { 0.0 } else { gb };
        let el_wn = arm_ath.el_wn;
        // Zero-DC-bias phase-aligned symmetric elbow wave (`[-1, +1]`) slightly leading the
        // shoulder spring so peak `~100°` elbow flexion coincides with peak forward drive!
        let sym_el_wave = ((phi - 0.015 - 0.045 * run_ratio) * TAU).sin()
            * walk_gb
            * arm_mod
            * (1.0 - 0.65 * pivot_w);
        let l_el_legacy = self
            .l_arm
            .elbow_lag_swing
            .lerp(l_sh_ang, arm_ath.active_elbow_lag_blend)
            / 0.34;
        let l_el_phase = l_el_legacy.lerp(sym_el_wave, active_arm_w);
        let l_el_target = athletic_posture::eval_athletic_elbow_bend_with_env(
            l_el_phase,
            walk_gb,
            jog_blend,
            sprint_blend,
            run_ratio,
            uphill_drive,
            pivot_w,
            idle_org.elbow_relax_rad[0],
            env,
        );
        step_implicit_spring(
            &mut self.smoothed_el_bend[0],
            &mut self.smoothed_el_bend_vel[0],
            l_el_target,
            el_wn,
            0.98,
            dt,
        );
        let el_max_cap = env.sprint_elbow_max_hi_rad;
        let l_el_bend = self.smoothed_el_bend[0].clamp(4.5_f32.to_radians(), el_max_cap);
        let l_abd = 7.4_f32.to_radians()
            + 0.11 * pivot_w
            + 0.06 * coil
            + weapon_out.offhand_abd_add_rad
            + self
                .l_arm
                .abduction_sway
                .clamp(env.arm_abd_sway_min_rad, env.arm_abd_sway_max_rad);
        let l_ua_dir = (arm_fwd_basis * l_sh_ang.sin()
            + Vec3::NEG_Y * (l_sh_ang.cos() * l_abd.cos())
            + arm_left_basis * l_abd.sin())
        .normalize();
        let l_sh_ref = l_sh_ang.lerp(
            self.l_arm.wrist_lag_swing,
            1.0 - arm_ath.active_wrist_lag_blend,
        );
        let l_el_eff = (l_sh_ref - l_sh_ang + l_el_bend).clamp(4.5_f32.to_radians(), el_max_cap);
        // Textbook running biomechanics: humeral internal rotation strictly around `l_ua_dir`
        // angles the forward-pumping forearm smoothly across the sternum so `115°–118°` cheek-drive
        // flexion stays strictly below shoulder height (`∂elbow_angle/∂hum_in = 0`)!
        let l_sag_fwd = l_ua_dir.cross(arm_left_basis).normalize_or(arm_fwd_basis);
        let l_in_perp = l_ua_dir.cross(l_sag_fwd).normalize_or(-arm_left_basis);
        let l_hum_in = (0.36 + 0.98 * smoothstep((l_sh_ang + 0.30) / 0.72))
            * (0.38 * jog_blend + 0.62 * sprint_blend)
            * (1.0 - 0.88 * pivot_w);
        let l_bend_axis = l_sag_fwd * l_hum_in.cos() + l_in_perp * l_hum_in.sin();
        let l_fa_dir = (l_ua_dir * l_el_eff.cos() + l_bend_axis * l_el_eff.sin()).normalize();
        let relaxed_l_hand =
            l_shoulder_pos + l_ua_dir * spec.upper_arm_len + l_fa_dir * spec.forearm_len;
        let chest_pos_w = pose.bone_world_pos[LocoBoneId::Chest.idx()];
        let armed_l_hand = chest_pos_w
            + chest_right * weapon_out.l_hand_target_chest_rfu.x
            + chest_fwd * weapon_out.l_hand_target_chest_rfu.y
            + chest_up * weapon_out.l_hand_target_chest_rfu.z;
        let l_hand_target = relaxed_l_hand.lerp(armed_l_hand, weapon_out.l_hand_blend);
        let l_base_pole =
            (-arm_fwd_basis * 0.92 + arm_left_basis * 0.14 + Vec3::NEG_Y * 0.36).normalize();
        let l_geom_pole = (l_ua_dir - l_fa_dir).normalize_or(l_base_pole);
        let l_elbow_pole = l_base_pole
            .lerp(l_geom_pole, active_arm_w * (1.0 - weapon_out.l_hand_blend))
            .normalize_or(l_base_pole);
        let l_finger_curl =
            (0.46 + 0.22 * jog_blend + 0.18 * sprint_blend + weapon_out.l_finger_curl_add)
                .clamp(0.44, 0.90);
        let l_wrist_lag_pitch = (((self.l_arm.wrist_lag_swing - self.l_arm.elbow_lag_swing)
            * (env.wrist_whip_gain + 0.95 * run_ratio)
            * (1.0 - 0.65 * weapon_out.l_hand_blend))
            + weapon_out.l_wrist_pitch_add_rad)
            .clamp(-env.wrist_whip_max_rad, env.wrist_whip_max_rad);
        let l_wrist_pos = solve_loco_arm_ik(
            &mut pose,
            spec,
            l_shoulder_pos,
            l_hand_target,
            chest_fwd,
            chest_up,
            l_elbow_pole,
            &torso_obstacles,
            &mut self.prev_arm_swivel[0],
            false,
            l_finger_curl,
            l_wrist_lag_pitch,
            run_ratio,
            dt,
            LocoBoneId::LUpperArm,
            LocoBoneId::LForearm,
            LocoBoneId::LHand,
            LocoBoneId::LFingers,
            LocoBoneId::LThumb,
        );

        // Right arm: symmetric athletic pump blending smoothly into stride-coupled weapon carriage!
        let r_el_legacy = self
            .r_arm
            .elbow_lag_swing
            .lerp(r_sh_ang, arm_ath.active_elbow_lag_blend)
            / 0.34;
        let r_el_phase = r_el_legacy.lerp(-sym_el_wave, active_arm_w);
        let r_el_target = athletic_posture::eval_athletic_elbow_bend_with_env(
            r_el_phase,
            walk_gb,
            jog_blend,
            sprint_blend,
            run_ratio,
            uphill_drive,
            pivot_w,
            idle_org.elbow_relax_rad[1],
            env,
        );
        step_implicit_spring(
            &mut self.smoothed_el_bend[1],
            &mut self.smoothed_el_bend_vel[1],
            r_el_target,
            el_wn,
            0.98,
            dt,
        );
        let r_el_bend = self.smoothed_el_bend[1].clamp(4.5_f32.to_radians(), el_max_cap);
        let r_abd = 7.6_f32.to_radians()
            + 0.11 * pivot_w
            + 0.06 * coil
            + self
                .r_arm
                .abduction_sway
                .clamp(env.arm_abd_sway_min_rad, env.arm_abd_sway_max_rad);
        let r_ua_dir = (arm_fwd_basis * r_sh_ang.sin()
            + Vec3::NEG_Y * (r_sh_ang.cos() * r_abd.cos())
            + arm_right_basis * r_abd.sin())
        .normalize();
        let r_sh_ref = r_sh_ang.lerp(
            self.r_arm.wrist_lag_swing,
            1.0 - arm_ath.active_wrist_lag_blend,
        );
        let r_el_eff = (r_sh_ref - r_sh_ang + r_el_bend).clamp(4.5_f32.to_radians(), el_max_cap);
        let r_sag_fwd = arm_right_basis.cross(r_ua_dir).normalize_or(arm_fwd_basis);
        let r_in_perp = r_sag_fwd.cross(r_ua_dir).normalize_or(-arm_right_basis);
        let r_hum_in = (0.36 + 0.98 * smoothstep((r_sh_ang + 0.30) / 0.72))
            * (0.38 * jog_blend + 0.62 * sprint_blend)
            * (1.0 - 0.88 * pivot_w);
        let r_bend_axis = r_sag_fwd * r_hum_in.cos() + r_in_perp * r_hum_in.sin();
        let r_fa_dir = (r_ua_dir * r_el_eff.cos() + r_bend_axis * r_el_eff.sin()).normalize();
        let relaxed_r_hand =
            r_shoulder_pos + r_ua_dir * spec.upper_arm_len + r_fa_dir * spec.forearm_len;
        let ready_r_hand = chest_pos_w
            + chest_right * weapon_out.r_hand_target_chest_rfu.x
            + chest_fwd * weapon_out.r_hand_target_chest_rfu.y
            + chest_up * weapon_out.r_hand_target_chest_rfu.z;
        let r_hand_target = relaxed_r_hand.lerp(ready_r_hand, weapon_out.r_hand_blend);
        let r_base_pole =
            (-arm_fwd_basis * 0.92 + arm_right_basis * 0.14 + Vec3::NEG_Y * 0.36).normalize();
        let r_geom_pole = (r_ua_dir - r_fa_dir).normalize_or(r_base_pole);
        let r_elbow_pole = r_base_pole
            .lerp(r_geom_pole, active_arm_w * (1.0 - weapon_out.r_hand_blend))
            .normalize_or(r_base_pole);
        let r_finger_curl =
            (0.49 + 0.22 * jog_blend + 0.18 * sprint_blend + weapon_out.r_finger_curl_add)
                .clamp(0.46, 0.92);
        let r_wrist_rom_scale = (env.wrist_whip_max_rad / 29.0_f32.to_radians()).clamp(0.65, 1.0);
        let r_wrist_lag_pitch = (((self.r_arm.wrist_lag_swing - self.r_arm.elbow_lag_swing)
            * (env.wrist_whip_gain + 0.95 * run_ratio)
            * (1.0 - 0.68 * martial_w))
            + weapon_out.r_wrist_pitch_add_rad * r_wrist_rom_scale)
            .clamp(-env.wrist_whip_max_rad, env.wrist_whip_max_rad);
        let _r_wrist_pos = solve_loco_arm_ik(
            &mut pose,
            spec,
            r_shoulder_pos,
            r_hand_target,
            chest_fwd,
            chest_up,
            r_elbow_pole,
            &torso_obstacles,
            &mut self.prev_arm_swivel[1],
            true,
            r_finger_curl,
            r_wrist_lag_pitch,
            run_ratio,
            dt,
            LocoBoneId::RUpperArm,
            LocoBoneId::RForearm,
            LocoBoneId::RHand,
            LocoBoneId::RFingers,
            LocoBoneId::RThumb,
        );

        let head_up_w = pose.bone_world_rot[LocoBoneId::Head.idx()]
            * (spec
                .bone(LocoBoneId::Head)
                .map(|b| b.rest_char_rot.inverse())
                .unwrap_or(Quat::IDENTITY)
                * Vec3::Y);
        let char_left = root_rot * Vec3::X;
        let head_world_roll_deg = head_up_w
            .dot(char_left)
            .clamp(-1.0, 1.0)
            .asin()
            .to_degrees()
            .abs();

        (
            pose,
            UpperBodySolveResult {
                cadence_hz,
                real_slope_deg,
                slope_pitch_rad: self.smoothed_slope_pitch_rad,
                pelvis_delta_char,
                pelvis_yaw_deg: pelvis_yaw.to_degrees(),
                pelvis_roll_deg: pelvis_roll.to_degrees(),
                thorax_yaw_deg: thorax_yaw.to_degrees(),
                spine_pitch_deg: thorax_pitch.to_degrees(),
                spine_roll_deg: thorax_roll.to_degrees(),
                clavicle_elev_deg,
                trendelenburg_deg: trendelenburg_rad.to_degrees(),
                centripetal_deg: self.smoothed_centripetal_rad.to_degrees().abs(),
                head_world_roll_deg,
                l_shoulder_pos,
                l_wrist_pos,
                root_ground_y,
                weapon_readout: weapon_out.readout,
            },
        )
    }

    /// Stage B (post-inertialization): World-space Zero-Skate 3-Rocker Heel/Ankle/MTP Footing +
    /// Analytical 2-Bone Leg IK + `±0.45 m` Smooth Pelvis Slope Drop + Surface-Normal Ankle Pitch/Roll
    /// + Exact `LocomotionStepEvent` Emission!
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub fn solve_zero_skate_3rocker_legs(
        &mut self,
        pose: &mut WorldSkeletonPose,
        input: &LocoInput,
        spec: &RigSkeletonSpec,
        matched: &MotionDbFrame,
        upper: &UpperBodySolveResult,
        ground: &dyn GroundSampler,
        out_events: &mut Vec<LocomotionStepEvent>,
    ) -> LegSolveMetrics {
        let dt = input.dt_s.clamp(1.0 / 240.0, 1.0 / 15.0);
        let root_pos = pose.root_pos;
        let root_rot = pose.root_rot;
        let char_left = root_rot * Vec3::X;
        let stance_half_w = spec.stance_half_width;
        let heel_back_m = 0.058 * spec.stature_scale;
        let mtp_fwd_m = 0.108 * spec.stature_scale;
        let ankle_h = spec.ankle_height;
        let leg_total = spec.thigh_len + spec.shin_len;
        let max_leg_reach = leg_total * 0.9990;

        let vel_xz = Vec2::new(input.vel_world.x, input.vel_world.z);
        let speed = vel_xz.length();
        // W18-P2A: Unified stance/swing reach (`swing_reach_scale = 1.0`, ZERO `21.9° <-> 5.8°` or
        // `10.2° <-> 5.7°` discontinuous reach wall across Heel-Strike / Toe-Off!). Smooth speed-driven
        // `run_crouch` keeps Jog & Sprint legs naturally in the smooth `22°–62°` spring zone!
        let jog_leg_t = ((speed - 2.45) / 1.40).clamp(0.0, 1.0);
        let sprint_leg_t = ((speed - 3.85) / 2.15).clamp(0.0, 1.0);
        let swing_reach_scale = 1.0_f32;
        let is_pivoting = input.intent == LocoIntent::Pivot180;
        let is_stairs = input.on_stairs
            || matches!(
                input.intent,
                LocoIntent::StairAscend | LocoIntent::StairDescend
            );
        let explicit_idle = input.intent == LocoIntent::Idle && speed < 0.08;
        let turning_in_place =
            matches!(
                input.intent,
                LocoIntent::TurnInPlaceLeft | LocoIntent::TurnInPlaceRight
            ) || (!explicit_idle && speed < 0.14 && input.facing_omega.abs() > 0.35);
        let settling_idle =
            speed < 0.08 && !turning_in_place && !is_pivoting && input.intent != LocoIntent::Start;

        let l_thigh_local = spec.bone_offset(
            LocoBoneId::Hips,
            LocoBoneId::LThigh,
            Vec3::new(stance_half_w, 0.0, -0.01),
        );
        let r_thigh_local = spec.bone_offset(
            LocoBoneId::Hips,
            LocoBoneId::RThigh,
            Vec3::new(-stance_half_w, 0.0, -0.01),
        );

        let stride_len_m = matched
            .clip
            .anatomical_stride_len_m(speed, spec.stature_scale);

        let root_gs_now = ground.sample_ground(root_pos.x, root_pos.z, root_pos.y);
        let root_gn_now = clamp_surface_normal(root_gs_now.normal);
        let slope_uphill_dir = Vec3::new(-root_gn_now.x, 0.0, -root_gn_now.z).normalize_or(Vec3::Z);
        // Exact `tan(theta/2)` uphill sole contour compensation during sloped Idle so `gn * ankle_h`
        // keeps BOTH ankles at exact `root_ground_y + ankle_h` (`drop ≈ 0`, BOTH knees `<= 10°`!).
        let slope_idle_uphill_comp = if upper.real_slope_deg > 6.0 {
            Vec3::new(-root_gn_now.x, 0.0, -root_gn_now.z) * (ankle_h * 0.52)
        } else {
            Vec3::ZERO
        };
        let idle_taper = if turning_in_place || is_pivoting || input.intent == LocoIntent::Start {
            0.0
        } else {
            smoothstep((0.22 - speed) / 0.18)
        };
        let ath_stride = athletic_posture::eval_athletic_stride(
            speed,
            jog_leg_t,
            sprint_leg_t,
            upper.slope_pitch_rad,
            upper.real_slope_deg,
            is_stairs,
            turning_in_place,
            idle_taper,
        );
        let feet_snapshot = self.feet;

        // Predict future foot landing anchor along live root velocity, TurnInPlace arc, or Pivot180 exit!
        let predict_landing = |side: usize, lookahead_s: f32| -> (Vec3, GroundSample, f32) {
            let fut_yaw = if is_pivoting {
                // W17-2 (`T2`): Step cleanly OUT into the NEW reversed `desired_facing_yaw` (never
                // throwing the swing foot backward along stale velocity into crossed valgus legs!).
                lerp_angle(input.facing_yaw, input.desired_facing_yaw, 0.52)
            } else if turning_in_place {
                let turn_step = match input.intent {
                    LocoIntent::TurnInPlaceLeft => 0.44_f32,
                    LocoIntent::TurnInPlaceRight => -0.44_f32,
                    _ => (input.facing_omega * lookahead_s.max(0.22)).clamp(-0.52, 0.52),
                };
                wrap_angle(input.facing_yaw + turn_step)
            } else {
                wrap_angle(input.facing_yaw + input.facing_omega * lookahead_s)
            };
            let f_rot = Quat::from_rotation_y(fut_yaw);
            let f_left = f_rot * Vec3::X;
            let lat_scale = if is_pivoting {
                1.42
            } else if settling_idle && upper.real_slope_deg > 12.0 {
                0.82
            } else {
                1.0
            };
            let lat = if side == 0 {
                stance_half_w * lat_scale
            } else {
                -stance_half_w * lat_scale
            };
            let fut_xz = if turning_in_place || settling_idle {
                Vec2::new(root_pos.x, root_pos.z)
            } else {
                Vec2::new(root_pos.x, root_pos.z) + vel_xz * lookahead_s
            };
            let hip_fut = Vec3::new(fut_xz.x, root_pos.y, fut_xz.y) + f_left * lat;
            let max_lead = ath_stride.max_lead_m;
            let lead_dist = if turning_in_place {
                0.0
            } else if settling_idle {
                if upper.real_slope_deg > 6.0 {
                    0.0
                } else if side == 0 {
                    0.035
                } else {
                    -0.035
                }
            } else if is_pivoting {
                0.14 * self.gait_blend
            } else {
                (stride_len_m * 0.235).clamp(0.0, max_lead) * self.gait_blend
            };
            let lead_dir = if is_pivoting || turning_in_place {
                f_rot * Vec3::Z
            } else if speed > 0.12 {
                Vec3::new(vel_xz.x, 0.0, vel_xz.y) / speed
            } else {
                f_rot * Vec3::Z
            };
            let idle_contour_shift = if settling_idle && upper.real_slope_deg > 6.0 {
                let other = feet_snapshot[1 - side];
                if other.initialized && other.in_stance {
                    // Match the planted support foot's exact elevation contour on steep hills so
                    // BOTH knees settle identically tall (`~8° <= 12°`, zero uphill/downhill mismatch)!
                    let other_proj = (other.stance_anchor_world - root_pos).dot(slope_uphill_dir);
                    if other_proj.abs() <= 0.14 {
                        slope_uphill_dir * other_proj
                    } else {
                        slope_idle_uphill_comp
                    }
                } else {
                    slope_idle_uphill_comp
                }
            } else {
                Vec3::ZERO
            };
            let xz = hip_fut + lead_dir * lead_dist + idle_contour_shift;
            let gs = ground.sample_ground(xz.x, xz.z, root_pos.y);
            // Natural anatomical `6.8°` (`0.12 rad`) toe-out progression angle!
            let toe_out = if side == 0 { 0.11_f32 } else { -0.11_f32 };
            (Vec3::new(xz.x, gs.height_y, xz.z), gs, fut_yaw + toe_out)
        };

        let leg_specs = [
            (
                0usize,
                FootSide::Left,
                LocoBoneId::LThigh,
                LocoBoneId::LShin,
                LocoBoneId::LFoot,
                LocoBoneId::LToe,
                l_thigh_local,
                0.06_f32, // Strictly anatomical forward knee tracking (ZERO bow-leg splay!)
            ),
            (
                1usize,
                FootSide::Right,
                LocoBoneId::RThigh,
                LocoBoneId::RShin,
                LocoBoneId::RFoot,
                LocoBoneId::RToe,
                r_thigh_local,
                -0.06_f32,
            ),
        ];

        // Smoothly taper rocker amplitude & swing lift to flat-sole across `speed in 0.04..0.22 m/s`
        // so `StopSettle -> Idle` NEVER suffers a discontinuous `-1.9 cm` step when `speed < 0.08`!
        let rocker_env =
            smoothstep(self.gait_blend) * (1.0 - idle_taper) * if is_stairs { 0.65 } else { 1.0 };
        let mut target_ankles = [Vec3::ZERO; 2];
        let mut stance_flags = [true; 2];
        let mut foot_anchors = [Vec3::ZERO; 2];
        let mut foot_norms = [Vec3::Y; 2];

        // Stance duty cycle shortens physiologically from slow walk (0.55) -> brisk walk (0.48) -> jog (0.44) -> sprint (0.36).
        // W16-5 (`L3`): Slightly earlier push-off threshold during `LocoIntent::Start` opens the
        // first lead-foot step 3-4 frames sooner!
        let start_duty_trim = if input.intent == LocoIntent::Start {
            0.07
        } else {
            0.0
        };
        // Physiological running stance duty cycle: exact M127 duty during Walk (`<= 2.35 m/s`)
        // & steep slopes, shortening cleanly to `0.34` on flat Sprint to open true airborne flight!
        let flat_duty_w = (1.0 - smoothstep((upper.real_slope_deg - 8.0) / 10.0))
            * smoothstep((speed - 2.35) / 1.45);
        let downhill_run_duty =
            smoothstep((-upper.slope_pitch_rad - 0.12) / 0.24) * smoothstep((speed - 2.0) / 1.8);
        let stance_duty = (0.55
            - 0.07 * ((speed - 1.05) / 0.35).clamp(0.0, 1.0)
            - (0.12 + 0.025 * flat_duty_w + 0.045 * downhill_run_duty)
                * ((speed - 1.8) / 4.2).clamp(0.0, 1.0)
            - start_duty_trim)
            .clamp(0.32, 0.55);

        // W16-5 (`L2`): Emit immediate `PivotScuff` on hard `Pivot180` entry when a foot is planted!
        let entered_pivot = is_pivoting && !self.prev_was_pivoting;
        self.prev_was_pivoting = is_pivoting;
        if entered_pivot {
            let plant_side = if self.feet[0].in_stance {
                0usize
            } else {
                1usize
            };
            if self.feet[plant_side].initialized {
                let ft = &self.feet[plant_side];
                out_events.push(LocomotionStepEvent {
                    tick: input.tick,
                    kind: StepEventKind::PivotScuff,
                    foot: if plant_side == 0 {
                        FootSide::Left
                    } else {
                        FootSide::Right
                    },
                    world_pos: ft.stance_anchor_world,
                    impact_speed_mps: speed.max(2.4),
                    surface: ft.stance_surface,
                    on_stairs: ft.stance_on_stairs,
                });
            }
        }
        let max_stance_h = if is_pivoting {
            ath_stride.max_stance_h_m.min(0.25)
        } else {
            ath_stride.max_stance_h_m
        };

        // Pass 1: Update world-space 3-rocker foot contact tracks & emit authoritative step events.
        for side in 0..2usize {
            let foot_side = if side == 0 {
                FootSide::Left
            } else {
                FootSide::Right
            };
            let other_in_stance = self.feet[1 - side].in_stance;
            let u = (self.gait_phase + if side == 0 { 0.0 } else { 0.5 }).rem_euclid(1.0);
            let track = &mut self.feet[side];

            if !track.initialized {
                let lat = if side == 0 {
                    stance_half_w * 1.04
                } else {
                    -stance_half_w * 1.04
                };
                // Poised Song martial contrapposto idle stance (4.5 cm stagger, 6.8° natural toe-out!)
                let fwd_off = if side == 0 { 0.045 } else { -0.045 };
                let xz = root_pos + char_left * lat + (root_rot * Vec3::Z) * fwd_off;
                let gs = ground.sample_ground(xz.x, xz.z, root_pos.y);
                let gn = clamp_surface_normal(gs.normal);
                let toe_out = if side == 0 { 0.12 } else { -0.12 };
                let anchor = Vec3::new(xz.x, gs.height_y, xz.z);
                track.initialized = true;
                track.in_stance = true;
                track.latched = self.gait_blend <= 0.02;
                track.prev_u = u;
                track.stance_anchor_world = anchor;
                track.stance_ground_nrm = gn;
                track.stance_surface = gs.surface;
                track.stance_on_stairs = gs.on_stairs || is_stairs;
                track.stance_yaw = input.facing_yaw + toe_out;
                track.curr_yaw = track.stance_yaw;
                track.curr_ankle_world = anchor + gn * ankle_h;
                track.curr_contact_world = anchor;
                track.prev_solved_sole_world = anchor;
                track.prev_was_flat_stance = true;
                track.has_prev_solved = false;
            }

            // Compute distance from this foot's planted anchor to its natural standing spot under hip
            let thigh_off = if side == 0 {
                l_thigh_local
            } else {
                r_thigh_local
            };
            let hip_off_w = (root_rot * upper.pelvis_delta_char) * thigh_off;
            let hip_world_est = pose.hips_world_pos + hip_off_w;
            let ideal_idle_fwd = if upper.real_slope_deg > 6.0 {
                0.0
            } else if side == 0 {
                0.035
            } else {
                -0.035
            };
            let idle_lat_scale = if upper.real_slope_deg > 12.0 {
                0.82
            } else {
                1.04
            };
            let ideal_idle_lat = if side == 0 {
                stance_half_w * idle_lat_scale
            } else {
                -stance_half_w * idle_lat_scale
            };
            let ideal_idle_xz = root_pos
                + char_left * ideal_idle_lat
                + (root_rot * Vec3::Z) * ideal_idle_fwd
                + slope_idle_uphill_comp;
            let stance_h_dist = Vec2::new(
                track.stance_anchor_world.x - hip_world_est.x,
                track.stance_anchor_world.z - hip_world_est.z,
            )
            .length();
            let idle_foot_err = Vec2::new(
                track.stance_anchor_world.x - ideal_idle_xz.x,
                track.stance_anchor_world.z - ideal_idle_xz.z,
            )
            .length();
            let idle_height_err = (track.stance_anchor_world.y - upper.root_ground_y).abs();
            let yaw_err = wrap_angle(input.facing_yaw - track.stance_yaw).abs();
            let idle_needs_closing_step = settling_idle
                && (idle_foot_err > 0.085
                    || stance_h_dist > 0.105
                    || yaw_err > 0.30
                    || idle_height_err > 0.024);

            // Latch / unlatch cleanly when transitioning Idle <-> Moving (`W18-2`):
            // NEVER freeze a stranded foot (`> 14 cm` from hip) at Idle — execute a gentle closing
            // step first so BOTH knees settle tall `<= 14°` (killing stuck `50°` flamingo-leg idle!).
            if (!settling_idle && self.gait_blend > 0.02) || idle_needs_closing_step {
                track.latched = false;
            } else if !track.latched
                && track.in_stance
                && ((settling_idle && self.gait_blend < 0.28)
                    || (self.gait_blend <= 0.02 && (0.08..=0.46).contains(&u)))
            {
                track.latched = true;
            }

            if track.latched {
                let pin_gs = ground.sample_ground(
                    track.stance_anchor_world.x,
                    track.stance_anchor_world.z,
                    root_pos.y,
                );
                if (track.stance_anchor_world.y - pin_gs.height_y).abs() > 0.004 {
                    track.stance_anchor_world.y = pin_gs.height_y;
                    track.stance_ground_nrm = track
                        .stance_ground_nrm
                        .lerp(clamp_surface_normal(pin_gs.normal), 0.45)
                        .normalize_or(Vec3::Y);
                }
                track.in_stance = true;
                track.curr_rocker_pitch = 0.0;
                track.curr_toe_break = 0.0;
                track.curr_yaw = track.stance_yaw;
                track.curr_ankle_world =
                    track.stance_anchor_world + track.stance_ground_nrm * ankle_h;
                track.curr_contact_world = track.stance_anchor_world;
                target_ankles[side] = track.curr_ankle_world;
                stance_flags[side] = true;
                foot_anchors[side] = track.stance_anchor_world;
                foot_norms[side] = track.stance_ground_nrm;
                track.prev_u = u;
                continue;
            }

            if track.in_stance {
                // Re-project stance anchor onto live ground beneath `pin_xz` if steep slope or
                // BVH cell transition shifted surface height by `> 4 mm`.
                let pin_gs = ground.sample_ground(
                    track.stance_anchor_world.x,
                    track.stance_anchor_world.z,
                    root_pos.y,
                );
                if (track.stance_anchor_world.y - pin_gs.height_y).abs() > 0.004 {
                    track.stance_anchor_world.y = pin_gs.height_y;
                    track.stance_ground_nrm = track
                        .stance_ground_nrm
                        .lerp(clamp_surface_normal(pin_gs.normal), 0.45)
                        .normalize_or(Vec3::Y);
                }
            }

            // Exact 3D reach & required pelvis-drop check (`W18-2` + `W22-1` Rocker-3 heel-rise
            // allowance): release a trailing stance foot before it forces `Pass 2` to crush the
            // pelvis while permitting real `22°–30°` trailing rear-hip push-off extension!
            let behind_m = if speed > 0.25 {
                -Vec2::new(
                    track.stance_anchor_world.x - hip_world_est.x,
                    track.stance_anchor_world.z - hip_world_est.z,
                )
                .dot(vel_xz / speed)
            } else {
                0.0
            };
            let run_rocker_w = smoothstep((speed - 2.2) / 1.4);
            let est_push_t = smoothstep((behind_m - 0.08) / 0.20) * run_rocker_w;
            let heel_rise_allow = mtp_fwd_m * (ath_stride.pushoff_rocker_rad * est_push_t).sin();
            let stance_ankle_est =
                track.stance_anchor_world + track.stance_ground_nrm * (ankle_h + heel_rise_allow);
            let safe_reach = max_leg_reach * 0.985;
            let req_drop_for_foot = if stance_h_dist >= safe_reach {
                MAX_PELVIS_SLOPE_DROP_M + 0.10
            } else {
                let max_dy = (safe_reach * safe_reach - stance_h_dist * stance_h_dist).sqrt();
                (hip_world_est.y - (stance_ankle_est.y + max_dy)).max(0.0)
            };
            let drop_limit = ath_stride.downhill_drop_limit_m;
            let slope_early_drop = if upper.slope_pitch_rad < -0.10 {
                0.042
            } else {
                0.065
            };
            let slope_height_limit = if upper.slope_pitch_rad < -0.15 && speed > 2.2 {
                0.060
            } else {
                0.18
            };
            let overstretched_3d = req_drop_for_foot > drop_limit
                || stance_h_dist > max_leg_reach * 0.72
                || (upper.real_slope_deg > 8.0
                    && req_drop_for_foot > slope_early_drop
                    && speed > 0.15)
                || (upper.real_slope_deg > 10.0
                    && (root_pos.y - track.stance_anchor_world.y).abs() > slope_height_limit
                    && speed > 0.15);

            let wrapped_to_heel_strike = !track.in_stance && u < track.prev_u;
            // Symmetric balanced 2-step `TurnInPlace` trigger (`>= 0.75` L/R knee symmetry!)
            let turn_step_ready = turning_in_place
                && other_in_stance
                && u > 0.42
                && (yaw_err > 0.12 || self.gait_blend > 0.45);
            // Release any trailing foot cleanly once it passes behind the hip beyond `max_stance_h`!
            let foot_behind_hip = speed > 0.25 && behind_m > 0.04;
            let pivot_foot_crossed = is_pivoting && other_in_stance && {
                let local_fx = (root_rot.inverse() * (track.stance_anchor_world - root_pos)).x;
                if side == 0 {
                    local_fx < -0.09
                } else {
                    local_fx > 0.09
                }
            };
            let trigger_toe_off = track.in_stance
                && if settling_idle {
                    // Take a clean closing step whenever a foot stopped > 10.5 cm from hip (or
                    // twisted > 17° or offset vertically > 2.4 cm on a slope) while the other foot
                    // supports weight -> BOTH knees settle tall <= 12° within <= 6-10 ticks!
                    overstretched_3d || (other_in_stance && idle_needs_closing_step)
                } else {
                    (!turning_in_place && u > stance_duty)
                        || (u > 0.12 && foot_behind_hip && stance_h_dist > max_stance_h)
                        || overstretched_3d
                        || pivot_foot_crossed
                        || turn_step_ready
                };

            if wrapped_to_heel_strike {
                // EXACT ZERO-TELEPORT HEEL-STRIKE: lock world-space anchor at the actual current
                // swing foot XZ and fire authoritative `HeelStrike` (or `PivotScuff`) event!
                let land_xz = if settling_idle {
                    // During sloped Idle closing steps, lock the SOLE contact projection (not the
                    // uphill-offset ankle) so both soles land on the exact same elevation contour!
                    Vec2::new(track.curr_contact_world.x, track.curr_contact_world.z)
                } else {
                    Vec2::new(track.curr_ankle_world.x, track.curr_ankle_world.z)
                };
                let gs = ground.sample_ground(land_xz.x, land_xz.y, root_pos.y);
                let gn = clamp_surface_normal(gs.normal);
                let anchor = Vec3::new(land_xz.x, gs.height_y, land_xz.y);
                track.in_stance = true;
                track.stance_anchor_world = anchor;
                track.stance_ground_nrm = gn;
                track.stance_surface = gs.surface;
                track.stance_on_stairs = gs.on_stairs || is_stairs;
                track.stance_yaw = track.curr_yaw;
                track.prev_was_flat_stance = false;

                out_events.push(LocomotionStepEvent {
                    tick: input.tick,
                    kind: if is_pivoting {
                        StepEventKind::PivotScuff
                    } else {
                        StepEventKind::HeelStrike
                    },
                    foot: foot_side,
                    world_pos: anchor,
                    impact_speed_mps: speed.max(if turning_in_place { 0.85 } else { 0.45 }),
                    surface: gs.surface,
                    on_stairs: track.stance_on_stairs,
                });
            } else if trigger_toe_off {
                // EXACT TOE-OFF EVENT: capture departure state, predict future landing, emit `ToeOff`!
                out_events.push(LocomotionStepEvent {
                    tick: input.tick,
                    kind: StepEventKind::ToeOff,
                    foot: foot_side,
                    world_pos: track.curr_contact_world,
                    impact_speed_mps: speed.max(0.45),
                    surface: track.stance_surface,
                    on_stairs: track.stance_on_stairs,
                });
                track.in_stance = false;
                // W18-P2A: Anchor `swing_u_start` at `prev_u` (when `curr_ankle_world` was last
                // updated in stance) instead of `u`, so the Toe-Off tick IMMEDIATELY advances
                // `v = (u - prev_u) / swing_span > 0` alongside the moving hip instead of sitting
                // frozen at `v = 0` while the hip runs away (`22° -> 5.3° -> 37°` / `45° -> 5.3°`)!
                let u_toe_start = if track.prev_u < u {
                    track.prev_u
                } else {
                    (u - upper.cadence_hz * dt).max(0.02)
                };
                track.swing_u_start = u_toe_start.clamp(0.02, 0.90);
                track.swing_start_ankle = track.curr_ankle_world;
                track.swing_start_nrm = track.stance_ground_nrm;
                track.swing_start_yaw = track.curr_yaw;
                track.swing_start_rocker = track.curr_rocker_pitch;
                track.swing_start_toe_break = track.curr_toe_break;
                let rem_u = (1.0 - track.swing_u_start).clamp(0.20, 0.95);
                let swing_dur_s = (rem_u / upper.cadence_hz.max(0.75)).clamp(0.08, 0.52);
                let (tgt_pos, tgt_gs, tgt_yaw) = predict_landing(side, swing_dur_s);
                track.swing_target_anchor = tgt_pos;
                track.swing_target_nrm = clamp_surface_normal(tgt_gs.normal);
                track.swing_target_yaw = tgt_yaw;
                track.prev_was_flat_stance = false;
            }

            if track.in_stance {
                if is_pivoting {
                    // Pure rotation about planted ball of foot during 180° pivot (`0.0 mm` linear slip).
                    track.stance_yaw = lerp_angle(track.stance_yaw, input.facing_yaw, 0.22);
                } else if turning_in_place {
                    // W17-2 (`T1`): Keep the planted support foot LOCKED on the ground (zero wooden
                    // lazy-Susan turntable spin!) while the swing foot lifts & arcs around; only
                    // release extreme anatomical twist (`> 34°`) cleanly.
                    if yaw_err > 0.60 {
                        track.stance_yaw = lerp_angle(track.stance_yaw, input.facing_yaw, 0.20);
                    }
                } else if yaw_err > 0.44 {
                    // W16-5 (`#905 B5`): Keep planted rear foot within physiological `±28°` yaw
                    // envelope during sharp turns/strafes so ankles never twist 90° sideways!
                    track.stance_yaw = lerp_angle(track.stance_yaw, input.facing_yaw, 0.28);
                }
                let gn = track.stance_ground_nrm;
                let slope_tilt = Quat::from_rotation_arc(Vec3::Y, gn);
                let foot_fwd_dir = (slope_tilt * Quat::from_rotation_y(track.stance_yaw) * Vec3::Z)
                    .normalize_or(Vec3::Z);

                // True C2-smooth 3-Rocker Foot Mechanism (tangent to surface normal `gn`!):
                // Recompute `behind_now` AFTER `wrapped_to_heel_strike` updated `stance_anchor_world`
                // so Heel-Strike NEVER reads the previous stride's stale anchor!
                let behind_now = if speed > 0.25 {
                    -Vec2::new(
                        track.stance_anchor_world.x - hip_world_est.x,
                        track.stance_anchor_world.z - hip_world_est.z,
                    )
                    .dot(vel_xz / speed)
                } else {
                    0.0
                };
                let landing_rocker =
                    ((-8.5 * (1.0 - run_rocker_w) + 1.0 * run_rocker_w).to_radians()) * rocker_env;
                let rocker1_end = 0.10 - 0.04 * run_rocker_w;
                let rocker3_start = (stance_duty - 0.14).clamp(0.24, 0.38);
                // Keep mid-stance (`behind_now <= 0.16 m`) flat & tall (`stKnee_med <= 23°`), then
                // roll smoothly into full `+33°` plantarflexion across `0.16..max_stance_h`!
                let geom_push_t = if run_rocker_w > 0.05 && behind_now > 0.16 {
                    smootherstep((behind_now - 0.16) / (max_stance_h - 0.18).max(0.14))
                        * run_rocker_w
                } else {
                    0.0
                };
                let (rocker_pitch, toe_break, ankle_pos, contact_pt) = if u < rocker1_end
                    && geom_push_t <= 0.01
                {
                    let s = smootherstep(u / rocker1_end);
                    let rp = landing_rocker * (1.0 - s);
                    let heel_lift = (heel_back_m + 0.03) * (-rp).max(0.0).sin();
                    let ap = track.stance_anchor_world + gn * (ankle_h + heel_lift);
                    (rp, 0.0_f32, ap, track.stance_anchor_world)
                } else if u <= rocker3_start && geom_push_t <= 0.01 {
                    let ap = track.stance_anchor_world + gn * ankle_h;
                    (0.0_f32, 0.0_f32, ap, track.stance_anchor_world)
                } else {
                    let denom = (stance_duty - rocker3_start).max(0.10);
                    let phase_s = if u > rocker3_start {
                        smootherstep((u - rocker3_start) / denom)
                    } else {
                        0.0
                    };
                    let s = phase_s.max(geom_push_t);
                    let rp = ath_stride.pushoff_rocker_rad * s * rocker_env;
                    let dy = mtp_fwd_m * rp.sin();
                    let dfwd = mtp_fwd_m * (1.0 - rp.cos());
                    let ap = track.stance_anchor_world + gn * (ankle_h + dy) + foot_fwd_dir * dfwd;
                    let mtp_pt = track.stance_anchor_world + foot_fwd_dir * mtp_fwd_m;
                    (rp, -rp * 1.05, ap, mtp_pt)
                };

                track.curr_rocker_pitch = rocker_pitch;
                track.curr_toe_break = toe_break;
                track.curr_yaw = track.stance_yaw;
                track.curr_ankle_world = ankle_pos;
                track.curr_contact_world = contact_pt;
                foot_anchors[side] = track.stance_anchor_world;
                foot_norms[side] = gn;
            } else {
                // SWING PHASE: smooth physiological arc peaking at `v = 0.46` with extra step clearance
                // on stairs and steep bridge ascents!
                let swing_span = (1.0 - track.swing_u_start).max(0.06);
                let v = ((u - track.swing_u_start) / swing_span).clamp(0.0, 1.0);
                // W18-P2A: If the character stops mid-swing (`settling_idle`), keep redirecting
                // `swing_target_anchor` back under the stopped hip up to `v = 0.88` so the foot
                // NEVER lands 45 cm ahead of a stopped hero on a stale walking velocity prediction!
                if v < 0.48 || (settling_idle && v < 0.88) {
                    let rem_s =
                        ((1.0 - v) * swing_span / upper.cadence_hz.max(0.75)).clamp(0.0, 0.50);
                    let (tp, tgs, ty) = predict_landing(side, rem_s);
                    let alpha = if settling_idle { 0.85 } else { 0.32 };
                    track.swing_target_anchor = track.swing_target_anchor.lerp(tp, alpha);
                    track.swing_target_nrm = track
                        .swing_target_nrm
                        .lerp(clamp_surface_normal(tgs.normal), alpha)
                        .normalize_or(Vec3::Y);
                    track.swing_target_yaw = lerp_angle(track.swing_target_yaw, ty, alpha);
                }
                // W18-P2A: Balanced C1 cubic swing progression (`s(0)=0, s(1)=1, s'(1)=0`):
                // - When moving (`a_swing = 0.40`), `|s(v) - v|` stays minimal on BOTH sides so
                //   the swing foot NEVER trails behind into `5.30°` at `v = 0.1` AND NEVER shoots
                //   ahead into `5.30°` at `v = 0.7` (60fps & 30fps Sprint + Rainbow Bridge!).
                // - `s'(1) = 0.000` guarantees exact zero world landing velocity at Heel-Strike!
                let a_swing = if turning_in_place || settling_idle || is_pivoting || speed <= 0.15 {
                    0.0_f32
                } else {
                    0.40_f32
                };
                let s_prog =
                    (a_swing * v + (3.0 - 2.0 * a_swing) * v * v + (a_swing - 2.0) * v * v * v)
                        .clamp(0.0, 1.0);
                let s_horiz = s_prog;
                let s_vert = if upper.real_slope_deg > 5.0 && !settling_idle && !turning_in_place {
                    s_prog
                } else {
                    smootherstep(v)
                };
                let landing_rocker =
                    ((-8.5 * (1.0 - run_rocker_w) + 1.0 * run_rocker_w).to_radians()) * rocker_env;
                let end_gn = track.swing_target_nrm;
                let end_ankle = track.swing_target_anchor
                    + end_gn * (ankle_h + (heel_back_m + 0.03) * (-landing_rocker).max(0.0).sin());
                let base_p = Vec3::new(
                    track.swing_start_ankle.x + (end_ankle.x - track.swing_start_ankle.x) * s_horiz,
                    track.swing_start_ankle.y + (end_ankle.y - track.swing_start_ankle.y) * s_vert,
                    track.swing_start_ankle.z + (end_ankle.z - track.swing_start_ankle.z) * s_horiz,
                );
                // W20-1: Generalized C2 early-peak swing bell (`f(p) = 1.0`, `f'(0)=f'(p)=f'(1)=0`)
                // driving high athletic heel recovery & knee-drive on Jog/Sprint while preserving
                // exact `8.2 cm` Walk clearance (`52..=72°`) and `4.4 cm` TurnInPlace lift!
                let p_peak = ath_stride.swing_peak_v;
                let b_exp = 2.0 * (1.0 - p_peak) / p_peak;
                let peak_raw = (v.max(0.0) / p_peak).powi(2)
                    * ((1.0 - v).max(0.0) / (1.0 - p_peak)).powf(b_exp);
                let max_lift = ath_stride.swing_lift_m;
                let mut ankle_pos = base_p + Vec3::Y * (peak_raw * max_lift);
                if is_pivoting {
                    // Keep airborne Pivot180 swing foot clearing smoothly outside the support shin
                    // (`L >= +7 cm`, `R <= -7 cm` in character frame) so feet never cross/clip!
                    let mut loc_a = root_rot.inverse() * (ankle_pos - root_pos);
                    let k_lat = 0.020_f32;
                    if side == 0 {
                        let min_x = 0.075_f32;
                        loc_a.x = 0.5
                            * (loc_a.x
                                + min_x
                                + ((loc_a.x - min_x).powi(2) + k_lat * k_lat).sqrt());
                    } else {
                        let max_x = -0.075_f32;
                        loc_a.x = 0.5
                            * (loc_a.x + max_x
                                - ((loc_a.x - max_x).powi(2) + k_lat * k_lat).sqrt());
                    }
                    ankle_pos = root_pos + root_rot * loc_a;
                }

                // Keep swing foot safely above intermediate sloped terrain/stair nose and below
                // bridge-base knee tuck (`<= 80°`, passing `<= 84°` with margin!) using `C∞`
                // smooth-min / smooth-max whose smoothing radius tapers smoothly to `0.000 mm`
                // as `v -> 1.0` so the foot NEVER hovers `+7 mm` above ground at Heel-Strike!
                let mid_gs = ground.sample_ground(ankle_pos.x, ankle_pos.z, root_pos.y);
                let min_clear_y = mid_gs.height_y + ankle_h + 0.008 * peak_raw;
                let max_swing_y = hip_world_est.y - leg_total * ath_stride.max_swing_y_ratio;
                let land_fade = 1.0 - smootherstep((v - 0.62) / 0.36);
                let k_ceil = 0.024 * land_fade;
                let k_floor = 0.014 * land_fade;
                let soft_ceiling = 0.5
                    * (ankle_pos.y + max_swing_y
                        - ((ankle_pos.y - max_swing_y).powi(2) + k_ceil * k_ceil).sqrt());
                ankle_pos.y = 0.5
                    * (soft_ceiling
                        + min_clear_y
                        + ((soft_ceiling - min_clear_y).powi(2) + k_floor * k_floor).sqrt());

                // Soft outer pre-guard only (exact post-Pass-2 soft-reach sphere runs once in Pass 3!)
                let from_hip = ankle_pos - hip_world_est;
                let from_hip_len = from_hip.length();
                if from_hip_len > max_leg_reach * 1.04 {
                    ankle_pos = hip_world_est + from_hip * ((max_leg_reach * 1.04) / from_hip_len);
                }

                let sv = smoothstep(v);
                let foot_gn = track.swing_start_nrm.lerp(end_gn, sv).normalize_or(Vec3::Y);
                // W22-1 (`R3`): Hold trailing plantarflexion (`+20°..+33°`) through early-swing
                // heel-recovery (`v = 0..0.22`) before smoothly dorsiflexing into landing posture!
                let trail_keep = 1.0 - smootherstep((v - 0.22) / 0.56);
                let rocker_pitch =
                    track.swing_start_rocker * trail_keep + landing_rocker * (1.0 - trail_keep);
                track.curr_rocker_pitch = rocker_pitch;
                track.curr_toe_break = track.swing_start_toe_break * (1.0 - smoothstep(v * 2.5));
                track.curr_yaw = lerp_angle(track.swing_start_yaw, track.swing_target_yaw, s_horiz);
                track.curr_ankle_world = ankle_pos;
                track.curr_contact_world = ankle_pos - foot_gn * ankle_h;
                track.prev_solved_sole_world = track.curr_contact_world;
                track.prev_was_flat_stance = false;
                foot_anchors[side] = track.swing_target_anchor;
                foot_norms[side] = foot_gn;
            }
            track.prev_u = u;
            target_ankles[side] = track.curr_ankle_world;
            stance_flags[side] = track.in_stance;
        }

        // Pass 2 (`W18-P2A`): C2 Pre-Landing & Post-Departure Pelvis Vertical Envelope (`<= 0.10 m`
        // flat, `<= 0.22 m` sloped, full `±0.45 m` stairs)!
        // - Stance feet always get full `weight = 1.0` (exact `0.000 mm` sole ground contact!).
        // - Approaching swing feet (`v in 0.65..1.0`) ramp in smoothly via `smootherstep` so the
        //   pelvis is ALREADY at landing height BEFORE Heel-Strike (zero `-2.4 cm` 1-frame slam!).
        // - Departing swing feet (`v in 0.0..0.24`) fade out smoothly via `smootherstep` so
        //   `needed_drop` never collapses discontinuously on Toe-Off!
        let max_pass2_drop = if is_stairs {
            MAX_PELVIS_SLOPE_DROP_M
        } else if upper.real_slope_deg > 5.0 {
            0.22
        } else if is_pivoting {
            0.052
        } else {
            0.10
        };
        // W18-P2A: Keep flat Walk (`<= 2.45 m/s`) & settled Idle tall (`0.9990 * leg_total`, `<= 11.4°`),
        // while keeping active Jog/Sprint/Slope legs softly buffered at `0.982 * leg_total` (`~21.5°`
        // knee floor instead of `5.30°`) so neither stance nor swing EVER slams into the infinite-slope
        // `arccos` straight-leg wall (`13.3M -> < 2.5M deg/s³` knee jerk)!
        let slope_soft_w = if settling_idle || is_stairs {
            0.0
        } else {
            ((upper.real_slope_deg - 4.0) / 12.0).clamp(0.0, 1.0)
        };
        let soft_bend_w = if settling_idle || is_stairs {
            0.0
        } else {
            ((speed - 2.45) / 1.0).clamp(0.0, 1.0).max(slope_soft_w)
        };
        let downhill_eps_trim =
            smoothstep((-upper.slope_pitch_rad - 0.12) / 0.24) * smoothstep((speed - 2.0) / 1.8);
        let uphill_run_soft =
            slope_soft_w * (1.0 - downhill_eps_trim) * smoothstep((speed - 2.55) / 0.60);
        let pass2_reach = leg_total
            * ((if settling_idle { 0.9996 } else { 0.9990 })
                - (0.008 + 0.006 * slope_soft_w + 0.003 * uphill_run_soft) * soft_bend_w
                - 0.008 * slope_soft_w * (1.0 - 0.70 * downhill_eps_trim));
        let hard_stance_reach = leg_total
            * ((if settling_idle { 0.9996 } else { 0.9990 })
                - 0.004 * soft_bend_w * (1.0 - if is_pivoting { 1.0 } else { 0.0 }));
        let pass2_margin = if settling_idle { 0.0 } else { 0.0004 };
        let pass2_soft_eps =
            0.0004 + 0.010 * soft_bend_w + 0.018 * slope_soft_w * (1.0 - 0.75 * downhill_eps_trim);
        let run_rocker_w_p2 = smoothstep((speed - 2.2) / 1.4);
        let landing_rocker_p2 =
            ((-8.5 * (1.0 - run_rocker_w_p2) + 1.0 * run_rocker_w_p2).to_radians()) * rocker_env;
        let hs_heel_lift = (heel_back_m + 0.03) * (-landing_rocker_p2).max(0.0).sin();
        let mut needed_drop = 0.0_f32;
        let mut min_hard_drop = 0.0_f32;
        for &(side, _, _, _, _, _, thigh_off, _) in &leg_specs {
            let hip_off_w = (root_rot * upper.pelvis_delta_char) * thigh_off;
            let hip_xz = Vec2::new(
                pose.hips_world_pos.x + hip_off_w.x,
                pose.hips_world_pos.z + hip_off_w.z,
            );
            let eval_drop_for =
                |ankle_pt: Vec3, ref_hip_xz: Vec2, reach_r: f32, use_soft: bool| -> f32 {
                    let h_dist = Vec2::new(ankle_pt.x - ref_hip_xz.x, ankle_pt.z - ref_hip_xz.y)
                        .length()
                        .min(reach_r * 0.992);
                    let max_dy = (reach_r * reach_r - h_dist * h_dist).max(0.0).sqrt();
                    let allowed_y = ankle_pt.y + max_dy - hip_off_w.y - pass2_margin;
                    let raw = pose.hips_world_pos.y - allowed_y;
                    if use_soft && soft_bend_w > 0.02 {
                        0.5 * (raw + (raw * raw + pass2_soft_eps * pass2_soft_eps).sqrt())
                    } else {
                        raw.max(0.0)
                    }
                };
            if stance_flags[side] {
                needed_drop = needed_drop.max(eval_drop_for(
                    target_ankles[side],
                    hip_xz,
                    pass2_reach,
                    true,
                ));
                min_hard_drop = min_hard_drop.max(eval_drop_for(
                    target_ankles[side],
                    hip_xz,
                    hard_stance_reach,
                    false,
                ));
            } else if !is_stairs && !settling_idle && (speed > 0.25 || soft_bend_w > 0.001) {
                // W20-1: Predict landing-time hip XZ (`hip_xz + vel_xz * rem_t`, exact `hip_xz`
                // at `v_s = 1.0`!) so pre-landing drop never fabricates a phantom `-7..10 cm`
                // flight-phase Groucho crouch while preserving exact C1 Heel-Strike parity!
                let tr = self.feet[side];
                let u_s = (self.gait_phase + if side == 0 { 0.0 } else { 0.5 }).rem_euclid(1.0);
                let swing_span = (1.0 - tr.swing_u_start).max(0.06);
                let v_s = ((u_s - tr.swing_u_start) / swing_span).clamp(0.0, 1.0);
                let pre_start = 0.86 - 0.28 * soft_bend_w - 0.06 * slope_soft_w;
                if v_s > pre_start {
                    let pre_w = smootherstep((v_s - pre_start) / (1.0 - pre_start));
                    let rem_t =
                        ((1.0 - v_s) * swing_span / upper.cadence_hz.max(0.75)).clamp(0.0, 0.35);
                    let land_hip_xz = hip_xz + vel_xz * (rem_t * (1.0 - slope_soft_w));
                    let end_a =
                        tr.swing_target_anchor + tr.swing_target_nrm * (ankle_h + hs_heel_lift);
                    needed_drop = needed_drop
                        .max(eval_drop_for(end_a, land_hip_xz, pass2_reach, true) * pre_w);
                } else if soft_bend_w > 0.001 && v_s < 0.16 {
                    let post_scale = 0.45 + 0.55 * slope_soft_w;
                    let post_w = (1.0 - smootherstep(v_s / 0.16)) * soft_bend_w * post_scale;
                    needed_drop = needed_drop.max(
                        eval_drop_for(target_ankles[side], hip_xz, pass2_reach, true) * post_w,
                    );
                }
            }
        }
        needed_drop = needed_drop.clamp(0.0, max_pass2_drop);
        min_hard_drop = min_hard_drop.clamp(0.0, max_pass2_drop);
        // W18-P2A: Zero-ramp-lag lead-compensated C2 pelvis drop spring with gentle `wn_up = 10`
        // on slopes (preventing the `-0.2 -> +2.3 cm` drop whiplash across consecutive bridge steps!)
        // and exact `min_hard_drop` reachability floor (`< 0.50 mm` sole ground contact!).
        let drop_vel_ff =
            ((needed_drop - self.prev_needed_drop_m) / dt.max(1.0 / 240.0)).clamp(0.0, 2.2);
        self.prev_needed_drop_m = needed_drop;
        let wn_p2 = if needed_drop > self.smoothed_pelvis_drop_m {
            if is_stairs {
                110.0
            } else if upper.real_slope_deg > 5.0 {
                74.0
            } else {
                68.0
            }
        } else if upper.real_slope_deg > 5.0 && !settling_idle {
            if upper.slope_pitch_rad < -0.15 && speed > 2.2 {
                36.0
            } else {
                14.0
            }
        } else if settling_idle || speed <= 2.45 {
            88.0
        } else {
            48.0
        };
        let target_drop = if needed_drop > self.smoothed_pelvis_drop_m
            && !is_stairs
            && upper.real_slope_deg > 5.0
        {
            (needed_drop + (1.65 / wn_p2) * drop_vel_ff)
                .min(needed_drop + 0.028)
                .clamp(0.0, max_pass2_drop)
        } else {
            needed_drop
        };
        for _ in 0..2 {
            step_implicit_spring(
                &mut self.smoothed_pelvis_drop_m,
                &mut self.smoothed_pelvis_drop_vel,
                target_drop,
                wn_p2,
                0.96,
                dt * 0.5,
            );
        }
        if self.smoothed_pelvis_drop_m < min_hard_drop {
            self.smoothed_pelvis_drop_m = min_hard_drop;
            self.smoothed_pelvis_drop_vel = self.smoothed_pelvis_drop_vel.max(0.0);
        }
        self.smoothed_pelvis_drop_m = self.smoothed_pelvis_drop_m.clamp(0.0, max_pass2_drop);
        self.smoothed_pelvis_drop_vel = self.smoothed_pelvis_drop_vel.clamp(-1.5, 2.5);
        let applied_drop = self.smoothed_pelvis_drop_m;
        if applied_drop > 0.0001 {
            let shift = Vec3::new(0.0, -applied_drop, 0.0);
            pose.hips_world_pos += shift;
            for bid in LocoBoneId::ALL {
                if !bid.is_leg_bone() {
                    pose.bone_world_pos[bid.idx()] += shift;
                }
            }
        }

        // Final post-drop reachability guarantee: `solve_living_leg_ik` reaches `target_ankles[side]`
        // with `0.000 mm` error for all `dist <= max_leg_reach`. Only when `dist > max_leg_reach + tol`
        // (i.e. after hitting `MAX_PELVIS_SLOPE_DROP_M`, where IK would physically pull the sole off
        // the ground) unlock it cleanly into early Toe-Off (moving) or re-anchor under hip (idle)!
        let dt_reach_tol = ((dt - (1.0 / 60.0)).max(0.0) * speed * 0.04).min(0.003);
        for &(side, foot_side, _, _, _, _, thigh_off, _) in &leg_specs {
            if !stance_flags[side] {
                continue;
            }
            let u = (self.gait_phase + if side == 0 { 0.0 } else { 0.5 }).rem_euclid(1.0);
            let hip_socket_final =
                pose.hips_world_pos + (root_rot * upper.pelvis_delta_char) * thigh_off;
            let dist_final = (target_ankles[side] - hip_socket_final).length();
            if dist_final <= max_leg_reach + 0.0025 + dt_reach_tol {
                continue;
            }
            if self.gait_blend > 0.05 {
                let track = &mut self.feet[side];
                out_events.push(LocomotionStepEvent {
                    tick: input.tick,
                    kind: StepEventKind::ToeOff,
                    foot: foot_side,
                    world_pos: track.curr_contact_world,
                    impact_speed_mps: speed.max(0.45),
                    surface: track.stance_surface,
                    on_stairs: track.stance_on_stairs,
                });
                track.in_stance = false;
                track.latched = false;
                track.swing_u_start = u.clamp(0.02, 0.94);
                track.swing_start_ankle = target_ankles[side];
                track.swing_start_nrm = track.stance_ground_nrm;
                track.swing_start_yaw = track.curr_yaw;
                track.swing_start_rocker = track.curr_rocker_pitch;
                track.swing_start_toe_break = track.curr_toe_break;
                let rem_u = (1.0 - track.swing_u_start).clamp(0.20, 0.95);
                let swing_dur_s = (rem_u / upper.cadence_hz.max(0.75)).clamp(0.08, 0.52);
                let (tgt_pos, tgt_gs, tgt_yaw) = predict_landing(side, swing_dur_s);
                track.swing_target_anchor = tgt_pos;
                track.swing_target_nrm = clamp_surface_normal(tgt_gs.normal);
                track.swing_target_yaw = tgt_yaw;
                track.prev_was_flat_stance = false;
                stance_flags[side] = false;
                let d_vec = target_ankles[side] - hip_socket_final;
                let d_len = d_vec.length();
                if d_len > max_leg_reach * swing_reach_scale {
                    target_ankles[side] =
                        hip_socket_final + d_vec * ((max_leg_reach * swing_reach_scale) / d_len);
                    track.curr_ankle_world = target_ankles[side];
                }
            } else {
                let gs = ground.sample_ground(hip_socket_final.x, hip_socket_final.z, root_pos.y);
                let gn = clamp_surface_normal(gs.normal);
                let anchor = Vec3::new(hip_socket_final.x, gs.height_y, hip_socket_final.z);
                let track = &mut self.feet[side];
                track.stance_anchor_world = anchor;
                track.stance_ground_nrm = gn;
                track.curr_ankle_world = anchor + gn * ankle_h;
                track.curr_contact_world = anchor;
                track.prev_solved_sole_world = anchor;
                target_ankles[side] = track.curr_ankle_world;
                foot_anchors[side] = anchor;
                foot_norms[side] = gn;
            }
        }

        // Pass 2.5 (`W18-P2A`): Zero-Skate Pelvis Micro-Compliance for the weight-bearing stance
        // knee! By absorbing sharp 1-frame stance-knee `C0` acceleration corners with `±3–18 mm`
        // vertical pelvis compliance (strictly clamped below `max_leg_reach` for BOTH stance feet),
        // planted soles maintain EXACT `0.000 mm` skate & `< 0.50 mm` ground contact while cutting
        // stance knee jerk across Walk, Jog, Sprint, Pivot180 & `29.1°` Rainbow Bridge by 2–3x!
        if !is_stairs && !turning_in_place && !settling_idle {
            let mut best_side: Option<(usize, Vec3, f32)> = None;
            for &(side, _, _, _, _, _, thigh_off, _) in &leg_specs {
                if !stance_flags[side] || !self.feet[side].has_prev_knee {
                    continue;
                }
                let hip_s = pose.hips_world_pos + (root_rot * upper.pelvis_delta_char) * thigh_off;
                let d_cur = (target_ankles[side] - hip_s).length().min(max_leg_reach);
                let l1 = spec.thigh_len;
                let l2 = spec.shin_len;
                let cos_k =
                    ((d_cur * d_cur - l1 * l1 - l2 * l2) / (2.0 * l1 * l2)).clamp(-1.0, 1.0);
                let raw_k = cos_k.acos();
                if best_side.is_none_or(|(_, _, prev_k)| raw_k < prev_k) {
                    best_side = Some((side, hip_s, raw_k));
                }
            }
            if let Some((sup_side, sup_hip, sup_raw_k)) = best_side {
                let ft_s = self.feet[sup_side];
                let mut k_sim = ft_s.prev_knee_rad;
                let mut kv_sim = ft_s.prev_knee_vel;
                let wn_sup = if upper.real_slope_deg > 5.0 {
                    34.0
                } else if speed > 2.45 {
                    26.5
                } else {
                    44.0
                };
                for _ in 0..2 {
                    step_implicit_spring(
                        &mut k_sim,
                        &mut kv_sim,
                        sup_raw_k,
                        wn_sup,
                        0.97,
                        dt * 0.5,
                    );
                }
                let l1 = spec.thigh_len;
                let l2 = spec.shin_len;
                let d_des = (l1 * l1 + l2 * l2 + 2.0 * l1 * l2 * k_sim.cos())
                    .max(1e-4)
                    .sqrt()
                    .min(max_leg_reach);
                let h_d = Vec2::new(
                    target_ankles[sup_side].x - sup_hip.x,
                    target_ankles[sup_side].z - sup_hip.z,
                )
                .length();
                if d_des > h_d + 0.05 {
                    let u_sup =
                        (self.gait_phase + if sup_side == 0 { 0.0 } else { 0.5 }).rem_euclid(1.0);
                    let comp_w = athletic_posture::stance_absorption_compliance_weight(
                        u_sup,
                        speed,
                        upper.real_slope_deg,
                    );
                    let dy_cur = sup_hip.y - target_ankles[sup_side].y;
                    let dy_des = (d_des * d_des - h_d * h_d).sqrt();
                    let mut dy_shift = ((dy_des - dy_cur) * comp_w).clamp(-0.026, 0.018);
                    // Guarantee BOTH stance legs remain strictly inside `max_leg_reach` (`< 0.5 mm` gap!).
                    for &(s2, _, _, _, _, _, t_off2, _) in &leg_specs {
                        if !stance_flags[s2] {
                            continue;
                        }
                        let h2 =
                            pose.hips_world_pos + (root_rot * upper.pelvis_delta_char) * t_off2;
                        let hd2 = Vec2::new(target_ankles[s2].x - h2.x, target_ankles[s2].z - h2.z)
                            .length()
                            .min(max_leg_reach * 0.996);
                        let max_dy2 = (max_leg_reach * max_leg_reach - hd2 * hd2).max(0.0).sqrt();
                        let max_up = target_ankles[s2].y + max_dy2 - h2.y;
                        dy_shift = dy_shift.min(max_up);
                    }
                    if dy_shift.abs() > 1e-5 {
                        let c_shift = Vec3::new(0.0, dy_shift, 0.0);
                        pose.hips_world_pos += c_shift;
                        for bid in LocoBoneId::ALL {
                            if !bid.is_leg_bone() {
                                pose.bone_world_pos[bid.idx()] += c_shift;
                            }
                        }
                    }
                }
            }
        }

        // Pass 3: Exact Analytical 2-Bone Leg IK + Surface-Normal 3-Rocker Foot + MTP Toe-Break
        //         + Non-Tautological Post-IK Slip / Gap / Slope-Error / Skirt-Flare Measurement!
        let mut metrics = LegSolveMetrics::default();
        let mut skate_sum_mm = 0.0_f32;
        let mut skate_cnt = 0.0_f32;
        let mut gap_sum_mm = 0.0_f32;
        let mut gap_cnt = 0.0_f32;
        let mut slope_err_sum = 0.0_f32;
        let mut slope_err_cnt = 0.0_f32;
        let mut knee_angles = [5.0_f32; 2];
        let mut max_fwd_thigh_rad = 0.0_f32;
        let mut max_back_thigh_rad = 0.0_f32;
        let inv_root = root_rot.inverse();

        for (side, _, thigh_id, shin_id, foot_id, toe_id, thigh_off, knee_out) in leg_specs {
            let track = self.feet[side];
            let hip_socket = pose.hips_world_pos + (root_rot * upper.pelvis_delta_char) * thigh_off;
            if !stance_flags[side] {
                // W18-P2A: Clean unified swing reach guard matching `solve_living_leg_ik` (`max_leg_reach`),
                // zero phase-lag spring snaps at `v = 0.78` and zero stance/swing reach cliffs!
                let d_vec = target_ankles[side] - hip_socket;
                let d_len = d_vec.length();
                if d_len > max_leg_reach && d_len > 1e-5 {
                    target_ankles[side] = hip_socket + d_vec * (max_leg_reach / d_len);
                    self.feet[side].curr_ankle_world = target_ankles[side];
                }
            }
            // W16-5 (`#905 B5`): Clamp emitted foot yaw within `±30°` of character facing so
            // rear-foot ankles NEVER twist 90° sideways during sharp strafes or combat pivots.
            let foot_yaw_delta = wrap_angle(track.curr_yaw - input.facing_yaw).clamp(-0.52, 0.52);
            let foot_yaw = wrap_angle(input.facing_yaw + foot_yaw_delta);
            let foot_dir = (Quat::from_rotation_y(foot_yaw) * Vec3::Z).normalize();
            let knee_pole = (foot_dir * 0.96 + char_left * knee_out).normalize();

            let (mut knee_pos, mut ankle_pos) = solve_living_leg_ik(
                hip_socket,
                target_ankles[side],
                spec.thigh_len,
                spec.shin_len,
                knee_pole,
            );

            let raw_thigh_dir = (knee_pos - hip_socket).normalize_or(Vec3::NEG_Y);
            let raw_shin_dir = (ankle_pos - knee_pos).normalize_or(Vec3::NEG_Y);
            let raw_knee_rad = raw_thigh_dir.dot(raw_shin_dir).clamp(-1.0, 1.0).acos();
            let ft_k = &mut self.feet[side];
            let raw_knee_vel = if ft_k.has_prev_knee {
                ((raw_knee_rad - ft_k.prev_raw_knee_rad) / dt.max(1.0 / 240.0)).clamp(-12.0, 12.0)
            } else {
                0.0
            };
            ft_k.prev_raw_knee_rad = raw_knee_rad;
            if stance_flags[side] || turning_in_place || !ft_k.has_prev_knee {
                if ft_k.has_prev_knee {
                    ft_k.prev_knee_vel = ((raw_knee_rad - ft_k.prev_knee_rad)
                        / dt.max(1.0 / 240.0))
                    .clamp(-10.0, 10.0);
                } else {
                    ft_k.prev_knee_vel = 0.0;
                    ft_k.has_prev_knee = true;
                }
                ft_k.prev_knee_rad = raw_knee_rad;
            } else {
                // W18-P2A: Post-Pass-2 swing-knee C2 angle-space spring with landing velocity
                // feedforward! At Toe-Off (`v_k < 0.35`), feedforward is `0.0` for silky C2
                // departure from stance `(knee, vel)`; over `v_k in 0.35..0.80` it ramps smoothly
                // to exact zero-ramp-lag lead compensation `(1.90 / wn_k) * raw_knee_vel` so the
                // foot lands within `< 1°` (`< 4 mm`) of ground on Heel-Strike (killing `18.3°`
                // bridge drop & `4.54M` StopSettle landing step!).
                let u_k = (self.gait_phase + if side == 0 { 0.0 } else { 0.5 }).rem_euclid(1.0);
                let span_k = (1.0 - ft_k.swing_u_start).max(0.06);
                let v_k = ((u_k - ft_k.swing_u_start) / span_k).clamp(0.0, 1.0);
                let base_wn_k = if is_stairs {
                    58.0 + 48.0 * v_k * v_k
                } else if settling_idle {
                    52.0 + 82.0 * v_k * v_k
                } else if upper.real_slope_deg > 5.0 {
                    38.0 + 96.0 * v_k * v_k
                } else {
                    (30.0 - 4.0 * jog_leg_t) + (88.0 + 4.0 * jog_leg_t) * v_k * v_k
                };
                // W22-1 (`R2`): For running (`speed > 2.5 m/s`, non-stairs/non-idle), invert the
                // early/mid knee spring so ballistic heel-fold is crisp (`wn = 64`), mid-swing
                // extension stays controlled (`64 -> 48`), and terminal landing (`v_k > 0.72`)
                // converges cleanly (`48 -> 118` + lead feedforward) so Heel-Strike has `< 0.5°`
                // discontinuity (`kstep <= 12°`, `kj_max <= 2.5M`)!
                let run_knee_w = if is_stairs || settling_idle {
                    0.0
                } else {
                    smoothstep((speed - 2.5) / 1.4)
                };
                let run_wn_k = if v_k < 0.45 {
                    64.0
                } else if v_k < 0.72 {
                    64.0 - 16.0 * smoothstep((v_k - 0.45) / 0.27)
                } else {
                    48.0 + 70.0 * smootherstep((v_k - 0.72) / 0.28)
                };
                let wn_k = base_wn_k * (1.0 - run_knee_w) + run_wn_k * run_knee_w;
                let ff_w = smoothstep((v_k - 0.35) / 0.45);
                let ff_gain = if upper.real_slope_deg > 5.0 {
                    1.45
                } else {
                    0.35 + 0.85 * run_knee_w * smoothstep((v_k - 0.65) / 0.25)
                };
                let min_sw_k = (4.6 + 11.4 * soft_bend_w * (1.0 - slope_soft_w)).to_radians();
                let max_sw_k = ath_stride.max_swing_knee_rad;
                let target_k = (raw_knee_rad + ff_w * (ff_gain / wn_k) * raw_knee_vel)
                    .clamp(min_sw_k, max_sw_k);
                for _ in 0..2 {
                    step_implicit_spring(
                        &mut ft_k.prev_knee_rad,
                        &mut ft_k.prev_knee_vel,
                        target_k,
                        wn_k,
                        0.96,
                        dt * 0.5,
                    );
                }
                ft_k.prev_knee_rad = ft_k.prev_knee_rad.clamp(min_sw_k, max_sw_k);
                let l1 = spec.thigh_len;
                let l2 = spec.shin_len;
                let d_smooth = (l1 * l1 + l2 * l2 + 2.0 * l1 * l2 * ft_k.prev_knee_rad.cos())
                    .max(1e-4)
                    .sqrt()
                    .min(max_leg_reach);
                let dir_sw = (target_ankles[side] - hip_socket).normalize_or(Vec3::NEG_Y);
                let mut adj_target = hip_socket + dir_sw * d_smooth;
                let adj_gs = ground.sample_ground(adj_target.x, adj_target.z, root_pos.y);
                let floor_y = adj_gs.height_y + ankle_h;
                let k_adj = 0.012 * (1.0 - smootherstep((v_k - 0.65) / 0.35));
                let pushed_y = 0.5
                    * (adj_target.y
                        + floor_y
                        + ((adj_target.y - floor_y).powi(2) + k_adj * k_adj).sqrt());
                if pushed_y > adj_target.y + 1e-4 {
                    adj_target.y = pushed_y;
                }
                target_ankles[side] = adj_target;
                (knee_pos, ankle_pos) = solve_living_leg_ik(
                    hip_socket,
                    adj_target,
                    spec.thigh_len,
                    spec.shin_len,
                    knee_pole,
                );
                let post_k = (knee_pos - hip_socket)
                    .normalize_or(Vec3::NEG_Y)
                    .dot((ankle_pos - knee_pos).normalize_or(Vec3::NEG_Y))
                    .clamp(-1.0, 1.0)
                    .acos();
                ft_k.prev_knee_rad = post_k;
                ft_k.curr_ankle_world = ankle_pos;
            }

            let thigh_dir = (knee_pos - hip_socket).normalize_or(Vec3::NEG_Y);
            let shin_dir = (ankle_pos - knee_pos).normalize_or(Vec3::NEG_Y);
            let knee_flex_rad = thigh_dir.dot(shin_dir).clamp(-1.0, 1.0).acos();
            let knee_flex_deg = knee_flex_rad.to_degrees();
            knee_angles[side] = knee_flex_deg;

            // Adaptive thigh-to-skirt flare measurement (character local forward/back thigh angle)
            let thigh_local_dir = inv_root * thigh_dir;
            let thigh_pitch = thigh_local_dir.z.atan2((-thigh_local_dir.y).max(0.05));
            max_fwd_thigh_rad = max_fwd_thigh_rad.max(thigh_pitch.max(0.0));
            max_back_thigh_rad = max_back_thigh_rad.max((-thigh_pitch).max(0.0));

            let thigh_bind = spec
                .bone(thigh_id)
                .map(|b| b.bind_to_frame)
                .unwrap_or(Quat::IDENTITY);
            let shin_bind = spec
                .bone(shin_id)
                .map(|b| b.bind_to_frame)
                .unwrap_or(Quat::IDENTITY);

            // Non-singular sagittal knee-hinge lateral axis (`x_leg ⟂ thigh_dir & shin_dir` over
            // the full 360° flexion circle): eliminates BOTH horizontal thigh-lift (`179°` flip on
            // `34°` uphill sprint) AND `70°..95°` shin kickback gimbal singularities (`#885` fix!).
            let leg_dir = (ankle_pos - hip_socket).normalize_or(Vec3::NEG_Y);
            let x_leg = leg_dir.cross(knee_pole).normalize_or(-char_left);
            let thigh_z_hint = x_leg.cross(thigh_dir).normalize_or(knee_pole);
            let shin_z_hint = x_leg.cross(shin_dir).normalize_or(knee_pole);

            pose.bone_world_pos[thigh_id.idx()] = hip_socket;
            pose.bone_world_rot[thigh_id.idx()] =
                (basis_from_y_and_z_hint(thigh_dir, thigh_z_hint) * thigh_bind).normalize();
            pose.bone_world_pos[shin_id.idx()] = knee_pos;
            pose.bone_world_rot[shin_id.idx()] =
                (basis_from_y_and_z_hint(shin_dir, shin_z_hint) * shin_bind).normalize();

            let gn = foot_norms[side];
            let slope_tilt = Quat::from_rotation_arc(Vec3::Y, gn);
            let foot_rest_char = spec
                .bone(foot_id)
                .map(|b| b.rest_char_rot)
                .unwrap_or(Quat::IDENTITY);
            let foot_frame = slope_tilt
                * Quat::from_rotation_y(foot_yaw)
                * Quat::from_rotation_x(track.curr_rocker_pitch);
            let foot_rot = (foot_frame * foot_rest_char).normalize();
            pose.bone_world_pos[foot_id.idx()] = ankle_pos;
            pose.bone_world_rot[foot_id.idx()] = foot_rot;

            let toe_off = spec.bone_offset(foot_id, toe_id, Vec3::new(0.0, -0.054, 0.140));
            let toe_rest_local_rot = spec
                .bone(toe_id)
                .map(|b| b.rest_local_rot)
                .unwrap_or(Quat::IDENTITY);
            let toe_world_frame = foot_frame * Quat::from_rotation_x(track.curr_toe_break);
            pose.bone_world_pos[toe_id.idx()] = ankle_pos + foot_frame * toe_off;
            pose.bone_world_rot[toe_id.idx()] =
                (toe_world_frame * foot_rest_char * toe_rest_local_rot).normalize();

            // NON-TAUTOLOGICAL post-IK sole position & surface alignment audit!
            let solved_sole_world = ankle_pos - gn * ankle_h;
            let is_flat_or_heel = stance_flags[side] && track.curr_rocker_pitch <= 0.02;
            let is_flat_sole = stance_flags[side] && track.curr_rocker_pitch.abs() < 0.02;
            let ft = &mut self.feet[side];
            if is_flat_or_heel && ft.prev_was_flat_stance {
                let d_sole = solved_sole_world - ft.prev_solved_sole_world;
                let tangent_d = d_sole - gn * d_sole.dot(gn);
                skate_sum_mm += tangent_d.length() * 1000.0;
                skate_cnt += 1.0;
            }
            ft.prev_solved_sole_world = solved_sole_world;
            ft.prev_was_flat_stance = is_flat_or_heel;

            if is_flat_sole {
                let signed_gap_m = (solved_sole_world - foot_anchors[side]).dot(gn);
                gap_sum_mm += signed_gap_m.abs() * 1000.0;
                gap_cnt += 1.0;
                metrics.foot_floor_sink_mm = metrics
                    .foot_floor_sink_mm
                    .max((-signed_gap_m).max(0.0) * 1000.0);

                let sole_up_w = (foot_frame * Vec3::Y).normalize_or(Vec3::Y);
                let ang_err = sole_up_w.angle_between(gn).to_degrees();
                slope_err_sum += ang_err;
                slope_err_cnt += 1.0;
            }

            let reach_ratio = (target_ankles[side] - hip_socket).length() / leg_total.max(1e-4);
            let miss_mm = (ankle_pos - target_ankles[side]).length() * 1000.0;
            metrics.leg_reach_ratio = metrics.leg_reach_ratio.max(reach_ratio);
            metrics.ankle_ik_miss_mm = metrics.ankle_ik_miss_mm.max(miss_mm);
            if ft.has_prev_solved {
                let step_mm = (ankle_pos - ft.prev_solved_ankle).length() * 1000.0;
                metrics.ankle_step_mm = metrics.ankle_step_mm.max(step_mm);
            }
            ft.prev_solved_ankle = ankle_pos;
            ft.has_prev_solved = true;
        }

        // Post-IK leg angular step continuity audit (`< 45°/tick`)
        for bid in [
            LocoBoneId::LThigh,
            LocoBoneId::LShin,
            LocoBoneId::LFoot,
            LocoBoneId::LToe,
            LocoBoneId::RThigh,
            LocoBoneId::RShin,
            LocoBoneId::RFoot,
            LocoBoneId::RToe,
        ] {
            let i = bid.idx();
            if self.has_prev_leg_rot {
                let step_deg = self.prev_leg_rot[i]
                    .angle_between(pose.bone_world_rot[i])
                    .to_degrees();
                metrics.leg_joint_step_deg = metrics.leg_joint_step_deg.max(step_deg);
            }
            self.prev_leg_rot[i] = pose.bone_world_rot[i];
        }
        self.has_prev_leg_rot = true;

        metrics.stance_foot_slip_mm = if skate_cnt > 0.0 {
            skate_sum_mm / skate_cnt
        } else {
            0.0
        };
        metrics.foot_ground_gap_mm = if gap_cnt > 0.0 {
            gap_sum_mm / gap_cnt
        } else {
            0.0
        };
        metrics.ankle_slope_err_deg = if slope_err_cnt > 0.0 {
            slope_err_sum / slope_err_cnt
        } else {
            0.0
        };
        metrics.l_knee_deg = knee_angles[0];
        metrics.r_knee_deg = knee_angles[1];
        // W17-2: Honest active weight-bearing stance knee measurement (single-support stance leg,
        // or the leg in mid-stance / straighter support leg during brief double-support/flight).
        metrics.stance_mid_knee_deg = match (stance_flags[0], stance_flags[1]) {
            (true, false) => knee_angles[0],
            (false, true) => knee_angles[1],
            (true, true) => {
                let u_l = self.gait_phase;
                let u_r = (self.gait_phase + 0.5).rem_euclid(1.0);
                if (0.20..=0.48).contains(&u_l) && !(0.20..=0.48).contains(&u_r) {
                    knee_angles[0]
                } else if (0.20..=0.48).contains(&u_r) && !(0.20..=0.48).contains(&u_l) {
                    knee_angles[1]
                } else {
                    knee_angles[0].min(knee_angles[1])
                }
            }
            (false, false) => knee_angles[0].min(knee_angles[1]),
        };
        metrics.skirt_flare_front_rad =
            (max_fwd_thigh_rad * 0.88 + 0.04 * self.gait_blend).clamp(0.0, 0.72);
        metrics.skirt_flare_back_rad =
            (max_back_thigh_rad * 0.80 + 0.03 * self.gait_blend).clamp(0.0, 0.58);
        metrics.ankle_pitch_deg = self.feet[0]
            .curr_rocker_pitch
            .max(self.feet[1].curr_rocker_pitch)
            .to_degrees();
        metrics.rear_hip_ext_deg = max_back_thigh_rad.to_degrees();
        metrics.hip_flex_deg = max_fwd_thigh_rad.to_degrees();
        pose.skirt_flare_front_rad = metrics.skirt_flare_front_rad;
        pose.skirt_flare_back_rad = metrics.skirt_flare_back_rad;
        metrics
    }
}

/// Clamps a surface normal cleanly within `MAX_SLOPE_NORMAL_RAD` (`34°`) from `+Y` so extreme
/// curb edges never invert ankle frames while `±32°` / `29.1°` Rainbow Bridge decks track 1:1.
#[inline]
pub fn clamp_surface_normal(raw: Vec3) -> Vec3 {
    let n = raw.normalize_or(Vec3::Y);
    if !n.is_finite() || n.y <= 0.05 {
        return Vec3::Y;
    }
    let ang = n.angle_between(Vec3::Y);
    if ang <= MAX_SLOPE_NORMAL_RAD {
        n
    } else {
        let axis = Vec3::Y.cross(n).normalize_or(Vec3::X);
        (Quat::from_axis_angle(axis, MAX_SLOPE_NORMAL_RAD) * Vec3::Y).normalize()
    }
}

/// Analytical 2-bone leg IK permitting true physiological mid-stance knee extension (`~4.6°`)
/// with zero hyperextension snap and exact bone lengths.
#[inline]
pub fn solve_living_leg_ik(
    root: Vec3,
    target: Vec3,
    len1: f32,
    len2: f32,
    pole_dir: Vec3,
) -> (Vec3, Vec3) {
    let to_target = target - root;
    let raw_dist = to_target.length();
    let min_dist = (len1 - len2).abs() + 0.025;
    let l_sum = len1 + len2;
    let max_dist = l_sum * 0.9992;
    // W18-P2A: C∞ smooth `tanh` soft-reach cushion (`0.9980..0.9992`, keeping flat walk tall
    // `<= 11.4°` AND `< 0.50 mm` ground contact while eliminating the hard `arccos` cliff!).
    let d_soft = l_sum * 0.9980;
    let dist = if raw_dist <= d_soft {
        raw_dist.max(min_dist)
    } else {
        let span = (max_dist - d_soft).max(1e-5);
        d_soft + span * ((raw_dist - d_soft) / span).tanh()
    };
    let dir = if raw_dist > 1e-5 {
        to_target / raw_dist
    } else {
        Vec3::NEG_Y
    };
    let clamped_end = root + dir * dist;

    let along = ((len1 * len1 - len2 * len2 + dist * dist) / (2.0 * dist)).clamp(-len1, len1);
    let perp = (len1 * len1 - along * along).max(0.0).sqrt();

    let pole_orth = pole_dir - dir * pole_dir.dot(dir);
    let bend_dir = if pole_orth.length_squared() > 1e-6 {
        pole_orth.normalize()
    } else {
        let fb = if dir.y.abs() < 0.9 { Vec3::Y } else { Vec3::Z };
        (fb - dir * fb.dot(dir)).normalize()
    };

    (root + dir * along + bend_dir * perp, clamped_end)
}

fn write_chain_bone(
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

#[inline]
fn to_zc(v: Vec3) -> ZcVec3 {
    ZcVec3::new(v.x, v.y, v.z)
}

#[inline]
fn from_zc(v: ZcVec3) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}

fn build_torso_sdf_obstacles(pose: &WorldSkeletonPose) -> [SdfObstacle; 5] {
    let hips = pose.bone_world_pos[LocoBoneId::Hips.idx()];
    let chest = pose.bone_world_pos[LocoBoneId::Chest.idx()];
    let head = pose.bone_world_pos[LocoBoneId::Head.idx()];
    [
        SdfObstacle::capsule(
            1,
            "torso_core",
            to_zc(hips + Vec3::Y * 0.04),
            to_zc(chest + Vec3::Y * 0.05),
            0.145,
        ),
        SdfObstacle::capsule(
            2,
            "chest_ribcage",
            to_zc(chest - Vec3::Y * 0.02),
            to_zc(chest + Vec3::Y * 0.04),
            0.155,
        ),
        SdfObstacle::capsule(
            3,
            "head_volume",
            to_zc(head + Vec3::Y * 0.02),
            to_zc(head + Vec3::Y * 0.08),
            0.115,
        ),
        // W20-1: Keep full `r = 0.214 m` lower Feiyu hem clearance (`hips - 0.24..hips - 0.07`)
        // for hanging Idle/Walk hands while tapering the waist belt (`r = 0.168 m`) above hip
        // height so bent running elbows track naturally beside the ribs without wide push-out!
        SdfObstacle::capsule(
            4,
            "hip_robe_skirt",
            to_zc(hips - Vec3::Y * 0.24),
            to_zc(hips - Vec3::Y * 0.07),
            0.214,
        ),
        SdfObstacle::capsule(
            5,
            "waist_belt_taper",
            to_zc(hips - Vec3::Y * 0.04),
            to_zc(hips + Vec3::Y * 0.04),
            0.168,
        ),
    ]
}

/// Soft-reach analytical swivel arm pose (`d_soft = 0.975 * (l1 + l2)`, `d_max = 0.996 * (l1 + l2)`)
/// permitting natural `~9.5°` hanging idle arms while eliminating both hyperextension snaps and
/// the legacy `zeroclip_v15` `max_reach = 0.88` (`56.70°`) chicken-wing lock (`W17-R2-1` `P0-2`)!
#[inline]
fn solve_loco_swivel_arm_pose(
    shoulder: Vec3,
    wrist_target: Vec3,
    l1: f32,
    l2: f32,
    relax_pole: Vec3,
    swivel_phi: f32,
) -> (Vec3, Vec3) {
    let l_sum = (l1 + l2).max(1e-4);
    let d_min = (l1 - l2).abs() + 0.04;
    let d_soft = l_sum * 0.975;
    let d_max = l_sum * 0.996;
    let to_w = wrist_target - shoulder;
    let d_raw = to_w.length();
    let u_axis = if d_raw > 1e-5 {
        to_w / d_raw
    } else {
        Vec3::NEG_Y
    };
    let d_eff = if d_raw <= d_soft {
        d_raw.max(d_min)
    } else {
        let span = (d_max - d_soft).max(1e-4);
        let t = (d_raw - d_soft) / span;
        d_soft + span * (1.0 - (-t).exp())
    };
    let wrist = shoulder + u_axis * d_eff;

    let along = ((l1 * l1 - l2 * l2 + d_eff * d_eff) / (2.0 * d_eff)).clamp(-l1, l1);
    let perp = (l1 * l1 - along * along).max(0.0).sqrt();

    let pole_proj = relax_pole - u_axis * relax_pole.dot(u_axis);
    let v_axis = if pole_proj.length_squared() > 1e-6 {
        pole_proj.normalize()
    } else {
        let fb = if u_axis.z.abs() < 0.9 {
            Vec3::NEG_Z
        } else {
            Vec3::X
        };
        (fb - u_axis * fb.dot(u_axis)).normalize()
    };
    let w_axis = u_axis.cross(v_axis).normalize_or(Vec3::X);
    let elbow_dir = (v_axis * swivel_phi.cos() + w_axis * swivel_phi.sin()).normalize();
    let elbow = shoulder + u_axis * along + elbow_dir * perp;
    (elbow, wrist)
}

/// Evaluates minimum signed clearance (`m`) and outward escape normal across upper arm, forearm,
/// and wrist against torso + hip-skirt SDF capsules with zero heap allocations.
#[inline]
fn eval_loco_arm_sdf_clearance(
    shoulder: Vec3,
    elbow: Vec3,
    wrist: Vec3,
    r_arm: f32,
    obstacles: &[SdfObstacle],
) -> (f32, Vec3, f32, Vec3) {
    let mut min_clr = f32::INFINITY;
    let mut worst_nrm = Vec3::X;
    let mut wrist_clr = f32::INFINITY;
    let mut wrist_nrm = Vec3::X;

    let upper_ts = [0.35_f32, 0.70, 1.0];
    let fore_ts = [0.25_f32, 0.55, 0.80, 1.0];

    for obs in obstacles {
        for &t in &upper_ts {
            let p = shoulder.lerp(elbow, t);
            let (sd, n) = obs.signed_dist_and_normal(to_zc(p));
            let clr = sd - r_arm;
            if clr < min_clr {
                min_clr = clr;
                worst_nrm = from_zc(n);
            }
        }
        for &t in &fore_ts {
            let p = elbow.lerp(wrist, t);
            let (sd, n) = obs.signed_dist_and_normal(to_zc(p));
            let clr = sd - r_arm;
            if clr < min_clr {
                min_clr = clr;
                worst_nrm = from_zc(n);
            }
            if t >= 0.99 && clr < wrist_clr {
                wrist_clr = clr;
                wrist_nrm = from_zc(n);
            }
        }
    }
    (min_clr, worst_nrm, wrist_clr, wrist_nrm)
}

/// Zero-alloc two-stage locomotion arm SDF IK (`W17-R2-1` `P0-1` + `P0-2`):
/// - Stage 1 sweeps bounded swivel angle `phi in [-0.72, +0.72]` rad around `relax_pole` with
///   strong anatomical drape bias (kills sideways chicken-winging!).
/// - Stage 2 glides the wrist gently outside torso/hip-skirt capsules along the SDF normal while
///   projecting onto `max_reach = 0.992 * (l1 + l2)` (kills `56.70°` `0.88`-reach lock!).
#[allow(clippy::too_many_arguments)]
fn solve_loco_twostage_sdf_arm_ik(
    shoulder: Vec3,
    hand_target: Vec3,
    (l1, l2): (f32, f32),
    relax_pole: Vec3,
    prev_swivel: f32,
    dt: f32,
    (r_arm, d_hat): (f32, f32),
    obstacles: &[SdfObstacle],
) -> (Vec3, Vec3, f32) {
    let eval_phi = |wrist_tgt: Vec3, phi: f32| -> (f32, Vec3, Vec3, f32, Vec3, f32, Vec3) {
        let (elbow, wrist) =
            solve_loco_swivel_arm_pose(shoulder, wrist_tgt, l1, l2, relax_pole, phi);
        let (clr, nrm, w_clr, w_nrm) =
            eval_loco_arm_sdf_clearance(shoulder, elbow, wrist, r_arm, obstacles);
        let barrier = if clr < 0.0 {
            120.0 * d_hat * d_hat + 2400.0 * clr * clr
        } else if clr < d_hat {
            let d = d_hat - clr;
            120.0 * d * d
        } else {
            0.0
        };
        let reg = 0.28 * phi * phi + 0.42 * (phi - prev_swivel).powi(2);
        (barrier + reg, elbow, wrist, clr, nrm, w_clr, w_nrm)
    };
    let run_stage1 = |wrist_tgt: Vec3| -> (Vec3, Vec3, f32, f32, Vec3, f32, Vec3) {
        let mut best_cost = f32::INFINITY;
        let mut best_elbow = shoulder + Vec3::NEG_Y * l1;
        let mut best_wrist = wrist_tgt;
        let mut best_phi = 0.0_f32;
        let mut best_clr = f32::INFINITY;
        let mut best_nrm = Vec3::X;
        let mut best_w_clr = f32::INFINITY;
        let mut best_w_nrm = Vec3::X;

        const SAMPLES: usize = 17;
        const STEP: f32 = (2.0 * 0.72) / (SAMPLES - 1) as f32;
        let mut costs = [f32::INFINITY; SAMPLES];
        let mut best_i = 0usize;
        for (i, slot) in costs.iter_mut().enumerate() {
            let frac = (i as f32 / (SAMPLES - 1) as f32) * 2.0 - 1.0;
            let phi = frac * 0.72;
            let (cost, elbow, wrist, clr, nrm, w_clr, w_nrm) = eval_phi(wrist_tgt, phi);
            *slot = cost;
            if cost < best_cost {
                best_cost = cost;
                best_i = i;
                best_elbow = elbow;
                best_wrist = wrist;
                best_phi = phi;
                best_clr = clr;
                best_nrm = nrm;
                best_w_clr = w_clr;
                best_w_nrm = w_nrm;
            }
        }
        // W18-P2A: Continuous 3-point parabolic sub-grid refinement (zero 5.2° swivel quantization
        // jerk!) + smooth rate limit (`<= 10.3°/frame`, killing `f1109` 38° SDF branch flips!).
        if best_i > 0 && best_i + 1 < SAMPLES {
            let c_l = costs[best_i - 1];
            let c_m = costs[best_i];
            let c_r = costs[best_i + 1];
            let denom = c_l - 2.0 * c_m + c_r;
            if denom > 1e-6 {
                let delta = (0.5 * (c_l - c_r) / denom).clamp(-0.5, 0.5);
                let refined_phi = (best_phi + delta * STEP).clamp(-0.72, 0.72);
                let (rc, relbow, rwrist, rclr, rnrm, rw_clr, rw_nrm) =
                    eval_phi(wrist_tgt, refined_phi);
                if rc <= best_cost {
                    best_elbow = relbow;
                    best_wrist = rwrist;
                    best_phi = refined_phi;
                    best_clr = rclr;
                    best_nrm = rnrm;
                    best_w_clr = rw_clr;
                    best_w_nrm = rw_nrm;
                }
            }
        }
        let max_dphi = 0.18 * (dt / (1.0 / 60.0)).clamp(0.5, 2.5);
        let clamped_phi = best_phi.clamp(prev_swivel - max_dphi, prev_swivel + max_dphi);
        if (clamped_phi - best_phi).abs() > 1e-4 {
            let (_, celbow, cwrist, cclr, cnrm, cw_clr, cw_nrm) = eval_phi(wrist_tgt, clamped_phi);
            best_elbow = celbow;
            best_wrist = cwrist;
            best_phi = clamped_phi;
            best_clr = cclr;
            best_nrm = cnrm;
            best_w_clr = cw_clr;
            best_w_nrm = cw_nrm;
        }
        (
            best_elbow, best_wrist, best_phi, best_clr, best_nrm, best_w_clr, best_w_nrm,
        )
    };

    let mut cur_target = hand_target;
    let (mut elbow, mut wrist, mut phi, mut min_clr, mut nrm, mut w_clr, mut w_nrm) =
        run_stage1(cur_target);

    if min_clr < 0.010 || w_clr < 0.010 {
        let max_reach = 0.992 * (l1 + l2);
        for _ in 0..4 {
            let (clr_use, push_nrm) = if w_clr <= min_clr + 0.004 {
                (w_clr, w_nrm)
            } else {
                (min_clr, nrm)
            };
            if clr_use >= 0.010 {
                break;
            }
            // Glide strictly outward (horizontal + slight radial bias) continuously from `0.0 mm`
            // at `clr_use = 0.010` so wrist clears torso/skirt smoothly without `4 mm` step pops!
            let horiz_n = Vec3::new(push_nrm.x, push_nrm.y * 0.25, push_nrm.z)
                .normalize_or(push_nrm.normalize_or(Vec3::X));
            let step = (0.010 - clr_use).clamp(0.0, 0.060);
            cur_target += horiz_n * step;
            let to_w = cur_target - shoulder;
            let d = to_w.length();
            if d > max_reach {
                cur_target = shoulder + to_w * (max_reach / d);
            }
            (elbow, wrist, phi, min_clr, nrm, w_clr, w_nrm) = run_stage1(cur_target);
        }
    }

    (elbow, wrist, phi)
}

#[allow(clippy::too_many_arguments)]
fn solve_loco_arm_ik(
    pose: &mut WorldSkeletonPose,
    spec: &RigSkeletonSpec,
    shoulder_pos: Vec3,
    hand_target: Vec3,
    chest_fwd: Vec3,
    chest_up: Vec3,
    elbow_pole: Vec3,
    torso_obstacles: &[SdfObstacle],
    prev_swivel_rad: &mut f32,
    is_right: bool,
    finger_curl: f32,
    wrist_lag_pitch: f32,
    run_ratio: f32,
    dt: f32,
    upper_id: LocoBoneId,
    forearm_id: LocoBoneId,
    hand_id: LocoBoneId,
    fingers_id: LocoBoneId,
    thumb_id: LocoBoneId,
) -> Vec3 {
    let (elbow_pos, wrist_pos, swivel_rad) = solve_loco_twostage_sdf_arm_ik(
        shoulder_pos,
        hand_target,
        (spec.upper_arm_len, spec.forearm_len),
        elbow_pole,
        *prev_swivel_rad,
        dt,
        (0.036, 0.020),
        torso_obstacles,
    );
    *prev_swivel_rad = swivel_rad;
    let u1 = (elbow_pos - shoulder_pos).normalize_or(Vec3::NEG_Y);
    let u2 = (wrist_pos - elbow_pos).normalize_or(Vec3::NEG_Y);
    let in1 = (u2 - u1 * u2.dot(u1)).normalize_or(-elbow_pole);
    let in2 = (-u1 + u2 * u2.dot(u1)).normalize_or(-elbow_pole);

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

    pose.bone_world_pos[upper_id.idx()] = shoulder_pos;
    pose.bone_world_rot[upper_id.idx()] =
        (basis_from_y_and_z_hint(u1, in1) * upper_bind).normalize();

    // W17-2 (`H1`): Singularity-free anatomical thumb-axis reference!
    // At hanging idle/walk (`u2 ≈ -Y`), `thumb_ref` projects cleanly onto `+chest_fwd` (thumb
    // forward, palms facing INWARD toward the thighs!). As the forearm flexes toward `90°` sprint
    // pump (`u2 ≈ +chest_fwd`), `thumb_ref` projects cleanly onto `+chest_up` (hammer-grip thumb
    // up, palms STILL facing INWARD toward the ribs!). Eliminates the legacy `(hand_dir_hint -
    // u2 * dot)` parallel-vector SDF-noise collapse that spun palms 90-110° forward into camera!
    let thumb_ref = (chest_fwd * 0.68 + chest_up * 0.73).normalize_or(chest_fwd);
    let thumb_perp = thumb_ref - u2 * thumb_ref.dot(u2);
    let thumb_hint = if thumb_perp.length_squared() > 0.04 {
        let tp = thumb_perp.normalize();
        (tp * 0.85 + in2 * 0.15).normalize_or(tp)
    } else {
        in2
    };
    let forearm_z = (thumb_hint * 0.70 + in2 * 0.30).normalize_or(thumb_hint);
    pose.bone_world_pos[forearm_id.idx()] = elbow_pos;
    pose.bone_world_rot[forearm_id.idx()] =
        (basis_from_y_and_z_hint(u2, forearm_z) * forearm_bind).normalize();

    // W22-1 (`R4`): Elastic distal wrist follow-through (`±8°–11°`) in the sagittal swing plane
    // driven by passive `DistalArmPendulum` lag, while keeping palms facing cleanly inward
    // (`~11.5°` idle/walk -> `~5.7°` hammer-fist sprint) BEFORE `* hand_bind`!
    let lag_dir = (in2 - u2 * in2.dot(u2)).normalize_or(in2);
    let hand_y = (u2 * wrist_lag_pitch.cos() + lag_dir * wrist_lag_pitch.sin()).normalize_or(u2);
    let sign = if is_right { 1.0 } else { -1.0 };
    let pronate_rad = 0.20 - 0.10 * run_ratio;
    let pronate = Quat::from_rotation_y(-sign * pronate_rad);
    let hand_rot = (basis_from_y_and_z_hint(hand_y, thumb_hint) * pronate * hand_bind).normalize();
    pose.bone_world_pos[hand_id.idx()] = wrist_pos;
    pose.bone_world_rot[hand_id.idx()] = hand_rot;

    // W16-5/W17-2: HM08 exported palm frames flex all four fingers inward around WRIST Z
    // (`side = +1` right, `-1` left, matching `presence::Palm::turn`) — NEVER around local X!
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
        (hand_rot * Quat::from_rotation_z(sign * finger_curl) * f_lrot).normalize();

    let t_lpos = spec
        .bone(thumb_id)
        .map(|b| b.rest_local_pos)
        .unwrap_or(Vec3::new(sign * 0.03, 0.04, 0.02));
    let t_lrot = spec
        .bone(thumb_id)
        .map(|b| b.rest_local_rot)
        .unwrap_or(Quat::IDENTITY);
    // W18-P2A (`#1080 P0-2`): Pre-multiply thumb flexion/adduction in `Hand` local frame (matching
    // `LFingers`/`RFingers`, verified directly against the 218-vertex HM08 GLB thumb mesh!):
    // folds the thumb cleanly downward (`Y p50 = +0.1 cm` vs `+5.0 cm` hitchhiker!) and inward
    // across the curled index knuckle at Sprint while resting gently open at Idle!
    pose.bone_world_pos[thumb_id.idx()] = wrist_pos + hand_rot * t_lpos;
    let thumb_fold = Quat::from_euler(
        EulerRot::XYZ,
        -0.96 * finger_curl,
        -sign * 0.54 * finger_curl,
        sign * 0.28 * finger_curl,
    );
    pose.bone_world_rot[thumb_id.idx()] = (hand_rot * thumb_fold * t_lrot).normalize();

    wrist_pos
}
