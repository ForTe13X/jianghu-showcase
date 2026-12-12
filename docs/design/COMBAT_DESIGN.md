# Combat design entry — realtime default

Start with [the one-page experience](COMBAT_DEFAULT_ONE_PAGE.md), then [ADR-0020](../adr/0020-realtime-default-and-legacy-boundary.md) and the [implemented RT contract](../../godot/labs/combat_rt_lab/CONTRACT.md).

## Current design direction

Prepare a martial build and an ordered technique queue; move and read attacks in realtime; exploit counter/recovery windows; use assistance without reward penalties; preserve meaningful multi-actor pressure and withdrawal.
The view explains choices and shows events. The kernel owns time, position, card commitment, hit/control and outcome facts. Auto/assist/manual are command sources, not separate reward models.

Do not freeze prototype numbers, party size or draft cadence merely because they appeared in the earlier GDD. Change them through a bounded experience experiment with the affected rules and tests.
The current Causeway implementation is reusable work, not proof that every design goal or world integration already exists. Progress is recorded in [game/STATUS.md](../../godot/game/STATUS.md).

## Legacy branch

Existing world encounters still depend on [combat_lab/CONTRACT.md](../../godot/labs/combat_lab/CONTRACT.md). Its automatic-report semantics protect those consumers only.
The full earlier design is preserved unchanged in [COMBAT_DESIGN_LEGACY_REFERENCE.md](COMBAT_DESIGN_LEGACY_REFERENCE.md). Its automatic-only control, early lab schedule and quantitative experiment gates do not govern new realtime combat. Field-level legacy compatibility still matters when editing a legacy consumer.
