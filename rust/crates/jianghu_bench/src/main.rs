//! Standalone performance & determinism verifier for the 100,000+ Song Dynasty simulation.

use jianghu_core::{ContentRegistry, RngService, RngStreamId};
use jianghu_sim::{
    DEFAULT_POPULATION, DT_60HZ_Q16, PlayerIntent, SimWorld, active_backend,
    filter_within_radius_sq, integrate_positions_q16,
    kernels::{
        filter_within_radius_sq_scalar, integrate_positions_q16_scalar, sum_kinetic_energy,
        sum_kinetic_energy_scalar,
    },
};
use jianghu_world::{REGION_AREA_KM2, REGION_SPAN_KM, SongRegionAtlas};
use std::{env, path::PathBuf, time::Instant};

fn main() {
    let mut repo_root = PathBuf::from("..");
    let mut population = DEFAULT_POPULATION;
    let mut ticks = 180u32;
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
}
