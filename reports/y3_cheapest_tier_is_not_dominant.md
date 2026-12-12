<!-- 本文件的下半段是当前代码树的真实产物（验收命令的原样输出），上半段头注为手写。 -->

# Y3：给「永久气血上限」定了价之后，那条循环还选不选？——**不选。而 Y2 那个「更强的证据」是反的**

> **产出时**：基线 HEAD `a67aa3a`，九道门全绿 + `tools.tests.*` 全绿，GUT **2138 → 2151 条 / 61 scripts**。
> 三份原始扫描：`reports/raw/y3_thrifty_scan.json`（A 的正式对照，7 条 policy）·
> `reports/raw/y3_probe_cap_above_days.json`（A 的第二轮，单 policy 探针）·
> `reports/raw/y3_after_fix_scan.json`（B 落地之后的复跑）。
>
> **本棒回答的问题（棒书 A）**：Y2 交回「`oracle_rollout` 20/29 条世界线落进 hp=1 的免费生产吸收态」，
> 并附了一句推论 ——「`oracle_score` 七位里没有任何一位是气血上限，那条策略**连自己付了什么都不知道**，
> 所以这是**更强**的证据，不是更弱的」。**给它补上那一位，它还会不会选那条循环？**

---

## 一、一句话

**不会。而且不选它的时候过得更好。** 同一段 29 条 run seed、同一份代码、只在打分里多一位「永久气血上限」：
`free_production` **20/29 → 3/29**、上限折损合计 **2664 → 192**、起身次数合计 **111 → 8**、
死锁 **1 → 0**，而**行囊件数合计从 1110 涨到 1223**。
**那条循环不是占优，它是一条看不见永久成本的策略的偏好。**

**但本棒还交回一件比这更要紧的事**：上面那句话差一点被我自己写成反的 —— 见 §四。

---

## 二、口径与样本纪律（先读这一段，下面每个数都要按它打折）

| 项 | 值 |
|---|---|
| 命令 | `--loopsim --seeds 1..200:7 --days 60 --policy all --out …` |
| 样本 | **29 条 run seed**（1, 8, 15, …, 197 —— 等差 step 7），每条 60 游戏日 |
| seed 取法 | 与 X2 / D-17c / Y2 **同一段 seed**，故可逐格对比 |
| 每格复跑 | 2 次独立跑，逐位一致（全部 `rerun_identical`） |
| 耗时 | 正式扫描 1 255 632 ms（≈ 20.9 分钟，两条 oracle 占绝大部分） |

**⚠️ 29 不是 29 个独立样本**（harness 自己在源码里写下的告示，引用必须一起带上）：
战斗种子是 `run_seed + battles_fought` 的**等差数列**，故 run k 的战斗序列与 run k+1 **逐项错位重叠**
（run k 的第 2 场 = run k+1 的第 1 场）。step 7 ≈ 单局战斗数量级，已是能做到的最稀疏梯，
但**每个百分比的有效样本量仍小于 29**。真正的独立抽样要让战斗种子从 `RngService.stream("battle")` 抽
（D-17 设计评议的代价 #4，不在 skeleton 一家范围）。

**0 命中一律报 95% 上界**：rule of three，0/29 → **10.34%**。故「死锁 0 条」应读作「≤ 10.34%」。

**每一个数都带策略名。**「这个游戏的死锁率 / 这个游戏的免费循环率」不存在（X2 之后立的规矩）。

### 2.1 对照是**受控**的，而且机械可证

新增的 `oracle_thrifty` 与 `oracle_rollout` **共用同一个 `decide_oracle`**，只差 `price_cap` 一个参数
（枚举、环路闸、rollout、并列定序、fallback 一行不差）。加完之后重跑，
**六条旧 policy 的每一格与 Y2 逐位相同 —— 含每一个 `final_hash`**（本棒用脚本逐字段比对过，`True`）。
也就是说：Y2 的读数在 `a67aa3a` 上可复现，且新策略是**纯增量**，没有扰动任何对照物。

**为什么是新增一条而不是改掉 `oracle_rollout`**（STATUS 0-Y2 第 1 条建议的是后者）：
改掉它 = X2 / D-17c / Y2 三份留档里所有 `oracle_rollout` 的读数**当场失去可复现的对照物**，
正是 0-X4 记下的那条纪律。新增一条 = 同一次扫描、同一份 JSON 里两行并排。

---

## 三、A 的答案：三行表

同一段 29 条 run seed，`--days 60`。中间一行是**我第一次做错的那一版**，留在这里是因为它就是 §四。

| 打分口径 | `free_production` | `lucky_streak` | 死锁 | 存活天数中位 | 行囊中位 | **上限折损合计** | **起身合计** |
|---|---|---|---|---|---|---|---|
| `oracle_rollout`：**不给上限定价**（Y2 的口径）| **20** | 3 | 1 | 60 | 37 | **2664** | **111** |
| `oracle_thrifty` v1：上限排在②「推进了几天」**之后** | **23** | 2 | 1 | 60 | 37 | 2520 | 105 |
| `oracle_thrifty` v2：上限排在②**之前**（**现行**）| **3** | 5 | **0** | 60 | 40 | **192** | **8** |
| —— 对照 `observable_greedy`（0 步前瞻、从不刻意进那条循环）| 0 | 4 | 0 | 60 | **68** | 192 | 8 |
| —— 对照 `greedy_near` | 0 | 3 | 2 | 60 | 56 | 1224 | 51 |

**三条读法，逐条**：

1. **v2 与 `observable_greedy` 的上限折损、起身次数完全相同（192 / 8）** —— 这不是巧合：
   一条真的把上限当钱看的前瞻策略，收敛到了那条**信息严格更少**的规则贪心早就在走的路上。
   换句话说，**那条循环从来不在有效前沿上**。
2. **不走那条循环的代价是负的**：v2 比 v1 少烧 2328 点永久上限，**行囊件数合计反而从 1128 涨到 1223**、
   死锁从 1 条变 0 条、存活天数中位数一天没少。**省下来的不是「牺牲产出换来的」。**
3. **`oracle_rollout` 一直被 `observable_greedy` 压着**：37 件 vs **68 件**、折损 2664 vs 192，
   两者都活满 60 天。也就是说 Y2 那 20/29 所在的那条策略，在它自己的目标（活着 + 攒东西）上
   **本来就输给一个瞎子**。这一条 Y2 的 JSON 里就有，只是没人算过。

### 3.1 逐格（`oracle_rollout` → 现行 `oracle_thrifty`）

| run seed | 不定价 | 上限在②之后 | 上限在②之前（现行）| 旧伤 | 行囊 |
|---|---|---|---|---|---|
| 1 | `none` | `free_production` | `none` | 96 → **24** | 40 → 40 |
| 8 | `free_production` | `none` | `none` | 96 → **0** | 38 → 42 |
| 15 | `none` | `free_production` | `none` | 96 → **0** | 39 → 37 |
| 22 | `free_production` | `free_production` | `none` | 96 → **24** | 41 → 42 |
| 29 | `free_production` | `free_production` | `none` | 96 → **0** | 43 → 43 |
| 36 | `lucky_streak` | `lucky_streak` | `lucky_streak` | 96 → **0** | 40 → 40 |
| 43 | `free_production` | `free_production` | `free_production` | 96 → **0** | 39 → 42 |
| 50 | `free_production` | `free_production` | `none` | 96 → **0** | 37 → 32 |
| 57 | `free_production` | `free_production` | `none` | 96 → **24** | 33 → 36 |
| 64 | `free_production` | `free_production` | `lucky_streak` | 96 → **0** | 35 → 37 |
| 71 | `free_production` | `free_production` | `none` | 96 → **0** | 34 → 32 |
| 78 | `free_production` | `free_production` | `none` | 96 → **0** | 34 → 57 |
| 85 | `none` | `free_production` | `lucky_streak` | 96 → **0** | 35 → 35 |
| 92 | `free_production` | `free_production` | `none` | 96 → **0** | 34 → 46 |
| 99 | `free_production` | `free_production` | `none` | 96 → **0** | 36 → 35 |
| 106 | `free_production` | `free_production` | `none` | 96 → **0** | 39 → 56 |
| 113 | `free_production` | `free_production` | `free_production` | 96 → **0** | 42 → 51 |
| 120 | `free_production` | `free_production` | `none` | 72 → **0** | 34 → 60 |
| 127 | `lucky_streak` | `free_production` | `free_production` | 96 → **0** | 47 → 50 |
| 134 | `free_production` | `free_production` | `lucky_streak` | 96 → **24** | 37 → 38 |
| 141 | `free_production` | `free_production` | `none` | 96 → **0** | 45 → 40 |
| 148 | `none` | `free_production` | `none` | 96 → **0** | 37 → 32 |
| 155 | `free_production` | `none` | `none` | 72 → **0** | 37 → 46 |
| 162 | `free_production` | `free_production` | `none` | 96 → **48** | 49 → 43 |
| 169 | `free_production` | `free_production` | `none` | 96 → **0** | 32 → 42 |
| 176 | `free_production` | `free_production` | `none` | 96 → **48** | 32 → 32 |
| 183 | `lucky_streak` | `lucky_streak` | `lucky_streak` | 24 → **0** | 61 → 61 |
| 190 | `deadlock` | `deadlock` | `none` | 96 → **0** | 23 → 37 |
| 197 | `none` | `none` | `none` | 96 → **0** | 37 → 39 |

**29 条里 22 条把旧伤降到 0**（一次起身都没按），剩下 7 条降到 24/48。

---

## 四、🔴 本棒最贵的一课：**那一位排在哪里，比「有没有那一位」重要得多**

我第一次把「永久气血上限」插在②「rollout 推进了几天」**之后**，理由写得像模像样：
「一条为了省上限而去死的策略不叫惜命叫自杀，所以①存活与②存活天数仍然压倒一切」。
跑出来 **23/29**、折损合计 **2520** —— 与完全不定价的 20/29 · 2664 几乎一模一样。

**我差一点就据此写下「那条循环对任何目标函数都好走，是真的支配」。**
那会是本棒的第一条结论，而它是错的。只把那一位往上挪**一格**，同样 29 条：**3/29 · 192**。

**病灶不在游戏里，在我的打分里**：②「rollout 推进了几天」的**上界恒为 `ORACLE_ROLLOUT_DAYS` = 12**,
它是**地平线的副产品**，与①「活过 rollout」几乎携带同一件事（活到头 ⟺ 推满 12 天）。
让一个 12 天的地平线读数压过一份**全项目唯一没有任何恢复通道**的资源，
等于给上限定了价、又立刻把价签盖住。

**这一课的形状，本仓已经见过两次**：X2 的「我们量的是那条脚本的死亡率，然后把它当成了游戏的死亡率」，
X4 的「用均值的空隙论证分布的空隙是换统计对象」。**这一次是：用一个目标函数的一次排序，
去论证「对任何目标函数都成立」。** 一条策略的读数**永远**只是那条策略的读数 ——
而「那条策略」包含它的打分里每一位的**先后**，不只是有哪些位。

**它现在有门**：`test_pricing_the_cap_inserts_exactly_one_position_right_after_surviving`
钉住位置，并附一条行为断言（「慢一点但上限完好」必须胜过「推满地平线但折了一份上限」）。
测试的注释里写着这两组读数与「谁要把这一位往下挪，先去复现它们」。

---

## 五、回棒书：Y2 那条推理，我判它**错**，而且理由比棒书给的更强一点

棒书判定 Y2 的「策略连自己付了什么都不知道 → 所以是更强的证据」是错的，理由是
「一条不给某项成本定价的策略**必然**过度花费那项成本」。**我同意，并且实测坐实了它**：
定价之后折损合计从 2664 掉到 192，也就是说**那 2664 里的 92.8% 是打分缺一位造成的**。

**但我要补一句棒书没说、而 Y2 自己的 JSON 里就有的**：不需要等这一棒，
Y2 那份数据里 `observable_greedy` 已经是 **行囊 68 件中位 · 折损 0 · 死锁 0**，
而 `oracle_rollout` 是 **37 件 · 折损 96 · 20/29 免费循环**。
**一条信息严格更少的策略，在两个维度上都碾压那条走进循环的策略。**
「更强的证据」这个说法在当时就可以被自己的对照组否掉 —— 只要把那两行并排看一眼。

**Y2 仍然对的那一半（我一个字都不改）**：三条规则的交点是**规则事实**，不是策略读数 ——
战果下界 0 · `MIN_ACTION_HP` = 1 · `rally` 落点 = 1，故**在 1 点血上输掉任何一场仗的实际代价恒为 1 点血**。
这一条与谁在玩、用什么目标函数都无关。它是 B 的全部理由，见下一节。

---

## 六、B：改了什么，以及**为什么它的正当性不是「堵漏洞」**

### 6.1 诚实前提：A 说它不占优，所以 B 不是在堵一个已被证明占优的漏洞

棒书写得很清楚：「如果不会了 → 那 20/29 就只是一条瞎眼策略的偏好，**B 的必要性要重估**」。
我重估了，结论是：**仍然要改，但理由换了，而且要小得多的一个改动。**

B 的理由是一条**policy-free 的实测**（同 X4 §B1 那一层的做法，零策略参与）：

| 同一个遭遇（竹林道埋伏）· 同一颗战斗种子（1）| 入场气血 | `hp_lost` | 终局 hp |
|---|---|---|---|
| 谷底入场 | **1** | **1** | −19 |
| 满血入场 | **120** | **120** | −8 |

**一场败仗的价码随玩家越穷而越小，在谷底降到 1。** 这正是设计评议留下的那条诊断
（「败北的价码是一张越穷折扣越大的价目表」）的极限形式，而 ROADMAP 那条贯穿纪律说：
**反向激励要在被利用之前修掉**（P1「被擒优于逃脱」与 D-13「HP=0 免费生产」都是事后才发现的）。

### 6.2 改法：**一场败仗的总代价不得低于一次起身的价钱**

`_outcome_deltas` 里**一条**条件 delta（玩家被打倒时）：

```
scar = clampi(COLLAPSE_HP_MAX_COST − hp_lost, 0, hp_max − COLLAPSE_HP_MAX_FLOOR)
```

血扣不够的那部分，落成**旧伤**（同一种货币、同一个常量、玩家看得见的同一个读数）。
新增两个 static 查询 `collapse_bruise` / `bruise_if_knocked_out_now`，**零新常量、零新状态字段、
零存档迁移**。

**逐条核棒书的四条约束**：

| 约束 | 核 |
|---|---|
| ① 不得引入「随天数自动变好」的机制 | 本段一个字都没碰 `current_day` |
| ② 不得靠禁用按钮解决 | **一颗按钮的 `disabled` 都没动** —— 明知要落旧伤也可能该拼那一趟，替玩家决定正是 `greedy_near` 的死法 |
| ③ 不得让「勉强起身」变难懂 | `hp_lost ≥ 24` 时折损**恰为 0** → **只要玩家是在 ≥24 点血上被打倒的，本段完全不发生**，序列仍是 120→96→72→48→24，「你还能倒下 4 次」一位没变。被收钱的只有「已经站不住了还硬撑」这一种打法 |
| ④ X6 的替换点纪律 | **替换点多一项**（这条 delta 与 X6 那一组同生共死：没有 `rally` 就没有「起身的价钱」可以对齐），已写进 CONTRACT。`MIN_ACTION_HP` 与战果落盘的 hp 下界 **一位未动** —— 改的是「hp 扣不动的那部分去哪」，不是那两个数本身 |

**它让那三个数不再重合的方式**：hp 的下界仍是 0、`MIN_ACTION_HP` 仍是 1、`rally` 落点仍是 1，
但**「一场败仗的代价」的下界从 `min(当前血, 伤害)` 变成了 `COLLAPSE_HP_MAX_COST`**。
谷底那一档从此不是最便宜的地方 —— 它是**最贵**的：血越少，落下的旧伤越多。

### 6.3 考虑过又否掉的三个（各自的理由）

| 候选 | 否掉的理由 |
|---|---|
| `rally` 落点改成 `MIN_ACTION_HP + k`（STATUS 记的第一个候选）| **只改数字不改经济**：农场每圈仍是「付 24 换回能行动」、圈数仍是 4、产出仍是每圈 3 件。而且 `MIN_ACTION_HP` 那段注释明写「多一点都是白送的血」 |
| 把折损搬到「被打倒」那一刻、让起身免费 | 账面**完全等价**（每圈仍 24、仍 4 圈），只是给同一笔钱换了个收费窗口。**改名不是修复** |
| 把 overkill（`outcome.hp` 的负数部分）整段计入折损 | 也能反转价目表，但**代价无界** —— 谷底挨一记黑风寨巡逻队就能把上限直接打到底，「还能倒下几次」从小整数变成一条谁也说不清的曲线，正是 `COLLAPSE_HP_MAX_FLOOR` 那段注释判出局的形状。（顺带：本棒实测那个 overkill 是 **19**，不是想象中的一百多） |

### 6.4 一笔必须一起付的账：**预警**

Y3 之前，一场败仗对上限的影响恒为 0，玩家不需要提前知道任何事；
之后，**带着不足一次起身价钱的血出门**多了一笔他事前看不见的钱 ——
而「在玩家看不见的地方收钱」正是 X3 那一整棒在修的东西。

故世界屏气血行在**玩家还站得住且此刻被打倒真的会折上限**时挂一句：`· 再败必添旧伤 N`。
**零新节点**（塞进既有那一行，`%Box` 子节点仍 22），数与判据一律去问 `SkeletonGameState`
（屏不复述那条算术 —— X3 的 `_heal_waste` 纪律），门是**差值形式**：
事先报的数必须**恰好**等于事后真掉的数。
它同时填掉 STATUS 0-X6 第 2 条记的那个缺口，且填的正是那条建议给出的最省形状。

### 6.5 若用户不接受 6.1 那条正当性

**这是一次两处回退**：`_outcome_deltas` 里那段 ①b delta + 世界屏那一句预警
（连同 `collapse_bruise` / `bruise_if_knocked_out_now` 与 `UI["vitals_next_defeat"]`）。
回退点在 CONTRACT 里逐一点名。**A 的结论不依赖 B**，两者可以分开取舍。

---

## 七、C：差值门与两次变异钉（分母 = 全量 GUT **2151 条 / 61 scripts**；还原用文件备份，非 `git checkout`）

### 7.1 门的原文

`test_game_state.test_losing_at_the_lowest_actionable_hp_is_strictly_worse_than_losing_at_full_hp`

两条路径打的是**同一个遭遇、同一颗战斗种子、同样输掉 N 场、同样起身 N 次**，
唯一差别是**入场气血**（一条恒在 `MIN_ACTION_HP`，一条恒在满血）。
故两条在「旧伤」上的差额**只可能来自那几场仗本身**。
对照路径**刻意把恢复通道当成免费的**（每轮直接把血写满，不去搜药）——
这只会让对照组更有利，故出口判据是一个**下界**：
**哪怕气血不要钱，谷底那条路在永久账上仍然严格更差。**

三段断言：① 前提（谷底那一场扣掉的血确实更少，policy-free 实测）· ② 差值 > 0 ·
③ 随次数累积（2 轮严格大于 1 轮，挡住「只收第一次的钱」）。

实测读数（`gut.p` 打出来的）：

```
[Y3] 同一场（竹林道埋伏 · 战斗种子 1）：入场气血 1 → hp_lost 1 · 终局 hp -19 ｜ 入场 120 → hp_lost 120 · 终局 hp -8
[Y3] 两轮之后的旧伤：谷底反复输 = 94 ｜ 正常打 = 48（起身各 2 次 = 各 48 点已含在内）
```

### 7.2 变异钉①：把修复整块删掉（`_outcome_deltas` 的 ①b）

**读数：2147 / 2151（4 条红，跨两份测试文件）。** 主门红字原文：

```
test_losing_at_the_lowest_actionable_hp_is_strictly_worse_than_losing_at_full_hp
[Failed]: [48] expected to be > than [48]:
  输掉战斗现在是免费的：在最低可行动血量（1）上反复输掉战斗，玩家看得见的「旧伤」与正常打**一样多**
  （都是 48）—— 也就是说那几场仗本身一点代价都没有产生，谷底那一档仍然是全游戏最便宜的地方，
  付一次起身的钱就能反复回去
[Failed]: [0] expected to be > than [0]:
  代价必须随次数累积 —— 只收第一次的钱，第 2 场起谷底又免费了，而「可重复」正是现行判据里的关键词
```

另三条：`test_the_bruise_never_pushes_the_cap_below_the_floor`（`[26] expected to equal [24]`）·
`test_a_defeat_whose_hp_lost_is_unreadable_is_fail_loud`（两条 `Expected push_error` 都没等到）·
`test_world_screen.test_the_warned_number_is_exactly_what_the_defeat_really_costs`
（`[0] expected to equal [21]：事先报的数（21）必须**恰好**等于事后真掉的数（120 → 120）—— 不等 = 屏在抄第二份规则`）。

**差值形式在这里做了它该做的事**：两条路径的读数**相等**（都是 48），
而任何「大于某个下界」的阈值断言在相等时照样成立。

### 7.3 变异钉②：把修复做成「不管掉了多少血一律收满一份」

**读数：2146 / 2151（5 条红，跨三份测试文件）。** 这一钉验的是约束 ③（别把「你还能倒下 4 次」弄没）：

```
test_a_defeat_above_the_price_of_standing_up_leaves_the_countable_four_untouched
[Failed]: ARRAY([72, 24, 24, 24]) != ARRAY([96, 72, 48, 24]).
[Failed]: [96] expected to equal [120]: 恰好付得起一次起身价钱的那一场败仗不得留下旧伤（边界值 hp_lost == 24）
```

以及 X6 自己的两条与 `test_skeleton_main` 的一条（`重启后上限仍是满值（存盘里带着 player.hp_max）`）。
**两钉合起来说明这组门不是单向的**：修复缺了会红，修复过头也会红。

### 7.4 harness 那一侧的三条新门（`test_loop_sim`）

`test_the_cap_blind_score_stays_bit_identical_to_the_version_the_old_reports_measured`
（关掉定价时仍是七位、且两份只差 `hp_max` 的 future 必须同分 —— 守的是 X2/D-17c/Y2 三份留档的对照物）·
`test_pricing_the_cap_inserts_exactly_one_position_right_after_surviving`（§四那一课的门）·
`test_the_rollout_reports_a_cap_that_the_rollout_itself_really_spent`
（**真跑一条 rollout**，要求它报回的上限严格低于入场值 —— 否则「给上限定价」是在给一个常量定价，
上面每一条都还是绿的白绿）·
`test_exactly_one_policy_prices_the_permanent_cap`（声明的穷尽性，逐条过 `ALL_POLICIES`）。

---

## 八、布局四个数（改 UI 的收尾动作）

**四个数与 X6 之后逐值相同，一位没变**：

- 新游戏（空行囊）内容最小高 **488px** · 残血 + 一瓶药 **496px**（可视 352px，靠 `ScrollContainer` 兜底）
- `%Back` 底边 **y = 356**
- **`%Box` 直接子节点 22 个**（Y3 零新节点 —— 预警塞进了既有的气血行）
- 「可去之处」首颗按钮顶边 **y = 68** < 折叠线 **y = 332**

**新增的一条读数（Y3 加的，因为原来只量了一侧）**：气血行有**两个**互斥的上界形态，
此前只量了力竭那一侧。

- 最长气血行（力竭 · 死局那一侧，**Y3 未改**）：**546px** / 可用 628px
  —— `第 999 天 · 气血 0/24（力竭，无法行动 · 行囊无药，此局已成死局，只能重开一局） · 旧伤 96`
- 最长「站得住」气血行（**含 Y3 的预警**，新量）：**420px** / 可用 628px
  —— `第 999 天 · 气血 1/96（重伤） · 旧伤 24 · 再败必添旧伤 23 · 伤药 9`

两者**互斥**（预警只在 `can_act` 时挂，死局那一档 `can_act` 为假），故 546px 仍是全屏上界，
余量 82px 一点没被吃掉。两条都由 `test_vitals_line_stays_a_single_line` 量着并 `gut.p` 出来。

---

## 九、这份留档看不见什么（诚实边界）

- **`oracle_thrifty` 仍然不是最优策略**（1 层枚举 + 定策略 rollout，rollout 那一段走的还是
  `observable_greedy`）。它证明的是「**存在**一个把上限当钱看的目标函数，在它之下那条循环不被选中」，
  **不证明**「任何珍惜上限的玩家都不会走它」。方向性误差与 X2 那条同型：
  这只让「不占优」这个结论更强（更强的策略只会更少地走进去），不让它更弱。
- **`free_production` 这个判据本身对 X6 之后的世界是钝的**：`detect_free_production` 只看
  `hp / items / healed / battles` 四个量，**samples 里根本没有 `hp_max`** ——
  也就是说一段「气血恒为 1、上限从 120 折到 24」的窗口，它照样叫「**免费**生产」。
  本棒**刻意没有改它**（改判据要有第二份扫描证明新判据在已知下界上仍然红，同 Y2 对
  `WIRING_GATE_MIN_DISTINCT_DAYS` 的处理），修法与必须复现的下界写在 STATUS「下次建议 0-Y3」。
- **一位打分的排序改变结论这件事，只在这一位上验过**。其余六位的先后**从来没有人验过**，
  而 §四说明那是个真实的风险面。
- **B 的长期影响只由 §十的那一次复跑覆盖**：29 条 run seed、6 条策略 + 1 条新策略，
  与 A 同一段 seed。它**不是**平衡验收 —— 「谷底挨打更贵」对真人玩家的手感，本 harness 一个字都测不了。
- **相邻 seed 重叠**（见 §二）：每个百分比的有效样本量小于 29。
- **战斗内部一个字没看**：只读 `report.result` / `outcome.units[].hp` / `outcome.units[].hp_lost`。
- **`WIRING_GATE_MIN_DISTINCT_DAYS` 那道假红仍在**（Y2 交回的诊断，本棒同样没动它）：
  下半段报告里那几行「不通过（run seed 没有真的换掉整整一局）」是**假红** ——
  同一份 JSON 里每条策略 29 个 `final_hash` 两两不同。修法在 STATUS 0-Y2 第 3 条。

---

## 十、B 落地之后的复跑（同一段 29 条 run seed，`reports/raw/y3_after_fix_scan.json`）

耗时 1 544 214 ms（≈ 25.7 分钟），**每一格同 run seed 独立跑两遍逐位一致**。
`oracle_thrifty` 那一列的「前」取自探针（现行排序、B 之前），其余取自正式扫描。

| policy | 死锁 前→后 | `free_production` 前→后 | 上限折损合计 前→后 | 行囊合计 前→后 | 存活中位 前→后 |
|---|---|---|---|---|---|
| `greedy_near` | 2 → **7** | 0 → 0 | 1224 → 1200 | 1615 → 1534 | 60 → 60 |
| `observable_greedy` | 0 → **0** | 0 → 0 | 192 → **227** | 1946 → 1947 | 60 → 60 |
| `oracle_rollout` | 1 → 2 | **20 → 6** | 2664 → 2530 | 1110 → 1167 | 60 → 61 |
| `oracle_thrifty`（现行排序）| 0 → 1 | 3 → 3 | 192 → **317** | 1223 → 1210 | 60 → 60 |
| `boss_rush` | 14 → **20** | 5 → 5 | 2112 → 2046 | 831 → 727 | 60 → **50** |
| `hoard` | 29 → 29 | 0 → 0 | 24 → 87 | 622 → 622 | 17 → 17 |
| `exploit_zero` | 29 → 29 | 0 → 0 | 240 → 483 | 254 → 254 | 12 → 12 |

**四条读法**：

1. **`observable_greedy` 几乎没被碰到**：死锁 **0/29 → 0/29**、行囊合计 1946 → 1947、存活中位不变，
   29 局一共只多付了 **35 点**永久上限（1.2 点/局）。**一条会管药的打法，B 对它近乎不存在** ——
   这正是约束③要的形状（收钱的只有「已经站不住了还硬撑」那一种打法）。
2. **`greedy_near` 的死锁从 2/29 涨到 7/29（6.90% → 24.14%）**，而**那 7 条全部被三分类判成
   `script_too_dumb`**（同一条 seed 上 `observable_greedy` 活满 60 天），
   **`endgame_semantics_missing` 仍是 0/29**（95% 上界 10.34%）。
   **即：B 让「不管药、薄血硬走」这条打法更容易走死，但没有造出任何一条「规则不提供出路」的世界线。**
   `greedy_near` 的病灶从 X2 起就写在 STATUS 里（`best_medicine` 在缺口塞不下时挑回血最少的硬灌 →
   真需要时行囊是空的），B 只是让那个病灶开始收费。
3. **`oracle_rollout`（不给上限定价的那条）的 `free_production` 从 20/29 掉到 6/29** ——
   **它自己没变，是它要付的钱变了**：那条循环的每一圈从「24 点」涨到「47 点」（23 + 24），
   于是同样一副瞎眼打分也走不了那么多圈。这是 B 直接作用在病灶上的读数。
4. **`boss_rush` 是代价最明显的一条**（死锁 14 → 20、存活中位 60 → 50）：它的用药纪律是「半血以下才喝」，
   于是常年在薄血上挑强敌。**照实记账**：这一条是 B 的真实副作用，不是噪声；
   它是否该被 `boss_rush` 承受，取决于「顶着残血硬打 boss」是不是该被劝阻 —— 我认为是，但那是设计判断，
   不是这份数据能定的。

**⚠️ 这一节不是平衡验收**：它回答的是「B 有没有把闭环打坏」（没有 —— 会管药的那条打法一位没动、
真死局仍是 0/29），**不回答**「B 对真人玩家的手感是变好还是变差」。后者要真人试玩，本 harness 一个字都测不了。

---
---

# 以下为验收命令的原样输出（`reports/raw/y3_after_fix_scan.md`，B 落地之后的复跑）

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
- policies: greedy_near, hoard, exploit_zero, boss_rush, observable_greedy, oracle_rollout, oracle_thrifty
- engine: 4.6.2-stable (official)
- 生成时间: 2026-07-30T10:39:11
- 耗时: 1544214 ms（含每一格的二次确定性复跑）
- 确定性：每一格同 run seed 独立跑两遍逐位一致：**是**

## 头号交付：7 次死亡的三分类（同一 seed 上三者的生存差）

> **名字没撒谎**：`observable_greedy` 是**0 步前瞻**的规则贪心（只吃世界屏真的渲染出来的字段），
> `oracle_rollout` 是 **1 层枚举 + 12 天定策略 rollout**（每个能按的动作各真按一遍，再用
> `observable_greedy` 从各自的结果往下真跑，比谁活得好）。**两条都不是最优策略**，
> 故「内容太难 / 缺终局语义」两类是**上界**（更强的策略只会把它们变小），
> 「脚本不好」那一类是**下界**（更强的策略只会把它变大）。

| 分类 | 判据（**从上往下第一条命中的算数**）| 条数 | 意味着 |
|---|---|---|---|
| `script_too_dumb` | **观察面活下来了** | **7** | **不是真发现** —— 只看世界屏就躲得过 |
| `information_gap` | 观察面死、前瞻活 | **0** | 玩家有能力但看不见 → 补 UI/情报 |
| `content_too_hard` | 两条都死，但死局清扫**找得到**能改状态的动作 | **0** | 调内容（遭遇难度/掉表/tile 布局）|
| `endgame_semantics_missing` | 两条都死，且清扫**一个动作都改不动** | **0** | **这才是「气血归零之后该发生什么」（A/B/C）的证据** |

- 格数 29；其中 `greedy_near` 走进死锁 **7** 条（上表四类之和）。
- 逐档计数（含 `no_death` = `greedy_near` 本来就没死的那些）：no_death 22 · script_too_dumb 7

逐条 run seed（`—` = 没走进死锁）：

| run seed | 分类 | `greedy_near` | `observable_greedy` | `oracle_rollout` | 前瞻卡死时还有没有出路 |
|---|---|---|---|---|---|
| 1 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 8 | `script_too_dumb` | 第 44 天卡死 | 60 天 — | 61 天 — | — |
| 15 | `script_too_dumb` | 第 53 天卡死 | 60 天 — | 61 天 — | — |
| 22 | `script_too_dumb` | 第 32 天卡死 | 60 天 — | 第 21 天卡死 | **无出路** |
| 29 | `script_too_dumb` | 第 56 天卡死 | 60 天 — | 61 天 — | — |
| 36 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 43 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 50 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 57 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 64 | `script_too_dumb` | 第 29 天卡死 | 60 天 — | 60 天 — | — |
| 71 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 78 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 85 | `no_death` | 60 天 — | 60 天 — | 62 天 — | — |
| 92 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 99 | `no_death` | 60 天 — | 60 天 — | 62 天 — | — |
| 106 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 113 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 120 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 127 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 134 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 141 | `no_death` | 60 天 — | 60 天 — | 62 天 — | — |
| 148 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 155 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 162 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 169 | `script_too_dumb` | 第 44 天卡死 | 60 天 — | 60 天 — | — |
| 176 | `script_too_dumb` | 第 44 天卡死 | 60 天 — | 第 19 天卡死 | **无出路** |
| 183 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 190 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 197 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |

## 头号读数：终局死锁率

| policy | 格数 | 走进终局死锁 | 死锁率 | 存活天数中位数 | 存活天数取值集合 size |
|---|---|---|---|---|---|
| `greedy_near` | 29 | 7 | **24.13%** | 60 | 6 |
| `hoard` | 29 | 29 | **100.00%** | 17 | 10 |
| `exploit_zero` | 29 | 29 | **100.00%** | 12 | 8 |
| `boss_rush` | 29 | 20 | **68.96%** | 50 | 14 |
| `observable_greedy` | 29 | 0 | **0.00%** | 60 | 1 |
| `oracle_rollout` | 29 | 2 | **6.89%** | 61 | 5 |
| `oracle_thrifty` | 29 | 1 | **3.44%** | 60 | 4 |

## 接线门（**不是疗效门**）

> 判据：存活天数的**取值集合 size ≥ 10**（D-17 设计评议按 `--seeds 1..200:7 --days 60`
> `--policy greedy_near` 那 29 条钉的）。**它不能被失败值满足**：run seed 完全没接 → size = **1**；
> 只接了战斗线（D-17a 之前的半成品）→ 实测 44 条塌成 4 个取值 `{2, 8, 41, 60}`，size = **4**。
> **只有世界流也真的换了根，取值才可能散开。**
>
> ⚠️ **它绿了只说明「run seed 真的同时喂到了两条线」，一个字都不说明「死锁修好了」。**
> 死锁那件事在上一张表里，而 D-17 按设计**刻意不修它**（见 STATUS 顶部那张 A/B/C 三候选表）。

- `greedy_near`：取值集合 size = **6**（需 ≥ 10）→ **不通过（run seed 没有真的换掉整整一局）**
- `hoard`：取值集合 size = **10**（需 ≥ 10）→ **通过**
- `exploit_zero`：取值集合 size = **8**（需 ≥ 10）→ **不通过（run seed 没有真的换掉整整一局）**
- `boss_rush`：取值集合 size = **14**（需 ≥ 10）→ **通过**
- `observable_greedy`：取值集合 size = **1**（需 ≥ 10）→ **不通过（run seed 没有真的换掉整整一局）**
- `oracle_rollout`：取值集合 size = **5**（需 ≥ 10）→ **不通过（run seed 没有真的换掉整整一局）**
- `oracle_thrifty`：取值集合 size = **4**（需 ≥ 10）→ **不通过（run seed 没有真的换掉整整一局）**

## `greedy_near`

- 存活天数取值集合（6 个）：29, 32, 44, 53, 56, 60
- 存活天数：最小 29 · 中位数 **60** · 最大 60
- 首战（分母 = 真打起来的 29 局）：胜率 **58.62%** · 负率 41.37% —— lose 12 · win 17
- 吸收态命中：deadlock 7 · lucky_streak 3 · none 19

死锁日直方图（第几天卡死 → 几条世界线）：

- 第  29 天：#（1 条）
- 第  32 天：#（1 条）
- 第  44 天：###（3 条）
- 第  53 天：#（1 条）
- 第  56 天：#（1 条）

逐条 run seed：

| run seed | 存活天数 | 停止原因 | 吸收态 | 死锁日 | 首战 | 终局气血 | 行囊 | 打过 | final_hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 60 | days_reached | none | — | lose | 31 | 55 | 5 | `978c7f9f7631` |
| 8 | 44 | deadlock | deadlock | 44 | win | 0 | 35 | 7 | `efb6103f91d5` |
| 15 | 53 | deadlock | deadlock | 53 | win | 0 | 49 | 8 | `0b2d76070f6c` |
| 22 | 32 | deadlock | deadlock | 32 | lose | 0 | 28 | 6 | `377c0b5e4709` |
| 29 | 56 | deadlock | deadlock | 56 | win | 0 | 55 | 6 | `3a11dd3ec6a7` |
| 36 | 60 | days_reached | lucky_streak | — | lose | 43 | 52 | 8 | `6892f1554ee4` |
| 43 | 60 | days_reached | none | — | win | 120 | 53 | 3 | `c22e3af4b07c` |
| 50 | 60 | days_reached | none | — | lose | 44 | 55 | 7 | `141d5de60a23` |
| 57 | 60 | days_reached | none | — | win | 120 | 55 | 7 | `7861aa1202cb` |
| 64 | 29 | deadlock | deadlock | 29 | lose | 0 | 29 | 4 | `4bd0c71c5057` |
| 71 | 60 | days_reached | none | — | win | 1 | 56 | 5 | `f0ab2f6942e9` |
| 78 | 60 | days_reached | none | — | lose | 120 | 59 | 4 | `18761377ebef` |
| 85 | 60 | days_reached | none | — | win | 96 | 64 | 3 | `1df2ea8ca80d` |
| 92 | 60 | days_reached | none | — | win | 31 | 58 | 4 | `44a12cda794f` |
| 99 | 60 | days_reached | none | — | win | 1 | 56 | 6 | `cd70ecfb839a` |
| 106 | 60 | days_reached | none | — | lose | 48 | 56 | 7 | `46040ab957f9` |
| 113 | 60 | days_reached | none | — | lose | 120 | 65 | 3 | `14dc80efa6a3` |
| 120 | 60 | days_reached | none | — | win | 31 | 56 | 7 | `5c18ed3ac47f` |
| 127 | 60 | days_reached | none | — | win | 17 | 54 | 5 | `717c4a9a836c` |
| 134 | 60 | days_reached | none | — | win | 11 | 56 | 6 | `221143acb036` |
| 141 | 60 | days_reached | lucky_streak | — | win | 54 | 55 | 5 | `fcadf99a4ea7` |
| 148 | 60 | days_reached | none | — | win | 51 | 52 | 4 | `b4e1d863d7ab` |
| 155 | 60 | days_reached | none | — | win | 120 | 70 | 5 | `0acff7119a14` |
| 162 | 60 | days_reached | none | — | win | 108 | 53 | 6 | `ac670a8820ff` |
| 169 | 44 | deadlock | deadlock | 44 | lose | 0 | 39 | 7 | `40cf5df14b6f` |
| 176 | 44 | deadlock | deadlock | 44 | lose | 0 | 41 | 5 | `411ab00dad7e` |
| 183 | 60 | days_reached | none | — | win | 120 | 68 | 2 | `429d669c6018` |
| 190 | 60 | days_reached | none | — | lose | 1 | 53 | 5 | `aaad79863b64` |
| 197 | 60 | days_reached | lucky_streak | — | lose | 21 | 57 | 4 | `b02bca0f0ed5` |

## `hoard`

- 存活天数取值集合（10 个）：5, 8, 11, 14, 17, 20, 23, 26, 29, 32
- 存活天数：最小 5 · 中位数 **17** · 最大 32
- 首战（分母 = 真打起来的 29 局）：胜率 **58.62%** · 负率 41.37% —— lose 12 · win 17
- 吸收态命中：deadlock 29

死锁日直方图（第几天卡死 → 几条世界线）：

- 第   5 天：###（3 条）
- 第   8 天：####（4 条）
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
| 1 | 8 | deadlock | deadlock | 8 | lose | 0 | 10 | 2 | `b763e9e7e18a` |
| 8 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 2 | `9f1e0b5f3006` |
| 15 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 2 | `72e9722d461d` |
| 22 | 5 | deadlock | deadlock | 5 | lose | 0 | 6 | 1 | `752f901d9daa` |
| 29 | 14 | deadlock | deadlock | 14 | win | 0 | 18 | 2 | `6fa20bcafc29` |
| 36 | 17 | deadlock | deadlock | 17 | lose | 0 | 22 | 1 | `1e58435f21bc` |
| 43 | 26 | deadlock | deadlock | 26 | win | 0 | 34 | 2 | `06031713f0e0` |
| 50 | 8 | deadlock | deadlock | 8 | lose | 0 | 10 | 1 | `3614f790666a` |
| 57 | 20 | deadlock | deadlock | 20 | win | 0 | 26 | 4 | `7c2f42519bc8` |
| 64 | 14 | deadlock | deadlock | 14 | lose | 0 | 18 | 1 | `f28d12702679` |
| 71 | 32 | deadlock | deadlock | 32 | win | 0 | 42 | 2 | `c547c60bfe97` |
| 78 | 8 | deadlock | deadlock | 8 | lose | 0 | 10 | 1 | `bb1d2d71c300` |
| 85 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 2 | `b04b6f1c1135` |
| 92 | 11 | deadlock | deadlock | 11 | win | 0 | 14 | 2 | `2feef4482f75` |
| 99 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 3 | `e1954ed5014c` |
| 106 | 5 | deadlock | deadlock | 5 | lose | 0 | 6 | 1 | `efb40c78c5ae` |
| 113 | 29 | deadlock | deadlock | 29 | lose | 0 | 38 | 1 | `5b0327f4377b` |
| 120 | 20 | deadlock | deadlock | 20 | win | 0 | 26 | 2 | `b135cb208ac2` |
| 127 | 20 | deadlock | deadlock | 20 | win | 0 | 26 | 2 | `7e887506f1d0` |
| 134 | 26 | deadlock | deadlock | 26 | win | 0 | 34 | 2 | `4e18eaa02e07` |
| 141 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 2 | `9ebf0aa75105` |
| 148 | 29 | deadlock | deadlock | 29 | win | 0 | 38 | 2 | `d2dd25839ca7` |
| 155 | 23 | deadlock | deadlock | 23 | win | 0 | 30 | 2 | `7057ede0d83d` |
| 162 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 3 | `6cf367619c1f` |
| 169 | 5 | deadlock | deadlock | 5 | lose | 0 | 6 | 1 | `73168e2e0831` |
| 176 | 11 | deadlock | deadlock | 11 | lose | 0 | 14 | 1 | `409dafe07472` |
| 183 | 29 | deadlock | deadlock | 29 | win | 0 | 38 | 2 | `89f62ce0e5e7` |
| 190 | 8 | deadlock | deadlock | 8 | lose | 0 | 10 | 1 | `464f752bbd75` |
| 197 | 11 | deadlock | deadlock | 11 | lose | 0 | 14 | 1 | `0946bce1e0fd` |

## `exploit_zero`

- 存活天数取值集合（8 个）：7, 12, 14, 20, 23, 26, 38, 50
- 存活天数：最小 7 · 中位数 **12** · 最大 50
- 首战（分母 = 真打起来的 29 局）：胜率 **27.58%** · 负率 72.41% —— lose 21 · win 8
- 吸收态命中：deadlock 29

死锁日直方图（第几天卡死 → 几条世界线）：

- 第   7 天：#############（13 条）
- 第  12 天：########（8 条）
- 第  14 天：##（2 条）
- 第  20 天：##（2 条）
- 第  23 天：#（1 条）
- 第  26 天：#（1 条）
- 第  38 天：#（1 条）
- 第  50 天：#（1 条）

逐条 run seed：

| run seed | 存活天数 | 停止原因 | 吸收态 | 死锁日 | 首战 | 终局气血 | 行囊 | 打过 | final_hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 38 | deadlock | deadlock | 38 | lose | 0 | 39 | 3 | `e17ba98a4cf5` |
| 8 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `45c5b8d4380c` |
| 15 | 14 | deadlock | deadlock | 14 | lose | 0 | 7 | 3 | `4c6d2966b532` |
| 22 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 3 | `4d1527ee2f51` |
| 29 | 50 | deadlock | deadlock | 50 | lose | 0 | 55 | 5 | `5905baee2e85` |
| 36 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `d3a0514cea8d` |
| 43 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `4eb176bff59a` |
| 50 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `7ebd164f656c` |
| 57 | 14 | deadlock | deadlock | 14 | lose | 0 | 7 | 3 | `804d1c642390` |
| 64 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `5c9f5a7cd7ca` |
| 71 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `268a7524f4cd` |
| 78 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `5c00aa64b4ff` |
| 85 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `6eb823f74f61` |
| 92 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `e561c4629fdd` |
| 99 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `4ab95b869f50` |
| 106 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `0c6f0801b5e5` |
| 113 | 26 | deadlock | deadlock | 26 | lose | 0 | 23 | 2 | `924cdb408aeb` |
| 120 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `255841c04ee3` |
| 127 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `93b143fb70ce` |
| 134 | 23 | deadlock | deadlock | 23 | lose | 0 | 19 | 3 | `d07d6cb966e3` |
| 141 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `1231b757c472` |
| 148 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `864783b91722` |
| 155 | 20 | deadlock | deadlock | 20 | lose | 0 | 15 | 2 | `18468fe4fb46` |
| 162 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `5567345333d8` |
| 169 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `0ee4af4cd091` |
| 176 | 20 | deadlock | deadlock | 20 | lose | 0 | 15 | 2 | `a8146c47916d` |
| 183 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `2957728dd33d` |
| 190 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `bb6f9486f689` |
| 197 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `4ad7fc2cb3a7` |

## `boss_rush`

- 存活天数取值集合（14 个）：14, 26, 28, 30, 40, 42, 44, 46, 48, 50, 54, 56, 58, 60
- 存活天数：最小 14 · 中位数 **50** · 最大 60
- 首战（分母 = 真打起来的 29 局）：胜率 **82.75%** · 负率 17.24% —— lose 5 · win 24
- 吸收态命中：deadlock 20 · free_production 5 · lucky_streak 1 · none 3

死锁日直方图（第几天卡死 → 几条世界线）：

- 第  14 天：#（1 条）
- 第  26 天：#（1 条）
- 第  28 天：###（3 条）
- 第  30 天：##（2 条）
- 第  40 天：#（1 条）
- 第  42 天：##（2 条）
- 第  44 天：##（2 条）
- 第  46 天：#（1 条）
- 第  48 天：#（1 条）
- 第  50 天：##（2 条）
- 第  54 天：##（2 条）
- 第  56 天：#（1 条）
- 第  58 天：#（1 条）

逐条 run seed：

| run seed | 存活天数 | 停止原因 | 吸收态 | 死锁日 | 首战 | 终局气血 | 行囊 | 打过 | final_hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 26 | deadlock | deadlock | 26 | lose | 0 | 16 | 3 | `1fa27419e39d` |
| 8 | 58 | deadlock | deadlock | 58 | win | 0 | 30 | 13 | `818e89176fee` |
| 15 | 30 | deadlock | deadlock | 30 | win | 0 | 16 | 6 | `a2635037df44` |
| 22 | 30 | deadlock | deadlock | 30 | win | 0 | 13 | 7 | `9d42edf4ee1c` |
| 29 | 48 | deadlock | deadlock | 48 | win | 0 | 27 | 6 | `195d5e259377` |
| 36 | 60 | days_reached | free_production | — | win | 11 | 34 | 9 | `584d6f801749` |
| 43 | 60 | days_reached | none | — | win | 64 | 38 | 6 | `0692ce4e7ac9` |
| 50 | 14 | deadlock | deadlock | 14 | win | 0 | 8 | 6 | `1a0c7c0107f8` |
| 57 | 46 | deadlock | deadlock | 46 | win | 0 | 23 | 10 | `af85d6d10cbf` |
| 64 | 44 | deadlock | deadlock | 44 | lose | 0 | 19 | 5 | `ac516028f09c` |
| 71 | 60 | days_reached | none | — | win | 21 | 33 | 7 | `a1ebbed17dd0` |
| 78 | 28 | deadlock | deadlock | 28 | lose | 0 | 13 | 5 | `c386dc877140` |
| 85 | 60 | days_reached | none | — | win | 3 | 31 | 6 | `e15eb117228a` |
| 92 | 56 | deadlock | deadlock | 56 | win | 0 | 30 | 7 | `7f22882c3d91` |
| 99 | 50 | deadlock | deadlock | 50 | win | 0 | 32 | 8 | `c7f1d1ac022d` |
| 106 | 60 | days_reached | lucky_streak | — | win | 21 | 28 | 10 | `50be30a46265` |
| 113 | 60 | days_reached | free_production | — | win | 1 | 31 | 5 | `80dfe467e185` |
| 120 | 54 | deadlock | deadlock | 54 | win | 0 | 27 | 10 | `1de12126f9c1` |
| 127 | 42 | deadlock | deadlock | 42 | win | 0 | 21 | 7 | `041bb3bc853c` |
| 134 | 28 | deadlock | deadlock | 28 | win | 0 | 18 | 4 | `8254b95e2613` |
| 141 | 60 | days_reached | free_production | — | win | 63 | 41 | 8 | `48009fb2f9fa` |
| 148 | 42 | deadlock | deadlock | 42 | win | 0 | 20 | 7 | `5cdd6aaa9028` |
| 155 | 40 | deadlock | deadlock | 40 | win | 0 | 23 | 6 | `ab6df0d22ea6` |
| 162 | 28 | deadlock | deadlock | 28 | lose | 0 | 16 | 5 | `8bdf6a4f1fa7` |
| 169 | 50 | deadlock | deadlock | 50 | win | 0 | 25 | 8 | `2ab171cc09f8` |
| 176 | 60 | days_reached | free_production | — | win | 31 | 29 | 6 | `1a8deb005dc3` |
| 183 | 44 | deadlock | deadlock | 44 | win | 0 | 26 | 6 | `fdf8c72c9ed8` |
| 190 | 54 | deadlock | deadlock | 54 | lose | 0 | 29 | 6 | `f833ebc07190` |
| 197 | 60 | days_reached | free_production | — | win | 11 | 30 | 8 | `a0660ff1b26c` |

## `observable_greedy`

- 存活天数取值集合（1 个）：60
- 存活天数：最小 60 · 中位数 **60** · 最大 60
- 首战（分母 = 真打起来的 29 局）：胜率 **58.62%** · 负率 41.37% —— lose 12 · win 17
- 吸收态命中：lucky_streak 4 · none 25

死锁日直方图（第几天卡死 → 几条世界线）：

- （无死锁）

逐条 run seed：

| run seed | 存活天数 | 停止原因 | 吸收态 | 死锁日 | 首战 | 终局气血 | 行囊 | 打过 | final_hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 60 | days_reached | none | — | lose | 30 | 71 | 5 | `d3ff6514f19d` |
| 8 | 60 | days_reached | none | — | win | 40 | 52 | 10 | `ae5502b9c94b` |
| 15 | 60 | days_reached | none | — | win | 40 | 62 | 8 | `6794ffeaf39a` |
| 22 | 60 | days_reached | none | — | lose | 20 | 59 | 12 | `b3cb6241b80f` |
| 29 | 60 | days_reached | none | — | win | 40 | 63 | 6 | `260ddf1fda26` |
| 36 | 60 | days_reached | none | — | lose | 43 | 58 | 8 | `9a5ee324c571` |
| 43 | 60 | days_reached | none | — | win | 40 | 71 | 3 | `e855e5fd634a` |
| 50 | 60 | days_reached | none | — | lose | 40 | 62 | 7 | `9cd27faf6840` |
| 57 | 60 | days_reached | lucky_streak | — | win | 60 | 73 | 7 | `9cc2c94d8147` |
| 64 | 60 | days_reached | none | — | lose | 30 | 68 | 6 | `f6eae766f5ee` |
| 71 | 60 | days_reached | lucky_streak | — | win | 40 | 65 | 5 | `07f5f3ab8bf7` |
| 78 | 60 | days_reached | none | — | lose | 37 | 74 | 4 | `78a142efe1ea` |
| 85 | 60 | days_reached | none | — | win | 40 | 74 | 3 | `45ff4528058a` |
| 92 | 60 | days_reached | none | — | win | 40 | 70 | 4 | `a63442135bce` |
| 99 | 60 | days_reached | none | — | win | 40 | 62 | 6 | `f74cfbdd5b3e` |
| 106 | 60 | days_reached | none | — | lose | 30 | 61 | 7 | `51602e607520` |
| 113 | 60 | days_reached | lucky_streak | — | lose | 55 | 75 | 3 | `2c5b725fb177` |
| 120 | 60 | days_reached | lucky_streak | — | win | 40 | 64 | 7 | `c5b6e328199b` |
| 127 | 60 | days_reached | none | — | win | 40 | 70 | 5 | `00d12ca278bf` |
| 134 | 60 | days_reached | none | — | win | 40 | 68 | 6 | `afd61a62f3e2` |
| 141 | 60 | days_reached | none | — | win | 40 | 66 | 5 | `be5c1054b1e1` |
| 148 | 60 | days_reached | none | — | win | 40 | 70 | 4 | `198b8e192dbd` |
| 155 | 60 | days_reached | none | — | win | 60 | 76 | 5 | `e92a7ac4813f` |
| 162 | 60 | days_reached | none | — | win | 40 | 72 | 6 | `d164afa89976` |
| 169 | 60 | days_reached | none | — | lose | 30 | 66 | 7 | `bb3ad3f4c351` |
| 176 | 60 | days_reached | none | — | lose | 40 | 60 | 5 | `6aefc5d2e3b5` |
| 183 | 60 | days_reached | none | — | win | 60 | 77 | 2 | `24c72a2dc4be` |
| 190 | 60 | days_reached | none | — | lose | 40 | 68 | 5 | `af30d0fc17f5` |
| 197 | 60 | days_reached | none | — | lose | 40 | 70 | 4 | `f6f143dbb6b4` |

## `oracle_rollout`

- 存活天数取值集合（5 个）：19, 21, 60, 61, 62
- 存活天数：最小 19 · 中位数 **61** · 最大 62
- 首战（分母 = 真打起来的 29 局）：胜率 **55.17%** · 负率 44.82% —— lose 13 · win 16
- 吸收态命中：deadlock 2 · free_production 6 · lucky_streak 4 · none 17

死锁日直方图（第几天卡死 → 几条世界线）：

- 第  19 天：#（1 条）
- 第  21 天：#（1 条）

逐条 run seed：

| run seed | 存活天数 | 停止原因 | 吸收态 | 死锁日 | 首战 | 终局气血 | 行囊 | 打过 | final_hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 60 | days_reached | none | — | lose | 10 | 39 | 8 | `b161ec27ade9` |
| 8 | 61 | days_reached | none | — | win | 17 | 38 | 12 | `37a3b9165bae` |
| 15 | 61 | days_reached | lucky_streak | — | win | 28 | 39 | 10 | `b8bf53dca000` |
| 22 | 21 | deadlock | deadlock | 21 | lose | 0 | 14 | 7 | `9aa95945b223` |
| 29 | 61 | days_reached | none | — | lose | 24 | 44 | 13 | `b8892b70db6f` |
| 36 | 60 | days_reached | lucky_streak | — | lose | 10 | 40 | 9 | `4fc029e77fe8` |
| 43 | 61 | days_reached | none | — | win | 11 | 53 | 6 | `2b2c8da1476a` |
| 50 | 61 | days_reached | none | — | win | 10 | 42 | 11 | `e1c3657fb6f4` |
| 57 | 61 | days_reached | none | — | lose | 24 | 34 | 11 | `258d3c2af4a5` |
| 64 | 60 | days_reached | free_production | — | lose | 42 | 46 | 11 | `ca983d02c345` |
| 71 | 60 | days_reached | none | — | win | 20 | 34 | 11 | `bc7ffd582aa8` |
| 78 | 60 | days_reached | free_production | — | win | 11 | 47 | 9 | `2647017f060a` |
| 85 | 62 | days_reached | none | — | lose | 0 | 39 | 8 | `01d39ba2c8b6` |
| 92 | 61 | days_reached | none | — | lose | 35 | 47 | 6 | `cbedc6d0a9f3` |
| 99 | 62 | days_reached | none | — | win | 10 | 36 | 15 | `0a3cac1ed5fb` |
| 106 | 60 | days_reached | none | — | win | 20 | 39 | 9 | `922c47b41370` |
| 113 | 61 | days_reached | free_production | — | win | 35 | 41 | 4 | `365d0457da81` |
| 120 | 60 | days_reached | free_production | — | lose | 21 | 39 | 13 | `a81a28956cb0` |
| 127 | 61 | days_reached | lucky_streak | — | win | 35 | 49 | 11 | `1816da7aa509` |
| 134 | 61 | days_reached | free_production | — | win | 40 | 38 | 10 | `886798a65626` |
| 141 | 62 | days_reached | none | — | win | 0 | 37 | 10 | `de819f856030` |
| 148 | 60 | days_reached | none | — | lose | 10 | 36 | 8 | `b030e01529c0` |
| 155 | 60 | days_reached | free_production | — | win | 31 | 37 | 11 | `1dc85edcfa87` |
| 162 | 61 | days_reached | none | — | lose | 0 | 51 | 9 | `303c90105c2c` |
| 169 | 60 | days_reached | none | — | lose | 10 | 30 | 10 | `50f5e747eae3` |
| 176 | 19 | deadlock | deadlock | 19 | lose | 0 | 11 | 5 | `a5765e9d1351` |
| 183 | 61 | days_reached | lucky_streak | — | win | 96 | 61 | 3 | `9b532a67005f` |
| 190 | 60 | days_reached | none | — | win | 10 | 51 | 7 | `b970e2e25cf9` |
| 197 | 60 | days_reached | none | — | win | 11 | 55 | 8 | `82c9c464f084` |

## `oracle_thrifty`

- 存活天数取值集合（4 个）：24, 60, 61, 62
- 存活天数：最小 24 · 中位数 **60** · 最大 62
- 首战（分母 = 真打起来的 29 局）：胜率 **68.96%** · 负率 31.03% —— lose 9 · win 20
- 吸收态命中：deadlock 1 · free_production 3 · lucky_streak 5 · none 20

死锁日直方图（第几天卡死 → 几条世界线）：

- 第  24 天：#（1 条）

逐条 run seed：

| run seed | 存活天数 | 停止原因 | 吸收态 | 死锁日 | 首战 | 终局气血 | 行囊 | 打过 | final_hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 61 | days_reached | none | — | lose | 10 | 39 | 9 | `777722b536df` |
| 8 | 60 | days_reached | none | — | win | 117 | 42 | 12 | `d667f35e24df` |
| 15 | 60 | days_reached | none | — | win | 80 | 37 | 12 | `fa7460b7e73a` |
| 22 | 60 | days_reached | none | — | win | 43 | 31 | 14 | `0d937a719255` |
| 29 | 61 | days_reached | none | — | lose | 0 | 43 | 7 | `3d78a101d284` |
| 36 | 60 | days_reached | lucky_streak | — | lose | 30 | 40 | 8 | `139fe56577f0` |
| 43 | 60 | days_reached | free_production | — | win | 120 | 42 | 5 | `5490fa302067` |
| 50 | 60 | days_reached | none | — | win | 73 | 33 | 8 | `9d6dbf5e05e7` |
| 57 | 24 | deadlock | deadlock | 24 | lose | 0 | 17 | 5 | `1e31e1eb7237` |
| 64 | 60 | days_reached | lucky_streak | — | win | 30 | 37 | 6 | `66d1081550e3` |
| 71 | 60 | days_reached | none | — | win | 50 | 32 | 7 | `e77571e879d2` |
| 78 | 61 | days_reached | none | — | win | 0 | 57 | 6 | `a23b20c248bf` |
| 85 | 60 | days_reached | lucky_streak | — | lose | 100 | 35 | 6 | `0388908d573d` |
| 92 | 62 | days_reached | none | — | lose | 120 | 46 | 6 | `c1ff6a062293` |
| 99 | 60 | days_reached | none | — | win | 66 | 35 | 10 | `97e0bc53d6dc` |
| 106 | 60 | days_reached | none | — | win | 40 | 56 | 6 | `4a2441caec62` |
| 113 | 60 | days_reached | free_production | — | win | 120 | 51 | 2 | `96a0324b1c43` |
| 120 | 61 | days_reached | none | — | lose | 40 | 60 | 9 | `e619ad78573b` |
| 127 | 61 | days_reached | free_production | — | win | 42 | 50 | 5 | `2f06f44ee32d` |
| 134 | 60 | days_reached | lucky_streak | — | win | 21 | 41 | 8 | `59d356f93ae0` |
| 141 | 60 | days_reached | none | — | win | 0 | 40 | 9 | `62048de17241` |
| 148 | 60 | days_reached | none | — | lose | 40 | 38 | 7 | `cb444ebb8f1c` |
| 155 | 60 | days_reached | none | — | win | 39 | 49 | 13 | `6976ecaee049` |
| 162 | 61 | days_reached | none | — | win | 0 | 48 | 8 | `fd1737b3d5f2` |
| 169 | 61 | days_reached | none | — | win | 100 | 42 | 7 | `5ed4f62d0bf9` |
| 176 | 60 | days_reached | none | — | lose | 7 | 32 | 8 | `792f1686c45f` |
| 183 | 61 | days_reached | lucky_streak | — | win | 120 | 61 | 3 | `a3d2d458a63a` |
| 190 | 60 | days_reached | none | — | win | 20 | 37 | 7 | `ee68a7cdac91` |
| 197 | 60 | days_reached | none | — | win | 40 | 39 | 7 | `937bdbb47ed6` |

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
