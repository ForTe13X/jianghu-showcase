# C02 control modes walkthrough

## Viewing files

- [Archived 150.633-second narrated walkthrough](../../ARCHIVED_GENERATED_MEDIA.md#media-36ef10e03866394b)
- [Archived Edge TTS narration audio](../../ARCHIVED_GENERATED_MEDIA.md#media-a8e530a2471c3d9d)
- [Full English transcript](subtitles_en.srt)
- [Burned-caption source](captions_en.ass)
- [Capture and media manifest](walkthrough_manifest.json)
- [Godot in-game capture report](../../../godot/reports/next_stage/c02_walkthrough_20261008/capture_report.json)

## What the recording demonstrates

Godot Movie Maker recorded the isolated C02 two-versus-three training scene at 1280×720, 30 fps, and engine time scale 1.0. The encoded walkthrough contains 4,519 frames and pairs the game recording with English Edge TTS narration (`en-US-AriaNeural`, `-4%`). The voice was adjusted to the recording duration. The full narration is available as an SRT transcript; sentence-length captions are burned into the video above the board. Caption subdivisions are timed by word count within each synthesized narration segment.

The Godot capture report records five accepted synthetic input events: `M` changes Auto to Manual, `E` changes the target from archer to blade, `L` consumes the prepared card, and two further `M` inputs change Manual to Assist and Assist to Auto. The hero id and player-view binding remain stable throughout. Inputs were delivered as Godot `InputEventKey` events through the normal input queue and `BattleSession` path.

Five milestone screenshots were saved by the running game from its `ViewportTexture`:

- [Archived Opening Auto mode](../../ARCHIVED_GENERATED_MEDIA.md#media-e4a703f1c9a5f46d)
- [Archived Manual control](../../ARCHIVED_GENERATED_MEDIA.md#media-14c487db99522f26)
- [Archived Manual target and card input](../../ARCHIVED_GENERATED_MEDIA.md#media-154ecaa1b75be332)
- [Archived Assist control](../../ARCHIVED_GENERATED_MEDIA.md#media-e77b56979c47ef86)
- [Archived Auto restored](../../ARCHIVED_GENERATED_MEDIA.md#media-1e116bd47fbc0e65)

The six images in [QA frames](qa/) are stills extracted from the finished MP4 for caption and media inspection; they are not additional in-game captures.

## Limits

The input trace is scripted evidence, not an independent human or physical-controller playtest. This is an isolated lab encounter: it does not enter a production world battle, modify a canonical save, test settlement, or establish combat balance. The capture report includes the source revision and hashes for the exact source files used by the scene.
