# Temple forest scene instancing V20

Date: 2026-10-03. Standalone project: `D:/Documents/Dev/jianghu-standalone-20260924`.

The [Godot scene instancing guide](https://docs.godotengine.org/en/stable/getting_started/step_by_step/instancing.html) describes a saved scene as a blueprint whose shared defaults propagate to each instance, while placements can override individual properties. The Temple fringe already instanced a generic `WorldProp` 81 times, but repeated each species' texture, sprite offset, tint, and collision footprint on every tree. V20 moves those defaults into three editable species PackedScenes: mountain fir, dark cypress, and wind pine. The fringe now places 28 fir, 27 cypress, and 26 pine instances by name and position. Each species still inherits the same `WorldProp` scene and script.

`temple_forest_fringe_v19.tscn` is retained as the baseline. `temple_forest_fringe_v20.tscn` keeps the root name, Y sorting, nearest texture filter, all 81 child names, authored positions, drawn textures/tints/offsets, and active collision rectangles. The production `ruined_temple_region_v1.tscn` changes only its forest PackedScene path to V20; the `Props/ForestV19` instance name and all action anchors, other art layers, and game-state code remain in place. No new raster asset or PixelLab call was used.

## Validation

- The static source comparison found the same 81 tree names and positions in the same order, and exactly the three expected species groups.
- Godot 4.6.2 loaded both fringe scenes. [The parity GUT log](temple_instancing_v20_parity_gut.log) passed 1/1 test and 1,301 assertions. It compares tree transforms, tint, texture paths, sprite offsets, footprint arrays, labels, owner relationship, collision layer/mask, and generated rectangle positions/sizes. It also verifies every V20 tree is an instance of a vegetation species PackedScene.
- [The focused Encounter GUT log](temple_instancing_v20_encounter_gut.log) passed 24/24 tests and 1,005 assertions after the normal scene switch. Its Temple Main-host case checks the seven action anchors, five blocker groups, 81 trees, 243 ground-cover clumps, canonical talk receipt, and unchanged state hash/world RNG.
- [The normal Main-host gameplay recording](temple_west_talk_instancing_v20.mp4) is H.264, 1280×720, 60 fps, 251 frames / 4.183 seconds, SHA-256 `599EE3DF57029702773AC8E8BB2CC095648CAA9868B448663C8B518C2CA20A9C`. Its [run log](temple_west_talk_instancing_v20.log) exits 0: the existing route walked to the storyteller, sent ordinary E, checked the exact catalog receipt and unchanged state/RNG, then confirmed the V20 forest survived the receipt remount with 81 trees. [A decoded receipt frame](temple_west_talk_instancing_v20_receipt.png) was visually inspected.

This is a structural reuse change with intentionally identical Temple art. The focused parity and interaction checks do not replace a whole-project regression or establish visual acceptance for the rest of the world.
