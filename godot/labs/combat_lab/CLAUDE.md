# combat_lab — local legacy instructions

Follow [root AGENTS.md](../../../AGENTS.md). This file applies only to the legacy automatic engine, not to `combat_rt_lab` or every scene in the project.

Read [CONTRACT.md](CONTRACT.md) and the relevant current caller/test. Preserve existing resolver/report compatibility, `ActionExecutor` decision order, `BattleSim.RESOLVE_STAGES`, integer arithmetic and RNG consumption. Use the retained detailed reference only for the fields being changed.

No default renderer here may recalculate combat facts. A future presentation subdirectory is not prohibited by its lab name; simulation remains independent of Node/SceneTree/physics.

Cross-module fixes are allowed when the task names their scope and caller/callee ownership. Update the affected contracts and checks together rather than using the old “only this directory” rule to block an integration fix.
Do not copy legacy fixed win-rate gates, old content caps or T-series schedules into realtime development. Existing tests are not waived by this cleanup.
