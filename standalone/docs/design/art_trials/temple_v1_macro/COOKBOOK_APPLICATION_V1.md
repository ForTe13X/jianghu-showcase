# Temple production-art contract from the PixelLab cookbook

Source: `D:/Documents/Dev/pixellab/COOKBOOK.md`, chiefly its geometry-first decisions and Recipes 3, 4, 10, and 11. This is a brief for the next Temple composition pass, not runtime art or visual approval.

## Scene contract before generation

- Work at the 2048×1152 encounter footprint with a 640×360 gameplay camera. Preserve the native 688×384 Temple master at `(680,384)` and the 160px south stair opening in the V1 blueprint.
- Use the existing high top-down view and native pixel density. Put the player sprite into every interior/furnishing scale check. Keep the Temple master visible as context for terrain and architecture repairs.
- Own the layers separately: continuous woodland ground; Bézier path and shoulders; raised terrace/foundation; rooted forest groups; movable props and actors; blockers and action anchors. The authored Temple painting must not become a flattened replacement for these systems.
- Keep the canonical scene, state, save, RNG, battle and action owners intact while the composition is reviewed in an opt-in scene.

## Next representative set

| Role | PixelLab operation | Reference and bounds | Review gate |
| --- | --- | --- | --- |
| Woodland ground | Create one coherent high top-down material set or contextual map patch | Approved Temple master crop; first test covers the stair and one outer forest camera. Avoid distinct large clumps in a repeatable tile. | Native 640×360 moving camera shows no obvious grid or isolated rectangular ground island. |
| Terrace contact | Bounded contextual inpaint, then keep only the owned terrain pixels | Include both accepted courtyard edge and outer ground in the processing selection. Preserve the 160px stair gap; record mask and exact outside-mask comparison. | Stair, wall and path read as one elevation change across left, center and right cameras. No invented boulder or hard seam. |
| Forest mass | Reuse a small family of accepted transparent rooted trees/understory as PackedScene groups | Match the approved Temple palette and the representative dark fir; vary silhouettes and clear the authored routes before multiplying instances. | Large connected patches read as forest at whole-region and player scale; visible roots align with solid bases and leave E approaches clear. |
| Site props | Create separate objects and state variants only after the regional terrain passes | Use the accepted Temple art as style reference; specify native size, view, direction, transparent padding and interaction footprint. | Each prop has an anchor and a real Main-host action or a documented decorative role. |

## Decision order

1. Inspect the whole region and choose ground, route, water/stone and forest ownership before generating details. V10's repeated 256px ground and four repeated wall modules are diagnostics, not accepted style references.
2. Make one bounded terrain/architecture sample with accepted neighboring context. Inspect source output and its scene-layer integration at native size. After two failed variants, revise the geometry, mask or reference instead of continuing prompt retries.
3. Test the south stair, both side joins and at least one outer branch with the moving camera. Check route collision, visual foot/base alignment, and action approach space independently.
4. Only then expand the forest group and furnishings. Record PixelLab job/image IDs, seed/settings, size, projection, crop or mask, SHA-256, and accepted/rejected decision in `SOURCE_ASSETS.md`.
5. Admit to normal `ruined_temple.tscn` only after whole-region composition and Main-host movement/action evidence pass. Keep screenshots and MP4 as separate visual and gameplay evidence.

This contract follows the cookbook's distinction between generated image quality and game-ready collision, navigation, occlusion and interaction. It also addresses the observed V10 failure: the region needs a shared terrain/terrace composition before another small prop or local seam edit.
