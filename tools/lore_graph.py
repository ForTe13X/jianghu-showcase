#!/usr/bin/env python3
"""Small, deterministic validator for the empty Lore authoring foundation.

This tool validates only optional lore/data/sources.json and claims.json.  It
never writes projections, promotes authority, or mutates a workspace.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path
from typing import Any


ID_RE = re.compile(r"^[a-z][a-z0-9_]*(\.[a-z0-9_]+){2,3}$")
SNAKE_RE = re.compile(r"^[a-z][a-z0-9_]*$")
RECORD_CLASSES = {
    "authorial_declaration",
    "in_world_primary",
    "in_world_secondary",
    "runtime_data",
    "repo_anchor",
}
AUTHORITIES = {"author", "proposal", "canon", "player", "runtime"}
STATUSES = {"draft", "contested", "accepted", "deprecated"}
HUMAN_STATES = {"not_run", "pending", "passed", "rejected"}
FORBIDDEN_AUTHORITIES = {"canon", "player", "runtime"}
SOURCE_KEYS = {
    "id", "record_class", "authority", "human_validation", "provenance", "title", "notes"
}
PROVENANCE_KEYS = {"locator", "license", "accessed_at", "scope"}
CLAIM_KEYS = {
    "id", "subject", "predicate", "object", "authority", "status", "human_validation", "source_refs", "notes"
}


def _error(errors: list[str], code: str, message: str) -> None:
    errors.append(f"{code}: {message}")


def _load_array(path: Path, errors: list[str], label: str) -> list[dict[str, Any]]:
    if not path.exists():
        return []
    try:
        value = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        _error(errors, "E_JSON", f"{label}: {exc}")
        return []
    if not isinstance(value, list):
        _error(errors, "E_SHAPE", f"{label} must be a JSON array")
        return []
    if any(not isinstance(item, dict) for item in value):
        _error(errors, "E_SHAPE", f"{label} items must be objects")
        return [item for item in value if isinstance(item, dict)]
    return value


def _check_common(item: dict[str, Any], index: int, label: str, errors: list[str]) -> str | None:
    item_id = item.get("id")
    if not isinstance(item_id, str) or not ID_RE.fullmatch(item_id):
        _error(errors, "E_ID", f"{label}[{index}] has invalid id")
        item_id = None
    authority = item.get("authority")
    if authority not in AUTHORITIES:
        _error(errors, "E_AUTHORITY", f"{label}[{index}] authority is invalid")
    elif authority in FORBIDDEN_AUTHORITIES:
        _error(errors, "E_FOUNDATION_AUTHORITY", f"{label}[{index}] cannot declare {authority}")
    human = item.get("human_validation", "not_run")
    if human not in HUMAN_STATES:
        _error(errors, "E_HUMAN_STATE", f"{label}[{index}] human_validation is invalid")
    elif human == "passed":
        _error(errors, "E_MACHINE_HUMAN_PASS", f"{label}[{index}] cannot assert human_validation=passed")
    return item_id


def _check_allowed_keys(item: dict[str, Any], allowed: set[str], label: str, errors: list[str]) -> None:
    for key in sorted(set(item) - allowed):
        _error(errors, "E_UNKNOWN_KEY", f"{label} contains unknown key {key}")


def _check_optional_strings(item: dict[str, Any], keys: set[str], label: str, errors: list[str]) -> None:
    for key in sorted(keys & set(item)):
        if not isinstance(item[key], str):
            _error(errors, "E_STRING", f"{label}.{key} must be a string")


def _check_optional_nonempty_strings(item: dict[str, Any], keys: set[str], label: str, errors: list[str]) -> None:
    for key in sorted(keys & set(item)):
        if not isinstance(item[key], str) or not item[key].strip():
            _error(errors, "E_STRING", f"{label}.{key} must be a non-empty string")


def _validate_sources(sources: list[dict[str, Any]], errors: list[str]) -> set[str]:
    ids: set[str] = set()
    for index, source in enumerate(sources):
        raw_id = source.get("id")
        _check_allowed_keys(source, SOURCE_KEYS, f"sources[{index}]", errors)
        _check_optional_strings(source, {"title", "notes"}, f"sources[{index}]", errors)
        item_id = _check_common(source, index, "sources", errors)
        if item_id:
            raw_id = item_id
        if isinstance(raw_id, str):
            if raw_id in ids:
                _error(errors, "E_DUPLICATE_ID", f"duplicate source id {raw_id}")
            ids.add(raw_id)
        if source.get("record_class") not in RECORD_CLASSES:
            _error(errors, "E_RECORD_CLASS", f"sources[{index}] record_class is invalid")
        provenance = source.get("provenance")
        if not isinstance(provenance, dict):
            _error(errors, "E_PROVENANCE", f"sources[{index}] provenance is required")
            continue
        _check_allowed_keys(provenance, PROVENANCE_KEYS, f"sources[{index}].provenance", errors)
        _check_optional_strings(provenance, PROVENANCE_KEYS, f"sources[{index}].provenance", errors)
        _check_optional_nonempty_strings(provenance, {"accessed_at", "scope"}, f"sources[{index}].provenance", errors)
        for key in ("locator", "license"):
            if not isinstance(provenance.get(key), str) or not provenance[key].strip():
                _error(errors, "E_PROVENANCE", f"sources[{index}] provenance.{key} is required")
    return ids


def _validate_claims(claims: list[dict[str, Any]], source_ids: set[str], errors: list[str]) -> None:
    ids: set[str] = set()
    for index, claim in enumerate(claims):
        raw_id = claim.get("id")
        _check_allowed_keys(claim, CLAIM_KEYS, f"claims[{index}]", errors)
        _check_optional_strings(claim, {"subject", "notes"}, f"claims[{index}]", errors)
        item_id = _check_common(claim, index, "claims", errors)
        if item_id:
            raw_id = item_id
        if isinstance(raw_id, str):
            if raw_id in ids:
                _error(errors, "E_DUPLICATE_ID", f"duplicate claim id {raw_id}")
            ids.add(raw_id)
        if not isinstance(claim.get("subject"), str) or not claim["subject"].strip():
            _error(errors, "E_CLAIM_SHAPE", f"claims[{index}] subject is required")
        if "object" not in claim:
            _error(errors, "E_CLAIM_SHAPE", f"claims[{index}] object is required")
        if not isinstance(claim.get("predicate"), str) or not SNAKE_RE.fullmatch(claim["predicate"]):
            _error(errors, "E_CLAIM_SHAPE", f"claims[{index}] predicate must be snake_case")
        if claim.get("status") not in STATUSES:
            _error(errors, "E_CLAIM_STATUS", f"claims[{index}] status is invalid")
        refs = claim.get("source_refs")
        if not isinstance(refs, list) or any(not isinstance(ref, str) for ref in refs):
            _error(errors, "E_SOURCE_REFS", f"claims[{index}] source_refs must be a string array")
            continue
        if not refs:
            _error(errors, "E_SOURCE_REFS", f"claims[{index}] source_refs must not be empty")
            continue
        if len(refs) != len(set(refs)):
            _error(errors, "E_SOURCE_REFS", f"claims[{index}] source_refs must be unique")
        for ref in refs:
            if ref not in source_ids:
                _error(errors, "E_SOURCE_CLOSURE", f"claims[{index}] references unknown source {ref}")


def validate_foundation(root: Path) -> dict[str, Any]:
    errors: list[str] = []
    data_dir = root / "lore" / "data"
    sources = _load_array(data_dir / "sources.json", errors, "sources.json")
    claims = _load_array(data_dir / "claims.json", errors, "claims.json")
    source_ids = _validate_sources(sources, errors)
    _validate_claims(claims, source_ids, errors)
    errors.sort()
    return {
        "root": str(root),
        "sources": len(sources),
        "claims": len(claims),
        "errors": errors,
        "warnings": [],
        "authority": "author/proposal only",
        "human_validation": "not_run",
        "canon_promotion": False,
        "player_runtime_writes": False,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    command = sub.add_parser("validate-foundation")
    command.add_argument("--root", default=".", type=Path)
    command.add_argument("--strict", action="store_true")
    args = parser.parse_args(argv)
    if args.command == "validate-foundation":
        report = validate_foundation(args.root.resolve())
        print(json.dumps(report, ensure_ascii=False, sort_keys=True, indent=2))
        return 1 if args.strict and report["errors"] else 0
    return 2


if __name__ == "__main__":
    sys.exit(main())
