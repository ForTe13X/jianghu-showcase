# Qinghe Town rival validation

## Scope and baseline

- Task: `QINGHE-TOWN-RIVAL-1`
- Baseline under test: `4152fb97b59678cd5559e363a61d12c949fba9a6`
- Baseline tree: `7a116b1dbed91c890ea0658d72610f60bfa61754`
- Working tree: uncommitted isolated implementation; final commit/head is assigned by the Git Integration Owner.
- Scope: voluntary `encounter.qinghe.duel_rival` action at `tile.qinghe.town`, real BattleReport, committed HP/record consequence, World return and save/reload receipt.

## Contract boundary

WorldScreen exposes a skeleton-local, no-argument intent only at Qinghe Town. Main reuses the existing menu setup and world battle path; BattleSim resolves once through `battle_context`; existing reducer and SaveManager paths commit the outcome. Rival wins are read from `record.defeated["npc.qinghe.rival"]`; no new field, ID, RNG stream, balance, content, or Lore admission is introduced. The battle presentation uses the private `qinghe_rival` role and copy, distinct from `ambient_encounter` travel provenance.

## Verification

Fresh targeted receipts:

- `godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_world_screen -gexit` — PASS, 148/148 tests, 1902 assertions.
- `godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_skeleton_main -gexit` — PASS, 149/149 tests, 1036 assertions; includes exact HP, battles_fought and rival defeated-count cold reload through the production World menu path.
- `godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_loop_sim -gexit` — PASS, 166/166 tests, 1220 assertions.
- Changed-file gates — `check_gd` 6/0, `check_rng` 0 violations, `check_lab_boundary` 0 violations; `git diff --check` PASS.
- `python tools/check_status_freshness.py --threshold 0` — PASS, all 6 labs at 0 stale commits before commit.
- `python tools/check_docs.py` — PASS, 2596 GUT tests / 77 test files / 114 reports.

Full-gate receipt:

- Historical pre-ledger full GUT was 2595/2596 with 30846/30847 assertions; the exact failure was the signal-ledger mismatch. The only authorized correction was the `rival_requested` `TGT_NONE`/`REL_UNCONSUMED` row in `loop_sim_runner.gd`.
- Fresh final full GUT after the layout-layer correction: exit 0, 77 scripts, 2596/2596 tests, 30,864 assertions, 124.289s (`%USERPROFILE%\AppData\Local\Temp\qinghe_town_rival_final_full_gut2.log`).
- The final focused world test also proves keyboard focus traversal from the normal Scavenge focus to RivalFight and uses real `ui_accept` input for both confirmation activations. Rival presentation now lives under the normal `Margin/RivalLayer` overlay above the full-screen `Outer/Scroll` content, with native 640x360 bounds; no screenshot was persisted in-repo.
- Layout-only engineering capture (not production-flow or acceptance evidence): `godot --path godot --resolution 640x360 -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --out %USERPROFILE%\AppData\Local\Temp\qinghe_world_layer_layout.png --frames 20` exited 0. The existing shot runner emitted a 1280x720 PNG despite the requested window size; the visible rival label/button were present in the top-right and unobscured. This is a single injected screen and does not satisfy continuous presentation.
- Native 640x360 continuous production capture remains NOT_RUN. The existing `tools/run_godot_vnc.ps1`/Docker session can record the main project, but the existing `shot_runner.gd` step table has no rival interaction and is a single-screen/injection tool; adding a production-flow step or generic hook would exceed this lease. Human Acceptance remains NOT_RUN per policy.

## Evidence limits

Focused and full tests are code evidence only; the full gate is green after the ledger synchronization. Visual continuous evidence remains NOT_RUN and would need to show New Game → Qinghe Town → voluntary rival → BattleReport → World HP/win count → menu/save/reload and the same committed receipt. Human acceptance is `NOT_RUN`; no single frame, synthetic state, seed selection, retry, or historical report is accepted as a substitute.

## Known residue

Godot regenerated `godot/tests/unit/test_sim_runner_fail_closed.gd.uid` during the final test/import run. The coordinator independently verified that exact unrelated file and removed it after the implementation handoff; it is absent from the candidate diff and is not part of this capsule.
