# Qinghe Bamboo Pass path-mask candidate

This is a review-only 16 px path atlas prepared against the Bamboo Pass blueprint. It supplies all 16 orthogonal N/E/S/W connection masks so straight paths, corners, dead ends, T-junctions, and crossings can be composed without whole-cell staircase turns.

## Files

- `bamboo_path_masks_16px.png` — 64×64 RGBA atlas, 4×4 cells, 16×16 px per cell.
- `bamboo_path_masks_16px.aseprite` — editable Aseprite copy with one named 16×16 slice per mask.
- `pixel_lab_recipe.json` — PixelLab Workbench drawing recipe and provenance.
- `mask_manifest.json` — row-major mask IDs, edge bits, and atlas rectangles.
- `godot/labs/skeleton_lab/demo/bamboo_path_kit_review.tscn` — Godot-only visual review scene; it does not launch from the project menu or enter the encounter runtime.

## Provenance

- PixelLab Workbench drawing `c0e36c99-8512-46b1-a92e-a49e931aa045`, with final in-cell mask revision `08106e98-986a-4624-9701-753584ea9b91` on 2026-10-08.
- Palette sampled from the already reviewed Qinghe Town V3 16 px grass/dirt tileset `5dcee0fd-cd1b-40fa-9874-9163d55069be` (`#74B218` grass and `#B99663` earth, with its existing supporting tones). The original tileset remains unchanged.
- The path geometry was authored as exact in-cell pixel masks in PixelLab's free Workbench. PixelLab generation credits were unavailable in this session, so this is hand-authored review art, not a generated or approved production kit.
- Aseprite MCP 1.2.2 on port 6517 added 16 named slices and saved the editable copy.
- PixelLab Workbench scored the final sheet 98.2 with six colors. A local image check confirmed all 64 edge-center samples match the mask bits and all reciprocal edge profiles match.

## Limits

This is the path-connector portion of a future kit, not a complete coherent biome set. Bamboo boundary props, wetland reeds/boards, field details, cliff/bridge approaches, and clue/forage/cache markers still need review. The atlas does not define collision, navigation, terrain transitions, or source arena geometry. The Godot scene is a static presentation and edge-connectivity check; it does not prove walkability. The runtime encounter layout and `standalone/` are untouched. Keep this candidate out of the active atlas until the owner reviews a coherent kit.

The atlas uses bit 0=N, bit 1=E, bit 2=S, bit 3=W. Tile index equals the four-bit mask; the PNG is ordered row-major from 0 through 15.
