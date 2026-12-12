from __future__ import annotations

import hashlib
import json
import re
import subprocess
from pathlib import Path
from statistics import mean, median


ROOT = Path(__file__).resolve().parents[4]
OUT = ROOT / "godot/reports/next_stage/b01/world_duel_source_qi_20261008"
LOG = ROOT / "godot/reports/next_stage/b01/b01_world_duel_source_qi_gut_20261008.log"
CAPTURE = OUT / "capture_report.json"
CONTINUOUS_CAPTURE = OUT / "continuous_capture_report.json"
OUTPUT = OUT / "seed_sweep_report.json"
GUT_SOURCE = ROOT / "godot/tests/unit/test_world_sparring_duel_playtest.gd"

RESULT_PATTERN = re.compile(
    r"^B01 detached full duel (?P<label>baseline|control) seed (?P<seed>\d+): "
    r"(?P<result>player_win|defeat|draw) at tick (?P<tick>\d+); "
    r"player HP (?P<player_hp>\d+), rival HP (?P<rival_hp>\d+); "
    r"(?P<actions>\d+) actions, (?P<hits>\d+) hits, (?P<misses>\d+) misses$"
)


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def git(*args: str) -> str:
    completed = subprocess.run(
        ["git", *args], cwd=ROOT, check=True, text=True, capture_output=True
    )
    return completed.stdout.strip()


def summarize(results: list[dict[str, object]]) -> dict[str, object]:
    hp = [int(item["rival_hp"]) for item in results]
    return {
        "trials": len(results),
        "player_wins": sum(item["terminal_result"] == "player_win" for item in results),
        "defeats": sum(item["terminal_result"] == "defeat" for item in results),
        "draws": sum(item["terminal_result"] == "draw" for item in results),
        "rival_hp_mean": round(mean(hp), 3),
        "rival_hp_median": round(median(hp), 3),
        "rival_hp_range": [min(hp), max(hp)],
    }


def main() -> None:
    lines = LOG.read_text(encoding="utf-8-sig").splitlines()
    results: list[dict[str, object]] = []
    for line in lines:
        match = RESULT_PATTERN.match(line.strip())
        if match is None:
            continue
        item = match.groupdict()
        label = str(item["label"])
        scenario_id = (
            "rt.scenario.b01_world_duel_baseline_timing"
            if label == "baseline"
            else "rt.scenario.b01_world_duel_control_timing"
        )
        suffix = scenario_id.removeprefix("rt.scenario.")
        seed = int(item["seed"])
        results.append({
            "label": label,
            "scenario_id": scenario_id,
            "battle_id": f"rt.battle.b01_full_policy_{suffix}_{seed}",
            "seed": seed,
            "terminal_result": item["result"],
            "combat_tick": int(item["tick"]),
            "player_hp": int(item["player_hp"]),
            "rival_hp": int(item["rival_hp"]),
            "actions": int(item["actions"]),
            "hits": int(item["hits"]),
            "misses": int(item["misses"]),
        })
    results.sort(key=lambda item: (int(item["seed"]), str(item["label"])))
    if len(results) != 20 or not any("13/13 passed" in line for line in lines):
        raise SystemExit(f"Expected 20 trials and a passing 13-test GUT run; got {len(results)}.")

    baseline = [item for item in results if item["label"] == "baseline"]
    control = [item for item in results if item["label"] == "control"]
    control_by_seed = {int(item["seed"]): int(item["rival_hp"]) for item in control}
    matched = {"control_lower": 0, "control_higher": 0, "equal": 0}
    for item in baseline:
        control_hp = control_by_seed[int(item["seed"])]
        baseline_hp = int(item["rival_hp"])
        if control_hp < baseline_hp:
            matched["control_lower"] += 1
        elif control_hp > baseline_hp:
            matched["control_higher"] += 1
        else:
            matched["equal"] += 1

    capture = json.loads(CAPTURE.read_text(encoding="utf-8"))
    continuous = json.loads(CONTINUOUS_CAPTURE.read_text(encoding="utf-8"))
    gut_match = re.search(r"(?m)^Time\s+(\d+\.\d+)s$", "\n".join(lines))
    report = {
        "schema": "jianghu.b01.detached_world_duel_source_qi_seed_sweep.v1",
        "captured_date": "2026-10-08",
        "tested_head": git("rev-parse", "HEAD"),
        "working_tree_was_dirty": bool(git("status", "--porcelain")),
        "gut_log": str(LOG.relative_to(ROOT)).replace("\\", "/"),
        "gut_log_sha256": sha256(LOG),
        "test_source_sha256": sha256(GUT_SOURCE),
        "project_root": "godot/",
        "engine": capture.get("engine", {}).get("string", ""),
        "gut": "9.6.0",
        "content_directory": "res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1",
        "content_hash": capture.get("content_hash", ""),
        "candidate_only": True,
        "route": {
            "test": "res://tests/unit/test_world_sparring_duel_playtest.gd::_run_candidate_policy_duel",
            "simulation": "RtBattleFactory.begin + RtBattleStep.step",
            "player_policy": "opening draft selected by test policy, then Auto mode",
            "rival_policy": "authored NPC policy",
            "draft_policy": "select one offered copy per unique source skill first, then fill to the authored selection count",
            "matched_seed_range": [71000, 71009],
            "trial_count": len(results),
        },
        "owner_selected_candidate_policies": {
            "legacy_damage_mapping": "fixed median divided by 5",
            "hit_chance": "preserve per-skill legacy hit chance with deterministic rolls and explicit save/RNG compatibility",
            "cooldown": "count the actor's future action windows",
            "stun_starting_tuning": "30 realtime ticks per legacy turn; Chen Yu's two-turn Leiyin stun maps to 60 ticks",
            "chill": "delay the target's future action windows by the mapped duration",
            "deck_frequency": "two copies per source skill",
            "speed": "scale action cycle by source speed ratio",
            "range": "keep RT cell range",
            "poise_tuning": "40/35 for this detached candidate only; not world character stats",
            "timing": "try the current unvalidated timing profiles in the detached duel",
            "source_turn_cadence": "30 RT ticks per legacy turn",
            "source_qi_regeneration": {"world_player": 6, "rival": 5},
            "topology": "blocked pending authoritative source cell portals and interior wall geometry",
        },
        "results": results,
        "summary": {
            "baseline": summarize(baseline),
            "control": summarize(control),
            "matched_seed_rival_hp_comparison": matched,
        },
        "validation": {
            "focused_gut": {
                "command": "Godot_v4.6.2-stable_win64_console.exe --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_world_sparring_duel_playtest -gexit",
                "result": "pass",
                "scripts": 1,
                "tests": 13,
                "assertions": 1492,
                "failures": 0,
                "elapsed_seconds": float(gut_match.group(1)) if gut_match else None,
            },
        },
        "visual_evidence": {
            "boundary_capture_report": str(CAPTURE.relative_to(ROOT)).replace("\\", "/"),
            "continuous_capture_report": str(CONTINUOUS_CAPTURE.relative_to(ROOT)).replace("\\", "/"),
            "walkthrough_manifest": "reports/next_stage/b01/world_duel_source_qi_20261008/evidence_manifest.json",
            "extended_walkthrough": "reports/next_stage/b01/world_duel_source_qi_20261008/jianghu_next_stage_walkthrough_2026-10-08_full_world_duel_qi.mp4",
            "scope": "The 120-second continuous game-side capture and tick-30 screenshots cover candidate behavior; they are not human input or balance acceptance.",
        },
        "limits": [
            "The trials use an automated player policy against the authored NPC policy; there was no ordinary human input or balance review.",
            "The sweep is deterministic candidate evidence, not a balance target or a production win-rate estimate.",
            "The source-turn cadence changes candidate outcomes; this report does not attribute outcomes to Qi alone or recommend combat tuning.",
            "The detached route does not run production world battle entry, canonical saves, settlement, or rewards.",
            "The source-geometry hold remains active; B01 world entry and B02 remain closed.",
        ],
    }
    OUTPUT.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({
        "report": str(OUTPUT.relative_to(ROOT)).replace("\\", "/"),
        "sha256": sha256(OUTPUT),
        "summary": report["summary"],
    }, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
