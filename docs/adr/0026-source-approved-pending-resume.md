# ADR-0026 — Source-approved pending sparring Resume

Decision: 2026-10-10, scoped to the player-facing recovery gate for an already saved realtime sparring attempt. This extends [ADR-0023](0023-rt-pending-world-hold.md) and [ADR-0025](0025-mounted-pending-sparring-return.md).

## Context

A schema-3 active record proves that Main constructed a factory opening and accepted reducer-verified checkpoint lineage. It does not prove that the frozen scenario came from approved Qinghe world content. The existing C01-backed schema-3 test record can mount internally, while B01's narrow-alley cell portals, inner walls and production setup remain unapproved. Showing Resume for either record would present synthetic or experimental content as the live world duel.

## Decision

`WorldSparringRecoveryEligibility` owns a code-defined approved-source descriptor. It compares the descriptor with the saved world and exact active-attempt context, encounter, participant, revision, mapping, setup, ruleset, content, scenario and return pins. A valid schema-3 shape is necessary but insufficient. The current code-defined descriptor is empty, so every existing pending record remains on the Menu with Quit only. Historical schema-2 records also remain held.

The Menu receives only Main's transient eligibility boolean and emits an intent with no save or battle data. On a future eligible Resume press, Main rereads the latest saved slot, repeats source eligibility, and calls its existing latest-save and content-checked mount path. The mounted session's checkpoint, Exit and exactly-once settlement authority stay with Main and the owning reducers. No new save key, migration, RNG stream or battle allocation is introduced.

Registering a production descriptor requires authoritative alley-cell geometry and an approved source-backed B01 setup. It must be derived independently of the active record it checks, pinned to admitted content and covered by cold recovery and stale-save tests. The B01 world Start signal remains disabled until that separate source-admission work is complete.

## Scope and limits

This change establishes an explicit admission seam and guarded UI wiring. It does not make any current saved attempt player-resumable, authorize C01 training content for world play, or open a B01 production duel. The existing internal synthetic mount remains useful for recovery integration tests, with its provenance stated in test and capture reports.
