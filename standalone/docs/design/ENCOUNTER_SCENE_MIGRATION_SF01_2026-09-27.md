# Encounter Scene Migration: SF-01 Legacy View Boundary

**Status:** SF-01 implemented in the standalone copy; focused tests and runtime evidence pass. SF-02 and the remaining scene migration are still open.

## Change

`SkeletonEncounterTileScreen` remains the scene Main instantiates and keeps its existing `SkeletonScreen` signals and public calls. It now owns one `LegacyEncounterView` child. The former screen script and complete former scene hierarchy moved under `screens/encounter/legacy/`; no renderer algorithm, coordinate, input rule, art resource, or encounter action was redesigned in this slice. The wrapper forwards `enter`, template/position/camera/proximity/actor queries, patrol advancement, and `try_move`, and relays the existing action and exit intents.

The layered Bamboo presenter now attaches to `SkeletonLegacyEncounterView`, because it needs that view's authored scenery layers and transient blocker collection. Test assertions that inspect those private nodes now target the child scene. The runner also emits a delayed action from the detached child after Main enters battle and checks that state, RNG, and routing do not change.

Main, the catalog, project settings, core/reducer, battle simulation, save schema, RNG authority, content, and source assets were not edited for SF-01. The existing Town-focused GUT suite was not rerun because no Town source or API changed.

## Verification

Godot MCP Pro (project path `D:/Documents/Dev/jianghu-standalone-20260924`, Godot 4.6.2 stable) reported successful compilation for the wrapper, child implementation, layered presenter, and revised Encounter test. MCP scene inspection confirmed the packed root has exactly one `LegacyEncounterView` child containing the former world and HUD hierarchy.

Focused GUT runs in the standalone copy:

| Suite | Tests | Assertions | Result |
|---|---:|---:|---|
| `test_encounter_tile_screen.gd` | 15/15 | 474 | pass |
| `test_encounter_layered_region.gd` | 4/4 | 87 | pass |
| `test_skeleton_main.gd` | 191/191 | 1,760 | pass |

The layered-region tests also inspect the child scene directly; their update was necessary because they previously reached through the screen root into the moved hierarchy. All 210 tests / 2,321 assertions passed. The Main suite covers screen registration, host signal wiring and disconnection; the Encounter suite covers the six catalog templates, real action flow, position return, and stale-child rejection. These are focused regressions, not a full project GUT run.

MCP runtime evidence was captured after starting a fresh game in `user://scene_migration_sf01_capture_saves` (the save path was isolated in the running Main instance, leaving the user's normal save untouched). The actual menu and map input path continued into Qinghe, selected Bamboo Road, advanced the journey, entered the encounter through its Main button, and pressed E for the herbalist's narrative action. Captures: `encounter_host_live.png` and `encounter_narrative_receipt.png`.

The 8.833-second gameplay clip `encounter_view_transition.mp4` is Godot Movie Maker output, H.264 1280×720 at 30 fps. Its driver creates its own isolated save, stages the player's atomic tile to Bamboo through Main, enters the real Encounter view, and sends the four `ui_*` movement inputs. It records the post-refactor wrapper and legacy child in motion and verifies at exit that canonical state is valid and unchanged and that the isolated save matches. This automated capture is not a human playtest or a full travel route.

Exact command outputs, source SHA-256 pins, screenshot/video hashes, and capture limits are in `labs/standalone_qinghe/evidence/scene_migration_sf01/EVIDENCE.json`. Godot's raw Movie Maker AVI is retained beside the MP4.

## Remaining

The old renderer is deliberately still monolithic inside `LegacyEncounterView`; SF-01 establishes the replaceable boundary only. SF-02 should convert Bamboo static terrain, backdrop, props, spawn, and anchors into editor-visible reusable scenes/resources, then preserve the present runtime and art before moving to another biome. No native CharacterBody collision behavior has been introduced or approved. Six-biome visual equivalence, the remaining SF tasks, full regression, exported build, and user playtest are not claimed here.
