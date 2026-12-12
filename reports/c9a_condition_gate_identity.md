# C9a · T2 条件门（target_has_status）· identity 证明

> combat_lab C9a：出手条件库 `ConditionRules` + `target_has_status` 条件门原语接进决策顺位。
> 本 stride **纯决策门原语、零内容、零 build 强度机制** → 既有 build 行为逐位不变。本报告记录 identity 证据；
> 全矩阵读数见基线 `reports/fix8_world_encounter_matrix.md`（本轮与其 bit-identical，不重复留档）。

## 为什么零变

- 新条件门只在 slot 有非空 `conditions` 时求值；**现有全部内容 loadout 的 conditions 均为空**（T1 纪律 +
  C9a 未加条件内容）→ 执行器 `_eval_skill_row` 的条件循环**零迭代** → 决策管线逐位不变。
- 条件对象表示从 `[str]` 升为 `[{kind,<param>}]` 是**零迁移**：空数组 `[]` round-trip 逐位相同，`to_dict`
  输出不变 → 无 golden/hash 扰动。
- 条件门不消费 RNG（纯查询）→ battle 流游标不偏移 → 命中/伤害掷骰读数不变。

## 实测（`--matrix --seed 1 --runs 300`，8/36 格，33 批次）

| 项 | 结果 |
|---|---|
| 九断言 | #1–#8 **通过** · #9 **实测**（与 fix8 基线逐行相同） |
| 不变量 ① 扫荡等价 | 1056/1056 抽检场 final_state_hash 一致 |
| 不变量 ② Action 溯源 | 234841/234841 decision 事件带 source/row_id/rule_fire |
| 不变量 ③ 推演同构 | 9900 场全经 `BattleSim.resolve_with` |
| DP2 收口硬门 | Pareto 支配检查 **通过** · 反制格门 **通过** · build 多样性（沿用基线，naive 未达为既有已知） |
| **identity diff** | 剥时间戳/耗时后逐行 diff `fix8_world_encounter_matrix.md` = **零差** |

## 七道门

check_gd（92 文件 0 失败）· check_rng（0）· check_lab_boundary（0）· check_content（0 · 47 SKIP）·
check_project（0）· GUT **1137/1137** · linter self-test 88。

## §0.5（build 强度台账）

C9a **不触发** §0.5：无新 build 强度机制（既有 build bit-identical 证）。控制链 build 的定价通道 + 失效格
分析归 **C9b**（内容落地时答）。
