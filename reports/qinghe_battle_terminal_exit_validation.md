# Qinghe Battle Terminal Exit Validation

## Scope and baseline

- Worktree: `E:\Documents\Dev\Jianghu-qinghe-living-town-playtest-1`
- Branch: `codex/qinghe-living-town-playtest-1`
- Baseline under test: `a3bb3d4d4485d44448b6ca2c277d1de51a68b5a9`
- Baseline tree: `51d278ad5dd5b2e465d127af7504e66f6e95b4c0`
- This capsule changes only the BattleScreen terminal layout, its exact presentation regression, and the skeleton contract/status ledger. BattleReport playback, reducers, save, RNG and combat resolution are unchanged.

## Red seam and correction

The supplied exact-head real-input evidence (`%USERPROFILE%\AppData\Local\Temp\qinghe_presentation3_20260822_161331\screens\09_battle_terminal.png` and `10_loss_consequence.png`) showed the terminal control bar below the native 640x360 viewport; the visible portion was not a reliable mouse return target. The scene preserves the original readable 24/124/48/28px focus, arena, banner and result values, and the original 48px log plus 64px defeat panel. The result banner is now a 220x48 child overlay of the central `Arena/Field`, with z-order above concluded actor markers; its measured rect is enclosed by Field and does not intersect Log, defeat feedback, Controls, Back or Pause.

`test_fully_revealed_loss_keeps_feedback_result_and_return_inside_native_viewport` mounts a truthful loss BattleReport fixture, reveals both the sourced defeat banner and loss observations, forces the production container layout, and asserts every header/provenance/focus/arena/field/result/log/defeat/control/Back/Pause rectangle is enclosed by `Rect2(0,0,640,360)`. It additionally asserts the heading plus three observation rows, measured label minimum height, label/panel containment, the 48px log minimum, result/feedback separation from the fixed controls, Back hitbox containment and Back focus. The baseline visual receipt remains the before artifact; no old geometry number is invented.

## Receipts

- Focused defeat feedback: 13/13 tests, 550 assertions, exit 0.
- Focused battle presentation: 12/12 tests, 313 assertions, exit 0.
- Fresh full GUT: 79 scripts, 2,621/2,621 tests, 31,388 assertions, exit 0. Log: `%USERPROFILE%\AppData\Local\Temp\qinghe_battle_terminal_exit_full_gut_field_overlay.log`.
- `godot --headless --path godot --import --quit`: green.
- `py -3 tools/check_gd.py godot/tests/unit/test_battle_defeat_feedback.gd`: green.
- `py -3 tools/check_rng.py godot/tests/unit/test_battle_defeat_feedback.gd`: 0 violations.
- `py -3 tools/check_lab_boundary.py godot/tests/unit/test_battle_defeat_feedback.gd`: 0 violations.
- `py -3 tools/check_docs.py`: green after the coordinator-owned README aggregate count was synchronized from 120 to 121 in the exact whitelist.
- `py -3 tools/check_status_freshness.py --threshold 0`: all six labs fresh.
- `git diff --check`: green.
- Full log scan found no signal 11, FATAL, parse error or script error. `out_of_bounds` text occurs only in existing negative test names/expected coverage.
- Coordinator engineering frame: `%USERPROFILE%\AppData\Local\Temp\qinghe_battle_terminal_overlay_coordinator.png`; the 1280x720 integer-scaled capture of the native 640x360 canvas shows the result overlay inside Field with Log and both bottom controls visible. This is layout evidence only, not a real-input route receipt.

## Evidence boundary and remaining gap

The regression is engineering evidence for the fully revealed terminal layout and ordinary focusability; it is not a substitute for a native real-input rerun of the natural Qinghe loss and mouse/keyboard return. Continuous Town route evidence remains VISUAL_BLOCKED, polished presentation and HUMAN_ACCEPTANCE remain NOT_RUN. The three pre-existing untracked residues remain untouched and must stay outside any staged whitelist.

## Verdict

`READY_FOR_COORDINATOR_AUDIT` for this bounded terminal-exit correction. Coordinator must independently inspect the exact diff and, after delivery, rerun the native real-input loss/return receipt before any presentation or human-acceptance claim.
