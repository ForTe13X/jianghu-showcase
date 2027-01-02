//! **Wave-25 (`M133`, Track `W25-6`) — Zero-Alloc Weaponized Biomechanical Locomotion Solver (`weapon_loco`)**
//!
//! Drives authentic, physically grounded armed locomotion inside [`super::LocoSotaController`]
//! whenever a character walks, jogs, sprints, banks through turns, executes `Pivot180`, or settles
//! back into calm low-blade ready-guard across ALL 9 Northern Song wuxia weapon archetypes:
//! `Jian`, `Dadao`, `Qiang`, `Tiegon`, `Shuangbi`, `Tieshan`, `Chui`, `Whip`, and `Guqin`
//! (plus `Unarmed`).
//!
//! Three coupled zero-allocation biomechanical layers (`Copy` PODs, `0` heap allocations):
//! 1. **Weapon-Mass CoM & Spine Counter-Balance**: Asymmetric pelvis drop, forward athletic pitch,
//!    contralateral thoracic roll counterweight, martial quarter-turn yaw, loaded right clavicle
//!    vs counterbalancing left clavicle, and wider free off-hand swing on 1H weapons.
//! 2. **Stride-Impulse Damped 2nd-Order Spring-Pendulum**: Unconditionally stable implicit-Euler
//!    spring-dampers (`wn`, `zeta` calibrated per weapon mass & grip) driven by foot-strike phase
//!    impulses — eliminating glued flagpole arms while keeping 2H `Qiang`/`Tiegon`/`Guqin` rock-steady.
//! 3. **Fluid Armed `Pivot180`, Banked Turns & Start/Stop Settle**: Angular-velocity blade trail/lead
//!    during turns/pivots + deceleration inertia carry settling smoothly into calm low-blade guard.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

use super::gait_3rocker::{smoothstep, step_implicit_spring};

/// Grip topology governing off-hand behavior & shaft stabilization during armed locomotion.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum WeaponGripMode {
    /// Primary right-hand weapon with amplified free left-arm counterbalance swing.
    #[default]
    OneHanded,
    /// Two-handed shaft/instrument carriage coupling left support hand to right anchor hand.
    TwoHanded,
    /// Paired dual-wield blades carried symmetrically in low-outer assassin sprint poise.
    DualWield,
    /// Unarmed martial-arts guard poise when `martial_carry_weight > 0`.
    Unarmed,
}

/// Complete 9-weapon Northern Song wuxia locomotion archetype taxonomy (+ `Unarmed`).
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum WeaponLocoFamily {
    /// Straight double-edged sword (`长剑`) — *Phantom Blade Zero* sleek trailing-blade sprint.
    #[default]
    Jian,
    /// Heavy curved broadsword / sabre (`雁翎大刀`) — deeper coil, loaded right shoulder & counterweight.
    Dadao,
    /// Long tasseled spear (`红缨长枪`) — rock-steady level 2H shaft carriage & oblique martial stance.
    Qiang,
    /// Eyebrow-height iron staff (`齐眉铁棍`) — heavy grounded 2H level quarterstaff carry.
    Tiegon,
    /// Paired twin daggers / short blades (`子母双匕`) — agile dual reverse-tuck predator sprint.
    Shuangbi,
    /// Folding iron war fan (`玄铁折扇`) — refined upright literati poise & crisp flick wrist inertia.
    Tieshan,
    /// Heavy thunder mace / warhammer (`雷霆重锤`) — maximum mass CoM drop & spinal roll counterweight.
    Chui,
    /// Flexible scarlet lash / chain whip (`赤练软鞭`) — wide low trailing clearance & elastic wrist whip.
    Whip,
    /// Acoustic Song zither (`天魔八音琴`) — dignified 2H horizontal hip-cradle with high isolation.
    Guqin,
    /// Empty-hand martial guard (`空手拳掌`).
    Unarmed,
}

impl WeaponLocoFamily {
    pub const ALL_ARMED: [Self; 9] = [
        Self::Jian,
        Self::Dadao,
        Self::Qiang,
        Self::Tiegon,
        Self::Shuangbi,
        Self::Tieshan,
        Self::Chui,
        Self::Whip,
        Self::Guqin,
    ];

    pub const ALL: [Self; 10] = [
        Self::Jian,
        Self::Dadao,
        Self::Qiang,
        Self::Tiegon,
        Self::Shuangbi,
        Self::Tieshan,
        Self::Chui,
        Self::Whip,
        Self::Guqin,
        Self::Unarmed,
    ];

    #[inline]
    #[must_use]
    pub const fn from_sim_weapon(w: jianghu_sim::combat_style::WeaponFamily) -> Self {
        match w {
            jianghu_sim::combat_style::WeaponFamily::Jian => Self::Jian,
            jianghu_sim::combat_style::WeaponFamily::Dadao => Self::Dadao,
            jianghu_sim::combat_style::WeaponFamily::Qiang => Self::Qiang,
            jianghu_sim::combat_style::WeaponFamily::Tieshan => Self::Tieshan,
            jianghu_sim::combat_style::WeaponFamily::Tiegon => Self::Tiegon,
            jianghu_sim::combat_style::WeaponFamily::Shuangbi => Self::Shuangbi,
            jianghu_sim::combat_style::WeaponFamily::Unarmed => Self::Unarmed,
        }
    }

    #[inline]
    #[must_use]
    pub const fn from_weapon_class(c: jianghu_core::WeaponClass) -> Self {
        match c {
            jianghu_core::WeaponClass::Jian => Self::Jian,
            jianghu_core::WeaponClass::Dadao => Self::Dadao,
            jianghu_core::WeaponClass::Qiang => Self::Qiang,
            jianghu_core::WeaponClass::Tiegon => Self::Tiegon,
            jianghu_core::WeaponClass::Tieshan => Self::Tieshan,
            jianghu_core::WeaponClass::Shuangbi => Self::Shuangbi,
        }
    }

    #[inline]
    #[must_use]
    pub const fn from_vfx_weapon(w: jianghu_vfx::battle_catalog::WeaponFamily) -> Self {
        match w {
            jianghu_vfx::battle_catalog::WeaponFamily::Jian => Self::Jian,
            jianghu_vfx::battle_catalog::WeaponFamily::Dadao => Self::Dadao,
            jianghu_vfx::battle_catalog::WeaponFamily::Qiang => Self::Qiang,
            jianghu_vfx::battle_catalog::WeaponFamily::Tieshan => Self::Tieshan,
            jianghu_vfx::battle_catalog::WeaponFamily::Tiegon => Self::Tiegon,
            jianghu_vfx::battle_catalog::WeaponFamily::Shuangbi => Self::Shuangbi,
            jianghu_vfx::battle_catalog::WeaponFamily::Unarmed => Self::Unarmed,
        }
    }

    #[inline]
    #[must_use]
    pub const fn profile(self) -> WeaponCarryProfile {
        WeaponCarryProfile::for_family(self)
    }
}

impl From<jianghu_sim::combat_style::WeaponFamily> for WeaponLocoFamily {
    #[inline]
    fn from(value: jianghu_sim::combat_style::WeaponFamily) -> Self {
        Self::from_sim_weapon(value)
    }
}

impl From<jianghu_core::WeaponClass> for WeaponLocoFamily {
    #[inline]
    fn from(value: jianghu_core::WeaponClass) -> Self {
        Self::from_weapon_class(value)
    }
}

impl From<jianghu_vfx::battle_catalog::WeaponFamily> for WeaponLocoFamily {
    #[inline]
    fn from(value: jianghu_vfx::battle_catalog::WeaponFamily) -> Self {
        Self::from_vfx_weapon(value)
    }
}

/// Complete physical carriage & counter-balance profile for one [`WeaponLocoFamily`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponCarryProfile {
    pub family: WeaponLocoFamily,
    pub grip: WeaponGripMode,
    /// Physical weapon mass (`kg`) scaling CoM drop, shoulder loading, and spring inertia.
    pub mass_kg: f32,
    /// Extra grounded vertical CoM coil drop during armed run/sprint (`m`).
    pub com_drop_m: f32,
    /// Extra athletic forward thorax pitch during armed movement (`rad`).
    pub thorax_pitch_add_rad: f32,
    /// Contralateral spinal roll counter-balancing right-side weapon mass (`rad`, `+` tilts left).
    pub thorax_roll_counter_rad: f32,
    /// Oblique martial quarter-turn stance yaw (`rad`, `+` leads left shoulder slightly forward).
    pub thorax_yaw_stance_rad: f32,
    /// Right clavicle depression/load angle under weapon weight (`rad`, negative = loaded down).
    pub r_clavicle_load_rad: f32,
    /// Left clavicle counterbalance elevation (`rad`).
    pub l_clavicle_counter_rad: f32,
    /// Free left-arm swing amplitude multiplier (`> 1.0` amplifies 1H counter-swing).
    pub offhand_swing_scale: f32,
    /// Extra lateral abduction clearance on the free off-hand (`rad`).
    pub offhand_abd_add_rad: f32,
    /// Right-hand chest-local anchor `(right, fwd, up)` in calm Ready-Guard (Idle/Walk).
    pub r_ready_chest_rfu: [f32; 3],
    /// Right-hand chest-local anchor `(right, fwd, up)` at full athletic Sprint.
    pub r_sprint_chest_rfu: [f32; 3],
    /// Left-hand chest-local anchor `(right, fwd, up)` for `TwoHanded`/`DualWield` Ready-Guard.
    pub l_ready_chest_rfu: [f32; 3],
    /// Left-hand chest-local anchor `(right, fwd, up)` for `TwoHanded`/`DualWield` Sprint.
    pub l_sprint_chest_rfu: [f32; 3],
    /// Right-hand blend weight against relaxed locomotion arm (`0.0..=1.0`).
    pub r_hand_blend: f32,
    /// Left-hand blend weight against relaxed locomotion arm (`0.0` for 1H free arm, `> 0.7` for 2H/Dual).
    pub l_hand_blend: f32,
    /// 2nd-order stride-impulse spring natural frequency `wn` (`rad/s`; lower = heavier weapon inertia).
    pub spring_wn: f32,
    /// 2nd-order spring damping ratio `zeta` (`0.72..0.96`; higher = rock-steady 2H shaft!).
    pub spring_zeta: f32,
    /// Stride-coupled fore-aft surge amplitude (`m`).
    pub stride_surge_amp_m: f32,
    /// Stride-coupled vertical inertial bob amplitude (`m`).
    pub stride_bob_amp_m: f32,
    /// Right-wrist pitch bias at Ready-Guard (`rad`).
    pub wrist_ready_pitch_rad: f32,
    /// Right-wrist trailing pitch at Sprint (`rad`, negative = sleek trailing blade!).
    pub wrist_sprint_pitch_rad: f32,
    /// Stride/acceleration wrist inertia whip gain (`rad`).
    pub wrist_inertia_gain_rad: f32,
    /// Rotational angular-velocity turn/pivot blade trail gain (`rad / (rad/s)`).
    pub turn_trail_gain: f32,
    /// Maximum rotational blade trail/lead excursion (`rad`).
    pub turn_trail_max_rad: f32,
    /// Canonical character-space blade axis at calm Ready-Guard (unit vector).
    pub blade_dir_ready: Vec3,
    /// Canonical character-space blade axis at Sprint carriage (unit vector).
    pub blade_dir_sprint: Vec3,
}

impl WeaponCarryProfile {
    #[must_use]
    pub const fn for_family(family: WeaponLocoFamily) -> Self {
        match family {
            WeaponLocoFamily::Jian => Self {
                family,
                grip: WeaponGripMode::OneHanded,
                mass_kg: 1.15,
                com_drop_m: 0.014,
                thorax_pitch_add_rad: 0.048,
                thorax_roll_counter_rad: 0.028,
                thorax_yaw_stance_rad: 0.075,
                r_clavicle_load_rad: -0.032,
                l_clavicle_counter_rad: 0.045,
                offhand_swing_scale: 1.18,
                offhand_abd_add_rad: 0.045,
                r_ready_chest_rfu: [0.25, 0.30, -0.05],
                r_sprint_chest_rfu: [0.30, 0.16, -0.12],
                l_ready_chest_rfu: [-0.24, 0.18, -0.08],
                l_sprint_chest_rfu: [-0.28, 0.12, -0.10],
                r_hand_blend: 0.86,
                l_hand_blend: 0.0,
                spring_wn: 18.0,
                spring_zeta: 0.82,
                stride_surge_amp_m: 0.088,
                stride_bob_amp_m: 0.040,
                wrist_ready_pitch_rad: -0.14,
                wrist_sprint_pitch_rad: -0.44,
                wrist_inertia_gain_rad: 0.24,
                turn_trail_gain: 0.11,
                turn_trail_max_rad: 0.42,
                // Low-forward poised guard -> sleek Phantom Blade Zero low-outer-aft sprint trail!
                blade_dir_ready: Vec3::new(-0.28, 0.36, 0.89),
                blade_dir_sprint: Vec3::new(-0.34, -0.24, -0.91),
            },
            WeaponLocoFamily::Dadao => Self {
                family,
                grip: WeaponGripMode::OneHanded,
                mass_kg: 3.40,
                com_drop_m: 0.036,
                thorax_pitch_add_rad: 0.096,
                thorax_roll_counter_rad: 0.066,
                thorax_yaw_stance_rad: 0.095,
                r_clavicle_load_rad: -0.088,
                l_clavicle_counter_rad: 0.082,
                offhand_swing_scale: 1.24,
                offhand_abd_add_rad: 0.075,
                r_ready_chest_rfu: [0.28, 0.24, -0.10],
                r_sprint_chest_rfu: [0.34, 0.10, -0.16],
                l_ready_chest_rfu: [-0.26, 0.18, -0.06],
                l_sprint_chest_rfu: [-0.30, 0.14, -0.08],
                r_hand_blend: 0.90,
                l_hand_blend: 0.0,
                spring_wn: 11.5,
                spring_zeta: 0.86,
                stride_surge_amp_m: 0.072,
                stride_bob_amp_m: 0.048,
                wrist_ready_pitch_rad: -0.20,
                wrist_sprint_pitch_rad: -0.36,
                wrist_inertia_gain_rad: 0.20,
                turn_trail_gain: 0.14,
                turn_trail_max_rad: 0.46,
                blade_dir_ready: Vec3::new(-0.34, 0.24, 0.91),
                blade_dir_sprint: Vec3::new(-0.38, -0.18, -0.91),
            },
            WeaponLocoFamily::Qiang => Self {
                family,
                grip: WeaponGripMode::TwoHanded,
                mass_kg: 2.65,
                com_drop_m: 0.024,
                thorax_pitch_add_rad: 0.068,
                thorax_roll_counter_rad: 0.022,
                thorax_yaw_stance_rad: 0.132,
                r_clavicle_load_rad: -0.052,
                l_clavicle_counter_rad: 0.058,
                offhand_swing_scale: 1.0,
                offhand_abd_add_rad: 0.020,
                // Right rear anchor near hip, left lead hand forward guiding horizontal spear shaft!
                r_ready_chest_rfu: [0.24, 0.06, -0.14],
                r_sprint_chest_rfu: [0.26, 0.02, -0.16],
                l_ready_chest_rfu: [-0.08, 0.34, -0.05],
                l_sprint_chest_rfu: [-0.06, 0.36, -0.09],
                r_hand_blend: 0.92,
                l_hand_blend: 0.88,
                spring_wn: 14.0,
                spring_zeta: 0.95,
                stride_surge_amp_m: 0.044,
                stride_bob_amp_m: 0.018,
                wrist_ready_pitch_rad: -0.06,
                wrist_sprint_pitch_rad: -0.08,
                wrist_inertia_gain_rad: 0.07,
                turn_trail_gain: 0.08,
                turn_trail_max_rad: 0.28,
                blade_dir_ready: Vec3::new(0.28, 0.16, 0.95),
                blade_dir_sprint: Vec3::new(0.26, 0.12, 0.96),
            },
            WeaponLocoFamily::Tiegon => Self {
                family,
                grip: WeaponGripMode::TwoHanded,
                mass_kg: 3.80,
                com_drop_m: 0.034,
                thorax_pitch_add_rad: 0.082,
                thorax_roll_counter_rad: 0.032,
                thorax_yaw_stance_rad: 0.125,
                r_clavicle_load_rad: -0.074,
                l_clavicle_counter_rad: 0.048,
                offhand_swing_scale: 1.0,
                offhand_abd_add_rad: 0.025,
                r_ready_chest_rfu: [0.25, 0.08, -0.15],
                r_sprint_chest_rfu: [0.27, 0.04, -0.17],
                l_ready_chest_rfu: [-0.10, 0.32, -0.06],
                l_sprint_chest_rfu: [-0.08, 0.34, -0.10],
                r_hand_blend: 0.92,
                l_hand_blend: 0.90,
                spring_wn: 12.2,
                spring_zeta: 0.96,
                stride_surge_amp_m: 0.040,
                stride_bob_amp_m: 0.016,
                wrist_ready_pitch_rad: -0.08,
                wrist_sprint_pitch_rad: -0.10,
                wrist_inertia_gain_rad: 0.06,
                turn_trail_gain: 0.09,
                turn_trail_max_rad: 0.26,
                blade_dir_ready: Vec3::new(0.32, 0.18, 0.93),
                blade_dir_sprint: Vec3::new(0.30, 0.14, 0.94),
            },
            WeaponLocoFamily::Shuangbi => Self {
                family,
                grip: WeaponGripMode::DualWield,
                mass_kg: 0.90,
                com_drop_m: 0.026,
                thorax_pitch_add_rad: 0.086,
                thorax_roll_counter_rad: 0.0,
                thorax_yaw_stance_rad: 0.0,
                r_clavicle_load_rad: 0.020,
                l_clavicle_counter_rad: 0.020,
                offhand_swing_scale: 1.0,
                offhand_abd_add_rad: 0.055,
                r_ready_chest_rfu: [0.26, 0.26, -0.06],
                r_sprint_chest_rfu: [0.30, 0.06, -0.12],
                l_ready_chest_rfu: [-0.26, 0.24, -0.06],
                l_sprint_chest_rfu: [-0.30, 0.08, -0.12],
                r_hand_blend: 0.84,
                l_hand_blend: 0.82,
                spring_wn: 22.0,
                spring_zeta: 0.78,
                stride_surge_amp_m: 0.095,
                stride_bob_amp_m: 0.036,
                wrist_ready_pitch_rad: -0.18,
                wrist_sprint_pitch_rad: -0.50,
                wrist_inertia_gain_rad: 0.28,
                turn_trail_gain: 0.12,
                turn_trail_max_rad: 0.48,
                blade_dir_ready: Vec3::new(-0.22, 0.26, 0.94),
                blade_dir_sprint: Vec3::new(-0.28, -0.20, -0.94),
            },
            WeaponLocoFamily::Tieshan => Self {
                family,
                grip: WeaponGripMode::OneHanded,
                mass_kg: 0.85,
                com_drop_m: 0.004,
                thorax_pitch_add_rad: 0.016,
                thorax_roll_counter_rad: 0.014,
                thorax_yaw_stance_rad: 0.055,
                r_clavicle_load_rad: 0.018,
                l_clavicle_counter_rad: 0.022,
                offhand_swing_scale: 1.12,
                offhand_abd_add_rad: 0.030,
                r_ready_chest_rfu: [0.22, 0.30, -0.02],
                r_sprint_chest_rfu: [0.26, 0.20, -0.07],
                l_ready_chest_rfu: [-0.22, 0.12, -0.10],
                l_sprint_chest_rfu: [-0.26, 0.08, -0.12],
                r_hand_blend: 0.80,
                l_hand_blend: 0.0,
                spring_wn: 21.0,
                spring_zeta: 0.76,
                stride_surge_amp_m: 0.084,
                stride_bob_amp_m: 0.032,
                wrist_ready_pitch_rad: 0.10,
                wrist_sprint_pitch_rad: -0.24,
                wrist_inertia_gain_rad: 0.32,
                turn_trail_gain: 0.13,
                turn_trail_max_rad: 0.45,
                blade_dir_ready: Vec3::new(-0.18, 0.48, 0.86),
                blade_dir_sprint: Vec3::new(-0.26, 0.12, 0.96),
            },
            WeaponLocoFamily::Chui => Self {
                family,
                grip: WeaponGripMode::OneHanded,
                mass_kg: 4.60,
                com_drop_m: 0.044,
                thorax_pitch_add_rad: 0.114,
                thorax_roll_counter_rad: 0.084,
                thorax_yaw_stance_rad: 0.105,
                r_clavicle_load_rad: -0.112,
                l_clavicle_counter_rad: 0.098,
                offhand_swing_scale: 1.28,
                offhand_abd_add_rad: 0.095,
                r_ready_chest_rfu: [0.30, 0.20, -0.14],
                r_sprint_chest_rfu: [0.35, 0.08, -0.20],
                l_ready_chest_rfu: [-0.28, 0.18, -0.06],
                l_sprint_chest_rfu: [-0.32, 0.14, -0.08],
                r_hand_blend: 0.92,
                l_hand_blend: 0.0,
                spring_wn: 9.8,
                spring_zeta: 0.88,
                stride_surge_amp_m: 0.068,
                stride_bob_amp_m: 0.052,
                wrist_ready_pitch_rad: -0.28,
                wrist_sprint_pitch_rad: -0.42,
                wrist_inertia_gain_rad: 0.18,
                turn_trail_gain: 0.16,
                turn_trail_max_rad: 0.48,
                blade_dir_ready: Vec3::new(-0.32, -0.20, 0.93),
                blade_dir_sprint: Vec3::new(-0.40, -0.34, -0.85),
            },
            WeaponLocoFamily::Whip => Self {
                family,
                grip: WeaponGripMode::OneHanded,
                mass_kg: 1.05,
                com_drop_m: 0.016,
                thorax_pitch_add_rad: 0.052,
                thorax_roll_counter_rad: 0.024,
                thorax_yaw_stance_rad: 0.065,
                r_clavicle_load_rad: -0.024,
                l_clavicle_counter_rad: 0.044,
                offhand_swing_scale: 1.20,
                offhand_abd_add_rad: 0.065,
                r_ready_chest_rfu: [0.32, 0.22, -0.08],
                r_sprint_chest_rfu: [0.36, 0.10, -0.14],
                l_ready_chest_rfu: [-0.24, 0.16, -0.06],
                l_sprint_chest_rfu: [-0.28, 0.12, -0.08],
                r_hand_blend: 0.84,
                l_hand_blend: 0.0,
                spring_wn: 16.5,
                spring_zeta: 0.74,
                stride_surge_amp_m: 0.092,
                stride_bob_amp_m: 0.042,
                wrist_ready_pitch_rad: -0.18,
                wrist_sprint_pitch_rad: -0.46,
                wrist_inertia_gain_rad: 0.34,
                turn_trail_gain: 0.16,
                turn_trail_max_rad: 0.50,
                blade_dir_ready: Vec3::new(-0.45, -0.32, 0.83),
                blade_dir_sprint: Vec3::new(-0.48, -0.28, -0.83),
            },
            WeaponLocoFamily::Guqin => Self {
                family,
                grip: WeaponGripMode::TwoHanded,
                mass_kg: 3.10,
                com_drop_m: 0.012,
                thorax_pitch_add_rad: 0.032,
                thorax_roll_counter_rad: 0.018,
                thorax_yaw_stance_rad: 0.045,
                r_clavicle_load_rad: -0.042,
                l_clavicle_counter_rad: -0.030,
                offhand_swing_scale: 1.0,
                offhand_abd_add_rad: 0.015,
                // Horizontal hip/waist cradle across torso: left cradles neck, right supports soundbox!
                r_ready_chest_rfu: [0.18, 0.24, -0.16],
                r_sprint_chest_rfu: [0.20, 0.22, -0.17],
                l_ready_chest_rfu: [-0.18, 0.26, -0.10],
                l_sprint_chest_rfu: [-0.16, 0.24, -0.12],
                r_hand_blend: 0.90,
                l_hand_blend: 0.88,
                spring_wn: 13.0,
                spring_zeta: 0.96,
                stride_surge_amp_m: 0.026,
                stride_bob_amp_m: 0.014,
                wrist_ready_pitch_rad: 0.04,
                wrist_sprint_pitch_rad: 0.02,
                wrist_inertia_gain_rad: 0.05,
                turn_trail_gain: 0.06,
                turn_trail_max_rad: 0.22,
                blade_dir_ready: Vec3::new(0.86, 0.14, 0.49),
                blade_dir_sprint: Vec3::new(0.84, 0.12, 0.53),
            },
            WeaponLocoFamily::Unarmed => Self {
                family,
                grip: WeaponGripMode::Unarmed,
                mass_kg: 0.0,
                com_drop_m: 0.008,
                thorax_pitch_add_rad: 0.024,
                thorax_roll_counter_rad: 0.0,
                thorax_yaw_stance_rad: 0.040,
                r_clavicle_load_rad: 0.0,
                l_clavicle_counter_rad: 0.0,
                offhand_swing_scale: 1.06,
                offhand_abd_add_rad: 0.025,
                r_ready_chest_rfu: [0.22, 0.26, -0.04],
                r_sprint_chest_rfu: [0.24, 0.22, -0.06],
                l_ready_chest_rfu: [-0.22, 0.26, -0.04],
                l_sprint_chest_rfu: [-0.24, 0.22, -0.06],
                r_hand_blend: 0.42,
                l_hand_blend: 0.0,
                spring_wn: 20.0,
                spring_zeta: 0.85,
                stride_surge_amp_m: 0.075,
                stride_bob_amp_m: 0.030,
                wrist_ready_pitch_rad: 0.0,
                wrist_sprint_pitch_rad: 0.0,
                wrist_inertia_gain_rad: 0.18,
                turn_trail_gain: 0.08,
                turn_trail_max_rad: 0.28,
                blade_dir_ready: Vec3::Z,
                blade_dir_sprint: Vec3::Z,
            },
        }
    }
}

/// Diagnostic & downstream readout emitted every tick by [`WeaponLocoState::step`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponPoseReadout {
    pub weapon: WeaponLocoFamily,
    pub grip: WeaponGripMode,
    pub active_weight: f32,
    pub com_drop_m: f32,
    pub thorax_roll_counter_deg: f32,
    pub r_clavicle_load_deg: f32,
    pub turn_trail_deg: f32,
    pub wrist_pitch_deg: f32,
    /// Unit blade/shaft direction in character-local space (`+Z = forward`, `+Y = up`, `-X = right`).
    pub blade_dir_char: Vec3,
}

impl Default for WeaponPoseReadout {
    fn default() -> Self {
        Self {
            weapon: WeaponLocoFamily::Jian,
            grip: WeaponGripMode::OneHanded,
            active_weight: 0.0,
            com_drop_m: 0.0,
            thorax_roll_counter_deg: 0.0,
            r_clavicle_load_deg: 0.0,
            turn_trail_deg: 0.0,
            wrist_pitch_deg: 0.0,
            blade_dir_char: Vec3::Z,
        }
    }
}

/// Complete biomechanical modulation returned by [`WeaponLocoState::step`] into `gait_3rocker`.
#[derive(Clone, Copy, Debug)]
pub struct WeaponLocoOutput {
    pub active_w: f32,
    pub grip: WeaponGripMode,
    pub com_drop_m: f32,
    pub pelvis_pitch_add_rad: f32,
    pub thorax_pitch_add_rad: f32,
    pub thorax_roll_add_rad: f32,
    pub thorax_yaw_add_rad: f32,
    pub l_clavicle_elev_add_rad: f32,
    pub r_clavicle_elev_add_rad: f32,
    pub offhand_swing_scale: f32,
    pub offhand_abd_add_rad: f32,
    pub r_hand_blend: f32,
    pub l_hand_blend: f32,
    pub r_hand_target_chest_rfu: Vec3,
    pub l_hand_target_chest_rfu: Vec3,
    pub r_wrist_pitch_add_rad: f32,
    pub l_wrist_pitch_add_rad: f32,
    pub r_finger_curl_add: f32,
    pub l_finger_curl_add: f32,
    pub readout: WeaponPoseReadout,
}

impl Default for WeaponLocoOutput {
    fn default() -> Self {
        Self {
            active_w: 0.0,
            grip: WeaponGripMode::OneHanded,
            com_drop_m: 0.0,
            pelvis_pitch_add_rad: 0.0,
            thorax_pitch_add_rad: 0.0,
            thorax_roll_add_rad: 0.0,
            thorax_yaw_add_rad: 0.0,
            l_clavicle_elev_add_rad: 0.0,
            r_clavicle_elev_add_rad: 0.0,
            offhand_swing_scale: 1.0,
            offhand_abd_add_rad: 0.0,
            r_hand_blend: 0.0,
            l_hand_blend: 0.0,
            r_hand_target_chest_rfu: Vec3::new(0.25, 0.25, -0.08),
            l_hand_target_chest_rfu: Vec3::new(-0.22, 0.18, -0.08),
            r_wrist_pitch_add_rad: 0.0,
            l_wrist_pitch_add_rad: 0.0,
            r_finger_curl_add: 0.0,
            l_finger_curl_add: 0.0,
            readout: WeaponPoseReadout::default(),
        }
    }
}

/// Persistent zero-allocation 2nd-order damped spring-pendulum state for armed locomotion (`Copy` POD).
#[derive(Clone, Copy, Debug)]
pub struct WeaponLocoState {
    pub hand_bob_y: f32,
    pub hand_bob_vel: f32,
    pub hand_surge_z: f32,
    pub hand_surge_vel: f32,
    pub hand_lat_x: f32,
    pub hand_lat_vel: f32,
    pub wrist_pitch: f32,
    pub wrist_pitch_vel: f32,
    pub turn_trail_rad: f32,
    pub turn_trail_vel: f32,
    pub decel_carry_z: f32,
    pub decel_carry_vel: f32,
    pub last_weapon: WeaponLocoFamily,
}

impl Default for WeaponLocoState {
    fn default() -> Self {
        Self {
            hand_bob_y: 0.0,
            hand_bob_vel: 0.0,
            hand_surge_z: 0.0,
            hand_surge_vel: 0.0,
            hand_lat_x: 0.0,
            hand_lat_vel: 0.0,
            wrist_pitch: 0.0,
            wrist_pitch_vel: 0.0,
            turn_trail_rad: 0.0,
            turn_trail_vel: 0.0,
            decel_carry_z: 0.0,
            decel_carry_vel: 0.0,
            last_weapon: WeaponLocoFamily::Jian,
        }
    }
}

impl WeaponLocoState {
    /// Steps all 2nd-order stride-impulse, turn-trail, and deceleration springs and returns the
    /// complete weaponized upper-body & spine modulation (`0` heap allocations).
    ///
    /// When `martial_w <= 1e-4`, springs smoothly relax to zero and an exact neutral
    /// [`WeaponLocoOutput`] is returned so unarmed locomotion remains bit-exact untouched!
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        weapon: WeaponLocoFamily,
        martial_w: f32,
        phi: f32,
        raw_arm_sin: f32,
        gb: f32,
        run_ratio: f32,
        pivot_w: f32,
        facing_omega: f32,
        accel_fwd: f32,
        idle_breath: f32,
        dt: f32,
    ) -> WeaponLocoOutput {
        let dt_c = dt.clamp(1.0 / 240.0, 1.0 / 15.0);
        let w = martial_w.clamp(0.0, 1.0);
        self.last_weapon = weapon;

        if w <= 1e-4 {
            let decay = (-14.0 * dt_c).exp();
            self.hand_bob_y *= decay;
            self.hand_bob_vel *= decay;
            self.hand_surge_z *= decay;
            self.hand_surge_vel *= decay;
            self.hand_lat_x *= decay;
            self.hand_lat_vel *= decay;
            self.wrist_pitch *= decay;
            self.wrist_pitch_vel *= decay;
            self.turn_trail_rad *= decay;
            self.turn_trail_vel *= decay;
            self.decel_carry_z *= decay;
            self.decel_carry_vel *= decay;
            return WeaponLocoOutput {
                readout: WeaponPoseReadout {
                    weapon,
                    grip: weapon.profile().grip,
                    ..Default::default()
                },
                ..Default::default()
            };
        }

        let prof = weapon.profile();
        let move_w = smoothstep(gb / 0.42);
        let sprint_w = smoothstep((run_ratio - 0.12) / 0.88);
        let idle_w = 1.0 - move_w;

        // 1. Foot-strike stride impulses (Heel-Strike vertical compression + contralateral fore-aft surge).
        let bob_wave = (2.0 * TAU * (phi - 0.50)).cos();
        let stride_wave = -raw_arm_sin;
        let bob_target = prof.stride_bob_amp_m
            * (0.45 + 0.55 * run_ratio)
            * bob_wave
            * move_w
            * (1.0 - 0.55 * pivot_w)
            + 0.048 * idle_breath * idle_w;
        let surge_target = prof.stride_surge_amp_m
            * (0.45 + 0.55 * run_ratio)
            * stride_wave
            * move_w
            * (1.0 - 0.50 * pivot_w)
            + 0.046 * idle_breath * idle_w;
        let lat_target = (0.022 * stride_wave * move_w + 0.018 * idle_breath * idle_w)
            * match prof.grip {
                WeaponGripMode::TwoHanded => 0.35,
                _ => 1.0,
            };

        // 2. Angular-velocity rotational blade trail/lead on banked turns & Pivot180 + stop deceleration inertia.
        let turn_target = (-(facing_omega * prof.turn_trail_gain)
            - facing_omega.signum()
                * 0.18
                * pivot_w
                * if facing_omega.abs() > 0.08 { 1.0 } else { 0.0 })
        .clamp(-prof.turn_trail_max_rad, prof.turn_trail_max_rad);
        // Braking deceleration carries weapon slightly forward-upward before spring settles cleanly to guard.
        let decel_target = ((-accel_fwd * 0.0075).clamp(-0.022, 0.042))
            * (0.45 + 0.55 * (prof.mass_kg / 3.0).clamp(0.3, 1.5))
            * (1.0 - 0.45 * pivot_w);

        let wrist_base = prof.wrist_ready_pitch_rad
            + (prof.wrist_sprint_pitch_rad - prof.wrist_ready_pitch_rad) * sprint_w * move_w;
        let wrist_target = (wrist_base
            + prof.wrist_inertia_gain_rad * (-bob_wave * 0.55 + stride_wave * 0.45) * move_w
            + decel_target * 2.2
            + 0.058 * idle_breath * idle_w)
            .clamp(-0.56, 0.48);

        // Step unconditionally stable implicit-Euler 2nd-order damped oscillators (<= 1/120 s substeps).
        let substeps = (dt_c * 120.0).ceil().clamp(1.0, 8.0) as u32;
        let h = dt_c / substeps as f32;
        for _ in 0..substeps {
            step_implicit_spring(
                &mut self.hand_bob_y,
                &mut self.hand_bob_vel,
                bob_target,
                prof.spring_wn,
                prof.spring_zeta,
                h,
            );
            step_implicit_spring(
                &mut self.hand_surge_z,
                &mut self.hand_surge_vel,
                surge_target,
                prof.spring_wn * 0.95,
                prof.spring_zeta,
                h,
            );
            step_implicit_spring(
                &mut self.hand_lat_x,
                &mut self.hand_lat_vel,
                lat_target,
                prof.spring_wn,
                prof.spring_zeta.max(0.85),
                h,
            );
            step_implicit_spring(
                &mut self.wrist_pitch,
                &mut self.wrist_pitch_vel,
                wrist_target,
                (prof.spring_wn * 1.15).clamp(11.0, 26.0),
                prof.spring_zeta,
                h,
            );
            step_implicit_spring(
                &mut self.turn_trail_rad,
                &mut self.turn_trail_vel,
                turn_target,
                14.5,
                0.88,
                h,
            );
            step_implicit_spring(
                &mut self.decel_carry_z,
                &mut self.decel_carry_vel,
                decel_target,
                12.5,
                0.92,
                h,
            );
        }

        // 3. Assemble weapon-mass CoM & spine counterbalance offsets (tapered softly at Idle so Idle stays crisp).
        let dynamic_w = w * (0.28 + 0.72 * move_w);
        let com_drop_m = prof.com_drop_m
            * w
            * (0.20 + 0.80 * (move_w * (0.45 + 0.55 * run_ratio)).max(pivot_w * 0.65));
        let thorax_pitch_add_rad =
            prof.thorax_pitch_add_rad * dynamic_w * (0.40 + 0.60 * run_ratio);
        let pelvis_pitch_add_rad = thorax_pitch_add_rad * 0.44;
        // Positive roll tilts left to counterbalance right-hand heavy Dadao/Chui mass!
        let thorax_roll_add_rad = prof.thorax_roll_counter_rad * w * (0.55 + 0.45 * move_w);
        let thorax_yaw_add_rad = prof.thorax_yaw_stance_rad * w * (1.0 - 0.45 * pivot_w)
            + self.turn_trail_rad * 0.16 * w;
        let r_clavicle_elev_add_rad = prof.r_clavicle_load_rad * w * (0.65 + 0.35 * move_w);
        let l_clavicle_elev_add_rad = prof.l_clavicle_counter_rad * w * (0.50 + 0.50 * move_w);

        // 4. Compute chest-local `(right, fwd, up)` targets for right weapon hand & left support/dual hand.
        let r_base = Vec3::from_array(prof.r_ready_chest_rfu)
            .lerp(Vec3::from_array(prof.r_sprint_chest_rfu), sprint_w * move_w);
        // Rotational turn trail sweeps weapon outward cleanly so rapid pivots clear thighs & robes!
        let trail_out_r = self.turn_trail_rad.abs() * 0.11 + 0.04 * pivot_w;
        let trail_fwd_r = self.turn_trail_rad * 0.14;
        let r_target_rfu = Vec3::new(
            (r_base.x + self.hand_lat_x + trail_out_r).clamp(0.14, 0.44),
            (r_base.y + self.hand_surge_z + self.decel_carry_z + trail_fwd_r).clamp(-0.08, 0.42),
            (r_base.z + self.hand_bob_y + 0.015 * self.decel_carry_z.max(0.0)).clamp(-0.26, -0.01),
        );

        let l_base = Vec3::from_array(prof.l_ready_chest_rfu)
            .lerp(Vec3::from_array(prof.l_sprint_chest_rfu), sprint_w * move_w);
        let l_target_rfu = match prof.grip {
            WeaponGripMode::TwoHanded => {
                // Two-handed shaft/instrument coupling: left hand tracks right-hand vertical bob
                // and subtle surge in-phase so the rigid shaft stays rock-steady level!
                Vec3::new(
                    (l_base.x + self.hand_lat_x * 0.65 - self.turn_trail_rad * 0.10)
                        .clamp(-0.34, 0.04),
                    (l_base.y + self.hand_surge_z * 0.68 + self.decel_carry_z * 0.85)
                        .clamp(0.08, 0.42),
                    (l_base.z + self.hand_bob_y * 0.88).clamp(-0.22, -0.01),
                )
            }
            WeaponGripMode::DualWield => {
                // Dual-wield Shuangbi: contralateral agile sprint pump on the left blade!
                Vec3::new(
                    (l_base.x - self.hand_lat_x - trail_out_r * 0.85).clamp(-0.42, -0.14),
                    (l_base.y - self.hand_surge_z * 0.92 + self.decel_carry_z * 0.75
                        - trail_fwd_r * 0.75)
                        .clamp(-0.06, 0.40),
                    (l_base.z - self.hand_bob_y * 0.65).clamp(-0.24, -0.01),
                )
            }
            WeaponGripMode::OneHanded | WeaponGripMode::Unarmed => l_base,
        };

        // 5. Compute canonical character-space blade/shaft direction for telemetry & pitch-stability checks.
        let blade_base = prof
            .blade_dir_ready
            .normalize_or(Vec3::Z)
            .lerp(
                prof.blade_dir_sprint.normalize_or(Vec3::Z),
                sprint_w * move_w,
            )
            .normalize_or(Vec3::Z);
        let blade_dir_char = if prof.grip == WeaponGripMode::TwoHanded {
            // Two-handed shaft vector derives directly from right anchor -> left lead grip!
            let r_char = Vec3::new(-r_target_rfu.x, r_target_rfu.z, r_target_rfu.y);
            let l_char = Vec3::new(-l_target_rfu.x, l_target_rfu.z, l_target_rfu.y);
            (l_char - r_char).normalize_or(blade_base)
        } else {
            let sway_q = Quat::from_euler(
                EulerRot::YXZ,
                self.turn_trail_rad * 0.75,
                (self.wrist_pitch - wrist_base) * 0.55,
                0.0,
            );
            (sway_q * blade_base).normalize_or(blade_base)
        };

        let offhand_swing_scale = 1.0 + (prof.offhand_swing_scale - 1.0) * w;
        let offhand_abd_add_rad = prof.offhand_abd_add_rad * w * (0.45 + 0.55 * move_w);
        let r_finger_curl_add = 0.36 * w;
        let l_finger_curl_add = match prof.grip {
            WeaponGripMode::TwoHanded | WeaponGripMode::DualWield => 0.34 * w,
            _ => 0.0,
        };
        let l_wrist_pitch_add_rad = match prof.grip {
            WeaponGripMode::TwoHanded => self.wrist_pitch * 0.65 * w,
            WeaponGripMode::DualWield => self.wrist_pitch * 0.90 * w,
            _ => 0.0,
        };

        let readout = WeaponPoseReadout {
            weapon,
            grip: prof.grip,
            active_weight: w,
            com_drop_m,
            thorax_roll_counter_deg: thorax_roll_add_rad.to_degrees(),
            r_clavicle_load_deg: r_clavicle_elev_add_rad.to_degrees(),
            turn_trail_deg: self.turn_trail_rad.to_degrees(),
            wrist_pitch_deg: self.wrist_pitch.to_degrees(),
            blade_dir_char,
        };

        // Wave-25 Pass-2/Pass-3 (`P2-9` + `P3-5`): Gently ease weapon hand IK authority (`-30%`)
        // during pure stationary Idle so `athletic_posture`'s organic breathing elbow wave composes
        // naturally with armed poise (`idle_elbow_organic_std_deg >= 0.50°` live across all weapons!)
        // while staying 100% locked moving!
        let idle_hand_relax = 1.0 - 0.30 * idle_w;
        WeaponLocoOutput {
            active_w: w,
            grip: prof.grip,
            com_drop_m,
            pelvis_pitch_add_rad,
            thorax_pitch_add_rad,
            thorax_roll_add_rad,
            thorax_yaw_add_rad,
            l_clavicle_elev_add_rad,
            r_clavicle_elev_add_rad,
            offhand_swing_scale,
            offhand_abd_add_rad,
            r_hand_blend: prof.r_hand_blend * w * idle_hand_relax,
            l_hand_blend: prof.l_hand_blend * w * idle_hand_relax,
            r_hand_target_chest_rfu: r_target_rfu,
            l_hand_target_chest_rfu: l_target_rfu,
            r_wrist_pitch_add_rad: self.wrist_pitch * w,
            l_wrist_pitch_add_rad,
            r_finger_curl_add,
            l_finger_curl_add,
            readout,
        }
    }
}

#[cfg(test)]
mod w25p2_weapon_loco_tests {
    use super::*;
    use crate::loco_sota::{
        FlatGroundSampler, LocoInput, LocoIntent, LocoSotaController, MotionDatabase,
    };

    #[test]
    fn w25p2_weapon_loco_armed_idle_elbow_organic_std_above_floor() {
        let db = MotionDatabase::build();
        let ground = FlatGroundSampler::default();
        for family in [
            WeaponLocoFamily::Jian,
            WeaponLocoFamily::Dadao,
            WeaponLocoFamily::Qiang,
            WeaponLocoFamily::Shuangbi,
        ] {
            let mut ctrl = LocoSotaController::for_hm08(1.0);
            ctrl.set_weapon_family(family);
            let mut r_elbows = Vec::new();
            for tick in 0..360u64 {
                let input = LocoInput {
                    tick,
                    dt_s: 1.0 / 60.0,
                    intent: LocoIntent::Idle,
                    martial_carry_weight: 1.0,
                    ..Default::default()
                };
                let _ = ctrl.step(&input, &db, &ground);
                if tick >= 60 {
                    r_elbows.push(ctrl.last_sample.r_elbow_flex_deg);
                }
            }
            let mean = r_elbows.iter().copied().sum::<f32>() / r_elbows.len() as f32;
            let var = r_elbows
                .iter()
                .map(|&v| (v - mean) * (v - mean))
                .sum::<f32>()
                / r_elbows.len() as f32;
            let std_deg = var.sqrt();
            assert!(
                std_deg >= 0.55,
                "P2-9: armed Idle ({family:?}) right elbow organic std must exceed 0.55° (gate floor 0.40°), got {std_deg:.3}°"
            );
        }
    }
}
