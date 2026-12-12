# B01 Jin'gang current-art detached walkthrough

This evidence bundle adds a current-art Jin'gang chapter to the existing long B01 walkthrough. The full video keeps the prior walkthrough and appends the new Godot viewport chapter; the original recording remains unchanged.

- [Archived Full narrated walkthrough, 22:22.584](../../../ARCHIVED_GENERATED_MEDIA.md#media-8d6a4f9be23741d3)
- [Archived Current-art narrated chapter, 123.038 seconds](../../../ARCHIVED_GENERATED_MEDIA.md#media-249715761763d3fb)
- [Current-art chapter subtitle transcript](current_art_jingang_duel_subtitles.srt)
- [Archived Edge TTS narration audio](../../../ARCHIVED_GENERATED_MEDIA.md#media-176ba72034c26a6e)
- [Walkthrough evidence manifest](evidence_manifest.json)
- [Godot viewport capture report and source hashes](../../../../godot/reports/next_stage/b01/baseline_full_duel_current_art_20261009/capture_report.json)
- [Archived First-action screenshot](../../../ARCHIVED_GENERATED_MEDIA.md#media-6a6e14c662d86432)
- [Archived Terminal screenshot](../../../ARCHIVED_GENERATED_MEDIA.md#media-fe98a242949b6748)

Godot captured 2,450 in-game viewport frames at 30 fps over 81.667 seconds. The detached seed-71904 automatic duel ended at RT tick 2,437 with Chen Yu at 0/120 HP and Jin'gang at 193/280 HP. Its result hash matches the reducer trace. The presentation maps `world_player` to the existing Chen Yu sprite set and `world_boss_jingang` to Jin'gang's dedicated idle, attack, hit and down images.

This is a candidate-only open 3×3 duel, not a human-input playtest or balance result. The images are static 32×48 per-state sprites. The baseline deck has no Leiyin control attempt. Authoritative arena portal endpoints and inner-wall geometry remain unavailable, so B01 world entry and B02 stay closed.
