#!/usr/bin/env python3
"""
M101-Unify — Unified Progress Anti-Drift Gate (`统一进度防漂移门禁`).

Verifies end-to-end Single-Source-of-Truth (SSOT) consistency across:
  1. Report-70 Zero-Greenwashing & Exact Integer Math Invariants in
     `reports/bevy_showcase/UNIFIED_PROGRESS_SNAPSHOT.json`
  2. Exact JSON <-> Markdown Parity with
     `reports/bevy_showcase/M97_GAP_COMPLETION_LEDGER.md`
  3. Zero Hardcoded Completion `%` Drift in Client HUD & Showcase Surfaces:
     - `rust/crates/jianghu_client/src/world_map.rs`
     - `rust/crates/jianghu_client/src/wuxia_mythos.rs`
     - `rust/crates/jianghu_client/src/anatomy_hud.rs`
     - `rust/crates/jianghu_client/src/options_menu.rs`
     - `rust/crates/jianghu_client/src/spec_playback.rs`
     - `rust/crates/jianghu_client/src/guoman_style.rs`
     - `rust/crates/jianghu_client/src/guoman_story_ui.rs`
     - `rust/crates/jianghu_client/src/zeroclip_runtime.rs`
     - `rust/crates/jianghu_client/src/showcase.rs` (M97+ & WorldMapShot scopes)

Usage (EN-first / ZH-aux):
    python tools/check_progress_sync.py
    python tools/check_progress_sync.py --snapshot <json> --ledger-md <md> --client-root <dir>
    # Exit 0 = PASS (all SSOT & anti-drift checks green)
    # Exit 1 = FAIL (any parity mismatch, invariant breach, or hardcoded % drift)
"""

from __future__ import annotations

import argparse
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
DEFAULT_SNAPSHOT_PATH = REPO_ROOT / "reports" / "bevy_showcase" / "UNIFIED_PROGRESS_SNAPSHOT.json"
DEFAULT_LEDGER_MD_PATH = REPO_ROOT / "reports" / "bevy_showcase" / "M97_GAP_COMPLETION_LEDGER.md"
DEFAULT_CLIENT_SRC_DIR = REPO_ROOT / "rust" / "crates" / "jianghu_client" / "src"
DEFAULT_RUST_CRATES_DIR = REPO_ROOT / "rust" / "crates"

CLIENT_SURFACE_FILES = (
    ("world_map.rs", "full"),
    ("wuxia_mythos.rs", "full"),
    ("anatomy_hud.rs", "full"),
    ("options_menu.rs", "full"),
    ("spec_playback.rs", "full"),
    ("guoman_style.rs", "full"),
    ("guoman_story_ui.rs", "full"),
    ("zeroclip_runtime.rs", "full"),
    ("showcase.rs", "showcase_m97_and_worldmap"),
)

VALID_SEVERITIES = ("CRITICAL", "HIGH", "MODERATE", "LOW")

# Hardcoded completion percentage patterns forbidden inside scanned Rust string literals.
# Pattern 1: Any decimal percentage literal (e.g., "57.5%", "71.1%", "100.0%", "29.0%", "42.5%").
# Runtime surfaces must format via SSOT `UnifiedProgressSnapshot` / `fmt_pct_x10`, never raw decimals.
_DECIMAL_PCT_RE = re.compile(r"(?<![A-Za-z0-9_])\d{1,3}\.\d+%")

# Pattern 2: Labeled completion / gap / geo / depth / breadth percentages (integer or decimal).
_LABELED_COMPLETION_PCT_RE = re.compile(
    r"(?i)(?:\bgeo\b|\bprod\b|\bhonest\b|\boverall\b|\bdepth\b|\bbreadth\b|"
    r"\bworst[- ]?3\b|\btail\b|\bgap\b|\boverstate\b|\bcompletion\b|\bprogress\b|"
    r"地理覆盖|全游深度|综合完成度|缺口)"
    r"\s*(?:[:=：]\s*)?[-+]?\s*\d+(?:\.\d+)?%"
)

# Markdown parser regexes for `M97_GAP_COMPLETION_LEDGER.md`.
_MD_HONEST_GAP_RE = re.compile(
    r"Honest Full-Game Completion[^:]*:\s*\*\*`(\d+\.\d+%)`\*\*\s*\|\s*"
    r"\*\*Unclosed Gap[^:]*:\s*\*\*`(\d+\.\d+%)`\*\*"
)
_MD_BREADTH_DEPTH_TAIL_RE = re.compile(
    r"Surface Breadth Mean[^:]*:\s*`(\d+\.\d+%)`\s*vs\.\s*"
    r"\*\*Production Depth Mean[^:]*:\s*`(\d+\.\d+%)`\s*\|\s*"
    r"\*\*Worst-3 Tail Depth[^:]*:\s*`(\d+\.\d+%)`"
)
_MD_PROXY_GAPS_RE = re.compile(
    r"Proxy Overstatement Guard[^\n]*?\*\*`\+(\d+\.\d+%)`\*\*;\s*open gaps:\s*"
    r"\*\*`(\d+)\s+Critical`\s*·\s*`(\d+)\s+High`\s*·\s*`(\d+)\s+Moderate`\*\*"
)
_MD_HASH_RE = re.compile(r"Deterministic Ledger Hash\*\*:\s*`([0-9a-fA-F]{8,64})`")
_MD_PILLAR_ROW_RE = re.compile(
    r"^\|\s*`([A-Z0-9_]+)`\s*\([^)]*\)\s*\|\s*(\d+\.\d+%)\s*\|\s*\*\*(\d+\.\d+%)\*\*\s*\|\s*"
    r"\*\*(\d+\.\d+%)\*\*\s*\|\s*-(\d+\.\d+%)\s*\|\s*\*\*([A-Z]+)\*\*\s*\|"
)


@dataclass(frozen=True)
class WiringProbeSpec:
    probe_id: str
    milestone: str
    pillar_code: str
    definition_rel: str
    consumer_globs: tuple[str, ...]
    symbols: tuple[str, ...]
    label_en: str
    label_zh: str


@dataclass
class WiringEntryResult:
    spec: WiringProbeSpec
    status: str  # "WIRED", "ORPHANED", "MISSING_DEF"
    matched_refs: list[tuple[str, int, str]] = field(default_factory=list)
    scanned_consumer_files: int = 0


@dataclass
class WiringAuditResult:
    ok: bool
    entries: list[WiringEntryResult] = field(default_factory=list)
    wired_count: int = 0
    orphaned_count: int = 0
    missing_def_count: int = 0

    def to_dict(self) -> dict[str, Any]:
        return {
            "ok": self.ok,
            "wired_count": self.wired_count,
            "orphaned_count": self.orphaned_count,
            "missing_def_count": self.missing_def_count,
            "total_count": len(self.entries),
            "entries": [
                {
                    "probe_id": e.spec.probe_id,
                    "milestone": e.spec.milestone,
                    "pillar_code": e.spec.pillar_code,
                    "definition_rel": e.spec.definition_rel,
                    "status": e.status,
                    "scanned_consumer_files": e.scanned_consumer_files,
                    "matched_refs": [
                        {"file": f, "line": ln, "symbol": sym}
                        for f, ln, sym in e.matched_refs[:10]
                    ],
                }
                for e in self.entries
            ],
        }


# Static cross-crate runtime wiring probes (SYS-12): verifies that claimed shipped
# Rust modules are genuinely referenced in live SimWorld / jianghu_client production
# code (excluding comments and #[cfg(test)] blocks), rather than orphaned in standalone
# module files or bench-only paths.
WIRING_PROBE_SPECS: tuple[WiringProbeSpec, ...] = (
    WiringProbeSpec(
        probe_id="m105_living_campaign_sim",
        milestone="M105",
        pillar_code="LIVING_SOCIETY_ECONOMY",
        definition_rel="jianghu_sim/src/living_campaign.rs",
        consumer_globs=("jianghu_sim/src/sim.rs", "jianghu_sim/src/sim/*.rs"),
        symbols=(
            "LivingCampaignState",
            "BiopicCampaignState",
            "CircuitCrisisState",
            "AcousticOcclusionRouter",
            "SocialDirectorFirewall",
            "apply_campaign_action",
            "living_campaign",
        ),
        label_en="M105 Living Campaign & Circuit Crises in SimWorld",
        label_zh="M105 列传战役与路际危机接入 SimWorld",
    ),
    WiringProbeSpec(
        probe_id="m106_outer_bosses_sim",
        milestone="M106",
        pillar_code="COMBAT_BOSSES_DUNGEONS",
        definition_rel="jianghu_world/src/outer_bosses_crypts.rs",
        consumer_globs=("jianghu_sim/src/sim.rs", "jianghu_sim/src/sim/*.rs"),
        symbols=(
            "OuterBossCryptState",
            "OuterBossSpec",
            "OuterCityBossCryptPair",
            "outer_boss_spec_for_region",
            "build_all_outer_bosses_and_crypts",
            "outer_bosses_crypts",
        ),
        label_en="M106 Outer Bosses & Crypts in SimWorld",
        label_zh="M106 外域首领与暗窟接入 SimWorld",
    ),
    WiringProbeSpec(
        probe_id="m106_outer_crypts_client",
        milestone="M106",
        pillar_code="COMBAT_BOSSES_DUNGEONS",
        definition_rel="jianghu_world/src/outer_bosses_crypts.rs",
        consumer_globs=(
            "jianghu_client/src/tomb_render.rs",
            "jianghu_client/src/macro_streaming.rs",
            "jianghu_client/src/macro_interior_render.rs",
        ),
        symbols=(
            "OuterCryptLayout",
            "SecretCryptEntranceSpec",
            "CryptSubRoomSpec",
            "secret_crypt_entrance_for_region",
            "build_all_outer_bosses_and_crypts",
            "outer_bosses_crypts",
        ),
        label_en="M106 Outer Crypt 3D Streaming in jianghu_client",
        label_zh="M106 外域暗窟 3D 渲染流接入客户端",
    ),
    WiringProbeSpec(
        probe_id="m102_macro_interiors_client",
        milestone="M102",
        pillar_code="WORLD_ATLAS_BREADTH",
        definition_rel="jianghu_world/src/macro_interiors.rs",
        consumer_globs=(
            "jianghu_client/src/macro_streaming.rs",
            "jianghu_client/src/macro_interior_render.rs",
            "jianghu_client/src/wave*_render.rs",
            "jianghu_client/src/wave*_render/**/*.rs",
        ),
        symbols=(
            "build_macro_city_interior",
            "MacroCityInterior",
            "CutawayRoomSpec",
            "macro_interiors",
        ),
        label_en="M102 Outer Macro Cutaway Interiors in jianghu_client",
        label_zh="M102 外域十八城 3D 剖面室内接入客户端",
    ),
    WiringProbeSpec(
        probe_id="m103_apose45_client",
        milestone="M103",
        pillar_code="CHARGEN_BIOMECH_V2",
        definition_rel="jianghu_core/src/resident_dna.rs",
        consumer_globs=(
            "jianghu_client/src/chargen_v2.rs",
            "jianghu_client/src/actors.rs",
            "jianghu_client/src/actors/*.rs",
        ),
        symbols=("APoseCalibration45",),
        label_en="M103/M106 45-deg A-Pose Calibration in jianghu_client",
        label_zh="M103/M106 45度A-Pose肩肘校准接入客户端",
    ),
    WiringProbeSpec(
        probe_id="m103_72j_rig_actors",
        milestone="M103",
        pillar_code="CHARGEN_BIOMECH_V2",
        definition_rel="jianghu_client/src/chargen_v2.rs",
        consumer_globs=("jianghu_client/src/actors.rs", "jianghu_client/src/actors/*.rs"),
        symbols=("SONG_CITIZEN_72J_RIG_REL_PATH", "song_citizen_72j_base.glb"),
        label_en="M103 72-Joint Rig Live Spawn in actors.rs",
        label_zh="M103 72关节骨骼素模接入 actors.rs 实机生成",
    ),
    WiringProbeSpec(
        probe_id="m106_song_strict_chargen",
        milestone="M106",
        pillar_code="CHARGEN_BIOMECH_V2",
        definition_rel="jianghu_core/src/resident_dna.rs",
        consumer_globs=(
            "jianghu_client/src/chargen_v2.rs",
            "jianghu_client/src/actors.rs",
            "jianghu_client/src/actors/*.rs",
        ),
        symbols=("historical_song_strict", "SynthesisOptions"),
        label_en="M106 Historical Song Strict DNA Synthesis in Client",
        label_zh="M106 宋代服饰严约束合成接入客户端",
    ),
    WiringProbeSpec(
        probe_id="m49_narrative_exam_runtime",
        milestone="M49",
        pillar_code="LIVING_SOCIETY_ECONOMY",
        definition_rel="jianghu_sim/src/narrative_exam.rs",
        consumer_globs=(
            "jianghu_sim/src/sim.rs",
            "jianghu_sim/src/sim/*.rs",
            "jianghu_client/src/guoman_story_ui.rs",
            "jianghu_client/src/main.rs",
        ),
        symbols=("narrative_exam", "NarrativeExam"),
        label_en="M49 Narrative Exam Wiring in Runtime",
        label_zh="M49 叙事探微模块接入运行态",
    ),
)


@dataclass
class SyncCheckResult:
    ok: bool
    violations: list[str] = field(default_factory=list)
    checks_passed: list[str] = field(default_factory=list)
    summary: dict[str, Any] = field(default_factory=dict)
    wiring: WiringAuditResult | None = None


def fmt_pct_x10(bps: int) -> str:
    """Exact replica of Rust `CompletionRollup::fmt_pct_x10(u16)` using pure integer math."""
    tenths = (int(bps) + 5) // 10
    return f"{tenths // 10}.{tenths % 10}%"


def compute_effective_bps(breadth_bps: int, depth_bps: int) -> int:
    """Exact replica of Rust `PillarCompletionSpec::effective_bps()` using pure integer math."""
    weighted = (int(depth_bps) * 75 + int(breadth_bps) * 25) // 100
    cap = int(depth_bps) + 800
    clamped = weighted if weighted < cap else cap
    return 10_000 if clamped > 10_000 else clamped


def _normalize_snapshot(raw: dict[str, Any]) -> tuple[dict[str, Any], list[str]]:
    """Validate and normalize `UNIFIED_PROGRESS_SNAPSHOT.json` into canonical structure."""
    errors: list[str] = []
    if not isinstance(raw, dict):
        return {}, ["Snapshot root must be a JSON object (快照根必须是 JSON 对象)."]

    schema_version = raw.get("schema_version")
    if not isinstance(schema_version, int) or schema_version < 1:
        errors.append(f"Invalid or missing `schema_version`: {schema_version!r}")

    milestone_tag = raw.get("milestone_tag")
    if not isinstance(milestone_tag, str) or not milestone_tag.strip():
        errors.append(f"Invalid or missing `milestone_tag`: {milestone_tag!r}")

    rollup = raw.get("rollup")
    if not isinstance(rollup, dict):
        errors.append("Missing or non-object `rollup` section in snapshot.")
        rollup = {}

    state_hash = raw.get("state_hash_hex") or rollup.get("state_hash_hex") or rollup.get("ledger_hash_hex")
    if not isinstance(state_hash, str) or not re.fullmatch(r"[0-9a-fA-F]{16,64}", state_hash):
        errors.append(f"Invalid or missing `state_hash_hex`: {state_hash!r}")
        state_hash = ""
    else:
        state_hash = state_hash.lower()

    required_rollup_ints = (
        "breadth_mean_bps",
        "depth_mean_bps",
        "worst3_depth_bps",
        "honest_overall_bps",
        "unclosed_gap_bps",
        "proxy_inflation_bps",
        "critical_gap_count",
        "high_gap_count",
        "moderate_gap_count",
        "low_gap_count",
    )
    for k in required_rollup_ints:
        val = rollup.get(k)
        if not isinstance(val, int) or isinstance(val, bool) or val < 0:
            errors.append(f"Missing or invalid integer `rollup.{k}`: {val!r}")

    # Verify optional formatted `*_pct` strings in rollup match exact integer bps.
    rollup_pct_pairs = (
        ("breadth_mean_bps", "breadth_mean_pct"),
        ("depth_mean_bps", "depth_mean_pct"),
        ("worst3_depth_bps", "worst3_depth_pct"),
        ("honest_overall_bps", "honest_overall_pct"),
        ("unclosed_gap_bps", "unclosed_gap_pct"),
        ("proxy_inflation_bps", "proxy_inflation_pct"),
    )
    for bps_k, pct_k in rollup_pct_pairs:
        if bps_k in rollup and isinstance(rollup[bps_k], int) and pct_k in rollup:
            expected_pct = fmt_pct_x10(rollup[bps_k])
            if rollup[pct_k] != expected_pct:
                errors.append(
                    f"Internal JSON mismatch: `rollup.{pct_k}`={rollup[pct_k]!r} != "
                    f"fmt_pct_x10(rollup.{bps_k}={rollup[bps_k]})={expected_pct!r}"
                )

    geo = raw.get("geo")
    if isinstance(geo, dict):
        c_full = geo.get("geo_circuits_full")
        c_tot = geo.get("geo_circuits_total")
        g_bps = geo.get("geo_coverage_bps")
        if all(isinstance(v, int) and not isinstance(v, bool) for v in (c_full, c_tot, g_bps)) and c_tot > 0:
            expected_geo_bps = (c_full * 10_000) // c_tot
            if g_bps != expected_geo_bps:
                errors.append(
                    f"Geo coverage bps mismatch: `geo.geo_coverage_bps`={g_bps} != "
                    f"({c_full}*10000)//{c_tot}={expected_geo_bps}"
                )
            if "geo_coverage_pct" in geo and geo["geo_coverage_pct"] != fmt_pct_x10(g_bps):
                errors.append(
                    f"Geo coverage pct mismatch: `geo.geo_coverage_pct`={geo['geo_coverage_pct']!r} != "
                    f"{fmt_pct_x10(g_bps)!r}"
                )
    else:
        errors.append("Missing or non-object `geo` section in snapshot.")

    pillars = raw.get("pillars")
    if not isinstance(pillars, list) or len(pillars) == 0:
        errors.append("Missing or empty `pillars` array in snapshot.")
        pillars = []
    else:
        seen_codes: set[str] = set()
        for idx, p in enumerate(pillars):
            if not isinstance(p, dict):
                errors.append(f"Pillar[{idx}] is not a JSON object.")
                continue
            code = p.get("code")
            if not isinstance(code, str) or not code:
                errors.append(f"Pillar[{idx}] missing valid `code`.")
                continue
            if code in seen_codes:
                errors.append(f"Duplicate pillar code in snapshot: {code!r}")
            seen_codes.add(code)

            for fk in ("breadth_bps", "depth_bps", "effective_bps", "depth_gap_bps", "overstatement_bps"):
                val = p.get(fk)
                if not isinstance(val, int) or isinstance(val, bool) or not (0 <= val <= 10_000):
                    errors.append(f"Pillar `{code}` invalid `{fk}`: {val!r}")

            sev = p.get("severity")
            if not isinstance(sev, str) or sev.upper() not in VALID_SEVERITIES:
                errors.append(f"Pillar `{code}` invalid `severity`: {sev!r}")

            # Verify formatted pct fields on pillar when present.
            for bps_k, pct_k in (
                ("breadth_bps", "breadth_pct"),
                ("depth_bps", "depth_pct"),
                ("effective_bps", "effective_pct"),
                ("depth_gap_bps", "depth_gap_pct"),
                ("overstatement_bps", "overstatement_pct"),
            ):
                if isinstance(p.get(bps_k), int) and pct_k in p:
                    exp = fmt_pct_x10(p[bps_k])
                    if p[pct_k] != exp:
                        errors.append(
                            f"Pillar `{code}` internal mismatch: `{pct_k}`={p[pct_k]!r} != {exp!r}"
                        )

    norm = {
        "schema_version": schema_version,
        "milestone_tag": milestone_tag,
        "state_hash_hex": state_hash,
        "rollup": rollup,
        "geo": geo if isinstance(geo, dict) else {},
        "pillars": pillars,
    }
    return norm, errors


def verify_report70_invariants(snapshot: dict[str, Any]) -> list[str]:
    """
    Verify Report-70 Zero-Greenwashing & deterministic integer formula invariants.
    (校验第70号报告防虚高不变量与纯整数定点公式一致性。)
    """
    errors: list[str] = []
    rollup = snapshot.get("rollup", {})
    pillars = snapshot.get("pillars", [])
    if not pillars or not rollup:
        return ["Cannot verify Report-70 invariants: missing rollup or pillars."]

    n = len(pillars)
    breadths: list[int] = []
    depths: list[int] = []
    sev_counts = {"CRITICAL": 0, "HIGH": 0, "MODERATE": 0, "LOW": 0}

    for p in pillars:
        code = p["code"]
        b = p["breadth_bps"]
        d = p["depth_bps"]
        eff = p["effective_bps"]
        d_gap = p["depth_gap_bps"]
        over = p["overstatement_bps"]
        sev = p["severity"].upper()

        breadths.append(b)
        depths.append(d)
        sev_counts[sev] += 1

        exp_eff = compute_effective_bps(b, d)
        if eff != exp_eff:
            errors.append(
                f"[Report-70 Math] Pillar `{code}` effective_bps={eff} != expected {exp_eff} "
                f"(min((75*{d}+25*{b})//100, {d}+800, 10000))"
            )
        if eff > min(d + 800, 10_000):
            errors.append(
                f"[Report-70 Anti-Greenwash] Pillar `{code}` effective_bps={eff} exceeds depth+800 cap ({d + 800})"
            )
        exp_gap = max(0, 10_000 - d)
        if d_gap != exp_gap:
            errors.append(f"[Report-70 Math] Pillar `{code}` depth_gap_bps={d_gap} != 10000-{d}={exp_gap}")
        exp_over = max(0, b - eff)
        if over != exp_over:
            errors.append(f"[Report-70 Math] Pillar `{code}` overstatement_bps={over} != max(0, {b}-{eff})={exp_over}")

    calc_breadth = sum(breadths) // n
    calc_depth = sum(depths) // n
    sorted_depths = sorted(depths)
    w_cnt = min(max(len(sorted_depths), 1), 3)
    calc_worst3 = sum(sorted_depths[:3]) // w_cnt
    calc_honest = (40 * calc_depth + 35 * calc_worst3 + 25 * calc_breadth) // 100
    calc_unclosed = max(0, 10_000 - calc_honest)
    calc_inflation = max(0, calc_breadth - calc_honest)

    b_mean = rollup["breadth_mean_bps"]
    d_mean = rollup["depth_mean_bps"]
    w3 = rollup["worst3_depth_bps"]
    honest = rollup["honest_overall_bps"]
    unclosed = rollup["unclosed_gap_bps"]
    inflation = rollup["proxy_inflation_bps"]

    if b_mean != calc_breadth:
        errors.append(f"[Report-70 Math] breadth_mean_bps={b_mean} != recomputed {calc_breadth}")
    if d_mean != calc_depth:
        errors.append(f"[Report-70 Math] depth_mean_bps={d_mean} != recomputed {calc_depth}")
    if w3 != calc_worst3:
        errors.append(f"[Report-70 Math] worst3_depth_bps={w3} != recomputed {calc_worst3}")

    formula_honest = (40 * d_mean + 35 * w3 + 25 * b_mean) // 100
    if honest != formula_honest or honest != calc_honest:
        errors.append(
            f"[Report-70 Formula] honest_overall_bps={honest} != "
            f"(40*{d_mean} + 35*{w3} + 25*{b_mean})//100 = {formula_honest}"
        )
    if honest + unclosed != 10_000 or unclosed != calc_unclosed:
        errors.append(
            f"[Report-70 Conservation] honest_overall_bps({honest}) + unclosed_gap_bps({unclosed}) != 10000"
        )
    if inflation != b_mean - honest or inflation != calc_inflation:
        errors.append(
            f"[Report-70 Proxy Inflation] proxy_inflation_bps={inflation} != "
            f"breadth_mean_bps({b_mean}) - honest_overall_bps({honest}) = {b_mean - honest}"
        )
    if w3 > d_mean:
        errors.append(f"[Report-70 Tail] worst3_depth_bps({w3}) must be <= depth_mean_bps({d_mean})")

    # Report-70 Zero-Greenwashing Invariant: whenever any pillar has depth_bps < 10_000,
    # honest_overall_bps MUST remain strictly below breadth_mean_bps (and < 10_000).
    if any(d < 10_000 for d in depths):
        if not (honest < b_mean):
            errors.append(
                f"[Report-70 Zero-Greenwashing] Pillar depth < 10000 exists, yet "
                f"honest_overall_bps ({honest}) is NOT strictly less than breadth_mean_bps ({b_mean})!"
            )
        if not (honest < 10_000):
            errors.append(
                f"[Report-70 Zero-Greenwashing] Pillar depth < 10000 exists, yet honest_overall_bps={honest} >= 10000!"
            )

    # Verify severity counts match pillar list.
    for sev_name, count_key in (
        ("CRITICAL", "critical_gap_count"),
        ("HIGH", "high_gap_count"),
        ("MODERATE", "moderate_gap_count"),
        ("LOW", "low_gap_count"),
    ):
        if rollup[count_key] != sev_counts[sev_name]:
            errors.append(
                f"[Report-70 Counts] rollup.{count_key}={rollup[count_key]} != "
                f"actual {sev_name} pillar count {sev_counts[sev_name]}"
            )

    return errors


def parse_ledger_markdown(md_text: str) -> tuple[dict[str, Any], list[str]]:
    """Parse `M97_GAP_COMPLETION_LEDGER.md` into structured fields for strict JSON parity checks."""
    errors: list[str] = []
    parsed: dict[str, Any] = {"pillars": []}

    m1 = _MD_HONEST_GAP_RE.search(md_text)
    if m1:
        parsed["honest_overall_pct"] = m1.group(1)
        parsed["unclosed_gap_pct"] = m1.group(2)
    else:
        errors.append("Markdown missing parseable `Honest Full-Game Completion` / `Unclosed Gap` line.")

    m2 = _MD_BREADTH_DEPTH_TAIL_RE.search(md_text)
    if m2:
        parsed["breadth_mean_pct"] = m2.group(1)
        parsed["depth_mean_pct"] = m2.group(2)
        parsed["worst3_depth_pct"] = m2.group(3)
    else:
        errors.append("Markdown missing parseable `Surface Breadth Mean` / `Production Depth Mean` / `Worst-3 Tail Depth` line.")

    m3 = _MD_PROXY_GAPS_RE.search(md_text)
    if m3:
        parsed["proxy_inflation_pct"] = m3.group(1)
        parsed["critical_gap_count"] = int(m3.group(2))
        parsed["high_gap_count"] = int(m3.group(3))
        parsed["moderate_gap_count"] = int(m3.group(4))
    else:
        errors.append("Markdown missing parseable `Proxy Overstatement Guard` / `open gaps` line.")

    m4 = _MD_HASH_RE.search(md_text)
    if m4:
        parsed["state_hash_hex"] = m4.group(1).lower()
    else:
        errors.append("Markdown missing parseable `Deterministic Ledger Hash` line.")

    for line in md_text.splitlines():
        mp = _MD_PILLAR_ROW_RE.match(line.strip())
        if mp:
            parsed["pillars"].append(
                {
                    "code": mp.group(1),
                    "breadth_pct": mp.group(2),
                    "depth_pct": mp.group(3),
                    "effective_pct": mp.group(4),
                    "depth_gap_pct": mp.group(5),
                    "severity": mp.group(6).upper(),
                }
            )

    if not parsed["pillars"]:
        errors.append("Markdown missing parseable pillar breakdown table rows.")

    return parsed, errors


def verify_json_md_parity(snapshot: dict[str, Any], md_text: str) -> list[str]:
    """
    Verify 1:1 parity between `UNIFIED_PROGRESS_SNAPSHOT.json` and `M97_GAP_COMPLETION_LEDGER.md`.
    (校验 JSON 快照与 Markdown 总账逐项完全一致。)
    """
    parsed, errors = parse_ledger_markdown(md_text)
    if errors:
        return [f"[JSON<->MD Parse] {e}" for e in errors]

    rollup = snapshot["rollup"]
    expected_header = {
        "honest_overall_pct": fmt_pct_x10(rollup["honest_overall_bps"]),
        "unclosed_gap_pct": fmt_pct_x10(rollup["unclosed_gap_bps"]),
        "breadth_mean_pct": fmt_pct_x10(rollup["breadth_mean_bps"]),
        "depth_mean_pct": fmt_pct_x10(rollup["depth_mean_bps"]),
        "worst3_depth_pct": fmt_pct_x10(rollup["worst3_depth_bps"]),
        "proxy_inflation_pct": fmt_pct_x10(rollup["proxy_inflation_bps"]),
        "critical_gap_count": rollup["critical_gap_count"],
        "high_gap_count": rollup["high_gap_count"],
        "moderate_gap_count": rollup["moderate_gap_count"],
    }
    for key, exp_val in expected_header.items():
        actual_val = parsed.get(key)
        if actual_val != exp_val:
            errors.append(
                f"[JSON<->MD Parity] `{key}` mismatch: JSON={exp_val!r} vs Markdown={actual_val!r}"
            )

    # Strict StateHash parity (supports exact 16-char short_hex == short_hex, or 64-char full starting with 16-char short_hex).
    json_hash = snapshot["state_hash_hex"].lower()
    md_hash = parsed["state_hash_hex"].lower()
    hash_ok = (json_hash == md_hash) or (len(md_hash) == 16 and len(json_hash) == 64 and json_hash.startswith(md_hash))
    if not hash_ok:
        errors.append(
            f"[JSON<->MD Hash] `state_hash_hex` mismatch: JSON={json_hash!r} vs Markdown={md_hash!r}"
        )

    # Pillar-by-pillar parity (count, codes, and all percentages + severity).
    json_pillars = snapshot["pillars"]
    md_pillars = parsed["pillars"]
    if len(json_pillars) != len(md_pillars):
        errors.append(
            f"[JSON<->MD Pillars] Pillar count mismatch: JSON={len(json_pillars)} vs Markdown={len(md_pillars)}"
        )

    md_by_code = {p["code"]: p for p in md_pillars}
    json_codes = [p["code"] for p in json_pillars]
    md_codes = [p["code"] for p in md_pillars]
    if json_codes != md_codes:
        errors.append(f"[JSON<->MD Pillars] Pillar order/code set mismatch: JSON={json_codes} vs MD={md_codes}")

    for jp in json_pillars:
        code = jp["code"]
        mp = md_by_code.get(code)
        if mp is None:
            errors.append(f"[JSON<->MD Pillars] Missing pillar `{code}` in Markdown table.")
            continue
        checks = (
            ("breadth_pct", fmt_pct_x10(jp["breadth_bps"])),
            ("depth_pct", fmt_pct_x10(jp["depth_bps"])),
            ("effective_pct", fmt_pct_x10(jp["effective_bps"])),
            ("depth_gap_pct", fmt_pct_x10(jp["depth_gap_bps"])),
            ("severity", jp["severity"].upper()),
        )
        for field_name, exp_val in checks:
            if mp[field_name] != exp_val:
                errors.append(
                    f"[JSON<->MD Pillar `{code}`] `{field_name}` mismatch: JSON={exp_val!r} vs Markdown={mp[field_name]!r}"
                )

    return errors


def strip_rust_comments_and_tests(source: str) -> tuple[str, list[tuple[int, str]]]:
    """
    Lex Rust source to:
      1. Strip `//` line comments and nested `/* ... */` block comments (preserving exact line numbers).
      2. Exclude any item/module annotated with `#[cfg(test)]` or `#[cfg(all(test, ...))]`.
      3. Return `(sanitized_code_without_tests, [(line_no, string_literal_value), ...])`.

    Pure stdlib character-level lexer so escaped quotes, raw strings (`r#"..."#`), CRLF line endings,
    backslash-newline continuations, char literals (`'"'`), lifetimes (`'static`), and nested block
    comments are handled accurately with exact 1-based line numbers.
    """
    source = source.replace("\r\n", "\n").replace("\r", "\n")
    n = len(source)
    i = 0
    line = 1

    # Pass 1: tokenize into code chunks and string literals, stripping comments accurately.
    # Each token is (kind, start_line, line_span, text) where kind in {"code", "str"}.
    tokens: list[tuple[str, int, int, str]] = []
    code_buf: list[str] = []
    code_start_line = 1

    def flush_code() -> None:
        nonlocal code_buf, code_start_line
        if code_buf:
            chunk = "".join(code_buf)
            tokens.append(("code", code_start_line, chunk.count("\n"), chunk))
            code_buf = []

    while i < n:
        ch = source[i]

        # Line comment //
        if ch == "/" and i + 1 < n and source[i + 1] == "/":
            code_buf.append(" ")
            i += 2
            while i < n and source[i] != "\n":
                i += 1
            continue

        # Nested block comment /* ... */
        if ch == "/" and i + 1 < n and source[i + 1] == "*":
            depth = 1
            i += 2
            code_buf.append(" ")
            while i < n and depth > 0:
                if source[i] == "/" and i + 1 < n and source[i + 1] == "*":
                    depth += 1
                    i += 2
                elif source[i] == "*" and i + 1 < n and source[i + 1] == "/":
                    depth -= 1
                    i += 2
                else:
                    if source[i] == "\n":
                        line += 1
                        code_buf.append("\n")
                    i += 1
            continue

        # Raw string literal: r"...", r#"..."#, br#"..."#, cr#"..."#
        raw_prefix_len = 0
        if ch == "r":
            raw_prefix_len = 1
        elif ch in ("b", "c") and i + 1 < n and source[i + 1] == "r":
            raw_prefix_len = 2

        if raw_prefix_len:
            prev_is_ident = i > 0 and (source[i - 1].isalnum() or source[i - 1] == "_")
            if not prev_is_ident:
                j = i + raw_prefix_len
                hashes = 0
                while j < n and source[j] == "#":
                    hashes += 1
                    j += 1
                if j < n and source[j] == '"':
                    flush_code()
                    start_line = line
                    j += 1
                    content_chars: list[str] = []
                    close_seq = '"' + ("#" * hashes)
                    while j < n:
                        if source.startswith(close_seq, j):
                            j += len(close_seq)
                            break
                        if source[j] == "\n":
                            line += 1
                        content_chars.append(source[j])
                        j += 1
                    val = "".join(content_chars)
                    tokens.append(("str", start_line, line - start_line, val))
                    code_start_line = line
                    i = j
                    continue

        # Normal or byte string literal: "..." or b"..." or c"..."
        str_start_offset = -1
        if ch == '"':
            str_start_offset = i
        elif ch in ("b", "c") and i + 1 < n and source[i + 1] == '"':
            prev_is_ident = i > 0 and (source[i - 1].isalnum() or source[i - 1] == "_")
            if not prev_is_ident:
                str_start_offset = i + 1

        if str_start_offset >= 0:
            flush_code()
            start_line = line
            j = str_start_offset + 1
            content_chars = []
            while j < n:
                c = source[j]
                if c == "\\":
                    if j + 1 < n:
                        nxt = source[j + 1]
                        if nxt == "\n":
                            line += 1
                            # Rust line continuation inside string literal skips leading whitespace.
                            j += 2
                            while j < n and source[j] in (" ", "\t"):
                                j += 1
                            continue
                        content_chars.append(c)
                        content_chars.append(nxt)
                        j += 2
                        continue
                if c == '"':
                    j += 1
                    break
                if c == "\n":
                    line += 1
                content_chars.append(c)
                j += 1
            val = "".join(content_chars)
            tokens.append(("str", start_line, line - start_line, val))
            code_start_line = line
            i = j
            continue

        # Character literal `'a'`, `'\''`, `'\u{2014}'` (distinguished from lifetime `'static`).
        if ch == "'":
            if i + 2 < n and source[i + 1] == "\\":
                j = i + 2
                if j < n:
                    j += 1
                while j < n and source[j] != "'" and source[j] != "\n":
                    j += 1
                if j < n and source[j] == "'":
                    code_buf.append("''")
                    i = j + 1
                    continue
            elif i + 2 < n and source[i + 2] == "'" and source[i + 1] != "\n":
                code_buf.append("''")
                i += 3
                continue

        if not code_buf:
            code_start_line = line
        if ch == "\n":
            line += 1
        code_buf.append(ch)
        i += 1

    flush_code()

    # Pass 2: walk tokens tracking brace depth to skip `#[cfg(test)]` / `#[cfg(all(test, ...))]` items.
    cfg_test_re = re.compile(r"#\s*\[\s*cfg\s*\(\s*(?:test|all\s*\([^)]*\btest\b[^)]*\))\s*\)\s*\]")

    kept_code_parts: list[str] = []
    kept_strings: list[tuple[int, str]] = []

    waiting_for_test_body = False
    in_test_block = False
    test_brace_depth = 0

    for kind, tok_line, line_span, text in tokens:
        if kind == "str":
            if not (waiting_for_test_body or in_test_block):
                kept_strings.append((tok_line, text))
                kept_code_parts.append('""' + ("\n" * line_span))
            else:
                kept_code_parts.append("\n" * line_span)
            continue

        pos = 0
        tlen = len(text)
        out_chars: list[str] = []
        while pos < tlen:
            if not waiting_for_test_body and not in_test_block:
                m_cfg = cfg_test_re.match(text, pos)
                if m_cfg:
                    waiting_for_test_body = True
                    matched = m_cfg.group(0)
                    out_chars.append("\n" * matched.count("\n"))
                    pos = m_cfg.end()
                    continue
                out_chars.append(text[pos])
                pos += 1
            elif waiting_for_test_body:
                c = text[pos]
                if c == "\n":
                    out_chars.append("\n")
                if c == "{":
                    waiting_for_test_body = False
                    in_test_block = True
                    test_brace_depth = 1
                elif c == ";":
                    waiting_for_test_body = False
                pos += 1
            else:
                c = text[pos]
                if c == "\n":
                    out_chars.append("\n")
                if c == "{":
                    test_brace_depth += 1
                elif c == "}":
                    test_brace_depth -= 1
                    if test_brace_depth <= 0:
                        in_test_block = False
                        test_brace_depth = 0
                pos += 1

        kept_code_parts.append("".join(out_chars))

    return "".join(kept_code_parts), kept_strings


def _extract_showcase_m97_line_ranges(sanitized_code: str) -> list[tuple[int, int]]:
    """
    Extract 1-based inclusive `(start_line, end_line)` spans covering ALL M97+ and
    WorldMapShot code in `showcase.rs`:
      1. Top-level / impl helper functions and `const`/`static` items matching M97+ (`m97..m99`, `m100+`)
         or `world_map_shot` / `world_map_coverage` (e.g., `fn m97_finale_subtitle()`,
         `fn m97_beat4_caption()`, `fn m97_beat14_badge()`, `fn world_map_shot_caption()`).
      2. `ShowcaseKind::DualViewGapEvalM97` / `ShowcaseKind::WorldMapCoverageAtlas` / `M97+` match arms.
      3. `fn eval_dual_view_gap_eval_m97_showcase` / `fn eval_world_map_coverage_shot` through EOF.
    If a minimal synthetic fixture file has no `ShowcaseKind::` or `fn eval_` markers at all,
    scans the entire file so synthetic negative-control tests work cleanly.
    """
    lines = sanitized_code.splitlines()
    total_lines = len(lines)
    if total_lines == 0:
        return []

    has_showcase_markers = any(
        ("ShowcaseKind::" in ln or "fn eval_" in ln) for ln in lines
    )
    if not has_showcase_markers:
        return [(1, total_lines)]

    ranges: list[tuple[int, int]] = []

    def _scan_brace_or_semi_block(start_idx: int) -> int:
        brace_bal = 0
        saw_brace = False
        j = start_idx
        while j < total_lines:
            ln = lines[j]
            brace_bal += ln.count("{") - ln.count("}")
            if "{" in ln:
                saw_brace = True
            if saw_brace and brace_bal <= 0:
                return j
            if not saw_brace and ln.rstrip().endswith(";"):
                return j
            j += 1
        return total_lines - 1

    # 1. Helper functions & const/static items for M97+ / M100+ / WorldMapShot anywhere in file.
    helper_fn_re = re.compile(
        r"\bfn\s+(?:(?:[a-z0-9_]*_)?m(?:9[7-9]|[1-9]\d{2,})|(?:[a-z0-9_]*_)?world_map_(?:shot|coverage))[a-z0-9_]*\b"
    )
    helper_item_re = re.compile(
        r"\b(?:const|static)\s+(?:(?:[A-Z0-9_]*_)?M(?:9[7-9]|[1-9]\d{2,})|(?:[A-Z0-9_]*_)?WORLD_MAP_(?:SHOT|COVERAGE))[A-Z0-9_]*\b"
    )
    i = 0
    while i < total_lines:
        if helper_fn_re.search(lines[i]) or helper_item_re.search(lines[i]):
            end_idx = _scan_brace_or_semi_block(i)
            ranges.append((i + 1, min(end_idx + 1, total_lines)))
            i = end_idx + 1
        else:
            i += 1

    # 2. Match arms for DualViewGapEvalM97, WorldMapCoverageAtlas, or M97+/M100+ variants.
    arm_re = re.compile(
        r"ShowcaseKind::(?:DualViewGapEvalM97|WorldMapCoverageAtlas|[A-Za-z0-9_]*M(?:9[7-9]|[1-9]\d{2,})[A-Za-z0-9_]*)\s*=>"
    )
    i = 0
    while i < total_lines:
        if arm_re.search(lines[i]):
            start_ln = i + 1
            brace_bal = 0
            saw_brace = False
            j = i
            while j < total_lines:
                ln = lines[j]
                brace_bal += ln.count("{") - ln.count("}")
                if "{" in ln:
                    saw_brace = True
                if saw_brace and brace_bal <= 0:
                    break
                if not saw_brace and (ln.rstrip().endswith(",") or ln.rstrip().endswith(";")):
                    break
                j += 1
            ranges.append((start_ln, min(j + 1, total_lines)))
            i = j + 1
        else:
            i += 1

    # 3. Eval functions for M97+ and WorldMapShot through EOF (protects all trailing M97+/M100+ beats).
    eval_fn_re = re.compile(
        r"\bfn\s+eval_(?:dual_view_gap_eval_m97_showcase|world_map_coverage_shot|"
        r"[a-z0-9_]*m(?:9[7-9]|[1-9]\d{2,})[a-z0-9_]*)\b"
    )
    for idx, ln in enumerate(lines):
        if eval_fn_re.search(ln):
            ranges.append((idx + 1, total_lines))
            break

    return ranges


def _line_in_ranges(line_no: int, ranges: list[tuple[int, int]]) -> bool:
    return any(s <= line_no <= e for s, e in ranges)


def scan_rust_file_for_hardcoded_pct(
    file_path: Path,
    scope: str = "full",
    live_pct_tokens: set[str] | None = None,
) -> list[str]:
    """
    Scan a Rust client surface file for hardcoded completion/progress/gap `%` strings
    outside comments and `#[cfg(test)]` blocks.
    """
    if not file_path.is_file():
        return [f"[Client Scan] Missing client surface file: {file_path}"]

    source = file_path.read_text(encoding="utf-8")
    sanitized, string_literals = strip_rust_comments_and_tests(source)

    if scope == "showcase_m97_and_worldmap":
        allowed_ranges = _extract_showcase_m97_line_ranges(sanitized)
        if not allowed_ranges:
            return [
                f"[Client Scan] `{file_path.name}` missing M97/WorldMapShot section markers "
                f"(cannot confirm zero hardcoded % in showcase)."
            ]
    else:
        allowed_ranges = None

    violations: list[str] = []
    for line_no, literal in string_literals:
        if allowed_ranges is not None and not _line_in_ranges(line_no, allowed_ranges):
            continue

        matched_tokens: list[str] = []
        for m in _LABELED_COMPLETION_PCT_RE.finditer(literal):
            matched_tokens.append(m.group(0))
        for m in _DECIMAL_PCT_RE.finditer(literal):
            tok = m.group(0)
            if not any(tok in existing for existing in matched_tokens):
                matched_tokens.append(tok)

        if not matched_tokens and live_pct_tokens:
            for tok in sorted(live_pct_tokens):
                if tok in literal:
                    matched_tokens.append(tok)

        if matched_tokens:
            snippet = literal.replace("\n", "\\n")
            if len(snippet) > 120:
                snippet = snippet[:117] + "..."
            violations.append(
                f"[Hardcoded % Drift / 硬编码百分比漂移] {file_path.name}:{line_no} "
                f"matched {matched_tokens!r} in string {snippet!r} — "
                f"must read dynamically from `UnifiedProgressSnapshot` SSOT!"
            )

    return violations


def _expand_consumer_files(rust_crates_dir: Path, globs: tuple[str, ...], def_path: Path) -> list[Path]:
    found: list[Path] = []
    seen: set[Path] = set()
    def_resolved = def_path.resolve() if def_path.exists() else def_path
    for pattern in globs:
        if any(ch in pattern for ch in "*?["):
            matches = sorted(rust_crates_dir.glob(pattern))
        else:
            direct = rust_crates_dir / pattern
            matches = [direct] if direct.is_file() else []
        for p in matches:
            if not p.is_file():
                continue
            rp = p.resolve()
            if rp == def_resolved or rp in seen:
                continue
            seen.add(rp)
            found.append(p)
    return found


def run_static_wiring_audit(
    rust_crates_dir: Path = DEFAULT_RUST_CRATES_DIR,
    specs: tuple[WiringProbeSpec, ...] = WIRING_PROBE_SPECS,
) -> WiringAuditResult:
    """
    Static cross-crate wiring audit (`SYS-12`): verifies whether claimed shipped Rust
    modules are actually referenced in live non-test production code of SimWorld /
    jianghu_client rather than remaining orphaned in standalone modules or bench harnesses.
    """
    entries: list[WiringEntryResult] = []
    file_cache: dict[Path, tuple[str, list[tuple[int, str]]]] = {}

    def _get_sanitized(path: Path) -> tuple[str, list[tuple[int, str]]]:
        if path not in file_cache:
            src = path.read_text(encoding="utf-8", errors="replace")
            file_cache[path] = strip_rust_comments_and_tests(src)
        return file_cache[path]

    for spec in specs:
        def_path = rust_crates_dir / spec.definition_rel
        if not def_path.is_file():
            entries.append(WiringEntryResult(spec=spec, status="MISSING_DEF"))
            continue

        consumers = _expand_consumer_files(rust_crates_dir, spec.consumer_globs, def_path)
        ident_patterns = [
            (sym, re.compile(rf"\b{re.escape(sym)}\b"))
            for sym in spec.symbols
            if "." not in sym
        ]
        literal_symbols = [sym for sym in spec.symbols if "." in sym]

        matched_refs: list[tuple[str, int, str]] = []
        for cpath in consumers:
            sanitized, strings = _get_sanitized(cpath)
            try:
                rel_name = cpath.resolve().relative_to(rust_crates_dir.resolve()).as_posix()
            except ValueError:
                rel_name = cpath.name

            for line_no, line in enumerate(sanitized.splitlines(), start=1):
                for sym, pat in ident_patterns:
                    if pat.search(line):
                        matched_refs.append((rel_name, line_no, sym))
            for line_no, lit in strings:
                for sym in literal_symbols:
                    if sym in lit:
                        matched_refs.append((rel_name, line_no, sym))

        status = "WIRED" if matched_refs else "ORPHANED"
        entries.append(
            WiringEntryResult(
                spec=spec,
                status=status,
                matched_refs=matched_refs,
                scanned_consumer_files=len(consumers),
            )
        )

    wired_count = sum(1 for e in entries if e.status == "WIRED")
    orphaned_count = sum(1 for e in entries if e.status == "ORPHANED")
    missing_def_count = sum(1 for e in entries if e.status == "MISSING_DEF")
    ok = orphaned_count == 0 and missing_def_count == 0
    return WiringAuditResult(
        ok=ok,
        entries=entries,
        wired_count=wired_count,
        orphaned_count=orphaned_count,
        missing_def_count=missing_def_count,
    )


def run_progress_sync_check(
    snapshot_path: Path = DEFAULT_SNAPSHOT_PATH,
    ledger_md_path: Path = DEFAULT_LEDGER_MD_PATH,
    client_src_dir: Path = DEFAULT_CLIENT_SRC_DIR,
    *,
    verify_wiring: bool = False,
    verify_wiring_report_only: bool = False,
    rust_crates_dir: Path = DEFAULT_RUST_CRATES_DIR,
) -> SyncCheckResult:
    """Execute all Progress Unification Anti-Drift gates (plus optional static cross-crate wiring audit)."""
    violations: list[str] = []
    checks_passed: list[str] = []

    # 1. Load & validate UNIFIED_PROGRESS_SNAPSHOT.json
    if not snapshot_path.is_file():
        return SyncCheckResult(
            ok=False,
            violations=[
                f"[Missing SSOT Snapshot / 缺少统一进度快照] {snapshot_path} not found. "
                f"Run `jianghu_bench --unified-progress` first."
            ],
        )

    try:
        raw_snapshot = json.loads(snapshot_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as exc:
        return SyncCheckResult(
            ok=False,
            violations=[f"[Invalid JSON / JSON 解析失败] {snapshot_path}: {exc}"],
        )

    snapshot, schema_errors = _normalize_snapshot(raw_snapshot)
    if schema_errors:
        return SyncCheckResult(ok=False, violations=[f"[Schema] {e}" for e in schema_errors])
    checks_passed.append(
        f"SSOT Snapshot Schema OK ({snapshot['milestone_tag']}, "
        f"{len(snapshot['pillars'])} pillars, hash={snapshot['state_hash_hex']})"
    )

    # 2. Report-70 Zero-Greenwashing & Exact Integer Math Invariants
    inv_errors = verify_report70_invariants(snapshot)
    if inv_errors:
        violations.extend(inv_errors)
    else:
        r = snapshot["rollup"]
        checks_passed.append(
            f"Report-70 Invariants OK (honest={r['honest_overall_bps']} bps / "
            f"{fmt_pct_x10(r['honest_overall_bps'])} < breadth={r['breadth_mean_bps']} bps / "
            f"{fmt_pct_x10(r['breadth_mean_bps'])}, inflation=+{fmt_pct_x10(r['proxy_inflation_bps'])})"
        )

    # 3. JSON <-> Markdown Parity
    if not ledger_md_path.is_file():
        violations.append(f"[Missing Ledger MD / 缺少总账文档] {ledger_md_path} not found.")
    else:
        md_text = ledger_md_path.read_text(encoding="utf-8")
        parity_errors = verify_json_md_parity(snapshot, md_text)
        if parity_errors:
            violations.extend(parity_errors)
        else:
            checks_passed.append(
                f"JSON <-> Markdown Parity OK ({ledger_md_path.name}: "
                f"header, hash={snapshot['state_hash_hex']}, and all {len(snapshot['pillars'])} pillars match 100%)"
            )

    # 4. Zero Hardcoded `%` Drift in Client Surfaces
    r = snapshot["rollup"]
    live_pct_tokens = {
        fmt_pct_x10(r["honest_overall_bps"]),
        fmt_pct_x10(r["unclosed_gap_bps"]),
        fmt_pct_x10(r["breadth_mean_bps"]),
        fmt_pct_x10(r["depth_mean_bps"]),
        fmt_pct_x10(r["worst3_depth_bps"]),
        fmt_pct_x10(r["proxy_inflation_bps"]),
    }
    if "geo_coverage_bps" in snapshot.get("geo", {}):
        live_pct_tokens.add(fmt_pct_x10(snapshot["geo"]["geo_coverage_bps"]))

    client_errors: list[str] = []
    scanned_files: list[str] = []
    for filename, scope in CLIENT_SURFACE_FILES:
        fpath = client_src_dir / filename
        scanned_files.append(f"{filename}({scope})")
        client_errors.extend(scan_rust_file_for_hardcoded_pct(fpath, scope=scope, live_pct_tokens=live_pct_tokens))

    if client_errors:
        violations.extend(client_errors)
    else:
        checks_passed.append(
            f"Client Zero-Hardcoded-% Anti-Drift OK ({', '.join(scanned_files)}: 0 violations)"
        )

    wiring_result: WiringAuditResult | None = None
    if verify_wiring or verify_wiring_report_only:
        wiring_result = run_static_wiring_audit(rust_crates_dir=rust_crates_dir)
        if wiring_result.ok:
            checks_passed.append(
                f"Static Cross-Crate Wiring Audit OK ({wiring_result.wired_count}/{len(wiring_result.entries)} claimed modules wired in live runtime)"
            )
        elif verify_wiring:
            for entry in wiring_result.entries:
                if entry.status != "WIRED":
                    violations.append(
                        f"[Static Wiring Gap / 跨Crate实机接线缺口] `{entry.spec.probe_id}` ({entry.spec.milestone} / {entry.spec.pillar_code}): "
                        f"status={entry.status} — `{entry.spec.definition_rel}` has 0 live runtime refs in {list(entry.spec.consumer_globs)} "
                        f"({entry.spec.label_en})"
                    )

    summary = {
        "milestone_tag": snapshot["milestone_tag"],
        "state_hash_hex": snapshot["state_hash_hex"],
        "honest_overall_bps": r["honest_overall_bps"],
        "honest_overall_pct": fmt_pct_x10(r["honest_overall_bps"]),
        "unclosed_gap_bps": r["unclosed_gap_bps"],
        "breadth_mean_bps": r["breadth_mean_bps"],
        "depth_mean_bps": r["depth_mean_bps"],
        "worst3_depth_bps": r["worst3_depth_bps"],
        "proxy_inflation_bps": r["proxy_inflation_bps"],
        "critical_gap_count": r["critical_gap_count"],
        "high_gap_count": r["high_gap_count"],
        "moderate_gap_count": r["moderate_gap_count"],
        "pillar_count": len(snapshot["pillars"]),
        "scanned_surfaces": scanned_files,
        "violation_count": len(violations),
    }
    if wiring_result is not None:
        summary["wiring_audit"] = wiring_result.to_dict()

    return SyncCheckResult(
        ok=len(violations) == 0,
        violations=violations,
        checks_passed=checks_passed,
        summary=summary,
        wiring=wiring_result,
    )


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=(
            "M101-Unify Progress Anti-Drift Gate (统一进度防漂移门禁): "
            "verifies SSOT JSON<->MD parity, Report-70 zero-greenwashing invariants, "
            "and zero hardcoded completion % in Rust client surfaces."
        )
    )
    parser.add_argument(
        "--snapshot",
        type=Path,
        default=DEFAULT_SNAPSHOT_PATH,
        help="Path to UNIFIED_PROGRESS_SNAPSHOT.json",
    )
    parser.add_argument(
        "--ledger-md",
        type=Path,
        default=DEFAULT_LEDGER_MD_PATH,
        help="Path to M97_GAP_COMPLETION_LEDGER.md",
    )
    parser.add_argument(
        "--client-root",
        type=Path,
        default=DEFAULT_CLIENT_SRC_DIR,
        help="Directory containing Rust client HUD/showcase source files",
    )
    parser.add_argument(
        "--rust-crates-root",
        type=Path,
        default=DEFAULT_RUST_CRATES_DIR,
        help="Path to rust/crates directory for --verify-wiring static cross-crate runtime checks",
    )
    parser.add_argument(
        "--verify-wiring",
        action="store_true",
        help="Run static cross-crate runtime wiring audit and FAIL (exit 1) if any claimed shipped module is orphaned",
    )
    parser.add_argument(
        "--verify-wiring-report-only",
        action="store_true",
        help="Run and print static cross-crate runtime wiring status honestly without failing exit code on orphaned modules",
    )
    parser.add_argument(
        "--json-out",
        type=Path,
        default=None,
        help="Optional path to emit machine-readable gate verdict JSON",
    )
    args = parser.parse_args(argv)

    result = run_progress_sync_check(
        snapshot_path=args.snapshot,
        ledger_md_path=args.ledger_md,
        client_src_dir=args.client_root,
        verify_wiring=args.verify_wiring,
        verify_wiring_report_only=args.verify_wiring_report_only,
        rust_crates_dir=args.rust_crates_root,
    )

    print("=== M101-Unify Progress Anti-Drift Gate (统一进度防漂移门禁) ===")
    for msg in result.checks_passed:
        print(f"  [PASS] {msg}")
    if result.wiring is not None:
        w = result.wiring
        print(
            f"--- Static Cross-Crate Runtime Wiring Audit (跨Crate实机接线审计): "
            f"{w.wired_count}/{len(w.entries)} WIRED, {w.orphaned_count} ORPHANED, {w.missing_def_count} MISSING_DEF ---"
        )
        for entry in w.entries:
            ref_s = (
                f"{entry.matched_refs[0][0]}:{entry.matched_refs[0][1]} ({entry.matched_refs[0][2]}, {len(entry.matched_refs)} refs)"
                if entry.matched_refs
                else "0 live runtime refs"
            )
            print(
                f"  [{entry.status:<11}] {entry.spec.probe_id:<28} | {entry.spec.milestone} | "
                f"{entry.spec.pillar_code:<22} | {ref_s}"
            )
    for err in result.violations:
        print(f"  [FAIL] {err}")

    if args.json_out is not None:
        args.json_out.parent.mkdir(parents=True, exist_ok=True)
        args.json_out.write_text(
            json.dumps(
                {
                    "ok": result.ok,
                    "checks_passed": result.checks_passed,
                    "violations": result.violations,
                    "summary": result.summary,
                    "wiring": result.wiring.to_dict() if result.wiring is not None else None,
                },
                indent=2,
                ensure_ascii=False,
            )
            + "\n",
            encoding="utf-8",
        )

    if result.ok:
        s = result.summary
        print(
            f"VERDICT: PASS (通过) | Milestone={s['milestone_tag']} | "
            f"Honest={s['honest_overall_pct']} ({s['honest_overall_bps']} bps) | "
            f"Hash={s['state_hash_hex']} | 0 drift violations."
        )
        return 0

    print(f"VERDICT: FAIL (未通过) | {len(result.violations)} anti-drift violation(s) detected.")
    return 1


if __name__ == "__main__":
    sys.exit(main())
