# Eastern Fields runtime environment model

[Editable source and production notes](../../../../../art/eastern_fields_model_v1/README.md).

Current package: core GLB V4, 2026-10-21. Retained revised-art Q8/nativeV2/mediaV2
closed successfully for their exact earlier runtime; details and limits remain
below. The current two-source renderer additionally has Q6's seven fresh related
suites,75cases/3779assertions, with no new import or model-byte change. Bamboo
nativeV2 reciprocal traversal: [NativeV2](E:/Jianghu/evidence/bamboo_continuous_scene_20261021_v1/native_v2/receipt.json) CLOSED PASS: actual Main 5,241 frames / 87.35 s with 25 PNGs / 22 milestones; cold Continue 109 frames / 2 PNGs; independent 640 input 2,281 frames / 13 PNGs / 11 milestones. Inputs are ordinary synthetic keyboard/pointer; no Bamboo Q inspection or battle is claimed.
That new route does not repeat every earlier Eastern-only inspection scenario.
See `godot/game/STATUS.md` for current source and evidence boundaries.

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| `eastern_fields.glb` | 87042004 | `ec05a10d362abb998ee2d5a53edc243be1e7a1dd379279209a0d5ea47195c0fb` |
| `art/eastern_fields_model_v1/eastern_fields_editable_v1.blend` | 57920396 | `4691b13fedc4c06fee8953fb4ceb6e905126503fe9f95a285e76d189e760f6ee` |

Project-authored procedural geometry, vertex palettes and ground bake. The
generated concept is planning-only; no concept pixels, reference video/audio,
generation weights or third-party model are embedded. Blender/tool licences
are separate from artwork rights. This note grants no new MIT/CC0 asset licence.
The separately reused keeper and PixelLab actor assets retain their own records.

## Actual GLB inventory

One `EasternFields` root; 235 nodes, 154 mesh nodes, 154 meshes/primitives,
1,222,037 triangles, three materials and one embedded 4096² JPEG. No camera,
animation, external image URI or glTF extension is used. Direct owners are
`Ground`, `GroundWear`, `RiverBanks`, `Water`, `Cultivation`, `Waystation`,
`StoneBridge`, `FarmBridge`, `Vegetation`, `Details` and `SourceAnchors`.

Cultivation owns eight named crop plots. Waystation contains `NorthHall`,
`WestBarn`, `EastStable`, `SouthShed`, their `Roof_<Owner>`/`Walls_<Owner>` meshes,
three gates, seven wall segments and `PantryLeanTo`. The bridges own
`BridgeDeck_0` and `BridgeDeck_1`. Vegetation contains `Tree_000`–`Tree_059`, each
with matching `Trunk_NNN` and `Canopy_NNN`. Details holds batched cart/roadside
geometry. The keeper building is **not** duplicated in this field GLB; only its
three empty field markers are included.

The embedded JPEG is 736409 bytes, SHA-256
`4b0122ea2b3d9a01ff13e5389a60adda1cd3a579cbddf45cbb3a708153796f14`.
It is a derivative of the authored ground PNG, not that PNG's exact bytes.
Ground is lit PBR, metallic 0/roughness 0.94, without COLOR_0 or emission.
Packaging explicitly sets its linear `baseColorFactor=[0.45,0.45,0.45,1]`
because the Blender exporter omitted the editable image-multiply node.
It also restores static source extras omitted by that export. These are declared
compatibility steps; other material and non-colour payload preservation is
relative to the current float export, not earlier art bytes.

GroundWear's 59 erroneous downward low track quads were removed selectively;
pavers/shrubs remain. All 153 other mesh attribute/index payloads and all node
transforms/hierarchy match core V2 in the independent offline comparison.
Colour packing uses core normalized UBYTE RGBA for 153 accessors, maximum linear
error `0.0019607836124943545` (at most 1/510); added alpha is exactly 255.

## Source binding and authority

Only the authored `tile.qinghe.eastern_fields` exterior uses this environment.
The source plane is 3072×2048; 16 source pixels equal one presentation unit.
Frozen H0 V2 source SHA-256:
`be8b3887db12eb1a1d4f25092d2d3aeb90f4f40a277c940aa308756fb5b83ba0`.
Root/scene extras retain this binding; trees retain their source keys/positions.
Godot translation is `(source_x/16,0,source_y/16)` for all ten field anchors:

| Anchor | Source pixels |
| --- | --- |
| `FieldNW` | `[0,0]` |
| `FieldNE` | `[3072,0]` |
| `FieldSE` | `[3072,2048]` |
| `FieldSW` | `[0,2048]` |
| `TerracedFarms` | `[640,512]` |
| `EscortWaystation` | `[1536,1024]` |
| `IrrigationBridge` | `[2432,1536]` |
| `KeeperCenter` | `[480,1060]` |
| `KeeperDoor` | `[480,1140]` |
| `KeeperReturn` | `[468,1168]` |

`KeeperReturn` marks the preserved body origin; accepted player feet are
`[480,1201]`. All traversable surfaces/bridge decks stay H0. The public source
owns collision, travel, actions, actors, finite pantry and interior portals.
Presentation owns no damage, loot, law, world time, RNG, save or battle admission.
Model meshes do not replace those authorities. Bamboo has its own explicit
authored source/adapter; the17 generic region maps retain their existing
source templates and presentation paths.

## Evidence scope

`CORE_V4_INDEPENDENT_STRUCTURE_V1.json` confirms actual structure, anchors and
semantic payload comparisons; `CORE_COLOUR_PACK_V4.json` binds packing and the
factor/metadata bridge. Their retained external paths are in the source README.
Structural checks and Blender authoring observations are not Godot import,
final art, runtime performance, physical-controller or human-playtest evidence.
NativeV1's6408-frame full trace remains a visual-rework baseline with incomplete
cold/640/media qualification. Revised-art Q8 closed PASS: fresh import,five
compiles,seven whole related suites/85cases/6797assertions. NativeV2 closed PASS:
7474-frame full Main journey,cold Continue and independent640 input. MediaV2
closed PASS: all original frames once at1×,eight complete Edge cues,Chinese
captions and full AV/clock checks. Selected PNG observation is not full-film
viewing/listening,human/controller,performance or final art acceptance. Exact
version/paths and the later documentation-only delta are in the
[delivery](E:/Jianghu/validation/eastern_fields_cohesive_scene_20261021_v1/DELIVERY.md).

Current Bamboo-route still observation retains strong Bamboo/Eastern palette and
brightness discontinuity; the unchanged Eastern package is not new final art
approval. Current evidence and the documentation gate are bound in the
[delivery record](E:/Jianghu/validation/bamboo_continuous_scene_20261021_v1/DELIVERY.md).
