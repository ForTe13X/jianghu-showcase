# Qinghe Bamboo Pass — macro layout audit V1

Status: **live-scene audit complete; route redesign still proposed** (2026-09-29).

The audit extracts the instantiated `bamboo_pass.tscn` with Godot 4.6.2. It records all 2,304 terrain cells, the district placement, current props and their collision footprints, and all nine canonical action anchors. The overview image composites the current path and district art with the exported prop textures, then pairs that render with a coordinate view of biome extents and action positions.

![Bamboo Pass live macro layout audit](QINGHE_BAMBOO_MACRO_LAYOUT_AUDIT_V1.png)

## What the live map shows

- All 2,304 32×32 terrain cells use atlas tile `[1, 0]`. The outer region therefore repeats one ground treatment beneath widely spaced, detached prop stamps.
- The live `bamboo_road_detail.png` layer reads as a tall center spine, two large rectangular side loops, and several short stubs. The crossings and squared turns do not yet explain which road is the main route or which branches serve local exploration.
- A detailed 688×384 district painting occupies world rectangle `[680,384]..[1368,768)`. It overlays both the same broad road layer and repeated outer ground; the material and route hierarchy change abruptly at its rectangular edge.
- The four district actions cluster around the painting. The clue sits north on the spine. The wetland forage, field forage, southeast battle and cache sit out in the four outer regions, so they need readable approaches and return links rather than isolated paths to each marker.
- The candidate south approach V2 did reach all 45 scripted movement targets and the herbalist interaction, but its isolated dirt stroke did not solve any of these composition issues. Its scene is no longer instanced by the normal map.

## Macro structure to resolve next

Keep the current catalog anchors and canonical interaction authority. Reconcile the route graph and terrain ownership together:

1. **Primary spine:** one continuous north entrance → clue approach → district hub → south exit route, with clear district entry and exit openings.
2. **West exploration loop:** a legible branch from the hub through bamboo cover and into the wetland forage pocket, returning to the spine without cutting through landmark roots or prop blockers.
3. **East exploration loop:** a hub branch through the field approach and southeast rock pocket, joining back to the southern route with readable sightlines to the battle and cache.
4. **Ground ownership:** one authored ground system across all three routes. Give grass, compacted trail, district clearing, wet soil, field beds and rock transitions explicit bounds and edge contacts; do not use standalone strokes to disguise the current ground seams.
5. **Composition units:** once the map reads at full scale, author coherent biome blocks as reusable PackedScenes with the same 32px overlap rule. Keep actor, action, state, save and world-RNG ownership in their current Main/catalog systems.

This is a topological direction, not approved replacement coordinates. The next deliverable is a route and ownership overlay against the live blocker/action map. Validate its full graph with ordinary movement and its seams in moving 640×360 gameplay frames before making PixelLab path or ground variants. Once that macro gate passes, proceed inward to landmark/biome composition, buildings and furnishing groups, then sprite and prop detail.

## Reproduction and evidence

- [Live audit image](QINGHE_BAMBOO_MACRO_LAYOUT_AUDIT_V1.png)
- [Extracted Godot scene data](QINGHE_BAMBOO_MACRO_LAYOUT_AUDIT_V1.json)
- [Godot extraction script](../../tools/audit_bamboo_macro_layout.gd)
- [Image renderer](../../tools/render_bamboo_macro_layout_audit.py)
- [Rejected south approach V2 gameplay review](../../labs/standalone_qinghe/evidence/bamboo_south_approach_art_v2/EVIDENCE.md)

The scene extraction and preview are planning evidence. They do not certify a redesigned route, visual acceptance, full Bamboo completion, or full-project regression.
