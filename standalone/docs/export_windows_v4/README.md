# Windows export V4: Escort ↔ Mass Grave Journey paint

Verified 2026-10-04 in the standalone project copy. The V4 release PCK includes the normal [Journey scene](../../labs/skeleton_lab/screens/journey_screen.tscn), its `EscortGravePaint` PackedScene child and the reviewed [608×208 panel](../../labs/skeleton_lab/assets/journey/qinghe_escort_grave_midpoint_608x208.png). It also includes the two earlier Temple paint children. Capture uses Godot Movie Maker and direct in-game viewport PNGs, with isolated `APPDATA`, `LOCALAPPDATA`, temporary files and movies on D:.

## Release pair and regression

[`Export-Windows.ps1`](../../Export-Windows.ps1) rebuilt the Windows release pair using Godot 4.6.2 and matching templates. The export exited 0. `build/windows/export.log` has zero `ERROR:`, `SCRIPT ERROR:`, failed-resource or load-error lines.

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| `build/windows/Jianghu.exe` | 104,653,312 | `3B2D3F99BD640961AAD1A1A200F0F7233B7DE45B02801CE22D3224DC294D93D1` |
| `build/windows/Jianghu.pck` | 607,160,544 | `332574B32ABEE449EA40473EDF2DF8E1002632369A103D89080E1A5BB2078C83` |

The pre-export full [GUT log](../design/full_gut_20261004_escort_grave_bamboo_hook.log) passed **3,186/3,186 tests, 100,222 assertions, 107 scripts**, exit 0 in 556.186 seconds. Log SHA-256: `81973CD704E8FD3484B8413630B6AC6DA7ED08D5E5A71B7A9F9CCFE3A8896290`.

From a separate working directory, stock Godot loaded that exact PCK with `--headless --main-pack <PCK> -s res://docs/export_windows_v4/pack_probe_journey_v4.gd`. The [probe source](pack_probe_journey_v4.gd) and [stdout](pack_probe_journey_v4.stdout.log) report `PACK_PROBE_JOURNEY_V4_PASS`: the normal Journey PackedScene, all three paint children and all three 608×208 panel textures loaded from the pack. The process exited 0 and [stderr](pack_probe_journey_v4.stderr.log) is empty. This is a packed-resource check, not visual gameplay.

## Exported EXE menu smoke

The exact exported EXE/PCK pair launched with a fresh [D: profile](export_menu_profile_path.txt). Its [Movie Maker stdout](export_menu_v4.stdout.log) records **120 frames / 2 seconds at 1280×720/60**; process exit 0, [stderr](export_menu_v4.stderr.log) empty. The [H.264 MP4](export_menu_v4.mp4) decoded fully; [FFprobe](export_menu_v4.ffprobe.json) confirms frame count, rate, dimensions and duration. MP4 SHA-256: `28F523CD3EDD7F827DE6B9057A42ADEF8DC749833766513B7E7594515A39324A`, byte-identical to the [V3 menu MP4](../export_windows_v3/export_menu_v3.mp4). The inspected [one-second native frame](export_menu_v4.png) has SHA-256 `40A0037CB3EDE2EF4EAF9A2473716596CAB13CB5FEA3334B0B965CD6BFB33847`.

## Packed Main-host Escort ↔ Grave gameplay

Stock Godot loaded the exact V4 PCK from a separate working directory and ran the included [PCK capture scene](capture_pck_escort_roundtrip_v1.tscn). Its [driver](capture_pck_escort_roundtrip_v1.gd) inherits the production [normal Main route](../design/art_trials/journey_escort_grave_v1/capture_normal_roundtrip_v1.gd) and changes only viewport screenshot paths to writable `user://`. The [D: profile](pck_escort_profile_path.txt) contains the original captures; seven are copied into [in-game stills](in_game_stills/). This is **PCK gameplay under the stock Godot runner**, not a named-scene run of the exported EXE.

The [packed gameplay MP4](pck_escort_roundtrip_v1.mp4) contains **369 frames / 6.15 seconds, H.264, 1280×720/60**, verified by [FFprobe](pck_escort_roundtrip_v1.ffprobe.json) and a full FFmpeg decode. Process exit 0 and [stderr](pck_escort_roundtrip_v1.stderr.log) empty. MP4 SHA-256: `1B156D768EC4565E000426AEDEC476D57A05C8EB013A620174A1E02AC1C8FE9C`, **byte-identical** to the source-project [normal Escort round trip](../design/art_trials/journey_escort_grave_v1/normal_roundtrip_v1.mp4). The [seven-still comparison](still_comparison.csv) records SHA-256 equality for every direct viewport PNG, including inspected [forward midpoint](in_game_stills/pck_escort_forward_mid_v1.png), [reverse midpoint](in_game_stills/pck_escort_reverse_mid_v1.png) and [saved Escort return](in_game_stills/pck_escort_return_world_v1.png).

The [packed run log](pck_escort_roundtrip_v1.stdout.log) checks fresh New Game→Town→saved Bamboo→saved Escort, then an isolated **Escort satiety 20→100** evidence fixture. Escort→Grave commits to saved Grave arrival on day 6 at satiety 60; Grave→Escort commits to saved Escort return on day 8 at satiety 20. No battle occurred with seed 4. On both disclosed Journeys the caravan moves `(4,6)→(19,6)→(36,6)` by D and Right while Continue retains focus; Main state hash, persisted save and world RNG cursors remain equal before and after observation. The normal production `EscortGravePaint` child is checked in both directions. The run does not cover unstaged supply, another encounter seed, redacted live travel or visible reroute branches. Fresh-machine portability and EXE-driven Escort gameplay remain unverified.

## Reproduction

The [V4 runner](run_v4_verification.ps1) verifies the two exact release hashes and supports `-Mode PackProbe`, `-Mode Menu`, `-Mode PackedGameplay` or `-Mode All`. Each mode creates a fresh isolated D: profile outside the project, launches Godot or the EXE from an off-project working directory, records stdout/stderr separately and writes movies on D:. The runner refuses to overwrite existing evidence; these three modes were run separately for this record. After packed gameplay, [compare_stills.ps1](compare_stills.ps1) compares its seven native PNGs with the source-project normal captures. To collect a new release record, use a new evidence directory and update the expected pair hashes in the runner before executing it; keep this V4 evidence immutable.
