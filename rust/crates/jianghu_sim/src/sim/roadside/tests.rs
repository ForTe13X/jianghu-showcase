use crate::{SimVfxKind, SimWorld};
use jianghu_core::cultivation::MenpaiSkillId;

const COACH: [i32; 2] = [0, 106_500];

fn world() -> SimWorld {
    let mut sim = SimWorld::new(42, 128, 32, &Default::default());
    sim.set_combat_physics_v2_enabled(true);
    sim
}

fn escort(sim: &mut SimWorld) -> ([i32; 2], u32) {
    let net = &mut sim.empire_transit;
    let _ = net.execute_convoy_interaction(8, 2, 160, &mut sim.rng);
    let amb = net.active_ambush.as_ref().unwrap();
    sim.active_region = amb.region;
    let c = &net.convoys[usize::from(amb.convoy_id)];
    (
        [c.local_x_mm, c.local_z_mm],
        amb.bounty_wen + amb.gross_trade_wen - amb.tariff_wen,
    )
}

fn cast(sim: &mut SimWorld, [x, z]: [i32; 2]) {
    sim.player.x_mm = x;
    sim.player.z_mm = z;
    sim.menpai_cd_ticks = 0;
    assert!(sim.try_cast_menpai_skill(MenpaiSkillId::TianxiaWugou as u8));
}

fn project(sim: &mut SimWorld, [x, z]: [i32; 2]) {
    for kind in [
        SimVfxKind::FrostSpikeFan,
        SimVfxKind::BladeArcWave,
        SimVfxKind::FireMeteorLotus,
    ] {
        sim.emit_vfx(kind, x, 160, z, 0, 8_000, 2, true, [1.; 3], [2.; 3]);
    }
}

#[test]
fn enemy_effects_cannot_pay_for_rescuing_the_coach() {
    let mut sim = world();
    let before = sim.state_hash();
    let rng = sim.rng.all_states();
    let money = sim.hero_build.copper_wen;
    let combo = sim.player.combo_hits;
    let n = sim.vfx_queue.len();
    project(&mut sim, COACH);
    assert_eq!(sim.vfx_queue.len(), n + 3);
    assert_eq!(sim.hero_build.copper_wen, money);
    assert!(!sim.open_road.ambush_resolved);
    assert_eq!(sim.player.combo_hits, combo);
    assert_eq!(sim.state_hash(), before);
    assert_eq!(sim.rng.all_states(), rng);
}

#[test]
fn drawing_attacks_on_a_convoy_cannot_hit_raiders_or_collect_tariffs() {
    let mut sim = world();
    let (point, _) = escort(&mut sim);
    let hash = sim.empire_transit.state_hash();
    let money = sim.hero_build.copper_wen;
    project(&mut sim, point);
    assert_eq!(sim.hero_build.copper_wen, money);
    assert_eq!(sim.empire_transit.state_hash(), hash);
    assert_eq!(sim.empire_transit.live_ambushes_cleared, 0);
    assert!(sim.empire_transit.active_ambush.is_some());
}

#[test]
fn the_authorized_strike_pays_for_the_coach_once() {
    let mut sim = world();
    let money = sim.hero_build.copper_wen;
    let rations = sim.open_road.survival.dry_rations;
    let kills = sim.player.kills;
    for _ in 0..3 {
        cast(&mut sim, COACH);
        sim.vfx_queue.clear();
    }
    assert!(sim.open_road.ambush_resolved);
    assert_eq!(sim.player.kills, kills + 3);
    assert_eq!(sim.hero_build.copper_wen, money + 240);
    assert_eq!(sim.open_road.survival.dry_rations, rations + 1);
}

#[test]
fn an_escort_strike_collects_one_bounty_and_one_net_trade() {
    let mut sim = world();
    let (point, award) = escort(&mut sim);
    let money = sim.hero_build.copper_wen;
    for _ in 0..3 {
        cast(&mut sim, point);
        sim.vfx_queue.clear();
    }
    assert_eq!(sim.empire_transit.live_ambushes_cleared, 1);
    assert!(sim.empire_transit.active_ambush.is_none());
    assert_eq!(sim.empire_transit.escorts_completed, 1);
    assert_eq!(
        sim.empire_transit.total_tariffs_collected_wen * 10,
        sim.empire_transit.total_gross_trade_wen
    );
    assert_eq!(sim.hero_build.copper_wen, money + award);
}

#[test]
fn a_world_load_cannot_reopen_a_paid_coach_rescue() {
    let mut sim = world();
    let before = sim.hero_build.copper_wen;
    for _ in 0..3 {
        cast(&mut sim, COACH);
    }
    assert_eq!(sim.hero_build.copper_wen, before + 240);
    let rations = sim.open_road.survival.dry_rations;
    let bytes = sim.export_world_save_v2().to_json_pretty().unwrap();
    let saved = jianghu_core::SaveSnapshot::from_json(&bytes).unwrap();
    let mut other = world();
    for _ in 0..2 {
        other.apply_world_save_v2(&saved).unwrap();
        assert_eq!(other.rng.all_states(), sim.rng.all_states());
        for _ in 0..3 {
            cast(&mut other, COACH);
        }
        assert_eq!(other.hero_build.copper_wen, before + 240);
        assert_eq!(other.open_road.survival.dry_rations, rations);
        assert!(other.open_road.ambush_resolved);
        assert!(other.open_road.pois[8].rumored);
        assert_eq!(
            other.open_road.coaches[2].state,
            crate::open_road::CoachState::Rescued
        );
        assert!(
            other
                .open_road
                .nearest_hostile_highwayman(COACH[0], COACH[1], 9000)
                .is_none()
        );
    }
}

#[test]
fn a_paid_escort_is_counted_once_after_import_without_respawning_raiders() {
    let mut sim = world();
    let (point, award) = escort(&mut sim);
    let before = sim.hero_build.copper_wen;
    for _ in 0..3 {
        cast(&mut sim, point);
    }
    let bytes = sim.export_world_save_v2().to_json_pretty().unwrap();
    let saved = jianghu_core::SaveSnapshot::from_json(&bytes).unwrap();
    let mut other = world();
    for _ in 0..2 {
        other.apply_world_save_v2(&saved).unwrap();
        assert_eq!(other.hero_build.copper_wen, before + award);
        assert_eq!(other.empire_transit.live_ambushes_cleared, 1);
        assert_eq!(other.empire_transit.escorts_completed, 1);
        assert_eq!(
            other.empire_transit.escort_rewards_wen,
            sim.empire_transit.escort_rewards_wen
        );
        assert_eq!(
            other.empire_transit.arbitrage_profit_wen,
            sim.empire_transit.arbitrage_profit_wen
        );
        assert!(other.empire_transit.active_ambush.is_none());
        assert!(!other.open_road.ambush_resolved);
    }
}

#[test]
fn untouched_v2_worlds_omit_the_road_record_and_keep_the_rescue_available() {
    let mut sim = world();
    let bytes = sim.export_world_save_v2().to_json_pretty().unwrap();
    assert!(!bytes.contains("road_combat"));
    for _ in 0..3 {
        cast(&mut sim, COACH);
    }
    assert!(sim.open_road.ambush_resolved);
    let original = jianghu_core::SaveSnapshot::from_json(&bytes).unwrap();
    sim.apply_world_save_v2(&original).unwrap();
    assert!(!sim.open_road.ambush_resolved);

    // The diagnostic hash describes the live scene, including unsaved
    // state. Compare it to a separate import, and every saved field to
    // the original slot. A new game and an import have different resets.
    let mut fresh = world();
    fresh.apply_world_save_v2(&original).unwrap();
    assert_eq!(sim.state_hash(), fresh.state_hash());
    let mut expected = original;
    expected.world_v2.as_mut().unwrap().world_state_hash_hex = fresh.state_hash().to_string();
    let restored = sim.export_world_save_v2().to_json_pretty().unwrap();
    assert_eq!(restored, expected.to_json_pretty().unwrap());
    assert_eq!(
        restored,
        fresh.export_world_save_v2().to_json_pretty().unwrap()
    );
    assert!(!restored.contains("road_combat"));
}

#[test]
fn inconsistent_road_counts_and_supplies_are_rejected_before_replacing_the_world() {
    let mut sim = world();
    for _ in 0..3 {
        cast(&mut sim, COACH);
    }
    let original = sim.export_world_save_v2();
    let loads = sim.world_loads();
    let hash = sim.state_hash();
    for (rescued, food, wins) in [(true, 7, 0), (true, 4, 1), (false, 4, 0)] {
        let mut invalid = original.clone();
        let record = invalid
            .world_v2
            .as_mut()
            .unwrap()
            .raids
            .road_combat
            .as_mut()
            .unwrap();
        record.dry_rations = food;
        record.live_ambushes_cleared = wins;
        record.coach_rescued = rescued;
        assert!(sim.apply_world_save_v2(&invalid).is_err());
        assert_eq!(sim.world_loads(), loads);
        assert_eq!(sim.state_hash(), hash);
        assert_eq!(sim.export_world_save_v2(), original);
    }
    // The same horses, hostile HP and coin count cannot mask a different
    // rescue receipt or rations balance in the simulation digest.
    sim.open_road.survival.dry_rations -= 1;
    assert_ne!(sim.state_hash(), hash);
    sim.open_road.survival.dry_rations += 1;
    sim.open_road.ambush_resolved = false;
    assert_ne!(sim.state_hash(), hash);
    sim.open_road.ambush_resolved = true;
    assert_eq!(sim.state_hash(), hash);
}
