# Bamboo V61 — ground-only masked repair

Review date: 2026-09-30. Decision: **reject for runtime art; retain as a source and composition diagnostic**.

## PixelLab source

The V34 `corrected_ground_source.png` is the unmodified base. This trial reuses V60's 512×360 crop from `(128,0)` and the same connected 48,584-pixel mask over the broad flat clearing. V60's water-channel result was **not** used as input. PixelLab job `eb55883f-bc96-44f0-b407-6f5080d7465c`, asset `db6daa9e-8427-53ae-a5db-1b99ecc6e797`, seed `260961`, was asked for subdued, walkable moss and damp soil continuing the surrounding forest floor, with no water, channels, objects or new paths. The opaque native result is `pixellab_inpaint_return.png`.

The reproducible [assembly](assemble_review.py) produces a ground-only source, a road-preserving composite, a layered 640×360 camera, a static 24×36 actor scale card, and a side-by-side V34/V61 comparison. [REPORT.json](REPORT.json) gives file hashes and pixel counts. The returned patch changed 48,583 mask pixels and **zero pixels outside the mask**. Assembly protects 9,634 mask-overlapping pixels owned by the existing road and applies new floor pixels to the remaining 38,950. There is no resize, tint, alpha fade or road edit.

## Same-camera review

The floor is less dark than V60: median clearing luma is 90.1, compared with V60's 67.2 and the unchanged 15px edge ring's 80.9. The actor and separate bamboo remain legible at native 640×360 scale. The side-by-side composition still shows a broad, smooth green patch with a sharp irregular boundary and little internal texture. It reads as a filled polygon under the bamboo rather than a connected forest-floor material. It does not solve the district-side ground ownership or the west/north contact seams.

`actor_scale_candidate.png` is an offline static overlay using one existing Chen Yu sheet frame; `v34_v61_same_camera.png` is an offline image comparison. Neither is a gameplay screenshot or evidence of movement. No normal scene or runtime resource was changed. The previous V34 MP4 remains a traversal proof for V34 only and cannot validate this new art.

Stop repeating full-clearing prompt edits. The next art step needs a shared material-role sheet and smaller, designed ownership zones that connect to the district ground and road. The block 1 acceptance gate in `QINGHE_BAMBOO_PASS_INTEGRATION_BLUEPRINT_V2.md` remains open.
