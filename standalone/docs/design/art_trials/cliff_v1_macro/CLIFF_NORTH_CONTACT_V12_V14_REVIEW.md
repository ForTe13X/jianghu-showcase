# Cliff north contact V12–V14 and action evidence

Status: opt-in Cliff art candidate, 2026-10-01. The normal Cliff scene and action catalog are unchanged.

## Cookbook and source

`D:/Documents/Dev/pixellab/COOKBOOK.md` recipes 10 and 11 guided this pass: enlarge a contextual canvas, mask only new pixels, crop to the mask, compare preserved pixels exactly, and inspect the game at its native scale. `CLIFF_NORTH_CONTACT_BLUEPRINT_V3.png` and `CLIFF_NORTH_CONTACT_BLUEPRINT_V4.png` are planning images, not runtime textures. The approved 688×384 Cliff master is the reference. A 192px band above it was split into overlapping PixelLab sections to stay within the 512×512 inpaint limit. V14 fills the remaining northwest gap above the approved V4 west outpaint.

| Section | PixelLab job | Gallery asset | Mask changed | Outside changed | Source output |
| --- | --- | --- | ---: | ---: | --- |
| North left V12 | `ce76b3e1-fb76-4e99-ab88-95114e262710` | `e8f1d1a0-7782-5eaa-8fce-11e92549f81f` | 98,263 | 0 | `cliff_north_outpaint_v12.png` |
| North right V13 | `d3ed1c27-eb87-4f07-b7f2-a7b5ffcd31d4` | `d3076a78-80d9-53b3-8134-791ad0385ff0` | 33,786 | 0 | `cliff_north_right_outpaint_v13.png` |
| Northwest V14 | `ef54f19a-67fd-445b-843b-1e0b89d39d49` | `34867074-1f2d-5ff8-bb91-3a076bc7dc27` | 43,003 | 0 | `cliff_northwest_outpaint_v14.png` |

V13 preserved 64,512 overlapped pixels exactly. V14 preserved its 55,296-pixel V12 overlap exactly; the V14 raw output SHA-256 is `0B34D670125DBC1F03C325E33B91F3BFE42A32C24C745E14813756E39681A9ED`. `verify_stitch_cliff_north_v14.py` builds the native 912×192 transparent strip from V14, V12 and V13, fading only the outer top/side bounds. Strip SHA-256: `FCF8E0B5F0F3DB8D8669F16DB7145A8E90F4223C64153317DFC2A8E917496904`. Pixel comparison establishes source preservation, not visual acceptance by itself.

`cliff_north_pixellab_v14.tscn` instances the strip at world `(456,192)` behind the approved master. `cliff_region_north_v14.tscn` inherits the V11 rock candidate and instances this art component. It adds no collision, action anchor or canonical authority. Godot MCP Pro opened the V14 scene and compiled `capture_cliff_upper_audit_v1.gd` successfully. The imported texture was also loaded in a normal Godot render.

## Visual and gameplay review

The inspected whole-region `cliff_north_v14_full.png` and native `cliff_north_v14_native.png` show the previously cut northwest cliff, ravine and shrine rear wall continuing above the master. The V13-only L-shaped gap above the west outpaint is closed. The native view has a continuous slate wall and legible shrine. The 2048×1152 overview still has large dark void, exposed lower shelf boundaries, repeated paving and a disconnected upper right route silhouette. V14 is a stronger component candidate, not completed region art.

`cliff_explore_v14.mp4` is a normal-render 1280×720, 60 FPS H.264 gameplay recording, 169 frames, SHA-256 `671C33A8202AFC1EB15A6DE497637F8639F5322AA3100779D531D57D68416975`. The inspected `cliff_explore_v14_receipt.png` shows the Buddha-niche receipt. The Main-host capture moves by ordinary input, presses E, checks the exact catalog narrative, unchanged canonical state/world RNG and loaded V11/V14 sprites after Encounter refresh.

Separate V11 recordings also cover district monk `talk`, Buddha-niche `explore` and the upper arhat `engage` entry to declared same-tile Battle. Earlier V8/V10 recordings cover incense `forage`, outer inscription `wild_forage`, upper `trail_clue`, and lower/west `wild_engage`. Thus all seven distinct Cliff catalog action IDs have **some opt-in candidate E evidence**, distributed across V8/V10/V11/V14 scenes. This is not a single final-scene or normal-map coverage claim. The arhat Battle capture exposed an overlapping Battle header and an exit leak warning; it proves binding/entry, not presentation or clean shutdown.

Next macro work: assign ground, wall and route ownership across the full 2048×1152 region, reduce exposed rectangular shelf contacts and repeated slabs, and plan denser vegetation where it suits the cliff biome. Then test all seven interactions and collision/occlusion on one admitted scene, cold Continue, and the broader regression before changing the normal Cliff binding.
