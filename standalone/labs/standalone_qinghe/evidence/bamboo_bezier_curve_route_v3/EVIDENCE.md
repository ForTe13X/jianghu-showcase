# Bamboo Bézier route traversal V3

This capture attaches the V3 route ribbons and the V2 vegetation PackedScenes to a temporary normal Main instance. The actor follows the V3 route plan with ordinary directional input and the live Bamboo map collision.

## Results

- West loop: 75 input targets reached.
- South branch: 45 reached.
- District hub: 23 reached.
- North spine: 29 outward and 29 return targets reached.
- District hub return: 23 reached.
- East loop: 128 reached.
- All 352 targets were reached without a collision stall or timeout.
- Canonical state hash and world RNG cursors matched before and after movement.

The static V3 report contains 47 blocker footprints. At the 48px ribbon setting, the player envelope, 24px route core and full ribbon AABBs clear all sampled blockers on all five routes. This remains static geometry evidence plus one ordinary-input movement itinerary, not exhaustive movement coverage or a human playtest.

## Visual evidence

- [`bamboo_bezier_curve_route_v3.mp4`](bamboo_bezier_curve_route_v3.mp4) — H.264, 1280×720, 30fps, 1,587 frames / 52.90 seconds.
- [`district_hub_v3.png`](district_hub_v3.png) — actor at the district hub with the live route prompt.
- [`north_field_v3.png`](north_field_v3.png) — route through the expanded north field cover beside the district.
- [`east_loop_v3.png`](east_loop_v3.png) — live action prompt at the shrine approach and the narrowed trail beside the shrine.

## Reproduction

Use the V3 capture scenes `capture_bamboo_bezier_curve_route_v3.gd` and `.tscn` with the Godot Movie Maker command in [`V3 composition evidence`](../bamboo_bezier_layer_v3/EVIDENCE.md). The driver loads `QINGHE_BAMBOO_MACRO_COMPOSITION_V3.json` and writes to an isolated V3 save directory.

## SHA-256

- Route MP4: `23EC7EA7FC576964B274ABD39FE0681BCCD311E63E39888C8E569FE531341E74`
- District hub still: `ABE3592195C94D53148943B1430571F3F49A03B7FC74518BB2622F1CD1C24BD3`
- North field still: `9E52DB374CF99DD76F05C4804030EDA5A82FA6078C28361E341FE1946525FE91`
- East loop still: `113178377AA8317F47A1BB16F27DB1A8C08378A06B3D421B78F427A0D8314F95`
