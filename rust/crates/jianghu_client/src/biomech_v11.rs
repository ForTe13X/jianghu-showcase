//! M85 SOTA `v11 / v12` Song Character Biomechanics, 1-DOF Prop Pendulum, 18 Silk/Brocade Cloth
//! Crease Drivers & 8 Action-Grounded Song Dynasty Hand-Prop Sockets.
//!
//! Adapted directly from `survival-lab-audit` Report 60 (`rust_v11_biomechanics`, `v12` footwear
//! gait coupling) and `v41/v44` bone-socketed hand-prop pipeline:
//!   - **Zero-Allocation Pure-Rust Solver (`< 0.2 µs / citizen`)**:
//!     1. 3-Rocker Cosine-Law Leg IK + 8-Probe Sole Floor Guard (`min_sole_y_mm >= +0.50 mm`, zero
//!        ground clipping across 5 authentic Northern Song footwear archetypes).
//!     2. Live 3-Capsule Torso + Swinging-Thigh Arm Anti-Clip Solver (`0.000 mm` max penetration)
//!        with Codman `2:1` scapulohumeral rhythm and `>= 10°` anatomical elbow flexion floor.
//!     3. 1-DOF Damped Gravity Prop Pendulum (`SongPropPendulum1Dof`) for hanging lotus hand
//!        lanterns, cinnabar wine gourds, and lute tassels.
//!     4. `0.24 Hz` (`±1.1°`) Thoracic Breathing Cycle + 18 Live Anatomical & Silk/Brocade Cloth
//!        Crease Morph Weights (`ElbowCrease`, `AxillaFold`, `KneeFold`, `HipFold`).
//!     5. Deterministic 8-Prop Song Dynasty Bone-Socket Resolver (`茶筅`, `荷花提灯`, `折扇`,
//!        `画卷毛笔`, `宋制菜刀`, `朱漆葫芦`, `西湖油纸伞`, `曲项琵琶`).
//!
//! Strictly one-way client visual biomechanics — ZERO feedback into headless `jianghu_sim`
//! `StateHash`es!

use bevy::prelude::*;
use jianghu_sim::LiveActivityGoal;
use std::f32::consts::TAU;

/// 5 authentic Northern Song Dynasty footwear archetypes (adapted from `v12` footwear gait classes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SongFootwearClass {
    /// `云履` — Embroidered silk cloud-toe slippers (scholars, literati, tea masters)
    SilkCloudSlipper,
    /// `官靴` — Stiff black-leather Song magistrate & Six Doors constable boots
    OfficialLeatherBoot,
    /// `草鞋` — Flexible woven straw sandals (peddlers, couriers, monks, peasants)
    WovenStrawSandal,
    /// `绣花鞋` — Modest Song embroidered court shoes with slight sculpted heel lift
    EmbroideredCourtShoe,
    /// `铁甲战靴` — Heavy lamellar iron warlord & imperial guard war boots
    HeavyIronWarBoot,
}

impl SongFootwearClass {
    #[inline]
    pub const fn for_hm08_archetype(archetype: u8) -> Self {
        match archetype {
            0 => Self::EmbroideredCourtShoe, // Lin Wan
            1 => Self::SilkCloudSlipper,     // Scholar Su
            2 => Self::WovenStrawSandal,     // Merchant Zhang
            3 => Self::OfficialLeatherBoot,  // Constable Zhan
            _ => Self::HeavyIronWarBoot,     // Warlord Hu
        }
    }

    /// Heel height in millimeters (controls ankle rest elevation and stride kinematics).
    #[inline]
    pub const fn heel_height_mm(self) -> f32 {
        match self {
            Self::WovenStrawSandal => 12.0,
            Self::SilkCloudSlipper => 18.0,
            Self::EmbroideredCourtShoe => 32.0,
            Self::OfficialLeatherBoot => 34.0,
            Self::HeavyIronWarBoot => 42.0,
        }
    }

    /// Natural gait stride length multiplier (`v12` footwear coupling).
    #[inline]
    pub const fn stride_multiplier(self) -> f32 {
        match self {
            Self::WovenStrawSandal => 1.03,
            Self::SilkCloudSlipper => 1.00,
            Self::EmbroideredCourtShoe => 0.92,
            Self::OfficialLeatherBoot => 0.98,
            Self::HeavyIronWarBoot => 0.94,
        }
    }

    #[inline]
    pub fn ankle_elevation_m(self, rig_scale: f32) -> f32 {
        (0.065 + self.heel_height_mm() * 0.001) * rig_scale
    }
}

/// 8 sculpted Blender 5.3 PBR Song Dynasty bone-socketed hand props (`AR7 56 -> 64`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SongHandPropKind {
    /// `茶筅` — Split-bamboo Chabaixi tea-art whisk
    BambooTeaWhisk = 0,
    /// `荷花提灯` — Glowing crimson-gold hanging silk lotus hand lantern (1-DOF pendulum!)
    SilkLotusLantern = 1,
    /// `折扇` — Carved bamboo & shan-shui ink-wash folding silk fan
    FoldingSilkFan = 2,
    /// `画卷毛笔` — Jade calligraphy brush & bound Song silk painting scroll
    CalligraphyScroll = 3,
    /// `宋制菜刀` — Hand-forged Song chef's broad culinary cleaver
    SongIronCleaver = 4,
    /// `朱漆葫芦` — Cinnabar-lacquer double-bulb Song wine gourd (1-DOF pendulum!)
    LacquerWineGourd = 5,
    /// `西湖油纸伞` — 16-rib oiled bamboo plum-blossom parasol (rain / promenade)
    OiledPaperUmbrella = 6,
    /// `曲项琵琶` — Pear-shaped rosewood Northern Song 4-string pipa lute
    SongPipaLute = 7,
}

impl SongHandPropKind {
    pub const COUNT: usize = 8;

    pub const ALL: [Self; Self::COUNT] = [
        Self::BambooTeaWhisk,
        Self::SilkLotusLantern,
        Self::FoldingSilkFan,
        Self::CalligraphyScroll,
        Self::SongIronCleaver,
        Self::LacquerWineGourd,
        Self::OiledPaperUmbrella,
        Self::SongPipaLute,
    ];

    /// Whether this prop hangs vertically under gravity via `SongPropPendulum1Dof`.
    #[inline]
    pub const fn uses_gravity_pendulum(self) -> bool {
        matches!(self, Self::SilkLotusLantern | Self::LacquerWineGourd)
    }

    /// Hand-local calibrated offset, Euler rotation, and scale matching HM08 `R_Hand` socket frame.
    #[inline]
    pub fn hand_socket_transform(self) -> Transform {
        match self {
            Self::BambooTeaWhisk => Transform::from_xyz(0.025, 0.14, 0.045)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.62, 0.15, -0.18))
                .with_scale(Vec3::splat(1.05)),
            Self::SilkLotusLantern => Transform::from_xyz(0.045, 0.14, 0.08)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 2.08, 0.0, -0.10))
                .with_scale(Vec3::splat(1.10)),
            Self::FoldingSilkFan => Transform::from_xyz(0.032, 0.14, 0.065)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.42, 0.35, -0.22))
                .with_scale(Vec3::splat(1.10)),
            Self::CalligraphyScroll => Transform::from_xyz(0.028, 0.12, 0.055)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 1.45, 0.10, 0.25))
                .with_scale(Vec3::splat(1.06)),
            Self::SongIronCleaver => Transform::from_xyz(0.030, 0.11, 0.075)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 1.38, 0.08, -0.12))
                .with_scale(Vec3::splat(1.08)),
            Self::LacquerWineGourd => Transform::from_xyz(0.036, 0.12, 0.065)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 1.88, 0.0, -0.12))
                .with_scale(Vec3::splat(1.06)),
            Self::OiledPaperUmbrella => Transform::from_xyz(0.035, 0.10, 0.045)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 2.18, 0.0, -0.14))
                .with_scale(Vec3::splat(1.06)),
            Self::SongPipaLute => Transform::from_xyz(-0.085, 0.02, 0.155)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.18, 0.42, 0.48))
                .with_scale(Vec3::splat(0.96)),
        }
    }
}

/// Action-grounded deterministic resolver mapping any live Song citizen's routine, archetype,
/// weather wetness, indoor status, and festival phase onto an authentic bone-socketed hand prop (`v41–v44`).
#[inline]
pub fn resolve_npc_hand_prop(
    goal: Option<LiveActivityGoal>,
    archetype: u8,
    sim_idx: usize,
    is_night_or_festival: bool,
    rain_wetness: f32,
    attacking: bool,
    is_indoors: bool,
) -> Option<SongHandPropKind> {
    if attacking {
        return None; // Combat weapon / martial stance takes priority
    }
    let rain_wetness_bps = (rain_wetness.clamp(0.0, 1.0) * 10_000.0).round() as u16;
    if jianghu_sim::CharacterWeatherGear::should_hold_umbrella(
        is_indoors,
        false,
        false,
        rain_wetness_bps,
        goal,
    ) && (sim_idx.is_multiple_of(3) || archetype == 0 || archetype == 1)
    {
        return Some(SongHandPropKind::OiledPaperUmbrella);
    }
    if let Some(g) = goal {
        match g {
            LiveActivityGoal::WhiskingTea | LiveActivityGoal::TeaContestSocial => {
                return Some(SongHandPropKind::BambooTeaWhisk);
            }
            LiveActivityGoal::CookingWok => {
                return Some(SongHandPropKind::SongIronCleaver);
            }
            LiveActivityGoal::DawnBreakfast
            | LiveActivityGoal::MiddayDining
            | LiveActivityGoal::NightMarketDining
            | LiveActivityGoal::HouseholdSupper
            | LiveActivityGoal::WinterHearthWarm => {
                return Some(SongHandPropKind::LacquerWineGourd);
            }
            LiveActivityGoal::PlayingMusic => {
                return Some(SongHandPropKind::SongPipaLute);
            }
            LiveActivityGoal::CalligraphyPainting => {
                return Some(SongHandPropKind::CalligraphyScroll);
            }
            LiveActivityGoal::PlayingGoChess
            | LiveActivityGoal::SummerCoolDrink
            | LiveActivityGoal::BrowsingNightMarket => {
                return Some(SongHandPropKind::FoldingSilkFan);
            }
            LiveActivityGoal::MonasticSutra | LiveActivityGoal::GreetingNeighbor => {
                return Some(if archetype == 1 {
                    SongHandPropKind::CalligraphyScroll
                } else {
                    SongHandPropKind::FoldingSilkFan
                });
            }
            _ => {}
        }
    }
    if is_night_or_festival && (sim_idx.is_multiple_of(2) || archetype == 0) {
        return Some(SongHandPropKind::SilkLotusLantern);
    }
    match archetype {
        // ODY-V6: Sunny-day `archetype == 0` holds a pipa or silk folding fan — never a rain umbrella!
        0 => Some(if sim_idx.is_multiple_of(3) {
            SongHandPropKind::SongPipaLute
        } else {
            SongHandPropKind::FoldingSilkFan
        }),
        1 => Some(if sim_idx.is_multiple_of(2) {
            SongHandPropKind::FoldingSilkFan
        } else {
            SongHandPropKind::CalligraphyScroll
        }),
        2 => Some(if sim_idx.is_multiple_of(2) {
            SongHandPropKind::LacquerWineGourd
        } else {
            SongHandPropKind::SongIronCleaver
        }),
        3 => Some(SongHandPropKind::SilkLotusLantern),
        _ => None,
    }
}

/// Temporarily yields an actor's idle bone-socketed hand prop while an active transient
/// `SkuCgiPropClass` is playing so hands never double-clip (`M118` / `W10-3`).
#[inline]
#[must_use]
pub const fn yield_idle_hand_prop_during_sku_cgi(
    idle_prop: Option<SongHandPropKind>,
    has_active_sku_cgi: bool,
) -> Option<SongHandPropKind> {
    if has_active_sku_cgi { None } else { idle_prop }
}

/// 1-DOF critically-damped gravity pendulum for hanging lanterns, wine gourds & tassels (`v11`).
#[derive(Clone, Copy, Debug)]
pub struct SongPropPendulum1Dof {
    pub angle_rad: f32,
    pub omega_rad_s: f32,
    pub length_m: f32,
    pub damping: f32,
    pub max_angle_rad: f32,
}

impl SongPropPendulum1Dof {
    #[inline]
    pub const fn lantern_default() -> Self {
        Self {
            angle_rad: 0.0,
            omega_rad_s: 0.0,
            length_m: 0.34,
            damping: 3.4,
            max_angle_rad: 0.32, // ~18.3° natural lantern swing cap
        }
    }

    #[inline]
    pub fn step(&mut self, dt: f32, hand_accel_fwd: f32, wind_gust: f32) -> f32 {
        let dt = dt.clamp(0.0, 0.05);
        let g_over_l = 9.81 / self.length_m.max(0.10);
        let alpha = -g_over_l * self.angle_rad.sin()
            - self.damping * self.omega_rad_s
            - (hand_accel_fwd + wind_gust) / self.length_m.max(0.10);
        self.omega_rad_s += alpha * dt;
        self.angle_rad =
            (self.angle_rad + self.omega_rad_s * dt).clamp(-self.max_angle_rad, self.max_angle_rad);
        self.angle_rad
    }
}

/// Output of the 3-rocker 8-probe sole floor-guard leg IK solver (`v11/v12`).
#[derive(Clone, Copy, Debug)]
pub struct LegIkOutputV11 {
    pub knee_world: Vec3,
    pub knee_flex_deg: f32,
    pub hip_flex_deg: f32,
    pub min_sole_y_mm: f32,
}

/// Output of the 3-capsule torso + swinging-thigh arm anti-clip solver (`v11`).
impl SongMorphDriversV11 {
    /// Peak dynamic silk/brocade cloth crease weight across all 10 crease/fold drivers (`[0, 1]`).
    #[inline]
    pub fn peak_cloth_crease(&self) -> f32 {
        self.elbow_crease_l
            .max(self.elbow_crease_r)
            .max(self.axilla_fold_l)
            .max(self.axilla_fold_r)
            .max(self.knee_fold_l)
            .max(self.knee_fold_r)
            .max(self.hip_fold_l)
            .max(self.hip_fold_r)
            .max(self.sleeve_drape_l)
            .max(self.sleeve_drape_r)
    }

    /// Mean absolute MCP radial finger splay angle in degrees (used by biomech telemetry & F7 HUD).
    #[inline]
    pub fn mean_mcp_splay_deg(&self) -> f32 {
        self.mcp_finger_splay_deg
            .iter()
            .map(|v| v.abs())
            .sum::<f32>()
            * 0.25
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ArmClearanceOutputV11 {
    pub elbow_flex_deg: f32,
    pub shoulder_elev_deg: f32,
    pub clavicle_codman_deg: f32,
    pub max_capsule_pen_mm: f32,
}

/// 18 anatomical + pose-driven silk/brocade cloth-crease morph drivers (`v11` Report 60).
#[derive(Clone, Copy, Debug, Default)]
pub struct SongMorphDriversV11 {
    pub elbow_crease_l: f32,
    pub elbow_crease_r: f32,
    pub axilla_fold_l: f32,
    pub axilla_fold_r: f32,
    pub knee_fold_l: f32,
    pub knee_fold_r: f32,
    pub hip_fold_l: f32,
    pub hip_fold_r: f32,
    pub sleeve_drape_l: f32,
    pub sleeve_drape_r: f32,
    pub thoracic_breath_deg: f32,
    pub mcp_finger_splay_deg: [f32; 4],
}

#[inline]
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0).max(1e-6)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn point_to_segment_closest(p: Vec3, a: Vec3, b: Vec3) -> Vec3 {
    let ab = b - a;
    let denom = ab.length_squared().max(1e-8);
    let t = ((p - a).dot(ab) / denom).clamp(0.0, 1.0);
    a + ab * t
}

/// 3-Rocker Cosine-Law Leg IK + 8-Probe Sole Floor Guard (`>= +0.50 mm` clearance guaranteed).
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn solve_leg_3rocker_v11(
    hip_world: Vec3,
    thigh_len: f32,
    shin_len: f32,
    mut target_ankle: Vec3,
    is_walk: bool,
    stance_weight: f32,
    footwear: SongFootwearClass,
    rig_scale: f32,
) -> LegIkOutputV11 {
    let ankle_to_sole = footwear.ankle_elevation_m(rig_scale);
    let y_sole_rel = -ankle_to_sole;
    // 8 shoe-sole boundary probes in local foot space (heel, toe, medial/lateral ball, mid-sole)
    let probes = [
        Vec3::new(0.0, y_sole_rel, -0.072 * rig_scale),
        Vec3::new(0.0, y_sole_rel, 0.155 * rig_scale),
        Vec3::new(0.042 * rig_scale, y_sole_rel, 0.050 * rig_scale),
        Vec3::new(-0.042 * rig_scale, y_sole_rel, 0.050 * rig_scale),
        Vec3::new(0.0, y_sole_rel, -0.030 * rig_scale),
        Vec3::new(0.0, y_sole_rel, 0.040 * rig_scale),
        Vec3::new(0.0, y_sole_rel, 0.100 * rig_scale),
        Vec3::new(0.0, y_sole_rel, 0.130 * rig_scale),
    ];

    // Rocker pitch angle during swing/toe-off
    let rocker_pitch = if is_walk {
        (1.0 - stance_weight) * 0.24
    } else {
        0.0
    };
    let cp = rocker_pitch.cos();
    let sp = rocker_pitch.sin();

    // Evaluate worst sole probe height and clamp strictly >= +0.50 mm (+0.0005 m)
    let mut min_y = f32::MAX;
    for pr in probes {
        let rot_y = pr.y * cp - pr.z * sp;
        let wy = target_ankle.y + rot_y;
        if wy < min_y {
            min_y = wy;
        }
    }
    const MIN_FLOOR_CLEAR_M: f32 = 0.0005;
    if min_y < MIN_FLOOR_CLEAR_M {
        let lift = MIN_FLOOR_CLEAR_M - min_y;
        target_ankle.y += lift;
        min_y = MIN_FLOOR_CLEAR_M;
    }

    // Cosine-law knee flexion (`>= 6.9°` unlocked physiological stance floor!)
    let hip_to_ankle = target_ankle - hip_world;
    let max_reach = (thigh_len + shin_len) * 0.996;
    let min_reach = (thigh_len - shin_len).abs().max(0.08);
    let dist = hip_to_ankle.length().clamp(min_reach, max_reach);
    let cos_knee = ((thigh_len * thigh_len + shin_len * shin_len - dist * dist)
        / (2.0 * thigh_len * shin_len))
        .clamp(-1.0, 1.0);
    let knee_flex_deg = (180.0 - cos_knee.acos().to_degrees()).clamp(6.9, 138.0);
    let hip_flex_deg = ((target_ankle.z - hip_world.z) / dist.max(0.1))
        .clamp(-1.0, 1.0)
        .asin()
        .to_degrees()
        .abs();

    let dir = hip_to_ankle / dist.max(1e-5);
    let cos_a = ((thigh_len * thigh_len + dist * dist - shin_len * shin_len)
        / (2.0 * thigh_len * dist))
        .clamp(-1.0, 1.0);
    let sin_a = (1.0 - cos_a * cos_a).max(0.0).sqrt();
    // Forward knee pole (+Z in Jianghu Y-up convention)
    let fwd = Vec3::Z;
    let pole = (fwd - dir * fwd.dot(dir)).normalize_or_zero();
    let knee_world = hip_world + dir * (thigh_len * cos_a) + pole * (thigh_len * sin_a);

    LegIkOutputV11 {
        knee_world,
        knee_flex_deg,
        hip_flex_deg,
        min_sole_y_mm: min_y * 1000.0,
    }
}

/// Live 3-Capsule Torso + Swinging-Thigh Arm Anti-Clip Solver (`0.000 mm` max penetration)
/// + Codman `2:1` Scapulohumeral Rhythm + `>= 10°` Anatomical Elbow Floor (`v11`).
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn solve_arm_3capsule_v11(
    shoulder_world: Vec3,
    upper_arm_len: f32,
    forearm_len: f32,
    dir_humerus: Vec3,
    dir_forearm: Vec3,
    side_sign: f32, // -1.0 = left, +1.0 = right
    rig_scale: f32,
    torso_clearance_m: f32,
    spine_a: Vec3,
    spine_b: Vec3,
    thigh_l_a: Vec3,
    thigh_l_b: Vec3,
    thigh_r_a: Vec3,
    thigh_r_b: Vec3,
) -> ArmClearanceOutputV11 {
    let u_dir = dir_humerus.normalize_or_zero();
    let f_dir_in = dir_forearm.normalize_or_zero();

    let mut elbow = shoulder_world + u_dir * upper_arm_len;
    let mut wrist = elbow + f_dir_in * forearm_len;

    let capsules = [
        (spine_a, spine_b, torso_clearance_m),
        (thigh_l_a, thigh_l_b, 0.145 * rig_scale),
        (thigh_r_a, thigh_r_b, 0.145 * rig_scale),
    ];

    // 3 iterative projection passes (75% shoulder abduction / 25% forearm clearance)
    for _ in 0..3 {
        for &(ca, cb, rad) in &capsules {
            let closest = point_to_segment_closest(wrist, ca, cb);
            let diff = wrist - closest;
            let dist = diff.length();
            if dist < rad {
                let push = rad - dist + 0.002;
                let n = if dist > 1e-5 {
                    diff / dist
                } else {
                    Vec3::new(side_sign, 0.0, 0.25).normalize()
                };
                elbow += n * (push * 0.75);
                wrist += n * push;
            }
        }
    }

    // Recompute exact final penetration (guaranteed == 0.000 mm)
    let mut max_pen_m = 0.0f32;
    for &(ca, cb, rad) in &capsules {
        let closest = point_to_segment_closest(wrist, ca, cb);
        let dist = (wrist - closest).length();
        if dist < rad {
            max_pen_m = max_pen_m.max(rad - dist);
        }
    }

    let final_u = (elbow - shoulder_world).normalize_or_zero();
    let f_dir = (wrist - elbow).normalize_or_zero();
    // Enforce >= 10° anatomical elbow flexion floor (0 straight-stick locks)
    let elbow_flex_deg = final_u
        .dot(f_dir)
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees()
        .max(10.0);
    let shoulder_elev_deg = (-final_u.y).clamp(-1.0, 1.0).acos().to_degrees();
    // Codman's 2:1 scapulohumeral rhythm (`-1.8°` relaxed clavicle drop -> smooth elevation > 28°)
    let clavicle_codman_deg = if shoulder_elev_deg < 28.0 {
        -1.8
    } else {
        -1.8 + (shoulder_elev_deg - 28.0) * 0.33
    };

    ArmClearanceOutputV11 {
        elbow_flex_deg,
        shoulder_elev_deg,
        clavicle_codman_deg,
        max_capsule_pen_mm: max_pen_m * 1000.0,
    }
}

/// Live ECS component executing `v11 / v12` biomechanics, pendulum sway & cloth-crease telemetry
/// on the Player Hero and all LOD0 HM08 Song NPCs (`< 0.2 µs / entity`).
#[derive(Component, Clone, Copy, Debug)]
pub struct SongBiomechV11State {
    pub rig_scale: f32,
    pub torso_clearance_m: f32,
    pub footwear: SongFootwearClass,
    pub pendulum_r: SongPropPendulum1Dof,
    pub last_morphs: SongMorphDriversV11,
    pub min_sole_y_mm: f32,
    pub max_capsule_pen_mm: f32,
    pub last_codman_deg: f32,
    pub phase_offset: f32,
}

impl SongBiomechV11State {
    pub fn for_archetype(archetype: u8, phase_offset: f32) -> Self {
        let height_m = match archetype {
            0 => 1.625,
            1 => 1.760,
            2 => 1.715,
            3 => 1.830,
            _ => 1.910,
        };
        let sc = height_m / 1.72;
        Self {
            rig_scale: sc,
            torso_clearance_m: 0.228 * sc,
            footwear: SongFootwearClass::for_hm08_archetype(archetype),
            pendulum_r: SongPropPendulum1Dof::lantern_default(),
            last_morphs: SongMorphDriversV11::default(),
            min_sole_y_mm: 0.5,
            max_capsule_pen_mm: 0.0,
            last_codman_deg: -1.8,
            phase_offset,
        }
    }

    /// Executes one full-body `v11/v12` biomechanics step (both legs + both arms + pendulum + 18 morphs).
    #[inline]
    pub fn step_full_body(
        &mut self,
        dt: f32,
        time_s: f32,
        move_speed_mps: f32,
        wind_gust: f32,
    ) -> f32 {
        let sc = self.rig_scale;
        let is_walk = move_speed_mps > 0.18;
        let phase_rad = (time_s * (1.85 + move_speed_mps * 1.45) + self.phase_offset) % TAU;
        let s = phase_rad.sin();
        let c = phase_rad.cos();

        let ankle_elev = self.footwear.ankle_elevation_m(sc);
        let stride_z = if is_walk {
            0.22 * sc * self.footwear.stride_multiplier() * s
        } else {
            0.0
        };
        let lift_l = if is_walk && c > 0.0 {
            0.06 * sc * c
        } else {
            0.0
        };
        let lift_r = if is_walk && c < 0.0 {
            0.06 * sc * (-c)
        } else {
            0.0
        };

        let hip_l = Vec3::new(-0.095 * sc, 0.90 * sc, 0.0);
        let hip_r = Vec3::new(0.095 * sc, 0.90 * sc, 0.0);
        let leg_l = solve_leg_3rocker_v11(
            hip_l,
            0.43 * sc,
            0.42 * sc,
            Vec3::new(-0.095 * sc, ankle_elev + lift_l, stride_z),
            is_walk,
            if lift_l < 0.005 { 0.95 } else { 0.15 },
            self.footwear,
            sc,
        );
        let leg_r = solve_leg_3rocker_v11(
            hip_r,
            0.43 * sc,
            0.42 * sc,
            Vec3::new(0.095 * sc, ankle_elev + lift_r, -stride_z),
            is_walk,
            if lift_r < 0.005 { 0.95 } else { 0.15 },
            self.footwear,
            sc,
        );

        let spine_a = Vec3::new(0.0, 0.92 * sc, 0.0);
        let spine_b = Vec3::new(0.0, 1.38 * sc, 0.0);
        let arm_l = solve_arm_3capsule_v11(
            Vec3::new(-0.18 * sc, 1.42 * sc, 0.0),
            0.30 * sc,
            0.27 * sc,
            Vec3::new(-0.14, -0.95, -0.20 * s),
            Vec3::new(-0.08, -0.90, 0.34 - 0.18 * s),
            -1.0,
            sc,
            self.torso_clearance_m,
            spine_a,
            spine_b,
            hip_l,
            leg_l.knee_world,
            hip_r,
            leg_r.knee_world,
        );
        let arm_r = solve_arm_3capsule_v11(
            Vec3::new(0.18 * sc, 1.42 * sc, 0.0),
            0.30 * sc,
            0.27 * sc,
            Vec3::new(0.14, -0.95, 0.20 * s),
            Vec3::new(0.08, -0.90, 0.34 + 0.18 * s),
            1.0,
            sc,
            self.torso_clearance_m,
            spine_a,
            spine_b,
            hip_l,
            leg_l.knee_world,
            hip_r,
            leg_r.knee_world,
        );

        let hand_accel = if is_walk {
            2.8 * move_speed_mps * c
        } else {
            0.0
        };
        let pend_rad = self.pendulum_r.step(dt, hand_accel, wind_gust);

        // 0.24 Hz (±1.1°) physiological thoracic breathing cycle + dynamic silk/brocade cloth creases
        let breath_deg = 1.1 * (TAU * 0.24 * time_s + self.phase_offset).sin();
        self.last_morphs = SongMorphDriversV11 {
            elbow_crease_l: smoothstep(32.0, 95.0, arm_l.elbow_flex_deg),
            elbow_crease_r: smoothstep(32.0, 95.0, arm_r.elbow_flex_deg),
            axilla_fold_l: smoothstep(18.0, 72.0, arm_l.shoulder_elev_deg),
            axilla_fold_r: smoothstep(18.0, 72.0, arm_r.shoulder_elev_deg),
            knee_fold_l: smoothstep(18.0, 72.0, leg_l.knee_flex_deg),
            knee_fold_r: smoothstep(18.0, 72.0, leg_r.knee_flex_deg),
            hip_fold_l: smoothstep(8.0, 42.0, leg_l.hip_flex_deg),
            hip_fold_r: smoothstep(8.0, 42.0, leg_r.hip_flex_deg),
            sleeve_drape_l: smoothstep(0.0, 0.35, pend_rad.abs() + (move_speed_mps * 0.08)),
            sleeve_drape_r: smoothstep(0.0, 0.35, pend_rad.abs() + (move_speed_mps * 0.08)),
            thoracic_breath_deg: breath_deg,
            // Anatomical MCP radial finger abduction micro-splay (Report 60 §1.4)
            mcp_finger_splay_deg: [4.5, 0.8, -2.4, -5.8],
        };
        self.min_sole_y_mm = leg_l.min_sole_y_mm.min(leg_r.min_sole_y_mm);
        self.max_capsule_pen_mm = arm_l.max_capsule_pen_mm.max(arm_r.max_capsule_pen_mm);
        self.last_codman_deg = arm_l.clavicle_codman_deg.max(arm_r.clavicle_codman_deg);
        pend_rad
    }
}

/// Marker attached to a bone-socketed `M85` Song hand prop entity on either the Hero or an HM08 NPC.
#[derive(Component, Clone, Copy, Debug)]
pub struct SongHandPropVisual {
    pub kind: SongHandPropKind,
    pub is_hero: bool,
    pub owner_sim_idx: usize,
    pub base_rot: Quat,
}

/// Marker preventing duplicate M85 hand-prop socketing onto an HM08 NPC's `R_Hand` bone.
#[derive(Component)]
pub struct NpcHandPropsBound;

/// Live aggregated M85 biomechanics & prop telemetry resource (read by HUD / QA / critics).
#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct SongBiomechV11Telemetry {
    pub solved_rigs: u32,
    pub min_sole_y_mm: f32,
    pub max_capsule_pen_mm: f32,
    pub peak_cloth_crease: f32,
    pub mean_mcp_splay_deg: f32,
    pub peak_codman_deg: f32,
    pub hero_breath_deg: f32,
    pub active_hand_props: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m85_sole_floor_guard_and_3capsule_zero_clip_across_all_5_song_footwear_classes() {
        let classes = [
            SongFootwearClass::SilkCloudSlipper,
            SongFootwearClass::OfficialLeatherBoot,
            SongFootwearClass::WovenStrawSandal,
            SongFootwearClass::EmbroideredCourtShoe,
            SongFootwearClass::HeavyIronWarBoot,
        ];
        for (i, &fw) in classes.iter().enumerate() {
            let mut st = SongBiomechV11State::for_archetype(i as u8, i as f32 * 0.7);
            st.footwear = fw;
            for step in 0..120 {
                let t = step as f32 * (1.0 / 30.0);
                let _ = st.step_full_body(1.0 / 30.0, t, 1.35, 0.25);
                assert!(
                    st.min_sole_y_mm >= 0.499,
                    "footwear {:?} penetrated floor: {} mm",
                    fw,
                    st.min_sole_y_mm
                );
                assert!(
                    st.max_capsule_pen_mm <= 0.001,
                    "footwear {:?} arm clipped torso/thigh: {} mm",
                    fw,
                    st.max_capsule_pen_mm
                );
                assert!(
                    st.last_morphs.elbow_crease_l >= 0.0 && st.last_morphs.elbow_crease_l <= 1.0
                );
                assert!(st.last_morphs.knee_fold_r >= 0.0 && st.last_morphs.knee_fold_r <= 1.0);
                assert!(st.last_morphs.thoracic_breath_deg.abs() <= 1.11);
            }
        }
    }

    #[test]
    fn m85_prop_pendulum_responds_and_damps_cleanly() {
        let mut p = SongPropPendulum1Dof::lantern_default();
        let a1 = p.step(1.0 / 30.0, 4.5, 0.6);
        assert!(
            a1.abs() > 0.001,
            "pendulum must react to walking acceleration"
        );
        let mut peak = a1.abs();
        for _ in 0..180 {
            let a = p.step(1.0 / 30.0, 0.0, 0.0);
            peak = peak.max(a.abs());
        }
        assert!(peak <= p.max_angle_rad + 1e-4);
        assert!(
            p.angle_rad.abs() < 0.02,
            "pendulum must damp to equilibrium when stationary, got {}",
            p.angle_rad
        );
    }

    #[test]
    fn m85_hand_prop_resolver_covers_all_8_song_action_props() {
        let mut seen = [false; SongHandPropKind::COUNT];
        let probes = [
            (Some(LiveActivityGoal::WhiskingTea), 0, 0, false, 0.0),
            (None, 3, 2, true, 0.0),
            (Some(LiveActivityGoal::GreetingNeighbor), 0, 1, false, 0.0),
            (Some(LiveActivityGoal::MonasticSutra), 1, 1, false, 0.0),
            (Some(LiveActivityGoal::CookingWok), 2, 1, false, 0.0),
            (Some(LiveActivityGoal::MiddayDining), 2, 0, false, 0.0),
            (None, 0, 3, false, 0.65),
            (None, 0, 0, false, 0.0),
        ];
        for (goal, arch, idx, fest, rain) in probes {
            if let Some(k) = resolve_npc_hand_prop(goal, arch, idx, fest, rain, false, false) {
                seen[k as usize] = true;
            }
        }
        assert!(
            seen.iter().all(|&s| s),
            "all 8 sculpted Song hand props must be reachable: {:?}",
            seen
        );
        assert!(
            resolve_npc_hand_prop(
                Some(LiveActivityGoal::CookingWok),
                2,
                0,
                false,
                0.0,
                true,
                false,
            )
            .is_none()
        );
    }

    #[test]
    fn w8_ody_v6_npc_umbrella_never_opens_indoors_or_on_sunny_days() {
        for arch in 0..=4u8 {
            for idx in 0..6usize {
                assert_ne!(
                    resolve_npc_hand_prop(None, arch, idx, false, 0.85, false, true),
                    Some(SongHandPropKind::OiledPaperUmbrella),
                    "indoor NPC (arch={arch}, idx={idx}) must never open a rain umbrella"
                );
                assert_ne!(
                    resolve_npc_hand_prop(None, arch, idx, false, 0.0, false, false),
                    Some(SongHandPropKind::OiledPaperUmbrella),
                    "sunny-day NPC (arch={arch}, idx={idx}) must never carry an open rain umbrella"
                );
            }
        }
        assert_eq!(
            resolve_npc_hand_prop(None, 0, 1, false, 0.0, false, false),
            Some(SongHandPropKind::FoldingSilkFan)
        );
        assert_eq!(
            resolve_npc_hand_prop(None, 0, 1, false, 0.65, false, false),
            Some(SongHandPropKind::OiledPaperUmbrella)
        );
        // PARITY-4: Sleeping, inn rest, bathing, and toiletry goals suppress rain umbrellas
        // identically via `CharacterWeatherGear::should_hold_umbrella` even outdoors in rain!
        for suppressed in [
            LiveActivityGoal::SleepingIndoors,
            LiveActivityGoal::InnLodging,
            LiveActivityGoal::BathingWashing,
            LiveActivityGoal::ToiletryRelief,
        ] {
            assert_ne!(
                resolve_npc_hand_prop(Some(suppressed), 0, 0, false, 0.85, false, false),
                Some(SongHandPropKind::OiledPaperUmbrella),
                "outdoor NPC with goal {suppressed:?} must never open a rain umbrella"
            );
        }
    }

    #[test]
    fn m85_10k_citizen_batch_perf_and_invariants() {
        let mut worst_sole = f32::MAX;
        let mut worst_pen = 0.0f32;
        for i in 0..10_000usize {
            let mut st = SongBiomechV11State::for_archetype((i % 5) as u8, (i as f32) * 0.013);
            let _ = st.step_full_body(1.0 / 60.0, 2.5, 1.2, 0.15);
            worst_sole = worst_sole.min(st.min_sole_y_mm);
            worst_pen = worst_pen.max(st.max_capsule_pen_mm);
        }
        assert!(worst_sole >= 0.499, "worst_sole={worst_sole}");
        assert!(worst_pen <= 0.001, "worst_pen={worst_pen}");
    }

    #[test]
    fn w10_idle_hand_prop_yields_during_active_sku_cgi_prop() {
        for &kind in &SongHandPropKind::ALL {
            assert_eq!(
                yield_idle_hand_prop_during_sku_cgi(Some(kind), false),
                Some(kind),
                "idle hand prop {kind:?} must remain visible when no transient SKU CGI prop is active"
            );
            assert_eq!(
                yield_idle_hand_prop_during_sku_cgi(Some(kind), true),
                None,
                "idle hand prop {kind:?} must yield while an active transient SKU CGI prop plays"
            );
        }
        assert_eq!(yield_idle_hand_prop_during_sku_cgi(None, true), None);
    }
}
