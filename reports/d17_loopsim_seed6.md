<!-- 本文件是当前代码树的真实产物（原样输出），顶部头注为手写。 -->

> # 这是 `reports/d16_loopsim_seed6.md` 的**重跑**（口径合并后，D-17c）
>
> **为什么必须重跑**：D-16 那份里的 `--seed 6` 是**世界流 6 + 首战种子 1** 的**嵌合体** ——
> 运行时产不出这种状态（运行时两条线恒同源）。D-17c 把 harness 的 `--seed` 与运行时口径合并之后，
> `--seed 6` 才第一次是**一局玩家真能玩到的游戏**：一个 run seed 恰好落在 6 的玩家按下「新游戏」
> 会得到的那一局，逐位相同。
>
> **产出条件**：HEAD **`7a04d61`**（D-18 已合入），树上只有 D-17c 自己的四个文件。
> **确定性**：另跑一个**独立进程**同 `--seed 6`，两份 JSON 除 `generated_at`/`elapsed_ms` 外**逐位相同**。
>
> **D-18 合入的影响（本页是本棒唯一被它改动的读数）**：四条 policy 里 `exploit_zero` 的 `final_hash`
> 从 `7dc41e5e…` 变成 `7f2f38e1…`，**其余三条逐位不变、四条的行为读数一位没变**。
> 原因可查：D-18 让 `new_game()` 预先把出生格邻居（竹林道）从 `unknown` 提到 `rough`，
> 而 `exploit_zero` **一步也没在竹林道落脚**（实测轨迹：镇上搜刮 → 配剑 → 一口气走到黑风寨（7 天）
> → 撞遭遇打输 → 0 血死锁），于是那一档活到了终局。别的策略第一步就走竹林道、到达即提 `known`，覆盖掉了它。
>
> ## D-16 那两条 🔴 结论：**都还成立，但数字全变了**
>
> | 结论 | D-16（嵌合体口径） | 本次（合并口径） | 还成立吗 |
> |---|---|---|---|
> | `greedy_near`（有药就吃）跑满 60 天、气血净收支 0 | 60 天，净 0，攒下 **9 件 / 90 回血** | 60 天，净 **0**，攒下 **8 件 / 80 回血** | ✅ **成立**（数字换了，形状没换） |
> | `hoard`（不吃药）死锁时手里攥着一把药 | 第 **11** 天死锁，**5 件 / 50 回血** | 第 **35** 天死锁，**16 件 / 180 回血** | ✅ **成立，而且更刺眼**（囤了 180 点回血却渴死） |
> | `boss_rush` 被判「免费生产吸收态（气血恒 120）」 | 第 0→40 天满血刷 28 件，窗口内 **1 场**遭遇打赢零失血 | 第 0→40 天满血刷 **28** 件，窗口内 **1 场** | ✅ **成立**（这一条逐值相同 —— 那 40 天里世界流没被 run seed 换掉走法） |
>
> **⚠️ 请引用本页的数字，不要再引用 D-16 那份 seed 6 的数字。**
> D-16 那份的**结论**没被推翻，但它的每一个具体读数都来自一份运行时不存在的状态。
>
> **一条本次新出现的读数**：`boss_rush` 终局气血 61 → **70**、服药 2 → **12** 次、行囊 42 → **32** 件。
> 即合并口径下它打的仗更疼、吃的药更多 —— 但**吸收态判定一位没变**，因为那 40 天的窗口在两种口径下
> 都只触发了 1 场遭遇。**这正说明 `free_production` 判据仍偏松**（1 场/40 天撑不起「结构性」这个词，
> D-16 自己也这么记的）；收紧它要靠跨 seed 扫描的样本量，见 `reports/d17_runseed_scan.md`。

---

以下是 `--loopsim` 自己产出的原文（未经编辑）。

# skeleton_lab --loopsim 闭环长期模拟报告

> **它验证的是「我们政策下的长期净收益」，不是「单次动作的局部期望」**
> （外部对抗评审 2026-07-26 给出的纪律，见 `reports/codex_review_d_group.md` §④）。
> 模拟**驱动真实入口**（`move_to`/`can_scavenge`/`scavenge`/`can_act`/`world_battle_setup`/
> `battle_context`/`consume_deltas`/`LtLootLedger`/`Reducer.apply`），不重新实现游戏循环。

- run_seed: 6（**本局的种子**：世界流的根 **与** 首战种子共用它，同运行时；
  逐场战斗种子仍取 `next_seed` = `run_seed + battles_fought`）
- days: 60
- policies: greedy_near, hoard, exploit_zero, boss_rush
- engine: 4.6.2-stable (official)
- 生成时间: 2026-07-26T12:36:45
- 耗时: 1148 ms（含每条 policy 的二次确定性复跑）

## 确定性
- 每条 policy 同 seed 独立跑两遍，`final_hash` / 逐步日志 / 日终采样 / 战斗统计 / 吸收态判定逐位一致：**是**
  - `greedy_near`：`063e684adba2e7a8474e60afa494e9049c9d9a25cf953050f29defad45ca0666`
  - `hoard`：`f66eea866cf5d2d89476ef8f108d46ce5981428b95af7ca77a551c3aa5f5865b`
  - `exploit_zero`：`7f2f38e1863f3f6becfe80d1d4d9861eda798092705d02f64416ca4af384459b`
  - `boss_rush`：`cce5b8b4a527f7b24571622fa5927a662ab5b0a444c0e5b05419f58e292f61ae`

## 对比表（长期净收益）

| policy | 存活天数 | 吸收态 | 每天净物品 | 每天净气血 | 期望治疗库存 | 战斗（打/胜/负/脱离） | boss |
|---|---|---|---|---|---|---|---|
| `hoard` | 35 / 60（deadlock） | 死锁（第 35 天） | 1.314 | -3.428 | 16 件 / 回血 180 | 2 / 1 / 1 / 0 | 0 战 0 胜 |
| `greedy_near` | 60 / 60 | 无 | 1.083 | 0.000 | 8 件 / 回血 80 | 2 / 2 / 0 / 0 | 0 战 0 胜 |
| `boss_rush` | 60 / 60 | ⚠️ 免费生产（气血恒 120） | 0.533 | -0.833 | 0 件 / 回血 0 | 4 / 3 / 1 / 0 | 0 战 0 胜 |
| `exploit_zero` | 7 / 60（deadlock） | 死锁（第 7 天） | 0.285 | -17.142 | 1 件 / 回血 10 | 1 / 0 / 1 / 0 | 0 战 0 胜 |

> 「每天净物品/净气血」是**定点千分**折算（`值 × 1000 / 实际天数`，整数运算，硬约束 #3）。
> 「存活天数」= 实际推进到的 `current_day`；括号里是提前停下的原因。

## 判读

- **产出速率最高的是 `hoard`**（每天 1.314 件），它的气血账是每天 -3.428。
- ⚠️ **进入免费生产吸收态的策略：boss_rush** —— 这是设计缺陷，不是玩法：
  - `boss_rush`：第 0 → 40 天（40 天）气血恒为 **120**，物品净增 **28** 件（每天 0.700 件），窗口内零回血、**打过 1 场仗** —— 即这几场仗的边际气血成本合计为 **0**。
  **「等下去只会更好」的机制又回来了：损失不再随天数增长，而库存线性增长。**
- **撞上死锁吸收态的策略：hoard, exploit_zero**（连续 3 次动作一位状态都没改变）：
  - `hoard`：卡死在**第 35 天**，气血 0/120，被挡的动作是 `scavenge`（搜得 0 件）。
  - `exploit_zero`：卡死在**第 7 天**，气血 0/120，被挡的动作是 `scavenge`（搜得 0 件）。
- ⚠️ **后半程「不亏」的策略：greedy_near**（气血净变化 ≥0 且物品净增 >0）。
  这不是吸收态（气血允许振荡），但它是**同一个病在上一层**：
  若恢复品的掉落速率长期高于失血速率，「hp 是整局的有限预算」就再次失效 ——
  只不过这一次它是被**药**而不是被**下界 0** 抵消掉的。逐条读数见下方各 policy 的「后半程净收益」。

## 逐条 policy

### `greedy_near`

- 路线：farm=tile.qinghe.town ↔ tile.qinghe.bamboo_road · bleed=tile.qinghe.blackwind_foothill ↔ tile.qinghe.ruined_temple · boss=tile.qinghe.ruined_temple ↔ tile.qinghe.bamboo_road（**由真实网格算出，非硬编码**）
- 停止：days_reached（第 60 天，共 98 步）
- 气血：120 → 120（上限 120，累计失血 157）
- 行囊：65 件（搜刮 40 次得 80 件 · 服药 15 次 · 配装 3 次 · 参悟 0 次 · 改练 0 次）
- 战斗：触发 2 次遭遇（其中追捕 0）→ 实打 2 场（力竭挡下 0 · 装配失败 0），连败 0
- 已解锁 build：npc.qinghe.chen_yu（在练 `npc.qinghe.chen_yu`）
- 后半程净收益：气血 +0 · 物品 +30 → 不亏
- 吸收态判定：无（最长恒定窗口 48 天（需 ≥9）· 物品净增 54（需 >0）· 窗口内回血 97（需 =0）· 打过 1 场（需 ≥1））

### `hoard`

- 路线：farm=tile.qinghe.town ↔ tile.qinghe.bamboo_road · bleed=tile.qinghe.blackwind_foothill ↔ tile.qinghe.ruined_temple · boss=tile.qinghe.ruined_temple ↔ tile.qinghe.bamboo_road（**由真实网格算出，非硬编码**）
- 停止：deadlock（第 35 天，共 51 步）
- 气血：120 → 0（上限 120，累计失血 120）
- 行囊：46 件（搜刮 26 次得 46 件 · 服药 0 次 · 配装 2 次 · 参悟 0 次 · 改练 0 次）
- 战斗：触发 2 次遭遇（其中追捕 0）→ 实打 2 场（力竭挡下 0 · 装配失败 0），连败 1
- 已解锁 build：npc.qinghe.chen_yu（在练 `npc.qinghe.chen_yu`）
- 后半程净收益：气血 -54 · 物品 +20 → 在亏
- 吸收态判定：**死锁吸收态** —— 第 35 天气血 0/120，`scavenge` 被挡（搜得 0 件）

### `exploit_zero`

- 路线：farm=tile.qinghe.town ↔ tile.qinghe.bamboo_road · bleed=tile.qinghe.blackwind_foothill ↔ tile.qinghe.ruined_temple · boss=tile.qinghe.ruined_temple ↔ tile.qinghe.bamboo_road（**由真实网格算出，非硬编码**）
- 停止：deadlock（第 7 天，共 6 步）
- 气血：120 → 0（上限 120，累计失血 120）
- 行囊：2 件（搜刮 4 次得 2 件 · 服药 0 次 · 配装 1 次 · 参悟 0 次 · 改练 0 次）
- 战斗：触发 1 次遭遇（其中追捕 0）→ 实打 1 场（力竭挡下 0 · 装配失败 0），连败 1
- 已解锁 build：npc.qinghe.chen_yu（在练 `npc.qinghe.chen_yu`）
- 后半程净收益：气血 +0 · 物品 +0 → 在亏
- 吸收态判定：**死锁吸收态** —— 第 7 天气血 0/120，`scavenge` 被挡（搜得 0 件）

### `boss_rush`

- 路线：farm=tile.qinghe.town ↔ tile.qinghe.bamboo_road · bleed=tile.qinghe.blackwind_foothill ↔ tile.qinghe.ruined_temple · boss=tile.qinghe.ruined_temple ↔ tile.qinghe.bamboo_road（**由真实网格算出，非硬编码**）
- 停止：days_reached（第 60 天，共 76 步）
- 气血：120 → 70（上限 120，累计失血 170）
- 行囊：32 件（搜刮 29 次得 44 件 · 服药 12 次 · 配装 4 次 · 参悟 2 次 · 改练 0 次）
- 战斗：触发 4 次遭遇（其中追捕 0）→ 实打 4 场（力竭挡下 0 · 装配失败 0），连败 0
- 已解锁 build：npc.qinghe.chen_yu, npc.qinghe.chen_yu.control, npc.qinghe.chen_yu.breakout_focus（在练 `npc.qinghe.chen_yu`）
- 后半程净收益：气血 -50 · 物品 +8 → 在亏
- 吸收态判定：**免费生产吸收态** —— 第 0→40 天（40 天）气血恒为 120、物品 +28、零回血

## 这个 harness 看不见什么（诚实边界）

- **只有四条写死的策略**：它证明「这四条里哪条最优」，不证明「不存在更优的第五条」。
  真正的最优解搜索需要策略空间上的求解，本 harness 没有做。
- **单条 run seed 的单次轨迹**：换一条 `--seed` 结论可能变（遭遇与战斗都是掷骰的）。
  它给的是「这条政策在**这一局**上的长期账」，不是期望值 —— 期望值要 `--seeds a..b[:step]` 扫一段
  （D-17c 起有了；⚠ 相邻种子不是独立样本，见那份报告顶部的告示）。
- **不看 UI 与信息可得性**：玩家能不能**看出**该走哪条策略，本 harness 一个字都没测。
- **不看叙事/乐趣**：产出速率最高 ≠ 好玩。
- **零磁盘副作用 = 不测存档往返**：读档续玩的游标续接由 `world_sim_runner` 与单测覆盖，不在此。
- **「继续」那条路径不在循环里**：`_on_continue_requested` 仍是「读档 → 打一场演武 → 扣血」，
  是 D-15 之后唯一的菜单战斗入口。本 harness 模拟的是**「新游戏 → 世界」**那条 ——
  **D-15 起它正是真实主入口**（新游戏直接落世界屏、满血 `hp_max`、`next_seed` = **本局的 run seed**，
  D-17a 之前那里恒是 `BASE_SEED`），故下面的读数是玩家真会遇到的，不是 harness 自己挑的一个方便起点。
  **唯一的差别是 run seed 从哪儿来**：运行时读一次时钟，这里由 `--seed` 显式给 —— 换句话说
  这份留档量的是「一局玩家真能玩到的游戏」，而不是 D-17c 之前那种「世界 N + 首战 1」的嵌合体。
- **战斗内部一个字都没看**：本 harness 只读 `report.result` 与 `outcome`，不问「为什么输」。
  一场仗是被秒杀还是缠斗到最后一回合，在这里是同一个 `lose`。要那一层去 combat 的 `--sim`。
