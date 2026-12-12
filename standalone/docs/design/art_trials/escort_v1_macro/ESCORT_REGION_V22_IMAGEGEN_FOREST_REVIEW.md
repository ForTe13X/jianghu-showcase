# Escort V22 ImageGen forest mass: opt-in visual trial

Date: 2026-10-03. Standalone copy only. The [source-coordinate macro blueprint](ESCORT_NORTH_SEAM_MACRO_BLUEPRINT_REVIEW.md) and [interaction audit](../interaction_audit_v1/REVIEW.md) set this trial's scale and acceptance boundary. PixelLab was not called.

## Asset and scene

Built-in ImageGen made [one transparent forest mass](escort_imagegen_forest_v22.png), 1774×887 RGBA, SHA-256 `AFF6466B5D10E45021D92AB1CD7EB8D6A69823EFA735F280077CD4929B7DA502`. The 688×384 approved Escort courtyard source and the V19 north camera were style/scale references, not edit targets. `escort_region_candidate_v22.tscn` derives from V19 and draws the generated bitmap as one Sprite2D at world `(500,54)`, scale `0.48`, z `-10`: over the terrain and behind the approved yard painting. The candidate adds no collision, action anchor, actor, state or RNG code. Its footprint connects visually to the west shelterbelt and stops before the east milestone route.

Final accepted-generation prompt:

> Use case: stylized-concept
> Asset type: one transparent pixel-art environmental sprite for a top-down 2D Godot game, proposed Escort Yard north forest extension.
> Input images: the 688x384 courtyard painting is a STYLE REFERENCE only; the 1280x720 gameplay screenshot is a SCALE AND COMPOSITION REFERENCE only. Do not repaint either source image.
> Primary request: draw one coherent asymmetric forest backdrop mass that can live behind the upper roof and connect visually to the dense forest at the courtyard's west. Across a wide horizontal composition, establish an irregular transition from forest floor to dense broadleaf tree crowns and small trunks, with a thinner open center behind the high central roof and deeper irregular canopy weight to the left. Organic depth, varied crown sizes and silhouettes, no repeated identical trees or flat hedge rows.
> Style/medium: crisp hand-authored 2D game pixel art, native-scale clusters and restrained 1-3 pixel outlines, matching the provided courtyard's dark desaturated olive green, charcoal wood, dusty gray-green and muted earth palette. Top-down three-quarter game view with light from upper left.
> Composition/framing: a single wide connected mass centered in the canvas, designed to be cropped to a roughly 2:1 landscape sprite. Its upper and lower silhouettes should be ragged and naturally fade through separated leaves. Full transparent background outside the mass. No rectangular ground plate or frame.
> Constraints: this is only environmental vegetation, no courtyard, no buildings, no roofs, no people, no text, no road, no furniture, no UI. Preserve genuine transparency around the cutout. Avoid glossy concept-art shading, blurry antialiasing, isometric perspective, repeated canopy bands, and bright saturated grass.

The final source image was copied from Codex's built-in generated-image output into this project before scene integration. A second [ImageGen upward-outpaint result](escort_imagegen_outpaint_rejected_v22.png), 1679×937, SHA-256 `3B8D94E161F1BDFB8BBAE044C47CC8EF7497FDC9406A4080D2A1C9587E18DCC2`, was rejected. Its prompt asked to put the exact original 688×384 painting at the bottom of a taller image and extend only above it. The result instead reinterpreted and rescaled the entire courtyard, so it cannot protect the approved roof, walls, actors or source pixels. It is not referenced by any scene.

## Native-scale evidence

The aligned [V19 north](escort_macro_candidate_v19_north.png) / [V22 north](escort_macro_candidate_v22_north.png) and [V19 whole-map](escort_macro_candidate_v19_full.png) / [V22 whole-map](escort_macro_candidate_v22_full.png) pairs came from eight-frame Godot 4.6.2 Movie Maker runs at 1280×720 and 60 FPS. The final V22 capture logs `v22_capture_north.log` and `v22_capture_full.log` have no `ERROR:` or `SCRIPT ERROR`; each process exited 0. The captures were extracted from their AVI streams by ffmpeg. V22 north SHA-256 is `9403A437EA2C1444ABD6ECA6F0F094574434024274117F8801372E6E2AB2544D`; V22 full is `B92B10715D8C10F6DAB00498EBE7F7286C18BF5EFD7E704D700727DB303A35D8`.

A read-only RGB comparison of aligned north captures found zero differing pixels in screen rectangle `(350,420)..(930,700)`, a protected central building/action-area sample. The full-image difference is bounded to `(0,0)..(1200,416)`, where the forest backdrop is visible. The original 688×384 source PNG remains untouched. Godot MCP Pro connected to the standalone project, opened the V22 PackedScene, confirmed the forest Sprite2D in the inherited scene tree and returned zero current editor errors.

## Verdict

**Keep V22 opt-in as a candidate connected forest mass; do not admit it as the north seam fix.** The whole-map forest patch is denser and joins the west belt better than the repeated V21 canopy row. At the north camera the generated crowns are larger and softer than neighboring sprites, and the straight brown strip above the roof still reads as the painting boundary. The planned [pilot window](ESCORT_NORTH_SEAM_MACRO_BLUEPRINT.png) is `x710..1360, y264..542`; V22 is a broader backdrop, not the required pixel matte inside that window. The next step is to define the exact roof/side-building protection mask and extend background through that seam without changing approved architecture. Because this visual gate fails, V22 has no gameplay capture and the normal Escort scene remains unchanged. V12 still carries the documented outer routes; V19 is the preferred ground-ownership diagnostic.
