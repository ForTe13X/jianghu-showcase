"""Bounded, streaming replacement for the launcher's recursive PowerShell scans.

Only explicit CleanStale invocations can prune files. Never descend into a
junction, follow a symlink, delete a directory or glob outside the allowlist.
"""
from __future__ import annotations

import os
from pathlib import Path
import shutil
import stat
import sys
import time

if __package__:
    from .bevy_guard import REPO, TEMP, checked
else:
    from bevy_guard import REPO, TEMP, checked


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
            if info.st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT:
                continue
            path = Path(entry.path)
            if stat.S_ISREG(info.st_mode):
                yield path, info
            elif stat.S_ISDIR(info.st_mode) and (depth is None or depth > 0):
                # An interrupted publish can leave the only usable prior take
                # here. Age alone must never destroy recovery material.
                if entry.name.casefold().startswith((".jianghu-run-", ".jianghu-capture-")):
                    continue
                yield from files(path, None if depth is None else depth - 1)


def inspect(root: Path, *, cutoff=None, dry_run=True, stray=False):
    size = reclaimed = 0
    for path, info in files(root, 2 if stray else None):
        if stray and not path.name.startswith("tmp_probe_"):
            continue
        size += info.st_size
        if stray:
            print(f"[stray] {path} ({info.st_size} bytes)")
        if cutoff is None or info.st_mtime >= cutoff:
            continue
        if not dry_run:
            if not path.is_relative_to(root):
                raise ValueError(f"file outside selected directory: {path}")
            current = checked(path).lstat()
            if (not stat.S_ISREG(current.st_mode) or current.st_size != info.st_size
                    or current.st_mtime_ns != info.st_mtime_ns):
                raise RuntimeError(f"file changed during scan: {path}")
            path.unlink()
        reclaimed += info.st_size
    return size, reclaimed


def main(action, days, dry_run, incremental, stray):
    if action not in ("DiskAudit", "CleanStale"):
        raise ValueError("unknown storage action")
    dry = dry_run != "False"
    cutoff = None if action == "DiskAudit" else time.time() - int(days) * 86400
    target = REPO / "rust" / "target"
    for drive in ("E:\\", "H:\\"):
        try:
            print(f"{drive} {shutil.disk_usage(drive).free / 2**30:.1f} GiB free")
        except OSError as error:
            print(error)
    roots = [TEMP, REPO / "reports/raw", REPO / "scratchpad", target / "tmp"]
    if incremental == "True":
        roots.extend(target / profile / "incremental" for profile in ("debug", "release"))
    reclaimed = 0
    for root in roots:
        size, amount = inspect(root, cutoff=cutoff, dry_run=dry)
        print(f"[cache] {size / 2**20:.1f} MiB {root}")
        reclaimed += amount
    for root in (target, REPO / ".claude/worktrees", REPO / "docs/phase0"):
        size, _ = inspect(root)
        print(f"[review] {size / 2**20:.1f} MiB {root}")
    _, amount = inspect(REPO, cutoff=cutoff if stray == "True" else None, dry_run=dry, stray=True)
    if cutoff is not None:
        verb = "Would remove" if dry else "Removed"
        print(f"{verb} {(reclaimed + amount) / 2**20:.1f} MiB of files")


if __name__ == "__main__":
    main(*sys.argv[1:])
