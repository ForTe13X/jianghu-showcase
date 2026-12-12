"""Read-only file/declared-rights gates for one procedural asset stage.

No inference, Blender, process launch, network or game API. A PASS is not legal
clearance, proof of rendering, visual acceptance or runtime asset admission.
"""
from pathlib import Path
import argparse
import hashlib
import json
import os
import re
import stat
import sys

VERSION = 1
STAGE = "procedural_asset_stage1"
PIN_KEYS = {"path", "sha256", "bytes"}
TERM_KEYS = {"status", "basis", "subjects", "evidence", "reviewed_by", "note",
             "commercial_operation", "commercial_derivatives"}
ROOT_KEYS = {"schema_version", "stage", "asset_id", "phase", "input_role",
             "input", "producer", "config", "outputs", "input_terms",
             "code_terms", "model_components"}


class ManifestError(ValueError):
    pass


def need(condition, message):
    if not condition:
        raise ManifestError(message)


def shape(value, keys, where):
    need(type(value) is dict and set(value) == keys,
         f"{where}: expected exactly {sorted(keys)}")


def _pairs(items):
    result = {}
    for key, value in items:
        need(key not in result, f"JSON duplicate key: {key}")
        result[key] = value
    return result


def _nonfinite(value):
    raise ManifestError(f"nonfinite JSON value: {value}")


def decode(data, where):
    try:
        return json.loads(data.decode("utf-8"), object_pairs_hook=_pairs,
                          parse_constant=_nonfinite)
    except (UnicodeError, json.JSONDecodeError) as error:
        raise ManifestError(f"{where}: invalid UTF-8 JSON: {error}") from error


def _ordinary(path, root):
    need(path.is_relative_to(root), f"path escapes supplied root: {path}")
    need(".." not in path.relative_to(root).parts, f"parent alias is not allowed: {path}")
    cursor = root
    for part in path.relative_to(root).parts:
        cursor /= part
        try:
            info = cursor.lstat()
        except OSError as error:
            raise ManifestError(f"missing/unreadable file: {cursor}") from error
        need(not stat.S_ISLNK(info.st_mode) and not
             (getattr(info, "st_file_attributes", 0) & 0x400),
             f"symlink/reparse path is not an ordinary input: {cursor}")
    need(path.is_file(), f"not an ordinary file: {path}")


def _digest(path, root):
    _ordinary(path, root)
    before = path.stat()
    digest = hashlib.sha256()
    try:
        with path.open("rb") as stream:
            for block in iter(lambda: stream.read(1024 * 1024), b""):
                digest.update(block)
    except OSError as error:
        raise ManifestError(f"unreadable file: {path}") from error
    after = path.stat()
    need((before.st_size, before.st_mtime_ns, before.st_ino) ==
         (after.st_size, after.st_mtime_ns, after.st_ino),
         f"file changed during hash: {path}")
    return digest.hexdigest(), after.st_size


def validate_manifest(manifest_path, manifest_sha256, root):
    """Validate an exact manifest; read inputs only, return detached JSON facts."""
    root = Path(root).resolve(strict=True)
    need(root.is_dir(), "supplied root must be an existing directory")
    manifest_path = Path(manifest_path).absolute()
    need(re.fullmatch(r"[0-9a-f]{64}", manifest_sha256 or "") is not None,
         "manifest SHA256 must be an explicit lowercase64 hex pin")
    manifest_digest, _ = _digest(manifest_path, root)
    need(manifest_digest == manifest_sha256, "manifest SHA256 mismatch")
    doc = decode(manifest_path.read_bytes(), "manifest")
    shape(doc, ROOT_KEYS, "manifest")
    need(type(doc["schema_version"]) is int and doc["schema_version"] == VERSION,
         "unsupported schema_version")
    need(doc["stage"] == STAGE, "only procedural_asset_stage1 is supported")
    need(type(doc["asset_id"]) is str and re.fullmatch(
        r"[a-z][a-z0-9_]{0,63}", doc["asset_id"]) is not None, "invalid asset_id")
    need(doc["phase"] in ("planned", "closed"), "phase must be planned or closed")
    need(doc["input_role"] == "authored_source", "input must be authored_source; references are not runtime assets")
    need(type(doc["model_components"]) is list and not doc["model_components"],
         "procedural stage rejects every model/weight/LoRA/decoder component")
    need(type(doc["outputs"]) is list, "outputs must be a list")
    need(bool(doc["outputs"]) == (doc["phase"] == "closed"),
         "planned outputs must be empty; closed outputs must name actual files")
    checked = {}

    def check(pin, where):
        shape(pin, PIN_KEYS, where)
        relative = pin["path"]
        need(type(relative) is str and relative and "\\" not in relative and
             ":" not in relative and "\x00" not in relative and
             all(p not in ("", ".", "..") for p in relative.split("/")),
             f"{where}.path must be a root-relative slash path without aliases")
        need(type(pin["sha256"]) is str and re.fullmatch(r"[0-9a-f]{64}", pin["sha256"]) is not None,
             f"{where}: invalid SHA256")
        need(type(pin["bytes"]) is int and pin["bytes"] >= 0, f"{where}: invalid byte count")
        path = root.joinpath(*relative.split("/"))
        actual = _digest(path, root)
        need(actual == (pin["sha256"], pin["bytes"]), f"{where}: file hash/byte mismatch: {relative}")
        key = os.path.normcase(str(path.resolve(strict=True)))
        need(key not in checked or checked[key][1] == actual, f"conflicting pin: {relative}")
        checked[key] = (path, actual)
        return path

    primary = [check(doc[k], k) for k in ("input", "producer", "config")]
    primary += [check(pin, f"outputs[{i}]") for i, pin in enumerate(doc["outputs"])]
    need(len({os.path.normcase(str(p.resolve(strict=True))) for p in primary}) == len(primary),
         "input/producer/config/outputs must be distinct paths")
    need(type(decode(primary[2].read_bytes(), "config")) is dict, "config must be a JSON object")

    def terms(value, subjects, where):
        shape(value, TERM_KEYS, where)
        need(value["status"] == "reviewed_explicit_permission", f"{where}: unknown/rejected rights are not admitted")
        need(value["basis"] in ("owner_authorship", "license_review", "written_permission"),
             f"{where}: unsupported permission basis; SPDX alone is insufficient")
        need(value["commercial_operation"] is True and value["commercial_derivatives"] is True,
             f"{where}: both commercial operation and derivatives need explicit permission")
        need(type(value["subjects"]) is list and all(type(s) is str for s in value["subjects"])
             and sorted(value["subjects"]) == sorted(subjects),
             f"{where}: review must bind exactly its own component hashes")
        for name in ("reviewed_by", "note"):
            need(type(value[name]) is str and bool(value[name].strip()), f"{where}.{name}: explicit review required")
        evidence = check(value["evidence"], where + ".evidence")
        try:
            text = evidence.read_text(encoding="utf-8")
        except UnicodeError as error:
            raise ManifestError(f"{where}: review evidence must be readable UTF-8 text") from error
        need(text.strip() and "\x00" not in text, f"{where}: empty/binary review evidence")
        need(evidence not in primary, f"{where}: evidence must be a separate review/licence document")

    terms(doc["input_terms"], [doc["input"]["sha256"]], "input_terms")
    terms(doc["code_terms"], [doc["producer"]["sha256"], doc["config"]["sha256"]], "code_terms")
    for path, expected in checked.values():
        need(_digest(path, root) == expected, f"file changed before closure: {path}")
    need(_digest(manifest_path, root)[0] == manifest_sha256, "manifest changed before closure")
    return {"schema_version": VERSION, "status": "PASS_OFFLINE_MANIFEST_GATES_ONLY",
            "asset_id": doc["asset_id"], "stage": STAGE, "phase": doc["phase"],
            "manifest_sha256": manifest_sha256, "root": str(root),
            "outputs_checked": len(doc["outputs"]), "model_components": 0,
            "checked_files": [{"path": str(p), "sha256": pin[0], "bytes": pin[1]}
                              for p, pin in checked.values()],
            "limits": ["Pinned human rights declarations checked, not legal clearance or licence interpretation.",
                       "Component inventory is declared, not inferred from file contents.",
                       "No producer executed; closed files do not prove rendered views, quality or runtime admission."]}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--manifest-sha256", required=True)
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--report", type=Path)
    args = parser.parse_args(argv)
    try:
        report = validate_manifest(args.manifest, args.manifest_sha256, args.root)
        if args.report:
            target = args.report.absolute()
            root = args.root.resolve(strict=True)
            parent = target.parent.resolve(strict=True)
            need(parent.is_relative_to(root), "report must be inside supplied root")
            with target.open("x", encoding="utf-8", newline="\n") as stream:
                json.dump(report, stream, ensure_ascii=False, indent=2)
                stream.write("\n")
        print(json.dumps(report, ensure_ascii=False))
        return 0
    except (ManifestError, OSError) as error:
        print(json.dumps({"status": "FAIL_OFFLINE_MANIFEST_GATES", "error": str(error)}), file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
