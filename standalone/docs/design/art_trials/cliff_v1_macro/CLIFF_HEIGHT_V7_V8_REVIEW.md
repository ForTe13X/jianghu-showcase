# Cliff south landing and bridge, V7–V8

Status: opt-in visual and gameplay candidate, 2026-10-01. The normal Cliff map is unchanged.

## Cookbook decision

`D:/Documents/Dev/pixellab/COOKBOOK.md` recipes 4, 10 and 11 support this order: settle the height and route geometry, extend accepted scene art with surrounding context, keep a movable/replaceable bridge as a separate object, and test collision and the affected interaction in Godot at native camera size. The cookbook is a synthesis of recordings, not a current PixelLab API contract. The new south extension and bridge were inspected and verified separately; neither a plausible painting nor a generated object proves gameplay collision.

## Art and scene provenance

- V7 south outpaint: PixelLab standard inpaint job `ee77880a-92c6-4969-b512-2cfc44797fb4`, gallery `fe129b23-dad5-57de-9c81-a6bd4d6bcf41`; 512×384 prepared source uses the approved Cliff master as its top-half context and masks only the bottom half. `verify_cliff_south_outpaint_v7.py` found 96,940 changed pixels inside the mask and zero outside. Export `cliff_south_outpaint_v7.png`, SHA-256 `B32042DCC627AB82624C40094431B706E6F5BDF49B8FD31A16F1B71C4C7489B9`.
- `CLIFF_HEIGHT_CONTRACT_BLUEPRINT_V2.png` is a planning overlay, not a runtime texture. It separates the west shelf and south landing with a ravine and crossing near world (825,914)–(985,925). The V7 alignment check caught the former walkable shelf entering the painted ravine; V7 adds upper/lower blockers, reroutes Bézier road ribbons, and adjusts the candidate west guard patrol to reachable shelf coordinates. `cliff_south_landing_v7.tscn` and `cliff_west_bridge_v7.tscn` are instances under `cliff_region_height_v7.tscn`.
- V8 stone bridge: PixelLab Object Creator Pro Flash job `78fbab05-8492-4c5b-9ddb-36c33e0594b9`, object `58dfdc7c-9e3c-469e-9092-6f57dfece061`, high top-down, transparent 192×64, referenced from an accepted Cliff stair crop. Export `cliff_bridge_pixellab_v8.png`, SHA-256 `88A0B709F4E2A734E71A75BEBA0A1DFB4D1DB6B94283A0E31F3C7C0332CACEC8`. `cliff_bridge_art_v8.tscn` replaces the V7 placeholder deck in the opt-in `cliff_region_bridge_v8.tscn`.

## Visual and gameplay evidence

- Inspected native renders: `cliff_height_v7_full.png`, `cliff_height_v7_south.png`, and `cliff_bridge_v8_south.png`. The south stair now reaches a broad painted landing; the new bridge spans the route gap at matching pixel scale. The west outer shelf still ends in a straight edge and the repeated V5 stone slabs remain conspicuous.
- Godot MCP Pro opened V8 and compiled the bridge/route/capture scripts. Normal-render Movie Maker H.264 `cliff_lower_bridge_v8.mp4` records 1,424 frames at 1280×720/60 FPS. Ordinary input crosses the bridge and reaches the moving west guard prompt, sheltered crevice prompt, and south exit. Two local probes stopped at 24.31px and 22.35px into the tested ravine gates; this is not a complete collision-perimeter audit. The lower movement run kept canonical state and world RNG unchanged.
- `cliff_upper_height_v7.mp4` records 615 frames of the unaffected upper route, roof/ravine probes, and inscription prompt with unchanged state/RNG during movement.
- `cliff_guard_battle_v8d.mp4` records 718 frames at 1280×720/60 FPS, H.264 SHA-256 `A919099F08B8DF17C854849CEF86E64CFF9DBE05387628D20AA0EF64D90F1E4E`. After the same bridge and guard approach, ordinary E enters valid Battle on the Cliff tile. The capture asserts world trigger `enc.qinghe.stone_arhat` and canonical setup/report `encounter.qinghe.stone_arhat`. The inspected `cliff_guard_battle_v8d_frame.png` shows that battle, with header text still overlapping. The recorder reported an ObjectDB leak warning at exit; this run does not validate Battle cleanup.

V8 is a stronger coherent height/crossing composition but is not accepted as the final region. Resolve the straight west edge, repeated paving, detached upper ledge and sparse surrounding detail, then audit full collision/occlusion, all seven actions, cold Continue, and broader regression before changing the normal Cliff map.
