<!-- 本文件的数字全部是当前代码树的真实产物（量测命令的原样读数）；正文为手写。 -->

> # 结论先行（七句）
>
> **① V-2b 指的那条下一步，今天的引擎接不住 —— 而这一条比做完它更值钱。**
> 「11/11 都是 `objective: defeat`」**属实**（11 份触发器逐份解析到 combat 模板，不是抽查），
> **但那 11 份不是「全部世界遭遇」** —— 触发器目录有**两个**
> （`SkeletonWorldEncounter.TRIGGER_DIRS`：`world_tile_lab` 的 11 份 + **`crime_law_lab` 的 2 份**），
> **全世界一共 13 个 `enc.*`，其中 2 个（六扇门追捕）已经是 `objective: escape` · `sweep_allowed: false`**。
> **故「世界内容里没有非 `defeat` 目标」这句是假的：2/13 已经是 escape，而且玩家真能撞见。**
> 「`escape`/`delay`/`rescue`/`seize` 四个躺着的值」这句要拆成三段：
> **`escape` 是真实现了、也真被世界内容用着**（7 份模板 / 2 个世界触发器；六扇门追捕就是玩家真能撞见的一场）；
> **`delay` 只有一行代码**（`result != lose` → success），**没有 N、没有回合预算**；
> **`rescue`/`seize` 一个代码分支都没有** —— 它们落进 `_objective_result` 的通配分支，
> 语义与 `defeat` **逐字相同**（源码注释自己写着「T1 provisional，rescue/seize 占位按 win」）。
>
> **② 而真正击穿那条建议的不是「没实现」，是「`objective` 根本不进结算」。**
> 全量 grep：`objective` 在 `BattleSim` 里**只出现在报告构造**（`_build_report`/`_build_outcome`/
> `_objective_result`），**不进主循环、不改胜负、不改回合上限、不改任何单位行为**；
> `action_executor`/`target_rules`/`condition_rules`/`mob_modifiers`/`battle_assembler` **零命中**；
> skeleton 侧 `advance_after_battle` 读 `outcome`，`objective_result` **一个都不读**。
> **今天把一个世界遭遇的 `objective` 改成 `seize`，可观测的变化恰好只有两处**：
> 报告里那个字段的值，和战报抬头那行中文。**玩家的失血一个点都不会变。**
> 更要命的是 `delay`：它的判据是「**不输**」，而**把对面全锁住恰恰是最不可能输的打法** ——
> 那条建议会把 control 的必胜格从 10 个变成 11 个。**故 V-2b §7.1 那条建议，我判它不成立。**
>
> **③ 我造的那一格没有动 `objective`，它动的是三行 `qi_regen`。**
> `encounter.qinghe.escort_ironclad`（废镖局·夺甲贼）：玩家 6→**0**、两个夺甲贼 2→**0**。
> **零 `.gd` · 零新 ID/tag · 零新状态 · 零新遭遇/触发器/tile · 零 `tools/`。**
>
> **④ 「锁住不再等于赢」在这里是一句机制话，不是一句数值话。**
> 锁不是一个状态，是一条**每两回合要付 10 点内力**的现金流（`leiyin_quan` `qi_cost 10`/cd 2，
> 外加控制流另外三槽 15/10/5）。60 点内力 ≈ **5 回合**的满功率，而这一格要打 **13.6** 回合 ——
> **后三分之二的回合它锁不住**。而起手 build 有一槽 `qi_cost == 0` 的兜底（柳叶飞刀 power 60 / range 3），
> 断供对它几乎不痛。**这条轴与「挨不挨得到打」正交**：它不问敌人能不能行动，只问玩家还剩多少内力。
>
> **⑤ 出口判据：四个跨格配对 CI 全部严格不含 0，且对照是「改前与它统计上分不出来」的那一格。**
> 控制流优势（起手失血 − control 失血）在这一格 vs 未被碰过的对照格，同一批 seed 配对相减
> （n=400 × 两个互不重叠窗口）：对 `escort_chain_grab` **−37.90 [−44.11, −31.68] / −41.07 [−46.81, −35.34]**；
> 对 `grave_robbers` **−49.37 [−55.02, −43.73] / −53.49 [−59.14, −47.83]**。
> **对照的合法性也是量出来的**：改前 `escort_ironclad` 与 `escort_chain_grab` 的优势差是
> **+4.76 [−0.53, +10.05] / −2.79 [−8.15, +2.56]** —— **两个窗口都跨 0**，两格改前分不出来。
>
> **⑥ 它没让别人过期 —— 44 个 cell 里 40 个逐位相同，而被动了的那 2 个 CI 我复量了，结论没变。**
> 11 遭遇 × 4 build × n=200 的**失血向量与回合向量**改前改后逐位比对：**40 个 cell 一个数都没变**。
> R-1 押在这一格的两个 CI（步龟软甲 − 玄武重甲）**读数换了、方向与量级没换**：
> **+31.69 → +31.60 [+28.88, +34.32] · +31.23 → +29.94 [+27.36, +32.52]**（破庙那两个未被碰，逐字仍是
> −64.66 / −59.37）。R-1「同一件甲在两格上方向相反」这条结论**逐条仍然成立**。
> 出城第一步 **6.25%/4.00%（n=400）· 4.95%/5.10%（n=2000）逐位相同**；V-2b 的四个出口 CI 逐字复现。
>
> **⑦ 代价照实写：这一格明显变简单了，而那是定价本身。**
> `--sim`（Y-1 那把尺子，各 500 场 × 两窗口）objective 达成率 **76.80%/78.40% → 90.80%/91.60%**，
> 中位回合 8 → 9；运行时全路径起手 build 期望失血 **69.86 → 51.98**、力竭率 **26.00% → 9.00%**。
> **Y-1 的 [20,80] 中等难度带，这一格被推出了上沿。** 这是本棒与 V-2b **连续第二次**把宿主格推简单，
> 修法是**给敌人加回属性**（它们付得起），不是把定价调小 —— 已记进 STATUS。

# U-3 留档：第二个维度不在 `objective` 那一行，它在「内力」那一栏（2026-08-01）

## 〇、产出条件

| 项 | 值 |
|---|---|
| 基线 HEAD | `71fafcb`（**开工时工作树干净，我独立复核过**；**收尾时仍只有本棒的两份改动**，无并行棒） |
| 引擎 | Godot 4.6.2-stable (official) |
| 本棒改动 | **1 个既有内容文件改 3 行**（`combat_lab/data/encounters/escort_ironclad.json` 的三个 `qi_regen`）· `godot/tests/unit/test_encounter_setup.gd`（**+1 条差值门**）· `combat_lab/STATUS.md` · 本报告 |
| **没碰的** | `tools/**`（**一个字节没动**，机械复核见 §5.4）· `combat_lab` 的**任何 `.gd` 源码** · `combat_lab/CONTRACT.md`（**本棒没改任何 public contract 形状**，且 CONTRACT 里 `qi_regen`「可选 int≥0 默认 0」这句今天仍然正确）· `docs/ids_and_tags.md`（**零新 ID/tag**）· 任何 status/skill/loadout/装备/掉表/tile/触发器/`encounter_tables` · `world_tile_lab/**` · `skeleton_lab/**` · `loot_lab/**` · `README.md` |
| 新增门/台账 | **零跨 fixture 台账 / registry / 通用门 · 零新测试文件**（61 scripts 不变）。唯一新增的 1 条是随内容提交的差值门 |
| 量测工具 | 一次性 SceneTree 探针 `godot/tests/unit/_u3_probe.gd`（**刻意不入库、跑完已删**，照 R-1 §六 / P-1 §九 / S-2 §九 / W-2 §六 / V-2b §六 先例；配方见 §六）+ 入库 `sim_runner.gd`（`--sim` / `--matrix`） |
| 失血口径 | `120 − max(final_hp, 0)`（不含 overkill），同 R-1 / P-1 / S-2 / W-2 / V-2b / Y-1，故与那几份表可逐行对比 |
| 变异钉分母 | **主树原地变异 + 跑 `-gselect` + 备份回滚**（备份在系统临时目录 `…\scratchpad\u3_bak\`，**不在仓库内**） |
| 未做 | **未 commit、未 push** |

### 0.1 尺子自证（先证尺子，再报读数）

用本棒的探针、同一条运行时全路径、同两个窗口（n=400），复算 **R-1 / V-2b 已发表的八个配对 CI**
与 **出城第一步四个窗口**：

| 读数 | 已发表 | 本棒复算（改动落地**之前**） | 判 |
|---|---|---|---|
| R-1 废镖局 Δ(步龟软甲 − 玄武重甲) w1 / w2 | +31.69 / +31.23 | **+31.69 [+29.16, +34.22]（54/9/337） / +31.23 [+28.83, +33.64]（73/8/319）** | ✅ 连逐场场数都逐字 |
| R-1 破庙 Δ 同上 w1 / w2 | −64.66 / −59.37 | **−64.66 [−69.47, −59.86]（9/353/38） / −59.37 [−64.14, −54.61]（6/344/50）** | ✅ 逐字 |
| V-2b 分赃格 控制流优势 w1 / w2 | −1.71 / +4.08 | **−1.71 / +4.08**（起手 19.64/26.12 · control 21.35/22.04） | ✅ 逐位 |
| V-2b 破庙 控制流优势 w1 / w2 | +40.44 / +47.29 | **+40.44 / +47.29**（起手 40.64/48.30 · control 0.20/1.01） | ✅ 逐位 |
| V-2b 锁链手 控制流优势 w1 / w2 | +63.16 / +66.99 | **+63.16 / +66.99**（起手 66.89/70.67 · control 3.73/3.69） | ✅ 逐位 |
| V-2b 改后 11 格表（44 个 cell 的均值） | §3.3 全表 | **逐格相同**（§一.3 左表 = V-2b §3.3） | ✅ |
| 出城第一步 n=400 / n=2000 两窗口 | 6.25%·4.00% / 4.95%·5.10% | **6.25%·4.00% / 4.95%·5.10%** | ✅ |

> ⚠️ **「3.25% / 5.25%」是 Z-3 的陈旧值**（S-2 改 `bamboo_ambush` 后即过期，P-1/W-2/V-2b 各抓过一次）。
> 本报告不引用它，也请下一棒别引。

**本报告与 R-1 / P-1 / S-2 / W-2 / V-2b 是同一把尺子量的。**

---

## 一、A：先核 V-2b 那两句（不采信）

### 1.1 「11/11 都是 `defeat`」—— **属实，但它数的不是全部世界遭遇**

**方法**：`world_tile_lab/data/encounter_triggers/` **11 份逐份**解析 `encounter_id` →
`combat_lab/data/encounters/` 对应模板，读 `objective` / `sweep_allowed` / `topology_id`。**不是抽查。**

| 触发器 | → combat 模板 | `objective` | `sweep_allowed` |
|---|---|---|---|
| `bamboo_ambush` | `bamboo_ambush` | `defeat` | true |
| `blackwind_patrol` | `skirmish_1v3` | `defeat` | true |
| `escort_chain_grab` | `escort_chain_grab` | `defeat` | true |
| `escort_ironclad` | `escort_ironclad` | `defeat` | true |
| `escort_loot_split` | `escort_loot_split` | `defeat` | true |
| `escort_looter` | `duel_rival` | `defeat` | true |
| `grave_robbers` | `grave_robbers` | `defeat` | true |
| `jingang_trial` | `pareto_boss_control` | `defeat` | true |
| `stone_arhat` | `stone_arhat` | `defeat` | true |
| `temple_scavenger` | `duel_standoff` | `defeat` | true |
| `temple_thunder_guard` | `temple_thunder_guard` | `defeat` | true |

**11/11 `defeat` · 11/11 `sweep_allowed` —— V-2b 这一半站得住。**

> ⚠️ **但「11 份」不是「全部世界遭遇」，而这一条我差点也抄漏。**
> `SkeletonWorldEncounter.TRIGGER_DIRS` 是**两个目录**：
> `world_tile_lab/data/encounter_triggers/`（11 份，全 `defeat`）**+
> `crime_law_lab/data/encounter_triggers/`（2 份）**。补齐之后：
>
> | 触发器（crime_law_lab） | → combat 模板 | `objective` | `sweep_allowed` |
> |---|---|---|---|
> | `enc.qinghe.six_doors_pursuit` | `six_doors_pursuit` | **`escape`** | **false** |
> | `enc.qinghe.six_doors_pursuit_dragnet` | `six_doors_pursuit_dragnet` | **`escape`** | **false** |
>
> **全世界一共 13 个 `enc.*`，其中 2 个已经是 `escape`（≈15%），而且玩家真能撞见**
> （`ClLawSim.roll_pursuit` 在 `move_to` 里按通缉档掷，`SkeletonMain._pursuit_player` 会临场换脱离 kit）。
> **故「世界内容里没有非 `defeat` 目标」是假的。**「11/11」这个读数**本身没错，错的是它被当成了全集** ——
> W-2 的那道门数的正是 **13** 个 `enc.*`（`test_world_screen.gd` / `test_world_encounter.gd`），
> 而 V-2b（与本棒的第一版草稿）都只数了 11。**这是本报告自查抓到的第 1 处陈旧/窄口径事实。**

**顺手做了一次更宽的全量点数**（全仓 46 份 combat 模板，一份不落）：
**39 份 `defeat` + 7 份 `escape`（`encircle_breakout_*` 五份 + `six_doors_pursuit{,_dragnet}`）·
`delay`/`rescue`/`seize` 合计 0 份。**

### 1.2 「那四个值今天是躺着还是能用」—— 逐个核，答案是**三种不同的状态**

**唯一的判定点是 `battle_sim.gd::_objective_result`（第 1127–1137 行），全文如下（原样）：**

```gdscript
## objective 达成判定（独立于 result；T1 provisional，rescue/seize 占位按 win）。
static func _objective_result(setup: EncounterSetup, result: String) -> String:
	match setup.objective:
		"defeat":  return "success" if result == RESULT_WIN else "fail"
		"escape":  return "success" if result == RESULT_ESCAPE else "fail"
		"delay":   return "success" if result != RESULT_LOSE else "fail"
		_:         return "success" if result == RESULT_WIN else "fail"
```

| 值 | 引擎判不判 | 判据是什么 | 内容在用 | 测试覆盖 | 判 |
|---|---|---|---|---|---|
| `defeat` | ✅ | `result == win` | 39 份 | `test_battle_sim.gd:192` | 实现 |
| `escape` | ✅ | `result == escape`，而 `RESULT_ESCAPE` 是**真的**由 `escape_progress >= escape_threshold` 驱动（`EscapeModel.accrue` + breakout stance + arena `exit_zone` + `pin>=3` 封撤离） | **7 份**（含**玩家真能撞见**的六扇门追捕 `ClLawSim.TIER_PURSUIT_ENC`） | `test_battle_sim.gd:223`、`:1470` | **实现，且在用** |
| `delay` | ⚠️ **只有一行** | **`result != lose`** —— win / escape / **timeout** 全算成功。**没有 N、没有回合预算、没有任何计时器** | **0 份** | **0 条** | **名存实亡** |
| `rescue` | 🔴 **没有分支** | 落进通配 `_`，与 `defeat` **逐字相同** | 0 份 | 0 条 | **占位** |
| `seize` | 🔴 **没有分支** | 同上 | 0 份 | 0 条 | **占位** |

**故「四个从没被世界内容用过的值」这句要改成**：`escape` 是**用过的**（只是不经
`encounter_triggers/` 那条路，而是经追捕）；`delay` 是**实现了但判据不是设计意图**；
`rescue`/`seize` 是**枚举里的两个名字**。

### 1.3 而击穿那条建议的不是「没实现」，是 **`objective` 根本不进结算**

**全量 grep（四个 lab 的全部 `.gd`，排除 addons）**：`objective` 在 `combat_lab` 里只出现在
`encounter_setup.gd`（字段定义/归一化/序列化）与 `battle_sim.gd` 的
**`_build_report` / `_build_outcome` / `_objective_result` 三处报告构造**。
**`action_executor.gd` / `target_rules.gd` / `condition_rules.gd` / `mob_modifiers.gd` /
`battle_assembler.gd` / `escape_model.gd` 的可执行行里零命中。**
消费侧：`sim_analysis.gd` 读它做统计；`skeleton_lab/battle_log.gd` 读它印中文；
**`skeleton_lab/game_state.gd` 的 `advance_after_battle` 明写着 `objective_result` 一个都不读**
（`game_state.gd:872`）。

> **推论（这就是判决）**：**今天把一个世界遭遇的 `objective` 从 `defeat` 改成 `seize`/`rescue`，
> 可观测的变化恰好只有两处** —— 报告里 `objective_result` 那个字段的值（而 `seize`/`rescue`
> 连这一处都不变，因为它们与 `defeat` 同分支），和战报抬头那行中文。
> **战斗一模一样，玩家的失血一个点都不会变，锁住全场仍然必胜。**

**`delay` 那一条更值得点名**：它的判据是「不输」。而**把对面全锁住恰恰是最不可能输的打法** ——
把一个世界遭遇改成 `delay`，`control` 的 objective 达成率会**上升**（它今天在那 10 格里几乎不挨打），
**必胜格从 10 个变成 11 个**。

**故 V-2b §7.1 那条「一个 `seize` 或 `delay` 目标会让『把对面全锁住』从必胜策略变成一个慢策略」，
我判它今天不成立。** 要它成立，得先补引擎：给 `EncounterSetup` 加**回合预算**与**目标物/目标单位**
两组字段（schema + drift 门 + CONTRACT + `_run_loop` 的终止条件），那是**另一件事**，
不是「写内容」。**这一条我照棒书的要求照实说，并且认为它比做完那条建议更值钱。**

---

## 二、B：于是我造的那一格动的是内力，不是目标

### 2.1 改了什么（三行）

```diff
  godot/labs/combat_lab/data/encounters/escort_ironclad.json   （废镖局·夺甲贼）
-   player      "qi_regen": 6      →  "qi_regen": 0
-   ironclad_a  "qi_regen": 2      →  "qi_regen": 0
-   ironclad_b  "qi_regen": 2      →  "qi_regen": 0
```

**零 `.gd` · 零新 ID/tag · 零新 status/skill/loadout · 零新遭遇/触发器/tile · 零 `tools/`。**
`qi_regen` 是 `EncounterSetup.UNIT_KEYS` 里的既有字段（CONTRACT：「可选 int≥0 默认 0，
`QiModel.regen` 的 `regen_per_turn` 来源」），**0 就是它的 schema 默认值**；
全仓其余 45 份模板的玩家侧取值在 **5..12**、敌方侧在 **2..3**。

### 2.2 机制：为什么「锁住」在这一格不再等于赢（这一段不含任何数值论证）

**锁不是一个状态，是一条现金流。** `chen_yu.control` 的锁靠 `skill.fist.leiyin_quan`
（`qi_cost 10`、`cooldown 2`、AoE 95% 眩晕），而它另外三槽是横扫千军 15 / 寒潭掌 10 / 破风刀 5 ——
**每回合净烧远超 6 点回复**。玩家 `inner 60` → `qi_max 60`，这一格回复 0：
**60 点内力 ≈ 5 个满功率回合**，之后 `ActionExecutor` 在第 245 行把它挡下来
（`R_INSUFFICIENT_QI`，战报里就是那行「内力不足」），只剩普攻。**而这一格要打 13.6 回合。**

**同一条断供作用在敌方那一侧，就是定价。** 夺甲贼的朴刀砍（`qi 4`）/擒拿（`qi 8`）也停发，
`inner 20` 用完之后它们只剩普攻（`BASIC_ATTACK_POWER 40` vs 朴刀砍 `power 90`）——
**于是「会挨打的那些 build」拿到补偿**。

**而它对速杀 build 按构造惰性**：`chen_yu.oneshot` 单槽奔雷刀（`qi 6`/cd 1），
4.7 回合就收工 ≈ 用掉 28 点，**第二桶内力根本用不到**。
这一条不是推的 —— §四 那道门的 b2 在 **20/20 颗 seed 上比的是整场打法指纹逐位相同**。

> **为什么说这是「第二个维度」而不是第三个失效面**：`control_toughness`（V-2b）问的是
> **「敌人能不能被震晕」**；本格问的是**「你还剩多少内力」**。
> 后者**不读敌人的任何一个字段**，敌人能不能行动对它毫无影响 ——
> 它与「挨不挨得到打」这条轴**正交**，这正是 V-2b §7.1 说本仓缺的那个东西。

### 2.3 「两半」的 2×2 分解（n=400 × 两个互不重叠窗口，配对，走运行时全路径，零装备）

四个格子是**四份不同的内容状态、同一批 seed**：

| 内容状态（玩家 / 敌方 `qi_regen`） | 窗口 | 起手 build | `control` | **控制流优势**（起手 − control） |
|---|---|---|---|---|
| **V0 = 6 / 2**（改前） | w1 | 68.37 · 23.50% | 0.45 · 0.00% | **+67.92 [+63.77, +72.06]** |
| | w2 | 65.32 · 21.25% | 1.13 · 0.50% | **+64.19 [+59.93, +68.46]** |
| **V_a = 0 / 2**（只断玩家侧） | w1 | 73.81 · 31.75% | 40.04 · 19.25% | +33.77 [+27.47, +40.08] |
| | w2 | 72.30 · 29.50% | 36.35 · 15.75% | +35.95 [+29.89, +42.02] |
| **V_b = 6 / 0**（只断敌方侧） | w1 | 44.69 · 4.50% | 0.33 · 0.00% | +44.36 [+41.00, +47.72] |
| | w2 | 41.35 · 2.00% | 0.60 · 0.00% | +40.75 [+37.40, +44.10] |
| **V1 = 0 / 0（本棒采用）** | w1 | **51.16 · 8.50%** | **25.90 · 7.00%** | **+25.26 [+19.89, +30.63]** |
| | w2 | **48.83 · 8.50%** | **22.92 · 5.50%** | **+25.91 [+20.65, +31.18]** |

**逐格配对差（同一批 seed 逐场相减）：**

| 对照 | 起手 build | `control` |
|---|---|---|
| V_a − V0（只断玩家侧） | **+5.44 [+4.24, +6.64] / +6.98 [+5.60, +8.36]**（**更糟**） | **+39.58 [+34.78, +44.38] / +35.22 [+30.63, +39.81]** |
| V_b − V0（只断敌方侧） | **−23.68 [−25.55, −21.81] / −23.97 [−25.76, −22.17]** | **−0.13 [−0.25, −0.00] / −0.53 [−0.96, −0.09]** |
| V1 − V0（两半都在） | **−17.21 [−18.86, −15.55] / −16.49 [−18.18, −14.79]** | **+25.45 [+21.62, +29.27] / +21.79 [+18.19, +25.39]** |

**这张表说了三件事：**

1. **只断玩家侧那一半，比 V-2b 的「一刀切」还差一档。** V-2b 的白送免疫是「控制流被削，
   而起手 build 逐位相同（零补偿）」；**这里起手 build 不是零补偿，是负补偿**
   （+5.44 / +6.98，两个 CI 都不含 0）—— 它自己也用内力。**单断玩家侧 = 全员变糟，只是控制流糟得多。**
2. **只断敌方侧那一半，几乎只发给会挨打的人**：起手 −23.68 / −23.97，而 control **−0.13 / −0.53**
   （几乎贴着 0，且方向是「更好一点」）。**这就是定价**：控制流原本就不挨打，敌人变弱对它几乎没有边际价值。
3. **两半都在，优势从 +67.92 / +64.19 塌到 +25.26 / +25.91，而这一格的绝对难度下降了**
   （起手 68.37 → 51.16、力竭 23.50% → 8.50%）。**控制流第一次在一个非 boss、非 1v3 的格上真的挨了打**
   （0.45 → 25.90，力竭率 0.00% → 7.00%）。

**诚实的说法（照 V-2b §3.3 的写法）**：**control 在这一格仍然是四套里最优**（25.90 vs 51.16），
**它没有输，它只是不再免费**。「从赢 10 格变成赢 8 格」没有发生；发生的是
「**10 个必胜格里，第 2 个变成了一个要算账的格**」（第 1 个是 V-2b 的分赃格，那一格是打平）。

### 2.4 为什么是 `escort_ironclad`，以及**选择的代价写在正文里**

**选它的三条理由：**

1. **机制上它是最合身的宿主**：两个 `def 14 / speed 6–7` 的重甲对手 = 一场**消耗战**
   （改前 8 回合、改后 9.6 回合），「内力续不上」在这里是设定与机制同时成立的一句话；
   而**这一格改前的控制流优势与一个未被碰过的格统计上分不出来**（§三.1），对照因此干净。
2. **全仓 11 个世界遭遇今天没有一个是「空闲」的** —— 这一条我逐个核过，写在 §七.2：
   R-1 押在 `escort_ironclad`/`temple_thunder_guard`、P-1 在 `grave_robbers`/`stone_arhat`、
   W-2 在 `stone_arhat`/`temple_thunder_guard`、V-2b 在 `escort_loot_split`（+ 两个对照）、
   出城第一步在 `bamboo_ambush`、矩阵断言 #4/#6 在 `duel_standoff`/`skirmish_1v3`、
   菜单战斗在 `duel_rival`、boss 在 `pareto_boss_control`。**改哪一个都要付一份既有读数。**
   我选了那份**可以复量、且复量之后结论仍然成立**的（§三.4：R-1 的两个 CI 方向与量级都没变）。
3. **1v2 = off-matrix**（`1v2 ∉ SimAnalysis.MATRIX_MATCHUPS`），故不占矩阵格、不进 Pareto、
   不进 #8 子检查（§5.3 实测原样确认）。

**⚠️ 代价（照实写，不藏在脚注里）**：**这一格明显变简单了。**
`--sim`（Y-1 那把尺子，各 500 场 × 两个 seed 窗口，用模板自带的起手玩家）：
objective 达成率 **76.80% / 78.40% → 90.80% / 91.60%**，中位回合 **8 → 9**；
运行时全路径起手 build 期望失血 **69.86 → 51.98**、力竭率 **26.00% → 9.00%**。
**Y-1 造中等难度带（[20,80]）的那条线，这一格被推出了上沿。**
**这与 V-2b 的代价是同一种**（它把分赃格从 87.30% 推到 96.60%），
**而这已经是连续第二棒了** —— 修法是**给这两个夺甲贼加回属性**（它们付得起），
**不是把定价调小**（调小 = 往「只断玩家侧」那一头走，而 §2.3 第 1 条已经量出那一头是什么样）。已记进 STATUS。

---

## 三、判据的实测

### 3.1 口径 + 对照的合法性（这一段先于读数）

走**运行时全路径**（`new_game(s)` →（`LtLootLedger.grant/learn`）→ `set_loadout` →
`SkeletonMain.world_battle_setup` → `battle_context`（全 lab 唯一的 `BattleSim.resolve` 调用点）→
`advance_after_battle` → `player_hp`），**每场景 n = 400 × 两个互不重叠窗口**（`1..400` / `1001..1400`），
**配对**（两个 cell 跑同一批 seed，逐场相减），**零装备**。
**seed 取法**：`s` 逐场不同，`new_game(s)` 同时播 `next_seed`（首战种子）与 `run_seed`
→ **400 场是 400 颗互不相同的骰子**。

**对照怎么选的（不是我挑的，是量出来的）**：改前，`escort_ironclad` 与两个未被碰过的格的控制流优势差：

| 改前对照 | w1 | w2 | 判 |
|---|---|---|---|
| `escort_ironclad` − `escort_chain_grab` | **+4.76 [−0.53, +10.05]** | **−2.79 [−8.15, +2.56]** | **两窗口都跨 0 → 两格改前分不出来** |
| `escort_ironclad` − `grave_robbers` | −6.72 [−11.14, −2.30] | −15.21 [−20.01, −10.41] | 改前 `grave_robbers` 略高 |

→ **`escort_chain_grab` 是「改前与它统计上同一档」的对照**（比 V-2b「选最接近的那个」更强：这里是 CI 跨 0），
`grave_robbers` 是第二个、量级更高的对照。**两个都没被本棒碰过一个字节**（§3.3 逐位证明）。

### 3.2 出口判据：四个跨格配对 CI

**控制流优势** = 失血(起手 `chen_yu`) − 失血(`chen_yu.control`)，**正 = 控制流更好**。

| 遭遇 | 有无旱情 | 窗口 | 起手 | control | **控制流优势 [95% CI]** |
|---|---|---|---:|---:|---|
| **`escort_ironclad`** | **有** | `1..400` | 51.16 | 25.90 | **+25.26 [+19.89, +30.63]** |
| **`escort_ironclad`** | **有** | `1001..1400` | 48.83 | 22.92 | **+25.91 [+20.65, +31.18]** |
| `escort_chain_grab` | 无 | `1..400` | 66.89 | 3.73 | +63.16 [—] |
| `escort_chain_grab` | 无 | `1001..1400` | 70.67 | 3.69 | +66.99 [—] |
| `grave_robbers` | 无 | `1..400` | 75.10 | 0.47 | +74.63 [—] |
| `grave_robbers` | 无 | `1001..1400` | 80.76 | 1.36 | +79.40 [—] |

**差值形式（同一批 seed 逐场配对相减，Δ = 优势(有旱) − 优势(无旱)）：**

| 对照 | 窗口 | Δ优势 | 95% CI | 逐场（有旱处优势更小 / 相同 / 更大） |
|---|---|---:|---|---|
| vs `escort_chain_grab` | `1..400` | **−37.90** | **[−44.11, −31.68]** | **288** / 12 / 100 |
| vs `escort_chain_grab` | `1001..1400` | **−41.07** | **[−46.81, −35.34]** | **291** / 15 / 94 |
| vs `grave_robbers` | `1..400` | **−49.37** | **[−55.02, −43.73]** | **314** / 10 / 76 |
| vs `grave_robbers` | `1001..1400` | **−53.49** | **[−59.14, −47.83]** | **331** / 8 / 61 |

**四个 CI 全部严格不含 0，且不是刀锋**（逐场 288–331 / 400 同向）。

**另给两个交叉证据**（同一批 seed，同一把尺子）：

| 对照 | w1 | w2 |
|---|---|---|
| **同格 改后 − 改前** | **−42.66 [−46.88, −38.43]**（340/55/5） | **−38.28 [−42.37, −34.18]**（319/71/10） |
| vs `temple_thunder_guard`（改前优势最低的那个对照，故最难） | −15.18 [−21.30, −9.06]（215/16/169） | −21.37 [−27.65, −15.09]（236/11/153） |

### 3.3 判据②：它没有动别人 —— 44 个 cell 里 40 个逐位相同

同一批 seed（1..200）、同一条运行时全路径，11 遭遇 × 4 build 各跑一遍，
改前/改后**逐场终局失血向量 + 逐场回合数向量**逐位比对：

| 前后关系 | cell 数 | 是哪些 |
|---|---:|---|
| **逐位相同**（200 场失血与回合一个数都没变） | **40** | 除 `escort_ironclad` 外的 10 个遭遇 × 全部 4 套 build |
| **有差异** | **4** | `escort_ironclad` × {起手 69.86→51.98 · control 0.56→25.99 · oneshot 80.48→80.24 · breakout 86.10→83.42} |

**另在 n=400 × 两窗口这把尺子上独立复核一次**：`escort_chain_grab` / `grave_robbers` /
`escort_loot_split` / `temple_thunder_guard` 的 **8 个（4 遭遇 × 2 build）× 400 场失血向量改前改后逐位相同**
—— 这正是 §3.2 那四个 CI 的对照臂，**它们的合法性不是「我没碰」，是「逐位比过」**。

**改后的 11 格表（n=200 · seed 1..200 · 零装备；只有第 5 行动了）：**

| 遭遇 | `chen_yu`（起手） | `chen_yu.control` | `chen_yu.oneshot` | `chen_yu.breakout_focus` |
|---|---:|---:|---:|---:|
| `temple_scavenger` | 3.54 · 0.00% | **0.00 · 0.00%** | 42.25 · 1.50% | 78.43 · 0.00% |
| `grave_robbers` | 79.03 · 22.50% | **0.37 · 0.00%** | 94.59 · 24.50% | 117.64 · 90.50% |
| `temple_thunder_guard` | 41.95 · 9.00% | **0.37 · 0.00%** | 84.64 · 24.00% | 111.30 · 63.00% |
| `escort_loot_split`（V-2b 那一格） | 23.64 · 5.00% | **20.02 · 1.00%** | 35.87 · 2.50% | 88.77 · 15.00% |
| **`escort_ironclad`（本棒改的那一格）** | **51.98 · 9.00%** | **25.99 · 7.00%** | **80.24 · 21.00%** | **83.42 · 0.00%** |
| `escort_chain_grab` | 66.94 · 22.50% | **3.27 · 0.00%** | 93.47 · 38.00% | 87.62 · 2.50% |
| `bamboo_ambush` | 63.80 · 9.50% | **5.06 · 0.00%** | 83.41 · 25.00% | 80.45 · 0.00% |
| `escort_looter` | 88.88 · 28.50% | **5.12 · 0.00%** | 95.31 · 23.00% | 28.88 · 0.00% |
| `stone_arhat` | 85.66 · 40.00% | **6.57 · 1.00%** | 75.03 · 9.00% | 120.00 · 100.00% |
| `blackwind_patrol` | 120.00 · 100.00% | **54.75 · 26.50%** | 119.81 · 98.50% | 120.00 · 100.00% |
| `jingang_trial`（boss） | 108.38 · 61.50% | 119.98 · 99.50% | **58.17 · 1.50%** | 120.00 · 100.00% |

> 改前那一行是 `69.86 · 26.00% | 0.56 · 0.00% | 80.47 · 22.00% | 86.09 · 3.00%`（= V-2b §3.3 逐格相同）。

**同一张表的回合数（这是本棒机制论证的地基，前几棒没报过）**：
`escort_ironclad` 的 control 从 **10.17 → 13.71 回合**（起手 7.79 → 9.60）——
**锁断了之后战斗变长，而变长的每一回合它都在挨打**。

### 3.4 判据③：被本棒动到的两个既有 CI —— 复量并点名

**R-1 §4.2 押在 `escort_ironclad` 上的那两个 CI（Δ = 失血(步龟软甲) − 失血(玄武重甲)，n=400×两窗口，配对）：**

| 读数 | R-1 已发表 | 本棒复算（改前） | **本棒实测（改后）** | 判 |
|---|---|---|---|---|
| 废镖局 w1 | +31.69 [+29.16, +34.22] | **逐字相同**（54/9/337） | **+31.60 [+28.88, +34.32]**（80/4/316） | ⚠️ **读数换了，方向与量级没换** |
| 废镖局 w2 | +31.23 [+28.83, +33.64] | **逐字相同**（73/8/319） | **+29.94 [+27.36, +32.52]**（103/0/297） | ⚠️ 同上 |
| 破庙 w1 / w2 | −64.66 / −59.37 | **逐字相同** | **未被碰，仍逐字相同** | ✅ |

**绝对读数变了（这一半必须一起报）**：废镖局那一格 步龟软甲 **56.98 → 35.79**、
玄武重甲 **25.28 → 4.19**（w1）—— **穿对甲的人在这一格几乎不掉血了**。
**但 R-1 的结论（「同一件甲在两格上方向相反」「12 个 CI 无一跨 0」）逐条仍然成立**，
且废镖局这一对的幅度只掉了 0.09 / 1.29 点。**引用 R-1 时请改用本节的改后读数。**

**其余被棒书点名的既有读数，一条都没动**（§3.3 已逐位证明改前改后向量相同）：
P-1 的四个（`grave_robbers` / `stone_arhat`）· W-2 的四个（`stone_arhat` / `temple_thunder_guard`）·
V-2b 的四个（`escort_loot_split` 与两个对照）。

### 3.5 判据④：出城第一步

| 读数 | 已发表 | 本棒实测（改后） | 判 |
|---|---|---|---|
| 无条件力竭风险 n=400（`1..400` / `1001..1400`） | 6.25% / 4.00% | **6.25% / 4.00%** | ✅ 逐位 |
| 无条件力竭风险 n=2000（`1..2000` / `5001..7000`） | 4.95% / 5.10% | **4.95% / 5.10%** | ✅ 逐位 |
| 期望失血（同上四个窗口） | 20.45 / 15.86 · 20.25 / 19.60 | **20.45 / 15.86 · 20.25 / 19.60** | ✅ 逐位 |

**按构造本该如此**（本棒没碰任何 tile / 触发器 / `encounter_tables`，第一步落的是
`tile.qinghe.bamboo_road`，池子里只有 `bamboo_ambush`），**但它是量出来的，不是推出来的**。

### 3.6 判据⑤：V-1b 刚改的搜刮冷却 —— 按构造无关，且已声明

本棒**零 `skeleton_lab` 改动、零 tile 改动、零 `encounter_tables` 改动**，
搜刮冷却是 `SkeletonGameState` 的常量与 tile 状态，与 combat 内容不共享任何字段。
⚠️ **但有一条要说清楚**：V-1b §一那张七条 policy 的 `--loopsim` 全表是在 `910d3d2`
（**V-2b 的内容改动落地之前**）跑的，它**已经**对不上今天的 HEAD 了 ——
本棒改 `escort_ironclad`（在 `tile.qinghe.abandoned_escort` 的池子里）会让它再远一格。
**这不是本棒造成的过期，但本棒让它更过期**，故点名：**引用 V-1b 那张表前请先复跑 `--loopsim`。**

---

## 四、那道门与变异钉（分母全套）

### 4.1 随内容提交的那一条差值门（**+1 条，在 `test_encounter_setup.gd`，我 owns 内**）

`test_u3_locking_the_field_has_a_qi_budget_and_this_cell_pays_no_stipend` —— 分母写全套：

| 那一半 | 判据 | 分母 |
|---|---|---|
| **前提①** | 那份模板的**每一个**单位（两侧都算）`qi_regen == 0`（原始 JSON 这条路，不经 loader） | 该模板全部 3 个单位（1 玩家 + 2 敌方） |
| **前提②** | 全仓 seed 遭遇里「两侧全员断供」的**恰此一份**（逐份扫 `data/encounters/`，不抽查） | **46 份** |
| **前提③** | 两个自变量各自成立：control 打得出硬控的那一槽 **`qi_cost > 0`**、起手 build **最小 `qi_cost == 0`**（按机制判，不硬编码技能 ID） | 两份 loadout 的全部槽位 × 全部 effects |
| **A-1** | control 打这一格，真的出现过 `insufficient_qi` 决策 | 20 颗 seed（两个不重叠段各 10 颗） |
| **A-2** | **同一批 seed 里硬控也成功施加过**（限量 ≠ 禁用，不是一刀切） | 同 20 颗 |
| **A-3** | 把玩家侧 `qi_regen` 改回 6 后，`insufficient_qi` **严格变少** | 同 20 颗 |
| **A-4** | 改回 6 后成功施加的硬控**严格变多**（那条旱情真的咬到了锁） | 同 20 颗 |
| **b1** | 敌方自己也打出过 `insufficient_qi`；且起手 build 20 颗 seed **合计失血严格更少**、**过半场次更少** | 同 20 颗 |
| **b2**（惰性那一半） | `oneshot`（内力用不完）打同一场，玩家侧那一半挂不挂**整场打法指纹逐位相同** | 同 20 颗，**20/20 全部成立** |

**门的绿字原样读数：**

```
[U3] 内力旱区门：控制流「内力不足」决策 700 条（改回 6 后 24 条）· 硬控施加 有旱 111 / 无旱 170
     · 敌方「内力不足」决策 154 条 · 起手 build 20 颗 seed 合计失血 敌方断供 1121 vs 照常 1648
       （差 -527，逐场更少 17/20）
```

> ⚠️ **A-3 我一开始写成「必须归零」，实测红，于是改成「严格变少」——**
> **而那次红本身是一个读数**：内力回复 6 的时候，控制流打这一格**本来就有 24 条「内力不足」**
> （雷音拳 10 + 横扫 15 + 寒潭 10 对 6/回合）。**它本来就在那条线上跳，这一格只是把线拉到 0。**
> 把「归零」钉进门里，就是把一个不成立的事实钉进门里 —— 这一条写在门的红字里，留给下一棒。

**门的两侧都不是我写的常量表**：两侧都过真实的 `BattleSim.resolve_with`，
断言读的是报告里的 `rule_fire.reason`（`ActionExecutor.R_INSUFFICIENT_QI`，真实字段）、
`status_applied` 事件与 `outcome.units[].hp_lost`；**不复述任何伤害/内力算式、不断言任何倍数**。

### 4.2 变异钉：**两半各有独立的牙**

**分母**：主树原地变异 → 跑 `-gselect=test_encounter_setup.gd` → 从 `…\scratchpad\u3_bak\` 回滚。
**全套基线**：GUT 全量 **61 scripts / 2266 tests / 2266 passing / 0 failing / 23590 asserts**（exit 0）；
本门所在文件 **50 tests / 411 asserts**（全绿）。

| # | 变异 | 结果 | 红在哪 |
|---|---|---|---|
| **M1** | **三行 `qi_regen` 全部改回**（6/2/2 = 回到 HEAD） | **49/50 · 403/411**（**8 条断言红**） | 前提①×3 · 前提② · **A-3 · A-4** · **b1**×2 |
| **M2** | 只把**玩家侧**改回 6（= V_b，只留定价） | **49/50 · 406/411** | 前提①·前提②·**A-3·A-4**（b1 全绿） |
| **M3** | 只把**敌方侧**改回 2（= V_a，只留失效面） | **49/50 · 406/411** | 前提①·前提②·**b1**×2（A 组全绿） |

**M1 的红字原文（棒书要的那句话）：**

```
[Failed]: [170] expected to be > than [170]:
A-4：把玩家侧内力回复改回来之后，成功施加的硬控必须**严格变多**（实测 有旱 170 vs 无旱 170）——
不变 = 这一格的旱情在锁场这件事上一次都没起作用，而**「锁住不再等于赢」正是靠这一条**：
把这三行 `qi_regen` 改回去，控制流就又能从头锁到尾，这一格立刻变回它必胜的那 10 格之一

[Failed]: [1517] expected to be < than [1517]:
b1：起手 build（一槽白打的兜底）在敌方也断供时，20 颗 seed 合计失血必须**严格更少**
（实测 敌方断供 1517 vs 敌方照常回气 1517）—— 不更少 = 这一格只有失效面、没有定价：
控制流被限量，而不锁场的人一个铜板的补偿都没拿到
```

**M2/M3 是本组里最有信息量的两个**：它们把 §2.3 那张 2×2 的两半**各自变成一条会红的断言** ——
拆掉定价（M3）**只红 b 组**，拆掉失效面（M2）**只红 A 组**。**「多输入 ≠ 多内容」的落地形状就是这个。**

---

## 五、门与测试

### 5.1 九道门（收尾实测）

| 命令 | exit |
|---|---|
| `python tools/check_gd.py` | **0**（125 文件 0 失败，探针已删） |
| `python tools/check_rng.py` | **0**（124 文件 0 违规） |
| `python tools/check_lab_boundary.py` | **0**（63 文件 0 违规） |
| `python tools/check_content.py` | **0**（224 文件 0 违规，44 处 SKIP 与基线同构成） |
| `python tools/check_project.py` | **0**（10 项 0 不符，未动 `project.godot`） |
| `python tools/check_docs.py` | 见 §5.2 ⚠️ |
| `python tools/check_status_freshness.py` | **0**（6 个 lab 全部 ≤ 阈值 2） |
| `godot --headless --path godot --import --quit` | **0** |
| GUT 全量 | **0** —— **61 scripts / 2266 / 2266 passing / 0 failing / 23590 asserts**（253 s）。基线 2265 / 23555 → **本棒净增恒为 1 条测试、35 条断言**，且**测试文件数仍是 61** |

### 5.2 `check_docs`：**收尾前 exit 0，本报告落盘后必红一处，且那一处不在我 owns**

写本报告**之前**实测：`扫描 6 份文档,0 处数字不一致,0 处门集合不全`（**聚合报告 64 份**）。
**本报告落盘 → 65 份 → `README.md` 那两行（中文表 + 英文表）写死的 64 会红。**
`README.md` **不在本棒 owns**，**棒书明说「门驱动数字不要自己同步」**。**两行 64 → 65，交派棒人。**
（README 那一行自己带着注释声明它是**故意留成会腐烂的** —— `tools/tests/test_check_docs.py` 的 D-20
回归钉要用它证明这道门看得见 README 这张表。同 W-2 §5.5 / V-2b §5.6。）

### 5.3 `--matrix` 零污染，且样本量变化说得出来源

`--matrix --seed 1 --runs 120`（改后实跑）：**格覆盖 9/36（46 批次，与 W-2 / V-2b 同）·
九断言与三不变量逐条同 verdict**，断言 **#4（3.16×）/ #6（1.30×）与 W-2 / U-1 / V-2b 那几份矩阵逐字相同**。

| 项 | V-2b | 本棒 | 说明 |
|---|---:|---:|---|
| 不变量 ① 抽检场 | 1472 | **1472** | 批次数不变 |
| 不变量 ② decision 事件 | 120882 | **121360** | **+478**：`escort_ironclad` 的战斗变长了（`--sim` 中位 8→9 回合），**这是本棒唯一的来源** |
| 不变量 ③ 带指纹场 | 5520 | **5520** | 不变 |

`escort_ironclad` 落 `1v2·normal·standoff·kill` = **off-matrix**（`1v2 ∉ MATRIX_MATCHUPS`），
在报告里出现在「矩阵外批次」那一行，**不占矩阵格、不进 Pareto、不进 #8 子检查** —— 机制上本该如此。
断言 #9 的该格读数：**中位 9 回合（min 6 / mean 9.85 / max 16）**。

### 5.4 判据「`tools/` 零字节」的机械复核

`git status --porcelain` 收尾实测（**全部两行都是本棒的**）：

```
 M godot/labs/combat_lab/data/encounters/escort_ironclad.json
 M godot/tests/unit/test_encounter_setup.gd
```

`git diff --name-status 71fafcb -- tools` 与 `git status --porcelain -- tools` **均为空** →
`tools/**` **零字节**。**零新门 · 零新跨 fixture 台账/registry · 零新测试文件（61 scripts 不变）。**

---

## 六、复现

```powershell
# 本棒那条差值门（看 [U3] 那一行）
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gselect=test_encounter_setup.gd -glog=3 -gexit
# Y-1 那把尺子（--sim，各 500 场 × 两个 seed 窗口）
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- --sim escort_ironclad --seed 1    --runs 500 --out <abs.json>
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- --sim escort_ironclad --seed 1001 --runs 500 --out <abs.json>
# 矩阵
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- --matrix --seed 1 --runs 120 --out <abs.json>
# 九道门
python tools/check_gd.py ; python tools/check_rng.py ; python tools/check_lab_boundary.py
python tools/check_content.py ; python tools/check_project.py ; python tools/check_docs.py
python tools/check_status_freshness.py
godot --headless --path godot --import --quit
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit
# 判据「tools 零字节」复核（本棒不 commit，故用「基线 → 工作树」的等价形式）
git diff --name-status 71fafcb -- tools ; git status --porcelain -- tools     # 两条都必须是空
```

### 一次性探针（**刻意不入库、跑完已删**）

理由同 R-1 §六 / P-1 §九 / S-2 §九 / W-2 §六 / V-2b §六。放在 `godot/tests/unit/_u3_probe.gd` 跑
（三条约束的交集：PostToolUse 编译门拒绝工程外的 `.gd`；`check_lab_boundary` 不扫 `godot/tests/`；
文件名不以 `test_` 开头 → GUT 不收集、`check_docs` 的「61 个测试文件」不受影响）：

```gdscript
extends SceneTree
const SHOT := preload("res://labs/skeleton_lab/shot_runner.gd")

# 一个 cell = (build, 遭遇, 装备, 窗口) → N 场的 {失血, 回合数, result}
var item_defs := SkeletonGameState.load_item_defs()
var loot_tables := SkeletonGameState.load_loot_tables()
for s in seeds:                                     # 1..400 / 1001..1400 = 两个不重叠窗口
    var spec := {"seed": s, "screen": "world", "encounter": "", "has_save": false,
                 "learn": [<该 build 的秘籍>], "equip": [<0 或 1 件>],
                 "steps": ["build:" + build]}
    var st := SHOT.injected_state(spec, item_defs, loot_tables, [])
    # **不用 steps 里的 "battle:"** —— 那条路只还回 state，拿不到 turns。
    # 逐行同 SHOT.after_battle 的内部（少掉只碰 inventory 的战利品那一步，对 hp 无影响）：
    var setup := SkeletonMain.world_battle_setup(enc_id, st, item_defs)
    var ctx := SkeletonMain.battle_context(setup, SkeletonGameState.next_seed(st))
    var rep: Dictionary = ctx["report"]
    st = SkeletonGameState.advance_after_battle(st, rep.get("outcome", {}))
    记 120 - maxi(SkeletonGameState.player_hp(st), 0) 与 int(rep["turns"])
# 配对：两个 cell 跑同一批 seed，逐场相减 → Δ 均值 + 配对 95% CI（t≈1.96）+ 逐场同/A 好/B 好 场数
# §3.3 的「40/44 逐位相同」：把内容改回去再跑一遍全部 44 个 cell，逐向量比较（不比均值）
# §2.3 的 2×2：把三行 qi_regen 摆成四种组合各跑一遍，逐向量比较
# 出城第一步：spec 换成 {"steps": ["travel:tile.qinghe.bamboo_road"]}，读 can_act(st) 与 player_hp(st)
```

> **本棒踩到、值下一棒十分钟的两处**：
> ① `SHOT.injected_state` 的 spec **必须带 `screen` / `encounter` / `has_save` 三个键**（`context_for`
> 与 `injected_state` 共用一份 spec，缺键会在别处崩），而 V-2b §六 的配方里没写它们；
> ② 想同时拿到 **turns**（本棒机制论证的地基）就不能用 `steps: ["battle:..."]` ——
> 那条路只还回 state。照上面那四行自己走一遍 `world_battle_setup → battle_context`，
> **与 `SHOT.after_battle` 逐行同源**（只少了「战利品」那一步，它只碰 `inventory`）。

---

## 七、我不同意棒书 / 前几棒的几条

### 7.1 🔴 我不同意 V-2b §7.1 那条「真正的下一步」—— 而这是本棒最该被带走的一句

V-2b 的诊断我完全同意（「这个游戏今天只有一个维度」），**但它开的那味药今天是空的**：

- **`seize` / `rescue` 在引擎里不存在**（落进 `_objective_result` 的通配分支 = `defeat`）。
- **`delay` 存在，但判据是「不输」** —— 而**锁住全场正是最不可能输的打法**。
  把一个世界遭遇改成 `delay`，**control 的必胜格会从 10 个变成 11 个**。
- **更根本的一条**：`objective` **不进结算**（§1.3 全量 grep），
  故换目标**改不了任何一个单位的任何一次行动**，也改不了失血 —— 而失血正是 R-1 以来六份报告的那把尺子。

**这不是 V-2b 写错了一个字段名，是它把「枚举里有五个值」当成了「引擎支持五种玩法」。**
我照棒书的要求把这一条判为**不成立**，并认为**这比做完它更值钱**。
**它要成立，需要的是引擎工作**（`EncounterSetup` 加回合预算 + 目标物/目标单位、`_run_loop` 加终止条件、
schema drift 门 + CONTRACT 同步），**那是一整棒**，不是一份内容。已写进 STATUS「下次建议」第一条。

### 7.2 🟡 我不同意「还有空格子可以改」这个隐含前提 —— 全仓 11 个世界遭遇今天没有一个是空闲的

棒书要我「再造一格」而不要让既有读数过期。**这两件事在今天的仓里是有冲突的**，我逐个核过：

| 遭遇 | 谁押在上面 |
|---|---|
| `escort_ironclad` | **R-1 的两个 CI**（本棒改的就是它，§3.4 已复量） |
| `temple_thunder_guard` | R-1 两个 + W-2 两个 + V-2b 的对照 |
| `grave_robbers` / `stone_arhat` | P-1 各两个（`stone_arhat` 另有 W-2 两个） |
| `escort_loot_split` | V-2b 的主体 |
| `escort_chain_grab` | V-2b 的对照 |
| `bamboo_ambush` | 出城第一步（S-2 / Z-3 / P-1 / W-2 / V-2b 都在引） |
| `temple_scavenger`（`duel_standoff`） | 矩阵断言 #4 的 1v1 基线 |
| `blackwind_patrol`（`skirmish_1v3`） | 矩阵断言 #4/#6 的 1v3 载体 |
| `escort_looter`（`duel_rival`） | 菜单战斗默认模板（`SkeletonMain.MENU_ENCOUNTER`） |
| `jingang_trial`（`pareto_boss_control`） | boss + Pareto |

**11/11 全部有主。** 而「加第 12 格」这条路今天**走不通**，因为它要碰**不在我 owns** 的东西：
`SkeletonBattleLog.WORLD_ENCOUNTER_NAME`（世界叙事名）· `SkeletonGameState.BATTLE_SPOILS`（战利品登记）·
`test_world_screen.gd` / `test_world_encounter.gd` 里那两条「13 个 `enc.*` 全跑」的计数门。
**故本棒的选择是：改那个「复量之后结论仍然成立」的格子，并把复量结果贴在 §3.4。**
**这条结构性事实本身该进 BACKLOG**：再往下走一两棒，「改内容 = 弄脏某人的 CI」会变成常态。

### 7.3 🟡 我不同意「`qi_regen` 只是一个装配参数」这个默认读法

全仓 46 份模板的 `qi_regen` 取值在 **玩家侧 5..12 / 敌方侧 2..3**，从没有人把它当**内容旋钮**用过。
**但它是今天唯一能碰到「内力」这条轴的内容通道** —— 我核过：
`StatusDef.STAT_MOD_KEYS` 是 `["attack","defense","speed","evasion"]` 的**闭集**，
**hp/qi 是资源不是属性**（文件头原话），故**没有任何一条 status 能改内力回复**；
玩家的 `inner`（= `qi_max`）由 GameState 注入、被 `SkeletonWorldEncounter.assemble` 覆盖，
**per-encounter 改不了**。**于是「这一格给不给你喘息」只有 `units[].qi_regen` 一个开关。**
这条我写进 STATUS，免得下一棒去找一个不存在的 status 字段。

### 7.4 我自己这一棒最该被质疑的四处

- **一次玩家侧实测都没有，而这一格的「战前可见性」是零。**「内力不足」只在**战斗里**看得见
  （`SkeletonBattleLog.REASON_TEXT["insufficient_qi"] = "内力不足"`），**战前世界屏一个字都读不到**
  —— 与 W-2 §5.1 / V-2b 抓到的是同一个洞，而本棒同样没有权限改。**要显示什么写在 §八。**
- **「0」是这个旋钮的极端点，我没有扫过中间档**（1/2/3）。选 0 的理由是它是 schema 的 identity
  且**两侧同值 = 一条规则**，但「1 会不会更好」我没量过。**首拍（provisional），已记进 STATUS。**
- **这一格明显变简单了**（§2.4），而这是**连续第二棒**把宿主格推简单。我照实报告并把修法留给下一棒，
  **没有顺手加敌人属性补回来** —— 那会让本棒的自变量从一个变成三个，`--matrix` 与 Y-1 的读数都得重新解释。
- **出口判据仍然是跨遭遇比较。** 我用了两个未被碰过的对照，并证明其中一个**改前与本格统计上分不出来**
  （§3.1，两窗口 CI 都跨 0），另给了同格 before/after 配对（−42.66 / −38.28）与同格 2×2 内容分解
  作为交叉证据 —— 但「跨遭遇比较」这件事本身仍是本棒最软的一环，同 V-2b §7.4。

---

## 八、世界屏需要显示什么（交给下一棒，本棒不改 skeleton 一个字节）

**要显示的一句话**：这一格**双方内力都不回复**（`qi_regen 0`）。

**为什么是必须的**：玩家在世界屏上按「去废镖局」之前，今天读得到「你打倒过谁几次」（P-2 `tally`）、
「你身上有什么词条」（R-2 `exposure`）、「boss 那格敌人抗什么」（Q-4 `boss_exposure`），
**唯独读不到「这一格会不会让你的武学打不出来」** —— 而那正是本棒新造的那条轴。
**「战斗里看得见」与「战前就知道」是两件事**（W-2 §5.1 原话）。

**它便宜在哪（我核过链路，下一棒可以直接抄）**：

- 数据源是 `EncounterSetup.units[].qi_regen`，而 `tile.encounter_tables → WorldEncounterTrigger →
  EncounterSetup` **整条链已经在 `check_lab_boundary` 的白名单上**（R-2 §2.2 逐条核过，
  P-2 的 `tally` 就是走的这条路）—— **不需要动 `tools/`，不需要新的白名单条目**。
- 形状照 `_tile_tally` / `_boss_exposure_rows` 的先例：`SkeletonMain.world_context` 加**第 14 个顶层键**
  （如 `conditions`），`shot_runner` 那边**一个字节都不用改**（它已经把要用的目录传进来了）。
- 缺省必须是**整行不出现**（不编数、不留半句话）—— 同 `exposure` / `boss_exposure` 的既定降级。

**建议的文案（我给形状，不给最终措辞）**：「废镖局·夺甲贼：**此地憋气，双方内力不复**（内力回复 0/回合）」。
**别写成「难度：难」** —— 这一格对速杀 build 几乎没变（`oneshot` 80.47 → 80.24），
对锁场流是天翻地覆（0.56 → 25.99）。**它不是一个难度标签，是一条会让某些 build 打不出来的条件。**

---

## 九、报数纪律自查

| 要求 | 本报告怎么做的 |
|---|---|
| 分布性陈述必须报**样本数** | 每张表都带 n：§一 是全量点数（11 / 46 份文件），§二.3 与 §三 是 400/格·窗口，§三.3 那两张 11 格表是 200/格，§三.5 另有 n=2000 两窗口，§四 那道门是 20 颗定值 seed（逐场断言，非分布陈述） |
| 必须报 **seed 的取法** | §3.1：`new_game(s)` 同时播 `next_seed` 与 `run_seed` → 400 场是互不相同的骰子，不是一颗骰子用 N 次 |
| **不许用少量共享 seed 的样本做分布陈述** | §二.3 / §三.2 一律两个**互不重叠**窗口（`1..400` / `1001..1400`）；§三.3 那两张 11 格表是**单窗口 n=200 的对比读数**，全文标注，**四个出口 CI 一个都不来自它们** |
| **0 命中报 rule of three 95% 上界** | 本报告的 0 有三处：① §一.2 `delay`/`rescue`/`seize` 的「0 份内容 / 0 条测试」是**全量枚举的确定性事实**，不是抽样（46 份模板逐份读 + 全仓 grep），故不适用 rule of three；② §三.3 `control` 在 `temple_scavenger` 的 `0.00 · 0.00%`（n=200 全场满血收工）→ 若当成「必然无伤」读，95% 上界 **3/200 = 1.50%**；③ §四.2 变异体里的「红字读数」是证明红、不是分布陈述 |
| **策略/build 相关读数必须写成「某 build + 某装备状态 + 某遭遇下的」** | §3.1 整节是作用域声明；每张表都带 build + 装备（一律零装备，§3.4 那张单件注明）+ 遭遇 |
| **不许把条件概率当无条件风险** | §3.1 末明写这是条件层（已经打起来之后）；§3.5 那四个数是**含约 70% 空步**的 policy 层读数，与其余表分开列 |
| **引用别人报告的数字前先查它是不是陈旧事实** | §0.1 逐字复算 R-1 四个 + V-2b 六个 CI + 出城第一步四个窗口；**主动点名三处**：① Z-3 的「3.25%/5.25%」（S-2 后过期）② **R-1 押在 `escort_ironclad` 的两个 CI 被本棒改动了，§3.4 给出改后读数**③ **V-1b §一那张 `--loopsim` 七条 policy 全表在 V-2b 之前就已过期，本棒让它更远一格**（§3.6） |
| **「全部/无一」的断言先跑全量点数** | 「11/11 都是 `defeat`」= 11 份触发器逐份解析，**并补上第二个触发器目录（`crime_law_lab` 的 2 份）把全集数成 13**（§1.1 的 ⚠️ 框，本报告草稿自己也差点抄漏这一条）；「`delay`/`rescue`/`seize` 零使用」= **46 份模板逐份读 + 四个 lab 全部 `.gd` 全量 grep**；「40/44 逐位相同」= 44 个 cell 全比，不是抽样；「全仓只有这一格全员断供」= **46 份逐份扫，且它是门里的一条断言** |
| 均值精度要交代 | §3.2 每一格都给配对 95% CI **与逐场场数**（288–331/400 同向） |
| 改前/改后必须是同一把尺子 | §0.1 尺子自证；§3.3 的 40/44 与 §2.3 的 2×2 都是**同一支探针跑的多份内容状态**，同 seed 配对、**比向量不比均值** |
| **「多输入」≠「多内容」** | §4.1 那道门的 b2 与前提③ 就是照这条写的；M2 只红 A 组、M3 只红 b 组 = **两半各有独立的牙** |
| **量纲错自查** | 三处：① 「敌人**能不能被震晕**」（V-2b 的 `control_toughness`，开关）与「**玩家还剩多少内力**」（本棒的 `qi_regen`，资源）**全文分开写、从不并称**；② 「objective **枚举里有五个值**」与「objective **在结算里做了什么**」是两件事，§一.2 与 §一.3 分列；③ 「`--sim` 的 objective 达成率」（模板自带玩家）与「运行时全路径的期望失血」（GameState 玩家 + 装备投影）是两把尺子，§2.4 并列时都标了口径 |
| 自己造成的红不许推给别人 | §5.2：`check_docs` 那 +1 是本报告；§3.4：R-1 那两个 CI 是**我改动造成的**，点名并复量 |
| 别人造成的红不许算到自己头上 | §3.6：V-1b 的 `--loopsim` 表在 V-2b 落地时就已过期，本棒只是让它更远一格，照实分开写 |
