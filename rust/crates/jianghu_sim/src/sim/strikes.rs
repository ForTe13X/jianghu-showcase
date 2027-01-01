use super::*;

fn release(delivery: DeliveryKind, feet: i32, indoors: bool) -> SimWorld {
    let mut sim = SimWorld::new(42, 128, 32, &Default::default());
    sim.set_combat_physics_v2_enabled(true);
    let i = sim
        .deck
        .skills
        .iter()
        .position(|x| x.delivery == delivery)
        .unwrap();
    let slot = sim.deck.active_index();
    sim.deck.skills.swap(slot, i);
    sim.player.qi_x10 = sim.deck.skills[slot].qi_cost * 10;
    sim.player.elevation_mm = feet;
    sim.player.is_indoors = indoors;
    sim.try_release_active_offering(0);
    assert_eq!(sim.skill_casts_total, 1);
    sim
}

#[test]
fn scholar_queues_a_single_guqin_wave_and_observes_the_cooldown() {
    let mut sim = SimWorld::new(42, 128, 32, &Default::default());
    sim.apply_companion_action(30);
    sim.vfx_queue.clear();
    let cast = sim.companion_squad.combos_executed_total;
    sim.apply_companion_action(21);
    sim.apply_companion_action(21);
    assert_eq!(sim.companion_squad.combos_executed_total, cast + 1);
    assert_eq!(sim.vfx_queue.len(), 1);
    assert_eq!(sim.vfx_queue[0].kind, SimVfxKind::GuqinResonance);
    assert_eq!(
        sim.companion_squad.members[1].active_combo_ticks,
        crate::companion_squad::COMBO_GESTURE_TICKS
    );
}

#[test]
fn hand_and_ground_effects_respect_the_cast_height() {
    for (delivery, kind, lift) in [
        (DeliveryKind::BladeArc, SimVfxKind::BladeArcWave, 1050),
        (DeliveryKind::Whirlwind, SimVfxKind::WhirlwindVortex, 950),
        (DeliveryKind::FireMeteor, SimVfxKind::FireMeteorLotus, 120),
        (DeliveryKind::ThunderPillar, SimVfxKind::ThunderSkyBolt, 80),
    ] {
        let sim = release(delivery, 3100, true);
        let cue = sim.vfx_queue.iter().find(|q| q.kind == kind).unwrap();
        assert_eq!(cue.y_mm, 3100 + lift);
        assert!(sim.combat_vfx_events().iter().any(|e| e.cast == Some(kind)));
    }
    let sim = release(DeliveryKind::FireMeteor, 1850, false);
    let cue = sim
        .vfx_queue
        .iter()
        .find(|q| q.kind == SimVfxKind::FireMeteorLotus)
        .unwrap();
    let floor = sim.scene.terrain_height_at(cue.x_mm, cue.z_mm, 1850).0;
    assert_eq!(cue.y_mm, floor + 120);
}

#[test]
fn charged_hits_and_popups_stay_on_the_target_storey() {
    let mut sim = SimWorld::new(42, 128, 32, &Default::default());
    sim.set_combat_physics_v2_enabled(true);
    sim.player.elevation_mm = 250;
    for (axis, kind, height, offset) in [
        (ElemAxis::Fire, SimVfxKind::MeltReactionBurst, 4050, 980),
        (ElemAxis::Xuan, SimVfxKind::SuperconductChain, -2730, 1080),
    ] {
        sim.agents.elevation_mm[0] = height;
        sim.agents.hp[0] = 500;
        sim.agents.chill_ticks[0] = 60;
        sim.vfx_queue.clear();
        sim.damage_agent(0, 10, 0, 0, 0, 0, 0, false, axis);
        let at = |kind| sim.vfx_queue.iter().find(|q| q.kind == kind).unwrap().y_mm;
        assert_eq!(at(kind), height + offset);
        assert_eq!(at(SimVfxKind::HitSpark), height + 1080);
        assert_eq!(sim.damage_popups.last().unwrap().y_mm, height + 1960);
        assert_eq!(
            sim.combat_vfx_events().last().unwrap().pos_mm[1],
            height + 1150
        );
    }
}

#[test]
fn an_independent_field_pulse_does_not_reuse_the_original_cast() {
    let mut sim = release(DeliveryKind::FireMeteor, 0, false);
    assert!(
        sim.combat_vfx_events()
            .iter()
            .any(|e| e.kind == CombatVfxEventKind::FireSpellArc
                && e.cast == Some(SimVfxKind::FireMeteorLotus))
    );
    let before = sim.combat_vfx_events().len();
    let interval = sim.skill_fields[0].pulse_interval;
    for _ in 0..interval {
        sim.step_skill_fields();
    }
    let after = &sim.combat_vfx_events()[before..];
    assert!(
        after
            .iter()
            .any(|e| e.kind == CombatVfxEventKind::FireSpellArc)
    );
    assert!(after.iter().all(|e| e.cast.is_none()));
}
