# Bamboo west-loop road and canopy review V46

Date: 2026-09-28

## Native-size art review

This review compares the copied west and southwest bamboo masses, two PixelLab trail-gap edits, and the narrow west-loop road layer. The contact sheet is `asset_review.png` (1080×860); each source is also retained at native resolution.

The west-mass gap attempt made no image change: its source hash matches the original exactly, and pixel difference is empty. The southwest edit changes 328 pixels in a 15×73 region. At native scale the cleared region cuts into the prominent bent cane and leaves detached pixels to its right, so it is rejected. Neither canopy candidate should replace runtime art.

The narrow road is a 448×384 transparent L-shaped layer with an approximately 11px center strip, close to the native road painter's 11px stamp. The V45 Movie Maker discrepancy was caused by its review camera crop: the 640×360 logical viewport at zoom 2 showed x≈550..870, while nearly all of the road sat west of that view. `bamboo_road_fit_preview.tscn` fixes the crop (camera at 520,512, zoom 0.9); its Godot frame is `map_road_preview_v200000000.png` and its close contact review is `map_road_contact_zoom.png`.

The corrected map capture proves that the V46 road texture renders. It also shows the road crossing the outward-bent cane of the southwest clump. A preview moving the whole clump 24px west clears that cane but crowds the neighboring bamboo group (`prop_shift_probe00000000.png`). Neither composition was ready for the normal map. PixelLab completed V47 with an inward-bent cane and a transparent road band. V47 then passed the focused collision test and normal Main-host movement trial; it is now the runtime texture for this existing instance. See `../bamboo_v47/REVIEW.md` and `SOURCE_ASSETS.json` for provenance and the later acceptance evidence. At the end of V46, before V47, the runtime map was unchanged.

## Outcome

- **West canopy gap:** rejected; pixel-identical to source.
- **Southwest canopy gap:** rejected; breaks a visible cane and leaves detached pixels.
- **Narrow L-shaped road:** visibly renders at near-native 11px width; the V46 art intersects the original bent southwest cane and ends before the route's southward turn completes. Preview only.
- **Whole-clump west shift:** rejected; it collides visually with the neighboring bamboo group.
- **Replacement clump:** PixelLab job `8954d402-5bed-4a8b-af4c-cce2cfa7fcf6` completed and produced V47. The separate V47 review records its later runtime trial and scoped acceptance.
- **V46 stage only:** runtime map and gameplay were unchanged; its art-only review had no gameplay capture or test. V47's subsequent runtime trial is documented separately.

## Source assets and hashes

See `SOURCE_ASSETS.json` for PixelLab drawing IDs, dimensions and SHA-256 hashes. The original bamboo images are copied here for review and are unchanged from their V45 source copies. Godot capture version: 4.6.2; no gameplay tests or gameplay MP4 were produced in this art-only review.
