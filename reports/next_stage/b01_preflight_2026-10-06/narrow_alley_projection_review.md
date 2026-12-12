# B01 topology projection review — Qinghe narrow alley

Status: **blocked experiment candidate**. The candidate file and focused test do not alter the source arena, runtime bundle, or battle route.

## Source facts

`godot/labs/combat_lab/data/arenas/narrow_alley.json` is schema v1. Its zones are `exit_far` (neutral, 1×1), `player_stand` (player, 1×3), and `alley_entrance` (enemy, 1×3). The graph has `exit_far ↔ player_stand ↔ alley_entrance`. It declares no origins or cell-level portal endpoints.

The actual `encounter.qinghe.duel_rival` starts Chen Yu in `exit_far` at local cell `[0,0]` and the rival in `alley_entrance` at `[0,1]`. The source graph distance is two zone edges. The map can preserve these extents and start cells on a 3×3 RT board, but the source does not determine whether the three adjacent cells along the stand/alley seam are all open or only one is a portal.

## Projection candidate A — open every implied cell contact

The diagram assigns `exit_far` origin `[0,1]`, `player_stand` origin `[1,0]`, and `alley_entrance` origin `[2,0]`. This preserves all three source zone dimensions and maps the authored `exit_zone` to the RT escape marker. Chen Yu maps to RT cell `[0,1]`; the rival maps to `[2,1]`; their Manhattan distance is two, matching the source graph's two-edge separation. All three adjacent cell pairs across the player/rival zone seam remain walkable because the source v1 graph says those zones touch but does not declare a narrower portal.

Candidate A fits the current RT grid's cell-adjacency rules and passes a source-footprint/start-cell audit plus reducer movement to contact. It makes no claim that the source authored a center-only gate. The map remains experiment-only until reviewed against attack reach, escape semantics, and viewport readability.

## Projection candidate B — one-cell center throat

Candidate B uses the same 3×3 board, source zone rectangles, participant cells, and two-cell start distance. It blocks `player_stand`'s top and bottom cells so that the stand/alley boundary has one traversable center contact. The existing terrain wall rule can express it without a new kernel field, but the two walls are a candidate assumption: the source arena does not author them.

The side-by-side options expose the trade-off. Candidate A has three approach contacts; candidate B has one while keeping the duel's two-step approach. Neither has source evidence for its seam width. The separate `qinghe_spatial_lane` v2 topology authors a portal pair, but belongs to another encounter and cannot authorize replacing the live rival's `narrow_alley` topology.

## Experiment status

Both maps remain detached candidates:

- Candidate A: `godot/game/battle/data/rt_world_sparring_topology_candidate_v1.json`
- Candidate B: `godot/game/battle/data/rt_world_sparring_topology_candidate_b_v1.json`

Both preserve the source participants and are checked against the current schema-v3 scenario loader and reducer movement in focused GUT cases. Candidate B also asserts that the wall cells leave only one walkable seam contact and that no alternate route reaches the rival around those walls. The complete `test_world_sparring_skill_candidates.gd` focus passed on Godot 4.6.2: 12/12 tests, 2,245 assertions. Candidate B starts a prepared card into windup at the seam and confirms HP is unchanged; it stops before hit resolution. Neither clears `unmapped_world_topology`, enters `RtContentLoader`, authorizes B02, or constitutes production art/gameplay.

![Source zones and candidate seam projections](narrow_alley_projection_review.svg)
