# Bamboo V35 — wider district candidate and live tour

Date: 2026-09-25. **Retain as a development candidate; do not admit to normal Encounter rendering.** The wider moving-camera recording demonstrates local traversal, a pavilion post collision, open pavilion entry and two existing canonical actions. It also exposes visible terrain joins that require a subsequent revision. Preserve these V35 assets and captures as the reviewed snapshot.

## Scope and sources

The candidate covers native **1042×512** ground at world `(358,288)`, with an ownership core `[390,320,978,448]` and fourteen independent object instances. It extends the [V34 route correction](../bamboo_v34/ROUTE_AUDIT.md) into the old district, replacing baked tree, pavilion and stone imagery with transparent sources and explicit object feet. The normal renderer and catalog remain unchanged by this development driver.

[SOURCE_ASSETS.json](SOURCE_ASSETS.json) is the preserved **pre-tour source snapshot**: seven completed V35 PixelLab jobs, 56 image records, 31 metadata/recipe records, native dimensions, hashes, source IDs, masks and placements. [EVIDENCE.json](EVIDENCE.json) separately pins the final driver, configuration, art, logs, movie and screenshots. Earlier source/contact reviews describe the state before this live tour; they are not gameplay evidence.

| Source group | Derivation and decision |
| --- | --- |
| Ground | [GROUND_SOURCES.md](GROUND_SOURCES.md) records the actual runtime terrain context, V34 retained interior, three bounded PixelLab inpaints and exact route assembly. Changed pixels remain inside the declared binary masks. The outer 32px context ring is retained; 44,106 road-owned pixels avoid that ring. CPU reconstruction of the inherited Shade does not establish exact GPU edge equality. |
| District tree | Native transparent 224×256 PixelLab tree, object `458e0b02-97bd-44a3-a095-e490d20cfead`, job `43bc3eb1-c310-4e49-9474-38ade3655a75`, seed `260955`. Its placement moved 56px left to clear the north spine. Retain for development review; the fine, bright foliage differs from the darker western canopy. |
| Stone pavilion | [PAVILION_REVIEW.md](PAVILION_REVIEW.md) records the rejected ceremonial-gate result and retained second native 224×160 pavilion. A declared alpha-only mask removes 3,307 opaque soil pixels with zero RGB changes and zero changes outside the mask. Five small post/bench bases replace the former solid building rectangle in this candidate. |
| District stones | [STONE_REVIEW.md](STONE_REVIEW.md) records one native transparent 128×128 PixelLab result, object `fd9963ca-187e-40b7-b4b5-d6009dda49ac`, job `3a505c3a-a9f4-4b6e-8dbf-df6d2a918e8e`, seed `260946`. Its base `[1007,658,98,43]` follows the lower rock group; the tall silhouette is not a solid full-height rectangle. |
| Vegetation | Earlier native V29/V34 bamboo, canopy, trunk and understory sources are translated into this wider layout. New candidate objects use their native pixels at 1:1 scale. Blueprint, contact-sheet and footprint-guide pixels are excluded from runtime art. |

## Live ownership and depth

The development scene is [bamboo_district_candidate_tour.tscn](../../../../labs/standalone_qinghe/bamboo_district_candidate_tour.tscn), driven by [bamboo_district_candidate_tour.gd](../../../../labs/standalone_qinghe/bamboo_district_candidate_tour.gd). It creates the real Main scene and uses a separate `user://bamboo_district_candidate_tour_saves` save. It stages the Bamboo tile and initial transient actor foot `(480,668)`, enters through the real World entry, and then moves through the normal screen/Input path. It does not stage inventory or resource rewards.

The overlay sits after the existing Shade and before actors/action UI. The original district Backdrop is hidden for the study. Three legacy props and four nature nodes intersecting the ownership core are hidden. Transient blockers are rebuilt from retained visible legacy prop kinds through the existing `_add_prop_blocker`; unknown source kinds fail the driver. This retires the original five district rectangles and the bases of hidden props together.

The runtime records **25 original blockers → 17 rebuilt retained blockers + 17 candidate bases = 34**. Sixteen retained visible props supply the seventeen rebuilt blockers. Four whole retained prop/nature visuals intersecting the ground halo are copied above the overlay, preserving their existing display size, modulation and flip settings, then their original render nodes are hidden. This prevents new ground from covering a retained visible object while its collision stays live.

Player and NPC visual proxies share world-space Y-sort with the candidate objects. The original actor nodes remain the movement, animation and interaction authorities. The normal Encounter follow-camera stays active; the driver does not fix the world root. At both canonical action returns, Main recreates the screen, the overlay is reattached, and the driver checks that the transient player position was preserved.

## Recording and inspected frames

[district_candidate_tour.mp4](district_candidate_tour.mp4): **H.264, 1280×720, 30 fps, 1,279 frames, 42.633333 seconds**. SHA-256: `018D5DDD136E4AFE326F1108704ABBE5228A459FBE0ED2500EF92F7AADDDD39B`.

The seven MP4 stills below were visually inspected. Their file dimensions and hashes are in [EVIDENCE.json](EVIDENCE.json).

| Time | Still | Observation |
| --- | --- | --- |
| 7.8s | [Connector](runtime_connector.png) | Player traverses the west connector through the district with separate foliage, tree and stone bodies. |
| 12.5s | [South join](runtime_south_join.png) | Player reaches beyond the ground halo. The straight horizontal material boundary near world y768 is plainly visible. |
| 18.5s | [Pavilion collision](runtime_pavilion_collision.png) | Player presses against the front-left post base; the log establishes blocked input. The eastern material boundary is also visible. |
| 20.5s | [Pavilion receipt](runtime_pavilion_receipt.png) | The existing `察看石亭` action has delivered its canonical narrative text. |
| 22.9s | [Pavilion gap](runtime_pavilion_gap.png) | Player enters between the front posts to the space below the bench. Removed source-floor pixels allow the candidate ground to show through. |
| 30.4s | [North approach](runtime_north_join.png) | Moving camera reveals the unchanged repeated outer terrain and road system while the player approaches beyond the northern halo. Exact endpoint comes from the route log. |
| 41.1s | [Forage receipt](runtime_forage.png) | Existing forage returns its saved canonical reward after the full local route. |

## Measured gameplay evidence

The final rendered [district_candidate_tour.log](district_candidate_tour.log) records **2336.39382624626 logical pixels of accepted movement**. The actor crosses the connector, follows the stone bypass, exits the southern halo to actual foot `(1040.294,824.1735)`, returns to the pavilion, enters its gap, follows the audited north spine to `(1071.223,265.5183)`, returns and reaches the live forage marker. The halo spans y288–800. This proves those recorded local north/south crossings are traversable; it does not make their visible joins acceptable.

At the pavilion front-left base `[1132,503,28,12]`, real input moves the actor from `(1146.005,539.4724)` to `(1146.005,515.8724)`, then records **19 blocked push frames** and a rejected next 4px step. The driver requires at least three blocked frames, returns to the approach and only then invokes the action. The seventeen candidate base-center rejection checks printed at attachment are geometric queries; they are not seventeen independent movement tests. Gap entry reaches `(1202.864,500.833)` before returning through the opening.

E is dispatched through `Input.parse_input_event` only when the requested action is both enabled and the screen's nearest action. There is no direct action-button fallback. The existing pavilion action returns `亭柱留有新磨出的绳痕，石阶旁还有被靴底压断的嫩竹。`; canonical state stays valid, unchanged and equal to the save before and after that narrative receipt. The same validity, unchanged-hash and save checks pass before forage. Its receipt is `搜得：毒药粉, 轻竹甲, 货资 2 份`; the resulting state is changed, valid and equal to the saved state. The final actor foot is `(874.8223,631.8019)` and rendered camera offset is `(555,408)`.

The driver fails on unexpected canonical state changes during movement/narrative, a missing nearest action, a movement stall, failed collision proof, missing action return or a 90-second limit. The final [headless_tour.log](headless_tour.log) reaches the same movement/action completion. Its final camera `(555,246)` differs from the rendered viewport; headless output is logic evidence, not a substitute visual comparison.

Godot MCP Pro's initial script check exposed `save_matches` type inference; the final driver uses explicit `bool`, and the repeated check returned `valid: true`, `Script compiles successfully`. The root capture operator reported final headless and rendered process exit codes of zero. The on-disk logs independently contain successful completion markers. No new full GUT run, export verification or production admission is claimed for this slice.

## Visual decision and next revision

**Keep this useful live candidate and its recording; normal production admission remains blocked.** The separated pavilion, stones, tree, readable route, open pavilion gap and local canonical actions are concrete progress. The capture also shows these remaining art problems:

1. The south material transition is a straight line near world y768, visibly separating the candidate clearing from the repeating old ground. Successful crossing does not resolve that seam.
2. The eastern transition near world x1318 reads as a vertical rectangular boundary beside the pavilion. Matching the far outer ring did not remove this internal material cut.
3. The new tree is brighter and more finely textured than the western canopy. Wider normal camera views expose the old repeated terrain beyond this package.

Repair the south/east material joins in a new revision, retain source/mask ownership, and recapture both crossings with the normal camera before deciding on production integration. Preserve V35 as evidence of the current failure. This tour does not establish continuous Town→Bamboo travel, battle art, all-region collision/depth, all interiors/furnishings, exported-build behavior, or the full standalone reimplementation goal.
