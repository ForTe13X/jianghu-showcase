<!-- 本文件的数字全部是当前代码树的真实产物（量测命令的原样读数）；正文为手写。 -->

> # 结论先行（六句）
>
> **① 我先订正了 V1 造成的那条陈旧事实，因为评审对它的判决是对的。**
> V1 从「矩阵 0 差异」推出「没有任何既有留档因此过期」——**那两句的作用域不同**。
> **落点共 12 处** = **9 处机制解释**（「并列/打平由 unit id 决定」及等价说法）+ **3 处「无留档过期」那句本身**。
> **其中 10 处在我 owns 内、已按本仓惯例逐处划掉原文 + 说明何时被什么改掉**
> （`reports/w2_...md` 三处 · `reports/v2_...md` 两处 · `reports/v1_...md` 三处 · `combat_lab/STATUS.md` 两处），
> **2 处在 owns 之外（`loot_lab`/`skeleton_lab` 的 STATUS）、原文未动、清单在 §一.2 交回**。
> **数值表一个字没动**——那部分没过期。
>
> **② 两处「规则缺席」我都做到了零行为变化，但两处的「零」不是同一种零，我把两种都写清楚。**
> 同波增援次序：**由构造零变化**（新函数返回的正是旧那个循环下标）。
> 报告直方图排序：**在全部可达输入上零变化**（键数有界 ≤ 16 = 可证 + 全量点数 + 矩阵实测三重），
> **在 17 键以上不同解，而那正是修的东西**。`--matrix --seed 1 --runs 120` 前后 JSON **0 处实质差异**、
> 兄弟 md **0 处差异**（39 格 / 5040 场；九断言 + 三不变量逐条同 verdict 同 measured 串）。
>
> **③ 「把稳定性当成了事实」这个病名可以再精确一格：稳定性是真的，但它有一条没人写下来的阈值。**
> 实测（Godot v4.6.2.stable.official.71f334935，无随机、无抽样，同输入同输出）：
> **n ≤ 16 两趟法与「同数按名升序」同解；n = 17 起给出的是名的恰好逆序；n ≥ 40 起是任意交错。**
> 也就是说旧注释不是写了一句假话，是**写了一句只在某个规模以下为真、而那个规模从未被声明**的话
> —— 与第七轮 §② 的「场景基底未声明」同型。
>
> **④ 我不同意评审把这两处无条件说成「比 `_act_order` 更严重」——按「今天有多少读数压在上面」这把尺子它反了。**
> 全量点数：`data/encounters/` **42 份 fixture 里 6 份有增援，而每一个 wave≥1 恰好只有 1 人
> → 同波那一级键在今天的内容上一次都没被触发**（0/42）。而 `_act_order` 的并列在今天有 **6 处可达**、
> **5 份 fixture 的效力建立在它上面**（V1 §1）。按「规则缺席的纯度」评审是对的；
> 按「今天有多少读数会因它漂移」`_act_order` 重得多。**这两把尺子给出相反的排序，不该混成一句「更严重」。**
>
> **⑤ 评审判 `TargetRules` 不是缺陷——我核过，同意，没动。**
> `target_rules.gd:180-193` 的 `_ranked` 是显式 4 级键、末级是 uid（`cands` 内唯一）→ 一直是**严格全序**，
> 与 `sort_custom` 稳定性无关；`test_target_rules.gd:75` 明写「全等距 → id 字典序」。
> 它和另两处的区别是**它把末级键写在比较器里**，而另两处一处写在局部变量里、一处押在算法性质上。
>
> **⑥ 评审说的「两处 `sort_custom`」有一处不在我 owns 里，而那一处比我修的这处更糟——原文交回。**
> `godot/labs/skeleton_lab/battle_log.gd:709-712` 是同一形状，但两点更坏：
> ① 它的注释**直接断言了一句假话**——「排序键含计数与 key 本身 → 全确定性」，而比较器只读计数；
> ② 它的键是 `skill_id|reason` 的**叉积**（5 招 × 9 原因 = 45），**17 键这条线在那里是真的可达**。
> 我修的这处（`skip_reasons` ≤ 9 · `missing_reasons` = 3）反而是不可达的那一处。
>
> **⚠️ 一条要你动手的**：本报告落盘让 `check_docs` **红两处** —— `README.md:229`（中）与 `:730`（英）
> 把「聚合报告」写死成 `45`，实测已 `46`。**`README.md` 不在本棒 owns，按棒书没动**（§4.2 有原样读数）。
> **另八道门 + 六份门自测全绿。**

# U-1 留档：两条没有人写下来的次序（2026-07-30）

## 〇、产出条件

| 项 | 值 |
|---|---|
| 基线 HEAD | `49c393f`（九道门全绿；**GUT 实测 2185 / 61 scripts / 22140 asserts**，与棒书一致，在一次性 worktree 的干净树上独立复现） |
| 引擎 | Godot v4.6.2.stable.official.71f334935 |
| 并行棒 | **无**。全程 `git status` 只出现本棒的 10 个文件（7 个交付 + 3 份被订正的既有留档） |
| 本棒改动 | **7 个文件**：`combat_lab/battle_sim.gd`（`_reinforce` 同波键 + 3 个具名常量 + 1 个公开静态函数）· `combat_lab/sim/sim_analysis.gd`（`_sorted_by_count` → 具名规则 + 公开 `sorted_by_count`，两趟排序换一趟严格全序）· `combat_lab/CONTRACT.md`（三处同步）· `combat_lab/STATUS.md`（覆盖式更新 + 订正）· `tests/unit/test_battle_sim.gd`（+2 条门）· `tests/unit/test_sim_analysis.gd`（+2 条门）· 本报告。**另订正 3 份既有留档**（`reports/{w2,v2,v1}_*.md`，§一） |
| 量测工具 | ① 既有 harness `sim_runner --matrix`（前后比对，JSON 逐键递归 diff + md 逐行 diff）② 一次性 SceneTree 探针 `_u1_probe.gd`（**刻意不入库、跑完已删**，照 X4 §五 / Y-1 §十一 / Z-1 §八 / Z-3 §七 / W-2 §六 / V-1 §六 先例；配方见 §五）③ 一次性 Python 全量点数（`data/encounters/*.json` 波次结构），跑在**一次性 worktree** `scratchpad/u1_mutwt`（`git worktree add HEAD --detach`，**已确认基线复现 2185/2185**） |
| 备份 | `scratchpad/u1_bak/`（**文件拷贝，不用 `git checkout`**） |

---

## 一、第 1 项：订正我上一棒造成的那条陈旧事实

### 1.1 评审的判决，以及它为什么对

派棒人在给评审的材料里写「矩阵 0 差异 → **没有任何既有留档因此过期**」（转述 V1 §3.3）。判决逐字：

> 行为矩阵虽为 0 差异，但**旧留档里的「并列由 unit id 决定」仍原样存在**。
> 因此「既有留档没有任何过期」**最多只对数值表成立，对机制解释不成立**。

**它对，而且错的那一步在 V1 报告自己身上**：V1 §3.3 的原文就是
「九断言 + 三不变量逐条同 verdict、同 measured 字符串 … **→ 没有任何一份既有留档因本棒过期。**」
——**箭头左边是数值，右边是留档；这个箭头本身就是那个作用域漂移。**
「行为零变化」证的是**数值不动**；「留档不过期」还要求**没有人写下过被改掉的那条机制**。
一次改动完全可以同时是前者的真、后者的假 —— V1 就是。

### 1.2 全部落点清单（先 grep 全，再改；含 owns 之外）

判据：任何一处写着「并列/打平由 unit id（或字典序 / id 升序）决定」或等价说法的地方，
自 V1（`4f1c140`）起为假 —— 今天它由 `ACT_ORDER_TIE_RULE` / `ACT_ORDER_SIDE_RANK`（读 side）决定，
`id 升序` 只是**同侧同速**的兜底。**加上 V1 那句「无留档过期」本身。**

grep 口径（主树，排除 `.claude/worktrees/`）：
`-e "最后出手" -e "tie-break 是" -e "并列由" -e "id 升序" -e "id 字典序" -e "打平"`。

| # | 文件:行（改前） | 原文要点 | owns | 处置 |
|--:|---|---|:-:|---|
| 1 | `reports/w2_the_word_channel_and_the_speed_cliff.md:14-15` | 结论先行②「按 `(有效速度降序, id 升序)` 排 … **12 因 tie-break 是 id 字典序而「player」>「bandit_*」，打平即最后出手**」 | ✅ | 划掉机制半句 + 🔴 订正框；**`+21.70 失血 / +15.50pp` 一位不动** |
| 2 | 同上 `:161-166` | §3.1「机制已核到源码 … 按 `(有效速度降序, id 升序)` 排行动序」+「tie-break 是 **id 字典序**，`"bandit_a" < "bandit_b" < "player"` → **玩家打平即最后出手**」 | ✅ | 划掉两处机制表述 + 🔴 订正框；三条读数（一位不影响 / 打平即最后出手 / 与 12 逐位相同）**在这一格全部仍成立，变的是「为什么」** |
| 3 | 同上 `:172-173` | blockquote「tie-break 用 id 字典序，意味着**玩家在速度打平时永远最后出手**（`"p" > "b"`）…不是设计决定」 | ✅ | 划掉 + 🔴 订正框：「永远」是从一格推出的全称、**当时就是假的**（`"player" < "thug_a"`）；而「不是设计决定」当时对、**今天不再对** |
| 4 | `reports/v2_the_line_that_could_not_hold_the_truth.md:138-139` | §二「12 打平而 tie-break 是 id 字典序（`"player" > "bandit_*"` → 打平即最后出手）」 | ✅ | 划掉 + 🔴 订正框；并说明**本节的选择（选①印真数字）不受影响**——它的决定性理由是「按下装备这一刻算不出敌人是谁」 |
| 5 | 同上 `:402` | §4「`_act_order` 的 tie-break 不该由 id 字典序决定 … V1 正在处理它」 | ✅ | 划掉 + 就地注明 V1 已于 `4f1c140` 处理完毕 |
| 6 | `reports/v1_the_tie_break_nobody_designed.md:197-198` | §3.3「**→ 没有任何一份既有留档因本棒过期。**」 ← **评审抓到的正是这一条** | ✅ | 划掉 + 🔴 订正框（含评审原文 + 九处过期清单 + 一般教训） |
| 7 | 同上 `:236` | §3.3 末「**本棒改动一份都不过期。**」（同一断言的第二份拷贝） | ✅ | 划掉 + 就地限定到「数值读数」口径 |
| 8 | 同上 `:13` | 结论先行②「并列由 **unit id 的拼写**决定」（**现在时**） | ✅ | **不划原文**（同段 ③ 紧接着说「我改的是这个」），只补作用域「（**本棒改前**；改后见 ③）」 |
| 9 | `godot/labs/combat_lab/STATUS.md:19-20` | 「并列由**内容 ID 的拼写**决定」（现在时） | ✅ | 补作用域「（**V1 改前**）」 |
| 10 | 同上 `:24` | 「→ **没有任何既有留档因本棒过期。**」 | ✅ | 划掉 + 🔴 订正框 |
| **11** | **`godot/labs/loot_lab/STATUS.md:32-33`** | 「按 `(有效速度降序, id 升序)` 排，玩家 14 / 两敌 12 → 13 仍先手、**12 打平即最后出手**（tie-break 是 id 字典序，`"player" > "bandit_*"`）」 | ❌ | **原文未动，交回**（见 §一.3 建议改法） |
| **12** | **`godot/labs/skeleton_lab/STATUS.md:171-172`** | 「12 与敌打平而 tie-break 是 id 字典序（`"player" > "bandit_*"` → 打平即最后出手）、11 与 12 逐位相同」 | ❌ | **原文未动，交回**（同上） |

### 1.2b 我 grep 到但判定**没有**过期的（照实列，免得下一棒重查一遍）

| 落点 | 为什么不算过期 |
|---|---|
| `combat_lab/target_rules.gd:12`「tie-break 全确定性…→ **id 字典序**」 | 说的是 `TargetRules` **自己**的 tie-break 链，与行动序无关，今天仍为真 |
| `combat_lab/battle_sim.gd:319` · `combat_lab/CONTRACT.md`（V1 那段） | V1 已写成历史口径（「旧写法把并列直接落到 `a < b`」），本身就是订正文本 |
| `reports/v1_...md:70,71,72,87,93,95,183,282,405,406` | 全部明写「（改前）」或处在「机制声明 vs 语义声明」的论证语境里，作用域已在原文 |
| `docs/design/DAMAGE_PIPELINE_V2_DESIGN.md:154` · `reviews/2026-07-15-combat-l2-review/README.md:49` | 谈的是**伤害乘区 fold 顺序**绑 status ID，另一个机制 |
| `skeleton_lab/**` 与 `loot_lab/**` 里大量「按 item id 字典序」 | 谈的是**候选表/物品目录**的确定性遍历序，另一个机制 |

### 1.3 交回：owns 外那两处的建议改法（**我没动，只给文字**）

两处是同一句话的两份拷贝。建议按本仓惯例划掉原文 + 一句订正，例如：

```
  按 `(有效速度降序, id 升序)` 排，玩家 14 / 两敌 12 → 13 仍先手、~~**12 打平即最后出手**
  （tie-break 是 id 字典序，`"player" > "bandit_*"`）~~
  —— 🔴 2026-07-30 订正（U-1，保留原文存证）：划掉那半句的**机制解释**自 V1（`4f1c140`）起为假；
  今天同速先手由 `BattleSim.ACT_ORDER_TIE_RULE`（`strictly_faster_wins_initiative`，**读 side**）决定，
  `id 升序` 降级为同侧同速的兜底。**「打平即最后出手」这个结果在本格不变**（V1 矩阵前后 0 差异）。
```

---

## 二、第 2 项：两处「规则缺席」各自的判决与改法

### 2.1 同波增援次序 —— 判决：**规则缺席成立，但是「潜伏」的，不是「正在漂移」的**

**病灶原文**（`battle_sim.gd`，改前）：

```gdscript
	var pending: Array = []
	for i in (ctx["order"] as Array).size():
		var uid: String = ctx["order"][i]
		...
			pending.append([int(u["wave"]), i, uid])
	pending.sort_custom(func(a, b):
		if a[0] != b[0]:
			return a[0] < b[0]
		return a[1] < b[1])          # ← 这一级键只以一个局部变量 `i` 的形式存在
```

**三条我核过的事实**：

1. **它一直是确定性的**：`i` 在 `ctx["order"]` 内唯一 → 比较器是**严格全序** → 与 `sort_custom` 是否稳定无关。
   （**所以这一处与 §2.2 那一处不是同一个病**，评审把它们并列在「规则缺席」下是对的，
   但它们**失效的机制不同**：这里缺的是「有没有人写下来」，那里缺的是「写下来的那句是不是真的」。）
2. **CONTRACT 只声明了主键**。`CONTRACT.md` §EncounterSetup 设计定案① 原文写「wave≥1 = 增援波次序，
   被歼灭腾位后**按序**放行」——**「按序」指的是波次序**；同波内谁先进场**全仓一个字都没有**
   （我把 SPEC / CONTRACT / 六份 ADR / COMBAT_DESIGN 都 grep 过 `wave`/`增援`/`reinforce`）。
3. **它是可观测的**：`enemy_max_onfield` 只腾出 **1** 个空位时，同波两人里进场的那一个由这一级键**单独决定**。

**但第 4 条事实是评审没有的，而它改变了严重度**（全量点数，不是抽样）：

| 项 | 实测（`data/encounters/*.json` 全 42 份逐份读） |
|---|---|
| fixture 总数 | **42** |
| 含增援（有 `wave≥1` 敌方单位）的 | **6**（`bamboo_ambush` · `curve_1v6_burst` · `curve_1v6_sustain` · `encircle_1v6` · `encircle_breakout_1v6_master` · `six_doors_pursuit_dragnet`） |
| **同一个 `wave≥1` 里有 ≥2 个敌方单位的** | **0**（每一波恰好 1 人；`curve_1v6_*` 是 wave 1/2/3/4 各一人，三份 encircle 是 wave 1/2/3 各一人） |

**→ 同波那一级键在今天的内容上一次都没被触发。** 这也是为什么矩阵前后 0 差异**不能**当成
「本改动零行为变化」的强证据 —— 那条路径本来就没被走过。**真正的证据是构造性的**（见下）。

**改法（照 V1 的形状，3 个具名常量 + 1 个公开静态函数）**：

```gdscript
+ const REINFORCE_ORDER_RULE: StringName = &"wave_first_then_author_declared_order"
+ const REINFORCE_WITHIN_WAVE_KEY: StringName = &"setup_units_declaration_index"
+ const REINFORCE_RANK_UNKNOWN: int = 1 << 30
+ static func reinforce_release_rank(ctx: Dictionary, uid: String) -> int:
+     var idx: int = (ctx["order"] as Array).find(uid)
+     return idx if idx >= 0 else REINFORCE_RANK_UNKNOWN

  var pending: Array = []
- for i in (ctx["order"] as Array).size():
-     var uid: String = ctx["order"][i]
+ for uid in ctx["order"]:
      ...
-         pending.append([int(u["wave"]), i, uid])
+         pending.append([int(u["wave"]), reinforce_release_rank(ctx, uid), uid])
```

**规则名就是语义**：波次升序是主键（小波先到），**同波内按作者在 setup `units[]` 里的声明序**放行
——写在前面的先上场。**判据取「作者声明序」而不是 uid 拼写**：`units[]` 的排列是作者写下的、
静态可见的量（对齐 COMBAT_DESIGN §2 要求排序键用静态可见量的同一条理由），unit id 的相对拼写不是。
**顺带把一件事从隐性变成显性**：既然同波序 = 声明序，那么**重排一份 fixture 的 `units[]`
是一次内容编排决策**，不是无语义的书写顺序 —— 这句话现在写在 CONTRACT 里。

**零行为变化 = 由构造保证，不靠实测**：`ctx["order"]` 内 uid 唯一 →
`(ctx["order"] as Array).find(uid)` 返回的**正是**旧写法那个枚举下标 `i`。两级键一位没动。
（**代价**：`find` 是 O(n)，故建 pending 从 O(n) 变 O(n²)。n = 该场单位数，今天最大 7。
我刻意选了这个代价：它换来的是「这一级键有一个可以被门直接调用、可以被 CONTRACT 引用的名字」。）

### 2.2 报告直方图排序 —— 判决：**「把稳定性当成了事实」成立，但那个事实有一条没人写下来的阈值**

**病灶原文**（`sim_analysis.gd`，改前）：

```gdscript
## skip_reasons 键按次数降序、同数按名升序（确定性）。
static func _sorted_by_count(counts: Dictionary) -> Array:
	var keys: Array = counts.keys()
	keys.sort()   # 先按名，稳定
	keys.sort_custom(func(a, b): return int(counts[a]) > int(counts[b]))
	return keys
```

比较器**只读次数、没有并列键** → 注释里「同数按名升序」这句话完全押在「`sort_custom` 稳定」上。

**决定性实测（探针 `_u1_probe.gd`，§五 给配方）**：把两趟法与显式全序在同一批输入上对拍。
**无随机、无抽样**——`sort_custom` 是确定性算法，同输入同输出，故这里**不需要样本数/CI**；
需要的作用域是**引擎版本与平台**：`Godot v4.6.2.stable.official.71f334935`、Windows 11 单机。

| n（全同数，最坏并列） | 两趟法 == 「同数按名升序」？ | 两趟法实际给出什么 |
|---:|:-:|---|
| 4 / 8 / 12 / **16** | **是** | 名升序 |
| **17** | **否** | **名的恰好逆序**（`r16 … r00`） |
| 18 / 20 / 24 / 32 | 否 | 名的恰好逆序 |
| 40 / 64 | 否 | **连逆序都不是**——分区留下的任意交错（`r20…r39, r00…r19`） |

另跑两组形状对照，结论同边界：**两档次数各半并列**（n=8/16 同解；17/18/20/24/32 起不同解，
且交错更乱）· **键按名逆序插入**（同上）。

**机制**：Godot 的 `SortArray` 在区间长度 ≤ `INTROSORT_THRESHOLD`(=16) 时退化成插入排序
（**碰巧稳定**），以上进 introsort（**不稳定**）。
**所以那句注释不是一句假话，是一句「只在 16 以下为真、而那个 16 从未被写下来」的话。**
它**一直是确定性的**（同输入同输出）—— 而这正是它能活下来的原因：
**确定性和「按声明的键排」是两件事，旧注释把前者当成了后者的证据。**
这与第七轮 §② 的病名同型：盲区不在代码里，**在没有人写下这句话覆盖哪个规模区间**。

**改法（1 个具名常量 + 把私有函数升为公开权威实现）**：

```gdscript
+ const REPORT_TALLY_ORDER_RULE: StringName = &"count_desc_then_name_asc"
- static func _sorted_by_count(counts: Dictionary) -> Array:
+ static func sorted_by_count(counts: Dictionary) -> Array:
      var keys: Array = counts.keys()
-     keys.sort()   # 先按名，稳定
-     keys.sort_custom(func(a, b): return int(counts[a]) > int(counts[b]))
+     keys.sort_custom(func(a, b):
+         var ca: int = int(counts[a]); var cb: int = int(counts[b])
+         if ca != cb:
+             return ca > cb              # 主键：次数降序
+         return String(a) < String(b))   # 同数：名升序（键唯一 → 严格全序，不靠稳定性）
      return keys
```

**⚠️ 零行为变化在这一处**不是**无条件的，口径必须带**（棒书第 1 条要求「做不到就停下报告」——
我判它做到了，但把账列在这里，如果你认为这不算「零行为变化」，这一处可以退回）：

| 层 | 读数 |
|---|---|
| **可达输入的全量点数** | 两个调用点键数**有界 ≤ 16**：`skip_reasons` 的键 = `ActionExecutor` 的 skip reason 词汇，**9 个定值**（`action_executor.gd:41-49`：unknown_skill/no_charges/cooldown/insufficient_qi/condition_false/no_legal_target/stance_suppressed/no_escape_route/immobilized）；`missing_reasons` 的键 = 覆盖率分析的 **3 个定值文案**（`sim_analysis.gd:857-863`，本次矩阵实测正好 3 行） |
| **既有留档的实际规模** | 扫全部 `reports/**/*.md` 的 `\| 原因 \| 次数 \|` 直方图，**最长 3 行**（`reports/raw/bestiary_duel_probe.md`） |
| **可证性** | n ≤ 16 → Godot 走插入排序 → 稳定 → 两趟法 ≡ 显式全序。**不是「实测碰巧相同」** |
| **实测** | 矩阵前后 md 逐行 diff **0 处差异**（含那张 3 行的 `missing_reasons` 表） |
| **哪里不同解** | **≥ 17 键**。今天不可达；且本函数**只影响 md 的行序，不入 json / 不入 canonical state / 不入 StateHash**（`CONTRACT.md`：「报告是人读产物、非 sim 状态」） |
| **什么会让它变成「必须停下」** | 任何一个消费方的键数可能 > 16。**今天 combat_lab 内没有**；但 §四.3 交回的那一处（skeleton_lab）**有** |

---

## 三、那道门（4 条，与 V1 同一套机制）

**钉的不是「顺序对不对」，是「顺序由谁决定」。** 分母都是**两格逐位同构、只差并列键取值**，
**必须两格一起跑**——单跑其中一格恒绿，抓不到东西。

### 3.1 同波增援次序（`test_battle_sim.gd`，2 条）

**分母**：两份逐位同构、**只差同波两人 id 拼写**的 fixture（arena `encircle`，`enemy_max_onfield=6`，
1 个 wave 0 占位 → 回合 1 收尾腾出 5 个空位 → 三个 pending 同一次 `_reinforce` 全部放行，
故 `reinforce` 事件的**发生序 = 放行次序**，可观测）：

| 格 | `units[]` 声明序（刻意把 wave 2 写在两个 wave 1 之前） | id 序 vs 声明序 | 正解 |
|---|---|---|---|
| **A** | `mmm_late`(w2) · `zzz_vanguard`(w1) · `aaa_rear`(w1) | **相反** | `[zzz_vanguard, aaa_rear, mmm_late]` |
| **B** | `mmm_late`(w2) · `aaa_vanguard`(w1) · `zzz_rear`(w1) | 一致 | `[aaa_vanguard, zzz_rear, mmm_late]` |

**B 格是那个「恒绿格」**：把同波键改成 uid 升序，B 格答案不变 → 单跑它抓不到任何东西。
第三个单位（`mmm_late`，wave 2 却声明在最前）是**主键对照**：证明波次压过声明序，
也就是本规则不是「一律按数组序」。

| # | 测试 | 钉住什么 |
|---|---|---|
| 1 | `test_reinforce_release_order_rule_is_declared_and_names_its_intent` | 规则**有名字且名字说出两级键**（`REINFORCE_ORDER_RULE == "wave_first_then_author_declared_order"`、`REINFORCE_WITHIN_WAVE_KEY == "setup_units_declaration_index"`）；`reinforce_release_rank` 读的是**声明序位**——字典序更小的 `aaa_rear` 声明在后，序位必须更大；未登记 uid → `REINFORCE_RANK_UNKNOWN` |
| 2 | `test_reinforce_release_order_is_not_decided_by_unit_id_spelling` | 两格放行次序**各等于各自的声明序**（不是各自的 id 序），且 wave 2 那个恒排最后 |

### 3.2 报告直方图排序（`test_sim_analysis.gd`，2 条）

**分母**：两格逐位同构、**只差并列键的个数**（9 / 17），分别落在 `sort_custom` 稳定与不稳定的两侧。
键一律**按名的逆序插入**（真 Dictionary 的键序 = 出现序，不保证已排好）。

| 格 | n | 旧写法在这一格 | 它单独钉住什么 |
|---|--:|---|---|
| **真实规模** | **9**（= `ActionExecutor` 的 reason 词汇量） | **同解、恒绿** | **本次改动零行为变化**（抓不到「把稳定性当事实」这个病） |
| **跨阈值** | **17** | **给出名的恰好逆序** | **唯一能抓到病的一格** |

**场景基底照实声明（不让它变成盲点）**：今天两个调用点键数有界 ≤ 16 → **17 键那一格不是可达局面**，
它钉的是**规则的全称**，不是某个场景的读数。（第七轮 §② 的教训：变异钉守的是「这道门会不会红」=
存在性；守不住「这道门看的是哪几种局面」= 全称 —— 后者只能靠**写下来**。）

| # | 测试 | 钉住什么 |
|---|---|---|
| 3 | `test_report_tally_order_rule_is_declared_and_names_its_intent` | 规则**有名字且名字说出两级键**（`REPORT_TALLY_ORDER_RULE == "count_desc_then_name_asc"`）；次数压过名；同数落名升序且**不依赖插入序** |
| 4 | `test_report_tally_order_holds_on_both_sides_of_the_sort_stability_threshold` | 9 键与 17 键**两格一起**：全同数时必须落名升序 |

### 3.3 变异钉（**分母全套**，跑在一次性 worktree 的干净树上）

| | 全套 GUT | 红的**测试**数 | 红的**断言**数 | 红在哪 |
|---|---|---:|---:|---|
| 本棒改动（对照） | **2189 / 2189 全绿** · 61 scripts · **22152 asserts** | 0 | 0 | — |
| **变异 A**：同波键退回 uid 升序（`a[1]`→`a[2]`） | 2188 / 2189 | **1** | **1 / 2** | 门 2，**只 A 格红、B 格绿** |
| **变异 B**：同波键改向（`<`→`>`，后声明的先上） | 2188 / 2189 | **1** | **2 / 2** | 门 2，**两格都红**，同波两人对调 |
| **变异 C**：波次主键被绕过（主键也读声明序） | 2188 / 2189 | **1** | **2 / 2** | 门 2，**两格都红**，`mmm_late` 跑到最前 |
| **变异 D**：`sorted_by_count` 退回两趟法（`sort()` + 只按次数 `sort_custom`） | 2188 / 2189 | **1** | **1 / 2** | 门 4，**只 17 键格红、9 键格绿** |
| **变异 E**：末级键改向（`String(a) < String(b)` → `>`） | **2187** / 2189 | **2** | **3**（门 3 的 1 + 门 4 的 2） | 门 4 **两格都红** + **门 3 也红**（`{zzz:5, aaa:5}` 给出 `[zzz, aaa]`） |

> **注意分母的形状**：A/B/C 三条变异各只红 **1 个测试**（两格在同一个 `for` 里），
> **区分它们的是红掉的断言数与红字内容**，不是测试数。
> **单跑 B 格（或单跑 9 键格）时，变异 A / 变异 D 全绿** —— 这正是「两格必须一起跑」的实证。

**变异 A 的红字原文**（门 2，只 A 格）：

> `ARRAY(["aaa_rear", "zzz_vanguard", "mmm_late"]) != ARRAY(["zzz_vanguard", "aaa_rear", "mmm_late"]).`
> `2 of 3 indexes do not match.` 增援放行次序必须由 `REINFORCE_ORDER_RULE(wave_first_then_author_declared_order)`
> 决定：波次升序为主键，同波按 `REINFORCE_WITHIN_WAVE_KEY(setup_units_declaration_index)` = 作者在
> setup `units[]` 里的声明序。本 fixture 声明序 = (`mmm_late`[wave2], `zzz_vanguard`[wave1], `aaa_rear`[wave1])，
> 故正解 = `["zzz_vanguard", "aaa_rear", "mmm_late"]`；实测 `["aaa_rear", "zzz_vanguard", "mmm_late"]`。
> 三种病因各自的读法：① 两格答案**相反**（A 格红、B 格绿）→ 同波次序被 unit id 的字典序改写了，
> 这一级键退化成排序算法/拼写的副产品——改一个内容 ID 的名字就能改谁先进场
> （combat_lab/CLAUDE.md 红线② 同型，同 V1 修掉的 `ACT_ORDER_TIE_RULE`）；
> ② 两格答案**一致但同波两人对调**了 → 同波那一级键被改向（改成「后声明的先上」），
> 那是一次**内容编排决策**（`enemy_max_onfield` 只腾一个空位时它单独决定谁进场），
> 不该由这一行悄悄发生；③ `'mmm_late'` 跑到了最前 → **波次主键被绕过**了（它 wave=2 但声明在两个 wave 1 之前）。

**变异 B 的红字**：同上文本，但**两格都出现**，且 B 格那条读数是
`["zzz_rear", "aaa_vanguard", "mmm_late"] != ["aaa_vanguard", "zzz_rear", "mmm_late"]`
—— 即**同波两人对调、wave 2 仍在最后**，落在读法 ②。
**变异 C 的红字**：两格都是 `3 of 3 indexes do not match`，实测均以 `mmm_late` 开头，落在读法 ③。

**变异 D 的红字原文**（门 4，只 17 键格）：

> `ARRAY(["r16", "r15", … , "r00"]) != ARRAY(["r00", "r01", … , "r16"]).` **16 of 17 indexes do not match.**
> 全 17 个键同数（各 7 次）时，`REPORT_TALLY_ORDER_RULE(count_desc_then_name_asc)` 要求落名升序；
> 实测 `["r16", "r15", "r14", …, "r01", "r00"]`。两种病因各自的读法：
> ① **只有 n=17 那一格红**（n=9 绿）→ 排序结果由「输入落进 `sort_custom` 的哪个内部分支」决定，
> 不由规则决定：两趟写法（`sort()` 再按次数 `sort_custom`）把「同数按名升序」押在稳定性上，
> 而 Godot 的 `sort_custom` 只在 n ≤ 16（`INTROSORT_THRESHOLD`）碰巧稳定，n = 17 起给的是名的**逆序**
> ——这就是「把稳定性当成了事实」；
> ② **两格都红且都是逆序** → 末级键被改向（`String(a) < String(b)` 改成了 `>`），
> 那是一次显式的报告口径变更（所有聚合报告的直方图行序会一起翻），不该由这一行悄悄发生。

**变异 E 的红字**：同一段文本，但**两格都出现**——9 键格给出 `["r08", …, "r00"]`（`8 of 9`）、
17 键格给出 `["r16", …, "r00"]`（`16 of 17`），**都是名的逆序** → 落在读法 ②。
**它还多红了门 3 一条**：`sorted_by_count({"zzz": 5, "aaa": 5})` 给出 `["zzz", "aaa"]`，红字 =
「同数落名升序，且**不依赖插入序**（这里 'zzz' 先插）」—— 即变异 E 连「两个键」这种最小规模都过不去，
而变异 D 在同一格上全绿。**这就是两种失效在分母上的分界：D 只在跨阈值时暴露，E 在任何规模都暴露。**

**五条变异各自说出了不同的病**（A =「退化成拼写」、B =「这是内容编排决策」、C =「主键被绕过」、
D =「把稳定性当成了事实，而它只在 16 以下为真」、E =「这是一次报告口径变更」），
不是同一句「顺序变了」。

---

## 四、矩阵前后比对，与我不同意的四条

### 4.1 矩阵前后（`--matrix --seed 1 --runs 120`，39 格 / 5040 场）

| 比对 | 实质差异数 |
|---|---|
| 基线 JSON vs 本棒 JSON（逐键递归 diff，忽略 `elapsed_ms`/`generated_at`） | **0** |
| 基线 md vs 本棒 md（逐行 diff，忽略耗时/时间戳行） | **0** |

**九断言 + 三不变量逐条同 verdict、同 measured 字符串**（由上面两个 0 差异直接保证）：

| # | verdict | measured（前后同一串） |
|---:|---|---|
| 1 | 通过 | 0.00%（0/120 胜） |
| 2 | 通过 | 49.16%（59/120 脱离） |
| 3 | 通过 | 两格各 80.83% |
| 4 | 通过 | standoff 每回合 2.09/0.66 = **3.16×** |
| 5 | 通过 | 集火 37.50% vs 默认 6.66% = **+30.84pp** |
| 6 | 通过 | 被围 2.73 vs 未围 2.09 = **1.30×** |
| 7 | 通过 | `beishui_ab` +36.66pp · `config_ab` +34.16pp |
| 8 | 通过 | 曲线 1v3 +5.00pp · 1v6 **+11.66pp** · debuff +5.83pp · buff +50.00pp |
| 9 | 实测 | 36 格中位表逐格相同 |
| ① | 通过 | **1344/1344** 抽检场 hash 一致 |
| ② | 通过 | **110283/110283** decision 带来源与 rule_fire |
| ③ | 通过 | 源码门 **19 份** .gd + 报告面 **5040/5040** |

**报数纪律**：把这 5040 场当成「本改动会不会改变某一场」的试验，**0/5040 命中**
→ rule of three 95% 上界 **3/5040 = 0.0595%**；抽检 hash 那一层 0/1344 → 上界 **0.223%**。
seed 取法 = `--seed 1`，每格逐场 `seed+i`（i = 0..119）。
**但这不是本棒零行为变化的主证据**：§2.1 的零变化是**构造性**的（同一个下标），
§2.2 的零变化是**可证 + 全量点数**的（键数 ≤ 16 → 插入排序稳定）；
而且 §2.1 那条路径在这 5040 场里**一次都没被走到过同波并列**（0/42 fixture 有同波多人）。
**矩阵在这里是「没有把别的东西碰坏」的证据，不是「这两处等价」的证据。**

**点名哪些既有留档从此过期**：**数值读数 0 份**（矩阵 0 差异，可复算）。
**机制解释 0 份** —— 本棒新增的这两条规则**此前从未被任何一份留档描述过**，
这正是它们的病（V1 那一处不同：它改掉的那条机制被六处留档写过，所以 §一 才要订正）。
唯一新增的口径是 CONTRACT 里的三段与本报告。

### 4.2 ⚠️ owns 之外的门驱动数字：**`check_docs` 因本报告落盘而红了两处，我按棒书没动**

本报告落盘 → `check_docs` 的「聚合报告」实测值 **45 → 46**，而 `README.md` **两处写死了 45**
（中英各一份同一张表）。原样读数：

```
  FAIL  [reports] README.md:229: 文档写 45，实测 46 · 依据 reports/*.md 份数
         > | 聚合报告 | 45 份（判定由 harness 自己签在报告里，见「证据在哪」） | [reports/](reports/) |
  FAIL  [reports] README.md:730: 文档写 45，实测 46 · 依据 reports/*.md 份数
         > | Aggregated reports | 45 (each harness signs its own verdict inside the report …) | [reports/](reports/) |
check_docs: 扫描 6 份文档,2 处数字不一致,0 处门集合不全
```

**`README.md` 不在本棒 owns（棒书明写「owns 外的门驱动数字不要自己同步 …… 交给我改」），故未动。**
**修法建议**（`check_docs --facts` 自己给的不腐烂写法，V-1 §六、Y-1 都提过同一条 ——
**这是同一处第三次因为一份新报告落盘而红**）：把两处的 `45` 换成下界 `40+ 份` /
commit 锚点 `截至 <hash> 为 46`，一次性止住这条每棒都要复现的腐烂。
**除这两处外，另八道门 + 六份门自测全绿**（读数见 §五「验收」）。

### 4.3 我不同意派棒人或评审的四条

**1. 我不同意「这两处比 `_act_order` 更严重」这句无条件的判决 —— 两把尺子给出相反的排序。**

评审的原文是「**后两类比 `_act_order` 更接近「规则缺席」**」，而派棒人把它重排成优先级第 1 条。
**按「规则缺席的纯度」评审是对的**：`_act_order` 的 `id 升序` 至少在 `CONTRACT.md:58` 和
`target_rules.gd:12` 有过书面痕迹；同波那一级键**只以一个循环变量 `i` 的形式存在**，一个字都没有。
**但按「今天有多少读数压在上面」它反了，而这才是决定改动风险的那把尺子**：

| | 今天可达的并列/次序 | 今天有多少读数建立在它上面 |
|---|---|---|
| `_act_order` 并列（V1 修的） | **6 处**（V1 §1） | **5 份 fixture**（`escort_chain_grab`/`_control`/`curve_1v6_*`/`encircle_1v6`）；反向会改判 **5 格矩阵读数 + 7 份留档** |
| 同波增援次序（本棒） | **0 处**（0/42 fixture 有同波多人） | **0**。改向它今天不动任何一个数（我用变异 B 验证过：只红本棒新加的门，**既有 2185 条一条不红**） |
| 报告直方图排序（本棒） | 键数 ≤ 16，**永在稳定区** | **0**（只影响 md 行序，最长的既有直方图 3 行） |

**结论**：这两处是**潜伏的**规则缺席 —— 值得修（第一个写「一波两人」的作者会撞上一条没人写下来的规则），
但**它们不是「更严重」，是「更纯粹」**。混成一句「更严重」会误导下一棒的风险判断。

**2. 我不同意棒书把「两处 `sort_custom`」都当成我 owns 内的东西 —— 一处在 skeleton_lab，而它更糟。**

`godot/labs/skeleton_lab/battle_log.gd:709-712`：

```gdscript
	# 排序键含计数与 key 本身 → 全确定性（同 report 必得同序；DirAccess/Dictionary 遍历序不可靠）。
	var keys: Array = tally.keys()
	keys.sort()
	keys.sort_custom(func(a, b): return int(tally[a]) > int(tally[b]))
```

两点比我修的那处坏：
① **注释直接断言了一句假话**——「排序键含计数与 **key 本身**」，而比较器**只读计数**，key 只出现在
被下一趟打乱的预排序里。我修的那处注释是「同数按名升序（确定性）」，是**结论**为假；
这一处是**对自身实现的描述**为假。
② **它的键是 `skill_id|reason` 的叉积**（`battle_log.gd:700`），今天内容 5 招 × 9 原因 = 45 种组合
→ **17 键这条线在那里是真的可达**，也就是说那处的「同数按名升序」**已经可能在产出名的逆序**。
（我没跑它——`skeleton_lab` 不在本棒 owns。**建议**：同样换成一趟严格全序 `(count desc, key asc)`，
并把那句注释改成真话；`TOP_REASONS` 截断发生在排序之后，故一旦跨过 16 键，
**截断出来的「前 N 条」都可能是错的那一头**。）

**3. 我同意评审判 `TargetRules` 不是缺陷，并给证据 —— 而它和另两处的差别值得写下来。**

`target_rules.gd:180-193` 的 `_ranked`：把 4 元键预先算进 `keys` 字典，比较器**逐级比完 3 级、
末级 `return ka[3] < kb[3]`**，而 `ka[3]` 就是 uid（`cands` 内唯一）→ **严格全序**，
与 `sort_custom` 稳定性无关；`target_rules.gd:12` 明写这条链、`test_target_rules.gd:75`
明写「全等距 → id 字典序」、`target_rule_registry.json:6` 也写进了内容侧文档。
**它和另两处的结构差别恰好是本棒的主题**：三处的末级键都是唯一的，
但**只有它把末级键写在了比较器里** —— 一处写在局部变量里（同波序），一处压在算法性质上（直方图）。
**「有没有并列键」和「并列键有没有出现在比较器里」是两个不同的问题**，评审的措辞
（「比较器本身没有并列键」）对后两处准确，对 `TargetRules` 不适用。

**4. 我不同意「零行为变化」在 §2.2 那处可以不带口径说 —— 所以我把它拆成了六层（§2.2 那张表）。**

棒书写「你的目标同样是**零行为变化 + 语义被声明**；若某一处做不到零行为变化，停下报告」。
§2.2 那一处**在全部可达输入上做到了、在 17 键以上做不到**。
我判它成立并继续，理由三条（**不可达** + **只影响 md 行序不入 canonical state** +
**既有留档最长 3 行**），但把账原样写在 §2.2 —— 如果你认为「有一个 n 会不同解」就该算「做不到」，
那一处应当退回，`git checkout` 之前的备份在 `scratchpad/u1_bak/sim_analysis.gd.orig`。
**我没有替你把这一格拍成「零」，我把边界画出来了。**

---

## 五、复现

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
# 矩阵前后比对（§4.1；JSON 逐键递归 diff + md 逐行 diff，两者都要看——本棒有一处只影响 md）
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- --matrix --seed 1 --runs 120 --out <abs.json>
# 只跑本棒两道门所在的脚本（注意 -gselect 必须配 -gdir，单给 -gselect 会报「没有配置目录」）
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_battle_sim.gd -gexit
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_sim_analysis.gd -gexit
```

### 一次性探针（`_u1_probe.gd`，**刻意不入库、跑完已删**；只在 worktree 里跑过）

理由同 X4 §五 / Y-1 §十一 / Z-1 §八 / Z-3 §七 / W-2 §六 / V-1 §六：它只调 GDScript 自带的
`Array.sort/sort_custom`，把它变成第八个 harness 只会多一份要维护的东西。

```gdscript
extends SceneTree
# 旧写法（两趟）vs 新写法（一趟显式全序），在同一批 {名: 次数} 上对拍。
static func old_way(counts: Dictionary) -> Array:
	var keys: Array = counts.keys()
	keys.sort()
	keys.sort_custom(func(a, b): return int(counts[a]) > int(counts[b]))
	return keys
static func new_way(counts: Dictionary) -> Array:
	var keys: Array = counts.keys()
	keys.sort_custom(func(a, b):
		var ca: int = int(counts[a]); var cb: int = int(counts[b])
		if ca != cb: return ca > cb
		return String(a) < String(b))
	return keys
func _init() -> void:
	for n in [4, 8, 12, 16, 17, 18, 20, 24, 32, 40, 64]:   # A) 全同数 = 最坏并列
		var c: Dictionary = {}
		for i in n: c["r%02d" % i] = 7
		print("n=%2d same=%s" % [n, str(old_way(c) == new_way(c))], old_way(c))
	# B) 两档次数各半并列 · C) 键按名逆序插入 · D) 真实的 9 个 skip reason —— 同法各跑一遍
	quit()
```

### 全量点数（`data/encounters/` 的波次结构，§2.1 那张表）

```python
# 42 份 fixture 逐份读；按 side==enemy 分组 wave；统计「同一 wave>=1 有 >=2 人」的份数 → 0
for p in sorted(glob.glob("godot/labs/combat_lab/data/encounters/*.json")):
    byw = collections.defaultdict(list)
    for u in json.load(open(p, encoding="utf-8"))["units"]:
        if u.get("side") == "enemy": byw[int(u.get("wave", 0))].append(u["id"])
```

### 验收（收尾实测）

**八道门全绿 + `check_docs` 红两处（§4.2，`README.md` 不在 owns）· 六份门自测全绿（312 条）· GUT 2189 / 2189 / 61 scripts / 22152 asserts**
（= 基线 2185 + 本棒 4 条门；asserts 22140 → 22152。**在一次性 worktree 的干净树上与主树各量一次，两处同值**）。
