# Qinghe Bamboo Pass — macro composition V2

Status: **planning proposal; no runtime map or gameplay coordinates changed** (2026-09-29).

![Macro composition proposal](QINGHE_BAMBOO_MACRO_COMPOSITION_V2.png)

This re-frames the Bamboo map from its full 2048×1152 composition. V56 reaches all 26 recorded region targets and the herbalist interaction, but the live capture still reads as a long orthogonal road over repeated ground, with biome props detached from their landscape. Reachability is established; the region's visual layout is not.

## Whole-map direction

- Preserve the four district anchors, north clue, wetland forage, field forage, patrol and cache at their current catalog positions.
- Make the district's painted trail the center hub. Fit a piecewise cubic Bézier route to its actual walkable curve at native scale before connecting outside routes.
- Replace the rectangular road hierarchy with one readable north–south route and two rounded exploration circuits. Keep the west loop through bamboo and wetland; let the east loop join field, patrol and cache approaches.
- Give northwest forest, southwest wetland, eastern fields and southeast rocks continuous material ownership. Ground beds, shore and exposed stone belong to the terrain layer; props sit on top with authored contact footprints.
- Remove the single repeated outer-ground treatment only as each connected block has a reviewed PixelLab replacement and its edge contacts pass.

The lines in the diagram are deliberately provisional. They do not mean collision clearance, painted-road alignment, or moving-camera continuity have passed. The district entrance and exit need to follow the visible trail and clear the actual roots, logs, pavilion and stone bases.

## PackedScene composition

Godot's [instancing practice](https://docs.godotengine.org/en/stable/getting_started/step_by_step/instancing.html) fits this scale: compose the map from visible, reusable areas rather than one flat list of dozens of objects. Build the 2D surface as ordered layers: base ground mesh, biome material meshes, Bézier road and shoulder ribbons, Y-sorted prop/actor scenes, and foreground canopy. Water banks and contact dirt belong to the material geometry; collision footprints stay with the relevant instances. The target tree is:

```text
Main
└─ Encounter host
   └─ BambooPass.tscn
      ├─ TerrainAndRoutes
      ├─ DistrictCore.tscn
      ├─ NorthwestForest.tscn
      ├─ SouthwestWetland.tscn
      ├─ EasternFields.tscn
      ├─ SoutheastRocks.tscn
      └─ CatalogActorsAndAnchors
```

This is a composition target, not a request to blindly nest every node. A biome block should contain the ground mesh, visible structures/vegetation and their collision footprints that move together. Shared route meshes and the tile's action anchors remain easy to inspect at the map level. Main and the existing encounter catalog continue to own actions, saves, world state and RNG; zone scenes own presentation and collision geometry only.

## Macro-to-micro gates

1. Lock the whole-map material and route ownership against the real district road and all current blockers.
2. Build the first connected route/ground/forest contact with existing PixelLab sources where they fit; generate only missing art through PixelLab and record source IDs/hashes.
3. Review the block at native 640×360 gameplay scale and move through both adjoining seams with collision enabled.
4. Save that block as a reusable PackedScene after its ground, visible props and contact footprints are coherent.
5. Continue through wetland, field and rocky regions, then return for building, furniture, sprite and prop detail.

## Fixed source facts and limitations

- The live map is `2048×1152`; the district master is `688×384` at `[680,384]`.
- The runtime catalog currently exposes nine canonical Bamboo actions. Their positions are copied into the proposal data: `QINGHE_BAMBOO_MACRO_COMPOSITION_V2.json`.
- The V56 MP4 and stills are in `labs/standalone_qinghe/evidence/bamboo_v56_region_to_herbalist/`.
- V56 proves input-driven target reachability and state/RNG stability for its recorded sequence. It does not approve this map, prove continuous road-following, or certify exports.
- The diagram uses the live map render for reference only. It is not a runtime texture.

Rebuild the diagram with `python tools/render_bamboo_macro_composition_v2.py`.
