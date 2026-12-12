# Journey route inventory, Temple–Blackwind art trial, Temple→Bamboo return

2026-10-02. The normal Journey screen remains unchanged. Two of six direct named world links use native PixelLab midpoint paintings; four links still use the disclosed procedural fallback. `ROUTE_ART_CONTRACT.md` records the graph and 608×208 composition requirements.

## Temple–Blackwind art decision

The planning guide sets a curved, 36–42px clear road through Temple woodland toward a Blackwind timber/palisade edge. Its geometry is planning evidence only. `camp_style_192.png` is a reference crop of the approved PixelLab Blackwind master. The PixelLab balance reported 12 remaining generations; `create_image_pro` refused the request because one call requires 20–40. A single 1-generation `create_image_pixen` job `5b19bc73-e6c2-4709-86d3-ec3b27a28f3b`, gallery asset `e6d888e4-583d-5169-81dc-96ffb1de6485`, generated an opaque 608×208 image.

The Pixen image has a continuous, unobstructed road, but its orthogonal/top-down scene, repetitive firs, dashed road and simpler shading visibly differ from the accepted high three-quarter Journey painting and destination master. `temple_camp_pixen_trial_v1.png` is **rejected**, retained only for review. It is not referenced by production `journey_screen.gd` and has no gameplay acceptance claim. Further work needs a style-matched scene or a coherent terrain family; repeating the same unsupported prompt would not close the projection/detail mismatch.

## Separate-process return evidence

The first ordinary Main-host Godot Movie Maker run (`seed_temple_return_v1.mp4`, 466 frames, 7.77 seconds, 1280×720/60 H.264) starts from New Game, enters the normal Temple scene through Town, Bamboo and both normal painted Journeys, presses E at Temple `explore`, and persists the Temple tile. It used a new isolated save directory.

A **second Godot OS process** opened the same isolated save directory. Its visible Menu Continue restored the exact Temple state before any staging. The saved state had satiety 40; the canonical two-day return quote costs 40 and marks arrival terminal, so normal World intentionally blocked that attempt. To observe the reverse art and return route, the second driver then set satiety to 80 in that isolated evidence state, validated and persisted it, and refreshed World. This is an explicitly staged supply fixture, **not** evidence of ordinary food acquisition or an unbroken round trip.

The second Main-host run (`temple_bamboo_return_v1.mp4`, 269 frames, 4.48 seconds, 1280×720/60 H.264) used two keyboard activations of the Bamboo World node, confirmed `temple_art_direction == -1`, and moved the separate caravan by real right-arrow input from grid `(4,6)` through `(19,6)` to `(36,6)`. Observation kept canonical state and world RNG unchanged. The inspected frames show the accepted Temple painting mirrored, with Temple woods on the left, Bamboo on the right and the caravan within the painted road. Continue used the normal Main travel path, returned to Bamboo, and saved a valid state. The final save records `tile.qinghe.bamboo_road`, day 5 and satiety 40. The movie log exits 0; no post-change production code or full regression is claimed.

## Cookbook check and natural supply loop

`D:/Documents/Dev/pixellab/COOKBOOK.md` was checked directly. Its recipes 2–4 and 10–11 require projection and native scale before generation, accepted style references before prop variants, terrain/height/contact review before decorative detail, contextual masks for edits, and gameplay checks after asset integration. For the four unfinished Journey links, the 608×208 route geometry and terrain/forest boundary family in `ROUTE_ART_CONTRACT.md` therefore remain the next art gate. The rejected Pixen trial cannot be rescued by adding isolated props. The cookbook is a synthesis of recorded tutorials, not a guarantee of current PixelLab MCP capability or cost.

A deterministic seed-5 **unstaged** Main-host run (`natural_temple_roundtrip_v1.mp4`) now covers ordinary New Game → Town market movement and E scavenge → Qinghe shaobing inventory/save → Town west gate → Bamboo Journey → Temple Journey → World inventory food button → reverse Bamboo Journey → valid saved Bamboo World. The food restored satiety 40→60, and the normal two-day return left 20; no direct state edit or staged supply was used. Keyboard input drove Town movement, E interactions, World button activation and reverse caravan movement. The reverse caravan crossed `(4,6)`→`(19,6)`→`(36,6)` without canonical state or world-RNG changes during observation. The final save exactly matches the valid live state. This is one seed's natural route, not a guarantee that all market rolls provide food.

The Godot Movie Maker log exits 0 and reports 747 frames at 1280×720/60; the H.264 MP4 is 12.45 seconds. Inspected frames show the Town market approach, the visible food action, the reverse painted route and the Bamboo return. `natural_roundtrip_frame_02.png`, `natural_food_pre_0.png`, `natural_roundtrip_frame_06.png` and `natural_roundtrip_frame_07.png` are representative stills. The World inventory/action tabs remain text-heavy over a nearly black backdrop; this is a macro presentation finding for later UI composition, not an art-quality signoff. Production scene and game logic were unchanged, so the earlier complete regression result remains the latest full-suite run, not a new one for this evidence-only pass.

| File | SHA-256 |
| --- | --- |
| `TEMPLE_CAMP_JOURNEY_LAYOUT_GUIDE_V1.png` | `2DB411F65A594B22062593D0BEEE045EA166BB3A7FADEEDE96653C58D650D111` |
| `camp_style_192.png` | `43F05F81E87F1601C7A3EE11A9390A2F0A69A9AAB6207C0292B45DE5D1D8E923` |
| `temple_camp_pixen_trial_v1.png` | `B333B8102625FDC8AA364F4E9A65AE64B12D6EFEE8233F599A523DC0EDFF06C4` |
| `seed_temple_return_v1.mp4` | `964B04557AD55291F2C34EF493A0E152F02D18F376F1A00056333556A7BE496A` |
| `temple_bamboo_return_v1.mp4` | `D98682CC72740F7DD5059B500F19DDB0F5B480FED72F50D0A091AC48ED2CBD84` |
| `natural_temple_roundtrip_v1.mp4` | `DCBA5CD47D2545AE9DC7E3341A5E834BC9407DA5A0AEB9D7D19FAB244432929E` |
| `temple_bamboo_return_frame_01.png` | `FB2E07A908A238BB08C39A6D91F93C1E8A4B6D8A667BE7C88CF5EC28EEE7B105` |
| `temple_bamboo_return_frame_02.png` | `0A976B1DCA43DFAB8A5DC35FBB0A53F0DE71DE7E9E2F2A19B21841B1845DB23D` |
| `temple_bamboo_return_frame_03.png` | `4564A9C10AE1E5012FE207042AD5C36D2463A3CC5F9A73685EF7A0FFF4AAA630` |
