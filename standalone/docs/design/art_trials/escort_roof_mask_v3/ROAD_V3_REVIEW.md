# Escort V3 joined-road trial: native visual review

Date: 2026-10-04. **Verdict: keep opt-in; do not promote to normal Escort yet.** The V3 road makes the gate junction one legible surface and curves the west endpoint into the forest. The inherited roof shoulders, ground-material boundary at the gate, and differing landscape/prop pixel scales still fail the whole-region visual gate. This is a bounded macro road pass, not a gameplay or route admission.

## Implementation and provenance

The [builder](build_road_union_v3.py) reuses the exact west, east and south cubic Bézier controls from the V1 landscape/terrain scripts, samples them into a single alpha union, and adds a short curved west cap. It applies one nearest-neighbor 2× road texture to a central core, with a darker feathered undercoat. The [PackedScene](escort_region_whole_candidate_v3_road.tscn) inherits V2; only the V2 road emitters are hidden, and the [two-layer visual mesh](escort_road_contact_v3.tscn) is instanced. These two meshes are full-map quads with Bézier-derived alpha textures, rather than editable swept-corridor geometry. The approved courtyard source, landscape source, blockers, props, action anchors, save/state/RNG and normal Escort scene are unchanged. Neither road layer has collision.

Godot MCP Pro connected to the standalone Godot 4.6.2 editor, validated `escort_road_contact_v3.gd`, opened the inherited V3 scene, found `RoadContactV3/Undercoat` and `RoadContactV3/Core` in the scene tree, and reported zero editor errors. The editor was closed before native Movie Maker capture.

## Native evidence

[The capture script](capture_native_v3_road.ps1) ran five exact V2-aligned cameras in Godot 4.6.2 at 1280×720, 60 FPS. Each capture exited 0, wrote eight AVI frames, and yielded one PNG. All five stderr logs are empty; stdout contains no `ERROR:` or `SCRIPT ERROR`. The AVIs and logs are in [native_capture](native_capture/). The [comparison receipt](native_v3_road_pixel_receipt.json) counts differing pixels against the corresponding V2 native frames; the differences are observational pixels, not evidence of walkability.

| Camera | V3 native screenshot, SHA-256 | V2→V3 changed pixels | Review |
| --- | --- | ---: | --- |
| Whole map | [PNG](escort_v3_road_full.png), `A768609C953DA0C7D5B099C17A31245F1BDA4AC4FA44A9DAB5FD27F3CFA8D99F` | 103,541 / 921,600 | The three arms read as one road network. The courtyard remains a separate-looking island in the forest and field material. |
| North roof | [PNG](escort_v3_road_north.png), `31C868E3AB8DC54592436F6FD6837ECC257E27B55016C352672BA6EBFAAE3C6A` | 0 | Pixel-identical to V2; pale rear-wing shoulders and ghost distant structures remain. |
| Gate | [PNG](escort_v3_road_gate.png), `12249CE2AE1993DBD88D56D067E790FD61C07E989FE45A10523B113255CE9464` | 514,120 / 921,600 | The stacked-cross appearance is reduced, but the horizontal ground-material seam and broad fork still read strongly at player scale. |
| West wagon | [PNG](escort_v3_road_west.png), `71D9C50DC9035CB193E9634DF040449EF52D5F1067FCBAEA622381B837D20FB3` | 300,220 / 921,600 | The straight cut at the old road end is gone; the curved end sits behind the wagon. Forest edge still needs collision/readability review. |
| East field | [PNG](escort_v3_road_east.png), `B3CF062E86B66A03002B36DED462BFA806596B8D2B8707D6E659D9CD44499014` | 165,833 / 921,600 | Route remains clear, but the soft surrounding terrain and crisp crop sprites differ in pixel weight. |

## Next macro gate

Finish a source-coordinate roof/background silhouette and align the gate ground treatment and east field pixel scale before moving the candidate into Main. Then use Godot-native movement, interaction, save/remount and route captures against the exact promoted scene. The five frames above are static visual evidence only.
