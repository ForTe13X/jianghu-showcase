# Temple V5 scene ownership — 2026-09-30

## What changed

The opt-in V4 district silhouette is now four independent PackedScene instances in `temple_site_instances_v5.tscn`: `MainHallPiece`, `WestWingPiece`, `EastWingPiece`, and `CourtyardPiece`. `temple_district_piece_v5.gd` partitions the silhouette's 8px mesh cells by source-image coordinates. The pieces sample the same unchanged PixelLab Temple painting and occupy disjoint cells, so the scene preserves its current composition while each large area gets a separate editor-visible replacement point. The native actor, blocker, player, action-anchor, forest, woodland, understory and Bézier road scenes remain separate. No collision or canonical interaction owner moved.

This is **scene ownership**, not four newly painted production assets. The hall, wings and courtyard still inherit the source painting's perspective and contain baked small props. The normal `ruined_temple.tscn` remains unchanged.

## Verification

- Godot MCP Pro compiled the new piece and Main-host capture scripts, opened `temple_site_instances_v5.tscn`, and reported all four piece nodes under `NativeTemple`.
- Godot 4.6.2 rendered `temple_site_preview_v5.png` at 1280×720. A direct RGBA comparison with the V4 screenshot found **zero changed RGB pixels out of 921,600**. Both stills have SHA-256 `E86C1B12C1211144DAC4664C7588660FF1AC10B20AA763A0752ECECCCBBB18FF`.
- A fresh Main-host ordinary-input recording reached the live outer `wild_engage` anchor and entered canonical Battle with E. The log reports valid state and unchanged pre-action state hash/world RNG cursors. The H.264 `temple_site_instances_v5_action.mp4` is 354 frames at 1280×720/60fps (5.9 seconds), SHA-256 `804D9503C72BE8245710D466388EBE8CCD1F5EFE3CC185DD71B777FFD3DFBDE6`. It is byte-identical to the V4 recording. Frames at 0.5 and 5.3 seconds were inspected.
- `temple_site_instances_v5.tscn`: SHA-256 `588075749F97ACD4B80B005116132ABCB892347438ABF3F67A7116E394A4ED94`; `temple_district_piece_v5.gd`: `7A16B50AB8C5521F4097E532FA355C3FA85D334FBFFE2A0930F105E148061F16`.

## Remaining art and product gate

The V5 render intentionally looks the same as V4. The repeated woodland material, two-tree silhouette family, soft roof perimeter and baked-prop architecture remain provisional. Next, replace one large scene piece with a matched PixelLab production asset or contextual reconstruction, checking projection and player scale before the other pieces. Then review collision, occlusion, every affected action, route continuity and Main-host save/return independently before admitting any of this composition to the normal map. The wider six-location art and full-game acceptance are still open.
