# C01 Qinghe group decisions walkthrough v3

This 200.5-second capture shows the committed companion order, the Qinghe causeway art, and the live 2v3 C01 fight. It is a synthetic setup and observation run for the isolated combat lab.

## Deliverables

- `c01_qinghe_group_decisions_walkthrough_v3.mp4` — 1280×720 H.264 at 10 fps, with Chinese Edge TTS narration and burned-in captions.
- `narration.mp3` — `zh-CN-YunxiNeural` at +20%; 19 cues and 192.79 seconds of speech.
- `subtitles.srt` — synchronized Chinese subtitle file; final cue ends at 199.09 seconds.
- `order_panel.png` — Godot in-game screenshot of `companion → focus_target → netter` before resuming combat.
- `live_focus_action.png` — Godot in-game screenshot of the companion's action against the netter.
- `sample_30s.png` — rendered video preview with captions.
- `video_manifest.json` — encode and narration details.
- `voice_source.sha256` — fingerprint of the Edge TTS voice, rate, and narration text.
- `source_manifest.json` — base revision, dirty-tree fingerprint, and hashes for the runtime files used.
- [Godot capture manifest](../../../godot/reports/next_stage/c01_qinghe_walkthrough_v3_capture.json) and [recorder script](../../../godot/reports/next_stage/c01_qinghe_walkthrough_v3_runner.gd).

The 2,100 source frames are kept in Godot's user data folder at `C:\Users\Administrator\AppData\Roaming\Godot\app_userdata\Jianghu\c01_qinghe_walkthrough_v3\frames`.

## Capture route and result

Godot 4.6.2 ran `res://reports/next_stage/c01_qinghe_walkthrough_v3_runner.tscn` through Godot MCP Pro 1.16.0's CLI on port 6511. The recorder sampled `Viewport.get_texture()` at 640×360 and 10 samples per second, then the builder enlarged frames to 1280×720 with nearest-neighbor scaling. The first 105 samples (10.5 seconds) keep the submitted Party Orders panel visible with combat paused. The live fight then resumes at `Engine.time_scale = 0.15`.

The runner selected the first three draft offers through the wired controls, switched the hero to auto through `rt09_mode`, and submitted the party order through the rendered Party Orders controls. It verified the canonical order in battle state, then observed the companion targeting the netter at combat tick 66. The capture ended at tick 1821 with hero HP 68/120 and no terminal result; the companion's stored target remained `netter`.

The run was captured from base commit `390e8316129b0b0c0cb51f8a90e4bd22789849fa` with uncommitted worktree changes. `source_manifest.json` records the changed tracked paths, their aggregate diff hash, and hashes of the C01 scene and runtime source files.

## Evidence limits

Draft and party-order setup use scripted UI signals, and the hero mode change uses a registered input action. This is not ordinary-input usability or human-playtest evidence. The run ends during the fight, so it does not establish balance, winability, a completed encounter, world battle integration, settlement safety, or full C01 acceptance.
