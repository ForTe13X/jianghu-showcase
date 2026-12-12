# B01 four-skill baseline duel — 2026-10-08

This detached candidate run maps Chen Yu's four baseline source skills to two candidate cards each and pits that deck against Jin'gang's detached source statline. Seed 71904 resolves in defeat at RT tick 2,437: Chen Yu is at 0/120 HP and Jin'gang at 193/280 HP. The repeated reducer test and Godot viewport capture have the same final state hash, `9fb47824cfddbddaee6988eb3985cc8c6f659783b4f2c235cbb255f842b0110c`.

## Evidence

- [Archived Full Edge-TTS narrated chapter](../../../ARCHIVED_GENERATED_MEDIA.md#media-3e9e79f21814dfec), 119.438 seconds, with concise burned-in captions.
- [Archived Refreshed 22-minute B01 walkthrough](../../../ARCHIVED_GENERATED_MEDIA.md#media-e2b5337b4fa91f7a) and its [full subtitle track](jianghu_next_stage_walkthrough_2026-10-08_full_with_leiyin_and_baseline_duels.srt).
- [Archived Edge-TTS audio](../../../ARCHIVED_GENERATED_MEDIA.md#media-d9a8649c1514c099) and [chapter transcript subtitles](baseline_jingang_auto_duel_subtitles.srt).
- [Godot capture report](../../../../godot/reports/next_stage/b01/baseline_full_duel_20261008/capture_report.json) records the full fixed-seed result, source hashes, 2,450 consecutive in-game viewport frames at 30 fps, and 11 hashed 1280×720 keyframes. The opening draft, first hit, tick-30 Qi regeneration, periodic drafts, midpoint and terminal state are captured.
- [Archived Opening draft screenshot](../../../ARCHIVED_GENERATED_MEDIA.md#media-b1447b7391875ddb), [Archived first hit](../../../ARCHIVED_GENERATED_MEDIA.md#media-8605a95fbdf66a56), [Archived source-turn Qi event](../../../ARCHIVED_GENERATED_MEDIA.md#media-35dec70a43cffcb6), and [Archived terminal state](../../../ARCHIVED_GENERATED_MEDIA.md#media-d5bab45770a05c12).
- [Focused GUT report](../../../../godot/reports/next_stage/b01/b01_jingang_baseline_detached_duel_gut_20261008.json) records 1 test, 4,950 assertions, no failures or pending tests, plus source hashes.
- [Evidence manifest](evidence_manifest.json) pins the outputs and source inputs. [Capture script](../../../../godot/reports/next_stage/b01/b01_jingang_baseline_full_duel_capture_20261008.gd), [focused test](../../../../godot/tests/unit/test_rt_b01_jingang_baseline_detached_duel.gd), and [walkthrough builder](build_baseline_jingang_auto_duel_walkthrough.py) reproduce the evidence.

The trace records 115 action starts, 113 hits, 27 misses, 17 source-turn Qi regeneration events, and 87/133 damage by Chen Yu/Jin'gang. The candidate maps one legacy turn to 30 RT ticks, regenerating 6/4 Qi for Chen Yu/Jin'gang. This deck has no Leiyin card, so it does not exercise the toughness gate or toughness decay after a control attempt.

## Limits

This is one automatic-policy run on an open detached 3×3 candidate board, not a human-input playtest, legacy-timing equivalence claim, source arena review or balance verdict. Candidate card frequency, phase timings, cadence, poise and arena layout remain tuning choices. No world battle, persistent save, settlement or reward path ran. B01 world entry and B02 remain blocked pending authoritative portal endpoints and interior-wall geometry.
