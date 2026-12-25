//! Shared Dual-Showcase Northern Song Martial Courtyard arena (`28 m × 28 m`, 4 zones)
//! and authoritative Layer-A -> Layer-B read-only data contract for `jianghu_poc`.
//!
//! Coordinate convention (identical to `jianghu_client` and Bevy `0.20.1`):
//! - Right-handed Y-up meters (`1.0 m == 1_000 mm`).
//! - Floor of the main dark-flagstone courtyard sits at `y = 0.0` (`0 mm`).
//! - Yaw `0` faces `+Z` (`dir = Vec3::new(yaw.sin(), 0.0, yaw.cos())`).
//! - Fixed-point unit quaternions (`[i32; 4]`) store `[x, y, z, w]` scaled by `Q30_ONE = 1 << 30`.
//! - Fixed-point unit directions (`[i32; 3]`) store `[x, y, z]` scaled by `Q16_ONE = 65_536`.
#![allow(dead_code)]

use bevy::{
    asset::LoadState,
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    math::Affine2,
    prelude::*,
};
use serde::{Deserialize, Serialize};

/// Fixed-point unit scale for Q30 quaternions (`2^30`).
pub const Q30_ONE: i32 = 1 << 30;
/// Fixed-point unit scale for Q16 directions/deltas (`2^16`).
pub const Q16_ONE: i32 = 65_536;
/// Fixed simulation timestep (`60 Hz`).
pub const POC_SIM_HZ: u32 = 60;
/// Total frames for the deterministic R0 showcase recording (`10.0 s @ 60 fps`).
pub const POC_R0_TOTAL_FRAMES: u32 = 600;

/// Courtyard half-extent (`28 m × 28 m` total).
pub const COURTYARD_HALF_EXTENT_M: f32 = 14.0;
/// Courtyard half-extent in integer millimeters.
pub const COURTYARD_HALF_EXTENT_MM: i32 = 14_000;

/// Zone 1: Open Dark-Flagstone Dueling Ring (`14 m × 14 m`, centered at origin).
pub const ZONE1_CENTER: Vec3 = Vec3::new(0.0, 0.0, 0.0);
pub const ZONE1_HALF_EXTENT_M: f32 = 7.0;

/// Zone 3: Destructible Song Furniture & Wine-Vat Cluster.
pub const ZONE3_CENTER: Vec3 = Vec3::new(7.5, 0.0, -3.5);
pub const ZONE3_WINE_JAR_POS: Vec3 = Vec3::new(6.8, 0.0, -2.5);
pub const ZONE3_WINE_JAR_POS_MM: [i32; 3] = [6_800, 0, -2_500];

/// Zone 4: Shallow Stone Water Basin & Daoist Bagua Sand Plate (`6 m` dia).
pub const ZONE4_BAGUA_CENTER: Vec3 = Vec3::new(5.0, 0.06, 6.5);
pub const ZONE4_BAGUA_CENTER_MM: [i32; 3] = [5_000, 60, 6_500];
pub const ZONE4_BAGUA_RADIUS_M: f32 = 3.0;
pub const ZONE4_WATER_BASIN_CENTER: Vec3 = Vec3::new(-2.5, 0.02, 6.5);
pub const ZONE4_WATER_BASIN_RADIUS_M: f32 = 2.8;

/// Timber pillars framing Zone 2 balcony & Zone 3 furniture cluster (`(x, z, radius, height)`).
pub const ARENA_PILLARS: [(f32, f32, f32, f32); 4] = [
    (-10.2, -5.0, 0.18, 5.2),
    (-6.8, -5.0, 0.18, 5.2),
    (5.2, -5.5, 0.20, 4.6),
    (9.8, -5.5, 0.20, 4.6),
];

/// Axis-aligned bounding box in world meters for exact arena / staircase collision.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArenaAabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl ArenaAabb {
    #[inline]
    pub const fn new(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }

    #[inline]
    pub fn center(self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    #[inline]
    pub fn size(self) -> Vec3 {
        self.max - self.min
    }

    /// Resolves a sphere `(pos, radius)` against this solid AABB, returning `(pushed_pos, normal)`
    /// when intersecting.
    pub fn resolve_sphere(self, pos: Vec3, radius: f32) -> Option<(Vec3, Vec3)> {
        let closest = pos.clamp(self.min, self.max);
        let delta = pos - closest;
        let dist_sq = delta.length_squared();
        if dist_sq >= radius * radius {
            return None;
        }
        if dist_sq > 1e-10 {
            let dist = dist_sq.sqrt();
            let normal = delta / dist;
            return Some((closest + normal * radius, normal));
        }
        // Center is inside AABB: push out along minimum penetration face (prefer +Y on ties).
        let dx_min = pos.x - self.min.x;
        let dx_max = self.max.x - pos.x;
        let dy_min = pos.y - self.min.y;
        let dy_max = self.max.y - pos.y;
        let dz_min = pos.z - self.min.z;
        let dz_max = self.max.z - pos.z;

        let mut best_pen = dy_max;
        let mut normal = Vec3::Y;
        let mut pushed = Vec3::new(pos.x, self.max.y + radius, pos.z);

        let candidates = [
            (
                dx_min,
                Vec3::NEG_X,
                Vec3::new(self.min.x - radius, pos.y, pos.z),
            ),
            (
                dx_max,
                Vec3::X,
                Vec3::new(self.max.x + radius, pos.y, pos.z),
            ),
            (
                dz_min,
                Vec3::NEG_Z,
                Vec3::new(pos.x, pos.y, self.min.z - radius),
            ),
            (
                dz_max,
                Vec3::Z,
                Vec3::new(pos.x, pos.y, self.max.z + radius),
            ),
            (
                dy_min,
                Vec3::NEG_Y,
                Vec3::new(pos.x, self.min.y - radius, pos.z),
            ),
        ];
        for (pen, n, p) in candidates {
            if pen < best_pen {
                best_pen = pen;
                normal = n;
                pushed = p;
            }
        }
        Some((pushed, normal))
    }
}

/// Exact specification of the Zone 2 Timber Tavern Staircase & Balcony (`10` steps, `28°` pitch).
///
/// Steps ascend as `z` becomes more negative (`step 0` front edge at `z = z_bottom_m = 0.0`,
/// `step 9` back edge meeting the `2.60 m` balcony landing at `z = -4.89 m`).
/// A shove toward `+Z` from the landing tumbles an active ragdoll cleanly down all 10 steps
/// into the main courtyard in full camera view.
#[derive(Clone, Copy, Debug)]
pub struct StaircaseSpec {
    pub x_min_m: f32,
    pub x_max_m: f32,
    pub z_bottom_m: f32,
    pub step_count: usize,
    pub step_rise_m: f32,
    pub step_run_m: f32,
    pub landing_depth_m: f32,
    pub landing_y_m: f32,
}

pub const ZONE2_STAIRCASE: StaircaseSpec = StaircaseSpec {
    x_min_m: -10.3,
    x_max_m: -6.7,
    z_bottom_m: 0.0,
    step_count: 10,
    step_rise_m: 0.26,
    step_run_m: 0.489, // atan(0.26 / 0.489) == 28.0 deg
    landing_depth_m: 3.11,
    landing_y_m: 2.60,
};

impl StaircaseSpec {
    #[inline]
    pub fn center_x_m(&self) -> f32 {
        0.5 * (self.x_min_m + self.x_max_m)
    }

    #[inline]
    pub fn landing_z_front_m(&self) -> f32 {
        self.z_bottom_m - (self.step_count as f32) * self.step_run_m
    }

    #[inline]
    pub fn landing_z_back_m(&self) -> f32 {
        self.landing_z_front_m() - self.landing_depth_m
    }

    /// Exact AABBs for the 10 solid stair steps (indices `0..10`) plus the top balcony landing
    /// (index `10`). Shared by `arena.rs` mesh generation AND `active_ragdoll.rs` collision.
    pub fn aabbs(&self) -> [ArenaAabb; 11] {
        let mut out = [ArenaAabb::new(Vec3::ZERO, Vec3::ZERO); 11];
        for (i, slot) in out.iter_mut().take(self.step_count).enumerate() {
            let z_max = self.z_bottom_m - (i as f32) * self.step_run_m;
            let z_min = z_max - self.step_run_m;
            let top_y = ((i + 1) as f32) * self.step_rise_m;
            *slot = ArenaAabb::new(
                Vec3::new(self.x_min_m, 0.0, z_min),
                Vec3::new(self.x_max_m, top_y, z_max),
            );
        }
        out[10] = ArenaAabb::new(
            Vec3::new(self.x_min_m - 0.2, 0.0, self.landing_z_back_m()),
            Vec3::new(
                self.x_max_m + 0.2,
                self.landing_y_m,
                self.landing_z_front_m(),
            ),
        );
        out
    }

    /// Analytic top-surface elevation in meters at `(x, z)` (returns `0.0` outside staircase).
    #[allow(clippy::manual_range_contains)]
    pub fn surface_height_m(&self, x: f32, z: f32) -> f32 {
        if x >= self.x_min_m - 0.2
            && x <= self.x_max_m + 0.2
            && z >= self.landing_z_back_m()
            && z <= self.landing_z_front_m()
        {
            return self.landing_y_m;
        }
        if x >= self.x_min_m
            && x <= self.x_max_m
            && z <= self.z_bottom_m
            && z >= self.landing_z_front_m()
        {
            let dist_in = (self.z_bottom_m - z).max(0.0);
            let step_idx = ((dist_in / self.step_run_m).floor() as usize).min(self.step_count - 1);
            return ((step_idx + 1) as f32) * self.step_rise_m;
        }
        0.0
    }
}

/// Returns the authoritative courtyard + Zone 2 staircase floor height in meters at `(x, z)`.
#[inline]
pub fn courtyard_floor_height_m(x: f32, z: f32) -> f32 {
    let stair_y = ZONE2_STAIRCASE.surface_height_m(x, z);
    if stair_y > 0.0 {
        return stair_y;
    }
    let dx_b = x - ZONE4_BAGUA_CENTER.x;
    let dz_b = z - ZONE4_BAGUA_CENTER.z;
    if dx_b * dx_b + dz_b * dz_b <= ZONE4_BAGUA_RADIUS_M * ZONE4_BAGUA_RADIUS_M {
        return ZONE4_BAGUA_CENTER.y;
    }
    0.0
}

/// Pure-integer millimeter version of [`courtyard_floor_height_m`] for Layer-A `combat_physics.rs`
/// (zero floating-point operations!).
#[allow(clippy::manual_range_contains)]
pub const fn courtyard_floor_height_mm(x_mm: i32, z_mm: i32) -> i32 {
    // Landing: x in [-10_500, -6_500], z in [-8_000, -4_890] -> 2_600 mm
    if x_mm >= -10_500 && x_mm <= -6_500 && z_mm >= -8_000 && z_mm <= -4_890 {
        return 2_600;
    }
    // 10 steps: x in [-10_300, -6_700], z in [-4_890, 0], rise 260 mm, run 489 mm
    if x_mm >= -10_300 && x_mm <= -6_700 && z_mm >= -4_890 && z_mm <= 0 {
        let dist_in = -z_mm;
        let mut step_idx = dist_in / 489;
        if step_idx > 9 {
            step_idx = 9;
        }
        return (step_idx + 1) * 260;
    }
    // Bagua raised plinth: center (5_000, 6_500), radius 3_000 mm -> 60 mm
    let dx = (x_mm - 5_000) as i64;
    let dz = (z_mm - 6_500) as i64;
    if dx * dx + dz * dz <= 3_000_i64 * 3_000_i64 {
        return 60;
    }
    0
}

/// Exact analytical collision push-out for a sphere against courtyard floor (`y = 0`),
/// all 10 Zone 2 staircase steps + landing, pillars, and outer courtyard boundary walls.
/// Returns `(resolved_pos, strongest_contact_normal)`.
pub fn resolve_sphere_vs_arena(mut pos: Vec3, radius: f32) -> (Vec3, Option<Vec3>) {
    let mut hit_normal: Option<Vec3> = None;

    // 1. Courtyard floor plane (`y = 0`).
    if pos.y < radius {
        pos.y = radius;
        hit_normal = Some(Vec3::Y);
    }

    // 2. Zone 2 staircase 10 steps + balcony landing.
    for aabb in ZONE2_STAIRCASE.aabbs() {
        if let Some((pushed, normal)) = aabb.resolve_sphere(pos, radius) {
            pos = pushed;
            hit_normal = Some(match hit_normal {
                Some(prev) => (prev + normal).normalize_or_zero(),
                None => normal,
            });
        }
    }

    // 3. Courtyard pillars (vertical cylinders).
    for (px, pz, pr, ph) in ARENA_PILLARS {
        if pos.y - radius <= ph {
            let dx = pos.x - px;
            let dz = pos.z - pz;
            let dist_sq = dx * dx + dz * dz;
            let min_d = pr + radius;
            if dist_sq < min_d * min_d {
                let dist = dist_sq.sqrt().max(1e-5);
                let nx = dx / dist;
                let nz = dz / dist;
                pos.x = px + nx * min_d;
                pos.z = pz + nz * min_d;
                let n = Vec3::new(nx, 0.0, nz);
                hit_normal = Some(match hit_normal {
                    Some(prev) => (prev + n).normalize_or_zero(),
                    None => n,
                });
            }
        }
    }

    // 4. Courtyard perimeter walls (`±13.8 m`).
    let wall_lim = COURTYARD_HALF_EXTENT_M - 0.2 - radius;
    if pos.x < -wall_lim {
        pos.x = -wall_lim;
        hit_normal = Some(Vec3::X);
    } else if pos.x > wall_lim {
        pos.x = wall_lim;
        hit_normal = Some(Vec3::NEG_X);
    }
    if pos.z < -wall_lim {
        pos.z = -wall_lim;
        hit_normal = Some(Vec3::Z);
    } else if pos.z > wall_lim {
        pos.z = wall_lim;
        hit_normal = Some(Vec3::NEG_Z);
    }

    (pos, hit_normal)
}

/// Convert integer millimeters `[x, y, z]` to Bevy world meters `Vec3`.
#[inline]
pub fn mm_to_vec3(mm: [i32; 3]) -> Vec3 {
    Vec3::new(
        mm[0] as f32 * 0.001,
        mm[1] as f32 * 0.001,
        mm[2] as f32 * 0.001,
    )
}

/// Convert Q16 fixed-point vector `[x, y, z]` to `Vec3`.
#[inline]
pub fn q16_to_vec3(v: [i32; 3]) -> Vec3 {
    const INV_Q16: f32 = 1.0 / 65_536.0;
    Vec3::new(
        v[0] as f32 * INV_Q16,
        v[1] as f32 * INV_Q16,
        v[2] as f32 * INV_Q16,
    )
}

/// Convert Q30 unit quaternion `[x, y, z, w]` to normalized Bevy `Quat`.
#[inline]
pub fn quat_q30_to_bevy(q: [i32; 4]) -> Quat {
    const INV_Q30: f32 = 1.0 / (Q30_ONE as f32);
    let raw = Quat::from_xyzw(
        q[0] as f32 * INV_Q30,
        q[1] as f32 * INV_Q30,
        q[2] as f32 * INV_Q30,
        q[3] as f32 * INV_Q30,
    );
    if raw.length_squared() > 1e-8 {
        raw.normalize()
    } else {
        Quat::IDENTITY
    }
}

/// Active POC benchmark/capture round (`r0..r4`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PocScenario {
    #[default]
    R0,
    R1,
    R2,
    R3,
    R4,
}

impl PocScenario {
    pub fn from_str_strict(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "r0" => Ok(Self::R0),
            "r1" => Ok(Self::R1),
            "r2" => Ok(Self::R2),
            "r3" => Ok(Self::R3),
            "r4" => Ok(Self::R4),
            other => Err(format!("unknown poc scenario `{other}` (expected r0..r4)")),
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::R0 => "r0",
            Self::R1 => "r1",
            Self::R2 => "r2",
            Self::R3 => "r3",
            Self::R4 => "r4",
        }
    }
}

/// Deterministic R0 dual-showcase beats (600 ticks @ 60 Hz = 10.0 s).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PocShowcaseBeat {
    /// Ticks `0..100` (Zone 1): Grounded Center Guard vs Vom Tag, static `qa/burst_00` + Water Slash + first bind.
    #[default]
    GuardAndWaterSlash,
    /// Ticks `100..210` (Zone 1): Compound *Zwerchhau/截剑* cross-cut, blade bind recoil, Fire Spell arcs + 8×8 Pyro detonation.
    ZwerchhauBindAndFire,
    /// Ticks `210..330` (Zone 1 -> Zone 3): Crawling Lightning arcs + POM fissure + WineJar RBD VAT shatter + wet blood pool + moving `qa/burst_01`.
    LightningAndWineJarShatter,
    /// Ticks `330..470` (Zone 2): 10-step 28° timber staircase clash -> shove -> 15-body active ragdoll auto-roll -> upright get-up!
    StairDismountAutoRoll,
    /// Ticks `470..600` (Zone 4): Daoist Bagua sand plate `4,096`-grain Chladni PBD + Water/Fire finale.
    CircleDivinChladniFinale,
}

impl PocShowcaseBeat {
    pub const fn from_tick(tick: u64) -> Self {
        match tick {
            0..100 => Self::GuardAndWaterSlash,
            100..210 => Self::ZwerchhauBindAndFire,
            210..330 => Self::LightningAndWineJarShatter,
            330..470 => Self::StairDismountAutoRoll,
            _ => Self::CircleDivinChladniFinale,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::GuardAndWaterSlash => "guard_and_water_slash",
            Self::ZwerchhauBindAndFire => "zwerchhau_bind_and_fire",
            Self::LightningAndWineJarShatter => "lightning_and_wine_jar_shatter",
            Self::StairDismountAutoRoll => "stair_dismount_auto_roll",
            Self::CircleDivinChladniFinale => "circle_divin_chladni_finale",
        }
    }
}

/// Authoritative martial stance / action state computed in Layer-A `combat_physics.rs`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PocGuardStance {
    #[default]
    CenterGuard,
    VomTagHigh,
    AlberLow,
    SideLeft,
    SideRight,
    DiagonalSlash,
    ZwerchhauCrossCut,
    Thrust,
    BindRecoil,
    ShoveImpulse,
    RagdollFalling,
}

/// Authoritative per-duelist state published strictly one-way by Layer-A `combat_physics.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PocDuelistState {
    /// `0` = Hero (`song_hero_xingzhe_27j_fit.glb`), `1` = Opponent (`song_warlord_hu_27j.glb`).
    pub id: u8,
    pub is_hero: bool,
    /// Root ground position in world millimeters.
    pub pos_mm: [i32; 3],
    /// Root velocity in mm/s.
    pub vel_mm_s: [i32; 3],
    /// Facing yaw in milliradians (`0` = `+Z`, `PI/2 ≈ 1571` = `+X`).
    pub facing_yaw_mrad: i32,
    /// Torso orientation quaternion (`[x, y, z, w]` in Q30).
    pub torso_quat_q30: [i32; 4],
    /// Sword-hand grip world position in mm.
    pub sword_hand_pos_mm: [i32; 3],
    /// Sword-hand world orientation (`[x, y, z, w]` in Q30).
    pub sword_hand_quat_q30: [i32; 4],
    /// Weapon blade hilt world position in mm.
    pub blade_hilt_mm: [i32; 3],
    /// Weapon blade tip world position in mm (`~1.05 m` Song longsword).
    pub blade_tip_mm: [i32; 3],
    /// Weapon blade world orientation (`[x, y, z, w]` in Q30).
    pub blade_quat_q30: [i32; 4],
    /// Crossguard left & right endpoints in mm (`±115 mm` perpendicular to blade).
    pub crossguard_l_mm: [i32; 3],
    pub crossguard_r_mm: [i32; 3],
    /// Blade tip velocity in mm/s (used by VFX wakes & slash trails).
    pub blade_vel_tip_mm_s: [i32; 3],
    /// Current martial guard / cut / bind / shove state.
    pub guard: PocGuardStance,
    /// Action progress in basis points (`0..=10_000`).
    pub attack_phase_bps: u16,
    /// Health & posture bars (`0..=10_000`).
    pub hp_bps: u16,
    pub posture_bps: u16,
    /// True while steel-on-steel blade/crossguard bind contact is active.
    pub in_bind: bool,
    /// True while Layer-B 15-body active ragdoll owns this duelist's pose (e.g., stair shove).
    pub in_ragdoll: bool,
    /// Tick when active ragdoll was triggered.
    pub ragdoll_trigger_tick: u64,
    /// Shove / knockdown impulse in mm/s applied at ragdoll entry.
    pub ragdoll_impulse_mm_s: [i32; 3],
    /// Instantaneous free-swing PD pose tracking error in millidegrees (`<= 2_000` = `<= 2.0°`).
    pub pd_pose_err_mdeg: i32,
    /// Maximum blade penetration depth in micrometers (`<= 2_000` = `<= 2.0 mm`).
    pub blade_penetration_um: i32,
}

impl PocDuelistState {
    pub fn hero_default() -> Self {
        Self {
            id: 0,
            is_hero: true,
            pos_mm: [-1_400, 0, 1_200],
            vel_mm_s: [0, 0, 0],
            facing_yaw_mrad: 2_356, // facing NE toward opponent at (+1.4, -1.2)
            torso_quat_q30: [0, 0, 0, Q30_ONE],
            sword_hand_pos_mm: [-1_150, 1_120, 880],
            sword_hand_quat_q30: [0, 0, 0, Q30_ONE],
            blade_hilt_mm: [-1_150, 1_120, 880],
            blade_tip_mm: [-420, 1_480, 140],
            blade_quat_q30: [0, 0, 0, Q30_ONE],
            crossguard_l_mm: [-1_230, 1_120, 800],
            crossguard_r_mm: [-1_070, 1_120, 960],
            blade_vel_tip_mm_s: [0, 0, 0],
            guard: PocGuardStance::CenterGuard,
            attack_phase_bps: 0,
            hp_bps: 10_000,
            posture_bps: 10_000,
            in_bind: false,
            in_ragdoll: false,
            ragdoll_trigger_tick: 0,
            ragdoll_impulse_mm_s: [0, 0, 0],
            pd_pose_err_mdeg: 0,
            blade_penetration_um: 0,
        }
    }

    pub fn opponent_default() -> Self {
        Self {
            id: 1,
            is_hero: false,
            pos_mm: [1_400, 0, -1_200],
            vel_mm_s: [0, 0, 0],
            facing_yaw_mrad: -785, // facing SW toward hero
            torso_quat_q30: [0, 0, 0, Q30_ONE],
            sword_hand_pos_mm: [1_180, 1_540, -980],
            sword_hand_quat_q30: [0, 0, 0, Q30_ONE],
            blade_hilt_mm: [1_180, 1_540, -980],
            blade_tip_mm: [680, 2_260, -450],
            blade_quat_q30: [0, 0, 0, Q30_ONE],
            crossguard_l_mm: [1_100, 1_540, -1_060],
            crossguard_r_mm: [1_260, 1_540, -900],
            blade_vel_tip_mm_s: [0, 0, 0],
            guard: PocGuardStance::VomTagHigh,
            attack_phase_bps: 0,
            hp_bps: 10_000,
            posture_bps: 10_000,
            in_bind: false,
            in_ragdoll: false,
            ragdoll_trigger_tick: 0,
            ragdoll_impulse_mm_s: [0, 0, 0],
            pd_pose_err_mdeg: 0,
            blade_penetration_um: 0,
        }
    }

    #[inline]
    pub fn pos_m(&self) -> Vec3 {
        mm_to_vec3(self.pos_mm)
    }

    #[inline]
    pub fn facing_yaw_rad(&self) -> f32 {
        self.facing_yaw_mrad as f32 * 0.001
    }
}

/// Canonical VFX / Audio trigger kinds emitted by Layer-A `combat_physics.rs` and consumed
/// strictly one-way by `poc_vfx.rs`, `poc_pbd.rs`, and `telemetry.rs::PocAudioSynth`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PocVfxEventKind {
    /// Steel-on-steel blade bind or crossguard catch sparks + metallic clang.
    BladeBindSpark,
    /// `[Water Slash]` (`sWmOa9It3bs`): AlphaMode::Mask WPO curling water slash + reflection + caustics.
    WaterSlashRibbon,
    /// `[Fire Spell]` (`IPAfyFhDJcA`): orbital WPO crescent flame/soot ribbon.
    FireSpellArc,
    /// `[Fire Spell]` (`IPAfyFhDJcA`): 8×8 FlipBook volumetric combustion detonation + scorch fissure.
    PyroDetonation,
    /// `[Lightning]` (`5ZQdZOK8hhg`): skeletal crawling lightning arcs + glowing POM crater fissure.
    LightningCrawl,
    /// `[Fallen Knight]` (`em_U_xk7pBk`): glossy wet crimson blood / wine POM floor decal.
    WetBloodSplatter,
    /// `[Fallen Knight]` (`em_U_xk7pBk`): Zone 3 Northern Song WineJar RBD VAT 3.0 shatter.
    WineJarShatter,
    /// `[Circle Divin]` (`IFG-IIUKKzk`): Zone 4 Bagua sand plate Chladni standing-wave PBD pulse.
    ChladniResonancePulse,
    /// `Buddy induced stair dismount`: Zone 2 balcony shove impulse burst.
    StairShoveImpact,
}

/// Deterministic event record emitted during a Layer-A physics tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PocVfxEvent {
    pub tick: u64,
    pub kind: PocVfxEventKind,
    pub origin_mm: [i32; 3],
    pub dir_q16: [i32; 3],
    pub intensity_bps: u16,
    /// `0` = hero, `1` = opponent, `255` = world/prop.
    pub target_duelist: u8,
}

/// Shared Layer-A authoritative state Resource owned/written ONLY by `combat_physics.rs`
/// and read strictly one-way by `poc_anim.rs`, `active_ragdoll.rs`, `poc_vfx.rs`, `poc_pbd.rs`,
/// camera director, and `telemetry.rs`.
#[derive(Resource, Clone, Debug)]
pub struct PocSimState {
    pub scenario: PocScenario,
    pub tick: u64,
    pub sim_time_s: f32,
    pub current_beat: PocShowcaseBeat,
    pub duelists: [PocDuelistState; 2],
    pub bind_active: bool,
    pub bind_events_total: u32,
    pub bind_point_mm: [i32; 3],
    pub blade_penetration_mm: f32,
    pub pd_pose_err_deg: f32,
    pub last_layer_a_step_us: u64,
    pub state_hash_hex: String,
    pub stair_shove_triggered: bool,
    pub stair_shove_tick: u64,
    pub stair_shove_impulse_mm_s: [i32; 3],
    pub wine_jar_shattered: bool,
    pub wine_jar_break_tick: u64,
    pub chladni_mode_m: u32,
    pub chladni_mode_n: u32,
    pub chladni_freq_hz: f32,
    /// Events emitted during the current tick (cleared by `combat_physics` at the start of the next tick).
    pub tick_events: Vec<PocVfxEvent>,
    /// Cumulative event log for deterministic 48 kHz WAV synthesis at capture finish.
    pub audio_event_history: Vec<PocVfxEvent>,
}

impl Default for PocSimState {
    fn default() -> Self {
        Self::new(PocScenario::R0)
    }
}

impl PocSimState {
    pub fn new(scenario: PocScenario) -> Self {
        Self {
            scenario,
            tick: 0,
            sim_time_s: 0.0,
            current_beat: PocShowcaseBeat::GuardAndWaterSlash,
            duelists: [
                PocDuelistState::hero_default(),
                PocDuelistState::opponent_default(),
            ],
            bind_active: false,
            bind_events_total: 0,
            bind_point_mm: [0, 1_300, 0],
            blade_penetration_mm: 0.0,
            pd_pose_err_deg: 0.0,
            last_layer_a_step_us: 0,
            state_hash_hex: "0000000000000000".to_owned(),
            stair_shove_triggered: false,
            stair_shove_tick: 0,
            stair_shove_impulse_mm_s: [0, 0, 0],
            wine_jar_shattered: false,
            wine_jar_break_tick: 0,
            chladni_mode_m: 3,
            chladni_mode_n: 5,
            chladni_freq_hz: 1.4,
            tick_events: Vec::with_capacity(8),
            audio_event_history: Vec::with_capacity(128),
        }
    }

    #[inline]
    pub fn hero(&self) -> &PocDuelistState {
        &self.duelists[0]
    }

    #[inline]
    pub fn opponent(&self) -> &PocDuelistState {
        &self.duelists[1]
    }

    /// Push a Layer-A event into both per-tick visual queue and audio history.
    pub fn push_event(&mut self, ev: PocVfxEvent) {
        self.tick_events.push(ev);
        self.audio_event_history.push(ev);
    }
}

/// Marker component for the primary POC 3D camera.
#[derive(Component)]
pub struct PocMainCamera;

/// Marker component for pooled dynamic flash lights (strictly bounded inside `<= 20` point lights).
#[derive(Component)]
pub struct PocDynamicPointLight;

/// Marker resource signaling whether `jianghu_poc` should step simulation this frame
/// (held at `false` during offscreen capture GPU warmup / readback hold!).
#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct PocStepControl {
    pub advance_sim: bool,
    pub step_seconds: f32,
}

/// Ordered `Update` system sets in `jianghu_poc` ensuring strict one-way flow:
/// `StepControl` (frame/capture gate) -> `LayerASim` (`combat_physics.rs`) -> `VisualSync`
/// (`poc_vfx.rs`, `poc_pbd.rs`, camera director). `poc_anim.rs` and `active_ragdoll.rs`
/// run strictly one-way in `PostUpdate` (after `AnimationSystems`, before `TransformSystems::Propagate`).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum PocSystemSet {
    StepControl,
    LayerASim,
    VisualSync,
}

/// Selected art style for `jianghu_poc` (`song_photoreal` default, `guoman_huijuan` supported).
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PocArtStyle {
    #[default]
    SongPhotoreal,
    GuomanHuijuan,
}

impl PocArtStyle {
    pub fn from_str_strict(s: &str) -> Result<Self, String> {
        match s {
            "song_photoreal" => Ok(Self::SongPhotoreal),
            "guoman_huijuan" => Ok(Self::GuomanHuijuan),
            other => Err(format!(
                "unknown art-style `{other}` (expected song_photoreal or guoman_huijuan)"
            )),
        }
    }
}

/// Critical courtyard `.ktx2` PBR texture handles checked before offscreen frame 0 warmup
/// so zero untextured fallback frames leak into `Frame-0` temporal stability.
#[derive(Resource, Default)]
pub struct PocArenaAssets {
    pub critical_images: Vec<Handle<Image>>,
}

impl PocArenaAssets {
    pub fn all_loaded(&self, asset_server: &AssetServer) -> bool {
        self.critical_images.iter().all(|h| {
            matches!(
                asset_server.get_load_state(h.id()),
                Some(LoadState::Loaded | LoadState::Failed(_))
            )
        })
    }
}

fn load_pbr_repeat(
    asset_server: &AssetServer,
    tracked: &mut Vec<Handle<Image>>,
    path: &'static str,
    is_srgb: bool,
) -> Handle<Image> {
    let handle: Handle<Image> = asset_server
        .load_builder()
        .with_settings(move |s: &mut ImageLoaderSettings| {
            s.is_srgb = is_srgb;
            s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                anisotropy_clamp: 16,
                ..ImageSamplerDescriptor::linear()
            });
        })
        .load(path);
    tracked.push(handle.clone());
    handle
}

/// Spawn the complete Northern Song dark-flagstone martial courtyard (`28 m × 28 m`, 4 zones):
/// - Real Song BC7/BC5 `.ktx2` PBR dark-flagstone floor, mossy outer border, ashlar masonry walls,
///   kawara roof-tile coping eaves, vermilion-lacquer pilasters/dougong lintels, bamboo groves,
///   distant Song roof ridges, and richly detailed Zone 2 timber staircase with side balusters.
/// - Inner `14 m × 14 m` dueling floor stays clean and uncluttered for Longmire shadow clarity.
pub fn spawn_courtyard_arena(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut tracked_images: Vec<Handle<Image>> = Vec::with_capacity(24);

    let flag_diff = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-flagstone-Diffuse.ktx2",
        true,
    );
    let flag_norm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-flagstone-nor_gl.ktx2",
        false,
    );
    let flag_arm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-flagstone-arm.ktx2",
        false,
    );

    let mossy_diff = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_mossy_flagstone-Diffuse.ktx2",
        true,
    );
    let mossy_norm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_mossy_flagstone-nor_gl.ktx2",
        false,
    );
    let mossy_arm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_mossy_flagstone-arm.ktx2",
        false,
    );

    let wall_diff = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-ashlar-wall-Diffuse.ktx2",
        true,
    );
    let wall_norm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-ashlar-wall-nor_gl.ktx2",
        false,
    );
    let wall_arm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-ashlar-wall-arm.ktx2",
        false,
    );

    let roof_diff = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_kawara_tile-Diffuse.ktx2",
        true,
    );
    let roof_norm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_kawara_tile-nor_gl.ktx2",
        false,
    );
    let roof_arm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_kawara_tile-arm.ktx2",
        false,
    );

    let timber_diff = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-harbor-timber-Diffuse.ktx2",
        true,
    );
    let timber_norm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-harbor-timber-nor_gl.ktx2",
        false,
    );
    let timber_arm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song-cinema-harbor-timber-arm.ktx2",
        false,
    );

    let lacquer_diff = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_lacquer_timber-Diffuse.ktx2",
        true,
    );
    let lacquer_norm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_lacquer_timber-nor_gl.ktx2",
        false,
    );
    let lacquer_arm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/song_lacquer_timber-arm.ktx2",
        false,
    );

    let stone_diff = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/tower-dressed-stone-Diffuse.ktx2",
        true,
    );
    let stone_norm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/tower-dressed-stone-nor_gl.ktx2",
        false,
    );
    let stone_arm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/tower-dressed-stone-arm.ktx2",
        false,
    );

    let bough_diff = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/woodland-bough-Diffuse.ktx2",
        true,
    );
    let bough_norm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/woodland-bough-nor_gl.ktx2",
        false,
    );
    let bough_arm = load_pbr_repeat(
        &asset_server,
        &mut tracked_images,
        "pbr/woodland-bough-arm.ktx2",
        false,
    );

    commands.insert_resource(PocArenaAssets {
        critical_images: tracked_images,
    });

    let bagua_tex = build_bagua_plate_texture(&mut images);

    let floor_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.27, 0.32),
        base_color_texture: Some(flag_diff),
        normal_map_texture: Some(flag_norm),
        occlusion_texture: Some(flag_arm.clone()),
        metallic_roughness_texture: Some(flag_arm),
        perceptual_roughness: 0.54,
        metallic: 0.04,
        reflectance: 0.55,
        uv_transform: Affine2::from_scale(Vec2::splat(3.5)),
        ..default()
    });
    let outer_floor_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.33, 0.36),
        base_color_texture: Some(mossy_diff),
        normal_map_texture: Some(mossy_norm),
        occlusion_texture: Some(mossy_arm.clone()),
        metallic_roughness_texture: Some(mossy_arm),
        perceptual_roughness: 0.60,
        metallic: 0.03,
        reflectance: 0.48,
        uv_transform: Affine2::from_scale(Vec2::splat(3.5)),
        ..default()
    });
    let ring_stone_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.56, 0.58, 0.60),
        base_color_texture: Some(stone_diff.clone()),
        normal_map_texture: Some(stone_norm.clone()),
        occlusion_texture: Some(stone_arm.clone()),
        metallic_roughness_texture: Some(stone_arm.clone()),
        perceptual_roughness: 0.60,
        metallic: 0.04,
        uv_transform: Affine2::from_scale(Vec2::new(14.0, 0.45)),
        ..default()
    });
    let plinth_stone_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.66, 0.66, 0.66),
        base_color_texture: Some(stone_diff),
        normal_map_texture: Some(stone_norm),
        occlusion_texture: Some(stone_arm.clone()),
        metallic_roughness_texture: Some(stone_arm),
        perceptual_roughness: 0.64,
        metallic: 0.03,
        uv_transform: Affine2::from_scale(Vec2::splat(1.5)),
        ..default()
    });
    let wall_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.76, 0.75),
        base_color_texture: Some(wall_diff),
        normal_map_texture: Some(wall_norm),
        occlusion_texture: Some(wall_arm.clone()),
        metallic_roughness_texture: Some(wall_arm),
        perceptual_roughness: 0.72,
        metallic: 0.02,
        uv_transform: Affine2::from_scale(Vec2::new(14.0, 2.2)),
        ..default()
    });
    let roof_tile_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.62, 0.66, 0.72),
        base_color_texture: Some(roof_diff),
        normal_map_texture: Some(roof_norm),
        occlusion_texture: Some(roof_arm.clone()),
        metallic_roughness_texture: Some(roof_arm),
        perceptual_roughness: 0.54,
        metallic: 0.06,
        uv_transform: Affine2::from_scale(Vec2::new(18.0, 2.0)),
        ..default()
    });
    // Cooled weathered Northern Song cedar-walnut so Zone 2 stairs avoid yellow-orange b* drift
    // (`p90_b* <= 23`) while boosting figure-ground contrast for Hero ochre/indigo & Opponent red!
    let timber_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.56, 0.54, 0.54),
        base_color_texture: Some(timber_diff.clone()),
        normal_map_texture: Some(timber_norm.clone()),
        occlusion_texture: Some(timber_arm.clone()),
        metallic_roughness_texture: Some(timber_arm.clone()),
        perceptual_roughness: 0.64,
        metallic: 0.04,
        uv_transform: Affine2::from_scale(Vec2::new(2.5, 1.2)),
        ..default()
    });
    let stair_landing_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.52, 0.50, 0.50),
        base_color_texture: Some(timber_diff),
        normal_map_texture: Some(timber_norm),
        occlusion_texture: Some(timber_arm.clone()),
        metallic_roughness_texture: Some(timber_arm),
        perceptual_roughness: 0.66,
        metallic: 0.04,
        uv_transform: Affine2::from_scale(Vec2::new(3.5, 3.0)),
        ..default()
    });
    let lacquer_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.74, 0.34, 0.30),
        base_color_texture: Some(lacquer_diff),
        normal_map_texture: Some(lacquer_norm),
        occlusion_texture: Some(lacquer_arm.clone()),
        metallic_roughness_texture: Some(lacquer_arm),
        perceptual_roughness: 0.36,
        metallic: 0.08,
        uv_transform: Affine2::from_scale(Vec2::new(1.5, 3.0)),
        ..default()
    });
    let ceramic_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.56, 0.44, 0.34),
        perceptual_roughness: 0.38,
        metallic: 0.06,
        ..default()
    });
    let bamboo_culm_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.60, 0.34),
        perceptual_roughness: 0.46,
        metallic: 0.02,
        ..default()
    });
    let foliage_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.46, 0.68, 0.38),
        base_color_texture: Some(bough_diff),
        normal_map_texture: Some(bough_norm),
        occlusion_texture: Some(bough_arm.clone()),
        metallic_roughness_texture: Some(bough_arm),
        perceptual_roughness: 0.68,
        metallic: 0.0,
        uv_transform: Affine2::from_scale(Vec2::splat(2.0)),
        ..default()
    });
    let water_basin_rim_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.52, 0.56, 0.60),
        perceptual_roughness: 0.52,
        metallic: 0.04,
        ..default()
    });
    let water_surface_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.12, 0.28, 0.36, 0.90),
        perceptual_roughness: 0.06,
        metallic: 0.14,
        reflectance: 0.92,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let bagua_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.54, 0.52, 0.48),
        base_color_texture: Some(bagua_tex),
        perceptual_roughness: 0.64,
        metallic: 0.04,
        ..default()
    });
    let lantern_emissive_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.80, 0.46),
        emissive: LinearRgba::new(2.0, 1.25, 0.45, 1.0),
        perceptual_roughness: 0.45,
        ..default()
    });

    // Main 28 m x 28 m dark-flagstone courtyard tiled in 4x4 slabs (inner 2x2 uses clean dark
    // flagstone for Longmire shadow clarity; outer 12 slabs use mossy Song flagstone).
    let tile_mesh = meshes.add(Cuboid::new(7.0, 0.20, 7.0));
    for gx in 0..4 {
        for gz in 0..4 {
            let cx = -10.5 + gx as f32 * 7.0;
            let cz = -10.5 + gz as f32 * 7.0;
            let is_inner = (1..=2).contains(&gx) && (1..=2).contains(&gz);
            commands.spawn((
                Mesh3d(tile_mesh.clone()),
                MeshMaterial3d(if is_inner {
                    floor_mat.clone()
                } else {
                    outer_floor_mat.clone()
                }),
                Transform::from_xyz(cx, -0.10, cz),
            ));
        }
    }

    // Zone 1: Engraved stone dueling ring perimeter (4 dressed-stone curbs framing 14 m x 14 m).
    let curb_x = meshes.add(Cuboid::new(14.2, 0.04, 0.28));
    let curb_z = meshes.add(Cuboid::new(0.28, 0.04, 14.2));
    for z in [-ZONE1_HALF_EXTENT_M, ZONE1_HALF_EXTENT_M] {
        commands.spawn((
            Mesh3d(curb_x.clone()),
            MeshMaterial3d(ring_stone_mat.clone()),
            Transform::from_xyz(0.0, 0.02, z),
        ));
    }
    for x in [-ZONE1_HALF_EXTENT_M, ZONE1_HALF_EXTENT_M] {
        commands.spawn((
            Mesh3d(curb_z.clone()),
            MeshMaterial3d(ring_stone_mat.clone()),
            Transform::from_xyz(x, 0.02, 0.0),
        ));
    }

    // Perimeter Northern Song ashlar masonry walls (`28 m × 28 m`, height `3.2 m`) + pitched
    // kawara grey-tile coping eaves + vermilion timber pilasters & beam lintels every `3.5 m`.
    let wall_ns = meshes.add(Cuboid::new(28.4, 3.2, 0.48));
    let wall_ew = meshes.add(Cuboid::new(0.48, 3.2, 28.4));
    let eave_ns = meshes.add(Cuboid::new(29.2, 0.24, 1.35));
    let eave_ew = meshes.add(Cuboid::new(1.35, 0.24, 29.2));
    let ridge_ns = meshes.add(Cuboid::new(29.4, 0.30, 0.36));
    let ridge_ew = meshes.add(Cuboid::new(0.36, 0.30, 29.4));
    let lintel_ns = meshes.add(Cuboid::new(28.0, 0.24, 0.62));
    let lintel_ew = meshes.add(Cuboid::new(0.62, 0.24, 28.0));
    let pilaster_mesh = meshes.add(Cuboid::new(0.28, 3.25, 0.62));
    let pilaster_plinth = meshes.add(Cuboid::new(0.44, 0.36, 0.72));

    for z in [-COURTYARD_HALF_EXTENT_M, COURTYARD_HALF_EXTENT_M] {
        commands.spawn((
            Mesh3d(wall_ns.clone()),
            MeshMaterial3d(wall_mat.clone()),
            Transform::from_xyz(0.0, 1.6, z),
        ));
        commands.spawn((
            Mesh3d(lintel_ns.clone()),
            MeshMaterial3d(lacquer_mat.clone()),
            Transform::from_xyz(0.0, 2.95, z),
        ));
        commands.spawn((
            Mesh3d(eave_ns.clone()),
            MeshMaterial3d(roof_tile_mat.clone()),
            NotShadowCaster,
            Transform::from_xyz(0.0, 3.34, z + if z < 0.0 { 0.22 } else { -0.22 })
                .with_rotation(Quat::from_rotation_x(if z < 0.0 { 0.28 } else { -0.28 })),
        ));
        commands.spawn((
            Mesh3d(ridge_ns.clone()),
            MeshMaterial3d(roof_tile_mat.clone()),
            NotShadowCaster,
            Transform::from_xyz(0.0, 3.62, z),
        ));
        for bay in -4..=4 {
            let bx = bay as f32 * 3.5;
            commands.spawn((
                Mesh3d(pilaster_mesh.clone()),
                MeshMaterial3d(lacquer_mat.clone()),
                Transform::from_xyz(bx, 1.62, z),
            ));
            commands.spawn((
                Mesh3d(pilaster_plinth.clone()),
                MeshMaterial3d(plinth_stone_mat.clone()),
                Transform::from_xyz(bx, 0.18, z),
            ));
        }
    }
    for x in [-COURTYARD_HALF_EXTENT_M, COURTYARD_HALF_EXTENT_M] {
        commands.spawn((
            Mesh3d(wall_ew.clone()),
            MeshMaterial3d(wall_mat.clone()),
            Transform::from_xyz(x, 1.6, 0.0),
        ));
        commands.spawn((
            Mesh3d(lintel_ew.clone()),
            MeshMaterial3d(lacquer_mat.clone()),
            Transform::from_xyz(x, 2.95, 0.0),
        ));
        commands.spawn((
            Mesh3d(eave_ew.clone()),
            MeshMaterial3d(roof_tile_mat.clone()),
            NotShadowCaster,
            Transform::from_xyz(x + if x < 0.0 { 0.22 } else { -0.22 }, 3.34, 0.0)
                .with_rotation(Quat::from_rotation_z(if x < 0.0 { -0.28 } else { 0.28 })),
        ));
        commands.spawn((
            Mesh3d(ridge_ew.clone()),
            MeshMaterial3d(roof_tile_mat.clone()),
            NotShadowCaster,
            Transform::from_xyz(x, 3.62, 0.0),
        ));
        for bay in -4..=4 {
            let bz = bay as f32 * 3.5;
            commands.spawn((
                Mesh3d(pilaster_mesh.clone()),
                MeshMaterial3d(lacquer_mat.clone()),
                Transform::from_xyz(x, 1.62, bz)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            ));
            commands.spawn((
                Mesh3d(pilaster_plinth.clone()),
                MeshMaterial3d(plinth_stone_mat.clone()),
                Transform::from_xyz(x, 0.18, bz)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            ));
        }
    }

    // Outer Song Pavilion & Temple Roof Silhouettes beyond the perimeter walls (`±18.5 m`) so
    // the upper sky frame carries authentic Northern Song architectural grandeur & depth.
    let pavilion_body = meshes.add(Cuboid::new(10.0, 5.2, 5.4));
    let pavilion_roof = meshes.add(Cuboid::new(12.2, 0.42, 7.2));
    let pavilion_ridge = meshes.add(Cuboid::new(10.6, 0.55, 0.45));
    let outer_pavilions = [
        (Vec3::new(0.0, 2.6, -18.5), 0.0_f32),
        (Vec3::new(18.5, 2.6, -3.0), std::f32::consts::FRAC_PI_2),
        (Vec3::new(-18.5, 2.6, -4.0), std::f32::consts::FRAC_PI_2),
        (Vec3::new(2.0, 2.6, 18.5), 0.0),
    ];
    for (ppos, pyaw) in outer_pavilions {
        let rot = Quat::from_rotation_y(pyaw);
        commands.spawn((
            Mesh3d(pavilion_body.clone()),
            MeshMaterial3d(wall_mat.clone()),
            Transform::from_translation(ppos).with_rotation(rot),
        ));
        commands.spawn((
            Mesh3d(pavilion_roof.clone()),
            MeshMaterial3d(roof_tile_mat.clone()),
            Transform::from_translation(ppos + Vec3::Y * 2.85).with_rotation(rot),
        ));
        commands.spawn((
            Mesh3d(pavilion_ridge.clone()),
            MeshMaterial3d(roof_tile_mat.clone()),
            Transform::from_translation(ppos + Vec3::Y * 3.30).with_rotation(rot),
        ));
    }

    // Northern Song Bamboo Groves strictly outside the `14 m` dueling ring (`r >= 11.5 m`):
    // slender pale-jade bamboo culms topped with organic drooping bamboo-leaf sprays
    // (`NotShadowCaster` so zero giant dark shadow blotches fall onto perimeter walls or stairs!).
    let bamboo_stalk = meshes.add(Cylinder::new(0.036, 4.9));
    // Long axis along `+Z` (`0.54 m`) so positive X-pitch droops every leaf spray cleanly downward!
    let bamboo_leaf_blade = meshes.add(Cuboid::new(0.10, 0.014, 0.54));
    let grove_anchors = [
        (-12.4_f32, -12.0_f32),
        (-12.6, -1.5),
        (-12.4, 11.8),
        (12.4, -12.0),
        (12.6, 2.2),
        (12.2, 12.0),
        (-2.5, -12.6),
        (4.5, -12.6),
    ];
    for (gi, &(gx, gz)) in grove_anchors.iter().enumerate() {
        for s in 0..6 {
            let h_bits = hash_u32((gi as u32) * 97 + (s as u32) * 31 + 7);
            let ox = ((h_bits & 0xFF) as f32 / 255.0 - 0.5) * 1.5;
            let oz = (((h_bits >> 8) & 0xFF) as f32 / 255.0 - 0.5) * 1.5;
            let tilt_x = (((h_bits >> 16) & 0xFF) as f32 / 255.0 - 0.5) * 0.16;
            let tilt_z = (((h_bits >> 24) & 0xFF) as f32 / 255.0 - 0.5) * 0.16;
            let scale_y = 0.78 + (s as f32) * 0.10;
            let top_y = 4.9 * scale_y;
            commands.spawn((
                Mesh3d(bamboo_stalk.clone()),
                MeshMaterial3d(bamboo_culm_mat.clone()),
                NotShadowCaster,
                Transform::from_xyz(gx + ox, 0.5 * top_y, gz + oz)
                    .with_rotation(Quat::from_euler(EulerRot::XYZ, tilt_x, 0.0, tilt_z))
                    .with_scale(Vec3::new(1.0, scale_y, 1.0)),
            ));
            // 4 drooping slender leaf-cluster sprays radiating organically downward (`38°–52°`).
            for lf in 0..4 {
                let l_bits = hash_u32((gi as u32) * 211 + (s as u32) * 53 + (lf as u32) * 17);
                let yaw = (s as f32) * 1.35
                    + (lf as f32) * 1.57
                    + ((l_bits & 0xFF) as f32 / 255.0) * 0.55;
                let droop_pitch = 0.66 + (((l_bits >> 8) & 0xFF) as f32 / 255.0) * 0.24; // 38..52 deg
                let roll = ((((l_bits >> 16) & 0xFF) as f32 / 255.0) - 0.5) * 0.84; // +/-24 deg
                let ly = top_y - 0.25 - (lf as f32) * 0.42;
                let rot = Quat::from_euler(EulerRot::YXZ, yaw, droop_pitch, roll);
                let node_pos = Vec3::new(gx + ox, ly, gz + oz);
                let blade_scale = 0.82 + (((l_bits >> 24) & 0xFF) as f32 / 255.0) * 0.34;
                commands.spawn((
                    Mesh3d(bamboo_leaf_blade.clone()),
                    MeshMaterial3d(foliage_mat.clone()),
                    NotShadowCaster,
                    Transform::from_translation(
                        node_pos + rot * Vec3::new(0.0, 0.0, 0.24 * blade_scale),
                    )
                    .with_rotation(rot)
                    .with_scale(Vec3::new(blade_scale, 1.0, blade_scale)),
                ));
            }
        }
    }

    // Zone 2: Timber Tavern Staircase (`10` steps, `28°` pitch) + `2.60 m` Balcony Landing,
    // architectural timber wainscoting ribs, diagonal side stringers, and full baluster railings.
    let stair_aabbs = ZONE2_STAIRCASE.aabbs();
    for (idx, aabb) in stair_aabbs.into_iter().enumerate() {
        let size = aabb.size();
        let center = aabb.center();
        let mat = if idx == 10 {
            stair_landing_mat.clone()
        } else {
            timber_mat.clone()
        };
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
            MeshMaterial3d(mat),
            Transform::from_translation(center),
        ));
    }
    // Side structural pilasters, stone foundation skirt, handrail beams & balusters along Zone 2
    // stairs (strictly outside `[-10.3, -6.7]` stair chute so zero ragdoll collision interference!).
    let stair_post = meshes.add(Cuboid::new(0.14, 0.96, 0.14));
    let stair_baluster = meshes.add(Cuboid::new(0.07, 0.82, 0.07));
    let side_rib_post = meshes.add(Cuboid::new(0.14, 2.62, 0.18));
    let side_skirt_beam = meshes.add(Cuboid::new(0.18, 0.24, 3.25));
    let handrail_mesh = meshes.add(Cuboid::new(0.11, 0.09, 5.55));
    let pitch_rad = (ZONE2_STAIRCASE.step_rise_m / ZONE2_STAIRCASE.step_run_m).atan();

    for sx in [
        ZONE2_STAIRCASE.x_min_m - 0.08,
        ZONE2_STAIRCASE.x_max_m + 0.08,
    ] {
        // Sloped vermilion handrail + lower stringer beam.
        let mid_z = -0.5 * (ZONE2_STAIRCASE.step_count as f32) * ZONE2_STAIRCASE.step_run_m;
        let mid_y = 0.5 * ZONE2_STAIRCASE.landing_y_m;
        commands.spawn((
            Mesh3d(handrail_mesh.clone()),
            MeshMaterial3d(lacquer_mat.clone()),
            Transform::from_xyz(sx, mid_y + 0.92, mid_z)
                .with_rotation(Quat::from_rotation_x(pitch_rad)),
        ));
        commands.spawn((
            Mesh3d(handrail_mesh.clone()),
            MeshMaterial3d(lacquer_mat.clone()),
            Transform::from_xyz(sx, mid_y + 0.44, mid_z)
                .with_rotation(Quat::from_rotation_x(pitch_rad)),
        ));
        // Balusters on every step + heavy newel posts at steps 0, 4, 9.
        for step_idx in 0..ZONE2_STAIRCASE.step_count {
            let z =
                ZONE2_STAIRCASE.z_bottom_m - (step_idx as f32 + 0.5) * ZONE2_STAIRCASE.step_run_m;
            let top_y = (step_idx as f32 + 1.0) * ZONE2_STAIRCASE.step_rise_m;
            let is_newel = matches!(step_idx, 0 | 4 | 9);
            commands.spawn((
                Mesh3d(if is_newel {
                    stair_post.clone()
                } else {
                    stair_baluster.clone()
                }),
                MeshMaterial3d(lacquer_mat.clone()),
                Transform::from_xyz(sx, top_y + 0.46, z),
            ));
        }
        // Timber framing ribs + stone base skirt breaking up the balcony side elevation cleanly!
        let landing_mid_z =
            0.5 * (ZONE2_STAIRCASE.landing_z_front_m() + ZONE2_STAIRCASE.landing_z_back_m());
        commands.spawn((
            Mesh3d(side_skirt_beam.clone()),
            MeshMaterial3d(plinth_stone_mat.clone()),
            Transform::from_xyz(sx * 1.005, 0.12, landing_mid_z),
        ));
        commands.spawn((
            Mesh3d(side_skirt_beam.clone()),
            MeshMaterial3d(lacquer_mat.clone()),
            Transform::from_xyz(sx * 1.005, 1.35, landing_mid_z),
        ));
        commands.spawn((
            Mesh3d(side_skirt_beam.clone()),
            MeshMaterial3d(lacquer_mat.clone()),
            Transform::from_xyz(sx * 1.005, 2.52, landing_mid_z),
        ));
        for z_rib in [-5.0_f32, -6.4, -7.8] {
            commands.spawn((
                Mesh3d(side_rib_post.clone()),
                MeshMaterial3d(lacquer_mat.clone()),
                Transform::from_xyz(sx * 1.005, 1.31, z_rib),
            ));
        }
    }

    // Timber pillars (Zone 2 balcony & Zone 3 furniture cluster) with dressed-stone plinth bases
    // and overhead Song tavern beam canopy framing Zone 2 balcony & Zone 3 wine pavilion!
    let pillar_plinth = meshes.add(Cylinder::new(0.32, 0.34));
    for (px, pz, pr, ph) in ARENA_PILLARS {
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(pr, ph))),
            MeshMaterial3d(lacquer_mat.clone()),
            Transform::from_xyz(px, ph * 0.5, pz),
        ));
        commands.spawn((
            Mesh3d(pillar_plinth.clone()),
            MeshMaterial3d(plinth_stone_mat.clone()),
            Transform::from_xyz(px, 0.17, pz),
        ));
    }
    // Overhead Song pavilion beam & kawara eave connecting the Zone 2 balcony pillars
    // (`NotShadowCaster` so the canopy frames Beat 3 without casting a black curtain across stairs).
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(4.2, 0.28, 0.34))),
        MeshMaterial3d(lacquer_mat.clone()),
        NotShadowCaster,
        Transform::from_xyz(ZONE2_STAIRCASE.center_x_m(), 5.05, -5.0),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(5.0, 0.24, 3.6))),
        MeshMaterial3d(roof_tile_mat.clone()),
        NotShadowCaster,
        Transform::from_xyz(ZONE2_STAIRCASE.center_x_m(), 5.38, -6.4)
            .with_rotation(Quat::from_rotation_x(0.18)),
    ));

    // Zone 3: Destructible Song Furniture & Wine-Vat Cluster (lacquer tables, stools, ceramic jars).
    let table_top = meshes.add(Cuboid::new(1.35, 0.08, 0.85));
    let table_leg = meshes.add(Cuboid::new(0.08, 0.74, 0.08));
    let stool_mesh = meshes.add(Cylinder::new(0.22, 0.46));
    let jar_mesh = meshes.add(Cylinder::new(0.20, 0.58));

    let table_coords = [(6.4_f32, -4.4_f32), (8.8, -4.2), (9.2, -1.8)];
    for (tx, tz) in table_coords {
        commands.spawn((
            Mesh3d(table_top.clone()),
            MeshMaterial3d(lacquer_mat.clone()),
            Transform::from_xyz(tx, 0.78, tz),
        ));
        for (lx, lz) in [(-0.56, -0.34), (0.56, -0.34), (-0.56, 0.34), (0.56, 0.34)] {
            commands.spawn((
                Mesh3d(table_leg.clone()),
                MeshMaterial3d(timber_mat.clone()),
                Transform::from_xyz(tx + lx, 0.37, tz + lz),
            ));
        }
        for (sx, sz) in [(0.0, 0.72), (0.0, -0.72)] {
            commands.spawn((
                Mesh3d(stool_mesh.clone()),
                MeshMaterial3d(timber_mat.clone()),
                Transform::from_xyz(tx + sx, 0.23, tz + sz),
            ));
        }
    }
    for (jx, jz) in [(7.6_f32, -2.1_f32), (8.2, -2.6), (7.3, -1.5), (6.1, -3.1)] {
        commands.spawn((
            Mesh3d(jar_mesh.clone()),
            MeshMaterial3d(ceramic_mat.clone()),
            Transform::from_xyz(jx, 0.29, jz),
        ));
    }

    // Zone 4a: Shallow Stone Water Basin (`5.6 m` dia).
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(ZONE4_WATER_BASIN_RADIUS_M + 0.25, 0.14))),
        MeshMaterial3d(water_basin_rim_mat),
        Transform::from_xyz(ZONE4_WATER_BASIN_CENTER.x, 0.01, ZONE4_WATER_BASIN_CENTER.z),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(ZONE4_WATER_BASIN_RADIUS_M, 0.04))),
        MeshMaterial3d(water_surface_mat),
        Transform::from_xyz(
            ZONE4_WATER_BASIN_CENTER.x,
            0.075,
            ZONE4_WATER_BASIN_CENTER.z,
        ),
    ));

    // Zone 4b: Daoist Bagua Sand Plate (`6.0 m` dia, elevated `60 mm` plinth for PBD grains).
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(ZONE4_BAGUA_RADIUS_M, 0.12))),
        MeshMaterial3d(bagua_mat),
        Transform::from_xyz(
            ZONE4_BAGUA_CENTER.x,
            ZONE4_BAGUA_CENTER.y - 0.06,
            ZONE4_BAGUA_CENTER.z,
        ),
    ));

    // 4 warm Song courtyard lanterns (4 active `PointLight`s + max 2 VFX flash lights = `<= 6 <= 20`)
    // mounted on carved stone garden-lantern pillars outside the 14m dueling ring.
    let lantern_post_mesh = meshes.add(Cylinder::new(0.14, 2.2));
    let lantern_cap_mesh = meshes.add(Cuboid::new(0.56, 0.14, 0.56));
    let lantern_mesh = meshes.add(Cylinder::new(0.16, 0.34));
    let lantern_positions = [
        Vec3::new(-6.8, 3.6, -5.0),
        Vec3::new(5.2, 3.4, -5.5),
        Vec3::new(-8.8, 2.45, 8.8),
        Vec3::new(9.2, 2.45, 8.2),
    ];
    for (idx, pos) in lantern_positions.into_iter().enumerate() {
        if idx >= 2 {
            commands.spawn((
                Mesh3d(lantern_post_mesh.clone()),
                MeshMaterial3d(plinth_stone_mat.clone()),
                Transform::from_xyz(pos.x, 1.1, pos.z),
            ));
            commands.spawn((
                Mesh3d(lantern_cap_mesh.clone()),
                MeshMaterial3d(roof_tile_mat.clone()),
                Transform::from_xyz(pos.x, pos.y + 0.26, pos.z),
            ));
        }
        commands.spawn((
            Mesh3d(lantern_mesh.clone()),
            MeshMaterial3d(lantern_emissive_mat.clone()),
            Transform::from_translation(pos),
        ));
        commands.spawn((
            PocDynamicPointLight,
            PointLight {
                color: Color::srgb(1.0, 0.80, 0.48),
                intensity: 16_000.0,
                range: 15.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(pos - Vec3::Y * 0.20),
        ));
    }
}

fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^ (x >> 16)
}

/// Deterministic `256×256` dark-flagstone PBR albedo with mortar seams and multi-scale grain
/// (ensures high M3 interior surface grain score + crisp silhouette figure-ground contrast!).
fn build_dark_flagstone_texture(images: &mut Assets<Image>) -> Handle<Image> {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let size = 256u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let row = y / 32;
            let x_off = (x + (row % 2) * 32) % size;
            let col = x_off / 64;
            let lx = x_off % 64;
            let ly = y % 32;
            let is_grout = lx < 2 || ly < 2;
            let cell_h = hash_u32(row * 131 + col * 977 + 17);
            let grain = (hash_u32(x * 733 + y * 2971 + 41) & 0xFF) as i32 - 128;
            let fine = (hash_u32((x / 2) * 521 + (y / 2) * 1613 + 7) & 0xFF) as i32 - 128;
            let base = if is_grout {
                26i32
            } else {
                54 + ((cell_h % 19) as i32 - 9) + (grain / 12) + (fine / 16)
            };
            let r = (base - 2).clamp(16, 120) as u8;
            let g = (base + 1).clamp(18, 125) as u8;
            let b = (base + 7).clamp(22, 134) as u8;
            let idx = ((y * size + x) * 4) as usize;
            data[idx..idx + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
    let img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        default(),
    );
    images.add(img)
}

/// Deterministic `128×128` Northern Song timber plank grain texture.
fn build_song_timber_texture(images: &mut Assets<Image>) -> Handle<Image> {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let size = 128u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let plank = y / 16;
            let seam = y % 16 == 0;
            let fiber = ((x as f32 * 0.14 + (plank as f32) * 1.7).sin() * 10.0) as i32;
            let noise = (hash_u32(x * 31 + y * 997) & 0x1F) as i32 - 16;
            let base = if seam { 42 } else { 112 + fiber + noise / 2 };
            let r = (base + 24).clamp(28, 185) as u8;
            let g = (base - 4).clamp(20, 140) as u8;
            let b = (base - 26).clamp(14, 108) as u8;
            let idx = ((y * size + x) * 4) as usize;
            data[idx..idx + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
    images.add(Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        default(),
    ))
}

/// Deterministic `256×256` Daoist Bagua stone plate texture for Zone 4 PBD sand contrast.
fn build_bagua_plate_texture(images: &mut Assets<Image>) -> Handle<Image> {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let size = 256u32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    let half = size as f32 * 0.5;
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 - half) / half;
            let dz = (y as f32 - half) / half;
            let r = (dx * dx + dz * dz).sqrt();
            let angle = dz.atan2(dx);
            let ring =
                (r - 0.88).abs() < 0.025 || (r - 0.58).abs() < 0.020 || (r - 0.24).abs() < 0.018;
            let spoke =
                r > 0.58 && r < 0.88 && ((angle * 4.0 / std::f32::consts::PI).fract().abs() < 0.06);
            let grain = (hash_u32(x * 193 + y * 617) & 0x1F) as i32 - 16;
            let base = if ring || spoke {
                94 + grain / 3
            } else {
                42 + grain / 3
            };
            let cr = (base + 4).clamp(20, 145) as u8;
            let cg = (base + 2).clamp(20, 142) as u8;
            let cb = (base - 2).clamp(18, 136) as u8;
            let idx = ((y * size + x) * 4) as usize;
            data[idx..idx + 4].copy_from_slice(&[cr, cg, cb, 255]);
        }
    }
    images.add(Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        default(),
    ))
}
