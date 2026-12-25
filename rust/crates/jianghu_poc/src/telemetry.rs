//! Shared POC telemetry, headless benchmark output schema (`bench_poc.json`),
//! per-frame `track_log.jsonl` recorder, and deterministic 48 kHz WAV audio synthesizer.
#![allow(dead_code)]

use crate::arena::{PocShowcaseBeat, PocSimState, PocVfxEvent, PocVfxEventKind, mm_to_vec3};
use bevy::prelude::*;
use jianghu_capture::AudioCaptureSink;
use serde::{Deserialize, Serialize};
use std::{
    f32::consts::TAU,
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
};

/// Headless deterministic solver & KPI benchmark result serialized to `bench_poc.json`
/// and consumed by `tools/check_poc_gates.py`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PocBenchResult {
    pub scenario: String,
    pub replay_3x_hash_match: bool,
    pub mt_1t_hash_match: bool,
    pub simd_scalar_hash_match: bool,
    pub ccd_tunnels_10k: u32,
    pub layer_a_step_us: f64,
    pub blade_penetration_mm: f64,
    pub pd_pose_err_deg: f64,
    pub input_to_motion_ticks: u32,
    pub state_hash_hex: String,
    // Additive R1..R4 fields (populated as rounds advance; optional in R0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cop_vs_flat_dps_ratio: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wall_clank_indoor_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pareto_counter_spread_pp: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feint_bite_novice_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feint_bite_boss_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destructible_192_us: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arm_torso_clip_tris: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foot_gap_mean_mm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foot_gap_p99_mm: Option<f64>,
}

impl Default for PocBenchResult {
    fn default() -> Self {
        Self {
            scenario: "r0".to_owned(),
            replay_3x_hash_match: false,
            mt_1t_hash_match: false,
            simd_scalar_hash_match: false,
            ccd_tunnels_10k: u32::MAX,
            layer_a_step_us: 999.0,
            blade_penetration_mm: 999.0,
            pd_pose_err_deg: 999.0,
            input_to_motion_ticks: 99,
            state_hash_hex: String::new(),
            cop_vs_flat_dps_ratio: None,
            wall_clank_indoor_pct: None,
            pareto_counter_spread_pp: None,
            feint_bite_novice_pct: None,
            feint_bite_boss_pct: None,
            destructible_192_us: None,
            arm_torso_clip_tris: None,
            foot_gap_mean_mm: None,
            foot_gap_p99_mm: None,
        }
    }
}

/// Live VFX & GPU resource counters updated each frame by `poc_vfx.rs` and `poc_pbd.rs`.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct PocVfxTelemetry {
    pub masked_wpo_draws: u32,
    pub pom_decals_active: u32,
    pub rbd_vat_instances: u32,
    pub pbd_grains_active: u32,
    pub point_lights_active: u32,
}

/// Live animation, footing & active-ragdoll counters updated each frame by `poc_anim.rs`
/// and `active_ragdoll.rs`.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct PocAnimTelemetry {
    pub foot_gap_mm: f32,
    pub blend_duration_s: f32,
    pub swing_chain_skip_ms: f32,
    pub ragdoll_active: bool,
    pub ragdoll_step_penetration_mm: f32,
}

#[derive(Serialize)]
struct PocTrackRow<'a> {
    frame: u32,
    tick: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    keyframe: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hero_box: Option<[f32; 4]>,
    beat: &'static str,
    region: &'static str,
    elev_m: f32,
    cam_x: f32,
    cam_y: f32,
    cam_z: f32,
    cam_orbit_rad: f32,
    fps: f32,
    frame_time_us: u64,
    frame_time_p95_us: u64,
    anomaly: bool,
    blade_bind_events: u32,
    blade_penetration_mm: f32,
    pd_pose_err_deg: f32,
    foot_gap_mm: f32,
    blend_duration_s: f32,
    swing_chain_skip_ms: f32,
    ragdoll_active: bool,
    ragdoll_step_penetration_mm: f32,
    sim_step_us: u64,
    state_hash_hex: &'a str,
    masked_wpo_draws: u32,
    pom_decals_active: u32,
    rbd_vat_instances: u32,
    pbd_grains_active: u32,
    point_lights_active: u32,
}

/// Contiguous JSONL telemetry stream recorder (`track_log.jsonl`) + `ecology_metrics.json` sidecar
/// compatible with `tools/bevy_capture.py`, `tools/sota_visual_critic.py`, and `tools/check_poc_gates.py`.
#[derive(Resource)]
pub struct PocTrackRecorder {
    pub log_path: PathBuf,
    writer: Option<BufWriter<File>>,
    next_frame: u32,
    frame_times_us: Vec<u64>,
    closed: bool,
}

impl PocTrackRecorder {
    pub fn open(frames_dir: &Path, explicit_log_path: Option<&Path>) -> Result<Self, String> {
        fs::create_dir_all(frames_dir).map_err(|e| format!("{}: {e}", frames_dir.display()))?;
        let log_path = explicit_log_path
            .map(Path::to_path_buf)
            .unwrap_or_else(|| frames_dir.join("track_log.jsonl"));
        if let Some(parent) = log_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let file =
            File::create(&log_path).map_err(|e| format!("create {}: {e}", log_path.display()))?;
        // Write minimal valid `ecology_metrics.json` sidecar required by `tools/bevy_capture.py` SIDECARS.
        let eco_path = frames_dir.join("ecology_metrics.json");
        let eco_json = serde_json::json!({
            "region_zh": "北宋演武庭院 (POC)",
            "arena_m": [28.0, 28.0],
            "zones": 4
        });
        fs::write(&eco_path, format!("{eco_json}\n"))
            .map_err(|e| format!("write {}: {e}", eco_path.display()))?;
        Ok(Self {
            log_path,
            writer: Some(BufWriter::new(file)),
            next_frame: 0,
            frame_times_us: Vec::with_capacity(640),
            closed: false,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_frame(
        &mut self,
        frame: u32,
        sim: &PocSimState,
        vfx: &PocVfxTelemetry,
        anim: &PocAnimTelemetry,
        cam_pos: Vec3,
        cam_orbit_rad: f32,
        fps: u32,
        frame_time_us: u64,
        keyframe: Option<&str>,
        hero_box: Option<[f32; 4]>,
    ) -> Result<(), String> {
        if self.closed {
            return Err("track recorder already closed".into());
        }
        if frame != self.next_frame {
            return Err(format!(
                "non-contiguous track frame: expected {}, got {frame}",
                self.next_frame
            ));
        }
        self.frame_times_us.push(frame_time_us);
        let p95_us = compute_p95_u64(&self.frame_times_us);
        let hero_pos = mm_to_vec3(sim.hero().pos_mm);
        let effective_fps = if frame_time_us > 0 {
            (1_000_000.0 / frame_time_us as f32).min(fps as f32)
        } else {
            fps as f32
        };
        let row = PocTrackRow {
            frame,
            tick: sim.tick,
            keyframe,
            hero_box,
            beat: sim.current_beat.as_str(),
            region: "song_martial_courtyard_poc",
            elev_m: hero_pos.y,
            cam_x: cam_pos.x,
            cam_y: cam_pos.y,
            cam_z: cam_pos.z,
            cam_orbit_rad,
            fps: effective_fps,
            frame_time_us,
            frame_time_p95_us: p95_us,
            anomaly: false,
            blade_bind_events: sim.bind_events_total,
            blade_penetration_mm: sim.blade_penetration_mm,
            pd_pose_err_deg: sim.pd_pose_err_deg,
            foot_gap_mm: anim.foot_gap_mm,
            blend_duration_s: anim.blend_duration_s,
            swing_chain_skip_ms: anim.swing_chain_skip_ms,
            ragdoll_active: anim.ragdoll_active,
            ragdoll_step_penetration_mm: anim.ragdoll_step_penetration_mm,
            sim_step_us: sim.last_layer_a_step_us,
            state_hash_hex: &sim.state_hash_hex,
            masked_wpo_draws: vfx.masked_wpo_draws,
            pom_decals_active: vfx.pom_decals_active,
            rbd_vat_instances: vfx.rbd_vat_instances,
            pbd_grains_active: vfx.pbd_grains_active,
            point_lights_active: vfx.point_lights_active,
        };
        let writer = self.writer.as_mut().ok_or("track writer unavailable")?;
        serde_json::to_writer(&mut *writer, &row).map_err(|e| format!("serialize track: {e}"))?;
        writer
            .write_all(b"\n")
            .map_err(|e| format!("write track newline: {e}"))?;
        writer
            .flush()
            .map_err(|e| format!("flush track_log.jsonl: {e}"))?;
        self.next_frame += 1;
        Ok(())
    }

    pub fn finish_capture(&mut self, expected_frames: u32) -> Result<(), String> {
        if self.closed {
            return Err("track recorder already finalized".into());
        }
        if self.next_frame != expected_frames {
            return Err(format!(
                "incomplete track stream: recorded {} of {expected_frames} frames",
                self.next_frame
            ));
        }
        if let Some(mut w) = self.writer.take() {
            w.flush().map_err(|e| format!("final track flush: {e}"))?;
        }
        self.closed = true;
        Ok(())
    }
}

fn compute_p95_u64(samples: &[u64]) -> u64 {
    if samples.is_empty() {
        return 0;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let idx = ((sorted.len() - 1) * 95) / 100;
    sorted[idx]
}

/// Deterministic 48 kHz stereo PCM WAV audio synthesizer for `jianghu_poc`
/// implementing `jianghu_capture::AudioCaptureSink`.
#[derive(Clone, Debug, Default)]
pub struct PocAudioSynth {
    events: Vec<PocVfxEvent>,
}

impl PocAudioSynth {
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    pub fn push_events(&mut self, events: &[PocVfxEvent]) {
        self.events.extend_from_slice(events);
    }
}

impl AudioCaptureSink for PocAudioSynth {
    fn write_wav(&self, path: &Path, duration_secs: f32) -> Result<usize, String> {
        const SAMPLE_RATE: u32 = 48_000;
        // Pad +200 ms (+9_600 samples, matching `jianghu_client/src/audio_synth.rs`) so FFmpeg
        // `-af loudnorm -c:a aac -shortest` ALWAYS trims audio cleanly at exact `duration_secs`
        // (`600/600` video frames, never clipping frame 600 due to AAC encoder priming/padding).
        const TAIL_PAD_SAMPLES: usize = 9_600;
        let total_samples =
            ((duration_secs.max(0.1)) * SAMPLE_RATE as f32).round() as usize + TAIL_PAD_SAMPLES;
        let mut left = vec![0.0_f32; total_samples];
        let mut right = vec![0.0_f32; total_samples];

        // Subtle Northern Song guqin/wind courtyard ambience bed (prevents dead silence while staying
        // crisp and natural under `-af loudnorm=I=-14:TP=-1.5:LRA=11`).
        for (i, (l_slot, r_slot)) in left.iter_mut().zip(right.iter_mut()).enumerate() {
            let t = i as f32 / SAMPLE_RATE as f32;
            let drone = (TAU * 110.0 * t).sin() * 0.035 + (TAU * 165.0 * t).sin() * 0.022;
            let breeze = ((TAU * 0.35 * t).sin() * 0.5 + 0.5) * 0.015 * (TAU * 220.0 * t).sin();
            *l_slot += drone + breeze;
            *r_slot += drone - breeze * 0.6;
        }

        // Synthesize deterministic procedural combat & VFX foley cues locked to Layer-A tick times.
        for ev in &self.events {
            let start = ((ev.tick as f64 / 60.0) * SAMPLE_RATE as f64) as usize;
            if start >= total_samples {
                continue;
            }
            let pan = (ev.origin_mm[0] as f32 / 12_000.0).clamp(-0.85, 0.85);
            let gain_l = (0.5 * (1.0 - pan)).sqrt();
            let gain_r = (0.5 * (1.0 + pan)).sqrt();
            let amp = (ev.intensity_bps as f32 / 10_000.0).clamp(0.25, 1.0) * 0.45;
            let len_samples: usize = match ev.kind {
                PocVfxEventKind::BladeBindSpark => 14_400, // 0.30s steel ring
                PocVfxEventKind::WaterSlashRibbon => 24_000, // 0.50s rushing water whoosh
                PocVfxEventKind::FireSpellArc => 21_600,   // 0.45s flame swoosh
                PocVfxEventKind::PyroDetonation => 33_600, // 0.70s deep detonation
                PocVfxEventKind::LightningCrawl => 24_000, // 0.50s crisp electric crackle
                PocVfxEventKind::WetBloodSplatter => 12_000, // 0.25s wet splash
                PocVfxEventKind::WineJarShatter => 28_800, // 0.60s ceramic shatter
                PocVfxEventKind::ChladniResonancePulse => 36_000, // 0.75s resonant bronze/sand hum
                PocVfxEventKind::StairShoveImpact => 19_200, // 0.40s heavy timber thud
            };
            let end = (start + len_samples).min(total_samples);
            for (offset, idx) in (start..end).enumerate() {
                let dt = offset as f32 / SAMPLE_RATE as f32;
                let frac = offset as f32 / len_samples as f32;
                let env = (1.0 - frac).powf(2.2) * (offset as f32 / 160.0).min(1.0);
                let sample = match ev.kind {
                    PocVfxEventKind::BladeBindSpark => {
                        let ring = (TAU * 1_840.0 * dt).sin() * 0.55
                            + (TAU * 2_790.0 * dt).sin() * 0.35
                            + (TAU * 4_120.0 * dt).sin() * 0.20;
                        ring * env * amp
                    }
                    PocVfxEventKind::WaterSlashRibbon => {
                        let sweep = 240.0 + 680.0 * (1.0 - frac);
                        let noise = (((idx as u32)
                            .wrapping_mul(1_664_525)
                            .wrapping_add(1_013_904_223)
                            >> 16) as f32
                            / 32_768.0
                            - 1.0)
                            * 0.55;
                        ((TAU * sweep * dt).sin() * 0.45 + noise) * env * amp
                    }
                    PocVfxEventKind::FireSpellArc | PocVfxEventKind::PyroDetonation => {
                        let boom = (TAU * (78.0 - 30.0 * frac) * dt).sin() * 0.75;
                        let crackle = (((idx as u32).wrapping_mul(22_695_477).wrapping_add(1) >> 16)
                            as f32
                            / 32_768.0
                            - 1.0)
                            * 0.40;
                        (boom + crackle) * env * amp
                    }
                    PocVfxEventKind::LightningCrawl => {
                        let buzz =
                            (TAU * 620.0 * dt).sin() * 0.45 + (TAU * 1_480.0 * dt).sin() * 0.35;
                        let snap = if offset % 317 < 24 { 0.7 } else { 0.15 };
                        buzz * snap * env * amp
                    }
                    PocVfxEventKind::WineJarShatter | PocVfxEventKind::WetBloodSplatter => {
                        let shard =
                            (TAU * 2_450.0 * dt).sin() * 0.40 + (TAU * 3_610.0 * dt).sin() * 0.35;
                        let thump = (TAU * 145.0 * dt).sin() * 0.40;
                        (shard + thump) * env * amp
                    }
                    PocVfxEventKind::ChladniResonancePulse => {
                        ((TAU * 293.66 * dt).sin() * 0.55 + (TAU * 440.0 * dt).sin() * 0.35)
                            * env
                            * amp
                    }
                    PocVfxEventKind::StairShoveImpact => {
                        ((TAU * 96.0 * dt).sin() * 0.75 + (TAU * 185.0 * dt).sin() * 0.25)
                            * env
                            * amp
                    }
                };
                left[idx] += sample * gain_l;
                right[idx] += sample * gain_r;
            }
        }

        // Peak-normalize safely to -1.5 dBFS (`0.84`) and write standard 48 kHz 16-bit stereo PCM WAV.
        let peak = left
            .iter()
            .chain(right.iter())
            .fold(0.0_f32, |acc, &v| acc.max(v.abs()))
            .max(1e-4);
        let norm = (0.84 / peak).min(1.0);

        let file = File::create(path).map_err(|e| format!("create WAV {}: {e}", path.display()))?;
        let mut w = BufWriter::new(file);
        let data_bytes = (total_samples * 4) as u32;
        let riff_size = 36 + data_bytes;
        w.write_all(b"RIFF")
            .map_err(|e| format!("wav header: {e}"))?;
        w.write_all(&riff_size.to_le_bytes())
            .map_err(|e| format!("wav size: {e}"))?;
        w.write_all(b"WAVEfmt ")
            .map_err(|e| format!("wav fmt: {e}"))?;
        w.write_all(&16u32.to_le_bytes())
            .map_err(|e| format!("wav fmtlen: {e}"))?;
        w.write_all(&1u16.to_le_bytes())
            .map_err(|e| format!("wav pcm: {e}"))?;
        w.write_all(&2u16.to_le_bytes())
            .map_err(|e| format!("wav ch: {e}"))?;
        w.write_all(&SAMPLE_RATE.to_le_bytes())
            .map_err(|e| format!("wav sr: {e}"))?;
        w.write_all(&(SAMPLE_RATE * 4).to_le_bytes())
            .map_err(|e| format!("wav br: {e}"))?;
        w.write_all(&4u16.to_le_bytes())
            .map_err(|e| format!("wav align: {e}"))?;
        w.write_all(&16u16.to_le_bytes())
            .map_err(|e| format!("wav bps: {e}"))?;
        w.write_all(b"data").map_err(|e| format!("wav data: {e}"))?;
        w.write_all(&data_bytes.to_le_bytes())
            .map_err(|e| format!("wav datalen: {e}"))?;
        for (&l_raw, &r_raw) in left.iter().zip(right.iter()) {
            let l = (l_raw * norm).clamp(-1.0, 1.0);
            let r = (r_raw * norm).clamp(-1.0, 1.0);
            let li = (l * i16::MAX as f32).round() as i16;
            let ri = (r * i16::MAX as f32).round() as i16;
            w.write_all(&li.to_le_bytes())
                .map_err(|e| format!("wav sample: {e}"))?;
            w.write_all(&ri.to_le_bytes())
                .map_err(|e| format!("wav sample: {e}"))?;
        }
        w.flush().map_err(|e| format!("wav flush: {e}"))?;
        Ok(self.events.len().max(1))
    }
}

/// Canonical R0 showcase beat table for keyframe & camera scheduling (`16` keyframes -> `4x4` sheet).
pub const POC_R0_KEYFRAME_SCHEDULE: &[(u32, &str)] = &[
    (12, "poc_00"),
    (44, "poc_01"),
    (76, "poc_02"),
    (112, "poc_03"),
    (148, "poc_04"),
    (184, "poc_05"),
    (224, "poc_06"),
    (264, "poc_07"),
    (304, "poc_08"),
    (344, "poc_09"),
    (382, "poc_10"),
    (418, "poc_11"),
    (456, "poc_12"),
    (496, "poc_13"),
    (538, "poc_14"),
    (584, "poc_15"),
];

/// Static-camera (`qa/burst_00`, Beat 0) and moving-camera (`qa/burst_01`, Beat 2) 3-frame bursts
/// using explicit absolute frame indices (`frame_0034..0036.png`, `frame_0250..0252.png`) so
/// `tools/sota_visual_critic.py` aligns camera deltas via `filename_frame_indices` automatically!
pub const POC_R0_BURST_SCHEDULE: &[(u32, &str)] = &[
    (34, "qa/burst_00/frame_0034.png"),
    (35, "qa/burst_00/frame_0035.png"),
    (36, "qa/burst_00/frame_0036.png"),
    (250, "qa/burst_01/frame_0250.png"),
    (251, "qa/burst_01/frame_0251.png"),
    (252, "qa/burst_01/frame_0252.png"),
];

pub fn keyframe_stem_for_frame(frame: u32) -> Option<&'static str> {
    POC_R0_KEYFRAME_SCHEDULE
        .iter()
        .find_map(|&(f, stem)| (f == frame).then_some(stem))
}

pub fn burst_relpath_for_frame(frame: u32) -> Option<&'static str> {
    POC_R0_BURST_SCHEDULE
        .iter()
        .find_map(|&(f, rel)| (f == frame).then_some(rel))
}

#[allow(dead_code)]
pub fn beat_for_tick(tick: u64) -> PocShowcaseBeat {
    PocShowcaseBeat::from_tick(tick)
}
