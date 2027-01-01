//! Wave `U1` + Wave `U2` destructible props, powder-keg chain blasts, fracture debris,
//! persistent floor decals, and lazy wake-on-contact 192-body 6-DoF pure-integer AVBD
//! destructible prop bubble (`DestructibleBubble192`).
//!
//! Architectural invariants:
//! - Preserves 100% bit-identical legacy behavior, RNG draw order, and `blake3` `StateHash`
//!   whenever `SimWorld::combat_physics_v2_enabled == false`.
//! - All authoritative 192-body AVBD math (`DestructibleBubble192`) is **100% pure integer**
//!   (`i32`/`i64`/`i128`/`u64`, ZERO floats, ZERO `.sqrt()`/transcendentals), using **symmetric
//!   forward + backward AVBD primal sweeps before dual ascent** (`LWR-07` anti-trampoline fix for
//!   `100:1` heavy-on-light stacks), AVX2 8-lane batch linear integration with bit-exact scalar
//!   fallback, and canonical `1T == MT` parity (`<= 60 µs/tick`, `0` wall/floor/stair tunnels).

use super::combat_physics::{
    CombatVfxEventKind, Q16_ONE, QUAT_IDENTITY_Q30, SimAcousticEventKind, SimCombatVfxEvent,
    quat_from_yxz_mrad, quat_integrate_omega,
};
use super::*;
use jianghu_world::CourtyardBounds;
pub use jianghu_world::MAX_DESTRUCTIBLE_BODIES;
use jianghu_world::{PropGrid, SubstanceKind};

mod impacts;
mod support;
mod transfer;

/// Pure-Rust zero-reallocation exponential-bucket slab arena (`LWR-12`, zero `unsafe`!).
///
/// Buckets grow geometrically (`64, 64, 128, 256, 512, ...`) and are NEVER resized after creation,
/// guaranteeing O(1) indexed access, zero element moves, and stable addresses across dynamic
/// combat/prop history growth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Xar<T> {
    buckets: Vec<Vec<T>>,
    len: usize,
}

impl<T> Default for Xar<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Xar<T> {
    pub const FIRST_BUCKET_CAP: usize = 64;

    #[must_use]
    pub const fn new() -> Self {
        Self {
            buckets: Vec::new(),
            len: 0,
        }
    }

    #[inline]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline]
    pub fn bucket_count(&self) -> usize {
        self.buckets.len()
    }

    /// Capacity of bucket `bucket_idx`: `64, 64, 128, 256, 512, ...`
    #[inline]
    const fn bucket_cap(bucket_idx: usize) -> usize {
        if bucket_idx == 0 {
            Self::FIRST_BUCKET_CAP
        } else {
            Self::FIRST_BUCKET_CAP << (bucket_idx - 1)
        }
    }

    /// O(1) integer `(bucket_idx, offset)` lookup using `leading_zeros` (zero floats!).
    #[inline]
    const fn locate(index: usize) -> (usize, usize) {
        if index < Self::FIRST_BUCKET_CAP {
            (0, index)
        } else {
            let scaled = index / Self::FIRST_BUCKET_CAP;
            let msb = (usize::BITS - 1 - scaled.leading_zeros()) as usize;
            let bucket_idx = msb + 1;
            let bucket_start = Self::FIRST_BUCKET_CAP << msb;
            (bucket_idx, index - bucket_start)
        }
    }

    /// Append `value` without ever reallocating or moving previously pushed elements!
    pub fn push(&mut self, value: T) -> usize {
        let idx = self.len;
        let (b_idx, _) = Self::locate(idx);
        if b_idx == self.buckets.len() {
            self.buckets
                .push(Vec::with_capacity(Self::bucket_cap(b_idx)));
        }
        self.buckets[b_idx].push(value);
        self.len += 1;
        idx
    }

    #[inline]
    pub fn get(&self, index: usize) -> Option<&T> {
        if index >= self.len {
            return None;
        }
        let (b_idx, off) = Self::locate(index);
        self.buckets.get(b_idx)?.get(off)
    }

    #[inline]
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index >= self.len {
            return None;
        }
        let (b_idx, off) = Self::locate(index);
        self.buckets.get_mut(b_idx)?.get_mut(off)
    }

    /// Clear logical length while retaining pre-allocated non-moving buckets for zero-churn reuse.
    pub fn clear(&mut self) {
        for b in &mut self.buckets {
            b.clear();
        }
        self.len = 0;
    }
}
/// Fixed-step downward gravity velocity increment per 60 Hz tick (`-9_810 / 60 = -163 mm/s`).
const GRAVITY_TICK_MM_S: i32 = -163;
/// Number of consecutive quiet ticks before an awake prop returns to zero-cost sleep.
const SLEEP_TICKS_THRESHOLD: u8 = 20;
/// Canonical standalone courtyard half-extent (`±13_800 mm`) for headless 192-body audits.
const AUDIT_WALL_LIMIT_MM: i32 = 13_800;
/// Canonical 4 courtyard timber pillars `[x_mm, z_mm, radius_mm, height_mm]` for headless audits.
const AUDIT_PILLARS_MM: [[i32; 4]; 4] = [
    [-6_800, -4_800, 320, 4_800],
    [-10_200, -4_800, 320, 4_800],
    [-6_800, 4_800, 320, 4_800],
    [-10_200, 4_800, 320, 4_800],
];

/// Canonical destructible prop archetypes shared with Wave `U4` RBD VAT 3.0 & POM decals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DestructiblePropKind {
    #[default]
    WineJar = 0,
    WineVat = 1,
    TeaTable = 2,
    WoodBench = 3,
    BanquetTable = 4,
    InkScreen = 5,
    DoorLeaf = 6,
    BambooClump = 7,
    BronzeBrazier = 8,
    StoneGuardianLion = 9,
    BronzeBellStand = 10,
}

impl DestructiblePropKind {
    #[inline]
    pub const fn from_scene_prop_kind(kind: PropKind) -> Self {
        match kind {
            PropKind::WineJar | PropKind::AmphoraCluster | PropKind::TeaKettleStove => {
                Self::WineJar
            }
            PropKind::WineVat | PropKind::OilPressVat | PropKind::WaterCistern => Self::WineVat,
            PropKind::TeaTable | PropKind::StallTable | PropKind::ServingCounter => Self::TeaTable,
            PropKind::WoodBench | PropKind::TheaterBenchRow | PropKind::TimberCrate => {
                Self::WoodBench
            }
            PropKind::BanquetTable | PropKind::StorytellerStage | PropKind::MerchantCart => {
                Self::BanquetTable
            }
            PropKind::InkScreen
            | PropKind::ScrollBookshelf
            | PropKind::ApothecaryCabinet
            | PropKind::SilkLoom => Self::InkScreen,
            PropKind::DoorLeaf | PropKind::TimberLatrineStall => Self::DoorLeaf,
            PropKind::BambooClump | PropKind::FruitOrchardTree | PropKind::HerbDryingRack => {
                Self::BambooClump
            }
            PropKind::BronzeBrazier
            | PropKind::StoneStupaBrazier
            | PropKind::AlchemyFurnace
            | PropKind::IncenseCenser
            | PropKind::PowderKeg => Self::BronzeBrazier,
            PropKind::StoneGuardianLion
            | PropKind::StoneLantern
            | PropKind::StoneWell
            | PropKind::WatermillStone
            | PropKind::JadeDisplayPedestal => Self::StoneGuardianLion,
            PropKind::BronzeBellStand | PropKind::ForgeAnvil | PropKind::WarDrum => {
                Self::BronzeBellStand
            }
            _ => Self::TeaTable,
        }
    }

    #[inline]
    pub const fn mass_grams(self) -> i32 {
        match self {
            Self::WineJar => 4_500,
            Self::WineVat => 28_000,
            Self::TeaTable => 14_000,
            Self::WoodBench => 18_000,
            Self::BanquetTable => 36_000,
            Self::InkScreen => 16_000,
            Self::DoorLeaf => 24_000,
            Self::BambooClump => 12_000,
            Self::BronzeBrazier => 42_000,
            Self::StoneGuardianLion => 140_000,
            Self::BronzeBellStand => 95_000,
        }
    }

    #[inline]
    pub const fn half_extents_mm(self) -> [i32; 3] {
        match self {
            Self::WineJar => [220, 290, 220],
            Self::WineVat => [420, 520, 420],
            Self::TeaTable => [520, 380, 360],
            Self::WoodBench => [720, 240, 220],
            Self::BanquetTable => [920, 410, 480],
            Self::InkScreen => [680, 920, 120],
            Self::DoorLeaf => [560, 1_050, 110],
            Self::BambooClump => [380, 980, 380],
            Self::BronzeBrazier => [360, 460, 360],
            Self::StoneGuardianLion => [440, 620, 520],
            Self::BronzeBellStand => [480, 860, 420],
        }
    }

    #[inline]
    pub const fn base_hp_bps(self) -> u16 {
        match self {
            Self::WineJar => 3_200,
            Self::WineVat => 4_600,
            Self::TeaTable => 5_400,
            Self::WoodBench => 4_800,
            Self::BanquetTable => 6_200,
            Self::InkScreen => 3_800,
            Self::DoorLeaf => 5_600,
            Self::BambooClump => 3_400,
            Self::BronzeBrazier => 6_800,
            Self::StoneGuardianLion => 8_800,
            Self::BronzeBellStand => 7_800,
        }
    }

    #[inline]
    pub const fn vfx_shatter_kind(self) -> CombatVfxEventKind {
        match self {
            Self::WineJar | Self::WineVat => CombatVfxEventKind::PropShatterCeramic,
            Self::TeaTable
            | Self::WoodBench
            | Self::BanquetTable
            | Self::InkScreen
            | Self::DoorLeaf => CombatVfxEventKind::PropShatterWood,
            Self::BambooClump => CombatVfxEventKind::PropShatterBamboo,
            Self::BronzeBrazier | Self::BronzeBellStand => CombatVfxEventKind::PropShatterMetal,
            Self::StoneGuardianLion => CombatVfxEventKind::PropShatterStone,
        }
    }

    #[inline]
    pub const fn acoustic_shatter_kind(self) -> SimAcousticEventKind {
        match self {
            Self::WineJar | Self::WineVat => SimAcousticEventKind::PropShatterCeramic,
            Self::TeaTable
            | Self::WoodBench
            | Self::BanquetTable
            | Self::InkScreen
            | Self::DoorLeaf
            | Self::BambooClump => SimAcousticEventKind::PropShatterWood,
            Self::BronzeBrazier | Self::BronzeBellStand => SimAcousticEventKind::PropShatterMetal,
            Self::StoneGuardianLion => SimAcousticEventKind::PropShatterStone,
        }
    }

    #[inline]
    pub const fn acoustic_material_id(self) -> u8 {
        match self {
            Self::WineJar | Self::WineVat => 5,               // Ceramic
            Self::StoneGuardianLion => 0,                     // Stone
            Self::BronzeBrazier | Self::BronzeBellStand => 6, // Metal/Steel
            Self::BambooClump => 7,                           // Bamboo
            _ => 1,                                           // Timber
        }
    }
}

/// One-way read-only snapshot of a single 6-DoF AVBD destructible prop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DestructiblePropSnap {
    pub prop_id: u16,
    pub scene_prop_idx: i32,
    pub kind: DestructiblePropKind,
    pub pos_mm: [i32; 3],
    pub vel_mm_s: [i32; 3],
    pub quat_q30: [i32; 4],
    pub half_extents_mm: [i32; 3],
    pub hp_bps: u16,
    pub awake: bool,
    pub broken: bool,
    pub break_tick: u64,
    pub impact_dir_q16: [i32; 3],
    pub surface_normal_q16: [i32; 3],
}

/// One-way read-only snapshot of the full live 192-body destructible bubble (`Res<SimRes>`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SimDestructibleSnapshot {
    pub tick: u64,
    pub active_count: u16,
    pub awake_count: u16,
    pub broken_total: u32,
    pub last_step_us: u32,
    pub tunnels_detected: u32,
    pub props: Vec<DestructiblePropSnap>,
}

/// Directional shatter event emitted by `DestructibleBubble192` / `damage_prop` for VFX & RBD VAT.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SimDestructibleBreakEvent {
    pub tick: u64,
    pub prop_id: u16,
    pub scene_prop_idx: i32,
    pub kind: DestructiblePropKind,
    /// Impact position for sound and particles. It can be above the object's support.
    pub pos_mm: [i32; 3],
    /// Local Y zero of the upright fracture mesh, in world millimetres.
    pub base_y_mm: i32,
    pub shatter_dir_q16: [i32; 3],
    pub surface_normal_q16: [i32; 3],
    pub impulse_mm_s: i32,
    pub fiery: bool,
}

fn placed_base_y_mm(scene: &SettlementScene, prop: &jianghu_world::PropDef) -> i32 {
    scene.ground_height_mm(prop.x_mm, prop.z_mm).max(prop.y_mm)
}

/// Headless 192-body symmetric-sweep AVBD audit report for `jianghu_bench --sota-physics-audit`.
#[derive(Clone, Copy, Debug)]
pub struct DestructibleAuditReport {
    pub destructible_192_us: f64,
    pub destructible_wall_floor_tunnels: u32,
    pub mt_1t_hash_match: bool,
    pub simd_scalar_hash_match: bool,
    pub lazy_sleep_zero_drift: bool,
    pub heavy_on_light_100to1_stable: bool,
    pub max_100to1_rebound_vy_mm_s: i32,
    pub bench_hash: StateHash,
}

/// SoA pure-integer 6-DoF lazy wake-on-contact AVBD destructible prop bubble (`<= 192` bodies)
/// featuring **symmetric forward + backward AVBD primal sweeps before dual ascent** (`LWR-07`).
#[derive(Clone, Debug)]
pub struct DestructibleBubble192 {
    pub count: usize,
    pub center_x_mm: i32,
    pub center_z_mm: i32,
    pub prop_id: [u16; MAX_DESTRUCTIBLE_BODIES],
    pub scene_prop_idx: [i32; MAX_DESTRUCTIBLE_BODIES],
    pub kind: [DestructiblePropKind; MAX_DESTRUCTIBLE_BODIES],
    pub mass_grams: [i32; MAX_DESTRUCTIBLE_BODIES],
    pub inv_mass_q20: [i64; MAX_DESTRUCTIBLE_BODIES],
    pub pos_x: [i32; MAX_DESTRUCTIBLE_BODIES],
    pub pos_y: [i32; MAX_DESTRUCTIBLE_BODIES],
    pub pos_z: [i32; MAX_DESTRUCTIBLE_BODIES],
    pub vel_x: [i32; MAX_DESTRUCTIBLE_BODIES],
    pub vel_y: [i32; MAX_DESTRUCTIBLE_BODIES],
    pub vel_z: [i32; MAX_DESTRUCTIBLE_BODIES],
    pub quat_q30: [[i32; 4]; MAX_DESTRUCTIBLE_BODIES],
    pub omega_x: [i32; MAX_DESTRUCTIBLE_BODIES],
    pub omega_y: [i32; MAX_DESTRUCTIBLE_BODIES],
    pub omega_z: [i32; MAX_DESTRUCTIBLE_BODIES],
    pub hx: [i32; MAX_DESTRUCTIBLE_BODIES],
    pub hy: [i32; MAX_DESTRUCTIBLE_BODIES],
    pub hz: [i32; MAX_DESTRUCTIBLE_BODIES],
    pub hp_bps: [u16; MAX_DESTRUCTIBLE_BODIES],
    /// Adaptive AVBD dual penalty per body (`>= k_min = 4 * m_eff / h^2`, pure integer).
    pub dual_penalty_k: [i64; MAX_DESTRUCTIBLE_BODIES],
    /// `1` = awake & active in AVBD; `0` = sleeping (or broken) with zero solver cost.
    pub active_mask: [i32; MAX_DESTRUCTIBLE_BODIES],
    pub shattered: [bool; MAX_DESTRUCTIBLE_BODIES],
    pub break_tick: [u64; MAX_DESTRUCTIBLE_BODIES],
    pub impact_dir_q16: [[i32; 3]; MAX_DESTRUCTIBLE_BODIES],
    pub surface_normal_q16: [[i32; 3]; MAX_DESTRUCTIBLE_BODIES],
    pub quiet_ticks: [u8; MAX_DESTRUCTIBLE_BODIES],
    pub broken_total: u32,
    pub tunnels_detected: u32,
}

impl Default for DestructibleBubble192 {
    fn default() -> Self {
        Self::empty()
    }
}

impl DestructibleBubble192 {
    pub fn empty() -> Self {
        let default_m = DestructiblePropKind::TeaTable.mass_grams();
        let default_inv = ((1i64 << 20) * 1_000) / i64::from(default_m);
        Self {
            count: 0,
            center_x_mm: 0,
            center_z_mm: 0,
            prop_id: [0; MAX_DESTRUCTIBLE_BODIES],
            scene_prop_idx: [-1; MAX_DESTRUCTIBLE_BODIES],
            kind: [DestructiblePropKind::WineJar; MAX_DESTRUCTIBLE_BODIES],
            mass_grams: [default_m; MAX_DESTRUCTIBLE_BODIES],
            inv_mass_q20: [default_inv; MAX_DESTRUCTIBLE_BODIES],
            pos_x: [0; MAX_DESTRUCTIBLE_BODIES],
            pos_y: [0; MAX_DESTRUCTIBLE_BODIES],
            pos_z: [0; MAX_DESTRUCTIBLE_BODIES],
            vel_x: [0; MAX_DESTRUCTIBLE_BODIES],
            vel_y: [0; MAX_DESTRUCTIBLE_BODIES],
            vel_z: [0; MAX_DESTRUCTIBLE_BODIES],
            quat_q30: [QUAT_IDENTITY_Q30; MAX_DESTRUCTIBLE_BODIES],
            omega_x: [0; MAX_DESTRUCTIBLE_BODIES],
            omega_y: [0; MAX_DESTRUCTIBLE_BODIES],
            omega_z: [0; MAX_DESTRUCTIBLE_BODIES],
            hx: [220; MAX_DESTRUCTIBLE_BODIES],
            hy: [290; MAX_DESTRUCTIBLE_BODIES],
            hz: [220; MAX_DESTRUCTIBLE_BODIES],
            hp_bps: [5_400; MAX_DESTRUCTIBLE_BODIES],
            dual_penalty_k: [14_400; MAX_DESTRUCTIBLE_BODIES],
            active_mask: [0; MAX_DESTRUCTIBLE_BODIES],
            shattered: [false; MAX_DESTRUCTIBLE_BODIES],
            break_tick: [0; MAX_DESTRUCTIBLE_BODIES],
            impact_dir_q16: [[0, 0, Q16_ONE]; MAX_DESTRUCTIBLE_BODIES],
            surface_normal_q16: [[0, Q16_ONE, 0]; MAX_DESTRUCTIBLE_BODIES],
            quiet_ticks: [0; MAX_DESTRUCTIBLE_BODIES],
            broken_total: 0,
            tunnels_detected: 0,
        }
    }

    /// Populate up to `192` sleeping 6-DoF rigid props from `SettlementScene::props` closest to
    /// `(origin_x_mm, origin_z_mm)` in deterministic canonical order (all start sleeping at 0 CPU cost!).
    pub fn seed_from_scene(
        &mut self,
        scene: &SettlementScene,
        origin_x_mm: i32,
        origin_z_mm: i32,
        radius_mm: i32,
    ) {
        *self = Self::empty();
        self.center_x_mm = origin_x_mm;
        self.center_z_mm = origin_z_mm;
        let r2 = i64::from(radius_mm) * i64::from(radius_mm);
        let mut chosen: Vec<(i64, usize)> = Vec::new();
        for (idx, p) in scene.props.iter().enumerate() {
            if p.is_destroyed {
                continue;
            }
            let dx = i64::from(p.x_mm) - i64::from(origin_x_mm);
            let dz = i64::from(p.z_mm) - i64::from(origin_z_mm);
            if dx.abs() > i64::from(radius_mm) || dz.abs() > i64::from(radius_mm) {
                continue;
            }
            let d2 = dx * dx + dz * dz;
            if d2 <= r2 {
                chosen.push((d2, idx));
            }
        }
        chosen.sort_unstable();
        let n = chosen.len().min(MAX_DESTRUCTIBLE_BODIES);
        self.count = n;
        for (slot, &(_, scene_idx)) in chosen.iter().take(n).enumerate() {
            let p = &scene.props[scene_idx];
            let dk = DestructiblePropKind::from_scene_prop_kind(p.kind);
            let he = dk.half_extents_mm();
            let mass_g = dk.mass_grams().max(1_000);
            let floor_y = placed_base_y_mm(scene, p);
            self.prop_id[slot] = slot as u16;
            self.scene_prop_idx[slot] = scene_idx as i32;
            self.kind[slot] = dk;
            self.mass_grams[slot] = mass_g;
            self.inv_mass_q20[slot] = ((1i64 << 20) * 1_000) / i64::from(mass_g);
            self.hx[slot] = he[0];
            self.hy[slot] = he[1];
            self.hz[slot] = he[2];
            self.pos_x[slot] = p.x_mm;
            self.pos_y[slot] = floor_y + he[1];
            self.pos_z[slot] = p.z_mm;
            self.quat_q30[slot] =
                quat_from_yxz_mrad(((i64::from(p.yaw_u16) * 6_283) / 65_536) as i32, 0, 0);
            self.hp_bps[slot] = impacts::durability(p);
            self.dual_penalty_k[slot] = (4 * i64::from(mass_g)).max(4_000);
        }
    }

    #[inline]
    pub fn awake_count(&self) -> usize {
        self.active_mask[..self.count]
            .iter()
            .filter(|&&m| m != 0)
            .count()
    }

    fn scene_slot(&self, index: usize) -> Option<usize> {
        let index = i32::try_from(index).ok()?;
        self.scene_prop_idx[..self.count]
            .iter()
            .position(|&idx| idx == index)
    }

    /// Strike a linked slot in a standalone bubble. The live scene owns its own durability.
    pub fn apply_scene_prop_impulse(
        &mut self,
        tick: u64,
        scene_prop_idx: usize,
        dir_q16: [i32; 3],
        impulse_mm_s: i32,
        damage_bps: u16,
        fiery: bool,
    ) -> Option<SimDestructibleBreakEvent> {
        let slot = self.scene_slot(scene_prop_idx)?;
        self.strike_slot(tick, slot, dir_q16, impulse_mm_s, damage_bps, fiery)
    }

    /// Apply directional impulse + damage directly to bubble `slot`, waking or shattering it cleanly.
    pub fn strike_slot(
        &mut self,
        tick: u64,
        slot: usize,
        dir_q16: [i32; 3],
        impulse_mm_s: i32,
        damage_bps: u16,
        fiery: bool,
    ) -> Option<SimDestructibleBreakEvent> {
        if slot >= self.count || self.shattered[slot] {
            return None;
        }
        self.hp_bps[slot] = self.hp_bps[slot].saturating_sub(damage_bps);
        if self.hp_bps[slot] == 0 {
            self.quiet_ticks[slot] = 0;
            self.impact_dir_q16[slot] = dir_q16;
            self.surface_normal_q16[slot] = [0, Q16_ONE, 0];
            self.shattered[slot] = true;
            self.active_mask[slot] = 0;
            self.break_tick[slot] = tick;
            self.broken_total = self.broken_total.saturating_add(1);
            return Some(SimDestructibleBreakEvent {
                tick,
                prop_id: self.prop_id[slot],
                scene_prop_idx: self.scene_prop_idx[slot],
                kind: self.kind[slot],
                pos_mm: [self.pos_x[slot], self.pos_y[slot], self.pos_z[slot]],
                base_y_mm: self.pos_y[slot] - self.hy[slot],
                shatter_dir_q16: dir_q16,
                surface_normal_q16: self.surface_normal_q16[slot],
                impulse_mm_s,
                fiery,
            });
        }

        self.wake_slot(slot, dir_q16, impulse_mm_s);
        None
    }

    fn wake_slot(&mut self, slot: usize, dir_q16: [i32; 3], impulse_mm_s: i32) {
        self.quiet_ticks[slot] = 0;
        self.impact_dir_q16[slot] = dir_q16;
        self.surface_normal_q16[slot] = [0, Q16_ONE, 0];
        // Lazy wake-on-contact with mass-scaled linear + tumbling angular velocity.
        let mass_scale = (18_000i64 * 1_000) / i64::from(self.mass_grams[slot].max(2_000));
        let imp_x = ((i64::from(dir_q16[0]) * i64::from(impulse_mm_s)) >> 16) as i32;
        let imp_y = (((i64::from(dir_q16[1]) * i64::from(impulse_mm_s)) >> 16) as i32).max(480);
        let imp_z = ((i64::from(dir_q16[2]) * i64::from(impulse_mm_s)) >> 16) as i32;
        self.active_mask[slot] = 1;
        self.vel_x[slot] = (self.vel_x[slot] + ((i64::from(imp_x) * mass_scale) / 1_000) as i32)
            .clamp(-16_000, 16_000);
        self.vel_y[slot] = (self.vel_y[slot] + ((i64::from(imp_y) * mass_scale) / 1_000) as i32)
            .clamp(-16_000, 16_000);
        self.vel_z[slot] = (self.vel_z[slot] + ((i64::from(imp_z) * mass_scale) / 1_000) as i32)
            .clamp(-16_000, 16_000);
        self.omega_x[slot] = (self.omega_x[slot] - imp_z / 2).clamp(-12_000, 12_000);
        self.omega_y[slot] = (self.omega_y[slot] + imp_x / 3).clamp(-12_000, 12_000);
        self.omega_z[slot] = (self.omega_z[slot] + imp_x / 2).clamp(-12_000, 12_000);
    }

    /// Standalone bubble damage. Scene shockwaves use the same impulse
    /// profile with floor checks and never spend a second health pool.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_radial_shockwave(
        &mut self,
        tick: u64,
        ox_mm: i32,
        oy_mm: i32,
        oz_mm: i32,
        radius_mm: i32,
        impulse_mm_s: i32,
        damage_bps: u16,
        fiery: bool,
        out_breaks: &mut Vec<SimDestructibleBreakEvent>,
    ) {
        let wave = impacts::Wave::new([ox_mm, oy_mm, oz_mm], radius_mm, impulse_mm_s, damage_bps);
        for slot in 0..self.count {
            if let Some(hit) = wave.at(self, slot)
                && let Some(brk) =
                    self.strike_slot(tick, slot, hit.dir, hit.speed, hit.damage_bps, fiery)
            {
                out_breaks.push(brk);
            }
        }
    }

    /// Write read-only snapshot for `SimWorld::destructibles_snapshot()`.
    pub fn write_snapshot(&self, tick: u64, last_step_us: u32, dst: &mut SimDestructibleSnapshot) {
        dst.tick = tick;
        dst.active_count = self.count as u16;
        dst.awake_count = self.awake_count() as u16;
        dst.broken_total = self.broken_total;
        dst.last_step_us = last_step_us;
        dst.tunnels_detected = self.tunnels_detected;
        dst.props.clear();
        dst.props.reserve(self.count);
        for i in 0..self.count {
            dst.props.push(DestructiblePropSnap {
                prop_id: self.prop_id[i],
                scene_prop_idx: self.scene_prop_idx[i],
                kind: self.kind[i],
                pos_mm: [self.pos_x[i], self.pos_y[i], self.pos_z[i]],
                vel_mm_s: [self.vel_x[i], self.vel_y[i], self.vel_z[i]],
                quat_q30: self.quat_q30[i],
                half_extents_mm: [self.hx[i], self.hy[i], self.hz[i]],
                hp_bps: self.hp_bps[i],
                awake: self.active_mask[i] != 0,
                broken: self.shattered[i],
                break_tick: self.break_tick[i],
                impact_dir_q16: self.impact_dir_q16[i],
                surface_normal_q16: self.surface_normal_q16[i],
            });
        }
    }

    /// Step all awake props inside the canonical standalone 28m × 28m courtyard + 28° stair
    /// environment (used by `run_destructibles_192_audit` to prove `<= 60 µs/tick`, `0` tunnels,
    /// `1T == MT`, `SIMD == scalar`, and `0` `100:1` trampolining!).
    pub fn step_audit_tick(&mut self, use_simd: bool, use_mt: bool) {
        let n = self.count;
        if n == 0 || self.awake_count() == 0 {
            return;
        }
        let mut prev_y = [0i32; MAX_DESTRUCTIBLE_BODIES];
        prev_y[..n].copy_from_slice(&self.pos_y[..n]);

        // Step 1: Bit-exact AVX2 / scalar SoA linear integration.
        integrate_soa_axis(
            &mut self.pos_x,
            &mut self.vel_x,
            &self.active_mask,
            0,
            use_simd,
        );
        integrate_soa_axis(
            &mut self.pos_y,
            &mut self.vel_y,
            &self.active_mask,
            GRAVITY_TICK_MM_S,
            use_simd,
        );
        integrate_soa_axis(
            &mut self.pos_z,
            &mut self.vel_z,
            &self.active_mask,
            0,
            use_simd,
        );

        // Step 2: Symmetric forward world bounds + prop-vs-prop primal sweep (1T or bit-exact MT!).
        if use_mt && n >= 64 {
            let mid = n / 2;
            let (px_l, px_r) = self.pos_x[..n].split_at_mut(mid);
            let (py_l, py_r) = self.pos_y[..n].split_at_mut(mid);
            let (pz_l, pz_r) = self.pos_z[..n].split_at_mut(mid);
            let (vx_l, vx_r) = self.vel_x[..n].split_at_mut(mid);
            let (vy_l, vy_r) = self.vel_y[..n].split_at_mut(mid);
            let (vz_l, vz_r) = self.vel_z[..n].split_at_mut(mid);
            let (hx_l, hx_r) = self.hx[..n].split_at(mid);
            let (hy_l, hy_r) = self.hy[..n].split_at(mid);
            let (hz_l, hz_r) = self.hz[..n].split_at(mid);
            let (am_l, am_r) = self.active_mask[..n].split_at(mid);

            std::thread::scope(|s| {
                let h0 = s.spawn(|| {
                    clamp_audit_bounds_slice(
                        px_l, py_l, pz_l, vx_l, vy_l, vz_l, hx_l, hy_l, hz_l, am_l,
                    );
                });
                clamp_audit_bounds_slice(
                    px_r, py_r, pz_r, vx_r, vy_r, vz_r, hx_r, hy_r, hz_r, am_r,
                );
                h0.join().expect("destructibles audit slice 0");
            });
        } else {
            clamp_audit_bounds_slice(
                &mut self.pos_x[..n],
                &mut self.pos_y[..n],
                &mut self.pos_z[..n],
                &mut self.vel_x[..n],
                &mut self.vel_y[..n],
                &mut self.vel_z[..n],
                &self.hx[..n],
                &self.hy[..n],
                &self.hz[..n],
                &self.active_mask[..n],
            );
        }

        // Forward primal prop-vs-prop sweep -> Backward primal prop-vs-prop sweep (`LWR-07`)!
        self.resolve_prop_vs_prop_grid_primal(false);
        self.resolve_prop_vs_prop_grid_primal(true);

        // Step 3: Post-primal world-bound re-projection + dual ascent + orientation + tunnel audit.
        for i in (0..n).rev() {
            if self.active_mask[i] == 0 {
                continue;
            }
            let grounded = clamp_audit_bounds_single(
                &mut self.pos_x[i],
                &mut self.pos_y[i],
                &mut self.pos_z[i],
                &mut self.vel_x[i],
                &mut self.vel_y[i],
                &mut self.vel_z[i],
                self.hx[i],
                self.hy[i],
                self.hz[i],
            );
            if grounded {
                let dy = self.pos_y[i] - prev_y[i];
                if dy.abs() <= 4 && self.vel_y[i].abs() < 600 {
                    self.vel_y[i] = 0;
                }
                self.dual_penalty_k[i] = (self.dual_penalty_k[i] + 2_000).min(12_000_000);
            } else {
                let k_min = (4 * i64::from(self.mass_grams[i])).max(4_000);
                self.dual_penalty_k[i] = ((self.dual_penalty_k[i] * 9) / 10).max(k_min);
            }
            self.integrate_orientation_and_sleep(i, grounded);

            let min_floor =
                audit_support_height_mm(self.pos_x[i], self.pos_z[i], self.hx[i], self.hz[i]);
            if self.pos_y[i] - self.hy[i] < min_floor - 2
                || self.pos_x[i] - self.hx[i] < -AUDIT_WALL_LIMIT_MM - 2
                || self.pos_x[i] + self.hx[i] > AUDIT_WALL_LIMIT_MM + 2
                || self.pos_z[i] - self.hz[i] < -AUDIT_WALL_LIMIT_MM - 2
                || self.pos_z[i] + self.hz[i] > AUDIT_WALL_LIMIT_MM + 2
            {
                self.tunnels_detected = self.tunnels_detected.saturating_add(1);
            }
        }
    }

    #[inline]
    fn integrate_orientation_and_sleep(&mut self, i: usize, grounded: bool) {
        if self.omega_x[i] != 0 || self.omega_y[i] != 0 || self.omega_z[i] != 0 {
            self.quat_q30[i] = quat_integrate_omega(
                self.quat_q30[i],
                [self.omega_x[i], self.omega_y[i], self.omega_z[i]],
            );
            let damp = if grounded { 82 } else { 98 };
            self.omega_x[i] = (self.omega_x[i] * damp) / 100;
            self.omega_y[i] = (self.omega_y[i] * damp) / 100;
            self.omega_z[i] = (self.omega_z[i] * damp) / 100;
            if self.omega_x[i].abs() < 25 {
                self.omega_x[i] = 0;
            }
            if self.omega_y[i].abs() < 25 {
                self.omega_y[i] = 0;
            }
            if self.omega_z[i].abs() < 25 {
                self.omega_z[i] = 0;
            }
        }
        let speed_l1 = self.vel_x[i].abs() + self.vel_y[i].abs() + self.vel_z[i].abs();
        let omega_l1 = self.omega_x[i].abs() + self.omega_y[i].abs() + self.omega_z[i].abs();
        if grounded && speed_l1 < 65 && omega_l1 < 80 {
            self.quiet_ticks[i] = self.quiet_ticks[i].saturating_add(1);
            if self.quiet_ticks[i] >= SLEEP_TICKS_THRESHOLD {
                self.vel_x[i] = 0;
                self.vel_y[i] = 0;
                self.vel_z[i] = 0;
                self.omega_x[i] = 0;
                self.omega_y[i] = 0;
                self.omega_z[i] = 0;
                self.active_mask[i] = 0;
            }
        } else {
            self.quiet_ticks[i] = 0;
        }
    }

    /// Rebuild the footprint index for each mass-weighted contact sweep.
    /// The reverse sweep sees the corrections made by the forward sweep.
    fn resolve_prop_vs_prop_grid_primal(&mut self, reverse: bool) {
        self.resolve_contacts(reverse, None);
    }

    #[inline]
    fn resolve_contacts(&mut self, reverse: bool, levels: Option<&[u8; MAX_DESTRUCTIBLE_BODIES]>) {
        let n = self.count;
        let grid = PropGrid::build(
            self.center_x_mm,
            self.center_z_mm,
            n,
            &self.active_mask,
            &self.shattered,
            |i| [self.pos_x[i], self.pos_z[i], self.hx[i], self.hz[i]],
        );

        for step_idx in 0..n {
            let i = if reverse { n - 1 - step_idx } else { step_idx };
            for j in grid.contacts(i) {
                if let Some(levels) = levels
                    && levels[i] != levels[j]
                {
                    continue;
                }
                let dx = self.pos_x[j] - self.pos_x[i];
                let dy = self.pos_y[j] - self.pos_y[i];
                let dz = self.pos_z[j] - self.pos_z[i];
                let ox = (self.hx[i] + self.hx[j]) - dx.abs();
                let oy = (self.hy[i] + self.hy[j]) - dy.abs();
                let oz = (self.hz[i] + self.hz[j]) - dz.abs();
                if ox > 0 && oy > 0 && oz > 0 {
                    // Lazy wake sleeping neighbor on dynamic/lateral impact (avoid thrashing a
                    // peacefully sleeping floor-braced support underneath a resting stack!).
                    let calm_vertical_rest =
                        oy <= ox && oy <= oz && dy < 0 && self.vel_y[i] >= -650;
                    if self.active_mask[j] == 0 && !calm_vertical_rest {
                        self.active_mask[j] = 1;
                        self.quiet_ticks[j] = 0;
                    }
                    // Mass-weighted AVBD primal split (`w_i = inv_m_i / (inv_m_i + inv_m_j)` in Q16).
                    // For vertical stacking (`oy <= ox && oy <= oz`), give the upper resting body full
                    // upward resolution when the lower body is floor-braced (eliminates 100:1 trampolining!).
                    let inv_i = self.inv_mass_q20[i];
                    let inv_j = self.inv_mass_q20[j];
                    let inv_sum = (inv_i + inv_j).max(1);
                    let wi_q16 =
                        ((inv_i * i64::from(Q16_ONE)) / inv_sum).clamp(1, i64::from(Q16_ONE) - 1);
                    let wj_q16 = i64::from(Q16_ONE) - wi_q16;

                    if oy <= ox && oy <= oz {
                        // Lower body is braced by support below; upper body lifts cleanly with
                        // floor-reacted zero-restitution resting clamp (`LWR-07`: prevents 100:1
                        // heavy-on-light stacks from accumulating downward drift & trampolining!).
                        let (lower, upper) = if dy >= 0 { (i, j) } else { (j, i) };
                        self.pos_y[upper] += oy;
                        let rvn = self.vel_y[upper] - self.vel_y[lower];
                        if rvn < 0 {
                            let restit_bps = if rvn < -650 { 1_800 } else { 0 };
                            if restit_bps == 0 {
                                // Resting support: floor reacts through `lower`, halting `upper` cleanly!
                                let floor_v = self.vel_y[lower].max(0);
                                if self.vel_y[upper] < floor_v {
                                    self.vel_y[upper] = floor_v;
                                }
                            } else {
                                let bounce_v = ((-i64::from(rvn) * restit_bps) / 10_000) as i32;
                                self.vel_y[upper] = bounce_v.min(4_000);
                            }
                        }
                    } else if ox <= oz {
                        let s = if dx >= 0 { 1 } else { -1 };
                        let pi = ((i64::from(ox) * wi_q16) >> 16) as i32;
                        let pj = ox - pi;
                        self.pos_x[i] -= s * pi;
                        self.pos_x[j] += s * pj;
                        let rvn = (self.vel_x[j] - self.vel_x[i]) * s;
                        if rvn < 0 {
                            let jn = (-i64::from(rvn) * 11_500) / 10_000;
                            self.vel_x[i] -= s * (((jn * wi_q16) >> 16) as i32);
                            self.vel_x[j] += s * (((jn * wj_q16) >> 16) as i32);
                            self.omega_z[j] = (self.omega_z[j]
                                + s * ((((jn * wj_q16) >> 16) as i32) / 4))
                                .clamp(-10_000, 10_000);
                        }
                    } else {
                        let s = if dz >= 0 { 1 } else { -1 };
                        let pi = ((i64::from(oz) * wi_q16) >> 16) as i32;
                        let pj = oz - pi;
                        self.pos_z[i] -= s * pi;
                        self.pos_z[j] += s * pj;
                        let rvn = (self.vel_z[j] - self.vel_z[i]) * s;
                        if rvn < 0 {
                            let jn = (-i64::from(rvn) * 11_500) / 10_000;
                            self.vel_z[i] -= s * (((jn * wi_q16) >> 16) as i32);
                            self.vel_z[j] += s * (((jn * wj_q16) >> 16) as i32);
                            self.omega_x[j] = (self.omega_x[j]
                                - s * ((((jn * wj_q16) >> 16) as i32) / 4))
                                .clamp(-10_000, 10_000);
                        }
                    }
                }
            }
        }
    }

    pub fn hash_into(&self, h: &mut jianghu_core::StateHasher) {
        h.bytes(b"jianghu.sim.u2.destructibles192.v1")
            .u32(self.count as u32)
            .u32(self.broken_total)
            .u32(self.tunnels_detected);
        for i in 0..self.count {
            h.u32(u32::from(self.prop_id[i]))
                .i32(self.pos_x[i])
                .i32(self.pos_y[i])
                .i32(self.pos_z[i])
                .i32(self.vel_x[i])
                .i32(self.vel_y[i])
                .i32(self.vel_z[i])
                .i32(self.quat_q30[i][0])
                .i32(self.quat_q30[i][1])
                .i32(self.quat_q30[i][2])
                .i32(self.quat_q30[i][3])
                .i32(self.active_mask[i])
                .u8(u8::from(self.shattered[i]));
        }
    }

    pub fn state_hash(&self) -> StateHash {
        let mut h = StateHash::builder();
        self.hash_into(&mut h);
        h.finish()
    }
}

/// Canonical standalone courtyard + 28° 10-step staircase height function for headless 192-body audit.
#[inline]
const fn audit_courtyard_floor_mm(x_mm: i32, z_mm: i32) -> i32 {
    if x_mm >= -10_600 && x_mm <= -6_400 {
        if z_mm >= -10_000 && z_mm <= -5_000 {
            return 2_600;
        }
        if z_mm > -5_000 && z_mm < -200 {
            let t = z_mm + 5_000; // 0..4_800
            let step = t / 480; // 0..9
            let y = 2_600 - (step + 1) * 260;
            return if y > 0 { y } else { 0 };
        }
    }
    0
}

#[inline]
fn audit_support_height_mm(x: i32, z: i32, hx: i32, hz: i32) -> i32 {
    CourtyardBounds::support_height_mm(x, z, hx, hz, audit_courtyard_floor_mm)
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn clamp_audit_bounds_single(
    px: &mut i32,
    py: &mut i32,
    pz: &mut i32,
    vx: &mut i32,
    vy: &mut i32,
    vz: &mut i32,
    hx: i32,
    hy: i32,
    hz: i32,
) -> bool {
    const BOUNDS: CourtyardBounds = CourtyardBounds {
        wall_limit_mm: AUDIT_WALL_LIMIT_MM,
        pillars_mm: AUDIT_PILLARS_MM,
        min_bounce_mm_s: 650,
        bounce_percent: 25,
    };
    BOUNDS.project(
        [px, py, pz],
        [vx, vy, vz],
        [hx, hy, hz],
        audit_courtyard_floor_mm,
    )
}

#[allow(clippy::too_many_arguments, clippy::needless_range_loop)]
fn clamp_audit_bounds_slice(
    px: &mut [i32],
    py: &mut [i32],
    pz: &mut [i32],
    vx: &mut [i32],
    vy: &mut [i32],
    vz: &mut [i32],
    hx: &[i32],
    hy: &[i32],
    hz: &[i32],
    active_mask: &[i32],
) {
    for i in 0..px.len() {
        if active_mask[i] != 0 {
            clamp_audit_bounds_single(
                &mut px[i], &mut py[i], &mut pz[i], &mut vx[i], &mut vy[i], &mut vz[i], hx[i],
                hy[i], hz[i],
            );
        }
    }
}

/// Bit-exact AVX2 + portable scalar 192-body SoA linear integration.
#[inline]
pub fn integrate_soa_axis(
    pos: &mut [i32; MAX_DESTRUCTIBLE_BODIES],
    vel: &mut [i32; MAX_DESTRUCTIBLE_BODIES],
    active_mask: &[i32; MAX_DESTRUCTIBLE_BODIES],
    accel_tick: i32,
    use_simd: bool,
) {
    if use_simd {
        #[cfg(target_arch = "x86_64")]
        {
            if std::arch::is_x86_feature_detected!("avx2") {
                // SAFETY: AVX2 detected above; fixed 192-lane arrays (`24 × 8`).
                unsafe {
                    integrate_soa_axis_avx2(
                        pos.as_mut_ptr(),
                        vel.as_mut_ptr(),
                        active_mask.as_ptr(),
                        accel_tick,
                    );
                }
                return;
            }
        }
    }
    integrate_soa_axis_scalar(pos, vel, active_mask, accel_tick);
}

#[inline]
pub fn integrate_soa_axis_scalar(
    pos: &mut [i32; MAX_DESTRUCTIBLE_BODIES],
    vel: &mut [i32; MAX_DESTRUCTIBLE_BODIES],
    active_mask: &[i32; MAX_DESTRUCTIBLE_BODIES],
    accel_tick: i32,
) {
    for i in 0..MAX_DESTRUCTIBLE_BODIES {
        if active_mask[i] != 0 {
            let v = vel[i].wrapping_add(accel_tick);
            vel[i] = v;
            pos[i] = pos[i].wrapping_add(v.wrapping_mul(DT_60HZ_Q16) >> 16);
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn integrate_soa_axis_avx2(
    pos: *mut i32,
    vel: *mut i32,
    active_mask: *const i32,
    accel_tick: i32,
) {
    use std::arch::x86_64::*;
    let v_acc = _mm256_set1_epi32(accel_tick);
    let v_dt = _mm256_set1_epi32(DT_60HZ_Q16);
    let v_zero = _mm256_setzero_si256();
    for chunk in 0..(MAX_DESTRUCTIBLE_BODIES / 8) {
        let off = chunk * 8;
        // SAFETY: `off + 8 <= 192`, unaligned loads/stores within fixed 192-lane arrays.
        unsafe {
            let m_raw = _mm256_loadu_si256(active_mask.add(off) as *const __m256i);
            let m_active = _mm256_cmpgt_epi32(m_raw, v_zero);
            let v_old = _mm256_loadu_si256(vel.add(off) as *const __m256i);
            let v_upd = _mm256_add_epi32(v_old, v_acc);
            let v_next = _mm256_blendv_epi8(v_old, v_upd, m_active);
            _mm256_storeu_si256(vel.add(off) as *mut __m256i, v_next);

            let dp = _mm256_srai_epi32(_mm256_mullo_epi32(v_next, v_dt), 16);
            let p_old = _mm256_loadu_si256(pos.add(off) as *const __m256i);
            let p_upd = _mm256_add_epi32(p_old, dp);
            let p_next = _mm256_blendv_epi8(p_old, p_upd, m_active);
            _mm256_storeu_si256(pos.add(off) as *mut __m256i, p_next);
        }
    }
}

fn build_192_audit_bubble(seed: u64) -> DestructibleBubble192 {
    let mut rng = RngService::new(seed);
    let battle = rng.stream(RngStreamId::Battle);
    let mut b = DestructibleBubble192::empty();
    b.count = MAX_DESTRUCTIBLE_BODIES;
    let kinds = [
        DestructiblePropKind::WineJar,
        DestructiblePropKind::TeaTable,
        DestructiblePropKind::WoodBench,
        DestructiblePropKind::StoneGuardianLion,
    ];
    for i in 0..MAX_DESTRUCTIBLE_BODIES {
        let kind = kinds[i & 3];
        let he = kind.half_extents_mm();
        let mass_g = kind.mass_grams();
        let gx = (i % 16) as i32;
        let gz = (i / 16) as i32;
        let x = -11_200 + gx * 1_450 + battle.range_i32(-140, 140);
        let z = -7_600 + gz * 1_350 + battle.range_i32(-140, 140);
        let floor_y = audit_support_height_mm(x, z, he[0], he[2]);
        let lift = battle.range_i32(180, 1_400);
        b.prop_id[i] = i as u16;
        b.kind[i] = kind;
        b.mass_grams[i] = mass_g;
        b.inv_mass_q20[i] = ((1i64 << 20) * 1_000) / i64::from(mass_g);
        b.hx[i] = he[0];
        b.hy[i] = he[1];
        b.hz[i] = he[2];
        b.pos_x[i] = x;
        b.pos_y[i] = floor_y + he[1] + lift;
        b.pos_z[i] = z;
        b.vel_x[i] = battle.range_i32(-6_500, 6_500);
        b.vel_y[i] = battle.range_i32(-2_500, 3_500);
        b.vel_z[i] = battle.range_i32(-6_500, 6_500);
        b.omega_x[i] = battle.range_i32(-4_200, 4_200);
        b.omega_y[i] = battle.range_i32(-4_200, 4_200);
        b.omega_z[i] = battle.range_i32(-4_200, 4_200);
        b.quat_q30[i] = QUAT_IDENTITY_Q30;
        b.active_mask[i] = 1;
        b.dual_penalty_k[i] = (4 * i64::from(mass_g)).max(4_000);
    }
    b
}

/// Verifies `100:1` heavy-on-light resting stack stability (120 kg `StoneGuardianLion` stacked on
/// 1.2 kg light `TeaTable`) proving symmetric fwd+bwd primal sweeps prevent trampolining!
pub fn verify_100to1_stack_no_trampoline() -> (bool, i32) {
    let mut b = DestructibleBubble192::empty();
    b.count = 2;
    // Slot 0: light 1.2 kg base table resting on floor (`y = 380 mm`).
    b.prop_id[0] = 0;
    b.kind[0] = DestructiblePropKind::TeaTable;
    b.mass_grams[0] = 1_200;
    b.inv_mass_q20[0] = ((1i64 << 20) * 1_000) / 1_200;
    b.hx[0] = 520;
    b.hy[0] = 380;
    b.hz[0] = 360;
    b.pos_x[0] = 0;
    b.pos_y[0] = 380;
    b.pos_z[0] = 0;
    b.active_mask[0] = 1;

    // Slot 1: heavy 120 kg stone lion (`100:1` mass ratio!) stacked right on top (`y = 760 + 620`).
    b.prop_id[1] = 1;
    b.kind[1] = DestructiblePropKind::StoneGuardianLion;
    b.mass_grams[1] = 120_000;
    b.inv_mass_q20[1] = ((1i64 << 20) * 1_000) / 120_000;
    b.hx[1] = 440;
    b.hy[1] = 620;
    b.hz[1] = 440;
    b.pos_x[1] = 0;
    b.pos_y[1] = 760 + 620;
    b.pos_z[1] = 0;
    b.active_mask[1] = 1;

    let mut max_rebound_vy = 0i32;
    for _ in 0..90 {
        b.step_audit_tick(true, false);
        max_rebound_vy = max_rebound_vy.max(b.vel_y[0]).max(b.vel_y[1]);
    }
    let stable = b.tunnels_detected == 0
        && max_rebound_vy <= 50
        && b.pos_y[0] == 380
        && (b.pos_y[1] - (760 + 620)).abs() <= 4;
    (stable, max_rebound_vy)
}

/// Headless 192-body AVBD audit for `jianghu_bench --sota-physics-audit`.
pub fn run_destructibles_192_audit(seed: u64) -> DestructibleAuditReport {
    const TICKS: usize = 90;

    let mut sleepy = DestructibleBubble192::empty();
    sleepy.count = 4;
    let sleep_h0 = sleepy.state_hash();
    sleepy.step_audit_tick(true, false);
    let lazy_sleep_zero_drift = sleepy.state_hash() == sleep_h0 && sleepy.awake_count() == 0;

    let run_once = |use_simd: bool, use_mt: bool| -> (DestructibleBubble192, f64, StateHash) {
        let mut b = build_192_audit_bubble(seed);
        let t0 = Instant::now();
        for _ in 0..TICKS {
            b.step_audit_tick(use_simd, use_mt);
        }
        let us = (t0.elapsed().as_nanos() as f64) / (TICKS as f64 * 1_000.0);
        let h = b.state_hash();
        (b, us, h)
    };

    let (_b1, us1, h1) = run_once(true, false);
    let (b2, us2, h2) = run_once(true, false);
    let (_b3, us3, _h3) = run_once(true, false);
    let (_bs, _uss, h_scalar) = run_once(false, false);
    let (_bm, _usm, h_mt) = run_once(true, true);
    let (heavy_on_light_100to1_stable, max_100to1_rebound_vy_mm_s) =
        verify_100to1_stack_no_trampoline();

    DestructibleAuditReport {
        destructible_192_us: us1.min(us2).min(us3),
        destructible_wall_floor_tunnels: b2.tunnels_detected,
        mt_1t_hash_match: h1 == h_mt,
        simd_scalar_hash_match: h1 == h_scalar && h1 == h2,
        lazy_sleep_zero_drift,
        heavy_on_light_100to1_stable,
        max_100to1_rebound_vy_mm_s,
        bench_hash: h1,
    }
}

impl SimWorld {
    pub(super) fn step_keg_blasts(&mut self) {
        if self.pending_keg_blasts.is_empty() {
            return;
        }
        let mut ready = Vec::new();
        let mut i = 0;
        while i < self.pending_keg_blasts.len() {
            if self.pending_keg_blasts[i].delay_ticks == 0 {
                ready.push(self.pending_keg_blasts.swap_remove(i));
            } else {
                self.pending_keg_blasts[i].delay_ticks -= 1;
                i += 1;
            }
        }
        for blast in ready {
            let local = self.combat_physics_v2_enabled;
            let elevation = if local { blast.base_y_mm } else { 0 };
            self.keg_explosions_total = self.keg_explosions_total.saturating_add(1);
            let pan = ((blast.x_mm - self.player.x_mm) as f32 / 16_000.0).clamp(-1.0, 1.0);
            self.emit_audio(SimAudioKind::KegExplosion, pan, 0.98);
            self.emit_vfx(
                SimVfxKind::FireMeteorLotus,
                blast.x_mm,
                elevation + 220,
                blast.z_mm,
                0,
                3_900,
                2,
                true,
                [1.0, 0.42, 0.12],
                [6.2, 2.2, 0.35],
            );
            self.resolve_road_strike([blast.x_mm, blast.z_mm], 3_900, 2, true);
            self.add_decal(DecalKind::ScorchMark, blast.x_mm, blast.z_mm, 2_900, 0);
            self.spawn_debris(
                blast.x_mm,
                elevation + 560,
                blast.z_mm,
                PropMaterial::IronBrazier,
                16,
                0,
                true,
            );
            self.screen_shake_bps = self.screen_shake_bps.max(5_400);

            let mut hits = 0usize;
            let r2 = 4_300i64 * 4_300i64;
            let t0 = self.agents.tier0_count;
            for a in 0..t0 {
                if (local && self.agents.floor_level[a] != blast.floor_level)
                    || self.agents.ai_state[a] == AI_DEAD
                    || !matches!(
                        Faction::from_u8(self.agents.faction[a]),
                        Faction::BlackwindBandit
                            | Faction::WildlingWolf
                            | Faction::WildlingBoar
                            | Faction::WildlingTiger
                    )
                {
                    continue;
                }
                let dx = i64::from(self.agents.rel_x_mm[a] - blast.x_mm);
                let dz = i64::from(self.agents.rel_z_mm[a] - blast.z_mm);
                if dx * dx + dz * dz <= r2 {
                    let dir = atan2_u16(dz as i32, dx as i32);
                    self.damage_agent(a, 148, dir, 8_600, 34, 0, 180, true, ElemAxis::Fire);
                    hits += 1;
                }
            }

            let mut props_hit = 0usize;
            let pr2 = 3_950i64 * 3_950i64;
            let prop_count = self.scene.props.len();
            let mut chain_targets = Vec::new();
            for pi in 0..prop_count {
                let p = &self.scene.props[pi];
                if p.is_destroyed || (local && p.floor_level != blast.floor_level) {
                    continue;
                }
                let dx = i64::from(p.x_mm - blast.x_mm);
                let dz = i64::from(p.z_mm - blast.z_mm);
                if dx * dx + dz * dz <= pr2 {
                    chain_targets.push((pi, atan2_u16(dz as i32, dx as i32), p.kind));
                }
            }
            for (pi, dir, kind) in chain_targets {
                let broke = self.damage_prop(pi, 80, dir, true);
                if broke {
                    props_hit += 1;
                    if kind == PropKind::PowderKeg
                        && blast.chain_depth < 6
                        && let Some(last) = self.pending_keg_blasts.last_mut()
                    {
                        last.delay_ticks = 6;
                        last.chain_depth = blast.chain_depth + 1;
                    }
                }
            }
            if hits > 0 || props_hit > 0 {
                let tag = if blast.chain_depth > 0 {
                    "火药连爆"
                } else {
                    "火药轰爆"
                };
                self.push_log(
                    format!("【{tag}】震伤 {hits} 敌 · 毁物 {props_hit}"),
                    [1.0, 0.56, 0.22],
                );
            }
        }
    }

    pub fn damage_prop(&mut self, prop_idx: usize, damage: i32, dir_yaw: u16, fiery: bool) -> bool {
        self.resolve_prop_hit(prop_idx, damage, dir_yaw, fiery, None)
    }

    fn resolve_prop_hit(
        &mut self,
        prop_idx: usize,
        damage: i32,
        dir_yaw: u16,
        fiery: bool,
        shove: Option<impacts::Shove>,
    ) -> bool {
        let p = &mut self.scene.props[prop_idx];
        if p.is_destroyed {
            return false;
        }
        // Interactive `玄宫火阵` subterranean ritual brazier puzzle inside `昭陵地宫 · 秘藏偏殿`:
        // striking any of the 4 interior braziers ignites its ritual seal instead of smashing it;
        // lighting all 4 shatters `玄宫护陵 · 石甲傀`'s stone armor & awards a mythic curio.
        if p.kind == PropKind::BronzeBrazier
            && let Some(slot) = TOMB_RITUAL_BRAZIERS
                .iter()
                .position(|&(bx, bz)| (p.x_mm - bx).abs() <= 400 && (p.z_mm - bz).abs() <= 400)
        {
            let px = p.x_mm;
            let pz = p.z_mm;
            p.hp = PropKind::BronzeBrazier.max_hp();
            p.hit_flash = 10;
            self.prop_hit_flash_ticks = self.prop_hit_flash_ticks.max(10);
            let bit = 1u8 << slot;
            if (self.tomb_braziers_lit & bit) == 0 {
                self.tomb_braziers_lit |= bit;
                let lit = self.tomb_braziers_lit.count_ones();
                self.emit_audio(SimAudioKind::RitualBell, 0.0, 0.90);
                self.emit_vfx(
                    SimVfxKind::ChargeStageGlint,
                    px,
                    820,
                    pz,
                    dir_yaw,
                    1_900,
                    2,
                    true,
                    [1.0, 0.68, 0.24],
                    [5.4, 2.5, 0.45],
                );
                self.add_decal(DecalKind::ScorchMark, px, pz, 1_450, dir_yaw);
                if lit < 4 {
                    self.push_log(
                        format!("【玄宫火阵】燃灯 {lit}/4 · 石室地脉震动！"),
                        [1.0, 0.78, 0.34],
                    );
                } else {
                    self.complete_tomb_brazier_puzzle();
                }
            }
            return true;
        }
        p.hp = (i32::from(p.hp) - damage).max(0) as i16;
        p.hit_flash = 8;
        self.prop_hit_flash_ticks = self.prop_hit_flash_ticks.max(8);
        let kind = p.kind;
        let mat = kind.material();
        let px = p.x_mm;
        let py = p.y_mm;
        let pz = p.z_mm;
        let broke = p.hp <= 0;
        if broke {
            p.is_destroyed = true;
            if kind == PropKind::PowderKeg {
                self.pending_keg_blasts.push(PendingKegBlast {
                    floor_level: p.floor_level,
                    base_y_mm: py,
                    x_mm: px,
                    z_mm: pz,
                    delay_ticks: 2,
                    chain_depth: 0,
                });
            }
            let pan = ((px - self.player.x_mm) as f32 / 14_000.0).clamp(-1.0, 1.0);
            self.audio_queue.push(SimAudioEvent {
                tick: self.tick,
                kind: SimAudioKind::PropBreak(mat),
                pan,
                gain: 0.44,
            });
            let count = match kind {
                PropKind::TeaTable
                | PropKind::ServingCounter
                | PropKind::InkScreen
                | PropKind::DoorLeaf => 14,
                PropKind::WineVat | PropKind::WeaponRack | PropKind::StallTable => 11,
                _ => 8,
            };
            let is_ember = fiery
                || matches!(
                    kind,
                    PropKind::BronzeBrazier | PropKind::HangingLantern | PropKind::StreetLantern
                );
            self.spawn_debris(px, py + 480, pz, mat, count, dir_yaw, is_ember);
            let puff_col = match mat {
                PropMaterial::Ceramic => [0.76, 0.52, 0.30],
                PropMaterial::Bamboo => [0.34, 0.72, 0.34],
                PropMaterial::IronBrazier => [1.0, 0.52, 0.18],
                PropMaterial::SilkLantern => [1.0, 0.36, 0.20],
                PropMaterial::PaperScreen => [0.86, 0.82, 0.72],
                _ => [0.68, 0.48, 0.28],
            };
            self.emit_vfx(
                SimVfxKind::PropShatterPuff,
                px,
                py + 520,
                pz,
                dir_yaw,
                kind.radius_mm() * 2 + 450,
                0,
                is_ember,
                puff_col,
                if is_ember {
                    [6.2, 2.8, 0.8]
                } else {
                    [1.4, 1.2, 0.9]
                },
            );
            match kind {
                PropKind::WineJar | PropKind::WineVat | PropKind::AmphoraCluster => {
                    self.add_decal(
                        DecalKind::WineSpill,
                        px,
                        pz,
                        if kind == PropKind::WineVat {
                            1_650
                        } else {
                            1_150
                        },
                        dir_yaw,
                    );
                }
                PropKind::BronzeBrazier | PropKind::PowderKeg | PropKind::TeaKettleStove => {
                    self.add_decal(DecalKind::ScorchMark, px, pz, 1_650, dir_yaw);
                }
                PropKind::InkScreen => {
                    self.add_decal(DecalKind::InkSlash, px, pz, 1_500, dir_yaw);
                }
                PropKind::TeaTable
                | PropKind::ServingCounter
                | PropKind::DoorLeaf
                | PropKind::StallTable
                | PropKind::SilkLoom
                | PropKind::FirewoodStack => {
                    self.add_decal(DecalKind::WoodDust, px, pz, 1_350, dir_yaw);
                }
                _ => {}
            }
            // M33 Physical Substance Release: vessels spill interactive liquid/vapor/ember/jade pools!
            match kind.contained_substance() {
                Some(SubstanceKind::PureWater) => {
                    self.spawn_substance_pool(SubstancePoolKind::Water, px, py, pz, 3_100, 480);
                    self.emit_audio(SimAudioKind::SubstanceSplash, pan, 0.78);
                    self.push_log(
                        "【清泉四溅】水洼已成，遇寒凝冰、遇雷传导！",
                        [0.46, 0.84, 0.98],
                    );
                }
                Some(SubstanceKind::FermentedLiquor) => {
                    let pkind = if fiery {
                        SubstancePoolKind::FireSea
                    } else {
                        SubstancePoolKind::Alcohol
                    };
                    self.spawn_substance_pool(pkind, px, py, pz, 2_700, 420);
                    self.emit_audio(
                        if fiery {
                            SimAudioKind::OilIgnite
                        } else {
                            SimAudioKind::SubstanceSplash
                        },
                        pan,
                        0.74,
                    );
                }
                Some(SubstanceKind::LampOil) => {
                    let pkind = if fiery {
                        SubstancePoolKind::FireSea
                    } else {
                        SubstancePoolKind::LampOil
                    };
                    self.spawn_substance_pool(pkind, px, py, pz, 3_300, 480);
                    self.emit_audio(
                        if fiery {
                            SimAudioKind::OilIgnite
                        } else {
                            SimAudioKind::SubstanceSplash
                        },
                        pan,
                        0.82,
                    );
                    self.push_log(
                        if fiery {
                            "【猛火桐油 · 烈焰火海】油缸炸裂瞬燃！"
                        } else {
                            "【猛火桐油】黑油满地，遇火星即成火海！"
                        },
                        [1.0, 0.56, 0.20],
                    );
                }
                Some(SubstanceKind::HerbalResin) => {
                    self.spawn_substance_pool(
                        SubstancePoolKind::HerbalMist,
                        px,
                        py,
                        pz,
                        3_500,
                        420,
                    );
                    self.emit_audio(SimAudioKind::HerbGather, pan, 0.78);
                    self.push_log(
                        "【百草药雾】丹香弥散，立于雾中可缓缓回气养血！",
                        [0.48, 0.92, 0.58],
                    );
                }
                Some(SubstanceKind::CoalCharcoal) => {
                    self.spawn_substance_pool(
                        SubstancePoolKind::CharcoalEmbers,
                        px,
                        py,
                        pz,
                        2_400,
                        380,
                    );
                    self.emit_audio(SimAudioKind::OilIgnite, pan, 0.68);
                }
                Some(SubstanceKind::CrystallineJade) => {
                    self.player.qi_x10 = (self.player.qi_x10 + 450).min(self.player.max_qi_x10);
                    self.grant_rage_bps(650);
                    self.substance_reactions_total =
                        self.substance_reactions_total.saturating_add(1);
                    self.emit_audio(SimAudioKind::JadeShatter, pan, 0.92);
                    self.emit_vfx(
                        SimVfxKind::SubstanceReactionBurst,
                        px,
                        py + 720,
                        pz,
                        dir_yaw,
                        3_200,
                        2,
                        true,
                        [0.26, 0.92, 0.66],
                        [1.8, 6.4, 4.4],
                    );
                    self.push_log("【昆仑灵玉碎裂】灵气奔涌，内力 +45！", [0.36, 0.94, 0.70]);
                }
                Some(SubstanceKind::DriedThatch) if fiery => {
                    self.spawn_substance_pool(SubstancePoolKind::FireSea, px, py, pz, 2_800, 320);
                    self.emit_audio(SimAudioKind::OilIgnite, pan, 0.76);
                }
                _ => {}
            }
            // Also burst the adjacent paired double-door leaf open cleanly for wide doorway flow.
            if kind == PropKind::DoorLeaf {
                for other in 0..self.scene.props.len() {
                    if other != prop_idx
                        && !self.scene.props[other].is_destroyed
                        && self.scene.props[other].kind == PropKind::DoorLeaf
                        && (self.scene.props[other].x_mm - px).abs() < 2_800
                        && (self.scene.props[other].z_mm - pz).abs() < 900
                    {
                        self.damage_prop(other, 999, dir_yaw, fiery);
                    }
                }
            }
            // Drop any tabletop wine jars perched directly on a smashed tea table.
            if kind == PropKind::TeaTable {
                for other in 0..self.scene.props.len() {
                    if !self.scene.props[other].is_destroyed
                        && self.scene.props[other].y_mm > 500
                        && (self.scene.props[other].x_mm - px).abs() < 900
                        && (self.scene.props[other].z_mm - pz).abs() < 900
                    {
                        self.damage_prop(other, 999, dir_yaw, fiery);
                    }
                }
            }
            let heat = kind.crime_heat_on_break();
            if heat > 0 {
                self.alert_witnesses(px, pz, 16_000, heat);
            }
        } else {
            self.spawn_debris(px, py + 520, pz, mat, 3, dir_yaw, fiery);
        }
        if self.combat_physics_v2_enabled {
            self.mirror_prop_hit(prop_idx, damage, dir_yaw, fiery, shove);
        }
        broke
    }

    pub(super) fn complete_tomb_brazier_puzzle(&mut self) {
        self.emit_audio(SimAudioKind::UltimateRelease, 0.0, 0.92);
        let boss_opt = self.agents.cold.iter().find_map(|(&idx_u32, c)| {
            let i = idx_u32 as usize;
            (c.is_boss
                && i < self.agents.tier0_count
                && self.agents.ai_state[i] != AI_DEAD
                && self.agents.home_x_mm[i] < -80_000
                && self.agents.home_z_mm[i] < -42_000)
                .then_some(i)
        });
        if let Some(bi) = boss_opt {
            let bx = self.agents.rel_x_mm[bi];
            let bz = self.agents.rel_z_mm[bi];
            self.agents.posture[bi] = 0;
            self.agents.stun_ticks[bi] = self.agents.stun_ticks[bi].max(80);
            self.agents.ai_state[bi] = AI_STUNNED;
            self.damage_agent(bi, 110, 0, 4_200, 80, 0, 200, true, ElemAxis::Fire);
            self.emit_vfx(
                SimVfxKind::DeflectRing,
                bx,
                1_080,
                bz,
                0,
                3_200,
                2,
                true,
                [1.0, 0.84, 0.34],
                [6.4, 4.6, 0.95],
            );
        }
        self.hero_build.copper_wen = self.hero_build.copper_wen.saturating_add(880);
        if self.hero_build.treasures.len() < 36 {
            self.hero_build.treasures.push(TreasureRelic {
                name_zh: "昭陵金缕玉匣印",
                provenance_zh: "昭陵地宫",
                rarity: ItemRarity::Mythic,
                value_wen: 5_800,
            });
        }
        self.recompute_hero_stats();
        self.push_log(
            "【玄宫火阵大成】石傀护甲崩碎 · 获传世奇珍「昭陵金缕玉匣印」！",
            [1.0, 0.84, 0.36],
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn spawn_debris(
        &mut self,
        x_mm: i32,
        y_mm: i32,
        z_mm: i32,
        material: PropMaterial,
        count: usize,
        dir_yaw: u16,
        is_ember: bool,
    ) {
        let base_y_mm = if self.active_tomb.active_inside && y_mm > -5_000 {
            y_mm + TOMB_FLOOR_Y_MM
        } else {
            y_mm
        };
        let s = self.rng.stream(RngStreamId::Battle);
        for _ in 0..count {
            let spread = s.range_i32(-22_000, 22_000) as i16 as u16;
            let yaw = dir_yaw.wrapping_add(spread);
            let hspd = s.range_i32(2_400, 8_600);
            let vy = if is_ember {
                s.range_i32(4_200, 9_800)
            } else {
                s.range_i32(2_800, 7_200)
            };
            let slot = &mut self.debris[self.debris_cursor];
            self.debris_cursor = (self.debris_cursor + 1) % MAX_DEBRIS;
            *slot = DebrisChunk {
                active: true,
                material,
                x_mm: x_mm + s.range_i32(-240, 240),
                y_mm: base_y_mm + s.range_i32(-80, 320),
                z_mm: z_mm + s.range_i32(-240, 240),
                vx_mm: (cos_bps(yaw) * hspd) / 10_000,
                vy_mm: vy,
                vz_mm: (sin_bps(yaw) * hspd) / 10_000,
                yaw_u16: (s.next_u32() & 0xFFFF) as u16,
                pitch_u16: (s.next_u32() & 0xFFFF) as u16,
                spin: s.range_i32(-2_600, 2_600) as i16,
                scale_mm: if is_ember {
                    s.range_i32(75, 165) as i16
                } else {
                    s.range_i32(115, 290) as i16
                },
                age_ticks: 0,
                is_ember,
            };
        }
    }

    pub(super) fn step_debris(&mut self) {
        for d in &mut self.debris {
            if !d.active {
                continue;
            }
            d.age_ticks += 1;
            if (d.is_ember && d.age_ticks > 68) || d.age_ticks > 1_600 {
                d.active = false;
                continue;
            }
            let floor_mm = if d.y_mm < -5_000 {
                TOMB_FLOOR_Y_MM
            } else if self.combat_physics_v2_enabled {
                support::height_mm(&self.scene, d.x_mm, d.z_mm, 80, 80, None)
            } else {
                0
            };
            if d.is_ember {
                d.vy_mm -= 95;
                d.vx_mm = (d.vx_mm * 96) / 100;
                d.vz_mm = (d.vz_mm * 96) / 100;
                d.x_mm += (d.vx_mm * DT_60HZ_Q16) >> 16;
                d.y_mm = (d.y_mm + ((d.vy_mm * DT_60HZ_Q16) >> 16)).max(floor_mm + 60);
                d.z_mm += (d.vz_mm * DT_60HZ_Q16) >> 16;
                d.yaw_u16 = d.yaw_u16.wrapping_add(d.spin as u16);
                continue;
            }
            if d.y_mm > floor_mm + 85
                || d.vy_mm.abs() > 180
                || d.vx_mm.abs() > 140
                || d.vz_mm.abs() > 140
            {
                d.vy_mm -= 340;
                d.x_mm += (d.vx_mm * DT_60HZ_Q16) >> 16;
                d.y_mm += (d.vy_mm * DT_60HZ_Q16) >> 16;
                d.z_mm += (d.vz_mm * DT_60HZ_Q16) >> 16;
                d.yaw_u16 = d.yaw_u16.wrapping_add(d.spin as u16);
                d.pitch_u16 = d.pitch_u16.wrapping_add((d.spin / 2) as u16);
                if d.y_mm <= floor_mm + 85 {
                    d.y_mm = floor_mm + 85;
                    d.vy_mm = if d.vy_mm < -900 {
                        -(d.vy_mm * 38) / 100
                    } else {
                        0
                    };
                    d.vx_mm = (d.vx_mm * 64) / 100;
                    d.vz_mm = (d.vz_mm * 64) / 100;
                    d.spin = ((i32::from(d.spin) * 60) / 100) as i16;
                }
            }
        }
    }

    pub(super) fn add_decal(
        &mut self,
        kind: DecalKind,
        x_mm: i32,
        z_mm: i32,
        radius_mm: i32,
        yaw_u16: u16,
    ) {
        if self.decals.len() >= MAX_DECALS {
            self.decals.pop_front();
        }
        let id = self.alloc_id();
        let y_mm = if self.active_tomb.active_inside {
            TOMB_FLOOR_Y_MM + 42
        } else if self.scene.building_containing(x_mm, z_mm).is_some() {
            68
        } else {
            34
        };
        self.decals.push_back(FloorDecal {
            id,
            kind,
            x_mm,
            z_mm,
            y_mm,
            radius_mm,
            yaw_u16,
        });
    }

    /// Wave `U2`: seed or re-center the lazy 192-body AVBD destructible bubble around the player.
    pub(super) fn sync_destructibles_v2_from_scene(&mut self) {
        self.destructibles_v2.seed_from_scene(
            &self.scene,
            self.player.x_mm,
            self.player.z_mm,
            transfer::RADIUS_MM,
        );
        self.destructibles_v2
            .write_snapshot(self.tick, 0, &mut self.destructibles_v2_snap);
    }

    /// Wave `U2`: step the lazy wake-on-contact 192-body AVBD destructible bubble against live scene
    /// ground/stairs/walls and update the one-way read-only `SimDestructibleSnapshot`.
    pub(super) fn step_destructibles_v2_tick(&mut self) {
        let t0 = Instant::now();
        self.destructibles_v2
            .step_in_scene(&self.scene, &self.aegis_wall_boxes, true);
        let elapsed_us = t0.elapsed().as_micros() as u32;
        self.destructibles_v2.write_snapshot(
            self.tick,
            elapsed_us,
            &mut self.destructibles_v2_snap,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shards_follow_the_body_base_even_after_vertical_motion() {
        let mut bodies = build_192_audit_bubble(0x507A_D192);
        for slot in 0..bodies.count {
            let y = 930 + slot as i32 * 7;
            bodies.pos_y[slot] = y;
            let event = bodies
                .strike_slot(7, slot, [0, 0, Q16_ONE], 6500, 10_000, false)
                .unwrap();
            assert_eq!(event.base_y_mm, y - bodies.hy[slot]);
            assert_eq!(event.pos_mm[1], y);
            assert!(
                bodies
                    .strike_slot(8, slot, [0, 0, Q16_ONE], 6500, 10_000, false)
                    .is_none()
            );
        }
    }

    #[test]
    fn an_unloaded_prop_keeps_its_support_and_the_original_hit_point() {
        let mut world = SimWorld::new(505, 128, 32, &ContentRegistry::default());
        world.set_combat_physics_v2_enabled(true);
        world.destructibles_v2 = DestructibleBubble192::empty();
        for (index, lift) in [760, -250].into_iter().enumerate() {
            let p = &world.scene.props[index];
            let ground = world.scene.ground_height_mm(p.x_mm, p.z_mm);
            let p = &mut world.scene.props[index];
            p.kind = PropKind::WineJar;
            p.y_mm = ground + lift;
            p.is_destroyed = false;
            assert!(world.damage_prop(index, 999, 0, false));
            let event = world.destructible_break_events().last().unwrap();
            assert_eq!(event.scene_prop_idx, index as i32);
            assert_eq!(event.base_y_mm, ground + lift.max(0));
            assert_eq!(event.pos_mm[1], ground + lift + 480);
        }
    }

    #[test]
    fn a_prop_at_a_pillar_axis_gets_a_normal_even_when_stationary() {
        for [cx, cz, radius, top] in AUDIT_PILLARS_MM {
            let span = radius + 160;
            for (x_speed, z_speed, exit_x, exit_z) in [
                (0, 0, span, 0),
                (800, 0, -span, 0),
                (-800, 0, span, 0),
                (0, 800, 0, -span),
                (0, -800, 0, span),
                (800, -800, -span, 0),
                (700, -800, 0, span),
            ] {
                let (mut x, mut y, mut z) = (cx, top, cz);
                let (mut vx, mut vy, mut vz) = (x_speed, 0, z_speed);
                clamp_audit_bounds_single(
                    &mut x, &mut y, &mut z, &mut vx, &mut vy, &mut vz, 160, 100, 120,
                );
                assert_eq!([x - cx, z - cz], [exit_x, exit_z]);
                assert_eq!(y, top);
                assert_eq!(vy, 0);
                assert_eq!(
                    vx,
                    if exit_x == 0 {
                        x_speed
                    } else {
                        -x_speed * 35 / 100
                    }
                );
                assert_eq!(
                    vz,
                    if exit_z == 0 {
                        z_speed
                    } else {
                        -z_speed * 35 / 100
                    }
                );
            }
            let (mut x, mut y, mut z) = (cx, top + 101, cz);
            let (mut vx, mut vy, mut vz) = (800, 0, -600);
            clamp_audit_bounds_single(
                &mut x, &mut y, &mut z, &mut vx, &mut vy, &mut vz, 160, 100, 120,
            );
            assert_eq!([x, y, z, vx, vy, vz], [cx, top + 101, cz, 800, 0, -600]);
        }
    }

    #[test]
    fn a_lateral_hit_wakes_the_lower_slot_on_either_side_of_a_cell_edge() {
        for (x_offset, z_offset) in [(0, 0), (2048, 300), (740, -2048), (740, 540)] {
            let mut b = DestructibleBubble192::empty();
            b.count = 2;
            b.center_x_mm = 8_890;
            b.center_z_mm = -5_038;
            for (i, side) in [-1, 1].into_iter().enumerate() {
                b.pos_x[i] = b.center_x_mm + x_offset + side * 200;
                b.pos_y[i] = 900;
                b.pos_z[i] = b.center_z_mm + z_offset + side * 120;
                b.hx[i] = 220;
                b.hy[i] = 290;
                b.hz[i] = 220;
            }
            b.quiet_ticks[0] = 20;
            b.active_mask[1] = 1;
            b.vel_x[1] = -1_000;
            let mut shattered = b.clone();
            shattered.shattered[0] = true;
            shattered.resolve_prop_vs_prop_grid_primal(false);
            assert_eq!(shattered.active_mask[0], 0);
            assert_eq!(shattered.vel_x[1], -1_000);

            b.resolve_prop_vs_prop_grid_primal(false);
            assert_eq!(b.active_mask[0], 1);
            assert_eq!(b.quiet_ticks[0], 0);
            assert_eq!(b.pos_x[1] - b.pos_x[0], 440);
            assert!(b.vel_x[0] < 0);
            assert_eq!(b.vel_x[0] + b.vel_x[1], -1_000);
        }
    }

    #[test]
    fn avbd_symmetric_fwd_bwd_sweep_prevents_100to1_trampolining() {
        let (stable, max_rebound_vy) = verify_100to1_stack_no_trampoline();
        assert!(
            stable,
            "100:1 heavy-on-light stack trampolined or drifted! max_rebound_vy={max_rebound_vy} mm/s"
        );
    }

    #[test]
    fn u2_destructibles_192_audit_meets_60us_zero_tunnels_and_simd_mt_parity() {
        let rep = run_destructibles_192_audit(0x507A_D192_0002);
        assert!(rep.lazy_sleep_zero_drift);
        assert!(rep.simd_scalar_hash_match, "AVX2 != scalar parity failed");
        assert!(rep.mt_1t_hash_match, "1T != MT parity failed");
        assert!(rep.heavy_on_light_100to1_stable);
        assert_eq!(rep.destructible_wall_floor_tunnels, 0);
        let budget_us = if cfg!(debug_assertions) { 180.0 } else { 60.0 };
        assert!(
            rep.destructible_192_us <= budget_us,
            "192-body AVBD exceeded {budget_us:.0} us budget: {:.2} us",
            rep.destructible_192_us
        );
    }

    #[test]
    fn u5_xar_zero_realloc_slab_preserves_addresses_across_10k_pushes() {
        let mut arena: Xar<u64> = Xar::new();
        let probe_indices = [0usize, 1, 63, 64, 191, 192, 511, 2_048, 4_096, 9_999];
        let mut recorded_addrs = Vec::new();
        for i in 0..10_000u64 {
            let idx = arena.push(i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            assert_eq!(idx, i as usize);
            if probe_indices.contains(&idx) {
                let ptr = arena.get(idx).expect("pushed slot must exist") as *const u64 as usize;
                recorded_addrs.push((idx, ptr));
            }
        }
        assert_eq!(arena.len(), 10_000);
        assert!(arena.bucket_count() >= 7);
        for (idx, expected_addr) in recorded_addrs {
            let actual_ref = arena.get(idx).expect("slot must remain valid");
            let actual_addr = actual_ref as *const u64 as usize;
            assert_eq!(
                actual_addr, expected_addr,
                "Xar moved element at index {idx} — zero-realloc invariant violated!"
            );
            assert_eq!(
                *actual_ref,
                (idx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            );
        }
    }
}
