# Accounts hall M2 architectural pieces

Three independent transparent 96×80 production PNGs, authored using the official PixelLab MCP's free exact `pixelart_workbench draw`, drawing `ca89bc9f-b55f-452e-bf43-e77917d6f310`. No generative model, source sprite, concept crop or traced reference pixels were used. The complete recipe and downloaded image hashes/URLs are in this directory. The whole-screen concept supplies visual direction only.

The native 2:1 grid is 64×32. Both fascia faces anchor at (40,24) on the raised tile's centre, with a 22-pixel vertical rise. `stairs_x_up.png` spans an ordinary x+ edge, lower centre (24,48), upper centre (56,42), one cell wide along y; adjacent copies form each two-wide staircase. These are static view pieces, not movement, wall or hit authority. Nearest filtering follows the room art. The first recipe request was rejected for underscores in view names before any rendering; the accepted recipe uses hyphens. Both requests remain in the [E: packet](E:/Jianghu/design_review/indoor_height_20261013/).

Source/licence: [PixelLab Terms](https://pixellab.ai/termsofservice); the original hall packet retains the terms snapshot checked 2026-10-12. These files are exact authored service outputs, without a new CC0 or third-party-reference licence assertion. The current account has no cycle generations/credit; this free workbench drawing used no AI generations.

Existing `bailian_crossbow{,_attack,_hit,_down}.png` files are reused unchanged for `gallery_archer`, with source character `b9729c3d-bd59-4d85-9ea7-055775d2d56e` and west view recorded in the [Qinghe manifest](../../../skeleton_lab/assets/qinghe_town_v3/ASSET_MANIFEST.md). This is a crossbow silhouette, not a newly produced bow character or complete directional-animation set. The inherited hall assets and escort sprite provenance limits remain as recorded in their pack.

Native dimensions, transparency and hashes were checked; all three workbench images were visually reviewed. Runtime placement, wall/step seams, picking, ray projection and occlusion require the separate Godot checks/captures. This file does not claim those checks ran.
