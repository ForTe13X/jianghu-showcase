# AR1 —— 第一次出行失败不再偷走 world 游标

> 2026-08-04 integrator handoff。基线 HEAD：`7ed7184ae01647be50e7f26e4f36c43b99f84726`。

## 事故

`RngService.snapshot_cursors()` 只包含已实例化的命名流。新游戏第一次出行时，`world` 流要到
`TravelResolver.travel()` 内部才首次创建。如果 travel 掷完遭遇后，后续 `ClLawSim.day_tick`
因坏 state fail-loud，旧实现拿着一份空快照回滚：玩法 state 回到起点，world 游标却已前进。
Main 随后无条件 `_persist()`，会把「旧 state + 新游标」写进同一份档；重试同一步会得到不同随机。

## 修正与明示代价

`SkeletonGameState.move_to()` 在拍快照前先调一次 `rng.stream("world")`。这只派生流，不推进游标；
因此后续任一 bail 都能把 world 恢复到派生起点。明示代价是：首次尝试移动若失败，落盘形状从
`world_rng_cursors: {}` 变成含一个「停在起点」的 `world` 记录。两者字节不同，但恢复后的未来随机序列逐位等价。

## 边界与验收

- AR1 product delta：`godot/labs/skeleton_lab/game_state.gd`。
- 单元钉：`test_move_to_failure_rolls_back_world_cursor_on_pristine_rng`，覆盖失败回滚、重试 encounter 与 fresh baseline 一致、全流指纹一致。
- 集成钉：`test_failed_first_move_persists_rollback_cursor_and_reload_retry_matches_fresh`，覆盖 Main 无条件落盘、杀实例、读盘、修复坏输入、重试与 fresh baseline 对齐。
- 窄测：`test_game_state` **132/132**；`test_skeleton_main` **133/133**；`check_gd` **125 文件 / 0 失败**。
- 本修正不新增 RNG 流、不改 seed 或掷骰次数、不改 save schema/version；只让既有 `world` 流进入快照覆盖面。

Integrator 已在 preflight 文档修正后跑完 full GUT：**2354/2354，exit 0**。七道 Python gate 与 `--import` 的最终结果记录在 Round 10 stride ledger；窄测不冒充整树验收。
