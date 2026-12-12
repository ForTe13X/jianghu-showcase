# Qinghe real-Main audio capture validation

## Scope and contract

`godot/labs/skeleton_lab/presentation_capture_runner.gd` is a separate opt-in SceneTree harness.
It starts recording the actual `Master` bus before adding the real
`res://labs/skeleton_lab/main.tscn`, runs for an explicit bounded frame count, optionally writes an
absolute ready marker, then saves WAV and removes the exact bus effect. External keyboard/mouse
automation must drive the visible Main UI; this harness does not call gameplay methods, inject state,
override a seed, resolve BattleSim, or alter the normal Main launch.

## Evidence ledger

- Exact baseline: `b003bc403b344b3c878906a379954d6c501ee81f`, tree
  `79cf160ce58bdffb76c78d871a692ba36f834de3`; no final commit SHA is claimed.
- Focused harness tests: 5/5, 26 assertions, exit 0. The parser accepts a bounded 1..36000
  frame range and `--help` exits cleanly without starting recording.
- Full GUT: 79 scripts, 2,618/2,618 tests, 31,344 assertions, exit 0; log
  `C:\\Users\\yp\\AppData\\Local\\Temp\\qinghe_main_audio_full_gut_correction.log`.
- Real Main menu smoke command (isolated `GODOT_USER_DATA_DIR=C:\\Users\\yp\\AppData\\Local\\Temp\\qinghe_main_audio_home_1`):
  `godot --path godot -s res://labs/skeleton_lab/presentation_capture_runner.gd -- --audio-out C:\\Users\\yp\\AppData\\Local\\Temp\\qinghe_main_audio_main.wav --frames 120 --ready-file C:\\Users\\yp\\AppData\\Local\\Temp\\qinghe_main_audio_ready.txt`
  exited 0 and wrote WAV SHA-256
  `74C821C97DA6E1BCF7038DE3E14319BF3D95C81DE7FA4435C356296C2EDF2B64`.
  `ffprobe`: PCM s16le, 48 kHz, stereo, 16-bit, 2.272 s, 436268 bytes. `astats`: peak/RMS
  `-inf`, 109056 samples; this is intentionally silent: it proves real-Main launch, recording,
  save and WAV format, while non-silent full-flow audio remains for the presentation task to observe.
- Optionless invocation prints usage and exits 2; `--help` prints usage and exits 0 without WAV.
  Repeated invocation with the same isolated user
  directory exited 0 and produced a second WAV; no tracked files changed. The three pre-existing
  unrelated untracked residues remain untouched. The tracked handoff includes
  `presentation_capture_runner.gd.uid` and `test_presentation_capture_runner.gd.uid`.
- Static/import/status/diff gates are green after coordinator synchronization of both README
  aggregate-report counters at 119. Full-log scan found only expected test names
  containing `out_of_bounds`; no signal 11, FATAL, parse error or script error.

## Limitations

This proves the real Main launch and raw Master-bus capture path, not the full externally-driven
New Game → Town → rival → BattleReport → save/reload flow. No video, narration, subtitles, polished
presentation package or HUMAN_ACCEPTANCE is claimed.
