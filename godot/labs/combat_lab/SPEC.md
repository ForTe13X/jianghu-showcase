# Legacy automatic combat — scope

This module continues serving existing automatic world encounters, batch simulations and historical report playback. Its behavior is maintained for compatibility; it is not the default design for new combat.

Read [CONTRACT.md](CONTRACT.md) for current supported boundaries, [battle_sim.gd](battle_sim.gd) for implementation, and affected tests for regression coverage.
New realtime experience and development use [the current design](../../../docs/design/COMBAT_DESIGN.md) and [combat_rt_lab](../combat_rt_lab/CONTRACT.md).

Old T1/T2/T3 schedules, prototype quotas and statistical targets are not project-wide constraints. This does not silently relax any executable legacy assertion: change an intended behavior and its evidence together when required.
The full earlier SPEC is recoverable via [the pre-cleanup index](../../../docs/ARCHIVED_PLANNING.md); do not restart its completed work.
