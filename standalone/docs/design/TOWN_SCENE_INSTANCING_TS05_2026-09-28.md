# Town scene instancing TS-05 — enterable exterior building scenes

Date: 2026-09-28  
Project: `D:/Documents/Dev/jianghu-standalone-20260924`  
Status: the six enterable exterior facades now use a dedicated scene with Sprite2D facade/porch art and a separate footprint-shadow child. Interior and non-enterable facade backdrop rendering retain their established scene/painter paths.

## Changes

- Added `qinghe_town_building.tscn`, a reusable depth-sorted building component with `FootprintShadow`, `Facade` Sprite2D and `Porch` Sprite2D children.
- `QingheTownArt.building_visual_data()` resolves the production texture from the six existing building IDs and derives facade bounds, porch bounds and depth contact from `QingheTownLayout`. It does not infer gameplay geometry from texture dimensions.
- `FootprintShadow` uses the exact previous `draw_colored_polygon` call and points. Its child transform cancels the sorted origin; the facade and porch sprites do the same. This keeps the exterior output pixel-identical while exposing visible components in the scene tree.
- `QingheTownWorld` now instances this scene for the six authored building records. Town/`QingheTownLayout` still own position, collision, enterable doors, doors' locality gates, and interaction. The cutaway backdrop still paints the other structures while one building is selected.
- Existing art was reused without alterations. All six facade sources and the porch appear in `labs/skeleton_lab/assets/qinghe_town_v3/ASSET_MANIFEST.md` as PixelLab MCP outputs.

## Verification and evidence

- `test_qinghe_town_screen`: 54/54, 1,256 assertions. It checks six building PackedScenes, facade Sprite2D textures and footprint positions, contact-shadow geometry, and which north-facing doors receive porch sprites.
- `test_qinghe_town_density`: 15/15, 1,055 assertions. `test_qinghe_town_living_actions`: 37/37, 1,409 assertions. Focused Town total: 106/106, 3,720 assertions.
- Full project suite: **3,171/3,171 tests and 98,351 assertions** across 106 scripts.
- Headless Godot 4.6.2 import completed without parse errors and started project MCP Pro v1.16.0 with 177 registered commands.
- Automated Main/Town gameplay recording: 697 frames, 23.233 seconds, 1280x720 at 30 fps. It verifies input-driven E entry and exit, ledger approach/prompt, blocked movement at the authored solid cell, and the Main-owned route detail while state hash, saved state and world RNG remain unchanged.
- Exterior, ledger prompt and route detail stills are pixel-identical to TS-04. Exterior and prompt views were visually inspected. This is automated capture evidence, not a human playtest.

Video, stills, full/focused test logs, import log and checksums are in `labs/standalone_qinghe/evidence/scene_instancing_sf05/`.

## Limits and next work

The building scene is a visual facade component; it does not own the door trigger or collision. When a site is cut away, the other facade backgrounds still use the legacy painter so they remain behind the interior scene. Market goods and the remaining street scenery currently use generic painter-backed depth scenes. Next, give these props typed scene components with Sprite2D/atlas nodes and contact shadows while continuing to source solid cells and action gates from `QingheTownLayout` and Main.

The Godot MCP Pro plugin is verified in the standalone editor import log. The global connector/MCP CLI still resolves to `D:/Documents/Dev/living-town/game/`; it was not used to send commands to that separate project.
