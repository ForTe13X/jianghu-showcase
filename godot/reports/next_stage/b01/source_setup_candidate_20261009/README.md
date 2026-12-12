# B01 detached source setup candidate — 2026-10-09

This slice overlays the selected Qinghe player and rival source data onto the existing B01 control-hold experiment scenario. Chen Yu enters at the source's current 83/120 HP after the Beiming accessory is projected once: the candidate receives attack 6, speed 11, Qi 60, and the source-mapped six Qi recovery per 30 RT ticks. The rival's current HP and mapped HP cap are both 135, matching the legacy assembler contract because the source rival has no separate maximum-HP field.

The experiment bundle's static content hash remains unchanged. The detached candidate has its own setup hash covering the mapped scenario, source world/setup hashes, source participant pins and the 30-tick cadence. `RtBattleFactory.begin_with_scenario` validates the dynamic scenario through the RT module's public factory boundary.

## Evidence

- [Archived Godot in-game viewport capture](../../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-8740c9eb5b2ebfbf), 1280×720. The scene captures the rendered game viewport after applying the dynamic source setup.
- [Capture report](capture_report.json) records candidate/content/setup hashes, source hashes, current participant values, source immutability checks and the held topology blocker.
- Godot 4.6.2 / GUT 9.6.0 passed `test_world_sparring_mapper.gd` (27 tests, 939 assertions) and `test_rt_b01_jingang_source_statline.gd` (5 tests, 144 assertions). The mapper test includes accepted and rejected dynamic-scenario construction. The source-statline test exercises Qi regeneration and Jin'gang toughness decay at the selected 30-tick boundary, including unchanged RNG cursors.
- The existing [Archived 22-minute B01 gameplay walkthrough](../../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-e2b5337b4fa91f7a) includes Edge TTS narration and burned-in captions; its [subtitle file](../../../../../reports/next_stage/b01/baseline_jingang_auto_duel_20261008/jianghu_next_stage_walkthrough_2026-10-08_full_with_leiyin_and_baseline_duels.srt) is available separately. That recording demonstrates the detached gameplay and 30-tick candidate cadence; it predates this current-HP/equipment setup capture.

## Limits

This is detached candidate construction and presentation only. The opening-draft screenshot is not a human playtest or balance result. World battle entry and B02 remain blocked because authoritative Qinghe portal endpoints and inner-wall geometry are unavailable. No canonical save, world RNG, settlement, or reward path ran.
