<!-- X-2 内容棒。仓库改动：3 份 combat 内容 JSON + 2 份测试文件（其中 1 份越界，§〇 报备）。零 `.gd` 产品代码 · 零 `tools/` · 零 `docs/` · 零 `README.md`。 -->

# X-2 留档：那 17 个里，有 5 个根本不在这一档（2026-08-01）

> # 结论先行（六句）
>
> **① W-5 的「⚫ 里 17 个是内容活 / 12 个是引擎活」把两个数写反了 —— 按它自己那 12 张表逐行数，是 12 / 17。**
> 我把 29 个 ⚫ 逐个重判（§一.2 逐条给消费行位置），**有代码分支的恰好 12 个**：
> `objective.delay` · `skill.armor_pen_flat` · `status.armor_pen_flat` · `skill.charges_per_battle` ·
> `skill.consume_status` · `remove_status` · `move_self` · `move_target` ·
> `mindlaw.on_turn_start` · `on_crit_dealt` · `on_status_gained` · `world_tile.visibility.insight`。
> 剩下 17 个（rescue/seize · momentum×3 · consume_tag · school.lightness/arts · action_type.heal/move ·
> aoe_shape×4 · stance.cautious/snatch · zone.tags）**非测试 `.gd` 零命中 = 无分支**。
> **W-5 §3.1 的子表与结论 ④ 都把这两个数对调了**，而它自己说过这个数「失真一倍」很要命。
>
> **② 而那 12 个里，`skill.charges_per_battle` 是「检查装了、计数器没人写」—— 它根本不是内容活。**
> `action_executor.gd:236` 读 `view.charges_spent(actor, skill_id)`；
> 全仓 `charges_spent` 的**唯一写入点**是 `battle_sim.gd:822`，键恒为 `loadout.passive_id`（心法 ID）。
> **主动招的 skill_id 永远不会成为那个 dict 的键 → 那道 gate 的左值恒 0。**
> 给任何技能写 `charges_per_battle: 3` 都是**零行为**（而且 GUT 与七道门一条都不会红）。
> → 它该从「一天的内容活」挪进「引擎活」。**修正后：12 个有分支，其中纯内容可兑现的是 11 个。**
>
> **③ 「玩家真的会看见」这个筛子，把 12 个筛到 4 类 —— 我兑现了其中 3 个字段/值。**
> 判据（三条全中，§二.1 逐条打分）：不落报告/UI 层 · 今天已挂在世界地图上的某一格纯内容就能走到 ·
> 走到之后玩家在**战报事件流或终局 hp** 上看得见。
> **点名剔除**：`on_crit_dealt`（敌方 `crit_chance_bp` 恒 0 → `needs_crit_roll` 不掷骰 → 永不暴击，
> 这正是棒书警告的「有分支但走不到」）· `charges_per_battle`（见 ②）·
> `move_self`/`move_target`（`battle_sim.gd:834` 显式 no-op）· `objective.delay`（U-3 已证不进结算）。
>
> **④ 兑现的是「承接链」的第一份内容：`consume_status` + `enemy_with_status` + `armor_pen_flat`。**
> `encounter.qinghe.escort_loot_split`（废镖局·分赃，**挂在 `tile.qinghe.abandoned_escort` 上，玩家真打得到**）
> 的两个盗宝贼换上新 kit：**擒拿手打残你 → 撬甲锥只对残了的你开火，而且那一锥吃不到你的护甲。**
> 三个零件在此之前全仓零数据：18 份技能 `consume_status` 全 null、73 个 loadout 槽位没有一个选过
> `enemy_with_status`、skill 与 status 两侧的 `armor_pen_flat` 全是 0。
> 实测 rule_fire 逐字可读：`目标规则 'enemy_with_status' 无合法目标` → 下一拍 `放行：enemy_with_status → player`。
>
> **⑤ 难度：期望失血 22.54 → 34.61（两窗口各 500 场）。这一格改前压在 [20,80] 的下沿上，改后回到带内。**
> 改前窗口 1 单独看是 **[17.05, 22.97]** —— 95% CI **跨过 20**。改后两窗口读数**同为 34.61**、
> 合并 CI **[32.01, 37.21]**。胜率 95.20% → 89.30%。这是连续三棒里**第一次把一格改难**。
> ⚠️ 它仍**低于** Y-1 发表的 44.84/50.19（合并 47.52）—— 我没有为了凑那个数继续加数值，理由写在 §六.3。
>
> **⑥ 我挪了 V-2b 的读数，也踩响了一颗它没预料到的开关 —— 而那颗开关是本仓的门当场抓住的。**
> `test_initiative_flip_ledger_matches_content`（「跨侧出手权翻转登记表」）在我第一次跑测试时就红了：
> 玩家 raw speed 14 严格快过盗宝贼的 12，`status.cripple` 的 −2 恰好把它压到 12 = **不快于** →
> **出手权整段易手**。这条登记表写着「清单变长 = 新内容悄悄装了一个开关，请确认那是你要的」。
> 我确认了、按它的要求登记了第 6 条，并在那一条旁边写下**它的代价**：
> `escort_loot_split` 与 `escort_chain_grab` 在这一列上**从此不再互为对照**。

---

## 〇、产出条件

| 项 | 值 |
|---|---|
| 基线 | 工作树 HEAD `339dea5`。⚠️ **开工时与收工时都有一个并行棒（X-1）在改 `skeleton_lab/**` 与 `test_world_screen.gd`**，本棒一个字节都没碰那些文件 |
| 本棒改动 | **5 个文件**：`data/skills/qiaojia_zhui.json`（新）· `data/loadouts/escort_prybar.json`（新）· `data/encounters/escort_loot_split.json`（改 2 行）· `godot/tests/unit/test_encounter_setup.gd`（+1 测试、+1 登记条目、1 个计数 5→6）· ⚠️ **`godot/tests/unit/test_battle_assembler.gd`（越界，改 1 个数 18→19，见下）** |
| ⚠️ **owns 越界一处，主动报备** | `test_battle_assembler.gd:19` 硬钉着 `seed 18 技能`，我加了第 19 份 → **它红了，而它不在本棒 owns**。我改了那个数（并在同一行的说明里追加了本棒这条内容），依据是 EXEC_PLAN「使用约定」记的 **D-2 先例**：「让仓库红着等另一个 session 改一个数字，比越界严重得多；而且这类 drift 门存在的意义就是逼这次同步发生」。**如果这个裁决不成立，请把这一行退回。**<br>🔴 **更值得记的是：`tools/drift_partners.py` 没有报出这条绑定。** 我开工时按棒书要求查过（对 4 个 owns 文件全查），它对 `data/skills/qiaojia_zhui.json` 返回 18 个伙伴、5 组绑定，**里面没有 `test_battle_assembler.gd`** —— 因为那道断言把路径藏在 `BattleAssembler.load_libs()` 里、测试源码只有一个字面量 `18`。这正好落在该工具自己印在输出末尾的盲区 **#2/#6**。**「查不到 ≠ 可以分开改」这句话在本棒兑现了一次。** |
| 零改动（可跑判据） | `git status --porcelain tools/` → 空 · `git status --porcelain -- 'godot/labs/combat_lab/*.gd'` → 空 · `docs/**` / `README.md` / 其他 lab 全未动 |
| 方法 | 静态判读（`grep` + 逐行读源码）+ **真实 `--sim`（4 × 500 场）与 `--matrix`（46 批次 / 13800 场）** |
| 临时脚本 | 一个（`x2_hploss.py`，从 `--sim --full` 的 json 算期望失血/CI），写在系统临时目录的 scratchpad，**不在仓库内**，配方见 §七 |

---

## 一、A 阶段：重判那 29 个 ⚫

### 1.1 先把 W-5 那两个数对调回来

W-5 §3.1 的子表：

| ⚫ 的子类 | W-5 写的 | **实测（按 W-5 自己 §2 各表逐行数）** |
|---|---:|---:|
| 有分支，内容没跟上 | 17 | **12** |
| 无分支，纯占位 | 12 | **17** |

**复核方法**（可逐字复算）：W-5 §2 的每张表都给了 ⚫ 行的依据，其中「非测试 `.gd` 零命中」= 无分支。
逐条点名 17 个**无分支**的：`objective.rescue` · `objective.seize` · `skill.momentum_generate` ·
`skill.momentum_cost` · `skill.variant_of` · `status.consume_tag` · `school.lightness` · `school.arts` ·
`action_type.heal` · `action_type.move` · `aoe_shape.single` · `aoe_shape.row` · `aoe_shape.column` ·
`aoe_shape.cross` · `stance.cautious` · `stance.snatch` · `zone.tags` —— **17 个，逐个都能用
`grep -rn <名> godot/**/*.gd --include=*.gd`（排除 `tests/`）复核为零命中**。
29 − 17 = **12**。

**我抽查了其中 6 个（`momentum_generate` / `consume_tag` / `variant_of` / `stance.cautious` /
`action_type.heal` / `aoe_shape.row`），全部复核成立 —— 但有两个差点被同名不同物骗过去**
（正是 W-5 §5 列的那一类假阴性，方向相反）：

- **`consume_tag`**：`grep` 在 `labs/world_tile_lab/world_encounter_trigger.gd` 里也有命中 ——
  **那是另一份 schema 的同名字段，不是 `StatusDef.consume_tag`。** 只看 `grep -l` 的文件数会误判成「有消费者」。
- **`action_type == "heal"`**：`grep '"heal"'` 在 `skeleton_lab/main.gd` / `world_screen.gd` /
  `loop_sim_runner.gd` 里各有命中 —— **那是物品 `consume_effects` 的字典键 `heal`，与技能 `action_type` 无关。**
  实测 `grep -rn 'action_type ==' labs/combat_lab/*.gd` **全仓只有一行**：`battle_sim.gd:456` 的 `== "buff"`。
- **`stance.cautious`** 在 `action_executor.gd` 有 2 处命中，**两处都是注释**（`:19` 与 `:48` 的
  `# T2/stance 完整版预留（cautious 高耗招压后等）`）。判「无分支」成立。

**这不是挑字眼**：W-5 自己的话是「压成同一档会让『还剩多少工作』这个数失真一倍」。
把 17/12 写反，正好把它自己指出的那个失真**方向反了一次**——
它让人以为「内容活比引擎活多」，实测是**引擎活比内容活多**（17 > 12），
而下面 §1.3 会把 12 再削到 11。

### 1.2 那 12 个的消费行（我自己 grep 的，不转述 W-5）

| # | 字段 / 枚举值 | 消费它的那一行 | 今天零数据的原因 |
|---|---|---|---|
| 1 | `encounter.objective = "delay"` | `battle_sim.gd:1134`（`_objective_result` 的 `"delay"` case，判据 = `result != RESULT_LOSE`） | 46 份模板 39 `defeat` + 7 `escape`。写了也只改报告字段（U-3 已证） |
| 2 | `skill.armor_pen_flat` | `battle_sim.gd:684` → `damage_pipeline.gd:156` `mitig = maxi(eff_defense − armor_pen_flat, 0)` | 18 份技能全 0（**本棒兑现**） |
| 3 | `status.armor_pen_flat` | 同上，经 `battle_sim.gd:711-724 _eff_attacker_field` 的 status 侧求和 | 24 份状态全 0（**本棒未兑现**） |
| 4 | `skill.charges_per_battle` | `action_executor.gd:236` 的 gate | **半实装 —— 见 §1.3** |
| 5 | `skill.consume_status` | `target_rules.gd:92-99`（`enemy_with_status` 分支的**唯一**筛子来源） | 18 份技能全 null（**本棒兑现**） |
| 6 | `effect.type = "remove_status"` | `battle_sim.gd:852-860`（施加）+ `action_executor.gd:160-170 _skill_cleanses_actor`（`ROW_BREAKOUT_CLEANSE` 的唯一触发条件） | 零技能带该 effect。`action_executor.gd:144` 的注释自陈「T1 无 status 内容故 seed 不触发」 |
| 7 | `effect.type = "move_self"` | `battle_sim.gd:834`：`if etype == "damage" or etype == "move_self" or etype == "move_target": return state` | **该「分支」的语义是显式 no-op**（注释：「T1 无格移动」） |
| 8 | `effect.type = "move_target"` | 同上 | 同上 |
| 9 | `mindlaw.trigger = "on_turn_start"` | `battle_sim.gd:190` `_fire_event_passives(state, ctx, "on_turn_start")` | 6 门心法只订阅了 4 个触发器（`on_battle_start`×3 / `on_hp_below` / `on_hit_taken` / `on_kill`） |
| 10 | `mindlaw.trigger = "on_crit_dealt"` | `battle_sim.gd:588` | 同上，**且对今天的敌人不可达，见 §2.1** |
| 11 | `mindlaw.trigger = "on_status_gained"` | `battle_sim.gd:922` + `passive_resolver.gd:83`（带参匹配） | 同上 |
| 12 | `world_tile.visibility = "insight"` | `world_grid.gd:25` 的 rank 表 | **不在本棒 owns**，只复核不动。W-5 自陈三重不可达（没有任何代码把 tile 提升到 insight），我复核成立 |

### 1.3 🔴 W-5 判错的那一个：`skill.charges_per_battle` 不是内容活

**它是「检查装了、计数器没人写」。**

```
action_executor.gd:236   if skill.charges_per_battle != null and view.charges_spent(actor, skill_id) >= int(skill.charges_per_battle):
battle_sim.gd:822        state = _apply(state, [_accum_delta(state, ["units", uid, "charges_spent"], loadout.passive_id, 1, "被动反应预算消耗")])
```

**可跑判据**：`grep -n 'charges_spent' godot/labs/combat_lab/*.gd` —— 全仓对该 dict 的**写入只有 822 一行**
（`battle_assembler.gd:149` 是初始化成 `{}`），而那一行的键恒为 `loadout.passive_id`。
`passive_resolver.gd:16` 的注释也自陈「预算消耗由 C7 在真正施加时落账」——**而 C7 只对被动落账。**

→ **给任何主动招写 `charges_per_battle: N`，`charges_spent(actor, skill_id)` 恒为 0，那招永远用不完。**
这比死字段更坏：它是**一个恒为假的检查**，写进内容之后会让人以为自己给敌人装了一个「大招有次数上限」的节奏，
**而 GUT 与七道 Python 门一条都不会红**。

**本棒的处置**：我原本的设计里有它（撬甲锥「一场三次」），核出这一条后**删掉了**——
写进去就是伪内容。它该进 BACKLOG 当引擎活：一行 `_accum_delta(..., skill_id, 1, ...)` 落在
`_spend_qi_and_cooldown` 里，加一条测试。**但那是 `.gd`，不在本棒 owns，故只记账。**

### 1.4 我另外复核出的两处（W-5 的判法漏掉的一类）

- **`slots[].target_rule` 的 12 个值 W-5 没有逐个判。** 它按「一个 schema 字段算一项」把
  `slot.target_rule` 记成 1 项 🟢。实测（`grep -ho '"target_rule": "[a-z_]*"' data/loadouts/*.json | sort | uniq -c`）
  **73 个槽位只用到 5 个值**：`nearest_enemy`×42 · `lowest_hp_enemy`×14 · `all_adjacent_enemies`×11 ·
  `priority_controller`×4 · `self`×2。**另外 7 个值零使用**（`highest_threat_enemy` · `priority_crossbow` ·
  `enemy_leader` · `densest_cell_enemy` · `blocker_enemy`※ · `lowest_hp_ally` · `enemy_with_status`）。
  ※`blocker_enemy` 由 `action_executor.gd:139` 的 breakout 兜底行代码内写死，不经 loadout —— 它是活的。
  → **按 W-5 自己「枚举字段只算它的值」的口径，这里还有 6 个应当入 ⚫ 而没入的值。**
  我不改它的 229 这个总数（口径是它定的、它也披露了），但这一条应当进下一版普查。
- **`aoe_shape.single` 那条我不同意 W-5 的划线。** 它把 `single` 判 ⚫（「loader 默认值、无数据文件写过」），
  而把 `loadout.lightness_id`（35 份全填 `""` = 默认值）判 🔴。**同一件事（写的是默认值）划了两条线。**
  这不影响本棒结论，但它是「229 换个数法会变」的一个具体样本。

---

## 二、A 阶段：哪些是玩家真的会看见的

### 2.1 判据与逐条打分

**判据（三条全中才算）**：
① **不落展示层** —— 消费行不在 `_build_report` / `_build_meta` / `render_markdown` / UI 文案里；
② **今天就走得到** —— 存在一格**已挂在世界地图上的**遭遇，**纯内容**（JSON）就能让那条分支走到；
③ **看得见** —— 走到之后，玩家在**战报事件流**（`decision` 的 `rule_fire` / `damage` / `status_*`）
或**终局 hp** 上看得出差别，而不是只有 harness 的 verdict 变。

| 字段 / 值 | ① | ② | ③ | 判 |
|---|:--:|:--:|:--:|---|
| `skill.armor_pen_flat` | ✔ | ✔ | ✔ | **算 —— 本棒兑现** |
| `skill.consume_status` | ✔ | ✔ | ✔ | **算 —— 本棒兑现**（与下一条互为前提，必须成对） |
| `enemy_with_status`（目标规则值） | ✔ | ✔ | ✔ | **算 —— 本棒兑现** |
| `status.armor_pen_flat` | ✔ | ✔ | ✔ | 算 —— **未兑现**（§六.1） |
| `effect.remove_status` | ✔ | ✔ | ✔ | 算 —— **未兑现**（§六.2 给了做法） |
| `mindlaw.on_turn_start` | ✔ | ✔ | ✔ | 算 —— 未兑现 |
| `mindlaw.on_status_gained` | ✔ | ✔ | ✔ | 算 —— 未兑现 |
| **`mindlaw.on_crit_dealt`** | ✔ | **✘** | — | **剔除** |
| **`skill.charges_per_battle`** | ✔ | **✘** | — | **剔除** |
| **`effect.move_self` / `move_target`** | ✔ | — | **✘** | **剔除** |
| **`objective.delay`** | **✘** | ✔ | **✘** | **剔除** |
| `status.armor_pen_flat` 之外的 `visibility.insight` | — | ✘ | — | 不在 owns，剔除 |

**四条剔除的理由，逐条给判据**：

- **`on_crit_dealt`（这正是棒书警告的那一类：有分支，走不到）**
  `battle_sim.gd:588` 只在 `crit == true` 时发。而暴击由 `DamagePipeline.needs_crit_roll(crit_chance_bp)`
  守卫：**`0 → 不掷骰、恒 false`**。全仓敌方内容**没有任何 `crit_chance_mod_bp` 来源**
  （skill 侧与 status 侧逐份查过），唯一带暴击的是玩家的 `status.qinghe.huiyan`（装备授予）。
  → 给敌人挂一门 `on_crit_dealt` 心法 = **写一条永不触发的内容**。要兑现它得**先给敌人一个暴击来源**，
  那是另一条内容链（且会撞上 STATUS 里记着的「huiyan 量级在装备通道上失控」）。
- **`charges_per_battle`** —— §1.3。
- **`move_self` / `move_target`** —— `battle_sim.gd:834` 与 `damage` 同列 `return state`。
  **有 case 标签不等于有语义**：这一行的语义就是「被点名忽略」。写进内容零行为。
- **`objective.delay`** —— ①不过（U-3 已证 `objective` 只进报告构造）。
  且 ③ 反向成立：`delay` 的判据是 `result != lose`，**而锁住全场恰恰是最不可能输的打法** ——
  把它写进任何一格，只会让控制流的必胜格 +1。**这是一次会把设计推向反方向的「兑现」。**

### 2.2 这一格有主吗（动手前的点名）

`docs/BACKLOG.md`:152 记着「11 个世界遭遇全部有主」。我逐格核过并选了 `escort_loot_split`，理由与代价：

| 项 | 内容 |
|---|---|
| **这一格的主** | **V-2b**（`status.qinghe.wangming_san` = 全仓第一条**有定价的**硬控失效面；留档 `reports/v2b_the_price_of_not_being_stunned.md`） |
| **为什么选它** | ① 它是 11 格里**唯一一个被 STATUS 明写「掉出 [20,80] 下沿」**的；② STATUS 记的正确修法逐字是「**给那两个盗宝贼加属性**（它们买走了『震不晕』，付得起更多），不是调小定价」——本棒做的正是这件事，只是加的是 kit 不是数值；③ 它**挂在 `tile.qinghe.abandoned_escort` 上**（`enc.qinghe.escort_loot_split` 触发器），玩家真打得到 |
| **我挪动了谁的读数** | **V-2b 的两组**：见 §四.3 |
| **我没有动谁** | R-1 的 18 组（`escort_ironclad` / `temple_thunder_guard`）· U-3 的 `escort_ironclad`（我只**量**了一次作参照，未改：合并 **50.06** [47.68, 52.45]，仍在带内）· P-1 的 `grave_robbers` / `stone_arhat` · `bamboo_ambush` · `duel_standoff`（#4 基线）· `skirmish_1v3`（#4/#6）· `duel_rival` · `pareto_boss_control` · `escort_chain_grab`(_control) |
| **`stone_arhat` 的字典序地雷** | **没踩到，且判据是结构性的**：`SimAnalysis._find_cell` 的代表格由 `cells` 数组里第一个 on-matrix 匹配项决定，而 `cells` 按 scenario **文件名**排序。**本棒零新增 encounter 文件**（46 份不变）→ `cells` 的成员集合与顺序逐字不变 → 代表格选择不可能改变。实测 `--matrix` 断言 #4 仍通过（§四.4） |

---

## 三、B 阶段：逐文件意图

### 3.1 `godot/labs/combat_lab/data/skills/qiaojia_zhui.json`（新）

```json
{ "id": "skill.hidden_weapon.qiaojia_zhui", "display_name": "撬甲锥",
  "school": "external", "tags": ["hidden_weapon", "armor_break"], "action_type": "attack",
  "cooldown": 1, "qi_cost": 6, "range": 1, "power": 100, "damage_type": "physical",
  "armor_pen_flat": 14,
  "consume_status": "status.cripple",
  "target_rules_allowed": ["enemy_with_status", "nearest_enemy"],
  "target_rule_default": "enemy_with_status" }
```

- **`armor_pen_flat: 14`** = 全仓第一个非零的穿甲载体。玩家模板 `defense 12` → `max(12−14, 0) = 0`，
  防御那一行被吃干净（实测 `damage_breakdown` 的 raw stage：`before 115 / after 115`，
  而同一 kit 的擒拿手是 `before 55 / after 43`）。
- **`consume_status: "status.cripple"`** = `TargetRules.select` 的 `enemy_with_status` 分支唯一读的字段。
- **`target_rule_default: "enemy_with_status"`** = 73 个槽位第一次选用它。
- **刻意没写 `effects: [{"type": "damage"}]`**：W-5 §3.3 把「15 招里的那条纯装饰 effect」列为
  最难辩护的一条（`battle_sim.gd:834-835` 显式 `return state`）。**写一份关于死字段的报告的同时再繁殖一个第 16 份，
  是我不打算做的事。** 伤害来自 `power`，行为逐位相同。
- **刻意没写 `charges_per_battle`**：§1.3。
- **`power: 100` 的定位**：教众的朴刀砍是 90，boss 的寒潭掌是 120。撬甲锥比朴刀重、但**需要一拍前摇**
  （目标没被打残时这一槽根本不放），是**有条件的回报**而不是白拿的强度。

### 3.2 `godot/labs/combat_lab/data/loadouts/escort_prybar.json`（新）

```json
{ "character_id": "npc.qinghe.escort_prybar", "stance": "kill", "passive_id": "",
  "slots": [ {撬甲锥, enemy_with_status}, {擒拿手, nearest_enemy}, {朴刀砍, nearest_enemy} ] }
```

槽序就是那两拍：**首槽是回报**（没被打残 → `no_legal_target` → 落到下一槽），**次槽是前摇**（擒拿手施 cripple，
80% / 3 回合 / cd 2），**三槽是兜底**（内力见底时的朴刀砍，与改前那份 `bailian_thug` 逐字相同）。

- **刻意没写 `lightness_id`**：W-5 判它 🔴（35/36 份全填 `""`，轻功系统不存在）。schema 里它可选。
  不繁殖。（改前 36 份里已有 1 份没填，本棒之后是 37 份里 2 份没填。）
- **命名避坑**：**没有**叫 `npc.qinghe.escort_looter` —— `enc.qinghe.escort_looter` 已经是一个**触发器 ID**
  （指向 `encounter.qinghe.duel_rival`）。类别不同不会 lint 冲突，但两个 `escort_looter` 摆在一起是给后人挖坑。

### 3.3 `godot/labs/combat_lab/data/encounters/escort_loot_split.json`（改 2 行）

两个盗宝贼的 `loadout_id`：`npc.qinghe.bailian_thug` → `npc.qinghe.escort_prybar`。
**其余一字未动** —— 尤其 `status.qinghe.wangming_san` 两份都留着（V-2b 那道门的前提①/②靠它）。

### 3.4 `godot/tests/unit/test_encounter_setup.gd`（+1 测试、+1 登记条目、1 个计数）

- 新增 `test_x2_the_status_chain_has_its_first_content`（**随内容提交的窄回归测试**，判据 ④ 允许的那一类；
  不新增任何跨 fixture 台账/registry/通用门）。三条各有独立的牙：
  **A** who 门既关过也开过 · **B** 换掉筛子（`consume_status` → 一个这一格没人带的状态）那一槽必须再也开不了 ·
  **C** 穿甲归零后玩家挨的第一锥必须严格更轻。
- `INITIATIVE_FLIP_LEDGER` 加第 6 条 + 计数 `5 → 6`（**被既有的门当场抓住，不是我主动想到的**，见 §四.5）。

### 3.5 ⚠️ `godot/tests/unit/test_battle_assembler.gd`（**越界**，改 1 个数）

`:19` 的 `assert_eq((libs["skills"] as Dictionary).size(), 18, …)` → `19`，并在同一行的说明里追加本棒这条内容。
**该文件不在本棒 owns**，报备与依据见 §〇。**零逻辑改动，只有一个计数与一句说明。**

---

## 四、C 阶段：证明它真的出现在玩家面前

### 4.1 战报里逐字读得出的两拍（真实 `--sim`，seed 7）

```
turn 1  decision looter_a  rule_fire[0] = {skill: 撬甲锥, target_rule: enemy_with_status,
                                          outcome: skipped, reason: no_legal_target,
                                          detail: "目标规则 'enemy_with_status' 无合法目标"}
                           rule_fire[1] = {skill: 擒拿手, outcome: fired}
        damage   looter_a → player  amount 12
        status_applied  player  status.cripple  duration 3   ← 第一拍：打残
turn 1  decision looter_b  rule_fire[0] = {skill: 撬甲锥, target_rule: enemy_with_status,
                                          outcome: fired, detail: "放行：enemy_with_status → player"}
        damage   looter_b → player  amount 37                ← 第二拍：只对残了的你开火
                 damage_breakdown[raw] = {before: 115, after: 115}   ← 防御那一行被穿甲吃干净
turn 4  decision looter_b  ... reason: no_legal_target        ← cripple 到期 → 门重新关上
        status_applied  player  status.cripple                ← 重新打残
```

**同一段里三个字段各出现一次**：`enemy_with_status`（谁）· `consume_status`（筛什么）· `armor_pen_flat`（穿多少）。

### 4.2 `--sim` 前后读数（两个互不重叠的窗口，各 500 场；失血口径 = `120 − max(final_hp, 0)`，与 Y-1 §三 逐字同口径）

| | 窗口 | n | 胜率 | **期望失血** | sd | **95% CI** | 中位回合 |
|---|---|---:|---:|---:|---:|---|---:|
| **改前** | 1..500 | 500 | 96.60% | **20.01** | 33.79 | **[17.05, 22.97]** ⚠️ 跨 20 | 5 |
| **改前** | 1001..1500 | 500 | 93.80% | **25.08** | 39.18 | [21.64, 28.51] | 5 |
| **改前** | **合并** | 1000 | **95.20%** | **22.54** | 36.65 | **[20.27, 24.82]** | 5 |
| **改后** | 1..500 | 500 | 89.00% | **34.61** | 42.24 | [30.91, 38.32] | 5 |
| **改后** | 1001..1500 | 500 | 89.60% | **34.61** | 41.79 | [30.95, 38.27] | 5 |
| **改后** | **合并** | 1000 | **89.30%** | **34.61** | 42.00 | **[32.01, 37.21]** | 5 |
| 参照：Y-1 发表值 | 合并 | 1000 | 87.30% | 47.52 | 42.53 | [44.88, 50.15] | 6 |

### 4.3 [20,80] 位置：改前在下沿上，改后在带内

| | 位置 | 判据 |
|---|---|---|
| **改前** | **压在下沿上** | 合并 CI 下端 **20.27**，距离边界 0.27；**窗口 1 单独看 CI = [17.05, 22.97]，跨过 20**。V-2b 走运行时路径量到的是 **19.64 / 26.12**（STATUS 原文），下端已在带外 |
| **改后** | **带内** | 合并 CI **[32.01, 37.21]**，整段 ⊂ [20,80]；两个窗口的点估计**同为 34.61**（互证不是窗口的性质） |
| **未回到 Y-1 的 44.84** | 是 | 见 §六.3 —— 我拒绝为了凑那个数继续加数值 |

**我挪动了 V-2b 的读数，逐条点名**：

| V-2b 的读数 | 它发表的值 | 本棒实测 | 备注 |
|---|---|---|---|
| `--sim` 胜率 | 96.60% / 93.80% | **89.00% / 89.60%** | 同 seed 窗口同口径 |
| 期望失血（运行时路径 n=400×2） | 19.64 / 26.12 | **未量**（那条路径在 `skeleton_lab`，不在本棒 owns） | `--sim` 口径见上表 |
| 硬控拦截：拦下 / 放行 | 63 / 34（拦截率 64.9%） | **67 / 41（62.0%）** | 门仍绿；数变了 |
| 定价差值（20 颗 seed 首击 `hp_loss` 合计） | 未发表合计值 | 带定价 560 / 拿掉 432（差 **+128**） | 门仍绿 |

### 4.4 `--matrix`（46 批次 / 13800 场 / `--seed 1 --runs 300`，改后）

```
格覆盖   : 9/36（46 批次）
断言 #1..#8 : 全部通过        断言 #9 : 实测
不变量 1 : 通过（1472/1472 抽检场 final_state_hash 一致）
不变量 2 : 通过（302494/302494 decision 均带来源与 rule_fire）
不变量 3 : 通过（源码门 19 份 .gd 全汇入 _resolve_core · 13800/13800 场带报告指纹）
[matrix] escort_loot_split → 1v2·normal·standoff·kill   ← 1v2 ∉ MATRIX_MATCHUPS → off-matrix
```

⚠️ **我没有跑改动前的 `--matrix` 做逐行对照**（§六.6）。「其余格未动」是**静态论证**：
两份新文件不被任何其他内容引用（`check_content` 的 R1/R2 扫过 226 份）；
被改的 2 行只在一个 scenario 内；`BattleAssembler.load_libs` 的其余派生
（`_derive_immobilize` 按 status 排序）不涉及新技能。

### 4.5 那颗被门抓住的开关（本棒最值得单独写一段的事）

第一次跑 `test_encounter_setup.gd`，`test_initiative_flip_ledger_matches_content` 当场红：

```
[5] expected to equal [6]: 应恰好重算出 5 条翻转（少于此 = 内容变了或本门在空转）
```

**机制**：`BattleSim.ACT_ORDER_TIE_RULE = strictly_faster_wins_initiative`（同速不算快）。
玩家 raw speed **14** 严格快过盗宝贼的 **12**；擒拿手施的 `status.cripple` 是 **speed −2** →
玩家 **12 = 不快于** → **出手权整段交给盗宝贼**。
改前那两个盗宝贼挂的是 `bailian_thug`（单槽朴刀砍，**施不出任何 status**），故这一格改前没有这颗开关。

**我按那道门的要求做了三件事**：确认这是想要的（它正是「被打残之后连出手权都交出去了」这句话的机制载体）·
在登记表里显式登记第 6 条 · **在那一条旁边写下它的代价**：

> ⚠️ 它同时使 `escort_loot_split` 与 `escort_chain_grab` 在这一列上**不再互为对照**
> （改前只有后者装着这个开关）—— 谁要拿这两格做 A/B，先读这一行。

**这道门比本棒新加的那道更有价值**：它抓的是**我没打算做、也没意识到自己做了**的事。

---

## 五、变异钉（全套分母）

⚠️ **先说污染源，不藏在脚注里**：收工前的两次全量 GUT 之间，并行棒 X-1 改写了
`godot/tests/unit/test_world_screen.gd`（实测 mtime **05:35:30**，落在两次运行之间）。
**故全量红条数里 `test_world_screen.gd` 那部分不可归因于本棒**，下表逐脚本拆开。

| 运行 | 内容状态 | Scripts | Tests | Passing | **Failing** | Asserts | 红在哪 |
|---|---|---:|---:|---:|---:|---|---|
| ① | 带本棒内容，**`test_battle_assembler` 的 18 还没改** | 61 | 2277 | 2274 | **3** | 23761 / 23773 | `test_battle_assembler.gd` **1**（`seed 18 技能` vs 实测 19，**本棒的越界项，见 §〇**）+ `test_world_screen.gd` **2**（X-1 的 `%Box` 布局） |
| ② | **M1：撤掉全部新内容** | 61 | 2277 | 2264 | **13** | 23709 / 23729 | `test_encounter_setup.gd` **2**（本棒）+ `test_world_screen.gd` **11**（X-1 在两次运行之间改写了该文件，mtime 05:35:30）。⚠️ `test_battle_assembler` 在这一次**是绿的** —— 撤掉技能后它又数到 18 |
| ③ | M1，**只跑 `test_encounter_setup.gd`** | 1 | 51 | 49 | **2** | 409 / 413 | **本棒可归因的全部：2 个测试 / 4 条断言** |
| ④ | **M2：只把 `consume_status` 改成 `null`** | 1 | 51 | 50 | **1** | 418 / 421 | 3 条断言 |
| ⑤ | **M3：只把 `armor_pen_flat` 改成 `0`** | 1 | 51 | 50 | **1** | 418 / 438 | 21 条断言（前提② + 20 颗 seed 的 C 逐场） |
| ⑥ | **收工态**（全部恢复 + 18→19 已改） | **61** | **2277** | **2277** | **0** | **23775 / 23775** | 全绿 |

**这张表读出的两个方向**（值得分开说）：
- **撤掉内容 → 红**（②③）：`test_encounter_setup.gd` 的新门。**这是棒书要的那个变异钉。**
- **加上内容 → 红**（①）：`test_battle_assembler.gd` 的 `18`。**这是 drift 门在做它该做的事**，
  只不过它管的那个文件不在本棒 owns，而 `drift_partners` 查不到它（§〇）。

**M1 的 4 条红字**（撤掉内容 = 回到今天的仓库状态）：

1. `INITIATIVE_FLIP_LEDGER` 数组不等（登记 6 条 vs 重算 5 条）
2. `[5] expected to equal [6]：应恰好重算出 6 条翻转`
3. `前提①：…的每一个敌方单位都该挂 'npc.qinghe.escort_prybar' … 实测 0/2（[]）`
4. `前提②：loadout 库里应有 'npc.qinghe.escort_prybar'`

**M2 的红字（玩家侧后果读得出来）**：

> 前提②：`consume_status` 必须是 `status.cripple` —— 它是 `TargetRules.select` 里那个筛子的**唯一**来源；
> 写成 null，那条规则**恒返回空目标**，这一槽就永远不放：**玩家再也挨不到第二拍，这一格退回
> 「两个人轮流用同一招砍你」**，而 GUT 与七道 Python 门一条都不会红。实测 `<null>`
>
> A-2：同一批 seed 里那一槽也必须开过（实测 `selected` **0** 条）—— 一次都没开 = 这条承接链在真实节奏下够不着，
> **玩家永远只会挨到擒拿与朴刀，那一锥是写给报告看的**

**M3 的红字**：

> C · seed 1：带着穿甲（`armor_pen_flat = 0`）时，玩家挨的第一记撬甲锥必须严格更重 —— 实测 带穿甲 **28** / 归零 **28**。
> **不更重 = 这条链的第二拍是白造的**：玩家被打残之后挨的那一锥和一记普通重击没有任何区别，
> 而「护甲在这一格不管用」正是它想让玩家感觉到的唯一一件事

**⚠️ 变异过程里踩到的一个真问题（已修，写进门的注释里）**：
M2 第一次跑时本门以 `Unexpected Errors` 红 —— 因为我写了 `String(sk.consume_status)`，
而 `String(null)` 在 GDScript 里是运行时错误，**而 null 恰恰就是这道门要抓的那个变异**。
红字里读不出任何玩家侧后果。
→ **一条门必须能活过它自己要抓的那个变异。** 改成 `link is String and String(link) == …` 之后
红字才是上面那段。这条教训写进了门的注释。

**门与 GUT 原始输出**（收工前实跑）：

```
python tools/check_gd.py                → 检查 125 个文件, 0 个失败
python tools/check_rng.py               → 扫描 123 个文件, 0 处违规
python tools/check_lab_boundary.py      → 扫描 63 个文件, 0 处违规
python tools/check_content.py           → 扫描 226 个内容文件, 0 处违规, 44 处引用跳过
python tools/check_project.py           → 校验 10 项, 0 项不符
python tools/check_status_freshness.py  → 6 个 lab，阈值 2，0 个超标
python tools/check_docs.py              → 扫描 6 份文档, **2 处数字不一致**, 0 处门集合不全   ← 见下
godot --headless --path godot --import --quit   → DONE
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit
                                        → Scripts 61 · Tests 2277 · Passing 2277 · Asserts 23775 · All tests passed
git status --porcelain tools/                        → 空
git status --porcelain -- 'godot/labs/combat_lab/*.gd' → 空
```

**`check_docs` 那两处红，是本文件自己造成的，且棒书明令不许改 README**：

```
FAIL [reports] README.md:229 : 文档写 68，实测 69 · 依据 reports/*.md 份数
FAIL [reports] README.md:730 : 文档写 68，实测 69（英文表同一行）
```

**要改的就是这两行的 `68 → 69`。** README 那一行自带的注释写着这个数字**故意会腐烂**
（`tools/tests/test_check_docs.py` 的 D-20 回归钉要靠它证明这道门看得见那张表），
所以**这不是缺陷，是它设计好的行为**——但改它的人不是本棒。

---

## 六、我最该被质疑的几处

1. **我只兑现了 3 个，而我自己数出「纯内容可兑现」有 7 个。**
   `status.armor_pen_flat`（双载体的另一半，一条 `armor_pen_flat: N` 的 StatusDef 就够）·
   `effect.remove_status` · `mindlaw.on_turn_start` · `mindlaw.on_status_gained` **都没做**。
   我选了「一格一条链」而不是「一棒四条链」，理由是每加一条都要重新量这一格的 [20,80] 位置，
   而叠在同一格上会让它彻底不是对照格 —— **但这是我的取舍，不是判据得出的结论。**
2. **`--sim` 用的是模板里那个裸玩家（`defense 12`），而 `armor_pen_flat: 14` 对它已经饱和。**
   `max(12 − 14, 0) = 0` —— **把 14 调成 40，`--sim` 读数一个字都不会变。**
   穿甲真正的边际价值全在**穿着甲走世界路径的玩家**身上（玄武重甲 `def +14` → `max(26−14,0)=12`），
   而那条路径在 `skeleton_lab`，**我没量（未量）**。
   → **§四.2 那 +12.6 点期望失血里，有多少是穿甲、有多少是 cripple 与出手权翻转，我没有拆开量（未量）。**
3. **34.61 没有回到 Y-1 的 47.52，我停在了那里。**
   我可以继续加 `power` 直到读数对上，但那就是「为了让一个数字好看而调数值」——
   本仓刚在 X5 系列上为「先有结论再找读数」付过账。**我选择报出差距而不是抹掉它。**
   ⚠️ 代价是：STATUS 记的「两格的中等难度带同时缺人，下一棒请一次把两格一起补」，**我只补了一格**
   （`escort_ironclad` 我量了：合并 **50.06** [47.68, 52.45]，在带内偏中，未动）。
4. **出手权翻转那条我是被门抓住之后才知道的，不是设计时就想到的。**
   如果那道登记表不存在，这一格今天会多一个没人知道的开关，而**九道门一条都不会红**。
5. **我把 `escort_loot_split` 从 V-2b 的干净单变量格变成了两条机制叠在一起的格。**
   V-2b 用它测「硬控失效面 + 定价」；现在它同时是「承接链 + 穿甲 + 出手权翻转」的载体。
   V-2b 那道门仍然全绿（它的两个自变量是靠改 `StatusDef` 而不是改这一格实现的），
   **但它的读数不再能被单独解释成 `wangming_san` 的效力。**
6. **我没有跑改动前的 `--matrix` 做逐行对照。** 「其余格未动」是静态论证（§四.4），不是实测恒等。
   本仓有过一次「逐行 identity 比对」的先例（STATUS 顶部那段），我没有照做。
7. **§一.1 那个 12/17 的重数，我是按 W-5 表里的「依据」文字判的，不是重新 grep 了 229 项。**
   我只对那 12 个逐个 grep 复核（§一.2），**17 个无分支的那一侧我抽查了 6 个**
   （`momentum_generate` / `consume_tag` / `variant_of` / `stance.cautious` / `action_type.heal` / `aoe_shape.row`），
   其余 11 个信了 W-5 的「非测试 `.gd` 零命中」。
8. **我越界改了一个不在 owns 的测试文件（`test_battle_assembler.gd` 的 `18 → 19`）。**
   依据是 D-2 先例，但**先例不是授权** —— 如果这个裁决不成立，请把那一行退回，
   代价是仓库带着一条红等下一个 session 改一个数字。
9. **`check_docs` 因本文件红了两处**（`README.md:229` / `:730`，`68 → 69`）。棒书明令不改 README，故留着。
10. **变异钉的全量分母被并行棒污染过一次**，我用「逐脚本拆开 + 单脚本隔离重跑」补的，
   **而不是重新取一个干净的全量对照**（那需要与 X-1 协调，本棒没做）。

---

## 七、我认为该做的事

> 每一条要么带**可跑判据**，要么显式标 **（未量）**。

1. 🔴 **把 `charges_spent` 的写入补上，或者把 `SkillDef.charges_per_battle` 删掉 —— 二选一，别留着。**
   **可跑判据**：今天 `grep -n 'charges_spent' godot/labs/combat_lab/*.gd` 的写入只有 `battle_sim.gd:822` 一行，
   键恒为 `loadout.passive_id`。补法是在 `_spend_qi_and_cooldown` 里加一条
   `_accum_delta(state, ["units", uid, "charges_spent"], skill_id, 1, …)`（**注意：只对 `charges_per_battle != null`
   的招落账，否则会改所有既有场次的终态 hash**）。
   **验收判据**：给任一技能写 `charges_per_battle: 2`，`--sim` 的 `rule_fire` 里应出现 `reason: "no_charges"`；
   今天写了不会出现。**这是 `.gd`，不是内容棒能做的。**
2. 🔴 **`effect.remove_status` 是剩下 7 个里最值钱的一个，因为它复活的不是一个数，是一整条决策行。**
   `ActionExecutor.ROW_BREAKOUT_CLEANSE`（`action_executor.gd:143-158`）**从来没有在任何真实内容上触发过** ——
   它的触发条件是「槽里有一招带 `remove_status` 且其 `status` 正命中 actor 身上的状态」，而全仓零技能带该 effect。
   **做法（纯内容，零 `.gd`）**：给 `npc.qinghe.chen_yu.breakout` 加一槽
   `action_type: "buff"` + `target_rule: "self"` + `effects: [{"type":"remove_status","status":"status.net"}]` 的解穴招
   （`_resolve_buff_action` 走 `_apply_one_effect`，目标 = 自己，逐字复用已验证过的分派）。
   **验收判据**：`--sim encircle_breakout_default` 的 `decision` 里应出现 `row_id: "breakout_cleanse"`，
   且 `status_removed` 事件出现；今天两者都是 0。
   ⚠️ **代价**：`encircle_breakout_default` / `_focus` 是断言 **#5** 的两个载体（escape 率差 ≥ 20pp），
   动它们必然挪 #5 的读数 —— **建议先造第三份 breakout 遭遇挂上解穴招，把 #5 那两格留着。**（这一句未量）
3. 🟡 **`mindlaw.on_turn_start` 仍是 W-5 说的「最便宜的一笔收益」，但它的定价要先想清楚。**
   `battle_sim.gd:190` 每回合对每个活着的单位都在发这个事件，六门心法一个都没订阅。
   一门 `on_turn_start → shield N`（`charges_per_battle` 在**心法侧是真的**，§1.3 只否掉了技能侧）就能兑现。
   ⚠️ **但 STATUS 里 R-1 记着**：`mindlaw.tiebushan`（`on_hit_taken → shield 40 × 3`）已经把
   「低威力多段」这一整类敌人设计变成了无效设计。**再加一门回盾心法之前，先算它会不会把第二类设计也变无效。**（未量）
4. 🟡 **`slots[].target_rule` 那 6 个零使用的值，应当进下一版普查的 ⚫ 表。**
   **可跑判据**：`grep -ho '"target_rule": "[a-z_]*"' godot/labs/combat_lab/data/loadouts/*.json | sort | uniq -c`
   今天输出 5 行（`nearest_enemy` 42 / `lowest_hp_enemy` 14 / `all_adjacent_enemies` 11 /
   `priority_controller` 4 / `self` 2），12 个值里 7 个不在其中，其中 `blocker_enemy` 由代码内写死（活的），
   故 **6 个应入 ⚫**。W-5 按「一个字段算一项」把它们整体记成 1 项 🟢。
5. 🟡 **给敌人一个暴击来源，`on_crit_dealt` 才有意义 —— 但这条要先解决 huiyan 的量级问题。**
   **可跑判据**：今天 `grep -l crit_chance_mod_bp godot/labs/combat_lab/data/{skills,statuses}/*.json`
   只命中 `huiyan.json`（`10000` = 每下必暴）。STATUS 记着它在装备通道上失控。
   **在有一个温和的暴击来源之前，任何 `on_crit_dealt` 内容都是死内容。**（未量）
6. 🟡 **本棒新增 2 个 ID 需要登记进 `docs/ids_and_tags.md`（`docs/` 不在 owns，交回由派单方补）**，
   逐条见 §八。
7. 🟡 **给 `drift_partners` 补一类判据：「测试里的裸计数 + 产品代码里的目录常量」。**
   **可跑判据**：今天 `python tools/drift_partners.py godot/labs/combat_lab/data/skills/qiaojia_zhui.json`
   返回 5 组绑定，**其中没有 `test_battle_assembler.gd`** —— 而那正是本棒唯一红掉的既有门。
   它已经能看见 `battle_assembler.gd` 的 `SKILLS_DIR` 常量（第 3 组），
   缺的是「**谁调用了 `BattleAssembler.load_libs()` 并对结果 `.size()` 做了 `assert_eq`**」这一跳。
   ⚠️ **但这是 `tools/`，本段判据 ④ 明令零新增** —— 记账，不做。
8. 🟡 **`escort_loot_split` 不再是干净的单变量格，这件事该进 combat_lab STATUS 的「已知问题」。**
   V-2b 的读数今天要连着「承接链 + 穿甲 + 出手权翻转」一起解释。（本棒不改 STATUS：它不在 owns。）

---

## 八、需要登记的 ID（`docs/ids_and_tags.md` §3，本棒无权改）

| ID | 类型 | 建议备注 |
|---|---|---|
| `skill.hidden_weapon.qiaojia_zhui` | skill | 撬甲锥（**X-2 承接链首棒**：单体近战·power 100 physical·CD 1·`armor_pen_flat 14`（全仓第一个非零穿甲载体）·`consume_status: status.cripple` + `target_rule_default: enemy_with_status`（73 个槽位第一次选用该规则））。tag 复用已登记 `hidden_weapon`/`armor_break`。已接入 `npc.qinghe.escort_prybar` + `encounter.qinghe.escort_loot_split`。 |
| `npc.qinghe.escort_prybar` | loadout | 撬甲盗宝贼 kit（`character_id`；三槽 撬甲锥(`enemy_with_status`) → 擒拿手 → 朴刀砍）。**刻意不叫 `npc.qinghe.escort_looter`**：`enc.qinghe.escort_looter` 已是触发器 ID，同名易混。 |
| — | — | **无新 tag**（`hidden_weapon` / `armor_break` 均已在 §2 combat 域登记） |
| — | — | **无新 status / mindlaw / encounter / topology**（`encounter.qinghe.escort_loot_split` 已登记于第 89 行之后，本棒只改它的两行 `loadout_id`，建议在该行追加一句「X-2 起两个盗宝贼改挂 `npc.qinghe.escort_prybar`」） |

---

## 九、复现

```powershell
# 前后读数（原始 json 落 reports/raw/，已在 .gitignore 忽略区）
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --sim escort_loot_split --seed 1    --runs 500 --full --out <abs>/x2_after_loot_split_s1.json
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --sim escort_loot_split --seed 1001 --runs 500 --full --out <abs>/x2_after_loot_split_s1001.json
# 期望失血 / CI：一次性脚本（写在系统临时目录的 scratchpad，刻意不入库，同 W-5 §6 / U-3 §六先例）
#   x2_hploss.py：读 per_run[].final_state.units.player.hp → 失血 = 120 − max(hp,0)
#                 → 均值 / 样本 sd / 均值 SE / 正态近似 95% CI / 「整段 ⊂ [20,80]?」
# 单场逐事件（本文 §4.1 那段就是它打出来的）
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --sim escort_loot_split --seed 7 --runs 1 --keep-events --full --out <abs>/x2_probe_s7.json
# 矩阵
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --matrix --seed 1 --runs 300 --out <abs>/x2_after_matrix.json
# 变异钉（三个，恢复走系统临时目录里的带前缀备份，不用 git checkout）
#   M1 撤掉 data/skills/qiaojia_zhui.json + data/loadouts/escort_prybar.json + 回滚 encounter 两行
#   M2 只把 qiaojia_zhui.json 的 consume_status 改成 null
#   M3 只把 qiaojia_zhui.json 的 armor_pen_flat 改成 0
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit `
  -gselect=test_encounter_setup.gd -gexit
```
