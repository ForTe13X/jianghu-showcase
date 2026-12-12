# Rebuilt Windows export: Qinghe to Bamboo Road

Checked 2026-10-03 in the standalone project copy. This records the normal
exported EXE route from a fresh New Game through Qinghe Town, its West Gate,
the Qinghe→Bamboo Journey midpoint, and the Bamboo Road World map. The
[15-second H.264 gameplay MP4](export_bamboo_arrival_v1.mp4) is decoded from
Godot Movie Maker frames, with no desktop footage.

## Release pair and capture method

The current `build/windows/Jianghu.exe` and its adjacent `Jianghu.pck` were
hash checked by the [version-pinned recorder](record_exported_bamboo_route_hwnd.ps1)
before each launch:

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| `build/windows/Jianghu.exe` | 104,653,312 | `3B2D3F99BD640961AAD1A1A200F0F7233B7DE45B02801CE22D3224DC294D93D1` |
| `build/windows/Jianghu.pck` | 491,903,308 | `5DF4E7E2547843161CE421063CBC8EC16AFD52DDF47A5AEB0609BC15EDE0A145` |

The recorder launches the EXE with `--write-movie`, `--fixed-fps 60`,
`--quit-after 1200`, and an empty isolated `APPDATA` directory. Before every
key message it checks that the HWND remains the main window of the launched
PID, with the Jianghu title or Godot's MovieWriter-prefixed Jianghu title.
It sends only Win32 `PostMessage` key down/up events to that HWND. A missing
window, changed owner, false delivery return, nonempty profile, or changed
release hash stops the run. It does not send global keyboard input or capture
the desktop.

The first run stopped after confirming the West Gate detail and visually
established the Journey screen. Its [input receipt](export_bamboo_journey_v3_input_receipt.log)
records `Enter,D×3,A×5,E,ConfirmWestGate`, all key down/up returns `True`,
PID `45000`, HWND `2297258`, and exit 0. The
[20-second engine AVI](export_bamboo_journey_v3.avi) has 1,200 frames at
1280×720/60 FPS, SHA-256
`803964BE6FEB4F05159E908FA68613C624D75CA6196D52B82A8B1D678EE0AF64`.
Its isolated save remained at `tile.qinghe.town`, day 0, battles 0, with an
empty world RNG cursor table; save SHA-256
`D43DCEF8B0A6FA6D42D7A0A76B775652784E4A613A221CFF01B0B2739277CD83`.

The second run used a separate fresh profile and added one `ContinueJourney`
Enter after a 2.5-second Journey hold. From the project root, the exact
capture command was:

```powershell
& 'D:\Documents\Dev\jianghu-standalone-20260924\docs\export_windows_v2\record_exported_bamboo_route_hwnd.ps1' -Exe 'D:\Documents\Dev\jianghu-standalone-20260924\build\windows\Jianghu.exe' -ProfileDir 'C:\Users\Administrator\AppData\Local\Temp\jianghu_export_gameplay_v2\profile_bamboo_arrival_v1' -OutputDir 'D:\Documents\Dev\jianghu-standalone-20260924\docs\export_windows_v2' -Stem 'export_bamboo_arrival_v1' -StartDelayMs 3500 -DetailHoldMs 1500 -JourneyHoldMs 2500 -ContinueTravel | Tee-Object -FilePath 'D:\Documents\Dev\jianghu-standalone-20260924\docs\export_windows_v2\export_bamboo_arrival_v1_input_receipt.log'
```

The [target-HWND receipt](export_bamboo_arrival_v1_input_receipt.log) records
PID `43484`, HWND `72354692`, all down/up returns `True`,
`ConfirmWestGate@7962ms`, `ContinueJourney@10643ms`, and process exit 0.
Those offsets are relative to acquiring the verified window. The
[Movie Maker stdout](export_bamboo_arrival_v1_stdout.log) records 1,200 frames
over 20 seconds; [stderr](export_bamboo_arrival_v1_stderr.log) is empty, and
the [Godot log](export_bamboo_arrival_v1_godot.log) has no `ERROR:` or
`SCRIPT ERROR`. Its
[source AVI](export_bamboo_arrival_v1.avi) is 182,454,906 bytes, SHA-256
`C9B690A2B248AA9C8331DE76110FF67A03ECC254D32F1F95D58C85FA713963FA`.

The first 15 seconds were encoded from the project root with:

```powershell
& 'C:\Users\Administrator\AppData\Local\Programs\Jellyfin-FFmpeg\ffmpeg.exe' -hide_banner -loglevel error -i 'docs/export_windows_v2/export_bamboo_arrival_v1.avi' -t 15 -c:v libx264 -preset slow -crf 17 -pix_fmt yuv420p -movflags +faststart -an -y 'docs/export_windows_v2/export_bamboo_arrival_v1.mp4'
```

The [MP4](export_bamboo_arrival_v1.mp4) is H.264, 1280×720, 60 FPS,
900 frames / 15.000 seconds, 1,505,455 bytes, SHA-256
`3295C15259157894E9FBA6172A4337888B47B5E464C7F5BCFF8E23981929F79F`.
These full-resolution stills were decoded from that MP4 and inspected:

| MP4 time | Scene | SHA-256 |
| --- | --- | --- |
| 0.5 s | [Fresh New Game menu](export_bamboo_arrival_v1_menu.png) | `4A3071064CC596BFFDF12AC24336E675E5E286EA668A44C277C56B1F7A2602AF` |
| 3.5 s | [Qinghe Town](export_bamboo_arrival_v1_town.png) | `59A87FBC7B031B5B255880B208E52348229C0BDC85029E5D8FBBF613455789B3` |
| 6.5 s | [West Gate action detail](export_bamboo_arrival_v1_west_gate.png) | `FA80014273CDFACAF4161899667DFEF62EBAD7065A6169AD2901A56332A21067` |
| 9.0 s | [Qinghe→Bamboo Journey midpoint](export_bamboo_arrival_v1_journey.png) | `134D6F08BC0C3BED9B71888E6F48E9F7D400B02630342AF546FEDCCD3D668728` |
| 12.0 s | [World map after travel](export_bamboo_arrival_v1_world.png) | `B42EC1B45B432DC9C2D7F9B16009DFC7E302D941925FD1DFBBC3D655E4293125` |

The second isolated save at
`%LOCALAPPDATA%/Temp/jianghu_export_gameplay_v2/profile_bamboo_arrival_v1/Godot/app_userdata/Jianghu · Standalone Reimplementation/saves/save.json`
has SHA-256
`7D74B40147183FCEAB584B3105360A7749567CE5C6840ED669DC4DDA913D22B9`.
It records `state.player_tile=tile.qinghe.bamboo_road`, `current_day=2`,
`battles_fought=0`, and world RNG cursor `2687791037394634811` after the
travel commit. The two runs used different fresh New Game seeds, so their
state hashes are not a before/after pair. The regular user-profile
`save.json` and `save.1.json` retained their before-run SHA-256 values
`DBC11CE7CC28CA357D51E5316CFF8D7CC53858B98C86D3E26F88E2BA05EFD55B`
and `4C575AA87B2AAD80D1446BB2BF5212A7904859E3F23D0AE62F2F791D5C6D30BE`.

This verifies the exported Qinghe Town→Bamboo Road route on this Windows host.
It does not exercise the separate Bamboo↔Escort Journey art, show an encounter,
or validate the release on a fresh Windows machine. Two earlier attempts
stopped before input because Godot Movie Writer changes the window title while
recording; their incomplete files were moved to isolated temp quarantine and
are not evidence.
