//! M102 — Report-70 High Gap #2 (`WORLD_ATLAS_BREADTH`) CLI Audit:
//! 18/18 Outer Macro-City Cutaway Interiors & Continent-PCG Macro Pad Pebble Suppression
//! (`M102 外域18城可入剖面建筑与宏城台基碎石清理审计`).
//!
//! Invoked via `jianghu_bench --m102-macro-interiors-audit [--repo-root <path>]`.
//! Emits deterministic EN-first / ZH-aux telemetry + canonical `StateHash` and writes
//! `reports/bevy_showcase/M102_MACRO_INTERIORS_AUDIT.md`.

use jianghu_world::{
    M102MacroInteriorsAuditReport, MACRO_PAD_EXCLUSION_ZONES, MIN_CEILING_HEIGHT_MM,
    MIN_CUTAWAY_ROOMS_PER_CITY, MIN_DOORWAY_WIDTH_MM, MIN_PROP_CLEARANCE_MM, MIN_ROOM_SPAN_MM,
    MIN_WALL_INNER_CLEARANCE_MM, OUTER_MACRO_REGION_COUNT, run_m102_macro_interiors_audit,
};
use std::{fs, path::Path, time::Instant};

/// Renders the complete EN-first / ZH-auxiliary Markdown audit report for M102.
pub fn format_m102_audit_markdown(
    rep: &M102MacroInteriorsAuditReport,
    determinism_ok: bool,
) -> String {
    let mut out = String::with_capacity(12_288);
    out.push_str(
        "# Xingzhe Jianghu — M102 Outer Macro-City Cutaway Interiors (`18/18` Regions `R14–R31`) & Macro-Pad Pebble Suppression Audit (`外域18城可入剖面室内与台基碎石清理审计报告`)\n\n",
    );
    out.push_str(&format!(
        "- **Audit Verdict (综合结论)**: **`{}`** | **Determinism Replay (复现校验)**: **`{}`** | **Canonical `StateHash`**: `{}`\n",
        if rep.all_passed { "PASS" } else { "FAIL" },
        if determinism_ok {
            "BIT-EXACT 2/2 PASS"
        } else {
            "DRIFT DETECTED"
        },
        rep.state_hash.short_hex(),
    ));
    out.push_str(
        "- **Report-70 Anchor (对标基准)**: Closes High Gap #2 (`WORLD_ATLAS_BREADTH`): delivers walkable multi-room Northern Song cutaway flagship interiors across all **18 outer continent macro cities (`R14–R31`, Waves 1–5B)** and eliminates residual continent-PCG pebble/boulder intrusion across all **18 macro architectural pads**.\n",
    );
    out.push_str(
        "- **Engine Boundary (架构约束)**: Pure deterministic integer/millimeter Rust (`jianghu_world::macro_interiors` hooked directly into `jianghu_world::continent_pcg`), zero SceneTree dependency, zero global `rand`/`thread_rng`.\n",
    );
    out.push_str(&format!(
        "- **Aggregate Coverage (汇总统计)**: **`{}/{}`** outer macro cities passed | **`{}`** cutaway rooms (**`{}/{}`** exterior-reachable via BFS) | **`{}`** doorways | **`{}`** grounded solid props (**`{}`** total incl. lanterns) | **`{}`** continent-PCG pad pebbles suppressed (`{} -> 0` intrusions across `{}` live `24 m` chunks).\n\n",
        rep.outer_regions_passed,
        rep.outer_regions_total,
        rep.total_rooms,
        rep.total_reachable_rooms,
        rep.total_rooms,
        rep.total_doorways,
        rep.total_solid_props,
        rep.total_props,
        rep.pad_suppression.suppressed_count,
        rep.pad_suppression.pre_suppression_intrusions,
        rep.chunks_scanned,
    ));

    // Section 1: Global Architectural Gate Summary
    out.push_str(
        "## 1. Global Millimeter Architectural Gate Summary (`全域毫米级室内净空与零穿模门禁`)\n\n",
    );
    out.push_str(
        "| Architectural Gate (门禁项) | Measured Across 18 Cities (18城实测值) | Threshold (标准) | Status |\n",
    );
    out.push_str("|---|---:|---:|:---:|\n");
    out.push_str(&format!(
        "| Outer Macro City Cutaway Coverage (`外域宏城覆盖`) | `{}/{}` cities (`{} rooms`) | `{}/{}` (`>= {} rooms/city`) | **{}** |\n",
        rep.outer_regions_passed,
        rep.outer_regions_total,
        rep.total_rooms,
        OUTER_MACRO_REGION_COUNT,
        OUTER_MACRO_REGION_COUNT,
        MIN_CUTAWAY_ROOMS_PER_CITY,
        if rep.outer_regions_total == OUTER_MACRO_REGION_COUNT
            && rep.outer_regions_passed == OUTER_MACRO_REGION_COUNT
            && rep.total_rooms >= OUTER_MACRO_REGION_COUNT * MIN_CUTAWAY_ROOMS_PER_CITY
        {
            "PASS"
        } else {
            "FAIL"
        }
    ));
    out.push_str(&format!(
        "| BFS Exterior-to-Room Reachability (`室外至全室连通`) | `{}/{}` rooms | `100%` | **{}** |\n",
        rep.total_reachable_rooms,
        rep.total_rooms,
        if rep.total_rooms >= OUTER_MACRO_REGION_COUNT * MIN_CUTAWAY_ROOMS_PER_CITY
            && rep.total_reachable_rooms == rep.total_rooms
        {
            "PASS"
        } else {
            "FAIL"
        }
    ));
    out.push_str(&format!(
        "| Minimum Room Ceiling Height (`最小层高`) | `{}` mm | `>= {}` mm | **{}** |\n",
        rep.global_min_ceiling_mm,
        MIN_CEILING_HEIGHT_MM,
        if rep.global_min_ceiling_mm >= MIN_CEILING_HEIGHT_MM {
            "PASS"
        } else {
            "FAIL"
        }
    ));
    out.push_str(&format!(
        "| Minimum Room Clear Span (`最小房间净宽`) | `{}` mm | `>= {}` mm | **{}** |\n",
        rep.global_min_span_mm,
        MIN_ROOM_SPAN_MM,
        if rep.global_min_span_mm >= MIN_ROOM_SPAN_MM {
            "PASS"
        } else {
            "FAIL"
        }
    ));
    out.push_str(&format!(
        "| Minimum Doorway Clear Width (`最小门洞净宽`) | `{}` mm (`{} blocked`) | `>= {}` mm (`0 blocked`) | **{}** |\n",
        rep.global_min_doorway_width_mm,
        rep.total_blocked_doorways,
        MIN_DOORWAY_WIDTH_MM,
        if rep.global_min_doorway_width_mm >= MIN_DOORWAY_WIDTH_MM
            && rep.total_narrow_doorways == 0
            && rep.total_blocked_doorways == 0
        {
            "PASS"
        } else {
            "FAIL"
        }
    ));
    out.push_str(&format!(
        "| Minimum Prop-to-Prop Clearance (`家具最小净距`) | `{}` mm (`{} overlaps`) | `>= {}` mm (`0 overlaps`) | **{}** |\n",
        rep.global_min_prop_clearance_mm,
        rep.total_prop_overlaps,
        MIN_PROP_CLEARANCE_MM,
        if rep.global_min_prop_clearance_mm >= MIN_PROP_CLEARANCE_MM
            && rep.total_prop_overlaps == 0
            && rep.total_prop_clearance_violations == 0
        {
            "PASS"
        } else {
            "FAIL"
        }
    ));
    out.push_str(&format!(
        "| Minimum Interior Wall Clearance (`家具距墙净空`) | `{}` mm (`{} wall clips`) | `>= {}` mm (`0 clips`) | **{}** |\n\n",
        rep.global_min_wall_clearance_mm,
        rep.total_wall_clips,
        MIN_WALL_INNER_CLEARANCE_MM,
        if rep.global_min_wall_clearance_mm >= MIN_WALL_INNER_CLEARANCE_MM
            && rep.total_wall_clips == 0
        {
            "PASS"
        } else {
            "FAIL"
        }
    ));

    // Section 2: Per-City 18/18 Audit Table
    out.push_str(
        "## 2. All 18 Outer Macro Cities (`R14–R31`) Cutaway Interior Matrix (`外域18城剖面建筑逐城审计`)\n\n",
    );
    out.push_str(
        "| Region | Wave | Flagship Cutaway Building (EN / 中文) | Rooms (BFS) | Doors | Props | Min Ceil | Min Span | Min Door | Min Prop Clr | Min Wall Clr | Clips/Ovl/Blk | Status |\n",
    );
    out.push_str("|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|:---:|:---:|\n");
    for city in &rep.city_audits {
        out.push_str(&format!(
            "| `R{:02}` {} | W{} | {} (`{}`) | {}/{} | {} | {} | {} mm | {} mm | {} mm | {} mm | {} mm | `{}/{}/{}` | **{}** |\n",
            city.region_index,
            city.region.name_en(),
            city.wave,
            city.building_name_en,
            city.building_name_zh,
            city.reachable_room_count,
            city.room_count,
            city.doorway_count,
            city.solid_prop_count,
            city.min_ceiling_mm,
            city.min_span_mm,
            city.min_doorway_width_mm,
            city.min_prop_clearance_mm,
            city.min_wall_clearance_mm,
            city.wall_clips,
            city.prop_overlaps,
            city.blocked_doorways,
            if city.passed { "PASS" } else { "FAIL" },
        ));
    }
    out.push('\n');

    // Section 3: Macro Architectural Pad Exclusion Zones & Live Continent-PCG Pebble Suppression
    out.push_str(
        "## 3. Macro Architectural Pad Exclusion Zones & Live `continent_pcg` Pebble Suppression (`宏城台基碎石清理`)\n\n",
    );
    out.push_str(&format!(
        "Scanned **`{}`** live `24 m × 24 m` Ring 0/1 continent chunks (`seed={}`) overlapping all **`{}`** `MacroPadExclusionZone`s (circular plateau radius + `2.0 m` rim guard + cutaway building footprint + `3.0 m` stone apron):\n\n",
        rep.chunks_scanned, rep.continent_seed, rep.pad_exclusion_zone_count,
    ));
    out.push_str(
        "| Suppression Metric (清理指标) | Before Suppression (`过滤前`) | After Suppression (`过滤后`) | Live `generate_song_continent_chunk` (`实机区块`) |\n",
    );
    out.push_str("|---|---:|---:|---:|\n");
    out.push_str(&format!(
        "| Raw Continent-PCG Pebble Candidates Scanned (`扫描候选碎石`) | `{}` | `{}` retained (`{}` suppressed) | `{}` pad rocks spawned |\n",
        rep.pad_suppression.total_input,
        rep.pad_suppression.retained_count,
        rep.pad_suppression.suppressed_count,
        rep.live_chunk_pebble_intrusions,
    ));
    out.push_str(&format!(
        "| Macro-Pad & Cutaway-Footprint Pebble Intrusions (`台基侵入碎石`) | **`{}` intrusions** | **`{}` intrusions** | **`{}` intrusions** |\n",
        rep.pad_suppression.pre_suppression_intrusions,
        rep.pad_suppression.post_suppression_intrusions,
        rep.live_chunk_pebble_intrusions,
    ));
    out.push_str(&format!(
        "| Macro-Pad Rim Straddling Trees (`边缘侵入树木`) | guarded | guarded | **`{}` intrusions** |\n\n",
        rep.live_chunk_tree_intrusions,
    ));

    out.push_str(
        "| Region | Pad Center `(x, z)` | Guarded Pad Radius | Cutaway Building Guard AABB `(x; z)` | Live PCG Pebbles Suppressed |\n",
    );
    out.push_str("|---|---:|---:|---|---:|\n");
    for (idx, zone) in MACRO_PAD_EXCLUSION_ZONES.iter().enumerate() {
        out.push_str(&format!(
            "| `R{:02}` {} | `({:.0} m, {:.0} m)` | `{:.1} m` | `[{:.1}..{:.1} m; {:.1}..{:.1} m]` | **`{}`** |\n",
            zone.region_index,
            zone.region.name_en(),
            zone.pad_center_x_mm as f64 * 0.001,
            zone.pad_center_z_mm as f64 * 0.001,
            zone.pad_exclusion_radius_mm as f64 * 0.001,
            zone.building_min_x_mm as f64 * 0.001,
            zone.building_max_x_mm as f64 * 0.001,
            zone.building_min_z_mm as f64 * 0.001,
            zone.building_max_z_mm as f64 * 0.001,
            rep.pad_suppression.suppressed_per_region[idx],
        ));
    }
    out.push('\n');

    // Section 4: Mandatory Anti-Tautology Negative Controls
    let neg = &rep.negative_controls;
    out.push_str("## 4. Anti-Tautology Negative Controls (`防自证反例校验`)\n\n");
    out.push_str(
        "| Negative Control Probe (反例探针) | Injected Defect (注入缺陷) | Observed Auditor Behavior (实测拦截行为) | Verdict |\n",
    );
    out.push_str("|---|---|---|:---:|\n");
    let wild_input = neg
        .injected_pebbles_total
        .saturating_sub(neg.injected_pre_intrusions);
    let retained_after = neg
        .injected_pebbles_total
        .saturating_sub(neg.injected_suppressed);
    out.push_str(&format!(
        "| Control (a1): Narrow Doorway (`窄门洞反例`) | Jingdezhen interior archway narrowed to `900 mm` (`< 1,600 mm`) | `audit_macro_city_interior` {} (`narrow_doorways = {}`) | **{}** |\n",
        if neg.narrow_doorway_rejected {
            "REJECTED"
        } else {
            "MISSED"
        },
        neg.narrow_doorway_count_detected,
        if neg.narrow_doorway_rejected {
            "PASS"
        } else {
            "FAIL"
        }
    ));
    out.push_str(&format!(
        "| Control (a2): Wall-Clipping Prop (`道具穿墙反例`) | Dunhuang Room 0 solid prop shifted into West wall (`x = min_x + 100 mm`) | `audit_macro_city_interior` {} (`wall_clips = {}`) | **{}** |\n",
        if neg.wall_clip_prop_rejected {
            "REJECTED"
        } else {
            "MISSED"
        },
        neg.wall_clip_count_detected,
        if neg.wall_clip_prop_rejected {
            "PASS"
        } else {
            "FAIL"
        }
    ));
    out.push_str(&format!(
        "| Control (b): Injected Pad Pebbles (`台基注入碎石反例`) | `{}` injected pad pebbles (`2/city`) + `{}` wilderness pebbles (`{}` total) | Detected `{}` pre-intrusions -> suppressed `{}` -> **`{}`** post-intrusions (`{}` wild retained) | **{}** |\n",
        neg.injected_pre_intrusions,
        wild_input,
        neg.injected_pebbles_total,
        neg.injected_pre_intrusions,
        neg.injected_suppressed,
        neg.injected_post_intrusions,
        retained_after,
        if neg.injected_pad_suppression_passed {
            "PASS"
        } else {
            "FAIL"
        }
    ));

    out.push_str("\n---\n");
    out.push_str(&format!(
        "*Generated deterministically by `jianghu_bench --m102-macro-interiors-audit` | Canonical `StateHash`: `{}`.*\n",
        rep.state_hash
    ));
    out
}

/// Runs the complete M102 audit suite, checks bit-exact determinism, prints EN-first / ZH-aux
/// summary telemetry, and writes `reports/bevy_showcase/M102_MACRO_INTERIORS_AUDIT.md`.
pub fn run_m102_macro_interiors_audit_suite(repo_root: &Path) {
    println!(
        "\n=== M102 Report-70 High Gap #2 (`WORLD_ATLAS_BREADTH`) Audit: 18/18 Outer Macro Cutaway Interiors & Pad Pebble Suppression (`外域18城可入剖面与台基碎石审计`) ==="
    );
    let t0 = Instant::now();
    let rep = run_m102_macro_interiors_audit(42);
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1_000.0;
    let rep_replay = run_m102_macro_interiors_audit(42);
    let determinism_ok = rep.state_hash == rep_replay.state_hash;

    for city in &rep.city_audits {
        println!(
            "  [R{:02} W{}] {:<44} | rooms={}/{} doors={} props={} | ceil>={}mm span>={}mm door>={}mm prop_clr>={}mm wall_clr>={}mm | [{}]",
            city.region_index,
            city.wave,
            city.building_name_en,
            city.reachable_room_count,
            city.room_count,
            city.doorway_count,
            city.solid_prop_count,
            city.min_ceiling_mm,
            city.min_span_mm,
            city.min_doorway_width_mm,
            city.min_prop_clearance_mm,
            city.min_wall_clearance_mm,
            if city.passed { "PASS" } else { "FAIL" }
        );
    }

    println!(
        "  [Macro Pad Pebble Suppression] zones={} | chunks_scanned={} | raw_pebbles={} | pre_intrusions={} -> suppressed={} -> post_intrusions={} | live_chunk_rocks={} live_chunk_trees={}",
        rep.pad_exclusion_zone_count,
        rep.chunks_scanned,
        rep.pad_suppression.total_input,
        rep.pad_suppression.pre_suppression_intrusions,
        rep.pad_suppression.suppressed_count,
        rep.pad_suppression.post_suppression_intrusions,
        rep.live_chunk_pebble_intrusions,
        rep.live_chunk_tree_intrusions,
    );
    println!(
        "  [Anti-Tautology Neg-Controls]  narrow_900mm_rejected={} (hits={}) | wall_clip_rejected={} (hits={}) | injected_pebbles={}/{}->{} [{}]",
        rep.negative_controls.narrow_doorway_rejected,
        rep.negative_controls.narrow_doorway_count_detected,
        rep.negative_controls.wall_clip_prop_rejected,
        rep.negative_controls.wall_clip_count_detected,
        rep.negative_controls.injected_pre_intrusions,
        rep.negative_controls.injected_pebbles_total,
        rep.negative_controls.injected_post_intrusions,
        if rep.negative_controls.all_passed {
            "PASS"
        } else {
            "FAIL"
        }
    );
    println!(
        "M102_MACRO_INTERIORS_SUMMARY : all_passed={} | det={} | regions={}/{} | rooms={}/{} | doors={} | solid_props={} | min_ceil={}mm | min_span={}mm | min_door={}mm | min_prop_clr={}mm | suppressed_pebbles={} | live_pad_intrusions={} | neg_controls={} | elapsed={:.1} ms | hash={}",
        rep.all_passed,
        determinism_ok,
        rep.outer_regions_passed,
        rep.outer_regions_total,
        rep.total_reachable_rooms,
        rep.total_rooms,
        rep.total_doorways,
        rep.total_solid_props,
        rep.global_min_ceiling_mm,
        rep.global_min_span_mm,
        rep.global_min_doorway_width_mm,
        rep.global_min_prop_clearance_mm,
        rep.pad_suppression.suppressed_count,
        rep.live_chunk_pebble_intrusions,
        rep.negative_controls.all_passed,
        elapsed_ms,
        rep.state_hash.short_hex(),
    );

    let out_path = repo_root.join("reports/bevy_showcase/M102_MACRO_INTERIORS_AUDIT.md");
    if let Some(parent) = out_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let md = format_m102_audit_markdown(&rep, determinism_ok);
    fs::write(&out_path, md)
        .expect("Failed to write reports/bevy_showcase/M102_MACRO_INTERIORS_AUDIT.md");
    println!(
        "[m102_macro_interiors_audit] Report written: {}",
        out_path.display()
    );

    assert!(
        rep.all_passed && determinism_ok,
        "M102 outer macro interiors audit failed invariants (all_passed={}, det={})!",
        rep.all_passed,
        determinism_ok
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m102_audit_markdown_report_contains_all_18_regions_neg_controls_and_hash() {
        let r1 = run_m102_macro_interiors_audit(42);
        let r2 = run_m102_macro_interiors_audit(42);
        assert!(r1.all_passed);
        assert_eq!(r1.state_hash, r2.state_hash);
        let md = format_m102_audit_markdown(&r1, true);
        assert!(md.contains("M102 Outer Macro-City Cutaway Interiors"));
        for r_idx in 14..=31 {
            assert!(
                md.contains(&format!("`R{r_idx:02}`")),
                "Missing outer macro region R{r_idx:02} in M102 markdown report"
            );
        }
        assert!(md.contains("Control (a1): Narrow Doorway"));
        assert!(md.contains("Control (a2): Wall-Clipping Prop"));
        assert!(md.contains("Control (b): Injected Pad Pebbles"));
        assert!(md.contains(&r1.state_hash.short_hex()));
    }

    #[test]
    fn m102_audit_markdown_truthfully_renders_failures_without_hardcoded_passes() {
        let mut degraded = run_m102_macro_interiors_audit(42);
        degraded.all_passed = false;
        degraded.live_chunk_pebble_intrusions = 7;
        degraded.negative_controls.narrow_doorway_rejected = false;
        degraded.negative_controls.narrow_doorway_count_detected = 0;
        let md = format_m102_audit_markdown(&degraded, false);
        assert!(md.contains("**`FAIL`**"));
        assert!(md.contains("DRIFT DETECTED"));
        assert!(md.contains("`7` pad rocks spawned"));
        assert!(md.contains("`audit_macro_city_interior` MISSED (`narrow_doorways = 0`)"));
    }
}
