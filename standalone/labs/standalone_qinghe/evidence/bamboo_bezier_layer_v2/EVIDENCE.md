# Bamboo macro vegetation density V2

Status: candidate-only development composition. The canonical Bamboo map remains unchanged; do not call this visual acceptance of its road/district seams.

## Candidate change

V2 reuses the accepted PixelLab moss/understory surfaces and existing Bamboo/grass sprites after two terrain-generation experiments failed their requested ground role. It keeps the V1 Bézier roads and organic district-edge treatment, then increases seeded grass cover from 800 to 2,200 tufts across six broad patches and adds a third northwest bamboo canopy. Four visible reusable biome `PackedScene`s still own their ground/vegetation presentation; the added canopy includes one new 64×32 trunk collider.

The six cover patches are deliberately kept behind the road and canopy depth layers. The northeast field is expanded to approach the eastern loop while leaving its route corridor clear. This is a layout/density experiment, not a substitute for new production terrain art.

## Visual evidence

- [`macro_density_preview_v2.png`](macro_density_preview_v2.png) — 1280×720 full-map screenshot captured from the Godot MCP Pro runtime. It shows the new contiguous northwest canopy fringe and denser broad grass-cover blocks.
- [`Main-host Bézier route V2`](../bamboo_bezier_curve_route_v2/EVIDENCE.md) — current MP4 and moving-camera stills after the V2 PackedScenes were attached to an isolated normal Main instance.

## Validation and limits

- Godot MCP Pro compiled both V2 GDScript files successfully; playing the preview instantiated all four PackedScenes and rendered the whole map.
- The Main-host actor traversed the V2 layout with ordinary directional input along all five route centerlines and passed the tested connected itinerary. Canonical state hash and world RNG cursors were unchanged.
- The static checker now includes 47 blockers, including the new trunk. Player-collider clearance and the 24px road cores pass across all five curves. The 64px road shoulders still overlap legacy prop/blocker footprints on the district hub, south approach, and east loop. This geometry check is not physics; the movement capture only proves the recorded itinerary.
- The preview and route prove camera-scale behavior for these samples, not all map seams, all interactions, export behavior, or visual sign-off. Keep V2 isolated until the old shoulder overlaps and district contact are reconciled.

## Build and provenance

- `tools/build_bamboo_macro_vegetation_blocks_v2.py` writes the four scenes under `biome_blocks/`.
- `bamboo_bezier_macro_layers_v2.gd` installs those blocks only on the preview/route instance.
- Source pixels are reused from `bamboo_bezier_layer_v1/source/bamboo_moss_ground_tile_64.png` and `bamboo_dense_understory_ground_32.png`, plus the existing `dense_bamboo.png` and `grass_clump_24.png`. No rejected PixelLab terrain output is used.
- Main-host route MP4 SHA-256: `185D61F014FEFC77FF391376C5A7FEDD9B6FFB2506DDA2EEA68C2BEFC13BF733`
- Full-map screenshot SHA-256: `A60923DBE5F83164DE9A6452930D532E6DD1831F230CC6C3C638898FD1B428DD`
