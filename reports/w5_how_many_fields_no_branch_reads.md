<!-- W5 只读普查棒：本文件是本棒唯一产出。仓库其余部分零字节改动（含 tools/）。 -->

# W-5 留档：`objective` 不是特例，它是这一类里较轻的一个（2026-08-01）

> # 结论先行（六句）
>
> **① U-3 那条结论我复核了，成立 —— 但 `objective` 不是最坏的那个。**
> `battle_sim.gd` 里 `setup.objective` 只出现在 989 / 990 / 1129 三行
> （`_build_report` / `_objective_result`），`action_executor` / `target_rules` /
> `condition_rules` / `mob_modifiers` / `battle_assembler` / `escape_model` 可执行行**零命中**（我自己 grep 的，见 §1）。
> **但 `encounter_setup.intel_level` 比它更彻底**：46/46 份遭遇都填了、三个不同取值（1×11 / 2×24 / 3×11）、
> loader 还校验 0..3 —— **它连报告都进不去**。`objective` 至少还改两条 harness 断言的 verdict。
>
> **② 全仓 12 份 schema、229 个「字段 / 枚举值」逐个判完：🟢 120 · 🟡 31 · 🔴 37 · ⚫ 29 · schema_version 12。**
> 「🔴 只有 `rescue`/`seize` 两个」——**不是**。**🔴 有 37 个**，分布在 9 份 schema 里，
> 其中 **11 个是 `required: true` 或全量填写的必填面**（`terrain` / `zone.width` / `zone.height` / `school` …）。
>
> **③ 最值得点名的三个，都比 `objective` 更难辩护：**
> **`skill.aoe`** —— 4 招填了 `{"shape":"adjacent_all","size":1}`，`skill_def.gd` 之外**零消费**；
> 真正的 AoE 是 `target_rule: all_adjacent_enemies`（`target_rules.gd:82-88`）。
> **`world_tile.terrain`** —— `required: true` + 专有 registry + linter R5 守着，7 份 tile 六个不同取值，**零消费**。
> **`loadout.grade`** —— 13 份 loadout 三个取值，**只被 `sim_analysis` 读**（矩阵格坐标 + 断言 gate）：
> 改它会改变哪几条断言开火，**改不了一点血**。
>
> **④ 这个仓最常见的形状，四档装不下 —— 是「分支在，内容够不到」。**
> `priority_crossbow` / `enemy_leader` 两条目标规则、`role=crossbow`/`leader`、
> `on_turn_start`/`on_crit_dealt`/`on_status_gained` 三个心法触发器、`remove_status` 效果、`visibility.insight`：
> **代码分支真实存在且正确，但今天没有任何一份内容会走到。**
> 按棒书四档它们落进 ⚫（零数据），可那会让人以为「代码也没写」——**恰恰相反，代码写了，内容没跟上。**
> 我在表里加了一列「可达」把这两件事分开。
>
> **⑤ 有一类 🔴 不是腐烂，是「预留 + 有门守着」，我照实分开标了。**
> `tags`（7 份 schema 都有，全仓零引擎消费）唯一的消费者是 `tools/check_content.py` 的 R3；
> `terrain`/`element`/`target_rules_allowed` 的唯一消费者是 R5。
> **它们不是没人读，是只有门在读。** 这比「彻底没人读」好，但代价也在：
> 一道永远会红的门守着一个永远没人查的值，收益是零。
>
> **⑥ 我这套判法会漏什么，写在 §5，不藏在脚注里。**
> 最要命的一类是**键名改写**：`damage_taken_mod_bp` 进 snapshot 时改叫 `damage_taken_delta_bp`
> （`battle_sim.gd:700` → `damage_pipeline.gd:128`）、`range` 因为是 GDScript 保留字改叫 `attack_range`
> （`skill_def.gd:75` → `target_rules.gd:61`）。**这两个我要是没追，就会各误报一个 🔴。**

---

## 〇、产出条件

| 项 | 值 |
|---|---|
| 基线 | 工作树 HEAD `339dea5`；**开工时有两个并行棒在改 `skeleton_lab/**` 与 5 个测试文件（W3）、`docs/journal/` 与 `reports/STAGE_REPORT_*`（W4）**，本棒一个字节都没碰 |
| 本棒改动 | **只有本文件**。零 `.gd` · 零 `.json` · 零 `.tscn` · 零 `docs/` · 零 `README.md` · **零 `tools/`** |
| 方法 | **纯静态**。未跑 godot（`--import` / GUT / `--sim` / `--matrix` 一个都没跑），未跑任何门，未 commit |
| 工具 | 三个一次性 Python 脚本，写在系统临时目录的 scratchpad 下（**不在仓库内**），配方见 §6 |
| 普查面 | `godot/labs/*/data/schemas/*.json` **13 份**（combat 7 / crime_law 2 / loot 2 / world_tile 2）。<br>`godot/data/schemas/`（core 4 份）**不在棒书范围**，未查 |
| 判据面 | `godot/**/*.gd` **63 份非测试源码**（排除 `addons/`）。测试文件**一律不算消费** |
| 数据面 | `godot/labs/*/data/**`（非 schemas）**231 份 JSON**：combat 167 / loot 36 / world_tile 19 / crime_law 9（其中 7 份是 `data/registries/*`，无 schema，不入 §3.2 计数 → 224） |

> ⚠️ **行号的有效期**：本报告的所有 `文件:行号` 是**当时工作树**的读数。
> `combat_lab/**` 与 `world_tile_lab/**` 在本棒全程无人改动，那些行号稳定；
> **但 `skeleton_lab/**` 正被 W3 改着**（收尾时 `git status` 显示 `battle_log.gd` / `main.gd` /
> `world_screen.gd` / `world_encounter.gd` 都是 ` M`）。
> **本报告引用 skeleton 侧的行号（`main.gd:400/494/999/1089` · `game_state.gd:1723/1786` ·
> `world_screen.gd:1109` 等）随时可能漂移，但那几条都是 🟢 判定的佐证、不是任何 🔴 的依据** ——
> **37 个 🔴 一个都不依赖 skeleton 侧的行号**（它们的判据全是「非测试 `.gd` 全量零命中」，
> 而零命中这件事不会因为 W3 改了几行而变成有命中，除非 W3 恰好新接了某个死字段）。

---

## 一、先核 U-3 那条：`objective` 到底进不进结算

### 1.1 我自己 grep 的读数（不转述 U-3）

`objective` 在**非测试 `.gd` 可执行行**（去掉注释）的**全部 42 处命中**，逐文件：

| 文件 | 命中 | 在哪个函数 |
|---|---:|---|
| `combat_lab/battle_sim.gd` | 8 | `_build_report`（989/990/1003/1006）· `_build_outcome`（1031/1074，**以参数形式收，不读 setup**）· `_objective_result`（1128/1129） |
| `combat_lab/encounter_setup.gd` | 5 | 字段定义 45 / `from_dict` 85·88 / `to_dict` 159 / KEYS 表 29（**loader，不是消费**） |
| `combat_lab/sim/sim_analysis.gd` | 26 | 见 §1.2 |
| `combat_lab/sim/sim_runner.gd` | 2 | `_build_meta` 327 · `_trim` 494（**报告 meta**） |
| `skeleton_lab/battle_log.gd` | 1 | `_header` 739（**战报抬头那行中文**） |

**`action_executor.gd` / `target_rules.gd` / `condition_rules.gd` / `mob_modifiers.gd` /
`battle_assembler.gd` / `escape_model.gd` / `damage_pipeline.gd` / `qi_model.gd` /
`passive_resolver.gd`：一处都没有。** `skeleton_lab/game_state.gd`（含 `advance_after_battle`）
读 `outcome`，**`objective_result` 零命中** —— U-3 这一句也复核成立。

**判：U-3 §1.3 的结论成立。** `objective` 不进主循环、不改胜负、不改回合上限、不改任何单位行为。

### 1.2 一处需要把话说得更准的地方（不是推翻，是收紧）

U-3 §1.3 写的是「只出现在报告构造」，并在消费侧一句带过「`sim_analysis.gd` 读它做统计」。
**实测它在 `sim_analysis` 里不止是统计，它是两条断言的 gate**：

```
sim_analysis.gd:211   if stance == "kill" and pc == 1 and et >= 6 and objective == "defeat" and grade == "normal" ...
sim_analysis.gd:216   elif stance == "kill" and pc == 1 and et >= 6 and objective == "defeat":
sim_analysis.gd:295   if objective == "defeat":            # 断言 #9「farm 遭遇中位战斗 ≤ N 回合」
```

→ **把一个 scenario 的 `objective` 从 `defeat` 改成别的，断言 #1 与 #9 会从 `V_PASS`/`V_MEASURED` 变成 `V_NA`。**
这仍然只是**报告层**的可观测变化（失血一个点不变，U-3 的判决不受影响），
但 U-3 §1.3 那句「可观测的变化恰好只有两处：报告里那个字段的值，和战报抬头那行中文」**少数了一处**。
**改成三处**：加上 `--sim`/`--matrix` 报告里 #1 与 #9 的 verdict。

### 1.3 `_objective_result` 的通配分支（原样，`battle_sim.gd:1127-1137`）

```gdscript
## objective 达成判定（独立于 result；T1 provisional，rescue/seize 占位按 win）。
static func _objective_result(setup: EncounterSetup, result: String) -> String:
	match setup.objective:
		"defeat":  return "success" if result == RESULT_WIN else "fail"
		"escape":  return "success" if result == RESULT_ESCAPE else "fail"
		"delay":   return "success" if result != RESULT_LOSE else "fail"
		_:         return "success" if result == RESULT_WIN else "fail"
```

`rescue`/`seize` 落 `_` 分支 = 与 `defeat` 逐字相同 —— U-3 这一条也复核成立。
**但按棒书的四档定义，它们同时满足 🔴（无分支）与 ⚫（零数据）** —— 两档打架，我按「零数据优先」判 ⚫，
并在表里注明「且无分支」。**这不是我在挑字眼：全仓 29 个 ⚫ 里，有 12 个同时是「无分支」，17 个是「有分支但没内容」，
这两种东西的修法完全不同**（前者要写引擎，后者要写内容）。

---

## 二、全仓普查表（12 份 schema · 229 个字段/枚举值）

**判定口径**（每一档的准入条件，先写清楚再上表）：

| 档 | 准入条件 |
|---|---|
| 🟢 **进结算** | **loader / 报告构造 / UI 之外**，有一条代码分支或算式消费它，且该消费能改变战斗或世界的数值状态。给**消费行位置** |
| 🟡 **只进展示** | 只被报告构造（`_build_report`/`_build_meta`）、markdown 渲染、UI 文案、harness 断言 verdict 消费 |
| 🔴 **死字段/死值** | 有 ≥1 份数据填它，但**除 loader 自身（`from_dict`/`to_dict`/KEYS 表）与该 loader 的 drift 测试外，全仓零消费**。给**我搜过哪些地方** |
| ⚫ **零数据** | **没有任何数据文件填过它**（含：字段缺省、或枚举值从未出现）。与「有没有分支」正交，故另设「可达」列 |
| ⚙ | `schema_version`：12 份 schema 都有，全部由各自 loader 做 fail-loud 版本门。既非结算也非展示，单列 |

**「可达」列**：✔=今天的内容能走到这条分支；✘=分支存在但今天的内容一次都走不到；—=不适用。

### 2.1 `combat_lab/encounter_setup.schema.json`（46 份数据 · 24 项）

| 字段 / 值 | 档 | 可达 | 依据 |
|---|:--:|:--:|---|
| `id` | 🟢 | ✔ | `world_encounter.gd:80-88` 按 ID 找模板文件 |
| `topology_id` | 🟢 | ✔ | `battle_assembler.assemble` 载 arena |
| `units` / `unit.id` / `unit.zone` | 🟢 | ✔ | `battle_assembler._unit_state`；`battle_view` 全程用 |
| `unit.cell` | 🟢 | ✔ | `target_rules.gd:205-206` `_cheb` 同 zone tie-break |
| `unit.character` | 🟢 | ✔ | core `CharacterState` → hp/qi/七维 |
| `unit.loadout_id` | 🟢 | ✔ | `battle_sim._take_turn` 取 loadout |
| `unit.roles` | 🟢 | ✔ | `target_rules.gd:135` `_by_role` → `view.has_role`（`battle_view.gd:198`） |
| ↳ token `controller` | 🟢 | ✔ | 12 份 encounter 填；`priority_controller` 有 5 处 loadout 在用 |
| ↳ token `crossbow` | 🟢 | **✘** | 6 份 encounter 填，但**没有任何 loadout 选 `priority_crossbow`** → 分支永不进 |
| ↳ token `leader` | 🟢 | **✘** | 5 份填，`enemy_leader` 规则同上，零 loadout 选用 |
| `unit.qi_regen` | 🟢 | ✔ | `battle_sim.gd:219` `QiModel.regen` |
| `unit.escape_threshold` | 🟢 | ✔ | `battle_sim.gd:953` `_check_terminal` |
| `unit.wave` | 🟢 | ✔ | `battle_sim.gd:329-342` `_reinforce` |
| `side.player` / `side.enemy` | 🟢 | ✔ | `target_rules._reachable:120-124` 分侧 |
| `display_name` | 🟡 | ✔ | 只进 UI（`world_screen` / `battle_log`） |
| `doctrine` | 🟡 | ✔ | **只进 `battle_sim.gd:991` `"doctrine_used"`**。10 份数据填 `capture_priority`，**该字符串全仓 `.gd` 零命中** |
| `sweep_allowed` | 🟡 | ✔ | 只进 `sim_runner._build_meta:328` + `sim_analysis.render_markdown:630` 的表格文字。**零分支** |
| `objective.defeat` | 🟡 | ✔ | `battle_sim:1129` + `sim_analysis:211/216/295`（见 §1） |
| `objective.escape` | 🟡 | ✔ | 同上。注意 `RESULT_ESCAPE` 由 `escape_progress>=escape_threshold` 驱动，**不读 objective** |
| **`intel_level`** | **🔴** | — | 46/46 填、取值 1/2/3、loader 校验 0..3（`encounter_setup.gd:102-107`）。**搜过：全部 63 份非测试 `.gd` 逐行 grep `intel_level` → 只有 `encounter_setup.gd` 的 7 行（KEYS 表 30 / 字段 48 / `from_dict` 102-107 / `to_dict` 162）+ `test_encounter_setup.gd` 12 行。报告 meta 不带它，UI 不读它，linter 不查它。** |
| `objective.delay` | ⚫ | ✔ | 0 份数据。分支在（`battle_sim:1133`，判据是「不输」） |
| `objective.rescue` / `.seize` | ⚫ | **✘** | 0 份数据 **且无分支**（落 `_`） |
| `schema_version` | ⚙ | — | `encounter_setup.gd:59-62` 版本门 |

**小计**：🟢 14 · 🟡 5 · 🔴 1 · ⚫ 3 · ⚙ 1

### 2.2 `combat_lab/skill_def.schema.json`（18 份数据 · 51 项）

| 字段 / 值 | 档 | 可达 | 依据 |
|---|:--:|:--:|---|
| `id` | 🟢 | ✔ | loadout `slots[].skill_id` 引用 |
| `cooldown` | 🟢 | ✔ | `battle_sim.gd:468-469` |
| `qi_cost` | 🟢 | ✔ | `action_executor.gd:245` · `battle_sim.gd:465-466` |
| `range` | 🟢 | ✔ | **键名改写**：`skill_def.gd:75 attack_range`（`range` 是 GDScript 保留字）→ `target_rules.gd:61` |
| `power` | 🟢 | ✔ | `battle_sim.gd:663` `_damage_snapshot` |
| `element` | 🟢 | ✔ | `battle_sim.gd:685` → `_eff_resist_field:741` |
| `accuracy_mod` | 🟢 | ✔ | `battle_sim.gd:528` |
| `crit_chance_mod_bp` / `crit_mult_mod_bp` | 🟢 | ✔ | `battle_sim.gd:676/677`（后者改名 `crit_mult_delta_bp`） |
| `lifesteal_bp` / `qi_steal_bp` | 🟢 | ✔ | `damage_pipeline.gd:222/224` |
| `target_rule_default` | 🟢 | ✔ | `action_executor.gd:251` |
| `effects` + `.status`/`.stacks`/`.duration`/`.chance`/`.amount` | 🟢 | ✔ | `battle_sim._apply_one_effect:836-859`（`chance` 掷骰在 838） |
| `damage_type.physical` / `.internal` | 🟢 | ✔ | `damage_pipeline.gd:157` `if String(snap["dmg_type"]) != "physical"` → 内伤 ÷2 |
| `action_type.buff` | 🟢 | ✔ | `battle_sim.gd:456` 无伤 buff 出招（跳过命中掷骰） |
| `effect_type.apply_status` | 🟢 | ✔ | `battle_sim.gd:846` |
| `effect_type.shield` | 🟢 | ✔ | `battle_sim.gd:841`（数据在 mindlaw 侧，3 处） |
| `display_name` | 🟡 | ✔ | UI |
| **`school`** | **🔴** | — | **必填**（`required: true`），18/18 填（external×13 / internal×5）。**搜过：63 份非测试 `.gd` grep `school` → 只有 `skill_def.gd` 5 行；`test_skill_def.gd` 50 行 + 另 4 份测试的 fixture 构造。战斗/UI/linter 全部零命中。** |
| ↳ `school.external` / `.internal` | 🔴 | — | 同上 |
| **`aoe`（`shape` + `size` 整段）** | **🔴** | — | 4 份数据填 `{adjacent_all,1}`。**搜过：`aoe` 在非测试 `.gd` 里 29 处命中全部在 `skill_def.gd`（字段 76 / `from_dict` 154-158 / `to_dict` 231 / `_normalize_aoe` 334-353）**，`battle_sim`/`action_executor`/`target_rules`/`damage_pipeline` 零命中。**真正的 AoE 是 `target_rule: all_adjacent_enemies`（`target_rules.gd:82-88` 返回全部邻接敌）。** ⚠️ `target_rule_registry.json` 里 `densest_cell_enemy` 的 doc 写着「AoE 溅射由 sim 依 skill.aoe 从锚点展开（C7）」——**那句话描述的代码不存在** |
| ↳ `aoe_shape.adjacent_all` | 🔴 | — | 同上 |
| **`target_rules_allowed`** | **🔴** | — | 18/18 填，34 个条目。**loader 只用它做一次自洽检查**（`skill_def.gd:191`：`target_rule_default ∈ target_rules_allowed`）；**运行时真正用的 `slots[].target_rule` 从不与它比对**（`action_executor.gd:249-251` 直接取 row 的 rule 或 skill 的 default）。`check_content.py` R5 只查它 ∈ 全局 12 规则 registry，不查交集。→ **一份没有任何门在执行的许可清单。**（实测：今天 73 个 loadout 槽位 **0 违规**，但那是运气不是门） |
| `tags` | 🔴 | — | 见 §2.7 「`tags` 专条」 |
| **`effect_type.damage`** | **🔴** | — | **15 招填了 `"effects": [{"type": "damage"}]`**（如 `pofeng_dao.json`），而 `battle_sim.gd:834-835` 是 `if etype == "damage" ... : return state  # 伤害由主结算处理`。**该条目是纯装饰**：伤害来自 `power`，effect 里连 `amount` 都没有 |
| `action_type.attack` / `.control` | 🔴 | — | 全仓唯一读 `action_type` 的分支是 `== "buff"`。`attack`（13 招）与 `control`（4 招）**走同一条路，无任何分支区分** |
| `armor_pen_flat` | ⚫ | ✔ | **0 份数据**（skill 侧 + status 侧都是 0）。代码是活的：`battle_sim.gd:684` → `damage_pipeline.gd:156` |
| `charges_per_battle`（skill 侧） | ⚫ | ✔ | 0 份 skill 填（默认 null=不限）。分支在 `action_executor.gd:236-237` |
| `momentum_generate` / `momentum_cost` / `variant_of` | ⚫ | **✘** | 0 数据 **且非测试 `.gd` 零命中**（T3 占位，schema doc 自陈） |
| `consume_status` | ⚫ | **✘** | 0 数据。分支在 `target_rules.gd:92`（`enemy_with_status`），但**没有任何 loadout 选那条规则** → 双重不可达 |
| `school.lightness` / `.arts` | ⚫ | — | 0 数据（且字段本身 🔴） |
| `action_type.heal` / `.move` | ⚫ | ✘ | 0 数据，无分支 |
| `aoe_shape.single`/`row`/`column`/`cross` | ⚫ | ✘ | 0 数据（`single` 是 loader 默认值，无数据文件写过） |
| `effect_type.remove_status` | ⚫ | ✔ | 0 数据。**分支是完整实现的**（`battle_sim.gd:852-860`），另有 `action_executor.gd:163` 读它判「本招能否自解」 |
| `effect_type.move_self` / `.move_target` | ⚫ | ✘ | 0 数据；`battle_sim.gd:834` 与 `damage` 同列 → 显式 no-op（「T1 无格移动」） |
| `schema_version` | ⚙ | — | `skill_def.gd:103-106` |

**小计**：🟢 23 · 🟡 1 · 🔴 9 · ⚫ 17 · ⚙ 1

### 2.3 `combat_lab/status_def.schema.json`（24 份数据 · 30 项）—— **本仓最健康的一份**

| 字段 / 值 | 档 | 依据 |
|---|:--:|---|
| `id` · `stat_mods` · `low_hp_attack_ramp` · `crit_chance_mod_bp` · `crit_mult_mod_bp` · `lifesteal_bp` · `qi_steal_bp` · `resists` · `damage_taken_mod_bp` · `reflect_bp` · `immune` · `flat_reduction` · `control_toughness` · `dot.amount` · `immobilize` · `max_stacks` | 🟢 ×16 | `battle_sim.gd:1272-1284`（stat_mods / low_hp ramp）· `741`（resists）· `700`→`damage_pipeline:128`（**改名 `damage_taken_delta_bp`**）· `703`→`damage_pipeline:231`（reflect）· `702`→`damage_pipeline:201`（immune）· `701`→`damage_pipeline:162`（flat_reduction）· `255/883-886`（control_toughness）· `248-253`（dot）· `882/1314`（action_gate/immobilize）· `870/903/915`（max_stacks） |
| `action_gate.none` / `.skip` | 🟢 ×2 | `battle_sim.gd:1314` `_is_stunned` |
| `stack_rule.refresh_duration` / `.add_stacks` / `.both` | 🟢 ×3 | `battle_sim.gd:902/904` |
| `stack_scaling.none` / `.linear` | 🟢 ×2 | `battle_sim.gd:250/721/742/764/1274/1282`（六处独立缩放点） |
| `dot_damage_type.physical` / `.internal` | 🟢 ×2 | `battle_sim.gd:253` → dot 事件 → `damage_pipeline` |
| `display_name` | 🟡 | UI |
| `tags` | 🔴 | 见 §2.7 |
| `armor_pen_flat` | ⚫ | 0 数据（同 skill 侧） |
| `consume_tag` | ⚫ | 0 数据 **且非测试 `.gd` 零命中**（T3 占位） |
| `schema_version` | ⚙ | |

**小计**：🟢 25 · 🟡 1 · 🔴 1 · ⚫ 2 · ⚙ 1 —— **30 项里只有 4 项不进结算，而那 4 项都自陈是占位。**

### 2.4 `combat_lab/loadout_def.schema.json`（36 份数据 · 17 项）

| 字段 / 值 | 档 | 可达 | 依据 |
|---|:--:|:--:|---|
| `character_id` · `passive_id` · `slots` · `slot.skill_id` · `slot.target_rule` · `slot.conditions` · `condition.kind` · `condition.status` | 🟢 ×8 | `battle_sim.gd:813-826`（passive）· `action_executor.gd:82-105/249-251` · `condition_rules` |
| `stance.breakout` | 🟢 | ✔ | `action_executor.gd:121/135`（**唯一被分支的 stance 值**：隐藏行 + 兜底行都只对 breakout 开） |
| **`grade.normal` / `.master` / `.control`** | **🟡 ×3** | ✔ | **只被 `sim_analysis` 读**：`classify_cell:766-780`（矩阵格坐标）· `_eval_assertions:211/231/236/249/266`（断言 #1/#2/#3 的 gate）· `_cross_assert_5/6:983/1032`。**`battle_sim`/`action_executor`/`damage_pipeline` 零命中 → 改 grade 改不了一点血** |
| `stance.kill` | 🟡 | ✔ | 32 份数据。**无结算分支**（它是 `!= breakout` 的那一侧）；只进 `sim_analysis` 的矩阵坐标 |
| **`lightness_id`** | **🔴** | — | 35/36 份 loadout 填了这个键，**全部是 `""`**。**搜过：非测试 `.gd` grep `lightness_id` → 只有 `loadout_def.gd` 4 行 + `test_loadout_def.gd` 3 行。** 轻功系统今天不存在 |
| `stance.cautious` / `.snatch` | ⚫ ×2 | ✘ | 0 数据、无分支（schema doc 自陈「T1 只实装 kill/breakout」） |
| `schema_version` | ⚙ | | |

**小计**：🟢 9 · 🟡 4 · 🔴 1 · ⚫ 2 · ⚙ 1

### 2.5 `combat_lab/mindlaw_def.schema.json`（6 份数据 · 14 项）

| 字段 / 值 | 档 | 可达 | 依据 |
|---|:--:|:--:|---|
| `id` · `trigger_param` · `effects` · `charges_per_battle` | 🟢 ×4 | `passive_resolver.gd:63-67/78/85` |
| `trigger.on_battle_start` / `.on_hit_taken` / `.on_kill` / `.on_hp_below` | 🟢 ×4 | `battle_sim.gd:173/539/642/644` |
| `display_name` | 🟡 | | UI |
| `tags` | 🔴 | — | 见 §2.7 |
| `trigger.on_turn_start` | ⚫ | ✔ | 0 数据。**`battle_sim.gd:190` 每回合都在发这个事件，没有一门心法订阅** |
| `trigger.on_crit_dealt` | ⚫ | ✔ | 0 数据；`battle_sim.gd:588` 在发 |
| `trigger.on_status_gained` | ⚫ | ✔ | 0 数据；`battle_sim.gd:922` 在发，`passive_resolver.gd:83` 在判 |
| `schema_version` | ⚙ | | |

**小计**：🟢 8 · 🟡 1 · 🔴 1 · ⚫ 3 · ⚙ 1
**这一份是「⚫ = 内容没跟上」的纯样本**：**7 个触发器引擎全部实装并每场都在发，内容只订阅了 4 个。**

### 2.6 `combat_lab/tactical_map_spec.schema.json`（3 份数据 · 17 项）

| 字段 / 值 | 档 | 依据 |
|---|:--:|---|
| `id` · `zones` · `zone.id` · `contact_edges` · `edge.a` · `edge.b` · `exit_zone` · `enemy_max_onfield` · `reinforce_zones` | 🟢 ×9 | `battle_view.gd:50`（边）· `action_executor.gd:196/318` + `target_rules.gd:142`（exit_zone）· `battle_sim.gd:315`（onfield 闸门）· `battle_assembler.gd:90-104`（增援位） |
| `owner.enemy` | 🟢 | `battle_view.gd:246` `enemy_contact_count`（→ 包围/pincer） |
| `display_name` | 🟡 | UI |
| **`zone.width` / `zone.height`** | **🔴 ×2** | **两个都是 `required: true`**，10 个 zone 全填（1..3）。**搜过：非测试 `.gd` 里 `.width` / `["width"]` / `.height` / `["height"]` 正则**各 **0 命中**；`tactical_map_spec.gd:205-220` 只做 `_req_pos_int` 校验后原样装进 dict。**格子尺寸从不参与任何判定**——同 zone 内距离用 `cell` 的 Chebyshev（`target_rules.gd:205`），从不检查 cell 是否越界 |
| `owner.player` / `.neutral` | 🔴 ×2 | 全仓唯一读 owner 的分支是 `== "enemy"`。`player`（3 个 zone）与 `neutral`（2 个）**在运行时逐字等价**，区别只在 loader 的「至少一个 player + 一个 enemy」装载校验 |
| `zone.tags` | ⚫ | 10/10 zone 都是 `[]`（schema doc 自陈「结构占位，seed 留空」） |
| `schema_version` | ⚙ | |

**小计**：🟢 10 · 🟡 1 · 🔴 4 · ⚫ 1 · ⚙ 1

### 2.7 `tags` 专条 —— 7 份 schema 都有它，引擎里一处都不读

`SkillDef.tags`（33 个条目）· `StatusDef.tags`（18）· `MindlawDef.tags`（2）·
`WorldTileState.tags`（16）· `zone.tags`（0）· `CrimeDef.tags`（6）· `ItemDef.tags`（64）
—— **合计 139 个 tag 条目。**

**搜过**：非测试 `.gd` 全量 grep `tags` → 15 处命中，全部是
`core/tag_registry.gd` 自身（11）+ `bench_replay.gd` 的 fixture（1）+
`skeleton_lab/battle_view.gd:93-97` 一个同名局部变量（3）。
**再 grep `TagRegistry` → 15 处，全在 `core/tag_registry.gd` 内部。**
→ **`TagRegistry` 在运行时从来没有被任何一处调用过。**

**唯一的消费者是 `tools/check_content.py` 的 R3**（按 schema `lint.tag_fields` 的 domain 校验登记）。
**故 `tags` 是一个「只有门在读」的字段。** 我把它记 🔴，但要说清楚：
这不是失误，是**有意识的预留 + 有门守着**。代价照实写：
今天每加一个 tag 都要动 `data/tags/tag_registry.json`、要过 R3、要过 `ids_and_tags.md` 登记，
**而这笔开销换回来的运行时行为是零。**

同型的还有：`terrain` / `element` / `target_rules_allowed` / `slots[].target_rule` / `condition.kind`
—— 它们的 registry 成员校验也只有 R5 在做。区别是 `element` / `target_rule` / `condition.kind`
**另有真实的运行时消费者**（🟢），而 `terrain` / `target_rules_allowed` **没有**（🔴）。

### 2.8 `combat_lab/validation_case.schema.json`（30 份数据 · 20 项）—— **整份 schema 零 🟢**

这是 harness manifest（`case.dp2.*`），按构造就不该进结算 —— 但它内部同样有死字段：

| 字段 / 值 | 档 | 依据 |
|---|:--:|---|
| `id` · `base_scenario` · `archetype` · `pair_id` · `threshold_bp` | 🟡 ×5 | `sim_analysis.load_case_manifest:798-799`（index 键）· `sim_runner._build_meta:351-369` · `sim_analysis._evaluate_pareto:1286-1301` |
| `power_tier` ×3 值 · `matrix_role` ×2 值 · `rearrange_role` ×3 值 | 🟡 ×8 | `sim_analysis.classify_cell:767` · `:770` · `_cross_assert_*` |
| **`metric.objective_success_bp`** | **🔴** | 30/30 份都声明这一个值。**搜过：非测试 `.gd` grep `metric` → 0 命中。** harness 把指标写死在 `sim_analysis` 里，manifest 那一行没人读 |
| **`seed_start`** | **🔴** | 30/30 填 `1`。**grep 0 命中** —— 种子来自命令行 `--seed` |
| **`runs`** | **🔴** | 30/30 填 `300`。`sim_runner._build_meta:351-369` 逐键取 case_entry 的 8 个键，**`runs` 不在其中** —— 场次来自 `--runs` |
| **`build_id`** | **🔴** | 30/30 填。同上，不在 `_build_meta` 取的 8 个键里（`loop_sim_runner` 里那 4 处 `build_id` 是 skeleton 的同名概念，不是本字段） |
| `variant_role.baseline` / `.candidate` | 🔴 ×2 | `sim_runner.gd:369` 写进 `meta["manifest_variant_role"]`，**`sim_analysis` 里 grep `manifest_variant_role` → 0 命中**。写了没人读 |
| `schema_version` | ⚙ | |

**小计**：🟢 0 · 🟡 13 · 🔴 6 · ⚫ 0 · ⚙ 1
⚠️ **`seed_start: 1` / `runs: 300` 这两个尤其值得点名**：它们看起来像「这个 case 的复现参数」，
**但复现时真正决定读数的是命令行**。有人照着 manifest 写 `--seed 1 --runs 300` 会以为自己在遵守声明，
其实只是巧合一致；有人不照着写，**也不会有任何东西报错**。

### 2.9 `world_tile_lab/world_tile_state.schema.json`（7 份数据 · 24 项）—— **🔴 密度最高的一份**

| 字段 / 值 | 档 | 依据 |
|---|:--:|---|
| `id` · `coords` · `law_heat` · `bandit_activity` · `resource_pools` · `encounter_tables` · `loot_tables` · `travel_cost` · `respawn_day` | 🟢 ×9 | `world_grid.gd:44-45`（coords）· `world_tick.gd:77-87`（law_heat 衰减）+ `crime_ledger.gd:141-166` + `law_sim.gd:215-223`（追捕概率 = `base*law_heat/10000`）· `travel_resolver.gd:102`（`if roll > tile.bandit_activity`）· `world_tick.gd:94-106`（resource_pools/respawn_day）· `game_state.gd:1723`+`main.gd:400/494`（encounter_tables）· `game_state.gd:1786`（loot_tables）· `travel_resolver.gd:59`（travel_cost） |
| `visibility.unknown` / `.rough` / `.known` | 🟢 ×3 | `world_grid.gd:25/91-117` rank + 提升 delta；`game_state.gd:1730-1734` `bandit_disclosure` 三档披露 |
| `display_name` | 🟡 | UI |
| **`terrain`** | **🔴** | **`required: true`** + 专有 `terrain_registry.json` + linter R5。7 份 tile 六个不同取值（ruin×2 / bamboo_forest / camp / hill / mountain / town）。**搜过：非测试 `.gd` grep `terrain` → 只有 `world_tile_state.gd` 7 行（KEYS/字段/`from_dict:109-114`/`to_dict:163`）；`world_grid` / `travel_resolver` / `world_tick` / `game_state` / `world_screen` 零命中**（测试里那 43 处全是必填字段的 fixture 构造） |
| **`danger_tier`** | **🔴** | 7/7 填，取值 0/1/2/3。**非测试 `.gd` grep → 只有 `world_tile_state.gd` 4 行。** 危险度**实际**是 `bandit_activity` 在承担（`travel_resolver.gd:102`），`danger_tier` 是它的一个从没接线的孪生兄弟 |
| **`market_access`** | **🔴** | 7/7 填，取值 0..9000（清河镇 9000、荒野 0）。**非测试 `.gd` grep → 只有 `world_tile_state.gd` 6 行。** 经济系统不存在 |
| `owner_faction` / `nearby_factions` | 🔴 ×2 | 有真值（`faction.black_wind` ×1 / 6 个 nearby 条目）。**非测试 `.gd` grep → 各只有 `world_tile_state.gd` 4 行** |
| `known_pois` / `hidden_pois` | 🔴 ×2 | 4 + 3 个真 POI ID（`poi.qinghe.town.inn` 等）。**非测试 `.gd` grep → 各只有 `world_tile_state.gd` 4 行。** ⚠️ 而 `visibility` 的 schema doc 写着「insight 洞悉（隐藏 POI 揭示）」—— **那条揭示逻辑不存在** |
| `local_seed` | 🔴 | 7/7 填 `0`。零消费（schema doc 自陈「二期 LocalMapSpec 用」） |
| `tags` | 🔴 | 见 §2.7（16 个条目：night_danger / ambush_prone / hidden_path …） |
| `visibility.insight` | ⚫ | 0 数据。**分支在**（`world_grid.gd:25` rank=3；`game_state.gd:1734` 与 `known` 同档），但**没有任何代码会把 tile 提升到 insight**（`_arrival_visibility_deltas` 只发 `VIS_KNOWN` / `VIS_ROUGH`）→ 三重不可达 |
| `schema_version` | ⚙ | |

**小计**：🟢 12 · 🟡 1 · 🔴 9 · ⚫ 1 · ⚙ 1
**24 项里 9 个 🔴 —— 而这 9 个占了这份 schema 「宏观状态」语义的一大半**（地貌 / 危险档 / 市场 / 势力 / POI）。
**今天的世界层实际只在跑四个数**：`law_heat`（追捕）· `bandit_activity`（撞遭遇）· `travel_cost`（天数）· `resource_pools`（搜刮）。

### 2.10 其余四份

| schema | 数据 | 🟢 | 🟡 | 🔴 | ⚫ | ⚙ | 点名 |
|---|---:|---:|---:|---:|---:|---:|---|
| `world_encounter_trigger` | 13 | 2 | 1 | 0 | 0 | 1 | `encounter_id` **🟢**（`world_encounter.gd:73/79-88` 解析 → 载模板）。⚠️ **schema 的 doc 自己写着「当前全部留 null」「无 GDScript 运行时消费者」——这两句今天都是陈旧事实**：13/13 都填了、且 `SkeletonWorldEncounter` 就是它的消费者 |
| `crime_def` | 6 | 4 | 1 | 1 | 0 | 1 | `wanted_delta`/`law_heat_delta`/`bounty_delta` 全 🟢（`crime_ledger.gd:128/133/142-145/149`）；`tags` 🔴 |
| `item_def` | 30 | 7 | 1 | 4 | 0 | 1 | 🟢：`item_type`(`loot_ledger.gd:134/184/237`)·`equip_slot`(`:139`)·`stat_mods`(`build_assembler.gd:95-96`)·`consume_effects`(`loot_ledger.gd:251`)·`grant_status_ids`(`build_assembler.gd:98`)·`learn_skill_id`(`main.gd:999/1089`)。**🔴：`rarity`（30/30 填，四档 rare/uncommon/common/epic，非测试 `.gd` 只有 `item_def.gd` 5 行）· `base_value`（30/30 填真值，同上 5 行）· `grant_skill_ids`（3 份填，`.gd` 零命中，schema doc 自陈「v1 惰性台账不进战斗」）· `tags`（64 个条目）** |
| `loot_table_def` | 5 | 6 | 1 | 0 | 0 | 1 | 全绿：`entries`/`item_id`/`weight`/`roll_count`/`guaranteed` 都在 `loot_system.gd:55-93` |

### 2.11 `crime_law_lab/crime_event.schema.json` —— **不进四档，单列**

这是**运行时记录类型**，按设计就没有 `data/` 内容集（`lint` 段自陈「本段留空以示结构对齐，实际未被消费」）。
把它塞进 ⚫ 是范畴错误，故单列：

| 字段 | 结论 |
|---|---|
| `instance_id` · `crime_id` · `tile_id` · `day` · `victim_faction` | 引擎消费（`crime_ledger.gd:79/124/128/168` 等） |
| **`witnessed`** | **非测试 `.gd` 零命中**（schema doc 自陈「CL3 CrimeLedger 首版不消费」） |
| **`wanted_delta`** | `crime_ledger.commit` **不读**（doc 明写「commit 不消费，权威取 `crime_defs[crime_id].wanted_delta`」）。只被 `crime_sim_runner._crimes_report:349-357` 拿去做报表，**而那里读的还是 def 而不是 event 的值** |

---

## 三、汇总

### 3.1 四档计数（12 份 schema · 229 个「字段 / 枚举值」）

| 档 | 数 | 占比 |
|---|---:|---:|
| 🟢 进结算 | **120** | 52.4% |
| 🟡 只进展示 | **31** | 13.5% |
| 🔴 死字段 / 死枚举值 | **37** | 16.2% |
| ⚫ 零数据 | **29** | 12.7% |
| ⚙ `schema_version`（loader 版本门，12 份 schema 各一） | **12** | 5.2% |

**⚫ 的 29 个再拆一刀**（这一刀比总数重要）：

| ⚫ 的子类 | 数 | 修法 |
|---|---:|---|
| **有分支，内容没跟上**（引擎写好了，没人用） | **17** | 写内容 |
| **无分支，纯占位**（T3 钩子 / schema 保留值） | **12** | 写引擎（或删枚举值） |

**🟢 里另有 3 个是「有分支但今天的内容一次都走不到」**（`role=crossbow`/`leader` 那两条目标规则链）。

### 3.2 逐 schema

| schema | 数据份数 | 🟢 | 🟡 | 🔴 | ⚫ | ⚙ | 合计 |
|---|---:|---:|---:|---:|---:|---:|---:|
| `status_def` | 24 | 25 | 1 | 1 | 2 | 1 | 30 |
| `loot_table_def` | 5 | 6 | 1 | 0 | 0 | 1 | 8 |
| `encounter_setup` | 46 | 14 | 5 | 1 | 3 | 1 | 24 |
| `crime_def` | 6 | 4 | 1 | 1 | 0 | 1 | 7 |
| `world_encounter_trigger` | 13 | 2 | 1 | 0 | 0 | 1 | 4 |
| `mindlaw_def` | 6 | 8 | 1 | 1 | 3 | 1 | 14 |
| `loadout_def` | 36 | 9 | 4 | 1 | 2 | 1 | 17 |
| `skill_def` | 18 | 23 | 1 | **9** | **17** | 1 | 51 |
| `item_def` | 30 | 7 | 1 | **4** | 0 | 1 | 13 |
| `tactical_map_spec` | 3 | 10 | 1 | **4** | 1 | 1 | 17 |
| `validation_case` | 30 | **0** | 13 | **6** | 0 | 1 | 20 |
| `world_tile_state` | 7 | 12 | 1 | **9** | 1 | 1 | 24 |
| **合计** | **224** | **120** | **31** | **37** | **29** | **12** | **229** |

（`crime_event` 的 7 个字段按 §2.11 单列，不入表；`data/registries/*.json` 与 `data/tags/` 不是 schema 化内容，未计。）

### 3.3 三个最值得点名的（外部评审版）

| # | 对象 | 数据面 | 消费面 | 为什么比 `objective` 更难辩护 |
|---|---|---|---|---|
| 1 | **`skill.aoe`** | 4 招填 `{adjacent_all, 1}` | `skill_def.gd:76/154-158/231/334-353` **之外零命中** | 它**看起来就是 AoE 机制本身**。真正的 AoE 在 `target_rules.gd:82-88`（`all_adjacent_enemies`）。而 `target_rule_registry.json` 里 `densest_cell_enemy` 的 doc 还在写「AoE 溅射由 sim 依 skill.aoe 展开」——**词库文档在描述不存在的代码** |
| 2 | **`encounter.intel_level`** | **46/46** 填，三个取值 1/2/3 | `encounter_setup.gd` 的 7 行之外零命中（**连报告 meta 都不带它**） | `objective` 至少进报告、还 gate 两条断言；`intel_level` **一处都没有**。46 份内容为它写了 46 个数字 |
| 3 | **`world_tile.terrain`** | **`required: true`**，7 份 tile 六个取值 | `world_tile_state.gd` 的 7 行之外零命中 | 它是**必填**的，还有一整份 `terrain_registry.json` 和一条 linter R5 规则守着 —— **三层保障守一个没人读的值** |

**并列亚军**（同样够格进送审稿）：
`skill.school`（必填 · 18/18 · 零消费）· `loadout.grade`（三个取值，**只被 `sim_analysis` 读**）·
`zone.width`/`zone.height`（两个必填，正则零命中）· `item.rarity` + `item.base_value`（30/30 填真值，零消费）·
`skill.target_rules_allowed`（**一份没有任何门在执行的许可清单**）·
15 招里的 `"effects":[{"type":"damage"}]`（`battle_sim.gd:834-835` 显式 `return state`）。

---

## 四、我不同意棒书的几条

### 4.1 🔴 我不同意「`objective` 是这类字段的代表」这个隐含前提

棒书要我数「还有多少个像 `objective` 那样的」。**但 `objective` 在这一类里排不进前十**：
它进报告、进战报抬头、gate 两条 harness 断言。**`intel_level` 才是纯粹的那一个**（46/46 填，零去处）。

→ **建议送审稿把那句话改掉**：不是「我没数过这类字段有多少」，而是
**「我们有 37 个这样的值，`objective` 是其中副作用最多的那一个」** —— 后者更难听，但更准，
而且它顺带回答了评审下一个必然会问的问题：「那你怎么知道 `objective` 是最严重的？」

### 4.2 🟡 我不同意四档分类本身 —— 它把两种修法完全相反的东西压成了同一档

⚫「没有任何数据在用」里，**17 个是「引擎写好了、内容没跟上」，12 个是「内容和引擎都没有」**。

- `mindlaw.trigger` 的 `on_turn_start` / `on_crit_dealt` / `on_status_gained`：
  **`battle_sim` 每一回合、每一次暴击、每一次中招都在发这三个事件**（`:190` / `:588` / `:922`），
  `passive_resolver` 也在判 —— **只是六门心法一个都没订阅**。这是一天的内容活。
- `skill.momentum_generate` / `momentum_cost` / `variant_of` / `status.consume_tag`：
  **非测试 `.gd` 零命中**。这是一整棒的引擎活。

**把这两类放同一档，会让「这里还有多少工作」这个数直接失真一倍。**
我在每张表加了「可达」列来补，但**这是我在绕开棒书的分类，不是在执行它** —— 照实说。

### 4.3 🟡 我不同意「linter 放行」这个说法带的暗示

棒书写「schema 收它、linter 放行、没有任何分支消费」。
**实测反过来**：对 `tags`（139 个条目）/ `terrain` / `target_rules_allowed` 而言，
**linter 不是放行者，它是唯一的消费者**。R3/R5 每次都在真查、真会红。

**这改变了结论的性质**：`tags` 不是「没人管」，是「管它的那个人不在游戏里」。
代价是可量化的：每加一个 tag 要动 `tag_registry.json` + 过 R3 + 进 `ids_and_tags.md`，
**换回来的运行时行为是零**。**这笔账该进送审稿，而且它比「有 N 个死字段」更能说明问题** ——
死字段是没做完，而「有门守着的死字段」是**持续在付利息**。

### 4.4 我自己这一棒最该被质疑的四处

- **我一个字节都没跑。** 棒书禁 godot（有并行棒），所以「有分支」全部是读源码读出来的，
  **不是覆盖率数据**。我判 🟢 的 120 项里，可能有若干条分支实际永远走不到（我只标出了我看得见的 3 处）。
- **我把「loader 校验」一律不算消费**，于是 `schema_version`（12 个）单列、
  `target_rules_allowed` 判 🔴（尽管 `skill_def.gd:191` 真的用它做了一次自洽检查）。
  **这个口径是我定的，换个口径这两类会挪档。** 我把口径写在 §2 表头，可以复核。
- **229 这个数依赖于「怎么算一项」。** 我的规则：一个 schema 字段算一项；枚举字段**只算它的值不算字段本身**；
  子对象的键（`unit.*` / `zone.*` / `effect.*`）各算一项。**换个数法总数会变，但四档的比例不会。**
- **`core/` 的 4 份 schema（`character_state` / `game_event` / `save_envelope` / `world_delta`）我没查** ——
  棒书写的是 `godot/labs/**/data/**`。`character_state` 尤其值得下一棒看：它被 46 份 encounter 内嵌。

---

## 五、我这套判法会漏掉哪一类（假阴性来源）

**按「我实际踩到过」排序，不按理论完备性排序。**

1. **键名改写（我踩到 3 次，全部靠人工追才没误判）** —— 最危险的一类。
   - `status.damage_taken_mod_bp` → snapshot 里叫 **`damage_taken_delta_bp`**
     （`battle_sim.gd:700` 写 → `damage_pipeline.gd:128` 读）。只 grep 字段名会判它 🔴。
   - `skill.range` → GDScript 保留字，字段叫 **`attack_range`**（`skill_def.gd:75` → `target_rules.gd:61`）。
   - `skill.crit_mult_mod_bp` → **`crit_mult_delta_bp`**（`battle_sim.gd:677`）。
   **我对每一个准备判 🔴 的字段都追了一遍 snapshot / delta / meta 三条改写路径，但我不能保证追全。**
2. **`Dictionary` 整体透传** —— `libs` / `ctx` / `snap` / `meta` / `state` 这些 dict 一路搬过四五层，
   中途一次字段名都不出现。`control_toughness` 就是整个 dict 传给 `cfg`（`battle_sim.gd:886`）后按键取。
   **一个字段若只在某个 `for k in dict` 里被遍历消费，我一定漏。**
3. **开放键 dict：键名根本不在源码里** —— `stat_mods`（键=属性名）· `resists`（键=element）·
   `resource_pools`（键=commodity）· `consume_effects`（键=效果名）。
   我能判「这个 dict 有没有人读」，**但判不了「这个具体的键有没有人读」**。
   例：`resource_pools` 里 12 个 commodity（`iron_ore` / `snake_gall` / `old_ledger` …）
   我只能说「整个 dict 被 `world_tick` 消费」，**说不出哪几个 commodity 是死的**。
4. **`match` 的通配 `_` 吞掉整组值** —— `_objective_result` 的 `_:` 让 `rescue`/`seize` 与 `defeat` 等价。
   我逐个数了 case 标签，**但如果某个 `_:` 分支里还有二次 if/else 分派，我按「无分支」判就是误报**。
5. **默认值遮蔽** —— 我按「数据文件里有没有这个键」算 ⚫。
   `loadout.lightness_id` 35 份全填 `""`（= 默认值）→ 我按「有键」判 🔴 而不是 ⚫；
   `aoe_shape.single` 是 loader 默认值、没有数据文件写过 → 我判 ⚫。
   **这条界线是我划的，划在别处结论会变。**
6. **Python 侧消费不算结算** —— `tools/check_content.py` 消费 schema 的 `lint` 段（R2/R3/R5）。
   我把它算「门」，于是「只有门在读」的字段进 🔴。§4.3 说了这个口径的后果。
7. **测试一律不算消费** —— 于是「只有 loader 的 drift 门在读」的字段判 🔴，
   **即使那道门是真会红的**。`test_skill_def.gd` 有 50 处 `school`，`test_world_tile_state.gd` 有 39 处 `terrain`
   —— 那些门今天全绿、真会红、且守着一个游戏里没人读的值。
8. **动态键名拼接 / `StringName` 间接** —— **我全仓没找到 `"prefix_" + var` 形式的字段名构造**
   （`WorldDelta.join_segments(["world","tiles",id,"law_heat"])` 拼的是路径段，字段名仍是字面量）。
   但**这类构造若存在，我的方法对它完全失明**，而且失明时不会有任何征兆。
9. **跨 lab 的 `report`/`outcome` 中介** —— combat 的字段经 `report` 投影给 skeleton。
   我查了 `objective_result`（skeleton 零读），但**没有对全部 🟡 逐个追投影链**。
   一个字段可能在 combat 侧只进报告（我判 🟡），却在 skeleton 侧驱动了世界状态。

---

## 六、复现（不需要跑 godot）

三个一次性脚本，写在
`%USERPROFILE%\AppData\Local\Temp\claude\E--Documents-Dev-Jianghu\<session>\scratchpad\`
（**刻意不入库**，同 U-3 §六 / R-1 §六 先例；仓库内不建 `scratchpad/`）：

```python
# census.py    ：读 13 份 *.schema.json → 递归抽 fields/enums；扫同 lab 的 data/** JSON → 每个键/每个枚举值的命中文件数
# values.py    ：对任一 data 目录逐文件展平，打印每个键路径的**取值分布**（这是判「填的是不是默认值」的唯一依据）
# grepfields.py：把 63 份非测试 .gd 逐行索引成 (文件, 是否 def/loader, **所在函数**, 行号, 原文)，
#                然后按字段名检索并按文件分组打印。--code 去注释行 / --nodefs 排除 loader / --tests 含测试
#                「所在函数」= 向上最近一条 ^\s*(static )?func \w+ —— 棒书要的「它出现在哪些函数里」就是这一列
```

判一个字段用的三步（可逐字复核）：

```
1) python grepfields.py --code --nodefs <字段名>      # 排除 loader 后还剩几处？剩 0 → 候选 🔴
2) 对剩下的每一处：看它落在哪个函数。落 _build_report/_build_meta/render_markdown/UI → 🟡；
   落 damage_pipeline/action_executor/target_rules/world_tick/crime_ledger/loot_system → 🟢
3) 判 🔴 前必做：追一遍「键名改写」——把该字段被赋给的那个 snapshot/delta/meta 键名再 grep 一次（§5-1）
```

---

## 七、给下一棒 / 给送审稿的三句

1. **「这类字段有多少个」今天有确定答案：37 个 🔴 + 29 个 ⚫，`objective` 排在 🟡。** 数是静态量出来的，可复核。
2. **`world_tile_state` 是最该先动的一份**：24 项里 9 个 🔴，且那 9 个占了「宏观世界状态」语义的大半 ——
   今天的世界层实际只跑四个数（`law_heat` / `bandit_activity` / `travel_cost` / `resource_pools`）。
   **在补第五个世界机制之前，先决定那 9 个是接线还是删掉。**
3. **最便宜的一笔收益不是删字段，是 `mindlaw.trigger` 那三个 ⚫**：
   `on_turn_start` / `on_crit_dealt` / `on_status_gained` **引擎每场都在发，六门心法一个都没订阅** ——
   **零引擎改动、零新 ID 类别、纯内容**，而它正好长在 U-3/V-2b 一直在找的「第二个维度」那条路上。
