# B05 detached Main terminal settlement — 2026-10-09

## Scope

This change follows `e4ac51e` on `codex/jianghu-next-stage`. Main's internal `_settle_rt_sparring_terminal` reads its own last saved schema-3 pending checkpoint, checks the exact battle and attempt identity and unchanged frozen world, and freshly recomputes a content-backed drained terminal projection. It validates the reducer plan and compare-and-saves the cleared active attempt, one receipt, exact terminal player HP and Qi within caps, and one `battles_fought` increment as a single world image. Legacy `next_seed` and named RNG cursors remain unchanged. A duplicate exact receipt is returned only after a locked latest-save comparison and no rewrite.

[ADR-0022](../../../../docs/adr/0022-rt-sparring-terminal-settlement.md) records the authority and compatibility decision. No world scene or RT exit handler calls this detached method. The source arena geometry hold remains in place.

The tested SHA-256 pins are `main.gd` `B27ED8914A2DA3212F59219270C8164C3D9478F53FAA0497662EDD6ABAB89F17`, `world_sparring_settlement_candidate.gd` `9D2451477931BC7E12ED1700595866F9F443A7B83E05151669B79495042EFE22`, and `test_skeleton_main.gd` `2344825487D2A00D41C50B2736B1C4CF74B087B93A7A9CE6F4F4B12720E56236`; the isolated test copy matched the shared worktree.

## Verification

- **PASS:** Godot 4.6.2 / GUT 9.6.0 focused `test_skeleton_main.gd` in an isolated D: project copy: **210/210 tests, 2,541 assertions, exit 0**. A reducer-stepped synthetic two-actor duel reached `player_win` after 59 steps, with terminal player HP 116/120 and Qi 8/10. Cases cover exact settlement, one-count increment, unchanged legacy and named RNG state, warm/cold duplicate receipt retry, save failure and stale disk, wrong identity, nonterminal checkpoint, forged self-hashed terminal refusal through the Main checkpoint sink, and schema-2 refusal.
- **PASS:** The full isolated unit suite passed **3,357/3,357 tests, 120,260 assertions, exit 0** across 144 scripts in 804.639 seconds. `python tools/check_rng.py` scanned 302 files with 0 violations; `python tools/check_lab_boundary.py` scanned 158 files with 0 violations; `python tools/check_docs.py` found 0 count/gate mismatches; `python tools/check_status_freshness.py` found 0 stale labs. `git diff --check` passed for the exact change.

The engine command is `Godot_v4.6.2-stable_win64_console.exe --headless --path <isolated godot> -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit`; focused run used `-gtest=res://tests/unit/test_skeleton_main.gd`. `APPDATA`, `LOCALAPPDATA`, cache and `user://` data were directed into the D: isolation. Full retained logs are written to `E:\Jianghu\evidence\b05_host_settlement_20261009\` so this source checkout does not absorb generated output.

## Limits

- This internal detached host method can persist a terminal candidate when explicitly called, but no production B01 world start, mounted Main-bound RT session or result exit route exists. The synthetic C01-backed scenario is a test fixture, not the source duel.
- The latest checkpoint is verified against Main's saved lineage at each write. A cold settlement content-restores that checkpoint; it cannot replay a historical transcript segment that the save format does not retain.
- Ordinary world navigation and mutations still need a pending-attempt gate. B01 world entry remains held for authoritative narrow-alley portal endpoints and inner walls.
- No ordinary player input, new viewport screenshot, or narrated walkthrough was used for this save transaction. Earlier combat presentation recordings document their own detached slices only.
