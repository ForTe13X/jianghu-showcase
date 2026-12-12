# ADR-0020 — Realtime martial combat is the default direction

Decision: accepted by the owner on 2026-10-04 (America/Los_Angeles).
Implementation/evidence: [game/STATUS.md](../../godot/game/STATUS.md); acceptance is not inferred from this decision.

## Decision

Default combat design is realtime grid combat, ordered martial techniques, readable counter/recovery, optional manual/assist/auto over the same rules, and multi-actor encounters. Assistance is neither a reward penalty nor a compulsory burst state.
Use a one-page experience explanation as the design entry, and detailed contracts for precision. Existing RT-18 work is reused, not rebuilt from an old plan.

`godot/project.godot` selects `game/launch/jianghu_start.tscn`. Its primary choice opens a thin inherited Causeway scene. It also exposes `labs/skeleton_lab/main.tscn` for the legacy world and saves. The demo wrapper changes return routing, not combat rules or world settlement.
`standalone/` remains an independent published snapshot, not an automatically maintained second root.

## Supersession and retained guarantees

ADR-0005's automatic-only player-expression rule and ADR-0016's prohibition of realtime battle input no longer constrain new combat. Their existing report and world consumers retain their compatibility contracts until deliberately migrated.
The old “only skeleton may contain Nodes/scenes”, fixed map/build ceilings, calendar freezes and task-count rituals are not current engineering policy. Root [AGENTS.md](../../AGENTS.md) and scoped module contracts replace those active instructions.
This does not remove legacy APIs, change schemas, waive checks, alter asset rights, or reinterpret historical evidence as current acceptance. Canonical state, deterministic rules/RNG, explicit identity and read-only presentation remain protected.

The owner-approved cleanup removes superseded policy and execution transcripts from daily entry points. Full historical records remain in Git, and detailed legacy field references remain available through [the archive index](../ARCHIVED_PLANNING.md). Old local rules cannot silently override this scoped decision.

## Integration and acceptance

Entry promotion is not world integration. Before replacing a real encounter, define its actual setup, interrupted-battle recovery, supported save identity and once-only outcome commit. First connect a non-criminal voluntary sparring consumer, not resident violence or every world encounter at once.
No demo rewards are granted to a world character. Legacy Continue, missing-resource errors, modal/input handling and actual exit/retry need tests appropriate to the changed path; commands live in [RUN_TESTS.md](../../RUN_TESTS.md).

## Rollback

Revert a bounded faulty implementation without discarding the accepted direction. Keep user saves, legacy report support and the standalone snapshot intact. The launch candidate is not automatically merged by this ADR or by a documentation cleanup.
