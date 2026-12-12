# B05 detached host checkpoint lineage — 2026-10-09

## Scope

This change follows `4f19792` on `codex/jianghu-next-stage`. Main now creates a pending duel opening with the public RT factory from pinned content and a frozen dynamic scenario. `RtBattleSession` submits each serialized checkpoint with the reducer transcript since its last successful write. Main loads its own saved checkpoint as the replay base, recomputes the segment, compares the full submitted state, and publishes through SaveManager's locked compare-and-save. An identical retry receives a no-write acknowledgement only after a locked latest-slot comparison.

Save envelope v10 keeps root GameState schema 4. It preserves v9 schema-2 pending attempts through an identity state migration, but Main refuses their cold mount and checkpoint submissions. New factory/replay-owned attempts use active-battle schema 3. [ADR-0021](../../../../docs/adr/0021-rt-pending-checkpoint-lineage.md) records the interface and compatibility decision.

The tested runtime SHA-256 pins are `main.gd` `C2DA925E694DF28BF047933E4A45249F29DF1E0DA955C1679FEEDF1DC80C5655`, `save_manager.gd` `67474D7BB1C501746E96CE3AE765061D17FD2DF17B91CE8711FEDC4295BD5BAA`, pending bridge `65C77FC30E925D760DD41F1E8B904F5147668038EBC9C8E1BD6F5389B7918494`, and `battle_session.gd` `FEBC3E67EDBBCD8A64D88795169CF704F47C1F7314B88C5EC2E850D7E4624424`.

## Verification

- **PASS:** Godot 4.6.2 / GUT 9.6.0, isolated `D:\jianghu_host_lineage_2060b98c4bd14426b8264f0f0d04985e\godot` with sibling `tools/`, imported with exit 0. The [full GUT run](full_gut.log) passed **3,353/3,353 tests, 119,788 assertions, exit 0** in 631.679 seconds. Focused `test_skeleton_main.gd` passed **206/206 tests, 2,069 assertions, exit 0**. Its [output](focused_main_gut.log) covers a factory opening, same-tick draft divergence, forged self-hashed HP and terminal states, failed save/replay retry, schema-2 cold refusal, and duplicate checkpoint/plan/commit refusal after a newer save. The isolated copy and shared worktree match by SHA-256 for all ten changed runtime/test files.
- **PASS:** `python tools/check_rng.py` scanned 302 files with 0 violations; `python tools/check_lab_boundary.py` scanned 158 files with 0 violations. `python tools/check_docs.py` found 0 documentation count/gate mismatches.

The engine command was `Godot_v4.6.2-stable_win64_console.exe --headless --path <isolated godot> -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit`; the focused run used `-gtest=res://tests/unit/test_skeleton_main.gd`. `APPDATA`, `LOCALAPPDATA`, project cache and test `user://` data were directed into the D: isolation. Both runs used scripted GUT inputs, not ordinary player input. ANSI codes and trailing whitespace were removed from the retained logs without changing test lines or counts.

## Limits

- The request seam still accepts a caller-provided dynamic scenario. The future live route must reassemble and compare the approved source duel before enabling world entry. These focused tests use a synthetic two-actor C01-backed scenario as a detached fixture.
- There is no mounted world RT session, Main-owned terminal settlement, receipt publication, reward grant, or ordinary player-input run in this slice. B01 world entry remains held for authoritative narrow-alley portal endpoints and inner walls.
- No new viewport screenshot or narrated walkthrough was recorded for this save/lineage-only change. Earlier in-game captures show detached combat presentation; they do not verify this host transaction.
