# R10 visual-spike generation status

Updated: 2026-08-05

| Planned artifact | Built-in call | Workspace final | Size checked | `view_image` checked | Status |
|---|---|---|---|---|---|
| `r10_menu_direction.png` | built-in `image_gen`; source `r10_menu_direction_source-v1.png` | present | 640×360 | yes, original detail + grayscale | **accepted** |
| `r10_world_map_direction.png` | built-in `image_gen`; v1 rejected, source v2 accepted | present | 640×360 | yes, original detail + grayscale | **accepted** |
| `r10_battle_result_direction.png` | built-in `image_gen`; evidence-only prompt aligned to R10-12 | present | 640×360 | yes, original detail + grayscale | **accepted** |

The two 2026-08-04 menu attempts remained running for about 14 minutes and were terminated without output; no file appeared under `%USERPROFILE%\.codex\generated_images` in that failure window. On 2026-08-05 the built-in service recovered. No CLI/API fallback was used. No external asset was used.

The first map source was rejected because only one reachable route read as jade. `r10_world_map_direction_source-v2.png` is the accepted source: exactly seven nodes, six route lines, one gold current node, two jade reachable nodes, one lacquer boss, and subdued blocked nodes. Rejected source v1 stays named as reject evidence and is not a final.

The battle prompt was deliberately changed from “WHY / actionable causes / TRY BUILD” to `OBSERVED / BLOCKED / SHIELD / MISS`. That is not cosmetic: R10-12 can project explicit event evidence but cannot prove a cause or recommendation. The final contains exactly three observation cards and no advice.

## Final artifacts

| Final | Source | Final SHA-256 | Root inspection |
|---|---|---|---|
| `r10_menu_direction.png` | `r10_menu_direction_source-v1.png` (`1cb223a5b5ce9705e7f0a751fb63396b18caaa35b131810629ee80050fdbe039`) | `bd10a7e7c163dfb60e6fb55ee2e0406c0194c5bec68a521954418a202e212fa4` | exact labels; selected NEW ROAD remains unique at 50%; no watermark/crop/garble |
| `r10_world_map_direction.png` | `r10_world_map_direction_source-v2.png` (`5ea119adb97626fba31c4964d1f2cf12730928ddf452b6fa426d7b4d13be6ab3`) | `32572b568abadd5a6951a98891ef3c4945b323086ac3030897a8ee00317bc507` | seven nodes; selected/reachable/blocked/boss survive grayscale through shape, border, value, and labels |
| `r10_battle_result_direction.png` | `r10_battle_result_direction_source-v1.png` (`02b682f9b659a67292da5d3643e6b9695f702327138354a8d8621094516ddd05`) | `f1e57c23fee22549a918bcd174e941f4bc3439bdbfb10f731877cd24bdff8a55` | DEFEAT first; exactly three OBSERVED cards; LOG and RETURN; no cause/recommendation vocabulary |

All built-in sources were 1672×941. Finals use the centered 1672×940 crop and deterministic nearest-neighbor resize to 640×360. Grayscale inspection copies live under `reports/raw/r10_04/grayscale/`; they are evidence, not product assets.

The authoritative prompts, palette, scope, source policy, and integrator kill gate are in `docs/design/ROUND10_VISUAL_DIRECTION.md`. R10-04 is now **3/3 accepted as a visual direction spike only**. None of these PNGs is referenced by a Godot scene and none proves product integration or human comprehension.
