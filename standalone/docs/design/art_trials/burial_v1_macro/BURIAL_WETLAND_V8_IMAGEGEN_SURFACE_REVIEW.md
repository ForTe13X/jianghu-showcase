# Burial wetland V8: ImageGen surface and layered drainage trial

2026-10-03. **Rejected as normal-map art.** This is an opt-in, presentation-only PackedScene in the independent standalone project. The normal `labs/skeleton_lab/screens/encounter/maps/mass_grave.tscn` was not edited.

## Source and scene contract

The built-in ImageGen tool made `burial_imagegen_ground_v8.png` (1254×1254 RGB, SHA-256 `96832F4D8FE61169C2997F67E04E6C5ADD559DEA88093552CC20111BE26EF6C7`) using `burial_ground_style_crop_128.png` as a **style and palette reference**, not an edit target. The full prompt was:

> Use case: stylized-concept. Asset type: game-ready 2D terrain material source for a top-down pixel-art Jianghu burial wetland. Input image: the attached 128x128 approved grave-painting crop is a STYLE AND PALETTE REFERENCE ONLY, not an edit target. Generate a square overhead ground texture, 1:1 top-down orthographic, with damp umber earth, desaturated olive leaf litter, fine reeds and moss fragments, soft shallow erosion and small soil grains. Restrained low-contrast detail at a game scale where a person is 24x36 pixels. Full-bleed texture to all four edges, visually tile-friendly. Pixel-art clusters with crisp pixels and no antialiasing, no lighting gradient, no vignette. The ground alone: no roads, paths, graves, stones larger than 12 game pixels, buildings, trees, props, water pools, objects, border, text or watermark. Avoid big circular crack/swirl motifs, repeated stamps, rectangular blocks, luminous greens, warm orange road bands. Match the reference's muted brown/olive values and granular drawing while supplying a coherent neutral terrain plane.

`burial_surface_v8.tscn` instances a reusable surface script. Its base shader grades and repeat-blends the ImageGen texture across 2048×1152. Four irregular, translucent mesh masses add low-contrast saturated forest-ground ownership. Two separate mesh ribbons follow authored `Curve2D` drainage channels near the northwest clue and eastern lowland. These are below the V7 roads and approved painting. The opt-in `burial_region_candidate_v8.tscn` inherits V7's four Bézier road ribbons, V3 forest and west/southwest contextual extensions. It hides V7's broad olive/brown Wang ground and flat root ColorRect. A candidate-only 38/48/58-pixel top/right/bottom alpha feather tests the painting contact; no source pixel is rewritten. The approved 688×384 painting remains SHA-256 `D696E9C5BCB08E93408909B1DF8DE92F1D5CFAD9F9CB1BA31CD023517F18CA9A`.

The V8 files add only ColorRect, MeshInstance2D and ShaderMaterial presentation nodes. They add no actor, blocker, action anchor, canonical state/RNG call or save mutation. The seven live action anchors remain inherited from the normal scene. This is a structural observation, not a V8 collision or action test.

## Aligned native Godot evidence

Godot 4.6.2 imported the source. OpenGL Movie Maker captured each view at 1280×720, 60 FPS, eight frames. All final capture processes exited 0; the final stderr logs are empty. PNGs were extracted from the source AVIs and inspected at actual capture scale.

| View | Evidence | Finding |
| --- | --- | --- |
| Whole 2048×1152 region | [`V7`](burial_candidate_v7_full.png) → [`V8`](burial_candidate_v8_full.png), V8 SHA-256 `97FAD57F325DF871F105772A41ED6E757A7E6138CB2E6A80464A212E9066EA7B` | V8 removes the broad flat olive gaps and brown Wang smears. The top ground remains a visibly repeated mottled material; the grave painting still reads as a separate central plate. Drainage does not clearly read at this scale. |
| West excavation / route, camera `(500,780)`, zoom 1.3 | [`V7`](burial_candidate_v7_west.png) → [`V8`](burial_candidate_v8_west.png), V8 SHA-256 `0A2F255CAD928DF23797BA319CE587605C4D2089616BC9A5C21AC6766C572BC1` | Existing forest/outpaint masks hide part of the seam, but the new ground shows coarse dark image clusters beside fine approved rocks and soil. The route remains visible in this static view. |
| South gate / spine, camera `(1024,844)`, zoom 1.3 | [`V7`](burial_candidate_v7_south.png) → [`V8`](burial_candidate_v8_south.png), V8 SHA-256 `6331FDB3D9A420669AC6FD7853CF25F43D462CEFCE80D8C35343D13E3C34CAA3` | Feathering removes the single sharp line but creates a broad blurry band over approved hut/stone pixels. The new floor's chunky texture and cooler values contrast with the fine road painting. |

The first V8 material sampling used the 1254-pixel source at 1:1 and is retained as `burial_candidate_v8_initial_full.png` / `burial_candidate_v8_initial_south.png`. It was coarser and warmer. The final shader samples the same source over 850 world pixels and grades it toward the painting. This improved the whole-map value but did not pass native-scale contact review.

## Decision and next boundary

Keep V8 opt-in and **do not promote it to `mass_grave.tscn`**. In particular, do not treat a softer alpha band as a convincing terrain join: its fade hides approved structure. The bright boardwalk/pond and detached outcrop still need biome material and object-base ownership. The two drainage meshes need a visibly authored ditch/water source that makes the northwest clue legible without covering its approach.

Before another regionwide fill, make one native-scale representative wet-soil source with smaller features and a matched south-gate contact against the protected painting. Keep the approved art and V5/V6 context pixels, check whole-map and west/south/east moving views, then run real movement, shoulder collision, all seven E actions, canonical state/RNG, cold Continue and regression. V7's 1,349-frame gameplay remains the prior south/west/north-clue evidence; **V8 has static art captures only**.
