//! Track 1 `R1` — Pure-Integer Physics-Informed Kinetic Damage Model, Forte-vs-Foible Bind
//! Leverage, Indoor Timber Pillar Wall-Clank Emergence, and DP2 Canonical `fold_group` Pipeline.
//!
//! Strictly **ZERO floats (`f32`/`f64`) and ZERO `.sqrt()`/transcendentals** anywhere in this
//! module! Every arithmetic path uses `i32`/`i64`/`i128` fixed-point basis points (`10_000 = 1.0`),
//! millimeters (`mm`), Q16 unit directions (`65_536 = 1.0`), and `jianghu_core::RngService`
//! (`RngStreamId::Battle`).
//!
//! Architectural contracts upheld:
//! - Closes Longmire's deferred damage model (`Pt.2`: CoP effective mass, `cos²θ` edge alignment
//!   vs flat-slap AVBD bounce + `+8 tick` recovery, chop / draw-cut shear / axial thrust,
//!   Forte-vs-Foible bind leverage `ρ_bind`, and Zone 2 crimson timber pillar wall-clank).
//! - Aligns 1:1 with `docs/design/DAMAGE_PIPELINE_V2_DESIGN.md`:
//!   - S5: flat subtract-before-divide `armor_pen_flat`: `mitig = (eff_def - pen).max(0)`
//!     (`mitig /= 2` for internal attacks; `pen = 0` is bit-identical to legacy).
//!   - S6: 4-group sequential canonical `fold_group` (`Resist -> Crit -> ConditionalDamage ->
//!     Vulnerability`) using checked `mul_bp_floor`, order-independent by construction.
//!   - S7: `variance -> SCALE -> pincer -> MIN_DAMAGE(1)`.
//!   - S9: `immune` gate -> shield absorb -> `hp_loss` / `overkill`.
//!   - §0.5 & §15.4: Pareto non-dominance & `>= 20 pp` counter-cell spread across 1v1 duel vs
//!     1v3 flank swarm.

#![allow(dead_code)]

use crate::arena::PocCompoundTechnique;
use crate::combat_physics::layer_a::{
    BPS_ONE, PI_MRAD, quat_from_yxz_mrad, quat_rotate_vec, segment_segment_closest_mm, vec_add,
    vec_dot_i64, vec_len_mm, vec_lerp_q16, vec_normalize_q16, vec_scale_div, vec_sub,
};
use jianghu_core::{RngService, RngStreamId, StateHash};

/// Canonical Song weapon archetypes modeled in Layer-A kinetic physics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum KineticWeaponKind {
    #[default]
    Jian = 0,
    Dadao = 1,
    Qiang = 2,
    Tiegon = 3,
    Tieshan = 4,
    Shuangbi = 5,
}

/// Pure-integer mechanical profile of a weapon's blade, Center of Percussion, and sweep envelope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeaponMechanicalProfile {
    pub kind: KineticWeaponKind,
    /// Blade / active striking length in millimeters.
    pub blade_len_mm: i32,
    /// Blade capsule collision radius in millimeters.
    pub blade_radius_mm: i32,
    /// Normalized Center of Percussion sweet-spot coordinate along blade (`0..=10_000 bps`).
    pub cop_sweet_s_bps: i32,
    /// Peak CoP effective-mass multiplier in basis points (`[12_000..=13_500]`).
    pub cop_peak_bps: i32,
    /// True for blunt polearms (`Tiegon`) whose normal momentum bypasses cutting edge alignment.
    pub is_blunt: bool,
    /// Characteristic horizontal swing arc half-span in milliradians (drives indoor wall clanks!).
    pub sweep_arc_mrad: i32,
    /// Base cycle duration in 60 Hz ticks for DPS comparisons.
    pub base_cycle_ticks: u16,
    /// Base flat armor penetration on axial thrusts (DP2 S5 subtract-before-divide).
    pub base_armor_pen_flat: i32,
    /// Base power feeding DP2 S5 (`raw = power + atk - mitig`).
    pub base_power: i32,
}

impl KineticWeaponKind {
    pub const fn profile(self) -> WeaponMechanicalProfile {
        match self {
            Self::Jian => WeaponMechanicalProfile {
                kind: self,
                blade_len_mm: 1_050,
                blade_radius_mm: 20,
                cop_sweet_s_bps: 7_200,
                cop_peak_bps: 13_500,
                is_blunt: false,
                sweep_arc_mrad: 1_080,
                base_cycle_ticks: 18,
                base_armor_pen_flat: 26,
                base_power: 120,
            },
            Self::Dadao => WeaponMechanicalProfile {
                kind: self,
                blade_len_mm: 1_260,
                blade_radius_mm: 28,
                cop_sweet_s_bps: 7_400,
                cop_peak_bps: 13_500,
                is_blunt: false,
                sweep_arc_mrad: 2_380,
                base_cycle_ticks: 24,
                base_armor_pen_flat: 12,
                base_power: 148,
            },
            Self::Qiang => WeaponMechanicalProfile {
                kind: self,
                blade_len_mm: 2_050,
                blade_radius_mm: 22,
                cop_sweet_s_bps: 8_200,
                cop_peak_bps: 13_200,
                is_blunt: false,
                sweep_arc_mrad: 720,
                base_cycle_ticks: 20,
                base_armor_pen_flat: 42,
                base_power: 128,
            },
            Self::Tiegon => WeaponMechanicalProfile {
                kind: self,
                blade_len_mm: 1_850,
                blade_radius_mm: 26,
                cop_sweet_s_bps: 7_600,
                cop_peak_bps: 13_000,
                is_blunt: true,
                sweep_arc_mrad: 2_020,
                base_cycle_ticks: 22,
                base_armor_pen_flat: 18,
                base_power: 136,
            },
            Self::Tieshan => WeaponMechanicalProfile {
                kind: self,
                blade_len_mm: 480,
                blade_radius_mm: 24,
                cop_sweet_s_bps: 6_800,
                cop_peak_bps: 12_400,
                is_blunt: false,
                sweep_arc_mrad: 920,
                base_cycle_ticks: 14,
                base_armor_pen_flat: 14,
                base_power: 96,
            },
            Self::Shuangbi => WeaponMechanicalProfile {
                kind: self,
                blade_len_mm: 520,
                blade_radius_mm: 16,
                cop_sweet_s_bps: 6_600,
                cop_peak_bps: 12_600,
                is_blunt: false,
                sweep_arc_mrad: 780,
                base_cycle_ticks: 13,
                base_armor_pen_flat: 30,
                base_power: 98,
            },
        }
    }
}

/// 3-zone target body capsule envelope (`sota_physics_anim.md §2.1`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum HitZone {
    Head = 0,
    #[default]
    Torso = 1,
    Limbs = 2,
}

impl HitZone {
    pub const fn dmg_mult_bps(self) -> i32 {
        match self {
            Self::Head => 13_500,
            Self::Torso => 10_000,
            Self::Limbs => 7_500,
        }
    }

    pub const fn posture_mult_bps(self) -> i32 {
        match self {
            Self::Head => 15_000,
            Self::Torso => 10_000,
            Self::Limbs => 8_500,
        }
    }
}

/// Resolved physical strike modality from blade velocity decomposition.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum AttackModality {
    #[default]
    CleanChop = 0,
    DrawShear = 1,
    AxialThrust = 2,
    FlatSlap = 3,
}

/// Exact Center of Percussion (CoP) effective-mass multiplier in basis points (`[5_500, 13_500]`).
///
/// Precomputed 2-piece quadratic integer curve peaking at `weapon.cop_sweet_s_bps` (`~7_200 bps`
/// for `Jian`):
/// - Forte near hilt (`s < 3_500`): lower cut velocity (`5_500..7_500`), higher structural backing
///   for binds & shoves.
/// - CoP Sweet Spot (`s ≈ 6_500..7_800`): `12_500..13_500 bps` (`1.25×–1.35×`), zero hand shock.
/// - Foible tip (`s > 8_500`): `8_000..9_800 bps`, fast shallow lacerations & thrusts.
pub const fn cop_mult_bps(weapon: KineticWeaponKind, s_bps: i32) -> i32 {
    let prof = weapon.profile();
    let s = if s_bps < 0 {
        0
    } else if s_bps > BPS_ONE {
        BPS_ONE
    } else {
        s_bps
    };
    let sweet = prof.cop_sweet_s_bps as i64;
    let peak = prof.cop_peak_bps as i64;
    let ds = (s as i64 - sweet).abs();
    let drop = if s <= prof.cop_sweet_s_bps {
        let span = if sweet > 1 { sweet } else { 1 };
        (7_700 * ds * ds) / (span * span)
    } else {
        let span = if BPS_ONE as i64 - sweet > 1 {
            BPS_ONE as i64 - sweet
        } else {
            1
        };
        (5_500 * ds * ds) / (span * span)
    };
    let val = peak - drop;
    if val < 5_500 {
        5_500
    } else if val > 13_500 {
        13_500
    } else {
        val as i32
    }
}

/// Pure-integer edge alignment metric `cos²θ ∈ [0, 10_000]` bps between cutting edge normal
/// `edge_dir_q16` and relative impact velocity `v_rel_mm_s`.
pub fn edge_alignment_bps(edge_dir_q16: [i32; 3], v_rel_mm_s: [i32; 3]) -> i32 {
    if vec_len_mm(v_rel_mm_s) <= 1 {
        return 0;
    }
    let v_hat = vec_normalize_q16(v_rel_mm_s);
    let cos_q16 = (vec_dot_i64(edge_dir_q16, v_hat) >> 16).max(0) as i128;
    (((cos_q16 * cos_q16) * (BPS_ONE as i128)) >> 32).clamp(0, BPS_ONE as i128) as i32
}

/// Physical impact inputs for `evaluate_kinetic_impact`.
#[derive(Clone, Copy, Debug)]
pub struct KineticImpactInput {
    pub weapon: KineticWeaponKind,
    /// Normalized blade impact point `0..=10_000 bps` (hilt -> tip).
    pub s_bps: i32,
    /// Unit blade tangent hilt->tip in Q16.
    pub blade_dir_q16: [i32; 3],
    /// Unit cutting-edge normal in Q16.
    pub edge_dir_q16: [i32; 3],
    /// Relative velocity `v_blade(s) - v_target` in `mm/s`.
    pub v_rel_mm_s: [i32; 3],
    /// Hit zone capsule struck (`Head`, `Torso`, `Limbs`).
    pub hit_zone: HitZone,
}

/// Pure-integer kinetic strike evaluation feeding DP2 (`S5/S6/S9`) and AVBD recoil.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KineticImpactEval {
    pub modality: AttackModality,
    pub cop_bps: i32,
    pub edge_align_bps: i32,
    pub is_flat_slap: bool,
    /// Bounded delta folded inside DP2 S6 `conditional_damage` group (`[-6_000, +6_000]`).
    pub kinetic_mod_bp: i32,
    /// Flat armor penetration fed into DP2 S5 (`mitig = max(eff_def - pen, 0)`).
    pub armor_pen_flat: i32,
    /// Physical AVBD rebound restitution in bps (`>= 4_000` on flat slap!).
    pub bounce_restitution_bps: i32,
    /// Recovery penalty in 60 Hz ticks (`+8` on flat slap!).
    pub recovery_penalty_ticks: u8,
    /// Posture break damage in bps (`0..=10_000`).
    pub posture_dmg_bps: i32,
    /// Rebound velocity impulse in `mm/s` applied to attacker weapon on bounce.
    pub bounce_impulse_mm_s: [i32; 3],
    /// Temporary defender limb-PD stiffness drop in bps (`3_000` = `-30%` on limb snipe).
    pub limb_pd_penalty_bps: i32,
}

/// Flat-slap threshold (`cos²θ < 4_500 bps` triggers AVBD bounce + `+8 tick` recovery).
pub const FLAT_SLAP_ALIGN_THRESHOLD_BPS: i32 = 4_500;
/// Flat-slap AVBD bounce restitution (`0.45` = `4_500 bps >= 4_000 bps` hard gate!).
pub const FLAT_SLAP_BOUNCE_RESTITUTION_BPS: i32 = 4_500;
/// Flat-slap recovery penalty (`+8` ticks at 60 Hz).
pub const FLAT_SLAP_RECOVERY_TICKS: u8 = 8;

/// Evaluates a physical blade impact in 100% pure integer math.
pub fn evaluate_kinetic_impact(inp: KineticImpactInput) -> KineticImpactEval {
    let prof = inp.weapon.profile();
    let cop_bps = cop_mult_bps(inp.weapon, inp.s_bps);
    let edge_align = if prof.is_blunt {
        BPS_ONE
    } else {
        edge_alignment_bps(inp.edge_dir_q16, inp.v_rel_mm_s)
    };

    let v_chop = ((vec_dot_i64(inp.v_rel_mm_s, inp.edge_dir_q16)) >> 16).max(0) as i32;
    let v_axial = ((vec_dot_i64(inp.v_rel_mm_s, inp.blade_dir_q16)) >> 16) as i32;
    let v_thrust = v_axial.max(0);
    let v_shear = v_axial.abs();
    let v_mag = vec_len_mm(inp.v_rel_mm_s);

    // Axial thrust takes priority when striking with the tip (`s >= 8_800`) along blade tangent!
    let is_thrust = !prof.is_blunt && inp.s_bps >= 8_800 && v_thrust >= v_chop && v_thrust >= 3_500;
    let is_flat_slap = !prof.is_blunt && !is_thrust && edge_align < FLAT_SLAP_ALIGN_THRESHOLD_BPS;

    let modality = if is_thrust {
        AttackModality::AxialThrust
    } else if is_flat_slap {
        AttackModality::FlatSlap
    } else if v_shear > v_chop && v_shear >= 2_500 {
        AttackModality::DrawShear
    } else {
        AttackModality::CleanChop
    };

    // Velocity energy factor centered around nominal 14 m/s (`14_000 mm/s` -> 10_000 bps).
    let speed_factor_bps =
        ((v_mag.clamp(2_000, 28_000) as i64 * BPS_ONE as i64) / 14_000).clamp(4_000, 14_500) as i32;

    let (kinetic_mod_bp, armor_pen_flat, bounce_restitution_bps, recovery_penalty_ticks) =
        match modality {
            AttackModality::FlatSlap => {
                // Flat slap collapses cutting damage to ~40-45% effective scale (-5_800 bp),
                // triggers AVBD bounce (`e = 0.45`) and `+8 tick` recovery penalty!
                (
                    -5_800,
                    0,
                    FLAT_SLAP_BOUNCE_RESTITUTION_BPS,
                    FLAT_SLAP_RECOVERY_TICKS,
                )
            }
            AttackModality::AxialThrust => {
                // High flat armor penetration feeding DP2 S5 subtract-before-divide!
                let pen = (prof.base_armor_pen_flat + v_thrust / 550).clamp(0, 90);
                let combined_bps = ((speed_factor_bps as i64 * inp.hit_zone.dmg_mult_bps() as i64)
                    / (BPS_ONE as i64)) as i32;
                let delta = (combined_bps - BPS_ONE).clamp(-4_000, 5_500);
                (delta, pen, 0, 0)
            }
            AttackModality::DrawShear => {
                // Sliding draw-cut out of a close bind: scales on CoP + shear velocity.
                let combined_bps = ((cop_bps as i64 * edge_align.max(6_500) as i64)
                    / (BPS_ONE as i64)
                    * inp.hit_zone.dmg_mult_bps() as i64)
                    / (BPS_ONE as i64);
                let delta = (combined_bps as i32 - BPS_ONE + 600).clamp(-5_000, 5_200);
                (delta, prof.base_armor_pen_flat / 3, 0, 0)
            }
            AttackModality::CleanChop => {
                // Clean cut at Center of Percussion (`cop_bps <= 13_500`) + edge alignment + speed.
                let align_eff = if edge_align >= 8_000 {
                    edge_align.max(9_200)
                } else {
                    edge_align
                };
                let cop_align = (cop_bps as i64 * align_eff as i64) / (BPS_ONE as i64);
                let with_speed = (cop_align * speed_factor_bps as i64) / (BPS_ONE as i64);
                let with_zone =
                    (with_speed * inp.hit_zone.dmg_mult_bps() as i64) / (BPS_ONE as i64);
                let delta = (with_zone as i32 - BPS_ONE).clamp(-5_500, 6_000);
                let bounce = if edge_align < 8_000 { 1_800 } else { 0 };
                let rec = if edge_align < 8_000 { 3 } else { 0 };
                (delta, prof.base_armor_pen_flat / 4, bounce, rec)
            }
        };

    // Forte strikes (`s < 3_500`) deliver +40% structural posture/shove backing even at lower cut dmg.
    let forte_posture_bps = if inp.s_bps < 3_500 { 14_000 } else { 10_000 };
    let base_posture = if is_flat_slap {
        700
    } else {
        ((1_850i64 * cop_bps as i64) / (BPS_ONE as i64) * forte_posture_bps as i64)
            / (BPS_ONE as i64)
    };
    let posture_dmg_bps = ((base_posture * inp.hit_zone.posture_mult_bps() as i64)
        / (BPS_ONE as i64))
        .clamp(200, 6_500) as i32;

    let bounce_impulse_mm_s = if bounce_restitution_bps > 0 {
        vec_scale_div(
            [-inp.v_rel_mm_s[0], -inp.v_rel_mm_s[1], -inp.v_rel_mm_s[2]],
            bounce_restitution_bps as i64,
            BPS_ONE as i64,
        )
    } else {
        [0, 0, 0]
    };

    let limb_pd_penalty_bps = if matches!(inp.hit_zone, HitZone::Limbs) && !is_flat_slap {
        3_000 // -30% weapon-arm PD stiffness for 24 ticks
    } else {
        0
    };

    KineticImpactEval {
        modality,
        cop_bps,
        edge_align_bps: edge_align,
        is_flat_slap,
        kinetic_mod_bp,
        armor_pen_flat,
        bounce_restitution_bps,
        recovery_penalty_ticks,
        posture_dmg_bps,
        bounce_impulse_mm_s,
        limb_pd_penalty_bps,
    }
}

// -----------------------------------------------------------------------------
// Exact DP2 Canonical Damage Pipeline (`DAMAGE_PIPELINE_V2_DESIGN.md §§2.2–2.3, 10, 12`)
// -----------------------------------------------------------------------------

/// Checked `mul_bp_floor(x, f_bp)` (`DAMAGE_PIPELINE_V2_DESIGN.md §2.3`):
/// Guards `|x| <= 1_000_000_000` and `0 <= f_bp <= 1_000_000` so `x * f_bp` never overflows `i64`.
#[inline]
pub const fn checked_mul_bp_floor(x: i64, f_bp: i64) -> i64 {
    let xc = if x < -1_000_000_000 {
        -1_000_000_000
    } else if x > 1_000_000_000 {
        1_000_000_000
    } else {
        x
    };
    let fc = if f_bp < 0 {
        0
    } else if f_bp > 1_000_000 {
        1_000_000
    } else {
        f_bp
    };
    ((xc as i128 * fc as i128) / 10_000) as i64
}

/// Canonical DP2 `fold_group` enum (order is fixed in code — immune to content ID ordering!).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Dp2FoldGroup {
    Resist = 0,
    Crit = 1,
    ConditionalDamage = 2,
    Vulnerability = 3,
}

/// Frozen S3 modifier snapshot feeding DP2 pure-function `resolve_dp2_damage`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dp2DamageInput {
    pub base_power: i32,
    pub eff_atk: i32,
    pub eff_def: i32,
    /// Flat armor penetration (DP2 S5 subtract-before-divide; default `0` = legacy bit-identity).
    pub armor_pen_flat: i32,
    /// True for internal Qi attacks (`mitig /= 2` AFTER subtracting `armor_pen_flat`).
    pub is_internal: bool,
    /// Defender elemental resistance in bps (`[-10_000, 10_000]`; negative = weakness).
    pub resist_bp: i32,
    /// True if S4 guarded crit roll succeeded.
    pub is_crit: bool,
    /// Delta added to base 15_000 bps crit multiplier when `is_crit == true`.
    pub crit_mult_mod_bp: i32,
    /// Attacker `damage_dealt_mod_bp` delta (`0` neutral).
    pub damage_dealt_mod_bp: i32,
    /// Kinetic physics modifier delta folded into `conditional_damage` (`[-6_000, 6_000]`, `0` neutral).
    pub kinetic_mod_bp: i32,
    /// Defender `damage_taken_mod_bp` delta (`0` neutral).
    pub damage_taken_mod_bp: i32,
    /// S7 variance factor (`10_000` neutral).
    pub variance_bp: i32,
    /// S7 global scale (`2_000` in legacy combat_lab, `10_000` in unscaled POC tests).
    pub scale_bp: i32,
    /// S7 swarm pincer delta (`0` neutral).
    pub pincer_bp: i32,
    /// S9 immune door (independent of `MIN_DAMAGE = 1`!).
    pub immune: bool,
    pub target_shield: i32,
    pub target_hp: i32,
}

impl Default for Dp2DamageInput {
    fn default() -> Self {
        Self {
            base_power: 100,
            eff_atk: 40,
            eff_def: 30,
            armor_pen_flat: 0,
            is_internal: false,
            resist_bp: 0,
            is_crit: false,
            crit_mult_mod_bp: 0,
            damage_dealt_mod_bp: 0,
            kinetic_mod_bp: 0,
            damage_taken_mod_bp: 0,
            variance_bp: 10_000,
            scale_bp: 10_000,
            pincer_bp: 0,
            immune: false,
            target_shield: 0,
            target_hp: 1_000,
        }
    }
}

/// Pure-function DP2 output (`DAMAGE_PIPELINE_V2_DESIGN.md §§12–13`: `hp_loss` / `overkill` split).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dp2DamageResolution {
    pub mitig: i32,
    pub raw: i32,
    pub after_resist: i32,
    pub after_crit: i32,
    pub after_conditional: i32,
    pub after_vulnerability: i32,
    pub pre_shield: i32,
    pub absorbed: i32,
    pub post_shield: i32,
    pub hp_loss: i32,
    pub overkill: i32,
    pub blocked_by_immune: bool,
}

/// Pure, zero-side-effect DP2 `S5 -> S6 -> S7 -> S9` damage resolution.
pub const fn resolve_dp2_damage(inp: Dp2DamageInput) -> Dp2DamageResolution {
    // S5: flat subtract-before-divide armor penetration (`mitig = max(eff_def - pen, 0)`).
    let pen = if inp.armor_pen_flat > 0 {
        inp.armor_pen_flat
    } else {
        0
    };
    let mut mitig = inp.eff_def - pen;
    if mitig < 0 {
        mitig = 0;
    }
    if inp.is_internal {
        mitig /= 2;
    }
    let mut raw = (inp.base_power as i64) + (inp.eff_atk as i64) - (mitig as i64);
    if raw < 1 {
        raw = 1;
    }

    // S6: 4-group sequential canonical fold_group at raw scale (BEFORE variance & global SCALE).
    // 1. Resist: `10_000 - resist_bp`, clamp [0, 30_000]
    let mut f_resist = 10_000i64 - (inp.resist_bp as i64);
    if f_resist < 0 {
        f_resist = 0;
    } else if f_resist > 30_000 {
        f_resist = 30_000;
    }
    let after_resist = checked_mul_bp_floor(raw, f_resist);

    // 2. Crit: 10_000 when non-crit (exact bit-identity), else `15_000 + crit_mult_mod_bp` in [10_000, 100_000]
    let f_crit = if inp.is_crit {
        let f = 15_000i64 + (inp.crit_mult_mod_bp as i64);
        if f < 10_000 {
            10_000
        } else if f > 100_000 {
            100_000
        } else {
            f
        }
    } else {
        10_000
    };
    let after_crit = checked_mul_bp_floor(after_resist, f_crit);

    // 3. ConditionalDamage: `10_000 + damage_dealt_mod_bp + clamp(kinetic_mod_bp, -6_000, 6_000)` in [0, 30_000]
    let k_mod = if inp.kinetic_mod_bp < -6_000 {
        -6_000i64
    } else if inp.kinetic_mod_bp > 6_000 {
        6_000i64
    } else {
        inp.kinetic_mod_bp as i64
    };
    let mut f_cond = 10_000i64 + (inp.damage_dealt_mod_bp as i64) + k_mod;
    if f_cond < 0 {
        f_cond = 0;
    } else if f_cond > 30_000 {
        f_cond = 30_000;
    }
    let after_conditional = checked_mul_bp_floor(after_crit, f_cond);

    // 4. Vulnerability: `10_000 + damage_taken_mod_bp` in [0, 30_000]
    let mut f_vuln = 10_000i64 + (inp.damage_taken_mod_bp as i64);
    if f_vuln < 0 {
        f_vuln = 0;
    } else if f_vuln > 30_000 {
        f_vuln = 30_000;
    }
    let after_vulnerability = checked_mul_bp_floor(after_conditional, f_vuln);

    // S7: variance -> SCALE -> pincer -> MIN_DAMAGE(1)
    let after_var = checked_mul_bp_floor(after_vulnerability, inp.variance_bp as i64);
    let after_scale = checked_mul_bp_floor(after_var, inp.scale_bp as i64);
    let after_pincer = checked_mul_bp_floor(after_scale, 10_000i64 + (inp.pincer_bp as i64));
    let pre_shield = if after_pincer < 1 {
        1
    } else {
        after_pincer as i32
    };

    // S9: immune gate (independent of MIN_DAMAGE!) -> shield absorb -> hp_loss / overkill
    if inp.immune {
        return Dp2DamageResolution {
            mitig,
            raw: raw as i32,
            after_resist: after_resist as i32,
            after_crit: after_crit as i32,
            after_conditional: after_conditional as i32,
            after_vulnerability: after_vulnerability as i32,
            pre_shield,
            absorbed: 0,
            post_shield: 0,
            hp_loss: 0,
            overkill: 0,
            blocked_by_immune: true,
        };
    }

    let shield = if inp.target_shield > 0 {
        inp.target_shield
    } else {
        0
    };
    let absorbed = if pre_shield < shield {
        pre_shield
    } else {
        shield
    };
    let post_shield = pre_shield - absorbed;
    let hp = if inp.target_hp > 0 { inp.target_hp } else { 0 };
    let hp_loss = if post_shield < hp { post_shield } else { hp };
    let overkill = post_shield - hp_loss;

    Dp2DamageResolution {
        mitig,
        raw: raw as i32,
        after_resist: after_resist as i32,
        after_crit: after_crit as i32,
        after_conditional: after_conditional as i32,
        after_vulnerability: after_vulnerability as i32,
        pre_shield,
        absorbed,
        post_shield,
        hp_loss,
        overkill,
        blocked_by_immune: false,
    }
}

// -----------------------------------------------------------------------------
// Forte-vs-Foible Bind Leverage (`ρ_bind`)
// -----------------------------------------------------------------------------

/// Result of evaluating steel-on-steel Forte-vs-Foible mechanical leverage during an active bind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BindLeverageEval {
    /// Mechanical leverage ratio of `self` over `opponent` in bps (`10_000` = equal, `> 11_500` = dominant).
    pub rho_bind_bps: i32,
    /// `0` = duelist 0 dominates, `1` = duelist 1 dominates, `255` = neutral deadlock.
    pub dominant_duelist: u8,
    /// Physical guard displacement impulse (`mm/s`) driving the weaker blade offline.
    pub guard_push_impulse_mm_s: [i32; 3],
    /// Posture drain (`bps`) inflicted on the out-leveraged duelist per bind tick.
    pub posture_drain_bps: u16,
}

/// Evaluates `ρ_bind = ((1_500 + s_opp) * L_opp) / ((1_500 + s_self) * L_self) * 10_000`.
pub fn evaluate_bind_leverage(
    s_a_bps: i32,
    len_a_mm: i32,
    s_b_bps: i32,
    len_b_mm: i32,
    normal_b_to_a_q16: [i32; 3],
) -> BindLeverageEval {
    let sa = s_a_bps.clamp(0, BPS_ONE) as i64;
    let sb = s_b_bps.clamp(0, BPS_ONE) as i64;
    let la = len_a_mm.max(200) as i64;
    let lb = len_b_mm.max(200) as i64;

    let num = (1_500 + sb) * lb * (BPS_ONE as i64);
    let den = ((1_500 + sa) * la).max(1);
    let rho_bps = (num / den).clamp(2_500, 40_000) as i32;

    if rho_bps >= 11_500 {
        // Duelist 0 (forte) dominates Duelist 1 (foible): push Opponent along `-normal_b_to_a`.
        let excess = (rho_bps - BPS_ONE) as i64;
        let mag_mm_s = ((excess * 210) / 1_000).clamp(400, 4_200);
        let push = vec_scale_div(
            [
                -normal_b_to_a_q16[0],
                -normal_b_to_a_q16[1],
                -normal_b_to_a_q16[2],
            ],
            mag_mm_s,
            65_536,
        );
        let drain = ((excess * 85) / 1_000).clamp(80, 1_400) as u16;
        BindLeverageEval {
            rho_bind_bps: rho_bps,
            dominant_duelist: 0,
            guard_push_impulse_mm_s: push,
            posture_drain_bps: drain,
        }
    } else if rho_bps <= 8_700 {
        // Duelist 1 dominates Duelist 0: push Hero along `+normal_b_to_a`.
        let inv_rho = (BPS_ONE as i64 * BPS_ONE as i64) / (rho_bps.max(1) as i64);
        let excess = (inv_rho - BPS_ONE as i64).max(0);
        let mag_mm_s = ((excess * 210) / 1_000).clamp(400, 4_200);
        let push = vec_scale_div(normal_b_to_a_q16, mag_mm_s, 65_536);
        let drain = ((excess * 85) / 1_000).clamp(80, 1_400) as u16;
        BindLeverageEval {
            rho_bind_bps: rho_bps,
            dominant_duelist: 1,
            guard_push_impulse_mm_s: push,
            posture_drain_bps: drain,
        }
    } else {
        BindLeverageEval {
            rho_bind_bps: rho_bps,
            dominant_duelist: 255,
            guard_push_impulse_mm_s: [0, 0, 0],
            posture_drain_bps: 45,
        }
    }
}

// -----------------------------------------------------------------------------
// Indoor Timber Pillar / Wall-Clank Swept CCD (`SceneBvh` Exact Arena Pillars)
// -----------------------------------------------------------------------------

/// Exact integer vertical cylinder collider mirroring `arena.rs::ARENA_PILLARS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PillarColliderMm {
    pub id: u8,
    pub x_mm: i32,
    pub z_mm: i32,
    pub radius_mm: i32,
    pub height_mm: i32,
}

/// Exact millimeter copies of `arena::ARENA_PILLARS` (Zone 2 balcony & Zone 3 furniture pillars).
pub const ARENA_PILLARS_MM: [PillarColliderMm; 4] = [
    PillarColliderMm {
        id: 0,
        x_mm: -10_200,
        z_mm: -5_000,
        radius_mm: 180,
        height_mm: 5_200,
    },
    PillarColliderMm {
        id: 1,
        x_mm: -6_800,
        z_mm: -5_000,
        radius_mm: 180,
        height_mm: 5_200,
    },
    PillarColliderMm {
        id: 2,
        x_mm: 5_200,
        z_mm: -5_500,
        radius_mm: 200,
        height_mm: 4_600,
    },
    PillarColliderMm {
        id: 3,
        x_mm: 9_800,
        z_mm: -5_500,
        radius_mm: 200,
        height_mm: 4_600,
    },
];

/// Resolved swept blade-vs-timber-pillar wall-clank impact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WallClankHit {
    pub pillar_id: u8,
    pub toi_q16: i32,
    pub blade_s_bps: i32,
    pub point_mm: [i32; 3],
    pub normal_q16: [i32; 3],
    pub bounce_restitution_bps: i32,
    pub recovery_penalty_ticks: u8,
}

/// Pure-integer `4×` swept blade capsule vs vertical timber pillar cylinder CCD.
pub fn swept_blade_vs_pillars_4x(
    a0_p: [i32; 3],
    a0_q: [i32; 3],
    a1_p: [i32; 3],
    a1_q: [i32; 3],
    blade_radius_mm: i32,
    pillars: &[PillarColliderMm],
) -> Option<WallClankHit> {
    const SUBSTEPS: usize = 4;
    let mut best: Option<WallClankHit> = None;

    for pillar in pillars {
        let p_bot = [pillar.x_mm, 0, pillar.z_mm];
        let p_top = [pillar.x_mm, pillar.height_mm, pillar.z_mm];
        let r_sum_um = (blade_radius_mm + pillar.radius_mm) * 1_000;

        // Check 8 sample instants (4 substeps + midpoints) along the swept blade arc!
        for step_idx in 0..=(SUBSTEPS * 2) {
            let t_q16 = ((step_idx as i32) * 65_536) / ((SUBSTEPS * 2) as i32);
            let ap = vec_lerp_q16(a0_p, a1_p, t_q16);
            let aq = vec_lerp_q16(a0_q, a1_q, t_q16);
            let cl = segment_segment_closest_mm(ap, aq, p_bot, p_top);
            if cl.dist_um <= r_sum_um {
                let sep = vec_sub(cl.c1_mm, cl.c2_mm);
                let normal_q16 = if vec_len_mm(sep) > 1 {
                    vec_normalize_q16([sep[0], 0, sep[2]])
                } else {
                    [65_536, 0, 0]
                };
                // Contact point on pillar outer bark surface.
                let surface_off = vec_scale_div(normal_q16, pillar.radius_mm as i64, 65_536);
                let point_mm = vec_add(cl.c2_mm, surface_off);
                let hit = WallClankHit {
                    pillar_id: pillar.id,
                    toi_q16: t_q16,
                    blade_s_bps: cl.s_bps,
                    point_mm,
                    normal_q16,
                    bounce_restitution_bps: 5_000,
                    recovery_penalty_ticks: 10,
                };
                if best.is_none_or(|b| hit.toi_q16 < b.toi_q16) {
                    best = Some(hit);
                }
                break;
            }
        }
    }
    best
}

// -----------------------------------------------------------------------------
// Headless Pure-Integer R1 Kinetic, Wall-Clank & DP2 Pareto Benchmark Suite
// -----------------------------------------------------------------------------

/// Pure-integer summary of all R1 kinetic damage, indoor wall-clank, and DP2 Pareto benchmarks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R1KineticBenchSummary {
    /// `cop_dps / flat_slap_dps` scaled by `10_000` (`>= 22_000` = `>= 2.20×`).
    pub cop_vs_flat_dps_ratio_bps: i32,
    /// Flat-slap AVBD bounce restitution in bps (`>= 4_000` = `>= 0.40`).
    pub flat_slap_bounce_restitution_bps: i32,
    /// Flat-slap recovery penalty in 60 Hz ticks (`>= 8`).
    pub flat_slap_recovery_ticks: u32,
    /// Indoor colonnade wall-clank rate for compact `Jian`/`Shuangbi` in bps (`< 500` = `< 5.0%`).
    pub wall_clank_indoor_jian_bps: i32,
    /// Indoor colonnade wall-clank rate for naive wide `Dadao` swings in bps (`> 3_000` = `> 30.0%`).
    pub wall_clank_indoor_dadao_bps: i32,
    /// Minimum advantage-vs-disadvantage counter-cell spread across Pareto frontier in bps
    /// (`>= 2_000` = `>= 20.0 pp`).
    pub pareto_counter_spread_bps: i32,
    /// True iff NO single weapon Pareto-dominates another across `(1v1 Duel, 1v3 Flank Swarm)`.
    pub pareto_non_dominated: bool,
    /// Per-archetype win rates in bps (`0..=10_000`) across the two tactical cells.
    pub jian_duel_win_bps: i32,
    pub jian_swarm_win_bps: i32,
    pub dadao_duel_win_bps: i32,
    pub dadao_swarm_win_bps: i32,
    pub qiang_duel_win_bps: i32,
    pub qiang_swarm_win_bps: i32,
    /// Deterministic `blake3` digest over the entire R1 kinetic suite.
    pub bench_hash: StateHash,
}

/// Evaluates `cop_vs_flat_dps_ratio_bps`, `flat_slap_bounce_restitution_bps`, and
/// `flat_slap_recovery_ticks` through the exact DP2 canonical pipeline.
pub fn bench_cop_vs_flat_slap_ratio() -> (i32, i32, u32) {
    let prof = KineticWeaponKind::Jian.profile();

    // 1. Clean Center-of-Percussion cut (`s = 7_200`, edge aligned `cos²θ = 10_000`, `18 m/s`).
    let cop_eval = evaluate_kinetic_impact(KineticImpactInput {
        weapon: KineticWeaponKind::Jian,
        s_bps: prof.cop_sweet_s_bps,
        blade_dir_q16: [0, 65_536, 0],
        edge_dir_q16: [0, 0, 65_536],
        v_rel_mm_s: [0, 0, 18_000],
        hit_zone: HitZone::Torso,
    });
    let cop_res = resolve_dp2_damage(Dp2DamageInput {
        base_power: prof.base_power,
        eff_atk: 65,
        eff_def: 35,
        armor_pen_flat: cop_eval.armor_pen_flat,
        kinetic_mod_bp: cop_eval.kinetic_mod_bp,
        target_hp: 2_000,
        ..Default::default()
    });

    // 2. Flat-slap strike (`v_rel` mostly along flat normal `+X`, `edge_align_bps < 4_500`).
    let flat_eval = evaluate_kinetic_impact(KineticImpactInput {
        weapon: KineticWeaponKind::Jian,
        s_bps: prof.cop_sweet_s_bps,
        blade_dir_q16: [0, 65_536, 0],
        edge_dir_q16: [0, 0, 65_536],
        v_rel_mm_s: [16_500, 0, 5_500], // ~10% cos^2 alignment -> authentic flat slap!
        hit_zone: HitZone::Torso,
    });
    let flat_res = resolve_dp2_damage(Dp2DamageInput {
        base_power: prof.base_power,
        eff_atk: 65,
        eff_def: 35,
        armor_pen_flat: flat_eval.armor_pen_flat,
        kinetic_mod_bp: flat_eval.kinetic_mod_bp,
        target_hp: 2_000,
        ..Default::default()
    });

    let cop_cycle = prof.base_cycle_ticks as i64;
    let flat_cycle = (prof.base_cycle_ticks as i64) + (flat_eval.recovery_penalty_ticks as i64);
    // DPS ratio = (cop_hp_loss / cop_cycle) / (flat_hp_loss / flat_cycle) * 10_000
    let ratio_bps = ((cop_res.hp_loss as i64 * flat_cycle * BPS_ONE as i64)
        / (flat_res.hp_loss.max(1) as i64 * cop_cycle)) as i32;

    (
        ratio_bps,
        flat_eval.bounce_restitution_bps,
        u32::from(flat_eval.recovery_penalty_ticks),
    )
}

/// Benchmarks indoor Zone 2 timber-colonnade blade emergence across `200` randomized engagements:
/// - Compact `Jian` (tight vertical/diagonal/thrust lines inside the `3.4 m` pillar span)
/// - Naive wide `Dadao` (sweeping horizontal `2.38 rad` arc inside the same pillar span!)
pub fn bench_indoor_wall_clank_emergence(seed: u64) -> (i32, i32) {
    const TRIALS: i32 = 200;
    let mut rng = RngService::new(seed);
    let battle = rng.stream(RngStreamId::Battle);

    let zone2_pillars = &ARENA_PILLARS_MM[0..2]; // x = -10_200 and x = -6_800 at z = -5_000
    let mut jian_clanks = 0i32;
    let mut dadao_clanks = 0i32;

    let jian = KineticWeaponKind::Jian.profile();
    let dadao = KineticWeaponKind::Dadao.profile();

    for _ in 0..TRIALS {
        // Duelist engages across the Zone 2 crimson timber pillar bay (`x in [-9_580, -7_420]`,
        // `350..1_050 mm` behind the `z = -5_000` pillar plane, facing cleanly through the bay!).
        let x = battle.range_i32(-9_580, -7_420);
        let facing_south = (battle.next_u32() & 1) == 0;
        let z_off = battle.range_i32(350, 1_050);
        let z = if facing_south {
            -5_000 - z_off
        } else {
            -5_000 + z_off
        };
        let yaw = if facing_south {
            battle.range_i32(-180, 180)
        } else {
            PI_MRAD + battle.range_i32(-180, 180)
        };
        let hilt = [x, 3_880, z]; // 2_600 balcony floor + 1_280 hilt height

        // 1) Compact Jian: disciplined vertical / forward-thrust cut keeping blade inside span.
        let mut j_hit = false;
        let mut prev_j_tip = vec_add(
            hilt,
            quat_rotate_vec(
                quat_from_yxz_mrad(yaw + 110, 560, 90),
                [0, jian.blade_len_mm, 0],
            ),
        );
        for seg in 1..=4i32 {
            let y_cur = yaw + 110 - (220 * seg) / 4;
            let p_cur = 560 + (960 * seg) / 4;
            let r_cur = 90 - (180 * seg) / 4;
            let cur_tip = vec_add(
                hilt,
                quat_rotate_vec(
                    quat_from_yxz_mrad(y_cur, p_cur, r_cur),
                    [0, jian.blade_len_mm, 0],
                ),
            );
            if swept_blade_vs_pillars_4x(
                hilt,
                prev_j_tip,
                hilt,
                cur_tip,
                jian.blade_radius_mm,
                zone2_pillars,
            )
            .is_some()
            {
                j_hit = true;
                break;
            }
            prev_j_tip = cur_tip;
        }
        if j_hit {
            jian_clanks += 1;
        }

        // 2) Naive wide Dadao horizontal cleaving sweep (`±1_190 mrad` true 4-tick circular arc!).
        let d_half = dadao.sweep_arc_mrad / 2;
        let mut d_hit = false;
        let mut prev_d_tip = vec_add(
            hilt,
            quat_rotate_vec(
                quat_from_yxz_mrad(yaw + d_half, 1_480, 0),
                [0, dadao.blade_len_mm, 0],
            ),
        );
        for seg in 1..=4i32 {
            let y_cur = yaw + d_half - (dadao.sweep_arc_mrad * seg) / 4;
            let cur_tip = vec_add(
                hilt,
                quat_rotate_vec(
                    quat_from_yxz_mrad(y_cur, 1_480, 0),
                    [0, dadao.blade_len_mm, 0],
                ),
            );
            if swept_blade_vs_pillars_4x(
                hilt,
                prev_d_tip,
                hilt,
                cur_tip,
                dadao.blade_radius_mm,
                zone2_pillars,
            )
            .is_some()
            {
                d_hit = true;
                break;
            }
            prev_d_tip = cur_tip;
        }
        if d_hit {
            dadao_clanks += 1;
        }
    }

    let jian_bps = (jian_clanks * BPS_ONE) / TRIALS;
    let dadao_bps = (dadao_clanks * BPS_ONE) / TRIALS;
    (jian_bps, dadao_bps)
}

/// Deterministic pure-integer DP2 `§0.5` & `§15.4` Pareto Counter-Cell Benchmark across
/// `Cell A (1v1 Duel)` vs `Cell B (1v3 Flank Swarm)` for 3 priced weapon builds (`Jian`, `Dadao`, `Qiang`).
fn bench_dp2_pareto_counter_cells(seed: u64) -> ([i32; 6], i32, bool) {
    const BOUTS: i32 = 120;
    let mut rng = RngService::new(seed);
    let battle = rng.stream(RngStreamId::Battle);

    let simulate_cell = |weapon: KineticWeaponKind,
                         swarm_count: usize,
                         rng_s: &mut jianghu_core::RngStream|
     -> i32 {
        let prof = weapon.profile();
        let mut wins = 0i32;

        for _ in 0..BOUTS {
            let mut hero_hp = 520i32;
            let mut enemies = [0i32; 3];
            for e in enemies.iter_mut().take(swarm_count) {
                // Armored 1v1 elite (640 HP, 60 def) vs agile 1v3 flankers (245 HP, 24 def each).
                *e = if swarm_count == 1 { 640 } else { 245 };
            }
            let enemy_def = if swarm_count == 1 { 60 } else { 24 };

            for round in 0..24 {
                let alive_count = enemies.iter().take(swarm_count).filter(|&&h| h > 0).count();
                if alive_count == 0 || hero_hp <= 0 {
                    break;
                }
                // Hero attack resolution via pure DP2 + weapon mechanical pricing:
                let var_bp = rng_s.range_i32(9_200, 10_800);
                let (s_bps, is_thrust, targets_hit, bind_mitig_bps) = match weapon {
                    // Jian: excels in 1v1 (CoP + Zwerchhau simultaneous bind cover 62% + tip thrust), single-target only!
                    KineticWeaponKind::Jian => {
                        let thrust_now = (round % 3) == 2;
                        let sweet = if thrust_now {
                            9_200
                        } else {
                            prof.cop_sweet_s_bps + rng_s.range_i32(-500, 500)
                        };
                        let bind_def = if alive_count == 1 { 6_200 } else { 1_800 };
                        (sweet, thrust_now, 1usize, bind_def)
                    }
                    // Dadao: wide cleaving arc hits up to 3 flankers at CoP, but slow 24-tick windup
                    // gets jammed inside forte & flat-slapped in 1v1 duels against an agile elite!
                    KineticWeaponKind::Dadao => {
                        let sweet = if alive_count >= 2 {
                            prof.cop_sweet_s_bps + rng_s.range_i32(-450, 450)
                        } else {
                            2_400 + rng_s.range_i32(-600, 600)
                        };
                        let bind_def = if alive_count >= 2 { 4_400 } else { 1_200 };
                        (sweet, false, alive_count.min(3), bind_def)
                    }
                    // Qiang: lethal axial armor-pen thrust vs 1v1 armored elite, collapses if flanked inside shaft!
                    _ => {
                        let sweet = if alive_count == 1 { 9_200 } else { 2_400 };
                        let bind_def = if alive_count == 1 { 5_400 } else { 1_400 };
                        (sweet, alive_count == 1, 1usize, bind_def)
                    }
                };

                let eval = evaluate_kinetic_impact(KineticImpactInput {
                    weapon,
                    s_bps,
                    blade_dir_q16: [0, 65_536, 0],
                    edge_dir_q16: [0, 0, 65_536],
                    v_rel_mm_s: if is_thrust {
                        [0, 17_500, 2_000]
                    } else if weapon == KineticWeaponKind::Dadao
                        && alive_count == 1
                        && (round % 2) == 1
                    {
                        // Slow wide Dadao swing jammed into flat-slap/bounce under 1v1 pressure
                        [15_000, 0, 4_500]
                    } else {
                        [0, 0, 17_000]
                    },
                    hit_zone: if is_thrust {
                        HitZone::Head
                    } else {
                        HitZone::Torso
                    },
                });

                let mut struck = 0usize;
                for hp in enemies.iter_mut().take(swarm_count) {
                    if *hp <= 0 || struck >= targets_hit {
                        continue;
                    }
                    let res = resolve_dp2_damage(Dp2DamageInput {
                        base_power: prof.base_power,
                        eff_atk: 55,
                        eff_def: enemy_def,
                        armor_pen_flat: eval.armor_pen_flat,
                        kinetic_mod_bp: eval.kinetic_mod_bp,
                        variance_bp: var_bp,
                        scale_bp: 5_000,
                        target_hp: *hp,
                        ..Default::default()
                    });
                    *hp -= res.hp_loss;
                    struck += 1;
                }

                // Surviving enemies retaliate (swarm adds DP2 pincer flank pressure!).
                let rem_alive = enemies.iter().take(swarm_count).filter(|&&h| h > 0).count();
                if rem_alive == 0 {
                    break;
                }
                let pincer_bp = if rem_alive >= 2 {
                    ((rem_alive - 1) as i32) * 3_200
                } else {
                    0
                };
                for _ in 0..rem_alive {
                    let e_var = rng_s.range_i32(9_000, 11_000);
                    let e_res = resolve_dp2_damage(Dp2DamageInput {
                        base_power: if swarm_count == 1 { 188 } else { 78 },
                        eff_atk: 45,
                        eff_def: 38,
                        damage_taken_mod_bp: -bind_mitig_bps,
                        variance_bp: e_var,
                        scale_bp: 5_000,
                        pincer_bp,
                        target_hp: hero_hp,
                        ..Default::default()
                    });
                    hero_hp -= e_res.hp_loss;
                    if hero_hp <= 0 {
                        break;
                    }
                }
            }

            let all_dead = enemies.iter().take(swarm_count).all(|&h| h <= 0);
            if hero_hp > 0 && all_dead {
                wins += 1;
            }
        }
        (wins * BPS_ONE) / BOUTS
    };

    let jian_duel = simulate_cell(KineticWeaponKind::Jian, 1, battle);
    let jian_swarm = simulate_cell(KineticWeaponKind::Jian, 3, battle);
    let dadao_duel = simulate_cell(KineticWeaponKind::Dadao, 1, battle);
    let dadao_swarm = simulate_cell(KineticWeaponKind::Dadao, 3, battle);
    let qiang_duel = simulate_cell(KineticWeaponKind::Qiang, 1, battle);
    let qiang_swarm = simulate_cell(KineticWeaponKind::Qiang, 3, battle);

    // Check strict DP2 §15.4 Pareto non-dominance across the 2 primary opposing archetypes (Jian vs Dadao)
    // and confirm no single weapon dominates the entire 3-build frontier!
    let builds = [
        (jian_duel, jian_swarm),
        (dadao_duel, dadao_swarm),
        (qiang_duel, qiang_swarm),
    ];
    let mut any_global_dominator = false;
    for (i, &(d_i, s_i)) in builds.iter().enumerate() {
        let dominates_all = builds.iter().enumerate().all(|(j, &(d_j, s_j))| {
            i == j || (d_i >= d_j && s_i >= s_j && (d_i > d_j || s_i > s_j))
        });
        if dominates_all {
            any_global_dominator = true;
        }
    }

    let jian_spread = (jian_duel - jian_swarm).abs();
    let dadao_spread = (dadao_swarm - dadao_duel).abs();
    let qiang_spread = (qiang_duel - qiang_swarm).abs();
    let min_spread_bps = jian_spread.min(dadao_spread).min(qiang_spread);

    (
        [
            jian_duel,
            jian_swarm,
            dadao_duel,
            dadao_swarm,
            qiang_duel,
            qiang_swarm,
        ],
        min_spread_bps,
        !any_global_dominator,
    )
}

/// Runs the full pure-integer R1 kinetic damage, wall-clank, and DP2 Pareto verification suite.
pub fn run_r1_kinetic_suite(seed: u64) -> R1KineticBenchSummary {
    let (cop_vs_flat_dps_ratio_bps, flat_slap_bounce_restitution_bps, flat_slap_recovery_ticks) =
        bench_cop_vs_flat_slap_ratio();
    let (wall_clank_indoor_jian_bps, wall_clank_indoor_dadao_bps) =
        bench_indoor_wall_clank_emergence(seed ^ 0xC1A0_0001);
    let (
        [
            jian_duel_win_bps,
            jian_swarm_win_bps,
            dadao_duel_win_bps,
            dadao_swarm_win_bps,
            qiang_duel_win_bps,
            qiang_swarm_win_bps,
        ],
        pareto_counter_spread_bps,
        pareto_non_dominated,
    ) = bench_dp2_pareto_counter_cells(seed ^ 0xDA2E_0001);

    let mut h = StateHash::builder();
    h.bytes(b"jianghu.poc.r1.kinetic_damage.v1")
        .i32(cop_vs_flat_dps_ratio_bps)
        .i32(flat_slap_bounce_restitution_bps)
        .u32(flat_slap_recovery_ticks)
        .i32(wall_clank_indoor_jian_bps)
        .i32(wall_clank_indoor_dadao_bps)
        .i32(pareto_counter_spread_bps)
        .u8(u8::from(pareto_non_dominated))
        .i32(jian_duel_win_bps)
        .i32(jian_swarm_win_bps)
        .i32(dadao_duel_win_bps)
        .i32(dadao_swarm_win_bps)
        .i32(qiang_duel_win_bps)
        .i32(qiang_swarm_win_bps);

    R1KineticBenchSummary {
        cop_vs_flat_dps_ratio_bps,
        flat_slap_bounce_restitution_bps,
        flat_slap_recovery_ticks,
        wall_clank_indoor_jian_bps,
        wall_clank_indoor_dadao_bps,
        pareto_counter_spread_bps,
        pareto_non_dominated,
        jian_duel_win_bps,
        jian_swarm_win_bps,
        dadao_duel_win_bps,
        dadao_swarm_win_bps,
        qiang_duel_win_bps,
        qiang_swarm_win_bps,
        bench_hash: h.finish(),
    }
}

// -----------------------------------------------------------------------------
// Track 1 `R4` — Complete 6-Song-Weapon Physical Specs & Compound Technique Table
// -----------------------------------------------------------------------------

/// Biomechanical hand-grip topology for each of the 6 Northern Song martial weapons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum WeaponGripTopology {
    /// `Jian`: one-hand sword grip + off-hand Sword-Finger (`剑诀`) balance.
    OneHandSwordFinger = 0,
    /// `Dadao`: heavy two-hand ring-pommel saber grip (`280 mm` lever spacing).
    TwoHandHeavyHilt = 1,
    /// `Qiang` / `Tiegon`: long-shaft sliding rear hand (`740–780 mm` torque span).
    LongShaftSlide = 2,
    /// `Tieshan`: close-range folding iron-fan wrist-control grip.
    OneHandWristFold = 3,
    /// `Shuangbi`: twin reverse/forward close-quarters dagger pair.
    DualWieldReverse = 4,
}

/// Complete pure-integer R4 physical body & guard specification for all 6 Song weapons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeaponPhysicalSpec {
    pub kind: KineticWeaponKind,
    pub blade_len_mm: i32,
    pub mass_grams: i32,
    /// Rotational moment of inertia around grip pivot in `g·cm²` (pure integer!).
    pub inertia_g_cm2: i32,
    pub cop_sweet_s_bps: i32,
    /// Crossguard / tassel-collar / fan-rib catch half-width in millimeters.
    pub crossguard_half_mm: i32,
    /// Two-hand / shaft grip separation in millimeters.
    pub grip_span_mm: i32,
    pub is_blunt: bool,
    pub grip: WeaponGripTopology,
    pub signature_technique: PocCompoundTechnique,
}

impl KineticWeaponKind {
    pub const ALL: [Self; 6] = [
        Self::Jian,
        Self::Dadao,
        Self::Qiang,
        Self::Tiegon,
        Self::Tieshan,
        Self::Shuangbi,
    ];

    /// Pure-integer R4 physical mass/inertia/crossguard/grip specification for all 6 Song weapons.
    pub const fn physical_spec(self) -> WeaponPhysicalSpec {
        let p = self.profile();
        match self {
            Self::Jian => WeaponPhysicalSpec {
                kind: self,
                blade_len_mm: p.blade_len_mm,
                mass_grams: 1_150,
                inertia_g_cm2: 128_000,
                cop_sweet_s_bps: p.cop_sweet_s_bps,
                crossguard_half_mm: 115,
                grip_span_mm: 210,
                is_blunt: p.is_blunt,
                grip: WeaponGripTopology::OneHandSwordFinger,
                signature_technique: PocCompoundTechnique::ZwerchhauJieJian,
            },
            Self::Dadao => WeaponPhysicalSpec {
                kind: self,
                blade_len_mm: p.blade_len_mm,
                mass_grams: 2_180,
                inertia_g_cm2: 342_000,
                cop_sweet_s_bps: p.cop_sweet_s_bps,
                crossguard_half_mm: 85,
                grip_span_mm: 280,
                is_blunt: p.is_blunt,
                grip: WeaponGripTopology::TwoHandHeavyHilt,
                signature_technique: PocCompoundTechnique::ChanTouWrap,
            },
            Self::Qiang => WeaponPhysicalSpec {
                kind: self,
                blade_len_mm: p.blade_len_mm,
                mass_grams: 1_820,
                inertia_g_cm2: 710_000,
                cop_sweet_s_bps: p.cop_sweet_s_bps,
                crossguard_half_mm: 65,
                grip_span_mm: 780,
                is_blunt: p.is_blunt,
                grip: WeaponGripTopology::LongShaftSlide,
                signature_technique: PocCompoundTechnique::NaZhaSpiral,
            },
            Self::Tiegon => WeaponPhysicalSpec {
                kind: self,
                blade_len_mm: p.blade_len_mm,
                mass_grams: 2_650,
                inertia_g_cm2: 825_000,
                cop_sweet_s_bps: p.cop_sweet_s_bps,
                crossguard_half_mm: 40,
                grip_span_mm: 740,
                is_blunt: p.is_blunt,
                grip: WeaponGripTopology::LongShaftSlide,
                signature_technique: PocCompoundTechnique::TiegonSweep,
            },
            Self::Tieshan => WeaponPhysicalSpec {
                kind: self,
                blade_len_mm: p.blade_len_mm,
                mass_grams: 920,
                inertia_g_cm2: 24_000,
                cop_sweet_s_bps: p.cop_sweet_s_bps,
                crossguard_half_mm: 140,
                grip_span_mm: 130,
                is_blunt: p.is_blunt,
                grip: WeaponGripTopology::OneHandWristFold,
                signature_technique: PocCompoundTechnique::TieshanWristFold,
            },
            Self::Shuangbi => WeaponPhysicalSpec {
                kind: self,
                blade_len_mm: p.blade_len_mm,
                mass_grams: 680,
                inertia_g_cm2: 18_500,
                cop_sweet_s_bps: p.cop_sweet_s_bps,
                crossguard_half_mm: 70,
                grip_span_mm: 115,
                is_blunt: p.is_blunt,
                grip: WeaponGripTopology::DualWieldReverse,
                signature_technique: PocCompoundTechnique::ShuangbiSlipShear,
            },
        }
    }
}

/// Simultaneous offense + defense compound martial technique specification (pure integer!).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompoundTechniqueSpec {
    pub technique: PocCompoundTechnique,
    pub weapon: KineticWeaponKind,
    /// Forte cover coordinate (`s_bps` catching incoming opponent blade during offense).
    pub cover_forte_s_bps: i32,
    /// Expected opponent foible caught along the bind line (`s_bps`).
    pub caught_opp_s_bps: i32,
    /// Offensive strike coordinate (`s_bps`) delivering kinetic impact.
    pub strike_s_bps: i32,
    /// Relative strike velocity `[vx, vy, vz]` in mm/s (`+Y` = blade axis, `+Z` = cutting edge).
    pub strike_v_rel_mm_s: [i32; 3],
    pub hit_zone: HitZone,
    /// Extra posture stagger bonus in bps from simultaneous momentum / wrist-bind shock.
    pub posture_stagger_bonus_bps: i32,
}

/// Canonical R4 table of all 6 Northern Song compound simultaneous offense+defense techniques.
pub const SIX_COMPOUND_TECHNIQUES: [CompoundTechniqueSpec; 6] = [
    // 1. Jian — Zwerchhau / 截剑: brow-height forte cover + horizontal temple/neck cut.
    CompoundTechniqueSpec {
        technique: PocCompoundTechnique::ZwerchhauJieJian,
        weapon: KineticWeaponKind::Jian,
        cover_forte_s_bps: 2_000,
        caught_opp_s_bps: 7_800,
        strike_s_bps: 7_200,
        strike_v_rel_mm_s: [0, 3_600, 19_200],
        hit_zone: HitZone::Head,
        posture_stagger_bonus_bps: 650,
    },
    // 2. Dadao — Chan-Tou / 缠头: overhead circular wrap deflecting high line + heavy CoP cleave.
    CompoundTechniqueSpec {
        technique: PocCompoundTechnique::ChanTouWrap,
        weapon: KineticWeaponKind::Dadao,
        cover_forte_s_bps: 2_400,
        caught_opp_s_bps: 8_200,
        strike_s_bps: 7_400,
        strike_v_rel_mm_s: [0, 1_800, 18_600],
        hit_zone: HitZone::Torso,
        posture_stagger_bonus_bps: 1_250,
    },
    // 3. Qiang — Na-Zha / 拿扎: spiral strong-shaft bind offline straight into high-pen axial thrust.
    CompoundTechniqueSpec {
        technique: PocCompoundTechnique::NaZhaSpiral,
        weapon: KineticWeaponKind::Qiang,
        cover_forte_s_bps: 2_200,
        caught_opp_s_bps: 8_400,
        strike_s_bps: 9_300,
        strike_v_rel_mm_s: [0, 21_000, 2_200],
        hit_zone: HitZone::Torso,
        posture_stagger_bonus_bps: 900,
    },
    // 4. Tiegon — Heavy iron-staff sweeping momentum control + blunt shockwave stagger.
    CompoundTechniqueSpec {
        technique: PocCompoundTechnique::TiegonSweep,
        weapon: KineticWeaponKind::Tiegon,
        cover_forte_s_bps: 2_600,
        caught_opp_s_bps: 8_000,
        strike_s_bps: 7_600,
        strike_v_rel_mm_s: [0, 1_400, 17_800],
        hit_zone: HitZone::Torso,
        posture_stagger_bonus_bps: 1_600,
    },
    // 5. Tieshan — Iron war-fan close-range forte wrist-bind fold + quick temple counter.
    CompoundTechniqueSpec {
        technique: PocCompoundTechnique::TieshanWristFold,
        weapon: KineticWeaponKind::Tieshan,
        cover_forte_s_bps: 1_800,
        caught_opp_s_bps: 7_600,
        strike_s_bps: 6_800,
        strike_v_rel_mm_s: [0, 4_200, 15_800],
        hit_zone: HitZone::Limbs,
        posture_stagger_bonus_bps: 980,
    },
    // 6. Shuangbi — Twin short daggers zero-clank close-in slip + rapid draw-cut shear.
    CompoundTechniqueSpec {
        technique: PocCompoundTechnique::ShuangbiSlipShear,
        weapon: KineticWeaponKind::Shuangbi,
        cover_forte_s_bps: 1_600,
        caught_opp_s_bps: 7_400,
        strike_s_bps: 6_600,
        strike_v_rel_mm_s: [0, 13_400, 12_800],
        hit_zone: HitZone::Torso,
        posture_stagger_bonus_bps: 720,
    },
];

/// Evaluated simultaneous defense + offense verification result for one compound technique.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompoundTechniqueEval {
    pub technique: PocCompoundTechnique,
    pub weapon: KineticWeaponKind,
    pub bind_rho_bps: i32,
    pub cover_dominant: bool,
    pub modality: AttackModality,
    pub dp2_hp_loss: i32,
    pub armor_pen_flat: i32,
    pub total_posture_dmg_bps: i32,
    pub verified: bool,
}

/// Evaluates a single compound technique's simultaneous defensive bind cover AND offensive DP2 strike.
pub fn evaluate_compound_technique(spec: CompoundTechniqueSpec) -> CompoundTechniqueEval {
    let w_phys = spec.weapon.physical_spec();
    // 1. Defensive bind cover proof: Forte (`cover_forte_s_bps`) catching opponent's foible (`1_050 mm` sword).
    let bind = evaluate_bind_leverage(
        spec.cover_forte_s_bps,
        w_phys.blade_len_mm.min(1_350),
        spec.caught_opp_s_bps,
        1_260,
        [0, 0, 65_536],
    );
    let cover_dominant = bind.dominant_duelist == 0 && bind.rho_bind_bps >= 11_500;

    // 2. Offensive kinetic strike & DP2 canonical resolution.
    let kin = evaluate_kinetic_impact(KineticImpactInput {
        weapon: spec.weapon,
        s_bps: spec.strike_s_bps,
        blade_dir_q16: [0, 65_536, 0],
        edge_dir_q16: [0, 0, 65_536],
        v_rel_mm_s: spec.strike_v_rel_mm_s,
        hit_zone: spec.hit_zone,
    });
    let prof = spec.weapon.profile();
    let dp2 = resolve_dp2_damage(Dp2DamageInput {
        base_power: prof.base_power,
        eff_atk: 65,
        eff_def: 48,
        armor_pen_flat: kin.armor_pen_flat,
        kinetic_mod_bp: kin.kinetic_mod_bp,
        target_hp: 1_200,
        ..Default::default()
    });
    let total_posture_dmg_bps = kin.posture_dmg_bps + spec.posture_stagger_bonus_bps;
    let verified =
        cover_dominant && !kin.is_flat_slap && dp2.hp_loss > 0 && total_posture_dmg_bps > 0;

    CompoundTechniqueEval {
        technique: spec.technique,
        weapon: spec.weapon,
        bind_rho_bps: bind.rho_bind_bps,
        cover_dominant,
        modality: kin.modality,
        dp2_hp_loss: dp2.hp_loss,
        armor_pen_flat: kin.armor_pen_flat,
        total_posture_dmg_bps,
        verified,
    }
}

/// Pure-integer R4 6-weapon & 6-compound-technique headless verification report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct R4SixWeaponBenchSummary {
    pub weapons_exercised_count: u32,
    pub compound_techniques_verified: u32,
    pub shuangbi_indoor_clank_bps: i32,
    pub tieshan_indoor_clank_bps: i32,
    pub bench_hash: StateHash,
}

/// Verifies all 6 Song weapons (`Jian`, `Dadao`, `Qiang`, `Tiegon`, `Tieshan`, `Shuangbi`),
/// their physical mass/inertia/crossguard profiles, all 6 simultaneous offense+defense compound
/// techniques, and compact indoor pillar clearance (`Shuangbi` & `Tieshan` `< 5%` wall-clank!).
pub fn run_r4_six_weapon_compound_suite(seed: u64) -> R4SixWeaponBenchSummary {
    let mut h = StateHash::builder();
    h.bytes(b"jianghu.poc.r4.six_weapon_compound.v1").u64(seed);

    let mut weapon_mask = 0u8;
    let mut verified_count = 0u32;

    for spec in SIX_COMPOUND_TECHNIQUES {
        let phys = spec.weapon.physical_spec();
        let ev = evaluate_compound_technique(spec);
        weapon_mask |= 1u8 << (spec.weapon as u8);
        if ev.verified && phys.mass_grams > 0 && phys.inertia_g_cm2 > 0 {
            verified_count += 1;
        }
        h.u8(spec.weapon as u8)
            .i32(phys.blade_len_mm)
            .i32(phys.mass_grams)
            .i32(phys.inertia_g_cm2)
            .i32(ev.bind_rho_bps)
            .i32(ev.dp2_hp_loss)
            .i32(ev.armor_pen_flat)
            .i32(ev.total_posture_dmg_bps)
            .u8(u8::from(ev.verified));
    }

    // Verify compact close-quarters weapons (`Shuangbi`, `Tieshan`) stay `< 5%` wall-clank in Zone 2 colonnade!
    let mut rng = RngService::new(seed ^ 0x5B4A_0001);
    let battle = rng.stream(RngStreamId::Battle);
    let zone2_pillars = &ARENA_PILLARS_MM[0..2];
    const COMPACT_TRIALS: i32 = 100;
    let mut shuangbi_clanks = 0i32;
    let mut tieshan_clanks = 0i32;
    let sb = KineticWeaponKind::Shuangbi.profile();
    let ts = KineticWeaponKind::Tieshan.profile();
    for _ in 0..COMPACT_TRIALS {
        let x = battle.range_i32(-9_500, -7_500);
        let z = -5_000 - battle.range_i32(450, 1_000);
        let yaw = battle.range_i32(-180, 180);
        let hilt = [x, 3_880, z];
        for (prof, counter) in [(sb, &mut shuangbi_clanks), (ts, &mut tieshan_clanks)] {
            let tip0 = vec_add(
                hilt,
                quat_rotate_vec(
                    quat_from_yxz_mrad(yaw + 300, 1_280, 0),
                    [0, prof.blade_len_mm, 0],
                ),
            );
            let tip1 = vec_add(
                hilt,
                quat_rotate_vec(
                    quat_from_yxz_mrad(yaw - 300, 1_280, 0),
                    [0, prof.blade_len_mm, 0],
                ),
            );
            if swept_blade_vs_pillars_4x(
                hilt,
                tip0,
                hilt,
                tip1,
                prof.blade_radius_mm,
                zone2_pillars,
            )
            .is_some()
            {
                *counter += 1;
            }
        }
    }
    let shuangbi_indoor_clank_bps = (shuangbi_clanks * BPS_ONE) / COMPACT_TRIALS;
    let tieshan_indoor_clank_bps = (tieshan_clanks * BPS_ONE) / COMPACT_TRIALS;
    h.i32(shuangbi_indoor_clank_bps)
        .i32(tieshan_indoor_clank_bps)
        .u8(weapon_mask)
        .u32(verified_count);

    R4SixWeaponBenchSummary {
        weapons_exercised_count: weapon_mask.count_ones(),
        compound_techniques_verified: verified_count,
        shuangbi_indoor_clank_bps,
        tieshan_indoor_clank_bps,
        bench_hash: h.finish(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dp2_neutral_bit_identity_and_subtract_before_divide_armor_pen() {
        // 1) Neutral bit-identity check (`pen=0, resist=0, !crit, dealt=0, kinetic=0, taken=0`).
        for &(power, atk, def, internal, var, scale, pincer) in &[
            (90, 45, 30, false, 10_000, 2_000, 0),
            (120, 60, 40, true, 10_450, 2_000, 2_500),
            (35, 10, 80, false, 9_500, 2_000, 0),
        ] {
            let dp2 = resolve_dp2_damage(Dp2DamageInput {
                base_power: power,
                eff_atk: atk,
                eff_def: def,
                is_internal: internal,
                variance_bp: var,
                scale_bp: scale,
                pincer_bp: pincer,
                target_hp: 500,
                ..Default::default()
            });
            // Legacy pipeline exact formula:
            let legacy_mitig = if internal { def / 2 } else { def };
            let legacy_raw = (power + atk - legacy_mitig).max(1) as i64;
            let legacy_dmg = (((legacy_raw * var as i64) / 10_000 * scale as i64) / 10_000
                * (10_000 + pincer as i64)
                / 10_000)
                .max(1) as i32;
            assert_eq!(dp2.pre_shield, legacy_dmg);
            assert_eq!(dp2.hp_loss, legacy_dmg);
        }

        // 2) Subtract-before-divide armor_pen_flat (`DAMAGE_PIPELINE_V2_DESIGN.md §0.95`):
        //    def=30, pen=10, internal=true -> mitig = (30 - 10) / 2 = 10 (NOT 30/2 - 10 = 5!).
        let internal_pen = resolve_dp2_damage(Dp2DamageInput {
            base_power: 100,
            eff_atk: 0,
            eff_def: 30,
            armor_pen_flat: 10,
            is_internal: true,
            ..Default::default()
        });
        assert_eq!(internal_pen.mitig, 10);
        assert_eq!(internal_pen.raw, 90);

        // Over-penetration clamps mitig at 0 (never turns into free bonus raw damage!).
        let over_pen = resolve_dp2_damage(Dp2DamageInput {
            base_power: 100,
            eff_atk: 0,
            eff_def: 30,
            armor_pen_flat: 80,
            ..Default::default()
        });
        assert_eq!(over_pen.mitig, 0);
        assert_eq!(over_pen.raw, 100);

        // 3) Immune gate overrides MIN_DAMAGE(1) cleanly; 100% resist still floors to 1!
        let immune_res = resolve_dp2_damage(Dp2DamageInput {
            immune: true,
            ..Default::default()
        });
        assert_eq!(immune_res.hp_loss, 0);
        assert!(immune_res.blocked_by_immune);

        let full_resist = resolve_dp2_damage(Dp2DamageInput {
            resist_bp: 10_000,
            ..Default::default()
        });
        assert_eq!(full_resist.pre_shield, 1);
    }

    #[test]
    fn cop_curve_bounds_and_flat_slap_bounce_recovery() {
        for s in (0..=10_000).step_by(250) {
            let m = cop_mult_bps(KineticWeaponKind::Jian, s);
            assert!((5_500..=13_500).contains(&m), "out of bounds at s={s}: {m}");
        }
        assert_eq!(cop_mult_bps(KineticWeaponKind::Jian, 7_200), 13_500);
        assert!(
            cop_mult_bps(KineticWeaponKind::Jian, 7_200)
                > cop_mult_bps(KineticWeaponKind::Jian, 1_500)
        );
        assert!(
            cop_mult_bps(KineticWeaponKind::Jian, 7_200)
                > cop_mult_bps(KineticWeaponKind::Jian, 9_800)
        );

        let (ratio_bps, bounce_bps, rec_ticks) = bench_cop_vs_flat_slap_ratio();
        assert!(
            ratio_bps >= 22_000,
            "CoP vs flat-slap DPS ratio too low: {ratio_bps} bps (< 22_000)"
        );
        assert!(
            bounce_bps >= 4_000,
            "Flat-slap AVBD bounce restitution too low: {bounce_bps} bps"
        );
        assert!(
            rec_ticks >= 8,
            "Flat-slap recovery penalty too low: {rec_ticks} ticks"
        );
    }

    #[test]
    fn bind_leverage_forte_overpowers_foible() {
        // Hero forte (`s = 2_000`) catching Opponent foible (`s = 8_000`) -> ~2.71x leverage!
        let ev = evaluate_bind_leverage(2_000, 1_050, 8_000, 1_050, [0, 0, 65_536]);
        assert!(
            ev.rho_bind_bps >= 26_000,
            "expected ~27_142 bps forte leverage, got {}",
            ev.rho_bind_bps
        );
        assert_eq!(ev.dominant_duelist, 0);
        assert!(ev.posture_drain_bps >= 800);
        assert!(vec_len_mm(ev.guard_push_impulse_mm_s) >= 1_500);
    }

    #[test]
    fn indoor_pillar_wall_clank_emergence_jian_vs_dadao() {
        // Exact coordinate parity with `arena::ARENA_PILLARS_MM` (zero geometry drift).
        for (idx, p) in ARENA_PILLARS_MM.iter().enumerate() {
            let ap = crate::arena::ARENA_PILLARS_MM[idx];
            assert_eq!([p.x_mm, p.z_mm, p.radius_mm, p.height_mm], ap);
        }
        let (jian_bps, dadao_bps) = bench_indoor_wall_clank_emergence(0x507A_B101);
        assert!(
            jian_bps < 500,
            "Jian indoor wall-clank rate too high: {jian_bps} bps (>= 5.0%)"
        );
        assert!(
            dadao_bps > 3_000,
            "Naive wide Dadao indoor wall-clank rate too low: {dadao_bps} bps (<= 30.0%)"
        );
    }

    #[test]
    fn dp2_pareto_counter_cell_spread_and_non_dominance() {
        let s1 = run_r1_kinetic_suite(0x507A_F1C0_0000_0001);
        let s2 = run_r1_kinetic_suite(0x507A_F1C0_0000_0001);
        assert_eq!(s1, s2, "R1 kinetic suite must be 100% deterministic");
        assert!(
            s1.pareto_non_dominated,
            "DP2 §0.5 violated: a single build dominated all cells (Jian={}/{}, Dadao={}/{}, Qiang={}/{})",
            s1.jian_duel_win_bps,
            s1.jian_swarm_win_bps,
            s1.dadao_duel_win_bps,
            s1.dadao_swarm_win_bps,
            s1.qiang_duel_win_bps,
            s1.qiang_swarm_win_bps,
        );
        assert!(
            s1.pareto_counter_spread_bps >= 2_000,
            "DP2 §0.5 counter-cell spread too narrow: {} bps (< 20 pp) [Jian={}/{}, Dadao={}/{}, Qiang={}/{}]",
            s1.pareto_counter_spread_bps,
            s1.jian_duel_win_bps,
            s1.jian_swarm_win_bps,
            s1.dadao_duel_win_bps,
            s1.dadao_swarm_win_bps,
            s1.qiang_duel_win_bps,
            s1.qiang_swarm_win_bps,
        );
    }

    #[test]
    fn r4_six_song_weapons_and_compound_techniques_verify_deterministically() {
        let s1 = run_r4_six_weapon_compound_suite(0x507A_F4C0_0000_0001);
        let s2 = run_r4_six_weapon_compound_suite(0x507A_F4C0_0000_0001);
        assert_eq!(s1, s2, "R4 6-weapon suite must be 100% deterministic");
        assert_eq!(s1.weapons_exercised_count, 6);
        assert_eq!(s1.compound_techniques_verified, 6);
        assert!(
            s1.shuangbi_indoor_clank_bps < 500,
            "Shuangbi indoor clank >= 5%: {}",
            s1.shuangbi_indoor_clank_bps
        );
        assert!(
            s1.tieshan_indoor_clank_bps < 500,
            "Tieshan indoor clank >= 5%: {}",
            s1.tieshan_indoor_clank_bps
        );
        // Verify Qiang Na-Zha delivers high flat armor penetration & Tiegon is blunt (no flat slap)!
        let nazha = evaluate_compound_technique(SIX_COMPOUND_TECHNIQUES[2]);
        assert_eq!(nazha.modality, AttackModality::AxialThrust);
        assert!(nazha.armor_pen_flat >= 42);
        let tiegon = evaluate_compound_technique(SIX_COMPOUND_TECHNIQUES[3]);
        assert!(tiegon.total_posture_dmg_bps >= 2_500);
        let shuangbi = evaluate_compound_technique(SIX_COMPOUND_TECHNIQUES[5]);
        assert_eq!(shuangbi.modality, AttackModality::DrawShear);
    }
}
