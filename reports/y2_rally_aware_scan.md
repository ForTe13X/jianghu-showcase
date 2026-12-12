<!-- 本文件的下半段是当前代码树的真实产物（验收命令的原样输出），上半段头注为手写。 -->

# Y2：harness 追平「勉强起身」之后的新读数 —— 以及一条被它照出来的、hp=1 上的免费生产吸收态

> **产出时**：本棒起跑基线 HEAD `932e52a`，收尾时 HEAD 已被一棒并行的 `607c3a6`（`[shots]` 留档，
> **只加 `reports/shots/` 下一张 png 与 RECIPES 条目，零代码改动**）推进；本报告的全部数字由
> **`932e52a` + 本棒未提交改动**（`sim/loop_sim_runner.gd` 与 `tests/unit/test_loop_sim.gd` 两个文件）产出。
> 九道门全绿，GUT **2138 条 / 61 scripts**（基线 2127）。
>
> **为什么要有这份留档**：X6（`0f054cd`）给世界屏加了一颗「勉强起身」按钮，而
> `sim/loop_sim_runner.gd` 的策略与判据都不知道它存在。于是 X2 那份三策略死锁率分解
> （`reports/x2_death_triage.md`：`greedy_near` 72.41% / `observable_greedy` 17.24% /
> 取上确界 6.90%）**在 X6 落地那一刻就全部作废了**，而 2126 条测试没有任何一条对此表态。
> 本文件给出追平之后的新读数，并交回一条**不是**关于 harness、而是关于 X6 那层机制本身的发现。

---

## 一、一句话

**追平之后，「真的缺终局语义」这一类从 2/29 掉到 0/29（95% 上界 10.34%）；但同一次追平让
`oracle_rollout` 有 20/29 条世界线落进「气血恒为 1」的免费生产吸收态 —— D-13 在 hp=0 上杀掉的那个
吸收态，被 `rally` 在 hp=1 上原样重开了，因为 `rally` 恰好把玩家放在 `MIN_ACTION_HP` 这条线上。**

---

## 二、口径与样本纪律（先读这一段，下面每个百分比都要按它打折）

| 项 | 值 |
|---|---|
| 命令 | `--loopsim --seeds 1..200:7 --days 60 --policy all --out …` |
| 样本 | **29 条 run seed**（1, 8, 15, …, 197 —— 等差 step 7），每条 60 游戏日 |
| seed 取法 | `--seeds a..b:step` 的**稀疏梯**，与 X2/D-17c **同一段 seed**，故可逐格对比 |
| 每格复跑 | 2 次独立跑，逐位一致（29 × 6 policy 全部 `rerun_identical`） |
| 耗时 | 619 608 ms（≈ 10.3 分钟，`oracle_rollout` 占绝大部分） |

**⚠️ 29 不是 29 个独立样本**（这一条是 harness 自己在源码里写下的告示，引用时必须一起带上）：
战斗种子是 `run_seed + battles_fought` 的**等差数列**，故 run k 的战斗序列与 run k+1 **逐项错位重叠**
（run k 的第 2 场 = run k+1 的第 1 场）。step 7 ≈ 单局战斗数量级（1~22 场），已是能做到的最稀疏梯，
但**每个百分比的有效样本量仍小于 29**。真正的独立抽样要让战斗种子从 `RngService.stream("battle")` 抽
（D-17 设计评议的代价 #4，不在 skeleton 一家范围）。

**0 命中一律报 95% 上界，不写「不可能」**：rule of three，0/29 → **10.34%**。

**每一个数都带策略名。**「这个游戏的死锁率」不存在（X2 之后立的规矩，本报告逐行遵守）。

---

## 三、逐策略死锁率：X2（harness 不知道有按钮）vs Y2（知道）

同一段 29 条 run seed、同一个 `--days 60`。X2 那一列取自 `reports/raw/x2_triage_scan.json`（HEAD `58a84b0`），
Y2 那一列取自本次 `reports/raw/y2_rally_aware_scan.json`。

| policy | X2 死锁率 | Y2 死锁率 | 存活天数中位数 X2 → Y2 | 起身次数（总/有起身的局数）| 永久上限折损中位数 |
|---|---|---|---|---|---|
| `greedy_near` | **72.41%**（21/29）| **6.90%**（2/29）| 41 → **60** | 51 / 21 局 | 24 |
| `observable_greedy` | **17.24%**（5/29）| **0.00%**（0/29，上界 10.34%）| 60 → 60 | 8 / **5 局** | 0 |
| `oracle_rollout` | **17.24%**（5/29）| **3.45%**（1/29）| 60 → 60 | 111 / **29 局** | 96 |
| `boss_rush` | **89.66%**（26/29）| **48.28%**（14/29）| 26 → **60** | 88 / 26 局 | 96 |
| `hoard` | **100%**（29/29）| **100%**（29/29）| 17 → 17 | 1 / 1 局 | 0 |
| `exploit_zero` | **100%**（29/29）| **100%**（29/29）| 7 → 12 | 10 / 8 局 | 0 |

### 3.1 `hoard` / `exploit_zero` 一位没动，而这是**设计选择不是漏改**

新加的那条共用规则是 **「倒下 + 行囊无药 + 上限还折得动 → 起身」**。起身付的是 24 点**永久**上限
换 1 点当前气血，而任何一瓶药回 ≥10 点且**零永久代价** —— 有药还去起身在任何口径下都是纯亏，
故它是最后手段而不是「另一种回血」。

`hoard` 与 `exploit_zero` 的**定义性特征就是从不吃药**，于是它们的行囊里常年躺着药 →
`meds.is_empty()` 为假 → **它们照旧不起身、照旧在 hp=0 处死锁**。这两条是刻意退化的探针
（一条测「囤积到死」、一条测「主动归零能不能白刷」），给它们发明一条「不喝药但会起身」的新纪律
等于让探针不再探它要探的那件事。**代价照实记账**：这两条的 100% 从此不再是「游戏有多难」的信号，
它只说明「这两条脚本有多倔」——而 Y2 的 `dead_end_sweep` 现在会把它说出来：
它们 29/29 次死锁的处境分档全是 **`has_cure`**（倒下时手里有药），不是 `dead_end`。

### 3.2 一条**一对一**的因果，不是统计上的此消彼长

X2 里 `observable_greedy` 死锁的 5 条 run seed 是 **{1, 22, 64, 106, 169}**。
Y2 里 `observable_greedy` **按过起身按钮**的 5 条 run seed 是 **{1, 22, 64, 106, 169}** —— **同一个集合**，
且这 5 条现在全部活满 60 天。其余 24 条一次都没按（永久折损 0）。

**这不是「多了一条出路所以平均活得久了」，是「那 5 条世界线上唯一缺的就是那一颗按钮」。**

---

## 四、三分类：X2 的「6.90% 真的缺终局语义」→ Y2 的 0/29

| 分类 | 判据（从上往下第一条命中的算数）| X2 | Y2 | 95% 上界（0 命中时）|
|---|---|---|---|---|
| `script_too_dumb` | 观察面活下来了 | 16 | **2** | — |
| `information_gap` | 观察面死、前瞻活 | 3 | **0** | 10.34% |
| `content_too_hard` | 两条都死，但清扫找得到能改状态的动作 | 0 | **0** | 10.34% |
| `endgame_semantics_missing` | 两条都死，且清扫一个动作都改不动 | **2** | **0** | **10.34%** |
| `no_death`（`greedy_near` 本来没死）| — | 8 | **27** | — |

分母：`greedy_near` 真死了的局数 **21 → 2**。

**X2 那两条（seed 1 / 22）现在的下场，逐条说清**：
- **seed 1**：`greedy_near` 从「第 2 天卡死」变成 **活满 60 天**（终局气血 31/120，一次起身都没按）。
  X2 那次的死法是「出城第一场打输 → 120→0 一场清零 → 空行囊」，而 Y2 里同一条世界线上
  `greedy_near` 在别处按了起身、走出去了。
- **seed 22**：`greedy_near` 仍死，但**第 8 天 → 第 32 天**，且分类从 `endgame_semantics_missing`
  变成 `script_too_dumb` —— 因为 `observable_greedy` 在同一条 seed 上活满 60 天。

**仍然存在的「真死局」**：`greedy_near` 剩下的 2 条（seed 8 第 44 天 / seed 22 第 32 天）与
`oracle_rollout` 那 1 条（seed 190 第 34 天）**处境分档都是 `dead_end`** ——
即气血上限已折到 `COLLAPSE_HP_MAX_FLOOR` = 24、行囊无药、offered 的每一颗按钮都是灰的。
**A/B/C 那个终局态没有消失，它被推到了「付完四次钱之后」。**

**方向性误差（与 X2 同一条，原样成立）**：`observable_greedy` 与 `oracle_rollout` 都不是最优策略，
故「脚本不好」是**下界**、「内容太难 + 缺终局语义」是**上界** —— 误差只让 0/29 这个结论更强。

---

## 五、🔴 本棒真正的发现：`rally` 把 D-13 杀掉的免费生产吸收态在 hp=1 上重开了

### 5.1 一条**不依赖任何策略**的规则事实

- 战果落盘的 hp **下界是 0**（`_outcome_deltas` 的 `maxi(hp, 0)`）；
- 「还能行动」的门槛是 `MIN_ACTION_HP` = **1**（D-13）；
- `rally` 把玩家的当前气血设成 **恰好 `MIN_ACTION_HP`**。

三条合起来：**在 hp=1 上输掉任何一场仗的实际代价恒为 1 点气血**，与那一场打得多惨完全无关。
而 `rally` 把玩家放的正是这一格。于是**「付 24 点永久上限 → 回到全游戏最便宜的那一档」是一条
规则层面存在的交易**，不需要任何策略去「发明」它。

这正是 `reports/d17_design_panel_first_fight_lock.md` 那条诊断的极限形式
（「败北的价码是一张越穷折扣越大的价目表」）—— X6 把那张价目表**最便宜的那一行变成了可购买的**。

### 5.2 实测：`oracle_rollout` 20/29 条世界线落进它

`oracle_rollout` 的吸收态命中：**`free_production` 20 · `lucky_streak` 3 · `none` 5 · `deadlock` 1**。
对照 X2 同一段 seed：`free_production` **2**。`boss_rush` 也从 1 变成 **5**。

**seed 22 的逐步日志（`reports/raw/y2_seed22.json`，原样摘录）**——判定为
`免费生产（气血恒 1）· 第 10→29 天 · 19 天 · 物品 +11 · 窗口内 5 场战斗 · 0 次服药`：

```
d10  move     blackwind_foothill   hp=0   遭遇 blackwind_patrol → lose（气血 10 → 0）
d10  rally                         hp=1   勉强起身（上限 120 → 96，还剩 3 次）
d10  scavenge blackwind_foothill   hp=1   搜得 3 件
d12  move     ruined_temple        hp=1   移动完成
d15  move     blackwind_foothill   hp=0   遭遇 blackwind_patrol → lose（气血 1 → 0）   ← 只掉 1 点
d15  rally                         hp=1   勉强起身（上限 96 → 72，还剩 2 次）
d15  scavenge blackwind_foothill   hp=1   搜得 3 件
d20  move     blackwind_foothill   hp=0   遭遇 blackwind_patrol → lose（气血 1 → 0）
d20  rally                         hp=1   勉强起身（上限 72 → 48，还剩 1 次）
d20  scavenge blackwind_foothill   hp=1   搜得 3 件
d22  move     ruined_temple        hp=1   遭遇 temple_scavenger → win（气血 1 → 1）    ← 赢了不掉血
d25  move     blackwind_foothill   hp=0   遭遇 blackwind_patrol → lose（气血 1 → 0）
d25  rally                         hp=1   勉强起身（上限 48 → 24，还剩 0 次）
d25  scavenge blackwind_foothill   hp=1   搜得 3 件
```

**读法**：它拿 **4 × 24 = 96 点永久气血上限**，买下了一段「每 5 天输一场必输的仗、每次只花 1 点血、
顺手搜 3 件东西」的循环。这不是 harness 在钻空子 —— `oracle_score` 的七位里**没有任何一位是气血上限**，
也就是说**它连自己付了什么都不知道**。一条完全看不见永久代价的策略，仅仅按「活过 12 天 + 多攒东西」
打分，就自己走到了这里。**这比「有人故意去刷」是更强的证据，不是更弱的。**

### 5.3 与「现行判据」对表（不替用户拍板，只把证据摆齐）

STATUS 顶部的现行判据是：**不得让「主动归零」成为低成本、可重复、且支配正常恢复与补给的最优策略。**
逐词核：

| 词 | 实测 | 判 |
|---|---|---|
| **低成本** | 每次 24 点永久上限 = 出生上限的 20% | **不算低** |
| **可重复** | 满血一局恰 4 次，折到 24 就永久拒绝 | **有界，不是可重复** |
| **支配正常恢复与补给** | seed 22 那段 19 天窗口里**服药 0 次**、物品 +11 —— 在那一段里它**确实取代了**正常恢复 | **局部成立** |

**结论（谨慎版）**：X6 的占位语义**没有**违反现行判据的字面（有界 + 明码标价），
但它造出了一个**判据没覆盖的东西**：不是「主动归零划算」，而是
**「被动归零之后，最便宜的那一档变成了可以花钱进入的稳定态」**。
X6 自己的 STATUS 记的是「折到底之后的局面**可玩但残废**」；Y2 的长期读数说：
**在折的过程中它不是残废，是一个农场。** 这一条要不要动、怎么动，是 A/B/C 拍板的输入，不是本棒的决定。

---

## 六、两条本棒**没有修**、但必须记账的账

### 6.1 接线门（`WIRING_GATE_MIN_DISTINCT_DAYS`）已经腐烂 —— 而且是被「世界变好」腐烂的

判据是「29 条 run seed 的**存活天数取值集合 size ≥ 10**」，它当年能用是因为**大多数世界线都会死锁，
而死锁日各不相同**。追平之后 `greedy_near`/`observable_greedy`/`oracle_rollout` 大部分跑满 60 天 →
取值集合 size 塌成 3 / **1** / 4 → 报告里三行写着 **不通过（run seed 没有真的换掉整整一局）**。

**那是假红。** 同一份 JSON 里，`observable_greedy` 29 条的 `final_hash` **两两不同**（29 个不同取值），
也就是说 run seed 确确实实换掉了整整一局。**代理量选错了**：它用「死得早晚」去代理「世界线有没有分叉」，
而前者只在死亡普遍时才携带信息。

**本棒刻意不改它**：换判据是改一道门的判决，而我手上没有第二份 10 分钟的扫描去证明新判据在
两个已知下界（run seed 完全没接 → size 1；只接战斗线 → size 4）上仍然红。
**修法写在 STATUS「下次建议」里，附精确改法（`final_hash` 取值集合 size）与必须复现的两个下界。**
交回一道**带诊断的红门**，比交回一道我调过阈值的绿门诚实。

### 6.2 `dead_end_sweep` 的 `no_out` **仍然偏严**：「卸下」是它至今不知道的一颗按钮

世界屏的「卸下 …」按钮在力竭时**没有 disabled**（`_refresh_equip` 不看 `can_act`），按下去
`LtLootLedger.unequip` 会真的改变状态。而 harness 的 `_execute` 没有这条分支 →
`action_candidates` 从来没列过它 → **一份「身上穿着东西 + 无药 + 上限折到底」的存档，
`no_out` 仍会说「一个动作都改不动」，而屏上其实还有一颗按得动的按钮。**

X2 的 seed 1 / 22 上它不影响结论（那两条都是空行囊、身上没装备）。
本棒**把它显式声明进了 `SCREEN_ACTION_SIGNALS` 台账**（`REL_UNCONSUMED` + 理由），
所以它从「没人知道的洞」变成了「写在台账里、会被门读到的一行」——但**洞本身还在**。
`crime_requested` 同理（力竭时屏那侧已 disabled，故不影响死局清扫）。

### 6.3 顺手抓到并修掉的一处陈旧事实：报告标题里写死的 `21`

`_render_triage_lines` 的标题是字面量 **`"## 头号交付：21 次死亡的三分类"`** —— `21` 是 X2 那次的分母。
于是本报告第一版的下半段印着「**21 次死亡的三分类**」，而同一段表格里写着「`greedy_near` 死了 **2** 条」。
**一份报告的标题在说一个不属于它的数** —— 正是 X5 那一整组「陈旧事实」要杀的形状，只不过这一次
陈旧的不是文档而是**产出文档的那行代码**。改成读 `triage_doc["greedy_deaths"]` 之后重跑，
下半段现在写的是「2 次死亡的三分类」。

**两次扫描的一致性（顺带证了确定性）**：修完标题重跑一次全量扫描，两份 JSON
**除 `generated_at` / `elapsed_ms` 外逐位一致**（`True`）—— 29 × 6 格的每一个读数、每一个 `final_hash`
都没动。故本文件下半段是第二次跑的原样输出，上半段的数字对两次都成立。

---

## 七、C 的答案：能不能让那道门覆盖「屏读了什么」的全部？

### 7.1 先纠正问题本身：X6 漂掉的不是「屏读了什么」

X4 那道门（`test_loop_sim` §10b）守的是**屏印了什么字**。而 `%Rally` 按钮的**全部文案输入**是
`hp_max` 与 `can_act` —— **两格观察面早就有了**。我据此核实：**任何形式的信息面差分门都看不见 X6**，
包括最强的那种（「扰动 state，要求『屏上的字变了』⟺『观察面变了』」）：
`rally()` 改的是 `hp_max` 与 `hp`，两边都会变；把 `hp_max` 压到 floor 也是两边都变。
**所以哪怕把 §10b 做成 100% 全覆盖，X6 那次漂移仍然全绿。**

**漂掉的是动作面**：屏上多了一颗**按得动的按钮**。「起身」不是信息面的第二行，它是**另一个面的第一行**。

### 7.2 等价性做不成，而理由是结构性的

我实测清点了世界屏与 `action_candidates` 之间的差额，**至少五处是刻意的收窄**：

| 屏上有 | 候选里没有 | 为什么（都是既有的、写下来的理由）|
|---|---|---|
| 「同槽换一件」的配上按钮 | 只填空槽 | 仓库里**没有装备评分函数**，发明一个就是 harness 自己编游戏规则 |
| `stat_mods` 净和 ≤0 的装备 | 过滤掉 | 「不如空着」这件事都说不准 → 不碰 |
| 不解锁任何 build 的秘籍（吸魂掌谱）| 过滤掉 | 参悟它是不改变任何可玩性的空转步 |
| 「在练那一套」的改练按钮 | 跳过 | 再点一次是幂等退化 |
| 只补内力、`heal = 0` 的消耗品 | 过滤掉 | 「药」在本 harness 里指能回血的东西 |

**「刻意收窄」在机器眼里与「漏了」完全同形。** 一道要求等价的门，套上去会因为「按钮凭空多一颗」
而红，而红的不是它要守的东西 —— 这正是 X4 在 `equippables` 上撞到的那道墙，只不过它在动作面上
不是一处例外，而是**五处**。故：**「屏 ≡ harness」这条等价性门做不成，而且不是难做，是它是假命题。**

### 7.3 但**有一种全覆盖是可达的**，本棒做出来了：**声明的穷尽性**

`SCREEN_ACTION_SIGNALS`（住在被测代码里）+ `test_loop_sim` §10c 四条门：

1. **信号侧穷尽**：台账的键 ≡ 世界屏**脚本链上声明的全部信号**（反射 `get_script_signal_list()`
   沿 `get_base_script()` 走完，**不用「名字以 `_requested` 结尾」这种约定**）。
   屏上多一颗发新信号的按钮 → 台账里没那一行 → **红**。
2. **动作侧穷尽**：台账里那些非空动作 ≡ runner 的全部 `ACT_*` 常量（反射 `get_script_constant_map()`）。
   harness 多一个玩家做不到的动作（超能力）→ **红**。
3. **逐行的关系**：`REL_EXACT`（move / scavenge / boss / **rally**）双向集合相等 ·
   `REL_NARROWED`（consume / equip / learn / build）只要求**候选 ⊆ 屏** ·
   `REL_UNCONSUMED`（unequip / crime / 四个换屏信号）不比对但**必须写理由**。
   「屏上按得动的那一组」是**真按出来的**：挂真世界屏 → 走全树收集 `visible_in_tree && !disabled`
   的 `Button` → 逐颗 `pressed.emit()` → 记下它发的信号与参数。**一个字段名都不点。**
4. **覆盖自证**：每个被声明追平/收窄的动作，都必须在**某一份 fixture** 上真出现过至少一颗按得动的按钮，
   否则第 3 条是「空集 == 空集」的白绿。五份 fixture 合起来把 8 个动作全覆盖到。

**这道门会在 X6 落地那一刻当场红**（变异钉③实测：把世界屏那颗 `%Rally` 藏掉 → 红，
而 harness 一个字都没改），并且它的红字直接说出**该做什么决定**：
「屏 `["rally:"]` vs 候选 `[]`」，或者「rally 在五份 fixture 上一颗按得动的按钮都没出现过」。

### 7.4 **最小可行覆盖单位** = **一条声明**，而不是「一行」也不是「一个 context 键」

- 在**动作面**上，单位 = **屏侧的一个信号**（闭集，且集合本身可反射穷举 → 单位数目是有限且可验的）；
- 在**信息面**上，X4 那道门的单位不是「一行」而是 **「一个被声明为无损的 context 区」**
  （`consumables` 那一整块 + 一条写在常量里的改名豁免）。它之所以看起来像「十行里的一行」，
  是因为世界屏恰好只有一个区是**整块下推、整块无损**的。

**推论（这是我要交回的那句话）**：**可全覆盖的从来不是等价性，是声明的穷尽性。**
门能机械保证的是「屏上没有任何一条是未声明的」；它**不能**保证「每一条声明是对的」——
后者要人读那一行的理由。所以这类门的正确形状是**带理由的台账 + 穷尽性检查**，
而不是「更长的白名单」（X4 明令禁止的那个东西），也不是「等价断言」。

### 7.5 我没做的那一半（诚实边界）

**信息面的穷尽性台账我没做。** 同一套配方能落到它上面（枚举屏上 `owner == screen` 的
`Label`/`Button` 节点名 → 台账逐行声明「观察面追平 / 刻意不看 + 理由」→ 穷尽性检查），
成本约与 §10c 相当。**不做的理由是它会立刻红一大片、而红的每一格都需要一个产品决定**：
`observable_ctx` 今天**完全不模型化**世界屏的通缉档/悬赏、作恶清单、武学与解锁门限、参悟计数、
强敌位置、五个装备槽的当前内容、搜刮状态那一行 —— **七个区，一个都没有声明为「刻意不看」。**
按 X4 自己的论证（「未声明的保守边界会腐烂成错误边界」），这是**比它修掉的 `medicines` 那一行大得多的
同型账**。它该由一棒专门做，见 STATUS「下次建议」。

---

## 八、三条变异钉（分母 = 全量 GUT **2138 条 / 61 scripts**；还原用文件备份，非 `git checkout`）

### ① 让 harness 的观察面重新「不知道有起身按钮」

改法：从 `observable_ctx` **与** `OBSERVABLE_CTX_KEYS` 同时删掉 `can_rally` / `rallies_left`
（= 一个粗心的人会做的那种「删字段顺手改白名单」）。

**读数：2134 / 2138（4 条红）。** 首条红字原文：

```
test_the_synthetic_context_fixture_carries_the_whole_declared_surface
[Failed]: ARRAY(["can_act", "can_rally", "can_scavenge_here", "day", "equippables", "hp", "hp_max", ...wounded"])
       != ARRAY(["can_act", "can_scavenge_here", "day", "equippables", "hp", "hp_max", "item_total",...wounded"]).
  12 of 13 indexes do not match.  `_octx()` 的键必须恰好是白名单 —— 少一格，用它写的策略断言就在测一个更瞎的对手
```

另三条：`test_the_observable_policy_stands_up_when_the_screen_offers_that_button`
（`["move"] expected to equal ["rally"]: 真 observable_ctx（0 血 · 空行囊 · 上限 120）也必须让策略去按那颗按钮`）·
`test_the_lookahead_actually_changes_which_button_gets_pressed` 与
`..._refuses_to_walk_back_into_a_state_it_has_already_been_in`（两条都是 `Unexpected Errors`：
`<push_error> SkeletonGameState.move_to: 玩家力竭（气血 0/120），无法出行` —— rollout 里的观察面策略
又开始去撞灰按钮了）。

> **这条钉抓到了一件本棒原本会漏掉的事**：第一次跑它时只红 3 条，而红的全是
> **fixture 一致性**与 push_error 噪声 —— **「策略会不会去按那颗按钮」这条行为门照旧绿**，
> 因为它用的是手写的 `_octx()`（自己塞了 `can_rally: true`，从没问过真观察面）。
> 于是给那条行为门补了一句走**真 `observable_ctx`** 的断言，重跑才有了上面第二条红。
> **变异钉不是验收手段，它是发现假门的唯一手段** —— 这一条在本仓已经是第三次应验（D-4b、D-13、本棒）。

### ② 让 `dead_end_sweep` 把「还能起身」报成「真死局」

改法：删掉 `action_candidates` 里那一行 rally 候选（其余一字不动）。

**读数：2134 / 2138（4 条红）。** 首条红字原文：

```
test_a_save_that_can_still_stand_up_is_not_out_of_moves
[Failed]: 还能起身 = 世界屏上还有一颗按得动的按钮 = 还有可用动作
```

主门那条：

```
test_the_dead_end_sweep_tells_the_four_kinds_of_being_down_apart
[Failed]: ARRAY([]) != ARRAY(["rally:"]).
[Failed]: **这条是本棒的主门**：一份还能起身 4 次的存档不许被报成「规则不提供任何出路」
```

另两条：`test_a_tier_that_promises_a_way_out_must_have_one_the_sweep_really_pressed`
（`分档 can_rally 声明还有出路，清扫却说一个动作都改不动 —— 两者必有一个在说谎`）·
`test_every_button_the_player_can_press_is_one_the_harness_knows_about`
（`[倒下 · 无药但还能起身 · rally] 声明追平，两边必须逐项相同：屏 ["rally:"] vs 候选 []`）。

### ③ 改**世界屏**那一侧（harness 一个字未改）—— 照 X5c 学的那条证据形态

改法：`world_screen.gd` 的 `_refresh_rally()` 里 `_rally.visible = down` → `_rally.visible = false`
（把那颗按钮永久藏起来）。**`loop_sim_runner.gd` 与 `test_loop_sim.gd` 零改动。**

**读数：2133 / 2138（5 条红，跨三份测试文件）。** §10c 那两条红字原文：

```
test_every_button_the_player_can_press_is_one_the_harness_knows_about
[Failed]: ARRAY(["rally:"]) != ARRAY([]).
  [倒下 · 无药但还能起身 · rally] 声明追平，两边必须逐项相同：屏 [] vs 候选 ["rally:"]
  （理由：勉强起身（X6）：屏 `visible = not can_act`、`disabled = not can_rally`；候选逐条同判据）
[Failed]: ARRAY(["rally"]) != ARRAY([]).
  这些动作在五份 fixture 上一颗按得动的按钮都没出现过 —— 它们那条比对是「空集 == 空集」的白绿：["rally"]。
  要么补一份 fixture，要么屏那侧真的把这颗按钮弄没了
```

另三条是 X6 自己的门（不在本棒 owns 里，红得对）：
`test_skeleton_main`：`前提：倒下那一屏有一颗按得动的「勉强起身」` ·
`test_after_a_real_fight_knocks_the_player_out_there_is_still_a_priced_way_forward`
（`打到 0 血之后必须有一个够得着的动作 —— X2 实测的那两条 seed 上，此刻能按的动作是 0 个`）；
`test_world_screen`：`test_the_rally_button_stays_visible_but_dead_once_the_cap_hits_the_floor`
（`折到底时按钮仍摆在那里 —— 玩家要知道这条路存在过`）。

**这一条是 §10c 最值钱的证据**：屏那侧改了，门跟着红，**而没有人去改门里的任何字段名**。

---

### 6.4 收尾时撞见的一处**不是本棒造成的**失明（九道门之外）

九道门全绿（逐条 exit 0），但**各门自己的 stdlib 自测里有一条红**：

```
python -m unittest tools.tests.test_check_docs   →   FAILED (failures=1)
FAIL: test_the_rows_that_actually_rotted_are_inside_the_field_of_view
AssertionError: 0 not greater than or equal to 2 :
README 的「| 聚合报告 | N 份 |」表格行（中英各一）没有落在门的视野里；实际命中的 reports 断言：[]
```

那是 **D-20 的回归钉**，冲着「门跑绿了 ≠ 它看见了该看的」去。病因：README 那四处
（中英两版各两处）被改成下界 `30+ 份` / `30+ aggregated reports` 之后，**被下界豁免掉了** ——
于是钉子看不见它要盯的那两行。**`git stash` 掉本棒三个文件后同一条照样红**，
`git log -S"30+ 份" -- README.md` 指向 **`932e52a`（本棒的前一棒）**。

**它推翻了我原本想写下的一句话**：「优先改措辞、别加 ignore 标记」这条纪律确实止住了 check_docs
那一侧连红三棒的位置，**但它不是免费的** —— 下界写法与 ignore 标记一样会让那一行退出门的视野，
区别只在**下界还留了一个会腐烂的上界**。修法与判据记在 STATUS「下次建议 0-Y2b」。

---

## 九、这份留档看不见什么（诚实边界）

- **`oracle_score` 不给气血上限定价**，故 `oracle_rollout` 系统性地**高估**了起身的吸引力：
  20/29 的 `free_production` 说明「那个循环存在且好走」，**不说明「一个珍惜上限的玩家会去走它」**。
  真要回答后者，得给打分加一位（改法与必须复跑的对照写在 STATUS）。
- **`observable_greedy` 的 0.00% 是 0/29，不是 0**：95% 上界 **10.34%**（rule of three）。
- **相邻 seed 重叠**（见 §二）：每个百分比的有效样本量小于 29。
- **六条策略仍全是写死的脚本**：屏上加什么它们都不会改主意（X3 那条 0-X2 的告示原样成立）。
  「玩家会不会想到该按那颗按钮」本 harness 一个字都测不了 —— 那要真人试玩。
- **`hoard` / `exploit_zero` 的 100% 从此不是难度信号**（见 §3.1）。
- **战斗内部一个字没看**：只读 `report.result` 与 `outcome`。
- **信息面的穷尽性台账没做**（见 §7.5）：七个区至今未声明。

---
---

# 以下为验收命令的原样输出（`reports/raw/y2_rally_aware_scan2.md`）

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
- 生成时间: 2026-07-30T08:58:58
- 耗时: 640851 ms（含每一格的二次确定性复跑）
- 确定性：每一格同 run seed 独立跑两遍逐位一致：**是**

## 头号交付：2 次死亡的三分类（同一 seed 上三者的生存差）

> **名字没撒谎**：`observable_greedy` 是**0 步前瞻**的规则贪心（只吃世界屏真的渲染出来的字段），
> `oracle_rollout` 是 **1 层枚举 + 12 天定策略 rollout**（每个能按的动作各真按一遍，再用
> `observable_greedy` 从各自的结果往下真跑，比谁活得好）。**两条都不是最优策略**，
> 故「内容太难 / 缺终局语义」两类是**上界**（更强的策略只会把它们变小），
> 「脚本不好」那一类是**下界**（更强的策略只会把它变大）。

| 分类 | 判据（**从上往下第一条命中的算数**）| 条数 | 意味着 |
|---|---|---|---|
| `script_too_dumb` | **观察面活下来了** | **2** | **不是真发现** —— 只看世界屏就躲得过 |
| `information_gap` | 观察面死、前瞻活 | **0** | 玩家有能力但看不见 → 补 UI/情报 |
| `content_too_hard` | 两条都死，但死局清扫**找得到**能改状态的动作 | **0** | 调内容（遭遇难度/掉表/tile 布局）|
| `endgame_semantics_missing` | 两条都死，且清扫**一个动作都改不动** | **0** | **这才是「气血归零之后该发生什么」（A/B/C）的证据** |

- 格数 29；其中 `greedy_near` 走进死锁 **2** 条（上表四类之和）。
- 逐档计数（含 `no_death` = `greedy_near` 本来就没死的那些）：no_death 27 · script_too_dumb 2

逐条 run seed（`—` = 没走进死锁）：

| run seed | 分类 | `greedy_near` | `observable_greedy` | `oracle_rollout` | 前瞻卡死时还有没有出路 |
|---|---|---|---|---|---|
| 1 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 8 | `script_too_dumb` | 第 44 天卡死 | 60 天 — | 60 天 — | — |
| 15 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 22 | `script_too_dumb` | 第 32 天卡死 | 60 天 — | 60 天 — | — |
| 29 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 36 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 43 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 50 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 57 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 64 | `no_death` | 60 天 — | 60 天 — | 62 天 — | — |
| 71 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 78 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 85 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 92 | `no_death` | 60 天 — | 60 天 — | 62 天 — | — |
| 99 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 106 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 113 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 120 | `no_death` | 60 天 — | 60 天 — | 62 天 — | — |
| 127 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 134 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 141 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 148 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 155 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 162 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 169 | `no_death` | 60 天 — | 60 天 — | 60 天 — | — |
| 176 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 183 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |
| 190 | `no_death` | 60 天 — | 60 天 — | 第 34 天卡死 | **无出路** |
| 197 | `no_death` | 60 天 — | 60 天 — | 61 天 — | — |

## 头号读数：终局死锁率

| policy | 格数 | 走进终局死锁 | 死锁率 | 存活天数中位数 | 存活天数取值集合 size |
|---|---|---|---|---|---|
| `greedy_near` | 29 | 2 | **6.89%** | 60 | 3 |
| `hoard` | 29 | 29 | **100.00%** | 17 | 10 |
| `exploit_zero` | 29 | 29 | **100.00%** | 12 | 8 |
| `boss_rush` | 29 | 14 | **48.27%** | 60 | 11 |
| `observable_greedy` | 29 | 0 | **0.00%** | 60 | 1 |
| `oracle_rollout` | 29 | 1 | **3.44%** | 60 | 4 |

## 接线门（**不是疗效门**）

> 判据：存活天数的**取值集合 size ≥ 10**（D-17 设计评议按 `--seeds 1..200:7 --days 60`
> `--policy greedy_near` 那 29 条钉的）。**它不能被失败值满足**：run seed 完全没接 → size = **1**；
> 只接了战斗线（D-17a 之前的半成品）→ 实测 44 条塌成 4 个取值 `{2, 8, 41, 60}`，size = **4**。
> **只有世界流也真的换了根，取值才可能散开。**
>
> ⚠️ **它绿了只说明「run seed 真的同时喂到了两条线」，一个字都不说明「死锁修好了」。**
> 死锁那件事在上一张表里，而 D-17 按设计**刻意不修它**（见 STATUS 顶部那张 A/B/C 三候选表）。

- `greedy_near`：取值集合 size = **3**（需 ≥ 10）→ **不通过（run seed 没有真的换掉整整一局）**
- `hoard`：取值集合 size = **10**（需 ≥ 10）→ **通过**
- `exploit_zero`：取值集合 size = **8**（需 ≥ 10）→ **不通过（run seed 没有真的换掉整整一局）**
- `boss_rush`：取值集合 size = **11**（需 ≥ 10）→ **通过**
- `observable_greedy`：取值集合 size = **1**（需 ≥ 10）→ **不通过（run seed 没有真的换掉整整一局）**
- `oracle_rollout`：取值集合 size = **4**（需 ≥ 10）→ **不通过（run seed 没有真的换掉整整一局）**

## `greedy_near`

- 存活天数取值集合（3 个）：32, 44, 60
- 存活天数：最小 32 · 中位数 **60** · 最大 60
- 首战（分母 = 真打起来的 29 局）：胜率 **58.62%** · 负率 41.37% —— lose 12 · win 17
- 吸收态命中：deadlock 2 · lucky_streak 3 · none 24

死锁日直方图（第几天卡死 → 几条世界线）：

- 第  32 天：#（1 条）
- 第  44 天：#（1 条）

逐条 run seed：

| run seed | 存活天数 | 停止原因 | 吸收态 | 死锁日 | 首战 | 终局气血 | 行囊 | 打过 | final_hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 60 | days_reached | none | — | lose | 31 | 55 | 5 | `978c7f9f7631` |
| 8 | 44 | deadlock | deadlock | 44 | win | 0 | 35 | 7 | `efb6103f91d5` |
| 15 | 60 | days_reached | none | — | win | 24 | 57 | 8 | `5bebc1fa3970` |
| 22 | 32 | deadlock | deadlock | 32 | lose | 0 | 28 | 6 | `377c0b5e4709` |
| 29 | 60 | days_reached | none | — | win | 24 | 58 | 6 | `5e352e112e68` |
| 36 | 60 | days_reached | lucky_streak | — | lose | 24 | 52 | 8 | `f8c9910b7b37` |
| 43 | 60 | days_reached | none | — | win | 120 | 53 | 3 | `c22e3af4b07c` |
| 50 | 60 | days_reached | none | — | lose | 48 | 55 | 7 | `b4f5df41f1d9` |
| 57 | 60 | days_reached | none | — | win | 120 | 55 | 7 | `7861aa1202cb` |
| 64 | 60 | days_reached | none | — | lose | 48 | 63 | 6 | `264757c70ccf` |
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
| 169 | 60 | days_reached | none | — | lose | 48 | 56 | 7 | `763bb49c8669` |
| 176 | 60 | days_reached | none | — | lose | 24 | 60 | 5 | `d040bb3192bb` |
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
| 1 | 8 | deadlock | deadlock | 8 | lose | 0 | 10 | 2 | `7637999237bd` |
| 8 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 2 | `9f1e0b5f3006` |
| 15 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 2 | `72e9722d461d` |
| 22 | 5 | deadlock | deadlock | 5 | lose | 0 | 6 | 1 | `752f901d9daa` |
| 29 | 14 | deadlock | deadlock | 14 | win | 0 | 18 | 2 | `1044761bd5bf` |
| 36 | 17 | deadlock | deadlock | 17 | lose | 0 | 22 | 1 | `1e58435f21bc` |
| 43 | 26 | deadlock | deadlock | 26 | win | 0 | 34 | 2 | `06031713f0e0` |
| 50 | 8 | deadlock | deadlock | 8 | lose | 0 | 10 | 1 | `3614f790666a` |
| 57 | 20 | deadlock | deadlock | 20 | win | 0 | 26 | 4 | `7c2f42519bc8` |
| 64 | 14 | deadlock | deadlock | 14 | lose | 0 | 18 | 1 | `f28d12702679` |
| 71 | 32 | deadlock | deadlock | 32 | win | 0 | 42 | 2 | `c547c60bfe97` |
| 78 | 8 | deadlock | deadlock | 8 | lose | 0 | 10 | 1 | `bb1d2d71c300` |
| 85 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 2 | `b04b6f1c1135` |
| 92 | 11 | deadlock | deadlock | 11 | win | 0 | 14 | 2 | `2feef4482f75` |
| 99 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 3 | `46341db81de9` |
| 106 | 5 | deadlock | deadlock | 5 | lose | 0 | 6 | 1 | `efb40c78c5ae` |
| 113 | 29 | deadlock | deadlock | 29 | lose | 0 | 38 | 1 | `5b0327f4377b` |
| 120 | 20 | deadlock | deadlock | 20 | win | 0 | 26 | 2 | `b135cb208ac2` |
| 127 | 20 | deadlock | deadlock | 20 | win | 0 | 26 | 2 | `7e887506f1d0` |
| 134 | 26 | deadlock | deadlock | 26 | win | 0 | 34 | 2 | `4e18eaa02e07` |
| 141 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 2 | `da45a3c90011` |
| 148 | 29 | deadlock | deadlock | 29 | win | 0 | 38 | 2 | `d2dd25839ca7` |
| 155 | 23 | deadlock | deadlock | 23 | win | 0 | 30 | 2 | `7057ede0d83d` |
| 162 | 17 | deadlock | deadlock | 17 | win | 0 | 22 | 3 | `6cf367619c1f` |
| 169 | 5 | deadlock | deadlock | 5 | lose | 0 | 6 | 1 | `73168e2e0831` |
| 176 | 11 | deadlock | deadlock | 11 | lose | 0 | 14 | 1 | `409dafe07472` |
| 183 | 29 | deadlock | deadlock | 29 | win | 0 | 38 | 2 | `6ed445cb589f` |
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
| 1 | 38 | deadlock | deadlock | 38 | lose | 0 | 39 | 3 | `d3a6d526092e` |
| 8 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `45c5b8d4380c` |
| 15 | 14 | deadlock | deadlock | 14 | lose | 0 | 7 | 3 | `ac87fafb3269` |
| 22 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 3 | `4d1527ee2f51` |
| 29 | 50 | deadlock | deadlock | 50 | lose | 0 | 55 | 5 | `800b82cc1243` |
| 36 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `d3a0514cea8d` |
| 43 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `4eb176bff59a` |
| 50 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `7ebd164f656c` |
| 57 | 14 | deadlock | deadlock | 14 | lose | 0 | 7 | 3 | `0285007851ad` |
| 64 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `5c9f5a7cd7ca` |
| 71 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `268a7524f4cd` |
| 78 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `5c00aa64b4ff` |
| 85 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `6eb823f74f61` |
| 92 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `e561c4629fdd` |
| 99 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `4ab95b869f50` |
| 106 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `0c6f0801b5e5` |
| 113 | 26 | deadlock | deadlock | 26 | lose | 0 | 23 | 2 | `be65c075403d` |
| 120 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `255841c04ee3` |
| 127 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `93b143fb70ce` |
| 134 | 23 | deadlock | deadlock | 23 | lose | 0 | 19 | 3 | `ccf77e27c740` |
| 141 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `1231b757c472` |
| 148 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `864783b91722` |
| 155 | 20 | deadlock | deadlock | 20 | lose | 0 | 15 | 2 | `edf454d243c1` |
| 162 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `5567345333d8` |
| 169 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `0ee4af4cd091` |
| 176 | 20 | deadlock | deadlock | 20 | lose | 0 | 15 | 2 | `3ea09fdfe97e` |
| 183 | 12 | deadlock | deadlock | 12 | win | 0 | 6 | 2 | `d2f57b156bff` |
| 190 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `bb6f9486f689` |
| 197 | 7 | deadlock | deadlock | 7 | lose | 0 | 2 | 1 | `4ad7fc2cb3a7` |

## `boss_rush`

- 存活天数取值集合（11 个）：28, 34, 38, 40, 44, 48, 50, 52, 56, 58, 60
- 存活天数：最小 28 · 中位数 **60** · 最大 60
- 首战（分母 = 真打起来的 29 局）：胜率 **82.75%** · 负率 17.24% —— lose 5 · win 24
- 吸收态命中：deadlock 14 · free_production 5 · lucky_streak 3 · none 7

死锁日直方图（第几天卡死 → 几条世界线）：

- 第  28 天：#（1 条）
- 第  34 天：##（2 条）
- 第  38 天：#（1 条）
- 第  40 天：#（1 条）
- 第  44 天：#（1 条）
- 第  48 天：##（2 条）
- 第  50 天：#（1 条）
- 第  52 天：##（2 条）
- 第  56 天：#（1 条）
- 第  58 天：##（2 条）

逐条 run seed：

| run seed | 存活天数 | 停止原因 | 吸收态 | 死锁日 | 首战 | 终局气血 | 行囊 | 打过 | final_hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 40 | deadlock | deadlock | 40 | lose | 0 | 24 | 6 | `429351ef091a` |
| 8 | 58 | deadlock | deadlock | 58 | win | 0 | 30 | 13 | `818e89176fee` |
| 15 | 60 | days_reached | none | — | win | 15 | 33 | 9 | `ba5dd90e6607` |
| 22 | 34 | deadlock | deadlock | 34 | win | 0 | 14 | 8 | `e77e1c6ef627` |
| 29 | 52 | deadlock | deadlock | 52 | win | 0 | 28 | 7 | `bcaf08ad7c87` |
| 36 | 60 | days_reached | free_production | — | win | 11 | 34 | 9 | `ee620261a80a` |
| 43 | 60 | days_reached | none | — | win | 64 | 38 | 6 | `0692ce4e7ac9` |
| 50 | 28 | deadlock | deadlock | 28 | win | 0 | 17 | 8 | `1c85c14b14c9` |
| 57 | 58 | deadlock | deadlock | 58 | win | 0 | 29 | 11 | `f7c705a74b93` |
| 64 | 48 | deadlock | deadlock | 48 | lose | 0 | 21 | 6 | `41dee4446e42` |
| 71 | 60 | days_reached | none | — | win | 21 | 33 | 7 | `a1ebbed17dd0` |
| 78 | 34 | deadlock | deadlock | 34 | lose | 0 | 16 | 6 | `ad6666528d4f` |
| 85 | 60 | days_reached | none | — | win | 3 | 31 | 6 | `e15eb117228a` |
| 92 | 60 | days_reached | none | — | win | 11 | 32 | 7 | `966d45abe0a4` |
| 99 | 60 | days_reached | none | — | win | 1 | 39 | 9 | `12a995a35612` |
| 106 | 60 | days_reached | lucky_streak | — | win | 21 | 28 | 10 | `77d4b693628b` |
| 113 | 60 | days_reached | free_production | — | win | 1 | 31 | 5 | `80dfe467e185` |
| 120 | 60 | days_reached | lucky_streak | — | win | 0 | 30 | 12 | `c0424a910281` |
| 127 | 52 | deadlock | deadlock | 52 | win | 0 | 27 | 8 | `9b24eef0cfdf` |
| 134 | 38 | deadlock | deadlock | 38 | win | 0 | 25 | 6 | `eb6a6688b0eb` |
| 141 | 60 | days_reached | free_production | — | win | 63 | 41 | 8 | `48009fb2f9fa` |
| 148 | 60 | days_reached | lucky_streak | — | win | 0 | 32 | 8 | `7342bc5cefee` |
| 155 | 50 | deadlock | deadlock | 50 | win | 0 | 30 | 8 | `03451afdb81f` |
| 162 | 44 | deadlock | deadlock | 44 | lose | 0 | 22 | 8 | `477e2458f45f` |
| 169 | 56 | deadlock | deadlock | 56 | win | 0 | 28 | 9 | `3d0cf2b5590e` |
| 176 | 60 | days_reached | free_production | — | win | 31 | 29 | 6 | `91d08e980e77` |
| 183 | 48 | deadlock | deadlock | 48 | win | 0 | 28 | 8 | `c6fbf61f882a` |
| 190 | 60 | days_reached | none | — | lose | 31 | 31 | 6 | `9b9f4048c1b9` |
| 197 | 60 | days_reached | free_production | — | win | 11 | 30 | 8 | `76aef10bd79a` |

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
| 22 | 60 | days_reached | none | — | lose | 20 | 59 | 12 | `1ec6ce249b6e` |
| 29 | 60 | days_reached | none | — | win | 40 | 63 | 6 | `260ddf1fda26` |
| 36 | 60 | days_reached | none | — | lose | 43 | 58 | 8 | `9a5ee324c571` |
| 43 | 60 | days_reached | none | — | win | 40 | 71 | 3 | `e855e5fd634a` |
| 50 | 60 | days_reached | none | — | lose | 40 | 62 | 7 | `9cd27faf6840` |
| 57 | 60 | days_reached | lucky_streak | — | win | 60 | 73 | 7 | `9cc2c94d8147` |
| 64 | 60 | days_reached | none | — | lose | 30 | 67 | 6 | `aa27e3ee846d` |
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
| 169 | 60 | days_reached | none | — | lose | 30 | 66 | 7 | `be8c5a5ff4fc` |
| 176 | 60 | days_reached | none | — | lose | 40 | 60 | 5 | `6aefc5d2e3b5` |
| 183 | 60 | days_reached | none | — | win | 60 | 77 | 2 | `24c72a2dc4be` |
| 190 | 60 | days_reached | none | — | lose | 40 | 68 | 5 | `af30d0fc17f5` |
| 197 | 60 | days_reached | none | — | lose | 40 | 70 | 4 | `f6f143dbb6b4` |

## `oracle_rollout`

- 存活天数取值集合（4 个）：34, 60, 61, 62
- 存活天数：最小 34 · 中位数 **60** · 最大 62
- 首战（分母 = 真打起来的 29 局）：胜率 **55.17%** · 负率 44.82% —— lose 13 · win 16
- 吸收态命中：deadlock 1 · free_production 20 · lucky_streak 3 · none 5

死锁日直方图（第几天卡死 → 几条世界线）：

- 第  34 天：#（1 条）

逐条 run seed：

| run seed | 存活天数 | 停止原因 | 吸收态 | 死锁日 | 首战 | 终局气血 | 行囊 | 打过 | final_hash |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 60 | days_reached | none | — | lose | 24 | 40 | 8 | `80574b4f509c` |
| 8 | 60 | days_reached | free_production | — | win | 0 | 38 | 13 | `5c21c337c9e5` |
| 15 | 61 | days_reached | none | — | win | 20 | 39 | 9 | `0271e54f37b2` |
| 22 | 60 | days_reached | free_production | — | lose | 18 | 41 | 15 | `71307038332a` |
| 29 | 60 | days_reached | free_production | — | lose | 10 | 43 | 8 | `807c5618508d` |
| 36 | 60 | days_reached | lucky_streak | — | lose | 1 | 40 | 9 | `c770894d838e` |
| 43 | 61 | days_reached | free_production | — | win | 0 | 39 | 8 | `fe38e4a67f25` |
| 50 | 61 | days_reached | free_production | — | win | 24 | 37 | 12 | `f2d3a9f28942` |
| 57 | 61 | days_reached | free_production | — | lose | 10 | 33 | 12 | `cb108bfef368` |
| 64 | 62 | days_reached | free_production | — | lose | 1 | 35 | 14 | `11828bb4ff96` |
| 71 | 61 | days_reached | free_production | — | win | 10 | 34 | 14 | `769195580136` |
| 78 | 60 | days_reached | free_production | — | win | 1 | 34 | 22 | `13b6a8f8f8ec` |
| 85 | 61 | days_reached | none | — | lose | 24 | 35 | 9 | `947e507d1cfa` |
| 92 | 62 | days_reached | free_production | — | lose | 1 | 34 | 15 | `913a26b435f7` |
| 99 | 60 | days_reached | free_production | — | win | 1 | 36 | 16 | `bfdbec43ce40` |
| 106 | 60 | days_reached | free_production | — | win | 0 | 39 | 10 | `f1723b7fd585` |
| 113 | 60 | days_reached | free_production | — | win | 11 | 42 | 5 | `e2e655507e62` |
| 120 | 62 | days_reached | free_production | — | lose | 0 | 34 | 16 | `b2f6f32b371d` |
| 127 | 60 | days_reached | lucky_streak | — | win | 11 | 47 | 10 | `d9f68cee653f` |
| 134 | 60 | days_reached | free_production | — | win | 11 | 37 | 13 | `a0d1715ea063` |
| 141 | 61 | days_reached | free_production | — | win | 0 | 45 | 11 | `b16c0798bfeb` |
| 148 | 60 | days_reached | none | — | lose | 10 | 37 | 9 | `c05bbe1a84e6` |
| 155 | 60 | days_reached | free_production | — | win | 0 | 37 | 13 | `4cad18d65b36` |
| 162 | 60 | days_reached | free_production | — | lose | 13 | 49 | 9 | `b3c27d5a2954` |
| 169 | 60 | days_reached | free_production | — | lose | 0 | 32 | 11 | `336b5a373016` |
| 176 | 61 | days_reached | free_production | — | lose | 10 | 32 | 11 | `ee70c86f8b8c` |
| 183 | 61 | days_reached | lucky_streak | — | win | 96 | 61 | 3 | `9b532a67005f` |
| 190 | 34 | deadlock | deadlock | 34 | win | 0 | 23 | 7 | `41f2130e8f88` |
| 197 | 61 | days_reached | none | — | win | 0 | 37 | 10 | `b4973b00ea3c` |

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
