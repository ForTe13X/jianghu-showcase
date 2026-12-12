# B01 source arena and draft review

Date: 2026-10-07

## Source arena

The authored `topology.arena.narrow_alley` has three zones: `player_stand` (1×3), `alley_entrance` (1×3), and `exit_far` (1×1). Its only contact edges are `player_stand`–`alley_entrance` and `player_stand`–`exit_far`. The Qinghe duel starts Chen Yu in `exit_far` and the rival in `alley_entrance`, two zone hops apart.

Schema v1 does not record cell-level portal endpoints, passage width, or wall placement inside `player_stand`. The two detached 3×3 candidates keep the same participant cells and opening distance. Projection A turns the projected zone rectangles into three seam contacts. Projection B adds two off-center walls and leaves one center contact. Both choices therefore add geometry the source does not define. The selected RT cell-range policy lets Liuye Feidao reach the two-cell opening in either candidate; that policy does not settle passage width.

**Disposition:** Keep A and B provisional. The [topology comparison report](b01_topology_projection_evidence_20261007.json) records the equal start distance and movement route. The [Blender range study](../../../../reports/next_stage/b01/range_review_2026-10-07/README.md) is a planning artifact, not production art or gameplay evidence. No source-backed basis currently selects either seam.

## Draft and exact source builds

The source baseline and control builds each have four distinct skill slots. Their authored loadouts do not specify card-copy frequency. The owner selected two candidate cards per source skill, so each player candidate deck has eight cards. The rival has two source skills and a four-card candidate deck under the same rule.

The candidate ruleset offers five cards and accepts up to three picks for an eight-card player deck. `RtDeckRules` opens `min(draft_offer_size, deck_card_count)` cards, so the four-card rival receives four. The separate test-only Qinghe route ruleset is authored as four offers for its four-card deck. This keeps every rival card visible in that route without adding a fifth card or claiming a source frequency.

The [detached offer audit](b01_deck_offer_distribution_20261007.json) covers seeds 1–2048 for both baseline and control scenarios. It uses the actual content loader, battle factory, deck initializer, ruleset/deck definitions, scenarios, and draft rules; their recorded input hashes match this checkout. Each player opening offer has five cards, includes the opening core first, and contains three or four distinct skills. Each rival offer has all four cards and both source skills. The audit does not model player picks, later combat, or balance.

The [Godot combined draft capture](b01_combined_draft_action_playtest_20261007.json) shows five player offers and four rival offers at opening and at the tick-600 draft. The 600-tick interval is inherited from the Causeway experiment, not derived from legacy turns or confirmed as a world cadence. The [Archived opening capture](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-d7cfd5a29038e860) and [Archived periodic capture](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-d7f7fe2bffb3dc6d) are in-game `ViewportTexture` screenshots.

## Timing decision and evidence boundary

The owner approved the current action profiles for detached play as unvalidated starting tunings. The earlier [timing evidence](b01_action_timing_playtest_evidence.json) records the six player skills, the rival's two blade skills, phase-boundary screenshots, and a fixed-seed reducer trace. Its focused GUT result is 4 tests and 437 assertions on the recorded source revision `7033eaa`. The selected profiles remain authored RT timing; they do not reproduce legacy turns or establish combat feel.

I attempted a focused timing test from this checkout through the configured Godot MCP. The call timed out at 120 seconds without a test summary. The current candidate skill data and action-rule sources match the earlier timing report, but the scenario source hash has since changed; this attempt is **not** a current-revision test pass. No human timing or balance playtest was performed.

## Current boundary and next work

`WorldSparringMapper` remains fail-closed. The older speed probe recorded 11 blockers. A current editor inspection initially returned 10 and exposed the Beiming `speed: -3` equipment modifier as an extra blocker even though the selected action-speed policy already consumes effective speed. The mapper now accepts that supported speed modifier; the same exact control-build duel inspection returns 9 reasons: six skill profiles, two production decks, and one topology. Candidate decks, timing profiles, and map projections remain outside the closed runtime content bundle. This review does not authorize world battle entry, saves, settlement, or rewards.

Next, inspect each remaining mapper blocker against the accepted owner policies and source fields. Keep both alley projections provisional until the source gains authoritative portal geometry or the owner chooses a topology; keep the inherited draft cadence under review against an approved world arena.
