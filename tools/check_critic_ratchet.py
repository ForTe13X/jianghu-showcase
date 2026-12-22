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
    source_mode: str = "REPORT_SNAPSHOTS"
    live_v2_evaluations: list[CheckEvaluation] = field(default_factory=list)
    adv_v3_evaluations: list[CheckEvaluation] = field(default_factory=list)


CRITIC_ADVANCED_V3_RULES: tuple[PolicyRuleSpec, ...] = (
    # ADV-01 Figure-Ground & Value Hierarchy ("Squint Test")
    PolicyRuleSpec("critic_advanced_v3_gates", "min_hero_delta_l", "hero_pop_effective_l", ">=", "float", "L*", "ADV-01 Hero Figure-Ground Pop (|dL*| or dE76)", "主角图底明度/色差分离", "visual"),
    PolicyRuleSpec("critic_advanced_v3_gates", "min_hero_delta_e", "hero_pop_effective_e", ">=", "float", "dE", "ADV-01 Hero Figure-Ground DeltaE76", "主角图底色差分离", "visual"),
    PolicyRuleSpec("critic_advanced_v3_gates", "max_busy_grad24_pct", "max_busy_grad24_pct", "<=", "float", "%", "ADV-01 High-Freq Visual Clutter (>24)", "高频视觉杂乱占比", "drift"),
    PolicyRuleSpec("critic_advanced_v3_gates", "min_rest_area_tiles_pct", "min_rest_area_tiles_pct", ">=", "float", "%", "ADV-01 Calm Rest-Area Tiles (<10 grad)", "留白视觉舒缓区占比", "visual"),
    PolicyRuleSpec("critic_advanced_v3_gates", "max_modal_scrim_ratio", "max_modal_scrim_ratio", "<=", "float", "x", "ADV-01 Modal Backdrop Scrim Ratio", "剧情弹窗背景压暗比", "drift"),
    # ADV-02 CIE Lab Color-Cast & White Balance
    PolicyRuleSpec("critic_advanced_v3_gates", "photoreal_max_abs_lab_a", "photoreal_max_abs_lab_a", "<=", "float", "a*", "ADV-02 Photoreal |a*| White-Balance Corridor", "写实画风a*色偏上限", "drift"),
    PolicyRuleSpec("critic_advanced_v3_gates", "photoreal_max_abs_lab_b", "photoreal_max_abs_lab_b", "<=", "float", "b*", "ADV-02 Photoreal |b*| Yellow-Blue Cast", "写实画风b*黄蓝偏上限", "drift"),
    PolicyRuleSpec("critic_advanced_v3_gates", "photoreal_max_p90_lab_b", "photoreal_max_p90_lab_b", "<=", "float", "b*", "ADV-02 Photoreal P90 b* Warm Wash", "写实画风P90黄偏上限", "drift"),
    PolicyRuleSpec("critic_advanced_v3_gates", "guoman_max_abs_lab_a", "guoman_max_abs_lab_a", "<=", "float", "a*", "ADV-02 Guoman |a*| White-Balance Corridor", "国漫画风a*色偏上限", "drift"),
    PolicyRuleSpec("critic_advanced_v3_gates", "guoman_max_abs_lab_b", "guoman_max_abs_lab_b", "<=", "float", "b*", "ADV-02 Guoman |b*| Yellow-Blue Cast", "国漫画风b*黄蓝偏上限", "drift"),
    PolicyRuleSpec("critic_advanced_v3_gates", "guoman_max_p90_lab_b", "guoman_max_p90_lab_b", "<=", "float", "b*", "ADV-02 Guoman P90 b* Warm Wash", "国漫画风P90黄偏上限", "drift"),
    PolicyRuleSpec("critic_advanced_v3_gates", "max_color_cast_drift_lab", "max_color_cast_drift_lab", "<=", "float", "dE", "ADV-02 Cross-Biome Color-Cast Drift", "跨生态色偏漂移上限", "drift"),
    # ADV-03 Frame-Budget Tail Latency
    PolicyRuleSpec("critic_advanced_v3_gates", "max_frame_time_p95_us_60hz", "frame_time_p95_us", "<=", "int", "us", "ADV-03 Frame-Budget P95 Latency", "帧预算P95尾延迟", "zero_lock"),
    PolicyRuleSpec("critic_advanced_v3_gates", "max_frame_time_p99_us_60hz", "frame_time_p99_us", "<=", "int", "us", "ADV-03 Frame-Budget P99 Latency", "帧预算P99尾延迟", "zero_lock"),
    PolicyRuleSpec("critic_advanced_v3_gates", "max_hitch_gt_33ms_pct", "hitch_gt_33ms_pct", "<=", "float", "%", "ADV-03 >33ms Frame Hitch Rate", "33ms卡顿帧占比", "drift"),
    # ADV-04 Controls, Kinesthetics & Camera Physics
    PolicyRuleSpec("critic_advanced_v3_gates", "min_input_buffer_ticks", "input_buffer_ticks", ">=", "int", "ticks", "ADV-04 Input Buffer Window", "输入缓冲窗口", "exact_lock"),
    PolicyRuleSpec("critic_advanced_v3_gates", "min_coyote_ticks", "coyote_ticks", ">=", "int", "ticks", "ADV-04 Ledge Coyote-Time Window", "离崖土狼时间窗口", "exact_lock"),
    PolicyRuleSpec("critic_advanced_v3_gates", "max_camera_dt_invariance_err_m", "camera_dt_invariance_err_m", "<=", "float", "m", "ADV-04 Camera Exponential dt Invariance", "相机帧率无关阻尼误差", "drift"),
    PolicyRuleSpec("critic_advanced_v3_gates", "max_trauma_sq_ratio", "trauma_sq_ratio", "<=", "float", "x", "ADV-04 Quadratic Trauma^2 Shake Ratio", "二次创伤震屏比例", "drift"),
    # ADV-05 Streaming & LOD Hysteresis
    PolicyRuleSpec("critic_advanced_v3_gates", "max_wasted_chunk_reloads", "wasted_chunk_reloads", "<=", "int", "reloads", "ADV-05 Border-Pacing Chunk Reloads", "区块边界抖动重载数", "zero_lock"),
    PolicyRuleSpec("critic_advanced_v3_gates", "max_lod_flicker_switches", "lod_flicker_switches", "<=", "int", "switches", "ADV-05 LOD Threshold Flicker Switches", "LOD阈值抖动切换数", "zero_lock"),
    PolicyRuleSpec("critic_advanced_v3_gates", "min_lod_hysteresis_pct", "lod_hysteresis_pct", ">=", "float", "%", "ADV-05 LOD Hysteresis Overlap Band", "LOD迟滞重叠带宽", "visual"),
    # ADV-06 Rendering Pitfalls & Temporal Flicker
    PolicyRuleSpec("critic_advanced_v3_gates", "max_temporal_zfight_flicker_pct", "temporal_zfight_flicker_pct", "<=", "float", "%", "ADV-06 3-Frame Z-Fight Flicker Blocks", "三帧深度闪烁块占比", "drift"),
    PolicyRuleSpec("critic_advanced_v3_gates", "max_perspective_far_near_ratio", "perspective_far_near_ratio", "<=", "float", "x", "ADV-06 Perspective Far/Near Depth Ratio", "透视远近裁剪比", "drift"),
    # ADV-07 WCAG Accessibility & Live Acoustic Mix
    PolicyRuleSpec("critic_advanced_v3_gates", "min_wcag_normal_contrast_ratio", "wcag_min_contrast_ratio", ">=", "float", ":1", "ADV-07 WCAG 2.2 Minimum UI Contrast", "WCAG界面最低对比度", "visual"),
    PolicyRuleSpec("critic_advanced_v3_gates", "min_colorblind_delta_e", "colorblind_min_delta_e", ">=", "float", "dE", "ADV-07 Colorblind Status Separability", "色盲状态色差区分度", "visual"),
    PolicyRuleSpec("critic_advanced_v3_gates", "min_sfx_pitch_std", "sfx_pitch_std", ">=", "float", "std", "ADV-07 Anti-Machine-Gun SFX Pitch Spread", "音效防机关枪音高抖动", "visual"),
    PolicyRuleSpec("critic_advanced_v3_gates", "min_bgm_duck_db", "bgm_duck_db", ">=", "float", "dB", "ADV-07 Dialogue/Combat BGM Ducking", "对话战斗背景音闪避", "visual"),
)


DUAL_TRUTH_V2_LIVE_RULES: tuple[PolicyRuleSpec, ...] = (
    PolicyRuleSpec(
        "dual_truth_v2_live_gates",
        "max_blown_rgb245_pct",
        "max_blown_rgb245_pct",
        "<=",
        "float",
        "%",
        "Live Max Blown Highlight (RGB>245)",
        "实拍高光溢出面积占比",
        "drift",
    ),
    PolicyRuleSpec(
        "dual_truth_v2_live_gates",
        "max_blown_cluster_pct",
        "max_blown_cluster_pct",
        "<=",
        "float",
        "%",
        "Live Max Blown Cluster (RGB>245)",
        "实拍高光连片白块占比",
        "drift",
    ),
    PolicyRuleSpec(
        "dual_truth_v2_live_gates",
        "max_flat_occlusion_pct",
        "max_flat_occlusion_pct",
        "<=",
        "float",
        "%",
        "Live Max Contiguous Flat Occlusion",
        "实拍近景平面遮挡占比",
        "drift",
    ),
    PolicyRuleSpec(
        "dual_truth_v2_live_gates",
        "max_center_flat_occlusion_pct",
        "max_center_flat_occlusion_pct",
        "<=",
        "float",
        "%",
        "Live Center ROI Flat Occlusion",
        "实拍画面中心平面遮挡",
        "drift",
    ),
    PolicyRuleSpec(
        "dual_truth_v2_live_gates",
        "max_ui_aabb_overlaps",
        "total_ui_overlaps",
        "<=",
        "int",
        "pairs",
        "Live UI AABB Overlap Pairs",
        "实拍UI组件重叠对数",
        "zero_lock",
    ),
    PolicyRuleSpec(
        "dual_truth_v2_live_gates",
        "max_zh_locale_dev_tag_leaks",
        "total_zh_dev_tag_leaks",
        "<=",
        "int",
        "leaks",
        "Live UiLocale::Zh Dev-Tag Leaks",
        "中文界面工程词条泄漏数",
        "zero_lock",
    ),
)

LIVE_VISUAL_ONLY_KEYS = frozenset({
    "sota_mean_min",
    "tail_risk_min",
    "worst_frame_min",
    "photorealism_min",
    "max_visual_defects",
    "max_sota_issues",
})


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
    for rule in POLICY_RULE_SPECS + DUAL_TRUTH_V2_LIVE_RULES + CRITIC_ADVANCED_V3_RULES:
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


def collect_live_frame_metrics(
    frames_dir: Path,
    *,
    pattern: str = "*.png",
    art_style: str = "song_photoreal",
    track_log: Path | None = None,
    ui_layout: Path | None = None,
    locale: str = "zh",
    perf_telemetry: Path | None = None,
    render_config: Path | None = None,
    strict_perf: bool = False,
    strict_advanced: bool = False,
) -> tuple[dict[str, Any], dict[str, Any], dict[str, Any], list[str]]:
    """
    Evaluate a LIVE captured PNG frame directory directly via `sota_visual_critic` +
    `frame_review_qa` (Dual-Truth V2 + Critic Advanced V3).
    Returns `(visual_sota_metrics, dual_truth_v2_metrics, critic_advanced_v3_raw, errors)`.
    """
    errors: list[str] = []
    if not frames_dir.is_dir():
        return {}, {}, {}, [f"Missing live frames directory: {frames_dir}"]
    pngs = sorted(frames_dir.glob(pattern))
    if not pngs:
        return {}, {}, {}, [f"No live PNG frames matched `{frames_dir / pattern}`."]

    tools_dir = Path(__file__).resolve().parent
    if str(tools_dir) not in sys.path:
        sys.path.insert(0, str(tools_dir))
    import frame_review_qa as _qa  # noqa: E402
    import sota_visual_critic as _sota  # noqa: E402

    eff_track = track_log if track_log is not None else (frames_dir / "track_log.jsonl")
    if not eff_track.is_file():
        eff_track = None

    suite = _sota.evaluate_sota_suite(
        paths=pngs,
        track_log=eff_track,
        art_style=art_style,
        ui_layout=ui_layout,
        locale=locale,
        perf_telemetry=perf_telemetry,
        render_config=render_config,
        strict_perf=strict_perf,
        strict_advanced=strict_advanced,
    )
    ui_meta = json.loads(ui_layout.read_text(encoding="utf-8")) if (ui_layout and ui_layout.is_file()) else {}
    per_frame_meta = ui_meta.get("frames", {}) if isinstance(ui_meta.get("frames"), dict) else {}
    global_boxes = ui_meta.get("ui_boxes") if isinstance(ui_meta.get("ui_boxes"), list) else None
    global_texts = ui_meta.get("ui_texts") if isinstance(ui_meta.get("ui_texts"), list) else None
    global_pairs = ui_meta.get("status_pairs") if isinstance(ui_meta.get("status_pairs"), list) else None
    global_hero = ui_meta.get("hero_box")
    global_target_lab = ui_meta.get("target_lab")
    global_world_l = ui_meta.get("world_median_l")
    global_locale = str(ui_meta.get("locale", locale))
    _, track_by_kf = _qa.load_track_log(eff_track)

    qa_scores = []
    for p in pngs:
        tr = track_by_kf.get(p.stem) or track_by_kf.get(p.name)
        fm = per_frame_meta.get(p.stem, {}) if isinstance(per_frame_meta, dict) else {}
        boxes = fm.get("ui_boxes") or (tr.get("ui_boxes") if tr else None) or global_boxes
        texts = fm.get("ui_texts") or (tr.get("ui_texts") if tr else None) or global_texts
        pairs = fm.get("status_pairs") or (tr.get("status_pairs") if tr else None) or global_pairs
        h_box = fm.get("hero_box") or (tr.get("hero_box") if tr else None) or global_hero
        t_lab = fm.get("target_lab") or (tr.get("target_lab") if tr else None) or global_target_lab
        is_story = bool(fm.get("is_story_modal") or (tr.get("is_story_modal") if tr else False) or ui_meta.get("is_story_modal", False))
        m_bg_box = fm.get("modal_bg_box") or (tr.get("modal_bg_box") if tr else None) or ui_meta.get("modal_bg_box")
        w_ref_l = fm.get("world_median_l", (tr.get("world_median_l") if tr else None) if tr else global_world_l)
        loc = str(fm.get("locale") or (tr.get("locale") if tr else None) or global_locale)
        qa_scores.append(
            _qa.analyze_frame_image(
                p,
                art_style=art_style,
                ui_boxes=boxes,
                ui_texts=texts,
                locale=loc,
                hero_box=h_box,
                is_story_modal=is_story,
                world_median_l=float(w_ref_l) if w_ref_l is not None else None,
                modal_bg_box=m_bg_box,
                target_lab=t_lab,
                status_pairs=pairs,
                strict_advanced=strict_advanced,
            )
        )

    avg_photo = round(sum(s.photorealism_score for s in qa_scores) / len(qa_scores), 2)
    total_visual_defects = sum(len(s.defects) for s in qa_scores)

    visual_metrics = {
        "sota_mean": round(float(suite["overall_sota"]), 2),
        "tail_risk": round(float(suite["tail_risk_sota"]), 2),
        "worst_frame": round(float(suite["min_frame_score"]), 2),
        "photorealism": avg_photo,
        "visual_defects": int(total_visual_defects),
        "sota_issues": int(suite["total_issues"]),
    }
    v2_metrics = dict(suite["dual_truth_v2"])
    adv_v3_raw = dict(suite["critic_advanced_v3"])
    return visual_metrics, v2_metrics, adv_v3_raw, errors


def build_advanced_v3_flat_metrics(
    *,
    policy: dict[str, Any],
    adv_visual: dict[str, Any] | None = None,
    perf_telemetry: dict[str, Any] | None = None,
    kinesthetics: dict[str, Any] | None = None,
    hysteresis: dict[str, Any] | None = None,
    audio_mix: dict[str, Any] | None = None,
    render_config: dict[str, Any] | None = None,
    strict_perf: bool = False,
) -> tuple[dict[str, Any], list[str]]:
    """Flatten structured ADV-01..ADV-07 payloads into rule-keyed metrics + hard errors."""
    tools_dir = Path(__file__).resolve().parent
    if str(tools_dir) not in sys.path:
        sys.path.insert(0, str(tools_dir))
    import m80_twelve_discipline_critic as _m80  # noqa: E402
    import sota_visual_critic as _sota  # noqa: E402

    sec_pol = policy.get("critic_advanced_v3_gates", {}) if isinstance(policy.get("critic_advanced_v3_gates"), dict) else {}
    flat: dict[str, Any] = {}
    errors: list[str] = []

    if adv_visual:
        art_style = str(adv_visual.get("art_style", "song_photoreal")).strip().lower()
        fg = adv_visual.get("adv01_figure_ground") or {}
        min_dl = fg.get("min_hero_delta_l")
        min_de = fg.get("min_hero_delta_e")
        if min_dl is not None and min_de is not None:
            dl_thr = float(sec_pol.get("min_hero_delta_l", 8.0))
            de_thr = float(sec_pol.get("min_hero_delta_e", 12.0))
            # ADV-01 OR-semantics: passes if |dL*| >= min_hero_delta_l OR dE76 >= min_hero_delta_e
            if float(min_dl) >= dl_thr or float(min_de) >= de_thr:
                flat["hero_pop_effective_l"] = max(float(min_dl), dl_thr)
                flat["hero_pop_effective_e"] = max(float(min_de), de_thr)
            else:
                flat["hero_pop_effective_l"] = float(min_dl)
                flat["hero_pop_effective_e"] = float(min_de)
        if "max_busy_grad24_pct" in fg:
            flat["max_busy_grad24_pct"] = float(fg["max_busy_grad24_pct"])
        if "min_rest_area_tiles_pct" in fg:
            flat["min_rest_area_tiles_pct"] = float(fg["min_rest_area_tiles_pct"])
        if fg.get("max_modal_scrim_ratio") is not None:
            flat["max_modal_scrim_ratio"] = float(fg["max_modal_scrim_ratio"])

        cc = adv_visual.get("adv02_color_cast") or {}
        if art_style == "guoman_huijuan":
            if "max_abs_lab_a" in cc:
                flat["guoman_max_abs_lab_a"] = float(cc["max_abs_lab_a"])
            if "max_abs_lab_b" in cc:
                flat["guoman_max_abs_lab_b"] = float(cc["max_abs_lab_b"])
            if "max_p90_lab_b" in cc:
                flat["guoman_max_p90_lab_b"] = float(cc["max_p90_lab_b"])
        else:
            if "max_abs_lab_a" in cc:
                flat["photoreal_max_abs_lab_a"] = float(cc["max_abs_lab_a"])
            if "max_abs_lab_b" in cc:
                flat["photoreal_max_abs_lab_b"] = float(cc["max_abs_lab_b"])
            if "max_p90_lab_b" in cc:
                flat["photoreal_max_p90_lab_b"] = float(cc["max_p90_lab_b"])
        if "max_color_cast_drift_lab" in cc:
            flat["max_color_cast_drift_lab"] = float(cc["max_color_cast_drift_lab"])

        fb = adv_visual.get("adv03_frame_budget") or {}
        if fb.get("measured"):
            flat["frame_time_p95_us"] = int(fb["frame_time_p95_us"])
            flat["frame_time_p99_us"] = int(fb["frame_time_p99_us"])
            flat["hitch_gt_33ms_pct"] = float(fb["hitch_gt_33ms_pct"])
        elif strict_perf:
            errors.append("ADV-03: Frame-budget telemetry UNMEASURED under --strict-perf.")

        pit = adv_visual.get("adv06_render_pitfalls") or {}
        flk = pit.get("temporal_zfight_flicker") or {}
        if flk.get("evaluated"):
            flat["temporal_zfight_flicker_pct"] = float(flk["flicker_block_pct"])
        rc = pit.get("render_config") or {}
        if rc.get("evaluated"):
            flat["perspective_far_near_ratio"] = float(rc["ratio"])
            if int(rc.get("alpha_blend_foliage_count", 0)) > 0:
                errors.append(f"ADV-06: alpha_blend_foliage_count={rc['alpha_blend_foliage_count']} (> 0).")

        a11y = adv_visual.get("adv07_accessibility") or {}
        if a11y.get("min_wcag_contrast_ratio") is not None:
            flat["wcag_min_contrast_ratio"] = float(a11y["min_wcag_contrast_ratio"])
        if int(a11y.get("total_wcag_failures", 0)) > 0:
            errors.append(f"ADV-07: {a11y['total_wcag_failures']} WCAG 2.2 contrast failure(s).")
        if a11y.get("min_colorblind_delta_e") is not None:
            flat["colorblind_min_delta_e"] = float(a11y["min_colorblind_delta_e"])
        if int(a11y.get("total_colorblind_failures", 0)) > 0:
            errors.append(f"ADV-07: {a11y['total_colorblind_failures']} colorblind separability failure(s).")

    if perf_telemetry is not None and "frame_time_p95_us" not in flat:
        fb = _sota.analyze_frame_budget_telemetry(perf_telemetry=perf_telemetry, strict_perf=strict_perf)
        if fb["measured"]:
            flat["frame_time_p95_us"] = int(fb["frame_time_p95_us"])
            flat["frame_time_p99_us"] = int(fb["frame_time_p99_us"])
            flat["hitch_gt_33ms_pct"] = float(fb["hitch_gt_33ms_pct"])
        elif strict_perf:
            errors.append("ADV-03: Perf telemetry JSON missing frame-time samples under --strict-perf.")

    if render_config is not None and "perspective_far_near_ratio" not in flat:
        rc = _sota.audit_render_pitfall_config(render_config)
        if rc["evaluated"]:
            flat["perspective_far_near_ratio"] = float(rc["ratio"])
            if int(rc.get("alpha_blend_foliage_count", 0)) > 0:
                errors.append(f"ADV-06: alpha_blend_foliage_count={rc['alpha_blend_foliage_count']} (> 0).")

    if kinesthetics is not None:
        ke = _m80.evaluate_kinesthetics_telemetry(kinesthetics)
        flat["input_buffer_ticks"] = int(ke["input_buffer_ticks"])
        flat["coyote_ticks"] = int(ke["coyote_ticks"])
        flat["camera_dt_invariance_err_m"] = float(ke["camera_dt_invariance_err_m"])
        flat["trauma_sq_ratio"] = float(ke["trauma_sq_ratio"])
        for v in ke["violations"]:
            if v.startswith(("INPUT_BUFFER_DOUBLE_FIRE", "COYOTE_ALLOWED_AFTER_JUMP", "CAMERA_DEAD_ZONE", "GLOBAL_WORLD_HITSTOP", "REDUCE_MOTION")):
                errors.append(f"ADV-04: {v}")

    if hysteresis is not None:
        he = _m80.evaluate_hysteresis_telemetry(hysteresis)
        flat["wasted_chunk_reloads"] = int(he["wasted_chunk_reloads"])
        flat["lod_flicker_switches"] = int(he["lod_flicker_switches"])
        flat["lod_hysteresis_pct"] = float(he["lod_hysteresis_pct"])
        for v in he["violations"]:
            if v.startswith("CHUNK_UNLOAD_MARGIN"):
                errors.append(f"ADV-05: {v}")

    if audio_mix is not None:
        am = _m80.evaluate_acoustic_mix_craft(audio_mix)
        if am["sfx_pitch_std"] is not None:
            flat["sfx_pitch_std"] = float(am["sfx_pitch_std"])
        if am["bgm_duck_db"] is not None:
            flat["bgm_duck_db"] = float(am["bgm_duck_db"])

    return flat, errors


def evaluate_advanced_v3_policy(
    policy: dict[str, Any],
    adv_flat: dict[str, Any],
) -> tuple[list[CheckEvaluation], list[str]]:
    """Evaluate Critic Advanced V3 (`ADV-01..ADV-07`) gates present in `adv_flat`."""
    evaluations: list[CheckEvaluation] = []
    errors: list[str] = []
    sec_pol = policy.get("critic_advanced_v3_gates")
    if not isinstance(sec_pol, dict):
        return [], ["Policy missing `critic_advanced_v3_gates` section."]

    for rule in CRITIC_ADVANCED_V3_RULES:
        if rule.metric_key not in adv_flat:
            continue
        if rule.policy_key not in sec_pol:
            errors.append(f"Policy missing required key `{rule.section}.{rule.policy_key}`.")
            continue
        threshold = sec_pol[rule.policy_key]
        if isinstance(threshold, bool) or not isinstance(threshold, (int, float)):
            errors.append(f"Policy `{rule.section}.{rule.policy_key}` must be numeric, got {threshold!r}.")
            continue
        measured = adv_flat[rule.metric_key]
        if rule.comparator == ">=":
            margin = round(measured - threshold, 5) if rule.value_type == "float" else int(measured - threshold)
            passed = measured >= threshold
        else:
            margin = round(threshold - measured, 5) if rule.value_type == "float" else int(threshold - measured)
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
    return evaluations, errors


def evaluate_live_v2_policy(
    policy: dict[str, Any],
    v2_metrics: dict[str, Any],
) -> tuple[list[CheckEvaluation], list[str]]:
    """Evaluate Dual-Truth V2 live pixel/UI/locale gates from `critic_policy.json`."""
    evaluations: list[CheckEvaluation] = []
    errors: list[str] = []
    sec_pol = policy.get("dual_truth_v2_live_gates")
    if not isinstance(sec_pol, dict):
        return [], []

    for rule in DUAL_TRUTH_V2_LIVE_RULES:
        if rule.policy_key not in sec_pol:
            continue
        threshold = sec_pol[rule.policy_key]
        if isinstance(threshold, bool) or not isinstance(threshold, (int, float)):
            errors.append(f"Policy `{rule.section}.{rule.policy_key}` must be numeric, got {threshold!r}.")
            continue
        if rule.metric_key not in v2_metrics:
            errors.append(f"Measured metric missing for `{rule.section}.{rule.metric_key}`.")
            continue
        measured = v2_metrics[rule.metric_key]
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
    return evaluations, errors


def run_critic_ratchet_check(
    policy_path: Path = DEFAULT_POLICY_PATH,
    reports_dir: Path = DEFAULT_REPORTS_DIR,
    baseline_policy_path: Path | None = None,
    *,
    live_frames_dir: Path | None = None,
    live_pattern: str = "*.png",
    live_art_style: str = "song_photoreal",
    live_track_log: Path | None = None,
    live_ui_layout: Path | None = None,
    live_locale: str = "zh",
    live_only: bool = False,
    critic_advanced: bool = False,
    perf_telemetry_path: Path | None = None,
    kinesthetics_path: Path | None = None,
    hysteresis_path: Path | None = None,
    audio_mix_path: Path | None = None,
    render_config_path: Path | None = None,
    strict_perf: bool = False,
) -> tuple[RatchetGateResult, dict[str, Any], list[str]]:
    """Load policy, check monotonic non-downgrade vs baseline, and audit live frames, reports, and ADV-01..07."""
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

    def _load_opt_json(p: Path | None, label: str, err_list: list[str]) -> dict[str, Any] | None:
        if p is None:
            return None
        if not p.is_file():
            err_list.append(f"Missing {label} JSON: {p}")
            return None
        try:
            return json.loads(p.read_text(encoding="utf-8"))
        except json.JSONDecodeError as exc:
            err_list.append(f"Invalid JSON in {label} ({p}): {exc}")
            return None

    adv_load_errs: list[str] = []
    perf_data = _load_opt_json(perf_telemetry_path, "perf-telemetry", adv_load_errs)
    kin_data = _load_opt_json(kinesthetics_path, "kinesthetics", adv_load_errs)
    hyst_data = _load_opt_json(hysteresis_path, "hysteresis", adv_load_errs)
    mix_data = _load_opt_json(audio_mix_path, "audio-mix", adv_load_errs)
    rcfg_data = _load_opt_json(render_config_path, "render-config", adv_load_errs)
    wants_adv = (
        critic_advanced
        or strict_perf
        or any(x is not None for x in (perf_telemetry_path, kinesthetics_path, hysteresis_path, audio_mix_path, render_config_path))
    )

    if live_frames_dir is not None:
        live_vis, live_v2, live_adv_raw, live_errs = collect_live_frame_metrics(
            live_frames_dir,
            pattern=live_pattern,
            art_style=live_art_style,
            track_log=live_track_log,
            ui_layout=live_ui_layout,
            locale=live_locale,
            perf_telemetry=perf_telemetry_path,
            render_config=render_config_path,
            strict_perf=strict_perf,
            strict_advanced=critic_advanced,
        )
        v2_evals, v2_errs = evaluate_live_v2_policy(policy, live_v2)
        adv_evals: list[CheckEvaluation] = []
        adv_errs: list[str] = list(adv_load_errs)
        adv_flat: dict[str, Any] = {}
        if wants_adv:
            adv_flat, flat_errs = build_advanced_v3_flat_metrics(
                policy=policy,
                adv_visual=live_adv_raw if critic_advanced else None,
                perf_telemetry=perf_data,
                kinesthetics=kin_data,
                hysteresis=hyst_data,
                audio_mix=mix_data,
                render_config=rcfg_data,
                strict_perf=strict_perf,
            )
            ev3, e3 = evaluate_advanced_v3_policy(policy, adv_flat)
            adv_evals.extend(ev3)
            adv_errs.extend(flat_errs + e3)

        if live_only:
            metrics: dict[str, dict[str, Any]] = {
                "visual_sota": live_vis,
                "dual_truth_v2_live_gates": live_v2,
            }
            if adv_flat:
                metrics["critic_advanced_v3_gates"] = adv_flat
            live_rules = tuple(r for r in POLICY_RULE_SPECS if r.section == "visual_sota" and r.policy_key in LIVE_VISUAL_ONLY_KEYS)
            evals: list[CheckEvaluation] = []
            eval_errs: list[str] = []
            for rule in live_rules:
                sec_pol = policy.get(rule.section, {})
                if rule.policy_key not in sec_pol:
                    eval_errs.append(f"Policy missing required key `{rule.section}.{rule.policy_key}`.")
                    continue
                threshold = sec_pol[rule.policy_key]
                if rule.metric_key not in live_vis:
                    eval_errs.append(f"Measured metric missing for `{rule.section}.{rule.metric_key}`.")
                    continue
                measured = live_vis[rule.metric_key]
                if rule.comparator == ">=":
                    margin = round(measured - threshold, 4) if rule.value_type == "float" else int(measured - threshold)
                    passed = measured >= threshold
                else:
                    margin = round(threshold - measured, 4) if rule.value_type == "float" else int(threshold - measured)
                    passed = measured <= threshold
                evals.append(CheckEvaluation(rule=rule, measured=measured, threshold=threshold, margin=margin, passed=passed))

            all_errs = live_errs + v2_errs + adv_errs + eval_errs
            ok = (
                len(all_errs) == 0
                and len(downgrade_errors) == 0
                and all(ev.passed for ev in evals)
                and all(ev.passed for ev in v2_evals)
                and all(ev.passed for ev in adv_evals)
                and len(evals) == len(live_rules)
            )
            res = RatchetGateResult(
                ok=ok,
                evaluations=evals,
                parse_errors=all_errs,
                metrics=metrics,
                source_mode="LIVE_FRAMES+ADV_V3" if wants_adv else "LIVE_FRAMES_ONLY",
                live_v2_evaluations=v2_evals,
                adv_v3_evaluations=adv_evals,
            )
            return res, policy, downgrade_errors

        metrics, parse_errors = collect_live_metrics(reports_dir)
        metrics["visual_sota"].update(live_vis)
        metrics["dual_truth_v2_live_gates"] = live_v2
        if adv_flat:
            metrics["critic_advanced_v3_gates"] = adv_flat
        result = evaluate_policy(policy, metrics)
        result.source_mode = "LIVE_FRAMES+REPORTS+ADV_V3" if wants_adv else "LIVE_FRAMES+REPORTS"
        result.live_v2_evaluations = v2_evals
        result.adv_v3_evaluations = adv_evals
        combined_errs = live_errs + v2_errs + adv_errs + parse_errors
        if combined_errs:
            result.parse_errors = combined_errs + [e for e in result.parse_errors if e not in combined_errs]
            result.ok = False
        if any(not ev.passed for ev in v2_evals) or any(not ev.passed for ev in adv_evals):
            result.ok = False
        if downgrade_errors:
            result.ok = False
        return result, policy, downgrade_errors

    if live_only and wants_adv:
        adv_flat, flat_errs = build_advanced_v3_flat_metrics(
            policy=policy,
            perf_telemetry=perf_data,
            kinesthetics=kin_data,
            hysteresis=hyst_data,
            audio_mix=mix_data,
            render_config=rcfg_data,
            strict_perf=strict_perf,
        )
        adv_evals, e3 = evaluate_advanced_v3_policy(policy, adv_flat)
        all_errs = adv_load_errs + flat_errs + e3
        ok = len(all_errs) == 0 and len(downgrade_errors) == 0 and len(adv_evals) > 0 and all(ev.passed for ev in adv_evals)
        res = RatchetGateResult(
            ok=ok,
            evaluations=[],
            parse_errors=all_errs,
            metrics={"critic_advanced_v3_gates": adv_flat},
            source_mode="ADV_V3_ONLY",
            adv_v3_evaluations=adv_evals,
        )
        return res, policy, downgrade_errors

    metrics, parse_errors = collect_live_metrics(reports_dir)
    result = evaluate_policy(policy, metrics)
    result.source_mode = "REPORT_SNAPSHOTS+ADV_V3" if wants_adv else "REPORT_SNAPSHOTS"
    if wants_adv:
        adv_flat, flat_errs = build_advanced_v3_flat_metrics(
            policy=policy,
            perf_telemetry=perf_data,
            kinesthetics=kin_data,
            hysteresis=hyst_data,
            audio_mix=mix_data,
            render_config=rcfg_data,
            strict_perf=strict_perf,
        )
        adv_evals, e3 = evaluate_advanced_v3_policy(policy, adv_flat)
        result.adv_v3_evaluations = adv_evals
        if adv_flat:
            metrics["critic_advanced_v3_gates"] = adv_flat
        parse_errors = parse_errors + adv_load_errs + flat_errs + e3
        if any(not ev.passed for ev in adv_evals):
            result.ok = False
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
        "--live-frames-dir",
        type=Path,
        default=None,
        help="Optional directory of live-captured PNG frames (replaces frozen M97 visual scores with live Dual-Truth V2 evaluation)",
    )
    parser.add_argument(
        "--live-pattern",
        type=str,
        default="*.png",
        help="Glob pattern inside --live-frames-dir (default: *.png)",
    )
    parser.add_argument(
        "--live-art-style",
        type=str,
        default="song_photoreal",
        choices=("song_photoreal", "guoman_huijuan"),
        help="Art style calibration for --live-frames-dir",
    )
    parser.add_argument(
        "--live-track-log",
        type=Path,
        default=None,
        help="Optional track_log.jsonl paired with --live-frames-dir",
    )
    parser.add_argument(
        "--live-ui-layout",
        type=Path,
        default=None,
        help="Optional UI AABB + UiLocale::Zh text metadata JSON paired with --live-frames-dir",
    )
    parser.add_argument(
        "--live-locale",
        type=str,
        default="zh",
        help="Active UI locale for --live-frames-dir dev-tag leak checks (default: zh)",
    )
    parser.add_argument(
        "--live-only",
        action="store_true",
        help="With --live-frames-dir (or ADV-V3 JSONs), evaluate only live visual / V2 / V3 gates without requiring M97/M99/M100 report files",
    )
    parser.add_argument(
        "--critic-advanced",
        action="store_true",
        help="Enable Critic Advanced V3 (`ADV-01..ADV-07`) gate evaluation",
    )
    parser.add_argument("--perf-telemetry", type=Path, default=None, help="Optional client_telemetry_v1 JSON for ADV-03 P95/P99/hitch gates")
    parser.add_argument("--kinesthetics-json", type=Path, default=None, help="Optional ADV-04 kinesthetics/camera telemetry JSON")
    parser.add_argument("--hysteresis-json", type=Path, default=None, help="Optional ADV-05 chunk/LOD hysteresis telemetry JSON")
    parser.add_argument("--audio-mix-json", type=Path, default=None, help="Optional ADV-07 live SFX pitch-jitter & BGM ducking JSON")
    parser.add_argument("--render-config-json", type=Path, default=None, help="Optional ADV-06 render pitfall config JSON")
    parser.add_argument("--strict-perf", action="store_true", help="ADV-03: fail when frame-budget telemetry is unmeasured")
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
        live_frames_dir=args.live_frames_dir,
        live_pattern=args.live_pattern,
        live_art_style=args.live_art_style,
        live_track_log=args.live_track_log,
        live_ui_layout=args.live_ui_layout,
        live_locale=args.live_locale,
        live_only=args.live_only,
        critic_advanced=args.critic_advanced,
        perf_telemetry_path=args.perf_telemetry,
        kinesthetics_path=args.kinesthetics_json,
        hysteresis_path=args.hysteresis_json,
        audio_mix_path=args.audio_mix_json,
        render_config_path=args.render_config_json,
        strict_perf=args.strict_perf,
    )

    print(f"=== M101-Unify Monotonic Critic Ratchet Gate (单调棘轮质检门禁) [SOURCE: {result.source_mode}] ===")
    for err in downgrade_errors:
        print(f"  [REJECT] {err}")
    for err in result.parse_errors:
        print(f"  [ERROR]  {err}")

    for ev in result.evaluations + result.live_v2_evaluations + result.adv_v3_evaluations:
        r = ev.rule
        tag = "PASS" if ev.passed else "FAIL"
        sign = "+" if ev.margin >= 0 else ""
        print(
            f"  [{tag}] {r.section}.{r.policy_key:<28} | measured={ev.measured} "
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

    all_evals = result.evaluations + result.live_v2_evaluations + result.adv_v3_evaluations
    passed_cnt = sum(1 for ev in all_evals if ev.passed)
    total_cnt = (
        len(all_evals)
        if (args.live_only or result.live_v2_evaluations or result.adv_v3_evaluations)
        else len(POLICY_RULE_SPECS)
    )
    if result.ok and not downgrade_errors:
        print(
            f"VERDICT: PASS (通过) | {passed_cnt}/{total_cnt} locked critic axes passed "
            f"with zero regressions [{result.source_mode}]."
        )
        return 0

    fail_cnt = sum(1 for ev in all_evals if not ev.passed)
    print(
        f"VERDICT: FAIL (未通过) | {fail_cnt} regression(s), {len(result.parse_errors)} parse error(s), "
        f"{len(downgrade_errors)} downgrade rejection(s) [{result.source_mode}]."
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
