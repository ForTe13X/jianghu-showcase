# Bamboo Pass 64 px route-grid candidate

This is a review-only composition of the existing Qinghe Bamboo Pass candidate art and a 32×18 route grid. It uses 64 px cells and the region scale in the Qinghe encounter blueprint. It does not register a runtime map or alter world data.

## Files

- [Candidate layout](candidate_layout.json) records the cell routes, exits, four activity loops, cache spur, marker positions, biome areas, and candidate art placements.
- [Godot review scene](review_scene.tscn) and [scene script](review_scene.gd) render the layout and candidate art for inspection.
- [Archived In-game capture](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-5553ad5abf20aec0) shows the full composition at 1280×720.
- [Camera-view capture scene](camera_view_capture.tscn) saves five actual-scale camera crops under [camera_views](camera_views/); each capture is 1280×720 for a 640×360 logical viewport.
- [Route audit](audit_report.json) records graph checks and SHA-256 hashes for the blueprint and all 12 source assets.
- [Full-board capture report](capture_report.json) and [camera capture report](camera_capture_report.json) record Godot versions, source layout hash, image hashes, and evidence limits.

## Review results

The static audit found 95 road cells in one connected component, 98 graph edges, and cycle rank 4. The north and south exits are connected; the third endpoint is the cache spur. Every 10×6-cell camera window contains at most two activity markers. The densest window starts at `(14, 1)` and contains the clue and east-field forage markers.

Godot 4.6.2 with Godot MCP Pro 1.16.0 compiled and ran the review scene with zero editor errors. The scene saved the in-game `ViewportTexture` capture. Its SHA-256 is `d941fe613c1ff155a8e939fae8eb82df7b33bcae4b6c8a71cf7142a5cacd5c21`.

The camera capture renders five 640×360 logical views with 64 px cells, including the actual battle/cache view. Their activity counts are clue 1, bamboo 0, field 1, wetland 1, and battle/cache 2. A 64 px cell covers 10×5.625 cells in this viewport; the graph audit uses a conservative 10×6 window and still caps the count at two. In-game screenshots and individual hashes are in [the camera capture report](camera_capture_report.json).

| View | In-game screenshot | Visible activities |
|---|---|---|
| North approach | [Archived Open](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-a92e7d0d09c854a9) | Clue |
| West bamboo loop | [Archived Open](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-f55e59495f299ffa) | None |
| East field loop | [Archived Open](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-8c61a57d2d17dae0) | Field forage |
| Southwest wetland | [Archived Open](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-7617d3e70ef051d4) | Wetland forage |
| Battle/cache spur | [Archived Open](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-551ad0eb0fe97c20) | Battle and cache |

The layout now places 38 single-cell decorative props. The audit checks their source tiles and rejects placements on route cells or activity markers. It also checks the pond footprint against routes and markers.

## Full-kit visual review

Reviewed the eleven-sheet Godot board and the five native-camera captures. The marker silhouettes read as four separate actions: a vertical clue scroll, green forage sprig, horizontal cache chest, and red danger pennant. The danger flag has the strongest accent; the other three remain distinguishable by silhouette and color at the current 24 px glyph scale. The shared forest-green ground, ochre-brown roads and field beds, muted teal water, and slate-blue rock form a coherent candidate palette.

At camera scale, the wetland pond gives its region a clear focal shape and the battle/cache pair reads at the spur without exceeding the two-marker limit. The west bamboo loop and north approach still leave broad open ground; the east-field beds read as separate square plots rather than continuous planted rows. These are composition notes for a later art/layout pass, not runtime defects. The central legacy forest backdrop also has different texture density from the newer 64 px props, so its boundary remains a transition-art issue.

**Review result:** the kit is coherent enough to present for owner review, with bamboo density, field-bed grouping, and the forest/backdrop transition as the main requested refinements. Owner approval remains pending. No candidate art is promoted or registered by this review.

## Reference-led refinement criteria

The source-bound comparison in [the supplied game and design reference review](../../../../reports/next_stage/reference_review_2026-10-06/README.md) uses the owner-provided videos sampled at 25% and 75% of runtime. These are frame observations, not full-game reviews. In those frames, Graveyard Keeper 2 and Tales of Kathay group work areas or buildings into readable compounds; Stoneshard uses surrounding trees to frame a narrow woodland path; and Wandering Sword shifts strongly between a dark village and a bright open landscape. ZERO Sievert's sampled hub makes room boundaries visually explicit. These examples inform composition only; their palettes and assets are not targets for Jianghu.

Compared with those samples, the current west loop has isolated bamboo on broad open ground, the north approach has few framing landmarks, and the east beds read as separated square props rather than one cultivated area. The legacy forest image also meets the newer props at a hard texture-density edge. A later art pass should:

- group bamboo along selected route edges so the west loop reads as a framed passage while its road remains visible;
- compose the east beds as one or more legible plots with a shared edge or planting rhythm;
- add a visual transition at the legacy forest boundary using compatible ground or foliage treatment;
- give the north approach a small number of distinct landmarks without making the route or its clue marker harder to read;
- retain clear visual boundaries between the village, field, wetland, and wooded spaces.

Keep the existing static checks as candidate constraints: 95 connected road cells, four return loops, linked north/south exits, a separate cache spur, no props on route or marker cells, and at most two activity markers in a conservative 10×6-cell camera window. These checks do not establish collision, walkability, or authoritative portal geometry. The design-philosophy contact sheet also suggests a presentation check: keep the route image primary and put only a few decision-relevant callouts beside it. That is an application of sampled slide framing, not a claim about the talk's complete method.

## Limits and next step

This board and its five camera crops are static visual review, not a gameplay walkthrough. The connector masks describe appearance only. Collision, navigation, walkability, portal endpoints, and interior walls are not defined here. The selected cells and activity markers do not change encounter, resource, save, or RNG authority. No art approval or runtime registration is claimed.

Next, use owner feedback to accept or revise the candidate kit. Keep runtime map wiring behind that art decision and the source-backed alley geometry review; B01 world entry and B02 stay closed.
