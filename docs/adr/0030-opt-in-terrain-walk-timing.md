# ADR-0030: opt-in terrain walking time for the detached M1 room

Status: Accepted for the detached M1 prototype, 2026-10-12.

## Why

The owner requested richer playable terrain while retaining controller-first realtime ACT and maintained POC presentation. The mobility GDD's M1 asks for a stone/mud timing contrast with one rule shared by pathfinding, preview and actual arrival. Existing `traversal_costs` rank paths but do not change a committed move's duration. The whole-screen [M1 reference](E:/Jianghu/design_review/indoor_walk_cost_20261012/README.md) precedes implementation; its decorative objects do not author collision.

## Decision

Ruleset schema 9 explicitly selects `movement_policy=fixed` or `terrain_average_v1` and `minimum_walk_ticks`. Scenario schema 12 adds integer `walk_costs_bp` entries to tile metadata and requires explicit actor `move_rate_bp` for the opt-in policy, including reinforcements. These are distinct from attack/action speed and the older destination-only navigation weights. Unlisted open terrain costs 10000 basis points. The authored minimum is positive only for the opt-in policy. Loaders reject unsupported policy/schema combinations and unsafe duration bounds.

For a cardinal legal edge A→B, `RtGridRules.walk_ticks` computes one integer ceiling:

```
max(minimum_walk_ticks,
    ceil(base_ticks * (cost_bp(A) + cost_bp(B)) * 10000
         / (20000 * move_rate_bp)))
```

The reducer locks that duration when accepting a step. Pathfinder sums the same edge durations using the actor's rate; preview uses that helper. Rate changes do not retime an accepted segment. Existing end-of-step occupancy, destination reservation and cancellation remain in force. There is no midpoint occupancy model in M1.

The independent `escort_walk_cost_v1` bundle reuses the approved accounts-hall geometry and production art. Base 20, minimum 4, stone 8000, timber 10000, mud 18000 and normal/fast rates 10000/15000 are provisional comparison values. Ordinary same-surface steps are 16/20/36 ticks; stone↔mud is 26. Separate stationary-opponent measurement scenarios distinguish uncontested walking from the NPC encounter. They are synthetic fixtures and confer no world rewards.

## Compatibility and authority

Old schema serialization, content bytes, fixed-duration behavior and RNG protocols remain unchanged. The opt-in factory adds `board.movement_timing`; its actors carry the validated rate. Observation schema 10 exposes those facts. Checkpoint envelope/state schema 1 remains unchanged: existing full-state serialization already includes board, actor and accepted-segment data. New ruleset/scenario IDs and content hashes pin the new interpretation; a checkpoint cannot silently move between bundles. Policy version remains `rt_policy_v1`, with the new branch gated by explicit content, as with the existing navigation opt-in.

The reducer remains the sole live movement writer. Input repeats and rendering are proposals/projections. Neither profiling clocks nor preview change outcomes. This does not enable height, lightness, jumps, dynamic doors, world settlement, D01 farm integration or the B01 human-playtest hold.

## Verification

Require exact arithmetic/path totals, accepted-segment lock, reservations/cancellation, checkpoint/replay, observation shape, fail-closed loaders and an old-hall golden hash. Native Godot comparison evidence must distinguish pure edge costs from input delivery or policy waiting. Synthetic device events do not certify human controller feel or performance. Record actual results in current status and the E: evidence packet.
