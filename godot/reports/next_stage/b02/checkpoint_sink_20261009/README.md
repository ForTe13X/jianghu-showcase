# B02 disk-backed checkpoint sink

Date: 2026-10-09
Project root: `godot/`
Source commit before this change: `10a00135acba5b44d126b7a156ab965069372869`

`SkeletonMain` now exposes a checkpoint `Callable` bound to one pending battle ID. It validates the checkpoint against the active battle pins and player actor, rejects backward ticks, treats an identical payload as a no-write retry, updates the checkpoint sequence through the reducer, and commits through SaveManager compare-and-save. Storage failure leaves the prior checkpoint and in-memory state available for the exact retry.

## Verification

Godot 4.6.2 / GUT 9.6.0 passed `test_skeleton_main.gd`: 201 tests, 1,885 assertions, 0 failures, 0 pending. The [GUT log](gut_test_skeleton_main_20261009.log) and [machine-readable report](report.json) pin source hashes and scope.

The test uses codec-valid detached snapshots with synthetic tick values; it does not run a kernel tick or mount `RtBattleSession` through the sink. No RT world entry, settlement or reward path is connected. The alley portal and interior-wall geometry gate remains closed.
