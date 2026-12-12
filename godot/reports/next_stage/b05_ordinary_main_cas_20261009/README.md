# Ordinary Main compare-and-save — 2026-10-09

## Scope

After the pending-world hold, this slice closes the stale second-Main ordinary writer path. Main stages candidate state and named RNG cursors, then compares its last loaded or committed image with the latest migrated save under SaveManager's writer lock. The truly first write uses `save_if_absent`. No ordinary Main writer calls unconditional `SaveManager.save`. A cold New Game observes its valid replacement base; an occupied unreadable slot is preserved. Core CAS and no-write comparison refuse a first readable future-version envelope even when a compatible older backup exists. [ADR-0024](../../../../docs/adr/0024-ordinary-main-compare-and-save.md) and the core/skeleton contracts define these promises.

Movement, scavenging and legacy spoils draw on a working RNG service. A rejected save leaves the live service, state, transient receipt and battle view unpromoted. A first movement save remains its own durable boundary. If the triggered battle's second save fails, Main shows that committed destination without presenting the unsaved report. Main refreshes the remembered base after its RT pending begin, checkpoint and terminal settlement transactions.

## Verification

- **PASS:** Isolated E: Godot 4.6.2 import; focused Main GUT **216/216 tests, 2,888 assertions, exit 0**. Log: `E:\Jianghu\validation\ordinary_main_cas_final_focus_20261009\focused_main_gut.log`.
- **PASS:** Separate isolated E: Godot import and focused SaveManager GUT **62/62 tests, 321 assertions, exit 0**. Log: `E:\Jianghu\validation\save_manager_cas_guard_20261009\focused_save_manager_gut.log`.
- **PASS:** Final isolated E: Godot import and full GUT **3,370/3,370 tests, 120,740 assertions, exit 0**. The four changed runtime/test source hashes matched the full-run project before and after the run. Raw log: `E:\Jianghu\evidence\b05_ordinary_main_cas_20261009\full_gut.log` (SHA-256 `C299CCE1D5CCF3CED7EFD578F65282D2F366C99195F96774691D328F9FC842C5`).
- **PASS:** `python tools/check_rng.py` (303 files, 0 violations), `check_lab_boundary.py` (158 files, 0 violations), `check_docs.py` (0 mismatches; 3,370 tests, 145 files, 20 ADRs), and `git diff --check`.
- **PASS:** Post-commit `python tools/check_status_freshness.py` found 0 stale labs across 6 modules; skeleton and core contracts were updated with their callers.
- The new Main cases use two Main instances sharing the test slot. One computes a move and advances a working RNG before the other commits a schema-3 pending RT attempt; locked CAS rejects the stale candidate without changing any save slot, live world or live cursor, and the winning attempt remains cold-remountable. A stale Town tea action is held at the Menu. Another case makes the second legacy battle save fail after movement commits and verifies the moved world is shown without a battle report. The existing v1 migration test now commits an ordinary crime through CAS and cold-loads the resulting state.
- **NOT_RUN:** New screenshot or gameplay video for this save-only slice; earlier recordings cover detached combat presentation, not this transaction.

The final focused project was copied from clean committed `993d944` to `E:\Jianghu\validation\ordinary_main_cas_final_focus_20261009`, then changed source/tests were overlaid. `APPDATA`, `LOCALAPPDATA`, `TEMP`, project cache and test `user://` output stayed on E:. The shared C: Godot checkout was not run.

The final full project was freshly extracted to `E:\Jianghu\validation\ordinary_main_cas_final_full_20261009` and overlaid with ten exact changed source/test/document paths. A prior full run on a superseded source snapshot was stopped after review edits; it is not used as verification evidence.

Final focused copy SHA-256 matches the shared source for `main.gd` (`99E02BA93FD2E4F83D7343CC6D43AB7F2AE294002F77092764455461D3DCC856`), `test_skeleton_main.gd` (`01D8A512EFE65244638D5EA56A5DEA1CC9B777B191F4E7124939D19FE07CB30D`), `save_manager.gd` (`4F0B22241DC355E4B888FCF15FC1520375856CF3571F200AA153D6E5B0BE1683`) and `test_save_manager.gd` (`A3F0D493CA2EE28DFB3A7CC0CE07ABCA98A34375FA26A5532FAF2BAD6C17FB37`).

## Limits

Generic `SaveManager.save` outside Main's ordinary writers remains an unconditional API. The deterministic after-preflight pending race calls Main's private ordinary commit seam with a precomputed move; a real Town handler is exercised at its earlier hold, not interleaved inside that synchronous handler. The failed second battle write uses an I/O failure after a committed move; same-slot pending interleaving at that exact second write has not been separately forced. The Menu hold has no player-facing Resume route, and the two-Main test uses programmatic actions and synthetic C01-backed pending content. Production B01 world entry remains blocked for approved source duel setup and authoritative narrow-alley portal endpoints and inner walls.
