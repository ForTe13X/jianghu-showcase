# Escort Yard whole-region V1: native visual review

Date: 2026-10-03. **Verdict: reject this opt-in candidate for normal Escort.** The single landscape produces a much stronger connected forest, meadow and eastern fallow field at map scale than V19, but it fails the protected roof and route-contact visual gates. Keep the existing normal map and V19 route/gameplay evidence as the current baseline. This trial changes no normal scene, action definition, canonical state, save or RNG code.

## Native evidence

The [capture script](capture_native_v1.ps1) ran the new [PackedScene](escort_region_whole_candidate_v1.tscn) in Godot 4.6.2 OpenGL Compatibility Movie Maker. Each camera recorded eight 1280×720 frames at 60 FPS and exited 0. The PNGs are extracted native frames, not editor or desktop screenshots:

| Camera | Candidate frame | Visual finding |
| --- | --- | --- |
| Whole map, `zoom 0.3` | [full](escort_whole_v1_full.png) | Connected west/north forest and continuous east soil greatly improve V19's isolated green/brown plates. The inherited tree crowns still stack over painted forest and the left road end is visibly square. |
| North roof, `zoom 0.85` | [north](escort_whole_v1_north.png) | **Fail:** large pale source-sky rectangles remain beside and above the approved high and wing roofs. The conservative V24 matte preserves architecture, but does not fully isolate it from its old background. |
| South gate, `zoom 1.3` | [gate](escort_whole_v1_gate.png) | **Fail:** the road is broadly open, but its dense ImageGen soil texture is soft and finer than the crisp courtyard pixels; a horizontal material seam sits immediately below the wall and the three-way road junction reads as overlaid bands. |
| West search, `zoom 1.3` | [west](escort_whole_v1_west.png) | **Fail:** the west road stops at a hard vertical soil edge beside the overturned wagon. V4 removed distinct painted tall trunks from the accessible west interior, but very dense background brush behind retained V12 collidable tree instances still makes visual solidity ambiguous. |
| East milestone/field, `zoom 1.0` | [east](escort_whole_v1_east.png) | The curved route is open and the generated fallow soil joins the field margins better than V19's brown rectangle. Crop rows remain deliberately separate instances. The road/field texture still has a finer, softer scale than those sprites. |

Compare the aligned [V19 whole-map baseline](../escort_v1_macro/escort_macro_candidate_v19_full.png), which has sparse disconnected west trees, flat grass, a straight brown strip above the courtyard, and rectangular east soil plates. V1 fixes the broad land ownership problem but introduces a new scale split between the painted landscape and approved sprite layers. The source [V4 background](escort_landscape_2048x1152_v1.png) and [provenance](PROVENANCE.md) are retained for a bounded follow-up, not adopted.

The five capture stdout logs under `native_capture/` report no `ERROR:` or `SCRIPT ERROR`; stderr logs are empty. The headless import exited 0 but printed 315 repetitions of Godot's `_try_parent_dialog` editor popup error to `import.stderr.log`. They are not scene-specific parser diagnostics and are not grounds to claim a clean import log. No Godot process remained after capture. This is **static presentation evidence only**: the seven inherited action anchors, patrols, collision, Main-host movement, save/state and world RNG were not exercised in this V1 trial because the art gate failed. The approved 688×384 courtyard source file remains byte unchanged and separate; this review does not claim a pixel-perfect whole-mask equality proof.

## Follow-up boundary

The next attempt should solve the high-roof/wing-roof sky extraction against the approved source with a reviewed protection mask, then shape the west road terminus/three-way junction and match ground pixel cluster size to the native courtyard. Keep the V4 low understory idea while treating V12 tree footprints as the only tall accessible west trees. Recheck the same five aligned Godot cameras before any Main-host gameplay or normal-map promotion. Do not add edge props to compensate for these macro defects.
