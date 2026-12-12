# Cliff approach macro V1 review — 2026-10-01

## Cookbook decision

Read `D:/Documents/Dev/pixellab/COOKBOOK.md`, especially its geometry-before-detail rule and recipes 4, 10 and 11. The Cliff contract is a 2048×1152 Godot region with an unchanged native 688×384 PixelLab district painting at (680,384), 64px terrain cells, high top-down views, and a clear distinction between walkable upper/lower shelves and solid ravine. The blueprint fixes routes and action spacing before art expansion. It is planning evidence, never a runtime texture. New terrain must be reviewed as a representative native-scale asset before producing a mapwide kit. Collision, anchors and canonical interactions are checked in Godot independently of the image.

## Findings and opt-in scene

- `cliff_baseline_full.png` shows the detailed painting as a small rectangle in an otherwise empty 2048×1152 region. The normal Main-host upper audit reaches the inscription, but inspected moving frames show the player crossing the shrine roof and empty sky. The normal Cliff map is unchanged.
- `CLIFF_APPROACH_MACRO_BLUEPRINT_V1.png` fixes the lower shelf, south return, west stair guard, sheltered crevice and upper inscription branch. It marks the original forage anchor (1276,474) on a painted roof and proposes (1300,564) on the ledge.
- `cliff_region_candidate_v2.tscn` inherits the normal map, instances `cliff_macro_topology_v2.tscn`, and moves only the candidate forage anchor. The topology script builds separate lower/upper Polygon2D shelves, four Bézier route meshes, a coarse 32px outside-shelf no-go raster, and a shrine-roof collision shape. Existing catalog actions, state and RNG ownership stay in Main.
- The final roof shape is a 130×100 rectangle centered at (1305,470). A broader version blocked the authored courtyard route; a narrower one allowed the route and stopped the upward roof probe. This local probe does not establish every roof edge or ravine boundary.

## PixelLab terrain trial

PixelLab top-down tileset `ede3ed00-b093-4063-9cb6-e75e7d5b58cb` generated a 64×64, high-top-down ravine/flagstone transition in Pro mode. Source and request settings are preserved in `cliff_wang_trial_v1.json`; the downloaded PNG SHA-256 is `3A859F5547141060045D7D297DAEC22CF24CC8AA2C6511EB857F7A989390A2ED`. The 256×512 sheet contains 25 tiles in a 4×8 grid. Its cliff wall occupies the cell **below** the boundary; runtime tile selection must use `pattern_4x4` and each tile's `bounding_box`, not the Wang name or `original_position` as a sheet coordinate. The trial has a readable lip and strata, but has not been painted beside the master at native camera scale. It is not accepted production art or wired into the candidate.

## Gameplay and visual evidence

- Normal upper audit: `cliff_upper_audit_v1.mp4`, 389 frames at 60 FPS. The clue prompt appears and approach movement leaves state/world RNG unchanged; moving frames expose roof/sky traversal.
- Candidate lower route: `cliff_lower_candidate_v2.mp4`, 1241 frames at 60 FPS. Ordinary input reaches the moving west guard, sheltered crevice prompt and south edge; state/world RNG remain unchanged. This verifies reachability and prompts, not E receipts or battle/resource commits.
- Candidate upper/height route: `cliff_height_gates_v2d.mp4`, H.264 1280×720, 615 frames at 60 FPS (SHA-256 `2A14BC44C122D87BE18F98A317BA2683C823389A2225B48A0E60F94389D1D64D`). Ordinary input reaches the moved forage prompt and inscription clue prompt; an upward hold at the candidate roof stops after 37.11px, a leftward hold at the upper ravine stops after 31.07px, and approach state/world RNG remain unchanged. The clue was available at player foot (1509.07,301.58); no E interaction was performed.
- `cliff_candidate_v2_full.png` and `cliff_height_gate_frame_v2d.png` were inspected. The shelf faces and route ribbons are flat, pale debug geometry. Their scale and edges clash with the fine PixelLab painting, and the painting still has a hard rectangle. These fail production visual admission.
- Godot MCP Pro compiled the topology script and opened the candidate scene during this pass. Native Godot Movie Maker produced the recordings; `ffprobe` confirms the final upper evidence is H.264, 1280×720, 615 frames.

## Next macro slice

Resolve the painting-to-region projection and height contact with one contextual PixelLab trial at native camera scale, then test stairs, shelf corners, roof sides, all seven action receipts, cold Continue and broader regression. Keep the canonical normal map unchanged until both visual and gameplay gates pass. Use PackedScene pieces for independently replaceable cliff face, ledge, route, building and props; retain a separate collision/occlusion contract for each.
