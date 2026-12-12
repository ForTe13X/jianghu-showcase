# Bamboo central approach connector V1

**Disposition: rejected for runtime integration as redundant.** The V49 route start/return foot `(978,608)` is 64 native pixels from the separate road sprite's nearest alpha pixel, but the point lies inside the visible brown clearing in `bamboo_wilderness_688x384.png` at local `(298,224)`. The district master draws above the separate road sprite, so adding another road segment beneath it would not improve the visible district approach. See the marked [`district crop`](district_approach_crop.png).

PixelLab Pro Flash produced one isolated 256×256 masked road continuation to test the measured gap. The [`source crop`](source_crop.png) comes from `bamboo_road_detail.png` at `(850,480)`; [`mask.png`](mask.png) marks only the proposed westward connector. The returned [`PixelLab output`](pixellab_output.png) preserves every source pixel outside the white mask (0 changed unmasked pixels), but adds a visually flat straight spur. It was not copied into runtime assets. [`Proposed macro layout`](proposed_layout.png) keeps current production art authoritative and exists only to inspect the trial's possible footprint.

Generation record:

- Tool: PixelLab Pro Flash inpaint, `Modify current layer`, transparent source.
- Job: `4ede6df8-8567-4f61-b9e6-36c339a50c6e`.
- Source image ID: `f03c5e65-7772-588f-a2cf-e11c4b3f492c`.
- Prompt: “Extend the existing narrow warm brown forest dirt track leftward across the masked transparent gap to connect it cleanly to the player approach point near the crop's left-center. Match the existing 11-pixel native road width, muted umber edge pixels, warm compacted earth center, sparse moss flecks, and crisp top-down pixel-art treatment. Keep the road continuous and grounded, with only a very gentle natural bend; do not add paving stones, borders, props, text, or background ground. Preserve the original straight north-south road where it is masked at the right edge and join without a visible seam.”
- Source crop SHA-256: `237f8a0ae7e8ee3d10af1b20768434b8466505e76dd15ce639fbdc84e0fad330`.
- Mask SHA-256: `471374b7e827f291daf9ac808b26ff0c6e42219b13e10a2c600cc4e55f3e7efb`.
- PixelLab output SHA-256: `ef1902d0c837745aec5e5075bd1d625d2291b66547e7a2937ea59f485a46009a`.
- Preview generator: [`tools/preview_bamboo_central_approach.py`](../../../../tools/preview_bamboo_central_approach.py).

No scene, collision, interaction, or gameplay authority changed.
