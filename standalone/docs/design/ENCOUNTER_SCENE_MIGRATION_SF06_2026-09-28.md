# Encounter Scene Migration: SF-06 Cliff Reuse

**Status:** Implemented in the standalone copy. The existing `cliff_approach` catalog template now uses a native Cliff scene through the same Main host and reusable actor, anchor, player, camera, and prop PackedScenes established in earlier slices.

## Scene composition

`cliff_approach.tscn` statically instances three patrol actors, seven action anchors, and four prop scenes; its five catalog blocker rectangles are visible physics bodies in the editor. Placement and labels are checked against the existing catalog by GUT. The props reuse the existing PixelLab-provenanced cliff pine, mossy outcrop, and stone lantern textures; no new raster artwork was generated in this slice. The 688×384 cliff/shrine master remains intact, with added scenery kept in the outer region so it does not cover the painted stairs and shrine. The player and camera are the same PackedScenes used by Bamboo.

`SkeletonMain._goto_encounter` selects this native scene only for `tile.qinghe.stone_buddha_cliff`, alongside Bamboo. Main still validates the current template and action availability, and owns narrative, scavenge, battle, save, RNG, and return behavior. The focused Main test confirms the cliff's monk dialogue uses the normal narrative handler and leaves game state unchanged. Four other templates remain on the legacy renderer.

The architecture follows Godot's official [scene-instancing practice](https://docs.godotengine.org/en/stable/getting_started/step_by_step/instancing.html): reusable packed scenes are composed by the location scene, while the existing Main system remains the authority for game actions.

## Verification and capture

The six focused scene-migration suites pass **30/30 tests and 745 assertions**. The Encounter/Main suite passes **17/17 tests and 527 assertions**, checking native scene selection, single-renderer mounting, editor-visible PackedScene instances, all seven catalog anchor coordinates/kinds, all five blocker rectangles, monk-anchor resolution, canonical narrative receipt, and unchanged state and RNG. Bamboo map/player/component/regional regression checks also pass.

`main_cliff_interaction.mp4` is a 1280×720 H.264 capture at 30 fps, 69 frames / 2.3 seconds. Its deterministic capture scene begins from a fixed playable cliff tile, moves the native player briefly, and dispatches E through the player's normal input handler into Main. The `main_cliff_receipt.png` still was visually checked from that recording. This is automated seeded evidence, not a human playtest or a full World-to-cliff journey.

## Remaining

This proves scene/component reuse at a second encounter location; it does not finish cliff route coverage, height-aware stair navigation, complete outer wilderness loops, all six native encounter scenes, other Town interiors, or export. No new PixelLab generation request was made for this slice. Bamboo remains the only other native encounter view; four encounter templates still select the legacy renderer. Project-wide reimplementation remains in progress.

Hashes, capture metadata, and focused test logs are in `labs/standalone_qinghe/evidence/scene_migration_sf06/EVIDENCE.json`. Art provenance is in `labs/skeleton_lab/assets/encounter_tiles/PIXELLAB_PROVENANCE.md`.
