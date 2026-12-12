# Escort outer-region V12–V13: forest mass, field beds and yard edge trial

Date: 2026-10-01. Standalone project: `D:/Documents/Dev/jianghu-standalone-20260924`. Both maps are opt-in descendants of V11. Neither changes the normal Escort PackedScene, action catalog, save or RNG ownership.

## V12 macro composition

V12 extends the reusable shelterbelt from 19 to 41 collision-backed PixelLab-tree `WorldProp` instances, concentrated northwest and southwest of the yard. The extra roots remain away from the documented west, east and south route centerlines. Crop rows and hedges retain their V11 reusable sprites; two irregular Bézier-smoothed mesh beds give the east fields soil ownership using the PixelLab 32px flat soil tile. `escort_crop_fields_v12.gd` and `escort_shelterbelt_v12.gd` compiled under Godot MCP Pro.

The native 1280×720 [`whole-map capture`](escort_macro_candidate_v12_full.png) confirms a contiguous forest mass and two crop surfaces. The native [`east gameplay camera`](escort_macro_candidate_v12_east.png) shows the crop art and road together. Both captures exited 0 with no logged Godot errors. The forest has a stronger regional silhouette than V11, but repeats one canopy and lacks understory. The fields are legible as agriculture but still appear as neat rectangles of identical rows rather than organic farm plots. Bare soil wedges in the north/southwest, a repeated grass motif, and the approved yard's frame remain conspicuous.

## V12 Main-host gameplay

The V10 west-forage driver was rerun with the V12 PackedScene. Ordinary input traversed the gate and 19 west Bézier samples to foot `(485.7448,849.835)`, pressed E at `wild_forage`, produced the resource receipt, committed a valid canonical state/cooldown change with matching save, and retained the wagon/scene after refresh. The 484-frame, 8.067-second, 1280×720 H.264 [`escort_west_forage_v12.mp4`](escort_west_forage_v12.mp4) exited 0; SHA-256 `7E911B8AEDA6F93A26AA890DF949BCF4B581C8A5ACDAC4A78E112F747D850054`. Its reviewed [`seven-second frame`](escort_west_forage_v12_7s.png) shows the new forest by the overturned wagon and a visible resource receipt. This verifies this route and action; it does not prove free navigation through all tree roots or the other Escort actions.

## V13 edge trial

V13 separately tests narrower north/side grass ownership in the Wang ground and a top/side feather on the approved yard painting. The 1280×720 [`whole-map capture`](escort_macro_candidate_v13_full.png) exited 0 with no logged errors. The thick brown frame at the upper yard edge becomes a thin one, but it remains straight and visible; side contacts still read as a placed image. V13 is a partial diagnostic, not a final edge solution or a replacement for V12. The underlying yard/terrain join needs a coordinated PixelLab transition or contextual extension at its native scale.

## Admission boundary

V12/V13 stay opt-in. The west forage interaction passed, but the whole region is not art-approved. Before normal-map admission, repair the yard perimeter and road material joins, vary field boundaries and forest understory, inspect moving east/south cameras, verify all Escort interactions and tree-root clearance, then run focused and full regression at the appropriate production-change gate. Existing V10 west-battle and V8 south-route evidence cannot establish V12/V13 behavior by inheritance alone.
