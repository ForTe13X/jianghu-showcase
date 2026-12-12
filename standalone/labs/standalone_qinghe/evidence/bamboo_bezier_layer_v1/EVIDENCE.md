# Bamboo Bezier layers and vegetation density V1

This isolated Bamboo map-instance study adds broad forest-floor and grass-cover regions while keeping the existing detailed district master visible. It is a development overlay, not a replacement for the canonical encounter map.

## Visual evidence

- [`vegetation_full_map_v3.png`](vegetation_full_map_v3.png) — 1280×720 whole-map composition. Shows two irregular forest-floor fills, four detailed bamboo masses, four dense seeded grass patches (800 smaller tufts total), and five curved road ribbons. The hard rectangular edge of the existing district master is still visible.
- [`vegetation_full_map_v4.png`](vegetation_full_map_v4.png) — same composition with the candidate-only organic district edge shader applied. It breaks up and softens the formerly hard rectangle; review it with the [`moving-camera north approach`](../bamboo_bezier_curve_route_v1/district_to_north.png). Some edge contrast remains, so the seam is improved but not signed off.
- [`vegetation_full_map_packed_blocks.png`](vegetation_full_map_packed_blocks.png) — the current 1280×720 preview after converting the four broad zones into reusable biome PackedScenes.
- [`field_approach.png`](field_approach.png) — gameplay frame in dense grass after moderating tuft size for actor/ground readability.
- [`herbalist_talk_receipt.png`](herbalist_talk_receipt.png) — existing E narrative interaction receipt.
- [`bamboo_bezier_layer_v1.mp4`](bamboo_bezier_layer_v1.mp4) — historical Main-host Godot Movie Maker capture from the density pass before the later edge shader and PackedScene extraction, H.264, 1280×720, 30 fps, 1,674 frames / 55.8 seconds. Its driver follows the prior 26-target V56 itinerary, not the new curves; use the separate [`curve-route MP4`](../bamboo_bezier_curve_route_v1/bamboo_bezier_curve_route_v1.mp4) for movement and current block-instance evidence.

## Implementation and validation

`bamboo_bezier_macro_layers.gd` installs the study only on the capture's map instance. It hides that instance's old Terrain and CurvedRoadDetail, then adds a PixelLab ground mesh, four instanced macro-zone PackedScenes, and five textured Bézier ribbon meshes. The zones are `BambooNorthwestForestBlock`, `BambooSouthwestWetlandBlock`, `BambooNortheastFieldBlock`, and `BambooEasternRidgeBlock`. Their inspectable scenes group two irregular forest-floor polygons, four reusable bamboo-mass PackedScenes with trunk colliders, and four seeded grass-cover PackedScenes with 800 smaller tufts total (scales 0.8–1.35). Existing gameplay/state/RNG authorities were left unchanged.

The scene builder is `tools/build_bamboo_macro_vegetation_blocks.py`; generated PackedScenes are in `biome_blocks/`. The capture route was rerun after instancing these blocks; all 352 movement targets still passed.

For the opaque 688×384 district texture, the same installer assigns a new `ShaderMaterial` using `source/bamboo_district_organic_edge_blend.gdshader` only to the candidate map instance. The source PNG and packed canonical map are unchanged; the overlay remains reversible by discarding the instance. The fade is dithered and irregular, reveals the layered terrain underneath, and is tested in both the whole-map preview and a moving-camera Main-host route. It softens the seam but does not yet prove all approaches or visual contacts acceptable.

Godot MCP Pro compiled the macro installer successfully. The historical V1 Main-host capture log reports all 26 old route targets reached and the existing herbalist E narrative displayed, with canonical state hash and world RNG unchanged. Current PackedScene composition and curve-following evidence are in `../bamboo_bezier_curve_route_v1/EVIDENCE.md`. These captures are not a human playtest or broad export signoff.

The static V2 clearance analyzer reports 46 obstacles. Every sampled route has zero player-collider hits and all 24px road cores clear the listed blockers. The 64px texture shoulders overlap some old prop geometry on the district hub, south approach, and east loop; therefore those shoulder overlaps still need composition review against native gameplay movement. This script is a geometric diagnostic, not Godot physics.

## PixelLab and asset provenance

`source/vegetation_asset_provenance.json` records the selected existing terrain tileset, source tile extraction, IDs, and hashes. Runtime bamboo silhouettes reuse the detailed project asset `dense_bamboo.png`. Two generated forest-mass concepts were rejected for runtime scale/style fit and retained as source evidence only. PixelLab is the asset factory; the composition screenshot itself is planning/evidence, not a runtime texture.

Cookbook-guided terrain trials remain rejected and outside runtime: [`flat understory tile review`](source/pixellab_understory_flat_tiles_e0dc38e5/REVIEW.md) records sixteen transparent scatter-like tiles that failed the continuous-ground brief; [`understory transition review`](source/pixellab_understory_transition_4d283651/REVIEW.md) records a cliff-height set incompatible with this flat scene. Both include PixelLab IDs, reference/base tile provenance, and review hashes. No further generation retry is planned until the projection, asset role, and ground-reference assumptions are reconciled.

## Current artifact hashes

- MP4 SHA-256: `6E1ECC147F9A23981514B99BB757BB1F008575BCE3C57E7E540DD4EAAD6147FD`
- Current whole-map PackedScene preview SHA-256: `9E45CE62C8ECD612CB8900783D3A31B47FD934A61724912158C334F27611BAD0`
- Grass gameplay frame SHA-256: `4565FA44F2879E0EBA2DEDFA0BDC315568C6185F10BAEC3AC84A8BC6CE43B9C5`
- Interaction receipt SHA-256: `37AC2A3CF18737817BB4ADBB60192FC74E31C624CE105F2D639F556860E4830E`

