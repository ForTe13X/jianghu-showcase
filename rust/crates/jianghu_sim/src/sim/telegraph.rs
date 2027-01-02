//! Read-only projection of ground danger. Each attack keeps its own clock.

use super::{BossTelegraphShape, MAX_BOSS_TELEGRAPHS, SimWorld};
use jianghu_core::fixed::swap_yaw_axes;

/// The gauntlet can wind up a strike while all eight ordinary slots are busy.
pub const GROUND_WARNING_SLOTS: usize = MAX_BOSS_TELEGRAPHS + 1;

/// Geometry and progress only. A warning cannot be inserted into the damage queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BossGroundWarning {
    pub caster_idx: u32,
    pub shape: BossTelegraphShape,
    pub x_mm: i32,
    pub z_mm: i32,
    pub yaw_u16: u16,
    pub radius_mm: i32,
    pub age_ticks: u16,
    pub windup_ticks: u16,
    pub enraged: bool,
    pub is_palace: bool,
}

impl SimWorld {
    /// A dedicated last slot keeps the Legend visible without displacing a raid cast.
    pub fn boss_ground_warning(&self, slot: usize) -> Option<BossGroundWarning> {
        if slot == MAX_BOSS_TELEGRAPHS {
            return self.legend_ground_warning();
        }
        if slot >= GROUND_WARNING_SLOTS {
            return None;
        }
        let t = self.boss_telegraphs.get(slot)?;
        Some(BossGroundWarning {
            caster_idx: t.caster_idx,
            shape: t.shape,
            x_mm: t.x_mm,
            z_mm: t.z_mm,
            yaw_u16: t.yaw_u16,
            radius_mm: t.radius_mm,
            age_ticks: t.age_ticks,
            windup_ticks: t.windup_ticks,
            enraged: t.enraged,
            is_palace: t.is_palace,
        })
    }

    /// Predict the radius test performed at release. Aiming can still change
    /// before the next tick, so the center follows the same live aim as the lunge.
    pub fn legend_ground_warning(&self) -> Option<BossGroundWarning> {
        if !self.combat_physics_v2_enabled {
            return None;
        }
        let b = self.wuxia_gauntlet.active_boss()?;
        if b.active_windup_ticks == 0 || b.stagger_ticks > 0 || b.deathblow_window_ticks > 0 {
            return None;
        }
        let (x_mm, z_mm) = b.strike_center_mm();
        Some(BossGroundWarning {
            caster_idx: b.kind.caster_id(),
            shape: b.active_telegraph_shape,
            x_mm,
            z_mm,
            yaw_u16: swap_yaw_axes(b.yaw_u16),
            radius_mm: b.active_strike_radius_mm,
            age_ticks: b.active_windup_total.saturating_sub(b.active_windup_ticks),
            windup_ticks: b.active_windup_total,
            enraged: b.phase >= 2,
            is_palace: b.kind.tier() >= 4,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{PlayerIntent, SimBossTelegraph};
    use crate::wuxia_boss_gauntlet::{PerilousKind, WuxiaLegendBossId};
    use jianghu_core::ContentRegistry;

    fn duel() -> SimWorld {
        let mut sim = SimWorld::new(72, 128, 32, &ContentRegistry::default());
        sim.set_combat_physics_v2_enabled(true);
        sim.wuxia_gauntlet.start_duel(WuxiaLegendBossId::from_u8(0));
        let b = sim.wuxia_gauntlet.active_boss_mut().unwrap();
        b.attack_cd_ticks = 1;
        sim.player.x_mm = b.x_mm;
        sim.player.z_mm = b.z_mm + 2_500;
        sim
    }

    #[test]
    fn one_clock_survives_hitstop_then_strikes_once() {
        let mut sim = duel();
        sim.step(PlayerIntent::default());
        let first = sim.boss_ground_warning(MAX_BOSS_TELEGRAPHS).unwrap();
        assert_eq!(first.age_ticks, 0);
        let active_shape = sim
            .wuxia_gauntlet
            .active_boss()
            .unwrap()
            .active_telegraph_shape;
        assert!(first.shape.is_bespoke_signature());
        assert_eq!(first.shape, active_shape);
        assert_eq!(sim.boss_telegraphs_fired, 1);
        assert!(sim.boss_telegraphs.is_empty());
        let hash = sim.state_hash();
        for _ in 0..20 {
            assert_eq!(sim.legend_ground_warning(), Some(first));
        }
        assert_eq!(sim.state_hash(), hash);
        sim.hitstop_ticks = 2;
        for _ in 0..2 {
            sim.step(PlayerIntent::default());
            assert_eq!(sim.legend_ground_warning(), Some(first));
        }
        let hp = sim.player.hp;
        let b = sim.wuxia_gauntlet.active_boss().unwrap();
        let damage = b.active_strike_damage;
        assert_eq!(first.radius_mm, b.active_strike_radius_mm);
        for t in 1..first.windup_ticks {
            sim.step(PlayerIntent::default());
            assert_eq!(sim.legend_ground_warning().unwrap().age_ticks, t);
            assert_eq!(sim.player.hp, hp);
        }
        let last = sim.legend_ground_warning().unwrap();
        sim.step(PlayerIntent::default());
        let b = sim.wuxia_gauntlet.active_boss().unwrap();
        assert_eq!((last.x_mm, last.z_mm), (b.x_mm, b.z_mm));
        assert_eq!(sim.player.hp, hp - damage);
        assert_eq!(sim.legend_ground_warning(), None);
        sim.step(PlayerIntent::default());
        assert_eq!(sim.player.hp, hp - damage);
        assert_eq!(sim.boss_telegraphs_fired, 1);
    }

    #[test]
    fn thrust_tracks_the_target_and_disappears_on_counter() {
        let mut sim = duel();
        sim.wuxia_gauntlet.active_boss_mut().unwrap().pattern_cursor = 1;
        sim.step(PlayerIntent::default());
        let before = sim.legend_ground_warning().unwrap();
        let b = sim.wuxia_gauntlet.active_boss().unwrap();
        assert_eq!(b.active_perilous, PerilousKind::Thrust);
        assert!((before.z_mm - b.z_mm - 2_100).abs() < 5);
        sim.player.x_mm = b.x_mm + 2_500;
        sim.player.z_mm = b.z_mm;
        sim.step(PlayerIntent::default());
        let after = sim.legend_ground_warning().unwrap();
        let b = sim.wuxia_gauntlet.active_boss_mut().unwrap();
        // Moving against the arena boundary may slide the player. Check
        // the full lunge along the resolved bearing, including that slide.
        let aim = [sim.player.x_mm - b.x_mm, sim.player.z_mm - b.z_mm];
        let strike = [after.x_mm - b.x_mm, after.z_mm - b.z_mm];
        let length_sq = strike[0] * strike[0] + strike[1] * strike[1];
        assert!((2_095 * 2_095..=2_105 * 2_105).contains(&length_sq));
        assert!(strike[0] > strike[1].abs());
        assert!(aim[0] * strike[0] + aim[1] * strike[1] > 0);
        assert!(
            (aim[0] * strike[1] - aim[1] * strike[0]).abs() <= 5 * (aim[0].abs() + aim[1].abs())
        );
        assert_ne!(before.yaw_u16, after.yaw_u16);
        b.yaw_u16 = 16_384;
        let (x, z) = b.strike_center_mm();
        assert_eq!((x, z), (b.x_mm + 2_100, b.z_mm));
        b.active_windup_ticks = 3;
        let hp = sim.player.hp;
        sim.step(PlayerIntent {
            dash_pressed: true,
            ..Default::default()
        });
        assert_eq!(sim.boss_telegraphs_deflected, 1);
        assert_eq!(sim.wuxia_gauntlet.act.mikiri_counters_total, 1);
        assert_eq!(sim.legend_ground_warning(), None);
        assert_eq!(sim.player.hp, hp);
    }

    #[test]
    fn full_raid_slots_do_not_hide_or_restart_the_legend() {
        let mut sim = duel();
        sim.step(PlayerIntent::default());
        for i in 0..MAX_BOSS_TELEGRAPHS {
            sim.boss_telegraphs.push(SimBossTelegraph {
                id: i as u32,
                caster_idx: i as u32,
                shape: BossTelegraphShape::Cone { half_arc_u16: 2000 },
                x_mm: 100,
                z_mm: 200,
                yaw_u16: 1234,
                radius_mm: 900,
                age_ticks: 9,
                windup_ticks: 30,
                damage: 0,
                enraged: false,
                is_palace: true,
                is_fortress: false,
                title_zh: "",
            });
            let w = sim.boss_ground_warning(i).unwrap();
            assert_eq!(w.shape, sim.boss_telegraphs[i].shape);
            assert_eq!((w.caster_idx, w.age_ticks, w.yaw_u16), (i as u32, 9, 1234));
        }
        let b = sim.wuxia_gauntlet.active_boss_mut().unwrap();
        let (_, max_x, _, _) = b.kind.arena_bounds_mm();
        b.x_mm = max_x - 20;
        b.yaw_u16 = 16_384;
        assert_eq!(
            sim.boss_ground_warning(MAX_BOSS_TELEGRAPHS).unwrap().x_mm,
            max_x
        );
        assert!(sim.boss_ground_warning(GROUND_WARNING_SLOTS).is_none());
        sim.wuxia_gauntlet.active_boss_mut().unwrap().stagger_ticks = 1;
        assert!(sim.legend_ground_warning().is_none());
        let b = sim.wuxia_gauntlet.active_boss_mut().unwrap();
        b.stagger_ticks = 0;
        b.deathblow_window_ticks = 1;
        assert!(sim.legend_ground_warning().is_none());
        let b = sim.wuxia_gauntlet.active_boss_mut().unwrap();
        b.deathblow_window_ticks = 0;
        b.hp = 0;
        assert!(sim.legend_ground_warning().is_none());
    }
}
