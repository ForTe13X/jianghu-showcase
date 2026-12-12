# Qinghe wetland prop atlas — 64 px review candidate

This transparent 4×2 atlas contains eight decorative wetland props, each on a 64×64 cell. The palette has twelve colors adapted from the existing Qinghe forest-road and woodland-pond tiles.

## Files

- `qinghe_wetland_props_64px.png` — 256×128 transparent atlas.
- `qinghe_wetland_props_64px.aseprite` — editable Aseprite source with eight named 64×64 slices.
- `pixel_lab_recipe.json` — exact PixelLab Workbench drawing recipe.
- `mask_manifest.json` — cell names, palette, provenance, review evidence, and limitations.
- `godot/labs/skeleton_lab/demo/qinghe_wetland_props_64px_review.tscn` — static Godot review scene; not part of the map runtime.
- `godot/reports/next_stage/qinghe_wetland_props_64px_review_20261008.png` — 1280×720 in-game viewport capture of the atlas and an illustrative color-block composition.

## Contents

The cells are four reed clusters (sparse, broadleaf, cattail, and leaning), horizontal and vertical board props, a diagonal stepping-stone prop, and water-ripple marks. The review scene places them over a flat-color pond shape to check palette fit and separation at environment scale.

## Provenance and checks

- PixelLab Workbench exact drawing `c9970774-4197-44ee-b67a-20cfc9efd020`, created 2026-10-08. The twelve-color palette adapts colors from `res://labs/skeleton_lab/assets/encounter_tiles/qinghe_forest_road_64.png` and `res://labs/skeleton_lab/assets/encounter_tiles/biome_props/woodland_pond_192x144.png`; those source images were not edited or copied into this atlas. PixelLab service terms apply.
- PixelLab Workbench score: 93/100. Lint: 0 errors, 1 warning, and 5 informational findings. The warning reports 81 isolated one-pixel accents across thin reed stems/leaves and broken ripple glints; enlarged inspection shows these as intentional narrow details.
- Aseprite MCP 1.2.2 on port 6517 imported the source PNG, created eight named slices, and saved the editable source. An Aseprite PNG export round-trip matched every source pixel at 256×128 with twelve opaque colors.
- Godot MCP 4.6.2 on port 6510 rescanned the project and ran the review scene. Its own in-game `ViewportTexture` capture is 1280×720. The Godot MCP screenshot request timed out; the saved scene capture was inspected directly.

## Limits

This is a visual candidate only, without owner approval or runtime registration. The flat-color pond is a review backdrop, not source-backed map geometry. No collision, navigation, walkability, bridge connection, traversal, battle arena, or world-map behavior is represented or proven. Keep the atlas out of the active encounter catalog until it is reviewed as part of the complete Bamboo Pass kit. No `standalone/` file was changed.
