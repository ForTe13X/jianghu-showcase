# Burial wetland V5–V7 contextual ground review (2026-10-01)

The normal Burial scene remains unchanged. These opt-in PackedScenes extend the approved 688×384 PixelLab grave painting at native scale and retain V3's collision-backed forest and four Bézier route meshes. This pass follows `D:/Documents/Dev/pixellab/COOKBOOK.md` recipe 10 and the PixelLab inpainting skill: keep overlap context, mask only new terrain, compare exact pixels, then inspect joins in the game.

## Bounded PixelLab sources and preservation

| Trial | Source construction and masked area | PixelLab job / gallery asset | Exact RGBA comparison |
| --- | --- | --- | --- |
| West V5 | 512×384 canvas: 272 new pixels west of the original painting's leftmost 240 pixels; mask `x=0..271`, all rows. The generated crop occupies world `x=408..679`, `y=384..767`. | `8d69feaf-1146-4d5f-a6b6-efee80294d50` / `d10fbfca-1cc7-5105-af0c-ffc938015631` | 103,786 changed pixels inside; **zero outside**; opaque. Result SHA-256 `7957F81D55A3E3CCBF7D5220C149EC5BDB33B31F28D4BFC0907D43BF7225EA21`. |
| Southwest V6 | 512×512 canvas: top 192 pixels assembled from V5 west and approved grave painting at world `x=408..919`, `y=576..767`; mask lower 320 rows. Generated crop occupies world `x=408..919`, `y=768..1087`. | `8c96905e-5569-4913-9eb3-b7170003f78d` / `554e11c1-35e6-5307-87e0-32e59e0a5c4c` | 163,050 changed pixels inside; **zero outside**; opaque. Result SHA-256 `04196E7475D130087621A5702ED5E4E5EF8B4129FC781CC36AD29216EBEDD387`. |

The recoverable source and full result PNGs are in this folder. The cropped runtime layers are `burial_west_extension_272x384.png` and `burial_southwest_extension_512x320.png`; no planning image was used as runtime art. The [native west contact](burial_candidate_v5_west.png) shows a substantially better excavation/forest join to the approved pixels. The [V5 whole map](burial_candidate_v5_full.png) and [12 s](tour_v5_12.png) / [15 s](tour_v5_15.png) moving frames expose the extension's straight lower boundary.

## V7 material ownership test

V6 adds the southwest layer, but its [whole-map frame](burial_candidate_v6_full.png) shows a new dark rectangle. V7 keeps the internal joins fully opaque and feathers only the two layers' outer edges with a small irregular pixel shader. A candidate-only Wang soil ownership region supports the feather instead of flat olive grass. The [V7 whole map](burial_candidate_v7_full.png) and [12 s](tour_v7_12.png) / [15 s](tour_v7_15.png) moving frames show less obvious west/southwest rectangle cuts and a readable muddy approach. They also show a broad brown smear, abrupt soil-to-olive gaps and a visible dark material transition near the west route. Forest silhouettes repeat, and the original painting's upper/right edges and detached outer props remain unresolved. **V7 is a useful terrain-contact and gameplay candidate, not production art or a normal-map admission.**

The [V7 H.264 Main-host tour](burial_macro_tour_v7.mp4) is 1280×720 at 60 fps, 1,349 frames, 22.483 seconds, SHA-256 `DAC4659084C9F90385574B17ECFEB95A612CD7F7068F6DE5136D928E2D9FD19E`. Ordinary movement reaches the south edge and returns, reaches the west mud-search approach, and reaches the northwest drainage clue. E produces the exact catalog clue receipt; canonical state hash and world RNG remain unchanged; the instanced candidate survives interaction refresh. These checks cover the named route/action only. They do not verify east lookout, resource commit, other Burial actions, cold Continue, future terrain collision, or full regression.

## Next macro decision

Retain the two PixelLab outpaints as approved-context **source trials** and V3/V7 as opt-in references. The mapwide Wang fill has insufficient texture and incompatible dark/olive contact. Establish a coherent wet-soil, drainage and grass material family across the entire 2048×1152 region before another local seam pass; keep the west excavation path aligned with the existing Bézier route and forest collision margins. Then review all four painting sides and outer props from moving cameras before considering normal-map integration.
