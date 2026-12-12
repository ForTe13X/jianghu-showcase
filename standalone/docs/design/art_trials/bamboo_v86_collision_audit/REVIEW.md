# Bamboo V86 collision and occlusion audit

**Scope:** diagnostic of the complete opt-in V85 Bamboo candidate mounted by normal `Main → World → Encounter`. No V85 scene, texture, collider, state rule, or normal `bamboo_pass.tscn` was edited. The V86 scene and script are reusable test fixtures.

## Physics method

[`capture_shoulder_audit_v86.tscn`](capture_shoulder_audit_v86.tscn) stages Bamboo through `SkeletonMain`, mounts the same V85 candidate stack as its gameplay recording, then reads the actual player's `12×6` feet rectangle and collision mask `1`. Godot 4.6.2 Compatibility rendered a non-headless 1280×720 run that exited 0; see the [run log](capture_shoulder_audit_v86.log). At every eighth 3 px baked Bézier point it tests that exact shape against the live physics space at the center and at ±12, ±24 and ±36 px along the local normal. A 7 px inset excludes queries beyond the 2048×1152 region. The [JSON](shoulder_audit_v86.json) records all 1,386 foot placements, hit paths, coordinates and per-route counts. Its SHA-256 is `2934D6B5634152FE985C6DF56082762E388D485FD99AE0412254AF7178C1F25C`.

| Route | Sampled centers | Center | ±12 px | ±24 px | ±36 px |
| --- | ---: | ---: | ---: | ---: | ---: |
| North to district | 27 | 0 blocked | 0 / 54 | 0 / 54 | 0 / 54 |
| District hub | 22 | 0 | 0 / 44 | 0 / 44 | 1 / 44 |
| District to south | 38 | 0 | 0 / 76 | 0 / 76 | 2 / 76 |
| West branch | 41 | 0 | 0 / 82 | 0 / 82 | 0 / 82 |
| East branch | 70 | 0 | 4 / 140 | 5 / 140 | 6 / 140 |

All **198 sampled center placements are clear**. The 3 non-east hits at 36 px are the existing district `Base_02` and `Base_01` blockers. The 15 east-branch hits are all the existing field `Props/_TextureRect_10/Body` over a short span at x≈1697–1807, y≈474–501. This is a local shoulder restriction, not a blocked centerline. The V80 farm-access candidate shifts that field to `(1774,526.56)`. Its unchanged footprint `Rect2(-80,-166.56,160,136)` then occupies x=1694–1854 and y=360–496. For example, the east center `(1733.64,510.59)` is free, while the +12 px north-side foot `(1732.92,498.61)` overlaps the fence collider because the player's rectangle extends from foot y−6 through y. Thus the full 48 px ribbon cannot be described as unobstructed player space at that contact, even though the V85 centerline movie passed.

The [coordinate plot](field_shoulder_geometry_v86.png) is rendered directly from the JSON and the installed field footprint, with its [SVG source](field_shoulder_geometry_v86.svg) and [plot script](render_field_overlap_v86.py). The [43-second decoded V85 gameplay frame](east_frame_43.png) shows the actual field fence beside that road bend. It supports visual context; the plot and physics JSON establish the measured overlap. Both indicate a field edge that needs a moving-camera alignment check before deciding whether to change the collision footprint or painted verge.

## Forest and occlusion observations

The mounted candidate contains 26 instanced `TrunkFootprint` static bodies and 26 associated `CanopyMass` sprites. All 26 canopy sprites report `z_index = -8`, behind the player layer. None of the sampled center or ±36 px shoulder placements hits those trunk bodies. The [north shoulder screenshot](north_shoulder_pose_v86.png) shows one clear, presentation-only player placement at world foot `(982.27,152.15)` between the V79 and V83 forest masses; the actor is visible at this camera. The screenshot SHA-256 is `EFBAE9408CEC16C4B46B76CEFD174745BC812C7693D0CA34FDE6A0E46D18C8DD`. Staging this local visual pose did not constitute ordinary movement or an occlusion sweep. State hash and world RNG cursors matched before and after all physics queries; the screenshot pose was set only after those comparisons.

## Limits and next gate

These are discrete occupancy queries, not `move_and_slide()` traversals at each shoulder. They do not test continuous paths between samples, dynamic patrol bodies, points farther than 36 px from the five Bézier centerlines, every trunk boundary, tree alpha overlap at all camera positions, or cold Continue. The candidate's V85 ordinary-input movie separately covers the centerline itinerary. A focused east-field ordinary-input edge approach and north/south moving-camera forest passes should decide whether the field fence contact and any canopy overlap are acceptable. No production-scene promotion follows from this audit alone.
