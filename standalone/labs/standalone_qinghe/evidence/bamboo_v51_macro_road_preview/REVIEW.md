# Bamboo macro ground and road preview V51

**Disposition: rejected as a production material.** This isolated review applies the candidate atlas only to the normal Main-host Bamboo runtime instance. The authored map, route mask, blockers, interactions, canonical state and RNG authority remain unchanged.

PixelLab Pro `create_path_tiles` produced 18 configurations at 32×32, ID `a5c1f944-e759-454f-ae5a-0b057f1a64fd`, seed 4927. Source tiles and assembled contact sheet are under `docs/design/art_trials/bamboo_v51_macro_road/`. Its 192×96 atlas uses the existing Bamboo map's 32px grid.

The existing alpha route mask resolves to 148 path cells with no isolated/diagonal cells. Normal player movement reached all 22 existing route waypoints; the final canonical state hash and world RNG cursors match their starting values. Godot 4.6.2 recorded 1,524 frames at 30 fps / 50.8 s; `bamboo_v51_macro_road_preview.mp4` is H.264 1280×720.

At gameplay scale, V51 replaces V50's square grid with a highly repeated dark leaf/clover motif across the entire ground plane. The path reads as a narrow stripe, and some joins/turns break into short detached patches. The 8 s, 22 s and 39 s frames show the same pattern in different biomes. This does not pass the macro ground/path/water/contact gate.

This is the second failed candidate for the same material problem. Pause further tile generation and fix the shared layout cause: establish low-frequency ground regions and a visibly continuous, shouldered path that contacts the existing wetland/field/rock edges. Preview that composition across the full map before accepting production art or starting prop-level polish.


## Source-mask rasterization finding

Both V50 and V51 use the same provisional converter: it samples only 25 points within ±6px of each 32px tile center. Auditing the original continuous 2048×1152 road alpha mask shows that this selects 148 cells across 11 disconnected components. Marking every 32px cell touched by any source-road pixel yields 297 cells in one connected component, but it shifts the visual path by as much as half a tile and does not preserve the exact collision-safe centerline. See [the cell audit image](road_mask_sampling_audit.png) and [machine results](road_mask_sampling_audit.json). The next compositor must retain the source mask at pixel resolution and grow a 28–34px shoulder around that line; it must not classify the road by sparse center sampling or whole-cell occupancy. This fixes the path topology issue, while the repeated ground motif remains a separate rejection reason.
