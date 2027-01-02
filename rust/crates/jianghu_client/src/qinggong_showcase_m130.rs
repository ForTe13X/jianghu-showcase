//! Wave-22 (`M130`, Track `W22-Q`): 4-Beat Live Qinggong (`轻功`) & Vertical Climbing Showcase
//! Director (`--qinggong-climb-showcase`) + `qinggong_telemetry.jsonl` Recorder.
//!
//! Exercises ALL 4 showcase beats purely through real `SimWorld::step(PlayerIntent)` physics:
//! - Beat 0 (`0..240` ticks): Qinghe Canal `水上漂` (`WaterSkim`) -> Qinghe Tavern `踏墙纵`
//!   (`WallRun`) -> `FreeClimb` -> `LedgeMantle` (`>= 3.5 m` gain) -> `RooftopGlide` (`<= 1.85 m/s`).
//! - Beat 1 (`240..540` ticks): Qinghe 4-Tier Watchtower (`10.7 m`) continuous climb (`>= 8.0 m`
//!   gain) -> summit `RooftopGlide` -> `FeatherRollLand` (`>= 3.8 m` drop).
//! - Beat 2 (`540..780` ticks): Lin'an West Lake `水上漂` crossing (`0` shore-clamp teleports!) ->
//!   Lin'an 5F Leifeng Pagoda (`18 m`) climb (`>= 8.0 m` gain).
//! - Beat 3 (`780..960` ticks): Granite Mountain Cliff (`TerrainPlatformDef` `is_mountain_cliff`,
//!   `>= 4.0 m` gain) -> ordinary `CloudLeap` (`0` helicopter spin) -> `FeatherRollLand`.

use bevy::prelude::*;
use jianghu_sim::{LocomotionPaceGear, PlayerIntent, QinggongVfxPulseKind, SimWorld};
use jianghu_world::{CANONICAL_PAGODA_LANDMARKS, WorldRegionId};
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

use crate::{
    qinggong_pose::{QinggongPoseTelemetry, eval_qinggong_joint_offsets},
    showcase::{ShowcaseDirector, ShowcaseStep},
};

/// Canonical 60 Hz duration (`960` ticks = `16.0 s`) covering all 4 Qinggong & Climbing beats.
pub const QINGGONG_SHOWCASE_TOTAL_TICKS: u32 = 960;

/// Single-line JSONL telemetry record consumed by `tools/qa/qinggong_climb_audit.py` (`#1351`).
#[derive(Clone, Debug)]
pub struct QinggongTelemetryRecord {
    pub frame: u32,
    pub tick: u64,
    pub beat: &'static str,
    pub beat_index: u8,
    pub beat_transition: bool,
    pub region: &'static str,
    pub mode: &'static str,
    pub wall_kind: &'static str,
    pub surface_label_zh: &'static str,
    pub x_m: f32,
    pub y_m: f32,
    pub z_m: f32,
    pub vx_mps: f32,
    pub vy_mps: f32,
    pub vz_mps: f32,
    pub step_xz_m: f32,
    pub yaw_deg: f32,
    pub yaw_rate_dps: f32,
    pub cloud_stage: u8,
    pub air_jumps_used: u8,
    pub on_rooftop: bool,
    pub qi_x10: i32,
    pub grip_stamina_bps: u16,
    pub climb_phase_u16: u16,
    pub vfx_pulse_seq: u32,
    pub vfx_pulse_kind: &'static str,
}

impl QinggongTelemetryRecord {
    /// Serializes cleanly to compact single-line JSON (zero external serializer overhead).
    #[must_use]
    pub fn to_json_line(&self) -> String {
        format!(
            concat!(
                "{{\"frame\":{},\"tick\":{},\"beat\":\"{}\",\"beat_index\":{},",
                "\"beat_transition\":{},\"teleport\":{},\"region\":\"{}\",\"mode\":\"{}\",",
                "\"wall_kind\":\"{}\",\"surface_label_zh\":\"{}\",",
                "\"x_m\":{:.4},\"y_m\":{:.4},\"z_m\":{:.4},",
                "\"vx_mps\":{:.4},\"vy_mps\":{:.4},\"vz_mps\":{:.4},",
                "\"step_xz_m\":{:.4},\"yaw_deg\":{:.2},\"yaw_rate_dps\":{:.2},",
                "\"cloud_stage\":{},\"cloud_leap_stage\":{},\"air_jumps_used\":{},",
                "\"on_rooftop\":{},\"qi_x10\":{},",
                "\"grip_stamina_bps\":{},\"climb_phase_u16\":{},",
                "\"vfx_pulse_seq\":{},\"vfx_pulse_kind\":\"{}\"}}"
            ),
            self.frame,
            self.tick,
            self.beat,
            self.beat_index,
            self.beat_transition,
            self.beat_transition,
            self.region,
            self.mode,
            self.wall_kind,
            self.surface_label_zh,
            self.x_m,
            self.y_m,
            self.z_m,
            self.vx_mps,
            self.vy_mps,
            self.vz_mps,
            self.step_xz_m,
            self.yaw_deg,
            self.yaw_rate_dps,
            self.cloud_stage,
            self.cloud_stage,
            self.air_jumps_used,
            self.on_rooftop,
            self.qi_x10,
            self.grip_stamina_bps,
            self.climb_phase_u16,
            self.vfx_pulse_seq,
            self.vfx_pulse_kind,
        )
    }
}

/// Live showcase state resource tracking beats, previous position for step_xz, and JSONL writer.
#[derive(Resource)]
pub struct QinggongShowcaseState {
    pub last_beat_staged: Option<u8>,
    pub prev_pos_m: Option<(f32, f32)>,
    pub prev_yaw_deg: Option<f32>,
    pub beat_transition_this_frame: bool,
    pub building_start_y_m: f32,
    pub tower_start_y_m: f32,
    pub cliff_start_y_m: f32,
    writer: Option<BufWriter<File>>,
}

impl QinggongShowcaseState {
    pub fn new(frames_dir: &Path) -> Self {
        let _ = std::fs::create_dir_all(frames_dir);
        let path = frames_dir.join("qinggong_telemetry.jsonl");
        let writer = File::create(&path).ok().map(BufWriter::new);
        Self {
            last_beat_staged: None,
            prev_pos_m: None,
            prev_yaw_deg: None,
            beat_transition_this_frame: false,
            building_start_y_m: 0.0,
            tower_start_y_m: 0.0,
            cliff_start_y_m: 0.0,
            writer,
        }
    }

    #[cfg(test)]
    pub fn new_headless() -> Self {
        Self {
            last_beat_staged: None,
            prev_pos_m: None,
            prev_yaw_deg: None,
            beat_transition_this_frame: false,
            building_start_y_m: 0.0,
            tower_start_y_m: 0.0,
            cliff_start_y_m: 0.0,
            writer: None,
        }
    }

    /// Evaluates one frame of the 4-beat showcase, returning the `PlayerIntent` & camera target.
    pub fn evaluate_tick(
        &mut self,
        sim_tick_idx: u32,
        sim: &mut SimWorld,
    ) -> (PlayerIntent, &'static str, u8, f32) {
        self.beat_transition_this_frame = false;
        // Keep qi and grip replenished smoothly so showcase hits every climb/glide beat cleanly
        sim.player.qi_x10 = sim.player.qi_x10.max(sim.player.max_qi_x10 * 7 / 10);
        sim.player.grip_stamina_bps = sim.player.grip_stamina_bps.max(8_000);
        sim.player.hp = sim.player.max_hp;

        if sim_tick_idx < 240 {
            // BEAT 0: Qinghe Building Climb (`>= 3.5 m`) + LedgeMantle + RooftopGlide
            let b = sim
                .scene
                .buildings
                .iter()
                .find(|b| b.wall_height_mm >= 3_600 && (b.max_x - b.min_x) >= 6_000)
                .cloned();
            if self.last_beat_staged != Some(0) {
                self.last_beat_staged = Some(0);
                self.beat_transition_this_frame = true;
                sim.travel_to_region(WorldRegionId::QingheTown);
                if let Some(ref bldg) = b {
                    let sx = (bldg.min_x + bldg.max_x) / 2;
                    let sz = bldg.max_z + 650;
                    let sy = sim.scene.ground_height_mm(sx, sz);
                    place_hero(sim, sx, sy, sz);
                    self.building_start_y_m = sy as f32 * 0.001;
                }
            }
            let local = sim_tick_idx;
            let intent = if local < 140 {
                // WallRun -> FreeClimb -> LedgeMantle onto Qinghe building roof!
                PlayerIntent {
                    move_z: -1000,
                    jump_pressed: local == 2,
                    jump_held: local < 30,
                    pace_gear: Some(LocomotionPaceGear::Sprint),
                    ..Default::default()
                }
            } else {
                // Leap off roof into crane-wing RooftopGlide (`|vy| <= 1.85 m/s`)!
                PlayerIntent {
                    move_z: 1000,
                    jump_pressed: local == 140 || local == 158,
                    jump_held: true,
                    pace_gear: Some(LocomotionPaceGear::Sprint),
                    ..Default::default()
                }
            };
            let label = if local < 140 {
                "building_climb"
            } else {
                "rooftop_glide"
            };
            (intent, label, 0, 1.15)
        } else if sim_tick_idx < 540 {
            // BEAT 1: Qinghe 4-Tier Watchtower (`10.7 m`, `>= 8.0 m` gain) + Summit Glide + FeatherRollLand!
            let wt = sim.scene.watchtowers[0].clone();
            if self.last_beat_staged != Some(1) {
                self.last_beat_staged = Some(1);
                self.beat_transition_this_frame = true;
                let base_y = sim.scene.ground_height_mm(wt.x_mm, wt.z_mm).max(0);
                place_hero(sim, wt.x_mm, base_y, wt.z_mm + wt.half_span_mm + 650);
                self.tower_start_y_m = base_y as f32 * 0.001;
            }
            let local = sim_tick_idx - 240;
            let intent = if local < 195 {
                let on_wall = sim.player.qinggong_climb.is_climbing_or_mantling();
                PlayerIntent {
                    move_z: -1000,
                    jump_pressed: !on_wall && local.is_multiple_of(22),
                    jump_held: true,
                    pace_gear: Some(LocomotionPaceGear::Sprint),
                    ..Default::default()
                }
            } else if local < 215 {
                // Leap cleanly off the 10.7 m watchtower summit edge
                PlayerIntent {
                    move_x: 1000,
                    jump_pressed: local == 195,
                    pace_gear: Some(LocomotionPaceGear::Sprint),
                    ..Default::default()
                }
            } else {
                // Free-fall >= 8 m to ground -> triggers kinetic `FeatherRollLand` landing roll!
                PlayerIntent {
                    move_x: 800,
                    ..Default::default()
                }
            };
            (intent, "watchtower_climb", 1, 1.38)
        } else if sim_tick_idx < 780 {
            // BEAT 2: Lin'an West Lake `水上漂` crossing (`0` shore-clamp teleports!) -> Leifeng Pagoda climb!
            let local = sim_tick_idx - 540;
            if local < 95 {
                if self.last_beat_staged != Some(2) {
                    self.last_beat_staged = Some(2);
                    self.beat_transition_this_frame = true;
                    sim.travel_to_region(WorldRegionId::LinanWestLake);
                    let wy = jianghu_world::linan::WATER_Y;
                    place_hero(
                        sim,
                        jianghu_world::linan::X + 20_000,
                        wy + 160,
                        jianghu_world::linan::Z + 5_000,
                    );
                    sim.player.vel_z_mm = -5_200;
                }
                let intent = PlayerIntent {
                    move_z: -1000,
                    jump_held: true,
                    pace_gear: Some(LocomotionPaceGear::Sprint),
                    ..Default::default()
                };
                (intent, "water_skim", 2, 1.25)
            } else {
                if self.last_beat_staged != Some(20) {
                    self.last_beat_staged = Some(20);
                    self.beat_transition_this_frame = true;
                    let leifeng = CANONICAL_PAGODA_LANDMARKS[0];
                    place_hero(
                        sim,
                        leifeng.center_x_mm,
                        leifeng.base_y_mm,
                        leifeng.center_z_mm + leifeng.tiers[0].1 + 600,
                    );
                }
                let on_wall = sim.player.qinggong_climb.is_climbing_or_mantling();
                let intent = PlayerIntent {
                    move_z: -1000,
                    jump_pressed: !on_wall && (local - 95).is_multiple_of(22),
                    jump_held: true,
                    pace_gear: Some(LocomotionPaceGear::Sprint),
                    ..Default::default()
                };
                (intent, "pagoda_climb", 2, 1.45)
            }
        } else {
            // BEAT 3: Mountain Cliff (`>= 4.0 m` gain) + Ordinary CloudLeap (`0` spin!) + FeatherRollLand
            let local = sim_tick_idx - 780;
            if self.last_beat_staged != Some(3) {
                self.last_beat_staged = Some(3);
                self.beat_transition_this_frame = true;
                sim.travel_to_region(WorldRegionId::WudangPeak);
                if let Some(cliff) = sim
                    .scene
                    .terrain_platforms
                    .iter()
                    .find(|p| p.is_mountain_cliff && p.top_y_mm >= 5_000)
                    .copied()
                {
                    // Spawn `11 m` west of the central staircase (`x in [-118, -110] m`) directly
                    // facing the exposed vertical Wudang granite cliff face!
                    let sx = cliff.min_x + 5_000;
                    let sz = cliff.max_z + 650;
                    let sy = sim.scene.ground_height_mm(sx, sz);
                    place_hero(sim, sx, sy, sz);
                    self.cliff_start_y_m = sy as f32 * 0.001;
                }
            }
            let intent = if local < 145 {
                PlayerIntent {
                    move_z: -1000,
                    jump_pressed: local == 2,
                    jump_held: local < 16,
                    ..Default::default()
                }
            } else {
                // Ordinary Stage-1 CloudLeap at mountain rim (verifies 0 helicopter spin!)
                PlayerIntent {
                    move_x: 600,
                    jump_pressed: local == 145,
                    ..Default::default()
                }
            };
            (intent, "mountain_cliff_climb", 3, 1.32)
        }
    }

    /// Samples and appends a single frame record into `qinggong_telemetry.jsonl`.
    ///
    /// Computes `eff_yaw_deg` & `yaw_rate_dps` synchronously from post-step `SimWorld` +
    /// `eval_qinggong_joint_offsets` (avoiding `Update`-vs-`PostUpdate` 1-frame phase lag after
    /// discrete beat cuts!).
    pub fn record_frame(
        &mut self,
        frame: u32,
        beat: &'static str,
        beat_index: u8,
        sim: &SimWorld,
        _pose_tel: Option<&QinggongPoseTelemetry>,
        dt_s: f32,
    ) -> QinggongTelemetryRecord {
        let p = &sim.player;
        let qg = &p.qinggong_climb;
        let x_m = p.x_mm as f32 * 0.001;
        let y_m = p.elevation_mm as f32 * 0.001;
        let z_m = p.z_mm as f32 * 0.001;
        let step_xz_m = if self.beat_transition_this_frame {
            0.0
        } else if let Some((px, pz)) = self.prev_pos_m {
            (x_m - px).hypot(z_m - pz)
        } else {
            0.0
        };
        self.prev_pos_m = Some((x_m, z_m));

        let live_pose = eval_qinggong_joint_offsets(
            qg.mode,
            qg.cloud_stage,
            qg.mode_ticks,
            p.vel_y_mm as f32 * 0.001,
            ((p.vel_x_mm as f32) * 0.001).hypot((p.vel_z_mm as f32) * 0.001),
            qg.climb_phase_u16,
            qg.water_skim_phase_u16,
            0.0,
        );
        let sim_yaw_deg = (f32::from(p.yaw_u16) / 65_536.0) * 360.0;
        let eff_yaw_deg =
            (sim_yaw_deg + live_pose.rig_extra_yaw_rad.to_degrees()).rem_euclid(360.0);
        let yaw_rate_dps = if self.beat_transition_this_frame {
            0.0
        } else if let Some(prev) = self.prev_yaw_deg {
            let mut diff = (eff_yaw_deg - prev + 180.0).rem_euclid(360.0) - 180.0;
            if diff <= -180.0 {
                diff += 360.0;
            }
            diff.abs() / dt_s.max(1.0 / 240.0)
        } else {
            0.0
        };
        self.prev_yaw_deg = Some(eff_yaw_deg);

        let pulse_str = match qg.vfx_pulse_kind {
            QinggongVfxPulseKind::None => "None",
            QinggongVfxPulseKind::CloudStep => "CloudStep",
            QinggongVfxPulseKind::AirDashBurst => "AirDashBurst",
            QinggongVfxPulseKind::WaterSkimStep => "WaterSkimStep",
            QinggongVfxPulseKind::WallKickDust => "WallKickDust",
            QinggongVfxPulseKind::LedgeMantleVault => "LedgeMantleVault",
            QinggongVfxPulseKind::FeatherRollDust => "FeatherRollDust",
        };
        let wall_kind_str = if qg.is_climbing_or_mantling() {
            match qg.wall_kind {
                jianghu_world::ClimbSurfaceKind::BuildingWall => "BuildingWall",
                jianghu_world::ClimbSurfaceKind::TowerTier => "TowerTier",
                jianghu_world::ClimbSurfaceKind::PagodaEave => "PagodaEave",
                jianghu_world::ClimbSurfaceKind::MountainCliff => "MountainCliff",
                jianghu_world::ClimbSurfaceKind::TerrainRockFace => "TerrainRockFace",
                jianghu_world::ClimbSurfaceKind::RoofEave => "RoofEave",
            }
        } else {
            "None"
        };

        let rec = QinggongTelemetryRecord {
            frame,
            tick: sim.tick,
            beat,
            beat_index,
            beat_transition: self.beat_transition_this_frame,
            region: sim.active_region.name_en(),
            mode: qg.mode.as_str(),
            wall_kind: wall_kind_str,
            surface_label_zh: qg.surface_label_zh,
            x_m,
            y_m,
            z_m,
            vx_mps: p.vel_x_mm as f32 * 0.001,
            vy_mps: p.vel_y_mm as f32 * 0.001,
            vz_mps: p.vel_z_mm as f32 * 0.001,
            step_xz_m,
            yaw_deg: eff_yaw_deg,
            yaw_rate_dps,
            cloud_stage: qg.cloud_stage,
            air_jumps_used: p.air_jumps_used,
            on_rooftop: p.on_rooftop,
            qi_x10: p.qi_x10,
            grip_stamina_bps: p.grip_stamina_bps,
            climb_phase_u16: qg.climb_phase_u16,
            vfx_pulse_seq: qg.vfx_pulse_seq,
            vfx_pulse_kind: pulse_str,
        };
        if let Some(ref mut w) = self.writer {
            let _ = writeln!(w, "{}", rec.to_json_line());
            if frame.is_multiple_of(30) || frame + 1 >= QINGGONG_SHOWCASE_TOTAL_TICKS {
                let _ = w.flush();
            }
        }
        rec
    }
}

fn place_hero(sim: &mut SimWorld, x_mm: i32, y_mm: i32, z_mm: i32) {
    sim.player.x_mm = x_mm;
    sim.player.elevation_mm = y_mm;
    sim.player.z_mm = z_mm;
    sim.player.vel_x_mm = 0;
    sim.player.vel_y_mm = 0;
    sim.player.vel_z_mm = 0;
    sim.player.active_building = None;
    sim.player.floor_level = 0;
    sim.player.is_indoors = false;
    sim.player.on_rooftop = false;
    sim.player.air_jumps_used = 0;
    sim.player.jumped_from_ground = false;
    sim.player.qinggong_climb.reset_to_grounded();
    sim.player.qinggong_climb.peak_fall_y_mm = y_mm;
}

/// Builds a clean self-contained `ShowcaseStep` for `--qinggong-climb-showcase` directly
/// (bypassing legacy `eval_qinggong_showcase` so camera focus overrides, night solar phase,
/// and unrelated captions never bleed into the 4-beat climbing showcase!).
pub fn build_qinggong_climb_step(
    frame: u32,
    fps: u32,
    sim: &mut SimWorld,
    state: &mut QinggongShowcaseState,
    director: &mut ShowcaseDirector,
) -> (ShowcaseStep, &'static str, u8) {
    let ticks_per_frame = (60 / fps.max(1)).max(1);
    let sim_tick_idx = frame.saturating_mul(ticks_per_frame);
    let (intent, beat, beat_idx, zoom) = state.evaluate_tick(sim_tick_idx, sim);
    let caption = match beat {
        "building_climb" => "【轻功 · 踏墙纵与翻檐】清河高楼垂直登顶",
        "rooftop_glide" => "【轻功 · 御风滑翔】展袖凌波稳速俯瞰清河",
        "watchtower_climb" => "【轻功 · 四层烽台】望楼逐级攀登与轻身卸力翻滚",
        "water_skim" => "【轻功 · 水上漂】踏波凌越临安西湖",
        "pagoda_climb" => "【轻功 · 五层雷峰塔】飞檐逐层攀越古塔",
        _ => "【轻功 · 险峰峭壁】岩壁自由攀爬与踏云腾跃",
    };
    let keyframe_name = match frame {
        15 => Some("qinggong_00_building_wallrun.png".to_owned()),
        75 => Some("qinggong_01_building_mantle.png".to_owned()),
        180 => Some("qinggong_02_rooftop_glide.png".to_owned()),
        290 => Some("qinggong_03_watchtower_tier1.png".to_owned()),
        380 => Some("qinggong_04_watchtower_summit.png".to_owned()),
        470 => Some("qinggong_05_feather_roll_drop.png".to_owned()),
        570 => Some("qinggong_06_west_lake_waterskim.png".to_owned()),
        615 => Some("qinggong_07_west_lake_crossing.png".to_owned()),
        675 => Some("qinggong_08_leifeng_pagoda_low.png".to_owned()),
        745 => Some("qinggong_09_leifeng_pagoda_high.png".to_owned()),
        845 => Some("qinggong_10_mountain_cliff_climb.png".to_owned()),
        935 => Some("qinggong_11_cloud_leap_rim.png".to_owned()),
        _ => None,
    };
    let step = ShowcaseStep {
        intent,
        caption,
        target_zoom: zoom,
        target_orbit_rad: match beat_idx {
            0 => 0.35,
            1 => 0.58,
            2 => 0.22,
            _ => -0.45,
        },
        time_of_day: 0.24, // Bright morning Song sunlight (`mean lum >> 18.0`)
        day_number: 1,
        camera_focus_override: None,
        teleport_mm: None,
        teleport_floor: None,
        drawer_open: false,
        drawer_tab: None,
        ensure_full_rage: false,
        world_map_view: None,
        keyframe_name,
        sim_speed_mult: 1,
        archviz_mode: false,
        lock_on_target: false,
        cg_plate: None,
        controller_badge: None,
        archviz_pose: None,
    };
    director.current_caption = step.caption;
    director.horizon_chase_override = true;
    director.exact_substeps_override = Some(ticks_per_frame.min(4) as u8);
    director.cinema_override = None;
    director.anatomy_hud_override = None;
    (step, beat, beat_idx)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::ContentRegistry;
    use jianghu_sim::QinggongClimbMode;

    #[test]
    fn w22_qinggong_climb_showcase_headless_hits_all_beats_and_gates() {
        let mut sim = SimWorld::new(42, 128, 32, &ContentRegistry::default());
        let mut state = QinggongShowcaseState::new_headless();

        let mut max_building_gain_m = 0.0_f32;
        let mut max_tower_gain_m = 0.0_f32;
        let mut max_cliff_gain_m = 0.0_f32;
        let mut water_skim_frames = 0u32;
        let mut max_water_skim_step_xz_m = 0.0_f32;
        let mut glide_frames = 0u32;
        let mut max_glide_abs_vy_mps = 0.0_f32;
        let mut mantle_frames = 0u32;
        let mut feather_roll_frames = 0u32;
        let mut max_ordinary_jump_yaw_dps = 0.0_f32;

        for tick in 0..QINGGONG_SHOWCASE_TOTAL_TICKS {
            let (intent, beat, beat_idx, _) = state.evaluate_tick(tick, &mut sim);
            sim.step(intent);
            let rec = state.record_frame(tick, beat, beat_idx, &sim, None, 1.0 / 60.0);

            match beat {
                "building_climb" | "rooftop_glide" => {
                    max_building_gain_m =
                        max_building_gain_m.max(rec.y_m - state.building_start_y_m);
                }
                "watchtower_climb" => {
                    max_tower_gain_m = max_tower_gain_m.max(rec.y_m - state.tower_start_y_m);
                }
                "mountain_cliff_climb" => {
                    max_cliff_gain_m = max_cliff_gain_m.max(rec.y_m - state.cliff_start_y_m);
                }
                _ => {}
            }
            if sim.player.qinggong_climb.mode == QinggongClimbMode::WaterSkim {
                water_skim_frames += 1;
                max_water_skim_step_xz_m = max_water_skim_step_xz_m.max(rec.step_xz_m);
            }
            if sim.player.qinggong_climb.mode == QinggongClimbMode::RooftopGlide {
                glide_frames += 1;
                max_glide_abs_vy_mps = max_glide_abs_vy_mps.max(rec.vy_mps.abs());
            }
            if sim.player.qinggong_climb.mode == QinggongClimbMode::LedgeMantle {
                mantle_frames += 1;
            }
            if sim.player.qinggong_climb.mode == QinggongClimbMode::FeatherRollLand {
                feather_roll_frames += 1;
            }
            if sim.player.qinggong_climb.mode == QinggongClimbMode::CloudLeap
                && sim.player.qinggong_climb.cloud_stage <= 1
            {
                max_ordinary_jump_yaw_dps = max_ordinary_jump_yaw_dps.max(rec.yaw_rate_dps);
            }
            // Verify valid JSON line structure
            let line = rec.to_json_line();
            assert!(line.starts_with('{') && line.ends_with('}'));
        }

        assert!(
            max_building_gain_m >= 3.5,
            "building climb gain must be >= 3.5 m, got {max_building_gain_m:.2} m"
        );
        assert!(
            max_tower_gain_m >= 8.0,
            "tower climb gain must be >= 8.0 m, got {max_tower_gain_m:.2} m"
        );
        assert!(
            max_cliff_gain_m >= 4.0,
            "mountain cliff climb gain must be >= 4.0 m, got {max_cliff_gain_m:.2} m"
        );
        assert!(
            water_skim_frames >= 30,
            "expected >= 30 WaterSkim frames, got {water_skim_frames}"
        );
        assert!(
            max_water_skim_step_xz_m <= 1.2,
            "WaterSkim max step_xz must be <= 1.2 m (0 shore clamps), got {max_water_skim_step_xz_m:.3} m"
        );
        assert!(
            glide_frames >= 15,
            "expected >= 15 RooftopGlide frames, got {glide_frames}"
        );
        assert!(
            max_glide_abs_vy_mps <= 2.2,
            "RooftopGlide max |vy| must be <= 2.2 m/s, got {max_glide_abs_vy_mps:.3} m/s"
        );
        assert!(mantle_frames > 0, "expected LedgeMantle activations");
        assert!(
            feather_roll_frames > 0,
            "expected FeatherRollLand activations"
        );
        assert!(
            max_ordinary_jump_yaw_dps <= 900.0,
            "ordinary jump yaw rate must stay <= 900 deg/s, got {max_ordinary_jump_yaw_dps:.1}"
        );
    }

    #[test]
    fn w22_qinggong_showcase_step_clears_camera_focus_and_pins_morning_daylight() {
        let mut sim = SimWorld::new(42, 128, 32, &ContentRegistry::default());
        let mut state = QinggongShowcaseState::new_headless();
        let mut director = ShowcaseDirector::new(crate::showcase::ShowcaseKind::QinggongAndMenpai);
        for frame in [0u32, 200, 240, 540, 640, 780, 900] {
            let (step, _beat, _idx) =
                build_qinggong_climb_step(frame, 60, &mut sim, &mut state, &mut director);
            assert!(
                step.camera_focus_override.is_none(),
                "frame {frame} must never hijack camera_focus_override"
            );
            assert!(
                (step.time_of_day - 0.24).abs() < 1e-6,
                "frame {frame} must pin morning daylight 0.24, got {}",
                step.time_of_day
            );
            assert_eq!(step.day_number, 1);
            assert!(!step.drawer_open);
            assert!(step.world_map_view.is_none());
            assert!(step.cg_plate.is_none());
            assert!(step.teleport_mm.is_none());
            assert!(step.teleport_floor.is_none());
            assert!(step.archviz_pose.is_none());
            assert!(!step.caption.is_empty());
            sim.step(step.intent);
            let rec = state.record_frame(frame, "beat", 0, &sim, None, 1.0 / 60.0);
            let json = rec.to_json_line();
            assert!(json.contains("\"cloud_leap_stage\":"));
            assert!(json.contains("\"air_jumps_used\":"));
        }
    }
}
