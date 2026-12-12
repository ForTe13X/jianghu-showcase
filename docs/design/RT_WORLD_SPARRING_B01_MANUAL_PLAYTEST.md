# B01 closed-stage manual playtest

The two standalone Godot scenes below let a reviewer play the **closed B01 source stage** with ordinary keyboard, mouse, or controller input. They do not enter from Qinghe's world map. Both use preview seed `71011`, Chen Yu against `world_rival`, the authored 3×3 alley with three open stand-to-alley portals, and the live amber `C2` path-cost cues. The baseline and control loadouts are separate content scenarios; their card offers can differ even at the same seed.

| Build | Scene | Source template |
|---|---|---|
| Baseline | `res://labs/combat_rt_lab/demo/rt_b01_source_stage_baseline_manual_playtest.tscn` | Chen Yu's four baseline skills, two cards each |
| Control | `res://labs/combat_rt_lab/demo/rt_b01_source_stage_control_manual_playtest.tscn` | Chen Yu's four control skills, two cards each |

Each scene inherits `battle_lab.tscn` and loads `rt_b01_qinghe_source_stage_v1` through `RtBattleSession`. Both start from the static source templates: Chen Yu **120/120 HP, 60/60 Qi**, rival **135/135 HP, 50/50 Qi**. There is no current-world wound, Beiming equipment projection, saved attempt, reward, or world settlement. The 23–39 tick action timings and 40/35 poise are provisional feel/balance values. This stage has a `defeat` objective; the west exit does **not** surrender. The UI Exit button simply closes this detached run and charges no spar loss cost. Do not treat exit behavior as approval of the eventual live surrender policy.

## Launch from an E: project copy

Copy the current `godot/` project to `E:\Jianghu\validation\b01_manual_playtest_entry_20261011\project\godot`, excluding `.godot/`, then import it with Godot 4.6.2. The validation copy at that path has the two scenes and the native cost cue. In PowerShell, after setting these paths:

```powershell
$godotExe = 'C:\Users\Administrator\AppData\Local\Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64_console.exe'
$sessionRoot = 'E:\Jianghu\validation\b01_manual_playtest_entry_20261011'
$playtestProject = Join-Path $sessionRoot 'project\godot'
$env:APPDATA = Join-Path $sessionRoot 'appdata\Roaming'
$env:LOCALAPPDATA = Join-Path $sessionRoot 'appdata\Local'
$env:TEMP = Join-Path $sessionRoot 'temp'
$env:TMP = $env:TEMP
New-Item -ItemType Directory -Force -Path $env:APPDATA,$env:LOCALAPPDATA,$env:TEMP | Out-Null
& $godotExe --headless --path $playtestProject --import --quit
& $godotExe --path $playtestProject --windowed --resolution 1280x720 'res://labs/combat_rt_lab/demo/rt_b01_source_stage_baseline_manual_playtest.tscn'
& $godotExe --path $playtestProject --windowed --resolution 1280x720 'res://labs/combat_rt_lab/demo/rt_b01_source_stage_control_manual_playtest.tscn'
```

Run one scene at a time. At Draft, pick up to three offered cards in order and confirm. In Action, use **WASD/arrows** to step, **J** for basic attack, hold **K** to guard, **L** to play the prepared card, **U** to discard, **Q/E** to select a target, **M** to cycle manual/assist/auto, **Space** to pause, and the on-screen **Help** for the current UI. A controller is enabled: left stick/D-pad moves, **A** attacks, **LT** guards, **X** plays, **Y** discards, **R3** cycles control, **Start** pauses, and **Back** toggles UI focus. Keep the player in **manual** for the requested feel review; note if you also try assist or auto.

At the project's 640×360 logical size, each bottom Action slot now splits its complete staged label across two lines: the skill name on top, then `（试招）`, Qi cost, and short range below. Open **牌 / Cards** to read the unbroken prepared name and Qi cost in a larger panel. Both views were checked at 640×360; include readability and the cost of switching views in playtest feedback.

Judge timing first in the normal scene launch above. For Godot-native recording of a **human-played** evidence pass, create an E: evidence directory and run the chosen scene with Movie Maker at the RT ruleset's 60 Hz tick rate. Play in the visible Godot window, then use Exit after the round to close the recording. For example:

```powershell
$movieDir = 'E:\Jianghu\evidence\b01_closed_stage_manual_playtest_20261011'
New-Item -ItemType Directory -Force -Path $movieDir | Out-Null
& $godotExe --path $playtestProject --windowed --resolution 1280x720 --rendering-method gl_compatibility --fixed-fps 60 --write-movie (Join-Path $movieDir 'baseline_native.avi') 'res://labs/combat_rt_lab/demo/rt_b01_source_stage_baseline_manual_playtest.tscn'
```

Movie Maker records the in-game framebuffer and audio; its fixed frame pacing may feel different from normal play. Report the build, device, input mode, duration, perceived action pace, card readability, poise pressure, any missed/unclear response, and whether the full-resource duel finished. A narrated deliverable can add subtitles and Edge TTS **after** preserving the raw native movie and source revision. Source-stage loading, synthetic input, and a scripted duel remain separate evidence from this human playtest.
