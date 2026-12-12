# B02 stale disk conflict regression

Date: 2026-10-09
Project root: `godot/`
Source commit before this test: `34e8f98c3edaad6d545767c908177316811aba2f`

The Main regression plans a detached attempt, commits a valid world update through `SaveManager`, then tries to publish the stale attempt. It verifies the stale write is rejected without promoting state, consuming live RNG, rotating either save slot, or retaining the writer lock. A cold reload adopts the newer world, replans with the unchanged battle-stream seed, and publishes the pending attempt into that same save.

## Verification

Godot 4.6.2 / GUT 9.6.0 passed `test_skeleton_main.gd`: 200 tests, 1,858 assertions, 0 failures, 0 pending. The full console output is in [`gut_test_skeleton_main_20261009.log`](gut_test_skeleton_main_20261009.log); machine-readable details are in [`report.json`](report.json).

The test simulates an intervening SaveManager commit in-process. SaveManager's separate tests cover a live second-process writer lock; this run does not mount the B01 world route or resolve a realtime session checkpoint callback. Production entry remains blocked on authoritative alley portal and interior-wall geometry.
