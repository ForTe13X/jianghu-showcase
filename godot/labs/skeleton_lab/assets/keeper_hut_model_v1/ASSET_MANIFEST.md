# Eastern Fields keeper-hut runtime model

[Editable source and authoring notes](../../../../../art/keeper_hut_model_v1/README.md).

Procedural material candidate, 2026-10-21. Source packaging and Blender roundtrip
checks do not constitute Godot runtime acceptance; see `godot/game/STATUS.md`
for separately recorded game qualification and native evidence.

| File | Bytes | SHA-256 |
|---|---:|---|
| `keeper_hut.glb` | 26346476 | `aded7a20a2f838ca78dcd8d99f594ea2d643e8e7c45d4c9749ec0ec893a0868b` |
| `art/keeper_hut_model_v1/keeper_hut_editable_material_v1.blend` | 448542 | `7b046bb2a862297623dc4b04b48d50d861d18eae746eda8a33af064f636908b1` |

Project-authored procedural geometry/shaders and baked PBR maps. A local FLUX
reference edit supplied visual direction only; no generated reference pixels,
weights, video or audio are included. This note grants no new MIT/CC0 asset
licence. Software licences and earlier PixelLab asset rights remain separate.

GLB contains five semantic mesh owners, eight primitives, three material classes,
124340 triangles, twelve named anchors and three embedded 4096² PNG maps. Named
groups are `Roof`, `Walls`, `TimberFrame`, `Doors`, `ExteriorDetails` and
`SourceAnchors`. Atlas UVs belong to the runtime derivative; the editable source's
geometry/UV/normals were preserved.

Only the existing `tile.qinghe.eastern_fields` exterior `region_props[0]` matching
the keeper-hut source projection may bind this model. Model presentation owns no
collision/navigation, NPC, service, reward, time, RNG or save changes. Existing
filled collision and separate keeper-room transition remain authoritative. The
shared `house_granary.png` is unchanged for other consumers and fallback.

Actual Blender export/roundtrip and independent cold append passed their scoped
checks. Source/GLB bounds and twelve anchors have zero comparison error. Root
observed six matched source/GLB stills; side roof bands, gable timber mottling and
the plain rear wall remain art limitations. This is not pixel equality, final
art acceptance, a performance result or a physical-controller test. Full external
evidence locations and retained historical failure are in the source README.

Editable blend is a datablock library: **Append → Scene →
`JH_KeeperHut_RuntimeMaterial_Editable_V1`**. The external producer is bound to
absolute paths; no portable scripted rebuild is claimed. Full external states,
reference images and older candidates are deliberately not copied into runtime
assets.
