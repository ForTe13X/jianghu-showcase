# ADR-0023 — Hold ordinary world actions during a pending RT spar

Decision: 2026-10-09, scoped to the B05 host recovery seam under [ADR-0020](0020-realtime-default-and-legacy-boundary.md), [ADR-0021](0021-rt-pending-checkpoint-lineage.md), and [ADR-0022](0022-rt-sparring-terminal-settlement.md).

## Context

A schema-3 pending RT checkpoint and a loadable historical schema-2 pending record freeze a world image. Until a mounted recovery route exists, ordinary Menu, Town, World and encounter handlers can otherwise overwrite or advance that image while the RT attempt remains active. A cold Menu starts with no live `_state`, so an in-memory check alone cannot protect New Game from replacing the saved pending slot.

## Decision

Main treats any nonempty active RT record as a hold on ordinary world navigation and mutations, including direct stale-screen handler calls. It checks the current saved slot before a cold New Game draws a seed or writes, loads a pending save into memory on Continue or World request but stays on the Menu, and refuses non-Menu `goto` while pending. The Menu projects a distinct pending notice with Quit as its sole visible action. Rejections do not advance world state, named RNG cursors, attempt sequence or the saved bytes.

Main's internal read-only pending context, replay-verified checkpoint sink and terminal settlement remain available to an authorized detached or future mounted RT session. A schema-2 record remains loadable but cannot mount or settle under the schema-3 lineage rules. Once a verified terminal transaction clears the active record, ordinary navigation can resume from the committed world and receipt. The Menu hold is an interim recovery presentation; it does not claim a player-facing resume flow.

## Scope and limits

This changes the skeleton host's ordinary action gate and Menu presentation, plus their tests and status. It does not change the RT reducer, save envelope, legacy automatic battle reports, or `standalone/`. The existing B01 world start stays disabled while the owner-held source geometry and approved duel setup are unresolved. The hold covers one Main instance, including its cold saved-slot check. A second Main retaining stale ordinary state can still use legacy unconditional `SaveManager.save` to overwrite a pending slot; the writer lock serializes writes but does not provide a freshness check for those writers. Concurrent Main instances and that check-to-write race require a separate compare-and-save migration before live pending entry.
