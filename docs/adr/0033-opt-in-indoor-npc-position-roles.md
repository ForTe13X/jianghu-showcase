# ADR-0033 — Opt-in indoor NPC position roles

Status: Implemented candidate; engine regression and native replay comparisons passed. Human feel and route balance remain open.

## Why

The M3 archer can leave its gallery and collapse into central melee. Larger geometry alone does not sustain positioning choices. The owner requests controller-first realtime ACT, readable Jianghu art/UI and useful terrain/lightness routes. A gatekeeper and a ranged post should create distinct threats using the existing kernel.

## Decision

Scenario schema15 units may optionally author npc_role_profile, with exact keys {policy, allowed_cells, home_cell, min_range, preferred_range}. Closed policies are gatekeeper_v1 and ranged_post_v1. Regions contain unique passable cardinal-connected same-height cells, including spawn and home; validation normalizes cell order. Profiles require initial NPC control and the authored elevation consumer. Gatekeeper ranges are1/1; ranged minimum is at least2 and no greater than preferred. These are candidate spatial preferences, not new attack capabilities.

For NPC control only, the existing six-tick reaction policy uses the actor's own profile and public observation. Gatekeepers choose ordinary legal contact within their region or return home. Ranged posts prefer legal lanes and separation inside their region, retain the post when cards are unavailable, and use ordinary adjacent self-defense when no better retreat exists. Every path segment stays in the authored region. Movement, aiming, attacks, costs, control, occupancy and stale-command rejection remain authorized by the existing reducer.

There is no new policy memory, random stream, free movement, predicted player input or shot granted by a role. Own-profile observation schema13 does not expose enemy hands or RNG. Factory metadata is detached; checkpoints must match the content-pinned immutable profile, source side and NPC control. Enemy role actors retain their legally empty party-order fields; player-side NPC companion orders remain supported. Older content preserves absent keys and previous policy behavior. The checkpoint envelope/state format and RNG serialization are unchanged.

## Content and presentation

M4 keeps the14×10 M3 geometry, both ordinary stairs, one drain and one directed lightness link. The gatekeeper's seven-cell H0 region excludes the sole lightness source [8,5] while permitting attacks from neighboring cells. The archer uses the24-cell H1 gallery. Stats, skills and regeneration are inherited; role tuning does not fabricate a world conversion.

The whole-screen [concept](E:/Jianghu/design_review/indoor_roles_20261013/README.md) precedes implementation. Production reuses provenance-tracked M0–M3 art. Compact role/status cues and attack footprints/rays project current committed state/geometry; illustrative concept rays are not collision facts. The 破招窗/窗口 cue describes the committed timing window only: actual hit, responding move, guard and shared hard-control protection/budget still determine interruption.

The optional indoor launcher wrapper mounts M4 after verification. Original M0–M3 scenes remain directly launchable regression baselines. The trial has no world checkpoint sink, rewards or settlement. Causeway remains the default route. B01 world Start/Resume remains held for its human playtest.

## Verification and limits

Strict malformed/old-schema role rejection; checkpoint content pinning; public-information/deterministic choices; legal constrained paths; ranged empty-card behavior; stale reservation safety; unchanged older consumers; menu fresh entry/pause/return; native640×360 and1280×720 layout and replay. Compare ordinary lower approach, ordinary/fast upper approach on the same route, and manual paid lightness against live roles. Separate accepted movement, action ticks, resource events and incoming hits from recorded/video/wall-clock time.

Synthetic controller intervention must be identified by its actual committed command and resulting events. It cannot establish human reaction/feel, route balance or a world farm/build loop.

The [engine record](E:/Jianghu/validation/indoor_roles_20261013/README.md) retains the3,579-test full runtime gate and the later12-test role suite. Runtime bytes remain identical to the full gate; the supplemental test proves a real retreat makes a six-tick melee intent stale, with correct no-cost rejection and exact replay. The policy and reducer were not changed to filter that refusal.

The [native record](E:/Jianghu/evidence/indoor_roles_20261013/README.md) retains five independently replayed attempts at640×360 and1280×720, with byte-identical cross-resolution transcripts. All four approaches reached the gallery without HP damage. The full encounter records a successful scripted manual counter and sidestep, then assist/auto and a drained terminal result. This establishes those commitments and role trajectories, not a route damage advantage or human acceptance.
