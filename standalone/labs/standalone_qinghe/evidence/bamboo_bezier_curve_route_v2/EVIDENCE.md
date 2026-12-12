# Bamboo Bézier route traversal V2

This capture attaches the V2 density blocks to a temporary normal Main instance, then follows the connected Bamboo route using ordinary directional input and live map collision. V2 uses the V2 biome PackedScenes and the same five Bézier centerlines as the V1 route study.

## Results

- West exploration loop: 75 targets.
- District-to-south branch: 45 targets.
- District hub: 23 targets.
- North-to-district spine: 29 targets outward and 29 return.
- District hub: 23 targets on return.
- East exploration loop: 128 targets.
- All 352 recorded targets were reached; no collision stall or timeout occurred.
- Canonical state hash and world RNG cursors matched before and after movement.

The route script records target reachability for this itinerary; it is not a human playtest or proof of every point and direction. The separate static geometry report includes 47 blockers: all player clearances and 24px surface cores pass, while 64px shoulders still overlap the district hub, south approach, and east-loop legacy footprints.

## Visual evidence

- [`bamboo_bezier_curve_route_v2.mp4`](bamboo_bezier_curve_route_v2.mp4) — H.264, 1280×720, 30fps, 1,580 frames / 52.67 seconds.
- [`north_spine_v2.png`](north_spine_v2.png) — ordinary movement and interaction prompt on the north route.
- [`north_field_v2.png`](north_field_v2.png) — player route beside the expanded field cover and district approach.
- [`east_loop_v2.png`](east_loop_v2.png) — clear path and action prompt beside the east shrine/cave and expanded grass cover.
- `route_contact_review_v2.png` — downsampled twelve-frame route survey used to pick the representative stills.

## Reproduction

The V2 source/capture scenes are `capture_bamboo_bezier_curve_route_v2.gd` and `.tscn`. The route scene uses the same isolated save and Main-host capture method as V1. Godot 4.6.2 Movie Maker recorded the route; Jellyfin-FFmpeg encoded the 1,580 frames as H.264.

From the standalone project root, the recording command was:

```powershell
$godot = 'C:\Users\Administrator\AppData\Local\Temp\godot-4.6.2\Godot_v4.6.2-stable_win64_console.exe'
& $godot --path 'D:\Documents\Dev\jianghu-standalone-20260924' --resolution 1280x720 --rendering-method gl_compatibility --write-movie 'D:\Documents\Dev\jianghu-standalone-20260924\labs\standalone_qinghe\evidence\bamboo_bezier_curve_route_v2\bamboo_bezier_curve_route_v2_raw.avi' --fixed-fps 30 'res://labs/standalone_qinghe/evidence/bamboo_bezier_curve_route_v2/capture_bamboo_bezier_curve_route_v2.tscn'
```

## SHA-256

- MP4: `185D61F014FEFC77FF391376C5A7FEDD9B6FFB2506DDA2EEA68C2BEFC13BF733`
- North spine still: `1C8A37B561687185AABE4979AD627AFF3C466FC82179F3EED3EC97E950DDE186`
- North field still: `98E7DA67CDE593A0D030BBDB7097A901D124FBC6AB57F1AEF6B8F918A978D6EF`
- East loop still: `E71FE55413CF1F5142AF2D6E84EF54C9647899BE766C4EC3085B795FD0E4E72A`
