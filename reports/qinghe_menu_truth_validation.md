# QINGHE-MENU-TRUTH-1 validation

## Baseline and scope

- Baseline commit: `e4d2da0dcb84138a4e90340dc614ed5541c2c81b`
- Baseline tree: `10c0bcaef063fde5a86f29d48f4afb64c2506412`
- Worktree: `E:\Documents\Dev\Jianghu-qinghe-living-town-playtest-1`
- Branch / PR: `codex/qinghe-living-town-playtest-1` / Draft PR #25
- Scope: reconcile the ordinary-save Continue copy, contract and tests with the already-shipped production handler.
  No runtime route, reducer, RNG stream, save schema, content ID, or README first-screen media changed.

## Exact finding

`SkeletonMain._on_continue_requested()` already loaded the latest valid save and routed to Qinghe Town. The visible
button and several historical comments/contracts still promised an immediate sparring battle. A real mouse probe
therefore returned to Town while the UI claimed it would consume HP. The engineering behavior was correct; the
player-facing contract was false.

## Correction and negative cases

- Continue now reads `返回清河镇（读档 · 镇内行动）`.
- Fresh New Game now tells the player it enters Qinghe Town first, matching the living-town production route.
- Production Continue remains load-save → Town; it does not call `_enter_battle`.
- The integration gate asserts Town and bit-identical `StateHash`, covering HP, inventory, battle record, seed and
  saved RNG cursors. Missing/corrupt/fallback-slot behavior remains under the existing fail-closed tests.
- The old menu battle assembler/entry point is explicitly documented and tested only as an internal historical
  regression helper. It is not presented as a current player route.

## Verification

- `check_gd.py` on four changed GDScript/test files: PASS (4/4).
- `check_rng.py` on the same files: PASS (0 violations).
- `check_lab_boundary.py` on the same files: PASS (0 violations).
- Focused menu GUT: PASS, 16/16 tests, 250 assertions.
- Focused Main GUT: PASS, 151/151 tests, 1073 assertions.
- Full GUT: PASS, 2625/2625 tests, 31447 assertions, 79 scripts, 115.618 seconds.
- Godot import: PASS. Full `check_gd` 158 files, `check_rng` 156 files, `check_lab_boundary` 78 files,
  `check_content` 232 content files, `check_project` 10 settings, `check_docs` and status freshness: all PASS.

This is an engineering/integration receipt, not polished presentation evidence. `HUMAN_ACCEPTANCE = NOT_RUN`.
