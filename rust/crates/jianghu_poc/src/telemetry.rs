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
    pub flat_slap_bounce_restitution_bps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flat_slap_recovery_ticks: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wall_clank_indoor_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wall_clank_indoor_jian_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wall_clank_indoor_dadao_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pareto_counter_spread_pp: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feint_bite_novice_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feint_bite_elite_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feint_bite_boss_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_read_cheats_lt150ms: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_inference_64_us: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ai_vnni_scalar_parity: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destructible_192_us: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destructible_wall_floor_tunnels: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ragdoll_furniture_penetrations: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloth_clip_tris: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloth_ogc_min_margin_mm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloth_cpu_us: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debris_xpbd_cpu_us: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rbd_vat_total_mib: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peak_job_ram_gib: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arm_torso_clip_tris: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foot_gap_mean_mm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foot_gap_p99_mm: Option<f64>,
    // R2 thin-clip masked anim, dead blending, TriangleBvh stair footing, Vector-Heat arcs & decals.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stair_foot_err_mean_mm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stair_foot_err_p99_mm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gait_resets: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dead_blend_max_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joint_pop_spikes_gt45deg: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phase_chain_windup_reduction_pct: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crawling_arc_stalls_1k: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surface_arc_cpu_us: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decal_debris_draw_calls: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vfx_atlas_vram_mib: Option<f64>,
    // R4 Core3d GPU compute PBD + 6-weapon & 1v2 graduation gate fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu_pbd_grains_active: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu_pbd_draw_calls: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu_pbd_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_vfx_cloth_pbd_gpu_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overdraw_factor: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_new_vfx_vram_mib: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weapons_exercised_count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compound_techniques_verified: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duel_1v2_attack_tokens_max: Option<u32>,
}

/// R2 sub-benchmark report returned by `poc_footing::bench_r2_anim_footing(&PocArenaBvh)`.
#[derive(Clone, Copy, Debug, Default)]
pub struct R2AnimFootingBench {
    pub stair_foot_err_mean_mm: f64,
    pub stair_foot_err_p99_mm: f64,
    pub gait_resets: u32,
    pub arm_torso_clip_tris: u32,
    pub dead_blend_max_ms: f64,
    pub joint_pop_spikes_gt45deg: u32,
}

/// R2 sub-benchmark report returned by `surface_arcs::bench_r2_surface_arcs()`.
#[derive(Clone, Copy, Debug, Default)]
pub struct R2SurfaceArcsBench {
    pub crawling_arc_stalls_1k: u32,
    pub surface_arc_cpu_us: f64,
    pub decal_debris_draw_calls: u32,
    pub vfx_atlas_vram_mib: f64,
}

/// R3 sub-benchmark report returned by `poc_cloth_ogc::bench_r3_cloth_ragdoll(&PocArenaBvh)`.
#[derive(Clone, Copy, Debug, Default)]
pub struct R3ClothRagdollBench {
    pub ragdoll_furniture_penetrations: u32,
    pub cloth_clip_tris: u32,
    pub cloth_ogc_min_margin_mm: f64,
    pub cloth_cpu_us: f64,
}

/// R3 sub-benchmark report returned by `xpbd_debris::bench_r3_debris_vat(&PocArenaBvh)`.
#[derive(Clone, Copy, Debug, Default)]
pub struct R3DebrisVatBench {
    pub debris_xpbd_cpu_us: f64,
    pub debris_wall_floor_tunnels: u32,
    pub rbd_vat_total_mib: f64,
    pub debris_draw_calls: u32,
}

/// R4 sub-benchmark report returned by `gpu_pbd_compute::bench_r4_gpu_pbd(tier)`.
#[derive(Clone, Copy, Debug, Default)]
pub struct R4GpuPbdBench {
    pub gpu_pbd_grains_active: u32,
    pub gpu_pbd_draw_calls: u32,
    pub gpu_pbd_ms: f64,
    pub total_vfx_cloth_pbd_gpu_ms: f64,
    pub overdraw_factor: f64,
    pub total_new_vfx_vram_mib: f64,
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
            flat_slap_bounce_restitution_bps: None,
            flat_slap_recovery_ticks: None,
            wall_clank_indoor_pct: None,
            wall_clank_indoor_jian_pct: None,
            wall_clank_indoor_dadao_pct: None,
            pareto_counter_spread_pp: None,
            feint_bite_novice_pct: None,
            feint_bite_elite_pct: None,
            feint_bite_boss_pct: None,
            input_read_cheats_lt150ms: None,
            ai_inference_64_us: None,
            ai_vnni_scalar_parity: None,
            destructible_192_us: None,
            destructible_wall_floor_tunnels: None,
            ragdoll_furniture_penetrations: None,
            cloth_clip_tris: None,
            cloth_ogc_min_margin_mm: None,
            cloth_cpu_us: None,
            debris_xpbd_cpu_us: None,
            rbd_vat_total_mib: None,
            peak_job_ram_gib: None,
            arm_torso_clip_tris: None,
            foot_gap_mean_mm: None,
            foot_gap_p99_mm: None,
            stair_foot_err_mean_mm: None,
            stair_foot_err_p99_mm: None,
            gait_resets: None,
            dead_blend_max_ms: None,
            joint_pop_spikes_gt45deg: None,
            phase_chain_windup_reduction_pct: None,
            crawling_arc_stalls_1k: None,
            surface_arc_cpu_us: None,
            decal_debris_draw_calls: None,
            vfx_atlas_vram_mib: None,
            gpu_pbd_grains_active: None,
            gpu_pbd_draw_calls: None,
            gpu_pbd_ms: None,
            total_vfx_cloth_pbd_gpu_ms: None,
            overdraw_factor: None,
            total_new_vfx_vram_mib: None,
            weapons_exercised_count: None,
            compound_techniques_verified: None,
            duel_1v2_attack_tokens_max: None,
        }
    }
}

/// Live VFX & GPU resource counters updated each frame by `poc_vfx.rs`, `surface_arcs.rs`, and `poc_pbd.rs`.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct PocVfxTelemetry {
    pub masked_wpo_draws: u32,
    pub pom_decals_active: u32,
    pub rbd_vat_instances: u32,
    pub pbd_grains_active: u32,
    pub point_lights_active: u32,
    /// R1 VFX GPU pass time budget metric in milliseconds (`<= 1.6 ms` on RTX 4090).
    pub vfx_gpu_ms: f32,
    /// R1 active 6-way optical-flow pyro emitters.
    pub pyro_6way_active: u32,
    /// R1 Catmull-Rom sword-trail segment count (`36` when active).
    pub sword_trail_segments: u32,
    /// R2 active Vector-Heat crawling elemental arc walkers (`256` target).
    pub crawling_arc_walkers_active: u32,
    /// R2 per-frame Vector-Heat surface arc advection CPU time in microseconds (`<= 80 us`).
    pub surface_arc_cpu_us: f32,
    /// R2 total instanced decal + debris draw calls (`<= 4`).
    pub decal_debris_draw_calls: u32,
    /// R2 total decoded VFX texture atlas VRAM in MiB (`<= 14.0`).
    pub vfx_atlas_vram_mib: f32,
    /// R3 active AVX2 XPBD sculpted debris shards (`560..=1024`).
    pub debris_shards_active: u32,
    /// R3 per-frame AVX2 XPBD debris CPU time in microseconds (`<= 120.0 us`).
    pub debris_xpbd_cpu_us: f32,
    /// R3 total Pivot+Quat RBD VAT 3.0 decoded VRAM in MiB (`<= 0.8 MiB`).
    pub rbd_vat_total_mib: f32,
    /// R4 `Core3d` GPU compute PBD active grains (`65_536` on `Low64k`, `163_840` on `High160k`).
    pub gpu_pbd_grains_active: u32,
    /// R4 GPU compute PBD instanced draw calls (`1` when active).
    pub gpu_pbd_draw_calls: u32,
    /// R4 GPU compute PBD pass budget time in ms (`<= 0.65 ms`).
    pub gpu_pbd_ms: f32,
    /// R4 combined Combat VFX + Cloth + GPU PBD pass budget in ms (`<= 2.2 ms`).
    pub total_vfx_cloth_pbd_gpu_ms: f32,
    /// R4 shader overdraw factor (`<= 2.0`).
    pub overdraw_factor: f32,
    /// R4 total new VFX + VAT + 64k GPU PBD VRAM in MiB (`<= 24.0 MiB`).
    pub total_new_vfx_vram_mib: f32,
}

/// Live animation, footing, OGC cloth & active-ragdoll counters updated each frame by
/// `poc_anim.rs`, `poc_footing.rs`, `poc_cloth_ogc.rs`, and `active_ragdoll.rs`.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct PocAnimTelemetry {
    pub foot_gap_mm: f32,
    pub blend_duration_s: f32,
    pub swing_chain_skip_ms: f32,
    pub ragdoll_active: bool,
    pub ragdoll_step_penetration_mm: f32,
    /// R2 `TriangleBvh` Zone 2 stair dual-foot clearance error (mean & P99 in mm).
    pub stair_foot_err_mean_mm: f32,
    pub stair_foot_err_p99_mm: f32,
    /// R2 gait discontinuity / reset counter (`0`).
    pub gait_resets: u32,
    /// R2 IPC arm-vs-torso intersecting triangle count (`0`).
    pub arm_torso_clip_tris: u32,
    /// R2 peak Holden Dead-Blend window in milliseconds (`<= 200.0`).
    pub dead_blend_max_ms: f32,
    /// R2 joint orientation pop spikes `> 45°/tick` (`0`).
    pub joint_pop_spikes_gt45deg: u32,
    /// R2 phase-matched follow-up windup reduction percentage (`>= 40.0`).
    pub phase_chain_windup_reduction_pct: f32,
    /// R3 ragdoll-vs-Zone-3 furniture penetration count (`0`).
    pub ragdoll_furniture_penetrations: u32,
    /// R3 OGC character robe cloth intersecting triangle count (`0`).
    pub cloth_clip_tris: u32,
    /// R3 OGC single-sided cloth minimum body clearance in mm (`>= 0.8 mm`).
    pub cloth_ogc_min_margin_mm: f32,
    /// R3 per-frame cloth VBD/XPBD + OGC CPU time in microseconds (`<= 350.0 us`).
    pub cloth_cpu_us: f32,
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
    wall_clank_events: u32,
    flat_slap_events: u32,
    bind_leverage_events: u32,
    zmp_slip_steps: u32,
    phase_chain_skips: u32,
    prop_breaks_total: u32,
    ai_delay_ticks: u8,
    ai_tokens_active: u8,
    blade_penetration_mm: f32,
    pd_pose_err_deg: f32,
    foot_gap_mm: f32,
    stair_foot_err_mean_mm: f32,
    stair_foot_err_p99_mm: f32,
    gait_resets: u32,
    arm_torso_clip_tris: u32,
    blend_duration_s: f32,
    dead_blend_max_ms: f32,
    joint_pop_spikes_gt45deg: u32,
    swing_chain_skip_ms: f32,
    phase_chain_windup_reduction_pct: f32,
    ragdoll_active: bool,
    ragdoll_step_penetration_mm: f32,
    ragdoll_furniture_penetrations: u32,
    cloth_clip_tris: u32,
    cloth_ogc_min_margin_mm: f32,
    cloth_cpu_us: f32,
    sim_step_us: u64,
    state_hash_hex: &'a str,
    masked_wpo_draws: u32,
    pom_decals_active: u32,
    rbd_vat_instances: u32,
    pbd_grains_active: u32,
    point_lights_active: u32,
    vfx_gpu_ms: f32,
    pyro_6way_active: u32,
    sword_trail_segments: u32,
    crawling_arc_walkers_active: u32,
    surface_arc_cpu_us: f32,
    decal_debris_draw_calls: u32,
    vfx_atlas_vram_mib: f32,
    debris_shards_active: u32,
    debris_xpbd_cpu_us: f32,
    rbd_vat_total_mib: f32,
    gpu_pbd_grains_active: u32,
    gpu_pbd_draw_calls: u32,
    gpu_pbd_ms: f32,
    total_vfx_cloth_pbd_gpu_ms: f32,
    overdraw_factor: f32,
    total_new_vfx_vram_mib: f32,
    weapons_exercised_count: u32,
    duel_1v2_attack_tokens_max: u8,
    peak_job_ram_gib: f32,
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
            wall_clank_events: sim.wall_clank_events_total,
            flat_slap_events: sim.flat_slap_events_total,
            bind_leverage_events: sim.bind_leverage_events_total,
            zmp_slip_steps: sim.zmp_slip_steps_total,
            phase_chain_skips: sim.phase_chain_skips_total,
            prop_breaks_total: sim.prop_breaks_total,
            ai_delay_ticks: sim.parity_ai.delay_ticks,
            ai_tokens_active: sim.parity_ai.attack_tokens_active,
            blade_penetration_mm: sim.blade_penetration_mm,
            pd_pose_err_deg: sim.pd_pose_err_deg,
            foot_gap_mm: anim.foot_gap_mm,
            stair_foot_err_mean_mm: anim.stair_foot_err_mean_mm,
            stair_foot_err_p99_mm: anim.stair_foot_err_p99_mm,
            gait_resets: anim.gait_resets,
            arm_torso_clip_tris: anim.arm_torso_clip_tris,
            blend_duration_s: anim.blend_duration_s,
            dead_blend_max_ms: anim.dead_blend_max_ms,
            joint_pop_spikes_gt45deg: anim.joint_pop_spikes_gt45deg,
            swing_chain_skip_ms: anim.swing_chain_skip_ms,
            phase_chain_windup_reduction_pct: anim.phase_chain_windup_reduction_pct,
            ragdoll_active: anim.ragdoll_active,
            ragdoll_step_penetration_mm: anim.ragdoll_step_penetration_mm,
            ragdoll_furniture_penetrations: anim.ragdoll_furniture_penetrations,
            cloth_clip_tris: anim.cloth_clip_tris,
            cloth_ogc_min_margin_mm: anim.cloth_ogc_min_margin_mm,
            cloth_cpu_us: anim.cloth_cpu_us,
            sim_step_us: sim.last_layer_a_step_us,
            state_hash_hex: &sim.state_hash_hex,
            masked_wpo_draws: vfx.masked_wpo_draws,
            pom_decals_active: vfx.pom_decals_active,
            rbd_vat_instances: vfx.rbd_vat_instances,
            pbd_grains_active: vfx.pbd_grains_active,
            point_lights_active: vfx.point_lights_active,
            vfx_gpu_ms: vfx.vfx_gpu_ms,
            pyro_6way_active: vfx.pyro_6way_active,
            sword_trail_segments: vfx.sword_trail_segments,
            crawling_arc_walkers_active: vfx.crawling_arc_walkers_active,
            surface_arc_cpu_us: vfx.surface_arc_cpu_us,
            decal_debris_draw_calls: vfx.decal_debris_draw_calls,
            vfx_atlas_vram_mib: vfx.vfx_atlas_vram_mib,
            debris_shards_active: vfx.debris_shards_active,
            debris_xpbd_cpu_us: vfx.debris_xpbd_cpu_us,
            rbd_vat_total_mib: vfx.rbd_vat_total_mib,
            gpu_pbd_grains_active: vfx.gpu_pbd_grains_active,
            gpu_pbd_draw_calls: vfx.gpu_pbd_draw_calls,
            gpu_pbd_ms: vfx.gpu_pbd_ms,
            total_vfx_cloth_pbd_gpu_ms: vfx.total_vfx_cloth_pbd_gpu_ms,
            overdraw_factor: vfx.overdraw_factor,
            total_new_vfx_vram_mib: vfx.total_new_vfx_vram_mib,
            weapons_exercised_count: sim.weapons_exercised_mask.count_ones(),
            duel_1v2_attack_tokens_max: sim.duel_1v2_attack_tokens_max,
            peak_job_ram_gib: current_peak_ram_gib() as f32,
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

/// Real OS-measured peak process working-set RAM in GiB (`K32GetProcessMemoryInfo` on Windows,
/// zero extra crate dependencies) for R3/R4 `peak_job_ram_gib <= 13.5 / 14.5 GiB` enforcement.
#[cfg(windows)]
pub fn current_peak_ram_gib() -> f64 {
    #[repr(C)]
    #[derive(Default)]
    struct ProcessMemoryCounters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
        fn K32GetProcessMemoryInfo(
            process: *mut std::ffi::c_void,
            ppsmem_counters: *mut ProcessMemoryCounters,
            cb: u32,
        ) -> i32;
    }
    let mut pmc = ProcessMemoryCounters {
        cb: std::mem::size_of::<ProcessMemoryCounters>() as u32,
        ..Default::default()
    };
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb) };
    if ok != 0 {
        pmc.peak_working_set_size as f64 / (1024.0 * 1024.0 * 1024.0)
    } else {
        0.0
    }
}

#[cfg(not(windows))]
pub fn current_peak_ram_gib() -> f64 {
    0.0
}

/// Deterministic 48 kHz stereo PCM WAV audio synthesizer for `jianghu_poc`
/// implementing `jianghu_capture::AudioCaptureSink`.
///
/// When `dugu_spatial` is enabled (`--dugu-gen7`), applies physically modeled 3D Woodworth
/// ITD/ILD stereo spatialization against the live camera pose, a 4-channel Hadamard FDN Northern
/// Song stone-courtyard reverb (`[1381, 1877, 2447, 3109]` sample delay lines), Phase-3 64-sword
/// harmonic steel chorus shimmer, and strict 2-pass `-9.0 dBFS` peak normalization (`0` clips!).
#[derive(Clone, Debug, Default)]
pub struct PocAudioSynth {
    events: Vec<PocVfxEvent>,
    loco_cues: Vec<crate::loco_v5::LocoV5AudioCue>,
    dugu_spatial: bool,
    loco_v5_spatial: bool,
    cam_poses: Vec<(u64, Vec3, Vec3)>,
}

impl PocAudioSynth {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn new_with_dugu_spatial(dugu_spatial: bool) -> Self {
        Self::new_with_profiles(dugu_spatial, false)
    }

    pub fn new_with_profiles(dugu_spatial: bool, loco_v5_spatial: bool) -> Self {
        Self {
            events: Vec::new(),
            loco_cues: Vec::new(),
            dugu_spatial,
            loco_v5_spatial,
            cam_poses: Vec::with_capacity(640),
        }
    }

    pub fn push_events(&mut self, events: &[PocVfxEvent]) {
        self.events.extend_from_slice(events);
    }

    pub fn push_loco_cues(&mut self, cues: &[crate::loco_v5::LocoV5AudioCue]) {
        self.loco_cues.extend_from_slice(cues);
    }

    pub fn push_camera_pose(&mut self, tick: u64, eye: Vec3, right: Vec3) {
        if self.dugu_spatial || self.loco_v5_spatial {
            self.cam_poses
                .push((tick, eye, right.normalize_or(Vec3::X)));
        }
    }

    fn camera_pose_at_tick(&self, tick: u64) -> (Vec3, Vec3) {
        if let Some(&(_, eye, right)) = self.cam_poses.iter().rev().find(|&&(t, _, _)| t <= tick) {
            (eye, right)
        } else {
            (Vec3::new(-3.8, 2.35, 4.4), Vec3::X)
        }
    }
}

/// 4-channel orthogonal Hadamard Feedback Delay Network modeling Northern Song stone courtyard
/// early-to-late reflections (`28.8..64.8 ms` prime delay lines + stone high-frequency damping).
fn apply_courtyard_hadamard_fdn(left: &mut [f32], right: &mut [f32]) {
    const D0: usize = 1_381;
    const D1: usize = 1_877;
    const D2: usize = 2_447;
    const D3: usize = 3_109;
    let mut b0 = vec![0.0_f32; D0];
    let mut b1 = vec![0.0_f32; D1];
    let mut b2 = vec![0.0_f32; D2];
    let mut b3 = vec![0.0_f32; D3];
    let (mut i0, mut i1, mut i2, mut i3) = (0usize, 0usize, 0usize, 0usize);
    let mut lp = [0.0_f32; 4];
    const FB: f32 = 0.42;
    const DAMP: f32 = 0.58;
    const WET: f32 = 0.28;

    for (l_slot, r_slot) in left.iter_mut().zip(right.iter_mut()) {
        let dry_l = *l_slot;
        let dry_r = *r_slot;

        // Read & stone-absorption lowpass filter each delay line
        let r0 = b0[i0];
        let r1 = b1[i1];
        let r2 = b2[i2];
        let r3 = b3[i3];
        lp[0] = lp[0] + DAMP * (r0 - lp[0]);
        lp[1] = lp[1] + DAMP * (r1 - lp[1]);
        lp[2] = lp[2] + DAMP * (r2 - lp[2]);
        lp[3] = lp[3] + DAMP * (r3 - lp[3]);

        // Orthogonal 4x4 Hadamard matrix (`0.5 * H_4`) with decorrelated stereo output taps
        let h0 = 0.5 * (lp[0] + lp[1] + lp[2] + lp[3]);
        let h1 = 0.5 * (lp[0] - lp[1] + lp[2] - lp[3]);
        let h2 = 0.5 * (lp[0] + lp[1] - lp[2] - lp[3]);
        let h3 = 0.5 * (lp[0] - lp[1] - lp[2] + lp[3]);

        b0[i0] = dry_l + h0 * FB;
        b1[i1] = dry_r + h1 * FB;
        b2[i2] = 0.85 * dry_l - 0.15 * dry_r + h2 * FB;
        b3[i3] = -0.15 * dry_l + 0.85 * dry_r + h3 * FB;

        i0 = (i0 + 1) % D0;
        i1 = (i1 + 1) % D1;
        i2 = (i2 + 1) % D2;
        i3 = (i3 + 1) % D3;

        *l_slot = dry_l + WET * (h0 + h1) * 0.5;
        *r_slot = dry_r + WET * (h2 - h3) * 0.5;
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

        let spatial_mode = self.dugu_spatial || self.loco_v5_spatial;
        // Subtle Northern Song guqin/wind courtyard ambience bed: under `--dugu-gen7` / `--loco-v5`, uses
        // genuinely decorrelated stereo pentatonic harmonics + quadrature bamboo breeze (`lr_corr < 0.75`).
        for (i, (l_slot, r_slot)) in left.iter_mut().zip(right.iter_mut()).enumerate() {
            let t = i as f32 / SAMPLE_RATE as f32;
            if spatial_mode {
                let l_str = (TAU * 110.0 * t).sin() * 0.032
                    + (TAU * 220.0 * t + 0.6).sin() * 0.018
                    + ((TAU * 0.31 * t).cos() * 0.5 + 0.5) * 0.016 * (TAU * 293.66 * t).sin();
                let r_str = (TAU * 165.0 * t + 1.4).sin() * 0.032
                    + (TAU * 247.5 * t + 2.2).sin() * 0.018
                    + ((TAU * 0.37 * t).sin() * 0.5 + 0.5) * 0.016 * (TAU * 329.63 * t).sin();
                *l_slot += l_str;
                *r_slot += r_str;
            } else {
                let drone = (TAU * 110.0 * t).sin() * 0.035 + (TAU * 165.0 * t).sin() * 0.022;
                let breeze = ((TAU * 0.35 * t).sin() * 0.5 + 0.5) * 0.015 * (TAU * 220.0 * t).sin();
                *l_slot += drone + breeze;
                *r_slot += drone - breeze * 0.6;
            }
        }

        // Synthesize deterministic procedural combat & VFX foley cues locked to Layer-A tick times.
        for ev in &self.events {
            let start = ((ev.tick as f64 / 60.0) * SAMPLE_RATE as f64) as usize;
            if start >= total_samples {
                continue;
            }
            let (gain_l, gain_r, itd_l, itd_r) = if spatial_mode {
                let (cam_eye, cam_right) = self.camera_pose_at_tick(ev.tick);
                let ev_pos = mm_to_vec3(ev.origin_mm);
                let to_ev = ev_pos - cam_eye;
                let dist = to_ev.length().max(0.5);
                let dist_atten = (1.0 / (1.0 + 0.12 * (dist - 2.0).max(0.0))).clamp(0.28, 1.0);
                let sin_az = (to_ev / dist).dot(cam_right).clamp(-0.98, 0.98);
                let az = sin_az.asin();
                // Woodworth spherical-head ITD (`a = 8.75 cm`, `c = 343 m/s`) -> `0..31` samples
                let itd_sec = (0.0875 / 343.0) * (az.abs() + sin_az.abs());
                let itd_samp = (itd_sec * SAMPLE_RATE as f32).round() as usize;
                let (dl, dr) = if sin_az >= 0.0 {
                    (itd_samp, 0)
                } else {
                    (0, itd_samp)
                };
                let ild_l = (0.5 * (1.0 - sin_az * 0.96)).sqrt() * dist_atten;
                let ild_r = (0.5 * (1.0 + sin_az * 0.96)).sqrt() * dist_atten;
                (ild_l, ild_r, dl, dr)
            } else {
                let pan = (ev.origin_mm[0] as f32 / 12_000.0).clamp(-0.85, 0.85);
                ((0.5 * (1.0 - pan)).sqrt(), (0.5 * (1.0 + pan)).sqrt(), 0, 0)
            };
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
                PocVfxEventKind::WallClankSpark => 16_800, // 0.35s crimson pillar steel-wood clank
                PocVfxEventKind::FlatSlapBounce => 14_400, // 0.30s dull flat-blade deflection slap
                PocVfxEventKind::BindLeveragePush => 21_600, // 0.45s grinding steel leverage push
                PocVfxEventKind::VectorHeatArcBurst => 24_000, // 0.50s crisp crackling Qi arc burst
                PocVfxEventKind::DecalBatchImpact => 12_000, // 0.25s crisp blade-gouge/splatter impact
                PocVfxEventKind::PropShatterWood => 26_400,  // 0.55s lacquer timber splinter crack
                PocVfxEventKind::PropShatterStone => 31_200, // 0.65s heavy limestone fracture rumble
                PocVfxEventKind::ClothWakeGust => 14_400,    // 0.30s sweeping silk wake gust
                PocVfxEventKind::GpuPbdShockwave => 28_800,  // 0.60s resonant Chladni Qi sand wave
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
                    PocVfxEventKind::WallClankSpark => {
                        let timber = (TAU * 310.0 * dt).sin() * 0.50;
                        let clang =
                            (TAU * 2_280.0 * dt).sin() * 0.35 + (TAU * 3_490.0 * dt).sin() * 0.25;
                        (timber + clang) * env * amp
                    }
                    PocVfxEventKind::FlatSlapBounce => {
                        let slap =
                            (TAU * 420.0 * dt).sin() * 0.55 + (TAU * 890.0 * dt).sin() * 0.30;
                        slap * env * amp
                    }
                    PocVfxEventKind::BindLeveragePush => {
                        let scrape =
                            (TAU * 1_460.0 * dt).sin() * 0.45 + (TAU * 2_190.0 * dt).sin() * 0.35;
                        scrape * env * amp
                    }
                    PocVfxEventKind::VectorHeatArcBurst => {
                        let hum =
                            (TAU * 780.0 * dt).sin() * 0.40 + (TAU * 1_960.0 * dt).sin() * 0.35;
                        let snap = if offset % 251 < 20 { 0.85 } else { 0.20 };
                        hum * snap * env * amp
                    }
                    PocVfxEventKind::DecalBatchImpact => {
                        let thump =
                            (TAU * 165.0 * dt).sin() * 0.55 + (TAU * 1_320.0 * dt).sin() * 0.25;
                        thump * env * amp
                    }
                    PocVfxEventKind::PropShatterWood => {
                        let crack =
                            (TAU * 280.0 * dt).sin() * 0.50 + (TAU * 920.0 * dt).sin() * 0.35;
                        let snap = if offset % 193 < 18 { 0.80 } else { 0.30 };
                        crack * snap * env * amp
                    }
                    PocVfxEventKind::PropShatterStone => {
                        let rumble =
                            (TAU * 82.0 * dt).sin() * 0.65 + (TAU * 190.0 * dt).sin() * 0.30;
                        rumble * env * amp
                    }
                    PocVfxEventKind::ClothWakeGust => {
                        let whoosh = (TAU * (180.0 + 260.0 * (1.0 - frac)) * dt).sin() * 0.30;
                        whoosh * env * amp
                    }
                    PocVfxEventKind::GpuPbdShockwave => {
                        let wave =
                            (TAU * 220.0 * dt).sin() * 0.50 + (TAU * 528.0 * dt).sin() * 0.35;
                        wave * env * amp
                    }
                };
                if idx + itd_l < total_samples {
                    left[idx + itd_l] += sample * gain_l;
                }
                if idx + itd_r < total_samples {
                    right[idx + itd_r] += sample * gain_r;
                }
            }
        }

        // Synthesize deterministic 3D-spatialized granite footsteps, pivot scuffs, silk swooshes,
        // and forged-steel Jian whispers for `--loco-v5`!
        for cue in &self.loco_cues {
            let start = ((cue.tick as f64 / 60.0) * SAMPLE_RATE as f64) as usize;
            if start >= total_samples {
                continue;
            }
            let (cam_eye, cam_right) = self.camera_pose_at_tick(cue.tick);
            let to_ev = cue.world_pos - cam_eye;
            let dist = to_ev.length().max(0.5);
            let dist_atten = (1.0 / (1.0 + 0.14 * (dist - 1.8).max(0.0))).clamp(0.32, 1.0);
            let sin_az = (to_ev / dist).dot(cam_right).clamp(-0.96, 0.96);
            let az = sin_az.asin();
            let itd_sec = (0.0875 / 343.0) * (az.abs() + sin_az.abs());
            let itd_samp = (itd_sec * SAMPLE_RATE as f32).round() as usize;
            let (itd_l, itd_r) = if sin_az >= 0.0 {
                (itd_samp, 0)
            } else {
                (0, itd_samp)
            };
            let gain_l = (0.5 * (1.0 - sin_az * 0.94)).sqrt() * dist_atten;
            let gain_r = (0.5 * (1.0 + sin_az * 0.94)).sqrt() * dist_atten;
            let amp = cue.intensity.clamp(0.25, 1.0) * 0.52;
            let len_samples: usize = match cue.kind {
                crate::loco_v5::LocoV5AudioKind::FootstepHeelLeft
                | crate::loco_v5::LocoV5AudioKind::FootstepHeelRight => 6_200, // 130 ms stone boot tap
                crate::loco_v5::LocoV5AudioKind::PivotScuff => 9_600, // 200 ms stone pivot grit
                crate::loco_v5::LocoV5AudioKind::SilkClothSwoosh => 14_400, // 300 ms silk ripple
                crate::loco_v5::LocoV5AudioKind::BladeAirWhisper => 13_200, // 275 ms Jian air-slice
            };
            let end = (start + len_samples).min(total_samples);
            for (offset, idx) in (start..end).enumerate() {
                let dt = offset as f32 / SAMPLE_RATE as f32;
                let frac = offset as f32 / len_samples as f32;
                let noise = ((idx as u32)
                    .wrapping_mul(1_664_525)
                    .wrapping_add(1_013_904_223)
                    >> 16) as f32
                    / 32_768.0
                    - 1.0;
                let sample = match cue.kind {
                    crate::loco_v5::LocoV5AudioKind::FootstepHeelLeft => {
                        let env = (1.0 - frac).powf(4.2) * (offset as f32 / 28.0).min(1.0);
                        let thud =
                            (TAU * 112.0 * dt).sin() * 0.58 + (TAU * 238.0 * dt).sin() * 0.24;
                        let stone_click = (TAU * 1_180.0 * dt).sin() * 0.18 + noise * 0.34;
                        (thud + stone_click) * env * amp
                    }
                    crate::loco_v5::LocoV5AudioKind::FootstepHeelRight => {
                        let env = (1.0 - frac).powf(4.2) * (offset as f32 / 28.0).min(1.0);
                        let thud =
                            (TAU * 124.0 * dt).sin() * 0.56 + (TAU * 256.0 * dt).sin() * 0.25;
                        let stone_click = (TAU * 1_290.0 * dt).sin() * 0.18 + noise * 0.32;
                        (thud + stone_click) * env * amp
                    }
                    crate::loco_v5::LocoV5AudioKind::PivotScuff => {
                        let env = (frac * 5.0).min(1.0) * (1.0 - frac).powf(2.0);
                        let grit = noise * 0.52 + (TAU * 620.0 * dt).sin() * 0.22;
                        grit * env * amp * 0.85
                    }
                    crate::loco_v5::LocoV5AudioKind::SilkClothSwoosh => {
                        let env = (frac * 3.8).min(1.0) * (1.0 - frac).powf(1.8);
                        let sweep = 210.0 + 340.0 * (1.0 - frac);
                        ((TAU * sweep * dt).sin() * 0.28 + noise * 0.32) * env * amp * 0.65
                    }
                    crate::loco_v5::LocoV5AudioKind::BladeAirWhisper => {
                        let env = (frac * 4.5).min(1.0) * (1.0 - frac).powf(2.2);
                        let ring = (TAU * (880.0 + 420.0 * (1.0 - frac)) * dt).sin() * 0.36
                            + (TAU * 2_240.0 * dt).sin() * 0.16;
                        (ring + noise * 0.24) * env * amp * 0.72
                    }
                };
                if idx + itd_l < total_samples {
                    left[idx + itd_l] += sample * gain_l;
                }
                if idx + itd_r < total_samples {
                    right[idx + itd_r] += sample * gain_r;
                }
            }
        }

        if self.dugu_spatial {
            // Phase 3 (`ticks 470..600` -> `7.83 s .. 10.0 s`): 64-Sword Bagua harmonic steel chorus
            // with orbital stereo panning sweeping across the Bagua Sanctum.
            let p3_start = ((470.0 / 60.0) * SAMPLE_RATE as f64) as usize;
            let p3_end = total_samples.min(((600.0 / 60.0) * SAMPLE_RATE as f64) as usize);
            if p3_start < p3_end {
                let span = (p3_end - p3_start) as f32;
                let freqs = [293.66_f32, 329.63, 440.0, 587.33, 880.0, 1_318.5];
                for (offset, idx) in (p3_start..p3_end).enumerate() {
                    let t = offset as f32 / SAMPLE_RATE as f32;
                    let u = offset as f32 / span;
                    let env = (u * 5.0).min(1.0) * (1.0 - ((u - 0.85).max(0.0) / 0.15)).max(0.2);
                    let mut s_l = 0.0_f32;
                    let mut s_r = 0.0_f32;
                    for (fi, &hz) in freqs.iter().enumerate() {
                        let pan =
                            (TAU * (0.42 + fi as f32 * 0.13) * t + fi as f32 * 1.1).sin() * 0.92;
                        let tone_l = (TAU * hz * t).sin() * (0.048 / (1.0 + fi as f32 * 0.35));
                        let tone_r = (TAU * hz * t + 1.15 + fi as f32 * 0.4).sin()
                            * (0.048 / (1.0 + fi as f32 * 0.35));
                        s_l += tone_l * (0.5 * (1.0 - pan)).sqrt();
                        s_r += tone_r * (0.5 * (1.0 + pan)).sqrt();
                    }
                    left[idx] += s_l * env;
                    right[idx] += s_r * env;
                }
            }
        }
        if spatial_mode {
            // 4-channel Hadamard FDN courtyard acoustic reverb
            apply_courtyard_hadamard_fdn(&mut left, &mut right);
        }

        // 2-Pass Peak Normalization: strict `-9.0 dBFS` (`0.3548`) for `--dugu-gen7` / `--loco-v5` 0-clip
        // headroom before FFmpeg AAC muxing; `-1.5 dBFS` (`0.84`) for legacy R0..R4 parity.
        let peak = left
            .iter()
            .chain(right.iter())
            .fold(0.0_f32, |acc, &v| acc.max(v.abs()))
            .max(1e-4);
        let target_peak = if spatial_mode { 0.3548 } else { 0.84 };
        let norm = if spatial_mode {
            (target_peak / peak).min(4.0)
        } else {
            (target_peak / peak).min(1.0)
        };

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
        Ok((self.events.len() + self.loco_cues.len()).max(1))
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

/// Static-camera (`qa/burst_00`, Beat 0) and gentle-moving-camera (`qa/burst_01`, Beat 1
/// establishing wide dolly) 3-frame bursts using explicit absolute frame indices
/// (`frame_0034..0036.png`, `frame_0196..0198.png`) so `tools/sota_visual_critic.py` aligns
/// camera deltas via `filename_frame_indices` automatically!
pub const POC_R0_BURST_SCHEDULE: &[(u32, &str)] = &[
    (34, "qa/burst_00/frame_0034.png"),
    (35, "qa/burst_00/frame_0035.png"),
    (36, "qa/burst_00/frame_0036.png"),
    (196, "qa/burst_01/frame_0196.png"),
    (197, "qa/burst_01/frame_0197.png"),
    (198, "qa/burst_01/frame_0198.png"),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dugu_spatial_audio_writes_valid_48khz_minus_9_dbfs_wav_with_zero_clips() {
        let mut synth = PocAudioSynth::new_with_dugu_spatial(true);
        synth.push_camera_pose(0, Vec3::new(-3.8, 2.35, 4.4), Vec3::X);
        synth.push_camera_pose(
            480,
            Vec3::new(0.65, 2.61, 11.45),
            Vec3::new(0.75, 0.0, 0.66),
        );
        synth.push_events(&[
            PocVfxEvent {
                tick: 76,
                kind: PocVfxEventKind::BladeBindSpark,
                origin_mm: [1_800, 1_300, 0],
                dir_q16: [0, 0, 65_536],
                intensity_bps: 10_000,
                target_duelist: 1,
            },
            PocVfxEvent {
                tick: 520,
                kind: PocVfxEventKind::GpuPbdShockwave,
                origin_mm: [5_000, 60, 6_500],
                dir_q16: [0, 65_536, 0],
                intensity_bps: 10_000,
                target_duelist: 255,
            },
        ]);
        let tmp_wav = std::env::temp_dir().join("dugu_gen7_audio_unit_test.wav");
        let cues = synth.write_wav(&tmp_wav, 10.0).expect("write wav");
        assert_eq!(cues, 2);
        let bytes = fs::read(&tmp_wav).expect("read wav");
        let _ = fs::remove_file(&tmp_wav);
        assert!(bytes.len() > 44);
        let mut max_abs = 0i32;
        let mut diff_energy = 0.0_f64;
        let mut sum_ll = 0.0_f64;
        let mut sum_rr = 0.0_f64;
        let mut sum_lr = 0.0_f64;
        for chunk in bytes[44..].chunks_exact(4) {
            let l = i16::from_le_bytes([chunk[0], chunk[1]]) as i32;
            let r = i16::from_le_bytes([chunk[2], chunk[3]]) as i32;
            max_abs = max_abs.max(l.abs()).max(r.abs());
            diff_energy += f64::from((l - r).abs());
            let fl = f64::from(l);
            let fr = f64::from(r);
            sum_ll += fl * fl;
            sum_rr += fr * fr;
            sum_lr += fl * fr;
        }
        let lr_corr = sum_lr / (sum_ll * sum_rr).sqrt().max(1e-9);
        let peak_dbfs = 20.0 * (max_abs as f64 / f64::from(i16::MAX)).log10();
        assert!(
            (-9.3..=-8.8).contains(&peak_dbfs),
            "expected -9.0 dBFS normalized peak, got {peak_dbfs:.2} dBFS"
        );
        assert!(max_abs < i16::MAX as i32, "zero clipped samples");
        assert!(
            diff_energy > 10_000.0 && lr_corr < 0.85,
            "expected genuine stereo Woodworth ITD/ILD separation with lr_corr < 0.85 (got {lr_corr:.3})"
        );
    }
}
