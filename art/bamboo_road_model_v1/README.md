# Bamboo Road editable environment

2026-10-22 ground refinement candidate. Open `bamboo_editable_v1.blend`, scene
`JH_Bamboo_Continuous_V1`. Named geometry, vertex palettes, active ground materials
and three packed 4096² atlases remain editable. The original keeper building is
imported separately; the retained factory scene is excluded from the runtime GLB.

## Geometry and authority

The unchanged H0V6 source is
`E:/Jianghu/design_review/bamboo_continuous_scene_20261021_v1/LAYOUT_PROPOSAL_H0_V6.json`,
SHA-256 `4c69bb04f64aa41c215328a9690023dabf521842c6673f13002a327ce59eda7b`.
Its3072×2048 source uses16pixels per presentation unit, Blender
`(x/16,-y/16,height)` and Godot `(x/16,height,y/16)`; these are not world metres.
The root metadata and29 anchors retain the source binding. Physical layout,
walkableH0, routes, buildings, actors, interactions and game authorities are unchanged.

This visual refinement removes140 local decorative quadrilateral stones, adds34
low leaf/stone clusters and replaces160 visual pavilion paver boxes (960faces)
with a two-triangle stone surface in the exact source floor rectangle. All1260
nonfloor pavilion faces, columns and benches are preserved. Ground and floor
use uniqueUV0 albedo/normal/roughness atlases. No terrain costs or height rules
were added. The current rich-world Bamboo realtime route consumes the same
source compiler; older InventoryV1 consumers retain their compatibility route.

## Materials and rights

Geometry, vertex colours and the original macro ground paint are project-authored.
Two selected Poly Haven materials are [CC0 assets](https://polyhaven.com/license):

- [brown_mud_leaves_01](https://polyhaven.com/a/brown_mud_leaves_01), Rob Tuytel.
- [monastery_stone_floor](https://polyhaven.com/a/monastery_stone_floor), Amal Kumar.

Their six selected2K diffuse/OpenGL-normal/roughness source maps were downloaded
and verified against official API sizes and MD5s; local SHA-256s and exact source
URLs are in [the download receipt](E:/Jianghu/design_review/bamboo_ground_refinement_20261022_v1/cc0_sources/download_receipt_v1.json).
The derived4K maps combine those details with the original macro hues through a
bounded organic mask. Soil normal strength varies from0.13–0.35 with wear; stone
uses0.32 before baking. Exported normal/roughness factors are1 and metallic0.
Byte encoding has quantization error.
Only the cited source assets are CC0; this does not relicense all project artwork,
actors, keeper assets or Poly Haven website content. No Tripo generation or fees
were used. Concept images remain planning-only and are not sampled as assets.

## Saved sources and export

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| Portable editable source in this directory | 70194140 | `7476677910a69d9b61d7ab34c938c2deaf106db9adeabe52326e94836528cf77` |
| Preserved full authoring source | 146278964 | `bcb8ab6f713fd29183c9029755dac1db834f62c9c11b026ac7320b79d44f076d` |

Full source: `E:/Jianghu/design_review/bamboo_ground_refinement_20261022_v1/blender/bamboo_surface_cc0_candidate_v6.blend`.
The portable derivative removes only unreachable material nodes, zero-user owned
materials/images and one unused pavilion material slot. Active graphs, packed
atlases, geometry/UVs/colours/transforms and anchors were checked unchanged.
Full-source maps and rejected candidates remain externally preserved.

Frozen producers under `E:/Jianghu/tools/bamboo_ground_refinement_20261022_v1/`
include `refine_ground_v6.py`, `export_ground_v1.py`, `export_ground_raw_v2.py`
and `pack_ground_v1.py`; their receipts pin the actual files and prior helpers.
ExportV2 temporarily triangulates118 Ground ngons to export positive aligned
TANGENT attributes, then removes its modifier without saving or changing source
geometry. The floor also has tangents. The packer converts only eligible colour
accessors, with maximum linear error at most1/510. These external producers are
not a portable one-command rebuild.

## Verification state

Actual Blender authoring renders, raw-export/core checks, a new cold Godot import
and three whole affected suites (20 cases) passed. Independent imported-material
readback confirmed the two materials, UV0,4K maps and tangents. A subsequent
presentation-only grid repair passed three compiles and two whole consumer suites
(19 cases, overlapping the earlier Session suite); it reused the exact cold cache.
These are scoped checks, not full regression.

Two fresh actual-Main runs at1280×720 and640×360 each recorded949 frames and13
original PNGs. Canonical milestones and world hashes match the prior formal
baseline. Root viewed six originals and two captioned film samples: both grid
axes, actor feet, queue and draft remain readable in those stills. The31.63-second
film retains every original frame once at1×, with four complete Edge utterances
and an external caption band;640 is unscaled and centred. Full AV and clock
checks passed; native PCM is zero, so audio is narration only.

[This delivery](E:/Jianghu/validation/bamboo_ground_refinement_20261022_v1/DELIVERY.md)
links the exact qualification, native/media, visual review and commit binding.
Roof dominance, schematic herb beds and declared static fallbacks remain.
Full battle/cold restore were not rerun; human/controller feel, performance/LOD,
whole-film watching/listening, ASR and final art are not accepted. Earlier
[camera](E:/Jianghu/validation/bamboo_camera_framing_20261022_v1/DELIVERY.md) and
[scene](E:/Jianghu/validation/bamboo_continuous_scene_20261021_v1/DELIVERY.md)
records retain their earlier revision limits. Exact runtime pins belong in the
[asset manifest](../../godot/labs/skeleton_lab/assets/bamboo_road_model_v1/ASSET_MANIFEST.md);
current progress in [game status](../../godot/game/STATUS.md).
