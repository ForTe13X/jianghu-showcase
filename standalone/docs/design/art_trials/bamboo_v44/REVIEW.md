# Bamboo road material V44

Date: 2026-09-28

## Result

Two PixelLab exact-drawing studies tested a separate compacted-soil road layer against the V43 candidate ground and existing Bamboo Pass props. Neither is admitted to normal gameplay.

- **V1 diagonal path:** it crosses the grove and departs from the existing route centerline. The continuous wear brush also formed a zigzag highlight, so that version was redrawn.
- **V2 horizontal path:** its centerline was aligned to the existing map road at approximately world y=480. In the Godot review camera, the broad tan fill passes through the exposed root mass and terminates abruptly within the grove. It fails prop contact and biome edge review; correct map alignment alone did not make it visually acceptable.

The screenshots are Godot 4.6.2 Movie Maker frames from preview-only copies of the native Bamboo Pass scene. Existing road artwork was hidden only in those copies to isolate the candidate. Neither the production scene nor its collision, interaction, state or RNG authority changed. There is no gameplay or collision proof for these material studies.

## Evidence and sources

- `road_review00000000.png` — V1 diagonal overlay in the scene; rejected for route mismatch and grove crossing.
- `road_v2_review00000000.png` — V2 horizontal overlay in the scene; rejected for root intersection and abrupt grove contact.
- `road_compacted_v1.png` — PixelLab drawing `4bce08fa-3b35-4d6d-8d6d-7dfaaacafc2b`, transparent 448×384, compacted center and separated wear flecks.
- `road_compacted_v2.png` — PixelLab drawing `02ff828a-f56e-4051-acc0-11dda51db9c4`, transparent 448×384, centerline at local y≈160, placed at world (512,320).
- `bamboo_road_v1_review.tscn`, `bamboo_road_v2_review.tscn` — isolated scene copies. Both retain the 640×360 V2 review crop and V43 ground study.

Next: inspect the route graph and existing collision-safe margins against the exposed root placement, then review a narrower transition that stays clear of blockers. Continue to keep art studies out of the live map until the road, actors, props and contacts read together.
