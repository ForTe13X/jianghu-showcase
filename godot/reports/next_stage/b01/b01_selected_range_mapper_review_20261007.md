# B01 selected-range mapper review

Date: 2026-10-07
Project root: `godot/`
Head before this note: `c9fc26d` (`Compare B01 builds on shared contact setup`)

## Change

The owner selected RT board-cell range for B01, while the legacy spatial action gate restricts attacks that cross more than one connected zone edge. The mapper already pins the selected range policy, but its player blocker text still called source reach unresolved. Player and rival blockers now share one detail string: numeric range uses the selected RT cell-distance policy and intentionally drops the legacy cross-zone restriction; action shape, contact semantics, full world-profile review and timing remain unresolved or unvalidated.

This wording does not clear the mapper or enable world battle entry. It describes the current candidate boundary accurately.

## Verification

Godot 4.6.2-stable.official.71f334935 and GUT 9.6.0, run sequentially from the `godot/` project root:

| Focused script | Result |
|---|---:|
| `test_world_sparring_mapper.gd` | 14/14, 380 assertions |
| `test_world_sparring_deck_candidates.gd` | 2/2, 159 assertions |
| `test_world_sparring_skill_candidates.gd` | 18/18, 2,536 assertions |
| `test_world_sparring_duel_playtest.gd` | 8/8, 676 assertions |

Combined: 42/42 tests and 3,751 assertions. These are focused GUT runs, not a full-suite result.

## Capture attempt and limits

Godot MCP launched `b01_world_sparring_duel_baseline_hold_playtest.tscn`, but its runtime scene-tree request timed out after five seconds. The editor error query returned zero errors; the scene was stopped. No fresh paired viewport screenshots were produced. The existing B01 screenshots and narrated walkthrough remain evidence from their pinned capture run; their source checks are historical, not a claim that they match this later mapper-text change.

No human timing or balance playtest was run. The candidate action timings and poise remain unvalidated. The source encounter still has no cell portal endpoints or passage width, so both alley projections remain provisional and world battle entry remains closed.
