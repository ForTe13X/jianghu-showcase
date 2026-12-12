<!-- 本文件的数字全部是当前代码树的真实产物（三条量测命令的原样读数）；正文为手写。 -->

> # 结论先行：**中等难度是造得出来的，而且已经挂到世界上了。**
>
> 两个新遭遇模板，**在起手 build 下**（`SkeletonGameState.PLAYER_LOADOUT` = `npc.qinghe.chen_yu`、
> 满血 120、零装备）期望失血分别是 **47.52** 与 **69.16**（各 1000 场，两个互不重叠的 seed 窗口；
> 95% CI **[44.88, 50.15]** 与 **[66.52, 71.80]** —— **两条区间整段落在 [20, 80] 内**）。
> 胜率 **87.30%** 与 **76.80%**：既不是 ~0 也不是 ~100%，**玩家会赢、但要付代价**。
>
> 它们挂在 `tile.qinghe.abandoned_escort`（废弃镖局）的 `encounter_tables` 上，
> **新增两条、不替换任何既有指向** → `reports/x4_waste_band_reachability.md` §二那张 2000 场表
> **一行都没有过期**（它是逐触发器的读数，我没动那 5 个触发器里的任何一个）。
>
> **两条改善轴都成立**（同一条运行时路径、同 400 个 run seed）：
> 换控制流 build 把 44.16/66.89 压到 **0.56/3.73**；刷废镖局那张掉表配一身装备压到 **19.25/21.57**；
> 连第 1 天就拿得到的零运气两件（老铁剑 + 青竹甲）也能压到 **39.55/47.15**。
>
> **一句必须带的口径**：「这两个遭遇是中等难度」这句话**只在起手 build、零装备下成立**。
> 换控制流 build 之后它们是无伤局。**没有「这个遭遇的难度」这种东西，只有「某 build 下的」。**

# Y-1 留档：世界上第一次有「打得赢、但要付代价」的仗（2026-07-30）

## 〇、产出条件

| 项 | 值 |
|---|---|
| HEAD | 量测跨 `339dea5`（X5c）~ `0f054cd`（**X6：归零后的最小可逆占位语义**）—— 见下一行 |
| 树上别人的改动 | **另一棒（X6）在本棒作业期间持有整个 `godot/labs/skeleton_lab/` 与 `test_game_state`/`test_skeleton_main`/`test_world_screen`，并在中途提交了 `0f054cd`。** 本棒的世界路径量测（§四/§五）**在 X6 提交前后各跑了一整遍 400×12 格，两次输出逐字节相同**（`diff` 无差异）—— 故本报告的每个数同时属于两棒的树。`--sim` 那一层只碰 combat_lab，与 skeleton 无交集。 |
| 本棒自己的改动 | 3 份 combat 遭遇模板 · 2 份 world_tile 触发器 · `abandoned_escort.json` 的 `encounter_tables`（追加两条）· `docs/ids_and_tags.md` · 两份 `STATUS.md` · 两个测试文件的计数/登记表（`test_encounter_setup` 39→42、`test_world_encounter_trigger` 装配表升成逐条表）。**`data/loadouts/`、`data/skills/`、`data/statuses/`、任何 `.gd` 生产代码：一个字没动。** |
| 引擎 | Godot 4.6.2-stable (official) |
| 量测工具 | ① `combat_lab/sim/sim_runner.gd --sim`（入库 harness）② 一次性 scratchpad SceneTree 脚本（**刻意不入库**，照 X4 §五先例；复现配方见 §十一） |
| 确定性 | `--sim` 每格前 32 个 seed 各二次 resolve 比对 `final_state_hash`，**全部一致**（不变量①）；`--matrix` 改动前后 9 断言 + 3 不变量 verdict **逐条不变**（§九） |

---

## 一、为什么这一棒存在：一个被推翻的论断留下的洞

仓库里曾有一条繁殖到九处的论断：「v1 的战斗没有中等难度，分布是双峰的」。
它已于 2026-07-29 被推翻（`53d1bcd`；证据在 `reports/x4_waste_band_reachability.md` 与
`reports/d12_encounter_wiring.md` §2 的订正框）—— **2000 场 policy-free 真实 resolve 里，
31.10% 的单场战果落在 `hp ∈ [1,90]`**，分布是连续的。

但推翻它之后剩下一件**成立的事实**，而那件事实本身就是一个洞：

> **在起手 build 下**，D-12 接线的四格期望失血是 **3.66 / 88.74 / 92.18 / 119.94** ——
> **`[20, 80]` 里一个模板都没有。**

这不是战斗系统的性质，是**内容采样**的性质：**没有人造过中间档模板。**
「没有人造过」不等于「造不出来」—— 本棒就是去把这句话验证掉。

---

## 二、造了什么，以及每个想让玩家做什么决定

三份新模板，全部 `topology.arena.standoff` · `objective: defeat` · `sweep_allowed: true` ·
**1v2**（`matchup ∉ MATRIX_MATCHUPS` → off-matrix，不占九断言矩阵格，同 `bamboo_ambush` /
`skirmish_config_*` 先例）。**敌方 loadout 全部复用既有内容**，零新 loadout/skill/status/tag。

### 1. `encounter.qinghe.escort_loot_split`「废镖局·分赃」（中等·轻档）

| 单位 | `character.id` | stats | loadout | roles |
|---|---|---|---|---|
| 玩家占位 | `npc.qinghe.chen_yu` | hp120 inner60 atk24 def12 spd14 eva8（= `PLAYER_SEED_STATS`） | `npc.qinghe.chen_yu` | — |
| 盗宝贼·甲 | `npc.qinghe.escort_looter_a` | hp55 inner25 atk15 def6 spd12 eva6 | `npc.qinghe.bailian_thug` | — |
| 盗宝贼·乙 | `npc.qinghe.escort_looter_b` | 同上 | `npc.qinghe.bailian_thug` | — |

**想让玩家做的决定：这一场值不值得嗑药 / 要不要先回镇。**
它是**全世界第一场「赢了也会疼」的仗**——之前玩家只见过两种仗：0 血（黑风寨 / 竹林道输）
或者几乎无伤（破庙 3.66）。两个盗宝贼各自很脆（55 血，起手 build 三四下就倒一个），
但**两个人同时出手**就把铁布衫那 3 张 40 点护盾（共 120）吃穿，剩下的直接落在血上。
`hp` 自 D-2 起跨场持久 → 这一场之后玩家手上多了一个真实的资源决策。

### 2. `encounter.qinghe.escort_chain_grab`「废镖局·锁链手擒拿」（中等·重档）

| 单位 | `character.id` | stats | loadout | roles |
|---|---|---|---|---|
| 玩家占位 | `npc.qinghe.chen_yu` | 同上 | `npc.qinghe.chen_yu` | — |
| 锁链手 | `npc.qinghe.escort_chain` | hp65 inner25 atk15 def7 spd12 eva6 | `npc.qinghe.bailian_controller` | **`["controller"]`** |
| 盗宝贼·乙 | `npc.qinghe.escort_looter_b` | hp55 inner25 atk15 def6 spd12 eva6 | `npc.qinghe.bailian_thug` | — |

**想让玩家做的决定：先砍哪一个。**
锁链手挂的是**既有** `bailian_controller` kit（擒拿手 `skill.grapple.qinna` → `status.cripple`
攻−3/速−2，8000bp 命中即施），它会反复把玩家削弱、把战斗拖长。
而**起手 build 的第 3 槽本来就是为它准备的**——`skill.hidden_weapon.liuye_feidao`
的目标规则是 `priority_controller`。这不是我推测的，是战报里的原话：

```
{"skill_id": "skill.hidden_weapon.liuye_feidao", "target_rule": "priority_controller",
 "rule_fire": [..., {"detail": "放行：priority_controller → chain", "outcome": "fired"}]}
```

**难度来源是机制，不是把血量往上加。** 对照实测（同 stats、同拓扑，只把锁链手换成普通教众
kit —— 无擒拿手、无 `controller` role；各 300 场 seed 1..300）：

| 敌方 kit | 胜率 | 期望失血 | 中位失血 | 胜时失血 |
|---|---|---|---|---|
| `bailian_controller`（擒拿手 → cripple） | **76.33%** | **66.88** | 70.0 | 50.41 |
| `bailian_thug`（无控制招） | 83.67% | 52.29 | 43.5 | 39.07 |

即 **cripple 这一条机制本身值 +14.6 期望失血 / −7.3pp 胜率**。

### 3. `encounter.qinghe.escort_chain_grab_control`「废镖局·锁链手擒拿·控制流」（换 build A/B 对照）

与 2 **逐字段相同**，只把玩家 `loadout_id` 换成 `npc.qinghe.chen_yu.control`
（= `BUILD_CHOICES[1]`，玩家参悟腐骨掌谱后**真能选**的 build）。
**刻意不挂进任何 tile** —— 它是平衡对照 fixture，不是世界内容，完全照
`skirmish_1v3` / `skirmish_control_1v3` 的先例（ST4b）。它存在的唯一理由是：
让「换 build 能明显改善」这句话**永久可用两条 `--sim` 命令复算**，而不是只活在本报告里。

---

## 三、实测表（`--sim`，入库 harness）

**样本与 seed 取法（逐条写明，不留含糊）**：
`sim_runner` 第 i 场用 `base_seed + i`。取 **两个互不重叠的窗口** `base_seed ∈ {1, 1001}`、
各 **500 场** → 每个模板 **1000 场互不相同的战斗骰子**。
**为什么要两个窗口**：本仓刚在「三张截图 `--seed` 全是 6 = 同一颗骰子被当成三次抽样」上付过代价
（X4 §二末）。一个窗口能给出均值，**只有第二个独立窗口能证明那个均值不是窗口的性质**。

**失血口径** = `120 − max(final_hp, 0)`，与 `SkeletonGameState._outcome_deltas` 落盘时的
`clampi(hp, 0, hp_max)` 同口径（不含 overkill），故与 D-12 §2 那张表**可逐行对比**。

### 3.1 起手 build（`npc.qinghe.chen_yu`）、满血、零装备

| 模板 | seed 窗口 | n | 胜 / 负 | 胜率 | 力竭率 | **期望失血** | 中位 | 胜时失血 | 中位回合 |
|---|---|---|---|---|---|---|---|---|---|
| `escort_loot_split` | 1..500 | 500 | 447 / 53 | 89.40% | 10.60% | **44.84** | 34 | 35.93 | 6 |
| `escort_loot_split` | 1001..1500 | 500 | 426 / 74 | 85.20% | 14.80% | **50.19** | 41 | 38.07 | 6 |
| `escort_loot_split` | **两窗口合并** | **1000** | 873 / 127 | **87.30%** | 12.70% | **47.52** | — | — | 6 |
| `escort_chain_grab` | 1..500 | 500 | 382 / 118 | 76.40% | 23.60% | **67.93** | 71 | 51.85 | 7 |
| `escort_chain_grab` | 1001..1500 | 500 | 386 / 114 | 77.20% | 22.80% | **70.39** | 73 | 55.74 | 7 |
| `escort_chain_grab` | **两窗口合并** | **1000** | 768 / 232 | **76.80%** | 23.20% | **69.16** | — | — | 7 |

**「稳定落在 [20,80]」这句话的精度**（合并窗口，均值的正态近似 95% 区间）：

| 模板 | n | 均值 | 样本 sd | 均值 SE | 95% CI | 整段 ⊂ [20,80]？ |
|---|---|---|---|---|---|---|
| `escort_loot_split` | 1000 | 47.52 | 42.53 | 1.345 | **[44.88, 50.15]** | ✅ |
| `escort_chain_grab` | 1000 | 69.16 | 42.59 | 1.347 | **[66.52, 71.80]** | ✅（上端 71.80 < 80） |

> **sd ≈ 42 比均值还大**，这不是噪声而是**结构**：单场结果是双峰的（赢了掉 30–55、输了掉 120），
> 期望值落在中间。**这正是「中等难度」在一个 6–7 回合的战斗里唯一可能的形态** ——
> 不要指望「每场都掉 45」，要读的是「大多数场次掉 30–55，一小部分场次输掉」。§十 第 3 条另有一段
> 说明这条限制有多硬。

**结局只有 win / lose 两种**（`{'win': 447, 'lose': 53}` / `{'win': 382, 'lose': 118}` …）：
零 `timeout`、零 `escape`、零 `error` → 胜率与力竭率互补，读数无第三类去处。

### 3.2 与 D-12 那张表并排（同 harness、同口径、同 `--seed 1` 窗口）

| 模板 | 敌阵 | 胜率 | **期望失血** | 落在 [20,80]？ |
|---|---|---|---|---|
| `duel_standoff`（破庙） | 1× 110hp | 100.0% | 3.66 | ✗ 太轻 |
| **`escort_loot_split`（本棒）** | **2× 55hp** | **89.4%** | **44.84** | **✅** |
| **`escort_chain_grab`（本棒）** | **锁链手 65hp + 55hp** | **76.4%** | **67.93** | **✅** |
| `duel_rival`（废镖局既有） | 1× 135hp 窄巷 | 72.2% | 88.74 | ✗ 太重 |
| `bamboo_ambush`（竹林道） | 2× 75hp | 53.6% | 92.18 | ✗ 太重 |
| `skirmish_1v3`（黑风寨） | 3× 75hp | 0.2% | 119.94 | ✗ 必输 |
| `encircle_1v3` | 3× 75hp 围捕 | 0.0% | 120.00 | ✗ 必输 |

前 5 行 + 后 2 行取自 `reports/d12_encounter_wiring.md` §2（seed 1..500，同 harness、同口径）。

---

## 四、世界路径复核：玩家真的碰得到，而且读数对得上

`--sim` 测的是模板；**它不证明玩家在游戏里会遇到这一场**。故另做一层，走**运行时那条路**：

```
state = SkeletonGameState.new_game(s)                     # 满血 120、起手 build、空行囊、未装备
after = <shot_runner.gd>.after_battle(state, enc, item_defs, errors)
      # = can_act 力竭闸 → SkeletonMain.world_battle_setup（触发器解析 + 玩家状态覆盖 + 装备投影
      #   + 世界叙事名）→ battle_context（全 lab 唯一的 BattleSim.resolve 调用点）
      #   → advance_after_battle（hp 落盘）
记 SkeletonGameState.player_hp(after)
```

**样本与 seed 取法**：每格 **400 个 run seed**，`s = 1..400`。
`new_game(s)` 把 `next_seed`（首战种子）也播成 `s` → **400 场互不相同的战斗掷骰**，
**不是**共享 seed。这与 X4 §二（B1）**逐字同一条路、同一个样本量**，故两张表可以互查。

### 4.1 起手 build、零装备（400 run seed）

| 格（触发器） | n | 活着 | **期望失血** | 中位 | `hp=0` | `hp∈[1,90]` | `hp∈[91,119]` | `hp=120` |
|---|---|---|---|---|---|---|---|---|
| **`enc.qinghe.escort_loot_split`（本棒）** | 400 | **89.25%** | **44.16** | 33 | 10.75% | 43.75% | 23.00% | 22.50% |
| **`enc.qinghe.escort_chain_grab`（本棒）** | 400 | **76.50%** | **66.89** | 70 | 23.50% | 50.00% | 15.25% | 11.25% |
| `enc.qinghe.escort_looter`（既有，对照） | 400 | 73.00% | 87.78 | 96 | **27.00%** | 68.50% | 3.25% | 1.25% |

### 4.2 harness 有效性自证：最后那一行与 X4 的表**逐位相同**

X4 §二那张 2000 场表里 `enc.qinghe.escort_looter` 那一行是
**胜 292 / 负 108**（= 73.00% / 27.00%）、`hp=0` **108 · 27.00%**、
`hp∈[91,119]` **13 · 3.25%**、`hp=120` **5 · 1.25%**。
本表最后一行：**73.00% / 27.00% / 3.25% / 1.25%** —— **四个数逐位相同。**

> 这不是巧合也不是我抄的：两次量测各自独立写的脚本、同一条 public 入口、同一批 400 个 run seed。
> **它证明的是本节这张新表与 X4 那张旧表处在同一个口径里**，可以直接并排读。
>
> **顺带成了一条 X6 的旁证**：整张表（12 格 × 400 场）在 X6 提交 `0f054cd`
> （「归零后的最小可逆占位语义」）**之前与之后各跑一遍，输出逐字节相同**。
> 即 X6 那一棒**没有改变「打一场世界遭遇会把玩家打成什么样」**——
> 合理的（它改的是 hp 归零**之后**玩家能做什么，不是这一场怎么打），但值得有一条实测而不是推理。

### 4.3 `--sim` 与世界路径的读数一致（不是两个不同的东西）

| 模板 | `--sim`（1000 场，两窗口） | 世界路径（400 run seed） | 差 |
|---|---|---|---|
| `escort_loot_split` | 47.52 | 44.16 | 3.4（在 SE 1.35 的 2.5 倍内，两者 seed 集合不同） |
| `escort_chain_grab` | 69.16 | 66.89 | 2.3 |
| `duel_rival` / `escort_looter` | 88.74（D-12） | 87.78 | 1.0 |

**为什么本来就该一致**：`SkeletonWorldEncounter.assemble` 用 GameState 玩家覆盖模板玩家占位，
而我把模板占位写成了**逐字段等于** `PLAYER_SEED_STATS` + `PLAYER_LOADOUT`
→ 覆盖前后逐位相同（D-12 §1 的零偏差判据）。差值来自 seed 集合不同，不来自路径不同。

---

## 五、两条改善轴：换 build / 带装备（都走真实路径，同 400 个 run seed）

「中等难度」有意义的前提是**它可以被玩家的准备改善**——否则它只是个数值更小的必输仗。
两条轴都用**真实入口**注入，不手搓 state：
装备走 `LtLootLedger.grant/equip → Reducer`（`shot_runner.injected_state`，与截图工具同一条路），
换 build 走 `LtLootLedger.learn → SkeletonGameState.set_loadout`（**吃 G1 门限**：不参悟秘籍改不了）。

| 玩家配置 | `escort_loot_split` | `escort_chain_grab` | `escort_looter`（对照） |
|---|---|---|---|
| 起手 build · 零装备 | 44.16（活 89.25%） | 66.89（活 76.50%） | 87.78（活 73.00%） |
| **+ 零运气两件**（老铁剑 atk+8/spd−1 + 青竹甲 def+3/spd+1） | **39.55**（活 91.75%） | **47.15**（活 87.25%） | 70.56（活 86.50%） |
| **+ 刷废镖局那张掉表**（流风刀 atk+14/spd+1 · 铁骨甲 def+6+铁骨身 · 柳叶飞刀 atk+6/spd+2） | **19.25**（活 97.00%） | **21.57**（活 97.00%） | 40.57（活 97.25%） |
| **换控制流 build**（腐骨掌谱 → `chen_yu.control`，零装备） | **0.56**（活 100%） | **3.73**（活 99.75%） | 3.93（活 100%） |

**三件事从这张表里读得出来**：

1. **装备明显有用，而且对越疼的仗越有用**：零运气两件在轻档只省 10%（44.16→39.55），
   在重档省 **29%**（66.89→47.15）—— 因为 def+3 直接削掉每一次挨打的量，而重档挨打次数多。
   **零运气**这三个字是认真的：老铁剑是废镖局与市集掉表的 `guaranteed`、
   青竹甲是竹林道掉表的 `guaranteed`，第 1 天搜两次就有，不掷骰。
2. **刷这一格自己的掉表能把中等档打成轻伤档**（19.25 / 21.57）——
   「为了打得过一个地点去刷一个地点」这句 charter 在**装备**这根轴上第一次有了非 boss 的载体
   （此前只有 boss × 雷音拳谱那一条）。
3. **换控制流 build 是数量级的改善**（0.56 / 3.73），**但它不是免费的**：
   腐骨掌谱只在破庙 `loot.qinghe.temple_relic` 掉，掉率 4/49 权重。
   **这也顺带说明「中等难度」这个读数的作用域有多窄** —— 见 §十 第 1 条。

**0 命中的格照 rule of three 报上界，不写「不可能」**：
`escort_loot_split · 换控制流 build` 与 `escort_looter · 换控制流 build` 两格
`hp=0` 都是 **0/400** → **95% 上界 3/400 = 0.75%**。
不是「换了控制流不可能死」，是「400 场没见过，真实概率的 95% 上界是 0.75%」。

---

## 六、接线：改了什么，哪些既有读数没有过期，哪些账变了

### 6.1 做法 = **往既有 tile 追加两条触发器**（新增，不替换）

```diff
 godot/labs/world_tile_lab/data/tiles/abandoned_escort.json
-  "encounter_tables": ["enc.qinghe.escort_looter"],
+  "encounter_tables": ["enc.qinghe.escort_looter", "enc.qinghe.escort_loot_split", "enc.qinghe.escort_chain_grab"],
```

`TravelResolver._maybe_roll_event`：进入挂表的 tile 掷 `[1,10000]`，`roll <= bandit_activity`
即触发，**触发后从 `encounter_tables` 等权抽一项**。故废镖局那一格
（`bandit_activity: 2500` = 25%，**本棒未动**）现在是「25% 撞见三档之一，各 1/3」。

### 6.2 **X4 那张 2000 场表一行都没过期**

X4 §二的表是**逐触发器**的读数（每一行 = 一个 `enc.*` 打 400 场）。
本棒**没有改那 5 个触发器中任何一个的 `encounter_id`**，也没有改任何既有 combat 模板，
故那 5 行**逐位仍然成立** —— §4.2 拿其中一行原样复算过，四个数逐位相同。

**变了的是 tile 层的混合比**，而 X4 自己写明「合计那一行是未加权的……只当量级参考，不当期望值」。
新增两个触发器**给那张表加了两行**（§4.1 前两行就是按同一方法测的），不推翻任何一行。

同理 D-12 §2 那张模板表也没有一行过期（同样是逐模板读数）。

### 6.3 变了的账：废镖局这一格的每次进入代价

| 读数 | D-12 交回时 | 本棒之后 | 变化 |
|---|---|---|---|
| 三档等权的期望失血 | 88.74（只有一档） | (88.74 + 44.84 + 67.93)/3 = **67.17** | −24% |
| **每次进入的期望失血**（× 25%） | 22.18 | **16.79** | −24% |
| 每次进入的力竭率 | 7.0%（25% × 27.8%） | 25% × (27.8+10.6+23.6)/3 = **5.17%** | −26% |
| 竹林道↔废镖局环（4 天，装备 farm 环） | 49.84 → 每 2 天 24.92 | 27.65 + 16.79 = 44.44 → 每 2 天 **22.22** | −11% |

**D-12 §3 的设计意图保留**：「只为装备去的死路支线，代价该真疼」——
每 2 天 22.22 仍**远高于** D-4a 记的每 2 天恢复 ≈15（净负 −7.2，原为 −9.9）。
换来的是这一格从「28% 概率当场打死你的一次抛硬币」变成**三档梯度**，
而且那三档里有两档是「打得赢、但要付代价」。

### 6.4 为什么不挂在竹林道 / 破庙（两条被我否掉的方案，理由要留档）

- **竹林道（必经之路，最需要中等难度的那一格）**：`test_skeleton_main`
  `test_world_rng_cursor_persists_and_continues_across_reload` 是一条对**世界流游标**敏感的钉：
  它依赖「第 1 步在竹林道触发埋伏（游标 0→C_A）→ 第 3 步在 C_A 处**不**触发」。
  而 `RngStream.pick_weighted` 对**单项池零消费**、对多项池**多抽一次**（`items.size()==1` 直接
  返回，不 `next_int`）→ 往竹林道加第二条会让 C_A 变成 C_A′，第 3 步有约 30% 概率改判 →
  **那个文件是 X6 的，我不能去把它打红。**
- **破庙**：D-12 §3 明写「这一格必须能从第 1 天起、用起手 build、反复刷……它因此几乎不产生失血，
  **这是自觉的取舍**」——它是全世界唯一的秘籍来源 + boss 重试入口。
  给它配一场中等难度仗会把「刷四本秘籍」的成本整体抬起来，那是**推翻别人明写过的设计决策**，
  不在本棒范围。（顺带：`test_game_state` 也有一条走 竹林道→破庙 的游标钉，同属 X6。）
- 废镖局是**死路支线**（唯一邻居竹林道，无必经路线穿过）、**测试零覆盖**（全仓无一处 travel 到它）、
  且它的设计身份「为装备来、代价该疼」与「三档梯度」相容 —— 三条都满足，故选它。

---

## 七、这两个模板会不会污染九断言矩阵：`--matrix` 改动前后逐条比对

`--matrix` 扫 `data/encounters/` 全量，故新增模板会新增批次。改动前后各跑一次
（`--seed 1 --runs 120`，唯一变量 = 那 3 份新模板）：

| 项 | before（39 批次） | after（42 批次） |
|---|---|---|
| 格覆盖 | 9/36 | **9/36（不变）** |
| 断言 #1..#9 | 通过 ×8 + #9 实测 | **逐条相同** |
| 不变量 ①②③ | 全部通过 | **全部通过** |
| ① 抽检场数 | 1248 | 1344（= +3 格 × 32） |
| ② decision 事件 | 104674/104674 | 109985/109985 |
| ③ 报告指纹 | 4680/4680 | 5040/5040（= +3 × 120） |

**唯一的差异是样本量，9 个断言 verdict 与 3 个不变量 verdict 一字未变。**
机制上本该如此：三格的 cell key 是 `1v2·normal·standoff·kill` ×2 与 `1v2·control·standoff·kill`
—— `1v2 ∉ MATRIX_MATCHUPS{1v1,1v3,1v6}`、`control ∉ MATRIX_GRADES{normal,master}`
→ 全部 `on_matrix=false`；且三者**无 validation case** → 不进 Pareto、不进 #8 子检查
（`manifest_rearrange_role` 缺失即被 C9c 解耦门排除）。#7 按坐标分组时它们落
`1v2·standoff·kill·normal` 的 `naive` 槽（起手 build 每槽都用默认目标规则 → `config_naive=true`），
而该坐标组里没有 `serious` 成员（`skirmish_config_*` 走的是 `pair_id` 分组）→ 不成对、不参与判定。

---

## 八、门与测试（逐条 exit code）

| 命令 | exit | 说明 |
|---|---|---|
| `python tools/check_content.py` | **0** | 210 个内容文件、0 违规、44 处 SKIP（构成与改动前相同） |
| `python tools/check_gd.py` | **0** | 124 文件 0 失败 |
| `python tools/check_rng.py` | **0** | 122 文件 0 违规 |
| `python tools/check_lab_boundary.py` | **0** | 63 文件 0 违规 |
| `python tools/check_docs.py` | **1** | ⚠️ **红，且红因就是本文件**（`reports/*.md` 34 → 35）。**解开它要越权**——见 §八末 |
| `godot --headless --path godot --import --quit` | **0** | — |
| GUT 全量 | **0** | **61 scripts / 2127 tests / 2127 passing / 0 failing**（基线 2126，本棒 +1 条） |

**全量 GUT 的红清单：空。** 过程留档（诚实记账）：

1. **改动前基线**（同一棵树、含 X6 未提交的 skeleton 改动）：**61 / 2126 / 全绿，exit 0**。
2. 加完 3 份模板后第一次跑：**1 红** ——
   `test_encounter_setup.test_seed_content_loads`：`expected [42] to equal [39]`。
   **归属：本棒自己造成的**（那条断言钉死「恰好 39 个 seed encounter」，我加了 3 个）。
   它是 combat_lab 侧测试、`git status` 确认未被别人改着 → 我改了那一条计数 + 说明。
3. 修完再跑：**61 / 2127 / 全绿，exit 0**。

4. X6 中途提交 `0f054cd` 之后**再跑一遍**：仍 **61 / 2127 / 全绿，exit 0**。

**没有一条红落在 `test_game_state` / `test_skeleton_main` / `test_world_screen`（X6 的三个文件）上。**
本棒动过的两个测试文件（`test_encounter_setup` · `test_world_encounter_trigger`）**零红**。
**本棒动过的测试文件都不在 X6 的清单里**，动之前 `git status` 逐个确认过未被别人改着。

**缺字门（`test_font_coverage`）**：见 §十 第 2 条 —— 它**扫得到**我的 JSON，且已绿。

### `check_docs` 那个红，逐条交代（同 D-14 的先例，不含糊过去）

**实测过的事**：把本文件从 `reports/` 移出去再跑 `check_docs` → **exit 0 / 0 处不一致**；
移回来 → **exit 1 / 6 处不一致，6 处全部是同一件事**：文档写 `34 份聚合报告`、实测 `35`。

| 位置 | 原文 |
|---|---|
| `README.md:198` | `\| 聚合报告 \| 34 份（…）` |
| `README.md:393` | `- reports/ —— 34 份聚合报告。…` |
| `README.md:690` | `\| Aggregated reports \| 34 (…)`（英文段） |
| `README.md:918` | `- reports/ — 34 aggregated reports. …`（英文段） |
| `RUN_TESTS.md:106` | 门在讲**自己的语法示例**（`34 份聚合报告`） |
| `docs/EXEC_PLAN.md:562` | `reports/ 34 份带断言判定的聚合报告 + …` |

**为什么我不修**：`README.md` / `RUN_TESTS.md` / `docs/**` **都不在本棒的 owns 里**
（本棒 owns = `combat_lab/data/encounters/**` · `world_tile_lab/data/{encounter_triggers,tiles}/**` ·
`docs/ids_and_tags.md` · 两份 `STATUS.md` · `reports/y1_*.md`）。
这与 D-14 那一棒**同型同因**（见 `world_tile_lab/STATUS.md` 已知问题第三条：
「`check_docs` 现在是红的，由本棒的留档 md 造成，且解开它要越权」）。

**修法（一行改一个数，或换成不腐烂的写法）**：六处 `34` → `35`；
或按 `check_docs` 自己给的豁免写法改成下界（`30+ 份`）/ commit 锚点（`截至 <hash> 为 35`）。
**建议后者** —— 这个数已经在 D-14、本棒两次因为「有人留了一份档」而红，
它守的性质（「文档里的数字不许腐烂」）与「每棒都该留档」在结构上冲突。**已记两份 STATUS。**

`check_project.py` / `check_status_freshness.py` 不在任务书的收尾清单里；
其中 `check_project` 与本棒无关（未动 `project.godot`），
`check_status_freshness` 的读数见本棒交回时的 STATUS 更新。

---

## 九、报数纪律自查（本仓刚为此付过代价，逐条对照）

| 要求 | 本报告怎么做的 |
|---|---|
| 分布性陈述必须报**样本数** | 每张表都带 `n`；§三 500×2、§四~§五 400/格 |
| 必须报 **seed 的取法** | §三：`--sim` 第 i 场 = `base_seed+i`，两个不重叠窗口 {1, 1001}；§四：`new_game(s)`，s=1..400，`next_seed` 被播成 s → 逐场不同 |
| **不许用少量共享 seed 的样本做分布陈述** | §三特意用**两个独立窗口**互证；§四的 400 个 run seed 两两不同。**没有任何一行是「一颗骰子用在三个地方」** |
| **0 命中报 rule of three 95% 上界，不写「不可能」** | §五末：两格 `hp=0` 0/400 → 上界 0.75% |
| **策略/build 相关读数必须写成「某 build 下的」** | 每一处「期望失血」都带 build 与装备状态；§五整节是按配置分行的；结论先行段最后一句专门钉这件事 |
| 均值的精度要交代 | §3.1 第二张表给 sd / SE / 95% CI，并说明 sd > 均值是结构（双峰）不是噪声 |

---

## 十、我不同意派棒人的三条

### 1. 「设计并新增遭遇模板……期望失血稳定落在 [20,80]」这个判据本身是**欠定的**——我按它做了，但要指出它缺一个作用域

任务书要求的判据是「起手 build 打它，期望失血稳定落在 [20,80]」。我做到了（§三）。
但**这个判据没有说这个区间该在多少种玩家配置下成立**，而 §五那张表说明：
同一个模板在四种合法玩家配置下的期望失血是 **44.16 / 39.55 / 19.25 / 0.56**
—— 跨了两个数量级，其中两档已经掉出 [20,80]。

所以严格讲，我交回的不是「两个中等难度遭遇」，是
**「两个在起手 build + 零装备这一个配置点上落在 [20,80] 的遭遇」**。
这不是文字游戏：任务书自己的报数纪律第三条（「任何策略/build 相关的读数必须写成『某 build 下的』」）
适用于**判据本身**，而判据里没写。**如果将来有人引用「Y-1 造了两个中等难度遭遇」而不带
「起手 build、零装备」六个字，那句话就是错的**，错法与被推翻的「v1 没有中等难度」同型
（都是把一个有作用域的读数说成全称）。

### 2. 「`test_font_coverage` 只扫 `SkeletonBattleLog` 的 const 表和 `.tscn` 的 text 属性——它扫不到你的 JSON」——**这句是错的，它扫得到**

`godot/tests/unit/test_font_coverage.gd:34-35`：

```gdscript
## 扫这些目录下的全部 *.json 取 display_name（ids_and_tags：中文只进 display_name，故只需扫它）。
const DATA_DIRS := ["res://data", "res://labs"]
```

`_all_rendered_text()` 的第 ① 条扫描线就是「`data JSON 的 display_name`」，
递归遍历 `res://labs` 下全部 `*.json` 抓每一个 `display_name` 键
（`_walk`），**`labs/combat_lab/data/encounters/` 与 `labs/world_tile_lab/data/` 都在其中**。
而且它有扫描器自检：`assert_has(texts, "陈羽")` —— 那正是遭遇模板 JSON 里的
`display_name`，若 JSON 扫描线失效，这条断言先炸。

任务书那句话描述的是**门的另外两条扫描线**（②`.tscn` 的 `text`、③`SkeletonBattleLog`
的 const 表），漏了第 ① 条 —— 而第 ① 条恰好就是覆盖本棒的那一条。

**我仍然照保守做法办了**（不因为门有效就放开用字）：本棒 5 个新 `display_name`
（`废镖局·分赃` / `废镖局·锁链手擒拿` / `废镖局·锁链手擒拿·控制流` / `盗宝贼·甲` / `盗宝贼·乙`）
用的每一个汉字，**都在既有 288 个 `display_name` 已出现过的 312 字非 ASCII 集合里**（逐字溯源）：

| 字 | 既有出处（举一例） | 字 | 既有出处 |
|---|---|---|---|
| 废 / 镖 / 局 | `废弃镖局`（tile）、`废镖局盗宝贼`（触发器） | 擒 / 拿 | `擒拿手`（`skill.grapple.qinna`） |
| 分 | `配置区分度·朴素配置（L0 模板）` | 控 / 制 / 流 | `S5 Pareto·boss 格·控制流` |
| 赃 | `黑风寨窝赃`（`loot` 掉表） | 盗 / 宝 / 贼 | `废镖局盗宝贼` |
| 锁 | `白莲锁链手`（encircle_1v6 敌方） | 甲 | `六扇门捕快·甲`、`玄武重甲` |
| 链 | `控制链对照·朴素配置（…）` | 乙 | `白莲教众·乙` |
| 手 | `六扇门捕网手` | · (U+00B7) | `破庙·金刚尊者` 等 |

**验的方式是两条**：① 脚本提取全仓 `display_name` 字符集，核对新字是它的子集；
② **跑全量 GUT** —— `test_font_coverage.test_font_covers_every_display_name_char` 绿。
即：**零新字，而且门确实检查过它们。**

### 3. 「一个玩家碰不到的模板是孤儿内容（`check_content` 的 R8 就是抓这个的）」——**R8 抓不到 encounter，一条也抓不到**

`check_content` R8（反向覆盖 / `lint.coverage.required_referrers`）在全仓**只声明了两处**：
`item.*` ← `loot.*`（`loot_lab/data/schemas/item_def.schema.json`）与
`loot.*` ← `tile.*`（`loot_table_def.schema.json`）。
`encounter_setup.schema.json` 的 `lint` 段**没有 `coverage` 键**，`world_encounter_trigger.schema.json` 也没有。

而且这不是漏配，是 R8 自己文件头里**明写的保守决定**：

> 「**不**对 skill/status/mindlaw/encounter/arena/crime 等声明——那些链路更长
> （skill←loadout←encounter）或有代码侧调用者（sim_runner/shot_runner 按名字点 encounter），
> 『暂时没被用到』在开发期正常，纳入 = 训练所有人忽略这道门。」

**后果要说清楚**：本棒的 `escort_chain_grab_control`（换 build A/B fixture）**就是**一份
world-unreachable 的模板，而 `check_content` 对它 **exit 0**。
真正在守「挂在 tile 上的 `enc.*` 必须真能打起来」的**不是 R8，是 GUT**：
`test_world_encounter_trigger.test_every_mounted_tile_really_fights`
（本棒把它从「一格恰一条」升成「逐条走整池、且 `encounter_tables` 与登记表逐位含顺序相等」，
并加了一条 `checked_entries == 6` 的计数钉）。
**所以「碰得到」这件事今天靠的是一条 GUT 断言 + 一张手维护的登记表，没有 linter 在守。**
这条账我记进两份 STATUS 的「下次建议」，没有顺手加门 —— 加 R8 的 encounter 覆盖会立刻把
**36 份既有平衡测试模板全部报成孤儿**（它们本来就是），那正是 R8 文件头说的「训练所有人忽略这道门」。

---

## 十一、复现

### 入库 harness（两条命令拿到 §三全部数字）

```powershell
# 每个模板两个独立 seed 窗口
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --sim escort_loot_split --seed 1    --runs 500 --full --out <abs.json>
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --sim escort_loot_split --seed 1001 --runs 500 --full --out <abs.json>
# escort_chain_grab / escort_chain_grab_control 同上
# 矩阵前后比对（§七）
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- --matrix --seed 1 --runs 120 --out <abs.json>
```

失血从 `per_run[].final_state.units.player.hp` 算：`120 − max(hp, 0)`（`--full` 才有这个字段）。

### 世界路径（§四 / §五）—— 一次性 scratchpad SceneTree 脚本，**刻意不入库**

理由同 X4 §五：它调的全是既有 public 入口，把它变成第八个 harness 只会多一份要维护的东西。

```gdscript
const SHOT := preload("res://labs/skeleton_lab/shot_runner.gd")
# 一格 = 400 个 run seed
for s in range(1, 401):
    var errors: Array = []
    var state := SkeletonGameState.new_game(s)
    # ——（可选）装备轴：走真实 ledger→Reducer，不手搓 inventory
    state = SHOT.injected_state({"seed": s, "equip": [...], "learn": [...]}, item_defs, errors)
    # ——（可选）换 build 轴：吃 G1 门限（未参悟秘籍则 set_loadout 拒绝）
    state = SkeletonGameState.set_loadout(state, "npc.qinghe.chen_yu.control")
    var after := SHOT.after_battle(state, enc_id, item_defs, errors)   # 运行时同一条路
    记 SkeletonGameState.player_hp(after)
```

```powershell
godot --headless --path godot -s <脚本绝对路径> -- --runs 400
```

三套配置的物品清单（全部走 `--equip`，槽位取物品自己的 `equip_slot`）：

| 配置 | 物品 |
|---|---|
| 零运气两件 | `item.weapon.old_iron_sword` · `item.armor.qingzhu_jia` |
| 废镖局刷来的 | `item.weapon.liufeng_dao` · `item.armor.tiegu_jia` · `item.hidden_weapon.liuye_feidao` |
| 换控制流 build | `--learn item.manual.fugu_zhang_pu` → `set_loadout("npc.qinghe.chen_yu.control")` |

### 机制对照（§二 表：cripple 值多少）

把 `escort_chain_grab.json` 复制一份，只把锁链手的 `loadout_id` 换成
`npc.qinghe.bailian_thug` 并删掉 `roles`，跑 `--sim --seed 1 --runs 300 --full`，与原件比。
（本棒用的是临时探针文件，测完即删，未入库。）
