//! M26: Lifetime Track Recorder & Runtime Spatial/Physics Anomaly Detector.
//!
//! Streams one structured JSONL telemetry record per rendered frame (`track_log.jsonl`) plus
//! quantitative geomorphology & ecology metrics (`ecology_metrics.json`) so `tools/frame_review_qa.py`
//! can cross-check visual pixels against exact 3D coordinates, footing contact, biome coverage,
//! camera safety, and simulation determinism hashes across an entire lifetime journey.

use bevy::prelude::*;
use jianghu_sim::SimWorld;
use jianghu_world::{GeoBiome, GeoEcologyMetrics};
use serde::Serialize;
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{BufWriter, Write},
    path::PathBuf,
};

#[derive(Serialize)]
struct EcologyMetricsExport {
    region_zh: &'static str,
    metrics: GeoEcologyMetrics,
    biome_names: [(&'static str, &'static str, f32); GeoBiome::COUNT],
}

#[derive(Serialize)]
struct TrackFrameRecord<'a> {
    frame: u32,
    tick: u64,
    day: u16,
    shichen: &'a str,
    time_of_day: f32,
    region: &'a str,
    biome_code: &'a str,
    biome_zh: &'a str,
    room_zh: &'a str,
    is_indoors: bool,
    on_rooftop: bool,
    x_m: f32,
    y_m: f32,
    z_m: f32,
    terrain_y_m: f32,
    foot_gap_m: f32,
    slope_deg: f32,
    speed_m_s: f32,
    cam_x: f32,
    cam_y: f32,
    cam_z: f32,
    cam_zoom: f32,
    cam_orbit_rad: f32,
    fps: f32,
    active_vfx: usize,
    active_projectiles: usize,
    boss_awake: bool,
    world_map_open: bool,
    state_hash_hex: String,
    keyframe: Option<&'a str>,
    anomalies: Vec<String>,
}

#[derive(Resource)]
pub struct LifetimeTrackRecorder {
    writer: Option<BufWriter<File>>,
    pub log_path: PathBuf,
    pub ecology_path: PathBuf,
    pub frames_logged: u32,
    pub anomaly_frames: u32,
    pub regions_visited: BTreeSet<&'static str>,
    pub biomes_visited: BTreeSet<&'static str>,
    pub min_elev_m: f32,
    pub max_elev_m: f32,
    prev_pos_mm: (i32, i32),
    stuck_streak: u32,
    finalized: bool,
}

impl LifetimeTrackRecorder {
    pub fn open(log_path: PathBuf, metrics: &GeoEcologyMetrics) -> Result<Self, String> {
        if let Some(parent) = log_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let ecology_path = log_path
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .join("ecology_metrics.json");

        let all_biomes = [
            GeoBiome::RiverChannel,
            GeoBiome::RiparianBank,
            GeoBiome::TemperateBroadleaf,
            GeoBiome::MontaneConifer,
            GeoBiome::AlpineScree,
            GeoBiome::AlpineSnowPeak,
            GeoBiome::DesertDune,
            GeoBiome::SandstoneYardang,
            GeoBiome::DesertOasis,
        ];
        let mut biome_names = [("", "", 0.0f32); GeoBiome::COUNT];
        for (i, b) in all_biomes.iter().enumerate() {
            biome_names[i] = (b.code(), b.name_zh(), metrics.biome_pct[i]);
        }
        let eco_export = EcologyMetricsExport {
            region_zh: "祁连大漠 · 沧浪雪峰",
            metrics: metrics.clone(),
            biome_names,
        };
        if let Ok(json) = serde_json::to_string_pretty(&eco_export) {
            let _ = fs::write(&ecology_path, json);
        }

        let file =
            File::create(&log_path).map_err(|e| format!("create {}: {e}", log_path.display()))?;
        Ok(Self {
            writer: Some(BufWriter::new(file)),
            log_path,
            ecology_path,
            frames_logged: 0,
            anomaly_frames: 0,
            regions_visited: BTreeSet::new(),
            biomes_visited: BTreeSet::new(),
            min_elev_m: f32::MAX,
            max_elev_m: f32::MIN,
            prev_pos_mm: (0, 0),
            stuck_streak: 0,
            finalized: false,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_frame(
        &mut self,
        frame: u32,
        sim: &SimWorld,
        time_of_day: f32,
        cam_pos: Vec3,
        cam_zoom: f32,
        cam_orbit_rad: f32,
        fps: f32,
        move_requested: bool,
        world_map_open: bool,
        keyframe: Option<&str>,
    ) {
        let Some(writer) = self.writer.as_mut() else {
            return;
        };
        let px_m = sim.player.x_mm as f32 * 0.001;
        let py_m = sim.player.elevation_mm as f32 * 0.001;
        let pz_m = sim.player.z_mm as f32 * 0.001;
        let in_tomb = sim.active_tomb.active_inside;
        let terrain_mm = if in_tomb {
            jianghu_world::TOMB_FLOOR_Y_MM
        } else {
            sim.scene
                .terrain_height_at(
                    sim.player.x_mm,
                    sim.player.z_mm,
                    sim.player.elevation_mm.max(30_000),
                )
                .0
        };
        let terrain_y_m = terrain_mm as f32 * 0.001;
        let foot_gap_m = py_m - terrain_y_m;
        let (slope_deg, biome_code, biome_zh) = if in_tomb {
            (0.0, "subterranean_tomb", "幽冥地宫")
        } else {
            sim.scene
                .geo_field
                .sample_ecology(sim.player.x_mm, sim.player.z_mm)
                .map_or((0.0, "settlement", sim.player.room_name_zh), |(s, b)| {
                    (s, b.code(), b.name_zh())
                })
        };
        let speed_m_s =
            (sim.player.vel_x_mm as f32 * 0.001).hypot(sim.player.vel_z_mm as f32 * 0.001);

        let moved_mm = (sim.player.x_mm - self.prev_pos_mm.0).abs()
            + (sim.player.z_mm - self.prev_pos_mm.1).abs();
        if move_requested && moved_mm < 45 {
            self.stuck_streak = self.stuck_streak.saturating_add(1);
        } else {
            self.stuck_streak = 0;
        }
        self.prev_pos_mm = (sim.player.x_mm, sim.player.z_mm);

        let mut anomalies = Vec::new();
        if !px_m.is_finite() || !py_m.is_finite() || !pz_m.is_finite() || !cam_pos.is_finite() {
            anomalies.push("NON_FINITE_POS".to_owned());
        }
        if in_tomb {
            let ox = sim.active_tomb.layout.origin_x_mm as f32 * 0.001;
            let oz = sim.active_tomb.layout.origin_z_mm as f32 * 0.001;
            if (px_m - ox).abs() > 64.0 || pz_m < oz - 72.0 || pz_m > oz + 18.0 {
                anomalies.push("OUT_OF_BOUNDS".to_owned());
            }
        } else {
            let arena_m = sim.scene.continent_half_extent_mm as f32 * 0.001;
            if px_m.abs() > arena_m + 0.5 || pz_m.abs() > arena_m + 0.5 {
                anomalies.push("OUT_OF_BOUNDS".to_owned());
            }
        }
        if !sim.player.is_indoors
            && !sim.player.on_rooftop
            && sim.player.vel_y_mm == 0
            && sim.player.floor_level == 0
        {
            if foot_gap_m > 0.55 {
                anomalies.push(format!("FLOATING_FEET({foot_gap_m:+.2}m)"));
            } else if foot_gap_m < -0.45 {
                anomalies.push(format!("TERRAIN_SINK({foot_gap_m:+.2}m)"));
            }
        }
        let cam_terr_m = if in_tomb {
            terrain_y_m
        } else {
            sim.scene
                .terrain_height_at(
                    (cam_pos.x * 1000.0) as i32,
                    (cam_pos.z * 1000.0) as i32,
                    30_000,
                )
                .0 as f32
                * 0.001
        };
        if cam_pos.y < cam_terr_m + 1.0 {
            anomalies.push(format!(
                "CAMERA_UNDER_TERRAIN(cam={:.1}m,terr={:.1}m)",
                cam_pos.y, cam_terr_m
            ));
        }
        if self.stuck_streak >= 24 {
            anomalies.push(format!("STUCK_MOTION({}f)", self.stuck_streak));
        }

        if !anomalies.is_empty() {
            self.anomaly_frames += 1;
        }
        self.frames_logged += 1;
        self.regions_visited.insert(sim.active_region.name_zh());
        self.biomes_visited.insert(biome_code);
        self.min_elev_m = self.min_elev_m.min(py_m);
        self.max_elev_m = self.max_elev_m.max(py_m);

        let rec = TrackFrameRecord {
            frame,
            tick: sim.tick,
            day: sim.day_count,
            shichen: sim.solar_shichen_zh(),
            time_of_day,
            region: sim.active_region.name_zh(),
            biome_code,
            biome_zh,
            room_zh: sim.player.room_name_zh,
            is_indoors: sim.player.is_indoors,
            on_rooftop: sim.player.on_rooftop,
            x_m: (px_m * 100.0).round() * 0.01,
            y_m: (py_m * 100.0).round() * 0.01,
            z_m: (pz_m * 100.0).round() * 0.01,
            terrain_y_m: (terrain_y_m * 100.0).round() * 0.01,
            foot_gap_m: (foot_gap_m * 1000.0).round() * 0.001,
            slope_deg: (slope_deg * 10.0).round() * 0.1,
            speed_m_s: (speed_m_s * 100.0).round() * 0.01,
            cam_x: (cam_pos.x * 100.0).round() * 0.01,
            cam_y: (cam_pos.y * 100.0).round() * 0.01,
            cam_z: (cam_pos.z * 100.0).round() * 0.01,
            cam_zoom: (cam_zoom * 1000.0).round() * 0.001,
            cam_orbit_rad: (cam_orbit_rad * 1000.0).round() * 0.001,
            fps: (fps * 10.0).round() * 0.1,
            active_vfx: sim.skill_fields.len(),
            active_projectiles: sim.projectiles.len(),
            boss_awake: sim.nearest_awake_boss(40_000).is_some(),
            world_map_open,
            state_hash_hex: sim.state_hash().short_hex(),
            keyframe,
            anomalies,
        };
        if let Ok(line) = serde_json::to_string(&rec) {
            let _ = writeln!(writer, "{line}");
        }
    }

    pub fn finalize(&mut self) {
        if self.finalized {
            return;
        }
        self.finalized = true;
        if let Some(mut w) = self.writer.take() {
            let _ = w.flush();
        }
        println!(
            "[jianghu_track_qa] logged {} frames -> {} (ecology -> {}) | regions={} | biomes={} | elev={:.1}..{:.1}m | anomaly_frames={}",
            self.frames_logged,
            self.log_path.display(),
            self.ecology_path.display(),
            self.regions_visited.len(),
            self.biomes_visited.len(),
            if self.min_elev_m.is_finite() && self.min_elev_m < 1e6 {
                self.min_elev_m
            } else {
                0.0
            },
            if self.max_elev_m.is_finite() && self.max_elev_m > -1e6 {
                self.max_elev_m
            } else {
                0.0
            },
            self.anomaly_frames
        );
    }
}

impl Drop for LifetimeTrackRecorder {
    fn drop(&mut self) {
        self.finalize();
    }
}
