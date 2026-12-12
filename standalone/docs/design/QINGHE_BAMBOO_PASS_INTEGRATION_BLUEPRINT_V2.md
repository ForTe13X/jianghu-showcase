# Qinghe Bamboo Pass — integration blueprint V2

Status: **design and acceptance gate**, 2026-09-23. This supersedes the *visual assembly method* in V1; [V1](QINGHE_ENCOUNTER_REGION_BLUEPRINT_V1.md) still fixes geography, routes, activities, and world hierarchy. [Plan diagram](QINGHE_BAMBOO_PASS_INTEGRATION_BLUEPRINT_V2.svg) uses coordinates, not production pixels. The V1 concept painting is composition reference only. Production art comes from a reviewed PixelLab kit with source IDs and hashes in `PIXELLAB_PROVENANCE.md`.

## Why the current assembly fails

This diagnosis comes from the current native runtime captures, especially [district boundary](../../reports/shots/blueprint_district_transition_v23.png), [wetland](../../reports/shots/blueprint_road_wetland_v23.png), [fields](../../reports/shots/blueprint_road_field_v23.png), and [northwest boundary](../../reports/shots/blueprint_bamboo_northwest_v22.png).

| Current join | Visible failure | Design treatment |
| --- | --- | --- |
| Detailed 688×384 district painting over the repeated 32px outer ground | A high-detail, warmly lit forest and road ends in a low-detail cool green plane; alpha fade exposes both languages | Rebuild the district's **ground and water** on the same terrain system as the region. Preserve the current painting as a composition and lighting reference while replacing it in reviewed blocks. |
| Procedural 11px dirt line against the painted district road | Road width, edge wear, surface detail, and angle change at the join | Author one road vocabulary: walkable compacted center, broken soil shoulders, grass intrusion, junction and bridge contacts. Use the same material inside and outside the district. |
| Self-contained pond, field and rock cutouts laid on plain ground | Each prop brings its own raised island, rim, shadow, and camera angle | Rework these into **terrain patches plus separate objects**. Banks, beds, slopes, and contact dirt belong to ground; boardwalk, crops, rocks, and structures sit above it. |
| Sparse bare bamboo clusters outside a dense painted grove | The forest suddenly becomes empty, with repeated isolated stalk silhouettes | Build a continuous layered forest edge, with varied canopy masses, trunks and undergrowth. Remove radial leaf or petal crowns from approved art rather than covering them with runtime fades. |
| Repeated outer ground under sparse props | Large rectangular areas read as mosaic wallpaper, while individual props read as stamps | Use terrain families with controlled local variation, clustered ecology, and authored transitions. Avoid large per-cell color shifts or mirrored hero objects. |

The V23 technical tests establish route traversal and authority boundaries. They do **not** establish a coherent visual result. The [V23 MP4](../../reports/demo/encounter_bamboo_curved_road_v23.mp4) is the baseline record of the current mismatch.

## Spatial contract

- Frame: 2048×1152 native pixels; planning grid 32×18 at 64px. Runtime terrain may use 32px source pixels at 1:1.
- North–south spine, western bamboo/wetland loop, eastern field/rock loop, clue, forage, patrol, battle, and cache keep their V1 topology and canonical world-tile authority. The present 688×384 district occupies `[680,384]..[1368,768]` until its replacement passes the same checks.
- The gameplay footprint and the visual footprint are separate. Art can be rebuilt in blocks without moving the route graph or changing save/RNG/resource ownership.
- A visible road must agree with the collision-safe route. Bends and intersections need legible shoulders and walkable space, not a floating dirt stroke.

## One visual language

**Camera and scale.** Fixed high three-quarter top-down view matching the current district's characters and roofs. All source pixels render at integer 1:1 scale with nearest filtering. A 24×36 actor remains the human scale ruler. Compare every source object beside that actor before admission. No object may introduce a second horizon or a separate isometric ground slab.

**Material order.** A continuous terrain plane owns soil, grass, road, water, mud, farm beds, and exposed rock. Shore, path and biome transitions are part of that plane. Structures, trees, boards, crop stalks, rocks, flowers and animals are separate objects with transparent pixels and small, consistent contact shadows. Foreground canopy can occlude actors where collision leaves a readable route. HUD markers remain screen/UI symbols rather than painted terrain features.

**Lighting and palette.** Use the district painting's shaded bamboo, muted earth, slate water and warm roof highlights as the art-direction target. Choose one upper-left soft light and one shadow direction for all new PixelLab sources. A working swatch set for prompts and review is deep canopy `#172a27`, mid foliage `#354e3b`, ground moss `#475447`, worn soil `#765b3e`, wet soil `#4d473d`, water slate `#3c5a62`, warm light `#b49a6b`. These are **targets**, not a tint filter or a claim that the existing pixels use exact values. Reject sources that need a global tint to appear related.

**Texture rhythm.** Reserve sharpest contrast for the district, actors, important entrances and one feature per optional pocket. Ground variation is low-frequency and irregular; small leaves, pebbles and flowers are clustered where soil and moisture justify them. Several quiet areas must remain readable. Forest cover is dense at the northwest border, open at two entrances, and thins gradually near paths. Wetland greens deepen toward water; cultivated geometry is regular only inside fields; rocks become denser toward the southeast boundary.

**Edges.** Every neighboring block shares a 32px internal overlap for review. Its final export uses one ownership mask per material, so pixels are never alpha-blended between unrelated whole-scene paintings. Grass↔road, grass↔mud, mud↔water, grass↔field, and soil↔rock each need 3–5 edge variants plus corners/junctions. Edge variants carry the same palette, shadow and pixel density on both sides. Do not hide an incompatible join with a wider fade.

**Object admission.** Review each prop at native scale on all relevant surfaces and beside the actor. It must have the correct view angle, grounded base, light/shadow direction, no unexplained petals or radial foliage, and no opaque/raised background island. Record its source, edit history, dimensions and hash. Rework or retire the existing pond/field/cache/forest assets if they fail; their presence in the current catalog does not grant automatic admission.

## Block layout and order

The [diagram](QINGHE_BAMBOO_PASS_INTEGRATION_BLUEPRINT_V2.svg) marks conceptual ownership; blocks overlap at their margins. Coordinates are native world pixels, `[x0,y0)..[x1,y1)`. These are art work packages, not new gameplay zones or screen transitions.

| Block | Rect | Visual work | Dependency / review frame |
| --- | --- | --- | --- |
| 0 — shared kit | Global | Palette, camera/scale card, ground/road/water/soil/rock edge atlas, 2–3 matched vegetation and contact-shadow variants | Provenance and native-scale source sheet; no full map placement yet |
| 1 — district west interface **style proof** | `[512,320)..[960,704)` | One continuous 640×360 camera composition straddling the old west edge: bamboo mass, the nearby west loop, district ground, one rock/structure, actor | First vertical slice. Compare source and live composite at native zoom. Solve the difficult join before extending it. |
| 2 — central district | `[640,352)..[1408,800)` | Rebuild shared ground, water/road junction and retained landmark silhouettes from the old painting; keep actor/action anchors | Requires block 1 acceptance. Test four sides and bridge approach. |
| 3 — northwest bamboo | `[0,0)..[704,704)` | Dense layered forest, two entrances, patrol cover, west loop and transition into district | Requires accepted forest/road edges. Review west and north route frames. |
| 4 — southwest wetland | `[0,640)..[704,1152)` | Bank, marsh, reed gradation, low boardwalk, forage spur, forest-to-wetland ecotone | Requires accepted water/mud edges. Review road→boardwalk→bank in one frame. |
| 5 — east fields | `[1344,0)..[2048,672)` | Farm beds integrated into soil, hedgerow, cottage/field gate, forage, east loop | Requires accepted field/road edges. Review district→field approach. |
| 6 — southeast rocks | `[1344,608)..[2048,1152)` | Rock slope as continuous terrain, camp approach, cache, pines, road intersection | Requires accepted rock/soil edges. Review sightline and cache approach. |
| 7 — connective passes | Remaining corridors plus overlaps | North/south exits, both loops, intersections, forest/wetland/field/rock cross-block seams | Requires blocks 2–6. Full route tour and LOD comparison. |

The first style-proof rectangle deliberately overlaps the current district. Its review camera is centered near `(710,500)`, so it includes the old seam and enough outer terrain to expose mismatches. Final exact artwork bounds may move within the 32px overlap; gameplay coordinates remain fixed.

### First build card: block 1 west interface

| Surface / object | Required contact in the proof | Failure to reject |
| --- | --- | --- |
| Common ground | Moss, compacted soil and district clearing use one authored plane across `x=680` | Old master grass appears through a fade, or repeated 32px cells form a checkerboard |
| Road | The west loop remains outside the dense district grove and has worn shoulders; its route stays legible beside the district | A uniform line appears to enter the painted forest where no walkable connection exists |
| Bamboo | A dense back layer, irregular trunks, and low undergrowth frame the route while preserving the entrance | Isolated bare stalk stamp, radial leaf/petal crown, or canopy with a second light direction |
| Grounded object | One rock or small structure shares the ground's perspective and contact shadow | Opaque raised island or cutout base interrupts the terrain |
| Actor and marker | Actor fits the doorway/trees and remains readable on approach; one clue/forage icon can be recognized | Scale jump, blocked movement, or markers dominate the landmark |

Create this as a **development preview** with the old and candidate versions at the same camera coordinates. Keep the candidate out of the normal playable composition until the west interface and its adjoining district ground can be cut over together. Each later block replaces a complete camera-visible join; avoid shipping a checkerboard of old and new art during migration.

## Per-block delivery gate

1. Make a small grayscale/value and palette composition over the block rectangle, using V1's geography and the adjacent accepted edge as constraints. Review it in a 640×360 camera crop and 2048×1152 plan view.
2. Produce only the needed PixelLab terrain and object variants; save source IDs, dimensions, hashes and any manual edits. Present a native-size contact sheet before admitting art to runtime.
3. Assemble the block with explicit material ownership and transparent props. Inspect every shared edge at 1:1 and the main approach in motion. A prop whose own terrain slab is visible fails.
4. Check collision and route alignment, exits/loops where touched, actor scale, landmark read, and at most two competing action markers per camera frame. Repeat existing state/RNG tests when runtime changes affect traversal or actions.
5. Save one clean screenshot of the accepted block, one seam close-up, and a short collision-enabled MP4 showing entry and exit. Record what is still provisional. Only then use its edge and palette as the neighbor's reference.

**Stop/revise conditions:** a visible rectangular seam at native zoom; a second light direction or perspective; a self-contained raised prop island; wallpaper-like repeated patches; a road that visually misses its walkable corridor; or a camera frame without a clear next route. A passing code suite does not override these visual failures.

## Near-term slices

1. **Art contract and gate kit:** contact sheet for common ground/road/water/vegetation, including examples that fail the current kit. Review palette, angle, scale and shadow together.
2. **West interface style proof:** build block 1 and replace the painted/atlas interface in that one camera span. Capture a before/after image and a short crossing MP4. This is the go/no-go for the rest of the region.
3. **District core:** move the district onto the common ground/material system while preserving landmarks and action positions.
4. **West ecology:** forest and wetland blocks with the loop, controlled foliage density, wildlife, flowers and forage.
5. **East ecology:** fields and rocky slope with integrated ground, satellite structures, camp/cache sightline.
6. **Whole-region connective pass:** author the route contacts and four-way joins, tune density and LOD, run traversal/authority checks, record a full map tour.

The same method can later inform the other five encounter biomes, but each receives its own composition and art kit. A successful Bamboo Pass block is an edge and process template, not a reason to scatter its props into unrelated scenes.

## First style gate result

The [V24 art audit and PixelLab trials](../../reports/demo/bamboo_integration_style_gate_v24.md) rejected a repeated 96px ground tile and a raised-lip connected path tileset. A 32px-overlap forest extension is closer to the existing district at native scale, but covers only a strip and remains a source study. Block 1 stays open until the nearby loop road, both strip ends, camera frame and collision can be reviewed together.

The [V25 camera gate](../../reports/demo/bamboo_block1_camera_gate_v25.md) showed why independent 256px strip generation still creates horizontal bands. A full-bleed PixelLab 640×360 scene now serves as the Block 1 **composition target**: one lighting/palette/road/forest reference at actor scale. An isolated Godot preview records a bounded north–south walk on that art. This is not normal encounter integration: the corridor is simplified, the trees are baked into the source, canopy occlusion is absent, and neighboring edges are unjoined. Block 1 stays open until those contacts and collisions pass review.

The [V26 route gate](../../reports/demo/bamboo_block1_route_gate_v26.md) adds a source-art overlay of the preview's narrow walk corridor and two solid forest zones, plus a new native traversal capture. A foreground copy of the baked canopy failed the depth review and was removed. The next art deliverable must be a transparent canopy/trunk pair before Block 1 can claim occlusion or per-object collision.

The [V27 layer card](QINGHE_BAMBOO_BLOCK1_LAYER_CARD_V27.md) admits one transparent PixelLab canopy **to the isolated preview only** after rejecting a red radial-crown trial. The crossing shows a small foreground overlap without moving the road centerline. The trunk is still baked into the backdrop; the block requires a clean ground/trunk separation and a west-to-district join before normal encounter admission.
