# B01 candidate deck mapping regression — 2026-10-08

The detached deck mapper now checks the candidate deck against the selected source loadout at three additional boundaries:

- Every single-target card must declare the target policy derived from its source slot. Area cards use the candidate skill's area shape and must omit a per-card target policy.
- The policy multiset for each candidate skill must match its source slots and the selected two-copy frequency. Ambiguous repeated slots are rejected.
- The candidate deck's opening card must use the candidate skill from source slot zero.

Invalid or missing mappings return an empty candidate preview, leaving the existing `unmapped_rt_deck` production gate in place. The candidate deck catalog remains outside `RtContentLoader`; this change does not authorize world battle entry.

## Verification

Godot 4.6.2, through the connected Godot MCP runtime, ran [the focused GUT scene](test_runner.tscn) against `res://tests/unit/test_world_sparring_mapper.gd`.

**PASS:** 26 tests, 867 assertions, 0 failures, 0 pending. Godot MCP script compilation also passed for the mapper, mapper tests and this runner.

The regressions cover a changed selector, a missing selector and a shifted opening core. Existing source-build checks still accept the baseline, control, conditional one-shot, breakout-focus and rival candidate decks, while preserving the production-deck blocker. The Jin'gang participant test asserts against the read-only preview/reasons shape returned by `_inspect_source_opponent`; duel entry status belongs to `inspect_duel`.

**NOT_RUN:** Full GUT suite, human-input playtest, and visual capture. This mapper-only change does not alter runtime gameplay presentation.

**LIMITS:** These checks validate candidate provenance and deck construction only. Target ranking still differs between source zones and RT cells, and authoritative source portals and inner walls remain unavailable. B01 world entry and B02 stay closed.
