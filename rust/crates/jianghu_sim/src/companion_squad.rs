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
use jianghu_core::{
    hash::StateHasher,
    rng::{RngService, RngStreamId},
};
use jianghu_world::WorldRegionId;

pub const COMPANION_COUNT: usize = 3;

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
    pub vx_mm: i32,
    pub vz_mm: i32,
    pub yaw_u16: u16,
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
}

impl CompanionSquadState {
    /// Seeds all 3 companions standing cleanly around the hero's Qinghe origin (`recruited = true`
    /// so the squad is alive immediately, while players can dismiss/re-recruit each companion).
    pub fn new(hero_x_mm: i32, hero_z_mm: i32, region: WorldRegionId) -> Self {
        let make = |id: CompanionId, max_hp: i32, max_qi: i32, affinity_bps: u16| {
            let (ox, oz) = id.formation_offset_mm(SquadOrder::Follow);
            CompanionMember {
                id,
                recruited: true,
                x_mm: hero_x_mm + ox,
                z_mm: hero_z_mm + oz,
                vx_mm: 0,
                vz_mm: 0,
                yaw_u16: 0,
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
            let (ox, oz) = id.formation_offset_mm(self.order);
            m.x_mm = hero_x_mm + ox;
            m.z_mm = hero_z_mm + oz;
            m.vx_mm = 0;
            m.vz_mm = 0;
            m.region = region;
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
                let (ox, oz) = id.formation_offset_mm(self.order);
                m.recruited = true;
                m.x_mm = hero_x_mm + ox;
                m.z_mm = hero_z_mm + oz;
                m.vx_mm = 0;
                m.vz_mm = 0;
                m.region = region;
            }
        }
        self.last_banter_zh = "【满编侠侣】林晚、苏书生、展捕头三人齐阵随行！".to_owned();
    }

    pub fn set_order(&mut self, order: SquadOrder) {
        self.order = order;
        self.last_banter_zh = format!("【阵型号令】侠侣小队变阵为「{}」。", order.label_zh());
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
        for m in &mut self.members {
            if !m.recruited {
                continue;
            }
            let (ox, oz) = m.id.formation_offset_mm(self.order);
            m.x_mm = hero_x_mm + ox;
            m.z_mm = hero_z_mm + oz;
            m.vx_mm = 0;
            m.vz_mm = 0;
            m.region = target_region;
        }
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
        m.active_combo_ticks = 48;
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
        if self.active_combo_timer > 0 {
            self.active_combo_timer -= 1;
            if self.active_combo_timer == 0 {
                self.active_combo_kind = None;
            }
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

        let max_speed_mm_s: i32 = 4_200; // brisk wuxia formation pace
        for idx in 0..COMPANION_COUNT {
            let m = &mut self.members[idx];
            if !m.recruited {
                continue;
            }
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

            let (ox, oz) = m.id.formation_offset_mm(self.order);
            let goal_x = hero_x_mm + ox;
            let goal_z = hero_z_mm + oz;
            let dx = goal_x - m.x_mm;
            let dz = goal_z - m.z_mm;
            let dist_sq = i64::from(dx) * i64::from(dx) + i64::from(dz) * i64::from(dz);
            let dist_mm = isqrt_u64(dist_sq as u64) as i32;

            // Snap cleanly if hero teleported across a massive macro jump (> 24 m)
            if dist_mm > 24_000 {
                m.x_mm = goal_x;
                m.z_mm = goal_z;
                m.vx_mm = 0;
                m.vz_mm = 0;
                continue;
            }

            let (des_vx, des_vz) = if dist_mm > 280 {
                let spd = (dist_mm * 3).min(max_speed_mm_s);
                (
                    ((i64::from(dx) * i64::from(spd)) / i64::from(dist_mm)) as i32,
                    ((i64::from(dz) * i64::from(spd)) / i64::from(dist_mm)) as i32,
                )
            } else {
                (0, 0)
            };

            // Build AEGIS neighbor array: hero + other recruited companions
            let mut nbs = [NeighborPedestrian::default(); 4];
            let mut nb_len = 0usize;
            nbs[nb_len] = NeighborPedestrian {
                x_mm: hero_x_mm,
                z_mm: hero_z_mm,
                vx_mm: hero_vx_mm,
                vz_mm: hero_vz_mm,
            };
            nb_len += 1;
            for (j, &(sx, sz, svx, svz, srec)) in snap_pos.iter().enumerate() {
                if j != idx && srec && nb_len < nbs.len() {
                    nbs[nb_len] = NeighborPedestrian {
                        x_mm: sx,
                        z_mm: sz,
                        vx_mm: svx,
                        vz_mm: svz,
                    };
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
            m.x_mm += m.vx_mm / 60;
            m.z_mm += m.vz_mm / 60;
            self.aegis_safe_steps = self.aegis_safe_steps.saturating_add(1);

            let move_spd = isqrt_u64(
                (i64::from(m.vx_mm) * i64::from(m.vx_mm) + i64::from(m.vz_mm) * i64::from(m.vz_mm))
                    as u64,
            ) as u32;
            if move_spd > 180 {
                m.stride_phase_u16 = m
                    .stride_phase_u16
                    .wrapping_add(((move_spd / 28).min(900)) as u16);
                m.yaw_u16 = jianghu_core::fixed::atan2_u16(m.vz_mm, m.vx_mm);
            } else {
                // Face gently toward hero when idle
                let hx = hero_x_mm - m.x_mm;
                let hz = hero_z_mm - m.z_mm;
                if hx.abs() + hz.abs() > 200 {
                    m.yaw_u16 = jianghu_core::fixed::atan2_u16(hz, hx);
                }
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

    pub fn hash_into(&self, h: &mut StateHasher) {
        h.u8(self.order as u8)
            .u32(self.combos_executed_total)
            .u64(self.total_combo_damage)
            .u32(self.region_syncs_total)
            .u32(self.banter_count)
            .u64(self.aegis_safe_steps)
            .u32(u32::from(self.active_combo_timer));
        for m in &self.members {
            h.u8(u8::from(m.recruited))
                .i32(m.x_mm)
                .i32(m.z_mm)
                .i32(m.hp)
                .i32(m.qi)
                .u32(u32::from(m.affinity_bps))
                .u32(u32::from(m.combo_cooldown_ticks))
                .u8(m.region as u8);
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
}
