# Qinghe Main presentation audio stop-sentinel validation

## Scope

This capsule adds only an external stop sentinel to the real-Main `presentation_capture_runner.gd`.
The harness starts `main.tscn` unchanged, records the Master bus, waits for a ready marker, polls
`--stop-file`, and finalizes the WAV early when that exact file appears. It never deletes the sentinel,
calls gameplay methods, injects state/seed, resolves BattleSim, or changes normal Main launch.

## Evidence

- Exact baseline: `e45fd19d0eb1c20d89f5df1b04476dcb12c12a1c`, tree
  `54f0f39898c3067dc2de0a92da98460fac8608d4`; no final commit SHA claimed.
- Focused harness: 7/7 tests, 34 assertions, exit 0.
- Full GUT: 79 scripts, 2,620/2,620 tests, 31,352 assertions, exit 0; log
  `C:\\Users\\yp\\AppData\\Local\\Temp\\qinghe_main_presentation_audio_full_gut.log`.
- Live early-stop run 1: external process created `C:\\Users\\yp\\AppData\\Local\\Temp\\qinghe_main_presentation_audio_stop_1\\stop`
  after ready; exit 0 at frame 10 (bound was 36000). WAV `main_stop.wav`: PCM s16le, 48 kHz,
  stereo, 16-bit, 0.693333 s, 133164 bytes, SHA-256
  `2B4E24CBD9A5EC36BCD6B93C1262C35C0C18CDAAF3A417810A7A148AF0F70119`.
- Live early-stop run 2 in a distinct clean directory: exit 0 at frame 6. WAV: PCM s16le,
  48 kHz, stereo, 16-bit, 0.672000 s, 129068 bytes, SHA-256
  `50E13425671AF319DD0E4DBEFDE8B2E8CA3AF637B58937635D7D487A2F04B57F`.
- Both menu-only WAVs are intentionally silent (`astats` peak/RMS `-inf`): they prove real Main
  launch, ready synchronization, early finalization, save and cleanup, while non-silent full-flow
  audio remains for the external presentation task after real gameplay input.
- The stop sentinel is preserved in both directories. Optionless/help behavior remains fail/clean:
  no args exit 2; `--help` exit 0 without Main or recording. Full-log scans contain only expected
  `out_of_bounds` test names; no signal 11, FATAL, parse or script errors.

## Remaining limits

This is a capture harness and engineering receipt, not the polished narrated package or Human
Acceptance. External input must still drive New Game, Qinghe, interaction, battle, save and reload.
