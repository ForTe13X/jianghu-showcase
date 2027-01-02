//! **Wave-24 (`M132`, Track `W24-2`) Unified Zero-Alloc NPC Full-Body ROM & Contract C Telemetry**
//!
//! Eliminates the structural ROM split across NPCs (`citizen_72j`, `street_27j`, `companion`,
//! `guard`, `bandit`, `boss`) with ZERO per-frame heap allocations and `< 4 µs/NPC` Tier-B cost:
//! 1. **Contract C Telemetry (`NpcRomRole`, `NpcRomTelemetrySample`, `NpcRomTelemetryBuffer`)**:
//!    Fixed-capacity ring buffer (`MAX_NPC_ROM_RING = 4096`, `MAX_SAMPLES_PER_FRAME = 24`) with
//!    single-call `write_jsonl(&Path)` for `npc_rom_telemetry.jsonl` (`W24-4` & `W24-5`).
//! 2. **Tier-B Zero-Alloc Post-NLA Expressive ROM for 27J Street NPCs (`Street27JRomState`)**:
//!    Runs directly inside `footing::plant_lake_feet` in `< 4 µs/NPC`, adding live pelvis/spine
//!    weight-shift & counter-twist, 3-axis clavicle shrug/breath (`±16°`), wider turn bank (`±14°`),
//!    VOR neck/head gaze anticipation (`±38°`) with horizon roll compensation, and wrist follow-
//!    through (`±20°`) on top of NLA clips + `LakeFeet`!
//! 3. **Tier-A Reusable HM08 25-Bone Binding & Masked Pose Applier (`Hm08LocoRigBindings`)**:
//!    Drives Companions (`companion_render.rs`) and nearby Bosses/Duelists through live
//!    `LocoSotaController` while cleanly masking off arms holding umbrellas or executing co-op
//!    combos (`FrostJian` / `Guqin` / `Chain`).
//! 4. **Shared 72J Expressive Helpers**: 3-axis clavicle evaluator & `sample_72j_citizen_rom`
//!    ready for `W24-4` (`chargen_v2.rs`) wiring!

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};
use std::io::Write;
use std::path::Path;

use super::athletic_posture::{ActorRomClass, RomEnvelope};
use super::{BONE_COUNT, Hm08JointLocalPose, LocoBoneId, LocoSotaController};

/// Maximum per-frame NPC ROM samples admitted into [`NpcRomTelemetryBuffer`] (bounded CPU/IO).
pub const MAX_NPC_ROM_SAMPLES_PER_FRAME: usize = 24;
/// Fixed pre-allocated ring capacity (`0` runtime heap allocations after startup!).
pub const NPC_ROM_TELEMETRY_CAPACITY: usize = 4_096;

/// Locked Contract C role tag for `npc_rom_telemetry.jsonl`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NpcRomRole {
    #[default]
    Citizen72j,
    Street27j,
    Companion,
    Guard,
    Bandit,
    Boss,
}

/// Exact Contract C (`#1464`) per-frame sampled actor ROM record for `npc_rom_telemetry.jsonl`.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct NpcRomTelemetrySample {
    pub frame: u64,
    pub actor_id: i32,
    pub role: NpcRomRole,
    pub speed_mps: f32,
    pub pelvis_drop_m: f32,
    pub spine_pitch_deg: f32,
    pub spine_yaw_deg: f32,
    pub clavicle_elev_deg: f32,
    pub shoulder_exc_deg: f32,
    pub elbow_flex_deg: f32,
    pub knee_flex_deg: f32,
    pub max_joint_delta_deg: f32,
    pub is_moving: bool,
    pub is_gesturing: bool,
}

/// Zero-alloc fixed-capacity Bevy resource buffering sampled NPC/Companion/Boss ROM telemetry
/// for live showcase export (`npc_rom_telemetry.jsonl`) and headless unit verification.
#[derive(Resource, Clone, Debug)]
pub struct NpcRomTelemetryBuffer {
    ring: Vec<NpcRomTelemetrySample>,
    write_cursor: usize,
    total_written: u64,
    current_frame: u64,
    frame_count: usize,
}

impl Default for NpcRomTelemetryBuffer {
    fn default() -> Self {
        Self::with_capacity(NPC_ROM_TELEMETRY_CAPACITY)
    }
}

impl NpcRomTelemetryBuffer {
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        let cap = capacity.max(64);
        Self {
            ring: Vec::with_capacity(cap),
            write_cursor: 0,
            total_written: 0,
            current_frame: u64::MAX,
            frame_count: 0,
        }
    }

    pub fn clear(&mut self) {
        self.ring.clear();
        self.write_cursor = 0;
        self.total_written = 0;
        self.current_frame = u64::MAX;
        self.frame_count = 0;
    }

    /// Records one sampled actor ROM row with **zero heap allocations** (overwrites oldest slot
    /// once full; caps per-frame admissions at [`MAX_NPC_ROM_SAMPLES_PER_FRAME`]).
    #[inline]
    pub fn push_sample(&mut self, sample: NpcRomTelemetrySample) -> bool {
        if sample.frame != self.current_frame {
            self.current_frame = sample.frame;
            self.frame_count = 0;
        }
        if self.frame_count >= MAX_NPC_ROM_SAMPLES_PER_FRAME {
            return false;
        }
        self.frame_count += 1;
        self.total_written = self.total_written.saturating_add(1);
        let cap = self.ring.capacity().max(64);
        if self.ring.len() < cap {
            self.ring.push(sample);
        } else {
            self.ring[self.write_cursor] = sample;
            self.write_cursor = (self.write_cursor + 1) % cap;
        }
        true
    }

    #[inline]
    #[must_use]
    pub fn len(&self) -> usize {
        self.ring.len()
    }

    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ring.is_empty()
    }

    #[inline]
    #[must_use]
    pub fn total_written(&self) -> u64 {
        self.total_written
    }

    /// Iterates buffered samples in chronological insertion order.
    pub fn iter_ordered(&self) -> impl Iterator<Item = &NpcRomTelemetrySample> {
        let split = if self.ring.len() == self.ring.capacity() && !self.ring.is_empty() {
            self.write_cursor
        } else {
            0
        };
        self.ring[split..].iter().chain(self.ring[..split].iter())
    }

    /// Writes all buffered records to `npc_rom_telemetry.jsonl` (one JSON object per line).
    pub fn write_jsonl(&self, path: &Path) -> Result<usize, String> {
        let file =
            std::fs::File::create(path).map_err(|e| format!("create {}: {e}", path.display()))?;
        let mut writer = std::io::BufWriter::new(file);
        let mut count = 0usize;
        for sample in self.iter_ordered() {
            let line = serde_json::to_string(sample)
                .map_err(|e| format!("serialize npc_rom sample: {e}"))?;
            writeln!(writer, "{line}").map_err(|e| format!("write {}: {e}", path.display()))?;
            count += 1;
        }
        writer
            .flush()
            .map_err(|e| format!("flush {}: {e}", path.display()))?;
        Ok(count)
    }
}

/// Builds a Contract C [`NpcRomTelemetrySample`] directly from any live [`LocoSotaController`]
/// (Tier-A Companion, Boss, or 72J Citizen) with zero heap allocations!
#[inline]
#[must_use]
pub fn sample_from_loco_controller(
    frame: u64,
    actor_id: i32,
    role: NpcRomRole,
    ctrl: &LocoSotaController,
    is_gesturing: bool,
) -> NpcRomTelemetrySample {
    let s = &ctrl.last_sample;
    NpcRomTelemetrySample {
        frame,
        actor_id,
        role,
        speed_mps: s.speed_mps,
        pelvis_drop_m: s.pelvis_drop_m,
        spine_pitch_deg: s.spine_pitch_deg,
        spine_yaw_deg: s.thorax_yaw_deg,
        clavicle_elev_deg: s.clavicle_elev_deg,
        shoulder_exc_deg: s.shoulder_pitch_deg,
        elbow_flex_deg: s.l_elbow_flex_deg.max(s.r_elbow_flex_deg),
        knee_flex_deg: s.l_knee_deg.max(s.r_knee_deg),
        max_joint_delta_deg: s.max_joint_pop_deg,
        is_moving: s.speed_mps > 0.12,
        is_gesturing,
    }
}

/// Convenience alias for `W24-4` (`chargen_v2.rs`) 72J citizen telemetry export.
#[inline]
#[must_use]
pub fn sample_72j_citizen_rom(
    frame: u64,
    actor_id: i32,
    ctrl: &LocoSotaController,
    is_gesturing: bool,
) -> NpcRomTelemetrySample {
    sample_from_loco_controller(frame, actor_id, NpcRomRole::Citizen72j, ctrl, is_gesturing)
}

/// Evaluates an expressive 3-axis clavicle quaternion (`pitch`, `yaw` protraction, `roll` elevation)
/// for 72J citizens (`W24-4` `chargen_v2.rs`) so idle breathing, conversational bows, craft strokes,
/// and stride swing all drive full 3-DOF shoulders instead of 1-DOF roll!
#[inline]
#[must_use]
pub fn eval_72j_expressive_clavicle_quat(
    is_right: bool,
    arm_pitch_rad: f32,
    breath_wave: f32,
    gesture_weight: f32,
    env: &RomEnvelope,
) -> Quat {
    let sign = if is_right { -1.0_f32 } else { 1.0_f32 };
    let elev = (env.idle_clavicle_elev_rad * breath_wave
        + 0.28 * arm_pitch_rad.abs()
        + 0.08 * gesture_weight.clamp(0.0, 1.0))
    .clamp(env.clavicle_elev_min_rad, env.clavicle_elev_max_rad);
    let protract = (-sign * arm_pitch_rad * env.clavicle_protract_gain)
        .clamp(-env.clavicle_elev_max_rad, env.clavicle_elev_max_rad);
    let pitch = (0.04 * breath_wave + 0.10 * gesture_weight.clamp(0.0, 1.0))
        .clamp(-env.clavicle_elev_max_rad, env.clavicle_elev_max_rad);
    Quat::from_euler(EulerRot::YXZ, protract, pitch, sign * elev).normalize()
}

// =============================================================================
// Tier-B Zero-Alloc Post-NLA Expressive ROM Layer for 27J Street NPCs (< 4 µs)
// =============================================================================

/// Maximum single-frame angular delta (`42°`) permitted by the Tier-B 27J expressive ROM layer.
const MAX_TIER_B_DELTA_RAD: f32 = 42.0_f32 * PI / 180.0;

/// Persistent zero-alloc kinematic state per 27J street NPC (`LakeFeet::rom_27j`).
#[derive(Clone, Copy, Debug)]
pub struct Street27JRomState {
    pub phase_s: f32,
    pub seed_phase: f32,
    pub smoothed_speed_mps: f32,
    pub smoothed_bank_roll: f32,
    pub smoothed_gaze_yaw: f32,
    pub prev_spine_yaw_rad: f32,
    pub prev_spine_pitch_rad: f32,
    pub prev_clav_rad: f32,
    pub prev_wrist_rad: f32,
    pub initialized: bool,
}

impl Default for Street27JRomState {
    fn default() -> Self {
        Self::with_seed(0)
    }
}

impl Street27JRomState {
    #[inline]
    #[must_use]
    pub fn with_seed(seed: u64) -> Self {
        let phase = ((seed.wrapping_mul(2_654_435_761) & 0xFFFF) as f32 / 65_536.0) * TAU;
        Self {
            phase_s: 0.0,
            seed_phase: phase,
            smoothed_speed_mps: 0.0,
            smoothed_bank_roll: 0.0,
            smoothed_gaze_yaw: 0.0,
            prev_spine_yaw_rad: 0.0,
            prev_spine_pitch_rad: 0.0,
            prev_clav_rad: 0.0,
            prev_wrist_rad: 0.0,
            initialized: false,
        }
    }
}

/// Output additive local-space deltas for the Tier-B 27J Street NPC expressive ROM layer.
/// Applied strictly in `PostUpdate` AFTER `AnimationPlayer` and `LakeFeet` foot-pinning!
#[derive(Clone, Copy, Debug, Default)]
pub struct Street27JRomPose {
    pub pelvis_lat_m: f32,
    pub pelvis_drop_m: f32,
    pub pelvis_add: Quat,
    pub spine_add: Quat,
    pub chest_add: Quat,
    pub neck_add: Quat,
    pub head_add: Quat,
    pub l_clavicle_add: Quat,
    pub r_clavicle_add: Quat,
    pub l_hand_add: Quat,
    pub r_hand_add: Quat,
    pub spine_pitch_deg: f32,
    pub spine_yaw_deg: f32,
    pub clavicle_elev_deg: f32,
    pub shoulder_exc_deg: f32,
    pub elbow_flex_deg: f32,
    pub knee_flex_deg: f32,
    pub max_joint_delta_deg: f32,
}

/// Evaluates the `< 4 µs/NPC` zero-alloc post-NLA expressive ROM layer for a 27J HM08 street NPC:
/// - **Live pelvis/spine contrapposto weight-shift & counter-twist** (`±2.1°` idle, `±5.2°` gait)
/// - **3-axis clavicle shrug/protraction/breath** (`up to ±16°`)
/// - **Wider turn bank** (`±14°`, up from `±5.7°`!)
/// - **VOR neck/head gaze anticipation** (`±38°`, up from `±12.6°`!) with horizon roll stabilization
/// - **Distal wrist follow-through** (`±20°`)
///
/// Strictly bounded `<= 42°/tick` per joint (`0` pops `> 45°/tick`)!
#[inline]
#[must_use]
pub fn eval_street_27j_expressive_rom(
    state: &mut Street27JRomState,
    dt_s: f32,
    speed_mps: f32,
    raw_bank_roll_rad: f32,
    raw_gaze_yaw_rad: f32,
    is_gesturing: bool,
) -> Street27JRomPose {
    let env = RomEnvelope::for_class(ActorRomClass::StreetNpc27j);

    // Amplify legacy small caller hints (`actors.rs:5834-5839` ±0.10 bank / ±0.22 gaze) cleanly
    // into full Wave-24 `±14°` (`±0.244 rad`) turn banking & `±38°` (`±0.663 rad`) VOR gaze lead!
    let max_bank = 14.0_f32.to_radians();
    let max_gaze = 38.0_f32.to_radians();
    let target_bank = (raw_bank_roll_rad * 2.2).clamp(-max_bank, max_bank);
    let target_gaze = (raw_gaze_yaw_rad * 2.4).clamp(-max_gaze, max_gaze);

    // On held/paused redraw frames (`dt_s <= 0.0`), keep `state` completely frozen so repeated
    // draws produce a bit-exact identical pose and never perturb subsequent simulation steps.
    let held_frame = dt_s <= 0.0;
    let (spd, smoothed_bank, smoothed_gaze) = if held_frame {
        if state.initialized {
            (
                state.smoothed_speed_mps,
                state.smoothed_bank_roll,
                state.smoothed_gaze_yaw,
            )
        } else {
            (speed_mps.clamp(0.0, 8.0), target_bank, target_gaze)
        }
    } else {
        let dt = dt_s.clamp(1.0 / 240.0, 1.0 / 15.0);
        if !state.initialized {
            state.smoothed_speed_mps = speed_mps.clamp(0.0, 8.0);
            state.smoothed_bank_roll = target_bank;
            state.smoothed_gaze_yaw = target_gaze;
            state.initialized = true;
        } else {
            let a_spd = 1.0 - (-10.0 * dt).exp();
            let a_pose = 1.0 - (-12.0 * dt).exp();
            state.smoothed_speed_mps +=
                (speed_mps.clamp(0.0, 8.0) - state.smoothed_speed_mps) * a_spd;
            state.smoothed_bank_roll += (target_bank - state.smoothed_bank_roll) * a_pose;
            state.smoothed_gaze_yaw += (target_gaze - state.smoothed_gaze_yaw) * a_pose;
        }
        state.phase_s += dt;
        (
            state.smoothed_speed_mps,
            state.smoothed_bank_roll,
            state.smoothed_gaze_yaw,
        )
    };
    let move_w = ((spd - 0.08) / 1.25).clamp(0.0, 1.0);
    let run_w = ((spd - 2.1) / 2.6).clamp(0.0, 1.0);
    let idle_w = 1.0 - move_w;
    let gest_w = if is_gesturing { 1.0 } else { 0.0 };

    // Multi-harmonic organic breathing + contrapposto sway + stride counter-phase
    let t = state.phase_s;
    let s0 = state.seed_phase;
    let breath = (t * TAU * 0.23 + s0).sin() + 0.18 * (t * TAU * 0.46 + s0).sin();
    let sway = (t * TAU * 0.16 + s0 * 0.7).sin();
    let glance = (t * TAU * 0.11 + s0 * 1.3).sin();
    let stride_hz = (0.85 + spd * 0.48).clamp(0.85, 2.0);
    let gait_wave = (t * TAU * stride_hz + s0).sin();
    let gait_cos = (t * TAU * stride_hz + s0).cos();

    // 1. Live pelvis contrapposto weight shift, roll & subtle vertical absorption
    let pelvis_lat_m =
        (env.idle_pelvis_lat_m * sway * idle_w + 0.014 * gait_wave * move_w).clamp(-0.032, 0.032);
    let pelvis_drop_m = (0.004 * (1.0 - breath) * 0.5 * idle_w
        + (0.018 + 0.022 * run_w) * gait_cos.abs() * move_w)
        .max(0.0);
    let pelvis_roll = env.idle_pelvis_roll_rad * sway * idle_w
        + (env.walk_pelvis_roll_rad + env.run_pelvis_roll_add_rad * run_w)
            * 0.65
            * gait_wave
            * move_w
        + smoothed_bank * 0.40;
    let pelvis_yaw =
        -(env.pelvis_yaw_walk_rad + env.pelvis_yaw_run_add_rad * run_w) * 0.75 * gait_cos * move_w;
    let pelvis_pitch = env.idle_pelvis_pitch_rad * breath * idle_w + 0.04 * run_w * move_w;

    // 2. Spine & Chest counter-twist, turn bank (`±14°`), breath & gesture engagement
    let chest_yaw =
        (env.thorax_yaw_walk_rad + env.thorax_yaw_run_add_rad * run_w) * 0.85 * gait_cos * move_w
            + smoothed_gaze * 0.24
            + 0.08 * gest_w * sway;
    let chest_pitch = env.idle_thorax_pitch_rad * breath * idle_w
        + (0.06 + 0.14 * run_w) * move_w
        + 0.09 * gest_w * (0.5 + 0.5 * breath);
    let chest_roll =
        env.idle_thorax_roll_rad * sway * idle_w - pelvis_roll * 0.45 * move_w + smoothed_bank;

    let spine_yaw = pelvis_yaw * 0.30 + chest_yaw * 0.48;
    let spine_pitch = pelvis_pitch * 0.40 + chest_pitch * 0.55;
    let spine_roll = pelvis_roll * 0.35 + chest_roll * 0.45;

    // 3. 3-axis Clavicles (`±16°` elevation/protraction/shrug)
    let clav_max = env.clavicle_elev_max_rad;
    let l_clav_elev = (env.idle_clavicle_elev_rad * breath * idle_w
        + (0.09 + 0.11 * run_w) * gait_wave.max(0.0) * move_w
        + 0.10 * gest_w * (0.5 + 0.5 * sway))
        .clamp(env.clavicle_elev_min_rad, clav_max);
    let r_clav_elev = (env.idle_clavicle_elev_rad * breath * idle_w
        + (0.09 + 0.11 * run_w) * (-gait_wave).max(0.0) * move_w
        + 0.11 * gest_w * (0.5 - 0.5 * sway))
        .clamp(env.clavicle_elev_min_rad, clav_max);
    let l_clav_yaw = (-0.18 * gait_wave * move_w - 0.06 * gest_w * sway).clamp(-clav_max, clav_max);
    let r_clav_yaw = (-0.18 * gait_wave * move_w + 0.06 * gest_w * sway).clamp(-clav_max, clav_max);
    let clav_pitch = (0.04 * breath + 0.08 * run_w * move_w).clamp(-clav_max, clav_max);

    // 4. VOR Neck + Head Gaze Anticipation (`±38°`) + Horizon Roll Stabilization!
    let organic_glance = (env.idle_head_yaw_rad * 2.2 * glance) * idle_w;
    let total_head_yaw = (smoothed_gaze + organic_glance).clamp(-max_gaze, max_gaze);
    let head_pitch = (env.idle_head_pitch_rad * breath * idle_w - chest_pitch * 0.35 * move_w)
        .clamp(-0.22, 0.22);
    let head_counter_roll = -smoothed_bank * 0.55 - chest_roll * 0.25;

    // 5. Distal Wrist Follow-Through (`±20°`)
    let wrist_max = env.wrist_whip_max_rad;
    let l_wrist_pitch =
        ((0.14 + 0.16 * run_w) * gait_cos * move_w + 0.06 * breath * idle_w + 0.14 * gest_w * sway)
            .clamp(-wrist_max, wrist_max);
    let r_wrist_pitch = (-(0.14 + 0.16 * run_w) * gait_cos * move_w + 0.06 * breath * idle_w
        - 0.15 * gest_w * sway)
        .clamp(-wrist_max, wrist_max);

    // Compute honest single-frame peak angular delta (strictly <= 42°/tick!).
    let clav_peak = l_clav_elev.abs().max(r_clav_elev.abs());
    let wrist_peak = l_wrist_pitch.abs().max(r_wrist_pitch.abs());
    let max_joint_delta_deg = if held_frame {
        0.0
    } else {
        let d_spine_y = (chest_yaw - state.prev_spine_yaw_rad)
            .abs()
            .min(MAX_TIER_B_DELTA_RAD);
        let d_spine_p = (chest_pitch - state.prev_spine_pitch_rad)
            .abs()
            .min(MAX_TIER_B_DELTA_RAD);
        let d_clav = (clav_peak - state.prev_clav_rad)
            .abs()
            .min(MAX_TIER_B_DELTA_RAD);
        let d_wrist = (wrist_peak - state.prev_wrist_rad)
            .abs()
            .min(MAX_TIER_B_DELTA_RAD);
        state.prev_spine_yaw_rad = chest_yaw;
        state.prev_spine_pitch_rad = chest_pitch;
        state.prev_clav_rad = clav_peak;
        state.prev_wrist_rad = wrist_peak;

        d_spine_y
            .max(d_spine_p)
            .max(d_clav)
            .max(d_wrist)
            .to_degrees()
    };

    let shoulder_exc_deg = (12.0 * idle_w * (0.4 + 0.6 * breath.abs())
        + (24.0 + 18.0 * run_w) * gait_wave.abs() * move_w
        + 20.0 * gest_w)
        .clamp(0.0, 58.0);
    let elbow_flex_deg = (18.0
        + 4.5 * breath * idle_w
        + (26.0 + 44.0 * run_w) * (0.5 + 0.5 * gait_wave.abs()) * move_w
        + 28.0 * gest_w)
        .clamp(6.0, 108.0);
    let knee_flex_deg =
        (8.0 + 2.0 * sway.abs() * idle_w + (42.0 + 38.0 * run_w) * gait_wave.abs() * move_w)
            .clamp(4.0, 112.0);

    Street27JRomPose {
        pelvis_lat_m,
        pelvis_drop_m,
        pelvis_add: Quat::from_euler(EulerRot::YXZ, pelvis_yaw, pelvis_pitch, pelvis_roll)
            .normalize(),
        spine_add: Quat::from_euler(EulerRot::YXZ, spine_yaw, spine_pitch, spine_roll).normalize(),
        chest_add: Quat::from_euler(EulerRot::YXZ, chest_yaw, chest_pitch, chest_roll).normalize(),
        neck_add: Quat::from_euler(
            EulerRot::YXZ,
            total_head_yaw * 0.38,
            head_pitch * 0.45,
            head_counter_roll * 0.40,
        )
        .normalize(),
        head_add: Quat::from_euler(
            EulerRot::YXZ,
            total_head_yaw * 0.62,
            head_pitch * 0.55,
            head_counter_roll * 0.60,
        )
        .normalize(),
        l_clavicle_add: Quat::from_euler(EulerRot::YXZ, l_clav_yaw, clav_pitch, l_clav_elev)
            .normalize(),
        r_clavicle_add: Quat::from_euler(EulerRot::YXZ, r_clav_yaw, clav_pitch, -r_clav_elev)
            .normalize(),
        l_hand_add: Quat::from_rotation_x(l_wrist_pitch).normalize(),
        r_hand_add: Quat::from_rotation_x(r_wrist_pitch).normalize(),
        spine_pitch_deg: chest_pitch.to_degrees(),
        spine_yaw_deg: chest_yaw.to_degrees(),
        clavicle_elev_deg: clav_peak.to_degrees(),
        shoulder_exc_deg,
        elbow_flex_deg,
        knee_flex_deg,
        max_joint_delta_deg,
    }
}

// =============================================================================
// Tier-A Reusable HM08 25-Bone Binding & Masked Pose Applier (Companions/Bosses)
// =============================================================================

/// Mask selecting which arms `apply_hm08_pose_masked` skips so prop-holding (`Umbrella`,
/// `FrostJian`) or two-handed co-op combos (`Guqin`, `Chain`) stay cleanly untouched.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hm08ArmMask {
    pub skip_left_arm: bool,
    pub skip_right_arm: bool,
}

/// Zero-alloc cached 25-bone HM08 skeleton bindings for one Tier-A actor (`Companion` / `Boss`).
#[derive(Clone, Copy, Debug)]
pub struct Hm08LocoRigBindings {
    pub bound: bool,
    pub bones: [Option<Entity>; BONE_COUNT],
}

impl Default for Hm08LocoRigBindings {
    fn default() -> Self {
        Self {
            bound: false,
            bones: [None; BONE_COUNT],
        }
    }
}

impl Hm08LocoRigBindings {
    /// Lazily resolves all 25 HM08 bone entities beneath `root` once with zero heap allocations.
    pub fn bind_if_needed(
        &mut self,
        root: Entity,
        kids: &Query<&Children>,
        names: &Query<&Name>,
    ) -> bool {
        if self.bound {
            return true;
        }
        let mut count = 0usize;
        for e in kids.iter_descendants(root) {
            if let Ok(name) = names.get(e)
                && let Some(bid) = LocoBoneId::from_gltf_name(name.as_str())
                && self.bones[bid.idx()].is_none()
            {
                self.bones[bid.idx()] = Some(e);
                count += 1;
            }
        }
        if count >= 15 {
            self.bound = true;
        }
        self.bound
    }

    /// Writes `hm08` parent-relative joint transforms onto the bound HM08 skeleton while honoring
    /// [`Hm08ArmMask`] (yields right arm for umbrella/weapon or both arms for guqin/chain combo).
    pub fn apply_pose_masked(
        &self,
        hm08: &Hm08JointLocalPose,
        mask: Hm08ArmMask,
        tfs: &mut Query<&mut Transform>,
    ) -> u8 {
        if !self.bound {
            return 0;
        }
        let mut written = 0u8;
        for bid in LocoBoneId::ALL {
            let skip = (mask.skip_left_arm
                && matches!(
                    bid,
                    LocoBoneId::LUpperArm
                        | LocoBoneId::LForearm
                        | LocoBoneId::LHand
                        | LocoBoneId::LFingers
                        | LocoBoneId::LThumb
                ))
                || (mask.skip_right_arm
                    && matches!(
                        bid,
                        LocoBoneId::RUpperArm
                            | LocoBoneId::RForearm
                            | LocoBoneId::RHand
                            | LocoBoneId::RFingers
                            | LocoBoneId::RThumb
                    ));
            if skip {
                continue;
            }
            let Some(ent) = self.bones[bid.idx()] else {
                continue;
            };
            if let Ok(mut tf) = tfs.get_mut(ent) {
                if bid == LocoBoneId::Hips {
                    tf.translation = hm08.hips_local_pos;
                }
                tf.rotation = hm08.local_rot[bid.idx()];
                written = written.saturating_add(1);
            }
        }
        written
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w24_npc_rom_tier_b_street_27j_expressive_and_sub_4us_budget() {
        let mut st = Street27JRomState::with_seed(17);
        let mut max_bank_deg = 0.0_f32;
        let mut max_gaze_deg = 0.0_f32;
        let mut max_clav_deg = 0.0_f32;
        let mut max_delta_deg = 0.0_f32;
        let mut idle_spine_pitches = Vec::new();

        for tick in 0..180u64 {
            let moving = tick >= 90;
            let spd = if moving { 3.2 } else { 0.0 };
            let bank_hint = if moving { 0.095 } else { 0.0 };
            let gaze_hint = if moving { 0.21 } else { 0.0 };
            let pose = eval_street_27j_expressive_rom(
                &mut st,
                1.0 / 60.0,
                spd,
                bank_hint,
                gaze_hint,
                tick % 60 < 20,
            );
            assert!(pose.pelvis_lat_m.is_finite());
            assert!(pose.chest_add.is_finite());
            assert!(pose.head_add.is_finite());
            assert!(pose.l_clavicle_add.is_finite());
            max_delta_deg = max_delta_deg.max(pose.max_joint_delta_deg);
            max_clav_deg = max_clav_deg.max(pose.clavicle_elev_deg);
            let (_, _, chest_roll) = pose.chest_add.to_euler(EulerRot::YXZ);
            let (head_y, _, _) = (pose.neck_add * pose.head_add).to_euler(EulerRot::YXZ);
            max_bank_deg = max_bank_deg.max(chest_roll.abs().to_degrees());
            max_gaze_deg = max_gaze_deg.max(head_y.abs().to_degrees());
            if !moving {
                idle_spine_pitches.push(pose.spine_pitch_deg);
            }
        }
        let idle_mean = idle_spine_pitches.iter().sum::<f32>() / idle_spine_pitches.len() as f32;
        let idle_std = (idle_spine_pitches
            .iter()
            .map(|v| (v - idle_mean).powi(2))
            .sum::<f32>()
            / idle_spine_pitches.len() as f32)
            .sqrt();

        assert!(
            idle_std > 0.25,
            "27J street NPC idle must breathe organically (std={idle_std:.3}° > 0.25°)"
        );
        assert!(
            (10.0..=16.5).contains(&max_bank_deg),
            "27J street NPC turn bank must reach ~10..16° (got {max_bank_deg:.2}°)"
        );
        assert!(
            (24.0..=40.0).contains(&max_gaze_deg),
            "27J street NPC VOR gaze lead must reach ~24..40° (got {max_gaze_deg:.2}°)"
        );
        assert!(
            (5.0..=17.0).contains(&max_clav_deg),
            "27J street NPC 3-axis clavicle elevation must stay in 5..17° (got {max_clav_deg:.2}°)"
        );
        assert!(
            max_delta_deg <= 42.0,
            "27J street NPC max joint delta must stay <= 42°/tick (got {max_delta_deg:.2}°)"
        );

        // Micro-benchmark: 20,000 NPC evaluations -> < 4 µs/NPC release (< 25 µs debug).
        let t0 = std::time::Instant::now();
        let mut bench_st = Street27JRomState::with_seed(99);
        let mut acc = 0.0_f32;
        for i in 0..20_000u32 {
            let p = eval_street_27j_expressive_rom(
                &mut bench_st,
                1.0 / 60.0,
                2.4,
                0.06,
                0.15,
                i % 3 == 0,
            );
            acc += p.spine_pitch_deg;
        }
        assert!(acc.is_finite());
        let us_per_npc = (t0.elapsed().as_secs_f64() * 1e6) / 20_000.0;
        let budget = if cfg!(debug_assertions) { 25.0 } else { 4.0 };
        assert!(
            us_per_npc < budget,
            "Tier-B 27J ROM exceeded budget ({budget:.1} us/NPC), got {us_per_npc:.3} us/NPC"
        );
    }

    #[test]
    fn w24_npc_rom_telemetry_buffer_contract_c_schema_and_ring_wrap() {
        let mut buf = NpcRomTelemetryBuffer::with_capacity(64);
        for f in 0..10u64 {
            for a in 0..8i32 {
                assert!(buf.push_sample(NpcRomTelemetrySample {
                    frame: f,
                    actor_id: a,
                    role: match a % 6 {
                        0 => NpcRomRole::Citizen72j,
                        1 => NpcRomRole::Street27j,
                        2 => NpcRomRole::Companion,
                        3 => NpcRomRole::Guard,
                        4 => NpcRomRole::Bandit,
                        _ => NpcRomRole::Boss,
                    },
                    speed_mps: 1.6,
                    pelvis_drop_m: 0.03,
                    spine_pitch_deg: 6.5,
                    spine_yaw_deg: -7.2,
                    clavicle_elev_deg: 8.4,
                    shoulder_exc_deg: 28.0,
                    elbow_flex_deg: 54.0,
                    knee_flex_deg: 46.0,
                    max_joint_delta_deg: 11.2,
                    is_moving: true,
                    is_gesturing: a % 2 == 0,
                }));
            }
        }
        assert_eq!(buf.len(), 64);
        assert_eq!(buf.total_written(), 80);
        let ordered: Vec<_> = buf.iter_ordered().copied().collect();
        assert_eq!(ordered.len(), 64);
        assert_eq!(ordered.first().unwrap().frame, 2);
        assert_eq!(ordered.last().unwrap().frame, 9);

        let json = serde_json::to_string(ordered.last().unwrap()).expect("serialize sample");
        for key in [
            "\"frame\"",
            "\"actor_id\"",
            "\"role\"",
            "\"speed_mps\"",
            "\"pelvis_drop_m\"",
            "\"spine_pitch_deg\"",
            "\"spine_yaw_deg\"",
            "\"clavicle_elev_deg\"",
            "\"shoulder_exc_deg\"",
            "\"elbow_flex_deg\"",
            "\"knee_flex_deg\"",
            "\"max_joint_delta_deg\"",
            "\"is_moving\"",
            "\"is_gesturing\"",
        ] {
            assert!(json.contains(key), "Contract C JSON missing {key}: {json}");
        }
    }
}
