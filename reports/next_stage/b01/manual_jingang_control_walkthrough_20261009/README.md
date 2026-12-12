# Detached manual B01 control walkthrough

This evidence bundle records the fixed-seed manual-command candidate for Chen Yu's Leiyin control build against detached Jin'gang. The Godot scene was captured through its in-game viewport; the route commands came from the deterministic test harness.

## Candidate result

The run ended in defeat at RT tick 3,317, with Chen Yu at 0/120 HP and Jin'gang at 167/280 HP. It records seven chance-passing Leiyin attempts, no applied stun, 20 Qi regeneration events, and 21 control-toughness decay events. The final state hash is `cecdfdd0d373c7e15f422796e2d2298a04155f1a29de1ff728ce86a6e06c2376` and matches the repeated reducer trace.

The owner-selected source-turn candidate uses 30 RT ticks for both per-turn Qi regeneration and Jin'gang control-toughness decay. At the source-turn boundary, Chen Yu regenerates 6 Qi, Jin'gang regenerates 4, and Jin'gang's meter decays by 15. These are detached candidate values, not validated timing or balance equivalence.

## Evidence

- [Godot viewport capture report](../../../../godot/reports/next_stage/b01/manual_jingang_control_viewport_20261009/capture_report.json) records 3,329 frames at 30 fps (110.967 seconds) and pins the state hash and screenshot hashes.
- [Archived Source-turn boundary frame](../../../ARCHIVED_GENERATED_MEDIA.md#media-0cb71477a0cae053) and [Archived terminal frame](../../../ARCHIVED_GENERATED_MEDIA.md#media-ebcfb16264b7fa5b) are direct Godot in-game captures.
- [Archived Narrated chapter](../../../ARCHIVED_GENERATED_MEDIA.md#media-ba9df2969ed7d914) is 140.667 seconds at 1280×720, 30 fps, with H.264 video, stereo AAC audio, and burned-in captions. The [English subtitle file](manual_jingang_control_line_subtitles.srt) and [Archived Edge TTS audio](../../../ARCHIVED_GENERATED_MEDIA.md#media-c621047d99ed23d3) are available separately.
- [Evidence manifest](evidence_manifest.json) pins 28 source files and the media outputs with SHA-256 hashes.
- The existing [Archived long B01 walkthrough](../../../ARCHIVED_GENERATED_MEDIA.md#media-8d6a4f9be23741d3) remains a separate preceding artifact.
- [Focused GUT log](../../../../godot/reports/next_stage/b01/manual_jingang_control_line_20261009/gut.log): 2/2 tests, 5,656 assertions.

## Limits

This is a scripted trace on an open detached 3×3 board, not ordinary keyboard/controller input, human pacing, or a balance verdict. The seven attempts in this trace do not prove the toughness threshold is unreachable. No world battle, save, settlement, or reward path ran. B01 world entry and B02 remain closed until authoritative portal endpoints and inner-wall geometry are supplied and reviewed.
