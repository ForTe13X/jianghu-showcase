# Escort depth production atlas — provenance and integration

## Origin

- Generated2026-10-13 through the built-in **ImageGen** tool as a separate production-art request.
- Original retained image: `E:/Jianghu/art/indoor_depth_20261013/production_atlas_raw.png`.
- Exact production prompt: `E:/Jianghu/art/indoor_depth_20261013/production_atlas_prompt.txt`.
- Runtime `production_atlas.png` is byte-identical to the original: SHA256 `a26c270b4689d2375ea9498746f1058afb0576a226113f9788e826a4d88730e8`.
- Prompt SHA256: `217f3eaeb986ddc454fa5a7caf9148344201ded6e3fc06c5d6127d3306b66760`.

This is newly generated raster game art. No concept pixels, video frames, prior diamond tiles or third-party stock-pack assets were cut into this atlas. The concept supplies visual direction; it is not a runtime texture. No external CC0/stock licence is asserted for this generated output.

## Actual output and review

The image is1536×1024 RGBA. It did **not** obey the requested regular512-cell isolation or exact dimensions: the pillar extends below the nominal first row, and the desk extends beyond the nominal first column. [manifest.json](manifest.json) therefore records custom nonoverlapping regions, visually estimated ground anchors and independent uniform scale factors.

The raw image and runtime copy were inspected visually and through read-only Pillow alpha/bounds analysis. No pixels, alpha values, colours or dimensions were edited. Alpha ranges0–254;1,068,429 pixels are fully transparent, with21,701 alpha1 pixels and6,888 alpha2 pixels. The alpha>8 bounds are metadata measurements only; they are not a cleanup operation. Retain the raw output, including its slight alpha noise.

Five regions are candidates for runtime use: pillar, rear wall, crate, desk and support face. The stair region is preserved but **rejected for this projection**: its skewed tread/depth planes do not match the required east-up endpoint projection. Correctly projected procedural treads may replace that region.

## Drawing contract

- Logical basis: X64, Y48, H1 rise32. Each region defines its own `source_pixels_per_cell`; use `runtime_cell_width / source_pixels_per_cell` uniformly on both axes.
- `rect` is the actual atlas region. `ground_anchor` is local to that region. It denotes the inspected ground contact center, except `support_face`, whose anchor is its top-edge center.
- Ground anchors are provisional visual measurements, not alpha-bottom-center calculations. Confirm them in native rendering before accepting the scene.
- Pillar/cargo art uses existing blocker cells. The desk is background dressing only. A rear wall is not a side-wall sprite and must not be rotated wholesale.
- With zero yaw, the west-facing gallery edge is nearly edge-on. Use the support face on camera-facing south/cutaway edges; retain a lip, shadow break and correctly projected stairs at the west seam.
- The tall pillar may visually cover multiple rows. Use ground-depth ordering and scoped occluder fading around actors/threats. Visual top offsets do not change canonical blocker heights or shot queries.
- The atlas has stylized top/side facets and generated contact darkness. Place independent contact shadows on the actual projected floor; do not treat decorative facets or shadow pixels as collision.

Native rendering, occlusion and final visual acceptance are **NOT_RUN** for this metadata revision. The previous flat board remains a separate regression baseline.
