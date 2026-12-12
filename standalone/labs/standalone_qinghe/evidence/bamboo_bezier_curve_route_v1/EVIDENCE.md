# Bamboo Bézier centerline traversal V1

This capture tests the candidate V2 centerlines with ordinary directional movement in the real Main-host Bamboo encounter. It loads all five route curves from `QINGHE_BAMBOO_MACRO_COMPOSITION_V2.json`, uses the same cubic handle construction as the visual ribbon, samples each baked curve at roughly 24px intervals, and steers the real actor through native collision. It runs with the four instanced vegetation zone PackedScenes and the candidate-only organic district edge material in `../bamboo_bezier_layer_v1/source/bamboo_district_organic_edge_blend.gdshader`.

## Results

- West exploration loop: 75 input targets reached.
- District-to-south branch: 45 targets reached, including the south exit and return to the district hub.
- District hub: 23 targets reached.
- North-to-district spine: 29 targets to the north edge, then 29 return targets.
- District hub return: 23 targets.
- East exploration loop: 128 targets reached to its south/west join.
- Final foot position: `(1057.63, 990.62)`; no route collision stall or target timeout.
- Canonical state hash and world RNG cursors matched before/after traversal.

The order begins at the existing district spawn and connects the five curves at their proposed junctions. It verifies this tested movement itinerary and the centerline geometry. It does not certify every possible direction, moving-camera seam quality, prop-art shoulders, or a human playtest. Static clearance independently reports all player footprints and 24px road cores clear, while some 64px texture shoulders overlap legacy prop geometry.

## Visual evidence

- [`bamboo_bezier_curve_route_v1.mp4`](bamboo_bezier_curve_route_v1.mp4) — H.264, 1280×720, 30 fps, 1,580 frames / 52.67 seconds.
- [`west_loop.png`](west_loop.png) — actor following the southwest circuit beside wetland and bamboo cover.
- [`district_to_north.png`](district_to_north.png) — actor at the district/north connector edge; the legacy district art's rectangular boundary is still visible.
- [`east_loop.png`](east_loop.png) — actor on the curved east circuit near the existing shrine and patrol action.

## Reproduction

From the standalone project root, run the Godot 4.6.2 console with Movie Maker enabled:

```powershell
$godot = 'C:\Users\Administrator\AppData\Local\Temp\godot-4.6.2\Godot_v4.6.2-stable_win64_console.exe'
& $godot --path 'D:\Documents\Dev\jianghu-standalone-20260924' --resolution 1280x720 --rendering-method gl_compatibility --write-movie 'D:\Documents\Dev\jianghu-standalone-20260924\labs\standalone_qinghe\evidence\bamboo_bezier_curve_route_v1\bamboo_bezier_curve_route_v1_raw.avi' --fixed-fps 30 'res://labs/standalone_qinghe/evidence/bamboo_bezier_curve_route_v1/capture_bamboo_bezier_curve_route_v1.tscn'
```

## SHA-256

- MP4 with instanced biome blocks and moving-camera edge review: `4A53B98F58532C07CCD8B50D4CCA9566CF3A29FA85D057B708C7ED7CD474C34A`
- West loop still: `51CB4E197679DF0119C6D5C20A3984EDD957D4318F4BF943A7DC45CE2A254755`
- District/north still: `8A5CA1A8A67B278F7FAD3C17C4D17FB443FBB7DEDBE9C9A76F2F615FA72F9A13`
- East loop still: `1ED8703CFFB922FE5CBF7185C55FD57FCA3B1D0B0FF9F7F74D9A8714E7364721`

