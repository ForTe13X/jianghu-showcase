<!-- 本文件是当前代码树的真实产物（换一条世界线的对照跑）。 -->

> # ⚠️ 头注（D-17c 补，2026-07-26）：**本页量的是一份运行时产不出来的状态，数字请勿再引用。**
>
> 写这份留档时 harness 的 `--seed` 只喂**世界流**，战斗种子另取 `next_seed`（新游戏恒从 1 起）。
> 于是 `--seed 6` 摆出来的是**「世界 6 + 首战 1」的嵌合体** —— 运行时两条线恒同源，
> **玩不出这一局**。（D-17a 之后运行时的首战种子 = 本局 run seed；D-17c 把 harness 也合并了过来。）
>
> **下面那两条 🔴 结论未必错 —— 重跑后确认它们仍然成立 —— 但每一个具体读数都换了：**
>
> | 结论 | 本页（嵌合体口径） | 重跑（合并口径） |
> |---|---|---|
> | `greedy_near` 跑满 60 天、气血净收支 0、净攒药 | 9 件 / 90 回血 | **8 件 / 80 回血** |
> | `hoard`（不吃药）死锁时攥着一把药 | 第 **11** 天，5 件 / 50 回血 | 第 **35** 天，**16 件 / 180 回血** |
> | `boss_rush` 判「免费生产（气血恒 120）」 | 第 0→40 天 +28 件、窗口内 1 场 | **逐值相同** |
>
> **重跑留档 → `reports/d17_loopsim_seed6.md`（请引用那一份）。**
> 跨 run seed 的分布 → `reports/d17_runseed_scan.md`。
>
> **`final_hash` 已因 D-17a 加顶层键 `run_seed` 而 rebase**，本页四条哈希都不再复现得出；
> D-17a 已机械比对确认那次改动 `NO BEHAVIOURAL DIFF`（哈希变、行为不变）。
> 本页与重跑之间的差异**不是**那次 rebase 造成的，是口径合并造成的（首战种子从 1 换成 6）。

> **这是 D-16 的对照跑**：`--loopsim --seed 6 --days 60 --policy all`，同样跑在**未经改动**的当前树上。
> 验收跑（`--seed 1`）那条世界线上四条策略全部第 2 天死锁、分不出高下，故另取一条能跑到底的世界线。
>
> **头号读数（三条，两条是坏消息）**：
> 1. **`greedy_near`（有药就吃）跑满 60 天，气血净收支恰好 0，还净攒下 9 件药 / 90 点回血。**
>    即**恢复品的掉落速率高于失血速率** —— 「hp 是整局的有限预算」在**药**这一层再次失效，
>    只不过这次抵消它的不是「下界 0」而是「掉落」。这是 D-13 之后仍然活着的那一半。
> 2. **`hoard`（不吃药）第 11 天死锁，死的时候手里攥着 5 件药 / 50 点回血。** 「囤积」不是策略是自杀 ——
>    这一条是**好消息**：D-13 之后，恢复通道从「可有可无」变成了必须走的那条路。
> 3. ⚠️ **`boss_rush` 被判「免费生产吸收态（气血恒 120）」**：第 0→40 天满血刷了 28 件东西，
>    期间只触发 1 场遭遇、而那一场**打赢且一滴血没掉**（120 → 120）。
>    **即：赢下一场仗的边际气血成本可以是 0。** 「出行会遭遇 → 遭遇扣血」这条链的最后一环，
>    在玩家碾压对手时**不成立** —— 这是本棒发现的、评审也没提到的新洞。
>    （它同时说明本 harness 的 `free_production` 判据仍偏松：1 场/40 天的样本量不足以断言「结构性」，
>    只能断言「这一段里打仗确实没花钱」。判据的收紧留给跨 seed 扫描。）

# skeleton_lab --loopsim 闭环长期模拟报告

> **它验证的是「我们政策下的长期净收益」，不是「单次动作的局部期望」**
> （外部对抗评审 2026-07-26 给出的纪律，见 `reports/codex_review_d_group.md` §④）。
> 模拟**驱动真实入口**（`move_to`/`can_scavenge`/`scavenge`/`can_act`/`world_battle_setup`/
> `battle_context`/`consume_deltas`/`LtLootLedger`/`Reducer.apply`），不重新实现游戏循环。

- world_seed: 6（世界流根种子；战斗种子仍取 `next_seed`，同运行时）
- days: 60
- policies: greedy_near, hoard, exploit_zero, boss_rush
- engine: 4.6.2-stable (official)
- 生成时间: 2026-07-26T10:28:40
- 耗时: 749 ms（含每条 policy 的二次确定性复跑）

## 确定性
- 每条 policy 同 seed 独立跑两遍，`final_hash` / 逐步日志 / 日终采样 / 战斗统计 / 吸收态判定逐位一致：**是**
  - `greedy_near`：`ce56d963bb261603fc4f70b49c95287475dd3a2c877e45f867174aa73db22d0b`
  - `hoard`：`b875f58f7673446d41beb271cae953735660124b265c642d15d2bd542ceddb6f`
  - `exploit_zero`：`d5905f98ed8bb51acc3cc5d07887c6c2fe9aa4093bfeaf3e43b48ac67f9edec8`
  - `boss_rush`：`67eed931c83ad16b96d1b68849bd161e7aa7b1aeb6c98b7731db9af47e43033b`

## 对比表（长期净收益）

| policy | 存活天数 | 吸收态 | 每天净物品 | 每天净气血 | 期望治疗库存 | 战斗（打/胜/负/脱离） | boss |
|---|---|---|---|---|---|---|---|
| `hoard` | 11 / 60（deadlock） | 死锁（第 11 天） | 1.272 | -10.909 | 5 件 / 回血 50 | 1 / 0 / 1 / 0 | 0 战 0 胜 |
| `greedy_near` | 60 / 60 | 无 | 1.100 | 0.000 | 9 件 / 回血 90 | 2 / 1 / 1 / 0 | 0 战 0 胜 |
| `boss_rush` | 60 / 60 | ⚠️ 免费生产（气血恒 120） | 0.700 | -0.983 | 10 件 / 回血 100 | 4 / 4 / 0 / 0 | 0 战 0 胜 |
| `exploit_zero` | 7 / 60（deadlock） | 死锁（第 7 天） | 0.285 | -17.142 | 1 件 / 回血 10 | 1 / 0 / 1 / 0 | 0 战 0 胜 |

> 「每天净物品/净气血」是**定点千分**折算（`值 × 1000 / 实际天数`，整数运算，硬约束 #3）。
> 「存活天数」= 实际推进到的 `current_day`；括号里是提前停下的原因。

## 判读

- **产出速率最高的是 `hoard`**（每天 1.272 件），它的气血账是每天 -10.909。
- ⚠️ **进入免费生产吸收态的策略：boss_rush** —— 这是设计缺陷，不是玩法：
  - `boss_rush`：第 0 → 40 天（40 天）气血恒为 **120**，物品净增 **28** 件（每天 0.700 件），窗口内零回血、**打过 1 场仗** —— 即这几场仗的边际气血成本合计为 **0**。
  **「等下去只会更好」的机制又回来了：损失不再随天数增长，而库存线性增长。**
- **撞上死锁吸收态的策略：hoard, exploit_zero**（连续 3 次动作一位状态都没改变）：
  - `hoard`：卡死在**第 11 天**，气血 0/120，被挡的动作是 `scavenge`（搜得 0 件）。
  - `exploit_zero`：卡死在**第 7 天**，气血 0/120，被挡的动作是 `scavenge`（搜得 0 件）。
- ⚠️ **后半程「不亏」的策略：greedy_near**（气血净变化 ≥0 且物品净增 >0）。
  这不是吸收态（气血允许振荡），但它是**同一个病在上一层**：
  若恢复品的掉落速率长期高于失血速率，「hp 是整局的有限预算」就再次失效 ——
  只不过这一次它是被**药**而不是被**下界 0** 抵消掉的。逐条读数见下方各 policy 的「后半程净收益」。

## 逐条 policy

### `greedy_near`

- 路线：farm=tile.qinghe.town ↔ tile.qinghe.bamboo_road · bleed=tile.qinghe.blackwind_foothill ↔ tile.qinghe.ruined_temple · boss=tile.qinghe.ruined_temple ↔ tile.qinghe.bamboo_road（**由真实网格算出，非硬编码**）
- 停止：days_reached（第 60 天，共 97 步）
- 气血：120 → 120（上限 120，累计失血 152）
- 行囊：66 件（搜刮 40 次得 80 件 · 服药 14 次 · 配装 3 次 · 参悟 0 次 · 改练 0 次）
- 战斗：触发 2 次遭遇（其中追捕 0）→ 实打 2 场（力竭挡下 0 · 装配失败 0），连败 0
- 已解锁 build：npc.qinghe.chen_yu（在练 `npc.qinghe.chen_yu`）
- 后半程净收益：气血 +0 · 物品 +36 → 不亏
- 吸收态判定：无（最长恒定窗口 37 天（需 ≥9）· 物品净增 46（需 >0）· 窗口内回血 42（需 =0）· 打过 1 场（需 ≥1））

### `hoard`

- 路线：farm=tile.qinghe.town ↔ tile.qinghe.bamboo_road · bleed=tile.qinghe.blackwind_foothill ↔ tile.qinghe.ruined_temple · boss=tile.qinghe.ruined_temple ↔ tile.qinghe.bamboo_road（**由真实网格算出，非硬编码**）
- 停止：deadlock（第 11 天，共 19 步）
- 气血：120 → 0（上限 120，累计失血 120）
- 行囊：14 件（搜刮 10 次得 14 件 · 服药 0 次 · 配装 2 次 · 参悟 0 次 · 改练 0 次）
- 战斗：触发 1 次遭遇（其中追捕 0）→ 实打 1 场（力竭挡下 0 · 装配失败 0），连败 1
- 已解锁 build：npc.qinghe.chen_yu（在练 `npc.qinghe.chen_yu`）
- 后半程净收益：气血 -120 · 物品 +4 → 在亏
- 吸收态判定：**死锁吸收态** —— 第 11 天气血 0/120，`scavenge` 被挡（搜得 0 件）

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
- 停止：days_reached（第 60 天，共 66 步）
- 气血：120 → 61（上限 120，累计失血 79）
- 行囊：42 件（搜刮 29 次得 44 件 · 服药 2 次 · 配装 4 次 · 参悟 2 次 · 改练 0 次）
- 战斗：触发 4 次遭遇（其中追捕 0）→ 实打 4 场（力竭挡下 0 · 装配失败 0），连败 0
- 已解锁 build：npc.qinghe.chen_yu, npc.qinghe.chen_yu.control, npc.qinghe.chen_yu.breakout_focus（在练 `npc.qinghe.chen_yu`）
- 后半程净收益：气血 -59 · 物品 +18 → 在亏
- 吸收态判定：**免费生产吸收态** —— 第 0→40 天（40 天）气血恒为 120、物品 +28、零回血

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
