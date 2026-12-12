# Bamboo V88 district edge contour trial

**Verdict:** bounded **pass** for the revised opt-in V88 district collision/road contact; **hold** for normal-map promotion and broader Bamboo art approval. An initial diagnostic run cleared the three sampled hits, but native south-pose review showed that its `Base_01` contour still covered open grass. That diagnostic [audit](shoulder_audit_v88_diagnostic.json), [south pose](district_south_shoulder_pose_v88_diagnostic.png), and [movie](district_route_v88_diagnostic.mp4) are retained as **diagnostics only**. The final revised contour follows the visible shrub patch. This trial mounts on V87 field contact. Normal Bamboo, the existing painted district, five Bézier route centerlines, nine action anchors, Main, save, and RNG code are untouched.

## Layout evidence and candidate

The [V87 live shoulder audit](../bamboo_v87_field_contact/shoulder_audit_v87.json) found three remaining outer shoulder contacts and zero blocked centerline samples. Two `district_to_south` contacts at foot `(869.57,746.30)` and `(868.82,763.50)` overlap `DistrictBlockers/Base_01` on the −36 px shoulder. One `district_hub` contact at `(1125.09,534.00)` overlaps `Base_02` on the +36 px shoulder. Their V87 rectangular world bounds are:

| Blocker | Painting role at edge | V87 rectangle | V88 candidate contour |
| --- | --- | --- | --- |
| `Base_01` | southwest shrub mass beside open grass | x=680..864, y=636..768 | Convex octagon stays beneath painted shrubs at approximately x=684..854, y=636..690, releasing the clear grass below. |
| `Base_02` | stone pavilion and apron | x=1112..1330, y=396..528 | Retains the pavilion core and east foundation; only southwest corner slopes from y=518 at x=1112 to y=528 at x=1156. |

The [candidate component](district_edge_v88.gd) replaces the two rectangular shapes on the existing `StaticBody2D` instances with convex contours and checks their original positions/sizes first. It does not hide painted architecture or remove the bodies. At native south-camera scale, the old `Base_01` rectangle reached about 156 screen pixels into apparently open grass; the revised octagon stays under the dark shrub silhouette. The [static prediction](layout_prediction_v88.json) is **not** a live Godot collision result.

The original [688×384 district painting](../../../../labs/skeleton_lab/assets/encounter_tiles/bamboo_wilderness_688x384.png) and the assembled [native south still](district_south_v88.png) show a shrub/grass margin near `Base_01` and a paved edge at the southwest stone pavilion corner. The contours align physical edges with those currently visible margins.

## Final native Godot evidence

- [Final live audit](shoulder_audit_v88.json) and [log](shoulder_audit_v88.log): Main mounted V87 then V88. All **1,386** `12×6` foot placements along the five existing baked routes, sampled at −36/−24/−12/0/+12/+24/+36 px, were clear. The extra query at old `Base_01` interior foot `(760,730)` was clear. The nine live action anchor IDs were present. Canonical state and world RNG were unchanged. Both existing blocker bodies remained and held the recorded convex points. The runtime audit exited 0 without `ERROR:` or `SCRIPT ERROR`.
- [Aligned south V87](district_south_v87_baseline.png) and [V88](district_south_v88.png) stills are pixel-identical; [aligned hub V87](district_hub_v87_baseline.png) and [V88](district_hub_v88.png) differ only in the moving NPC sprite's small frame area. The [whole-region V88 still](macro_v88.png) retains the V87 composition. [South shoulder](district_south_shoulder_pose_v88.png), [old grass interior](district_open_grass_pose_v88.png), and [pavilion shoulder](district_hub_shoulder_pose_v88.png) pose frames show the actor on readable ground outside the shrub and stone cores. Geometry changed without erasing or moving the painted architecture.
- [Final gameplay MP4](district_route_v88.mp4), [route log](district_route_v88.log), and [walked grass frame](district_open_grass_moving_v88.png): ordinary input reached the former hub shoulder at foot `(1124.919,537.4202)`, former south shoulder at `(874.3146,745.7123)`, then crossed the previously invisible `Base_01` interior to `(764.6173,730.4155)` and returned to the road. All nine anchors remained; state and RNG were unchanged. Native Movie Maker recorded 523 frames at 1280×720, 60 fps (8.7167 s); H.264 MP4 was probed and decoded frames were inspected. MP4 SHA-256: `36875EF7C1F026E124C78565C37C48DDD244AFFE8D3282DF90D85CF937F1F908`. The runtime route exited 0 without `ERROR:` or `SCRIPT ERROR`.

## Limits and next gate

The 1,386 positions are sampled shape queries, not proof of a continuous swept path or every map collider. The movie proves a local movement route from a staged Main World→Bamboo entry; it does not test natural Town travel, a cold Continue, or any new E action. V87's separate field route remains the `field_forage` interaction evidence. This V88 candidate adds no new art pixels or content for other regions. The short V87 gate spur, repeated road material, and wider district/environment style still need a macro art pass before normal Bamboo promotion.
