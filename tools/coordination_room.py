#!/usr/bin/env python3
"""Atomic coordination room for Jianghu's multi-session control plane.

The room is intentionally outside product/runtime authority. It stores leases,
resource claims, session status, and an append-only event stream in one SQLite
database shared by every worktree through Git's common directory.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import secrets
import sqlite3
import subprocess
import sys
import time
import uuid
from functools import partial
from pathlib import Path, PurePosixPath
from typing import Any, Callable, Iterable, Sequence


SCHEMA_VERSION = 1
DEFAULT_TTL_SECONDS = 4 * 60 * 60
MAX_TTL_SECONDS = 7 * 24 * 60 * 60

ACTIVE_STATUSES = {"active", "waiting", "blocked", "handoff_ready"}
TERMINAL_STATUSES = {"released", "revoked", "expired"}
ALL_STATUSES = ACTIVE_STATUSES | TERMINAL_STATUSES

RESOURCE_KINDS = {
    "path",
    "contract",
    "branch",
    "worktree",
    "pr",
    "git_ref",
    "framebuffer",
    "godot_import_cache",
    "full_gut",
    "production_save_profile",
    "recorder",
    "capture",
    "audio",
    "tts",
    "git_integration",
}
PATH_RESOURCE_KINDS = {"path", "contract"}

EXIT_OK = 0
EXIT_USAGE = 2
EXIT_CONFLICT = 3
EXIT_NOT_FOUND = 4
EXIT_UNAUTHORIZED = 5
EXIT_INVALID_STATE = 6
EXIT_RUNTIME = 7

_KIND_RE = re.compile(r"^[a-z][a-z0-9_]*$")
_SHA_RE = re.compile(r"^[0-9a-f]{40}$")
_TOKEN_OPTION = "--token"
_SENSITIVE_INVALID_INPUT_MESSAGE = "invalid command input"


class RoomError(Exception):
    exit_code = EXIT_INVALID_STATE
    code = "room_error"

    def __init__(self, message: str, *, details: Any = None):
        super().__init__(message)
        self.details = details


class RoomConflict(RoomError):
    exit_code = EXIT_CONFLICT
    code = "conflict"


class LeaseNotFound(RoomError):
    exit_code = EXIT_NOT_FOUND
    code = "not_found"


class Unauthorized(RoomError):
    exit_code = EXIT_UNAUTHORIZED
    code = "unauthorized"


class InvalidInput(RoomError):
    exit_code = EXIT_USAGE
    code = "invalid_input"


class JsonArgumentParser(argparse.ArgumentParser):
    """Raise usage failures so the CLI can emit its JSON error contract."""

    def __init__(self, *args: Any, sensitive_diagnostics: bool = False, **kwargs: Any):
        super().__init__(*args, **kwargs)
        self.sensitive_diagnostics = sensitive_diagnostics

    def error(self, message: str) -> None:
        if self.sensitive_diagnostics:
            message = _SENSITIVE_INVALID_INPUT_MESSAGE
        raise InvalidInput(message)


def _has_token_option(cli_args: Sequence[str]) -> bool:
    """Detect token-prefix spellings without interpreting or changing argv."""

    for argument in cli_args:
        option_name = argument.partition("=")[0]
        if len(option_name) > 2 and _TOKEN_OPTION.startswith(option_name):
            return True
    return False


def _utc_iso(epoch_seconds: float) -> str:
    return time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(epoch_seconds))


def _token_hash(token: str) -> str:
    return hashlib.sha256(token.encode("utf-8")).hexdigest()


def _validate_ttl(ttl_seconds: int) -> int:
    if ttl_seconds <= 0 or ttl_seconds > MAX_TTL_SECONDS:
        raise InvalidInput(
            f"ttl_seconds must be in [1, {MAX_TTL_SECONDS}]",
            details={"ttl_seconds": ttl_seconds},
        )
    return ttl_seconds


def _validate_sha(value: str | None, field: str) -> str | None:
    if value is None:
        return None
    normalized = value.strip().lower()
    if not _SHA_RE.fullmatch(normalized):
        raise InvalidInput(f"{field} must be a full 40-character Git object id")
    return normalized


def _normalize_repo_path(value: str) -> tuple[str, str]:
    raw = value.strip().replace("\\", "/")
    if not raw or raw.startswith("/") or re.match(r"^[A-Za-z]:", raw):
        raise InvalidInput("path and contract resources must be non-empty repo-relative paths")
    parts = []
    for part in PurePosixPath(raw).parts:
        if part in ("", "."):
            continue
        if part == "..":
            raise InvalidInput("path and contract resources may not contain '..'")
        parts.append(part)
    if not parts:
        raise InvalidInput("path and contract resources may not resolve to the repository root")
    display = "/".join(parts)
    return display, display.casefold()


def _normalize_resource(kind: str, name: str) -> dict[str, str]:
    kind = kind.strip().lower()
    if not _KIND_RE.fullmatch(kind) or kind not in RESOURCE_KINDS:
        raise InvalidInput(
            f"unsupported resource kind: {kind!r}",
            details={"allowed_kinds": sorted(RESOURCE_KINDS)},
        )
    name = name.strip()
    if not name:
        raise InvalidInput("resource name may not be empty")

    if kind in PATH_RESOURCE_KINDS:
        display, canonical = _normalize_repo_path(name)
    elif kind == "worktree":
        if not os.path.isabs(name):
            raise InvalidInput("worktree resource names must be absolute paths")
        display = os.path.normpath(os.path.abspath(name))
        canonical = os.path.normcase(display).casefold()
    elif kind == "pr":
        display = name[1:] if name.startswith("#") else name
        if not display.isdigit():
            raise InvalidInput("pr resource names must be numeric, for example pr:27")
        canonical = str(int(display))
        display = canonical
    else:
        display = name.replace("\\", "/")
        canonical = display.casefold()

    return {"kind": kind, "name": display, "canonical": canonical}


def parse_resource(value: str) -> dict[str, str]:
    if ":" not in value:
        raise InvalidInput("resources use KIND:NAME syntax")
    kind, name = value.split(":", 1)
    return _normalize_resource(kind, name)


def _resources_overlap(left: dict[str, str], right: dict[str, str]) -> bool:
    if left["kind"] in PATH_RESOURCE_KINDS and right["kind"] in PATH_RESOURCE_KINDS:
        a = left["canonical"]
        b = right["canonical"]
        return a == b or a.startswith(b + "/") or b.startswith(a + "/")
    return left["kind"] == right["kind"] and left["canonical"] == right["canonical"]


def _deduplicate_resources(resources: Iterable[dict[str, str]]) -> list[dict[str, str]]:
    result: list[dict[str, str]] = []
    for resource in resources:
        if any(
            resource["kind"] == existing["kind"]
            and resource["canonical"] == existing["canonical"]
            for existing in result
        ):
            continue
        result.append(resource)
    if not result:
        raise InvalidInput("at least one resource is required")
    return result


def discover_default_db(repo: str | os.PathLike[str] | None = None) -> Path:
    cwd = Path(repo or os.getcwd()).resolve()
    completed = subprocess.run(
        ["git", "rev-parse", "--path-format=absolute", "--git-common-dir"],
        cwd=cwd,
        check=False,
        capture_output=True,
        text=True,
        encoding="utf-8",
    )
    if completed.returncode != 0:
        raise InvalidInput(
            "cannot discover Git common directory; pass --db explicitly",
            details={"stderr": completed.stderr.strip()},
        )
    return Path(completed.stdout.strip()) / "codex" / "coordination_room.sqlite3"


class CoordinationRoom:
    def __init__(
        self,
        db_path: str | os.PathLike[str],
        *,
        now_fn: Callable[[], float] = time.time,
    ) -> None:
        self.db_path = Path(db_path).resolve()
        self._now_fn = now_fn
        self.db_path.parent.mkdir(parents=True, exist_ok=True)
        self._initialize()

    def _connect(self) -> sqlite3.Connection:
        connection = sqlite3.connect(str(self.db_path), timeout=10, isolation_level=None)
        connection.row_factory = sqlite3.Row
        connection.execute("PRAGMA foreign_keys = ON")
        connection.execute("PRAGMA busy_timeout = 10000")
        connection.execute("PRAGMA journal_mode = WAL")
        connection.execute("PRAGMA synchronous = FULL")
        return connection

    def _initialize(self) -> None:
        connection = self._connect()
        try:
            connection.executescript(
                """
                CREATE TABLE IF NOT EXISTS metadata (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );
                CREATE TABLE IF NOT EXISTS leases (
                    lease_id TEXT PRIMARY KEY,
                    token_hash TEXT NOT NULL,
                    owner TEXT NOT NULL,
                    role TEXT NOT NULL,
                    objective TEXT NOT NULL,
                    status TEXT NOT NULL,
                    baseline_sha TEXT,
                    baseline_tree TEXT,
                    branch TEXT,
                    worktree TEXT,
                    pr TEXT,
                    handoff_token TEXT,
                    acquired_at TEXT NOT NULL,
                    renewed_at TEXT NOT NULL,
                    expires_at TEXT NOT NULL,
                    expires_epoch INTEGER NOT NULL,
                    terminal_at TEXT,
                    terminal_reason TEXT
                );
                CREATE TABLE IF NOT EXISTS resources (
                    lease_id TEXT NOT NULL REFERENCES leases(lease_id),
                    ordinal INTEGER NOT NULL,
                    kind TEXT NOT NULL,
                    name TEXT NOT NULL,
                    canonical TEXT NOT NULL,
                    PRIMARY KEY (lease_id, ordinal)
                );
                CREATE INDEX IF NOT EXISTS resources_lookup
                    ON resources(kind, canonical);
                CREATE UNIQUE INDEX IF NOT EXISTS one_active_lease_per_owner
                    ON leases(owner)
                    WHERE status IN ('active', 'waiting', 'blocked', 'handoff_ready');
                CREATE TABLE IF NOT EXISTS events (
                    seq INTEGER PRIMARY KEY AUTOINCREMENT,
                    event_id TEXT NOT NULL UNIQUE,
                    at TEXT NOT NULL,
                    event_type TEXT NOT NULL,
                    actor TEXT NOT NULL,
                    lease_id TEXT,
                    payload_json TEXT NOT NULL
                );
                """
            )
            connection.execute(
                "INSERT OR IGNORE INTO metadata(key, value) VALUES('schema_version', ?)",
                (str(SCHEMA_VERSION),),
            )
            row = connection.execute(
                "SELECT value FROM metadata WHERE key = 'schema_version'"
            ).fetchone()
            if int(row["value"]) != SCHEMA_VERSION:
                raise RoomError(
                    f"unsupported room schema {row['value']}; expected {SCHEMA_VERSION}"
                )
        finally:
            connection.close()

    def _insert_event(
        self,
        connection: sqlite3.Connection,
        *,
        event_type: str,
        actor: str,
        lease_id: str | None,
        payload: dict[str, Any],
        now: float,
    ) -> int:
        cursor = connection.execute(
            """
            INSERT INTO events(event_id, at, event_type, actor, lease_id, payload_json)
            VALUES(?, ?, ?, ?, ?, ?)
            """,
            (
                uuid.uuid4().hex,
                _utc_iso(now),
                event_type,
                actor,
                lease_id,
                json.dumps(payload, ensure_ascii=False, sort_keys=True, separators=(",", ":")),
            ),
        )
        return int(cursor.lastrowid)

    def _expire_due(self, connection: sqlite3.Connection, now: float) -> list[str]:
        rows = connection.execute(
            """
            SELECT lease_id, owner FROM leases
            WHERE status IN ('active', 'waiting', 'blocked', 'handoff_ready')
              AND expires_epoch <= ?
            ORDER BY acquired_at, lease_id
            """,
            (int(now),),
        ).fetchall()
        expired: list[str] = []
        for row in rows:
            connection.execute(
                """
                UPDATE leases
                SET status = 'expired', terminal_at = ?, terminal_reason = 'ttl_elapsed'
                WHERE lease_id = ?
                """,
                (_utc_iso(now), row["lease_id"]),
            )
            self._insert_event(
                connection,
                event_type="lease_expired",
                actor="coordination_room",
                lease_id=row["lease_id"],
                payload={"owner": row["owner"], "reason": "ttl_elapsed"},
                now=now,
            )
            expired.append(row["lease_id"])
        return expired

    def _active_resource_rows(self, connection: sqlite3.Connection) -> list[sqlite3.Row]:
        return connection.execute(
            """
            SELECT r.lease_id, r.kind, r.name, r.canonical,
                   l.owner, l.role, l.objective, l.status, l.expires_at
            FROM resources r
            JOIN leases l ON l.lease_id = r.lease_id
            WHERE l.status IN ('active', 'waiting', 'blocked', 'handoff_ready')
            ORDER BY l.acquired_at, r.ordinal
            """
        ).fetchall()

    def claim(
        self,
        *,
        owner: str,
        role: str,
        objective: str,
        resources: Sequence[str | dict[str, str]],
        ttl_seconds: int = DEFAULT_TTL_SECONDS,
        baseline_sha: str | None = None,
        baseline_tree: str | None = None,
        branch: str | None = None,
        worktree: str | None = None,
        pr: str | None = None,
        handoff_token: str | None = None,
    ) -> dict[str, Any]:
        owner = owner.strip()
        role = role.strip()
        objective = objective.strip()
        if not owner or not role or not objective:
            raise InvalidInput("owner, role, and objective are required")
        ttl_seconds = _validate_ttl(int(ttl_seconds))
        baseline_sha = _validate_sha(baseline_sha, "baseline_sha")
        baseline_tree = _validate_sha(baseline_tree, "baseline_tree")
        if (baseline_sha is None) != (baseline_tree is None):
            raise InvalidInput("baseline_sha and baseline_tree must be provided together")
        parsed_resources = _deduplicate_resources(
            parse_resource(value)
            if isinstance(value, str)
            else _normalize_resource(value["kind"], value["name"])
            for value in resources
        )

        metadata_resources = {
            "branch": branch,
            "worktree": worktree,
            "pr": pr,
        }
        normalized_metadata: dict[str, str | None] = {}
        for kind, value in metadata_resources.items():
            if value is None:
                normalized_metadata[kind] = None
                continue
            normalized = _normalize_resource(kind, value)
            if not any(
                resource["kind"] == normalized["kind"]
                and resource["canonical"] == normalized["canonical"]
                for resource in parsed_resources
            ):
                raise InvalidInput(
                    f"{kind} metadata requires the matching {kind}: resource in the bundle"
                )
            normalized_metadata[kind] = normalized["name"]
        branch = normalized_metadata["branch"]
        worktree = normalized_metadata["worktree"]
        pr = normalized_metadata["pr"]
        now = self._now_fn()
        expires_epoch = int(now) + ttl_seconds
        lease_id = uuid.uuid4().hex
        token = secrets.token_urlsafe(32)

        connection = self._connect()
        try:
            connection.execute("BEGIN IMMEDIATE")
            self._expire_due(connection, now)

            owner_row = connection.execute(
                """
                SELECT lease_id, role, objective, status, expires_at FROM leases
                WHERE owner = ?
                  AND status IN ('active', 'waiting', 'blocked', 'handoff_ready')
                ORDER BY acquired_at LIMIT 1
                """,
                (owner,),
            ).fetchone()
            conflicts: list[dict[str, Any]] = []
            if owner_row is not None:
                conflicts.append(
                    {
                        "reason": "owner_already_has_active_lease",
                        "lease_id": owner_row["lease_id"],
                        "owner": owner,
                        "role": owner_row["role"],
                        "objective": owner_row["objective"],
                        "status": owner_row["status"],
                        "expires_at": owner_row["expires_at"],
                    }
                )

            for existing in self._active_resource_rows(connection):
                existing_resource = {
                    "kind": existing["kind"],
                    "name": existing["name"],
                    "canonical": existing["canonical"],
                }
                for requested in parsed_resources:
                    if _resources_overlap(requested, existing_resource):
                        conflicts.append(
                            {
                                "reason": "resource_conflict",
                                "requested": {
                                    "kind": requested["kind"],
                                    "name": requested["name"],
                                },
                                "held": {
                                    "kind": existing["kind"],
                                    "name": existing["name"],
                                },
                                "lease_id": existing["lease_id"],
                                "owner": existing["owner"],
                                "role": existing["role"],
                                "objective": existing["objective"],
                                "status": existing["status"],
                                "expires_at": existing["expires_at"],
                            }
                        )

            if conflicts:
                seq = self._insert_event(
                    connection,
                    event_type="claim_rejected",
                    actor=owner,
                    lease_id=None,
                    payload={
                        "role": role,
                        "objective": objective,
                        "resources": [
                            {"kind": row["kind"], "name": row["name"]}
                            for row in parsed_resources
                        ],
                        "conflicts": conflicts,
                    },
                    now=now,
                )
                connection.execute("COMMIT")
                raise RoomConflict(
                    "claim rejected because the owner or resource is already leased",
                    details={"event_seq": seq, "conflicts": conflicts},
                )

            acquired_at = _utc_iso(now)
            expires_at = _utc_iso(expires_epoch)
            connection.execute(
                """
                INSERT INTO leases(
                    lease_id, token_hash, owner, role, objective, status,
                    baseline_sha, baseline_tree, branch, worktree, pr, handoff_token,
                    acquired_at, renewed_at, expires_at, expires_epoch
                ) VALUES(?, ?, ?, ?, ?, 'active', ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                """,
                (
                    lease_id,
                    _token_hash(token),
                    owner,
                    role,
                    objective,
                    baseline_sha,
                    baseline_tree,
                    branch,
                    worktree,
                    pr,
                    handoff_token,
                    acquired_at,
                    acquired_at,
                    expires_at,
                    expires_epoch,
                ),
            )
            for ordinal, resource in enumerate(parsed_resources):
                connection.execute(
                    """
                    INSERT INTO resources(lease_id, ordinal, kind, name, canonical)
                    VALUES(?, ?, ?, ?, ?)
                    """,
                    (
                        lease_id,
                        ordinal,
                        resource["kind"],
                        resource["name"],
                        resource["canonical"],
                    ),
                )
            seq = self._insert_event(
                connection,
                event_type="lease_claimed",
                actor=owner,
                lease_id=lease_id,
                payload={
                    "role": role,
                    "objective": objective,
                    "handoff_token": handoff_token,
                    "resources": [
                        {"kind": row["kind"], "name": row["name"]}
                        for row in parsed_resources
                    ],
                    "expires_at": expires_at,
                },
                now=now,
            )
            connection.execute("COMMIT")
        except RoomError:
            if connection.in_transaction:
                connection.execute("ROLLBACK")
            raise
        except Exception:
            if connection.in_transaction:
                connection.execute("ROLLBACK")
            raise
        finally:
            connection.close()

        return {
            "ok": True,
            "event_seq": seq,
            "lease": {
                "lease_id": lease_id,
                "token": token,
                "owner": owner,
                "role": role,
                "objective": objective,
                "status": "active",
                "resources": [
                    {"kind": row["kind"], "name": row["name"]}
                    for row in parsed_resources
                ],
                "baseline_sha": baseline_sha,
                "baseline_tree": baseline_tree,
                "branch": branch,
                "worktree": worktree,
                "pr": pr,
                "handoff_token": handoff_token,
                "acquired_at": acquired_at,
                "renewed_at": acquired_at,
                "expires_at": expires_at,
            },
        }

    def _authorized_active_lease(
        self,
        connection: sqlite3.Connection,
        *,
        lease_id: str,
        token: str,
        now: float,
    ) -> sqlite3.Row:
        self._expire_due(connection, now)
        row = connection.execute("SELECT * FROM leases WHERE lease_id = ?", (lease_id,)).fetchone()
        if row is None:
            raise LeaseNotFound(f"lease not found: {lease_id}")
        if not secrets.compare_digest(row["token_hash"], _token_hash(token)):
            raise Unauthorized("lease token does not match")
        if row["status"] not in ACTIVE_STATUSES:
            raise RoomError(
                f"lease is not active: {row['status']}",
                details={"lease_id": lease_id, "status": row["status"]},
            )
        return row

    def renew(self, *, lease_id: str, token: str, ttl_seconds: int) -> dict[str, Any]:
        ttl_seconds = _validate_ttl(int(ttl_seconds))
        now = self._now_fn()
        expires_epoch = int(now) + ttl_seconds
        connection = self._connect()
        try:
            connection.execute("BEGIN IMMEDIATE")
            row = self._authorized_active_lease(
                connection, lease_id=lease_id, token=token, now=now
            )
            renewed_at = _utc_iso(now)
            expires_at = _utc_iso(expires_epoch)
            connection.execute(
                "UPDATE leases SET renewed_at = ?, expires_at = ?, expires_epoch = ? WHERE lease_id = ?",
                (renewed_at, expires_at, expires_epoch, lease_id),
            )
            seq = self._insert_event(
                connection,
                event_type="lease_renewed",
                actor=row["owner"],
                lease_id=lease_id,
                payload={"expires_at": expires_at},
                now=now,
            )
            connection.execute("COMMIT")
            return {"ok": True, "event_seq": seq, "lease_id": lease_id, "expires_at": expires_at}
        except Exception:
            if connection.in_transaction:
                connection.execute("ROLLBACK")
            raise
        finally:
            connection.close()

    def release(self, *, lease_id: str, token: str, reason: str) -> dict[str, Any]:
        now = self._now_fn()
        connection = self._connect()
        try:
            connection.execute("BEGIN IMMEDIATE")
            row = self._authorized_active_lease(
                connection, lease_id=lease_id, token=token, now=now
            )
            connection.execute(
                "UPDATE leases SET status = 'released', terminal_at = ?, terminal_reason = ? WHERE lease_id = ?",
                (_utc_iso(now), reason, lease_id),
            )
            seq = self._insert_event(
                connection,
                event_type="lease_released",
                actor=row["owner"],
                lease_id=lease_id,
                payload={"reason": reason},
                now=now,
            )
            connection.execute("COMMIT")
            return {"ok": True, "event_seq": seq, "lease_id": lease_id, "status": "released"}
        except Exception:
            if connection.in_transaction:
                connection.execute("ROLLBACK")
            raise
        finally:
            connection.close()

    def revoke(self, *, lease_id: str, actor: str, reason: str) -> dict[str, Any]:
        actor = actor.strip()
        reason = reason.strip()
        if not actor or not reason:
            raise InvalidInput("revoke requires actor and reason")
        now = self._now_fn()
        connection = self._connect()
        try:
            connection.execute("BEGIN IMMEDIATE")
            self._expire_due(connection, now)
            row = connection.execute("SELECT * FROM leases WHERE lease_id = ?", (lease_id,)).fetchone()
            if row is None:
                raise LeaseNotFound(f"lease not found: {lease_id}")
            if row["status"] not in ACTIVE_STATUSES:
                raise RoomError(
                    f"lease is not active: {row['status']}",
                    details={"lease_id": lease_id, "status": row["status"]},
                )
            connection.execute(
                "UPDATE leases SET status = 'revoked', terminal_at = ?, terminal_reason = ? WHERE lease_id = ?",
                (_utc_iso(now), reason, lease_id),
            )
            seq = self._insert_event(
                connection,
                event_type="lease_revoked",
                actor=actor,
                lease_id=lease_id,
                payload={"owner": row["owner"], "reason": reason},
                now=now,
            )
            connection.execute("COMMIT")
            return {"ok": True, "event_seq": seq, "lease_id": lease_id, "status": "revoked"}
        except Exception:
            if connection.in_transaction:
                connection.execute("ROLLBACK")
            raise
        finally:
            connection.close()

    def set_status(
        self,
        *,
        lease_id: str,
        token: str,
        status: str,
        note: str | None,
    ) -> dict[str, Any]:
        if status not in ACTIVE_STATUSES:
            raise InvalidInput(f"status must be one of {sorted(ACTIVE_STATUSES)}")
        now = self._now_fn()
        connection = self._connect()
        try:
            connection.execute("BEGIN IMMEDIATE")
            row = self._authorized_active_lease(
                connection, lease_id=lease_id, token=token, now=now
            )
            previous = row["status"]
            connection.execute("UPDATE leases SET status = ? WHERE lease_id = ?", (status, lease_id))
            seq = self._insert_event(
                connection,
                event_type="status_changed",
                actor=row["owner"],
                lease_id=lease_id,
                payload={"from": previous, "to": status, "note": note},
                now=now,
            )
            connection.execute("COMMIT")
            return {"ok": True, "event_seq": seq, "lease_id": lease_id, "status": status}
        except Exception:
            if connection.in_transaction:
                connection.execute("ROLLBACK")
            raise
        finally:
            connection.close()

    def broadcast(
        self,
        *,
        actor: str,
        message: str,
        level: str = "info",
        lease_id: str | None = None,
        token: str | None = None,
    ) -> dict[str, Any]:
        actor = actor.strip()
        message = message.strip()
        if not actor or not message:
            raise InvalidInput("broadcast requires actor and message")
        if level not in {"info", "warning", "blocker", "handoff"}:
            raise InvalidInput("broadcast level must be info, warning, blocker, or handoff")
        now = self._now_fn()
        connection = self._connect()
        try:
            connection.execute("BEGIN IMMEDIATE")
            self._expire_due(connection, now)
            if lease_id is not None:
                if token is None:
                    raise Unauthorized("lease-scoped broadcast requires --token")
                row = self._authorized_active_lease(
                    connection, lease_id=lease_id, token=token, now=now
                )
                if row["owner"] != actor:
                    raise Unauthorized("broadcast actor must match lease owner")
            seq = self._insert_event(
                connection,
                event_type="broadcast",
                actor=actor,
                lease_id=lease_id,
                payload={"level": level, "message": message},
                now=now,
            )
            connection.execute("COMMIT")
            return {"ok": True, "event_seq": seq}
        except Exception:
            if connection.in_transaction:
                connection.execute("ROLLBACK")
            raise
        finally:
            connection.close()

    def _lease_dict(self, connection: sqlite3.Connection, row: sqlite3.Row) -> dict[str, Any]:
        resources = connection.execute(
            "SELECT kind, name FROM resources WHERE lease_id = ? ORDER BY ordinal",
            (row["lease_id"],),
        ).fetchall()
        return {
            "lease_id": row["lease_id"],
            "owner": row["owner"],
            "role": row["role"],
            "objective": row["objective"],
            "status": row["status"],
            "resources": [{"kind": item["kind"], "name": item["name"]} for item in resources],
            "baseline_sha": row["baseline_sha"],
            "baseline_tree": row["baseline_tree"],
            "branch": row["branch"],
            "worktree": row["worktree"],
            "pr": row["pr"],
            "handoff_token": row["handoff_token"],
            "acquired_at": row["acquired_at"],
            "renewed_at": row["renewed_at"],
            "expires_at": row["expires_at"],
            "terminal_at": row["terminal_at"],
            "terminal_reason": row["terminal_reason"],
        }

    @staticmethod
    def _event_dict(row: sqlite3.Row) -> dict[str, Any]:
        return {
            "seq": row["seq"],
            "event_id": row["event_id"],
            "at": row["at"],
            "event_type": row["event_type"],
            "actor": row["actor"],
            "lease_id": row["lease_id"],
            "payload": json.loads(row["payload_json"]),
        }

    def state(self, *, recent_events: int = 20, include_terminal: bool = False) -> dict[str, Any]:
        if recent_events < 0 or recent_events > 1000:
            raise InvalidInput("recent_events must be in [0, 1000]")
        now = self._now_fn()
        connection = self._connect()
        try:
            connection.execute("BEGIN IMMEDIATE")
            expired = self._expire_due(connection, now)
            statuses = tuple(sorted(ALL_STATUSES if include_terminal else ACTIVE_STATUSES))
            placeholders = ",".join("?" for _ in statuses)
            lease_rows = connection.execute(
                f"SELECT * FROM leases WHERE status IN ({placeholders}) ORDER BY acquired_at, lease_id",
                statuses,
            ).fetchall()
            event_rows = []
            if recent_events:
                event_rows = connection.execute(
                    "SELECT * FROM events ORDER BY seq DESC LIMIT ?", (recent_events,)
                ).fetchall()
                event_rows = list(reversed(event_rows))
            revision_row = connection.execute(
                "SELECT COALESCE(MAX(seq), 0) AS revision FROM events"
            ).fetchone()
            leases = [self._lease_dict(connection, row) for row in lease_rows]
            events = [self._event_dict(row) for row in event_rows]
            connection.execute("COMMIT")
            return {
                "ok": True,
                "schema_version": SCHEMA_VERSION,
                "revision": int(revision_row["revision"]),
                "db_path": str(self.db_path),
                "expired_during_read": expired,
                "leases": leases,
                "recent_events": events,
            }
        except Exception:
            if connection.in_transaction:
                connection.execute("ROLLBACK")
            raise
        finally:
            connection.close()

    def events(self, *, after: int = 0, limit: int = 100) -> dict[str, Any]:
        if after < 0 or limit <= 0 or limit > 1000:
            raise InvalidInput("after must be >= 0 and limit must be in [1, 1000]")
        connection = self._connect()
        try:
            rows = connection.execute(
                "SELECT * FROM events WHERE seq > ? ORDER BY seq LIMIT ?", (after, limit)
            ).fetchall()
            return {"ok": True, "events": [self._event_dict(row) for row in rows]}
        finally:
            connection.close()


def _build_parser(*, sensitive_diagnostics: bool = False) -> argparse.ArgumentParser:
    parser = JsonArgumentParser(
        description=__doc__, sensitive_diagnostics=sensitive_diagnostics
    )
    parser.add_argument("--db", help="explicit room SQLite path; defaults to Git common dir")
    parser.add_argument("--repo", help="repository/worktree used to discover Git common dir")
    parser.add_argument("--pretty", action="store_true", help="pretty-print JSON output")
    subparsers = parser.add_subparsers(
        dest="command",
        required=True,
        parser_class=partial(
            JsonArgumentParser, sensitive_diagnostics=sensitive_diagnostics
        ),
    )
    subparsers.add_parser("init", help="initialize the room database")

    claim = subparsers.add_parser("claim", help="atomically claim one resource bundle")
    claim.add_argument("--owner", required=True)
    claim.add_argument("--role", required=True)
    claim.add_argument("--objective", required=True)
    claim.add_argument("--resource", action="append", required=True, help="repeatable KIND:NAME")
    claim.add_argument("--ttl-seconds", type=int, default=DEFAULT_TTL_SECONDS)
    claim.add_argument("--baseline-sha")
    claim.add_argument("--baseline-tree")
    claim.add_argument("--branch")
    claim.add_argument("--worktree")
    claim.add_argument("--pr")
    claim.add_argument("--handoff-token")

    renew = subparsers.add_parser("renew", help="renew an active lease")
    renew.add_argument("--lease-id", required=True)
    renew.add_argument("--token", required=True)
    renew.add_argument("--ttl-seconds", type=int, default=DEFAULT_TTL_SECONDS)

    release = subparsers.add_parser("release", help="release a lease with its token")
    release.add_argument("--lease-id", required=True)
    release.add_argument("--token", required=True)
    release.add_argument("--reason", required=True)

    revoke = subparsers.add_parser("revoke", help="coordinator force-revokes an active lease")
    revoke.add_argument("--lease-id", required=True)
    revoke.add_argument("--actor", required=True)
    revoke.add_argument("--reason", required=True)

    status = subparsers.add_parser("status", help="update active session status")
    status.add_argument("--lease-id", required=True)
    status.add_argument("--token", required=True)
    status.add_argument("--status", required=True, choices=sorted(ACTIVE_STATUSES))
    status.add_argument("--note")

    state = subparsers.add_parser("state", help="query room state and recent broadcasts")
    state.add_argument("--recent-events", type=int, default=20)
    state.add_argument("--include-terminal", action="store_true")

    events = subparsers.add_parser("events", help="read append-only events after a revision")
    events.add_argument("--after", type=int, default=0)
    events.add_argument("--limit", type=int, default=100)

    broadcast = subparsers.add_parser("broadcast", help="append a structured room message")
    broadcast.add_argument("--actor", required=True)
    broadcast.add_argument("--message", required=True)
    broadcast.add_argument(
        "--level", default="info", choices=["info", "warning", "blocker", "handoff"]
    )
    broadcast.add_argument("--lease-id")
    broadcast.add_argument("--token")
    return parser


def _emit(payload: dict[str, Any], *, pretty: bool, stream: Any = sys.stdout) -> None:
    serialized = json.dumps(
        payload,
        ensure_ascii=True,
        sort_keys=True,
        indent=2 if pretty else None,
        separators=None if pretty else (",", ":"),
    )
    stream.write(serialized + "\n")


def _emit_failure(
    *,
    code: str,
    message: str,
    details: Any = None,
    pretty: bool,
) -> None:
    _emit(
        {
            "ok": False,
            "error": code,
            "message": message,
            "details": details,
        },
        pretty=pretty,
        stream=sys.stderr,
    )


def main(argv: Sequence[str] | None = None) -> int:
    cli_args = list(argv) if argv is not None else sys.argv[1:]
    parser = _build_parser(sensitive_diagnostics=_has_token_option(cli_args))
    pretty = "--pretty" in cli_args
    try:
        args = parser.parse_args(cli_args)
        pretty = args.pretty
        db_path = Path(args.db).resolve() if args.db else discover_default_db(args.repo)
        room = CoordinationRoom(db_path)
        if args.command == "init":
            result = room.state(recent_events=0)
        elif args.command == "claim":
            result = room.claim(
                owner=args.owner,
                role=args.role,
                objective=args.objective,
                resources=args.resource,
                ttl_seconds=args.ttl_seconds,
                baseline_sha=args.baseline_sha,
                baseline_tree=args.baseline_tree,
                branch=args.branch,
                worktree=args.worktree,
                pr=args.pr,
                handoff_token=args.handoff_token,
            )
        elif args.command == "renew":
            result = room.renew(
                lease_id=args.lease_id, token=args.token, ttl_seconds=args.ttl_seconds
            )
        elif args.command == "release":
            result = room.release(
                lease_id=args.lease_id, token=args.token, reason=args.reason
            )
        elif args.command == "revoke":
            result = room.revoke(
                lease_id=args.lease_id, actor=args.actor, reason=args.reason
            )
        elif args.command == "status":
            result = room.set_status(
                lease_id=args.lease_id,
                token=args.token,
                status=args.status,
                note=args.note,
            )
        elif args.command == "state":
            result = room.state(
                recent_events=args.recent_events, include_terminal=args.include_terminal
            )
        elif args.command == "events":
            result = room.events(after=args.after, limit=args.limit)
        elif args.command == "broadcast":
            result = room.broadcast(
                actor=args.actor,
                message=args.message,
                level=args.level,
                lease_id=args.lease_id,
                token=args.token,
            )
        else:  # pragma: no cover
            parser.error(f"unsupported command: {args.command}")
            return EXIT_USAGE
        _emit(result, pretty=args.pretty)
        return EXIT_OK
    except RoomError as error:
        _emit_failure(
            code=error.code,
            message=str(error),
            details=error.details,
            pretty=pretty,
        )
        return error.exit_code
    except sqlite3.Error:
        _emit_failure(
            code="database_error",
            message="coordination room database operation failed",
            pretty=pretty,
        )
        return EXIT_RUNTIME
    except OSError:
        _emit_failure(
            code="filesystem_error",
            message="coordination room filesystem operation failed",
            pretty=pretty,
        )
        return EXIT_RUNTIME
    except ValueError:
        _emit_failure(
            code="setup_error",
            message="coordination room setup failed",
            pretty=pretty,
        )
        return EXIT_RUNTIME
    except Exception:
        _emit_failure(
            code="internal_error",
            message="unexpected coordination room failure",
            pretty=pretty,
        )
        return EXIT_RUNTIME


if __name__ == "__main__":
    raise SystemExit(main())
