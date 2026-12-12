# Bamboo V60 — masked clearing inpaint review

Review date: 2026-09-30. Decision: **reject for camera composition and runtime use; retain as a PixelLab provenance trial**.

## Source and operation

This trial follows the masked-inpaint guidance in `D:/Documents/Dev/pixellab/COOKBOOK.md` and the PixelLab inpainting workflow. It edits only the broad flat clearing in the V34 640×360 candidate camera. The crop origin is `(128,0)` and the 512×360 input/mask are retained beside this review. The binary mask owns one connected clearing region with 48,584 pixels; surrounding forest, path and edge pixels remain protected.

- Source: `../bamboo_v34/corrected_ground_source.png`, file SHA-256 `856492324d22243eadc485eca6de4061b7e07a6e58eb7d1f4bbf69b8234ccd5f`. The earlier prep record's `ca2e5053...` digest was of decoded RGB pixels; `PREP.json` now names both digests explicitly.
- PixelLab job: `6696d77c-35b9-4a12-8053-9af1bbb5534c`; gallery asset: `b67919c2-945d-5a3a-b038-ff87bbea052a`; seed: `260960`.
- Returned 512×360 patch: `pixellab_inpaint_return.png`, SHA-256 `13662cf4d2fbafa515575e79783f57e28954275c50159110391d280bd59c7254`.
- Reassembled 640×360 camera candidate: `ground_v60_candidate.png`.

## Pixel ownership check

Compared the returned patch to the original crop at native dimensions. The return changed 47,764 of 48,584 mask-owned pixels and **zero pixels outside the mask**. The crop exterior and mask-excluded ground, route and vegetation are pixel-identical to the input. No resize, fade or post-generation paint was applied.

## Visual decision

The generator produced winding dark channels, stepped brown margins and many bright scattered flecks. At 640×360 the result dominates the broad clearing and reads as a miniature river map rather than low-profile damp forest ground. The channels compete with the authored path, and the bright flecks add visual noise. The result does not resolve the scene’s ground/material transition goal, so it must not be integrated into the normal Bamboo renderer.

The candidate is still useful as evidence that the cookbook’s tightly bounded inpaint can preserve every pixel outside a connected mask. Do not retry the same water-channel prompt. The next material pass needs a reviewed shared ground role/palette and whole district-edge ownership, with continuity judged in the moving gameplay camera.
