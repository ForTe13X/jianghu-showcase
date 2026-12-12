# Escort V3 rear silhouette plus joined road: native review

Date: 2026-10-04. **Verdict: hold as opt-in.** The new mask removes most of the two old distant-building fragments above the rear wings. It does not yet join the approved courtyard cleanly to the surrounding meadow: a flat brown/backdrop band and stepped side transitions remain. The joined road also retains the gate ground seam documented in the [road-only review](ROAD_V3_REVIEW.md). No gameplay or normal Escort promotion was made.

## Exact scene and image boundary

The [candidate composite scene](escort_region_whole_candidate_v3_composite.tscn) inherits the [V3 road scene](escort_region_whole_candidate_v3_road.tscn) and overrides only `EscortYardBackdrop`'s shader mask. The [mask builder](build_roof_silhouette_v3.py) starts from the editable V2 source-coordinate matte and opens 3,268 additional black pixels in two bounded rear-background polygons. It closes zero previously open pixels. The approved 688×384 courtyard PNG is unchanged, SHA-256 `FDAD80670254CC301A31C37805BCA741BEB08B69A6E6BE4044F6DCDD7F857782`; the V2 matte is unchanged, SHA-256 `B42ED9DDF48EA7A0074C2029B3877523FF56F9ADEB0898D5099CB4DD98B7604F`. The new [trial matte](ESCORT_NORTH_ROOF_MATTE_V3_TRIAL.png) has SHA-256 `8105B6454D584560D8A484CEC2CBAD058F6AFF6A99A683D35F40FC44841B602F`. See the [source-mask receipt](roof_silhouette_v3_receipt.json).

Godot MCP Pro opened the inherited composite in the standalone Godot 4.6.2 editor and reported zero current editor errors. The editor was closed before native Movie Maker capture. [The reproducible capture script](capture_native_v3_composite.ps1) generated three aligned 1280×720, 60 FPS, eight-frame AVIs in [native_capture_composite](native_capture_composite/); all processes exited 0, all stderr logs are empty and stdout has no `ERROR:` or `SCRIPT ERROR`.

| Aligned camera | Native screenshot, SHA-256 | Road-only→composite difference | Finding |
| --- | --- | ---: | --- |
| North roof | [PNG](escort_v3_composite_north.png), `1BAD298259653A8F3288D6B4813B6E9C77A75102CDC5A2AE9A56EA748D6D77BA` | 17,074 changed pixels | The two ghost distant buildings are largely gone. A broad brown strip and abrupt side contacts still remain behind the rear wings. |
| Whole map | [PNG](escort_v3_composite_full.png), `BF81F65835FF52FB43A807DDD473785607EDD4A163DE58B27C971907AE59A753` | 4,332 changed pixels | The courtyard background reads less like a separate gray-edged source rectangle, but the island impression and mixed scale remain. |
| South gate | [PNG](escort_v3_composite_gate.png), `12249CE2AE1993DBD88D56D067E790FD61C07E989FE45A10523B113255CE9464` | 0 changed pixels | The mask does not touch this view; its ground seam and broad junction remain. |

The [native pixel receipt](native_v3_composite_pixel_receipt.json) records **zero changed pixels** in the high-roof interior, left-wing roof and right-wing roof rectangles used in V2's aligned comparison. This only covers those three screen rectangles; the source-mask receipt and native screenshots are the broader review evidence. The mask does not change collision, action anchors, props, canonical state/save/RNG or Main map selection.

## Next macro decision

Resolve the rear-band silhouette and gate ground-material contact as whole-region art. Recheck full, north and gate cameras after those changes, then assess the five-camera set. Only after visual admission should the exact inherited scene receive Main-host movement, interaction, save/remount and route recording.
