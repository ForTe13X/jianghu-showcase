"""Force-kill Main's mounted RT Exit at two external process boundaries.

The worker creates a synthetic C01 schema-3 terminal and mounts the public
RtBattleSession. This runner kills the actual Godot engine before Exit or after
Exit has returned to World, then checks a fresh Godot process and save slots.
All project and output paths must be under E:\\Jianghu.
"""

from __future__ import annotations

import argparse
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
from uuid import uuid4

from run_rt_b05_crash_recovery import (
    digest, envelope, marker_wait, phase_environment, require, slots,
    terminate_launcher_tree,
)


WORKER = Path("tests/process/rt_b05_mounted_exit_crash_worker.gd")
SOURCE_FILES = (
    WORKER,
    Path("tests/process/rt_b05_crash_worker.gd"),
    Path("labs/skeleton_lab/main.gd"),
    Path("labs/skeleton_lab/game_state.gd"),
    Path("labs/combat_rt_lab/presentation/battle_session.gd"),
    Path("game/battle/world_sparring_settlement_candidate.gd"),
    Path("core/save_manager.gd"),
    Path("labs/combat_rt_lab/runtime/rt_battle_step.gd"),
    Path("labs/combat_rt_lab/runtime/snapshot_codec.gd"),
    Path("project.godot"),
)
CONTENT_DIR = Path("labs/combat_rt_lab/data/rt_c01_group_decisions")


def child_command(godot: Path, project: Path, mode: str, save_dir: Path,
                  marker: Path) -> list[str]:
    return [str(godot), "--headless", "--path", str(project), "--script",
            "res://tests/process/rt_b05_mounted_exit_crash_worker.gd", "--",
            f"--mode={mode}", f"--save-dir={save_dir.as_posix()}",
            f"--marker={marker.as_posix()}"]


def run_waiting_phase(godot: Path, project: Path, run_dir: Path, case: str,
                      timeout: float) -> dict:
    case_dir = run_dir / case
    save_dir = case_dir / "saves"
    save_dir.mkdir(parents=True)
    marker = case_dir / "ready.json"
    log_path = case_dir / "worker.log"
    engine_pid = 0
    with log_path.open("wb") as log:
        process = subprocess.Popen(
            child_command(godot, project, f"mounted_{case}", save_dir, marker),
            stdout=log, stderr=subprocess.STDOUT,
            env=phase_environment(run_dir, f"mounted_{case}"),
        )
        try:
            ready = marker_wait(process, marker, timeout)
            engine_pid = int(ready.get("engine_pid", 0))
            require(engine_pid > 0, "worker marker lacks the Godot engine PID")
            require(process.poll() is None, "worker exited before OS kill")
            require(ready["mounted_screen"] == "rt_pending", "worker never mounted the public session")
            expected_slots = ready["pending_slots"] if case == "before" else ready["settled_slots"]
            require(slots(save_dir) == expected_slots, "save slots changed after ready marker")
            image = envelope(save_dir)
            expected_hash = ready["pending_hash"] if case == "before" else ready["settled_hash"]
            require(image["state_hash"] == expected_hash,
                    "ready marker differs from durable canonical state")
            ready["launcher_pid"] = process.pid
            ready["pid_at_kill"] = engine_pid
            ready["slots_at_kill"] = expected_slots
            os.kill(engine_pid, signal.SIGTERM)  # Windows TerminateProcess.
            if engine_pid != process.pid and process.poll() is None:
                process.kill()  # Console launcher can outlive the engine child.
            process.wait(timeout=15)
            require(process.poll() is not None, "Godot worker survived forced kill")
            ready["forced_kill_returncode"] = process.returncode
            require(slots(save_dir) == expected_slots,
                    "slot bytes changed after forced engine termination")
            engine_pid = 0
            return ready
        finally:
            if engine_pid > 0:
                try:
                    os.kill(engine_pid, signal.SIGTERM)
                except (ProcessLookupError, PermissionError, OSError):
                    pass
            terminate_launcher_tree(process)


def run_cold_phase(godot: Path, project: Path, run_dir: Path, case: str,
                   timeout: float) -> dict:
    case_dir = run_dir / case
    save_dir = case_dir / "saves"
    marker = case_dir / "cold.json"
    log_path = case_dir / "cold.log"
    mode = f"recover_mounted_{case}"
    with log_path.open("wb") as log:
        completed = subprocess.run(
            child_command(godot, project, mode, save_dir, marker),
            stdout=log, stderr=subprocess.STDOUT,
            env=phase_environment(run_dir, mode), timeout=timeout, check=False,
        )
    require(completed.returncode == 0,
            f"cold mounted worker exited {completed.returncode}; see {log_path}")
    require(marker.is_file(), f"cold worker wrote no marker: {marker}")
    cold = json.loads(marker.read_text(encoding="utf-8-sig"))
    require(cold.get("ok") is True, f"cold worker failed: {cold.get('diagnostic')}")
    return cold


def verify(ready: dict, cold: dict, case: str, save_dir: Path) -> dict:
    require(ready["battle_id"] == "rt.battle.qinghe_sparring_000001" and
            ready["attempt_seq"] == 1, "unexpected attempt identity")
    require(ready["pending_checkpoint_seq"] >= 1,
            "mounted worker has no persisted reducer checkpoint")
    require(ready["pending_hash"] != ready["planned_candidate_hash"],
            "settlement candidate did not change the world")
    if case == "before":
        require(cold["loaded_hash"] == ready["pending_hash"] and
                cold["loaded_slots"] == ready["pending_slots"],
                "cold Continue did not recover exact pending slot bytes")
        require(cold["loaded_screen"] == "menu" and cold["loaded_active"] is True and
                cold["loaded_receipt_count"] == 0,
                "pre-Exit kill escaped Menu hold or exposed a receipt")
        require(cold["loaded_battles"] == ready["before_battles"] and
                cold["loaded_hp"] == ready["before_hp"] and
                cold["loaded_qi"] == ready["before_qi"],
                "pre-Exit kill changed world resources or battle count")
        require(cold["cold_mounted"] is True and
                cold["receipt_visible_after_recovery"] is True,
                "cold remount and real Exit did not present the committed receipt")
        require(cold["cold_mounted_slots"] == ready["pending_slots"],
                "cold terminal remount rewrote a committed save slot before Exit")
        require(cold["cold_planned_hash"] == ready["planned_candidate_hash"] and
                cold["cold_planned_receipt_hash"] == ready["planned_receipt_hash"],
                "cold terminal projection changed from the pre-kill projection")
    else:
        require(ready["receipt_visible_before_kill"] is True,
                "first process did not show the receipt after real Exit")
        require(ready["settled_hash"] == ready["planned_candidate_hash"] and
                ready["receipt_hash"] == ready["planned_receipt_hash"],
                "mounted Exit committed an unexpected candidate or receipt")
        require(cold["loaded_hash"] == ready["settled_hash"] and
                cold["loaded_slots"] == ready["settled_slots"] and
                cold["post_slots"] == ready["settled_slots"],
                "post-Exit cold Continue or duplicate retry rewrote a slot")
        require(cold["loaded_active"] is False and cold["loaded_receipt_count"] == 1,
                "post-Exit kill lost or duplicated the durable receipt")
    require(cold["post_hash"] == ready["planned_candidate_hash"] and
            cold["receipt_hash"] == ready["planned_receipt_hash"],
            "cold final state differs from the saved terminal plan")
    require(cold["post_battles"] == ready["before_battles"] + 1 and
            cold["post_seed"] == ready["before_seed"] and
            cold["post_rng"] == ready["before_rng"],
            "battle count or legacy/named RNG cursors changed unexpectedly")
    require(cold["post_hp"] == ready["terminal_hp"] and
            cold["post_qi"] == ready["terminal_qi"],
            "world resources differ from reducer terminal HP and Qi")
    image = envelope(save_dir)
    require(image["state_hash"] == ready["planned_candidate_hash"],
            "durable envelope differs from planned candidate")
    saved = image["state"]
    require(saved["active_battle"] == {} and
            len(saved["settlement_receipts"]) == 1,
            "durable attempt/receipt ledger is not exactly once")
    receipt = saved["settlement_receipts"][ready["battle_id"]]
    require(receipt["outcome_hash"] == ready["planned_outcome_hash"] and
            receipt["receipt_payload"]["checkpoint_state_hash"] == ready["terminal_state_hash"],
            "durable receipt lost terminal identity")
    require(slots(save_dir) == cold["post_slots"],
            "reported final slots differ from on-disk files")
    return {"result": "PASS", "settled_hash": cold["post_hash"],
            "receipt_hash": cold["receipt_hash"]}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--godot", required=True, type=Path)
    parser.add_argument("--project", required=True, type=Path)
    parser.add_argument("--out-root", required=True, type=Path)
    parser.add_argument("--timeout", type=float, default=180.0)
    parser.add_argument("--base-commit", default="")
    args = parser.parse_args()
    godot, project, out_root = args.godot.resolve(), args.project.resolve(), args.out_root.resolve()
    require(godot.is_file(), f"Godot executable missing: {godot}")
    require(project.drive.upper() == "E:" and out_root.drive.upper() == "E:" and
            str(project).lower().startswith("e:\\jianghu\\") and
            str(out_root).lower().startswith("e:\\jianghu\\"),
            "project and output roots must stay under E:\\Jianghu")
    if args.base_commit:
        require(len(args.base_commit) == 40 and
                all(char in "0123456789abcdef" for char in args.base_commit.lower()),
                "base commit must be a full Git SHA-1")
    for relative in SOURCE_FILES:
        require((project / relative).is_file(), f"isolated project lacks {relative}")
    content_files = sorted((project / CONTENT_DIR).glob("*.json"))
    require(content_files, "C01 content inputs are missing")
    out_root.mkdir(parents=True, exist_ok=True)
    run_dir = out_root / (datetime.now(timezone.utc).strftime("run_%Y%m%dT%H%M%SZ_") +
                          uuid4().hex[:8])
    run_dir.mkdir()
    version = subprocess.run([str(godot), "--version"], capture_output=True,
                             text=True, timeout=15, check=True).stdout.strip()
    report = {"project": str(project), "godot": str(godot), "godot_version": version,
              "base_commit_declared": args.base_commit, "run_dir": str(run_dir),
              "source_sha256": {str(path): digest(project / path) for path in SOURCE_FILES},
              "c01_content_sha256": {path.name: digest(path) for path in content_files},
              "runner_sha256": digest(Path(__file__).resolve()),
              "dependency_runner_sha256": digest(Path(__file__).with_name(
                  "run_rt_b05_crash_recovery.py")), "cases": {},
              "limitations": [
                  "Synthetic detached C01 two-actor world attempt, not B01 production Start or Resume.",
                  "Kill barriers are before pressing public Exit and after its synchronous Main callback returns to World; no kill is placed inside the callback.",
                  "The cold after-publication path verifies the durable receipt and no-write duplicate; one-shot receipt overlay replay after a crash is not promised.",
                  "Scripted SceneTree calls establish engine lifecycle and save behavior, not human input or visual readability.",
              ]}
    report_path = run_dir / "report.json"
    try:
        for case in ("before", "after"):
            ready = run_waiting_phase(godot, project, run_dir, case, args.timeout)
            cold = run_cold_phase(godot, project, run_dir, case, args.timeout)
            result = verify(ready, cold, case, run_dir / case / "saves")
            report["cases"][case] = {"ready": ready, "cold": cold, **result}
            print(f"mounted_{case}: PASS, engine PID {ready['pid_at_kill']}, "
                  f"receipt {result['receipt_hash']}")
        report["result"] = "PASS"
        return 0
    except (AssertionError, TimeoutError, OSError, ValueError, KeyError) as error:
        report["result"] = "FAIL"
        report["failure"] = str(error)
        print(f"B05 mounted Exit crash verification FAIL: {error}", file=sys.stderr)
        return 1
    finally:
        report_path.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n",
                               encoding="utf-8")
        print(f"report: {report_path}")


if __name__ == "__main__":
    raise SystemExit(main())
