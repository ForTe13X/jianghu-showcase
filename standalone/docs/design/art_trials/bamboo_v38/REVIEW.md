# Bamboo V38 — northwest culm variant

Date: 2026-09-28. **Accepted as a scoped normal-runtime prop slice; northwest-loop and full-region acceptance remain open.** This slice targets the existing northwest forest block `[0,0)..[704,704)` from the Qinghe V1 region blueprint and V2 integration plan. It does not create a new route, action, save field, or RNG authority.

## Source and review

PixelLab Pro Flash object job `c8ff846c-b734-4d73-aebf-875c7820728f` produced object `73cf7929-cdd6-409e-91e8-0f76ac10d2fb`, a transparent 160×192 high-top-down single-direction source. The prompt and seed `260964` request segmented upright culms, small diagonal leaf sprays, open space at the base, and no canopy crown or ground slab. The style reference was PixelLab object `cefd32dd-53f8-4d80-abbc-8dca045e3b2b`, the accepted `Bamboo Pass low culm edge layer 26`.

The raw generation had 6,469 colors and scored 38. PixelLab `reduce_colors` job `e5e96b70-4b9e-466a-ae4b-b5d9e36a9a31` matched the exact palette from `labs/skeleton_lab/assets/encounter_tiles/biome_props/bamboo_culms_bare_160.png`, with no dithering. The resulting transparent image has 26 opaque colors and scores 84.9 in PixelLab's pixel-art workbench. No resize, crop, recolor, or alpha edit was applied after palette matching. The production copy is byte-identical to the reviewed image.

The native-size [contact sheet](bamboo_nw_culms_contact.png) places the candidate beside both accepted leafless bamboo assets and the actual 24×36 in-game player frame. Its narrow segmented stems read as bamboo. The candidate is taller and lighter than the existing leafless source, adding a distinct back-layer silhouette. The palette match keeps the source colors inside the accepted asset's palette. One tiny colored singleton remains in the raw generation and may be visible on very close inspection; it is not part of the native-size production palette-matched file's 26-color issue assessment.

Two earlier PixelLab explorations were rejected and were not added to the project: object `bafc7539-d8ff-4fdb-8856-39d0138c5891` formed palm-like radial crowns; object `3d49d8e8-372f-4e6f-a585-800a3426da17` repeated the same frond silhouette in a low understory band. They fail the existing V2 admission rule against radial foliage.

## Scene and gameplay binding

`labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn` now uses the existing reusable `world_prop.tscn` for `Props/northwest_culms_variant`. The instance occupies the existing northwest grove placement at world foot `(160,288)` and keeps the native 160×192 art. Its one collision footprint is `Rect2(-34,-10,68,20)`, confined to the visible roots; the existing branch roads and all nine catalog-bound interaction anchors remain unchanged. This is scenic cover, so it adds no new interaction. The local E action, interaction controller, and canonical Main authority remain as before.

The focused Bamboo scene/collision suite passes **2/2 tests with 99 assertions**. The reusable interaction-scene suite passes **3/3 with 12 assertions**. A normal Main-host Movie Maker capture reaches every listed waypoint through ordinary movement and collision; its log confirms that canonical state and world RNG cursors stay unchanged. The capture uses an isolated staged Bamboo tile and is automated gameplay evidence, not a human playtest or continuous Town-to-Bamboo route. Inspected still, MP4, logs and source hashes are recorded in `labs/standalone_qinghe/evidence/scene_migration_sf07/BAMBOO_V38_EVIDENCE.json`. A complete northwest-loop or region-level visual acceptance is not claimed.

## Reproduction and hashes

- Palette-matched source and runtime copy: `635883F39E40E06837859F9372C3E48D76D13E9BC707AA73A85F2E281C8AC7E2`.
- Raw generation before palette matching: `3D8195D0AD2B86425A8A764BE8931629BCC4472727291BF9C814DFADB4FCB615`.
- Approved palette source `bamboo_culms_bare_160.png`: `AC33A3531A5B49E2885613A5FBED414EDF43E96E44DCC76C784CC8702ABC3B77`.
- Native-size contact sheet: `9E573ABEB02C94EEDBCED01EE39018E4B98A107F1560FADA1F56B35532EC6838`.
- `make_contact_sheet.py` regenerates the comparison with Pillow 9.3.0. `inspect_palette.py` lists dominant colors for review.
