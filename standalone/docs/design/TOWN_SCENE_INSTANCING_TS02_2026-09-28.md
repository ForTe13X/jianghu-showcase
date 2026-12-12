# Town scene instancing TS-02 — interior depth-sorted scenes

Date: 2026-09-28  
Project: `D:/Documents/Dev/jianghu-standalone-20260924`  
Status: interior furnishings and actors now render as scene instances in the shared depth layer; Town and exterior conversion remains active.

## Changes

- Extended `qinghe_town_world.tscn` with `DepthSort` (`Node2D.y_sort_enabled`) and an `Overlay` child. World redraws reconcile children from the current validated Town projection.
- Added `qinghe_town_depth_visual.tscn` for independently foot-sorted resident and player views. Its canvas draw transform cancels the node's Y offset after YSort uses that offset to order the view.
- Added reusable `qinghe_town_furnishing.tscn`. Each layout furnishing now gets its own root and `Sprite2D`; a painter child provides its contact shadow. `QingheTownArt.furnishing_sprite_data()` supplies the existing atlas region, exact destination rectangle, and PixelLab replacement image when one is declared.
- The Town backdrop still paints street scenery and the selected building shell. Interior furnishings, schedule-visible residents and player now draw as separate scene instances; focus, labels and surrounding-world dimming draw in the overlay after those instances.
- Town remains authoritative for transient local position, range checks, collision, facing and focus. `QingheTownLayout` still supplies furnishing cells and solid movement geometry. Main retains all action/state/save/RNG authority.
- Capture drivers now call `World.refresh()` after staging presentation-only Town coordinates.

No new art or dependencies were needed. The previously reviewed PixelLab Post Station dispatch-ledger sprite remains at the same layout cell and uses the same Main-backed E interaction.

## Verification and evidence

- `test_qinghe_town_screen`: 54/54 tests, 1,187 assertions. Includes scene identity, Y-sort enabled, instance count, the ledger's dedicated furnishing PackedScene and its layout-derived sort Y.
- `test_qinghe_town_density`: 15/15 tests, 1,055 assertions.
- `test_qinghe_town_living_actions`: 37/37 tests, 1,409 assertions.
- Town-focused total: 106/106 tests, 3,651 assertions. Logs and a clean Godot 4.6.2 editor import scan are under `labs/standalone_qinghe/evidence/scene_instancing_sf02/`.
- Fresh Main/Town Movie Maker input tour: 697 frames, 23.233 seconds, H.264 1280x720 at 30 fps. The same route enters Post Station, walks to the ledger, checks its solid cell by pushing into it, opens Main's route quote, returns and exits. Capture verifies valid game state, unchanged state hash, matching save and unchanged world RNG.
- The exterior, focused ledger prompt and route detail stills from that exact recording were inspected. Exterior pixels match TS-01's captured exterior. The ledger retains its scale and position; actor/player overlap follows contact Y; the interaction focus is visible and the quote remains legible.

This is automated capture evidence, not a human playtest. The full project unit suite has not been rerun after TS-02.

## Limits and next work

Interiors use scene-instance depth ordering. The outside street's scenery, building facades, street actors and market display are still sorted inside the legacy painter, and building shell scenes are not split yet. Next migrate those outdoor objects into the shared layer, with pixel comparisons across facades and occlusion paths; then compose enterable building shells and their interiors from site scenes. Keep authored geometry and interaction authority in their existing sources.

The standalone project has Godot MCP Pro v1.16.0 enabled and starts with 177 registered commands. The global Codex Godot connector and the installed MCP CLI both resolve to `D:/Documents/Dev/living-town/game/`, so no editor commands were sent to that separate project. TS-02 validation and capture used the explicitly pathed Godot 4.6.2 executable for the standalone project.
