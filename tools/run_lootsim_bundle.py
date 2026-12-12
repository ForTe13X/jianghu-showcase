"""Publish one L8 LootSim evidence bundle without reusing an output leaf.

This is cooperative same-user integrity, not a hostile-filesystem boundary.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import uuid

SCHEMA_VERSION = 1
RECEIPTS = ("matrix.json", "matrix.md")
MARKER = "PUBLISHED.json"


class BundleError(Exception):
    pass


def _is_reparse(path: Path) -> bool:
    try:
        data = os.lstat(path)
    except OSError as exc:
        raise BundleError("cannot inspect path component %s: %s" % (path, exc)) from exc
    attrs = getattr(data, "st_file_attributes", 0)
    return stat.S_ISLNK(data.st_mode) or bool(attrs & getattr(stat, "FILE_ATTRIBUTE_REPARSE_POINT", 0x400))


def _validate_root(raw: str) -> Path:
    path = Path(raw)
    if not path.is_absolute() or not path.exists() or not path.is_dir():
        raise BundleError("--out-root must be an existing absolute directory")
    absolute = Path(os.path.abspath(str(path)))
    # Inspect every existing component. This is best effort and has normal TOCTOU limits.
    current = Path(absolute.anchor)
    for part in absolute.parts[1:]:
        current /= part
        if _is_reparse(current):
            raise BundleError("--out-root contains a symlink or reparse component: %s" % current)
    try:
        next(absolute.iterdir(), None)
    except OSError as exc:
        raise BundleError("--out-root is not readable: %s" % exc) from exc
    return absolute


def _bundle_id(value: str) -> str:
    import re
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,63}", value):
        raise argparse.ArgumentTypeError("--bundle-id must match [a-z0-9][a-z0-9-]{0,63}")
    return value


def _reserve(root: Path, requested: str | None) -> Path:
    attempts = 1 if requested else 32
    for _ in range(attempts):
        name = requested or "l8-lootsim-" + uuid.uuid4().hex
        bundle = root / name
        try:
            os.mkdir(bundle, 0o700)
            return bundle
        except FileExistsError:
            if requested:
                raise BundleError("bundle already exists: %s" % bundle)
    raise BundleError("could not reserve a generated bundle leaf")


def _receipt(path: Path) -> dict[str, object]:
    if not path.is_file() or path.is_symlink():
        raise BundleError("receipt is not a regular file: %s" % path.name)
    data = path.read_bytes()
    return {"name": path.name, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def validate_bundle(bundle: Path) -> dict[str, object]:
    if not bundle.is_dir() or bundle.is_symlink():
        raise BundleError("bundle is not a regular directory")
    marker = bundle / MARKER
    if not marker.is_file() or marker.is_symlink():
        raise BundleError("missing publication marker")
    try:
        doc = json.loads(marker.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise BundleError("invalid publication marker: %s" % exc) from exc
    if not isinstance(doc, dict) or doc.get("schema_version") != SCHEMA_VERSION or doc.get("complete") is not True:
        raise BundleError("invalid publication marker schema")
    expected = doc.get("receipts")
    if not isinstance(expected, list) or len(expected) != len(RECEIPTS):
        raise BundleError("invalid receipt list")
    actual = [_receipt(bundle / name) for name in RECEIPTS]
    if expected != actual:
        raise BundleError("receipt hashes or byte counts do not match marker")
    return doc


def _discard_failed_pending_marker(pending: Path) -> None:
    """Remove only the private staging marker left by a failed publication."""
    try:
        pending.unlink()
    except FileNotFoundError:
        return
    except OSError as exc:
        raise BundleError("could not remove failed pending publication marker: %s" % exc) from exc


def _write_marker(bundle: Path, args: argparse.Namespace) -> None:
    marker = bundle / MARKER
    pending = bundle / (".%s.%s.pending" % (MARKER, uuid.uuid4().hex))
    doc = {
        "schema_version": SCHEMA_VERSION,
        "complete": True,
        "manifest_id": "L8-LOOTSIM-AUTHORIZED-MANIFEST-1",
        "parameters": {"seed": args.seed, "runs": args.runs, "table": args.table},
        "receipts": [_receipt(bundle / name) for name in RECEIPTS],
    }
    raw = (json.dumps(doc, sort_keys=True, indent=2) + "\n").encode("utf-8")
    fd = os.open(pending, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    try:
        with os.fdopen(fd, "wb") as handle:
            handle.write(raw)
            handle.flush()
            os.fsync(handle.fileno())
        # link is exclusive: unlike replace/rename, it cannot overwrite another publisher.
        os.link(pending, marker)
    except BaseException as exc:
        try:
            _discard_failed_pending_marker(pending)
        except BundleError as cleanup_exc:
            raise BundleError("publication failed and pending marker cleanup failed: %s" % cleanup_exc) from exc
        raise
    try:
        _discard_failed_pending_marker(pending)
    except BundleError as exc:
        # The durable, exclusive marker already exists. Do not return a false failure.
        print("[lootsim] published marker staging cleanup failed: %s" % exc, file=sys.stderr)


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--godot", required=True, type=Path)
    parser.add_argument("--out-root", required=True)
    parser.add_argument("--bundle-id", type=_bundle_id)
    parser.add_argument("--seed", required=True, type=int)
    parser.add_argument("--runs", required=True, type=int)
    parser.add_argument("--table", required=True)
    return parser


def main(argv: list[str] | None = None) -> int:
    args = _parser().parse_args(argv)
    if not args.godot.is_absolute() or not args.godot.is_file() or args.runs < 1 or not args.table:
        print("[lootsim] invalid --godot, --runs, or --table", file=sys.stderr)
        return 2
    try:
        root = _validate_root(args.out_root)
        bundle = _reserve(root, args.bundle_id)
    except BundleError as exc:
        print("[lootsim] %s" % exc, file=sys.stderr)
        return 2
    print(str(bundle), flush=True)
    command = [str(args.godot), "--headless", "--path", str(Path(__file__).resolve().parents[1] / "godot"), "--script", "res://labs/skeleton_lab/sim/loot_sim_runner.gd", "--", "--lootsim", "--matrix", "--seed", str(args.seed), "--runs", str(args.runs), "--table", args.table, "--out-bundle-dir", str(bundle)]
    if subprocess.run(command).returncode != 0:
        return 1
    try:
        _write_marker(bundle, args)
    except (BundleError, OSError) as exc:
        print("[lootsim] publication failed: %s" % exc, file=sys.stderr)
        return 1
    try:
        validate_bundle(bundle)
    except (BundleError, OSError) as exc:
        # The exclusive hard link above is the commit point. Validation here is
        # observational only: do not report a false failure for a marker that
        # consumers can still validate after a transient receipt-read error.
        print("[lootsim] published marker post-commit validation unavailable: %s" % exc, file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
