# Bamboo V36 — bounded seam repair, south join rejected

Date: 2026-09-26. **Preserve as a rejected final-ground candidate.** The north/east finish improves those contacts, but the recorded south crossing still exposes a straight material cut near world y768. [V37](../bamboo_v37/REVIEW.md) repairs that remaining local defect. Neither development recording is evidence of the later normal layered helper.

## Source and assembly

[GENERATION.md](GENERATION.md) contains complete prompts, IDs and decisions for four regular PixelLab inpaint jobs:

| Stage | Job / seed | Native crop | Decision |
| --- | --- | --- | --- |
| Southwest | `739da8de-4fb1-4a18-af0b-d756ddb58fa3` / 260957 | 512×256 | Retained under its binary mask. |
| East and caps | `3db6dfc5-3a44-46c9-a3ba-836ff6f4ed00` / 260958 | 512×512 | Retained under its mask; unsolicited northern notch/east dirt spur removed by the native finish. |
| Southern middle | `cc88e660-65b5-4839-8c8d-f411f2c1abe8` / 260959 | 512×256 | Retained under its mask. |
| Northern notch | `cfae1312-f6b0-48b9-8b65-285f0680303a` / 260960 | 370×192 | Rejected: a pale, flat patch retained its mask silhouette. Its pixels are excluded from the final assembly. |

All four returns completed and are retained as source evidence. [repair_seams.py](repair_seams.py) merges only each job's owned pixels into the current base. The three retained stages are rebuilt in [native_boundary_finish.py](native_boundary_finish.py), which then selects 62,306 same-coordinate pixels from the existing shaded native PixelLab terrain context under a curved north/east mask; 60,592 pixels change at this finishing step. No scaling, recoloring or alpha blend is introduced by that selection. Source shade was already present in the inherited reference; exact GPU equivalence is not asserted by a source hash.

The final ground remains **1042×512**, world origin `(358,288)`. The outer 32px ring, upper V34 interior `[64,64)..[672,352)` and **44,106 road-owned pixels** remain exact. The former V34 southern band `[64,352)..[672,392)` was explicitly reopened. Mask reports, final images, recipe/reference hashes and independent reconstruction checks are pinned in [EVIDENCE.json](EVIDENCE.json). The preserved V35 source snapshot is unchanged.

## Live comparison

The adapter [bamboo_district_seam_tour.gd](../../../../labs/standalone_qinghe/bamboo_district_seam_tour.gd) extends the immutable V35 driver and substitutes only the ground texture. Its original Encounter renderer and private overlay retain V35's fourteen objects, seventeen candidate bases, route, normal follow-camera and canonical action dispatch. The initial Bamboo tile and transient foot `(480,668)` are staged in `user://bamboo_district_candidate_tour_saves`; inventory/rewards are not staged. It is not a continuous Town trip.

[district_seam_tour.mp4](district_seam_tour.mp4): **H.264, 1280×720, 30 fps, 1,279 frames, 42.633333 seconds**. SHA-256: `3C2A348CF8958655789797A166A8BC625E6E4582EEEB8465BB0575062B35823A`.

The rendered [log](district_seam_tour.log) records **2336.39382624626 logical pixels of accepted input-driven movement**, **19 blocked push frames** at the pavilion post, gap entry, narrative and forage completion. Narrative state is valid, unchanged and saved; forage changes state, remains valid and matches its save. This run's forage receipt is `搜得：琥珀珠, 轻竹甲, 货资 2 份`. Loot differs between fresh isolated runs and is not a terrain regression. Main preserves the local position at both action returns; the final foot is `(874.8223,631.8019)`.

The capture operator reported Godot MCP Pro compilation of the V36 adapter as valid and Movie Maker process exit 0. The on-disk log independently contains the completion and 1,279-frame recording markers. Movie metadata was independently read with ffprobe. These claims cover this development adapter, not a newly integrated screen/helper, full GUT, exports or all regional routes.

## Visual decision

[South crossing](runtime_south_join.png) at 12.5s was independently inspected alongside V37's matching frame. A straight clearing-to-moss boundary remains across the screen near world y768. Successful movement over it does not make the material join acceptable. Retain V36 as evidence of this failure; do not promote its final ground.

Other stored comparison stills and their hashes are indexed in [EVIDENCE.json](EVIDENCE.json). The north/east source finish is useful, but repeated outer ground, the brighter district tree, full-map ecology and the five other biomes remain unfinished. Continue with V37's bounded south repair and separate normal-integration evidence.
