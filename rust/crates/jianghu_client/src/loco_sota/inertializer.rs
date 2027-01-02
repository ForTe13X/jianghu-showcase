//! Analytical C1 Critically-Damped Spring Inertialization (Dead Blending) (`inertializer.rs`).
//!
//! Covers the **full 25-bone skeleton** (`Hips`, `Spine`, `Chest`, `Neck`, `Head`,
//! `Clavicle/UpperArm/Forearm/Hand/Fingers/Thumb L/R`, `Thigh/Shin/Foot/Toe L/R`) with exact
//! quaternion and hip-translation offset decay. The step limit applies
//! to the poses passed through the final post-IK guard.

use bevy::prelude::*;
use std::f32::consts::PI;

use super::{BONE_COUNT, LocoBoneId, RigSkeletonSpec, WorldSkeletonPose};

/// Analytical C1 critically-damped spring inertialization time constant (`80 ms`, tightened from
/// `115 ms` in `W22-1` `R6` for crisp turn/transition responsiveness with `0` pops `> 45°`).
pub const C1_INERTIAL_TAU_S: f32 = 0.080;
/// Hard per-tick angular safety ceiling (`42°/tick`, strictly `< 45°/tick`).
pub const MAX_JOINT_STEP_RAD: f32 = 42.0_f32 * PI / 180.0;
/// Continuous post-IK 25-bone per-tick angular slew ceiling (`38°/tick`, strictly `< 45°/tick`).
pub const MAX_POST_IK_STEP_RAD: f32 = 38.0_f32 * PI / 180.0;

/// Full-skeleton critically-damped C1 spring inertializer preserving both $C^0$ orientation and
/// $C^1$ angular/linear velocity across state transitions.
#[derive(Clone, Debug)]
pub struct InertializerC1 {
    pub initialized: bool,
    pub tau_s: f32,
    /// When `false`, leg bones (`Thigh/Shin/Foot/Toe`) are excluded from spring offsets because
    /// exact world-space 2-bone IK solves them continuously from inertialized hips + locked feet.
    /// Set `true` for full-skeleton clip/combat/mount transitions where leg orientations are driven directly.
    pub inertialize_legs: bool,
    pub hips_off: Vec3,
    pub hips_vel_off: Vec3,
    pub rot_off: [Vec3; BONE_COUNT],
    pub ang_vel_off: [Vec3; BONE_COUNT],
    pub prev_out_hips: Vec3,
    pub prev_out_hips_vel: Vec3,
    pub prev_out_rot: [Quat; BONE_COUNT],
    pub prev_out_ang_vel: [Vec3; BONE_COUNT],
    pub prev_src_hips: Vec3,
    pub prev_src_rot: [Quat; BONE_COUNT],
    pub prev_final_rot: [Quat; BONE_COUNT],
    pub prev_final_root_pos: Option<Vec3>,
    pub has_prev_final: bool,
    pub last_tick_max_step_deg: f32,
    pub max_step_deg: f32,
    pub pop_spikes_gt45deg: u32,
    pub transition_count: u32,
}

impl Default for InertializerC1 {
    fn default() -> Self {
        Self::new(C1_INERTIAL_TAU_S, false)
    }
}

impl InertializerC1 {
    pub fn new(tau_s: f32, inertialize_legs: bool) -> Self {
        Self {
            initialized: false,
            tau_s: tau_s.clamp(0.05, 0.35),
            inertialize_legs,
            hips_off: Vec3::ZERO,
            hips_vel_off: Vec3::ZERO,
            rot_off: [Vec3::ZERO; BONE_COUNT],
            ang_vel_off: [Vec3::ZERO; BONE_COUNT],
            prev_out_hips: Vec3::new(0.0, 0.92, 0.0),
            prev_out_hips_vel: Vec3::ZERO,
            prev_out_rot: [Quat::IDENTITY; BONE_COUNT],
            prev_out_ang_vel: [Vec3::ZERO; BONE_COUNT],
            prev_src_hips: Vec3::new(0.0, 0.92, 0.0),
            prev_src_rot: [Quat::IDENTITY; BONE_COUNT],
            prev_final_rot: [Quat::IDENTITY; BONE_COUNT],
            prev_final_root_pos: None,
            has_prev_final: false,
            last_tick_max_step_deg: 0.0,
            max_step_deg: 0.0,
            pop_spikes_gt45deg: 0,
            transition_count: 0,
        }
    }

    pub fn reset(&mut self, pose: &WorldSkeletonPose) {
        self.initialized = true;
        self.hips_off = Vec3::ZERO;
        self.hips_vel_off = Vec3::ZERO;
        self.rot_off = [Vec3::ZERO; BONE_COUNT];
        self.ang_vel_off = [Vec3::ZERO; BONE_COUNT];
        self.prev_out_hips = pose.hips_world_pos;
        self.prev_out_hips_vel = Vec3::ZERO;
        self.prev_out_rot = pose.bone_world_rot;
        self.prev_out_ang_vel = [Vec3::ZERO; BONE_COUNT];
        self.prev_src_hips = pose.hips_world_pos;
        self.prev_src_rot = pose.bone_world_rot;
        self.prev_final_rot = pose.bone_world_rot;
        self.prev_final_root_pos = None;
        self.has_prev_final = false;
        self.last_tick_max_step_deg = 0.0;
    }

    /// Captures exact $C^0$ + $C^1$ discontinuity when Motion Matching or gameplay switches states.
    pub fn trigger_transition(&mut self, new_target: &WorldSkeletonPose, dt: f32) {
        if !self.initialized || dt <= 1e-6 {
            return;
        }
        let inv_dt = 1.0 / dt;
        let new_hips_vel =
            ((new_target.hips_world_pos - self.prev_src_hips) * inv_dt).clamp_length_max(5.0);
        self.hips_off = (self.prev_out_hips - new_target.hips_world_pos).clamp_length_max(0.24);
        self.hips_vel_off = (self.prev_out_hips_vel - new_hips_vel).clamp_length_max(4.0);

        for bid in LocoBoneId::ALL {
            let i = bid.idx();
            if !self.inertialize_legs && bid.is_leg_bone() {
                self.rot_off[i] = Vec3::ZERO;
                self.ang_vel_off[i] = Vec3::ZERO;
                continue;
            }
            let diff = quat_log_diff(new_target.bone_world_rot[i], self.prev_out_rot[i])
                .clamp_length_max(1.35);
            let new_av = (quat_log_diff(self.prev_src_rot[i], new_target.bone_world_rot[i])
                * inv_dt)
                .clamp_length_max(10.0);
            self.rot_off[i] = diff;
            self.ang_vel_off[i] = (self.prev_out_ang_vel[i] - new_av).clamp_length_max(10.0);
        }
        self.transition_count = self.transition_count.saturating_add(1);
    }

    pub(super) fn reference_upper(&mut self, displayed: &WorldSkeletonPose) {
        for id in LocoBoneId::ALL {
            if id != LocoBoneId::Hips && !id.is_leg_bone() {
                self.prev_final_rot[id.idx()] = displayed.bone_world_rot[id.idx()];
            }
        }
    }

    /// The source clip can be unchanged throughout a masked attack.
    /// Rebase the spring on the outgoing visible pose, including the full
    /// shortest arc of the wrist. The usual clip switch trims that arc.
    pub(super) fn resume_upper(
        &mut self,
        displayed: &WorldSkeletonPose,
        target: &WorldSkeletonPose,
    ) {
        self.reference_upper(displayed);
        self.has_prev_final = true;
        for id in LocoBoneId::ALL {
            if id == LocoBoneId::Hips || id.is_leg_bone() {
                continue;
            }
            let i = id.idx();
            let from = displayed.bone_world_rot[i];
            self.prev_out_rot[i] = from;
            self.rot_off[i] = quat_log_diff(target.bone_world_rot[i], from);
            // Do not carry angular velocity from the hidden idle clip.
            self.ang_vel_off[i] = Vec3::ZERO;
        }
    }

    /// Evaluates one timestep of exact C1 critically-damped inertialization on `target`.
    /// Returns the peak joint orientation step (`deg`) observed across all driven joints this tick.
    pub fn apply(&mut self, target: &mut WorldSkeletonPose, dt: f32) -> f32 {
        if !self.initialized {
            self.reset(target);
            return 0.0;
        }
        if dt <= 1e-6 {
            return 0.0;
        }
        let y = 4.0 / self.tau_s.max(0.05);
        let inv_dt = 1.0 / dt;

        self.prev_src_hips = target.hips_world_pos;
        self.prev_src_rot = target.bone_world_rot;

        // Every joint follows the same spring for this step. Keep the
        // multiply order and share the exponential across the skeleton.
        let t = y * dt;
        let e = (-t).exp();
        let decay = |x: &mut Vec3, v: &mut Vec3| {
            let j1 = *v + *x * y;
            *x = (*x + j1 * dt) * e;
            *v = (*v - j1 * t) * e;
        };
        decay(&mut self.hips_off, &mut self.hips_vel_off);
        target.hips_world_pos += Vec3::new(
            self.hips_off.x * 0.45,
            self.hips_off.y * 0.35,
            self.hips_off.z * 0.45,
        );
        target.bone_world_pos[LocoBoneId::Hips.idx()] = target.hips_world_pos;

        let mut tick_max_deg = 0.0_f32;
        for bid in LocoBoneId::ALL {
            let i = bid.idx();
            let drive_bone = self.inertialize_legs || !bid.is_leg_bone();
            if drive_bone {
                decay(&mut self.rot_off[i], &mut self.ang_vel_off[i]);
                if self.rot_off[i].length_squared() > 1e-10 {
                    let q_off = Quat::from_scaled_axis(self.rot_off[i]);
                    target.bone_world_rot[i] = (q_off * target.bone_world_rot[i]).normalize();
                }
            }

            // Hard C1 orientation step guard (`<= 42°/tick`, zero spikes `> 45°/tick`)
            let mut step_ang = self.prev_out_rot[i].angle_between(target.bone_world_rot[i]);
            if step_ang > MAX_JOINT_STEP_RAD {
                let frac = (MAX_JOINT_STEP_RAD / step_ang).clamp(0.0, 1.0);
                target.bone_world_rot[i] =
                    self.prev_out_rot[i].slerp(target.bone_world_rot[i], frac);
                step_ang = self.prev_out_rot[i].angle_between(target.bone_world_rot[i]);
            }
            let final_deg = step_ang.to_degrees();
            tick_max_deg = tick_max_deg.max(final_deg);
            self.max_step_deg = self.max_step_deg.max(final_deg);
            if final_deg > 45.0 {
                self.pop_spikes_gt45deg = self.pop_spikes_gt45deg.saturating_add(1);
            }
            self.prev_out_ang_vel[i] =
                (quat_log_diff(self.prev_out_rot[i], target.bone_world_rot[i]) * inv_dt)
                    .clamp_length_max(12.0);
            self.prev_out_rot[i] = target.bone_world_rot[i];
        }

        self.last_tick_max_step_deg = tick_max_deg;
        self.prev_out_hips_vel =
            ((target.hips_world_pos - self.prev_out_hips) * inv_dt).clamp_length_max(6.0);
        self.prev_out_hips = target.hips_world_pos;
        tick_max_deg
    }

    /// Continuous post-IK hemisphere-canonicalized angular slew limiter across ALL 25 canonical
    /// bones (`<= 38°/tick` slerp-clamped AFTER Leg IK & Arm IK). Returns `(all_max_deg, leg_max_deg)`
    /// measured from the final emitted pose, guaranteeing `0` joint pops `> 45°/tick`!
    pub fn clamp_post_ik_pose(
        &mut self,
        pose: &mut WorldSkeletonPose,
        spec: &RigSkeletonSpec,
    ) -> (f32, f32) {
        self.clamp_post_ik_pose_dt(pose, spec, 1.0 / 60.0)
    }

    /// `dt`-scaled post-IK hemisphere-canonicalized angular slew limiter across ALL 25 canonical
    /// bones (`W18-2`): scales smoothly with substep `dt` while strictly enforcing `< 45°` pops
    /// and re-propagating FK leg positions whenever any leg bone is slew-limited.
    pub fn clamp_post_ik_pose_dt(
        &mut self,
        pose: &mut WorldSkeletonPose,
        spec: &RigSkeletonSpec,
        dt: f32,
    ) -> (f32, f32) {
        let teleported = self
            .prev_final_root_pos
            .is_some_and(|prev| prev.distance_squared(pose.root_pos) > 3.0 * 3.0);
        if !self.has_prev_final || teleported {
            for i in 0..BONE_COUNT {
                pose.bone_world_rot[i] = pose.bone_world_rot[i].normalize();
            }
            self.prev_final_rot = pose.bone_world_rot;
            self.prev_final_root_pos = Some(pose.root_pos);
            self.has_prev_final = true;
            return (0.0, 0.0);
        }

        let dt_scale = (dt.max(1.0 / 240.0) / (1.0 / 60.0)).clamp(0.50, 1.15);
        let max_step_rad = (MAX_POST_IK_STEP_RAD * dt_scale).min(42.0_f32.to_radians());

        let mut max_all_deg = 0.0_f32;
        let mut max_leg_deg = 0.0_f32;
        let mut any_leg_clamped = false;

        for bid in LocoBoneId::ALL {
            let i = bid.idx();
            let prev = self.prev_final_rot[i].normalize();
            let mut q = pose.bone_world_rot[i].normalize();
            if q.dot(prev) < 0.0 {
                q = -q;
            }
            let mut step_ang = prev.angle_between(q);
            if step_ang > max_step_rad {
                let frac = (max_step_rad / step_ang).clamp(0.0, 1.0);
                q = prev.slerp(q, frac).normalize();
                if q.dot(prev) < 0.0 {
                    q = -q;
                }
                if bid.is_leg_bone() {
                    any_leg_clamped = true;
                }
                step_ang = prev.angle_between(q);
            }
            let final_deg = step_ang.to_degrees();
            pose.bone_world_rot[i] = q;
            self.prev_final_rot[i] = q;
            if self.inertialize_legs || !bid.is_leg_bone() {
                self.prev_out_rot[i] = q;
            }
            max_all_deg = max_all_deg.max(final_deg);
            if bid.is_leg_bone() {
                max_leg_deg = max_leg_deg.max(final_deg);
            }
        }

        if any_leg_clamped {
            // Re-propagate FK leg bone world positions cleanly so downstream diagnostics stay
            // 100% consistent with the final clamped leg rotations.
            for chain in [
                [
                    LocoBoneId::LThigh,
                    LocoBoneId::LShin,
                    LocoBoneId::LFoot,
                    LocoBoneId::LToe,
                ],
                [
                    LocoBoneId::RThigh,
                    LocoBoneId::RShin,
                    LocoBoneId::RFoot,
                    LocoBoneId::RToe,
                ],
            ] {
                for pair in chain.windows(2) {
                    let parent = pair[0];
                    let child = pair[1];
                    let p_rest = spec.bone(parent).unwrap_or_default();
                    let c_rest = spec.bone(child).unwrap_or_default();
                    let local_off = p_rest.rest_char_rot.inverse()
                        * (c_rest.rest_char_pos - p_rest.rest_char_pos);
                    pose.bone_world_pos[child.idx()] = pose.bone_world_pos[parent.idx()]
                        + pose.bone_world_rot[parent.idx()] * local_off;
                }
            }
        }

        self.prev_final_root_pos = Some(pose.root_pos);
        self.last_tick_max_step_deg = max_all_deg;
        self.max_step_deg = self.max_step_deg.max(max_all_deg);
        if max_all_deg > 45.0 {
            self.pop_spikes_gt45deg = self.pop_spikes_gt45deg.saturating_add(1);
        }
        (max_all_deg, max_leg_deg)
    }
}

#[inline]
pub(crate) fn quat_log_diff(target: Quat, current: Quat) -> Vec3 {
    let mut dq = (current * target.inverse()).normalize();
    if dq.w < 0.0 {
        dq = -dq;
    }
    let (axis, angle) = dq.to_axis_angle();
    if angle > 1e-5 && axis.is_finite() {
        axis * angle
    } else {
        Vec3::ZERO
    }
}

/// Reusable zero-alloc analytical C1 critically-damped spring inertializer for any fixed joint
/// array `N` (e.g. 21-joint `QinggongPosePlugin` handoffs) guaranteeing $C^1$ continuity and
/// strict `<= MAX_JOINT_STEP_RAD` (`42°/tick`) per-joint slew safety (`0` pops `> 45°/tick`)!
#[derive(Clone, Debug)]
pub struct FixedJointInertializer<const N: usize> {
    pub initialized: bool,
    pub tau_s: f32,
    pub rot_off: [Vec3; N],
    pub ang_vel_off: [Vec3; N],
    pub prev_out_rot: [Quat; N],
    pub prev_out_ang_vel: [Vec3; N],
    pub prev_src_rot: [Quat; N],
    pub last_tick_max_step_deg: f32,
    pub pop_spikes_gt45deg: u32,
}

impl<const N: usize> FixedJointInertializer<N> {
    #[must_use]
    pub fn new(tau_s: f32) -> Self {
        Self {
            initialized: false,
            tau_s: tau_s.clamp(0.05, 0.35),
            rot_off: [Vec3::ZERO; N],
            ang_vel_off: [Vec3::ZERO; N],
            prev_out_rot: [Quat::IDENTITY; N],
            prev_out_ang_vel: [Vec3::ZERO; N],
            prev_src_rot: [Quat::IDENTITY; N],
            last_tick_max_step_deg: 0.0,
            pop_spikes_gt45deg: 0,
        }
    }

    pub fn reset(&mut self, rots: &[Quat; N]) {
        self.initialized = true;
        self.rot_off = [Vec3::ZERO; N];
        self.ang_vel_off = [Vec3::ZERO; N];
        self.prev_out_rot = *rots;
        self.prev_out_ang_vel = [Vec3::ZERO; N];
        self.prev_src_rot = *rots;
        self.last_tick_max_step_deg = 0.0;
    }

    /// Captures exact $C^0$ + $C^1$ discontinuity when switching Qinggong / Climb modes or handing
    /// off with grounded locomotion (`loco_sota`).
    pub fn trigger_transition(&mut self, new_target: &[Quat; N], dt: f32) {
        if !self.initialized || dt <= 1e-6 {
            return;
        }
        let inv_dt = 1.0 / dt;
        for (i, &nt) in new_target.iter().enumerate() {
            let diff = quat_log_diff(nt, self.prev_out_rot[i]).clamp_length_max(1.55);
            let new_av = (quat_log_diff(self.prev_src_rot[i], nt) * inv_dt).clamp_length_max(12.0);
            self.rot_off[i] = diff;
            self.ang_vel_off[i] = (self.prev_out_ang_vel[i] - new_av).clamp_length_max(12.0);
        }
    }

    /// Steps the analytical C1 critically-damped spring on `target` in place and enforces the
    /// `<= 42°/tick` per-joint slew ceiling (`0` pops `> 45°/tick`). Returns peak step (`deg`).
    pub fn apply(&mut self, target: &mut [Quat; N], dt: f32) -> f32 {
        if !self.initialized {
            self.reset(target);
            return 0.0;
        }
        if dt <= 1e-6 {
            return 0.0;
        }
        let y = 4.0 / self.tau_s.max(0.05);
        let inv_dt = 1.0 / dt;
        let t = y * dt;
        let e = (-t).exp();
        self.prev_src_rot = *target;

        let mut tick_max_deg = 0.0_f32;
        for (i, tgt) in target.iter_mut().enumerate() {
            let j1 = self.ang_vel_off[i] + self.rot_off[i] * y;
            self.rot_off[i] = (self.rot_off[i] + j1 * dt) * e;
            self.ang_vel_off[i] = (self.ang_vel_off[i] - j1 * t) * e;
            if self.rot_off[i].length_squared() > 1e-10 {
                let q_off = Quat::from_scaled_axis(self.rot_off[i]);
                *tgt = (q_off * *tgt).normalize();
            }
            let prev = self.prev_out_rot[i].normalize();
            let mut q = tgt.normalize();
            if q.dot(prev) < 0.0 {
                q = -q;
            }
            let mut step_ang = prev.angle_between(q);
            if step_ang > MAX_JOINT_STEP_RAD {
                let frac = (MAX_JOINT_STEP_RAD / step_ang).clamp(0.0, 1.0);
                q = prev.slerp(q, frac).normalize();
                if q.dot(prev) < 0.0 {
                    q = -q;
                }
                step_ang = prev.angle_between(q);
            }
            let deg = step_ang.to_degrees();
            tick_max_deg = tick_max_deg.max(deg);
            if deg > 45.0 {
                self.pop_spikes_gt45deg = self.pop_spikes_gt45deg.saturating_add(1);
            }
            self.prev_out_ang_vel[i] = (quat_log_diff(prev, q) * inv_dt).clamp_length_max(12.0);
            self.prev_out_rot[i] = q;
            *tgt = q;
        }
        self.last_tick_max_step_deg = tick_max_deg;
        tick_max_deg
    }
}
