# Blackwind V11 road and gate composition blueprint

Date: 2026-10-03. Scope: one opt-in PackedScene trial at 2048×1152. This is a macro layout/material pass; no normal scene or gameplay authority was changed.

## Fixed composition

The approved 688×384 painted camp remains at (680,384), the V4 forest blocks, V7 gate extension, and V8 watch shed remain instanced. All three V1 `Curve2D` centerlines are unchanged: south gate (1006,750) through (1022,851) to (1055,1152); west spur (1022,849) through (640,865) to the forage anchor (370,874); east road (1037,855) through (1310,885) and (1531,694) to the clue (1540,258). The south exit, `wild_forage`, `wild_engage`, `trail_clue`, and all three inner camp actions retain their existing positions and owners.

## Width and layering proposal

| Route | Core half-width | Contact design |
| --- | --- | --- |
| South supply road | 30 px at the gate and exit, easing to 25 px at the three-way contact near 105 px along the curve | Continuous 24 px feather outside each core edge; gate extension keeps its existing top layer. |
| West shed spur | 11 px at the junction, easing to 24 px within 110 px | Begins at 64% opacity and reaches full opacity at 48 px to avoid a hard perpendicular cap. |
| East grain road | 11 px at the junction, easing to 25 px within 110 px | Same feather and entrance opacity; no new shortcut, blocker or action. |
| Junction | 42×32 px irregular radial contact at (1029,852) | Soft center layer blends the three road meshes; it owns no collision. |

The mesh uses V6 shared normals and one world-space UV for all road bands. Its 24 px shoulders taper to alpha zero over the unchanged forest floor. The new V11 shader still samples the existing all-road Wang cell, then smoothly warps and blends two samples with broad soil value drift to reduce the 64 px vertical crack rhythm visible in V10. V11 R2 keeps all route widths and centerlines fixed and extends only the narrow center of the V7 gate painting farther into the junction through a separate V11 shader/material. The [native review](BANDIT_FOOTHILL_V11_REVIEW.md) records the visual verdict.

## Art provenance

- Runtime road source remains `bandit_foothill_wang64.png`, PixelLab source from V2, SHA-256 `E7086401755C3F6BA1AABC910D24225B195EBDF5C162F6D0987DF49780EDEB43`. Its pixels are unchanged.
- Runtime ground source remains `bandit_foothill_ground_256_v3.png`, PixelLab V3, SHA-256 `62D15AAE12D12D5DD20EF9856D4778C6467BA27C14D1E6A528A364AD8F68A3AF`.
- [ImageGen soil material probe](bandit_road_imagegen_material_unapproved_v11.png), 2026-10-03, SHA-256 `81028D5AE1177BCBDB62C9AE197831725F5DFD5FE33A902A904DB49903E54004`, was generated as a broad flat dirt alternative after PixelLab credits were exhausted. It is **not referenced by V11**: its warm value and seamless tiling are unverified against the camp. Its source prompt called for a quiet dusk road with sparse pebbles and no repeating cracks, grass, props, borders or elevation.
- The V1 SVG blueprint remains planning art, never a runtime texture.

## Native admission gates

Stage [whole-region](capture_bandit_candidate_v11_full.tscn), [junction](capture_bandit_candidate_v11_junction.tscn), and [gate](capture_bandit_candidate_v11_gate.tscn) captures at the same camera framing as V10. Inspect the 64 px motif, three-way silhouette, painted gate seam, forest floor/contact, and protected anchor clearance at native scale. If this reads coherently, then test ordinary Main-host route movement and action/save/RNG behavior. The V11 candidate is not production art until those gates pass.
