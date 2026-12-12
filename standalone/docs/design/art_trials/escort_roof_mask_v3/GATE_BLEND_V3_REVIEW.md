# Escort V3 south-edge blend: native review and route recording

Date: 2026-10-04. **Verdict: opt-in visual trial with a passed south-route movement slice; no normal Escort promotion.** The hard horizontal cut below the courtyard's south wall is visibly softened at the gate camera. Moving views still show different pixel weights in the road, surrounding landscape and player/prop sprites, while the rear-wing backdrop band from the [composite review](COMPOSITE_V3_REVIEW.md) remains. This shader fades the protected source's final rows in the rendered image, contrary to the [V3 composition contract](../escort_roof_mask_v2/ESCORT_V3_MACRO_PLAN.md) that assigns this transition to world ground beneath the source. It cannot be the final gate treatment. Later [V4 world-ground trials](../escort_ground_contact_v4/REVIEW.md) were rejected at native review. The V3 candidate has not passed whole-region art, collision, remount or cold Continue gates.

## Scene change

The [gate-blend PackedScene](escort_region_whole_candidate_v3_gate_blend.tscn) inherits the [V3 composite](escort_region_whole_candidate_v3_composite.tscn). Its only new override is `EscortYardBackdrop`'s [trial shader](escort_backdrop_matte_v3_gate_fade.gdshader), which retains the V3 source-coordinate roof mask and fades source alpha over the final 3.2% of its height, about twelve rows of the approved 688×384 painting. The fade reveals the inherited landscape under the south wall and leaves geometry, collisions, props, action anchors, state/save/RNG code and the normal Escort scene untouched. It does not create a new ground asset.

Godot MCP Pro opened the exact inherited scene in the standalone Godot 4.6.2 editor, compiled the [Main-host capture driver](capture_escort_south_route_v3_gate_blend.gd), and reported zero editor errors. The editor was closed before every Movie Maker run.

## Five aligned native cameras

[The camera runner](capture_native_v3_gate_blend.ps1) generated five 1280×720, 60 FPS, eight-frame Godot AVIs and their extracted PNGs. All runs exited 0; every stderr log is empty and stdout has no `ERROR:` or `SCRIPT ERROR`. The [pixel receipt](native_v3_gate_blend_pixel_receipt.json) compares each view with the aligned V3 composite where available. North is pixel-identical, including the three protected roof interiors; east is pixel-identical to the road-only trial.

| Camera | Native screenshot, SHA-256 | Finding |
| --- | --- | --- |
| Gate | [PNG](escort_v3_gate_blend_gate.png), `060F35DCD4F4C65CA318FCF1DBCB54C4E09B7C6972EF1CC8EC0192D161CDA716` | The straight south-edge cut is no longer conspicuous below the wall. The broad fork and differing road/ground cluster scale remain. |
| Whole map | [PNG](escort_v3_gate_blend_full.png), `EEA46A3AA873B64741E29AFF939BF9E469683F1052B2149985E7A7A1BD399885` | The yard apron meets the region more softly, but courtyard, forest and farm materials are not yet one visual family. |
| North roof | [PNG](escort_v3_gate_blend_north.png), `1BAD298259653A8F3288D6B4813B6E9C77A75102CDC5A2AE9A56EA748D6D77BA` | Exactly unchanged from the V3 composite; its rear band remains. |
| West wagon | [PNG](escort_v3_gate_blend_west.png), `9686DD4936A786244D3F777206AD71EEA71AFA9CFFEF78566DF6896686EC3019` | Road remains readable. The fade affects only a small source-sheet corner near the upper right of this camera. |
| East field | [PNG](escort_v3_gate_blend_east.png), `B3CF062E86B66A03002B36DED462BFA806596B8D2B8707D6E659D9CD44499014` | Pixel-identical to the road-only east view; crop/ground scale remains unresolved. |

## Exact-scene Main-host movement

The [capture scene](capture_escort_south_route_v3_gate_blend.tscn) supplies this exact PackedScene to Main's existing tile-specific override. The [driver](capture_escort_south_route_v3_gate_blend.gd) asserts `scene_file_path` and `RoadContactV3` on the mounted map, stages a valid Escort tile after New Game, walks from the yard through the gate over twelve baked south Bézier samples to foot `(1051.891, 1103.874)`, then walks back into the yard using ordinary movement actions. It checks canonical state hash and world RNG cursors before and after travel. This is a staged tile entry, **not** a natural Town→Escort trip; it does not exercise E interactions or save remount.

Godot Movie Maker exited 0 and recorded [503 frames of Main-host gameplay](escort_v3_gate_blend_south_route.mp4) at 1280×720, 60 FPS, 8.383333 seconds, H.264 SHA-256 `223ED1586CCB4C219E1492D875E4C03793B23C1E0032D2F602298815D523982E`. The [stdout log](escort_v3_gate_blend_south_route.stdout.log) names the exact-scene route completion and unchanged state/RNG; stderr is empty. Representative in-game frames: [gate at 2 s](escort_v3_gate_blend_south_route_2s.png), [southward road at 4 s](escort_v3_gate_blend_south_route_4s.png), [return at 6 s](escort_v3_gate_blend_south_route_6s.png). The moving camera confirms the gate-edge improvement and shows that texture scale still differs between road and green ground.

## Next macro gate

Resolve the rear-wing backdrop band and shared road/grass/field pixel scale, then repeat five-camera and moving-camera review. The current route test establishes a walkable south spine on the exact opt-in scene; it does not establish whole-map traversability, all action reachability, cold Continue or readiness for normal Main selection.
