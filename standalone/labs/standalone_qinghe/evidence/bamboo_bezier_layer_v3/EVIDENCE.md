# Bamboo Bézier clearance and vegetation V3

Status: isolated composition candidate. V3 uses the denser V2 biome blocks but changes route geometry and ribbon width; it remains outside the canonical Bamboo scene.

## Macro changes

- Narrowed the five textured Bézier ribbons from 64px to 48px.
- Moved the district-hub waypoint from `(970,425)` to `(990,415)` around the `east_bamboo` trunk footprint.
- Moved the east-loop waypoint from `(1700,930)` to `(1700,950)` south of the cache footprint.
- Kept the V2 six grass patches, 2,200 seeded tufts, five bamboo canopy masses, and V2 PackedScenes unchanged.
- The original map still owns state, RNG, movement, interaction, blockers, and saves. These changes exist only in the V3 overlay.

The route plan is [`QINGHE_BAMBOO_MACRO_COMPOSITION_V3.json`](../../../../docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V3.json); its reproducible source is [`build_bamboo_macro_composition_v3.py`](../../../../tools/build_bamboo_macro_composition_v3.py).

## Evidence

- [`macro_route_clearance_preview_v3_checked.png`](macro_route_clearance_preview_v3_checked.png) — 1280×720 whole-map screenshot from Godot MCP Pro.
- [`V3 Main-host traversal`](../bamboo_bezier_curve_route_v3/EVIDENCE.md) — ordinary-input path capture and moving-camera stills for hub, field and east loop.

## Validation

Godot MCP Pro compiled the V3 installer, preview, and route-driver scripts. The isolated normal Main-host route reached all 352 sampled targets across the five connected centerlines; no collision stalled the actor and the canonical state hash/world RNG cursors were unchanged.

The V3 static checker counts 47 blockers, including the added V2 bamboo trunk. At 48px ribbon width, all sampled player clearances, route surfaces, and ribbon shoulders are clear of those listed footprints across all five curves. This is still an AABB geometry diagnostic, not Godot physics. The movement capture covers only its recorded itinerary. The screenshot still shows a visible ground contact between the detailed district and outer map, so V3 is not a map-art sign-off.

## Reproduction

From the standalone project root, run Godot Movie Maker:

```powershell
$godot = 'C:\Users\Administrator\AppData\Local\Temp\godot-4.6.2\Godot_v4.6.2-stable_win64_console.exe'
& $godot --path 'D:\Documents\Dev\jianghu-standalone-20260924' --resolution 1280x720 --rendering-method gl_compatibility --write-movie 'D:\Documents\Dev\jianghu-standalone-20260924\labs\standalone_qinghe\evidence\bamboo_bezier_curve_route_v3\bamboo_bezier_curve_route_v3_raw.avi' --fixed-fps 30 'res://labs/standalone_qinghe/evidence/bamboo_bezier_curve_route_v3/capture_bamboo_bezier_curve_route_v3.tscn'
```

The movie has H.264 video, 1280×720, 30fps, 1,587 frames / 52.90 seconds.

## SHA-256

- Full-map screenshot: `A455CC9E00C9F3C1A369F7C02085B2DF1E5CE3F092CD4B764F0553BE3E83055F`
- Route MP4: `23EC7EA7FC576964B274ABD39FE0681BCCD311E63E39888C8E569FE531341E74`
- District hub still: `ABE3592195C94D53148943B1430571F3F49A03B7FC74518BB2622F1CD1C24BD3`
- North field still: `9E52DB374CF99DD76F05C4804030EDA5A82FA6078C28361E341FE1946525FE91`
- East loop still: `113178377AA8317F47A1BB16F27DB1A8C08378A06B3D421B78F427A0D8314F95`
- Route plan JSON: `8BABB7DB202ECB1D327F06CCDD02312BFC73D08DAED98B91E4E9909A887B6330`
- Clearance report JSON: `554C3AA4C912C7D8C6E45E7D95B7F3D2370712988E7F2642452944123AF90359`
