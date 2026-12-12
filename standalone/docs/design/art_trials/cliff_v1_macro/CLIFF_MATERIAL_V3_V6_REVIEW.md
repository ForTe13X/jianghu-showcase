# Cliff material V3–V6 review — 2026-10-01

## Asset and scene contract

The approved 688×384 Cliff painting stays native at world (680,384). The opt-in V2 PackedScene owns the 2048×1152 shelf footprints, Bézier routes, local height blockers and candidate action placement. This pass tested a PixelLab terrain transition, then used the approved painting as context for a west ravine extension and as style reference for a walkable ledge material. The normal Cliff map and Main's canonical action/state/RNG authorities did not change.

| Stage | Reusable source and Godot instance | Review result |
| --- | --- | --- |
| V3 Wang contact | PixelLab `ede3ed00-b093-4063-9cb6-e75e7d5b58cb` 64px/25-tile sheet, exact metadata `bounding_box` crop per Sprite2D in `cliff_wang_contact_v3.tscn` | `cliff_contact_v3_full.png` shows a green, regularly repeated two-row wall beside the fine blue shrine painting. Rejected for this site. The 4×8 sheet is not a standard 4×4 atlas; its wall occupies the map cell below the boundary. |
| V4 west ravine | PixelLab inpaint job `b406b173-5336-4a77-a96a-11c9ed974711`, gallery asset `944b8233-d148-5a9f-a0b8-241556f95369`; 512×384 source, 224×384 west mask, `crop_to_mask=true`; `cliff_west_ravine_v4.tscn` instances only the new 224px strip at world (456,384) | Exact RGBA comparison finds 84,639 changed pixels inside the mask and zero outside. `cliff_outpaint_v4_west.png` shows a convincing native-scale rock-strata join. The new far-west and lower edges remain visible in whole-region view, so this is accepted only as a source/component trial. PNG SHA-256 `E7DCB2463FAE245E505B50BB40C8CB2FAC3552CAF4ABB803E6187907ABB276B5`. |
| V5 ledge paving | PixelLab Pro Flash job `e78d6732-5156-4865-888b-78ff1adc8f3c`, image ID `ce5612ed-106b-5d15-80a4-0883d1d32904`, 256×256 opaque texture from a 256×256 exact painting crop; `cliff_ledge_material_v5.tscn` holds two textured Polygon2Ds using the same footprint functions as V2 topology | Better palette/detail than V3 and renders at native scale, but repeating slabs and a straight painting-to-shelf seam remain obvious in `cliff_ledge_v5_lower.png`. Texture PNG SHA-256 `25B99A56AB09625B3CAE80DBB5530DD396042FBB6B48E2C06FF431A46BBA1FD7`. |
| V6 route tone | `cliff_route_tone_v6.tscn` darkens the existing Bézier MeshInstance2D ribbons over V5 paving, with no collision changes | `cliff_material_v6_lower.png` and moving frames show a subtler trail, but the 256px motif still stamps across the lower shelf; the upper ledge appears detached from the shrine. Visual trial only. |

## Native gameplay evidence on the exact V6 scene

Godot 4.6.2 Movie Maker recorded Main-host ordinary-input routes at 1280×720/60 FPS and ffprobe confirmed H.264 MP4s:

- `cliff_upper_material_v6.mp4`: 615 frames, SHA-256 `0EFB59ADC4897DD31023768DD5BD06234ED2E111416CC9CB59948505F5452D8F`. The candidate ledge forage and inscription prompts remain reachable; roof and ravine hold probes stop after 37.11px and 31.07px respectively. Approach state and world RNG are unchanged. `cliff_upper_material_v6_5s.png` is an inspected moving-camera frame.
- `cliff_lower_material_v6.mp4`: 1,242 frames, SHA-256 `2B65871292242753A734E90856A96DBC66BD2A78FF33BDD9842EEA95953E1D1B`. The route reaches the moving west guard, sheltered crevice prompt and south edge with unchanged state/world RNG. `cliff_lower_material_v6_12s.png` is an inspected moving-camera frame.

These routes check movement and prompt availability, not E receipts, battle/resource commits, complete perimeter collision or cold Continue. Godot MCP Pro opened `cliff_region_material_v6.tscn` and compiled `cliff_macro_topology_v2.gd`, `cliff_wang_contact_v3.gd`, `cliff_ledge_material_v5.gd` and `cliff_route_tone_v6.gd` successfully.

## Art decision and next macro work

The west ravine extension is the only visually promising source piece from this pass. V6 is still not admissible as production art: repeated slabs, the straight lower edge of the approved painting, the upper ledge's detached silhouette, sparse site dressing and unresolved building/prop depth remain. The next macro step is a coherent cliff-face and lower-shelf height join, with a readable stair connection and variation across the whole ledge. Then validate collision/occlusion at every contact and all seven canonical action receipts before changing the normal map. The current V6 pieces remain independently replaceable PackedScene instances.

Implementation uses Godot's documented [Polygon2D UV and texture properties](https://docs.godotengine.org/en/stable/classes/class_polygon2d.html) with [CanvasItem texture repeating](https://docs.godotengine.org/en/stable/classes/class_canvasitem.html); the runtime captures, rather than the API alone, establish that the texture actually rendered in this project.
