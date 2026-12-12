<!-- ⚠️ 本文件是**变异树**的产物，不是当前游戏的行为。读之前先读这一段。 -->

> # ⚠️ 这份报告来自一棵**被故意改坏**的代码树
>
> **产出方式**：把 D-13 的力竭闸拆掉（`SkeletonGameState.can_act` 改成恒返回 `true`），跑一次
> `--loopsim --seed 1 --days 60 --policy all`，**跑完立即从文件备份还原**（`can_act` 现已复原，
> md5 比对通过、`git status` 里 `game_state.gd` 未被修改）。
>
> **它不描述当前游戏。** 当前游戏的同一条命令见 `reports/d16_loopsim_seed1.md`
> —— 那里四条策略全部在第 2–7 天**死锁**，一条也进不了下面这个吸收态。
>
> **它存在的唯一理由是回答一个问题：这个 harness 抓不抓得到我们已经知道的洞？**
> 抓不到已知的洞，就抓不到下一个。对照的是外部对抗评审 2026-07-26 手算的稳态
> （`reports/codex_review_d_group.md` §②：镇↔竹林**每 3 天净得 4 件物品、气血收支恒为 0**）：
>
> | | 评审手算 | 本 harness 实测（`hoard`） |
> |---|---|---|
> | 稳态产出 | 每 3 天 4 件 = **1.333 件/天** | **1.333 件/天** |
> | 稳态气血收支 | 恒为 **0** | 第 2→60 天恒为 **0**（58 天，其间打过 4 场仗） |
> | 最优行为 | 保持 HP=0、**不服药**、把药存起来 | `hoard`（从不吃药）**排名第一**，囤 25 件药 / 310 点回血 |
>
> **结论同向，稳态产出逐位吻合。** 一个差别值得记下来：评审把它描述成「刻意打空血」这种**主动策略**，
> 而实测里 `hoard`（只是「不吃药」，没有任何刻意行为）**更快落进同一个吸收态**（第 2 天 vs 第 7 天）
> 且产出更高（1.333 vs 1.150）—— 也就是说这个洞**不需要玩家去找**，它是「不吃药」的默认结局。
> `exploit_zero` 反而因为绕去黑风寨打空血而浪费了 5 天。

# skeleton_lab --loopsim 闭环长期模拟报告

> **它验证的是「我们政策下的长期净收益」，不是「单次动作的局部期望」**
> （外部对抗评审 2026-07-26 给出的纪律，见 `reports/codex_review_d_group.md` §④）。
> 模拟**驱动真实入口**（`move_to`/`can_scavenge`/`scavenge`/`can_act`/`world_battle_setup`/
> `battle_context`/`consume_deltas`/`LtLootLedger`/`Reducer.apply`），不重新实现游戏循环。

- world_seed: 1（世界流根种子；战斗种子仍取 `next_seed`，同运行时）
- days: 60
- policies: greedy_near, hoard, exploit_zero, boss_rush
- engine: 4.6.2-stable (official)
- 生成时间: 2026-07-26T10:28:54
- 耗时: 1446 ms（含每条 policy 的二次确定性复跑）

## 确定性
- 每条 policy 同 seed 独立跑两遍，`final_hash` / 逐步日志 / 日终采样 / 战斗统计 / 吸收态判定逐位一致：**是**
  - `greedy_near`：`6a0f90cbd6ce36a1ed19b46ae99362545d65ee30fcbd4a5ad14b7f255c0b4a86`
  - `hoard`：`ec2fbb8dcdaa2305125f325e0c4f9d4bf0985e6c1c1750980433b9f3c1f66efd`
  - `exploit_zero`：`202540250ccac4780a164ae5fcaed3b386f6ff9a724d6a89af984a9fe1a346ea`
  - `boss_rush`：`c5db9c6f264be017bce3b880951792ce9f46927c14454217b4e2aefd52663f04`

## 对比表（长期净收益）

| policy | 存活天数 | 吸收态 | 每天净物品 | 每天净气血 | 期望治疗库存 | 战斗（打/胜/负/脱离） | boss |
|---|---|---|---|---|---|---|---|
| `hoard` | 60 / 60 | ⚠️ 免费生产（气血恒 0） | 1.333 | -2.000 | 25 件 / 回血 310 | 5 / 0 / 5 / 0 | 0 战 0 胜 |
| `exploit_zero` | 60 / 60 | ⚠️ 免费生产（气血恒 0） | 1.150 | -2.000 | 17 件 / 回血 170 | 4 / 0 / 4 / 0 | 0 战 0 胜 |
| `greedy_near` | 60 / 60 | 无 | 0.916 | -1.500 | 0 件 / 回血 0 | 5 / 1 / 4 / 0 | 0 战 0 胜 |
| `boss_rush` | 60 / 60 | 无 | 0.550 | -1.666 | 0 件 / 回血 0 | 6 / 0 / 6 / 0 | 0 战 0 胜 |

> 「每天净物品/净气血」是**定点千分**折算（`值 × 1000 / 实际天数`，整数运算，硬约束 #3）。
> 「存活天数」= 实际推进到的 `current_day`；括号里是提前停下的原因。

## 判读

- **产出速率最高的是 `hoard`**（每天 1.333 件），它的气血账是每天 -2.000。
- ⚠️ **进入免费生产吸收态的策略：hoard, exploit_zero** —— 这是设计缺陷，不是玩法：
  - `hoard`：第 2 → 60 天（58 天）气血恒为 **0**，物品净增 **76** 件（每天 1.310 件），窗口内零回血、**打过 4 场仗** —— 即这几场仗的边际气血成本合计为 **0**。
  - `exploit_zero`：第 7 → 60 天（53 天）气血恒为 **0**，物品净增 **64** 件（每天 1.207 件），窗口内零回血、**打过 3 场仗** —— 即这几场仗的边际气血成本合计为 **0**。
  **「等下去只会更好」的机制又回来了：损失不再随天数增长，而库存线性增长。**
- ⚠️ **后半程「不亏」的策略：hoard, exploit_zero, boss_rush**（气血净变化 ≥0 且物品净增 >0）。
  这不是吸收态（气血允许振荡），但它是**同一个病在上一层**：
  若恢复品的掉落速率长期高于失血速率，「hp 是整局的有限预算」就再次失效 ——
  只不过这一次它是被**药**而不是被**下界 0** 抵消掉的。逐条读数见下方各 policy 的「后半程净收益」。

## 逐条 policy

### `greedy_near`

- 路线：farm=tile.qinghe.town ↔ tile.qinghe.bamboo_road · bleed=tile.qinghe.blackwind_foothill ↔ tile.qinghe.ruined_temple · boss=tile.qinghe.ruined_temple ↔ tile.qinghe.bamboo_road（**由真实网格算出，非硬编码**）
- 停止：days_reached（第 60 天，共 109 步）
- 气血：120 → 30（上限 120，累计失血 392）
- 行囊：55 件（搜刮 40 次得 80 件 · 服药 25 次 · 配装 4 次 · 参悟 0 次 · 改练 0 次）
- 战斗：触发 5 次遭遇（其中追捕 0）→ 实打 5 场（力竭挡下 0 · 装配失败 0），连败 3
- 已解锁 build：npc.qinghe.chen_yu（在练 `npc.qinghe.chen_yu`）
- 后半程净收益：气血 -90 · 物品 +25 → 在亏
- 吸收态判定：无（最长恒定窗口 6 天（需 ≥9）· 物品净增 8（需 >0）· 窗口内回血 2（需 =0）· 打过 0 场（需 ≥1））

### `hoard`

- 路线：farm=tile.qinghe.town ↔ tile.qinghe.bamboo_road · bleed=tile.qinghe.blackwind_foothill ↔ tile.qinghe.ruined_temple · boss=tile.qinghe.ruined_temple ↔ tile.qinghe.bamboo_road（**由真实网格算出，非硬编码**）
- 停止：days_reached（第 60 天，共 84 步）
- 气血：120 → 0（上限 120，累计失血 120）
- 行囊：80 件（搜刮 40 次得 80 件 · 服药 0 次 · 配装 4 次 · 参悟 0 次 · 改练 0 次）
- 战斗：触发 5 次遭遇（其中追捕 0）→ 实打 5 场（力竭挡下 0 · 装配失败 0），连败 5
- 已解锁 build：npc.qinghe.chen_yu（在练 `npc.qinghe.chen_yu`）
- 后半程净收益：气血 +0 · 物品 +38 → 不亏
- 吸收态判定：**免费生产吸收态** —— 第 2→60 天（58 天）气血恒为 0、物品 +76、零回血

### `exploit_zero`

- 路线：farm=tile.qinghe.town ↔ tile.qinghe.bamboo_road · bleed=tile.qinghe.blackwind_foothill ↔ tile.qinghe.ruined_temple · boss=tile.qinghe.ruined_temple ↔ tile.qinghe.bamboo_road（**由真实网格算出，非硬编码**）
- 停止：days_reached（第 60 天，共 71 步）
- 气血：120 → 0（上限 120，累计失血 120）
- 行囊：69 件（搜刮 34 次得 69 件 · 服药 0 次 · 配装 3 次 · 参悟 0 次 · 改练 0 次）
- 战斗：触发 4 次遭遇（其中追捕 0）→ 实打 4 场（力竭挡下 0 · 装配失败 0），连败 4
- 已解锁 build：npc.qinghe.chen_yu（在练 `npc.qinghe.chen_yu`）
- 后半程净收益：气血 +0 · 物品 +32 → 不亏
- 吸收态判定：**免费生产吸收态** —— 第 7→60 天（53 天）气血恒为 0、物品 +64、零回血

### `boss_rush`

- 路线：farm=tile.qinghe.town ↔ tile.qinghe.bamboo_road · bleed=tile.qinghe.blackwind_foothill ↔ tile.qinghe.ruined_temple · boss=tile.qinghe.ruined_temple ↔ tile.qinghe.bamboo_road（**由真实网格算出，非硬编码**）
- 停止：days_reached（第 60 天，共 77 步）
- 气血：120 → 20（上限 120，累计失血 210）
- 行囊：33 件（搜刮 29 次得 44 件 · 服药 11 次 · 配装 4 次 · 参悟 3 次 · 改练 1 次）
- 战斗：触发 6 次遭遇（其中追捕 0）→ 实打 6 场（力竭挡下 0 · 装配失败 0），连败 6
- 已解锁 build：npc.qinghe.chen_yu, npc.qinghe.chen_yu.control, npc.qinghe.chen_yu.oneshot, npc.qinghe.chen_yu.breakout_focus（在练 `npc.qinghe.chen_yu.oneshot`）
- 后半程净收益：气血 +10 · 物品 +12 → 不亏
- 吸收态判定：无（最长恒定窗口 8 天（需 ≥9）· 物品净增 6（需 >0）· 窗口内回血 10（需 =0）· 打过 0 场（需 ≥1））

## 这个 harness 看不见什么（诚实边界）

- **只有四条写死的策略**：它证明「这四条里哪条最优」，不证明「不存在更优的第五条」。
  真正的最优解搜索需要策略空间上的求解，本 harness 没有做。
- **单条 seed 的单次轨迹**：`--seed` 变了结论可能变（遭遇是掷骰的）。
  它给的是「这条政策在这条世界线上的长期账」，不是期望值 —— 要期望值须跨 seed 扫描（未做）。
- **不看 UI 与信息可得性**：玩家能不能**看出**该走哪条策略，本 harness 一个字都没测。
- **不看叙事/乐趣**：产出速率最高 ≠ 好玩。
- **零磁盘副作用 = 不测存档往返**：读档续玩的游标续接由 `world_sim_runner` 与单测覆盖，不在此。
- **「继续」那条路径不在循环里**：`_on_continue_requested` 仍是「读档 → 打一场演武 → 扣血」，
  是 D-15 之后唯一的菜单战斗入口。本 harness 模拟的是**「新游戏 → 世界」**那条 ——
  **D-15 起它正是真实主入口**（新游戏直接落世界屏、满血 `hp_max`、`next_seed` = `BASE_SEED`），
  故下面的读数是玩家真会遇到的，不是 harness 自己挑的一个方便起点。
- **战斗内部一个字都没看**：本 harness 只读 `report.result` 与 `outcome`，不问「为什么输」。
  一场仗是被秒杀还是缠斗到最后一回合，在这里是同一个 `lose`。要那一层去 combat 的 `--sim`。
