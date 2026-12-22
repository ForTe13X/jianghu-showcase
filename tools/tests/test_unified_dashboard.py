#!/usr/bin/env python3
"""
M104-Progress — Stdlib Unit & Anti-Tautology Negative-Control Test Suite for
`tools/unified_progress_dashboard.py`.

All temporary scratch artifacts are strictly created under
`E:\\tmp\\jianghu\\unified_dashboard_test_scratch` (zero writes to Disk C: or D:).

Usage:
    python -m unittest tools.tests.test_unified_dashboard -v
"""

from __future__ import annotations

import contextlib
import io
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent.parent
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from tools import check_progress_sync as ps  # noqa: E402
from tools import unified_progress_dashboard as upd  # noqa: E402

E_TEST_SCRATCH = Path(r"E:\tmp\jianghu\unified_dashboard_test_scratch")


def _make_scratch_dir() -> tempfile.TemporaryDirectory[str]:
    E_TEST_SCRATCH.mkdir(parents=True, exist_ok=True)
    return tempfile.TemporaryDirectory(dir=str(E_TEST_SCRATCH))


def _build_snapshot(
    *,
    milestone_tag: str = "M199",
    state_hash_hex: str = "1122334455667788",
    depth_by_idx: tuple[int, ...] = (6500, 6500, 6000, 6000, 5800, 5600, 5500, 6100),
    breadth_by_idx: tuple[int, ...] = (8500, 8200, 8000, 8400, 7800, 7600, 8000, 8300),
) -> dict[str, Any]:
    """Construct a mathematically valid Report-70 snapshot with custom non-76.0% numbers."""
    specs = (
        ("WORLD_ATLAS_BREADTH", "Atlas&Rooms", "Atlas", "版图"),
        ("CHARGEN_BIOMECH_V2", "CharGen v2", "CharGen", "角色"),
        ("ZEROCLIP_PHYSICS_SDF", "ZeroClip SDF", "ZeroClip", "零穿模"),
        ("ASSET_PBR_FIDELITY", "Assets&PBR", "Assets", "资产"),
        ("COMBAT_BOSSES_DUNGEONS", "Combat&Boss", "Combat", "战斗"),
        ("LIVING_SOCIETY_ECONOMY", "Life&Econ", "Society", "民生"),
        ("DUAL_VIEW_TOOLING", "DualView", "DualView", "双视角"),
        ("DUAL_TRUTH_QA_CRITICS", "DualTruthQA", "DualTruthQA", "质检"),
    )
    pillars: list[dict[str, Any]] = []
    for idx, (code, short_en, title_en, title_zh) in enumerate(specs):
        b = breadth_by_idx[idx]
        d = depth_by_idx[idx]
        eff = ps.compute_effective_bps(b, d)
        d_gap = 10_000 - d
        over = max(0, b - eff)
        pillars.append(
            {
                "code": code,
                "short_en": short_en,
                "title_en": title_en,
                "title_zh": title_zh,
                "breadth_bps": b,
                "depth_bps": d,
                "effective_bps": eff,
                "depth_gap_bps": d_gap,
                "overstatement_bps": over,
                "breadth_pct": ps.fmt_pct_x10(b),
                "depth_pct": ps.fmt_pct_x10(d),
                "effective_pct": ps.fmt_pct_x10(eff),
                "depth_gap_pct": ps.fmt_pct_x10(d_gap),
                "overstatement_pct": ps.fmt_pct_x10(over),
                "severity": "MODERATE",
                "severity_zh": "中度缺口",
                "report70_ref": "Test Fixture Ref",
                "verified_en": f"Verified {code}",
                "verified_zh": f"已验证 {code}",
                "open_gaps_en": f"Open gap for {code}",
                "open_gaps_zh": f"{code} 待闭环",
            }
        )

    b_mean = sum(p["breadth_bps"] for p in pillars) // len(pillars)
    d_mean = sum(p["depth_bps"] for p in pillars) // len(pillars)
    worst3 = sum(sorted(p["depth_bps"] for p in pillars)[:3]) // 3
    honest = (40 * d_mean + 35 * worst3 + 25 * b_mean) // 100
    unclosed = 10_000 - honest
    inflation = b_mean - honest

    return {
        "schema_version": 1,
        "milestone_tag": milestone_tag,
        "state_hash_hex": state_hash_hex,
        "formula": "0.40*DepthMean + 0.35*Worst3Depth + 0.25*BreadthMean",
        "rollup": {
            "breadth_mean_bps": b_mean,
            "depth_mean_bps": d_mean,
            "worst3_depth_bps": worst3,
            "honest_overall_bps": honest,
            "unclosed_gap_bps": unclosed,
            "proxy_inflation_bps": inflation,
            "breadth_mean_pct": ps.fmt_pct_x10(b_mean),
            "depth_mean_pct": ps.fmt_pct_x10(d_mean),
            "worst3_depth_pct": ps.fmt_pct_x10(worst3),
            "honest_overall_pct": ps.fmt_pct_x10(honest),
            "unclosed_gap_pct": ps.fmt_pct_x10(unclosed),
            "proxy_inflation_pct": ps.fmt_pct_x10(inflation),
            "critical_gap_count": 0,
            "high_gap_count": 0,
            "moderate_gap_count": len(pillars),
            "low_gap_count": 0,
        },
        "geo": {
            "geo_circuits_full": 23,
            "geo_circuits_total": 23,
            "geo_regions_playable": 31,
            "geo_regions_total": 31,
            "geo_coverage_bps": 10_000,
            "geo_coverage_pct": "100.0%",
            "ar7_verified": 86,
            "ar7_total": 86,
            "quest_pins": 19,
        },
        "pillars": pillars,
    }


def _render_matching_ledger_md(snapshot: dict[str, Any]) -> str:
    r = snapshot["rollup"]
    lines = [
        f"# Synthetic Ledger ({snapshot['milestone_tag']})",
        "",
        f"- **Honest Full-Game Completion**: **`{r['honest_overall_pct']}`** | "
        f"**Unclosed Gap**: **`{r['unclosed_gap_pct']}`**",
        f"- **Surface Breadth Mean**: `{r['breadth_mean_pct']}` vs. "
        f"**Production Depth Mean**: `{r['depth_mean_pct']}` | "
        f"**Worst-3 Tail Depth**: `{r['worst3_depth_pct']}`",
        f"- **Proxy Overstatement Guard**: **`+{r['proxy_inflation_pct']}`**; open gaps: "
        f"**`{r['critical_gap_count']} Critical` · `{r['high_gap_count']} High` · "
        f"`{r['moderate_gap_count']} Moderate`**",
        f"- **Deterministic Ledger Hash**: `{snapshot['state_hash_hex']}`",
        "",
        "| Pillar | Breadth | Depth | Effective | Gap | Severity |",
        "|---|---:|---:|---:|---:|:---:|",
    ]
    for p in snapshot["pillars"]:
        lines.append(
            f"| `{p['code']}` ({p['title_zh']}) | {p['breadth_pct']} | **{p['depth_pct']}** | "
            f"**{p['effective_pct']}** | -{p['depth_gap_pct']} | **{p['severity']}** |"
        )
    return "\n".join(lines) + "\n"


def _build_policy_for_snapshot(snapshot: dict[str, Any]) -> dict[str, Any]:
    r = snapshot["rollup"]
    return {
        "schema_version": 1,
        "policy_id": "synthetic_m104_policy",
        "milestone_anchor": snapshot["milestone_tag"],
        "visual_sota": {
            "sota_mean_min": 92.0,
            "tail_risk_min": 88.0,
            "worst_frame_min": 86.0,
            "photorealism_min": 94.0,
            "twelve_discipline_min": 93.0,
            "domain_pct_min": 96.0,
            "max_visual_defects": 0,
            "max_sota_issues": 0,
        },
        "zeroclip_v15": {
            "max_midsit_tris": 0,
            "max_seated_tris": 0,
            "max_cumulative_tris": 0,
            "max_ccd_tunnels": 0,
            "slope_pass_min": 5,
            "slope_total": 5,
        },
        "asset_pbr_m100": {
            "wave5_min_total_tris": 110_000,
            "wave5_max_ar7_drift_pct": 3.5,
            "wave5_grounded_count": 7,
        },
        "unified_progress_ledger": {
            "honest_overall_bps_min": r["honest_overall_bps"],
            "worst3_depth_bps_min": r["worst3_depth_bps"],
            "depth_mean_bps_min": r["depth_mean_bps"],
            "max_critical_gaps": 0,
        },
    }


def _populate_clean_fixture(root: Path, snapshot: dict[str, Any]) -> dict[str, Path]:
    """Create a completely self-contained, 100% passing synthetic repository fixture on Disk E:."""
    reports_dir = root / "reports" / "bevy_showcase"
    reports_dir.mkdir(parents=True, exist_ok=True)
    client_src = root / "rust" / "crates" / "jianghu_client" / "src"
    client_src.mkdir(parents=True, exist_ok=True)
    tools_dir = root / "tools"
    tools_dir.mkdir(parents=True, exist_ok=True)
    docs_adr = root / "docs" / "adr"
    docs_adr.mkdir(parents=True, exist_ok=True)
    unit_dir = root / "godot" / "tests" / "unit"
    unit_dir.mkdir(parents=True, exist_ok=True)

    # Godot unit tests (2 tests, 1 file, 1 refcounted)
    (unit_dir / "test_sample.gd").write_text(
        "func test_is_refcounted_not_node():\n    pass\nfunc test_other():\n    pass\n",
        encoding="utf-8",
    )
    # 1 ADR + 1 top-level report
    (docs_adr / "0001-sample.md").write_text("# ADR 1\n", encoding="utf-8")
    (root / "reports" / "sample_report.md").write_text("# Report 1\n", encoding="utf-8")

    # 2 Godot gates + 2 Bevy/Unified gates
    (tools_dir / "check_alpha.py").write_text("#!/usr/bin/env python3\n", encoding="utf-8")
    (tools_dir / "check_beta.py").write_text("#!/usr/bin/env python3\n", encoding="utf-8")
    (tools_dir / "check_progress_sync.py").write_text("#!/usr/bin/env python3\n", encoding="utf-8")
    (tools_dir / "check_critic_ratchet.py").write_text("#!/usr/bin/env python3\n", encoding="utf-8")

    # Clean live docs matching measured facts: 2 GUT, 4 gates (2 Py + --import + GUT), 1 ADR, 1 report
    roster_body = "## 4 道门\n\n- `check_alpha`\n- `check_beta`\n"
    (root / "README.md").write_text(
        f"# Synthetic Repo\n\n| 自动门 | **4 道**（2 道 Python + `--import` + GUT） |\n"
        f"| 聚合报告 | 1 份 |\n| 架构决策记录 | 1 份 ADR |\n\n{roster_body}",
        encoding="utf-8",
    )
    (root / "ROADMAP.md").write_text(f"# Roadmap\n\n{roster_body}", encoding="utf-8")
    (root / "RUN_TESTS.md").write_text(f"# Run Tests\n\n{roster_body}", encoding="utf-8")
    (root / "CLAUDE.md").write_text(f"# CLAUDE\n\n{roster_body}", encoding="utf-8")
    (root / "PROJECT_CHARTER.md").write_text("# Charter\n\nNo gate counts.\n", encoding="utf-8")
    (root / "docs" / "EXEC_PLAN.md").write_text(f"# Exec Plan\n\n{roster_body}", encoding="utf-8")

    # Clean Rust client surfaces (zero hardcoded completion %)
    for fname, _scope in ps.CLIENT_SURFACE_FILES:
        (client_src / fname).write_text(
            'pub fn render_label(pct: &str) -> String { format!("Progress: {}", pct) }\n',
            encoding="utf-8",
        )

    # Snapshot + matching Markdown ledger
    snap_path = reports_dir / "UNIFIED_PROGRESS_SNAPSHOT.json"
    snap_path.write_text(json.dumps(snapshot, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    ledger_path = reports_dir / "M97_GAP_COMPLETION_LEDGER.md"
    ledger_path.write_text(_render_matching_ledger_md(snapshot), encoding="utf-8")

    # Policy + passing M97/M99/M100 critic reports
    policy_path = tools_dir / "critic_policy.json"
    policy_path.write_text(
        json.dumps(_build_policy_for_snapshot(snapshot), indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    (reports_dir / "M97_SOTA_VISUAL_CRITIC.md").write_text(
        "- **Overall SOTA-Frontier Score**: **`94.5 / 100`**\n"
        "- **Report-70 Tail-Risk SOTA**: **`90.0 / 100`** (`min=88.5`)\n"
        "- Flagged Issues: `0`\n"
        "| `f01` | `shot1` | 94.0 | 94.0 | 94.0 | 94.0 | 94.0 | 94.0 | 94.0 | **94.5** | **S** | CLEAN |\n",
        encoding="utf-8",
    )
    (reports_dir / "M97_DUAL_VIEW_GAPS_QA.md").write_text(
        "- **Composite Photorealism Score**: **`96.0 / 100`**\n"
        "- **Visual + Track Defect Flags**: `0` across `16` keyframes (`0` / `16` track anomalies)\n"
        "- **Domain Functional Expertise Reality Check**: **`12/12 PASS` (`98.0%`)**\n",
        encoding="utf-8",
    )
    (reports_dir / "M97_TWELVE_DISCIPLINE_CRITIC.md").write_text(
        "- **Composite Panel Score**: **`95.0 / 100`**\n"
        "- **Panel Verdict**: **`PASS`** (`12 / 12` disciplines PASS)\n",
        encoding="utf-8",
    )
    (reports_dir / "M99_ZEROCLIP_SDF_AUDIT.md").write_text(
        "| Mid-Sit Frame `f19` | `120` tris | **`0` tris** |\n"
        "| Seated Equilibrium `f31` | `88` tris | **`0` tris** |\n"
        "| Full `32`-Frame Cumulative | `1000` / `120` tris | **`0` / `0` tris** |\n"
        "| `4x` Sub-Frame Swept-Capsule CCD Tunnels | `3` tunnels | **`0` tunnels** |\n\n"
        "## 4. Offline 6-DoF Alpine Slope Settling\n"
        "| Prop1 | `15°` | 0 | 0 | 0 | `4/4` | **PASS** |\n"
        "| Prop2 | `20°` | 0 | 0 | 0 | `4/4` | **PASS** |\n"
        "| Prop3 | `25°` | 0 | 0 | 0 | `4/4` | **PASS** |\n"
        "| Prop4 | `30°` | 0 | 0 | 0 | `4/4` | **PASS** |\n"
        "| Prop5 | `35°` | 0 | 0 | 0 | `4/4` | **PASS** |\n",
        encoding="utf-8",
    )
    glb_rows = "\n".join(
        f"| `hero_{i}.glb` | 1,000 | **16,500** | **16.5x** | 6 | y | y | `1.50%` | `0.0000` | **PASS** |"
        for i in range(1, 8)
    )
    (reports_dir / "M100_ASSET_PBR_AUDIT.md").write_text(
        "- Total Triangles: `7,000` -> **`115,500`**\n\n" + glb_rows + "\n",
        encoding="utf-8",
    )

    return {
        "root": root,
        "reports_dir": reports_dir,
        "snapshot": snap_path,
        "ledger_md": ledger_path,
        "policy": policy_path,
        "client_src": client_src,
    }


def _clean_freshness() -> upd.FreshnessSummary:
    return upd.FreshnessSummary(
        available=True,
        ok=True,
        threshold=2,
        lab_count=2,
        stale_labs=[],
        rows=[
            {"lab": "combat_lab", "behind_count": 0, "never": False, "failed": False, "status_sha": "aaaaaaaa"},
            {"lab": "core_lab", "behind_count": 0, "never": False, "failed": False, "status_sha": "bbbbbbbb"},
        ],
    )


def _clean_git() -> upd.GitBranchInventory:
    return upd.GitBranchInventory(
        available=True,
        branch="feature/test",
        head_short="12345678",
        head_subject="Synthetic clean head",
        upstream_ref="origin/main",
        upstream_short="12345678",
        upstream_subject="Synthetic clean head",
        merge_base_short="12345678",
        raw_ahead_count=0,
        raw_behind_count=0,
        anchor_short="",
        anchor_subject="",
        commits=[],
        code_commit_count=0,
        status_commit_count=0,
        subsystem_counts={},
        integration_status="IN_SYNC_WITH_UPSTREAM",
    )


class TestZeroHardcodingAndDeterminism(unittest.TestCase):
    def test_generator_source_contains_no_hardcoded_live_progress_numbers(self):
        """Anti-hardcoding check: generator must compute every percentage/hash/SHA live."""
        src = (REPO_ROOT / "tools" / "unified_progress_dashboard.py").read_text(encoding="utf-8")
        forbidden_literals = (
            "76.0%",
            "7596",
            "92.1%",
            "74.0%",
            "66.7%",
            "24.0%",
            "16.2%",
            "f422a68440f50830",
            "5f8cc1dd",
            "ae2df695",
            "ca8b3714",
        )
        for token in forbidden_literals:
            with self.subTest(token=token):
                self.assertNotIn(token, src, f"Hardcoded live value {token!r} found in generator!")

    def test_deterministic_byte_parity_across_repeated_renders(self):
        snap = _build_snapshot()
        with _make_scratch_dir() as td:
            fx = _populate_clean_fixture(Path(td), snap)
            d1 = upd.collect_dashboard_data(
                repo_root=fx["root"],
                snapshot_path=fx["snapshot"],
                ledger_md_path=fx["ledger_md"],
                policy_path=fx["policy"],
                reports_dir=fx["reports_dir"],
                client_src_dir=fx["client_src"],
                sibling_reports_dir=None,
                freshness_override=_clean_freshness(),
                git_override=_clean_git(),
            )
            d2 = upd.collect_dashboard_data(
                repo_root=fx["root"],
                snapshot_path=fx["snapshot"],
                ledger_md_path=fx["ledger_md"],
                policy_path=fx["policy"],
                reports_dir=fx["reports_dir"],
                client_src_dir=fx["client_src"],
                sibling_reports_dir=None,
                freshness_override=_clean_freshness(),
                git_override=_clean_git(),
            )
            md1 = upd.render_dashboard_markdown(d1)
            md2 = upd.render_dashboard_markdown(d2)
            self.assertEqual(md1, md2, "Repeated dashboard renders must be byte-for-byte identical")
            self.assertEqual(d1.dashboard_digest, d2.dashboard_digest)

            out_a = Path(td) / "dash_a.md"
            out_b = Path(td) / "dash_b.md"
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                c1 = upd.main([
                    "--repo", str(fx["root"]),
                    "--snapshot", str(fx["snapshot"]),
                    "--ledger-md", str(fx["ledger_md"]),
                    "--policy", str(fx["policy"]),
                    "--reports-dir", str(fx["reports_dir"]),
                    "--client-root", str(fx["client_src"]),
                    "--sibling-reports-dir", str(Path(td) / "no_sibling"),
                    "--out", str(out_a),
                ])
                c2 = upd.main([
                    "--repo", str(fx["root"]),
                    "--snapshot", str(fx["snapshot"]),
                    "--ledger-md", str(fx["ledger_md"]),
                    "--policy", str(fx["policy"]),
                    "--reports-dir", str(fx["reports_dir"]),
                    "--client-root", str(fx["client_src"]),
                    "--sibling-reports-dir", str(Path(td) / "no_sibling"),
                    "--out", str(out_b),
                ])
            self.assertEqual((c1, c2), (0, 0))
            self.assertEqual(out_a.read_bytes(), out_b.read_bytes())

    def test_json_driven_mutation_updates_percentages_without_hardcoding(self):
        """Mutating JSON snapshot numbers must change rendered percentages everywhere (zero 76.0% residue)."""
        snap = _build_snapshot(
            milestone_tag="M199",
            state_hash_hex="1122334455667788",
            depth_by_idx=(6500, 6300, 6100, 5900, 5700, 5500, 5300, 6700),
            breadth_by_idx=(8500, 8300, 8100, 7900, 7700, 7500, 7300, 8700),
        )
        expected_honest_pct = snap["rollup"]["honest_overall_pct"]
        self.assertNotEqual(expected_honest_pct, "76.0%")

        with _make_scratch_dir() as td:
            fx = _populate_clean_fixture(Path(td), snap)
            data = upd.collect_dashboard_data(
                repo_root=fx["root"],
                snapshot_path=fx["snapshot"],
                ledger_md_path=fx["ledger_md"],
                policy_path=fx["policy"],
                reports_dir=fx["reports_dir"],
                client_src_dir=fx["client_src"],
                sibling_reports_dir=None,
                freshness_override=_clean_freshness(),
                git_override=_clean_git(),
            )
            md = upd.render_dashboard_markdown(data)

        self.assertTrue(data.core_gates_ok, data.failures)
        self.assertTrue(data.all_checks_ok, data.failures)
        self.assertEqual(data.overall_verdict_code, "PASS")
        self.assertIn(expected_honest_pct, md)
        self.assertIn(str(snap["rollup"]["honest_overall_bps"]), md)
        self.assertIn("1122334455667788", md)
        self.assertIn("M199", md)
        self.assertNotIn("76.0%", md)
        self.assertNotIn("f422a68440f50830", md)

    def test_live_repo_dashboard_check_is_byte_exact_and_complete(self):
        """Verify live generated `UNIFIED_PROJECT_PROGRESS.md` is byte-exact and honest."""
        out_path = REPO_ROOT / "reports" / "bevy_showcase" / "UNIFIED_PROJECT_PROGRESS.md"
        self.assertTrue(out_path.is_file(), f"Run `python tools/unified_progress_dashboard.py` first: {out_path}")
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            code = upd.main(["--check"])
        self.assertEqual(code, 0, buf.getvalue())
        text = out_path.read_text(encoding="utf-8")
        # Confirm live sections & honest statuses are present
        self.assertIn("21/21", text)
        self.assertIn("Report 74", text)
        self.assertIn("Report 75", text)
        self.assertIn("Report 76", text)
        self.assertIn("check_progress_sync", text)
        self.assertIn("check_critic_ratchet", text)
        self.assertIn("origin/main", text)


class TestAntiTautologyNegativeControls(unittest.TestCase):
    """Report-70 Law 1 negative controls proving failing gates NEVER greenwash as PASS."""

    def test_clean_fixture_positive_control_reports_pass(self):
        snap = _build_snapshot()
        with _make_scratch_dir() as td:
            fx = _populate_clean_fixture(Path(td), snap)
            data = upd.collect_dashboard_data(
                repo_root=fx["root"],
                snapshot_path=fx["snapshot"],
                ledger_md_path=fx["ledger_md"],
                policy_path=fx["policy"],
                reports_dir=fx["reports_dir"],
                client_src_dir=fx["client_src"],
                sibling_reports_dir=None,
                freshness_override=_clean_freshness(),
                git_override=_clean_git(),
            )
            md = upd.render_dashboard_markdown(data)
        self.assertTrue(data.core_gates_ok, data.failures)
        self.assertEqual(data.overall_verdict_code, "PASS")
        self.assertNotIn("ATTENTION / FAIL", md)

    def test_negative_control_snapshot_hash_mismatch_surfaces_attention_fail(self):
        snap = _build_snapshot(state_hash_hex="1122334455667788")
        with _make_scratch_dir() as td:
            fx = _populate_clean_fixture(Path(td), snap)
            # Tamper snapshot hash without updating M97_GAP_COMPLETION_LEDGER.md
            tampered = dict(snap)
            tampered["state_hash_hex"] = "deadbeefcafebabe"
            fx["snapshot"].write_text(json.dumps(tampered, indent=2) + "\n", encoding="utf-8")

            data = upd.collect_dashboard_data(
                repo_root=fx["root"],
                snapshot_path=fx["snapshot"],
                ledger_md_path=fx["ledger_md"],
                policy_path=fx["policy"],
                reports_dir=fx["reports_dir"],
                client_src_dir=fx["client_src"],
                sibling_reports_dir=None,
                freshness_override=_clean_freshness(),
                git_override=_clean_git(),
            )
            md = upd.render_dashboard_markdown(data)
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                strict_code = upd.main([
                    "--repo", str(fx["root"]),
                    "--snapshot", str(fx["snapshot"]),
                    "--ledger-md", str(fx["ledger_md"]),
                    "--policy", str(fx["policy"]),
                    "--reports-dir", str(fx["reports_dir"]),
                    "--client-root", str(fx["client_src"]),
                    "--sibling-reports-dir", str(Path(td) / "no_sibling"),
                    "--out", str(Path(td) / "out.md"),
                    "--strict",
                ])

        self.assertFalse(data.progress_sync.ok)
        self.assertFalse(data.core_gates_ok)
        self.assertEqual(data.overall_verdict_code, "ATTENTION / FAIL")
        self.assertEqual(strict_code, 1)
        self.assertIn("ATTENTION / FAIL", md)
        self.assertIn("deadbeefcafebabe", md)
        self.assertIn("1122334455667788", md)
        self.assertIn("Active Failures & Regression Diagnostics", md)

    def test_negative_control_critic_ratchet_regression_surfaces_attention_fail(self):
        snap = _build_snapshot()
        with _make_scratch_dir() as td:
            fx = _populate_clean_fixture(Path(td), snap)
            # Regress Mid-Sit f19 exact tri overlap from 0 -> 19
            zc = fx["reports_dir"] / "M99_ZEROCLIP_SDF_AUDIT.md"
            zc.write_text(
                zc.read_text(encoding="utf-8").replace(
                    "| Mid-Sit Frame `f19` | `120` tris | **`0` tris** |",
                    "| Mid-Sit Frame `f19` | `120` tris | **`19` tris** |",
                ),
                encoding="utf-8",
            )
            data = upd.collect_dashboard_data(
                repo_root=fx["root"],
                snapshot_path=fx["snapshot"],
                ledger_md_path=fx["ledger_md"],
                policy_path=fx["policy"],
                reports_dir=fx["reports_dir"],
                client_src_dir=fx["client_src"],
                sibling_reports_dir=None,
                freshness_override=_clean_freshness(),
                git_override=_clean_git(),
            )
            md = upd.render_dashboard_markdown(data)

        self.assertFalse(data.critic_ratchet.ok)
        self.assertFalse(data.core_gates_ok)
        self.assertEqual(data.overall_verdict_code, "ATTENTION / FAIL")
        self.assertIn("ATTENTION / FAIL", md)
        self.assertIn("max_midsit_tris", md)
        self.assertIn("**FAIL**", md)

    def test_negative_control_client_hardcoded_pct_surfaces_attention_fail(self):
        snap = _build_snapshot()
        with _make_scratch_dir() as td:
            fx = _populate_clean_fixture(Path(td), snap)
            (fx["client_src"] / "world_map.rs").write_text(
                'pub fn bad_hud() -> &\'static str { "Honest: 62.5%" }\n',
                encoding="utf-8",
            )
            data = upd.collect_dashboard_data(
                repo_root=fx["root"],
                snapshot_path=fx["snapshot"],
                ledger_md_path=fx["ledger_md"],
                policy_path=fx["policy"],
                reports_dir=fx["reports_dir"],
                client_src_dir=fx["client_src"],
                sibling_reports_dir=None,
                freshness_override=_clean_freshness(),
                git_override=_clean_git(),
            )
            md = upd.render_dashboard_markdown(data)

        self.assertFalse(data.progress_sync.ok)
        self.assertFalse(data.core_gates_ok)
        self.assertEqual(data.overall_verdict_code, "ATTENTION / FAIL")
        self.assertIn("ATTENTION / FAIL", md)
        self.assertIn("Hardcoded % Drift", md)

    def test_negative_control_stale_lab_status_surfaces_attention_fail(self):
        snap = _build_snapshot()
        stale_freshness = upd.FreshnessSummary(
            available=True,
            ok=False,
            threshold=2,
            lab_count=2,
            stale_labs=["combat_lab"],
            rows=[
                {"lab": "combat_lab", "behind_count": 5, "never": False, "failed": True, "status_sha": "aaaaaaaa"},
                {"lab": "core_lab", "behind_count": 0, "never": False, "failed": False, "status_sha": "bbbbbbbb"},
            ],
        )
        with _make_scratch_dir() as td:
            fx = _populate_clean_fixture(Path(td), snap)
            data = upd.collect_dashboard_data(
                repo_root=fx["root"],
                snapshot_path=fx["snapshot"],
                ledger_md_path=fx["ledger_md"],
                policy_path=fx["policy"],
                reports_dir=fx["reports_dir"],
                client_src_dir=fx["client_src"],
                sibling_reports_dir=None,
                freshness_override=stale_freshness,
                git_override=_clean_git(),
            )
            md = upd.render_dashboard_markdown(data)

        self.assertFalse(data.freshness.ok)
        self.assertFalse(data.core_gates_ok)
        self.assertEqual(data.overall_verdict_code, "ATTENTION / FAIL")
        self.assertIn("ATTENTION / FAIL", md)
        self.assertIn("combat_lab", md)
        self.assertIn("**FAIL**", md)

    def test_negative_control_doc_gate_roster_gap_surfaces_attention_fail(self):
        snap = _build_snapshot()
        with _make_scratch_dir() as td:
            fx = _populate_clean_fixture(Path(td), snap)
            # Omit `check_beta` from ROADMAP.md while still claiming 4 gates
            (fx["root"] / "ROADMAP.md").write_text("# Roadmap\n\n## 4 道门\n\n- `check_alpha`\n", encoding="utf-8")
            data = upd.collect_dashboard_data(
                repo_root=fx["root"],
                snapshot_path=fx["snapshot"],
                ledger_md_path=fx["ledger_md"],
                policy_path=fx["policy"],
                reports_dir=fx["reports_dir"],
                client_src_dir=fx["client_src"],
                sibling_reports_dir=None,
                freshness_override=_clean_freshness(),
                git_override=_clean_git(),
            )
            md = upd.render_dashboard_markdown(data)

        self.assertFalse(data.docs_gov.gate_roster_ok)
        self.assertFalse(data.core_gates_ok)
        self.assertEqual(data.overall_verdict_code, "ATTENTION / FAIL")
        self.assertIn("ATTENTION / FAIL", md)
        self.assertIn("check_beta", md)

    def test_negative_control_missing_snapshot_file_reports_fail_cleanly(self):
        snap = _build_snapshot()
        with _make_scratch_dir() as td:
            fx = _populate_clean_fixture(Path(td), snap)
            fx["snapshot"].unlink()
            data = upd.collect_dashboard_data(
                repo_root=fx["root"],
                snapshot_path=fx["snapshot"],
                ledger_md_path=fx["ledger_md"],
                policy_path=fx["policy"],
                reports_dir=fx["reports_dir"],
                client_src_dir=fx["client_src"],
                sibling_reports_dir=None,
                freshness_override=_clean_freshness(),
                git_override=_clean_git(),
            )
            md = upd.render_dashboard_markdown(data)

        self.assertFalse(data.snapshot_valid)
        self.assertFalse(data.core_gates_ok)
        self.assertEqual(data.overall_verdict_code, "ATTENTION / FAIL")
        self.assertIn("ATTENTION / FAIL", md)
        self.assertIn("Missing snapshot JSON", md)


class TestGitInventoryAndSiblingParsing(unittest.TestCase):
    def test_git_inventory_counts_unmerged_commits_and_subsystems_on_real_temp_repo(self):
        with _make_scratch_dir() as td:
            repo = Path(td) / "mini_repo"
            repo.mkdir()

            def git(*args: str) -> None:
                proc = subprocess.run(
                    ["git", *args],
                    cwd=str(repo),
                    stdout=subprocess.PIPE,
                    stderr=subprocess.PIPE,
                    text=True,
                )
                self.assertEqual(proc.returncode, 0, f"git {args} failed: {proc.stderr}")

            git("init", "-b", "main")
            git("config", "user.email", "test@example.com")
            git("config", "user.name", "Test User")
            (repo / "README.md").write_text("# base\n", encoding="utf-8")
            git("add", "README.md")
            git("commit", "-m", "base commit")

            git("checkout", "-b", "feature/west-lake")
            (repo / "rust" / "crates" / "jianghu_sim" / "src").mkdir(parents=True)
            (repo / "rust" / "crates" / "jianghu_sim" / "src" / "arrival.rs").write_text("// a\n", encoding="utf-8")
            git("add", ".")
            git("commit", "-m", "[bevy] West Lake arrival logic")

            (repo / "rust" / "STATUS.md").write_text("## status\n", encoding="utf-8")
            git("add", ".")
            git("commit", "-m", "[bevy] Record West Lake arrival check")

            (repo / "tools").mkdir()
            (repo / "tools" / "helper.py").write_text("# helper\n", encoding="utf-8")
            git("add", ".")
            git("commit", "-m", "[tools] Add helper script")

            inv = upd.collect_git_inventory(repo, upstream_ref="main")

        self.assertTrue(inv.available)
        self.assertEqual(inv.branch, "feature/west-lake")
        self.assertEqual(inv.raw_ahead_count, 3)
        self.assertEqual(len(inv.commits), 3)
        self.assertEqual(inv.code_commit_count, 2)
        self.assertEqual(inv.status_commit_count, 1)
        self.assertEqual(inv.subsystem_counts, {"jianghu_sim": 1, "rust/STATUS.md": 1, "tools": 1})
        self.assertEqual(inv.integration_status, "UNMERGED_COMMITS_AHEAD_OF_UPSTREAM")

    def test_sibling_reports_missing_dir_degrades_gracefully(self):
        with _make_scratch_dir() as td:
            digests = upd.collect_sibling_reports(Path(td) / "nonexistent_reports")
        self.assertEqual(len(digests), 3)
        self.assertTrue(all(not d.present for d in digests))

    def test_standalone_check_strict_passes_when_external_sibling_reports_absent_and_fails_on_repo_drift(self):
        """Standalone clean clone without sibling Reports 74/75/76 passes byte-exact check, yet still fails on repo drift."""
        snap = _build_snapshot()
        with _make_scratch_dir() as td:
            root = Path(td) / "standalone_repo"
            root.mkdir()
            fx = _populate_clean_fixture(root, snap)

            # Populate a synthetic sibling reports directory for initial generation
            sib_dir = Path(td) / "sibling_reports"
            sib_dir.mkdir()
            (sib_dir / "74-frontier-dual-gpu-slm-acoustics-poc.md").write_text(
                "**Date:** `2026-12-14`\nSubsystem A `32` Moving Sources | **`0.04 ms`**\n",
                encoding="utf-8",
            )
            (sib_dir / "75-swarm-v17-blakey-cinema-and-cc0-apose-chargen-v21.md").write_text(
                "**Date:** `2026-12-15`\n`1M` synth in **`240.0 ms`**\n",
                encoding="utf-8",
            )
            (sib_dir / "76-prod-v48-unified-progress-twomode-gameplay-and-gap-closure.md").write_text(
                "**Date:** `2026-12-15`\n**Verdict:** **`124 / 124 PASS`** Harmonic Balance `96.18 / 100`\n",
                encoding="utf-8",
            )

            out_md = fx["reports_dir"] / "UNIFIED_PROJECT_PROGRESS.md"
            base_args = [
                "--repo", str(root),
                "--snapshot", str(fx["snapshot"]),
                "--ledger-md", str(fx["ledger_md"]),
                "--policy", str(fx["policy"]),
                "--reports-dir", str(fx["reports_dir"]),
                "--client-root", str(fx["client_src"]),
                "--out", str(out_md),
            ]
            buf_gen = io.StringIO()
            with contextlib.redirect_stdout(buf_gen):
                rc_gen = upd.main(base_args + ["--sibling-reports-dir", str(sib_dir)])
            self.assertEqual(rc_gen, 0, buf_gen.getvalue())
            self.assertIn("**READ-ONLY OK**", out_md.read_text(encoding="utf-8"))

            # Now run `--check --strict` with an ABSENT sibling reports dir (standalone clone) -> MUST PASS!
            missing_sib = Path(td) / "does_not_exist_sibling"
            buf_ok = io.StringIO()
            with contextlib.redirect_stdout(buf_ok):
                rc_ok = upd.main(base_args + ["--sibling-reports-dir", str(missing_sib), "--check", "--strict"])
            self.assertEqual(rc_ok, 0, buf_ok.getvalue())
            self.assertIn("standalone clone mode", buf_ok.getvalue())

            # Negative control: mutate a repo-owned metric (critic report) -> MUST FAIL even in standalone mode!
            zc = fx["reports_dir"] / "M99_ZEROCLIP_SDF_AUDIT.md"
            zc.write_text(
                zc.read_text(encoding="utf-8").replace(
                    "| Mid-Sit Frame `f19` | `120` tris | **`0` tris** |",
                    "| Mid-Sit Frame `f19` | `120` tris | **`3` tris** |",
                ),
                encoding="utf-8",
            )
            buf_fail = io.StringIO()
            with contextlib.redirect_stdout(buf_fail):
                rc_fail = upd.main(base_args + ["--sibling-reports-dir", str(missing_sib), "--check", "--strict"])
            self.assertEqual(rc_fail, 1, "Standalone mode MUST STILL FAIL when a repo-owned metric drifts!")
            self.assertIn("[FAIL]", buf_fail.getvalue())

    def test_commit_invariance_default_survives_commit_and_live_git_flag_is_opt_in(self):
        """Committing UNIFIED_PROJECT_PROGRESS.md must NOT self-invalidate `--check`."""
        snap = _build_snapshot()
        with _make_scratch_dir() as td:
            repo = Path(td) / "commit_inv_repo"
            repo.mkdir()
            fx = _populate_clean_fixture(repo, snap)

            def git(*args: str) -> None:
                proc = subprocess.run(
                    ["git", *args],
                    cwd=str(repo),
                    stdout=subprocess.PIPE,
                    stderr=subprocess.PIPE,
                    text=True,
                )
                self.assertEqual(proc.returncode, 0, f"git {args} failed: {proc.stderr}")

            git("init", "-b", "main")
            git("config", "user.email", "test@example.com")
            git("config", "user.name", "Test User")
            git("add", ".")
            git("commit", "-m", "initial clean fixture")
            git("checkout", "-b", "feature/commit-invariant-check")

            out_md = fx["reports_dir"] / "UNIFIED_PROJECT_PROGRESS.md"
            common_args = [
                "--repo", str(repo),
                "--snapshot", str(fx["snapshot"]),
                "--ledger-md", str(fx["ledger_md"]),
                "--policy", str(fx["policy"]),
                "--reports-dir", str(fx["reports_dir"]),
                "--client-root", str(fx["client_src"]),
                "--sibling-reports-dir", str(Path(td) / "no_sibling"),
                "--upstream-ref", "main",
                "--out", str(out_md),
            ]

            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                rc_gen = upd.main(common_args)
            self.assertEqual(rc_gen, 0, buf.getvalue())
            text = out_md.read_text(encoding="utf-8")
            self.assertIn("Commit-Invariant Mode", text)
            self.assertNotIn("feature/commit-invariant-check", text)

            # Commit the generated dashboard — HEAD SHA advances, yet `--check` MUST stay 0.
            git("add", "reports/bevy_showcase/UNIFIED_PROJECT_PROGRESS.md")
            git("commit", "-m", "commit generated unified dashboard")

            buf_chk = io.StringIO()
            with contextlib.redirect_stdout(buf_chk):
                rc_chk = upd.main(common_args + ["--check"])
            self.assertEqual(rc_chk, 0, buf_chk.getvalue())

            # Opt-in `--include-live-git` must expose live branch & unmerged commit table.
            buf_live = io.StringIO()
            with contextlib.redirect_stdout(buf_live):
                rc_live = upd.main(common_args + ["--include-live-git", "--stdout"])
            self.assertEqual(rc_live, 0)
            live_md = buf_live.getvalue()
            self.assertIn("feature/commit-invariant-check", live_md)
            self.assertIn("commit generated unified dashboard", live_md)


if __name__ == "__main__":
    unittest.main()
