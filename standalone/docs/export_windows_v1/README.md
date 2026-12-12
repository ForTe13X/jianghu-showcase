# Windows release export evidence

Checked 2026-10-03 in the standalone copy at
`D:/Documents/Dev/jianghu-standalone-20260924`. The original Jianghu checkout
was not used as a runtime input.

## Rebuild and launch

Run `./Export-Windows.ps1` in PowerShell from the project root. It requires the
Godot 4.6.2 stable console editor and its matching Windows x86_64 release
template. The script accepts `-Godot <path>` if the editor is elsewhere. Keep
`build/windows/Jianghu.exe` and `build/windows/Jianghu.pck` together; launching
the EXE does not need Python, ffmpeg, PixelLab, Aseprite, or an MCP server.
The project copy and Godot MCP Pro are development inputs, not external files
read by this exported run.

The checked host already had Godot
`4.6.2.stable.official.71f334935` and the matching template at
`%APPDATA%/Godot/export_templates/4.6.2.stable/windows_release_x86_64.exe`.
The template SHA-256 is
`3B2D3F99BD640961AAD1A1A200F0F7233B7DE45B02801CE22D3224DC294D93D1`.
No template download or installation was needed for this pass. The preset is
`Windows Desktop` in `export_presets.cfg`; it includes runtime JSON files and
excludes evidence, tests, build output, and the unused GUT test add-on.

| Final artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `build/windows/Jianghu.exe` | 104,653,312 | `3B2D3F99BD640961AAD1A1A200F0F7233B7DE45B02801CE22D3224DC294D93D1` |
| `build/windows/Jianghu.pck` | 491,903,308 | `5DF4E7E2547843161CE421063CBC8EC16AFD52DDF47A5AEB0609BC15EDE0A145` |

`build/windows/export.log` is the final export log: Godot returned exit 0 and
it contains no `ERROR:` or `SCRIPT ERROR` lines. Only the EXE and PCK form the
release pair. A stale `Jianghu.pck2829002.tmp` file left by an earlier attempt
may be present in this local build directory; it is not used by the game.

## Packed resource checks

Godot normally exports imported PNG texture data, not the raw source PNG bytes.
The two optional, pinned visual admissions in this project also inspect raw PNG,
`PROVENANCE.md`, and original `.png.import` bytes. The scoped export plugin in
`addons/jianghu_raw_receipts/` packs 17 source files (92,674 bytes) and 15
original import sidecars (15,368 bytes). The sidecars live under
`res://runtime_receipts/source_imports/` inside the PCK, so Godot can retain
its generated runtime `.import` entries at their normal paths. The two manifest
readers use those preserved sidecars for their existing byte and SHA-256 checks.

`pack_probe.gd` run with `--main-pack Jianghu.pck` from a copied pre-Journey release pair
outside the project exited 0 after the menu layout update. Its [earlier log](pack_probe_v2.log) records enumerable tile JSON,
a loaded Bamboo road texture, a Temple scene instance, and successful pinned
Teahouse room and Battle visual admissions. The same probe against the source
project also exited 0 ([source log](source_probe.log)). The road detail now
loads Godot's imported texture in an export and retains raw-image fallback for
source authoring.

## Executable smoke

The pre-Journey EXE+PCK pair was copied to `%TEMP%` and launched there with
`--write-movie` and `--quit-after 120`. It exited 0 and recorded 120 frames at
1280 x 720 and 60 FPS ([engine log](export_menu_v2b_stdout.log)). The final
[MP4](export_menu_v2.mp4) is H.264, 2.0 seconds, SHA-256
`2BF23615A75C35F17A3D487BA696E1F0C79358F08EB936B7454AF75202661353`.
The inspected [frame capture](export_menu_v2.png), SHA-256
`80480E5F1B9C97029114B2EBC1EAE1E204FEBEC4DAD1C04FDEC5CC67ACD6FD11`,
shows the normal menu's full Chinese information copy within the left column
and its actions in the right column. The old `export_menu_smoke.*` pair is kept
as the pre-layout baseline. The final runtime stdout/stderr logs contain no
`ERROR:` or `SCRIPT ERROR` lines.

The two-second menu recording does not exercise gameplay interaction. The
separate exported-gameplay capture below does. Together, these checks establish
a runnable Windows x86_64 build on this host, access to the named packed
resources, and rendered menu and Town frames. They do not verify the export on
a fresh Windows machine. The broad `all_resources` preset now produces a
492 MB PCK after the later Journey and trial evidence imports; asset size
reduction and redistribution review are separate work.

## Exported New Game and West Gate interaction

The same pre-Journey SHA-256-checked EXE/PCK release pair was copied together to
`%LOCALAPPDATA%/Temp/jianghu_export_gameplay_v1/`. The
[version-pinned target-window recorder](record_exported_gameplay_hwnd_pre_journey_v3.ps1) launched that EXE
with Godot Movie Maker at 1280 x 720, 60 FPS, for 600 frames. It used a fresh
`APPDATA` profile and sent `Enter`, `D` three times, `A` five times, and `E`
only to the verified Jianghu process window handle with Win32 `PostMessage`.
The process title was `Jianghu · Standalone Reimplementation`; every targeted
key-down and key-up message returned `True`. `SetForegroundWindow` returned
`False`, so the claim rests on the engine-rendered frames and the targeted
message receipt, not foreground desktop input. The exported EXE exited 0.

The exact capture command was:

```powershell
& 'D:\Documents\Dev\jianghu-standalone-20260924\docs\export_windows_v1\record_exported_gameplay_hwnd_pre_journey_v3.ps1' -Exe 'C:\Users\Administrator\AppData\Local\Temp\jianghu_export_gameplay_v1\Jianghu.exe' -ProfileDir 'C:\Users\Administrator\AppData\Local\Temp\jianghu_export_gameplay_v1\profile_roaming_v4' -OutputDir 'D:\Documents\Dev\jianghu-standalone-20260924\docs\export_windows_v1' -Stem 'export_gameplay_fresh_menu_west_gate_v3' -StartDelayMs 3500
```

The recorder reported PID `46812`, HWND `12389336`, title
`Jianghu · Standalone Reimplementation`, `FOCUS_SET=False`, and
`TARGET_EVENTS=Enter:True/True,D1:True/True,D2:True/True,D3:True/True,A1:True/True,A2:True/True,A3:True/True,A4:True/True,A5:True/True,E:True/True`.
It reported `EXIT=0` and the AVI path below.

The [Godot Movie Maker log](export_gameplay_fresh_menu_west_gate_v3_stdout.log)
reports 600 frames over 10 seconds; its
[stderr](export_gameplay_fresh_menu_west_gate_v3_stderr.log) contains a low disk
space warning (9.01 GiB available), and no `ERROR:` or `SCRIPT ERROR` line.
The source [AVI](export_gameplay_fresh_menu_west_gate_v3.avi) is 70,078,484
bytes, SHA-256
`2A355A77467D72C29E7EB34EFC852F562DC9AC2D5FEF4D5916174858D617D11C`.
The first eight seconds were transcoded from the project root with:

```powershell
& 'C:\Users\Administrator\AppData\Local\Programs\Jellyfin-FFmpeg\ffmpeg.exe' -hide_banner -loglevel error -i 'docs/export_windows_v1/export_gameplay_fresh_menu_west_gate_v3.avi' -t 8 -c:v libx264 -preset slow -crf 17 -pix_fmt yuv420p -movflags +faststart -an -y 'docs/export_windows_v1/export_gameplay_fresh_menu_west_gate_v3.mp4'
```

The [H.264 MP4](export_gameplay_fresh_menu_west_gate_v3.mp4) is 1280 x 720,
60 FPS, 480 frames, 615,030 bytes, SHA-256
`5F3AD1E0AE87159E4E13BC9FBF63822C9E582D38CB3680E8459D0EDF34C7A5DC`.

These inspected PNGs were decoded from that MP4, not captured from the desktop:

| MP4 time | Evidence | SHA-256 |
| --- | --- | --- |
| 0.5 s | [Fresh New Game menu](export_gameplay_v3_menu.png) | `4A3071064CC596BFFDF12AC24336E675E5E286EA668A44C277C56B1F7A2602AF` |
| 3.2 s | [Town street after New Game](export_gameplay_v3_town.png) | `3B7A0C0CA127092A2676F5353B62E71326FB41955A11945DA0AF0107D2F7F2EB` |
| 6.2 s | [West Gate detail after E](export_gameplay_v3_west_gate_detail.png) | `D597208F4821EC37E2ED9576BAF9D88ED8447164DCCBCB7A1A597967801D7AC5` |

The 3.2-second Town frame is the first listed still that establishes progress
beyond the menu. The later panel offers `组建车队前往竹林道` (organize a caravan to
Bamboo Road). This run opens the interaction; it does not confirm travel to
Bamboo Road or show a battle. Its isolated save is under
`%LOCALAPPDATA%/Temp/jianghu_export_gameplay_v1/profile_roaming_v4/Godot/app_userdata/Jianghu · Standalone Reimplementation/saves/save.json`,
SHA-256 `2BEA2EE2FC893EC3C47EE77994DDC2148F60DCF2C9155C63DE65EBC1E3A1A74C`.
The preexisting user-profile `save.json` and `save.1.json` retained their
before-run SHA-256 values
`DBC11CE7CC28CA357D51E5316CFF8D7CC53858B98C86D3E26F88E2BA05EFD55B`
and `4C575AA87B2AAD80D1446BB2BF5212A7904859E3F23D0AE62F2F791D5C6D30BE`.

An earlier attempted `--scene` override was rejected by the stock release
template ([diagnostic log](export_scene_override_rejected.log)). The successful
capture therefore used the production menu and normal New Game path, not a
scripted capture scene. An initial desktop-focus attempt targeted an unrelated
foreground application; its images and recording were removed from this
project's evidence folder. No desktop image is used as evidence here.

Godot's [export guide](https://docs.godotengine.org/en/4.6/tutorials/export/exporting_projects.html)
describes templates, presets, and non-resource includes. Its
[EditorExportPlugin reference](https://docs.godotengine.org/en/4.6/classes/class_editorexportplugin.html)
documents the scoped `add_file` hook used for the raw receipts.

## Current rebuilt pair after Bamboo↔Escort Journey admission

The normal Journey art integration changed the PCK, so `./Export-Windows.ps1`
rebuilt the current pair shown in the table above. The EXE template hash is
unchanged; the current PCK hash is
`5DF4E7E2547843161CE421063CBC8EC16AFD52DDF47A5AEB0609BC15EDE0A145`.
The rebuild exited 0 and its current `build/windows/export.log` has no `ERROR:`
or `SCRIPT ERROR`. The earlier menu, pack probe and V3 gameplay evidence above
belong to the pre-Journey PCK; the version-pinned V3 recorder remains beside
the [current hash-pinned recorder](record_exported_gameplay_hwnd.ps1).

The current recorder launched `build/windows/Jianghu.exe` with its adjacent
current PCK and isolated `%LOCALAPPDATA%/Temp/jianghu_export_gameplay_current_v4/profile_roaming`
APPDATA. The exact command from the project root was:

```powershell
& 'docs/export_windows_v1/record_exported_gameplay_hwnd.ps1' -Exe 'build/windows/Jianghu.exe' -ProfileDir 'C:\Users\Administrator\AppData\Local\Temp\jianghu_export_gameplay_current_v4\profile_roaming' -OutputDir 'docs/export_windows_v1' -Stem 'export_gameplay_current_journey_v4' -StartDelayMs 3500
```

The checked Jianghu HWND accepted targeted `Enter,D×3,A×5,E` down/up
messages; `SetForegroundWindow` returned False and no desktop capture was
used. The release process exited 0. Godot Movie Maker's
[stdout](export_gameplay_current_journey_v4_stdout.log) records 600 frames at
1280×720/60 FPS, and its [stderr](export_gameplay_current_journey_v4_stderr.log)
is empty. The first eight seconds of the engine AVI were encoded as the
[current-build H.264 MP4](export_gameplay_current_journey_v4.mp4), 480 frames,
SHA-256 `FD8A3B0AF70C4A634368BAAF0F1B48046F94E5C702CE368A67E98CECF0F55A71`.
Inspected decoded [Town](export_gameplay_v4_town.png) and
[West Gate E panel](export_gameplay_v4_west_gate_detail.png) frames have
SHA-256 `30392DB975C03B5853D806BCA39B70C99266E506D53C081F0557B08780A0CAEF`
and `D597208F4821EC37E2ED9576BAF9D88ED8447164DCCBCB7A1A597967801D7AC5`.

This current export check establishes New Game→Town and the West Gate
interaction on this host. It does not show travel to the new Journey panel;
the [normal Main-host Journey capture](../design/art_trials/journey_bamboo_escort_v1/normal_roundtrip_v1.mp4)
tests that source-project production scene. The [current PCK probe](current_pack_probe.log)
separately exits 0 with enumerable JSON, pinned Battle/Teahouse assets, Bamboo
and Temple scenes, and the loaded 608×208 Bamboo↔Escort panel and Journey
scene. A fresh Windows host remains unverified.

A later [exported Qinghe→Bamboo route capture](../export_windows_v2/README.md)
extends this exact rebuilt pair through Journey and World; its scope does not
include the separate Bamboo↔Escort panel.
