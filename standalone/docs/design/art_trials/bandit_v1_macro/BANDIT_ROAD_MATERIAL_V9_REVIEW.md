# Blackwind V9: atlas road material on the macro Bézier network

Date: 2026-10-03. Standalone opt-in scene only. The normal Blackwind scene, V8 evidence scene, all three road curves and widths, forest, watch shed, actor/action anchors, collision, Main state and RNG code remain unchanged.

## Change

The V8 whole-map view showed three broad, featureless brown ribbons. The existing PixelLab Wang atlas `bandit_foothill_wang64.png` already contains a 64×64 all-road cell at its upper left (SHA-256 `E7086401755C3F6BA1AABC910D24225B195EBDF5C162F6D0987DF49780EDEB43`). V9 reuses that accepted source in a shader that samples the cell with nearest filtering and world-aligned 64-pixel repetition. `bandit_route_network_v9.gd` inherits V6's joined-normal Bézier road meshes and changes only their material; it remains a separate PackedScene in `bandit_region_candidate_v9.tscn`. That scene directly instances the normal map, forest, V8 shed, V7 gate contact, V9 route network and existing backdrop clip. No generated image or modified source PNG was needed.

The task-local Aseprite MCP Pro extension was brought up on separate port 6518 and read the atlas through `open_sprite`, `get_sprite_info`, and `get_color_stats`. It reported one 256×256 RGBA frame and 29 unique colors, then closed the sprite without saving. The source hash above remained identical. This is native-pixel source inspection, not an Aseprite asset edit; connection evidence is in `../../../../tools/aseprite-6518/README.md`.

## Native review

| View | Evidence | Observation |
| --- | --- | --- |
| V8 whole region | [V8 full](bandit_candidate_v8_full.png), SHA-256 `4A6C9BE70CE6EBDEF32F2A3B4B1E2CD8ADE306518E54EDBE22BFE2ACA45A9BCD` | Flat brown roads dominate the south, west and east. |
| V9 whole region | [V9 full](bandit_candidate_v9_full.png), SHA-256 `22C151E76CEE69772B9462D7111B82CF3580DB72FFDD3B524548C8FD7F756583` | Fine cracks and dark specks now read along all three branches, but the 64px repeat is visible across their long straight stretches. |
| V9 junction | [V9 player camera](bandit_candidate_v9_junction.png), SHA-256 `83BC5BEC3ADA96E388FB5152DDFC11A3476E005C719EABF28711DE1F9A9EC4D3` | The cracked texture is legible beside the player. It does not yet marry the broad crossing to the camp gate's narrower painted trail. |

The V9 PNGs were extracted from eight-frame Godot 4.6.2 Movie Maker AVI captures at 1280×720/60 FPS using the project Compatibility renderer. Both native processes exited 0, and `candidate_v9_full_capture.log` and `candidate_v9_junction_capture.log` contain no `ERROR:` or `SCRIPT ERROR`. Read-only full-frame RGB comparison of V8/V9 whole-map stills found changes bounded to screen `(240,160)..(992,720)` and an unchanged upper 150px band; the V8 camp/forest composition stayed visually intact outside the road area. The V9 trial has no Main-host movement/action MP4 or cold Continue evidence. A headless dummy-renderer Movie Maker attempt crashed on texture sampling; the accepted evidence comes only from the native Compatibility renderer.

## Verdict

**Retain V9 as an opt-in material prototype, not normal production art.** It improves road readability without changing route geometry, but a conspicuous repeated crack motif, broad T-junction, gate-to-road material join and bright older props remain. The next macro pass should judge the shared road/forest/camp contact at a moving player camera and keep the three route centerlines and canonical actions intact. V8 remains the broader gameplay-proven candidate until a later scene passes those checks.
