# Temple east courtyard contact V13–V16 — 2026-09-30

## Macro visual decision

The V12 camera showed an abrupt vertical courtyard-to-woodland boundary beside the new east wing. V13 faded both cut edges of the unchanged master image across 36 native pixels; the native screenshot softened the line but left bare ground under side actors. V14 placed a new 256×128 PixelLab paving material in two curved, feathered layered meshes below the courtyard. V14's full-opacity native screenshot showed bright rectangular bands. V15 reduced their opacity to 0.42; the screenshot showed ghost paving and still visible rectangular extents. V13–V15 remain rejected composition trials and are not inherited by V16.

V16 instead inpaints only the east ground wedge on a native 256×256 crop of the V12 Godot screenshot. The irregular 1,559-pixel mask avoids the actor, tombstone and wing foundation. PixelLab preserved every source pixel outside the mask and changed 1,549 pixels inside it. The raw image is reduced to an RGBA overlay whose alpha is exactly that mask. `temple_east_contact_v16.tscn` places it at world `(1088,458)` above the existing painted courtyard and below gameplay actors. The full V16 candidate inherits V12, so both PixelLab wings, hall, forest and Bézier route remain separate PackedScene components.

The inspected native and wider V16 frames show a small broken paver edge instead of a large new stone slab. A pixel comparison between V12 and V16 native stills found 8,378 changed screenshot pixels confined to bbox `(912,440)..(991,591)` at 1280×720. This contact is a local improvement; the west courtyard boundary, broader repeated woodland motifs, forest silhouettes and terrace/road material join remain open. The normal Temple map is unchanged.

## Gameplay

`capture_temple_east_contact_v16.gd` mounts the complete V16 scene through Main's opt-in map override. Its 209-frame, 1280×720/60fps H.264 `temple_east_contact_v16.mp4` follows the same ordinary-input east `engage` approach as V12. It reaches foot `(1175.965,627.575)`, presses E, and enters valid canonical Battle. The approach leaves canonical state hash and named world RNG cursors unchanged. The moving approach frame at 1.3 seconds was inspected and shows the repaired ground beside the wing. This confirms only that tested route and action; save/Continue, full collision/occlusion and broad art acceptance remain unverified.

Godot MCP Pro opened the V16 complete candidate and reported `EastContact` alongside `MainHallPro`, `WestWingPro`, `EastWingPro`, `CourtyardPiece`, `SouthRoad`, understory and Props.

## Evidence hashes

- V13 softened edge `temple_site_native_v13.png`: `31A1570A2EC23545123B5B12456CD487D366B5AAA1DDFFD37E0D96B05CB4A626`.
- Rejected V14 apron `temple_site_native_v14.png`: `7CA21BBB736188243F27115D8BB961C616F866B555941FDA4ADBCFBF047CB672`.
- Rejected V15 muted apron `temple_site_native_v15.png`: `0C2247005CF68A4D4D671BDBD2BDE13950CC713E2B1E965E397E1DFF9BC2DFAC`.
- V16 native `temple_site_native_v16.png`: `61D922B5676BE9934B46A64806AB5D69CED601F82DAC570DFBA3ADC6616DDC69`.
- V16 wider `temple_site_preview_v16.png`: `11AECC93AA60DABBABDD3F64E80587A62860A861ADD9B775682867C5305FE384`.
- V16 complete candidate `temple_runtime_candidate_v16.tscn`: `F05DC0B9239B3DB40C7818D938150F17C91244E84D68DF10ABB0D744A7B6AE69`.
- V16 gameplay MP4: `16A58D6514D2D9AF05132AF03C5CD3C78845A463230B3040BD6D1346694CD85A`.
