# ADR-0036 — Unrotated indoor depth presentation

Status: Accepted bounded implementation, verified by the final focused gate, native640/1280 replay/pair, selected native/media pixel review and complete narrated-film technical QA. Human listening and physical-controller feel remain unclaimed.

## Intent

The owner requests a 2.5D view with visible room volume, cardinal-screen controls, visible grid and compact overhead cards in the Jianghu setting. This revises ADR-0035's flat presentation for the current optional indoor launcher; its canonical card-cycle contract continues unchanged. The [whole-screen concept](E:/Jianghu/design_review/indoor_depth_20261013/README.md) precedes implementation and remains reference only.

## Projection and scene scope

`rt_escort_depth_detached.tscn` inherits the existing midpoint session and content. The optional indoor wrapper opens it. The direct flat midpoint scene and M0–M4 remain available as regression baselines. Shared projection flags default false and the depth scene opts in.

The camera has zero yaw. In logical units, a ground cell projects to64×48 and one height level rises32 pixels: `screen_x = origin_x + 64s(x+0.5)`, `screen_y = origin_y + 48s(y+0.5) - 32s(z/128)`. Rows stay horizontal and columns vertical at each height. Cardinal controls do not rotate. An eastward ascending stair also moves the foot upward on screen because its height changes.

Floors, feet, occupancy/reservation markers, landing previews, projectile rays and contact caps share that projection. Ordinary-walk visual height interpolates between authored endpoints while canonical occupancy retains its existing midpoint commit. Airborne pose comes from the existing traversal query. Picking follows visible top surfaces in reverse painter order and refuses opaque sprite ink where appropriate. Depth ordering uses camera depth with stable ties. Tall scenery can fade around bodies and cues while its blocked ground footprint remains visible.

Separate production sprites supply wall/column/cargo volume. [Asset provenance](../../godot/labs/combat_rt_lab/assets/escort_depth_v1/PROVENANCE.md) records actual regions, anchors, uniform sizing and rejected/unreferenced sprites. The generated skew stair region is rejected; procedural treads follow the actual stair edge. Concept pixels are not runtime textures. Own-card placement uses bounded horizontal offsets around projected live body rectangles. Phase-label placement uses stable actor ties and avoids bodies, the own stack and prior labels in the tested cases. Dense crowds can fall back to minimum overlap; this does not promise universal crowd readability.

## Focus and interaction

The scene remains realtime ACT with paused drafting. X uses the prepared head; Y rotates it through ADR-0035's reducer command. Full names and ordering controls remain in the draft.

When OS focus loss hides a visible draft, the depth session bookmarks that draft's semantic offer/reorder/confirm identity. Once all pause owners clear, it restores the same still-valid control, falls back to a valid offer when necessary, and refuses to restore a bookmark from another draft key. Selection and ordering remain local proposals; recovery does not rebuild candidates or submit a command.

GUI accept has a local release barrier in addition to inherited gameplay barriers. An accept held at focus recovery is consumed through its eventual release before GUI buttons handle it. If it became unheld while inactive without a GUI release event, the focus-IN boundary reconciles the stale guard so the first fresh accept works. General frame polling does not clear this guard before an ordinary GUI release can be consumed.

## Authority and verification

The depth delta introduces no new movement edge, collision, stat, card, command, RNG stream, save format or world transaction. Only the existing owning reducer commits battle state.

[focus_run_06](E:/Jianghu/validation/indoor_depth_20261013/focus_run_06/checks.json) passed all16 supervisor checks: import,7 direct compiles, seven suites /51 tests /10,940 assertions, launcher77/77. The depth suite passed13/13 tests and1,620 assertions. Both resolutions also have separately labelled direct API, replay-derived tick2400 focus/readability fixtures; these are not continuous input or feel evidence. [Independent source review](E:/Jianghu/audits/indoor_depth_independent_20261013/README.md) found no actionable finding on the74 pinned owned paths.

[Final1280 run04 and640run01](E:/Jianghu/evidence/indoor_depth_20261013/native_pair_qa.json) each exited0 with15,647 frames and six exact flat-baseline transcripts/replays. Public-rule review resolved each run's three required refusals. Root inspected the same eight native frames at each resolution and ten finished-film cue images, with no actionable visual defect in that coverage. The uncut260.783-second narrated/subtitled film passed frame preservation, cue timing and full video/audio decode gates; [final pair binding](E:/Jianghu/evidence/indoor_depth_20261013/walkthrough_run_01/final_pair_binding.json) passed. Human listening was not performed. [STATUS](../../godot/game/STATUS.md) and the [evidence ledger](E:/Jianghu/evidence/indoor_depth_20261013/README.md) record exact scope and limits.

Retain the run01 visual defects, run02 lost draft focus, interrupted run03, focus04's wrong periodic-tick fixture expectation and incomplete public review01. The earlier flat full regression is coverage across runs, not a new single-invocation full-suite result. Human controller feel, sustained balance, concept fidelity, world settlement and farm/rechallenge remain unfinished work.
