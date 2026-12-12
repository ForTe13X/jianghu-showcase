# Bamboo west approach path trial V1

**Disposition: rejected for integration.** The candidate is an isolated PixelLab Pro Flash inpaint on the source district art. Its 256×256 crop covers source pixels `(0,96)..(256,352)`. A 25–30 px mask followed the V49 east-west test row at world `y=608` (district-local `y=224`). The result bridges the stripe but erases the landmark tree roots and reads as a flat tan band. The composite is not a coherent path through the scene.

A map-scale route audit exposed the layout cause. V49’s west-to-center segment `(480,608)`→`(978,608)` is traversable, but where it crosses the district image it cuts through the hero tree’s root mass. Moving the same straight line down to `y=640` avoids that root row but crosses the fallen-log bank. Neither straight line is accepted route geometry. See [`route_clearance_review.png`](route_clearance_review.png) and the source-context [`composite_preview.png`](composite_preview.png).

The next route decision is to trace a curved foot approach around the landmark roots/logs to the brown trail already painted into the district, then check its west-side continuation against the road alpha and moving camera. Keep the existing action anchors and interaction authority. Do not move scenery or generate another path asset until that route is drawn on the map and its actor-width clearance is reviewed.

## PixelLab provenance

- Operation: `inpaint_image_pro_flash`; job `ddd49dd5-1001-49eb-9986-3eb24c8c546b`; generated image `34fb6c93-de34-5cde-bcae-7098f6466426`.
- Source art: `bamboo_wilderness_688x384.png`, SHA-256 `6C3C822FF608228E06D7A0BC0AEDDDC9AEE1D5F2BB16803B8E098D2C2268109D`.
- Mask and crop are retained here. The image was generated as a transparent changes layer and composited over the original only for review.
- Candidate output: [`pixellab_output.png`](pixellab_output.png). No runtime scene, collision, action, state, or RNG resource changed. Full source/mask/output hashes are in [`SOURCE_PLAN.json`](SOURCE_PLAN.json).
