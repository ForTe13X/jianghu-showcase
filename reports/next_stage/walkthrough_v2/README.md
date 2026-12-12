# C01 Qinghe walkthrough v2

This bundle contains a roughly three-minute Chinese narrated walkthrough of the Qinghe group-decision scenario. It was assembled from the Godot in-game viewport samples, Edge TTS narration, and synchronized captions.

- Video: [Archived `c01_qinghe_group_decisions_walkthrough_v2.mp4`](../../ARCHIVED_GENERATED_MEDIA.md#media-e583f4b81197bdbd)
- Caption preview at 00:30: [Archived `sample_30s.png`](../../ARCHIVED_GENERATED_MEDIA.md#media-772ca9694367b069) (a frame extracted from the rendered video)
- Video streams, duration, and generation settings: [`video_manifest.json`](video_manifest.json)
- Godot capture runner and detailed evidence limits: [`c01_qinghe_walkthrough_v2_capture.json`](../../../godot/reports/next_stage/c01_qinghe_walkthrough_v2_capture.json)
- Approved Qinghe arena screenshot: [Archived `c01_qinghe_arena_v2_action_godot.png`](../../ARCHIVED_GENERATED_MEDIA.md#media-55174354f61a15af)
- Rebuild source: [`build_c01_qinghe_walkthrough.py`](build_c01_qinghe_walkthrough.py)
- Narration and captions: [Archived `narration.mp3`](../../ARCHIVED_GENERATED_MEDIA.md#media-6b78df45501bfc19), [`subtitles.srt`](subtitles.srt)

The viewport recorder sampled `Viewport.get_texture()` inside Godot at 10 fps. The 1280×720 game viewport was sampled at 640×360 and upscaled with nearest-neighbor filtering. The capture used `Engine.time_scale = 0.15` to make the automatic battle easier to follow. Draft selection was sent through the wired UI signals; two registered input-action taps switched the hero to auto. Edge TTS used `zh-CN-YunxiNeural` at `+20%` speech rate. Chinese captions are burned into the video, and the synchronized SRT is included separately.

This is synthetic setup and input followed by an in-game automatic-play observation. It is not a human playtest or balance/winability evidence. The run remained active at combat tick 1639 with hero HP 68/120 and no terminal result. It does not establish world encounter integration or full C01 acceptance.
