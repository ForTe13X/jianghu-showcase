<!-- 本文件是当前代码树的真实产物（验收命令的原样输出）。 -->

> # ⚠️ 头注（D-17c 补，2026-07-26）：**下面第 13–15 行那句话已经过时了。**
>
> 原文（本页「单条 seed 不是期望值……」那一段）说：
>
> > 「`--seed` 只改『什么时候撞上遭遇』，**改不了第一场战斗的种子**（战斗种子取 `next_seed`，
> > 新游戏恒从 1 起）。故『第一次撞上竹林道埋伏必败』在**每条**世界线上都成立。」
>
> **它在写下的那一刻是对的，现在两边都不成立了**，分两步失效：
>
> - **D-17a（`42066ea`）之后对真实游玩不再成立**：`run_seed` 成了 `GameState` 的一等输入，
>   「新游戏」会读一次时钟注入它，而 `new_game(run_seed)` 用它播 `next_seed` —— **首战种子 = 本局 run seed**。
> - **D-17c（本头注）之后对 harness 也不成立**：`loop_sim_runner` 的 `--seed` 已与运行时口径合并
>   （`new_game(run_seed)` + 世界流的根取 `run_seed(state)`），故 `--seed` 换的是**整整一局**。
>
> **本页其余读数仍然有效，且仍然是最该读的那一份** —— 它记的是 `run_seed = 1` 这一条世界线，
> 而 **1 恰好就是 D-17a 之前所有人共用的那一条**。换句话说：本页 = 「D-17 之前每个玩家的每一局」。
> 跨 run seed 之后它变成 29 条里的**一条**（最坏的那条：第 2 天死锁）——
> 分布见 **`reports/d17_runseed_scan.md`**（29 条里 21 条仍进死锁，中位数 41 天）。
>
> **`final_hash` 已因 D-17a 加顶层键 `run_seed` 而 rebase**（本页四条哈希都不再复现得出）。
> **行为读数一位没变** —— D-17a 已机械比对确认 `NO BEHAVIOURAL DIFF`；D-17c 复跑
> `--seed 1 --days 60 --policy greedy_near` 同样是「第 2 天死锁、1 战 0 胜 1 负、行囊 2 件」。

> # 🔴 头注之二（X5C 补，2026-07-29）：**「判读」段有两条阴性结论，其实是判据根本没起判。**
>
> 涉及本页 [判读](#判读) 段的两行（下方原文处已就地标注）。**核实过的事实**，不是转述审计：
>
> - `loop_sim_runner.gd:193` 定 `FREE_CYCLE_MIN_DAYS = 9`，`detect_free_production`（`:1607`）要求
>   **连续 ≥9 天 hp 恒定 ∧ 物品严格增长 ∧ 窗口内零回血 ∧ 至少打过一场仗**（`:1639`）。
>   本页四条策略分别在第 **2 / 2 / 4 / 7** 天死锁 —— **9 天的窗口在 7 天的轨迹上凑不出来**。
> - 更硬的一条：两种吸收态**互斥且 `deadlock` 优先**（`:488-489` 是
>   `if absorbing.kind == "none": absorbing = detect_free_production(samples)`），四条全部先判 `deadlock`
>   而 break —— **`detect_free_production` 在这一跑里一次都没被调用**。
> - 而报告里那句「没有任何策略进入免费生产吸收态」，是 `:2204-2207` 在 `free_riders` 为空时
>   **无条件渲染**的模板文本；`free_riders` 只从 `absorbing == "free_production"` 收名单（`:1714`）。
>   **空名单 = 没判过，与「判过了，没有」在数据结构上完全同形。**
>
> 所以那一行不是阴性结论，是**无从起判**。而且本页压根不存在任何「持续产出的策略」可供它下结论 ——
> 四条各只搜刮到 **2 件**物品、各只打 **1 场**仗（全败）。**阶段 D 的形状是否成立，本页既不能证实也不能证伪。**
> 第二行「没有任何策略在后半程『不亏』」同病（`:2237` 的同型无条件模板）：所谓「后半程」在这四条里是
> 第 1–2 天（`exploit_zero` 第 4–7 天），且逐条读数写着「气血 +0 · 物品 +0」—— 尾段气血没有继续掉，
> 是因为它**已经冻结在 0 且一切动作被挡**，不是「代价仍在单调累积」。
>
> **要判它得去跑得满的那两份**：[`reports/d16_loopsim_seed1_no_d13_gate.md`](d16_loopsim_seed1_no_d13_gate.md)
> （拆掉力竭闸，判出 2 条）与 [`reports/d16_loopsim_seed6.md`](d16_loopsim_seed6.md)（换世界线，判出
> `boss_rush`）—— 那两份里判据真的起判了，而且判出来了。
>
> **代码侧还没修**（本棒不持有 `loop_sim_runner.gd`，它正被另一棒改动）：报告渲染**目前分不出**
> 「通过」与「未起判」两档 —— `rank_policies` 只回一个名字列表，没有任何「判据可评估性」的数据被带到渲染层。
> 修法与本棒给不变量③ 做的是同一个：**给这条『好消息』分支加判据可用性前置**（最长恒定窗口 <
> `FREE_CYCLE_MIN_DAYS`、或 `detect_free_production` 因 `deadlock` 优先而根本没跑 → 渲染成「未起判/数据不足」
> 而不是阴性结论），`net_nonnegative_tail` 的「后半程」同理需要一个最短尾段长度前置。详见
> combat_lab `STATUS.md`「下次建议」与 [`reports/x5_overclaim_audit.md`](x5_overclaim_audit.md) M8。

> **这是 D-16 的验收跑**：`--loopsim --seed 1 --days 60 --policy all`，跑在**未经改动**的当前树上。
>
> **头号读数**：四条策略**全部在第 2–7 天死锁**。出城第一步撞上竹林道埋伏（战斗种子 = `next_seed` = 1，
> 这一场是已知的必败场，`test_skeleton_main` 也是靠它旁边的 seed 6 才凑出一条「玩家活着走出来」的用例），
> 气血 120 → 0；此后 D-13 的力竭闸把出行/搜刮/迎战全挡住，而行囊里没有药。
> **也就是说：在这条世界线上，「长期经济」根本没机会发生 —— 玩家在第 2 天就没有任何合法动作了。**
>
> **D-15 之后这就是主入口的真实基线**：「新游戏」现在直接落世界屏（满血 120、`next_seed` = 1），
> 正是本 harness 模拟的起点。这不是 harness 挑了个方便的假设。
>
> **单条 seed 不是期望值，但这一条的坏消息比看上去更普遍**：`--seed` 只改「什么时候撞上遭遇」，
> **改不了第一场战斗的种子**（战斗种子取 `next_seed`，新游戏恒从 1 起）。故「第一次撞上竹林道埋伏必败」
> 在**每条**世界线上都成立，变的只是它发生在第几天、以及在此之前攒到了多少药。
>
> 旁证两条：
> - 同一条命令在**拆掉力竭闸**的树上会跑满 60 天并暴露吸收态 → `reports/d16_loopsim_seed1_no_d13_gate.md`；
> - 换一条世界线（`--seed 6`）四条策略会分出高下 → `reports/d16_loopsim_seed6.md`。

# skeleton_lab --loopsim 闭环长期模拟报告

> **它验证的是「我们政策下的长期净收益」，不是「单次动作的局部期望」**
> （外部对抗评审 2026-07-26 给出的纪律，见 `reports/codex_review_d_group.md` §④）。
> 模拟**驱动真实入口**（`move_to`/`can_scavenge`/`scavenge`/`can_act`/`world_battle_setup`/
> `battle_context`/`consume_deltas`/`LtLootLedger`/`Reducer.apply`），不重新实现游戏循环。

- world_seed: 1（世界流根种子；战斗种子仍取 `next_seed`，同运行时）
- days: 60
- policies: greedy_near, hoard, exploit_zero, boss_rush
- engine: 4.6.2-stable (official)
- 生成时间: 2026-07-26T10:28:39
- 耗时: 227 ms（含每条 policy 的二次确定性复跑）

## 确定性
- 每条 policy 同 seed 独立跑两遍，`final_hash` / 逐步日志 / 日终采样 / 战斗统计 / 吸收态判定逐位一致：**是**
  - `greedy_near`：`1736bfe83c25c8c3b963ef394c24575b21b526c6f370778abc69f6077d5422bc`
  - `hoard`：`1736bfe83c25c8c3b963ef394c24575b21b526c6f370778abc69f6077d5422bc`
  - `exploit_zero`：`3cb25d534cd86184290de9498c1dd7be19f832d2d8073ff7be1d64bdc2294067`
  - `boss_rush`：`54bfd89b54cd2c9a247f6d232e4dcb01d7a9525fc42c112503e920052da11147`

## 对比表（长期净收益）

| policy | 存活天数 | 吸收态 | 每天净物品 | 每天净气血 | 期望治疗库存 | 战斗（打/胜/负/脱离） | boss |
|---|---|---|---|---|---|---|---|
| `greedy_near` | 2 / 60（deadlock） | 死锁（第 2 天） | 1.000 | -60.000 | 0 件 / 回血 0 | 1 / 0 / 1 / 0 | 0 战 0 胜 |
| `hoard` | 2 / 60（deadlock） | 死锁（第 2 天） | 1.000 | -60.000 | 0 件 / 回血 0 | 1 / 0 / 1 / 0 | 0 战 0 胜 |
| `boss_rush` | 4 / 60（deadlock） | 死锁（第 4 天） | 0.500 | -30.000 | 0 件 / 回血 0 | 1 / 0 / 1 / 0 | 0 战 0 胜 |
| `exploit_zero` | 7 / 60（deadlock） | 死锁（第 7 天） | 0.285 | -17.142 | 0 件 / 回血 0 | 1 / 0 / 1 / 0 | 0 战 0 胜 |

> 「每天净物品/净气血」是**定点千分**折算（`值 × 1000 / 实际天数`，整数运算，硬约束 #3）。
> 「存活天数」= 实际推进到的 `current_day`；括号里是提前停下的原因。

## 判读

- **产出速率最高的是 `greedy_near`**（每天 1.000 件），它的气血账是每天 -60.000。
- 🔴 ~~**没有任何策略进入「免费生产吸收态」**（气血收支恒为 0 而物品线性增长）——
  也就是说：在本次参数下，**每一条持续产出的策略都在持续付出气血**。这正是阶段 D 想要的形状。~~
  **（原文保留存证；见头注之二）改判：本次跑对「免费生产吸收态」无从起判 ——
  四条策略先撞 `deadlock`，`detect_free_production` 一次都没被调用；即便调用了，判据要的 ≥9 天恒定窗口
  在最长 7 天的轨迹上也凑不出。上表「吸收态」列里没有免费生产，只说明本页没资格判它。
  本页也不存在任何「持续产出的策略」（各 2 件物品、各 1 场仗），故推不出阶段 D 的形状成不成立。**
- **撞上死锁吸收态的策略：greedy_near, hoard, boss_rush, exploit_zero**（连续 3 次动作一位状态都没改变）：
  - `greedy_near`：卡死在**第 2 天**，气血 0/120，被挡的动作是 `scavenge`（搜得 0 件）。
  - `hoard`：卡死在**第 2 天**，气血 0/120，被挡的动作是 `scavenge`（搜得 0 件）。
  - `boss_rush`：卡死在**第 4 天**，气血 0/120，被挡的动作是 `scavenge`（搜得 0 件）。
  - `exploit_zero`：卡死在**第 7 天**，气血 0/120，被挡的动作是 `scavenge`（搜得 0 件）。
- 🔴 ~~**没有任何策略在后半程「不亏」**（气血净变化 ≥0 且物品净增 >0）—— 代价仍在单调累积。~~
  **（原文保留存证；见头注之二）改判：这四条的「后半程」是第 1–2 天（`exploit_zero` 第 4–7 天），
  逐条读数写着「气血 +0 · 物品 +0」—— 尾段气血不再掉，是因为它冻结在 0 且一切动作被挡，
  不是「代价仍在单调累积」。这一条同样是无从起判，不是阴性结论。**

## 逐条 policy

### `greedy_near`

- 路线：farm=tile.qinghe.town ↔ tile.qinghe.bamboo_road · bleed=tile.qinghe.blackwind_foothill ↔ tile.qinghe.ruined_temple · boss=tile.qinghe.ruined_temple ↔ tile.qinghe.bamboo_road（**由真实网格算出，非硬编码**）
- 停止：deadlock（第 2 天，共 7 步）
- 气血：120 → 0（上限 120，累计失血 120）
- 行囊：2 件（搜刮 4 次得 2 件 · 服药 0 次 · 配装 2 次 · 参悟 0 次 · 改练 0 次）
- 战斗：触发 1 次遭遇（其中追捕 0）→ 实打 1 场（力竭挡下 0 · 装配失败 0），连败 1
- 已解锁 build：npc.qinghe.chen_yu（在练 `npc.qinghe.chen_yu`）
- 后半程净收益：气血 +0 · 物品 +0 → 在亏
- 吸收态判定：**死锁吸收态** —— 第 2 天气血 0/120，`scavenge` 被挡（搜得 0 件）

### `hoard`

- 路线：farm=tile.qinghe.town ↔ tile.qinghe.bamboo_road · bleed=tile.qinghe.blackwind_foothill ↔ tile.qinghe.ruined_temple · boss=tile.qinghe.ruined_temple ↔ tile.qinghe.bamboo_road（**由真实网格算出，非硬编码**）
- 停止：deadlock（第 2 天，共 7 步）
- 气血：120 → 0（上限 120，累计失血 120）
- 行囊：2 件（搜刮 4 次得 2 件 · 服药 0 次 · 配装 2 次 · 参悟 0 次 · 改练 0 次）
- 战斗：触发 1 次遭遇（其中追捕 0）→ 实打 1 场（力竭挡下 0 · 装配失败 0），连败 1
- 已解锁 build：npc.qinghe.chen_yu（在练 `npc.qinghe.chen_yu`）
- 后半程净收益：气血 +0 · 物品 +0 → 在亏
- 吸收态判定：**死锁吸收态** —— 第 2 天气血 0/120，`scavenge` 被挡（搜得 0 件）

### `exploit_zero`

- 路线：farm=tile.qinghe.town ↔ tile.qinghe.bamboo_road · bleed=tile.qinghe.blackwind_foothill ↔ tile.qinghe.ruined_temple · boss=tile.qinghe.ruined_temple ↔ tile.qinghe.bamboo_road（**由真实网格算出，非硬编码**）
- 停止：deadlock（第 7 天，共 7 步）
- 气血：120 → 0（上限 120，累计失血 120）
- 行囊：2 件（搜刮 4 次得 2 件 · 服药 0 次 · 配装 2 次 · 参悟 0 次 · 改练 0 次）
- 战斗：触发 1 次遭遇（其中追捕 0）→ 实打 1 场（力竭挡下 0 · 装配失败 0），连败 1
- 已解锁 build：npc.qinghe.chen_yu（在练 `npc.qinghe.chen_yu`）
- 后半程净收益：气血 +0 · 物品 +0 → 在亏
- 吸收态判定：**死锁吸收态** —— 第 7 天气血 0/120，`scavenge` 被挡（搜得 0 件）

### `boss_rush`

- 路线：farm=tile.qinghe.town ↔ tile.qinghe.bamboo_road · bleed=tile.qinghe.blackwind_foothill ↔ tile.qinghe.ruined_temple · boss=tile.qinghe.ruined_temple ↔ tile.qinghe.bamboo_road（**由真实网格算出，非硬编码**）
- 停止：deadlock（第 4 天，共 7 步）
- 气血：120 → 0（上限 120，累计失血 120）
- 行囊：2 件（搜刮 4 次得 2 件 · 服药 0 次 · 配装 2 次 · 参悟 0 次 · 改练 0 次）
- 战斗：触发 1 次遭遇（其中追捕 0）→ 实打 1 场（力竭挡下 0 · 装配失败 0），连败 1
- 已解锁 build：npc.qinghe.chen_yu（在练 `npc.qinghe.chen_yu`）
- 后半程净收益：气血 +0 · 物品 +0 → 在亏
- 吸收态判定：**死锁吸收态** —— 第 4 天气血 0/120，`scavenge` 被挡（搜得 0 件）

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
