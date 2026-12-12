# Detached terminal projectile drain — rendered evidence

This short capture exercises a **synthetic two-actor variant of the C01 content scenario**. It starts after the rival is down and a projectile has already been released. The live `RtBattleSession._physics_process` callback advances the terminal state through `RtBattleStep`; the capture script observes the resulting states and holds each rendered stage long enough to see it. Godot supplies every frame through its in-game `ViewportTexture`.

| Visible stage | RT state tick | Projectiles | Hero HP | First result |
|---|---:|---:|---:|---|
| [Archived First terminal](../../ARCHIVED_GENERATED_MEDIA.md#media-06d0e4987b186cec) | 6 | 1 | 77 | `player_win` |
| [Archived Still in flight](../../ARCHIVED_GENERATED_MEDIA.md#media-bccab87527e07f80) | 7 | 1 | 77 | `player_win` |
| [Archived Impact drained](../../ARCHIVED_GENERATED_MEDIA.md#media-c51e1c2e64182ebd) | 8 | 0 | 0, downed at tick 7 | `player_win` |

The [Archived narrated video](../../ARCHIVED_GENERATED_MEDIA.md#media-8514e19189c72998) uses slowed playback of 135 consecutive Godot viewport frames so the two RT steps are readable. [Archived Edge TTS audio](../../ARCHIVED_GENERATED_MEDIA.md#media-440f7adcdc85bd7d), [subtitles](terminal_projectile_drain_subtitles.srt), [burned subtitle styling](terminal_projectile_drain_burned_subtitles.ass), [Archived opening subtitle QA](../../ARCHIVED_GENERATED_MEDIA.md#media-e371aaba840d0f5f), [Archived impact subtitle QA](../../ARCHIVED_GENERATED_MEDIA.md#media-d24cb2176f277143), the [source and media manifest](evidence_manifest.json), and the [capture report](../../../godot/reports/next_stage/b05_terminal_projectile_20261009/capture_report.json) make the trace inspectable.

**PASS:** Godot 4.6.2 with the GL Compatibility renderer exited 0, recorded 135 frames at 1280×720, and observed session physics callbacks at state ticks 7 and 8. The board projected the projectile at both pending stages and none after contact. The capture report has no errors and hashes the scene, capture script, session, battle step and three keyframes. Edge TTS and ffmpeg produced a 38.84-second H.264/AAC video at 1280×720 and 30 fps; a full decode passed. The two extracted subtitle QA frames were visually inspected. The [Godot log](../../../godot/reports/next_stage/b05_terminal_projectile_20261009/godot_capture.log) and [media build log](build_walkthrough.log) record command results.

## Reproduction and limits

The scene is [capture.tscn](../../../godot/reports/next_stage/b05_terminal_projectile_20261009/capture.tscn). Run from the repository root after other Godot processes finish:

```powershell
& 'C:\Users\Administrator\AppData\Local\Programs\Godot\4.6.2\Godot_v4.6.2-stable_win64_console.exe' --path godot --scene res://reports/next_stage/b05_terminal_projectile_20261009/capture.tscn
python reports/next_stage/b05_terminal_projectile_20261009/build_walkthrough.py
```

The scripted state is C01-backed and the released projectile is placed in its starting state. The clip shows a rendered engine-session drain, not a source-authored Qinghe fight or human-input playtest. No world entry, user save, settlement or reward runs. The first result follows the existing RT first-terminal rule even when the later projectile downs the hero; this evidence does not make a policy decision about production sparring settlement.
