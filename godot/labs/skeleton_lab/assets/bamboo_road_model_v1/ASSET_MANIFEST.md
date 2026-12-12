# Bamboo Road model package

2026-10-22 ground refinement candidate. [Editable source and rights](../../../../../art/bamboo_road_model_v1/README.md).

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| `bamboo_road.glb` | 91963832 | `307b78ff9b798a5a0e0d46a7cdbcfd3a3b2bbcde471468604d805c68ec32b583` |
| `art/bamboo_road_model_v1/bamboo_editable_v1.blend` | 70194140 | `7476677910a69d9b61d7ab34c938c2deaf106db9adeabe52326e94836528cf77` |

The core GLB contains one BambooRoad root,29 source anchors,263 bamboo clumps,
stone pavilion, herb banks, shrine, threeH0 crossings and nonblocking ground detail.
KeeperHut remains an empty semantic group; the admitted keeper model is separate.
No camera, light, animation, physics, navigation, external image URI, scripts or
extensions are supplied. Three embeddedPNG images provide unique4K albedo,
OpenGL-normal and roughness, shared by the Ground and pavilion floor materials.
All texture bindings useUV0; normal/roughness factors1, metallic0. Ground and
floor have positive aligned raw-export tangent attributes.

The originalH0V6 sourceSHA remains
`4c69bb04f64aa41c215328a9690023dabf521842c6673f13002a327ce59eda7b`.
The source compiler continues to own collision, routes and world facts. Visual
paving/litter changes do not add terrain costs, height or rewards and do not
change actors, input, deck order, RNG, saves or settlement. The existing opaque
pavilion cutaway and local lighting are unchanged.

Source maps derive partly from two CC0 Poly Haven assets, brown_mud_leaves_01
(Rob Tuytel) and monastery_stone_floor (Amal Kumar), combined with project-authored
macro paint and geometry. See the editable record for official URLs, exact raw
pins, authoring/full-source history and licence boundaries. No concept pixels,
reference video/audio, third-party model or generator weights are embedded;
no Tripo generation or fees were used. Other artwork keeps its own provenance.

[Raw exportV2](E:/Jianghu/design_review/bamboo_ground_refinement_20261022_v1/blender/EXPORT_GROUND_RAW_V2.json)
records temporary tessellation of118 Ground ngons without source edits and
mandatory tangent accessors. [Core packing](E:/Jianghu/design_review/bamboo_ground_refinement_20261022_v1/blender/bamboo_surface_cc0_core_v1.receipt.json)
preserves all other payload relative to that new raw candidate; eligible FLOAT
colours become normalizedUBYTE with maximum linear error0.0019607833203147407.
This is not equality with the previous asset. Earlier rawV1 lacks Ground tangents
and is preserved externally without runtime admission.

## Verification

- [Cold Q4](E:/Jianghu/validation/bamboo_ground_refinement_20261022_v1/qualification_v4/receipt.json): new import and three whole suites,20 cases/834 case assertions (837 with fixtures), exact new GLB. Not full regression.
- [Material readback](E:/Jianghu/evidence/bamboo_ground_refinement_20261022_v1/material_inspection_v2/receipt.json): actual StandardMaterial3D maps/factors, UV0/normals/tangents and two-triangle floor, under that same cold Q4 asset.
- [Grid qualification](E:/Jianghu/validation/bamboo_ground_refinement_20261022_v1/qualification_grid_v1/receipt.json): one presentation stroke repair over Q4, three compiles plus complete Session8/MainBridge11,19 cases/536 case assertions (542 with fixtures). Reuses the cold cache; the Session cases overlap Q4 and are not added as unique coverage.
- [Native grid](E:/Jianghu/evidence/bamboo_ground_refinement_20261022_v1/native_grid_v1/receipt.json): five observer compiles and two new Main runs,1280/640,949 frames/13 PNGs each. Canonical milestones and world hashes match both prior formal32px cases; source unchanged, all owned processes closed, engine/Blender census empty.
- [Captioned film](E:/Jianghu/evidence/bamboo_ground_refinement_20261022_v1/media_grid_v1/receipt.json):1,898 frames once at1×/60Hz,31.63 seconds, unscaled640 and four complete Edge utterances. Eight paired samples, full AV and clocks passed. Native PCM is zero; audio is narration only. Root viewed six native originals and two film samples, not the whole film/audio.

[Delivery and committed-source binding](E:/Jianghu/validation/bamboo_ground_refinement_20261022_v1/DELIVERY.md)
preserve exact producers, failures and revision boundaries. Final prose does not
claim another engine/media run. Full battle/cold restore were not rerun. Physical
controller, human feel, performance/LOD, ASR and final art remain unaccepted;
roof dominance, schematic herb beds and declared static fallbacks remain.
