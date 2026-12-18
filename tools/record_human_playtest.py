#!/usr/bin/env python3
"""
M108 — Live Human Blind-Playtest Session Intake & Chinese Volunteer Questionnaire CLI.

Merges raw `client_telemetry_v1` JSON recorded by `jianghu_client --record-playtest <path>`
with post-session Brooke 10-item SUS + friction questionnaire answers into a validated
blind-playtest session JSON compliant with `docs/BLIND_PLAYTEST_PROTOCOL.md`.

Report-70 Law 1 Zero-Greenwashing & Anti-Spoofing Guard:
  - Raw `client_telemetry_v1` NEVER self-certifies `independent_human` (client always emits
    `participant_kind: "synthetic_harness_dryrun"`).
  - Promotion to `independent_human` is STRICTLY REJECTED if ANY of the following holds:
      * `telemetry.headless == true`
      * `telemetry.duration_sec < 600` (10-minute minimum human floor)
      * `telemetry.frame_count < 1800` (minimum interactive frame floor)
      * `telemetry.frame_time_p50_us > telemetry.frame_time_p95_us` or forged `participant_kind`
      * `tester_id` matches bot / AI agent / synthetic / developer-self patterns
      * `blind_unassisted != true` or `first_exposure != true`
      * Merged session fails `tools/blind_playtest_harness.py` full schema & coverage validation

Pure stdlib Python, 100% deterministic, zero writes to C: or D:.

Usage:
    python tools/record_human_playtest.py --from-client-telemetry <telemetry.json> --answers-json <answers.json> --out <session.json>
    python tools/record_human_playtest.py --interactive --telemetry <telemetry.json> --out <session.json>
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Callable

# Ensure clean UTF-8 output under Windows PowerShell / piped stdout.
sys.stdout.reconfigure(encoding="utf-8", errors="replace")
sys.stderr.reconfigure(encoding="utf-8", errors="replace")

REPO_ROOT = Path(__file__).resolve().parent.parent
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from tools import blind_playtest_harness as bph  # noqa: E402

# Player-facing Chinese (中文) 10-item Brooke System Usability Scale (1=非常不同意 .. 5=非常同意).
CHINESE_SUS_QUESTIONS: tuple[str, ...] = (
    "1. 我愿意经常游玩或深入体验这款《行者江湖》试玩版本。",
    "2. 我觉得游戏的操作逻辑与界面排布过于复杂。",
    "3. 我觉得这款游戏整体容易上手。",
    "4. 我觉得需要有人在旁解释或协助，才能顺利游玩本作。",
    "5. 我觉得游戏各项功能（等距实战 [F10]、建筑检视 [F10]、选项 [O]、舆图大观 [M]、战斗与营生）衔接自然、整合良好。",
    "6. 我觉得游戏界面提示、键位或反馈存在过多前后不一致之处。",
    "7. 我认为大多数玩家都能较快掌握本作的基本游玩方式。",
    "8. 我觉得在实际游玩时操作别扭、繁琐。",
    "9. 我在探索大宋三十一域、切换视角与实战操作时感到有把握。",
    "10. 在能顺畅游玩之前，我需要先学习大量额外前置知识。",
)

# Player-facing Chinese (中文) rubric task checklist mapped 1:1 to canonical protocol task IDs & phases.
CHINESE_TASK_CHECKLIST: tuple[tuple[str, str, str], ...] = (
    (
        "task_iso_onboarding_walk",
        "onboarding_iso_cutaway",
        "在默认「等距实战 [F10]」下完成移动、跳跃/轻功与镜头旋转缩放",
    ),
    (
        "task_iso_cutaway_interior",
        "onboarding_iso_cutaway",
        "进入清河镇等室内剖面建筑并看清室内布局",
    ),
    (
        "task_f10_archviz_toggle",
        "archviz_dev_camera",
        "通过 [F10] 或顶栏按钮在「等距实战 [F10]」与「建筑检视 [F10]」间切换并返回",
    ),
    (
        "task_archviz_camera_controls",
        "archviz_dev_camera",
        "在「建筑检视 [F10]」中体验视高、俯仰或视野缩放并观察屋顶与建筑细部",
    ),
    (
        "task_atlas_core_travel",
        "world_atlas_navigation",
        "打开「舆图大观 [M]」并传送至至少 2 处核心区域（清河镇/汴京御街等 R1–R13）",
    ),
    (
        "task_atlas_outer_travel",
        "world_atlas_navigation",
        "通过「舆图大观 [M]」传送至至少 2 处外域宏景（临安西湖/景德御窑等 R14–R31）",
    ),
    (
        "task_combat_deck_cycle",
        "combat_boss_readability",
        "体验实战普攻/格挡/闪避、供物牌组翻页（[Q]/[E]）或门派招式",
    ),
    (
        "task_boss_encounter_readability",
        "combat_boss_readability",
        "参与首领/城寨/地宫遭遇战并判断招式前摇与受击反馈清晰度",
    ),
    (
        "task_culinary_loop",
        "culinary_bounty_economy",
        "尝试大宋食肆/点茶烹饪交互或打开角色抽屉 [C] 查看营生页签",
    ),
    (
        "task_bounty_economy_loop",
        "culinary_bounty_economy",
        "体验六扇门悬赏榜、商行交易或「选项 [O]」设置调整",
    ),
    (
        "task_debrief_sus_complete",
        "debrief_sus_triage",
        "完成本次 10 题中文 SUS 易用性问卷与 4 题盲测复盘口述",
    ),
)

# Player-facing Chinese (中文) 4-question blind debrief prompt.
CHINESE_DEBRIEF_QUESTIONS: tuple[tuple[str, str], ...] = (
    ("core_goal", "复盘 1/4：你理解本作的核心玩法目标是什么？"),
    ("view_modes", "复盘 2/4：「等距实战 [F10]」与「建筑检视 [F10]」的区别是否直观？"),
    ("world_atlas", "复盘 3/4：打开「舆图大观 [M]」跨州域传送与查看大宋地理时，最顺手或最困惑的是什么？"),
    ("combat_economy", "复盘 4/4：战斗读招、十二时辰/点茶/六扇门营生或「选项 [O]」中，哪一点最影响体验？"),
)

_REASON_TO_CATEGORY: dict[str, str] = {
    "onboarding": "onboarding_hud",
    "hud": "onboarding_hud",
    "options": "onboarding_hud",
    "cutaway": "iso_cutaway",
    "interior": "iso_cutaway",
    "archviz": "archviz_toggle",
    "f10": "archviz_toggle",
    "camera": "camera_controls",
    "atlas": "world_atlas",
    "map": "world_atlas",
    "stream": "region_streaming",
    "loading": "region_streaming",
    "combat": "combat_deck",
    "deck": "combat_deck",
    "boss": "boss_readability",
    "telegraph": "boss_readability",
    "culinary": "culinary_loop",
    "tea": "culinary_loop",
    "bounty": "bounty_economy",
    "trade": "bounty_economy",
    "economy": "bounty_economy",
    "locale": "localization",
    "i18n": "localization",
    "font": "localization",
    "hitch": "performance_stability",
    "fps": "performance_stability",
    "frame": "performance_stability",
    "perf": "performance_stability",
    "stall": "performance_stability",
}


@dataclass
class IntakeResult:
    ok: bool
    session: dict[str, Any] | None = None
    validation: bph.ValidationResult | None = None
    errors: list[str] = field(default_factory=list)


def _canonical_json_sha256(obj: Any) -> str:
    payload = json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    return hashlib.sha256(payload).hexdigest()


def _map_reason_to_category(reason: str) -> str:
    low = reason.strip().lower()
    if low in bph.VALID_FRICTION_CATEGORIES:
        return low
    for needle, cat in _REASON_TO_CATEGORY.items():
        if needle in low:
            return cat
    return "onboarding_hud"


def _map_client_view_mode(vm: str | None) -> str:
    if vm in bph.REQUIRED_VIEW_MODES:
        return str(vm)
    if vm in bph.CLIENT_VIEW_MODE_TO_SESSION_MODE:
        return bph.CLIENT_VIEW_MODE_TO_SESSION_MODE[str(vm)]
    return "play_isometric"


def _derive_regions_visited(region_ids: tuple[int, ...], duration_sec: int) -> list[dict[str, Any]]:
    """
    Convert ordered raw `client_telemetry_v1.regions_visited` (list of 1..=31 IDs) into
    protocol-compliant monotonic `{region_id, timestamp_sec, dwell_sec}` entries using
    deterministic integer arithmetic.
    """
    ordered_unique: list[int] = []
    seen: set[int] = set()
    for rid in region_ids:
        if rid not in seen:
            seen.add(rid)
            ordered_unique.append(rid)

    n = len(ordered_unique)
    records: list[dict[str, Any]] = []
    for idx, rid in enumerate(ordered_unique):
        ts = (idx * duration_sec) // n
        next_ts = ((idx + 1) * duration_sec) // n
        dwell = max(0, next_ts - ts)
        records.append(
            {
                "region_id": rid,
                "timestamp_sec": ts,
                "dwell_sec": dwell,
            }
        )
    return records


def _default_task_completion_map(tel_summary: bph.ClientTelemetrySummary) -> dict[str, bool]:
    has_iso = "play_isometric" in tel_summary.session_view_modes
    has_archviz = "archviz_dev" in tel_summary.session_view_modes
    has_atlas = "world_map_atlas" in tel_summary.session_view_modes
    core_count = sum(1 for r in tel_summary.unique_regions if r <= bph.CORE_REGION_MAX)
    outer_count = sum(1 for r in tel_summary.unique_regions if r > bph.CORE_REGION_MAX)
    has_combat = tel_summary.combat_encounters >= 1
    return {
        "task_iso_onboarding_walk": has_iso,
        "task_iso_cutaway_interior": has_iso,
        "task_f10_archviz_toggle": has_iso and has_archviz,
        "task_archviz_camera_controls": has_archviz,
        "task_atlas_core_travel": has_atlas and core_count >= 1,
        "task_atlas_outer_travel": has_atlas and outer_count >= 1,
        "task_combat_deck_cycle": has_combat,
        "task_boss_encounter_readability": has_combat,
        "task_culinary_loop": has_iso,
        "task_bounty_economy_loop": tel_summary.options_opened_count >= 1 or has_iso,
        "task_debrief_sus_complete": True,
    }


def _build_tasks_from_map(
    task_results: dict[str, bool],
    duration_sec: int,
    *,
    unassisted: bool,
) -> list[dict[str, Any]]:
    tasks: list[dict[str, Any]] = []
    total = len(CHINESE_TASK_CHECKLIST)
    for idx, (task_id, phase, _zh_label) in enumerate(CHINESE_TASK_CHECKLIST):
        # Deterministic monotonic timestamps strictly within 0..=duration_sec.
        ts = min(duration_sec, ((idx + 1) * duration_sec) // (total + 1))
        completed = bool(task_results.get(task_id, False))
        tasks.append(
            {
                "task_id": task_id,
                "phase": phase,
                "timestamp_sec": ts,
                "completed": completed,
                "unassisted": unassisted,
            }
        )
    return tasks


def _build_friction_events(
    raw_markers: list[dict[str, Any]],
    answers: dict[str, Any],
    default_region_id: int,
    duration_sec: int,
) -> tuple[list[dict[str, Any]], list[str]]:
    errors: list[str] = []
    events: list[dict[str, Any]] = []
    used_ids: set[str] = set()

    def _alloc_id(preferred: str | None, prefix: str, seq: int) -> str:
        if isinstance(preferred, str) and preferred.strip() and preferred.strip() not in used_ids:
            cid = preferred.strip()
        else:
            cid = f"{prefix}_{seq:03d}"
            while cid in used_ids:
                seq += 1
                cid = f"{prefix}_{seq:03d}"
        used_ids.add(cid)
        return cid

    # Optional explicit friction entries provided in answers (`friction_events` or `friction_notes`).
    explicit_list = answers.get("friction_events")
    if explicit_list is None:
        explicit_list = answers.get("friction_notes")
    if explicit_list is not None:
        if not isinstance(explicit_list, list):
            errors.append("[Intake] `friction_notes` / `friction_events` in answers must be a JSON array.")
        else:
            for idx, item in enumerate(explicit_list):
                if not isinstance(item, dict):
                    errors.append(f"[Intake] Answer friction entry [{idx}] must be an object.")
                    continue
                ts = item.get("timestamp_sec")
                if not isinstance(ts, int) or isinstance(ts, bool) or not (0 <= ts <= duration_sec):
                    errors.append(
                        f"[Intake] Answer friction entry [{idx}].timestamp_sec must be int in 0..={duration_sec}, got {ts!r}."
                    )
                    continue
                rid = item.get("region_id", default_region_id)
                vm = _map_client_view_mode(item.get("view_mode"))
                sev = item.get("severity", "P2")
                cat_raw = item.get("category", "onboarding_hud")
                cat = cat_raw if isinstance(cat_raw, str) else "onboarding_hud"
                summary = item.get("summary")
                if not isinstance(summary, str) or not summary.strip():
                    errors.append(f"[Intake] Answer friction entry [{idx}].summary must be a non-empty string.")
                    continue
                rec = item.get("recovered_unassisted", True)
                events.append(
                    {
                        "event_id": _alloc_id(item.get("event_id"), "fr_human", idx + 1),
                        "timestamp_sec": ts,
                        "region_id": rid,
                        "view_mode": vm,
                        "severity": sev,
                        "category": cat,
                        "summary": summary.strip(),
                        "recovered_unassisted": rec,
                    }
                )

    # Also incorporate client telemetry `friction_markers` unless an explicit note already covered that timestamp.
    covered_timestamps = {ev["timestamp_sec"] for ev in events}
    for idx, marker in enumerate(raw_markers):
        ts = int(marker["timestamp_sec"])
        if ts in covered_timestamps:
            continue
        reason = str(marker["reason"]).strip()
        rid = int(marker["region_id"]) if marker.get("region_id") is not None else default_region_id
        vm = _map_client_view_mode(marker.get("view_mode"))
        events.append(
            {
                "event_id": _alloc_id(None, "fr_tel", idx + 1),
                "timestamp_sec": ts,
                "region_id": rid,
                "view_mode": vm,
                "severity": "P2",
                "category": _map_reason_to_category(reason),
                "summary": f"Client telemetry friction marker: {reason}",
                "recovered_unassisted": True,
            }
        )

    events.sort(key=lambda e: (int(e["timestamp_sec"]), str(e["event_id"])))
    return events, errors


def merge_telemetry_and_answers(
    telemetry_raw: Any,
    answers_raw: Any,
    *,
    telemetry_source: str = "<telemetry>",
    answers_source: str = "<answers>",
) -> IntakeResult:
    """
    Deterministically merge raw `client_telemetry_v1` with human questionnaire answers,
    enforcing ALL Report-70 anti-spoofing guards before producing a validated session dict.
    """
    errors: list[str] = []

    # 1. Strictly validate raw `client_telemetry_v1` invariants first.
    tel_res = bph.validate_client_telemetry_dict(
        telemetry_raw,
        source=telemetry_source,
        require_human_eligible=False,
    )
    if not tel_res.ok or tel_res.summary is None:
        return IntakeResult(ok=False, errors=list(tel_res.errors))
    tel_sum = tel_res.summary

    if not isinstance(answers_raw, dict):
        return IntakeResult(
            ok=False,
            errors=[f"[Intake] Answers payload `{answers_source}` must be a JSON object."],
        )

    # 2. Resolve target `participant_kind` (defaults to `independent_human` for human intake).
    participant_kind = answers_raw.get("participant_kind", "independent_human")
    if not isinstance(participant_kind, str) or participant_kind not in bph.VALID_PARTICIPANT_KINDS:
        errors.append(
            f"[Intake] `participant_kind` must be one of {bph.VALID_PARTICIPANT_KINDS}, "
            f"got {participant_kind!r}."
        )

    tester_id = answers_raw.get("tester_id")
    if not isinstance(tester_id, str) or not tester_id.strip():
        errors.append("[Intake] `tester_id` must be a non-empty identifier string.")

    blind_unassisted = answers_raw.get("blind_unassisted")
    if not isinstance(blind_unassisted, bool):
        errors.append(
            f"[Attestation] `blind_unassisted` must be a strict boolean, got {blind_unassisted!r}."
        )

    first_exposure = answers_raw.get("first_exposure")
    if not isinstance(first_exposure, bool):
        errors.append(
            f"[Attestation] `first_exposure` must be a strict boolean, got {first_exposure!r}."
        )

    # 3. STRICT Anti-Spoofing Guard for promotion to `independent_human`.
    if participant_kind == "independent_human":
        if tel_sum.headless is True:
            errors.append(
                "[Anti-Greenwashing] Promotion to `independent_human` REJECTED: "
                "`telemetry.headless` is `true` (headless/automated runs cannot certify human play)."
            )
        if tel_sum.duration_sec < bph.MIN_HUMAN_DURATION_SEC:
            errors.append(
                "[Anti-Greenwashing] Promotion to `independent_human` REJECTED: "
                f"`telemetry.duration_sec` ({tel_sum.duration_sec}s) < {bph.MIN_HUMAN_DURATION_SEC}s floor."
            )
        if tel_sum.frame_count < bph.MIN_HUMAN_FRAME_COUNT:
            errors.append(
                "[Anti-Greenwashing] Promotion to `independent_human` REJECTED: "
                f"`telemetry.frame_count` ({tel_sum.frame_count}) < {bph.MIN_HUMAN_FRAME_COUNT} floor."
            )
        if isinstance(tester_id, str) and tester_id.strip():
            spoof_reason = bph.detect_spoofed_human_tester_id(tester_id)
            if spoof_reason is not None:
                errors.append(
                    f"[Anti-Greenwashing] Promotion to `independent_human` REJECTED: {spoof_reason}."
                )
        if blind_unassisted is not True:
            errors.append(
                "[Anti-Greenwashing] Promotion to `independent_human` REJECTED: "
                "`blind_unassisted` must strictly be `true`."
            )
        if first_exposure is not True:
            errors.append(
                "[Anti-Greenwashing] Promotion to `independent_human` REJECTED: "
                "`first_exposure` must strictly be `true`."
            )

    # 4. Validate & compute Brooke 10-item SUS score.
    sus_answers = answers_raw.get("sus_answers_1_5")
    sus_score: float | None = None
    if not isinstance(sus_answers, list) or len(sus_answers) != 10:
        errors.append("[SUS] `sus_answers_1_5` must be a 10-element integer list (each in 1..=5).")
    else:
        try:
            sus_score = bph.compute_sus_from_answers(sus_answers)
        except ValueError as exc:
            errors.append(f"[SUS] Invalid `sus_answers_1_5`: {exc}")
        else:
            supplied_sus = answers_raw.get("sus_score_0_100")
            if supplied_sus is not None:
                if (
                    not isinstance(supplied_sus, (int, float))
                    or isinstance(supplied_sus, bool)
                    or abs(float(supplied_sus) - sus_score) > 1e-6
                ):
                    errors.append(
                        f"[SUS Parity] Supplied `sus_score_0_100` ({supplied_sus!r}) != "
                        f"Brooke formula result ({sus_score})."
                    )

    # 5. Session ID, notes, optional metadata.
    session_id = answers_raw.get("session_id")
    if session_id is None and isinstance(tester_id, str) and tester_id.strip():
        session_id = f"playtest_{tester_id.strip()}_{tel_sum.build_commit[:8]}"
    if not isinstance(session_id, str) or not session_id.strip():
        errors.append("[Intake] `session_id` must be a non-empty identifier string.")

    notes = answers_raw.get("notes")
    if notes is None and isinstance(answers_raw.get("debrief_answers"), dict):
        debrief = answers_raw["debrief_answers"]
        parts = [f"{k}: {str(v).strip()}" for k, v in debrief.items() if str(v).strip()]
        notes = " | ".join(parts)
    if not isinstance(notes, str):
        errors.append("[Intake] `notes` must be a string (or supplied via `debrief_answers`).")

    if errors:
        return IntakeResult(ok=False, errors=errors)

    assert isinstance(tester_id, str)
    assert isinstance(session_id, str)
    assert isinstance(blind_unassisted, bool)
    assert isinstance(first_exposure, bool)
    assert isinstance(notes, str)
    assert sus_score is not None

    # 6. Build tasks_completed deterministically (explicit list > task_results map > telemetry-derived).
    if "tasks_completed" in answers_raw and answers_raw["tasks_completed"] is not None:
        tasks_completed = answers_raw["tasks_completed"]
    else:
        task_map = _default_task_completion_map(tel_sum)
        if isinstance(answers_raw.get("task_results"), dict):
            for tid, val in answers_raw["task_results"].items():
                if tid in task_map and isinstance(val, bool):
                    task_map[tid] = val
        tasks_completed = _build_tasks_from_map(
            task_map,
            tel_sum.duration_sec,
            unassisted=(participant_kind == "independent_human" and blind_unassisted is True),
        )

    # 7. Merge friction markers from raw telemetry + volunteer friction notes.
    friction_events, fr_errors = _build_friction_events(
        raw_markers=list(telemetry_raw["friction_markers"]),
        answers=answers_raw,
        default_region_id=tel_sum.regions_visited[0],
        duration_sec=tel_sum.duration_sec,
    )
    if fr_errors:
        return IntakeResult(ok=False, errors=fr_errors)

    # 8. Assemble canonical blind-playtest session JSON with tamper-evident telemetry provenance.
    merged: dict[str, Any] = {
        "schema_version": bph.SCHEMA_VERSION,
        "session_id": session_id.strip(),
        "participant_kind": participant_kind,
        "tester_id": tester_id.strip(),
        "blind_unassisted": blind_unassisted,
        "first_exposure": first_exposure,
        "build_commit": tel_sum.build_commit,
        "duration_sec": tel_sum.duration_sec,
        "regions_visited": _derive_regions_visited(tel_sum.regions_visited, tel_sum.duration_sec),
        "view_modes_tested": list(tel_sum.session_view_modes),
        "tasks_completed": tasks_completed,
        "friction_events": friction_events,
        "sus_answers_1_5": list(sus_answers),
        "sus_score_0_100": sus_score,
        "notes": notes.strip(),
        "client_telemetry": {
            "schema_version": tel_sum.schema_version,
            "format": tel_sum.format,
            "source_participant_kind": tel_sum.participant_kind,
            "headless": tel_sum.headless,
            "frame_count": tel_sum.frame_count,
            "frame_time_p50_us": tel_sum.frame_time_p50_us,
            "frame_time_p95_us": tel_sum.frame_time_p95_us,
            "default_locale": tel_sum.default_locale,
            "options_opened_count": tel_sum.options_opened_count,
            "world_map_opened_count": tel_sum.world_map_opened_count,
            "combat_encounters": tel_sum.combat_encounters,
            "telemetry_sha256": _canonical_json_sha256(telemetry_raw),
        },
    }

    if answers_raw.get("facilitator_id") is not None:
        merged["facilitator_id"] = answers_raw["facilitator_id"]
    if answers_raw.get("recording_sha256") is not None:
        merged["recording_sha256"] = answers_raw["recording_sha256"]

    # 9. Final authoritative gate via `blind_playtest_harness.validate_session_dict`.
    val_res = bph.validate_session_dict(merged, source=f"merged({telemetry_source}+{answers_source})")
    if not val_res.ok:
        return IntakeResult(ok=False, session=None, validation=val_res, errors=list(val_res.errors))

    return IntakeResult(ok=True, session=merged, validation=val_res, errors=[])


def _prompt_yes_no(
    prompt_zh: str,
    input_fn: Callable[[str], str],
    output_fn: Callable[[str], None],
    *,
    default: bool | None = None,
) -> bool:
    hint = "[Y/n]" if default is True else ("[y/N]" if default is False else "[y/n]")
    while True:
        raw = input_fn(f"{prompt_zh} {hint}: ").strip().lower()
        if not raw and default is not None:
            return default
        if raw in ("y", "yes", "是", "1", "true"):
            return True
        if raw in ("n", "no", "否", "0", "false"):
            return False
        output_fn("  请输入 y（是）或 n（否）。")


def _prompt_int_range(
    prompt_zh: str,
    low: int,
    high: int,
    input_fn: Callable[[str], str],
    output_fn: Callable[[str], None],
) -> int:
    while True:
        raw = input_fn(f"{prompt_zh} ({low}-{high}): ").strip()
        try:
            val = int(raw)
        except ValueError:
            output_fn(f"  请输入 {low} 到 {high} 之间的整数。")
            continue
        if low <= val <= high:
            return val
        output_fn(f"  超出范围，请输入 {low} 到 {high} 之间的整数。")


def run_interactive_questionnaire(
    telemetry_raw: dict[str, Any],
    *,
    telemetry_source: str = "<telemetry>",
    input_fn: Callable[[str], str] = input,
    output_fn: Callable[[str], None] = print,
) -> IntakeResult:
    """
    Run the player-facing Chinese (`中文`) volunteer blind-playtest questionnaire against a
    validated raw `client_telemetry_v1` payload, then merge & gate with anti-spoofing rules.
    """
    tel_res = bph.validate_client_telemetry_dict(
        telemetry_raw,
        source=telemetry_source,
        require_human_eligible=True,
    )
    if not tel_res.ok or tel_res.summary is None:
        return IntakeResult(ok=False, errors=list(tel_res.errors))
    tel_sum = tel_res.summary

    region_labels_zh = "、".join(
        f"R{rid} {bph.SONG_REGIONS[rid][2]}" for rid in tel_sum.unique_regions
    )
    output_fn("=== 《行者江湖》独立真人盲测问卷录入（中文默认界面版）===")
    output_fn(
        f"已读取客户端实机遥测：时长 {tel_sum.duration_sec} 秒 | 总帧数 {tel_sum.frame_count} | "
        f"默认界面语言={tel_sum.default_locale} | 帧耗时 p50/p95={tel_sum.frame_time_p50_us}/{tel_sum.frame_time_p95_us} us"
    )
    output_fn(f"已踏足区域（{len(tel_sum.unique_regions)}/31）：{region_labels_zh}")
    output_fn(
        f"已触发界面：选项 [O] {tel_sum.options_opened_count} 次 | 舆图大观 [M] {tel_sum.world_map_opened_count} 次 | "
        f"实战遭遇 {tel_sum.combat_encounters} 次 | 自动/手动卡点标记 {tel_sum.friction_marker_count} 条"
    )
    output_fn("")

    tester_id = input_fn(
        "请输入匿名志愿者编号（仅限英文/数字，例如 ext_volunteer_001，勿填真实姓名或开发者/机器人标识）: "
    ).strip()
    default_sid = f"playtest_{tester_id}_{tel_sum.build_commit[:8]}" if tester_id else "playtest_volunteer_001"
    sid_in = input_fn(f"请输入本次会话编号（直接回车默认 {default_sid}）: ").strip()
    session_id = sid_in or default_sid

    fac_in = input_fn("请输入主持人编号（选填，例如 facilitator_01，直接回车跳过）: ").strip()
    facilitator_id: str | None = fac_in or None

    output_fn("\n--- 一、独立盲测声明 ---")
    blind_unassisted = _prompt_yes_no(
        "本次试玩是否全程无剧透、未向主持人求助、完全独立完成？",
        input_fn,
        output_fn,
    )
    first_exposure = _prompt_yes_no(
        "本次是否为首次接触并亲自游玩《行者江湖》该版本？",
        input_fn,
        output_fn,
    )

    output_fn("\n--- 二、系统易用性量表 SUS（1=非常不同意，3=中立，5=非常同意）---")
    sus_answers: list[int] = []
    for q_zh in CHINESE_SUS_QUESTIONS:
        sus_answers.append(_prompt_int_range(q_zh, 1, 5, input_fn, output_fn))

    output_fn("\n--- 三、核心流程完成度确认（对应等距实战 [F10] / 建筑检视 [F10] / 选项 [O] / 舆图大观 [M]）---")
    default_tasks = _default_task_completion_map(tel_sum)
    task_results: dict[str, bool] = {}
    for tid, _phase, label_zh in CHINESE_TASK_CHECKLIST:
        if tid == "task_debrief_sus_complete":
            task_results[tid] = True
            continue
        task_results[tid] = _prompt_yes_no(
            f"是否独立完成：{label_zh}？",
            input_fn,
            output_fn,
            default=default_tasks[tid],
        )

    output_fn("\n--- 四、体验卡点与缺陷补充 ---")
    friction_notes: list[dict[str, Any]] = []
    for idx, marker in enumerate(telemetry_raw["friction_markers"], start=1):
        ts = int(marker["timestamp_sec"])
        reason = str(marker["reason"])
        rid = int(marker["region_id"]) if marker.get("region_id") is not None else tel_sum.regions_visited[0]
        r_zh = bph.SONG_REGIONS[rid][2]
        output_fn(f"遥测卡点 #{idx}：第 {ts} 秒 · R{rid} {r_zh} · 标记原因 `{reason}`")
        sev_raw = input_fn("  请分级（P0=严重阻断 / P1=主要障碍 / P2=轻微摩擦，回车默认 P2）: ").strip().upper()
        sev = sev_raw if sev_raw in bph.VALID_SEVERITIES else "P2"
        desc = input_fn("  请用一句话描述当时遇到的困惑或问题（回车保留默认描述）: ").strip()
        recovered = _prompt_yes_no("  你是否未获提示自行解决了该卡点？", input_fn, output_fn, default=True)
        friction_notes.append(
            {
                "event_id": f"fr_vol_{idx:03d}",
                "timestamp_sec": ts,
                "region_id": rid,
                "view_mode": _map_client_view_mode(marker.get("view_mode")),
                "severity": sev,
                "category": _map_reason_to_category(reason),
                "summary": desc or f"志愿者确认卡点：{reason}",
                "recovered_unassisted": recovered,
            }
        )

    extra_idx = len(friction_notes) + 1
    while _prompt_yes_no("是否需要手动补充一条未自动标记的卡点/缺陷？", input_fn, output_fn, default=False):
        ts = _prompt_int_range(f"  发生时刻（秒，0-{tel_sum.duration_sec}）", 0, tel_sum.duration_sec, input_fn, output_fn)
        rid = _prompt_int_range("  所在大宋区域编号（1=清河镇 .. 31=自贡卓筒盐井）", 1, 31, input_fn, output_fn)
        vm_raw = input_fn("  视角模式（iso_play / archviz_dev / world_map_atlas，回车默认 iso_play）: ").strip()
        sev_raw = input_fn("  严重级别（P0 / P1 / P2，回车默认 P2）: ").strip().upper()
        sev = sev_raw if sev_raw in bph.VALID_SEVERITIES else "P2"
        cat_raw = input_fn(
            f"  问题分类（{'/'.join(bph.VALID_FRICTION_CATEGORIES[:6])} 等，回车默认 onboarding_hud）: "
        ).strip()
        cat = cat_raw if cat_raw in bph.VALID_FRICTION_CATEGORIES else _map_reason_to_category(cat_raw or "onboarding_hud")
        desc = input_fn("  请描述该卡点现象: ").strip() or "志愿者补充体验摩擦记录"
        recovered = _prompt_yes_no("  是否未获提示自行恢复？", input_fn, output_fn, default=True)
        friction_notes.append(
            {
                "event_id": f"fr_vol_{extra_idx:03d}",
                "timestamp_sec": ts,
                "region_id": rid,
                "view_mode": _map_client_view_mode(vm_raw or "iso_play"),
                "severity": sev,
                "category": cat,
                "summary": desc,
                "recovered_unassisted": recovered,
            }
        )
        extra_idx += 1

    output_fn("\n--- 五、盲测复盘四问（如实口述/记录）---")
    debrief_answers: dict[str, str] = {}
    for key, q_zh in CHINESE_DEBRIEF_QUESTIONS:
        ans = input_fn(f"{q_zh}\n  回答: ").strip()
        debrief_answers[key] = ans or "（未补充）"

    answers_payload: dict[str, Any] = {
        "session_id": session_id,
        "participant_kind": "independent_human",
        "tester_id": tester_id,
        "blind_unassisted": blind_unassisted,
        "first_exposure": first_exposure,
        "sus_answers_1_5": sus_answers,
        "task_results": task_results,
        "friction_notes": friction_notes,
        "debrief_answers": debrief_answers,
    }
    if facilitator_id is not None:
        answers_payload["facilitator_id"] = facilitator_id

    return merge_telemetry_and_answers(
        telemetry_raw,
        answers_payload,
        telemetry_source=telemetry_source,
        answers_source="<interactive_zh_questionnaire>",
    )


def _load_json_file(path: Path, label: str) -> tuple[Any | None, str | None]:
    if not path.is_file():
        return None, f"[IO] {label} file not found: {path}"
    try:
        return json.loads(path.read_text(encoding="utf-8")), None
    except (OSError, json.JSONDecodeError) as exc:
        return None, f"[JSON] Failed to parse {label} JSON `{path}`: {exc}"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=(
            "M108 Live Human Blind-Playtest Session Intake & Chinese Volunteer Questionnaire "
            "(merges `client_telemetry_v1` + SUS/friction questionnaire with strict anti-spoofing)."
        )
    )
    parser.add_argument(
        "--from-client-telemetry",
        type=Path,
        default=None,
        metavar="TELEMETRY_JSON",
        help="Raw `client_telemetry_v1` JSON exported by `jianghu_client --record-playtest`",
    )
    parser.add_argument(
        "--telemetry",
        type=Path,
        default=None,
        metavar="TELEMETRY_JSON",
        help="Alias for --from-client-telemetry (primarily used with --interactive)",
    )
    parser.add_argument(
        "--answers-json",
        type=Path,
        default=None,
        metavar="ANSWERS_JSON",
        help="Non-interactive post-session SUS + blind attestation + friction answers JSON",
    )
    parser.add_argument(
        "--interactive",
        action="store_true",
        help="Run the interactive Chinese (`中文`) volunteer questionnaire for a real blind tester",
    )
    parser.add_argument(
        "--out",
        type=Path,
        required=True,
        metavar="SESSION_JSON",
        help="Destination path for the validated blind-playtest session JSON (only written on PASS)",
    )
    args = parser.parse_args(argv)

    telemetry_path = args.from_client_telemetry or args.telemetry
    if telemetry_path is None:
        print("[REJECT] Missing telemetry input: provide --from-client-telemetry <path> or --telemetry <path>.")
        return 1
    if args.interactive and args.answers_json is not None:
        print("[REJECT] Choose either --interactive OR --answers-json, not both.")
        return 1
    if not args.interactive and args.answers_json is None:
        print("[REJECT] Non-interactive mode requires --answers-json <path> (or pass --interactive).")
        return 1

    telemetry_raw, tel_err = _load_json_file(telemetry_path, "Telemetry")
    if tel_err is not None:
        print(f"[REJECT] {tel_err}")
        return 1

    if args.interactive:
        res = run_interactive_questionnaire(
            telemetry_raw,
            telemetry_source=str(telemetry_path),
        )
    else:
        assert args.answers_json is not None
        answers_raw, ans_err = _load_json_file(args.answers_json, "Answers")
        if ans_err is not None:
            print(f"[REJECT] {ans_err}")
            return 1
        res = merge_telemetry_and_answers(
            telemetry_raw,
            answers_raw,
            telemetry_source=str(telemetry_path),
            answers_source=str(args.answers_json),
        )

    print("=== M108 Human Blind-Playtest Session Intake (`client_telemetry_v1`) ===")
    print(f"  Telemetry: {telemetry_path}")
    if not res.ok or res.session is None or res.validation is None or res.validation.score is None:
        print(f"  Verdict: REJECTED / FAIL ({len(res.errors)} violation(s)) — output NOT written.")
        for err in res.errors:
            print(f"  [REJECT] {err}")
        return 1

    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(
        json.dumps(res.session, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    sc = res.validation.score
    print(
        f"  Verdict: PASS | participant_kind={sc.participant_kind} "
        f"| counts_toward_human_gate={sc.counts_toward_human_gate}"
    )
    print(
        f"  Metrics: duration={sc.duration_sec}s | regions={len(sc.unique_regions)}/31 "
        f"| view_modes={list(sc.view_modes_tested)} | tasks={sc.tasks_completed_count}/{sc.tasks_total_count} "
        f"| SUS={sc.sus_score_0_100:.1f} | ergonomics={sc.ergonomics_score_0_100:.2f}"
    )
    print(f"  Session Written: {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
