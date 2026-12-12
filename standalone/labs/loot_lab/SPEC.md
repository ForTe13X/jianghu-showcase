# loot_lab SPEC

> 设计权威：PROJECT_CHARTER 支柱三「Loot/Buildcraft」（掉落/装备/功法/build/farm）+ 十条铁律（尤「farm 不是堆数字 / 靠控制特效词条取胜」）+ 核心乐趣验证 + 非目标；FEASIBILITY §五「砍价版支柱三」（30 装备 / 20 功法 / 5 build 数量目标）；docs/design/COMBAT_DESIGN §2「武学成长 = SkillDef 数据 patch，combat 只认成品」；docs/BACKLOG.md §0.5「build 哲学（顶层宪法）」（单机制自带硬弱点 / 威力靠跨源乘法 / LoadoutDef 战前可切）；phase0 §10 module `loot` + 掉落三途 + P0 ItemDef `base_modifiers`（attack+8/speed−1 同口径）。
> 定位：砍价版**支柱三**——「装备 + 功法 + build + farm」里的**掉落/持有/装备喂进 build** 内核。让 world_tile_lab 已存在但零消费者的 5 处 tile `loot_tables` 引用（+ core 首日预留、零生产消费者的 `loot` RngService 流）真正**有输出源**——避免 FEASIBILITY 警告的「每个模块很酷但拼不起来」，同 crime_law_lab 让 `law_heat` 有输入源的精神。

## 目标（一句话）

用 core 的确定性地基（WorldDelta/Reducer/StateHash/RngService `loot` 流现成）实现**物品掉落 → 持有 → 装备喂进 build** 的确定性内核：掉落掷骰走 `loot` 命名流、持有/装备状态经 `WorldDelta → Reducer.apply`、指纹 `StateHash`、数值全整数（万分比/定值）——**headless 可复现**，同 combat_lab/world_tile_lab/crime_law_lab 一样先证明确定性内核，再接 skeleton/combat。装备的「影响力」在**进 `EncounterSetup` 之前**由 `LtBuildAssembler` 展开进 `CharacterState`（stats 叠加 + statuses 追加），BattleAssembler 逐行不变 → **combat 零改动、硬约束 #5 零跨 lab import**。

## 为什么这个支柱

- **让预留的 loot 地基活起来**：core `loot` 流是 `STREAM_NAMES[4]`（首日预留、per-stream 隔离、**零生产消费者**）；world_tile_lab 的 5 处 tile `loot_tables[]` 值（`loot.qinghe.*`）是**悬空 data 引用**（R2 当前 SKIP，零 GDScript 消费者）。loot_lab 是它们的第一个**真实输出源**——掉落掷骰消费 `loot` 流、掉表引用被真校验。
- **build 的「威力从哪来」**：combat_lab 已就位「一切输入在 EncounterSetup 内」的装配面（`_unit_state` 读 `character.stats` :140-143、`_status_maps` 读 `character.statuses` :163-176），poyao_jue/beishui_jue 已证「授予永久 self-status = 零新机制的加成通道」——全部是为「装备/词条喂 build」预留的零件，但**目前没有系统去产装备、去把装备烘焙进 CharacterState**。loot_lab 供给「掉装备 → 换 build → 打更强的怪 → 掉更好的装备」这个核心循环的物品侧。
- **核心乐趣验证的骨架**（CHARTER 核心乐趣 / §0.5 build 宪法）：换 build 是玩法、farm 服务 build 而非堆数字——本 lab 是「装备作为跨源乘法因子之一」那半的确定性载体，受 §0.5 build 宪法约束（见「关键设计决策 #4」+「机制验收」的装备版收口门）。

## 范围

**首版做**（L 系列，纯掉落/持有/装备内核，全 headless）：
- **LtItemDef**（`item.*` 装备/物品目录，纯数据 + fail-loud loader + schema + drift 门，同 CrimeDef/WorldTileState/SkillDef 风格）——统一物品条目，七品类经 `item_type` 字段区分（非独立七类型）：`stat_mods`（flat int 属性）/ `grant_status_ids`（`status.*` 词条本体）/ `grant_skill_ids`·`learn_skill_id`（`skill.*` **v1 惰性台账**，见「已知缺口」）/ `base_value`（内在量纲参考，**非市场价**）/ `tags`（**economy 域**）。
- **LtLootTableDef**（`loot.*` 掉表，纯数据 + schema + drift 门）——`entries[]{item_id, weight}` + `roll_count` + `guaranteed[]`（掉落三途取「随机 + 保底」两途）。
- **LtInventory**（GameState 顶层 `inventory` 子树的形状 + 归一化/校验）——`owned`（计数 map）/ `equipped`（**固定槽集预播空串**）/ `learned_skills`（已参悟功法**台账**）。
- **LtLootLedger（掉落/装备结算）**：`grant`/`equip`/`unequip`/`learn` → **只产 `Array[WorldDelta]` 不 mutate**（同 CrimeLedger/WorldTick 纪律），经 core `Reducer.apply` 施加。
- **LtLootSystem（掷骰）**：`roll(table, rng) -> LootReport`——**唯一 RNG 消费点**，走 `rng.stream("loot").pick_weighted`（内做 `{value, weight}` 适配）+ 中性守卫（空表/0 抽在触 rng 前短路）。
- **LtBuildAssembler（装备→build 桥）**：`augment(character, inventory, items) -> Dictionary`——把已装备物品的 stat_mods 叠进 `character.stats`（夹取到 provisional stat cap）+ grant_status merge 进 `character.statuses`（**每战一次的投影，永不回写持久 GameState**）。
- **30 装备 + 功法秘籍 items + 5 farm 点 `loot.*` 表**（seed 内容，填 5 处 tile 悬空引用）+ **`--lootsim` 确定性 harness + 装备版收口门**（确定性双跑 + 掉率分布 + 装备 build 多样性断言 + 成对正负词条门）。
- **新世界屏「搜刮」动作**（L9 skeleton 集成侧）：世界屏加搜刮按钮/信号 + roll→ledger→reducer 接线 + 中文文案进 const 表（遵 skeleton CLAUDE 缺字门纪律）。

**首版不做 / 冻结**（不设计假设性未来，同 charter 冻结项 + crime_law_lab 冻结克制）：
- **功法参战**（`grant_skill_ids`/`learn_skill_id`/`learned_skills` → **进战斗**）——**递延 L11**。战斗招式全来自 LoadoutDef（`loadout_id` 磁盘加载），EncounterSetup 无内联 loadout、CharacterState 装不下招式（`encounter_setup.gd:228` unit 只带 loadout_id，`battle_sim.gd:115` 内部 `load_libs` 读盘）→ 需运行时 loadout 组装（`resolve_with` 注入 libs + LoadoutDef 入 skeleton 白名单 + Main/屏双 resolve 对账 + SLOT_MAX=4 槽上限策略 + 追捕 `breakout_focus` 覆盖交互）。**v1 里 `learned_skills`/`grant_skill_ids` 只是惰性台账字段**（能掉、能记、能存盘，**不进战斗**）——见「已知缺口」。
- **per-item 控制词条**（15% 击晕式「命中给敌挂 status」）——**v1 不做**。控制施敌只经 `SkillDef.effects[].apply_status`（整招，`battle_sim.gd:761`），status 侧无攻击侧「on-hit 给目标挂 status」字段 → per-item 控制需改 combat（加 StatusDef 攻击侧字段 = 破零改动）或走整招（grant_skill = 递延 L11）。故**v1 明确不完整交付「控制词条取胜」**（C8.2 vision）：v1 装备价值只走真·零改动的 stat_mods + grant_status 两通道，控制取胜靠功法（学到的整招控制 skill）但功法参战递延 L11——记「已知缺口」+ 决策留待。
- **战后掉落 + Busting Rank 品质**（打 boss 掉装备 + 稀有首杀绑手动）——**递延 L10**。需改 combat CONTRACT（加 `LootRelevantEvents`/`LootEligibility` 中介，硬约束 #5 跨 lab CONTRACT 变更），gate 在 v1 内核绿后。
- **LLM 生成物品/表/数值**（ADR-0004 红线，禁）。
- **市场价格/销赃/黑市抵押**（Economy lab）；`base_value` 只作内在参考量纲，价格公式不在本 lab。
- **NPC 关系/送礼刷条**（Relationship lab，冻结）；**装备损耗/durability**（vision 但递延）；**参悟点/残页合成**（掉落三途的转化管线只留最小「保底兑换」，其余递延）；**crime 搜身产赃物**（不扩 `ClCrimeDef`，冻结）。
- **BuildDef 打包类型 / build 库临阵选型 UI**（§0.5「养 build 库临阵选型」是未来）；v1 build = `LoadoutDef` + `inventory.equipped` 的组合，5 代表 build 用 fixture 表达喂 sim。
- **轻功实装**：`lightness_id`/`light.*` 现无消费者、无内容；v1「20 功法」**只算 skill+mindlaw**，不含轻功；轻功结算层归 STATUS「下次建议」，不在本 lab 立项内补。
- **依赖 T3 战斗机制**（势/consume_status/合击/参悟变体已 ROADMAP 冻结）——词条不得依赖链式 combo/合击。

## 关键设计决策（立项拍板 / 标注留待）

### 决策 #1：装备如何改 build——v1 只走两条真·零改动 combat 的通道（**已拍板，对抗验证 5a/F1 修订后收窄**）

装备 = 独立 `LtItemDef` 内容层（结构清晰、对接掉表），「影响力」经 `LtBuildAssembler` 在**进 setup 前**烘焙进 CharacterState：
- **① `stat_mods`（flat int）→ `CharacterState.stats`**：`_unit_state` 直接读 `int(stats["attack"/...])`（:140-143）——预烘焙即生效，combat 逐行不动。
- **② `grant_status_ids`（`status.*`）→ `CharacterState.statuses`**：现有 `_status_maps` 战前 buff 通道（:167）。**限定承载**——攻击侧 on-hit「双载体」词条（crit/pen/lifesteal/qi_steal，佩戴者所有攻击生效）+ 防御侧包（resists/reflect/damage_taken 等 bearer 单载体 buff）+ 自身 stat buff。
- 理由：combat CONTRACT「一切输入必须在 EncounterSetup 内」+ 硬约束 #5 禁 import → 必须预展开、combat 零改动。poyao_jue/beishui_jue（`on_battle_start` apply 永久 self-buff）已证「授予永久 status = 零新机制加成通道」。**招式（第三通道）不成立**——见「已知缺口」+ 决策 #6。拒 Path B（装备内嵌 loadout — 违 §0.5「养 build 库临阵选型」、复用性差）。

### 决策 #2：功法 = skill（同物，v1 只做获取+台账，**已拍板；参战递延 L11**）

「20 功法」不新建类型 = 复用 combat `SkillDef`/`MindlawDef`（现有 ~24 份已近规模）；秘籍 = `item_type:manual` 的 `item.*`，参悟习得写入 `inventory.learned_skills`。**但 v1 只交付「获取与台账」**（能掉、能记、能存盘），功法**参战**递延 L11（见「已知缺口」P1）。
- 理由：COMBAT §2「武学成长 = SkillDef 数据 patch，combat 只认成品」+ FEAS 计数目标。轻功因断链（无消费者/无内容）v1 不计入功法。L7 的「20 功法」须**排除敌方专用招**（pudao_kan/pao_wang/qinna 等），列玩家可用清单。

### 决策 #3：Inventory 落点 = GameState 顶层 `inventory` 子树（**已拍板**）

状态形状类 `LtInventory` 在 loot_lab，skeleton 集成棒（L9）挂 GameState 顶层（同 crime `wanted`、`current_day`/`player_tile` 先例），Reducer-only + canonical + is_valid。
- 理由：干净的 reducer op + StateHash + 存盘；`character.equipped_items`（core 空槽）是战斗 CharacterState 非持久 GameState，不复用作背包（它是「装备展开的产物」不是「持有的源」）。

### 决策 #4：装备是新威力来源，受 §0.5 build 宪法约束（**已拍板，对抗验证 F2 补门**）

装备是一个**新的威力来源机制**，理应受 BACKLOG §0.5 顶层宪法约束（①单机制必自带硬弱点 ②威力靠跨源乘法交叉 ③LoadoutDef 战前可切）。L8 `--lootsim` harness 除确定性外，补**装备版收口门**（详见「机制验收」）：rarity≥rare 的攻击词条须带 stat_mods 负项或 self-debuff status（成对，参照 poyao/beishui 先例）+「装备 build 多样性」断言（5 代表 build 任一在劣势格 win+escape 比优势格低 ≥20pp）+ 每装备 session 答「内生弱点/失效格」。

### 决策 #5：augment = 每战投影，非 mutate（**已拍板，对抗验证 1c/C 修订**）

`LtBuildAssembler.augment` 是**每战一次的投影**，只在 setup 副本上算，**永不回写 `GameState.player.stats`**（持久层永远存基础未装备 stats，每战重新展开）——照 `skeleton_lab/world_encounter.gd:96-113` 的 `to_dict()` 副本 + `.duplicate()` 安全范式。写进 CONTRACT + L6 硬纪律。

### 决策 #6：stat 上界（**留用户/推动 core**）

装备叠 stat_mods 溢出风险：core Stats 无上界（CONTRACT 递延项）；combat 侧另有 schema 上界（power≤10000、stat_mods |v|≤10000）+ fold clamp。v1 由 `LtBuildAssembler` 自定 **provisional stat cap** 夹取（L8 调参，**只夹 stat_mods 通道**——grant_status 承载的 status stat_mods 在 combat 运行时叠加、绕过 loot cap，故通道纪律 P4：纯定值属性只走 stat_mods、grant_status 只承载控制/dot/crit/pen 非纯属性词条）。**不改 core**。
- 留待：是否推动 core 补 Stats 上界（本 lab session 不改 core，cap 选值须与 combat 既有界协调，勿引入双权威隐性旋钮），记 STATUS「下次建议」。

## 核心乐趣接法（接 skeleton/combat 后）

- **换 build 是玩法**：farm 点掉不同 `item_type`/词条的装备 → `inventory.equipped` 切换 → `LtBuildAssembler` 每战重新展开 → 同一角色在不同 build 下打出不同流派（控制/毒拖/爆发/吸血/背水），5 代表 build 用 fixture 表达喂 `--lootsim`。
- **farm 服务 build 而非堆数字**：装备是跨源乘法因子之一（§0.5 律②），受装备版收口门约束——单件装备自带内生弱点、无单一装备套通吃四轴矩阵；「刷地点 → 换 build → 打更强的怪」的循环里，玩家做的是搭配决策不是数字累加。

## 已知缺口（v1 明确不完整，记 SPEC + STATUS）

- **P1 功法参战递延 L11（最大缺口）**：装备的「三条既有通道」只有 **2/3 成立**——stat/status 真零改动，**招式（技能）通道不存在零改动路径**。战斗单位招式全来自 `LoadoutDef`（`loadout_id` 磁盘加载），EncounterSetup/CharacterState/unit 无「运行时授予招式」字段。`grant_skill_ids`/`learned_skills` 想真正在战斗生效必须做**运行时 loadout 组装**（`resolve_with(...,libs,...)` patch `libs.loadouts[player_id]`），代价 = skeleton 从 `resolve` 切到 `resolve_with`+`load_libs`+`load_arena` + 构造/patch `LoadoutDef`（敲 class_name → check_lab_boundary 需加白名单 + 同步 skeleton CONTRACT/CLAUDE）+ Main/屏双 resolve 都注入同一 libs（触 ADR-0005「屏=纯回放 from setup+seed」）+ SLOT_MAX=4 槽上限策略 + 追捕 `breakout_focus` 覆盖交互。**v1 里 `learned_skills`/`grant_skill_ids` 是惰性台账**（能掉/能记/能存盘，进不了战斗）。决策 #2「20 功法获取路径」在 v1 内核里对战斗**零效果**——诚实框定，不让「20 功法」背书一个 v1 里对战斗无效的台账。
- **P2 控制词条取胜 v1 不完整**：C8.2 vision「打赢多敌靠控制特效词条（眩晕/致残/减速/中毒）」——v1 装备只能走 stat/status 两通道，per-item 控制词条（命中给敌挂 status）无零改动路径（见范围·冻结）；控制取胜靠功法（整招控制 skill）但功法参战递延 L11。故 **v1 明确不完整交付「控制词条取胜」**，决策留待（是否为控制词条改 combat 加攻击侧 StatusDef 字段，还是等 L11 功法参战）。
- **stat cap 待推 core**（决策 #6）；**战后掉落递延 L10**（打 boss 掉装备是支柱头号叙事，v1 靠 farm 点掉落支撑核心循环，boss 战只需吐 `LootEligibility` 门槛，符合 COMBAT:197；若用户要 v1 战后掉落，L10 提前进内核并接受 combat CONTRACT 破坏性变更成本）。

## 机制验收（headless 可判定）

- **LtItemDef/LtLootTableDef round-trip**：`from_dict → to_dict` 稳定，全整数（万分比/定值），fail-loud 守卫（未知键/负值/超界/坏枚举 reject 非 clamp，同 WorldTileState 纪律）；`item.tags` 属 **economy 域**（R3，**单域锁定** — 见 CONTRACT 通道纪律）；`item_type`/`equip_slot`/`rarity` ∈ loot_registry 闭集；`entries[].weight > 0`（R4）。
- **LtLootSystem 确定性**：同 table + 同 rng 游标 → 同 LootReport；唯一走 `loot` 流；空表/`roll_count==0` 在触 rng 前短路（游标零漂移，同 crime cursor 纪律 + memory「degenerate 抽取不消费 state」）；掉表基数变更即需重录 golden（L8 告警，同 combat 铁则③）。
- **LtLootLedger 确定性**：同 state + 同事件 → 同 WorldDelta 序列；`grant` 用 **op:add** 累加（重复同款掉落 +N 正确）；`equip`/`unequip` 走固定槽 op:set（腾空 = set 槽→""，规避 Reducer 无删键 op）；只产 delta 不 mutate（deep-copy 校验）；fail-loud 三值（null/[]/非空数组，同 crime）。
- **LtInventory 守形**：`is_valid` 要求 canonical（TYPE_INT 计数、String 键、固定槽集允许空串 ""、~~`owned` 值 ≥1~~ **`owned` 值 ≥0**、`learned_skills` 去重）；`new_empty` 预播固定槽空串 + 空 owned + 空 learned_skills。
  - **⚠️ 订正（D-4a，2026-07-26，`2d989dc`；本行 2026-07-29 补记，保留原文存证）**：`owned` 计数下界由 **1 放宽到 0**（`inventory.gd` 现为 `int(owned_d[ik]) < 0` 才拒，`_owned_map` 同）。**0 = `consume` 用掉最后一个之后的墓碑键**（Reducer 无删键 op，不改 core，同 `unequip` 用空串腾空槽）。
  - **下界留 1 是静默死锁**：0 计数使 `is_valid` 不过 → `LtLootLedger._inventory_or_null` 对之后**每一次** grant/equip/learn/consume 全部 fail-loud，而 `SkeletonGameState.is_valid` 委托它 → **用光最后一瓶药即永久毒死整个存档**。**负计数仍非法**（那是 `consume` 漏下界守卫的唯一症状）。**语义推论：判「持有」一律 `count >= 1` 不是 `has(key)`**。详见 CONTRACT「LtInventory」+「恢复通道」段与 STATUS D-4a。
  - **⛔ 不要照本行原文把下界装回 1**（STATUS「不要做」已立此禁令）。**守着它的钉子**（真要改，会看见红）：`test_inventory.gd` 的 `test_is_valid_accepts_owned_zero_tombstone` 与 `test_owned_zero_count_accepted_as_tombstone`、`test_loot_ledger.gd` 的 `test_consume_last_one_leaves_zero_count_not_a_deleted_key` 与 `test_inventory_still_usable_after_count_hits_zero`（后者第 396 行自注「把 `is_valid` 的 owned 下界改回 1 → 本条转红」，是这条下界的显式变异钉）。
  - ⚠️ **纪律（本条的教训）**：**未声明的保守边界会腐烂成错误边界。** `≥1` 当初是**保守**的（更严的守形门看着永远更安全），实现放宽之后它就变成**错误**的——而 SPEC 是「验收判据」这一层，**照它重推一遍校验器就会把那个毁存档的 bug 重新引入**。硬约束 #5 只强制同步 CONTRACT，所以这一处漂移三天没有任何门会红：**SPEC 里凡是复述实现当前行为的句子，改实现时必须一起改，或者一开始就别写进验收判据。**
- **LtBuildAssembler 投影纪律**：`augment` 只在 setup 副本上算、**永不回写持久 stats**（决策 #5）；stat_mods 叠加后夹取到 provisional cap；grant_status **按 status_id merge stacks 不重复 append**（对上 `battle_assembler.gd:170` 重复 status_id fail-loud）；**只造 raw Dictionary、不引任何 combat class_name**（StatusEffect canonical dict 字面构造，保 loot_lab→combat 零 import，L6 硬纪律）。
- **装备版收口门（§0.5，L8）**：(a) rarity≥rare 的攻击词条须带 stat_mods 负项或 self-debuff status（成对，参照 poyao/beishui）；(b)「装备 build 多样性」断言（5 代表 build 任一在劣势格 win+escape 比优势格低 ≥20pp，无单一装备套通吃）；(c) 每装备 session 答「内生弱点/失效格」。
- **content linter**：item/loot seed 的引用（`entries[].item_id → item`、`guaranteed[] → item`、`learn_skill_id`/`grant_skill_ids → skill`、`grant_status_ids → status`）可查；`item.tags → economy` R3、`item_type`/`equip_slot`/`rarity → loot_registry` R5；重跑翻 5 处 tile `loot_tables → loot` R2 SKIP → 真校验。

## 依赖与被依赖

依赖 core：WorldDelta / Reducer / StateHash / RngService（`loot` 流，**首日已在白名单、无需改 core**）/ CoreNum。
依赖 combat 内容布局（**经 data/*.json 公共面读，不 import combat loader class**）：`skill.*`（功法秘籍引用）/ `status.*`（词条引用）——同 skeleton 读 combat data/encounters 的惯例；`LtBuildAssembler` 产的 StatusEffect canonical dict 形状是与 combat 的**隐藏交换面**（combat 若改 StatusEffect 形状，loot_lab 静默产坏 status），L6 用「round-trip against 真 StatusEffect」测试钉死形状（不 import，只在测试里比对）。
依赖 world_tile_lab（**经 GameState dict 读字段**）：tile `loot_tables[]` 的 `loot.*` 引用（读 + 掷骰产 loot）。
产出：LtItemDef / LtLootTableDef / LtInventory / LtLootLedger / LtLootSystem / LtBuildAssembler + 30 装备/功法秘籍/5 farm 表 seed 内容 + `--lootsim` harness。消费方：skeleton（搜刮动作 + 背包/装备面板 + build 桥，L9）、future economy（消费 `base_value`）、future combat（`LootEligibility` 战后掉落，L10）。
