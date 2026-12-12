# ADR-0031: opt-in H0/H1 stairs and straight-shot height

Status: Accepted for the detached M2 indoor prototype, 2026-10-13.

## Why

The owner's indoor encounter request and mobility GDD require terrain to change actual routes and attacks while preserving controller-first realtime ACT. M1 already supplies shared terrain walking time. M2 adds a raised side gallery reached through two ordinary stair openings. The [whole-screen concept](E:/Jianghu/design_review/indoor_height_20261013/README.md) was inspected before implementation; production pieces are authored independently.

## Decision

Ruleset schema 10 adds explicit `movement_policy=terrain_stairs_v1`. Scenario schema 13 is required with that policy and carries dense `elevation.height_rows`, dense absolute `blocker_top_rows`, and explicitly directed `stair_links` with `from`, `to`, and nonnegative `extra_ticks`. Each x/y has one standing surface, H0 or H1. Blocked cells have an authored solid top above their floor. There are no overlapping floors, implicit reverse links or inferred stairs from pixels.

The independent `escort_height_v1` bundle raises open side-room cells x10–12/y1–8 to H1. Four paired edges at `[9,y]↔[10,y]`, y2,3,6,7, form two double-width stair openings. Upward extra 8 and downward extra 4 are provisional values. Both endpoints are stone, so normal-speed steps take 24 ticks up and 20 down. The other height boundaries remain blocked by authored walls. Actor movement rate remains distinct from action speed.

`RtGridRules.can_walk_edge` is the shared legality gate for manual commands, retained intents, reachability and pathfinding. Same-height cardinal edges need no stair; crossing one height level requires the exact directed link. The existing `walk_ticks` API computes a single integer ceiling, including the extra cost before rate scaling:

```
max(minimum_walk_ticks,
    ceil((base_ticks * (cost_bp(A) + cost_bp(B)) + 20000 * extra_ticks)
         * 10000 / (20000 * move_rate_bp)))
```

The reducer locks the accepted duration. Source occupancy and destination reservation remain until finish; a rendered sprite between levels does not move canonical occupancy to a midpoint. Cancellation retains the existing ownership rules.

## Contact and straight shots

Height is part of combat geometry, not only navigation. `RtSpatialHitQuery` is the shared pure query for attack eligibility and projectile contacts. Basic melee requires a same-height cardinal contact with no intervening blocked or differently raised cell. Skill schema 6 adds explicit `step_contact`; only a declared adjacent stair-contact skill can cross one height edge. No current experimental card receives that exception implicitly.

One height level is 128 integer subunits. A shot's muzzle is floor+96; a target's body occupies floor+8 through floor+112. Solid walls use their explicit absolute tops, and an open H1 platform is solid below 128. Each cardinal projectile step checks both closed half-cell volumes with exact rational arithmetic. The earliest wall/platform/body entry wins; an obstruction wins an exact tie. Horizontal shots remain cardinal. Height does not add range, damage or an independent hit-roll stream.

At an accepted ranged start, the action pins target floor+96 and the target's Manhattan distance; its existing horizontal facing stays locked. At release, origin and muzzle use the shooter's then-current canonical cell/height. The line slope is `(pinned_aim_z - release_z) / pinned_aim_distance`. Movement during windup remains allowed. This pins height and distance, not a guaranteed Cartesian impact point if the shooter moves. Released shots do not track a later-moving target.

Manual input can commit a straight shot into a wall, which then expires at the obstruction. Automatic policy uses the same clear-shot query and seeks a legal firing cell. Contact geometry filters before the existing accuracy roll. Existing card costs, recovery, guard and deterministic hit rules still apply.

The height observation alone projects its own cooldown ledger. The new policy checks readiness through the action rule's public read-only cooldown query and falls back to legal basic contact/movement when the head card cools. This prevents repeated rejected card attempts from blocking future actor action windows; old/M1 policy branches and observation keys remain unchanged.

## Compatibility and authority

The factory adds opt-in `board.elevation` and action fields `action_step_contact`, `action_aim_z`, and `action_aim_distance`; observation schema 11 exposes the elevation board. Initial actors and actual reinforcements use the same explicit initialization. New content IDs/hashes pin this meaning.

Height projectiles use 24 fields: the complete existing 19-field form followed by `height_line_v1|z0|signed_dz|aim_distance|travelled`. The shared decoder requires this form on a height board and rejects it on older boards. Old 13–19-field branches keep their existing interpretation. Session restore, impact/readout and board projection consume the same decoder rather than silently dropping the new suffix.

Checkpoint envelope/state schema 1 and existing RNG stream/serialization protocols remain unchanged; their full-state and content-pin mechanisms already include the new opt-in fields. No checkpoint can silently change content interpretation. Reducer-owned state remains authoritative. Presentation elevation, focus, cutaway and profiling clocks do not decide contact or arrival.

## Verification and limits

Require loader bounds and malformed geometry rejection, both stairs and no bypass, exact costs/locked duration, occupancy and cancellation, actual reinforcement rate, checkpoint/replay, same-height and cross-height contact, rational wall/platform/body boundaries, viable automatic firing positions, old-format compatibility and native 640/1280 presentation evidence. Report synthetic input, unit checks and human playtests separately.

This is detached M2 geometry and combat, without jumping/lightness, dynamic doors, height damage/range bonuses, world start/save/rewards/settlement or D01 source-map replacement. B01 production Start/Resume remains held for its human feel/balance playtest. Native recordings do not certify controller feel or performance.
