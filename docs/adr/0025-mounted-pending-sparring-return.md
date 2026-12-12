# ADR-0025 — Mount and return a saved realtime sparring attempt

Decision: 2026-10-09, scoped to internal recovery of a Main-owned schema-3 pending attempt after [ADR-0021](0021-rt-pending-checkpoint-lineage.md), [ADR-0022](0022-rt-sparring-terminal-settlement.md), [ADR-0023](0023-rt-pending-world-hold.md), and [ADR-0024](0024-ordinary-main-compare-and-save.md).

## Context

Main could reconstruct a saved pending entry and settle a terminal checkpoint, but it did not own a mounted session or its Exit callback. The public RT session may submit its first checkpoint while entering the tree. Its Exit signal carries no identity, and the durable world receipt has a different result shape from the lab session's demo receipt. Cold recovery therefore needs an explicit scene lifetime and trusted return path.

## Decision

`SkeletonMain._mount_saved_rt_sparring()` is an internal recovery entry for an existing, latest-matching schema-3 save. It neither allocates an attempt nor listens to the world rival's disabled start signal. Main adopts a compatible cold save, builds its existing pinned context, configures the public `RtBattleSession` before `add_child`, and installs a callback guard with a local mount generation, exact session instance, battle ID, and attempt sequence. The existing Main checkpoint sink still replays and compare-and-saves every new checkpoint. Content or restore failure leaves the saved attempt and holding Menu intact. Once the session is ready, it replaces the Menu as a separate Control; `current_screen_id()` reports `rt_pending`, and `current_screen()` is null.

While mounted, direct `goto` calls, including Menu, and stale Continue or Quit handlers are refused so they cannot discard an unsaved session segment. Exit first requires a successful session checkpoint. Main then inspects its own saved active checkpoint. A nonterminal Exit unmounts to the pending Quit-only Menu. A drained terminal Exit calls Main's existing terminal writer; failed or stale saves keep the session visible with a host retry diagnostic. After a successful world and receipt commit, Main checks the ledger identity and saved WORLD/tile return context, rebuilds cold named RNG cursors without a draw, and returns to World with a one-shot read-only projection of the committed receipt. A failed World route or receipt view falls back to Menu with the ledger intact. Main invalidates and disconnects the prior generation before removing the session, so queued old callbacks cannot write or route a later mount.

## Scope and limits

The Menu still exposes only Quit; this is an internal mount seam exercised with synthetic C01-backed pending saves. There is no player-facing Resume or production B01 start. Schema-2 records stay readable and held but cannot mount. Exactly-once persistence belongs to the world receipt transaction; the one-shot panel does not promise exactly-once viewing across a crash. No rewards, injuries, legacy report rewrite, world seed change or new RNG stream are introduced. B01 world entry remains held for approved source setup and authoritative narrow-alley portal endpoints and inner walls.
