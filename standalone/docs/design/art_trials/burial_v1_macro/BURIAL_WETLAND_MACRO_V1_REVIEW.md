# Burial wetland macro V1 — isolated trial (2026-10-01)

## Scope and layout

The normal `mass_grave.tscn` remains unchanged. `burial_region_candidate_v1.tscn` instances an opt-in `RouteNetworkV1` over the existing 2048×1152 map. The [macro blueprint](BURIAL_WETLAND_MACRO_BLUEPRINT_V1.png) fixes the approved 688×384 grave painting at world `(680,384)` and places the south exit, west mud search, northwest drainage clue, and east lookout before additional prop detail. Its land-use masses reserve upstream drainage, marshy soil, and dense forest while keeping seven canonical action approaches. The [baseline](burial_baseline_full.png) and [candidate full map](burial_candidate_v1_full.png) are actual Godot captures.

Four `Curve2D` centerlines drive layered ground/ribbon meshes: the south gate to `(1045,1152)`, west fork to `(420,900)`, drainage spur to `(280,220)`, and east fork to `(1810,765)`. The route layer is a reusable PackedScene with no canonical state or RNG authority. It can be replaced without changing the normal map.

## PixelLab material trial

The style reference is a native 128×128 crop of the approved grave painting (`burial_ground_style_crop_128.png`). PixelLab Pro Flash ground generation job `c95165ec-e3c4-44f5-91fc-b2c73f33c664`, image `d11355f5-aee4-5cf9-9424-02608f581ad2`, gave a 256×256 damp earth image with an unwanted white frame. A bounded edge inpaint job `03e19981-a0f2-40f0-92f8-8a34536eedbb`, image `da819bec-3694-5852-ad2c-59e2cc1e4baa`, repaired the outer 32 pixels. Exact RGBA comparison found **zero changed pixels outside the mask** and 27,535 changed inside. `burial_wet_ground_256_v1.png` SHA-256 is `266E67EDE9C53BD68D780DC787248A267C57E1E322E8E046BBD7B790D28DEA99`.

This follows `D:/Documents/Dev/pixellab/COOKBOOK.md` recipes 4, 10, and 11: establish geometry and native scale first, retain accepted reference context, inspect a representative asset before expanding, and validate it in the game. The material fails the last gate. Both full-map and moving-camera frames show large repeated swirl/crack motifs. The approved grave painting ends at a hard rectangle; its grave/gate bases, wetlands, road and surrounding ground do not yet share a coherent contact. Existing detached props still read as separate islands. The tile is therefore **rejected as production floor art**; the candidate stays isolated.

## Gameplay evidence and limits

The [H.264 gameplay tour](burial_macro_tour_v1.mp4) is 1280×720, 60 fps, 1,349 frames, 22.483 seconds (SHA-256 `4BB939FCF8C9EB1E45276F776F4E64B151E27D232B0425CEF81513F4C6FDB381`). It mounts the candidate through the real `SkeletonMain` host, travels by ordinary movement from the grave gate to the south edge and back, then to the west `wild_forage` approach and northwest `trail_clue`. It presses E at the clue, checks the exact catalog receipt, checks unchanged canonical state hash and world RNG before and after, and verifies the instanced route persists after the screen refresh. The [2 s gate frame](tour_2.png), [15 s west frame](tour_15.png), and [20 s drainage frame](tour_20.png) were visually reviewed. The tour does not exercise west forage's resource commit, east lookout/Battle, the other grave actions, cold Continue, collisions of future assets, or the full regression suite.

Godot MCP Pro v1.16.0 started but its editor disconnected/crashed while loading project scripts; `open_scene` and `validate_script` returned connection errors. The native Godot 4.6.2 console produced the full-map captures and successful normal-render Movie Maker gameplay tour. A headless Movie Maker attempt crashed on a null dummy texture, so the validated tour used the OpenGL renderer. The successful log is `burial_macro_tour_v1.log`.

## Next admission gate

Replace the repeating floor with compatible, low-frequency top-down wet-soil/grass terrain and a continuous ground family across the approved grave painting boundary. Ground the grave, gate and existing props on explicit bases. Establish large vegetation and drainage masses while preserving clear route ribbons, then review whole-map and moving-camera contacts. After the art passes, test the east lookout, all seven actions, collision, cold Continue and regression before normal-map admission.
