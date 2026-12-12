# Qinghe cliff stone props — 64 px review candidate

This transparent 4×2 atlas contains eight decorative slate, basalt, boulder, and rubble variants for the Qinghe cliff art review.

## Files

- qinghe_cliff_stone_props_64px.png — 256×128 transparent atlas.
- qinghe_cliff_stone_props_64px.aseprite — editable Aseprite source with eight 64×64 slices and a 64×64 editing grid.
- pixel_lab_recipe.json — exact PixelLab Workbench drawing recipe.
- mask_manifest.json — tile cells, palette, provenance, review results, and limits.
- godot/labs/skeleton_lab/demo/qinghe_cliff_stone_props_64px_review.tscn — static Godot review scene, not map runtime.
- godot/reports/next_stage/qinghe_cliff_stone_props_64px_review_20261008.png — scene-owned in-game viewport capture.

## Provenance and checks

- PixelLab Workbench drawing a7b33fbd-169b-4ff0-872d-dacfaf97cf61, created 2026-10-08. The palette was sampled from the existing stone_cliff_wilderness_688x384.png; no source pixels were copied. PixelLab service terms apply.
- Workbench score: 97/100. Lint: 0 errors, 0 warnings, 22 informational findings (small clusters, possible banding, and pillow-shading observations).
- Aseprite MCP 1.2.2 on port 6517 saved eight named 64×64 slices and a 64×64 grid. Its 256×128 PNG round-trip has 0 differing pixels, 10,988 opaque pixels, and nine opaque colors.
- Godot MCP 4.6.2 on port 6510 compiled and ran the static review scene with 0 editor errors. The scene's own ViewportTexture capture is 1280×720 and was inspected directly.
- All recipe geometry stays within its 64×64 cell. check_rng.py and check_lab_boundary.py each reported 0 violations; check_content.py scanned 240 files with 0 violations; check_docs.py found no number mismatches or missing gate sets.

## Limits

This is a review candidate only, without runtime registration or owner art approval. It depicts loose stones, boulders, and rubble. It defines no cliff wall, ledge boundary, collision, passage width, portal endpoint, bridge, route, walkability, or traversal. The blue-gray review backdrop is a presentation mat, not source-backed map geometry. Keep the atlas out of the active encounter catalog until the complete Bamboo Pass art kit is reviewed; B01 geometry and B02 remain closed. No standalone snapshot is changed.
