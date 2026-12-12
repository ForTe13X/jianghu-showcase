# Qinghe Bamboo Pass 64 px path connector candidate

This review-only atlas is a 4×4 set of 64 px path masks, with one tile for each north/east/south/west combination. It is a larger, palette-matched connector study alongside the separate 16 px mask prototype. The warm path has modest edge variation and small ground and soil clusters.

## Files

- `bamboo_path_connectors_64px.png` — 256×256 opaque atlas, 4×4 cells at 64×64 px.
- `bamboo_path_connectors_64px.aseprite` — editable Aseprite copy with a 9-color palette and sixteen named 64×64 slices.
- `pixel_lab_recipe.json` — exact PixelLab Workbench drawing recipe.
- `mask_manifest.json` — row-major masks, connection bits, palette, provenance, and review evidence.
- `godot/labs/skeleton_lab/demo/bamboo_path_kit_64px_review.tscn` — static Godot review scene; not part of the encounter runtime.
- `godot/reports/next_stage/bamboo_path_kit_64px_review_20261008.png` — in-game viewport capture of the atlas and a connected cross sample.

## Provenance and checks

- PixelLab Workbench exact drawing `583a9d1c-7924-4f3a-add1-4d595a7177c2`, created 2026-10-08. The drawing recipe is included. Its nine-color palette follows the existing Qinghe 64 px road tile at `res://labs/skeleton_lab/assets/encounter_tiles/qinghe_forest_road_64.png`; the source tile was not edited or copied into this atlas.
- Aseprite MCP 1.2.2 on port 6517 imported the exact 256×256 PixelLab PNG, created the 16 named slices, and saved the editable source. The Aseprite PNG round-trip matched every source pixel.
- PixelLab Workbench score: 93/100. Lint: 0 errors, 0 warnings, 3 informational findings (small edge clusters, horizontal banding, and the full-cell ground background reaching the sheet boundary).
- A static audit checked every mask: all path pixels form one 4-connected component; each set bit reaches the matching edge across the exact x/y span 16–47; all soil flecks stay within the warm path surface.

## Limits

This is a connector-art candidate, not a complete production kit or an owner-approved runtime asset. It supplies no collision, navigation, bridge approach, wetland, field, bamboo-boundary, or source-arena geometry. Its edge continuity is a visual mask check and does not prove walkability. Keep it out of the active atlas until it is reviewed as part of a coherent Bamboo Pass kit. No runtime layout or `standalone/` file was changed.

The atlas is row-major, with tile index equal to its four-bit mask: bit 0=N, bit 1=E, bit 2=S, bit 3=W. A set bit means the warm path visually reaches that tile edge; it does not define collision or navigation.
