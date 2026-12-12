# Bamboo Pass v1 — normal layered district resources

Date: 2026-09-26. This package now renders in the **normal Bamboo Encounter screen**. It promotes the accepted V37 ground and V35 native object composition into imported runtime resources. Its scope is the west interface and central district, not a completed 2048×1152 Bamboo region or all six biomes.

## Source identity and native copies

[SOURCE_ASSETS.json](SOURCE_ASSETS.json) maps all **13 PNGs** to their preserved source files with complete SHA-256 hashes. Every destination is byte-identical to its source; no production-copy resizing, recoloring, repainting or alpha change is applied. Eleven unique transparent object images supply fourteen placements; the twelfth image is native 1042×512 ground. [layout.gd](layout.gd) uses explicit imported-resource preloads; [objects.json](objects.json) preserves the source placement record. Blueprint, contact-sheet and collision-guide pixels are excluded.

| Runtime file | Native size | PixelLab lineage |
| --- | --- | --- |
| `bamboo_edge_mass_candidate.png` | 128×160 | Job `32061831-f6ce-49b8-9f6c-d287599eff48`; V29/V34 source chain. |
| `hero_tree_trunk_candidate.png` | 128×128 | Job `9fa0a427-2d43-4a86-9ff6-baa154a3b5d4`; separate rooted trunk. |
| `hero_canopy_candidate_14.png` | 160×160 | Job `df364bc9-0312-4b8c-823d-d8d7ad54e089`; separate canopy. |
| `understory_low_19.png` | 96×64 | Job `063bbec9-9caa-4356-83c5-e6d25c5a1d48`; two placements. |
| `dense_bamboo.png` | 256×192 | Job `c83f0cbd-6142-4ff4-af8a-e9ce45694a10`, seed 260936. |
| `bamboo_edge_culms_26.png` | 160×192 | Job `0ca50ed9-d86a-4de9-b62f-ea1a496f2cac`; two placements. |
| `low_forest_edge.png` | 192×64 | Job `ba37ee6c-b09a-4424-b8c4-007649994ef8`, seed 260940. |
| `bamboo_lateral_candidate.png` | 160×160 | Job `f84fac71-26f6-4f9e-880f-8d9a56f2cc5a`, retained southwest source. |
| `bamboo_lateral_corridor_v47.png` | 160×160 | PixelLab Pro Flash edit job `8954d402-5bed-4a8b-af4c-cce2cfa7fcf6`; V47 southwest route-clearance variant. |
| `district_tree.png` | 224×256 | Job `43bc3eb1-c310-4e49-9474-38ade3655a75`, seed 260955. |
| `stone_pavilion_clean.png` | 224×160 | Job `4f8a3dc7-0ef5-4eb7-8e5a-939038f7f6f0`, seed 260952; declared binary-alpha floor removal in V35, 3,307 removed opaque pixels and no RGB edits. |
| `stone_cluster.png` | 128×128 | Job `3a505c3a-a9f4-4b6e-8dbf-df6d2a918e8e`, seed 260946. |
| `ground.png` | 1042×512 | Exact V37 ground, SHA-256 `41FC21A69F7921B288B41636418533583BCBCCECC2BD2706361B9318A2BCA37F`; native PixelLab terrain/inpaint/source-selection chain. |

The [V35 source manifest](../../../../docs/design/art_trials/bamboo_v35/SOURCE_ASSETS.json) records earlier provider IDs, edit histories, dimensions and hashes. [V36 generation](../../../../docs/design/art_trials/bamboo_v36/GENERATION.md) records four seam-repair inpaints; the pale northern return was rejected. [V37 review](../../../../docs/design/art_trials/bamboo_v37/REVIEW.md) records the accepted irregular south finish: 64,033 owned pixels, 57,766 changed pixels, including 123 retired road pixels copied from native moss one 64px cell left. The outer ring and 44,106 road pixels stay unchanged. V36/V37 development recordings remain separate historical evidence.


### V47 southwest corridor trial

`bamboo_lateral_corridor_v47.png` is a PixelLab Pro Flash edit of the original southwest clump. The 160×160 transparent sprite retains the existing prop placement `(438,641)`, sprite offset `(-88,-145)`, and rooted footprint `Rect2(-20,-21,40,28)`. Its cleared right-side alpha band gives the existing west road branch at x≈480 visible space beside the bent cane. The V47 art review and PixelLab prompt/hash are in [bamboo_v47/REVIEW.md](../../../../docs/design/art_trials/bamboo_v47/REVIEW.md) and [SOURCE_ASSETS.json](../../../../docs/design/art_trials/bamboo_v47/SOURCE_ASSETS.json). Its normal Main-host movement/collision trial and current acceptance boundary are indexed under `labs/standalone_qinghe/evidence/bamboo_v47_corridor/`.

## Runtime ownership and authority

[SkeletonEncounterLayeredRegion](../../encounter_layered_region.gd) mounts ground at `(358,288)` with ownership core `Rect2(390,320,978,448)`. Whole legacy views are retained or retired by ground-contact position, so a canopy crossing the core does not remove its outside trunk. One retained selection drives both rendering and rebuilt legacy collision. Fourteen native objects add their seventeen authored bases; duplicates are removed. The recorded normal report is **18 retained / 1 retired props, 24 retained / 4 retired nature views, 14 objects, 36 final blockers**.

Ground renders after the inherited Shade. A common Y-sort layer contains retained scenery, native objects, player and NPC proxies. Retained legacy scenery receives its former shade through the dedicated shader; actor texture/animation, patrol, awareness and positions remain owned by the original screen. The player shadow is a sibling under the foot carrier, preserving its original size. Action markers/UI stay above the world. This source description and the capture support visible behavior; no claim of exhaustive per-pixel GPU shade equality is made.

The normal screen attaches this helper only for `bamboo_pass`. It restores a requested local position **after** the final blockers exist, then synchronizes movement/animation/patrol views. Main, `SkeletonGameState`, resource pools, save and gameplay RNG remain the canonical authorities. The helper does not add save fields or actions.

## Normal gameplay evidence

[bamboo_normal_runtime_tour.mp4](../../../standalone_qinghe/evidence/bamboo_normal_runtime_tour.mp4) is H.264 **1280×720, 30 fps, 1,305 frames, 43.5 seconds**, SHA-256 `A9CAB7F2D0C59A48C262B28D3BE158E4D69E07E0548B2167D7EDED10D5A4EE3D`. [bamboo_normal_runtime_EVIDENCE.json](../../../standalone_qinghe/evidence/bamboo_normal_runtime_EVIDENCE.json) pins the capture, seven inspected stills, production PNGs/imports/layout, helper/screen, tests, driver and inherited base driver.

The new driver uses input/assertions only: `_attach_candidate` checks the normal report and pavilion bases, and adds no private terrain/actor/collision overlay. It stages the Bamboo tile and initial transient position in an isolated save, then records **2422.92788624763 logical pixels** of actual input-driven traversal, **19 blocked post-push frames**, pavilion entry, narrative and forage. E starts from foot `(1165.995,508.5263)` inside the retired old pavilion rectangle; Main recreates the normal screen and preserves the exact local position. Narrative state remains valid, unchanged and saved. Forage returns `琥珀珠, 轻竹甲, 货资 2 份`, with changed/valid/saved state. Final foot is `(874.8223,631.8019)`. No resource reward is staged.

The capture operator reported Godot MCP Pro compilation of helper, normal screen and normal driver as valid; headless and rendered exits were zero. Logs independently contain completion markers. The focused Encounter + layered integration suites report **19/19 tests, 554 assertions**. The new tests cover imported resources/native placements, two retained boundary-prop fixtures with matching bases, pavilion E through Main/recreated screen/state/save/RNG checks, and the untouched Temple presentation. A test-only RNG assertion was tightened after that focused run. The subsequent complete GUT run passed **3,150/3,150 tests, 97,851 assertions, 101 scripts** in **541.505 seconds**, with one deprecation and process exit 0. The final log is `labs/standalone_qinghe/evidence/full_gut_20260926_layered.log`, SHA-256 `53F4CF0E5290C473D9402719DDD71C01413FFFC5E0E57D20903F09FB8A4C68F4`. The documentation reviewer independently read the terminal summary and hash; process exit is from the capture operator. Runtime code remained unchanged since the movie, and the full run used the tightened test. This is current code regression coverage, not full-region visual acceptance.

## Visual and validation limits

The seven recorded frames show the west connector, repaired south join, post contact, receipt inside the pavilion, open gap, north approach and forage. They were reviewed at native gameplay scale by the capture operator and independently by the documentation reviewer. The local package is usable in normal gameplay. Outer terrain repetition, the brighter district tree, complete Bamboo ecology/loops, the other five biomes and broader Town/actor/furnishing polish remain work. This staged local tour is not continuous Town acquisition/travel, all-region collision/depth validation, exported-build verification or completion of the reimplementation goal.
