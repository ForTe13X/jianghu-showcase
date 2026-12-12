# combat_lab — legacy compatibility contract

**Scope: the existing automatic battle engine and its report consumers.** New realtime work uses [combat_rt_lab/CONTRACT.md](../combat_rt_lab/CONTRACT.md) under [ADR-0020](../../../docs/adr/0020-realtime-default-and-legacy-boundary.md).

## Entry points that remain supported

```text
BattleSim.resolve(setup, seed, commands = []) -> Dictionary report
BattleSim.resolve_with(setup, seed, commands, libs, arena) -> Dictionary report
BattleSim.resolve_probe(setup, seed, commands, libs, arena) -> {report, rng_cursor}
CbtBuildPreview.project(loadout_id, libs) -> Dictionary | null
CbtDefeatAnalysis.project(report) -> Array | null
```

Use the actual signatures/loaders in this module when editing a caller. `commands` in the legacy engine must not be assumed to implement arbitrary realtime control.
The report schema, spatial payload, setup schema and outcome version are distinct; do not describe them all as a single global schema version. The constants/loaders and retained field definitions identify each supported version.

## Compatibility obligations

- Keep the legacy resolver, its integer arithmetic, named battle RNG and reducer-backed updates consistent for supported content and input. Preserve RNG cursors losslessly when crossing serialization boundaries.
- Existing report playback is read-only. Its view cannot recompute paths/hits or settle rewards/crimes again. Legacy outcome consumers must continue dispatching the supported format explicitly.
- Preserve the actual decision and damage-stage order in `ActionExecutor` and `BattleSim.RESOLVE_STAGES`; do not transplant realtime timing, spatial-hit or card semantics into this engine implicitly.
- Preserve real setup, world identity and once-only settlement in callers. Equipment augmentation and display DTOs are projections, not persistent base-stat mutations.
- A change to an exposed schema/API must update its callers, compatibility handling and relevant tests in the same bounded change. This is not a permanent ban on evolution.

`TacticalMapSpec` schema 2 permits an authored `costly` cell at a portal endpoint: it remains traversable and its destination movement cost applies. A `blocked` portal endpoint is invalid, and no two obstacles may own the same cell. Deployment positions and obstacle use cells still cannot overlap any obstacle cell. The separate `topology.arena.narrow_alley_rt_v2` definition records the approved B01 cell geometry; the existing `topology.arena.narrow_alley` schema-1 carrier remains the legacy automatic-battle source, so realtime callers must select the new ID explicitly. D01 likewise has a separate `topology.arena.standoff_rt_v2` with one center portal and two blocked grave-marker cells. Its existing `topology.arena.standoff` schema-1 carrier and Mass Grave encounter remain unchanged for legacy assembly. The authored D01 v2 deployment bands are arena metadata; the legacy source encounter's interior wave-zero starts are projected by the detached D01 adapter, not rebound to the v2 legacy assembler.

## Detailed reference, not a global work order

The full pre-cleanup contract is retained byte-for-byte in [LEGACY_CONTRACT_REFERENCE.md](LEGACY_CONTRACT_REFERENCE.md). Consult its relevant schema, DTO, report and content sections when touching a corresponding legacy path. It is not required reading for realtime presentation work.
Dated T1/T2/DP2 schedules, old aggregate counts and project-wide freezes in that reference are historical. Do not treat them as current implementation status, new task authorization or realtime acceptance criteria.
Legacy test targets remain in executable tests; this documentation cleanup does not delete them or claim they passed. Current task and evidence: [game/STATUS.md](../../game/STATUS.md).
