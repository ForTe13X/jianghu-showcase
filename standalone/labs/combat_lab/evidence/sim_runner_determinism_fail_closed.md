# combat sim_runner sampled determinism fail-closed receipt

Status: private engineering receipt for PR23; not a balance, product, visual, or human-acceptance verdict.

## Authority and scope

- Synchronized baseline: `b493caaf96b273263ace0057a0292c1c23cd0874` (current `origin/main@dad08317a7e8dd89b988740d358c5b367a6a5e84` merged into PR head `fca0dd6b817ff04d746bbecf999dfb3f2315a844`; local only).
- Runner scope: `godot/labs/combat_lab/sim/sim_runner.gd` sampled same-seed `final_state_hash` validation only.
- A missing, non-string, empty, or mismatched first/repeat hash fails before aggregation/per-run accumulation and before JSON/MD publication, with process exit code 1.
- Failure never deletes or mutates caller-pre-existing output files; a unique output path and exit code/error context are authoritative.
- This receipt makes no event-level, RNG-cursor, cross-platform, balance, economy, long-horizon, or product determinism claim.

## Fresh targeted verification (exact worktree)

Commands:

    py -3 tools/check_gd.py godot/labs/combat_lab/sim/sim_runner.gd godot/tests/unit/test_sim_runner_fail_closed.gd
    py -3 tools/check_rng.py godot/labs/combat_lab/sim/sim_runner.gd godot/tests/unit/test_sim_runner_fail_closed.gd
    py -3 tools/check_lab_boundary.py godot/labs/combat_lab/sim/sim_runner.gd godot/tests/unit/test_sim_runner_fail_closed.gd
    godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_sim_runner_fail_closed -gexit

- `check_gd`: 2 files, 0 failures; `check_rng`: 2 files, 0 violations; `check_lab_boundary`: 1 file, 0 violations.
- Focused GUT: 1 script, 7/7 tests, 43 assertions, exit 0.
- Changed-file SHA-256: runner `e7f9d253c94831b55b97a2e795381af849986d3feddc5c73632a6eb9d6b1e5e9`; test `384100499d3f63a80f3eeede55417c6d35233f129c6a58aa54203cd3385007e5`.

## Fresh CLI and artifact proof

- Normal exact-worktree run: `duel_standoff`, seed 1, runs 33, unique temp output; exit 0; 32/32 sampled hashes identical; JSON 28,519 bytes SHA-256 `6585dedfb0297366a52da9ed8e73c9ef294ed388741271c835f0693b95db9475`; MD 5,070 bytes SHA-256 `94daad52b5510039243cd7a6a2332ec564b400403592f48c676a4766b2b783c2`.
- Mismatch run used only a temporary verifier copy of this runner, mutating the first repeat hash to `cli_mutation_hash`; production worktree was untouched. Exit 1 with scenario/seed/first/repeat hash context.
- Pre-existing sentinel JSON SHA-256 remained `5a49cd2cff2dfdebb23089061f19fb15a843d96b6246f17d428a4f8c99556ca0`; MD remained `95869b7691f98f01e4d54cd1b0e68cb191d8486e6ad233f3e56eb283ec6e999b`; both byte-identical before/after.
- Static call-order proof: `_run_single`/`_run_matrix` call `_fail` and return on batch error before `_write_text`; no destructive cleanup was added.

The negative verification proves:

- exit code 1 with scenario/seed/hash context;
- no JSON/MD created or replaced for that invocation;
- pre-existing sentinel JSON/MD remain byte-identical;
- no destructive cleanup occurs.

## Full/inherited gates

- `py -3 tools/check_docs.py`: fresh exit 0 (6 docs, 0 mismatches, 0 gate omissions).
- `py -3 tools/check_status_freshness.py --threshold 0`: fresh command reports `combat_lab` stale by 1 commit because this candidate STATUS rewrite is uncommitted; coordinator commit of the five owned paths is required before the threshold-0 gate can pass.
- Fresh full GUT: 75 scripts, 2,570/2,570 tests, 30,385 assertions, exit 0, 117.289 s.
- Visual evidence and human acceptance are not claimed in this batch.

## Candidate file hashes

- `CONTRACT.md`: `6197fc4b8bb6d90715c2c7671f3979d9245352c0e93ef013161b0787f7b4549e`
- `STATUS.md`: `3617c4be56b6e25fcf6363e70e9e2ea0b7ef29575f4c037240cdc85f289ea3b3`
