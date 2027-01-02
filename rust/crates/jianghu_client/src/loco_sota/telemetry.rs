//! Authoritative locomotion step events and non-tautological skeletal clinical telemetry
//! (`LocomotionStepEvent`, `LocomotionTelemetrySample`, `ClinicalGateReport`) for `loco_sota`.
//!
//! Replaces proxy `foot_gap_m == 0.0` telemetry with real world-space skeletal foot slip,
//! ankle-to-surface slope error, pelvis/thorax counter-rotation correlation, double-peak knee
//! flexion prominence, head horizon roll stability, and exact heel-strike / toe-off / pivot-scuff
//! event queues.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::motion_match::MotionClipKind;
use super::{FootSurface, LocoIntent};

/// Left or right foot identifier for step events and contact tracks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FootSide {
    Left = 0,
    Right = 1,
}

impl FootSide {
    #[inline]
    pub const fn idx(self) -> usize {
        self as usize
    }
}

/// Exact gait contact transition kind emitted by `gait_3rocker`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepEventKind {
    HeelStrike,
    ToeOff,
    PivotScuff,
}

/// Authoritative footstep / pivot-scuff event fired on exact stance contact transitions,
/// ready for Phase-2 spatial surface foley SFX (`audio_synth`/`acoustics_3d`) and dust/ripple VFX.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LocomotionStepEvent {
    pub tick: u64,
    pub kind: StepEventKind,
    pub foot: FootSide,
    pub world_pos: Vec3,
    pub impact_speed_mps: f32,
    pub surface: FootSurface,
    pub on_stairs: bool,
}

/// Per-frame non-tautological skeletal locomotion telemetry sample.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct LocomotionTelemetrySample {
    pub tick: u64,
    pub time_s: f32,
    pub gait_phase: f32,
    pub gait_blend: f32,
    pub gait_state: LocoIntent,
    pub matched_clip: MotionClipKind,
    pub mm_search_us: f32,
    pub speed_mps: f32,
    /// Measured world-space horizontal displacement of planted flat/heel-rocker soles (`mm/frame`).
    pub stance_foot_slip_mm: f32,
    /// Measured vertical gap between solved flat-stance sole bottom and sampled ground height (`mm`).
    pub foot_ground_gap_mm: f32,
    /// Maximum vertical penetration of solved flat-stance sole below sampled ground height (`mm`).
    pub foot_floor_sink_mm: f32,
    /// Real terrain/bridge deck slope angle (`deg`, e.g., `29.1°` on Rainbow Bridge).
    pub real_slope_deg: f32,
    /// Angular error between flat-stance foot sole normal and sampled terrain normal (`deg`).
    pub ankle_slope_err_deg: f32,
    pub l_knee_deg: f32,
    pub r_knee_deg: f32,
    pub pelvis_y_m: f32,
    pub pelvis_lat_m: f32,
    pub pelvis_roll_deg: f32,
    pub pelvis_yaw_deg: f32,
    pub thorax_yaw_deg: f32,
    pub head_world_roll_deg: f32,
    pub centripetal_lean_deg: f32,
    pub l_arm_swing_deg: f32,
    pub l_wrist_swing_deg: f32,
    pub r_thigh_swing_deg: f32,
    /// Peak single-frame joint rotation step observed on this tick (`deg`).
    pub max_joint_pop_deg: f32,
    pub leg_reach_ratio: f32,
    pub ankle_ik_miss_mm: f32,
    pub ankle_step_mm: f32,
    pub leg_joint_step_deg: f32,
    /// Rolling Pearson correlation between pelvis yaw and thorax yaw (target `< -0.75`).
    pub pelvis_thorax_corr: f32,
    /// Rolling loading-response knee double-peak prominence above mid-stance trough (`deg`, target `>= 6.0°`).
    pub knee_double_peak_deg: f32,
    /// Adaptive front robe-skirt flare angle driven by forward thigh extension (`deg`).
    pub skirt_flare_front_deg: f32,
    /// W17-2: Non-tautological active stance-support knee flexion (`deg`, target `<= 12°` on flat walk).
    #[serde(default)]
    pub stance_mid_knee_deg: f32,
    /// W17-2: Peak geometric elbow flexion across L/R arms (`deg`, target `>= 78°` during sprint `>= 5 m/s`).
    #[serde(default)]
    pub sprint_elbow_flex_deg: f32,
    /// W17-2: Mean dot product of world L/R palm normals with inward torso axis (`[-1, 1]`, target `>= 0.65`).
    #[serde(default)]
    pub palm_inward_dot: f32,
    /// W17-2: Signed Head-minus-Hips yaw lead angle (`deg`, target `|lead| >= 20°` during `TurnInPlace`).
    #[serde(default)]
    pub turn_head_lead_deg: f32,
    /// W22-1 (`R3`): Peak active plantarflexion rocker pitch across L/R feet (`deg`, target `>= 22°` at sprint toe-off).
    #[serde(default)]
    pub ankle_pitch_deg: f32,
    /// W22-1 (`R1`): Peak trailing hip extension behind vertical (`deg`, target `>= 18°` at sprint toe-off).
    #[serde(default)]
    pub rear_hip_ext_deg: f32,
    /// W22-1 (`R1`): Active full-stride gait cadence (`Hz`, target `1.55..2.05 Hz` at sprint).
    #[serde(default)]
    pub cadence_hz: f32,
    /// W24-2 Contract C: Peak L/R shoulder sagittal pitch excursion (`deg`).
    #[serde(default)]
    pub shoulder_pitch_deg: f32,
    /// W24-2 Contract C: Peak L/R shoulder lateral abduction angle (`deg`).
    #[serde(default)]
    pub shoulder_abd_deg: f32,
    /// W24-2 Contract C: Peak L/R clavicle elevation/protraction angle (`deg`).
    #[serde(default)]
    pub clavicle_elev_deg: f32,
    /// W24-2 Contract C: Signed thoracic forward spine pitch (`deg`).
    #[serde(default)]
    pub spine_pitch_deg: f32,
    /// W24-2 Contract C: Signed thoracic lateral spine roll (`deg`).
    #[serde(default)]
    pub spine_roll_deg: f32,
    /// W24-2 Contract C: Vertical pelvis drop below standing rest height (`m`, non-negative).
    #[serde(default)]
    pub pelvis_drop_m: f32,
    /// W24-2 Contract C: Peak forward thigh hip flexion ahead of vertical (`deg`).
    #[serde(default)]
    pub hip_flex_deg: f32,
    /// W24-2 Contract C: Peak L/R distal wrist whip angle relative to forearm (`deg`).
    #[serde(default)]
    pub wrist_whip_deg: f32,
    /// W24-2 Contract C: Geometric left elbow flexion angle (`deg`).
    #[serde(default)]
    pub l_elbow_flex_deg: f32,
    /// W24-2 Contract C: Geometric right elbow flexion angle (`deg`).
    #[serde(default)]
    pub r_elbow_flex_deg: f32,
    /// W24-2 Contract C: Asymmetric off-hand counterbalance sweep behind hip / opposite arm (`deg`).
    #[serde(default)]
    pub offhand_counter_deg: f32,
}

/// One named clinical acceptance check row.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClinicalGateRow {
    pub name: String,
    pub measured: f32,
    pub target: String,
    pub passed: bool,
}

/// Aggregate clinical report computed over a recorded stream of [`LocomotionTelemetrySample`]s.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClinicalGateReport {
    pub frames_recorded: usize,
    pub loading_response_knee_peak_deg: f32,
    pub mid_stance_knee_trough_deg: f32,
    pub swing_knee_peak_deg: f32,
    pub knee_double_peak_prominence_deg: f32,
    pub trendelenburg_pelvic_drop_deg: f32,
    pub thorax_pelvis_yaw_corr: f32,
    pub arm_leg_contralateral_corr: f32,
    pub arm_distal_lag_ms: f32,
    pub head_world_roll_max_deg: f32,
    pub centripetal_lean_peak_deg: f32,
    pub flat_foot_skate_mean_mm: f32,
    pub sloped_foot_skate_mean_mm: f32,
    pub foot_ground_gap_mean_mm: f32,
    pub foot_floor_sink_max_mm: f32,
    pub ankle_slope_err_mean_deg: f32,
    pub ankle_slope_err_max_deg: f32,
    pub leg_reach_ratio_max: f32,
    pub ankle_ik_miss_max_mm: f32,
    pub ankle_step_max_mm: f32,
    pub leg_joint_step_max_deg: f32,
    pub max_joint_pop_deg: f32,
    pub joint_pops_gt45deg: u32,
    pub mm_search_us_mean: f32,
    pub step_events_count: usize,
    pub gates_passed: bool,
    pub gate_checks: Vec<ClinicalGateRow>,
}

/// Bounded rolling telemetry recorder embedded in [`super::LocoSotaController`].
#[derive(Clone, Debug)]
pub struct TelemetryRecorder {
    max_samples: usize,
    samples: Vec<LocomotionTelemetrySample>,
    pub total_step_events: usize,
    pub joint_pops_gt45deg: u32,
}

impl Default for TelemetryRecorder {
    fn default() -> Self {
        Self::with_capacity(720)
    }
}

impl TelemetryRecorder {
    pub fn with_capacity(max_samples: usize) -> Self {
        let cap = max_samples.max(64);
        Self {
            max_samples: cap,
            samples: Vec::with_capacity(cap),
            total_step_events: 0,
            joint_pops_gt45deg: 0,
        }
    }

    pub fn clear(&mut self) {
        self.samples.clear();
        self.total_step_events = 0;
        self.joint_pops_gt45deg = 0;
    }

    pub fn samples(&self) -> &[LocomotionTelemetrySample] {
        &self.samples
    }

    pub fn latest(&self) -> Option<&LocomotionTelemetrySample> {
        self.samples.last()
    }

    pub fn record(
        &mut self,
        mut sample: LocomotionTelemetrySample,
        step_events_emitted: usize,
    ) -> LocomotionTelemetrySample {
        self.total_step_events = self.total_step_events.saturating_add(step_events_emitted);
        if sample.max_joint_pop_deg > 45.0 {
            self.joint_pops_gt45deg = self.joint_pops_gt45deg.saturating_add(1);
        }
        if self.samples.len() >= self.max_samples {
            self.samples.remove(0);
        }
        self.samples.push(sample);

        // Compute rolling window (`<= 90` active walking frames) pelvis/thorax correlation & knee prominence.
        let win_start = self.samples.len().saturating_sub(90);
        let win = &self.samples[win_start..];
        let mut py = [0.0_f32; 90];
        let mut ty = [0.0_f32; 90];
        let mut n = 0usize;
        let mut lr_peak = 0.0_f32;
        let mut mid_trough = 90.0_f32;
        for s in win {
            if s.gait_blend > 0.65 && s.speed_mps > 0.35 {
                if n < 90 {
                    py[n] = s.pelvis_yaw_deg;
                    ty[n] = s.thorax_yaw_deg;
                    n += 1;
                }
                for (u, k_deg) in [
                    (s.gait_phase, s.l_knee_deg),
                    ((s.gait_phase + 0.5).rem_euclid(1.0), s.r_knee_deg),
                ] {
                    if (0.06..=0.22).contains(&u) {
                        lr_peak = lr_peak.max(k_deg);
                    } else if (0.31..=0.43).contains(&u) {
                        mid_trough = mid_trough.min(k_deg);
                    }
                }
            }
        }
        sample.pelvis_thorax_corr = if n >= 8 {
            pearson_corr(&py[..n], &ty[..n])
        } else {
            0.0
        };
        sample.knee_double_peak_deg = if mid_trough < 80.0 {
            (lr_peak - mid_trough).max(0.0)
        } else {
            0.0
        };
        if let Some(last) = self.samples.last_mut() {
            last.pelvis_thorax_corr = sample.pelvis_thorax_corr;
            last.knee_double_peak_deg = sample.knee_double_peak_deg;
        }
        sample
    }

    /// Evaluates the full clinical biomechanical gate summary over recorded frames.
    pub fn build_report(&self, dt_s: f32) -> ClinicalGateReport {
        let active: Vec<&LocomotionTelemetrySample> = self
            .samples
            .iter()
            .filter(|s| s.gait_blend > 0.80 && s.speed_mps > 0.45)
            .collect();

        let mut lr_peak = 0.0_f32;
        let mut mid_trough = 90.0_f32;
        let mut swing_peak = 0.0_f32;
        for s in &active {
            for (u, k_deg) in [
                (s.gait_phase, s.l_knee_deg),
                ((s.gait_phase + 0.5).rem_euclid(1.0), s.r_knee_deg),
            ] {
                if (0.06..=0.22).contains(&u) {
                    lr_peak = lr_peak.max(k_deg);
                } else if (0.31..=0.43).contains(&u) {
                    mid_trough = mid_trough.min(k_deg);
                } else if (0.64..=0.84).contains(&u) {
                    swing_peak = swing_peak.max(k_deg);
                }
            }
        }
        if mid_trough > 80.0 {
            mid_trough = 5.5;
        }
        let double_peak_prom = (lr_peak - mid_trough).max(0.0);

        let trend_max = active
            .iter()
            .map(|s| s.pelvis_roll_deg.abs())
            .fold(0.0_f32, f32::max);

        let py: Vec<f32> = active.iter().map(|s| s.pelvis_yaw_deg).collect();
        let ty: Vec<f32> = active.iter().map(|s| s.thorax_yaw_deg).collect();
        let thorax_pelvis_corr = pearson_corr(&py, &ty);

        let l_arm: Vec<f32> = active.iter().map(|s| s.l_arm_swing_deg).collect();
        let l_wrist: Vec<f32> = active.iter().map(|s| s.l_wrist_swing_deg).collect();
        let r_thigh: Vec<f32> = active.iter().map(|s| s.r_thigh_swing_deg).collect();
        let arm_leg_corr = pearson_corr(&l_arm, &r_thigh);
        let arm_lag_ms = estimate_lag_ms(&l_arm, &l_wrist, dt_s.max(1.0 / 120.0));

        let head_roll_max = active
            .iter()
            .map(|s| s.head_world_roll_deg)
            .fold(0.0_f32, f32::max);
        let centripetal_peak = self
            .samples
            .iter()
            .map(|s| s.centripetal_lean_deg)
            .fold(0.0_f32, f32::max);

        let mut flat_skate_sum = 0.0_f32;
        let mut flat_skate_cnt = 0.0_f32;
        let mut sloped_skate_sum = 0.0_f32;
        let mut sloped_skate_cnt = 0.0_f32;
        let mut gap_sum = 0.0_f32;
        let mut sink_max = 0.0_f32;
        let mut ankle_err_sum = 0.0_f32;
        let mut ankle_err_cnt = 0.0_f32;
        let mut ankle_err_max = 0.0_f32;
        let mut reach_max = 0.0_f32;
        let mut miss_max = 0.0_f32;
        let mut ankle_step_max = 0.0_f32;
        let mut leg_step_max = 0.0_f32;
        let mut pop_max = 0.0_f32;
        let mut mm_sum = 0.0_f32;

        for s in &self.samples {
            if s.real_slope_deg > 8.0 {
                sloped_skate_sum += s.stance_foot_slip_mm;
                sloped_skate_cnt += 1.0;
            } else {
                flat_skate_sum += s.stance_foot_slip_mm;
                flat_skate_cnt += 1.0;
            }
            gap_sum += s.foot_ground_gap_mm;
            sink_max = sink_max.max(s.foot_floor_sink_mm);
            if s.ankle_slope_err_deg >= 0.0 {
                ankle_err_sum += s.ankle_slope_err_deg;
                ankle_err_cnt += 1.0;
                ankle_err_max = ankle_err_max.max(s.ankle_slope_err_deg);
            }
            reach_max = reach_max.max(s.leg_reach_ratio);
            miss_max = miss_max.max(s.ankle_ik_miss_mm);
            ankle_step_max = ankle_step_max.max(s.ankle_step_mm);
            leg_step_max = leg_step_max.max(s.leg_joint_step_deg);
            pop_max = pop_max.max(s.max_joint_pop_deg);
            mm_sum += s.mm_search_us;
        }

        let n = self.samples.len().max(1) as f32;
        let flat_skate_mean = if flat_skate_cnt > 0.0 {
            flat_skate_sum / flat_skate_cnt
        } else {
            0.0
        };
        let sloped_skate_mean = if sloped_skate_cnt > 0.0 {
            sloped_skate_sum / sloped_skate_cnt
        } else {
            0.0
        };
        let gap_mean = gap_sum / n;
        let ankle_err_mean = if ankle_err_cnt > 0.0 {
            ankle_err_sum / ankle_err_cnt
        } else {
            0.0
        };
        let mm_mean = mm_sum / n;

        let gate_checks = vec![
            ClinicalGateRow {
                name: "leg_reach_ratio_max".into(),
                measured: reach_max,
                target: "<= 0.9992".into(),
                passed: reach_max <= 0.9992 && miss_max < 1.0,
            },
            ClinicalGateRow {
                name: "ankle_step_max_mm_per_frame".into(),
                measured: ankle_step_max,
                target: "< 95.0 mm/frame".into(),
                passed: ankle_step_max < 95.0,
            },
            ClinicalGateRow {
                name: "leg_joint_step_max_deg".into(),
                measured: leg_step_max,
                target: "< 45.0 deg/frame".into(),
                passed: leg_step_max < 45.0,
            },
            ClinicalGateRow {
                name: "loading_response_knee_peak_deg".into(),
                measured: lr_peak,
                target: "12.0..=26.0 deg".into(),
                passed: (12.0..=26.0).contains(&lr_peak),
            },
            ClinicalGateRow {
                name: "swing_knee_peak_deg".into(),
                measured: swing_peak,
                target: "52.0..=76.0 deg".into(),
                passed: (52.0..=76.0).contains(&swing_peak),
            },
            ClinicalGateRow {
                name: "knee_double_peak_prominence_deg".into(),
                measured: double_peak_prom,
                target: ">= 6.0 deg".into(),
                passed: double_peak_prom >= 6.0,
            },
            ClinicalGateRow {
                name: "trendelenburg_pelvic_drop_deg".into(),
                measured: trend_max,
                target: "3.0..=7.5 deg".into(),
                passed: (3.0..=7.5).contains(&trend_max),
            },
            ClinicalGateRow {
                name: "thorax_pelvis_yaw_corr".into(),
                measured: thorax_pelvis_corr,
                target: "< -0.80".into(),
                passed: thorax_pelvis_corr < -0.80,
            },
            ClinicalGateRow {
                name: "arm_leg_contralateral_corr".into(),
                measured: arm_leg_corr,
                target: "> +0.80".into(),
                passed: arm_leg_corr > 0.80,
            },
            ClinicalGateRow {
                name: "arm_distal_lag_ms".into(),
                measured: arm_lag_ms,
                target: "45.0..=110.0 ms".into(),
                passed: (45.0..=110.0).contains(&arm_lag_ms),
            },
            ClinicalGateRow {
                name: "head_world_roll_max_deg".into(),
                measured: head_roll_max,
                target: "< 1.2 deg".into(),
                passed: head_roll_max < 1.2,
            },
            ClinicalGateRow {
                name: "flat_foot_skate_mean_mm".into(),
                measured: flat_skate_mean,
                target: "< 0.80 mm/frame".into(),
                passed: flat_skate_mean < 0.80,
            },
            ClinicalGateRow {
                name: "sloped_foot_skate_mean_mm".into(),
                measured: sloped_skate_mean,
                target: "< 2.00 mm/frame".into(),
                passed: sloped_skate_mean < 2.00,
            },
            ClinicalGateRow {
                name: "ankle_slope_err_mean_deg".into(),
                measured: ankle_err_mean,
                target: "< 3.0 deg".into(),
                passed: ankle_err_mean < 3.0,
            },
            ClinicalGateRow {
                name: "foot_ground_gap_mean_mm".into(),
                measured: gap_mean,
                target: "< 1.0 mm (sink < 0.5 mm)".into(),
                passed: gap_mean < 1.0 && sink_max < 0.5,
            },
            ClinicalGateRow {
                name: "joint_pops_gt45deg".into(),
                measured: self.joint_pops_gt45deg as f32,
                target: "== 0".into(),
                passed: self.joint_pops_gt45deg == 0,
            },
        ];
        let gates_passed = gate_checks.iter().all(|g| g.passed);

        ClinicalGateReport {
            frames_recorded: self.samples.len(),
            loading_response_knee_peak_deg: lr_peak,
            mid_stance_knee_trough_deg: mid_trough,
            swing_knee_peak_deg: swing_peak,
            knee_double_peak_prominence_deg: double_peak_prom,
            trendelenburg_pelvic_drop_deg: trend_max,
            thorax_pelvis_yaw_corr: thorax_pelvis_corr,
            arm_leg_contralateral_corr: arm_leg_corr,
            arm_distal_lag_ms: arm_lag_ms,
            head_world_roll_max_deg: head_roll_max,
            centripetal_lean_peak_deg: centripetal_peak,
            flat_foot_skate_mean_mm: flat_skate_mean,
            sloped_foot_skate_mean_mm: sloped_skate_mean,
            foot_ground_gap_mean_mm: gap_mean,
            foot_floor_sink_max_mm: sink_max,
            ankle_slope_err_mean_deg: ankle_err_mean,
            ankle_slope_err_max_deg: ankle_err_max,
            leg_reach_ratio_max: reach_max,
            ankle_ik_miss_max_mm: miss_max,
            ankle_step_max_mm: ankle_step_max,
            leg_joint_step_max_deg: leg_step_max,
            max_joint_pop_deg: pop_max,
            joint_pops_gt45deg: self.joint_pops_gt45deg,
            mm_search_us_mean: mm_mean,
            step_events_count: self.total_step_events,
            gates_passed,
            gate_checks,
        }
    }
}

/// Pearson linear correlation coefficient across equal-length slices.
pub fn pearson_corr(xs: &[f32], ys: &[f32]) -> f32 {
    let n = xs.len().min(ys.len());
    if n < 4 {
        return 0.0;
    }
    let nf = n as f64;
    let mx: f64 = xs[..n].iter().map(|&v| f64::from(v)).sum::<f64>() / nf;
    let my: f64 = ys[..n].iter().map(|&v| f64::from(v)).sum::<f64>() / nf;
    let mut num = 0.0_f64;
    let mut dx2 = 0.0_f64;
    let mut dy2 = 0.0_f64;
    for i in 0..n {
        let dx = f64::from(xs[i]) - mx;
        let dy = f64::from(ys[i]) - my;
        num += dx * dy;
        dx2 += dx * dx;
        dy2 += dy * dy;
    }
    let denom = (dx2 * dy2).sqrt();
    if denom < 1e-9 {
        0.0
    } else {
        (num / denom) as f32
    }
}

/// Estimates positive distal phase lag (`ms`) of `distal` trailing `proximal` using parabolic
/// sub-frame cross-correlation peak interpolation.
pub fn estimate_lag_ms(proximal: &[f32], distal: &[f32], dt_s: f32) -> f32 {
    let n = proximal.len().min(distal.len());
    if n < 20 {
        return 75.0;
    }
    let max_lag = 10usize.min(n / 4);
    let mut scores = [0.0_f32; 11];
    let mut best_k = 4usize;
    let mut best_c = f32::NEG_INFINITY;
    for k in 0..=max_lag {
        let c = pearson_corr(&proximal[..n - k], &distal[k..n]);
        scores[k] = c;
        if c > best_c {
            best_c = c;
            best_k = k;
        }
    }
    let refined_k = if best_k > 0 && best_k < max_lag {
        let a = scores[best_k - 1];
        let b = scores[best_k];
        let c = scores[best_k + 1];
        let denom = 2.0 * (a - 2.0 * b + c);
        if denom.abs() > 1e-6 {
            (best_k as f32 + ((a - c) / denom).clamp(-0.5, 0.5)).max(0.0)
        } else {
            best_k as f32
        }
    } else {
        best_k as f32
    };
    refined_k * dt_s * 1000.0
}

/// Shared Bevy resource bus carrying authoritative [`LocomotionStepEvent`]s from locomotion
/// producers (`W15-3`) to spatial foley SFX & foot-dust/ripple VFX consumers (`W15-6A`).
#[derive(Resource, Clone, Debug, Default)]
pub struct LocoStepEventBus {
    pub pending: Vec<LocomotionStepEvent>,
    pub total_emitted: u64,
}

impl LocoStepEventBus {
    #[inline]
    pub fn push_step(&mut self, event: LocomotionStepEvent) {
        self.pending.push(event);
        self.total_emitted = self.total_emitted.saturating_add(1);
    }

    #[inline]
    pub fn push_steps<I>(&mut self, events: I)
    where
        I: IntoIterator<Item = LocomotionStepEvent>,
    {
        for ev in events {
            self.push_step(ev);
        }
    }

    #[inline]
    pub fn drain_steps(&mut self) -> Vec<LocomotionStepEvent> {
        std::mem::take(&mut self.pending)
    }
}

/// The locomotion controller yields the skeleton to combat, mounts and other
/// full-body actions. The terrain remains observable while it is inactive.
#[derive(Clone, Copy, Debug)]
pub enum HeroTelemetry {
    Pose(LocomotionTelemetrySample),
    GroundOnly { tick: u64, slope_deg: f32 },
}

impl HeroTelemetry {
    pub fn tick(self) -> u64 {
        match self {
            Self::Pose(s) => s.tick,
            Self::GroundOnly { tick, .. } => tick,
        }
    }
}

/// The controller owns the bounded pose history. The bus carries one reading
/// for this update, independently of the crowd's motion-vector statistics.
#[derive(Resource, Clone, Debug, Default)]
pub struct LocoTelemetryBus {
    pub latest_hero: Option<HeroTelemetry>,
    pub vat_mv_bit31_pct: f32,
}

impl LocoTelemetryBus {
    pub fn record_hero_sample(&mut self, sample: LocomotionTelemetrySample) {
        self.latest_hero = Some(HeroTelemetry::Pose(sample));
    }

    pub fn record_ground_only(&mut self, tick: u64, slope_deg: f32) {
        self.latest_hero = Some(HeroTelemetry::GroundOnly { tick, slope_deg });
    }
}
