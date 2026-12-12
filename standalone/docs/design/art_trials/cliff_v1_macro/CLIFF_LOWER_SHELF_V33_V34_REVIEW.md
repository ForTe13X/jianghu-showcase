# Cliff lower-shelf base material reset, V33–V34

2026-10-02. **V33, V35 and V37 rejected as runtime art.** The current playable opt-in Cliff scene is V19; the normal Cliff map is unchanged.

V33 replaces only the inherited lower-shelf material script in a separate PackedScene. It leaves the upper ledge paved, but confines lower paving to world-aligned, alpha-edged mesh ribbons following the existing south, west and crevice Bézier curves. Godot MCP Pro compiled the script and opened the V33 scene. The aligned native and whole-region Godot captures reveal that the old shelf-wide paving had hidden a nearly uniform `#435560` Polygon2D. Removing it exposes an unpainted gray expanse, while the narrow route texture renders as dark stripes. This is evidence that the full lower-shelf ground plane needs connected production art, not an acceptable visual change. V33 has no gameplay or collision acceptance claim.

For V34, `CLIFF_LOWER_SHELF_LAYOUT_GUIDE_V34.png` specifies a connected west-to-center route, its south turn, eastern scree shoulder and two clear prop-footing areas in an exact 688×384 world section at `x=812..1500, y=768..1152`. The guide is planning input only, never runtime art. `cliff_lower_shelf_style_v34.png` is cropped from the accepted 688×384 PixelLab Cliff district painting. PixelLab Pro job `275a8310-fade-425e-b459-a2dd76029f1b`, gallery asset `b8a1398c-bb54-5ba6-a52e-dbcee8348f69`, generated one full-bleed ground plate. It followed the broad route and scree zones but copied three unwanted circles from the guide as oversized stone medallions and made the right scree extremely dark and noisy.

V35 clipped that raw plate to an approximate lower-shelf silhouette and instanced it over the V19 candidate, leaving V19 collision and actions untouched. Native and whole-region Godot captures confirm that route placement has potential, but the medallions are taller-looking than the actor, the painted-to-new left boundary is vertical, and the scree/approved master palettes are discontinuous. V35 is rejected as production art. These eight-frame AVIs are static review captures, not gameplay evidence.

V36 removes the circular markers from a new broad layout guide and softens the shoulder zoning. PixelLab Pro job `73ac0634-76df-44de-b0d0-01927a785133`, gallery asset `7e3258dc-2a9e-5c93-9260-dd008b277d84`, generated a new ground-only plate. V37 mounted its cutout as a separate PackedScene over V19. The native and whole-region Godot screenshots show oversized, even road blocks, harsh black scree and a visible straight left material boundary. V37 is rejected; its eight-frame AVIs are static review captures, not gameplay. The subsequent V38–V40 logical-scale contextual inpaint is documented in `CLIFF_LOWER_SOUTH_GROUND_V38_V40_REVIEW.md`.

| File | SHA-256 |
| --- | --- |
| `cliff_route_material_v33_south.png` | `A489C8E46190A96036B6CB43E793D925D8947F62527234D235028B455AC03B7A` |
| `cliff_route_material_v33_full.png` | `4D90F457D43FDA0A2D322566BC8421EE90B1D0BD0D27D5E488048B7325F349AB` |
| `CLIFF_LOWER_SHELF_LAYOUT_GUIDE_V34.png` | `56FC5F1F5B3F8F3525679CA0027ADE1399E24999DF96E5FA5816A7D13475C486` |
| `cliff_lower_shelf_style_v34.png` | `6A2A5482D57E831F919A910541165B1FCC914321C32FDC677F64BAB1F1D11502` |
| `cliff_lower_shelf_v34_raw.png` | `4E6C455B68A66D40764A60C5D9A8A8358333FF7B0DE1780D4EA4ACC001031514` |
| `cliff_lower_shelf_cutout_v35.png` | `354612F8493170B90DBE7872FD906F0FC2548340B15E1FEE2BDA672112F63C78` |
| `cliff_ground_v35_south.png` | `0A849D60C544FFD4F16B73FB09F57D1393CB4D1F375069A1D8BEB205F84BB1E8` |
| `cliff_ground_v35_full.png` | `786507B7836563FAA15E750899ED865DFED77D18AF5D7791F5B5E7BD8630E49E` |
| `CLIFF_LOWER_SHELF_LAYOUT_GUIDE_V36.png` | `564EFEE02DCDA0B29E82E7229380AD0C70EC2A537D6AF4B9D60A8E4FC347FEF4` |
| `cliff_lower_shelf_v36_raw.png` | `E833CE4120F14179A082A985806C61E36F5E1EE415EDB810BEE2917D16098FB6` |
| `cliff_lower_shelf_cutout_v37.png` | `5918FB75382FEF84378D263CC107AC655EC119075BE183488D43280F6C0055A8` |
| `cliff_ground_v37_south.png` | `6E98BF8CB329DDDFF934527F04D76FD4BCA2832A297C021F4194A04DC3D10869` |
| `cliff_ground_v37_full.png` | `E8718ABDB5848A0EE8C618F00F34F8B615E0E51735F5D460B801FC87D2727C87` |
