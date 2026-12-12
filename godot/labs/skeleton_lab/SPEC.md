# World host — scope

The existing skeleton project provides world traversal, local interactions, inventory/build views, legacy battle routing and save/transaction integration. Preserve that playable path while realtime combat is integrated deliberately.

Read [CONTRACT.md](CONTRACT.md) for its boundaries and [game/STATUS.md](../../game/STATUS.md) for current work. The default-launch design is [ADR-0020](../../../docs/adr/0020-realtime-default-and-legacy-boundary.md); a test of the explicit legacy Main does not redefine the project startup setting.

Old W0/W1 “ugly and empty” milestones, no-battle-art instructions, one-local-map limits and report-only player-control restrictions are historical scope. They do not govern the new combat or all future world content.
Current code consumers, state identity, legitimate action reachability and save safety still need regression tests. A new visual scene is not proof of a new gameplay capability.

The earlier SPEC is preserved in [Git history](../../../docs/ARCHIVED_PLANNING.md). Do not replay its completed task list or treat its historical test totals as current results.
