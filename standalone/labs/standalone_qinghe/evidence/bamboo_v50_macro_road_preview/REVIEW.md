# Bamboo macro ground and road preview V50

**Disposition: rejected as a production material.** This isolated review replaces only the Bamboo `Terrain` TileMapLayer texture and hides `CurvedRoadDetail` on a runtime instance under the normal Main scene. It does not modify the authored Bamboo map, its route mask, blockers, interactions, state, or RNG.

PixelLab Pro `create_path_tiles` produced an 18-configuration 32×32 path set, ID `e8373f2b-9e29-4e16-9d56-ca9154a38520`, seed 4901. The assembled 192×96 atlas is `docs/design/art_trials/bamboo_v50_macro_road/bamboo_v50_path_tileset_atlas.png`; its SHA-256 is `BC09084AE8F560245C7F938664C8B35D01D5D9B6D7402E857764BCA70FBC32E9`. The full-resolution inputs and contact sheet are retained in `docs/design/art_trials/bamboo_v50_macro_road/`.

The preview maps the existing road alpha mask into the set's documented N/E/S/W connectivity and sampled 148 road cells. The normal Main-host driver traversed all 22 existing waypoints with ordinary movement. It reported unchanged canonical state hash and world RNG cursors. Godot 4.6.2 recorded 1,524 frames at 30 fps (50.8 s); H.264 MP4: `bamboo_v50_macro_road_preview.mp4`.

Review of the 8 s, 22 s and 39 s gameplay frames rejects the set at native gameplay scale: the ground repeats a visible square/diagonal motif, producing a grid-like blanket; the earth path appears as a narrow disconnected stroke; ground and water/landmark contacts remain unresolved. This is not a V2 ground/road/water acceptance and no project runtime resource was changed.

A second PixelLab `create_path_tiles` generation is in progress (ID `a5c1f944-e759-454f-ae5a-0b057f1a64fd`, seed 4927) with explicit seamless mottling and no repeated marks. Its result must receive the same full-route preview before acceptance. Do not proceed to micro prop polish until the shared ground and path read coherently.


A later V51 code audit found that this preview branch's shared 32px center-sampling converter breaks the continuous source route into disconnected cells. See [V51 mask audit](../bamboo_v51_macro_road_preview/road_mask_sampling_audit.png). Therefore V50/V51 path-join appearance is not a reliable assessment of the PixelLab road configuration itself; the repeated ground patterns remain sufficient to reject both as whole-map materials.
