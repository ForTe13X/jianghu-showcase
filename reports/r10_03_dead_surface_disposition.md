<!-- R10-03 只读证据审计：除本报告外不改 schema/data/tools/code/tests/docs/roadmap。 -->

# R10-03：37 个 dead surface 的当前处置（2026-08-04）

> **判决先行。** W5 的核心判断仍成立：这 37 个字段/枚举值今天都没有形成“改值会改变玩家可观察行为”的独立语义；但旧报告的两类“零命中”说法需要修正：`action_type.attack/control` 已经通过 `== "buff"` 的 else 路径进入攻击结算，`zone.owner.player/neutral` 也通过 `== "enemy"` 的反面路径进入拓扑。它们不是完全没人读，而是**两个值运行时等价**。
>
> 当前处置：**删除 12 项 · 递延 17 项 · 实现 8 项**。这里的“递延”不是默认保留：它只允许作为已命名的内容元数据存在，**不得出现在玩家能力、功能完成度或验收声明里**；到对应 lab 开工仍没有 mutation gate，就删。
>
> **R10-14 第一批只删三项，而且恰好是：`objective.delay`、`objective.rescue`、`objective.seize`。** 三者不在 W5 的 37 个红项内（W5 把它们列为零数据项），但比任何已铺满数据的红项风险更低、更误导：当前 48 份 encounter 为 `defeat×41 / escape×7 / 其余×0`；`delay` 只改 `objective_result` 报告字段，`rescue/seize` 还直接落到“赢即成功”的默认分支。§五给出精确删除面与验收。

---

## 〇、基线、口径与本轮新增证据

| 项 | 当前读数 |
|---|---|
| 基线 | HEAD `7ed7184ae01647be50e7f26e4f36c43b99f84726`；工作树已有其他棒的并行改动，本棒不解释也不改它们 |
| W5 → 当前内容规模 | encounter `46→48` · skill `18→20` · loadout `36→37` · mindlaw `6→7` · status `24→25` · item `30→31`；arena 仍 3 份/10 zones，validation 仍 30，tile 仍 7，crime 仍 6 |
| 唯一仓内产出 | 本文件 `reports/r10_03_dead_surface_disposition.md` |
| “行为消费者” | loader/from_dict、to_dict/round-trip、schema drift、linter、测试 fixture、报告/meta 写出均**不算玩法行为**；必须能追到战斗/世界状态、决策、可见 UI，或能使验收 verdict 改变 |
| 处置 | **删除** = 当前语义重复/虚假，移除比补实现便宜；**递延** = 有明确未来所有者，当前只能称元数据；**实现** = 已有数据表达值得保留，应接进可观察路径并加 mutation gate |

本轮不是静态 grep 的复述，额外做了四层核验：

1. **数据面**：逐目录解析当前 JSON，确认值域与数量；例如 `intel_level=1×13/2×24/3×11`，20 招的 `school=external×15/internal×5`，30 case 的 `seed_start=1/runs=300`。
2. **对象流**：追 `from_dict → typed object → to_dict → Main/runner/screen`。`EncounterSetup.to_dict()` 确实整包传给 BattleScreen（`skeleton_lab/main.gd:1980-1985`），但屏重新 `from_dict` 后只经 `setup.display_name/objective/units` 渲染（`battle_log.gd:797-801,1017,1039`）；整包转发不等于 `intel_level` 被消费。tile 同理，`game_state.gd:610-620` 把完整 `WorldTileState.to_dict()` 落盘，但候选键仍须有后续逐键读取。
3. **门/报告面**：`python tools/check_content.py` 当前绿（232 个内容文件、0 违规、44 个 R2 SKIP），同时明确暴露 `build×30`、`faction×7`、`poi×7` 只是“引用类别尚无内容”的跳过面。`seed_start/runs` 只被 R7 检查 pair 内相同（`tools/check_content.py:375-415`），不是 runner 参数。
4. **运行证据**：实跑 `test_encounter_setup` 为 **53/53、490 asserts**；其中 X2 门打印承接槽“关 56 / 开 91、换错筛子后开 0”，Y2 门打印 armor-pen 四组失血差。这证明 W5 邻近的 `consume_status/armor_pen_flat` 已真实兑现，也证明 `intel_level` 的现有测试仅守 loader 范围/round-trip，不能替它声称玩法语义。

---

## 一、W5 之后确实发生了什么

### 1.1 X2 与后续内容纠正了邻近的黑项，不替 37 个红项洗白

- `skill.hidden_weapon.qiaojia_zhui` 现在声明 `consume_status=status.cripple` 与 `armor_pen_flat=14`；`npc.qinghe.escort_prybar` 的槽位第一次选择 `enemy_with_status`。运行链是 `action_executor.gd:249-258 → target_rules.gd:92-99 → battle_sim.gd:684 → damage_pipeline.gd:156`，并由本轮实跑的 X2 mutation gate 钉住。
- `status.qinghe.jiaxi` 现在提供 `armor_pen_flat=8`；Y2 gate 证明 status 侧也进入 `_eff_attacker_field → DamagePipeline`。
- `mindlaw.xunfeng_jue` 现在订阅 `on_turn_start`；7 门心法触发分布为 `on_battle_start×3/on_hp_below×1/on_hit_taken×1/on_turn_start×1/on_kill×1`。因此 W5 的“on_turn_start 有分支无内容”已经过期。
- `skill.charges_per_battle` 仍是半实装：执行器按 `skill_id` 读 `charges_spent`（`action_executor.gd:235-237`），唯一产品写点仍按 `loadout.passive_id` 写（`battle_sim.gd:821-822`）。它不在 37 项内，但仍是典型**假能力**，不能因有 if 就称可用。

### 1.2 W5 的两处“全量零命中”需要按默认/通配分支收窄

- `action_type.attack/control`：当前 `battle_sim.gd:453-458` 明确 `buff` 走无伤路径，其余值走 `_resolve_attack_action`；`sim_runner.gd:422-452` 也用 `==/!= buff` 派生时序。因此 `attack/control` 不是零消费，而是**同一 else 别名**。
- `owner.player/neutral`：loader 用 `owner_by_id.values().has("player")` 保证玩家区、用 `=="enemy"` 保证增援区（`tactical_map_spec.gd:79-88,270-274`）；BattleView 只在 `owner=="enemy"` 时计敌方接触边（`battle_view.gd:240-247`）。所以 `player/neutral` 也不是零消费，而是当前玩法里**同一 non-enemy 别名**。

---

## 二、37 项逐项处置

表内 37 行严格沿用 W5 的计数口径：枚举值单列；`aoe` 整段按一个 schema 项计；七个 schema 的 `tags` 各自计一项。

| # | 字段 / 枚举值 | 当前事实与消费者 | 处置 | 验收/边界 |
|---:|---|---|:---:|---|
| 1 | `encounter.intel_level` | 48/48 填（1×13/2×24/3×11）；除 `encounter_setup.gd:30,48,102-107,162` 的 loader/canonical 外无读。整包 setup 虽进屏，屏只读展示名/objective/units | **递延** | 所有者 = prebattle intel；在它能改变一条玩家可见披露或战前选项前，只能叫元数据，不得叫“庙算系统” |
| 2 | `skill.school.external` | 20 招中 15；只在 `skill_def.gd:70,123-126,225` 装载/回写，schema drift 测试守闭集 | **递延** | 所有者 = learning/equipment prerequisite；须用 mutation 证明 external/internal 改值会改变资格或 UI |
| 3 | `skill.school.internal` | 20 招中 5；同 #2，无独立运行分支 | **递延** | 同 #2；不能把分类标签写成门派克制机制 |
| 4 | `skill.aoe`（shape+size 整段） | 4 招填 `{adjacent_all,1}`；只在 `skill_def.gd:76,154-158,231,334-353` 归一化。真实多目标由 `target_rules.gd:82-91` 的 `all_adjacent_enemies` 直接返回 | **删除** | 删除数据/loader/schema 后，同 seed report/hash 必须逐位相同；`densest_cell_enemy` 文档不得再声称 sim 会展开 `skill.aoe` |
| 5 | `aoe_shape.adjacent_all` | 只作为 #4 的嵌套枚举；不参与 `_densest_cell` 或伤害展开 | **删除** | 随 #4 一起删；未来若做锚点 AoE，应以新 contract 重新引入，不保留同名假钩子 |
| 6 | `skill.target_rules_allowed` | 当前 20 招共 38 个条目；loader 只校验 default ∈ allowed（`skill_def.gd:180-193`），R5 只校验全局 registry；槽 override 在 `action_executor.gd:249-251` 直接采用，从不与 allowed 求交 | **实现** | 在 loadout/assembly seam fail-loud；将任一槽改成“registry 合法但本招不 allowed”必须使门红，合法槽行为不变 |
| 7 | `skill.tags` | 当前 37 个 token；唯一有效消费者是 `check_content.py:308-323` 的 R3。运行时 `TagRegistry` 仅自包含，无调用者 | **递延** | 只称“受词库约束的作者元数据”；若未来拿 tag 做战斗分支，先建具名 consumer 与 mutation gate，禁止万能 tag 条件 |
| 8 | `effect_type.damage` | 当前 15 招声明；`battle_sim.gd:833-835` 显式 no-op，实际伤害由 skill.power 主管线产生 | **删除** | 从 15 份内容/enum 移除后事件、伤害、hash 逐位相同；这是装饰性伪 effect |
| 9 | `action_type.attack` | 15 招；现在因 `action_type==buff` 的反面进入攻击路径（`battle_sim.gd:453-458`），不再是“零命中” | **递延** | **不是 dead field**，但只是 non-buff 基类值；文档不得声称它与 control 有不同执行优先级 |
| 10 | `action_type.control` | 4 招；与 attack 走同一 else，控制来自 effects/status，不来自该枚举值 | **删除** | 先把 4 招归为 attack；同 seed 行为逐位相同后删枚举。若产品真要 control 优先级，应另立 contract 再引入 |
| 11 | `status.tags` | 25 状态共 19 token；R3 + loader/round-trip，零运行分支 | **递延** | 所有者 = combat authoring/search；不得把 armor_break 等 tag 当成已实现的结算类别 |
| 12 | `loadout.lightness_id` | 37 loadout 中 35 显式空串、2 缺省；仅 `loadout_def.gd:20,36,76,96,122` loader/canonical，轻功系统不存在 | **删除** | 先删 35 个空写与 schema 字段；无 lightness contract 前不留“装了轻功”的 API 外观 |
| 13 | `mindlaw.tags` | 7 心法共 3 token；R3 + loader，触发/效果结算不读 | **递延** | 心法检索元数据；真正行为只认 `trigger/effects/charges_per_battle` |
| 14 | `zone.width` | 10 zones 全填；`tactical_map_spec.gd:205-220` 只校验正整数。单位 cell 进入 BattleView，但从不校验 `< width` | **实现** | assembly 时越界 cell 必须 fail-loud；至少一条 width mutation 能使门红 |
| 15 | `zone.height` | 同 #14；当前 cell Chebyshev 只读单位坐标（`target_rules.gd:201-207`），不读边界 | **实现** | 同 #14，分别钉 x/y 边界，避免只接一维 |
| 16 | `owner.player` | 3 个 zone；loader 明确要求至少一个 player（`tactical_map_spec.gd:83-85`），运行时又把它归入 non-enemy | **递延** | **不是零消费**；当前语义只需“玩家起始区/非敌区”。不要虚构与 neutral 的战斗差异 |
| 17 | `owner.neutral` | 2 个 exit zone；BattleView 与 player 同为 non-enemy，退出行为由独立 `exit_zone` 字段决定 | **删除** | 把两个 neutral 改 player 后，拓扑/脱离读数逐位相同才删枚举；当前它只制造不存在的第三方归属感 |
| 18 | `validation.metric.objective_success_bp` | 30/30；runner/analysis 从未读 case.metric，指标在 `sim_analysis.gd:49,86-87,161` 写死 | **删除** | 单值 enum 不提供选择能力；删除后 matrix JSON/MD 除 manifest 原文外不变 |
| 19 | `validation.seed_start` | 30/30 为 1；R7 仅检查 pair 内相同（`check_content.py:375-415`），实际 seed 来自 CLI（`sim_runner.gd:206-258`） | **删除** | 报告继续以真实 `meta.base_seed` 为权威；不能把未执行的 manifest 数字叫预注册 seed window |
| 20 | `validation.runs` | 30/30 为 300；同 #19，实际 runs 来自 CLI，smoke 常用 5/120 也不会触发 manifest 错误 | **删除** | 报告继续读 `meta.runs`；删 schema 的 R7 `same_fields`，避免门守一个 runner 不执行的值 |
| 21 | `validation.build_id` | 30 个真值；R2 当前全部 SKIP（`check_content` 输出 `build×30`），`_build_meta` 不提取它；Pareto 实际按 `manifest_archetype` 分组 | **实现** | 先建立 build 内容/闭集，再把 build_id 注入 meta 与报告；不得继续让 schema doc 声称“S5 消费” |
| 22 | `variant_role.baseline` | 17 case；runner 只写 `meta.manifest_variant_role`（`sim_runner.gd:369`），analysis 零读取 | **删除** | pair/专用 `rearrange_role` 已承载现有分组；删除后全部 verdict 不变 |
| 23 | `variant_role.candidate` | 13 case；同 #22，写出但无人判 | **删除** | 同 #22；若未来要通用 A/B 算子，应以消费者+阈值门重新引入 |
| 24 | `world_tile.terrain` | 7/7、六取值；loader + terrain R5，运行时路径仅用 coords/visibility/travel/bandit/encounter/loot 等，不读 terrain | **实现** | 最便宜先接世界屏地貌披露；改 terrain 必须改变一条可见标签，且不得影响 RNG/hash |
| 25 | `world_tile.danger_tier` | 7/7（0/1/2/3）；只有 loader/canonical。真实遇敌概率读 `bandit_activity`（`travel_resolver.gd:97-105`），UI 风险披露也由它派生 | **删除** | 作为重复手填危险轴删除；若需档位，从 bandit_activity 单向派生，禁止双权威 |
| 26 | `world_tile.market_access` | 7/7 真值；只在 `world_tile_state.gd` 校验/回写，市场系统不存在 | **递延** | 所有者 = Economy lab；当前只能称预留 gauge，禁止称交易价格/商店已受影响 |
| 27 | `world_tile.owner_faction` | 1 真值、6 null；R2 因 faction 类别无内容全部 SKIP，运行时无读 | **递延** | 所有者 = faction simulation；先建立 faction 内容集与非 SKIP 引用门 |
| 28 | `world_tile.nearby_factions` | 6 个条目；同 #27，R2 SKIP、运行时无读 | **递延** | 同 #27；不能把列表存在写成势力传播已实现 |
| 29 | `world_tile.known_pois` | 4 个真 ID；R2 因 poi 类别无内容 SKIP，世界屏不读 | **实现** | 接地图/世界屏的已知地点列表；改列表必须改变可见 UI，空/悬空须 fail-loud |
| 30 | `world_tile.hidden_pois` | 3 个真 ID；R2 SKIP；schema 声称 insight 揭示，但 `_arrival_visibility_deltas` 不会产生 insight | **实现** | 与 insight promotion 同棒完成；未到 insight 不显示、到 insight 精确揭示，正反 mutation 都要有 |
| 31 | `world_tile.local_seed` | 7/7 为 0；loader/canonical only，schema 自称二期 LocalMapSpec | **递延** | 所有者 = LocalMapSpec；在该 lab 立项前，保持 0 也不得声称本地地图可复现 |
| 32 | `world_tile.tags` | 当前 16 token；R3-only，无世界行为消费者 | **递延** | 仅作者元数据；不要用 `night_danger/hidden_path` 暗示夜间/暗道机制存在 |
| 33 | `crime.tags` | 6 crimes 各 1 token；CrimeLedger 只读三种 delta，tags 只进 R3/loader | **递延** | 所有者 = law reaction/query；当前犯罪后果只由 delta 定义，不按 theft/murder 分类分支 |
| 34 | `item.rarity` | 31/31、四档；loader + loot registry R5，掉落权重/UI/装备均不读 | **实现** | 先接库存/战利品可见品质（不先偷偷改掉率）；改 rarity 必须只改表现，数值/RNG 不变 |
| 35 | `item.base_value` | 31/31 真值；loader/canonical only，schema 明说非市场价 | **递延** | 所有者 = Economy lab；任何价格公式落地前禁止把它展示为售价 |
| 36 | `item.grant_skill_ids` | 3 件装备填；R2 会校验 skill 存在，`build_assembler.gd:98-100` 明确不注入 loadout；参悟真通道用 `learn_skill_id` | **递延** | 所有者 = equipment-granted skill/loadout editing；当前只叫惰性台账，不能称装备后可出招 |
| 37 | `item.tags` | 31 items 共 66 token；R3-only，库存/掉落/装备/消费路径均不读 | **递延** | 所有者 = Economy 查询/定价；`scarce/luxury/local_product` 目前不影响价格或掉率 |

### 2.1 哪些是“假能力”而不只是普通死字段

优先纠正文案/接口预期的对象：

- `objective.delay/rescue/seize`：枚举存在让作者以为有三种任务；实际只有报告标签或 defeat 兜底。
- `validation.seed_start/runs`：看起来是可复现实验参数；runner 完全服从 CLI。R7 只保证两份没被执行的数字相同。
- `validation.build_id`：schema doc 声称 S5 消费；S5 实际按 `manifest_archetype` 分组（`sim_analysis.gd:1278-1305`）。
- `validation.variant_role`：meta 写出却不参加任何断言；“baseline/candidate”不决定比较方向。
- `skill.charges_per_battle`：有 gate 但计数按另一种 ID 写，主动招永远耗不完。
- `skill.aoe` 与 `effect_type.damage`：数据形状极像真实结算指令，实际分别被 target rule 与 power 管线旁路。
- `world.tags` 的 `night_danger/hidden_path`、item.tags 的 `scarce/luxury`：词看起来像机制，今天只有 linter 认识这些词。

---

## 三、假阴性复核：为什么这次不靠 grep 下结论

| 风险 | 本轮处理 | 结论 |
|---|---|---|
| renamed snapshot/delta/meta key | 追到字段进入中间对象后的新名：`range→attack_range`（`skill_def.gd:75 → target_rules.gd:61`）、`crit_mult_mod_bp→crit_mult_delta_bp`（`battle_sim.gd:676-677`）、`damage_taken_mod_bp→damage_taken_delta_bp`（`battle_sim.gd:700 → damage_pipeline.gd:128`） | 这些是活字段，没有误塞进 37；`manifest_variant_role` 虽改名写 meta，analysis 仍零读取 |
| whole-Dictionary forwarding | 追 `EncounterSetup.to_dict` 到 BattleScreen、`WorldTileState.to_dict` 到存档/WorldTick；再核下游逐键读取 | `intel_level` 与 9 个 world 红项没有因“整包被传了”而变活 |
| open-key dict | 单独检查 `resource_pools` 与 status resists 这类动态键遍历；它们是真正的开放字典，不等于相邻固定字段会被 wildcard 消费 | 37 项里没有靠开放键逃逸的项 |
| wildcard/default match | 检查 `match _`、`== value` 的反面、`Dictionary.get(default)` | 修正了 `attack/control`、`player/neutral` 的“零命中”；同时确认 rescue/seize 落 objective 默认分支而非专属实现 |
| defaults/missing key | 区分“缺省后有行为”与“只 round-trip”：`lightness_id` 35 个空串+2 缺省，`local_seed` 全 0，aoe 16 缺省/4 显式 | 默认值没有形成消费者；显式写默认只扩大维护面 |
| dynamic case keys | `SimAnalysis.load_case_manifest` 原样保留 raw Dictionary，但 `_build_meta` 只逐个 `get` 固定键（`sim_runner.gd:351-369`） | metric/seed_start/runs/build_id 没有被动态遍历消费；variant_role 仅被写出 |
| cross-lab/report consumer | 全仓搜索候选键，排除历史报告自述与同名不同物；核 `check_content` 的 R2/R3/R5/R7、matrix meta 与 UI | tags/terrain/rarity 是门禁消费者；seed/runs 是 R7；build/faction/poi 当前是 SKIP；这些都不等于玩法分支 |

特别的同名陷阱：`skeleton_lab/sim/loop_sim_runner.gd` 的局部 `build_id` 与 `runs` 不是 validation case 字段；不能用它们给 manifest 字段“算命中”。

---

## 四、可复现命令与负例协议

### 4.1 本轮实际执行

```powershell
# 当前数据量/取值：PowerShell ConvertFrom-Json 逐目录解析，不以文本行数代替对象数
Get-ChildItem godot/labs/combat_lab/data/encounters -Filter *.json |
  ForEach-Object { Get-Content -Raw -Encoding utf8 $_ | ConvertFrom-Json } |
  Group-Object objective

# 真实消费者 + 可能的改名/默认/整包转发路径
rg -n 'intel_level|school|aoe|target_rules_allowed|lightness_id|manifest_variant_role' godot --glob '*.gd'
rg -n 'terrain|danger_tier|market_access|owner_faction|nearby_factions|known_pois|hidden_pois|local_seed' godot --glob '*.gd'
rg -n 'rarity|base_value|grant_skill_ids|TagRegistry' godot --glob '*.gd'

python tools/check_content.py
# PASS：232 个内容文件，0 违规，44 SKIP；build×30 / faction×7 / poi×7 均为类别尚无内容

godot --headless --path godot -s res://addons/gut/gut_cmdln.gd `
  -gdir=res://tests/unit -gselect=test_encounter_setup -gexit
# PASS：53/53 tests，490 asserts；X2/Y2 mutation 输出证明承接链与双载体穿甲当前是活的
```

### 4.2 后续每个“删除/实现”必须过的负例

静态零命中不能作为验收。对每项取一个现有 fixture A，仅改候选字段为 B，固定 seed/runs，比较**去掉 `generated_at/elapsed_ms` 后的递归 JSON**：

```powershell
# 例：同一 scenario 固定种子跑两份；B 只允许改一个候选字段
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --sim <scenario> --seed 1 --runs 120 --full --out <A.json>
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- `
  --sim <scenario> --seed 1 --runs 120 --full --out <B.json>
```

- **删除项负例**：A/B 的 result、events、final_state_hash、matrix verdict 必须逐位相同；否则说明删错。
- **实现项正反例**：合法 mutation 必须只改变 contract 指定的观察面；破坏 mutation（越界 cell、不 allowed target rule、insight 前读取 hidden POI）必须 fail-loud 或门红。
- **递延项负例**：当前若 mutation 改变玩法，说明本报告漏了消费者；应立刻从递延改为保留/实现，并补门。若不改变，则文档/UI 不得暗示它已实现。
- **报告专用项**：仅 JSON 多一个键不算成功；至少要有 analysis assertion 或人类报告的一条受该值控制的可验证分支。

---

## 五、R10-14：恰好前三个最低风险误导删除项

### 1. `objective.delay`

- **零数据**：48 份 encounter 无一使用。
- **假行为**：`battle_sim.gd:1134-1135` 只把“不输”写成 objective success；BattleSim 的真实 terminal result 不读 objective（`battle_sim.gd:954-964`），Skeleton 战后落账读 result 而不读 objective_result（`game_state.gd:872,973-983`）。
- **删除面**：`EncounterSetup.OBJECTIVES`、encounter schema enum/doc、`_objective_result` 的 delay case、对应 drift/拒绝测试。

### 2. `objective.rescue`

- **零数据**，也没有“被救目标/存活/到达出口”的状态字段。
- **假行为**：落 `_`，逐字等价 `defeat`（`battle_sim.gd:1127-1137`）。
- **删除面**：OBJECTIVES/schema enum/doc + 加一条 `rescue` 必须被 loader 拒绝的负例；没有产品分支可删。

### 3. `objective.seize`

- **零数据**，也没有“夺取物/持有者/带出战场”的状态字段。
- **假行为**：同 rescue，落 `_` 变成“赢即夺得”。
- **删除面**：同 rescue；加 `seize` 拒绝负例。

R10-14 的验收合同：

1. 全仓内容搜索对三值为 0；`EncounterSetup.from_dict` 分别拒绝三值。
2. 现有 48 encounter 全量 load 通过；`test_encounter_setup`、全 GUT、七道 Python 门、Godot import 全绿。
3. `--matrix --seed 1 --runs 120` 删除前后剥 volatile 字段递归 diff 为 0；现有 `defeat/escape` 的 objective_result 逐位不变。
4. 不顺手删除 37 项里的任何已铺数据字段；下一批由本报告表格另派棒，避免把“零数据 enum 清理”与“内容迁移”混成一棒。

---

## 六、最终 verdict

**R10-03：PASS（可派 R10-14）。** 37 项已在当前树逐项重判并各得一个处置；X2/后续兑现项、默认/通配分支、整包转发、动态键、linter/report-only 与跨 lab SKIP 都已单独处理。第一批删除范围严格锁为 `objective.delay/rescue/seize` 三值，具备零数据、零现有行为、可 mutation 验收三重条件。

本报告没有修改任何 schema/data/tools/code/tests/docs/roadmap；V-DOC 结果见交付消息（新增报告会使 README 的动态 report 计数需要由整合棒统一刷新）。
