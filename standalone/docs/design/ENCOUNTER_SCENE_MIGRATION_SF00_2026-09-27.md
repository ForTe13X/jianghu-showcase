# Encounter Scene Migration: SF-00 Baseline and Decision

**Status:** Proposed; baseline captured in standalone copy on 2026-09-27. This is a decision record, not implementation approval.

## Decision

Use Godot scene instancing to progressively replace the Encounter screen's monolithic drawing with a composed map scene and reusable visible entities. Bamboo Pass is the pilot; validate the same composition boundary against the existing Stone Buddha Cliff before expanding. Keep the existing `SkeletonMain` host, public screen signals, catalog action IDs, and canonical state pipeline. The scene receives presentation data and emits action intent. Main re-reads the live tile/catalog and remains the sole action authority. Reducer, battle simulation, resources, save schema, and RNG ownership do not move into scenes.

This follows [Godot's scene instancing practice](https://docs.godotengine.org/en/stable/getting_started/step_by_step/instancing.html): reusable scenes represent visible entities and compose into larger maps. Instance only objects whose lifecycle or reuse benefits from a scene; do not encode persistent social relationships in the scene tree. Keep the existing 640×360 viewport and Compatibility renderer.

## Pinned baseline

- Source project: `D:/Documents/Dev/jianghu`, `main` at `ef2c45e088ecc0597d8e39e4e50079f9b44a16dd` (2026-09-20). That checkout contains substantial pre-existing modified and untracked work. It was not changed by this SF-00 task.
- Implementation copy: `D:/Documents/Dev/jianghu-standalone-20260924`; it is not a Git checkout, so it has no independent HEAD or clean-worktree claim. It contains standalone work that postdates the source pin.
- Engine: Godot 4.6.2 stable; renderer: `gl_compatibility`; viewport: 640×360.
- Proposal input: `jianghu_scene_first_implementation_v1.zip`, SHA-256 `1df4699c47b7bc5d77ecbf98b92707558c41f9c38e6294726eb54dcf270a1429`.
- SHA-256 file pins: `project.godot` E009A3A233514FD2119F4487438096FB83F7CBFD695970175B936C7DDFD5E421; `labs/skeleton_lab/main.gd` 61FFE4E26BD20D4FC37E11180C07A61484DAEE911C9FB75A48D4BB76005E81DE; `labs/skeleton_lab/screens/encounter_tile_screen.gd` 3B01D3EE17332A78F2694C0CA5D1DF0A0FE2CF3F2FABD5BEBE4DEEA3E8388728; `labs/skeleton_lab/screens/encounter_tile_screen.tscn` 3F82B1B2B5AC46550FDDB498EAF963370758D922B6F37F2B454C2E8EF508DE2D; `labs/skeleton_lab/encounter_tile_catalog.gd` 36CF4BE5C6C505A50AF107F96F96DD3822A6470D453F1E7A7A245A0D01A151C3; `tests/unit/test_encounter_tile_screen.gd` 1FE93FF3E4F0E8A93CDD571217F8A07877FD6DDEA845AA7893E9FDFD248B1B5C.

The catalog pins six existing tiles, each with a 2048×1152 region and a 688×384 district backdrop placed at `[680,384]`. District-space action/spawn coordinates are translated by that origin once; region coordinates are already world coordinates. Bamboo uses a 64px terrain cell size and catalog spawn `[286,274]` (region `[966,658]`). The full exact six-tile action IDs, spawn coordinates, and action coordinates are machine-readable from the pinned catalog. Bamboo baseline is:

| Action | Kind | Coordinate | Space |
|---|---|---:|---|
| `talk` | narrative | `[242,206]` | district |
| `explore` | narrative | `[454,150]` | district |
| `forage` | scavenge | `[194,248]` | district |
| `engage` | battle | `[446,190]` | district |
| `trail_clue` | narrative | `[988,182]` | region |
| `wild_forage` | scavenge | `[510,944]` | region |
| `field_forage` | scavenge | `[1774,518]` | region |
| `wild_engage` | battle | `[1620,858]` | region; follows hostile actor |
| `hidden_cache` | scavenge | `[1790,1000]` | region |

The current screen contract includes `enter(context)`, `encounter_action_requested(action_id)`, `encounter_exit_requested()`, `encounter_template()`, `player_position()`, `camera_offset()`, `interaction_available(action_id)`, `actor_position(actor_name)`, `biome_profile()`, `advance_actors(seconds)`, and `try_move(displacement)`. Existing player movement is transient, speed 118px/s, and actions use a 58px interaction radius. An action request captures current local position; Main validates the action against the current tile and routes narrative/scavenge/battle through existing handlers. Battle return and prompt refresh preserve the current transient position; leaving clears it. Confirm these semantics from current Main/tests before changing the host contract.

## Acceptance and evidence boundary

SF-00 acceptance IDs: A01 (resource load/import), A02 (six existing map/action-set preservation), and A29 (save schema and rules remain unchanged). This task changes no product source, map content, rule, save field, or scene behavior. A future native CharacterBody movement path changes collision behavior and needs separate acceptance; it cannot be described as frame-equivalent to the current stepped rectangle checks.

Executed in the standalone copy with Godot 4.6.2:

- `godot --headless --path . -s res://addons/gut/gut_cmdln.gd -gtest=res://tests/unit/test_encounter_tile_screen.gd -gexit` — exit 0, 15/15 tests, 467 assertions.
- `godot --headless --path . -s res://addons/gut/gut_cmdln.gd -gtest=res://tests/unit/test_qinghe_town_living_actions.gd -gexit` — exit 0, 37/37 tests, 1409 assertions.

Raw logs are in `labs/standalone_qinghe/evidence/scene_migration_sf00/`. These are focused automated tests, not a full-suite run or human playtest. A01 clean import, A02 independent six-map runtime route, A29 save-schema comparison, fresh normal-input gameplay route, ordinary visual review, and user playtest remain NOT_RUN for this SF-00 evidence packet. Existing evidence elsewhere in the standalone copy is historical to its own test date and scope.

## Next task boundary

Candidate SF-01 owns only Encounter screen extraction and new `labs/skeleton_lab/screens/encounter/legacy/` files plus focused tests. Before starting it, reconcile the actual standalone file owners and current routes. Do not edit Main, catalog, project settings, core/reducer/battle/save/RNG authorities, other labs, or Town content under that candidate. SF-01 must list exact interfaces, structural versus behavior changes, acceptance IDs, tests, and rollback before product edits.
