//! M104B — Report-70 Law 5 Zero-Recompile Spec-Plane Engine & Camera/Weather Presets CLI Audit
//! (`M104B 零重编译声明式镜头与天时规范审计`).
//!
//! Invoked via `jianghu_bench --m104-spec-plane-audit [--repo-root <path>]`.
//! Parses & validates BOTH canonical JSON specs under `rust/assets/specs/`, benchmarks
//! `1,000` cold hot-reload parse+validate iterations per spec confirming median & mean latency
//! `< 0.500 ms` (`< 500 us`), verifies all `8/8` Report-70 Law 5 safety blocklist rules and
//! `4/4` anti-tautology negative controls, confirms `2/2` bit-exact determinism & `StateHash`,
//! and writes a byte-exact EN-first / ZH-aux `reports/bevy_showcase/M104_SPEC_PLANE_AUDIT.md`.

use jianghu_core::StateHash;
use jianghu_world::{
    SPEC_LATENCY_BUDGET_US, SPEC_SCHEMA_VERSION, SpecHotReloadCache, SpecNegControlSummary,
    SpecPlaneDoc, SpecReloadOutcome, SpecRuleId, SpecViewMode, WorldRegionId, fnv1a_64,
    load_and_validate_spec_bytes, run_spec_plane_negative_controls, validate_spec_doc,
};
use std::{
    collections::HashSet,
    fs,
    hint::black_box,
    path::{Path, PathBuf},
    time::Instant,
};

/// Number of cold parse+validate iterations benchmarked per canonical JSON spec.
pub const M104_BENCH_ITERATIONS: usize = 1_000;
/// Relative path to the curated Song Dynasty camera & weather presets spec.
pub const CAMERA_PRESETS_SPEC_REL: &str = "rust/assets/specs/camera_presets.json";
/// Relative path to the 16-beat M104 Dual-View & Options declarative showcase spec.
pub const M104_SHOWCASE_SPEC_REL: &str = "rust/assets/specs/m104_dual_view_options_spec.json";

/// Non-deterministic wall-clock latency measurements printed to stdout (never hashed into Markdown).
#[derive(Clone, Copy, Debug)]
pub struct M104LatencyTelemetry {
    pub iterations: usize,
    pub median_us: f64,
    pub mean_us: f64,
    pub p95_us: f64,
    pub unchanged_hit_median_us: f64,
}

impl M104LatencyTelemetry {
    #[inline]
    pub fn within_law5_budget(self) -> bool {
        let limit = SPEC_LATENCY_BUDGET_US as f64;
        self.median_us < limit && self.mean_us < limit
    }
}

/// Deterministic audit record for a single hot-reloadable JSON spec file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct M104SpecFileReport {
    pub rel_path: String,
    pub doc_id: String,
    pub byte_len: usize,
    pub fnv1a_64_hash: u64,
    pub state_hash: StateHash,
    pub schema_version: u16,
    pub preset_count: usize,
    pub beat_count: usize,
    pub iso_preset_count: usize,
    pub archviz_preset_count: usize,
    pub distinct_regions: usize,
    pub min_frame: u32,
    pub max_frame: u32,
    pub options_drawer_beats: usize,
    pub world_map_beats: usize,
    pub anatomy_tab5_beats: usize,
    pub valid_all_8_rules: bool,
    pub replay_determinism_ok: bool,
    pub latency_iterations: usize,
    pub latency_budget_ok: bool,
    pub doc: SpecPlaneDoc,
}

/// Complete deterministic M104B spec-plane audit report (byte-exact Markdown source).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct M104SpecPlaneAuditReport {
    pub camera_presets: M104SpecFileReport,
    pub showcase_spec: M104SpecFileReport,
    pub negative_controls: SpecNegControlSummary,
    pub hot_reload_cycle_ok: bool,
    pub all_passed: bool,
    pub combined_hash: StateHash,
}

/// Live stdout telemetry companion returned alongside the deterministic audit report.
#[derive(Clone, Copy, Debug)]
pub struct M104LiveBenchTelemetry {
    pub camera_presets: M104LatencyTelemetry,
    pub showcase_spec: M104LatencyTelemetry,
}

/// Resolves the repository root regardless of whether invoked from `repo/`, `repo/rust/`, or via `--repo-root`.
pub fn resolve_repo_root(hint: &Path) -> PathBuf {
    let candidates = [
        hint.to_path_buf(),
        PathBuf::from("."),
        PathBuf::from(".."),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.."),
    ];
    for c in &candidates {
        if c.join(CAMERA_PRESETS_SPEC_REL).is_file() && c.join(M104_SHOWCASE_SPEC_REL).is_file() {
            return c.clone();
        }
    }
    hint.to_path_buf()
}

fn benchmark_spec_bytes(raw: &[u8], iterations: usize) -> M104LatencyTelemetry {
    // Warm up instruction cache and allocator before measuring 1,000 cold parse+validate iterations.
    for _ in 0..8 {
        let doc = load_and_validate_spec_bytes(black_box(raw))
            .expect("canonical spec must validate during warmup");
        black_box(doc);
    }

    let mut samples_us = Vec::with_capacity(iterations);
    let mut sum_us = 0.0_f64;
    for _ in 0..iterations {
        let t0 = Instant::now();
        let doc = load_and_validate_spec_bytes(black_box(raw))
            .expect("canonical spec must validate during benchmark");
        let elapsed_us = t0.elapsed().as_secs_f64() * 1_000_000.0;
        black_box(doc);
        samples_us.push(elapsed_us);
        sum_us += elapsed_us;
    }
    samples_us.sort_by(f64::total_cmp);
    let median_us = samples_us[samples_us.len() / 2];
    let p95_us = samples_us[(samples_us.len() * 95) / 100];
    let mean_us = sum_us / iterations as f64;

    // Benchmark FNV-1a hot-reload unchanged fast-path hits.
    let mut cache = SpecHotReloadCache::new();
    let init = cache.reload_from_bytes(raw);
    assert!(
        matches!(init, SpecReloadOutcome::Reloaded { .. }),
        "initial hot-reload cache prime must succeed"
    );
    let mut hit_us = Vec::with_capacity(iterations);
    for _ in 0..iterations {
        let t0 = Instant::now();
        let out = cache.reload_from_bytes(black_box(raw));
        let dt_us = t0.elapsed().as_secs_f64() * 1_000_000.0;
        black_box(out);
        hit_us.push(dt_us);
    }
    hit_us.sort_by(f64::total_cmp);
    let unchanged_hit_median_us = hit_us[hit_us.len() / 2];

    M104LatencyTelemetry {
        iterations,
        median_us,
        mean_us,
        p95_us,
        unchanged_hit_median_us,
    }
}

fn audit_one_spec(
    repo_root: &Path,
    rel_path: &str,
    iterations: usize,
) -> (M104SpecFileReport, M104LatencyTelemetry, Vec<u8>) {
    let full_path = repo_root.join(rel_path);
    let raw = fs::read(&full_path)
        .unwrap_or_else(|e| panic!("failed to read canonical spec {}: {e}", full_path.display()));
    let fnv_hash = fnv1a_64(&raw);

    let doc1 = load_and_validate_spec_bytes(&raw)
        .unwrap_or_else(|e| panic!("canonical spec {rel_path} failed parse/validation: {e}"));
    let doc2 = load_and_validate_spec_bytes(&raw)
        .unwrap_or_else(|e| panic!("canonical spec {rel_path} replay failed: {e}"));
    let valid_all_8_rules = validate_spec_doc(&doc1).is_ok();
    let h1 = doc1.state_hash();
    let h2 = doc2.state_hash();
    let replay_determinism_ok = doc1 == doc2 && h1 == h2;

    let bench = benchmark_spec_bytes(&raw, iterations);

    let iso_preset_count = doc1
        .presets
        .iter()
        .filter(|p| p.view_mode == SpecViewMode::IsoPlay)
        .count();
    let archviz_preset_count = doc1
        .presets
        .iter()
        .filter(|p| p.view_mode == SpecViewMode::ArchVizDev)
        .count();
    let distinct_regions = doc1
        .presets
        .iter()
        .map(|p| p.region_id)
        .collect::<HashSet<_>>()
        .len();
    let min_frame = doc1.beats.first().map_or(0, |b| b.start_frame);
    let max_frame = doc1.beats.last().map_or(0, |b| b.end_frame);
    let options_drawer_beats = doc1.beats.iter().filter(|b| b.open_options_drawer).count();
    let world_map_beats = doc1.beats.iter().filter(|b| b.open_world_map).count();
    let anatomy_tab5_beats = doc1
        .beats
        .iter()
        .filter(|b| b.anatomy_tab == Some(4))
        .count();

    let report = M104SpecFileReport {
        rel_path: rel_path.to_owned(),
        doc_id: doc1.doc_id.clone(),
        byte_len: raw.len(),
        fnv1a_64_hash: fnv_hash,
        state_hash: h1,
        schema_version: doc1.schema_version,
        preset_count: doc1.presets.len(),
        beat_count: doc1.beats.len(),
        iso_preset_count,
        archviz_preset_count,
        distinct_regions,
        min_frame,
        max_frame,
        options_drawer_beats,
        world_map_beats,
        anatomy_tab5_beats,
        valid_all_8_rules,
        replay_determinism_ok,
        latency_iterations: bench.iterations,
        latency_budget_ok: bench.within_law5_budget(),
        doc: doc1,
    };

    (report, bench, raw)
}

/// Runs the complete M104B Spec-Plane audit over both canonical JSON specs.
pub fn run_m104_spec_plane_audit(
    repo_root: &Path,
    iterations: usize,
) -> (M104SpecPlaneAuditReport, M104LiveBenchTelemetry) {
    let root = resolve_repo_root(repo_root);
    let (camera_presets, cam_bench, cam_raw) =
        audit_one_spec(&root, CAMERA_PRESETS_SPEC_REL, iterations);
    let (showcase_spec, show_bench, show_raw) =
        audit_one_spec(&root, M104_SHOWCASE_SPEC_REL, iterations);

    let negative_controls = run_spec_plane_negative_controls(&showcase_spec.doc, &show_raw);

    // End-to-end live hot-reload transition cycle:
    // camera_presets -> unchanged -> corrupt rejected (fallback) -> showcase_spec (generation 2).
    let mut live_cache = SpecHotReloadCache::new();
    let r1 = live_cache.reload_from_bytes(&cam_raw);
    let r2 = live_cache.reload_from_bytes(&cam_raw);
    let r3 = live_cache.reload_from_bytes(b"{\"schema_version\": 1, \"doc_id\": \"broken\"");
    let r4 = live_cache.reload_from_bytes(&show_raw);
    let hot_reload_cycle_ok = matches!(
        r1,
        SpecReloadOutcome::Reloaded {
            state_hash,
            generation: 1,
            ..
        } if state_hash == camera_presets.state_hash
    ) && matches!(
        r2,
        SpecReloadOutcome::Unchanged {
            state_hash,
            generation: 1,
            ..
        } if state_hash == camera_presets.state_hash
    ) && matches!(
        r3,
        SpecReloadOutcome::KeptLastKnownGood {
            active_state_hash,
            generation: 1,
            ..
        } if active_state_hash == camera_presets.state_hash
    ) && matches!(
        r4,
        SpecReloadOutcome::Reloaded {
            state_hash,
            generation: 2,
            ..
        } if state_hash == showcase_spec.state_hash
    ) && live_cache.reload_count() == 2
        && live_cache.unchanged_hit_count() == 1
        && live_cache.rejected_fallback_count() == 1;

    let all_passed = camera_presets.valid_all_8_rules
        && camera_presets.replay_determinism_ok
        && camera_presets.latency_budget_ok
        && camera_presets.preset_count >= 8
        && showcase_spec.valid_all_8_rules
        && showcase_spec.replay_determinism_ok
        && showcase_spec.latency_budget_ok
        && showcase_spec.beat_count == 16
        && showcase_spec.options_drawer_beats >= 1
        && showcase_spec.world_map_beats >= 1
        && showcase_spec.anatomy_tab5_beats >= 1
        && negative_controls.all_passed
        && hot_reload_cycle_ok;

    let mut h = StateHash::builder();
    h.bytes(b"jianghu.m104_spec_plane_audit.v1");
    h.bytes(&camera_presets.state_hash.0);
    h.u64(camera_presets.fnv1a_64_hash);
    h.bytes(&showcase_spec.state_hash.0);
    h.u64(showcase_spec.fnv1a_64_hash);
    h.bytes(&negative_controls.probe_hash.0);
    h.u8(u8::from(hot_reload_cycle_ok));
    h.u8(u8::from(all_passed));
    let combined_hash = h.finish();

    let report = M104SpecPlaneAuditReport {
        camera_presets,
        showcase_spec,
        negative_controls,
        hot_reload_cycle_ok,
        all_passed,
        combined_hash,
    };
    let live = M104LiveBenchTelemetry {
        camera_presets: cam_bench,
        showcase_spec: show_bench,
    };
    (report, live)
}

/// Renders the byte-exact deterministic EN-first / ZH-aux Markdown audit report for M104B.
pub fn format_m104_audit_markdown(rep: &M104SpecPlaneAuditReport, determinism_ok: bool) -> String {
    let mut out = String::with_capacity(12_288);
    out.push_str(
        "# Xingzhe Jianghu — M104B Report-70 Law 5 Zero-Recompile Spec-Plane Engine & Camera/Weather Presets Audit (`零重编译声明式镜头与天时规范引擎审计报告`)\n\n",
    );
    out.push_str(&format!(
        "- **Audit Verdict (综合结论)**: **`{}`** | **Determinism Replay (复现校验)**: **`{}`** | **Canonical `StateHash`**: `{}`\n",
        if rep.all_passed { "PASS" } else { "FAIL" },
        if determinism_ok {
            "BIT-EXACT 2/2 PASS"
        } else {
            "DRIFT DETECTED"
        },
        rep.combined_hash.short_hex(),
    ));
    out.push_str(
        "- **Report-70 Anchor (对标基准)**: Operationalizes **Law 5 (Zero-Recompile Spec Plane)** to close the `DUAL_VIEW_TOOLING` open gap by decoupling Song Dynasty camera presets, dual-view modes (`IsoPlay` vs `ArchVizDev`), weather beats, and 16-beat showcase schedules into `< 0.500 ms` hot-reloadable JSON specs.\n",
    );
    out.push_str(
        "- **Engine Boundary (架构约束)**: Pure deterministic integer/millimeter/basis-point Rust (`jianghu_world::spec_plane`), zero SceneTree coupling, zero floating-point transcendental math, zero global RNG, zero external JSON parser dependencies.\n",
    );
    out.push_str(&format!(
        "- **Verification Totals (汇总实测)**: **`2/2`** canonical JSON specs validated | **`{}`** curated presets in `camera_presets.json` (`>= 8`) | **`{}`** declarative showcase beats in `m104_dual_view_options_spec.json` (`f{}..=f{}`) | **`{}/8`** Law 5 safety blocklist rules verified | **`{}/4`** anti-tautology negative controls rejected | **Hot-Reload Fallback**: **`{}`**.\n\n",
        rep.camera_presets.preset_count,
        rep.showcase_spec.beat_count,
        rep.showcase_spec.min_frame,
        rep.showcase_spec.max_frame,
        rep.negative_controls.blocklist_rules_verified,
        rep.negative_controls.neg_controls_passed,
        if rep.hot_reload_cycle_ok {
            "PASS"
        } else {
            "FAIL"
        },
    ));

    // Section 1: Canonical Spec Files & Law 5 Latency Gate
    out.push_str(
        "## 1. Canonical Hot-Reloadable JSON Specs & `< 0.500 ms` Latency Gate (`热重载规范文件与亚毫秒门禁`)\n\n",
    );
    out.push_str(&format!(
        "Each canonical spec is parsed & validated cold across **`{}`** consecutive iterations per run. Live per-run microsecond wall-clock telemetry (`median`, `mean`, `p95`, and FNV-1a unchanged cache-hit latency) is printed on stdout while this Markdown records the deterministic `< 0.500 ms` (`< {} us`) gate outcome to remain **100% byte-exact** across replays:\n\n",
        rep.camera_presets.latency_iterations, SPEC_LATENCY_BUDGET_US,
    ));
    out.push_str(&format!(
        "| Spec File (规范文件) | `doc_id` | Bytes | Presets (ISO/ArchViz) | Beats (`Frames`) | `FNV-1a 64` | `StateHash` | `< 0.500 ms` (`{}x`) | Status |\n",
        rep.camera_presets.latency_iterations,
    ));
    out.push_str("|---|---|---:|---|---:|---|---|---:|:---:|\n");
    for s in [&rep.camera_presets, &rep.showcase_spec] {
        let pass = s.valid_all_8_rules && s.replay_determinism_ok && s.latency_budget_ok;
        out.push_str(&format!(
            "| `{}` | `{}` | `{}` B | `{}` (`{}`/`{}` · {} regions) | `{}` (`{}..={}`) | `0x{:016x}` | `{}` | **{}** | **{}** |\n",
            s.rel_path,
            s.doc_id,
            s.byte_len,
            s.preset_count,
            s.iso_preset_count,
            s.archviz_preset_count,
            s.distinct_regions,
            s.beat_count,
            s.min_frame,
            s.max_frame,
            s.fnv1a_64_hash,
            s.state_hash.short_hex(),
            if s.latency_budget_ok { "PASS" } else { "FAIL" },
            if pass { "PASS" } else { "FAIL" },
        ));
    }
    out.push('\n');

    // Section 2: Curated Song Dynasty Camera & Weather Presets Matrix
    out.push_str(
        "## 2. Curated Song Dynasty Dual-View Camera & Weather Presets (`camera_presets.json` · 大宋双视角镜头与天时预设)\n\n",
    );
    out.push_str(
        "| Preset ID | Region (`id`) | Mode | Eye `(x, y, z)` mm | Look `(x, y, z)` mm | FOV | ISO Zoom | Wx | ToD (bps) | Scope |\n",
    );
    out.push_str("|---|---|---|---:|---:|---:|---:|---:|---:|:---:|\n");
    for p in &rep.camera_presets.doc.presets {
        let region_name = WorldRegionId::from_u8(p.region_id).name_en();
        out.push_str(&format!(
            "| `{}` | {} (`{}`) | `{}` | `[{}, {}, {}]` | `[{}, {}, {}]` | `{}.{}°` | `{}` bps | `{}` | `{}` | `{}` |\n",
            p.id,
            region_name,
            p.region_id,
            p.view_mode.as_str(),
            p.eye_mm[0],
            p.eye_mm[1],
            p.eye_mm[2],
            p.look_mm[0],
            p.look_mm[1],
            p.look_mm[2],
            p.fov_deg_x10 / 10,
            p.fov_deg_x10 % 10,
            p.iso_zoom_bps,
            p.weather_id,
            p.time_of_day_bps,
            if p.cinemascope { "2.39:1" } else { "16:9" },
        ));
    }
    out.push('\n');

    // Section 3: 16-Beat Declarative Dual-View & Options Showcase Schedule
    out.push_str(
        "## 3. Declarative 16-Beat Showcase Timeline (`m104_dual_view_options_spec.json` · 16段巡演与设置抽屉脚本)\n\n",
    );
    out.push_str(&format!(
        "Covers frames **`{}..={}`** (`{}` beats, `0` overlaps, `0` gaps) driving `IsoPlay`, `ArchVizDev`, **`{}`** `[O]` Options Drawer beats, **`{}`** `[M]` Song Atlas beat(s), and **`{}`** `[F12]` Tab 5 Report-70 Ledger beat(s):\n\n",
        rep.showcase_spec.min_frame,
        rep.showcase_spec.max_frame,
        rep.showcase_spec.beat_count,
        rep.showcase_spec.options_drawer_beats,
        rep.showcase_spec.world_map_beats,
        rep.showcase_spec.anatomy_tab5_beats,
    ));
    out.push_str(
        "| Beat | Frames | Preset ID | `[O]` Drawer | `[M]` Atlas | `[F12]` Tab | Caption (EN) |\n",
    );
    out.push_str("|---:|---:|---|:---:|:---:|:---:|---|\n");
    for b in &rep.showcase_spec.doc.beats {
        let tab_label = match b.anatomy_tab {
            Some(t) => format!("Tab {}", t + 1),
            None => "-".to_owned(),
        };
        out.push_str(&format!(
            "| `{:02}` | `{}..={}` | `{}` | `{}` | `{}` | `{}` | {} |\n",
            b.beat_index,
            b.start_frame,
            b.end_frame,
            b.preset_id,
            if b.open_options_drawer { "OPEN" } else { "-" },
            if b.open_world_map { "OPEN" } else { "-" },
            tab_label,
            b.caption_en,
        ));
    }
    out.push('\n');

    // Section 4: 8/8 Report-70 Law 5 Safety Blocklist Rules Verification
    let neg = &rep.negative_controls;
    out.push_str(
        "## 4. Report-70 Law 5 Safety Blocklist Verification (`8/8` 安全规则拦截验证)\n\n",
    );
    out.push_str(
        "| # | Rule Code | Requirement (EN / 中文) | Adversarial Probe (对抗探针) | Violations | Verdict |\n",
    );
    out.push_str("|---:|---|---|---|---:|:---:|\n");
    for p in &neg.blocklist_probes {
        let ok = p.rejected && p.matched_expected_rule;
        out.push_str(&format!(
            "| `R{}` | `{}` | {} (`{}`) | {} | `{}` | **{}** |\n",
            p.rule.number(),
            p.rule.code(),
            p.rule.title_en(),
            p.rule.title_zh(),
            p.probe_en,
            p.violation_count,
            if ok { "PASS" } else { "FAIL" },
        ));
    }
    out.push('\n');

    // Section 5: 4/4 Mandatory Anti-Tautology Negative Controls
    out.push_str("## 5. Mandatory Anti-Tautology Negative Controls (`4/4` 防自证反例校验)\n\n");
    out.push_str(
        "| Control (反例) | Injected Adversarial Payload (注入缺陷) | Observed Validator / Hot-Reload Behavior (实测行为) | Verdict |\n",
    );
    out.push_str("|---|---|---|:---:|\n");
    out.push_str(&format!(
        "| Control (a): Out-of-Bounds FOV (`超界视场角`) | `fov_deg_x10 = 1400` (`140.0°` > `85.0°`) | `validate_spec_doc` {} (`LAW5_R4_OPTICS_BOUNDS`) | **{}** |\n",
        if neg.neg_a_fov_140_rejected {
            "REJECTED"
        } else {
            "MISSED"
        },
        if neg.neg_a_fov_140_rejected {
            "PASS"
        } else {
            "FAIL"
        },
    ));
    let ctrl_b_ok = neg.neg_b_underground_rejected && neg.neg_b_degenerate_ray_rejected;
    out.push_str(&format!(
        "| Control (b): Underground Void & Degenerate Ray (`地底穿模与退化视线`) | `eye_mm[1] = -5000` (`-5.0 m`) & `eye_mm == look_mm` | underground={} · degenerate={} (`LAW5_R5_ELEVATION_NON_DEGEN`) | **{}** |\n",
        if neg.neg_b_underground_rejected {
            "REJECTED"
        } else {
            "MISSED"
        },
        if neg.neg_b_degenerate_ray_rejected {
            "REJECTED"
        } else {
            "MISSED"
        },
        if ctrl_b_ok { "PASS" } else { "FAIL" },
    ));
    let ctrl_c_ok = neg.neg_c_overlap_beat_rejected && neg.neg_c_dangling_preset_rejected;
    out.push_str(&format!(
        "| Control (c): Overlapping Beats & Dangling Preset (`分镜重叠与悬空引用`) | `beats[1].start_frame = beats[0].end_frame` & `preset_id = nonexistent_ghost_preset` | overlap={} (`R7`) · dangling={} (`R8`) | **{}** |\n",
        if neg.neg_c_overlap_beat_rejected {
            "REJECTED"
        } else {
            "MISSED"
        },
        if neg.neg_c_dangling_preset_rejected {
            "REJECTED"
        } else {
            "MISSED"
        },
        if ctrl_c_ok { "PASS" } else { "FAIL" },
    ));
    let ctrl_d_ok = neg.neg_d_windows_drive_rejected
        && neg.neg_d_powershell_rejected
        && neg.neg_d_path_traversal_rejected
        && neg.neg_d_hot_reload_fallback_preserved;
    out.push_str(&format!(
        "| Control (d): Banned Tokens & Hot-Reload Corrupt Fallback (`高危词与损坏热重载回退`) | `C:\\`, `powershell`, `..` + truncated JSON live edit | drive={} · ps={} · trav={} · last-known-good={} | **{}** |\n",
        if neg.neg_d_windows_drive_rejected {
            "REJECTED"
        } else {
            "MISSED"
        },
        if neg.neg_d_powershell_rejected {
            "REJECTED"
        } else {
            "MISSED"
        },
        if neg.neg_d_path_traversal_rejected {
            "REJECTED"
        } else {
            "MISSED"
        },
        if neg.neg_d_hot_reload_fallback_preserved {
            "PRESERVED"
        } else {
            "LOST"
        },
        if ctrl_d_ok { "PASS" } else { "FAIL" },
    ));

    out.push_str("\n---\n");
    out.push_str(&format!(
        "*Generated deterministically by `jianghu_bench --m104-spec-plane-audit` (schema v{SPEC_SCHEMA_VERSION}) | Canonical `StateHash`: `{}`.*\n",
        rep.combined_hash,
    ));
    out
}

/// Runs the full M104B CLI audit, verifies `< 0.5 ms` parse+validate latency & 2/2 bit-exact
/// determinism, prints EN-first / ZH-aux telemetry, and writes `reports/bevy_showcase/M104_SPEC_PLANE_AUDIT.md`.
pub fn run_m104_spec_plane_audit_suite(repo_root: &Path) {
    println!(
        "\n=== M104B Report-70 Law 5 Zero-Recompile Spec-Plane Engine & Camera/Weather Presets Audit (`零重编译镜头规范引擎审计`) ==="
    );
    let root = resolve_repo_root(repo_root);
    let (rep1, live1) = run_m104_spec_plane_audit(&root, M104_BENCH_ITERATIONS);
    let (rep2, _live2) = run_m104_spec_plane_audit(&root, M104_BENCH_ITERATIONS);
    let determinism_ok = rep1.combined_hash == rep2.combined_hash
        && rep1.camera_presets.state_hash == rep2.camera_presets.state_hash
        && rep1.showcase_spec.state_hash == rep2.showcase_spec.state_hash
        && rep1.negative_controls.probe_hash == rep2.negative_controls.probe_hash;

    println!(
        "  [Spec 1] {} | bytes={} | presets={} (iso={} archviz={} regions={}) | beats={} | fnv1a=0x{:016x} | hash={}",
        rep1.camera_presets.rel_path,
        rep1.camera_presets.byte_len,
        rep1.camera_presets.preset_count,
        rep1.camera_presets.iso_preset_count,
        rep1.camera_presets.archviz_preset_count,
        rep1.camera_presets.distinct_regions,
        rep1.camera_presets.beat_count,
        rep1.camera_presets.fnv1a_64_hash,
        rep1.camera_presets.state_hash.short_hex(),
    );
    println!(
        "           parse+validate ({}x): median={:.2} us ({:.4} ms) | mean={:.2} us ({:.4} ms) | p95={:.2} us | fnv1a_hit={:.2} us | budget(<0.500ms)={}",
        live1.camera_presets.iterations,
        live1.camera_presets.median_us,
        live1.camera_presets.median_us / 1_000.0,
        live1.camera_presets.mean_us,
        live1.camera_presets.mean_us / 1_000.0,
        live1.camera_presets.p95_us,
        live1.camera_presets.unchanged_hit_median_us,
        live1.camera_presets.within_law5_budget(),
    );
    println!(
        "  [Spec 2] {} | bytes={} | presets={} (iso={} archviz={} regions={}) | beats={} (f{}..=f{}, opts={} map={} tab5={}) | fnv1a=0x{:016x} | hash={}",
        rep1.showcase_spec.rel_path,
        rep1.showcase_spec.byte_len,
        rep1.showcase_spec.preset_count,
        rep1.showcase_spec.iso_preset_count,
        rep1.showcase_spec.archviz_preset_count,
        rep1.showcase_spec.distinct_regions,
        rep1.showcase_spec.beat_count,
        rep1.showcase_spec.min_frame,
        rep1.showcase_spec.max_frame,
        rep1.showcase_spec.options_drawer_beats,
        rep1.showcase_spec.world_map_beats,
        rep1.showcase_spec.anatomy_tab5_beats,
        rep1.showcase_spec.fnv1a_64_hash,
        rep1.showcase_spec.state_hash.short_hex(),
    );
    println!(
        "           parse+validate ({}x): median={:.2} us ({:.4} ms) | mean={:.2} us ({:.4} ms) | p95={:.2} us | fnv1a_hit={:.2} us | budget(<0.500ms)={}",
        live1.showcase_spec.iterations,
        live1.showcase_spec.median_us,
        live1.showcase_spec.median_us / 1_000.0,
        live1.showcase_spec.mean_us,
        live1.showcase_spec.mean_us / 1_000.0,
        live1.showcase_spec.p95_us,
        live1.showcase_spec.unchanged_hit_median_us,
        live1.showcase_spec.within_law5_budget(),
    );
    println!(
        "  [Law 5 Blocklist] {}/{} rules verified | [Neg-Controls] {}/4 PASS | [Hot-Reload Fallback] ok={} | probe_hash={}",
        rep1.negative_controls.blocklist_rules_verified,
        SpecRuleId::ALL.len(),
        rep1.negative_controls.neg_controls_passed,
        rep1.hot_reload_cycle_ok,
        rep1.negative_controls.probe_hash.short_hex(),
    );

    let md1 = format_m104_audit_markdown(&rep1, determinism_ok);
    let md2 = format_m104_audit_markdown(&rep2, determinism_ok);
    let md_byte_exact = md1 == md2;

    println!(
        "M104_SPEC_PLANE_SUMMARY : all_passed={} | det={} | md_byte_exact={} | specs=2/2 | presets={} | beats={} | blocklist={}/8 | neg_controls={}/4 | cam_med_us={:.2} | show_med_us={:.2} | hash={}",
        rep1.all_passed,
        determinism_ok,
        md_byte_exact,
        rep1.camera_presets.preset_count,
        rep1.showcase_spec.beat_count,
        rep1.negative_controls.blocklist_rules_verified,
        rep1.negative_controls.neg_controls_passed,
        live1.camera_presets.median_us,
        live1.showcase_spec.median_us,
        rep1.combined_hash.short_hex(),
    );

    let out_path = root.join("reports/bevy_showcase/M104_SPEC_PLANE_AUDIT.md");
    if let Some(parent) = out_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(&out_path, &md1)
        .expect("Failed to write reports/bevy_showcase/M104_SPEC_PLANE_AUDIT.md");
    println!(
        "[m104_spec_plane_audit] Report written: {}",
        out_path.display()
    );

    assert!(
        rep1.all_passed && determinism_ok && md_byte_exact,
        "M104B spec-plane audit failed invariants (all_passed={}, det={}, md_byte_exact={})!",
        rep1.all_passed,
        determinism_ok,
        md_byte_exact,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m104_canonical_specs_validate_under_500_us_and_emit_byte_exact_markdown() {
        let root = resolve_repo_root(Path::new(".."));
        let (r1, live1) = run_m104_spec_plane_audit(&root, 200);
        let (r2, _live2) = run_m104_spec_plane_audit(&root, 200);

        assert!(r1.all_passed, "M104B spec-plane audit must pass all gates");
        assert_eq!(r1.combined_hash, r2.combined_hash);
        assert!(r1.camera_presets.preset_count >= 8);
        assert_eq!(r1.showcase_spec.beat_count, 16);
        assert_eq!(r1.negative_controls.blocklist_rules_verified, 8);
        assert_eq!(r1.negative_controls.neg_controls_passed, 4);
        assert!(live1.camera_presets.within_law5_budget());
        assert!(live1.showcase_spec.within_law5_budget());

        let md1 = format_m104_audit_markdown(&r1, true);
        let md2 = format_m104_audit_markdown(&r2, true);
        assert_eq!(md1, md2, "M104 Markdown report must be 100% byte-exact");
        assert!(md1.contains("M104B Report-70 Law 5 Zero-Recompile Spec-Plane Engine"));
        assert!(md1.contains("camera_presets.json"));
        assert!(md1.contains("m104_dual_view_options_spec.json"));
        assert!(md1.contains("Control (a): Out-of-Bounds FOV"));
        assert!(md1.contains("Control (b): Underground Void & Degenerate Ray"));
        assert!(md1.contains("Control (c): Overlapping Beats & Dangling Preset"));
        assert!(md1.contains("Control (d): Banned Tokens & Hot-Reload Corrupt Fallback"));
        assert!(md1.contains(&r1.combined_hash.short_hex()));
    }

    #[test]
    fn m104_audit_markdown_truthfully_renders_failures_without_hardcoded_passes() {
        let root = resolve_repo_root(Path::new(".."));
        let (mut degraded, _) = run_m104_spec_plane_audit(&root, 16);
        degraded.all_passed = false;
        degraded.camera_presets.latency_budget_ok = false;
        degraded.negative_controls.neg_a_fov_140_rejected = false;
        degraded
            .negative_controls
            .neg_d_hot_reload_fallback_preserved = false;
        let md = format_m104_audit_markdown(&degraded, false);
        assert!(md.contains("**`FAIL`**"));
        assert!(md.contains("DRIFT DETECTED"));
        assert!(md.contains("`validate_spec_doc` MISSED (`LAW5_R4_OPTICS_BOUNDS`)"));
        assert!(md.contains("last-known-good=LOST"));
    }
}
