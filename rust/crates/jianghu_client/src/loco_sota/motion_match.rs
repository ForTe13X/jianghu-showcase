//! Holden 27-D Feature-Space 8-Way Motion Matching (`motion_match.rs`) ported and generalized
//! from `jianghu_poc/src/loco_v5.rs` for live velocity- and intent-driven Hero 27J, HM08 NPCs,
//! and 72J Citizens.
//!
//! - **22 Calibrated Clips** (`Idle`, `TurnInPlace L/R`, `Start`, `Walk`, `Jog`, `Sprint`,
//!   `Diag FL/FR/BL/BR`, `Strafe L/R`, `Backpedal`, `Turn 45/90 L/R`, `Pivot180`, `StopSettle`,
//!   `StairAscend`, `StairDescend`) indexed at `60 Hz` (`1,260` frames).
//! - **Zero-Alloc Stack-Only AABB Branch-and-Bound Query** (`< 5 us/frame` single-agent!).
//! - **Displacement-Locked Phase Advance** (`d_phase = ds / stride_len_m`, zero Benny-Hill speed
//!   distortion and zero moonwalking when blocked!).

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

use super::LocoIntent;

/// Holden feature vector dimension (`future 3x(pos2+dir2) + 2x(foot_pos3+foot_vel3) + hip_vel3 = 27`).
pub const MM_FEATURE_DIM: usize = 27;

/// 22 deterministic 8-way locomotion, speed-ladder, turn-in-place, pivot, stop & stair clips.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MotionClipKind {
    #[default]
    IdleBreath = 0,
    TurnInPlaceLeft = 1,
    TurnInPlaceRight = 2,
    StartAnticipation = 3,
    WalkFwd = 4,
    JogFwd = 5,
    SprintFwd = 6,
    WalkDiagFL = 7,
    WalkDiagFR = 8,
    WalkDiagBL = 9,
    WalkDiagBR = 10,
    StrafeLeft = 11,
    StrafeRight = 12,
    Backpedal = 13,
    TurnLeft45 = 14,
    TurnRight45 = 15,
    TurnLeft90 = 16,
    TurnRight90 = 17,
    Pivot180 = 18,
    StopSettle = 19,
    StairAscend = 20,
    StairDescend = 21,
}

impl MotionClipKind {
    pub const ALL: [Self; 22] = [
        Self::IdleBreath,
        Self::TurnInPlaceLeft,
        Self::TurnInPlaceRight,
        Self::StartAnticipation,
        Self::WalkFwd,
        Self::JogFwd,
        Self::SprintFwd,
        Self::WalkDiagFL,
        Self::WalkDiagFR,
        Self::WalkDiagBL,
        Self::WalkDiagBR,
        Self::StrafeLeft,
        Self::StrafeRight,
        Self::Backpedal,
        Self::TurnLeft45,
        Self::TurnRight45,
        Self::TurnLeft90,
        Self::TurnRight90,
        Self::Pivot180,
        Self::StopSettle,
        Self::StairAscend,
        Self::StairDescend,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::IdleBreath => "idle_breath",
            Self::TurnInPlaceLeft => "turn_in_place_left",
            Self::TurnInPlaceRight => "turn_in_place_right",
            Self::StartAnticipation => "start_anticipation",
            Self::WalkFwd => "walk_fwd",
            Self::JogFwd => "jog_fwd",
            Self::SprintFwd => "sprint_fwd",
            Self::WalkDiagFL => "walk_diag_fl",
            Self::WalkDiagFR => "walk_diag_fr",
            Self::WalkDiagBL => "walk_diag_bl",
            Self::WalkDiagBR => "walk_diag_br",
            Self::StrafeLeft => "strafe_left",
            Self::StrafeRight => "strafe_right",
            Self::Backpedal => "backpedal",
            Self::TurnLeft45 => "turn_left_45",
            Self::TurnRight45 => "turn_right_45",
            Self::TurnLeft90 => "turn_left_90",
            Self::TurnRight90 => "turn_right_90",
            Self::Pivot180 => "pivot_180",
            Self::StopSettle => "stop_settle",
            Self::StairAscend => "stair_ascend",
            Self::StairDescend => "stair_descend",
        }
    }

    /// Maps an authoritative [`LocoIntent`] to its canonical preferred clip (used as a soft tie-break
    /// bonus during Motion Matching, never overriding physics when velocity clearly dictates a clip).
    pub const fn preferred_for_intent(intent: LocoIntent) -> Self {
        match intent {
            LocoIntent::Idle => Self::IdleBreath,
            LocoIntent::TurnInPlaceLeft => Self::TurnInPlaceLeft,
            LocoIntent::TurnInPlaceRight => Self::TurnInPlaceRight,
            LocoIntent::Start => Self::StartAnticipation,
            LocoIntent::Walk => Self::WalkFwd,
            LocoIntent::Jog => Self::JogFwd,
            LocoIntent::Sprint => Self::SprintFwd,
            LocoIntent::Pivot180 => Self::Pivot180,
            LocoIntent::StopSettle => Self::StopSettle,
            LocoIntent::StrafeLeft => Self::StrafeLeft,
            LocoIntent::StrafeRight => Self::StrafeRight,
            LocoIntent::DiagFL => Self::WalkDiagFL,
            LocoIntent::DiagFR => Self::WalkDiagFR,
            LocoIntent::DiagBL => Self::WalkDiagBL,
            LocoIntent::DiagBR => Self::WalkDiagBR,
            LocoIntent::Backpedal => Self::Backpedal,
            LocoIntent::StairAscend => Self::StairAscend,
            LocoIntent::StairDescend => Self::StairDescend,
        }
    }

    /// Anatomical nominal stride length (meters per full 2-step L+R gait cycle) calibrated to
    /// `1.70 m` stature (`W22-1` `R1`) so phase advances strictly as `ds / stride_len`:
    /// - Walk: `1.28..1.52 m` (`~1.05–1.35 Hz`)
    /// - Jog: `2.15..2.55 m` (`~1.40–1.65 Hz`)
    /// - Sprint: `2.95..3.50 m` (`~1.65–1.90 Hz`, killing M129's `333 spm` hamster-wheel!)
    #[inline]
    pub fn anatomical_stride_len_m(self, speed_mps: f32, stature_scale: f32) -> f32 {
        let base = match self {
            Self::IdleBreath | Self::TurnInPlaceLeft | Self::TurnInPlaceRight => 0.72,
            Self::StartAnticipation | Self::StopSettle => 0.92,
            Self::StairAscend | Self::StairDescend => 0.72,
            Self::Backpedal | Self::WalkDiagBL | Self::WalkDiagBR => {
                (0.96 + 0.14 * speed_mps).clamp(0.96, 1.32)
            }
            Self::StrafeLeft | Self::StrafeRight => (1.02 + 0.15 * speed_mps).clamp(1.02, 1.44),
            Self::WalkFwd | Self::WalkDiagFL | Self::WalkDiagFR => {
                (1.18 + 0.15 * speed_mps).clamp(1.28, 1.52)
            }
            Self::TurnLeft45 | Self::TurnRight45 | Self::TurnLeft90 | Self::TurnRight90 => {
                (1.20 + 0.18 * speed_mps).clamp(1.26, 1.78)
            }
            Self::Pivot180 => 0.92,
            Self::JogFwd => (1.55 + 0.24 * speed_mps).clamp(2.15, 2.55),
            Self::SprintFwd => (1.75 + 0.27 * speed_mps).clamp(2.95, 3.50),
        };
        base * stature_scale.clamp(0.78, 1.25)
    }
}

/// Precomputed motion frame inside the Holden Motion Matching database.
#[derive(Clone, Copy, Debug)]
pub struct MotionDbFrame {
    pub clip: MotionClipKind,
    pub frame_in_clip: u16,
    pub clip_len: u16,
    pub crouch_bias_m: f32,
    pub martial_guard_weight: f32,
    pub nominal_speed_mps: f32,
    pub feature_raw: [f32; MM_FEATURE_DIM],
    pub feature_norm: [f32; MM_FEATURE_DIM],
}

/// Consecutive frames of one clip. A constant 12-component trajectory
/// contributes the very same leading sum to every phase of the stride.
#[derive(Clone, Debug)]
struct ClipBounds {
    blocks: std::ops::Range<usize>,
    clip: MotionClipKind,
    fixed_trajectory: Option<[f32; 12]>,
}

#[derive(Clone, Copy, Debug)]
struct MotionBlockAabb {
    start: usize,
    end: usize,
    min_feat: [f32; MM_FEATURE_DIM],
    max_feat: [f32; MM_FEATURE_DIM],
}

/// Add squared deltas in feature order. A precomputed trajectory can
/// stand in for the same prefix on every frame of a clip, without
/// changing float rounding or the ordering of ties.
#[inline]
fn add_distance<const START: usize, const N: usize>(
    query: &[f32; MM_FEATURE_DIM],
    row: &[f32; N],
    mut cost: f32,
) -> f32 {
    let mut d = START;
    while d < N {
        let delta = query[d] - row[d];
        cost += delta * delta;
        d += 1;
    }
    cost
}

impl MotionBlockAabb {
    #[inline]
    fn lower_bound(&self, q: &[f32; MM_FEATURE_DIM], mut cost: f32, from: usize, to: usize) -> f32 {
        let mut d = from;
        while d < to {
            let distance = q[d] - q[d].clamp(self.min_feat[d], self.max_feat[d]);
            cost += distance * distance;
            d += 1;
        }
        cost
    }
}

/// Perceptual Holden feature weights emphasizing future trajectory (`pos` + `facing`) and hip
/// velocity (including vertical stair velocity!) while maintaining foot pose continuity.
const MM_WEIGHTS: [f32; MM_FEATURE_DIM] = [
    // Future trajectory local XZ positions at +20, +40, +60 ticks
    1.8, 1.8, 2.2, 2.2, 2.4, 2.4,
    // Future trajectory local facing XZ at +20, +40, +60 ticks
    1.4, 1.4, 1.7, 1.7, 2.0, 2.0, // Current L/R foot local XYZ positions
    1.0, 0.75, 1.0, 1.0, 0.75, 1.0, // Current L/R foot local XYZ velocities
    0.70, 0.50, 0.70, 0.70, 0.50, 0.70,
    // Current hip/pelvis local XYZ velocity (Y separates stair ascent/descent cleanly!)
    1.6, 1.8, 1.6,
];

/// Motion database for 22 calibrated clips and 1,260 frames
/// with standardized features and a two-level index over clips and stride phases.
#[derive(Clone, Debug)]
pub struct MotionDatabase {
    pub frames: Vec<MotionDbFrame>,
    blocks: Vec<MotionBlockAabb>,
    clips: Vec<ClipBounds>,
    pub feat_mean: [f32; MM_FEATURE_DIM],
    pub feat_inv_std_w: [f32; MM_FEATURE_DIM],
}

impl Default for MotionDatabase {
    fn default() -> Self {
        Self::build()
    }
}

/// Shared read-only Bevy resource holding one workspace-wide [`MotionDatabase`] for all actors.
#[derive(Resource, Clone, Debug, Default)]
pub struct SharedMotionDatabase(pub MotionDatabase);

impl MotionDatabase {
    /// Builds the deterministic 22-clip 8-way + speed-ladder + turn-in-place + stairs database.
    pub fn build() -> Self {
        let mut frames = Vec::with_capacity(1_360);

        for clip in MotionClipKind::ALL {
            let (clip_len, local_vel_base, turn_rate_base, crouch_bias, martial_w, freq_hz) =
                match clip {
                    MotionClipKind::IdleBreath => {
                        (60u16, Vec3::ZERO, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32)
                    }
                    MotionClipKind::TurnInPlaceLeft => (48, Vec3::ZERO, 1.75, 0.0, 0.10, 0.90),
                    MotionClipKind::TurnInPlaceRight => (48, Vec3::ZERO, -1.75, 0.0, 0.10, 0.90),
                    MotionClipKind::StartAnticipation => {
                        (42, Vec3::new(0.0, 0.0, 0.85), 0.0, 0.008, 0.08, 0.95)
                    }
                    MotionClipKind::WalkFwd => {
                        (60, Vec3::new(0.0, 0.0, 1.55), 0.0, 0.0, 0.08, 1.00)
                    }
                    MotionClipKind::JogFwd => {
                        (60, Vec3::new(0.0, 0.0, 3.60), 0.0, 0.014, 0.25, 1.42)
                    }
                    MotionClipKind::SprintFwd => {
                        (60, Vec3::new(0.0, 0.0, 5.80), 0.0, 0.028, 0.40, 1.75)
                    }
                    MotionClipKind::WalkDiagFL => {
                        (60, Vec3::new(1.05, 0.0, 1.25), 0.10, 0.016, 0.25, 1.05)
                    }
                    MotionClipKind::WalkDiagFR => {
                        (60, Vec3::new(-1.05, 0.0, 1.25), -0.10, 0.016, 0.25, 1.05)
                    }
                    MotionClipKind::WalkDiagBL => {
                        (60, Vec3::new(0.85, 0.0, -0.95), -0.08, 0.022, 0.35, 1.00)
                    }
                    MotionClipKind::WalkDiagBR => {
                        (60, Vec3::new(-0.85, 0.0, -0.95), 0.08, 0.022, 0.35, 1.00)
                    }
                    MotionClipKind::StrafeLeft => {
                        (60, Vec3::new(2.15, 0.0, 0.25), 0.35, 0.034, 0.60, 1.22)
                    }
                    MotionClipKind::StrafeRight => {
                        (60, Vec3::new(-2.15, 0.0, 0.25), -0.35, 0.034, 0.60, 1.22)
                    }
                    MotionClipKind::Backpedal => {
                        (60, Vec3::new(0.0, 0.0, -1.30), 0.0, 0.024, 0.40, 1.04)
                    }
                    MotionClipKind::TurnLeft45 => {
                        (60, Vec3::new(0.32, 0.0, 2.05), 0.62, 0.020, 0.30, 1.15)
                    }
                    MotionClipKind::TurnRight45 => {
                        (60, Vec3::new(-0.32, 0.0, 2.05), -0.62, 0.020, 0.30, 1.15)
                    }
                    MotionClipKind::TurnLeft90 => {
                        (60, Vec3::new(0.52, 0.0, 2.25), 1.15, 0.030, 0.45, 1.22)
                    }
                    MotionClipKind::TurnRight90 => {
                        (60, Vec3::new(-0.52, 0.0, 2.25), -1.15, 0.030, 0.45, 1.22)
                    }
                    MotionClipKind::Pivot180 => {
                        (54, Vec3::new(0.18, 0.0, 0.40), 3.35, 0.048, 0.70, 1.15)
                    }
                    MotionClipKind::StopSettle => {
                        (48, Vec3::new(0.0, 0.0, 0.45), 0.0, 0.012, 0.06, 0.72)
                    }
                    MotionClipKind::StairAscend => {
                        (60, Vec3::new(0.0, 0.78, 1.45), 0.0, 0.026, 0.12, 1.12)
                    }
                    MotionClipKind::StairDescend => {
                        (60, Vec3::new(0.0, -0.78, 1.45), 0.0, 0.032, 0.12, 1.15)
                    }
                };

            for f in 0..clip_len {
                let u = f as f32 / clip_len as f32;
                let (vel_now, omega_now) = match clip {
                    MotionClipKind::StartAnticipation => {
                        let ramp = (u / 0.65).clamp(0.0, 1.0);
                        (local_vel_base * (ramp * ramp), 0.0)
                    }
                    MotionClipKind::StopSettle => {
                        let decel = (1.0 - u * 0.85).clamp(0.15, 1.0);
                        (local_vel_base * decel, 0.0)
                    }
                    MotionClipKind::Pivot180 => {
                        let bell = (u * PI).sin();
                        (
                            local_vel_base * (1.0 - 0.65 * bell),
                            turn_rate_base * (0.45 + 0.85 * bell),
                        )
                    }
                    _ => (local_vel_base, turn_rate_base),
                };

                let phase = if freq_hz > 0.01 {
                    (u * freq_hz).fract()
                } else {
                    0.0
                };
                let speed = Vec2::new(vel_now.x, vel_now.z).length();
                let feat = synthesize_clip_feature(clip, phase, vel_now, omega_now, speed);

                frames.push(MotionDbFrame {
                    clip,
                    frame_in_clip: f,
                    clip_len,
                    crouch_bias_m: crouch_bias,
                    martial_guard_weight: martial_w,
                    nominal_speed_mps: Vec2::new(local_vel_base.x, local_vel_base.z).length(),
                    feature_raw: feat,
                    feature_norm: [0.0; MM_FEATURE_DIM],
                });
            }
        }

        // Standardize features (exact Holden 2020 Z-score + perceptual weights).
        let n = frames.len().max(1) as f32;
        let mut mean = [0.0_f32; MM_FEATURE_DIM];
        for fr in &frames {
            for (m, &val) in mean.iter_mut().zip(&fr.feature_raw) {
                *m += val;
            }
        }
        for m in &mut mean {
            *m /= n;
        }
        let mut var = [0.0_f32; MM_FEATURE_DIM];
        for fr in &frames {
            for ((v, &val), &m) in var.iter_mut().zip(&fr.feature_raw).zip(&mean) {
                let diff = val - m;
                *v += diff * diff;
            }
        }
        let mut inv_std_w = [1.0_f32; MM_FEATURE_DIM];
        for ((slot, &v), &w) in inv_std_w.iter_mut().zip(&var).zip(&MM_WEIGHTS) {
            let std = (v / n).sqrt().max(0.08);
            *slot = w / std;
        }
        for fr in &mut frames {
            for (((dst, &raw), &m), &isw) in fr
                .feature_norm
                .iter_mut()
                .zip(&fr.feature_raw)
                .zip(&mean)
                .zip(&inv_std_w)
            {
                *dst = (raw - m) * isw;
            }
        }

        // Never let a phase block straddle a clip boundary. In particular
        // sprint and walk should not widen one another's trajectory bounds.
        const BLOCK_LEN: usize = 15;
        let mut clips = Vec::with_capacity(MotionClipKind::ALL.len());
        let mut blocks = Vec::with_capacity(frames.len().div_ceil(BLOCK_LEN));
        let mut first = 0;
        for take in frames.chunk_by(|a, b| a.clip == b.clip) {
            let start_block = blocks.len();
            let front: [f32; 12] = take[0].feature_norm[..12].try_into().unwrap();
            let fixed_trajectory = take
                .iter()
                .all(|f| f.feature_norm[..12] == front)
                .then_some(front);
            for group in take.chunks(BLOCK_LEN) {
                let mut lo = group[0].feature_norm;
                let mut hi = lo;
                for fr in &group[1..] {
                    for d in 0..MM_FEATURE_DIM {
                        lo[d] = lo[d].min(fr.feature_norm[d]);
                        hi[d] = hi[d].max(fr.feature_norm[d]);
                    }
                }
                blocks.push(MotionBlockAabb {
                    start: first,
                    end: first + group.len(),
                    min_feat: lo,
                    max_feat: hi,
                });
                first += group.len();
            }
            clips.push(ClipBounds {
                clip: take[0].clip,
                blocks: start_block..blocks.len(),
                fixed_trajectory,
            });
        }

        Self {
            frames,
            blocks,
            clips,
            feat_mean: mean,
            feat_inv_std_w: inv_std_w,
        }
    }

    /// Zero-allocation stack-only AABB-pruned nearest-neighbor Holden feature-space query!
    /// Returns `(best_index, best_cost_sq)`.
    #[inline]
    pub fn search_nearest(
        &self,
        raw_query: &[f32; MM_FEATURE_DIM],
        current_idx: usize,
        continuation_bonus: f32,
        preferred_clip: Option<MotionClipKind>,
        intent_bonus: f32,
    ) -> (usize, f32) {
        let mut q_norm = [0.0_f32; MM_FEATURE_DIM];
        for d in 0..MM_FEATURE_DIM {
            q_norm[d] = (raw_query[d] - self.feat_mean[d]) * self.feat_inv_std_w[d];
        }

        let seed_idx = current_idx.min(self.frames.len().saturating_sub(1));
        let mut best_idx = seed_idx;
        let eval_adj = |idx: usize| -> f32 {
            let fr = &self.frames[idx];
            let mut c = add_distance::<0, _>(&q_norm, &fr.feature_norm, 0.);
            if idx == seed_idx || idx == seed_idx + 1 {
                c -= continuation_bonus;
            }
            if preferred_clip == Some(fr.clip) {
                c -= intent_bonus;
            }
            c
        };
        let mut best_cost = eval_adj(seed_idx);
        if seed_idx + 1 < self.frames.len() {
            let c_next = eval_adj(seed_idx + 1);
            if c_next < best_cost {
                best_cost = c_next;
                best_idx = seed_idx + 1;
            }
        }

        // The seed and successor were both evaluated above. All remaining
        // candidates within one clip have the same intent bonus. Compare
        // after subtracting it so a rounded sum cannot prune a closer pose.
        for take in &self.clips {
            let bonus = if Some(take.clip) == preferred_clip {
                intent_bonus
            } else {
                0.
            };
            let mut leading = 0.0;
            let fixed = take.fixed_trajectory.is_some();
            if let Some(front) = &take.fixed_trajectory {
                leading = add_distance::<0, _>(&q_norm, front, 0.);
                if leading - bonus >= best_cost {
                    continue;
                }
            }
            for blk in &self.blocks[take.blocks.clone()] {
                let lower = if fixed {
                    leading
                } else {
                    blk.lower_bound(&q_norm, 0., 0, 12)
                };
                if lower - bonus >= best_cost
                    || blk.lower_bound(&q_norm, lower, 12, MM_FEATURE_DIM) - bonus >= best_cost
                {
                    continue;
                }
                for (offset, fr) in self.frames[blk.start..blk.end].iter().enumerate() {
                    let idx = blk.start + offset;
                    if idx == seed_idx || idx == seed_idx + 1 {
                        continue;
                    }
                    let cost = if fixed {
                        add_distance::<12, _>(&q_norm, &fr.feature_norm, leading)
                    } else {
                        add_distance::<0, _>(&q_norm, &fr.feature_norm, 0.)
                    } - bonus;
                    if cost < best_cost {
                        best_cost = cost;
                        best_idx = idx;
                    }
                }
            }
        }
        (best_idx, best_cost.max(0.0))
    }
}

/// Builds a live 27-D Holden feature query strictly on the stack from live character velocity,
/// angular rate, desired heading, and current foot positions/velocities (ZERO choreography coupling!).
#[allow(clippy::too_many_arguments)]
pub fn build_live_query(
    local_vel: Vec3,
    facing_omega: f32,
    desired_yaw_delta: f32,
    intent: LocoIntent,
    l_foot_local_pos: Vec3,
    r_foot_local_pos: Vec3,
    l_foot_local_vel: Vec3,
    r_foot_local_vel: Vec3,
) -> [f32; MM_FEATURE_DIM] {
    let mut q = [0.0_f32; MM_FEATURE_DIM];
    let horizons = [20.0_f32 / 60.0, 40.0_f32 / 60.0, 1.0_f32];
    let eff_omega = if facing_omega.abs() > 0.08 {
        facing_omega
    } else if desired_yaw_delta.abs() > 0.12 {
        (desired_yaw_delta / 0.55).clamp(-3.6, 3.6)
    } else {
        0.0
    };

    for (hi, &t) in horizons.iter().enumerate() {
        let (eff_v, yaw_t) = match intent {
            LocoIntent::Start => {
                let ramp = (t / 0.55).min(1.0);
                let spd = Vec2::new(local_vel.x, local_vel.z).length().max(1.25);
                (
                    Vec3::new(local_vel.x, local_vel.y, local_vel.z.max(spd * ramp)),
                    eff_omega * t,
                )
            }
            LocoIntent::StopSettle => (local_vel * (1.0 - t * 0.90).max(0.0), eff_omega * t * 0.3),
            LocoIntent::Pivot180 => {
                let yaw =
                    (eff_omega.signum().max(-1.0) * (eff_omega.abs().max(3.2)) * t).clamp(-PI, PI);
                q[hi * 2] = yaw.sin() * 0.24;
                q[hi * 2 + 1] = (1.0 - yaw.cos()) * 0.14 - (t - 0.55).max(0.0) * 1.25;
                q[6 + hi * 2] = yaw.sin();
                q[6 + hi * 2 + 1] = yaw.cos();
                continue;
            }
            _ => (local_vel, (eff_omega * t).clamp(-PI, PI)),
        };

        let (px, pz) = if eff_omega.abs() > 1e-3 && !matches!(intent, LocoIntent::StopSettle) {
            let s = yaw_t.sin();
            let c = yaw_t.cos();
            let int_c = s / eff_omega;
            let int_s = (1.0 - c) / eff_omega;
            (
                eff_v.x * int_c + eff_v.z * int_s,
                -eff_v.x * int_s + eff_v.z * int_c,
            )
        } else {
            (eff_v.x * t, eff_v.z * t)
        };
        q[hi * 2] = px;
        q[hi * 2 + 1] = pz;
        q[6 + hi * 2] = yaw_t.sin();
        q[6 + hi * 2 + 1] = yaw_t.cos();
    }

    q[12] = l_foot_local_pos.x;
    q[13] = l_foot_local_pos.y;
    q[14] = l_foot_local_pos.z;
    q[15] = r_foot_local_pos.x;
    q[16] = r_foot_local_pos.y;
    q[17] = r_foot_local_pos.z;

    q[18] = l_foot_local_vel.x;
    q[19] = l_foot_local_vel.y;
    q[20] = l_foot_local_vel.z;
    q[21] = r_foot_local_vel.x;
    q[22] = r_foot_local_vel.y;
    q[23] = r_foot_local_vel.z;

    q[24] = local_vel.x;
    q[25] = local_vel.y;
    q[26] = local_vel.z;
    q
}

/// Synthesizes a physically consistent 27-D Holden feature vector for a database frame.
pub fn synthesize_clip_feature(
    clip: MotionClipKind,
    phase: f32,
    local_vel: Vec3,
    omega: f32,
    speed: f32,
) -> [f32; MM_FEATURE_DIM] {
    let mut f = [0.0_f32; MM_FEATURE_DIM];
    let horizons = [20.0_f32 / 60.0, 40.0_f32 / 60.0, 1.0_f32];
    for (hi, &t) in horizons.iter().enumerate() {
        let (eff_v, eff_w) = match clip {
            MotionClipKind::StartAnticipation => {
                (Vec3::new(0.0, 0.0, 1.55 * (t / 0.80).min(1.0)), 0.0)
            }
            MotionClipKind::StopSettle => {
                (Vec3::new(0.0, 0.0, local_vel.z * (1.0 - t).max(0.0)), 0.0)
            }
            MotionClipKind::Pivot180 => {
                let yaw_t = (omega * t).min(PI);
                let px = yaw_t.sin() * 0.24;
                let pz = (1.0 - yaw_t.cos()) * 0.14 - (t - 0.55).max(0.0) * 1.25;
                f[hi * 2] = px;
                f[hi * 2 + 1] = pz;
                f[6 + hi * 2] = yaw_t.sin();
                f[6 + hi * 2 + 1] = yaw_t.cos();
                continue;
            }
            _ => (local_vel, omega),
        };
        let yaw_t = (eff_w * t).clamp(-PI, PI);
        let (px, pz) = if eff_w.abs() > 1e-3 {
            let s = yaw_t.sin();
            let c = yaw_t.cos();
            let int_c = s / eff_w;
            let int_s = (1.0 - c) / eff_w;
            (
                eff_v.x * int_c + eff_v.z * int_s,
                -eff_v.x * int_s + eff_v.z * int_c,
            )
        } else {
            (eff_v.x * t, eff_v.z * t)
        };
        f[hi * 2] = px;
        f[hi * 2 + 1] = pz;
        f[6 + hi * 2] = yaw_t.sin();
        f[6 + hi * 2 + 1] = yaw_t.cos();
    }

    let stride_half = (speed * 0.15).clamp(0.0, 0.42);
    let travel_dir = if speed > 0.05 {
        Vec2::new(local_vel.x, local_vel.z) / speed
    } else {
        Vec2::new(0.0, 1.0)
    };
    let ang_l = phase * TAU;
    let ang_r = ang_l + PI;
    let (sl, cl) = ang_l.sin_cos();
    let (sr, cr) = ang_r.sin_cos();

    let lift_scale = (speed / 1.5).clamp(0.0, 1.25);
    f[12] = 0.106 + travel_dir.x * stride_half * cl;
    f[13] = -0.86 + (-sl).max(0.0) * 0.11 * lift_scale;
    f[14] = travel_dir.y * stride_half * cl;

    f[15] = -0.106 + travel_dir.x * stride_half * cr;
    f[16] = -0.86 + (-sr).max(0.0) * 0.11 * lift_scale;
    f[17] = travel_dir.y * stride_half * cr;

    let vel_scale = speed.min(5.0);
    f[18] = -travel_dir.x * vel_scale * sl;
    f[19] = -cl * 0.35 * lift_scale;
    f[20] = -travel_dir.y * vel_scale * sl;
    f[21] = -travel_dir.x * vel_scale * sr;
    f[22] = -cr * 0.35 * lift_scale;
    f[23] = -travel_dir.y * vel_scale * sr;

    f[24] = local_vel.x;
    f[25] = local_vel.y;
    f[26] = local_vel.z;
    f
}

/// Per-actor Motion Matching cursor & hysteresis state.
#[derive(Clone, Debug)]
pub struct MotionMatcherState {
    pub current_db_idx: usize,
    pub current_clip: MotionClipKind,
    pub ticks_since_switch: u32,
    pub clips_seen_mask: u32,
}

impl Default for MotionMatcherState {
    fn default() -> Self {
        Self {
            current_db_idx: 0,
            current_clip: MotionClipKind::IdleBreath,
            ticks_since_switch: 12,
            clips_seen_mask: 1 << (MotionClipKind::IdleBreath as u32),
        }
    }
}

impl MotionMatcherState {
    /// Runs one Motion Matching update against `db`, returning `(matched_frame, switched_clip, search_us)`.
    pub fn update(
        &mut self,
        db: &MotionDatabase,
        raw_query: &[f32; MM_FEATURE_DIM],
        intent: LocoIntent,
        urgent_switch: bool,
    ) -> (MotionDbFrame, bool, f32) {
        self.ticks_since_switch = self.ticks_since_switch.saturating_add(1);
        let preferred_clip = MotionClipKind::preferred_for_intent(intent);
        let preferred = Some(preferred_clip);
        // W18-2: Strong intent affinity across ALL locomotion intents AND immediate exit from
        // `Pivot180` once `intent != LocoIntent::Pivot180` so `matched_clip` NEVER sticks on
        // `pivot180` for 22 frames over bridge crests or strafe exits!
        let leaving_pivot =
            self.current_clip == MotionClipKind::Pivot180 && intent != LocoIntent::Pivot180;
        let continuation_bonus = if leaving_pivot { 0.0 } else { 1.85 };
        let preferred_bonus = match intent {
            LocoIntent::TurnInPlaceLeft
            | LocoIntent::TurnInPlaceRight
            | LocoIntent::Pivot180
            | LocoIntent::Walk
            | LocoIntent::Jog
            | LocoIntent::Sprint => 6.8,
            _ => 5.4,
        };
        let t0 = std::time::Instant::now();
        let (mut best_idx, _cost) = db.search_nearest(
            raw_query,
            self.current_db_idx,
            continuation_bonus,
            preferred,
            preferred_bonus,
        );
        // Never allow `Pivot180` clip to hijack non-pivot walking / bridge-crest movement.
        if db.frames[best_idx].clip == MotionClipKind::Pivot180
            && intent != LocoIntent::Pivot180
            && let Some(pref_idx) = db.frames.iter().position(|f| f.clip == preferred_clip)
        {
            best_idx = pref_idx;
        }
        let search_us = t0.elapsed().as_nanos() as f32 * 0.001;
        let matched = db.frames[best_idx];

        let mut switched = false;
        let min_dwell = if leaving_pivot {
            1
        } else if urgent_switch {
            3
        } else {
            8
        };
        if matched.clip != self.current_clip && self.ticks_since_switch >= min_dwell {
            self.current_clip = matched.clip;
            self.current_db_idx = best_idx;
            self.ticks_since_switch = 0;
            switched = true;
            self.clips_seen_mask |= 1 << (matched.clip as u32);
        } else {
            let cur_fr = db.frames[self.current_db_idx];
            let next_in_clip = (cur_fr.frame_in_clip + 1) % cur_fr.clip_len.max(1);
            let clip_start = self.current_db_idx - cur_fr.frame_in_clip as usize;
            self.current_db_idx = clip_start + next_in_clip as usize;
        }
        (db.frames[self.current_db_idx], switched, search_us)
    }

    pub fn unique_clips_count(&self) -> u32 {
        self.clips_seen_mask.count_ones()
    }
}
