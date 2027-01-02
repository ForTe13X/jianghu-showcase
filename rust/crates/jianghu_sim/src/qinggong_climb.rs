//! Wave-22 (`M130`, Track `W22-Q`): Pure-Integer Deterministic Qinggong (`轻功`) & Free-Form
//! Vertical Climbing State Machine (`踏云步 / 梯云纵 / 踏墙纵 / 攀爬 / 翻檐 / 滑翔 / 水上漂 / 卸力翻滚`).
//!
//! Hard invariants (`AGENTS.md` #1–#3, `#1329`, `#1350`):
//! - 100% pure fixed-point integer/millimeter & basis-point math — ZERO floats, ZERO `.sqrt()`,
//!   ZERO `HashMap`/`HashSet`, ZERO heap allocations.
//! - Lives compactly on `PlayerState` (`0` bytes added to 100k `AgentStore`).
//! - Conditional `StateHash` inclusion (`is_non_grounded()`) preserves 100% bit-exact untouched
//!   grounded world hashes while ensuring full deterministic replay parity during Qinggong & climbing.

use jianghu_core::{QinggongStats, StateHasher, atan2_u16, cos_bps, isqrt_u64, sin_bps};
use jianghu_world::{
    ClimbSurfaceKind, ClimbWallHit, SettlementScene, query_climb_wall,
    resolve_qinggong_swept_collision, water_surface_y_at,
};

use crate::combat_style::smoothstep_bps;
use crate::kernels::DT_60HZ_Q16;

/// Maximum vertical gain (`4.2 m`) during a single vertical wall sprint (`踏墙纵`) before
/// automatically latching into `FreeClimb` or mantling the ledge.
pub const WALL_RUN_MAX_GAIN_MM: i32 = 4_200;
/// Upward vertical wall-run speed (`5.8 m/s`).
pub const WALL_RUN_SPEED_MM_S: i32 = 5_800;
/// Vertical free-climb speed along walls, towers, pagodas & cliffs (`2.2 m/s`).
pub const FREE_CLIMB_VERT_SPEED_MM_S: i32 = 2_200;
/// Lateral shimmy speed along a vertical wall tangent (`1.9 m/s`).
pub const FREE_CLIMB_LATERAL_SPEED_MM_S: i32 = 1_900;
/// Vertical distance below `wall_top_y_mm` where climbing automatically vaults into `LedgeMantle`.
pub const LEDGE_MANTLE_REACH_MM: i32 = 1_450;
/// Smooth `LedgeMantle` vault duration in 60 Hz ticks (`16` ticks ≈ `267 ms`).
pub const LEDGE_MANTLE_TICKS: u8 = 16;
/// Mid-air `AirDash` duration (`11` ticks ≈ `183 ms`).
pub const AIR_DASH_TICKS: u8 = 11;
/// Mid-air `AirDash` horizontal surge speed (`8.6 m/s`, strictly `< MAX_EVADE_SPEED_MM_S`).
pub const AIR_DASH_SPEED_MM_S: i32 = 8_600;
/// `RooftopGlide` (`滑翔`) terminal descent cap (`-1.85 m/s`, strictly within `<= 2.2 m/s` gate).
pub const ROOFTOP_GLIDE_MAX_FALL_MM_S: i32 = -1_850;
/// `RooftopGlide` steerable horizontal speed (`5.4 m/s`).
pub const ROOFTOP_GLIDE_SPEED_MM_S: i32 = 5_400;
/// `WaterSkim` (`水上漂`) hover clearance above open water (`40 mm`).
pub const WATER_SKIM_CLEARANCE_MM: i32 = 40;
/// `WaterSkim` crisp horizontal skim speed (`6.2 m/s`).
pub const WATER_SKIM_SPEED_MM_S: i32 = 6_200;
/// Minimum vertical drop height (`3.8 m`) that triggers a kinetic `FeatherRollLand` landing roll.
pub const FEATHER_ROLL_MIN_DROP_MM: i32 = 3_800;
/// Duration of `FeatherRollLand` (`14` ticks ≈ `233 ms`).
pub const FEATHER_ROLL_TICKS: u8 = 14;
/// Qi cost (`qi_x10`) for a mid-air Qinggong `AirDash`.
pub const AIR_DASH_QI_COST_X10: i32 = 150;
/// Qi cost (`qi_x10`) for an upward `FreeClimb` leap-climb (`窜纵`).
pub const CLIMB_LEAP_QI_COST_X10: i32 = 35;

/// Authoritative 9-state Qinggong (`轻功`) & Free-Form Vertical Climbing mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum QinggongClimbMode {
    #[default]
    Grounded = 0,
    /// Multi-stage Qinggong leap (`踏云步` / `梯云纵`, stages `1..=4`).
    CloudLeap = 1,
    /// Mid-air `Shift` directional qi dash (`183 ms` + brief gravity pause).
    AirDash = 2,
    /// Hold `Space` while falling: `-1.85 m/s` steerable crane glide (`滑翔`).
    RooftopGlide = 3,
    /// Running/leaping over water surfaces while `qi_x10 > 0` (`水上漂`).
    WaterSkim = 4,
    /// Sprinting/jumping into a vertical wall/tower/pagoda/cliff (`踏墙纵`, up to `4.2 m`).
    WallRun = 5,
    /// 4-way WASD free-form climbing & shimmy on buildings, towers, pagodas & cliffs (`攀爬`).
    FreeClimb = 6,
    /// Smooth 16-tick auto-vault onto roof eaves, tower balconies, pagoda tiers, or cliff rims (`翻檐`).
    LedgeMantle = 7,
    /// Kinetic 14-tick forward landing roll absorbing drops `>= 3.8 m` (`轻身卸力翻滚`).
    FeatherRollLand = 8,
}

impl QinggongClimbMode {
    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Grounded => "Grounded",
            Self::CloudLeap => "CloudLeap",
            Self::AirDash => "AirDash",
            Self::RooftopGlide => "RooftopGlide",
            Self::WaterSkim => "WaterSkim",
            Self::WallRun => "WallRun",
            Self::FreeClimb => "FreeClimb",
            Self::LedgeMantle => "LedgeMantle",
            Self::FeatherRollLand => "FeatherRollLand",
        }
    }

    #[inline]
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Grounded => "",
            Self::CloudLeap => "踏云轻功",
            Self::AirDash => "凌空疾掠",
            Self::RooftopGlide => "御风滑翔",
            Self::WaterSkim => "水上漂",
            Self::WallRun => "踏墙纵",
            Self::FreeClimb => "飞檐攀爬",
            Self::LedgeMantle => "翻檐上顶",
            Self::FeatherRollLand => "卸力翻滚",
        }
    }

    #[inline]
    pub const fn is_aerial(self) -> bool {
        matches!(self, Self::CloudLeap | Self::AirDash | Self::RooftopGlide)
    }

    #[inline]
    pub const fn is_climbing_or_mantling(self) -> bool {
        matches!(self, Self::WallRun | Self::FreeClimb | Self::LedgeMantle)
    }
}

/// Zero-alloc read-only VFX trigger event published by `QinggongClimbState` for `qinggong_vfx.rs`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum QinggongVfxPulseKind {
    #[default]
    None = 0,
    CloudStep = 1,
    AirDashBurst = 2,
    WaterSkimStep = 3,
    WallKickDust = 4,
    LedgeMantleVault = 5,
    FeatherRollDust = 6,
}

/// Compact pure-integer Qinggong + Climbing state carried directly on `PlayerState`
/// (`0` bytes added to 100k `AgentStore`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QinggongClimbState {
    pub mode: QinggongClimbMode,
    /// Active multi-stage cloud-leap counter (`0..=4`).
    pub cloud_stage: u8,
    /// Fixed 60 Hz ticks spent in the current `mode`.
    pub mode_ticks: u16,
    /// Current surface classification during `WallRun`, `FreeClimb`, or `LedgeMantle`.
    pub wall_kind: ClimbSurfaceKind,
    /// Outward horizontal wall normal (`±10_000` bps) pointing from wall toward climber.
    pub wall_nx_bps: i32,
    pub wall_nz_bps: i32,
    pub wall_base_y_mm: i32,
    pub wall_top_y_mm: i32,
    pub wall_run_start_y_mm: i32,
    /// W25-1/W25-2: Song roof eave / cornice / cliff-lip overhang clearance (`mm`) for 2-stage `LedgeMantle`.
    pub wall_eave_overhang_mm: i32,
    /// W25-2: Authoritative baseline cling `(x, z)` before outward eave-avoidance flare (`0` bytes on `AgentStore`).
    pub wall_cling_origin_mm: [i32; 2],
    /// W25-2: Elevation (`mm`) of the overhanging roof eave soffit underside so climbers swing outward
    /// clear of the overhang BEFORE head/shoulders reach the soffit!
    pub wall_eave_soffit_y_mm: i32,
    /// Exact start & target coordinates `(x, y, z)` in mm for 16-tick `LedgeMantle` vault.
    pub mantle_start_mm: [i32; 3],
    pub mantle_target_mm: [i32; 3],
    pub mantle_duration_ticks: u8,
    /// Limb cycle phase locked strictly to real wall travel `|Δy| + |Δs|` (`0` limb sliding).
    pub climb_phase_u16: u16,
    /// Alternating toe-tap phase locked strictly to real planar water-skim travel.
    pub water_skim_phase_u16: u16,
    /// Whether mid-air `AirDash` was already spent since last ground/roof/water/wall contact.
    pub air_dash_used: bool,
    /// Highest elevation recorded during the current airborne descent for `FeatherRollLand` detection.
    pub peak_fall_y_mm: i32,
    /// Drop height (`mm`) absorbed by the most recent `FeatherRollLand`.
    pub last_drop_mm: i32,
    /// Cooldown ticks preventing immediate re-latch after `climb_drop_pressed` or wall-kick.
    pub wall_detach_cd_ticks: u8,
    /// Monotonic VFX pulse read cursor for `qinggong_vfx.rs` (zero mutable `SimWorld` drain!).
    pub vfx_pulse_kind: QinggongVfxPulseKind,
    pub vfx_pulse_seq: u32,
    pub vfx_pulse_pos_mm: [i32; 3],
    pub vfx_pulse_normal_bps: [i32; 2],
    pub surface_label_zh: &'static str,
}

impl QinggongClimbState {
    pub const fn new() -> Self {
        Self {
            mode: QinggongClimbMode::Grounded,
            cloud_stage: 0,
            mode_ticks: 0,
            wall_kind: ClimbSurfaceKind::BuildingWall,
            wall_nx_bps: 0,
            wall_nz_bps: 10_000,
            wall_base_y_mm: 0,
            wall_top_y_mm: 0,
            wall_run_start_y_mm: 0,
            wall_eave_overhang_mm: 0,
            wall_cling_origin_mm: [0, 0],
            wall_eave_soffit_y_mm: 0,
            mantle_start_mm: [0, 0, 0],
            mantle_target_mm: [0, 0, 0],
            mantle_duration_ticks: LEDGE_MANTLE_TICKS,
            climb_phase_u16: 0,
            water_skim_phase_u16: 0,
            air_dash_used: false,
            peak_fall_y_mm: 0,
            last_drop_mm: 0,
            wall_detach_cd_ticks: 0,
            vfx_pulse_kind: QinggongVfxPulseKind::None,
            vfx_pulse_seq: 0,
            vfx_pulse_pos_mm: [0, 0, 0],
            vfx_pulse_normal_bps: [0, 10_000],
            surface_label_zh: "",
        }
    }

    #[inline]
    pub const fn is_non_grounded(&self) -> bool {
        !matches!(self.mode, QinggongClimbMode::Grounded)
    }

    #[inline]
    pub const fn is_climbing_or_mantling(&self) -> bool {
        self.mode.is_climbing_or_mantling()
    }

    #[inline]
    pub const fn bypasses_lake_or_water_clamp(&self) -> bool {
        matches!(
            self.mode,
            QinggongClimbMode::WaterSkim
                | QinggongClimbMode::CloudLeap
                | QinggongClimbMode::AirDash
                | QinggongClimbMode::RooftopGlide
                | QinggongClimbMode::WallRun
                | QinggongClimbMode::FreeClimb
                | QinggongClimbMode::LedgeMantle
        )
    }

    #[inline]
    pub fn emit_pulse(
        &mut self,
        kind: QinggongVfxPulseKind,
        x_mm: i32,
        y_mm: i32,
        z_mm: i32,
        nx_bps: i32,
        nz_bps: i32,
    ) {
        self.vfx_pulse_kind = kind;
        self.vfx_pulse_seq = self.vfx_pulse_seq.wrapping_add(1);
        self.vfx_pulse_pos_mm = [x_mm, y_mm, z_mm];
        self.vfx_pulse_normal_bps = [nx_bps, nz_bps];
    }

    /// Cleanly resets transient flight/climbing flags back to `Grounded` (preserving `vfx_pulse_seq`).
    #[inline]
    pub fn reset_to_grounded(&mut self) {
        self.mode = QinggongClimbMode::Grounded;
        self.cloud_stage = 0;
        self.mode_ticks = 0;
        self.air_dash_used = false;
        self.surface_label_zh = "";
    }

    /// Begins a smooth 16-tick `LedgeMantle` vault from the climber's current coordinates onto the ledge.
    pub fn begin_ledge_mantle(
        &mut self,
        start_mm: [i32; 3],
        target_mm: [i32; 3],
        kind: ClimbSurfaceKind,
        label_zh: &'static str,
    ) {
        self.mode = QinggongClimbMode::LedgeMantle;
        self.mode_ticks = 0;
        self.wall_kind = kind;
        self.surface_label_zh = label_zh;
        self.mantle_start_mm = start_mm;
        self.mantle_target_mm = target_mm;
        self.mantle_duration_ticks = LEDGE_MANTLE_TICKS;
        self.emit_pulse(
            QinggongVfxPulseKind::LedgeMantleVault,
            target_mm[0],
            target_mm[1],
            target_mm[2],
            self.wall_nx_bps,
            self.wall_nz_bps,
        );
    }

    /// Attaches onto a climbable vertical surface in `WallRun` (`踏墙纵`) or `FreeClimb` (`攀爬`).
    pub fn attach_wall(&mut self, hit: ClimbWallHit, cur_y_mm: i32, start_as_wall_run: bool) {
        self.mode = if start_as_wall_run {
            QinggongClimbMode::WallRun
        } else {
            QinggongClimbMode::FreeClimb
        };
        self.mode_ticks = 0;
        self.wall_kind = hit.kind;
        self.wall_nx_bps = hit.normal_x_bps;
        self.wall_nz_bps = hit.normal_z_bps;
        self.wall_base_y_mm = hit.base_y_mm;
        self.wall_top_y_mm = hit.top_y_mm;
        self.wall_run_start_y_mm = cur_y_mm;
        self.wall_eave_overhang_mm = hit.eave_overhang_mm;
        self.wall_cling_origin_mm = [hit.wall_x_mm, hit.wall_z_mm];
        self.wall_eave_soffit_y_mm = hit.eave_soffit_y_mm;
        self.mantle_target_mm = [hit.ledge_stand_x_mm, hit.top_y_mm, hit.ledge_stand_z_mm];
        self.surface_label_zh = hit.label_zh;
        self.air_dash_used = false;
        self.peak_fall_y_mm = cur_y_mm;
        self.emit_pulse(
            QinggongVfxPulseKind::WallKickDust,
            hit.wall_x_mm,
            cur_y_mm + 900,
            hit.wall_z_mm,
            hit.normal_x_bps,
            hit.normal_z_bps,
        );
    }

    /// Triggers a `FeatherRollLand` kinetic landing roll if the vertical drop was `>= 3.8 m`.
    #[inline]
    pub fn maybe_trigger_feather_roll(
        &mut self,
        x_mm: i32,
        land_y_mm: i32,
        z_mm: i32,
        impact_vel_y_mm: i32,
    ) -> bool {
        let drop_mm = self.peak_fall_y_mm - land_y_mm;
        self.peak_fall_y_mm = land_y_mm;
        self.air_dash_used = false;
        if drop_mm >= FEATHER_ROLL_MIN_DROP_MM && impact_vel_y_mm <= -1_400 {
            self.mode = QinggongClimbMode::FeatherRollLand;
            self.mode_ticks = 0;
            self.last_drop_mm = drop_mm;
            self.surface_label_zh = "轻身卸力";
            self.emit_pulse(
                QinggongVfxPulseKind::FeatherRollDust,
                x_mm,
                land_y_mm + 120,
                z_mm,
                0,
                10_000,
            );
            true
        } else {
            self.reset_to_grounded();
            false
        }
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.mode as u8)
            .u8(self.cloud_stage)
            .u32(u32::from(self.mode_ticks))
            .u8(self.wall_kind as u8)
            .i32(self.wall_nx_bps)
            .i32(self.wall_nz_bps)
            .i32(self.wall_top_y_mm)
            .u32(u32::from(self.climb_phase_u16))
            .u32(u32::from(self.water_skim_phase_u16))
            .u8(u8::from(self.air_dash_used))
            .i32(self.peak_fall_y_mm)
            .i32(self.last_drop_mm);
    }
}

/// Mutable view of the hero fields driven by `step_qinggong_climb_override` during exclusive
/// climbing, mantling, water-skimming, air-dash, or feather-roll ticks.
pub struct QinggongActorMut<'a> {
    pub x_mm: &'a mut i32,
    pub z_mm: &'a mut i32,
    pub elevation_mm: &'a mut i32,
    pub vel_x_mm: &'a mut i32,
    pub vel_z_mm: &'a mut i32,
    pub vel_y_mm: &'a mut i32,
    pub yaw_u16: &'a mut u16,
    pub desired_yaw_u16: &'a mut u16,
    pub qi_x10: &'a mut i32,
    pub air_jumps_used: &'a mut u8,
    pub jumped_from_ground: &'a mut bool,
    pub on_rooftop: &'a mut bool,
    pub active_building: &'a mut Option<jianghu_world::BuildingId>,
    pub floor_level: &'a mut u8,
    pub is_indoors: &'a mut bool,
    pub room_name_zh: &'a mut &'static str,
    pub grip_stamina_bps: &'a mut u16,
    pub state: &'a mut QinggongClimbState,
}

/// Inputs sampled for 1 tick of the Qinggong & Vertical Climbing state machine.
#[derive(Clone, Copy, Debug)]
pub struct QinggongStepInput {
    pub move_x: i16,
    pub move_z: i16,
    pub jump_pressed: bool,
    pub jump_held: bool,
    pub dash_pressed: bool,
    pub climb_drop_pressed: bool,
    pub sprint_requested: bool,
    pub qg: QinggongStats,
}

/// Result returned to `SimWorld::step` telling whether `qinggong_climb` exclusively owned position
/// integration this tick (e.g. `WallRun`, `FreeClimb`, `LedgeMantle`, `WaterSkim`, `FeatherRollLand`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QinggongStepOutcome {
    pub took_exclusive_motion: bool,
    pub consumed_jump: bool,
    pub consumed_dash: bool,
    /// W25-1: Set when swept Qinggong collision prevented a roof/eave/tier penetration this tick.
    pub roof_clipped: bool,
    pub log_zh: Option<&'static str>,
}

/// W25-2: Pure-integer outward eave-avoidance flare during `WallRun` & `FreeClimb` so the climber
/// arcs smoothly OUT past overhanging Song roof eaves (`+1.275..+1.425 m`) BEFORE head/shoulders
/// reach `wall_eave_soffit_y_mm` — zero `0.33s` building-eave soffit hits and zero Watchtower roof burial!
#[inline]
fn eave_flare_xz_mm(state: &QinggongClimbState, cur_y_mm: i32) -> Option<(i32, i32)> {
    if !matches!(
        state.wall_kind,
        ClimbSurfaceKind::BuildingWall | ClimbSurfaceKind::RoofEave | ClimbSurfaceKind::TowerTier
    ) || state.wall_eave_overhang_mm <= 0
    {
        return None;
    }
    let head_y = cur_y_mm + 1_820;
    let flare_start = state.wall_eave_soffit_y_mm - 1_450;
    let flare_end = state.wall_eave_soffit_y_mm - 140;
    let off = if head_y <= flare_start {
        0
    } else if head_y >= flare_end {
        state.wall_eave_overhang_mm
    } else {
        let u_bps = ((i64::from(head_y - flare_start) * 10_000)
            / i64::from((flare_end - flare_start).max(1)))
        .clamp(0, 10_000);
        let su = smoothstep_bps(u_bps);
        ((i64::from(state.wall_eave_overhang_mm) * su) / 10_000) as i32
    };
    Some((
        state.wall_cling_origin_mm[0]
            + (i64::from(state.wall_nx_bps) * i64::from(off) / 10_000) as i32,
        state.wall_cling_origin_mm[1]
            + (i64::from(state.wall_nz_bps) * i64::from(off) / 10_000) as i32,
    ))
}

/// Evaluates exclusive Qinggong / Climbing kinematics (`LedgeMantle`, `WallRun`, `FreeClimb`,
/// `WaterSkim`, `AirDash`, `RooftopGlide`, `FeatherRollLand`) cleanly in pure integer math.
///
/// When `QinggongClimbMode::Grounded` and no wall/water/air-dash/glide trigger fires, returns
/// `took_exclusive_motion = false` with ZERO mutation to grounded locomotion!
pub fn step_qinggong_climb_pre_motion(
    actor: &mut QinggongActorMut<'_>,
    scene: &SettlementScene,
    inp: QinggongStepInput,
    cur_floor_y_mm: i32,
    is_currently_airborne: bool,
    dash_ticks_active: bool,
) -> QinggongStepOutcome {
    let mut out = QinggongStepOutcome::default();
    actor.state.wall_detach_cd_ticks = actor.state.wall_detach_cd_ticks.saturating_sub(1);

    // Track peak altitude for `FeatherRollLand` whenever airborne.
    if is_currently_airborne || *actor.elevation_mm > cur_floor_y_mm + 240 {
        actor.state.peak_fall_y_mm = actor.state.peak_fall_y_mm.max(*actor.elevation_mm);
    } else if actor.state.mode == QinggongClimbMode::Grounded {
        actor.state.peak_fall_y_mm = *actor.elevation_mm;
        *actor.grip_stamina_bps = (*actor.grip_stamina_bps).saturating_add(140).min(10_000);
    }

    let move_mag_sq = i64::from(inp.move_x) * i64::from(inp.move_x)
        + i64::from(inp.move_z) * i64::from(inp.move_z);
    let move_active = move_mag_sq >= 180 * 180;
    let move_yaw = if move_active {
        atan2_u16(i32::from(inp.move_z), i32::from(inp.move_x))
    } else {
        *actor.yaw_u16
    };

    // --- 1. Active `LedgeMantle` (`翻檐上顶`, 2-stage OUT-AROUND-EAVE -> UP -> OVER-ROOF arc) ---
    // W25-2: Stage 1 swings strictly OUTWARD past `wall_cling_origin + (eave_overhang + 120) * normal`
    // (never pulling backward if the climber already flared outward!) while rising `+280 mm` ABOVE the
    // sloped roof crest (`peak_y`). Stage 2 sweeps cleanly horizontally OVER the eave onto `mantle_target_mm`!
    if actor.state.mode == QinggongClimbMode::LedgeMantle {
        actor.state.mode_ticks = actor.state.mode_ticks.saturating_add(1);
        let dur = u32::from(actor.state.mantle_duration_ticks.max(1));
        let u_bps = ((u32::from(actor.state.mode_ticks) * 10_000) / dur).min(10_000) as i64;
        let s = actor.state.mantle_start_mm;
        let t = actor.state.mantle_target_mm;
        let eave_out = if actor.state.wall_eave_overhang_mm > 0 {
            actor.state.wall_eave_overhang_mm
        } else {
            actor.state.wall_kind.eave_overhang_mm()
        };
        let nx = i64::from(actor.state.wall_nx_bps);
        let nz = i64::from(actor.state.wall_nz_bps);
        let origin = if actor.state.wall_cling_origin_mm == [0, 0] {
            [s[0], s[2]]
        } else {
            actor.state.wall_cling_origin_mm
        };
        let base_clear_x = origin[0] + ((nx * i64::from(eave_out + 120)) / 10_000) as i32;
        let base_clear_z = origin[1] + ((nz * i64::from(eave_out + 120)) / 10_000) as i32;
        // Guarantee Stage 1 never pulls inward relative to `s` along the outward normal!
        let s_proj =
            (i64::from(s[0] - base_clear_x) * nx + i64::from(s[2] - base_clear_z) * nz) / 10_000;
        let extra_out = s_proj.max(0);
        let clear_x = base_clear_x + ((nx * extra_out) / 10_000) as i32;
        let clear_z = base_clear_z + ((nz * extra_out) / 10_000) as i32;
        let peak_y = t[1].max(s[1]) + 280;

        if u_bps <= 5_600 {
            // Stage 1: Push OUT around overhanging eave/lip while climbing UP above the roof edge!
            let u1 = (u_bps * 10_000) / 5_600;
            let su1 = smoothstep_bps(u1);
            *actor.x_mm = s[0] + ((i64::from(clear_x - s[0]) * su1) / 10_000) as i32;
            *actor.z_mm = s[2] + ((i64::from(clear_z - s[2]) * su1) / 10_000) as i32;
            *actor.elevation_mm = s[1] + ((i64::from(peak_y - s[1]) * su1) / 10_000) as i32;
        } else {
            // Stage 2: Sweep cleanly OVER the cleared eave/cliff lip onto the walkable roof/rim!
            let u2 = ((u_bps - 5_600) * 10_000) / 4_400;
            let su2 = smoothstep_bps(u2);
            *actor.x_mm = clear_x + ((i64::from(t[0] - clear_x) * su2) / 10_000) as i32;
            *actor.z_mm = clear_z + ((i64::from(t[2] - clear_z) * su2) / 10_000) as i32;
            *actor.elevation_mm = peak_y + ((i64::from(t[1] - peak_y) * su2) / 10_000) as i32;
        }
        *actor.vel_x_mm = 0;
        *actor.vel_z_mm = 0;
        *actor.vel_y_mm = 0;
        *actor.active_building = None;
        *actor.floor_level = 0;
        *actor.is_indoors = false;
        *actor.room_name_zh = "翻檐上顶";
        if u32::from(actor.state.mode_ticks) >= dur {
            *actor.x_mm = t[0];
            let settled_y =
                jianghu_world::extended_rooftop_surface_at(scene, t[0], t[2], t[1] + 750)
                    .map_or(t[1], |h| h.y_mm.max(t[1]));
            *actor.elevation_mm = settled_y;
            *actor.z_mm = t[2];
            *actor.air_jumps_used = 0;
            *actor.jumped_from_ground = false;
            *actor.on_rooftop = !matches!(
                actor.state.wall_kind,
                ClimbSurfaceKind::MountainCliff | ClimbSurfaceKind::TerrainRockFace
            );
            actor.state.peak_fall_y_mm = settled_y;
            actor.state.reset_to_grounded();
            out.log_zh = Some("【轻功 · 翻檐】稳落高处！");
        }
        out.took_exclusive_motion = true;
        out.consumed_jump = true;
        out.consumed_dash = true;
        return out;
    }

    // --- 2. Active `WallRun` (`踏墙纵`, vertical wall sprint up to 4.2 m) ---
    if actor.state.mode == QinggongClimbMode::WallRun {
        actor.state.mode_ticks = actor.state.mode_ticks.saturating_add(1);
        let into_yaw = atan2_u16(-actor.state.wall_nz_bps, -actor.state.wall_nx_bps);
        *actor.yaw_u16 = into_yaw;
        *actor.desired_yaw_u16 = into_yaw;

        if inp.climb_drop_pressed {
            detach_from_wall(actor, false, inp.qg);
            out.took_exclusive_motion = true;
            return out;
        }
        // Wall-Kick (`踏墙反蹬`) when pressing Space after initial latch!
        if inp.jump_pressed && actor.state.mode_ticks >= 4 {
            detach_from_wall(actor, true, inp.qg);
            out.consumed_jump = true;
            out.took_exclusive_motion = true;
            out.log_zh = Some("【轻功 · 踏墙反蹬】凌空再起！");
            return out;
        }

        // Advance vertically and lock climb phase strictly to real vertical Δy (`0` sliding!)
        let dy_mm = (WALL_RUN_SPEED_MM_S * DT_60HZ_Q16) >> 16;
        let next_y = (*actor.elevation_mm + dy_mm).min(actor.state.wall_top_y_mm);
        let actual_dy = (next_y - *actor.elevation_mm).abs();
        *actor.elevation_mm = next_y;
        if let Some((fx, fz)) = eave_flare_xz_mm(actor.state, next_y) {
            *actor.x_mm = fx;
            *actor.z_mm = fz;
        }
        *actor.vel_x_mm = 0;
        *actor.vel_z_mm = 0;
        *actor.vel_y_mm = WALL_RUN_SPEED_MM_S;
        actor.state.climb_phase_u16 = actor
            .state
            .climb_phase_u16
            .wrapping_add((actual_dy * 18).min(4_800) as u16);
        actor.state.peak_fall_y_mm = actor.state.peak_fall_y_mm.max(*actor.elevation_mm);
        *actor.qi_x10 = (*actor.qi_x10 - 2).max(0);
        *actor.active_building = None;
        *actor.floor_level = 0;
        *actor.is_indoors = false;
        *actor.on_rooftop = false;
        *actor.room_name_zh = "踏墙纵";

        // Auto-mantle upon reaching ledge rim!
        let mantle_reach = match actor.state.wall_kind {
            ClimbSurfaceKind::TowerTier | ClimbSurfaceKind::PagodaEave => 1_800,
            ClimbSurfaceKind::BuildingWall | ClimbSurfaceKind::RoofEave => 1_750,
            _ => LEDGE_MANTLE_REACH_MM,
        };
        if *actor.elevation_mm >= actor.state.wall_top_y_mm - mantle_reach {
            let t = actor.state.mantle_target_mm;
            let kind = actor.state.wall_kind;
            let lbl = actor.state.surface_label_zh;
            actor.state.begin_ledge_mantle(
                [*actor.x_mm, *actor.elevation_mm, *actor.z_mm],
                [t[0], actor.state.wall_top_y_mm, t[2]],
                kind,
                lbl,
            );
            out.took_exclusive_motion = true;
            out.consumed_jump = true;
            return out;
        }

        // After 4.2 m vertical sprint (or low qi), latch seamlessly into `FreeClimb`!
        let gained = *actor.elevation_mm - actor.state.wall_run_start_y_mm;
        if gained >= WALL_RUN_MAX_GAIN_MM || actor.state.mode_ticks >= 44 || *actor.qi_x10 == 0 {
            actor.state.mode = QinggongClimbMode::FreeClimb;
            actor.state.mode_ticks = 0;
            *actor.vel_y_mm = 0;
        }
        out.took_exclusive_motion = true;
        out.consumed_dash = true;
        return out;
    }

    // --- 3. Active `FreeClimb` (`攀爬`, 4-way WASD wall/tower/pagoda/cliff climb + shimmy) ---
    if actor.state.mode == QinggongClimbMode::FreeClimb {
        actor.state.mode_ticks = actor.state.mode_ticks.saturating_add(1);
        let nx = actor.state.wall_nx_bps;
        let nz = actor.state.wall_nz_bps;
        let into_yaw = atan2_u16(-nz, -nx);
        *actor.yaw_u16 = into_yaw;
        *actor.desired_yaw_u16 = into_yaw;

        if inp.climb_drop_pressed {
            detach_from_wall(actor, false, inp.qg);
            out.took_exclusive_motion = true;
            return out;
        }

        // Decompose stick input `(move_x, move_z)` into into-wall (climb UP/DOWN) & wall tangent (LEFT/RIGHT)
        let dot_into = (i64::from(inp.move_x) * i64::from(-nx)
            + i64::from(inp.move_z) * i64::from(-nz))
            / 10_000;
        // Tangent vector (`-nz, nx`) runs horizontally along the wall face
        let dot_tangent = (i64::from(inp.move_x) * i64::from(-nz)
            + i64::from(inp.move_z) * i64::from(nx))
            / 10_000;
        // Also allow pure `W` (`move_z < -250`) to climb upward intuitively when perpendicular
        let climb_up_axis = if dot_into.abs() >= 220 {
            dot_into as i32
        } else if inp.move_z < -250 {
            i32::from(-inp.move_z)
        } else {
            0
        };

        // `Space` (`jump_pressed`) while climbing: Wall-Kick if pushing away, else upward Climb-Leap (`窜纵`)!
        if inp.jump_pressed {
            if dot_into < -450 {
                detach_from_wall(actor, true, inp.qg);
                out.consumed_jump = true;
                out.took_exclusive_motion = true;
                out.log_zh = Some("【轻功 · 蹬壁跃出】");
                return out;
            }
            if *actor.qi_x10 >= CLIMB_LEAP_QI_COST_X10 || *actor.grip_stamina_bps >= 300 {
                *actor.qi_x10 = (*actor.qi_x10 - CLIMB_LEAP_QI_COST_X10).max(0);
                *actor.grip_stamina_bps = actor.grip_stamina_bps.saturating_sub(240);
                let leap_y = (*actor.elevation_mm + 900).min(actor.state.wall_top_y_mm);
                let actual = (leap_y - *actor.elevation_mm).abs();
                *actor.elevation_mm = leap_y;
                actor.state.climb_phase_u16 = actor
                    .state
                    .climb_phase_u16
                    .wrapping_add((actual * 14).min(6_400) as u16);
                actor.state.emit_pulse(
                    QinggongVfxPulseKind::WallKickDust,
                    *actor.x_mm,
                    *actor.elevation_mm + 600,
                    *actor.z_mm,
                    nx,
                    nz,
                );
                out.consumed_jump = true;
            }
        }

        // Smooth 4-way vertical + lateral climb velocity
        let mut dy_mm = 0i32;
        if climb_up_axis.abs() >= 220 {
            let vy = (i64::from(FREE_CLIMB_VERT_SPEED_MM_S)
                * i64::from(climb_up_axis.clamp(-1_000, 1_000))
                / 1_000) as i32;
            dy_mm = (vy * DT_60HZ_Q16) >> 16;
        }
        let mut ds_mm = 0i32;
        if dot_tangent.abs() >= 240 {
            let vs = (i64::from(FREE_CLIMB_LATERAL_SPEED_MM_S) * dot_tangent.clamp(-1_000, 1_000)
                / 1_000) as i32;
            let step = (vs * DT_60HZ_Q16) >> 16;
            let cand_x = *actor.x_mm + (i64::from(-nz) * i64::from(step) / 10_000) as i32;
            let cand_z = *actor.z_mm + (i64::from(nx) * i64::from(step) / 10_000) as i32;
            if let Some(rehit) =
                query_climb_wall(scene, cand_x, cand_z, *actor.elevation_mm, into_yaw, 1_100)
            {
                ds_mm = step.abs();
                *actor.x_mm = rehit.wall_x_mm;
                *actor.z_mm = rehit.wall_z_mm;
                actor.state.wall_nx_bps = rehit.normal_x_bps;
                actor.state.wall_nz_bps = rehit.normal_z_bps;
                actor.state.wall_base_y_mm = rehit.base_y_mm;
                actor.state.wall_top_y_mm = rehit.top_y_mm;
                actor.state.wall_eave_overhang_mm = rehit.eave_overhang_mm;
                actor.state.wall_cling_origin_mm = [rehit.wall_x_mm, rehit.wall_z_mm];
                actor.state.wall_eave_soffit_y_mm = rehit.eave_soffit_y_mm;
                actor.state.mantle_target_mm = [
                    rehit.ledge_stand_x_mm,
                    rehit.top_y_mm,
                    rehit.ledge_stand_z_mm,
                ];
                actor.state.wall_kind = rehit.kind;
            }
        }

        // W25-1: For sloped `TerrainRockFace`, advance uphill proportional to ACTUAL local terrain
        // slope and enforce rock-surface outward clearance so knees/shins/sword never clip granite!
        let pre_climb_pos = [*actor.x_mm, *actor.elevation_mm, *actor.z_mm];
        if actor.state.wall_kind == ClimbSurfaceKind::TerrainRockFace && dy_mm != 0 {
            let g_here = scene.ground_height_mm(*actor.x_mm, *actor.z_mm);
            let g_up = scene.ground_height_mm(*actor.x_mm - nx / 10, *actor.z_mm - nz / 10);
            let slope_bps = (g_up - g_here).max(6_500);
            let run_mm = ((i64::from(dy_mm) * 1_000) / i64::from(slope_bps))
                .clamp(-i64::from(dy_mm.abs()), i64::from(dy_mm.abs()))
                as i32;
            *actor.x_mm += (i64::from(-nx) * i64::from(run_mm) / 10_000) as i32;
            *actor.z_mm += (i64::from(-nz) * i64::from(run_mm) / 10_000) as i32;
        }

        let prev_y = *actor.elevation_mm;
        *actor.elevation_mm = (*actor.elevation_mm + dy_mm)
            .clamp(actor.state.wall_base_y_mm, actor.state.wall_top_y_mm);
        if let Some((fx, fz)) = eave_flare_xz_mm(actor.state, *actor.elevation_mm) {
            *actor.x_mm = fx;
            *actor.z_mm = fz;
        }
        if actor.state.wall_kind == ClimbSurfaceKind::TerrainRockFace {
            let g_now = scene.ground_height_mm(*actor.x_mm, *actor.z_mm);
            if *actor.elevation_mm < g_now + 140 {
                *actor.x_mm += (i64::from(nx) * 240 / 10_000) as i32;
                *actor.z_mm += (i64::from(nz) * 240 / 10_000) as i32;
                *actor.elevation_mm = (*actor.elevation_mm).max(g_now + 140);
            }
        } else if matches!(
            actor.state.wall_kind,
            ClimbSurfaceKind::TowerTier | ClimbSurfaceKind::PagodaEave
        ) {
            // Keep climbing strictly outside protruding watchtower/pagoda tier roof frustums!
            let swept = resolve_qinggong_swept_collision(
                scene,
                pre_climb_pos,
                [*actor.x_mm, *actor.elevation_mm, *actor.z_mm],
                360,
                1_760,
            );
            if swept.deflected_horizontally {
                *actor.x_mm = swept.x_mm;
                *actor.z_mm = swept.z_mm;
                out.roof_clipped = true;
            }
        }
        let actual_dy = (*actor.elevation_mm - prev_y).abs();
        let total_travel = actual_dy + ds_mm;

        // Lock climb limb phase STRICTLY to actual displacement (`0` sliding when idle!)
        if total_travel > 0 {
            actor.state.climb_phase_u16 = actor
                .state
                .climb_phase_u16
                .wrapping_add((total_travel * 18).min(5_400) as u16);
            let cost = actor.state.wall_kind.default_grip_cost_bps();
            *actor.grip_stamina_bps = actor.grip_stamina_bps.saturating_sub(cost / 2);
            if actor.state.mode_ticks.is_multiple_of(6) {
                *actor.qi_x10 = (*actor.qi_x10 - 1).max(0);
            }
        }

        *actor.vel_x_mm = 0;
        *actor.vel_z_mm = 0;
        *actor.vel_y_mm = if dy_mm > 0 {
            FREE_CLIMB_VERT_SPEED_MM_S
        } else if dy_mm < 0 {
            -FREE_CLIMB_VERT_SPEED_MM_S
        } else {
            0
        };
        actor.state.peak_fall_y_mm = actor.state.peak_fall_y_mm.max(*actor.elevation_mm);
        *actor.active_building = None;
        *actor.floor_level = 0;
        *actor.is_indoors = false;
        *actor.on_rooftop = false;
        *actor.room_name_zh = "飞檐攀爬";

        // Auto-mantle when reaching ledge top while pushing up or leaping!
        let mantle_reach = match actor.state.wall_kind {
            ClimbSurfaceKind::TowerTier | ClimbSurfaceKind::PagodaEave => 1_800,
            ClimbSurfaceKind::BuildingWall | ClimbSurfaceKind::RoofEave => 1_750,
            _ => LEDGE_MANTLE_REACH_MM,
        };
        if *actor.elevation_mm >= actor.state.wall_top_y_mm - mantle_reach
            && (climb_up_axis > 120 || inp.jump_pressed)
        {
            let t = actor.state.mantle_target_mm;
            let kind = actor.state.wall_kind;
            let lbl = actor.state.surface_label_zh;
            actor.state.begin_ledge_mantle(
                [*actor.x_mm, *actor.elevation_mm, *actor.z_mm],
                [t[0], actor.state.wall_top_y_mm, t[2]],
                kind,
                lbl,
            );
            out.took_exclusive_motion = true;
            out.consumed_jump = true;
            return out;
        }

        // Climb down onto base ground cleanly
        if dy_mm < 0 && *actor.elevation_mm <= actor.state.wall_base_y_mm + 160 {
            *actor.elevation_mm = actor.state.wall_base_y_mm.max(cur_floor_y_mm);
            *actor.vel_y_mm = 0;
            actor.state.wall_detach_cd_ticks = 12;
            actor.state.reset_to_grounded();
            out.took_exclusive_motion = true;
            return out;
        }

        // Lose grip only when BOTH grip stamina AND qi are totally exhausted
        if *actor.grip_stamina_bps == 0 && *actor.qi_x10 == 0 {
            detach_from_wall(actor, false, inp.qg);
            out.log_zh = Some("【攀爬】气力耗尽，滑落壁面！");
        }

        out.took_exclusive_motion = true;
        out.consumed_dash = true;
        return out;
    }

    // --- 4. Active `FeatherRollLand` (`轻身卸力翻滚`, 14 ticks absorbing >= 3.8 m drop) ---
    if actor.state.mode == QinggongClimbMode::FeatherRollLand {
        actor.state.mode_ticks = actor.state.mode_ticks.saturating_add(1);
        let rem = u32::from(FEATHER_ROLL_TICKS.saturating_sub(actor.state.mode_ticks as u8));
        let roll_speed = ((4_200 * rem) / u32::from(FEATHER_ROLL_TICKS)) as i32;
        let vx = (i64::from(cos_bps(*actor.yaw_u16)) * i64::from(roll_speed) / 10_000) as i32;
        let vz = (i64::from(sin_bps(*actor.yaw_u16)) * i64::from(roll_speed) / 10_000) as i32;
        let mut nx = *actor.x_mm + ((vx * DT_60HZ_Q16) >> 16);
        let mut nz = *actor.z_mm + ((vz * DT_60HZ_Q16) >> 16);
        // W25-1: Enforce solid ground & swept roof/tier collision during `FeatherRollLand`!
        let swept = resolve_qinggong_swept_collision(
            scene,
            [*actor.x_mm, *actor.elevation_mm, *actor.z_mm],
            [nx, *actor.elevation_mm, nz],
            360,
            1_760,
        );
        nx = swept.x_mm;
        nz = swept.z_mm;
        if swept.roof_clipped {
            out.roof_clipped = true;
        }
        if !*actor.on_rooftop {
            let _ = scene.resolve_circle_collision(&mut nx, &mut nz, 360, false);
        }
        let (ty, _) = scene.terrain_height_at(nx, nz, *actor.elevation_mm + 400);
        *actor.x_mm = nx;
        *actor.z_mm = nz;
        *actor.vel_x_mm = vx;
        *actor.vel_z_mm = vz;
        *actor.vel_y_mm = 0;
        if *actor.on_rooftop {
            if let Some(rh) =
                jianghu_world::extended_rooftop_surface_at(scene, nx, nz, *actor.elevation_mm + 450)
            {
                *actor.elevation_mm = rh.y_mm;
            } else if swept.landed_on_roof {
                *actor.elevation_mm = swept.y_mm;
            } else {
                *actor.on_rooftop = false;
            }
        } else if (ty - *actor.elevation_mm).abs() <= 450 {
            *actor.elevation_mm = ty;
        } else if swept.landed_on_roof {
            *actor.elevation_mm = swept.y_mm;
            *actor.on_rooftop = true;
        }
        *actor.room_name_zh = "轻身卸力";
        if actor.state.mode_ticks >= u16::from(FEATHER_ROLL_TICKS) {
            actor.state.reset_to_grounded();
        }
        out.took_exclusive_motion = true;
        out.consumed_dash = true;
        return out;
    }

    // --- 5. Active `WaterSkim` (`水上漂`) or Triggering Water-Skim onto open water ---
    // Deliberately excludes plain grounded WASD walking/jogging so existing shoreline guards remain
    // 100% intact unless the hero leaps, holds Space, dashes, or sprints onto the water surface.
    let fast_or_qinggong = is_currently_airborne
        || dash_ticks_active
        || inp.dash_pressed
        || inp.sprint_requested
        || inp.jump_held
        || actor.state.mode == QinggongClimbMode::WaterSkim;

    if fast_or_qinggong && *actor.qi_x10 >= 20 {
        // Probe both current position and 1-tick projected step for open water!
        let step_x = if move_active {
            *actor.x_mm
                + ((((cos_bps(move_yaw) * WATER_SKIM_SPEED_MM_S) / 10_000) * DT_60HZ_Q16) >> 16)
        } else {
            *actor.x_mm + ((*actor.vel_x_mm * DT_60HZ_Q16) >> 16)
        };
        let step_z = if move_active {
            *actor.z_mm
                + ((((sin_bps(move_yaw) * WATER_SKIM_SPEED_MM_S) / 10_000) * DT_60HZ_Q16) >> 16)
        } else {
            *actor.z_mm + ((*actor.vel_z_mm * DT_60HZ_Q16) >> 16)
        };
        let water_opt = water_surface_y_at(scene, step_x, step_z)
            .or_else(|| water_surface_y_at(scene, *actor.x_mm, *actor.z_mm));

        if let Some(water_y) = water_opt
            && (*actor.elevation_mm <= water_y + 420 && *actor.vel_y_mm <= 600)
        {
            if inp.jump_pressed {
                // Crisp Qinggong leap straight off the water surface!
                *actor.vel_y_mm = inp.qg.jump_impulse_mm_s;
                *actor.air_jumps_used = 0;
                *actor.jumped_from_ground = true;
                actor.state.mode = QinggongClimbMode::CloudLeap;
                actor.state.cloud_stage = 1;
                actor.state.mode_ticks = 0;
                actor.state.emit_pulse(
                    QinggongVfxPulseKind::WaterSkimStep,
                    *actor.x_mm,
                    water_y + 40,
                    *actor.z_mm,
                    0,
                    10_000,
                );
                out.consumed_jump = true;
                return out;
            }
            let was_skimming = actor.state.mode == QinggongClimbMode::WaterSkim;
            actor.state.mode = QinggongClimbMode::WaterSkim;
            actor.state.mode_ticks = if was_skimming {
                actor.state.mode_ticks.saturating_add(1)
            } else {
                1
            };
            let target_yaw = if move_active {
                move_yaw
            } else {
                *actor.yaw_u16
            };
            let skim_spd = if move_active {
                WATER_SKIM_SPEED_MM_S
            } else {
                WATER_SKIM_SPEED_MM_S * 65 / 100
            };
            let vx = (i64::from(cos_bps(target_yaw)) * i64::from(skim_spd) / 10_000) as i32;
            let vz = (i64::from(sin_bps(target_yaw)) * i64::from(skim_spd) / 10_000) as i32;
            let prev_x = *actor.x_mm;
            let prev_z = *actor.z_mm;
            *actor.x_mm = prev_x + ((vx * DT_60HZ_Q16) >> 16);
            *actor.z_mm = prev_z + ((vz * DT_60HZ_Q16) >> 16);
            *actor.elevation_mm = water_y + WATER_SKIM_CLEARANCE_MM;
            *actor.vel_x_mm = vx;
            *actor.vel_z_mm = vz;
            *actor.vel_y_mm = 0;
            *actor.yaw_u16 = target_yaw;
            *actor.desired_yaw_u16 = target_yaw;
            *actor.air_jumps_used = 0;
            *actor.jumped_from_ground = false;
            *actor.on_rooftop = false;
            *actor.active_building = None;
            *actor.floor_level = 0;
            *actor.is_indoors = false;
            *actor.room_name_zh = "水上漂";
            actor.state.air_dash_used = false;
            actor.state.peak_fall_y_mm = *actor.elevation_mm;
            actor.state.surface_label_zh = "水上漂";

            let step_dist = isqrt_u64(
                (i64::from(*actor.x_mm - prev_x).pow(2) + i64::from(*actor.z_mm - prev_z).pow(2))
                    as u64,
            ) as i32;
            actor.state.water_skim_phase_u16 = actor
                .state
                .water_skim_phase_u16
                .wrapping_add((step_dist * 28).min(5_200) as u16);
            *actor.qi_x10 = (*actor.qi_x10 - 2).max(0);
            if actor.state.mode_ticks == 1 || actor.state.mode_ticks.is_multiple_of(8) {
                actor.state.emit_pulse(
                    QinggongVfxPulseKind::WaterSkimStep,
                    *actor.x_mm,
                    water_y + 30,
                    *actor.z_mm,
                    0,
                    10_000,
                );
            }
            if !was_skimming {
                out.log_zh = Some("【轻功 · 水上漂】踏波凌水而行！");
            }
            // Graceful upward hop if qi ran dry over water (zero teleport!)
            if *actor.qi_x10 == 0 {
                *actor.vel_y_mm = 4_800;
                actor.state.mode = QinggongClimbMode::CloudLeap;
                actor.state.cloud_stage = 1;
                actor.state.mode_ticks = 0;
            }
            out.took_exclusive_motion = true;
            return out;
        } else if actor.state.mode == QinggongClimbMode::WaterSkim {
            // Smoothly stepped back onto dry land or jumped above water!
            actor.state.reset_to_grounded();
        }
    } else if actor.state.mode == QinggongClimbMode::WaterSkim {
        actor.state.reset_to_grounded();
    }

    // --- 6. Latch onto a Climbable Vertical Wall / Tower / Pagoda / Mountain Cliff (`WallRun`) ---
    // Engaged when jumping/airborne, holding Space, dashing, or sprinting into a climb surface
    // (never triggers on plain grounded WASD walking into a shopfront or doorway, and yields to
    // mid-air `飞身破窗` window breaches when lunging directly into an upper-storey breakable window).
    let near_breakable_window = is_currently_airborne
        && inp.qg.can_breach_window
        && scene.breakable_windows.iter().any(|w| {
            let half_w = w.width_mm / 2 + 850;
            let perp = 2_100;
            let (dx, dz) = ((*actor.x_mm - w.x_mm).abs(), (*actor.z_mm - w.z_mm).abs());
            let in_xy = if w.along_x {
                dx <= half_w && dz <= perp
            } else {
                dz <= half_w && dx <= perp
            };
            in_xy
                && *actor.elevation_mm >= w.base_y_mm - 1_350
                && *actor.elevation_mm <= w.base_y_mm + w.height_mm + 1_150
        });
    let wants_wall_latch = actor.state.wall_detach_cd_ticks == 0
        && !near_breakable_window
        && move_active
        && (is_currently_airborne
            || inp.jump_pressed
            || inp.jump_held
            || inp.sprint_requested
            || dash_ticks_active
            || inp.dash_pressed);
    if wants_wall_latch {
        let probe_mm = if is_currently_airborne { 1_050 } else { 900 };
        if let Some(hit) = query_climb_wall(
            scene,
            *actor.x_mm,
            *actor.z_mm,
            *actor.elevation_mm,
            move_yaw,
            probe_mm,
        ) {
            let start_wall_run = *actor.qi_x10 >= 15;
            actor
                .state
                .attach_wall(hit, *actor.elevation_mm, start_wall_run);
            if let Some((fx, fz)) = eave_flare_xz_mm(actor.state, *actor.elevation_mm) {
                *actor.x_mm = fx;
                *actor.z_mm = fz;
            } else {
                *actor.x_mm = hit.wall_x_mm;
                *actor.z_mm = hit.wall_z_mm;
            }
            let into_yaw = atan2_u16(-hit.normal_z_bps, -hit.normal_x_bps);
            *actor.yaw_u16 = into_yaw;
            *actor.desired_yaw_u16 = into_yaw;
            *actor.vel_x_mm = 0;
            *actor.vel_z_mm = 0;
            *actor.vel_y_mm = if start_wall_run {
                WALL_RUN_SPEED_MM_S
            } else {
                0
            };
            *actor.air_jumps_used = 0;
            *actor.jumped_from_ground = false;
            *actor.on_rooftop = false;
            *actor.active_building = None;
            *actor.floor_level = 0;
            *actor.is_indoors = false;
            *actor.room_name_zh = if start_wall_run {
                "踏墙纵"
            } else {
                "飞檐攀爬"
            };
            out.took_exclusive_motion = true;
            out.consumed_jump = inp.jump_pressed;
            out.consumed_dash = true;
            out.log_zh = Some(if start_wall_run {
                "【轻功 · 踏墙纵】飞身登壁！"
            } else {
                "【攀爬】稳扣岩檐！"
            });
            return out;
        }
    }

    // --- 7. Mid-Air `AirDash` (`Shift` while airborne: 183 ms qi burst + gravity pause) ---
    if actor.state.mode == QinggongClimbMode::AirDash {
        actor.state.mode_ticks = actor.state.mode_ticks.saturating_add(1);
        *actor.vel_y_mm = 0; // Brief mid-air gravity pause during horizontal qi-dash!
        if actor.state.mode_ticks >= u16::from(AIR_DASH_TICKS) {
            actor.state.mode = QinggongClimbMode::CloudLeap;
            actor.state.mode_ticks = 0;
        }
        out.consumed_dash = true;
        return out;
    }
    if is_currently_airborne
        && inp.dash_pressed
        && !actor.state.air_dash_used
        && *actor.qi_x10 >= AIR_DASH_QI_COST_X10
    {
        *actor.qi_x10 -= AIR_DASH_QI_COST_X10;
        actor.state.air_dash_used = true;
        actor.state.mode = QinggongClimbMode::AirDash;
        actor.state.mode_ticks = 0;
        *actor.yaw_u16 = move_yaw;
        *actor.desired_yaw_u16 = move_yaw;
        *actor.vel_x_mm =
            (i64::from(cos_bps(move_yaw)) * i64::from(AIR_DASH_SPEED_MM_S) / 10_000) as i32;
        *actor.vel_z_mm =
            (i64::from(sin_bps(move_yaw)) * i64::from(AIR_DASH_SPEED_MM_S) / 10_000) as i32;
        *actor.vel_y_mm = 0;
        actor.state.emit_pulse(
            QinggongVfxPulseKind::AirDashBurst,
            *actor.x_mm,
            *actor.elevation_mm + 950,
            *actor.z_mm,
            cos_bps(move_yaw),
            sin_bps(move_yaw),
        );
        out.consumed_dash = true;
        out.log_zh = Some("【轻功 · 凌空疾掠】破风御气！");
        return out;
    }

    // --- 8. `RooftopGlide` (`御风滑翔`, hold `Space` while falling: `-1.85 m/s` steerable glide) ---
    if is_currently_airborne
        && *actor.elevation_mm > cur_floor_y_mm + 350
        && *actor.vel_y_mm < -350
        && inp.jump_held
        && *actor.qi_x10 > 0
    {
        let was_gliding = actor.state.mode == QinggongClimbMode::RooftopGlide;
        actor.state.mode = QinggongClimbMode::RooftopGlide;
        actor.state.mode_ticks = if was_gliding {
            actor.state.mode_ticks.saturating_add(1)
        } else {
            1
        };
        if *actor.vel_y_mm < ROOFTOP_GLIDE_MAX_FALL_MM_S {
            *actor.vel_y_mm = ROOFTOP_GLIDE_MAX_FALL_MM_S;
        }
        let glide_yaw = if move_active {
            move_yaw
        } else {
            *actor.yaw_u16
        };
        let glide_spd = if move_active {
            ROOFTOP_GLIDE_SPEED_MM_S
        } else {
            ROOFTOP_GLIDE_SPEED_MM_S * 78 / 100
        };
        *actor.vel_x_mm = (i64::from(cos_bps(glide_yaw)) * i64::from(glide_spd) / 10_000) as i32;
        *actor.vel_z_mm = (i64::from(sin_bps(glide_yaw)) * i64::from(glide_spd) / 10_000) as i32;
        *actor.yaw_u16 = glide_yaw;
        *actor.desired_yaw_u16 = glide_yaw;
        if actor.state.mode_ticks.is_multiple_of(4) {
            *actor.qi_x10 = (*actor.qi_x10 - 1).max(0);
        }
        if !was_gliding {
            out.log_zh = Some("【轻功 · 御风滑翔】展袖凌波！");
        }
    } else if actor.state.mode == QinggongClimbMode::RooftopGlide {
        actor.state.mode = if is_currently_airborne {
            QinggongClimbMode::CloudLeap
        } else {
            QinggongClimbMode::Grounded
        };
        actor.state.mode_ticks = 0;
    }

    out
}

/// Detaches cleanly from `WallRun` or `FreeClimb`, optionally firing an upward+outward Wall-Kick
/// with `+1` air-jump refund.
fn detach_from_wall(actor: &mut QinggongActorMut<'_>, wall_kick: bool, qg: QinggongStats) {
    let nx = actor.state.wall_nx_bps;
    let nz = actor.state.wall_nz_bps;
    actor.state.wall_detach_cd_ticks = 14;
    // Step slightly outward along wall normal so the climber clears the wall cleanly
    *actor.x_mm += (nx * 260) / 10_000;
    *actor.z_mm += (nz * 260) / 10_000;
    if wall_kick {
        let kick_yaw = atan2_u16(nz, nx);
        *actor.yaw_u16 = kick_yaw;
        *actor.desired_yaw_u16 = kick_yaw;
        *actor.vel_x_mm = (i64::from(nx) * 5_200 / 10_000) as i32;
        *actor.vel_z_mm = (i64::from(nz) * 5_200 / 10_000) as i32;
        *actor.vel_y_mm = qg.air_jump_impulse_mm_s;
        *actor.air_jumps_used = actor.air_jumps_used.saturating_sub(1);
        *actor.jumped_from_ground = true;
        actor.state.mode = QinggongClimbMode::CloudLeap;
        actor.state.cloud_stage = 1;
        actor.state.mode_ticks = 0;
        actor.state.emit_pulse(
            QinggongVfxPulseKind::WallKickDust,
            *actor.x_mm,
            *actor.elevation_mm + 850,
            *actor.z_mm,
            nx,
            nz,
        );
    } else {
        *actor.vel_x_mm = (i64::from(nx) * 1_600 / 10_000) as i32;
        *actor.vel_z_mm = (i64::from(nz) * 1_600 / 10_000) as i32;
        *actor.vel_y_mm = -400;
        actor.state.mode = QinggongClimbMode::CloudLeap;
        actor.state.mode_ticks = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LocomotionPaceGear, PlayerIntent, SimWorld};
    use jianghu_core::ContentRegistry;
    use jianghu_world::{CANONICAL_PAGODA_LANDMARKS, WorldRegionId};

    fn make_world(seed: u64) -> SimWorld {
        SimWorld::new(seed, 128, 32, &ContentRegistry::default())
    }

    #[test]
    fn w22_qinggong_climb_building_wallrun_freeclimb_and_mantle_onto_roof() {
        let mut sim = make_world(42);
        // Pick a multi-storey core building in Qinghe and place the hero right outside its south wall.
        let b = sim
            .scene
            .buildings
            .iter()
            .find(|b| b.wall_height_mm >= 3_600 && (b.max_x - b.min_x) >= 6_000)
            .expect("core multi-storey building")
            .clone();
        let start_x = (b.min_x + b.max_x) / 2;
        let start_z = b.max_z + 650;
        let start_y = sim.scene.ground_height_mm(start_x, start_z);
        sim.player.x_mm = start_x;
        sim.player.z_mm = start_z;
        sim.player.elevation_mm = start_y;
        sim.player.vel_x_mm = 0;
        sim.player.vel_z_mm = 0;
        sim.player.vel_y_mm = 0;
        sim.player.active_building = None;
        sim.player.is_indoors = false;
        sim.player.qi_x10 = sim.player.max_qi_x10;

        let mut saw_wall_run = false;
        let mut saw_mantle = false;
        let mut max_y = start_y;
        for tick in 0..180 {
            let intent = PlayerIntent {
                move_z: -1000, // Push North directly into south wall (`-Z`)
                jump_pressed: tick == 0,
                jump_held: tick < 20,
                pace_gear: Some(LocomotionPaceGear::Sprint),
                ..Default::default()
            };
            sim.step(intent);
            max_y = max_y.max(sim.player.elevation_mm);
            if sim.player.qinggong_climb.mode == QinggongClimbMode::WallRun {
                saw_wall_run = true;
            }
            if sim.player.qinggong_climb.mode == QinggongClimbMode::LedgeMantle {
                saw_mantle = true;
            }
            if saw_mantle && sim.player.qinggong_climb.mode == QinggongClimbMode::Grounded {
                break;
            }
        }
        assert!(saw_wall_run, "should enter WallRun on building wall");
        assert!(saw_mantle, "should auto-mantle onto roof eave");
        assert!(
            max_y - start_y >= 3_500,
            "building climb elevation gain must be >= 3.5 m, got {} mm",
            max_y - start_y
        );
        assert!(
            sim.player.on_rooftop,
            "hero should finish perched cleanly on building rooftop"
        );
    }

    #[test]
    fn w22_qinggong_climb_4_tier_watchtower_and_leifeng_pagoda_over_8m() {
        let mut sim = make_world(42);
        let wt = sim.scene.watchtowers[0].clone();
        let base_y = sim.scene.ground_height_mm(wt.x_mm, wt.z_mm).max(0);
        sim.player.x_mm = wt.x_mm;
        sim.player.z_mm = wt.z_mm + wt.half_span_mm + 650;
        sim.player.elevation_mm = base_y;
        sim.player.active_building = None;
        sim.player.is_indoors = false;
        sim.player.qi_x10 = sim.player.max_qi_x10;

        let mut max_tower_y = base_y;
        for tick in 0..420 {
            sim.player.qi_x10 = sim.player.max_qi_x10;
            sim.player.grip_stamina_bps = 10_000;
            let on_wall = sim.player.qinggong_climb.is_climbing_or_mantling();
            let intent = PlayerIntent {
                move_z: -1000,
                jump_pressed: !on_wall && tick % 25 == 0,
                jump_held: true,
                pace_gear: Some(LocomotionPaceGear::Sprint),
                ..Default::default()
            };
            sim.step(intent);
            max_tower_y = max_tower_y.max(sim.player.elevation_mm);
            if max_tower_y - base_y >= 10_400 {
                break;
            }
        }
        assert!(
            max_tower_y - base_y >= 8_000,
            "watchtower climb must exceed 8.0 m gain, got {} mm",
            max_tower_y - base_y
        );

        // Also climb Lin'an Leifeng Pagoda (`18 m` 5-storey landmark)
        let leifeng = CANONICAL_PAGODA_LANDMARKS[0];
        let pag_base = leifeng.base_y_mm;
        sim.player.x_mm = leifeng.center_x_mm;
        sim.player.z_mm = leifeng.center_z_mm + leifeng.tiers[0].1 + 600;
        sim.player.elevation_mm = pag_base;
        sim.player.vel_x_mm = 0;
        sim.player.vel_z_mm = 0;
        sim.player.vel_y_mm = 0;
        sim.player.qinggong_climb.reset_to_grounded();

        let mut max_pag_y = pag_base;
        for tick in 0..520 {
            sim.player.qi_x10 = sim.player.max_qi_x10;
            sim.player.grip_stamina_bps = 10_000;
            let on_wall = sim.player.qinggong_climb.is_climbing_or_mantling();
            let intent = PlayerIntent {
                move_z: -1000,
                jump_pressed: !on_wall && tick % 24 == 0,
                jump_held: true,
                pace_gear: Some(LocomotionPaceGear::Sprint),
                ..Default::default()
            };
            sim.step(intent);
            max_pag_y = max_pag_y.max(sim.player.elevation_mm);
            if max_pag_y - pag_base >= 12_000 {
                break;
            }
        }
        assert!(
            max_pag_y - pag_base >= 8_000,
            "Leifeng Pagoda climb must exceed 8.0 m gain, got {} mm",
            max_pag_y - pag_base
        );
    }

    #[test]
    fn w22_qinggong_climb_mountain_cliff_free_climb_and_zero_idle_slide() {
        let mut sim = make_world(42);
        let cliff = *sim
            .scene
            .terrain_platforms
            .iter()
            .find(|p| p.is_mountain_cliff && p.top_y_mm >= 5_000)
            .expect("high mountain cliff platform");
        let start_x = (cliff.min_x + cliff.max_x) / 2;
        let start_z = cliff.max_z + 650;
        let start_y = sim.scene.ground_height_mm(start_x, start_z);
        sim.player.x_mm = start_x;
        sim.player.z_mm = start_z;
        sim.player.elevation_mm = start_y;
        sim.player.active_building = None;
        sim.player.is_indoors = false;
        sim.player.qi_x10 = sim.player.max_qi_x10;

        // Latch onto the cliff wall and transition into FreeClimb
        let mut saw_free_climb = false;
        for tick in 0..80 {
            let intent = PlayerIntent {
                move_z: -1000,
                jump_pressed: tick == 0,
                jump_held: true,
                ..Default::default()
            };
            sim.step(intent);
            if sim.player.qinggong_climb.mode == QinggongClimbMode::FreeClimb {
                saw_free_climb = true;
                break;
            }
        }
        assert!(
            saw_free_climb,
            "should transition into FreeClimb on tall cliff"
        );

        // Hold neutral stick on cliff face -> climb_phase_u16 must advance by EXACTLY 0 (0 limb slide!)
        let phase_before_idle = sim.player.qinggong_climb.climb_phase_u16;
        let y_before_idle = sim.player.elevation_mm;
        for _ in 0..10 {
            sim.step(PlayerIntent::default());
        }
        assert_eq!(
            sim.player.qinggong_climb.climb_phase_u16, phase_before_idle,
            "idle hanging on cliff must have 0 limb phase drift"
        );
        assert_eq!(sim.player.elevation_mm, y_before_idle);

        // Resume pushing upward until mantling the mountain rim!
        let mut max_y = sim.player.elevation_mm;
        for _ in 0..220 {
            sim.player.qi_x10 = sim.player.max_qi_x10;
            sim.player.grip_stamina_bps = 10_000;
            sim.step(PlayerIntent {
                move_z: -1000,
                ..Default::default()
            });
            max_y = max_y.max(sim.player.elevation_mm);
            if sim.player.qinggong_climb.mode == QinggongClimbMode::Grounded {
                break;
            }
        }
        assert!(
            max_y - start_y >= 4_000,
            "mountain cliff climb must exceed 4.0 m gain, got {} mm",
            max_y - start_y
        );
    }

    #[test]
    fn w22_qinggong_waterskim_west_lake_and_glide_and_feather_roll() {
        let mut sim = make_world(42);
        sim.travel_to_region(WorldRegionId::LinanWestLake);
        let water_y = jianghu_world::linan::WATER_Y;
        // Start over Lin'an West Lake open water (33m unobstructed basin north of Su Causeway)
        sim.player.x_mm = jianghu_world::linan::X + 20_000;
        sim.player.z_mm = jianghu_world::linan::Z + 5_000;
        sim.player.elevation_mm = water_y + 180;
        sim.player.vel_x_mm = 0;
        sim.player.vel_z_mm = -4_800;
        sim.player.vel_y_mm = 0;
        sim.player.qi_x10 = sim.player.max_qi_x10;

        let mut skim_ticks = 0u32;
        let mut max_step_xz_mm = 0i32;
        for _ in 0..75 {
            let px = sim.player.x_mm;
            let pz = sim.player.z_mm;
            sim.step(PlayerIntent {
                move_z: -1000,
                jump_held: true,
                ..Default::default()
            });
            let step_xz = isqrt_u64(
                (i64::from(sim.player.x_mm - px).pow(2) + i64::from(sim.player.z_mm - pz).pow(2))
                    as u64,
            ) as i32;
            max_step_xz_mm = max_step_xz_mm.max(step_xz);
            if sim.player.qinggong_climb.mode == QinggongClimbMode::WaterSkim {
                skim_ticks += 1;
            }
        }
        assert!(
            skim_ticks >= 40,
            "expected sustained West Lake WaterSkim, got {skim_ticks} ticks"
        );
        assert!(
            max_step_xz_mm <= 1_200,
            "WaterSkim must have 0 shore-clamp teleports (<= 1.2 m/tick), got {max_step_xz_mm} mm"
        );

        // Now test RooftopGlide descent rate cap (`<= 1.85 m/s` <= `2.2 m/s`) + FeatherRollLand on 8m drop!
        sim.travel_to_region(WorldRegionId::QingheTown);
        sim.player.x_mm = -4_300;
        sim.player.z_mm = 6_450;
        let ground_y = sim.scene.ground_height_mm(sim.player.x_mm, sim.player.z_mm);
        sim.player.elevation_mm = ground_y + 9_000;
        sim.player.vel_y_mm = -1_000;
        sim.player.active_building = None;
        sim.player.is_indoors = false;
        sim.player.qi_x10 = sim.player.max_qi_x10;
        sim.player.qinggong_climb.mode = QinggongClimbMode::CloudLeap;
        sim.player.qinggong_climb.peak_fall_y_mm = ground_y + 9_000;

        let mut glide_ticks = 0u32;
        let mut worst_glide_vy = 0i32;
        for _ in 0..45 {
            sim.step(PlayerIntent {
                move_x: 1000,
                jump_held: true,
                ..Default::default()
            });
            if sim.player.qinggong_climb.mode == QinggongClimbMode::RooftopGlide {
                glide_ticks += 1;
                worst_glide_vy = worst_glide_vy.min(sim.player.vel_y_mm);
            }
        }
        assert!(
            glide_ticks >= 25,
            "expected sustained RooftopGlide, got {glide_ticks}"
        );
        assert!(
            worst_glide_vy >= ROOFTOP_GLIDE_MAX_FALL_MM_S - 100,
            "RooftopGlide descent must stay capped near -1850 mm/s, got {worst_glide_vy}"
        );

        // Release Space so hero drops the remaining >= 5 m -> lands in FeatherRollLand!
        let mut saw_feather_roll = false;
        for _ in 0..140 {
            sim.step(PlayerIntent::default());
            if sim.player.qinggong_climb.mode == QinggongClimbMode::FeatherRollLand {
                saw_feather_roll = true;
                break;
            }
        }
        assert!(
            saw_feather_roll,
            "dropping >= 3.8 m must trigger FeatherRollLand"
        );
    }

    #[test]
    fn w22_qinggong_grounded_determinism_and_no_sqrt_in_module() {
        let mut a = make_world(42);
        let mut b = make_world(42);
        for _ in 0..30 {
            a.step(PlayerIntent {
                move_x: 800,
                ..Default::default()
            });
            b.step(PlayerIntent {
                move_x: 800,
                ..Default::default()
            });
        }
        assert_eq!(a.player.qinggong_climb.mode, QinggongClimbMode::Grounded);
        assert_eq!(
            a.state_hash(),
            b.state_hash(),
            "grounded StateHash must be 100% deterministic"
        );
        // Zero float `.sqrt()` invariant inside this module (ignoring doc/line comments)
        let src = include_str!("qinggong_climb.rs");
        let code_body = src.split("#[cfg(test)]").next().unwrap_or(src);
        let has_live_sqrt = code_body
            .lines()
            .map(|l| l.split("//").next().unwrap_or(""))
            .any(|code| code.contains(".sqrt("));
        assert!(
            !has_live_sqrt,
            "forbidden float .sqrt() in qinggong_climb.rs"
        );
    }

    #[test]
    fn w22_qinggong_west_lake_arch_bridge_keeps_grounded_parapet_clamp_while_waterskim_bypasses() {
        use jianghu_world::linan;
        let mut sim = make_world(42);
        sim.travel_to_region(WorldRegionId::LinanWestLake);
        let crest_x = linan::X;
        let crest_z = (linan::ARCH_NORTH + linan::ARCH_SOUTH) / 2;
        let (crest_y, _) = sim.scene.terrain_height_at(crest_x, crest_z, 3_500);
        assert!(
            crest_y > 3_000,
            "Su Causeway arch bridge crest must exceed 3.0 m, got {crest_y} mm"
        );
        sim.player.x_mm = crest_x;
        sim.player.z_mm = crest_z;
        sim.player.elevation_mm = crest_y;
        sim.player.vel_x_mm = 0;
        sim.player.vel_z_mm = 0;
        sim.player.vel_y_mm = 0;
        sim.player.on_rooftop = false;
        sim.player.qinggong_climb.reset_to_grounded();

        // Grounded sideways walking straight into the east parapet MUST remain clamped on the bridge!
        for _ in 0..45 {
            sim.step(PlayerIntent {
                move_x: 1000,
                ..Default::default()
            });
        }
        assert_eq!(sim.player.qinggong_climb.mode, QinggongClimbMode::Grounded);
        assert!(
            sim.player.x_mm <= linan::X + linan::DECK_HALF,
            "grounded walker on Su Causeway arch bridge must stay clamped inside parapet, got x_mm={} (limit={})",
            sim.player.x_mm,
            linan::X + linan::DECK_HALF
        );

        // Meanwhile WaterSkim over open West Lake still bypasses lake clamping with 0 teleports!
        sim.player.x_mm = linan::X + 20_000;
        sim.player.z_mm = linan::Z + 5_000;
        sim.player.elevation_mm = linan::WATER_Y + 160;
        sim.player.vel_x_mm = 0;
        sim.player.vel_z_mm = -4_800;
        sim.player.vel_y_mm = 0;
        sim.player.qi_x10 = sim.player.max_qi_x10;
        let mut skim_ticks = 0u32;
        for _ in 0..40 {
            let px = sim.player.x_mm;
            let pz = sim.player.z_mm;
            sim.step(PlayerIntent {
                move_z: -1000,
                jump_held: true,
                ..Default::default()
            });
            let step_xz = isqrt_u64(
                (i64::from(sim.player.x_mm - px).pow(2) + i64::from(sim.player.z_mm - pz).pow(2))
                    as u64,
            ) as i32;
            assert!(
                step_xz <= 1_200,
                "WaterSkim must never suffer shore-clamp teleport, got {step_xz} mm"
            );
            if sim.player.qinggong_climb.mode == QinggongClimbMode::WaterSkim {
                skim_ticks += 1;
            }
        }
        assert!(
            skim_ticks >= 25,
            "expected sustained WaterSkim, got {skim_ticks}"
        );
    }

    #[test]
    fn w25_twostage_ledge_mantle_arcs_out_around_eave_and_swept_watchtower_descent_lands_cleanly() {
        let mut sim = SimWorld::new(25_303, 512, 64, &ContentRegistry::default());

        // 1. 2-stage `LedgeMantle` arcs OUTWARD around Song roof eave while rising above `top_y_mm`
        //    during Stage 1 before sweeping horizontally OVER onto `mantle_target_mm` in Stage 2!
        let start = [-4_400, 6_100, 1_040];
        let target = [-4_400, 6_790, -220];
        sim.player.x_mm = start[0];
        sim.player.elevation_mm = start[1];
        sim.player.z_mm = start[2];
        sim.player.active_building = None;
        sim.player.floor_level = 0;
        sim.player.qinggong_climb.wall_nx_bps = 0;
        sim.player.qinggong_climb.wall_nz_bps = 10_000; // South-facing (+Z) outward normal
        sim.player.qinggong_climb.wall_eave_overhang_mm =
            ClimbSurfaceKind::BuildingWall.eave_overhang_mm();
        sim.player.qinggong_climb.begin_ledge_mantle(
            start,
            target,
            ClimbSurfaceKind::BuildingWall,
            "清河酒楼",
        );

        let mut max_outward_z = start[2];
        let mut peak_y = start[1];
        for _ in 0..(LEDGE_MANTLE_TICKS + 2) {
            sim.step(PlayerIntent::default());
            max_outward_z = max_outward_z.max(sim.player.z_mm);
            peak_y = peak_y.max(sim.player.elevation_mm);
        }
        assert!(
            max_outward_z >= start[2] + 450,
            "Stage 1 of LedgeMantle must arc outward clear of overhanging eave (max_z={max_outward_z}, start_z={})",
            start[2]
        );
        assert!(
            peak_y >= target[1] + 150,
            "LedgeMantle must lift above roof crest before sweeping inward (peak_y={peak_y}, target_y={})",
            target[1]
        );
        assert!(
            sim.player.on_rooftop && (sim.player.z_mm - target[2]).abs() <= 40,
            "LedgeMantle must land cleanly atop rooftop target, got pos=({},{},{}) roof={}",
            sim.player.x_mm,
            sim.player.elevation_mm,
            sim.player.z_mm,
            sim.player.on_rooftop
        );

        // 2. Fast airborne dive into Watchtower Tier 1 eave triggers swept anti-clip & increments telemetry!
        let wt = sim.scene.watchtowers[0].clone();
        let base_y = sim.scene.ground_height_mm(wt.x_mm, wt.z_mm).max(0);
        let hs1 = (wt.half_span_mm * 825) / 1_000;
        let clips_before = sim.clip_audit_counters().qinggong_roof_clips;
        sim.player.x_mm = wt.x_mm;
        sim.player.elevation_mm = base_y + 5_400;
        sim.player.z_mm = wt.z_mm + hs1 + 1_850;
        sim.player.vel_x_mm = 0;
        sim.player.vel_y_mm = 200;
        sim.player.vel_z_mm = -9_000;
        sim.player.on_rooftop = false;
        sim.player.active_building = None;
        sim.player.qinggong_climb.mode = QinggongClimbMode::CloudLeap;
        sim.player.qinggong_climb.wall_detach_cd_ticks = 6;
        sim.step(PlayerIntent {
            move_z: -1_000,
            ..Default::default()
        });
        assert!(
            sim.player.z_mm >= wt.z_mm + hs1 + 1_275,
            "Watchtower swept anti-clip must keep Hero strictly outside +1.275m tier eave, got z={}",
            sim.player.z_mm
        );
        assert!(
            sim.clip_audit_counters().qinggong_roof_clips > clips_before,
            "qinggong_roof_clips telemetry must record Watchtower eave deflection"
        );
    }

    #[test]
    fn w25p2_watchtower_pagoda_and_building_climbs_have_zero_ticks_inside_roof_or_eave_solids() {
        use jianghu_world::{
            building_roof_metrics_mm, building_roof_surface_y_mm, watchtower_roof_surface_y_mm,
            watchtower_tier_roof_envelopes_mm,
        };

        let mut sim = make_world(42);
        let place = |s: &mut SimWorld, x: i32, y: i32, z: i32| {
            s.player.x_mm = x;
            s.player.elevation_mm = y;
            s.player.z_mm = z;
            s.player.vel_x_mm = 0;
            s.player.vel_y_mm = 0;
            s.player.vel_z_mm = 0;
            s.player.active_building = None;
            s.player.floor_level = 0;
            s.player.is_indoors = false;
            s.player.on_rooftop = false;
            s.player.qinggong_climb.reset_to_grounded();
        };

        // 1. Beat 0: Core Building Climb (`0.33s` eave soffit guard) + RooftopGlide
        let b = sim
            .scene
            .buildings
            .iter()
            .find(|b| b.wall_height_mm >= 3_600 && (b.max_x - b.min_x) >= 6_000)
            .expect("Beat-0 multi-storey building")
            .clone();
        let bx0 = (b.min_x + b.max_x) / 2;
        let bz0 = b.max_z + 650;
        let by0 = sim.scene.ground_height_mm(bx0, bz0);
        place(&mut sim, bx0, by0, bz0);
        let (_, b_eaves_y, _, b_ovh) = building_roof_metrics_mm(&sim.scene, &b);
        let mut bldg_roof_burial_ticks = 0u32;
        let mut bldg_max_y = by0;
        for local in 0..240u32 {
            sim.player.qi_x10 = sim.player.max_qi_x10;
            sim.player.grip_stamina_bps = 10_000;
            let intent = if local < 140 {
                PlayerIntent {
                    move_z: -1000,
                    jump_pressed: local == 2,
                    jump_held: local < 30,
                    pace_gear: Some(LocomotionPaceGear::Sprint),
                    ..Default::default()
                }
            } else {
                PlayerIntent {
                    move_z: 1000,
                    jump_pressed: local == 140 || local == 158,
                    jump_held: true,
                    pace_gear: Some(LocomotionPaceGear::Sprint),
                    ..Default::default()
                }
            };
            sim.step(intent);
            bldg_max_y = bldg_max_y.max(sim.player.elevation_mm);
            let px = sim.player.x_mm;
            let py = sim.player.elevation_mm;
            let pz = sim.player.z_mm;
            if px >= b.min_x - b_ovh
                && px <= b.max_x + b_ovh
                && pz >= b.min_z - b_ovh
                && pz <= b.max_z + b_ovh
            {
                let roof_top = building_roof_surface_y_mm(&sim.scene, &b, px, pz);
                if py >= b_eaves_y - 160 && py < roof_top - 220 {
                    bldg_roof_burial_ticks += 1;
                }
            }
        }
        assert!(
            bldg_max_y - by0 >= 3_500,
            "Beat 0 building climb must gain >= 3.5 m, got {} mm",
            bldg_max_y - by0
        );
        assert_eq!(
            bldg_roof_burial_ticks, 0,
            "Beat 0 building climb/glide must spend 0 ticks buried inside rendered curved roof/eave"
        );

        // 2. Beat 1: 4-Tier Watchtower Climb (`4.85/5.5/6.0s`) + Summit East Descent (`8.50s` roof check!)
        let wt = sim.scene.watchtowers[0].clone();
        let wt_base = sim.scene.ground_height_mm(wt.x_mm, wt.z_mm).max(0);
        place(&mut sim, wt.x_mm, wt_base, wt.z_mm + wt.half_span_mm + 650);
        let wt_envs = watchtower_tier_roof_envelopes_mm(wt.half_span_mm);
        let mut wt_roof_burial_ticks = 0u32;
        let mut compound_descent_burial_ticks = 0u32;
        let mut wt_max_y = wt_base;
        for local in 0..300u32 {
            sim.player.qi_x10 = sim.player.max_qi_x10;
            sim.player.grip_stamina_bps = 10_000;
            let on_wall = sim.player.qinggong_climb.is_climbing_or_mantling();
            let intent = if local < 195 {
                PlayerIntent {
                    move_z: -1000,
                    jump_pressed: !on_wall && local.is_multiple_of(22),
                    jump_held: true,
                    pace_gear: Some(LocomotionPaceGear::Sprint),
                    ..Default::default()
                }
            } else if local < 215 {
                PlayerIntent {
                    move_x: 1000,
                    jump_pressed: local == 195,
                    pace_gear: Some(LocomotionPaceGear::Sprint),
                    ..Default::default()
                }
            } else {
                PlayerIntent {
                    move_x: 800,
                    ..Default::default()
                }
            };
            sim.step(intent);
            wt_max_y = wt_max_y.max(sim.player.elevation_mm);
            let px = sim.player.x_mm;
            let py = sim.player.elevation_mm;
            let pz = sim.player.z_mm;
            // Verify ZERO ticks buried inside ANY of Watchtower's 3 rendered curved tier roofs!
            for (ti, &(_, roof_base_y, _, _, eave_hs)) in wt_envs.iter().enumerate().skip(1) {
                if (px - wt.x_mm).abs() < eave_hs - 40 && (pz - wt.z_mm).abs() < eave_hs - 40 {
                    let roof_top = watchtower_roof_surface_y_mm(
                        wt_base,
                        ti,
                        px - wt.x_mm,
                        pz - wt.z_mm,
                        wt.half_span_mm,
                    );
                    if py >= wt_base + roof_base_y - 100 && py < roof_top - 200 {
                        wt_roof_burial_ticks += 1;
                    }
                }
            }
            // Verify ZERO ticks buried inside ANY Qinghe building/compound roof during east descent!
            for bldg in &sim.scene.buildings {
                let (_, eaves_y, _, ovh) = building_roof_metrics_mm(&sim.scene, bldg);
                if px >= bldg.min_x - ovh
                    && px <= bldg.max_x + ovh
                    && pz >= bldg.min_z - ovh
                    && pz <= bldg.max_z + ovh
                {
                    let roof_top = building_roof_surface_y_mm(&sim.scene, bldg, px, pz);
                    if py >= eaves_y - 160 && py < roof_top - 220 {
                        compound_descent_burial_ticks += 1;
                    }
                }
            }
        }
        assert!(
            wt_max_y - wt_base >= 8_000,
            "Watchtower climb must gain >= 8.0 m (and clear summit roof), got {} mm",
            wt_max_y - wt_base
        );
        assert_eq!(
            wt_roof_burial_ticks, 0,
            "Watchtower climb must spend 0 ticks buried inside rendered Tier 1/2/3 curved roofs"
        );
        assert_eq!(
            compound_descent_burial_ticks, 0,
            "Watchtower east descent must spend 0 ticks buried waist-deep in compound roofs"
        );

        // 3. Beat 2: Lin'an Leifeng Pagoda (`m69_leifeng_pagoda.glb * 1.18`, `11.17-12.67s`)
        sim.travel_to_region(WorldRegionId::LinanWestLake);
        let leifeng = CANONICAL_PAGODA_LANDMARKS[0];
        place(
            &mut sim,
            leifeng.center_x_mm,
            leifeng.base_y_mm,
            leifeng.center_z_mm + leifeng.tiers[0].1 + 600,
        );
        // Exact per-tier solid eave bands measured from `m69_leifeng_pagoda.glb * 1.18`:
        // `(y_lo_rel, y_hi_rel, outer_r_mm)` for all 5 eaves + `雷峰夕照` plaque (`4.0..5.1 m, r=5.35 m`).
        const LEIFENG_SOLIDS: [(i32, i32, i32); 6] = [
            (4_000, 5_080, 5_350),
            (5_000, 7_000, 6_260),
            (8_000, 10_000, 5_770),
            (12_000, 13_200, 5_270),
            (15_000, 17_000, 4_780),
            (18_000, 20_000, 4_290),
        ];
        let mut pag_burial_ticks = 0u32;
        let mut pag_max_y = leifeng.base_y_mm;
        for local in 0..145u32 {
            sim.player.qi_x10 = sim.player.max_qi_x10;
            sim.player.grip_stamina_bps = 10_000;
            let on_wall = sim.player.qinggong_climb.is_climbing_or_mantling();
            sim.step(PlayerIntent {
                move_z: -1000,
                jump_pressed: !on_wall && local.is_multiple_of(22),
                jump_held: true,
                pace_gear: Some(LocomotionPaceGear::Sprint),
                ..Default::default()
            });
            pag_max_y = pag_max_y.max(sim.player.elevation_mm);
            let rel_y = sim.player.elevation_mm - leifeng.base_y_mm;
            let dx = (sim.player.x_mm - leifeng.center_x_mm).abs();
            let dz = (sim.player.z_mm - leifeng.center_z_mm).abs();
            let r = dx.max(dz);
            for &(ylo, yhi, solid_r) in &LEIFENG_SOLIDS {
                if r < solid_r - 80 && rel_y >= ylo - 100 && rel_y < yhi - 120 {
                    pag_burial_ticks += 1;
                }
            }
        }
        assert!(
            pag_max_y - leifeng.base_y_mm >= 8_000,
            "Leifeng Pagoda 145-tick climb must gain >= 8.0 m, got {} mm",
            pag_max_y - leifeng.base_y_mm
        );
        assert_eq!(
            pag_burial_ticks, 0,
            "Leifeng Pagoda climb must spend 0 ticks buried inside rendered 1.18x eaves or plaque"
        );
    }
}
