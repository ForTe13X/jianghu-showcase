# Bamboo Pass reference-led composition v2

This review-only iteration applies the owner-provided environment references to the existing 32×18 Qinghe Bamboo Pass route candidate. Stoneshard informs foliage framing along the west loop and north approach; Graveyard Keeper 2 and Tales of Kathay inform the grouped 4×3 east field; the brighter open ground around the darker central forest follows the sampled Wandering Sword contrast. The sampled-frame notes are recorded in the [reference review](../../../../reports/next_stage/reference_review_2026-10-06/README.md). These are composition cues, not copied assets or claims about the full games.

## Candidate changes

- Added two outer bamboo groves and edge placements around the west loop and north approach. Road cells and activity marker cells remain free of decorative placements.
- Grouped the twelve field beds into one linked 4×3 plot and increased the east-field wash so the cultivated area reads against brighter terrain.
- Retained the dark central forest backdrop and added bamboo edge props to soften its visible transition into the surrounding terrain.
- Centered the west bamboo camera crop and shifted the east field crop south so the forage marker and all field beds fit in view.
- Kept the 95-cell route graph, four return loops, linked north/south exits, separate cache spur, activities, and 64 px cell scale unchanged.

## Review evidence

The static route audit reports 95 road cells, 98 graph edges, one connected component, and cycle rank 4. The north and south exits connect; the third endpoint is the cache spur. The five conservative 10×6-cell views contain at most two activity markers. The layout has 56 single-cell decorative placements and one pond footprint; the audit confirms these do not overlap routes or markers. The [audit report](audit_report.json) also pins the blueprint and all 12 source asset hashes.

Godot 4.6.2 with Godot MCP Pro 1.16.0 ran the review scenes and saved the full board and five camera crops from in-game `ViewportTexture` captures. All images are 1280×720, representing a 640×360 logical viewport. Godot reported zero editor errors. Image and layout hashes are recorded in the [full-board capture report](capture_report.json) and [camera capture report](camera_capture_report.json).

| View | In-game screenshot | Visible activity markers |
|---|---|---|
| Full board | [Archived Open](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-a70ff4e2faaae67d) | All route and activity anchors |
| North approach | [Archived Open](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-57561893bbc1ee6a) | Clue |
| West bamboo loop | [Archived Open](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-0a175e051a3890e6) | Clue at crop edge |
| East field loop | [Archived Open](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-4a2e87f68f3889bd) | Field forage |
| Southwest wetland | [Archived Open](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-9499407e064fad7e) | Wetland forage |
| Battle/cache spur | [Archived Open](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-5d0893cc196f8d70) | Battle and cache |

## Limits and next step

This is a static composition review, not a gameplay walkthrough or traversal result. The route masks show visual connections only. Collision, navigation, walkability, portal endpoints, inner walls, and authoritative world-battle geometry remain undefined. Candidate art and route data are not registered in the runtime map, and world resources, encounters, saves, settlement, rewards, and RNG were not run or changed.

Use owner feedback to accept or revise this composition. Keep B01 world entry and B02 behind source-backed portal endpoints and inner-wall geometry; continue B01 action and status mapping independently of that topology gate.
