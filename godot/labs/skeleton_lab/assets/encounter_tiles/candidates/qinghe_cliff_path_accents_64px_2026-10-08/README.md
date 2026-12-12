# Qinghe cliff-path accents — 64 px review candidate

This transparent 4×2 atlas contains eight isolated cairn, slate, fern, reed, shale, moss, scrub, and uninscribed marker props for the Bamboo Pass art review. It is a collection of detached decorations, not a path-transition sheet.

## Files

- `qinghe_cliff_path_accents_64px.png` — exact 256×128 transparent PixelLab atlas.
- `qinghe_cliff_path_accents_64px.aseprite` — editable source with eight named 64×64 slices and a 64×64 grid.
- `pixel_lab_recipe.json` — exact PixelLab Workbench drawing recipe.
- `mask_manifest.json` — cells, palette, provenance, review evidence, and limits.
- `godot/labs/skeleton_lab/demo/qinghe_cliff_path_accents_64px_review.tscn` — static review scene, not map runtime.
- `godot/reports/next_stage/qinghe_cliff_path_accents_64px_review_20261008.png` — scene-owned in-game capture.

## Provenance and checks

- PixelLab Workbench drawing `20a3a0b0-7ad9-4e5e-975d-5cc9b303c325`, created 2026-10-08. Colors were sampled read-only from existing Qinghe cliff and forest-road sheets; no source pixels were copied. PixelLab service terms apply.
- Workbench score: 96/100. Lint: 0 errors, 0 warnings, 12 informational findings (small clusters, possible banding, and pillow-shading observations).
- Aseprite MCP 1.2.2 on port 6517 saved eight named 64×64 slices and a 64×64 editing grid. The 256×128 PNG round-trip has 0 differing pixels, 6,544 opaque pixels, and 12 opaque colors.
- All recipe geometry stays within its 64×64 cell. Godot MCP 4.6.2 on port 6510 compiled and ran the static review scene with 0 editor errors; its ViewportTexture capture is 1280×720.

## Limits

This is decorative art only and is not runtime registered. The uninscribed stone is a standalone prop and grants no route meaning. Nothing in this atlas or its review scene defines a trail, cliff edge, wall, transition, passage, portal endpoint, collision, navigation, walkability, or traversal. The presentation mat is illustrative. Keep this candidate out of the active encounter catalog until the complete Bamboo Pass art kit and source geometry are reviewed. B01 and B02 geometry gates remain closed. No standalone snapshot is changed.
