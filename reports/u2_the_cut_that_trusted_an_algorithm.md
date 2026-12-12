<!-- 本文件的数字全部是当前代码树的真实产物（量测命令的原样读数）；正文为手写。 -->

> # 结论先行（六句）
>
> **① 今天不会截错，而且不是「碰巧」——是可证的。**
> 归因小结的键数在今天**有一个结构上界 15**（全 34 份 loadout 逐份点数，见 §1.4），
> 而 `sort_custom` 在 **n ≤ 16** 上退化成插入排序（稳定）→ 旧的两趟写法与「次数降序 + key 升序」
> **在全部可达输入上逐位同解**。实测 **4680 场**真实战报（42 份 fixture × 60 seed + 9 个 enc × 4 build × 60 seed）：
> **键数上界 6**、**n ≥ 17 命中 0**（rule of three 95% 上界 **3/4680 = 0.0641%**）、**前 3 条差异 0**。
> **所以我走的是棒书的方向 ④：不改行为。**
>
> **② 但「不会错」和「不脆」是两件事，而这一处比棒书说的更接近边缘。**
> 上界 15 与阈值 16 之间**只剩 1 格余量**；而「并列正好跨在截断线上」这个前提**今天已经很常见**
> ——**429/2160 = 19.86%** 的真实战报第 3 名与第 4 名同数（PASS B）。
> 也就是说：**今天每五份战报就有一份，玩家看见的第 3 条原因完全由末级键决定**，
> 而在改前那个末级键**根本不在比较器里**（它靠 n ≤ 16 时插入排序碰巧稳定）。
>
> **③ 那句注释是假的，这一条评审与 U-1 都对，而且比他们说的更糙。**
> 原文写「排序键含计数与 **key 本身** → 全确定性」——比较器里只有计数。
> **确定性它确实有**（同输入同输出），假的是**「按声明的键排」**那半句；两者被那句注释混成了一句。
>
> **④ 我不同意「45 个键」这个数，它把这件事高估了一个数量级——而真实分布我量到了。**
> 45 = `5 招 × 9 原因` 的**叉积上限**，不是任何一份 report 能达到的数：
> 一份 report 的键只来自**玩家单位自己那几个槽**（今天 42/42 份 fixture 恰好 1 个玩家单位、槽数 ≤ 4），
> 且每个槽**可达的 reason 只有 1–4 个**（`no_charges` 要 `charges_per_battle` 非 null、
> `condition_false` 要槽上有 `conditions`、`stance_suppressed` 是 T2 预留——今天玩家侧全为空）。
> **实测键数直方图最大 6，全部 34 份 loadout 的结构上界最大 15。**
>
> **⑤ 我也不同意「17 键这条线在这里真的可达」这句现在时的判决——它是「一步之遥」，不是「已经到了」。**
> 但**一步真的很短**，我把三条路径点名写在 §1.5：给任一 4 槽 build 的两个槽各加一个可达 reason
> （`charges_per_battle` / `conditions`）· 给某套 build 加第 5 个槽（+3~4）·
> **或者往任何一份 fixture 里加第二个玩家单位**（今天 42/42 恰好 1 个；加一个 4 槽同伴 = 上界直接 27）。
>
> **⑥ 门钉的是「末级键在比较器里」，两格分母，三条变异各说不同的病。**
> 对照 **2190/2190 · 61 scripts · 22165 asserts**；变异 A（退回两趟法）**只 17 键格红**、
> 变异 B（末级键整个拿掉）**只 6 键格红 + 既有平手门红**、变异 C（末级键改向）**两格全红 + 既有平手门红**。
> **B 的 17 键格这一次碰巧绿了** —— 这正是「两格必须一起跑」的实证，我照实记在 §4.3。
>
> **⚠️ 一条要你动手的**：本报告落盘让 `check_docs` **红两处** —— `README.md:229`（中）与 `:730`（英）
> 把「聚合报告」写死成 `46`，实测 `47`。**`README.md` 不在本棒 owns，按棒书没动**（§4.4 有原样读数）。
> **另八道门 + 六份门自测全绿。**

# U-2 留档：那条截断线信任了一个排序算法（2026-07-30）

## 〇、产出条件

| 项 | 值 |
|---|---|
| 基线 HEAD | `9c886a1`（**GUT 实测 2189 / 61 scripts / 22152 asserts**，与棒书一致，在一次性 worktree 的干净树上独立复现；九道门全绿，含 `check_docs`） |
| 引擎 | Godot v4.6.2.stable.official.71f334935 · Windows 11 单机 |
| 并行棒 | **无**。全程 `git status` 只出现本棒的 5 个文件 |
| 本棒改动 | **5 个文件**：`skeleton_lab/battle_log.gd`（`_reasons` 的排序换成一趟严格全序 + 那句假注释换成真话）· `tests/unit/test_battle_log.gd`（+1 条门、两格分母；顺手订正既有那条门的变异钉说明）· `skeleton_lab/STATUS.md`（U-1 交回的订正 #12）· `loot_lab/STATUS.md`（U-1 交回的订正 #11）· 本报告 |
| 量测工具 | 两支**一次性 SceneTree 探针**（`_u2_probe.gd` / `_u2_probe2.gd`，**刻意不入库、跑完已删**，照 U-1 §五 / X4 §五 / Y-1 §十一 / Z-1 §八 / W-2 §六 先例；配方见 §六）+ 一次性 Python 全量点数（loadout 槽结构 / fixture 玩家单位数）。**全部跑在一次性 worktree** `scratchpad/u2_mutwt`（`git worktree add --detach HEAD`，**已确认基线复现 2189/2189**） |
| 备份 | `scratchpad/u2_bak/`（**文件拷贝，不用 `git checkout`**：`battle_log.gd.orig` · `test_battle_log.gd.orig` · `skeleton_STATUS.md.orig` · `loot_STATUS.md.orig`） |

**读数纪律**：本文所有分布性读数写成「某 build + 某遭遇集合 + 某 seed 段下的」，
0 命中一律给 rule of three 95% 上界，不写「不可能」。
`sort_custom` 的对拍**无随机、无抽样**（确定性算法，同输入同输出），需要的作用域是**引擎版本与平台**。

---

## 一、A：今天真的会截错吗

### 1.1 先把 U-1 那条阈值重量一遍 —— **它对，但边界有一处是错的，而且错在它没扫到的地方**

U-1 的读数是「**n ≤ 16 同解 / 17 起是名的恰好逆序 / n ≥ 40 起任意交错**」，
它的样本是 `n ∈ {4, 8, 12, 16, 17, 18, 20, 24, 32, 40, 64}` —— **32 与 40 之间是空的**。
我把 **n = 1..64 逐个扫**（两种插入序：键按名升序插入 / 按名降序插入，全同数 = 最坏并列）：

| 区间 | 两趟法 vs「次数降序 + 名升序」 | 两趟法实际给出什么 |
|---|:-:|---|
| **n ≤ 16** | **同解** | 名升序 |
| **n = 17 … 32** | 否 | **名的恰好逆序** |
| **n ≥ 33**（实扫到 64） | 否 | **连逆序都不是**——分区留下的任意交错 |

**→ 「任意交错」的边界是 33，不是 40。** 两种插入序读数完全相同。
机制吻合：`SortArray::sort_range` 在长度 ≤ `INTROSORT_THRESHOLD`(=16) 时整段走 `final_insertion_sort`
（**碰巧稳定**）；超过则先 `introsort_loop` 分区（不稳定），
而 `introsort_loop` 的循环条件是 `last - first > 16`，故 **n = 33 = 2×16+1** 正是「第一次真的分成两段」的规模
——16 < n ≤ 32 时只切一刀、两段各自仍走插入排序，结果恰好是整体逆序；n ≥ 33 起两段内部还要再切，逆序结构就散了。
**以我的读数为准（逐 n 扫描 vs 稀疏抽样）**，U-1 那句「40 起」是**样本的产物、不是边界**。

### 1.2 真实战报的键数分布（**这一条推翻「45 个键」**）

两遍全量扫描，**seed 取法一律 `1..60` 逐场**（确定性，非随机抽样）：

| | PASS A：42 份 fixture 原样 | PASS B：**skeleton 真实装配路径** |
|---|---|---|
| 口径 | `EncounterSetup.from_json_string` → `BattleSim.resolve(setup, s)` | `SkeletonGameState.new_game(1)` → `SkeletonMain.world_battle_setup(enc, state, item_defs)` → `SkeletonMain.battle_context(setup, s)`（**全 lab 唯一 resolve 入口**，不自己拼 setup） |
| 规模 | 42 fixture × seed 1..60 = **2520 场** | 9 个 `enc.*` × 4 套 `BUILD_CHOICES` × seed 1..60 = **2160 场** |
| 非空归因小结 | 1740 | 1663 |
| **键数 n 直方图** | `0:780 1:383 2:722 3:418 4:46 5:169 6:2` | `0:497 1:43 2:312 3:582 4:65 5:597 6:64` |
| **键数上界** | **6** | **6** |
| **n ≥ 17** | **0** | **0** |
| **两种写法前 3 条有差异** | **0** | **0** |
| 有任意并列 | 436 | 964 |
| **第 3 名与第 4 名同数（并列跨在截断线上）** | 59（2.34%） | **429（19.86%）** |
| 单份 report 内 distinct `skill_id` 上界 | 4 | 4 |
| 单份 report 内 distinct `reason` 上界 | 4 | 4 |
| 单份 report 内**玩家单位数**上界 | **1** | **1** |

**合计 4680 场，`n ≥ 17` 命中 0 → rule of three 95% 上界 3/4680 = 0.0641%。**
**同一批 4680 场里，两种写法的完整排序结果与前 3 条截断结果逐份逐位相同（差异 0/4680）。**

> **PASS B 的一处口径要写下来**：为了让四套 build 都跑到，我在 `new_game(1)` 之后直接写
> `state["player"]["loadout_id"] = build`，**没有走 `SkeletonGameState.set_loadout`**
> （那里有 G1 的秘籍解锁闸，第 0 天只能选起手那套）。`set_loadout` 成功时写的正是同一个字段
> （`WorldDelta{target_path: "player.loadout_id", op: "set"}` → `Reducer.apply`），
> 故两者产出的 state 在这一维上逐位相同。**装配之后的每一步都是真实入口**（棒书那条「工具自己拼输入就会分叉」的纪律）。

**「45」这个数是怎么来的、错在哪**：`5 招 × 9 原因` 是 `skill_id | reason` 的**叉积上限**。
一份 report 的键**不来自内容库里所有的招**，只来自**这一场里玩家单位自己那几个槽**（外加 `skill_id` 为空的
撤离/破阻/普攻行），而且每个槽**可达的 reason 远不到 9 个**。见下一节。

### 1.3 那份键数最多的真实战报 —— **它恰好就是最危险的形状**

PASS B 的 `maxn=6` 那份（`enc.qinghe.escort_chain_grab` · `npc.qinghe.chen_yu.breakout_focus` · seed 1）：

| key | 次数 |
|---|--:|
| `\|no_escape_route` | 9 |
| `skill.palm.hantan_zhang\|no_legal_target` | 5 |
| `skill.blade.pofeng_dao\|no_legal_target` | 5 |
| `skill.blade.pudao_kan\|no_legal_target` | 5 |
| `\|no_legal_target` | 5 |
| `skill.palm.hantan_zhang\|cooldown` | 2 |

**四条并列（各 5 次）正跨在 `TOP_REASONS=3` 的截断线上** → 玩家看见的第 2、第 3 条
**完全由末级键决定**（四选二）。今天它由 key 升序定死（`pofeng_dao` / `pudao_kan`），
**而那是因为 n=6 落在插入排序那一侧**，不是因为比较器里写了这条规则。
**这份 report 就是本棒那道门第 ① 格的形状来源**（照抄它的 9 / 5×4 / 2 结构）。

### 1.4 结构上界：**15**（全量点数，不是抽样）

一份 report 的键数 ≤ Σ(每个玩家单位的每个槽的**可达 reason 数**) + 3（`skill_id` 为空的撤离/破阻行：
`no_escape_route` / `immobilized` / `no_legal_target`）。逐槽可达 reason 判据（读 `action_executor.gd:229-269`）：

- `no_legal_target`：**恒可达**（+1）
- `cooldown`：招的 `cooldown > 0` 才可达
- `insufficient_qi`：招的 `qi_cost > 0` 才可达
- `no_charges`：招的 `charges_per_battle` **非 null** 才可达（缺省 = null = 不限）
- `condition_false`：**槽上有 `conditions`** 才可达
- `unknown_skill`：内容合法时不可达（`check_content` R2 管引用存在）
- `stance_suppressed`：**T2 预留，今天全仓零发射点**

按这条判据把 `data/loadouts/` **全 34 份**逐份点数：

| loadout | 上界 | | loadout | 上界 |
|---|--:|---|---|--:|
| `chen_yu.control` / `.debuff` / `.legend` / `.master` | **15** | | `chen_yu` | 13 |
| `chen_yu.breakout` / `.breakout_focus` | 12 | | `chen_yu.chain` | 10 |
| 另 9 份 2 槽的 | 9 | | `chen_yu.lifesteal` / `.oneshot` / `.thunder` | 6 |

**全 34 份的最大值 = 15**（`chen_yu.control` = 玩家四套 build 里最厚的那套）。
**42/42 份 fixture 恰好 1 个玩家单位**（逐份点数），故今天**一份 report 的键数上界 = 15 ≤ 16**
→ **两种写法在今天的全部可达输入上可证同解**，不只是实测同解。

### 1.5 那么它离出事有多远：**一步，而且三条路都很短**

**余量只有 1 格**（15 → 16 才只是「仍然稳定」的最后一格，17 才越界）。三条把它推过去的路径，
每一条都是**一次普通的内容/玩法改动**，没有任何一条需要动排序代码：

| 路径 | 一次改动带来的增量 | 越界吗 |
|---|---|---|
| 给 `control`/`debuff`/`legend`/`master` 里**两个**槽各加一个可达 reason（给招加 `charges_per_battle`，或给槽加 `conditions`） | 15 → 17 | **是** |
| 给某套 4 槽 build 加**第 5 个槽** | 15 → 18~19 | **是** |
| **往任何一份 fixture 里加第二个玩家单位**（护送/同伴；今天 42/42 恰好 1 个） | 15 → 最多 27 | **是** |

**而并列跨截断线那个前提已经不需要等**（PASS B 实测 19.86%）。
**即：不是「有没有并列」的问题——并列天天有；是「越过 16 键的那一天，那些并列由谁裁决」。**

### 1.6 结论：**今天不会截错**，但可构造的合法 report 会

我按棒书 A.2 的要求做了构造对照。形状 = 「一条 9 次 + 一条 5 次 + 其余各 2 次」
（**并列跨在第 3/4 名之间**，与 §1.3 那份真实战报同型），键取「两招 × 9 个 skip reason」：

| n | 两趟法（改前）的前 3 条 | 严格全序（改后）的前 3 条 | 相同？ |
|--:|---|---|:-:|
| 6 / 10 / 15 / **16** | `x\|insufficient_qi` · `x\|cooldown` · `basic_attack\|condition_false`(n≥15 时) | 同左 | **是** |
| **17** | `x\|insufficient_qi` · `x\|cooldown` · **`x\|unknown_skill`** | `x\|insufficient_qi` · `x\|cooldown` · **`basic_attack\|condition_false`** | **否** |
| 18 | 同 17 | 同 17 | 否 |

**渲染成玩家看得见的字**：第 3 行从「**普攻 ×2 次未放：条件不满足**」变成「**血刀 ×2 次未放：招式不存在**」
—— 不是行序换了，是**换了一条原因**。

**另一组更直接的对照**：把 §1.3 那份**真实** tally 原样补到 17 个键（只往并列档里加键、不动前两名），
两趟法给出的前 3 是 `[|no_escape_route, |no_legal_target, <补进来的那个键>]`，
而规则要求的是 `[|no_escape_route, pofeng_dao|no_legal_target, pudao_kan|no_legal_target]`
—— **连第 2 条都换了人**。

**所以 A 的答案是**：
**① 今天不会截错**（4680 场 0 命中，且有 15 ≤ 16 的可证上界）；
**② 存在合法形状使截断出错，构造与对照如上**；
**③ U-1 的阈值在「17 起」这一半是对的，「40 起交错」那一半应订正为「33 起」。**

---

## 二、B：我改了什么，为什么是方向 ④

**走的是棒书的方向 ④（不改行为）**，理由就是 §1.4 那条可证上界：
「今天会截错」我证不出来，能证的是**反面**（n ≤ 15 < 17 → 两种写法逐位同解）。
按棒书「**这也是合格答案，而且更该是默认**」，我不给行为改动找理由。

**但方向 ④ 的两件事我都做了，而且第二件必须动代码**：

### 2.1 那句假注释死了

```gdscript
- # 排序键含计数与 key 本身 → 全确定性（同 report 必得同序；DirAccess/Dictionary 遍历序不可靠）。
```

它假在哪：**比较器里只有计数**，`key 本身`只出现在被下一趟打乱的预排序 `keys.sort()` 里。
**「全确定性」这半句是真的**（同输入同输出），**「排序键含 key 本身」这半句是假的** ——
那句注释把两件事混成了一句，于是**确定性成了「按声明的键排」的假证据**。
新注释把三件事分开写：两级键各是什么 · 为什么与稳定性无关 · **`TOP_REASONS` 截断在排序之后，
所以这不是内部细节**（含 §1.1 的阈值读数与本报告路径）。

### 2.2 末级键搬进比较器（**照 `TargetRules` 的形状**）

```gdscript
  var keys: Array = tally.keys()
- keys.sort()
- keys.sort_custom(func(a, b): return int(tally[a]) > int(tally[b]))
+ keys.sort_custom(func(a, b):
+     var ca: int = int(tally[a])
+     var cb: int = int(tally[b])
+     if ca != cb:
+         return ca > cb                  # 主键：次数降序
+     return String(a) < String(b))       # 末级键：key 升序（唯一 → 严格全序）
```

判据取 U-1 §4.3-3 那条：**`TargetRules` 健康正是因为它把末级键写在比较器里**
（`target_rules.gd:180-193` 的 `_ranked`，末级 `return ka[3] < kb[3]`，`ka[3]` = uid）。
`tally` 的 key 在 dict 内唯一 → 新比较器是**严格全序** → 与 `sort_custom` 是否稳定无关。
**行为**：在 n ≤ 16 上与旧写法**可证同解**（插入排序稳定），4680 场实测差异 0；
n ≥ 17 上不同解，**而那正是要修的东西**。

### 2.3 我**没有**做的两件，以及为什么

| 没做 | 为什么 |
|---|---|
| **没加具名规则常量**（U-1 在 `sim_analysis` 加了 `REPORT_TALLY_ORDER_RULE`） | 那是给 `SkeletonBattleLog` **加公共面**，按硬约束 #5 要同步 `skeleton_lab/CONTRACT.md`——**CONTRACT.md 不在本棒 owns**。而门不需要它：本棒的门是**行为门**（经 `render_lines` 这个既有公共入口断言玩家看见的三行），钉的是性质不是拼写。**若你要那个常量，改动落点是 `battle_log.gd` + `CONTRACT.md` 两处，交给你**。 |
| **没动 `TOP_REASONS` / 没动 `_decisions_skips` 的逐行渲染** | 棒书 owns 之外的行为、且与本病无关。 |
| **没加中文文案** | 本棒零新文案 → `all_display_text()` 一字未动，缺字门不受影响（新注释里的中文在**注释**里，缺字门刻意不扫 `.gd` 源码，见 CONTRACT §中文文案的落点）。 |

---

## 三、C：U-1 交回的两处订正，都改好了

按本仓惯例 `~~划掉~~` + 说明何时被什么改掉，**原文全部保留存证**，文字基本照 U-1 §一.3 给的模板。

| # | 文件:行 | 处置 |
|--:|---|---|
| **11** | `godot/labs/loot_lab/STATUS.md:32-33` | 划掉「**12 打平即最后出手**（tie-break 是 id 字典序，`"player" > "bandit_*"`）」+ 🔴 订正框：该**机制解释**自 V1（`4f1c140`）起为假，今天由 `BattleSim.ACT_ORDER_TIE_RULE`（`strictly_faster_wins_initiative`，**判据是 side**）决定，`id 升序` 降级为**同侧同速**的兜底末级键；**「打平即最后出手」这个结果在本格不变**（V1 矩阵前后 0 差异） |
| **12** | `godot/labs/skeleton_lab/STATUS.md:171-172` | 同一句话的第二份拷贝，同法处置；**另加一句**：本条「已知问题」的结论**完全不受影响**——它的决定性理由是「按下装备那一刻算不出敌人是谁」，与 tie-break 由什么决定无关 |

**我核过订正文字指向的源码**（不是照抄 U-1）：`battle_sim.gd:365` `ACT_ORDER_TIE_RULE = &"strictly_faster_wins_initiative"`、
`:368` `ACT_ORDER_SIDE_RANK = {"enemy": 0, "player": 1}`、`:379-400` `_act_order` 三级键
（有效速度降序 → `act_order_side_rank` → `a < b`）。**「`id 升序` 只是同侧同速的兜底」是源码里的字面事实。**

---

## 四、那道门 + 变异钉

### 4.1 门：`test_reason_summary_truncation_holds_on_both_sides_of_the_sort_stability_threshold`

**钉的不是「顺序对不对」，是「截出来的那三条由谁决定」。**
经 `SkeletonBattleLog.render_lines` 这个既有公共入口断言**玩家看见的三行文本**，
golden 是**独立推导**的（测试里另写了一遍口径：Array 上的插入排序 `_expected_top`，不调实现、不抄输出）。

**分母（两格逐位同构、只差键的个数，分别落在 `sort_custom` 稳定 / 不稳定的两侧；两格必须一起跑）**：

| 格 | n | 形状 | 旧的两趟写法在这一格 | 它单独钉住什么 |
|---|--:|---|---|---|
| **① 真实规模** | **6** | 照抄 §1.3 那份**实测到的**真实 tally（9 / 5×4 / 2，四路并列跨在截断线上） | **同解、恒绿** | **本次改动在真实规模上零行为变化**（抓不到「把稳定性当事实」这个病） |
| **② 跨阈值** | **17** | 两招 × 9 个 skip reason = 18 键去掉一个；9 / 5 / 2×15 | **第 3 条截成了另一个原因** | **唯一能抓到那个病的一格** |

**场景基底照实声明（第七轮 §② 的教训：变异钉守存在性，守不住全称，后者只能写下来）**：
**17 键那一格今天不是可达局面**（§1.4 的上界 15）。它钉的是**规则的全称**。
这句话连同「跨过去只需要一次内容改动」的三条路径**写在测试的文档注释里**，不只在本报告里。

### 4.2 变异钉（**分母全套**，跑在一次性 worktree 的干净树上）

| | 全套 GUT | 红的**测试**数 | 红的**断言**数 | 红在哪 |
|---|---|---:|---:|---|
| **对照**（本棒改动） | **2190 / 2190 全绿** · 61 scripts · **22165 asserts** | 0 | 0 | — |
| **变异 A**：`_reasons` 退回两趟法（`keys.sort()` + 只按次数的 `sort_custom`） | 2189 / 2190 | **1** | **1 / 22165** | 新门，**只 ② 17 键格红、① 6 键格绿** |
| **变异 B**：末级键**整个拿掉**（只留 `return ca > cb`，且不预排） | 2188 / 2190 | **2** | **2 / 22165** | 新门**只 ① 6 键格红**（② 这一次碰巧绿）+ **既有** `test_reason_summary_breaks_ties_by_key_not_by_insertion_order` 红 |
| **变异 C**：末级键**改向**（`String(a) < String(b)` → `>`） | 2188 / 2190 | **2** | **3 / 22165** | 新门**两格都红** + 既有平手门红 |

> **注意分母的形状**：A/B/C 各只红 1–2 个**测试**（两格在同一个测试函数里），
> **区分它们的是红掉的断言数与红字内容**，不是测试数。
> **⚠️ 照实记一条对我自己不利的**：**变异 B 在 ② 17 键格上碰巧绿了** ——
> 拿掉末级键之后 introsort 在这一格给出的第 3 名恰好等于 golden。
> **这正是「两格必须一起跑」的实证**：单跑 ② 抓不到 B，单跑 ① 抓不到 A。
> 一个变异能靠运气通过其中一格，**说明「这道门会不会红」这种存在性证据必须按格给，不能汇总成一句「它红了」**。

### 4.3 红字原文（变异 A，门 ②，17 键格；主树 UTF-8 原文）

> `ARRAY(["血刀 ×9 次未放：内力不足", "血刀 ×5 次未放：冷却中", "血刀 ×2 次未放：招式不存在"]) != `
> `ARRAY(["血刀 ×9 次未放：内力不足", "血刀 ×5 次未放：冷却中", "普攻 ×2 次未放：条件不满足"]).`
> **`1 of 3 indexes do not match.`**
> **归因小结把最该看的那条原因截掉了。**（n=17 键）
> 正解（次数降序，同数按 `招|原因` 升序，取前 TOP_REASONS=3 条）：
> `["血刀 ×9 次未放：内力不足", "血刀 ×5 次未放：冷却中", "普攻 ×2 次未放：条件不满足"]`
> 实测：
> `["血刀 ×9 次未放：内力不足", "血刀 ×5 次未放：冷却中", "血刀 ×2 次未放：招式不存在"]`
> `TOP_REASONS` 截断发生在排序**之后** → 排序里哪一条并列排前面，直接决定玩家在战报里看见的是哪三条
> 「可调整原因」（SPEC 体验验收：「每场败仗战报能自动指出 1-3 个可调整原因」）。**截错 = 那 1-3 条就是错的三条。**
> 两种病因各自的读法：
> ① **只有 n=17 那一格红**（n=6 绿）→ 顺序由「输入落进 `sort_custom` 的哪个内部分支」决定、不由规则决定：
> 两趟写法（`keys.sort()` 再只按次数 `sort_custom`）把「同数按 key 升序」押在稳定性上，
> 而 Godot 的 `sort_custom` 只在 n ≤ 16（`INTROSORT_THRESHOLD`）碰巧稳定 —— 这就是「把稳定性当成了事实」，
> **它的代价不是行序好看，是并列组里被展示的那一条换了人**；
> ② **两格都红** → 末级键被改向或整个拿掉了（`String(a) < String(b)`）。那是一次显式的战报口径变更
> （所有战报的归因小结会一起换人），不该由这一行悄悄发生。

**变异 B 的红字**：同一段文本落在 **① 6 键格**（`2 of 3 indexes do not match`，
实测 `["血刀 ×9 次未放：无合法目标", "血刀 ×5 次未放：冷却中", "普攻 ×5 次未放：无合法目标"]`
vs 正解 `[…, "普攻 ×5 次未放：冷却中", "普攻 ×5 次未放：内力不足"]`）→ 落在读法 ②；
外加既有平手门的 `2 of 2 indexes do not match`（并列两条落回插入序）。
**变异 C 的红字**：①② 两格 + 既有平手门**全红**，且两格实测都是「并列组里挑了 key 更大的那一头」→ 落在读法 ②。

### 4.4 ⚠️ owns 之外的门驱动数字：`check_docs` 因本报告落盘红两处

`reports/*.md` 份数 **46 → 47**，而 `README.md` **两处写死了 46**（中英各一份同一张表）。原样读数：

```
  FAIL  [reports] README.md:229: 文档写 46，实测 47 · 依据 reports/*.md 份数
  FAIL  [reports] README.md:730: 文档写 46，实测 47 · 依据 reports/*.md 份数
check_docs: 扫描 6 份文档,2 处数字不一致,0 处门集合不全
```

**`README.md` 不在本棒 owns（棒书明写「owns 外的门驱动数字不要自己同步 …… 交给我改」），故未动。**
**这是同一处第四次因为一份新报告落盘而红**（Y-1 · V-1 · U-1 各记过一次）。
**修法建议（`check_docs --facts` 自己给的不腐烂写法）**：把两处的 `46` 换成下界 `40+ 份`
或 commit 锚点 `截至 <hash> 为 47`。**这条腐烂每一棒都要复现一次，止住它比同步一个数值得。**

---

## 五、我不同意棒书或 U-1 的四条

**1. 我不同意「45 个键 → 那条线在这里真的可达」这句现在时的判决 —— 它把量级估高了，而真实分布我量到了。**

45 是叉积上限；一份 report 的键只来自**这一场玩家单位的那几个槽**，且每槽可达 reason 只有 1–4 个。
**实测键数上界 6（4680 场）· 结构上界 15（全 34 份 loadout 逐份点数）。**
棒书写「45 远超 16 → 那条线在这里真的可达」——**这一步推理里丢了一个作用域**：
45 是**内容库**这个集合上的上限，16 要比的是**单份 report** 这个集合上的键数。
**这与本会已记过五次的那个形状同型**（下游给出带作用域的结论、上游转述时丢掉作用域），
只不过这一次丢作用域的是**推理的一步**，不是一次转述。

**2. 但我也不同意把它降级成「不会发生的 bug」——余量只有 1 格，而并列已经天天跨在截断线上。**

`15 / 16` 的余量 = 1；`429/2160 = 19.86%` 的真实战报第 3 名与第 4 名同数。
**「今天不会错」与「离错很远」是两句不同的话，这一处只成立第一句。**
所以我认为**方向 ④ 是对的，但它的理由不是「这件事被高估了」，而是「今天有一个可证的上界」**
——上界是内容的性质，不是代码的性质，**它会因为一次内容改动而失效，且失效时没有任何一环会表态**（除了本棒这道门）。

**3. 我不同意 U-1 那句「n ≥ 40 起是任意交错」——边界是 33，那句话是稀疏抽样的产物。**

U-1 的样本跳过了 33–39。逐 n 扫描（1..64、两种插入序）给出 `n = 17..32 恰好逆序 / n ≥ 33 交错`，
且这个 33 = 2×16+1 与 `introsort_loop` 的循环条件对得上。
**这不是挑错**：U-1 那张表用于它自己的结论（「17 起不同解」）时完全够用，
**它只是不该被下一棒当成边界表引用** —— 而棒书正是这么引用的。

**4. 我同意棒书说「这不是内部细节」，并且给了它一个比棒书更硬的形式。**

棒书的理由是「玩家看得见」。我把它量成了一个数：**19.86% 的真实战报里，第 3 条显示什么完全由末级键决定**
（第 3 名与第 4 名同数）。**也就是说，这条末级键今天已经在为五分之一的战报做决定了**——
只不过今天它做对了，而它做对的原因写在 Godot 的 `INTROSORT_THRESHOLD` 里，不写在我们的代码里。
**改前那句注释的真正危害不是它假，是它让人以为这条规则已经有人守。**

---

## 六、复现

```powershell
# 九道门（check_docs 会红两处，见 §4.4）
python tools/check_gd.py ; python tools/check_rng.py ; python tools/check_lab_boundary.py
python tools/check_content.py ; python tools/check_project.py ; python tools/check_docs.py
python tools/check_status_freshness.py
godot --headless --path godot --import --quit
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit
# 六份门自测
python -m unittest tools.tests.test_check_content tools.tests.test_check_docs `
  tools.tests.test_check_lab_boundary tools.tests.test_check_status_freshness `
  tools.tests.test_drift_partners tools.tests.test_hooks
# 只跑本棒那道门所在的脚本（-gselect 必须配 -gdir）
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_battle_log.gd -gexit
```

### 一次性探针（`_u2_probe.gd` / `_u2_probe2.gd`，**刻意不入库、跑完已删**；只在 worktree 里跑过）

理由同 U-1 §五 / X4 §五 / Y-1 §十一：它们只调 GDScript 自带的 `Array.sort/sort_custom`
与两个既有入口（`BattleSim.resolve` / `SkeletonMain.world_battle_setup`+`battle_context`），
把它变成第八个 harness 只会多一份要维护的东西。

```gdscript
extends SceneTree
# ① 阈值：逐 n 扫 1..64（两种插入序、全同数 = 最坏并列），比对两趟法 vs 一趟严格全序，
#    并判断两趟法的结果是不是「恰好逆序」。
# ② PASS A：DirAccess 遍历 res://labs/combat_lab/data/encounters/ 全 42 份 →
#    EncounterSetup.from_json_string → BattleSim.resolve(setup, s)，s = 1..60。
# ③ PASS B：SkeletonGameState.new_game(1) → 改 player.loadout_id → SkeletonMain.world_battle_setup
#    → SkeletonMain.battle_context(setup, s)（唯一 resolve 入口），9 个 enc × 4 build × s = 1..60。
# ④ 每份 report 用与 battle_log._reasons 逐字相同的循环算 tally（只玩家侧 decision 的 skipped 行），
#    记 n 直方图 / n≥17 命中 / 前3 差异 / 任意并列 / 第3名==第4名。
static func old_way(t: Dictionary) -> Array:
	var keys: Array = t.keys()
	keys.sort()
	keys.sort_custom(func(a, b): return int(t[a]) > int(t[b]))
	return keys
static func new_way(t: Dictionary) -> Array:
	var keys: Array = t.keys()
	keys.sort_custom(func(a, b):
		var ca: int = int(t[a]); var cb: int = int(t[b])
		if ca != cb: return ca > cb
		return String(a) < String(b))
	return keys
```

### 全量点数（Python，§1.4 / §1.2 那两张表）

```python
# ① 每份 loadout 的键数上界：Σ(每槽可达 reason) + 3
#    每槽 = 1(no_legal_target) + (cooldown>0) + (qi_cost>0) + (charges_per_battle is not None) + (conditions 非空)
# ② 每份 encounter 的 side=="player" 单位数（→ 42/42 恰好 1）
```

### 变异钉（`scratchpad/u2_mutate.py`，只在 worktree 里跑）

三次「改一行 → 跑全套 GUT → 还原」，锚点是 `_reasons` 里那七行比较器。
**用文件备份还原，不用 `git checkout`**（`scratchpad/u2_bak/battle_log.gd.fixed`）。

### 验收（收尾实测）

**八道门全绿 + `check_docs` 红两处（§4.4，`README.md` 不在 owns）· 六份门自测全绿 ·
GUT 2190 / 2190 / 61 scripts / 22165 asserts**（= 基线 2189 + 本棒 1 条门；asserts 22152 → 22165。
**在一次性 worktree 的干净树上与主树各量一次，两处同值**）。
