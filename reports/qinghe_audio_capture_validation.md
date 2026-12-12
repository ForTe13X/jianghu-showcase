# Qinghe raw audio capture validation

## Scope

This capsule adds an explicit `shot_runner.gd --audio-out <absolute.wav>` option. It taps the
Godot `Master` bus with `AudioEffectRecord` and writes the actual presentation mix, including
`SkeletonPresentationAudio`. Without the option, no recording effect or WAV is created and the
existing PNG path is unchanged. No BattleReport, state, reducer, RNG, combat rule, or gameplay
path is changed.

## Evidence ledger

- Baseline under test: `3d47b96bb96c41ffda409968ba28abc45cf51353`, tree
  `802d613a71c96a5e479ea564fe7c1c63d5d5a3da`; no final commit SHA is claimed.
- Focused `test_shot_runner`: 100/100 tests, 328 assertions, exit 0. Includes absent-option,
  absolute-WAV, relative-path and wrong-extension cases.
- Real timed BattleReport command:
  `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen battle --out C:\\Users\\yp\\AppData\\Local\\Temp\\qinghe_audio_cap_test.png --encounter duel_rival --frames 120 --audio-out C:\\Users\\yp\\AppData\\Local\\Temp\\qinghe_audio_cap_test.wav`
  produced WAV SHA-256 `27DC3B165CCC60F894509B4F36A2CDC0E655F69E6BE3F80DDFB2E9093344F79C`.
  `ffprobe`: PCM s16le, 48 kHz, stereo, 16-bit, 1.034667 s, 198700 bytes. `astats`: peak
  `0.000265 dB`, RMS `-6.996470 dB`, 49664 samples (non-silent).
- Snapshot negative command with `--beat 3 --audio-out ...qinghe_audio_cap_snapshot.wav`
  exited 0 and produced a 0.192 s WAV whose `astats` peak and RMS are both `-inf` (silent).
- Option-absent command (`--screen battle --out ...qinghe_audio_noopt.png --encounter duel_rival
  --frames 20`) exited 0, produced PNG SHA-256
  `B94D168E6F43D1542A95D7D813CBAB569187F51E10C88808AA9CD9C1A8B09766`, and produced no WAV.
- Full GUT: 78 scripts, 2,613/2,613 tests, 31,318 assertions, exit 0; log
  `C:\\Users\\yp\\AppData\\Local\\Temp\\qinghe_audio_cap_full_gut2.log`. No signal 11, FATAL,
  out-of-bounds, parse or script errors were observed (expected negative-test push_errors are harness-expected).
- Two repeated timed invocations produced independent non-empty WAVs and exited 0: `qinghe_audio_repeat1.wav`
  SHA-256 `AA4FFDAE421D7E8D7A5E5EE40A8E5E32ED74A9C2EDB8BB8F747E6B271B81ED63`, and
  `qinghe_audio_repeat2.wav` SHA-256 `BAF2E0CED4245E5062F9436D75242DB871A962253028C3177A1A930CC9FFD4A5`.
  The runner removes its exact Master-bus effect index after each save. The coordinator synchronized both README aggregate counters at 118 and the docs gate is green.
  No video or narration is claimed.

## Boundaries and limitations

Invalid, relative, non-WAV, or unwritable output paths fail closed before claiming a successful capture;
the runner creates a missing parent directory when permitted. The effect is removed after each invocation. Audio capture is presentation-only
engineering evidence; polished presentation and HUMAN_ACCEPTANCE remain `NOT_RUN`.
