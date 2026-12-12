<!-- 本文件的数字全部是当前代码树的真实产物（量测命令的原样读数）；正文为手写。 -->

> # 结论先行（六句）
>
> **① 第二个正样本挂在断臂罗汉身上，不是雷部护法身上 —— 而这个选择是被一条静态事实逼出来的。**
> `encounter.qinghe.stone_arhat` 的敌方单位（石佛崖·断臂罗汉，`def 52`）挂上新的
> `status.qinghe.shishen`「石身（罩门畏雷）」（`resists: {thunder: -8000}` → 因子 18000 → **×1.8 增伤**）。
> **它是防御侧的**（敌人抗/畏**玩家打出来的**属性，= Q-4 那条链的量纲），
> 与 R-1 给雷部护法的进攻侧（敌人**打**雷，撞玩家的抗性）**不是同一件事，全文分开写**。
>
> **② 「谁该挂」这个问题今天只有一个合法答案，因为玩家手上只有一种属性。**
> 全量静态枚举 18 份 `data/skills/*.json`：**只有 `skill.blade.benlei_dao` 一条声明了非 `neutral` 的 `element`**，
> 而它只出现在 `npc.qinghe.chen_yu.oneshot`（`BUILD_CHOICES` 里唯一打得出雷的那套）。
> 于是一条敌方 `resists` 想被玩家利用，**键就只能是 `thunder`**；而 `def 52` 的断臂罗汉是
> `resists` 这条乘区唯一还能翻盘的载体（`def` 在 S5 raw 尺度减，resist 在 S6 乘 —— 防越高，乘区收益越大）。
>
> **③ 四个配对 CI 全部不跨 0 且符号相反**（Δ = 失血(`chen_yu.oneshot`) − 失血(起手 `chen_yu`)，
> n=400 × 两个互不重叠窗口 `1..400`/`1001..1400`，配对，走运行时全路径）：
> **石佛崖·断臂罗汉 −10.60 [−14.54, −6.65] / −8.49 [−12.32, −4.66]**（带雷更好；力竭率 **8.00%/7.50% vs 37.50%/36.00%**）；
> **破庙·雷部护法 +46.03 [+41.52, +50.54] / +35.62 [+30.77, +40.47]**（带雷更糟）。
>
> **④ 「它没让别人变糟」不是一句好听话，是 28/30 个 cell 逐位相同。**
> 同一批 seed、同一条运行时全路径，把这条词条摘掉再跑一遍：**30 个测量 cell 里 28 个前后逐位相同**，
> 只有「oneshot 打石佛崖」那两个动了（113.20 → 75.69 / 112.98 → 76.51）。
> 机制上本该如此（`resists` 按 `element` 查表，不打雷的 build 查到 0），**但它是量出来的，不是推出来的**。
>
> **⑤ 我不同意棒书的两处，其中一处我照实拒绝了它点名的那个做法。**
> 棒书说那道门「今天就在 `test_encounter_setup.gd`」—— **不在**，它在 `test_world_screen.gd`（W1 持有）
> 与 `test_world_encounter.gd`（两份都不在我 owns），我一个字没改，靠内容让它从 1 个正样本变 2 个（§五.1）。
> 而「给雷部护法挂一条」我**核过并拒绝**：那只会让一个玩家本来就不该带雷的格更糟，
> **四个 CI 照样全绿而玩家的最优解一步不动** —— 那正是本会一直在抓的那种样本（§二.2）。
>
> **⑥ 本棒最该被带走的一句不是上面那四个 CI，是这一句：
> `chen_yu.control` 在 11 个世界遭遇里赢了 10 个，而它赢的方式与 `resists` 这条乘区无关。**
> 全量点数（11 个 `enc.*` × 4 套 build × n=200）：control 的期望失血是
> `0.00 / 0.37 / 0.49 / 0.56 / 3.27 / 5.06 / 5.12 / 6.09 / 6.57 / 54.75`，唯一输的是 boss 那格（119.98）。
> 它靠 `leiyin_quan` 的 95% 群体眩晕把「挨了几下」压到接近 0，
> 而本仓几乎每一个内容旋钮都建立在「会挨打」上。
> **于是今天没有任何一条 `resists` 能改变「完全解锁的玩家」的最优 build** —— 本棒兑现的是
> 「解锁了雷音拳谱、还没解锁腐骨掌谱」那段窗口里的选择，**这条限制写在正文里，不藏在脚注里**（§二.4）。

# W-2 留档：玩家手上只有一种属性，于是第二个罩门只能挂在它够得着的地方（2026-07-31）

## 〇、产出条件

| 项 | 值 |
|---|---|
| 基线 HEAD | `8efdff1`（**开工时工作树干净，我独立复核过**；⚠️ **收尾时不干净 —— 并行棒 W1 在途，见 §5.3**） |
| 引擎 | Godot 4.6.2-stable (official) |
| 本棒改动 | **1 个新内容文件**（`combat_lab/data/statuses/shishen.json`）· **1 个既有内容文件改 1 行**（`combat_lab/data/encounters/stone_arhat.json` 的敌方 `character.statuses`）· `docs/ids_and_tags.md` 登记 1 行 · `godot/tests/unit/test_encounter_setup.gd`（**+1 条窄回归测试**）· `godot/tests/unit/test_status_def.gd`（**一个计数常量 22→23，判据一个字没改**，见 §5.2）· 两份 STATUS.md · 本报告 |
| **没碰的** | `tools/**`（**一个字节没动**，机械复核见 §5.4）· `combat_lab` 的**任何 `.gd` 源码** · `world_tile_lab/data/**`（**一个字节没动**）· `skeleton_lab/**` · `loot_lab/**` · `README.md` · `combat_lab/CONTRACT.md` · 任何 tile / 触发器 / `encounter_tables` / speed 数 |
| 新增门/台账 | **零跨 fixture 台账 / registry / 通用门 · 零新测试文件**（61 scripts 不变）。唯一新增的 1 条是随内容提交的窄回归 |
| 量测工具 | ① 入库 harness `skeleton_lab/sim/loop_sim_runner.gd`（`--loopsim`）② 一次性 SceneTree 探针 `godot/tests/unit/_w2_probe.gd`（**刻意不入库、跑完已删**，照 R-1 §六 / P-1 §九 / S-2 §九 先例；配方见 §六） |
| 失血口径 | `120 − max(final_hp, 0)`（不含 overkill），同 R-1 / P-1 / S-2 / Z-3 / W-2(旧) / Y-1，故与那几份表可逐行对比 |
| 变异钉分母 | **主树原地变异 + 跑 `-gselect` + 备份回滚**（备份在系统临时目录 `…\scratchpad\w2_bak\`，**不在仓库内**） |
| 未做 | **未 commit、未 push** |

### 0.1 尺子自证（先证尺子，再报读数）

用本棒的探针、同一条运行时全路径、同两个窗口（n=400），复算 **R-1 §4.2/§4.4 与 P-1 §结论② 已发表的
八个配对 CI**，以及 **S-2/P-1 的出城第一步**：

| 读数 | 已发表 | 本棒复算 | 判 |
|---|---|---|---|
| R-1 废镖局 Δ(步龟软甲 − 玄武重甲) w1 / w2 | +31.69 [+29.16, +34.22] / +31.23 [+28.83, +33.64] | **逐字相同** | ✅ |
| R-1 破庙 Δ 同上 w1 / w2 | −64.66 [−69.47, −59.86] / −59.37 [−64.14, −54.61] | **逐字相同** | ✅ |
| P-1 乱葬岗 Δ(反震战袍 − 玄武重甲) w1 / w2 | +33.51 [+31.53, +35.50] / +36.36 [+34.42, +38.30] | **逐字相同** | ✅ |
| **P-1 石佛崖 Δ 同上 w1 / w2**（**本棒改的正是这一格**） | −11.93 [−14.07, −9.78] / −10.20 [−12.28, −8.12] | **逐字相同** | ✅ |
| 出城第一步无条件力竭风险（n=400 两窗口） | 6.25% / 4.00% | **6.25% / 4.00%** | ✅ |
| R-1 §4.4 破庙零装备绝对读数 | 40.64 · 7.25% / 48.30 · 12.50% | **逐位相同** | ✅ |

> ⚠️ **「3.25% / 5.25%」是 Z-3 的陈旧值**（S-2 改 `bamboo_ambush` 之后就过期了，P-1 §5.1 已抓过一次）。
> 本报告不引用它，也请下一棒别引。

**本报告与 R-1 / P-1 / S-2 / Z-3 是同一把尺子量的。**

---

## 一、先量再决定：我在决定挂谁之前，先把「今天到底有几个选择」数了一遍

### 1.1 玩家侧的 `element` 只有一档，而它绑死在一套单槽 build 上

**全量静态枚举 `combat_lab/data/skills/*.json`（18 份，一份不落）**：
声明了非 `neutral` 的 `element` 的**只有 1 条** —— `skill.blade.benlei_dao`（奔雷刀，`thunder`）。

它出现在两份 loadout 里：`npc.qinghe.chen_yu.thunder`（**不在 `SkeletonGameState.BUILD_CHOICES` 里，玩家选不到**）
与 `npc.qinghe.chen_yu.oneshot`（在，`BUILD_UNLOCK_SKILL` 要 `skill.fist.leiyin_quan` = 雷音拳谱）。

> **推论（也是「谁该挂」这个问题的全部答案）**：一条**敌方**的 `resists` 只有在
> **有人拿对应属性打它**时才不是一句空话。今天玩家能打出的非 `neutral` 属性只有 `thunder` 一种，
> 故这条 `resists` 的键**只能是 `thunder`** —— 别的五个 token（cold/yang/poison/blood/neutral）
> 要么在攻击方零活样本，要么（`neutral`）是另一件事（§二.3）。
>
> ⚠️ **别把这条与 R-1 §2.4 并称**：R-1 说的是「**敌方 kit 全是 neutral** → 玩家**防御**侧零活样本」（R-1 已兑现）；
> 本条说的是「**玩家 kit 只有一条 thunder** → 敌方**防御**侧只有一个可用的键」。
> **两件事不同量纲，也不是同一个方向。**

### 1.2 全量点数：11 个挂上世界的遭遇 × 4 套 build

口径：**n=200 · seed 1..200 · 零装备 · 满血入场 · 走运行时全路径**
（`new_game(s)` →（`learn` 秘籍 →）`set_loadout` → `world_battle_setup` → `battle_context` → `advance_after_battle`），
失血 = `120 − max(final_hp, 0)`。**11 个遭遇 = `data/encounter_triggers/` 全部，不是抽查。**

| 遭遇 | `chen_yu`（起手） | `chen_yu.control` | `chen_yu.oneshot` | `chen_yu.breakout_focus` |
|---|---:|---:|---:|---:|
| `temple_scavenger` | 3.54 · 0.00% | **0.00 · 0.00%** | 42.25 · 1.50% | 78.43 · 0.00% |
| `grave_robbers` | 79.03 · 22.50% | **0.37 · 0.00%** | 94.59 · 24.50% | 117.65 · 90.50% |
| `temple_thunder_guard` | 41.95 · 9.00% | **0.37 · 0.00%** | 84.64 · 24.00% | 111.30 · 63.00% |
| `escort_loot_split` | 46.34 · 13.00% | **0.49 · 0.00%** | 93.50 · 35.00% | 102.22 · 49.50% |
| `escort_ironclad` | 69.86 · 26.00% | **0.56 · 0.00%** | 80.47 · 22.00% | 86.09 · 3.00% |
| `escort_chain_grab` | 66.94 · 22.50% | **3.27 · 0.00%** | 93.47 · 38.00% | 87.63 · 2.50% |
| `bamboo_ambush` | 63.81 · 9.50% | **5.06 · 0.00%** | 83.41 · 25.00% | 80.45 · 0.00% |
| `escort_looter` | 88.88 · 28.50% | **5.12 · 0.00%** | 95.31 · 23.00% | 28.88 · 0.00% |
| `stone_arhat`（改前） | 85.66 · 40.00% | **6.57 · 1.00%** | 113.81 · 74.50% | 120.00 · 100.00% |
| `blackwind_patrol` | 120.00 · 100.00% | **54.75 · 26.50%** | 119.82 · 98.50% | 120.00 · 100.00% |
| `jingang_trial`（boss） | 108.38 · 61.50% | 119.98 · 99.50% | **58.17 · 1.50%** | 120.00 · 100.00% |

**这张表是本棒全部判断的地基，它说了三件事：**

1. **`control` 赢 10/11，`oneshot` 赢 1/11（boss），另外两套一格都不赢。** 今天「换一套 build」
   实际上是一个二选一，而且它已经被 `jingang_bufang` 的 `control_toughness` 一个字段决定完了。
2. **`oneshot` 在 10 个非 boss 格里全是最差或次差的**（`stone_arhat` 113.81 是它自己的最差格）。
3. **`control` 的领先幅度在非 boss 格是 35～88 点**，而它赢的方式是
   `leiyin_quan`（`apply_status status.stun · chance 9500 · duration 2 · cd 2` · AoE `adjacent_all`）
   把「玩家挨了几下」压到接近 0。**`resists` 是「每一下多重」的乘区，它碰不到「挨了几下」。**

> **报数纪律**：这张表是**条件层**（已经打起来之后），**不是任何无条件风险**；
> 本棒**没有报任何 policy 层的数**（出行触发率 × 空步）。第 0 天的玩家只有 `chen_yu` 可选
> （另外三套各吊在一本秘籍后面），故这张表的另外三列描述的是**已经刷过一阵的玩家**。

---

## 二、于是「挂谁、挂什么、为什么」

### 2.1 挂了什么

```json
{
	"id": "status.qinghe.shishen",
	"display_name": "石身（罩门畏雷）",
	"tags": ["shield"],
	"resists": {"thunder": -8000},
	"max_stacks": 1, "stack_rule": "refresh_duration", "stack_scaling": "none"
}
```
挂在 `encounter.qinghe.stone_arhat` 的敌方单位 `arhat`（断臂罗汉）身上，`duration: -1`（永久），
**同 `boss_jingang` / `thug_warded` 的既定路**（`units[].character.statuses`，不是技能施加）。

**零新 tag**（`shield` 复用）· **零新 skill** · **零新 loadout** · **零新遭遇** · **零新 tile / 触发器**。

### 2.2 为什么不是雷部护法 —— 这一条我核过并拒绝了

棒书点名「不是给雷部护法随便挂一条」，我先按最直觉的做法核了一遍：
给它挂既有的 `status.thunder_ward`（避雷罡气，`resists.thunder = +3000`）。**理由看起来很足**：
雷部护法用奔雷刀，一个练雷的人不会避雷，这在设定上说不通。

**但它做不出玩法**，而这一句有 §1.2 那张表撑着：
`oneshot` 打雷部护法今天是 **84.64 · 力竭 24.00%**，起手 build 是 **41.95 · 9.00%**，control 是 **0.37**。
**玩家本来就不该带雷去那一格。** 给它加 30% 抗雷 = 让一个已经错的选择更错。

> 它**会**让判据 ② 全绿（oneshot 的失血往上走，配对 CI 稳稳不跨 0），
> 而**玩家的最优解一步都不会动**。**那正是「为了让门绿而造样本」的教科书形状**，
> 也正是 R-1 §七-1 自己预言过的那件事（「这个条件可以被一个纯粹的抗性标签满足，
> 而不产生任何有趣的决策」）。**我拒绝做它。**

### 2.3 为什么不是 `resists.neutral`（那条唯一能碰到 control 的键）—— 我量过它，是悬崖不是斜坡

`BattleSim._eff_resist_field` 在**普攻**与 `element` 缺省时都查 `"neutral"`，
`element_registry.json` 也把 `neutral` 登记成闭集成员 —— 故 `resists: {"neutral": N}` 是**合法内容**，
而且它是全仓**唯一**能碰到 `control` 的旋钮（control 四槽全 `neutral`）。

我真的把它挂上去量了（断臂罗汉，**n=200 · seed 1..200 · 零装备**）：

| `resists.neutral` | `chen_yu` | `chen_yu.control` | `chen_yu.oneshot` | `breakout_focus` |
|---:|---:|---:|---:|---:|
| 不挂 | 85.66 · 40.00% | **6.57 · 1.00%** | 113.81 · 74.50% | 120.00 · 100% |
| +2000 | 110.24 · 78.50% | **33.78 · 7.00%** | 113.81 · 74.50% | 120.00 · 100% |
| +3000 | 117.01 · 91.50% | **61.28 · 21.50%** | 113.81 · 74.50% | 120.00 · 100% |
| +4500 | 119.95 · 99.50% | 108.67 · 73.00% | **113.81 · 74.50%** | 120.00 · 100% |
| +6000 | 120.00 · 100% | 120.00 · 100% | **113.81 · 74.50%** | 120.00 · 100% |

**两条读数，一条比一条重要：**

- **`oneshot` 那一列五行逐位相同（113.81 · 74.50%）** —— 这是 `resists` 按 `element` 查表这件事的
  一个干净的实证：`neutral` 那条键对打雷的人一个字都不做。
- **它不是一条斜坡，是一道悬崖**：control 从 6.57 一路到 120.00 只用了 6000 点，
  而**在它塌掉之前 control 一直赢，塌掉之后所有人都输**。中间没有「两套 build 各有胜负」的区间。
  拿它当旋钮 = 把一个今天可打的格改成「除了 control 谁都必死，然后 control 也必死」。

**故本棒没有采用它，并把它连同这张表记进了 combat_lab STATUS 的「下次建议」**
（要用它请先找一个 `defense` 小的载体，并且先把 stun 的账算清楚）。

### 2.4 为什么是断臂罗汉，以及它到底给玩家买到了什么（**限定写在正文里**）

**选它的三条理由，按分量排序：**

1. **它是 `resists` 这条乘区唯一还能翻盘的载体。** `def 52` 是全仓最高；管线里 `defense` 在 **S5 raw 尺度**
   上做减法、`resists` 在 **S6** 做乘法 —— **防越高，raw 越薄，乘区的绝对收益就越大**。
   同一条 −8000 挂在一个 `def 5` 的盗尸贼身上几乎什么都不做，挂在它身上把 oneshot 从最差格拉成可打。
2. **它在设定上是一尊石像**（石佛崖·断臂罗汉，`speed 6` / `evasion 2` / `hp 130`），
   **而本作已经立过「越硬的东西越怕雷」这条规则** —— `金刚不坏（罩门畏雷）` 写在 boss 身上，
   玩家在破庙的世界屏上逐字读得到（Q-4 那一行）。**第二条罩门是把一次 boss 特权变成一条可认的规律**，
   不是发明一组新标签。
3. **它对不打雷的人按构造零影响**（§三实测 28/30 cell 逐位相同），
   于是 P-1 在**同一格**上做的四个 CI、R-1 的四个 CI、出城第一步、Q-1 的六条 policy **全部不动**。

**玩家用哪套 build 能利用它，以及这句话的边界（照实写，不藏）：**

- **能利用它的是 `npc.qinghe.chen_yu.oneshot`（奔雷破罡）**，解锁条件 = 参悟**雷音拳谱**
  （`item.manual.leiyin_quan_pu`，`loot.qinghe.temple_relic` 权重 5/50；**而 `enc.qinghe.stone_arhat` 打赢
  自己就掉这张表** —— `BATTLE_SPOILS` 里写着，故这一格是「用得上它的地方」也是「拿得到它的地方」）。
- **它相对谁更好**：相对**起手 build** `chen_yu`（§三那四个 CI）。
  力竭率 **8.00% / 7.50% vs 37.50% / 36.00%** —— 这不是一个统计学上的小差，是「死不死」那一档的差。
- ⚠️ **它相对 `chen_yu.control` 仍然更差**（75.69 vs 6.09）。
  **故这条内容制造的决策，精确地活在「已参悟雷音拳谱、尚未参悟腐骨掌谱」那段窗口里**
  （两本秘籍同一张掉表，权重 5 与 4，故这段窗口是常见的、不是刀锋上的）。
  **对完全解锁的玩家，最优解仍然是 control，而这不是本条内容能改的** —— 原因见 §1.2 第 3 点与 §七-1。
  **我把这条限制写在结论里，而不是让四个 CI 假装它不存在。**

### 2.5 为什么是 −8000 而不是 −10000（**手工首拍，provisional**）

| `resists.thunder` | `oneshot` 打石佛崖（n=200 · seed 1..200 · 零装备） | 判 |
|---:|---|---|
| 不挂 | 113.81 · 74.50% | 起手 build 85.66 更好 → **没有决策** |
| −5000 | 84.62 · 23.50% | 与起手 build 的 85.66 **几乎打平** → 方向说不清 |
| **−8000** | **75.03 · 9.00%** | **采用** |
| −10000 | 59.17 · 4.50% | 与 boss 同值；且力竭率 4.5% = 这一格对带雷的人**近乎免费** |

**采用 −8000 的理由是一条设计判断，不是一个读数**：
**boss 的罩门必须是全仓最锋利的一条**，否则「为了打 boss 去刷一个地点、换一套 build」那一刻
就不是最锋利的一刻。断臂罗汉是路上的一个硬骨头，不是终点。
**这个数没有跑过 `--lootsim`、没有跨装备扫描、没有 policy 层复核**，已记进 STATUS。

---

## 三、判据 ② 的实测：四个配对 CI + 一个「它没动别人」的全量对照

### 3.1 口径

走**运行时全路径**：`SkeletonGameState.new_game(s)` →（`LtLootLedger.grant/learn → Reducer`）→
`set_loadout` → `SkeletonMain.world_battle_setup` → `battle_context`（全 lab 唯一的 `BattleSim.resolve` 调用点）
→ `advance_after_battle`（hp 落盘）→ `SkeletonGameState.player_hp`。
**每场景 n = 400 × 两个互不重叠窗口**（`1..400` / `1001..1400`，= R-1 / P-1 / S-2 / Z-3 用的那两个，可逐行对比），
`new_game(s)` 的 `s` 逐场不同（它同时播 `next_seed`）→ **互不相同的战斗掷骰，不是一颗骰子用 400 次**。
**配对**：两套 build 跑同一批 seed，逐场相减。**零装备**（本棒的自变量是 build，不是装备）。

### 3.2 表一：判据 ② 要的那四个 CI

Δ = 失血(`chen_yu.oneshot`) − 失血(起手 `chen_yu`)，**负 = 带雷更好**。

| 场景 | 窗口 | 配对 Δ | 配对 95% CI | 同 / 带雷更好 / 起手更好 | 判 |
|---|---|---:|---|---|---|
| **石佛崖·断臂罗汉**（挂了石身） | `1..400` | **−10.60** | **[−14.54, −6.65]** | 24 / **248** / 128 | **带雷更好** |
| **石佛崖·断臂罗汉**（挂了石身） | `1001..1400` | **−8.49** | **[−12.32, −4.66]** | 25 / **234** / 141 | **带雷更好** |
| 破庙·雷部护法 | `1..400` | **+46.03** | **[+41.52, +50.54]** | 10 / 62 / **328** | **起手更好** |
| 破庙·雷部护法 | `1001..1400` | **+35.62** | **[+30.77, +40.47]** | 21 / 98 / **281** | **起手更好** |

**四个 CI 全部严格不含 0，且两场景符号相反。**

### 3.3 表二：绝对读数（n=400/窗口）

| 场景 · build | `1..400` | `1001..1400` |
|---|---|---|
| 石佛崖 · 起手 `chen_yu` | 86.29 · 37.50% | 85.00 · 36.00% |
| **石佛崖 · `oneshot`（挂石身后）** | **75.69 · 8.00%** | **76.51 · 7.50%** |
| 石佛崖 · `oneshot`（挂之前） | 113.20 · 74.75% | 112.98 · 72.50% |
| 石佛崖 · `control` | 6.09 · 0.75% | 7.63 · 0.75% |
| 石佛崖 · `breakout_focus` | 120.00 · 100.00% | 120.00 · 100.00% |
| 破庙·雷部护法 · 起手 `chen_yu` | 40.64 · 7.25% | 48.30 · 12.50% |
| 破庙·雷部护法 · `oneshot` | 86.67 · 26.75% | 83.92 · 20.75% |

> **读法**：带着雷去石佛崖，力竭率从 **37.50% 压到 8.00%**；带着雷走破庙那条路，它从 **7.25% 抬到 26.75%**。
> **同一套 build、同一个玩家，两格之间是相反方向的四倍与四倍。**

### 3.4 表三：**它没有动别人 —— 30 个 cell 里 28 个逐位相同**

同一批 seed、同一条路径，把 `status.qinghe.shishen` 从模板里摘掉再跑一遍全部 15 个测量格 × 2 窗口：

| 前后关系 | cell 数 | 是哪些 |
|---|---:|---|
| **逐位相同**（终局 hp 向量一个数都没变） | **28** | 石佛崖 × {起手 / control / breakout_focus / 反震战袍 / 玄武重甲} · 破庙 × {起手 / oneshot / 步龟软甲 / 玄武重甲} · 废镖局 × {步龟软甲 / 玄武重甲} · 乱葬岗 × {反震战袍 / 玄武重甲} · 出城第一步 —— 各 2 窗口 |
| **有差异** | **2** | `oneshot` 打石佛崖：113.20 → **75.69**（Δ −37.51 [−39.80, −35.22]）· 112.98 → **76.51**（Δ −36.47 [−38.61, −34.32]） |

**这一条是本棒对「不许让既有读数悄悄过期」给出的最强回答**：不是「我觉得它不该影响别人」，
是**同 seed 配对、逐场相减、差值恒为 0**。它同时解释了 §0.1 那六行为什么能逐字复现。

---

## 四、复量了哪些既有读数（棒书点名的五组，一组不落）

| 读数 | 出处 | 本棒实测 | 判 |
|---|---|---|---|
| 出城第一步无条件力竭风险 n=400 两窗口 | S-2 / P-1：**6.25% / 4.00%** | **6.25% / 4.00%** | ✅ 逐位相同 |
| 出城第一步 n=2000 | S-2 / P-1：4.95% / 5.10% | **未复量**（本棒没碰任何 tile / 触发器 / `encounter_tables`，且 n=400 那两个窗口逐位相同；照实标注） | ⚪ 未量 |
| ⚠️ 「3.25% / 5.25%」 | **Z-3 旧值，S-2 之后已过期** | 本报告不引用 | ⚠️ **陈旧事实** |
| R-1 四个 CI（步龟软甲 − 玄武重甲） | R-1 §4.2 | **+31.69 / +31.23 / −64.66 / −59.37**，四个 CI 区间逐字相同 | ✅ |
| P-1 四个 CI（反震战袍 − 玄武重甲） | P-1 §结论② | **+33.51 / +36.36 / −11.93 / −10.20**，四个 CI 区间逐字相同 | ✅ **（本棒改的正是石佛崖那一格）** |
| Q-1 印钞机上界 **1.16×** | Q-1 §二 | **六条 policy 全部逐位复现**（见下表）→ 上界仍是 `greedy_near` 的 **1.16×** | ✅ |
| `INITIATIVE_FLIP_LEDGER`（5 条） | `test_encounter_setup` | **一条没变**，见 §5.2 | ✅ |
| `SPEED_STATUS_CATALOG`（3 条） | 同上 | **一条没变** | ✅ |

**Q-1 那一栏的分母写全**（`--loopsim --seeds 1..200:7 --days 60 --policy <名>`，29 条 run seed，**六条全跑**）：

| policy | 总天数 | 60 天末行囊均值 | 件/天 | 毛获取 搜刮/战利品 | 与 Q-1 §二发表值 |
|---|---:|---:|---:|---|---|
| `greedy_near` | 1712 | 74.24 | **1.258** | 2282 / 306 | **逐位相同** |
| `observable_greedy` | 1740 | 83.90 | 1.398 | 2320 / 274 | **逐位相同** |
| `oracle_rollout` | 1753 | 43.66 | 0.722 | 1122 / 395 | **逐位相同** |
| `hoard` | 1140 | 58.28 | 1.482 | 1506 / 184 | **逐位相同** |
| `boss_rush` | 1322 | 27.31 | 0.599 | 957 / 126 | **逐位相同** |
| `exploit_zero` | 474 | 13.93 | 0.852 | 362 / 42 | **逐位相同** |

> **为什么必须真跑而不能按构造论证**：`loop_sim_runner` 的 `BOSS_BUILD` 常量**就是**
> `npc.qinghe.chen_yu.oneshot`，若干条 policy 在解锁之后会真的改练它 —— 那意味着
> **agent 有可能带着雷去打石佛崖**，本条内容就会改到 Q-1 的读数。**实测说没有。**

---

## 五、门与测试

### 5.1 出口判据：那道门从 1 个正样本变成 2 个 —— 而它不在棒书说的那个文件里

**棒书写「它今天就在 `test_encounter_setup.gd`（你 owns 内）」。⚠️ 实测：不在。**
逐份 grep 过 `godot/tests/unit/`，那道门有两条腿，**两条都不在我 owns**：

| 门 | 在哪 | 改前 | 改后 |
|---|---|---|---|
| `test_q4_every_encounter_reports_exactly_the_perks_its_own_template_carries` | **`test_world_screen.gd`**（W1 持有） | 13 个 `enc.*` 全跑 · **1** 带 / 12 不带 | 13 个全跑 · **2** 带 / **11** 不带 |
| `test_the_enemy_perks_are_exactly_the_ones_the_template_hangs_on_that_side` | **`test_world_encounter.gd`**（不在任何一方 owns 名单上） | 13 份 · **1** 份挂着 | 13 份 · **2** 份挂着 |
| `test_reading_the_wrong_side_would_be_visible`（取错侧的对照组） | 同上 | 两侧不同的模板：`["enc.qinghe.jingang_trial"]` | `["enc.qinghe.jingang_trial", "enc.qinghe.stone_arhat"]` |

**两份文件我一个字节都没改**（`git status --porcelain` 里 `test_world_encounter.gd` 未出现；
`test_world_screen.gd` 的改动是 W1 的，见 §5.3）。**出口判据是纯粹由内容达成的。**
原样 `gut.p` 读数：

```
[Q4] 遭遇门：13 个 `enc.*` 全跑 · 2 个敌方带抗性词条 / 11 个不带
[Q4] 敌方词条门覆盖 13 份装配好的遭遇 · 其中 2 份敌方真挂着词条
[Q4] 两侧词条不同的模板：["enc.qinghe.jingang_trial", "enc.qinghe.stone_arhat"]
```

**那道门的形状对不对（棒书要我判、要我报告、不许改）：**

- ✅ **计数那一面是对的**：`_encounter_resist_rows(enc_id, …)` 收的是 `enc_id` 而不是「boss」，
  门跑满全部触发器，**新内容自动被纳进来**，一行判据都不用改。这一点 Q-4 做对了。
- 🔴 **但产品那一面只有一条路**：世界屏那一行走 `SkeletonMain._boss_exposure_rows`，
  它取的是 `offer["enc_id"]` = **`SkeletonGameState.BOSS_ENC` 一个值**，再加一道 `here` 闸。
  于是 **`enc.qinghe.stone_arhat` 的这条罩门，玩家在世界屏上一个字都读不到**。
  **门有 2 个正样本，屏仍然只渲染 1 条。** 这不是门写错了，是**产品今天只暴露一条路**，
  而那道门（正确地）测的是那个函数、不是那一行。
  **我没有改任何判据，也没有碰 skeleton 一个字节** —— 照棒书的话，报告在这里。
  > 顺带说清楚它今天**不是完全不可见**：`SkeletonBattleView` 会把 `damage_breakdown` 的
  > `resist` 段渲染成飘字「抗性+N」（`SkeletonBattleLog.STAGE_TEXT["resist"] = "抗性"`），
  > 故玩家在**战斗里**看得见这条罩门起了作用，只是**战斗前**在世界屏上看不见。
  > 「战前就知道」与「打了才知道」是两件事，别混。

### 5.2 随内容提交的那一条窄回归 + 一处计数常量

**新增 1 条，在 `test_encounter_setup.gd`（我 owns 内）**：
`test_w2_the_new_flaw_points_the_same_way_the_damage_does` —— **差值形式，分母写全套**：

| 那一半 | 判据 | 分母 |
|---|---|---|
| **前提①** | 原始 JSON 里**敌方**那一侧真的挂着 `status.qinghe.shishen` | 那份模板全文 |
| **前提②** | 它的 `resists.thunder` **是负的**（独立路径：`BattleAssembler.load_libs()`，不读上面那份 raw） | — |
| **前提③** | 两个自变量各自成立：`oneshot` **有**一槽 `element: thunder`、起手 build **一槽都没有** | 两份 loadout 的全部槽位 |
| **正样本** | 同一颗 seed 下，挂着它时玩家**第一次打到断臂罗汉那一下**必须扣得**严格更多** | **20 颗 seed**（`1..89` 与 `1001..1089` 两段各 10 颗），**20/20 全部可用** |
| **负样本** | 起手 build（全槽 `neutral`）打同一场，挂与不挂的**打法指纹逐位相同** | 同 20 颗 seed |

**取「第一下」是刻意的**：它在两侧之间除 resist 那一段外逐位同源（同 seed、同决策、同命中掷骰；
`crit_chance_bp == 10000` 按端点约定**不掷骰**），之后两侧状态已经岔开，再比就不是同一个自变量了。
原样读数：`挂着 843 vs 摘掉 466（差 +377）` —— 比值 1.81，与 ×1.8 一致（**门不断言这个比值**，
断言倍数 = 把 `fold_factor_bp` 抄一遍，改一次夹取两边一起动、永远不红）。

> **⚠️ 一条实测撞出来的事，值得记下来**：我最初拿 `final_state_hash` 当负样本的判据，**它恒红** ——
> 那条 status 本身进 canonical state（`units[arhat].statuses`），故挂与不挂的终态 hash
> **必然不同**。**那是形状差异，不是行为差异。** 指纹因此**刻意排除 statuses 那一层**，
> 只留 result / turns / 每单位终局 hp 与 hp_lost / 全部 `damage` 事件的 (actor, target, hp_loss) 序列。

**另有一处既有断言随内容同步（照实点名，它不在我 owns 名单上）**：
`test_status_def.test_seed_content_loads` 的 `count` **22 → 23**（外加红字里补一句这条新 status 是什么）。
**新增一个 `data/statuses/*.json` 必然改这个数，而它既不在 W1 的持有清单里、也不是 `tools/`。
判据一个字没改，只有分母。** 同族先例：R-1 改过 `test_encounter_setup.test_seed_content_loads`（42→44）。

**`INITIATIVE_FLIP_LEDGER` 与 `SPEED_STATUS_CATALOG` 一条没变，而这是按谓词算出来的，不是运气**：
两张表的作用域都定义在「`stat_mods` 含 `speed` 的 StatusDef」上，而
**`status.qinghe.shishen` 根本没有 `stat_mods`** → 按构造不入表。**本棒一个 speed 数都没碰。**

### 5.3 收尾时工作树不干净（并行棒 W1 在途），而全量 GUT **最终是绿的**

**收尾实测：GUT 全量 `2257 / 2257 passing / 0 failing / 61 scripts / 23235 asserts`（exit 0）。**
基线是 **2250 / 61 scripts**（Q-4 收尾值，我开工时复核过）→ **+7**，其中 **本棒 +1**
（§5.2 那条窄回归），**其余 +6 是并行棒 W1 的**。**测试文件数仍是 61**。

`git status --porcelain` 收尾实测（本棒的 6 个条目已标出）：

```
 M docs/ids_and_tags.md                                   ← 本棒
 M godot/labs/combat_lab/STATUS.md                        ← 本棒
 M godot/labs/combat_lab/data/encounters/stone_arhat.json ← 本棒
 M godot/labs/skeleton_lab/CONTRACT.md                    ← W1
 M godot/labs/skeleton_lab/STATUS.md                      ← W1
 M godot/labs/skeleton_lab/battle_log.gd                  ← W1
 M godot/labs/skeleton_lab/screens/world_screen.gd        ← W1
 M godot/labs/skeleton_lab/sim/loop_sim_runner.gd         ← W1
 M godot/labs/world_tile_lab/STATUS.md                    ← 本棒
 M godot/tests/unit/test_encounter_setup.gd               ← 本棒
 M godot/tests/unit/test_skeleton_main.gd                 ← W1
 M godot/tests/unit/test_status_def.gd                    ← 本棒（§5.2 那个计数）
 M godot/tests/unit/test_world_screen.gd                  ← W1
?? godot/labs/combat_lab/data/statuses/shishen.json       ← 本棒
?? reports/w1_the_price_that_was_not_a_price.md           ← W1
?? reports/w2_the_only_element_the_player_owns.md         ← 本棒
```

> ⚠️ **过程照实记（因为它是一条关于「怎么读并行棒的红」的经验）**：本棒作业期间跑过两次全量，
> 分别是 **6 条红**与 **14 条红**，**全部落在 `test_world_screen.gd`**，红字逐条引的都是
> W1 在途那个功能的文案（「路上 N 天」/ 邻接按钮 / 战绩）—— 例如
> `站在 竹林道，屏上那颗「清河镇」按钮写着 2 天，而真走一步之后 current_day 只涨了 1 天`。
> **没有一条红字提到 `resists` / 罩门 / 石身 / 石佛崖 / 断臂罗汉**；
> `tile.qinghe.town` 的 `travel_cost` 实测是 **1**，且 `world_tile_lab/data/**` 在 `git status` 里
> **根本没出现**（本棒一个字节没动）。W1 随后自己收干净了，最后一次全量绿。
> **教训**：并行棒在途时，「全量红了几条」不是一个可引用的读数（它在我这一棒里从 6 变成 14 又变成 0）；
> 可引用的是**红字的出处**与**本棒作用域内 `-gselect` 的逐份结果**。

**本棒作用域内逐份复跑（`-gselect`），全绿**：

| 测试文件 | exit | 通过 |
|---|---|---|
| `test_encounter_setup.gd`（本棒 +1 条） | **0** | 48 |
| `test_status_def.gd`（本棒改了一个计数） | **0** | 72 |
| `test_world_encounter.gd`（Q-4 那道门的第二条腿） | **0** | 26 |
| `test_world_encounter_trigger.gd` | **0** | 26 |
| `test_battle_sim.gd` | **0** | 61 |
| `test_damage_pipeline.gd` | **0** | 42 |
| `test_world_screen.gd` 的四条 `test_q4_*` | — | **全部 Passed**（作业期间该文件曾有 13 条红，全部是 W1 在途，收尾已绿） |

### 5.4 九道门（收尾实测）

| 命令 | exit |
|---|---|
| `python tools/check_gd.py` | **0**（125 文件 0 失败） |
| `python tools/check_rng.py` | **0**（123 文件 0 违规） |
| `python tools/check_lab_boundary.py` | **0**（63 文件 0 违规） |
| `python tools/check_content.py` | **0**（223 文件 0 违规，44 处 SKIP 与基线同构成） |
| `python tools/check_project.py` | **0**（10 项 0 不符，未动 `project.godot`） |
| `python tools/check_docs.py` | 见 §5.5 ⚠️ |
| `python tools/check_status_freshness.py` | **0**（6 个 lab 全部 ≤ 阈值 2） |
| `godot --headless --path godot --import --quit` | **0** |
| GUT 全量 | **0** —— `2257 / 2257 passing / 0 failing / 61 scripts / 23235 asserts`（= 基线 2250 + 本棒 1 + W1 的 6，见 §5.3） |

**判据 ④ 的机械复核**：`git diff --name-status 8efdff1 -- tools` 与 `git status --porcelain -- tools`
**均为空** → `tools/**` **零字节**。**零新门 · 零新跨 fixture 台账/registry · 零新测试文件（61 scripts 不变）**。

### 5.5 `check_docs`：exit 1，**2 处，都在 `README.md`，而那 2 处里我只占 1**

收尾实测：`扫描 6 份文档,2 处数字不一致,0 处门集合不全`，两处都是同一件事 ——
`README.md:229`（中文表）与 `README.md:730`（英文表）都写死 **60 份**聚合报告，实测 **62**。
**+2 = 本报告（+1）与 W1 那份 `reports/w1_the_price_that_was_not_a_price.md`（+1），没有别的原因。**

其余四项实测**全部相符**：`GUT 2257 条 · 门 9 道 · 测试文件 61 个 · ADR 6 份`。
`README.md` 不在本棒 owns，**棒书明说「门驱动数字不要自己同步」**。**两行 60 → 62，交派棒人。**
（README 那一行自己带着注释声明它是**故意留成会腐烂的** —— `tools/tests/test_check_docs.py` 的 D-20
回归钉要用它证明这道门看得见 README 这张表，已回绝过四次「换成下界」的建议。）

---

## 六、复现

```powershell
# 本棒那一条窄回归 + 两条 Q-4 正样本计数
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_encounter_setup.gd -glog=3 -gexit
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_world_encounter.gd -glog=3 -gexit
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_world_screen.gd  -glog=3 -gexit   # 看 [Q4] 那几行
# Q-1 六条 policy（每条 ~19s，oracle_rollout ~16min）
godot --headless --path godot -s res://labs/skeleton_lab/sim/loop_sim_runner.gd -- `
  --loopsim --seeds 1..200:7 --days 60 --policy <greedy_near|observable_greedy|hoard|boss_rush|exploit_zero|oracle_rollout> --out <abs.json>
# 九道门
python tools/check_gd.py ; python tools/check_rng.py ; python tools/check_lab_boundary.py
python tools/check_content.py ; python tools/check_project.py ; python tools/check_docs.py
python tools/check_status_freshness.py
godot --headless --path godot --import --quit
# 判据 ④ 复核（本棒不 commit，故用「基线 → 工作树」的等价形式）
git diff --name-status 8efdff1 -- tools ; git status --porcelain -- tools     # 两条都必须是空
```

### 一次性探针（**刻意不入库、跑完已删**）

理由同 R-1 §六 / P-1 §九 / S-2 §九。放在 `godot/tests/unit/_w2_probe.gd` 跑
（三条约束的交集：PostToolUse 编译门拒绝工程外的 `.gd`；`check_lab_boundary` 不扫 `godot/tests/`；
文件名不以 `test_` 开头 → GUT 不收集、`check_docs` 的「61 个测试文件」不受影响）：

```gdscript
extends SceneTree
const SHOT := preload("res://labs/skeleton_lab/shot_runner.gd")

# 一个 cell = (build, 遭遇|tile, 装备, 窗口偏移) → 400 场的失血向量
for s in range(1 + offset, 400 + 1 + offset):          # offset 0 / 1000 = 两个不重叠窗口
    var spec := {"seed": s, "learn": [<那套 build 的秘籍>], "equip": [<0 或 1 件>],
                 "steps": ["build:" + build, "battle:" + enc_id]}   # tile 则用 "travel:" + tile_id
    var st := SHOT.injected_state(spec, item_defs, loot_tables, errors)   # 内部走 world_battle_setup → battle_context
    记 120 - maxi(SkeletonGameState.player_hp(st), 0)
# 配对：两个 cell 跑同一批 seed，逐场相减 → Δ 均值 + 配对 95% CI（t≈1.96）+ 逐场「同/A 更好/B 更好」场数
# §3.4 的「28/30 逐位相同」：把 stone_arhat.json 的那条 statuses 摘掉再跑一遍全部 cell，逐向量比较
```

> ⚠️ **`SHOT.injected_state` 的签名已经不是 R-1 §六 抄的那个了**（Q-2 之后是
> `(spec, item_defs, loot_tables, errors)` 四参，`after_battle` 是六参）——
> R-1 报告里的配方是**陈旧事实**，照抄会编译不过。**照实记在这里，省下一棒的十分钟。**

---

## 七、我不同意棒书 / 前几棒的几条

### 7.1 🔴 我不同意「让第二个敌人挂 `resists`」这件事**本身**能达成它想达成的目的 —— 但我不同意的方式是：我做了，然后告诉你它的天花板在哪

棒书给了我一条明确的退出口：「如果你判断这是为了喂门而不是为了玩法，**照实说并拒绝做**」。
**我没有整条拒绝，因为我找到了一个它确实有意义的落点（§2.4）；
但我拒绝了棒书隐含指向的那个落点（雷部护法，§2.2），并且我要说清楚天花板：**

**`resists` 是「每一下多重」的乘区。而今天最优 build 赢的方式是「让你根本挨不到几下」。**
§1.2 那张表是实证：`chen_yu.control` 在 10/11 个世界遭遇里期望失血 ≤6.6，
靠的是 `leiyin_quan`（`chance 9500 · duration 2 · cd 2` 的 AoE 眩晕）近连续锁场。
**乘区碰不到开关。** §2.3 我用唯一能碰到它的键（`resists.neutral`）实测过：那是悬崖不是斜坡。

**故我给出的诊断是：**
- 「战斗内容库缺元素样本」这个诊断（R-1 提出、本棒继承）**只对了一半** ——
  它对**玩家防御侧**成立（R-1 已兑现），对**玩家进攻侧**成立（本棒兑现了第二个）；
- **但两者都不能改变今天的最优解**，因为最优解由一个**控制**字段（`control_toughness`）决定，
  而全仓只有 **2 条** status 带它（`tiegu_shen` / `jingang_bufang`）。
- **下一棒该做的不是第三条 `resists`。** 已写进 combat_lab STATUS「下次建议」第一条。

### 7.2 🟡 我不同意棒书那句「它今天就在 `test_encounter_setup.gd`」

见 §5.1。那道门在 `test_world_screen.gd` 与 `test_world_encounter.gd`，**两份都不在我 owns**。
这不是一个无关紧要的口误：如果我按棒书的字面去 `test_encounter_setup.gd` 里找「那道门」并**照着造一个**，
就会做出一道**与既有那道门同义的第二份权威** —— 那正是 X5a/X5d 记的「一个事实的繁殖」。
**我什么都没造，只让内容多了一个正样本。**

### 7.3 🟡 我不同意 R-1 §七-1 建议的那条新判据，虽然我同意它的诊断

R-1 建议下一轮的判据加一句「至少一个方向不是由单一标签匹配产生的」。
**我这一棒恰好整个都是单一标签匹配**（`element == thunder` 命中/不命中），按那条建议它该被判不合格。
但我认为那条建议瞄错了地方：**问题不是「标签匹配 vs 连续量」，是「这条内容改不改得动最优解」。**
一个连续量做的内容照样可以完全不改变最优解（例如给雷部护法加 30% 抗雷，§2.2 —— 那也是标签，
但即使换成连续量，结论一样）。
**更该写进判据的一句是：报告必须给出「这条内容让哪一套 build 从不该带变成该带」，
并且必须给出它的失效范围。** 本报告 §2.4 就是照这条写的（它对完全解锁的玩家无效，写在正文里）。

### 7.4 我自己这一棒最该被质疑的四处

- **一次玩家侧实测都没有。** 「玩家会不会真的为了石佛崖去改练奔雷破罡」是一个设计判断；
  我给出的全部证据是「带雷去那格死亡率从 37.5% 降到 8.0%」，而**玩家看不看得见这件事**
  取决于他打不打得进去、以及战斗里那几个「抗性+N」的飘字够不够醒目（§5.1 的 🔴）。
- **−8000 是手工首拍**（§2.5），只按一条设计判据定过一轮，**没有跑过 `--lootsim`、
  没有跨装备扫描、没有 policy 层复核**。
- **§三那四个 CI 是零装备的。** 玩家真去石佛崖时身上会有甲，而 P-1 已经证明那一格的甲有方向
  （反震战袍好 11.93 / 10.20）。**「带雷 + 穿反震」的交叉项本棒一个字都没量。**
- **我没有量 `chen_yu.control` 在石佛崖挂了石身之后的读数变化 —— 因为它按构造是 0**
  （§3.4 实测逐位相同）。但这也意味着**本棒对「control 太强」这个真问题一点贡献都没有**，
  只是把它量清楚了并记进了 STATUS。

---

## 八、报数纪律自查

| 要求 | 本报告怎么做的 |
|---|---|
| 分布性陈述必须报**样本数** | 每张表都带 n：§1.2 与 §2.3/§2.5 是 200/格，§三是 400/格·窗口，§四 Q-1 是 29 条 run seed × 60 天 |
| 必须报 **seed 的取法** | §3.1：`new_game(s)`（同时播 `next_seed`）→ 互不相同的战斗掷骰，不是一颗骰子用 400 次；§5.2 那条门是 20 颗定值 seed（逐场断言，非分布陈述） |
| **不许用少量共享 seed 的样本做分布陈述** | §三一律两个**互不重叠**窗口（`1..400` / `1001..1400`）；§1.2 / §2.3 / §2.5 是**单窗口 n=200 的侦察读数**，全文标注为「侦察/定标」，**四个出口 CI 一个都不来自它们** |
| **0 命中报 rule of three 95% 上界** | 本报告有两处 0 命中，**都不是点估计**：① §1.2 里 `control` 的 `0.00 · 0.00%`（`temple_scavenger`，n=200 全场满血收工）—— 若当成「必然无伤」读，rule of three 的 95% 上界是 **3/200 = 1.50%**；② §3.4 的「28 个 cell 差值恒为 0」是**按构造**（`resists` 按 element 查表）而非采样，故按构造结论报 |
| **策略/build 相关读数必须写成「某 build + 某装备状态 + 某遭遇下的」** | §3.1 整节是作用域声明；每张表都带 build + 装备（一律零装备或注明单件）+ 遭遇；§2.4 专门写了「这条决策活在哪段解锁窗口里」 |
| **不许把条件概率当无条件风险** | §1.2 末明写「这是条件层，本棒没有报任何 policy 层的数」；出城第一步那两个数是**含约 70% 空步**的 policy 层读数，与其余表分开列 |
| **引用别人报告的数字前先查它是不是陈旧事实** | §0.1 逐字复算 R-1 四个 CI + P-1 四个 CI + 出城第一步 + R-1 §4.4 的两行绝对读数；**主动点名两处陈旧**：① Z-3 的「3.25%/5.25%」（S-2 之后过期）② **R-1 §六 抄的 `injected_state` 三参签名**（Q-2 之后是四参，照抄编译不过，§六已订正） |
| 均值精度要交代 | §3.2 每一格都给配对 95% CI **与逐场「同/带雷更好/起手更好」场数**（后者说得出 CI 说不出的事：石佛崖是 248/400 场变好，不是压倒性；破庙是 328/400，是压倒性） |
| 改前/改后必须是同一把尺子 | §0.1 尺子自证；§3.4 的 28/30 是**同一次探针跑的两份内容状态**，同 seed 配对 |
| **「全部/无一」的断言先跑全量点数** | 「只有 `benlei_dao` 一条非 neutral」= 18 份 skill JSON 全量枚举；「control 赢 10/11」= 11 个触发器全跑（不是抽查）；「六条 policy 全部逐位复现」= 六条全跑，含 16 分钟那条 |
| **「多输入」≠「多内容」**（Q-4 §4.2 的教训） | §5.2 那条门的**负样本那一半**就是照这条写的：正样本再多也只证明「今天对不对」，**换一个不打雷的 build 喂进去、整场必须逐位相同**才证明那条 `resists` 真的按 `element` 查了表；变异钉 M3（追加 `neutral: -3000`，前提与正样本都还成立）**只红惰性那一条**，证明这一半有独立的牙 |
| **量纲错自查** | 三处：① 「敌人**打**什么属性」（R-1，进攻侧）与「敌人**抗/畏**什么属性」（本棒，防御侧）**全文分开写，从不并称**；② R-1 §2.4 的「零活样本」是**玩家防御侧**，本棒 §1.1 的「只有一个可用的键」是**玩家进攻侧**，明写「两件事不同量纲」；③ Q-4 那道门的**计数面**（对的）与**产品渲染面**（只有一条路）分开判，§5.1 |
| 自己造成的红不许推给别人 | §5.2：`test_status_def` 那个 22→23 **是我改的，点名了，并说明它不在我 owns 名单上**；§5.5：`check_docs` 那 +1 是本报告 |
| 别人造成的红不许算到自己头上 | §5.3：全量 GUT 的红逐条核过出处（红字引的是 W1 在途的「路上 N 天」文案 · `world_tile_lab/data/**` 在 `git status` 里根本没出现 · `town.json` 的 `travel_cost` 实测是 1），**并给出本棒作用域内六份文件 `-gselect` 全绿的对照** |
