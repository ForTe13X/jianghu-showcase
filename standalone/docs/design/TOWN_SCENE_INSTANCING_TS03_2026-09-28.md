# Town scene instancing TS-03 — exterior depth-sorted scenes

Date: 2026-09-28  
Project: `D:/Documents/Dev/jianghu-standalone-20260924`  
Status: exterior and interior depth visuals now use scene instances in a shared Town world layer. Enterable building shells and the broader project reimplementation remain active work.

## Changes

- Reconciled the Town world's shared `DepthSort` children from live presentation descriptors for exterior scenery, building facades, market stalls/goods, ambient actors and the player. Their scene instances are sorted at the current foot/contact Y.
- Kept terrain/perimeter drawing in the world backdrop and labels/focus/dimming in the overlay. Mirrored house scenery compensates for the sorted origin so its existing pixels stay in place.
- Retained the interior furnishing `Sprite2D` PackedScene, the reusable resident/player visual, Town movement/focus/range/collision ownership, layout-authored geometry and Main's canonical action/save/RNG authorities.
- Added structural coverage for the exterior instance collection and the transition back to individually instantiated interior furnishings.

## Verification and evidence

- `test_qinghe_town_screen`: 54/54 tests, 1,188 assertions.
- `test_qinghe_town_density`: 15/15 tests, 1,055 assertions.
- `test_qinghe_town_living_actions`: 37/37 tests, 1,409 assertions.
- Focused total: 106/106 tests, 3,652 assertions. GUT logs are in `labs/standalone_qinghe/evidence/scene_instancing_sf03/`.
- Headless Godot 4.6.2 editor import completed without script parse errors. The standalone project MCP Pro plugin started and registered 177 commands.
- Captured normal Main/Town input gameplay: 697 frames, 23.233 seconds, H.264 1280x720 at 30 fps. It enters the Post Station, approaches the ledger, verifies the solid cell by walking into it, opens the Main-owned west route quote, returns and exits. The driver records unchanged state hash, saved state and world RNG.
- Inspected exterior, ledger prompt and route detail stills. The new exterior still is pixel-identical to TS-02's exterior image (zero pixel difference). The prompt and route detail remain visible and readable.

This capture is automated and is not a human playtest. The full project suite has not been rerun after TS-03.

## Limits and next work

The shared depth layer now covers visible interior props/actors and exterior objects, but Town's backdrops, selected building cutaway shells and much collision/layout geometry still come from the screen/layout code. Next extract enterable building shells and their floor composition into reusable site scenes while preserving all six doors, eight authored interior planes, roof cutaway and pixel output. Then continue through the supplied reimplementation plan for remaining world and gameplay scope.

Godot MCP Pro v1.16.0 was confirmed by a headless editor import. The globally available connector/CLI still resolves to `D:/Documents/Dev/living-town/game/`; no editor command was sent to that different project. Validation and capture explicitly targeted this standalone copy with Godot 4.6.2.
