# Ruined Temple V19 forest and ground-cover review

Status: opt-in standalone candidate, 2026-09-30. The normal Temple map and approved master painting are unchanged.

## Composition

- `build_temple_forest_v19.py` keeps all 81 V18 rooted `WorldProp` placements fixed. It substitutes 26 cypresses with a distinct PixelLab windswept pine, leaving 28 firs and 27 cypresses. Pine color is warmed through an inspector-visible `modulate` property and its base uses a native-pixel offset.
- `build_temple_ground_cover_v19.py` places 243 noncolliding PixelLab fern/grass sprites in deterministic clusters around those roots. The clumps sit above the four curved understory terrain meshes and below active actors. The generator JSON records every placement.
- The complete opt-in runtime scene `temple_runtime_candidate_v19.tscn` inherits V18, hides only its V18 forest instance, and instances the V19 forest and ground-cover scenes. The site preview follows the same composition. The hall, wings, courtyard contacts and action anchors remain separate instances.

## Evidence

- `temple_tree_native_v19.png`: inspected 1280×720 native-camera crop; the new pine's curved trunk and fern clumps read distinctly beside fir/cypress. The tinted sample `temple_tree_native_v19_sample_tint.png` preceded the full placement.
- `temple_site_preview_v19.png`: inspected 1280×720 whole-region view; forest patches gain irregular silhouette and lower foliage while the courtyard and south approach remain visible.
- `temple_west_talk_v19.mp4`: 251 frames at 60 fps, 4.18 seconds, H.264 1280×720. A Main-host driver walks to the live storyteller anchor and presses ordinary E. It gets the exact catalog receipt, retains both architectural ground-contact layers and the 81-tree/243-clump V19 instances after Main refresh, with unchanged canonical state and world RNG. The log is `temple_west_talk_v19.log`.
- `temple_outer_action_v19.mp4`: 354 frames at 60 fps, 5.9 seconds, H.264 1280×720. A second Main-host driver follows the moving outer hostile and presses ordinary E to enter valid canonical Battle. The inspected 3.5-second frame shows the hostile and player readable in the south-west forest corridor; approach state and world RNG were unchanged. The log is `temple_outer_action_v19.log`.
- Godot MCP Pro opened `temple_runtime_candidate_v19.tscn` and reported `Props/ForestV19` and `Props/GroundCoverV19` in the editor scene tree. Godot 4.6.2 OpenGL rendered the screenshots and video; import and gameplay logs have no scene parse or runtime errors.

## Remaining limits

The background woodland still repeats visible leaf motifs. Some pine and fern shapes repeat at whole-region scale, the broad west brown ground wedge remains, and the painted master still has perspective/contact differences with the newer terrain. The V19 composition has not been accepted into the normal Temple map. West talk and outer battle were exercised; this run does not establish save/Continue or full-game visual acceptance for V19.
