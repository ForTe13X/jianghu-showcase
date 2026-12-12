# V4 exported EXE scene-launch finding

On 2026-10-04, the exact V4 exported `Jianghu.exe` and `Jianghu.pck` pair was tested from two fresh off-project D: profiles. Both tests used Godot Movie Maker with `--resolution 1280x720 --fixed-fps 60 --write-movie ... --quit-after 420` and targeted the capture scene already included in the V4 PCK, `res://docs/export_windows_v4/capture_pck_escort_roundtrip_v1.tscn`.

| Launch form | Process exit | Capture scene ran? | Native AVI |
| --- | ---: | --- | --- |
| `--scene res://docs/export_windows_v4/capture_pck_escort_roundtrip_v1.tscn` | `-1073741676` | No | None |
| Positional `res://docs/export_windows_v4/capture_pck_escort_roundtrip_v1.tscn` | `-1073741676` | No | None |

The first [stderr](SceneFlag.stderr.log) says `--scene` was specified but this Godot binary was compiled without support for path overrides, and aborts at `main/main.cpp:3958`. The second [stderr](Positional.stderr.log) gives the same reason for a positional scene path and aborts at `main/main.cpp:3981`. Both recommend compiling with `disable_path_overrides=no`. The [scene-flag result](SceneFlag.result.txt) and [positional result](Positional.result.txt) record the exit codes, missing route marker, attempted AVI paths and post-run pair hashes. Their [stdout](SceneFlag.stdout.log) and [stdout](Positional.stdout.log) show engine initialization and a Movie Maker close message, but no route frames or route completion. Neither attempted AVI path exists. All release pair bytes stayed unchanged:

- `Jianghu.exe` SHA-256 `3B2D3F99BD640961AAD1A1A200F0F7233B7DE45B02801CE22D3224DC294D93D1`
- `Jianghu.pck` SHA-256 `332574B32ABEE449EA40473EDF2DF8E1002632369A103D89080E1A5BB2078C83`

The [Godot 4.6 command-line reference](https://docs.godotengine.org/en/4.6/tutorials/editor/command_line_tutorial.html) classifies `--scene` as an extended option: an export template must be compiled with `disable_path_overrides=false` for it to work. This exact release template rejects both CLI scene overrides. A custom template or a separate build with a game-side capture entry point would change the V4 pair; neither was substituted for this test.

The existing [V4 export record](../export_windows_v4/README.md) remains the valid evidence: the EXE menu smoke runs, and stock Godot running the exact V4 PCK completes the Main-host Escort↔Grave route. That PCK gameplay is not EXE-driven gameplay. No EXE-driven Escort↔Grave recording was produced here.

The reproducible [bounded attempt script](run_exe_scene_attempt.ps1) verifies the V4 pair before running, creates separate `APPDATA`, `LOCALAPPDATA`, `TEMP` and work directories on D:, and retains both failures without overwriting prior evidence. Use a fresh D: evidence directory with `-EvidenceDir` for another run; the script exits nonzero when neither launch reaches the saved-return marker.
