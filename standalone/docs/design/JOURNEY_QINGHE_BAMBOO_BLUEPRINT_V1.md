# Qinghe to Bamboo Pass Journey map — visual blueprint V1

Status: planning composition for the existing 608×208 logical-pixel Journey map. The paired SVG is a diagram, never runtime art. The player's 32×32 caravan remains the foreground marker; final art must come from PixelLab and be reviewed at native 640×360 camera scale before integration.

The paired PNG was rendered for blueprint review with CairoSVG. A PixelLab production scene based on this layout passed native-camera review; see `art_trials/journey_qinghe_bamboo_v1/REVIEW.md`. The SVG and its rendered PNG remain planning material.

Review amendment: the accepted PixelLab road is about 50px through the center, wider than the diagram's initial 28–34px lane. The width keeps the separate 32px caravan and two worn shoulders legible at native scale; the authored travel offer is unaffected.

## Composition contract

- Continuous worn road moves west to east through y≈105, roughly 28–34px wide, with compacted ochre earth, broken shoulders and scattered pebbles. Keep the middle lane clear for the existing caravan marker at its row 6 position. No painted caravan, text, icon, border or UI in the production image.
- Left third: sparse Qinghe outskirts, drier warm earth, small old stone boundary and thinning reeds. Middle third: transitional clearing with a modest roadside cairn near `(305,87)`, away from the travel lane. Right third: dense shaded bamboo trunks, canopy and low growth framing the road toward Bamboo Pass. No hard vertical biome boundary.
- Pixel density, camera and light follow the native 688×384 `bamboo_wilderness_688x384.png` production art: high three-quarter top-down, soft upper-left light, muted worn soil `#765b3e`, moss `#475447`, mid foliage `#354e3b`, deep canopy `#172a27`, wet slate `#3c5a62` only as small puddles.
- The asset is a self-contained illustration for a noncommitting Journey midpoint. It must never drive travel eligibility, route cost, RNG, save state or collision. Main's existing TravelOffer and Journey Continue path remain authoritative.

## Visual review gate

Check the native source and the full 640×360 Journey screenshot for: (1) road visibly carrying the caravan across the frame, (2) no horizon or second perspective, (3) natural transition between town and bamboo, (4) margins and text above/below remaining readable, (5) no repeated bands, floating path stroke, raised scene slab or overbearing landmark. Compare against the V2 Bamboo Pass palette and the old procedural Journey frame. If the source fails, retain it only as a trial and leave normal Journey unchanged.
