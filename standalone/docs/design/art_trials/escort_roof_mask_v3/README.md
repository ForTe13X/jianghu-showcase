# Escort V3 ownership blueprint

Date: 2026-10-04. [Editable SVG](ESCORT_V3_LAYOUT_2048x1152.svg) and [rendered PNG](ESCORT_V3_LAYOUT_2048x1152.png) are **diagnostic design evidence only**. Neither file is referenced by a Godot scene or intended as runtime art. The map rectangle is exactly 2048×1152 at one diagram pixel per world pixel, placed inside a 2704×1480 annotated canvas. [The reproducible builder](build_blueprint.py) reads scene coordinates and embeds the existing [V1 landscape](../escort_whole_region_v1/escort_landscape_2048x1152_v1.png) and [approved courtyard](../../../../labs/skeleton_lab/assets/encounter_tiles/escort_yard_wilderness_688x384.png) as visual underlays. It uses Python, CairoSVG 2.9.1 and Pillow 9.3.0; it never launches Godot.

The [one-page design sheet](ESCORT_V3_ONE_PAGE_DESIGN.png) combines the 1:1 world map, three native V2 failure details, player promise and acceptance order. Its [builder](build_one_page.py) uses only this project's own captures. The user-provided gameplay/design videos inform the [reference translation](../../OPEN_WORLD_WUXIA_VIDEO_REFERENCE_2026-10-04.md); their sampled frames are stored outside the Godot project and are absent from both the blueprint and sheet.

**Solid outlines/markers are existing scene geometry. Dashed land polygons and the dotted west road cap show the V3 composition proposal, not an approved route or collision.** The road bands drawn in the blueprint are explanatory strokes around the exact existing Bézier centerlines, not a runtime mesh bake. A later opt-in road trial implements the short west cap and joined road treatment below. The [V3 plan](../escort_roof_mask_v2/ESCORT_V3_MACRO_PLAN.md) specifies the art and gameplay gates.

## Exact input geometry

| Diagram mark | Scene source and coordinate contract |
| --- | --- |
| Yellow courtyard rectangle | Normal [Escort map](../../../../labs/skeleton_lab/screens/encounter/maps/escort_yard.tscn), `EscortYardBackdrop` at `(680,384)`, uncentered 688×384 source; half-open world `[680,1368) × [384,768)`. The original PNG SHA-256 is `FDAD80670254CC301A31C37805BCA741BEB08B69A6E6BE4044F6DCDD7F857782`. |
| B1–B5 red rectangles | [Blockers PackedScene](../../../../labs/skeleton_lab/screens/encounter/maps/components/escort_yard_blockers.tscn): warehouse `[834,1216)×[384,532)`, west wall `[680,826)×[402,674)`, east wall `[1224,1368)×[402,674)`, southwest wall `[680,930)×[688,768)`, southeast wall `[1130,1368)×[688,768)`. These are visualizations of five `RectangleShape2D` bounds, not proposed architecture. |
| West road | [Landscape script](../escort_v1_macro/escort_landscape_v4.gd) `west_route()`: `(1034,830)` out `(-65,22)` → `(790,855)` in `(88,-8)`/out `(-102,0)` → `(505,850)` in `(100,0)`. Core half-width 35, outer half-width 55 world pixels in [V1's road reuse](../escort_whole_region_v1/escort_road_corridors_v1.gd). |
| East road | Same `east_route()`: `(1065,874)` out `(92,18)` → `(1400,840)` in `(-106,26)`/out `(104,-53)` → `(1510,548)` in `(-35,116)`/out `(18,-105)` → `(1530,258)` in `(-12,94)`. Core half-width 31, outer half-width 52. |
| South road | [Terrain script](../escort_v1_macro/escort_terrain_v1.gd) `south_curve()`: `(1024,758)` out `(0,34)` → `(1027,842)` in `(0,-38)`/out `(12,40)` → `(1041,970)` in `(-10,-52)`/out `(8,58)` → `(1056,1152)` in `(0,-54)`. Core half-width 36, outer half-width 52. |
| West tree dots | [V11](../escort_v1_macro/escort_shelterbelt_v11.gd) roots plus [V12](../escort_v1_macro/escort_shelterbelt_v12.gd) extra roots: 41 parsed foot anchors. Dots show centers, not the scaled 24×18 local `WorldProp` footprint or full crown. |
| Golden crop rectangles and green hedges | [V11 crop script](../escort_v1_macro/escort_crop_fields_v11.gd), installed by the V1 whole-region candidate: 27 `96×64` centered crop sprites and eight `96×48` centered hedge sprites. Northern bed centers use origin `(1780,230)`, `3×5`, step `(87,70)`; southern bed `(1785,805)`, `3×4`, same step; odd rows shift +5 X. Their combined sprite bounds are north `[1732,2007)×[198,542)` and south `[1737,2012)×[773,1047)`. Hedge centers are `(1665,675)`, `(1755,676)`, `(1845,678)`, `(1935,684)`, `(1710,1090)`, `(1800,1087)`, `(1890,1082)`, `(1980,1078)`. |
| West wagon, east milestone | Candidate [wagon scene](../escort_v1_macro/escort_region_candidate_v9.tscn) at `(400,880)` with local footprint `Rect2(-44,-18,88,20)`; [milestone scene](../escort_v1_macro/escort_region_candidate_v7.tscn) at `(1600,280)`, scale 0.5, local footprint `Rect2(-16,-12,32,12)`. They are inherited opt-in landmarks, not normal-map props. Normal `Farmstead (1630,880)` and `EasternField (1690,552)` are also marked. |

The V1 landscape source remains byte unchanged, SHA-256 `F9805848C211902FE2DB93F2001B9E32E538DF090FAE4DA6D03BA3A64E62D5F2`. Source painting and V1 landscape are embedded in the SVG only for inspection; editing the SVG cannot change either source file.

## Opt-in V3 road trial

The [Bézier union builder](build_road_union_v3.py) now samples the exact three existing road centerlines and one short west-cap extension. It unions each arm into one alpha mask before applying the undercoat and textured core, so the three-way junction has no stacked arm opacity. The [road contact PackedScene](escort_road_contact_v3.tscn) owns two `MeshInstance2D` visual layers; the [V3 inherited map](escort_region_whole_candidate_v3_road.tscn) suppresses only V2's separate road emitters and instances the new contact. Existing courtyard, landscape, props, actions and collisions remain inherited. The [road receipt](escort_road_receipt_v3.json) records the route samples and widths. This candidate is not wired into normal Main.

Godot MCP Pro validated the contact script, opened the inherited candidate, and reported zero editor errors. [Five aligned native Godot captures](capture_native_v3_road.ps1) and their [visual review](ROAD_V3_REVIEW.md) show a narrower joined junction and a west terminus that blends into the forest. The roof shoulders and ground seam remain, so V3 road is held as a macro trial. The [pixel receipt](native_v3_road_pixel_receipt.json) confirms the north roof view is exactly unchanged from V2.

The later [rear-silhouette composite](escort_region_whole_candidate_v3_composite.tscn) inherits that road scene and applies a new source-coordinate mask without editing the approved courtyard. [Three native Godot views](COMPOSITE_V3_REVIEW.md) show that most old distant-building fragments are removed while the protected roof interiors remain pixel-identical. A brown rear band and hard side contacts persist, so the composite remains opt-in.

The subsequent [south-edge blend trial](GATE_BLEND_V3_REVIEW.md) softens the courtyard's hard bottom cut in an inherited scene. It has five aligned native views and an exact-scene, 503-frame Main-host south-route MP4 with ordinary movement and state/RNG checks. Its rear band, material-scale mismatch, remaining actions and cold Continue still block normal Escort admission.

Two more [exact-scene Main-host recordings](EXACT_SCENE_INTERACTIONS_V3_REVIEW.md) reach the east milestone E narrative and west wagon E forage on separate staged Escort entries. The west run checks the resource receipt, cooldown and matching save. Other actions and cold Continue remain open.

## Actions and capture centers

All action positions come from the normal `ActionAnchors` node in [escort_yard.tscn](../../../../labs/skeleton_lab/screens/encounter/maps/escort_yard.tscn); the candidate lineage inherits them.

| Marker | Existing action ID | World foot position |
| --- | --- | --- |
| A1 | `talk` | `(866,618)` |
| A2 | `explore` | `(966,598)` |
| A3 | `loot` | `(1032,622)` |
| A4 | `engage` | `(1150,596)` |
| A5 | `trail_clue` | `(1530,258)` |
| A6 | `wild_forage` | `(480,850)` |
| A7 | `wild_engage` | `(580,850)` |

The five cyan crosshairs use the exact centers and zooms from the [V2 capture fixtures](../escort_roof_mask_v2/capture_native_v2.ps1): C1 full `(1024,576), 0.30`; C2 north `(1024,415), 0.85`; C3 gate `(1024,812), 1.30`; C4 west `(510,850), 1.30`; C5 east `(1790,440), 1.00`. Each is a native 1280×720 capture target, **not** a world-space camera footprint drawn to scale here.

## Visual review and scope

The rendered blueprint PNG was inspected after moving the west cap, west action and camera callouts apart. Forest, north backdrop and eastern field proposal boundaries remain intentionally loose. They express ownership across the map before pixel-level masks or materials are approved. The later V3 road trial implements only the candidate road treatment described above. The current V1 underlay still has the rejected scale and seam defects documented in the [V1 review](../escort_whole_region_v1/REVIEW.md) and [V2 review](../escort_roof_mask_v2/REVIEW.md); the diagram makes no claim to fix them. Neither the blueprint nor the road trial changes the normal map, older trial, collision, action, save, state or RNG code.
