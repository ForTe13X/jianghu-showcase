# Windows export V3: two Journey paint layers

Checked 2026-10-04 from the standalone project copy. The current Windows release pair includes the normal Temple↔Blackwind and Temple↔Stone Buddha Cliff Journey paint PackedScenes and the shared WASD/arrow observation fix. The prior [V2 exported Qinghe→Bamboo gameplay](../export_windows_v2/README.md) belongs to an older PCK. All visual capture here uses Godot Movie Maker or direct viewport PNGs; no desktop capture was used.

## Release pair and pack check

[`Export-Windows.ps1`](../../Export-Windows.ps1) rebuilt the pair with Godot 4.6.2 and matching Windows templates. The [export run](export_run.log) exited 0; the generated `build/windows/export.log` had zero `ERROR:`, `SCRIPT ERROR:`, failed-resource or load-error lines. These final files are in `build/windows/`:

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| `Jianghu.exe` | 104,653,312 | `3B2D3F99BD640961AAD1A1A200F0F7233B7DE45B02801CE22D3224DC294D93D1` |
| `Jianghu.pck` | 576,801,724 | `991C6770FC11AC10DF076AA2FBE59FACCC9A10805A7FE114D3F722D7FFF6E659` |

From a separate temporary working directory, stock Godot 4.6.2 loaded that exact PCK with `--headless --main-pack <absolute PCK> -s res://docs/export_windows_v3/pack_probe_journey.gd`. The [probe](pack_probe_journey.gd) exited 0 and its [log](pack_probe_journey.log) reports `PACK_PROBE_JOURNEY_PASS`: both 608×208 textures and the normal Journey PackedScene with `TempleBlackwindPaint` and `TempleCliffPaint` were available from the pack. This is a packed-resource check, not a visual game run.

## Exported EXE boot

The final EXE/PCK pair launched with a fresh isolated `APPDATA` profile and `--write-movie --fixed-fps 60 --quit-after 120`. `Start-Process -Wait` returned exit 0 and [stderr](export_menu_v3.stderr.log) is empty. Its [Godot Movie Maker log](export_menu_v3.stdout.log) records 120 frames / 2 seconds at 1280×720/60. The [H.264 MP4](export_menu_v3.mp4) decoded fully; SHA-256 `28F523CD3EDD7F827DE6B9057A42ADEF8DC749833766513B7E7594515A39324A`. The inspected [one-second in-game frame](export_menu_v3.png) shows the corrected normal menu, SHA-256 `40A0037CB3EDE2EF4EAF9A2473716596CAB13CB5FEA3334B0B965CD6BFB33847`.

## Packed Journey gameplay

The exported EXE is compiled without command-line path overrides, so it cannot launch a named evidence scene. The failed direct attempt is retained in `export_cliff_roundtrip_v1.stdout.log` and `.stderr.log` and is **not** gameplay evidence. To exercise the final PCK, stock Godot 4.6.2 loaded that pack from outside the project and ran the included [PCK capture scene](capture_pck_cliff_roundtrip_v1.tscn). Its driver inherits the normal [Cliff Main route](../design/art_trials/journey_temple_cliff_v1/capture_normal_roundtrip_v1.gd) and writes screenshots into an isolated writable `user://` profile. The first packed attempt used the source driver's read-only `res://` screenshot path and stopped; the final driver corrects that evidence output only.

The final [packed-PCK H.264 gameplay MP4](pck_cliff_roundtrip_v1.mp4) records **399 frames / 6.65 seconds, 1280×720/60**. The runner exited 0 and FFmpeg decoded the full video. Its SHA-256 `7C40DA916FE32B0FDBE73D01BC39E9D0A8C3656CC12E6B5960BA3D9C7E9DDF21` is **byte-identical** to the source-project normal [Cliff round trip](../design/art_trials/journey_temple_cliff_v1/normal_roundtrip_v1.mp4). All eight direct viewport stills copied from the isolated profile are pixel-identical to their source-project counterparts, including [forward midpoint](in_game_stills/pck_cliff_forward_mid_v1.png), [Liuxi Town arrival](in_game_stills/pck_cliff_cliff_town_v1.png), [reverse midpoint](in_game_stills/pck_cliff_reverse_mid_v1.png) and [Temple return](in_game_stills/pck_cliff_return_world_v1.png).

The [packed run log](pck_cliff_roundtrip_v1.stdout.log) checks fresh New Game→Town→Bamboo→Temple, an isolated **Temple satiety 40→100** fixture, disclosed forward/reverse painted routes, D and Right while Continue retains focus, state/save/world-RNG stability during observation, saved Liuxi Town arrival on day 5 at satiety 60, and saved Temple return on day 6 at satiety 40. No battle occurred for this seed. Its [stderr](pck_cliff_roundtrip_v1.stderr.log) contains only Godot MovieWriter's warning that 5.82 GiB of disk remained; the recording completed and decoded. This is PCK gameplay under the stock Godot runner, **not** a named-scene run of the exported EXE. Fresh-machine portability and an EXE-driven Temple route remain unverified.

The final source-project full [GUT regression](../design/full_gut_20261003_journey_two_routes.log) passed **3,184/3,184 tests and 100,200 assertions across 107 scripts**, exit 0 (SHA-256 `014C7FD082425F6609FFAFE7D0898BDCE41B924EF4D5008751E48DCE52787E53`). That run followed both normal Journey layers and the input fix; it precedes only this evidence-only PCK driver.
