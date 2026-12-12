# C02 mixed-control walkthrough

The [Archived Godot Movie Maker walkthrough](../../ARCHIVED_GENERATED_MEDIA.md#media-788fc332e340f287) runs for about three minutes at 1280×720 and 30 fps. It records five complete runs of `rt.scenario.c02_initial_auto`, each resolving to `player_win` at combat tick 1,732, then opens a sixth fresh run. Each completed run includes an in-game terminal screenshot.

The capture uses seed 1701 and normal engine scale. Its scripted route moves Chen Yu through auto → manual, issues a grid move, then continues through assist → auto. Godot advances the live `BattleSession` at two simulation ticks per movie frame to keep its 60 Hz simulation clock aligned with the 30 fps recording. All 20 recorded input events were accepted across the five completed runs. Screenshots came from the Godot viewport; no desktop capture was used.

## Artifacts

- [Archived Walkthrough video with Edge TTS audio and burned-in captions](../../ARCHIVED_GENERATED_MEDIA.md#media-788fc332e340f287)
- [Archived Separate Edge TTS narration track](../../ARCHIVED_GENERATED_MEDIA.md#media-0aae539472adaf9a)
- [English subtitle file](subtitles_en.srt)
- [Capture, audio, video, subtitle, and QA manifest](walkthrough_manifest.json)
- [Archived First in-game terminal screenshot](../../ARCHIVED_GENERATED_MEDIA.md#media-a809261763b1dcde)
- [Source-bound Godot capture report](../../../godot/reports/next_stage/c02_terminal_walkthrough_20261009/capture_report.json)
- [Focused C02 GUT log](../../../godot/reports/next_stage/c02_terminal_walkthrough_20261009/c02_focused_gut_20261009.log)

## Verification and limits

Godot 4.6.2 / GUT 9.6.0 passed the seven focused C02 scripts: 8/8 tests and 2,032 assertions. The scene-level regression reaches `player_win` at tick 1,732; the reducer-level regression reaches `player_win` at tick 1,769 with 48 party HP and no enemy HP.

Inputs and simulation stepping are scripted in Godot. This is not an ordinary keyboard or controller usability test, a production world battle, a save/settlement/reward test, or combat-balance acceptance. Repeated training runs do not establish farming rewards. The B01 source-geometry hold and B02 world-entry gate remain in force.
