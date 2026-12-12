<!-- 本文件的数字全部是当前代码树的真实产物（量测命令的原样读数）；正文为手写。 -->

> # 结论先行（六句）
>
> **① 地图从 5 格变 7 格，两个新格各挂一条只属于它自己的遭遇，玩家第 6 天站得到。**
> `tile.qinghe.mass_grave`「乱葬岗」`[6,7]`（废弃镖局正南）· `tile.qinghe.stone_buddha_cliff`「石佛崖」`[7,4]`（破庙正北）。
> **两格都是叶子** —— 既有 5 格两两之间的 BFS 路径、`days_elapsed`、途中事件**逐条不变**
> （`--worldsim` 的两条既有 route 原样复现，§5.4）。**破庙由此从 2 邻居变 3 邻居，成为全图第一个
> 「粗略情报三档同时可见」的路口**（竹林道 常有 / 黑风寨 猖獗 / 石佛崖 稀少）。
>
> **② 判据 ② 实测通过，四个配对 CI 全部不跨 0 且符号相反**（Δ = 反震战袍 − 玄武重甲，负 = 反震更好；
> n=400 × 两个互不重叠窗口，走运行时全路径）：
> 乱葬岗 **+33.51 [+31.53, +35.50]** / **+36.36 [+34.42, +38.30]**（玄武重甲更好，400 场里反震赢 **0** 场）；
> 石佛崖 **−11.93 [−14.07, −9.78]** / **−10.20 [−12.28, −8.12]**（反震战袍更好）。
> 两件同槽、**同一张掉表（`loot.qinghe.escort_scrap`）、同权重 4** 的 rare 甲 —— 这是一个真的二选一。
>
> **③ 两格都不是标签匹配。** 没有任何一件装备写着「抗内伤」或「抗人多」。机制是两个连续量：
> **`flat_reduction` 按「挨了几下」计价**（玄武重甲 flat 10，两格每下都恰好省 3.0 / 2.6 点，**与那一下多重无关**），
> **`reflect_bp` 按「掉了多少血」计价**（反震战袍 5000 = 掉多少还回去一半，**与下数无关**）。
> 两格打得一样久（中位 12 / 11 回合），但**下数差 1.75 倍**（场均受击 13.92·14.21 vs 8.02·7.90）
> 而**每下的量级反过来**。这就是全部。
>
> **④ 石佛崖是全仓第一个对玩家打内伤的敌人** —— combat_lab STATUS 第二条 🔴 点名的
> 「`damage_type: internal` 在敌方侧零活样本、`INTERNAL_DEFENSE_DIV` 对玩家护甲从未生效过」，
> 本棒把它兑现了（实测静态枚举：改前 44 份 fixture 的敌方 kit 里 internal 命中 0，改后 1）。
> 它是这一格的机制来源：内伤把 `eff_defense` 折半 → 两件甲的 `defense` 差（14 vs 9）塌缩成 2.5 raw
> → 唯一还站着的减伤是玄武那 10 点 flat（内伤**不**折半它），而 flat 是按下数计价的，这一格下数少。
>
> **⑤ 既有读数逐条复量，四项全部逐位复现，而派棒书引的那个数是陈旧事实。**
> R-1 的四个 CI 与十二个绝对读数**逐位相同**（§0.1）；出城第一步的无条件力竭风险实测
> **6.25% / 4.00%**（n=400 那两个窗口）与 **4.95% / 5.10%**（n=2000），与 S-2 已发表的值逐位相同。
> **派棒书写的「Z3 做到 3.25%/5.25%」是 Z-3 的读数，S-2 改 `bamboo_ambush` 之后它就过期了**
> （world_tile_lab STATUS 里记着这一行）。P-1 没有再动它一分。
>
> **⑥ 我不同意「加格子」是当前最缺的东西，而且我有量：本棒能造出「这两格该带的甲相反」，
> 造不出「去这两格的理由」。** 全仓**唯一**的逐格收益通道是 `tile.loot_tables → 搜刮`
> （`resource_pools` 零消费者 · `poi.*` 无内容集 · 6 份 `crime.*` 定义里**一个收益字段都没有** ·
> 战斗胜利不掉任何东西 —— 四条都是实测枚举，§7.1）。而 `loot_lab/data/loot/**` 不在本棒 owns。
> 于是这两格今天是**纯成本格**：`loot_tables: []`，理性玩家没有理由去。
> **我没有用「复制一张既有掉表」来伪造一个理由** —— 那会把四件甲的唯一来源与秘籍的唯一来源各稀释一倍，
> 而稀释正是派棒书自己担心的那件事。**「有分量的选择」我交了代价那一半，收益那一半是一个我碰不到的文件。**

# P-1 留档：第二个岔路口 —— 我造得出取舍，造不出去的理由（2026-07-31）

## 〇、产出条件

| 项 | 值 |
|---|---|
| 基线 HEAD | `e8da5b8`（开工时工作树干净；**收尾时不干净 —— 并行棒 P2 在途，见 §0.2**） |
| 引擎 | Godot 4.6.2-stable (official) |
| 本棒改动 | 新增 **7 个内容文件**（2 tile + 2 encounter trigger + 2 encounter + 1 loadout）· `docs/ids_and_tags.md` 登记 5 行 · 我 owns 的 2 份测试（+3 条窄回归测试）· 本报告 · 两份 STATUS.md。**`tools/**` 零新增 · 零新门 · 零新台账/registry · 既有 5 个 tile 与既有 9 个触发器一个字节没动** |
| 量测工具 | ① 入库 harness `combat_lab/sim/sim_runner.gd`（`--sim` / `--matrix`）+ `world_tile_lab/sim/world_sim_runner.gd`（`--worldsim`）② 一次性 SceneTree 探针（**刻意不入库、跑完已删**，照 X4 §五 / Y-1 §十一 / Z-1 §八 / Z-3 §七 / W-2 §六 / S-2 §九 / **R-1 §六** 先例；配方见 §九） |
| 失血口径 | `120 − max(final_hp, 0)`（不含 overkill），同 Y-1 / Z-1 / Z-3 / W-2 / S-2 / R-1，故与那几份表可逐行对比 |

### 0.1 尺子自证（先证尺子，再报读数）

用本棒的探针、同一条运行时全路径、同两个窗口（n=400），复算 **R-1 §四 已发表的全部四个 CI 与十二个绝对读数**：

| 读数（起手 build、单件装备、走 `new_game → grant/equip → world_battle_setup → battle_context → advance_after_battle`） | R-1 §4.2/§4.4 发表的 | 本棒复算 |
|---|---|---|
| 废镖局 `1..400` 配对 Δ（步龟软甲 − 玄武重甲） | +31.69 [+29.16, +34.22] | **+31.69 [+29.16, +34.22]** |
| 废镖局 `1001..1400` | +31.23 [+28.83, +33.64] | **+31.23 [+28.83, +33.64]** |
| 破庙 `1..400` | −64.66 [−69.47, −59.86] | **−64.66 [−69.47, −59.86]** |
| 破庙 `1001..1400` | −59.37 [−64.14, −54.61] | **−59.37 [−64.14, −54.61]** |
| 废镖局 零装备 / 步龟 / 玄武（两窗口） | 68.37·65.32 / 56.98·54.55 / 25.28·23.32 | **逐位相同** |
| 破庙 零装备 / 步龟 / 玄武（两窗口） | 40.64·48.30 / 14.63·19.13 / 79.30·78.50 | **逐位相同** |

**本报告与 R-1 / S-2 / W-2 / Z-3 / Y-1 是同一把尺子量的。**

### 0.2 ⚠️ 作用域必须带的一条：**收尾时工作树里有并行棒 P2 的在途改动，本棒读数是在那个树上量的**

`git status --porcelain` 收尾实测，P2 改了 `skeleton_lab/{game_state,main,world_encounter,battle_log,screens/world_screen}.gd`
与 `tests/unit/{test_game_state,test_skeleton_main,test_world_encounter,test_world_screen}.gd`。
本棒的全路径读数**要穿过 `SkeletonGameState` 与 `SkeletonMain`**，故原则上可被那些改动影响。

**我用「R-1 已发表读数逐位复现」这一条当探针**（§0.1）：十六个数字全中 ⇒ 在本棒量测发生的那些时刻，
战斗装配与结算路径的行为与 R-1 那一棒**逐位相同**。这不是「P2 没改东西」的证明，
是「P2 改的东西不改这条路径的行为」的证据。**若评审要严格复现，请在一个干净工作树上重跑 §九 的配方。**

---

## 一、作用域（缺一不可）

本报告里每一个数都属于下面这一组限定：

- **玩家 build**：`SkeletonGameState.PLAYER_LOADOUT = npc.qinghe.chen_yu`（**本棒没有测过任何别的 build**）；
- **玩家属性**：`PLAYER_SEED_STATS`（hp120 / inner60 / atk24 / def12 / spd14 / eva8），满血入场；
- **装备**：逐行注明，一律**单件**（每次只装一个槽，故读数是「这一件相对于零装备」）；
- **seed 取法**：`SkeletonGameState.new_game(s)`（`new_game(s)` 把 `next_seed` 也播成 `s`）→
  **互不相同的战斗掷骰，不是一颗骰子用 N 次**；
- **窗口**：分布性陈述一律给**两个互不重叠的窗口** `1..400` / `1001..1400`（= Z-3 / W-2 / S-2 / R-1 用的那两个，为的是可逐行对比）；
- **配对**：同一批 seed 逐场相减 → 配对 Δ + 配对 95% CI（t≈1.96）+ 逐场「同 / A 更好 / B 更好」的场数。

**三条必须一起读的限定：**

1. **§四是条件层**（已经打起来之后），**不是任何无条件风险**。两个新格的 `bandit_activity` 分别是
   6000 与 2000 → 走进去分别只有 60% / 20% 真打起来，而**那个乘数本棒没有实测**（新格没有任何测试
   travel 到它们）。**请不要把 §四的数当成「去一趟乱葬岗会掉多少血」。**
2. **本棒一个 policy 层的新数都没报。** §5.1 里那四个第一步读数是**既有内容**的复量，不是新格的。
3. **两份新内容的数值是手工首拍**（provisional），只按「零装备力竭率落在既有世界内容的带内」调过若干轮
   （过程读数不入库，逐轮命令见 §九）。**没有跑过 `--lootsim`、没有跨 build 扫描、没有 policy 层复核。**

---

## 二、地图：加了几格、接在哪、第几天走得到

### 2.1 两格

| tile | 坐标 | 唯一邻居 | terrain | tags | `bandit_activity` | `danger_tier` | `travel_cost` | `loot_tables` | `encounter_tables` |
|---|---|---|---|---|---:|---:|---:|---|---|
| `tile.qinghe.mass_grave`「乱葬岗」 | `[6,7]` | `abandoned_escort [6,6]` | `hill` | night_danger · ambush_prone | **6000（猖獗）** | 2 | 2 | **`[]`** | `enc.qinghe.grave_robbers` |
| `tile.qinghe.stone_buddha_cliff`「石佛崖」 | `[7,4]` | `ruined_temple [7,5]` | `mountain` | mountain · hidden_path | **2000（稀少）** | 3 | 2 | **`[]`** | `enc.qinghe.stone_arhat` |

**零新 terrain / 零新 world tag**（两者都取自既有闭集）。**`loot_tables: []` 是本棒最要紧的一条自陈，见 §7.1。**

### 2.2 玩家第几天走得到：**第 6 天**，两格一样

`TravelResolver` 只按**进入**的 tile 累加 `travel_cost`（起点不计），世界屏只给邻接按钮 → 玩家逐步走：

```
清河镇 [5,5] 第 0 天  ──2──▶  竹林道 [6,5] 第 2 天  ──2──▶  废弃镖局 [6,6] 第 4 天  ──2──▶  乱葬岗 [6,7] 第 6 天
                                    └────2────▶  破庙 [7,5] 第 4 天  ──2──▶  石佛崖 [7,4] 第 6 天
                                                          └────3────▶  黑风寨山脚 [8,5] 第 7 天
```

**两格对称**：同一天可到、同样一步之遥、各挂在第一个岔路口的**不同那条臂上**。
而两格之间互相走要 **8 天**（`[6,7]→[6,6]→[6,5]→[7,5]→[7,4]` = 2+2+2+2）——
**「今天往哪条臂走」这个决定，第 2 天在竹林道上就得做，而且改主意很贵。**

### 2.3 地图形状为什么成立：**两格都是叶子，且选址是几何上被逼出来的**

先把约束点清（R-1/S-2 记过其中两条，本棒实测复核了全部）：

| 候选坐标 | 贴上谁 | 判 |
|---|---|---|
| `[4,5]` `[5,4]` `[5,6]` | 清河镇 | ❌ 清河镇必须只有竹林道一个邻居（出城第一步是全世界唯一一场必经的仗，加第二个出口 = 改掉那条前提） |
| `[6,4]` | 竹林道 | ❌ 竹林道必须恰有三个邻居（`test_world_screen.gd` 把「三个邻居」当前提，且那是既有读数的基底） |
| `[7,6]` | **同时贴破庙与废弃镖局** | ❌ 会造出全图第一个环 —— 听起来诱人，但 `TravelResolver._bfs_path` 按**跳数**找最短路，`废镖局→破庙` 从 2 跳（经竹林道）变成 2 跳（经新格）**并列**，而并列由 `WorldGrid.NEIGHBOR_OFFSETS` 的先到先得决定 → **既有两点之间的路会改道、`days_elapsed` 会变**。那是行为变化，不是加内容 |
| `[8,4]` `[8,6]` `[9,5]` | 黑风寨山脚 | ❌ 黑风寨必须保持死路支线（唯一邻居破庙）——D-14 那道 build 门的前提原文是「门只准立在玩家可以选择不去的地方」 |
| **`[6,7]`** | 只贴废弃镖局 | ✅ |
| **`[7,4]`** | 只贴破庙 | ✅ |

**`[6,7]` 与 `[7,4]` 是仅剩的两个「只贴一格」的落点。** 这不是审美选择，是把上面四条约束交起来之后剩下的东西。
`test_p1_new_tiles_are_leaves_and_the_old_forks_are_untouched`（本棒 owns）把这六条钉成断言，
红字里写清了「一旦不是叶子会发生什么」。

**`travel_cost` 为什么取 2 而不是 1**：`loop_sim_runner.plan_routes` 的 `boss` 路线取
`_cheapest_neighbor(破庙)`。破庙的邻居按 `NEIGHBOR_OFFSETS` 序是 黑风寨(3) → 竹林道(2) → 石佛崖(2)，
而那个函数取**严格更小**者 → 竹林道先命中、石佛崖平手不夺位 → **`--loopsim` 的三条策略路线一条没变**。
取 1 会让石佛崖夺走 boss 路线 → 那是行为变化。

### 2.4 副产品：破庙成了全图第一个「粗略情报三档同时可见」的路口

`SkeletonGameState.bandit_band` 把匪患分四档（`none` / `sparse ≤2000` / `common ≤5000` / `rampant >5000`）。
站在破庙上，三个邻居分属**三个不同的档**：

| 邻居 | `bandit_activity` | 档 |
|---|---:|---|
| 竹林道 | 3000 | 常有 |
| 黑风寨山脚 | 10000 | 猖獗 |
| **石佛崖** | **2000** | **稀少** |

`game_state.gd` 里那段门限注释写着它的设计意图原文：「站在竹林道时两个未探邻居分属不同档 =
**粗略情报也能支撑一次选择**」。P-1 之前全图只有竹林道那一处做到两档；现在破庙是三档。
**这是「去哪」在地图上第一次有三个可分辨的选项**，而它是本棒选 2000/6000 这两个值的唯一理由。

---

## 三、两格造了什么

### 3.1 内容清单

| 文件 | ID | 内容 |
|---|---|---|
| `combat_lab/data/encounters/grave_robbers.json` | `encounter.qinghe.grave_robbers` | **乱葬岗·盗尸贼**（standoff，1v2）：盗尸贼·甲 hp120 / atk **6** / def5 / **spd8** / eva3 · 盗尸贼·乙 同数值 / **spd7**。kit **两个都复用既有** `npc.qinghe.bailian_crossbow`（单槽 `skill.hidden_weapon.liuye_feidao`，**qi 0 · cd 0**）|
| `combat_lab/data/encounters/stone_arhat.json` | `encounter.qinghe.stone_arhat` | **石佛崖·断臂罗汉**（standoff，1v1）：断臂罗汉 hp130 / inner60 / atk **50** / def **52** / **spd6** / eva2 / qi_regen6。kit = 新 loadout |
| `combat_lab/data/loadouts/stone_arhat.json` | `npc.qinghe.stone_arhat` | 两槽：`skill.palm.hantan_zhang`（寒潭掌 power 120）+ `skill.palm.xihun_zhang`（吸魂掌 power 60）。**两槽都是 `damage_type: internal`，无 passive**。**本棒唯一的新 loadout** |
| `world_tile_lab/data/encounter_triggers/grave_robbers.json` | `enc.qinghe.grave_robbers` | → `encounter.qinghe.grave_robbers` |
| `world_tile_lab/data/encounter_triggers/stone_arhat.json` | `enc.qinghe.stone_arhat` | → `encounter.qinghe.stone_arhat` |
| `world_tile_lab/data/tiles/{mass_grave,stone_buddha_cliff}.json` | 见 §2.1 | 两个新格 |

**零新 skill / 零新 status / 零新 tag / 零新 terrain。**

### 3.2 那一份新 loadout：为什么非它不可

判据 ④ 要「优先复用既有 kit」。**乱葬岗那格做到了零新 kit**；石佛崖那格没有，理由是一条**可枚举的事实**：

> **全仓 34 份 loadout 里，敌方 kit 用到的每一招都是 `damage_type: physical`。**
> 实测静态枚举（全部 encounter × `units[side=enemy]` × `loadout.slots` × `skill.damage_type`）：
> 改前 44 份 fixture 命中 `internal` **0 次**；改后 46 份里恰 1 份（本棒这一份）。

而**内伤正是这一格「方向相反」的全部机制来源**（§3.3）：`DamagePipeline.resolve` 的 S5 把
`mitig = eff_defense` 在非 physical 时**整除 2**，于是两件甲的 `defense` 差（+14 vs +9）从 5 raw 塌缩成
2 raw，唯一还站着的减伤是玄武那 10 点 `flat_reduction`（S4b 落点在 mitig **之后**，**内伤不折半它**）。
把这一招换成任何 physical 招，两件甲的差会重新拉开，排序立刻同向。
**这与 R-1 造 `benlei_dao` 的形状完全同构**：不是发明一个新机制，是给一条**已经写在代码里、却零活样本**的
通道放第一个敌人 —— 而 combat_lab STATUS 的第二条 🔴 原文就把它点名成「**下一个现成的旋钮**」。

**它不是标签匹配**：`internal` 不是 `resists` 词库里的元素，全仓没有任何一件装备带「抗内伤」字样，
玩家在装备面板上读不到任何与它配对的词条。赢的那件甲赢在**它的减伤是定值而不是防御值**，那是一条连续量的性质。

### 3.3 两格各把哪一维钉死、把哪一维打开

| | 乱葬岗·盗尸贼 | 石佛崖·断臂罗汉 |
|---|---|---|
| 敌方最快 raw speed | **8**（另一个 7） | **6** |
| 速度这一维 | **按构造无关**：kit（`liuye_feidao`）**一条 speed 修正都没有**，玩家穿全仓最重的 `speed −4` 仍是 10 > 8 | **按构造无关**：寒潭掌的 `status.chill`（35%，`speed −2`）把玩家最低压到 14−4−2 = **8**，仍 > 6 |
| 敌方伤害类型 | 全部 `physical` / `neutral` | **`internal`**（两槽都是），`neutral` |
| 敌方出手节奏 | `liuye_feidao` **qi 0 · cd 0** → 两人**每回合都出手、永不回落普攻** | 寒潭掌 cd 2 / 吸魂掌 cd 1 交替，一人 |
| 场次形状（`--sim` 各 500 场 × 两个 seed 窗口） | 中位 **12** 回合 · 场均玩家受击 **13.92 / 14.21** 次（**1.15 / 1.18 次每回合**）· 胜 81.00% / 78.40% | 中位 **11** 回合 · 场均受击 **8.02 / 7.90** 次（**0.72 / 0.71 次每回合**）· 胜 60.80% / 63.40% |
| 于是这一格奖励什么 | `flat_reduction`（**玄武重甲**） | `reflect_bp`（**反震战袍**） |

**两格打得一样久（12 vs 11 回合），挨的下数差 1.75 倍，而每下的量级反过来。** 这就是那个连续量。

### 3.4 逐下的算术（这一节是「为什么」，不是「调出来的」）

`DamagePipeline.resolve`：`mitig = eff_defense`（非 physical **整除 2**）→
`raw = power + eff_attack − mitig − flat_reduction` → …… → `× DAMAGE_SCALE_BP(2000)`。

**乱葬岗**（`liuye_feidao` power 60 + atk 6 = **66**，physical）：

| 装备 | `eff_defense` | mitig | flat | raw | ×0.2 |
|---|---:|---:|---:|---:|---:|
| 零装备 | 12 | 12 | 0 | 54 | 10.8 |
| 反震战袍 | 21 | 21 | 0 | 45 | 9.0 |
| **玄武重甲** | 26 | 26 | **10** | **30** | **6.0** |

**石佛崖**（寒潭掌 power 120 + atk 50 = **170** / 吸魂掌 60 + 50 = **110**，**internal → mitig 折半**）：

| 装备 | `eff_defense` | mitig（÷2） | flat | 寒潭掌 raw → ×0.2 | 吸魂掌 raw → ×0.2 |
|---|---:|---:|---:|---:|---:|
| 零装备 | 12 | 6 | 0 | 164 → 32.8 | 104 → 20.8 |
| 反震战袍 | 21 | 10 | 0 | 160 → 32.0 | 100 → 20.0 |
| **玄武重甲** | 26 | **13** | **10** | 147 → **29.4** | 87 → **17.4** |

> **两张表并读，本棒最硬的一句在这里**：
> **玄武重甲相对反震战袍的优势，在乱葬岗是每下 3.0 点，在石佛崖是每下 2.6 点 —— 几乎一样，而且与那一下多重无关**
> （它是 raw 尺度上的一个定值减法：乱葬岗 15 raw、石佛崖 13 raw）。
> **变的不是它，是「有几下」和「掉了多少血」**：
> 乱葬岗 13.92 下 × 3.0 ≈ 42 点，而反震能反弹的基数只有 37.97；
> 石佛崖 8.0 下 × 2.6 ≈ 21 点，而反震能反弹的基数是 53.40 —— **反弹拿走 50%，回敬进一个 130 血的对手身上。**
> 一个按**次数**计价，一个按**总额**计价。**排序翻转发生在两者的比值跨过 1 的那一刻，而那个比值是连续的。**

### 3.5 玩家在这两格前面各该带什么

| 你要去 | 该穿 | 为什么 | 代价 |
|---|---|---|---|
| **乱葬岗** | **玄武重甲**（rare，`def+14 spd−4` + 金刚不坏 `flat 10`） | 两个人不会武功、只是不肯走：14 下里每一下都被砍掉 15 raw | 慢 4 点（这一格恰好不在乎）；**在石佛崖要为此多挨 11 点、多 6~16pp 的力竭率** |
| **石佛崖** | **反震战袍**（rare，`def+9 spd−3` + 以彼之道 `reflect 5000`） | 一个石头人，每一下都是内伤：防御被折半，只有「掉多少还多少」还算数 | 少 5 点防、没有 flat；**在乱葬岗要为此多挨 33~36 点** |
| 两格都不确定 | **铁骨甲**（uncommon，`def+6` + 铁骨神功 `flat 6`） | 乱葬岗排第二（35.72 / 40.63）、石佛崖排第三（76.52 / 74.10） | 乱葬岗比最优件差 31 点，石佛崖比最优件差 23 点 |

**两件 rare 甲同槽（`armor`）、同一张掉表（`loot.qinghe.escort_scrap`）、权重都是 4/76。**
它们掉在**废弃镖局** —— 也就是第一个岔路口的其中一条臂上。**在那里挨的打，买的是往下走两条路各自要的那件甲。**

---

## 四、判据 ② 的实测（四个 CI 全贴）

### 4.1 口径

走**运行时全路径**（不是 `--sim`）：
`SkeletonGameState.new_game(s)` → `LtLootLedger.grant/equip → Reducer`（真装备）→
`SkeletonMain.world_battle_setup(enc_id, state, item_defs)`（**触发器解析** + 玩家覆盖 + `LtBuildAssembler.augment` 装备投影）
→ `SkeletonMain.battle_context`（全 lab 唯一的 `BattleSim.resolve` 调用点）→ `advance_after_battle`（hp 落盘）
→ `SkeletonGameState.player_hp`。
**每场景 n = 400 × 两个互不重叠窗口**（`1..400` / `1001..1400`），`new_game(s)` 的 `s` 逐场不同。
**配对**：两个装备集跑同一批 seed，逐场相减。**用的是既有 runner + 一次性探针，没有新造任何通用 harness。**

### 4.2 表一：判据 ② 要求的那一对（A = 反震战袍，B = 玄武重甲）

| 场景 | 窗口 | 配对 Δ（A − B） | 配对 95% CI | 同 / A 更好 / B 更好 | 判 |
|---|---|---:|---|---|---|
| 乱葬岗·盗尸贼 | `1..400` | **+33.51** | **[+31.53, +35.50]** | 39 / **0** / **361** | **玄武重甲更好** |
| 乱葬岗·盗尸贼 | `1001..1400` | **+36.36** | **[+34.42, +38.30]** | 24 / **0** / **376** | **玄武重甲更好** |
| 石佛崖·断臂罗汉 | `1..400` | **−11.93** | **[−14.07, −9.78]** | 37 / **239** / 124 | **反震战袍更好** |
| 石佛崖·断臂罗汉 | `1001..1400` | **−10.20** | **[−12.28, −8.12]** | 45 / **231** / 124 | **反震战袍更好** |

**四个 CI 全部严格不含 0，且两场景符号相反。**（Δ = 失血(A) − 失血(B)；负 = A 更好。）

⚠️ **两处 0 命中按 rule of three 报上界**：乱葬岗两个窗口里「反震战袍更好」的场数都是 **0/400**
→ 95% 上界 3/400 = **0.75%**。**这一格不是「均值上领先」，是压倒性**（361/400 与 376/400 场变好）。
石佛崖那一格则明显更接近刀锋：124/400 场里玄武反而更好 —— **CI 说得出方向，说不出「每一场都这样」，
这两件事本报告分开报。**

### 4.3 表二：绝对读数（期望失血 · 力竭率，n=400/窗口，起手 build、满血、单件装备）

| 装备 | 乱葬岗 `1..400` | 乱葬岗 `1001..1400` | 石佛崖 `1..400` | 石佛崖 `1001..1400` |
|---|---|---|---|---|
| 零装备 | 75.10 · 18.75% | 80.76 · 22.50% | 86.29 · 37.50% | 85.00 · 36.00% |
| 轻竹甲（`def+3 spd+1`） | 66.34 · 11.50% | 71.99 · 17.25% | 85.43 · 36.75% | 83.88 · 33.75% |
| 步龟软甲（`def+8 eva−2` + 避雷罡气） | 54.03 · 6.25% | 56.79 · 8.00% | 83.52 · 34.50% | 87.60 · 35.25% |
| 铁骨甲（`def+6` + flat 6） | 35.72 · 1.50% | 40.63 · 3.00% | 76.52 · 27.00% | 74.10 · 23.50% |
| **反震战袍**（`def+9 spd−3` + 反弹 50%） | 37.97 · 1.00% | 42.42 · **0.00%** | **53.40 · 0.50%** | **52.79 · 1.50%** |
| **玄武重甲**（`def+14 spd−4` + flat 10） | **4.46 · 0.00%** | **6.07 · 0.00%** | 65.32 · 17.75% | 62.99 · 11.50% |

**读法**：在乱葬岗，穿对甲把力竭率从 18.75%/22.50% 压到 **0**（两个窗口各 0/400 → rule of three 上界 0.75%）；
在石佛崖，穿**同一件**甲把力竭率从 0.50%/1.50%（穿对）抬到 17.75%/11.50%（穿错）。
**同一件甲、同一个玩家、两格之间是「几乎免疫」与「三成死亡率」两个方向。**

### 4.4 五件甲里只有这一对翻，而这不是缺陷，是本棒该说清的作用域

把五件甲两两配对扫一遍（读数即 §4.3），**只有「反震战袍 ↔ 玄武重甲」这一对在两格之间换序**：
铁骨甲 / 轻竹甲 / 步龟软甲对反震战袍在**两格都同向**（反震在石佛崖全赢、在乱葬岗与铁骨甲基本持平）。

**机制上本该如此，不是刀锋上的巧合**：这两格分开的是「按下数计价的减伤」与「按总额计价的反弹」，
而**全仓只有玄武重甲把 `flat_reduction` 堆到 10、只有反震战袍带 `reflect_bp`**（`item.curio.bagua_pan`
也带反弹但不同槽，不构成二选一）。铁骨甲的 flat 只有 6、且 `def` 比反震还低 3，
于是它在两格都是「差一点的第二名」而不是另一个方向。
**R-1 那一棒能给出三件甲同时翻，是因为它分开的是一个乘性抗性；本棒分开的是两个加性/比例机制，
可参与的内容天然只有两件。这是我该交回的一条内容缺口，不是把它说成「更稳」。**

---

## 五、既有读数复量（逐条）

### 5.1 出城第一步的无条件力竭风险：**派棒书引的数是陈旧事实**

派棒书写「Z3 把出城第一步的**无条件**力竭风险做到 3.25%/5.25%」。**那是 Z-3 的读数，S-2 之后已经过期**
（world_tile_lab STATUS 的 S-2 段原文记着：「同 Z-3 那两个 n=400 窗口是 3.25%→**6.25%** / 5.25%→**4.00%**」）。

本棒走运行时同一条路复量（`new_game(s)` → `travel:tile.qinghe.bamboo_road`，含约 70% 空步，零装备、起手 build）：

| 口径 | S-2 已发表 | **P-1 实测** | 判 |
|---|---|---|---|
| n=400，窗口 `1..400` / `1001..1400`，hp=0 占比 | 6.25% / 4.00% | **6.25% / 4.00%** | **逐位相同** |
| n=2000，窗口 `1..2000` / `5001..7000`，hp=0 占比 | 4.95% / 5.10% | **4.95% / 5.10%** | **逐位相同** |

顺带把整步的分布也贴出来（同一批样本）：
n=2000 窗口一 hp=0 **4.95%** · hp∈[1,119] **24.40%** · **hp=120（毫发无伤）70.65%**，期望失血 20.25；
窗口二 5.10% / 22.40% / 72.50%，期望失血 19.60。
**P-1 一分没动这一步**（竹林道的 `bandit_activity`、`encounter_tables`、那份模板都没碰）。

> ⚠️ **量纲提醒**（本仓付过代价的那一类）：4.95% 是**无条件**风险（含 70% 空步），
> §四那些 18.75%~37.50% 是**条件层**（已经打起来之后）。两者不可混用，
> 而两个新格的乘数（60% / 20%）本棒**没有**实测。

### 5.2 R-1 的四个 CI：**逐位复现**

见 §0.1。四个 CI 与十二个绝对读数全部逐位相同 —— **P-1 没有让 R-1 的任何一个数过期。**
机制上本该如此：P-1 一个字节都没改 `escort_ironclad` / `temple_thunder_guard` / 那两个 tile 的池子。

### 5.3 `INITIATIVE_FLIP_LEDGER`：**一条没变，而这是按谓词算出来的，不是运气**

派棒书预警「新增带 speed 的内容会让它红 —— 那是设计意图」。**本棒没有让它红。**
登记表判「某单位 raw speed **严格大于**对侧 raw 上限，**且对侧内容可达**的某条 speed 修正把它压到**不大于**」
（`_reachable_speed_mods` 只取**对侧 kit 槽位技能**能施加的修正，是 kit-aware 的）：

- **乱葬岗**：玩家 raw 14 > 敌方上限 8（严格大于 ✓）。敌方 kit `bailian_crossbow` 的唯一一招
  `liuye_feidao` **`effects: []`** → 对侧可达的 speed 修正**一条都没有** ✗ → 不入表。
  敌方 raw 8/7 ≤ 玩家 14 → 本来就不占先手，跳过。
- **石佛崖**：玩家 raw 14 > 敌方上限 6（✓）。敌方 kit 可达的唯一 speed 修正是寒潭掌的
  `status.chill`（`speed −2`，`reach 1`）→ 14−2 = **12，仍 > 6** ✗ → 不入表。

`SPEED_STATUS_CATALOG`（3 条）同样不变（本棒没碰 `data/statuses/`）。
**门是绿的，`test_encounter_setup.test_initiative_flip_ledger_matches_content` 收尾实测通过、仍是 5 条。**

**顺带交代装备通路**（T-1 §五-1 已声明登记表覆盖不到它，故这段是**报告级**声明而非门）：
两格的敌方顶速 8 / 6，而玩家有效速度的**下界**是 14 −4（玄武重甲，全目录最重）−2（chill）= **8**。
乱葬岗那格没有 chill，下界是 10 > 8；石佛崖那格 8 > 6。**五件甲没有任何一件能在这两格跨过速度边界。**

### 5.4 `--worldsim`：**两条既有 route 原样复现，golden hash 变了（照实点名）**

`--worldsim --seed 1 --days 30 --routes 清河镇:黑风寨山脚,清河镇:废弃镖局`（= WT6 那份留档的配方）：

| 项 | `reports/wt6_worldsim.md` 里的 | **P-1 实测** | 判 |
|---|---|---|---|
| route ①（清河镇→黑风寨山脚） | 7 天 · 经竹林道→破庙 · 事件 `bamboo_ambush@竹林道`, `blackwind_patrol@黑风寨山脚` | **逐字相同** | **不变** |
| route ②（清河镇→废弃镖局） | 4 天 · 经竹林道 · 无事件 | **逐字相同** | **不变** |
| `rng_cursors.world` | `-5768230409512393779`（world_tile STATUS 记的当前值） | **`-5768230409512393779`** | **逐位相同** |
| `final_hash` | `994e771881b88b87…`（WT6 原值，早已过期）→ S-2 时代实测 `8f9c6a4e3db912be…` → R-1 又改陈旧未复跑 | **`66683a787d189b876b0d76a0a5ae4de80fbd95032d47ef578506f22e95700ebe`** | **变了** |
| `initial_hash` | `449c4aec38e5d278…`（WT6 原值） | **`703fe2de03b1f76e4da95b042a96fdf2d97ac5968199e73fc8fc56c2a1b25b00`** | **变了** |

**哈希变是构造上必然的**：tile 内容整份进 `world.tiles` → 多两格就换指纹。
**而路径 / 天数 / 事件 / 世界流游标逐位不变，正是「两格都是叶子」这句话的实测证据。**
仓里没有任何测试钉那个 hash（实测 `grep` 过），故不红；**但那份留档的 golden 行仍然陈旧，见 §六。**

### 5.5 `--matrix --seed 1 --runs 120`：九断言与三不变量逐条同 verdict

| 项 | R-1 §4.6 发表的 | **P-1** |
|---|---|---|
| 格覆盖 | 9/36（44 批次） | **9/36（46 批次）** |
| 断言 #1..#8 | 全部通过 | **全部通过** |
| 断言 #9 | 实测 | 实测 |
| 不变量 ① | 1408/1408 | **1472/1472** |
| 不变量 ② | 114951/114951 | **121250/121250** |
| 不变量 ③ | 源码门 19 份 .gd + 5280/5280 | **源码门 19 份 .gd + 5520/5520** |

**唯一差异是样本量**（+2 批次 × 120 场 = +240 → 5520）。
断言 #4（1v3 对 1v1 每回合受击比）实测 **standoff 2.09/0.66 = 3.16×**、
#6（被围对照）**encircle_1v3 2.73 vs skirmish_1v3 2.09 = 1.30×** —— **与 U-1 那份矩阵逐字相同**。

> ⚠️ **这一格我踩过一次坑，而它是本棒实测出来的一个 harness 脆弱点，值得单独说**（§7.3）：
> 乱葬岗**首版是 1v3**，于是它**落进矩阵格 `1v3·normal·standoff·kill`**，
> 而 `SimAnalysis._find_cell` 取的是 `cells` 数组里**第一个** on-matrix 格（实测 = scenario 名字典序），
> `grave_robbers` < `skirmish_1v3` → **它顶替了 `skirmish_1v3` 成为那一格的代表**，
> 于是断言 #4 从 **3.16× 通过** 变成 **2.40× 未达**、断言 #6 的对照侧也换了人（1.30× → 1.71×）。
> **改成 1v2（= off-matrix，同 `bamboo_ambush` / `escort_*` / R-1 两格的先例）之后两条断言逐字回到 U-1 的值。**
> 现版本 `grave_robbers` off-matrix；**`stone_arhat` 是 1v1，仍然 on-matrix**，
> 但它落在已被覆盖的 `1v1·normal·standoff·kill` 上、且字典序排在 `duel_standoff` 之后 → 不夺代表位，
> 实测九断言三不变量全部同 verdict。**那是一个仍然存在的地雷，我把它记进 STATUS 而不是假装它不在。**

---

## 六、过期留档点名（逐份逐行）

1. **`reports/wt6_worldsim.md` 的 golden 行**：`initial_hash` / `final_hash` 两行。
   它在 D-12 就被记为过期（`LAW_HEAT_DECAY_PER_DAY` 改动）、S-2 时代实测为 `8f9c6a4e3db912be…`、
   **R-1 又把它推远一格且没复跑**。**P-1 再推一格，当前实测见 §5.4。**
   修法是把那份留档按 §5.4 的命令整份重产（它还有 `--routes` 之外的段落），**本棒没做**：那份留档的
   作用域声明不在本棒 owns。
2. **`reports/r1_the_second_knob.md` §2.4 / §七-3 的两处「44 份 fixture」**：
   本棒把 fixture 数推到 **46**，且把其中「`damage_type: internal` 在敌方侧零活样本」这条**推翻了**
   （R-1 原文：「44 份 fixture（含本棒新增两份）的敌方 kit 里没有任何一招是 `internal`」）。
   **R-1 §七-3 那张表的 `damage_type` 行「一档 → `INTERNAL_DEFENSE_DIV` 从未生效」现在为假。**
   `element` 那一行仍然成立（thunder 仍只有 R-1 那一份）。
3. **`godot/labs/combat_lab/STATUS.md` 的第二条 🔴**（「`damage_type: internal` 在敌方侧仍是零活样本」）：
   **本棒已在同文件里就地订正**（它在本棒 owns）。
4. **`docs/ids_and_tags.md:141` 那行 tile ×5 的括注**（「Manhattan 邻接连通链 `[5,5]-[6,5]-[7,5]-[8,5]` + `[6,6]` 支路」）
   现在只描述了**那 5 格**，不是整张图。**本棒没改那一行**（它对那 5 格仍然为真），
   新增的两格另起一行登记并写明了新形状。
5. **`reports/STAGE_REPORT_2026-07-31.md` §三「地图只有 5 格」**：本棒之后是 7 格。
   那份报告不在本棒 owns，**交派棒人**。
6. **`README.md:229` / `:730` 的「聚合报告 54 份」**：`reports/*.md` 实测已是 **56**
   （本报告 +1、并行棒 P2 的留档 +1）。**按棒书不自己同步，交派棒人。** 见 §8.1。

---

## 七、我不同意派棒人的几条

### 7.1 **最要紧的一条：我不同意「加格子」是当前最缺的东西 —— 而且这句话有量**

派棒书问：「如果你实测下来认为**加格子不是当前最缺的东西**（比如现有 5 格里就有格子玩家根本没理由去，
加新的只是稀释），照实说并给出你量到的东西。」**我量到的是另一件事，比那句话更硬：**

> **今天这个游戏里，逐格收益只有一条通道：`tile.loot_tables` → 搜刮。而它整条住在 `loot_lab/data/loot/**`，
> 不在本棒 owns。于是本棒能造出「这一格该带什么」，造不出「为什么要来这一格」。**

四条实测枚举（全量，不是抽查）：

| 候选收益通道 | 实测 | 判 |
|---|---|---|
| `tile.loot_tables` → 搜刮 | `SkeletonGameState.tile_loot_table_id` 取 `loot_tables[0]`，空 → `""` → 世界屏印「此地无可搜之物」 | ✅ **唯一活着的一条** |
| `tile.resource_pools` | world_tile_lab STATUS 记「**零玩法消费者**」（外部评审记的），本棒复核仍无消费者 | ❌ |
| `tile.known_pois` / `hidden_pois` | `poi` 类别**无内容集**，`check_content` R2 至今 SKIP（本棒实测 7 处 SKIP） | ❌ |
| 犯案 | `crime_law_lab/data/crimes/` 全部 6 份的键集合逐份实读 = `{schema_version,id,display_name,wanted_delta,law_heat_delta,bounty_delta,tags}` —— **一个收益字段都没有** | ❌ |
| 打赢一场仗 | world_tile_lab STATUS「不要做」里明写：掉落与遭遇**没有**挂钩，且挂钩会造出「刷稳赢的仗刷掉落」 | ❌ |

**于是我面前只有三个选项，我选了第三个并把理由写在这里：**

- **(a) 给新格复制一张既有掉表** —— 我拒绝了。`escort_scrap` 是**四件甲的唯一来源**、
  `temple_relic` 是**全世界秘籍的唯一来源**，而搜刮是「每格每天一次」、推进天数唯一的办法是出行：
  **在乱葬岗挂 `escort_scrap` = 玩家在废镖局↔乱葬岗之间来回走，四天里刷两次四件甲的掉表**（今天是一次）。
  那正是派棒书自己担心的「加新的只是稀释」。
- **(b) 新建一张 `loot.qinghe.*`** —— **越 owns**。它在 `loot_lab/data/loot/`。
- **(c) `loot_tables: []`，把这半件事原样交回** —— 我选的。

**所以本棒交的是「有分量的选择」的一半：代价那一半是实的（四个 CI），收益那一半今天等于零。**
理性玩家没有理由去这两格 —— **而这不是我调参调错了，是一个我碰不到的文件。**
下一棒只要在 `loot_lab/data/loot/` 加一张表（或把某几件既有 item 挪进一张新表）并把它写进这两格的
`loot_tables`，这两格立刻从「纯成本」变成「值不值得」。**那是一个文件的事，我把它写进两份 STATUS 的「下次建议」第一条。**

**同时我要否掉派棒书括号里那个假设**：「现有 5 格里就有格子玩家根本没理由去」—— **实测不成立**。
5 格全部有掉表，且各自是某样东西的唯一/最好来源（清河镇 market_common · 竹林道 bamboo_common ·
废弃镖局 escort_scrap = 四件甲唯一来源 · 破庙 temple_relic = 秘籍唯一来源 + boss · 黑风寨 blackwind_stash = 最好的武器表）。
**没有一格是多余的。稀释的风险不在既有 5 格，在我要不要给新格复制掉表 —— 而我没有。**

### 7.2 判据「至少一格不是标签匹配」与「屏上要印得出来」的冲突：**我做的这两格把冲突推回了一格，但没解决**

派棒书说 R2 指出这两条判据会打架（越是非标签的连续量，越只有模拟量得出来、屏上印不出来），
并说「你不必解决这个冲突，但要让下一棒有话可说」。**我的回答是一条可静态推导的量：**

> **「这一格有几个敌人」与「这一格的敌人打什么伤害类型」，都能从 `encounter.units[]` 静态读出来，
> 不需要 R2/S1 被卡住的那条链。**

R2 卡住的是「敌人会什么招 → 那招是什么属性」（战斗模板里敌人只记名字，不记招式）。
**但本棒这两格的区分度，其中一半根本不需要那条链**：
`units[side==enemy]` 的**条数**就是「一个人还是两个人」，而这正是「下数多还是每下重」的直接代理。
`--sim` 实测两格场均受击 13.92·14.21 vs 8.02·7.90 —— **敌人数 2 : 1，受击数 1.75 : 1。**

**所以下一棒可以在世界屏上说一句今天就能说的真话**：「**那边有两个人 / 那边有一个**」，
而不必说「那边打雷」。**它不精确**（数量不等于挨打次数，中间隔着 kit 的 cd 与 qi），
但它是**这一格的一个真实、可静态追、且与该带什么甲同向**的信号。
**另一半（内伤）仍然卡在 R2 那条链上，我没有绕过它。**

**而我要补一句不同意的**：派棒书说「哪怕答案是『靠打过一次记住』」。
**「打过一次记住」在今天这个树上是不成立的**，因为**记忆没有落点**：
`SkeletonGameState` 的 `STATE_KEYS` 里没有任何「这一格我打过什么」的字段，
tile 的 `visibility` 四档也不承载遭遇内容。**要让玩家「记住」，得先有个地方给他记。**
那是 P2 那一棒在做的事，我只是指出它不是免费的。

### 7.3 判据 ④（`tools/**` 零新增）挡住的那条：**我这一棒被它咬了一口，而咬痕值得留档**

§5.5 那个坑的完整形状是：**一份新内容会不会顶掉某条既有跨格断言的「代表格」，
今天由 scenario 的文件名字典序决定。** `SimAnalysis._find_cell` 返回第一个匹配的 on-matrix 格，
而 `cells` 按 scenario 名排序 —— 于是 `grave_robbers`（g）排在 `skirmish_1v3`（s）前面，
一份**世界内容**就把一条**平衡断言**的载体换了人，而且**九道门里没有任何一道会告诉你**
（`--matrix` 不是门，它是报告；GUT 全绿、七道 Python 门全绿）。

**我按判据 ④ 没有去补一道门。** 我做的是三件事：
① 把乱葬岗改成 1v2（= off-matrix，与全部既有世界内容一致），让它根本不参与矩阵；
② 把「世界内容应当 off-matrix」这条**未被写下的惯例**写进 STATUS 与本报告；
③ 点名 `stone_arhat` 是**仍然存在的地雷**（1v1 on-matrix，今天靠字典序侥幸不夺位）。

**我同意判据 ④ 的意图，但要指出它这次的代价是具体的**：这条事实（「代表格由文件名决定」）
今天只活在这份 md 里，而**下一份 1v1 或 1v3 的世界内容只要名字排得靠前，就会静默换掉 #4/#6 的载体**。
**记进 STATUS「下次建议」，本棒不做。**

### 7.4 我自己这一棒最该被质疑的四处（先说在前面）

- **零装备在石佛崖是 37.50% / 36.00% 力竭，出既有带**（既有世界内容里最狠的是 `duel_rival` 的
  期望失血 88.74 与本棒复量的废镖局 23.50%）。**这是我知情选的**：石佛崖是第 6 天的死路支线、
  `bandit_activity` 只有 2000（每次进入 20% 才打）、且穿对甲力竭率是 0.50%/1.50%。
  **但它确实比每一格既有内容都更惩罚不穿甲的人，而我没有 policy 层的数来说明这是否过头。**
- **石佛崖那一对的 Δ 只有 −10 ~ −12，且 124/400 场里玄武反而更好。** CI 不跨 0，判据满足，
  但它比乱葬岗那格（0/400）**弱一个量级**。诚实说：**这一格是「方向明确的均值差」，不是「压倒性」。**
- **断臂罗汉的 `defense 52` 是全仓最高**（既有最高是 `boss_jingang` 的 16）。它是「石头人」的具象化，
  也是把玩家 DPS 压低、让反弹的相对价值升上来的**主要旋钮**。**这是一个我拍出来的数，不是从任何既有分布里推的。**
- **本棒没有量过「玩家真的会怎么选」**：没有 policy 层、没有 `--loopsim`、没有跨 build 扫描。
  §四全部是「已经打起来 + 单件装备 + 起手 build」这一个切面。

---

## 八、门与测试

### 8.1 九道门

| 命令 | exit |
|---|---|
| `python tools/check_gd.py` | **0**（126 文件 0 失败） |
| `python tools/check_rng.py` | **0**（124 文件 0 违规） |
| `python tools/check_lab_boundary.py` | **0**（63 文件 0 违规） |
| `python tools/check_content.py` | **0**（**222** 文件 0 违规，44 处 SKIP 与基线同构成） |
| `python tools/check_project.py` | **0**（未动 `project.godot`） |
| `python tools/check_docs.py` | **2 处不一致** ⚠️ 见下 |
| `python tools/check_status_freshness.py` | **0**（6 个 lab 全部落后 ≤ 1，阈值 2） |
| `godot --headless --path godot --import --quit` | **0** |
| GUT 全量 | **2218 / 2218 passing / 0 failing / 61 scripts / 22859 asserts** |

**`check_docs` 的两处红**：`README.md:229`（中文表）与 `README.md:730`（英文表）都写死 `54`，
实测 **56**。**那 +2 里只有一份是我的** —— 本报告，另一份是并行棒 P2 同期落的
`reports/p2_the_half_that_was_measured_not_modelled.md`（收尾 `git status` 实见）。
`README.md` 不在本棒 owns，棒书明说「门驱动数字不要自己同步」。**两行 54 → 56，交派棒人。**
（这是同一处第五次因新报告落盘而红；README 那一行自己带着注释声明它是**故意留成会腐烂的**。）

**⚠️ GUT 的 2218 不全是我的**：HEAD `e8da5b8` 实测 **2206** 条（逐文件 `git show` 数 `^func test_`）。
本棒 **+3**（都在 `test_world_encounter_trigger.gd`），**并行棒 P2 +9**
（`test_world_screen.gd` +7 · `test_world_encounter.gd` +2）。2206 + 3 + 9 = 2218 ✓。

**⚠️ 中途有过 2 条红，收尾时不是我修的**：加两个 tile 让
`test_game_state.gd:59` / `:263` 写死的「5 个 tile」当场红（那正是 S-2「下次建议 0a」点名的六处字面量之一）。
**收尾复跑时它们已经绿了 —— 因为 P2 在同一个工作树里把那两处改写成了关系式**
（现在读的是「磁盘上有几份 seed tile」）。**我没有碰那个文件，这一条记在这里以免被算成我的功劳。**

### 8.2 三条窄回归测试（随内容提交，判据 ④）

都在 `godot/tests/unit/test_world_encounter_trigger.gd`（本棒 owns），**没有新建任何跨 fixture 台账/registry/门**：

| 测试 | 钉什么 |
|---|---|
| `test_p1_opposite_direction_wiring_targets` | 两条 `enc.*` 各指向哪份 combat 模板（同 `test_d12_wiring_targets` / `test_y1_*` / `test_r1_*` 的分工），红字里带 §4.3 的读数与「1v2 = off-matrix」的理由 |
| `test_the_stone_arhat_actually_deals_internal_damage` | 断臂罗汉 kit 的**每一槽**都是 `damage_type: internal`。**没有它，把两招换成 `pudao_kan`（同为近战单体、power 同档，读数还挺像）会让「两格方向相反」的唯一机制来源静默消失，而上一条测试照样全绿**（同 R-1 的 `test_the_thunder_guard_actually_deals_thunder`） |
| `test_p1_new_tiles_are_leaves_and_the_old_forks_are_untouched` | **地图形状**：两个新格各自只有一个邻居且是声明的那一格（叶子 ⇒ 既有两点间 BFS 不改道）· 清河镇仍 1 邻居 · 竹林道仍 3 邻居 · 黑风寨仍是死路 · 破庙恰好是那三个邻居。变异钉写在注释里（挪到 `[6,4]` 或 `[7,6]` 各红一条） |

另有三处既有断言随内容同步（都在本棒 owns）：
`test_world_encounter_trigger.TILE_ENCOUNTER_WIRING`（+2 格）·
`test_seed_triggers_load`（9 → **11**）· `test_every_mounted_tile_really_fights` 的
`checked_entries`（8 → **10**）与「5 格里 4 格」→「7 格里 6 格」·
`test_encounter_setup.test_seed_content_loads`（44 → **46**）。

### 8.3 `check_status_freshness`

收尾实测 **exit 0**：6 个 lab，combat_lab / world_tile_lab / skeleton_lab / crime_law_lab / loot_lab 各落后 0，
core_lab 落后 1（阈值 2）。两份属于本棒的 STATUS 都已按「Session 结束三件套」覆盖式更新。

### 8.4 `tools/**` 零改动（判据 ④ 的机械复核）

`git status --porcelain -- tools` 与 `git diff --name-status e8da5b8 -- tools` **均为空**。
六份门自测复跑 **269 passed / OK**（`test_check_content` · `test_check_docs` · `test_check_lab_boundary` ·
`test_check_status_freshness` · `test_hooks`）。
**零新门 · 零新跨 fixture 台账/registry**；本棒新增的三条测试全部是**随内容提交的窄回归**，
都在 `test_world_encounter_trigger.gd` 里，且都只谈这两格。

---

## 九、复现

### 判据 ① / ④ 的复核命令（评审给的骨架，按本棒基线 `e8da5b8` 代入）

⚠️ **本棒不 commit**（棒书明令），故 `e8da5b8..HEAD` 是空区间；下面用「基线 → 工作树」的等价形式，
并另列 `git status --porcelain` 覆盖**未跟踪的新文件**（`git diff` 看不见它们，只看 diff 会漏掉全部 7 个新内容文件）。

```powershell
git diff --name-status e8da5b8 -- godot/labs/combat_lab/data godot/labs/world_tile_lab/data
git status --porcelain          -- godot/labs/combat_lab/data godot/labs/world_tile_lab/data
git diff --name-status e8da5b8 -- tools
git status --porcelain          -- tools
rg -n '"encounter_id"|"encounter_tables"' godot/labs/world_tile_lab/data
```

### 入库 harness

```powershell
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- --sim grave_robbers --seed 1    --runs 500 --out <abs.json>
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- --sim grave_robbers --seed 1001 --runs 500 --out <abs.json>
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- --sim stone_arhat    --seed 1    --runs 500 --out <abs.json>
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- --sim stone_arhat    --seed 1001 --runs 500 --out <abs.json>
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- --matrix --seed 1 --runs 120 --out <abs.json>
godot --headless --path godot -s res://labs/world_tile_lab/sim/world_sim_runner.gd -- --worldsim --seed 1 --days 30 `
  --routes tile.qinghe.town:tile.qinghe.blackwind_foothill,tile.qinghe.town:tile.qinghe.abandoned_escort --out <abs.json>
```

### 一次性探针（**刻意不入库、跑完已删**）

理由同 X4 §五 / Y-1 §十一 / Z-1 §八 / Z-3 §七 / W-2 §六 / S-2 §九 / R-1 §六。
放在 `godot/tests/unit/_p1_probe.gd` 跑（三条约束的交集，同 R-1 的 `_r1_probe.gd`）：
PostToolUse 编译门拒绝工程外的 `.gd`；`check_lab_boundary` 不扫 `godot/tests/`（脚本要 `preload` skeleton 的
`shot_runner`）；文件名不以 `test_` 开头 → GUT 不收集、`check_docs` 的「61 个测试文件」不受影响。

```gdscript
extends SceneTree
const SHOT := preload("res://labs/skeleton_lab/shot_runner.gd")

# —— §四（判据 ②）：走运行时全路径，逐 seed 重新 new_game
for s in range(1 + offset, n + 1 + offset):     # offset 0 / 1000 = 两个不重叠窗口
    var st := SHOT.injected_state({"seed": s, "owned": eq, "equip": eq}, item_defs, errors)
    st = SHOT.after_battle(st, "<enc.* 触发器 ID>", item_defs, errors)   # 内部走 world_battle_setup → battle_context
    记 120 - maxi(SkeletonGameState.player_hp(st), 0)

# —— §5.1（policy 层）：走真实出行，含约 70% 空步
for s in range(1 + offset, n + 1 + offset):
    var st := SHOT.injected_state({"seed": s, "steps": ["travel:tile.qinghe.bamboo_road"]}, item_defs, errors)
    记 hp == 0 / hp ∈ [1,119] / hp == hp_max 三档

# 配对：两个装备集跑同一批 seed，逐场相减 → Δ 均值 + 配对 95% CI（t≈1.96）+ 逐场「同/A 更好/B 更好」场数
# 调参轮用的是同一个探针的 `fast` 模式（每个装备集只 assemble 一次 + BattleSim.resolve(setup, s)），
# 它与全路径模式在同一份内容上给出同向同量级的读数（乱葬岗首版 1v3 两者分别 +33.2 / +29.05，石佛崖 −12.3 / −11.93）
```

### 验收

```powershell
python tools/check_gd.py ; python tools/check_rng.py ; python tools/check_lab_boundary.py
python tools/check_content.py ; python tools/check_project.py ; python tools/check_docs.py
python tools/check_status_freshness.py
godot --headless --path godot --import --quit
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit
```

---

## 十、报数纪律自查

| 要求 | 本报告怎么做的 |
|---|---|
| 分布性陈述必须报**样本数** | 每张表都带 n：§四 400/格·窗口，`--sim` 500/窗口，`--matrix` 120/格，§5.1 400 与 2000/窗口 |
| 必须报 **seed 的取法** | §一：`new_game(s)`（同时播 `next_seed`），s 逐场不同 → 互不相同的骰子，不是一颗骰子用 N 次 |
| **不许用少量共享 seed 的样本做分布陈述** | 一律两个**互不重叠**窗口（§四 `1..400`/`1001..1400`；§5.1 另加 n=2000 的 `1..2000`/`5001..7000`） |
| **0 命中报 rule of three 95% 上界** | 三处：§4.2 乱葬岗两个窗口「反震更好 0/400」→ 上界 0.75%（各窗口）；§4.3 玄武重甲在乱葬岗力竭 0/400 ×2 → 上界 0.75% |
| **策略/build 相关读数必须写成「某 build 下的」** | §一整节是作用域声明；每张表都带 build + 装备 + 遭遇 |
| **不许把条件概率当无条件风险** | §一末 + §5.1 末的量纲提醒：§四全是条件层，两个新格的 60%/20% 触发乘数**本棒没实测**，明写 |
| **引用别人报告的数字前先查它是不是陈旧事实** | §0.1 逐位复算 R-1 的 16 个读数；**§5.1 抓到派棒书引的「3.25%/5.25%」是 Z-3 的陈旧值**（S-2 之后为 6.25%/4.00%），并给出实测；§六逐份点名 6 处过期 |
| 均值精度要交代 | §4.2 每一格都给配对 95% CI **与逐场「同/A 更好/B 更好」场数**（后者说出了 CI 说不出的事：乱葬岗 0/400 vs 石佛崖 124/400，两格的「稳」差一个量级） |
| 改前/改后必须是同一把尺子 | §0.1：先复算 R-1 已发表读数，16 项逐位相同 |
| 自己造成的红不许推给别人 | §8.1：`check_docs` 那两处红是 54→56，**我只占 +1**，另一份是 P2 同期的留档，明写；**中途 2 条 GUT 红是我造成的**（加 tile → 「5 个 tile」字面量），并明写**修它的是 P2 不是我** |
| **「上限→可达」「都是 X→一致选了 X」「A 表答 B 问」三种量纲错自查** | ① §5.3 的「速度按构造无关」用的是**可达下界**（14−4−2 = 8）对**敌方顶速上界**（8 / 6），同量纲；② §3.2 说的是「敌方 kit 的 `damage_type` **唯一取值**是 physical = 没人写过 internal」，**没有**说成「一致的选择」；③ §5.3 是 **status 通路**（登记表的量纲），装备通路那一段单独标注为**报告级声明而非门**，不拿登记表答装备的问题 |
| **「全部/无一」的断言先跑全量点数** | §3.2 的「敌方 kit 全是 physical」是**全量枚举** 46 份 encounter × 全部 enemy 单位 × 全部槽位（不是抽查）；§7.1 的「crime 无收益字段」是**逐份实读 6 份**的键集合；§4.4 的「只有一对翻」是五件甲两两配对全扫 |
