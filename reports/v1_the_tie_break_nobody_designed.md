<!-- 本文件的数字全部是当前代码树的真实产物（量测命令的原样读数）；正文为手写。 -->

> # 结论先行（五句）
>
> **① W-2 说的那道台阶是真的，我逐位复现了它；但它的病因不是 tie-break。**
> `speed −1` 与 base **逐位恒等**，`speed −2` 一次性 **+21.70 失血 / +15.50pp 力竭**（窗口一，n=400）。
> 我补了 W-2 没做的第二个窗口：**+28.96 失血 / +21.25pp**（窗口二，n=400）。
> **把并列反向（改成玩家同速先手）不消除这道台阶，只把它从 `−2` 平移到 `−3`，幅度逐位不变**
> —— 实测：反向后 `spd−2` 的 400 场终局 hp 向量指纹变成 base 的指纹，`spd−3` 变成原先 `spd−2` 的指纹。
> **所以 A 的判决是第 3 类（离散化）**，不是「tie-break 是意外」也不是「tie-break 是设计」。
>
> **② 但 W-2 那句「玩家在速度打平时永远最后出手」是错的，而它错的方式正好是本棒真正的发现。**
> `"bandit_a" < "player" < "thug_a"` —— 并列（**本棒改前**；改后见 ③）由 **unit id 的拼写**决定，
> 于是同一条并列规则在 `bamboo_ambush`（敌先）与任何 `thug_*`/`reinforce_*`/`veteran` 遭遇里
> **给出相反的先手**。它不是一条偏向敌方的规则，它**不是一条规则**。
>
> **③ 我改的是这个：把并列从「排序算法的副产品」升格成一条具名规则，且**逐位零行为变化**。**
> `ACT_ORDER_TIE_RULE = &"strictly_faster_wins_initiative"`（速度买的是严格更快，同速不算快 → 敌先），
> 判据从 `a < b` 换成 `act_order_side_rank`（读 side，玩家可见量）。
> `--matrix --seed 1 --runs 120` 前后 JSON **除时间戳外 0 处差异**（5040 场 / 110283 decision / 1344 抽检 hash）。
>
> **④ 反向的代价我也量了，交给拍板的人：5 格矩阵读数会动，且它会悄悄退掉一整类控制内容的效力。**
> `escort_chain_grab` objective **75.00%→80.83%**、玩家每回合受击 **1.26→1.18**、玩家阵亡 **0.25→0.19/场**；
> `escort_chain_grab_control` objective **100.00%→99.16%**（**方向是反的**）；
> `curve_1v6_burst` objective **11.66%→8.33%**（断言 #8a 的资源曲线 1v6 读数随之 +11.66pp→+8.33pp）。
> 机制上：`cripple`/`chill`/`frostbite` **全是 −2/层**，而玩家对最快敌人的余量恰好是 2 点
> —— 反向 = 给这三条状态各退掉恰好一点减速效力。**这是内容平衡决策，不该由一行排序细节承担。**
>
> **⑤ 那 6 件「穿了不如不穿」我一件都没救，而这是刻意的：它们不是引擎病。**
> 本棒改动后仍是 **6 件**（逐位恒等）。反向后**跨过先手台阶的从 8 件降到 4 件**、
> 6 件里 3 件（恰好 `speed == −2` 的那 3 件）不再跨台阶；剩下 3 件的病因是
> `speed −3`（2 件）与 `defense −8 / evasion −4`（1 件，`beishui_canjian`，**与速度无关**，实测 `def−8` 探针
> 在三种并列规则下逐位恒等）。**修法在 `loot_lab/data/items/**` 的 8 个 speed 负项上，不在 `_act_order`。**

# V-1 留档：没有人设计过的那条并列规则（2026-07-30）

## 〇、产出条件

| 项 | 值 |
|---|---|
| 基线 HEAD | `0faba11`（九道门全绿；**GUT 实测 2173 / 61 scripts / 21538 asserts**，与棒书一致） |
| 引擎 | Godot 4.6.2-stable (official) |
| ⚠️ 并行棒 | 作业中途 V2 在树上改 `skeleton_lab/{battle_log,game_state,main,screens/world_screen,shot_runner}.gd`。**主树曾出现 1 条红**：`test_world_screen.test_the_preview_admits_the_perk_channel_it_cannot_name`（装备预览按钮文案未提词条通道）。**已证明与本棒无关**——见 §〇.1 |
| 本棒改动 | **3 个文件**：`combat_lab/battle_sim.gd`（`_act_order` 并列判据 + 3 个具名常量 + 1 个公开静态函数）· `combat_lab/CONTRACT.md`（同步该条契约）· `tests/unit/test_battle_sim.gd`（+4 条门）。另覆盖式更新 `combat_lab/STATUS.md` + 本报告 |
| 量测工具 | ① 既有 harness `sim_runner --matrix`（前后比对）② 一次性 SceneTree 探针 `_v1_probe.gd`（**刻意不入库、跑完已删**，照 X4 §五 / Y-1 §十一 / Z-1 §八 / Z-3 §七 / W-2 §六 先例；配方见 §六），跑在**一次性 worktree** `scratchpad/v1_mutwt`（`git worktree add HEAD --detach`，已确认基线复现 2173/2173） |
| 失血口径 | `120 − max(final_hp, 0)`，同 D-12 / Y-1 / Z-1 / Z-3 / W-2（不含 overkill），故可与它们的表逐行对比 |

### 〇.1 V2 那条红与本棒无关 —— 两条证据

1. **在一次性 worktree（`HEAD` 干净树，V2 一个字都没有）里**：基线 **2173/2173 全绿**；
   把本棒的两个文件拷进去，**2177/2177 全绿**（+4 = 本棒的 4 条门，asserts 21538→21548）。
2. **那条红的射程与本棒不相交**：它断言的是世界屏装备按钮的**文案字符串**
   （`test_world_screen.gd:1460`，got `'配上 北冥玉佩（佩饰） · 攻 24→30 · 速 14→11'`），
   不经过 `BattleSim`；而 `world_screen.gd` 的 mtime 落在本棒开工之后。
   **另附**：V2 的在途改动也不污染本棒的矩阵读数——主树基线矩阵与 worktree 基线矩阵
   **除时间戳外 0 处差异**（§三的三方比对第 2 行）。

---

## 一、A 的判决：三类里的第 3 类，而第 1 类的**前提**是假的

### 1.1 我查过的每一处，与它说了什么

| 出处 | 原文要点 | 对「打平算谁先」说了什么 |
|---|---|---|
| `docs/design/COMBAT_DESIGN.md:78`（§2，**设计权威**） | 「**行动顺序排序键**用玩家可直接控制且静态可见的量（位置/预设优先级），不用战斗中动态浮动的量（Super Auto Pets 按攻击力排序被社区痛批"看起来随机"的教训）；UI 预告本回合行动序列。」 | **一个字都没说。** 它只约束**主键**。而它约束主键的那个理由（「玩家可直接控制且**静态可见**」）**恰好否掉 unit id**：玩家一辈子看不到 `bandit_a` 这个串 |
| `docs/design/COMBAT_DESIGN.md:156` | 「stance ……(c) 改**目标规则** tie-break 权重」 | 说的是 `TargetRules` 的 tie-break，**不是行动序的**。全仓唯一一处把 tie-break 当设计旋钮谈的地方，指的是另一个机制 |
| `combat_lab/SPEC.md` | 九断言 + 三不变量 + T1/T2/T3 分层 | **不含**行动序或并列 |
| `docs/adr/0005-combat-form-auto-battle.md:8,11` | 「出手规则 = 冷却+优先级扫描（决策顺位：stance 隐藏行 > 槽 1→4 > stance 兜底 > 普攻/移动）」 | 谈的是**决策顺位**（一个单位这一手放什么），不是**行动顺位**（谁先出手）。六份 ADR 无一处提并列 |
| `combat_lab/CONTRACT.md:58`（改前） | 「**行动顺序** = onfield 存活单位按 (**有效**speed 降序, **id 升序**)（COMBAT_DESIGN §2 静态可控量……）」 | **只声明了机制，没声明语义。** `id 升序` 是「怎么排」，不是「打平时谁占便宜」。而它引的 §2 并不背书这一半 |
| `battle_sim.gd:313`（改前注释） | 「行动顺序：onfield 存活单位按 (速度降序, id 升序)——玩家可控/静态可见量（COMBAT_DESIGN §2）」 | 同上，且「玩家可控/静态可见」这句**被 id 升序自我否证** |
| `target_rules.gd:12` | 「tie-break 全确定性（无 RNG）：主键（血量/威胁/…）→ zone-hop → 同 zone 内 cell Chebyshev → **id 字典序**」 | **决定性反证第 1 类的前提**：`id 字典序` 是本仓**明写过的确定性收尾约定**，不是「稳定排序的副产品」 |
| `combat_lab/CLAUDE.md` 红线② | 「**乘区划分依据是 fold_group（4 个代码级枚举），不是 source/status ID**……逐步 floor 不可交换，**顺序绑内容 ID 则改名即改伤害**」 | **本棒最重的一条证据。** 这条红线的**理由**逐字适用于 `_act_order`：顺序绑内容 ID 则**改名即改先手**。红线本身写给伤害乘区，但它禁的那个形状在这里活着 |
| `docs/EXEC_PLAN.md:704`（「参数 or 结构」判别，用户原文） | 「**结构**：机制本身有强阈值、**先手碾压**、无限回复、不可逃跑、回合滚雪球、或败即归零」 | 「先手碾压」被点名为**结构性**病征。这条同时是**不许把并列反向**的理由：反向 = 系统性把先手送给玩家 |
| `git log -S "_act_order"` | 只有两个提交：`c340eff`（C7b 引擎首落）与 `8768abc`（ST2 把 raw speed 换成有效速度） | **并列这一行从 C7b 那天写下来就没被任何一棒讨论过**。ST2 那一棒动的是主键，不是并列 |
| `git log -S "id 升序"` | `c340eff`（首落）· `3a4a35d`/`627fadb`（L2/DP2 设计与开口闭合，谈的是 fold_group 与 ID 解耦）· `0faba11`（W-2 的报告） | 同上。`3a4a35d`/`627fadb` 里出现「id 升序」的语境恰是**在论证顺序不该绑 ID** |

### 1.2 派棒人点名的那条前科（`_reasons` 依赖 `sort_custom` 恰好稳定）—— `_act_order` **不是**同一族，我核过

前科的原文在 `skeleton_lab/CONTRACT.md:248`：命中飘字对 `damage_breakdown` 按 `|after−before|` 降序，
「并列按 stage 在管线里的原始位置（`idx`）tiebreak（**`sort_custom` 不保证稳定，必须显式兜底**，
否则同 report 可能渲出不同文本）」。

**`_act_order` 从 C7b 那天起就已经满足这条纪律**：它的最后一级键是 `a < b`，而 `a`/`b` 是
`state["units"]` 的**键**（唯一）→ 比较器是**严格全序** → 排序结果与算法是否稳定**无关**，且不消费 RNG。
**所以它今天的确定性靠的是「显式全序」，不是「碰巧稳定」。** 本棒的改动把三级键排成
`(有效速度降序, side rank 升序, id 升序)`，最后一级仍是唯一键 → **严格全序性质保持不变**。
这一条本身也被钉进门里（§四的第 4 条）。

### 1.3 判决

- **第 2 类（tie-break 是设计）—— 排除。** 没有任何 SPEC/CONTRACT/ADR/COMBAT_DESIGN 写过
  「打平时敌方先手」或等价的话。CONTRACT 与代码注释里的 `id 升序` 是**机制声明，不是语义声明**。
- **第 1 类（tie-break 是意外）—— 前提假，结论半真。**
  前提「`id 升序` 只是稳定排序的副产品」**是假的**（`target_rules.gd:12` 明写它是本仓的确定性收尾约定）。
  前提「它系统性地让玩家在打平时吃亏」**也是假的**——`"player" < "thug_a"`，
  在 `thug_*`/`reinforce_*`/`rival`/`sparring_thug`/`veteran` 那 9 个敌方 id 上**玩家反而先手**。
  半真的那一半是：**这条规则的语义从未被设计过，而且它今天由内容 ID 的拼写决定，因此彼此矛盾。**
- **第 3 类（离散化）—— 成立，且它才是 W-2 报的那个症状的病因。** §二给实测证明。

---

## 二、决定性实测：反向并列**不消除**那道台阶，只把它平移一点

### 2.1 探针（属性直改，走真入口 `BattleSim.resolve_with`）

`enc.qinghe.bamboo_ambush` 原样 fixture，只把玩家 `stats.speed`/`stats.defense` 加一个 delta，
`s ∈ 1..400`（窗口一）与 `s ∈ 1001..1400`（窗口二），每场一个独立掷骰。
指纹 = 该 400 场**终局 hp 向量**的 `sha256` 前 16 位（**逐位恒等的判据，不是均值相等**）。

> **口径限定（缺一不可）**：玩家 build `npc.qinghe.chen_yu`，起手属性
> hp120/inner60/atk24/def12/**spd14**/eva8，满血入场，**零装备**（本探针直改属性，**不走 loot 管线**
> —— 故它量的是「有效速度落在哪一档」这件事本身，不含词条通道；词条通道另见 W-2 §2.2）；
> 遭遇 = `bamboo_ambush`（Z-3 重制后那一版，两个敌 **spd 12**，`bandit_a`/`bandit_b`）。
> 这一节全是**条件层**（已经打起来之后），**不是**第一步的无条件风险 —— 那在 §五。

### 2.2 三种并列规则 × 5 个探针 × 2 个窗口（每格 n = 400）

| 探针 | 基线（并列 = id 字典序） | **本棒（具名规则，敌先）** | 反事实（并列 = 玩家先） |
|---|---|---|---|
| **W1** base | 60.52 · 15.75% · `d20a0dbe…` | **60.52 · 15.75% · `d20a0dbe…`** | 60.52 · 15.75% · `d20a0dbe…` |
| **W1** `spd −1` | 60.52 · 15.75% · `d20a0dbe…` | **同上，逐位恒等** | 60.52 · 15.75% · `d20a0dbe…` |
| **W1** `spd −2` | **82.22 · 31.25% · `d8699841…`** | **82.22 · 31.25% · `d8699841…`** | **60.52 · 15.75% · `d20a0dbe…`** ← 变成 base |
| **W1** `spd −3` | 82.22 · 31.25% · `d8699841…` | 同上 | **82.22 · 31.25% · `d8699841…`** ← 台阶搬到这里 |
| **W1** `def −8` | 72.80 · 25.75% · `8b2b6092…` | 同上 | 72.80 · 25.75% · `8b2b6092…`（**三方恒等**） |
| **W2** base | 57.50 · 15.75% · `48213771…` | **同上** | 57.50 · 15.75% · `48213771…` |
| **W2** `spd −1` | 57.50 · 15.75% · `48213771…` | **同上** | 57.50 · 15.75% · `48213771…` |
| **W2** `spd −2` | **86.46 · 37.00% · `6b591cba…`** | **86.46 · 37.00% · `6b591cba…`** | **57.50 · 15.75% · `48213771…`** |
| **W2** `spd −3` | 86.46 · 37.00% · `6b591cba…` | 同上 | **86.46 · 37.00% · `6b591cba…`** |
| **W2** `def −8` | 69.77 · 23.00% · `da683a67…` | 同上 | 69.77 · 23.00% · `da683a67…` |

**四条读法**：

1. **本棒的改动在这 10 格上逐位恒等**（10/10 指纹相同）——不是「均值接近」，是终局 hp 向量相同。
2. **W-2 §3.1 的读数我复现了，逐位**：W1 base→`spd−2` = **+21.70 失血 / +15.50pp**，
   `spd−1` 与 base **400/400 场恒等**，`spd−3` 与 `spd−2` **400/400 场恒等**。W-2 那三行是对的。
   **我补了它没做的窗口二**：**+28.96 失血 / +21.25pp** —— 台阶在两个独立窗口都在，
   而**幅度是窗口相关的**（15.50pp vs 21.25pp），故 W-2 那个「15.50pp」应读作**一个窗口的读数**，
   不是这道台阶的定值。
3. **反事实那一列是本棒最重要的一个数**：`spd−2` 的指纹变成 base 的指纹，`spd−3` 的指纹变成
   原先 `spd−2` 的指纹。**即：反向并列 = 把台阶整体平移一点速度，幅度一位不改。**
   「打平吃亏」不是台阶的病因，**「只有 2 点余量 + 严格比较」才是**。
4. **`def −8` 三方逐位恒等** → `beishui_canjian`（spd 0 · def −8 · eva −4）那件的问题
   **与并列规则无关**，任何一种 tie-break 都救不了它。

---

## 三、B：我改了什么，为什么它是最小的那个，以及矩阵前后比对

### 3.1 改动（一处判据 + 三个具名常量 + 一个公开函数）

```gdscript
// godot/labs/combat_lab/battle_sim.gd —— _act_order 的并列这一级
+ const ACT_ORDER_TIE_RULE: StringName = &"strictly_faster_wins_initiative"
+ const ACT_ORDER_SIDE_RANK: Dictionary = {"enemy": 0, "player": 1}
+ const ACT_ORDER_SIDE_RANK_UNKNOWN: int = 2
+ static func act_order_side_rank(state: Dictionary, uid: String) -> int:
+     return int(ACT_ORDER_SIDE_RANK.get(String(state["units"][uid]["side"]), ACT_ORDER_SIDE_RANK_UNKNOWN))

  actors.sort_custom(func(a, b):
      ...
      if sa != sb: return sa > sb
+     var ra := act_order_side_rank(state, a); var rb := act_order_side_rank(state, b)
+     if ra != rb: return ra < rb
      return a < b)          # ← 降级为「同侧同速」的最后一级确定性兜底
```

**规则名就是语义**：`strictly_faster_wins_initiative` = 速度买的是「严格更快」，同速不算快
→ 同速时敌方先出手，玩家必须严格快过场上最快的敌人才买得到先手。
**判据从 id 拼写换成 side**——side 是 COMBAT_DESIGN §2 要求的那种「玩家可直接控制且静态可见的量」，
unit id 不是。

**确定性**：三级键的最后一级仍是唯一的 uid → 严格全序 → 与 `sort_custom` 稳定性无关；
**本棒不引入任何随机**，`check_rng` 0 违规（硬约束 ②）。

### 3.2 为什么这是最小的那个（考虑过又否掉的三个）

| 方案 | 否掉的理由 |
|---|---|
| **反向并列（玩家同速先手）** | **不治病**（§二：台阶只平移，幅度一位不改）；**代价实测不小**（§3.3：5 格矩阵读数动）；**机制上退掉一整类内容的效力**（`cripple`/`chill`/`frostbite` 全是 −2/层，玩家对最快敌人的余量恰是 2 点 → 反向 = 各退一点减速）；且 `EXEC_PLAN:704` 把「先手碾压」点名为结构性病征。**它是内容平衡决策，不是排序细节** → 交拍板的人，附 §3.3 的实测账 |
| **改速度的粒度**（有效速度 ×K 后再比、或换 ATB 累积器） | 这才是「治第 3 类」的正解，但它**动主键**：`_eff_stat` 是命中/伤害/行动序共用的入口，`×K` 会让 status 的 `stat_mods`（全是小整数）语义整体变味；ATB 累积器与 COMBAT_DESIGN §2「UI 预告本回合行动序列」的可预告性打架，且必然改判**全部 39 格**。**这是一次 C8 级调参 + 契约变更，不是一棒的量级** → 记 STATUS |
| **只改 6 件装备的 speed 负项** | 是**正解之一**，但 `loot_lab/data/items/**` 不在本棒 owns（棒书明写「改物品数值先报告不要自己动」）→ §五给逐件清单交回 |
| **纯注释：把 `id 升序` 的语义写进 CONTRACT，不动代码** | 不够——**病灶是判据本身绑在 ID 拼写上**。写一段注释解释「今天恰好是敌先」，下一份 `thug_*` 遭遇进来就静默变成「玩家先」，而**没有任何一环会表态**（§3.4 实测：反向并列打不红任何一条既有测试） |

### 3.3 矩阵前后比对（`--matrix --seed 1 --runs 120`，39 格 / 5040 场）

**三方比对（JSON 逐键递归 diff，忽略 `elapsed_ms`/`generated_at`）**：

| 比对 | 实质差异数 |
|---|---|
| 主树基线 vs **worktree 基线** | **0**（→ V2 的在途改动不污染矩阵） |
| worktree 基线 vs **worktree + 本棒改动** | **0** |
| worktree 基线 vs worktree + **反事实（玩家先）** | **100**（分布在 5 格 + 3 处 root 汇总） |

**本棒改动**：九断言 + 三不变量**逐条同 verdict、同 measured 字符串**；
不变量①`1344/1344` · ②`110283/110283` · ③`19 份 .gd` + `5040/5040` **全部逐位不变**。
~~**→ 没有任何一份既有留档因本棒过期。**~~

> 🔴 **2026-07-30 订正（U-1，由第七轮外部评审推翻。保留原文存证）**：
> 划掉那句**把「数值表 0 差异」推成了「留档 0 过期」，而这两件事的作用域不同**。
> 评审的判决逐字如下：「行为矩阵虽为 0 差异，但**旧留档里的『并列由 unit id 决定』仍原样存在**。
> 因此『既有留档没有任何过期』**最多只对数值表成立，对机制解释不成立**。」
> **订正后的说法**：本棒**没有任何一份既有留档的数值读数**过期（矩阵 0 差异，可复算）；
> 但本棒**让九处机制解释过期了** —— `reports/w2_...md` **三处**（结论先行② + §3.1 机制段 +
> §3.1 那个 blockquote）· `reports/v2_...md` **两处**（§二 + §4）· 本文件 结论先行② 那句现在时的
> 「并列由 unit id 的拼写决定」· `combat_lab/STATUS.md:19-20` 同一句，
> 以及**本棒 owns 之外**的 `godot/labs/loot_lab/STATUS.md:32-33` 与
> `godot/labs/skeleton_lab/STATUS.md:171-172`。
> **另有 3 处是「无留档过期」这句断言自己的拷贝**（本文件 §3.3 这两句 + `combat_lab/STATUS.md:24`）。
> U-1 已按本仓惯例逐处划掉原文 + 说明何时被什么改掉（owns 外两处已列出交派棒人）。
> 留档 `reports/u1_two_orders_nobody_wrote_down.md`。
> **一般教训**：「行为零变化」证的是**数值不动**；「留档不过期」还要求**没有人写下过被改掉的那条机制**
> —— 一次改动可以同时是前者的真、后者的假。

**反事实（若反向）会动的 5 格 + 3 处汇总，逐条列出**：

| 格 | 字段 | 基线 → 反向 |
|---|---|---|
| `escort_chain_grab` | objective 成功率 | **75.00% → 80.83%**（+5.83pp） |
| | 玩家每回合受击（#4/#6 载体） | **1.26 → 1.18** |
| | 玩家阵亡/场（centi） | **25 → 19** |
| | 敌命中总数 | 728 → 766 |
| | 中位回合 | 7（mean 6.82 → **7.05**，max 9 → 10） |
| `escort_chain_grab_control` | objective 成功率 | **100.00% → 99.16%**（**−0.84pp，方向是反的**） |
| | 玩家命中总数 | **250 → 178**（−29%） |
| | 玩家每回合受击 | 0.24 → 0.17 |
| | 被动发动总数 | 172 → 153 |
| `curve_1v6_burst` | objective 成功率 | **11.66% → 8.33%**（−3.33pp） |
| | 玩家/敌命中总数 | 4695→4736 / 3529→3512 |
| | 中位回合 | 34（mean 33.50 → 33.35，max 45 → 46） |
| `curve_1v6_sustain` | 中位回合 | **29 → 30**（mean 30.04 → 30.29） |
| | 敌命中总数 | 2510 → 2553 |
| `encircle_1v6` | 敌命中总数 | 310 → 321 |
| **root** | **断言 #8a**（资源曲线 1v6） | burst−sustain **+11.66pp → +8.33pp**（仍通过） |
| **root** | 断言 #9 的 36 格中位表 | `curve_1v6_sustain` 29→30 · `escort_chain_grab` mean 6.82→7.05 · `escort_chain_grab_control` mean 8.35→8.25 · `curve_1v6_burst` max 45→46 |
| **root** | 不变量② | `110283 → 110247` decision |

**⚠️ 这些 Δ 不是干净的效应估计**：改行动序会**整条重排 battle 流的消费顺序**，
故每一格都是「机制变化 + RNG 流重对齐」的混合。**能当机制读的只有方向一致的那两条**：
`escort_chain_grab`（玩家受击↓、阵亡↓、objective↑ = cripple 不再夺走先手）与
`escort_chain_grab_control`（objective **↓**）—— **后者说明反向不是单调对玩家有利的。**

**若反向，会过期的既有留档（点名，不重跑）**：
`reports/y1_mid_band_encounters.md`（`escort_chain_grab` 那一格 69.16 与 objective 75%，Y-1 刚立的「中等难度」读数）·
`reports/c9b_control_chain_matrix.md` 与 `reports/c9c_control_chain_pareto_matrix.md`
（`escort_chain_grab_control` 与 `chain_*` 系列的控制链读数）·
`reports/c8_round1_matrix.md`（首轮 39 格基线）·
`reports/s5_pareto_matrix.md` / `reports/st4a_split_matrix.md` / `reports/st4b_control_matrix.md`
（含 `curve_1v6_*` / `encircle_1v6` 的格）·
`reports/assert3_master.md`（`encircle_breakout_1v6_master` 那格本身不动，但它引的 `encircle_1v6` 基线动）·
`combat_lab/CONTRACT.md` 与 `combat_lab/STATUS.md` 里所有引 `escort_chain_grab` 47.52/69.16 的行。
~~**本棒改动一份都不过期。**~~ —— **2026-07-30 订正（U-1）**：这句只对**上面那张表所在的口径（数值读数）**
成立。本棒**让九处机制解释过期了**，清单与订正见 §3.3 那个红框。

### 3.4 一条附带发现：反向并列**打不红任何一条既有测试**，九断言也全过

反事实那一跑：**全套 GUT 2173 条既有测试 0 红**（连红的 3 条全是本棒新加的门），
`--matrix` 九断言 **9/9 通过**、三不变量 **3/3 通过**。
**即：在本棒之前，把「打平算谁先」整个反过来，本仓没有任何一环会表态。**
这正是为什么它需要一道门，而不是一段注释。

---

## 四、C：那道门（4 条，`test_battle_sim.gd`）

**钉的不是「顺序对不对」，是「顺序由谁决定」。** 分母 = 两份逐位同构、**只差敌方 id 拼写**的同速 1v1：
`bandit_a`（排在 `"player"` 之前）与 `thug_a`（之后）。**必须两格一起跑**——
单跑 `bandit_a` 那格新旧同解、恒绿，抓不到任何东西。

| # | 测试 | 钉住什么 |
|---|---|---|
| 1 | `test_equal_speed_initiative_rule_is_declared_and_names_its_intent` | 规则**有名字且名字说出意图**（`ACT_ORDER_TIE_RULE == "strictly_faster_wins_initiative"`）；`SIDE_RANK[enemy] < SIDE_RANK[player]`；`act_order_side_rank` 读的是 **side**（同一 uid 换 side 就换序位） |
| 2 | `test_equal_speed_initiative_is_not_decided_by_unit_id_spelling` | 两种敌方拼写下同速先手**必须同一个答案**（= 敌先） |
| 3 | `test_strictly_faster_player_still_acts_first_in_both_spellings` | **正对照**：玩家严格更快（+1）时先手仍归玩家 → 本规则只管**同速**，不许越界成「敌方恒先」 |
| 4 | `test_act_order_is_a_strict_total_order_so_stability_is_irrelevant` | 全场同速三单位（`player`/`thug_a`/`thug_b`）：两跑逐位一致 + 出手序恰为 `[thug_a, thug_b, player]`（先分侧、同侧再落 id）→ 把「确定性不依赖 `sort_custom` 稳定性」这条**从未被声明的性质**写成断言 |

### 变异钉（**分母全套**，跑在一次性 worktree）

| | 全套 GUT | 红的条数 | 红在哪 |
|---|---|---:|---|
| 本棒改动（对照） | **2177 / 2177 全绿** · 61 scripts · 21548 asserts | 0 | — |
| **变异 A**：并列退回裸 `return a < b` | 2175 / 2177 | **2** | 门 2（`thug_a` 那格）+ 门 4 |
| **变异 B**：`ACT_ORDER_SIDE_RANK` 反向（玩家先） | 2174 / 2177 | **3** | 门 1 + 门 2（**两格都红**）+ 门 4 |

**变异 A 的红字原文**（门 2）：

> `["player"] expected to equal ["thug_a"]:` 同速（双方 speed 12）时的先手必须由
> `ACT_ORDER_TIE_RULE(strictly_faster_wins_initiative)` 决定——速度买的是「严格更快」，同速不算快，
> 故**同速时敌方先出手**。实测敌方 id='thug_a' 时首个出手者是 'player'，不是规则说的那一侧。
> 两种病因各自的读法：① 两格答案**相反** → 先手被 unit id 的字典序改写了（'player' 与 'thug_a' 的
> 相对拼写），这条规则退化成排序算法的副产品——改一个内容 ID 的名字就能改先手
> （combat_lab/CLAUDE.md 红线② 同型）；② 两格答案**一致但反了** → `ACT_ORDER_SIDE_RANK` 被改向了，
> 那是一次**内容平衡决策**（会一次性退掉 cripple/chill/frostbite 各一点减速效力，并改判 5 格矩阵读数），
> 不是排序细节，不该由这一行悄悄发生。

**变异 A 的红字原文**（门 4）：

> `ARRAY(["player", "thug_a", "thug_b"]) != ARRAY(["thug_a", "thug_b", "player"]).` 3 of 3 indexes do not match.
> 同速时：先按 `ACT_ORDER_TIE_RULE` 分侧（敌先），同侧同速再落 id 升序（最后一级确定性兜底）

**变异 B 另外触发的门 1 红字**：

> `[1] expected to be < than [0]:` 该规则的内容 = 同速时敌方先出手（玩家必须严格快过场上最快的敌人才买得到先手）

**两条变异各自说出了不同的病**（A = 「退化成拼写」，B = 「这是内容平衡决策」），
不是同一句「顺序变了」。

---

## 五、第一步那两个无条件风险数，以及那 6 件还剩几件

### 5.1 第一步的无条件力竭风险：**逐位不变，而且是可证的，不只是实测的**

Z-3/W-2 的 p0（直接走、零装备）= **3.25%（窗口一）/ 5.25%（窗口二）**。**本棒改动后一位不动**，
两条理由（第二条比第一条硬）：

1. **实测**：`bamboo_ambush` 零装备那一格在三种并列规则下**400 场终局 hp 逐位恒等**
   （§2.2 的 `base` 行，两个窗口 4 个指纹全同），且它在 `--matrix` 里也 0 差异。
2. **可证**：并列规则**只在跨侧同速时才有任何作用**。第一步只可能装备
   `loot.qinghe.market_common` 掏出来的东西，而那张表的可装备件只有三样——
   `old_iron_sword`（**spd −1**）· `qingzhu_jia`（spd +1）· `liufeng_dao`（spd +1）。
   **表里没有任何一件 speed ≤ −2** → 玩家有效速度 ≥ 13 > 敌 12 → **第一步根本到不了并列**。
   故 p0 与 p1 **在两种并列方向下都不可能变**。
   **→「不得让第一步变成必胜」这条约束本棒不是「满足了」，是「碰不到」。**

⚠️ **引用纪律**：3.25% / 5.25% 是 **policy 层的无条件**风险（含 70% 那一支什么都没发生）；
`bamboo_ambush` 的 15.75% 力竭是**条件概率**（已经打起来之后）。两者**不混用**，
§二整节是条件层。另：**引 X-4 那组 `hp∈[1,90] = 31.10%` 必须带限定** ——
那是「旧 5 个触发器**各等权 400 次**、5 组**共享同一批 seed**」的实验混合率，
只能证伪「中间血量不可达」这个否定命题；本报告不与它做任何数值比较。

### 5.2 那 6 件：本棒改动后仍是 **6 件**，反向后 **3 件**不再跨台阶

**全目录 23 件可装备物品的 speed 列**（`loot_lab/data/items/*.json` 实测，非引用）：

| speed | 件数 | 物品 |
|---:|---:|---|
| **−4** | 1 | `xuanwu_zhongjia`(rare) |
| **−3** | 3 | `beiming_pei`(rare) · `fanzhen_zhanpao`(rare) · `xuantie_ling`(rare) |
| **−2** | 4 | `bagua_pan`(rare) · `dumang_zhen`(rare) · `poyao_zhandao`(rare) · `xuepo_dao`(rare) |
| −1 | 1 | `old_iron_sword`(common) |
| 0 | 10 | — |
| +1 / +2 | 4 | `liufeng_dao` · `qingzhu_jia` · `liebao_hufu` · `liuye_feidao` |

**跨过先手台阶的门槛**（玩家 spd 14 · 敌 spd 12）：本棒改动下是 `speed ≤ −2` → **8 件**；
反向后门槛升到 `speed ≤ −3` → **4 件**。

W-2 §3.2 那 6 件逐件的去向：

| 物品 | speed | 病因 | 本棒改动后 | 反向后 |
|---|---:|---|---|---|
| `dumang_zhen` rare（+23.99 失血 / +17.00pp） | **−2** | 台阶 | 仍跨台阶 | **不再跨台阶** |
| `xuepo_dao` rare（+6.68） | **−2** | 台阶 + def−4 | 仍跨台阶 | **不再跨台阶** |
| `poyao_zhandao` rare（−0.46，CI 跨 0） | **−2** | 台阶 | 仍跨台阶 | **不再跨台阶** |
| `beiming_pei` rare（+2.43，CI 跨 0） | **−3** | 台阶 | 仍跨 | **仍跨** |
| `xuantie_ling` rare（−0.12，CI 跨 0） | **−3** | 台阶 | 仍跨 | **仍跨** |
| `beishui_canjian` **epic**（+3.86） | **0** | **def −8 / eva −4，与速度无关** | 不涉台阶 | **不涉台阶**（§2.2 `def−8` 探针三方逐位恒等） |

**⚠️ 一条我没有量的东西，照实说**：上表判的是「**还剩几件跨过先手台阶**」——一个定义精确、
由 speed 一位决定的量。**「跨不跨台阶」≠「穿了值不值」**：那 3 件在不跨台阶之后是否真的转正，
取决于它们剩下的 def/eva 负项与词条通道，**本棒未测**（要测得走 loot 管线 + 词条，那是 W-2 §2.1 那套探针，
而 `loot_lab` 不在本棒 owns）。**不要把「3 件不再跨台阶」读成「3 件被救回来了」。**

---

## 六、复现

```powershell
# 九道门
python tools/check_gd.py ; python tools/check_rng.py ; python tools/check_lab_boundary.py
python tools/check_content.py ; python tools/check_project.py ; python tools/check_docs.py
python tools/check_status_freshness.py
godot --headless --path godot --import --quit
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit
# 六份门自测
python -m unittest tools.tests.test_check_content tools.tests.test_check_docs `
  tools.tests.test_check_lab_boundary tools.tests.test_check_status_freshness `
  tools.tests.test_drift_partners tools.tests.test_hooks
# 矩阵前后比对（§3.3）
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- --matrix --seed 1 --runs 120 --out <abs.json>
```

### 一次性探针（`_v1_probe.gd`，**刻意不入库、跑完已删**；只在 worktree 里跑过）

理由同 X4 §五 / Y-1 §十一 / Z-1 §八 / Z-3 §七 / W-2 §六：它调的全是既有 public 入口
（`BattleAssembler.load_libs/load_arena` + `EncounterSetup.from_dict` + `BattleSim.resolve_with`
+ `report["outcome"]`），把它变成第八个 harness 只会多一份要维护的东西。

```gdscript
extends SceneTree
# bamboo_ambush 原样 fixture，只给玩家 stats 加一个 delta；两个窗口各 400 个独立 seed；
# 指纹 = 400 场终局 hp 向量的 sha256 前 16 位（逐位恒等的判据，不是均值相等）。
var d: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(".../bamboo_ambush.json"))
#   玩家 stats["speed"] += spd_delta ; stats["defense"] += def_delta
for s in range(1 + offset, 401 + offset):            # offset 0 / 1000 = 两个独立窗口
    var rep := BattleSim.resolve_with(EncounterSetup.from_dict(d), s, [], libs, arena)
    记 rep["outcome"]["units"] 里 id=="player" 的 hp
var fp := JSON.stringify(hps).sha256_text().substr(0, 16)
```

> **踩到一个已登记的坑，记一笔**：指纹最初写成 `("%s" % hps).sha256_text()` →
> 10 格指纹全相同（`"%s" % array` 被当成 **format-arg-list**，不是「把数组转成串」）。
> 若没有「base 与 spd−2 的指纹必须**不同**」这个自检，这个 bug 会静默地把
> 「三方逐位恒等」这个结论伪造出来。改用 `JSON.stringify`。

### 验收（收尾实测）

**九道门全绿 · 六份门自测全绿（312 条）· GUT 2177 / 2177 / 61 scripts / 21548 asserts**
（= 基线 2173 + 本棒 4 条门；**在一次性 worktree 的干净树上量的**，主树另有 V2 在途的 1 条红，见 §〇.1）。

⚠️ **一处本棒 owns 之外的门驱动数字**：本报告落盘 → `check_docs` 的「聚合报告」实测值
**42 → 43**，而 `README.md:198` 写死了 `42 份`。**本棒按棒书不自己改 README**。
建议顺手换成 `check_docs` 自己给的不腐烂写法（Y-1 已提过同一条）：下界 `40+ 份`
或 commit 锚点 `截至 <hash> 为 43`。

---

## 七、我不同意派棒人或 W-2 的四条

### 1. 我不同意棒书把「tie-break 是意外」写成第 1 类时给的那两条前提 —— 两条都不成立

- **「`id 升序` 只是一个稳定排序的副产品」**：假。`target_rules.gd:12` 明写
  `id 字典序` 是本仓 tie-break 链的**确定性收尾约定**；而 `_act_order` 的比较器一直是**严格全序**，
  它的确定性**从来不依赖 `sort_custom` 稳定**（§1.2 —— 派棒人点名的 `_reasons` 前科**不适用于本函数**）。
- **「它系统性地让玩家在打平时吃亏」**：假。`"player" < "thug_a"` ——
  在 `thug_*`/`reinforce_*`/`rival`/`sparring_thug`/`veteran` 上**玩家反而先手**。

**但病还在，只是形状不同**：它不是一条偏向敌方的规则，**它不是一条规则**。
真正该说的是「同一条并列在两份遭遇里给出相反的答案」。**这比「玩家吃亏」更值得修**，
因为「玩家吃亏」还能当成一个可接受的设计选择，而「答案取决于拼写」不能。

### 2. 我不同意 W-2 §3.1 那句「玩家在速度打平时永远最后出手（`"p" > "b"`）」

它在 `bamboo_ambush` 那一格成立（`bandit_*`），在 `skirmish_1v3`（`thug_*`）/
`encircle_1v6` 的 `reinforce_*` / `duel_rival` 的 `rival` 上**不成立**。
W-2 从**一格**推出了一条**全局规则**，而那一格的敌方 id 恰好都在 `'p'` 之前。

**这是一条新鲜出炉的陈旧事实候选**：它已经被写进 `reports/w2_...md` 的**结论先行 ②**、
`loot_lab/STATUS.md`，并被本棒的棒书**逐字复述**。按 X-5 那批审计的口径，它属于
「作用域被悄悄放大」那一类。**订正后的说法**：并列的答案由内容 ID 的拼写决定，
在**今天可达的 6 处跨侧并列上恰好全部落在「敌先」这一侧**——是巧合，不是规则。
（本棒改动**把这个巧合变成了规则**，所以从今天起那句话是对的，但理由换了。）

### 3. 我不同意「改核心排序」是这一棒该交的东西 —— 血量账不划算，而账我算出来了

派棒人给的三类里，1 与 3 都指向「改核心」。**我改了核心的一行，但刻意让它零行为变化**，
因为反向的账是这样的：**收益** = 4 件（不是 6 件）不再跨台阶，且**台阶本身不消失**；
**代价** = 5 格矩阵读数动、7 份既有留档部分过期、`cripple`/`chill`/`frostbite` 三条内容各退一点效力、
Y-1 上周才立的「中等难度」读数当场作废，而 `escort_chain_grab_control` 实测**变差**。

**「不许把并列反向」现在是一条写进 CONTRACT 的话，且有门看着。**
要反向随时可以——但它会红，红字会说「这是一次内容平衡决策」，
**这正是它该有的样子**：一个内容决策不该由一行排序细节悄悄发生。

### 4. 派棒人和 W-2 都没提、但我量到的更要紧的一条：**这道台阶今天有一条内容通路，而它已经被用上了**

`status.cripple`（`skill.grapple.qinna` · chance 8000 · dur 3）给玩家 **speed −2**，
而玩家对最快敌人的余量**恰好是 2 点**（14 vs 12 / 15 vs 13）。
**即：敌方控制手的减速数值，与「夺走玩家先手」是精确对齐的。**
`escort_chain_grab`/`_control`/`curve_1v6_*`/`encircle_1v6` 四份 fixture 都在吃这个对齐
（§1 的 6 处可达并列里有 5 处是它造的）。

**这件事有两个读法，我不知道哪个是真的，所以照实报**：
① 它是**设计**——那么「减速改行动序」这条 `STATUS_EFFECTS_DESIGN` 的支柱在这里被兑现得很漂亮，
反向并列会把它拆掉一半；② 它是**巧合**——那么这个游戏最重要的一条控制内容，
它的数值正卡在一个没人声明过的阈值上，任何人调一次玩家 `PLAYER_SEED_STATS.speed` 或敌方 speed
都会静默地让它全有或全无。
**两个读法下都指向同一条建议**：`cripple` 的 `speed −2` 与玩家/敌方 speed 的**差值**
应该被写成一条声明（像本棒对并列做的那样），而不是继续躺在两个数据文件的减法里。
本棒没动它——那是内容平衡，且跨 `data/statuses/` 与 `data/encounters/` 两处定标。
