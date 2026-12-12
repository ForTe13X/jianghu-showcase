# Bamboo west-loop route fit V45

Date: 2026-09-28

## Geometry and render findings

The Bamboo road is generated in `legacy_encounter_view.gd` from `SkeletonEncounterTileCatalog.BAMBOO_BRANCHES`, in 32px render cells. The west branch resolves to the L-shaped leg around the review crop: center x≈480 from y≈352 south, a short east leg to x≈544, and a north continuation at x≈544. The candidate layer is placed at (448,320), matching this geometry. This corrects V44's mistaken diagonal and y=480 centerline trials.

The native curved-road painter stamps the road atlas at radius 5.5, about 11px across. The V45 path source is 25px wide; the V46 narrow variant uses an approximately 11px center strip. The V45 frame was pixel-identical to V43 because its review camera cropped the candidate out. Project logical resolution is 640×360. At camera position (710,500) and zoom 2, its world view is approximately x=550..870, y=410..590. The road sprite begins at (448,320), and its opaque west leg is around x=471..489, placing nearly all of it west of the camera. The dual-texture test showed V44 because that strip was at x=760, inside the crop. The direct script capture used a different crop and showed the road. This is a camera framing issue, not an asset import or renderer failure.

Therefore V45 remains a failed visual-fit study, but its Movie Maker mismatch is explained. The V46 corrected crop displays the narrow route layer in context. That view reveals a different composition conflict: the road crosses the prominent bent cane in the southwest bamboo clump. Moving the whole clump left by 24px clears the road but crowds the neighboring bamboo group, so that preview is also rejected. The west opening edit changed zero pixels because it targeted transparent space; the southwest opening removes pixels from the visible bent stalk and leaves detached tips. Neither edit is suitable. The runtime map, collision, interactions, route, state and RNG remain untouched. No gameplay recording or collision test was produced for this art-only change.

## Evidence and provenance

- `west_loop_road_v1.png` — PixelLab drawing `37eae660-db7f-4bfc-9a35-78c1a8531b5c`, 448×384 transparent L-shaped path.
- `west_loop_road_narrow.png` — PixelLab drawing `5cc3ea9f-94ee-425b-b64f-5f20ef5e004a`, narrower center strip, retained as a preview candidate only.
- `bamboo_west_loop_road_review.tscn` and `bamboo_west_loop_road_ontop_review.tscn` — preview scene and high-z diagnostic using the original too-wide V45 layer and the earlier, overly tight camera.
- `road_asset_test00000000.png` and `road_dual_asset_test00000000.png` — minimal and side-by-side Movie Maker diagnostics; the west road lies outside their world-space camera crop.
- `road_script_capture.png` — direct script capture with a different crop that shows the road; the corrected crop proof is in `../bamboo_v46/REVIEW.md`.
- V46 canopy gap candidates and native-scale inspection are recorded in `../bamboo_v46/REVIEW.md`.
