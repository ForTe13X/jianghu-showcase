# Qinghe East Fields crop atlas — 64 px review candidate

This transparent 4×2 atlas contains eight decorative 64×64 field-bed variants: seedlings, ripe grain, harvested stubble, leafy vegetables, vertical seedlings, wildflower margin, a mixed field edge, and grain sheaves.

## Files

- `qinghe_east_field_rows_64px.png` — 256×128 transparent atlas.
- `qinghe_east_field_rows_64px.aseprite` — editable Aseprite source with eight named 64×64 slices.
- `pixel_lab_recipe.json` — exact PixelLab Workbench drawing recipe.
- `mask_manifest.json` — cells, palette references, provenance, checks, and limitations.
- `godot/labs/skeleton_lab/demo/qinghe_east_field_rows_64px_review.tscn` — static Godot review scene; not part of map runtime.
- `godot/reports/next_stage/qinghe_east_field_rows_64px_review_20261008.png` — 1280×720 in-game viewport capture of the atlas and an illustrative field composition.

## Provenance and checks

- PixelLab Workbench exact drawing `c4ac32cf-825a-4752-a87d-d48da700044c`, created 2026-10-08. The twelve-color palette adapts colors from the existing Qinghe forest-road and farmstead art; neither source image was copied into the atlas. PixelLab service terms apply.
- PixelLab Workbench score: 93/100. Lint: 0 errors, 0 warnings, and 3 informational findings (small clusters, repeated row banding, and the combined atlas silhouette).
- Aseprite MCP 1.2.2 on port 6517 imported the source PNG, created eight named slices, and saved the editable source. The PNG export round-trip matched every source pixel at 256×128 with twelve opaque colors.
- Godot MCP 4.6.2 on port 6510 rescanned and ran the review scene. The scene's in-game `ViewportTexture` capture is 1280×720 and was inspected directly; no separate MCP screenshot request was made.

## Limits

This is a review candidate only, without owner approval or runtime registration. It contains no crop interaction, harvest rule, collision, navigation, walkability, travel route, or authoritative field boundary. The scene's green backdrop is an illustrative color block, not source-backed map geometry. Keep the atlas out of the active encounter catalog until it is reviewed as part of the complete Bamboo Pass kit. No `standalone/` file was changed.
