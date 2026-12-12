#!/usr/bin/env python3
"""Force-kill two detached B05 settlement processes and cold-read their saves.

Run against an isolated, imported Godot project on E:. The worker stages a
synthetic C01 two-actor schema-3 spar through Main's factory and replay sink.
This runner never opens a production B01 world encounter or touches user saves.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time
from datetime import datetime, timezone
from uuid import uuid4


WORKER = Path("tests/process/rt_b05_crash_worker.gd")
SLOTS = ("save.json", "save.1.json", "save.2.json", "save.tmp.json")
SOURCE_FILES = (
    WORKER,
    Path("labs/skeleton_lab/main.gd"),
    Path("labs/skeleton_lab/game_state.gd"),
    Path("game/battle/world_sparring_settlement_candidate.gd"),
    Path("game/battle/world_sparring_pending_bridge.gd"),
    Path("core/save_manager.gd"),
    Path("labs/combat_rt_lab/runtime/rt_battle_step.gd"),
    Path("labs/combat_rt_lab/runtime/snapshot_codec.gd"),
    Path("labs/combat_rt_lab/runtime/rt_content_loader.gd"),
    Path("labs/combat_rt_lab/runtime/rt_battle_factory.gd"),
    Path("project.godot"),
)
CONTENT_DIR = Path("labs/combat_rt_lab/data/rt_c01_group_decisions")


def require(condition: bool, message: str) -> None:
    if not condition:
        raise AssertionError(message)


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def slots(save_dir: Path) -> dict[str, str]:
    return {name: digest(save_dir / name) for name in SLOTS if (save_dir / name).is_file()}


def envelope(save_dir: Path) -> dict:
    path = save_dir / "save.json"
    require(path.is_file(), f"latest save is missing: {path}")
    value = json.loads(path.read_text(encoding="utf-8-sig"))
    require(isinstance(value, dict) and isinstance(value.get("state"), dict),
            "latest save has no canonical state envelope")
    require(value.get("save_version") == 10, "expected save envelope v10")
    require(isinstance(value.get("state_hash"), str) and len(value["state_hash"]) == 64,
            "latest save has no state hash")
    return value


def marker_wait(process: subprocess.Popen, marker: Path, timeout: float) -> dict:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if marker.is_file():
            value = json.loads(marker.read_text(encoding="utf-8-sig"))
            require(value.get("ok") is True,
                    f"worker phase failed: {value.get('diagnostic', value)}")
            return value
        if process.poll() is not None:
            raise AssertionError(f"worker exited {process.returncode} before marker {marker}")
        time.sleep(0.1)
    raise TimeoutError(f"worker did not publish {marker} within {timeout}s")


def child_command(godot: Path, project: Path, mode: str, save_dir: Path,
                  marker: Path) -> list[str]:
    return [str(godot), "--headless", "--path", str(project), "--script",
            "res://tests/process/rt_b05_crash_worker.gd", "--",
            f"--mode={mode}", f"--save-dir={save_dir.as_posix()}",
            f"--marker={marker.as_posix()}"]


def phase_environment(run_dir: Path, phase: str) -> dict[str, str]:
    env = os.environ.copy()
    profile = run_dir / "godot_profile" / phase
    for name, subdir in (("APPDATA", "Roaming"), ("LOCALAPPDATA", "Local"),
                         ("TEMP", "Temp"), ("TMP", "Temp")):
        path = profile / subdir
        path.mkdir(parents=True, exist_ok=True)
        env[name] = str(path)
    return env


def terminate_launcher_tree(process: subprocess.Popen) -> None:
    """Clean up an engine child even if its marker was never published."""
    if process.poll() is not None:
        return
    if os.name == "nt":
        subprocess.run(["taskkill", "/PID", str(process.pid), "/T", "/F"],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                       timeout=15, check=False)
    if process.poll() is None:
        process.kill()
    process.wait(timeout=15)


def run_waiting_phase(godot: Path, project: Path, run_dir: Path,
                      case: str, timeout: float) -> tuple[dict, dict[str, str]]:
    save_dir = run_dir / case / "saves"
    save_dir.mkdir(parents=True)
    marker = run_dir / case / "ready.json"
    command = child_command(godot, project, case, save_dir, marker)
    log_path = run_dir / case / "worker.log"
    engine_pid = 0
    with log_path.open("wb") as log:
        process = subprocess.Popen(command, stdout=log, stderr=subprocess.STDOUT,
                                   env=phase_environment(run_dir, case))
        try:
            ready = marker_wait(process, marker, timeout)
            engine_pid = int(ready.get("engine_pid", 0))
            require(engine_pid > 0, f"{case} marker lacks the Godot engine PID")
            require(process.poll() is None,
                    f"{case} worker was not alive at the forced-kill boundary")
            image = envelope(save_dir)
            slot_hashes = slots(save_dir)
            require(slot_hashes.get("save.json") == ready["save_hash_at_marker"],
                    f"{case} save changed after the marker")
            ready["pid_at_kill"] = engine_pid
            ready["launcher_pid"] = process.pid
            ready["save_slots_at_kill"] = slot_hashes
            ready["envelope_state_hash_at_kill"] = image["state_hash"]
            os.kill(engine_pid, signal.SIGTERM)  # Windows TerminateProcess.
            if engine_pid != process.pid and process.poll() is None:
                process.kill()  # Console launcher can outlive its engine child.
            process.wait(timeout=15)
            require(process.poll() is not None, f"{case} worker survived OS kill")
            ready["forced_kill_returncode"] = process.returncode
            require(slots(save_dir) == slot_hashes,
                    f"{case} save slots changed after worker termination")
            engine_pid = 0
            return ready, slot_hashes
        finally:
            if engine_pid > 0:
                try:
                    os.kill(engine_pid, signal.SIGTERM)
                except (ProcessLookupError, PermissionError, OSError):
                    pass
            terminate_launcher_tree(process)


def run_cold_phase(godot: Path, project: Path, run_dir: Path,
                   mode: str, case: str, timeout: float) -> dict:
    case_dir = run_dir / case
    save_dir = case_dir / "saves"
    marker = case_dir / f"{mode}.json"
    command = child_command(godot, project, mode, save_dir, marker)
    log_path = case_dir / f"{mode}.log"
    with log_path.open("wb") as log:
        process = subprocess.run(command, stdout=log, stderr=subprocess.STDOUT,
                                 env=phase_environment(run_dir, mode),
                                 timeout=timeout, check=False)
    require(process.returncode == 0, f"cold {mode} exited {process.returncode}")
    require(marker.is_file(), f"cold {mode} published no result")
    value = json.loads(marker.read_text(encoding="utf-8-sig"))
    require(value.get("ok") is True, f"cold {mode} failed: {value.get('diagnostic')}")
    return value


def verify_before(ready: dict, cold: dict, before_slots: dict[str, str],
                  save_dir: Path) -> dict:
    require(ready["phase"] == "before" and ready["pending_checkpoint_seq"] == 1,
            "pre-publication marker was not a saved schema-3 terminal")
    require(ready["planned_candidate_hash"] != ready["pending_hash"],
            "planned result did not differ from pending image")
    require(cold["loaded_hash"] == ready["pending_hash"],
            "cold Continue did not recover the exact pending terminal")
    require(cold["loaded_active"] is True and cold["loaded_receipt_count"] == 0,
            "pre-publication crash exposed a receipt or lost the attempt")
    require(cold["loaded_screen"] == "menu", "pending world escaped Menu hold")
    require(cold["loaded_battles"] == ready["before_battles"],
            "pre-publication crash advanced battle count")
    require(cold["loaded_seed"] == ready["before_seed"] and
            cold["loaded_rng"] == ready["before_rng"],
            "pre-publication crash changed legacy seed or named cursors")
    require(cold["loaded_hp"] == ready["before_hp"] and
            cold["loaded_qi"] == ready["before_qi"],
            "pre-publication crash changed world resources")
    require(cold["save_hash_before_retry"] == before_slots["save.json"],
            "cold recovery rewrote pending save before settlement")
    require(cold["cold_commit_hash"] == ready["planned_candidate_hash"] and
            cold["receipt_hash"] == ready["planned_receipt_hash"],
            "cold settlement differs from pre-crash read-only plan")
    _verify_post(ready, cold, save_dir)
    return {"result": "PASS", "pending_hash": ready["pending_hash"],
            "settled_hash": cold["post_hash"], "receipt_hash": cold["receipt_hash"]}


def verify_after(ready: dict, cold: dict, before_slots: dict[str, str],
                 save_dir: Path) -> dict:
    require(ready["phase"] == "after" and
            ready["settled_hash"] == ready["planned_candidate_hash"],
            "post-publication marker was not the exact Main candidate")
    require(ready["receipt_hash"] == ready["planned_receipt_hash"],
            "post-publication receipt changed from planned identity")
    require(cold["loaded_hash"] == ready["settled_hash"] and
            cold["loaded_active"] is False and cold["loaded_receipt_count"] == 1,
            "cold Continue did not recover the one committed receipt")
    require(cold["loaded_screen"] in ("qinghe_town", "world"),
            "cold Continue did not reach ordinary world navigation")
    require(cold["save_hash_before_retry"] == before_slots["save.json"],
            "cold Continue rewrote committed save")
    require(cold["save_slots_before_retry"] == before_slots,
            "cold Continue changed or rotated a save slot")
    require(cold["receipt_hash"] == ready["receipt_hash"],
            "cold duplicate retry changed receipt identity")
    _verify_post(ready, cold, save_dir)
    require(slots(save_dir) == before_slots,
            "cold duplicate retry changed full save slot set")
    return {"result": "PASS", "settled_hash": cold["post_hash"],
            "receipt_hash": cold["receipt_hash"]}


def _verify_post(ready: dict, cold: dict, save_dir: Path) -> None:
    require(cold["post_hash"] == ready["planned_candidate_hash"],
            "post-retry world is not the one planned terminal image")
    require(cold["post_battles"] == ready["before_battles"] + 1,
            "world battle count is not exactly one higher")
    require(cold["post_seed"] == ready["before_seed"] and
            cold["post_rng"] == ready["before_rng"],
            "settlement changed legacy next_seed or named RNG cursors")
    require(cold["post_hp"] == ready["terminal_hp"] and
            cold["post_qi"] == ready["terminal_qi"],
            "settlement did not apply exact terminal HP and Qi")
    require(cold["save_slots_after_retry"] == cold["save_slots_before_retry"],
            "duplicate retry rotated an older save slot")
    require(cold["save_hash_after_retry"] == cold["save_slots_after_retry"]["save.json"],
            "worker-reported latest slot hash differs")
    image = envelope(save_dir)
    require(image["state_hash"] == ready["planned_candidate_hash"],
            "durable state hash differs from the planned terminal candidate")
    saved = image["state"]
    require(saved["battles_fought"] == ready["before_battles"] + 1 and
            saved["next_seed"] == ready["before_seed"] and
            saved["world_rng_cursors"] == ready["before_rng"],
            "durable battle count, legacy seed, or named RNG cursors differ")
    require(saved["player"]["stats"]["hp"] == ready["terminal_hp"] and
            saved["player"]["current_qi"] == ready["terminal_qi"],
            "durable player HP/Qi differ from reducer terminal")
    require(saved["active_battle"] == {} and len(saved["settlement_receipts"]) == 1,
            "durable world lacks exactly one receipt and empty active attempt")
    receipt = saved["settlement_receipts"][ready["battle_id"]]
    payload = receipt["receipt_payload"]
    require(receipt["attempt_seq"] == ready["attempt_seq"] and
            receipt["outcome_hash"] == ready["planned_outcome_hash"] and
            payload["checkpoint_state_hash"] == ready["terminal_state_hash"],
            "receipt attempt or terminal identity changed")
    require(payload["player_hp_after"] == ready["terminal_hp"] and
            payload["player_qi_after"] == ready["terminal_qi"],
            "durable receipt does not bind terminal HP/Qi")
    require(len(receipt["outcome_hash"]) == 64 and
            len(payload["checkpoint_state_hash"]) == 64,
            "durable receipt lacks terminal hash pins")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--godot", required=True, type=Path)
    parser.add_argument("--project", required=True, type=Path,
                        help="isolated imported E: Godot project root")
    parser.add_argument("--out-root", required=True, type=Path,
                        help="E:/Jianghu output root; creates a fresh run leaf")
    parser.add_argument("--timeout", type=float, default=180.0)
    parser.add_argument("--base-commit", default="",
                        help="optional clean tracked source commit before adding the worker")
    args = parser.parse_args()
    godot = args.godot.resolve()
    project = args.project.resolve()
    out_root = args.out_root.resolve()
    require(godot.is_file(), f"Godot executable missing: {godot}")
    if args.base_commit:
        require(len(args.base_commit) == 40 and
                all(char in "0123456789abcdef" for char in args.base_commit.lower()),
                "base commit must be a full Git SHA-1")
    require(project.drive.upper() == "E:" and out_root.drive.upper() == "E:",
            "project and output roots must be on E:")
    require(str(out_root).lower().startswith("e:\\jianghu\\"),
            "output root must stay under E:\\Jianghu")
    require((project / WORKER).is_file(), "worker missing from isolated E: project")
    for relative in SOURCE_FILES:
        require((project / relative).is_file(), f"source file missing: {relative}")
    content_files = sorted(p.relative_to(project)
                           for p in (project / CONTENT_DIR).glob("*.json"))
    require(content_files, "C01 content inputs are missing")
    for relative in content_files:
        require((project / relative).is_file(), f"C01 input missing: {relative}")
    out_root.mkdir(parents=True, exist_ok=True)
    run_dir = out_root / (datetime.now(timezone.utc).strftime("run_%Y%m%dT%H%M%SZ_") +
                          uuid4().hex[:8])
    run_dir.mkdir()
    version = subprocess.run([str(godot), "--version"], capture_output=True,
                             text=True, timeout=15, check=True).stdout.strip()
    report: dict = {"project": str(project), "godot": str(godot),
                    "godot_version": version,
                    "base_commit_declared": args.base_commit,
                    "run_dir": str(run_dir),
                    "source_sha256": {str(p): digest(project / p) for p in SOURCE_FILES},
                    "c01_content_sha256": {str(p): digest(project / p)
                                           for p in content_files},
                    "runner_sha256": digest(Path(__file__).resolve()),
                    "cases": {}, "limitations": [
                        "Synthetic detached C01 two-actor setup; B01 production world entry and Resume not exercised.",
                        "Kill occurs at explicit barriers bracketing the synchronous writer, not inside SaveManager slot rotation or the mounted Exit callback.",
                        "Cold Continue reads the committed world; a one-shot post-crash receipt overlay is not implemented or claimed.",
                    ]}
    report_path = run_dir / "report.json"
    try:
        for case in ("before", "after"):
            ready, at_kill = run_waiting_phase(godot, project, run_dir, case, args.timeout)
            cold = run_cold_phase(godot, project, run_dir, f"recover_{case}",
                                  case, args.timeout)
            save_dir = run_dir / case / "saves"
            result = (verify_before(ready, cold, at_kill, save_dir)
                      if case == "before" else
                      verify_after(ready, cold, at_kill, save_dir))
            report["cases"][case] = {"ready": ready, "cold": cold, **result}
            print(f"{case}: PASS, forced PID {ready['pid_at_kill']}, "
                  f"{ready['replay_steps']} reducer steps, receipt {result['receipt_hash']}")
        report["result"] = "PASS"
        return 0
    except (AssertionError, TimeoutError, OSError, ValueError, KeyError) as error:
        report["result"] = "FAIL"
        report["failure"] = str(error)
        print(f"B05 crash verification FAIL: {error}", file=sys.stderr)
        return 1
    finally:
        report_path.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n",
                               encoding="utf-8")
        print(f"report: {report_path}")


if __name__ == "__main__":
    raise SystemExit(main())
