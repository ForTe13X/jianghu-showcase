# Encounter Scene Migration: SF-11 Mass Grave

**Status:** Implemented in the standalone copy. `tile.qinghe.mass_grave` now mounts its editor-visible native Mass Grave map through the shared Encounter host. This completes native scene selection across all six encounter templates.

## Scene composition

`mass_grave.tscn` composes the existing PixelLab graveyard master, three catalog actors, seven canonical action anchors, the player and five wetland props. Its five collision footprints are grouped in the reusable `maps/components/mass_grave_blockers.tscn` scene. The authored props reuse the boardwalk, pond, mossy outcrop, reeds and egret art from the existing provenance-tracked kit. The map preserves district-local versus region-wide coordinates; Main continues to own every gameplay action and canonical state effect.

This follows [Godot's scene-instancing guide](https://docs.godotengine.org/en/stable/getting_started/step_by_step/instancing.html): the location is composed from reusable PackedScenes, including a named reusable collision-layout scene.

## Verification and capture

The six focused migration suites pass **34/34 tests with 905 assertions**. The full project unit suite also passes **3,170/3,170 tests with 98,274 assertions**. A clean Godot 4.6.2 editor import scan completes with no script parse errors. The encounter/Main suite verifies every template selects exactly one native view. The Mass Grave route also checks its seven catalog-bound anchors, five blocker centers and dimensions, reusable blocker scene, scene instance counts, gravekeeper interaction, and unchanged canonical state/RNG after narrative resolution.

`main_grave_interaction.mp4` is an automated, seeded 1280×720 H.264 Movie Maker capture at 30 fps. It begins at the authored spawn, moves to the gravekeeper and dispatches the ordinary player input handler through Main. The inspected still is `main_grave_receipt.png`. The recording is not a human playtest and begins after the World travel step.

All six encounter templates now use their native scene maps; no encounter location selects the legacy renderer. The old Bamboo art-tour runner depended on the monolithic renderer and could no longer load after that renderer was extracted. Its historical captures remain available; the development runner scenes now report that they are archived. SF-07's command-parity, lifecycle, wide-window and human-playtest gates remain unverified. Broader Town, save/reload and production acceptance work is still required. Logs, media metadata and hashes are recorded in `labs/standalone_qinghe/evidence/scene_migration_sf11/EVIDENCE.json`.
