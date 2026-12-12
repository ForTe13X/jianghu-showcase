"""Exercise a real OS short temp write against SaveManager on an isolated E: project.

Requires Ubuntu-24.04 WSL and the official Godot 4.6.2 Linux binary under
E:/Jianghu/tools. The limited child has RLIMIT_FSIZE=128 and ignores SIGXFSZ,
so stdio can report a buffered store as successful while flush leaves a
truncated regular file. All project copies, saves, profiles and logs go to E:.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import shutil
import subprocess
import sys
import traceback
import uuid
from datetime import datetime, timezone
from pathlib import Path


DEFAULT_OUTPUT_ROOT = Path("E:/Jianghu/validation/save_shortwrite_20261011")
OUTPUT_BASE = Path("E:/Jianghu")
DEFAULT_GODOT = Path(
    "E:/Jianghu/tools/godot_linux_4_6_2/Godot_v4.6.2-stable_linux.x86_64"
)
DISTRO = "Ubuntu-24.04"
FILE_SIZE_LIMIT = 128
SLOTS = ("save.json", "save.1.json", "save.2.json")
SOURCE_FILES = (
    "godot/core/save_manager.gd",
    "godot/core/state_hash.gd",
    "godot/core/core_num.gd",
    "godot/tests/process/save_shortwrite_worker.gd",
)
FAULT_LAUNCH = "\n".join(
    (
        "import os, resource, signal, sys",
        f"resource.setrlimit(resource.RLIMIT_FSIZE, ({FILE_SIZE_LIMIT}, {FILE_SIZE_LIMIT}))",
        "signal.signal(signal.SIGXFSZ, signal.SIG_IGN)",
        "os.execve(sys.argv[1], sys.argv[1:], os.environ)",
    )
)


def require(condition: bool, message: str) -> None:
    if not condition:
        raise AssertionError(message)


def linux_path(path: Path) -> str:
    resolved = path.resolve()
    require(resolved.drive.upper() == "E:", f"output must resolve onto E:, got {resolved}")
    return "/mnt/e/" + resolved.as_posix().split(":/", 1)[1]


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def slot_bytes(save_dir: Path) -> dict[str, bytes]:
    return {name: (save_dir / name).read_bytes() for name in SLOTS if (save_dir / name).is_file()}


def slot_summary(saved: dict[str, bytes]) -> dict[str, dict[str, object]]:
    return {name: {"sha256": sha256(value), "bytes": len(value)} for name, value in saved.items()}


def run_command(command: list[str], log_path: Path) -> subprocess.CompletedProcess[str]:
    result = subprocess.run(command, text=True, encoding="utf-8", errors="replace",
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, check=False)
    log_path.write_text(result.stdout, encoding="utf-8")
    return result


def worker_result(output: str) -> dict[str, object]:
    marker = "JH_SHORTWRITE_JSON="
    matches = [line[len(marker):] for line in output.splitlines() if line.startswith(marker)]
    require(len(matches) == 1, f"expected one worker result marker, got {len(matches)}")
    value = json.loads(matches[0])
    require(isinstance(value, dict), "worker result is not an object")
    return value


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-root", type=Path, default=DEFAULT_OUTPUT_ROOT)
    parser.add_argument("--godot-linux", type=Path, default=DEFAULT_GODOT)
    parser.add_argument("--save-manager-source", type=Path,
                        help="optional alternate SaveManager source for a red-baseline sensitivity run")
    args = parser.parse_args()

    source_root = Path(__file__).resolve().parents[1]
    output_root = args.output_root.resolve()
    require(output_root.is_relative_to(OUTPUT_BASE.resolve()),
            "output root must be within E:/Jianghu")
    require(args.godot_linux.is_file(), f"missing Linux Godot binary: {args.godot_linux}")
    run_name = datetime.now(timezone.utc).strftime("run_%Y%m%dT%H%M%SZ_") + uuid.uuid4().hex[:8]
    run_dir = output_root / "runs" / run_name
    project = run_dir / "project"
    save_dir = run_dir / "saves"
    profile = run_dir / "profile"
    for directory in (project, save_dir, profile / "data", profile / "cache",
                      profile / "config", profile / "tmp"):
        directory.mkdir(parents=True, exist_ok=True)

    report: dict[str, object] = {
        "result": "IN_PROGRESS",
        "run_dir": str(run_dir),
        "source_root": str(source_root),
        "save_manager_source_override": str(args.save_manager_source) if args.save_manager_source else None,
        "godot_linux": str(args.godot_linux),
        "distro": DISTRO,
        "file_size_limit_bytes": FILE_SIZE_LIMIT,
        "source_sha256": {"tools/run_save_shortwrite_recovery.py":
                          sha256(Path(__file__).read_bytes())},
        "phases": {},
    }
    report_path = run_dir / "report.json"
    try:
        for relative in SOURCE_FILES:
            src = args.save_manager_source if relative == "godot/core/save_manager.gd" \
                and args.save_manager_source else source_root / relative
            require(src.is_file(), f"missing source: {src}")
            dest = project / Path(relative).relative_to("godot")
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(src, dest)
            report["source_sha256"][relative] = sha256(src.read_bytes())
        (project / "project.godot").write_text(
            'config_version=5\n\n[application]\nconfig/name="Jianghu Short-Write Probe"\n',
            encoding="utf-8",
        )
        env_assignments = [
            f"XDG_DATA_HOME={linux_path(profile / 'data')}",
            f"XDG_CACHE_HOME={linux_path(profile / 'cache')}",
            f"XDG_CONFIG_HOME={linux_path(profile / 'config')}",
            f"TMPDIR={linux_path(profile / 'tmp')}",
        ]
        godot = linux_path(args.godot_linux)
        base = ["wsl.exe", "-d", DISTRO, "--", "/usr/bin/env", *env_assignments]
        version = run_command([*base, godot, "--version"], run_dir / "godot_version.log")
        require(version.returncode == 0 and "4.6.2" in version.stdout,
                f"Godot version check failed: {version.stdout}")
        report["godot_version"] = version.stdout.strip()
        imported = run_command([*base, godot, "--headless", "--path", linux_path(project),
                                "--import", "--quit"], run_dir / "import.log")
        require(imported.returncode == 0 and "SCRIPT ERROR" not in imported.stdout,
                f"isolated E: import failed: {imported.stdout}")

        def phase(mode: str, limited: bool = False) -> dict[str, object]:
            command = [godot, "--headless", "--path", linux_path(project),
                       "--script", "res://tests/process/save_shortwrite_worker.gd",
                       "--", f"--mode={mode}", f"--save-dir={linux_path(save_dir)}"]
            if limited:
                command = ["/usr/bin/python3", "-c", FAULT_LAUNCH, *command]
            result = run_command([*base, *command], run_dir / f"{mode}.log")
            parsed = worker_result(result.stdout)
            report["phases"][mode] = {"exit_code": result.returncode, **parsed,
                                      "log": str(run_dir / f"{mode}.log")}
            if mode == "fault":
                report["slots_after_fault_observed"] = slot_summary(slot_bytes(save_dir))
                temp_path = save_dir / "save.tmp.json"
                report["temp_after_fault_observed"] = (
                    {"sha256": sha256(temp_path.read_bytes()),
                     "bytes": temp_path.stat().st_size} if temp_path.is_file() else None
                )
            require(result.returncode == 0 and parsed.get("ok") is True,
                    f"{mode} failed; inspect {run_dir / (mode + '.log')}")
            return parsed

        phase("seed")
        before = slot_bytes(save_dir)
        require(set(before) == set(SLOTS), "seed did not create three committed slots")
        require(not (save_dir / "save.tmp.json").exists(), "seed left a temp file")
        report["slots_before_fault"] = slot_summary(before)

        fault = phase("fault", limited=True)
        after_fault = slot_bytes(save_dir)
        require(after_fault == before,
                "failed short write changed or rotated an official slot")
        temp = save_dir / "save.tmp.json"
        require(temp.is_file(), "fault did not leave a real temp file")
        temp_bytes = temp.read_bytes()
        expected_bytes = int(fault["expected_candidate_bytes"])
        require(0 < len(temp_bytes) < expected_bytes,
                "fault did not produce a partial temp write")
        require(len(temp_bytes) <= FILE_SIZE_LIMIT,
                "temp exceeded the configured process file-size limit")
        require(fault["save_return"] is False,
                "SaveManager falsely reported a truncated candidate as committed")
        report["slots_after_fault"] = slot_summary(after_fault)
        report["truncated_temp"] = {"sha256": sha256(temp_bytes),
                                    "bytes": len(temp_bytes),
                                    "expected_bytes": expected_bytes}

        phase("cold_before")
        require(slot_bytes(save_dir) == before,
                "cold load changed official slots")

        phase("retry")
        after_retry = slot_bytes(save_dir)
        require(set(after_retry) == set(SLOTS), "retry lost an official slot")
        require(after_retry["save.1.json"] == before["save.json"],
                "retry did not retain exact previous primary in slot 1")
        require(after_retry["save.2.json"] == before["save.1.json"],
                "retry did not retain exact previous slot 1 in slot 2")
        require(not temp.exists(), "successful retry did not publish temp")
        report["slots_after_retry"] = slot_summary(after_retry)
        phase("cold_after")
        require(slot_bytes(save_dir) == after_retry,
                "cold load after retry changed official slots")

        report["result"] = "PASS"
        report["limits"] = [
            "Real RLIMIT_FSIZE short write on Ubuntu 24.04 WSL over E: DrvFs.",
            "This checks SaveManager's public compare-and-save boundary, not a mounted B01 world battle.",
            "Readback protects application-level publication; it does not prove power-loss fsync durability.",
        ]
        print(f"PASS: actual OS short write was rejected without slot rotation; {report_path}")
        return 0
    except Exception as exc:  # Keep an E: report even when a phase fails.
        report["result"] = "FAIL"
        report["error"] = str(exc)
        report["traceback"] = traceback.format_exc()
        print(f"FAIL: {exc}; {report_path}", file=sys.stderr)
        return 1
    finally:
        report_path.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n",
                               encoding="utf-8")


if __name__ == "__main__":
    raise SystemExit(main())
