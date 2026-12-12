<!-- 本文件的下半段是当前代码树的真实产物（验收命令的原样输出），上半段头注为手写。 -->

> # ⚠️ 先看这个数：**21 次死亡里，只有 2 次是「真的没有出路」。**
>
> 我们把 **72.41%** 当成「必须先拍板『气血归零之后该发生什么』」的头号证据写进了 ROADMAP。
> 第四轮外部评审说那是一个**把两件事混在一起的边际率**。拆开之后：
>
> | 分类 | 条数 | 占 21 次死亡 |
> |---|---|---|
> | **脚本不好**（只看世界屏就躲得过）| **16** | 76.2% |
> | **信息不够**（前瞻躲得过、观察面躲不过）| **3** | 14.3% |
> | **内容太难**（都躲不过，但规则还给得出动作）| **0** | 0% |
> | **真的缺终局语义**（都躲不过，且一个动作都改不动）| **2** | **9.5%** |
>
> **评审是对的，我当初是错的。** 72.41% 里绝大部分是 `greedy_near` 这条写死的脚本笨
> （它「不满血就吃」，把回血 30 的药灌进 1 点擦伤里），不是内容难、也不是缺终局语义。
> 真正支撑 A/B/C 那个决策的证据是 **2/29 = 6.9%**，不是 72.41%。
>
> 但**那两条仍然是真的**：seed 1 与 seed 22 上，三条策略全部走进死锁，而死锁那一刻
> 把游戏此刻给得出的**每一个动作**都过一遍，**没有任何一个能改变一位状态**。
> 那不是「难」，那是「规则此刻不提供出路」——**A/B/C 仍然需要拍板，只是它不再是最紧的那一条**。

# X2 留档：把 72.41% 拆开（2026-07-29）

## 〇、产出条件

| 项 | 值 |
|---|---|
| HEAD | `58a84b0`（`[docs] 第四轮 codex 评审：它给「没人在问的那个问题」起了名字`） |
| 树上的改动 | **只有 X2 自己的两个文件**（`sim/loop_sim_runner.gd` · `godot/tests/unit/test_loop_sim.gd`），未提交 |
| 命令 | `--loopsim --seeds 1..200:7 --days 60 --policy all --out …` |
| 确定性 | 每一格同 run seed **独立跑两遍逐位一致**（29 格 × 6 policy × 2 = 348 局）；另有一次**跨进程**双跑逐位一致（见 §六） |
| 耗时 | 737 445 ms（≈ 12 分钟，含全部复跑；`oracle_rollout` 占绝大部分） |

由来：`reports/codex_review_d_group.md` 的「第四轮外部评审 §④」。评审的原话是

> **72.41% 既不是纯 seed 难度，也不是纯策略失败；它把两者混在一个边际率里。**
> 下一件真正该量的不是更多小数位，而是**同一个 seed 上**这三者的生存差。

---

## 一、两条新 policy 的确切定义（名字有没有撒谎）

**都没有叫 `best`，因为都不是最优策略。** 评审给的名字是 `best_observable_policy` /
`best_oracle_policy`；我实现的是一条 0 步前瞻的规则贪心和一条「1 层枚举 + 定策略 rollout」，
**把它们叫 best 会让下一个人拿它们当上界用**，而下面 §四会说明那样读会错得很具体。

### 1. `observable_greedy` —— **0 步前瞻**，只吃世界屏真的渲染出来的字段

决策是一个纯函数 `decide_observable(ctx)`，`ctx` 由 `observable_ctx(state, item_defs)` 产，
键集合被常量 `OBSERVABLE_CTX_KEYS` 钉死。逐条对得上世界屏：

| ctx 键 | 世界屏上的哪一处 |
|---|---|
| `tile` | `UI["here"]`「所在：%s（%s）」 |
| `day` / `hp` / `hp_max` | `UI["day_vitals"]`「第 N 天 · 气血 hp/hp_max」 |
| `can_act` / `wounded` | 同一行的两档提示（力竭 / 重伤），判据经 `can_act` / `is_wounded`，**与屏共用** |
| `item_total` | `UI["inventory"]`「行囊：%d 件」 |
| `can_scavenge_here` | 「就地搜刮」按钮 enabled 与否 |
| `medicines` `[{id, heal}]` | 服用按钮「服用 %s（回气血 %d）」——**故没有 `count`**（屏不显示瓶数） |
| `equippables` `[{id, slot}]` | `UI["equip_action"]`「配上 %s（%s）」——**故没有 `score`**（屏不显示属性） |
| `neighbors` | 邻接按钮「%s（%s · %s）」= 地名 · 可见度 · **按可见度分档的匪患披露**（D-18） |

**行为规则**（全部可从屏上读出来）：

1. 空槽有东西可配就先配上（不推进日、不掷骰）。
2. **力竭**（屏上那句「气血耗尽…」/「死局」）→ 立刻服用**回血最多**的一瓶。服药是唯一能解冻的动作。
3. **重伤**（屏上那句「重伤」，`is_wounded` = hp ≤ 30% 上限）**且行囊里有一瓶不浪费的药**
   （`heal ≤ 缺口`）→ 服用；**一瓶都塞不下就存着**。
4. 今日此地未搜 → 搜刮。
5. 否则 → 走**匪患披露最低**的那个邻居（准数用准数；粗略档按**该档上界**算；`unknown` 按 **100%** 算）。

**与 `greedy_near` 的差别只有第 2/3 条（用药纪律）**，路线两者实测走的是同一条环
（清河镇 ↔ 竹林道，因为清河镇只有一个邻居、而竹林道的三个邻居里清河镇的披露是「匪患 0%」）。
`greedy_near` 的规则是「不满血就吃」，而 `best_medicine` 在缺口塞不下任何一瓶时会挑**回血最少**
的那瓶硬灌 —— **119/120 这种一点擦伤也要开一瓶**。囤药的理由也印在屏上：D-13 的死局文案明写
「行囊里还有能回血的东西 = 有出路 / 一件都没有 = 死局」。

### 2. `oracle_rollout` —— **1 层枚举 + 12 天定策略 rollout**

- **枚举**：此刻每个**能按**的动作（`action_candidates`，`available` 用的是世界屏给按钮算
  `disabled` 的那同一批公开判据）各**真按一遍** —— 走的是与真跑完全同一条 `_execute`。
- **评估**：从各自的结果起，用 **`observable_greedy`** 往下**真跑 12 天**（`ORACLE_ROLLOUT_DAYS`），
  看活没活下来、撑了几天、终局的血+药与件数。
- **回滚**：`RngService.snapshot_cursors()` / `restore_cursors()`，预演之后每一条命名流的游标
  逐位回到原位（有测试钉着，见 §五）。
- **环路闸**：不许把局面绕回本局出现过的 `StateHash`（否则会原地对倒，见 §三的实测）。

打分（逐位比较，全整数）：
`[活过 rollout, rollout 撑了几天, 走完这一步的存活档, 这一步有没有改变状态, rollout 终局血+药, rollout 终局件数, −这一步花的天数]`。

**它不是最优策略，四条限制**：① 只枚举 1 层，第二步之后由那条固定策略接管；
② rollout 用的 `observable_greedy` 自己也不是最优的，前瞻的评估精度被它封顶；
③ 跨过 rollout 地平线才显现的收益（参悟/改练）它基本看不见；
④ **打分函数是我定的**，换一个打分就是另一条策略。

---

## 二、`observable_greedy` 怎么保证没偷看（以及它做不到的那一半）

**三条机械的门**，全部在 `godot/tests/unit/test_loop_sim.gd` §10：

1. **签名门（主门）**：`decide_observable` 的参数表**只有 `ctx`**；`observable_ctx` 的参数表
   **只有 `state, item_defs`**；`observable_neighbors` 的参数表**只有 `state`**。
   「这一步会不会掷出遭遇」需要 `rng` 才算得出来 —— 参数表里没有它，就不是「我保证不看」
   而是**看不到**。（同 D-17c 那条「世界流的根必须从 state 取，因为后者能分叉、前者物理上不能」
   的形状：把不该有的能力从签名里拿掉，比写纪律强。）测试用 `Script.get_script_method_list()`
   读真实签名，不是读注释。
2. **键白名单（等集）**：`observable_ctx` 的顶层键必须**恰好**等于 `OBSERVABLE_CTX_KEYS`；
   邻居行的键必须 ⊆ `OBSERVABLE_NEIGHBOR_KEYS`。
3. **披露档门**：风险读数走的是世界屏自己那三个函数
   （`SkeletonGameState.tile_ambush_bp` → `bandit_disclosure` → `bandit_band` / `bandit_percent`，
   与 `world_screen._bandit_text` 同一条），**不在 harness 里另抄一份阈值**。
   `hidden` 档**一个数字键都不产**（不是产 0）——给一个看不见的 tile 填 `risk_percent: 0`
   等于悄悄告诉策略「那里很太平」，那是最难发现的一种偷看。

### ⚠️ 隔离不干净的那一半（照实说）

**`observable_ctx` 自己是吃整份 `state` 的。** 也就是说「哪些字段算玩家可见」这件事的权威
**在这个函数里**，靠上面三条门守着，**不是靠类型系统**。

**仓库里没有「玩家可见状态」这一层，一个都没有**：`SkeletonMain.world_context` 下推的是展示结构
（而且它把整份 `state` 原样带下去），屏再自己从 `state` 里取 hp / day / tiles / 可见度。
所以「玩家看得见什么」这条边界在代码里**没有任何地方是显式的** —— 我这次是**照着
`world_screen.gd` 一行一行抄出来的**，抄错了或者以后世界屏加了一个区块而这里没跟，
除了那三条门以外没有东西会提出异议。**这本身是本棒的一个发现**，已记 STATUS「下次建议」。

变异钉①实测同时暴露了这三条门的分工（见 §五）：把偷看做成**可选参数**时，只有**签名门**红；
把偷看做成**多贴一个真实数字**时，只有**键白名单**红。**两条都不是万能的，缺一条就有一类偷看漏网。**
而「把 rng 藏进一个静态变量」这种写法，**三条门一条都拦不住** —— 照实记着。

---

## 三、21 次死亡的三分类（头号交付）

```
--loopsim --seeds 1..200:7 --days 60 --policy all
```

| policy | 格数 | 走进终局死锁 | 死锁率 |
|---|---|---|---|
| `greedy_near`（当前脚本） | 29 | 21 | **72.41%** |
| `observable_greedy`（只看世界屏） | 29 | 5 | **17.24%** |
| `oracle_rollout`（1 层枚举 + 12 天 rollout） | 29 | 5 | **17.24%** |
| 两条新 policy **取上确界**（有一条活就算活） | 29 | **2** | **6.90%** |

| 分类 | 判据（从上往下第一条命中的算数） | 条数 | run seed |
|---|---|---|---|
| `script_too_dumb` | **观察面活下来了** | **16** | 8, 15, 29, 36, 50, 71, 85, 92, 99, 120, 134, 141, 148, 176, 190, 197 |
| `information_gap` | 观察面死、前瞻活 | **3** | 64, 106, 169 |
| `content_too_hard` | 两条都死，但死局清扫**找得到**能改状态的动作 | **0** | —— |
| `endgame_semantics_missing` | 两条都死，且清扫**一个动作都改不动** | **2** | **1, 22** |

### 「真的缺终局语义」那两条长什么样

`dead_end_sweep` 在卡死那一刻把游戏此刻**给得出的每一个动作**过一遍
（`available` 用的是世界屏给按钮算 `disabled` 的那同一批判据；被挡的如实列进 `blocked`，不真调）：

- **seed 1 / seed 22**：游戏**列得出 7 个动作**（3 套未解锁 build 的改练 · 就地搜刮 · 3 个邻居的出行），
  **能按的 0 个**，**能改变一位状态的 0 个**。三条策略全部在这里停住。
  两条的死法相同：出城第一场遭遇打输，气血 **120 → 0（一场清零）**，行囊里一瓶药都没有。
- 这不是「难」。**「打不过」与「这一局结束了」在结构上是同一个事件**（D-14 早就写下的那句话），
  而这一次它是被一个**把每颗按钮都按了一遍**的清扫独立确认的。

### 「信息不够」那三条长什么样（64 / 106 / 169）

观察面死、前瞻活。三条的共同形状：**观察面在「该不该走这一步」上没有可用情报**。
它能看到的只有「匪患 30%」这种**长期概率**，看不到「这一次会不会掷中」，也看不到
「掷中之后我打不打得过」——而后者恰恰是 `oracle_rollout` 靠预演拿到的东西。

⚠️ **这一类的解读要克制**：它说明「存在只靠可见信息拿不到的决策优势」，**不说明**
「加一个 UI 就能补上」——前瞻拿到的是**这一次骰子的结果**，那是任何 UI 都不该显示的东西。
**真正可补的是它的弱形式**：玩家现在看不到「这一格的遭遇打起来我大概打不打得过」
（没有难度提示、没有推荐 build、没有战力对比），也看不到**自己有几瓶药**（服用按钮只有名字与回血量）。

---

## 四、对那三条阻塞证据的裁定

ROADMAP 里写着「已经有三条独立证据指向同一个决策」。逐条：

### ① 「72.4% 的开局走进终局死锁」—— **过度归因，这一条要改口径**

数字本身是对的（21/29，本棒复算一致），但它**被当成了「玩家没有出路」的证据**，而实测：
**21 条里 16 条只要玩家不把回血 30 的药灌进 1 点擦伤，就活满 60 天。**
`greedy_near` 是 D-16 随手写的一条脚本，它的「不满血就吃」从来没有被当作「玩家会这么玩」论证过 ——
**我们量的是那条脚本的死亡率，然后把它当成了游戏的死亡率。**

**换成可引用的口径**：
- 「当前那条写死的脚本」的死锁率：**72.41%**（不变，但它只描述那条脚本）；
- **只看世界屏、按屏上印着的字管理药品**的死锁率：**17.24%**；
- 「跑过的这些策略里至少一条活下来」：**6.90%（2/29）**。

### ② 「无药死局在界面上是诚实的，但玩家没有任何出路」—— **仍然成立，且这次是机械确认的**

`dead_end_sweep` 是这一条的第一份机械证据：不是「我们看不出还能干什么」，
而是**把每一个动作都按了一遍，一个都改不动状态**。它在 seed 1 / 22 上成立。

### ③ 「D-14 证明『一道门』的第三条判据在内容侧无解」—— **不受影响**

它讲的是「打不过 = 这一局结束了」在结构上同一，本棒的 §三第一段正好是它的另一个视角。

### 结论

> **A/B/C（气血归零之后该发生什么）仍然需要拍板，但它不再是「阻塞第一次游戏」的那一条。**
> 支撑它的证据从 **72.41%** 缩到 **6.90%**（2/29）。
> 而 **16/21** 那一格指向一件此前没有名字的事：**这个游戏的死亡率，很大程度上是「玩家会不会管药」
> 决定的，而游戏没有任何地方告诉玩家这件事有多要紧**（它只在**已经**力竭的那一屏才说
> 「行囊里还有能回血的东西 = 有出路」——那时候说已经晚了）。
> **这是一条比 A/B/C 便宜得多、也具体得多的下一步。**

### ⚠️ 这个结论的方向性误差（必须一起读）

两条新 policy **都不是最优策略**，所以：

- 「脚本不好 16」是**下界** —— 更强的策略只会把它变大；
- 「内容太难 0 + 缺终局语义 2」是**上界** —— 更强的策略只会把它们变小。

**换句话说，误差只会让上面的结论更强，不会让它反过来。**

**另外，`oracle_rollout` 实测确实不是上界**：29 条里 **3 条**（seed 57 / 162 / 176）它走进死锁而
**信息严格更少**的 `observable_greedy` 活满 60 天。这正是三分类的判据写成
**「跑过的策略里有没有一条活下来」取上确界**而不是「问前瞻一个人」的原因 —— 首版先问前瞻，
seed 176（观察面活满 60 天 · 前瞻第 18 天卡死）被判成了 `endgame_semantics_missing`，
也就是把**最强的一条好消息**记成了**最强的一条坏消息**。已改，且有一条测试钉着那一格。

---

## 五、变异钉（逐条实测，每条报分母）

变异跑在一次性 worktree `scratchpad/x2_mutwt`（`git worktree add … HEAD` + 把本棒两个文件拷进去），
**先跑一次确认基线复现：2091 条全绿 / 61 scripts**（那时还差最后两条测试），
每次变异前从 `scratchpad/x2_bak/` 还原（**不用 `git checkout`**），收尾 `git worktree remove --force` + `prune`。

| # | 变异 | 全套红了几条 | 分母 | 红的是谁 |
|---|---|---|---|---|
| ① | 让 `observable_greedy` 看到「这一步会不会掷出遭遇」（`observable_ctx` 加可选 `rng`，逐邻居预演贴 `will_encounter`，`safest_neighbor` 优先选不遭遇的） | **1** | 2091 | `test_the_observable_surface_cannot_even_receive_the_dice`（**签名门**） |
| ①b | 同类但**不改签名**：把 tile 的**真实**遭遇率无视披露档贴上去（`row["ambush_bp"]`）并让感知风险直接用它 | **1** | 2091 | `test_observable_neighbour_rows_stay_inside_the_declared_keys`（**键白名单**） |
| ② | `ORACLE_LOOKAHEAD_STEPS = 1 → 0`（前瞻深度归零，退化成「按字典序挑第一个能按的按钮」） | **1** | 2091 | `test_the_lookahead_actually_changes_which_button_gets_pressed`（**行为**断言：真 `new_game(1)` 上带前瞻必选搜刮、零前瞻必选出行；同一条里还有 2 个前提断言一起红） |
| ③ | 三分类判据写反（把「两条都死」归成 `information_gap`） | **3** | 2091 | `test_each_death_pattern_gets_its_own_label` · `test_an_information_gap_is_never_filed_as_a_content_problem` · `test_the_triage_joins_the_three_policies_by_run_seed` |

### ⚠️ 变异钉①自己教了我一件事（记在这里，不藏起来）

**首版跑变异①时，键白名单那条门没有红。** 因为我把偷看做成了 `observable_ctx` 的**可选**参数
（`rng: RngService = null`），而白名单测试是按两参调用的 → 默认 null → 偷看那一支根本没跑。
**一道「看起来在守观察面」的门，在最自然的那种偷看写法下是哑的。**

于是补了 `observable_neighbors` 的签名断言，并把这件事写进了那条测试的头注
（「键白名单是第二道，不是第一道，别把它当主门用」）。
①b 是**为了证明键白名单不是废物**才单独跑的一条 —— 它抓的是另一类偷看（多贴一个真实数字），
而签名门对那一类是哑的。**两条门是互补的，谁也不是万能的。**

---

## 六、确定性

- **harness 内建**：扫描模式每一格（policy × run seed）同 seed 独立跑两遍，
  `final_hash` / 逐步日志 / 日终采样 / 战斗统计 / 吸收态判定逐位比对。
  本次 29 格 × 6 policy × 2 = **348 局，全部逐位一致**。
- **跨进程双跑**：`--loopsim --seed 22 --days 60 --policy all` 连跑两次两个独立进程，
  产物 JSON 除 `generated_at` / `elapsed_ms` 外**逐位一致**（`True`）。
- **预演不留痕迹**：`preview` / `dead_end_sweep` 各有一条测试钉着「跑完之后每一条命名流的游标
  与跑之前逐位相同」，且各带一条前提断言（「这次预演真的改变了世界 / 真按了至少一颗按钮」），
  免得「游标没动」是白拿的。
  这里有一个**必须先做的动作**：`snapshot_cursors()` 只快照**已实例化**的流，
  故 `ensure_streams()` 先把 `RngService.STREAM_NAMES` 全部实例化一遍
  （实例化不消费随机，对既有 policy 的序列是恒等的）——**漏掉的那条流拨不回去，
  而这条泄漏在行为上完全看不出来**（照样出数、照样双跑一致）。

---

## 七、这份分解看不见什么（诚实边界）

- **两端都不是最优策略**（见 §四的方向性误差）。`observable_greedy` 是我按屏上印着的字**写死的**，
  不是人玩出来的 —— 它不回答「玩家会不会**想到**该这么玩」。
- **观察面的边界是一份白名单而不是一个类型**（见 §二）。
- **相邻 run seed 不是独立样本**：战斗种子是 `run_seed + battles_fought` 的等差数列，
  故用了稀疏梯 `step = 7`，但 29 仍不是 29 个独立样本（D-17 设计评议的代价 #4，不在本棒范围）。
- **`observable_greedy` / `oracle_rollout` 的「接线门」显示不通过，那是误报**：那道门的判据是
  「存活天数取值集合 size ≥ 10」，阈值是按 `greedy_near` 那条**会死**的分布定的；
  一条大部分格子都活满 60 天的策略，取值自然塌成几个。**接线门只对会死的策略有含义**，
  本次它在 `greedy_near` 上照常通过（size = 14）。
- **`oracle_rollout` 在 2 条 seed 上撞进 `free_production` 吸收态**（气血恒定、物品线性增长、
  期间打过仗）——即它**找到了**那个「免费生产」的设计缺陷。本棒不处理它（D-16 已记在案）。
- **战斗内部一个字都没看 / 不看叙事与乐趣**（同既有边界）。

---

## 八、要改的文档数字（**都不在本棒 owns 里，须由接手的人做**）

本棒新增 `reports/x2_death_triage.md` 一份，聚合报告数 **30 → 31**。`check_docs` 点名**六处**
（README 中英两版各两处），**全部只是把 30 改成 31**：

```
FAIL  [reports] README.md:178: 文档写 30，实测 31 · 依据 reports/*.md 份数
FAIL  [reports] README.md:359: 文档写 30，实测 31 · 依据 reports/*.md 份数
FAIL  [reports] README.md:621: 文档写 30，实测 31 · 依据 reports/*.md 份数
FAIL  [reports] README.md:833: 文档写 30，实测 31 · 依据 reports/*.md 份数
FAIL  [reports] RUN_TESTS.md:106: 文档写 30，实测 31 · 依据 reports/*.md 份数
FAIL  [reports] docs/EXEC_PLAN.md:543: 文档写 30，实测 31 · 依据 reports/*.md 份数
```

**改之前 `python tools/check_docs.py` 恒红（exit 1），红字就是这六条，不是别的回归。**
（`RUN_TESTS.md:106` 那一处是**讲解 check_docs 自己语序规则**的例句里带了个 `30 份聚合报告`，
被自己的规则扫到 —— 改成 31 即可，或者给那一行加 `<!-- check_docs: ignore -->`；
**后者更好**，因为它是例句不是断言，今后每加一份报告都会再红一次。）

**GUT 条数无需改**：`check_docs` 实测 **2093 条**（X2 之前 2065，本棒 +28）而 6 份文档全绿 ——
它们用的是不会腐烂的写法（下界 / commit 锚点）。

**顺手记一条仓库卫生**：`EXEC_PLAN` 让并行棒把一次性 worktree 建在 `scratchpad/`，
但 **`scratchpad/` 不在 `.gitignore` 里**（`.gitignore` 只有 `reports/raw/`）——
于是一个照做的 session 会在 `git status` 里留下一坨未跟踪目录，
下一个人看到会以为有东西没清干净。本棒收尾时手动 `rm -rf` 掉了。建议加进 `.gitignore`。

另外两条口径建议（同样不在本棒 owns）：

- `ROADMAP.md` 的「🔴 这条现在真的阻塞玩法闭环」那一段引用的是 **72.41%**。
  按 §四，那个数只描述 `greedy_near` 这条脚本；**支撑 A/B/C 的证据是 2/29 = 6.90%**。
- `CLAUDE.md` 的命令速查里 `--loopsim` 那一行没有列 `--policy` 的取值，
  X2 之后它是 6 条（新增 `observable_greedy` / `oracle_rollout`）。

---

以下是 `--loopsim` 自己产出的原文（未经编辑）。

---

# skeleton_lab --loopsim 跨 run seed 分布扫描

> **口径（D-17c 合并）**：`--seed`/`--seeds` 给的是**本局的 run seed** —— 它同时是
> **世界流的根**与**首战的种子**（`new_game(run_seed)` 播 `next_seed`，`run_seed(state)` 开世界流），
> 与运行时按「新游戏」时注入一个时钟值所发生的事逐行相同。
> 模拟**驱动真实入口**，不重新实现游戏循环。

> ⚠️ **有效样本量小于格数 —— 相邻种子不是独立样本。**
> 战斗种子是 `run_seed + battles_fought` 的**等差数列**，故 run k 的战斗序列与 run k+1
> **逐项错位重叠**（run k 的第 2 场 = run k+1 的第 1 场）。`1..200:7` 这种**稀疏梯**才谈得上
> 「N 个样本」；`1..29:1` 的 29 条实际重叠严重。真正的独立抽样要从 `RngService.stream("battle")`
> 抽（D-17 设计评议记的代价 #4，不在本棒范围）。下面每个百分比都要按这一条打折读。

- seeds: `1..200:7` → 29 条（1, 8, … , 197）
- days: 60
- policies: greedy_near, hoard, exploit_zero, boss_rush, observable_greedy, oracle_rollout
- engine: 4.6.2-stable (official)
- 生成时间: 2026-07-29T08:24:04
- 耗时: 737445 ms（含每一格的二次确定性复跑）
- 确定性：每一格同 run seed 独立跑两遍逐位一致：**是**

## 头号交付：21 次死亡的三分类（同一 seed 上三者的生存差）

> **名字没撒谎**：`observable_greedy` 是**0 步前瞻**的规则贪心（只吃世界屏真的渲染出来的字段），
> `oracle_rollout` 是 **1 层枚举 + 12 天定策略 rollout**（每个能按的动作各真按一遍，再用
> `observable_greedy` 从各自的结果往下真跑，比谁活得好）。**两条都不是最优策略**，
> 故「内容太难 / 缺终局语义」两类是**上界**（更强的策略只会把它们变小），
> 「脚本不好」那一类是**下界**（更强的策略只会把它变大）。

| 分类 | 判据（**从上往下第一条命中的算数**）| 条数 | 意味着 |
|---|---|---|---|
| `script_too_dumb` | **观察面活下来了** | **16** | **不是真发现** —— 只看世界屏就躲得过 |
| `information_gap` | 观察面死、前瞻活 | **3** | 玩家有能力但看不见 → 补 UI/情报 |
| `content_too_hard` | 两条都死，但死局清扫**找得到**能改状态的动作 | **0** | 调内容（遭遇难度/掉表/tile 布局）|
| `endgame_semantics_missing` | 两条都死，且清扫**一个动作都改不动** | **2** | **这才是「气血归零之后该发生什么」（A/B/C）的证据** |

- 格数 29；其中 `greedy_near` 走进死锁 **21** 条（上表四类之和）。
- 逐档计数（含 `no_death` = `greedy_near` 本来就没死的那些）：endgame_semantics_missing 2 · information_gap 3 · no_death 8 · script_too_dumb 16

逐条 run seed（`—` = 没走进死锁）：

| run seed | 分类 | `greedy_near` | `observable_greedy` | `oracle_rollout` | 前瞻卡死时还有没有出路 |
|---|---|---|---|---|---|
| 1 | `endgame_semantics_missing` | 第 2 天卡死 | 第 2 天卡死 | 第 2 天卡死 | **无出路** |
| 8 | `script_too_dumb` | 第 20 天卡死 | 60 天 — | 60 天 — | — |
| 15 | `script_too_dumb` | 第 20 天卡死 | 60 天 — | 60 天 — | — |
| 22 | `endgame_semantics_missing` | 第 8 天卡死 | 第 8 天卡死 | 第 8 天卡死 | **无出路** |
| 29 | `script_too_dumb` | 第 14 天卡死 | 60 天 — | 60 天 — | — |
| 36 | `script_too_dumb` | 第 35 天卡死 | 60 天 — | 60 天 — | — |
| 43 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 50 | `script_too_dumb` | 第 20 天卡死 | 60 天 — | 60 天 — | — |
| 57 | `no_death` | 60 天 — | 60 天 — | 第 17 天卡死 | **无出路** |
| 64 | `information_gap` | 第 23 天卡死 | 第 26 天卡死 | 60 天 — | — |
| 71 | `script_too_dumb` | 第 41 天卡死 | 60 天 — | 60 天 — | — |
| 78 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 85 | `script_too_dumb` | 第 20 天卡死 | 60 天 — | 60 天 — | — |
| 92 | `script_too_dumb` | 第 50 天卡死 | 60 天 — | 62 天 — | — |
| 99 | `script_too_dumb` | 第 17 天卡死 | 60 天 — | 60 天 — | — |
| 106 | `information_gap` | 第 8 天卡死 | 第 8 天卡死 | 60 天 — | — |
| 113 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 120 | `script_too_dumb` | 第 53 天卡死 | 60 天 — | 61 天 — | — |
| 127 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 134 | `script_too_dumb` | 第 59 天卡死 | 60 天 — | 61 天 — | — |
| 141 | `script_too_dumb` | 第 17 天卡死 | 60 天 — | 60 天 — | — |
| 148 | `script_too_dumb` | 第 50 天卡死 | 60 天 — | 60 天 — | — |
| 155 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 162 | `no_death` | 60 天 — | 60 天 — | 第 4 天卡死 | **无出路** |
| 169 | `information_gap` | 第 11 天卡死 | 第 11 天卡死 | 60 天 — | — |
| 176 | `script_too_dumb` | 第 23 天卡死 | 60 天 — | 第 18 天卡死 | **无出路** |
| 183 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 190 | `script_too_dumb` | 第 44 天卡死 | 60 天 — | 60 天 — | — |
| 197 | `script_too_dumb` | 第 53 天卡死 | 60 天 — | 60 天 — | — |

## 头号读数：终局死锁率

| policy | 格数 | 走进终局死锁 | 死锁率 | 存活天数中位数 | 存活天数取值集合 size |
|---|---|---|---|---|---|
| `greedy_near` | 29 | 21 | **72.41%** | 41 | 14 |
| `hoard` | 29 | 29 | **100.00%** | 17 | 11 |
| `exploit_zero` | 29 | 29 | **100.00%** | 7 | 2 |
| `boss_rush` | 29 | 26 | **89.65%** | 26 | 15 |
| `observable_greedy` | 29 | 5 | **17.24%** | 60 | 5 |
| `oracle_rollout` | 29 | 5 | **17.24%** | 60 | 8 |

## 接线门（**不是疗效门**）

> 判据：存活天数的**取值集合 size ≥ 10**（D-17 设计评议按 `--seeds 1..200:7 --days 60`
> `--policy greedy_near` 那 29 条钉的）。**它不能被失败值满足**：run seed 完全没接 → size = **1**；
> 只接了战斗线（D-17a 之前的半成品）→ 实测 44 条塌成 4 个取值 `{2, 8, 41, 60}`，size = **4**。
> **只有世界流也真的换了根，取值才可能散开。**
>
> ⚠️ **它绿了只说明「run seed 真的同时喂到了两条线」，一个字都不说明「死锁修好了」。**
> 死锁那件事在上一张表里，而 D-17 按设计**刻意不修它**（见 STATUS 顶部那张 A/B/C 三候选表）。

- `greedy_near`：取值集合 size = **14**（需 ≥ 10）→ **通过**
- `hoard`：取值集合 size = **11**（需 ≥ 10）→ **通过**
- `exploit_zero`：取值集合 size = **2**（需 ≥ 10）→ **不通过（run seed 没有真的换掉整整一局）**
- `boss_rush`：取值集合 size = **15**（需 ≥ 10）→ **通过**
- `observable_greedy`：取值集合 size = **5**（需 ≥ 10）→ **不通过（run seed 没有真的换掉整整一局）**
- `oracle_rollout`：取值集合 size = **8**（需 ≥ 10）→ **不通过（run seed 没有真的换掉整整一局）**

## `greedy_near`

- 存活天数取值集合（14 个）：2, 8, 11, 14, 17, 20, 23, 35, 41, 44, 50, 53, 59, 60
- 存活天数：最小 2 · 中位数 **41** · 最大 60
- 首战（分母 = 真打起来的 29 局）：胜率 **58.62%** · 负率 41.37% —— lose 12 · win 17
- 吸收态命中：deadlock 21 · none 8

死锁日直方图（第几天卡死 → 几条世界线）：

- 第   2 天：#（1 条）
- 第   8 天：##（2 条）
- 第  11 天：#（1 条）
- 第  14 天：#（1 条）
- 第  17 天：##（2 条）
- 第  20 天：####（4 条）
- 第  23 天：##（2 条）
- 第  35 天：#（1 条）
- 第  41 天：#（1 条）
- 第  44 天：#（1 条）
- 第  50 天：##（2 条）
- 第  53 天：##（2 条）
- 第  59 天：#（1 条）

逐条 run seed：

| run seed | 存活天数 | 停止原因 | 吸收态 | 死锁日 | 首战 | 终局气血 | 行囊 | 打过 | final_hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 2 | deadlock | deadlock | 2 | lose | 0 | 2 | 1 | `305e99a4bb77` |
| 8 | 20 | deadlock | deadlock | 20 | win | 0 | 16 | 3 | `a65ac491167f` |
| 15 | 20 | deadlock | deadlock | 20 | win | 0 | 18 | 3 | `c04305c16301` |
| 22 | 8 | deadlock | deadlock | 8 | lose | 0 | 7 | 2 | `2fe431a578e4` |
| 29 | 14 | deadlock | deadlock | 14 | win | 0 | 12 | 2 | `446509e499f2` |
| 36 | 35 | deadlock | deadlock | 35 | lose | 0 | 28 | 5 | `2899b9460e22` |
| 43 | 60 | days_reached | none | — | win | 120 | 53 | 3 | `9c34581b010d` |
| 50 | 20 | deadlock | deadlock | 20 | lose | 0 | 16 | 4 | `fb06e9b675c1` |
| 57 | 60 | days_reached | none | — | win | 120 | 55 | 7 | `a75106eb5ae8` |
| 64 | 23 | deadlock | deadlock | 23 | lose | 0 | 23 | 2 | `397f72283ab8` |
| 71 | 41 | deadlock | deadlock | 41 | win | 0 | 38 | 4 | `be9aa25bb805` |
| 78 | 60 | days_reached | none | — | lose | 120 | 59 | 4 | `2cbca22e2dde` |
| 85 | 20 | deadlock | deadlock | 20 | win | 0 | 19 | 3 | `e9bd8d88aa54` |
| 92 | 50 | deadlock | deadlock | 50 | win | 0 | 47 | 4 | `005eb155a95c` |
| 99 | 17 | deadlock | deadlock | 17 | win | 0 | 16 | 3 | `0f309e615a4e` |
| 106 | 8 | deadlock | deadlock | 8 | lose | 0 | 7 | 2 | `c064abe80931` |
| 113 | 60 | days_reached | none | — | lose | 120 | 65 | 3 | `030087bc7cb2` |
| 120 | 53 | deadlock | deadlock | 53 | win | 0 | 49 | 7 | `1cdf3ef88380` |
| 127 | 60 | days_reached | none | — | win | 17 | 54 | 5 | `a42921365c6c` |
| 134 | 59 | deadlock | deadlock | 59 | win | 0 | 55 | 6 | `b213ebb67ef6` |
| 141 | 17 | deadlock | deadlock | 17 | win | 0 | 16 | 2 | `55a5efd29818` |
| 148 | 50 | deadlock | deadlock | 50 | win | 0 | 43 | 4 | `58484d3548ba` |
| 155 | 60 | days_reached | none | — | win | 120 | 70 | 5 | `fa0e0eeba4b1` |
| 162 | 60 | days_reached | none | — | win | 108 | 53 | 6 | `e1d0d54b9e4d` |
| 169 | 11 | deadlock | deadlock | 11 | lose | 0 | 9 | 3 | `5e6625979e87` |
| 176 | 23 | deadlock | deadlock | 23 | lose | 0 | 20 | 2 | `97d11b27a795` |
| 183 | 60 | days_reached | none | — | win | 120 | 68 | 2 | `27265f1c0071` |
| 190 | 44 | deadlock | deadlock | 44 | lose | 0 | 39 | 4 | `3472f0d2af45` |
| 197 | 53 | deadlock | deadlock | 53 | lose | 0 | 49 | 4 | `dd9449e357b0` |

## `hoard`

- 存活天数取值集合（11 个）：2, 5, 8, 11, 14, 17, 20, 23, 26, 29, 32
- 存活天数：最小 2 · 中位数 **17** · 最大 32
- 首战（分母 = 真打起来的 29 局）：胜率 **58.62%** · 负率 41.37% —— lose 12 · win 17
- 吸收态命中：deadlock 29

死锁日直方图（第几天卡死 → 几条世界线）：

- 第   2 天：#（1 条）
- 第   5 天：###（3 条）
- 第   8 天：###（3 条）
- 第  11 天：###（3 条）
- 第  14 天：##（2 条）
- 第  17 天：#######（7 条）
- 第  20 天：###（3 条）
- 第  23 天：#（1 条）
- 第  26 天：##（2 条）
- 第  29 天：###（3 条）
- 第  32 天：#（1 条）

逐条 run seed：

| run seed | 存活天数 | 停止原因 | 吸收态 | 死锁日 | 首战 | 终局气血 | 行囊 | 打过 | final_hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 2 | deadlock | deadlock | 2 | lose | 0 | 2 | 1 | `305e99a4bb77` |
| 8 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 2 | `5af51bb6f2ef` |
| 15 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 2 | `dacce2d5c735` |
| 22 | 5 | deadlock | deadlock | 5 | lose | 0 | 6 | 1 | `75a963790152` |
| 29 | 14 | deadlock | deadlock | 14 | win | 0 | 18 | 2 | `70119740945a` |
| 36 | 17 | deadlock | deadlock | 17 | lose | 0 | 22 | 1 | `b081c7921334` |
| 43 | 26 | deadlock | deadlock | 26 | win | 0 | 34 | 2 | `1c7df6be6f9c` |
| 50 | 8 | deadlock | deadlock | 8 | lose | 0 | 10 | 1 | `68c9c3a060de` |
| 57 | 20 | deadlock | deadlock | 20 | win | 0 | 26 | 4 | `167a4519f852` |
| 64 | 14 | deadlock | deadlock | 14 | lose | 0 | 18 | 1 | `105cf9b39c40` |
| 71 | 32 | deadlock | deadlock | 32 | win | 0 | 42 | 2 | `518de25ecdef` |
| 78 | 8 | deadlock | deadlock | 8 | lose | 0 | 10 | 1 | `7730efd1d1f5` |
| 85 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 2 | `cb0ce5ef2624` |
| 92 | 11 | deadlock | deadlock | 11 | win | 0 | 14 | 2 | `ce3a2e1c4fec` |
| 99 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 3 | `3a7116865d10` |
| 106 | 5 | deadlock | deadlock | 5 | lose | 0 | 6 | 1 | `99ac7f78cd66` |
| 113 | 29 | deadlock | deadlock | 29 | lose | 0 | 38 | 1 | `5bdde0808d1e` |
| 120 | 20 | deadlock | deadlock | 20 | win | 0 | 26 | 2 | `c561ed5cf9e2` |
| 127 | 20 | deadlock | deadlock | 20 | win | 0 | 26 | 2 | `4647cc8b69c7` |
| 134 | 26 | deadlock | deadlock | 26 | win | 0 | 34 | 2 | `7f1e6b890487` |
| 141 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 2 | `3c3cb0bef88a` |
| 148 | 29 | deadlock | deadlock | 29 | win | 0 | 38 | 2 | `f819ed2761cc` |
| 155 | 23 | deadlock | deadlock | 23 | win | 0 | 30 | 2 | `3e5a336d94ac` |
| 162 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 3 | `df0dd985b7e6` |
| 169 | 5 | deadlock | deadlock | 5 | lose | 0 | 6 | 1 | `c1a6f39438bb` |
| 176 | 11 | deadlock | deadlock | 11 | lose | 0 | 14 | 1 | `5b21f7395883` |
| 183 | 29 | deadlock | deadlock | 29 | win | 0 | 38 | 2 | `028efbbcf261` |
| 190 | 8 | deadlock | deadlock | 8 | lose | 0 | 10 | 1 | `01193201b39b` |
| 197 | 11 | deadlock | deadlock | 11 | lose | 0 | 14 | 1 | `f21799d27d40` |

## `exploit_zero`

- 存活天数取值集合（2 个）：7, 12
- 存活天数：最小 7 · 中位数 **7** · 最大 12
- 首战（分母 = 真打起来的 29 局）：胜率 **27.58%** · 负率 72.41% —— lose 21 · win 8
- 吸收态命中：deadlock 29

死锁日直方图（第几天卡死 → 几条世界线）：

- 第   7 天：#####################（21 条）
- 第  12 天：########（8 条）

逐条 run seed：

| run seed | 存活天数 | 停止原因 | 吸收态 | 死锁日 | 首战 | 终局气血 | 行囊 | 打过 | final_hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `118cd3e070bc` |
| 8 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `f13457c96638` |
| 15 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `8bd5d8d8a82b` |
| 22 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 3 | `37602a6a8115` |
| 29 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `1d66a19fbd43` |
| 36 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `0b482f7e33b5` |
| 43 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `87add15440fe` |
| 50 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `f926cea20ff8` |
| 57 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `3c746ffd8eac` |
| 64 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `a89c931da12d` |
| 71 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `df8e3ae3999a` |
| 78 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `43b901552e8e` |
| 85 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `2bbb4286904c` |
| 92 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `ea747129f3bc` |
| 99 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `da22da30917d` |
| 106 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `4aaa5cf3df73` |
| 113 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `d07b75bf0085` |
| 120 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `788119a85701` |
| 127 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `da8057028c94` |
| 134 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `c0c10c606f61` |
| 141 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `e4dadc5917f9` |
| 148 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `10a87fcc1de3` |
| 155 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `004255375878` |
| 162 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `6a5d60f0feaf` |
| 169 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `402a339e8a99` |
| 176 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `f1148d5593f7` |
| 183 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `af8800aae360` |
| 190 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `23185ee8ace6` |
| 197 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `aa2eb646b9b2` |

## `boss_rush`

- 存活天数取值集合（15 个）：4, 6, 8, 10, 14, 16, 18, 26, 30, 42, 44, 46, 48, 54, 60
- 存活天数：最小 4 · 中位数 **26** · 最大 60
- 首战（分母 = 真打起来的 29 局）：胜率 **82.75%** · 负率 17.24% —— lose 5 · win 24
- 吸收态命中：deadlock 26 · free_production 1 · none 2

死锁日直方图（第几天卡死 → 几条世界线）：

- 第   4 天：#（1 条）
- 第   6 天：##（2 条）
- 第   8 天：##（2 条）
- 第  10 天：##（2 条）
- 第  14 天：##（2 条）
- 第  16 天：#（1 条）
- 第  18 天：##（2 条）
- 第  26 天：###（3 条）
- 第  30 天：#####（5 条）
- 第  42 天：#（1 条）
- 第  44 天：#（1 条）
- 第  46 天：#（1 条）
- 第  48 天：#（1 条）
- 第  54 天：##（2 条）

逐条 run seed：

| run seed | 存活天数 | 停止原因 | 吸收态 | 死锁日 | 首战 | 终局气血 | 行囊 | 打过 | final_hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 4 | deadlock | deadlock | 4 | lose | 0 | 2 | 1 | `82f27fb01472` |
| 8 | 30 | deadlock | deadlock | 30 | win | 0 | 15 | 7 | `3c16ab0884d6` |
| 15 | 16 | deadlock | deadlock | 16 | win | 0 | 10 | 3 | `fab354ea9b0a` |
| 22 | 8 | deadlock | deadlock | 8 | win | 0 | 2 | 3 | `5553b7f76fde` |
| 29 | 10 | deadlock | deadlock | 10 | win | 0 | 5 | 2 | `d0d38d595e36` |
| 36 | 54 | deadlock | deadlock | 54 | win | 0 | 30 | 9 | `d60be1f34f59` |
| 43 | 60 | days_reached | none | — | win | 64 | 38 | 6 | `e994a7a2fde8` |
| 50 | 6 | deadlock | deadlock | 6 | win | 0 | 2 | 4 | `d19860b6c18a` |
| 57 | 14 | deadlock | deadlock | 14 | win | 0 | 8 | 4 | `56397c6591fd` |
| 64 | 18 | deadlock | deadlock | 18 | lose | 0 | 6 | 2 | `2791f0c2a14e` |
| 71 | 46 | deadlock | deadlock | 46 | win | 0 | 24 | 6 | `86d7dadfcd2b` |
| 78 | 6 | deadlock | deadlock | 6 | lose | 0 | 2 | 2 | `ded5465e2cdf` |
| 85 | 60 | days_reached | none | — | win | 3 | 31 | 6 | `8d4f80c3ab34` |
| 92 | 26 | deadlock | deadlock | 26 | win | 0 | 13 | 4 | `2bd61d39c2d0` |
| 99 | 26 | deadlock | deadlock | 26 | win | 0 | 16 | 4 | `472b52cb3480` |
| 106 | 26 | deadlock | deadlock | 26 | win | 0 | 11 | 4 | `ff03628779fa` |
| 113 | 54 | deadlock | deadlock | 54 | win | 0 | 26 | 5 | `6527ed4b940c` |
| 120 | 48 | deadlock | deadlock | 48 | win | 0 | 24 | 8 | `e3a63130207b` |
| 127 | 14 | deadlock | deadlock | 14 | win | 0 | 6 | 3 | `8470936e4321` |
| 134 | 8 | deadlock | deadlock | 8 | win | 0 | 5 | 2 | `aaafbd59cb7c` |
| 141 | 60 | days_reached | free_production | — | win | 63 | 41 | 8 | `d32e8e3d61a7` |
| 148 | 30 | deadlock | deadlock | 30 | win | 0 | 16 | 4 | `1b36443ef59a` |
| 155 | 30 | deadlock | deadlock | 30 | win | 0 | 17 | 4 | `179d679ca6a2` |
| 162 | 10 | deadlock | deadlock | 10 | lose | 0 | 4 | 2 | `30b839d1b451` |
| 169 | 30 | deadlock | deadlock | 30 | win | 0 | 15 | 5 | `1c806e57769b` |
| 176 | 30 | deadlock | deadlock | 30 | win | 0 | 14 | 4 | `c2a8876ceb9d` |
| 183 | 18 | deadlock | deadlock | 18 | win | 0 | 10 | 3 | `7138873dfbf5` |
| 190 | 44 | deadlock | deadlock | 44 | lose | 0 | 24 | 4 | `f42da19158be` |
| 197 | 42 | deadlock | deadlock | 42 | win | 0 | 22 | 6 | `75c27bf28aa0` |

## `observable_greedy`

- 存活天数取值集合（5 个）：2, 8, 11, 26, 60
- 存活天数：最小 2 · 中位数 **60** · 最大 60
- 首战（分母 = 真打起来的 29 局）：胜率 **58.62%** · 负率 41.37% —— lose 12 · win 17
- 吸收态命中：deadlock 5 · lucky_streak 4 · none 20

死锁日直方图（第几天卡死 → 几条世界线）：

- 第   2 天：#（1 条）
- 第   8 天：##（2 条）
- 第  11 天：#（1 条）
- 第  26 天：#（1 条）

逐条 run seed：

| run seed | 存活天数 | 停止原因 | 吸收态 | 死锁日 | 首战 | 终局气血 | 行囊 | 打过 | final_hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 2 | deadlock | deadlock | 2 | lose | 0 | 2 | 1 | `305e99a4bb77` |
| 8 | 60 | days_reached | none | — | win | 40 | 52 | 10 | `5d409d31b590` |
| 15 | 60 | days_reached | none | — | win | 40 | 62 | 8 | `d60fc85ace58` |
| 22 | 8 | deadlock | deadlock | 8 | lose | 0 | 7 | 2 | `2fe431a578e4` |
| 29 | 60 | days_reached | none | — | win | 40 | 63 | 6 | `9b08f467094c` |
| 36 | 60 | days_reached | none | — | lose | 43 | 58 | 8 | `f7cbd52684b2` |
| 43 | 60 | days_reached | none | — | win | 40 | 71 | 3 | `0f9d957cc71c` |
| 50 | 60 | days_reached | none | — | lose | 40 | 62 | 7 | `05337f6b0e14` |
| 57 | 60 | days_reached | lucky_streak | — | win | 60 | 73 | 7 | `fe1da5ed06b8` |
| 64 | 26 | deadlock | deadlock | 26 | lose | 0 | 26 | 3 | `eeeec5d1c141` |
| 71 | 60 | days_reached | lucky_streak | — | win | 40 | 65 | 5 | `c4b0781a66c9` |
| 78 | 60 | days_reached | none | — | lose | 37 | 74 | 4 | `b3ae22db56d0` |
| 85 | 60 | days_reached | none | — | win | 40 | 74 | 3 | `11ad3b5d6314` |
| 92 | 60 | days_reached | none | — | win | 40 | 70 | 4 | `17e4ea924bbc` |
| 99 | 60 | days_reached | none | — | win | 40 | 62 | 6 | `1670fe97ffb7` |
| 106 | 8 | deadlock | deadlock | 8 | lose | 0 | 7 | 2 | `c064abe80931` |
| 113 | 60 | days_reached | lucky_streak | — | lose | 55 | 75 | 3 | `bfcd03b19d7a` |
| 120 | 60 | days_reached | lucky_streak | — | win | 40 | 64 | 7 | `16c9c4263401` |
| 127 | 60 | days_reached | none | — | win | 40 | 70 | 5 | `070b18d1ceba` |
| 134 | 60 | days_reached | none | — | win | 40 | 68 | 6 | `ff36982329ad` |
| 141 | 60 | days_reached | none | — | win | 40 | 66 | 5 | `41a172bd39d8` |
| 148 | 60 | days_reached | none | — | win | 40 | 70 | 4 | `8d1e20406403` |
| 155 | 60 | days_reached | none | — | win | 60 | 76 | 5 | `4f4482825ec9` |
| 162 | 60 | days_reached | none | — | win | 40 | 72 | 6 | `f02ed9f58f70` |
| 169 | 11 | deadlock | deadlock | 11 | lose | 0 | 9 | 3 | `5e6625979e87` |
| 176 | 60 | days_reached | none | — | lose | 40 | 60 | 5 | `a3e23f46b742` |
| 183 | 60 | days_reached | none | — | win | 60 | 77 | 2 | `1435e14adf60` |
| 190 | 60 | days_reached | none | — | lose | 40 | 68 | 5 | `32ba3768905f` |
| 197 | 60 | days_reached | none | — | lose | 40 | 70 | 4 | `1363b2803d27` |

## `oracle_rollout`

- 存活天数取值集合（8 个）：2, 4, 8, 17, 18, 60, 61, 62
- 存活天数：最小 2 · 中位数 **60** · 最大 62
- 首战（分母 = 真打起来的 29 局）：胜率 **62.06%** · 负率 37.93% —— lose 11 · win 18
- 吸收态命中：deadlock 5 · free_production 2 · lucky_streak 4 · none 18

死锁日直方图（第几天卡死 → 几条世界线）：

- 第   2 天：#（1 条）
- 第   4 天：#（1 条）
- 第   8 天：#（1 条）
- 第  17 天：#（1 条）
- 第  18 天：#（1 条）

逐条 run seed：

| run seed | 存活天数 | 停止原因 | 吸收态 | 死锁日 | 首战 | 终局气血 | 行囊 | 打过 | final_hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 2 | deadlock | deadlock | 2 | lose | 0 | 2 | 1 | `305e99a4bb77` |
| 8 | 60 | days_reached | free_production | — | win | 7 | 39 | 10 | `323db5ff9820` |
| 15 | 60 | days_reached | none | — | win | 80 | 37 | 12 | `46c338e1dc1a` |
| 22 | 8 | deadlock | deadlock | 8 | lose | 0 | 7 | 2 | `2fe431a578e4` |
| 29 | 60 | days_reached | none | — | lose | 4 | 38 | 8 | `923e6a20bbe2` |
| 36 | 60 | days_reached | lucky_streak | — | lose | 10 | 38 | 11 | `bb583a5dad7b` |
| 43 | 60 | days_reached | none | — | win | 50 | 36 | 7 | `20b66bfbc987` |
| 50 | 60 | days_reached | none | — | lose | 30 | 33 | 7 | `ceb601f6e330` |
| 57 | 17 | deadlock | deadlock | 17 | lose | 0 | 12 | 3 | `d2e2b65c61a7` |
| 64 | 60 | days_reached | lucky_streak | — | win | 39 | 36 | 7 | `006f406957ff` |
| 71 | 60 | days_reached | none | — | win | 0 | 37 | 8 | `cefff5c1973b` |
| 78 | 61 | days_reached | none | — | win | 0 | 57 | 6 | `212a47c2126a` |
| 85 | 60 | days_reached | lucky_streak | — | lose | 0 | 33 | 5 | `8c18746ce428` |
| 92 | 62 | days_reached | none | — | lose | 120 | 46 | 6 | `d918fc7b537e` |
| 99 | 60 | days_reached | none | — | win | 90 | 35 | 9 | `c8330961bb98` |
| 106 | 60 | days_reached | none | — | win | 120 | 36 | 6 | `5a96788e8802` |
| 113 | 60 | days_reached | free_production | — | win | 120 | 51 | 2 | `b374eb3aa7b6` |
| 120 | 61 | days_reached | none | — | lose | 40 | 60 | 9 | `4f1951a83ca2` |
| 127 | 61 | days_reached | none | — | win | 120 | 47 | 11 | `04929ee8e3f2` |
| 134 | 61 | days_reached | lucky_streak | — | win | 10 | 42 | 9 | `c4e3014cfc08` |
| 141 | 60 | days_reached | none | — | win | 0 | 31 | 10 | `f2f041d6fd5d` |
| 148 | 60 | days_reached | none | — | lose | 40 | 35 | 8 | `ee76615662dd` |
| 155 | 60 | days_reached | none | — | win | 50 | 46 | 13 | `5df087415097` |
| 162 | 4 | deadlock | deadlock | 4 | win | 0 | 2 | 2 | `d2cdbfeabe39` |
| 169 | 60 | days_reached | none | — | win | 100 | 44 | 6 | `129e4332b2a1` |
| 176 | 18 | deadlock | deadlock | 18 | lose | 0 | 6 | 2 | `58ddd9ad3402` |
| 183 | 61 | days_reached | none | — | win | 45 | 41 | 9 | `a467badb2736` |
| 190 | 60 | days_reached | none | — | win | 20 | 37 | 7 | `7ee4b3bcd623` |
| 197 | 60 | days_reached | none | — | win | 40 | 39 | 7 | `374220b5c0ae` |

## 这个扫描看不见什么（诚实边界）

- **跑出一个分布 ≠ 这个分布说明了什么。** 它量的是「在这几条写死的策略下、这一段 run seed 上，
  玩家会在第几天走进死局」——**不回答**「这比 D-17 之前好在哪」（那要看死锁率与取值集合两栏一起读），
  更不回答「好得够不够」（那是用户拍板 A/B/C 的事）。
- **相邻种子重叠**（见顶部告示）：每一个百分比的置信度都低于它的位数看上去那样。
- **只有写死的几条策略**：它证明「这几条里哪条走得远」，不证明「不存在更优的第 N+1 条」。
  X2 之后这一条要读得更小心：`oracle_rollout` **不是最优策略**（1 层枚举 + 12 天定策略 rollout），
  故「内容太难 / 缺终局语义」两类是**上界**，「脚本不好」那一类是**下界**。
- **观察面的边界是本文件里的一份白名单，不是一个类型**：仓库里没有「玩家可见状态」这一层，
  `observable_ctx` 自己是吃整份 `state` 的 —— 靠签名门（收不到 `rng`）+ 键白名单 + 复用世界屏的
  披露函数三条门守着，**不是靠类型系统**。见该函数头「它做不到的隔离」。
- **不看叙事与乐趣 / 战斗内部一个字都没看**（同单局模式的边界）。
- **零磁盘副作用 = 不测存档往返**：run seed 的存档往返由 `test_game_state` 的毫秒往返门覆盖，不在此。
- **逐步日志不进本产物**：要看某一条世界线上「第几步发生了什么」，单独 `--seed <那一条>` 再跑一次。
