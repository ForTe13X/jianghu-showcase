# Escort Yard: one landscape owner, opt-in macro trial

Date: 2026-10-03. World frame: 2048×1152. This is a production-art candidate plan, not a replacement for the approved courtyard or a change to the normal map.

## Existing evidence

V19 confirms the playable three-road topology and replaces some disconnected soil wedges with grass, yet its [whole-map capture](../escort_v1_macro/escort_macro_candidate_v19_full.png) still reads as four separate pieces: a detached west tree grid, a courtyard rectangle under a straight north strip, three brown road plates, and two rectangular crop plates. Its [north camera](../escort_v1_macro/escort_macro_candidate_v19_north.png) exposes the flat sheet edge behind the high roof. V27/V28 put a separate ImageGen forest behind the roof; the [V28 north capture](../escort_v1_macro/escort_macro_candidate_v28_north.png) still has pale source-sky rectangles and different tree scale, so they failed visual admission. The protected [688×384 courtyard source](../../../../labs/skeleton_lab/assets/encounter_tiles/escort_yard_wilderness_688x384.png) remains the architecture and yard authority.

## One composition map

| World area | New landscape background owns | Existing authored layer retains |
| --- | --- | --- |
| West `x0..700` | A contiguous, damp forest floor and understory with an irregular light edge; density extends toward the northwest of the compound. | V12 navigable trees, west wagon, forage and engage anchors, blockers. |
| North `x600..1500, y0..440` | Forest depth behind the full roof skyline, tied to the west forest rather than a thin level canopy strip. | Every protected courtyard roof, wall and actor pixel. |
| Yard `x680..1368, y384..768` | Only hidden underlay ground and safe backdrop pixels through the existing conservative roof matte. | Approved courtyard bitmap, yard architecture, gate, actors, four inner actions and collision. |
| East `x1400..2048` | One irregular worked-earth and grass zone connecting the two fields, with restrained hedges around the open east corridor. | Existing crop rows, farmstead, milestone, clue anchor and east route. |
| South `y760..1152` | Continuous grass/soil transition across the gate approach and west/east road junction. | Existing three Bézier centerlines and route widths, spawn/action locations and playable collision. |

The production background must be an opaque, single 16:9 world image without buildings, crop rows, wagons, people or labels. At the center courtyard footprint it should be subdued ground because the approved source will cover it. Clear broad soil corridors follow the **existing** west `(505,850)→(1034,830)`, south `(1024,758)→(1056,1152)`, and east `(1065,874)→(1510,548)→(1530,258)` routes. Reuse the current Bézier mesh roads as exact route authority above the background. The new image is material and ecological continuity, not new collision or action geometry.

## Acceptance gates

1. Native whole-map capture shows a connected forest, yard setting, roads and eastern agriculture without rectangular plates or a background scale break.
2. Native north camera shows the approved high roof and wing roofs cleanly against the north forest. Any pale source-sky rectangle or new building repaint fails.
3. Native west/gate/east camera shows the existing road core open under player scale and the seven actions reachable. A static pass can reject art before gameplay.
4. If visual gates pass, run Main-host ordinary movement/action evidence with unchanged canonical state and world RNG during observation. No normal-map promotion is implied by this opt-in trial.

Protected source SHA-256: `FDAD80670254CC301A31C37805BCA741BEB08B69A6E6BE4044F6DCDD7F857782`. No PixelLab calls are permitted for this pass.
