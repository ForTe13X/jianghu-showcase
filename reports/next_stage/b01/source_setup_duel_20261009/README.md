# B01 dynamic source setup duel — 2026-10-09

This detached candidate recording adds a continuous gameplay segment and narrated chapter to the existing B01 walkthrough. It uses an ephemeral game-generated source state: `SkeletonGameState.new_game` with the control loadout unlocked, Chen Yu's starting HP set to 83, and Beiming Pei equipped once. No user save was loaded.

The dynamic setup is recorded separately from the fixed candidate content. The capture report and evidence manifest include the setup hashes, source inputs, screenshots, media hashes, and the final state hash.

## Candidate and result

- Scenario: `rt.scenario.b01_world_duel_control_timing`; battle: `rt.battle.b01_source_setup_duel_71009`; seed: `71009`.
- Chen Yu: 83/120 HP, 60/60 Qi, 6 attack, speed 11, and 6 source Qi per mapped legacy turn. The control deck contains two candidate copies of each of four source skills.
- Qinghe rival: 135/135 HP, 50/50 Qi, speed 13, and 5 source Qi per mapped legacy turn. The rival deck contains two candidate copies of each of two source skills.
- The owner-selected source-turn interval is 30 RT ticks for both Qi regeneration and Jin'gang control-toughness decay. This duel records 31 Qi regeneration events, including 6 and 5 Qi for Chen Yu and the rival at tick 30. Jin'gang is not in this matchup, so its toughness decay is covered by the separate [focused source-turn regression](../../../../godot/reports/next_stage/b01/source_turn_saturation_gut_20261008/README.md), not by this footage.
- The scripted automatic-policy candidate ends in Chen Yu's defeat at tick 1,265: Chen Yu has 0/120 HP and the rival 38/135 HP. The recorded final state hash is `3cc8c240565153d95f60912e1ac822d466f6ed61bb9994ce91f15179de2df395`.
- Godot's live game viewport produced 1,272 consecutive frames at 1280×720 and 30 fps (42.4 seconds). The narrated chapter is 160.866 seconds. The appended full walkthrough is 1,499.850 seconds, about 25 minutes.

## Evidence

- [Archived Appended full walkthrough](../../../ARCHIVED_GENERATED_MEDIA.md#media-5fa8782e5d2ce2aa) and [full subtitle track](jianghu_next_stage_walkthrough_2026-10-09_full_dynamic_source_setup.srt).
- [Archived Narrated B01 chapter](../../../ARCHIVED_GENERATED_MEDIA.md#media-3f4a869b7e6d638b), [Archived Edge TTS audio](../../../ARCHIVED_GENERATED_MEDIA.md#media-0bbe744ed3b7ec65), [chapter subtitles](source_setup_duel_subtitles.srt), and [burned subtitle styling](source_setup_duel_burned_subtitles.ass). Narration uses Edge TTS `en-US-AriaNeural`.
- [Godot capture report](../../../../godot/reports/next_stage/b01/source_setup_duel_20261009/capture_report.json), [capture source](../../../../godot/reports/next_stage/b01/source_setup_duel_20261009/source_setup_duel_capture.gd), and [capture scene](../../../../godot/reports/next_stage/b01/source_setup_duel_20261009/source_setup_duel_capture.tscn).
- Keyframes: [Archived opening draft](../../../ARCHIVED_GENERATED_MEDIA.md#media-09d38c04614d6147), [Archived first action](../../../ARCHIVED_GENERATED_MEDIA.md#media-6fa5bd2212dce5a2), [Archived first hit](../../../ARCHIVED_GENERATED_MEDIA.md#media-408e1dded15ba9b8), [Archived tick-30 Qi event](../../../ARCHIVED_GENERATED_MEDIA.md#media-6331940863683da3), [Archived tick-600 draft](../../../ARCHIVED_GENERATED_MEDIA.md#media-78a76e98e662f973), [Archived tick-1200 draft](../../../ARCHIVED_GENERATED_MEDIA.md#media-f463d5ad705a2850), and [Archived terminal state](../../../ARCHIVED_GENERATED_MEDIA.md#media-66f630107f64edc6).
- [Evidence manifest](evidence_manifest.json) pins source and media hashes. [Walkthrough builder](build_walkthrough.py) documents the assembly steps. Its continuous raw frames are retained in the local Godot user-data capture directory named in the capture report; they are not duplicated in this repository.
- Four extracted review frames were checked for subtitle placement: [Archived opening](../../../ARCHIVED_GENERATED_MEDIA.md#media-451247557a429d4d), [Archived first hit](../../../ARCHIVED_GENERATED_MEDIA.md#media-4a3ac9044686b8f5), [Archived Qi narration](../../../ARCHIVED_GENERATED_MEDIA.md#media-b0567644aed030dc), and [Archived terminal narration](../../../ARCHIVED_GENERATED_MEDIA.md#media-68c8153fcf7543d5).

## Verification and limits

**PASS:** The capture script passed Godot 4.6.2 `--check-only`. The Godot in-game viewport run completed with no capture errors and recorded the candidate result above. The Edge TTS chapter and appended walkthrough were generated; `ffprobe` confirmed H.264 1280×720 video with AAC audio, and a full chapter decode completed successfully. The capture report marks this as candidate-only, confirms the source state and source setup were unchanged, and sets `world_entry_allowed` to false.

**Previously verified:** The separate focused GUT source-turn saturation run passed 5 tests and 144 assertions. It covers the 30-tick Qi and toughness boundaries, but was not rerun for this capture-only update.

**NOT_RUN:** Human-input playtest, balance review, full GUT suite, and `check_gd.py` (the repository helper could not find a `godot` executable on `PATH`; direct Godot `--check-only` was used for this capture script instead).

**LIMITS:** This is one fixed-seed scripted automatic-policy result, not human-control or balance evidence. Candidate timing, deck frequency, poise, and the open 3×3 test board remain unvalidated. Authoritative source portal endpoints and interior-wall geometry are still missing. No production world route, user save, settlement, or reward path ran; B01 world entry and B02 remain blocked on source geometry.
