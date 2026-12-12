# Pending RT checkpoint replay segments — 2026-10-09

This bounded change follows commit `58a4f29`. It preserves the unrelated existing edits to `docs/design/RT_WORLD_SPARRING_B00.md`, `godot/project.godot`, and `reports/next_stage/b01/range_review_2026-10-07/README.md` outside this commit.

## Change

- `RtReplaySegmentVerifier.verify` content-restores a caller-supplied base checkpoint and independently recomputes each recorded command batch through `RtBattleStep.step`. It compares the resulting canonical state, event, diagnostic, and policy-trace evidence. The recorded policy trace is compared as output and is never supplied as an input. A successful result contains a deeply read-only final state.
- A pending `RtBattleSession` maintains a segment from its last successful checkpoint in addition to the ordinary whole-session transcript. Before calling its injected checkpoint sink it verifies that segment and compares its final hash to the current battle state. A failed sink keeps the segment for retry; a successful sink starts the next segment. An invalid segment pauses before any sink call.
- Configured pending sessions reject explicit `restore_checkpoint`, including while paused, so a self-hashed alternate checkpoint cannot become a fresh session-owned replay base. A successful direct Exit retry clears the failed-save status.

## Verification

Godot 4.6.2 / GUT 9.6.0 passed the [replay-verifier focused run](gut_replay_segment_focused.log): **5/5 tests, 121 assertions, exit 0**, and the [final pending-entry focused run](gut_pending_entry_focused.log): **12/12 tests, 190 assertions, exit 0**. The pending test includes a content-valid, same-pins, self-hashed alternate checkpoint rejected by a paused pending session before any sink write.

The copied GUT logs retain their messages and summary counts; ANSI color codes and trailing line whitespace were removed for readable diffs.

The first [full-suite attempt](gut_full_layout_failure.log) ran before the explicit-restore fix and used a temporary copy with `godot/` as its root. It reached **3,345/3,346 passing tests**; `test_shot_runner` failed only because its recipe-source assertion expects `../tools/make_demo_gif.py`, which that copy did not include. A corrected isolated copy places `godot/` beside `tools/`, matching the repository layout, and includes the final fix and its two regression tests. The [final full suite](gut_full_final.log) passed **3,348/3,348 tests, 119,605 assertions, 143 scripts, exit 0** in 679.089 seconds.

The isolated final code copy is under `C:/Users/ADMINI~1/AppData/Local/Temp/jianghu_rt_segment_final_5489b917cb9d442dbc6a0c670d754a20/godot`. It was imported with Godot 4.6.2 before GUT. SHA-256 equality with the current worktree was checked for these four source/test files:

| File under `godot/` | SHA-256 |
|---|---|
| `labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd` | `5fbfe8938259a4b8ff9d71a27b3a999e34ed071fbe0d27f8e2e25e3e7c4572b2` |
| `labs/combat_rt_lab/presentation/battle_session.gd` | `651b56799c11dfddbc6626310968a4fc781bda40459db8601d72cb776f11bd94` |
| `tests/unit/test_rt_replay_segment_verifier.gd` | `9cdf86a039b251d589401d1971bcd1fd84016447404f9f0b32ea4a470945e59d` |
| `tests/unit/test_rt_b00_pending_entry.gd` | `23901d15673bbb3ffa320951ec77f55d172aeb1f81236a63487123474acf6ed3` |

`python tools/check_rng.py`, `python tools/check_lab_boundary.py`, `python tools/check_docs.py`, and `git diff --check` passed after the code changes. Status freshness and the final staged diff check are recorded at commit.

## Limits and next step

This is a session-side consistency check. The verifier's caller supplies the replay base, and Main's current one-argument checkpoint sink receives only serialized state. Main therefore cannot yet prove that the segment starts from its last committed checkpoint or that the first pending checkpoint was factory-derived. Older pending saves remain loadable but cannot be promoted to settlement authority on this evidence. No world start, compare-and-save settlement, reward, ordinary player input, or new visual capture ran in this slice. Earlier Godot viewport and narrated walkthrough evidence applies only to its recorded combat and presentation routes.

Authoritative narrow-alley portal endpoints and inner walls are still absent, so B01 world entry remains disabled. Next, bind submitted replay segments to a Main-owned committed base and a factory-derived opening, define old-save provenance compatibility, gate cold pending routes, then implement exactly-once settlement from a freshly recomputed, drained terminal state.
