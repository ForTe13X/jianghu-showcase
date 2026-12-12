# Encounter Scene Migration: SF-03 Native Player Preview

**Status:** Implemented first as a separate verification scene. SF-05 later mounted this player/view code through Main for the Bamboo profile only.

## Scene composition

`preview/bamboo_movement_preview.tscn` instances the editor-composed `maps/bamboo_pass.tscn`, `components/player_actor.tscn`, and `components/camera_rig.tscn`. The player root is the foot pivot, with a 12×6 px collision footprint. The legacy top-left coordinate round-trip is retained as `foot - (12,33)`. Movement uses the existing four directions at 118 px/second, floating CharacterBody2D mode, normalized diagonals, and no frame-delta multiplication of velocity. The camera keeps the player above screen center and clamps to the authored 2048×1152 region. The HUD and Tab journal live on a CanvasLayer; the journal pauses player input.

The preview uses local-only E interaction. It displays the nearest mapped anchor receipt and explicitly reports that world state did not change. Main, the catalog, resources, encounter tables, cooldown ledger, saves, and RNG remain outside this scene's write path. This is an input and camera prototype, not a live game action or human playtest.

## Verification and evidence

`test_player_actor_preview.gd` passes 4/4 with 30 assertions, including the physical 12×6 foot body, movement input gates, analog direction behavior, spawn restoration, collision at the district, and camera bounds at 640×360, 1280×720, and 1920×720. `test_bamboo_preview_routes.gd` passes 1/1: a grid search with the real foot collider reaches all nine authored Bamboo action anchors. This is a bounded collision-space reachability check, not a human playthrough.

`player_actor_spawn.png` and `player_actor_interaction.png` are 1280×720 Godot renderer captures, nearest-upscaled from the 640×360 logical viewport. `bamboo_player_tour.mp4` is a 1280×720 H.264 Godot Movie Maker recording at 30 fps. It shows movement, actor/anchor instances, and the transient preview receipt. Its input sequence is automated, and its receipt is intentionally presentation-only.

The project is Godot 4.6.2. Project import and the focused GUT runs succeeded. A whole-project editor scan also reports parser failures in isolated Bamboo candidate-tour scripts (`bamboo_west_layered_tour.gd` and `bamboo_district_candidate_tour.gd`), which are not dependencies of this preview and were not changed in this slice.

## Remaining

The SF-03 preview remains a test harness. SF-05 uses the same player/view code from Main and passes canonical action handoff checks. Same-view comparison against the retired renderer and additional request expiry/cancel/screen-switch coverage remain open.
