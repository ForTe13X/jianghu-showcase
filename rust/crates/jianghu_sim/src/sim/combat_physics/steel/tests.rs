use super::*;

fn weapon_at(x: i32, z: i32) -> Steel {
    let body = RigidBody6D {
        pos_mm: [x, 500, z],
        ..Default::default()
    };
    Steel::pose(&body, WeaponPhysicsProfile::for_weapon(WeaponClass::Jian))
}

#[test]
fn signed_head_on_contacts_stay_inside_the_friction_cone() {
    for sign in [-1, 1] {
        let n = [sign * Q16_ONE, 0, 0];
        assert_eq!(
            classify([10_000, 3_500, 0], n, 10_000),
            ParryOutcomeKind::ParryBind
        );
        assert_eq!(
            classify([10_000, 3_501, 0], n, 10_000),
            ParryOutcomeKind::ParrySlide
        );
        assert_eq!(
            classify([10_000, 6_000, 0], n, 11_500),
            ParryOutcomeKind::CleanDeflect
        );
    }
}

#[test]
fn closest_points_retain_fractional_millimetres() {
    // The point projects to (0.5, 0.5, 0) on the diagonal.
    let point = [0, 1, 0];
    let o = overlap(([0; 3], [1000, 1000, 0]), (point, point), 1).unwrap();
    assert_eq!(o.depth_um, 293);
    assert!(o.normal_q16[0] > 0 && o.normal_q16[1] < 0);
    assert!(overlap(([0; 3], [0, 100, 0]), ([3, 4, 4], [3, 10, 4]), 5).is_none());
}

#[test]
fn parallel_and_crossed_centerlines_use_a_separating_direction() {
    for b in [
        ([0, -10, 0], [0, 10, 0]),
        ([0, 10, 0], [0, -10, 0]),
        ([-10, 0, 0], [10, 0, 0]),
    ] {
        let a = ([0, -100, 0], [0, 100, 0]);
        let o = overlap(a, b, 40).unwrap();
        assert_eq!(o.depth_um, 40_000);
        let push = o.correction();
        let moved = (vec_add(a.0, push), vec_add(a.1, push));
        assert!(overlap(moved, b, 40).is_none());
    }
}

#[test]
fn crossguard_uses_the_other_blades_radius_and_the_grip_for_leverage() {
    let a = weapon_at(0, 0);
    let mut b = weapon_at(90, 41);
    b.radii[0] = 28;
    b.edges[1] = ([90, 500, 41], [90, 500, 41]);
    let (hit, _) = a.first_hit(a, b, b).unwrap();
    assert_eq!(hit.s_a_bps, 0);
    assert_eq!(hit.penetration_um, 3_000);
    let (swapped, _) = b.first_hit(b, a, a).unwrap();
    assert_eq!(swapped.s_b_bps, 0);
    assert_eq!(swapped.penetration_um, 3_000);
}

fn resolve(positions: &[[i32; 3]], previous: &[[i32; 3]]) -> CombatPhysicsV2State {
    let mut state = CombatPhysicsV2State::new();
    state.snapshot.enabled = true;
    state.snapshot.active_duelist_count = positions.len() as u8;
    let mut target = [DuelistTargetPose::default(); MAX_ACTIVE_DUELISTS];
    for (d, (pos, old)) in positions.iter().zip(previous).enumerate() {
        target[d].weapon = WeaponClass::Jian;
        target[d].force_snap = false;
        target[d].agent_idx = d as i32 - 1;
        state.snapshot.duelists[d].agent_idx = target[d].agent_idx;
        state.snapshot.duelists[d].active = true;
        let body = &mut state.bodies[d * BODIES_PER_DUELIST + BODY_WEAPON];
        body.pos_mm = *old;
        let [blade, guard] =
            Steel::pose(body, WeaponPhysicsProfile::for_weapon(target[d].weapon)).edges;
        let prior = &mut state.snapshot.duelists[d];
        (prior.blade_hilt_mm, prior.blade_tip_mm) = blade;
        (prior.crossguard_l_mm, prior.crossguard_r_mm) = guard;
        body.pos_mm = *pos;
    }
    state.steel_contacts(
        &target[..positions.len()],
        &[Motion::Continue; MAX_ACTIVE_DUELISTS][..positions.len()],
    );
    state
}

#[test]
fn an_early_graze_does_not_certify_the_final_pose() {
    let pos = [[0, 500, 0], [0, 500, 0]];
    let old = [[0, 500, 0], [0, 500, 40]];
    let state = resolve(&pos, &old);
    let a = &state.bodies[BODY_WEAPON];
    let b = &state.bodies[BODIES_PER_DUELIST + BODY_WEAPON];
    let gap = vec_sub(a.pos_mm, b.pos_mm);
    assert!(gap[0] * gap[0] + gap[2] * gap[2] >= 40 * 40);
    assert_eq!(state.snapshot.blade_penetration_um, 0);
    assert_eq!(state.snapshot.bind_events_total, 1);
}

#[test]
fn a_bind_only_deflects_its_participant_even_in_a_crowd() {
    let poses = [
        [0, 500, 0],
        [0, 500, 34],
        [0, 500, -34],
        [0, 550, 30],
        [0, 600, -25],
        [0, 550, -33],
        [2000, 500, 0],
    ];
    let state = resolve(&poses, &poses);
    let snap = &state.snapshot;
    assert_eq!(snap.bind_events_total, 5);
    assert!((0..5).all(|id| snap.deflects_agent(id)));
    assert!(!snap.deflects_agent(5));
    assert!(!snap.deflects_agent(6));
    let p = WeaponPhysicsProfile::for_weapon(WeaponClass::Jian);
    let hero = Steel::pose(&state.bodies[BODY_WEAPON], p);
    for i in 1..poses.len() {
        let other = Steel::pose(&state.bodies[i * BODIES_PER_DUELIST + BODY_WEAPON], p);
        assert_eq!(hero.residual_um(other), 0);
    }
}

#[test]
fn parallel_blades_can_pass_between_samples_without_a_sign_change() {
    // During a 25 m/s sweep neither end of the first quarter intersects.
    for drift in [0, 1_800_000, -1_800_000] {
        let edge = |x| ([x + drift, 500, 0], [x + drift, 1550, 0]);
        let (a, b) = edge(-52);
        let (c, d) = edge(365);
        let (e, f) = edge(0);
        let hit = swept_segment_ccd_4x(a, b, c, d, e, f, e, f, 32).unwrap();
        // Centerline separation reaches 32 mm at 20/417 of this step.
        let first = 20 * Q16_ONE / 417;
        assert!(hit.toi_q16 >= first && hit.toi_q16 <= first + 16);
        assert!(hit.penetration_um <= 103);
        assert!(hit.normal_q16[0] < 0);
        let swap = swept_segment_ccd_4x(e, f, e, f, b, a, d, c, 32).unwrap();
        assert_eq!(hit.toi_q16, swap.toi_q16);
        assert_eq!(hit.normal_q16, swap.normal_q16.map(|x| -x));
    }
}

#[test]
fn crossing_the_plane_outside_finite_steel_is_not_a_bind() {
    // Infinite lines cross in the first quarter, but the ends stay 50 mm apart.
    let run = |x| {
        swept_segment_ccd_4x(
            [x, -100, -52],
            [x + 300, -100, -52],
            [x, -100, 365],
            [x + 300, -100, 365],
            [0, -200, 0],
            [0, 200, 0],
            [0, -200, 0],
            [0, 200, 0],
            32,
        )
    };
    assert!(run(50).is_none());
    assert!(run(30).is_some());
    assert!(run(-150).is_some());
}

#[test]
fn a_closing_tip_can_touch_only_at_the_last_sample() {
    let a = [40, 0, 0];
    let p = [0, 0, 0];
    let arrival =
        swept_segment_ccd_4x([140, 0, 0], [240, 0, 0], a, [140, 0, 0], p, p, p, p, 40).unwrap();
    assert_eq!(arrival.toi_q16, Q16_ONE);
    assert_eq!(arrival.penetration_um, 0);
    assert_eq!(arrival.s_a_bps, 0);
    let rest = swept_segment_ccd_4x(a, a, a, a, p, p, p, p, 40).unwrap();
    assert_eq!(rest.toi_q16, 0);
}

#[test]
fn tangent_at_an_unrepresentable_grip_fraction_still_counts() {
    let blade = |x| ([x, 198, 0], [x, 1248, 0]);
    let other = ([0, 0, 0], [0, 1050, 0]);
    let (a, b) = blade(-43);
    let (c, d) = blade(374);
    let hit = swept_segment_ccd_4x(a, b, c, d, other.0, other.1, other.0, other.1, 43).unwrap();
    assert_eq!(hit.toi_q16, 0);
    assert_eq!(hit.penetration_um, 0);
    let (a, b) = blade(-44);
    assert!(swept_segment_ccd_4x(a, b, a, b, other.0, other.1, other.0, other.1, 43).is_none());
}

#[test]
fn grazing_in_the_last_quarter_has_an_exact_first_clock_in_both_directions() {
    // The blade reaches the last 1 mm of the 42 mm cylinder before
    // leaving it again. Neither quarter boundary is in contact.
    let start = ([-407, -110, 41], [-407, 940, 41]);
    let end = ([10, -110, 41], [10, 940, 41]);
    let other = ([0, 0, 0], [0, 1050, 0]);
    let answer = (0_i64..=4096)
        .find(|t| (417 * t - 407 * 4096).pow(2) <= (42 * 42 - 41 * 41) * 4096 * 4096)
        .unwrap() as i32
        * 16;
    for (a, b) in [(start, end), ((start.1, start.0), (end.1, end.0))] {
        let hit = swept_segment_ccd_4x(a.0, a.1, b.0, b.1, other.0, other.1, other.0, other.1, 42)
            .unwrap();
        assert_eq!(hit.toi_q16, answer);
    }
}

// Exercise the public step including roster alignment, prediction and publication.
fn standing(id: i32, x: i32, y: i32, z: i32) -> DuelistTargetPose {
    DuelistTargetPose {
        agent_idx: id,
        root_pos_mm: [x, 0, z],
        torso_pos_mm: [x, 1020, z],
        arm_pos_mm: [x, y, z],
        weapon_pos_mm: [x, y, z],
        ..Default::default()
    }
}

fn step(st: &mut CombatPhysicsV2State, poses: &[DuelistTargetPose], parallel: bool) {
    let mut a = [DuelistTargetPose::default(); MAX_ACTIVE_DUELISTS];
    a[..poses.len()].copy_from_slice(poses);
    st.step_duelists_avbd(st.snapshot.tick + 1, poses.len(), &a, parallel, parallel);
}

fn fresh(poses: &[DuelistTargetPose]) -> CombatPhysicsV2State {
    let mut st = CombatPhysicsV2State::new();
    st.snapshot.enabled = true;
    let mut first = poses.to_vec();
    for x in &mut first {
        x.force_snap = true;
    }
    step(&mut st, &first, false);
    st
}

#[test]
fn swapped_spear_cannot_strike_with_yesterdays_sword_hilt() {
    let hero = standing(-1, 0, 1000, 0);
    let foe = standing(19, 0, 2400, 0);
    let mut st = fresh(&[hero, foe]);
    st.snapshot.duelists[0].wall_clank_stun_ticks = 6;
    st.snapshot.duelists[0].swing_entry_tick_skip = 8;
    let new = DuelistTargetPose {
        weapon: WeaponClass::Qiang,
        root_vel_mm_s: [-100, 0, 25],
        ..standing(-1, 650, 1000, 0)
    };
    step(&mut st, &[new, foe], false);
    let actual = st.snapshot.duelists[0];
    assert!(!st.snapshot.bind_active);
    assert_eq!(actual.blade_hilt_mm, new.weapon_pos_mm);
    assert_eq!(actual.blade_vel_tip_mm_s, new.root_vel_mm_s);
    assert_eq!(actual.wall_clank_stun_ticks, 5);
    assert_eq!(actual.swing_entry_tick_skip, 0);
}

#[test]
fn crossing_the_map_starts_a_new_pose_even_without_a_cut_hint() {
    let old = standing(-1, -1_680_000_000, 1000, -1_680_000_000);
    let new = standing(-1, 1_680_000_000, 1000, 1_680_000_000);
    let mut st = fresh(&[old]);
    assert_eq!(st.snapshot.duelists[0].blade_vel_tip_mm_s, [0; 3]);
    st.snapshot.duelists[0].recoil_dir_q16 = [Q16_ONE, 0, 0];
    st.snapshot.duelists[0].swing_entry_tick_skip = 5;
    step(&mut st, &[new], false);
    let h = st.snapshot.duelists[0];
    assert_eq!(h.blade_hilt_mm, new.weapon_pos_mm);
    assert_eq!(h.blade_vel_tip_mm_s, [0; 3]);
    assert_eq!(h.recoil_dir_q16, [0; 3]);
    assert_eq!(h.swing_entry_tick_skip, 0);
}

#[test]
fn an_entrant_has_no_sweep_but_still_clears_the_other_blade() {
    let mut st = fresh(&[standing(-1, 0, 1000, 0), standing(44, 0, 1000, 0)]);
    let weapons = |st: &CombatPhysicsV2State| {
        std::array::from_fn::<_, 2, _>(|i| {
            let d = &st.snapshot.duelists[i];
            Steel {
                edges: [
                    (d.blade_hilt_mm, d.blade_tip_mm),
                    (d.crossguard_l_mm, d.crossguard_r_mm),
                ],
                radii: [20, 16],
            }
        })
    };
    let [a, b] = weapons(&st);
    assert_eq!(a.residual_um(b), 0);
    assert_eq!(st.snapshot.bind_events_total, 0);
    assert_eq!(st.snapshot.blade_penetration_um, 0);
    let near = standing(71, -500, 1000, 0);
    step(&mut st, &[standing(-1, 0, 1000, 0), near], false);
    assert_eq!(st.snapshot.duelists[1].blade_hilt_mm, near.weapon_pos_mm);
    assert!(!st.snapshot.bind_active);
}

#[test]
fn distance_rank_and_boss_arrival_preserve_the_fighter() {
    let hero = standing(-1, 0, 1000, 0);
    let a = standing(8, 1200, 1200, 45);
    let b = standing(13, 1800, 1200, 45);
    let c = standing(51, 3400, 1200, 45);
    let mut st = fresh(&[hero, a, b, c]);
    st.snapshot.duelists[1].wall_clank_stun_ticks = 7;
    st.snapshot.duelists[1].in_ragdoll = true;
    let mut ordered = st.clone();
    let b = standing(13, 1540, 1200, 100);
    let a = standing(8, 1590, 1200, 150);
    step(&mut ordered, &[hero, a, b, c], false);
    let boss = standing(-2, -4400, 1300, 0);
    step(&mut st, &[hero, boss, c, b, a], true);
    assert_eq!(st.snapshot.duelists[1].agent_idx, -2);
    assert!(!st.snapshot.duelists[1].in_ragdoll);
    for (d, i) in [(4, 1), (3, 2), (2, 3)] {
        let x = &st.snapshot.duelists[d];
        let y = &ordered.snapshot.duelists[i];
        assert_eq!(x.agent_idx, y.agent_idx);
        assert_eq!(x.in_ragdoll, y.in_ragdoll);
        assert_eq!(x.wall_clank_stun_ticks, y.wall_clank_stun_ticks);
        assert_eq!(x.blade_hilt_mm, y.blade_hilt_mm);
        assert_eq!(x.blade_vel_tip_mm_s, y.blade_vel_tip_mm_s);
        assert_eq!(x.blade_quat_q30, y.blade_quat_q30);
    }
    step(&mut ordered, &[hero, a, b, c], false);
    step(&mut st, &[hero, a, b, c], true);
    assert_eq!(st.snapshot.duelists[1].wall_clank_stun_ticks, 5);
    assert_eq!(
        st.snapshot.duelists[1].blade_hilt_mm,
        ordered.snapshot.duelists[1].blade_hilt_mm
    );
}

#[test]
fn trapped_blade_and_crossguard_clear_together_without_fabricating_motion() {
    // A fresh pair in which pushing the guard out of the blade brings
    // the blade back into the other guard. Four local passes left 5.66 mm.
    let a = Steel {
        edges: [
            ([0, 0, 0], [295, 375, -53]),
            ([56, -51, -49], [-56, 51, 49]),
        ],
        radii: [24, 16],
    };
    let b = Steel {
        edges: [
            ([174, 308, -91], [-559, -561, 452]),
            ([276, 228, -81], [72, 388, -101]),
        ],
        radii: [28, 16],
    };
    assert!(a.residual_um(b) > 0);
    for offset in [[0, 0, 0], [94_000, 8_000, -89_000]] {
        let mut now = [a, b];
        for item in &mut now {
            item.translate(offset);
        }
        let start = now;
        let mut hits = [None; 2];
        separate_weapons(&mut now, &mut hits, |_| false);
        assert!(hits.iter().all(Option::is_none));
        assert_eq!(now[0].edges, start[0].edges);
        assert_eq!(now[0].residual_um(now[1]), 0);
        let movement = vec_sub(now[1].edges[0].0, start[1].edges[0].0);
        assert!(vec_dot_i64(movement, movement) < 180 * 180);
        let settled = now[1].edges;
        for ((x, y), (a, b)) in settled.into_iter().zip(start[1].edges) {
            assert_eq!(vec_sub(x, a), movement);
            assert_eq!(vec_sub(y, b), movement);
        }
        separate_weapons(&mut now, &mut hits, |_| false);
        assert_eq!(now[1].edges, settled);
    }
}

fn pose_line(w: WeaponClass, guard: GuardStanceV2, phase: u16, facing: i32) -> DuelistTargetPose {
    build_duelist_target_pose(
        -1,
        w,
        guard,
        CompoundTechniqueKind::for_weapon(w),
        [0; 3],
        [0; 3],
        facing,
        phase,
        8200,
        0,
        true,
    )
}

#[test]
fn a_cross_cut_passes_in_front_of_the_ribs_in_every_stance() {
    for k in 0..6 {
        let weapon = WeaponClass::from_u8(k);
        for h in [0, 473, 1_571, 2_865, 3_142, 4_712, 5_733] {
            let c = i64::from(cos_mrad_bps(h));
            let s = i64::from(sin_mrad_bps(h));
            let ahead = |[x, _, z]: [i32; 3]| (i64::from(x) * s + i64::from(z) * c) / 10_000;
            for phase in (0..=10_000).step_by(250) {
                let pose = pose_line(weapon, GuardStanceV2::ZwerchhauCrossCut, phase, h);
                let ray = quat_rotate_vec(pose.weapon_quat_q30, [0, 1000, 0]);
                let reach = ahead(ray);
                assert!(
                    reach > 0,
                    "{weapon:?} facing {h} phase {phase} forward {reach}"
                );
                let tip = vec_add(pose.weapon_pos_mm, ray);
                assert!(ahead(tip) > 310, "{weapon:?} {phase} {h}");
            }
        }
    }
}

#[test]
fn twisting_a_short_blade_cannot_spin_the_tip_around_the_hero() {
    // The shear and fan add different wrist rotations. Their authored
    // pitch and yaw tracks are identical through a cross cut.
    for p in (0..=10_000).step_by(200) {
        let pair = [WeaponClass::Shuangbi, WeaponClass::Tieshan]
            .map(|w| pose_line(w, GuardStanceV2::ZwerchhauCrossCut, p, 1234));
        let [a, b] = pair.map(|t| quat_rotate_vec(t.weapon_quat_q30, [0, 1000, 0]));
        assert!(
            a.into_iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 1),
            "phase {p} {a:?} {b:?}"
        );
        if p == 0 {
            let [a, b] = pair.map(|t| quat_rotate_vec(t.weapon_quat_q30, [1000, 0, 0]));
            assert!(a.into_iter().zip(b).any(|(x, y)| x.abs_diff(y) > 200));
        }
    }
}

#[test]
fn the_long_weapons_leave_both_hand_stations_in_reach() {
    for weapon in [WeaponClass::Dadao, WeaponClass::Qiang, WeaponClass::Tiegon] {
        let stations = WeaponPhysicsProfile::for_weapon(weapon).grip_stations();
        for kind in 0..10 {
            let guard = GuardStanceV2::from_u8(kind);
            for phase in (0..=10_000).step_by(200) {
                let pose = pose_line(weapon, guard, phase, 0);
                let point = |s| {
                    vec_add(
                        pose.weapon_pos_mm,
                        quat_rotate_vec(pose.weapon_quat_q30, [0, s, 0]),
                    )
                };
                assert_eq!(point(stations.primary_mm), pose.arm_pos_mm);
                let span = vec_sub(point(stations.support_mm), pose.arm_pos_mm);
                let expected = (stations.primary_mm - stations.support_mm).abs();
                assert!(
                    (vec_dot_i64(span, span) - i64::from(expected).pow(2)).abs()
                        < i64::from(expected) * 6
                );
                for (x, station) in [(-212, stations.primary_mm), (212, stations.support_mm)] {
                    let grip = point(station);
                    let delta = vec_sub(grip, [x, 1340, 23]);
                    assert!(
                        grip[2] > 0 && vec_dot_i64(delta, delta) < 600 * 600,
                        "{weapon:?} {guard:?} {phase} {station} {grip:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn moving_the_blade_to_another_heading_preserves_the_hand_and_tip() {
    for k in 0..6 {
        let weapon = WeaponClass::from_u8(k);
        for kind in 0..10 {
            let sample = |heading| {
                let p = pose_line(weapon, GuardStanceV2::from_u8(kind), 6300, heading);
                let tip = quat_rotate_vec(
                    p.weapon_quat_q30,
                    [0, WeaponPhysicsProfile::for_weapon(weapon).blade_len_mm, 0],
                );
                [p.arm_pos_mm, p.weapon_pos_mm, vec_add(p.weapon_pos_mm, tip)]
            };
            let a = sample(0);
            let b = sample(1571);
            for ([x, y, z], r) in a.into_iter().zip(b) {
                assert!(
                    [z, y, -x]
                        .into_iter()
                        .zip(r)
                        .all(|(i, j)| i.abs_diff(j) <= 8),
                    "{weapon:?} {kind} {x} {y} {z} {r:?}"
                );
            }
        }
    }
}

#[test]
fn a_whirlwind_turns_the_weapon_once_and_recovers_the_travel_heading() {
    let mut sim = SimWorld::new(42, 128, 32, &jianghu_core::ContentRegistry::default());
    sim.set_combat_physics_v2_enabled(true);
    sim.agents.tier0_count = 0;
    sim.player.last_delivery = DeliveryKind::Whirlwind;
    sim.player.action_total = 40;
    for heading in [0, 16_384, 51_305, 65_535] {
        sim.player.yaw_u16 = heading;
        for elapsed in 0..=40 {
            sim.player.action_ticks = 40 - elapsed;
            let cmd = sim.take_hero_command(&PlayerIntent::default());
            sim.step_combat_physics_v2_tick(cmd, None);
            let actual = sim.combat_physics_snapshot().duelists[0].facing_yaw_mrad;
            let turn = ((u32::from(elapsed) * 65536) / 40) as u16;
            assert_eq!(sim.combat_turn_u16(), turn);
            let pose = 16_384u16.wrapping_sub(heading).wrapping_add(turn);
            assert_eq!(
                actual,
                u16_to_mrad(pose),
                "heading {heading} step {elapsed}"
            );
            assert_eq!(sim.player.yaw_u16, heading);
        }
    }
}

#[test]
fn a_free_crosscut_or_interrupted_spin_cannot_keep_turning() {
    let mut sim = SimWorld::new(42, 128, 32, &jianghu_core::ContentRegistry::default());
    sim.set_combat_physics_v2_enabled(true);
    sim.player.action_total = 16;
    sim.player.action_ticks = 12;
    sim.player.last_delivery = DeliveryKind::MeridianDash;
    assert_eq!(sim.combat_turn_u16(), 0);
    sim.player.last_delivery = DeliveryKind::Whirlwind;
    assert_eq!(sim.combat_turn_u16(), 16_384);
    sim.player.action_ticks = 0;
    assert_eq!(sim.combat_turn_u16(), 0);
    sim.player.action_ticks = 20;
    assert_eq!(sim.combat_turn_u16(), 0);
    sim.player.action_ticks = 8;
    sim.set_combat_physics_v2_enabled(false);
    assert_eq!(sim.combat_turn_u16(), 0);
}

#[test]
fn a_step_with_no_arm_motion_carries_the_entire_guard() {
    let mut st = fresh(&[standing(-1, 0, 1000, 0)]);
    let first = st.snapshot.duelists[0];
    let mut last = [0; 3];
    for [x, y, z] in [
        [677, -80, 50],
        [2180, 430, -255],
        [2180, 430, -255],
        [2180, 430, 1300],
        [2100, 0, 870],
        [2100, 0, 870],
    ] {
        let mut t = standing(-1, x, 1000 + y, z);
        let offset = [x, y, z];
        t.root_pos_mm = offset;
        t.torso_pos_mm[1] += y;
        step(&mut st, &[t], false);
        let now = st.snapshot.duelists[0];
        assert_eq!(now.blade_hilt_mm, vec_add(first.blade_hilt_mm, offset));
        assert_eq!(now.blade_tip_mm, vec_add(first.blade_tip_mm, offset));
        assert_eq!(
            now.sword_hand_pos_mm,
            vec_add(first.sword_hand_pos_mm, offset)
        );
        assert_eq!(
            now.blade_vel_tip_mm_s,
            vec_scale_div(vec_sub(offset, last), 60, 1)
        );
        last = offset;
    }
}

#[test]
fn a_tight_turn_after_a_dash_keeps_the_same_local_reach() {
    let mut moving = fresh(&[standing(-1, 0, 1000, 0)]);
    let mut still = moving.clone();
    for j in 1..=32 {
        let mut t = pose_line(
            WeaponClass::Jian,
            GuardStanceV2::Thrust,
            (j * 300) as u16,
            j * 147,
        );
        t.force_snap = false;
        let shift = [j * 480, j * 40, -j * 510];
        let mut carrier = t;
        carrier.root_pos_mm = shift;
        carrier.weapon_pos_mm = vec_add(t.weapon_pos_mm, shift);
        carrier.arm_pos_mm = vec_add(t.arm_pos_mm, shift);
        carrier.torso_pos_mm = vec_add(t.torso_pos_mm, shift);
        step(&mut moving, &[carrier], true);
        step(&mut still, &[t], false);
        let a = &moving.snapshot.duelists[0];
        let b = &still.snapshot.duelists[0];
        assert_eq!(a.blade_hilt_mm, vec_add(b.blade_hilt_mm, shift));
        assert_eq!(a.blade_tip_mm, vec_add(b.blade_tip_mm, shift));
        assert_eq!(a.sword_hand_pos_mm, vec_add(b.sword_hand_pos_mm, shift));
    }
}

#[test]
fn the_sweep_still_catches_a_pass_between_two_translated_poses() {
    let foe = standing(8, 0, 1000, 0);
    let mut st = fresh(&[standing(-1, -900, 1000, 0), foe]);
    step(&mut st, &[standing(-1, 900, 1000, 0), foe], false);
    assert_eq!(st.snapshot.bind_events_total, 1);
    assert!(st.snapshot.bind_active);
    assert!((1..Q16_ONE / 2).contains(&st.contacts[0].toi_q16));
    assert_eq!(st.snapshot.duelists[0].blade_hilt_mm, [900, 1000, 0]);
}

#[test]
fn holding_a_pose_sheds_the_approach_velocity_and_stops_without_buzz() {
    let mut hero = standing(-1, 0, 1000, 0);
    let mut st = fresh(&[hero]);
    hero.weapon_pos_mm = [-320, 1490, 385];
    for _ in 0..14 {
        step(&mut st, &[hero], false);
    }
    for _ in 0..8 {
        step(&mut st, &[hero], false);
        assert_eq!(st.snapshot.duelists[0].blade_hilt_mm, hero.weapon_pos_mm);
        assert_eq!(st.snapshot.duelists[0].blade_vel_tip_mm_s, [0; 3]);
    }
}

#[test]
fn displacement_rounds_towards_the_nearest_millimetre_on_both_paths() {
    let mut v = [0; MAX_LAYER_A_BODIES * 3];
    for first in (-55_000..=55_000i32).step_by(v.len()) {
        for (i, t) in v.iter_mut().enumerate() {
            *t = first + i as i32;
        }
        let mut scalar = [0; MAX_LAYER_A_BODIES * 3];
        let mut wide = scalar;
        integrate_bodies_48_q16(&mut scalar, &v, false);
        integrate_bodies_48_q16(&mut wide, &v, true);
        assert_eq!(scalar, wide);
        for (&x, &delta) in v.iter().zip(&scalar) {
            let magnitude = (x.abs() * DT_60HZ_Q16 + 32_768) / 65_536;
            assert_eq!(delta, magnitude * x.signum());
        }
    }
}

#[test]
fn a_turning_tip_and_a_moving_guard_use_their_contact_velocity() {
    let start = ([0, 0, 0], [0, 1000, 0]);
    let turned = ([0, 0, 0], [300, 900, 0]);
    assert_eq!(station_speed(start, turned, 0), [0; 3]);
    assert_eq!(station_speed(start, turned, 10_000), [18_000, -6000, 0]);
    assert_eq!(station_speed(start, turned, 2500), [4500, -1500, 0]);
    let mut initial = weapon_at(0, 0);
    let mut now = initial;
    initial.edges[1] = ([-120, 500, -80], [120, 500, 80]);
    now.edges[1] = ([-120, 500, 80], [120, 500, -80]);
    let mut other = weapon_at(100, 0);
    other.edges[1] = ([100, 500, 0], [100, 500, 0]);
    let (hit, v) = now.first_hit(initial, other, other).unwrap();
    assert_eq!(hit.s_a_bps, 0);
    assert!(v[2] < -4000);
    let (mirror, u) = other.first_hit(other, now, initial).unwrap();
    assert_eq!(mirror.s_b_bps, 0);
    assert_eq!(u, v.map(|k| -k));
}

#[test]
fn the_motion_digest_covers_future_predictions_only_for_active_fighters() {
    let mut state = fresh(&[standing(-1, 0, 1000, 0)]);
    let start = state.state_hash();
    state.bodies[BODIES_PER_DUELIST + BODY_WEAPON].relative_mm_s = [6000; 3];
    assert_eq!(state.state_hash(), start);
    state.bodies[BODY_WEAPON].relative_mm_s = [6000; 3];
    assert_ne!(state.state_hash(), start);
}

fn quiet_arena(tick: u64) -> SimWorld {
    let mut sim = SimWorld::new(42, 128, 32, &jianghu_core::ContentRegistry::default());
    sim.set_combat_physics_v2_enabled(true);
    sim.agents.tier0_count = 0;
    sim.hero_build.weapon_class = WeaponClass::Shuangbi;
    sim.tick = tick;
    sim
}

fn flow(sim: &mut SimWorld, intent: PlayerIntent) -> DuelistCombatSnapshot {
    let cmd = sim.take_hero_command(&intent);
    sim.step_combat_physics_v2_tick(cmd, None);
    sim.tick += 1;
    sim.combat_physics_snapshot().duelists[0]
}

fn strike() -> PlayerIntent {
    PlayerIntent {
        freeform_compound_strike: Some(1),
        ..Default::default()
    }
}

#[test]
fn a_single_press_swings_the_same_way_at_any_time_of_day() {
    let sample = |at: u64| {
        let mut sim = quiet_arena(at);
        let mut result = Vec::new();
        for elapsed in 0..28 {
            let input = if elapsed == 0 {
                strike()
            } else {
                PlayerIntent::default()
            };
            let d = flow(&mut sim, input);
            result.push((
                d.attack_phase_bps,
                d.blade_hilt_mm,
                d.blade_tip_mm,
                d.guard_stance,
            ));
        }
        result
    };
    let early = sample(0);
    let late = sample(17);
    for (i, pair) in early.iter().zip(late).enumerate() {
        assert_eq!(pair.0, &pair.1, "elapsed step {i}");
    }
    assert!(early[..14].windows(2).all(|w| w[0].0 < w[1].0));
    assert_eq!(early[13].0, 10_000);
    assert!(early[14..].iter().all(|x| x.0 == 0));
    assert_eq!(early[24].3, GuardStanceV2::CenterGuard);
}

#[test]
fn holding_a_commit_does_not_restart_it_with_every_packet() {
    let mut a = quiet_arena(7);
    let mut b = quiet_arena(7);
    for elapsed in 0..24 {
        let d = flow(&mut a, strike());
        let e = flow(
            &mut b,
            if elapsed == 0 {
                strike()
            } else {
                PlayerIntent::default()
            },
        );
        assert_eq!(d.attack_phase_bps, e.attack_phase_bps, "elapsed {elapsed}");
        assert_eq!(d.blade_tip_mm, e.blade_tip_mm);
    }
    let f = flow(&mut a, strike());
    assert!((1..=800).contains(&f.attack_phase_bps));
}

#[test]
fn an_explicit_cancel_releases_the_strike_and_does_not_rearm_it() {
    let mut sim = quiet_arena(3);
    flow(&mut sim, strike());
    let mid = flow(&mut sim, PlayerIntent::default());
    assert!(mid.attack_phase_bps > 0);
    let d = flow(
        &mut sim,
        PlayerIntent {
            freeform_feint_cancel: true,
            ..strike()
        },
    );
    assert_eq!(d.guard_stance, GuardStanceV2::CenterGuard);
    assert_eq!(d.attack_phase_bps, 0);
    assert_eq!(flow(&mut sim, PlayerIntent::default()).attack_phase_bps, 0);
}

#[test]
fn swapping_the_weapon_or_leaving_melee_drops_an_old_swing() {
    for swap in [false, true] {
        let mut sim = quiet_arena(7);
        flow(&mut sim, strike());
        if swap {
            sim.hero_build.weapon_class = WeaponClass::Tieshan;
        } else {
            sim.set_combat_physics_v2_enabled(false);
            sim.set_combat_physics_v2_enabled(true);
        }
        let d = flow(&mut sim, PlayerIntent::default());
        assert_eq!(d.attack_phase_bps, 0);
        assert_eq!(d.guard_stance, GuardStanceV2::CenterGuard);
    }
}

fn cut_for_token(press: bool) -> ValidatedCombatCommand {
    let intent = CombatBodyIntent {
        guard_stance: GuardStanceV2::DiagonalSlash,
        commit_mask_u8: if press {
            CombatBodyIntent::COMMIT_BIT
        } else {
            0
        },
        ..Default::default()
    };
    ValidatedCombatCommand::validate(8, intent, WeaponClass::Jian, 500, false)
}

#[test]
fn free_motion_follows_the_fighter_through_reordering_but_never_a_discontinuity() {
    let mut a = standing(4, 1000, 1000, 0);
    let mut b = standing(7, 2000, 1000, 0);
    a.weapon = WeaponClass::Jian;
    b.weapon = WeaponClass::Jian;
    let mut state = fresh(&[standing(-1, 0, 1000, 0), a, b]);
    let guard = GuardStanceV2::DiagonalSlash;
    let mut active = Stroke::default();
    for i in 0..5 {
        state.swing(
            &mut active,
            cut_for_token(i == 0),
            7,
            b.root_pos_mm,
            guard,
            Clock::Free,
        );
        state.strokes[2] = active;
    }
    let check = |id, pos, clock| {
        let mut next = Stroke::default();
        state.swing(&mut next, cut_for_token(false), id, pos, guard, clock)
    };
    assert_eq!(check(7, [1200, 0, 0], Clock::Free).attack, 4285);
    assert_eq!(check(4, [2100, 0, 0], Clock::Free).attack, 0);
    assert_eq!(check(7, [4501, 0, 0], Clock::Free).attack, 0);
    assert_eq!(check(7, b.root_pos_mm, Clock::Stop).travel, 0);
    assert_eq!(check(7, b.root_pos_mm, Clock::Timed(618)).attack, 618);
}

#[test]
fn free_motion_never_reopens_the_release_during_recovery() {
    let mut b = standing(7, 2000, 1000, 0);
    b.weapon = WeaponClass::Jian;
    let mut state = fresh(&[standing(-1, 0, 1000, 0), b]);
    let guard = GuardStanceV2::DiagonalSlash;
    let mut next = Stroke::default();
    let last = state.swing(
        &mut next,
        cut_for_token(true),
        7,
        b.root_pos_mm,
        guard,
        Clock::Timed(9750),
    );
    assert_eq!(last.attack, 9750);
    let before = state.state_hash();
    state.strokes[1] = next;
    assert_ne!(before, state.state_hash());
    for i in 1..=10 {
        let d = state.swing(
            &mut next,
            cut_for_token(false),
            7,
            b.root_pos_mm,
            guard,
            Clock::Free,
        );
        assert_eq!(d.attack, 0);
        assert_eq!(d.travel, (10 - i) * 975);
        state.strokes[1] = next;
    }
    assert_eq!(state.state_hash(), before);
}

#[test]
fn hitstop_freezes_the_live_strike_clock_with_the_world() {
    let mut sim = quiet_arena(5);
    let a = flow(&mut sim, strike());
    sim.hitstop_ticks = 3;
    let before = sim.combat_physics_v2.state_hash();
    for _ in 0..3 {
        sim.step(PlayerIntent::default());
        assert_eq!(sim.combat_physics_v2.state_hash(), before);
    }
    let d = flow(&mut sim, PlayerIntent::default());
    assert!(d.attack_phase_bps > a.attack_phase_bps);
}

#[test]
fn short_weapon_edges_and_knuckles_cross_together() {
    // The end of a crosscut must cover new ground. A palm travelling
    // left while the tip travels right merely spins around the middle.
    for w in [WeaponClass::Tieshan, WeaponClass::Shuangbi] {
        let len = WeaponPhysicsProfile::for_weapon(w).blade_len_mm;
        for heading in [0, 137, 1250, 1571, 2134, 4100, 4991, 6250] {
            let x = |[x, _, z]: [i32; 3]| {
                (x * cos_mrad_bps(heading) - z * sin_mrad_bps(heading)) / 10000
            };
            let take = |phase| {
                let pose = pose_line(w, GuardStanceV2::ZwerchhauCrossCut, phase, heading);
                let edge = quat_rotate_vec(pose.weapon_quat_q30, [0, len, 0]);
                (x(pose.arm_pos_mm), x(vec_add(pose.weapon_pos_mm, edge)))
            };
            let first = take(0);
            let last = take(10_000);
            assert!(
                first.1 < -200 && last.1 > 200,
                "{w:?} starts at {first:?} and ends at {last:?}"
            );
            assert!(last.0 - first.0 > 130 && last.1 - first.1 > 500);
            let mut old = first;
            for p in (125..=10_000).step_by(125) {
                let next = take(p);
                assert!(
                    next.1 + 5 >= old.1 && next.0 + 5 >= old.0,
                    "{w:?} {p} {old:?} {next:?}"
                );
                old = next;
            }
        }
    }
}

#[test]
fn short_weapon_grips_stay_in_front_and_within_a_bent_arm() {
    for w in [WeaponClass::Tieshan, WeaponClass::Shuangbi] {
        for p in (0..=10_000).step_by(100) {
            let pose = pose_line(w, GuardStanceV2::ZwerchhauCrossCut, p, 0);
            let hand = pose.arm_pos_mm;
            assert!(
                hand[2] >= 280 && hand[1] >= 1040 && hand[1] <= 1440,
                "{w:?} {hand:?}"
            );
            let arm = vec_sub(hand, [-212, 1340, 23]);
            assert!(vec_dot_i64(arm, arm) < 530 * 530, "{w:?} {arm:?}");
        }
    }
}

#[test]
fn almost_coincident_edges_do_not_spin_the_implicit_motor() {
    let tiny = quat_normalize_q30(6000, 0, 0, i128::from(Q30_ONE));
    let cause = quat_error_urad_and_mdeg(tiny, QUAT_IDENTITY_Q30);
    assert_eq!(cause, ([11, 0, 0], 0));
    let mut t = standing(-1, 0, 1000, 0);
    let mut s = fresh(&[t]);
    t.weapon_quat_q30 = tiny;
    for _ in 0..8 {
        step(&mut s, &[t], false);
        let now = &s.snapshot.duelists[0];
        assert_eq!(now.blade_quat_q30, QUAT_IDENTITY_Q30);
        assert_eq!(now.pd_pose_err_mdeg, 0);
        assert_eq!(now.blade_vel_tip_mm_s, [0; 3]);
    }
}

fn hold_guard(code: u8) -> PlayerIntent {
    PlayerIntent {
        freeform_guard_stance: Some(code),
        ..Default::default()
    }
}

#[test]
fn raising_a_guard_has_travel_without_a_free_attack() {
    let mut arena = quiet_arena(10);
    arena.hero_build.weapon_class = WeaponClass::Jian;
    let mut last = flow(&mut arena, hold_guard(0));
    let start = last.blade_hilt_mm;
    for _ in 0..14 {
        let d = flow(&mut arena, hold_guard(1));
        assert_eq!(d.guard_stance, GuardStanceV2::VomTagHigh);
        assert_eq!(d.attack_phase_bps, 0);
        assert!(vec_len_mm(vec_sub(d.blade_hilt_mm, last.blade_hilt_mm)) < 82);
        assert!(quat_error_urad_and_mdeg(d.blade_quat_q30, last.blade_quat_q30).1 < 10_000);
        last = d;
    }
    assert!(last.blade_hilt_mm[1] > start[1] + 425);
}

fn select_guard(
    s: &CombatPhysicsV2State,
    mut t: DuelistTargetPose,
    clock: Clock,
    mask: u8,
) -> DuelistTargetPose {
    let intent = CombatBodyIntent {
        guard_stance: t.guard,
        commit_mask_u8: mask,
        ..Default::default()
    };
    let cmd = ValidatedCombatCommand::validate(0, intent, t.weapon, 1000, false);
    let pose = s.swing(
        &mut Stroke::default(),
        cmd,
        t.agent_idx,
        t.root_pos_mm,
        t.guard,
        clock,
    );
    t.finish(&s.snapshot, &pose, clock, cmd);
    t
}

#[test]
fn all_guard_changes_reach_the_target_with_no_lag_after_settling() {
    for k in 0..6 {
        let weapon = WeaponClass::from_u8(k);
        for a in 0..5 {
            for b in 0..5 {
                let mut st = fresh(&[pose_line(weapon, GuardStanceV2::from_u8(a), 0, 5860)]);
                let mut goal = pose_line(weapon, GuardStanceV2::from_u8(b), 0, 5860);
                goal.force_snap = false;
                let mut d = st.snapshot.duelists[0];
                for frame in 1..=24 {
                    let t = select_guard(&st, goal, Clock::Free, 0);
                    step(&mut st, &[t], false);
                    let before = d;
                    d = st.snapshot.duelists[0];
                    let angle = quat_error_urad_and_mdeg(d.blade_quat_q30, before.blade_quat_q30).1;
                    assert!(
                        angle <= 9800,
                        "{weapon:?} {a} to {b} frame {frame}: {angle}"
                    );
                    assert!(d.blade_tip_mm[1] > 0, "{weapon:?} {a} to {b} frame {frame}");
                    assert_eq!(d.attack_phase_bps, 0);
                }
                let drift = vec_len_mm(vec_sub(d.blade_hilt_mm, goal.weapon_pos_mm));
                assert!(drift <= 2, "{weapon:?} {a} to {b}: {drift} mm");
                let delta = quat_error_urad_and_mdeg(goal.weapon_quat_q30, d.blade_quat_q30).1;
                assert!(delta < 360, "{weapon:?} {a} to {b}: {delta}");
            }
        }
    }
}

#[test]
fn established_guards_move_with_the_root_even_across_zero_yaw() {
    let weapon = WeaponClass::Qiang;
    let g = GuardStanceV2::SideRight;
    let mut s = fresh(&[pose_line(weapon, g, 0, 6100)]);
    for j in 1..=12 {
        let mut t = pose_line(weapon, g, 0, j * 310);
        let shift = [j * 630, j * 40, j * 1100];
        t.root_pos_mm = shift;
        t.weapon_pos_mm = vec_add(t.weapon_pos_mm, shift);
        t.arm_pos_mm = vec_add(t.arm_pos_mm, shift);
        t.torso_pos_mm = vec_add(t.torso_pos_mm, shift);
        t.force_snap = false;
        let target = select_guard(&s, t, Clock::Free, 0);
        assert_eq!(target.weapon_pos_mm, t.weapon_pos_mm);
        assert_eq!(target.weapon_quat_q30, t.weapon_quat_q30);
        step(&mut s, &[t], false);
    }
}

#[test]
fn guard_interpolation_never_delays_a_skill_cancel_or_swap() {
    let w = WeaponClass::Jian;
    let s = fresh(&[pose_line(w, GuardStanceV2::CenterGuard, 0, 0)]);
    let mut high = pose_line(w, GuardStanceV2::VomTagHigh, 0, 0);
    high.force_snap = false;
    let f = |target, clock, bits| select_guard(&s, target, clock, bits);
    let direct = |t: DuelistTargetPose, goal: DuelistTargetPose| {
        assert_eq!(t.weapon_pos_mm, goal.weapon_pos_mm);
        assert_eq!(t.weapon_quat_q30, goal.weapon_quat_q30);
    };
    assert_ne!(f(high, Clock::Free, 0).weapon_pos_mm, high.weapon_pos_mm);
    for bits in [
        CombatBodyIntent::COMMIT_BIT,
        CombatBodyIntent::FEINT_CANCEL_BIT,
        CombatBodyIntent::BIND_PUSH_BIT,
    ] {
        direct(f(high, Clock::Free, bits), high);
    }
    for clock in [Clock::Stop, Clock::Timed(0), Clock::Timed(8120)] {
        direct(f(high, clock, 0), high);
    }
    for other in [
        DuelistTargetPose {
            force_snap: true,
            ..high
        },
        DuelistTargetPose {
            agent_idx: 23,
            ..high
        },
        DuelistTargetPose {
            weapon: WeaponClass::Dadao,
            ..high
        },
        DuelistTargetPose {
            root_pos_mm: [2501, 0, 0],
            ..high
        },
        DuelistTargetPose {
            guard: GuardStanceV2::Thrust,
            ..high
        },
    ] {
        direct(f(other, Clock::Free, 0), other);
    }
}

#[test]
fn losing_permission_clears_the_windup_without_starting_a_catch_up_strike() {
    let a = standing(-1, 0, 1120, 0);
    let b = standing(7, 2800, 1120, 0);
    let mut s = fresh(&[a, b]);
    let mut next = Stroke::default();
    let cut = GuardStanceV2::DiagonalSlash;
    let start = s.swing(
        &mut next,
        cut_for_token(true),
        7,
        b.root_pos_mm,
        cut,
        Clock::Free,
    );
    assert!(start.attack > 0);
    s.strokes[1] = next;
    let pose = s.swing(
        &mut next,
        cut_for_token(true),
        7,
        b.root_pos_mm,
        cut,
        Clock::Cover,
    );
    assert_eq!(pose.guard, GuardStanceV2::CenterGuard);
    assert_eq!((pose.attack, pose.travel), (0, 0));
    s.strokes[1] = next;
    let back = s.swing(
        &mut next,
        cut_for_token(false),
        7,
        b.root_pos_mm,
        GuardStanceV2::CenterGuard,
        Clock::Free,
    );
    assert_eq!((back.attack, back.travel), (0, 0));
}

#[test]
fn a_waiting_fighter_can_raise_their_blade_without_a_token_or_a_snap() {
    let actor = |g| DuelistTargetPose {
        agent_idx: 8,
        force_snap: false,
        ..pose_line(WeaponClass::Shuangbi, g, 0, 0)
    };
    let center = actor(GuardStanceV2::CenterGuard);
    let high = actor(GuardStanceV2::VomTagHigh);
    let mut s = fresh(&[center]);
    for _ in 0..21 {
        let was = s.snapshot.duelists[0];
        let next = select_guard(&s, high, Clock::Cover, 0);
        step(&mut s, &[next], false);
        let d = s.snapshot.duelists[0];
        assert_eq!(d.attack_phase_bps, 0);
        assert!(vec_len_mm(vec_sub(d.blade_hilt_mm, was.blade_hilt_mm)) < 82);
        assert!(quat_error_urad_and_mdeg(was.blade_quat_q30, d.blade_quat_q30).1 < 10_000);
    }
    let d = s.snapshot.duelists[0];
    assert!(vec_len_mm(vec_sub(d.blade_hilt_mm, high.weapon_pos_mm)) <= 2);
}

#[test]
fn a_rapid_change_of_tactic_preserves_the_exact_release_step() {
    let weapon = WeaponClass::Shuangbi;
    let actor = |g, p| DuelistTargetPose {
        agent_idx: 8,
        force_snap: false,
        ..pose_line(weapon, g, p, 0)
    };
    let mut s = fresh(&[actor(GuardStanceV2::VomTagHigh, 0)]);
    for i in 0..=16 {
        let p = i * 625;
        let before = s.snapshot.duelists[0];
        let goal = actor(GuardStanceV2::DiagonalSlash, p);
        let t = select_guard(&s, goal, Clock::Timed(p), CombatBodyIntent::COMMIT_BIT);
        step(&mut s, &[t], false);
        let d = s.snapshot.duelists[0];
        assert_eq!(d.attack_phase_bps, p);
        let deg = quat_error_urad_and_mdeg(before.blade_quat_q30, d.blade_quat_q30).1;
        assert!(deg < 21_000, "{i} {deg}");
        if i == 16 {
            assert!(vec_len_mm(vec_sub(d.blade_hilt_mm, goal.weapon_pos_mm)) < 10);
        }
    }
}

#[test]
fn all_guards_converge_below_one_milliradian_on_each_axis() {
    for k in 0..6 {
        let weapon = WeaponClass::from_u8(k);
        for (from, to) in [(3, 4), (4, 3), (1, 2), (2, 1), (2, 0)] {
            let mut st = fresh(&[pose_line(weapon, GuardStanceV2::from_u8(from), 0, 5860)]);
            let mut goal = pose_line(weapon, GuardStanceV2::from_u8(to), 0, 5860);
            goal.force_snap = false;
            for _ in 0..24 {
                let t = select_guard(&st, goal, Clock::Free, 0);
                step(&mut st, &[t], false);
            }
            let d = st.snapshot.duelists[0];
            let (delta, _) = quat_error_urad_and_mdeg(goal.weapon_quat_q30, d.blade_quat_q30);
            assert!(
                delta.iter().all(|x| x.abs() < 1000),
                "{weapon:?} {from} {to} {delta:?}"
            );
        }
    }
}

#[test]
fn stun_stops_the_strike_before_the_weapon_has_finished_recoiling() {
    let stance = |g, t| DuelistTargetPose {
        agent_idx: 3,
        force_snap: false,
        ..pose_line(WeaponClass::Jian, g, t, 5795)
    };
    let cut = stance(GuardStanceV2::DiagonalSlash, 6_000);
    let mut s = fresh(&[cut]);
    let stop = stance(GuardStanceV2::BindRecoil, 0);
    let mut next = Stroke::default();
    let _ = s.swing(
        &mut next,
        cut_for_token(true),
        3,
        cut.root_pos_mm,
        cut.guard,
        Clock::Free,
    );
    s.strokes[0] = next;
    for _ in 0..10 {
        let before = s.snapshot.duelists[0];
        let cmd = cut_for_token(false);
        let swing = s.swing(&mut next, cmd, 3, stop.root_pos_mm, stop.guard, Clock::Stop);
        assert_eq!((swing.attack, swing.travel), (0, 0));
        let mut t = stop;
        t.finish(&s.snapshot, &swing, Clock::Stop, cmd);
        step(&mut s, &[t], false);
        s.strokes[0] = next;
        let after = s.snapshot.duelists[0];
        assert_eq!(after.guard_stance, GuardStanceV2::BindRecoil);
        assert_eq!(after.attack_phase_bps, 0);
        assert!(vec_len_mm(vec_sub(before.blade_hilt_mm, after.blade_hilt_mm)) < 160);
    }
    assert!(
        vec_len_mm(vec_sub(
            s.snapshot.duelists[0].blade_hilt_mm,
            stop.weapon_pos_mm
        )) <= 2
    );
    let wait = s.swing(
        &mut next,
        cut_for_token(false),
        3,
        stop.root_pos_mm,
        cut.guard,
        Clock::Free,
    );
    assert_eq!((wait.attack, wait.travel), (0, 0));
}

#[test]
fn a_wall_follows_the_attack_clock_not_the_button_level() {
    let start = pose_line(WeaponClass::Jian, GuardStanceV2::DiagonalSlash, 0, 0);
    let mut state = fresh(&[start]);
    let mut next = Stroke::default();
    let attack = start.guard;
    for i in 1..=24 {
        let cmd = cut_for_token(i == 1 || i > 14);
        let motion = state.swing(&mut next, cmd, -1, start.root_pos_mm, attack, Clock::Free);
        assert_eq!(motion.can_clank(cmd, Clock::Free), i <= 14, "step {i}");
        state.strokes[0] = next;
    }
    let cmd = cut_for_token(true);
    let timed = state.swing(
        &mut next,
        cmd,
        -1,
        start.root_pos_mm,
        attack,
        Clock::Timed(0),
    );
    assert!(timed.can_clank(cmd, Clock::Timed(0)));
    let cancel = ValidatedCombatCommand::validate(
        0,
        CombatBodyIntent {
            commit_mask_u8: CombatBodyIntent::FEINT_CANCEL_BIT | CombatBodyIntent::COMMIT_BIT,
            ..Default::default()
        },
        WeaponClass::Jian,
        500,
        false,
    );
    assert!(!timed.can_clank(cancel, Clock::Timed(5_000)));
    assert!(!timed.can_clank(cmd, Clock::Stop));
}

#[test]
fn held_contacts_report_every_opponent_without_consuming_a_hit() {
    let poses = [[0, 500, 0], [0, 500, 34], [0, 500, -34], [2000, 500, 0]];
    let mut state = resolve(&poses, &poses);
    let before = state.state_hash();
    for _ in 0..3 {
        let impacts: Vec<_> = state.current_contacts().collect();
        assert_eq!(impacts.len(), 2);
        assert_eq!(impacts[0].point_mm, state.snapshot.bind_point_mm);
        for (id, hit) in impacts.iter().enumerate() {
            assert_eq!(hit.opponent.agent_idx, id as i32);
            assert_eq!(hit.toi_q16, 0);
            assert_ne!(hit.normal_q16, [0; 3]);
        }
    }
    assert_eq!(state.state_hash(), before);
    assert_eq!(state.snapshot.bind_events_total, 2);
    state.leave_melee();
    assert!(state.snapshot.hero().is_none());
    assert!(state.current_contacts().next().is_none());
}

#[test]
fn contact_readback_never_assigns_steel_to_another_actors_slot() {
    let poses = [[0, 500, 0], [0, 500, 34], [0, 500, -34]];
    let mut state = resolve(&poses, &poses);
    assert_eq!(state.current_contacts().count(), 2);
    state.snapshot.duelists.swap(1, 2);
    assert_eq!(state.current_contacts().count(), 0);
    state.snapshot.duelists.swap(1, 2);
    state.snapshot.active_duelist_count = 2;
    assert_eq!(state.current_contacts().count(), 1);
    state.snapshot.duelists[0].agent_idx = 4;
    assert!(state.snapshot.hero().is_none());
    assert_eq!(state.current_contacts().count(), 0);
}

#[test]
fn turning_past_a_vertical_sword_reports_the_first_contact_on_the_flank() {
    let mut sim = SimWorld::new(42, 128, 32, &jianghu_core::ContentRegistry::default());
    sim.set_combat_physics_v2_enabled(true);
    sim.player.last_delivery = DeliveryKind::Whirlwind;
    sim.player.action_total = 40;
    sim.player.yaw_u16 = 16_384;
    let guard = standing(7, 1000, 940, 0);
    let mut contact = None;
    let mut st = CombatPhysicsV2State::new();
    st.snapshot.enabled = true;
    // Start looking down +Z, with the other blade upright on +X.
    // The actor never steps towards it.
    for elapsed in 0..=40 {
        sim.player.action_ticks = 40 - elapsed;
        let angle = swap_yaw_axes(sim.player.yaw_u16).wrapping_add(sim.combat_turn_u16());
        let mut hero = pose_line(
            WeaponClass::Jian,
            GuardStanceV2::CenterGuard,
            0,
            u16_to_mrad(angle),
        );
        hero.force_snap = elapsed == 0;
        step(&mut st, &[hero, guard], false);
        if let Some(hit) = st.current_contacts().next() {
            assert_eq!(hit.opponent.agent_idx, 7);
            assert_eq!(hit.point_mm, st.snapshot.bind_point_mm);
            assert!(
                (hit.point_mm[0] - 1000).abs() <= 45 && hit.point_mm[2].abs() <= 45,
                "{:?}",
                hit.point_mm
            );
            assert!((1..=Q16_ONE).contains(&hit.toi_q16));
            contact = Some(elapsed);
            break;
        }
    }
    assert!(
        matches!(contact, Some(8..=14)),
        "first contact at {contact:?}"
    );
}
