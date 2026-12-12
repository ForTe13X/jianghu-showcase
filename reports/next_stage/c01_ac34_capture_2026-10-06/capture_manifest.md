# AC-34 target-local projectile control capture

## Result

The focused viewport clip is [Archived ac34_target_local_projectile_control.mp4](../../ARCHIVED_GENERATED_MEDIA.md#media-8044853fac8062e5). Its stills and contact sheet are in this folder. The spoken Chinese narration uses Edge TTS (`zh-CN-YunxiNeural`, `+20%`); Chinese captions are burned into the video and the matching SRT is also included.

The runner captures 90 Godot viewport frames at 60 fps and 1× engine time. It advances `RtBattleStep.step` once per Godot physics frame. Runtime readback records the fly needle release at kernel tick 1, its live midflight record at tick 2, and contact at tick 4. At contact the netter is in `hard_cc`, the projectile has been consumed, the blade remains in its active phase with the same action ID, and the companion is at 87/90 HP. The resolved impact state is held for the narration. Two additional in-game viewport stills expand the existing actor facts panel after the recorded frames: [Archived netter `HARD_CC`](../../ARCHIVED_GENERATED_MEDIA.md#media-7c68adc5514de5e1) and [Archived blade `ACTIVE`](../../ARCHIVED_GENERATED_MEDIA.md#media-e97e0b05c7f07686). The actor panel change is presentation-only and does not advance combat.

## Provenance

- Capture scene: `godot/reports/next_stage/c01_ac34_capture_runner.tscn`, instancing the C01 group-decisions scene.
- Capture driver: `godot/reports/next_stage/c01_ac34_capture_driver.gd`, SHA-256 `E764B258FA210823B9A44CBF67BD31E714536DEFD9A3B575813F68375FA25055`.
- Runner scene SHA-256: `131367AA8697DCD50997F2A7EE8B19F801DB1A7992C05A4CA2A75C160EAA8E1B`.
- Source checkout HEAD: `5e3716bafda71188cf2f2e1f92a67eaf69a27c9d`; the capture used an isolated copy of the current `godot/` working tree plus the two capture files above.
- Engine and renderer: Godot 4.6.2, OpenGL 3.3 Compatibility, NVIDIA GeForce RTX 4090.
- Capture API: `ViewportTexture.get_image()` saved from the in-game viewport; image size 1280×720.
- Video probe: H.264 1280×720 at 60 fps, AAC mono, 9.672 seconds including narration.
- Runtime trace: [runtime_readback.json](runtime_readback.json); frame and encoding details: [video_manifest.json](video_manifest.json).

## Scope and limits

This is a synthetic C01 lab scenario using test-local fly-needle and blade skill definitions. The kernel advances continuously through release, flight, and impact; the post-impact state is held for narration. This is deterministic behavior and presentation evidence for AC-34, not a shipped skill, a human playtest, ordinary-input acceptance, a world battle, balance evidence, or save/settlement acceptance. The longer group-decisions walkthrough remains in [Archived walkthrough_v3](../../ARCHIVED_GENERATED_MEDIA.md#media-7a27ffa651eee476).
