# B01 Beiming Qi-transfer capture — 2026-10-09

This evidence chapter records Beiming Pei's source-mapped Qi transfer inside a Godot-rendered detached B01 duel. The capture uses a fresh game-generated state with the real control build, Chen Yu at 83/120 HP, and Beiming Pei equipped once. It loads no user save and cannot enter a production world battle.

## Captured contact

The fixed-seed automatic candidate duel reached the first positive Beiming transfer at RT tick 704. The rival's mapped Tiebushan passive had zero charges and six shield remaining before contact. The accepted hit had 29 pre-shield damage; the remaining shield absorbed 6, leaving 23 HP loss. The candidate's 5,000-basis-point profile transferred `floor(23 × 5000 / 10000) = 11` Qi. The rival went from 45 to 34 Qi; Chen Yu had room for 4 and went from 56 to 60. The full trace recorded 16 positive transfer events and ended in defeat at tick 1,515 with Chen Yu at 0 HP and the rival at 2 HP.

## Media and evidence

- [Archived Narrated gameplay chapter with burned-in subtitles](../../../ARCHIVED_GENERATED_MEDIA.md#media-9a2df8be8a21e28f) (85 seconds); [Archived Edge TTS audio](../../../ARCHIVED_GENERATED_MEDIA.md#media-868a5d24c40e3c72), [subtitle track](beiming_qi_transfer_subtitles.srt), and [narration script](narration.txt).
- [Archived In-game screenshot at the transfer](../../../ARCHIVED_GENERATED_MEDIA.md#media-cacd931af3c671b9).
- [Godot capture report](../../../../godot/reports/next_stage/b01/beiming_qi_transfer_20261009/capture_report.json), [capture runner](../../../../godot/reports/next_stage/b01/beiming_qi_transfer_20261009/beiming_qi_transfer_capture.gd), [capture scene](../../../../godot/reports/next_stage/b01/beiming_qi_transfer_20261009/beiming_qi_transfer_capture.tscn), and [media evidence manifest](evidence_manifest.json).
- The separate [Archived 25-minute B01 walkthrough](../../../ARCHIVED_GENERATED_MEDIA.md#media-5fa8782e5d2ce2aa) covers the source setup duel and Qi regeneration; this chapter adds the actual accessory transfer event.
- Godot rendered 1,520 consecutive 1280×720 frames at 30 fps (50.667 seconds). The raw JPEG sequence is retained under the Godot user-data path recorded in the capture report, not duplicated in the repository.

## Verification and limits

**PASS:** Godot 4.6.2 rendered the scene with the live compatibility renderer and completed the detached 1,515-tick duel without capture errors. The report records unchanged canonical world and source setup hashes and `world_entry_allowed=false`. The media builder validates the source hashes and transfer formula, Edge TTS produced audio and timed subtitles, `ffprobe` confirmed H.264/AAC 1280×720 output, and a full video decode passed. The screenshot and subtitle placement were visually inspected.

**NOT_RUN:** Human-input playtest, balance review, and the full GUT suite.

**LIMITS:** This fixed-seed automatic-policy trace demonstrates source mapping and kernel effect application; it is not human-control, balance, or world-entry evidence. No user save, production route, settlement, or reward path ran. B01 world entry remains closed pending authoritative alley portal endpoints and inner-wall geometry.
