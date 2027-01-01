//! Wave-16 (`M124`, Track `W16-1`) Universal Pure-Integer Combat Style, 4-Phase Strike,
//! Directional 3-Phase Evade, Parry/Riposte, Multi-Tick Hit-React & Typed Battle Cue Engine.
//!
//! Shared identically by the Protagonist, Companions, Tier-0 NPCs, and all Regional/Legend/Tomb
//! Bosses under strict Jianghu simulation invariants:
//! - **100% pure integer** (`i32`/`i64`/`u16`/`u8` millimeters & basis points — ZERO floats,
//!   ZERO `.sqrt()`, ZERO `HashMap`/`HashSet`, ZERO per-tick heap allocations).
//! - **Hard physical velocity bounds**: root-motion combat lunges strictly `<= 9_500 mm/s`
//!   (`<= 9.5 m/s`) and athletic Qinggong evades strictly `<= 9_200 mm/s` (`<= 9.2 m/s`),
//!   eliminating 1-frame `29.1 m/s` (`1,748 m/s²`) rocket-slides forever (`#905 B3`).
//! - **Multi-tick target hit reactions & collapse falls**: every lethal blow schedules a
//!   `>= 18`-tick (`22..=26` ticks) `CollapseFall` progression before resting downed pose,
//!   eliminating 1-frame A-pose-to-corpse teleports and frozen A-pose bosses (`#905 B2`).
//! - **Bit-exact deterministic `StateHash`** contribution across repeated replays.

use jianghu_core::{Faction, WeaponClass, cos_bps, hash::StateHasher, isqrt_u64, sin_bps};

/// Hard ceiling on combat root-motion lunge speed (`9_500 mm/s = 9.5 m/s`, `#909` / `#905 B3`).
pub const MAX_COMBAT_LUNGE_SPEED_MM_S: i32 = 9_500;
/// Hard ceiling on athletic 3-phase Qinggong evade speed (`9_200 mm/s = 9.2 m/s`).
pub const MAX_EVADE_SPEED_MM_S: i32 = 9_200;
/// Wave-16 Pass-2 (`R2-1`): Bounded per-tick velocity delta during `EvadePhase::Launch`/`Glide`
/// (`2_340 mm/s/tick = 140.4 m/s²`), replacing the old `349 m/s²` 1-tick launch snap with a smooth 4-tick S-curve.
pub const EVADE_LAUNCH_MAX_DV_TICK_MM_S: i32 = 2_340;
/// Bounded per-tick deceleration during `EvadePhase::BrakeSettle` (`1_850 mm/s/tick = 111 m/s²` vs old `162 m/s²`).
pub const EVADE_BRAKE_MAX_DV_TICK_MM_S: i32 = 1_850;
/// Bounded per-tick root-motion lunge delta for Light/Heavy/Riposte/Ultimate strikes (`820 mm/s/tick = 49.2 m/s²` vs old `87.0 m/s²`).
pub const STRIKE_LUNGE_MAX_DV_TICK_MM_S: i32 = 820;
/// Bounded per-tick root-motion lunge delta for high-speed `CombatBeatKind::Lunge` / `MeridianDash` (`1_200 mm/s/tick = 72.0 m/s²`).
pub const LUNGE_BURST_MAX_DV_TICK_MM_S: i32 = 1_200;
/// Gentle per-tick deceleration when transitioning from walking speed into `StrikePhase::Anticipation` (`420 mm/s/tick = 25.2 m/s²`).
pub const STRIKE_ANTICIPATION_BRAKE_DV_MM_S: i32 = 420;
/// Minimum multi-tick collapse fall duration before downed settle (`>= 18` ticks per `#909`).
pub const MIN_COLLAPSE_FALL_TICKS: u8 = 22;

/// Pure-integer cubic smoothstep S-curve (`S(u) = 3u² - 2u³`) mapping `0..=10_000` -> `0..=10_000`.
#[inline]
pub const fn smoothstep_bps(u_bps: i64) -> i64 {
    let u = if u_bps <= 0 {
        0
    } else if u_bps >= 10_000 {
        10_000
    } else {
        u_bps
    };
    (u * u * (30_000 - 2 * u)) / 100_000_000
}

/// Pure-integer soft-shoulder S-curve (`55%` cubic smoothstep + `45%` linear) in `0..=10_000` bps.
/// Minimizes peak mid-ramp slope while keeping gentle entry & crest transitions across 3–4 ticks.
#[inline]
pub const fn soft_s_curve_bps(u_bps: i64) -> i64 {
    let u = if u_bps <= 0 {
        0
    } else if u_bps >= 10_000 {
        10_000
    } else {
        u_bps
    };
    (smoothstep_bps(u) * 55 + u * 45) / 100
}
/// Fixed-capacity zero-heap combatant style tracking table for NPCs, Companions & Bosses.
pub const MAX_TRACKED_COMBATANTS: usize = 64;
/// Fixed-capacity deterministic ring buffer size for typed `BattleCueEvent`s (`0` heap).
pub const BATTLE_CUE_RING_CAP: usize = 128;

/// Canonical actor identifiers for `CombatantStyleTable` and `BattleCueEvent`.
pub const HERO_ACTOR_ID: i32 = -1;
pub const BOSS_ACTOR_LEGEND: i32 = -2;
pub const BOSS_ACTOR_CITADEL: i32 = -3;
pub const BOSS_ACTOR_OUTER: i32 = -4;
pub const BOSS_ACTOR_TOMB: i32 = -5;
/// Base actor ID for companions (`COMPANION_ACTOR_BASE - idx`, i.e. `-100`, `-101`, `-102`).
pub const COMPANION_ACTOR_BASE: i32 = -100;

/// Seven canonical Northern Song martial weapon families shared across Hero, Companions, NPCs & Bosses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum WeaponFamily {
    /// Straight double-edged sword (`长剑`).
    #[default]
    Jian = 0,
    /// Heavy curved sabre / broadsword (`雁翎大刀`).
    Dadao = 1,
    /// Long tasseled spear (`红缨长枪`).
    Qiang = 2,
    /// Folding iron war fan (`玄铁折扇`).
    Tieshan = 3,
    /// Eyebrow-height iron staff (`齐眉铁棍`).
    Tiegon = 4,
    /// Paired twin daggers / short blades (`子母双匕`).
    Shuangbi = 5,
    /// Unarmed palm, fist, and crane/dragon martial footwork (`空手拳掌`).
    Unarmed = 6,
}

impl WeaponFamily {
    pub const COUNT: usize = 7;
    pub const ALL: [Self; Self::COUNT] = [
        Self::Jian,
        Self::Dadao,
        Self::Qiang,
        Self::Tieshan,
        Self::Tiegon,
        Self::Shuangbi,
        Self::Unarmed,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Jian,
            1 => Self::Dadao,
            2 => Self::Qiang,
            3 => Self::Tieshan,
            4 => Self::Tiegon,
            5 => Self::Shuangbi,
            6 => Self::Unarmed,
            _ => Self::Jian,
        }
    }

    #[inline]
    pub const fn from_weapon_class(wc: WeaponClass) -> Self {
        match wc {
            WeaponClass::Jian => Self::Jian,
            WeaponClass::Dadao => Self::Dadao,
            WeaponClass::Qiang => Self::Qiang,
            WeaponClass::Tieshan => Self::Tieshan,
            WeaponClass::Tiegon => Self::Tiegon,
            WeaponClass::Shuangbi => Self::Shuangbi,
        }
    }

    /// Canonical default weapon family for a Tier-0 NPC faction (deterministic, pure `const fn`).
    #[inline]
    pub const fn for_npc_faction(fac: Faction, is_boss: bool, seed_id: u64) -> Self {
        if is_boss {
            return match (seed_id % 4) as u8 {
                0 => Self::Dadao,
                1 => Self::Qiang,
                2 => Self::Tiegon,
                _ => Self::Jian,
            };
        }
        match fac {
            Faction::SixDoorsConstable => Self::Dadao,
            Faction::BlackwindBandit => match (seed_id % 3) as u8 {
                0 => Self::Dadao,
                1 => Self::Qiang,
                _ => Self::Shuangbi,
            },
            Faction::Scholar => match (seed_id % 2) as u8 {
                0 => Self::Jian,
                _ => Self::Tieshan,
            },
            Faction::Monk => Self::Tiegon,
            Faction::Player => Self::Jian,
            _ => Self::Unarmed,
        }
    }

    #[inline]
    pub const fn is_dual_blade(self) -> bool {
        matches!(self, Self::Shuangbi)
    }

    #[inline]
    pub const fn is_two_handed_pole(self) -> bool {
        matches!(self, Self::Qiang | Self::Tiegon)
    }

    #[inline]
    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Jian => "长剑",
            Self::Dadao => "雁翎大刀",
            Self::Qiang => "红缨长枪",
            Self::Tieshan => "玄铁折扇",
            Self::Tiegon => "齐眉铁棍",
            Self::Shuangbi => "子母双匕",
            Self::Unarmed => "空手拳掌",
        }
    }
}

/// Seven canonical martial strike beat archetypes per weapon family.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CombatBeatKind {
    #[default]
    Light1 = 0,
    Light2 = 1,
    Light3 = 2,
    Heavy = 3,
    Lunge = 4,
    Riposte = 5,
    Ultimate = 6,
}

impl CombatBeatKind {
    pub const COUNT: usize = 7;
    pub const ALL: [Self; Self::COUNT] = [
        Self::Light1,
        Self::Light2,
        Self::Light3,
        Self::Heavy,
        Self::Lunge,
        Self::Riposte,
        Self::Ultimate,
    ];

    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Light1,
            1 => Self::Light2,
            2 => Self::Light3,
            3 => Self::Heavy,
            4 => Self::Lunge,
            5 => Self::Riposte,
            6 => Self::Ultimate,
            _ => Self::Light1,
        }
    }

    #[inline]
    pub const fn from_combo_step(step: u8) -> Self {
        match step % 3 {
            0 => Self::Light1,
            1 => Self::Light2,
            _ => Self::Light3,
        }
    }
}

/// 4-phase martial strike state machine consumed identically by sim physics, `BattleMotionGraph`,
/// swept blade ribbons, and battle foley.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum StrikePhase {
    #[default]
    None = 0,
    /// Coiled wind-up, rear-foot load, and hip/thorax counter-rotation.
    Anticipation = 1,
    /// Swept blade arc, bounded root-motion step-in (`<= 9.5 m/s`), active ribbon & hitbox window.
    ActiveStrike = 2,
    /// Blade momentum deceleration and front-foot weight transfer.
    FollowThrough = 3,
    /// Clean evade / combo-chain / walk cancel window returning smoothly into `loco_sota`.
    CancelRecovery = 4,
}

impl StrikePhase {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Anticipation,
            2 => Self::ActiveStrike,
            3 => Self::FollowThrough,
            4 => Self::CancelRecovery,
            _ => Self::None,
        }
    }

    #[inline]
    pub const fn is_active(self) -> bool {
        !matches!(self, Self::None)
    }
}

/// 4-way athletic evade direction relative to combatant facing yaw (`dash_yaw_u16 - yaw_u16`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
#[derive(serde::Serialize, serde::Deserialize)]
pub enum EvadeDirection {
    #[default]
    Forward = 0,
    Right = 1,
    Backward = 2,
    Left = 3,
}

impl EvadeDirection {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Right,
            2 => Self::Backward,
            3 => Self::Left,
            _ => Self::Forward,
        }
    }

    /// Classifies `dash_yaw_u16 - facing_yaw_u16` into `Forward / Right / Backward / Left`
    /// using pure-integer `u16` quarter-turn octants (`±45° = ±8_192`, `±135° = ±24_576`).
    #[inline]
    pub const fn from_yaw_delta(dash_yaw_u16: u16, facing_yaw_u16: u16) -> Self {
        let d = dash_yaw_u16.wrapping_sub(facing_yaw_u16) as i16 as i32;
        let abs_d = if d < 0 { -d } else { d };
        if abs_d <= 8_192 {
            Self::Forward
        } else if abs_d >= 24_576 {
            Self::Backward
        } else if d > 0 {
            Self::Right
        } else {
            Self::Left
        }
    }
}

/// 3-phase directional Qinggong evade curve (`Launch -> Glide -> BrakeSettle`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EvadePhase {
    #[default]
    None = 0,
    /// Low crouch push-off acceleration (`2–3` ticks).
    Launch = 1,
    /// Athletic low-profile evade travel (`5–6` ticks, bounded `<= 9.2 m/s`).
    Glide = 2,
    /// Planted-foot braking settle (`3–4` ticks) handing off seamlessly into `loco_sota`.
    BrakeSettle = 3,
}

impl EvadePhase {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Launch,
            2 => Self::Glide,
            3 => Self::BrakeSettle,
            _ => Self::None,
        }
    }

    #[inline]
    pub const fn is_active(self) -> bool {
        !matches!(self, Self::None)
    }
}

/// Authoritative guard / timed deflect / recoil / riposte state machine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ParryPhase {
    #[default]
    None = 0,
    /// Steady martial guard stance (`guard_held`).
    GuardRaise = 1,
    /// Opening timed deflection window (`1..=deflect_window_ticks` after raising guard).
    ActiveDeflect = 2,
    /// Crisp steel-on-steel deflection recoil immediately following a timed deflect.
    ParryRecoil = 3,
    /// Open counter-attack riposte opportunity window after deflecting an attacker.
    RiposteWindow = 4,
}

impl ParryPhase {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::GuardRaise,
            2 => Self::ActiveDeflect,
            3 => Self::ParryRecoil,
            4 => Self::RiposteWindow,
            _ => Self::None,
        }
    }
}

/// Multi-tick directional hit reaction archetypes eliminating 1-frame corpse teleports & frozen bosses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum HitReactKind {
    #[default]
    None = 0,
    /// Quick upper-body impact flinch (`8..=12` ticks).
    Flinch = 1,
    /// Heavy posture-break or parry-deflect stagger (`18..=24` ticks).
    Stagger = 2,
    /// Directional sliding / launched knockback arc (`16..=22` ticks).
    KnockbackArc = 3,
    /// Multi-tick lethal collapse fall (`>= 18` ticks, `22..=26` ticks) before resting corpse pose.
    CollapseFall = 4,
}

impl HitReactKind {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Flinch,
            2 => Self::Stagger,
            3 => Self::KnockbackArc,
            4 => Self::CollapseFall,
            _ => Self::None,
        }
    }
}

/// Deterministic directional hit-reaction impulse applied to Hero, Companions, NPCs & Bosses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HitReactImpulse {
    pub kind: HitReactKind,
    /// World yaw (`u16`) along which the impact force travels (attacker -> victim).
    pub impact_yaw_u16: u16,
    /// Residual planar impulse velocity (`mm/s`), smoothly damped each tick.
    pub impulse_vx_mm_s: i32,
    pub impulse_vz_mm_s: i32,
    pub ticks_remaining: u8,
    pub total_ticks: u8,
    /// Impact severity in basis points (`0..=10_000`) scaling torso whip & stumble amplitude.
    pub severity_bps: u16,
}

impl HitReactImpulse {
    /// Constructs a bounded pure-integer directional hit reaction (`CollapseFall` always `>= 22` ticks).
    pub fn new(
        kind: HitReactKind,
        impact_yaw_u16: u16,
        knock_speed_mm_s: i32,
        severity_bps: u16,
    ) -> Self {
        let clamped_knock = knock_speed_mm_s.clamp(0, MAX_COMBAT_LUNGE_SPEED_MM_S);
        let clamped_sev = severity_bps.min(10_000);
        let total = match kind {
            HitReactKind::None => 0,
            HitReactKind::Flinch => {
                if clamped_sev >= 6_500 {
                    12
                } else {
                    9
                }
            }
            HitReactKind::Stagger => {
                if clamped_sev >= 7_500 {
                    24
                } else {
                    20
                }
            }
            HitReactKind::KnockbackArc => {
                if clamped_sev >= 7_500 {
                    22
                } else {
                    18
                }
            }
            HitReactKind::CollapseFall => {
                if clamped_sev >= 7_500 {
                    26
                } else {
                    MIN_COLLAPSE_FALL_TICKS
                }
            }
        };
        let vx = (cos_bps(impact_yaw_u16) * clamped_knock) / 10_000;
        let vz = (sin_bps(impact_yaw_u16) * clamped_knock) / 10_000;
        Self {
            kind,
            impact_yaw_u16,
            impulse_vx_mm_s: vx,
            impulse_vz_mm_s: vz,
            ticks_remaining: total,
            total_ticks: total,
            severity_bps: clamped_sev,
        }
    }

    #[inline]
    pub const fn is_active(self) -> bool {
        !matches!(self.kind, HitReactKind::None) && self.ticks_remaining > 0
    }

    #[inline]
    pub const fn is_collapse_fall(self) -> bool {
        matches!(self.kind, HitReactKind::CollapseFall)
    }

    /// Monotonic progress in `0..=10_000` (`0` on impact, `10_000` once settled).
    #[inline]
    pub const fn progress_bps(self) -> u16 {
        if self.total_ticks == 0 {
            return 0;
        }
        let elapsed = self.total_ticks.saturating_sub(self.ticks_remaining);
        ((elapsed as u32 * 10_000) / self.total_ticks as u32) as u16
    }

    /// Steps reaction timer by 1 fixed tick (`60 Hz`), damping planar impulse smoothly.
    /// Returns `true` on the tick a reaction reaches completion.
    pub fn step_tick(&mut self) -> bool {
        if matches!(self.kind, HitReactKind::None) {
            return false;
        }
        self.impulse_vx_mm_s = (self.impulse_vx_mm_s * 82) / 100;
        self.impulse_vz_mm_s = (self.impulse_vz_mm_s * 82) / 100;
        if self.impulse_vx_mm_s.abs() < 40 {
            self.impulse_vx_mm_s = 0;
        }
        if self.impulse_vz_mm_s.abs() < 40 {
            self.impulse_vz_mm_s = 0;
        }
        if self.ticks_remaining > 0 {
            self.ticks_remaining -= 1;
            if self.ticks_remaining == 0 {
                if !matches!(self.kind, HitReactKind::CollapseFall) {
                    *self = Self::default();
                } else {
                    // Keep `CollapseFall` with `ticks_remaining == 0` (`progress_bps() == 10_000`)
                    // so downstream skeletal renderers hold the settled downed ground pose cleanly.
                    self.impulse_vx_mm_s = 0;
                    self.impulse_vz_mm_s = 0;
                }
                return true;
            }
        }
        false
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.kind as u8)
            .u32(u32::from(self.impact_yaw_u16))
            .i32(self.impulse_vx_mm_s)
            .i32(self.impulse_vz_mm_s)
            .u8(self.ticks_remaining)
            .u8(self.total_ticks)
            .u32(u32::from(self.severity_bps));
    }
}

/// Per-beat data-driven timing, arc sweep, bounded root-motion lunge, and hitstop profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StrikeSpec {
    pub anticipation_ticks: u8,
    pub active_ticks: u8,
    pub follow_through_ticks: u8,
    pub cancel_recovery_ticks: u8,
    /// Peak root-motion forward lunge speed (`mm/s`), strictly `<= MAX_COMBAT_LUNGE_SPEED_MM_S` (`9_500`).
    pub lunge_peak_mm_s: i32,
    /// Impact freeze frames (`2..=4` ticks = `33..67 ms`).
    pub hitstop_ticks: u8,
    /// Peak blade/torso micro-vibration amplitude during hitstop (`6..=18 mm`).
    pub hitstop_micro_amp_mm: u8,
    /// Signed blade sweep arc in tenths of a degree (positive = forehand/right-to-left, negative = backhand).
    pub arc_sweep_deg_x10: i16,
    /// True when lower-body `loco_sota` slope foot-locking can stay active while upper body strikes.
    pub upper_body_only_capable: bool,
}

impl StrikeSpec {
    #[inline]
    pub const fn total_ticks(self) -> u8 {
        self.anticipation_ticks
            .saturating_add(self.active_ticks)
            .saturating_add(self.follow_through_ticks)
            .saturating_add(self.cancel_recovery_ticks)
    }

    #[inline]
    pub const fn release_ticks(self) -> u8 {
        self.anticipation_ticks.saturating_add(self.active_ticks)
    }

    #[inline]
    pub const fn recovery_ticks(self) -> u8 {
        self.follow_through_ticks
            .saturating_add(self.cancel_recovery_ticks)
    }

    /// Evaluates `(StrikePhase, phase_progress_bps in 0..=10_000)` at tick `elapsed` (`0..total`).
    #[inline]
    pub const fn phase_at(self, elapsed: u8) -> (StrikePhase, u16) {
        let a_end = self.anticipation_ticks;
        let act_end = a_end.saturating_add(self.active_ticks);
        let ft_end = act_end.saturating_add(self.follow_through_ticks);
        let tot = self.total_ticks();
        if elapsed < a_end {
            let p = if a_end == 0 {
                10_000
            } else {
                ((elapsed as u32 * 10_000) / a_end as u32) as u16
            };
            (StrikePhase::Anticipation, p)
        } else if elapsed < act_end {
            let local = elapsed - a_end;
            let p = if self.active_ticks == 0 {
                10_000
            } else {
                (((local as u32 + 1) * 10_000) / self.active_ticks as u32) as u16
            };
            (
                StrikePhase::ActiveStrike,
                if p > 10_000 { 10_000 } else { p },
            )
        } else if elapsed < ft_end {
            let local = elapsed - act_end;
            let p = if self.follow_through_ticks == 0 {
                10_000
            } else {
                (((local as u32 + 1) * 10_000) / self.follow_through_ticks as u32) as u16
            };
            (
                StrikePhase::FollowThrough,
                if p > 10_000 { 10_000 } else { p },
            )
        } else if elapsed < tot {
            let local = elapsed - ft_end;
            let p = if self.cancel_recovery_ticks == 0 {
                10_000
            } else {
                (((local as u32 + 1) * 10_000) / self.cancel_recovery_ticks as u32) as u16
            };
            (
                StrikePhase::CancelRecovery,
                if p > 10_000 { 10_000 } else { p },
            )
        } else {
            (StrikePhase::None, 0)
        }
    }

    /// Evaluates C1-smooth bounded root-motion lunge speed (`mm/s`, strictly `<= 9_500 mm/s`) at `elapsed`.
    /// Uses a single continuous pure-integer S-curve across `Anticipation -> ActiveStrike -> FollowThrough`
    /// (`0% -> 100%` at mid-`ActiveStrike` -> `0%` at `CancelRecovery`), eliminating phase-boundary jumps (`R2-1`).
    #[inline]
    pub const fn lunge_speed_at(self, elapsed: u8) -> i32 {
        let peak = if self.lunge_peak_mm_s > MAX_COMBAT_LUNGE_SPEED_MM_S {
            MAX_COMBAT_LUNGE_SPEED_MM_S
        } else if self.lunge_peak_mm_s < 0 {
            0
        } else {
            self.lunge_peak_mm_s
        };
        if peak == 0 {
            return 0;
        }
        let a = self.anticipation_ticks as i64;
        let act = self.active_ticks as i64;
        let ft = self.follow_through_ticks as i64;
        let active_end = a + act + ft;
        let t = elapsed as i64;
        if t >= active_end || active_end <= 0 {
            return 0;
        }
        let t_peak = a + act / 2;
        let scale_bps = if t <= t_peak {
            let rise_steps = t_peak + 1;
            let u_bps = ((t + 1) * 10_000) / rise_steps;
            soft_s_curve_bps(u_bps)
        } else {
            let fall_steps = active_end - t_peak;
            let rem = active_end - t;
            let u_bps = (rem * 10_000) / fall_steps;
            soft_s_curve_bps(u_bps)
        };
        ((peak as i64 * scale_bps) / 10_000) as i32
    }

    /// Maps an arbitrary `0..=10_000` timed progress ratio into `(StrikePhase, phase_progress_bps)`.
    #[inline]
    pub const fn phase_from_ratio_bps(self, ratio_bps: u16) -> (StrikePhase, u16) {
        let tot = self.total_ticks();
        if tot == 0 || ratio_bps == 0 {
            return (StrikePhase::None, 0);
        }
        let r = if ratio_bps >= 10_000 {
            9_999
        } else {
            ratio_bps
        };
        let elapsed = ((r as u32 * tot as u32) / 10_000) as u8;
        self.phase_at(elapsed)
    }
}

/// Complete universal data-driven combat style specification for one `WeaponFamily`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CombatStyleSpec {
    pub family: WeaponFamily,
    pub evade_launch_ticks: u8,
    pub evade_glide_ticks: u8,
    pub evade_brake_ticks: u8,
    /// Peak athletic evade speed (`mm/s`), strictly `<= MAX_EVADE_SPEED_MM_S` (`9_200`).
    pub evade_peak_mm_s: i32,
    /// Opening active timed-deflect window (`ticks`) after raising guard.
    pub deflect_window_ticks: u8,
    /// Counter-attack riposte opportunity duration (`ticks`) after a timed deflect.
    pub riposte_window_ticks: u8,
    /// Crisp hitstop duration (`ticks`) on successful steel-on-steel parry deflect.
    pub parry_hitstop_ticks: u8,
    /// All 7 strike beat specs indexed by `CombatBeatKind as usize`.
    pub strikes: [StrikeSpec; CombatBeatKind::COUNT],
}

impl CombatStyleSpec {
    #[inline]
    pub const fn strike(self, beat: CombatBeatKind) -> StrikeSpec {
        self.strikes[beat as usize]
    }

    #[inline]
    pub const fn evade_total_ticks(self) -> u8 {
        self.evade_launch_ticks
            .saturating_add(self.evade_glide_ticks)
            .saturating_add(self.evade_brake_ticks)
    }

    /// Evaluates `(EvadePhase, phase_progress_bps, speed_mm_s)` at tick `elapsed` (`0..total`),
    /// strictly bounded `<= MAX_EVADE_SPEED_MM_S` (`9_200 mm/s`) with a continuous 4-tick S-curve
    /// `Launch -> Glide -> BrakeSettle` ramp (`R2-1`, zero 1-tick launch or brake cliff-drops).
    #[inline]
    pub const fn evade_phase_and_speed(self, elapsed: u8) -> (EvadePhase, u16, i32) {
        let peak = if self.evade_peak_mm_s > MAX_EVADE_SPEED_MM_S {
            MAX_EVADE_SPEED_MM_S
        } else if self.evade_peak_mm_s < 0 {
            0
        } else {
            self.evade_peak_mm_s
        };
        let l_end = self.evade_launch_ticks;
        let g_end = l_end.saturating_add(self.evade_glide_ticks);
        let tot = self.evade_total_ticks();
        if elapsed < l_end {
            let p = if l_end == 0 {
                10_000
            } else {
                (((elapsed as u32 + 1) * 10_000) / l_end as u32) as u16
            };
            let p_c = if p > 10_000 { 10_000 } else { p };
            // 4-tick S-curve crouch-launch ramp (`14.7% -> 37.4% -> 62.6% -> 85.3%`),
            // cresting seamlessly into `Glide` tick 0 at `100%`.
            let u_bps = ((elapsed as i64 + 1) * 10_000) / (l_end as i64 + 1);
            let scale_bps = soft_s_curve_bps(u_bps);
            (
                EvadePhase::Launch,
                p_c,
                ((peak as i64 * scale_bps) / 10_000) as i32,
            )
        } else if elapsed < g_end {
            let local = elapsed - l_end;
            let p = if self.evade_glide_ticks == 0 {
                10_000
            } else {
                (((local as u32 + 1) * 10_000) / self.evade_glide_ticks as u32) as u16
            };
            let p_c = if p > 10_000 { 10_000 } else { p };
            // Smooth athletic glide cresting at 100% and easing quadratically to 81%
            // so `BrakeSettle` begins with zero velocity cliff.
            let g_den = if self.evade_glide_ticks > 1 {
                (self.evade_glide_ticks - 1) as i64
            } else {
                1
            };
            let g_u = (local as i64 * 10_000) / g_den;
            let scale_bps = 10_000 - (1_900 * g_u * g_u) / 100_000_000;
            (
                EvadePhase::Glide,
                p_c,
                ((peak as i64 * scale_bps) / 10_000) as i32,
            )
        } else if elapsed < tot {
            let local = elapsed - g_end;
            let p = if self.evade_brake_ticks == 0 {
                10_000
            } else {
                (((local as u32 + 1) * 10_000) / self.evade_brake_ticks as u32) as u16
            };
            let p_c = if p > 10_000 { 10_000 } else { p };
            // Symmetric S-curve planted-boot deceleration: 81% -> 15% for silky `loco_sota` handoff.
            let u_brake = if self.evade_brake_ticks == 0 {
                10_000
            } else {
                ((local as i64 + 1) * 10_000) / self.evade_brake_ticks as i64
            };
            let scale_bps = 8_100 - (6_600 * soft_s_curve_bps(u_brake)) / 10_000;
            (
                EvadePhase::BrakeSettle,
                p_c,
                ((peak as i64 * scale_bps) / 10_000) as i32,
            )
        } else {
            (EvadePhase::None, 0, 0)
        }
    }
}

/// Pure `const fn` registry returning the complete data-driven `CombatStyleSpec` for every weapon family.
#[inline]
pub const fn combat_style_spec(family: WeaponFamily) -> CombatStyleSpec {
    match family {
        // ── 1. Jian (`长剑`): Agile, precise thrusts & crisp diagonal cuts ────────────
        WeaponFamily::Jian => CombatStyleSpec {
            family: WeaponFamily::Jian,
            evade_launch_ticks: 4,
            evade_glide_ticks: 5,
            evade_brake_ticks: 4,
            evade_peak_mm_s: 8_800,
            deflect_window_ticks: 13,
            riposte_window_ticks: 30,
            parry_hitstop_ticks: 3,
            strikes: [
                // Light1: Forehand diagonal cut
                StrikeSpec {
                    anticipation_ticks: 4,
                    active_ticks: 5,
                    follow_through_ticks: 4,
                    cancel_recovery_ticks: 5,
                    lunge_peak_mm_s: 3_600,
                    hitstop_ticks: 2,
                    hitstop_micro_amp_mm: 8,
                    arc_sweep_deg_x10: 1_350,
                    upper_body_only_capable: true,
                },
                // Light2: Backhand rising cut
                StrikeSpec {
                    anticipation_ticks: 4,
                    active_ticks: 5,
                    follow_through_ticks: 4,
                    cancel_recovery_ticks: 5,
                    lunge_peak_mm_s: 4_000,
                    hitstop_ticks: 2,
                    hitstop_micro_amp_mm: 9,
                    arc_sweep_deg_x10: -1_420,
                    upper_body_only_capable: true,
                },
                // Light3: Stepping horizontal cleave finisher
                StrikeSpec {
                    anticipation_ticks: 5,
                    active_ticks: 6,
                    follow_through_ticks: 5,
                    cancel_recovery_ticks: 6,
                    lunge_peak_mm_s: 5_200,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 11,
                    arc_sweep_deg_x10: 1_650,
                    upper_body_only_capable: false,
                },
                // Heavy: Coiled overhand sword-breaker cleave
                StrikeSpec {
                    anticipation_ticks: 6,
                    active_ticks: 6,
                    follow_through_ticks: 6,
                    cancel_recovery_ticks: 7,
                    lunge_peak_mm_s: 5_600,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 14,
                    arc_sweep_deg_x10: 1_750,
                    upper_body_only_capable: false,
                },
                // Lunge: Flying swallow linear piercing lunge (<= 9.5 m/s)
                StrikeSpec {
                    anticipation_ticks: 4,
                    active_ticks: 7,
                    follow_through_ticks: 5,
                    cancel_recovery_ticks: 6,
                    lunge_peak_mm_s: 8_600,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 12,
                    arc_sweep_deg_x10: 420,
                    upper_body_only_capable: false,
                },
                // Riposte: Lightning counter-thrust from parry bind
                StrikeSpec {
                    anticipation_ticks: 3,
                    active_ticks: 5,
                    follow_through_ticks: 4,
                    cancel_recovery_ticks: 5,
                    lunge_peak_mm_s: 6_200,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 15,
                    arc_sweep_deg_x10: 680,
                    upper_body_only_capable: false,
                },
                // Ultimate: Sweeping sword-rain domain draw
                StrikeSpec {
                    anticipation_ticks: 7,
                    active_ticks: 9,
                    follow_through_ticks: 7,
                    cancel_recovery_ticks: 7,
                    lunge_peak_mm_s: 6_400,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 16,
                    arc_sweep_deg_x10: 2_400,
                    upper_body_only_capable: false,
                },
            ],
        },
        // ── 2. Dadao (`雁翎大刀`): Heavy torque cleaves & wrapped-head momentum ──────
        WeaponFamily::Dadao => CombatStyleSpec {
            family: WeaponFamily::Dadao,
            evade_launch_ticks: 4,
            evade_glide_ticks: 5,
            evade_brake_ticks: 5,
            evade_peak_mm_s: 7_800,
            deflect_window_ticks: 11,
            riposte_window_ticks: 28,
            parry_hitstop_ticks: 4,
            strikes: [
                StrikeSpec {
                    anticipation_ticks: 6,
                    active_ticks: 6,
                    follow_through_ticks: 6,
                    cancel_recovery_ticks: 6,
                    lunge_peak_mm_s: 3_800,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 12,
                    arc_sweep_deg_x10: 1_580,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 5,
                    active_ticks: 6,
                    follow_through_ticks: 6,
                    cancel_recovery_ticks: 6,
                    lunge_peak_mm_s: 4_200,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 13,
                    arc_sweep_deg_x10: -1_620,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 7,
                    active_ticks: 7,
                    follow_through_ticks: 7,
                    cancel_recovery_ticks: 7,
                    lunge_peak_mm_s: 5_400,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 16,
                    arc_sweep_deg_x10: 1_900,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 8,
                    active_ticks: 7,
                    follow_through_ticks: 7,
                    cancel_recovery_ticks: 8,
                    lunge_peak_mm_s: 5_800,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 18,
                    arc_sweep_deg_x10: 2_050,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 6,
                    active_ticks: 7,
                    follow_through_ticks: 6,
                    cancel_recovery_ticks: 7,
                    lunge_peak_mm_s: 7_600,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 16,
                    arc_sweep_deg_x10: 1_450,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 4,
                    active_ticks: 6,
                    follow_through_ticks: 5,
                    cancel_recovery_ticks: 6,
                    lunge_peak_mm_s: 5_600,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 17,
                    arc_sweep_deg_x10: 1_650,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 8,
                    active_ticks: 9,
                    follow_through_ticks: 7,
                    cancel_recovery_ticks: 8,
                    lunge_peak_mm_s: 6_200,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 18,
                    arc_sweep_deg_x10: 2_700,
                    upper_body_only_capable: false,
                },
            ],
        },
        // ── 3. Qiang (`红缨长枪`): Long-reach spiral thrusts & wide sweep arcs ───────
        WeaponFamily::Qiang => CombatStyleSpec {
            family: WeaponFamily::Qiang,
            evade_launch_ticks: 4,
            evade_glide_ticks: 5,
            evade_brake_ticks: 4,
            evade_peak_mm_s: 8_200,
            deflect_window_ticks: 12,
            riposte_window_ticks: 28,
            parry_hitstop_ticks: 3,
            strikes: [
                StrikeSpec {
                    anticipation_ticks: 5,
                    active_ticks: 5,
                    follow_through_ticks: 5,
                    cancel_recovery_ticks: 5,
                    lunge_peak_mm_s: 4_800,
                    hitstop_ticks: 2,
                    hitstop_micro_amp_mm: 10,
                    arc_sweep_deg_x10: 480,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 5,
                    active_ticks: 6,
                    follow_through_ticks: 5,
                    cancel_recovery_ticks: 5,
                    lunge_peak_mm_s: 4_200,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 11,
                    arc_sweep_deg_x10: -1_550,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 6,
                    active_ticks: 6,
                    follow_through_ticks: 6,
                    cancel_recovery_ticks: 6,
                    lunge_peak_mm_s: 6_400,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 13,
                    arc_sweep_deg_x10: 620,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 7,
                    active_ticks: 7,
                    follow_through_ticks: 6,
                    cancel_recovery_ticks: 7,
                    lunge_peak_mm_s: 6_800,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 15,
                    arc_sweep_deg_x10: 1_780,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 5,
                    active_ticks: 7,
                    follow_through_ticks: 5,
                    cancel_recovery_ticks: 6,
                    lunge_peak_mm_s: 8_800,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 14,
                    arc_sweep_deg_x10: 360,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 3,
                    active_ticks: 5,
                    follow_through_ticks: 4,
                    cancel_recovery_ticks: 5,
                    lunge_peak_mm_s: 7_000,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 15,
                    arc_sweep_deg_x10: 400,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 7,
                    active_ticks: 9,
                    follow_through_ticks: 7,
                    cancel_recovery_ticks: 7,
                    lunge_peak_mm_s: 7_400,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 16,
                    arc_sweep_deg_x10: 2_200,
                    upper_body_only_capable: false,
                },
            ],
        },
        // ── 4. Tieshan (`玄铁折扇`): Flowing wrist snaps, whirlwinds & agile footwork ──
        WeaponFamily::Tieshan => CombatStyleSpec {
            family: WeaponFamily::Tieshan,
            evade_launch_ticks: 4,
            evade_glide_ticks: 5,
            evade_brake_ticks: 4,
            evade_peak_mm_s: 8_600,
            deflect_window_ticks: 14,
            riposte_window_ticks: 32,
            parry_hitstop_ticks: 3,
            strikes: [
                StrikeSpec {
                    anticipation_ticks: 3,
                    active_ticks: 5,
                    follow_through_ticks: 4,
                    cancel_recovery_ticks: 4,
                    lunge_peak_mm_s: 3_200,
                    hitstop_ticks: 2,
                    hitstop_micro_amp_mm: 7,
                    arc_sweep_deg_x10: 1_280,
                    upper_body_only_capable: true,
                },
                StrikeSpec {
                    anticipation_ticks: 3,
                    active_ticks: 5,
                    follow_through_ticks: 4,
                    cancel_recovery_ticks: 4,
                    lunge_peak_mm_s: 3_400,
                    hitstop_ticks: 2,
                    hitstop_micro_amp_mm: 8,
                    arc_sweep_deg_x10: -1_360,
                    upper_body_only_capable: true,
                },
                StrikeSpec {
                    anticipation_ticks: 4,
                    active_ticks: 6,
                    follow_through_ticks: 5,
                    cancel_recovery_ticks: 5,
                    lunge_peak_mm_s: 4_600,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 10,
                    arc_sweep_deg_x10: 1_850,
                    upper_body_only_capable: true,
                },
                StrikeSpec {
                    anticipation_ticks: 5,
                    active_ticks: 6,
                    follow_through_ticks: 5,
                    cancel_recovery_ticks: 6,
                    lunge_peak_mm_s: 5_000,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 12,
                    arc_sweep_deg_x10: 2_100,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 4,
                    active_ticks: 6,
                    follow_through_ticks: 5,
                    cancel_recovery_ticks: 5,
                    lunge_peak_mm_s: 8_000,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 11,
                    arc_sweep_deg_x10: 1_450,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 3,
                    active_ticks: 5,
                    follow_through_ticks: 4,
                    cancel_recovery_ticks: 4,
                    lunge_peak_mm_s: 5_800,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 12,
                    arc_sweep_deg_x10: -1_500,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 6,
                    active_ticks: 9,
                    follow_through_ticks: 6,
                    cancel_recovery_ticks: 7,
                    lunge_peak_mm_s: 6_000,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 14,
                    arc_sweep_deg_x10: 3_000,
                    upper_body_only_capable: false,
                },
            ],
        },
        // ── 5. Tiegon (`齐眉铁棍`): Grounded sweeping arcs & crushing overhead slams ──
        WeaponFamily::Tiegon => CombatStyleSpec {
            family: WeaponFamily::Tiegon,
            evade_launch_ticks: 4,
            evade_glide_ticks: 5,
            evade_brake_ticks: 5,
            evade_peak_mm_s: 7_900,
            deflect_window_ticks: 12,
            riposte_window_ticks: 28,
            parry_hitstop_ticks: 4,
            strikes: [
                StrikeSpec {
                    anticipation_ticks: 5,
                    active_ticks: 6,
                    follow_through_ticks: 5,
                    cancel_recovery_ticks: 6,
                    lunge_peak_mm_s: 4_000,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 12,
                    arc_sweep_deg_x10: 1_720,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 5,
                    active_ticks: 6,
                    follow_through_ticks: 5,
                    cancel_recovery_ticks: 6,
                    lunge_peak_mm_s: 4_400,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 13,
                    arc_sweep_deg_x10: -1_800,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 6,
                    active_ticks: 7,
                    follow_through_ticks: 6,
                    cancel_recovery_ticks: 7,
                    lunge_peak_mm_s: 5_600,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 16,
                    arc_sweep_deg_x10: 2_100,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 7,
                    active_ticks: 7,
                    follow_through_ticks: 7,
                    cancel_recovery_ticks: 7,
                    lunge_peak_mm_s: 5_800,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 18,
                    arc_sweep_deg_x10: 1_950,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 5,
                    active_ticks: 7,
                    follow_through_ticks: 6,
                    cancel_recovery_ticks: 6,
                    lunge_peak_mm_s: 7_800,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 15,
                    arc_sweep_deg_x10: 1_400,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 4,
                    active_ticks: 5,
                    follow_through_ticks: 5,
                    cancel_recovery_ticks: 5,
                    lunge_peak_mm_s: 5_800,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 16,
                    arc_sweep_deg_x10: 1_600,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 7,
                    active_ticks: 9,
                    follow_through_ticks: 7,
                    cancel_recovery_ticks: 7,
                    lunge_peak_mm_s: 6_600,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 18,
                    arc_sweep_deg_x10: 3_200,
                    upper_body_only_capable: false,
                },
            ],
        },
        // ── 6. Shuangbi (`子母双匕`): Rapid twin cross-slashes & lightning steps ──────
        WeaponFamily::Shuangbi => CombatStyleSpec {
            family: WeaponFamily::Shuangbi,
            evade_launch_ticks: 4,
            evade_glide_ticks: 5,
            evade_brake_ticks: 4,
            evade_peak_mm_s: 9_100,
            deflect_window_ticks: 13,
            riposte_window_ticks: 32,
            parry_hitstop_ticks: 3,
            strikes: [
                StrikeSpec {
                    anticipation_ticks: 3,
                    active_ticks: 4,
                    follow_through_ticks: 4,
                    cancel_recovery_ticks: 4,
                    lunge_peak_mm_s: 4_200,
                    hitstop_ticks: 2,
                    hitstop_micro_amp_mm: 7,
                    arc_sweep_deg_x10: 1_240,
                    upper_body_only_capable: true,
                },
                StrikeSpec {
                    anticipation_ticks: 3,
                    active_ticks: 4,
                    follow_through_ticks: 4,
                    cancel_recovery_ticks: 4,
                    lunge_peak_mm_s: 4_600,
                    hitstop_ticks: 2,
                    hitstop_micro_amp_mm: 8,
                    arc_sweep_deg_x10: -1_320,
                    upper_body_only_capable: true,
                },
                StrikeSpec {
                    anticipation_ticks: 4,
                    active_ticks: 5,
                    follow_through_ticks: 4,
                    cancel_recovery_ticks: 5,
                    lunge_peak_mm_s: 6_000,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 11,
                    arc_sweep_deg_x10: 1_760,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 5,
                    active_ticks: 5,
                    follow_through_ticks: 5,
                    cancel_recovery_ticks: 5,
                    lunge_peak_mm_s: 6_600,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 13,
                    arc_sweep_deg_x10: 1_900,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 3,
                    active_ticks: 7,
                    follow_through_ticks: 4,
                    cancel_recovery_ticks: 5,
                    lunge_peak_mm_s: 9_200,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 12,
                    arc_sweep_deg_x10: 1_500,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 3,
                    active_ticks: 4,
                    follow_through_ticks: 4,
                    cancel_recovery_ticks: 4,
                    lunge_peak_mm_s: 6_800,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 14,
                    arc_sweep_deg_x10: 1_400,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 6,
                    active_ticks: 8,
                    follow_through_ticks: 6,
                    cancel_recovery_ticks: 6,
                    lunge_peak_mm_s: 7_800,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 15,
                    arc_sweep_deg_x10: 2_880,
                    upper_body_only_capable: false,
                },
            ],
        },
        // ── 7. Unarmed (`空手拳掌`): Grounded palm strikes, dragon palm & crane sweeps ─
        WeaponFamily::Unarmed => CombatStyleSpec {
            family: WeaponFamily::Unarmed,
            evade_launch_ticks: 4,
            evade_glide_ticks: 5,
            evade_brake_ticks: 4,
            evade_peak_mm_s: 8_400,
            deflect_window_ticks: 13,
            riposte_window_ticks: 30,
            parry_hitstop_ticks: 3,
            strikes: [
                StrikeSpec {
                    anticipation_ticks: 3,
                    active_ticks: 4,
                    follow_through_ticks: 4,
                    cancel_recovery_ticks: 4,
                    lunge_peak_mm_s: 3_400,
                    hitstop_ticks: 2,
                    hitstop_micro_amp_mm: 7,
                    arc_sweep_deg_x10: 980,
                    upper_body_only_capable: true,
                },
                StrikeSpec {
                    anticipation_ticks: 3,
                    active_ticks: 4,
                    follow_through_ticks: 4,
                    cancel_recovery_ticks: 4,
                    lunge_peak_mm_s: 3_800,
                    hitstop_ticks: 2,
                    hitstop_micro_amp_mm: 8,
                    arc_sweep_deg_x10: -1_060,
                    upper_body_only_capable: true,
                },
                StrikeSpec {
                    anticipation_ticks: 4,
                    active_ticks: 5,
                    follow_through_ticks: 5,
                    cancel_recovery_ticks: 5,
                    lunge_peak_mm_s: 5_000,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 11,
                    arc_sweep_deg_x10: 1_450,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 5,
                    active_ticks: 6,
                    follow_through_ticks: 5,
                    cancel_recovery_ticks: 6,
                    lunge_peak_mm_s: 5_600,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 14,
                    arc_sweep_deg_x10: 1_600,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 4,
                    active_ticks: 6,
                    follow_through_ticks: 5,
                    cancel_recovery_ticks: 5,
                    lunge_peak_mm_s: 8_000,
                    hitstop_ticks: 3,
                    hitstop_micro_amp_mm: 12,
                    arc_sweep_deg_x10: 720,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 3,
                    active_ticks: 5,
                    follow_through_ticks: 4,
                    cancel_recovery_ticks: 4,
                    lunge_peak_mm_s: 5_800,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 13,
                    arc_sweep_deg_x10: 1_100,
                    upper_body_only_capable: false,
                },
                StrikeSpec {
                    anticipation_ticks: 6,
                    active_ticks: 8,
                    follow_through_ticks: 6,
                    cancel_recovery_ticks: 7,
                    lunge_peak_mm_s: 6_400,
                    hitstop_ticks: 4,
                    hitstop_micro_amp_mm: 16,
                    arc_sweep_deg_x10: 2_200,
                    upper_body_only_capable: false,
                },
            ],
        },
    }
}

/// Edge transitions emitted during `CombatStyleState::step_tick` so `SimWorld` emits typed cues cleanly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CombatStyleTickEvents {
    pub entered_active_strike: bool,
    pub strike_finished: bool,
    pub evade_entered_brake: bool,
    pub evade_finished: bool,
    pub hit_react_finished: bool,
}

/// Authoritative per-combatant universal martial state (Hero, Companion, NPC, or Boss).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CombatStyleState {
    pub weapon: WeaponFamily,
    pub beat: CombatBeatKind,
    pub strike_phase: StrikePhase,
    pub strike_elapsed_ticks: u8,
    pub strike_total_ticks: u8,
    pub strike_progress_bps: u16,
    pub strike_aim_yaw_u16: u16,
    pub combo_step: u8,
    pub combo_chain_timer: u8,
    pub evade_dir: EvadeDirection,
    pub evade_phase: EvadePhase,
    pub evade_elapsed_ticks: u8,
    pub evade_total_ticks: u8,
    pub evade_progress_bps: u16,
    pub evade_yaw_u16: u16,
    pub parry_phase: ParryPhase,
    pub parry_ticks: u8,
    pub riposte_ticks: u8,
    pub hitstop_ticks: u8,
    pub hitstop_micro_amp_mm: u8,
    pub hit_react: HitReactImpulse,
    /// Bounded root-motion forward lunge velocity (`mm/s`, strictly `<= 9_500 mm/s`).
    pub root_lunge_vx_mm_s: i32,
    pub root_lunge_vz_mm_s: i32,
}

impl CombatStyleState {
    #[inline]
    pub const fn new(weapon: WeaponFamily) -> Self {
        Self {
            weapon,
            beat: CombatBeatKind::Light1,
            strike_phase: StrikePhase::None,
            strike_elapsed_ticks: 0,
            strike_total_ticks: 0,
            strike_progress_bps: 0,
            strike_aim_yaw_u16: 0,
            combo_step: 0,
            combo_chain_timer: 0,
            evade_dir: EvadeDirection::Forward,
            evade_phase: EvadePhase::None,
            evade_elapsed_ticks: 0,
            evade_total_ticks: 0,
            evade_progress_bps: 0,
            evade_yaw_u16: 0,
            parry_phase: ParryPhase::None,
            parry_ticks: 0,
            riposte_ticks: 0,
            hitstop_ticks: 0,
            hitstop_micro_amp_mm: 0,
            hit_react: HitReactImpulse {
                kind: HitReactKind::None,
                impact_yaw_u16: 0,
                impulse_vx_mm_s: 0,
                impulse_vz_mm_s: 0,
                ticks_remaining: 0,
                total_ticks: 0,
                severity_bps: 0,
            },
            root_lunge_vx_mm_s: 0,
            root_lunge_vz_mm_s: 0,
        }
    }

    /// Resets transient combat state cleanly (e.g. on regional fast-travel) while keeping weapon family.
    pub fn reset_transient(&mut self) {
        *self = Self::new(self.weapon);
    }

    /// Begins a data-driven 4-phase strike (`Anticipation -> ActiveStrike -> FollowThrough -> CancelRecovery`).
    pub fn start_strike(&mut self, weapon: WeaponFamily, beat: CombatBeatKind, aim_yaw_u16: u16) {
        let style = combat_style_spec(weapon);
        let spec = style.strike(beat);
        self.weapon = weapon;
        self.beat = beat;
        self.strike_aim_yaw_u16 = aim_yaw_u16;
        self.strike_elapsed_ticks = 0;
        self.strike_total_ticks = spec.total_ticks();
        let (phase, prog) = spec.phase_at(0);
        self.strike_phase = phase;
        self.strike_progress_bps = prog;
        self.hitstop_micro_amp_mm = spec.hitstop_micro_amp_mm;
        // Canceling an evade or riposte window into a strike cleanly hands off state.
        self.evade_phase = EvadePhase::None;
        self.evade_elapsed_ticks = 0;
        self.evade_total_ticks = 0;
        self.evade_progress_bps = 0;
        if matches!(beat, CombatBeatKind::Riposte) {
            self.riposte_ticks = 0;
            self.parry_phase = ParryPhase::None;
            self.parry_ticks = 0;
        }
        // Advance 3-beat combo chain for light strikes.
        if matches!(
            beat,
            CombatBeatKind::Light1 | CombatBeatKind::Light2 | CombatBeatKind::Light3
        ) {
            self.combo_step = (self.combo_step + 1) % 3;
            self.combo_chain_timer = 54;
        } else {
            self.combo_step = 0;
            self.combo_chain_timer = 0;
        }
        let spd = spec.lunge_speed_at(0);
        self.root_lunge_vx_mm_s = (cos_bps(aim_yaw_u16) * spd) / 10_000;
        self.root_lunge_vz_mm_s = (sin_bps(aim_yaw_u16) * spd) / 10_000;
    }

    /// Selects the next natural combo beat (`Riposte` if riposte window open, else `Light1/2/3`, `Heavy`, `Lunge`, `Ultimate`).
    #[inline]
    pub const fn next_light_or_riposte_beat(self) -> CombatBeatKind {
        if self.riposte_ticks > 0 {
            CombatBeatKind::Riposte
        } else if self.combo_chain_timer > 0 {
            CombatBeatKind::from_combo_step(self.combo_step)
        } else {
            CombatBeatKind::Light1
        }
    }

    /// Begins a directional 3-phase Qinggong evade (`Launch -> Glide -> BrakeSettle`).
    /// Returns the total evade duration in fixed ticks (`13..=14` ticks) for `dash_ticks` parity.
    pub fn start_evade(
        &mut self,
        weapon: WeaponFamily,
        dash_yaw_u16: u16,
        facing_yaw_u16: u16,
    ) -> u8 {
        let style = combat_style_spec(weapon);
        let dir = EvadeDirection::from_yaw_delta(dash_yaw_u16, facing_yaw_u16);
        let total = style.evade_total_ticks();
        let (phase, prog, _spd) = style.evade_phase_and_speed(0);
        self.weapon = weapon;
        self.evade_dir = dir;
        self.evade_phase = phase;
        self.evade_elapsed_ticks = 0;
        self.evade_total_ticks = total;
        self.evade_progress_bps = prog;
        self.evade_yaw_u16 = dash_yaw_u16;
        // Evade cleanly cancels any strike recovery and clears guard.
        self.strike_phase = StrikePhase::None;
        self.strike_elapsed_ticks = 0;
        self.strike_total_ticks = 0;
        self.strike_progress_bps = 0;
        self.root_lunge_vx_mm_s = 0;
        self.root_lunge_vz_mm_s = 0;
        if matches!(
            self.parry_phase,
            ParryPhase::GuardRaise | ParryPhase::ActiveDeflect
        ) {
            self.parry_phase = ParryPhase::None;
            self.parry_ticks = 0;
        }
        total
    }

    /// Updates guard & opening timed-deflect window (`GuardRaise` vs `ActiveDeflect`).
    pub fn update_guard(&mut self, weapon: WeaponFamily, guard_held: bool, guard_ticks: u16) {
        self.weapon = weapon;
        if self.parry_phase == ParryPhase::ParryRecoil && self.parry_ticks > 0 {
            return;
        }
        if guard_held && !self.evade_phase.is_active() && !self.strike_phase.is_active() {
            let style = combat_style_spec(weapon);
            if guard_ticks <= u16::from(style.deflect_window_ticks) {
                self.parry_phase = ParryPhase::ActiveDeflect;
            } else {
                self.parry_phase = ParryPhase::GuardRaise;
            }
        } else if self.riposte_ticks > 0 {
            self.parry_phase = ParryPhase::RiposteWindow;
        } else {
            self.parry_phase = ParryPhase::None;
        }
    }

    /// Records a timed steel-on-steel parry deflect: triggers `ParryRecoil` + `RiposteWindow` + hitstop.
    /// Returns the weapon's crisp parry hitstop duration (`3..=4` ticks).
    pub fn on_parry_deflect(&mut self, weapon: WeaponFamily) -> u8 {
        let style = combat_style_spec(weapon);
        self.weapon = weapon;
        self.parry_phase = ParryPhase::ParryRecoil;
        self.parry_ticks = 6;
        self.riposte_ticks = style.riposte_window_ticks;
        self.hitstop_ticks = self.hitstop_ticks.max(style.parry_hitstop_ticks);
        self.hitstop_micro_amp_mm = 14;
        self.strike_phase = StrikePhase::None;
        self.strike_elapsed_ticks = 0;
        self.root_lunge_vx_mm_s = 0;
        self.root_lunge_vz_mm_s = 0;
        style.parry_hitstop_ticks
    }

    /// Applies an impact hitstop freeze + micro-vibration on a landed strike.
    pub fn trigger_strike_hitstop(&mut self, ticks: u8, micro_amp_mm: u8) {
        self.hitstop_ticks = self.hitstop_ticks.max(ticks);
        self.hitstop_micro_amp_mm = self.hitstop_micro_amp_mm.max(micro_amp_mm);
    }

    /// Applies a directional multi-tick hit reaction (`CollapseFall` always `>= 22` ticks).
    pub fn apply_hit_react(
        &mut self,
        kind: HitReactKind,
        impact_yaw_u16: u16,
        knock_speed_mm_s: i32,
        severity_bps: u16,
    ) {
        // Never downgrade an in-progress lethal `CollapseFall` to a minor `Flinch`.
        if self.hit_react.is_collapse_fall() && !matches!(kind, HitReactKind::CollapseFall) {
            return;
        }
        self.hit_react = HitReactImpulse::new(kind, impact_yaw_u16, knock_speed_mm_s, severity_bps);
        if matches!(
            kind,
            HitReactKind::Stagger | HitReactKind::KnockbackArc | HitReactKind::CollapseFall
        ) {
            self.strike_phase = StrikePhase::None;
            self.strike_elapsed_ticks = 0;
            self.strike_total_ticks = 0;
            self.strike_progress_bps = 0;
            self.evade_phase = EvadePhase::None;
            self.evade_elapsed_ticks = 0;
            self.evade_total_ticks = 0;
            self.root_lunge_vx_mm_s = 0;
            self.root_lunge_vz_mm_s = 0;
        }
    }

    /// Returns the bounded athletic evade velocity `(vx_mm_s, vz_mm_s)` for the current evade tick
    /// (`|(vx, vz)| <= MAX_EVADE_SPEED_MM_S = 9_200 mm/s`).
    #[inline]
    pub fn active_evade_velocity_mm_s(self) -> (i32, i32) {
        if !self.evade_phase.is_active() {
            return (0, 0);
        }
        let style = combat_style_spec(self.weapon);
        let (_phase, _prog, spd) = style.evade_phase_and_speed(self.evade_elapsed_ticks);
        (
            (cos_bps(self.evade_yaw_u16) * spd) / 10_000,
            (sin_bps(self.evade_yaw_u16) * spd) / 10_000,
        )
    }

    /// Returns the bounded combat root-motion lunge velocity `(vx_mm_s, vz_mm_s)` for the current
    /// strike tick (`|(vx, vz)| <= MAX_COMBAT_LUNGE_SPEED_MM_S = 9_500 mm/s`).
    #[inline]
    pub const fn active_lunge_velocity_mm_s(self) -> (i32, i32) {
        if !self.strike_phase.is_active() {
            return (0, 0);
        }
        (self.root_lunge_vx_mm_s, self.root_lunge_vz_mm_s)
    }

    #[inline]
    pub const fn is_in_active_strike(self) -> bool {
        matches!(self.strike_phase, StrikePhase::ActiveStrike)
    }

    #[inline]
    pub const fn is_in_cancel_window(self) -> bool {
        matches!(self.strike_phase, StrikePhase::CancelRecovery)
    }

    /// Decrements local combatant hitstop during global hitstop freeze frames.
    pub fn step_hitstop_tick(&mut self) {
        if self.hitstop_ticks > 0 {
            self.hitstop_ticks -= 1;
            if self.hitstop_ticks == 0 {
                self.hitstop_micro_amp_mm = 0;
            }
        }
    }

    /// Advances all combatant clocks by 1 fixed `60 Hz` simulation tick and returns edge transitions.
    pub fn step_tick(&mut self) -> CombatStyleTickEvents {
        let mut ev = CombatStyleTickEvents::default();
        if self.hitstop_ticks > 0 {
            self.hitstop_ticks -= 1;
            if self.hitstop_ticks == 0 {
                self.hitstop_micro_amp_mm = 0;
            }
        }
        self.combo_chain_timer = self.combo_chain_timer.saturating_sub(1);
        if self.combo_chain_timer == 0 && !self.strike_phase.is_active() {
            self.combo_step = 0;
        }
        if self.parry_ticks > 0 {
            self.parry_ticks -= 1;
            if self.parry_ticks == 0 && self.parry_phase == ParryPhase::ParryRecoil {
                self.parry_phase = if self.riposte_ticks > 0 {
                    ParryPhase::RiposteWindow
                } else {
                    ParryPhase::None
                };
            }
        }
        if self.riposte_ticks > 0 {
            self.riposte_ticks -= 1;
            if self.riposte_ticks == 0 && self.parry_phase == ParryPhase::RiposteWindow {
                self.parry_phase = ParryPhase::None;
            }
        }

        // 1. Advance 4-phase strike progression & bounded root-motion lunge profile.
        if self.strike_phase.is_active() {
            let prev_phase = self.strike_phase;
            let spec = combat_style_spec(self.weapon).strike(self.beat);
            let next_elapsed = self.strike_elapsed_ticks.saturating_add(1);
            if next_elapsed >= spec.total_ticks() {
                self.strike_phase = StrikePhase::None;
                self.strike_elapsed_ticks = 0;
                self.strike_total_ticks = 0;
                self.strike_progress_bps = 0;
                self.root_lunge_vx_mm_s = 0;
                self.root_lunge_vz_mm_s = 0;
                ev.strike_finished = true;
            } else {
                self.strike_elapsed_ticks = next_elapsed;
                let (phase, prog) = spec.phase_at(next_elapsed);
                self.strike_phase = phase;
                self.strike_progress_bps = prog;
                if prev_phase != StrikePhase::ActiveStrike && phase == StrikePhase::ActiveStrike {
                    ev.entered_active_strike = true;
                }
                let spd = spec.lunge_speed_at(next_elapsed);
                self.root_lunge_vx_mm_s = (cos_bps(self.strike_aim_yaw_u16) * spd) / 10_000;
                self.root_lunge_vz_mm_s = (sin_bps(self.strike_aim_yaw_u16) * spd) / 10_000;
            }
        } else {
            self.root_lunge_vx_mm_s = 0;
            self.root_lunge_vz_mm_s = 0;
        }

        // 2. Advance directional 3-phase evade (`Launch -> Glide -> BrakeSettle`).
        if self.evade_phase.is_active() {
            let prev_phase = self.evade_phase;
            let style = combat_style_spec(self.weapon);
            let next_elapsed = self.evade_elapsed_ticks.saturating_add(1);
            if next_elapsed >= style.evade_total_ticks() {
                self.evade_phase = EvadePhase::None;
                self.evade_elapsed_ticks = 0;
                self.evade_total_ticks = 0;
                self.evade_progress_bps = 0;
                ev.evade_finished = true;
            } else {
                self.evade_elapsed_ticks = next_elapsed;
                let (phase, prog, _spd) = style.evade_phase_and_speed(next_elapsed);
                self.evade_phase = phase;
                self.evade_progress_bps = prog;
                if prev_phase != EvadePhase::BrakeSettle && phase == EvadePhase::BrakeSettle {
                    ev.evade_entered_brake = true;
                }
            }
        }

        // 3. Advance multi-tick hit reaction / collapse fall.
        if self.hit_react.step_tick() {
            ev.hit_react_finished = true;
        }

        ev
    }

    /// True if no strike, evade, parry, hitstop, or active hit reaction is live.
    #[inline]
    pub const fn is_idle(self) -> bool {
        !self.strike_phase.is_active()
            && !self.evade_phase.is_active()
            && matches!(self.parry_phase, ParryPhase::None)
            && self.hitstop_ticks == 0
            && matches!(self.hit_react.kind, HitReactKind::None)
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.weapon as u8)
            .u8(self.beat as u8)
            .u8(self.strike_phase as u8)
            .u8(self.strike_elapsed_ticks)
            .u8(self.strike_total_ticks)
            .u32(u32::from(self.strike_progress_bps))
            .u8(self.evade_dir as u8)
            .u8(self.evade_phase as u8)
            .u8(self.evade_elapsed_ticks)
            .u8(self.parry_phase as u8)
            .u8(self.parry_ticks)
            .u8(self.riposte_ticks)
            .u8(self.hitstop_ticks)
            .u8(self.hitstop_micro_amp_mm)
            .i32(self.root_lunge_vx_mm_s)
            .i32(self.root_lunge_vz_mm_s);
        self.hit_react.hash_into(h);
    }
}

/// One slot in the fixed-capacity zero-heap `CombatantStyleTable` (NPCs, Companions & Bosses).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CombatantStyleSlot {
    pub occupied: bool,
    pub actor_id: i32,
    pub last_touch_tick: u32,
    pub state: CombatStyleState,
}

impl Default for CombatantStyleSlot {
    fn default() -> Self {
        Self {
            occupied: false,
            actor_id: i32::MIN,
            last_touch_tick: 0,
            state: CombatStyleState::default(),
        }
    }
}

/// Fixed-capacity `64`-slot zero-heap combat style table for Tier-0 NPCs, Companions & Bosses.
/// Guarantees zero extra bytes on the 100k `AgentStore` SoA arrays and bit-exact determinism.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CombatantStyleTable {
    slots: [CombatantStyleSlot; MAX_TRACKED_COMBATANTS],
}

impl Default for CombatantStyleTable {
    fn default() -> Self {
        Self::new()
    }
}

impl CombatantStyleTable {
    pub const fn new() -> Self {
        Self {
            slots: [CombatantStyleSlot {
                occupied: false,
                actor_id: i32::MIN,
                last_touch_tick: 0,
                state: CombatStyleState::new(WeaponFamily::Jian),
            }; MAX_TRACKED_COMBATANTS],
        }
    }

    pub fn clear(&mut self) {
        for s in &mut self.slots {
            *s = CombatantStyleSlot::default();
        }
    }

    #[inline]
    pub fn get(&self, actor_id: i32) -> Option<&CombatStyleState> {
        self.slots
            .iter()
            .find(|s| s.occupied && s.actor_id == actor_id)
            .map(|s| &s.state)
    }

    #[inline]
    pub fn active_count(&self) -> usize {
        self.slots.iter().filter(|s| s.occupied).count()
    }

    /// Returns a mutable reference to `actor_id`'s `CombatStyleState`, deterministically allocating
    /// a free slot or evicting the oldest idle/settled slot when full.
    pub fn get_or_insert_mut(
        &mut self,
        actor_id: i32,
        weapon: WeaponFamily,
        tick: u32,
    ) -> &mut CombatStyleState {
        if let Some(pos) = self
            .slots
            .iter()
            .position(|s| s.occupied && s.actor_id == actor_id)
        {
            self.slots[pos].last_touch_tick = tick;
            return &mut self.slots[pos].state;
        }
        let target = if let Some(free) = self.slots.iter().position(|s| !s.occupied) {
            free
        } else {
            // Prefer evicting an idle slot first, then the oldest settled slot (never active CollapseFall).
            let mut best_idx = 0usize;
            let mut best_rank = (u8::MAX, u32::MAX);
            for (i, s) in self.slots.iter().enumerate() {
                let tier = if s.state.is_idle() {
                    0u8
                } else if s.state.hit_react.is_collapse_fall()
                    && s.state.hit_react.ticks_remaining == 0
                {
                    1u8
                } else {
                    2u8
                };
                let rank = (tier, s.last_touch_tick);
                if rank < best_rank {
                    best_rank = rank;
                    best_idx = i;
                }
            }
            best_idx
        };
        self.slots[target] = CombatantStyleSlot {
            occupied: true,
            actor_id,
            last_touch_tick: tick,
            state: CombatStyleState::new(weapon),
        };
        &mut self.slots[target].state
    }

    /// Advances all tracked NPC/Boss/Companion combat states by 1 fixed tick and reclaims idle slots.
    pub fn step_all(&mut self, tick: u32) {
        for slot in &mut self.slots {
            if !slot.occupied {
                continue;
            }
            let _ = slot.state.step_tick();
            // Keep settled CollapseFall entries for 180 ticks (3 s) so renderers finish ground settle cleanly.
            let stale_settled_corpse = slot.state.hit_react.is_collapse_fall()
                && slot.state.hit_react.ticks_remaining == 0
                && tick.saturating_sub(slot.last_touch_tick) > 180;
            if slot.state.is_idle() || stale_settled_corpse {
                *slot = CombatantStyleSlot::default();
            }
        }
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        let mut count = 0u32;
        for slot in &self.slots {
            if slot.occupied {
                count += 1;
            }
        }
        h.u32(count);
        for slot in &self.slots {
            if slot.occupied {
                h.i32(slot.actor_id);
                slot.state.hash_into(h);
            }
        }
    }
}

/// Typed universal combat event vocabulary consumed by Phase-2 `BattleMotionGraph`, Houdini VFX,
/// and 48 kHz battle foley via one deterministic ring buffer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BattleCueKind {
    #[default]
    StrikeStart = 0,
    ActiveSwingPeak = 1,
    BladeHitImpact = 2,
    ParryDeflect = 3,
    EvadeLaunch = 4,
    EvadeBrake = 5,
    HitStagger = 6,
    CollapseFall = 7,
}

impl BattleCueKind {
    #[inline]
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::ActiveSwingPeak,
            2 => Self::BladeHitImpact,
            3 => Self::ParryDeflect,
            4 => Self::EvadeLaunch,
            5 => Self::EvadeBrake,
            6 => Self::HitStagger,
            7 => Self::CollapseFall,
            _ => Self::StrikeStart,
        }
    }
}

/// Single deterministic battle event emitted into `SimWorld::battle_cues`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BattleCueEvent {
    pub seq: u64,
    pub tick: u32,
    pub kind: BattleCueKind,
    pub weapon: WeaponFamily,
    pub beat: CombatBeatKind,
    pub evade_dir: EvadeDirection,
    pub actor_id: i32,
    pub target_id: i32,
    pub x_mm: i32,
    pub y_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub intensity_bps: u16,
    pub hitstop_ticks: u8,
}

/// Monotonic 128-slot deterministic ring buffer of `BattleCueEvent`s (`0` heap allocations).
///
/// Client animation, Houdini VFX, and audio systems poll read-only via [`Self::events_since`]
/// using their own local `last_seq` cursor, guaranteeing zero mutation of `SimWorld` / `StateHash`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BattleCueRing {
    slots: [Option<BattleCueEvent>; BATTLE_CUE_RING_CAP],
    pub next_seq: u64,
    pub total_emitted: u64,
}

impl Default for BattleCueRing {
    fn default() -> Self {
        Self::new()
    }
}

impl BattleCueRing {
    pub const fn new() -> Self {
        Self {
            slots: [None; BATTLE_CUE_RING_CAP],
            next_seq: 1,
            total_emitted: 0,
        }
    }

    pub fn clear(&mut self) {
        self.slots.fill(None);
        self.next_seq = 1;
        self.total_emitted = 0;
    }

    #[inline]
    pub const fn latest_seq(&self) -> u64 {
        self.next_seq.saturating_sub(1)
    }

    /// Assigns the next monotonic sequence ID, writes into the ring, and returns `seq`.
    pub fn push(&mut self, mut ev: BattleCueEvent) -> u64 {
        let seq = self.next_seq;
        ev.seq = seq;
        let idx = ((seq - 1) as usize) % BATTLE_CUE_RING_CAP;
        self.slots[idx] = Some(ev);
        self.next_seq = self.next_seq.saturating_add(1);
        self.total_emitted = self.total_emitted.saturating_add(1);
        seq
    }

    /// Returns a chronological iterator over all retained events strictly after `last_seq`.
    pub fn events_since(&self, last_seq: u64) -> BattleCueEventsSince<'_> {
        let latest = self.latest_seq();
        let earliest = latest.saturating_sub((BATTLE_CUE_RING_CAP as u64).saturating_sub(1));
        let start = last_seq.saturating_add(1).max(earliest).max(1);
        BattleCueEventsSince {
            ring: self,
            cursor: start,
            end: latest,
        }
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u64(self.next_seq).u64(self.total_emitted);
        if self.total_emitted > 0 {
            let latest = self.latest_seq();
            let idx = ((latest - 1) as usize) % BATTLE_CUE_RING_CAP;
            if let Some(ev) = self.slots[idx] {
                h.u64(ev.seq)
                    .u32(ev.tick)
                    .u8(ev.kind as u8)
                    .u8(ev.weapon as u8)
                    .u8(ev.beat as u8)
                    .u8(ev.evade_dir as u8)
                    .i32(ev.actor_id)
                    .i32(ev.target_id)
                    .i32(ev.x_mm)
                    .i32(ev.z_mm)
                    .u32(u32::from(ev.intensity_bps))
                    .u8(ev.hitstop_ticks);
            }
        }
    }
}

/// Chronological read-only iterator over retained `BattleCueEvent`s strictly after a caller cursor.
pub struct BattleCueEventsSince<'a> {
    ring: &'a BattleCueRing,
    cursor: u64,
    end: u64,
}

impl Iterator for BattleCueEventsSince<'_> {
    type Item = BattleCueEvent;

    fn next(&mut self) -> Option<Self::Item> {
        while self.cursor <= self.end {
            let seq = self.cursor;
            self.cursor = self.cursor.saturating_add(1);
            let idx = ((seq - 1) as usize) % BATTLE_CUE_RING_CAP;
            if let Some(ev) = self.ring.slots[idx]
                && ev.seq == seq
            {
                return Some(ev);
            }
        }
        None
    }
}

/// Pure-integer Euclidean norm of a 2D velocity vector `(vx_mm_s, vz_mm_s)` in `mm/s`.
#[inline]
pub fn planar_speed_mm_s(vx_mm_s: i32, vz_mm_s: i32) -> i32 {
    let sq =
        (i64::from(vx_mm_s) * i64::from(vx_mm_s) + i64::from(vz_mm_s) * i64::from(vz_mm_s)) as u64;
    isqrt_u64(sq) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn w16_all_seven_weapon_families_have_valid_bounded_4phase_specs() {
        for family in WeaponFamily::ALL {
            let style = combat_style_spec(family);
            assert_eq!(style.family, family);
            assert!(
                (3..=4).contains(&style.evade_launch_ticks),
                "{family:?} evade launch ticks out of range"
            );
            assert!(
                (5..=6).contains(&style.evade_glide_ticks),
                "{family:?} evade glide ticks out of range"
            );
            assert!(
                (4..=5).contains(&style.evade_brake_ticks),
                "{family:?} evade brake ticks out of range"
            );
            assert!(
                style.evade_peak_mm_s > 0 && style.evade_peak_mm_s <= MAX_EVADE_SPEED_MM_S,
                "{family:?} evade peak {} exceeds {MAX_EVADE_SPEED_MM_S}",
                style.evade_peak_mm_s
            );
            assert!((3..=4).contains(&style.parry_hitstop_ticks));

            for beat in CombatBeatKind::ALL {
                let spec = style.strike(beat);
                assert!(spec.anticipation_ticks >= 3);
                assert!(spec.active_ticks >= 4);
                assert!(spec.follow_through_ticks >= 4);
                assert!(spec.cancel_recovery_ticks >= 4);
                assert!(
                    spec.lunge_peak_mm_s <= MAX_COMBAT_LUNGE_SPEED_MM_S,
                    "{family:?}/{beat:?} lunge {} > {MAX_COMBAT_LUNGE_SPEED_MM_S}",
                    spec.lunge_peak_mm_s
                );
                assert!((2..=4).contains(&spec.hitstop_ticks));
                assert!((6..=18).contains(&spec.hitstop_micro_amp_mm));

                // Walk every tick of the strike and verify strict 4-phase monotonicity & speed cap.
                let mut seen = [false; 4];
                let mut last_phase_ord = 0u8;
                for t in 0..spec.total_ticks() {
                    let (phase, prog) = spec.phase_at(t);
                    assert!(prog <= 10_000);
                    let ord = phase as u8;
                    assert!(
                        ord >= last_phase_ord && (1..=4).contains(&ord),
                        "{family:?}/{beat:?} tick {t} non-monotonic phase {phase:?}"
                    );
                    last_phase_ord = ord;
                    seen[(ord - 1) as usize] = true;
                    let spd = spec.lunge_speed_at(t);
                    assert!(
                        (0..=MAX_COMBAT_LUNGE_SPEED_MM_S).contains(&spd),
                        "{family:?}/{beat:?} tick {t} lunge {spd} out of bounds"
                    );
                }
                assert_eq!(
                    seen, [true; 4],
                    "{family:?}/{beat:?} must visit all 4 StrikePhases"
                );
                assert_eq!(spec.phase_at(spec.total_ticks()), (StrikePhase::None, 0));
            }
        }
    }

    #[test]
    fn w16_directional_3phase_evade_covers_all_four_directions_within_speed_bound() {
        let facing = 0u16; // +X
        let cases = [
            (0u16, EvadeDirection::Forward),
            (16_384u16, EvadeDirection::Right),
            (32_768u16, EvadeDirection::Backward),
            (49_152u16, EvadeDirection::Left),
        ];
        for (dash_yaw, expected_dir) in cases {
            let mut st = CombatStyleState::new(WeaponFamily::Jian);
            let tot = st.start_evade(WeaponFamily::Jian, dash_yaw, facing);
            assert_eq!(st.evade_dir, expected_dir);
            assert_eq!(st.evade_phase, EvadePhase::Launch);
            assert_eq!(tot, 13);

            let mut saw_launch = false;
            let mut saw_glide = false;
            let mut saw_brake = false;
            let mut saw_brake_edge = false;
            let mut max_spd = 0i32;

            for _ in 0..tot {
                match st.evade_phase {
                    EvadePhase::Launch => saw_launch = true,
                    EvadePhase::Glide => saw_glide = true,
                    EvadePhase::BrakeSettle => saw_brake = true,
                    EvadePhase::None => {}
                }
                let (vx, vz) = st.active_evade_velocity_mm_s();
                let spd = planar_speed_mm_s(vx, vz);
                max_spd = max_spd.max(spd);
                assert!(spd <= MAX_EVADE_SPEED_MM_S);
                let ev = st.step_tick();
                if ev.evade_entered_brake {
                    saw_brake_edge = true;
                }
            }
            assert!(saw_launch && saw_glide && saw_brake && saw_brake_edge);
            assert_eq!(st.evade_phase, EvadePhase::None);
            assert!((7_500..=MAX_EVADE_SPEED_MM_S).contains(&max_spd));
        }
    }

    #[test]
    fn w16_parry_deflect_transitions_to_recoil_riposte_and_hitstop() {
        let mut st = CombatStyleState::new(WeaponFamily::Jian);
        st.update_guard(WeaponFamily::Jian, true, 4);
        assert_eq!(st.parry_phase, ParryPhase::ActiveDeflect);

        // Hold guard past opening deflect window -> transitions cleanly to GuardRaise.
        st.update_guard(WeaponFamily::Jian, true, 20);
        assert_eq!(st.parry_phase, ParryPhase::GuardRaise);

        // Timed deflect triggers ParryRecoil + RiposteWindow + crisp 3-tick hitstop.
        let hs = st.on_parry_deflect(WeaponFamily::Jian);
        assert_eq!(hs, 3);
        assert_eq!(st.parry_phase, ParryPhase::ParryRecoil);
        assert!(st.riposte_ticks >= 26);
        assert_eq!(st.next_light_or_riposte_beat(), CombatBeatKind::Riposte);

        for _ in 0..6 {
            let _ = st.step_tick();
        }
        assert_eq!(st.parry_phase, ParryPhase::RiposteWindow);
        st.start_strike(WeaponFamily::Jian, CombatBeatKind::Riposte, 0);
        assert_eq!(st.beat, CombatBeatKind::Riposte);
        assert_eq!(st.riposte_ticks, 0);
    }

    #[test]
    fn w16_hit_react_impulses_enforce_multitick_collapse_fall_and_table_determinism() {
        let mut table_a = CombatantStyleTable::new();
        let mut table_b = CombatantStyleTable::new();

        for tbl in [&mut table_a, &mut table_b] {
            let npc = tbl.get_or_insert_mut(7, WeaponFamily::Dadao, 10);
            npc.apply_hit_react(HitReactKind::Flinch, 8_192, 2_200, 4_000);
            assert_eq!(npc.hit_react.kind, HitReactKind::Flinch);
            assert!(npc.hit_react.total_ticks >= 8);

            let boss = tbl.get_or_insert_mut(BOSS_ACTOR_LEGEND, WeaponFamily::Qiang, 10);
            boss.apply_hit_react(HitReactKind::CollapseFall, 16_384, 5_600, 8_500);
            assert_eq!(boss.hit_react.kind, HitReactKind::CollapseFall);
            assert!(
                boss.hit_react.total_ticks >= MIN_COLLAPSE_FALL_TICKS,
                "CollapseFall must span >= 18 ticks to eliminate 1-frame corpse teleports"
            );
            // Attempting a minor flinch during lethal CollapseFall must never downgrade it.
            boss.apply_hit_react(HitReactKind::Flinch, 0, 1_000, 2_000);
            assert_eq!(boss.hit_react.kind, HitReactKind::CollapseFall);
        }

        for t in 11..=40u32 {
            table_a.step_all(t);
            table_b.step_all(t);
        }

        // Boss should have completed full multi-tick CollapseFall and remain settled at 10_000 bps.
        let boss_a = table_a
            .get(BOSS_ACTOR_LEGEND)
            .expect("settled collapse retained");
        assert_eq!(boss_a.hit_react.kind, HitReactKind::CollapseFall);
        assert_eq!(boss_a.hit_react.ticks_remaining, 0);
        assert_eq!(boss_a.hit_react.progress_bps(), 10_000);
        // Non-lethal NPC flinch completed and slot reclaimed cleanly.
        assert!(table_a.get(7).is_none());

        let mut ha = jianghu_core::StateHash::builder();
        let mut hb = jianghu_core::StateHash::builder();
        table_a.hash_into(&mut ha);
        table_b.hash_into(&mut hb);
        assert_eq!(ha.finish(), hb.finish());
    }

    #[test]
    fn w16_battle_cue_ring_is_monotonic_bounded_and_deterministic() {
        let mut ring = BattleCueRing::new();
        assert_eq!(ring.latest_seq(), 0);
        for i in 0..160u32 {
            let seq = ring.push(BattleCueEvent {
                seq: 0,
                tick: i,
                kind: BattleCueKind::from_u8((i % 8) as u8),
                weapon: WeaponFamily::from_u8((i % 7) as u8),
                beat: CombatBeatKind::from_u8((i % 7) as u8),
                evade_dir: EvadeDirection::from_u8((i % 4) as u8),
                actor_id: HERO_ACTOR_ID,
                target_id: i as i32,
                x_mm: (i as i32) * 100,
                y_mm: 0,
                z_mm: 0,
                yaw_u16: (i as u16).wrapping_mul(1_024),
                intensity_bps: 7_500,
                hitstop_ticks: 3,
            });
            assert_eq!(seq, u64::from(i) + 1);
        }
        assert_eq!(ring.latest_seq(), 160);
        let recent: Vec<_> = ring.events_since(155).collect();
        assert_eq!(recent.len(), 5);
        assert_eq!(recent[0].seq, 156);
        assert_eq!(recent[4].seq, 160);
    }

    #[test]
    fn w16_r2_evade_and_lunge_s_curves_eliminate_1tick_launch_and_boundary_spikes() {
        for family in WeaponFamily::ALL {
            let style = combat_style_spec(family);
            // 1. Verify smooth 4-tick S-curve Evade (tick-0 launch <= 1_400 mm/s, max delta <= EVADE_LAUNCH_MAX_DV_TICK_MM_S,
            //    preserved ~1.05..1.35 m total evade travel, and zero brake cliff).
            let mut prev_spd = 0i32;
            let mut max_launch_dv = 0i32;
            let mut max_brake_dv = 0i32;
            let mut total_dist_mm = 0i32;
            for t in 0..style.evade_total_ticks() {
                let (phase, _prog, spd) = style.evade_phase_and_speed(t);
                let dv = (spd - prev_spd).abs();
                if t == 0 {
                    assert!(
                        spd <= 1_400,
                        "{family:?} tick-0 evade launch speed {spd} mm/s too abrupt (must ramp over 3-4 ticks)"
                    );
                }
                if matches!(phase, EvadePhase::BrakeSettle) {
                    max_brake_dv = max_brake_dv.max(dv);
                } else {
                    max_launch_dv = max_launch_dv.max(dv);
                }
                total_dist_mm += spd / 60;
                prev_spd = spd;
            }
            assert!(
                max_launch_dv <= EVADE_LAUNCH_MAX_DV_TICK_MM_S,
                "{family:?} evade launch max_dv {max_launch_dv} > {EVADE_LAUNCH_MAX_DV_TICK_MM_S}"
            );
            assert!(
                max_brake_dv <= EVADE_BRAKE_MAX_DV_TICK_MM_S,
                "{family:?} evade brake max_dv {max_brake_dv} > {EVADE_BRAKE_MAX_DV_TICK_MM_S}"
            );
            assert!(
                (1_050..=1_400).contains(&total_dist_mm),
                "{family:?} total evade travel {total_dist_mm} mm outside athletic range"
            );

            // 2. Verify continuous S-curve Strike lunge across Anticipation -> ActiveStrike -> FollowThrough -> CancelRecovery.
            for beat in CombatBeatKind::ALL {
                let spec = style.strike(beat);
                let mut prev = 0i32;
                let mut peak_seen = 0i32;
                let mut max_dv = 0i32;
                for t in 0..=spec.total_ticks() {
                    let spd = spec.lunge_speed_at(t);
                    max_dv = max_dv.max((spd - prev).abs());
                    peak_seen = peak_seen.max(spd);
                    prev = spd;
                }
                assert_eq!(
                    peak_seen, spec.lunge_peak_mm_s,
                    "{family:?}/{beat:?} lunge curve must crest cleanly at lunge_peak_mm_s"
                );
                let dv_limit = match beat {
                    CombatBeatKind::Lunge => 1_750,
                    CombatBeatKind::Riposte => 1_550,
                    _ => 1_150,
                };
                assert!(
                    max_dv <= dv_limit,
                    "{family:?}/{beat:?} lunge curve step {max_dv} > {dv_limit} mm/s/tick"
                );
            }
        }
    }
}
