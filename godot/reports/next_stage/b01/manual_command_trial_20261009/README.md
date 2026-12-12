# B01 detached manual-command trial — 2026-10-09

## Purpose

Exercise a player-command route through the detached B01 candidate reducer using the exact world-player/world-rival mapping. The route keeps Chen Yu in manual mode and the ordinary rival in its NPC mode. It is a scripted command trace, not human input or a balance test.

## Run

- Source revision: `ac523d7` (`HEAD` when run), with the working-tree test script recorded below.
- Project: an isolated copy of `godot/` from the checkout; `reports/` and `.godot/` were excluded, and the current test script was overlaid.
- Engine: Godot 4.6.2-stable; GUT 9.6.0.
- Selection: `test_world_sparring_duel_playtest.gd` (the full selected script).
- Command: `Godot_v4.6.2-stable_win64_console.exe --headless --path <isolated project>/godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_world_sparring_duel_playtest -gexit`
- Result: 14/14 tests, 1,502 assertions, 0 failures, 11.444 seconds. Full console output: [gut.log](gut.log).

## Scripted route result

Scenario `rt.scenario.b01_world_duel_baseline_timing`, seed `71000`; `world_player` is manual and `rival` is NPC. The test generates one move command followed by manually selected basic attacks and prepared-card plays, including three draft commits.

- Terminal result: `player_win` at combat tick 1,603.
- Remaining HP: Chen Yu 30; rival 0.
- Commands: 46 basic attacks, 3 draft commits, 1 move, 9 prepared-card plays.
- Events: 96 action starts, 87 hits, 37 misses, 3 movement starts, 3 movement completions, 21 Qi regeneration events.
- Final canonical state hash: `9b218c5911a3408497ec641651498d432ad58c43ca94483b8e95ece29091410d`.

## Limits

The command sequence is test-generated. This establishes a successful reducer command path for this seed and candidate content; it does not establish ordinary keyboard/controller usability, tactical quality, balance, production world entry, persistence, settlement or rewards. The 3×3 candidate board is open. The ordinary rival has no Jin'gang control-toughness profile, so this route does not exercise toughness decay. Authoritative portal endpoints and interior-wall geometry remain unresolved; B01 world entry and B02 stay closed. No screenshot, video, audio narration or human playtest was produced for this trial.
