# D-12：让世界上不止一格会打起来（选型实测 + 新的失血/恢复账）

- 日期：2026-07-26 · 分支 main · 起点 `6d755a8`
- 改动面：`world_tile_lab/data/encounter_triggers/{escort_looter,blackwind_patrol,temple_scavenger}.json`
  的 `encounter_id` 由 `null` 装配到既有 combat 模板。**tile 数据一个字没动**，**combat 模板一个字没动**
  （零新战斗内容，同 `enc.qinghe.jingang_trial` 复用 `encounter.qinghe.pareto_boss_control` 的先例）。
- 引擎：Godot 4.6.2-stable · 模拟：`combat_lab/sim/sim_runner.gd --sim … --seed 1 --runs 500 --full`
- 原始 json/md：`reports/raw/d12_*.{json,md}`（忽略区）

---

## 0. 一句话结论

**D-12 之前真正「免费」的不是赶路，是「破庙 ↔ 黑风寨山脚」这条环** —— 5 天、两格都挂着遭遇表、
两张最好的掉表（四本秘籍 + rare/epic 赃物窝），而**期望失血恒为 0**。接线之后它变成每 2 天 38.67 失血，
是 D-4a 记的恢复 ≈15 的 **2.6 倍**。

「磨时间不划算」这个结论 **在通往任何一张好掉表的路线上都成立**；
**在最廉价的空转环（竹林道↔破庙）上仍是打平**（14.19 vs 15，净 +0.8/2 天）——
这一半 D-12 没能解决，需要动的旋钮是**竹林道**的遭遇率，不在本棒三格内（见 §6）。

**没有变成「出门就是死」**：出清河镇的唯一路线（→竹林道）**一个数都没变**；
新接的三格里最容易撞见的那格（破庙，boss + 四本秘籍所在）是**全世界最安全的一场仗**（胜率 100%、期望失血 3.66）。
唯一致命的是黑风寨山脚（起手 build 力竭率 79.8%），而它是**死路支线 + 有实测可过的 build 门**。

---

## 1. 玩家配置怎么注入的（以及偏差）

`sim_runner` **不能**注入 `GameState` 玩家 —— 它只认 `data/encounters/<名>.json` 里模板自带的玩家单位。
本棒**没有绕过它、也没有自己造一份 harness**，而是把候选池收缩到

> **模板自带的玩家占位单位恰好 == 运行时真实玩家**

的那批模板。判据两条，逐字段核过：

- `character.stats` == `SkeletonGameState.PLAYER_SEED_STATS`（`hp 120 / inner 60 / attack 24 / defense 12 /
  speed 14 / evasion 8`；模板不写 `stamina`，`Stats.from_dict` 默认 0，与 seed 的 `stamina: 0` 一致）
- `loadout_id` == `SkeletonGameState.BUILD_CHOICES[0]` == `PLAYER_LOADOUT` == `npc.qinghe.chen_yu`（新游戏起手 build）

全库 39 个模板里满足两条的**恰好 5 个**：`bamboo_ambush`（WT7b 已用）· `duel_standoff` · `duel_rival` ·
`skirmish_1v3` · `encircle_1v3`。对这 5 个跑 `--sim`，**跑的就是运行时那一场**
（`SkeletonWorldEncounter.assemble` 用 GameState 覆盖玩家 stats/loadout，覆盖后与模板原值逐位相同 → 零偏差）。

另测了 `skirmish_control_1v3`：同一批敌人（3× 白莲教众 75hp）、同一份玩家 stats，
`loadout_id = npc.qinghe.chen_yu.control` —— 那是 `BUILD_CHOICES[1]`，玩家参悟腐骨掌谱后**真能选**的 build，
故它也是零偏差的运行时测量，只是测的是「换了 build 之后」的同一场。

### 仍然存在的三条偏差（诚实记账）

1. **满血入场**：模拟恒从 hp 120 开局，而 D-2 之后真实 hp 跨场持久。故本报告的「期望失血」是
   **满血基线**（也正是 D-4a 用的口径，可直接对比）；带伤入场时实际失血只会更小（因为下限是 0）
   而力竭率只会更大。
2. **零装备**：`assemble` 之后还有一层 `LtBuildAssembler.augment`（装备投影，加 attack/defense/speed/evasion）。
   本报告全部数字是**未装备**的，即**玩家侧下界 / 失血上界**。
3. **`hp_lost` 口径**：本报告的失血 = `120 - max(final_hp, 0)`，与 `SkeletonGameState._outcome_deltas`
   落盘时的 `clampi(hp, 0, hp_max)` 同口径，不含 overkill。

---

## 2. 实测表（seed 1..500，玩家 = 起手 build、满血、无装备）

| 模板 | 敌阵 | 拓扑 | 胜率 | **力竭率** | **期望失血** | 中位失血 | 胜时期望失血 | 中位回合 |
|---|---|---|---|---|---|---|---|---|
| `duel_standoff` | 1× 校场对手 110hp/22atk/10def | standoff | **100.0%** | 0.0% | **3.66** | 0 | 3.66 | 7 |
| `duel_rival` | 1× 校场对手 135hp/22atk/10def | narrow_alley | **72.2%** | 27.8% | **88.74** | 96 | 76.70 | 15 |
| `bamboo_ambush`（既有基线） | 2× 白莲教众 75hp/18atk | standoff | **53.6%** | 46.4% | **92.18** | 112 | 68.09 | 7 |
| `skirmish_1v3` | 3× 白莲教众 75hp/18atk | standoff | **0.2%** | 99.8% | **119.94** | 120 | 91.00 | 4 |
| `encircle_1v3` | 3× 白莲教众 75hp/18atk | encircle | **0.0%** | 100.0% | **120.00** | 120 | — | 3 |
| `skirmish_control_1v3`（**控制流 build**） | 同 `skirmish_1v3` | standoff | **76.2%** | 23.8% | **52.35** | 45 | 31.22 | 13 |

交叉核对：`bamboo_ambush` 在 seed 1..200 上胜率 **48.0%**，与 `SkeletonGameState.BUILD_CHOICES` 注释里
记的「竹林道埋伏 48.0%」逐位吻合 → 测量口径与 S3 那次一致。同一子集的期望失血 96.55，
与 D-4a 反推的 ≈88.3（26.5 ÷ 30%）同量级、偏高约 9%（D-4a 自称「粗算」）。

### ⚠ ~~本报告最重要的一条观察：**v1 的战斗没有「中等难度」**~~
### ⚠ 订正后的口径：**中等难度不在「换模板」这根轴上，在「换 build」那根轴上 —— 而且就在本表第 6 行**

> # 🔴 2026-07-29 订正：下面这一小节的**统计事实**没错，**结论的作用域**错了。原文全部保留以存证。
>
> **「v1 的战斗没有『中等难度』」这个全称是错的，已作废。** 三层毛病，每一层单独就足以杀死它：
>
> 1. **本表自己就有一行落在被宣称为空的区间里，而且只在这句话上方 8 行。**
>    第 6 行 `skirmish_control_1v3`（**同一批敌人、同一份玩家 stats，只差 `loadout_id`**）
>    期望失血 **52.35** · 中位 **45** · 胜时 **31.22** —— 三个数全部落在 (3.7, 88.7) 里，
>    而 §1 亲口认定它是**零偏差的运行时测量**（腐骨掌谱解锁后玩家真能选的 `BUILD_CHOICES[1]`）。
>    §5.1 的「黑风寨（换控制流 build）**41.88**」、§5.2 的「每 2 天 **17.05**」同理。
>    **所以真正成立的只有「不换 build 时中间是空的」。**
> 2. **「真正连续可调的旋钮只剩 tile 的遭遇概率」被本报告自己的 §3 与 §5.1 推翻。**
>    §3 拿「换控制流 build 76.2%」当黑风寨那道门**可过**的凭据 —— 换 build 就是第二个旋钮，
>    而且本报告正在用它做设计决策。
> 3. **样本是 39 个模板里的 5 个，而筛选条件与难度不独立。** §1 的筛选条件（模板自带玩家 ==
>    运行时玩家）是 `sim_runner` 不能注入 `GameState` 的**量测限制**；而 §1 同一段又写明
>    `SkeletonWorldEncounter.assemble` 会覆盖玩家 stats/loadout —— **其余 34 个模板同样装配得了，
>    只是本棒测不了**。它们是**未知，不是空**。
>
> **另一条独立证据（策略无关）**：`reports/x4_waste_band_reachability.md` 用 5 个触发器 × 400 run seed
> = **2000 场真实 resolve**（零策略参与）量单场战果：hp=0 **47.15%** · hp∈[91,119] **3.75%** ·
> hp=120 **18.00%** · **其余 [1,90] 31.10%**。
>
> > ⚠️ **引用这个数必须带一句口径提醒，否则就是换统计对象**：X4 量的是**单场战果分布**，
> > 本节量的是**模板期望值**；而且 `hp ∈ [1,90]` = 失血 30–119，其中失血 91–119 那一截
> > **仍属本节的上聚集点**。X4 能直接推翻的是「**分布**是双峰的」那一族说法
> > （`reports/d17_runseed_scan.md` §三、`godot/labs/skeleton_lab/STATUS.md`），
> > **推翻本节的是本表第 6 行，不是它。**
>
> 但 X4 另给了一条本表够不到的反例：本表期望失血**最低**的那一格
> （`temple_scavenger` = `duel_standoff`，同样满血起手 build）400 场里有 **18 场终局 hp ∈ [1,90]**
> —— 「打得赢的仗」那一端**自己也产得出中档战果**，只是模板均值把它抹平了。
>
> **本节此后不得再被引作「v1 没有中等难度」的依据。**
>
> **已同批订正的下游引用**：`reports/d17_runseed_scan.md` §三 · `godot/labs/skeleton_lab/STATUS.md`（三处）·
> `godot/labs/world_tile_lab/STATUS.md` · `ROADMAP.md` · `docs/journal/2026-07-26-the-third-link.md` ·
> `docs/journal/2026-07-26-the-metric-moved-the-problem-did-not.md`。
>
> ⚠️ **仍未订正、且是最要紧的一处**：[`godot/labs/world_tile_lab/CONTRACT.md`](../godot/labs/world_tile_lab/CONTRACT.md)
> §D-12 里逐字抄着「**v1 战斗没有中等难度**：期望失血只有 ≈3.7 与 ≈90–120 两个聚集点，中间是空的
> （输 = −120，赢也掉 68–77）」——**那是契约文件**，本次订正的这一棒不 own 它，未改。
> **读到它的人请以本框为准。**
>
> **教训与 `reports/shots/RECIPES.md` 那个红框同型：几个均值之间有空隙 ≠ 分布中间是空的。**

~~期望失血只有两个聚集点：**≈3.7（打得赢的仗）** 和 **≈90–120（势均力敌或打不赢的仗）**，中间是空的。
原因是结构性的：输了就是 −120，而**赢了也要掉 68–77**。所以~~

> ~~「让赶路有代价」和「让赶路致死」在 v1 内容库里是同一个刻度的两端，中间没有档位。~~

~~真正连续可调的旋钮只剩 **tile 的遭遇概率**（`bandit_activity`，万分比）—— 见 §4。~~

**订正后仍然成立的那一半（带轴、带 n、带反例）**：**在起手 build 下**（本表前 5 行，各 seed 1..500；
这 5 个是全库 39 个模板里唯一能零偏差测起手 build 的，见 §1），期望失血是
3.66 / 88.74 / 92.18 / 119.94 / 120.00 —— **(3.7, 88.7) 这一段没有任何一个模板落进去**。
对这一档里两场势均力敌的仗（`duel_rival` / `bamboo_ambush`），空隙的成因是结构性的：
输了就是 −120，而赢了也要掉 68–77 —— **但这条只拟合 5 行里的 2 行**
（`duel_standoff` 胜时只掉 3.66、`skirmish_1v3` 胜时掉 91.00，都在带外），所以它不是全称机制。

> **「让赶路有代价」和「让赶路致死」在「只换模板、不换 build」这一根轴上是同一个刻度的两端。**

于是**世界侧**连续可调的旋钮是 **tile 的遭遇概率**（`bandit_activity`，万分比）—— 见 §4；
而**「换哪套 build」是第二根、也是本棒 §3 真正在用的难度轴**（本表第 6 行 52.35 就在那根轴上）。

---

## 3. 三格各挑了哪个，为什么

| tile | 触发器 | 装配到 | 敌阵 | 起手 build 实测 |
|---|---|---|---|---|
| `tile.qinghe.ruined_temple` 破庙 | `enc.qinghe.temple_scavenger` 破庙拾荒客 | `encounter.qinghe.duel_standoff` | 1× 校场对手 110hp | 100.0% / 失血 3.66 |
| `tile.qinghe.abandoned_escort` 废弃镖局 | `enc.qinghe.escort_looter` 废镖局盗宝贼 | `encounter.qinghe.duel_rival` | 1× 校场对手 135hp @窄巷 | 72.2% / 失血 88.74 |
| `tile.qinghe.blackwind_foothill` 黑风寨山脚 | `enc.qinghe.blackwind_patrol` 黑风寨巡逻队 | `encounter.qinghe.skirmish_1v3` | 3× 白莲教众 75hp | 0.2% / 失血 119.94 |

**破庙 → `duel_standoff`（1v1 弱敌，最安全）**
- 叙事：拾荒客/野道人 = 一个人，1v1 恰好。
- 难度：**这一格必须能从第 1 天起、用起手 build、反复刷** —— `loot.qinghe.temple_relic` 是**全世界唯一**
  的秘籍来源（寒潭掌谱/吸魂掌谱/雷音拳谱/腐骨掌谱四本全在这张表，`guaranteed` 为空），
  而 `BUILD_UNLOCK_SKILL` 把三套非起手 build 全挂在这四本上；`SkeletonGameState.BOSS_TILE` 也是这一格。
  换句话说 **整个进度系统的入口就在破庙**，给它配一场硬仗 = 把全部 build 分化锁在运气后面。
- 代价：它因此几乎不产生失血（每次进入 0.73）。这是**自觉的取舍**，不是漏算。

**废弃镖局 → `duel_rival`（1v1 强敌 + 窄巷）**
- 叙事：扒镖车的独行盗；`narrow_alley` = 镖局内院/廊道，比空场对峙更贴。
- 难度：72.2% 胜、每次进入失血 22.18、力竭率 7.0%。这一格是 `[6,6]` 挂在竹林道下的**死路支线**，
  没有任何必经路线穿过它，玩家去只为 `escort_scrap`（甲胄/暗器）。**只为装备去的地方，代价该真疼。**

**黑风寨山脚 → `skirmish_1v3`（1v3，build 门）**
- 叙事：巡逻队 = 三个人，1v3 恰好（这也是三格里唯一叙事上要求「一群人」的）。
- 难度：起手 build 0.2% —— **这是一堵墙，且是故意的**。它是全世界唯一一处
  **build 选择本身就是通行证**的地方：同一场仗换成控制流 build（腐骨掌谱→`chen_yu.control`）
  实测 **76.2%**，期望失血从 119.94 掉到 52.35。而腐骨掌谱只在**破庙**掉 →
  **「为了打得过一个地点，去刷另一个地点」这句 charter 第一次有了 boss 之外的第二个载体。**
- **为什么不选 `encircle_1v3`**（叙事上「被巡逻队围住」其实更贴）：它起手 build 0.0%，
  而我**没有任何一份零偏差测量能证明有哪个玩家可选的 build 打得过它**（`skirmish_control_1v3` 是 standoff 拓扑，
  不能替 encircle 背书）。**不可证伪的墙不叫设计，叫 bug。** 选 `skirmish_1v3` 是因为它的门**被实测证明可过**。

**为什么三格里没有一格复用 `bamboo_ambush`**：那会让「最深的一格」和「出城第一格」难度相同（53.6% vs 53.6%），
梯度是假的 —— 而按 §2，53.6% 和 72.2% 在**期望失血**上根本分不开（92.18 vs 88.74）。
真正的梯度只能建立在 {打得赢 3.66} / {势均力敌 ~90} / {打不赢 120，除非换 build} 这三档上，
本次三格恰好各占一档。
（**口径**：这三档是**起手 build** 的读数，第三档那句「除非换 build」才是本报告真正用上的第二根轴 ——
换控制流 build 之后黑风寨那格是 **41.88**、`skirmish_1v3` 是 **52.35**，落在第一、二档之间的**第四档**。
见 §2 的订正框：**「v1 没有中等难度」是错的，中等难度在 build 轴上。**）

---

## 4. 遭遇概率：三格全部维持原值，`data/tiles/` 一个字没动

概率字段**不在触发器 schema 里**（`WorldEncounterTrigger` 只有 `id`/`display_name`/`encounter_id` 三个字段）。
真正的概率是 **tile 自己的 `bandit_activity`（万分比）** —— `TravelResolver._maybe_roll_event` 每进入一个
`encounter_tables` 非空的 tile 掷 `[1,10000]`，`roll <= bandit_activity` 即触发。

| tile | `bandit_activity` | 决定 | 理由 |
|---|---|---|---|
| 破庙 | 2000（20%） | **维持** | 那一场只值 3.66 失血，调概率对失血曲线几乎无影响；而它是 boss 重试入口（S3 定案「boss 必须可达且可重试」）与唯一秘籍来源，低概率保住重试成本 |
| 废弃镖局 | 2500（25%） | **维持** | 25% × 88.74 = **22.18 / 次进入**，已经高于 D-4a 记的恢复 ≈15。够了，不必加码 |
| 黑风寨山脚 | 8000（80%） | **维持** | ① 8000 是这一格的「匪患」量纲本身（全区最高，`owner_faction: faction.black_wind`），改它等于改这格的世界身份；② **墙要可读**：80% ≈「进去就是打」，玩家一次就学会；把它降到 20% 只会变成一个**学不会的随机存档杀手**——更坏；③ 它是死路，无必经路线穿过 |

**订正任务书里的一处事实**：boss **不在黑风岭，在破庙**（`SkeletonGameState.BOSS_TILE = "tile.qinghe.ruined_temple"`、
`BOSS_ENC = "enc.qinghe.jingang_trial"`）。所以「刷 boss 的代价」由**破庙**的遭遇率决定，不是黑风岭。
这也正好是把破庙配成最安全一格的第二条理由：boss farm 环 = 竹林道↔破庙，每 2 天失血 14.19（见 §5）。

---

## 5. 新的失血 / 恢复账

对照口径 = D-4a：**每 2 天期望恢复 ≈15**（撤掉掉表 `guaranteed` 里的恢复品之后）。

### 5.1 每「进入一次该格」

| 进入 | 天数 | 触发概率 | 期望失血 / 次 | 力竭率 / 次 | D-12 之前 |
|---|---|---|---|---|---|
| 竹林道 | 2 | 30% | **27.65** | 13.9% | 27.65（未变） |
| 破庙 | 2 | 20% | **0.73** | 0.0% | **0** |
| 废弃镖局 | 2 | 25% | **22.18** | 7.0% | **0** |
| 黑风寨山脚 | 3 | 80% | **95.95** | 79.8% | **0** |
| 黑风寨山脚（换控制流 build） | 3 | 80% | **41.88** | 19.0% | 0 |
| 清河镇 | 1 | — | 0（`encounter_tables` 为空） | 0 | 0 |

### 5.2 每条来回环（farm 一次 = 走出去 + 走回来）

| 环 | 天数 | 期望失血 | **每 2 天** | vs 恢复 15 | D-12 之前（每 2 天） |
|---|---|---|---|---|---|
| 清河镇 ↔ 竹林道 | 3 | 27.65 | **18.44** | 净负 −3.4 | 18.44（未变） |
| 竹林道 ↔ 破庙（**boss / 秘籍 farm 环**） | 4 | 28.38 | **14.19** | **打平 +0.8** | 13.83 |
| 竹林道 ↔ 废弃镖局（装备 farm 环） | 4 | 49.84 | **24.92** | 净负 −9.9 | 13.83 |
| 破庙 ↔ 黑风寨山脚（**最好的两张掉表**） | 5 | 96.69 | **38.67** | 净负 −23.7 | **0.00** |
| 破庙 ↔ 黑风寨山脚（换控制流 build） | 5 | 42.61 | **17.05** | 净负 −2.1 | 0.00 |

### 5.3 「磨时间不划算」还成立吗？

**在通往好掉表的每一条路线上：成立，而且是第一次成立。**
最刺眼的是最后一行：**破庙↔黑风寨这条环在 D-12 之前失血恒为 0** —— 两格都挂着遭遇表却都是 `null`，
于是玩家可以在**掉落最好的两格之间无限来回**，白拿天数、白拿秘籍与 rare/epic 赃物。
那才是「拖时间严格优于赶路」在 v1 里真正的入口，而不是竹林道。D-12 把它从 0 拉到 2.6 倍恢复量。

**在最廉价的空转环上：仍是打平。** 竹林道↔破庙 每 2 天失血 14.19 vs 恢复 15，净 **+0.8**。
即：一个只想推天数、不在乎掉落的玩家，仍然可以靠这条环缓慢回血。
**这一半 D-12 没解决**，而且**不该由本棒的三格解决**（破庙必须安全，见 §3）。
唯一有效的旋钮是**竹林道**的遭遇率：3000 → 4000 会把该环推到 18.8/2 天（净负 −3.8）。
它不在本棒三格内，写进 STATUS 的「下次建议」。

### 5.4 会不会变成「出门就是死」？

**不会 —— 出城那一步的数一个都没变。**
清河镇 `[5,5]` 在 5 格子网格里**只有竹林道一个邻居**，所以「出门」恒等于「进竹林道」：30% × 46.4% = **13.9% 力竭率**。
这是 WT7b 就有的数，D-12 没动它。

三格新接的遭遇全在 ≥2 步之外，且：
- **破庙**（必去，boss + 秘籍）是**全世界最安全的一场仗**：100% 胜、失血 3.66、力竭率 0；
- **废弃镖局**是死路支线，7.0% / 次；
- **黑风寨山脚**是死路支线 + build 门，79.8% / 次 —— **这一格确实会打死没准备的玩家，是故意的**，
  且它的门票（腐骨掌谱）就在那条最安全的格子里刷。

**但有一条必须说清楚的前置**：本棒的账假定 **D-4a 的恢复通道有 skeleton 侧的调用点**（D-4b）。
`LtLootLedger.consume` 若零调用点，hp 归 0 就是死局。
**收工时实测：D-4b 已经落进同一份工作区**（`main.gd._consume_choices` / `world_screen.gd._on_consume_pressed`
/ `SkeletonBattleLog.UI["consume_action"]` 都在，`git status` 显示这些文件为已修改未提交），
所以这条前置在交回时**已经满足**。
另外这也不是 D-12 造出来的问题：竹林道 46.4% 的力竭率在 D-12 之前就已经存在，
**「一步之内可能卡死存档」是 D-2 之后的既有状态**，D-12 只是把它扩展到了两条**死路支线**上。

---

## 6. 玩家看得懂的名字（**只建议，本棒没动 skeleton**）

战报抬头默认取 combat 模板的 `display_name`，而这三个模板叫
**「校场混战·一对一」/「清河演武·会武」/「校场混战·一对三」** —— 给矩阵报告读的开发期标识，摆到玩家眼前是错的。
既有机制是 `SkeletonBattleLog.WORLD_ENCOUNTER_NAME`（**按 `enc.*` 键，不是按 `encounter.*`**，
故两格共用一个模板也能各有其名）。建议加三行：

```gdscript
const WORLD_ENCOUNTER_NAME := {
	"enc.qinghe.jingang_trial": "破庙·金刚尊者",
	"enc.qinghe.temple_scavenger": "破庙·拾荒客",       # → encounter.qinghe.duel_standoff
	"enc.qinghe.escort_looter": "废镖局·盗宝贼",         # → encounter.qinghe.duel_rival
	"enc.qinghe.blackwind_patrol": "黑风寨·巡逻队",      # → encounter.qinghe.skirmish_1v3
}
```

三条都**刻意只用既有 `display_name` 里已经出现过的字**（破/庙/拾/荒/客/废/镖/局/盗/宝/贼/黑/风/寨/巡/逻/队 +
分隔符 `·`），故不引入任何新字形、缺字门 `test_font_coverage.gd` 应当零新增风险。
命名格式对齐既有的「破庙·金刚尊者」（地点·敌人）。

可选第四条：`"enc.qinghe.bamboo_ambush": "竹林道·埋伏"` —— 它现在回落到模板名「竹林道埋伏」，
本来就是玩家可读的，加不加都行，加了只是让四条世界遭遇的命名格式一致。

**没修的一处**：敌方**单位**名仍是模板自带的「白莲教众·甲/乙/丙」「校场对手」，
在黑风寨/废镖局/破庙都对不上号（白莲教 ≠ 黑风寨）。`WORLD_ENCOUNTER_NAME` 只覆盖抬头、不碰单位。
要修得动 combat 内容（新建模板或改 `display_name`），那是 combat_lab 的 owns，本棒不碰。
**这条在 D-12 之前就已经存在**（竹林道埋伏用的也是白莲教众）。

---

## 7. 世界确定性 harness：golden **零变化**（并做了对照实验）

```
godot --headless --path godot -s res://labs/world_tile_lab/sim/world_sim_runner.gd -- \
  --worldsim --seed 1 --days 30 \
  --routes tile.qinghe.town:tile.qinghe.blackwind_foothill,tile.qinghe.town:tile.qinghe.abandoned_escort
```

**同参数跑了两遍：一遍是 D-12 之后（三格已装配），一遍是把三格 `encounter_id` 拷回 `null`（D-12 之前的状态）。**

| | 三格 null（之前） | 三格已装配（之后） |
|---|---|---|
| `initial_hash` | `449c4aec38e5d278…` | `449c4aec38e5d278…` |
| `final_hash` | `fcc6bde6105ca355…` | `fcc6bde6105ca355…` |
| `step_hashes` | — | **逐位相同** |
| `route_logs` | — | **逐位相同** |
| `rng_cursors.world` | `-5768230409512393779` | `-5768230409512393779` |
| 同 seed 双跑确定性 | 一致 | 一致 |

**golden 没变，而且这是预期的**：`TravelResolver` 只读 tile 的 `encounter_tables`（ID 串，当不透明字符串抽）
与 `bandit_activity`，**从不读触发器内部的 `encounter_id`**；而本棒 `data/tiles/` 一个字没动。
所以 RNG 消费面（掷骰次数、掷骰参数、抽签权重）逐位不变。**这也正是把「概率」留在 tile、
把「指向哪场仗」留在触发器这个两层间接的收益**：接线不动世界确定性。

**另一件必须说的事**：仓库里留档的 `reports/wt6_worldsim.md` 记的 `final_hash` 是
`994e771881b88b87…`，与本次实测的 `fcc6bde6…` 不同 —— **那份 golden 在我动手之前就已经过期**：
它是 WT6 时代 `LAW_HEAT_DECAY_PER_DAY = 500` 的产物，WT6b 已把衰减率定为 100（`reports/wt6b_law_heat_tuning.md`），
而 WT6b 的复核输出只落在忽略区 `reports/raw/`，没有回填 `wt6_worldsim.md`。
**这是一处「留档 golden 与实现漂移」的既有缺口**，记进 STATUS。

---

## 8. 门与测试

| 项 | 结果 |
|---|---|
| `python tools/check_content.py` | 205 文件 / **0 违规** / 44 处 SKIP（R2 真校验了三个新 `encounter.*` 引用） |
| `python tools/check_gd.py` | 120 文件 / **0 失败** |
| `python tools/check_rng.py` | 118 文件 / **0 违规** |
| `python tools/check_lab_boundary.py` | 62 文件 / **0 违规** |
| GUT | 见 §9 |

### 变异钉（三条，全部实测转红）

把任一格的 `encounter_id` 拷回 `null`（**文件备份还原，不用 `git checkout`**），
`test_world_encounter_trigger.gd` 恒有 **3 个用例转红**：

| 变异 | 转红的用例 | 断言实际读数 |
|---|---|---|
| `blackwind_patrol` → null | `test_seed_triggers_load` · `test_every_mounted_tile_really_fights` · `test_d12_wiring_targets` | `[4] != [5]`；`[""] != ["encounter.qinghe.skirmish_1v3"]` |
| `escort_looter` → null | 同上三条 | `[4] != [5]`；`[""] != ["encounter.qinghe.duel_rival"]` |
| `temple_scavenger` → null | 同上三条 | `[4] != [5]`；`[""] != ["encounter.qinghe.duel_standoff"]` |

**断言强度**：钉的是**具体串相等**（四个模板 ID 两两不同），失败值 `null` 归一化成 `""`，
与任何一个期望值都不相等 → 失败值不可能满足断言。
`test_every_mounted_tile_really_fights` 另外钉死「清河县 5 格里恰有 4 格挂了会打起来的遭遇」这个**计数**，
所以哪怕将来有人**同时**改数据和改期望表，计数那条仍会红。
（教训来源：`docs/journal/2026-07-26-assertions-satisfied-by-failure.md`。）

---

## 9. 已知代价：一个 fixture 被本棒装配掉了

**D-12 之后本仓再没有任何「未装配」的真实触发器内容**（world_tile_lab 5 个 + crime_law_lab 2 个，全部 wired）。
三处原来拿 `enc.qinghe.temple_scavenger` 当「未装配」fixture 的用例因此失效：

| 用例 | 处置 |
|---|---|
| `test_world_encounter.gd::test_resolve_trigger_unwired_returns_empty` | ✅ 已改为正向钉 `test_resolve_trigger_temple_scavenger_now_wired` |
| `test_world_encounter.gd::test_build_setup_unwired_returns_null` | ✅ 已改为端到端正向钉 `test_build_setup_temple_scavenger_end_to_end` |
| `test_skeleton_main.gd::test_unwired_encounter_stays_on_world` | ❌ **未改（该文件明确归 D-4b，本棒不碰）——它现在是红的** |

`test_skeleton_main.gd` 那条的最小修法（把「未装配」换成同样走 `build_setup → null → 停在世界屏`
这条降级路径的「触发器缺失」）：

```gdscript
func test_unwired_encounter_stays_on_world() -> void:
	var main := _boot()
	(main.current_screen().get_node("%World") as Button).pressed.emit()
	main._enter_world_battle("enc.qinghe.does_not_exist")   # D-12 后已无「未装配」的真实内容，改用「触发器缺失」
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "装配不出来的遭遇不进战斗，停在世界屏")
	assert_push_error("均无匹配触发器")
```

**覆盖率上的真实损失**：`SkeletonWorldEncounter.resolve_trigger` 里
`if not trig.is_wired(): return ""` 这一支，**整链层面已无真实内容 fixture**
（loader 层仍由 `test_world_encounter_trigger.gd::test_unwired_trigger_loads` 覆盖）。
记进 STATUS「已知问题」。
