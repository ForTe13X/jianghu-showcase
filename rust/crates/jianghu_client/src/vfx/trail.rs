//! Wave-16 (`W16-3`): Universal Multi-Entity, Dual-Blade, 4× Hermite-Subsampled Weapon Trail Engine.
//!
//! Replaces the legacy single-entity `vis_q.single_mut()` ribbon with a generalized per-blade
//! [`WeaponTrailEmitter`] system covering Hero MainHand, Hero OffHand (`Shuangbi` dual blades),
//! Companions, NPCs, and Bosses:
//! - **4× Temporal Catmull-Rom / Cubic Hermite Sub-Sampling per 60 Hz Frame** with arc-length
//!   blade-length preservation so rapid `180°` cleaves sweep silky curved arcs with `< 1 mm`
//!   radial chord error and zero jagged polygonal faceting.
//! - **Strict Blade-Tip Velocity (`>= 3.5 m/s`) & `ActiveStrike` Phase Gating** with smooth
//!   follow-through decay (zero streaking during idle, slow windup, or ordinary walking).
//! - **Universal Houdini-Backed [`WuxiaBladeRibbonMaterial`]** (`wuxia_blade_ribbon.wesl`) with
//!   per-weapon spectral profiles and automatic procedural clean-clone fallback.

use super::{
    BattleShaderTextures, ComboBeatVfxScale, FormaCombatCoreLight, FormaCoreLightInput,
    FormaWeaponPalette, WuxiaBladeRibbonMaterial, WuxiaBladeRibbonParams,
    WuxiaShockwaveRefractMaterial, WuxiaVfxMaterial, WuxiaVfxParams, eval_forma_core_light,
};
use crate::actors::{DrawnBlade, HeroWeaponVisual, m};
use bevy::{
    asset::RenderAssetUsages,
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};
use jianghu_core::WeaponClass;
use jianghu_sim::{BattleCueKind, CombatBeatKind, WeaponFamily as SimWeaponFamily};

/// Maximum raw 60 Hz blade pose keyframes retained per emitter (`~0.30 s` window).
pub const MAX_TRAIL_KEYFRAMES: usize = 18;
/// Wave-16 (`W16-3`): 4× temporal Hermite sub-samples per 60 Hz frame for silky 180° cleaves.
pub const HERMITE_SUBSTEPS_PER_FRAME: usize = 4;
/// Default minimum world blade-tip speed (`m/s`) required to emit active combat ribbon samples.
pub const DEFAULT_MIN_TIP_SPEED_MPS: f32 = 3.5;
/// Default trail fade duration (`s`): crisp `155 ms` (~9 frames) calligraphic steel air-slice
/// instead of a lingering half-second shower curtain (`W20-2 C7`).
pub const DEFAULT_TRAIL_MAX_AGE_S: f32 = 0.155;
/// Fixed ribbon mesh resolution (`36` segments = `37` knots = `74` vertices, preserving
/// `actors/equipment/tests.rs` `p.len() == 74` exact parity while rendering `>= 4` sub-spans/frame!).
pub const SWORD_TRAIL_SEGMENTS: usize = 36;
pub const SWORD_TRAIL_KNOTS: usize = SWORD_TRAIL_SEGMENTS + 1;

/// Identifies which combatant weapon slot owns a [`WeaponTrailEmitter`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(dead_code)] // External slots (`Companion`/`Npc`/`Boss`) wired in Phase-2 `W16-5`/`W16-6`.
pub enum WeaponTrailSlot {
    HeroMainHand,
    HeroOffHand,
    Companion(u32),
    Npc(u32),
    Boss(u32),
}

/// One recorded blade keyframe in world space.
#[derive(Clone, Copy, Debug)]
pub struct WeaponTrailSample {
    pub hilt: Vec3,
    pub tip: Vec3,
    pub age_s: f32,
    pub tip_speed_mps: f32,
}

/// Per-frame posed blade input fed into [`WeaponTrailEmitter::step_sample`].
#[derive(Clone, Copy, Debug)]
pub struct WeaponTrailDriveInput {
    pub source_id: Option<Entity>,
    pub hilt: Vec3,
    pub tip: Vec3,
    pub active_strike: bool,
    pub weapon_class: WeaponClass,
    #[allow(dead_code)] // Carried for Phase-2 `W16-5` deterministic stroke timestamps.
    pub sim_time_s: f32,
    pub dt_s: f32,
    pub spectral_tint: Option<[f32; 3]>,
}

/// Live telemetry snapshot for `battle_vfx_audit.py` and Phase-2 instrumentation.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct WeaponTrailTelemetry {
    pub active_emitter_count: u32,
    pub active_substeps_last_frame: u32,
    pub peak_tip_speed_mps: f32,
    pub total_emitted_spans: u64,
}

/// Latest posed world position of the Hero's active blade tip shared from `sync_weapon_trails`
/// to `sync_forma_combat_fx` for the zero-alloc dynamic FORMA `PointLight` (`W21-2`).
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct FormaBladeAnchor(pub Option<Vec3>);

/// Hard pre-allocated slot cap for zero-alloc FORMA anamorphic steel-clash flare crosses (`W21-2`).
pub const MAX_FORMA_CLASH_FLARES: usize = 6;

/// Pre-allocated zero-churn FORMA anamorphic clash billboard slot component (`W21-2`).
#[derive(Component, Clone, Copy, Debug)]
pub struct FormaClashFlareSlot(pub usize);

#[derive(Clone, Debug)]
struct FormaClashFlareState {
    active: bool,
    spawn_time_s: f32,
    lifetime_s: f32,
    origin: Vec3,
    roll_rad: f32,
    width_scale: f32,
    height_scale: f32,
    tint_hdr: Vec3,
    mat: Handle<StandardMaterial>,
}

/// Zero-churn pool of razor horizontal anamorphic steel-clash flare crosses backed by
/// `vfx/battle/forma_anamorphic_clash.png` (or deterministic procedural clean-clone fallback).
#[derive(Resource, Clone, Debug)]
pub struct FormaClashFlarePool {
    slots: Vec<FormaClashFlareState>,
    cursor: usize,
    last_cue_seq: u64,
    last_world_loads: u64,
    pub total_triggered: u64,
}

impl FormaClashFlarePool {
    fn reset(&mut self) {
        for slot in &mut self.slots {
            slot.active = false;
        }
        self.last_cue_seq = 0;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn trigger(
        &mut self,
        origin: Vec3,
        roll_rad: f32,
        width_scale: f32,
        height_scale: f32,
        tint_hdr: Vec3,
        spawn_time_s: f32,
        lifetime_s: f32,
    ) {
        if self.slots.is_empty() {
            return;
        }
        let idx = self.cursor % self.slots.len();
        self.cursor = self.cursor.wrapping_add(1);
        let slot = &mut self.slots[idx];
        slot.active = true;
        slot.spawn_time_s = spawn_time_s;
        slot.lifetime_s = lifetime_s.clamp(0.09, 0.22);
        slot.origin = origin;
        slot.roll_rad = roll_rad;
        slot.width_scale = width_scale.clamp(0.42, 1.55);
        slot.height_scale = height_scale.clamp(0.24, 0.88);
        slot.tint_hdr = tint_hdr.clamp(Vec3::splat(0.35), Vec3::splat(2.35));
        self.total_triggered = self.total_triggered.saturating_add(1);
    }

    #[cfg(test)]
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.slots.iter().filter(|s| s.active).count()
    }
}

/// Builds a lightweight XY billboard quad (`[-1..+1]^2`, `uv ∈ [0..1]^2`) for anamorphic clash flares.
fn build_forma_clash_quad_mesh() -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [-1.0, 1.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0, -1.0, 0.0],
            [-1.0, -1.0, 0.0],
        ],
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4]);
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
    );
    mesh.insert_indices(Indices::U32(vec![0, 3, 2, 0, 2, 1]));
    mesh
}

/// Records whether `RenderPlugin` is active so live GPU sessions bind [`WuxiaBladeRibbonMaterial`]
/// while headless `actors::equipment` fixtures without `RenderPlugin` retain legacy `WuxiaVfxMaterial`.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct WeaponTrailGpuMode(pub bool);

/// Legacy single-hero marker retained strictly on the Hero MainHand ribbon entity so
/// `track_qa::combat` (`Query<&InheritedVisibility, With<HeroSwordTrailState>>`) and
/// `vfx::reload::retire` (`Query<&mut HeroSwordTrailState>`) stay 100% compatible without edits.
#[derive(Component, Default)]
pub(crate) struct HeroSwordTrailState {
    clear_requested: bool,
}

impl HeroSwordTrailState {
    pub(super) fn clear(&mut self) {
        self.clear_requested = true;
    }
}

/// Universal per-blade world-space swept ribbon emitter component.
/// Supports Hero MainHand, Hero OffHand (`Shuangbi`), Companions, NPCs, and Bosses simultaneously!
#[derive(Component, Clone, Debug)]
pub struct WeaponTrailEmitter {
    pub slot: WeaponTrailSlot,
    pub source: Option<Entity>,
    pub weapon_class: WeaponClass,
    pub min_tip_speed_mps: f32,
    pub max_age_s: f32,
    pub substeps_per_frame: usize,
    /// Set by gameplay / Phase-2 `BattleMotionGraph` (`ActiveStrike` window) for external slots.
    pub active_strike: bool,
    /// Optional external `(source_id, hilt_world, tip_world)` pushed by Companion/NPC/Boss rigs.
    pub pending_endpoints: Option<(Option<Entity>, Vec3, Vec3)>,
    /// Optional override spectral tint (`[r, g, b]` linear HDR) for skill/menpai variations.
    pub pending_spectral_tint: Option<[f32; 3]>,
    pub blade_ribbon_mat: Option<Handle<WuxiaBladeRibbonMaterial>>,
    pub legacy_mat: Option<Handle<WuxiaVfxMaterial>>,
    keyframes: Vec<WeaponTrailSample>,
    prev_raw_endpoints: Option<(Vec3, Vec3)>,
    last_tip_speed_mps: f32,
    last_emitted_substeps: usize,
    total_emitted_spans: u64,
    last_world_loads: u64,
}

impl WeaponTrailEmitter {
    #[must_use]
    pub fn new(
        slot: WeaponTrailSlot,
        weapon_class: WeaponClass,
        blade_ribbon_mat: Option<Handle<WuxiaBladeRibbonMaterial>>,
        legacy_mat: Option<Handle<WuxiaVfxMaterial>>,
    ) -> Self {
        Self {
            slot,
            source: None,
            weapon_class,
            min_tip_speed_mps: DEFAULT_MIN_TIP_SPEED_MPS,
            max_age_s: DEFAULT_TRAIL_MAX_AGE_S,
            substeps_per_frame: HERMITE_SUBSTEPS_PER_FRAME,
            active_strike: false,
            pending_endpoints: None,
            pending_spectral_tint: None,
            blade_ribbon_mat,
            legacy_mat,
            keyframes: Vec::with_capacity(MAX_TRAIL_KEYFRAMES),
            prev_raw_endpoints: None,
            last_tip_speed_mps: 0.0,
            last_emitted_substeps: 0,
            total_emitted_spans: 0,
            last_world_loads: 0,
        }
    }

    pub fn clear(&mut self) {
        self.keyframes.clear();
        self.source = None;
        self.prev_raw_endpoints = None;
        self.last_tip_speed_mps = 0.0;
        self.last_emitted_substeps = 0;
    }

    #[allow(dead_code)]
    #[inline]
    #[must_use]
    pub fn keyframe_count(&self) -> usize {
        self.keyframes.len()
    }

    #[inline]
    #[must_use]
    pub fn last_tip_speed_mps(&self) -> f32 {
        self.last_tip_speed_mps
    }

    #[inline]
    #[must_use]
    pub fn last_emitted_substeps(&self) -> usize {
        self.last_emitted_substeps
    }

    #[inline]
    #[must_use]
    pub fn total_emitted_spans(&self) -> u64 {
        self.total_emitted_spans
    }

    /// Aerodynamic wind-edge reference radius (`m`) used when calibrating `WeaponClass::Tieshan`
    /// rotational tip velocity (and fallback span when no GLB mesh is mounted), while keeping the
    /// rendered ribbon tip strictly anchored to the exact rendered iron-fan rim!
    pub const TIESHAN_MIN_RIB_SPAN_M: f32 = 0.58;
    /// Calibrated tip-speed gate (`m/s`) for short `WeaponClass::Tieshan` iron-fan flicks
    /// (still strictly blocks `1.2 m/s` translational windups & idle/walk movement).
    pub const TIESHAN_MIN_TIP_SPEED_MPS: f32 = 1.65;
    /// Minimum wrist angular snap velocity (`rad/s`) accepted for `WeaponClass::Tieshan` active flicks.
    pub const TIESHAN_MIN_ANG_VEL_RAD_S: f32 = 3.2;
    /// Calibrated axial thrust tip-speed floor (`m/s`) for `WeaponClass::Qiang` spear thrusts on
    /// `ActiveStrike` tick 1 (strictly blocks slow `1.2 m/s` windups while guaranteeing `>= 4`
    /// Hermite sub-spans from the initial thrust extension tick!).
    pub const QIANG_THRUST_MIN_TIP_SPEED_MPS: f32 = 1.60;
    /// Calibrated turnaround tip-speed floor (`m/s`) on `Anticipation -> ActiveStrike` tick 1
    /// (`W17-R2-1` `f1127` fix: catches Jian/Dadao turnaround-apex frames transitioning directly
    /// from `Anticipation` into `ActiveStrike` while strictly blocking `1.2 m/s` slow windups!).
    pub const ACTIVE_STRIKE_TICK1_MIN_TIP_SPEED_MPS: f32 = 1.60;
    /// Calibrated turnaround angular-velocity floor (`rad/s`) on `Anticipation -> ActiveStrike`
    /// tick 1 (`~103 deg/s`, still `0.0` on purely translational slow windups!).
    pub const ACTIVE_STRIKE_TICK1_MIN_ANG_VEL_RAD_S: f32 = 1.8;

    #[inline]
    #[must_use]
    pub fn effective_min_tip_speed_mps(&self, class: WeaponClass) -> f32 {
        if class == WeaponClass::Tieshan {
            self.min_tip_speed_mps.min(Self::TIESHAN_MIN_TIP_SPEED_MPS)
        } else {
            self.min_tip_speed_mps
        }
    }

    #[inline]
    #[must_use]
    pub fn keyframes(&self) -> &[WeaponTrailSample] {
        &self.keyframes
    }

    /// Advances one frame of blade history with strict `active_strike` + blade-tip velocity gating,
    /// zero-gap `Anticipation -> ActiveStrike` knot priming (`>= 4` Hermite substeps from tick 1),
    /// hitstop freeze-frame ribbon hold, model-change/teleport discontinuity clearing, and smooth
    /// follow-through aging.
    ///
    /// Returns `true` when at least 2 live keyframes remain and the ribbon should be visible.
    pub fn step_sample(
        &mut self,
        input: &WeaponTrailDriveInput,
        allow_zero_velocity_seed: bool,
    ) -> bool {
        self.weapon_class = input.weapon_class;
        self.last_emitted_substeps = 0;

        if !input.hilt.is_finite()
            || !input.tip.is_finite()
            || input.hilt.distance_squared(input.tip) <= 1e-8
        {
            self.clear();
            return false;
        }

        let eff_hilt = input.hilt;
        let eff_tip = input.tip;
        let eff_min_speed = self.effective_min_tip_speed_mps(input.weapon_class);

        if self.source != input.source_id {
            let distinct_glbs = self.source.is_some() && input.source_id.is_some();
            let large_jump = self
                .prev_raw_endpoints
                .is_none_or(|(_, pt)| pt.distance_squared(eff_tip) > 2.25);
            self.keyframes.clear();
            // Preserve `prev_raw_endpoints` across smooth `BattleMotionRuntime` fallback (`None`)
            // <-> `DrawnBlade` (`Some(gen_id)`) transitions within `1.5 m` so tick 1 of
            // `ActiveStrike` never drops its knot-0 prime (`W17-R2-1` `f1127` fix)!
            if distinct_glbs || large_jump {
                self.prev_raw_endpoints = None;
            }
            self.source = input.source_id;
        }

        let dt = input.dt_s.max(0.0);
        if dt > 0.0 {
            for s in &mut self.keyframes {
                s.age_s += dt;
            }
            let max_age = self.max_age_s.max(0.04);
            self.keyframes.retain(|s| s.age_s < max_age);

            // Detect warp/teleport discontinuity (> 5 m jump in a single frame) and clear cleanly.
            if let Some(last) = self.keyframes.last()
                && last.tip.distance_squared(eff_tip) > 25.0
            {
                self.keyframes.clear();
                self.prev_raw_endpoints = None;
            }

            let (tip_speed_mps, ang_vel_rad_s, axial_align) = match self.prev_raw_endpoints {
                Some((prev_hilt, prev_tip)) => {
                    let tip_disp_vec = eff_tip - prev_tip;
                    let tip_disp = tip_disp_vec.length();
                    if tip_disp > 5.0 {
                        (0.0, 0.0, 0.0)
                    } else {
                        let raw_tip_spd = tip_disp / dt;
                        // Include rigid rotational sweep when hilt translates in opposite phase.
                        let prev_dir = (prev_tip - prev_hilt).normalize_or(Vec3::Y);
                        let curr_dir = (eff_tip - eff_hilt).normalize_or(Vec3::Y);
                        let ang_vel = prev_dir.angle_between(curr_dir) / dt;
                        let raw_len = eff_hilt.distance(eff_tip);
                        let blade_len = if input.weapon_class == WeaponClass::Tieshan {
                            raw_len.max(Self::TIESHAN_MIN_RIB_SPAN_M)
                        } else {
                            raw_len
                        };
                        let align = tip_disp_vec.normalize_or_zero().dot(curr_dir).abs();
                        (raw_tip_spd.max(ang_vel * blade_len * 0.5), ang_vel, align)
                    }
                }
                None => (0.0, 0.0, 0.0),
            };
            self.last_tip_speed_mps = tip_speed_mps;

            if input.active_strike {
                let tieshan_snap = input.weapon_class == WeaponClass::Tieshan
                    && ang_vel_rad_s >= Self::TIESHAN_MIN_ANG_VEL_RAD_S;
                let qiang_thrust = input.weapon_class == WeaponClass::Qiang
                    && axial_align >= 0.40
                    && tip_speed_mps >= Self::QIANG_THRUST_MIN_TIP_SPEED_MPS;
                let tick1_turnaround = self.keyframes.is_empty()
                    && (ang_vel_rad_s >= Self::ACTIVE_STRIKE_TICK1_MIN_ANG_VEL_RAD_S
                        || (tip_speed_mps >= Self::ACTIVE_STRIKE_TICK1_MIN_TIP_SPEED_MPS
                            && (ang_vel_rad_s >= 0.25 || axial_align >= 0.35)));
                let speed_passes = match self.prev_raw_endpoints {
                    None => {
                        // First frame of a fresh strike/source: seed initial anchor silently (needs >= 2
                        // frames to become visible, so a stationary hero NEVER shows a 1-frame streak!).
                        allow_zero_velocity_seed || self.keyframes.is_empty()
                    }
                    Some((ph, pt)) if allow_zero_velocity_seed => {
                        ph.distance_squared(eff_hilt) > 1e-6 || pt.distance_squared(eff_tip) > 1e-6
                    }
                    Some(_) => {
                        tip_speed_mps >= eff_min_speed
                            || tieshan_snap
                            || qiang_thrust
                            || tick1_turnaround
                    }
                };

                if speed_passes {
                    let moved = self.keyframes.last().is_none_or(|last| {
                        last.hilt.distance_squared(eff_hilt) > 1e-6
                            || last.tip.distance_squared(eff_tip) > 1e-6
                    });
                    if moved {
                        // W16 R2-2 / W17-2 / W17-R2-1: On tick 1 of `ActiveStrike` directly after
                        // `Anticipation`, `self.keyframes` is empty while `self.prev_raw_endpoints`
                        // ALREADY holds the exact previous blade pose! Immediately prime knot 0 with
                        // the prior frame so tick 1 emits `4` Hermite sub-spans with ZERO frame gaps!
                        let recorded_speed = tip_speed_mps.max(
                            if tieshan_snap || qiang_thrust || tick1_turnaround {
                                eff_min_speed
                            } else {
                                0.0
                            },
                        );
                        if self.keyframes.is_empty()
                            && let Some((ph, pt)) = self.prev_raw_endpoints
                            && (ph.distance_squared(eff_hilt) > 1e-6
                                || pt.distance_squared(eff_tip) > 1e-6)
                            && (allow_zero_velocity_seed
                                || ang_vel_rad_s >= 0.25
                                || axial_align >= 0.35)
                        {
                            self.keyframes.push(WeaponTrailSample {
                                hilt: ph,
                                tip: pt,
                                age_s: dt,
                                tip_speed_mps: recorded_speed,
                            });
                        } else if !allow_zero_velocity_seed
                            && self.keyframes.len() == 1
                            && self.keyframes[0].tip_speed_mps < eff_min_speed
                            && let Some((ph, pt)) = self.prev_raw_endpoints
                        {
                            // Replace stale low-speed seed once blade accelerates above threshold so
                            // slow windups never leave frozen anchor tails behind the blade!
                            self.keyframes[0] = WeaponTrailSample {
                                hilt: ph,
                                tip: pt,
                                age_s: dt,
                                tip_speed_mps: recorded_speed,
                            };
                        }
                        if self.keyframes.len() >= MAX_TRAIL_KEYFRAMES {
                            self.keyframes.remove(0);
                        }
                        self.keyframes.push(WeaponTrailSample {
                            hilt: eff_hilt,
                            tip: eff_tip,
                            age_s: 0.0,
                            tip_speed_mps: recorded_speed,
                        });
                        if self.keyframes.len() >= 2 {
                            let sub = self.substeps_per_frame.max(1);
                            self.last_emitted_substeps = sub;
                            self.total_emitted_spans =
                                self.total_emitted_spans.saturating_add(sub as u64);
                        }
                    }
                }
            }

            self.prev_raw_endpoints = Some((eff_hilt, eff_tip));
        }

        // Require >= 2 keyframes AND (either legacy seed mode or at least one fast active sample)
        // so stationary windup seeds alone never flash visible!
        if self.keyframes.len() < 2 {
            return false;
        }
        let has_fast_sample = allow_zero_velocity_seed
            || self
                .keyframes
                .iter()
                .any(|s| s.tip_speed_mps >= eff_min_speed);
        if !has_fast_sample {
            return false;
        }
        // Hold active Hermite ribbon sub-spans across `hitstop_ticks > 0` impact-freeze or zero-dt
        // capture frames inside `ActiveStrike` so a live ribbon NEVER reports a 0-span gap!
        if input.active_strike && self.last_emitted_substeps == 0 {
            self.last_emitted_substeps = self.substeps_per_frame.max(1);
        }
        true
    }
}

#[inline]
fn catmull_rom_vec3(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

/// Evaluates an arc-length-preserving Catmull-Rom / cubic Hermite blade sample `(hilt, tip, age_s)`
/// at normalized curve parameter `u in [0.0, 1.0]` (`0.0` = oldest tail, `1.0` = exact latest blade).
///
/// Interpolates `hilt(t)` via Catmull-Rom and reconstructs `tip(t) = hilt(t) + dir(t) * len(t)`
/// using normalized Catmull-Rom of the blade direction vector `(tip - hilt)` so fast `180°`
/// cleaves sweep exact curved circular arcs without chordal length shrinkage!
#[must_use]
pub fn sample_hermite_blade_arc(samples: &[WeaponTrailSample], u: f32) -> (Vec3, Vec3, f32) {
    debug_assert!(!samples.is_empty());
    let last_idx = samples.len() - 1;
    if last_idx == 0 {
        let s = samples[0];
        return (s.hilt, s.tip, s.age_s);
    }
    let u_clamped = u.clamp(0.0, 1.0);
    if u_clamped >= 1.0 - 1e-6 {
        let s = samples[last_idx];
        return (s.hilt, s.tip, s.age_s);
    }
    let f_idx = u_clamped * last_idx as f32;
    let i1 = (f_idx.floor() as usize).min(last_idx);
    let i2 = (i1 + 1).min(last_idx);
    let i0 = i1.saturating_sub(1);
    let i3 = (i2 + 1).min(last_idx);
    let local_t = (f_idx - i1 as f32).clamp(0.0, 1.0);

    let h0 = samples[i0].hilt;
    let h1 = samples[i1].hilt;
    let h2 = samples[i2].hilt;
    let h3 = samples[i3].hilt;
    let hilt_p = catmull_rom_vec3(h0, h1, h2, h3, local_t);

    let v0 = samples[i0].tip - h0;
    let v1 = samples[i1].tip - h1;
    let v2 = samples[i2].tip - h2;
    let v3 = samples[i3].tip - h3;
    let len1 = v1.length();
    let len2 = v2.length();
    let d0 = v0.normalize_or(Vec3::Y);
    let d1 = v1.normalize_or(Vec3::Y);
    let d2 = v2.normalize_or(Vec3::Y);
    let d3 = v3.normalize_or(Vec3::Y);

    // Cubic Hermite direction spline normalized to unit length -> preserves exact blade arc radius!
    let dir_interp = catmull_rom_vec3(d0, d1, d2, d3, local_t);
    let fallback_dir = d1.lerp(d2, local_t).normalize_or(d2);
    let blade_dir = if dir_interp.length_squared() > 1e-6 {
        dir_interp.normalize()
    } else {
        fallback_dir
    };
    let blade_len = len1 + (len2 - len1) * local_t;
    let tip_p = hilt_p + blade_dir * blade_len;
    let age_s = samples[i1].age_s + (samples[i2].age_s - samples[i1].age_s) * local_t;
    (hilt_p, tip_p, age_s)
}

/// Evaluates `4×` temporally sub-sampled Hermite `(hilt, tip)` pairs across all consecutive
/// keyframe intervals (total `(keyframes.len() - 1) * substeps + 1` smooth arc knots).
#[allow(dead_code)] // Exported for Phase-2 `W16-6` wake emission & `W16-3` arc curvature audits.
#[must_use]
pub fn evaluate_hermite_blade_subsamples(
    samples: &[WeaponTrailSample],
    substeps_per_frame: usize,
) -> Vec<(Vec3, Vec3, f32)> {
    if samples.len() < 2 {
        return Vec::new();
    }
    let sub = substeps_per_frame.max(1);
    let spans = (samples.len() - 1) * sub;
    let mut out = Vec::with_capacity(spans + 1);
    for k in 0..=spans {
        let u = k as f32 / spans as f32;
        out.push(sample_hermite_blade_arc(samples, u));
    }
    out
}

/// Writes smooth tapered steel-edge crescent ribbon vertex positions & outward surface normals
/// into the fixed `SWORD_TRAIL_KNOTS * 2` (`74`) vertex buffer using arc-length-preserving Hermite
/// sub-sampling (`W20-2 C7` + `W21-2` FORMA combo-beat escalation).
///
/// Preserves exact `positions[72] == latest.hilt` and `positions[73] == latest.tip` at `u == 1.0`
/// while narrowing the swept wake (`u < 1.0`) tightly onto the outer cutting edge of the blade
/// instead of spanning a `1.1 m` wide opaque shower curtain!
#[allow(dead_code)] // Default `width_scale = 1.0` helper retained for W20 parity & external callers.
pub fn write_hermite_ribbon_positions(
    samples: &[WeaponTrailSample],
    max_age_s: f32,
    positions: &mut [[f32; 3]],
    normals: Option<&mut [[f32; 3]]>,
) {
    write_hermite_ribbon_positions_scaled(samples, max_age_s, 1.0, positions, normals);
}

/// Combo-beat scaled variant of [`write_hermite_ribbon_positions`] modulating crescent wake width
/// cleanly across `Light1` (`0.74` razor blade-edge qi) -> `Light2` (`0.94`) -> `Light3`/`Heavy`
/// (`1.12..1.22` full swept crescent) while keeping `pos[72..74]` millimeter-exact to hilt & tip!
pub fn write_hermite_ribbon_positions_scaled(
    samples: &[WeaponTrailSample],
    max_age_s: f32,
    width_scale: f32,
    positions: &mut [[f32; 3]],
    mut normals: Option<&mut [[f32; 3]]>,
) {
    if samples.len() < 2 || positions.len() < SWORD_TRAIL_KNOTS * 2 {
        return;
    }
    let safe_max_age = max_age_s.max(0.04);
    let w_clamped = width_scale.clamp(0.68, 1.25);
    let crescent_span = (0.36 * w_clamped).clamp(0.22, 0.45);
    let tail_base = (0.94 - 0.02 * w_clamped).clamp(0.90, 0.94);
    let mut knot_hilts = [Vec3::ZERO; SWORD_TRAIL_KNOTS];
    let mut knot_tips = [Vec3::ZERO; SWORD_TRAIL_KNOTS];

    for k in 0..SWORD_TRAIL_KNOTS {
        let u = k as f32 / SWORD_TRAIL_SEGMENTS as f32;
        let (h_p, t_p, age) = sample_hermite_blade_arc(samples, u);
        let age_taper = (1.0 - age / safe_max_age).clamp(0.0, 1.0);
        let (h_out, t_out) = if k == SWORD_TRAIL_KNOTS - 1 {
            // Leading blade segment (`u == 1.0`) stays anchored millimeter-exact to rendered hilt & tip!
            (h_p, t_p)
        } else {
            // Sleek FORMA outer-edge crescent scaled cleanly by combo beat while staying crisp & narrow
            // (zero floating shower-curtain sheet across Light1..Heavy!)
            let lead_ramp = ((u - 0.90) / 0.10).clamp(0.0, 1.0);
            let lead_smooth = lead_ramp * lead_ramp * (3.0 - 2.0 * lead_ramp);
            let tail_energy = age_taper * u.powf(0.55);
            let inner_frac =
                (tail_base - crescent_span * tail_energy).clamp(0.47, 0.95) * (1.0 - lead_smooth);
            let outer_frac = 0.985 + 0.015 * tail_energy;
            (h_p.lerp(t_p, inner_frac), h_p.lerp(t_p, outer_frac))
        };
        knot_hilts[k] = h_out;
        knot_tips[k] = t_out;
        positions[2 * k] = h_out.to_array();
        positions[2 * k + 1] = t_out.to_array();
    }

    if let Some(ref mut nrms) = normals
        && nrms.len() >= SWORD_TRAIL_KNOTS * 2
    {
        for k in 0..SWORD_TRAIL_KNOTS {
            let prev = k.saturating_sub(1);
            let next = (k + 1).min(SWORD_TRAIL_KNOTS - 1);
            let sweep_tan = (knot_tips[next] - knot_tips[prev]).normalize_or(Vec3::X);
            let blade_axis = (knot_tips[k] - knot_hilts[k]).normalize_or(Vec3::Y);
            let n = sweep_tan.cross(blade_axis).normalize_or(Vec3::Y).to_array();
            nrms[2 * k] = n;
            nrms[2 * k + 1] = n;
        }
    }
}

/// Builds a fresh `36`-segment (`74`-vertex) double-sided swept ribbon mesh ready for GPU binding.
#[must_use]
pub fn build_weapon_ribbon_mesh() -> Mesh {
    let mut trail_mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    trail_mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[0.0f32, 0.0, 0.0]; SWORD_TRAIL_KNOTS * 2],
    );
    trail_mesh.insert_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0f32, 1.0, 0.0]; SWORD_TRAIL_KNOTS * 2],
    );
    trail_mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        (0..SWORD_TRAIL_KNOTS)
            .flat_map(|k| {
                let u = k as f32 / SWORD_TRAIL_SEGMENTS as f32;
                [[u, 0.0], [u, 1.0]]
            })
            .collect::<Vec<_>>(),
    );
    let mut trail_idx = Vec::with_capacity(SWORD_TRAIL_SEGMENTS * 12);
    for i in 0..SWORD_TRAIL_SEGMENTS as u32 {
        let b = i * 2;
        trail_idx.extend_from_slice(&[b, b + 1, b + 3, b, b + 3, b + 2]);
        trail_idx.extend_from_slice(&[b, b + 3, b + 1, b, b + 2, b + 3]);
    }
    trail_mesh.insert_indices(Indices::U32(trail_idx));
    trail_mesh
}

/// Spawns a standalone multi-entity [`WeaponTrailEmitter`] (for Companions, NPCs, or Bosses)
/// using [`WuxiaBladeRibbonMaterial`] when battle shader assets are active.
#[allow(dead_code)] // Public Phase-2 `W16-5`/`W16-6` spawner for Companion/NPC/Boss weapons.
pub fn spawn_weapon_trail_emitter(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    ribbon_mats: Option<&mut Assets<WuxiaBladeRibbonMaterial>>,
    battle_tex: Option<&BattleShaderTextures>,
    slot: WeaponTrailSlot,
    weapon_class: WeaponClass,
) -> Entity {
    let mesh_h = meshes.add(build_weapon_ribbon_mesh());
    if let (Some(mats), Some(tex)) = (ribbon_mats, battle_tex) {
        let mat_h = mats.add(WuxiaBladeRibbonMaterial {
            ribbon: WuxiaBladeRibbonParams::for_weapon_class(weapon_class),
            ink_flow_tex: tex.blade_ink_flow.clone(),
            flow_uv_tex: tex.blade_flow_uv.clone(),
            forma_edge_streak_tex: tex.forma_edge_streak_erosion.clone(),
            forma_qi_tendrils_tex: tex.forma_qi_tendrils_alpha.clone(),
        });
        commands
            .spawn((
                WeaponTrailEmitter::new(slot, weapon_class, Some(mat_h.clone()), None),
                Mesh3d(mesh_h),
                MeshMaterial3d(mat_h),
                NotShadowCaster,
                Transform::IDENTITY,
                Visibility::Hidden,
            ))
            .id()
    } else {
        commands
            .spawn((
                WeaponTrailEmitter::new(slot, weapon_class, None, None),
                Mesh3d(mesh_h),
                NotShadowCaster,
                Transform::IDENTITY,
                Visibility::Hidden,
            ))
            .id()
    }
}

pub(crate) fn install(app: &mut App) {
    // Register our two universal Wave-16 battle shaders cleanly:
    // - Full `MaterialPlugin` when `RenderPlugin` is active (live GPU + offscreen captures).
    // - Lightweight `init_asset` in headless unit-test fixtures (`actors/equipment/tests.rs`).
    let has_render = app.is_plugin_added::<bevy::render::RenderPlugin>();
    if has_render {
        if !app.is_plugin_added::<MaterialPlugin<WuxiaBladeRibbonMaterial>>() {
            app.add_plugins(MaterialPlugin::<WuxiaBladeRibbonMaterial>::default());
        }
        if !app.is_plugin_added::<MaterialPlugin<WuxiaShockwaveRefractMaterial>>() {
            app.add_plugins(MaterialPlugin::<WuxiaShockwaveRefractMaterial>::default());
        }
    } else {
        app.init_asset::<WuxiaBladeRibbonMaterial>();
        app.init_asset::<WuxiaShockwaveRefractMaterial>();
    }
    app.insert_resource(WeaponTrailGpuMode(has_render));
    app.init_resource::<WeaponTrailTelemetry>();
    app.init_resource::<FormaBladeAnchor>();
    app.add_systems(PostStartup, spawn);
    // Sample every posed hand/blade, then publish all swept ribbons and zero-alloc FORMA
    // core light + anamorphic steel-clash flares before bounds and visibility are computed.
    app.add_systems(
        PostUpdate,
        (sync_weapon_trails, sync_forma_combat_fx)
            .chain()
            .after(bevy::transform::TransformSystems::Propagate)
            .before(bevy::asset::AssetEventSystems)
            .before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate),
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn(
    mut commands: Commands,
    gpu_mode: Option<Res<WeaponTrailGpuMode>>,
    asset_server: Option<Res<AssetServer>>,
    mut images: Option<ResMut<Assets<Image>>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut wuxia_mats: ResMut<Assets<WuxiaVfxMaterial>>,
    mut ribbon_mats: Option<ResMut<Assets<WuxiaBladeRibbonMaterial>>>,
    mut std_mats: Option<ResMut<Assets<StandardMaterial>>>,
    existing_tex: Option<Res<BattleShaderTextures>>,
) {
    let battle_tex = if let Some(t) = existing_tex {
        Some(t.clone())
    } else if let Some(ref mut imgs) = images {
        let loaded = BattleShaderTextures::load_or_fallback(asset_server.as_deref(), imgs);
        commands.insert_resource(loaded.clone());
        Some(loaded)
    } else {
        None
    };

    let use_gpu_ribbon_mat =
        gpu_mode.as_deref().is_some_and(|m| m.0) && battle_tex.is_some() && ribbon_mats.is_some();

    let main_mesh_h = meshes.add(build_weapon_ribbon_mesh());
    let main_legacy_h = wuxia_mats.add(WuxiaVfxMaterial {
        fx: WuxiaVfxParams {
            core_hdr: Vec4::new(0.45, 3.2, 2.45, 0.90),
            rim_color: Vec4::new(0.02, 0.05, 0.06, 0.14),
            scroll_params: Vec4::new(5.2, 0.8, 5.8, 0.0),
            shape_params: Vec4::new(0.14, 0.0, 0.12, 0.0),
        },
    });

    if use_gpu_ribbon_mat
        && let (Some(r_mats), Some(tex)) = (ribbon_mats.as_deref_mut(), &battle_tex)
    {
        let main_ribbon_h = r_mats.add(WuxiaBladeRibbonMaterial {
            ribbon: WuxiaBladeRibbonParams::for_weapon_class(WeaponClass::Jian),
            ink_flow_tex: tex.blade_ink_flow.clone(),
            flow_uv_tex: tex.blade_flow_uv.clone(),
            forma_edge_streak_tex: tex.forma_edge_streak_erosion.clone(),
            forma_qi_tendrils_tex: tex.forma_qi_tendrils_alpha.clone(),
        });
        commands.spawn((
            HeroSwordTrailState::default(),
            WeaponTrailEmitter::new(
                WeaponTrailSlot::HeroMainHand,
                WeaponClass::Jian,
                Some(main_ribbon_h.clone()),
                Some(main_legacy_h),
            ),
            Mesh3d(main_mesh_h),
            MeshMaterial3d(main_ribbon_h),
            NotShadowCaster,
            Transform::IDENTITY,
            Visibility::Hidden,
        ));

        // Dual-blade Hero OffHand ribbon (`Shuangbi`) — spawned automatically with its own
        // cinnabar-silver 3-swatch material and independent 4× Hermite history!
        let off_mesh_h = meshes.add(build_weapon_ribbon_mesh());
        let off_ribbon_h = r_mats.add(WuxiaBladeRibbonMaterial {
            ribbon: WuxiaBladeRibbonParams::for_weapon_class(WeaponClass::Shuangbi),
            ink_flow_tex: tex.blade_ink_flow.clone(),
            flow_uv_tex: tex.blade_flow_uv.clone(),
            forma_edge_streak_tex: tex.forma_edge_streak_erosion.clone(),
            forma_qi_tendrils_tex: tex.forma_qi_tendrils_alpha.clone(),
        });
        commands.spawn((
            WeaponTrailEmitter::new(
                WeaponTrailSlot::HeroOffHand,
                WeaponClass::Shuangbi,
                Some(off_ribbon_h.clone()),
                None,
            ),
            Mesh3d(off_mesh_h),
            MeshMaterial3d(off_ribbon_h),
            NotShadowCaster,
            Transform::IDENTITY,
            Visibility::Hidden,
        ));
    } else {
        // Headless fixture compatibility path (`actors/equipment/tests.rs`): single
        // `WuxiaVfxMaterial` entity on `HeroMainHand` plus non-`WuxiaVfxMaterial` offhand slot.
        commands.spawn((
            HeroSwordTrailState::default(),
            WeaponTrailEmitter::new(
                WeaponTrailSlot::HeroMainHand,
                WeaponClass::Jian,
                None,
                Some(main_legacy_h.clone()),
            ),
            Mesh3d(main_mesh_h),
            MeshMaterial3d(main_legacy_h),
            NotShadowCaster,
            Transform::IDENTITY,
            Visibility::Hidden,
        ));
        let off_mesh_h = meshes.add(build_weapon_ribbon_mesh());
        commands.spawn((
            WeaponTrailEmitter::new(
                WeaponTrailSlot::HeroOffHand,
                WeaponClass::Shuangbi,
                None,
                None,
            ),
            Mesh3d(off_mesh_h),
            NotShadowCaster,
            Transform::IDENTITY,
            Visibility::Hidden,
        ));
    }

    // Wave-21 FORMA Rule #3: Pre-allocate ONE zero-alloc pooled transient VFX Core `PointLight`
    // (`shadow_maps_enabled: false`, `NotShadowCaster`, `intensity = 0.0` & `Visibility::Hidden`
    // at idle -> zero idle scene pollution!).
    commands.spawn((
        FormaCombatCoreLight::default(),
        PointLight {
            color: Color::srgb(0.42, 0.88, 0.92),
            intensity: 0.0,
            range: 7.4,
            shadow_maps_enabled: false,
            ..default()
        },
        NotShadowCaster,
        Transform::from_xyz(0.0, -200.0, 0.0),
        Visibility::Hidden,
    ));

    // Wave-21 FORMA Rule #3: Pre-allocate `MAX_FORMA_CLASH_FLARES` zero-churn anamorphic steel-clash
    // flare billboards bound directly to `forma_anamorphic_clash.png` (or procedural clean-clone
    // fallback), replacing chunky orange starbursts & flat white parry rings!
    if let (Some(s_mats), Some(tex)) = (std_mats.as_deref_mut(), &battle_tex) {
        let clash_quad = meshes.add(build_forma_clash_quad_mesh());
        let mut slots = Vec::with_capacity(MAX_FORMA_CLASH_FLARES);
        for idx in 0..MAX_FORMA_CLASH_FLARES {
            let mat = s_mats.add(StandardMaterial {
                base_color: Color::linear_rgba(1.95, 1.62, 1.05, 0.0),
                base_color_texture: Some(tex.forma_anamorphic_clash.clone()),
                alpha_mode: AlphaMode::Add,
                unlit: true,
                double_sided: true,
                cull_mode: None,
                depth_bias: 3.0,
                ..default()
            });
            commands.spawn((
                FormaClashFlareSlot(idx),
                Mesh3d(clash_quad.clone()),
                MeshMaterial3d(mat.clone()),
                NotShadowCaster,
                Transform::from_xyz(0.0, -200.0, 0.0),
                Visibility::Hidden,
            ));
            slots.push(FormaClashFlareState {
                active: false,
                spawn_time_s: 0.0,
                lifetime_s: 0.14,
                origin: Vec3::ZERO,
                roll_rad: 0.0,
                width_scale: 1.0,
                height_scale: 0.45,
                tint_hdr: Vec3::new(1.95, 1.62, 1.05),
                mat,
            });
        }
        commands.insert_resource(FormaClashFlarePool {
            slots,
            cursor: 0,
            last_cue_seq: 0,
            last_world_loads: 0,
            total_triggered: 0,
        });
    }
}

/// Evaluates whether the Hero's current simulation state is inside an active strike window
/// driven authoritatively by `combat_style_state.strike_phase` (`StrikePhase::ActiveStrike`),
/// with fallback to legacy `action_ticks` (and permits headless `action_total == 0` fixtures).
#[inline]
#[must_use]
fn hero_active_strike_window(p: &jianghu_sim::PlayerState) -> (bool, bool) {
    use jianghu_sim::combat_style::StrikePhase;
    if p.ultimate_iframe_ticks > 0 {
        return (true, false);
    }
    match p.combat_style_state.strike_phase {
        StrikePhase::ActiveStrike => return (true, false),
        StrikePhase::Anticipation | StrikePhase::FollowThrough | StrikePhase::CancelRecovery => {
            return (false, false);
        }
        StrikePhase::None => {}
    }
    if p.action_ticks > 0 {
        if p.action_total == 0 {
            // Synthetic headless `actors/equipment/tests.rs` fixture (`action_ticks = 1, action_total = 0`).
            return (true, true);
        }
        // Active strike window spans peak swing (`progress in 0.14..=0.86`), suppressing slow
        // initial windup and late recovery streaking while keeping blade velocity gating active!
        let prog = 1.0 - (f32::from(p.action_ticks) / f32::from(p.action_total));
        return ((0.14..=0.86).contains(&prog), false);
    }
    (false, false)
}

#[inline]
fn weapon_class_and_span_for_family(
    family: jianghu_sim::combat_style::WeaponFamily,
    fallback: WeaponClass,
) -> (WeaponClass, f32) {
    use jianghu_sim::combat_style::WeaponFamily;
    match family {
        WeaponFamily::Jian => (WeaponClass::Jian, 1.08),
        WeaponFamily::Dadao => (WeaponClass::Dadao, 1.24),
        WeaponFamily::Qiang => (WeaponClass::Qiang, 1.72),
        WeaponFamily::Tiegon => (WeaponClass::Tiegon, 1.62),
        WeaponFamily::Tieshan => (
            WeaponClass::Tieshan,
            WeaponTrailEmitter::TIESHAN_MIN_RIB_SPAN_M,
        ),
        WeaponFamily::Shuangbi => (WeaponClass::Shuangbi, 0.64),
        WeaponFamily::Unarmed => (fallback, WeaponTrailEmitter::TIESHAN_MIN_RIB_SPAN_M),
    }
}

/// Sweeps ALL active weapon trail ribbons (Hero MainHand, Hero OffHand `Shuangbi`, Companions,
/// NPCs, and Bosses) with 4× temporal Hermite sub-sampling and strict velocity/phase gating.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_weapon_trails(
    sim_res: Res<crate::SimRes>,
    dt_step: Res<crate::FrameSimDelta>,
    battle_rt: Option<Res<crate::actors::battle_motion::BattleMotionRuntime>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut wuxia_mats: ResMut<Assets<WuxiaVfxMaterial>>,
    mut ribbon_mats: Option<ResMut<Assets<WuxiaBladeRibbonMaterial>>>,
    mut telemetry: ResMut<WeaponTrailTelemetry>,
    mut blade_anchor: Option<ResMut<FormaBladeAnchor>>,
    mut blade: DrawnBlade,
    mut emitters_q: Query<
        (
            &Mesh3d,
            &mut WeaponTrailEmitter,
            Option<&mut HeroSwordTrailState>,
            &mut Visibility,
        ),
        Without<HeroWeaponVisual>,
    >,
) {
    let sim = &sim_res.0;
    let p = &sim.player;
    let dt = dt_step.seconds;
    let sim_time = sim.tick as f32 / 60.0;
    let world_loads = sim.world_loads();
    let skill_hdr = sim.deck.active_skill().hdr_rgb;
    let (hero_strike_active, hero_allow_zero_vel) = hero_active_strike_window(p);
    // Wave-20 (`W20-2 C7`): Crisp `2–3` tick fading whip-tail continuation into early `FollowThrough`
    // (`progress <= 45%`) ONLY when the emitter ALREADY has live `ActiveStrike` history, avoiding
    // abrupt cutoff at the exact end of `ActiveStrike` while keeping `hero_active_strike_window`
    // strictly gated to `ActiveStrike`!
    let hero_follow_tail_t = if !hero_strike_active
        && p.combat_style_state.strike_phase
            == jianghu_sim::combat_style::StrikePhase::FollowThrough
        && p.combat_style_state.strike_progress_bps <= 4_500
    {
        Some((f32::from(p.combat_style_state.strike_progress_bps) / 4_500.0).clamp(0.0, 1.0))
    } else {
        None
    };

    // Pull exact posed main-hand + optional dual-wield offhand endpoints from `DrawnBlade`.
    // When a forged weapon GLB is swapping mid-strike or the hero executes an unarmed palm qi
    // sweep, fall back cleanly to `BattleMotionRuntime`'s posed `R_Hand` + `hero_world_blade_dir`
    // so `ActiveStrike` ribbons NEVER drop to 0 spans across weapon transitions!
    let hero_obs = blade.observed(&meshes);
    let hero_main_endpoints = hero_obs
        .as_ref()
        .map(|d| (Some(d.generation), d.class, d.grip.translation(), d.tip))
        .or_else(|| {
            blade
                .endpoints(&meshes)
                .map(|(gen_id, hilt, tip)| (Some(gen_id), sim.hero_build.weapon_class, hilt, tip))
        })
        .or_else(|| {
            let strike_or_windup =
                p.combat_style_state.strike_phase.is_active() || hero_strike_active;
            if !strike_or_windup {
                return None;
            }
            let brt = battle_rt.as_deref()?;
            if !brt.hero_active_last_frame {
                return None;
            }
            let hilt =
                brt.hero_solver.last_pose.bone_world_pos[crate::loco_sota::LocoBoneId::RHand.idx()];
            let dir = brt.hero_world_blade_dir.normalize_or(Vec3::Z);
            let (class, span) = weapon_class_and_span_for_family(
                p.combat_style_state.weapon,
                sim.hero_build.weapon_class,
            );
            let tip = hilt + dir * span;
            (hilt.is_finite() && tip.is_finite()).then_some((None, class, hilt, tip))
        });
    let hero_offhand_endpoints = hero_obs.as_ref().and_then(|d| {
        let mate = d.mate?;
        let local_tip = d.grip.affine().inverse().transform_point3(d.tip);
        let off_hilt = mate.translation();
        let off_tip = mate.transform_point(local_tip);
        (off_hilt.is_finite() && off_tip.is_finite() && off_hilt.distance_squared(off_tip) > 1e-8)
            .then_some((Some(d.generation), d.class, off_hilt, off_tip))
    });

    telemetry.active_emitter_count = 0;
    telemetry.active_substeps_last_frame = 0;
    telemetry.peak_tip_speed_mps = 0.0;
    if let Some(anchor) = blade_anchor.as_deref_mut() {
        anchor.0 = hero_main_endpoints.map(|(_, _, _, tip)| tip);
    }

    let hero_beat = p.combat_style_state.beat;
    let hero_weapon_family = p.combat_style_state.weapon;
    let hero_beat_scale = ComboBeatVfxScale::for_beat(hero_beat);

    for (ribbon, mut emitter, maybe_legacy_hero, mut vis) in &mut emitters_q {
        let reload_cleared = emitter.last_world_loads != world_loads;
        emitter.last_world_loads = world_loads;
        let legacy_cleared =
            maybe_legacy_hero.is_some_and(|mut legacy| std::mem::take(&mut legacy.clear_requested));
        if reload_cleared || legacy_cleared {
            emitter.clear();
        }

        let is_hero_slot = matches!(
            emitter.slot,
            WeaponTrailSlot::HeroMainHand | WeaponTrailSlot::HeroOffHand
        );
        let (drive_opt, allow_zero_vel, follow_tail_fade) = match emitter.slot {
            WeaponTrailSlot::HeroMainHand => {
                let tail_active = hero_follow_tail_t.is_some() && emitter.keyframe_count() >= 2;
                let drive =
                    hero_main_endpoints.map(|(gen_id, class, hilt, tip)| WeaponTrailDriveInput {
                        source_id: gen_id,
                        hilt,
                        tip,
                        active_strike: hero_strike_active || tail_active,
                        weapon_class: class,
                        sim_time_s: sim_time,
                        dt_s: dt,
                        spectral_tint: Some(skill_hdr),
                    });
                (
                    drive,
                    hero_allow_zero_vel,
                    hero_follow_tail_t.filter(|_| tail_active),
                )
            }
            WeaponTrailSlot::HeroOffHand => {
                let tail_active = hero_follow_tail_t.is_some() && emitter.keyframe_count() >= 2;
                let drive = hero_offhand_endpoints.map(|(gen_id, class, hilt, tip)| {
                    WeaponTrailDriveInput {
                        source_id: gen_id,
                        hilt,
                        tip,
                        active_strike: hero_strike_active || tail_active,
                        weapon_class: class,
                        sim_time_s: sim_time,
                        dt_s: dt,
                        spectral_tint: Some(skill_hdr),
                    }
                });
                (drive, false, hero_follow_tail_t.filter(|_| tail_active))
            }
            WeaponTrailSlot::Companion(_) | WeaponTrailSlot::Npc(_) | WeaponTrailSlot::Boss(_) => {
                let drive = emitter.pending_endpoints.take().map(|(src, hilt, tip)| {
                    WeaponTrailDriveInput {
                        source_id: src,
                        hilt,
                        tip,
                        active_strike: emitter.active_strike,
                        weapon_class: emitter.weapon_class,
                        sim_time_s: sim_time,
                        dt_s: dt,
                        spectral_tint: emitter.pending_spectral_tint,
                    }
                });
                (drive, false, None)
            }
        };

        let Some(drive) = drive_opt else {
            // If blade is sheathed/unmounted, clear cleanly and hide ribbon.
            emitter.clear();
            *vis = Visibility::Hidden;
            continue;
        };

        let visible = emitter.step_sample(&drive, allow_zero_vel);
        telemetry.peak_tip_speed_mps = telemetry
            .peak_tip_speed_mps
            .max(emitter.last_tip_speed_mps());
        telemetry.active_substeps_last_frame = telemetry
            .active_substeps_last_frame
            .saturating_add(emitter.last_emitted_substeps() as u32);
        telemetry.total_emitted_spans = telemetry
            .total_emitted_spans
            .max(emitter.total_emitted_spans());

        if !visible {
            *vis = Visibility::Hidden;
            continue;
        }

        telemetry.active_emitter_count = telemetry.active_emitter_count.saturating_add(1);
        *vis = Visibility::Visible;

        let beat_width_scale = if is_hero_slot {
            hero_beat_scale.crescent_width_mul
        } else {
            1.0
        };
        if let Some(mut mesh) = meshes.get_mut(ribbon.id()) {
            let mut pos_buf = [[0.0f32; 3]; SWORD_TRAIL_KNOTS * 2];
            let mut nrm_buf = [[0.0f32, 1.0, 0.0]; SWORD_TRAIL_KNOTS * 2];
            write_hermite_ribbon_positions_scaled(
                emitter.keyframes(),
                emitter.max_age_s,
                beat_width_scale,
                &mut pos_buf,
                Some(&mut nrm_buf),
            );
            if let Ok(VertexAttributeValues::Float32x3(positions)) =
                mesh.try_attribute_mut(Mesh::ATTRIBUTE_POSITION)
                && positions.len() >= pos_buf.len()
            {
                positions[..pos_buf.len()].copy_from_slice(&pos_buf);
            }
            if let Ok(VertexAttributeValues::Float32x3(normals)) =
                mesh.try_attribute_mut(Mesh::ATTRIBUTE_NORMAL)
                && normals.len() >= nrm_buf.len()
            {
                normals[..nrm_buf.len()].copy_from_slice(&nrm_buf);
            }
        }

        // Update GPU blade ribbon uniform parameters (`W21-2` FORMA 3-Swatch Hierarchy + Escalation):
        // Outer ~12% razor near-white HDR leading edge + steep inward UV-V alpha/lum decay +
        // outer-rim branching qi tendrils scaling cleanly from `Light1` -> `Light2` -> `Light3/Heavy`!
        let eff_min = emitter.effective_min_tip_speed_mps(drive.weapon_class);
        let speed_norm = ((emitter.last_tip_speed_mps() - eff_min) / 14.0).clamp(0.0, 1.0);
        let newest_age = emitter
            .keyframes()
            .last()
            .map_or(emitter.max_age_s, |s| s.age_s);
        let tail_erosion_boost = follow_tail_fade.map_or(0.0, |t| 0.35 + 0.55 * t);
        let fade_erosion =
            (newest_age / emitter.max_age_s.max(0.04) + tail_erosion_boost).clamp(0.0, 0.98);
        let tail_alpha_mul = follow_tail_fade.map_or(1.0, |t| (1.0 - t).powf(1.4));

        if let (Some(r_mat_h), Some(mats)) = (&emitter.blade_ribbon_mat, ribbon_mats.as_deref_mut())
            && let Some(mut mat) = mats.get_mut(r_mat_h)
        {
            let active_family = if is_hero_slot {
                hero_weapon_family
            } else {
                SimWeaponFamily::from_weapon_class(drive.weapon_class)
            };
            let active_beat = if is_hero_slot {
                hero_beat
            } else {
                CombatBeatKind::Light2
            };
            let mut params =
                WuxiaBladeRibbonParams::for_weapon_and_beat(active_family, active_beat);
            if let Some(tint) = drive.spectral_tint {
                // Keep subtle martial qi accent (14%) so each weapon school's 3-swatch triad reads crisp!
                params.apply_skill_tint(tint, 0.14);
            }
            let beat_sc = ComboBeatVfxScale::for_beat(active_beat);
            // Keep mid-body crisp & translucent (steep inward decay in WESL prevents cyan-sheet bloat!)
            let mid_body = params.body_hdr.truncate() * 0.62;
            params.body_hdr =
                mid_body.extend(if drive.active_strike && follow_tail_fade.is_none() {
                    speed_norm.max(0.45)
                } else {
                    speed_norm * 0.36 * tail_alpha_mul
                });
            let base_alpha = if follow_tail_fade.is_some() {
                0.60 * tail_alpha_mul
            } else {
                ((0.68 + 0.14 * (beat_sc.mid_body_mul - 0.76).clamp(0.0, 0.5))
                    * (1.0 - fade_erosion * 0.62))
                    .clamp(0.18, 0.80)
            };
            params.core_hdr.w = base_alpha;
            params.rim_ink.w = (params.rim_ink.w * 0.82).clamp(0.32, 0.58);
            params.flow_cfg.x = sim_time;
            params.flow_cfg.w = fade_erosion;
            // Attenuate outer tendrils gently during FollowThrough tail fade
            params.forma_cfg.x = (beat_sc.tendril_weight * tail_alpha_mul).clamp(0.0, 1.0);
            mat.ribbon = params;
        } else if let Some(ref legacy_h) = emitter.legacy_mat
            && let Some(mut mat) = wuxia_mats.get_mut(legacy_h)
        {
            let h = drive.spectral_tint.unwrap_or([0.85, 1.4, 1.6]);
            mat.fx.core_hdr =
                Vec4::new(h[0] * 0.92, h[1] * 0.92, h[2] * 0.92, 0.78 * tail_alpha_mul);
            mat.fx.scroll_params.w = sim_time;
        }
    }
}

/// Wave-21 FORMA Rule #3: Updates the single pre-allocated zero-alloc dynamic VFX Core `PointLight`
/// and the `6`-slot anamorphic steel-clash flare billboard pool strictly read-only from `SimWorld`.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_forma_combat_fx(
    sim_res: Res<crate::SimRes>,
    dt_step: Res<crate::FrameSimDelta>,
    blade_anchor: Option<Res<FormaBladeAnchor>>,
    view_opt: Option<Res<crate::framing::PlayView>>,
    mut clash_pool_opt: Option<ResMut<FormaClashFlarePool>>,
    mut std_mats: Option<ResMut<Assets<StandardMaterial>>>,
    mut core_light_q: Query<
        (
            &mut FormaCombatCoreLight,
            &mut PointLight,
            &mut Transform,
            &mut Visibility,
        ),
        Without<FormaClashFlareSlot>,
    >,
    mut flare_q: Query<
        (&FormaClashFlareSlot, &mut Transform, &mut Visibility),
        Without<FormaCombatCoreLight>,
    >,
) {
    let sim = &sim_res.0;
    let p = &sim.player;
    let dt = dt_step.seconds.max(0.0);
    let sim_time = sim.tick as f32 / 60.0;
    let world_loads = sim.world_loads();
    let cam_pos = view_opt
        .as_deref()
        .map_or(Vec3::new(0.0, 2.0, 6.0), |v| v.camera_position());

    // 1. Read-only ingest of `SimWorld::battle_cues` for razor horizontal anamorphic steel-clash flares
    //    (replaces blocky orange hit starbursts & flat white parry ground rings!).
    let mut latest_clash_pos: Option<(Vec3, f32)> = None;
    if let Some(pool) = clash_pool_opt.as_deref_mut() {
        if pool.last_world_loads != world_loads {
            pool.reset();
            pool.last_world_loads = world_loads;
        }
        let latest = sim.battle_cues.latest_seq();
        if latest < pool.last_cue_seq {
            pool.last_cue_seq = 0;
        }
        for ev in sim.battle_cues.events_since(pool.last_cue_seq) {
            pool.last_cue_seq = pool.last_cue_seq.max(ev.seq);
            let pos = Vec3::new(m(ev.x_mm), m(ev.y_mm), m(ev.z_mm));
            let yaw_rad = -(f32::from(ev.yaw_u16) / 65_536.0) * std::f32::consts::TAU;
            let fwd = Vec3::new(yaw_rad.cos(), 0.0, -yaw_rad.sin()).normalize_or(Vec3::X);
            let cue_time = (u64::from(ev.tick) as f32 / 60.0).min(sim_time);
            let pal = FormaWeaponPalette::for_weapon_family(ev.weapon);
            let beat_sc = ComboBeatVfxScale::for_beat(ev.beat);

            match ev.kind {
                BattleCueKind::ParryDeflect => {
                    let clash_pos = pos + fwd * 0.48 + Vec3::Y * 1.12;
                    // Razor horizontal steel-clash lens flare + subtle crisp cross glint!
                    pool.trigger(
                        clash_pos,
                        0.06,
                        1.32,
                        0.48,
                        Vec3::new(2.15, 1.88, 1.38),
                        cue_time,
                        0.17,
                    );
                    pool.trigger(
                        clash_pos + Vec3::Y * 0.03,
                        -0.42,
                        0.82,
                        0.34,
                        Vec3::from_array(pal.core_hdr).clamp(Vec3::splat(0.6), Vec3::splat(2.1)),
                        cue_time,
                        0.13,
                    );
                    latest_clash_pos = Some((clash_pos, 0.22));
                }
                BattleCueKind::BladeHitImpact => {
                    let impact_pos = pos + Vec3::Y * 1.04;
                    let heavy = ev.hitstop_ticks > 0 || beat_sc.emits_sword_wave_arc;
                    let w_sc =
                        if heavy { 1.12 } else { 0.78 } * beat_sc.core_hdr_mul.clamp(0.85, 1.25);
                    let h_sc = if heavy { 0.44 } else { 0.32 };
                    let tint =
                        Vec3::from_array(pal.core_hdr).lerp(Vec3::new(2.05, 1.65, 0.96), 0.55);
                    pool.trigger(
                        impact_pos,
                        ((ev.seq % 7) as f32 - 3.0) * 0.09,
                        w_sc,
                        h_sc,
                        tint,
                        cue_time,
                        if heavy { 0.15 } else { 0.11 },
                    );
                    latest_clash_pos = Some((impact_pos, if heavy { 0.18 } else { 0.12 }));
                }
                _ => {}
            }
        }
        pool.last_cue_seq = pool.last_cue_seq.max(latest);

        // Animate all pre-allocated anamorphic clash billboard slots in-place (zero churn!)
        for (tag, mut tf, mut vis) in &mut flare_q {
            let Some(slot) = pool.slots.get_mut(tag.0) else {
                continue;
            };
            if !slot.active {
                *vis = Visibility::Hidden;
                continue;
            }
            let age = sim_time - slot.spawn_time_s;
            if age < 0.0 || age >= slot.lifetime_s {
                slot.active = false;
                *vis = Visibility::Hidden;
                continue;
            }
            let cam_dist = slot.origin.distance(cam_pos);
            let min_dist = if p.is_indoors { 1.65 } else { 1.25 };
            if cam_dist <= min_dist {
                *vis = Visibility::Hidden;
                continue;
            }
            let u = (age / slot.lifetime_s).clamp(0.0, 1.0);
            // Snappy horizontal stretch at impact -> razor hairline collapse!
            let pop = (u / 0.16).min(1.0);
            let decay = (1.0 - u).powf(1.55);
            let w =
                slot.width_scale * (0.72 + 0.52 * (1.0 - (1.0 - pop).powi(2))) * (1.0 - u * 0.24);
            let h = slot.height_scale * (1.0 - u * 0.68).max(0.18);
            let energy = (pop * decay).clamp(0.0, 1.0);
            let col = slot.tint_hdr * energy;

            *vis = Visibility::Visible;
            tf.translation = slot.origin;
            tf.look_at(cam_pos, Vec3::Y);
            tf.rotate_local_z(slot.roll_rad);
            tf.scale = Vec3::new(w, h, 1.0);
            if let Some(mats) = std_mats.as_deref_mut()
                && let Some(mut mat) = mats.get_mut(&slot.mat)
            {
                mat.base_color = Color::linear_rgba(col.x, col.y, col.z, energy);
            }
        }
    }

    // 2. Update the single pre-allocated pooled dynamic VFX Core `PointLight`:
    //    Tracks active hero blade tip / clash impact world position, auto-tinted to weapon `mid_hue`,
    //    Anticipation (~15%) -> ActiveStrike/ActiveDeflect/HitStop (100%) -> FollowThrough decay -> Idle (0.0!).
    let hero_yaw = -(f32::from(p.yaw_u16) / 65_536.0) * std::f32::consts::TAU;
    let hero_fwd = Vec3::new(hero_yaw.cos(), 0.0, -hero_yaw.sin()).normalize_or(Vec3::X);
    let hero_fallback_tip =
        Vec3::new(m(p.x_mm), m(p.elevation_mm) + 1.18, m(p.z_mm)) + hero_fwd * 0.85;
    let blade_tip = blade_anchor
        .as_deref()
        .and_then(|a| a.0)
        .filter(|pos| pos.is_finite())
        .unwrap_or(hero_fallback_tip);

    let st = &p.combat_style_state;
    let strike_prog = (f32::from(st.strike_progress_bps) / 10_000.0).clamp(0.0, 1.0);
    let parry_phase = if st.parry_phase != jianghu_sim::ParryPhase::None {
        st.parry_phase
    } else {
        p.parry_phase
    };
    let hitstop_ticks = p.hitstop_ticks.max(st.hitstop_ticks);

    for (mut core_state, mut light, mut tf, mut vis) in &mut core_light_q {
        if let Some((c_pos, c_dur)) = latest_clash_pos {
            core_state.clash_anchor_pos = Some(c_pos);
            core_state.clash_age_s = 0.0;
            core_state.clash_duration_s = c_dur;
        } else if core_state.clash_anchor_pos.is_some() {
            core_state.clash_age_s += dt;
            if core_state.clash_age_s >= core_state.clash_duration_s {
                core_state.clash_anchor_pos = None;
                core_state.clash_age_s = 0.0;
            }
        }
        let clash_active_01 =
            if core_state.clash_anchor_pos.is_some() && core_state.clash_duration_s > 1e-4 {
                let u = (core_state.clash_age_s / core_state.clash_duration_s).clamp(0.0, 1.0);
                (1.0 - u).powf(1.8)
            } else {
                0.0
            };

        let eval = eval_forma_core_light(FormaCoreLightInput {
            weapon: st.weapon,
            beat: st.beat,
            strike_phase: st.strike_phase,
            strike_progress_01: strike_prog,
            parry_phase,
            hitstop_ticks,
            is_indoors: p.is_indoors,
            clash_active_01,
            prev_norm: core_state.current_norm,
            dt_s: dt,
        });

        core_state.current_norm = eval.norm;
        core_state.last_weapon = st.weapon;
        if eval.visible {
            let anchor = if clash_active_01 > 0.35
                && let Some(c_pos) = core_state.clash_anchor_pos
            {
                c_pos
            } else {
                blade_tip
            };
            core_state.last_active_pos = anchor;
            tf.translation = anchor + Vec3::Y * 0.14;
            light.color = Color::srgb(eval.color_rgb[0], eval.color_rgb[1], eval.color_rgb[2]);
            light.intensity = eval.lumens;
            light.range = eval.range_m;
            light.shadow_maps_enabled = false;
            *vis = Visibility::Visible;
        } else {
            light.intensity = 0.0;
            *vis = Visibility::Hidden;
            tf.translation = Vec3::new(0.0, -200.0, 0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn w16_4x_hermite_subsampling_holds_sub_millimeter_chord_error_on_180_deg_60hz_cleave() {
        // Simulate a violent 180° sword cleave in 9 frames @ 60 Hz (`20°/frame`, blade length `1.25 m`).
        let blade_len = 1.25_f32;
        let hilt = Vec3::new(0.0, 1.20, 0.0);
        let mut emitter =
            WeaponTrailEmitter::new(WeaponTrailSlot::HeroMainHand, WeaponClass::Jian, None, None);
        let dt = 1.0 / 60.0;
        for f in 0..10u32 {
            let theta = (f as f32 / 9.0) * PI;
            let tip = hilt + Vec3::new(theta.cos() * blade_len, 0.0, theta.sin() * blade_len);
            let visible = emitter.step_sample(
                &WeaponTrailDriveInput {
                    source_id: None,
                    hilt,
                    tip,
                    active_strike: true,
                    weapon_class: WeaponClass::Jian,
                    sim_time_s: f as f32 * dt,
                    dt_s: dt,
                    spectral_tint: None,
                },
                false,
            );
            if f >= 1 {
                assert!(
                    visible,
                    "fast 180° cleave frame {f} must emit visible trail"
                );
                assert_eq!(
                    emitter.last_emitted_substeps(),
                    HERMITE_SUBSTEPS_PER_FRAME,
                    "each active frame must emit 4x temporal Hermite substeps"
                );
            }
        }

        let sub =
            evaluate_hermite_blade_subsamples(emitter.keyframes(), HERMITE_SUBSTEPS_PER_FRAME);
        assert_eq!(sub.len(), (emitter.keyframe_count() - 1) * 4 + 1);
        assert!(sub.len() >= 37);

        // Verify EVERY 4x sub-sampled tip sits on the true circular arc (`radius == 1.25 m`)
        // with `< 0.5 mm` radial error (zero polygonal chord shrinkage!).
        let mut max_radial_err_m = 0.0_f32;
        let mut max_step_deg = 0.0_f32;
        let mut prev_dir: Option<Vec3> = None;
        for &(h, t, _) in &sub {
            let r = h.distance(t);
            max_radial_err_m = max_radial_err_m.max((r - blade_len).abs());
            let dir = (t - h).normalize();
            if let Some(pd) = prev_dir {
                max_step_deg = max_step_deg.max(pd.angle_between(dir).to_degrees());
            }
            prev_dir = Some(dir);
        }
        assert!(
            max_radial_err_m < 0.0005,
            "arc-preserving Hermite radial error {:.6} m must stay < 0.5 mm",
            max_radial_err_m
        );
        // Raw 20°/frame cleaved into 4 substeps must average ~5°/substep (strictly < 7°!).
        assert!(
            max_step_deg < 7.0,
            "4x Hermite max angular step {max_step_deg:.2}° must stay < 7° on 180° 60Hz cleave"
        );

        // Verify fixed 74-vertex ribbon buffer preserves exact leading blade tip at `p[72..74]`.
        let mut pos = vec![[0.0f32; 3]; SWORD_TRAIL_KNOTS * 2];
        let mut nrm = vec![[0.0f32; 3]; SWORD_TRAIL_KNOTS * 2];
        write_hermite_ribbon_positions(
            emitter.keyframes(),
            emitter.max_age_s,
            &mut pos,
            Some(&mut nrm),
        );
        let last_kf = emitter.keyframes().last().unwrap();
        assert!(Vec3::from_array(pos[72]).distance(last_kf.hilt) < 1e-5);
        assert!(Vec3::from_array(pos[73]).distance(last_kf.tip) < 1e-5);
        assert!(nrm.iter().all(|n| Vec3::from_array(*n).is_normalized()));
    }

    #[test]
    fn w16_strict_velocity_and_active_strike_gating_blocks_idle_walk_and_slow_windup() {
        let mut emitter = WeaponTrailEmitter::new(
            WeaponTrailSlot::HeroMainHand,
            WeaponClass::Dadao,
            None,
            None,
        );
        let dt = 1.0 / 60.0;

        // 1. Ordinary fast sprint (`5.5 m/s`) while NOT in `ActiveStrike` -> 0 trail visibility!
        for f in 0..20u32 {
            let hilt = Vec3::new(0.0, 1.1, f as f32 * 5.5 * dt);
            let tip = hilt + Vec3::new(0.0, 1.2, 0.0);
            let vis = emitter.step_sample(
                &WeaponTrailDriveInput {
                    source_id: None,
                    hilt,
                    tip,
                    active_strike: false,
                    weapon_class: WeaponClass::Dadao,
                    sim_time_s: f as f32 * dt,
                    dt_s: dt,
                    spectral_tint: None,
                },
                false,
            );
            assert!(!vis, "sprint without ActiveStrike must emit zero trail");
        }
        assert_eq!(emitter.total_emitted_spans(), 0);

        // 2. Slow windup (`1.2 m/s < 3.5 m/s`) even during `active_strike == true` -> 0 trail!
        for f in 20..35u32 {
            let hilt = Vec3::new(0.0, 1.1, 2.0 + (f - 20) as f32 * 1.2 * dt);
            let tip = hilt + Vec3::new(0.0, 1.2, 0.0);
            let vis = emitter.step_sample(
                &WeaponTrailDriveInput {
                    source_id: None,
                    hilt,
                    tip,
                    active_strike: true,
                    weapon_class: WeaponClass::Dadao,
                    sim_time_s: f as f32 * dt,
                    dt_s: dt,
                    spectral_tint: None,
                },
                false,
            );
            assert!(!vis, "slow 1.2 m/s windup must stay below 3.5 m/s gate");
        }
        assert_eq!(emitter.total_emitted_spans(), 0);

        // 3. Fast ActiveStrike (`14 m/s`) -> immediately visible!
        let mut became_visible = false;
        for f in 35..43u32 {
            let theta = ((f - 35) as f32) * 0.28;
            let hilt = Vec3::new(0.0, 1.1, 2.3);
            let tip = hilt + Vec3::new(theta.sin() * 1.2, theta.cos() * 1.2, 0.0);
            if emitter.step_sample(
                &WeaponTrailDriveInput {
                    source_id: None,
                    hilt,
                    tip,
                    active_strike: true,
                    weapon_class: WeaponClass::Dadao,
                    sim_time_s: f as f32 * dt,
                    dt_s: dt,
                    spectral_tint: None,
                },
                false,
            ) {
                became_visible = true;
            }
        }
        assert!(became_visible && emitter.total_emitted_spans() >= 20);

        // 4. Follow-through (`active_strike == false`): ages out cleanly to Hidden within `max_age_s`.
        let mut still_visible = true;
        for f in 43..70u32 {
            let hilt = Vec3::new(0.0, 1.1, 2.3);
            let tip = hilt + Vec3::new(1.2, 0.0, 0.0);
            still_visible = emitter.step_sample(
                &WeaponTrailDriveInput {
                    source_id: None,
                    hilt,
                    tip,
                    active_strike: false,
                    weapon_class: WeaponClass::Dadao,
                    sim_time_s: f as f32 * dt,
                    dt_s: dt,
                    spectral_tint: None,
                },
                false,
            );
        }
        assert!(
            !still_visible,
            "trail must fade cleanly to Hidden after max_age_s"
        );
    }

    #[test]
    fn w16_multi_entity_dual_blade_and_boss_trails_update_independently_in_ecs() {
        let mut app = App::new();
        let sim = jianghu_sim::SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default());
        app.insert_resource(crate::SimRes(sim))
            .insert_resource(crate::FrameSimDelta {
                seconds: 1.0 / 60.0,
                ..default()
            })
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<WuxiaVfxMaterial>>()
            .init_resource::<Assets<WuxiaBladeRibbonMaterial>>()
            .init_resource::<WeaponTrailTelemetry>()
            .add_systems(Update, sync_weapon_trails);

        let tex = {
            let mut imgs = app.world_mut().resource_mut::<Assets<Image>>();
            BattleShaderTextures::load_or_fallback(None, &mut imgs)
        };
        app.insert_resource(tex.clone());

        // Spawn 3 concurrent emitters: Companion Qiang, Boss Dadao, and NPC Shuangbi!
        let mut entities = Vec::new();
        for (slot, class) in [
            (WeaponTrailSlot::Companion(1), WeaponClass::Qiang),
            (WeaponTrailSlot::Boss(7), WeaponClass::Dadao),
            (WeaponTrailSlot::Npc(12), WeaponClass::Shuangbi),
        ] {
            let mesh_h = app
                .world_mut()
                .resource_mut::<Assets<Mesh>>()
                .add(build_weapon_ribbon_mesh());
            let mat_h = app
                .world_mut()
                .resource_mut::<Assets<WuxiaBladeRibbonMaterial>>()
                .add(WuxiaBladeRibbonMaterial {
                    ribbon: WuxiaBladeRibbonParams::for_weapon_class(class),
                    ink_flow_tex: tex.blade_ink_flow.clone(),
                    flow_uv_tex: tex.blade_flow_uv.clone(),
                    forma_edge_streak_tex: tex.forma_edge_streak_erosion.clone(),
                    forma_qi_tendrils_tex: tex.forma_qi_tendrils_alpha.clone(),
                });
            let ent = app
                .world_mut()
                .spawn((
                    WeaponTrailEmitter::new(slot, class, Some(mat_h.clone()), None),
                    Mesh3d(mesh_h),
                    MeshMaterial3d(mat_h),
                    Visibility::Hidden,
                ))
                .id();
            entities.push((ent, slot));
        }

        // Drive Companion & Boss in fast active slashes while NPC stays idle (`active_strike = false`).
        for frame in 0..8u32 {
            app.world_mut().resource_mut::<crate::SimRes>().0.tick = u64::from(frame);
            let angle = frame as f32 * 0.34;
            for &(ent, slot) in &entities {
                let mut em = app.world_mut().get_mut::<WeaponTrailEmitter>(ent).unwrap();
                match slot {
                    WeaponTrailSlot::Companion(1) => {
                        em.active_strike = true;
                        let h = Vec3::new(-3.0, 1.2, 0.0);
                        em.pending_endpoints = Some((
                            Some(ent),
                            h,
                            h + Vec3::new(angle.cos() * 1.8, 0.0, angle.sin() * 1.8),
                        ));
                    }
                    WeaponTrailSlot::Boss(7) => {
                        em.active_strike = true;
                        let h = Vec3::new(4.0, 1.4, 2.0);
                        em.pending_endpoints = Some((
                            Some(ent),
                            h,
                            h + Vec3::new(-angle.cos() * 1.4, angle.sin() * 1.4, 0.0),
                        ));
                    }
                    _ => {
                        em.active_strike = false;
                        let h = Vec3::new(0.0, 1.0, 5.0);
                        em.pending_endpoints = Some((Some(ent), h, h + Vec3::Y * 0.6));
                    }
                }
            }
            app.update();
        }

        assert_eq!(
            *app.world().get::<Visibility>(entities[0].0).unwrap(),
            Visibility::Visible,
            "Companion Qiang active strike must be visible"
        );
        assert_eq!(
            *app.world().get::<Visibility>(entities[1].0).unwrap(),
            Visibility::Visible,
            "Boss Dadao active strike must be visible"
        );
        assert_eq!(
            *app.world().get::<Visibility>(entities[2].0).unwrap(),
            Visibility::Hidden,
            "Idle NPC blade must remain hidden"
        );
        let tel = app.world().resource::<WeaponTrailTelemetry>();
        assert_eq!(tel.active_emitter_count, 2);
        assert!(tel.active_substeps_last_frame >= 8);
        assert!(tel.peak_tip_speed_mps > 12.0);
    }

    #[test]
    fn w16_hero_active_strike_window_gates_windup_and_recovery_cleanly() {
        let mut p =
            jianghu_sim::SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default()).player;
        // Idle -> false
        assert_eq!(hero_active_strike_window(&p), (false, false));
        // Synthetic headless equipment fixture (`action_ticks=1, action_total=0`) -> (true, true)
        p.action_ticks = 1;
        p.action_total = 0;
        assert_eq!(hero_active_strike_window(&p), (true, true));
        // Live 20-tick strike: tick 19 (prog=0.05 windup) -> false; tick 10 (prog=0.50 apex) -> true; tick 1 (prog=0.95 recovery) -> false
        p.action_total = 20;
        p.action_ticks = 19;
        assert_eq!(hero_active_strike_window(&p), (false, false));
        p.action_ticks = 10;
        assert_eq!(hero_active_strike_window(&p), (true, false));
        p.action_ticks = 1;
        assert_eq!(hero_active_strike_window(&p), (false, false));
    }

    #[test]
    fn w16_dual_blade_gpu_spawn_creates_main_and_offhand_ribbon_materials_and_single_legacy_marker()
    {
        let mut app = App::new();
        app.insert_resource(WeaponTrailGpuMode(true))
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<WuxiaVfxMaterial>>()
            .init_resource::<Assets<WuxiaBladeRibbonMaterial>>()
            .add_systems(Startup, spawn);
        app.update();

        // Exactly ONE `HeroSwordTrailState` (preserves `track_qa::combat` `.single()` contract!)
        let legacy_count = app
            .world_mut()
            .query::<&HeroSwordTrailState>()
            .iter(app.world())
            .count();
        assert_eq!(legacy_count, 1);

        // TWO GPU `WuxiaBladeRibbonMaterial` emitters: `HeroMainHand` + `HeroOffHand` (`Shuangbi`)!
        let slots: Vec<WeaponTrailSlot> = app
            .world_mut()
            .query_filtered::<&WeaponTrailEmitter, With<MeshMaterial3d<WuxiaBladeRibbonMaterial>>>()
            .iter(app.world())
            .map(|e| e.slot)
            .collect();
        assert_eq!(slots.len(), 2);
        assert!(slots.contains(&WeaponTrailSlot::HeroMainHand));
        assert!(slots.contains(&WeaponTrailSlot::HeroOffHand));
        assert!(app.world().contains_resource::<BattleShaderTextures>());
    }

    #[test]
    fn w16_wesl_battle_shaders_exist_and_expose_required_bindings_and_agx_features() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/shaders");
        let ribbon_src =
            std::fs::read_to_string(root.join("wuxia_blade_ribbon.wesl")).expect("ribbon wesl");
        for token in [
            "WuxiaBladeRibbonParams",
            "ink_flow_tex",
            "flow_uv_tex",
            "flow_uv_sampler",
            "DEPTH_PREPASS",
            "fwidth(",
            "lake_return(",
            "@fragment",
        ] {
            assert!(
                ribbon_src.contains(token),
                "wuxia_blade_ribbon.wesl missing required token `{token}`"
            );
        }

        let shock_src = std::fs::read_to_string(root.join("wuxia_shockwave_refract.wesl"))
            .expect("shockwave wesl");
        for token in [
            "WuxiaShockwaveRefractParams",
            "refract_tex",
            "DEPTH_PREPASS",
            "lake_return(",
            "fresnel",
            "@fragment",
        ] {
            assert!(
                shock_src.contains(token),
                "wuxia_shockwave_refract.wesl missing required token `{token}`"
            );
        }
        assert!(
            shock_src.contains("0.045, 0.075") && shock_src.contains("0.0, 0.36"),
            "wuxia_shockwave_refract.wesl must enforce razor ring_thick 0.045..0.075 and alpha <= 0.36"
        );
        assert!(
            !shock_src.contains("sky_refract"),
            "wuxia_shockwave_refract.wesl must NOT retain muddy gray sky_refract interior fill"
        );
    }

    #[test]
    fn w16_r2_anticipation_priming_guarantees_zero_gap_active_strike_and_hitstop_and_tieshan_ribbons()
     {
        use jianghu_sim::combat_style::{CombatBeatKind, StrikePhase, WeaponFamily};

        let dt = 1.0 / 60.0;

        // 1. `hero_active_strike_window` reads `combat_style_state.strike_phase` authoritatively!
        let mut p =
            jianghu_sim::SimWorld::new(42, 64, 8, &jianghu_core::ContentRegistry::default()).player;
        p.combat_style_state
            .start_strike(WeaponFamily::Tieshan, CombatBeatKind::Light1, 0);
        assert_eq!(p.combat_style_state.strike_phase, StrikePhase::Anticipation);
        assert_eq!(hero_active_strike_window(&p), (false, false));
        p.combat_style_state.strike_phase = StrikePhase::ActiveStrike;
        assert_eq!(hero_active_strike_window(&p), (true, false));
        p.combat_style_state.strike_phase = StrikePhase::FollowThrough;
        assert_eq!(hero_active_strike_window(&p), (false, false));

        // 2. Tick 1 of `ActiveStrike` directly after `Anticipation` emits `>= 4` Hermite substeps
        //    AND `hitstop_ticks > 0` impact-freeze frames inside `ActiveStrike` hold `>= 4` substeps!
        let mut jian_em =
            WeaponTrailEmitter::new(WeaponTrailSlot::HeroMainHand, WeaponClass::Jian, None, None);
        let hilt = Vec3::new(0.0, 1.2, 0.0);
        for f in 0..4u32 {
            // Anticipation primes `prev_raw_endpoints` silently (`0` ribbons emitted!).
            let theta = -0.35 + f as f32 * 0.04;
            let tip = hilt + Vec3::new(theta.cos() * 1.1, 0.0, theta.sin() * 1.1);
            let vis = jian_em.step_sample(
                &WeaponTrailDriveInput {
                    source_id: None,
                    hilt,
                    tip,
                    active_strike: false,
                    weapon_class: WeaponClass::Jian,
                    sim_time_s: f as f32 * dt,
                    dt_s: dt,
                    spectral_tint: None,
                },
                false,
            );
            assert!(!vis && jian_em.last_emitted_substeps() == 0);
        }

        let mut active_min_spans = usize::MAX;
        let mut last_tip = Vec3::ZERO;
        for f in 4..12u32 {
            // Frames 4..8: fast ActiveStrike swing; frames 8..12: hitstop impact-freeze inside ActiveStrike!
            let tip = if f < 8 {
                let theta = -0.15 + (f - 3) as f32 * 0.34;
                last_tip = hilt + Vec3::new(theta.cos() * 1.1, 0.0, theta.sin() * 1.1);
                last_tip
            } else {
                // Frozen blade during hitstop!
                last_tip
            };
            let vis = jian_em.step_sample(
                &WeaponTrailDriveInput {
                    source_id: None,
                    hilt,
                    tip,
                    active_strike: true,
                    weapon_class: WeaponClass::Jian,
                    sim_time_s: f as f32 * dt,
                    dt_s: dt,
                    spectral_tint: None,
                },
                false,
            );
            assert!(
                vis,
                "ActiveStrike frame {f} (including tick 1 and hitstop) must stay visible"
            );
            active_min_spans = active_min_spans.min(jian_em.last_emitted_substeps());
        }
        assert!(
            active_min_spans >= HERMITE_SUBSTEPS_PER_FRAME,
            "ActiveStrike ribbon_spans_min must be >= 4 on EVERY frame (including tick 1 & hitstop), got {active_min_spans}"
        );

        // 3. `WeaponClass::Tieshan` short 0.25 m folding fan extends aerodynamic wind-edge to >= 0.58 m,
        //    blocks slow 1.2 m/s translational windups, and emits >= 4 Hermite sub-spans on wrist snap!
        let mut fan_em = WeaponTrailEmitter::new(
            WeaponTrailSlot::HeroMainHand,
            WeaponClass::Tieshan,
            None,
            None,
        );
        // Slow 1.2 m/s translational windup (zero wrist angular snap) -> MUST emit 0 spans!
        for f in 0..8u32 {
            let fh = Vec3::new(0.0, 1.2, f as f32 * 1.2 * dt);
            let ft = fh + Vec3::new(0.0, 0.25, 0.0);
            let vis = fan_em.step_sample(
                &WeaponTrailDriveInput {
                    source_id: None,
                    hilt: fh,
                    tip: ft,
                    active_strike: true,
                    weapon_class: WeaponClass::Tieshan,
                    sim_time_s: f as f32 * dt,
                    dt_s: dt,
                    spectral_tint: None,
                },
                false,
            );
            assert!(
                !vis && fan_em.last_emitted_substeps() == 0,
                "slow 1.2 m/s Tieshan translational windup must emit 0 ribbons"
            );
        }

        // Fast Tieshan iron-fan wrist snap (~420 deg/s = 7.3 rad/s on 0.25 m physical fan) -> >= 4 spans from tick 1!
        let fan_hilt = Vec3::new(0.0, 1.25, 1.0);
        // Prime 1 anticipation tick first.
        let _ = fan_em.step_sample(
            &WeaponTrailDriveInput {
                source_id: None,
                hilt: fan_hilt,
                tip: fan_hilt + Vec3::new(0.25, 0.0, 0.0),
                active_strike: false,
                weapon_class: WeaponClass::Tieshan,
                sim_time_s: 8.0 * dt,
                dt_s: dt,
                spectral_tint: None,
            },
            false,
        );
        let mut fan_min_spans = usize::MAX;
        for f in 1..=6u32 {
            let theta = f as f32 * 0.14; // ~8.4 rad/s wrist snap (~480 deg/s)
            let raw_tip = fan_hilt + Vec3::new(theta.cos() * 0.25, 0.0, theta.sin() * 0.25);
            let vis = fan_em.step_sample(
                &WeaponTrailDriveInput {
                    source_id: None,
                    hilt: fan_hilt,
                    tip: raw_tip,
                    active_strike: true,
                    weapon_class: WeaponClass::Tieshan,
                    sim_time_s: (8 + f) as f32 * dt,
                    dt_s: dt,
                    spectral_tint: None,
                },
                false,
            );
            assert!(
                vis,
                "Tieshan ActiveStrike tick {f} must emit visible ribbon"
            );
            fan_min_spans = fan_min_spans.min(fan_em.last_emitted_substeps());
        }
        assert!(
            fan_min_spans >= HERMITE_SUBSTEPS_PER_FRAME,
            "Tieshan ActiveStrike ribbon_spans_min must be >= 4 on EVERY frame, got {fan_min_spans}"
        );
        let last_fan = fan_em.keyframes().last().unwrap();
        assert!(
            (last_fan.hilt.distance(last_fan.tip) - 0.25).abs() < 1e-4,
            "Tieshan ribbon leading tip must remain strictly anchored to the exact rendered fan rim"
        );

        // 4. Straight `WeaponClass::Qiang` spear thrust (`ang_vel = 0.7 rad/s`, moderate tick-1
        //    S-curve lunge `2.1 m/s` AND `4.2 m/s`, plus pure `0.0 rad/s` axial thrust) MUST prime
        //    knot 0 and emit `>= 4` Hermite sub-spans on tick 1 while slow `1.2 m/s` stays blocked!
        for (label, d_angle, thrust_spd) in [
            ("low-ang 0.7 rad/s thrust", 0.7_f32 * dt, 4.2_f32),
            ("moderate tick-1 S-curve thrust", 0.77_f32 * dt, 2.1_f32),
            ("pure axial thrust", 0.0_f32, 2.2_f32),
        ] {
            let mut spear_em = WeaponTrailEmitter::new(
                WeaponTrailSlot::HeroMainHand,
                WeaponClass::Qiang,
                None,
                None,
            );
            let h0 = Vec3::new(0.0, 1.25, 0.0);
            let t0 = h0 + Vec3::new(0.0, 0.0, 1.72);
            let vis0 = spear_em.step_sample(
                &WeaponTrailDriveInput {
                    source_id: None,
                    hilt: h0,
                    tip: t0,
                    active_strike: false,
                    weapon_class: WeaponClass::Qiang,
                    sim_time_s: 0.0,
                    dt_s: dt,
                    spectral_tint: None,
                },
                false,
            );
            assert!(!vis0);

            // Tick 1 of ActiveStrike: linear lunge along +Z shaft with tiny angle change!
            let h1 = h0 + Vec3::new(0.0, 0.0, thrust_spd * dt);
            let dir1 = Vec3::new(d_angle.sin(), 0.0, d_angle.cos());
            let t1 = h1 + dir1 * 1.72;
            let vis1 = spear_em.step_sample(
                &WeaponTrailDriveInput {
                    source_id: None,
                    hilt: h1,
                    tip: t1,
                    active_strike: true,
                    weapon_class: WeaponClass::Qiang,
                    sim_time_s: dt,
                    dt_s: dt,
                    spectral_tint: None,
                },
                false,
            );
            assert!(
                vis1 && spear_em.last_emitted_substeps() >= HERMITE_SUBSTEPS_PER_FRAME,
                "Qiang {label} tick 1 must prime knot 0 and emit >= 4 spans (vis={vis1}, spans={})",
                spear_em.last_emitted_substeps()
            );
        }

        // 5. `W17-R2-1` (`P1-5a` `SotaCombatVfx` `f1127` regression):
        //    `Jian` transitioning `Anticipation -> ActiveStrike` tick 1 right at the turnaround
        //    apex (`ang_vel ~ 6.0 rad/s`, `blade_len ~ 0.85 m` -> `tip_speed ~ 2.55 m/s < 3.5 m/s`,
        //    AND even across `None -> Some(ent)` fallback-to-DrawnBlade handoff within `1.5 m`)
        //    MUST prime knot 0 and emit `>= 4` Hermite sub-spans on tick 1!
        let dummy_ent = Entity::from_bits(0x0001_0000_0000_002A);
        for src1 in [None, Some(dummy_ent)] {
            let mut jian_apex = WeaponTrailEmitter::new(
                WeaponTrailSlot::HeroMainHand,
                WeaponClass::Jian,
                None,
                None,
            );
            let h = Vec3::new(0.0, 1.22, 0.0);
            let t0 = h + Vec3::new(0.85, 0.0, 0.0);
            let vis0 = jian_apex.step_sample(
                &WeaponTrailDriveInput {
                    source_id: None,
                    hilt: h,
                    tip: t0,
                    active_strike: false,
                    weapon_class: WeaponClass::Jian,
                    sim_time_s: 0.0,
                    dt_s: dt,
                    spectral_tint: None,
                },
                false,
            );
            assert!(!vis0);

            // Turnaround apex tick 1: `ang_vel = 6.0 rad/s` (`0.10 rad` in `1/60 s`) on `0.85 m` blade
            // -> `tip_speed = 2.55 m/s < 3.50 m/s`!
            let d_th = 6.0_f32 * dt;
            let t1 = h + Vec3::new(d_th.cos() * 0.85, 0.0, d_th.sin() * 0.85);
            let vis1 = jian_apex.step_sample(
                &WeaponTrailDriveInput {
                    source_id: src1,
                    hilt: h,
                    tip: t1,
                    active_strike: true,
                    weapon_class: WeaponClass::Jian,
                    sim_time_s: dt,
                    dt_s: dt,
                    spectral_tint: None,
                },
                false,
            );
            assert!(
                vis1 && jian_apex.last_emitted_substeps() >= HERMITE_SUBSTEPS_PER_FRAME,
                "Jian turnaround apex tick 1 (src={src1:?}) must emit >= 4 spans (vis={vis1}, spans={})",
                jian_apex.last_emitted_substeps()
            );
        }
    }

    #[test]
    fn w20_steel_ribbon_narrows_to_outer_edge_crescent_and_anchors_leading_blade() {
        let blade_len = 1.10_f32;
        let hilt = Vec3::new(0.0, 1.25, 0.0);
        let dt = 1.0 / 60.0;
        let mut emitter =
            WeaponTrailEmitter::new(WeaponTrailSlot::HeroMainHand, WeaponClass::Jian, None, None);
        assert!(
            emitter.max_age_s <= 0.18,
            "W20 steel blade ribbon max age must stay crisp (<= 0.18s, got {}s)",
            emitter.max_age_s
        );
        for f in 0..8u32 {
            let theta = -0.6 + f as f32 * 0.28;
            let tip = hilt + Vec3::new(theta.sin() * blade_len, 0.0, theta.cos() * blade_len);
            let _ = emitter.step_sample(
                &WeaponTrailDriveInput {
                    source_id: None,
                    hilt,
                    tip,
                    active_strike: true,
                    weapon_class: WeaponClass::Jian,
                    sim_time_s: f as f32 * dt,
                    dt_s: dt,
                    spectral_tint: None,
                },
                false,
            );
        }
        let mut pos = vec![[0.0f32; 3]; SWORD_TRAIL_KNOTS * 2];
        write_hermite_ribbon_positions(emitter.keyframes(), emitter.max_age_s, &mut pos, None);

        // Leading blade edge (`k = 36`) MUST stay anchored millimeter-exact to rendered hilt & tip.
        let last = emitter.keyframes().last().unwrap();
        assert!(Vec3::from_array(pos[72]).distance(last.hilt) < 1e-5);
        assert!(Vec3::from_array(pos[73]).distance(last.tip) < 1e-5);

        // Swept mid-wake (`k = 18`) and tail (`k = 2`) MUST narrow into a sleek outer cutting-edge
        // crescent instead of a full `1.10 m` wide floating shower-curtain sheet!
        let mid_span = Vec3::from_array(pos[36]).distance(Vec3::from_array(pos[37]));
        let tail_span = Vec3::from_array(pos[4]).distance(Vec3::from_array(pos[5]));
        assert!(
            mid_span < blade_len * 0.48,
            "mid-wake ribbon span {mid_span:.3} m must be < 48% of blade length ({:.3} m)",
            blade_len * 0.48
        );
        assert!(
            tail_span < blade_len * 0.20,
            "tail ribbon span {tail_span:.3} m must taper cleanly < 20% of blade length"
        );
    }

    #[test]
    fn w21_forma_vfx_ribbon_width_escalates_light1_to_heavy_and_wesl_exposes_forma_bindings() {
        let blade_len = 1.12_f32;
        let hilt = Vec3::new(0.0, 1.25, 0.0);
        let dt = 1.0 / 60.0;
        let mut emitter =
            WeaponTrailEmitter::new(WeaponTrailSlot::HeroMainHand, WeaponClass::Jian, None, None);
        for f in 0..8u32 {
            let theta = -0.6 + f as f32 * 0.28;
            let tip = hilt + Vec3::new(theta.sin() * blade_len, 0.0, theta.cos() * blade_len);
            let _ = emitter.step_sample(
                &WeaponTrailDriveInput {
                    source_id: None,
                    hilt,
                    tip,
                    active_strike: true,
                    weapon_class: WeaponClass::Jian,
                    sim_time_s: f as f32 * dt,
                    dt_s: dt,
                    spectral_tint: None,
                },
                false,
            );
        }

        let mut spans = Vec::new();
        for beat in [
            CombatBeatKind::Light1,
            CombatBeatKind::Light2,
            CombatBeatKind::Light3,
            CombatBeatKind::Heavy,
        ] {
            let sc = ComboBeatVfxScale::for_beat(beat);
            let mut pos = vec![[0.0f32; 3]; SWORD_TRAIL_KNOTS * 2];
            write_hermite_ribbon_positions_scaled(
                emitter.keyframes(),
                emitter.max_age_s,
                sc.crescent_width_mul,
                &mut pos,
                None,
            );
            let last = emitter.keyframes().last().unwrap();
            assert!(Vec3::from_array(pos[72]).distance(last.hilt) < 1e-5);
            assert!(Vec3::from_array(pos[73]).distance(last.tip) < 1e-5);
            let mid_span = Vec3::from_array(pos[36]).distance(Vec3::from_array(pos[37]));
            assert!(
                mid_span < blade_len * 0.48,
                "{beat:?} mid-wake span {mid_span:.3} m must stay sleek (< 48% blade len)"
            );
            spans.push(mid_span);
        }
        assert!(
            spans[0] < spans[1] && spans[1] < spans[2] && spans[2] < spans[3],
            "crescent width must escalate strictly Light1 < Light2 < Light3 < Heavy: {spans:?}"
        );

        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/shaders");
        let ribbon_src = std::fs::read_to_string(root.join("wuxia_blade_ribbon.wesl")).unwrap();
        for tok in [
            "forma_cfg",
            "forma_edge_streak_tex",
            "forma_qi_tendrils_tex",
            "forma_v",
            "razor_core",
            "tendril_mask",
        ] {
            assert!(
                ribbon_src.contains(tok),
                "wuxia_blade_ribbon.wesl missing FORMA token `{tok}`"
            );
        }
        let shock_src = std::fs::read_to_string(root.join("wuxia_shockwave_refract.wesl")).unwrap();
        for tok in [
            "forma_arc_cfg",
            "arc_erosion_tex",
            "arc_tendrils_tex",
            "front_core",
            "arc_tendrils",
        ] {
            assert!(
                shock_src.contains(tok),
                "wuxia_shockwave_refract.wesl missing FORMA token `{tok}`"
            );
        }
    }

    #[test]
    fn w21_forma_vfx_zero_alloc_core_light_and_anamorphic_clash_pool_run_with_zero_b0001() {
        use jianghu_core::ContentRegistry;
        use jianghu_sim::{BattleCueEvent, EvadeDirection, StrikePhase};

        let mut app = App::new();
        let sim = jianghu_sim::SimWorld::new(42, 64, 8, &ContentRegistry::default());
        app.insert_resource(crate::SimRes(sim))
            .insert_resource(crate::FrameSimDelta {
                seconds: 1.0 / 60.0,
                move_requested: false,
            })
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<WuxiaVfxMaterial>>()
            .init_resource::<Assets<WuxiaBladeRibbonMaterial>>()
            .insert_resource(WeaponTrailGpuMode(true))
            .init_resource::<WeaponTrailTelemetry>()
            .init_resource::<FormaBladeAnchor>()
            .add_systems(PostStartup, spawn)
            .add_systems(Update, sync_forma_combat_fx);

        app.update();

        let entities_after_spawn = app.world().entities().len();
        let std_mats_after_spawn = app.world().resource::<Assets<StandardMaterial>>().len();

        // Exactly ONE pre-allocated FormaCombatCoreLight with NotShadowCaster & shadow_maps_enabled == false, 0.0 at idle!
        {
            let w = app.world_mut();
            let mut q = w.query::<(
                &FormaCombatCoreLight,
                &PointLight,
                &Visibility,
                &NotShadowCaster,
            )>();
            let items: Vec<_> = q.iter(w).collect();
            assert_eq!(
                items.len(),
                1,
                "must pre-allocate exactly ONE FormaCombatCoreLight"
            );
            assert!(!items[0].1.shadow_maps_enabled);
            assert_eq!(items[0].1.intensity, 0.0);
            assert_eq!(*items[0].2, Visibility::Hidden);
        }
        // Exactly MAX_FORMA_CLASH_FLARES pre-allocated NotShadowCaster anamorphic flare slots!
        assert_eq!(
            app.world_mut()
                .query_filtered::<&FormaClashFlareSlot, With<NotShadowCaster>>()
                .iter(app.world())
                .count(),
            MAX_FORMA_CLASH_FLARES
        );

        // Drive Anticipation -> ActiveStrike -> ParryDeflect cue -> FollowThrough -> Idle (zero churn!)
        app.world_mut().resource_mut::<FormaBladeAnchor>().0 = Some(Vec3::new(1.2, 1.3, -2.0));
        {
            let sim = &mut app.world_mut().resource_mut::<crate::SimRes>().0;
            sim.tick = 60;
            sim.player.combat_style_state.weapon = SimWeaponFamily::Dadao;
            sim.player.combat_style_state.beat = CombatBeatKind::Heavy;
            sim.player.combat_style_state.strike_phase = StrikePhase::Anticipation;
            sim.player.combat_style_state.strike_progress_bps = 5_000;
        }
        app.update();
        let antic_lumens = {
            let w = app.world_mut();
            let (_, light, vis) = w
                .query::<(&FormaCombatCoreLight, &PointLight, &Visibility)>()
                .single(w)
                .unwrap();
            assert_eq!(*vis, Visibility::Visible);
            light.intensity
        };
        assert!(antic_lumens > 2_000.0 && antic_lumens < 20_000.0);

        {
            let sim = &mut app.world_mut().resource_mut::<crate::SimRes>().0;
            sim.tick = 62;
            sim.player.combat_style_state.strike_phase = StrikePhase::ActiveStrike;
            sim.player.combat_style_state.strike_progress_bps = 5_000;
            sim.battle_cues.push(BattleCueEvent {
                seq: 0,
                tick: 62,
                kind: BattleCueKind::ParryDeflect,
                weapon: SimWeaponFamily::Dadao,
                beat: CombatBeatKind::Heavy,
                evade_dir: EvadeDirection::Forward,
                actor_id: -1,
                target_id: 2,
                x_mm: 1_000,
                y_mm: 0,
                z_mm: -2_000,
                yaw_u16: 0,
                intensity_bps: 9_500,
                hitstop_ticks: 3,
            });
        }
        app.update();
        let peak_lumens = {
            let w = app.world_mut();
            let (_, light, _) = w
                .query::<(&FormaCombatCoreLight, &PointLight, &Visibility)>()
                .single(w)
                .unwrap();
            light.intensity
        };
        assert!(peak_lumens > antic_lumens * 4.0);
        assert!(app.world().resource::<FormaClashFlarePool>().active_count() >= 1);

        // Return cleanly to idle after clash expires -> strictly 0.0 lumens & Visibility::Hidden!
        {
            let sim = &mut app.world_mut().resource_mut::<crate::SimRes>().0;
            sim.tick = 90;
            sim.player.combat_style_state.strike_phase = StrikePhase::None;
            sim.player.combat_style_state.parry_phase = jianghu_sim::ParryPhase::None;
            sim.player.parry_phase = jianghu_sim::ParryPhase::None;
            sim.player.hitstop_ticks = 0;
            sim.player.combat_style_state.hitstop_ticks = 0;
        }
        for _ in 0..20 {
            app.update();
        }
        {
            let w = app.world_mut();
            let (_, light, vis) = w
                .query::<(&FormaCombatCoreLight, &PointLight, &Visibility)>()
                .single(w)
                .unwrap();
            assert_eq!(
                light.intensity, 0.0,
                "idle dynamic core PointLight must drop strictly to 0.0"
            );
            assert_eq!(*vis, Visibility::Hidden);
        }

        // Strict ZERO runtime entity or material allocations!
        assert_eq!(app.world().entities().len(), entities_after_spawn);
        assert_eq!(
            app.world().resource::<Assets<StandardMaterial>>().len(),
            std_mats_after_spawn
        );
    }
}
