# ADR-0014 — Coordination Room Control Plane

- Status: Accepted
- Date: 2026-08-27
- Scope: Codex/session coordination only; no product runtime authority

## Context

Jianghu already coordinates parallel work through explicit roles, isolated worktrees, disjoint path leases,
serialized scarce resources, and one Git Integration Owner. Those rules currently live in prompts and handoff
packets. They are not atomically queryable, and a second session can repeat a natural-language claim without
receiving a machine-level conflict.

The risk is not a missing merge algorithm. The repository deliberately avoids concurrent same-file writers.
The missing layer is a small state-management room that makes ownership and scarce-resource occupancy explicit.

## Decision

Add `tools/coordination_room.py`, a standard-library CLI backed by one SQLite database under the Git common
directory (`<git-common-dir>/codex/coordination_room.sqlite3`). Every worktree therefore sees the same room,
while live coordination state never enters commits.

One lease atomically claims a complete resource bundle. A conflicting bundle is rejected in full. Leases carry
one owner, one role, one objective, optional exact baseline/Git metadata, a TTL, and a session status. Renewal,
release, expiry, coordinator revocation, status changes, rejected claims, and broadcasts share one transactional,
append-only event sequence.

Repo paths use ancestor/descendant exclusion. Other resource kinds use exact exclusion. The initial registry
covers paths/contracts, branches/worktrees/PRs/refs, Git integration, framebuffer/capture/recorder/audio/TTS,
Godot import cache/full GUT, and production save/profile.

## Consequences

- Agents can query current ownership instead of reconstructing it from chat.
- Duplicate roles/objectives for one owner and overlapping resource bundles fail closed.
- TTL and explicit revocation provide a recoverable exclusive-lease transfer path.
- SQLite supplies atomic transactions and cross-process serialization without a service or third-party package.
- Tokens authorize ordinary renew/release/status operations; coordinator revocation remains an explicit audited
  administrative operation, not a security boundary.

## Non-decisions

- No CRDT or concurrent same-file editing.
- No automatic worktree creation, Git staging, push, PR mutation, merge, or successor dispatch.
- No product GameState, reducer, RNG, contract, evidence, canon, or Human Acceptance authority.
- No claim that this local cooperative control plane is safe against a malicious process with filesystem access.

Those boundaries preserve the existing coordinator/integrator model. The room mechanizes its leases; it does not
replace product authority or human judgment.
