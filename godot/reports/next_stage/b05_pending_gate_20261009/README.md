# B05 pending world hold and detached cold remount — 2026-10-09

## Scope

This change follows `06ea47c` on `codex/jianghu-next-stage`. Main treats a nonempty schema-3 or loadable schema-2 RT active record as a hold on ordinary world actions. The cold Menu checks the saved slot before New Game can draw a seed or overwrite it; Continue and World adopt the pending save but stay on a distinct holding Menu, with Quit as the sole visible action. Direct stale-screen handlers, non-Menu `goto`, legacy save helpers and world battle commits refuse the attempt before gameplay/RNG/save effects. Main's internal pending context, replay-verified checkpoint sink and terminal settlement remain callable. [ADR-0023](../../../../docs/adr/0023-rt-pending-world-hold.md) records the policy.

A new detached integration test links Main's saved schema-3 context to the public `RtBattleSession.configure_pending_entry` with Main's checkpoint sink. It exercises a failed checkpoint write, retry of the same reducer transcript, no-write duplicate, another cold remount, wrong content pin and schema-2 refusal. Its C01-backed setup is synthetic and unreachable from the held B01 world route.

Final SHA-256 pins: `main.gd` `155E17AF8ACC525FFBE72814D33AE26716A89A2EA04F15FE499DB0D3746189D6`; `menu_screen.gd` `0FE740061558239D19608BF92EC7D98F0A0FD40F6C46794571DBA9FF8B3DF3BF`; `menu_screen.tscn` `D76F376777C7B7E8E9BC322BA3D8056C154832CBAED7A15A14492E893944E3C6`; `test_skeleton_main.gd` `B9B67F50CC4CE2406113CC40F9D81FAD5DD46D85327DAF898B00E62D60EE2E75`; `test_menu_screen.gd` `8C1F76F77F95341F6CF5F228B2417FA538E4938F58D68056D64DA6D3E961FD63`; `test_rt_b05_cold_remount_integration.gd` `34DA5BC0FE519518EC0B309F1821546D4144449055C343E82EDB10FA0270B451`.

## Verification

- **PASS:** Godot 4.6.2 / GUT 9.6.0 focused Menu **17/17 tests, 281 assertions**, Main **214/214 tests, 2,847 assertions** after adding cold direct-route regression, and detached cold remount **2/2 tests, 67 assertions** in isolated E: project copies. Import and changed-script `--check-only` completed with exit 0. The changed Main, Menu and test files matched their focused isolated copies by SHA-256.
- **PASS:** A Godot 4.6.2 OpenGL in-game `SubViewportTexture.get_image()` capture rendered the synthetic pending Menu at 640×360 with the notice visible, New Game/Continue/World hidden and Quit visible. The PNG, source-hashed capture report and capture script are in `E:\Jianghu\evidence\b05_pending_gate_20261009\`. The image documents this Menu projection; GUT checks the cold saved-slot behavior.
- **PASS:** The final E: isolated full unit suite passed **3,364/3,364 tests, 120,664 assertions, exit 0** across 145 scripts in 715.206 seconds, with all six changed runtime/test hashes matching the shared source. `python tools/check_rng.py` scanned 303 files with 0 violations; `python tools/check_lab_boundary.py` scanned 158 files with 0 violations; `python tools/check_docs.py` found 0 count/gate mismatches; `python tools/check_status_freshness.py` found 0 stale labs. The exact staged diff passed `git diff --cached --check`.

The first Main focused run failed five prior cold-load assertions because they did not expect the new hold diagnostic; the original lineage checks remained and the revised suite passed. A pre-review full run passed before a reviewer found a cold direct-route bypass; the final full run above includes its fix and regression. The first screenshot attempt used Godot's dummy headless renderer and produced no viewport texture; the successful capture used the OpenGL game renderer.

The full GUT command is `Godot_v4.6.2-stable_win64_console.exe --headless --path <isolated E: godot> -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit`. The isolated project includes sibling `tools/`; `APPDATA`, `LOCALAPPDATA`, `TEMP`, project cache and test `user://` data are directed to E:. Retained logs and capture output live in `E:\Jianghu\evidence\b05_pending_gate_20261009\`.

## Limits

- The holding Menu preserves the pending save but has no player-facing Resume control. The new integration test validates a detached Main-to-session recovery seam through programmatic actions, not ordinary input or a production battle.
- The gate protects one Main instance and cold direct calls. A second Main with stale ordinary state can still overwrite the slot through legacy unconditional `SaveManager.save`; its lock serializes writes but does not compare the old world hash. Concurrent Main writers and the check-to-write race require a separate CAS migration before live pending entry.
- A historical schema-2 pending record remains loadable for compatibility but lacks the verified lineage required to mount or settle. The schema-3 test proves recovery only from the current latest checkpoint, not reconstruction of an unsaved historical transcript.
- Authoritative narrow-alley portal endpoints and inner walls, plus the approved source duel, remain required before B01 world entry. No reward, live exit handler, or receipt presentation is connected in this slice.
