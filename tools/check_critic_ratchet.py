#!/usr/bin/env python3
"""
M101-Unify — Auto-Ratcheting Monotonic Critic Policy Gate (`单调棘轮质检门禁`).

Reads `tools/critic_policy.json` and audits ALL live quality & progress reports:
  - `M97_SOTA_VISUAL_CRITIC.md`      (SOTA mean, Report-70 tail-risk, worst frame, issues)
  - `M97_DUAL_VIEW_GAPS_QA.md`       (Photorealism, domain functional %, visual/track defects)
  - `M97_TWELVE_DISCIPLINE_CRITIC.md`(12-discipline panel score & pass count)
  - `M99_ZEROCLIP_SDF_AUDIT.md`      (Mid-sit / seated / cumulative tris, 4x CCD tunnels, 6-DoF slope)
  - `M100_ASSET_PBR_AUDIT.md`        (Wave 5A/5B total tris, max AR7 drift %, grounded count)
  - `UNIFIED_PROGRESS_SNAPSHOT.json` (Honest overall bps, worst-3 tail bps, depth mean bps, critical gaps)

Enforces Report-70 Law 1 strict non-regression:
  - Exit 0 = PASS (all floors met & all defect ceilings respected)
  - Exit 1 = REGRESSION / POLICY VIOLATION (exact failing metric, threshold & margin)

Supports:
  - `--ratchet`                      Compute strictly monotonic upward floor / downward ceiling proposals
  - `--ratchet --write`              Persist monotonically tightened policy to `--policy`
  - `--ratchet --out <path>`         Write ratcheted policy JSON to `<path>`
  - `--baseline-policy <old.json>`   Reject any downgrade in `--policy` compared to `<old.json>`
  - `--report <path>`                Emit unified EN-first / ZH-aux Markdown summary table
"""

from __future__ import annotations

import argparse
import copy
import json
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

# Ensure clean UTF-8 output under Windows PowerShell / piped stdout.
sys.stdout.reconfigure(encoding="utf-8", errors="replace")
sys.stderr.reconfigure(encoding="utf-8", errors="replace")

REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_POLICY_PATH = REPO_ROOT / "tools" / "critic_policy.json"
DEFAULT_REPORTS_DIR = REPO_ROOT / "reports" / "bevy_showcase"

REPORT_FILENAMES = {
    "sota_visual": "M97_SOTA_VISUAL_CRITIC.md",
    "dual_view_qa": "M97_DUAL_VIEW_GAPS_QA.md",
    "twelve_discipline": "M97_TWELVE_DISCIPLINE_CRITIC.md",
    "zeroclip": "M99_ZEROCLIP_SDF_AUDIT.md",
    "asset_pbr": "M100_ASSET_PBR_AUDIT.md",
    "progress_snapshot": "UNIFIED_PROGRESS_SNAPSHOT.json",
}


class PolicyDowngradeError(ValueError):
    """Raised whenever a policy update attempts to weaken a floor or raise a defect ceiling."""


@dataclass(frozen=True)
class PolicyRuleSpec:
    section: str
    policy_key: str
    metric_key: str
    comparator: str  # ">=" (floor) or "<=" (ceiling)
    value_type: str  # "float" or "int"
    unit: str
    label_en: str
    label_zh: str
    margin_kind: str  # "visual", "drift", "tris", "bps", "zero_lock", "exact_lock"


# Authoritative specification of every locked axis in `tools/critic_policy.json`.
POLICY_RULE_SPECS: tuple[PolicyRuleSpec, ...] = (
    # --- Visual SOTA ---
    PolicyRuleSpec("visual_sota", "sota_mean_min", "sota_mean", ">=", "float", "/100", "SOTA-Frontier Mean", "前沿视觉均值", "visual"),
    PolicyRuleSpec("visual_sota", "tail_risk_min", "tail_risk", ">=", "float", "/100", "Report-70 Tail-Risk SOTA", "尾险视觉评分", "visual"),
    PolicyRuleSpec("visual_sota", "worst_frame_min", "worst_frame", ">=", "float", "/100", "Worst Single-Frame SOTA", "最差单帧评分", "visual"),
    PolicyRuleSpec("visual_sota", "photorealism_min", "photorealism", ">=", "float", "/100", "Composite Photorealism", "写实综合评分", "visual"),
    PolicyRuleSpec("visual_sota", "twelve_discipline_min", "twelve_discipline", ">=", "float", "/100", "12-Discipline Panel Score", "十二科评审均值", "visual"),
    PolicyRuleSpec("visual_sota", "domain_pct_min", "domain_pct", ">=", "float", "%", "Domain Functional Expertise", "专业领域功能达标率", "visual"),
    PolicyRuleSpec("visual_sota", "max_visual_defects", "visual_defects", "<=", "int", "flags", "Visual + Track Defects", "视觉与轨迹缺陷数", "zero_lock"),
    PolicyRuleSpec("visual_sota", "max_sota_issues", "sota_issues", "<=", "int", "issues", "SOTA Flagged Issues", "SOTA标记异常数", "zero_lock"),
    # --- ZeroClip v15 ---
    PolicyRuleSpec("zeroclip_v15", "max_midsit_tris", "midsit_tris", "<=", "int", "tris", "Mid-Sit f19 Exact Tri Overlaps", "入座中段精确穿模面", "zero_lock"),
    PolicyRuleSpec("zeroclip_v15", "max_seated_tris", "seated_tris", "<=", "int", "tris", "Seated f31 Exact Tri Overlaps", "稳态就座精确穿模面", "zero_lock"),
    PolicyRuleSpec("zeroclip_v15", "max_cumulative_tris", "cumulative_tris", "<=", "int", "tris", "32-Frame Cumulative Tri Overlaps", "全程累计穿模面", "zero_lock"),
    PolicyRuleSpec("zeroclip_v15", "max_ccd_tunnels", "ccd_tunnels", "<=", "int", "tunnels", "4x Swept-Capsule CCD Tunnels", "4倍子步CCD隧穿数", "zero_lock"),
    PolicyRuleSpec("zeroclip_v15", "slope_pass_min", "slope_pass", ">=", "int", "props", "6-DoF Alpine Slope Settling PASS", "6-DoF坡面落位通过数", "exact_lock"),
    PolicyRuleSpec("zeroclip_v15", "slope_total", "slope_total", ">=", "int", "props", "6-DoF Alpine Slope Test Cases", "6-DoF坡面用例总数", "exact_lock"),
    # --- Asset PBR M100 ---
    PolicyRuleSpec("asset_pbr_m100", "wave5_min_total_tris", "wave5_total_tris", ">=", "int", "tris", "Wave 5A/5B Hero Total Tris", "Wave5核心建筑总面数", "tris"),
    PolicyRuleSpec("asset_pbr_m100", "wave5_max_ar7_drift_pct", "wave5_max_ar7_drift_pct", "<=", "float", "%", "Wave 5A/5B Max AR7 Drift", "Wave5最大AR7尺度偏差", "drift"),
    PolicyRuleSpec("asset_pbr_m100", "wave5_grounded_count", "wave5_grounded_count", ">=", "int", "GLBs", "Wave 5A/5B Grounded PASS GLBs", "Wave5贴地通过资产数", "exact_lock"),
    # --- Unified Progress Ledger ---
    PolicyRuleSpec("unified_progress_ledger", "honest_overall_bps_min", "honest_overall_bps", ">=", "int", "bps", "Honest Overall Completion", "缺口折算综合完成度", "bps"),
    PolicyRuleSpec("unified_progress_ledger", "worst3_depth_bps_min", "worst3_depth_bps", ">=", "int", "bps", "Worst-3 Pillar Tail Depth", "最弱三项尾险深度", "bps"),
    PolicyRuleSpec("unified_progress_ledger", "depth_mean_bps_min", "depth_mean_bps", ">=", "int", "bps", "Production Depth Mean", "深度实装均值", "bps"),
    PolicyRuleSpec("unified_progress_ledger", "max_critical_gaps", "critical_gaps", "<=", "int", "gaps", "Open Critical Gaps", "未闭环关键缺口数", "zero_lock"),
)


@dataclass
class CheckEvaluation:
    rule: PolicyRuleSpec
    measured: float | int
    threshold: float | int
    margin: float | int
    passed: bool


@dataclass
class RatchetGateResult:
    ok: bool
    evaluations: list[CheckEvaluation] = field(default_factory=list)
    parse_errors: list[str] = field(default_factory=list)
    metrics: dict[str, dict[str, Any]] = field(default_factory=dict)


# ---------------------------------------------------------------------------
# Report Parsers (strict — missing required metrics fail loudly!)
# ---------------------------------------------------------------------------

def parse_sota_visual_report(text: str) -> tuple[dict[str, Any], list[str]]:
    errors: list[str] = []
    out: dict[str, Any] = {}

    m_mean = re.search(r"Overall SOTA-Frontier Score\*\*:\s*\*\*`(\d+(?:\.\d+)?)\s*/\s*100`", text)
    if m_mean:
        out["sota_mean"] = float(m_mean.group(1))
    else:
        errors.append("M97_SOTA_VISUAL_CRITIC.md: missing `Overall SOTA-Frontier Score`.")

    m_tail = re.search(r"Report-70 Tail-Risk SOTA[^:]*:\s*\*\*`(\d+(?:\.\d+)?)\s*/\s*100`", text)
    if m_tail:
        out["tail_risk"] = float(m_tail.group(1))
    else:
        errors.append("M97_SOTA_VISUAL_CRITIC.md: missing `Report-70 Tail-Risk SOTA`.")

    m_min = re.search(r"`min=(\d+(?:\.\d+)?)`", text)
    header_min = float(m_min.group(1)) if m_min else None

    # Also cross-check EVERY row of Section 2 Per-Keyframe SOTA Critique Matrix so a single
    # frame dip or non-CLEAN issue row can NEVER hide behind a stale header summary!
    frame_scores: list[float] = []
    non_clean_rows = 0
    row_re = re.compile(
        r"^\|\s*`[^`]+`\s*\|\s*`[^`]+`\s*\|(?:\s*\d+(?:\.\d+)?\s*\|){7}\s*\*\*(\d+(?:\.\d+)?)\*\*\s*\|\s*\*\*([A-Z+]+)\*\*\s*\|\s*([^|]+)\|"
    )
    for line in text.splitlines():
        mr = row_re.match(line.strip())
        if mr:
            frame_scores.append(float(mr.group(1)))
            issue_cell = mr.group(3).strip().replace("*", "").upper()
            if issue_cell != "CLEAN":
                non_clean_rows += 1

    if header_min is None and not frame_scores:
        errors.append("M97_SOTA_VISUAL_CRITIC.md: missing worst-frame `min=...` and per-keyframe scores.")
    elif header_min is not None and frame_scores:
        out["worst_frame"] = min(header_min, min(frame_scores))
    elif header_min is not None:
        out["worst_frame"] = header_min
    else:
        out["worst_frame"] = min(frame_scores)

    m_issues = re.search(r"Flagged Issues:\s*`(\d+)`", text)
    if m_issues:
        out["sota_issues"] = max(int(m_issues.group(1)), non_clean_rows)
    else:
        errors.append("M97_SOTA_VISUAL_CRITIC.md: missing `Flagged Issues`.")

    return out, errors


def parse_dual_view_qa_report(text: str) -> tuple[dict[str, Any], list[str]]:
    errors: list[str] = []
    out: dict[str, Any] = {}

    m_photo = re.search(r"Composite Photorealism Score\*\*:\s*\*\*`(\d+(?:\.\d+)?)\s*/\s*100`", text)
    if m_photo:
        out["photorealism"] = float(m_photo.group(1))
    else:
        errors.append("M97_DUAL_VIEW_GAPS_QA.md: missing `Composite Photorealism Score`.")

    m_def = re.search(
        r"Visual \+ Track Defect Flags\*\*:\s*`(\d+)`\s*across\s*`\d+`\s*keyframes\s*\(`(\d+)`\s*/\s*`\d+`",
        text,
    )
    if m_def:
        kf_defects = int(m_def.group(1))
        track_anomalies = int(m_def.group(2))
        out["visual_defects"] = max(kf_defects, track_anomalies)
    else:
        errors.append("M97_DUAL_VIEW_GAPS_QA.md: missing `Visual + Track Defect Flags`.")

    m_dom = re.search(
        r"Domain Functional Expertise Reality Check\*\*:\s*\*\*`(\d+)/(\d+)\s+PASS`\s*\(`(\d+(?:\.\d+)?)%`\)\*\*",
        text,
    )
    if m_dom:
        passed_n = int(m_dom.group(1))
        total_n = int(m_dom.group(2))
        out["domain_pct"] = float(m_dom.group(3))
        if passed_n < total_n:
            errors.append(
                f"M97_DUAL_VIEW_GAPS_QA.md: domain expertise checks incomplete ({passed_n}/{total_n} PASS)."
            )
    else:
        errors.append("M97_DUAL_VIEW_GAPS_QA.md: missing `Domain Functional Expertise Reality Check`.")

    return out, errors


def parse_twelve_discipline_report(text: str) -> tuple[dict[str, Any], list[str]]:
    errors: list[str] = []
    out: dict[str, Any] = {}

    m_score = re.search(r"Composite Panel Score\*\*:\s*\*\*`(\d+(?:\.\d+)?)\s*/\s*100`", text)
    if m_score:
        out["twelve_discipline"] = float(m_score.group(1))
    else:
        errors.append("M97_TWELVE_DISCIPLINE_CRITIC.md: missing `Composite Panel Score`.")

    m_panel = re.search(r"Panel Verdict\*\*:\s*\*\*`([A-Z]+)`\*\*\s*\(`(\d+)\s*/\s*(\d+)`\s*disciplines PASS\)", text)
    if m_panel:
        verdict = m_panel.group(1)
        passed_n = int(m_panel.group(2))
        total_n = int(m_panel.group(3))
        if verdict != "PASS" or passed_n < total_n:
            errors.append(
                f"M97_TWELVE_DISCIPLINE_CRITIC.md: panel verdict={verdict} ({passed_n}/{total_n} PASS)."
            )
    else:
        errors.append("M97_TWELVE_DISCIPLINE_CRITIC.md: missing `Panel Verdict`.")

    return out, errors


def parse_zeroclip_report(text: str) -> tuple[dict[str, Any], list[str]]:
    errors: list[str] = []
    out: dict[str, Any] = {}

    # Section 2 table: column 2 is naive negative control, column 3 is Whole-Scene solved result.
    m_mid = re.search(
        r"^\|\s*Mid-Sit Frame `f19`[^|]*\|[^|]*\|\s*\*\*`(\d+)`\s*tris\*\*\s*\|",
        text,
        re.MULTILINE,
    )
    if m_mid:
        out["midsit_tris"] = int(m_mid.group(1))
    else:
        errors.append("M99_ZEROCLIP_SDF_AUDIT.md: missing solved Mid-Sit Frame `f19` tri overlap count.")

    m_seat = re.search(
        r"^\|\s*Seated Equilibrium `f31`[^|]*\|[^|]*\|\s*\*\*`(\d+)`\s*tris\*\*\s*\|",
        text,
        re.MULTILINE,
    )
    if m_seat:
        out["seated_tris"] = int(m_seat.group(1))
    else:
        errors.append("M99_ZEROCLIP_SDF_AUDIT.md: missing solved Seated Equilibrium `f31` tri overlap count.")

    m_cum = re.search(
        r"^\|\s*Full `32`-Frame Cumulative[^|]*\|[^|]*\|\s*\*\*`(\d+)`\s*/\s*`(\d+)`\s*tris\*\*\s*\|",
        text,
        re.MULTILINE,
    )
    if m_cum:
        out["cumulative_tris"] = max(int(m_cum.group(1)), int(m_cum.group(2)))
    else:
        errors.append("M99_ZEROCLIP_SDF_AUDIT.md: missing solved Full `32`-Frame cumulative/peak tri overlap count.")

    m_ccd = re.search(
        r"^\|\s*`4x` Sub-Frame Swept-Capsule CCD Tunnels[^|]*\|[^|]*\|\s*\*\*`(\d+)`\s*tunnels\*\*",
        text,
        re.MULTILINE,
    )
    if m_ccd:
        out["ccd_tunnels"] = int(m_ccd.group(1))
    else:
        errors.append("M99_ZEROCLIP_SDF_AUDIT.md: missing solved `4x` CCD tunnels count.")

    # Section 4 Offline 6-DoF Alpine Slope Settling table.
    slope_section_m = re.search(r"##\s*4\.\s*Offline 6-DoF.*?(?=\n---|\Z)", text, re.DOTALL)
    if slope_section_m:
        slope_block = slope_section_m.group(0)
        slope_row_re = re.compile(
            r"^\|\s*[^|]+\|\s*`\d+°`\s*\|[^|]+\|[^|]+\|[^|]+\|\s*`\d+/\d+`\s*\|\s*\*\*([A-Z]+)\*\*\s*\|",
            re.MULTILINE,
        )
        statuses = slope_row_re.findall(slope_block)
        if statuses:
            out["slope_total"] = len(statuses)
            out["slope_pass"] = sum(1 for st in statuses if st == "PASS")
        else:
            errors.append("M99_ZEROCLIP_SDF_AUDIT.md: no slope settling rows parsed in Section 4.")
    else:
        errors.append("M99_ZEROCLIP_SDF_AUDIT.md: missing Section 4 Offline 6-DoF Slope Settling table.")

    return out, errors


def parse_asset_pbr_report(text: str) -> tuple[dict[str, Any], list[str]]:
    errors: list[str] = []
    out: dict[str, Any] = {}

    m_header_tris = re.search(r"Total Triangles:\s*`[\d,]+`\s*[→\->]+\s*\*\*`([\d,]+)`\*\*", text)
    header_tris = int(m_header_tris.group(1).replace(",", "")) if m_header_tris else None

    # Parse Section 1 GLB table rows:
    # | `m94_...glb` | 1,496 | **13,700** | **9.16x** | ... | `0.21%` | `0.0000` | **PASS** |
    row_re = re.compile(
        r"^\|\s*`([^`]+\.glb)`\s*\|\s*([\d,]+)\s*\|\s*\*\*([\d,]+)\*\*\s*\|"
        r"[^|]*\|[^|]*\|[^|]*\|[^|]*\|\s*`(\d+(?:\.\d+)?)%`\s*\|\s*`(-?\d+(?:\.\d+)?)`\s*\|\s*\*\*([A-Z]+)\*\*\s*\|",
        re.MULTILINE,
    )
    rows = row_re.findall(text)
    if not rows:
        errors.append("M100_ASSET_PBR_AUDIT.md: missing Section 1 Wave 5A/5B GLB upgrade table rows.")
        return out, errors

    table_total_tris = 0
    max_drift = 0.0
    grounded_pass = 0
    for _glb, _before, after_s, drift_s, ymin_s, status in rows:
        tris = int(after_s.replace(",", ""))
        drift = float(drift_s)
        ymin = float(ymin_s)
        table_total_tris += tris
        if drift > max_drift:
            max_drift = drift
        if abs(ymin) <= 0.02 and status.upper() == "PASS":
            grounded_pass += 1

    # Take conservative minimum of header vs table sum so stale headers cannot mask mesh drop.
    out["wave5_total_tris"] = min(header_tris, table_total_tris) if header_tris is not None else table_total_tris
    out["wave5_max_ar7_drift_pct"] = round(max_drift, 4)
    out["wave5_grounded_count"] = grounded_pass
    return out, errors


def parse_progress_snapshot(raw: dict[str, Any]) -> tuple[dict[str, Any], list[str]]:
    errors: list[str] = []
    out: dict[str, Any] = {}

    rollup = raw.get("rollup")
    if not isinstance(rollup, dict):
        return out, ["UNIFIED_PROGRESS_SNAPSHOT.json: missing `rollup` object."]

    mapping = (
        ("honest_overall_bps", "honest_overall_bps"),
        ("worst3_depth_bps", "worst3_depth_bps"),
        ("depth_mean_bps", "depth_mean_bps"),
        ("critical_gap_count", "critical_gaps"),
    )
    for src_k, dst_k in mapping:
        val = rollup.get(src_k)
        if isinstance(val, int) and not isinstance(val, bool):
            out[dst_k] = val
        else:
            errors.append(f"UNIFIED_PROGRESS_SNAPSHOT.json: missing integer `rollup.{src_k}`.")

    return out, errors


def collect_live_metrics(reports_dir: Path) -> tuple[dict[str, dict[str, Any]], list[str]]:
    """Read and parse all 6 live reports under `reports_dir`."""
    errors: list[str] = []
    metrics: dict[str, dict[str, Any]] = {
        "visual_sota": {},
        "zeroclip_v15": {},
        "asset_pbr_m100": {},
        "unified_progress_ledger": {},
    }

    def read_text_required(key: str) -> str | None:
        p = reports_dir / REPORT_FILENAMES[key]
        if not p.is_file():
            errors.append(f"Missing required report file: {p}")
            return None
        return p.read_text(encoding="utf-8")

    sota_txt = read_text_required("sota_visual")
    if sota_txt is not None:
        d, e = parse_sota_visual_report(sota_txt)
        metrics["visual_sota"].update(d)
        errors.extend(e)

    qa_txt = read_text_required("dual_view_qa")
    if qa_txt is not None:
        d, e = parse_dual_view_qa_report(qa_txt)
        metrics["visual_sota"].update(d)
        errors.extend(e)

    twelve_txt = read_text_required("twelve_discipline")
    if twelve_txt is not None:
        d, e = parse_twelve_discipline_report(twelve_txt)
        metrics["visual_sota"].update(d)
        errors.extend(e)

    zc_txt = read_text_required("zeroclip")
    if zc_txt is not None:
        d, e = parse_zeroclip_report(zc_txt)
        metrics["zeroclip_v15"].update(d)
        errors.extend(e)

    pbr_txt = read_text_required("asset_pbr")
    if pbr_txt is not None:
        d, e = parse_asset_pbr_report(pbr_txt)
        metrics["asset_pbr_m100"].update(d)
        errors.extend(e)

    snap_path = reports_dir / REPORT_FILENAMES["progress_snapshot"]
    if not snap_path.is_file():
        errors.append(f"Missing required snapshot JSON: {snap_path}")
    else:
        try:
            snap_raw = json.loads(snap_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as exc:
            errors.append(f"Invalid JSON in {snap_path}: {exc}")
        else:
            d, e = parse_progress_snapshot(snap_raw)
            metrics["unified_progress_ledger"].update(d)
            errors.extend(e)

    return metrics, errors


# ---------------------------------------------------------------------------
# Policy Evaluation & Monotonic Ratchet Enforcement
# ---------------------------------------------------------------------------

def evaluate_policy(policy: dict[str, Any], metrics: dict[str, dict[str, Any]]) -> RatchetGateResult:
    """Strictly evaluate every rule in `POLICY_RULE_SPECS` against parsed metrics."""
    evaluations: list[CheckEvaluation] = []
    errors: list[str] = []

    for rule in POLICY_RULE_SPECS:
        sec_pol = policy.get(rule.section)
        if not isinstance(sec_pol, dict) or rule.policy_key not in sec_pol:
            errors.append(f"Policy missing required key `{rule.section}.{rule.policy_key}`.")
            continue
        threshold = sec_pol[rule.policy_key]
        if isinstance(threshold, bool) or not isinstance(threshold, (int, float)):
            errors.append(f"Policy `{rule.section}.{rule.policy_key}` must be numeric, got {threshold!r}.")
            continue

        sec_met = metrics.get(rule.section, {})
        if rule.metric_key not in sec_met:
            errors.append(f"Measured metric missing for `{rule.section}.{rule.metric_key}`.")
            continue
        measured = sec_met[rule.metric_key]

        if rule.comparator == ">=":
            margin = round(measured - threshold, 4) if rule.value_type == "float" else int(measured - threshold)
            passed = measured >= threshold
        else:
            margin = round(threshold - measured, 4) if rule.value_type == "float" else int(threshold - measured)
            passed = measured <= threshold

        evaluations.append(
            CheckEvaluation(
                rule=rule,
                measured=measured,
                threshold=threshold,
                margin=margin,
                passed=passed,
            )
        )

    ok = (len(errors) == 0) and all(ev.passed for ev in evaluations) and (len(evaluations) == len(POLICY_RULE_SPECS))
    return RatchetGateResult(ok=ok, evaluations=evaluations, parse_errors=errors, metrics=metrics)


def validate_monotonic_transition(old_policy: dict[str, Any], new_policy: dict[str, Any]) -> list[str]:
    """
    Report-70 Law 1 Anti-Downgrade Guard (`单调棘轮防降级守卫`).
    Returns a list of violations if `new_policy` relaxes ANY floor or raises ANY ceiling
    relative to `old_policy` (or removes any locked key).
    """
    violations: list[str] = []
    for rule in POLICY_RULE_SPECS:
        old_sec = old_policy.get(rule.section, {})
        new_sec = new_policy.get(rule.section, {})
        if rule.policy_key not in old_sec:
            continue
        if rule.policy_key not in new_sec:
            violations.append(
                f"[Policy Downgrade / 删减门禁项] Removed locked key `{rule.section}.{rule.policy_key}` "
                f"(was {old_sec[rule.policy_key]!r})."
            )
            continue
        old_v = old_sec[rule.policy_key]
        new_v = new_sec[rule.policy_key]
        if isinstance(new_v, bool) or not isinstance(new_v, (int, float)):
            violations.append(
                f"[Invalid Policy Type] `{rule.section}.{rule.policy_key}` must be numeric, got {new_v!r}."
            )
            continue

        if rule.comparator == ">=" and new_v < old_v:
            violations.append(
                f"[Floor Downgrade REJECTED / 禁止降低下限] `{rule.section}.{rule.policy_key}`: "
                f"{old_v} -> {new_v} (delta {new_v - old_v:+}; Report-70 monotonic ratchet forbids lowering floors!)."
            )
        elif rule.comparator == "<=" and new_v > old_v:
            violations.append(
                f"[Ceiling Relaxation REJECTED / 禁止放宽缺陷上限] `{rule.section}.{rule.policy_key}`: "
                f"{old_v} -> {new_v} (delta {new_v - old_v:+}; Report-70 monotonic ratchet forbids raising defect ceilings!)."
            )

    return violations


def apply_monotonic_policy_update(old_policy: dict[str, Any], candidate_policy: dict[str, Any]) -> dict[str, Any]:
    """
    Validate and return `candidate_policy` ONLY if it strictly obeys the monotonic ratchet law
    relative to `old_policy`. Raises `PolicyDowngradeError` on any attempted downgrade.
    """
    violations = validate_monotonic_transition(old_policy, candidate_policy)
    if violations:
        raise PolicyDowngradeError(" | ".join(violations))
    return copy.deepcopy(candidate_policy)


def propose_ratcheted_policy(
    policy: dict[str, Any],
    metrics: dict[str, dict[str, Any]],
    *,
    visual_margin: float | None = None,
    drift_margin_pct: float | None = None,
    tris_margin: int | None = None,
    bps_margin: int | None = None,
) -> tuple[dict[str, Any], list[dict[str, Any]]]:
    """
    Compute a strictly monotonic tightened policy proposal from live passing metrics.
    Guarantees every floor only moves UP (or holds) and every ceiling only moves DOWN (or holds).
    """
    defaults = policy.get("ratchet_defaults", {})
    v_margin = float(defaults.get("visual_score_margin", 1.5)) if visual_margin is None else float(visual_margin)
    d_margin = float(defaults.get("asset_drift_margin_pct", 0.5)) if drift_margin_pct is None else float(drift_margin_pct)
    t_margin = int(defaults.get("asset_tris_margin", 5000)) if tris_margin is None else int(tris_margin)
    b_margin = int(defaults.get("progress_bps_margin", 0)) if bps_margin is None else int(bps_margin)

    if v_margin < 0 or d_margin < 0 or t_margin < 0 or b_margin < 0:
        raise ValueError("Ratchet safety margins must be non-negative.")

    proposed = copy.deepcopy(policy)
    changes: list[dict[str, Any]] = []

    for rule in POLICY_RULE_SPECS:
        old_v = proposed[rule.section][rule.policy_key]
        measured = metrics[rule.section][rule.metric_key]

        if rule.margin_kind == "visual":
            cand = round(float(measured) - v_margin, 2)
            new_v: float | int = max(float(old_v), cand)
        elif rule.margin_kind == "drift":
            cand = round(max(0.0, float(measured) + d_margin), 2)
            new_v = min(float(old_v), cand)
        elif rule.margin_kind == "tris":
            cand_i = max(0, int(measured) - t_margin)
            new_v = max(int(old_v), cand_i)
        elif rule.margin_kind == "bps":
            cand_i = max(0, int(measured) - b_margin)
            new_v = max(int(old_v), cand_i)
        elif rule.margin_kind == "zero_lock":
            new_v = min(int(old_v), max(0, int(measured)))
        else:
            # exact_lock (e.g., slope_pass_min, slope_total, wave5_grounded_count)
            new_v = max(int(old_v), int(measured))

        if new_v != old_v:
            proposed[rule.section][rule.policy_key] = new_v
            changes.append(
                {
                    "section": rule.section,
                    "policy_key": rule.policy_key,
                    "old": old_v,
                    "new": new_v,
                    "measured": measured,
                    "comparator": rule.comparator,
                }
            )

    # Update verified_baselines snapshot to reflect newly observed live metrics.
    if isinstance(proposed.get("verified_baselines"), dict):
        for sec in ("visual_sota", "zeroclip_v15", "asset_pbr_m100", "unified_progress_ledger"):
            if sec in metrics:
                proposed["verified_baselines"][sec] = dict(metrics[sec])

    # Self-verify monotonic transition invariant before returning!
    proposed = apply_monotonic_policy_update(policy, proposed)
    return proposed, changes


def render_markdown_report(
    result: RatchetGateResult,
    policy: dict[str, Any],
    ratchet_changes: list[dict[str, Any]] | None = None,
) -> str:
    """Emit a unified EN-first / ZH-aux Markdown summary table of all critic ratchet axes."""
    verdict_en = "PASS" if result.ok else "FAIL (REGRESSION)"
    verdict_zh = "通过" if result.ok else "未通过（存在回退）"
    passed_cnt = sum(1 for ev in result.evaluations if ev.passed)
    total_cnt = len(POLICY_RULE_SPECS)

    lines: list[str] = [
        "# Xingzhe Jianghu — M101 Unified Critic Ratchet & Non-Regression Audit (`统一单调棘轮质检报告`)",
        "",
        f"- **Gate Verdict (综合结论)**: **`{verdict_en}`** (`{verdict_zh}`) | **Axes Passed**: `{passed_cnt} / {total_cnt}`",
        f"- **Policy ID (策略标识)**: `{policy.get('policy_id', 'unknown')}` (schema `v{policy.get('schema_version', '?')}`, anchor `{policy.get('milestone_anchor', '?')}`)",
        "- **Monotonic Ratchet Law (单调棘轮铁律)**: Floors (`>=`) may only increase; defect/drift ceilings (`<=`) may only decrease.",
        "",
        "## 1. Unified Multi-Axis Critic Scorecard (四维联合质检记分牌)",
        "",
        "| Domain (维度) | Metric (指标) | Measured (实测) | Policy Gate (门禁阈值) | Margin (余量) | Status |",
        "|---|---|---:|---:|---:|:---:|",
    ]

    for ev in result.evaluations:
        r = ev.rule
        unit_s = f" {r.unit}" if r.unit and not r.unit.startswith(("/", "%")) else r.unit
        meas_s = f"`{ev.measured}{unit_s}`"
        gate_s = f"`{r.comparator} {ev.threshold}{unit_s}`"
        sign = "+" if ev.margin >= 0 else ""
        marg_s = f"`{sign}{ev.margin}`"
        st_s = "**PASS**" if ev.passed else "**FAIL**"
        lines.append(
            f"| `{r.section}` | {r.label_en} ({r.label_zh}) | {meas_s} | {gate_s} | {marg_s} | {st_s} |"
        )

    if result.parse_errors:
        lines.extend(["", "## 2. Parse / Missing Input Errors (解析或缺失项错误)", ""])
        for err in result.parse_errors:
            lines.append(f"- {err}")

    if ratchet_changes is not None:
        lines.extend(["", "## 3. Monotonic Ratchet Proposals (单调棘轮收紧提案)", ""])
        if not ratchet_changes:
            lines.append("- No threshold changes proposed under current safety margins (all floors already optimal / locked).")
        else:
            lines.extend(
                [
                    "| Section | Policy Key | Old Gate | Proposed Tightened Gate | Live Measured |",
                    "|---|---|---:|---:|---:|",
                ]
            )
            for ch in ratchet_changes:
                lines.append(
                    f"| `{ch['section']}` | `{ch['policy_key']}` | `{ch['comparator']} {ch['old']}` | "
                    f"**`{ch['comparator']} {ch['new']}`** | `{ch['measured']}` |"
                )

    lines.append("")
    return "\n".join(lines)


def run_critic_ratchet_check(
    policy_path: Path = DEFAULT_POLICY_PATH,
    reports_dir: Path = DEFAULT_REPORTS_DIR,
    baseline_policy_path: Path | None = None,
) -> tuple[RatchetGateResult, dict[str, Any], list[str]]:
    """Load policy, optionally check monotonic non-downgrade vs baseline, and audit live reports."""
    if not policy_path.is_file():
        empty_res = RatchetGateResult(ok=False, parse_errors=[f"Missing policy file: {policy_path}"])
        return empty_res, {}, []

    try:
        policy = json.loads(policy_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        empty_res = RatchetGateResult(ok=False, parse_errors=[f"Invalid JSON in {policy_path}: {exc}"])
        return empty_res, {}, []

    downgrade_errors: list[str] = []
    if baseline_policy_path is not None:
        if not baseline_policy_path.is_file():
            downgrade_errors.append(f"Missing baseline policy file: {baseline_policy_path}")
        else:
            old_policy = json.loads(baseline_policy_path.read_text(encoding="utf-8"))
            downgrade_errors.extend(validate_monotonic_transition(old_policy, policy))

    metrics, parse_errors = collect_live_metrics(reports_dir)
    result = evaluate_policy(policy, metrics)
    if parse_errors:
        # Prepend report parse errors ahead of derived missing-metric messages.
        result.parse_errors = parse_errors + [e for e in result.parse_errors if e not in parse_errors]
        result.ok = False
    if downgrade_errors:
        result.ok = False

    return result, policy, downgrade_errors


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=(
            "M101-Unify Auto-Ratcheting Critic Policy Gate (单调棘轮质检门禁): "
            "enforces non-regression floors across Visual SOTA, ZeroClip v15, Asset PBR M100, "
            "and Unified Progress Ledger."
        )
    )
    parser.add_argument("--policy", type=Path, default=DEFAULT_POLICY_PATH, help="Path to critic_policy.json")
    parser.add_argument(
        "--reports-dir",
        type=Path,
        default=DEFAULT_REPORTS_DIR,
        help="Directory containing live M97/M99/M100 reports and UNIFIED_PROGRESS_SNAPSHOT.json",
    )
    parser.add_argument(
        "--baseline-policy",
        type=Path,
        default=None,
        help="Optional prior critic_policy.json to enforce zero floor downgrades / ceiling relaxations",
    )
    parser.add_argument(
        "--ratchet",
        action="store_true",
        help="Compute strictly monotonic upward floor / downward ceiling ratchet proposals",
    )
    parser.add_argument(
        "--write",
        action="store_true",
        help="With --ratchet, persist tightened policy back to --policy (never weakens any axis)",
    )
    parser.add_argument(
        "--out",
        type=Path,
        default=None,
        help="With --ratchet, write tightened policy JSON to this path instead of modifying --policy",
    )
    parser.add_argument("--visual-margin", type=float, default=None, help="Override visual score safety margin")
    parser.add_argument("--drift-margin", type=float, default=None, help="Override AR7 drift % safety margin")
    parser.add_argument("--tris-margin", type=int, default=None, help="Override Wave 5 total tris safety margin")
    parser.add_argument("--bps-margin", type=int, default=None, help="Override progress ledger bps safety margin")
    parser.add_argument(
        "--report",
        type=Path,
        default=None,
        help="Emit a unified EN-first / ZH-aux Markdown summary report to this path",
    )
    args = parser.parse_args(argv)

    result, policy, downgrade_errors = run_critic_ratchet_check(
        policy_path=args.policy,
        reports_dir=args.reports_dir,
        baseline_policy_path=args.baseline_policy,
    )

    print("=== M101-Unify Monotonic Critic Ratchet Gate (单调棘轮质检门禁) ===")
    for err in downgrade_errors:
        print(f"  [REJECT] {err}")
    for err in result.parse_errors:
        print(f"  [ERROR]  {err}")

    for ev in result.evaluations:
        r = ev.rule
        tag = "PASS" if ev.passed else "FAIL"
        sign = "+" if ev.margin >= 0 else ""
        print(
            f"  [{tag}] {r.section}.{r.policy_key:<24} | measured={ev.measured} "
            f"| gate {r.comparator} {ev.threshold} | margin={sign}{ev.margin} ({r.label_en} / {r.label_zh})"
        )

    ratchet_changes: list[dict[str, Any]] | None = None
    if args.ratchet:
        if not result.ok:
            print("  [RATCHET BLOCKED / 棘轮中止] Cannot ratchet thresholds while live gate is FAILING.")
        else:
            try:
                proposed, ratchet_changes = propose_ratcheted_policy(
                    policy,
                    result.metrics,
                    visual_margin=args.visual_margin,
                    drift_margin_pct=args.drift_margin,
                    tris_margin=args.tris_margin,
                    bps_margin=args.bps_margin,
                )
            except (PolicyDowngradeError, ValueError) as exc:
                print(f"  [RATCHET REJECTED] {exc}")
                return 1

            print(f"--- Monotonic Ratchet Proposal (单调棘轮提案): {len(ratchet_changes)} axis update(s) ---")
            for ch in ratchet_changes:
                print(
                    f"  [TIGHTEN] {ch['section']}.{ch['policy_key']}: "
                    f"{ch['comparator']} {ch['old']} -> {ch['comparator']} {ch['new']} (live={ch['measured']})"
                )
            if args.out is not None:
                args.out.parent.mkdir(parents=True, exist_ok=True)
                args.out.write_text(json.dumps(proposed, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
                print(f"  [WRITTEN] Ratcheted policy saved to {args.out}")
            elif args.write:
                args.policy.write_text(json.dumps(proposed, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
                print(f"  [WRITTEN] Ratcheted policy updated in-place at {args.policy}")

    if args.report is not None:
        args.report.parent.mkdir(parents=True, exist_ok=True)
        args.report.write_text(render_markdown_report(result, policy, ratchet_changes), encoding="utf-8")
        print(f"  [REPORT] Unified summary written to {args.report}")

    passed_cnt = sum(1 for ev in result.evaluations if ev.passed)
    if result.ok and not downgrade_errors:
        print(
            f"VERDICT: PASS (通过) | {passed_cnt}/{len(POLICY_RULE_SPECS)} locked critic axes passed "
            f"with zero regressions."
        )
        return 0

    fail_cnt = sum(1 for ev in result.evaluations if not ev.passed)
    print(
        f"VERDICT: FAIL (未通过) | {fail_cnt} regression(s), {len(result.parse_errors)} parse error(s), "
        f"{len(downgrade_errors)} downgrade rejection(s)."
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
