# Eastern Fields keeper-hut editable source

Procedural material candidate, 2026-10-21. The editable source stays outside `godot/`
to avoid automatic Blender import. Runtime qualification is recorded separately.

## Packaged files

| File | Bytes | SHA-256 |
|---|---:|---|
| `keeper_hut_editable_material_v1.blend` | 448542 | `7b046bb2a862297623dc4b04b48d50d861d18eae746eda8a33af064f636908b1` |
| `../../godot/labs/skeleton_lab/assets/keeper_hut_model_v1/keeper_hut.glb` | 26346476 | `aded7a20a2f838ca78dcd8d99f594ea2d643e8e7c45d4c9749ec0ec893a0868b` |

The blend is a **datablock library**. In Blender, use **File → Append → Scene →
`JH_KeeperHut_RuntimeMaterial_Editable_V1`**. It contains editable geometry,
procedural shaders and an inspection stage. It is not a conventional startup
project; opening a library directly can show an empty scene. Cold append was
checked explicitly; no fake-user normalization was performed after loading.

## Authorship and reference use

Geometry, shader graphs and baked PBR maps are project-authored procedural work.
The retained external lineage is the V4 study and its builders, the unified-gable
material pair V2, `runtime_material_v1.py`, then the explicit three-ramp
`adjust_wood_contrast_v1.py` revision selected for baking. Source geometry, UVs,
corner normals, transforms, doors/windows, props and twelve anchors remained
unchanged during these material revisions.

A local FLUX.2-klein-4B reference edit supplied lighter roof/plaster and wood/stone
value direction. Its pixels were not sampled, projected or embedded in shaders,
maps or the GLB. Generated changes to vessel shapes and stone piers were not
adopted. The reference PNG, model weights and generation runtime are excluded from
this package. No reference video/audio content is included.

Asset authorship is separate from software licensing. This is an owner-authored
project asset; this note does not relicense it as MIT or CC0. The repository's
`tools/asset_prep/LICENSE` covers its preparation software, not this model or all
external Blender scripts. Blender's GPL applies to Blender software rather than
the artwork made with it ([official artwork/licensing explanation](https://docs.blender.org/manual/en/4.0/getting_started/about/license.html)).
The locally used FLUX weights carry Apache-2.0; that software/model licence is
not an asset licence for the packaged geometry or maps. Existing PixelLab assets
and their rights remain separate.

## Presentation binding

The existing Eastern Fields prop is **守路人小舍**, not a new warehouse service.
The sole eligible instance is `tile.qinghe.eastern_fields` exterior
`region_props[0]`. Source X is east/right and Y is south/down. Source visual rect
is `[384,960,192,176]`; filled collision base is `[402,1004,156,112]`; depth anchor
is `[480,1118.4]`, door hotspot `[480,1140]`, and return body origin `[468,1168]`.

Sixteen source pixels map to one presentation model unit around base center
`[480,1060]`: Blender `(dx/16,-dy/16,height)`, Godot/glTF
`(dx/16,height,dy/16)`. This is a presentation mapping, not authored world metres.
Twelve named source anchors are retained. The source geometry signature is
`d9f57a03764153beb3b3b5f44de28581f64d0558bf2aa8b40a260e9d066739b3`.

The runtime derivative has five mesh owners, eight primitives, three material
classes and 124340 triangles, grouped as `Roof`, `Walls`, `TimberFrame`, `Doors`,
`ExteriorDetails`, and `SourceAnchors`. It triangulates/aggregates the source and
uses a new atlas UV. Three 4096² PNG maps are embedded in the GLB; no external
image URI is required. Source UV preservation does not mean atlas UV identity.

Model meshes create no collision, navigation, NPCs, services, loot or persistent
facts. Existing collision remains independent. The door still accesses the
separate keeper room through its existing hotspot; a model doorway does not add
continuous traversal. The shared `house_granary.png` and its other consumers
remain unchanged and provide the visual fallback. The scoped seam is documented
in `godot/labs/skeleton_lab/CONTRACT.md` under the keeper-hut section.

## Evidence and limits

External evidence is retained under
`E:/Jianghu/design_review/keeper_runtime_material_20261021_v1/`:

- `runtime_atlas_v1/stage_18_export.json` — actual bake/export structure,
  SHA-256 `5d5580fe81b6e95173052630b32595223d0d07a524068834cb4d09b9be0f6235`.
- `material_roundtrip_v1/state.json` — decoded/imported GLB comparison,
  SHA-256 `5231924b5d2d7b6b05faa27e695b1398e0bf9016a50e923235d85e812ec57fbf`.
  Semantic triangle/material distributions match; bounds and all twelve anchor
  errors are zero. Imported packed maps match the exported embedded bytes.
- `ROOT_MATCHED_ROUNDTRIP_VISUAL_REVIEW_V1.json` — Root observed front, side and
  back source/GLB pairs. No obvious missing baked region was observed; this is
  six-still observation, not pixel equality or final art acceptance. Roof bands,
  mottled gable timber and the simple back wall remain visible limitations.

The independent cold append receipt is
`E:/Jianghu/validation/keeper_hut_model_binding_20261021_v1/cold_source_v2/receipt.json`,
SHA-256 `5353e526dc38a602e756d38658fa4621319effb1ad1b2bca7fbbeeb23926ac98`.
It passed editable scene/shader facts and the external packed-production library
with five meshes, twelve anchors and three packed maps; inputs were unchanged
and the owned process closed. Historical v1 failed its factory-empty assertion
before content validation and remains retained externally.

These Blender checks do not establish Godot integration, actual-size readability,
controller interaction, performance/LOD or final art quality. Current game
qualification and native evidence are recorded separately in `godot/game/STATUS.md`.

## Retention and rebuilding

The original study, material-pair libraries, full states, PNG comparisons, failures
and the 20 MB packed-production blend stay in the external E: evidence folders.
They are not duplicated into this small source package. The editable source and
runtime GLB above are the packaged deliverables.

Executed authoring/export helpers retain absolute paths and pinned inputs in the
external evidence. They are not a portable one-command build. This package
supports editing through Append; it does not claim a self-contained scripted
rebuild. No generated reference PNG or pretrained model is needed to edit the
packaged procedural source.
