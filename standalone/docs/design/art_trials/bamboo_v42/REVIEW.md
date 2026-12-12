# Bamboo district ground cutover V42

Date: 2026-09-28  
Status: **rejected; preview only; no runtime change**

The V2 district master spans 688x384 pixels and currently combines ground, road, water, and landmarks in one opaque image. V42 asked PixelLab Pro for a ground-only replacement at that exact size, with the written moss palette and explicit exclusions.

PixelLab returned a 21-color opaque image but added a bright sun, several ring-shaped pond/island features with raised rims, and isolated rock clusters. Those are visible scene features, not a continuous ground plane, so this cannot replace the district master or be sliced into runtime assets.

[`district_ground_01_comparison.png`](district_ground_01_comparison.png) compares the actual production master and rejected candidate at native dimensions. It is a source-art review, not gameplay evidence. PixelLab job, asset IDs, and hashes are in [`SOURCE_ASSETS.json`](SOURCE_ASSETS.json).

I also tried an exact PixelLab pixel-workbench copy-region edit to remove the sun and three raised rings. The edit ID is `cdd6ca55-0190-495c-a1e1-022b05da523c`. It replaced the sun with a dark, flat patch and left visible rim fragments around the other features. [`district_ground_01_pixel_edit.png`](district_ground_01_pixel_edit.png) is that rejected edit (SHA-256 `93491937D526717F5B3D8FD33DAE81BEEA22BCAFE61F6660AAFCF2D7FBD599C7`). No part of this output is admitted to runtime.

**Next approach:** keep the six existing instanced prop layers and author the district plane using bounded PixelLab pixel-art operations with inspected masks and palette, or generate terrain edge/material variants separately. Review the material with the existing road/prop layers at both the 640x360 camera and the 688x384 district bounds. Do not change the default map until both contacts pass.
