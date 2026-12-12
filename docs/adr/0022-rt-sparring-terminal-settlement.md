# ADR-0022 — Main commits a verified RT sparring terminal once

Decision: engineering authority boundary on 2026-10-09 under the owner's B05 sparring settlement policy and [ADR-0020](0020-realtime-default-and-legacy-boundary.md). [ADR-0021](0021-rt-pending-checkpoint-lineage.md) supplies the pending checkpoint provenance. This record does not enable world entry or an exit signal handler.

## Context

`WorldSparringSettlementCandidate.plan` can project a terminal checkpoint and build a reducer candidate, but its result is read-only inspection data. A caller-provided outcome or a merely self-hashed terminal cannot authorize persistent HP, Qi, battle count or a receipt. Main already owns the latest saved pending checkpoint and verifies each submitted segment against its last committed base.

## Decision

Main alone may settle a detached pending spar when the expected battle ID and attempt sequence match a schema-3 active record, its frozen world revision is unchanged, and a fresh content-backed projection of Main's saved checkpoint proves a drained, supported terminal. Main does not accept a caller outcome, receipt or candidate. It recomputes the settlement plan, validates its pre-state and receipt identity, and compare-and-saves the reducer candidate before promoting its world image. The candidate writes the exact terminal HP and current Qi within their durable caps, increments `battles_fought` once, preserves legacy `next_seed` and named RNG cursors, clears the active record and inserts one receipt in the same image. It grants no loot, crime, death, new injury or reward.

For a repeated exact battle ID and attempt sequence, Main returns the existing receipt only after a locked no-write comparison with the latest save. This may happen after another battle has begun; the newer active attempt is untouched. A failed or stale write does not promote Main's memory, advance its RNG, or publish a receipt; the caller can inspect the latest save and retry the still-pending attempt when applicable. Schema-2 historical pending records remain loadable but ineligible for this settlement path.

The durable active record stores only the latest checkpoint. Settlement freshly restores and validates that checkpoint; it relies on the segment replay performed by Main when the checkpoint was written. It cannot replay the historical segment again after a cold load without a separate persistence change.

## 2026-10-10 clarification: expected outcome identity

The internal settlement call also requires an `expected_outcome_hash` comparison token. The mounted host derives it from a read-only projection of its saved drained checkpoint. On a first submission, Main compares the token with the outcome hash it independently recomputes from that saved checkpoint before writing. On a duplicate, Main compares it with the durable receipt's outcome hash before acknowledging the existing receipt. A mismatch fails without a world, RNG, receipt or save-slot change. The token grants no outcome authority: Main still accepts no caller outcome, receipt, candidate state or battle-local mutation. This makes a conflicting second terminal claim explicit while retaining the original saved-checkpoint authority boundary.

## Scope and consumers

This supersedes the preview-only absence of a Main writer for B05 terminal sparring outcomes. It changes Main's internal settlement API, the skeleton contract, status and integration tests. It does not change the save envelope, receipt schema, RT kernel, legacy automatic battle/report consumers or `standalone/`.

The B01 world start signal remains disabled while authoritative alley portal endpoints, inner walls and an approved source setup are unresolved. There is no Main-bound RT session or exit handler yet. An ordinary nonterminal Exit must keep its pending attempt; a future handler must inspect Main's saved checkpoint before calling settlement. Cold pending world-action gating and session binding remain separate work.
