# Escort whole-region V2 roof mask: native visual review

Date: 2026-10-03. **Verdict: reject V2 for normal Escort.** The source-sky rectangle immediately above the high roof is mostly removed, but pale shoulders and old painted distant-building fragments remain around the high and wing roofs. The whole-region V1 ground/road scale issues are unchanged. This trial changes no normal scene, approved source PNG, action, collision, Main, save, state or RNG code.

## Source and architecture protection

V1's [north capture](../escort_whole_region_v1/escort_whole_v1_north.png) showed pale source-sky rectangles beside the clipped high roof and above the wing roofs. Aseprite MCP Pro on the separate 6518 port produced [the V2 source-coordinate mask](ESCORT_NORTH_ROOF_MATTE_V2.png) and [editable file](ESCORT_NORTH_ROOF_MATTE_V2.aseprite). It preserves all 20,780 V24 white pixels and adds 3,770 openings only where the approved source has one of two exact upper-sky RGB colors. The [alpha cutout diagnostic](escort_roof_cutout_v2.png) and [pixel receipt](roof_mask_v2_pixel_receipt.json) prove that 239,642 black-mask pixels retain exact original RGBA values, including protected high and wing roof boxes. The approved 688×384 source SHA-256 remains `FDAD80670254CC301A31C37805BCA741BEB08B69A6E6BE4044F6DCDD7F857782`; see [provenance](PROVENANCE.md).

The [V2 PackedScene](escort_region_whole_candidate_v2.tscn) inherits V1 and overrides only the approved source sprite's shader mask texture. It does not replace the source texture. No crop, building repaint or generated roof was introduced.

## Native visual evidence

[The capture script](capture_native_v2.ps1) ran the five aligned cameras in Godot 4.6.2 Movie Maker at 1280×720 and 60 FPS. Each run wrote eight AVI frames, exited 0, and yielded one PNG frame. All five capture stdout logs report no `ERROR:` or `SCRIPT ERROR`; their stderr logs are empty. The headless import exited 0 but its stderr repeated Godot `_try_parent_dialog` editor popup errors 315 times, so the import log is not clean.

| Camera | V2 native frame, SHA-256 | Finding |
| --- | --- | --- |
| North roof | [PNG](escort_whole_v2_north.png), `31C868E3AB8DC54592436F6FD6837ECC257E27B55016C352672BA6EBFAAE3C6A` | Main high-roof sky rectangle is largely removed. Pale shoulder fragments still form light bands above the rear wing roofs; dark old-background building pieces remain beside the central roof. Fails the seamless roof/background gate. |
| Whole map | [PNG](escort_whole_v2_full.png), `CA6C36FC7DFDC8DCC2D51EE346725612457F06DD27E2101AB9D0DBE1E5EBB940` | Connected north/west forest and east field mass remain, but the architecture source still meets the landscape as a visibly separate island. Inherited tree crowns stack over the painted forest; west road end is square. |
| South gate | [PNG](escort_whole_v2_gate.png), `5EDFB1414505EF85A23FB849EB5E1B446A738087E6C8FB5B41814C75BA23823B` | Gate route remains open, with the inherited horizontal ground material seam and broad overlaid three-way junction. |
| West wagon/search | [PNG](escort_whole_v2_west.png), `BD9C6F043003B9E0592B7F1C528F0ACBFD22F5AA0F6E1B04EF35E1DA40F5D843` | Hard vertical road terminus persists beside the wagon; very dense background brush still makes accessible solidity ambiguous behind separate collidable trees. |
| East milestone/field | [PNG](escort_whole_v2_east.png), `06E0FDCDC91F2FE3D7C3E0819A137EACE8EFA68035A2F7A3D9D95D15E64BB5A7` | Curved corridor remains visually open; generated ground remains softer/finer than crisp crop and farmstead sprites. |

The [aligned native north comparator](north_native_pixel_receipt.json) found 24,838 pixels changed between V1 and V2, so the mask override is active. It found **zero changed pixels** in the high-roof interior and both wing-roof boxes. A first wider high-roof comparison included 159 edge pixels touched by neighboring background sampling; the recorded interior comparison excludes those edge contacts. Static source-pixel equality covers every black-mask pixel, while the native comparison makes the narrower claim about the rendered roof interiors.

## Decision and next bounded art pass

V2 confirms that the isolated Aseprite MCP workflow can author, export and verify a source-coordinate mask without changing approved pixels. The strict two-color selection is too narrow for a finished roof composite. The next opt-in version needs a reviewed background silhouette for the old gray distant structures and rear-wing shoulders, with no enlargement into roof highlights. It should also address the west road terminus, gate junction and ground pixel scale as whole-region material work before Main-host route/action validation. V2 is **static presentation evidence only**; no gameplay recording or normal-map promotion was made.
