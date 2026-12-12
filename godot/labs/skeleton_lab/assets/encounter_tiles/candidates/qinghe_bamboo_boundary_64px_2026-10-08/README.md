# Qinghe bamboo boundary atlas — 64 px review candidate

This transparent 4×2 atlas has eight decorative 64×64 bamboo and foliage variants for the Bamboo Pass art review.

## Files

- `qinghe_bamboo_boundary_64px.png` — 256×128 transparent atlas.
- `qinghe_bamboo_boundary_64px.aseprite` — editable Aseprite source with eight named slices.
- `pixel_lab_recipe.json` — exact PixelLab Workbench drawing recipe.
- `mask_manifest.json` — tile cells, palette, provenance, review findings, and limitations.
- `godot/labs/skeleton_lab/demo/qinghe_bamboo_boundary_64px_review.tscn` — static Godot review scene, not map runtime.
- `godot/reports/next_stage/qinghe_bamboo_boundary_64px_review_20261008.png` — scene-owned in-game viewport capture.

## Provenance and checks

- PixelLab Workbench drawing `163435dc-08d1-4e82-8268-09c588db9dcd`, created 2026-10-08. Existing bamboo-grove and Qinghe forest-road art informed the palette only; their pixels were not copied.
- Workbench score: 83/100. Lint: 0 errors, 4 warnings, 23 informational findings. The warning output identifies 11 isolated one-pixel accents in the fallen-culm and new-shoot variants; these details are intentional but remain reported. Informational findings include small clusters, possible banding, and pillow shading.
- The raw asset URL returned 404. The candidate PNG was reconstructed from 32 non-overlapping 32×32 Workbench crop responses with their exact color legends, without resampling; Aseprite round-trip checks compare against this assembled PNG.
- Aseprite MCP 1.2.2 on port 6517 saved eight named 64×64 slices and a matching 64×64 editing grid. Its 256×128 PNG round-trip has 0 differing pixels, 8,167 opaque pixels, and eight opaque colors.
- Godot MCP 4.6.2 on port 6510 compiled and ran the static review scene with 0 editor errors. The scene's own `ViewportTexture` capture is 1280×720 and was inspected directly.

## Limits

This is a review candidate only, without owner approval or runtime registration. Its foliage does not encode a bamboo wall, passage width, inner wall, portal endpoint, collision, navigation, walkability, route, or traversal proof. The composition shown in the review scene is illustrative only. Keep the atlas out of the active encounter catalog until the complete Bamboo Pass kit has been reviewed. The B01 source-geometry gate and B02 gate remain closed. No `standalone/` file is changed.
