# V69 batched eastern grass candidate

`batched_grass_cover_v69.tscn` draws seeded grass through a `MultiMeshInstance2D` and `QuadMesh`; the two eastern patches therefore use two render nodes for 1,400 tufts. Position, scale, seed, texture and horizontal flip follow the V68 grass contract. The five PixelLab vegetation masses and V67 shared-ground materials are unchanged. This remains an opt-in PackedScene candidate.

The 1280×720 `macro_v69.png` and `district_v69.png` were visually reviewed at map and gameplay scale. The intended large forest patches and route openings remain legible. The wetland still reads as an isolated blue shape, and lower/outer forest edges need a connected art pass. A static overview cannot certify all camera sightlines.

The Main-host `capture_bamboo_all_routes_v69.tscn` completed the five candidate Bézier centerlines out and back with 408 ordinary-input targets, no collision stall, and unchanged canonical state hash and world RNG. `all_routes_v69.mp4` is H.264 1280×720, 1,799 frames at 30 FPS, 59.967 seconds, SHA-256 `A52C448F63A901E270E7E53CF761F3BC7942FB09961E173FE126F533676D52CD`. The east-route frame at 43 seconds was visually inspected against V68 and showed a similar camera composition.

Godot reported average CPU render time of 4.53 ms/frame, compared with V68's 5.55 ms/frame under the earlier separate capture. This is an observed reduction, not an isolated benchmark; GPU and capture conditions can affect the comparison. Seven older macro grass patches still spawn 2,750 individual Sprite2D tufts. V70 explores batching those separately. No normal Bamboo scene or canonical game data changed.

A later same-settings 60 FPS V69 rerun completed all 408 targets after the evidence driver was taught to clear the player controller's focus release gate following window focus changes. It reported 0.76 ms/frame average CPU render time; the V70 same-settings run reported 1.09 ms/frame. These separate Movie Maker runs do not justify a performance benefit for V70. The changed driver handles synthetic input only; runtime player movement and collision are unchanged.
