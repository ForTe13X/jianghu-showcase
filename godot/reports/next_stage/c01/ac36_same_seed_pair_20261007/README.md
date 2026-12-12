# C01 AC-36 same-seed policy pair

The Godot capture scene runs the Focus and Withdraw policies from the same committed opening draft, battle ID, seed, and initial-state hash. It advances each branch through 240 `RtBattleStep` calls, then displays each resulting state in the C01 game scene and saves a viewport image.

| Policy | Companion route | Companion damage to netter | Incoming damage: hero / companion | End HP: hero / companion |
|---|---|---:|---:|---:|
| Focus netter | `(2,5) → (3,5) → (3,4)` | 10 | 12 / 10 | 108 / 80 |
| Withdraw to `(0,5)` | `(0,5)` | 0 | 20 / 0 | 100 / 90 |

The paired branches share initial-state SHA-256 `1b5f714bf1f497346f3f162e94bac67a6f631a0432d7bcad82c682d1a9447c20`. The comparison exposes a route and pressure tradeoff: Focus pressures the controller while sharing incoming pressure with the companion; Withdraw moves the companion to the safe edge while concentrating incoming pressure on the hero. The refreshed captures record base HEAD `342d10fc37e65d13ef339b72f83775934d8f8e09`; each report also pins the exact working-tree sources it used.

## Captures and reproduction

- [Archived Focus state, tick 241](../../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-684feb25c58e83d0)
- [Archived Withdraw state, tick 241](../../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-af3fa44449a25736)
- [Archived 88-second narrated UI-to-outcome comparison walkthrough](../../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-ec97c155840209b2)
- [Archived Edge TTS narration track](../../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-b0bd987fc041b89b)
- [Synchronized Chinese subtitles](subtitles_zh-CN.srt)
- [Video and audio manifest](walkthrough_manifest.json)
- [Continuous frame capture report](video_capture_report.json)
- [Continuous capture scene](ac36_pair_walkthrough_capture.tscn)
- [Continuous capture runner](ac36_pair_walkthrough_capture.gd)
- [Narration, subtitle, and video builder](build_ac36_policy_walkthrough.py)
- [UI-control same-seed capture scene](ac36_ui_pair_capture.tscn)
- [UI-control capture runner](ac36_ui_pair_capture.gd)
- [UI-control capture report](ui_input_capture_report.json)

## Party-order control path

The current [four-frame UI capture](ui_input_capture_report.json) starts both policies from the same post-draft state hash and uses the rendered C01 party-order widgets. The runner configures Focus → netter or Withdraw → `(0,5)` on the live controls, then activates the visible Issue button's `pressed` signal. The connected `RtPartyOrders._on_issue` → `order_requested` → `BattleSession._on_party_order_requested` route commits each order before the paired 240-step playback. The report pins the capture scene, UI, session, reducer and C01 content hashes.

| Policy | Order controls after issue | Board after 240 steps |
|---|---|---|
| Focus netter | [Archived Focus and netter selected](../../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-e005de6c4ded093b) | [Archived Tick 241 board](../../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-684feb25c58e83d0) |
| Withdraw to `(0,5)` | [Archived Withdraw and destination selected](../../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-ac8a363e673dadb5) | [Archived Tick 241 board](../../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-af3fa44449a25736) |

This is in-game viewport evidence of the widget-to-session command path. The button signal is activated by the capture runner, dropdowns and coordinates are configured on their live widgets, and OS pointer hit testing and independent human input are not exercised. The paired board images reproduce the same routes and pressure figures as the scripted walkthrough above; they do not establish player usability or balance.

The walkthrough is H.264/AAC at 1280×720 and 30 fps, with Chinese Edge TTS narration from `zh-CN-YunxiNeural` and burned-in captions. The container and audio track are 87.648 seconds; the 30 fps video stream is 87.633 seconds, within half a frame of the audio end. The sidecar SRT carries the timed narration through 87.648 seconds. The walkthrough introduces each policy with its captured order panel, then uses the 121 Godot viewport samples per branch from `video_capture_report.json`, recorded every two reducer steps and resampled to the narration timeline. The final comparison states the measured damage and pressure split after both branches finish. The manifest pins the UI capture report, video builder, audio, subtitles and output video.

Run `res://reports/next_stage/c01/ac36_same_seed_pair_20261007/ac36_ui_pair_capture.tscn` to refresh the party-order UI and final-state screenshots, or `res://reports/next_stage/c01/ac36_same_seed_pair_20261007/ac36_pair_walkthrough_capture.tscn` for continuous viewport frames. Both scenes run in the connected Godot editor and capture `Viewport.get_texture()` inside the game process. Run `python godot/reports/next_stage/c01/ac36_same_seed_pair_20261007/build_ac36_policy_walkthrough.py` after the continuous capture to recreate the TTS and video outputs.

This is deterministic in-game viewport evidence, not an independent human playtest or balance finding. The longer [Archived 200.5-second C01 group walkthrough](../../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-7a27ffa651eee476) remains a separate Focus-policy recording. These captures do not change production content, world state, rewards, or B01's source-geometry hold.
