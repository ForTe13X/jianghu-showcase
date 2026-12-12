# Bamboo macro route graph V4 evidence

Status: isolated candidate. The canonical Bamboo map, gameplay actions, collision, RNG and save behavior remain unchanged.

## Macro change

V4 carries the V3 48px Bézier centerlines where they already cleared the prop audit, then removes the long southwest-to-southeast lower cross-map connector. The west exploration branch now ends in the southwest marsh edge and shares a junction with the south spine. The east branch reaches the rocky-cache approach and returns to the district by the same route. The result reads as one north-south trunk with two focused branches, rather than a broad lower highway.

The proposal keeps the 2048×1152 region, V2 biome blocks, six cover patches, 2,200 deterministic grass tufts, and five bamboo masses. The detailed district ground contact is still visibly unresolved; no production map art is signed off here.

## Visual evidence

- [`macro_route_preview_v4.png`](../bamboo_bezier_layer_v4/macro_route_preview_v4.png) — Godot MCP Pro whole-map candidate preview at 1280×720.
- [`bamboo_bezier_curve_route_v4.mp4`](bamboo_bezier_curve_route_v4.mp4) — normal Main-host movement capture, H.264, 1280×720, 30fps, 1,799 frames / 59.97 seconds.
- [`district_v4.png`](district_v4.png) — live harvest interaction prompt at the district edge.
- [`south_spine_v4.png`](south_spine_v4.png) — actor traversing the south spine.
- [`east_cache_v4.png`](east_cache_v4.png) and [`east_return_v4.png`](east_return_v4.png) — eastern branch through the field toward the cache, then return.

## Validation

- Godot MCP Pro compiled the V4 layer installer, preview, and Main-host route driver; its editor error scan returned zero errors.
- The static checker sampled all five smoothed centerlines at 2px spacing against 47 recorded blocker footprints. At 48px ribbon width, player clearance, the 24px route cores, and full ribbon extents report clear for every path. This is an AABB diagnostic, not Godot physics.
- The normal Main-host movie capture reached 408 route targets using directional input and live collision: west branch 42 out / 42 back, south spine 39 out / 39 back, district-to-north link 23, north spine 29 each way, district link return 23, east branch 71 each way. It reported no collision stalls or timeouts. The canonical state hash and world RNG cursors matched before and after.
- This proves the captured itinerary only. It is not exhaustive movement coverage, map-art acceptance, or human playtesting.

## Reproduction

From the standalone project root:

```powershell
$godot = 'C:\Users\Administrator\AppData\Local\Temp\godot-4.6.2\Godot_v4.6.2-stable_win64_console.exe'
& $godot --path 'D:\Documents\Dev\jianghu-standalone-20260924' --resolution 1280x720 --rendering-method gl_compatibility --write-movie 'D:\Documents\Dev\jianghu-standalone-20260924\labs\standalone_qinghe\evidence\bamboo_bezier_curve_route_v4\bamboo_bezier_curve_route_v4_raw.avi' --fixed-fps 30 'res://labs/standalone_qinghe/evidence/bamboo_bezier_curve_route_v4/capture_bamboo_bezier_curve_route_v4.tscn'
```

`ffmpeg` encoded the raw Movie Maker AVI to the MP4 delivered above. Route centerlines are in [`QINGHE_BAMBOO_MACRO_COMPOSITION_V4.json`](../../../../docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V4.json); the checker output is [`QINGHE_BAMBOO_MACRO_COMPOSITION_V4_CLEARANCE.json`](../../../../docs/design/QINGHE_BAMBOO_MACRO_COMPOSITION_V4_CLEARANCE.json).

## SHA-256

- Macro plan: `09D7C8FE2CD3F907F1C0606A44233E5A919944542835B8AB95E150003AFC561A`
- Clearance report: `3846835EBFB538861CB4667A963999D5174D4A61D0B35BE998C1CE0EA7B3DEB6`
- Full-map MCP preview: `0DA2B80A3403B074F363A5A3FD4931F76BDF7C2FD1EBDEDC20B2387D20F14D5C`
- Route MP4: `541323749C3E7EB1F188C2A5FD3579F991FD379B4A5DEF351D9F6365549E323C`
- District interaction still: `2DFFDA7CB9F18A30D87B531FDF6A02D328CB8BF45F2E4A93000D93A0B225EEDF`
- South spine still: `F2EEB70174FAF054A7FA8E7E6FA8A70388C229101480B8759A8650E003EDA0B5`
- East cache still: `4C40F37C4769E8D17FED63A124092CD9F21F5A0D973EB288E6933F27AB56C081`
- East return still: `7AFAB1FD833C197D30E3B5ABC82A57939367B47D40B3B2A396A2F1D2CE954978`
