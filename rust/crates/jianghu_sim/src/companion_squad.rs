//! M89 — Expanded Wuxia Menpai & Companion Squad Co-op AI (`侠侣/门徒同行`).
//!
//! Pure integer / fixed-point deterministic companion squad simulation (zero floats, zero
//! transcendental math, zero SceneTree dependency):
//! - **3 Iconic Northern Song Companions (`COMPANION_COUNT = 3`)**:
//!   - `0`: **`林晚` (`LinWan` · 峨眉青霜剑)** — Left-rear agile swordswoman; signature co-op combo
//!     **`双剑合璧` (`TwinSwordHarmony`)** unleashes twin frost-jade sword-arcs + squad qi shield.
//!   - `1`: **`苏书生` (`SuShusheng` · 栖霞焦尾琴)** — Right-rear scholar-musician; signature co-op combo
//!     **`琴音破阵` (`GuqinSonicShatter`)** emits a 5-tone pentatonic shockwave stripping posture & restoring Qi.
//!   - `2`: **`展捕头` (`ZhanButou` · 开封六扇门铁锁)** — Vanguard imperial constable; signature co-op combo
//!     **`铁锁擒龙` (`IronChainDragonBind`)** snares enemies/bosses with heavy forged iron chains & breaks poise.
//! - **AEGIS 4-Pass Joint Active-Set CBF Crowd-Safe Pathing**: every companion's velocity passes
//!   through `AegisCrowdShield::project_safe_velocity` against solid building walls, the hero, and
//!   sibling companions so squad formation never clips walls or stacks onto one spot.
//! - **Cross-Region 21-Region Synchronization & Song Townsfolk Social Banter**: seamlessly anchors
//!   all recruited companions whenever the hero travels across all `21` Northern Song regions, and
//!   emits deterministic regional townsfolk greetings (`banter_count`).

use crate::aegis_crowd::{
    AegisCrowdMetrics, AegisCrowdShield, NeighborPedestrian, SolidBox2dMm, isqrt_u64,
};
use crate::life_sim::lake_walkers::Walkers;
use jianghu_core::{
    hash::StateHasher,
    rng::{RngService, RngStreamId},
};
use jianghu_world::{WorldRegionId, linan as lake};

// A bounded route in simulation coordinates. Only the leader's supported
// steps enter it. Followers cannot inherit an actor's open-water XZ merely
// because a boat moved more than the usual catch-up distance.
#[derive(Clone, Debug, Default)]
struct WalkingTrail {
    // Newest first. Samples are at least 22 cm apart.
    points: std::collections::VecDeque<(i32, i32)>,
}

fn distance(a: (i32, i32), b: (i32, i32)) -> i32 {
    (i64::from(a.0 - b.0).pow(2) + i64::from(a.1 - b.1).pow(2)).isqrt() as i32
}
impl WalkingTrail {
    fn observe(&mut self, leader: (i32, i32)) {
        if let Some(&last) = self.points.front() {
            let travel = distance(last, leader);
            if travel < 220 {
                return;
            }
            if travel > 8_000 {
                self.points.clear();
            }
        }
        if self.points.len() == 160 {
            self.points.pop_back();
        }
        self.points.push_front(leader);
    }
    fn follow(&self, leader: (i32, i32), p: (i32, i32), gap: i32) -> Option<(i32, i32)> {
        // Select a point behind the leader by arc length, then look forward
        // from the closest part of that route if the follower has fallen back.
        let mut prev = leader;
        let mut travelled = 0;
        let mut goal = None;
        let mut best = i32::MAX;
        for &point in &self.points {
            let step = distance(prev, point);
            if travelled + step >= gap {
                if goal.is_none() {
                    let remain = gap - travelled;
                    goal = Some((
                        prev.0 + (point.0 - prev.0) * remain / step,
                        prev.1 + (point.1 - prev.1) * remain / step,
                    ));
                }
                let d = distance(p, point);
                if d < best {
                    best = d;
                } else if best < 900 {
                    break;
                }
                if d < 1_250 {
                    break;
                }
                // A direct shortcut could cut the corner off a landing.
                if d == best {
                    goal = Some(prev);
                }
            }
            travelled += step;
            prev = point;
        }
        goal
    }
}

/// Accelerate with the last accepted step as the initial velocity.
/// Measure the turn in the plane, so diagonals have the same allowance.
/// Braking is quicker than the initial push. This only selects the
/// target of the independent ground, fixture and moving-body sweeps.
fn lake_stride(previous: (i32, i32), wanted: (i32, i32)) -> (i32, i32) {
    let (vx, vz) = previous;
    let (dx, dz) = (wanted.0 - vx, wanted.1 - vz);
    let delta = distance(wanted, previous);
    // mm/s per 1/60 s step. Allow a running turn to bleed speed
    // before committing to a new direction.
    let budget = if vx * dx + vz * dz < 0 { 300 } else { 180 };
    if delta <= budget {
        return wanted;
    }
    // mm/s is converted back to whole millimetres per tick. A
    // shallow diagonal against a rail must retain its tangent even
    // from rest, or the rejected normal leaves both components zero.
    let quantize = |prev: i32, aim: i32, step: i32| {
        if step.abs() < 60 && aim.abs() >= 60 && prev.signum() != -aim.signum() {
            60 * aim.signum()
        } else {
            step
        }
    };
    (
        quantize(vx, wanted.0, vx + dx * budget / delta),
        quantize(vz, wanted.1, vz + dz * budget / delta),
    )
}

/// Make room before a faster leader reaches a slower companion.
/// Prefer the current side when its shoulder has a free approach.
fn make_room(
    slot: usize,
    p: (i32, i32),
    leader: (i32, i32),
    velocity: (i32, i32),
    others: &[NeighborPedestrian],
) -> Option<(i32, i32)> {
    let (vx, vz) = (i64::from(velocity.0), i64::from(velocity.1));
    let speed = (vx * vx + vz * vz).isqrt();
    if speed < 480 {
        return None;
    }
    let (x, z) = (i64::from(p.0 - leader.0), i64::from(p.1 - leader.1));
    let ahead = (x * vx + z * vz) / speed;
    if !(-350..=(410 + speed * 2 / 5).min(3550)).contains(&ahead) {
        return None;
    }
    let side = (z * vx - x * vz) / speed;
    if side.abs() > 1050 {
        return None;
    }
    let sign = if side == 0 {
        if slot.is_multiple_of(2) { -1 } else { 1 }
    } else {
        side.signum()
    };
    let offset = |shift| {
        (
            p.0 - (vz * shift / speed) as i32,
            p.1 + (vx * shift / speed) as i32,
        )
    };
    let open = |delta| {
        let goal = offset(delta);
        lake::constrain_step(p, goal, lake::BODY) == goal
            && others.iter().all(|nb| {
                let q = (nb.x_mm, nb.z_mm);
                jianghu_world::people_clear(p, goal, q, q, lake::BODY * 2 + 12)
            })
    };
    let near = sign * (960 - side.abs()).max(0);
    // Prefer this shoulder, unless it would run the escort straight
    // into a resident, a sibling, a railing or a display. Decide while
    // there is room for a lateral step. Both options still need a sweep.
    let far = -sign * 960 - side;
    let shift = if ahead > i64::from(lake::BODY + 400 + 12) && !open(near) && open(far) {
        far
    } else {
        near
    };
    // Start braking before meeting the curb on the chosen side.
    // At five mm/tick of braking a step of n mm needs about n²/10
    // mm to stop. Still take the final millimetre when within reach.
    let step = (10 * shift.abs()).isqrt().min(70);
    Some(offset(shift.clamp(-step, step)))
}

/// Leave a gap to both the alignment step and the return route. Only a
/// companion obstructing a lane moves. The party waits on land thereafter.
fn clear_pier(slot: usize, p: (i32, i32), passenger: (i32, i32)) -> (i32, i32) {
    let (x, z) = p;
    let mid = lake::PIER_X;
    let nearest_z = z.clamp(lake::BERTH_Z, lake::RETURN_Z.max(passenger.1));
    let blocks_lane = !jianghu_world::people_clear(p, p, (mid, nearest_z), (mid, nearest_z), 820);
    let projection = (
        x.clamp(mid.min(passenger.0), mid.max(passenger.0)),
        passenger.1,
    );
    let blocks_alignment =
        passenger.0 != mid && !jianghu_world::people_clear(p, p, projection, projection, 820);
    if blocks_alignment && (x - mid) * (passenger.0 - mid) > 0 {
        let sign = if z < passenger.1 { -1 } else { 1 };
        return (x, z + sign * 48);
    }
    if !blocks_lane && !blocks_alignment {
        return p;
    }
    let side = match x.cmp(&mid) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Greater => 1,
        _ if passenger.0 > mid || passenger.0 == mid && slot.is_multiple_of(2) => -1,
        _ => 1,
    };
    (x + side * 48, z)
}

/// Pure-integer clearance probe along unit direction `(ux_bps, uz_bps)` for West Lake deadlock
/// escape (`0` floats, `0` `HashMap`), checking both walkable shore/causeway/bridge bounds and
/// exact `visitors.escort` body separation against the leader, siblings, and residents.
fn lake_escape_ray_clear(
    from: (i32, i32),
    ux_bps: i32,
    uz_bps: i32,
    dist_mm: i32,
    nbs: &[NeighborPedestrian],
) -> bool {
    let probe = (
        from.0 + ((i64::from(ux_bps) * i64::from(dist_mm)) / 10_000) as i32,
        from.1 + ((i64::from(uz_bps) * i64::from(dist_mm)) / 10_000) as i32,
    );
    if lake::constrain_step(from, probe, lake::BODY) != probe {
        return false;
    }
    nbs.iter().enumerate().all(|(ni, nb)| {
        let gap = if ni == 0 {
            lake::BODY + 400 + 12
        } else {
            lake::BODY * 2 + 12
        };
        let q = (nb.x_mm, nb.z_mm);
        jianghu_world::people_clear(from, probe, q, q, gap)
    })
}

/// Ranks deterministic angular sidestep headings (`±45°, ±90°, ±135°, 180°`) around `goal_yaw`
/// by open corridor depth (`120..1_100 mm`) first and smallest angular deviation second.
fn rank_lake_escape_yaws(
    from: (i32, i32),
    goal_yaw: u16,
    nbs: &[NeighborPedestrian],
) -> [(u16, u8); 7] {
    const OFFSETS_U16: [u16; 7] = [
        8_192,  // +45°
        57_344, // -45°
        16_384, // +90°
        49_152, // -90°
        24_576, // +135°
        40_960, // -135°
        32_768, // 180° step-back
    ];
    const PROBE_DEPTHS_MM: [i32; 4] = [120, 360, 720, 1_100];

    let mut ranked: [(u16, u8, u8); 7] = [(0, 0, 0); 7];
    for (rank, &offset) in OFFSETS_U16.iter().enumerate() {
        let cand_yaw = goal_yaw.wrapping_add(offset);
        let ux = jianghu_core::fixed::cos_bps(cand_yaw);
        let uz = jianghu_core::fixed::sin_bps(cand_yaw);
        let mut clear_depth = 0u8;
        for &d in &PROBE_DEPTHS_MM {
            if lake_escape_ray_clear(from, ux, uz, d, nbs) {
                clear_depth += 1;
            } else {
                break;
            }
        }
        ranked[rank] = (cand_yaw, clear_depth, (7 - rank) as u8);
    }
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.2.cmp(&a.2)));
    let mut out = [(0u16, 0u8); 7];
    for i in 0..7 {
        out[i] = (ranked[i].0, ranked[i].1);
    }
    out
}

pub(crate) fn formation_site(id: CompanionId, order: SquadOrder, hx: i32, hz: i32) -> (i32, i32) {
    let (ox, oz) = id.formation_offset_mm(order);
    let normal = (hx + ox, hz + oz);
    if !lake::SITE.contains(hx, hz) {
        return normal;
    }
    if lake::support(hx, hz).is_none() {
        return (lake::PIER_X + (id as i32 - 1) * 1200, lake::RETURN_Z);
    }
    // While waiting on the causeway keep the landing and both traffic
    // lanes open. Only the starting formation uses this shoulder.
    if order == SquadOrder::Follow
        && lake::CAUSEWAY.rect.contains(hx, hz)
        && hz < lake::RETURN_Z + 500
    {
        let shoulder = (hx + [-1850, 1900, 0][id as usize], lake::RETURN_Z + 2220);
        if lake::walkable(shoulder.0, shoulder.1, lake::BODY) {
            return shoulder;
        }
    }
    if lake::walkable(normal.0, normal.1, lake::BODY) {
        return normal;
    }
    // E.g. recruiting while already on the crown.
    let d = (id as i32 + 1) * 1_300;
    for candidate in [(hx, hz + d), (hx, hz - d), (hx - d, hz), (hx + d, hz)] {
        if lake::walkable(candidate.0, candidate.1, lake::BODY) {
            return candidate;
        }
    }
    (hx, hz)
}

pub const COMPANION_COUNT: usize = 3;
/// Length of the acting member's gesture, independent of the party HUD timer.
pub const COMBO_GESTURE_TICKS: u16 = 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CompanionId {
    LinWan = 0,
    SuShusheng = 1,
    ZhanButou = 2,
}

impl CompanionId {
    pub const ALL: [Self; COMPANION_COUNT] = [Self::LinWan, Self::SuShusheng, Self::ZhanButou];

    pub const fn from_u8(v: u8) -> Self {
        match v % 3 {
            0 => Self::LinWan,
            1 => Self::SuShusheng,
            _ => Self::ZhanButou,
        }
    }

    pub const fn name_zh(self) -> &'static str {
        match self {
            Self::LinWan => "林晚",
            Self::SuShusheng => "苏书生",
            Self::ZhanButou => "展捕头",
        }
    }

    pub const fn menpai_title_zh(self) -> &'static str {
        match self {
            Self::LinWan => "峨眉剑派 · 青霜侠侣",
            Self::SuShusheng => "栖霞琴宗 · 焦尾琴师",
            Self::ZhanButou => "开封六扇门 · 铁锁神捕",
        }
    }

    pub const fn combo_name_zh(self) -> &'static str {
        match self {
            Self::LinWan => "双剑合璧 · 冰霜连环",
            Self::SuShusheng => "琴音破阵 · 广陵清商",
            Self::ZhanButou => "铁锁擒龙 · 天罗地网",
        }
    }

    /// Relative formation slot `(dx_mm, dz_mm)` around hero for each order (pure integer mm).
    pub const fn formation_offset_mm(self, order: SquadOrder) -> (i32, i32) {
        match (self, order) {
            (Self::LinWan, SquadOrder::Follow) => (-1_850, 1_450),
            (Self::SuShusheng, SquadOrder::Follow) => (1_900, 1_550),
            (Self::ZhanButou, SquadOrder::Follow) => (2_250, -650),
            (Self::LinWan, SquadOrder::Guard) => (-1_550, -1_250),
            (Self::SuShusheng, SquadOrder::Guard) => (0, 2_100),
            (Self::ZhanButou, SquadOrder::Guard) => (1_550, -1_350),
            (Self::LinWan, SquadOrder::ComboStrike) => (-1_350, -1_650),
            (Self::SuShusheng, SquadOrder::ComboStrike) => (1_600, 950),
            (Self::ZhanButou, SquadOrder::ComboStrike) => (1_350, -1_750),
            (Self::LinWan, SquadOrder::RestAtTavern) => (-2_400, 1_900),
            (Self::SuShusheng, SquadOrder::RestAtTavern) => (2_400, 1_900),
            (Self::ZhanButou, SquadOrder::RestAtTavern) => (0, 2_450),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SquadOrder {
    Follow = 0,
    Guard = 1,
    ComboStrike = 2,
    RestAtTavern = 3,
}

impl SquadOrder {
    pub const fn from_u8(v: u8) -> Self {
        match v % 4 {
            0 => Self::Follow,
            1 => Self::Guard,
            2 => Self::ComboStrike,
            _ => Self::RestAtTavern,
        }
    }

    pub const fn label_zh(self) -> &'static str {
        match self {
            Self::Follow => "随行护阵",
            Self::Guard => "铁壁卫护",
            Self::ComboStrike => "合击破敌",
            Self::RestAtTavern => "酒肆歇脚",
        }
    }
}

/// Pure fixed-point companion combatant & formation state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompanionMember {
    pub id: CompanionId,
    pub recruited: bool,
    pub x_mm: i32,
    pub z_mm: i32,
    /// Wave-8 (`PARITY-1`): Unified 3D elevation (`mm`) synced via `step_character_body`.
    pub y_mm: i32,
    pub vx_mm: i32,
    pub vz_mm: i32,
    pub yaw_u16: u16,
    /// Wave-8 (`PARITY-1`): Active interior storey (`0 = 1F/outdoor`, `1 = 2F`, `2 = 3F`).
    pub floor_level: u8,
    /// Wave-8 (`PARITY-1`): Unified indoor flag (`core building || M102 macro interior`).
    pub is_indoors: bool,
    pub hp: i32,
    pub max_hp: i32,
    pub qi: i32,
    pub max_qi: i32,
    /// Bond affinity in basis points (`0..=10_000`; unlocks stronger co-op resonance).
    pub affinity_bps: u16,
    pub combo_cooldown_ticks: u16,
    pub active_combo_ticks: u16,
    pub stride_phase_u16: u16,
    pub region: WorldRegionId,
}

impl CompanionMember {
    pub(crate) fn update_gait(&mut self, hero_x_mm: i32, hero_z_mm: i32) {
        self.update_gait_at_tick(0, hero_x_mm, hero_z_mm);
    }

    pub(crate) fn update_gait_at_tick(&mut self, tick: u64, hero_x_mm: i32, hero_z_mm: i32) {
        let move_spd = isqrt_u64(
            (i64::from(self.vx_mm) * i64::from(self.vx_mm)
                + i64::from(self.vz_mm) * i64::from(self.vz_mm)) as u64,
        ) as u32;
        if move_spd > 180 {
            let phase_inc = if move_spd > 7_500 {
                (move_spd / 24).min(1_450)
            } else {
                (move_spd / 28).min(900)
            } as u16;
            self.stride_phase_u16 = self.stride_phase_u16.wrapping_add(phase_inc);
            let target_yaw = jianghu_core::fixed::atan2_u16(self.vz_mm, self.vx_mm);
            self.yaw_u16 = crate::life_sim::turn_towards_u16(self.yaw_u16, target_yaw, 1_080);
        } else {
            // Relaxed perimeter watch + gentle hero eye-contact when halted (`0` 1-tick yaw snaps!)
            let hx = hero_x_mm - self.x_mm;
            let hz = hero_z_mm - self.z_mm;
            if hx.abs() + hz.abs() > 200 {
                let to_hero = jianghu_core::fixed::atan2_u16(hz, hx);
                let watch_phase = ((tick / 240) + u64::from(self.id as u8) * 2) % 3;
                let watch_offset: u16 = match watch_phase {
                    1 => 5_800,
                    2 => 59_736, // -5_800 mod 65_536
                    _ => 0,
                };
                let target_yaw = to_hero.wrapping_add(watch_offset);
                self.yaw_u16 = crate::life_sim::turn_towards_u16(self.yaw_u16, target_yaw, 520);
            }
        }
    }

    // AEGIS proposes velocity. In town the same resolver as for the
    // residents has to accept it before we can advance pose or root.
    pub(crate) fn market_step(&self) -> Option<(i32, i32)> {
        let to = (self.x_mm + self.vx_mm / 60, self.z_mm + self.vz_mm / 60);
        (self.recruited && crate::sim::market_reservation((self.x_mm, self.z_mm), to)).then_some(to)
    }
}

/// Outcome of a deterministic co-op martial combo execution (`双剑合璧` / `琴音破阵` / `铁锁擒龙`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComboExecResult {
    pub companion: CompanionId,
    pub hp_damage: i32,
    pub posture_damage: i32,
    pub hero_qi_restore: i32,
    pub radius_mm: i32,
    pub center_x_mm: i32,
    pub center_z_mm: i32,
}

#[derive(Clone, Debug)]
pub struct CompanionSquadState {
    pub members: [CompanionMember; COMPANION_COUNT],
    pub order: SquadOrder,
    pub combos_executed_total: u32,
    pub total_combo_damage: u64,
    pub region_syncs_total: u32,
    pub banter_count: u32,
    pub aegis_safe_steps: u64,
    pub active_combo_kind: Option<CompanionId>,
    pub active_combo_timer: u16,
    pub last_banter_zh: String,
    trail: WalkingTrail,
    stall_ticks: [u8; COMPANION_COUNT],
    escape_ticks: [u8; COMPANION_COUNT],
    escape_yaw_u16: [u16; COMPANION_COUNT],
    last_step_origin_xz: [(i32, i32); COMPANION_COUNT],
    last_step_tick: u64,
    last_hero_xz: (i32, i32),
    /// W25-2: Per-tick obstacle deflection counter forwarded to `SimWorld::clip_audit` (not hashed).
    pub last_tick_obstacle_pushes: u32,
}

impl CompanionSquadState {
    pub(crate) fn wait_at_pier(&mut self, tick: u64, leader: (i32, i32), visitors: &mut Walkers) {
        self.advance_timers(tick);
        self.stall_ticks = [0; COMPANION_COUNT];
        self.escape_ticks = [0; COMPANION_COUNT];
        self.escape_yaw_u16 = [0; COMPANION_COUNT];
        visitors.reserve(self, false);
        for (i, m) in self.members.iter_mut().enumerate() {
            m.vx_mm = 0;
            m.vz_mm = 0;
            if !m.recruited || !lake::SITE.contains(m.x_mm, m.z_mm) {
                continue;
            }
            let p = (m.x_mm, m.z_mm);
            let goal = clear_pier(i, p, leader);
            if p != goal {
                visitors.escort(i, m, leader, goal);
                m.update_gait(leader.0, leader.1);
            }
        }
    }

    fn advance_timers(&mut self, tick: u64) {
        if self.active_combo_timer > 0 {
            self.active_combo_timer -= 1;
            if self.active_combo_timer == 0 {
                self.active_combo_kind = None;
            }
        }
        for m in self.members.iter_mut().filter(|m| m.recruited) {
            if m.combo_cooldown_ticks > 0 {
                m.combo_cooldown_ticks -= 1;
            }
            if m.active_combo_ticks > 0 {
                m.active_combo_ticks -= 1;
            }
            if m.qi < m.max_qi && tick.is_multiple_of(4) {
                m.qi = (m.qi + 6).min(m.max_qi);
            }
            if m.hp < m.max_hp && tick.is_multiple_of(12) {
                m.hp = (m.hp + 2).min(m.max_hp);
            }
        }
    }
    /// Seeds all 3 companions standing cleanly around the hero's Qinghe origin (`recruited = true`
    /// so the squad is alive immediately, while players can dismiss/re-recruit each companion).
    pub fn new(hero_x_mm: i32, hero_z_mm: i32, region: WorldRegionId) -> Self {
        let make = |id: CompanionId, max_hp: i32, max_qi: i32, affinity_bps: u16| {
            let (x_mm, z_mm) = formation_site(id, SquadOrder::Follow, hero_x_mm, hero_z_mm);
            CompanionMember {
                id,
                recruited: true,
                x_mm,
                z_mm,
                y_mm: 0,
                vx_mm: 0,
                vz_mm: 0,
                yaw_u16: 0,
                floor_level: 0,
                is_indoors: false,
                hp: max_hp,
                max_hp,
                qi: max_qi,
                max_qi,
                affinity_bps,
                combo_cooldown_ticks: 0,
                active_combo_ticks: 0,
                stride_phase_u16: (id as u16) * 21_845,
                region,
            }
        };
        Self {
            members: [
                make(CompanionId::LinWan, 860, 1_400, 6_800),
                make(CompanionId::SuShusheng, 760, 1_850, 6_400),
                make(CompanionId::ZhanButou, 1_120, 1_200, 6_600),
            ],
            order: SquadOrder::Follow,
            combos_executed_total: 0,
            total_combo_damage: 0,
            region_syncs_total: 0,
            banter_count: 0,
            trail: WalkingTrail::default(),
            stall_ticks: [0; COMPANION_COUNT],
            escape_ticks: [0; COMPANION_COUNT],
            escape_yaw_u16: [0; COMPANION_COUNT],
            last_step_origin_xz: [
                formation_site(
                    CompanionId::LinWan,
                    SquadOrder::Follow,
                    hero_x_mm,
                    hero_z_mm,
                ),
                formation_site(
                    CompanionId::SuShusheng,
                    SquadOrder::Follow,
                    hero_x_mm,
                    hero_z_mm,
                ),
                formation_site(
                    CompanionId::ZhanButou,
                    SquadOrder::Follow,
                    hero_x_mm,
                    hero_z_mm,
                ),
            ],
            last_step_tick: 0,
            last_hero_xz: (hero_x_mm, hero_z_mm),
            last_tick_obstacle_pushes: 0,
            aegis_safe_steps: 0,
            active_combo_kind: None,
            active_combo_timer: 0,
            last_banter_zh: "林晚、苏书生、展捕头齐聚清河虹桥，随君同行江湖。".to_owned(),
        }
    }

    pub fn recruited_count(&self) -> usize {
        self.members.iter().filter(|m| m.recruited).count()
    }

    pub fn mean_affinity_bps(&self) -> u16 {
        let mut sum = 0u32;
        let mut n = 0u32;
        for m in &self.members {
            if m.recruited {
                sum += u32::from(m.affinity_bps);
                n += 1;
            }
        }
        sum.checked_div(n).unwrap_or(0) as u16
    }

    pub fn toggle_recruit(
        &mut self,
        id: CompanionId,
        hero_x_mm: i32,
        hero_z_mm: i32,
        region: WorldRegionId,
    ) -> bool {
        let m = &mut self.members[id as usize];
        m.recruited = !m.recruited;
        if m.recruited {
            (m.x_mm, m.z_mm) = formation_site(id, self.order, hero_x_mm, hero_z_mm);
            m.vx_mm = 0;
            m.vz_mm = 0;
            m.floor_level = 0;
            m.is_indoors = false;
            m.region = region;
            self.last_step_origin_xz[id as usize] = (m.x_mm, m.z_mm);
            self.last_banter_zh = format!(
                "【侠侣入队】{}（{}）拱手入阵同行。",
                id.name_zh(),
                id.menpai_title_zh()
            );
        } else {
            self.last_banter_zh =
                format!("【暂别江湖】{}抱拳作别，暂留坊市候君再召。", id.name_zh());
        }
        m.recruited
    }

    pub fn recruit_all(&mut self, hero_x_mm: i32, hero_z_mm: i32, region: WorldRegionId) {
        for id in CompanionId::ALL {
            let m = &mut self.members[id as usize];
            if !m.recruited {
                m.recruited = true;
                (m.x_mm, m.z_mm) = formation_site(id, self.order, hero_x_mm, hero_z_mm);
                m.vx_mm = 0;
                m.vz_mm = 0;
                m.floor_level = 0;
                m.is_indoors = false;
                m.region = region;
                self.last_step_origin_xz[id as usize] = (m.x_mm, m.z_mm);
            }
        }
        self.last_banter_zh = "【满编侠侣】林晚、苏书生、展捕头三人齐阵随行！".to_owned();
    }

    pub fn set_order(&mut self, order: SquadOrder) {
        self.order = order;
        self.last_banter_zh = format!("【阵型号令】侠侣小队变阵为「{}」。", order.label_zh());
    }

    /// Place the existing squad on arrival. A same-region showcase
    /// cut shares this geometry with travel but has no travel side effects.
    pub(crate) fn place_formation(
        &mut self,
        hero_x_mm: i32,
        hero_z_mm: i32,
        target_region: WorldRegionId,
        order: SquadOrder,
    ) {
        self.trail.points.clear();
        self.stall_ticks = [0; COMPANION_COUNT];
        self.escape_ticks = [0; COMPANION_COUNT];
        self.escape_yaw_u16 = [0; COMPANION_COUNT];
        for (idx, m) in self.members.iter_mut().enumerate() {
            if !m.recruited {
                continue;
            }
            (m.x_mm, m.z_mm) = formation_site(m.id, order, hero_x_mm, hero_z_mm);
            m.vx_mm = 0;
            m.vz_mm = 0;
            m.floor_level = 0;
            m.is_indoors = false;
            m.region = target_region;
            self.last_step_origin_xz[idx] = (m.x_mm, m.z_mm);
        }
        self.last_hero_xz = (hero_x_mm, hero_z_mm);
    }

    /// Synchronizes all recruited companions seamlessly onto the hero's arrival coordinates across
    /// any of the `21` playable Northern Song regions, emitting authentic regional social banter!
    pub fn sync_region_travel(
        &mut self,
        hero_x_mm: i32,
        hero_z_mm: i32,
        target_region: WorldRegionId,
        rng: &mut RngService,
    ) {
        self.region_syncs_total = self.region_syncs_total.saturating_add(1);
        self.place_formation(hero_x_mm, hero_z_mm, target_region, self.order);
        let speaker =
            CompanionId::from_u8((rng.stream(RngStreamId::AgentVariation).next_u64() % 3) as u8);
        self.banter_count = self.banter_count.saturating_add(1);
        self.last_banter_zh = format!(
            "【{} · {}】{}笑道：「抵{}矣，坊间烟火正盛，且随君同游！」",
            speaker.name_zh(),
            target_region.name_zh(),
            speaker.name_zh(),
            target_region.name_zh()
        );
    }

    /// Triggers one of the 3 signature fixed-point Co-op Combo Martial Skills.
    /// Returns `Some(ComboExecResult)` when the companion is recruited and off cooldown.
    pub fn trigger_combo(
        &mut self,
        id: CompanionId,
        hero_x_mm: i32,
        hero_z_mm: i32,
        target_x_mm: i32,
        target_z_mm: i32,
    ) -> Option<ComboExecResult> {
        let m = &mut self.members[id as usize];
        if !m.recruited || m.combo_cooldown_ticks > 0 {
            return None;
        }
        let affinity_scale_bps: i64 = 10_000 + i64::from(m.affinity_bps) / 4; // 1.00x .. 1.25x
        let (base_hp, base_pos, hero_qi, radius_mm, cd_ticks): (i64, i64, i32, i32, u16) = match id
        {
            CompanionId::LinWan => (148, 120, 140, 4_600, 90),
            CompanionId::SuShusheng => (116, 165, 280, 5_800, 96),
            CompanionId::ZhanButou => (134, 210, 90, 5_200, 102),
        };
        let hp_damage = ((base_hp * affinity_scale_bps) / 10_000) as i32;
        let posture_damage = ((base_pos * affinity_scale_bps) / 10_000) as i32;
        m.combo_cooldown_ticks = cd_ticks;
        m.active_combo_ticks = COMBO_GESTURE_TICKS;
        m.affinity_bps = (m.affinity_bps.saturating_add(350)).min(10_000);
        m.qi = (m.qi - 160).max(0);
        // Step companion cleanly toward combo strike midpoint
        let cx = (hero_x_mm + target_x_mm) / 2;
        let cz = (hero_z_mm + target_z_mm) / 2;
        self.combos_executed_total = self.combos_executed_total.saturating_add(1);
        self.total_combo_damage = self.total_combo_damage.saturating_add(hp_damage as u64);
        self.active_combo_kind = Some(id);
        self.active_combo_timer = 54;
        self.banter_count = self.banter_count.saturating_add(1);
        self.last_banter_zh = format!(
            "【侠侣合击 · {}】{}与君联手破招！伤害 {} · 破势 {}（羁绊 {}%）",
            id.combo_name_zh(),
            id.name_zh(),
            hp_damage,
            posture_damage,
            m.affinity_bps / 100
        );
        Some(ComboExecResult {
            companion: id,
            hp_damage,
            posture_damage,
            hero_qi_restore: hero_qi,
            radius_mm,
            center_x_mm: cx,
            center_z_mm: cz,
        })
    }

    /// Fixed-point per-tick formation & AEGIS 4-pass CBF crowd-safe steering step (`dt = 1/60s`).
    #[allow(clippy::too_many_arguments)]
    pub fn step_tick(
        &mut self,
        tick: u64,
        hero_x_mm: i32,
        hero_z_mm: i32,
        hero_vx_mm: i32,
        hero_vz_mm: i32,
        walls: &[SolidBox2dMm],
        aegis_metrics: &mut AegisCrowdMetrics,
        rng: &mut RngService,
    ) {
        self.step_in_crowd_inner(
            tick,
            hero_x_mm,
            hero_z_mm,
            hero_vx_mm,
            hero_vz_mm,
            walls,
            aegis_metrics,
            rng,
            &mut Walkers::default(),
            false,
            false,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn step_in_crowd(
        &mut self,
        tick: u64,
        hero_x_mm: i32,
        hero_z_mm: i32,
        hero_vx_mm: i32,
        hero_vz_mm: i32,
        walls: &[SolidBox2dMm],
        aegis_metrics: &mut AegisCrowdMetrics,
        rng: &mut RngService,
        visitors: &mut Walkers,
        reserve_market: bool,
    ) {
        self.step_in_crowd_inner(
            tick,
            hero_x_mm,
            hero_z_mm,
            hero_vx_mm,
            hero_vz_mm,
            walls,
            aegis_metrics,
            rng,
            visitors,
            reserve_market,
            true,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn step_in_crowd_inner(
        &mut self,
        tick: u64,
        hero_x_mm: i32,
        hero_z_mm: i32,
        hero_vx_mm: i32,
        hero_vz_mm: i32,
        walls: &[SolidBox2dMm],
        aegis_metrics: &mut AegisCrowdMetrics,
        rng: &mut RngService,
        visitors: &mut Walkers,
        reserve_market: bool,
        defer_gait_to_scene: bool,
    ) {
        self.advance_timers(tick);
        self.last_step_tick = tick;
        self.last_hero_xz = (hero_x_mm, hero_z_mm);
        for (idx, m) in self.members.iter().enumerate() {
            self.last_step_origin_xz[idx] = (m.x_mm, m.z_mm);
        }

        // Snapshot current positions before stepping so sibling AEGIS checks are order-symmetric
        let snap_pos: [(i32, i32, i32, i32, bool); COMPANION_COUNT] = [
            (
                self.members[0].x_mm,
                self.members[0].z_mm,
                self.members[0].vx_mm,
                self.members[0].vz_mm,
                self.members[0].recruited,
            ),
            (
                self.members[1].x_mm,
                self.members[1].z_mm,
                self.members[1].vx_mm,
                self.members[1].vz_mm,
                self.members[1].recruited,
            ),
            (
                self.members[2].x_mm,
                self.members[2].z_mm,
                self.members[2].vx_mm,
                self.members[2].vz_mm,
                self.members[2].recruited,
            ),
        ];

        let leader = (hero_x_mm, hero_z_mm);
        let in_lake = lake::SITE.contains(leader.0, leader.1);
        let on_water = in_lake && lake::support(leader.0, leader.1).is_none();
        if in_lake {
            visitors.reserve(self, false);
        }
        if in_lake && !on_water {
            self.trail.observe(leader);
        } else if !in_lake {
            self.trail.points.clear();
            self.stall_ticks = [0; COMPANION_COUNT];
            self.escape_ticks = [0; COMPANION_COUNT];
            self.escape_yaw_u16 = [0; COMPANION_COUNT];
        }
        let hero_spd_mm_s = isqrt_u64(
            (i64::from(hero_vx_mm) * i64::from(hero_vx_mm)
                + i64::from(hero_vz_mm) * i64::from(hero_vz_mm)) as u64,
        ) as i32;
        let hero_in_market =
            reserve_market && jianghu_world::qinghe::traffic_area(hero_x_mm, hero_z_mm);
        let base_max_speed_mm_s: i32 = if !in_lake && !hero_in_market && hero_spd_mm_s > 7_200 {
            // N4: Smooth `轻功` mounted-escort cloud-sprint scaling (up to 15.5–17.2 m/s matching
            // Imperial Post-Road gallop) outside narrow town arcades so companions hold formation!
            (hero_spd_mm_s + 1_100).clamp(4_200, 17_200)
        } else {
            4_200 // brisk wuxia formation pace (<= 70 mm/tick inside Qinghe market)
        };
        for idx in 0..COMPANION_COUNT {
            let m = &mut self.members[idx];
            if !m.recruited {
                continue;
            }

            if on_water {
                m.vx_mm = 0;
                m.vz_mm = 0;
                self.stall_ticks[idx] = 0;
                self.escape_ticks[idx] = 0;
                continue;
            }
            let goal = if in_lake {
                self.trail
                    .follow(leader, (m.x_mm, m.z_mm), (idx as i32 + 1) * 2_100)
            } else {
                None
            };
            let (mut goal_x, mut goal_z) =
                goal.unwrap_or_else(|| formation_site(m.id, self.order, hero_x_mm, hero_z_mm));
            // At the west pier companions already on the causeway
            // brake and draw abreast of the approach. Following the
            // centre line here would obstruct both return lanes.
            if goal.is_some()
                && lake::BOARDING.contains(hero_x_mm, hero_z_mm)
                && lake::CAUSEWAY.rect.contains(hero_x_mm, hero_z_mm)
                && lake::CAUSEWAY.rect.contains(m.x_mm, m.z_mm)
                && lake::CAUSEWAY.rect.contains(goal_x, goal_z)
                && (goal_z - lake::RETURN_Z).abs() <= 720
            {
                // Leave a stopping interval between the waiting line
                // and the nearest lane. Stay outside the pier approach.
                let shoulder = lake::RETURN_Z - 2060;
                if (m.x_mm - lake::PIER_X).abs() > 2400
                    && lake::walkable(m.x_mm, shoulder, lake::BODY)
                {
                    goal_x = m.x_mm;
                    goal_z = shoulder;
                }
            }
            // An escort waits outside the staff entrance when the customer
            // is at the counter. Keep a shoulder clear for other shoppers.
            if jianghu_world::qinghe::approaches_counter(hero_x_mm, hero_z_mm)
                && goal_x >= jianghu_world::qinghe::EXIT_X - 900
                && goal_z <= 7_300
            {
                goal_z = 9_060;
            }
            let local = |x, z| reserve_market && jianghu_world::qinghe::traffic_area(x, z);
            let mut dx = goal_x - m.x_mm;
            let mut dz = goal_z - m.z_mm;
            // Approach a distant formation slot by the clear through lane.
            // A direct diagonal runs into the sellers and the awnings. Look
            // a short distance ahead, then fan out again near the leader.
            if local(m.x_mm, m.z_mm)
                && local(hero_x_mm, hero_z_mm)
                && (5_250..=10_200).contains(&m.z_mm)
                && (5_250..=10_200).contains(&hero_z_mm)
                && dx.abs() > 3_350
            {
                let lane = jianghu_world::qinghe::STREET_Z + [1_610, 805, 0][idx];
                dx = dx.clamp(-2150, 2150);
                dz = lane - m.z_mm;
            }
            let dist_sq = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
            let dist_mm = isqrt_u64(dist_sq as u64) as i32;
            let mounted_escort =
                !in_lake && !hero_in_market && !local(m.x_mm, m.z_mm) && hero_spd_mm_s > 7_200;
            let max_speed_mm_s = if mounted_escort {
                (base_max_speed_mm_s + (dist_mm - 1_200).max(0) / 2).clamp(4_200, 17_800)
            } else {
                4_200
            };

            // Only explicit travel and recruitment place companions at
            // a new origin. Losing a lane target as the leader turns is
            // still ordinary movement, however far behind this actor is.

            let (des_vx, des_vz) = if dist_mm > 280 {
                let raw_chase = (dist_mm * 3).min(max_speed_mm_s);
                let spd = if mounted_escort {
                    (hero_spd_mm_s + (dist_mm - 350).max(0) * 2).clamp(raw_chase, max_speed_mm_s)
                } else {
                    raw_chase
                };
                (
                    ((i64::from(dx) * i64::from(spd)) / i64::from(dist_mm)) as i32,
                    ((i64::from(dz) * i64::from(spd)) / i64::from(dist_mm)) as i32,
                )
            } else {
                (0, 0)
            };

            // The player, two siblings and all eight possible resident slots.
            let mut nbs = [NeighborPedestrian::default(); COMPANION_COUNT + 8];
            let mut nb_len = 0usize;
            nbs[nb_len] = NeighborPedestrian {
                x_mm: hero_x_mm,
                z_mm: hero_z_mm,
                vx_mm: hero_vx_mm,
                vz_mm: hero_vz_mm,
                ..Default::default()
            };
            nb_len += 1;
            for (j, &(sx, sz, svx, svz, srec)) in snap_pos.iter().enumerate() {
                if j != idx && srec && nb_len < nbs.len() {
                    nbs[nb_len] = NeighborPedestrian {
                        x_mm: sx,
                        z_mm: sz,
                        vx_mm: svx,
                        vz_mm: svz,
                        ..Default::default()
                    };
                    nb_len += 1;
                }
            }

            if in_lake {
                for visitor in visitors.neighbours() {
                    nbs[nb_len] = visitor;
                    nb_len += 1;
                }
            }
            // Collect up to 4 nearest solid walls within 4 m
            let mut near_walls = [SolidBox2dMm {
                min_x_mm: 0,
                max_x_mm: 0,
                min_z_mm: 0,
                max_z_mm: 0,
            }; 4];
            let mut nw_len = 0usize;
            for w in walls {
                if nw_len >= near_walls.len() {
                    break;
                }
                if m.x_mm >= w.min_x_mm - 3_500
                    && m.x_mm <= w.max_x_mm + 3_500
                    && m.z_mm >= w.min_z_mm - 3_500
                    && m.z_mm <= w.max_z_mm + 3_500
                {
                    near_walls[nw_len] = *w;
                    nw_len += 1;
                }
            }

            let previous = (m.vx_mm, m.vz_mm);
            let safe_v = AegisCrowdShield::project_safe_velocity(
                m.x_mm,
                m.z_mm,
                des_vx,
                des_vz,
                max_speed_mm_s,
                &nbs[..nb_len],
                &near_walls[..nw_len],
                aegis_metrics,
            );
            m.vx_mm = safe_v.vx_mm();
            m.vz_mm = safe_v.vz_mm();
            let from = (m.x_mm, m.z_mm);
            let to = (m.x_mm + m.vx_mm / 60, m.z_mm + m.vz_mm / 60);
            if in_lake || lake::SITE.contains(from.0, from.1) {
                // Even the crowd proposal can reverse in one tick if a
                // neighbour sprints round a bend. Budget the *combined*
                // response, then sweep it against the occupied routes.
                // Keep the original wall projection near legacy walls.
                if nw_len == 0 {
                    let yield_step =
                        make_room(idx, from, leader, (hero_vx_mm, hero_vz_mm), &nbs[1..nb_len]);
                    if dist_mm <= 280 {
                        self.stall_ticks[idx] = 0;
                        self.escape_ticks[idx] = 0;
                    }
                    // Allow early exit from an active deadlock detour once cleared past the wedge
                    // and a direct 800 mm corridor toward the goal has opened.
                    if self.escape_ticks[idx] > 0 && self.escape_ticks[idx] <= 10 && dist_mm > 280 {
                        let g_ux = ((i64::from(dx) * 10_000) / i64::from(dist_mm)) as i32;
                        let g_uz = ((i64::from(dz) * 10_000) / i64::from(dist_mm)) as i32;
                        if lake_escape_ray_clear(from, g_ux, g_uz, 800, &nbs[..nb_len]) {
                            self.escape_ticks[idx] = 0;
                        }
                    }

                    if yield_step.is_none() && self.escape_ticks[idx] > 0 {
                        self.escape_ticks[idx] -= 1;
                        let eyaw = self.escape_yaw_u16[idx];
                        let esc_spd = max_speed_mm_s.min(3_600);
                        let escape_wanted = (
                            (jianghu_core::fixed::cos_bps(eyaw) * esc_spd) / 10_000,
                            (jianghu_core::fixed::sin_bps(eyaw) * esc_spd) / 10_000,
                        );
                        let v = lake_stride(previous, escape_wanted);
                        let esc_target = (from.0 + v.0 / 60, from.1 + v.1 / 60);
                        visitors.escort(idx, m, leader, esc_target);
                        if m.x_mm == from.0 && m.z_mm == from.1 {
                            self.escape_ticks[idx] = 0;
                            self.stall_ticks[idx] = self.stall_ticks[idx].saturating_add(1);
                        } else {
                            self.stall_ticks[idx] = 0;
                        }
                    } else {
                        let wanted = yield_step.map_or((m.vx_mm, m.vz_mm), |q| {
                            ((q.0 - from.0) * 60, (q.1 - from.1) * 60)
                        });
                        let v = lake_stride(previous, wanted);
                        let target = (from.0 + v.0 / 60, from.1 + v.1 / 60);
                        visitors.escort(idx, m, leader, target);

                        let moved = m.x_mm != from.0 || m.z_mm != from.1;
                        if moved || dist_mm <= 280 {
                            self.stall_ticks[idx] = 0;
                            if yield_step.is_some() && moved {
                                self.escape_ticks[idx] = 0;
                            }
                        } else if yield_step.is_none() {
                            self.stall_ticks[idx] = self.stall_ticks[idx].saturating_add(1);
                            if self.stall_ticks[idx] >= 3 {
                                // Break 3-body crowd deadlocks deterministically: probe open
                                // sidestep headings (±45°, ±90°, ±135°, 180°) via `lake_stride`
                                // + `visitors.escort` and latch brief hysteresis so the escort
                                // clears halted residents into open causeway without oscillating.
                                let goal_yaw = jianghu_core::fixed::atan2_u16(dz, dx);
                                let candidates =
                                    rank_lake_escape_yaws(from, goal_yaw, &nbs[..nb_len]);
                                let esc_spd = max_speed_mm_s.min(3_600);
                                for &(cand_yaw, clear_depth) in &candidates {
                                    if clear_depth == 0 {
                                        break;
                                    }
                                    let escape_wanted = (
                                        (jianghu_core::fixed::cos_bps(cand_yaw) * esc_spd) / 10_000,
                                        (jianghu_core::fixed::sin_bps(cand_yaw) * esc_spd) / 10_000,
                                    );
                                    let ev = lake_stride(previous, escape_wanted);
                                    let esc_target = (from.0 + ev.0 / 60, from.1 + ev.1 / 60);
                                    visitors.escort(idx, m, leader, esc_target);
                                    if m.x_mm != from.0 || m.z_mm != from.1 {
                                        self.escape_yaw_u16[idx] = cand_yaw;
                                        self.escape_ticks[idx] = 26;
                                        self.stall_ticks[idx] = 0;
                                        break;
                                    }
                                }
                            }
                        }
                    }
                } else {
                    visitors.escort(idx, m, leader, to);
                }
            } else if reserve_market && m.market_step().is_some() {
                self.aegis_safe_steps = self.aegis_safe_steps.saturating_add(1);
                continue;
            } else {
                (m.x_mm, m.z_mm) = to;
            }
            self.aegis_safe_steps = self.aegis_safe_steps.saturating_add(1);

            if !defer_gait_to_scene {
                m.update_gait_at_tick(tick, hero_x_mm, hero_z_mm);
            }
        }

        // Occasional Song townsfolk social banter every ~600 ticks (10s) via named RngService stream
        if tick > 0 && tick.is_multiple_of(600) && self.recruited_count() > 0 {
            let pick = (rng.stream(RngStreamId::AgentVariation).next_u64() % 3) as usize;
            let lines = [
                "【林晚】清河风清柳暖，此行若有恶徒阻路，双剑自当破之。",
                "【苏书生】听街市弦歌鼎沸，待歇脚茶坊，当抚《广陵散》佐茶。",
                "【展捕头】六扇门铁锁已淬寒霜，有贼人敢犯商旅，定擒拿归案！",
            ];
            self.banter_count = self.banter_count.saturating_add(1);
            self.last_banter_zh = lines[pick].to_owned();
        }
    }

    /// Wave-8 (`ODY-V2` + `PARITY-1`): Finalizes every recruited companion through the unified
    /// [`crate::character_kernel::step_character_body`] kernel — resolving core + M102 cutaway
    /// walls/furniture, outer water guards, 3D storey/elevation (`y_mm`, `floor_level`), unified
    /// `is_indoors`, and `MOT-01` post-collision displacement-locked `stride_phase_u16`.
    /// Leaves `LinanWestLake` exact `lake::SITE` swept-clearance and Qinghe `on_market` corridor
    /// planar steps untouched while still synchronizing their `y_mm`, `is_indoors`, and `MOT-01` gait.
    pub fn constrain_with_scene(
        &mut self,
        scene: &jianghu_world::SettlementScene,
        active_region: WorldRegionId,
        player_floor_level: u8,
        player_elev_mm: i32,
    ) {
        let tick = self.last_step_tick;
        let (hero_x_mm, hero_z_mm) = self.last_hero_xz;
        self.last_tick_obstacle_pushes = 0;
        for (idx, m) in self.members.iter_mut().enumerate() {
            if !m.recruited {
                continue;
            }
            let prev_xz = self.last_step_origin_xz[idx];
            if active_region == WorldRegionId::LinanWestLake
                || lake::SITE.contains(m.x_mm, m.z_mm)
                || jianghu_world::qinghe::on_market(m.x_mm, m.z_mm)
            {
                m.y_mm = scene.terrain_height_at(m.x_mm, m.z_mm, m.y_mm).0;
                m.floor_level = 0;
                m.is_indoors = scene.macro_interior_room_at(m.x_mm, m.z_mm).is_some();
                let dx = m.x_mm - prev_xz.0;
                let dz = m.z_mm - prev_xz.1;
                let ds = isqrt_u64(
                    (i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz)) as u64,
                ) as i32;
                if ds > 0 {
                    let phase_inc = ((i64::from(ds) * 24).clamp(1, 1_450)) as u16;
                    m.stride_phase_u16 = m.stride_phase_u16.wrapping_add(phase_inc);
                    let target_yaw = jianghu_core::fixed::atan2_u16(dz, dx);
                    m.yaw_u16 = crate::life_sim::turn_towards_u16(m.yaw_u16, target_yaw, 1_080);
                } else {
                    let hx = hero_x_mm - m.x_mm;
                    let hz = hero_z_mm - m.z_mm;
                    if hx.abs() + hz.abs() > 200 {
                        let to_hero = jianghu_core::fixed::atan2_u16(hz, hx);
                        let watch_phase = ((tick / 240) + u64::from(m.id as u8) * 2) % 3;
                        let watch_offset: u16 = match watch_phase {
                            1 => 5_800,
                            2 => 59_736,
                            _ => 0,
                        };
                        let target_yaw = to_hero.wrapping_add(watch_offset);
                        m.yaw_u16 = crate::life_sim::turn_towards_u16(m.yaw_u16, target_yaw, 520);
                    }
                }
                self.last_step_origin_xz[idx] = (m.x_mm, m.z_mm);
                continue;
            }
            let prev_bldg = scene
                .building_containing(prev_xz.0, prev_xz.1)
                .map(|b| b.id);
            let cur_bldg = scene.building_containing(m.x_mm, m.z_mm).map(|b| b.id);
            let seed_floor = if prev_bldg.is_some() || cur_bldg.is_some() {
                m.floor_level.max(player_floor_level)
            } else {
                0
            };
            let seed_elev = if seed_floor > 0 {
                m.y_mm.max(player_elev_mm)
            } else {
                m.y_mm
            };
            let mut body = crate::character_kernel::CharacterBody {
                x_mm: m.x_mm,
                z_mm: m.z_mm,
                elevation_mm: seed_elev,
                vx_mm: m.vx_mm,
                vz_mm: m.vz_mm,
                yaw_u16: m.yaw_u16,
                floor_level: seed_floor,
                active_building: prev_bldg.or(cur_bldg),
                is_indoors: m.is_indoors,
                anim_state: crate::agents::ANIM_WALK,
                anim_phase: m.stride_phase_u16,
                radius_mm: 400,
            };
            let intent = crate::character_kernel::CharacterMoveIntent {
                desire_vx_mm: m.vx_mm,
                desire_vz_mm: m.vz_mm,
                target_yaw_u16: None,
                turn_cap_u16: 0,
                allow_smooth_door: true,
                enforce_water_guard: true,
                enforce_building_exclusion: false,
                position_pre_integrated: true,
                outer_region: Some(active_region),
                stride_phase_per_mm: 24,
                stride_phase_max_inc: 1_450,
                update_locomotion_gait: true,
                run_speed_threshold_mm_s: 5_000,
            };
            let outcome =
                crate::character_kernel::step_character_body(&mut body, intent, scene, prev_xz);
            if outcome.wall_blocked {
                self.last_tick_obstacle_pushes = self.last_tick_obstacle_pushes.saturating_add(1);
            }
            m.x_mm = body.x_mm;
            m.z_mm = body.z_mm;
            m.y_mm = body.elevation_mm;
            m.vx_mm = body.vx_mm;
            m.vz_mm = body.vz_mm;
            m.floor_level = body.floor_level;
            m.is_indoors = body.is_indoors;
            m.stride_phase_u16 = body.anim_phase;
            if outcome.actual_ds_mm > 3 {
                let target_yaw =
                    jianghu_core::fixed::atan2_u16(m.z_mm - prev_xz.1, m.x_mm - prev_xz.0);
                m.yaw_u16 = crate::life_sim::turn_towards_u16(m.yaw_u16, target_yaw, 1_080);
            } else {
                // Halted or wall-blocked: keep `0` stride advance while tracking hero calmly.
                let hx = hero_x_mm - m.x_mm;
                let hz = hero_z_mm - m.z_mm;
                if hx.abs() + hz.abs() > 200 {
                    let to_hero = jianghu_core::fixed::atan2_u16(hz, hx);
                    let watch_phase = ((tick / 240) + u64::from(m.id as u8) * 2) % 3;
                    let watch_offset: u16 = match watch_phase {
                        1 => 5_800,
                        2 => 59_736,
                        _ => 0,
                    };
                    let target_yaw = to_hero.wrapping_add(watch_offset);
                    m.yaw_u16 = crate::life_sim::turn_towards_u16(m.yaw_u16, target_yaw, 520);
                }
            }
            self.last_step_origin_xz[idx] = (m.x_mm, m.z_mm);
        }

        // W25-1: Pure-integer post-step solid capsule separation outside `LinanWestLake` & `on_market`
        // (Hero <-> Companion >= 740 mm, Companion <-> Companion >= 680 mm) so escorts never stack
        // onto Hero or inside each other while keeping walls, bridges & water 100% respected!
        if active_region != WorldRegionId::LinanWestLake {
            let n = self.members.len();
            for i in 0..n {
                if !self.members[i].recruited
                    || self.members[i].floor_level != player_floor_level
                    || lake::SITE.contains(self.members[i].x_mm, self.members[i].z_mm)
                    || jianghu_world::qinghe::on_market(self.members[i].x_mm, self.members[i].z_mm)
                {
                    continue;
                }
                let dx = self.members[i].x_mm - hero_x_mm;
                let dz = self.members[i].z_mm - hero_z_mm;
                let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
                if d2 < 740 * 740 {
                    let (mut nx, mut nz) = if d2 == 0 {
                        (self.members[i].x_mm + 760, self.members[i].z_mm)
                    } else {
                        let dist = isqrt_u64(d2 as u64).max(1) as i64;
                        let push = 760 - dist;
                        (
                            self.members[i].x_mm + (i64::from(dx) * push / dist) as i32,
                            self.members[i].z_mm + (i64::from(dz) * push / dist) as i32,
                        )
                    };
                    let bldg = scene.building_containing(nx, nz).map(|b| b.id);
                    let _ = scene.resolve_circle_collision_at_floor(
                        &mut nx,
                        &mut nz,
                        400,
                        true,
                        self.members[i].floor_level,
                        bldg,
                    );
                    self.members[i].x_mm = nx;
                    self.members[i].z_mm = nz;
                    self.members[i].y_mm = scene
                        .terrain_height_at(nx, nz, self.members[i].y_mm + 400)
                        .0;
                    self.last_step_origin_xz[i] = (nx, nz);
                }
            }
            for i in 0..n {
                if !self.members[i].recruited
                    || lake::SITE.contains(self.members[i].x_mm, self.members[i].z_mm)
                    || jianghu_world::qinghe::on_market(self.members[i].x_mm, self.members[i].z_mm)
                {
                    continue;
                }
                for j in (i + 1)..n {
                    if !self.members[j].recruited
                        || self.members[j].floor_level != self.members[i].floor_level
                        || lake::SITE.contains(self.members[j].x_mm, self.members[j].z_mm)
                        || jianghu_world::qinghe::on_market(
                            self.members[j].x_mm,
                            self.members[j].z_mm,
                        )
                    {
                        continue;
                    }
                    let dx = self.members[j].x_mm - self.members[i].x_mm;
                    let dz = self.members[j].z_mm - self.members[i].z_mm;
                    let d2 = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
                    if d2 < 680 * 680 {
                        let (px, pz) = if d2 == 0 {
                            (350, 0)
                        } else {
                            let dist = isqrt_u64(d2 as u64).max(1) as i64;
                            let half = (690 - dist) / 2 + 2;
                            (
                                (i64::from(dx) * half / dist) as i32,
                                (i64::from(dz) * half / dist) as i32,
                            )
                        };
                        let fl = self.members[i].floor_level;
                        let (mut ix, mut iz) =
                            (self.members[i].x_mm - px, self.members[i].z_mm - pz);
                        let (mut jx, mut jz) =
                            (self.members[j].x_mm + px, self.members[j].z_mm + pz);
                        let ib = scene.building_containing(ix, iz).map(|b| b.id);
                        let jb = scene.building_containing(jx, jz).map(|b| b.id);
                        let _ = scene
                            .resolve_circle_collision_at_floor(&mut ix, &mut iz, 400, true, fl, ib);
                        let _ = scene
                            .resolve_circle_collision_at_floor(&mut jx, &mut jz, 400, true, fl, jb);
                        self.members[i].x_mm = ix;
                        self.members[i].z_mm = iz;
                        self.members[j].x_mm = jx;
                        self.members[j].z_mm = jz;
                        self.last_step_origin_xz[i] = (ix, iz);
                        self.last_step_origin_xz[j] = (jx, jz);
                    }
                }
            }
        }
    }

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.order as u8)
            .u32(self.combos_executed_total)
            .u64(self.total_combo_damage)
            .u32(self.region_syncs_total)
            .u32(self.banter_count)
            .u64(self.aegis_safe_steps)
            .u32(u32::from(self.active_combo_timer));
        if !self.trail.points.is_empty() {
            h.u32(self.trail.points.len() as u32);
            for &(x, z) in &self.trail.points {
                h.i32(x).i32(z);
            }
        }
        for (i, m) in self.members.iter().enumerate() {
            h.u8(u8::from(m.recruited))
                .i32(m.x_mm)
                .i32(m.z_mm)
                .i32(m.y_mm)
                .u8(m.floor_level)
                .u8(u8::from(m.is_indoors))
                .i32(m.hp)
                .i32(m.qi)
                .u32(u32::from(m.affinity_bps))
                .u32(u32::from(m.combo_cooldown_ticks))
                .u8(m.region as u8);
            if lake::SITE.contains(m.x_mm, m.z_mm) {
                h.i32(m.vx_mm).i32(m.vz_mm);
            }
            if self.stall_ticks[i] > 0 || self.escape_ticks[i] > 0 {
                h.u8(self.stall_ticks[i])
                    .u8(self.escape_ticks[i])
                    .u32(u32::from(self.escape_yaw_u16[i]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jianghu_core::hash::StateHash;

    #[test]
    fn m89_companion_squad_recruit_orders_and_aegis_safe_formation() {
        let mut squad = CompanionSquadState::new(0, 0, WorldRegionId::QingheTown);
        assert_eq!(squad.recruited_count(), 3);
        let mut rng = RngService::new(8901);
        let mut metrics = AegisCrowdMetrics::default();
        let wall = [SolidBox2dMm {
            min_x_mm: -2_400,
            max_x_mm: -1_600,
            min_z_mm: 2_800,
            max_z_mm: 3_600,
        }];
        squad.set_order(SquadOrder::Guard);
        for t in 1..=90u64 {
            squad.step_tick(
                t,
                0,
                (t as i32) * 30,
                0,
                1_800,
                &wall,
                &mut metrics,
                &mut rng,
            );
        }
        assert!(squad.aegis_safe_steps >= 270);
        // Verify companions maintain non-zero clearance from hero and never enter solid wall interior
        for m in &squad.members {
            let inside_wall = m.x_mm > wall[0].min_x_mm + 80
                && m.x_mm < wall[0].max_x_mm - 80
                && m.z_mm > wall[0].min_z_mm + 80
                && m.z_mm < wall[0].max_z_mm - 80;
            assert!(
                !inside_wall,
                "AEGIS failed: companion {:?} entered wall",
                m.id
            );
        }
        // Toggle dismiss & re-recruit
        assert!(!squad.toggle_recruit(
            CompanionId::SuShusheng,
            0,
            2_700,
            WorldRegionId::QingheTown
        ));
        assert_eq!(squad.recruited_count(), 2);
        squad.recruit_all(0, 2_700, WorldRegionId::QingheTown);
        assert_eq!(squad.recruited_count(), 3);
    }

    #[test]
    fn m89_three_signature_coop_combos_damage_and_raise_affinity() {
        let mut squad = CompanionSquadState::new(1_000, 2_000, WorldRegionId::QingheTown);
        let base_aff = squad.mean_affinity_bps();
        for id in CompanionId::ALL {
            let res = squad
                .trigger_combo(id, 1_000, 2_000, 3_200, 2_000)
                .expect("combo should trigger off cooldown");
            assert!(res.hp_damage >= 110);
            assert!(res.posture_damage >= 120);
            assert!(res.radius_mm >= 4_500);
            // Second immediate trigger must respect cooldown
            assert!(
                squad
                    .trigger_combo(id, 1_000, 2_000, 3_200, 2_000)
                    .is_none()
            );
        }
        assert_eq!(squad.combos_executed_total, 3);
        assert!(squad.total_combo_damage >= 420);
        assert!(squad.mean_affinity_bps() > base_aff);
    }

    #[test]
    fn m89_companion_squad_syncs_cleanly_across_all_21_regions() {
        let mut squad = CompanionSquadState::new(0, 0, WorldRegionId::QingheTown);
        let mut rng = RngService::new(8902);
        for (i, &reg) in WorldRegionId::ALL.iter().enumerate() {
            let hx = (i as i32) * 12_000 - 40_000;
            let hz = (i as i32) * 9_000 - 30_000;
            squad.sync_region_travel(hx, hz, reg, &mut rng);
            for m in &squad.members {
                assert_eq!(m.region, reg);
                let dist = isqrt_u64(
                    (i64::from(m.x_mm - hx).pow(2) + i64::from(m.z_mm - hz).pow(2)) as u64,
                );
                assert!(
                    dist > 1_000 && dist < 4_500,
                    "companion offset out of range at {reg:?}"
                );
            }
        }
        assert_eq!(squad.region_syncs_total as usize, WorldRegionId::ALL.len());
        assert!(squad.banter_count as usize >= WorldRegionId::ALL.len());
    }

    #[test]
    fn linan_escort_brakes_before_chasing_a_returning_leader() {
        let (x, z) = (lake::X - 10_200, lake::Z + 12_210);
        let mut group = CompanionSquadState::new(x, z, WorldRegionId::LinanWestLake);
        for m in &mut group.members {
            m.recruited = false;
        }
        let m = &mut group.members[2];
        (m.recruited, m.x_mm, m.z_mm, m.vx_mm, m.vz_mm) = (true, x, z, -4200, 0);
        let mut rng = RngService::new(42);
        let mut metrics = AegisCrowdMetrics::default();
        let mut last = (-4200, 0);
        let mut stalled = false;
        for tick in 1..=52 {
            group.step_tick(tick, x + 6100, z, 0, 0, &[], &mut metrics, &mut rng);
            let m = &group.members[2];
            let v = (m.vx_mm, m.vz_mm);
            assert!(lake::walkable(m.x_mm, m.z_mm, lake::BODY));
            assert!(
                distance(v, last) <= 400,
                "impulse at {tick}: {last:?} → {v:?}"
            );
            if v.0 >= 2100 {
                assert!(stalled && tick >= 15);
                return;
            }
            stalled |= distance(v, (0, 0)) < 950;
            last = v;
        }
        panic!("escort did not turn");
    }

    #[test]
    fn linan_escort_can_leave_a_shallow_angle_at_either_rail() {
        for side in [-1, 1] {
            for along in [-1, 1] {
                let start = (lake::X + side * (lake::WALK_HALF - lake::BODY), lake::Z);
                let mut pos = start;
                let mut v = (0, 0);
                let wanted = (side * 1200, along * 120);
                assert!(lake::walkable(pos.0, pos.1, lake::BODY));
                for _ in 0..3 {
                    let next = lake_stride(v, wanted);
                    let q = lake::constrain_step(
                        pos,
                        (pos.0 + next.0 / 60, pos.1 + next.1 / 60),
                        lake::BODY,
                    );
                    v = ((q.0 - pos.0) * 60, (q.1 - pos.1) * 60);
                    assert!(lake::walkable(q.0, q.1, lake::BODY));
                    assert_eq!(q.0, start.0);
                    pos = q;
                }
                assert!(
                    along * (pos.1 - start.1) >= 3,
                    "stuck {side},{along} at {pos:?}"
                );
            }
        }
    }

    #[test]
    fn linan_leave_the_occupied_shoulder_to_a_resident() {
        let centre = (lake::X - 9770, lake::RETURN_Z);
        let p = (centre.0, centre.1 - 150);
        let leader = (centre.0 - 2250, centre.1);
        let velocity = (6780, 0);
        let shoulder = |z| NeighborPedestrian {
            x_mm: centre.0 - 120,
            z_mm: centre.1 + z,
            ..Default::default()
        };
        let near = shoulder(-930);
        let far = shoulder(960);
        let choose =
            |others: &[NeighborPedestrian]| make_room(1, p, leader, velocity, others).unwrap();
        assert!(choose(&[]).1 < p.1);
        assert!(choose(&[near]).1 > p.1);
        assert_eq!(choose(&[near, far]), choose(&[far, near]));
        // When already abreast, never ask to cross the leader's line.
        let alongside = (centre.0 - 200, centre.1);
        assert!(make_room(1, p, alongside, velocity, &[near]).unwrap().1 < p.1);
    }

    #[test]
    fn linan_squad_hash_separates_opposing_momentum() {
        let mut squad =
            CompanionSquadState::new(lake::X, lake::Z + 12000, WorldRegionId::LinanWestLake);
        let mut stamp = |vx| {
            squad.members[1].vx_mm = vx;
            let mut h = StateHash::builder();
            squad.hash_into(&mut h);
            h.finish()
        };
        assert_ne!(stamp(-2_700), stamp(2_700));
    }

    #[test]
    fn m89_companion_squad_state_hash_is_bit_exact_deterministic() {
        let run = || {
            let mut squad = CompanionSquadState::new(0, 0, WorldRegionId::QingheTown);
            let mut rng = RngService::new(42);
            let mut metrics = AegisCrowdMetrics::default();
            squad.set_order(SquadOrder::ComboStrike);
            let _ = squad.trigger_combo(CompanionId::LinWan, 0, 0, 2_000, -1_500);
            for t in 1..=120u64 {
                squad.step_tick(
                    t,
                    (t as i32) * 20,
                    -(t as i32) * 15,
                    1_200,
                    -900,
                    &[],
                    &mut metrics,
                    &mut rng,
                );
            }
            squad.sync_region_travel(112_000, 82_000, WorldRegionId::BianjingMetro, &mut rng);
            let mut h = StateHash::builder();
            squad.hash_into(&mut h);
            h.finish()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn linan_wedged_companion_escapes_two_halted_residents_and_reaches_leader() {
        let run = || {
            let content = jianghu_core::ContentRegistry::default();
            let mut sim = crate::sim::SimWorld::new(42, 1_200, 96, &content);
            sim.step(crate::sim::PlayerIntent {
                travel_region: Some(WorldRegionId::LinanWestLake as u8),
                ..Default::default()
            });

            // Reproduce the exact #320 3-body crowd wedge on Su Causeway: two halted residents
            // forming a 1,477 mm (< 2 * 760 mm) south pocket while open causeway lies north.
            let mut blockers = Vec::new();
            for r in &sim.life_sim.regional_citizens {
                if r.region == WorldRegionId::LinanWestLake {
                    let mut c = r.clone();
                    if blockers.is_empty() {
                        c.x_mm = 1_841_868;
                        c.z_mm = 2_210_650;
                        blockers.push(c);
                    } else if blockers.len() == 1 {
                        c.x_mm = 1_843_240;
                        c.z_mm = 2_211_198;
                        blockers.push(c);
                        break;
                    }
                }
            }
            assert_eq!(blockers.len(), 2);

            let mut squad =
                CompanionSquadState::new(lake::X, lake::Z + 11_800, WorldRegionId::LinanWestLake);
            for m in &mut squad.members {
                m.recruited = false;
            }
            let m0 = &mut squad.members[0];
            m0.recruited = true;
            m0.x_mm = 1_842_693;
            m0.z_mm = 2_210_585;
            m0.vx_mm = 0;
            m0.vz_mm = 0;

            let leader = (1_849_200, 2_211_800);
            let mut rng = RngService::new(42);
            let mut metrics = AegisCrowdMetrics::default();
            let mut prev_v = (0, 0);
            let mut escaped_by_tick = None;

            for tick in 1..=260u64 {
                let mut visitors = Walkers::residents(&blockers);
                let prev_pos = (squad.members[0].x_mm, squad.members[0].z_mm);
                squad.step_in_crowd(
                    tick,
                    leader.0,
                    leader.1,
                    0,
                    0,
                    &[],
                    &mut metrics,
                    &mut rng,
                    &mut visitors,
                    false,
                );
                let m = &squad.members[0];
                let pos = (m.x_mm, m.z_mm);
                let cur_v = (m.vx_mm, m.vz_mm);
                assert!(
                    lake::walkable(pos.0, pos.1, lake::BODY),
                    "tick {tick}: escaped off walkable lake surface at {pos:?}"
                );
                for b in &blockers {
                    assert!(
                        jianghu_world::people_clear(
                            prev_pos,
                            pos,
                            (b.x_mm, b.z_mm),
                            (b.x_mm, b.z_mm),
                            lake::BODY * 2 + 12,
                        ),
                        "tick {tick}: clipped halted resident at ({}, {})",
                        b.x_mm,
                        b.z_mm
                    );
                }
                assert!(
                    prev_v.0 * cur_v.0 + prev_v.1 * cur_v.1 >= -1_000_000,
                    "tick {tick}: sudden velocity flip {prev_v:?} -> {cur_v:?}"
                );
                assert!(
                    distance(cur_v, prev_v) <= 400,
                    "tick {tick}: velocity delta exceeded smooth stride {prev_v:?} -> {cur_v:?}"
                );
                prev_v = cur_v;
                if escaped_by_tick.is_none() && pos.0 > 1_843_800 {
                    escaped_by_tick = Some(tick);
                }
            }

            assert!(
                escaped_by_tick.is_some_and(|t| t <= 90),
                "companion must escape 3-body wedge promptly (got escaped_by={escaped_by_tick:?}, end=({}, {}))",
                squad.members[0].x_mm,
                squad.members[0].z_mm
            );
            let final_dist = distance((squad.members[0].x_mm, squad.members[0].z_mm), leader);
            assert!(
                final_dist <= 3_500,
                "escaped companion must rejoin leader on causeway, final dist={final_dist} mm (pos=({}, {}))",
                squad.members[0].x_mm,
                squad.members[0].z_mm
            );

            let mut h = StateHash::builder();
            squad.hash_into(&mut h);
            h.finish()
        };
        assert_eq!(
            run(),
            run(),
            "deadlock escape must be bit-exact deterministic"
        );
    }

    #[test]
    fn linan_west_lake_live_inputs_all_three_companions_clear_causeway_and_cross_arch() {
        let content = jianghu_core::ContentRegistry::default();
        let mut world = crate::sim::SimWorld::new(42, 1_200, 96, &content);
        world.step(crate::sim::PlayerIntent {
            travel_region: Some(WorldRegionId::LinanWestLake as u8),
            ..Default::default()
        });

        let mut party_crossed = [false; COMPANION_COUNT];
        let mut prev_vel = [(0, 0); COMPANION_COUNT];
        let mut peak_dv = [0i32; COMPANION_COUNT];

        for f in 0..1_620u32 {
            let p = &world.player;
            let mut intent = crate::sim::PlayerIntent::default();
            if f == 0 {
                intent.set_weather = Some(0);
            }
            if f < 70 {
                intent.move_x = -1_000;
            }
            if f == 86 || f == 500 {
                intent.interact_pressed = true;
            }
            if (869..965).contains(&f) && p.x_mm < lake::X - 40 {
                let dx = lake::X - p.x_mm;
                let vx = p.vel_x_mm.max(0);
                let brake_mm = ((i64::from(vx) * i64::from(vx)) / 30_000) as i32;
                if brake_mm + 40 < dx {
                    intent.move_x = (dx / 2).clamp(150, 1_000) as i16;
                }
            }
            if f >= 975 && p.z_mm > lake::Z - 16_650 {
                intent.move_z = -441;
            }
            world.set_solar_clock(1, 0.46);
            for sub in 0..2 {
                world.step(if sub == 0 { intent } else { intent.held_only() });
                for (i, m) in world.companion_squad.members.iter().enumerate() {
                    let cur = (m.vx_mm, m.vz_mm);
                    let prev = std::mem::replace(&mut prev_vel[i], cur);
                    assert!(
                        prev.0 * cur.0 + prev.1 * cur.1 >= -1_000_000,
                        "frame {f} sub {sub}: companion {i} velocity flip {prev:?} -> {cur:?}"
                    );
                    peak_dv[i] = peak_dv[i].max(distance(cur, prev));
                    assert!(
                        lake::walkable(m.x_mm, m.z_mm, lake::BODY),
                        "frame {f}: companion {i} left walkable lake surface at ({}, {})",
                        m.x_mm,
                        m.z_mm
                    );
                    if lake::ARCH.contains(m.x_mm, m.z_mm) {
                        party_crossed[i] = true;
                    }
                }
            }
            if f == 1_580 {
                for (i, m) in world.companion_squad.members.iter().enumerate() {
                    assert!(
                        (m.x_mm - lake::X).abs() <= 2_600 && m.z_mm <= lake::ARCH_SOUTH,
                        "frame 1580: companion {i} trailed behind arch bridge at ({}, {}) (player=({}, {}))",
                        m.x_mm,
                        m.z_mm,
                        world.player.x_mm,
                        world.player.z_mm
                    );
                }
            }
        }
        assert_eq!(
            party_crossed,
            [true; COMPANION_COUNT],
            "all 3 companions must clear causeway residents and cross Su Causeway Arch Bridge (end positions={:?})",
            world
                .companion_squad
                .members
                .each_ref()
                .map(|m| (m.x_mm, m.z_mm))
        );
        assert!(
            peak_dv.iter().all(|&d| d < 2_100),
            "companion velocity deltas must remain smooth (< 2100 mm/s), got {peak_dv:?}"
        );
    }
}
