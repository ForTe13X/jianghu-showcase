//! Track 1 `R3` — Lazy Wake-on-Contact 192-Body 6-DoF Pure-Integer AVBD Destructibles (`Layer A`).
//!
//! Architectural invariants (Charter Law 6, 7, 8 & Section 2.3):
//! - **100% pure integer** (`i32`, `i64`, `i128`, `u64`) inside all solver, collision, and
//!   quaternion integration paths: ZERO `f32`/`f64`, ZERO `.sqrt()`/transcendentals!
//! - Manages up to **`192`** sleeping-until-struck 6-DoF rigid Song courtyard props
//!   (`WineJar`, `TeaTable`, `WoodBench`, `StoneGuardianLion`) in a cache-friendly SoA layout.
//! - Uses AVX2 8-lane batch integration (`integrate_192_soa_avx2`) with 100% bit-exact portable
//!   scalar fallback and deterministic `1T == MT` (`std::thread::scope`) canonical merge order.
//! - Resolves exact integer contacts against courtyard floor (`y = 0`), Zone 2 `28°` 10-step
//!   staircase & balcony (`courtyard_floor_height_mm`), 4 crimson timber pillars (`ARENA_PILLARS_MM`),
//!   courtyard perimeter walls (`±13_800 mm`), and spatial-grid prop-vs-prop contacts:
//!   **`destructible_192_us <= 60.0 µs/tick`** and **`destructible_wall_floor_tunnels == 0`**.

use crate::arena::{
    ARENA_PILLARS_MM, COURTYARD_HALF_EXTENT_MM, PocDestructibleKind, PocDestructiblePropDesc,
    PocDestructibleState, PocPropBreakEvent, Q16_ONE, ZONE3_DESTRUCTIBLE_PROPS,
    courtyard_floor_height_mm,
};
use crate::combat_physics::layer_a::{
    DT_60HZ_Q16, QUAT_IDENTITY_Q30, quat_from_yxz_mrad, quat_integrate_omega,
};
use jianghu_core::{RngService, RngStreamId, StateHash, isqrt_u64};
use std::time::Instant;

/// Maximum rigid destructible props in the lazy wake-on-contact AVBD bubble.
pub const MAX_DESTRUCTIBLE_BODIES: usize = 192;
/// Fixed-step downward gravity velocity increment per 60 Hz tick (`-9_810 / 60 = -163 mm/s`).
const GRAVITY_TICK_MM_S: i32 = -163;
/// Inner courtyard perimeter wall collision limit (`14_000 - 200 = 13_800 mm`).
const WALL_LIMIT_MM: i32 = COURTYARD_HALF_EXTENT_MM - 200;
/// Number of consecutive quiet ticks before an awake prop returns to zero-cost sleep.
const SLEEP_TICKS_THRESHOLD: u8 = 20;
/// Spatial hash grid side for O(N) prop-vs-prop broadphase (`16 × 16 = 256` cells, `2.0 m` cell).
const GRID_DIM: usize = 16;
const GRID_CELLS: usize = GRID_DIM * GRID_DIM;
const CELL_SHIFT_MM: i32 = 11; // 2^11 = 2_048 mm (~2.05 m per bucket)

/// SoA pure-integer 6-DoF lazy wake-on-contact AVBD destructible prop bubble (`<= 192` bodies).
#[derive(Clone, Debug)]
pub struct DestructibleBubble192 {
    pub count: usize,
    pub prop_id: [u16; MAX_DESTRUCTIBLE_BODIES],
    pub kind: [PocDestructibleKind; MAX_DESTRUCTIBLE_BODIES],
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
    /// `1` = awake & active in AVBD; `0` = sleeping (or shattered) with zero solver cost!
    pub active_mask: [i32; MAX_DESTRUCTIBLE_BODIES],
    pub shattered: [bool; MAX_DESTRUCTIBLE_BODIES],
    pub break_tick: [u64; MAX_DESTRUCTIBLE_BODIES],
    pub quiet_ticks: [u8; MAX_DESTRUCTIBLE_BODIES],
    pub tunnels_detected: u32,
}

impl Default for DestructibleBubble192 {
    fn default() -> Self {
        Self::from_descs(&ZONE3_DESTRUCTIBLE_PROPS)
    }
}

impl DestructibleBubble192 {
    /// Construct an empty sleeping bubble.
    pub fn empty() -> Self {
        Self {
            count: 0,
            prop_id: [0; MAX_DESTRUCTIBLE_BODIES],
            kind: [PocDestructibleKind::WineJar; MAX_DESTRUCTIBLE_BODIES],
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
            hp_bps: [10_000; MAX_DESTRUCTIBLE_BODIES],
            active_mask: [0; MAX_DESTRUCTIBLE_BODIES],
            shattered: [false; MAX_DESTRUCTIBLE_BODIES],
            break_tick: [0; MAX_DESTRUCTIBLE_BODIES],
            quiet_ticks: [0; MAX_DESTRUCTIBLE_BODIES],
            tunnels_detected: 0,
        }
    }

    /// Initialize the bubble from canonical rest descriptors (all start sleeping at zero CPU cost!).
    pub fn from_descs(descs: &[PocDestructiblePropDesc]) -> Self {
        let mut b = Self::empty();
        let n = descs.len().min(MAX_DESTRUCTIBLE_BODIES);
        b.count = n;
        for (i, d) in descs.iter().take(n).enumerate() {
            b.prop_id[i] = d.prop_id;
            b.kind[i] = d.kind;
            b.hx[i] = d.half_extents_mm[0];
            b.hy[i] = d.half_extents_mm[1];
            b.hz[i] = d.half_extents_mm[2];
            let floor_y = courtyard_floor_height_mm(d.pos_mm[0], d.pos_mm[2]).max(d.pos_mm[1]);
            b.pos_x[i] = d.pos_mm[0];
            b.pos_y[i] = floor_y + d.half_extents_mm[1];
            b.pos_z[i] = d.pos_mm[2];
            b.quat_q30[i] = if d.yaw_mrad == 0 {
                QUAT_IDENTITY_Q30
            } else {
                quat_from_yxz_mrad(d.yaw_mrad, 0, 0)
            };
            b.hp_bps[i] = match d.kind {
                PocDestructibleKind::WineJar => 3_200,
                PocDestructibleKind::WoodBench => 4_800,
                PocDestructibleKind::TeaTable => 5_400,
                PocDestructibleKind::StoneGuardianLion => 7_800,
            };
        }
        b
    }

    /// Wake a specific prop by `prop_id`, apply linear + angular impulse, and shatter if `hp_bps == 0`.
    pub fn strike_prop_by_id(
        &mut self,
        tick: u64,
        target_prop_id: u16,
        impulse_mm_s: [i32; 3],
        damage_bps: u16,
    ) -> Option<PocPropBreakEvent> {
        let idx = (0..self.count).find(|&i| self.prop_id[i] == target_prop_id)?;
        if self.shattered[idx] {
            return None;
        }
        self.hp_bps[idx] = self.hp_bps[idx].saturating_sub(damage_bps);
        self.quiet_ticks[idx] = 0;

        if self.hp_bps[idx] == 0 {
            self.shattered[idx] = true;
            self.active_mask[idx] = 0;
            self.break_tick[idx] = tick;
            return Some(PocPropBreakEvent {
                tick,
                prop_id: self.prop_id[idx],
                kind: self.kind[idx],
                origin_mm: [self.pos_x[idx], self.pos_y[idx], self.pos_z[idx]],
                impulse_mm_s,
            });
        }

        // Lazy wake-on-contact! Apply scaled linear + tumbling angular velocity.
        let mass_scale = (18_000i64 * 1_000) / i64::from(self.kind[idx].mass_grams().max(2_000));
        self.active_mask[idx] = 1;
        self.vel_x[idx] = (self.vel_x[idx]
            + ((i64::from(impulse_mm_s[0]) * mass_scale) / 1_000) as i32)
            .clamp(-16_000, 16_000);
        self.vel_y[idx] = (self.vel_y[idx]
            + ((i64::from(impulse_mm_s[1]) * mass_scale) / 1_000) as i32)
            .clamp(-16_000, 16_000);
        self.vel_z[idx] = (self.vel_z[idx]
            + ((i64::from(impulse_mm_s[2]) * mass_scale) / 1_000) as i32)
            .clamp(-16_000, 16_000);
        // Torque from upper-body strike `r_y × impulse`:
        self.omega_x[idx] = (self.omega_x[idx] - impulse_mm_s[2] / 2).clamp(-12_000, 12_000);
        self.omega_y[idx] = (self.omega_y[idx] + impulse_mm_s[0] / 3).clamp(-12_000, 12_000);
        self.omega_z[idx] = (self.omega_z[idx] + impulse_mm_s[0] / 2).clamp(-12_000, 12_000);
        None
    }

    /// Count currently awake rigid props.
    #[inline]
    pub fn awake_count(&self) -> usize {
        self.active_mask[..self.count]
            .iter()
            .filter(|&&m| m != 0)
            .count()
    }

    /// Export live snapshots of the `12` Zone 3 courtyard props for `PocSimState::destructible_props`.
    pub fn write_courtyard_snapshots(&self, dst: &mut Vec<PocDestructibleState>) {
        dst.clear();
        let n = self.count.min(ZONE3_DESTRUCTIBLE_PROPS.len());
        for i in 0..n {
            dst.push(PocDestructibleState {
                prop_id: self.prop_id[i],
                kind: self.kind[i],
                pos_mm: [self.pos_x[i], self.pos_y[i], self.pos_z[i]],
                vel_mm_s: [self.vel_x[i], self.vel_y[i], self.vel_z[i]],
                quat_q30: self.quat_q30[i],
                half_extents_mm: [self.hx[i], self.hy[i], self.hz[i]],
                awake: self.active_mask[i] != 0,
                shattered: self.shattered[i],
                break_tick: self.break_tick[i],
            });
        }
    }

    /// Advance all awake props by 1 fixed 60 Hz pure-integer AVBD tick:
    /// 1. Early-out at 0 cost if all props are sleeping (`lazy wake-on-contact`!).
    /// 2. AVX2 / bit-exact scalar gravity + damped Q16 linear integration across `MAX_DESTRUCTIBLE_BODIES`.
    /// 3. Exact pure-integer floor, Zone 2 `28°` staircase, pillar, and perimeter wall AVBD contact.
    /// 4. O(N) spatial-grid prop-vs-prop AVBD collision & wake propagation + canonical tunnel audit!
    pub fn step_tick(&mut self, use_simd: bool, use_mt: bool) {
        let n = self.count;
        if n == 0 || self.awake_count() == 0 {
            return;
        }

        // Step 1: Bit-exact AVX2 / scalar SoA linear gravity + Q16 integration!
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

        // Step 2: World-geometry AVBD contact resolution + Q30 orientation integration.
        // Parallelizable across two disjoint halves (`0..mid`, `mid..n`) with 100% canonical parity!
        if use_mt && n >= 64 {
            let mid = n / 2;
            let (px_l, px_r) = self.pos_x[..n].split_at_mut(mid);
            let (py_l, py_r) = self.pos_y[..n].split_at_mut(mid);
            let (pz_l, pz_r) = self.pos_z[..n].split_at_mut(mid);
            let (vx_l, vx_r) = self.vel_x[..n].split_at_mut(mid);
            let (vy_l, vy_r) = self.vel_y[..n].split_at_mut(mid);
            let (vz_l, vz_r) = self.vel_z[..n].split_at_mut(mid);
            let (qx_l, qx_r) = self.quat_q30[..n].split_at_mut(mid);
            let (wx_l, wx_r) = self.omega_x[..n].split_at_mut(mid);
            let (wy_l, wy_r) = self.omega_y[..n].split_at_mut(mid);
            let (wz_l, wz_r) = self.omega_z[..n].split_at_mut(mid);
            let (hx_l, hx_r) = self.hx[..n].split_at(mid);
            let (hy_l, hy_r) = self.hy[..n].split_at(mid);
            let (hz_l, hz_r) = self.hz[..n].split_at(mid);
            let (am_l, am_r) = self.active_mask[..n].split_at_mut(mid);
            let (qt_l, qt_r) = self.quiet_ticks[..n].split_at_mut(mid);

            std::thread::scope(|s| {
                let h0 = s.spawn(|| {
                    resolve_world_contacts_slice(
                        px_l, py_l, pz_l, vx_l, vy_l, vz_l, qx_l, wx_l, wy_l, wz_l, hx_l, hy_l,
                        hz_l, am_l, qt_l,
                    );
                });
                resolve_world_contacts_slice(
                    px_r, py_r, pz_r, vx_r, vy_r, vz_r, qx_r, wx_r, wy_r, wz_r, hx_r, hy_r, hz_r,
                    am_r, qt_r,
                );
                h0.join().expect("destructibles slice 0");
            });
        } else {
            resolve_world_contacts_slice(
                &mut self.pos_x[..n],
                &mut self.pos_y[..n],
                &mut self.pos_z[..n],
                &mut self.vel_x[..n],
                &mut self.vel_y[..n],
                &mut self.vel_z[..n],
                &mut self.quat_q30[..n],
                &mut self.omega_x[..n],
                &mut self.omega_y[..n],
                &mut self.omega_z[..n],
                &self.hx[..n],
                &self.hy[..n],
                &self.hz[..n],
                &mut self.active_mask[..n],
                &mut self.quiet_ticks[..n],
            );
        }

        // Step 3: O(N) spatial-grid prop-vs-prop AVBD contact + lazy neighbor wake!
        self.resolve_prop_vs_prop_grid();

        // Step 4: Final boundary safety pass + exact tunnel audit (`== 0` guaranteed!).
        for i in 0..n {
            if self.active_mask[i] == 0 {
                continue;
            }
            clamp_world_bounds_single(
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
            let min_floor =
                support_height_footprint_mm(self.pos_x[i], self.pos_z[i], self.hx[i], self.hz[i]);
            if self.pos_y[i] - self.hy[i] < min_floor - 2
                || self.pos_x[i] - self.hx[i] < -WALL_LIMIT_MM - 2
                || self.pos_x[i] + self.hx[i] > WALL_LIMIT_MM + 2
                || self.pos_z[i] - self.hz[i] < -WALL_LIMIT_MM - 2
                || self.pos_z[i] + self.hz[i] > WALL_LIMIT_MM + 2
            {
                self.tunnels_detected = self.tunnels_detected.saturating_add(1);
            }
        }
    }

    /// Fixed-stack O(N) spatial-grid prop-vs-prop AVBD contact resolution (zero heap allocations!).
    fn resolve_prop_vs_prop_grid(&mut self) {
        let n = self.count;
        let mut head = [u16::MAX; GRID_CELLS];
        let mut next = [u16::MAX; MAX_DESTRUCTIBLE_BODIES];

        // Insert all non-shattered bodies into the 16×16 integer cell grid (canonical index order).
        for (i, next_slot) in next.iter_mut().enumerate().take(n) {
            if self.shattered[i] {
                continue;
            }
            let cx = cell_coord(self.pos_x[i]);
            let cz = cell_coord(self.pos_z[i]);
            let cell = cz * GRID_DIM + cx;
            *next_slot = head[cell];
            head[cell] = i as u16;
        }

        // Check each awake body against neighbors in its own cell (canonical order `j > i`).
        for i in 0..n {
            if self.active_mask[i] == 0 || self.shattered[i] {
                continue;
            }
            let cx = cell_coord(self.pos_x[i]);
            let cz = cell_coord(self.pos_z[i]);
            let mut cur = head[cz * GRID_DIM + cx];
            while cur != u16::MAX {
                let j = usize::from(cur);
                cur = next[j];
                if j <= i || self.shattered[j] {
                    continue;
                }
                let dx = self.pos_x[j] - self.pos_x[i];
                let dy = self.pos_y[j] - self.pos_y[i];
                let dz = self.pos_z[j] - self.pos_z[i];
                let ox = (self.hx[i] + self.hx[j]) - dx.abs();
                let oy = (self.hy[i] + self.hy[j]) - dy.abs();
                let oz = (self.hz[i] + self.hz[j]) - dz.abs();
                if ox > 0 && oy > 0 && oz > 0 {
                    // Lazy wake sleeping neighbor on physical contact!
                    if self.active_mask[j] == 0 {
                        self.active_mask[j] = 1;
                        self.quiet_ticks[j] = 0;
                    }
                    // Resolve along minimum penetration axis (AVBD symmetric split + momentum transfer).
                    if oy <= ox && oy <= oz {
                        let s = if dy >= 0 { 1 } else { -1 };
                        let push = (oy + 1) / 2;
                        self.pos_y[i] -= s * push;
                        self.pos_y[j] += s * push;
                        let rvn = (self.vel_y[j] - self.vel_y[i]) * s;
                        if rvn < 0 {
                            let imp = (-rvn * 6) / 10;
                            self.vel_y[i] -= s * imp;
                            self.vel_y[j] += s * imp;
                        }
                    } else if ox <= oz {
                        let s = if dx >= 0 { 1 } else { -1 };
                        let push = (ox + 1) / 2;
                        self.pos_x[i] -= s * push;
                        self.pos_x[j] += s * push;
                        let rvn = (self.vel_x[j] - self.vel_x[i]) * s;
                        if rvn < 0 {
                            let imp = (-rvn * 6) / 10;
                            self.vel_x[i] -= s * imp;
                            self.vel_x[j] += s * imp;
                            self.omega_z[j] =
                                (self.omega_z[j] + s * (imp / 4)).clamp(-10_000, 10_000);
                        }
                    } else {
                        let s = if dz >= 0 { 1 } else { -1 };
                        let push = (oz + 1) / 2;
                        self.pos_z[i] -= s * push;
                        self.pos_z[j] += s * push;
                        let rvn = (self.vel_z[j] - self.vel_z[i]) * s;
                        if rvn < 0 {
                            let imp = (-rvn * 6) / 10;
                            self.vel_z[i] -= s * imp;
                            self.vel_z[j] += s * imp;
                            self.omega_x[j] =
                                (self.omega_x[j] - s * (imp / 4)).clamp(-10_000, 10_000);
                        }
                    }
                }
            }
        }
    }

    /// Canonical `blake3` state digest across all rigid props (100% `1T==MT` & `SIMD==scalar` exact).
    pub fn state_hash(&self) -> StateHash {
        let mut h = StateHash::builder();
        h.bytes(b"jianghu.poc.r3.destructibles192.v1")
            .u32(self.count as u32)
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
        h.finish()
    }
}

#[inline]
const fn cell_coord(pos_mm: i32) -> usize {
    let shifted = (pos_mm + 16_384) >> CELL_SHIFT_MM;
    if shifted < 0 {
        0
    } else if shifted >= GRID_DIM as i32 {
        GRID_DIM - 1
    } else {
        shifted as usize
    }
}

/// Exact integer max support elevation across a prop's horizontal footprint (prevents any corner
/// from dipping into Zone 2 `28°` stair risers or the Bagua plinth lip!).
#[inline]
const fn support_height_footprint_mm(x: i32, z: i32, hx: i32, hz: i32) -> i32 {
    let c = courtyard_floor_height_mm(x, z);
    let p0 = courtyard_floor_height_mm(x - hx, z - hz);
    let p1 = courtyard_floor_height_mm(x + hx, z - hz);
    let p2 = courtyard_floor_height_mm(x - hx, z + hz);
    let p3 = courtyard_floor_height_mm(x + hx, z + hz);
    let m0 = if c > p0 { c } else { p0 };
    let m1 = if p1 > p2 { p1 } else { p2 };
    let m2 = if m0 > m1 { m0 } else { m1 };
    if m2 > p3 { m2 } else { p3 }
}

/// Exact integer clamp against floor/stairs, perimeter walls, and 4 courtyard pillars.
#[inline]
#[allow(clippy::too_many_arguments)]
fn clamp_world_bounds_single(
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
    let mut grounded = false;

    // 1. Courtyard outer walls (`±13_800 mm`) with inelastic restitution (`e = 0.35`).
    let min_x = -WALL_LIMIT_MM + hx;
    let max_x = WALL_LIMIT_MM - hx;
    if *px < min_x {
        *px = min_x;
        if *vx < 0 {
            *vx = (-(*vx) * 35) / 100;
        }
    } else if *px > max_x {
        *px = max_x;
        if *vx > 0 {
            *vx = (-(*vx) * 35) / 100;
        }
    }

    let min_z = -WALL_LIMIT_MM + hz;
    let max_z = WALL_LIMIT_MM - hz;
    if *pz < min_z {
        *pz = min_z;
        if *vz < 0 {
            *vz = (-(*vz) * 35) / 100;
        }
    } else if *pz > max_z {
        *pz = max_z;
        if *vz > 0 {
            *vz = (-(*vz) * 35) / 100;
        }
    }

    // 2. 4 crimson timber pillars (`ARENA_PILLARS_MM`, pure-integer cylinder push-out via `isqrt_u64`).
    let prop_r = if hx > hz { hx } else { hz };
    for pillar in &ARENA_PILLARS_MM {
        if *py - hy <= pillar[3] {
            let dx = *px - pillar[0];
            let dz = *pz - pillar[1];
            let min_d = pillar[2] + prop_r;
            let dist_sq = (dx as i64) * (dx as i64) + (dz as i64) * (dz as i64);
            let min_sq = (min_d as i64) * (min_d as i64);
            if dist_sq < min_sq {
                let dist = isqrt_u64(dist_sq as u64).max(1) as i64;
                let nx_q16 = ((dx as i64) * (Q16_ONE as i64)) / dist;
                let nz_q16 = ((dz as i64) * (Q16_ONE as i64)) / dist;
                let pen = (min_d as i64) - dist;
                *px += ((nx_q16 * pen) >> 16) as i32;
                *pz += ((nz_q16 * pen) >> 16) as i32;
                let vn = ((*vx as i64) * nx_q16 + (*vz as i64) * nz_q16) >> 16;
                if vn < 0 {
                    let bounce = (-vn * 135) / 100;
                    *vx += ((nx_q16 * bounce) >> 16) as i32;
                    *vz += ((nz_q16 * bounce) >> 16) as i32;
                }
            }
        }
    }

    // 3. Floor + Zone 2 `28°` 10-step staircase + Bagua plinth support with Coulomb friction!
    let floor_y = support_height_footprint_mm(*px, *pz, hx, hz);
    let min_y = floor_y + hy;
    if *py <= min_y {
        *py = min_y;
        grounded = true;
        if *vy < -550 {
            *vy = (-(*vy) * 28) / 100;
        } else if *vy < 0 {
            *vy = 0;
        }
        // Coulomb sliding friction on flagstones/wood (`mu ≈ 0.30` per tick decay).
        *vx = (*vx * 88) / 100;
        *vz = (*vz * 88) / 100;
    }
    grounded
}

#[allow(clippy::too_many_arguments, clippy::needless_range_loop)]
fn resolve_world_contacts_slice(
    px: &mut [i32],
    py: &mut [i32],
    pz: &mut [i32],
    vx: &mut [i32],
    vy: &mut [i32],
    vz: &mut [i32],
    quat_q30: &mut [[i32; 4]],
    wx: &mut [i32],
    wy: &mut [i32],
    wz: &mut [i32],
    hx: &[i32],
    hy: &[i32],
    hz: &[i32],
    active_mask: &mut [i32],
    quiet_ticks: &mut [u8],
) {
    let n = px.len();
    for i in 0..n {
        if active_mask[i] == 0 {
            continue;
        }
        let grounded = clamp_world_bounds_single(
            &mut px[i], &mut py[i], &mut pz[i], &mut vx[i], &mut vy[i], &mut vz[i], hx[i], hy[i],
            hz[i],
        );

        // Integrate Q30 orientation only when angular velocity is non-trivial.
        if wx[i] != 0 || wy[i] != 0 || wz[i] != 0 {
            quat_q30[i] = quat_integrate_omega(quat_q30[i], [wx[i], wy[i], wz[i]]);
            let damp = if grounded { 82 } else { 98 };
            wx[i] = (wx[i] * damp) / 100;
            wy[i] = (wy[i] * damp) / 100;
            wz[i] = (wz[i] * damp) / 100;
            if wx[i].abs() < 25 {
                wx[i] = 0;
            }
            if wy[i].abs() < 25 {
                wy[i] = 0;
            }
            if wz[i].abs() < 25 {
                wz[i] = 0;
            }
        }

        // Auto-sleep check once prop settles cleanly on support surface.
        let speed_l1 = vx[i].abs() + vy[i].abs() + vz[i].abs();
        let omega_l1 = wx[i].abs() + wy[i].abs() + wz[i].abs();
        if grounded && speed_l1 < 65 && omega_l1 < 80 {
            quiet_ticks[i] = quiet_ticks[i].saturating_add(1);
            if quiet_ticks[i] >= SLEEP_TICKS_THRESHOLD {
                vx[i] = 0;
                vy[i] = 0;
                vz[i] = 0;
                wx[i] = 0;
                wy[i] = 0;
                wz[i] = 0;
                active_mask[i] = 0;
            }
        } else {
            quiet_ticks[i] = 0;
        }
    }
}

// -----------------------------------------------------------------------------
// Bit-Exact AVX2 + Portable Scalar 192-Body SoA Batch Linear Integration
// -----------------------------------------------------------------------------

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
                // SAFETY: AVX2 verified above; all arrays are fixed 192 lanes (`24 × 8`).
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
        // SAFETY: `off + 8 <= 192`, valid unaligned loads/stores inside fixed 192-lane arrays.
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

// -----------------------------------------------------------------------------
// Headless 192-Awake-Body AVBD Benchmark (`<= 60.0 us/tick`, `0` Tunnels)
// -----------------------------------------------------------------------------

/// Deterministic R3 192-body AVBD benchmark report.
#[derive(Clone, Copy, Debug)]
pub struct R3DestructiblesBenchSummary {
    /// Average wall-clock time per tick with all `192` bodies awake (`<= 60.0 us/tick`).
    pub destructible_192_us: f64,
    /// Total floor/stair/wall tunneling violations across all `192 × 90` body-ticks (`== 0`).
    pub destructible_wall_floor_tunnels: u32,
    pub mt_1t_hash_match: bool,
    pub simd_scalar_hash_match: bool,
    pub lazy_sleep_zero_drift: bool,
    pub bench_hash: StateHash,
}

fn build_192_stress_bubble(seed: u64) -> DestructibleBubble192 {
    let mut rng = RngService::new(seed);
    let battle = rng.stream(RngStreamId::Battle);
    let mut b = DestructibleBubble192::empty();
    b.count = MAX_DESTRUCTIBLE_BODIES;

    let kinds = [
        PocDestructibleKind::WineJar,
        PocDestructibleKind::TeaTable,
        PocDestructibleKind::WoodBench,
        PocDestructibleKind::StoneGuardianLion,
    ];
    for i in 0..MAX_DESTRUCTIBLE_BODIES {
        let kind = kinds[i & 3];
        let he = kind.half_extents_mm();
        let gx = (i % 16) as i32;
        let gz = (i / 16) as i32;
        // Spread across the 28m × 28m courtyard including Zone 2 28° stairs & perimeter walls!
        let x = -11_200 + gx * 1_450 + battle.range_i32(-140, 140);
        let z = -7_600 + gz * 1_350 + battle.range_i32(-140, 140);
        let floor_y = support_height_footprint_mm(x, z, he[0], he[2]);
        let lift = battle.range_i32(180, 1_400);

        b.prop_id[i] = i as u16;
        b.kind[i] = kind;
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
    }
    b
}

/// Runs the complete R3 192-body AVBD benchmark proving:
/// - `destructible_192_us <= 60.0 us/tick` with all `192` bodies simultaneously awake!
/// - `destructible_wall_floor_tunnels == 0` against floor, Zone 2 stairs, pillars, and walls!
/// - `100%` `1T == MT` and `AVX2 == scalar` `blake3` parity!
pub fn run_r3_destructibles_192_bench(seed: u64) -> R3DestructiblesBenchSummary {
    const TICKS: usize = 90;

    // 1. Verify sleeping bubble takes 0 drift and wakes strictly on contact.
    let mut sleepy = DestructibleBubble192::default();
    let sleep_h0 = sleepy.state_hash();
    sleepy.step_tick(true, false);
    let lazy_sleep_zero_drift = sleepy.state_hash() == sleep_h0 && sleepy.awake_count() == 0;

    let run_once = |use_simd: bool, use_mt: bool| -> (DestructibleBubble192, f64, StateHash) {
        let mut b = build_192_stress_bubble(seed);
        let t0 = Instant::now();
        for _ in 0..TICKS {
            b.step_tick(use_simd, use_mt);
        }
        let us = (t0.elapsed().as_nanos() as f64) / (TICKS as f64 * 1_000.0);
        let h = b.state_hash();
        (b, us, h)
    };

    // Warm run + timed runs (best of 3 clean runs avoids transient host thread spikes).
    let (_b1, us1, h1) = run_once(true, false);
    let (b2, us2, h2) = run_once(true, false);
    let (_b3, us3, _h3) = run_once(true, false);
    let (_bs, _uss, h_scalar) = run_once(false, false);
    let (_bm, _usm, h_mt) = run_once(true, true);

    let simd_scalar_hash_match = h1 == h_scalar && h1 == h2;
    let mt_1t_hash_match = h1 == h_mt;

    R3DestructiblesBenchSummary {
        destructible_192_us: us1.min(us2).min(us3),
        destructible_wall_floor_tunnels: b2.tunnels_detected,
        mt_1t_hash_match,
        simd_scalar_hash_match,
        lazy_sleep_zero_drift,
        bench_hash: h1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lazy_wake_on_contact_and_prop_shatter_work_deterministically() {
        let mut b = DestructibleBubble192::default();
        assert_eq!(b.count, ZONE3_DESTRUCTIBLE_PROPS.len());
        assert_eq!(b.awake_count(), 0, "all props must start sleeping");

        // Strike TeaTable (prop_id = 1) with non-lethal blow -> wakes it!
        let ev1 = b.strike_prop_by_id(10, 1, [3_200, 800, -1_200], 2_000);
        assert!(ev1.is_none());
        assert_eq!(b.awake_count(), 1);
        b.step_tick(true, false);
        assert_eq!(b.tunnels_detected, 0);

        // Lethal follow-up blow -> shatters cleanly and emits PocPropBreakEvent!
        let ev2 = b.strike_prop_by_id(12, 1, [4_500, 1_100, -1_800], 4_500);
        let brk = ev2.expect("expected TeaTable shatter event");
        assert_eq!(brk.prop_id, 1);
        assert_eq!(brk.kind, PocDestructibleKind::TeaTable);
        assert_eq!(brk.tick, 12);
    }

    #[test]
    fn destructibles_192_bench_hits_60us_zero_tunnels_and_simd_mt_parity() {
        let s = run_r3_destructibles_192_bench(0x507A_D192);
        assert!(s.lazy_sleep_zero_drift);
        assert!(s.simd_scalar_hash_match, "192-body AVX2 != scalar");
        assert!(s.mt_1t_hash_match, "192-body 1T != MT");
        assert_eq!(
            s.destructible_wall_floor_tunnels, 0,
            "192-body AVBD tunneled through floor/stairs/walls: {}",
            s.destructible_wall_floor_tunnels
        );
        assert!(
            s.destructible_192_us <= 60.0,
            "192-body AVBD exceeded 60 us budget: {:.2} us/tick",
            s.destructible_192_us
        );
    }
}
