# Qinghe bridge-approach props — 64 px review candidate

This transparent 4×2 atlas contains eight isolated timber, rope, post, and wet-stone decorations for the Bamboo Pass bridge-approach art review. The pieces do not form a crossing.

## Files

- `qinghe_bridge_approach_props_64px.png` — exact 256×128 transparent PixelLab atlas.
- `qinghe_bridge_approach_props_64px.aseprite` — editable source with eight named 64×64 slices and a 64×64 grid.
- `pixel_lab_recipe.json` — exact PixelLab Workbench drawing recipe.
- `mask_manifest.json` — cells, palette, provenance, review evidence, and limits.
- `godot/labs/skeleton_lab/demo/qinghe_bridge_approach_props_64px_review.tscn` — static review scene, not map runtime.
- `godot/reports/next_stage/qinghe_bridge_approach_props_64px_review_20261008.png` — scene-owned in-game capture.

## Provenance and checks

- PixelLab Workbench drawing `fba927f9-a35d-4037-b918-fe28831bb8d4`, created 2026-10-08. The palette was sampled read-only from the existing farmstead and Qinghe forest-road prop sheets; no source pixels were copied. PixelLab service terms apply.
- Workbench score: 96.6/100. Lint: 0 errors, 0 warnings, 13 informational findings (small clusters, possible banding, and pillow-shading observations).
- Aseprite MCP 1.2.2 on port 6517 saved eight named 64×64 slices and a 64×64 editing grid. The 256×128 PNG round-trip has 0 differing pixels, 8,722 opaque pixels, and nine opaque colors.
- All recipe geometry stays within its 64×64 cell. Godot MCP 4.6.2 on port 6510 compiled and ran the static review scene with 0 editor errors; its ViewportTexture capture is 1280×720.

## Limits

This is decorative art only and is not runtime registered. The props define no connected deck, crossing, wall, inner boundary, portal endpoint, collision, navigation, route, walkability, or traversal. The review backdrop is illustrative and is not source-backed map geometry. Keep the atlas out of the active encounter catalog until the complete Bamboo Pass art kit and source geometry are reviewed. B01 and B02 geometry gates remain closed. No standalone snapshot is changed.
