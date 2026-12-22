#!/usr/bin/env python3
"""
M101-Unify — Stdlib Unit & Anti-Tautology Negative-Control Test Suite for:
  - `tools/check_progress_sync.py`
  - `tools/check_critic_ratchet.py`
  - `tools/critic_policy.json`

All temporary scratch artifacts are strictly created under `E:\\tmp\\jianghu\\m101_unify_test_scratch`
(zero writes to Disk C: or D:).
"""

from __future__ import annotations

import copy
import json
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent.parent
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from tools import check_critic_ratchet as cr  # noqa: E402
from tools import check_progress_sync as ps  # noqa: E402

E_TEST_SCRATCH = Path(r"E:\tmp\jianghu\m101_unify_test_scratch")
LIVE_REPORTS_DIR = REPO_ROOT / "reports" / "bevy_showcase"
LIVE_POLICY_PATH = REPO_ROOT / "tools" / "critic_policy.json"


def _make_canonical_snapshot() -> dict[str, Any]:
    """Build a canonical M100 UNIFIED_PROGRESS_SNAPSHOT.json fixture matching Rust SSOT math."""
    pillars_spec = [
        ("WORLD_ATLAS_BREADTH", "Atlas&Rooms", "大宋二十三路版图与建筑室内剖面", 10_000, 6_200, "HIGH", "Struggle 1 · Absorption Gap"),
        ("CHARGEN_BIOMECH_V2", "CharGen v2", "角色多样性、骨骼精度与仿生步态", 8_800, 6_800, "HIGH", "Report 70 §3.1 · M98 CharGen-ECS v2.0"),
        ("ZEROCLIP_PHYSICS_SDF", "ZeroClip SDF", "精确零穿模与全场景刚柔物理", 8_600, 7_400, "MODERATE", "Struggle 2-3 · Law 4 (M99 v14/v15)"),
        ("ASSET_PBR_FIDELITY", "Assets&PBR", "3D资产精雕、PBR材质与植被生态", 9_400, 7_600, "MODERATE", "Struggle 1 & #6 · M100 Hero GLB/KTX2"),
        ("COMBAT_BOSSES_DUNGEONS", "Combat&Boss", "实时武学战斗、首领连战与地宫", 8_600, 7_200, "MODERATE", "M80/M83/M88 Verification"),
        ("LIVING_SOCIETY_ECONOMY", "Life&Econ", "十万民生、神级庖厨、商道与御榜悬赏", 8_800, 6_400, "MODERATE", "M45/M48/M90/M92/M95 Audit"),
        ("DUAL_VIEW_TOOLING", "DualView", "双视角模式（等距实战/建筑运维）与开发工具链", 9_200, 6_400, "MODERATE", "Law 5 · Zero-Recompile Spec Plane"),
        ("DUAL_TRUTH_QA_CRITICS", "DualTruthQA", "双重真值质检、尾险门禁与真人实玩", 9_200, 5_800, "HIGH", "Law 1 · Tail-Risk + 1:1 Audit"),
    ]
    pillars = []
    for code, short_en, title_zh, b_bps, d_bps, sev, ref in pillars_spec:
        eff = ps.compute_effective_bps(b_bps, d_bps)
        d_gap = 10_000 - d_bps
        over = max(0, b_bps - eff)
        pillars.append(
            {
                "code": code,
                "short_en": short_en,
                "title_en": code,
                "title_zh": title_zh,
                "breadth_bps": b_bps,
                "depth_bps": d_bps,
                "effective_bps": eff,
                "depth_gap_bps": d_gap,
                "overstatement_bps": over,
                "breadth_pct": ps.fmt_pct_x10(b_bps),
                "depth_pct": ps.fmt_pct_x10(d_bps),
                "effective_pct": ps.fmt_pct_x10(eff),
                "depth_gap_pct": ps.fmt_pct_x10(d_gap),
                "overstatement_pct": ps.fmt_pct_x10(over),
                "severity": sev,
                "severity_zh": "高优缺口" if sev == "HIGH" else "中度缺口",
                "report70_ref": ref,
                "verified_en": "Verified",
                "verified_zh": "已验证",
                "open_gaps_en": "Open gap",
                "open_gaps_zh": "待闭环",
            }
        )

    b_mean = sum(p["breadth_bps"] for p in pillars) // len(pillars)
    d_mean = sum(p["depth_bps"] for p in pillars) // len(pillars)
    w3 = sum(sorted(p["depth_bps"] for p in pillars)[:3]) // 3
    honest = (40 * d_mean + 35 * w3 + 25 * b_mean) // 100
    unclosed = 10_000 - honest
    inflation = b_mean - honest

    return {
        "schema_version": 1,
        "milestone_tag": "M100",
        "state_hash_hex": "c39094ea5f0d8c3e",
        "formula": "0.40*DepthMean + 0.35*Worst3Depth + 0.25*BreadthMean",
        "rollup": {
            "breadth_mean_bps": b_mean,
            "depth_mean_bps": d_mean,
            "worst3_depth_bps": w3,
            "honest_overall_bps": honest,
            "unclosed_gap_bps": unclosed,
            "proxy_inflation_bps": inflation,
            "breadth_mean_pct": ps.fmt_pct_x10(b_mean),
            "depth_mean_pct": ps.fmt_pct_x10(d_mean),
            "worst3_depth_pct": ps.fmt_pct_x10(w3),
            "honest_overall_pct": ps.fmt_pct_x10(honest),
            "unclosed_gap_pct": ps.fmt_pct_x10(unclosed),
            "proxy_inflation_pct": ps.fmt_pct_x10(inflation),
            "critical_gap_count": 0,
            "high_gap_count": 3,
            "moderate_gap_count": 5,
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


def _render_matching_ledger_md(snap: dict[str, Any]) -> str:
    r = snap["rollup"]
    lines = [
        "# Xingzhe Jianghu — M97–M100 Report-70 Gap-Aware Completion & Progress Ledger (缺口感知进度总账)",
        "",
        f"- **Honest Full-Game Completion (缺口折算综合完成度)**: **`{ps.fmt_pct_x10(r['honest_overall_bps'])}`** | **Unclosed Gap (待闭环缺口)**: **`{ps.fmt_pct_x10(r['unclosed_gap_bps'])}`**",
        f"- **Surface Breadth Mean (表层覆盖均值)**: `{ps.fmt_pct_x10(r['breadth_mean_bps'])}` vs. **Production Depth Mean (深度实装均值)**: `{ps.fmt_pct_x10(r['depth_mean_bps'])}` | **Worst-3 Tail Depth (最弱三项尾险)**: `{ps.fmt_pct_x10(r['worst3_depth_bps'])}`",
        f"- **Proxy Overstatement Guard (防虚高校验)**: Breadth-only checklists would overstate completion by **`+{ps.fmt_pct_x10(r['proxy_inflation_bps'])}`**; open gaps: **`{r['critical_gap_count']} Critical` · `{r['high_gap_count']} High` · `{r['moderate_gap_count']} Moderate`**",
        f"- **Deterministic Ledger Hash**: `{snap['state_hash_hex']}` (formula: `0.40*DepthMean + 0.35*Worst3Depth + 0.25*BreadthMean`)",
        "",
        "## 1. Eight-Pillar Breakdown (Breadth vs. Depth & Explicit Open Gaps)",
        "",
        "| Pillar | Breadth | Depth | Effective | Gap | Severity | Report-70 Anchor | Verified Now | Open Gaps (Zero Greenwashing) |",
        "|---|---:|---:|---:|---:|:---:|---|---|---|",
    ]
    for p in snap["pillars"]:
        lines.append(
            f"| `{p['code']}` ({p['title_zh']}) | {ps.fmt_pct_x10(p['breadth_bps'])} | "
            f"**{ps.fmt_pct_x10(p['depth_bps'])}** | **{ps.fmt_pct_x10(p['effective_bps'])}** | "
            f"-{ps.fmt_pct_x10(p['depth_gap_bps'])} | **{p['severity']}** | "
            f"{p['report70_ref']} | {p['verified_en']} | {p['open_gaps_en']} |"
        )
    return "\n".join(lines) + "\n"


def _write_clean_client_surfaces(client_dir: Path) -> None:
    """Create clean SSOT-wired Rust client fixture files (including allowed tests & comments)."""
    client_dir.mkdir(parents=True, exist_ok=True)
    (client_dir / "world_map.rs").write_text(
        """
// Doc comment mentioning legacy Geo 100.0% / Prod 57.5% is excluded.
pub fn banner(filter: &str) -> String {
    let tier_label = "★Full {} (100%) · 精雕";
    let _ = tier_label;
    jianghu_core::UnifiedProgressSnapshot::canonical().format_atlas_banner(filter)
}

#[cfg(test)]
mod tests {
    #[test]
    fn checks_live_format() {
        let s = super::banner("All");
        assert!(s.contains("71.1%") || s.contains("Geo 100.0%"));
    }
}
""",
        encoding="utf-8",
    )
    (client_dir / "wuxia_mythos.rs").write_text(
        """
/* Nested block comment /* Prod 71.1% Geo 100.0% */ ignored cleanly */
pub fn archviz_tail() -> String {
    jianghu_core::UnifiedProgressSnapshot::canonical().format_archviz_gap_tail()
}
""",
        encoding="utf-8",
    )
    (client_dir / "anatomy_hud.rs").write_text(
        """
pub fn tab5() -> (String, String) {
    let snap = jianghu_core::UnifiedProgressSnapshot::canonical();
    let det_note = "溯源总录: {} 条 · 100% 确定性 StateHash 锚定";
    let _ = det_note;
    (snap.format_anatomy_tab5_title(), snap.format_anatomy_tab5_body())
}
""",
        encoding="utf-8",
    )
    (client_dir / "options_menu.rs").write_text(
        """
pub fn options_footer() -> String {
    let snap = jianghu_core::UnifiedProgressSnapshot::canonical();
    format!("Prod {}", jianghu_core::CompletionRollup::fmt_pct_x10(snap.rollup.honest_overall_bps))
}

#[cfg(test)]
mod tests {
    #[test]
    fn options_footer_test_ignored_by_scanner() {
        let _ = "Prod 76.0% Gap -24.0%";
    }
}
""",
        encoding="utf-8",
    )
    (client_dir / "spec_playback.rs").write_text(
        """
pub fn spec_playback_badge(preset_id: &str) -> String {
    format!("[F6] Spec Playback: {preset_id}")
}

#[cfg(test)]
mod tests {
    #[test]
    fn spec_playback_test_ignored_by_scanner() {
        let _ = "Prod 78.3% Gap -21.7%";
    }
}
""",
        encoding="utf-8",
    )
    (client_dir / "guoman_style.rs").write_text(
        """
pub fn art_style_label(is_guoman: bool) -> &'static str {
    if is_guoman { "国漫绘卷" } else { "写实古韵" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn guoman_style_test_ignored_by_scanner() {
        let _ = "Prod 87.4% Gap -12.6%";
    }
}
""",
        encoding="utf-8",
    )
    (client_dir / "guoman_story_ui.rs").write_text(
        """
pub fn compass_label(shichen: &str) -> String {
    format!("◆ {shichen} 08:36")
}

#[cfg(test)]
mod tests {
    #[test]
    fn guoman_story_ui_test_ignored_by_scanner() {
        let _ = "Prod 87.4% Gap -12.6%";
    }
}
""",
        encoding="utf-8",
    )
    (client_dir / "zeroclip_runtime.rs").write_text(
        """
pub fn telemetry_line(actors: u32, residual_mm: f32) -> String {
    format!("零穿物理60Hz | 人群 {actors} | 残余 {residual_mm:.3}mm")
}

#[cfg(test)]
mod tests {
    #[test]
    fn zeroclip_runtime_test_ignored_by_scanner() {
        let _ = "Prod 87.4% Gap -12.6%";
    }
}
""",
        encoding="utf-8",
    )
    (client_dir / "showcase.rs").write_text(
        """
fn m97_finale_subtitle() -> &'static str {
    static CACHE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CACHE
        .get_or_init(|| jianghu_core::UnifiedProgressSnapshot::canonical().format_showcase_finale_subtitle())
        .as_str()
}

fn world_map_shot_caption() -> &'static str {
    static CACHE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CACHE
        .get_or_init(|| jianghu_core::UnifiedProgressSnapshot::canonical().format_world_map_shot_caption())
        .as_str()
}

fn initial_caption(kind: ShowcaseKind) -> String {
    match kind {
        ShowcaseKind::Wave5BEmpire100M96 => {
            "M96 Wave 5B Final Graduation · 100.0% 23/23 Circuits".to_owned()
        }
        ShowcaseKind::DualViewGapEvalM97 => {
            "M97 Dual View-Mode + Report-70 Gap-Aware Progress Ledger".to_owned()
        }
        ShowcaseKind::WorldMapCoverageAtlas => world_map_shot_caption().to_owned(),
    }
}

fn eval_dual_view_gap_eval_m97_showcase(&mut self) -> String {
    // Beat 4 comment mentioning Geo 100.0% · Prod 57.5% must be ignored
    let snap = jianghu_core::UnifiedProgressSnapshot::canonical();
    let _badge = snap.format_showcase_beat14_badge();
    m97_finale_subtitle().to_owned()
}

fn eval_world_map_coverage_shot(&mut self) -> String {
    world_map_shot_caption().to_owned()
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_caption_not_flagged() {
        let legacy = "Geo 100.0% · Prod 57.5% · Gap -42.5%";
        assert!(!legacy.is_empty());
    }
}
""",
        encoding="utf-8",
    )


class TestProgressSyncAntiDriftGate(unittest.TestCase):
    """Tests for `tools/check_progress_sync.py` including mandatory anti-tautology controls (a) & (b)."""

    def setUp(self) -> None:
        E_TEST_SCRATCH.mkdir(parents=True, exist_ok=True)
        self.tmp = Path(tempfile.mkdtemp(prefix="sync_", dir=str(E_TEST_SCRATCH)))
        self.snap_path = self.tmp / "UNIFIED_PROGRESS_SNAPSHOT.json"
        self.md_path = self.tmp / "M97_GAP_COMPLETION_LEDGER.md"
        self.client_dir = self.tmp / "client_src"

        self.snap = _make_canonical_snapshot()
        self.snap_path.write_text(json.dumps(self.snap, indent=2, ensure_ascii=False), encoding="utf-8")
        self.md_path.write_text(_render_matching_ledger_md(self.snap), encoding="utf-8")
        _write_clean_client_surfaces(self.client_dir)

    def tearDown(self) -> None:
        shutil.rmtree(self.tmp, ignore_errors=True)

    def test_clean_fixture_passes_api_and_cli(self) -> None:
        res = ps.run_progress_sync_check(self.snap_path, self.md_path, self.client_dir)
        self.assertTrue(res.ok, f"Expected clean fixture to PASS, got violations: {res.violations}")
        self.assertEqual(res.violations, [])
        self.assertEqual(res.summary["honest_overall_bps"], 7105)
        self.assertEqual(res.summary["honest_overall_pct"], "71.1%")

        proc = subprocess.run(
            [
                sys.executable,
                str(REPO_ROOT / "tools" / "check_progress_sync.py"),
                "--snapshot",
                str(self.snap_path),
                "--ledger-md",
                str(self.md_path),
                "--client-root",
                str(self.client_dir),
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc.returncode, 0, f"CLI failed unexpectedly:\n{proc.stdout}\n{proc.stderr}")
        self.assertIn("VERDICT: PASS", proc.stdout)

    def test_negative_control_a_rejects_stale_hardcoded_pct_in_client_files(self) -> None:
        """
        Mandatory Anti-Tautology Control (a):
        Injecting stale hardcoded `"57.5%"`, `"Geo 100.0%"`, `"Gap -42.5%"`, or `"Prod 71.1%"`
        into ANY client HUD or M97+/WorldMapShot showcase file MUST cause check_progress_sync.py to FAIL!
        """
        injections = [
            ("world_map.rs", 'pub fn stale() -> &\'static str { "Prod 57.5% stale banner" }\n', "57.5%"),
            ("wuxia_mythos.rs", 'pub fn stale() -> &\'static str { "Geo 100.0% hardcoded" }\n', "Geo 100.0%"),
            ("anatomy_hud.rs", 'pub fn stale() -> &\'static str { "Gap -42.5% legacy" }\n', "Gap -42.5%"),
            ("options_menu.rs", 'pub fn stale() -> &\'static str { "Prod 76.0% stale options footer" }\n', "76.0%"),
            ("spec_playback.rs", 'pub fn stale() -> &\'static str { "Prod 78.3% stale spec overlay" }\n', "78.3%"),
            ("guoman_style.rs", 'pub fn stale() -> &\'static str { "Prod 87.4% stale art style banner" }\n', "87.4%"),
            ("guoman_story_ui.rs", 'pub fn stale() -> &\'static str { "Geo 100.0% stale compass caption" }\n', "Geo 100.0%"),
            ("zeroclip_runtime.rs", 'pub fn stale() -> &\'static str { "Depth 86.0% stale zeroclip label" }\n', "86.0%"),
            (
                "showcase.rs",
                'fn eval_m99_extra(&self) -> &\'static str { "PROD 71.1% (GAP -29.0%)" }\n',
                "71.1%",
            ),
        ]
        for filename, snippet, token in injections:
            with self.subTest(file=filename, token=token):
                _write_clean_client_surfaces(self.client_dir)
                target = self.client_dir / filename
                original = target.read_text(encoding="utf-8")
                # Inject before `#[cfg(test)]` if present so it sits in live production code.
                if "#[cfg(test)]" in original:
                    mutated = original.replace("#[cfg(test)]", snippet + "\n#[cfg(test)]", 1)
                else:
                    mutated = original + "\n" + snippet
                target.write_text(mutated, encoding="utf-8")

                res = ps.run_progress_sync_check(self.snap_path, self.md_path, self.client_dir)
                self.assertFalse(res.ok, f"Anti-drift gate FAILED to catch {token!r} injected in {filename}!")
                joined = "\n".join(res.violations)
                self.assertIn(filename, joined)
                self.assertIn("Hardcoded % Drift", joined)

        # Also verify real CLI returns exit code 1 on injected hardcoded string.
        proc = subprocess.run(
            [
                sys.executable,
                str(REPO_ROOT / "tools" / "check_progress_sync.py"),
                "--snapshot",
                str(self.snap_path),
                "--ledger-md",
                str(self.md_path),
                "--client-root",
                str(self.client_dir),
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc.returncode, 1, "CLI must exit 1 on hardcoded % drift")
        self.assertIn("VERDICT: FAIL", proc.stdout)

    def test_negative_control_a_showcase_worldmap_arm_injection_caught(self) -> None:
        """Verify hardcoded completion string inside ShowcaseKind::WorldMapCoverageAtlas match arm is caught."""
        sc_path = self.client_dir / "showcase.rs"
        txt = sc_path.read_text(encoding="utf-8").replace(
            "ShowcaseKind::WorldMapCoverageAtlas => world_map_shot_caption().to_owned(),",
            'ShowcaseKind::WorldMapCoverageAtlas => "Song Atlas (Geo 100.0% 23/23 · Prod 71.1%)".to_owned(),',
            1,
        )
        sc_path.write_text(txt, encoding="utf-8")
        res = ps.run_progress_sync_check(self.snap_path, self.md_path, self.client_dir)
        self.assertFalse(res.ok)
        self.assertTrue(any("showcase.rs:" in v and "Geo 100.0%" in v for v in res.violations))

    def test_negative_control_a_showcase_top_level_m97_and_worldmap_helpers_caught(self) -> None:
        """
        Verify hardcoded completion strings inside top-level `fn m97_finale_subtitle()` and
        `fn world_map_shot_caption()` helpers in `showcase.rs` are caught (closes verifier-2 blind spot).
        """
        # Case 1: Hardcoded % inside `fn m97_finale_subtitle()`
        _write_clean_client_surfaces(self.client_dir)
        sc_path = self.client_dir / "showcase.rs"
        txt1 = sc_path.read_text(encoding="utf-8").replace(
            "jianghu_core::UnifiedProgressSnapshot::canonical().format_showcase_finale_subtitle()",
            '"GEO 100.0% · PROD 71.1% (GAP -29.0%)".to_owned()',
            1,
        )
        sc_path.write_text(txt1, encoding="utf-8")
        res1 = ps.run_progress_sync_check(self.snap_path, self.md_path, self.client_dir)
        self.assertFalse(res1.ok, "Failed to catch hardcoded % inside top-level `fn m97_finale_subtitle()`!")
        self.assertTrue(any("showcase.rs:" in v and "GEO 100.0%" in v for v in res1.violations))

        # Case 2: Hardcoded % inside `fn world_map_shot_caption()`
        _write_clean_client_surfaces(self.client_dir)
        txt2 = sc_path.read_text(encoding="utf-8").replace(
            "jianghu_core::UnifiedProgressSnapshot::canonical().format_world_map_shot_caption()",
            '"Song Atlas · Geo 100.0% · Prod 57.5%".to_owned()',
            1,
        )
        sc_path.write_text(txt2, encoding="utf-8")
        res2 = ps.run_progress_sync_check(self.snap_path, self.md_path, self.client_dir)
        self.assertFalse(res2.ok, "Failed to catch hardcoded % inside top-level `fn world_map_shot_caption()`!")
        self.assertTrue(any("showcase.rs:" in v and "57.5%" in v for v in res2.violations))

    def test_negative_control_b_rejects_hash_and_honest_overall_mismatch(self) -> None:
        """
        Mandatory Anti-Tautology Control (b):
        Mismatched `StateHash`, mismatched `honest_overall`, or pillar drift between JSON and
        `M97_GAP_COMPLETION_LEDGER.md` MUST cause check_progress_sync.py to FAIL!
        """
        # Case 1: StateHash mismatch
        bad_hash_md = self.md_path.read_text(encoding="utf-8").replace("c39094ea5f0d8c3e", "deadbeef00001111")
        self.md_path.write_text(bad_hash_md, encoding="utf-8")
        res_hash = ps.run_progress_sync_check(self.snap_path, self.md_path, self.client_dir)
        self.assertFalse(res_hash.ok, "Gate failed to reject StateHash mismatch!")
        self.assertTrue(any("[JSON<->MD Hash]" in v for v in res_hash.violations))

        # Case 2: honest_overall mismatch in Markdown
        self.md_path.write_text(_render_matching_ledger_md(self.snap), encoding="utf-8")
        bad_pct_md = self.md_path.read_text(encoding="utf-8").replace("**`71.1%`**", "**`74.5%`**", 1)
        self.md_path.write_text(bad_pct_md, encoding="utf-8")
        res_pct = ps.run_progress_sync_check(self.snap_path, self.md_path, self.client_dir)
        self.assertFalse(res_pct.ok, "Gate failed to reject honest_overall JSON<->MD mismatch!")
        self.assertTrue(any("honest_overall_pct" in v for v in res_pct.violations))

        # Case 3: Single pillar depth mismatch in Markdown
        self.md_path.write_text(_render_matching_ledger_md(self.snap), encoding="utf-8")
        bad_pillar_md = self.md_path.read_text(encoding="utf-8").replace("| 100.0% | **62.0%** |", "| 100.0% | **69.0%** |", 1)
        self.md_path.write_text(bad_pillar_md, encoding="utf-8")
        res_pil = ps.run_progress_sync_check(self.snap_path, self.md_path, self.client_dir)
        self.assertFalse(res_pil.ok, "Gate failed to reject single-pillar depth mismatch!")
        self.assertTrue(any("WORLD_ATLAS_BREADTH" in v for v in res_pil.violations))

    def test_negative_control_b_rejects_report70_formula_and_greenwashing_breach(self) -> None:
        """Verify Report-70 integer formula tampering or greenwashing honest >= breadth is rejected."""
        tampered = copy.deepcopy(self.snap)
        # Inflate honest_overall_bps to equal breadth_mean_bps (greenwashing!)
        tampered["rollup"]["honest_overall_bps"] = tampered["rollup"]["breadth_mean_bps"]
        tampered["rollup"]["honest_overall_pct"] = ps.fmt_pct_x10(tampered["rollup"]["honest_overall_bps"])
        tampered["rollup"]["unclosed_gap_bps"] = 10_000 - tampered["rollup"]["honest_overall_bps"]
        tampered["rollup"]["unclosed_gap_pct"] = ps.fmt_pct_x10(tampered["rollup"]["unclosed_gap_bps"])
        tampered["rollup"]["proxy_inflation_bps"] = 0
        tampered["rollup"]["proxy_inflation_pct"] = "0.0%"

        self.snap_path.write_text(json.dumps(tampered, indent=2), encoding="utf-8")
        self.md_path.write_text(_render_matching_ledger_md(tampered), encoding="utf-8")

        res = ps.run_progress_sync_check(self.snap_path, self.md_path, self.client_dir)
        self.assertFalse(res.ok, "Gate failed to reject greenwashed honest_overall_bps == breadth_mean_bps!")
        joined = "\n".join(res.violations)
        self.assertIn("[Report-70 Formula]", joined)
        self.assertIn("[Report-70 Zero-Greenwashing]", joined)

    def test_rust_lexer_preserves_exact_line_numbers_across_crlf_raw_and_continued_strings(self) -> None:
        """Verify CRLF, backslash-continued strings, raw strings, and #[cfg(test)] keep exact line numbers."""
        src = (
            "pub fn a() -> &'static str {\r\n"
            "    let multi = \"line1 \\\r\n"
            "        line2\";\r\n"
            "    let raw = r#\"clean raw\"#;\r\n"
            "    let _ = (multi, raw);\r\n"
            "    \"Geo 100.0% stale\"\r\n"
            "}\r\n"
            "#[cfg(test)]\r\n"
            "mod tests {\r\n"
            "    const OK_IN_TEST: &str = \"57.5% Geo 100.0%\";\r\n"
            "}\r\n"
        )
        san, strings = ps.strip_rust_comments_and_tests(src)
        self.assertEqual(len(san.splitlines()), len(src.splitlines()))
        hit = [(ln, s) for ln, s in strings if "Geo 100.0%" in s]
        self.assertEqual(hit, [(6, "Geo 100.0% stale")])


class TestCriticRatchetPolicyGate(unittest.TestCase):
    """Tests for `tools/critic_policy.json` & `tools/check_critic_ratchet.py` including controls (c) & (d)."""

    def setUp(self) -> None:
        E_TEST_SCRATCH.mkdir(parents=True, exist_ok=True)
        self.tmp = Path(tempfile.mkdtemp(prefix="ratchet_", dir=str(E_TEST_SCRATCH)))
        self.reports_dir = self.tmp / "reports"
        self.reports_dir.mkdir()
        self.policy_path = self.tmp / "critic_policy.json"

        # Copy ALL 6 REAL live reports & live policy so tests validate live repo formats & ratchets!
        shutil.copy2(LIVE_POLICY_PATH, self.policy_path)
        for key in ("sota_visual", "dual_view_qa", "twelve_discipline", "zeroclip", "asset_pbr", "progress_snapshot"):
            fn = cr.REPORT_FILENAMES[key]
            shutil.copy2(LIVE_REPORTS_DIR / fn, self.reports_dir / fn)

    def tearDown(self) -> None:
        shutil.rmtree(self.tmp, ignore_errors=True)

    def test_real_policy_and_live_markdown_reports_pass_and_emit_summary_report(self) -> None:
        report_out = self.tmp / "UNIFIED_CRITIC_SUMMARY.md"
        proc = subprocess.run(
            [
                sys.executable,
                str(REPO_ROOT / "tools" / "check_critic_ratchet.py"),
                "--policy",
                str(self.policy_path),
                "--reports-dir",
                str(self.reports_dir),
                "--report",
                str(report_out),
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc.returncode, 0, f"Ratchet gate failed on real baseline:\n{proc.stdout}\n{proc.stderr}")
        self.assertIn("VERDICT: PASS", proc.stdout)
        self.assertTrue(report_out.is_file())
        md = report_out.read_text(encoding="utf-8")
        self.assertIn("`PASS`", md)
        self.assertIn("`visual_sota`", md)
        self.assertIn("`zeroclip_v15`", md)
        self.assertIn("`asset_pbr_m100`", md)
        self.assertIn("`unified_progress_ledger`", md)

    def test_negative_control_c_rejects_single_tail_risk_frame_dip_and_zeroclip_1_tri(self) -> None:
        """
        Mandatory Anti-Tautology Control (c):
        (1) Single tail-risk frame dip (`min=80.0` in header OR single table row `**80.0**`) -> FAIL!
        (2) Even `1` intersecting ZeroClip triangle (mid-sit, seated, cumulative) or `1` CCD tunnel -> FAIL!
        """
        # Sub-case 1: Header min=80.0 dip
        sota_p = self.reports_dir / cr.REPORT_FILENAMES["sota_visual"]
        orig_sota = sota_p.read_text(encoding="utf-8")
        sota_p.write_text(re.sub(r"min=\d+(?:\.\d+)?", "min=80.0", orig_sota, count=1), encoding="utf-8")
        res1, _, _ = cr.run_critic_ratchet_check(self.policy_path, self.reports_dir)
        self.assertFalse(res1.ok, "Ratchet gate failed to reject worst_frame min=80.0 dip!")
        failed_keys_1 = [ev.rule.policy_key for ev in res1.evaluations if not ev.passed]
        self.assertIn("worst_frame_min", failed_keys_1)

        # Sub-case 2: Single frame row dip in table EVEN when header still claims passing min!
        sota_p.write_text(
            re.sub(
                r"\|\s*\*\*\d+(?:\.\d+)?\*\*\s*\|\s*\*\*[A-Z+]+\*\*\s*\|",
                "| **80.0** | **B** |",
                orig_sota,
                count=1,
            ),
            encoding="utf-8",
        )
        res2, _, _ = cr.run_critic_ratchet_check(self.policy_path, self.reports_dir)
        self.assertFalse(res2.ok, "Ratchet gate failed to reject single per-keyframe table dip to 80.0!")
        self.assertIn("worst_frame_min", [ev.rule.policy_key for ev in res2.evaluations if not ev.passed])
        sota_p.write_text(orig_sota, encoding="utf-8")

        # Sub-case 3: Single intersecting triangle in ZeroClip Mid-Sit f19 (`0` tris -> `1` tris)
        zc_p = self.reports_dir / cr.REPORT_FILENAMES["zeroclip"]
        orig_zc = zc_p.read_text(encoding="utf-8")
        mutated_zc = orig_zc.replace(
            "| **`344` tris** | **`0` tris** |",
            "| **`344` tris** | **`1` tris** |",
            1,
        )
        zc_p.write_text(mutated_zc, encoding="utf-8")

        proc = subprocess.run(
            [
                sys.executable,
                str(REPO_ROOT / "tools" / "check_critic_ratchet.py"),
                "--policy",
                str(self.policy_path),
                "--reports-dir",
                str(self.reports_dir),
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc.returncode, 1, "CLI must exit 1 when ZeroClip has 1 intersecting triangle!")
        self.assertIn("[FAIL] zeroclip_v15.max_midsit_tris", proc.stdout)
        self.assertIn("VERDICT: FAIL", proc.stdout)

        # Sub-case 4: Single 4x CCD tunnel regression (`0` tunnels -> `1` tunnels)
        zc_p.write_text(
            orig_zc.replace("| **`0` tunnels**", "| **`1` tunnels**", 1),
            encoding="utf-8",
        )
        res4, _, _ = cr.run_critic_ratchet_check(self.policy_path, self.reports_dir)
        self.assertFalse(res4.ok)
        self.assertIn("max_ccd_tunnels", [ev.rule.policy_key for ev in res4.evaluations if not ev.passed])

    def test_negative_control_d_rejects_policy_floor_downgrade_and_ceiling_relaxation(self) -> None:
        """
        Mandatory Anti-Tautology Control (d):
        Attempting to lower ANY floor or raise ANY max-defect ceiling in `critic_policy.json`
        MUST be rejected with an explicit error (both Python API and CLI `--baseline-policy`)!
        """
        old_policy = json.loads(self.policy_path.read_text(encoding="utf-8"))

        # Case 1: Attempt to lower visual floor `sota_mean_min` and progress floor `honest_overall_bps_min`
        downgraded_floor = copy.deepcopy(old_policy)
        downgraded_floor["visual_sota"]["sota_mean_min"] = round(
            float(old_policy["visual_sota"]["sota_mean_min"]) - 2.0, 2
        )
        downgraded_floor["unified_progress_ledger"]["honest_overall_bps_min"] = (
            int(old_policy["unified_progress_ledger"]["honest_overall_bps_min"]) - 205
        )

        with self.assertRaises(cr.PolicyDowngradeError) as ctx_floor:
            cr.apply_monotonic_policy_update(old_policy, downgraded_floor)
        self.assertIn("Floor Downgrade REJECTED", str(ctx_floor.exception))
        self.assertIn("sota_mean_min", str(ctx_floor.exception))
        self.assertIn("honest_overall_bps_min", str(ctx_floor.exception))

        # Case 2: Attempt to relax defect ceiling `max_midsit_tris` and `wave5_max_ar7_drift_pct`
        relaxed_ceiling = copy.deepcopy(old_policy)
        relaxed_ceiling["zeroclip_v15"]["max_midsit_tris"] = int(old_policy["zeroclip_v15"]["max_midsit_tris"]) + 2
        relaxed_ceiling["asset_pbr_m100"]["wave5_max_ar7_drift_pct"] = round(
            float(old_policy["asset_pbr_m100"]["wave5_max_ar7_drift_pct"]) + 1.5, 2
        )

        with self.assertRaises(cr.PolicyDowngradeError) as ctx_ceil:
            cr.apply_monotonic_policy_update(old_policy, relaxed_ceiling)
        self.assertIn("Ceiling Relaxation REJECTED", str(ctx_ceil.exception))
        self.assertIn("max_midsit_tris", str(ctx_ceil.exception))
        self.assertIn("wave5_max_ar7_drift_pct", str(ctx_ceil.exception))

        # Case 3: CLI `--baseline-policy` rejects downgraded policy file with exit 1!
        bad_policy_file = self.tmp / "downgraded_policy.json"
        bad_policy_file.write_text(json.dumps(downgraded_floor, indent=2), encoding="utf-8")
        proc = subprocess.run(
            [
                sys.executable,
                str(REPO_ROOT / "tools" / "check_critic_ratchet.py"),
                "--policy",
                str(bad_policy_file),
                "--baseline-policy",
                str(self.policy_path),
                "--reports-dir",
                str(self.reports_dir),
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc.returncode, 1, "CLI --baseline-policy must reject floor downgrade with exit 1!")
        self.assertIn("[REJECT]", proc.stdout)
        self.assertIn("Floor Downgrade REJECTED", proc.stdout)

    def test_monotonic_ratchet_tightens_upward_and_never_weakens_floors(self) -> None:
        """Verify `--ratchet` monotonically raises floors on stronger metrics and never lowers tight floors."""
        old_policy = json.loads(self.policy_path.read_text(encoding="utf-8"))
        metrics, errs = cr.collect_live_metrics(self.reports_dir)
        self.assertEqual(errs, [])

        old_sota_min = float(old_policy["visual_sota"]["sota_mean_min"])
        old_wf_min = float(old_policy["visual_sota"]["worst_frame_min"])
        old_drift_max = float(old_policy["asset_pbr_m100"]["wave5_max_ar7_drift_pct"])
        old_honest_min = int(old_policy["unified_progress_ledger"]["honest_overall_bps_min"])

        # Boost SOTA mean +4.5 above floor & progress +250 bps above floor, while keeping worst_frame close to floor
        boosted = copy.deepcopy(metrics)
        boosted["visual_sota"]["sota_mean"] = round(old_sota_min + 4.5, 2)
        boosted["visual_sota"]["worst_frame"] = round(old_wf_min + 0.4, 2)  # (old+0.4)-1.5 < old -> MUST stay old!
        boosted["asset_pbr_m100"]["wave5_max_ar7_drift_pct"] = round(max(0.5, old_drift_max - 1.5), 2)
        boosted["unified_progress_ledger"]["honest_overall_bps"] = old_honest_min + 250

        proposed, changes = cr.propose_ratcheted_policy(old_policy, boosted, visual_margin=1.5, drift_margin_pct=0.5)
        # Transition MUST pass monotonic guard
        self.assertEqual(cr.validate_monotonic_transition(old_policy, proposed), [])
        # Tightened upward/downward axes
        self.assertEqual(proposed["visual_sota"]["sota_mean_min"], round(old_sota_min + 3.0, 2))
        self.assertEqual(proposed["visual_sota"]["worst_frame_min"], old_wf_min)  # NEVER lowered!
        self.assertEqual(
            proposed["asset_pbr_m100"]["wave5_max_ar7_drift_pct"],
            round(boosted["asset_pbr_m100"]["wave5_max_ar7_drift_pct"] + 0.5, 2),
        )
        self.assertEqual(proposed["unified_progress_ledger"]["honest_overall_bps_min"], old_honest_min + 250)
        self.assertGreaterEqual(len(changes), 3)

        # CLI `--ratchet --out` writes valid tightened policy
        ratchet_out = self.tmp / "ratcheted_policy.json"
        proc = subprocess.run(
            [
                sys.executable,
                str(REPO_ROOT / "tools" / "check_critic_ratchet.py"),
                "--policy",
                str(self.policy_path),
                "--reports-dir",
                str(self.reports_dir),
                "--ratchet",
                "--out",
                str(ratchet_out),
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc.returncode, 0, f"CLI --ratchet failed:\n{proc.stdout}\n{proc.stderr}")
        self.assertTrue(ratchet_out.is_file())
        written = json.loads(ratchet_out.read_text(encoding="utf-8"))
        self.assertEqual(cr.validate_monotonic_transition(old_policy, written), [])

    def test_live_frames_dir_ratchet_rejects_occluded_and_blown_live_captures(self) -> None:
        """Dual-Truth V2: `--live-frames-dir` evaluates real PNGs and FAILS on occluded/blown/UI-leak captures."""
        import numpy as np
        from PIL import Image

        live_dir = self.tmp / "live_frames"
        live_dir.mkdir()

        # Synthetic bad capture: near-camera flat clay occlusion + blown whiteout patch
        rng = np.random.default_rng(991)
        arr = (rng.uniform(0.25, 0.72, (360, 640, 3)) * 255).astype(np.uint8)
        arr[40:320, 120:520] = np.array([150, 125, 108], dtype=np.uint8)  # huge flat occluder
        arr[10:90, 20:180] = np.array([254, 253, 250], dtype=np.uint8)    # blown RGB>245 signage
        Image.fromarray(arr, "RGB").save(live_dir / "shot_00.png")

        ui_json = self.tmp / "ui_layout.json"
        ui_json.write_text(
            json.dumps(
                {
                    "locale": "zh",
                    "ui_boxes": [
                        {"id": "pill_a", "x": 100, "y": 100, "w": 120, "h": 30},
                        {"id": "pill_b", "x": 160, "y": 110, "w": 120, "h": 30},
                    ],
                    "ui_texts": ["汴京路 (M96) PBR+GI SRTM"],
                },
                ensure_ascii=False,
            ),
            encoding="utf-8",
        )

        # CLI `--live-frames-dir --live-only` MUST exit 1 and flag Dual-Truth V2 regressions!
        proc = subprocess.run(
            [
                sys.executable,
                str(REPO_ROOT / "tools" / "check_critic_ratchet.py"),
                "--policy",
                str(self.policy_path),
                "--live-frames-dir",
                str(live_dir),
                "--live-ui-layout",
                str(ui_json),
                "--live-only",
            ],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=False,
        )
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("SOURCE: LIVE_FRAMES_ONLY", proc.stdout)
        self.assertIn("dual_truth_v2_live_gates.max_flat_occlusion_pct", proc.stdout)
        self.assertIn("dual_truth_v2_live_gates.max_blown_rgb245_pct", proc.stdout)
        self.assertIn("dual_truth_v2_live_gates.max_ui_aabb_overlaps", proc.stdout)
        self.assertIn("dual_truth_v2_live_gates.max_zh_locale_dev_tag_leaks", proc.stdout)
        self.assertIn("VERDICT: FAIL", proc.stdout)


class TestStaticCrossCrateWiringAudit(unittest.TestCase):
    """Tests for `tools/check_progress_sync.py --verify-wiring` (SYS-12)."""

    def setUp(self) -> None:
        E_TEST_SCRATCH.mkdir(parents=True, exist_ok=True)
        self.tmp = Path(tempfile.mkdtemp(prefix="wiring_", dir=str(E_TEST_SCRATCH)))
        self.crates = self.tmp / "crates"

    def tearDown(self) -> None:
        shutil.rmtree(self.tmp, ignore_errors=True)

    def _seed_crates(self, *, wired_live: bool, only_in_comment_or_test: bool = False) -> None:
        (self.crates / "jianghu_core" / "src").mkdir(parents=True, exist_ok=True)
        (self.crates / "jianghu_world" / "src").mkdir(parents=True, exist_ok=True)
        (self.crates / "jianghu_sim" / "src").mkdir(parents=True, exist_ok=True)
        (self.crates / "jianghu_client" / "src").mkdir(parents=True, exist_ok=True)

        (self.crates / "jianghu_sim" / "src" / "living_campaign.rs").write_text("pub struct BiopicCampaignState;\n", encoding="utf-8")
        (self.crates / "jianghu_world" / "src" / "outer_bosses_crypts.rs").write_text("pub struct OuterBossSpec;\n", encoding="utf-8")
        (self.crates / "jianghu_world" / "src" / "macro_interiors.rs").write_text("pub fn build_macro_city_interior() {}\n", encoding="utf-8")
        (self.crates / "jianghu_core" / "src" / "resident_dna.rs").write_text("pub struct APoseCalibration45;\n", encoding="utf-8")
        (self.crates / "jianghu_sim" / "src" / "narrative_exam.rs").write_text("pub struct NarrativeExam;\n", encoding="utf-8")

        if wired_live:
            (self.crates / "jianghu_sim" / "src" / "sim.rs").write_text(
                "pub struct SimWorld { pub campaign: BiopicCampaignState, pub boss: OuterBossSpec, pub exam: NarrativeExam }\n",
                encoding="utf-8",
            )
            (self.crates / "jianghu_client" / "src" / "tomb_render.rs").write_text(
                "pub fn stream_crypt() { let _ = build_all_outer_bosses_and_crypts(); }\n",
                encoding="utf-8",
            )
            (self.crates / "jianghu_client" / "src" / "macro_streaming.rs").write_text(
                "pub fn stream_rooms() { let _ = build_macro_city_interior(); }\n",
                encoding="utf-8",
            )
            (self.crates / "jianghu_client" / "src" / "chargen_v2.rs").write_text(
                "pub const SONG_CITIZEN_72J_RIG_REL_PATH: &str = \"x\";\n"
                "pub fn rig() { let _ = (APoseCalibration45, SynthesisOptions::historical_song_strict()); }\n",
                encoding="utf-8",
            )
            (self.crates / "jianghu_client" / "src" / "actors.rs").write_text(
                "pub fn spawn_npc() -> &'static str { SONG_CITIZEN_72J_RIG_REL_PATH }\n",
                encoding="utf-8",
            )
        elif only_in_comment_or_test:
            # Negative control: mentions ONLY in comments or #[cfg(test)] MUST still report ORPHANED!
            (self.crates / "jianghu_sim" / "src" / "sim.rs").write_text(
                "// TODO wire BiopicCampaignState and OuterBossSpec and NarrativeExam\n"
                "#[cfg(test)]\nmod tests { fn t() { let _ = (BiopicCampaignState, OuterBossSpec, NarrativeExam); } }\n",
                encoding="utf-8",
            )
            (self.crates / "jianghu_client" / "src" / "chargen_v2.rs").write_text(
                "// APoseCalibration45\n#[cfg(test)]\nmod tests { fn t() { let _ = APoseCalibration45; } }\n",
                encoding="utf-8",
            )
            (self.crates / "jianghu_client" / "src" / "macro_streaming.rs").write_text("// build_macro_city_interior\n", encoding="utf-8")
            (self.crates / "jianghu_client" / "src" / "tomb_render.rs").write_text("// outer_bosses_crypts\n", encoding="utf-8")
            (self.crates / "jianghu_client" / "src" / "actors.rs").write_text("// SONG_CITIZEN_72J_RIG_REL_PATH\n", encoding="utf-8")
        else:
            for rel in (
                "jianghu_sim/src/sim.rs",
                "jianghu_client/src/tomb_render.rs",
                "jianghu_client/src/macro_streaming.rs",
                "jianghu_client/src/chargen_v2.rs",
                "jianghu_client/src/actors.rs",
            ):
                (self.crates / rel).write_text("pub fn noop() {}\n", encoding="utf-8")

    def test_wired_fixture_passes_static_wiring_audit(self) -> None:
        self._seed_crates(wired_live=True)
        res = ps.run_static_wiring_audit(self.crates)
        self.assertTrue(res.ok, res.to_dict())
        self.assertEqual(res.orphaned_count, 0)
        self.assertEqual(res.wired_count, len(ps.WIRING_PROBE_SPECS))

    def test_orphaned_and_comment_or_test_only_modules_fail_wiring_audit(self) -> None:
        self._seed_crates(wired_live=False, only_in_comment_or_test=True)
        res = ps.run_static_wiring_audit(self.crates)
        self.assertFalse(res.ok)
        self.assertEqual(res.wired_count, 0)
        self.assertEqual(res.orphaned_count, len(ps.WIRING_PROBE_SPECS))

    def test_live_repo_wiring_audit_honestly_reports_real_wiring_status(self) -> None:
        res = ps.run_static_wiring_audit(ps.DEFAULT_RUST_CRATES_DIR)
        by_id = {e.spec.probe_id: e for e in res.entries}
        self.assertEqual(res.missing_def_count, 0)
        # Positive control on live repo: historical_song_strict IS wired in chargen_v2.rs
        self.assertEqual(by_id["m106_song_strict_chargen"].status, "WIRED")


if __name__ == "__main__":
    unittest.main(verbosity=2)
