# B01 range-3 projectile A/B capture

This detached playtest checks the owner-selected RT cell-range rule in two provisional alley projections. Both place Chen Yu at `[0, 1]` and the rival at `[2, 1]`, two Manhattan cells apart. Liuye Feidao has candidate range 3, so the reducer should spawn and resolve its projectile across both layouts.

| Projection | Scenario | Spawn | Contact | In-flight screenshot |
|---|---|---:|---:|---|
| A | `rt.scenario.b01_world_duel_baseline_hold_timing` | tick 19 | tick 21 | [Archived Godot capture](../../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-71103dc5c23d84be) |
| B | `rt.scenario.b01_world_duel_projection_b_timing` | tick 10 | tick 12 | [Archived Godot capture](../../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-cde4b95882516117) |

The in-flight reports record one canonical projectile and one corresponding board-view fact in each scene. The yellow diamond is visible in both game-side `ViewportTexture` captures. Both deterministic contacts hit at 7,800 basis points; pre-shield damage was 14, the target shield absorbed 14, and the hit recorded 1 poise damage. This is a range and presentation check, not a damage-equivalence or balance result.

The records in [projection A](projection_a_capture_report.json) and [projection B](projection_b_capture_report.json) include the RT content hash, screenshot hashes, event traces, and engine metadata. The focused [GUT report](gut_report.json) records 3 view tests and 16 assertions with no failures or pending tests. Capture and test-runner scenes are under `godot/reports/next_stage/b01/`.

## Limits

- A and B are provisional 3×3 detached projections. Source zone footprints do not identify authoritative portal cells or inner walls; world entry and B02 remain blocked on that geometry.
- The route is scripted and uses synthetic reducer commands. No independent human playtest, timing review, or balance claim is made.
- No canonical world state, save, settlement, reward, or production encounter path ran.
