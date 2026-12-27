//! Standalone performance & determinism verifier for the 100,000+ Song Dynasty simulation.

mod m102_macro_interiors_audit;
mod m104_spec_plane_audit;
mod m105_living_campaign_audit;
mod m99_zeroclip_audit;

use jianghu_core::{
    CompletionRollup, ContentRegistry, RngService, RngStreamId, UnifiedProgressSnapshot,
    rng::mix_u64,
};
use jianghu_sim::{
    CompactSongEmpireSoa, DEFAULT_POPULATION, DT_60HZ_Q16, HashedTimingWheel, PlayerIntent,
    SimWorld, active_backend, eval_song_soft_batch_aot, eval_song_soft_batch_vm,
    evaluate_m80_boss_gauntlet_critic, filter_within_radius_sq, integrate_positions_q16,
    kernels::{
        filter_within_radius_sq_scalar, integrate_positions_q16_scalar, lut64_remap_u8,
        lut64_remap_u8_scalar, mlp64_int8_score, mlp64_int8_score_scalar, sum_kinetic_energy,
        sum_kinetic_energy_scalar,
    },
    run_anthro_ethic_living_audit, run_coupled_song_cohort, run_coupled_song_cohort_parallel,
    run_domain_reality_audit, run_m49_narrative_life_exam, run_m50_autonomous_playtest_suite,
};
use jianghu_world::{
    REGION_AREA_KM2, REGION_SPAN_KM, SettlementScene, SongRegionAtlas,
    outer_bosses_crypts::run_m106_outer_bosses_crypts_audit, run_city_arch_critic,
};
use std::{
    cmp::Reverse, collections::BinaryHeap, env, hint::black_box, path::PathBuf, time::Instant,
};

fn main() {
    let mut repo_root = PathBuf::from("..");
    let mut population = DEFAULT_POPULATION;
    let mut ticks = 180u32;
    let mut run_m38_frontier = false;
    let mut run_m46_perf = false;
    let mut run_m49_exam = false;
    let mut run_m50_playtest = false;
    let mut run_m53_domain_audit = false;
    let mut run_m67_anthro_critic = false;
    let mut run_m68_city_arch_critic = false;
    let mut run_m80_combat_critic = false;
    let mut run_m97_gap_audit = false;
    let mut run_m99_zeroclip_audit = false;
    let mut run_m102_macro_interiors_audit = false;
    let mut run_m104_spec_plane_audit = false;
    let mut run_m105_living_campaign_audit = false;
    let mut run_m106_outer_bosses_crypts_audit = false;
    let mut run_sota_physics_audit = false;
    let mut run_u5_soak_audit = false;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--repo-root" => {
                if let Some(v) = args.next() {
                    repo_root = PathBuf::from(v);
                }
            }
            "--population" => {
                if let Some(v) = args.next().and_then(|s| s.parse().ok()) {
                    population = v;
                }
            }
            "--ticks" => {
                if let Some(v) = args.next().and_then(|s| s.parse().ok()) {
                    ticks = v;
                }
            }
            "--m38-frontier" => {
                run_m38_frontier = true;
            }
            "--m46-perf" => {
                run_m38_frontier = true;
                run_m46_perf = true;
            }
            "--m49-exam" => {
                run_m49_exam = true;
            }
            "--m50-playtest" => {
                run_m50_playtest = true;
            }
            "--m53-domain-audit" => {
                run_m53_domain_audit = true;
            }
            "--m67-anthro-critic" => {
                run_m67_anthro_critic = true;
            }
            "--m68-city-arch-critic" => {
                run_m68_city_arch_critic = true;
            }
            "--m80-combat-critic" => {
                run_m80_combat_critic = true;
            }
            "--m97-gap-audit" | "--unified-progress" => {
                run_m97_gap_audit = true;
            }
            "--m99-zeroclip-audit" => {
                run_m99_zeroclip_audit = true;
            }
            "--m102-macro-interiors-audit" => {
                run_m102_macro_interiors_audit = true;
            }
            "--m104-spec-plane-audit" => {
                run_m104_spec_plane_audit = true;
            }
            "--m105-living-campaign-audit" => {
                run_m105_living_campaign_audit = true;
            }
            "--m106-outer-bosses-crypts-audit" => {
                run_m106_outer_bosses_crypts_audit = true;
            }
            "--sota-physics-audit" => {
                run_sota_physics_audit = true;
            }
            "--u5-soak-audit" => {
                run_u5_soak_audit = true;
            }
            _ => {}
        }
    }

    let content = ContentRegistry::load_or_empty(&repo_root);
    println!("=== Jianghu Bevy Migration Benchmark (Song Scale + 100k SoA + SIMD/ASM) ===");
    println!("Active kernel backend : {}", active_backend().label());
    println!(
        "Region scale          : {} km x {} km = {} km^2 (23 circuits, {} counties)",
        REGION_SPAN_KM,
        REGION_SPAN_KM,
        REGION_AREA_KM2,
        SongRegionAtlas::COUNTY_COUNT
    );
    println!(
        "Canonical JSON bridge : {} skills, {} tiles, {} items (from_repo={})",
        content.skills.len(),
        content.tiles.len(),
        content.items.len(),
        content.loaded_from_repo
    );

    let spawn_t0 = Instant::now();
    let mut world = SimWorld::new(42, population, 120, &content);
    let spawn_ms = spawn_t0.elapsed().as_secs_f64() * 1_000.0;
    let mem_mb = world.agents.approx_dense_bytes() as f64 / (1024.0 * 1024.0);
    println!(
        "World spawn ({population}) : {spawn_ms:.2} ms | dense SoA RAM: {mem_mb:.2} MiB ({:.1} B/agent)",
        world.agents.approx_dense_bytes() as f64 / population as f64
    );

    // Steady-state tiered 60 Hz simulation loop benchmark
    let mut samples_us = Vec::with_capacity(ticks as usize);
    let sim_t0 = Instant::now();
    for t in 0..ticks {
        let intent = PlayerIntent {
            move_x: if (t / 45) % 2 == 0 { 800 } else { -600 },
            move_z: -250,
            aim_x: 1_000,
            aim_z: 0,
            trigger_held: (t % 30) < 22,
            page_delta: i8::from(t > 0 && t % 60 == 0),
            dash_pressed: t % 55 == 10,
            ..Default::default()
        };
        let s0 = Instant::now();
        world.step(intent);
        samples_us.push(s0.elapsed().as_secs_f64() * 1_000.0);
    }
    let total_ms = sim_t0.elapsed().as_secs_f64() * 1_000.0;
    samples_us.sort_by(|a, b| a.total_cmp(b));
    let p50 = samples_us[samples_us.len() / 2];
    let p95 = samples_us[(samples_us.len() * 95) / 100];
    let mean = total_ms / f64::from(ticks);
    let m = world.metrics();
    println!(
        "Tiered step ({ticks} ticks): mean={mean:.3} ms | p50={p50:.3} ms | p95={p95:.3} ms | T0={} T1={} T2={} | macro_ev={} | hash={}",
        m.tier0_agents,
        m.tier1_agents,
        m.tier2_agents,
        m.macro_events_processed,
        world.state_hash().short_hex()
    );

    // Full-array 100k linear kernel microbenchmark (AVX2 + inline asm vs portable scalar)
    let mut rng = RngService::new(999);
    let rs = rng.stream(RngStreamId::AgentVariation);
    let base_px: Vec<i32> = (0..population)
        .map(|_| rs.range_i32(-250_000, 250_000))
        .collect();
    let base_pz: Vec<i32> = (0..population)
        .map(|_| rs.range_i32(-250_000, 250_000))
        .collect();
    let vx: Vec<i32> = (0..population)
        .map(|_| rs.range_i32(-6_000, 6_000))
        .collect();
    let vz: Vec<i32> = (0..population)
        .map(|_| rs.range_i32(-6_000, 6_000))
        .collect();

    let iters = 100u32;
    let mut px_simd = base_px.clone();
    let mut pz_simd = base_pz.clone();
    let t_simd = Instant::now();
    for _ in 0..iters {
        integrate_positions_q16(&mut px_simd, &mut pz_simd, &vx, &vz, DT_60HZ_Q16);
    }
    let int_simd_ms = t_simd.elapsed().as_secs_f64() * 1_000.0 / f64::from(iters);

    let mut px_sc = base_px.clone();
    let mut pz_sc = base_pz.clone();
    let t_sc = Instant::now();
    for _ in 0..iters {
        integrate_positions_q16_scalar(&mut px_sc, &mut pz_sc, &vx, &vz, DT_60HZ_Q16);
    }
    let int_sc_ms = t_sc.elapsed().as_secs_f64() * 1_000.0 / f64::from(iters);
    assert_eq!(px_simd, px_sc);
    assert_eq!(pz_simd, pz_sc);

    let mut out_simd = Vec::with_capacity(4096);
    let mut out_sc = Vec::with_capacity(4096);
    let tf_simd = Instant::now();
    for _ in 0..iters {
        filter_within_radius_sq(&px_simd, &pz_simd, 0, 0, 18_000, &mut out_simd);
    }
    let filt_simd_ms = tf_simd.elapsed().as_secs_f64() * 1_000.0 / f64::from(iters);

    let tf_sc = Instant::now();
    for _ in 0..iters {
        filter_within_radius_sq_scalar(&px_sc, &pz_sc, 0, 0, 18_000, &mut out_sc);
    }
    let filt_sc_ms = tf_sc.elapsed().as_secs_f64() * 1_000.0 / f64::from(iters);
    assert_eq!(out_simd, out_sc);

    let e_asm = sum_kinetic_energy(&vx, &vz);
    let e_sc = sum_kinetic_energy_scalar(&vx, &vz);
    assert_eq!(e_asm, e_sc);

    println!(
        "Full-{population} integrate : simd+prefetch={int_simd_ms:.3} ms vs scalar={int_sc_ms:.3} ms ({:.2}x) [bit-exact OK]",
        int_sc_ms / int_simd_ms.max(1e-6)
    );
    println!(
        "Full-{population} AoE sweep : avx2+bsf_asm={filt_simd_ms:.3} ms vs scalar={filt_sc_ms:.3} ms ({:.2}x, {} hits) [bit-exact OK]",
        filt_sc_ms / filt_simd_ms.max(1e-6),
        out_simd.len()
    );
    println!("Kinetic energy asm    : 0x{e_asm:016x} [bit-exact OK]");

    if run_m38_frontier {
        run_m38_frontier_suite();
    }
    if run_m46_perf {
        run_m46_perf_suite();
    }
    if run_m49_exam {
        run_m49_exam_suite();
    }
    if run_m50_playtest {
        run_m50_playtest_suite();
    }
    if run_m53_domain_audit {
        run_m53_domain_audit_suite();
    }
    if run_m67_anthro_critic {
        run_m67_anthro_critic_suite();
    }
    if run_m68_city_arch_critic {
        run_m68_city_arch_critic_suite(&content);
    }
    if run_m80_combat_critic {
        run_m80_combat_critic_suite();
    }
    if run_m97_gap_audit {
        run_m97_gap_audit_suite(&repo_root);
    }
    if run_m99_zeroclip_audit {
        m99_zeroclip_audit::run_m99_zeroclip_audit_suite(&repo_root);
    }
    if run_m102_macro_interiors_audit {
        m102_macro_interiors_audit::run_m102_macro_interiors_audit_suite(&repo_root);
    }
    if run_m104_spec_plane_audit {
        m104_spec_plane_audit::run_m104_spec_plane_audit_suite(&repo_root);
    }
    if run_m105_living_campaign_audit {
        m105_living_campaign_audit::run_m105_living_campaign_audit_suite(&repo_root);
    }
    if run_m106_outer_bosses_crypts_audit {
        run_m106_outer_bosses_crypts_audit_suite(&repo_root);
    }
    if run_sota_physics_audit {
        run_sota_physics_audit_suite(&content);
    }
    if run_u5_soak_audit {
        run_u5_soak_audit_suite(&content);
    }
}

fn run_u5_soak_audit_suite(content: &ContentRegistry) {
    println!(
        "\n=== Wave U5 100k-Agent + PARITY-4 + 66-Combo + 16-Shard Merkle + Dual-GPU SLM Soak Audit ==="
    );

    // 1. Full 100,000-agent + active PARITY-4 melee + 192-prop AVBD tick budget (`< 1.0 ms/tick`)
    let mut world = SimWorld::new(42, DEFAULT_POPULATION, 120, content);
    world.set_combat_physics_v2_enabled(true);
    let _ = world
        .wuxia_gauntlet
        .start_duel(jianghu_sim::WuxiaLegendBossId::ShenTanhua);
    for t in 0..20u32 {
        world.step(PlayerIntent {
            move_x: 600,
            move_z: -200,
            freeform_guard_stance: Some(if t % 12 < 6 { 1 } else { 6 }),
            freeform_feint_cancel: t % 12 == 4,
            ..Default::default()
        });
    }
    const SOAK_TICKS: usize = 60;
    let mut tick_samples_ms = Vec::with_capacity(SOAK_TICKS);
    let soak_t0 = Instant::now();
    for t in 0..SOAK_TICKS {
        let s0 = Instant::now();
        world.step(PlayerIntent {
            move_x: if (t / 15).is_multiple_of(2) {
                700
            } else {
                -550
            },
            move_z: -180,
            freeform_guard_stance: Some(if t % 16 < 8 { 1 } else { 6 }),
            freeform_feint_cancel: t % 16 == 5,
            freeform_compound_strike: (t % 16 == 10).then_some(1),
            freeform_shove_pressed: t == 30,
            ..Default::default()
        });
        tick_samples_ms.push(s0.elapsed().as_secs_f64() * 1_000.0);
    }
    let soak_mean_ms = soak_t0.elapsed().as_secs_f64() * 1_000.0 / (SOAK_TICKS as f64);
    tick_samples_ms.sort_by(|a, b| a.total_cmp(b));
    let soak_p50_ms = tick_samples_ms[SOAK_TICKS / 2];
    let soak_p95_ms = tick_samples_ms[(SOAK_TICKS * 95) / 100];
    let live_cheats = world.parity_ai_roster().total_cheats_lt150ms;
    let live_max_tokens = world.parity_ai_roster().max_tokens_observed;
    let live_decisions = world.parity_ai_roster().total_decisions;

    // 2. Symmetrical PARITY-4 AI Audit (`Novice >= 55%`, `Elite 25..40%`, `Boss < 20%`, `<= 15 us`)
    let ai_rep = jianghu_sim::sim::run_u5_parity_ai_audit(0x507A_F5C0_0000_0001);

    // 3. 6-WeaponClass × 11-MenpaiSkillId (`66`-entry) Matrix + M80 Combat Critic mastery gate
    let (matrix_verified, matrix_hash) = jianghu_sim::sim::verify_66_weapon_menpai_matrix();
    let m80 = evaluate_m80_boss_gauntlet_critic();
    let m80_novice_t3_t6_wins = m80.duels[2..].iter().filter(|d| d.novice_won).count();
    let m80_novice_t3_t6_pct = (m80_novice_t3_t6_wins as f64 / 4.0) * 100.0;
    let m80_skilled_t1_t6_pct = (m80.skilled_clears as f64 / 6.0) * 100.0;

    // 4. LWR-12: 16-shard 102,400-resident BLAKE3 Merkle Save Soak + 7/7 Tamper Quarantine + Xar<T>
    let merkle_rep = jianghu_sim::sim::run_u5_merkle_save_soak_audit(0x507A_5A7E_0005);
    let mut xar: jianghu_sim::sim::Xar<u64> = jianghu_sim::sim::Xar::new();
    let mut addr0 = 0usize;
    let mut addr1000 = 0usize;
    for i in 0..10_000u64 {
        let idx = xar.push(i ^ 0x55AA_55AA);
        if idx == 0 {
            addr0 = xar.get(0).unwrap() as *const u64 as usize;
        } else if idx == 1_000 {
            addr1000 = xar.get(1_000).unwrap() as *const u64 as usize;
        }
    }
    let xar_zero_realloc_ok = xar.len() == 10_000
        && (xar.get(0).unwrap() as *const u64 as usize) == addr0
        && (xar.get(1_000).unwrap() as *const u64 as usize) == addr1000;

    // 5. LWR-13: Optional non-blocking DualGpuSlmDirector (`Off` default, 8/8 firewall, `< 1 us`)
    let slm_rep = jianghu_sim::living_campaign::run_u5_slm_director_audit();

    // 6. Legacy `combat_physics_v2_enabled = false` 0-diff parity check
    let mut leg_a = SimWorld::new(42, 256, 64, content);
    let mut leg_b = SimWorld::new(42, 256, 64, content);
    for t in 0..60u32 {
        let intent = PlayerIntent {
            move_x: if (t / 20).is_multiple_of(2) {
                700
            } else {
                -500
            },
            trigger_held: (t % 15) < 8,
            ..Default::default()
        };
        leg_a.step(intent);
        leg_b.step(intent);
    }
    let legacy_zero_diff =
        !leg_a.combat_physics_v2_enabled && leg_a.state_hash() == leg_b.state_hash();

    println!(
        "  100k+V2+PARITY-4 tick : mean={soak_mean_ms:.3} ms | p50={soak_p50_ms:.3} ms | p95={soak_p95_ms:.3} ms (< 1.0 ms) | decisions={live_decisions} tokens_max={live_max_tokens} cheats={live_cheats}"
    );
    println!(
        "  PARITY-4 AI audit     : feint nov={:.1}% (>=55) eli={:.1}% (25-40) bos={:.1}% (<20) | cheats={} | mlp64={:.2} us (<=15) | vnni==scalar={} | 1v16_tokens={}",
        ai_rep.feint_bite_novice_pct,
        ai_rep.feint_bite_elite_pct,
        ai_rep.feint_bite_boss_pct,
        ai_rep.input_read_cheats_lt150ms,
        ai_rep.ai_inference_64_us,
        ai_rep.ai_vnni_scalar_parity,
        ai_rep.attack_token_cap_max_1v16
    );
    println!(
        "  6x11 matrix + M80     : matrix={matrix_verified}/66 (hash={}) | M80 skilled={m80_skilled_t1_t6_pct:.0}% (>=80) novice_T3-T6={m80_novice_t3_t6_pct:.0}% (<=15) curve={}",
        matrix_hash.short_hex(),
        m80.difficulty_curve_monotone
    );
    println!(
        "  LWR-12 Merkle + Xar   : shards={} residents={} ({:.2} MiB) | save={:.2} ms verify={:.2} ms (<10 ms) | tamper={}/{} | xar_zero_realloc={}",
        merkle_rep.shard_count,
        merkle_rep.total_residents,
        merkle_rep.total_payload_bytes as f64 / (1024.0 * 1024.0),
        merkle_rep.save_102k_ms,
        merkle_rep.verify_102k_ms,
        merkle_rep.tamper_quarantined,
        merkle_rep.tamper_total,
        xar_zero_realloc_ok
    );
    println!(
        "  LWR-13 DualGpuSlmDir  : default_off={} | fw={}/{} leaks={} fp={} | overflow_nb={} | fallback={:.3} us (<1.0) | stalls={} | legacy_zero_diff={}",
        slm_rep.default_disabled,
        slm_rep.hostile_blocked,
        slm_rep.hostile_total,
        slm_rep.leaks,
        slm_rep.false_positives,
        slm_rep.overflow_dropped_nonblocking,
        slm_rep.offline_fallback_us,
        slm_rep.sim_stalls_total,
        legacy_zero_diff
    );

    let all_passed = soak_mean_ms < 1.0
        && soak_p50_ms < 1.0
        && live_cheats == 0
        && live_max_tokens <= 2
        && live_decisions > 0
        && ai_rep.feint_bite_novice_pct >= 55.0
        && (25.0..=40.0).contains(&ai_rep.feint_bite_elite_pct)
        && ai_rep.feint_bite_boss_pct < 20.0
        && ai_rep.input_read_cheats_lt150ms == 0
        && ai_rep.ai_inference_64_us <= 15.0
        && ai_rep.ai_vnni_scalar_parity
        && ai_rep.attack_token_cap_max_1v16 <= 2
        && matrix_verified == 66
        && m80_skilled_t1_t6_pct >= 80.0
        && m80_novice_t3_t6_pct <= 15.0
        && m80.difficulty_curve_monotone
        && merkle_rep.shard_count == 16
        && merkle_rep.total_residents == 102_400
        && merkle_rep.clean_verify_ok
        && merkle_rep.save_102k_ms < 10.0
        && merkle_rep.verify_102k_ms < 10.0
        && merkle_rep.tamper_quarantined == 7
        && xar_zero_realloc_ok
        && slm_rep.default_disabled
        && slm_rep.hostile_blocked == 8
        && slm_rep.leaks == 0
        && slm_rep.false_positives == 0
        && slm_rep.overflow_dropped_nonblocking
        && slm_rep.offline_fallback_us < 1.0
        && slm_rep.sim_stalls_total == 0
        && legacy_zero_diff;

    println!(
        "U5_SOAK_AUDIT_SUMMARY : all_passed={all_passed} | tick_100k_ms={soak_mean_ms:.3} | ai_64_us={:.2} | merkle_save_ms={:.2} | slm_fallback_us={:.3} | matrix={matrix_verified}/66 | tamper={}/7 | fw={}/8 | hash={}",
        ai_rep.ai_inference_64_us,
        merkle_rep.save_102k_ms,
        slm_rep.offline_fallback_us,
        merkle_rep.tamper_quarantined,
        slm_rep.hostile_blocked,
        world.state_hash().short_hex()
    );
    assert!(
        all_passed,
        "Wave U5 --u5-soak-audit failed one or more hard gates!"
    );
}

fn run_sota_physics_audit_suite(content: &ContentRegistry) {
    println!("\n=== Wave U2 SOTA Physics, 192-Prop AVBD, DP2 Kinetic & Elevation Datum Audit ===");
    let mut rng = RngService::new(42);
    let scene = SettlementScene::build_qinghe(&mut rng);
    let rep = jianghu_sim::sim::combat_physics::run_sota_physics_audit(&scene, 0x507A_0002_0001);

    // Verify legacy `combat_physics_v2_enabled = false` determinism & zero-diff parity!
    let mut legacy_a = SimWorld::new(42, 256, 64, content);
    let mut legacy_b = SimWorld::new(42, 256, 64, content);
    for t in 0..60u32 {
        let intent = PlayerIntent {
            move_x: if (t / 20).is_multiple_of(2) {
                700
            } else {
                -500
            },
            trigger_held: (t % 15) < 8,
            ..Default::default()
        };
        legacy_a.step(intent);
        legacy_b.step(intent);
    }
    let legacy_zero_diff =
        !legacy_a.combat_physics_v2_enabled && legacy_a.state_hash() == legacy_b.state_hash();

    println!(
        "  melee_16_us={:.2} us | destructible_192_us={:.2} us | combined={:.2} us (< 140 us) | acoustics_32_us={:.2} us (< 40 us)",
        rep.melee_16_step_us, rep.destructible_192_us, rep.combined_step_us, rep.acoustics_32_us
    );
    println!(
        "  parity: replay_3x={} mt_1t={} simd_scalar={} legacy_zero_diff={} | tunnels: ccd_10k={} dest_192={} | 100to1_stable={}",
        rep.replay_3x_hash_match,
        rep.mt_1t_hash_match,
        rep.simd_scalar_hash_match,
        legacy_zero_diff,
        rep.ccd_tunnels_10k,
        rep.destructible_tunnels,
        rep.heavy_on_light_100to1_stable
    );
    println!(
        "  melee: pen={:.3} mm (<=2.0) | pd_err={:.3} deg (<=2.0) | cop/flat={:.2}x (>=2.2) | flat_bounce={} bps / {}t | clank jian={:.1}% dadao={:.1}%",
        rep.blade_penetration_mm,
        rep.pd_pose_err_deg,
        rep.cop_vs_flat_dps_ratio,
        rep.flat_slap_restitution_bps,
        rep.flat_slap_recovery_ticks,
        rep.wall_clank_indoor_jian_pct,
        rep.wall_clank_indoor_dadao_pct
    );
    println!(
        "  dp2/weapons: pareto_spread={:.1}pp (>=20) non_dom={} | weapons={}/6 compounds={}/6 | phase_red={:.1}% (>=40) | parry_bind={} parry_slide={}",
        rep.pareto_counter_spread_pp,
        rep.pareto_non_dominated,
        rep.weapons_verified_count,
        rep.compound_techniques_verified,
        rep.phase_windup_reduction_pct,
        rep.parry_bind_verified,
        rep.parry_slide_verified
    );
    println!(
        "  elevation_datums: count={} max_drift={} mm (==0 cm) | datum_hash=0x{:016x} | audit_hash={}",
        rep.elevation_receipts_count,
        rep.elevation_max_drift_mm,
        rep.elevation_datum_hash,
        rep.state_hash.short_hex()
    );

    let all_passed = rep.combined_step_us <= 140.0
        && rep.acoustics_32_us <= 40.0
        && rep.replay_3x_hash_match
        && rep.mt_1t_hash_match
        && rep.simd_scalar_hash_match
        && legacy_zero_diff
        && rep.ccd_tunnels_10k == 0
        && rep.destructible_tunnels == 0
        && rep.heavy_on_light_100to1_stable
        && rep.blade_penetration_mm <= 2.0
        && rep.pd_pose_err_deg <= 2.0
        && rep.cop_vs_flat_dps_ratio >= 2.2
        && rep.flat_slap_restitution_bps >= 4_000
        && rep.flat_slap_recovery_ticks >= 8
        && rep.wall_clank_indoor_jian_pct < 5.0
        && rep.wall_clank_indoor_dadao_pct > 30.0
        && rep.pareto_non_dominated
        && rep.pareto_counter_spread_pp >= 20.0
        && rep.weapons_verified_count == 6
        && rep.compound_techniques_verified == 6
        && rep.phase_windup_reduction_pct >= 40.0
        && rep.parry_bind_verified
        && rep.parry_slide_verified
        && rep.elevation_receipts_count >= 6
        && rep.elevation_max_drift_mm == 0;
    println!(
        "SOTA_PHYSICS_AUDIT_SUMMARY : all_passed={all_passed} | combined_us={:.2} | acoustics_32_us={:.2} | pareto_pp={:.1} | datum_drift_mm={} | hash={}",
        rep.combined_step_us,
        rep.acoustics_32_us,
        rep.pareto_counter_spread_pp,
        rep.elevation_max_drift_mm,
        rep.state_hash.short_hex()
    );
    assert!(
        all_passed,
        "Wave U2 --sota-physics-audit failed hard gates!"
    );
}

fn run_m106_outer_bosses_crypts_audit_suite(repo_root: &std::path::Path) {
    println!(
        "\n=== M106 Outer Wave 4-5B Bespoke Boss Encounters & Secret Underground Crypts Audit (外域十城首领战与地下暗窟审计) ==="
    );
    let t0 = Instant::now();
    let rep1 = run_m106_outer_bosses_crypts_audit();
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1_000.0;
    let rep2 = run_m106_outer_bosses_crypts_audit();
    let determinism_ok = rep1 == rep2 && rep1.state_hash == rep2.state_hash;

    for e in &rep1.entries {
        let b = &e.pair.boss;
        let c = &e.pair.crypt;
        let dc = &e.boss_validation.difficulty_curve;
        println!(
            "  [R{:02} W{}] {:<34} | ph={} R={:.2}m sk={:>5} nov={:>5} | crypt={:<28} ({:<14}) d={:.2}m rm={}/{} prp={} sep={:.2}m | [{}]",
            e.pair.region_index,
            e.pair.wave,
            b.title_en,
            b.phases.len(),
            b.arena_clearance_radius_mm as f64 * 0.001,
            CompletionRollup::fmt_pct_x10(dc.skilled_win_rate_bps),
            CompletionRollup::fmt_pct_x10(dc.novice_win_rate_bps),
            c.name_en,
            c.trigger.label_en(),
            c.underground_depth_mm as f64 * 0.001,
            e.crypt_validation.reachable_room_count,
            e.crypt_validation.room_count,
            e.crypt_validation.destructible_prop_count,
            e.crypt_validation.min_doorway_separation_mm as f64 * 0.001,
            if e.passed { "PASS" } else { "FAIL" },
        );
    }

    let md1 = rep1.render_markdown();
    let md2 = rep2.render_markdown();
    let md_byte_exact = md1 == md2;

    println!(
        "M106_OUTER_BOSSES_CRYPTS_SUMMARY : all_passed={} | det_2x2={} | md_byte_exact={} | cities={}/{} | bosses={}/{} (phases={}) | crypts={}/{} (rooms={}, props={}) | skilled={} vs novice={} | min_arena_r={:.2}m | min_depth={:.2}m | min_door_sep={:.2}m | neg_6of6={} | elapsed={elapsed_ms:.2} ms | hash={}",
        rep1.all_passed,
        determinism_ok,
        md_byte_exact,
        rep1.cities_passed,
        rep1.cities_total,
        rep1.bosses_passed,
        rep1.cities_total,
        rep1.total_boss_phases,
        rep1.crypts_passed,
        rep1.cities_total,
        rep1.total_subterranean_rooms,
        rep1.total_destructible_props,
        CompletionRollup::fmt_pct_x10(rep1.skilled_win_rate_mean_bps),
        CompletionRollup::fmt_pct_x10(rep1.novice_win_rate_mean_bps),
        rep1.min_arena_radius_mm as f64 * 0.001,
        rep1.min_crypt_depth_mm as f64 * 0.001,
        rep1.min_doorway_separation_mm as f64 * 0.001,
        rep1.negative_controls.all_passed,
        rep1.state_hash.short_hex(),
    );

    let out_dir = repo_root.join("reports/bevy_showcase");
    std::fs::create_dir_all(&out_dir).expect("failed to create reports/bevy_showcase directory");
    let md_path = out_dir.join("M106_OUTER_BOSSES_CRYPTS_AUDIT.md");
    std::fs::write(&md_path, &md1)
        .expect("failed to write reports/bevy_showcase/M106_OUTER_BOSSES_CRYPTS_AUDIT.md");
    println!(
        "[m106_outer_bosses_crypts_audit] Report written: {}",
        md_path.display()
    );

    assert!(
        rep1.all_passed && determinism_ok && md_byte_exact,
        "M106 outer bosses & secret crypts audit failed invariants (all_passed={}, det_2x2={}, md_byte_exact={})!",
        rep1.all_passed,
        determinism_ok,
        md_byte_exact,
    );
}

fn run_m97_gap_audit_suite(repo_root: &std::path::Path) {
    println!("\n=== M97-M101 Report-70 Unified Progress & Gap-Aware Completion Ledger (SSOT) ===");
    let snap = UnifiedProgressSnapshot::canonical();
    let roll = &snap.rollup;
    for p in snap.pillars {
        println!(
            "  [{:<8}] {:<24} | Breadth={:>5} | Depth={:>5} | Eff={:>5} | Gap=-{:>5} | {}",
            p.severity.label_en(),
            p.code,
            CompletionRollup::fmt_pct_x10(p.breadth_bps),
            CompletionRollup::fmt_pct_x10(p.depth_bps),
            CompletionRollup::fmt_pct_x10(p.effective_bps()),
            CompletionRollup::fmt_pct_x10(p.depth_gap_bps()),
            p.open_gaps_en,
        );
    }
    println!(
        "M97_GAP_SUMMARY : milestone={} | geo={} ({}/{}) | honest_overall={} ({}bps) | unclosed_gap={} | breadth_mean={} | depth_mean={} | worst3_tail={} | proxy_inflation=+{} | crit={} high={} mod={} | hash={}",
        snap.milestone_tag,
        CompletionRollup::fmt_pct_x10(snap.geo_coverage_bps),
        snap.geo_circuits_full,
        snap.geo_circuits_total,
        CompletionRollup::fmt_pct_x10(roll.honest_overall_bps),
        roll.honest_overall_bps,
        CompletionRollup::fmt_pct_x10(roll.unclosed_gap_bps),
        CompletionRollup::fmt_pct_x10(roll.breadth_mean_bps),
        CompletionRollup::fmt_pct_x10(roll.depth_mean_bps),
        CompletionRollup::fmt_pct_x10(roll.worst3_depth_bps),
        CompletionRollup::fmt_pct_x10(roll.proxy_inflation_bps),
        roll.critical_gap_count,
        roll.high_gap_count,
        roll.moderate_gap_count,
        snap.state_hash_hex(),
    );
    let out_dir = repo_root.join("reports/bevy_showcase");
    std::fs::create_dir_all(&out_dir).expect("failed to create reports/bevy_showcase directory");

    let md_path = out_dir.join("M97_GAP_COMPLETION_LEDGER.md");
    std::fs::write(&md_path, snap.to_markdown())
        .expect("failed to write M97_GAP_COMPLETION_LEDGER.md");
    println!(
        "[unified_progress] Markdown written : {}",
        md_path.display()
    );

    let json_path = out_dir.join("UNIFIED_PROGRESS_SNAPSHOT.json");
    std::fs::write(&json_path, snap.to_json())
        .expect("failed to write UNIFIED_PROGRESS_SNAPSHOT.json");
    println!(
        "[unified_progress] JSON written     : {}",
        json_path.display()
    );
}

fn run_m80_combat_critic_suite() {
    println!("\n=== M80 Tiered Wuxia Legends Boss Gauntlet & Sekiro/Wukong ACT Combat Critic ===");
    let t0 = Instant::now();
    let rep = evaluate_m80_boss_gauntlet_critic();
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1_000.0;
    for d in &rep.duels {
        println!(
            "  [T{}] {:<16} ({}) | phases={}/{} | novice_win={}({}t) | skilled_win={}({}t,hp={}) | def={} mik={} vlt={} cln={} see={} f3={} db={} | viol={} | hash={}",
            d.boss.tier(),
            d.boss.name_zh(),
            d.boss.lineage().label_zh(),
            d.phases_reached,
            d.boss.max_phases(),
            d.novice_won,
            d.novice_ticks,
            d.skilled_won,
            d.skilled_ticks,
            d.skilled_hp_left,
            d.skilled_deflects,
            d.skilled_mikiri,
            d.skilled_vaults,
            d.skilled_shadow_clones,
            d.skilled_see_throughs,
            d.skilled_focus_smashes,
            d.skilled_deathblows,
            d.arena_bounds_violations,
            d.state_hash.short_hex(),
        );
    }
    println!(
        "M80_COMBAT_SUMMARY : skilled={}/6 novice={}/6 curve={} act_all={} zero_viol={} | choreo={:.2} physics={:.2} martial={:.2} cultural={:.2} | elapsed={:.1} ms | hash={}",
        rep.skilled_clears,
        rep.novice_clears,
        rep.difficulty_curve_monotone,
        rep.all_act_mechanics_verified,
        rep.zero_physics_violations,
        rep.choreography_score,
        rep.physics_hitbox_score,
        rep.martial_arts_score,
        rep.cultural_wuxia_score,
        elapsed_ms,
        rep.combined_hash.short_hex(),
    );
    assert!(
        rep.skilled_clears == 6
            && rep.difficulty_curve_monotone
            && rep.all_act_mechanics_verified
            && rep.zero_physics_violations,
        "M80 Tiered Wuxia Boss Gauntlet & ACT Combat Critic failed core invariants!"
    );
}

fn run_m68_city_arch_critic_suite(content: &ContentRegistry) {
    println!(
        "\n=== M68 City Planner & Architectural Critic (DSM Structural FEM + Post-Assembly SceneBvh) ==="
    );
    let mut rng = RngService::new(6800);
    let atlas = SongRegionAtlas::generate(6800, 1_200, content);
    let scene = SettlementScene::build_qinghe(&mut rng);
    let rep = run_city_arch_critic(&scene, &atlas);
    for a in &rep.axes {
        println!(
            "  [{}] {:<24} ({}) | score={:>5.2}% | {}",
            if a.passed { "PASS" } else { "FAIL" },
            a.axis.code(),
            a.axis.title_zh(),
            f32::from(a.score_bps) * 0.01,
            a.observation,
        );
        for r in &a.failure_reasons {
            println!("      -> FAILURE: {r}");
        }
    }
    println!("  --- Direct Stiffness Structural FEM Breakdown ---");
    for s in &rep.structural_results {
        println!(
            "    [{}] {:<28} | span={:>4.1}m | max_sag={:>5.2}mm | FoS={:>5.2} | solve={:>5.1} us",
            if s.passed { "PASS" } else { "FAIL" },
            s.name,
            s.span_m,
            s.max_deflection_mm,
            s.min_fos,
            s.solve_us,
        );
    }
    println!(
        "M68_CITY_ARCH_SUMMARY : {}/{} PASS | neg_ctrl_rejected={} | bvh={}parts({:.2}ms) | overall={:.2}% | elapsed={:.1} ms | hash={}",
        rep.passed_count,
        rep.total_count,
        rep.negative_control_rejected,
        rep.bvh_part_count,
        rep.bvh_build_ms + rep.bvh_overlap_ms,
        f32::from(rep.overall_score_bps) * 0.01,
        rep.elapsed_ms,
        rep.report_hash.short_hex(),
    );
    assert!(
        rep.passed_count == rep.total_count && rep.negative_control_rejected,
        "M68 City Planner & Architectural Critic must pass all {} axes and reject floating-eave negative control!",
        rep.total_count
    );
}

fn run_m67_anthro_critic_suite() {
    println!(
        "\n=== M67 Anthropological, Ethical & Historical Living-Character Daily-Life Critic ==="
    );
    let rep = run_anthro_ethic_living_audit(6700);
    for p in &rep.pillars {
        println!(
            "  [{}] {:<28} ({}) | score={:>5.2}% | {}",
            if p.passed { "PASS" } else { "FAIL" },
            p.pillar.code(),
            p.pillar.title_zh(),
            f32::from(p.score_bps) * 0.01,
            p.observation,
        );
        for reason in &p.failure_reasons {
            println!("      -> FAILURE: {reason}");
        }
    }
    println!(
        "M67_ANTHRO_SUMMARY : {}/{} PASS | overall={:.2}% | elapsed={:.1} ms | hash={}",
        rep.passed_count,
        rep.total_count,
        f32::from(rep.overall_score_bps) * 0.01,
        rep.elapsed_ms,
        rep.report_hash.short_hex(),
    );
    assert_eq!(
        rep.passed_count, rep.total_count,
        "M67 Anthropological, Ethical & Historical Living-Character Critic must pass all {} pillars!",
        rep.total_count
    );
}

fn run_m53_domain_audit_suite() {
    println!("\n=== M53 Domain-Expertise Reality Check & 5-Axis Pareto Balance Audit ===");
    let rep = run_domain_reality_audit(5300);
    for c in &rep.checks {
        println!(
            "  [{}] {:<18} ({}) | score={:>5.2}% | {} | trade-off: {}",
            if c.passed { "PASS" } else { "FAIL" },
            c.discipline.code(),
            c.discipline.title_zh(),
            f32::from(c.score_bps) * 0.01,
            c.observation,
            c.trade_off_note
        );
    }
    println!(
        "M53_DOMAIN_SUMMARY : {}/{} PASS | overall={:.2}% | elapsed={:.1} ms | hash={}",
        rep.passed_count,
        rep.total_count,
        f32::from(rep.overall_score_bps) * 0.01,
        rep.elapsed_ms,
        rep.report_hash.short_hex()
    );
    assert_eq!(
        rep.passed_count, rep.total_count,
        "M53 Domain-Expertise Reality Check must pass all {} disciplines!",
        rep.total_count
    );
}

fn run_m50_playtest_suite() {
    println!(
        "\n=== M50/M55/M58/M61 Autonomous Long-Horizon Gameplay Testing & Defect-Hunter (9 Personas, 144,000 Ticks) ==="
    );
    let t0 = Instant::now();
    let rep = run_m50_autonomous_playtest_suite(5000, 1);
    let ms = t0.elapsed().as_secs_f64() * 1_000.0;
    for pr in &rep.persona_reports {
        println!(
            "  [{}] {:<25} ({}) | ticks={:>5} | reg={:>2} | skills={:>3} | act={:>3} | saves={} | summits={:#06b} | tombs={} | wx={:>2} | boss={:>2} | voy={:>2} | fest={:#06b} | peaks(vfx={} aud={} dec={} proj={} log={} tr={}) | defects={} | hash={}",
            if pr.defects.is_empty() {
                "PASS"
            } else {
                "BUG!"
            },
            pr.persona.code(),
            pr.persona.name_zh(),
            pr.ticks_executed,
            pr.regions_visited,
            pr.skills_fired,
            pr.activities_triggered,
            pr.save_roundtrips_checked,
            pr.summits_reached_mask,
            pr.tomb_entries_total,
            pr.weather_transitions_seen,
            pr.mountain_trial_clears,
            pr.voyages_completed,
            pr.festivals_mask,
            pr.peak_vfx_len,
            pr.peak_audio_len,
            pr.peak_decal_len,
            pr.peak_proj_len,
            pr.peak_log_len,
            pr.peak_transit_len,
            pr.defects.len(),
            pr.final_hash.short_hex(),
        );
        for d in &pr.defects {
            println!(
                "      -> REPRO CAPSULE: tick={} oracle={} region={} pos={:?} elev={} floor={} | {}",
                d.tick,
                d.oracle.code(),
                d.region_zh,
                d.pos_mm,
                d.elevation_mm,
                d.floor_level,
                d.detail
            );
        }
    }
    println!(
        "M50_PLAYTEST_SUMMARY : {} total ticks in {ms:.1} ms ({:.0} ticks/s) | defects={} | det={} | hash={}",
        rep.total_ticks,
        rep.total_ticks as f64 / (ms / 1_000.0).max(1e-6),
        rep.total_defects,
        rep.determinism_verified,
        rep.suite_hash.short_hex()
    );
    assert!(
        rep.determinism_verified && rep.total_defects == 0,
        "M50 Long-Horizon Autonomous Playtest exposed {} defect(s)!",
        rep.total_defects
    );
}

fn run_m49_exam_suite() {
    println!("\n=== M49 Lore & Biopic Narrative-Driven Life-Exploration Examination ===");
    let t0 = Instant::now();
    let rep = run_m49_narrative_life_exam(4900);
    let ms = t0.elapsed().as_secs_f64() * 1_000.0;
    for chk in &rep.checks {
        println!(
            "  [{}] #{} {:<36} | {} | {}",
            if chk.passed { "PASS" } else { "FAIL" },
            chk.id,
            chk.code,
            chk.title_zh,
            chk.evidence
        );
    }
    println!(
        "M49_EXAM_SUMMARY : {}/{} PASS | elapsed={ms:.2} ms | hash={}",
        rep.passed_count,
        rep.total_checks,
        rep.exam_state_hash.short_hex()
    );
    assert!(
        rep.all_passed,
        "M49 Narrative Life Examination must pass 8/8"
    );
}

fn run_m46_perf_suite() {
    println!("\n=== M46 Continuous Performance Pass: Autonomous Living Cohort Parallelism ===");
    let hw_threads = std::thread::available_parallelism()
        .map(std::num::NonZeroUsize::get)
        .unwrap_or(8)
        .min(16);
    for &(residents, days) in &[(2_000usize, 365u16), (10_000usize, 365u16)] {
        let t_sc = Instant::now();
        let r_sc = run_coupled_song_cohort(residents, days, 42, Some((120, 160)));
        let ms_sc = t_sc.elapsed().as_secs_f64() * 1_000.0;

        let t_par = Instant::now();
        let r_par =
            run_coupled_song_cohort_parallel(residents, days, 42, Some((120, 160)), hw_threads);
        let ms_par = t_par.elapsed().as_secs_f64() * 1_000.0;
        assert_eq!(
            r_sc, r_par,
            "M46 parallel cohort must match scalar bit-exact"
        );

        let total_rd = r_par.total_resident_days as f64;
        let mrd_s = (total_rd / 1_000_000.0) / (ms_par / 1_000.0).max(1e-9);
        println!(
            "DESIRING_COHORT ({residents:>5} x {days}d = {:>7} rd): 1T={ms_sc:>6.2} ms | {hw_threads}T_prepared={ms_par:>5.2} ms | speedup={:.2}x | {mrd_s:.2}M rd/s | pod={}B | H={:.3}b | viol={} | hash={} [bit-exact OK]",
            r_par.total_resident_days,
            ms_sc / ms_par.max(1e-6),
            r_par.pod_bytes,
            f64::from(r_par.shannon_entropy_x1000) / 1_000.0,
            r_par.commonsense_violations,
            r_par.state_hash.short_hex(),
        );
    }
}

fn median_ms(rounds: usize, mut f: impl FnMut()) -> f64 {
    for _ in 0..2 {
        f();
    }
    let mut t = Vec::with_capacity(rounds);
    for _ in 0..rounds {
        let t0 = Instant::now();
        f();
        t.push(t0.elapsed().as_secs_f64() * 1_000.0);
    }
    t.sort_by(f64::total_cmp);
    t[rounds / 2]
}

fn run_m38_frontier_suite() {
    println!("\n=== M38 Ancient High-Perf Languages, Exotic ISA & 20M Song Empire Frontier ===");

    // 1. AVX-512 VBMI `vpermb` (64-byte Song trait/biome LUT x 102,400 agents)
    let n_lut = 102_400usize;
    let mut lut = [0u8; 64];
    for (i, v) in lut.iter_mut().enumerate() {
        *v = (mix_u64(0x5B17_0000 ^ i as u64) & 0xFF) as u8;
    }
    let ids: Vec<u8> = (0..n_lut)
        .map(|i| (mix_u64(0x5B17_1111 ^ i as u64) & 63) as u8)
        .collect();
    let mut o_fast = vec![0u8; n_lut];
    let mut o_sc = vec![0u8; n_lut];
    lut64_remap_u8(&ids, &lut, &mut o_fast);
    lut64_remap_u8_scalar(&ids, &lut, &mut o_sc);
    assert_eq!(o_fast, o_sc);
    let us_lut_sc = median_ms(41, || {
        lut64_remap_u8_scalar(black_box(&ids), black_box(&lut), &mut o_sc)
    }) * 1_000.0;
    let us_lut_vbmi = median_ms(41, || {
        lut64_remap_u8(black_box(&ids), black_box(&lut), &mut o_fast)
    }) * 1_000.0;
    println!(
        "LUT64_VPERMB (102,400 B)  : scalar={us_lut_sc:.2} us | avx512_vbmi={us_lut_vbmi:.2} us | speedup={:.2}x [bit-exact OK]",
        us_lut_sc / us_lut_vbmi.max(1e-6)
    );

    // 2. AVX-512 VNNI `vpdpbusd` (64->64->32->8 INT8 micro-MLP x 4,096 NPCs)
    let n_mlp = 4_096usize;
    let mut xs = vec![[0u8; 64]; n_mlp];
    for (i, row) in xs.iter_mut().enumerate() {
        for (c, v) in row.iter_mut().enumerate() {
            *v = (mix_u64((i as u64) * 131 + c as u64) & 127) as u8;
        }
    }
    let mut w1 = [[0i8; 64]; 64];
    let mut w2 = [[0i8; 64]; 32];
    let mut w3 = [[0i8; 32]; 8];
    for (r, row) in w1.iter_mut().enumerate() {
        for (c, val) in row.iter_mut().enumerate() {
            *val = ((mix_u64((r * 97 + c) as u64) % 21) as i8) - 10;
        }
    }
    for (r, row) in w2.iter_mut().enumerate() {
        for (c, val) in row.iter_mut().enumerate() {
            *val = ((mix_u64((r * 113 + c + 9000) as u64) % 21) as i8) - 10;
        }
    }
    for (r, row) in w3.iter_mut().enumerate() {
        for (c, val) in row.iter_mut().enumerate() {
            *val = ((mix_u64((r * 127 + c + 19000) as u64) % 21) as i8) - 10;
        }
    }
    let mut m_fast = vec![[0i32; 8]; n_mlp];
    let mut m_sc = vec![[0i32; 8]; n_mlp];
    mlp64_int8_score(&xs, &w1, &w2, &w3, &mut m_fast);
    mlp64_int8_score_scalar(&xs, &w1, &w2, &w3, &mut m_sc);
    assert_eq!(m_fast, m_sc);
    let ns_mlp_sc = median_ms(21, || {
        mlp64_int8_score_scalar(
            black_box(&xs),
            black_box(&w1),
            black_box(&w2),
            black_box(&w3),
            &mut m_sc,
        )
    }) * 1_000_000.0
        / n_mlp as f64;
    let ns_mlp_vnni = median_ms(21, || {
        mlp64_int8_score(
            black_box(&xs),
            black_box(&w1),
            black_box(&w2),
            black_box(&w3),
            &mut m_fast,
        )
    }) * 1_000_000.0
        / n_mlp as f64;
    println!(
        "MLP64_VNNI (6,400 params) : scalar={ns_mlp_sc:.1} ns/eval | avx512_vnni={ns_mlp_vnni:.1} ns/eval | speedup={:.2}x [bit-exact OK]",
        ns_mlp_sc / ns_mlp_vnni.max(1e-6)
    );

    // 3. Homoiconic Lisp S-Expr AOT `const` Rust vs Forth-style Stack Bytecode VM (100,000 tuples x 14 clauses)
    let n_rules = 100_000usize;
    let mut sp = vec![0u64; n_rules];
    let mut gm = vec![0u64; n_rules];
    let mut act = vec![0u64; n_rules];
    let mut env = vec![0u64; n_rules];
    for i in 0..n_rules {
        let h = mix_u64(0x1159_0000 ^ i as u64);
        sp[i] = h & 0x7FF;
        gm[i] = (h >> 12) & 0x3F;
        act[i] = (h >> 20) & 0xFFF;
        env[i] = (h >> 36) & 0xFF;
    }
    let mut r_aot = vec![0i32; n_rules];
    let mut r_vm = vec![0i32; n_rules];
    eval_song_soft_batch_aot(&sp, &gm, &act, &env, &mut r_aot);
    eval_song_soft_batch_vm(&sp, &gm, &act, &env, &mut r_vm);
    assert_eq!(r_aot, r_vm);
    let ns_vm = median_ms(19, || {
        eval_song_soft_batch_vm(
            black_box(&sp),
            black_box(&gm),
            black_box(&act),
            black_box(&env),
            &mut r_vm,
        )
    }) * 1_000_000.0
        / n_rules as f64;
    let ns_aot = median_ms(31, || {
        eval_song_soft_batch_aot(
            black_box(&sp),
            black_box(&gm),
            black_box(&act),
            black_box(&env),
            &mut r_aot,
        )
    }) * 1_000_000.0
        / n_rules as f64;
    println!(
        "LISP_AOT vs FORTH_VM (14c): forth_vm={ns_vm:.2} ns/tuple | lisp_aot={ns_aot:.2} ns/tuple | speedup={:.2}x [bit-exact OK]",
        ns_vm / ns_aot.max(1e-6)
    );

    // 4. BinaryHeap vs O(1) Hashed Timing Wheel (1,000,000 pending events, 25,000 pop+push/step)
    let mut heap = BinaryHeap::with_capacity(1_050_000);
    for i in 0..1_000_000u64 {
        heap.push(Reverse((1 + (i % 4096), i, (i as u32) % 20_000_000)));
    }
    let mut seq = 1_000_000u64;
    let ms_heap = median_ms(7, || {
        let mut s = 0u64;
        for _ in 0..25_000 {
            if let Some(Reverse((t, _, aid))) = heap.pop() {
                s = s.wrapping_add(u64::from(aid));
                seq += 1;
                heap.push(Reverse((t + 2048, seq, aid)));
            }
        }
        black_box(s);
    });
    let mut wheel = HashedTimingWheel::new(4096);
    for i in 0..1_000_000u64 {
        wheel.push(0, i & 4095, (i as u32) % 20_000_000);
    }
    let mut wt = 0u64;
    let mut buf = Vec::with_capacity(32_768);
    let ms_wheel = median_ms(11, || {
        let mut s = 0u64;
        let mut done = 0usize;
        while done < 25_000 {
            wheel.drain_due(wt, &mut buf);
            let nt = wt + 2048;
            for &aid in &buf {
                s = s.wrapping_add(u64::from(aid));
                wheel.push(wt, nt, aid);
                done += 1;
            }
            wt += 1;
        }
        black_box(s);
    });
    println!(
        "EVENT_Q (1M pending, 25K) : binary_heap={ms_heap:.3} ms | timing_wheel={ms_wheel:.3} ms | speedup={:.2}x",
        ms_heap / ms_wheel.max(1e-6)
    );

    // 5. Hyper-Scale Persistent Northern Song Empire (`1M` & `20M` residents @ 32 B/resident + CSR + Timing Wheel)
    for &(pop, ev_per_tick) in &[(1_000_000usize, 2_500usize), (20_000_000usize, 10_000usize)] {
        let t0 = Instant::now();
        let mut emp = CompactSongEmpireSoa::generate(pop, ev_per_tick);
        let init_ms = t0.elapsed().as_secs_f64() * 1_000.0;
        let ram_mb = emp.dense_soa_bytes() as f64 / (1024.0 * 1024.0);
        let tick_ms = median_ms(21, || {
            black_box(emp.step_hyper_tick(0, 0));
        });
        let headroom = (1.0 - tick_ms / 16.667) * 100.0;
        println!(
            "SONG_EMPIRE ({pop:>10}) : ram={ram_mb:>5.1} MiB (32 B/res) | init={init_ms:>6.1} ms | 1T_tick={tick_ms:.3} ms | 60Hz_headroom={headroom:.1}%"
        );
    }
}
