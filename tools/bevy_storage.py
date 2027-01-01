"""Bounded, streaming replacement for the launcher's recursive PowerShell scans.

Only explicit CleanStale invocations can prune files. Never descend into a
junction, follow a symlink, delete a directory or glob outside the allowlist.
"""
from __future__ import annotations

import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import sys
import time

if __package__:
    from .bevy_guard import REPO, TEMP, checked, require_executable
else:
    from bevy_guard import REPO, TEMP, checked, require_executable


def tracked_files(git_exe):
    """Protect staged additions and staged deletions, including in linked worktrees."""
    if not git_exe or Path(git_exe).name.casefold() not in ("git", "git.exe"):
        raise RuntimeError("cannot verify tracked paths without Git")
    git = require_executable(Path(git_exe))
    result = subprocess.run(
        [git, "--no-optional-locks", "-C", checked(REPO), "-c", "core.fsmonitor=false",
         "ls-files", "--cached", "--with-tree=HEAD", "-z"],
        env={k: v for k, v in os.environ.items() if not k.upper().startswith("GIT_")},
        stdout=subprocess.PIPE, check=True, timeout=30,
    )
    names = {REPO / name.decode("utf-8") for name in result.stdout.split(b"\0") if name}
    if REPO / "tools/bevy_storage.py" not in names:
        raise RuntimeError("Git did not identify the Jianghu checkout")
    return names


# A successful link consumes these direct children of deps. Never descend
# into incremental codegen units or library archives looking for matches.
OBJECT = re.compile(r"(jianghu_(?:client|poc|bench))(?:-[a-f0-9]{16})?\.[a-z0-9]+\.[a-z0-9]+\.rcgu\.o")


def superseded_object(path, info):
    match = OBJECT.fullmatch(path.name)
    if not match:
        return False
    exe = checked(path.parent.parent / (match[1] + ".exe"))
    try:
        binary = exe.lstat()
    except FileNotFoundError:
        return False
    return stat.S_ISREG(binary.st_mode) and binary.st_mtime_ns > info.st_mtime_ns


def files(root: Path, depth=None):
    if not checked(root).is_dir():
        return
    # Depth-first iteration uses one iterator per level, even on a large target.
    with os.scandir(root) as entries:
        for entry in entries:
            try:
                info = entry.stat(follow_symlinks=False)
            except FileNotFoundError:
                continue
            if getattr(info, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT:
                continue
            path = Path(entry.path)
            if stat.S_ISREG(info.st_mode):
                yield path, info
            elif stat.S_ISDIR(info.st_mode) and (depth is None or depth > 0):
                # An interrupted publish can leave the only usable prior take
                # here. Age alone must never destroy recovery material.
                if (entry.name.casefold() == ".git"
                        or entry.name.casefold().startswith((".jianghu-run-", ".jianghu-capture-"))):
                    continue
                yield from files(path, None if depth is None else depth - 1)


def inspect(root: Path, *, cutoff=None, dry_run=True, stray=False, objects=False, protected=()):
    size = reclaimed = 0
    for path, info in files(root, 0 if (stray or objects) else None):
        if path in protected or (stray and not path.name.startswith("tmp_probe_")):
            continue
        if objects and not superseded_object(path, info):
            continue
        size += info.st_size
        if stray:
            print(f"[stray] {path} ({info.st_size} bytes)")
        if cutoff is None or info.st_mtime >= cutoff:
            continue
        # Windows DirEntry.stat() can report st_nlink=0, so check the actual
        # file both for dry runs and for deletion. Skip shared cache entries.
        current = checked(path).lstat()
        if current.st_nlink != 1:
            continue
        if (not stat.S_ISREG(current.st_mode) or current.st_size != info.st_size
                or current.st_mtime_ns != info.st_mtime_ns):
            raise RuntimeError(f"file changed during scan: {path}")
        if not dry_run:
            if not path.is_relative_to(root):
                raise ValueError(f"file outside selected directory: {path}")
            path.unlink()
        reclaimed += info.st_size
    return size, reclaimed


def main(action, days, dry_run, incremental, stray, git_exe=None):
    if action not in ("DiskAudit", "CleanStale"):
        raise ValueError("unknown storage action")
    if action == "CleanStale" and int(days) < 1:
        raise ValueError("MaxAgeDays must be at least one day")
    if (REPO.is_relative_to(TEMP) or TEMP == Path(TEMP.anchor)
            or any(part.casefold() == ".git" for part in TEMP.parts)):
        raise ValueError("unsafe temporary directory for storage cleanup")
    target = REPO / "rust" / "target"
    if TEMP.is_relative_to(REPO) and not TEMP.is_relative_to(target / "tmp"):
        raise ValueError("temporary directory points into the source tree")
    dry = dry_run != "False"
    cutoff = None if action == "DiskAudit" else time.time() - int(days) * 86400
    protected = tracked_files(git_exe) if cutoff is not None else set()
    for drive in ("C:\\", "E:\\", "H:\\"):
        try:
            print(f"{drive} {shutil.disk_usage(drive).free / 2**30:.1f} GiB free")
        except OSError as error:
            print(error)
    # A temp override can be shared with asset bakes and render evidence.
    # Only the two compiler caches assigned by bevy_guard belong to us.
    roots = [target / "tmp"]
    if not TEMP.is_relative_to(target / "tmp"):
        roots.extend((TEMP / "nv_cache", TEMP / "dxvk_cache"))
    if incremental == "True":
        roots.extend(target / profile / "incremental" for profile in ("debug", "release"))
    reclaimed = 0
    for root in roots:
        size, amount = inspect(root, cutoff=cutoff, dry_run=dry, protected=protected)
        print(f"[cache] {size / 2**20:.1f} MiB {root}")
        reclaimed += amount
    if incremental == "True":
        for profile in ("debug", "release"):
            root = target / profile / "deps"
            size, amount = inspect(root, cutoff=cutoff, dry_run=dry, objects=True, protected=protected)
            print(f"[superseded objects] {size / 2**20:.1f} MiB {root}")
            reclaimed += amount
    for root in (target, REPO / ".claude/worktrees", REPO / "docs/phase0",
                 REPO / "reports/raw", REPO / "scratchpad"):
        size, _ = inspect(root)
        print(f"[review] {size / 2**20:.1f} MiB {root}")
    _, amount = inspect(REPO, cutoff=cutoff if stray == "True" else None,
                        dry_run=dry, stray=True, protected=protected)
    if cutoff is not None:
        verb = "Would remove" if dry else "Removed"
        print(f"{verb} {(reclaimed + amount) / 2**20:.1f} MiB of files")


if __name__ == "__main__":
    main(*sys.argv[1:])
