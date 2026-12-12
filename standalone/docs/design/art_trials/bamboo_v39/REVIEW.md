# Bamboo understory candidate V39

Date: 2026-09-28. **Rejected from normal-runtime admission after actor-scale review.** The source remains a trial and is not present in the production asset directory or Bamboo map.

## PixelLab source and palette trials

PixelLab Pro Flash object `ae2614b8-dcbd-4eee-8900-03542b6ce273`, generation job `315a10ae-7d97-4441-8675-03dd90906d97`, seed `260929`, produced a high-top-down transparent 192×192 bamboo cluster. Its style reference was the earlier V38 object `73cf7929-cdd6-409e-91e8-0f76ac10d2fb`.

The first PixelLab reduction (job `68e9f43e-c4bf-433e-bb88-96bc83d16949`) mapped to the accepted bare-culm palette but inspected at 55 colors with several vivid greens. A second no-dither reduction (job `4290a106-5783-47b1-9dc8-6716f619cf5a`, image asset `5269814c-078a-5378-8d90-6e195c9d5e19`) used the V38 production PNG itself as the exact palette source; the PixelLab workbench reports 26 colors. Neither reduction changed canvas dimensions.

The [native actor contact sheet](bamboo_understory_contact_2x.png) compares the result with accepted Bamboo props and Chen Yu at the in-game 24×36 size. The palette-matched candidate looks consistent as pixel art, but this scale comparison does not predict its whole-camera composition.

## Runtime review

The candidate was temporarily instanced as `world_prop.tscn` at map foot `(320,220)` with a root-only `Rect2(-44,-12,88,24)` footprint. Its static collision suite passed **3/3 tests, 109 assertions** and the interaction-component suite passed **3/3 tests, 12 assertions**.

The normal Main-host [16.7-second route recording](../../../labs/standalone_qinghe/evidence/scene_migration_sf07/bamboo_nw_v39_tour.mp4) reaches the same seven route waypoints as the earlier V38 capture, leaving canonical state and world RNG unchanged. However, the [inspected 14.5-second frame](../../../labs/standalone_qinghe/evidence/scene_migration_sf07/bamboo_nw_v39_final.png) shows that this 192px-high candidate dominates the 640×360 camera and crowds the stump landmark. It fails the intended understory role despite passing collision and route checks. The node, test and production asset copy were removed from the normal Bamboo map; the MP4, still, contact sheet and logs are retained as negative visual evidence.

## Next revision

Generate a compact 96×64 ground-layer variant with a clear low silhouette, using the existing PixelLab asymmetric Bamboo understory as the scale reference. Review it beside the 24×36 actor and inside the northwest route camera before runtime integration.
