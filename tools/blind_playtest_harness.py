#!/usr/bin/env python3
"""
M101 — Independent Human Blind Playtest Protocol Validator, Rubric Scorer & Audit Harness
(M101 独立真人盲测规程校验器、评分引擎与零粉饰审计框架).

Addresses Report-70 High Gap #1 (`DUAL_TRUTH_QA_CRITICS`, M100 baseline 58.0% depth):
  - Enforces strict schema validation, monotonic timestamps, valid 31-region Northern Song IDs
    (1..=31), full 3-mode view coverage (`play_isometric`, `archviz_dev`, `world_map_atlas`),
    and minimum session duration (`>= 600` sec) for independent human playtests.
  - Enforces Report-70 Law 1 Zero-Greenwashing & Anti-Spoofing:
      * Rejects ANY session claiming `participant_kind == "independent_human"` if `tester_id`
        matches bot/agent/dev-self patterns OR lacks strict boolean `blind_unassisted: true`
        and `first_exposure: true` attestations.
      * Guarantees `synthetic_harness_dryrun` sessions NEVER increment `independent_human_sessions`.
  - Pure stdlib Python only, 100% deterministic (zero wall-clock timestamps or RNG in output),
    and strictly writes scratch outputs to `E:\\tmp\\jianghu` (zero writes to C: or D:).

# Usage (English CLI):
#     python tools/blind_playtest_harness.py --validate-session <path.json>
#     python tools/blind_playtest_harness.py --ingest-telemetry <telemetry.json> [--require-human-eligible]
#     python tools/blind_playtest_harness.py --dry-run-synthetic
#     python tools/blind_playtest_harness.py --audit
"""

from __future__ import annotations

import argparse
import copy
import hashlib
import json
import math
import re
import statistics
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

# Ensure clean UTF-8 output under Windows PowerShell / piped stdout.
sys.stdout.reconfigure(encoding="utf-8", errors="replace")
sys.stderr.reconfigure(encoding="utf-8", errors="replace")

REPO_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_PLAYTESTS_DIR = REPO_ROOT / "reports" / "playtests"
DEFAULT_SYNTHETIC_OUT = Path(r"E:\tmp\jianghu\m101_synthetic_playtest.json")
DEFAULT_AUDIT_OUT = REPO_ROOT / "reports" / "bevy_showcase" / "M101_BLIND_PLAYTEST_HARNESS_AUDIT.md"

SCHEMA_VERSION = 1

CLIENT_TELEMETRY_SCHEMA_VERSION = 1
CLIENT_TELEMETRY_FORMAT = "client_telemetry_v1"
CLIENT_TELEMETRY_REQUIRED_PARTICIPANT_KIND = "synthetic_harness_dryrun"

VALID_DEFAULT_LOCALES: tuple[str, ...] = (
    "zh",
    "bilingual",
    "en",
)

VALID_CLIENT_VIEW_MODES: tuple[str, ...] = (
    "iso_play",
    "archviz_dev",
    "world_map_atlas",
)

CLIENT_VIEW_MODE_TO_SESSION_MODE: dict[str, str] = {
    "iso_play": "play_isometric",
    "archviz_dev": "archviz_dev",
    "world_map_atlas": "world_map_atlas",
}

MIN_HUMAN_FRAME_COUNT = 1800

VALID_PARTICIPANT_KINDS: tuple[str, ...] = (
    "independent_human",
    "synthetic_harness_dryrun",
)

REQUIRED_VIEW_MODES: tuple[str, ...] = (
    "play_isometric",
    "archviz_dev",
    "world_map_atlas",
)

VALID_SEVERITIES: tuple[str, ...] = ("P0", "P1", "P2")
SEVERITY_PENALTIES: dict[str, int] = {"P0": 25, "P1": 10, "P2": 3}

VALID_PHASES: tuple[str, ...] = (
    "onboarding_iso_cutaway",
    "archviz_dev_camera",
    "world_atlas_navigation",
    "combat_boss_readability",
    "culinary_bounty_economy",
    "debrief_sus_triage",
)

VALID_TASK_IDS: tuple[str, ...] = (
    "task_iso_onboarding_walk",
    "task_iso_cutaway_interior",
    "task_f10_archviz_toggle",
    "task_archviz_camera_controls",
    "task_atlas_core_travel",
    "task_atlas_outer_travel",
    "task_combat_deck_cycle",
    "task_boss_encounter_readability",
    "task_culinary_loop",
    "task_bounty_economy_loop",
    "task_debrief_sus_complete",
)

VALID_FRICTION_CATEGORIES: tuple[str, ...] = (
    "onboarding_hud",
    "iso_cutaway",
    "archviz_toggle",
    "camera_controls",
    "world_atlas",
    "region_streaming",
    "combat_deck",
    "boss_readability",
    "culinary_loop",
    "bounty_economy",
    "localization",
    "performance_stability",
)

MIN_REGION_ID = 1
MAX_REGION_ID = 31
CORE_REGION_MAX = 13

MIN_HUMAN_DURATION_SEC = 600
MAX_SESSION_DURATION_SEC = 14_400

MIN_HUMAN_COHORT_SESSIONS = 3
MIN_TAIL_SUS_SCORE = 68.0
MIN_MEAN_ERGONOMICS_SCORE = 75.0

# Canonical 31 Northern Song regions matching `WorldRegionId` (0..=30 -> 1..=31) in
# `rust/crates/jianghu_world/src/settlement.rs`.
SONG_REGIONS: dict[int, tuple[str, str, str, str]] = {
    1: ("QingheTown", "Qinghe Town", "清河镇", "core"),
    2: ("HerbValley", "Herb Valley", "西山药谷", "core"),
    3: ("SouthFishery", "South Fishery", "南岸渔港", "core"),
    4: ("NorthernFrontier", "Northern Frontier", "北境关隘", "core"),
    5: ("WudangPeak", "Mount Wudang", "武当山", "core"),
    6: ("BianjingMetro", "Bianjing Capital", "汴京御街", "core"),
    7: ("WindcliffCitadel", "Windcliff Citadel", "听风悬城", "core"),
    8: ("QilianWilds", "Qilian Desert", "祁连大漠", "core"),
    9: ("SuzhouPeachTerrace", "Suzhou Terrace", "姑苏桃花坞", "core"),
    10: ("HuashanPrecipice", "Mount Hua", "西岳华山", "core"),
    11: ("EmeiCloudSummit", "Mount Emei", "峨眉金顶", "core"),
    12: ("QuanzhouPort", "Quanzhou Port", "泉州刺桐港", "core"),
    13: ("SongshanShaolin", "Shaolin Temple", "嵩山少林", "core"),
    14: ("LinanWestLake", "Lin'an West Lake", "临安西湖", "outer_macro"),
    15: ("ChengduBrocade", "Chengdu Brocade", "成都锦官", "outer_macro"),
    16: ("DunhuangMogao", "Dunhuang Mogao", "河西敦煌", "outer_macro"),
    17: ("LuoyangLongmen", "Luoyang Longmen", "洛阳龙门", "outer_macro"),
    18: ("YangzhouCanal", "Yangzhou Canal", "扬州运河", "outer_macro"),
    19: ("YanyunPass", "Yanyun Pass", "燕云雄关", "outer_macro"),
    20: ("GuangzhouFanfang", "Guangzhou Fanfang", "广州番坊", "outer_macro"),
    21: ("TaishanAscent", "Mount Tai", "东岳泰山", "outer_macro"),
    22: ("HengshanYuelu", "Yuelu Academy", "南岳岳麓", "outer_macro"),
    23: ("JianmenPass", "Jianmen Pass", "剑门雄关", "outer_macro"),
    24: ("BaidiThreeGorges", "Baidi Three Gorges", "白帝夔门", "outer_macro"),
    25: ("JingdezhenKiln", "Jingdezhen Kilns", "景德御窑", "outer_macro"),
    26: ("WuchangYellowCrane", "Yellow Crane Tower", "武昌黄鹤楼", "outer_macro"),
    27: ("LushanWhiteDeer", "Lushan White Deer", "庐山白鹿洞", "outer_macro"),
    28: ("BianheCanalLock", "Bianhe Canal Lock", "汴河运河大闸", "outer_macro"),
    29: ("CangzhouSaltGranary", "Cangzhou Salt Granary", "沧州御河盐仓", "outer_macro"),
    30: ("LuzhouTeaPost", "Luzhou Tea Post", "庐州茶马驿城", "outer_macro"),
    31: ("ZigongSaltWell", "Zigong Salt Well", "自贡卓筒盐井", "outer_macro"),
}

_SESSION_ID_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]{2,63}$")
_TESTER_ID_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]{2,63}$")
_COMMIT_HASH_RE = re.compile(r"^[0-9a-fA-F]{7,40}$")
_SHA256_HEX_RE = re.compile(r"^[0-9a-fA-F]{64}$")

# Anti-greenwashing token & substring denylists for `independent_human` tester IDs.
_FORBIDDEN_TESTER_TOKENS: frozenset[str] = frozenset(
    {
        "bot",
        "agent",
        "ai",
        "llm",
        "gpt",
        "claude",
        "gemini",
        "codex",
        "copilot",
        "antigravity",
        "swarm",
        "synthetic",
        "dryrun",
        "harness",
        "script",
        "auto",
        "automated",
        "ci",
        "mock",
        "fake",
        "dummy",
        "simulator",
        "stub",
        "crawler",
        "probe",
        "dev",
        "developer",
        "author",
        "owner",
        "self",
        "internal",
        "maintainer",
        "admin",
        "root",
        "coordinator",
        "verifier",
        "engineer",
        "studio",
        "myself",
    }
)

_FORBIDDEN_TESTER_SUBSTRINGS: tuple[str, ...] = (
    "bot",
    "agent",
    "llm",
    "codex",
    "claude",
    "gemini",
    "copilot",
    "antigravity",
    "synthetic",
    "dryrun",
    "dry_run",
    "dry-run",
    "harness",
    "developer",
    "devself",
    "dev_self",
    "dev-self",
    "selftest",
    "self_test",
    "self-test",
    "autotest",
    "auto_test",
    "auto-test",
    "maintainer",
    "coordinator",
    "verifier",
    "mock",
    "fake",
    "dummy",
)

_FORBIDDEN_HUMAN_SESSION_SUBSTRINGS: tuple[str, ...] = (
    "synthetic",
    "dryrun",
    "dry_run",
    "dry-run",
    "mock",
    "fake",
    "bot",
    "spoof",
)


@dataclass(frozen=True)
class SessionScore:
    session_id: str
    participant_kind: str
    tester_id: str
    build_commit: str
    duration_sec: int
    counts_toward_human_gate: bool
    sus_score_0_100: float
    tasks_completed_count: int
    tasks_total_count: int
    task_completion_pct: float
    unique_regions: tuple[int, ...]
    unique_core_regions: tuple[int, ...]
    unique_outer_regions: tuple[int, ...]
    region_coverage_bps: int
    region_breadth_pct: float
    view_modes_tested: tuple[str, ...]
    p0_count: int
    p1_count: int
    p2_count: int
    friction_penalty: int
    ergonomics_score_0_100: float
    p1_hotspots: tuple[tuple[str, int], ...]


@dataclass
class ValidationResult:
    ok: bool
    source: str
    errors: list[str] = field(default_factory=list)
    score: SessionScore | None = None


@dataclass(frozen=True)
class ClientTelemetrySummary:
    format: str
    schema_version: int
    participant_kind: str
    headless: bool
    build_commit: str
    duration_sec: int
    frame_count: int
    frame_time_p50_us: int
    frame_time_p95_us: int
    default_locale: str
    regions_visited: tuple[int, ...]
    unique_regions: tuple[int, ...]
    view_modes_used: tuple[str, ...]
    session_view_modes: tuple[str, ...]
    options_opened_count: int
    world_map_opened_count: int
    combat_encounters: int
    friction_marker_count: int
    eligible_for_human_promotion: bool
    promotion_blockers: tuple[str, ...]


@dataclass
class TelemetryValidationResult:
    ok: bool
    source: str
    errors: list[str] = field(default_factory=list)
    summary: ClientTelemetrySummary | None = None


@dataclass(frozen=True)
class NegativeControlOutcome:
    control_id: str
    description_en: str
    description_zh: str
    passed: bool
    detail: str


@dataclass
class CohortAuditSummary:
    build_commit: str
    harness_status: str
    human_gate_status: str
    independent_human_sessions: int
    synthetic_dryruns_verified: int
    rejected_sessions: int
    human_scores: list[SessionScore]
    synthetic_scores: list[SessionScore]
    rejected_records: list[ValidationResult]
    human_sus_mean: float | None
    human_sus_median: float | None
    human_sus_worst: float | None
    human_ergonomics_mean: float | None
    human_ergonomics_worst: float | None
    human_p0_total: int
    human_p1_total: int
    human_p2_total: int
    human_repeated_p1_hotspots: list[tuple[str, int, int]]
    human_unique_regions: tuple[int, ...]
    human_core_regions: tuple[int, ...]
    human_outer_regions: tuple[int, ...]
    human_region_coverage_bps: int
    negative_controls: list[NegativeControlOutcome]
    audit_state_hash_hex: str
    telemetry_intake_ready: bool = False
    telemetry_negative_controls: list[NegativeControlOutcome] = field(default_factory=list)


def _is_strict_int(v: Any) -> bool:
    return isinstance(v, int) and not isinstance(v, bool)


def _is_strict_bool(v: Any) -> bool:
    return isinstance(v, bool)


def _is_strict_number(v: Any) -> bool:
    return isinstance(v, (int, float)) and not isinstance(v, bool) and math.isfinite(float(v))


def _split_identifier_tokens(ident: str) -> list[str]:
    """Split snake_case, kebab-case, dotted, or CamelCase identifiers into lowercase tokens."""
    camel_split = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", ident)
    return [tok for tok in re.split(r"[^a-z0-9]+", camel_split.lower()) if tok]


_FORBIDDEN_NUMBERED_TOKEN_RE = re.compile(
    r"^(?:bot|agent|ai|llm|gpt|ci|dev|self|auto|author|owner|admin|root|mock|fake|sim)\d+$"
)


def detect_spoofed_human_tester_id(tester_id: str) -> str | None:
    """
    Return a human-readable rejection reason if `tester_id` matches a bot, AI agent,
    synthetic harness, or developer-self pattern; return `None` if clean.
    """
    low = tester_id.strip().lower()
    tokens = _split_identifier_tokens(tester_id)
    for tok in tokens:
        if tok in _FORBIDDEN_TESTER_TOKENS or _FORBIDDEN_NUMBERED_TOKEN_RE.fullmatch(tok):
            return f"forbidden token `{tok}` in tester_id `{tester_id}`"
    for sub in _FORBIDDEN_TESTER_SUBSTRINGS:
        if sub in low:
            return f"forbidden pattern `{sub}` in tester_id `{tester_id}`"
    return None


def compute_sus_from_answers(answers_1_5: list[int]) -> float:
    """Exact Brooke (1996) 10-item System Usability Scale (0.0..=100.0)."""
    if len(answers_1_5) != 10:
        raise ValueError("SUS answers must contain exactly 10 integer items.")
    total = 0
    for idx, ans in enumerate(answers_1_5):
        if not _is_strict_int(ans) or not (1 <= ans <= 5):
            raise ValueError(f"SUS item {idx + 1} must be an integer in 1..=5, got {ans!r}.")
        if idx % 2 == 0:
            total += ans - 1
        else:
            total += 5 - ans
    return round(total * 2.5, 2)


def detect_git_short_commit(repo_root: Path = REPO_ROOT) -> str:
    """Deterministically read the current repo short commit hash (fallback: `000000000000`)."""
    try:
        proc = subprocess.run(
            ["git", "-C", str(repo_root), "rev-parse", "--short=12", "HEAD"],
            capture_output=True,
            text=True,
            check=False,
            timeout=5,
        )
        candidate = proc.stdout.strip()
        if proc.returncode == 0 and _COMMIT_HASH_RE.fullmatch(candidate):
            return candidate.lower()
    except OSError:
        pass
    return "000000000000"


def validate_session_dict(raw: Any, source: str = "<memory>") -> ValidationResult:
    """
    Strictly validate a playtest session payload against `docs/BLIND_PLAYTEST_PROTOCOL.md` v1
    and Report-70 Law 1 anti-greenwashing rules.
    """
    errors: list[str] = []
    if not isinstance(raw, dict):
        return ValidationResult(
            ok=False,
            source=source,
            errors=["[Schema] Session root must be a JSON object (会话根节点必须为 JSON 对象)."],
        )

    # 1. Core scalar fields
    schema_version = raw.get("schema_version")
    if not _is_strict_int(schema_version) or schema_version != SCHEMA_VERSION:
        errors.append(
            f"[Schema] `schema_version` must be integer {SCHEMA_VERSION}, got {schema_version!r}."
        )

    session_id = raw.get("session_id")
    if not isinstance(session_id, str) or not _SESSION_ID_RE.fullmatch(session_id):
        errors.append(
            f"[Schema] `session_id` must match `{_SESSION_ID_RE.pattern}`, got {session_id!r}."
        )

    participant_kind = raw.get("participant_kind")
    if not isinstance(participant_kind, str) or participant_kind not in VALID_PARTICIPANT_KINDS:
        errors.append(
            f"[Schema] `participant_kind` must strictly be one of {VALID_PARTICIPANT_KINDS}, "
            f"got {participant_kind!r}."
        )

    tester_id = raw.get("tester_id")
    if not isinstance(tester_id, str) or not _TESTER_ID_RE.fullmatch(tester_id):
        errors.append(
            f"[Schema] `tester_id` must match `{_TESTER_ID_RE.pattern}`, got {tester_id!r}."
        )

    blind_unassisted = raw.get("blind_unassisted")
    if not _is_strict_bool(blind_unassisted):
        errors.append(
            f"[Attestation] `blind_unassisted` must be a strict boolean, got {blind_unassisted!r}."
        )

    first_exposure = raw.get("first_exposure")
    if not _is_strict_bool(first_exposure):
        errors.append(
            f"[Attestation] `first_exposure` must be a strict boolean, got {first_exposure!r}."
        )

    build_commit = raw.get("build_commit")
    if not isinstance(build_commit, str) or not _COMMIT_HASH_RE.fullmatch(build_commit):
        errors.append(
            f"[Schema] `build_commit` must be a 7..40 hex git hash, got {build_commit!r}."
        )

    duration_sec = raw.get("duration_sec")
    duration_valid = False
    if not _is_strict_int(duration_sec) or not (1 <= duration_sec <= MAX_SESSION_DURATION_SEC):
        errors.append(
            f"[Schema] `duration_sec` must be an integer in 1..={MAX_SESSION_DURATION_SEC}, "
            f"got {duration_sec!r}."
        )
    else:
        duration_valid = True

    notes = raw.get("notes")
    if not isinstance(notes, str):
        errors.append(f"[Schema] `notes` must be a string, got {type(notes).__name__}.")

    facilitator_id = raw.get("facilitator_id")
    if facilitator_id is not None:
        if not isinstance(facilitator_id, str) or not _TESTER_ID_RE.fullmatch(facilitator_id):
            errors.append(
                f"[Schema] Optional `facilitator_id` must match `{_TESTER_ID_RE.pattern}`, "
                f"got {facilitator_id!r}."
            )

    recording_sha256 = raw.get("recording_sha256")
    if recording_sha256 is not None:
        if not isinstance(recording_sha256, str) or not (
            _SHA256_HEX_RE.fullmatch(recording_sha256)
            or (
                participant_kind == "synthetic_harness_dryrun"
                and recording_sha256 == "synthetic_no_video_recording"
            )
        ):
            errors.append(
                "[Schema] Optional `recording_sha256` must be a 64-char hex SHA-256 "
                "(or `synthetic_no_video_recording` for synthetic dry-runs)."
            )

    # 2. Strict Anti-Greenwashing & Blinding Attestation Checks
    if participant_kind == "independent_human":
        if blind_unassisted is not True:
            errors.append(
                "[Anti-Greenwashing] `independent_human` session REJECTED: "
                "`blind_unassisted` must strictly be `true` (独立真人盲测必须声明无协助盲测)."
            )
        if first_exposure is not True:
            errors.append(
                "[Anti-Greenwashing] `independent_human` session REJECTED: "
                "`first_exposure` must strictly be `true` (独立真人盲测必须声明首次接触)."
            )
        if duration_valid and duration_sec < MIN_HUMAN_DURATION_SEC:
            errors.append(
                f"[Duration] `independent_human` session requires `duration_sec >= {MIN_HUMAN_DURATION_SEC}` "
                f"(10 min floor), got {duration_sec}s."
            )
        if isinstance(tester_id, str):
            spoof_reason = detect_spoofed_human_tester_id(tester_id)
            if spoof_reason is not None:
                errors.append(
                    f"[Anti-Greenwashing] `independent_human` session REJECTED: {spoof_reason} "
                    "(禁止使用机器人/代理/开发者自测ID冒充独立真人)."
                )
        if isinstance(session_id, str):
            sid_low = session_id.lower()
            for bad_sub in _FORBIDDEN_HUMAN_SESSION_SUBSTRINGS:
                if bad_sub in sid_low:
                    errors.append(
                        f"[Anti-Greenwashing] `independent_human` session REJECTED: "
                        f"`session_id` `{session_id}` contains forbidden token `{bad_sub}`."
                    )
                    break
        if isinstance(facilitator_id, str) and isinstance(tester_id, str):
            if facilitator_id.strip().lower() == tester_id.strip().lower():
                errors.append(
                    "[Anti-Greenwashing] `independent_human` session REJECTED: "
                    "`facilitator_id` cannot equal `tester_id` (self-facilitation violates blinding)."
                )
        if isinstance(notes, str) and not notes.strip():
            errors.append(
                "[Schema] `independent_human` session requires non-empty debrief `notes`."
            )
    elif participant_kind == "synthetic_harness_dryrun":
        if blind_unassisted is not False or first_exposure is not False:
            errors.append(
                "[Anti-Greenwashing] `synthetic_harness_dryrun` MUST set both "
                "`blind_unassisted: false` and `first_exposure: false`."
            )

    # 3. `regions_visited` (valid 1..=31 IDs + monotonic timestamps)
    regions_visited = raw.get("regions_visited")
    if not isinstance(regions_visited, list) or len(regions_visited) == 0:
        errors.append("[Regions] `regions_visited` must be a non-empty list of region visit records.")
    else:
        prev_ts: int | None = None
        for idx, entry in enumerate(regions_visited):
            if not isinstance(entry, dict):
                errors.append(f"[Regions] `regions_visited[{idx}]` must be an object.")
                continue
            rid = entry.get("region_id")
            if not _is_strict_int(rid) or not (MIN_REGION_ID <= rid <= MAX_REGION_ID):
                errors.append(
                    f"[Regions] `regions_visited[{idx}].region_id` out of range: {rid!r} "
                    f"(must be integer in {MIN_REGION_ID}..={MAX_REGION_ID})."
                )
            ts = entry.get("timestamp_sec")
            if not _is_strict_int(ts) or ts < 0:
                errors.append(
                    f"[Timestamp] `regions_visited[{idx}].timestamp_sec` must be integer >= 0, got {ts!r}."
                )
            else:
                if duration_valid and ts > duration_sec:
                    errors.append(
                        f"[Timestamp] `regions_visited[{idx}].timestamp_sec` ({ts}) exceeds `duration_sec` ({duration_sec})."
                    )
                if prev_ts is not None and ts < prev_ts:
                    errors.append(
                        f"[Timestamp Non-Monotonic] `regions_visited[{idx}].timestamp_sec` ({ts}) < previous ({prev_ts})."
                    )
                prev_ts = ts
            dwell = entry.get("dwell_sec")
            if not _is_strict_int(dwell) or dwell < 0 or (duration_valid and dwell > duration_sec):
                errors.append(
                    f"[Regions] `regions_visited[{idx}].dwell_sec` must be integer in 0..=duration_sec, got {dwell!r}."
                )

    # 4. `view_modes_tested` (must cover ALL 3 canonical view modes)
    view_modes_tested = raw.get("view_modes_tested")
    if not isinstance(view_modes_tested, list) or len(view_modes_tested) == 0:
        errors.append("[View-Mode Coverage] `view_modes_tested` must be a non-empty list.")
    else:
        seen_modes: set[str] = set()
        for idx, vm in enumerate(view_modes_tested):
            if not isinstance(vm, str) or vm not in REQUIRED_VIEW_MODES:
                errors.append(
                    f"[View-Mode Coverage] Invalid view mode `view_modes_tested[{idx}]`: {vm!r} "
                    f"(expected one of {REQUIRED_VIEW_MODES})."
                )
            elif vm in seen_modes:
                errors.append(f"[View-Mode Coverage] Duplicate view mode in `view_modes_tested`: {vm!r}.")
            else:
                seen_modes.add(vm)
        missing_modes = [m for m in REQUIRED_VIEW_MODES if m not in seen_modes]
        if missing_modes:
            errors.append(
                f"[View-Mode Coverage] Missing required view modes: {missing_modes} "
                f"(all 3 modes {list(REQUIRED_VIEW_MODES)} are mandatory)."
            )

    # 5. `tasks_completed` (known tasks, valid phases, monotonic timestamps, unassisted guard)
    tasks_completed = raw.get("tasks_completed")
    if not isinstance(tasks_completed, list) or len(tasks_completed) == 0:
        errors.append("[Tasks] `tasks_completed` must be a non-empty list of rubric task records.")
    else:
        prev_task_ts: int | None = None
        seen_task_ids: set[str] = set()
        for idx, task in enumerate(tasks_completed):
            if not isinstance(task, dict):
                errors.append(f"[Tasks] `tasks_completed[{idx}]` must be an object.")
                continue
            tid = task.get("task_id")
            if not isinstance(tid, str) or tid not in VALID_TASK_IDS:
                errors.append(
                    f"[Tasks] `tasks_completed[{idx}].task_id` invalid: {tid!r} "
                    f"(expected canonical protocol task ID)."
                )
            elif tid in seen_task_ids:
                errors.append(f"[Tasks] Duplicate `task_id` in `tasks_completed`: {tid!r}.")
            else:
                seen_task_ids.add(tid)

            phase = task.get("phase")
            if not isinstance(phase, str) or phase not in VALID_PHASES:
                errors.append(
                    f"[Tasks] `tasks_completed[{idx}].phase` invalid: {phase!r} "
                    f"(expected one of {VALID_PHASES})."
                )

            ts = task.get("timestamp_sec")
            if not _is_strict_int(ts) or ts < 0:
                errors.append(
                    f"[Timestamp] `tasks_completed[{idx}].timestamp_sec` must be integer >= 0, got {ts!r}."
                )
            else:
                if duration_valid and ts > duration_sec:
                    errors.append(
                        f"[Timestamp] `tasks_completed[{idx}].timestamp_sec` ({ts}) exceeds `duration_sec` ({duration_sec})."
                    )
                if prev_task_ts is not None and ts < prev_task_ts:
                    errors.append(
                        f"[Timestamp Non-Monotonic] `tasks_completed[{idx}].timestamp_sec` ({ts}) < previous ({prev_task_ts})."
                    )
                prev_task_ts = ts

            completed = task.get("completed")
            if not _is_strict_bool(completed):
                errors.append(
                    f"[Tasks] `tasks_completed[{idx}].completed` must be boolean, got {completed!r}."
                )

            unassisted = task.get("unassisted")
            if not _is_strict_bool(unassisted):
                errors.append(
                    f"[Tasks] `tasks_completed[{idx}].unassisted` must be boolean, got {unassisted!r}."
                )
            elif participant_kind == "independent_human" and unassisted is False:
                errors.append(
                    f"[Anti-Greenwashing] `independent_human` session REJECTED: "
                    f"`tasks_completed[{idx}]` (`{tid}`) has `unassisted: false` (assisted task contradicts blind session)."
                )

    # 6. `friction_events` (valid region 1..=31, monotonic timestamps, severity taxonomy)
    friction_events = raw.get("friction_events")
    if not isinstance(friction_events, list):
        errors.append("[Friction] `friction_events` must be a JSON array (may be empty).")
    else:
        prev_fr_ts: int | None = None
        seen_ev_ids: set[str] = set()
        for idx, ev in enumerate(friction_events):
            if not isinstance(ev, dict):
                errors.append(f"[Friction] `friction_events[{idx}]` must be an object.")
                continue
            ev_id = ev.get("event_id")
            if not isinstance(ev_id, str) or not ev_id.strip():
                errors.append(f"[Friction] `friction_events[{idx}].event_id` must be a non-empty string.")
            elif ev_id in seen_ev_ids:
                errors.append(f"[Friction] Duplicate `event_id` in `friction_events`: {ev_id!r}.")
            else:
                seen_ev_ids.add(ev_id)

            ts = ev.get("timestamp_sec")
            if not _is_strict_int(ts) or ts < 0:
                errors.append(
                    f"[Timestamp] `friction_events[{idx}].timestamp_sec` must be integer >= 0, got {ts!r}."
                )
            else:
                if duration_valid and ts > duration_sec:
                    errors.append(
                        f"[Timestamp] `friction_events[{idx}].timestamp_sec` ({ts}) exceeds `duration_sec` ({duration_sec})."
                    )
                if prev_fr_ts is not None and ts < prev_fr_ts:
                    errors.append(
                        f"[Timestamp Non-Monotonic] `friction_events[{idx}].timestamp_sec` ({ts}) < previous ({prev_fr_ts})."
                    )
                prev_fr_ts = ts

            rid = ev.get("region_id")
            if not _is_strict_int(rid) or not (MIN_REGION_ID <= rid <= MAX_REGION_ID):
                errors.append(
                    f"[Regions] `friction_events[{idx}].region_id` out of range: {rid!r} "
                    f"(must be integer in {MIN_REGION_ID}..={MAX_REGION_ID})."
                )

            vm = ev.get("view_mode")
            if not isinstance(vm, str) or vm not in REQUIRED_VIEW_MODES:
                errors.append(
                    f"[Friction] `friction_events[{idx}].view_mode` invalid: {vm!r} "
                    f"(expected one of {REQUIRED_VIEW_MODES})."
                )

            sev = ev.get("severity")
            if not isinstance(sev, str) or sev not in VALID_SEVERITIES:
                errors.append(
                    f"[Friction] `friction_events[{idx}].severity` must be in {VALID_SEVERITIES}, got {sev!r}."
                )

            cat = ev.get("category")
            if not isinstance(cat, str) or cat not in VALID_FRICTION_CATEGORIES:
                errors.append(
                    f"[Friction] `friction_events[{idx}].category` invalid: {cat!r} "
                    f"(expected one of {VALID_FRICTION_CATEGORIES})."
                )

            summary = ev.get("summary")
            if not isinstance(summary, str) or not summary.strip():
                errors.append(f"[Friction] `friction_events[{idx}].summary` must be a non-empty string.")

            rec = ev.get("recovered_unassisted")
            if not _is_strict_bool(rec):
                errors.append(
                    f"[Friction] `friction_events[{idx}].recovered_unassisted` must be boolean, got {rec!r}."
                )

    # 7. `sus_score_0_100` (and optional `sus_answers_1_5` exact parity)
    sus = raw.get("sus_score_0_100")
    if not _is_strict_number(sus) or not (0.0 <= float(sus) <= 100.0):
        errors.append(
            f"[SUS] `sus_score_0_100` must be a finite number in 0.0..=100.0, got {sus!r}."
        )
    elif "sus_answers_1_5" in raw and raw["sus_answers_1_5"] is not None:
        answers = raw["sus_answers_1_5"]
        if not isinstance(answers, list) or len(answers) != 10:
            errors.append("[SUS] Optional `sus_answers_1_5` must be a 10-element integer list in 1..=5.")
        else:
            try:
                expected_sus = compute_sus_from_answers(answers)
            except ValueError as exc:
                errors.append(f"[SUS] Invalid `sus_answers_1_5`: {exc}")
            else:
                if abs(float(sus) - expected_sus) > 1e-6:
                    errors.append(
                        f"[SUS Parity] `sus_score_0_100` ({sus}) != Brooke formula result ({expected_sus}) "
                        f"for `sus_answers_1_5`."
                    )

    # 8. Optional `client_telemetry` provenance block (attached by `record_human_playtest.py`)
    client_telemetry = raw.get("client_telemetry")
    if client_telemetry is not None:
        if not isinstance(client_telemetry, dict):
            errors.append("[Telemetry] Optional `client_telemetry` must be a JSON object.")
        else:
            ct_fmt = client_telemetry.get("format")
            if ct_fmt != CLIENT_TELEMETRY_FORMAT:
                errors.append(
                    f"[Telemetry] `client_telemetry.format` must be `{CLIENT_TELEMETRY_FORMAT}`, got {ct_fmt!r}."
                )
            ct_ver = client_telemetry.get("schema_version")
            if not _is_strict_int(ct_ver) or ct_ver != CLIENT_TELEMETRY_SCHEMA_VERSION:
                errors.append(
                    f"[Telemetry] `client_telemetry.schema_version` must be {CLIENT_TELEMETRY_SCHEMA_VERSION}, "
                    f"got {ct_ver!r}."
                )
            ct_src_pk = client_telemetry.get("source_participant_kind")
            if ct_src_pk != CLIENT_TELEMETRY_REQUIRED_PARTICIPANT_KIND:
                errors.append(
                    "[Anti-Greenwashing] `client_telemetry.source_participant_kind` must be "
                    f"`{CLIENT_TELEMETRY_REQUIRED_PARTICIPANT_KIND}`, got {ct_src_pk!r}."
                )
            ct_headless = client_telemetry.get("headless")
            if not _is_strict_bool(ct_headless):
                errors.append(
                    f"[Telemetry] `client_telemetry.headless` must be boolean, got {ct_headless!r}."
                )
            elif participant_kind == "independent_human" and ct_headless is True:
                errors.append(
                    "[Anti-Greenwashing] `independent_human` session REJECTED: "
                    "`client_telemetry.headless` is `true` (headless traces cannot certify human play)."
                )
            ct_frames = client_telemetry.get("frame_count")
            if not _is_strict_int(ct_frames) or ct_frames < 1:
                errors.append(
                    f"[Telemetry] `client_telemetry.frame_count` must be integer >= 1, got {ct_frames!r}."
                )
            elif participant_kind == "independent_human" and ct_frames < MIN_HUMAN_FRAME_COUNT:
                errors.append(
                    "[Anti-Greenwashing] `independent_human` session REJECTED: "
                    f"`client_telemetry.frame_count` ({ct_frames}) < {MIN_HUMAN_FRAME_COUNT}."
                )
            ct_p50 = client_telemetry.get("frame_time_p50_us")
            ct_p95 = client_telemetry.get("frame_time_p95_us")
            if not _is_strict_int(ct_p50) or ct_p50 <= 0:
                errors.append(
                    f"[Telemetry Percentile] `client_telemetry.frame_time_p50_us` must be integer > 0, got {ct_p50!r}."
                )
            if not _is_strict_int(ct_p95) or ct_p95 <= 0:
                errors.append(
                    f"[Telemetry Percentile] `client_telemetry.frame_time_p95_us` must be integer > 0, got {ct_p95!r}."
                )
            if _is_strict_int(ct_p50) and _is_strict_int(ct_p95) and ct_p50 > 0 and ct_p95 > 0 and ct_p50 > ct_p95:
                errors.append(
                    "[Telemetry Percentile] Inverted frame-time percentile in `client_telemetry`: "
                    f"frame_time_p50_us ({ct_p50}) > frame_time_p95_us ({ct_p95})."
                )
            ct_loc = client_telemetry.get("default_locale")
            if not isinstance(ct_loc, str) or ct_loc not in VALID_DEFAULT_LOCALES:
                errors.append(
                    f"[Telemetry] `client_telemetry.default_locale` must be in {VALID_DEFAULT_LOCALES}, "
                    f"got {ct_loc!r}."
                )
            for cnt_key in ("options_opened_count", "world_map_opened_count", "combat_encounters"):
                cnt_val = client_telemetry.get(cnt_key)
                if not _is_strict_int(cnt_val) or cnt_val < 0:
                    errors.append(
                        f"[Telemetry] `client_telemetry.{cnt_key}` must be integer >= 0, got {cnt_val!r}."
                    )
            ct_sha = client_telemetry.get("telemetry_sha256")
            if ct_sha is not None and (not isinstance(ct_sha, str) or not _SHA256_HEX_RE.fullmatch(ct_sha)):
                errors.append(
                    "[Telemetry] Optional `client_telemetry.telemetry_sha256` must be a 64-char hex SHA-256."
                )

    if errors:
        return ValidationResult(ok=False, source=source, errors=errors, score=None)

    score = score_valid_session(raw)
    return ValidationResult(ok=True, source=source, errors=[], score=score)


def derive_session_view_modes(view_modes_used: list[str], world_map_opened_count: int) -> tuple[str, ...]:
    """
    Map live client camera mode tags (`iso_play`, `archviz_dev`, optional `world_map_atlas`) plus
    `[M]` *舆图大观* open count into canonical blind-playtest session `view_modes_tested`.
    """
    mapped_set: set[str] = set()
    for mode in view_modes_used:
        canonical = CLIENT_VIEW_MODE_TO_SESSION_MODE.get(mode)
        if canonical is not None:
            mapped_set.add(canonical)
    if world_map_opened_count > 0:
        mapped_set.add("world_map_atlas")
    return tuple(m for m in REQUIRED_VIEW_MODES if m in mapped_set)


def validate_client_telemetry_dict(
    raw: Any,
    source: str = "<memory>",
    *,
    require_human_eligible: bool = False,
) -> TelemetryValidationResult:
    """
    Strictly validate a raw `client_telemetry_v1` JSON payload emitted by
    `jianghu_client --record-playtest <path>`.

    Invariants enforced:
      - `schema_version == 1`, `format == "client_telemetry_v1"`
      - `participant_kind == "synthetic_harness_dryrun"` ALWAYS (client NEVER self-certifies human)
      - Positive monotonic duration (`1..=14400`) and monotonic `friction_markers[].timestamp_sec`
      - Valid 1..=31 Northern Song region IDs
      - Positive frame count & positive non-inverted percentiles (`0 < frame_time_p50_us <= frame_time_p95_us`)
      - Human promotion eligibility check (`headless == false`, `duration_sec >= 600`, `frame_count >= 1800`)
    """
    errors: list[str] = []
    if not isinstance(raw, dict):
        return TelemetryValidationResult(
            ok=False,
            source=source,
            errors=["[Telemetry Schema] Root payload must be a JSON object."],
        )

    schema_version = raw.get("schema_version")
    if not _is_strict_int(schema_version) or schema_version != CLIENT_TELEMETRY_SCHEMA_VERSION:
        errors.append(
            f"[Telemetry Schema] `schema_version` must be integer {CLIENT_TELEMETRY_SCHEMA_VERSION}, "
            f"got {schema_version!r}."
        )

    fmt = raw.get("format")
    if fmt != CLIENT_TELEMETRY_FORMAT:
        errors.append(
            f"[Telemetry Schema] `format` must strictly be `{CLIENT_TELEMETRY_FORMAT}`, got {fmt!r}."
        )

    participant_kind = raw.get("participant_kind")
    if participant_kind != CLIENT_TELEMETRY_REQUIRED_PARTICIPANT_KIND:
        errors.append(
            "[Anti-Greenwashing] Forged `participant_kind` in raw `client_telemetry_v1`: "
            f"expected `{CLIENT_TELEMETRY_REQUIRED_PARTICIPANT_KIND}`, got {participant_kind!r} "
            "(client NEVER self-certifies as `independent_human`)."
        )

    headless = raw.get("headless")
    if not _is_strict_bool(headless):
        errors.append(f"[Telemetry Schema] `headless` must be a strict boolean, got {headless!r}.")

    build_commit = raw.get("build_commit")
    if not isinstance(build_commit, str) or not _COMMIT_HASH_RE.fullmatch(build_commit):
        errors.append(
            f"[Telemetry Schema] `build_commit` must be a 7..40 hex git hash, got {build_commit!r}."
        )

    duration_sec = raw.get("duration_sec")
    duration_valid = False
    if not _is_strict_int(duration_sec) or not (1 <= duration_sec <= MAX_SESSION_DURATION_SEC):
        errors.append(
            f"[Telemetry Duration] `duration_sec` must be a positive integer in 1..={MAX_SESSION_DURATION_SEC}, "
            f"got {duration_sec!r}."
        )
    else:
        duration_valid = True

    frame_count = raw.get("frame_count")
    if not _is_strict_int(frame_count) or frame_count < 1:
        errors.append(
            f"[Telemetry Schema] `frame_count` must be integer >= 1, got {frame_count!r}."
        )

    p50 = raw.get("frame_time_p50_us")
    p95 = raw.get("frame_time_p95_us")
    if not _is_strict_int(p50) or p50 <= 0:
        errors.append(
            f"[Telemetry Percentile] `frame_time_p50_us` must be positive integer > 0, got {p50!r}."
        )
    if not _is_strict_int(p95) or p95 <= 0:
        errors.append(
            f"[Telemetry Percentile] `frame_time_p95_us` must be positive integer > 0, got {p95!r}."
        )
    if _is_strict_int(p50) and _is_strict_int(p95) and p50 > 0 and p95 > 0 and p50 > p95:
        errors.append(
            "[Telemetry Percentile] Inverted frame-time percentile: "
            f"`frame_time_p50_us` ({p50}) > `frame_time_p95_us` ({p95})."
        )

    default_locale = raw.get("default_locale")
    if not isinstance(default_locale, str) or default_locale not in VALID_DEFAULT_LOCALES:
        errors.append(
            f"[Telemetry Schema] `default_locale` must be one of {VALID_DEFAULT_LOCALES}, "
            f"got {default_locale!r}."
        )

    regions_visited = raw.get("regions_visited")
    valid_regions: list[int] = []
    if not isinstance(regions_visited, list) or len(regions_visited) == 0:
        errors.append(
            "[Telemetry Regions] `regions_visited` must be a non-empty list of region IDs (1..=31)."
        )
    else:
        for idx, rid in enumerate(regions_visited):
            if not _is_strict_int(rid) or not (MIN_REGION_ID <= rid <= MAX_REGION_ID):
                errors.append(
                    f"[Telemetry Regions] `regions_visited[{idx}]` out of range: {rid!r} "
                    f"(must be integer in {MIN_REGION_ID}..={MAX_REGION_ID})."
                )
            else:
                valid_regions.append(rid)

    view_modes_used = raw.get("view_modes_used")
    valid_view_modes: list[str] = []
    if not isinstance(view_modes_used, list) or len(view_modes_used) == 0:
        errors.append(
            "[Telemetry View-Modes] `view_modes_used` must be a non-empty list of client view modes."
        )
    else:
        seen_vm: set[str] = set()
        for idx, vm in enumerate(view_modes_used):
            if not isinstance(vm, str) or vm not in VALID_CLIENT_VIEW_MODES:
                errors.append(
                    f"[Telemetry View-Modes] Invalid `view_modes_used[{idx}]`: {vm!r} "
                    f"(expected one of {VALID_CLIENT_VIEW_MODES})."
                )
            elif vm in seen_vm:
                errors.append(
                    f"[Telemetry View-Modes] Duplicate view mode in `view_modes_used`: {vm!r}."
                )
            else:
                seen_vm.add(vm)
                valid_view_modes.append(vm)

    options_opened = raw.get("options_opened_count")
    if not _is_strict_int(options_opened) or options_opened < 0:
        errors.append(
            f"[Telemetry Schema] `options_opened_count` must be integer >= 0, got {options_opened!r}."
        )

    world_map_opened = raw.get("world_map_opened_count")
    if not _is_strict_int(world_map_opened) or world_map_opened < 0:
        errors.append(
            f"[Telemetry Schema] `world_map_opened_count` must be integer >= 0, got {world_map_opened!r}."
        )

    combat_encounters = raw.get("combat_encounters")
    if not _is_strict_int(combat_encounters) or combat_encounters < 0:
        errors.append(
            f"[Telemetry Schema] `combat_encounters` must be integer >= 0, got {combat_encounters!r}."
        )

    friction_markers = raw.get("friction_markers")
    if not isinstance(friction_markers, list):
        errors.append("[Telemetry Friction] `friction_markers` must be a JSON array (may be empty).")
    else:
        prev_marker_ts: int | None = None
        for idx, marker in enumerate(friction_markers):
            if not isinstance(marker, dict):
                errors.append(f"[Telemetry Friction] `friction_markers[{idx}]` must be an object.")
                continue
            ts = marker.get("timestamp_sec")
            if not _is_strict_int(ts) or ts < 0:
                errors.append(
                    f"[Telemetry Timestamp] `friction_markers[{idx}].timestamp_sec` must be integer >= 0, "
                    f"got {ts!r}."
                )
            else:
                if duration_valid and ts > duration_sec:
                    errors.append(
                        f"[Telemetry Timestamp] `friction_markers[{idx}].timestamp_sec` ({ts}) "
                        f"exceeds `duration_sec` ({duration_sec})."
                    )
                if prev_marker_ts is not None and ts < prev_marker_ts:
                    errors.append(
                        f"[Telemetry Timestamp Non-Monotonic] `friction_markers[{idx}].timestamp_sec` "
                        f"({ts}) < previous ({prev_marker_ts})."
                    )
                prev_marker_ts = ts
            reason = marker.get("reason")
            if not isinstance(reason, str) or not reason.strip():
                errors.append(
                    f"[Telemetry Friction] `friction_markers[{idx}].reason` must be a non-empty string."
                )
            m_rid = marker.get("region_id")
            if m_rid is not None and (
                not _is_strict_int(m_rid) or not (MIN_REGION_ID <= m_rid <= MAX_REGION_ID)
            ):
                errors.append(
                    f"[Telemetry Regions] `friction_markers[{idx}].region_id` out of range: {m_rid!r}."
                )
            m_vm = marker.get("view_mode")
            if m_vm is not None and (not isinstance(m_vm, str) or m_vm not in VALID_CLIENT_VIEW_MODES):
                errors.append(
                    f"[Telemetry View-Modes] `friction_markers[{idx}].view_mode` invalid: {m_vm!r} "
                    f"(expected one of {VALID_CLIENT_VIEW_MODES})."
                )

    if errors:
        return TelemetryValidationResult(ok=False, source=source, errors=errors, summary=None)

    assert isinstance(headless, bool)
    assert isinstance(duration_sec, int)
    assert isinstance(frame_count, int)
    assert isinstance(p50, int)
    assert isinstance(p95, int)
    assert isinstance(build_commit, str)
    assert isinstance(default_locale, str)
    assert isinstance(options_opened, int)
    assert isinstance(world_map_opened, int)
    assert isinstance(combat_encounters, int)
    assert isinstance(friction_markers, list)

    session_view_modes = derive_session_view_modes(valid_view_modes, world_map_opened)
    blockers: list[str] = []
    if headless:
        blockers.append("headless=true (headless/CI runs cannot be promoted to independent_human)")
    if duration_sec < MIN_HUMAN_DURATION_SEC:
        blockers.append(
            f"duration_sec={duration_sec} < {MIN_HUMAN_DURATION_SEC} (10-minute minimum human floor)"
        )
    if frame_count < MIN_HUMAN_FRAME_COUNT:
        blockers.append(
            f"frame_count={frame_count} < {MIN_HUMAN_FRAME_COUNT} (minimum interactive frame floor)"
        )
    missing_modes = [m for m in REQUIRED_VIEW_MODES if m not in session_view_modes]
    if missing_modes:
        blockers.append(
            f"missing required view modes {missing_modes} (need iso_play, archviz_dev, and world_map_atlas / world_map_opened_count > 0)"
        )

    summary = ClientTelemetrySummary(
        format=CLIENT_TELEMETRY_FORMAT,
        schema_version=CLIENT_TELEMETRY_SCHEMA_VERSION,
        participant_kind=CLIENT_TELEMETRY_REQUIRED_PARTICIPANT_KIND,
        headless=headless,
        build_commit=build_commit.lower(),
        duration_sec=duration_sec,
        frame_count=frame_count,
        frame_time_p50_us=p50,
        frame_time_p95_us=p95,
        default_locale=default_locale,
        regions_visited=tuple(valid_regions),
        unique_regions=tuple(sorted(set(valid_regions))),
        view_modes_used=tuple(valid_view_modes),
        session_view_modes=session_view_modes,
        options_opened_count=options_opened,
        world_map_opened_count=world_map_opened,
        combat_encounters=combat_encounters,
        friction_marker_count=len(friction_markers),
        eligible_for_human_promotion=(len(blockers) == 0),
        promotion_blockers=tuple(blockers),
    )

    if require_human_eligible and blockers:
        return TelemetryValidationResult(
            ok=False,
            source=source,
            errors=[
                f"[Anti-Greenwashing] Telemetry ineligible for `independent_human` promotion: {b}."
                for b in blockers
            ],
            summary=summary,
        )

    return TelemetryValidationResult(ok=True, source=source, errors=[], summary=summary)


def validate_client_telemetry_file(
    path: Path,
    *,
    require_human_eligible: bool = False,
) -> TelemetryValidationResult:
    """Load a raw `client_telemetry_v1` JSON file from disk and validate strictly."""
    if not path.is_file():
        return TelemetryValidationResult(
            ok=False,
            source=str(path),
            errors=[f"[IO] Telemetry file not found: {path}"],
        )
    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        return TelemetryValidationResult(
            ok=False,
            source=str(path),
            errors=[f"[JSON] Failed to parse telemetry JSON `{path}`: {exc}"],
        )
    return validate_client_telemetry_dict(
        raw,
        source=str(path),
        require_human_eligible=require_human_eligible,
    )


def build_synthetic_client_telemetry(build_commit: str | None = None) -> dict[str, Any]:
    """
    Build a deterministic `client_telemetry_v1` dry-run fixture (`headless: true`,
    `participant_kind: "synthetic_harness_dryrun"`, `default_locale: "zh"`).
    NEVER eligible for `independent_human` promotion.
    """
    commit = build_commit.lower() if build_commit else detect_git_short_commit()
    if not _COMMIT_HASH_RE.fullmatch(commit):
        commit = "000000000000"
    return {
        "schema_version": CLIENT_TELEMETRY_SCHEMA_VERSION,
        "format": CLIENT_TELEMETRY_FORMAT,
        "participant_kind": CLIENT_TELEMETRY_REQUIRED_PARTICIPANT_KIND,
        "headless": True,
        "build_commit": commit,
        "duration_sec": 2700,
        "frame_count": 162000,
        "frame_time_p50_us": 16667,
        "frame_time_p95_us": 21400,
        "default_locale": "zh",
        "regions_visited": [1, 6, 13, 14, 25, 31],
        "view_modes_used": ["iso_play", "archviz_dev"],
        "options_opened_count": 2,
        "world_map_opened_count": 4,
        "combat_encounters": 2,
        "friction_markers": [
            {
                "timestamp_sec": 630,
                "reason": "camera_controls",
                "region_id": 1,
                "view_mode": "archviz_dev",
            },
            {
                "timestamp_sec": 1450,
                "reason": "world_atlas",
                "region_id": 14,
                "view_mode": "world_map_atlas",
            },
        ],
    }


def score_valid_session(session: dict[str, Any]) -> SessionScore:
    """Deterministically compute rubric & Report-70 ergonomics scores for an already-validated session."""
    unique_regions = tuple(sorted({int(r["region_id"]) for r in session["regions_visited"]}))
    core_regions = tuple(r for r in unique_regions if r <= CORE_REGION_MAX)
    outer_regions = tuple(r for r in unique_regions if r > CORE_REGION_MAX)
    region_coverage_bps = (len(unique_regions) * 10_000) // MAX_REGION_ID

    tasks = session["tasks_completed"]
    tasks_total = len(tasks)
    tasks_done = sum(1 for t in tasks if t["completed"] is True)
    task_completion_pct = round((100.0 * tasks_done) / tasks_total, 2) if tasks_total > 0 else 0.0

    if core_regions and outer_regions:
        region_breadth_pct = min(100.0, 25.0 * len(core_regions) + 25.0 * len(outer_regions))
    else:
        region_breadth_pct = min(50.0, 25.0 * len(unique_regions))

    p0 = sum(1 for ev in session["friction_events"] if ev["severity"] == "P0")
    p1 = sum(1 for ev in session["friction_events"] if ev["severity"] == "P1")
    p2 = sum(1 for ev in session["friction_events"] if ev["severity"] == "P2")
    penalty = min(
        100,
        SEVERITY_PENALTIES["P0"] * p0
        + SEVERITY_PENALTIES["P1"] * p1
        + SEVERITY_PENALTIES["P2"] * p2,
    )

    sus_val = round(float(session["sus_score_0_100"]), 2)
    raw_ergo = 0.50 * sus_val + 0.30 * task_completion_pct + 0.20 * region_breadth_pct
    ergonomics = round(max(0.0, min(100.0, raw_ergo - penalty)), 2)

    p1_hotspots = tuple(
        sorted(
            {
                (str(ev["category"]), int(ev["region_id"]))
                for ev in session["friction_events"]
                if ev["severity"] == "P1"
            }
        )
    )

    return SessionScore(
        session_id=str(session["session_id"]),
        participant_kind=str(session["participant_kind"]),
        tester_id=str(session["tester_id"]),
        build_commit=str(session["build_commit"]).lower(),
        duration_sec=int(session["duration_sec"]),
        counts_toward_human_gate=(session["participant_kind"] == "independent_human"),
        sus_score_0_100=sus_val,
        tasks_completed_count=tasks_done,
        tasks_total_count=tasks_total,
        task_completion_pct=task_completion_pct,
        unique_regions=unique_regions,
        unique_core_regions=core_regions,
        unique_outer_regions=outer_regions,
        region_coverage_bps=region_coverage_bps,
        region_breadth_pct=region_breadth_pct,
        view_modes_tested=tuple(session["view_modes_tested"]),
        p0_count=p0,
        p1_count=p1,
        p2_count=p2,
        friction_penalty=penalty,
        ergonomics_score_0_100=ergonomics,
        p1_hotspots=p1_hotspots,
    )


def validate_session_file(path: Path) -> ValidationResult:
    """Load JSON from disk and validate strictly."""
    if not path.is_file():
        return ValidationResult(
            ok=False,
            source=str(path),
            errors=[f"[IO] Session file not found: {path}"],
        )
    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        return ValidationResult(
            ok=False,
            source=str(path),
            errors=[f"[JSON] Failed to parse session JSON `{path}`: {exc}"],
        )
    return validate_session_dict(raw, source=str(path))


def build_synthetic_dryrun_session(build_commit: str | None = None) -> dict[str, Any]:
    """
    Generate a 100% deterministic `synthetic_harness_dryrun` telemetry trace covering all 6
    protocol phases, all 3 view modes, and 6 Song regions (3 Core + 3 Outer Macro).
    NEVER marked as `independent_human` (`blind_unassisted: false`, `first_exposure: false`).
    """
    commit = build_commit.lower() if build_commit else detect_git_short_commit()
    if not _COMMIT_HASH_RE.fullmatch(commit):
        commit = "000000000000"

    sus_answers = [4, 2, 4, 2, 4, 2, 4, 2, 4, 2]
    sus_score = compute_sus_from_answers(sus_answers)

    return {
        "schema_version": SCHEMA_VERSION,
        "session_id": "m101_synthetic_harness_dryrun_001",
        "participant_kind": "synthetic_harness_dryrun",
        "tester_id": "synthetic_harness_bot",
        "facilitator_id": "synthetic_harness_runner",
        "blind_unassisted": False,
        "first_exposure": False,
        "build_commit": commit,
        "duration_sec": 2700,
        "recording_sha256": "synthetic_no_video_recording",
        "regions_visited": [
            {"region_id": 1, "timestamp_sec": 0, "dwell_sec": 780},
            {"region_id": 6, "timestamp_sec": 820, "dwell_sec": 260},
            {"region_id": 13, "timestamp_sec": 1100, "dwell_sec": 240},
            {"region_id": 14, "timestamp_sec": 1360, "dwell_sec": 260},
            {"region_id": 25, "timestamp_sec": 1640, "dwell_sec": 240},
            {"region_id": 31, "timestamp_sec": 1900, "dwell_sec": 240},
        ],
        "view_modes_tested": [
            "play_isometric",
            "archviz_dev",
            "world_map_atlas",
        ],
        "tasks_completed": [
            {
                "task_id": "task_iso_onboarding_walk",
                "phase": "onboarding_iso_cutaway",
                "timestamp_sec": 180,
                "completed": True,
                "unassisted": False,
            },
            {
                "task_id": "task_iso_cutaway_interior",
                "phase": "onboarding_iso_cutaway",
                "timestamp_sec": 390,
                "completed": True,
                "unassisted": False,
            },
            {
                "task_id": "task_f10_archviz_toggle",
                "phase": "archviz_dev_camera",
                "timestamp_sec": 510,
                "completed": True,
                "unassisted": False,
            },
            {
                "task_id": "task_archviz_camera_controls",
                "phase": "archviz_dev_camera",
                "timestamp_sec": 720,
                "completed": True,
                "unassisted": False,
            },
            {
                "task_id": "task_atlas_core_travel",
                "phase": "world_atlas_navigation",
                "timestamp_sec": 920,
                "completed": True,
                "unassisted": False,
            },
            {
                "task_id": "task_atlas_outer_travel",
                "phase": "world_atlas_navigation",
                "timestamp_sec": 1420,
                "completed": True,
                "unassisted": False,
            },
            {
                "task_id": "task_combat_deck_cycle",
                "phase": "combat_boss_readability",
                "timestamp_sec": 1720,
                "completed": True,
                "unassisted": False,
            },
            {
                "task_id": "task_boss_encounter_readability",
                "phase": "combat_boss_readability",
                "timestamp_sec": 1960,
                "completed": True,
                "unassisted": False,
            },
            {
                "task_id": "task_culinary_loop",
                "phase": "culinary_bounty_economy",
                "timestamp_sec": 2220,
                "completed": True,
                "unassisted": False,
            },
            {
                "task_id": "task_bounty_economy_loop",
                "phase": "culinary_bounty_economy",
                "timestamp_sec": 2440,
                "completed": True,
                "unassisted": False,
            },
            {
                "task_id": "task_debrief_sus_complete",
                "phase": "debrief_sus_triage",
                "timestamp_sec": 2680,
                "completed": True,
                "unassisted": False,
            },
        ],
        "friction_events": [
            {
                "event_id": "syn_fr_001",
                "timestamp_sec": 630,
                "region_id": 1,
                "view_mode": "archviz_dev",
                "severity": "P2",
                "category": "camera_controls",
                "summary": "Synthetic probe: ArchViz PageUp/PageDown elevation keybind discoverability check.",
                "recovered_unassisted": True,
            },
            {
                "event_id": "syn_fr_002",
                "timestamp_sec": 1450,
                "region_id": 14,
                "view_mode": "world_map_atlas",
                "severity": "P2",
                "category": "world_atlas",
                "summary": "Synthetic probe: outer-region fast-travel tier filter cue check in Lin'an West Lake.",
                "recovered_unassisted": True,
            },
        ],
        "sus_answers_1_5": sus_answers,
        "sus_score_0_100": sus_score,
        "notes": (
            "SYNTHETIC HARNESS DRY-RUN ONLY (非真人合成自检样例): Exercises full 6-phase rubric, "
            "3 view modes, and 6 Song regions (3 Core + 3 Outer Macro). NEVER counts toward "
            "independent_human_sessions."
        ),
    }


def run_anti_spoofing_self_checks(build_commit: str) -> list[NegativeControlOutcome]:
    """
    Execute deterministic in-memory anti-tautology & anti-spoofing probes proving that
    greenwashing, bot/dev spoofing, out-of-range regions, bad timestamps, and missing view
    modes are unconditionally caught.
    """
    base_human = {
        "schema_version": SCHEMA_VERSION,
        "session_id": "probe_valid_human_baseline",
        "participant_kind": "independent_human",
        "tester_id": "ext_volunteer_probe_01",
        "facilitator_id": "facilitator_probe_01",
        "blind_unassisted": True,
        "first_exposure": True,
        "build_commit": build_commit,
        "duration_sec": 2400,
        "regions_visited": [
            {"region_id": 1, "timestamp_sec": 0, "dwell_sec": 900},
            {"region_id": 14, "timestamp_sec": 950, "dwell_sec": 800},
        ],
        "view_modes_tested": ["play_isometric", "archviz_dev", "world_map_atlas"],
        "tasks_completed": [
            {
                "task_id": "task_iso_onboarding_walk",
                "phase": "onboarding_iso_cutaway",
                "timestamp_sec": 120,
                "completed": True,
                "unassisted": True,
            },
            {
                "task_id": "task_f10_archviz_toggle",
                "phase": "archviz_dev_camera",
                "timestamp_sec": 600,
                "completed": True,
                "unassisted": True,
            },
            {
                "task_id": "task_atlas_outer_travel",
                "phase": "world_atlas_navigation",
                "timestamp_sec": 1100,
                "completed": True,
                "unassisted": True,
            },
        ],
        "friction_events": [],
        "sus_score_0_100": 75.0,
        "notes": "Baseline probe fixture for in-memory negative controls.",
    }

    outcomes: list[NegativeControlOutcome] = []

    # NC-1: Synthetic dry-run NEVER counts as independent_human
    syn = build_synthetic_dryrun_session(build_commit)
    syn_res = validate_session_dict(syn, source="<nc1_synthetic>")
    nc1_ok = syn_res.ok and syn_res.score is not None and not syn_res.score.counts_toward_human_gate
    outcomes.append(
        NegativeControlOutcome(
            control_id="NC-1",
            description_en="Synthetic dry-run never increments `independent_human_sessions`",
            description_zh="合成自检样例绝不计入独立真人会话数",
            passed=nc1_ok,
            detail="counts_toward_human_gate=False (verified)" if nc1_ok else "UNEXPECTED PASS-AS-HUMAN",
        )
    )

    # NC-2: Bot/agent tester_id spoofing independent_human is REJECTED
    bot_spoof = copy.deepcopy(base_human)
    bot_spoof["tester_id"] = "ai_agent_codex_01"
    bot_res = validate_session_dict(bot_spoof, source="<nc2_bot_spoof>")
    nc2_ok = (not bot_res.ok) and any("Anti-Greenwashing" in e for e in bot_res.errors)
    outcomes.append(
        NegativeControlOutcome(
            control_id="NC-2",
            description_en="Bot/AI agent `tester_id` spoofing `independent_human` is REJECTED",
            description_zh="机器人/AI代理冒充独立真人被严格拒绝",
            passed=nc2_ok,
            detail=bot_res.errors[0] if bot_res.errors else "FAILED TO REJECT",
        )
    )

    # NC-3: Dev-self or missing blind attestation claiming independent_human is REJECTED
    dev_spoof = copy.deepcopy(base_human)
    dev_spoof["tester_id"] = "dev_self_01"
    dev_spoof["blind_unassisted"] = False
    dev_res = validate_session_dict(dev_spoof, source="<nc3_dev_attestation>")
    nc3_ok = (not dev_res.ok) and len(dev_res.errors) >= 2
    outcomes.append(
        NegativeControlOutcome(
            control_id="NC-3",
            description_en="Dev-self ID / missing `blind_unassisted` attestation is REJECTED",
            description_zh="开发者自测ID或缺失无协助盲测声明被拒绝",
            passed=nc3_ok,
            detail=f"caught {len(dev_res.errors)} violation(s): {dev_res.errors[0]}" if dev_res.errors else "FAILED TO REJECT",
        )
    )

    # NC-4: Out-of-range region IDs (0 and 32) are REJECTED
    bad_reg_0 = copy.deepcopy(base_human)
    bad_reg_0["regions_visited"][0]["region_id"] = 0
    bad_reg_32 = copy.deepcopy(base_human)
    bad_reg_32["regions_visited"][1]["region_id"] = 32
    r0_res = validate_session_dict(bad_reg_0, source="<nc4_region_0>")
    r32_res = validate_session_dict(bad_reg_32, source="<nc4_region_32>")
    nc4_ok = (not r0_res.ok) and (not r32_res.ok)
    outcomes.append(
        NegativeControlOutcome(
            control_id="NC-4",
            description_en="Out-of-range Song region IDs (`0` and `32`) FAIL validation",
            description_zh="越界大宋区域编号（0 与 32）校验失败",
            passed=nc4_ok,
            detail="rejected region_id=0 and region_id=32" if nc4_ok else "FAILED TO REJECT OUT-OF-RANGE REGION",
        )
    )

    # NC-5: Non-monotonic timestamps & missing view-mode coverage FAIL validation
    bad_ts_vm = copy.deepcopy(base_human)
    bad_ts_vm["regions_visited"][1]["timestamp_sec"] = -5
    bad_ts_vm["tasks_completed"][2]["timestamp_sec"] = 300  # < 600 non-monotonic
    bad_ts_vm["view_modes_tested"] = ["play_isometric", "world_map_atlas"]  # missing archviz_dev
    ts_vm_res = validate_session_dict(bad_ts_vm, source="<nc5_ts_viewmode>")
    nc5_ok = (
        (not ts_vm_res.ok)
        and any("Timestamp" in e for e in ts_vm_res.errors)
        and any("View-Mode Coverage" in e for e in ts_vm_res.errors)
    )
    outcomes.append(
        NegativeControlOutcome(
            control_id="NC-5",
            description_en="Negative/non-monotonic timestamps & missing view-mode coverage FAIL",
            description_zh="负数/非单调时间戳与视角覆盖不全校验失败",
            passed=nc5_ok,
            detail=f"caught {len(ts_vm_res.errors)} violation(s) (timestamp + missing archviz_dev)"
            if nc5_ok
            else "FAILED TO REJECT BAD TIMESTAMPS/VIEW MODE",
        )
    )

    return outcomes


def run_telemetry_intake_self_checks(build_commit: str) -> list[NegativeControlOutcome]:
    """
    Execute deterministic in-memory negative controls for the M108 `client_telemetry_v1`
    live intake pipeline proving headless/short traces, inverted percentiles, and forged
    `participant_kind` are unconditionally rejected while keeping human sessions at 0.
    """
    base_tel = build_synthetic_client_telemetry(build_commit)
    outcomes: list[NegativeControlOutcome] = []

    # NC-T1: Headless or short (< 600s / < 1800 frames) telemetry cannot promote to independent_human
    headless_res = validate_client_telemetry_dict(
        base_tel, source="<nct1_headless>", require_human_eligible=True
    )
    short_tel = copy.deepcopy(base_tel)
    short_tel["headless"] = False
    short_tel["duration_sec"] = 599
    short_tel["frame_count"] = 1799
    short_tel["friction_markers"] = []
    short_res = validate_client_telemetry_dict(
        short_tel, source="<nct1_short>", require_human_eligible=True
    )
    nct1_ok = (not headless_res.ok) and (not short_res.ok)
    outcomes.append(
        NegativeControlOutcome(
            control_id="NC-T1",
            description_en="Headless or short (`< 600s` / `< 1800` frames) `client_telemetry_v1` promotion REJECTED",
            description_zh="无头或过短遥测晋升独立真人被严格拒绝",
            passed=nct1_ok,
            detail=(
                f"blocked headless ({len(headless_res.errors)} err) and short/low-frame ({len(short_res.errors)} err)"
                if nct1_ok
                else "FAILED TO BLOCK HEADLESS/SHORT PROMOTION"
            ),
        )
    )

    # NC-T2: Inverted frame-time percentile (p50 > p95) or forged participant_kind FAILS validation
    inv_tel = copy.deepcopy(base_tel)
    inv_tel["frame_time_p50_us"] = 25000
    inv_tel["frame_time_p95_us"] = 16000
    inv_res = validate_client_telemetry_dict(inv_tel, source="<nct2_inverted_p50_p95>")

    forged_tel = copy.deepcopy(base_tel)
    forged_tel["participant_kind"] = "independent_human"
    forged_res = validate_client_telemetry_dict(forged_tel, source="<nct2_forged_kind>")

    nct2_ok = (
        (not inv_res.ok)
        and any("Inverted frame-time percentile" in e for e in inv_res.errors)
        and (not forged_res.ok)
        and any("Forged `participant_kind`" in e for e in forged_res.errors)
    )
    outcomes.append(
        NegativeControlOutcome(
            control_id="NC-T2",
            description_en="Inverted `p50 > p95` frame time or forged `participant_kind` FAILS validation",
            description_zh="帧耗时分位倒挂或伪造参与者类别校验失败",
            passed=nct2_ok,
            detail=(
                "rejected inverted p50>p95 and forged participant_kind=independent_human"
                if nct2_ok
                else "FAILED TO REJECT INVERTED PERCENTILE OR FORGED KIND"
            ),
        )
    )

    # NC-T3: Valid raw synthetic client_telemetry_v1 ingests cleanly while staying non-human
    clean_res = validate_client_telemetry_dict(base_tel, source="<nct3_clean_synthetic>")
    nct3_ok = (
        clean_res.ok
        and clean_res.summary is not None
        and clean_res.summary.participant_kind == CLIENT_TELEMETRY_REQUIRED_PARTICIPANT_KIND
        and not clean_res.summary.eligible_for_human_promotion
    )
    outcomes.append(
        NegativeControlOutcome(
            control_id="NC-T3",
            description_en="Raw `client_telemetry_v1` ingestion verifies schema & keeps human gate at `0`",
            description_zh="原始客户端遥测校验通过且绝不自证真人场次",
            passed=nct3_ok,
            detail=(
                "ingested 6/31 regions (default_locale=zh); eligible_for_human_promotion=False"
                if nct3_ok
                else "UNEXPECTED TELEMETRY INGESTION OUTCOME"
            ),
        )
    )

    return outcomes


def aggregate_sessions(
    validated_results: list[ValidationResult],
    build_commit: str,
    negative_controls: list[NegativeControlOutcome] | None = None,
    telemetry_negative_controls: list[NegativeControlOutcome] | None = None,
    telemetry_intake_ready: bool | None = None,
) -> CohortAuditSummary:
    """
    Aggregate validated & rejected sessions into a zero-greenwashing Report-70 cohort audit.
    HARD LAW: `synthetic_harness_dryrun` NEVER enters `human_scores` or `independent_human_sessions`!
    """
    human_scores: list[SessionScore] = []
    synthetic_scores: list[SessionScore] = []
    rejected_records: list[ValidationResult] = []

    for res in validated_results:
        if not res.ok or res.score is None:
            rejected_records.append(res)
            continue
        if res.score.participant_kind == "independent_human" and res.score.counts_toward_human_gate:
            human_scores.append(res.score)
        elif res.score.participant_kind == "synthetic_harness_dryrun":
            synthetic_scores.append(res.score)
        else:
            rejected_records.append(res)

    human_scores.sort(key=lambda s: s.session_id)
    synthetic_scores.sort(key=lambda s: s.session_id)

    n_human = len(human_scores)
    n_syn = len(synthetic_scores)
    n_rej = len(rejected_records)

    if n_human > 0:
        sus_vals = [s.sus_score_0_100 for s in human_scores]
        ergo_vals = [s.ergonomics_score_0_100 for s in human_scores]
        human_sus_mean: float | None = round(sum(sus_vals) / n_human, 2)
        human_sus_median: float | None = round(float(statistics.median(sus_vals)), 2)
        human_sus_worst: float | None = round(min(sus_vals), 2)
        human_ergo_mean: float | None = round(sum(ergo_vals) / n_human, 2)
        human_ergo_worst: float | None = round(min(ergo_vals), 2)
    else:
        human_sus_mean = None
        human_sus_median = None
        human_sus_worst = None
        human_ergo_mean = None
        human_ergo_worst = None

    human_p0 = sum(s.p0_count for s in human_scores)
    human_p1 = sum(s.p1_count for s in human_scores)
    human_p2 = sum(s.p2_count for s in human_scores)

    hotspot_testers: dict[tuple[str, int], set[str]] = {}
    for hs in human_scores:
        for cat, rid in hs.p1_hotspots:
            hotspot_testers.setdefault((cat, rid), set()).add(hs.tester_id)
    repeated_p1 = sorted(
        [(cat, rid, len(tids)) for (cat, rid), tids in hotspot_testers.items() if len(tids) >= 2]
    )

    human_unique_regions = tuple(sorted({r for hs in human_scores for r in hs.unique_regions}))
    human_core = tuple(r for r in human_unique_regions if r <= CORE_REGION_MAX)
    human_outer = tuple(r for r in human_unique_regions if r > CORE_REGION_MAX)
    human_cov_bps = (len(human_unique_regions) * 10_000) // MAX_REGION_ID

    nc_list = list(negative_controls) if negative_controls is not None else []
    nc_all_ok = all(nc.passed for nc in nc_list) if nc_list else True
    t_nc_list = list(telemetry_negative_controls) if telemetry_negative_controls is not None else []
    t_nc_all_ok = all(nc.passed for nc in t_nc_list) if t_nc_list else True
    recorder_present = (REPO_ROOT / "tools" / "record_human_playtest.py").is_file()
    if telemetry_intake_ready is None:
        resolved_intake_ready = bool(t_nc_list) and t_nc_all_ok and recorder_present
    else:
        resolved_intake_ready = bool(telemetry_intake_ready)
    harness_status = "PASS" if (n_syn >= 1 and nc_all_ok and t_nc_all_ok and n_rej == 0) else "FAIL"

    if n_human < MIN_HUMAN_COHORT_SESSIONS:
        human_gate_status = "AWAITING_EXTERNAL_HUMANS"
    elif (
        human_p0 > 0
        or len(repeated_p1) > 0
        or (human_sus_worst is not None and human_sus_worst < MIN_TAIL_SUS_SCORE)
        or (human_ergo_mean is not None and human_ergo_mean < MIN_MEAN_ERGONOMICS_SCORE)
        or len(human_core) == 0
        or len(human_outer) == 0
    ):
        human_gate_status = "BLOCKED"
    else:
        human_gate_status = "PASS"

    canonical_digest_payload = {
        "schema_version": SCHEMA_VERSION,
        "build_commit": build_commit,
        "harness_status": harness_status,
        "human_gate_status": human_gate_status,
        "independent_human_sessions": n_human,
        "synthetic_dryruns_verified": n_syn,
        "rejected_sessions": n_rej,
        "human_session_ids": [s.session_id for s in human_scores],
        "synthetic_session_ids": [s.session_id for s in synthetic_scores],
        "human_sus_mean": human_sus_mean,
        "human_sus_worst": human_sus_worst,
        "human_ergonomics_mean": human_ergo_mean,
        "human_p0_total": human_p0,
        "human_p1_total": human_p1,
        "human_p2_total": human_p2,
        "human_unique_regions": list(human_unique_regions),
        "negative_controls": [(nc.control_id, nc.passed) for nc in nc_list],
        "telemetry_intake_ready": resolved_intake_ready,
        "telemetry_negative_controls": [(nc.control_id, nc.passed) for nc in t_nc_list],
    }
    digest_bytes = json.dumps(canonical_digest_payload, sort_keys=True, separators=(",", ":")).encode("utf-8")
    state_hash = hashlib.sha256(digest_bytes).hexdigest()[:16]

    return CohortAuditSummary(
        build_commit=build_commit,
        harness_status=harness_status,
        human_gate_status=human_gate_status,
        independent_human_sessions=n_human,
        synthetic_dryruns_verified=n_syn,
        rejected_sessions=n_rej,
        human_scores=human_scores,
        synthetic_scores=synthetic_scores,
        rejected_records=rejected_records,
        human_sus_mean=human_sus_mean,
        human_sus_median=human_sus_median,
        human_sus_worst=human_sus_worst,
        human_ergonomics_mean=human_ergo_mean,
        human_ergonomics_worst=human_ergo_worst,
        human_p0_total=human_p0,
        human_p1_total=human_p1,
        human_p2_total=human_p2,
        human_repeated_p1_hotspots=repeated_p1,
        human_unique_regions=human_unique_regions,
        human_core_regions=human_core,
        human_outer_regions=human_outer,
        human_region_coverage_bps=human_cov_bps,
        negative_controls=nc_list,
        audit_state_hash_hex=state_hash,
        telemetry_intake_ready=resolved_intake_ready,
        telemetry_negative_controls=t_nc_list,
    )


def run_synthetic_dryrun(
    synthetic_out: Path = DEFAULT_SYNTHETIC_OUT,
    build_commit: str | None = None,
) -> tuple[dict[str, Any], ValidationResult, CohortAuditSummary]:
    """
    Write deterministic `synthetic_harness_dryrun` JSON to `synthetic_out` (default under
    `E:\\tmp\\jianghu`), validate it through the full pipeline, and assert zero-greenwashing.
    """
    commit = build_commit.lower() if build_commit else detect_git_short_commit()
    payload = build_synthetic_dryrun_session(commit)
    synthetic_out.parent.mkdir(parents=True, exist_ok=True)
    serialized = json.dumps(payload, indent=2, ensure_ascii=False) + "\n"
    synthetic_out.write_text(serialized, encoding="utf-8")

    val_res = validate_session_file(synthetic_out)
    summary = aggregate_sessions([val_res], build_commit=payload["build_commit"], negative_controls=[])
    return payload, val_res, summary


def run_full_audit(
    playtests_dir: Path = DEFAULT_PLAYTESTS_DIR,
    synthetic_out: Path = DEFAULT_SYNTHETIC_OUT,
    audit_out: Path = DEFAULT_AUDIT_OUT,
    build_commit: str | None = None,
) -> CohortAuditSummary:
    """
    Scan `playtests_dir` (if present) for recorded sessions, execute synthetic harness
    self-test + anti-spoofing negative controls, and emit deterministic EN-first / ZH-aux
    Markdown audit report to `audit_out`.
    """
    commit = build_commit.lower() if build_commit else detect_git_short_commit()
    results: list[ValidationResult] = []

    if playtests_dir.is_dir():
        for json_path in sorted(playtests_dir.glob("*.json")):
            results.append(validate_session_file(json_path))

    # Execute deterministic synthetic self-test in scratch space (NEVER counted as human!).
    _payload, syn_val, _syn_only = run_synthetic_dryrun(
        synthetic_out=synthetic_out,
        build_commit=commit,
    )
    results.append(syn_val)

    neg_controls = run_anti_spoofing_self_checks(_payload["build_commit"])
    telemetry_ncs = run_telemetry_intake_self_checks(_payload["build_commit"])
    summary = aggregate_sessions(
        results,
        build_commit=_payload["build_commit"],
        negative_controls=neg_controls,
        telemetry_negative_controls=telemetry_ncs,
    )

    audit_md = render_audit_markdown(
        summary=summary,
        playtests_dir=playtests_dir,
        synthetic_out=synthetic_out,
    )
    audit_out.parent.mkdir(parents=True, exist_ok=True)
    audit_out.write_text(audit_md, encoding="utf-8")
    return summary


def _fmt_opt(val: float | None, suffix: str = "") -> str:
    return "N/A (0 human sessions)" if val is None else f"{val:.2f}{suffix}"


def _fmt_bps_pct(bps: int) -> str:
    tenths = (int(bps) + 5) // 10
    return f"{tenths // 10}.{tenths % 10}%"


def _score_gate_badge(val: float | None, floor: float) -> str:
    if val is None:
        return "AWAITING_HUMANS"
    return "PASS" if val >= floor else "BLOCKED"


def render_audit_markdown(
    summary: CohortAuditSummary,
    playtests_dir: Path = DEFAULT_PLAYTESTS_DIR,
    synthetic_out: Path = DEFAULT_SYNTHETIC_OUT,
) -> str:
    """Render deterministic EN-first / ZH-aux Markdown audit report (`M101_BLIND_PLAYTEST_HARNESS_AUDIT.md`)."""
    nc_passed = sum(1 for nc in summary.negative_controls if nc.passed)
    nc_total = len(summary.negative_controls)
    t_nc_passed = sum(1 for nc in summary.telemetry_negative_controls if nc.passed)
    t_nc_total = len(summary.telemetry_negative_controls)
    intake_ready_str = "true" if summary.telemetry_intake_ready else "false"
    playtests_rel = "reports/playtests/" if playtests_dir == DEFAULT_PLAYTESTS_DIR else str(playtests_dir)
    playtests_present = (
        "directory present"
        if playtests_dir.is_dir()
        else "directory absent — awaiting external human recordings"
    )
    if summary.independent_human_sessions == 0:
        honesty_statement = (
            f"> `independent_human_sessions` is honestly **`0`** because zero external blind human "
            f"volunteers have been recorded into `{playtests_rel}` yet ({playtests_present}). "
            f"The synthetic harness dry-run (`{synthetic_out}`) verifies end-to-end schema validation, "
            f"rubric scoring, and anti-spoofing defenses ONLY and is strictly excluded from human session counts."
        )
    else:
        honesty_statement = (
            f"> `independent_human_sessions` is **`{summary.independent_human_sessions}`**, counted strictly "
            f"from validated external blind human session files under `{playtests_rel}` "
            f"(human release gate: **`{summary.human_gate_status}`**). "
            f"The synthetic harness dry-run (`{synthetic_out}`) verifies end-to-end schema validation, "
            f"rubric scoring, and anti-spoofing defenses ONLY and is strictly excluded from human session counts and averages."
        )

    lines: list[str] = [
        "# M101 Independent Human Blind Playtest Harness & Anti-Spoofing Audit",
        "# (M101 独立真人盲测框架、评分引擎与防伪造零粉饰审计报告)",
        "",
        f"- **Harness & Validator Status (框架与校验器状态)**: **`{summary.harness_status}`** (`100%` live, deterministic, stdlib-only)",
        f"- **Human Playtest Release Gate (真人盲测放行门状态 — 零粉饰)**: **`{summary.human_gate_status}`** (`{summary.independent_human_sessions} / {MIN_HUMAN_COHORT_SESSIONS}` verified independent human sessions)",
        f"- **Report-70 Gap Addressed (闭环缺口)**: High Gap #1 — `DUAL_TRUTH_QA_CRITICS` (M100 baseline `58.0%` depth; Law 1 Zero-Greenwashing)",
        f"- **Zero-Greenwashing Counters (零粉饰核心计数)**: `independent_human_sessions: {summary.independent_human_sessions}` | `synthetic_dryruns_verified: {summary.synthetic_dryruns_verified}` | `rejected_sessions: {summary.rejected_sessions}`",
        f"- **Anti-Spoofing Negative Controls (防伪造反例自检)**: **`{nc_passed} / {nc_total}` PASS**",
        f"- **Live Telemetry Intake Pipeline (`client_telemetry_v1`)**: `telemetry_intake_ready: {intake_ready_str}` (`{t_nc_passed} / {t_nc_total}` intake negative controls PASS; recorder `tools/record_human_playtest.py`)",
        f"- **Build Anchor & Deterministic Audit Hash (构建锚点与确定性摘要)**: commit `{summary.build_commit}` | hash `{summary.audit_state_hash_hex}`",
        "",
        "> **Zero-Greenwashing Honesty Statement (零粉饰诚实声明 — Report-70 Law 1):**  ",
        honesty_statement,
        "",
        "---",
        "",
        "## 1. Human Cohort Ergonomics Rollup (`independent_human` ONLY)",
        "## (独立真人盲测队列体验汇总 — 严禁混入合成样例)",
        "",
        "| Metric (指标) | Measured Value (实测值) | Release Gate Floor (放行门槛) | Status |",
        "|---|---:|---:|:---:|",
        f"| Verified Independent Human Sessions (有效独立真人场次) | `{summary.independent_human_sessions}` | `>= {MIN_HUMAN_COHORT_SESSIONS}` | **`{'PASS' if summary.independent_human_sessions >= MIN_HUMAN_COHORT_SESSIONS else 'AWAITING_HUMANS'}`** |",
        f"| Synthetic Harness Dry-Runs Verified (合成自检已验证) | `{summary.synthetic_dryruns_verified}` | `>= 1` (never counts as human) | **`{'PASS' if summary.synthetic_dryruns_verified >= 1 else 'FAIL'}`** |",
        f"| Rejected / Spoofed Sessions Caught (拦截非法/伪造场次) | `{summary.rejected_sessions}` | `== 0` in archive | **`{'PASS' if summary.rejected_sessions == 0 else 'FAIL'}`** |",
        f"| Human Cohort SUS Mean / Median (真人 SUS 均值/中位数) | `{_fmt_opt(summary.human_sus_mean)}` / `{_fmt_opt(summary.human_sus_median)}` | `>= {MIN_TAIL_SUS_SCORE:.1f}` | **`{_score_gate_badge(summary.human_sus_mean, MIN_TAIL_SUS_SCORE)}`** |",
        f"| Human Cohort Tail-Risk Worst SUS (最弱场次 SUS 尾险) | `{_fmt_opt(summary.human_sus_worst)}` | `>= {MIN_TAIL_SUS_SCORE:.1f}` | **`{_score_gate_badge(summary.human_sus_worst, MIN_TAIL_SUS_SCORE)}`** |",
        f"| Human Ergonomics Composite Mean (综合体验评分均值) | `{_fmt_opt(summary.human_ergonomics_mean)}` | `>= {MIN_MEAN_ERGONOMICS_SCORE:.1f}` | **`{_score_gate_badge(summary.human_ergonomics_mean, MIN_MEAN_ERGONOMICS_SCORE)}`** |",
        f"| Human Friction Defect Counts `P0 / P1 / P2` (真人缺陷计数) | `{summary.human_p0_total} / {summary.human_p1_total} / {summary.human_p2_total}` | `P0 == 0`, `0` repeated P1 hotspots | **`{'AWAITING_HUMANS' if summary.independent_human_sessions == 0 else ('PASS' if summary.human_p0_total == 0 and not summary.human_repeated_p1_hotspots else 'BLOCKED')}`** |",
        f"| Human 31-Region Song Coverage (大宋31域覆盖) | `{len(summary.human_unique_regions)}/31` (`{_fmt_bps_pct(summary.human_region_coverage_bps)}`; Core `{len(summary.human_core_regions)}/13`, Outer `{len(summary.human_outer_regions)}/18`) | Core `>= 1` & Outer `>= 1` | **`{'AWAITING_HUMANS' if summary.independent_human_sessions == 0 else ('PASS' if summary.human_core_regions and summary.human_outer_regions else 'BLOCKED')}`** |",
        "",
    ]

    if summary.human_scores:
        lines.extend(
            [
                "### 1.1 Verified Independent Human Sessions (已验证独立真人场次明细)",
                "",
                "| Session ID | Tester ID | Duration | Regions (Core/Outer) | Tasks | SUS | P0/P1/P2 | Ergonomics |",
                "|---|---|---:|:---:|:---:|---:|:---:|---:|",
            ]
        )
        for hs in summary.human_scores:
            lines.append(
                f"| `{hs.session_id}` | `{hs.tester_id}` | `{hs.duration_sec}s` | "
                f"`{len(hs.unique_regions)}` (`{len(hs.unique_core_regions)}/{len(hs.unique_outer_regions)}`) | "
                f"`{hs.tasks_completed_count}/{hs.tasks_total_count}` | `{hs.sus_score_0_100:.1f}` | "
                f"`{hs.p0_count}/{hs.p1_count}/{hs.p2_count}` | **`{hs.ergonomics_score_0_100:.2f}`** |"
            )
        lines.append("")

    lines.extend(
        [
            "---",
            "",
            "## 2. Synthetic Harness Dry-Run Self-Test (Excluded from Human Gate)",
            "## (确定性合成样例全链路自检 — 严禁计入真人场次)",
            "",
            "| Session ID | Participant Kind | Counts as Human? | Duration | Regions (Core/Outer) | View Modes | Tasks | SUS | P0/P1/P2 | Rubric Score (Dry-Run) |",
            "|---|---|:---:|---:|:---:|:---:|:---:|---:|:---:|---:|",
        ]
    )
    for ss in summary.synthetic_scores:
        lines.append(
            f"| `{ss.session_id}` | `{ss.participant_kind}` | **NO (`0`)** | `{ss.duration_sec}s` | "
            f"`{len(ss.unique_regions)}/31` (`{len(ss.unique_core_regions)}C/{len(ss.unique_outer_regions)}O`) | "
            f"`{len(ss.view_modes_tested)}/3` | `{ss.tasks_completed_count}/{ss.tasks_total_count}` | "
            f"`{ss.sus_score_0_100:.1f}` | `{ss.p0_count}/{ss.p1_count}/{ss.p2_count}` | `{ss.ergonomics_score_0_100:.2f}` |"
        )
    lines.append("")

    lines.extend(
        [
            "---",
            "",
            "## 3. Anti-Tautology & Anti-Spoofing Negative Control Matrix",
            "## (防重言式与防伪造反例验证矩阵)",
            "",
            "| Control ID | Adversarial Probe (EN / ZH) | Verdict | Evidence Detail (实测拦截证据) |",
            "|:---:|---|:---:|---|",
        ]
    )
    for nc in summary.negative_controls:
        st = "**PASS**" if nc.passed else "**FAIL**"
        safe_detail = nc.detail.replace("|", "\\|")
        lines.append(
            f"| `{nc.control_id}` | {nc.description_en} ({nc.description_zh}) | {st} | {safe_detail} |"
        )

    if summary.telemetry_negative_controls:
        lines.extend(
            [
                "",
                "### 3.1 Live Telemetry Intake Negative Controls (`client_telemetry_v1` — M108)",
                "",
                "| Control ID | Adversarial Telemetry Probe | Verdict | Evidence Detail |",
                "|:---:|---|:---:|---|",
            ]
        )
        for tnc in summary.telemetry_negative_controls:
            st = "**PASS**" if tnc.passed else "**FAIL**"
            safe_detail = tnc.detail.replace("|", "\\|")
            lines.append(
                f"| `{tnc.control_id}` | {tnc.description_en} | {st} | {safe_detail} |"
            )

    if summary.rejected_records:
        lines.extend(
            [
                "",
                "---",
                "",
                "## 4. Rejected / Invalid Session Files in Playtest Archive",
                "## (已拦截的非法/伪造盲测会话文件)",
                "",
            ]
        )
        for rej in summary.rejected_records:
            lines.append(f"- **`{rej.source}`**:")
            for err in rej.errors:
                lines.append(f"  - {err}")

    lines.extend(
        [
            "",
            "---",
            "",
            "## Next Action to Close Remaining Human Gate",
            "- Launch the live Bevy client interactively (Chinese default UI: `等距实战 [F10]` / `建筑检视 [F10]` / `选项 [O]` / `舆图大观 [M]`) with `--record-playtest E:\\tmp\\jianghu\\raw_<id>.json`, run `python tools/record_human_playtest.py --interactive --telemetry E:\\tmp\\jianghu\\raw_<id>.json --out reports/playtests/<session_id>.json` following [`docs/BLIND_PLAYTEST_PROTOCOL.md`](../../docs/BLIND_PLAYTEST_PROTOCOL.md) for `>= 3` external unassisted human volunteers, and re-run `python tools/blind_playtest_harness.py --audit`.",
            "",
        ]
    )
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=(
            "M101 Independent Human Blind Playtest Validator & Audit Harness "
            "(独立真人盲测校验器与零粉饰审计工具)."
        )
    )
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument(
        "--validate-session",
        type=Path,
        metavar="PATH",
        help="Validate a single playtest session JSON against protocol schema & anti-spoofing rules",
    )
    mode.add_argument(
        "--ingest-telemetry",
        type=Path,
        metavar="PATH",
        help="Validate a raw `client_telemetry_v1` JSON exported by `jianghu_client --record-playtest`",
    )
    mode.add_argument(
        "--dry-run-synthetic",
        action="store_true",
        help="Generate & validate deterministic synthetic dry-run JSON in E:\\tmp\\jianghu (proves human_sessions == 0)",
    )
    mode.add_argument(
        "--audit",
        action="store_true",
        help="Scan reports/playtests/, run synthetic & anti-spoofing self-checks, and write M101 audit report",
    )
    parser.add_argument(
        "--require-human-eligible",
        action="store_true",
        help="With --ingest-telemetry, exit non-zero if telemetry cannot be promoted to independent_human",
    )
    parser.add_argument(
        "--playtests-dir",
        type=Path,
        default=DEFAULT_PLAYTESTS_DIR,
        help="Directory containing archived human playtest session JSON files (default: reports/playtests)",
    )
    parser.add_argument(
        "--synthetic-out",
        type=Path,
        default=DEFAULT_SYNTHETIC_OUT,
        help=r"Output path for synthetic dry-run telemetry JSON (default: E:\tmp\jianghu\m101_synthetic_playtest.json)",
    )
    parser.add_argument(
        "--audit-out",
        type=Path,
        default=DEFAULT_AUDIT_OUT,
        help="Output Markdown path for --audit (default: reports/bevy_showcase/M101_BLIND_PLAYTEST_HARNESS_AUDIT.md)",
    )
    parser.add_argument(
        "--build-commit",
        type=str,
        default=None,
        help="Optional explicit 7..40 hex commit hash override for deterministic test harnesses",
    )
    args = parser.parse_args(argv)

    if args.validate_session is not None:
        res = validate_session_file(args.validate_session)
        print("=== M101 Blind Playtest Session Validator (盲测会话校验器) ===")
        print(f"  File (文件): {res.source}")
        if not res.ok or res.score is None:
            print(f"  Verdict (结论): REJECTED / FAIL ({len(res.errors)} violation(s))")
            for err in res.errors:
                print(f"  [REJECT] {err}")
            return 1
        sc = res.score
        print(
            f"  Verdict (结论): PASS | participant_kind={sc.participant_kind} "
            f"| counts_toward_human_gate={sc.counts_toward_human_gate}"
        )
        print(
            f"  Metrics (评分): duration={sc.duration_sec}s | regions={len(sc.unique_regions)}/31 "
            f"(Core={len(sc.unique_core_regions)}, Outer={len(sc.unique_outer_regions)}) "
            f"| tasks={sc.tasks_completed_count}/{sc.tasks_total_count} ({sc.task_completion_pct:.1f}%) "
            f"| SUS={sc.sus_score_0_100:.1f} | P0/P1/P2={sc.p0_count}/{sc.p1_count}/{sc.p2_count} "
            f"| ergonomics={sc.ergonomics_score_0_100:.2f}"
        )
        return 0

    if args.ingest_telemetry is not None:
        t_res = validate_client_telemetry_file(
            args.ingest_telemetry,
            require_human_eligible=args.require_human_eligible,
        )
        print("=== M108 Live Client Telemetry Validator (`client_telemetry_v1`) ===")
        print(f"  File: {t_res.source}")
        if not t_res.ok or t_res.summary is None:
            print(f"  Verdict: REJECTED / FAIL ({len(t_res.errors)} violation(s))")
            for err in t_res.errors:
                print(f"  [REJECT] {err}")
            return 1
        ts = t_res.summary
        print(
            f"  Verdict: PASS | format={ts.format} | participant_kind={ts.participant_kind} "
            f"| headless={ts.headless} | default_locale={ts.default_locale}"
        )
        print(
            f"  Metrics: duration={ts.duration_sec}s | frames={ts.frame_count} "
            f"| frame_time_p50_us={ts.frame_time_p50_us} | frame_time_p95_us={ts.frame_time_p95_us} "
            f"| regions={len(ts.unique_regions)}/31 | view_modes={list(ts.view_modes_used)} "
            f"| options_opened={ts.options_opened_count} | world_map_opened={ts.world_map_opened_count} "
            f"| combat_encounters={ts.combat_encounters} | friction_markers={ts.friction_marker_count}"
        )
        print(
            f"  Human Promotion: eligible_for_human_promotion={ts.eligible_for_human_promotion} "
            "| counts_toward_human_gate=False (raw telemetry NEVER self-certifies human)"
        )
        if ts.promotion_blockers:
            for blocker in ts.promotion_blockers:
                print(f"  [PROMOTION BLOCKER] {blocker}")
        return 0

    if args.dry_run_synthetic:
        _payload, val_res, summary = run_synthetic_dryrun(
            synthetic_out=args.synthetic_out,
            build_commit=args.build_commit,
        )
        print("=== M101 Synthetic Blind Playtest Dry-Run (确定性合成盲测自检) ===")
        print(f"  Trace Written (合成轨迹): {args.synthetic_out}")
        if not val_res.ok or val_res.score is None:
            for err in val_res.errors:
                print(f"  [FAIL] {err}")
            return 1
        assert summary.independent_human_sessions == 0, "Zero-greenwashing invariant broken!"
        assert summary.synthetic_dryruns_verified == 1, "Synthetic dryrun verification count mismatch!"
        sc = val_res.score
        print(
            f"  Zero-Greenwashing Proof (零粉饰校验): "
            f"independent_human_sessions={summary.independent_human_sessions} | "
            f"synthetic_dryruns_verified={summary.synthetic_dryruns_verified}"
        )
        print(
            f"  Dry-Run Rubric Score (合成评分验证): regions={len(sc.unique_regions)}/31 "
            f"(Core={len(sc.unique_core_regions)}, Outer={len(sc.unique_outer_regions)}) | "
            f"view_modes={len(sc.view_modes_tested)}/3 | tasks={sc.tasks_completed_count}/{sc.tasks_total_count} | "
            f"SUS={sc.sus_score_0_100:.1f} | ergonomics={sc.ergonomics_score_0_100:.2f} | "
            f"audit_hash={summary.audit_state_hash_hex}"
        )
        return 0

    # --audit mode
    summary = run_full_audit(
        playtests_dir=args.playtests_dir,
        synthetic_out=args.synthetic_out,
        audit_out=args.audit_out,
        build_commit=args.build_commit,
    )
    nc_pass = sum(1 for nc in summary.negative_controls if nc.passed)
    nc_tot = len(summary.negative_controls)
    t_nc_pass = sum(1 for nc in summary.telemetry_negative_controls if nc.passed)
    t_nc_tot = len(summary.telemetry_negative_controls)
    intake_ready_str = "true" if summary.telemetry_intake_ready else "false"
    print("=== M101/M108 Blind Playtest Protocol & Live Telemetry Audit ===")
    print(
        f"  Harness Status: {summary.harness_status} | Negative Controls: {nc_pass}/{nc_tot} PASS "
        f"| Telemetry Intake Controls: {t_nc_pass}/{t_nc_tot} PASS | telemetry_intake_ready={intake_ready_str}"
    )
    print(f"  Human Gate Status: {summary.human_gate_status}")
    print(
        f"  Counters: independent_human_sessions={summary.independent_human_sessions} | "
        f"synthetic_dryruns_verified={summary.synthetic_dryruns_verified} | "
        f"rejected_sessions={summary.rejected_sessions}"
    )
    print(f"  Audit Hash: {summary.audit_state_hash_hex} (commit={summary.build_commit})")
    print(f"  Audit Report Written: {args.audit_out}")
    if summary.rejected_records:
        for rej in summary.rejected_records:
            print(f"  [REJECTED ARCHIVE FILE] {rej.source}: {rej.errors[0]}")
    return 0 if summary.harness_status == "PASS" else 1


if __name__ == "__main__":
    raise SystemExit(main())
