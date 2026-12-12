# Qinghe Town furnishing and interaction audit: market to urn V9

**Status:** capture gate completed on 2026-10-03; verified outcome and artifacts are in [REVIEW.md](REVIEW.md). This is an isolated Main-host evidence scene; it does not modify the normal Town layout, props, actions, state rules, or saves.

## Macro and scene boundary

The accepted Town review keeps a single street spine and six entrances. Its ordinary-input V3 recording reaches eight furnished floors and both stairs. `qinghe_town.tscn` instances `qinghe_town_world.tscn`; that world instances a reusable site shell and dynamically instantiates separate building, furnishing, and prop PackedScenes from authored descriptors. This follows [Godot's official scene-instancing practice](https://docs.godotengine.org/en/stable/getting_started/step_by_step/instancing.html): one saved scene is reused as a blueprint, while each instance can carry its own placement and properties. The Town screen only presents coordinates and action intent; Main owns canonical effects, save and world RNG.

| Enterable site | Floors | Existing authored furnishing/action evidence | Material gap |
| --- | ---: | --- | --- |
| Yunshang Cloth | 2 | 16 ground and 11 upper furnishing instances; V3 both floors; V5 rack equip/save | Armor ownership was staged in V5. |
| Huichun Clinic | 1 | 16 furnishings; V6 herb focus, medicine use/save | Injury and medicine ownership were staged in V6. |
| East Teahouse | 1 | 17 furnishings; V7 urn focus, tea/save | Grain and satiety were staged in V7. The market-to-urn chain is not yet captured. |
| Post Station | 1 | 14 furnishings; V4 ledger focus and live route quote | Read-only path is covered. |
| Sihai Inn | 2 | 15 ground and 10 upper furnishings; V3 stairs; V8 bed rest/save | Coin and injury were staged in V8. |
| Six Doors | 1 | 15 furnishings; V4 docket focus and current law record | A changed-law docket scenario is not captured. |

All eight floors are visited in the [Town V3 eight-floor MP4](../town_macro_review_v2/town_floor_survey_v3_eight_floors.mp4). The scoped action clips and limitations are recorded in the [accepted Town review](../town_macro_review_v2/REVIEW.md). The V9 route targets the narrowest missing production chain: the outdoor market goods prop produces a grain commodity through Main's normal scavenge action, then the Teahouse urn consumes that same grain through Main's existing tea action.

## Staged capture contract

[V9 scene](capture_town_market_to_urn_v9.tscn) and [driver](capture_town_market_to_urn_v9.gd) start at the real Main menu and west-gate New Game spawn. Movement uses ordinary directional input, the goods and urn use E, and the interior path observes furnishing collision. One isolated fixture changes satiety from 100 to 73 before movement so the tea action is useful. **Grain is never staged.** The driver expects fresh grain 0 and Town pool 50, then verifies market E gives grain 1 and pool 49, saves a valid matching state, and later verifies urn E yields grain 0 and satiety 93. The market may advance the loot RNG stream; the tea and exit must leave the post-scavenge world RNG cursor snapshot unchanged. The driver also checks one-use tea availability and saves six in-game PNGs.

This tests the market-to-urn resource chain with an explicit satiety fixture. It does not establish natural satiety depletion, a fresh-machine export, changed law, medicine purchase, armor acquisition, or human gameplay approval.

## Capture and admission gate

1. With the sole Jianghu Godot slot, compile the driver through Godot MCP Pro. Fix only driver issues. Run one native fixed-fps dry run; require exit 0, no `ERROR:`, and the complete V9 final log line.
2. Record the same scene with native Godot Movie Maker at 1280×720/60 fps, then transcode its AVI to H.264 MP4 with the local FFmpeg. This is an in-game capture; do not use a desktop recorder. Expected runtime is about **10–15 seconds of gameplay** (roughly 600–900 frames), plus import/capture/transcode time.
3. Inspect the saved market focus/receipt, door focus, urn focus/result and exit screenshots, plus at least one decoded frame from the MP4. Confirm the goods prop and urn are visible, the focus prompts are legible, and the actor route does not cut through furnishings. Log exact frame count, values, save equality and RNG checks; hash the final MP4.
4. If any visual, route, or state check fails, retain the harness as a failed trial. Keep the accepted V2–V8 evidence and normal Town composition intact. Add verified V9 evidence to the Town review and evidence index only after the complete gate passes.

Suggested native capture invocation from the standalone root, after MCP compilation and dry run:

```powershell
& 'C:\Users\Administrator\AppData\Local\Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64_console.exe' --path . --rendering-method gl_compatibility --resolution 1280x720 --fixed-fps 60 --write-movie 'docs/design/art_trials/town_market_to_urn_v9/town_market_to_urn_v9.avi' --scene res://docs/design/art_trials/town_market_to_urn_v9/capture_town_market_to_urn_v9.tscn *> 'docs/design/art_trials/town_market_to_urn_v9/town_market_to_urn_v9.log'
```

The command ran successfully. Its observations, artifact hashes, and remaining limits are recorded in [REVIEW.md](REVIEW.md).
