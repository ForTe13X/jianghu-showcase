<!-- Y-2 内容棒。仓库改动：5 份 combat 内容 JSON（4 新 1 改）+ 3 份测试文件（全部在 owns 内，零越界）。零 `.gd` 产品代码 · 零 `tools/` · 零 `docs/` · 零 `README.md` · 零 `skeleton_lab/`。 -->

# Y-2 留档：第三层只对穿甲的人存在（2026-08-01）

> # 结论先行（七句）
>
> **① X-2 的清单没错，X-2 的排序错了。** 剩下 4 个我逐个重判（§1.2 逐条给消费行 `文件:行号`），
> **4 个的消费分支今天全都活着、内容全都是零份**——X-2 数得对。
> 但它把 `effect.remove_status` 判成「剩下 7 个里最值钱的一个」并给了做法
> （给 breakout kit 加一招解穴），**我把那个做法原样跑了，它是一场 −36.34pp 的灾难**（§4）。
>
> **② 那条被否掉的路值一整节，因为它的失败是可以算出来的、而且没有一个价位能救。**
> 实测 `six_doors_pursuit`（六扇门追捕，真实世界遭遇，`objective: escape`），seed 1..300：
> 解索诀 **cd 2 / 4 / 8 / 不装** → 逃脱率 **20.33% / 32.00% / 41.33% / 56.67%**。
> **单调，没有拐点。** 原因不在定价：`ActionExecutor._stance_hidden_rows`（`action_executor.gd:120-129`）
> 把「挣脱」这一行**无条件置顶**，而内容层够不到它（`action_executor.gd:154-155` 显式把槽的
> `conditions` 丢成 `[]`）；真正堵住撤离的是 `PIN_THRESHOLD = 3`（`action_executor.gd:66`）——
> **解网不减邻接**，而那一格恰好正是 3 个敌人。实测解网后 `breakout_flee` 的 skip 理由
> 从 `immobilized` **306 次**整段换成 `no_escape_route`（「被 3 人邻接」）**160 次**。
> → **这个字段纯内容可兑现，兑现出来一定是负的。要正，得动 `.gd`。我没动，照实报。**
>
> **③ 兑现的是三个字段一条链：`mindlaw.on_turn_start` + `status.armor_pen_flat` + `effect.remove_status`。**
> 六扇门捕快（`npc.qinghe.six_doors_catcher`，挂在两份世界追捕遭遇上）换上
> **寻缝诀（每回合叠一层甲隙）→ 甲隙（`armor_pen_flat 8`/层 ×3 层）→ 卸甲手（摘掉重甲授予的
> `status.qinghe.jingang_bufang`，由 `target_has_status` 条件门锁死）**。
> 三个零件此前全仓零内容：6 门心法**没有一门**订阅 `on_turn_start`；24 份 StatusDef
> **没有一份**写过 `armor_pen_flat`（双载体只有 skill 那一半活着）；
> **`EV_STATUS_REMOVED` 从未被任何真实内容发出过。**
>
> **④ 玩家逐字看得见（真实 `--sim`，`armor_probe_plated` seed 7）：`raw` 三回合 90 → 98 → 106。**
> 同一记朴刀砍，同一个人挨，`atk_side` 恒 108，只有 `mitig` 在掉（18 → 10 → 2）。
> **穿着重甲的玩家一回合看着自己的甲被撬开 8 点。**
>
> **⑤ X-2 说它没量的那条曲线，量出来了，而且比它猜的更陡。**
> 同一份内容，只把 `armor_pen_flat` 从 0 调到 4 再到 8（每层，封顶 ×3），300 场期望失血：
> **裸身（def 12）93.55 → 101.87（+8.32）→ 103.14（+1.27）**；
> **披甲（def 26 + 金刚不坏）55.46 → 73.85（+18.38）→ 87.91（+14.06）**。
> **第三档的边际值：裸身 +1.27，披甲 +14.06 —— 11.1 倍。**
> X-2 原话是「把 14 调成 40，读数一个字不变」；实测在裸身那一侧它**几乎**说对了（+1.27 ≈ 噪声带），
> 在披甲那一侧它错得很远。**整份内容对裸身玩家值 9.59 点血，对披甲玩家值 37.21 点 —— 3.88 倍。**
>
> **⑥ 我动的那两格，是全仓 13 个世界遭遇里唯一两个没有人押着读数的。**
> STATUS 的「11 个世界遭遇今天没有一个是『空闲』的」数的是 `world_tile_lab` 那 11 个；
> U-3 已经指出正确分母是 **13**（另有 `crime_law_lab` 的两份追捕）。
> 我逐份查了引用这两格的 6 份留档（§6）：**S-1 引它们的敌方速度、T-1 引 chill 那条按构造不可达的登记、
> U-1 引增援数、U-3 引 objective、W-3 引 qi_regen、X-5 引敌方 hp** —— **没有一份押着它们的战斗读数。**
> 实测佐证：`--matrix` 改前 46 格 / 改后 48 格，**共有的 46 格里 44 格 results+turns+hits 逐位相同**，
> 变的只有那两格；**断言 #2 与 #5 的实测串逐字未变**。
>
> **⑦ 我剔掉了 `mindlaw.on_status_gained`，而这次的剔法与 X-2 剔 `on_crit_dealt` 不是同一类。**
> 那个是「有分支走不到」；这个**走得到**（4 套 world build 里 3 套会给敌人上 `status.chill`）。
> 我剔它的理由是**取舍**不是判据：chill 35% × cd 2 ≈ 一场一次、且它自己零后果
> （唯一效力 speed −2，而 `refresh_duration` 封在 1 层、全仓有一道门在守 speed 只有 `_act_order`
> 一个消费者）；换成 `stun` 就撞上 STATUS 明写的「不要做第二个一刀切」。**这句是判断，不是实测（未量）。**

---

## 〇、产出条件

| 项 | 值 |
|---|---|
| 基线 | 工作树 HEAD `736d80e`。⚠️ **全程有一个并行棒（Y-1）在改 `skeleton_lab/**` 与 4 份 skeleton 测试**，本棒一个字节都没碰那些文件 |
| 本棒改动 | **8 个文件，全部在 owns 内，零越界**：<br>新 `data/skills/xiejia_shou.json` · 新 `data/statuses/jiaxi.json` · 新 `data/mindlaws/xunfeng_jue.json` · 新 `data/encounters/armor_probe_bare.json` · 新 `data/encounters/armor_probe_plated.json` · 改 `data/loadouts/six_doors_catcher.json`（passive + 1 槽）<br>改 `godot/tests/unit/test_encounter_setup.gd`（+1 测试、46→48）· 改 `test_battle_assembler.gd`（19→20 / 6→7）· 改 `test_status_def.gd`（24→25） |
| 零改动（可跑判据） | `git status --porcelain tools/` → **空** · `git status --porcelain -- 'godot/labs/combat_lab/*.gd'` → **空** · `docs/**` / `README.md` / `skeleton_lab/**` / 其余 lab 全未动 |
| 方法 | 静态判读（逐行读源码）+ 真实 `--sim`（**37 批次 / 约 8,700 场**）+ `--matrix` **改前改后各一次**（46/48 批次、13,800/14,400 场） |
| 临时脚本 | 三个（`y2_hploss.py` 算失血/CI · `setarm.py`/`setarm2.py` 切变异臂），写在系统临时目录的 scratchpad，**不在仓库内**，配方见 §10 |
| ⚠️ 一处 owns 边界的说明 | X-2 曾因 `test_battle_assembler.gd:19` 的裸计数 `18` 越界改了一个数并报备。**本棒 owns 里就包含那份文件**，故 19→20 / 6→7 是分内改动，不是越界。派单方把 X-2 那条教训吸收进 owns 了 |

---

# 第一部分：我核过的路

## 一、A 阶段：重判剩下那 4 个

### 1.1 先说结论：X-2 的清单是对的

四个字段今天**消费分支全部活着、内容全部零份**，我逐个 grep 复核过，没有一个是 X-2 判错的。
（复核命令与实测输出见 §10。）

### 1.2 逐条：消费它的那一行，和今天零数据的原因

| # | 字段 / 值 | 消费它的那一行（我自己 grep 的） | 今天零数据的实测判据 | 我的处置 |
|---|---|---|---|---|
| 1 | `status.armor_pen_flat` | `battle_sim.gd:684` → `_eff_attacker_field`（`battle_sim.gd:711-724`，**skill 侧 + Σ 攻击方 status 侧**，`stack_scaling == "linear"` 时 ×stacks）→ `damage_pipeline.gd:156` `mitig = maxi(eff_defense − armor_pen_flat, 0)` | `grep -o '"armor_pen_flat"' data/statuses/*.json` → **0 命中**（24 份一份都没写过这个键） | **本棒兑现** |
| 2 | `effect.type = "remove_status"` | **两个**消费点，X-2 只点了后一个：<br>**(a)** `battle_sim.gd:852-860`（`_apply_one_effect` 的 `remove_status` 分支 → 发 `EV_STATUS_REMOVED`）；它的三条入口是 S13 招式效果（`battle_sim.gd:646-649`，施于**受击方**）、无伤 buff 出招（`battle_sim.gd:500-501`，施于**目标**）、被动效果（`battle_sim.gd:825-826`，施于**自己**）<br>**(b)** `action_executor.gd:160-168 _skill_cleanses_actor` → `ROW_BREAKOUT_CLEANSE`（`action_executor.gd:146-157`），**只在 breakout stance 下** | `grep -rn remove_status data/` → **0 命中**（19 份技能 + 24 份状态 + 6 门心法全无） | **本棒兑现（走 a）**<br>**(b) 实测判负，§4** |
| 3 | `mindlaw.trigger = "on_turn_start"` | `battle_sim.gd:190` `_fire_event_passives(state, ctx, "on_turn_start")`（主循环里每回合对每个 `_is_active` 单位发一次） | `grep -o '"trigger": "[^"]*"' data/mindlaws/*.json` → 6 门只用了 4 个触发器（`on_battle_start`×3 / `on_hp_below` / `on_hit_taken` / `on_kill`），**`on_turn_start` 零订阅** | **本棒兑现** |
| 4 | `mindlaw.trigger = "on_status_gained"` | `battle_sim.gd:922`（**仅新附着时**，合并叠层不发）+ `passive_resolver.gd:83-87`（`event.status == trigger_param` 带参匹配） | 同上，零订阅 | **剔除，§1.4** |

### 1.3 「玩家真的会看见」的逐条打分

判据沿用 X-2 的三条（不落展示层 · 今天已挂在世界地图上的某一格纯内容就能走到 · 走到之后玩家在战报事件流或终局 hp 上看得见）。

| 字段 | ① 不落展示层 | ② 今天走得到 | ③ 看得见 | 判 |
|---|:--:|:--:|:--:|---|
| `status.armor_pen_flat` | ✔ | ✔ | ✔ | **算 —— 本棒兑现**（§4.1 逐字读数） |
| `effect.remove_status`（S13 路径） | ✔ | ✔ | ✔ | **算 —— 本棒兑现** |
| `mindlaw.on_turn_start` | ✔ | ✔ | ✔ | **算 —— 本棒兑现** |
| `effect.remove_status`（breakout cleanse 路径） | ✔ | ✔ | ✔ **但方向是反的** | **实测判负，§4** |
| `mindlaw.on_status_gained` | ✔ | ✔ | ✔ | **剔除（取舍，非判据），§1.4** |

### 1.4 🔴 `on_status_gained`：这是第三类，不是 X-2 那两类中的任何一类

X-2 剔 `on_crit_dealt` 的理由是「**有分支，但走不到**」（敌方 `crit_chance_bp` 恒 0 → 不掷骰）。
`on_status_gained` **走得到**，我复核过：

**敌人今天能获得的状态，全集恰好两个**（逐条实测，`BUILD_CHOICES` 四套 world build 的槽位技能）：

| world build | 解锁条件 | 会给敌人上的状态 |
|---|---|---|
| `npc.qinghe.chen_yu`（起手） | 无条件 | `status.chill`（寒潭掌，35% / cd 2） |
| `npc.qinghe.chen_yu.control` | 腐骨掌谱 | `status.stun`（雷音拳）· `status.chill` |
| `npc.qinghe.chen_yu.oneshot` | 雷音拳谱 | **无** |
| `npc.qinghe.chen_yu.breakout_focus` | 寒潭掌谱 | `status.chill` |

于是 `on_status_gained` 的 `trigger_param` 今天只有这两个选择，而两个各有一条已知的障碍：

- **挂 `status.chill`**：它自己零后果 —— 唯一效力是 `speed −2`，而 `chill.stack_rule = refresh_duration`
  把它封在 1 层（T-1 实测 800 场共施加 413 次、**全部 stacks=1**），
  且全仓有一道门（`test_speed_is_a_pure_ordinal_single_consumer`）在守「speed 只有 `_act_order`
  一个消费者」。触发频率约**一场一次**（35% × cd 2 × 中位 6 回合）→ 挂在它上面的内容**约 1/3 的战斗里不出现**。
- **挂 `status.stun`**：只有秘籍解锁的控制流打得出；而「震不晕」这条失效面 V-2b 已经用
  `wangming_san` 的 `control_toughness` 做过一次，STATUS 的「不要做」里明写**不要做第二个一刀切**。

**⚠️ 这不是「不可兑现」，这是我的取舍**（同 X-2 §六.1 的自陈形状）。
把一门 `on_status_gained: status.chill → shield N` 挂在任何一个 `passive_id: ""` 的敌人身上，
今天就能跑起来、玩家也看得见那个盾。我判它**触发器是装饰**——同一份效果换成 `on_hit_taken`
触发更频繁、不依赖一个 35% 的骰子，而玩家看见的是效果不是触发器。
**这一句是判断不是实测（未量）**：我没有造两门同效果不同触发器的心法去量它们的可辨识度。
要做的人请从 §8-3 那条判据出发。

### 1.5 我动的那一格今天在给谁当对照（动手前的点名）

`docs/BACKLOG.md`:152 与 combat STATUS 都写着「11 个世界遭遇全部有主」。
**U-3 已经更正过分母：全世界 13 个 `enc.*`**（`world_tile_lab` 11 + `crime_law_lab` 2）。
我要动的正是被那句 11 漏掉的两个。

| 项 | 内容 |
|---|---|
| **这两格的主** | **没有人押着它们的战斗读数。** 逐份查了引用它们的 6 份留档：`s1`（敌方速度表）· `t1`（chill 18→14 那条**按构造不可达**的登记）· `u1`（含增援 fixture 计数）· `u3`（objective 枚举）· `w3`（qi_regen 表）· `x5`（敌方 hp roster）—— **六处全是静态属性，没有一处是胜率/失血/逃脱率。** |
| **为什么选它们** | ① 上面那条；② 它们是全仓仅有的两份 `objective: escape` 的**世界**遭遇，而穿甲的「拖久了甲被拆开」正是一条撤离时钟；③ `six_doors_pursuit_dragnet` 改前逃脱 **0/300** —— 玩家在那一格**没有任何反制手段**，值得有人去看一眼；④ 剩下 11 格全部有主，动任何一格都会弄脏别人的 CI（R-1 的 18 组押 `escort_ironclad`+`temple_thunder_guard`、V-2b/U-3/X-2 各押一格、`bamboo_ambush` 底下压着 9 条 skeleton 测试）。 |
| **我挪动了谁的读数** | 见 §6，逐条点名。 |
| **`stone_arhat` 的字典序地雷** | **没踩到，判据是结构性的**：`SimAnalysis._find_cell`（`sim_analysis.gd:1648-1655`）只在 `on_matrix` 格内配对，而 `on_matrix` 要求 `matchup ∈ {1v1,1v3,1v6}`（`sim_analysis.gd:725/779`）。本棒新增的两份 fixture **都是 1v2** → 结构上不可能进任何 `_find_cell` 配对。另有两条独立的结构理由：`_cross_assert_5` 要求 `stance == breakout`（我的探针是 `kill`）；`_cross_assert_7/8` 只认 `data/validation/` 里的 manifest 声明（我一份都没登记）。**实测佐证**：改前 46 格 / 改后 48 格，共有 46 格里 **44 格逐位相同**，#2/#5 的实测串**逐字未变**。 |

### 1.6 [20,80] 位置：我动的这两格**改前就不在带里**，而且这条带不该管它们

| 格 | 改前（合并 n=600） | 改后（合并 n=600） | 在 [20,80]？ |
|---|---|---|---|
| `six_doors_pursuit` | 期望失血 **101.64**，CI [100.23, 103.05] | **103.98**，CI [102.63, 105.33] | **改前改后都在带外** |
| `six_doors_pursuit_dragnet` | **120.00**（sd 0，300/300 被擒） | **120.00**（sd 0） | 同上，且钉在天花板 |

**为什么它不该被那条带管**：Y-1 的 [20,80] 是给「起手 build 打 `defeat` 类农场遭遇」定的中等难度带；
这两格是 1v3 / 1v6 的 `objective: escape` 追捕，判据是**逃脱率**不是失血。逐条报：

| 格 | 窗口 | 改前逃脱 | 改后逃脱 | 差 |
|---|---|---:|---:|---:|
| `six_doors_pursuit` | seed 1..300 | 56.67% | 48.33% | −8.34pp |
| `six_doors_pursuit` | seed 1001..1300 | 57.00% | 51.33% | −5.67pp |
| `six_doors_pursuit` | **合并 600** | **56.83%** | **49.83%** | **−7.00pp** |
| `six_doors_pursuit_dragnet` | 两窗口各 300 | 0.00% | 0.00% | **0.00pp** |

**两个窗口同向**，量级一致。**这是把一格改难了，方向与 EXEC_PLAN 记的「连续两棒把同一族格子改简单」相反。**

⚠️ **dragnet 那一格必须单独说一句：内容在那里生效了，可玩家看不见后果。**
`--matrix` 逐格 diff 显示它确实动了（中位 **4 → 3** 回合、玩家挨打总数 **4619 → 4393**），
但结局读数改前改后都是 **0/300 被擒**。**那一格的观察面贴在地板上** ——
在它上面加任何内容都测不出好坏。这条记进 §8。

---

## 二、B 阶段：逐文件意图

### 2.1 `data/statuses/jiaxi.json`（新）—— 双载体里 status 那一半的第一份内容

```json
{ "id": "status.qinghe.jiaxi", "display_name": "甲隙", "tags": ["armor_break"],
  "armor_pen_flat": 8, "max_stacks": 3, "stack_rule": "add_stacks", "stack_scaling": "linear" }
```

- **`armor_pen_flat: 8`** = 24 份 StatusDef 里第一个非零的该键。`_eff_attacker_field` 在
  `stack_scaling == "linear"` 时 **×stacks**（`battle_sim.gd:721-722`），故三层 = 24 点穿甲。
- **为什么是 8×3 而不是别的**：`mitig = max(eff_def − pen, 0)`。裸身玩家 def 12 → **两层就穿光，第三层值 0**；
  披甲玩家（玄武重甲 `def +14` → 26）→ **三层各值 8，第三层还剩 2 点没穿透**。
  **这个数是按「让第三层只对披甲的人存在」挑的，不是凑出来的**——它就是本棒要量的那条曲线的自变量。
- **`stack_rule: "add_stacks"`**（不刷时长）配 `duration: -1`（永久）：一场里只涨不掉，是一条**时钟**。
- **刻意没写 `stat_mods`**：加一个 speed 项会让「跨侧出手权翻转登记表」多出没人按过的行（§2.6）。

### 2.2 `data/mindlaws/xunfeng_jue.json`（新）—— 全仓第一门订阅 `on_turn_start` 的心法

```json
{ "id": "mindlaw.xunfeng_jue", "display_name": "寻缝诀", "tags": ["armor_break"],
  "trigger": "on_turn_start",
  "effects": [{"type": "apply_status", "status": "status.qinghe.jiaxi", "stacks": 1, "duration": -1, "chance": 10000}],
  "charges_per_battle": 3 }
```

- `battle_sim.gd:190` 每回合对每个活着的单位发一次这个事件，**6 门心法一门都没订过**。
- **`charges_per_battle: 3`**：⚠️ 与 X-2 §1.3 判死的 `skill.charges_per_battle` **不是同一个字段**——
  心法侧是真的（`passive_resolver.gd:62-67` 读、`battle_sim.gd:822` 按 `passive_id` 写）。
  它与 `max_stacks: 3` 构成双重封顶，两条独立。
- **`chance: 10000`**：`_apply_one_effect` 的 `if chance < BP_MAX` 守卫使它**不掷骰**
  （`battle_sim.gd:836-839`）→ 零 battle 流消耗，不给既有格引入 RNG 偏移。

### 2.3 `data/skills/xiejia_shou.json`（新）—— 全仓第一份带 `remove_status` 的内容

```json
{ "id": "skill.grapple.xiejia_shou", "display_name": "卸甲手", "school": "external",
  "tags": ["control", "armor_break"], "action_type": "attack",
  "cooldown": 3, "qi_cost": 8, "range": 1, "power": 60, "damage_type": "physical",
  "target_rules_allowed": ["nearest_enemy", "lowest_hp_enemy"], "target_rule_default": "nearest_enemy",
  "effects": [{"type": "remove_status", "status": "status.qinghe.jingang_bufang", "chance": 10000}] }
```

- **摘的是 `item.armor.xuanwu_zhongjia`（玄武重甲）授予的那条状态**（`grant_status_ids`）。
  它带 `flat_reduction 10` —— 而 `flat_reduction` 在 `damage_pipeline.gd:160-162` 落在**穿甲之后**，
  **穿甲吃不到它**。于是这一招与甲隙分工明确：甲隙削 `eff_defense`，卸甲手删那 10 点独立减伤。
- **`power: 60`（捕快自己的朴刀砍是 90）= 这一招的定价。** 出这一招 = 这一拍少打 30 点 power。
  **实测这条定价真的在做事**：变异 M6 把条件门拿掉之后，捕快对**裸身**玩家也甩这一招 →
  披甲玩家的失血反而**变少**（1938 → 1844，§5），因为它是一记更轻的攻击。
- **`tags` 复用已登记的 `control`/`armor_break`**：我第一版写了 `grapple`，
  **PostToolUse 的 `check_content` hook 当场 R3 报红**（`tag 'grapple' 未在 tag_registry 'combat' 域登记`）。
  **零新增 tag** 是这样保住的，不是我记性好。
- **刻意没写 `{"type": "damage"}`**：W-5 §3.3 把那条纯装饰 effect 列为最难辩护的一条，X-2 拒绝繁殖第 16 份，我照做。

### 2.4 `data/loadouts/six_doors_catcher.json`（改：+1 passive、+1 槽）

```json
{ "passive_id": "mindlaw.xunfeng_jue",
  "slots": [ {卸甲手, nearest_enemy, conditions:[target_has_status(status.qinghe.jingang_bufang)]},
             {朴刀砍, nearest_enemy} ] }
```

- **那条 `target_has_status` 条件是这份内容最要紧的一行。** 它是 C9a 落地的唯一条件 kind
  （`condition_rules.gd:84-92`），语义是「对已选目标集的布尔门」。
  对**没穿甲**的玩家它恒假 → 该槽 skip → **零 RNG 消耗、零 state 写入**
  → **终态 hash 逐位不变**（§5 的 D-1 钉，20/20 seed 实测相同）。
- 于是这一招的性质是结构性的：**对裸身玩家零行为，对披甲玩家致命。**
  这不是巧合，是那条条件门给的。
- 该 loadout 只被两份追捕遭遇 + 本棒两份探针引用（`grep -l six_doors_catcher data/encounters/*.json`），
  **改它不会溢出到任何别人的格**。

### 2.5 `data/encounters/armor_probe_{bare,plated}.json`（新两份）—— X-2 那条「未量」的量具

两份**只差玩家防御那一包**的单变量对照（standoff 1v2，敌方 = 两个捕快，用 dragnet 里那份真实 stats）：

| | 玩家 defense | 玩家 speed | 玩家 statuses |
|---|---:|---:|---|
| `armor_probe_bare` | **12** | 14 | 无 |
| `armor_probe_plated` | **26**（12 + 玄武重甲 `def 14`） | 14 | `status.qinghe.jingang_bufang`（重甲授予） |

- **⚠️ 我刻意没有把玄武重甲的 `speed −4` 也建进去，理由要写清楚，因为它不是懒。**
  第一版我建了（speed 10）。跑之前我按棒书查了「跨侧出手权翻转登记表」的重算逻辑
  （`test_encounter_setup._compute_initiative_flips`），**算出它会让登记表从 6 条涨到 8 条**：
  披甲玩家 speed 10 < 捕快 12，而玩家的寒潭掌 `chill −2` 把捕快压到 10 = 不快于 → 两个捕快各是一个开关。
  我改的是 fixture 不是登记表 —— **理由是单变量**（bare/plated 只应差防御那一包），
  **不是为了躲那道门**：证据就是我把那两条会出现的翻转在这里逐条写出来了。
  **代价我也说清楚**：真实的玄武重甲比我量的**更糟**（speed −4 让玩家从先手变后手），
  故 §3 那些数是**下界**，不是全貌。
- **1v2 = off-matrix 是结构判据**（§1.5），不是文件名字典序的运气。
- 敌方 `character.id` 与 dragnet 里的不同名（`npc.qinghe.armor_probe_catcher_{a,b}`），
  避免两份内容共用一个身份串。

### 2.6 `godot/tests/unit/*`（三份，全部在 owns 内）

- `test_encounter_setup.gd`：+1 测试 `test_y2_armor_pen_is_priced_on_the_armoured_player`
  （**随内容提交的窄回归测试**，四条牙见 §5），encounter 计数 46 → 48。
  **`INITIATIVE_FLIP_LEDGER` 与 `SPEED_STATUS_CATALOG` 一个字都没改** —— 甲隙没有 `stat_mods`，
  卸甲手不施加状态，两道门重算后仍是 6 条 / 3 条，实测全绿。
- `test_battle_assembler.gd`：skills 19 → 20、mindlaws 6 → 7（两处裸计数）。
- `test_status_def.gd`：statuses 24 → 25。

---

## 三、C 阶段：证明它到了玩家面前

### 3.1 战报里逐字读得出的三回合（真实 `--sim`，`armor_probe_plated` seed 7）

```
t1  passive  catcher_a  mindlaw.xunfeng_jue  on_turn_start
    status_applied  catcher_a  status.qinghe.jiaxi  stacks 1     ← 第一层甲隙
    hit      catcher_a → player  skill.grapple.xiejia_shou
    damage   13   raw[before 78  after 50]
    status_removed  player  status.qinghe.jingang_bufang  source: skill:skill.grapple.xiejia_shou
                                                              ↑ 全仓第一次发出这个事件
    hit      catcher_b → player  skill.blade.pudao_kan
    damage   27   raw[before 108 after  90]                    ← mitig 18（def 26 − pen 8）
t2  status_applied  catcher_a/b  status.qinghe.jiaxi  stacks 2
    damage   27   raw[before 108 after  98]                    ← mitig 10（26 − 16）
t3  status_applied  catcher_a/b  status.qinghe.jiaxi  stacks 3
    damage   31   raw[before 108 after 106]                    ← mitig  2（26 − 24）
```

**同一记朴刀砍、同一个人挨、`atk_side` 恒 108，`raw` 三回合 90 → 98 → 106。**
玩家看着自己的甲一回合被撬开 8 点。三个字段各出现一次：
`on_turn_start`（谁在发）· `armor_pen_flat`（撬开多少）· `remove_status`（把那层减伤直接摘了）。

### 3.2 X-2 那条曲线：穿甲的边际价值在哪一侧

自变量只有 `status.qinghe.jiaxi.armor_pen_flat` 一个（0 / 4 / 8 每层，封顶 ×3），
其余一字未改；两份 fixture 只差防御那一包；每格 300 场（seed 1..300）。

| `armor_pen_flat`/层（封顶） | 裸身 def 12 期望失血 | 边际 | 披甲 def 26 期望失血 | 边际 |
|---|---:|---:|---:|---:|
| 0（0） | 93.55 | — | 55.46 | — |
| 4（12） | 101.87 | **+8.32** | 73.85 | **+18.38** |
| 8（24） | 103.14 | **+1.27** | 87.91 | **+14.06** |

**读法（这就是 X-2 说它没量的那条）**：

- **裸身那一侧在第二档就饱和了**：def 12 被 12 点穿甲吃干净，第三档的边际值 **+1.27**
  ≈ 噪声带。**X-2 的「把 14 调成 40，读数一个字不变」在这一侧基本成立。**
- **披甲那一侧还在爬**：第三档仍值 **+14.06**。**两者相差 11.1 倍。**
- **护甲还剩多少价值**：`裸身失血 − 披甲失血` = 穿甲 0 时 **38.09**、穿甲 12 时 **28.02**、穿甲 24 时 **15.23**
  —— **重甲保住了 40% 的价值。**
  ⚠️ **它没有被打成负的**，而我第一版（带 `speed −4`）量到过负的（披甲比裸身**多**失血 6.87）。
  **那次翻转是速度那一维干的，不是穿甲干的。** 这条我改了 fixture 之后重量了一遍，
  **旧结论作废，不留在正文里冒充成果。**

### 3.3 整份内容对两种玩家分别值多少（300 场，seed 1..300）

| | 裸身 def 12 | 披甲 def 26 |
|---|---|---|
| **不装本棒内容**（M1） | 胜率 52.67% · 失血 93.55 | 胜率 90.33% · 失血 55.46 |
| **装上本棒内容**（M0） | 胜率 38.00% · 失血 **103.14** | 胜率 52.00% · 失血 **92.67** |
| 代价 | **+9.59 失血 / −14.67pp** | **+37.21 失血 / −38.33pp** |

**同一份内容对披甲玩家贵 3.88 倍。** 这是「护甲的对手」这句话的可跑形式。

### 3.4 `--matrix` 改前改后（各一次，`--seed 1 --runs 300`）

```
改前：46 批次 / 13800 场 · 断言 #1..#8 全部通过 · #9 实测
      不变量 1 通过（1472/1472）· 2 通过（302494/302494）· 3 通过（源码门 19 份 .gd · 13800/13800 指纹）
改后：48 批次 / 14400 场 · 断言 #1..#8 全部通过 · #9 实测
      不变量 1 通过（1536/1536）· 2 通过（312174/312174）· 3 通过（源码门 19 份 .gd · 14400/14400 指纹）
```

**逐格 diff（X-2 §六.6 自陈没做的那件事，本棒做了）**：共有的 46 格里 **44 格
`results` + `turns` + `hits` 逐位相同**，只有两格变：`six_doors_pursuit`（我改的）与
`six_doors_pursuit_dragnet`（我改的）。新增两格都是本棒的探针。

**两条被押着的断言逐字未变**：

```
#2  改前/改后 逐字相同：43.33%（130/300 脱离），载体 encircle_breakout_baseline（非 net-gated）
#5  改前/改后 逐字相同：集火(encircle_breakout_focus) 39.00% vs 默认(encircle_breakout_default) 7.33% = 差 +31.67pp
```

---

## 四、🔴 被实测判负的那条链：`remove_status` 走 breakout cleanse 是一条负收益的路

**X-2 §七.2 的原话**：

> **`effect.remove_status` 是剩下 7 个里最值钱的一个，因为它复活的不是一个数，是一整条决策行。**
> `ActionExecutor.ROW_BREAKOUT_CLEANSE`（`action_executor.gd:143-158`）从来没有在任何真实内容上触发过。

**我把它原样做了一遍，然后拆掉了。** 逐条报，因为这条负结果比我兑现的三条更值钱。

### 4.1 做法（与 X-2 的建议同型，换到世界可达的那份 kit 上）

新增 `skill.qigong.jiesuo_jue`（解索诀：`action_type: buff` · `target_rule: self` ·
`effects: [remove_status status.net]`），加进 `chen_yu_breakout` 与 `chen_yu_breakout_focus`
的第 4 槽（带 `target_has_status(status.net)` 条件）。
**两个 kit 都加**是为了让断言 #5 的两臂保持单变量（只差目标规则）。
载体选 `six_doors_pursuit` —— 它是**世界可达**的（`PURSUIT_PLAYER_LOADOUT =
npc.qinghe.chen_yu.breakout_focus`，`main.gd:32`），而 X-2 建议的 `encircle_breakout_*` 不是。

### 4.2 那条决策行真的复活了 —— 60 场跑出 166 次

| | 改前 60 场 | 加了解索诀 60 场 |
|---|---|---|
| `breakout_cleanse` 决策 | **0** | **166** |
| `status_removed` 事件 | **0** | **166** |
| `breakout_flee` 因 `immobilized` skip | **306** | **0** |
| `breakout_flee` 因 `no_escape_route` skip | 9 | **160** |
| 逃脱 | 31 | **8** |

**X-2 说的那件事成立了：那一行确实复活了。** 而玩家的处境**变差了 23 场**。

### 4.3 为什么，以及为什么没有一个价位能救

`no_escape_route` 那 160 条的 `detail` 逐条是同一句：**「被 3 人邻接（>=3 无法脱身）」**。

- `PIN_THRESHOLD = 3`（`action_executor.gd:66`），而 `six_doors_pursuit` 恰好 **3 个敌人**。
- 于是撤离有**两把锁**：网（`status.net` 的 `immobilize`）与邻接。
  **解索诀只开第一把**，而开它要花掉一整回合 —— 那一回合本该用来砍死一个人、把邻接降到 2。
- 改前玩家靠**砍死捕网手**同时解决两把锁（这正是断言 #5 的机制解释）；
  加了解穴招之后，`ROW_BREAKOUT_CLEANSE` 在 `_stance_hidden_rows`（`action_executor.gd:120-129`）里
  **无条件置顶**，把那一回合抢走了。
- **内容层够不到这个置顶**：`action_executor.gd:154-155` 构造 cleanse 行时把槽的
  `conditions` 显式丢成 `[]`。**你无法写一条「只在解完能跑得掉时才解」的内容。**

**四个价位实测**（`six_doors_pursuit`，seed 1..300，本棒其余内容全部关闭）：

| 解索诀 `cooldown` | 逃脱率 |
|---|---:|
| 2 | **20.33%**（61/300） |
| 4 | **32.00%**（96/300） |
| 8 | **41.33%**（124/300） |
| 不装（基线） | **56.67%**（170/300） |

**单调递增到基线，没有拐点。** 极限 cd → ∞ 就是基线。
**「解一次网」这个动作在今天的引擎里恒为负收益**，因为它花掉的一回合恒定值约 20 点输出
（`DAMAGE_SCALE_BP = 2000`），而它买到的东西（解开两把锁里的一把）在 pin ≥ 3 时值 0。

### 4.4 于是这个字段的正确判决

**`effect.remove_status` 纯内容可兑现（本棒的卸甲手就是），但它的 breakout cleanse 那条路不行 ——
不是价没定对，是那条路要动 `.gd`。**
可能的修法（**都是 `.gd`，不在本棒 owns，只记账**）：
让 `_stance_hidden_rows` 的 cleanse 行携带一条「解完之后 flee 行是否放得出」的前瞻，
或让它保留槽的 `conditions`。**核完发现非改引擎不可，我停手了，一个字节的 `.gd` 都没动。**

⚠️ **顺带纠正 X-2 一处**：它写「`ROW_BREAKOUT_CLEANSE` 的唯一触发条件」时把整个字段的价值
挂在了那一行上。实际上 `remove_status` 有**两个**消费点（§1.2），
**能用的是它没点名的那一个**（`battle_sim.gd:852` 经 S13 / buff / 被动三条入口）。

---

## 五、变异钉（双分母 + 逐条红字）

### 5.1 隔离分母（`-gselect=test_encounter_setup.gd`，本棒可归因的全部）

| 臂 | 改的是什么 | Tests | Failing | Asserts |
|---|---|---:|---:|---|
| **M0（收工态）** | — | 52 | **0** | 464/464 |
| **M1** | 捕快 kit 整个还原（无 passive、无卸甲手槽） | 52 | **1** | 455/464（**9 条红**） |
| **M2** | 只把 `jiaxi.armor_pen_flat` 归零 | 52 | **1** | 461/464（3 条） |
| **M3** | 只把捕快的 `passive_id` 清空 | 52 | **1** | 459/464（5 条） |
| **M4** | 只摘掉卸甲手那一槽 | 52 | **1** | 460/464（4 条） |
| **M5** | 只把 `jiaxi.stack_scaling` 改成 `none` | 52 | **1** | 463/464（1 条） |
| **M6** | 只拿掉卸甲手那一槽的 `target_has_status` 条件 | 52 | **1** | 461/464（3 条） |

### 5.2 全量分母（⚠️ 被并行棒污染，两次运行之间就变了一次）

| 运行 | 内容状态 | Scripts | Tests | Passing | **Failing** | Asserts | 红在哪 |
|---|---|---:|---:|---:|---:|---|---|
| ① | **M1（撤掉本棒内容）** | 61 | 2288 | 2280 | **8** | 23848/23881 | 全部在 `test_world_screen.gd`（脚程天数 / 秘籍占比），**Y-1 的** |
| ② | **收工态 M0** | 61 | **2288** | **2286** | **2** | 23877/23880 | 仍全部在 `test_world_screen.gd`（`1bp 也得看得见` / `秘籍权重` 占比取整），**Y-1 的** |

**⚠️ 两次运行之间 Y-1 重写了 `test_world_screen.gd`**（实测 mtime **08:35:20**，落在②的运行区间内），
所以 ①的 8 条与 ②的 2 条**不是同一批**。**全量分母在本棒手里变了两次，一次都不是我造成的。**
基线口径也已经不是棒书给的 2277：**Y-1 加了 10 条，我加了 1 条 → 2288。**
→ **本棒可归因的红：0。可归因的钉：隔离分母那 6 行。**

### 5.3 红字（每条都读得出玩家侧后果；六条全部以我写的断言消息失败，**没有一条以 "Unexpected Errors" 炸掉**）

**M1**（撤掉全部内容，9 条红，摘 3 条）：

> 前提①：`npc.qinghe.six_doors_catcher` 的 `passive_id` 必须是 `mindlaw.xunfeng_jue` —— 摘掉它，
> `battle_sim.gd:190` 每回合发的那个 `on_turn_start` 事件就**又回到零订阅**（6 门心法只订过 4 个触发器），
> 而玩家侧的后果是「拖得越久甲越不算数」这条时钟整段消失。实测 ''
>
> A：20 颗 seed 里 `status.qinghe.jiaxi` 的最高层数只到 **0**，没有一场累到封顶 3 ——
> **那就不是一条时钟**，玩家永远看不到「拖久了甲被拆光」这件事

**M2**（穿甲归零）：

> B：**穿甲对披甲玩家的效力必须严格大于对裸身玩家的效力。** 实测 披甲 **+0** / 裸身 **+0**。
> 两者相等 = 这份内容不是「护甲的对手」，只是一记无差别加伤 —— 而**无差别加伤会把
> 「要不要穿甲」这个选择继续留在「穿就对了」那一侧**，正是 STATUS 记着的玄武重甲支配问题。
> 机制来源：`mitig = max(eff_def − pen, 0)`（`damage_pipeline.gd:156`）对 def 12 的裸身玩家两层就封顶，
> 第三层值 0；对 def 26 的披甲玩家每一层都还在减

**M4**（摘掉卸甲手）：

> C：20 颗 seed 跑下来一次 `status_removed('status.qinghe.jingang_bufang')` 都没有 ——
> 那条 `remove_status` 没有走到过，`battle_sim.gd:852` 那个分支仍然是零活样本
>
> **D-2：对穿着甲的玩家，同一个开关必须让终态 hash 不同 —— 只断言 D-1 就是一条恒绿的门**
> （「三比三只证明我钉住了本来就想到的东西」）。两侧都逐位相同 = 卸甲手在任何人身上都不做事

**M5**（`stack_scaling: none`）：

> 前提②：`status.qinghe.jiaxi` 必须 `linear` 叠层 —— `none` 会让 `_eff_attacker_field` 忽略层数，
> 三层与一层等价，「每回合再撬开一道缝」变成一句空话。实测 'none'

**M6**（拿掉条件门，**本棒最意外的一条**）：

> D-1：对**没穿甲**的玩家，带不带卸甲手那一槽，20 颗 seed 的终态 hash 必须逐位相同 ——
> 这一半绿是**判据**不是运气：`target_has_status(...)` 恒假 → 该槽 skip → 零 RNG 消耗、零 state 写入。
> **20 of 20 indexes do not match.**
>
> C：拿掉卸甲手那一槽之后，披甲玩家的失血必须严格变少 —— 实测 带卸甲 **1844** / 拿掉 **1938**。

**M6 那条 C 的方向是反的，而那正是它要说的事**：把条件门拿掉之后，捕快会对所有人甩那一记
`power 60`（比自己的朴刀砍 90 还轻）→ **玩家反而挨得更少**。
**那条 `target_has_status` 不是装饰，它是这份内容不变成「白送减伤」的唯一原因。**

### 5.4 第四颗钉：我按 X-1 的纪律去找了，而它长成了两侧的形状

X-1 的原话是「**三比三只证明我钉住了我本来就想到的东西**」。
我的前三条牙（A 时钟 / B 曲线 / C 卸甲）都是我设计时就想到的。第四条不是：

**D 是一条两侧的钉** —— D-1 断言「对裸身玩家逐位相同」（这一半**由构造保证会绿**），
D-2 断言「对披甲玩家必须不同」。**只写 D-1 就是一条恒绿的门**；
只写 D-2 就抓不到 M6 那种「条件门被摘掉」的变异。
实测：**M4 打红 D-2、M6 打红 D-1** —— 两侧各自被不同的变异抓到过，两条都不是空转。

---

## 六、我挪动了谁的读数（逐条点名）

| 谁 | 它发表的 | 本棒实测 | 状态 |
|---|---|---|---|
| **`six_doors_pursuit` 的逃脱率** | 无人发表过（§1.5 逐份查过 6 份留档） | 56.83% → **49.83%**（合并 n=600） | **本棒是第一份押它的** |
| **`six_doors_pursuit_dragnet`** | 无人发表过 | 0.00% → **0.00%**（但中位 4→3 回合、玩家挨打 4619→4393） | 结局读数不动，过程读数动了 |
| **S-1 的敌方速度表**（`s1_*.md:83-84`） | netter 18 / crossbow 11 / catcher 11 | **一字未改**（我没动任何 speed） | 未挪 |
| **T-1 的出手权翻转登记表**（6 条） | `six_doors_pursuit` 的 chill 18→14 按构造不可达 | **重算仍是 6 条，门全绿** | 未挪 |
| **U-1 的含增援 fixture 计数**（6 份） | 含 `six_doors_pursuit_dragnet` | 未改任何 `wave` | 未挪 |
| **U-3 的 objective 枚举**（39 defeat + 7 escape） | ⚠️ **变成 41 defeat + 7 escape**（本棒两份探针都是 `defeat`） | 分母 46 → 48 | **挪了一个计数**，已同步 `test_encounter_setup` 的 46→48 |
| **W-3 的 qi_regen 表** | 追捕格 12 / 4,3,3 | 未改 | 未挪 |
| **X-5 的敌方 hp roster** | `six_doors_pursuit` = 3×55/70/70 | 未改 | 未挪 |
| **断言 #2 / #5** | 43.33% / +31.67pp | **逐字相同** | 未挪 |
| **其余 44 个矩阵格** | — | **results + turns + hits 逐位相同** | 未挪（实测，非静态论证） |

**我没有动的**：R-1 的 18 组（`escort_ironclad` / `temple_thunder_guard`）· V-2b 与 X-2 的
`escort_loot_split` · V-2b 的 `escort_chain_grab` 对照 · P-1 的 `grave_robbers` / `stone_arhat` ·
`bamboo_ambush`（底下压着 Z-1 记的那 9 条 skeleton 测试）· `duel_standoff`（#4 基线）·
`skirmish_1v3`（#4/#6）· `duel_rival`（菜单默认）· `pareto_boss_control`。

---

## 七、我最该被质疑的几处

1. **我兑现了 3 个、判负 1 个、剔除 1 个，而「剔除」那一个（`on_status_gained`）是取舍不是判据。**
   §1.4 那三条理由里，第三条（「触发器是装饰」）是**判断，我没量**。
   一门 `on_status_gained: status.chill → shield 40` 今天挂在任何一个 `passive_id: ""` 的敌人身上就能跑。
   **如果派单方认为「跑得起来」就算兑现，那我少做了一个。**
2. **我第一版的探针带着玄武重甲的 `speed −4`，量出了「重甲从 +19.33pp 变成 −10.67pp」这个更好看的结论，
   然后我把它作废了。** 作废的理由是那次翻转是速度干的、不是穿甲干的（bare/plated 差了两个变量）。
   **但「更好看的结论先出现、然后被我自己删掉」这件事本身值得被质疑** ——
   如果我没有先去查登记表的重算逻辑，我很可能就把那个数发出来了。
3. **`--sim` 探针的失血读数被天花板压着。** 两份探针的期望失血在 92–103 一带（上限 120），
   胜率 27%–90%，**均值主要由「死没死」决定**，穿甲的逐击效应被压缩。
   我同时报了胜率与失血，且 §3.1 给了不受天花板影响的逐击 `raw` 算术（90/98/106）——
   **但这三条加起来仍然不等于「我用了一个好量具」。** 一个 5–7 回合、双方都不速死的探针会更准。
4. **我挑 8×3 = 24 这个数，是按「让第三层只对披甲的人存在」倒推的。**
   我在 §2.1 明写了这一点，但它确实是**先有想要的形状、再选的数**。
   辩护是：那个形状本身就是这份内容的设计意图（护甲的对手），不是为了让读数好看。
   **判断权不在我。**
5. **dragnet 那一格我加了内容，而那一格测不出好坏。** 0/300 改前改后都是。
   我知道之后没有把内容从那一格撤走（撤不掉 —— 它与 `six_doors_pursuit` 共用同一份捕快 kit）。
   **于是我在一个观察面贴地板的格子上留了一份没人能验的内容。**
6. **§4 那条负结论只在一个载体上量过。** 四个价位都是 `six_doors_pursuit`（3 个敌人 = 恰好 `PIN_THRESHOLD`）。
   **在一份只有 2 个敌人的 net-gated breakout 格上，解索诀很可能是正收益** ——
   而全仓今天没有这样一格，我也没有造一格去证伪自己。**这是我这条结论最脆的一处。**
7. **「这两格没有人押读数」是我查 6 份留档 + 全量 GUT 得出的，不是有一道门在保证。**
   如果某个我没读到的地方（比如 `reviews/` 下的旧留档、或某份未提交的分析）押着它们，我不知道。
8. **全量分母我报了两次，两次都被 Y-1 污染，而我没有去和 Y-1 协调取一次干净的对照**
   （X-2 上一棒也是这么处理的，我沿用了同一个偷懒法）。
9. **`check_docs` 会因本文件红两处**（见 §9）。棒书明令不改 README，故留着。
10. **我没有跑 `--worldsim`，也没有验证追捕格在 skeleton 真实路径上的表现。**
    那条路径在 `skeleton_lab`（Y-1 持有）。**追捕的逃脱率 −7pp 对犯罪系统的后果（被擒率上升）我没量（未量）。**

---

# 第二部分：我认为该做的事

> 每一条要么带**可跑判据**，要么显式标 **（未量）**。

1. 🔴 **`ROW_BREAKOUT_CLEANSE` 要么给它一条前瞻、要么承认它是死的 —— 二选一，别留着。**
   **可跑判据（今天就能复现）**：给 `chen_yu_breakout{,_focus}` 各加一槽
   `action_type: buff` + `target_rule: self` + `effects:[remove_status status.net]`，
   `--sim six_doors_pursuit --seed 1 --runs 300` 的逃脱率就会从 **56.67%** 掉到
   **20.33%（cd 2）/ 32.00%（cd 4）/ 41.33%（cd 8）**。
   **修法是 `.gd`**：`ActionExecutor._stance_hidden_rows`（`action_executor.gd:120-129`）
   在插入 cleanse 行之前先问一句「解完之后 `_eval_flee` 放不放得出」（pin < `PIN_THRESHOLD` ∧ exit 可达），
   或者不要丢掉槽的 `conditions`（`action_executor.gd:154-155`）。
   **验收判据**：同一份内容加上之后逃脱率应当 **≥ 56.67%**；今天它一定更低。
2. 🔴 **`six_doors_pursuit_dragnet` 的观察面贴在地板上（0/300 逃脱），在那一格加任何内容都测不出好坏。**
   **可跑判据**：`--sim six_doors_pursuit_dragnet --seed 1 --runs 300` 与 `--seed 1001`，
   两个窗口都是 `escape 0 / lose 300`，期望失血 **120.00，sd = 0**。
   而它是玩家犯到 `notorious` 之后会撞上的那一格（`test_law_sim_pursuit.gd:123`）。
   **这不是内容问题**：1v6 + `PIN_THRESHOLD = 3` 让撤离在结构上不可能。
   要么降 pin 门槛、要么给增援波次留窗口、要么承认那一格的设计意图就是「被抓」并写进 SPEC。
3. 🟡 **`mindlaw.on_status_gained` 还欠一次实测才能判死。**
   **可跑判据**：造两门效果完全相同（如 `shield 40`）、只差 trigger（`on_status_gained: status.chill`
   vs `on_hit_taken`）的心法，各挂一份到同一个敌人上，`--sim` 两窗口比玩家侧读数与事件流。
   我的猜测是前者约一场触发一次、后者每次挨打都触发，**差异是频率而不是质地**——**（未量）**。
   若实测证明「条件反应」在战报里可辨识，那我 §1.4 的取舍就是错的，请照实推翻。
4. 🟡 **给 `status.armor_pen_flat` 补第二个载体，而且要挂在玩家那一侧。**
   **可跑判据**：今天 `grep -l armor_pen_flat data/statuses/*.json` 只命中 `jiaxi.json`（本棒），
   且它只挂在敌人身上。玩家侧没有任何穿甲来源 → **「敌人穿重甲」这类设计今天对玩家是无解的**
   （`stone_arhat` def 52、boss `jingang_bufang`）。一件带 `armor_pen_flat` 的装备或一门心法
   就能让「打乌龟」变成一个 build 选择。⚠️ 装备在 `loot_lab`，不在 combat_lab owns。
5. 🟡 **本棒的探针该被换成一个不撞天花板的量具。**
   **可跑判据**：`armor_probe_{bare,plated}` 现在的胜率跨度是 27%–90%、失血 55–103（上限 120），
   §7-3 说的压缩是真的。把两个捕快的 `attack` 从 18 降到 12、`hp` 从 75 降到 55 重跑，
   若曲线的形状（第三档边际 裸身 ≈ 0 / 披甲 ≈ 满额）不变，那本棒的结论就更稳；若变了，请以新读数为准。
6. 🟡 **STATUS 与 BACKLOG 里那句「11 个世界遭遇全部有主」该改成 13，并注明那两个是空的。**
   **可跑判据**：`SkeletonWorldEncounter.TRIGGER_DIRS` 是两个目录，
   `ls godot/labs/{world_tile_lab,crime_law_lab}/data/encounter_triggers/*.json` = 11 + 2。
   U-3 已经指出过这个分母错误，但那句 11 还留在 combat STATUS 的「已知问题」里。
   **本棒是第一个真的去用那两格的**，而它们确实是空的（§1.5）。
7. 🟡 **本棒新增 3 个 ID 需要登记进 `docs/ids_and_tags.md`（`docs/` 不在 owns，交回由派单方补）**，逐条见 §9。
8. 🟡 **`_cross_assert_5`/`_cross_assert_7` 没有 `on_matrix` 门，而 `_find_cell` 有。**
   **可跑判据**：`sim_analysis.gd:1648-1655`（`_find_cell`）显式检查 `bool(cell["on_matrix"])`；
   `_cross_assert_5`（约 :1019-1060）与 `_cross_assert_7` 的坐标分组**都不检查**。
   今天 `six_doors_pursuit` 与 `encircle_breakout_focus` 同坐标同 net-gated 同 focus，
   **靠文件名字典序（`e` < `s`）才没有夺走 #5 的 focus 位。**
   这与 P-1 记的 `stone_arhat` 是同一族地雷，只是长在另外两个函数里。
   ⚠️ **这是 `.gd`，本棒只记账不做。**

---

## 八、你（派单方）那几条我不同意

1. **「把剩下那 4 个里够得着的做掉」这句话里，「够得着」被默认成了「做了就是好事」。**
   `remove_status` 够得着（§4.2 实测那一行跑了 166 次），做了之后玩家的逃脱率掉了 36 个点。
   **「有分支 → 走得到 → 玩家看得见」这三条判据全过，而内容仍然是负的。**
   → 建议给判据加第四条：**兑现之后，那一格的读数要往你想要的方向动。**
   这条本棒是靠跑数据发现的，不是靠判据发现的。
2. **「优先设计成不需要新 ID/tag」这条我照做了（零新 tag），但保住它的不是我的自律，是 hook。**
   我第一版给卸甲手写了 `tags: ["grapple"]`，PostToolUse 的 `check_content` 当场 R3 报红。
   → **那条建议应该写成「新增 tag 会被 R3 挡住」而不是「优先不要」** —— 前者是事实，后者是期望。
3. **「报你要动那一格在 Y1 [20,80] 窗口里的当前位置与改后位置」对我这两格是范畴错误。**
   它们是 `objective: escape` 的 1v3/1v6 追捕，期望失血 101/120，**改前就在带外**，
   而它们的判据是逃脱率。我两个都报了（§1.6），但那条纪律**需要一句作用域**：
   「[20,80] 只管起手 build 打 `defeat` 类农场遭遇」。否则下一棒会像我一样先愣一下。
4. **「⚠️ 别并行跑第二个 godot」这条我遵守了，而它保护不了要保护的东西。**
   全量 GUT 的分母在我两次运行之间变了（Y-1 的 mtime 08:35:20 落在第二次运行区间内）。
   **我不跑第二个 godot，拦不住别人改我正在跑的那套测试。**
   → X-2 已经提过一次「并行期间全量分母不可信」；本棒是第二次实测，而且更糟
   （不是「红条数不可归因」，是**两次运行的红根本不是同一批**）。
   这已经够两次了，建议把「变异钉一律用 `-gselect` 隔离跑，全量只在收工报一次」写成硬约定。

---

## 九、需要登记的 ID（`docs/ids_and_tags.md`，本棒无权改）

| ID | 类型 | 建议备注 |
|---|---|---|
| `status.qinghe.jiaxi` | status | 甲隙（**Y-2**：`armor_pen_flat 8`/层 · `max_stacks 3` · `add_stacks` + `stack_scaling linear` = 全仓**第一份**写 `armor_pen_flat` 的 StatusDef，补上 DP2 §10.2 双载体里 status 那一半。由 `mindlaw.xunfeng_jue` 每回合叠一层，挂在 `npc.qinghe.six_doors_catcher` 身上）。tag 复用已登记 `armor_break`。 |
| `mindlaw.xunfeng_jue` | mindlaw | 寻缝诀（**Y-2**：`trigger: on_turn_start` = 全仓**第一门**订阅该触发器的心法（`battle_sim.gd:190` 此前零订阅）· `charges_per_battle 3` · 每回合给自己叠一层 `status.qinghe.jiaxi`）。⚠️ 心法侧的 `charges_per_battle` 是真的，与 X-2 §1.3 判死的 `skill.charges_per_battle` 不是同一个字段。 |
| `skill.grapple.xiejia_shou` | skill | 卸甲手（**Y-2**：单体近战 · power 60（捕快自己的朴刀砍是 90，差的 30 就是它的定价）· CD 3 · `effects: [remove_status status.qinghe.jingang_bufang]` = 全仓**第一份**带该 effect 的内容，`EV_STATUS_REMOVED` 首次被真实内容发出）。由槽内 `target_has_status` 条件锁在「目标真穿着重甲」上 → 对裸身玩家终态 hash 逐位不变。tag 复用 `control`/`armor_break`。 |
| — | — | **无新 tag**（`control` / `armor_break` 均已在 §2 combat 域登记） |
| — | — | **两份新 encounter**：`encounter.qinghe.armor_probe_bare` / `encounter.qinghe.armor_probe_plated`（平衡探针，非世界内容；1v2 故 off-matrix）。若 `ids_and_tags` 对 `encounter.*` 逐份登记，请一并补。 |

### `check_docs` 因本文件会红两处（棒书明令不许改 README）

收工前实测 `check_docs` 是 **0 处不一致**（`聚合报告 70 份`）。
**本文件落盘后 `reports/*.md` = 71**，于是 README 那两行（`:229` / `:730`）会各红一条
`文档写 70，实测 71`。**要改的就是这两行的 70 → 71。**
README 那一行自带的注释写着这个数字**故意会腐烂**（`tools/tests/test_check_docs.py` 的 D-20
回归钉靠它证明这道门看得见那张表），**所以这不是缺陷，是它设计好的行为** —— 但改它的人不是本棒。

---

## 十、复现

```powershell
# ── 九道门（收工实测）───────────────────────────────────────────────
python tools/check_gd.py                → 检查 125 个文件, 0 个失败
python tools/check_rng.py               → 扫描 123 个文件, 0 处违规
python tools/check_lab_boundary.py      → 扫描 63 个文件, 0 处违规
python tools/check_content.py           → 扫描 231 个内容文件, 0 处违规, 44 处引用跳过
python tools/check_project.py           → 校验 10 项, 0 项不符
python tools/check_status_freshness.py  → 6 个 lab，阈值 2，0 个超标
python tools/check_docs.py              → 扫描 6 份文档, 0 处不一致, 0 处门集合不全（⚠️ 本文件落盘后 README 两行会红，见 §9）
godot --headless --path godot --import --quit   → DONE
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit
                                        → Scripts 61 · Tests 2288 · Passing 2286 · Failing 2（**全部在 test_world_screen.gd，Y-1 的**）
git status --porcelain tools/                        → 空
git status --porcelain -- 'godot/labs/combat_lab/*.gd' → 空

# ── A 阶段的四条 grep（逐条可复算）─────────────────────────────────
grep -rn "armor_pen_flat" godot/labs/combat_lab/data/statuses/*.json     # 改前 0 命中
grep -rn "remove_status"  godot/labs/combat_lab/data/{skills,statuses,mindlaws}/*.json   # 改前 0 命中
grep -o '"trigger": "[^"]*"' godot/labs/combat_lab/data/mindlaws/*.json  # 6 门 4 个触发器，无 on_turn_start / on_status_gained

# ── 世界格前后读数（原始 json 落 reports/raw/，已在忽略区）──────────
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --sim six_doors_pursuit --seed 1    --runs 300 --full --out <abs>/y2_after_six_doors_pursuit_s1.json
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --sim six_doors_pursuit --seed 1001 --runs 300 --full --out <abs>/y2_after_six_doors_pursuit_s1001.json
#   「改前」= 变异臂 M1（捕快 kit 还原成 passive_id "" + 单槽朴刀砍）下的同两条命令

# ── 那条曲线（自变量只有 jiaxi.armor_pen_flat）──────────────────────
#   for PEN in 0 4 8; do 改 data/statuses/jiaxi.json 的 armor_pen_flat; 
#       --sim armor_probe_bare   --seed 1 --runs 300 --full ;
#       --sim armor_probe_plated --seed 1 --runs 300 --full ; done
#   期望失血 / CI：一次性脚本 y2_hploss.py（写在系统临时目录的 scratchpad，刻意不入库，
#   同 X-2 §七 / W-5 §6 / U-3 §六 先例）：读 per_run[].final_state.units.player.hp → 失血 = 120 − max(hp,0)

# ── 单场逐事件（§3.1 那段就是它打出来的）────────────────────────────
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --sim armor_probe_plated --seed 7 --runs 1 --keep-events --full --out <abs>/y2_probe_s7.json

# ── 矩阵（改前改后各一次，逐格 diff）────────────────────────────────
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --matrix --seed 1 --runs 300 --out <abs>/y2_{before,after}_matrix.json

# ── 变异钉（六臂，恢复走系统临时目录里的带前缀备份，不用 git checkout）──
#   M1 捕快 kit 整个还原 / M2 jiaxi.armor_pen_flat=0 / M3 捕快 passive_id="" /
#   M4 摘掉卸甲手那一槽 / M5 jiaxi.stack_scaling="none" / M6 拿掉那一槽的 target_has_status
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit `
  -gselect=test_encounter_setup.gd -gexit

# ── §4 那条被否掉的链（四个价位，本棒其余内容全部关闭）──────────────
#   新增 skill.qigong.jiesuo_jue（action_type buff / target_rule self / remove_status status.net）
#   加进 chen_yu_breakout{,_focus} 第 4 槽（conditions: target_has_status(status.net)）
#   for CD in 2 4 8; do 改 cooldown; --sim six_doors_pursuit --seed 1 --runs 300; done
#   → escape 61 / 96 / 124（不装 = 170），全部 /300
```
