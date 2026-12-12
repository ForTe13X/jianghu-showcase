# V62 terrain-only Bamboo district candidate

This trial follows `D:/Documents/Dev/pixellab/COOKBOOK.md` recipes 4, 10, and 11: define geometry and terrain roles before detail, keep movable objects separate, and review seams and movement in the actual game.

`make_material_plan.py` assigns six terrain roles across the 688×384 district: open moss, shaded forest, wet soil, slate water, road shoulder, and compacted road. The labelled plan and original master served as layout and style references for a PixelLab Pro generation. The ground-only output is `pixellab_district_ground_688x384.png` (job `5f3cb92a-d2b4-44f2-b99e-9483d11c6d65`, asset `9b187f5e-00e1-5cb5-bf45-cec0e50d21ff`, seed `260963`, 40 generations, SHA-256 `A83472B666D3FB6141D97AD2CF4F0C3AA0781DA1CB27DEF5452E9DDBABAACCD1`). Trees, buildings, blockers, actors, and interaction anchors remain separate scene instances.

The material geometry gives the west entrance at world `(680,608)` and joins the V7 inner west loop. The five district blockers have at least 24.67 px from the proposed road centerline under this local plan; this does not prove full-game navigation.

**Visual decision: candidate only.** The PixelLab ground has a bright, differently textured center, broad water at the lower right, and hard contacts against the outer terrain. `district_placement_preview.png` exposed a west-road mismatch with the old route; V7 corrected the route topology. The V7 moving-camera frames then exposed a visible vertical contact at the district's west edge and a horizontal contact north of its lower road. See `../../../../labs/standalone_qinghe/evidence/bamboo_bezier_layer_v7/EVIDENCE.md` for the gameplay run. No normal Bamboo scene asset was replaced.

Next: make a small, contextual ground-only seam mask; use Crop to Mask, compare outside-mask pixels exactly, then inspect the result beneath the separate instances at native game scale while the camera moves. Reject the edit if palette, road join, or forest-floor continuity still breaks.
