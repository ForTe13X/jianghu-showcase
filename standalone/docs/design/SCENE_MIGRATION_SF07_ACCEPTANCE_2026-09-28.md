# Scene Migration SF-07 Acceptance Review

**Scope:** M1 Bamboo native integration and M2 second-location reuse at Stone Buddha Cliff. This is a scoped checkpoint against the supplied `jianghu_scene_first_implementation_v1.zip`, not acceptance of the entire Jianghu reimplementation.

## Integrated tree snapshot at the SF-07 checkpoint (2026-09-28)

- Standalone folder: `D:\Documents\Dev\jianghu-standalone-20260924` (copied project; it is not a Git worktree, so no commit/clean-tree claim is available).
- Engine: Godot 4.6.2 stable, Compatibility renderer.
- Encounter selection: 2 native views (Bamboo and Stone Buddha Cliff), 4 legacy views (Ruined Temple, Blackwind Foothill, Abandoned Escort Yard, Mass Grave).
- Focused migration regression: six GUT suites, **30/30 tests and 745 assertions**, all exit code 0. Logs and per-suite counts are in `labs/standalone_qinghe/evidence/scene_migration_sf06/EVIDENCE.json`.
- Current receipts: seeded, automated Main-host H.264 recordings exist for Bamboo and Cliff. They do not record the menu/world-travel path and are not human playtests.

## Continuation checks (2026-09-28)

After SF-11 completed the six native maps, the Encounter integration suite gained two host-level checks. `test_native_encounter_hud_tracks_standard_and_wide_viewports` mounts the native Bamboo scene at 640×360, 1280×720, and 1600×900 and checks that the anchored header spans the viewport and the exit control stays on-screen. `test_main_repeated_native_encounter_enter_exit_releases_each_view` performs 30 real Main signal-routed World→Encounter→World cycles; each retires both prior screens, frees them by the next frame, maintains exactly one active screen, and retains one host connection. The suite passes 23/23 tests and 944 assertions; see `scene_migration_sf07/test_encounter_tile_screen_continuation.log`.

The follow-up adds `test_native_and_legacy_bamboo_full_action_trace_has_matching_state_rng_and_report`. It runs `explore → forage → engage → return` in order through Main for a same-seed legacy view, then repeats from the same initial state with the native view. Main refreshes the legacy view between actions while retaining the transient player position. At every action boundary it compares canonical state hashes, named RNG cursors and destination screens; after engagement it compares the full BattleReport dictionary and the state/RNG after returning. Every checkpoint matches. This establishes renderer parity for this Bamboo trace, not keyboard equivalence or the other five map-specific traces. The Encounter suite passes 24/24 tests and 1,001 assertions; log: `scene_migration_sf07/test_encounter_tile_screen_full_parity.log`.

A fresh `--headless --editor --quit` import exits 0 and starts the project-configured Godot MCP Pro 1.16.0 server with 177 commands; log: `scene_migration_sf07/editor_import_continuation.log`. The latest full project GUT regression passed **3,174/3,174 tests with 98,822 assertions across 106 scripts**, exit code 0, in 557.299 seconds; log: `scene_migration_sf07/full_unit_gut_combined_parity.log`. Hashes and the detailed run record are in `scene_migration_sf07/ACCEPTANCE.json`. This covers viewport layout and automated lifecycle, not interactive OS-window resizing or a memory-profile run.

## Required SF-07 gates

| Gate | Status | Evidence / remaining limit |
|---|---|---|
| A01 clean import | `PASS_AUTOMATED` | Fresh whole-project Godot 4.6.2 editor import exits 0; project MCP Pro starts with 177 commands. Continuation log: `editor_import_continuation.log`. This is an editor import, not a separate per-script static analyzer. |
| A29 save/read schema | `PASS_STATIC` | No save schema or persistent local actor-position field was added. Cliff narrative preserves the canonical state hash. A new save/Continue round-trip at Cliff was not run. |
| A30 fixed command parity | `PASS_AUTOMATED` (Bamboo renderer trace) | Same-seed legacy/native Main-host runs match state and named RNG at each `explore → forage → engage → return` checkpoint and match the full BattleReport dictionary. This covers Bamboo renderer selection; no equivalent trace is recorded for the other five maps or against the pre-migration Git tree. |
| A32 camera/HUD | `PARTIAL_VISUAL_REVIEW` | The 1280×720 Cliff receipt frame shows the local camera and fixed HUD; the 640×360 GUT view also loads. Edge-window pointer mapping was not exhaustively tested. |
| A33 window sizes | `PASS_AUTOMATED` (viewport scope) | The native HUD is mounted at 640×360, 1280×720, and 1600×900; header width and exit-button bounds are asserted. This does not exercise live OS-window resizing or pointer input at its edge. |
| A35 repeated enter/exit | `PASS_AUTOMATED` (scene lifecycle) | Thirty Main-host World→Encounter→World cycles leave exactly one active screen and one host connection; all 60 retired screen instances are freed by the next frame. No process-memory profile was collected. |
| A36 second-location reuse | `PASS_AUTOMATED` | Cliff uses the existing native host and shared player, camera, actor, anchor, and prop PackedScenes. Focused Main test verifies the canonical monk action. |
| A37 add an interaction anchor | `PASS_STATIC` | All seven Cliff anchor PackedScene instances are stored in `cliff_approach.tscn`; tests compare every coordinate space and action kind to the existing catalog. No new resource ledger or gameplay action was introduced. |
| A38 legacy locations | `PASS_AUTOMATED` | Main selection test covers all four remaining legacy profiles. |

## Not accepted as completed

Ordinary human playtest: `NOT_RUN`. The movies are automated fixed-state captures; the Cliff capture scripts a short movement input and dispatches an `InputEventAction` to the player's handler. Full menu-to-World-to-location movement, all-action traversal from that entry path, scavenge/cooldown, explicit battle/return, and cold save/Continue remain open. The 30-cycle active-screen lifetime gate, tested viewport sizes, whole-project import, and full regression now have automated evidence; live desktop resizing/pointer behavior and process-memory profile remain open. There is no before/after profile from the same machine/route, so no performance improvement is claimed.

The project-scoped `.mcp.json` points to the installed Godot MCP Pro 1.16.0 server. The active Codex Godot connector in this desktop session reports the separate Living Town project, so no MCP editor command was sent to that connection. Godot/GUT/Movie Maker checks used the standalone Godot 4.6.2 executable directly. The Godot GameTemplate was not adopted; no external template code or addon dependency was added. PixelLab remains the provenance source for the production pixel-art kit; SF-06 reused existing assets and did not generate new art.

The Blender link was reviewed, but Blender was not installed for this 2D migration: it has no current 3D modeling/render dependency, and the production-art pipeline remains PixelLab pixel art. Blender's official MCP setup requires Blender 5.1 or newer and explicitly warns that the server can execute generated code without guards; a later concrete Blender asset workflow should be isolated and reviewed before enabling it.

The proposed M1/M2 checkpoint is still partial pending an ordinary player input route, live desktop resize/pointer checks, cold save/Continue, and human playtest. The project's full reimplementation goal remains active. The originally planned remaining location rollout has since been completed in SF-08 through SF-11: all six templates select native authored maps, and focused per-location tests and recordings are recorded in those slice folders. The legacy renderer remains as a fallback but is no longer selected by the six catalog templates.

Detailed SF-06 scene and visual evidence: `docs/design/ENCOUNTER_SCENE_MIGRATION_SF06_2026-09-28.md` and `labs/standalone_qinghe/evidence/scene_migration_sf06/`.
