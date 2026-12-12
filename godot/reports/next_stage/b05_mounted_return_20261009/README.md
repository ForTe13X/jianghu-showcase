# B05 mounted pending return — integration evidence

Date: 2026-10-09. Source: managed `codex/jianghu-next-stage` worktree based on committed `4d3275a`. Focused Godot runs used `E:\Jianghu\validation\b05_mounted_return_20261009\project`; the independent full run used `E:\Jianghu\validation\b05_mounted_root_review_20261009\godot`. Both were isolated E: copies of the clean deliverable with the changed source overlaid. `APPDATA`, `LOCALAPPDATA`, `TEMP` and `TMP` pointed under each E: validation directory. The separate clean deliverable was not edited.

## Behavior under test

Main mounts only an existing latest-matching schema-3 active attempt, configures the public RT scene before `add_child`, and guards the checkpoint and Exit callback by generation, session instance, battle ID and attempt sequence. The session's first `_ready` checkpoint uses Main's replay/CAS writer. Direct `goto(MENU)` and stale Continue or Quit handlers are refused while mounted, preserving any unsaved segment. Nonterminal Exit returns to the pending Menu; drained terminal Exit invokes Main's terminal transaction and, after verifying the saved receipt, returns to World with a read-only one-shot panel. Missing content, old schema, changed save, invalid return tile and queued callbacks fail closed. The Menu remains Quit-only and the production B01 preflight start signal remains disconnected.

## Verification

**PASS:** Godot 4.6.2-stable / GUT 9.6.0 isolated import exited 0. Final focused `test_skeleton_main.gd` passed **222/222 tests, 3,418 assertions, exit 0**. The new mounted cases cover warm/cold mount, first checkpoint, direct Menu, Continue and Quit refusal while mounted, nonterminal hold, cold terminal settlement and visible World receipt, accurate saved-terminal Exit copy, stale callback rejection, schema/content refusal, meaningful failed checkpoint and same-segment retry, unavailable-slot Exit hold/retry, and return tile mismatch. Focused `test_world_screen.gd` passed **157/157 tests, 2,250 assertions, exit 0**, including read-only one-screen receipt values, dismissal and malformed-view rejection. Changed-file RNG and lab-boundary checks, the boundary checker unit tests, and diff whitespace check passed.

**PASS:** Independent final E: full GUT passed **3,378/3,378 tests, 121,290 assertions, exit 0** across 145 scripts. The six changed runtime/test file SHA-256 values matched the isolated full-run project after completion. Raw log: `E:\Jianghu\evidence\b05_mounted_return_20261009\full_gut_final.log` (1,026,069 bytes, SHA-256 `A710FFCCA332D0C5A3193FD83CF8BDD5CD9225EAE1C857CA14165BD847456686`).

**Visual evidence:** `E:\Jianghu\evidence\b05_mounted_return_20261009` contains visually inspected 640×360 Godot OpenGL in-game viewport captures from an isolated E: project. `mounted_opening.png` (SHA-256 `5A98BF11E55A9998D060CEA7AEA8BBD46C5C00D4C68CB8860F333A3232496004`) shows a Main-mounted active session at tick 13. `mounted_terminal.png` (SHA-256 `3B166C35CB4178C29F3D8D58DD3A5F7C3CD3F13C05A9A66FB8461A1838B9EF11`) shows a cold-mounted, saved terminal checkpoint after 59 reducer steps, with the corrected Exit copy. `mounted_world_receipt.png` (SHA-256 `6D7FAC44E39B6F2EE439ACA42914EF20260A94DF00F3D92988A96A6AF6193F4C`) shows the committed return receipt after the mounted Exit. Both scripted capture runners exited 0; `MOUNTED_CAPTURE_README.md`, JSON reports, scripts and logs in the same E: folder pin the synthetic setup, source hashes and durable HP 120→116, Qi 10→8, `battles_fought` 0→1, with unchanged `next_seed`. The earlier `receipt_overlay.png` is a separate read-only World projection capture, not the settlement flow. Focused logs are `focused_main_gut_final_copy.log` and `focused_world_gut.log`.

**NOT_RUN:** A Main-mounted player-input walkthrough and production B01 world encounter remain pending. The successful captures use synthetic C01 content and scripted internal calls, not human input or production source geometry. Narrow-alley portal endpoints and inner walls remain held for approval. An earlier dummy-renderer capture failed with a null texture; its log remains at `E:\Jianghu\validation\b05_mounted_return_20261009\mounted_capture_gut.log` and is not visual evidence.

**Limits:** The unavailable-slot Exit test blocks at `SaveManager.latest_matches` before terminal settlement CAS. The prior detached B05 tests cover actual terminal CAS failure and retry. The World panel is ephemeral: durable receipt settlement is exactly once, but a crash between commit and paint can skip that one viewing. Generic external callers of `SaveManager.save` remain outside Main's CAS protection. No reward or record/injury rewrite is connected.

## Changed surfaces

- `labs/skeleton_lab/main.gd`: mounted session ownership, guards, return and committed receipt projection.
- `labs/combat_rt_lab/presentation/battle_session.gd`: local host retry diagnostic API and saved-terminal Exit copy.
- `labs/skeleton_lab/screens/world_screen.gd` and `.tscn`: one-shot receipt panel.
- `tests/unit/test_skeleton_main.gd`, `tests/unit/test_world_screen.gd`: lifecycle and view coverage.
- `tools/check_lab_boundary.py`: exact public `RtBattleSession` dependency; both module contracts and ADR-0025 state the promise.
