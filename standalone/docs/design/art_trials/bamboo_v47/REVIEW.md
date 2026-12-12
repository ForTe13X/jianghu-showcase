# Bamboo southwest corridor clump V47

Date: 2026-09-28

## PixelLab result

PixelLab Pro Flash edited the original 160×160 southwest bamboo clump at its existing size, retaining transparent background. It moved the outward bend and foliage inward while preserving the clump's rooted base, upright canes, jade palette, and pixel-art outline. The candidate alpha bounds are x=16..118, y=5..153. The full road corridor at source x=122..143 is transparent in every row; zero opaque candidate pixels intersect the road band. The candidate has 94 colors and changes 8,642 pixels relative to the original, so the full sprite was visually reviewed rather than treating it as a surgical edit.

## Godot map review

`bamboo_corridor_map_preview.tscn` combines the candidate with the 11px-center V46 route strip in a preview copy of the Bamboo map. Its corrected camera is at (520,512) with zoom 0.9 in the 640×360 logical viewport. Godot 4.6.2 rendered `corridor_map00000000.png` at 1280×720. At native map scale, the bent cane remains clearly on the left side of the corridor, the road is continuous through the visible segment, and the nearby bamboo masses remain distinct. `contact_zoom.png` documents the narrowest gap; `corridor_candidate_4x.png` marks the required clear band in red.

This clears the visible route/art contact and passed a focused normal-gameplay trial. The candidate is now the texture on the existing `southwest_bamboo` world-prop instance. A static-map GUT test passed 4/4 with 117 assertions. It checks the clear source band, unchanged placement/footprint, all nine existing action anchors, and a walkable x=480 passage across y=560..680. A Main-host capture then reached all seven route waypoints, including the x=480 west branch beside the clump; the capture driver verified canonical state hash and world RNG cursors remained unchanged during movement. The inspected south-leg frame shows the character on the native road beside the revised cane; the north-leg frame shows the route turn. The clip is H.264, 1280×720, 30fps, 501 frames / 16.7s.

This accepts the scenic-clump revision and its local passage. It does not complete Bamboo's west loop or prove the southern y=800 turn, remaining ecological blocks, or full route traversal. The V46 PixelLab road overlay remains preview-only; production gameplay continues to use the existing native road painter. Full runtime evidence and exact hashes are in the [capture index](../../../../labs/standalone_qinghe/evidence/bamboo_v47_corridor/EVIDENCE.md) and `EVIDENCE.json`.

## Provenance and files

- Source: `../bamboo_v46/southwest_bamboo_original.png`, PixelLab drawing `21fc03d9-2834-4058-9271-2bdeece5486a`.
- PixelLab Pro Flash edit job: `8954d402-5bed-4a8b-af4c-cce2cfa7fcf6`; resulting image/source ID: `f386a79e-3d10-5a7d-8493-52b4222ce8f8`; seed 4706; text-edit prompt and model provenance are in `SOURCE_ASSETS.json`.
- Candidate: `southwest_bamboo_corridor_candidate.png`.
- Preview scene: `bamboo_corridor_map_preview.tscn`; its road layer is preview-only.
- Godot frame: `corridor_map00000000.png`; enlarged contact: `contact_zoom.png`; native texture inspection: `corridor_candidate_4x.png`.
- Gameplay placement, footprint, route painter and action anchors are unchanged. The texture-only map change passed the focused tests and Main-host trial above; canonical state/RNG were unchanged during movement.
