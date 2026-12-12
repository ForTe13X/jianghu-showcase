# D01 world grave compound — production art

Generated on 2026-10-13 with ImageGen as a separate production atlas after whole-screen concept review. The concept is reference material only; its pixels are not runtime assets.

- Retained concept: `E:/Jianghu/design_review/d01_world_depth_20261013/d01_world_depth_concept_v1.png`.
- Retained first production output: `E:/Jianghu/art/d01_world_depth_20261013/production_atlas_raw_v1.png`.
- A subsequent ImageGen edit targeted transparency and matte cleanup. Its retained output is `E:/Jianghu/art/d01_world_depth_20261013/production_atlas_v2.png`.
- Runtime `production_atlas.png` is a byte-identical copy of v2, SHA256 `5313479e3d4c88c3b273f18aabca8e38bf398f65bc75a89a4e10aa6bd2f15ca4`, 1448×1086 RGBA.
- Exact production prompt: `E:/Jianghu/art/d01_world_depth_20261013/production_prompt.txt`, SHA256 `306b50b5b9e2293fce265e2d088d0e108e4c51952034bcb311e8de33d39371c1`.
- Exact transparency repair prompt: `E:/Jianghu/art/d01_world_depth_20261013/transparency_repair_prompt.txt`, SHA256 `b7390c18cfbca1d9c84264666ae115c8fb03530eddab7a99cd107800c7331a7e`.

This is generated game art. No source video frames, concept crops or external stock textures were incorporated by this integration. No external CC0 licence is asserted.

## Regions and limits

The requested regular layout was not followed exactly. `manifest.json` records nonoverlapping actual alpha>16 bounds and visually chosen ground-contact anchors. Props use uniform scaling on both axes; floor material maps to the common 72×40 cardinal top plane. The alpha threshold is a read-only measurement, not pixel cleanup. No integration operation changed the image, dimensions, colours or alpha.

The atlas retains sparse red RGB matte and low-alpha pixels. The grass region has visible saturated red remnants and is rejected for runtime placement. Other regions need native downscaled fringe review. Ground anchors are provisional visual measurements pending native verification.

The two source tombs occupy only [0,2] and [2,2] in the approved 3×6 board. Their visible front faces and contact darkness express scenic volume; they do not add height statistics, movement cost, stairs or traversal. Repeated props outside the board are noninteractive scenery and have no extra grid or gameplay picks.

## Existing art reused with provenance

- Chen Yu and grave robber idle/attack/hit/down sprites: existing PixelLab production assets in `labs/skeleton_lab/assets/sprites/`, documented by `qinghe_town_v3/ASSET_MANIFEST.md` (Chen Yu group `ef4c0537-5f0f-423c-bc6d-24c59ea9378c`, robber group `d668ba18-3bd4-454c-aa29-ec278a9249f6`).
- Distant subdued surround: `mass_grave_wilderness_688x384.png`, existing PixelLab job `c6c58e77-33be-4300-9023-903130c9ecbb`, SHA256 `d696e9c5bcb08e93408909b1df8de92f1d5cfad9f9cb1ba31cd023517f18ca9a`, documented by `labs/skeleton_lab/assets/encounter_tiles/PIXELLAB_PROVENANCE.md`.

Native scene review, controller interaction and engine tests are **NOT_RUN** for this implementation revision. Concept inspection and alpha bounds do not certify them.
