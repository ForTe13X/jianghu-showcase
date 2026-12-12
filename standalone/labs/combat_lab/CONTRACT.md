# combat_lab CONTRACT

> 当前 schema_version：1。公共面已被 skeleton 消费，按**冻结契约**处理；破坏性变更须同棒更新双方 CONTRACT 与回归测试。字段权威见本页及 docs/design/COMBAT_DESIGN.md §2、§6。

## 核心入口（纯函数）

```text
BattleSim.resolve(setup: EncounterSetup, seed: int, commands: Array = []) -> BattleReport   # 磁盘加载内容
BattleSim.resolve_with(setup, seed, commands, libs, arena) -> BattleReport                    # 注入内容（演武场/C7c 批量/测试）
BattleSim.resolve_probe(setup, seed, commands, libs, arena) -> {report, rng_cursor}          # RNG 流回归探针（S0）
```
**`resolve_probe`（S0 加）**：同 `resolve_with`，额外返回 resolve 结束时的 battle 流 `cursor`（`RngStream.cursor()`）——**唯一能证明掷骰次数与顺序完全一致**的量（事件日志与 `final_state_hash` 都证明不了「有没有多消耗一格 RNG」）。用途 = 把**铁则 2**「新掷骰点必须条件守卫、参数中性默认时禁止消费 battle 流」变成可执行断言（S1 起每个新掷骰点复用）。**刻意不入 BattleReport 形状**：cursor 是 int64 位模式（PCG 状态占满 64 位、可 > 2^53），进 JSON 经 float64 会静默丢精度 → 落盘即得**假相等**；故只在进程内传递。

commands 仅允许"方针切换"类离散指令（量化到回合边界）；扫荡 = 空 commands。庙算/演武场/扫荡必须调用本函数，禁止简化估算器。**C7b 落地**：`resolve` 从 `data/{skills,loadouts,mindlaws,arenas}/` + immobilize registry 加载内容库（内容静态，纯函数不破推演同构），`resolve_with` 收注入内容供批量/合成测试；`commands` T1 占位未消费（stance 由 loadout 定，干预 timeline 归 T2）。**reducer-backed**：一切战斗状态变化只经 `Reducer.apply(state, deltas)`（硬约束 #1）、逐动作 `StateHash` 可冻结 → 落地不变量①（同 seed 逐位一致）③（本函数是唯一结算路径）；**随机只走 battle 流**（硬约束 #2）；全整数/定点（硬约束 #3）。

## Build Preview DTO（R10-05）

```text
CbtBuildPreview.project(loadout_id: Variant, libs: Dictionary) -> Dictionary | null
```

`libs` 取 `BattleAssembler.load_libs()` 的等形内容库（至少 `loadouts`/`skills`；loadout 有 `passive_id` 时还须 `mindlaws`）。本入口是**纯静态事实投影**：只读已归一化的 `LoadoutDef` / `SkillDef` / `MindlawDef`，不依赖 Node、不读写 state、不消费 RNG、不调用 `BattleSim`，也不模拟伤害、胜率或 settlement。坏/空/未知 loadout id、坏库形状、悬空 skill/mindlaw 引用 → `push_error` + `null`，不返回半份 DTO。

顶层键序与形状固定为 `{loadout_id, strengths, costs, element, qi}`：
- `strengths[]` / `costs[]` 每项统一为 `{code, evidence_id, values}`。`strengths` 依次为 stance 事实 → LoadoutDef 槽序的逐槽事实（damage_type/**element**/range/power/target_rule/conditions/已实现 effects）→ passive 事实；`costs` 按槽序给出 qi_cost/cooldown，再给 passive 的 charges budget。代码只分类事实，不输出「强/弱」「推荐」「胜率」等推断。
- R10-03 已证伪的假公共面不得进入 DTO：不暴露 `SkillDef.aoe`（群体选择以运行时消费的 `target_rule` 为准）、`LoadoutDef.lightness_id`（死字段）、主动技能 `charges_per_battle`（读写路径未闭环）、`school`（仅 taxonomy）或 `action_type`（`control` 在运行时归一到 attack，并非独立机制）。skill/passive `effects` 都按共用执行器过滤当前 no-op 的 `damage`/`move_self`/`move_target`；实际伤害事实由 damage_type/element/range/power 表达，其余已实现 effect 原样深拷贝。passive trigger 与 charges 是真实运行时面，保留。
- `element = {code, values:{declared, non_neutral}, evidence[]}`；evidence 按槽序逐项给 `{evidence_id=skill.id, values:{slot_index, element}}`。**元素的唯一来源是 `SkillDef.element`**：`display_name` 或 `tags` 即使含 `thunder` 也不得把默认 `neutral` 改判成雷。故 `雷音拳` 当前投影为 neutral，显式 `element:"thunder"` 的 `奔雷刀` 才投影为 thunder。
- `qi = {code, evidence[]}`；逐槽只给 `{skill.id, slot_index, qi_cost}`，不把总和伪装成续航/可释放次数。

所有数组顺序均取内容声明序（稳定且有语义），嵌套数组/字典全部深拷贝；消费方可为 UI 整理 DTO 而不污染加载库。该 DTO 是**战前只读报告面**，不进 canonical state / StateHash / 存档。

## Defeat Observation DTO（R10-12）

```text
CbtDefeatAnalysis.project(report: Dictionary) -> Array | null
```

这是 skeleton 败局界面可消费的**唯一战后观察投影入口**。输入必须是当前 `BattleSim.REPORT_SCHEMA_VERSION` 的完整 `BattleReport`，且 `outcome.schema_version == BattleSim.OUTCOME_SCHEMA_VERSION`、顶层与 outcome 的 `result` 精确相等、outcome 同时包含 player/enemy 单位；`lose` 还必须至少有一名真实 player casualty。投影会先原子校验完整输入，再处理结局：`win|escape|timeout -> []`；没有受支持证据的合法败局也返回 `[]`；坏 schema、坏单位/阵营关系、坏 casualty、坏受支持事件字段或坏 `rule_fire` 行均 `push_error + null`，绝不泄露半份结果。

成功 DTO 最多 3 项，每项键序与形状固定为 `{code, priority, evidence_refs}`；同类证据最多保留战报顺序中的前 3 个，引用采用只指向输入报告的 JSON Pointer 风格（如 `/events/4`、`/events/7/rule_fire/1`）。输出按 priority 降序、同分按 code 字典序稳定排序。闭集及固定优先级为：

- `escape_blocked_immobilized` 100
- `player_took_reflect_damage` 90
- `escape_route_blocked` 80
- `player_action_skipped_stunned` 70
- `enemy_damage_immune` 60
- `enemy_shield_absorbed_damage` 50
- `player_skill_blocked_insufficient_qi` 40
- `player_skill_blocked_cooldown` 30
- `player_attack_missed` 20

分类只读受支持事件的**类型、单位阵营关系、结构化数值与 `ActionExecutor` 闭集 token**；`encounter_id`、character/unit/skill id 的拼写、`display_name`、`detail` 文本与内容标签都不是判据。它只陈述“本场记录到什么限制”，**不是因果模型、归责器或推荐引擎**：不得输出根因、反事实、胜率、流派/装备/行动建议，也不得在缺证据时补通用提示。实现是纯 `RefCounted` 静态投影：不依赖 Node、不调用 `BattleSim.resolve`、不读写 state、不消费 RNG、不修改报告、不进 canonical state / StateHash / 存档。skeleton 的跨 lab 白名单只允许经 `CbtDefeatAnalysis` facade 调用，禁止直接依赖 combat 内部定义。

## 输出类型（字段级要点）

- **EncounterSetup**（`godot/labs/combat_lab/encounter_setup.gd`，C7a 落地）：一场遭遇的完整战前定义 = `BattleSim.resolve` 的输入面。纯数据 RefCounted + 归一化 loader（`from_dict` / `from_json_string` / `to_dict`），风格同 core / SkillDef（未知键/缺必填/坏枚举/坏范围/内部引用不自洽 → push_error 返回 null）。**推演同构性前提**（见「不负责」：不读 world 状态，一切输入必须在 setup 内）：resolve 纯函数，一场战斗的全部输入都装在此对象里，故庙算/演武场/扫荡对同一 setup+seed 必得同一 BattleReport。`rng_seed` 由 resolve 传，**不在 setup**。字段（键序唯一权威 `EncounterSetup.ENCOUNTER_KEYS`，决定 to_dict canonical 顺序）：
  - `schema_version`（int，仅支持 1）· `id`（必填非空，`encounter.*`；`encounter` **不在** ids_and_tags namespace 可省白名单 → 三段起，如 `encounter.qinghe.duel`）· `display_name`（可选，唯一允许中文）· `topology_id`（必填非空，`topology.*` arena 引用；存在性归 linter/装配器）· `objective`（可选枚举 `EncounterSetup.OBJECTIVES` = `defeat`/`escape`，默认 `defeat`；击败/逃脱。R10-14 删除从未形成完整玩法的占位值 `delay`/`rescue`/`seize`；loader 独立拒绝三值，直接篡改对象也由 BattleSim 报错并 fail-closed）· `doctrine`（可选 string，敌方 GroupTacticsAI 方针 T1 占位，无闭集枚举默认空）· `sweep_allowed`（可选 bool 默认 false；farm 战可扫荡、boss/剧情战不可，COMBAT_DESIGN §4）· `intel_level`（可选 int 0..`INTEL_LEVEL_MAX`(=3)，默认 0；庙算精度门控）· `units`（**必填非空**数组，见下）。
  - **unit**（键序权威 `UNIT_KEYS`）：`id`（本场战斗内唯一的**运行时**单位 id，局部 snake_case，**非**全局内容 ID、与 character.id 分离——同模板可上多个单位）· `side`（枚举 player/enemy）· `zone`（非空 zone id，∈ arena.zones 归 linter/装配器）· `cell`（可选 [int,int] 默认 [0,0]，整数值 float 回收）· `character`（**必填**，内嵌 `CharacterState` 快照，委托 core `CharacterState.from_dict` 归一化——hp/inner → 运行时 hp_max/qi_max 的映射归 C7 装配器）· `loadout_id`（必填非空，= 某 `LoadoutDef.character_id`（npc.*）；引用存在归 linter）· `roles`（可选 string[]，单位角色 token crossbow/controller/leader——目标规则 priority_*/enemy_leader 消费，**非** skill tag、不进 tag_registry）· `qi_regen`（可选 int≥0 默认 0，QiModel.regen 的 regen_per_turn 来源）· `escape_threshold`（可选 int≥1 默认 `ESCAPE_THRESHOLD_DEFAULT`(=3，对齐 EscapeModel.DEFAULT_ESCAPE_THRESHOLD)，仅 breakout 有意义）· `wave`（可选 int≥0 默认 0）。
  - **内部一致性**（loader 查）：单位 id 全 setup 内去重；须至少一个 side=player 与一个 side=enemy；`wave≥1`（增援）须 enemy 侧（增援 = 敌方压迫机制，COMBAT_DESIGN §1；T1 约束，schema 未冻结可后放宽）。
  - **设计定案**：① **增援波次表 = units 按 `wave` 字段分组**（wave 0 = 初始在场；wave≥1 = 增援波次序，被歼灭腾位后按序放行，对齐 `MobModifiers.reinforce_slots_open`）；**同波内的放行次序（U1 起是一条被声明的规则，此前只以一个局部下标的形式存在）= 作者在 `units[]` 里的声明序**（写在前面的先上场）——权威见下 `BattleSim.REINFORCE_ORDER_RULE`；**故重排一份 fixture 的 `units[]` 是一次内容编排决策**（`enemy_max_onfield` 只腾出 1 个空位时它单独决定同波两人里谁进场），不是无语义的书写顺序；增援单位入场 zone = 其自身 `zone` 字段（须 ∈ arena.reinforce_zones，装配器/linter 校验）——故**不设**独立 unit_ids 交叉引用的波次结构。② **战前 buff = 单位 `character.statuses`**（起手状态），**不设**独立备战字段——消耗品的战中规则化使用（HP<40% 自动用药）是 T2+，见 COMBAT_DESIGN §4。③ 干预 `commands`（方针切换 timeline）是 `resolve` 参数、**不在 setup**。
  - **边界（C7a 不做，归后续）**：跨文件引用校验（`topology_id → arena`、`units[].loadout_id → loadout`（R2 已接线，见下）、`unit.zone ∈ arena.zones`、增援 zone ∈ reinforce_zones）归 content linter / C7 装配器；ID 文法/namespace 白名单归后续 linter 规则；`character.id → npc` 存在性归 npc lab（内嵌快照，本 loader 不校验其引用）。EncounterSetup → BattleView snapshot 的**装配器**（per-unit qi_max/regen/roles/cooldowns/threat/escape-threshold/immobilize 注入、hp/inner 映射、波次驱动）归 C7 BattleSim session。
  - **6 seed encounter**（`data/encounters/*.json`）：`encounter.qinghe.duel_standoff`（**Bestiary v0 复原为断言 #4 的 1v1 单教众统计基线**——standoff、敌 = 单个校场教众挂教众 kit、objective=defeat、可扫荡）· `encounter.qinghe.encircle_1v6`（三面围捕 1v6 = 初始 3 + 增援 3 波、敌方带 roles crossbow/controller/leader、objective=defeat 硬刚基线=断言 1 载体、不可扫荡）· **C8 补两个矩阵格载体**：`encounter.qinghe.skirmish_1v3`（standoff 1v3，断言 #4 的 1v3 格，玩家与 duel 同模板、敌 = 3 教众）· `encounter.qinghe.encircle_1v3`（encircle 1v3 无增援，断言 #6 被围对照格——与 skirmish_1v3 同人同敌、仅拓扑不同）· **ST4b 控制内容**：`encounter.qinghe.skirmish_control_1v3`（standoff 1v3，玩家挂控制 build `npc.qinghe.chen_yu.control`、敌 = 3 教众，与 skirmish_1v3 **同拓扑同敌仅玩家 build 换控制流** = 控制破群殴的干净 A/B）· **Bestiary v0 竞争 rival**：`encounter.qinghe.duel_rival`（narrow_alley 1v1、敌挂竞争 rival kit `npc.qinghe.rival` hp 135、填 `1v1·normal·narrow_alley·kill` 空格 → 实测 71% 玩家胜（还 duel 竞争性）——**与 #4 单教众基线解耦**：耐久 rival 靠护盾/高血拖长 1v1 会抬高 #4 分母（per-turn 受击），故独立拓扑分格、不入 #4 的 standoff 对照）。除控制遭遇挂 `npc.qinghe.chen_yu.control` 外，其余引用 seed loadout `npc.qinghe.chen_yu`（玩家）/`npc.qinghe.bailian_thug`（敌方教众，ST4a 拆分）/`npc.qinghe.rival`（竞争 rival，Bestiary v0）。
- **TacticalMapSpec**（`godot/labs/combat_lab/tactical_map_spec.gd`，C2 落地）：锁区拓扑棋盘的静态定义（zone 图）。设计权威 ADR-0005 §决策2 + COMBAT_DESIGN §1。同风格纯数据 RefCounted + 归一化 loader（`from_dict` / `from_json_string` / `to_dict`），未知键/缺必填/坏枚举/坏范围/内部引用不自洽 → push_error 返回 null。**尺寸全整数格**（CLAUDE.md #3）。字段（键序唯一权威 `TacticalMapSpec.MAP_KEYS`，决定 to_dict canonical 顺序）：
  - `schema_version`（int，仅支持 1）· `id`（必填非空，topology.*，格式为 `topology.arena.*`）· `display_name`（可选，唯一允许中文）· `zones`（**必填非空**数组，见下）· `contact_edges`（可选，见下）· `exit_zone`（可选 string；空 = 无逃脱路线；非空须 ∈ zones 且至少落在一条接触边上——不可孤立）· `enemy_max_onfield`（**必填** int≥1；敌方同时在场上限 = 增援排队闸门，无普适默认值故强制显式声明）· `reinforce_zones`（可选 string[]；增援波次进入的敌方 zone，每个须 ∈ zones 且 owner=enemy，去重。波次表本身在 EncounterSetup，本 spec 只定入场位置）。
  - **zone**（键序权威 `ZONE_KEYS`）：`id`（spec 内唯一，局部 snake_case，**非**全局内容 ID、无 topology. 前缀）· `owner`（枚举 player/enemy/neutral，指 zone 归属侧非单位阵营，故演武场也成立）· `width`/`height`（必填 int≥1，整数格）· `tags`（可选 string[]，地形修正 tag——**C2 结构占位、seed 留空**，见边界）。**内部一致性**：zone id 全 spec 去重；须至少一个 owner=player 与一个 owner=enemy（战斗两侧）。
  - **contact_edge**（键序权威 `EDGE_KEYS`）：`a`/`b`（非空 zone id，须 ∈ zones，a≠b 禁自环）。无向边——loader 按端点字典序规范化（`{a,b}≡{b,a}`，护 round-trip + 去重）。"包围"重定义 = 所在格邻接 ≥2 敌方接触边（几何求值本体归执行器 C6）。
  - **边界（C2 不做，归后续）**：`zone.tags` 的 terrain 域词库 + R3 linting——需给 core `tag_registry` 加 `terrain` 域（触及 core/其 golden 测试，超 combat_lab 写域），且 terrain *语义*是执行器（C3+）的事，故整体推迟。ID 文法/namespace 白名单、`EncounterSetup.topology_id → 本 spec` 的跨文件引用校验归 content linter 后续规则。深层图属性（连通性/exit 可达路径）超单对象一致性，暂不校验。
  - **3 手工 arena**（`data/arenas/*.json`）：`topology.arena.standoff`（正面对峙 3×3 对 3×3，无 exit，纯歼灭基线/escape 对照）· `topology.arena.encircle`（三面围捕，中心 player zone 邻接 3 敌方接触边 = 被围，前向 exit，1v6 = 在场 6 后方增援）· `topology.arena.narrow_alley`（窄巷单口，单敌方接触边 = 永不被围，远端 exit，在场上限 2 压增援排队）。
- **SkillDef**（`godot/labs/combat_lab/skill_def.gd`，C1 落地）：一招主动武学的静态定义。纯数据 RefCounted + 归一化 loader（`from_dict` / `from_json_string` / `to_dict`），风格同 core 类型（未知键/缺必填/坏枚举/坏范围 → push_error 返回 null，fail-loud）。**全整数/定点**（CLAUDE.md #3）：草案里的概率/命中浮点落地为**整数万分比**（basis points 0..10000）——`effect.chance`、`accuracy_mod`（有符号）；JSON float 经 `CoreNum.coerce_int` 回收，小数/inf/nan 拒收。字段（键序唯一权威 `SkillDef.SKILL_KEYS`，决定 to_dict canonical 顺序）：
  - `schema_version`（int，仅支持 1）· `id`（必填非空，skill.*）· `display_name`（可选，唯一允许中文）· `school`（枚举 external/internal/lightness/arts）· `tags`（string[]，combat 域）· `action_type`（枚举 attack/buff/heal/control/move）· `cooldown`/`qi_cost`/`power`（int≥0）· `range`（int≥0，成员名 `attack_range`——避 GDScript 内建）· `aoe`（{shape∈single/row/column/cross/adjacent_all, size≥1}）· `damage_type`（枚举 physical/internal）· **`element`（S2 加，单值字符串，identity `neutral`，值域 = `element_registry` 闭集，R5 校验；单载体，无 StatusDef 对应项）**· `accuracy_mod`（有符号万分比）· **`crit_chance_mod_bp`（S1 加，delta identity 0，`[0,10000]`）/`crit_mult_mod_bp`（S1 加，delta identity 0 可负，`[-10000,100000]`）**——暴击双载体字段之一（同名字段也在 StatusDef，见下；DP2 §10.2）· **`armor_pen_flat`（S2 加，flat delta identity 0，`[0,10000]`）**——穿甲双载体字段之一（同名字段也在 StatusDef，见下；DP2 §10.2）· `target_rules_allowed`（string[]）· `target_rule_default`（非空时必须 ∈ allowed，loader 查内部自洽）· `effects`（[{type∈damage/apply_status/remove_status/shield/move_self/move_target, status?, stacks?≥1, duration?≥1或-1, chance?万分比, amount?≥0}]）· `charges_per_battle`（null 或 int≥1）· `momentum_generate`/`momentum_cost`（int≥0，T3 占位）· `consume_status`/`variant_of`（null 或非空 string，T3 占位）。
  - **边界（C1 不做，归后续）**：ID 文法、tags 登记、target_rule 是否属 12 规则库、variant_of/effect.status 引用是否存在——归 content linter / 执行器（C3/C4）。哪种 effect.type 需要哪些字段的语义校验归执行器。
- **LoadoutDef**（`godot/labs/combat_lab/loadout_def.gd`，C1 落地；ST4b 加 `grade`）：一个角色的战前出手配置。同风格纯数据 + 归一化 loader。字段（键序唯一权威 `LoadoutDef.LOADOUT_KEYS`）：`schema_version`（int，1）· `character_id`（必填非空 npc.*，兼作本 def 去重键）· `grade`（枚举 `normal`/`master`/`control`，默认 normal——**构筑档位，ST4b 矩阵 grade 轴的 loadout 侧权威**：normal=朴素基线 build（#4/#6 断言载体）/ master=备战精英 build（C9+ 未建，词汇预留）/ control=控制流 build（施加 stun/dot/减速取胜多敌，设计 §5）。`SimAnalysis.classify_cell` 从玩家 loadout 的 grade 派生格坐标，`on_matrix` 只认 {normal,master} → control build 落 off-matrix，不污染 normal 基线格）· `stance`（枚举 kill/cautious/snatch/breakout；T1 只实装 kill/breakout，schema 保留全 4 值前向兼容）· `passive_id`（可选 mindlaw.*）· `lightness_id`（可选 light.*）· `slots`（≤4，槽序=优先级；每槽 {skill_id 必填, target_rule?, conditions 数组≤1}）。**conditions 从 T1 起就是数组（上限 1 = CONDITIONS_MAX）以便 T2/T3 零迁移，T1 恒空**（条件求值是 T2 的事）；**C9a 起元素升格为条件对象 `{kind, <param>}`**（结构权威委托出手条件库 `ConditionRules.normalize_condition`，同 MindlawDef 委托 SkillDef.normalize_effects 的范式——条件对象形状不由 LoadoutDef 自持）。**零迁移**：空数组 round-trip 与旧 string_array 版逐位相同，现有内容 conditions 全空。schema 新增 `condition` 段（keys/kind_registry；`condition.keys` 与 `ConditionRules.CONDITION_KEYS` drift 锁死）。
- **MindlawDef**（`godot/labs/combat_lab/mindlaw_def.gd`，C4 落地）：一门被动心法的静态定义 = **1 触发器 + 1 效果 + 反应预算**（COMBAT_DESIGN §2）。同风格纯数据 RefCounted + 归一化 loader（fail-loud）。字段（键序权威 `MindlawDef.MINDLAW_KEYS`）：`schema_version`（int，1）· `id`（必填非空 `mindlaw.*`，namespace 可省两段合法）· `display_name`（可选中文）· `tags`（string[]，combat 域）· `trigger`（**必填枚举，7 触发器白名单闭集**：`on_battle_start`/`on_turn_start`/`on_hit_taken`/`on_crit_dealt`/`on_kill`/`on_hp_below`/`on_status_gained`；扩充红线不加万能触发器。trigger 是 loader 枚举**非独立 registry**——不属「目标规则库/条件库/tag 词库」三分离词库）· `trigger_param`（按 trigger 归一：`on_hp_below`→int 万分比阈值 1..10000（hp/hp_max < 阈值 触发）；`on_status_gained`→非空 status.* ID；其余 5 触发器须缺省/null——**参数与触发器不匹配 fail-loud**）· `effects`（**复用 SkillDef 的 effect 结构**，经 `SkillDef.normalize_effects` 归一，不新写 effect 类型）· `charges_per_battle`（反应预算 PP，**恒为正整数默认 3**，与主动招 SkillDef 默认 null 不限不同；被动触发次数硬有界 = 确定性收敛保险 + build 旋钮）。seed：`data/mindlaws/{tiebushan(on_hit_taken→shield),huti_shengong(on_hp_below 40%→shield)}.json`。
- **StatusDef**（`godot/labs/combat_lab/status_def.gd`，T1.5/ST1 落地）：一个状态特效的**静态定义**（status_id 到底做什么）——把 T1「只追加 id 串的 inert 标签」升格为数据驱动的运行时语义。同风格纯数据 RefCounted + 归一化 loader（fail-loud）。设计权威 `docs/design/STATUS_EFFECTS_DESIGN.md`。**与 S4 `StatusEffect{status_id,stacks,duration,source}`（实例）的分工**：StatusEffect 是挂在单位上的一次附着，StatusDef 是定义——故 **StatusDef 无 duration 字段**（duration 是施加招 `effect.duration` 决定的实例属性）。**ST1 只做定义 + 单对象归一化，无任何运行时**（状态实例化 / tick·duration·expiry / 眩晕门 / stat_mods 叠加 / dot 结算归 ST2/ST3）。字段（键序权威 `StatusDef.STATUS_KEYS`）：`schema_version`（int，1）· `id`（必填非空 `status.*`，namespace 可省两段合法）· `display_name`（可选中文）· `tags`（string[]，combat 域）· `action_gate`（枚举 `none`/`skip`，默认 none；skip=眩晕跳回合）· `stat_mods`（对象，键 ∈ 白名单闭集 `attack/defense/speed/evasion`，值 = **signed int 定值加性**——§8 拍板非万分比乘性，运行时结果夹取非负；未知属性键 fail-loud；canonical 按白名单序输出）· **`crit_chance_mod_bp`（S1 加，delta identity 0，`[0,10000]`）/`crit_mult_mod_bp`（S1 加，delta identity 0 可负，`[-10000,100000]`）**——暴击双载体字段之一（同名字段也在 SkillDef，上文）；build 授予，挂载于攻击方身上时生效，含普攻继承（`skill==null` 时 skill 侧取中性、status 侧照常生效，DP2 §3/§10.1）· **`armor_pen_flat`（S2 加，flat delta identity 0，`[0,10000]`）**——穿甲双载体字段之一（同名字段也在 SkillDef，上文）；build 授予，含普攻继承（同 crit_* 惯例）· **`resists`（S2 加，`{element:signed bp}`，identity 空，值范围 `[-10000,10000]`）**——防御方元素抗性/弱点，**单载体**（无 SkillDef 对应项）；键 = `element_registry` 闭集词（loader 只查非空字符串，registry 成员校验归 content linter，但 R5 目前仅覆盖 `SkillDef.element` 标量字段、未覆盖本字段的键，见「已知问题」）；fold_group=resist，因子=`10000−Σresist_bp[skill.element]`，clamp `[0,30000]`；`resist_bp=10000`（因子 0）仍被 `MIN_DAMAGE` 顶回 1，**100% 抗性 ≠ 免疫**（immune 门见下）· **S4b 防御侧语义包（DP2 §3/§10.2/§16⑫，全部单载体、无 SkillDef 对应项）**：`damage_taken_mod_bp`（delta，identity 0，可负，`[-10000,100000]`，fold_group=vulnerability，因子=`10000+Σdelta`，clamp `[0,30000]`）· `reflect_bp`（非负 delta，identity 0，`[0,10000]`；基数=本击 `hp_loss`，反弹为定值直伤，走 attacker 侧 `immune` 门与护盾、不递归、不发 on_kill，S11）· `immune`（bool，默认 false；floor **之后**独立布尔门，不能用 ×0 乘数表达——会被 `MIN_DAMAGE` 顶回 1；挡主伤害与副伤害，**只挡伤害不挡命中判定/status 施加**，S9）· `flat_reduction`（非负 flat，identity 0，`[0,10000]`；落点 S5 raw，顺位=mitig（含穿甲/内伤÷2）之后、floor 之前——不受穿甲吃穿、不被内伤减半的独立减伤层，boss「罡气护体」纯削韧）· `control_toughness`（`{threshold,gain_per_attempt,decay_per_turn}` 均 int≥0 默认 0，`threshold<=0`=未激活；韧性条形态，S4a boss probe 数据支持定案——每次硬控施加尝试破韧值 `+gain_per_attempt`，每回合起始衰减 `-decay_per_turn`（floor 0），累计 `>=threshold` 才放行满时长并清零，否则整段拦下 `status_resisted`；只对硬控生效 `action_gate=="skip"`/`immobilize`；破韧值物理编码复用状态自身 `status_stacks[id]`，非新增 unit state 键——见下 BattleSim 接线段）· `dot`（{`amount`(int≥0，默认 0，>0 才 tick), `damage_type`(枚举 physical/internal，默认 physical)}——**定值整数免 RNG**，§8 拍板）· `immobilize`（bool，默认 false；禁轻功——ST3 一步收编现 registry 后成唯一权威）· `max_stacks`（int≥1，默认 1；linear 缩放封顶靠此，不设全局封顶）· `stack_rule`（枚举 `refresh_duration`/`add_stacks`/`both`，默认 refresh_duration；重复施加合并行为，装配器/apply_status 消费归 ST2）· `stack_scaling`（枚举 `none`/`linear`，默认 none；linear=stat_mods/dot ×stacks，**S1 起 crit_chance_mod_bp/crit_mult_mod_bp 同受此支配**，与 stat_mods 同一叠层范式）· `consume_tag`（null 或非空 string，T3 承接链钩子占位）。seed catalog：`data/statuses/{chill(cold+control·speed−2·可叠 linear),stun(action_gate skip·不可叠),cripple(attack−3 speed−2),bleed(dot 5 physical·add_stacks),poison(dot 4 internal·add_stacks),net(immobilize)}.json`（6 个）+ P0/S2/S3/S4b/S5/C9b/W-2/V-2b 后续内容（frostbite/burn/poyao/thunder_ward/beiming/tiegu_shen/yidao_huanshi/jinzhong_zhao/ruodian/jingang_bufang/huiyan/xuli/beishui/tiaoxi/zhanyi/pozhao/shishen/**wangming_san**（V-2b：全仓第一条**有定价的**硬控失效面 —— `control_toughness` 预热期与 `damage_taken_mod_bp: 3000` 定价焊在同一个词条里，`test_encounter_setup.test_v2b_the_stun_wall_is_priced_not_a_blanket_immunity` 是那条纪律的门），逐条说明见 ids_and_tags）。⚠️ **份数刻意不在此复述**（此处曾写死「共 17 个 seed 状态」而实测 24，X5a 那类「一个事实的繁殖」）：唯一权威 = `data/statuses/` 本身与 `test_status_def.test_seed_content_loads` 的计数门。**ST2/ST3 已全落运行时**（见下 BattleSim「状态运行时」）：`stat_mods` 经 `_eff_stat` 叠加（ST2）、`stack_rule`/`max_stacks` 经 `apply_status` 合并叠层（ST2）、tick 递减/到期（ST2）、`action_gate==skip` 眩晕跳行动（ST3）、`dot.amount` 每回合定值扣血（ST3）、`immobilize` 派生撤离门集合（ST3）——StatusDef 全字段「实际生效」。**边界（仍不做，归后续）**：consume_tag 承接链消耗（T3）；ID 文法/tags 登记/consume_tag 引用（content linter）。

- **目标规则库 + 出手执行器（C3 落地）**：出手规则系统的核心（COMBAT_DESIGN §2）。三个运行时类（非内容契约、无 JSON schema/golden drift 门，只 fail-loud 结构校验；纯静态/纯数据，不依赖 Node/场景树）+ 一份固定词库 registry：
  - **目标规则库（12 个，闭集）**：机器可读权威 `godot/labs/combat_lab/data/registries/target_rule_registry.json`（对标 tag_registry.json；`rules[].id/target_kind/multi`）。`TargetRules.RULE_IDS` / `TARGET_KINDS` 与之由 test_target_rules.gd drift 门锁死。12 rule：`nearest_enemy` · `lowest_hp_enemy` · `highest_threat_enemy` · `priority_crossbow` · `priority_controller` · `enemy_leader` · `densest_cell_enemy` · `blocker_enemy` · `self` · `lowest_hp_ally` · `all_adjacent_enemies` · `enemy_with_status`。**目标规则库 / 出手条件库(C9a 落地，ConditionRules，见下) / combat tag 词库 / element 词库四者永久分离**（见「词库分离」），扩充红线：不加万能规则。
  - **属性/元素词库（element，闭集，S2 加）**：机器可读权威 `godot/labs/combat_lab/data/registries/element_registry.json`（对标 target_rule/archetype registry 惯例，`rules[].id/doc`）。6 个 token 直接复用 combat tag 域已登记的元素类词（`neutral`/`cold`/`yang`/`poison`/`blood`/`thunder`）——但作为独立闭集词库维护，不与 tag 词库合并。消费方：`SkillDef.element` 经 content linter R5 校验（`skill_def.schema.json` 的 `lint.registry_fields`）。`StatusDef.resists` 的键（element）目前**不受 R5 覆盖**（见「已知问题」）。
  - **reach 模型（C3 定案，可由 C6 复议）**：`skill.range` 落为**可达 zone-hop 半径**——range 0 = 仅自身；range≥1 = zone-hop 0..range 可达（同 zone=0 跳、接触 zone=1 跳）。zone 内 cell 距离**不受 range 门控**（走位闭合归后续），仅作 nearest/密集格的 tie-break 与几何。schema 的 `range` doc 已同步修订。
  - **BattleView**（`battle_view.gd`）：只读战斗快照 + 锁区拓扑几何，执行器与目标规则的唯一输入面。`create(snapshot, map: TacticalMapSpec)`：snapshot = `{actor_id, units[]}`，unit = `{id, side(player/enemy), zone(∈map), cell[x,y], hp, hp_max, qi, statuses[], roles[], cooldowns{skill:剩余}, charges_spent{}, threat_from{}}`。提供单位查询 + zone 几何（`zone_hops`(接触边 BFS)、`enemy_contact_count`/`is_surrounded`(邻接≥2 敌方接触边=被围，锚定 test_tactical_map_spec 定义)、`zones_on_shortest_path`)。**几何求值本体在此层，不进 TacticalMapSpec**（后者纯数据 + loader）。surrounded 是拓扑属性（取决于所在 zone owner 邻接，与在场单位数无关）。
  - **TargetRules**（`target_rules.gd`）：`select(view, actor_id, rule_id, skill) -> Array[String]`（目标 id，空=无合法目标 → 该槽 skip；未知 rule_id fail-loud）。全确定性 tie-break（主键→zone-hop→cell Chebyshev→id，**无 RNG**→天然满足扫荡等价性）。`enemy_with_status` 是 T3 承接链钩子：欲匹配状态取自 `skill.consume_status`（T3 占位，T1 内容恒 null → 惰性无目标）。角色 token（crossbow/controller/leader）= unit.roles，由 sim 从 CharacterState 映射（非 skill tag，不进 tag_registry）。
  - **出手条件库 ConditionRules（`condition_rules.gd`，C9a 落地）**：T2 gambit-lite 条件门的运行时门 + 结构权威（纯静态、不依赖 Node、不消费 RNG，天然满足扫荡等价性）。机器可读词库权威 `data/registries/condition_registry.json`（`rules[].id`）；`ConditionRules.CONDITION_KINDS`/`CONDITION_KEYS` 与之 + loadout schema 的 `condition.keys` 由 test_condition_rules.gd drift 门锁死。双职：① **结构（loader 侧）** `normalize_condition(raw)`→canonical `{kind,<param>}` 或 null（fail-loud；未知键/坏 kind/参数与 kind 不匹配 → push_error），LoadoutDef 委托之；② **运行时（执行器侧）** `evaluate(view, condition, targets)→bool`（在槽内目标选定后调用）。**C9a 只落地首个 kind `target_has_status`**（承接链入口/引爆门）：语义 = 该槽目标规则选出的目标中**至少一个**带指定 `status.*` → 放行（**对已选目标集的布尔门，不重选/不过滤目标**——选择/过滤归目标规则库，三库分离）。单目标规则=该目标带；多目标规则=选出目标任一带。**AoE 溅射对本门不可见**（溅射集 decide 后才 sim 侧展开，条件门只见目标规则选出的目标/锚点，不见溅射）。与目标规则 `enemy_with_status` 的区别：后者 **who**（选带状态的敌），本条件 **whether**（对已选目标是否放行）。`describe(condition)`→人读描述（如 `target_has_status(status.poison)`），供 rule_fire「为什么没放」。余 11 条白名单条件留后续 stride。**四库永久分离**（目标规则/出手条件/tag/element），扩充红线：不加万能条件；第二条件槽（AND/OR）归 T3（冻结待议），本类恒每槽 ≤1 条件。
  - **ActionExecutor**（`action_executor.gd`）：`decide(view, loadout: LoadoutDef, skill_defs: {id:SkillDef}, immobilize_statuses := []) -> Decision`。**决策顺位契约（一行硬契约，combat_lab/CLAUDE.md，配结构断言）**：`stance 隐藏行 > 槽 1→4 扫描 > stance 兜底行 > 普攻/移动`——任何特殊情况不许绕过。一行放行判据：招存在 ∧ 充能未耗尽 ∧ CD 就绪 ∧ 内力够 ∧ 目标规则选出≥1 合法目标 ∧ **[T2 条件门真]**。**[T2 条件门]（C9a）**：条件是「本槽是否释放」的布尔门（出手条件库 ConditionRules，每槽 ≤1）；`target_has_status` 引用**已选目标**，故求值置于目标选择之后（放行判据是合取，求值顺序不改布尔结果）；不满足 → 该槽 skip（`condition_false`），决策顺位继续扫下一行——**条件门只判槽内是否释放，不新造穿越 stance/槽序的特殊路径**。T1 内容 conditions 恒空 → 条件循环零迭代 → 既有行为逐位不变（`--matrix` identity，C9a 实证与 fix8 基线 bit-identical）。`immobilize_statuses`（C6，可选，默认空=门惰性）= immobilize 域状态 id 集合（**ST3 收编**：来源 = 各 `StatusDef.immobilize` 派生，过渡 registry 已删，装配器 `_derive_immobilize` 注入——见下 immobilize 域段）——actor 带其中任一状态 → breakout 撤离行被封（捕网禁轻功，见下）。`Decision` = `{actor_id, source(stance_hidden/slot/stance_fallback/basic_attack/move/idle), row_id(如 slot_0/basic_attack/breakout_flee), slot_index, skill_id, target_rule, target_ids[], rule_fire[]}`——**每个 Action 标注来源槽位/规则行 id**（结构不变量②）。`rule_fire` = 每扫描行一条 `{row_id, slot_index, skill_id, target_rule, outcome(fired/skipped), reason, detail}`，reason ∈ selected/cooldown/insufficient_qi/no_legal_target/no_charges/unknown_skill/condition_false(**C9a 起活跃**：T2 条件门不满足，如 target_has_status 目标无该状态)/no_escape_route(C5 breakout 撤离行 skip)/immobilized(C6 捕网禁轻功)/stance_suppressed(T2·stance 完整版预留)——服务「这招为什么没放」战报归因（BattleReport 消费；rule_fire 从 T1 就留，条件门 skip 的「为什么没放」经 `detail` 带可读条件描述）。**行 kind**：普通招行 `skill`；stance 行可为非招行 `flee`（向 exit 撤离 = move 决策）/ `basic_strike`（定向普攻，如破阻）。**stance：kill 基线无修饰（`_stance_hidden_rows`/`_stance_fallback_rows` 返回 []）；breakout（C5，C6 补捕网禁轻功门）见下**。执行器不消费 RNG（命中/效果掷骰归 BattleSim 结算层 C7）。
- **被动心法执行 + 内力（C4 落地）**：反应侧运行时（纯静态/纯数据，不依赖 Node/场景树，**不消费 RNG**；无 golden 门，只 fail-loud 结构校验）：
  - **PassiveResolver**（`passive_resolver.gd`）：`react(view, loadout, mindlaw_defs, event) -> Reaction`——ActionExecutor 的反应侧对应物（执行器答「该出什么招」，本类答「被动该不该发动」）。放行判据（短路记单条 `passive_fire` trace）：**装了被动 ∧ 心法存在 ∧ 心法 trigger == 事件 trigger ∧ [触发条件真] ∧ 反应预算未耗尽**。门控顺序 = trigger 匹配 → 条件 → 预算（条件不满足者不算「本可发动但无预算」）。触发条件：`on_hp_below`→`hp*10000 < param*hp_max`（整数）；`on_status_gained`→事件 status == trigger_param；其余 5 匹配即真。`Reaction` = `{actor_id, mindlaw_id, trigger, event_trigger, fired, reason, effects[], passive_fire{}}`，reason ∈ selected/no_passive/unknown_mindlaw/trigger_mismatch/condition_false/no_charges——服务战报「被动为何没发动」归因。**效果不在此施加**（伤害/护盾/status 与 effect.chance 掷骰归 C7），本类只返回效果清单（深拷贝隔离）；**不自增 charges_spent**（预算落账由 C7 在真正施加时做，与执行器只读 charges_spent 同构）。事件由 C7 结算层在推演中产出（受击 emit on_hit_taken……）。
  - **QiModel**（`qi_model.gd`）：内力三件事之二三——`regen(current, qi_max, regen_per_turn)`（每回合回复，clamp 到 [0,qi_max]）· `can_pay` · `spend`（扣费 clamp 到 0）。纯静态整数原语；qi_cost 检查已在 ActionExecutor（C3）。per-unit qi_max/regen 的**来源映射**（CharacterState.inner → 运行时）归 C7 装配器，本类不做。
- **stance kill/breakout 两档 + 脱离值（C5 落地）**：COMBAT_DESIGN §3 的 stance 修饰在执行器的 drop-in（kill 仍是基线，无修饰）：
  - **breakout stance rows（ActionExecutor，C5）**：`_stance_hidden_rows("breakout", …)` 产隐藏行（置顶，短路取第一放行）：① **挣脱行**（`row_id=breakout_cleanse`）——扫槽找第一个「有 `remove_status` 效果、其 `status` 命中 actor 当前身上状态」的招 → 促其置顶（捕网 net 是典型触发；内容驱动，**不硬编码 net status id**；T1 无 status 内容故 seed 不触发，合成内容单测覆盖）；② **撤离行**（`row_id=breakout_flee`，kind=flee）——放行判据 `有 exit ∧ exit 可达（zone-hop≥0）∧ 未被 PIN_THRESHOLD(=3) 敌方单位邻接`，放行 = move 决策（skill/target 空，实际位移 + 轻功优先由 C7 结算）；skip 记 `no_escape_route`（detail 区分无 exit / 不可达 / 被 N 人邻接）。①在②之上：被网时轻功被封（捕网禁轻功属 C6），须先挣脱再跑。`_stance_fallback_rows("breakout", …)` 产 **破阻行**（`row_id=breakout_blocker`，kind=basic_strike）——近战范围（zone-hop≤1）有挡路者（位于 actor→exit 最短路 zone 上的敌）则定向普攻之（COMBAT_DESIGN §3「攻击目标强制挡路者」），置于槽扫描之后、通用普攻（近敌）之前。**决策顺位结构断言**（test_action_executor）：flee(隐藏)先于槽短路；breakout_blocker(兜底)在全槽 skip 之后放行——落地一行契约的 stance_hidden > slot > stance_fallback。**捕网禁轻功的位移封锁（C6 落地）**：`_eval_flee` 首查「actor 是否带 immobilize 域状态」（`decide` 的 `immobilize_statuses`）→ 带则撤离行 skip `immobilized`，收口 C5『被网但无挣脱招仍可 flee』的边（cleanse 行在其上，能解则先解；否则本门拦下、降级到槽/破阻）。哪些 status 算 immobilize = combat-local `immobilize_status_registry`（见下 C6），不硬编码进执行器。
  - **EscapeModel**（`escape_model.gd`）：脱离值（escape value）整数原语（QiModel 的对应物）——`accrue(current, gain, threshold)`（在 exit 累积，clamp [0,threshold]）· `reset()`（锁链手拉回清零）· `is_escaped(current, threshold)`（进度≥阈值 = 逃脱胜利）。`DEFAULT_ESCAPE_THRESHOLD=3`（首轮定标，C8 参数扫描调 escape 率）。纯静态整数、fail-loud（gain 非负 / threshold≥1）。**每回合驱动**（在 exit → accrue、被拉回 → reset、判 `result=escape`）+ **阈值来源映射**（拓扑/objective → threshold）归 C7 结算层，本类不做（执行器只**产出**撤离决策不累积，与 ActionExecutor 只产 Decision 不结算同构）。
  - **BattleView.adjacent_enemy_count(uid)（C5 加）**：uid 近战可及（zone-hop≤1）的对侧存活单位数 = breakout pin 度量（COMBAT_DESIGN §3「未被 N 人邻接」）。与 `enemy_contact_count`（数 zone 邻接边，拓扑不变量）区分：本查询数**在场敌方单位**（随歼灭而降 → escape 随敌减而开）。T1 provisional：邻接 = zone-hop≤1（cell 级邻接待走位闭合，C6 复议——C6 沿用 hop≤1 近似，见 STATUS）。
- **群殴修正 + 捕网禁轻功（C6 落地）**：COMBAT_DESIGN §1「群殴压迫感」数值化。运行时原语（纯静态整数、不依赖 Node、不消费 RNG；无 golden 门，战斗层用结构不变量 + 统计断言，SPEC §机制验收）：
  - **MobModifiers**（`mob_modifiers.gd`）：群殴修正的**整数万分比原语**（QiModel/EscapeModel 的对应物——只**算出** bp 修正，**不施加**；施加=C7 结算层命中/伤害掷骰，「数值修正落结算层」）。几何**复用 BattleView**（is_surrounded / adjacent_enemy_count，不新增几何）。四函数：① `surround_evasion_penalty(view, defender)`——defender 所在 zone 被围（is_surrounded，≥2 敌方接触边）→ `SURROUND_EVASION_PENALTY_BP`（默认 2000），否则 0（断言 6「surrounded 受击更高」载体；拓扑属性，独立于在场敌数）；② `pincer_damage_bonus(view, attacker, defender)`——attacker 异侧 ∧ 近战邻接 defender（hop≤1）∧ defender 被 ≥`PINCER_MIN_ATTACKERS`(=2) 攻击方单位邻接 → `PINCER_DAMAGE_BONUS_BP`（默认 5000=逸剑背击 +50% 锚点），否则 0（夹击=「对向两边同时受击」的 zone 近似）；③ `suppression_accuracy_penalty(view, uid)`——被 N 敌邻接 → `min((N-1)*SUPPRESSION_PER_EXTRA_PINNER_BP, SUPPRESSION_MAX_BP)`（默认每档 1000、封顶 3000；0~1 敌=0，压制/行动经济）；④ `reinforce_slots_open(onfield, cap)`=`max(cap-onfield,0)`（增援在场闸门，cap=`enemy_max_onfield`；**只做上限算术**，波次表/谁进场/reinforce_zones 落点由 EncounterSetup + C7 驱动）。所有 `*_BP` 默认值 = **首轮定标**（C8 参数扫描调群殴断言的旋钮），fail-loud 返回 0/夹取。
  - **immobilize 域（ST3 收编 → StatusDef.immobilize 唯一权威）**：声明「哪些 status 属 immobilize 域（禁轻功）」的权威 = 各 `StatusDef.immobilize` 布尔字段（seed `status.net`）。**C6 的过渡 `data/registries/immobilize_status_registry.json` 已于 ST3 删除**（拒绝同物两权威，§8.5 拍板）。装配器 `BattleAssembler.load_libs` 从已加载 StatusDefs 派生集合（`_derive_immobilize`，**按 id 排序保确定性**——DirAccess 遍历序不跨平台稳定，而消费方取首个命中即报），注入 `ActionExecutor.decide(..., immobilize_statuses)` 的撤离门——**`decide` 注入 API 不变**（仍收 id 数组，只换来源）。**为何仍 combat-local 派生而非 core status-tag 域**：core StatusEffect 尚无 tags 字段、combat_lab session 不改 core——status 内容成型后可迁移为 core status-tag 域。
- **BattleSim 结算引擎 + 装配器（C7b 落地）**：把 EncounterSetup 推演成 BattleReport 的核心入口（见「核心入口」），缝合 C1–C6 全链。运行时类（纯静态、不依赖 Node/场景树；战斗层无 golden 门，用不变量 + 统计断言）：
  - **BattleAssembler**（`battle_assembler.gd`）：resolve 的输入准备层。`load_libs()`→`{skills:{id:SkillDef}, loadouts:{character_id:LoadoutDef}, mindlaws:{id:MindlawDef}, statuses:{status_id:StatusDef}（ST2 起）, immobilize:[status_id]（ST3 起从 StatusDef.immobilize 派生、排序）}`（读 `data/` 目录）· `load_arena(topology_id)`→按 id 命中 arena 的 `TacticalMapSpec`（未命中 null）· `assemble(setup, arena)`→`{state, order}`（初始 canonical 战斗状态 + 单位遍历序）。**映射**：character.stats.hp→hp/hp_max、inner→qi/qi_max、attack/defense/speed/evasion 复制、roles/qi_regen/escape_threshold/cell/wave 落位、`character.statuses→成员 id 数组 statuses + 平行标量子 dict status_durations/status_stacks`（ST2；起手实例的 duration/stacks 落位，缺省 = StatusEffect 默认 永久 -1 / 1 层）、wave==0→onfield。**跨文件引用校验**（setup loader 未做，装配器持 arena 交叉验）：unit.zone∈arena.zones、增援 zone∈arena.reinforce_zones → 不符 fail-loud null。运行时 unit 状态形键序权威 `UNIT_STATE_KEYS`。**ST2 状态实例的运行时编码（契约决定）**：`statuses:[status_id]`（成员权威——Reducer 的 `remove` 按值删，到期可真删）+ **两个按 status_id 键的平行标量子 dict** `status_durations{status_id:int}`（-1 永久 / >0 活跃 / 0 墓碑=非成员）、`status_stacks{status_id:int}`（层数）。**为何非 `[{id,stacks,duration}]` 数组**：`WorldDelta.value` 只收标量（int/string/bool）、Reducer 无 dict 键删除 op——数组套 dict 既建不出也改不动；设计 §3「S4 形」是逻辑速记，物理编码经 reducer 只能落标量叶（同 cooldowns/threat_from 惯例，STATUS「含点 id 段经 WorldDelta 包裹」即指此）。不变量：`id ∈ statuses ⇔ status_durations[id] != 0`。**state 形状变更 → StateHash 复冻**（新增两键，单位 dict 指纹变；战斗层无 golden，不变量①同 seed 逐位一致由 test_battle_sim 复验）。
  - **BattleSim**（`battle_sim.gd`）：`resolve`/`resolve_with`（签名见上）。结算链（每动作）= `ActionExecutor.decide`（C3）→命中掷骰（`BASE_HIT_BP` + skill.accuracy_mod − 受击方闪避×`EVASION_TO_BP` + `MobModifiers.surround_evasion_penalty`（被围易中）− `MobModifiers.suppression_accuracy_penalty`，夹取 `[HIT_FLOOR_BP, HIT_CEIL_BP]`，C6）→伤害掷骰（power+attack−mitig（内伤防御 `/INTERNAL_DEFENSE_DIV`）× variance[`DAMAGE_VAR_MIN_BP`,`DAMAGE_VAR_MAX_BP`] × `DAMAGE_SCALE_BP`/万分（全局伤害系数，C8 第一轮定 2000）×(1+`MobModifiers.pincer_damage_bonus`/万分)，`MIN_DAMAGE` 兜底，C6）→护盾吸收→扣血/威胁累积→`PassiveResolver.react`（受击 emit on_hit_taken、击杀 on_kill、血低 on_hp_below、状态 on_status_gained；C4 反应预算 `charges_spent` 落账 + 效果施加在此）→招式效果 chance 掷骰（apply/remove_status、shield，C1 effect 结构）。回合级：`QiModel.regen` + 冷却递减 + **状态 tick（ST2）**（C4/C3）· 增援 `MobModifiers.reinforce_slots_open` + wave 序放行（C6/C7a）· breakout 撤离 `EscapeModel.accrue`（C5）达阈值判 escape。**行动顺序** = onfield 存活单位按 (**有效**speed 降序, **同速出手权规则** `BattleSim.ACT_ORDER_TIE_RULE`, id 升序)（COMBAT_DESIGN §2 静态可控量；ST2 起有效 speed 叠 status.stat_mods → 减速真的改序）。**同速出手权（V1 起是一条被声明的规则，此前只是 `id 升序` 的副产品）**：`ACT_ORDER_TIE_RULE = &"strictly_faster_wins_initiative"` —— **速度买的是「严格更快」，同速不算快**，故同速时**敌方先出手**，玩家必须严格快过场上最快的敌人才买得到先手。判据是 `ACT_ORDER_SIDE_RANK`（`{"enemy":0,"player":1}`，未知 side 落 `ACT_ORDER_SIDE_RANK_UNKNOWN=2`）经公开静态函数 `act_order_side_rank(state, uid) -> int` 求值，**读 side（玩家可见量），不读 unit id 的拼写**；`id 升序` 降级为**同侧同速**的最后一级确定性兜底。**为什么必须声明**：旧写法把并列直接落到 `a < b`，于是先手绑在内容 ID 的拼写上（`bandit_*` < `"player"` < `thug_*` → 同一条并列在两份遭遇里给出相反的先手），同红线②「顺序绑内容 ID 则改名即改伤害」，且 unit id 不是 COMBAT_DESIGN §2 要求的「玩家可见量」。**行为口径**：`data/encounters/` 全部 42 份 fixture 里可达的跨侧同速并列共 **5 处**（`escort_chain_grab`/`_control` cripple 14→12 · `curve_1v6_burst`/`_sustain` 与 `encircle_1v6` cripple 15→13），并列敌方 id 恰全部排在 `"player"` 之前 → 旧规则一律落「敌先」，故 V1 **逐位零行为变化**（`--matrix --seed 1 --runs 120` 前后 JSON 除时间戳外 0 处差异）。⚠️ **T-1 订正：V1 原记「6 处」，第 6 处（`six_doors_pursuit` 的 chill 18→14）按构造不可达。** `status.chill` 的 `stack_rule` 是 `refresh_duration`（**只刷时长、永不加层**，`BattleSim._apply_status_instance` 是权威），而唯一施加方 `skill.palm.hantan_zhang` 的 effect 写 `stacks: 1` → chill 的可达层数恒为 1 → netter 有效速度恒为 18−2=**16**，到不了 14。实测复核：`six_doors_pursuit` 800 场（seed 1..400 / 1001..1400）chill 共施加 **413 次，全部 `stacks=1`**（0 次 ≥2；这不是统计结论而是构造结论，实测只作旁证）。V1 记的「第 6 格在 seed 1 × 120 场未命中」不是采样运气，是**结构上不可能命中**。这 5 处现由 `test_encounter_setup.INITIATIVE_FLIP_LEDGER` 逐位钉住（见下「跨侧出手权翻转登记表」）。**确定性**：三级键的最后一级 uid 唯一 → 比较器是严格全序，结果与 `sort_custom` 是否稳定无关、不消费 RNG。**反向（改成玩家同速先手）= 内容平衡决策，不是排序细节**：实测会一次性退掉 **cripple**（**不是** cripple/chill/frostbite 三条——T-1 订正，见上）在上述 5 格里的全部减速效力、改判这 5 格的读数，且**不消除 speed 那道台阶**——只把它从 `−2` 平移到 `−3`（幅度逐位不变，留档 `reports/v1_the_tie_break_nobody_designed.md`）。

### 跨侧出手权翻转登记表（T-1，`data/**` 的一条具名内容事实）

**语义**：`_act_order` 用 `_eff_stat(speed)` 排序 + `ACT_ORDER_TIE_RULE` 判同速 → 一条 speed 修正只要把某单位从「严格快过对侧最快者」压到「不快于」，就把**出手权整段**交出去；没压过这条线，它**一个字都不做**。因为 **speed 在整个 `battle_sim.gd` 只有 `_act_order` 一个消费者**（`"speed"` 作属性键读只出现在该函数内、恰 2 处，由 `test_speed_is_a_pure_ordinal_single_consumer` 钉住）。**故 speed 修正不是连续旋钮，是开关**——这也是 v1 内容定标里唯一一个「一位数值 0 或全有」的量。

**清单（全仓 5 条，`test_encounter_setup.INITIATIVE_FLIP_LEDGER` 逐位钉）**：

| fixture | 被压者 | status（施加招） | raw → 有效 | 对侧最快 | 关系 |
|---|---|---|---:|---:|:--:|
| `curve_1v6_burst` | player | `status.cripple`（`skill.grapple.qinna`） | 15 → 13 | 13 | `==` |
| `curve_1v6_sustain` | player | 同上 | 15 → 13 | 13 | `==` |
| `encircle_1v6` | player | 同上 | 15 → 13 | 13 | `==` |
| `escort_chain_grab` | player | 同上 | 14 → 12 | 12 | `==` |
| `escort_chain_grab_control` | player | 同上 | 14 → 12 | 12 | `==` |

**这张表的地位（读之前必须先读这一句）**：**它登记既成事实，不追认设计。** 三条 git 纪年（T-1 核）：fixture 余量 2 写于 `25a5477`（2026-07-05，当时仓里一条 status 内容都没有）；`cripple` 的 `−2` 写于 `a82a9b3`（2026-07-11），设计理由是 `STATUS_EFFECTS_DESIGN` §8.1「属性是小整数、bp 乘性被取整吃掉、定值可读」，**全文没提先手/行动序**；两者直到 `13a83bd`（2026-07-12）写下 `qinna` 并挂进 `bailian_controller` 才接上，而**那个提交在 `data/` 下没有改动任何一个 speed 数**。三个提交各写各的，谁也没有声明这个接点。**故本表不主张这 5 条「应该」存在，`relation` 那一列全是 `==` 是记录不是要求**（实测：`cripple` 改 `−3` 使关系变 `<` 后，`escort_chain_grab` 两个 seed 窗口各 400 场终局 hp **逐位恒等**——`==` 不承担任何语义，`≤` 才是判据）。**本表只主张：这 5 条的增减必须是有人按下的，不能是漂移出来的。**

**作用域基底**（第七轮评审 §② 点名的「场景基底未声明」）：本表只由 `data/statuses/` 里**仅有的三条含 `speed` 的 StatusDef** 驱动（`chill` / `cripple` / `frostbite`，全 `−2`，由 `SPEED_STATUS_CATALOG` 钉住集合与各自可达层数）；口径取双方 **raw** speed（不叠对侧自身状态、**不含装备**——世界屏经 `build_assembler` 的跨槽 `stat_mods` 累加可另行改变玩家有效 speed，那条通路在 `loot_lab`，本表覆盖不到，见 `reports/t1_the_switch_that_three_commits_built.md` §五）。**本表不判 AI 会不会真那样打、chance 会不会命中**——那是 `--sim` 的事（实测施加率 27.25%–98.00%/场，n=400×2 窗口）。**增援放行次序（U1 起是一条被声明的规则，此前同波那一级键只以循环下标 `i` 的形式存在）**：`REINFORCE_ORDER_RULE = &"wave_first_then_author_declared_order"` —— **波次升序是主键（小波先到），同波内按 `REINFORCE_WITHIN_WAVE_KEY = &"setup_units_declaration_index"`**（= 作者在 setup `units[]` 里的声明序位）经公开静态函数 `reinforce_release_rank(ctx, uid) -> int` 求值（不在 `ctx["order"]` 里 → `REINFORCE_RANK_UNKNOWN = 1<<30` 排最后，fail-soft；按构造不可达）。**为什么必须声明**：CONTRACT §EncounterSetup 设计定案① 只写了「按序放行」而那指的是波次序，**同波内谁先进场从未被声明**，却是可观测的（腾出 1 个空位时它单独决定谁入场）；一个没被声明的键会两种方式静默漂移——① 被「顺手」改成 uid 升序 = 把入场序绑回内容 ID 的拼写（同红线②、同 `ACT_ORDER_TIE_RULE` 修掉的形状）；② 有人重排 `units[]` = 内容编排决策悄悄发生。判据取「作者声明序」而非 uid 拼写的理由同 COMBAT_DESIGN §2：`units[]` 的排列是作者写下的静态可见量，unit id 的相对拼写不是。**行为口径**：U1 **逐位零行为变化**——`reinforce_release_rank` 返回的正是旧写法那个枚举下标（`ctx["order"]` 内 uid 唯一 → `find` 与下标同值），两级键一位没动（`--matrix --seed 1 --runs 120` 前后 JSON 除时间戳外 0 处差异，留档 `reports/u1_two_orders_nobody_wrote_down.md`）。**确定性**：同波那一级键在 pending 上互不相同 → 比较器是严格全序，结果与 `sort_custom` 是否稳定无关、不消费 RNG。**状态运行时（ST2+ST3 落地）**：① **_eff_stat**（ST2）——读 attack/defense/speed/evasion 时叠活跃 status 的 `stat_mods`（定值加性，`stack_scaling==linear` 则 ×stacks，夹取非负），命中/伤害掷骰与行动序均走此（qi/shield/escape 等资源仍读 raw）；② **apply_status**（`_apply_status_instance`，ST2）——新附着 append 成员 id + set duration/stacks（初始 stacks 夹 max_stacks）+ 发 `status_applied` + 触发 `on_status_gained`（仅新附着）；已在身按 `StatusDef.stack_rule` 合并（refresh_duration 刷时长/add_stacks 加层夹 max/both 两者），缺 StatusDef fail-loud 降级；③ **回合起始 tick**（`_turn_start`→`_tick_statuses`，精确顺序 = 每单位按 order 序 内力回复→冷却递减→状态 tick，同一 Reducer 批次）——逐成员先 **dot 结算（ST3）** 后 **duration−−（ST2）**：dot（`dot.amount`>0）**定值扣血**（`stack_scaling==linear` 则 ×stacks），**免 RNG、不减防御**（§8「dot=定值整数」——不减防御即天生「绕高防」，vision 毒掌拖 tanky 群；`damage_type` 仅记入 `status_dot` 事件供未来差异化，ST3 两型同为定值），**结算在移除前**故 duration N 恰 dot N 次（含到期回合）；随后 duration−−（永久 -1 不减、归 0 到期 `remove` 成员 + 墓碑清零子 dict），发 `status_dot`/`status_tick`/`status_expired`。**dot 可致 hp≤0**：死亡由 `_check_terminal`（**ST3 起亦在 `_turn_start` 后调用一次**，故回合起始 dot 致死即时判胜负、不待行动）/ `_is_active` 认，无明确凶手 → 不发 death/on_kill（T1）。④ **眩晕门（ST3）**（`_take_turn` 决策前 `_is_stunned`）——actor 身上有活跃 `action_gate==skip` status → 跳决策/行动、emit `stunned`（**仍计 tick**：tick 已于回合起始先行，门只跳本次行动）。**注意**：duration−− 于回合起始先行，故 stun 须 duration≥2 才在 tick 后仍是成员而拦得住本回合（duration 1 回合起始即到期移除、赶不上本行动）——连控时长定标归 ST4 内容/调参。**战斗公式常量 = 首轮定标（C8 旋钮），provisional**（命中/伤害曲线、内伤减免、脱离增量、`MAX_ROUNDS` 细化归后续）。**T1 脱离语义**：每成功撤离累积、达阈值即 escape；**不做受击清零**（「锁链拉回=清进度」是特定 status 机制，归后续）。RNG 只走 `battle` 流。**S1 暴击接线**：`_damage_snapshot` 的 `crit_chance_bp`/`crit_mult_delta_bp` 不再是 S0 的恒 0 占位，改由静态函数 `_eff_attacker_field(state, ctx, attacker, skill, field)`（**S2 更名自 `_eff_crit_field`**——见下）求值——`skill.<field>`（本招固有，`skill==null` 普攻则中性 0）+ Σ 攻击方身上活跃 status 的 `<field>`（build 授予，`stack_scaling==linear` 则 ×stacks，同 `_eff_stat` 叠层范式）；`crit_chance_bp` Σ 后 `clampi(0,BP_MAX)`（DP2 §10.3），`crit_mult_delta_bp` 不预 clamp（`DamagePipeline.fold_factor_bp` 在暴击时才把 `CRIT_BASE_MULT_BP+Σdelta` clamp 到 `[10000,100000]`）。**只读 attacker 侧**（crit 是攻击方的概率/倍率，与 armor_pen_flat 同属「攻击侧」字段）。命中判定为暴击（`res["crit"]`）则紧随 S9 落账 `_fire_unit_passive(state, ctx, attacker, {"trigger": "on_crit_dealt"})`——`on_crit_dealt` 触发器自 C4 落地以来首次真正 emit。`damage` 事件新增 `"crit": bool` 字段（可解释层，不入 canonical state / 不入等价投影，同 hp_loss/overkill/damage_breakdown 的处理）。DamagePipeline 本体（`crit_from`/`needs_crit_roll`/`fold_factor_bp` GROUP_CRIT）S0 即已就位，S1 零改动。**S2 穿甲/抗性接线**：`_eff_crit_field` **更名为 `_eff_attacker_field`**（函数本就是对 `field: String` 泛化的攻击方双载体求和器，S2 起同时服务 `armor_pen_flat`，继续叫「crit」字段会误导读者）；`_damage_snapshot` 的 `armor_pen_flat` 占位换成 `_eff_attacker_field(state, ctx, attacker, skill, "armor_pen_flat")`，`resist_bp` 占位换成新静态函数 `_eff_resist_field(state, ctx, defender, element)`（镜像 `_eff_stat` 的防御方状态遍历结构，但无基础值起点、不做非负夹取——resist 是有符号 delta，夹取交给 `DamagePipeline.fold_factor_bp` 的 `[0,30000]` group clamp）——`element` 取 `skill.element`（普攻 `skill==null` 则中性 `"neutral"`，同 `dmg_type` 的 `"physical"` 硬编码惯例）。两值均不预 clamp（`armor_pen_flat` 求和项本身非负、`resist_bp` 的 clamp 已在 DamagePipeline 内完成）。**DamagePipeline 本体（`GROUP_RESIST` 因子公式、穿甲「先减后除」mitig 公式）S0 即已就位，S2 零改动**——与 S1 对暴击字段的处理完全同构。**S3 回流接线**：`_damage_snapshot` 新增 `lifesteal_bp`/`qi_steal_bp`（`_eff_attacker_field` 求和，同 armor_pen_flat 双载体范式）+ `qi_before`（`_ustat(state, defender, "qi")`，S3 起才被 `DamagePipeline.resolve` 读取，之前恒 0 占位无消费者）。`DamagePipeline.resolve` 在 S9 hp_loss 之后新算 `lifesteal = mul_bp_floor(hp_loss, Σlifesteal_bp)`（基数 = hp_loss，§12 实伤口径）与 `qi_transfer = mul_bp_floor(min(qi_before, hp_loss), Σqi_steal_bp)`（**S3 子决策**：`qi_loss = min(qi_before, drain)` 的 `drain` 复用 `hp_loss` 同一基数，设计文档未独立定义 drain 来源；`qi_transfer` 同时是 attacker 的实得量与 defender 的实损量——**对称转移**，非「defender 全额流失、attacker 只拿一部分」的有损模型，故 `qi_steal_bp=0` 时天然零转移、无需额外门控，同 lifesteal 的 identity-by-construction 纪律）。`BattleSim._resolve_hit` 的 S10 块把两个原始量**落账+夹取**（同 S9 absorbed/post_shield 的「pipeline 算数、BattleSim 落账」分工）：attacker `hp += min(lifesteal, hp_max−hp)`、attacker `qi += min(qi_transfer, qi_max−qi)`、defender `qi −= qi_transfer`（`qi_transfer ≤ qi_before` 由 pipeline 保证，defender qi 恒非负、无需额外 clamp）。`damage` 事件新增 `"lifesteal"`/`"qi_transfer"` 字段（原始量，可解释层，不入投影）。
- **S4b 控制韧性门（正式契约，取代 S4a 实验性钩子，DP2 §9-5/§16⑫）**：`StatusDef.control_toughness` 定案**韧性条**形态（S4a boss probe 200-seed×4 条件数据支持——连续递减压制力最强但无预热期、免疫窗本参数下压不住 spam，韧性条兼具预热期与合理稳态压制力，用户拍板选定）。接线点在 `_apply_status_instance`：对硬控 status（`action_gate=="skip"` 或 `immobilize`）生效前，先查 target 身上是否有激活状态（`_find_control_toughness_status`，`threshold>0`）——有则每次施加**尝试**（无论最终放行与否）令该状态自身的 `status_stacks[toughness_sid]`（**复用现有运行时槽位，非新增 unit state 键——零 canonical state 形状改动**）`+gain_per_attempt`；`>= threshold` 则放行满时长（不削减 duration，纯二元门）并清零，否则整段拦下（不进 `statuses`，改发 `status_resisted` 事件，带 `toughness`/`meter`/`threshold` 字段）。衰减在 `_tick_statuses`（回合起始，dot 之后、duration 之前）：激活状态每回合 `status_stacks[sid] -= decay_per_turn`（floor 0），与硬控是否被尝试无关。**无激活 control_toughness 状态时零行为改变**（`_find_control_toughness_status` 恒返回空串，现所有既有内容/测试路径不受影响）。**S4a 遗留清理**：`ctx["control_resilience"]`/`libs["control_resilience"]` 钩子与 `prototype/cbt_control_resilience.gd`（三探针策略）/`prototype/control_resilience_probe.gd`（探针 harness）已随本 session 删除，`Diminishing`/`ImmunityWindow` 两个未被采纳的形态**不保留代码**（决策已用真实数据做出，无需继续维护对照实现）；探针数据留档 `reports/s4a_control_resilience_probe.md` 供历史参考。
- **S4b 承伤/反弹/免疫/flat 减免接线**：`_damage_snapshot` 新增 `damage_taken_delta_bp`/`flat_reduction`/`immune`/`reflect_bp`（均单载体，防御方字段）——新静态函数 `_eff_unit_field(state, ctx, uid, field)`（任意 uid 的单载体 int 字段求和，同 `_eff_resist_field` 叠层范式但泛化到任意角色）与 `_eff_unit_bool(state, ctx, uid, field)`（跨状态 OR，`immune` 专用）；`_damage_snapshot` 以 defender 身份调用求 S3 快照，S11 反弹结算时另以 attacker 身份调用（读实时值，非冻结快照——见下）。`DamagePipeline.resolve` 内部：S5 raw 新减 `flat_reduction`（mitig 之后、floor 之前）；S9 新读 `snap["immune"]`，为真时 `pre_shield` 直接归零（absorbed/post_shield/hp_loss/overkill/S10 回流/S11 反弹全部级联归零，无需逐项特判），返回值新增 `"immune": bool`；S11 新算 `reflected = mul_bp_floor(hp_loss, Σreflect_bp)`（基数与 lifesteal 同源，identity 0 时恒 0）。`_resolve_hit` 落账：`res["immune"]` 为真则额外 emit `EV_DAMAGE_IMMUNE`（`damage_immune`）；S11 块用 `reflected` 走 attacker 侧 `_eff_unit_bool(...,"immune")` 门（真则只 emit `damage_immune`，`detail:"reflect"`）与 attacker 当前 `shield`（同 S9 absorb 结构）扣 attacker `hp`/`shield`，emit `EV_REFLECT`（`reflect_damage`，字段 `actor`(=defender)/`target`(=attacker)/`amount`/`absorbed`/`hp_loss`）——**不递归、不发 on_kill**（沿用 dot 无凶手归因先例，S12 死亡判定只判 defender，attacker 若被反弹致死由主循环下次 `_check_terminal` 统一判定，含同归于尽）。**全部四字段 identity 时逐位恒等**（现无内容触发新分支的既有场景零行为改变，`--matrix --seed 1 --runs 5` 改动前/后除新增 `skirmish_boss_ragqi` 批次外 15 个既有批次逐位相同，手工 diff 复验过）。
- **L-背水：血少攻高连续 hp-派生 attack（DP2 §9-3 落地）**：新 `StatusDef.low_hp_attack_ramp`（int，**identity 0=未激活**，非负，schema 上界 `LOW_HP_ATTACK_RAMP_MAX=10000`；**单载体**——攻击方 build 固有特质无 SkillDef 对应项，普攻/任意招都吃，同 resists/防御侧包的单载体分工）。接线点在 **`_eff_stat("attack")`**（不新增 snapshot 字段——`eff_attack` 已经过 `_eff_stat`）：遍历攻击方活跃 status，除既有 `stat_mods[attack]` 定值加性外，`low_hp_attack_ramp>0` 时再叠加纯函数 `BattleSim.low_hp_attack_ramp_bonus(hp, hp_max, cap)`（`cap` 随 `stack_scaling==linear` ×stacks，同 stat_mods 惯例）。**纯函数曲线**（GUT 直测）：`cap<=0 或 hp_max<=0 → 0`；`missing=hp_max-hp`，`missing<=0（满血/overheal）→ 0`；`missing>=hp_max（hp<=0）→ cap`（clamp 防超上限，hp 可为负见结算契约④）；中间 `cap*missing/hp_max`（**单次整除 floor、无超越函数** = 定值加性合 §8.1，全整数跨平台位级确定）。**只作用于 attack**（key=="attack" 时才叠，defense/speed/evasion 不受影响）。**S3 snapshot 交互**：`eff_attack` 在 S3 冻结快照读一次当前 hp → 同一击内攻击方自身扣血不自我放大（S0-pre 立 snapshot 的原因，DP2 §2.2）、跨回合随缺血累进（垂死反扑）。开启内容 = `mindlaw.beishui_jue`（on_battle_start→`apply_status status.beishui`，cap=60 provisional，同玻璃大炮 self-buff 惯例但连续非一次性）。**定价通道 = 前置条件（满血不触发）+ 槽位占用 + 只增伤不增存活；失效格 = 1v多群殴（低血=暴毙前伤害未兑现）**，见 DP2 §0.5 台账。**identity 0 → 既有内容 bit-identical**（clean 基线 vs 本 session `--matrix` 逐 scenario diff：31 个既有 scenario 逐位相同，仅新增 2 个 beishui_duel 批次）。
- **DamagePipeline + 结算顺位契约（S0 落地；Damage Pipeline v2 地基）**：设计权威 `docs/design/DAMAGE_PIPELINE_V2_DESIGN.md`（§2.2 顺位 / §2.3 fold / §10 字段代数 / §12 实伤口径 / §13 可解释层 / §14 等价协议）。
  - **结算顺位契约（一行硬契约，对标决策顺位契约）**：权威 = `BattleSim.RESOLVE_STAGES`（13 命名 stage，结构断言由 `test_battle_sim.gd` 锁死）：`S1 命中掷骰 → S2 on_hit_taken → S3 snapshot → S4 守卫 crit roll → S5 raw → S6 fold → S7 variance/scale/pincer/floor → S8 DamageResolution → S9 护盾+hp_loss 落账+threat → S10 回流 → S11 副伤害 → S12 死亡 → S13 招式效果`。**任何乘性/回流机制不许绕过该序列**。顺序即流派宪法（三个数值例：乘性 buff 在 scale 前/后 = +10% vs +0%；回流基数取 dmg vs 实伤 = 6 倍差；穿甲与内伤÷2 先后 = 2 倍减免差）。**S3 裁在 S2 之后**（铁布衫本击起的盾对本击生效）；**S10 已接线（S3：lifesteal/qi_steal），S11 现恒空**（无反弹内容，S4b 接线点）；**S9 的 immune 门是 S4b 的接线点**（不能用 ×0 乘数——会被 MIN_DAMAGE 顶回 1）。**S1（暴击）落地**：命中为暴击则紧随 S9 落账 emit `on_crit_dealt`（攻击方反应，未新增编号 stage——同 S2 的 `on_hit_taken` 一样内嵌在既有命名 stage 里）；S0 全域 `crit_chance_bp` 恒 0 → 该分支恒不执行 → 铁则 2 的推论天然成立（守卫掷骰门死死拦住的分支，连带下游也零扰动，无需额外证明）。
  - **无伤 buff action 路径（P0-B #8b，`BattleSim._resolve_buff_action`）——天然不进 RESOLVE_STAGES**：`_resolve_decision` 查到技能 `action_type=="buff"`（`SkillDef.action_type` 枚举，此前只加载校验、执行器/结算从未读过——本 session 首次真正消费）时改走本函数，**不是绕过结算顺位契约，而是这类 action 本就不属于该契约管辖范围**（同 flee/move/idle 早已不进 S1-S13 一样——契约管的是"命中/伤害"结算顺位，buff 不产生命中也不产生伤害）。流程：`_spend_qi_and_cooldown`（与 `_resolve_attack_action` 共用的新提取小函数，扣内力+进冷却，两路径行为一致）→ 对每个存活目标逐条 `skill.effects` 调 `_apply_one_effect`（被动系统既有的效果落地原语，`shield`/`apply_status`/`remove_status` 三型 + `chance<10000` 时的掷骰门——**与被动 buff 完全同一套语义，零双重实现**）。**无命中掷骰**：`_resolve_hit`（S1 起）整段不被调用，故也不消费任何 accuracy/variance 相关的 battle 流格数（`chance` 效果掷骰仍会消费，若 `chance<10000`——这不是新掷骰点，是 `_apply_one_effect` 既有的、已被守卫过的掷骰）。新事件 `EV_BUFF_USED`（`buff_used`）标记出招本身（`{actor, skill}`），效果施加沿用既有 `status_applied`/`shield`/`status_removed` 事件。**零行为改变**：现无任何既有 seed 内容声明 `action_type=="buff"`（P0-B 前全部技能恒为 `attack`/`control`），该分支此前不可达；`--matrix --seed 1 --runs 300` 改动前/后除新增 2 个 off-matrix 批次外，全部既有批次的 `cell`/`agg` 逐位相同（脚本化 diff 复验过）。
  - **DamagePipeline**（`damage_pipeline.gd`）= **S3–S9 数值段的纯函数**（`resolve(snap, rolls, consts) -> DamageResolution`）：零 state 写入、零 RNG 消耗 → 「可单测/可对拍/可解释」成为同一件事。**rolls 由调用方按 stage 序预抽**（抽取顺序 = RNG 流顺序；纯函数不持 `RngStream`）。state 落账与掷骰都在 BattleSim。
  - **4 个代码级 fold_group**（`DamagePipeline.FOLD_GROUPS`，序 = 代码枚举）：`resist`(10000−Σresist_bp，clamp[0,30000]) → `crit`(未暴击恒 10000；暴击 = `CRIT_BASE_MULT_BP(15000)`+Σdelta，clamp[10000,100000]) → `conditional_damage`(10000+Σdealt，clamp[0,30000]) → `vulnerability`(10000+Σtaken，clamp[0,30000])。**组内加性、跨组乘性**；**每 group 恰一因子 + group 序 = 代码常量 → 顺序无关 by construction**，与内容 ID/显示名/文件名完全解耦（逐步 floor 不可交换：109×1.1×1.3=154 ≠ ×1.3×1.1=155，故顺序绝不许绑内容 ID；`test_damage_pipeline.gd` 实证）。**不加 `stack_group`**（职能由组内加性 + per-group clamp 吸收）。**内容侧 bp 因子只准 fold 在 S6（raw 尺度）**，放 scale 后会被整除吃光（§2.1）。
  - **checked `mul_bp_floor(x, f_bp)`**：`x*f_bp/10000`（floor）；守卫 `0 ≤ x ≤ X_MAX(1e9)`、`0 ≤ f_bp ≤ F_MAX(1e6)` → `|x·f| ≤ 1e15 < int64` 不可能静默回绕；越界 → `push_error` + 夹取。**x 必须非负**（非负域下 GDScript 截断除法 == floor，函数名才成立）。与 schema 上界是**两道独立的门**（§10.1 clamp-or-reject：单条内容值超界 → loader **reject**；聚合后 group 因子超界 → **clamp**，内容组合是玩家自由）。
  - **schema 上界（§2.3）**：`SkillDef.power ≤ 10000`（`SkillDef.INT_FIELD_MAX`）· `StatusDef.max_stacks ≤ 100`（`MAX_STACKS_MAX`）· `StatusDef.stat_mods` 单值 `|v| ≤ 10000`（`STAT_MOD_ABS_MAX`）· **S1 加**：`crit_chance_mod_bp ∈ [0,10000]`、`crit_mult_mod_bp ∈ [-10000,100000]`（SkillDef 经 `INT_FIELD_MAX`/`INT_FIELDS`；StatusDef 经 `CRIT_CHANCE_MOD_MAX_BP`/`CRIT_MULT_MOD_MIN_BP`/`CRIT_MULT_MOD_MAX_BP`）· **S3 加**：`lifesteal_bp`/`qi_steal_bp ∈ [0,10000]`（SkillDef 经 `INT_FIELD_MAX`/`INT_FIELDS`；StatusDef 经 `LIFESTEAL_BP_MAX`/`QI_STEAL_BP_MAX`）· **S4b 加**（均 StatusDef 单载体）：`damage_taken_mod_bp ∈ [-10000,100000]`（`DAMAGE_TAKEN_MOD_MIN_BP`/`DAMAGE_TAKEN_MOD_MAX_BP`）、`reflect_bp ∈ [0,10000]`（`REFLECT_BP_MAX`）、`flat_reduction ∈ [0,10000]`（`FLAT_REDUCTION_MAX`）、`control_toughness` 三子键各 `∈ [0,100000]`（`CONTROL_TOUGHNESS_VALUE_MAX`）——均与 schema json 由 drift 门锁死。**`Stats` 各维上界未做**：`Stats` 在 core，combat_lab session 不改 core（记入 STATUS 递延）。
  - **实伤口径（§12）**：`pre_shield`(S7 floor 后) → `absorbed = min(shield, pre_shield)` → `post_shield = pre_shield − absorbed` → `hp_loss = min(post_shield, max(hp_before,0))` → `overkill = post_shield − hp_loss`。**⚠️ `hp_loss` 不是 state 扣血量**：`hp` 仍写 `-post_shield`、**可扣成负**（现行行为，S0 保持不变）；`hp_loss` 是**派生解释量**，只喂吸血基数（S3）/反弹基数（S4b）/实伤统计/W1。**`threat_from` 沿用 `post_shield` 不动**（改口径 = 改终态 hash；overkill 抬高的只是已死单位的 threat，对目标选择无意义；复议归 §7 尾）。damage 事件的 **`to_hp` 保名但标 deprecated**（`to_hp == post_shield`，语义 = 过盾伤害非实际扣血）。
  - **可解释层（§13，喂 W1）**：`damage` 事件加 `hp_loss`/`overkill`/`damage_breakdown`。`damage_breakdown = stages[]`，每条 `{stage, source_id, before, factor_bp, after}`，覆盖 S5–S7 全部步骤（`raw` + 4 fold group + `variance` + `scale` + `pincer` + `floor` = **9 条**）→「为什么这一下是 1 / 是 300」可读到底。`source_id` = 内容 ID 或常量锚点（`const.raw`/`const.variance`/`const.scale`/`mob.pincer`/`const.floor`/`group.<name>`）。**贡献度排序（W1 消费）= `|after − before|` 降序取 top 2–3**。**不进 canonical GameState**（否则 StateHash 被 trace 污染 + 存档膨胀），只在 `BattleReport.events`；`sim_runner` 默认剥离 events → 对 `reports/raw/` 体积零影响。
  - **起手重复 status ID 守卫（§11）**：`BattleAssembler` 遇 `character.statuses` 重复 `status_id` → `push_error` + 只留首份。**source domain ≡ `StatusDef.id`**（同 ID 永远合并；不引入实例级 source——那要改 runtime state 形状 + StateHash 复冻 + 全 golden 重录）；重复 ID 会破不变量 `id ∈ statuses ⇔ status_durations[id] != 0` 的一一对应。
  - **行为零变的证据（§14）**：S0 = C7b de-facto 顺序的**可测重构**，收口判据 = 双跑等价 **832 场**（13 scenario × seed 1..64）比**事件投影 + 终态 hash + battle 流 cursor** 三件逐位相同 → PASS，留档 `reports/s0_equivalence.md`（含 harness 灵敏度变异测试 + 六断言逐位 diff）。**不用「六断言逐位不变」当判据**（统计聚合：不同事件序列可得相同胜率）。legacy path 与对拍 harness 已随收口删除（不留双路径债）；复算 → checkout S0-a commit。
- **schema 单一权威**：`godot/labs/combat_lab/data/schemas/{skill_def,loadout_def,tactical_map_spec,mindlaw_def,status_def,encounter_setup}.schema.json`（含字段/枚举/约束 + `lint` 段），与 loader 常量由 `test_skill_def.gd` / `test_loadout_def.gd` / `test_tactical_map_spec.gd` / `test_mindlaw_def.gd` / `test_status_def.gd` / `test_encounter_setup.gd` 的 drift 门锁死——改字段须同改两处。**`validation_case.schema.json`（manifest v0）无对应 GDScript loader/drift 门**——case 只被 Python linter + `SimAnalysis.load_case_manifest()`（纯 `JSON.parse_string`，无归一化 RefCounted 类型）消费，非玩法装配输入，故无「两处同改」义务。
- **内容存放**：纯 def 对象一文件一份，`data/skills/*.json` · `data/loadouts/*.json` · `data/arenas/*.json` · `data/mindlaws/*.json` · `data/statuses/*.json` · `data/encounters/*.json`（无 type 判别字段，按目录归型，故 GDScript loader 可直接加载）。seed（**P0 门派 debuff + 玻璃大炮**：13 技能 = 原 9 + 4 debuff 招 `skill.blade.xuedao` 血刀(bleed)/`skill.palm.fugu_zhang` 腐骨掌(poison 内伤绕高防)/`skill.palm.hanshuang_zhang` 寒霜掌(frostbite)/`skill.fist.liehuo_quan` 烈火拳(**AoE adjacent_all burn**，侵蚀双敌)；14 loadout = 原 12 + 玩家 config 两变体 `npc.qinghe.chen_yu.naive`(朴素 L0，全默认目标规则、无 passive)/`.debuff`(认真，debuff 套装 + 玻璃大炮 passive)；4 心法 = 原 3 + `mindlaw.poyao_jue` 破釜诀(on_battle_start→自 buff)；11 状态 = 原 8 + `status.frostbite` 冻伤(减速+dot 复合)/`status.burn` 灼烧(新 dot)/`status.poyao` 破釜(玻璃大炮成对 attack+28/defense−10)；13 遭遇 = 原 11 + `encounter.qinghe.skirmish_config_{naive,serious}`(**1v2 standoff tanky·objective defeat·同敌 roster 仅换玩家 loadout** = 断言 #7 认真/朴素 A/B，off-matrix 不占矩阵格))。历史 seed：9 技能（ST4a 补 `skill.blade.pudao_kan` 教众招 + **ST4b 补 `skill.fist.leiyin_quan` 雷音拳 = AoE 群体眩晕控制招** + **Bestiary v1 补 `skill.grapple.qinna` 擒拿手 = 锁链手施 `status.cripple` 的战斗控制招** + **断言#5 补 `skill.net.pao_wang` 抛网 = 捕网手施 `status.net` 禁轻功招（落 breakout escape 场景，与 cripple 对偶：net 只 gate flee）** + **断言#3 1v6 补 `skill.fist.leishen_yin` 雷神印 = 传奇 AoE 封印（chance 10000·dur3·CD2 近连续锁全场保命，硬实力）**）+ 12 loadout（ST4a 拆分 = 玩家 `npc.qinghe.chen_yu` + 敌方教众 `npc.qinghe.bailian_thug`；**ST4b 补控制 build `npc.qinghe.chen_yu.control`，grade=control**；**Bestiary v0 补竞争 rival kit `npc.qinghe.rival`**——铁布衫 + 破风刀/朴刀，靠耐久竞争；**Bestiary v1 补 encircle 三角色 per-archetype kit** `npc.qinghe.bailian_controller`（擒拿手 cripple + 朴刀）/ `npc.qinghe.bailian_crossbow`（柳叶飞刀 range 3 后排）/ `npc.qinghe.bailian_leader`（护体神功 + 破风刀/朴刀）；**断言#5 补捕网手 kit `npc.qinghe.bailian_netter`（抛网 net + 朴刀）+ 玩家 breakout 两变体 `npc.qinghe.chen_yu.breakout`（默认 `lowest_hp`）/`.breakout_focus`（`priority_controller`） + **断言#3 补 master 备战 build `npc.qinghe.chen_yu.master`（grade=master·stance breakout·雷音拳眩晕 + 破风/寒潭/朴刀·护体神功） + **断言#3 1v6 补传奇备战 build `npc.qinghe.chen_yu.legend`（grade=master·breakout·雷神印封印 + 战神诀越战越勇被动 + 破风/寒潭/朴刀）**）+ 3 arena + 3 心法（+ **断言#3 1v6 补 `mindlaw.zhanshen_jue` 战神诀 = on_kill→叠 status.zhanyi 战意 + 护盾**）+ 8 状态（ST1 6 + **断言#3 补备战 buff `status.tiaoxi` 运功调息 stat_mods attack+3/defense+4/evasion+2** + **越战越勇 buff `status.zhanyi`（可叠 attack linear，战神诀 on_kill 驱动）**）+ 11 遭遇（C8 补 2 矩阵格载体 + **ST4b 补控制遭遇** + **Bestiary v0 补 duel_rival 竞争 rival 会武** + **断言#5 补 encircle 突围两变体 `encircle_breakout_{default,focus}`（objective=escape，仅玩家 loadout 不同 = 集火 vs 默认 A/B）** + **断言#2 补 encircle 温和突围基线 `encircle_breakout_baseline`（无捕网、复用玩家 `chen_yu.breakout` build、`escape_threshold 2` = 非 net 温和 escape 30–60% 干净载体） + **断言#3 补 master 备战突围基线 `encircle_breakout_master`（encircle 1v3·objective escape·玩家挂 master build `chen_yu.master` + 起手 buff `status.tiaoxi` + `intel_level 3` + `escape_threshold 5` = win+escape ≥ 70% 载体，与 baseline 同拓扑同敌仅换 build+备战 setup）** + **断言#3 1v6 补 `encircle_breakout_1v6_master`（encircle 1v6·escape·传奇 build `chen_yu.legend`·与 #1 `encircle_1v6` 同六敌 roster 仅换 objective+build = 硬实力突围重围，escape 78.66%）**）。**loadout 拆分纪律**（§8.6）：玩家与敌方**禁共用同一 loadout**（共用 = 模板混杂），敌方单位一律挂敌方 kit；per-archetype 敌 kit 落地：**Bestiary v0 = 竞争 rival**（duel）；**Bestiary v1 = encircle 三角色**（锁链手 cripple / 弩手 range / 头目护盾重击——只改 encircle_1v6（#1 载体），#4/#6 载体不动 → 逐位不变；锁链手用 cripple 而非 net，因 defeat 场景 net 惰性）。**断言 #5（本 session 落地）**：锁链手 net 落 **breakout escape 遭遇**（非 defeat——net 只 gate flee）；捕网手（`roles:[controller]`）施 `status.net` 禁玩家轻功 → 撤离门封（C6 `immobilized` 门 × ST3 net 收编联动）；集火变体（`priority_controller` 砍网源）vs 默认变体（`lowest_hp` 留网源）escape 率差 **+31.67pp ≥ 20pp**（`SimAnalysis._cross_assert_5` 计算，见下 `--matrix`）。捕网手 hp 80>教众 70（默认 `lowest_hp` 把它留最后）、speed 18>玩家 15 + net chance 10000/dur 2 = net 无空窗（默认拿不到未被网的撤离窗）。**副带**：`hantan_zhang`/`pofeng_dao`/`pudao_kan` 的 `target_rules_allowed` 各加 `priority_controller`（集火变体需要——保持「slot 目标规则 ∈ 招 allowed 集」约定；该字段运行时未强制、linter 只查 12 规则 registry，故既有行为零变）。**S3（吸血/吸气）补 4 个新内容文件**：`skill.palm.xihun_zhang`（吸魂掌，`lifesteal_bp: 4000`）+ `status.beiming`（北冥心法，`qi_steal_bp: 5000`）+ 玩家 loadout `npc.qinghe.chen_yu.lifesteal`（单槽 xihun_zhang）+ **1v2 off-matrix** 演示遭遇 `encounter.qinghe.skirmish_lifesteal_qisteal`（同 `skirmish_thunder_ward` 惯例，不占矩阵格）——两教众同源 `bailian_thug` 仅 `inner` 不同：`thug_qi`（20，自耗 `pudao_kan` qi_cost 4 > regen 3 → 逐回合净减，覆盖「被目标现有内力封顶」分支）/`thug_noqi`（0 → qi_max 0，覆盖「目标 0 内力→零转移」端点）。
- **BattleReport**（C7b 落地为**文档化 dict**，非 RefCounted loader——SPEC 战斗层无 golden，Report 是输出事件记录供 C7c/回放消费）：**三级**——完整事件日志 `events[]` + 摘要 `summary{}` + **战果投影 `outcome{}`（阶段 D 加，跨 lab 消费方的唯一稳定读取面，见下）**。顶层键：`schema_version`/`encounter_id`/`topology_id`/`seed`/`result`/`turns`/`objective_result`/`final_state_hash`（canonical 终态指纹，不变量①的比对钩）/`summary`/**`outcome`**/`events`/`final_state`（调试/断言用）。**`result` 枚举 4 值（C7b 加 `timeout`）**：`win`（敌全灭）/`lose`（玩家全灭）/`escape`（玩家脱离值达阈值）/`timeout`（达 `MAX_ROUNDS` 未分胜负）。`summary` = `{result, turns, objective, objective_result（defeat 仅 win 成功；escape 仅 escape 成功；未知/已删除 objective 报错并 fail-closed）, doctrine_used, survivors{player,enemy}, casualties{player,enemy}, key_events≤3}`。**events 是 combat-local dict**（`{turn, type, ...}`，type ∈ turn_start/decision/hit/miss/damage/death/shield/status_applied/status_removed/**status_tick**/**status_expired**（后两者 ST2 加）/**status_dot**/**stunned**（后两者 ST3 加）/**status_resisted**（S4b：`control_toughness` 未破韧拦下硬控施加，见上「S4b 控制韧性门」）/**damage_immune**（S4b：`immune` 门生效，主伤害与副伤害均归零，可能出现在主击或反弹两处）/**reflect_damage**（S4b：`reflect_bp` 命中 attacker，非递归、不发 on_kill）/passive/reaction_charge_spent/escape_progress/escape/reinforce/move/idle/result；**非 core GameEvent**——战斗内瞬态词汇，不进 ids_and_tags）；每 `decision` 事件带 `source`/`row_id`/`slot_index` + `rule_fire` trace（结构不变量②「每 Action 标注来源」+「这招为什么没放」归因）。**Report 是事件记录，不是事实源**——掉落/关系/通缉的落账由消费方 lab 的 reducer 完成。

- **`BattleReport.outcome` = 战果投影（阶段 D 落地，`BattleSim._build_outcome`；纯增字段，既有字段一字未动）**：跨 lab 消费方（skeleton 存战后 hp、W1 显示败因、loot 战后掉落）读取战果的**唯一稳定公共面**。**为什么必须有**：此前消费方只有两条路——刨 `final_state["units"][uid]`（canonical **运行时**形状，改一次全体消费方碎）或解析 `events[]`（本 CONTRACT 已明写「战斗内瞬态报告词汇、非内容 ID」= 不可依赖）；投影把「打完之后世界该记什么」收成显式契约。字段：
  - 顶层 `{schema_version, result, objective_result, turns, units[], casualties{}, kills{}}`。**`schema_version` 与 `REPORT_SCHEMA_VERSION` 分列**（`BattleSim.OUTCOME_SCHEMA_VERSION`，当前 1）——投影是跨 lab 公共面，消费方按它落盘/迁移，演进节奏与 report 整体形状解耦。`result`/`objective_result`/`turns` 是顶层同名字段的**副本**（同值），使消费方存 `report["outcome"]` 一个 dict 即自足。
  - `units[]`（**含双方全部单位**，序 = `ctx["order"]` = setup 单位序）每项：`id`（本场运行时 uid）· `side` · **`character_id`**（内嵌快照的 `npc.*` 内容身份 = 掉落/战后归因的键；final_state 拿不到，取自 setup）· `alive`（终态 hp>0）· `onfield`（未放行的增援 = false，消费方据此不给它算掉落/伤亡）· `hp`/`hp_max`/**`hp_start`**（战前 hp，同装配器口径 `character.stats.hp`）/**`hp_lost`** · `qi`/`qi_max` · `statuses[]`（残留状态 `{id, stacks, duration}`，序 = 成员数组 `statuses` 序；`duration=-1` 永久）· `escaped`（存活且 `escape_progress>=escape_threshold`）· `killed_by`。
  - **⚠️ `hp_start` 与 `hp_max` 当前恒等**（非投影的缺陷，是装配器口径）：`BattleAssembler._unit_state` 取 `hp = character.stats.hp` 且 `hp_max = max(hp, 1)`——即**入场 hp 就是上限**，没有「带伤入场」的表达。投影仍分列两字段（`hp_start` 取自 setup、`hp_max` 取自 state），使二者一旦解耦（消费方开始持久化 hp 时必然要解耦，见 STATUS「下次建议」）投影无需改形状。
  - **`hp` 口径**：原样取自 final_state，**可为负**（结算契约④：hp 写 `-post_shield`、overkill 不夹取）。消费方落盘请用 `maxi(hp,0)`；「这场掉了多少血」直接读 **`hp_lost = hp_start − maxi(hp,0)`**（已夹取、不含 overkill），别自己减——这正是投影要替消费方吃掉的坑。
  - **`casualties{player,enemy}` vs `kills{player,enemy}`（均为 uid 列表，序 = order 序）**：`casualties` = 终态 hp≤0 的单位 = **伤亡权威**（取自 state）；`kills` = 按击杀者所属阵营归类的死者 = casualties 中**有归属的子集**。二者可不等：`killed_by` 源自 `death` 事件的 `by`，而 **dot（回合起始结算）与 reflect（S11 副伤害）致死不发 `death` 事件**（既有行为，阶段 D 不改——改它会动 `key_events`/`summary`），故这类死者 `killed_by` 为空且不进任一侧 `kills`。**消费方判「谁死了」用 `casualties`，判「谁杀的」才用 `kills`/`killed_by`（best-effort）。**
  - **三条纪律**：① **不进 canonical state**（本 CONTRACT 既有铁则，同 `damage_breakdown`/§13）——`_build_outcome` 只**读** state、零 delta、零 `_apply`，故投影不入 `StateHash.of(state)`、不入存档、不参与不变量①的终态比对；`test_battle_sim.gd::test_outcome_not_in_canonical_state` 钉死「state 顶层键 == {turn,result,units}、unit 键集 == `BattleAssembler.UNIT_STATE_KEYS`」。② **确定性**：单位走 `ctx["order"]`、状态走成员数组序、容器键为字面量，**零 dict 遍历序依赖** → 同 setup+seed 得逐位相同投影。③ **纯增**：不改任何既有字段与任何数值行为（`--matrix --seed 1 --runs 300` 前后 md 逐行 identity，见 STATUS）；`sim_runner._trim` 是白名单，投影**不落** `reports/raw/`。错误路径（`_error_report`）给 `outcome: {}`（同 `summary: {}` 惯例），消费方 `.get("outcome", {})` 无需特判。
- **`--sim` 批量模拟 CLI + 聚合报告（C7c 落地）**：本 lab 的命令行公共面。SceneTree 驱动脚本 `godot/labs/combat_lab/sim/sim_runner.gd`（非内容契约、非 sim core——一次性 headless 编排器，同 bench 惯例，受 check_gd/check_rng 覆盖，不进 godot/core/）+ 纯静态分析内核 `sim_analysis.gd`（`SimAnalysis`）。命令 `godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- --sim <scenario> --seed <n> --runs <k> --out <abs.json> [--keep-events] [--full]`。**一次 `BattleAssembler.load_libs`+`load_arena`，批量 `BattleSim.resolve_with`**（`seed+i` 逐场，避免每场读盘）→ 逐场喂 `SimAnalysis` 流式累加 → 写 `<out>.json`（`{scenario,encounter_id,topology_id,base_seed,runs,engine,meta,aggregate,per_run}`；逐场默认精简为 `{seed,result,turns,objective_result,final_state_hash,summary}`，`--keep-events`/`--full` 追加）+ 兄弟 `<out>.md`（人读聚合报告）。**报告自动标注九条机制断言 + 三条结构不变量**：全整数（率用万分比 bp，阈值比较走整数；均值/占比用「厘」；仅 markdown 里格式化为百分比/小数）；断言按 scenario 分类（对阵/stance/objective/被围）判「适用格」，跨格对照或需未建内容者标 `不适用`（注明缺什么）。结构不变量①由 runner 抽检（前 `min(runs,32)` seed 各二次 resolve 比对 `final_state_hash`）。**结构不变量③（X5C 起是真判据，此前 verdict 是字面量 `V_PASS`）**：verdict = **源码门 ∧ 报告指纹**，单格与矩阵共用唯一构造点 `SimAnalysis._invariant3`（此前两处各写一份 `V_PASS`）。① **源码门** `SimAnalysis.scan_resolution_surface() -> {ok, violations, entries, scanned}`（公共面，可单测直调）：扫 `battle_sim.gd` 与 `godot/labs/combat_lab/` 下全部 `.gd`（剥行注释），三条判据 = 结算核 `_resolve_core` 恰声明 1 次 ∧ 该文件全部 `static func resolve*` 的名字集合 == `SimAnalysis.RESOLUTION_ENTRIES`（即上文「核心入口」三条，**改这个集合必须先改本文件**）且每个入口都汇入 `_resolve_core`（或转调另一白名单入口）∧ combat_lab 内每处 `BattleSim.<名>(` **调用**（带括号，常量引用不算）的名字 ∈ 白名单，`sim/` 目录再收紧到只准 `resolve_with`；另有四条**反空转**下界（读得到结算本体 / 代码行数 ≥ `MIN_BATTLE_SIM_CODE_LINES` / 扫到 `.gd` ≥ `MIN_SCANNED_GD` / 扫描面含 `sim_runner.gd` 且其中真有 `BattleSim.resolve_with(`）。② **报告指纹** `SimAnalysis.has_battle_sim_fingerprint(report) -> bool`：`schema_version == BattleSim.REPORT_SCHEMA_VERSION` ∧ `_build_report` 的 12 个顶层键（`REPORT_FINGERPRINT_KEYS`）一个不缺 ∧ `final_state_hash == StateHash.of(final_state)`（重算自洽）；计数落 `agg["report_provenance"] = {stamped, total}`（分母 = 非错误场），矩阵跨格累加。verdict 分档：源码门违规 → `未达`；源码门过但本批 0 场有效报告 → **`不适用`**（报告面无从起判，与①的「未抽检 → 不适用」同档，**不再对空集打「通过」**）；有报告但指纹不全 → `未达`；两者皆过 → `通过`。**渲染改动**：`render_markdown`/`render_matrix_markdown` 现在都渲染**不变量的 note**（此前只渲染断言的 note），故 ③ 的「守不住什么」清单（只扫 combat_lab / 别名反射调用扫不出 / 连自洽 hash 一起伪造的估算器骗得过 / 庙算·演武场今日未建故无从起判）进入每份留档。**只计算并标注、不调参**（断言不达标只报数——改战斗常量是调参循环的事，每 session 一个旋钮）。**报告直方图的排序（U1 起是一条被声明的规则，此前是「`sort()` 之后 `sort_custom` 恰好稳定」）**：`SimAnalysis.REPORT_TALLY_ORDER_RULE = &"count_desc_then_name_asc"`，唯一权威实现 = 公开静态函数 `sorted_by_count(counts) -> Array`（两级键 = 次数降序 → 同数名升序；名唯一 → **严格全序**，与 `sort_custom` 是否稳定无关）。消费方 = 报告里的 `skip_reasons` 与 `missing_reasons` 两张直方图（**只影响 md 的行序，不入 json/canonical state**）。**旧写法为什么是假的（U1 实测，Godot 4.6.2-stable）**：两趟法的比较器没有并列键，「同数按名升序」全押在稳定性上，而 `sort_custom` 只在 **n ≤ 16**（`INTROSORT_THRESHOLD`，以下退化成插入排序）碰巧稳定，**n = 17 起给出的是名的恰好逆序**，n ≥ 40 起是任意交错。**零行为变化的作用域**：今天两个调用点的键数都有界 ≤ 16（`skip_reasons` = `ActionExecutor` 的 9 个定值 reason，`missing_reasons` = 3 个定值文案）→ 全部可达输入上逐位同解；17 键以上不同解，而那正是修的东西。**报告是人读产物、非 sim 状态**（不入 Reducer/StateHash），故 SimAnalysis 的整数纪律是自洽而非硬约束边界；无 golden 门（战斗层调参期必炸），SimAnalysis 指标/断言/不变量标注由 `test_sim_analysis.gd` 结构断言覆盖。
- **`--matrix` 多格矩阵模式（C8 落地）**：`godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- --matrix --seed <n> --runs <每格场次> --out <abs.json>`——扫 `data/encounters/` **全部** scenario 逐格跑批（共用 `_run_batch` 批量核心：一次 load_libs、每格 `resolve_with` seed+i + ① 抽检），按 SPEC 4 轴矩阵 `{1v1,1v3,1v6}×{normal,master}×{3 拓扑}×{kill,breakout}`（36 格）分格，写单份 json + md（不落逐场明细，深挖单格用 `--sim`；与 `--sim`/`--keep-events`/`--full` 互斥）。分析内核在 `SimAnalysis` 三个矩阵入口：`classify_cell(meta)`（格坐标 {matchup,grade,topology,stance,key,on_matrix}）。**grade 轴取值（manifest v0 起，DP2 §15.2）优先级**：① 若 `meta` 带 `manifest_power_tier`/`manifest_matrix_role`（`sim_runner._build_meta` 按 scenario 的 `encounter_id` 在 `SimAnalysis.load_case_manifest()`（`data/validation/*.json` 索引 `base_scenario → case`）里查到匹配 case 时注入）→ **显式声明取代推断**：格键 grade 段读 `manifest_power_tier`、`on_matrix` 的 grade 轴判据读 `manifest_matrix_role=="cell"`；② 否则 fallback 到 ST4b 原推断（逐位不变）：**grade 从玩家 loadout 的 `grade` 字段派生**（`meta["player_grade"]`，`_build_meta` 从玩家 loadout 读、缺省 normal）——`on_matrix` 收紧为 `matchup∈{1v1,1v3,1v6} ∧ grade∈{normal,master} ∧ topo∈3拓扑 ∧ stance∈{kill,breakout}`，故 **control build（grade=control）落 off-matrix 批次、不与 skirmish_1v3 等 normal 格碰撞**（设计 §5「赢 1v3 = 控制 build 成就，不同格不冲突」）；master 内容仍未建但 grade 词汇已就位。**manifest v0 老尾巴 session 已收口**：全部 8 个 on-matrix 格（10 个 scenario 文件）现均登记 `matrix_role: cell` 显式声明（`power_tier` 逐字照抄各自 `LoadoutDef.grade` 现值以护矩阵格 key 不变），不再依赖 grade 推断；fallback 分支仍保留、只服务未登记 manifest case 的其余 off-matrix 演示内容（`skirmish_boss_ragqi`/`skirmish_lifesteal_qisteal`/`skirmish_thunder_ward`/`skirmish_control_1v3` 等）。迁移前后矩阵 8 格读数与三不变量逐位不变（脚本化 diff 复验过，见 STATUS）。· `evaluate_matrix(cells)`（36 格覆盖统计（缺格按缺什么内容分组）+ 九断言总览——单格断言 rollup + **跨格断言在此真正计算：#4 = 同拓扑·normal·kill 的 1v3/1v1「每回合受击」比 ≥3（口径定案 C8.1；场均比附作参考——被战斗时长摊薄、非压迫直读；超线性「更狠」归 #6）、**#5 = 同 matchup·topology·breakout 的 [集火 controller]/[默认] 两 loadout 变体 escape 率差 ≥20pp（`_cross_assert_5`；判别 = `player_focuses_controller`，`_build_meta` 从玩家 loadout 有无显式 `priority_controller` 槽派生 → 两变体同格 key 故按判别位配对而非格坐标；**配对只在 net-gated 格间**——见下 `player_net_gated`——防非 net 温和基线被误当默认变体）**、#6 = 同 matchup·stance 的被围/未围「每回合受击」比 ≥1.20（SPEC 只说「显著」，1.20 是第一轮工作判据、provisional 非 contract）**、**#7 = [认真配置]/[朴素 L0] 两 config 变体 objective 达成率差 ≥25pp（`_cross_assert_7`；判别 = `player_config_naive` = 玩家 loadout 每槽是否全用 skill `target_rule_default` = 钉死定义「L0 模板+默认目标规则」的可判定形式，COMBAT_DESIGN §5-7）。**分组键（manifest v0 老尾巴 session 改）：优先取 `meta["manifest_pair_id"]`，但只有恰好两个 case 共享同一 pair_id 才按其分组（#7 是二元语义，天然吃不下 S5 Pareto 三 build 对抗集 `pair.dp2.pareto_{boss,swarm}` 那种 3 成员 pair_id）；不满足则落回旧的 `matchup·topology·stance·grade` 坐标分组（fallback，manifest 缺项时行为零变）。**根治了什么**：`skirmish_boss_ragqi` 等无 manifest 声明、恰好与 `skirmish_config_{naive,serious}` 撞坐标 `1v2·normal·standoff·kill` 的内容，此前在目录扫描序不确定（`DirAccess` 遍历序不保证跨进程稳定）时会被「同坐标取第一个」误配进本断言（STATUS 已知问题 #1，实测连 300 场正式跑也曾中招——`朴素` 槽被 `skirmish_boss_ragqi` 顶替、`skirmish_config_naive` 整个未参与比较，只是巧合下verdict 仍 PASS）；改用 pair_id 精确配对后 decoy 天生被排出配对，载体 = `skirmish_config_{serious,naive}`（`pair.dp2.config_ab`），认真 53.66% vs 朴素 15.33% = +38.33pp（与配对修复前 P0-A 原始留档数字一致，证明修复后读数是恢复原意而非引入新回归）；7b 无全局最优模板需 L0 模板跑遍矩阵格，递延）**、**#8 = 技能顺序重排能改变结果（`_cross_assert_8`，SPEC §范围拆 8a/8b/8c，**8a+8b 已交付，8c 仍 blocked**：① 资源曲线子检查——同 matchup（1v3/1v6）内 `player_resource_curve`（"burst"/"sustain"，`sim_runner._derive_resource_curve` 结构判定「qi_cost 最高的技能落槽 0 还是最后槽」，不硬编码技能 id）两变体 objective 达成率差 ≥5pp，每 matchup 各自判定；② debuff 时序子检查——`player_debuff_timing`（"early"/"late"，`_derive_debuff_timing` 结构判定「首个 `action_type!="buff"` 且带 apply_status 效果的技能落槽 0 与否」）两变体差 ≥5pp；③ **buff 时序子检查（8b，P0-B 后续 session）**——`player_buff_timing`（"early"/"late"，`_derive_buff_timing` 结构判定「首个 `action_type=="buff"` 的技能落槽 0 与否」）两变体差 ≥5pp，载体 = `chen_yu.buff_{early,late}`（`skill.qigong.xuli_jue`，见上「无伤 buff action 路径」）。**口径定案（8a 交付 session，用户裁决，同 C8.1/C8.2 先例）**：COMBAT_DESIGN 原文①子检查描述为「1v3/1v6 胜率反转」（跨 matchup 符号相反），实测 `hengsao_qianjun`（AoE，qi15，cd3）配数种填充技能跨 6+ 组参数扫描（n=500–3000）均未能稳定复现符号反转——同 matchup 内方向一致、幅度达标即可，不再要求跨 matchup 反转。载体 = `curve_{1v3,1v6}_{burst,sustain}` / `debuff_timing_{early,late}` / `buff_timing_{early,late}`（均 off-matrix）；①分组时排除 `player_debuff_timing`/`player_buff_timing` 任一非空的 cell（防止判别位结构性重叠——如 `debuff_timing_*`/`buff_timing_*` 恰好也满足①的判据——互相污染；②③ 之间因 `action_type` 天然互斥，无需互相排除）。**C9c 起 #8 参与门改为显式 `rearrange_role`**（`_rearrange_role` 取代旧 `_is_rearrange_variant` 的 `matrix_role=="off_matrix"` 泛门，见 validation manifest 段⑤）：三子检查各只认声明对应角色（`curve`/`timing_debuff`/`timing_buff`）的 fixture，上述①排除启发式由角色门天然包含；Pareto 对抗集 `chain_*`/`pareto_*`（`off_matrix` 但**无** `rearrange_role`）进 Pareto 却不再抢 #8 时序槽（解「Pareto 参与 vs #8 时序参与」耦合）。8c 仍 blocked（依赖 T3 `consume_status` 链），rollup 不因子案例受阻而放宽）**+ 三不变量跨格聚合）。**`_find_cell`（#4 用）与 `_cross_assert_6` 的坐标匹配均加 `on_matrix` 门槛**（P0-B 实测发现的既有缺口修复：off-matrix 内容与真矩阵格撞坐标四元组时，旧实现按 `cells` 扫描序取第一个坐标匹配、不问 on_matrix，off-matrix 内容常因文件名字典序靠前而顶替真矩阵格——`curve_1v3_burst`/`curve_1v6_burst` 首次触发；同 #7 的 pair_id 修复是同一类「坐标碰撞误配」问题的另一处，`_cross_assert_5` 因用判别位配对天然不受影响）。**单批门 #1 同样加 `manifest_matrix_role != "off_matrix"` 门槛**（`_eval_assertions`，与 `_cross_assert_4`/`_cross_assert_6` 的修复同批）：此前 #1 只读 `player_grade` 判「是否常规硬刚基线」、不认 manifest 声明，`curve_1v6_{burst,sustain}`（grade=normal 的资源曲线实验 build，胜率 ~11%）会被误吞进 #1「<10%」硬刚基线红线判 FAIL。**断言 #2/#3 grade gate（断言#3 落地）**：#2 与 #3 同为 breakout·有 exit 格，靠玩家 loadout 的 `grade` 判别位分派——**normal·非net → #2**（escape 30–60%）/ **master → #3**（win+escape ≥ 70%）/ **net-gated → #5**（集火 vs 默认）。单格 #3「win+escape ≥ 70%」判据 = `stance==breakout ∧ arena_has_exit ∧ grade==master`（备战精英应可靠取胜/脱困；备战 = 消耗品→起手 buff status / 情报→intel_level / 拓扑选择落 setup 字段，COMBAT_DESIGN §5.3），矩阵 rollup 自动上浮。载体两格：`encircle_breakout_master`（1v3，escape 79.66%，与 #2 baseline 同拓扑同敌仅换 build+备战 setup）+ `encircle_breakout_1v6_master`（1v6，escape 78.66%——传奇 build `chen_yu.legend` 雷神印封印 + 战神诀越战越勇硬实力破**同 #1 六敌 roster** 的围捕，兑现「1v6 靠硬实力非借地形」的 vision；多格 rollup 全通过）。**#2/#5 均加 `grade==normal` gate**（`_eval_assertions` #2 单格三分支 + `_cross_assert_5` 配对过滤 + #5 单格）——否则 master·breakout 内容落地后：非 net master 格被 #2 按 [30,60] 误判 FAIL 污染 rollup、net-gated master 格按文件名序挤进 #5 配对（对抗审查 F2）。**断言 #2 net_gated 门**：单格 #2「escape 30–60%」判据 = `stance==breakout ∧ arena_has_exit ∧ grade==normal ∧ ¬player_net_gated`——`player_net_gated`（`_build_meta._derive_net_gated`）= 遭遇有无敌方单位能对玩家施 immobilize 域状态（敌 loadout 有招 `apply_status → status ∈ libs["immobilize"]`，**内容驱动、不硬编码 net id**，域 = `StatusDef.immobilize` 派生同装配器撤离门注入）。**为何排除 net-gated**：net-locked breakout 的 escape 被 net **by design** 压到 30% 以下 = 断言 #5 的压力载体，判它落 [30,60] 是范畴错误 → net-gated breakout 对 #2 标 NA，#2 判在**非 net 温和基线**（COMBAT_DESIGN §5.2；单格 #5 对称——非 net breakout 不是 #5 载体，标 NA）· `render_matrix_markdown(matrix, cells, meta)`（矩阵报告：**本轮常量旋钮记录（跨轮对照用）** + 格覆盖表 + 断言总览 + 不变量）。cells 条目形状 `{scenario, cell, meta, agg}`。输出惯例：原始 json → `reports/raw/`（gitignore），留档聚合 md → `reports/`（如 `reports/c8_round1_matrix.md` = C8 第一轮读数）。

- **S5：Pareto 跨 build 支配检查 + 反制格门 + build 多样性断言**（DP2 §15.4，DP2 批次收口硬门；`evaluate_matrix` 第 4 返回键 `"pareto"`）：`SimAnalysis._evaluate_pareto(cells)` 按 `meta["manifest_pair_id"]`（匹配格 C 的身份，validation manifest 显式声明，R7 校验同 pair 内除 `units[].loadout_id` 外结构同构）× `meta["manifest_archetype"]`（build 身份 B）双键分组——**S5 时登记的 manifest case 均不带这两键的组合意义**（`#7` 的 config A/B 只用 `pair_id` 配对、`archetype` 只供报告），故 S5 落地当轮本分组天然只对新增的 6 个 `pareto_*` case 生效，零回归。**manifest v0 老尾巴 session** 追加的 10 个 on-matrix 格 case 均带 `archetype: baseline`（新登记，非刻意设计的跨 build 研究对象）+ 各自独立单例 `pair_id`——因此也进入本分组，产出 `build_diversity`/`counter_cell_gate` 的 `baseline` 一行（天然通过：10 格跨 1v1–1v6 难度落差远超 20pp 门槛、`encircle_1v3` 等已知 0% 胜率格天然满足反制格门），但因**从不与其他 archetype 共享 pair_id**，对 `dominance`（比较依赖两 archetype 有共同 pair_id）是 vacuous no-op，既有 `control`/`elemental`/`momentum` 三项结论逐位不变（脚本化 diff 复验过，见 STATUS）。三项检查：
  - **build 多样性**（`_pareto_build_diversity`）：同 archetype 跨 ≥2 个 pair_id 时，自身弱格 `objective_success_bp` 应比强格低 ≥ `BUILD_DIVERSITY_MIN_SPREAD_BP`(=2000bp=20pp)；只出现在 1 个 pair_id 的 archetype 跳过（无自身跨格对照，NA 素材非 FAIL）。**基线/对照锚点豁免（显式 `role=reference`）**：`archetype_registry.json` 的 `role` 字段（`build`（默认）/`reference`）经 `sim_runner._build_meta` 注入 `meta["manifest_archetype_role"]`、`load_archetype_roles()` 读取——`role=reference` 的 archetype（当前仅 `naive`：L0 全默认目标规则的 A/B 对照参照物，非 build-under-study）**不参与本判定**（附作末尾透明信息行、不计入 verdict）。理由：reference 锚点构造上处处偏弱、跨 pair 差异只来自对手不同而非 build 内生强弱，『弱格应比强格低 ≥20pp』对它范畴不适用（naive 跨 config_ab 15.33%/beishui_ab 28.00% 仅 12.67pp<20pp，若判它=把对照锚点当 build 误判 FAIL 拖累 overall）。同 `counter_cell_gate` 对单格 archetype 的豁免精神，但用**显式语义标记**（registry role）而非 cell 数隐式判据（naive 现 2 cell，cell-数门豁免不到它）。**豁免=『谁参与判定』的 scoping，不放宽 20pp 阈值**（真 build 跨度<20pp 仍判未达；`archetype` id=`baseline` 是 `role=build`、跨 1v1–1v6 天然有强弱、照常判定并通过）。
  - **Pareto 支配检查**（`_pareto_dominance`/`_dominates`）：`b1` 支配 `b2` ⟺ 两者共同出现的匹配格上 `∀c: succ(b2,c)≤succ(b1,c)+ε` 且 `∃c: succ(b1,c)>succ(b2,c)+δ`（`EPSILON_BP=300`/`DELTA_BP=2000`，DP2 §15.4 钉死值）；两者无共同格 → 不构成支配（vacuous false，不能拿「没测过的格」当支配证据）。FAIL = 存在某 archetype 支配全部其他 archetype（7b 型「全局最优模板」失败，评审 Blocker1：单靠自身弱格差 ≥20pp 不等价于「无 build 通吃」）。
  - **反制格门**（`_pareto_counter_cell_gate`）：每个 archetype 需 ∃ 一格，满足「自身 succ < 该 case 预登记的 `threshold_bp`」或「同格内另一 archetype succ ≥ 自身 + δ」；**只评估跨 ≥2 个 pair_id 登记过的 archetype**（同 build 多样性门槛——只登记过 1 格的 archetype 从未被给过「展示第二格弱点」的机会，答不出不代表没有，是 NA 而非 FAIL；此为 S5 实测发现并修复的坑，见下「已知问题」）。
  - `render_matrix_markdown` 追加「## DP2 收口硬门」小节渲染三项结论。**S5 实测**（seed 1/300 与 seed 5000/300 两个不重叠窗口）：Pareto 对抗集 B = `chen_yu.control`(archetype=control，既有「近永控」`leiyin_quan`)/`chen_yu.legend`(archetype=momentum，既有「近永控」`leishen_yin`+`zhanshen_jue`，评审 Medium2 明确要求两者必须入对抗集)/新 build `chen_yu.oneshot`(archetype=elemental)，匹配格集 C = boss 格（1v1，boss `resists.thunder` 弱点+`control_toughness`韧性）× swarm 格（1v3，无弱点杂兵）——三项检查全部通过，留档 `reports/s5_pareto_matrix.md`。**§9-6 拍板**：`power_tier=legend` 走 manifest 声明（schema 早预留），不改 `LoadoutDef.grade` 枚举（仍 normal/master/control，manifest 是「实验身份唯一权威」的既有定案）。**C9c 加控制链 build 进对抗集**：`archetype=control_chain`（新登记，与 leiyin 的 `control` 区分——不同 build 不混同一 archetype），跨 2 匹配格 `pair.dp2.chain_{duel,swarm}`（各独立单例，`power_tier=master` 同 pareto_control 惯例避 #7 坐标碰撞）——build 多样性 chain_duel(62%)−chain_swarm(0%)=**+62pp**（通过）、反制格门 swarm 0%<阈值 30%（通过）、dominance 与三角对抗集无共同 pair_id → vacuous no-op 不构成支配（未撞 §15.4 红线）；控制链**不声明 `rearrange_role`** 故进 Pareto 不进 #8（见上「validation manifest」段⑤ + `--matrix` #8 段）。**overall build 多样性 verdict 现 `通过`**（fix：`naive` 由 `role=reference` 豁免出判定——既有 12.67pp 拖累是把对照锚点当 build 的 scoping 误判、非 C9c 引入，C9c 只 ADD `control_chain` 一行 PASS；见上「build 多样性」条与 STATUS）。留档 `reports/c9c_control_chain_pareto_matrix.md`（C9c）+ `reports/fix_build_diversity_naive_exempt_matrix.md`（本 fix）。

**采样确定性 fail-closed（PR23）**：每个批次前 `min(runs, 32)` 个 seed 做两次 `BattleSim.resolve_with`，只比较两份报告的 `final_state_hash`。首次或二次报告的 hash 缺失、非字符串、空字符串，或两者不一致，必须在 `SimAnalysis.accumulate`、`per_run` 累积及 JSON/MD 公布之前返回错误并使进程退出码为 1。正常批次仍发布 JSON/MD；此门只证明采样终态 hash 的同 seed 一致性，不声称事件级、跨平台、平衡性或产品级确定性。失败调用不创建或替换输出文件，也不得删除或改写调用者预先存在的文件；调用者用唯一输出路径并自行以退出码/错误上下文判定失败。

## 内容校验门（content linter，C1；C2 起纳入 arenas）

`tools/check_content.py`（Python，无参全量扫描，exit 0=绿）——与 GDScript loader 互补：loader 做**单对象**结构+数值归一化（运行时），linter 做**跨文件/跨内容集**静态门。规则 schema 驱动（每 schema 的 `lint` 段声明 id/ref/tag/weight 字段，含路径语法 `slots[].skill_id`，单一权威），内容按目录归型（skills/·loadouts/·**arenas/**·mindlaws/·**statuses/**·**encounters/**·**validation/**）。C2 把 arenas 纳入扫描；**manifest v0 把 validation 纳入扫描**（`data/validation/*.json`，schema `validation_case.schema.json`——分析层内容，不进玩法装配，见「validation manifest」段）；**ST1 把 statuses 纳入扫描**（status.* 并入全局 R1 去重、`tags`→combat 域 R3；`consume_tag` 是 T3 占位不 lint）；**ST4b 接入 `skill.effects[].status → status` R2**（apply/remove_status 效果的 status 字段须解析到已存在 status.* ID；status 内容 ST1 已成型故可解析、不再 SKIP）；**C7a 把 encounters 纳入扫描**——encounter 的 `id`（encounter.*）并入全局 ID 去重（R1），`units[].loadout_id → npc`（= LoadoutDef.character_id 命名空间）接 R2 引用存在校验（seed 引用 `npc.qinghe.chen_yu` 可解析）；内嵌 `character.id` 是快照数据非跨文件引用，不 lint。**前 4 条规则**：
- **R1 ID 重复**：全体内容 ID 全局唯一（ID 永不复用）。
- **R2 引用存在**：`ref_fields` 声明的非空引用必须解析到同类别的已存在 ID；引用类别当前无内容（如 light/npc/status 未成型）则记 SKIP 不误报。C1 覆盖 skill_id / variant_of → skill；**C4 起 loadout.passive_id → mindlaw 可解析**（mindlaw 内容成型）。
- **R3 tag 注册**：`tag_fields` 的 tag 必须登记于 tag_registry.json 指定域（skill.tags → combat 域）。
- **R4 权重>0**：`weight_fields` 必须是正整数（对齐 `RngStream.pick_weighted` 前提）；C1 内容暂无 weight 字段，规则引擎就位、由 `tools/tests/test_check_content.py` 的 fixture 覆盖。

- **R5 词库成员**（C3 加）：schema `lint.registry_fields` 声明的字段，非空值必须属指定**固定 registry**（闭集词库）。与 R2 不同：registry 恒存在（词库权威），不因内容缺失 SKIP。C3 覆盖 skill 的 `target_rules_allowed`/`target_rule_default` 与 loadout 的 `slots[].target_rule` → `target_rule` registry（12 规则库）。registry 权威 `data/registries/*.registry.json`（`REGISTRIES` 映射在 check_content.py）。
- **R6 概率端点**（S0 加，DP2 §10.3）：schema `lint.bp_endpoint_fields` 声明的万分比概率字段，**若显式给出必须 ∈ [1, 10000]**。现覆盖 `skill.effects[].chance` 与 `mindlaw.effects[].chance`（两者共用 SkillDef effect 结构、共走 `_apply_one_effect` 的 chance 掷骰）。**为什么禁 0**：端点约定全域为「0 → 不掷骰、false；1..9999 → 恰掷一次；10000 → 不掷骰、true」；上端点已是**既成事实**（`_apply_one_effect` 的 `if chance < BP_MAX`，seed 内容 8 处 `chance:10000` 全走该路径），缺的是下端点——现 `chance == 0` 会掷一次且必失败 = **白耗一格 battle 流** → 之后所有掷骰全体偏移（RNG 流扰动 = 铁则 2 的断言杀手）。**补法是加 linter 规则而非改代码特判**：现内容无一处为 0 → 加规则 = **行为零变**。要「永不触发」请删除该 effect，不要写 0。

- **R7 配对同构**（manifest v0 落地，DP2 §15.3——⚠️ 设计文档原编号 R6，因 S0 的概率端点先落地占号，按落地序改判 R7）：schema `lint.pairing` 声明的 case 配对规则；同 `pair_id`（`group_by`）的多个 case，其 `base_scenario`（`ref_path`）引用的同类别（`ref_category`，此处 `encounter`）内容除 `ignore_fields`（`units[].loadout_id`）外须逐字段相同，另 case 自身 `same_fields`（`seed_start`/`runs`，seed window）也须逐 pair 一致。C1 覆盖 `case.dp2.skirmish_config_{naive,serious}`（#7 A/B 对照的首批 manifest 内容）；**manifest v0 老尾巴 session** 追加 10 个 on-matrix 格 case，均为独立单例 `pair_id`（`成员数 < 2` → R7 天然跳过配对同构校验，无需彼此结构同构）。

后续规则：ID 文法/namespace 白名单、条件库(T2) 成员校验。

**validation manifest（case，manifest v0 落地，DP2 §15.2）**：`data/validation/*.json`（schema `data/schemas/validation_case.schema.json`）是**分析层独立内容**——不进玩法装配（`BattleAssembler.load_libs` 不加载）、只供本 linter（R1/R2/R5/R7）与 `sim_runner`/`SimAnalysis`（读 `matrix_role`/`power_tier` 覆盖 grade 推断，见「`--matrix`」节）消费。四个决定性改变：① `matrix_role`（`cell`/`off_matrix`）显式声明取代从 `grade∈{normal,master}` 推断；② `power_tier`（`normal`/`master`/`legend`）与 `archetype`（闭集 registry `data/registries/archetype_registry.json`，R5 校验；v0 登记 `naive`/`control`/`glass_cannon`）分列，`archetype` 不入矩阵格坐标；③ `pair_id` 显式配对（R7 校验同构）取代「同坐标取第一个 + 文件名序」；④ `threshold_bp`/`seed_start`/`runs` 跑数据前预登记。**⑤ `rearrange_role`（C9c 加，可选 enum `curve`/`timing_debuff`/`timing_buff`）= #8『技能顺序重排』载体角色的显式声明**——`SimAnalysis._cross_assert_8`/`_timing_subcheck` 的 #8 参与门（旧 `_is_rearrange_variant`）从「`matrix_role=="off_matrix"` 泛门」收紧为「只认显式声明对应 `rearrange_role` 的 fixture」（`_rearrange_role`）。**解耦动机（C9c 接入张力）**：把「Pareto 参与」（需 `pair_id`+`archetype`+`matrix_role=off_matrix`）与「#8 时序参与」两个被旧泛门混为一谈的角色拆开——Pareto 对抗集（`chain_*`/`pareto_*`）虽 `off_matrix` 却会因 incidental 派生 `debuff_timing`/`resource_curve` 混进 #8 子检查（`chain_*` 的 debuff 上手招落非 0 槽 → `debuff_timing="late"`，字典序 `chain`<`debuff` → 抢占真 fixture 的 late 槽误判 #8）。C9c 起：`curve_*`/`debuff_timing_*`/`buff_timing_*`（8 个真 #8 fixture）显式声明 `rearrange_role` → 进 #8；`chain_*`/`pareto_*` 有 pair_id+archetype 进 Pareto 但**不声明** `rearrange_role` → 天然不进 #8；世界遭遇（无 case）/ 在格网格点（`matrix_role=="cell"`）同样无 `rearrange_role` → 更强地排除（同「显式声明取代扫描序 first-match 推断」之因，同 #7 pair_id / Pareto pair_id+archetype）。**`LoadoutDef.grade` 处置**：manifest 成为实验身份唯一权威后，`grade` 降为运行时展示 + manifest 缺项时的 fallback（未声明 case 的 scenario 100% 走 fallback，行为零变——迁移硬门「八格读数与三不变量逐位不变」由此天然满足，见「`--matrix`」节 `classify_cell` 说明）。**manifest v0 老尾巴 session**（收口该批次）：全部 8 个 on-matrix 格（10 个 scenario 文件）补齐显式 case，`archetype` 一律新登记的 `baseline`（非刻意设计的跨 build 研究对象，只是补齐身份声明——见 archetype_registry.json 文档注释）；`SimAnalysis._cross_assert_7` 同轮改为 pair_id 优先分组（见上「`--matrix`」节 #7 说明），根治了 `skirmish_boss_ragqi` 类无声明内容因坐标碰撞被误配进 #7 的既有脆弱性。

## 不负责

- 不发掉落、不改关系、不改通缉/热度——落账归消费方 lab 的 reducer；combat 只在 `BattleReport` 中留素材：**`outcome{}` 投影（阶段 D，见上「BattleReport.outcome」= 稳定公共面）** + `events[]`（瞬态词汇，非稳定面）。
  > **勘误（阶段 D 盘点）**：本行原承诺「在 Report 中留 `RelationshipRelevantEvents` / `CrimeRelevantEvents` 供消费」——**这两个类型从未存在**（全仓 grep 0 命中，只出现在本文件与 docs/analysis 的早期规划文里），既无实现也无字段，长期误导消费方以为有现成关系/通缉投影可读。阶段 D 交付的 `outcome{}` 只覆盖**战果**（胜负/伤亡/战后 hp-qi-状态），**不含**关系与通缉投影；这两者若确有需要，应作为独立的、以同样纪律（不进 canonical state + 确定性 + 纯增）新增的投影字段落地，而不是继续挂在此处当空头承诺。
- 不读 world 状态——一切输入必须在 EncounterSetup 内（推演同构性的前提）。
- 不做地图生成——本 lab 只消费独立的 `TacticalMapSpec` arena 拓扑。ADR-0007 已退役当前切片的 local-map lab/映射表承诺；若未来具体 micro scene 需要映射，须在新 ADR 授权的内容边界内提供，不能由 combat 预建框架。

## 词库分离（永久）

目标规则库（12，registry `data/registries/target_rule_registry.json`，C3 落地）/ 出手条件库（12，T2 建）/ combat tag 词库（`godot/data/tags/tag_registry.json`）/ 属性词库（6，registry `data/registries/element_registry.json`，S2 落地，token 复用 tag 词库的元素类词但独立维护），四者分离维护，禁止合并；扩充红线：不加"万能条件"/"万能规则"（任一单项若能替代 ≥2 现有项的组合用途，不进白名单）。

## BattleReport movement facts (QINGHE-BATTLE-BOARD-1)

When a `move` decision is selected, `BattleSim` emits one version-2 movement payload with
`movement_schema_version: 2`, `actor`, `from_zone`, `from_cell`, `to_zone`, and `to_cell`. The destination is selected
deterministically from the authored `TacticalMapSpec.contact_edges` graph (lexicographic
shortest-path tie break) and is validated against destination width/height. Public
`EncounterSetup.unit.cell` remains `[x,y]`, but BattleAssembler's combat-private canonical
state stores `cell: {x:int,y:int}` so Reducer applies `cell.x`, `cell.y`, and `zone` in one batch.
`BattleReport.REPORT_SCHEMA_VERSION` is now 2; replay rejects old v1 movement/report shapes
and reconciles every move (including consecutive moves) against `final_state` positions.
Consumers must never infer or resimulate movement from a skill or beat. The current production
carrier `encounter.qinghe.temple_thunder_guard` uses authored `topology.arena.encircle` starts
(`exit_front` player, `enemy_rear` enemies) and is the sole native movement receipt in this batch;
this content choice does not alter global movement policy. Malformed, unknown-zone,
non-adjacent, out-of-range, or actor-mismatched movement is rejected before publication.

## ADR-0016 spatial automatic battle admission（QINGHE-SPATIAL-BATTLE-V3）

> **Activation status：IMPLEMENTED CANDIDATE / ACCEPTANCE PENDING。** `encounter.qinghe.spatial_duel` /
> `topology.arena.qinghe_spatial_lane` 已由 production Town rival 的 `disturb_requested` 路由发布 v3 report，并由
> Skeleton 纯回放；legacy v1 arena / v2 report 继续服务自愿切磋与 world encounter。下述公共 schema/producer 门已经激活，
> 但不代表全部遭遇空间化。首名普通居民 carrier `encounter.qinghe.a_he_teahouse_assault` /
> `topology.arena.qinghe_east_teahouse_floor_1` 已由真实 loader/assembler、BattleSim v3 与 Skeleton transaction 激活；
> 此一人一环境落地不授权扫描其余居民或把 legacy encounter 静默升级。

### A19 second-resident content admission — activated for the explicit Shen carrier

本 ADR-0016 后续仅采用第二个显式 consumer `{npc.qinghe.shen_shuoshu,east_teahouse_floor_1}`，
完整边界与负例见 [`QINGHE_RESIDENT_VIOLENCE_A19`](../../../docs/design/QINGHE_RESIDENT_VIOLENCE_A19.md)。
新公共数据仅 `data/loadouts/shen_shuoshu.json` 与 `data/encounters/shen_shuoshu_teahouse_assault.json`：
encounter ID `encounter.qinghe.shen_shuoshu_teahouse_assault`，enemy uid `shen_shuoshu`、character/loadout
`npc.qinghe.shen_shuoshu`，stats hp72/inner0/attack7/defense4/speed10/evasion4、qi_regen0，normal/kill/空技能槽。
复用既有茶棚 v2 arena、player west[0,2]/enemy east[4,2]、不可扫荡 defeat 与 live-player assembly；
阿禾 JSON、arena/portal/partition/deployment 和自动 report producer 不改。
身份必须逐 roster/context/report 绑定，两个等数值敌人的战报不得互换。精确树
`f08ec129e75335215374081c7dac1e00e5d7be59` 已通过真实 loader/assembler/content/spatial/replay gates，故仅此 Shen carrier active。
旧精确50遭遇与仅一例单侧zero-qi fixture 已改成精确51和恰 A-He+Shen 两例，
同时保留每侧数值、所有 world-route/two-sided qi oracle；不得放宽为“至少”。无新技能、框架或 RNG stream。

### 首名普通居民 carrier 的内容锁（历史基线；A19仅新增上节精确Shen carrier）

- 唯一 consumer key 是 Skeleton-local `{npc.qinghe.a_he,east_teahouse_floor_1}`；combat 不扫描 NPC、schedule、sprite
  或显示名。新 encounter 必须是不可扫荡的 1v1 `defeat`，player 快照仍由 Main 以 live GameState/loadout 覆盖；敌方
  unit/character/loadout identity 都是既有 `npc.qinghe.a_he`，不得复制 rival、白莲或六扇门 kit。
- 阿禾的首批显式保守快照固定为
  `{hp:72,inner:0,attack:7,defense:4,speed:10,evasion:4}`、`qi_regen:0`；loadout
  `{character_id:npc.qinghe.a_he,grade:normal,stance:kill,passive_id:"",lightness_id:"",slots:[]}`，只触发既有
  `basic_attack` fallback。该数值表示无武学普通居民的 bounded gameplay carrier，不是 Lore、关系或持久 NPC stats。
- 新 arena 必须是 schema v2、东西对边部署，并把 `QingheTownLayout` 的
  `qinghe.east_teahouse/floor_1` 纵向 partition 与唯一通口投影为显式 portal/blocked/chokepoint facts；key 与坐标由
  layout-owned environment record 和单测逐字段锁死。不得加入从背景、桌椅 sprite 或碰撞纹理猜出的障碍；至少一条自然
  planned path 必须绕开 blocked partition，只有实际站上声明 use_cell 才可发布 obstacle_use/修正值。
- 新 JSON 与 consumer 同棒通过真实 loader/assembler、v3 report/replay、内容 linter 与负面门后才可把本 carrier 标为
  active。缺 content、环境投影漂移、非法部署/portal、篡改 loadout/stats、技能位移或 mixed version 必须在 resolve/RNG 前拒绝。

### 版本与兼容边界

- 空间战盘的组合版本固定为 `TacticalMapSpec.schema_version == 2`、
  `BattleSim.REPORT_SCHEMA_VERSION == 3`、movement payload `movement_schema_version == 3`。
  新空间遭遇必须三者同时满足；任何混搭（arena v1 + report v3、arena v2 + report v2、v3 report 内含 v2 move）
  原子拒绝。
- v1 arena / v2 report 保留给现有内容、fixture 与历史证据。允许独立的 legacy projector 继续消费它们，但只可
  显示已有 zone-to-zone movement；不得补 path、障碍、接触或 technique cue，也不得进入 ADR-0016 验收。
- BattleReport 不进入 canonical save，故 v2→v3 不设持久化迁移器。旧 report 不可静默升级；需要重放时必须使用
  原版本 projector 或从同一 exact-head producer 重新 resolve，并如实标注二者不是同一证据对象。
- `BattleSim.resolve` / `resolve_with` / `resolve_probe` 的函数签名、命名 `battle` RNG 流、Reducer-only mutation 与
  `outcome{}` v1 稳定投影保持不变；空间规划不新增/消费 RNG，且不得改变 identity 参数下既有 v1 arena 的 RNG cursor。
- v3 首批不接技能位移。assembler 在 resolve、任何 RNG 消费与 state mutation 前扫描本 EncounterSetup 全部可达 loadout
  的 SkillDef closure；任一 `action_type=="move"`、effect.type ∈ `move_self|move_target`，或其他声明会改变 canonical
  position 的技能/effect 都使 v3 原子 fail closed：不发布 report，输入 state 与全部命名 RNG cursor 逐位不变。该规则
  不改 legacy v1/v2 schema；非位移 attack/control/buff/heal 继续正常执行并产 technique。

### `TacticalMapSpec` v2：作者化空间，不从美术反推

v2 保留 v1 的 `id/display_name/zones/contact_edges/exit_zone/enemy_max_onfield/reinforce_zones`，并作以下有意、
fail-loud 的 schema 扩展；canonical key 顺序须在实现与 schema 中唯一登记：

- `zone` 增加 `origin:[int,int]`。既有 `width/height` 仍定义 zone-local 整数格；arena position 的唯一公开形状
  始终是 `{zone:string,cell:[int,int]}`，`origin` 只用于确定性 board projection，不改变 gameplay cell。所有 zone
  的 global rectangle `[origin.x,origin.x+width) × [origin.y,origin.y+height)` 必须两两不重叠；global coordinate
  `origin+cell` 因而一一对应，renderer 与部署边界不得各自选择另一套拼图坐标。
- 每条 `contact_edge` 在 v2 必须增加非空 `portals:[{a_cell:[int,int],b_cell:[int,int]}]`。两端分别在 a/b zone
  范围内；换算为 global coordinate 后必须严格满足
  `abs(a_global.x-b_global.x)+abs(a_global.y-b_global.y)==1`，所以成本 1 的 portal 在画面上也只跨一个四邻格，
  不允许远距视觉瞬移。portal canonical 顺序按 `(a_cell.x,a_cell.y,b_cell.x,b_cell.y)`；重复、越界、反向重复、
  global Manhattan 非 1 均由 loader/linter/assembler 拒绝。跨 zone 的连续 path 只能走声明的 portal pair。
- 新增 `deployment_bands:[{side,boundary,positions,min_opponent_distance}]`，`side` 恰为 `player|enemy` 且各恰
  一项；`boundary` ∈ `north|south|west|east`，两方必须是严格对边 `north↔south` 或 `west↔east`。令所有可通行
  arena global cells 在该轴的极值为 `axis_min/axis_max`、`axis_span=axis_max-axis_min+1`；north/west band 的每个
  position 必须恰落 `axis_min`，south/east 必须恰落 `axis_max`，所以中央带和近邻带结构上非法。`positions` 非空、
  去重、可通行。`required_separation=max(2,ceil_div(2*(axis_span-1),3))`（`ceil_div(n,d)=(n+d-1)/d` 的整数除法）；
  双方 `min_opponent_distance` 必须逐值等于 required_separation，且任意 player/enemy deployment position 按下述
  **静态 movement graph（忽略单位占位、保留全部障碍）**的最短 `total_cost` 都须 `>= required_separation`。
  所有 wave-0 起点分别属于本 side band，同一时刻的起点必须全局去重。过小、中央、同边、非对边或被障碍
  切成无路的部署原子拒绝。这才是“出生在两端”的可执行判据。
- 新增 `obstacles:[{key,zone,cell,traversal,move_cost,use_kind,use_cells,modifiers}]`：`key` 是 arena-local
  snake_case、全 spec 唯一，非全局 ID；`traversal` ∈ `blocked|costly`。blocked 的 `move_cost` 必为 0 且永不可进入；
  costly 的 `move_cost` 必须 ≥2。`use_kind` ∈ `none|cover|chokepoint`；none 时 `use_cells=[]` 且 `modifiers={}`，
  否则 use_cells 必须非空、去重、可通行、与 obstacle cell **四邻接**且同 zone；对角格不是 use_cell。
- `modifiers` 是闭集整数 DTO，仅允许 `defense_flat:int in [0,10000]`、`evasion_bp:int in [0,10000]`、
  `attack_flat:int in [0,10000]`；缺项恒为 0。`cover` 只允许 defense_flat/evasion_bp 且 attack_flat 必为 0；
  `chokepoint` 只允许 attack_flat 且另两项必为 0；至少一项须 >0。只有占据 use_cell 的**单位本人**受益：cover
  仅在其作为 defender 时生效，chokepoint 仅在其作为 attacker 时生效。同一 position 被多个 use_cells 声明、
  一个单位同时绑定多个 obstacle use、或同一 field 来自两 obstacle 均拒绝，不设内容 ID 顺序的叠层优先级。
- unit 起点、reinforce 起点、portal、deployment position、use_cell 不得与任何 obstacle cell 重合；全部 zone/position
  引用、图连通性、双方最短距离、每一 wave 的合法部署位和至少一条可接触路径由 loader/linter/assembler 三层闭合。

背景、tile、sprite、roof、碰撞纹理与视觉 z-order 都不是 `TacticalMapSpec` 输入。不得扫描像素、TileMap layer 或
Godot physics body 构造 obstacles/deployment/portals。

### 唯一路径全序与自动接触

combat authority 对每次需要接近/重新接触的 decision 计算一条有序 arena-position path：

1. **唯一邻接图是四邻接。** 同 zone 两位置只有 `abs(dx)+abs(dy)==1` 才相邻；不允许对角移动，故不存在
   corner-cutting 例外。跨 zone 只允许精确匹配一条 portal 的 `a_cell↔b_cell`，除此以外即使 global cells 相邻也
   不相邻。路径不得停在/越过 zone 外、blocked cell 或未声明 portal；除 actor 自身外，所有 alive+onfield unit 的
   当前 position 都是动态不可通行格，目标单位的 cell 也不能被 path 当终点。死亡/离场后占位在下一次 decision 前释放。
2. path 的 `positions` 含起点；起点不计成本。每条同 zone edge 的成本等于**目的格**成本：普通格/use_cell 为 1，
   costly obstacle cell 为其 move_cost；portal edge 固定为 1，且 portal 两端按 schema 不得是 obstacle。steps =
   `positions.size()-1`，total_cost 是这些 edge cost 的 checked int64 和，溢出/负值 fail closed。障碍邻接不会
   自动阻挡普通格；只有 obstacle cell 自身 traversal 和显式 use_cell 有语义。
3. planner 的 goal set 是从当前 normalized action/target/range 得到的全部未占用合法终点（对 hostile action 即能让
   目标进入该 action footprint 的位置，而不是目标本身的 occupied cell）。候选路径先按 total_cost 升序，再按
   steps 升序。
4. 仍相同时，按完整 position 序列的逐项 `(zone,cell.x,cell.y)` Unicode code-point/整数字典序取最小；unit/obstacle
   declaration order、Dictionary order、sprite 坐标和寻路实现的 open-set 稳定性均不得成为隐藏 tie-break。

本全序不得掷骰、读帧时钟或依赖 Dictionary 遍历顺序。planner 只可从 normalized setup/arena/battle state 与已声明
policy 读输入。未到 action footprint 不得因 animation 靠近而命中。

### 纯自动接近：`basic_contact` 目标、goal、完整计划与一步执行

每个 actor decision 仍先调用**现有** ActionExecutor/TargetRules，并完全保留其当前行序、槽序、条件与实际目标选择；若它
当场选出可执行 technique，就照常执行，以下 approach 不参与。只有 ActionExecutor 落到既有普通 move fallback、actor
仍存活在场且场上尚有敌人时，combat 才调用一个新而简单的 `basic_contact` approach rule。它不读取/选择 SkillDef，
不预判 condition、qi、cooldown 或未来 technique，也不调用 TargetRules。

- 敌方资格闭集：`side != actor.side && alive && onfield`，position 必须是合法 arena cell；actor 与 target 不能是同一 uid。
  为每个敌构造 basic-contact goals：未被单位占据、可通行，且在**只为终端接触检查而暂时忽略该 target 占位**时，到
  target occupied cell 恰有一条 movement-graph edge（同 zone 四邻接或声明 portal），因此 global Manhattan 必为 1；
  真正 path 仍不得进入 target cell。对每个 goal 求上节唯一 full path；无 reachable goal 的敌剔除。若无候选，fallback
  是既有 idle，不能走向非法/不可达敌人。
- 该敌的 `approach_distance` 是其最小 full path 的 `total_cost`；等价地，这是当前 movement graph 到该 occupied
  footprint 的最短距离减去所有候选共同的终端接触 edge 1。敌方选择严格按
  `(approach_distance, target_uid Unicode code-point)` 升序；canonical uid 唯一，故不需行动序、声明序或 RNG tie-break。
- 选中敌方后，其 goal/path 严格按 `(full_path.total_cost,full_path.steps,full position sequence lex)` 升序取第一条；
  goal 是 path 末端。若 decision 开始时 actor 已在某敌 basic-contact goal，ActionExecutor 应已能选择至少基础攻击，
  所以不能进入 approach；这种输入若仍产 auto_move 报告即 fail closed。
- 首批 `BattleSim.AUTO_MOVE_EDGE_BUDGET == 1`：每个纯 auto-move decision 只执行 full path 的首条 edge，**预算按
  edge 数而非 move_cost**，costly 格仍可一步进入但会在 full-path 选择中受罚。`planned_positions` 是起点到 goal 的
  完整路径；`executed_positions` 恰为起点加其前一条 edge（两项）。move 只提交 executed prefix 的终点；下一 decision
  必须从 live state 重跑 ActionExecutor，只有它仍落 move fallback 才按最新位置/占位重新选择，不缓存剩余 path。
- auto-move decision、path 与 move 以 seq 单向绑定，并共同冻结 `target_id`、`goal_position` 和唯一字面量
  `intended_action_kind:"basic_contact"`。任一值漂移、executed 不是 planned 前缀、budget 超限、move 终点不等于
  executed 终点，或同 decision 偷发 technique 均使 v3 report 原子非法；approach/path 不存在 intended_skill_id/
  target_rule/condition 字段或假设。

### 可主动取得的 cover：当前事实上的防御换位

cover 不靠“将来可能挨打”的猜测进入路径 tie-break。combat 只在上节 `basic_contact` 已选 target/普通 approach path 后，
用**当前** hp、arena 与 basic-contact goals 评估一次独立取得决定：

- `COVER_REPOSITION_HP_THRESHOLD_BP=5000`，资格判据是 `hp_max>0 && hp*10000 <= hp_max*5000`（checked int64）；
  只有 actor 当前位置存在**匹配且仍 active**的 cover use ledger 才跳过取得规则；仅仅站在 use_cell 不算 active。
- 通过上述 HP 资格后，若 actor 当前位置是一个 cover use_cell 而 matching active ledger 缺失，本 decision 固定为
  `cover_acquire`：不发 path/move/technique，紧随 decision 发
  `obstacle_use(reason:"cover_acquire",source_event_seq:decision.seq)`，用当前 cell 建 ledger，并结束本 decision。schema
  已禁止同 cell 多份 use 声明，因此无需内容顺序 tie-break。
- 否则候选是所有未占用 cover use_cell：从 actor 有 full path，且该 cell 本身属于已选 target 的 basic-contact goals。
  令普通 approach cost 为 `normal_cost`，`COVER_DETOUR_COST_MAX=2`；候选须
  `cover_path.total_cost <= normal_cost + 2`，加法 checked。它不预测敌方动作、下回合位置或期望伤害。
- 候选严格按 `(-evasion_bp,-defense_flat,cover_path.total_cost,cover_path.steps,obstacle_key,
  use_cell position lex)` 升序选一项；负号用 checked negate，两个 modifier 都来自当前 arena。命中候选则本 decision
  kind 固定为 `cover_reposition`，goal 改为该 use_cell，并按同一 `AUTO_MOVE_EDGE_BUDGET` 只执行 full cover path 前缀；
  本 decision 不发 technique/obstacle_effect。无候选才走普通 `auto_move`。
- path 报告 `planned_obstacle_use={key,use_kind:"cover",use_cell}`；只有 executed prefix 真到 use_cell 时才在 move 后
  发 `obstacle_use(reason:"cover_reposition")`。未到时只是可审计计划，不能提前获得 modifier。单位随后仍占同一
  use_cell 时，后续敌方 hostile action 的 obstacle_effect 必须引用该 use event；任何 move-away、death 或 offfield
  立即使它失效。这样“取得掩体”与“以后真被它保护”是两件分别可核验的事实。

“利用障碍”不是 renderer 自由发挥：cover acquisition 只走上述 decision；chokepoint 则仅在单位实际占据已声明
use_cell、且此前由 `deployment` 建立 active-use ledger 时，才由其后真实 hostile technique 消费；普通
auto_move 偶然踩到 use_cell 不建立用途。部署/增援若初始位置恰为 use_cell，必须紧随 deploy/reinforce 发
`obstacle_use(reason:"deployment")`；没有 use ledger 不得生效。`cover_acquire` 建立的 ledger 与其他来源相同，在其后任何
move-away、death 或 offfield 时失效；重复 acquire、错误 cell/key 或已有 matching active ledger 时再 acquire 均拒绝。
`obstacle_refs_avoided` 的唯一真值算法如下：对 spec 中每个 obstacle key 单独构造 counterfactual——只把该 obstacle
的 cell 改为普通成本 1，并删除它的 use_kind/use_cells/modifiers，其余障碍和输入逐位不变；用同一 goal set 和上述
三级路径全序重跑 planner。若实际 full path 不含该 obstacle cell，且 counterfactual 最优 `(total_cost,steps)` 严格小于实际
值，则该 key 在 avoided set，否则不在。结果按 key Unicode code-point 升序、去重。无 counterfactual path、仅最终
lex 路径不同或仅视觉上“绕着走”均不算 avoided；不得用邻接/包围框启发式虚构。

障碍 modifier 的 stage 与算术固定如下，均 checked int64、无浮点：

- cover/evasion_bp：受益者是 use_cell 上的 defender；S1 未夹取
  `base = BASE_HIT_BP + skill.accuracy_mod - _eff_stat(defender,"evasion")*EVASION_TO_BP
  + MobModifiers.surround_evasion_penalty(defender) - MobModifiers.suppression_accuracy_penalty(attacker)`，每项按
  既有 checked-int 纪律求值；`result=clampi(base-modifier,HIT_FLOOR_BP,HIT_CEIL_BP)`。唯一 rounding 是既有整数项
  本身，本步不整除；result 是该次命中掷骰的唯一阈值，不再套第二次普通 S1 clamp。
- cover/defense_flat：受益者是 use_cell 上的 defender；S3 snapshot 中
  `base=_eff_unit_field(state,ctx,defender,"flat_reduction")`，`result=checked_add(base,modifier)`，不另 rounding/clamp，
  随后作为既有 `flat_reduction` 在 S5
  mitig 之后、floor 之前扣除，S7 仍由既有 `MIN_DAMAGE` floor 兜底。
- chokepoint/attack_flat：受益者是 use_cell 上的 attacker；S3 snapshot 中
  `base=_eff_stat(state,ctx,attacker,"attack")`，`result=checked_add(base,modifier)`，不另 rounding/clamp，随后作为
  本击唯一 `eff_attack` 走既有 S5 raw→S6 fold→S7 scale/floor。

同一次 hostile action 的判定顺序是 S1 cover/evasion →（命中才进入）S3 attacker chokepoint/attack 与 defender
cover/defense；每个生效 field 各发一条 obstacle_effect，event 顺序严格 `evasion_bp → attack_flat → defense_flat`。
miss 时只可能有 evasion 事件；buff/heal/self action 不消费障碍 modifier。任何 checked overflow 原子终止 resolve，
不发布半份 report；素材/z-order 不参与 beneficiary、stage 或算术。

### `BattleReport` v3 的空间/动画事件词汇

v3 保留 v2 顶层键与稳定 `outcome{}`，并要求所有 `events[]` 具有单调 `seq:int>=0`、`turn:int>=0`、`type`。
以下 payload 是公共回放事实，键集必须精确，未知/缺失/错类型/错引用原子拒绝：

- `deploy`：`{seq,turn,type,unit_id,side,position,deployment_band_index}`。wave-0 单位在任何 decision 前各恰一条；
  position 必须与 setup 起点及对应 band 一致。reinforce 继续用既有事件，但 v3 必须同时带合法 position。
- `path`：`{seq,turn,type,decision_event_seq,decision_kind,actor,target_id,intended_action_kind,from,goal_position,
  planned_positions,executed_positions,total_cost,executed_cost,steps,executed_steps,obstacle_refs_avoided,
  planned_obstacle_use}`。decision_kind ∈ `auto_move|cover_reposition`，intended_action_kind 必须恰为 `basic_contact`；planned 是到
  goal 的完整路径，executed 是从同一起点截出的精确前缀（路径不长于 budget 时可等于 planned），两者的 cost/steps
  各自重算闭合；avoided 精确等于 full-path counterfactual truth set。`auto_move` 的 planned_obstacle_use 必为 null；
  `cover_reposition` 必为 `{key,use_kind:"cover",use_cell:goal_position}`，只表示 goal 计划。
- `move`：保留 type，但 movement payload 升为 v3：`{movement_schema_version:3,decision_event_seq,actor,from_zone,
  from_cell,to_zone,to_cell,path_event_seq}`。每次 canonical position mutation 恰对应一条在前且未消费的 path，
  from/to 必须等于 executed_positions 首尾；不得跳到 full goal 或只给未绑定终点。
- `obstacle_use`：`{seq,turn,type,actor,obstacle_key,use_kind,use_cell,reason,source_event_seq}`，reason ∈
  `deployment|cover_acquire|cover_reposition`。deployment 的 source_event_seq 指 deploy/reinforce；cover_acquire 指当前
  零移动 decision；cover_reposition 指刚执行到 use_cell 的 move。它建立唯一 active-use ledger；单位
  move-away/death/offfield 时 ledger 立即失效，renderer 不得续用。
- `contact`：`{seq,turn,type,decision_event_seq,actor,target,actor_position,target_position,range,reason,
  prior_contact_event_seq}`，reason ∈ `initial_in_range|entered_range|reentered_range|maintained_in_range|aoe_covered`。
  每个 hostile target 在 technique 前都为**当前 decision 新发一条** contact，technique 只引用这条新事件。directional
  contact ledger key 是 `{actor,target}`；latest contact 仅当双方仍 alive+onfield、从该事件后双方均无 position update，
  且 live target 仍在本 decision 由 ActionExecutor **实际选中 technique** 的 footprint 时有效。turn change、cooldown tick
  与上一击本身不使其失效。
  reason 的唯一优先判定是：latest 有效→maintained（prior=latest seq）；否则存在 latest 但已失效且当前重新合法→
  reentered（prior=latest seq）；否则本 decision path/move 以该 target 为 primary→entered（prior=null）；否则 target 是
  当前 AoE secondary→aoe_covered（prior=null）；否则部署后原地首次合法→initial（prior=null）。因此普通连续攻击产生
  可审计的 maintained 链；position update 后不能伪称 maintained。self/ally buff/heal 不产 contact。
- `technique`：`{seq,turn,type,decision_event_seq,actor,action_kind,skill_id,target_ids,contact_event_seqs,
  animation_cue}`。每个选择 basic attack 或 SkillDef 并真正执行的 decision **恰一条** technique；只有未选择 SkillDef
  的 `auto_move|cover_reposition|cover_acquire|idle` 没有 technique，legacy flee 不进入 v3 空间 admission。v3 不允许 position-mutating SkillDef 通过
  admission，故 `action_kind` 闭集是 `basic_attack|skill_attack|control|buff|heal`；基础攻击 skill_id=null，
  其余必须是 normalized skill id。`target_ids` 是 executor 真正逐个结算的非空列表，按 battle order rank、再 uid
  升序形成严格全序：single 恰 1，AoE 恰等于全部受影响单位，self buff 恰 `[actor]`，multi-target buff/heal 保留
  全部目标而非压成一个 target。`contact_event_seqs` 与 target_ids 等长；hostile 项引用本 decision 前的 contact，
  self/ally 项为 null。所有由该 action 产生的 hit/miss/damage/status/shield/buff_used 等事件必须增加同一
  `technique_event_seq`，从而一个 AoE/buff action 仍只有一个 technique、多个有序结果。
- `obstacle_effect`：`{seq,turn,type,decision_event_seq,technique_event_seq,actor,target,beneficiary,
  obstacle_key,use_kind,position,obstacle_use_event_seq,field,base,modifier,result}`。obstacle_use_event_seq 必须引用
  beneficiary 当前仍有效的 active-use ledger；field ∈ `defense_flat|evasion_bp|attack_flat`；
  beneficiary、base/result、event order 必须按上节唯一公式闭合。一个 modifier
  一条事件；未生效不得发，发了却未进入结算也拒绝。

既有 `decision/hit/miss/damage/death/status/.../result` 事件仍由 combat 产生。v3 decision 本身必须先有 seq，且
path/move/contact/technique 均以 `decision_event_seq` 反向绑定；v3 projector 需证明
`decision→path?→move?→obstacle_use?→contact?→technique→hit/miss/effect` 的引用、budget/prefix、active-use/contact
ledger、target cardinality 与顺序合法；无 path/move 的 `decision→obstacle_use` 只允许上述零移动 cover_acquire。
initial-in-range、maintained-in-range、self buff/heal 可以无 path/move，但仍须 technique；hostile target 不得缺 contact。
v3 首批只有 auto_move/cover_reposition path 可以无 technique，不发布位置变更型 flee/其他 reposition path。动画结束、
粒子或 tween 不可反向产 gameplay event。

canonical target、goal、完整 path 与 `obstacle_refs_avoided` 的最优性由 combat producer 在 report 发布前使用同一纯
planner 原子复验；失败时不得发布 report、mutate state 或消费额外 RNG。Skeleton consumer 只验证已发布事实的 schema、
引用、逐 edge/portal 合法性、成本算术、planned/executed prefix 与 ledger 闭合，**不得**调用 `best_path`、AI 或任何
planner 重算最优 target/path/counterfactual avoided set。producer targeted tests 与 pre-publication validator 才是这些
canonical 选择的唯一验真面；renderer/replay 不成为第二个模拟器。

v3 canonical position mutation 的闭集只有：`deploy/reinforce.position` 初始化/入场，或由 `auto_move|cover_reposition`
path 精确绑定的 move。technique、hit/effect/status、animation cue 与 obstacle_effect 均不得改 position；任何额外位置
更新、`skill_move` action/event 或 move_self/move_target 结果使整份 report 在发布前非法，且 producer 必须证明失败时
state/RNG identity。

### animation cue 的生产边界

cue 的**唯一 producer source 现在锁定为 `SkillDef` schema v2 的必填 `animation_cue:string`**。token 必须匹配
`^[a-z][a-z0-9_]*$`，是 combat-local presentation vocabulary、非全局 ID/tag/save field；`basic_attack` 为
`BattleSim.BASIC_ATTACK_ANIMATION_CUE` 保留值，SkillDef 禁用。`data/schemas/skill_def.schema.json` 与 GDScript loader 必须
按 schema_version 条件同步：v1 不含该键，只能进入 legacy report v2；v2 必须精确含该键，才能被 spatial encounter/
report v3 装配。content linter 专用规则 R10（保留既有 R8 反向覆盖） 扫全部 SkillDef v2，要求 animation_cue 非空、合法、全局互异；并对**每个
引用 TacticalMapSpec v2 的 EncounterSetup** 遍历全部 wave unit/loadout slot，要求可达 SkillDef 全是 v2。该结构判据
不依赖 skeleton 的产品菜单或 asset manifest；不得再建 skill→cue manifest 或 skeleton fallback。

A184保留R10对全部SkillDef v2和全部spatial EncounterSetup wave/slot的机械校验。A11新增的精确七cue语料与两个production carrier测试作为补充，不能代替或缩小R10范围；两技能去除schema_version/animation_cue后gameplay字段必须保持原值。

A11 的精确增量是 `skill.fist.leiyin_quan → fist_thunder_pulse` 与
`skill.blade.benlei_dao → blade_thunder_strike`。因此 `npc.qinghe.chen_yu.control` 与
`npc.qinghe.chen_yu.oneshot` 在两个 production spatial carrier 上均可进入 v3；
`npc.qinghe.chen_yu.breakout_focus` 仍因 `stance=breakout` 缺少已定案的 spatial escape 语义而在 RNG/state 前拒绝。
后者必须另立 ADR/版本化 contract，不得靠改名、降级 report 或放宽 admission 偷渡。

- cue 只描述 `locomotion/basic_attack/<skill-specific>/hit/down` 的语义动画，不含数值、targeting 或碰撞规则；
- 每个 admitted production encounter（含 wave/reinforcement）可达的每个 skill 与基础攻击都必须有非空、互异且可由
  skeleton asset manifest 解析的 cue；
- 缺 cue、未知 cue、sprite sheet/帧范围不闭合时 replay fail closed 或明确进入不可验收 engineering placeholder，
  不得静默退回同一通用攻击并报告 PASS；
- 替换素材不改变 BattleReport、StateHash 或 RNG cursor。

### consumer、负面门与停止线

唯一首批 consumer 是 skeleton 的纯 `SkeletonBattleReplay/SkeletonBattleView` 与 `battle_screen` 表现层；它们只能
投影 v3 事实。必须提供 targeted tests：对边 boundary band + span separation；中央/近邻/同边反例；四邻接与禁止对角/
corner-cutting；portal global Manhattan 恰 1 与远距 portal 反例；同 seed path 逐位一致；blocked 绕行；costly 目的格成本；
counterfactual avoided set；ActionExecutor 有 technique 时 approach 不运行、无 technique 时 basic_contact 距离/uid strict
target tie、range-1 goal、完整 planned path、一步 executed prefix、重规划与事件绑定；低血 cover_reposition 选择/拒绝/
多回合取得、站在 use_cell 无 ledger 的零移动 cover_acquire、重复 acquire 拒绝、active-use invalidation 和随后 beneficiary effect；
chokepoint beneficiary、stage、field precedence 与逐字段算术；initial/entered/reentered/maintained/AoE contact 及连续攻击
prior 链；single/AoE/
self-buff/multi-target-buff 恰一 technique 与引用闭包；SkillDef v2 cue R10 唯一性；consecutive move/final_state 闭合；
v3 encounter closure 含 action_type move、move_self 或 move_target 时在 RNG/state 前 fail closed；伪 skill_move event/
technique/position update 负例；
v1/v2 legacy 隔离；以及所有 malformed/mixed-version/无路径/越界/跳 portal/假 avoid/假 obstacle_effect/半份 action/
renderer resimulation 负例。全量 combat tests、content linter、Node-free core/sim 和 RNG cursor identity 门必须同绿。

停止线：本合同不授权手动战中命令、动态 navmesh/physics 寻路、破坏/推动/攀爬障碍、浮点路径成本、新 RNG 流、
从美术反推规则、通用 procedural arena 或 renderer 结算。需要任一项时必须另立 ADR 与版本。


### A179 数值与拒绝边界

- v2 地图端点、带间跨度与路径累计费用必须可用 int64 精确表示。`path_cost` 对不可表示累计值返回 `-1`；producer 与 replay 必须独立拒绝负费用，不能因为声明值也是 `-1` 就通过。`best_path` 只比较可表示费用的候选，跳过无法表示的延伸；没有可表示路径时返回空路径，与现有不可通行路径一样不发布移动。
- 半血判断使用整数除法的精确边界；障碍命中修正先比较 clamp 边界再减法，attack/defense 加法先检测溢出。非法路径/选择证书或障碍数值失败终止本次推演并返回既有空错误 report，不发布部分 outcome。运行中失败的 probe 保留实际已消费 cursor；只有准入前拒绝才保证 cursor 为零。
