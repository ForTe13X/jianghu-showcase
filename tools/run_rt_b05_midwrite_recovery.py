#!/usr/bin/env python3
"""Kill a detached B05 writer at four SaveManager stages, then cold-recover.

This creates two isolated E: project copies. Only the writer copy receives
test barriers; the cold reader runs the original SaveManager source. It never
uses a player's save directory or opens the held B01 production encounter.
"""

from __future__ import annotations

import argparse
from datetime import datetime, timezone
import difflib
import hashlib
import json
import os
from pathlib import Path
import signal
import shutil
import subprocess
import sys
import time
from uuid import uuid4

import run_rt_b05_crash_recovery as baseline


WORKER = Path("tests/process/rt_b05_crash_worker.gd")
MANAGER = Path("core/save_manager.gd")
PHASES = ("temp_open", "temp_closed", "after_rotate", "after_publish")


def require(condition: bool, message: str) -> None:
    if not condition:
        raise AssertionError(message)


def replace_once(source: str, old: str, new: str) -> str:
    require(source.count(old) == 1, f"SaveManager patch anchor count was not one: {old!r}")
    return source.replace(old, new, 1)


def instrument(source: str) -> str:
    temp_write_anchors = (
        "\tif not _write_file(dir_path.path_join(TMP_NAME), text):\n\t\treturn false\n",
        "\tif not _write_file(tmp_path, text):\n\t\treturn false\n",
    )
    matching_writes = [anchor for anchor in temp_write_anchors if source.count(anchor) == 1]
    require(len(matching_writes) == 1, "SaveManager temp-write anchor is ambiguous or missing")
    source = replace_once(source, matching_writes[0],
                          matching_writes[0] + "\t_b05_midwrite_barrier(\"temp_closed\")\n")
    source = replace_once(source,
        "\tif not _rotate(dir_path):\n\t\treturn false\n",
        "\tif not _rotate(dir_path):\n\t\treturn false\n"
        "\t_b05_midwrite_barrier(\"after_rotate\")\n")
    source = replace_once(source,
        "\tif da.rename(TMP_NAME, _slot_name(0)) != OK:\n"
        "\t\tpush_error(\"SaveManager.save: 提交失败（%s → %s）\" % [TMP_NAME, _slot_name(0)])\n"
        "\t\treturn false\n\treturn true\n",
        "\tif da.rename(TMP_NAME, _slot_name(0)) != OK:\n"
        "\t\tpush_error(\"SaveManager.save: 提交失败（%s → %s）\" % [TMP_NAME, _slot_name(0)])\n"
        "\t\treturn false\n\t_b05_midwrite_barrier(\"after_publish\")\n\treturn true\n")
    store_anchors = ("\tf.store_string(text)\n", "\tvar stored := f.store_string(text)\n")
    matching_stores = [anchor for anchor in store_anchors if source.count(anchor) == 1]
    require(len(matching_stores) == 1, "SaveManager temp-store anchor is ambiguous or missing")
    source = replace_once(source, matching_stores[0],
                          "\t_b05_midwrite_barrier(\"temp_open\")\n" + matching_stores[0])
    source += """

## Test-only barrier inserted into an isolated E: copy by the process runner.
## The committed SaveManager has no such function or environment dependency.
static func _b05_midwrite_barrier(phase: String) -> void:
	if OS.get_environment("JIANGHU_B05_MIDWRITE_PHASE") != phase:
		return
	var marker := OS.get_environment("JIANGHU_B05_MIDWRITE_MARKER")
	if not marker.begins_with("E:/Jianghu/"):
		return
	var file := FileAccess.open(marker + ".tmp", FileAccess.WRITE)
	if file == null:
		return
	file.store_string(JSON.stringify({"ok": true, "phase": phase,
		"pid": OS.get_process_id()}))
	file.flush()
	file.close()
	if DirAccess.rename_absolute(marker + ".tmp", marker) != OK:
		return
	while true:
		OS.delay_msec(50)
"""
    return source


def git_blob(repo: Path, commit: str, relative: str) -> bytes:
    return subprocess.check_output(["git", "show", f"{commit}:godot/{relative}"],
                                   cwd=repo, timeout=30)


def copy_project(source: Path, destination: Path) -> None:
    shutil.copytree(source, destination,
                    ignore=lambda directory, names: {".godot"} if ".godot" in names else set())


def import_project(godot: Path, project: Path, run_dir: Path, name: str,
                   timeout: float) -> None:
    for pass_number in (1, 2):
        log_path = run_dir / f"{name}_import_{pass_number}.log"
        with log_path.open("wb") as log:
            result = subprocess.run([str(godot), "--headless", "--path", str(project),
                                     "--import", "--quit"], stdout=log,
                                    stderr=subprocess.STDOUT,
                                    env=baseline.phase_environment(run_dir,
                                                                    f"{name}_import_{pass_number}"),
                                    timeout=timeout, check=False)
        require(result.returncode == 0, f"{name} import {pass_number} exited {result.returncode}")
        if pass_number == 2:
            output = log_path.read_text(encoding="utf-8", errors="replace")
            require("SCRIPT ERROR:" not in output and "ERROR:" not in output,
                    f"{name} second import has hard diagnostics: {log_path}")


def run_barrier_case(godot: Path, writer: Path, run_dir: Path, phase: str,
                     timeout: float) -> tuple[dict, dict[str, str], dict]:
    case_dir = run_dir / phase
    save_dir = case_dir / "saves"
    save_dir.mkdir(parents=True)
    plan_path = case_dir / "planned.json"
    marker_path = Path(str(plan_path) + ".barrier")
    command = baseline.child_command(godot, writer, f"mid_{phase}", save_dir,
                                     plan_path)
    engine_pid = 0
    with (case_dir / "writer.log").open("wb") as log:
        process = subprocess.Popen(command, stdout=log, stderr=subprocess.STDOUT,
                                   env=baseline.phase_environment(run_dir,
                                                                   f"writer_{phase}"))
        try:
            plan = baseline.marker_wait(process, plan_path, timeout)
            engine_pid = int(plan.get("engine_pid", 0))
            require(engine_pid > 0,
                    f"{phase} plan marker lacks the Godot engine PID")
            marker = baseline.marker_wait(process, marker_path, timeout)
            require(marker["phase"] == phase and int(marker.get("pid", 0)) == engine_pid,
                    f"{phase} barrier did not identify the live writer "
                    f"(marker={marker}, launcher_pid={process.pid})")
            require(process.poll() is None, f"{phase} writer exited at barrier")
            lock_path = Path(str(save_dir) + ".write-lock") / "owner.json"
            require(lock_path.is_file(), f"{phase} save writer lock is missing")
            lock = json.loads(lock_path.read_text(encoding="utf-8-sig"))
            require(lock.get("pid") == engine_pid,
                    f"{phase} save writer lock belongs to another process "
                    f"(lock={lock}, engine_pid={engine_pid}, launcher_pid={process.pid})")
            names_at_barrier = sorted(p.name for p in save_dir.iterdir() if p.is_file())
            os.kill(engine_pid, signal.SIGTERM)  # Windows TerminateProcess.
            if engine_pid != process.pid and process.poll() is None:
                process.kill()  # Console launcher may outlive its engine child.
            process.wait(timeout=15)
            require(process.returncode is not None,
                    f"{phase} process survived OS kill")
            slot_hashes = baseline.slots(save_dir)
            require(sorted(slot_hashes) == names_at_barrier,
                    f"{phase} save-slot names changed after OS kill")
            require(lock_path.is_file(),
                    f"{phase} killed writer did not leave a stale lock")
            meta = {"pid_at_kill": engine_pid,
                    "launcher_pid": process.pid,
                    "forced_kill_returncode": process.returncode,
                    "lock_owner_pid": lock["pid"],
                    "barrier": marker,
                    "slot_sha256_after_kill": slot_hashes,
                    "slot_sizes_after_kill": {p.name: p.stat().st_size
                                              for p in save_dir.iterdir() if p.is_file()}}
            engine_pid = 0
            return plan, slot_hashes, meta
        finally:
            if engine_pid > 0:
                try:
                    os.kill(engine_pid, signal.SIGTERM)
                except (ProcessLookupError, PermissionError, OSError):
                    pass
            baseline.terminate_launcher_tree(process)


def verify_slots(phase: str, plan: dict, at_kill: dict[str, str],
                 save_dir: Path) -> None:
    prior = plan["save_slots_at_marker"]
    require(prior["save.json"] == plan["save_hash_at_marker"],
            f"{phase} plan marker disagrees with saved pending slot")
    if phase in ("temp_open", "temp_closed"):
        for name in ("save.json", "save.1.json", "save.2.json"):
            require(at_kill.get(name) == prior.get(name),
                    f"{phase} changed an older committed slot")
        require("save.tmp.json" in at_kill,
                f"{phase} temporary slot was not created")
        if phase == "temp_open":
            require((save_dir / "save.tmp.json").stat().st_size == 0,
                    "temp_open did not stop before the body write")
    else:
        require(at_kill.get("save.1.json") == prior["save.json"],
                f"{phase} did not retain pending world in save.1.json")
        require(at_kill.get("save.2.json") == prior.get("save.1.json"),
                f"{phase} did not rotate the prior backup")
    if phase in ("temp_closed", "after_rotate"):
        temp = json.loads((save_dir / "save.tmp.json").read_text(encoding="utf-8-sig"))
        require(temp["state_hash"] == plan["planned_candidate_hash"],
                f"{phase} flushed tmp is not the planned candidate")
    if phase == "after_rotate":
        require("save.json" not in at_kill,
                "after_rotate retained the old primary slot")
    if phase == "after_publish":
        require("save.tmp.json" not in at_kill,
                "after_publish retained the temporary slot")
        require(baseline.envelope(save_dir)["state_hash"] == plan["planned_candidate_hash"],
                "after_publish primary is not the planned settlement")


def verify_cold(phase: str, plan: dict, at_kill: dict[str, str],
                cold: dict, save_dir: Path) -> None:
    require(cold["loaded_slot_hashes"] == at_kill,
            f"{phase} cold Continue changed a save slot before settlement")
    require(cold["loaded_seed"] == plan["before_seed"] and
            cold["loaded_rng"] == plan["before_rng"],
            f"{phase} cold load changed legacy seed or named RNG cursors")
    if phase == "after_publish":
        require(cold["loaded_hash"] == plan["planned_candidate_hash"] and
                cold["loaded_receipt_count"] == 1 and
                cold["loaded_active"] is False,
                "post-publication cold load did not see one settled receipt")
        require(cold["save_slots_before_retry"] == at_kill and
                baseline.slots(save_dir) == at_kill,
                "post-publication duplicate retry changed save slots")
    else:
        require(cold["loaded_hash"] == plan["pending_hash"] and
                cold["loaded_receipt_count"] == 0 and
                cold["loaded_active"] is True and
                cold["loaded_screen"] == "menu",
                f"{phase} cold load did not recover exact pending terminal")
        require(cold["loaded_battles"] == plan["before_battles"] and
                cold["loaded_hp"] == plan["before_hp"] and
                cold["loaded_qi"] == plan["before_qi"],
                f"{phase} cold load leaked settlement into world")
        require(cold["cold_commit_hash"] == plan["planned_candidate_hash"] and
                cold["receipt_hash"] == plan["planned_receipt_hash"],
                f"{phase} cold retry differed from pre-crash plan")
    baseline._verify_post(plan, cold, save_dir)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--godot", required=True, type=Path)
    parser.add_argument("--project", required=True, type=Path,
                        help="clean packaged E: Godot source root")
    parser.add_argument("--repo", required=True, type=Path)
    parser.add_argument("--base-commit", required=True)
    parser.add_argument("--out-root", required=True, type=Path)
    parser.add_argument("--timeout", type=float, default=180.0)
    args = parser.parse_args()
    godot, project, repo, out_root = (p.resolve() for p in
                                     (args.godot, args.project, args.repo,
                                      args.out_root))
    require(project.drive.upper() == "E:" and out_root.drive.upper() == "E:",
            "projects and output must be on E:")
    require(str(out_root).lower().startswith("e:\\jianghu\\"),
            "output root must be below E:\\Jianghu")
    require(godot.is_file() and (project / MANAGER).is_file(),
            "Godot or clean project is missing")
    require(len(args.base_commit) == 40, "base commit must be a full SHA-1")
    committed = git_blob(repo, args.base_commit, str(MANAGER).replace("\\", "/"))
    clean_source = (project / MANAGER).read_bytes()
    require(clean_source == committed,
            "E clean SaveManager differs from declared base commit")
    for relative in ("labs/skeleton_lab/main.gd",
                     "game/battle/world_sparring_settlement_candidate.gd",
                     "tests/process/rt_b05_crash_worker.gd"):
        require((project / relative).read_bytes() ==
                git_blob(repo, args.base_commit, relative),
                f"E clean source differs from base commit: {relative}")
    out_root.mkdir(parents=True, exist_ok=True)
    run_dir = out_root / (datetime.now(timezone.utc).strftime("run_%Y%m%dT%H%M%SZ_") +
                          uuid4().hex[:8])
    run_dir.mkdir()
    clean = run_dir / "clean_project"
    writer = run_dir / "instrumented_project"
    report: dict = {"base_commit": args.base_commit,
                    "clean_source_project": str(project), "run_dir": str(run_dir),
                    "godot": str(godot), "cases": {},
                    "limitations": [
                        "Writer uses a test-only E: SaveManager barrier patch; cold reader uses the unmodified committed SaveManager.",
                        "Synthetic detached C01 two-actor spar; B01 production world entry/Resume and real user saves are not exercised.",
                        "This tests process termination, not power-loss durability or injected short writes.",
                    ]}
    try:
        copy_project(project, clean)
        shutil.copy2(repo / "godot" / WORKER, clean / WORKER)
        copy_project(clean, writer)
        original = clean_source.decode("utf-8")
        patched = instrument(original)
        (writer / MANAGER).write_text(patched, encoding="utf-8", newline="\n")
        require((clean / MANAGER).read_bytes() == committed,
                "clean cold-reader SaveManager was modified")
        diff = "".join(difflib.unified_diff(original.splitlines(keepends=True),
                                            patched.splitlines(keepends=True),
                                            fromfile="committed SaveManager",
                                            tofile="E-only instrumented SaveManager"))
        (run_dir / "instrumentation.diff").write_text(diff, encoding="utf-8")
        report["source_sha256"] = {
            "clean_save_manager": hashlib.sha256(committed).hexdigest(),
            "instrumented_save_manager": baseline.digest(writer / MANAGER),
            "worker": baseline.digest(writer / WORKER),
            "instrumentation_diff": baseline.digest(run_dir / "instrumentation.diff"),
        }
        import_project(godot, clean, run_dir, "clean", args.timeout)
        import_project(godot, writer, run_dir, "writer", args.timeout)
        for phase in PHASES:
            plan, at_kill, meta = run_barrier_case(godot, writer, run_dir,
                                                   phase, args.timeout)
            save_dir = run_dir / phase / "saves"
            verify_slots(phase, plan, at_kill, save_dir)
            recovery_mode = "recover_after" if phase == "after_publish" else "recover_before"
            cold = baseline.run_cold_phase(godot, clean, run_dir,
                                           recovery_mode, phase, args.timeout)
            verify_cold(phase, plan, at_kill, cold, save_dir)
            report["cases"][phase] = {"result": "PASS", "plan": plan,
                                      "at_kill": meta, "cold": cold}
            print(f"{phase}: PASS, forced PID {meta['pid_at_kill']}, "
                  f"loaded {cold['loaded_hash']}, receipt {cold['receipt_hash']}")
        report["result"] = "PASS"
        return 0
    except (AssertionError, TimeoutError, OSError, ValueError, KeyError,
            subprocess.CalledProcessError) as error:
        report["result"] = "FAIL"
        report["failure"] = str(error)
        print(f"B05 midwrite verification FAIL: {error}", file=sys.stderr)
        return 1
    finally:
        (run_dir / "report.json").write_text(json.dumps(report, indent=2,
                                                          ensure_ascii=False) + "\n",
                                               encoding="utf-8")
        print(f"report: {run_dir / 'report.json'}")


if __name__ == "__main__":
    raise SystemExit(main())
