# Bamboo V89 macro blueprint legend

[PNG](BAMBOO_V89_MACRO_BLUEPRINT.png) · [editable SVG](BAMBOO_V89_MACRO_BLUEPRINT.svg) · [generator](generate_v89_macro_blueprint.py)

**Planning art only.** The background is a native [V88 fixture capture](fixture_macro_v1.png) of the inherited [candidate scene](bamboo_pass_v88_candidate.tscn), whose fixed-camera image passed exact V88 assembler parity in the [review](REVIEW.md). The overlay is not imported or instanced by gameplay. V88 is still opt-in.

The map area uses **world pixels, 2048×1152**, origin at its upper-left. The 1280×720 capture was centered at world `(1024,576)` and displays each world pixel at 0.6 image pixels, so the source image maps by `screen_x = 25.6 + 0.6 × world_x` and `screen_y = 14.4 + 0.6 × world_y`. The right legend panel lies outside the game map. Grid spacing is 256 world pixels.

- **Solid colored curves:** the five exact corridor centerlines from [V4 composition data](../../QINGHE_BAMBOO_MACRO_COMPOSITION_V4.json) and the sixth inner west loop from [V7 data](../../QINGHE_BAMBOO_MACRO_ROUTE_V7.json), using the same `(following − previous)/6` cubic handle rule as the V4/V7 installer. Pale amber underlays mark the previously sampled **±36 px shoulder** for rooted-trunk exclusion; they are not a new collision guarantee.
- **Numbered dots:** the nine exact action-anchor positions from [bamboo_pass.tscn](../../../../labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn), lines 679–735. Blue is narrative, gold scavenge, coral battle. The white `S` diamond is the authored spawn `(978,691)`.
- **Dashed green W1/S1/S2:** approximate proposal zones for west woodland stitching (`x≈0–860, y≈45–550`), west wetland-edge low cover (`x≈0–440, y≈655–1152`), and the southern grove (`x≈555–945, y≈885–1152`). These are composition boundaries for review, not sprite, floor, or collision polygons.
- **Gold C1:** preserve the walkable central clearing around `(760,730)` and the V88 shrub shoulder. **Blue ovals:** protect the west pond/boardwalk and central pond from vegetation infill. Their outlines are visual keep-outs, not physics boundaries.
- **Magenta F1:** proposed single fork near the existing `field_forage` anchor `(1774,518)`, with a primary houseward lane and subordinate gate approach. Its dashed curves are proposed, while the colored east-route curve beneath them is existing. Keep the V87 field art and collider together at `(1774,494.56)`.

Review the two bounded changes and their native-camera acceptance gates in [V89_MACRO_PLAN.md](V89_MACRO_PLAN.md) before any runtime edit. The blueprint identifies where to work; final geometry needs moving-camera, collision, and action evidence on the exact opt-in scene.
