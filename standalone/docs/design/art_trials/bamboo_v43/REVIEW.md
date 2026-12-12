# Bamboo V43 ground study review

Date: 2026-09-28

## Result

This PixelLab exact-drawing pass produces a continuous 688×384 moss ground plane from two overlapping authored blocks. The shared 32×384-pixel overlap was compared after assembly and has zero differing pixels. The 1280×720 Godot Movie Maker screenshot confirms that the existing grouped bamboo, exposed root mass, and understory prop instances compose on the candidate surface inside the V2 review crop.

This is **not approved for normal gameplay**. The candidate is still a simple ground material study. The road does not show in this camera crop, the water/pond layer is absent, and this shot does not demonstrate either west or north district contact. It therefore does not pass the Block 1 gate or the V2 cutover criteria. The production Bamboo scene and gameplay state were not changed.

## Evidence

- `district_ground_v2_review00000000.png` — actual Godot 4.6.2 Movie Maker frame from the preview-only copy of the native Bamboo Pass scene, at the V2 review crop and 1280×720 output.
- `district_ground_v2_comparison.png` — image-level comparison of the source district master and the candidate ground, both with the same actor scale.
- `bamboo_district_ground_v2_review.tscn` — isolated copy of the native scene with candidate ground texture, review camera, and ordering changes for this study. Source scene remains unchanged.
- `district_ground_v2_surface.png` — assembled candidate texture.
- `west_ground_v2.png`, `east_ground_v2_pixel_matched.png` — the two source blocks used for the assembled texture. `east_ground_v2.png` retains the pre-match source for provenance.

Godot 4.6.2 CLI imported the candidate and loaded the preview scene without errors. Movie Maker produced two frames; frame 0 is retained. This is a scene-preview capture, not gameplay recording or interaction evidence.
