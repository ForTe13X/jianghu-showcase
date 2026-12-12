# loot_lab CONTRACT

## Explicit owned lightness catalog and one-use study

`LtRichBuildCatalogV2.load_v2()` (also `load()`) explicitly extends a freshly
loaded rich V1 catalog with the typed `item.manual.zhuifeng_zong` definition.
`parse_v2(raw,base_catalog)` clones definitions and returns the existing rich
catalog result shape; the default V1 path, catalog bytes and result/hash remain
unchanged. `study_profile(catalog,manual_id)` returns a detached
`{kind:"skill",id:"skill.lightness.zhuifeng_zong"}` only for this new manual.
Definition availability grants neither the item nor skill ownership.

`LtInventoryStudyV2.plan_study_once(before_inventory,manual_id,catalog)` composes
the owning public inventory ledger learn and take plans, returning a detached
`{ok,pre_inventory_hash,inventory_after,receipt,...}` candidate. Successful study
consumes exactly one owned new manual and adds its learned skill atomically when
the owning World reducer commits the candidate; already-learned or missing-book
requests refuse without consumption. It has no disk, World, RNG or pickup
authority. Existing generic manual study semantics remain unchanged. The
physical once-only acquisition and explicit V2 martial selection are owned by
their World/build consumers, not this catalog or view.

## Source-authorized legacy rich projection (2026-10-16)

`LtBuildAssembler.augment_projection(character,effective_stats,grant_status_ids)` returns a deep copied raw CharacterState dictionary or fail-loud `null`. It copies the complete seven nonnegative integer core Stats fields exactly, without a second clamp, equipment calculation or resource ceiling; core Stats continues to admit its existing integer range. It requires canonical unique status records and nonempty String grant identities using the existing core status grammar, refuses stack overflow, and reuses this owner's existing `_merge_status` semantics (one added stack per grant, permanent duration wins, existing source preserved). It imports no combat or StatusEffect class and grants no ownership or source authority. The caller independently admits actual sources and the complete consumer setup still passes `EncounterSetup.from_dict`.

`game/build/rich_legacy_battle_adapter.gd` consumes this public operation after actual rich ownership and `JianghuBuildResolver.legacy_compatibility` admission. Its `assemble(state,template,player_override={}) -> {ok,setup,diagnostic}` injects resolved current stats into the existing WorldEncounter assembly with empty inventory, then merges actual granted statuses and validates the complete setup. Unsupported martial configurations or preserved presets refuse before battle allocation/RNG. Overrides preserve the exact current base stats and contain only stats/loadout_id; the sole different loadout is the existing breakout kit on an exact independently reloaded actual template reached from `ClLawSim.TIER_PURSUIT_ENC`. No display count projection, alternative preset, changed pursuit carrier, reducer, save writer or RNG is involved. Focused source/fixture tests are authored in `test_rich_legacy_battle_adapter.gd`; engine/ordinary-input evidence remains owned by integration.

## Finite hex-region pantry (2026-10-14)

`loot.qinghe.farmland_provisions` is an authored, guaranteed two-shaobing conversion available only from the new Eastern Fields and South Fields source records under `world_tile_lab/data/hex_tiles`. It uses the existing `item.consumable.qinghe_shaobing` effects and inventory/consume/save APIs, with no initial grant, new item, RNG stream or save shape. Its empty weighted pool and roll count0 consume no random draws; the existing scavenge consumer may instantiate/serialize the existing loot stream at its derived initial cursor.

The skeleton consumer selects this recipe only for those explicit hex-profile tiles while saved grain is positive. Its existing resource plan drains one unit of each positive pool, including grain; every local gathering POI shares the parent tile's cooldown ledger. Exhausted grain refuses the food recipe even if cloth remains. Existing scavenge advances no day and spends no satiety; eating is a separate saved action. The two authored sources have nonrenewing finite grain capacities. Existing seven tiles and ordinary loot tables retain their prior source rules.

This finite source is the one scoped exception to R9's general restorative-guarantee restriction below. The item schema declares the exact loot/item pair, exact two source IDs, stock/capacity/renewal fields and maximum two references. The checker allows it only when all actual referrers equal that declared set, stock/capacity are positive bounded integers and renewal is0. Other restorative items, tables, undeclared/unbounded sources and excess food guarantees remain rejected. The actual loot catalog now contains six tables and32 items; older five-table audit evidence retains its historical input scope.

### A192 historical catalog audit（2026-09-13）

A192最初采用清河烧饼时，`LootSupplyAuditRunner.load_authored_catalogs` 的精确输入为五表、32件物品。当前增加有限粮房后为六表、32件，数量门仍为相等检查，重复id/非法输入/JSON-safe数值/RNG/exclusions门保留。原A167及A192的报告、字节数和hash属于各自历史输入，不覆盖或重新标为当前证据。新的六表目录须另跑真实CLI两次并比对输出；本次源码编辑没有运行Godot CLI。DTO形状未改，`loot_supply_open_loop_v1`/schema1保持，不推断长期稀缺、净收益或闭环经济。

> 当前 schema_version：1。公共面已被 skeleton 消费，按**冻结契约**处理；破坏性变更须同棒更新双方 CONTRACT 与回归测试，**只有影响持久化形状时**才 bump save version 并登记迁移。
> **本 lab 消费 core，不改 core**（同 combat/world/crime CLAUDE）：掉落/持有/装备状态变化经 core `WorldDelta → Reducer`，随机走 `RngService` 的 **`loot` 命名流**（`STREAM_NAMES[4]`，**首日已在白名单、零生产消费者、无需改 core**——不同于 crime 需 append 流），指纹用 `StateHash`，数值全整数（万分比/定值）。
> **本 lab 喂 combat build 链但不 import combat**：装备在**进 `EncounterSetup` 之前**由 `LtBuildAssembler` 展开进 `CharacterState`（stats 叠加 + statuses 追加），BattleAssembler 逐行不变 → combat 零改动、硬约束 #5 零跨 lab import。`LtBuildAssembler` **只造 raw Dictionary、不引任何 combat class_name**（StatusEffect canonical dict 字面构造，不调 `StatusEffect.from_dict`/`.new`）。只有 skeleton（L9）import loot_lab 类。
> **prototype/沉淀类名带 `Lt` 前缀**（继承 `Cl`/`Wt` 惯例；对齐 `loot` RNG 流名、`loot.*`/`item.*` 内容类别、tile `loot_tables` 字段、phase0 §10 module `loot`）。

## A26 清河普通食物（A26-QINGHE-AUTHORED-FOOD-LOOP-V1）

- 新增且只新增 `item.consumable.qinghe_shaobing`（清河烧饼）：`consume_effects={hp:4,satiety:20}`、
  `base_value=15`、`tags=[food,local_product,perishable]`。三项 tag 与两项 effect key 都复用现有闭集，
  不新增 schema、registry、状态字段或 RNG 流。它在 `loot.qinghe.market_common.entries` 中权重 60，
  不得进入 `guaranteed`；恢复品保底禁令不变。
- `base_value` 仍不是售价。清河镇 live `market_access=9000` 时只能由既有 `SkeletonMarket.quote` 推出
  bid 13 / ask 17；内容、屏与回执不得保存第二份价格。普通市场目录仍由已加载 item defs 推导，
  不创建库存、补货钟、商人钱包或另一套 shop authority。
- `LtLootLedger.consume` 仍只产库存 `owned -1` delta；hp/satiety 的上限与 delta 仍归 skeleton。
  `food` 只用于展示分类，不得自动推导 buff、战斗状态、持续时间或日推进。
- A26 允许 verifier 面对多个 satiety BUY SKU：逐 ID 排序、逐个走既有 quote/checked-int 算法并取
  最保守证明里的最大 capacity；任一必需报价或算术不可证明则整体 N/A。该修订只属于 loop verifier，
  不是自动购买、有限库存或投资组合 gameplay。
- persistent/combat buff、过夜、住房、租赁、房产和 durable consumption history 均为
  `NOT_IMPLEMENTED`；不得由物品 tag、文案或素材冒充。

## 输出类型（字段级要点，L 系列逐棒填实）

- **LtItemDef**（`godot/labs/loot_lab/item_def.gd`，`class_name LtItemDef`，**L1**）：一件物品的目录条目。纯数据 RefCounted + 归一化 loader（`from_dict`/`to_dict`/`from_json_string`，fail-loud，全整数——ADR-0002 #4），同 CrimeDef/WorldTileState/SkillDef 风格。字段（键序权威 `ITEM_KEYS`）：
  - `schema_version`(int,1) · `id`(必填非空 `item.<ns>.<name>[.variant]`；`item` **不在** namespace 可省白名单 → **三段起**，如 `item.weapon.old_iron_sword`；格式校验归 linter) · `display_name`(可选，唯一允许中文)
  - `item_type`(必填枚举 `weapon`/`armor`/`accessory`/`hidden_weapon`/`curio`/`consumable`/`manual`——七品类闭集，loot_registry 校验)
  - `equip_slot`(可选枚举 `main_hand`/`off_hand`/`armor`/`accessory`/`trinket`——可装备类必填、consumable/manual 为 null，loot_registry 闭集)
  - `rarity`(枚举 `common`/`uncommon`/`rare`/`epic`——掉落品质档，loot_registry 闭集)
  - `stat_mods`(dict `{attack/defense/speed/evasion:int}`——**加性定值 flat int**，复用 combat `StatusDef.STAT_MOD_KEYS` 白名单口径；与 P0 ItemDef `base_modifiers` attack+8/speed−1 同口径；有符号，`|v|` 上界与 combat schema 协调)
  - `grant_status_ids`(string[] `status.*`，R2——装备时附着的**永久 self-status**，词条本体。**通道纪律**：只承载攻击侧 on-hit 双载体[crit/pen/lifesteal/qi_steal]+ 防御侧包[resists/reflect/damage_taken/flat_reduction/immune/control_toughness]+ 自身 stat buff；**不得只用来加裸属性**——纯定值属性走 `stat_mods` 受 cap，见「通道纪律 P4」)
  - `grant_skill_ids`(string[] `skill.*`，R2——**v1 惰性台账**，能掉/能记/能存盘**不进战斗**，见 SPEC「已知缺口 P1」；参战 = 递延 L11)
  - `learn_skill_id`(可选 `skill.*`，R2——仅 `manual` 类，参悟习得的功法；**v1 惰性台账**同上)
  - `consume_effects`(dict `{hp?:int,satiety?:int}`——**服用效果，D-4a / ADR-0012 M5-satiety**；已登记维度的定值恢复量各取 `[1,40]`，超界/未知维度 reject。代码/schema 权威为 `CONSUME_EFFECT_KEYS` 与逐维 `CONSUME_EFFECT_RANGES`/`effect_ranges`。**跨字段：仅 `item_type == "consumable"` 可非空**；无效果的 consumable 合法——见下「恢复通道」段)
  - `base_value`(int ≥0——**内在量纲参考，非市场价**，价格公式归 Economy lab)
  - `tags`(string[]，**economy 域**，R3——如 `weapon`/`iron`/`medicine`/`contraband`/`manual`/`tool`/`scarce`/`local_product`…，全部**已在 core tag_registry economy 域登记，不新建域**；`contraband` 已 cross_domain(economy/law) 登记可直接用)
  - **量纲纪律**（同 WorldTileState/CrimeDef）：`stat_mods` = 有符号整数定值（超界 reject）；`base_value`/权重 = 非负整数；bp 词条本体不在 item（在被引 `status.*` 的 StatusDef，万分比 int）。**首版数值全为手工首拍**（同 WT law_heat 500→100 的 WT6b 调参先例，正式平衡归 `--lootsim` 实测后的调参 session，不在立项内定死）。
  - **通道纪律 P4（写进 loader/linter 或 L6 校验）**：纯定值属性**只走 `stat_mods`**（受 provisional stat cap）；`grant_status_ids` 通道**不得只用来加裸属性**，只承载控制邻近词条（crit/pen/lifesteal/dot-adjacent/防御）——两条属性加成通道（stat_mods 烘焙进 stats 受 cap / grant_status→StatusDef.stat_mods 运行时叠加绕 cap）的溢出行为不同，纪律防平衡缝。
  - **与现有类型关系**：不扩展任何 combat 类型，是**独立内容层**。装备的「影响力」v1 经两条既有通道下沉：`stat_mods → CharacterState.stats`（`_unit_state` :140-143 读）、`grant_status → CharacterState.statuses`（`_status_maps` :167 读，零改动）。**第三通道（招式）不存在零改动路径**（`grant_skill`/`learn_skill` 是惰性台账，参战递延 L11，见 SPEC 决策 #2/#6）。
  - schema 权威 `data/schemas/item_def.schema.json` + drift 门 `test_item_def.gd`（`ITEM_KEYS` ↔ schema `keys` 锁死，同 combat/world/crime 类型）。content linter：`data/items` 内容集接入 `tools/check_content.py`（R1 ID 重复 / R2 引用[grant_status_ids→status、grant_skill_ids/learn_skill_id→skill] / R3 tags→economy 域 / R5 item_type·equip_slot·rarity→loot_registry）。
  - **seed catalog**（`data/items/*.json`，**L1 少量 + L7 补齐 30**）：七品类各若干；`manual` 类携 `learn_skill_id`（覆盖玩家可用功法，**排除敌方专用招** pudao_kan/pao_wang/qinna）；rarity≥rare 攻击词条须成对负项（装备版收口门 a）。

- **LtLootTableDef**（`godot/labs/loot_lab/loot_table_def.gd`，`class_name LtLootTableDef`，**L2**）：`loot.*` 掉表，解析 tile `loot_tables[]` 引用。纯数据 + 归一化 loader，同 LtItemDef 风格。字段（键序权威 `LOOT_KEYS`）：
  - `schema_version` · `id`(必填 `loot.<ns>.<name>`；`loot` **在** namespace 可省白名单？——**否**，现有 5 处 tile 值已是三段 `loot.qinghe.market_common`，沿用**三段起**；格式校验归 linter) · `display_name`
  - `entries`(Array of `{item_id:item.*(R2), weight:int>0(R4)}`)
  - `roll_count`(int ≥0——抽几次；0 = 只发保底)
  - `guaranteed`(可选 string[] `item.*`(R2)——保底掉落，掉落三途的「保底兑换」最小子集)
  - schema 权威 `data/schemas/loot_table_def.schema.json` + drift 门 `test_loot_table_def.gd`（`LOOT_KEYS` ↔ schema + R4 weight>0 拒绝面）。content linter：`data/loot` 接入（R1/R2 `entries[].item_id`+`guaranteed[]→item` / R4 weight>0）。
  - **registry**：`data/registries/loot_registry.json`（`item_type`/`equip_slot`/`rarity` 三闭集，L2 交付）——item schema `lint.registry_fields` 声明 R5 引用；drift 门锁死（同 crime `wanted_tier_registry`/world `terrain_registry` 先例）。

- **LtInventory**（`godot/labs/loot_lab/inventory.gd`，`class_name LtInventory`，**L3**，状态形状类）：玩家持有聚合，活在 GameState **顶层 `inventory` 子树**（见「GameState 落点」）。纯数据 + `new_empty` + `is_valid` 守形（同 `ClWantedState`/`SkeletonGameState.is_valid` 的「消费层管形状、core 只管完整性 hash」分工）。字段（键序权威 `INVENTORY_KEYS`）：
  - `owned`(dict `{item.* : int≥0}`——计数背包；键非空 canonical 字母序、值 TYPE_INT**≥0**、键不受 R5。**D-4a 起下界从 1 放宽到 0**：0 = `consume` 用掉最后一个后的**墓碑键**，见下「恢复通道」段)
  - `equipped`(dict——**固定槽集，`new_empty` 预播空串** `{main_hand:"", off_hand:"", armor:"", accessory:"", trinket:""}`；值 = `item.*` 或空串 `""`；is_valid 允许空串)
  - `learned_skills`(string[] `skill.*`——已参悟功法**台账**，canonical 去重；**v1 不进战斗**，见 SPEC 已知缺口 P1)
  - **canonical 纪律**：全整数计数、String 键、无浮点（ADR-0002 #4，才能 StateHash + 存盘）。**固定槽集预播空串**是规避 Reducer 无删键 op 的关键（decision B，见下 ledger `equip`/`unequip`）。**owned 归零策略（D-4a 定案，取代旧的「v1 grant-only 不减」递延）**：`consume` 用掉最后一个 → **计数留 0、键保留**（不删键、不给 Reducer 补删键 op = **不改 core**），同 `unequip` 用空串腾空槽的既定纪律——*没有删键 op 的世界里，「空」要有一个合法的表示*。故 `is_valid`/`_owned_map` 的值下界为 **0**；**负计数仍非法**。**语义推论：判「持有」一律用 `count >= 1` 而不是 `has(key)`**（墓碑不是持有）——本 lab `equip`/`learn`/`consume` 三处已按此收紧，**消费方同理**（skeleton 的行囊件数/可装备/可参悟列表，见 STATUS）。
  - `is_valid` **不校验派生/引用存在性**（owned 键指向真 item、learned_skills 指向真 skill 是写入者 L4/L9 + linter 纪律，同 `ClWantedState.is_valid` 不校验 tier==tier_of(points)）。

- **LtLootSystem（掷骰）**（`godot/labs/loot_lab/loot_system.gd`，`class_name LtLootSystem`，**L5**）：纯静态 `roll(table: LtLootTableDef, rng: RngService) -> Dictionary`（→ `LootReport` = `{items:[item.*...], from_table:loot.*}`）。**唯一 RNG 消费点**：
  - 走 `rng.stream("loot")`，重复 `roll_count` 次 `pick_weighted` + 拼 `guaranteed`。
  - **pick_weighted 适配（关键，对抗验证 2a）**：`pick_weighted` 要 `[{"value":…,"weight":…}]`，而 `entries` 是 `{item_id, weight}`——`roll` 内做 `{"value": e.item_id, "weight": e.weight}` 适配层，**不能原样传入**（键名 `item_id`≠`value`）。
  - **中性守卫（cursor 纪律）**：`entries` 空且 `roll_count>0`、或 `roll_count==0`（只发保底）→ 在触碰 rng 之前短路（游标不漂移，同 crime `roll_pursuit` cursor 纪律 + memory「degenerate 抽取不消费 state」）。`pick_weighted` 对**单项池不消费 rng**（`rng_stream.gd:44` 早返回）→ 掉表基数从 1→2 entry 会静默移位整条 loot 游标 → golden 全崩，L8 harness golden 说明须钉死「掉表基数变更即需重录」（同 combat 铁则③）。
  - **三值返回**（同 crime CONTRACT）：`null` = fail-loud（table 非 `LtLootTableDef` / 坏形状）；空 `{items:[], from_table:...}` = 合法退化（空表 + 无保底）；非空 = 正常掉落。

- **LtLootLedger（掉落/装备/服用结算）**（`godot/labs/loot_lab/loot_ledger.gd`，`class_name LtLootLedger`，**L4 + D-4a**）：纯静态、**只产 `Array[WorldDelta]` 不 mutate**（同 CrimeLedger/WorldTick 纪律），由调用方经 `Reducer.apply` 施加（ADR-0002 #1）。**五个** endpoint（`target_path` 含点 ID 一律 `WorldDelta.join_segments` 包裹，勿手拼）：
  - `grant(state, report) -> Array`——每件掉落 item **`op:"add"` +1** 到 `inventory.owned./item.X/`（对抗验证 1a 修订：**用 add 累加不用 set**——`LootReport.items` 可含重复 item[roll_count>1 命中同 entry / guaranteed 与 roll 重叠]，若逐 item 各发 `set=旧值+1` 则多条都从原始 state 读值 → 净 +1 而非 +N，undercount bug；item 计数无 law_heat 那种游戏内上界担忧，**add 安全**——但 `cur+N` 在 int64 边界（owned=INT64_MAX 再 grant）仍会溢出，故 grant 加轻量溢出守卫 fail-loud，正常游戏不可达）。首件（键不存在）用 set 建叶子 `1` 再 add，或按 distinct item 聚合出现次数一次 set = 旧值+count——L4 定实现，语义 = **重复同款掉落正确 +N**。
  - `equip(state, item_def: LtItemDef, slot) -> Array`——校验 item 在 owned + `item_type` 可装备 + `equip_slot` 匹配 slot → `inventory.equipped./slot/` `op:"set"` = `item_def.id`（**固定槽，覆写非建键**）。**传 `LtItemDef` 非 `item_id`**：校验须读 item 定义的 `equip_slot`/`item_type`（立项授权的选择，见决策 #8）。
  - `unequip(state, slot) -> Array`——`inventory.equipped./slot/` `op:"set"` = `""`（**腾空 = set 空串，规避 Reducer 无删键 op**，对抗验证 1b 修订）。
  - `learn(state, item_def: LtItemDef) -> Array`——校验 item 在 owned + `item_type == manual` + 有 `learn_skill_id` → `inventory.learned_skills` `op:"append"` 其 `learn_skill_id`（去重守卫；前提 `new_empty` 已播种 `learned_skills:[]`——append 要求叶子已存在为数组，`reducer.gd:88`；插入序 canonical 不排序，见 LtInventory `_learned_array`）。**传 `LtItemDef` 非 `item_id`**：校验须读 `item_type`/`learn_skill_id`。**v1 惰性台账**（不进战斗，L11）。
  - `consume(state, item_def: LtItemDef) -> Array`（**D-4a**）——校验 `item_type == consumable` + **持有数 ≥ 1** → `inventory.owned./item.X/` `op:"add"` **−1**（对称于 grant 的 `op:add` +N）。用掉最后一个 → 计数落到 **0 保留键**（不删键，Reducer 无删键 op）。**只产「消耗掉一个」这一条 delta，绝不产回血 delta** —— 见下「恢复通道」段的层次纪律。
  - **fail-loud 三值**（同 crime CONTRACT，同 WorldGrid/WorldTick 装配期纪律）：`state.inventory` 缺失/非 Dictionary / `LtInventory.is_valid` 不过 / **持有数 < 1**（equip/learn/consume）/ slot 非法（equip/unequip）/ item_type 不匹配（equip 非可装备类 / learn 非 manual / consume 非 consumable）/ item.equip_slot ≠ 目标 slot → **null** + push_error。合法退化（已装备同物 / 已习得 / 空 report / **服用无 `consume_effects` 的消耗品**）→ **[]**。正常 → 非空 `Array[WorldDelta]`。**不消费任何 RngService 流**（全确定性算术，唯一 RNG 消费点在 L5 roll）。

- **LtBuildAssembler（装备→build 桥）**（`godot/labs/loot_lab/build_assembler.gd`，`class_name LtBuildAssembler`，**L6**）：纯静态 `augment(character: Dictionary, inventory: Dictionary, items: Dictionary) -> Dictionary` → 返回**增强后的 `CharacterState` dict**（供 skeleton 建 EncounterSetup 时调用，**不改 combat**）：
  1. **遍历 `inventory.equipped` 各非空槽装备**（跳过空串 ""）→ `stat_mods` 逐维**加到** `character.stats` 的 attack/defense/speed/evasion，**夹取到 loot_lab 定义的 provisional stat cap**（core Stats 无上界，本 lab 自定 cap，L8 调参；不改 core）。
  2. `grant_status_ids` → **按 status_id merge 进** `character.statuses`（对抗验证 P3/5b 修订：**合并 stacks 不重复 append**——现有 `_status_maps` 对重复 status_id **fail-loud**[`battle_assembler.gd:170`]，模板已带某 status + 装备再授予同 id 时简单 append 会 abort 战斗，故须按 `stack_rule` 合并同 id 的 StatusEffect dict）。构造 StatusEffect canonical dict **字面**（`{status_id, duration, stacks, ...}`）——**不 import combat class_name**（L6 硬纪律，保 loot_lab→combat 零 import；L6 测试用「round-trip against 真 StatusEffect」钉死 dict 形状，只在测试比对不 import）。
  3. `grant_skill_ids` → **v1 不注入 loadout**（惰性台账，参战递延 L11）。
  - **augment 投影纪律（对抗验证 1c/C 修订，写进决策）**：`augment` 是**每战一次的投影**，只在 setup 副本上算（照 `world_encounter.gd:96-113` 的 `to_dict()` 副本 + `player["stats"].duplicate()` 安全范式），**永不回写 `GameState.player.stats`**——持久层永远存基础（未装备）stats，装备每次进战重新展开（防绕过 reducer 改状态 + 防再战/再装重复叠）。
  - **三值/fail-loud**：character 形状不对 / inventory 坏形状 / items 缺引用 → push_error 返回 null；无装备（全空槽）→ 返回 character 深拷贝原样。
  - **依赖关系**：L6 依赖 L1（读 item stat_mods/grant_status）+ L3（读 equipped 槽）；skeleton L9b 调它。**插入点 = `SkeletonWorldEncounter.assemble` 内**——覆盖完玩家 `stats`/`loadout_id` **之后**，对该玩家单位的 `unit["character"]` 调 `augment(character, inventory, items)`，用返回值**整体替换** `unit["character"]`（stats 与 statuses 都要接住，只接 stats 会漏掉 grant_status 通道）。`build_setup`/`assemble` 为此各加两个可选参数 `inventory := {}` / `items := {}`（空 inventory = 不注入 = 逐位 no-op，保住旧调用点）。
    - **⚠️ 订正（L9b，2026-07-25）**：本行原写的插入点是「`main.gd:330-331` 读 `player` 后、`build_setup`/`assemble` **前**，`_state.player` 形状 `{stats, loadout_id}` 与 augment 输入吻合」——**那是错的**。`GameState.player` 只有 `{stats, loadout_id}`，**没有 `statuses` 数组**，而 `augment` 的 character 形状门要求 `stats` **和** `statuses` 两者俱在 → 在那里调必然 fail-loud 返 null：装备静默完全不生效，且 `push_error` 会把 GUT 打红。**`assemble` 内的 `unit["character"]` 才是形状正确的位置**——它是遭遇模板经 `EncounterSetup.to_dict()` 出来的完整 CharacterState dict（`CharacterState.to_dict` 恒含 `statuses`），也是全链路上第一处「玩家侧 character 已是完整 CharacterState」的位置。
    - **顺序是 load-bearing 的**：augment 必须在「用 GameState 的 stats 覆盖模板占位」**之后**——反过来会被覆盖整个冲掉装备加成（`test_world_encounter.test_assemble_equipment_raises_player_attack` 是这条的变异钉）。
    - **失败即放弃整场装配**（不降级成「没装备」）：inventory 坏形状 / equipped 引用的 item 不在目录 → `assemble` 返 null，调用方回世界屏。静默跳过会让玩家「装了但没生效」而毫无提示。

## GameState 落点

**决策 #3 定案（本 CONTRACT 拍板，见 SPEC「关键设计决策 #3」）**：玩家持有聚合 = GameState 树**顶层 `inventory` 子树**（与 `current_day`/`player_tile`/`world`/`wanted`/`player` 同级）：`{owned, equipped, learned_skills}`。理由：持有是**玩家**属性（随行者走遍江湖），同 `wanted`/`current_day`/`player_tile` 顶层先例；干净的 reducer op + StateHash + 存盘。调用方须在初始 state 播下空 `inventory`（`new_game` 时委托 `LtInventory.new_empty()`，同 skeleton 播 `wanted: ClWantedState.new_empty()` 的纪律）。**`LtLootLedger` 是首个写入者、skeleton `SkeletonGameState` 后续须在 `STATE_KEYS`/`is_valid`/`new_game` 播种约定里接入**（同 CL7a 接 `wanted`、WT7a 接 `current_day`/`world` 的先例，届时回填 skeleton CONTRACT）。

## 与已有系统的集成（接点清单）

**① loot 从哪来 → 怎么流进持有**（v1，对抗验证 P2/E 修订：**掉落链全新建，既有只是悬空 data 引用**）：
```
新世界屏「搜刮」动作(skeleton L9，新按钮+信号+中文文案进 const 表)
  → LtLootSystem.roll(tile.loot_tables 解析出的 LtLootTableDef, rng.stream("loot"))   [掷骰，唯一 RNG 点]
  → LootReport
  → LtLootLedger.grant(state, report) → Array[WorldDelta]                             [确定性]
  → Reducer.apply → inventory.owned 抬计数（op:add）                                   [唯一改状态处]
```
tile `loot_tables[]` 现有 5 处 `loot.*` 引用（R2 当前 SKIP、**零消费者**）→ L7 落地 `data/loot/` 内容后重跑 `check_content` 翻真校验。**世界屏现只有 move + 作恶(crime) 两动作，无「搜刮」入口**——L9 明列这项新 UI 工作（`loot_tables` 与 `loot` 流现均零生产消费者，v1 整条掉落链净新建）。

**② build 怎么喂回 combat**（改**装配前一层**，不改 loadout、不改 combat）：
```
建 EncounterSetup(skeleton SkeletonWorldEncounter.assemble)
  → LtBuildAssembler.augment(player CharacterState 副本, inventory, items)   [装备展开，每战投影]
  → 增强 CharacterState（stats 叠加+夹取 / statuses merge stacks）
  → EncounterSetup.units[player]
  → BattleAssembler.assemble → _unit_state 逐行不变（读 stats/statuses 现成通道）
```
关键：`_unit_state` 读 `character.stats`（:140-143）+ `_status_maps` 读 `character.statuses`（:167）—— 两条既有通道，装备预烘焙即生效，**combat 零改动**。~~L9 须扩 `SkeletonWorldEncounter.assemble`~~ → **L9b 已落地**：`assemble` 在覆盖 `character.stats`+`loadout_id` 之后调 `augment` 并**整体替换 `unit["character"]`**（同时接住 stats 与 merge 后的 statuses，对抗验证 P3）。合成用例 `test_world_encounter.test_assemble_merges_status_granted_by_equipment_with_template_status` 钉住「模板自带某 status + 装备再授予同 id → 只一条、stacks 相加」并把结果喂进 `BattleSim.resolve` 验不 abort。

**③ RngService 流**：`loot`（`STREAM_NAMES[4]`，首日预留、零生产消费者）。per-stream 隔离 → 掉落掷骰**不扰动** world/tile/encounter/battle/loot/agent_variation/crime 既有流游标 → 八断言/世界 StateHash/crime golden 逐位不变。**无 core 改动**（不同于 crime 需 append 流）。

**④ check_lab_boundary 预案（对抗验证 5b/P5 修订，L9 落地）**：
- `skeleton_lab → loot_lab`：`LtInventory`/`LtLootSystem`/`LtLootLedger`/`LtBuildAssembler` 及被消费的 `LtItemDef`/`LtLootTableDef`——skeleton 作 integrator（同时 import loot_lab + combat + core，既有 crime/world 模式）。**已全部兑现**：L9a 放行前五个（搜刮闭环），**L9b 追加 `LtBuildAssembler`**（装备→build 桥真被 `SkeletonWorldEncounter.assemble` 消费；白名单反映实际消费不预支）。skeleton CONTRACT/CLAUDE 已同步落字。
- **loot_lab → combat：零 import**（L6 硬纪律，`LtBuildAssembler` 只造 raw dict，不引 StatusEffect/LoadoutDef/SkillDef class_name）→ **不需要** `loot_lab → combat_lab` 白名单条目。
- **L11 递延**：若功法参战落地需 skeleton 构造 `LoadoutDef`（敲 class_name），届时加 `skeleton_lab → combat_lab: LoadoutDef` + 同步 combat/skeleton CONTRACT/CLAUDE（现 `check_lab_boundary.py` 白名单无 LoadoutDef）。

## schema 单一权威 + drift 门分工（同 combat/world/crime）

- **LtItemDef**：`data/schemas/item_def.schema.json` 单一权威 + `test_item_def.gd` drift 门（`ITEM_KEYS`↔schema `keys`；**D-4a/ADR-0012 起另锁 `CONSUME_EFFECT_KEYS`↔`effect_keys`、`CONSUME_EFFECT_RANGES`↔`effect_ranges`、`lint.forbidden_referrers` 三判据字段**）+ `data/items` content linter（R1/R2/R3/R5，**R9 恢复品不进保底**）。
- **LtLootTableDef**：`data/schemas/loot_table_def.schema.json` + `test_loot_table_def.gd`（+ R4 weight>0）+ `data/loot` content linter。
- **loot_registry**：`data/registries/loot_registry.json`（item_type/equip_slot/rarity 闭集）+ drift 门单测（同 wanted_tier/terrain）。
- **LtInventory**：形状由消费层 `is_valid` 管（同 W0-c/CL2 定案：core 只管完整性 hash，形状归消费层）；固定槽集常量权威 = `LtInventory.EQUIP_SLOTS`（与 loot_registry 的 equip_slot 闭集由 drift 门锁死）。
- **LtLootLedger/LtLootSystem/LtBuildAssembler**：纯函数，无 JSON schema/drift 门（同 WorldTick/CrimeLedger/TravelResolver 分工，验证靠 GUT + `--lootsim` 实跑）。

## 不负责

- **不做恢复 UI**（世界屏「服用」按钮 / 战斗内嗑药 = skeleton D-4b；本棒是纯内核）；**不做战斗内消耗品**（combat 的 action 面无「使用物品」，属 combat CONTRACT 扩张）。
- 不做市场价格/销赃/黑市（Economy lab，`base_value` 只作内在量纲）/ NPC 关系送礼（Relationship lab）/ 装备损耗 / 参悟点残页合成 / crime 搜身赃物 —— 各归二期或别 lab（SPEC 范围）。
- **v1 不做功法参战**（`grant_skill`/`learn_skill`/`learned_skills` → 战斗）——惰性台账，参战递延 L11；**不做 per-item 控制词条**（命中给敌挂 status，无零改动路径）；**不做战后掉落 + Busting Rank 品质**——递延 L10（改 combat CONTRACT）。
- 不 resolve 战斗、不碰渲染/场景树（搜刮 UI/背包面板归 skeleton L9）。
- **不改 core**（`loot` 流首日已在，无需动；provisional stat cap 是本 lab 自定 clamp 不碰 core Stats）；**不改 combat/skeleton**（`LtBuildAssembler` 预烘焙 = combat 零改动；skeleton 接线 = L9）；**loot_lab 不引 combat class_name**（只造 raw dict）。

## 恢复通道（D-4a，2026-07-26）——**有代价的**那条

上一棒（D-2）让玩家 hp 跨场持久，修的是两轮复盘的头号结构问题：*wanted 衰减 / resource_pools 恢复 /
搜刮冷却全部随天数变好 → 玩家最优解是磨时间*。hp 落盘后 hp 成了整局的有限预算，磨时间第一次开始花钱。
本段定义补上恢复通道时**如何不把那个病重新造出来**。贯穿本段的纪律：

> **给每条随时间变好的机制，配一条随时间变差的。**

### 代价长在哪（三道闸，缺一条都不成立）

1. **单次治疗量有硬上界**：`LtItemDef.CONSUME_HP_MAX = 40`，而玩家出生上限 120 →
   **一嗑回不满是 loader 硬约束**，任何内容都写不出满血药（超界 **reject 非 clamp**：夹住等于把
   「回满」的意图留在数据里，下次调上界它就复活）。这个数是 loot_lab **自定的 provisional cap**，
   同 `LtBuildAssembler.STAT_CAP` 的先例——**不碰 core、不 import skeleton**（知道「玩家 120 血」是
   设计知识，不是代码依赖；硬约束 ⑤ 管的是 import 与契约类型）。
2. **恢复品不得进掉表 `guaranteed`**（本棒新增纪律，**已做成门**：item schema 的
   `lint.forbidden_referrers` → `check_content` **R9**）。理由：`guaranteed` 是**确定性速率下界**
   （每搜一次必得）；恢复品的价值随数量**线性叠加**。两者相乘 = 玩家每天必得 N 点血 = 可计算的
   稳定收入 → 磨时间重新变成最优解。`entries[]` 掷骰池**不受限**：恢复品可以掉，只是**不保证**掉。
   一般形式：**保底只放价值饱和的东西**（一个槽只装一件、一门功法只参悟一次 → 装备/秘籍安全）。
3. **获取速率被既有机制锁死**：搜刮冷却「每 tile 每天一次」 + 日子只能靠出行推进 + 出行会遭遇
   （skeleton L9a/D-2 已落地，本棒零改动）。**判据 = 每日可得恢复量 < 每日期望失血量。**

### 首版数值（provisional，L8 `--lootsim` 实测后调参）

| item | `consume_effects` | 出现方式 |
|---|---|---|
| `item.consumable.jinchuang_yao` 金创药 | `{hp: 10}`（120 的 1/12） | 只在 `entries`（3 张表） |
| `item.consumable.huipo_dan` 回魄丹 | `{hp: 30, satiety: 40}`（ADR-0012 首个 mixed 恢复品） | 只在 `entries`（1 张表，权重 14/102） |
| `item.consumable.duyao_fen` 毒药粉 | **无** | `entries` |

配套内容改动：四张表的**恢复品保底**换成同表 `entries` 里已有的非恢复物
（`bamboo_common`→青竹甲 / `escort_scrap`·~~`market_common`~~→老铁剑 / `temple_relic`→**取消保底**——
该表 entries 全是稀有秘籍与配饰，没有「便宜到可以天天送」的候选）。
> 🔴 **AS1 订正（2026-08-02，第九轮评审 §P2 点名本行）**：上面那句写的是 **D-4a 当天**的内容，
> **`market_common` 那一格今天已经不是老铁剑**。NN-1（`7d818eb`，2026-08-01）把它换成了
> **`item.curio.zhenlei_fu` 镇雷符**（trinket 槽，**无 `stat_mods`**，只授 `status.thunder_ward`），
> 实测判据一条命令：`python -c "import json;print(json.load(open('godot/labs/loot_lab/data/loot/market_common.json'))['guaranteed'])"`
> → `['item.curio.zhenlei_fu']`。**`escort_scrap` 那一半仍是老铁剑，没有一起变** —— 故原句不是整句失效，
> 是**并列的两个表里死了一个**，照 X5d 那一族的规矩：原话留在原地划掉半句 + 补现状。
> 本 lab 自己的 `STATUS.md:59-62` 早已把这一行连同另外三处（`skeleton_lab/screens/world_screen.gd:87`、
> `skeleton_lab/CONTRACT.md:355`、`godot/tests/unit/test_world_screen.gd:989`）一起点过名 ——
> **本条是那笔账在 CONTRACT 这一侧的落点**（另外三处：`test_world_screen.gd` 由 AS1 同批订正，
> 另两处不在 AS1 owns，已报 orchestrator）。

**`guaranteed` 不消费 RNG**
（`LtLootSystem.roll` 只对 `entries` 掷骰），故这几处改动**不移动 `loot` 游标、不影响 L8 golden**。

### 无效果的 consumable = **合法的纯库存 token**，不是内容缺口

loader **不**做「consumable 必须有效果」的一刀切，逐件判定归内容纪律：毒药粉是毒不是药，v1 没有
「对敌使用」通道（per-item 控制词条 = 本 lab CLAUDE「v1 不做」），它的出路在 Economy（销赃）/ crime
（下毒），都是二期。`consume` 对它返回 **`[]` 不产 delta**——**不能白烧掉玩家的东西**（扣一个、
什么也没发生）。消费方据此只给有效果的消耗品开「服用」按钮。

### 层次纪律：`consume` 绝不认识 `player.stats.hp`（硬约束 ⑤）

hp/satiety 的落点与上限是 **skeleton 的字段**，本 lab 不应知道。分工：

```
消费方（skeleton，D-4b）：
  LtLootLedger.consume(state, item_def) → [owned −1 的 delta]        [本 lab：只管消耗]
  + `SkeletonGameState.consume_effect_deltas` 按固定 hp→satiety 顺序产可推进效果 delta
  → **同一批** Reducer.apply（原子：库存扣减与全部效果全成或全不成）
```

skeleton 手上本来就有 item def 目录（`_item_defs`），同它读 `equip_slot` 决定装哪个槽的既有分工。
这样 `consume` 的返回类型与三值语义一个字都不用变，loot_lab→skeleton 仍是**零 import**。

## 关键设计决策（立项拍板 / 标注留待）

### 决策 #1：装备三通道 → 修订后两通道（**已拍板**，对抗验证 5a/F1）
只走真·零改动的 `stat_mods`→stats + `grant_status`→statuses；招式（第三通道）无零改动路径 → 惰性台账 + 参战递延 L11。见 SPEC 决策 #1 + 已知缺口 P1。

### 决策 #2：功法 = skill（同物，v1 只获取+台账，参战递延 L11）（**已拍板**）
见 SPEC 决策 #2。

### 决策 #3：Inventory 落点 = GameState 顶层 `inventory` 子树（**已拍板**）
见上「GameState 落点」+ SPEC 决策 #3。

### 决策 #4：装备受 §0.5 build 宪法约束 + L8 装备版收口门（**已拍板**，对抗验证 F2）
见 SPEC 决策 #4 + 机制验收装备版收口门。

### 决策 #5：augment = 每战投影非 mutate（**已拍板**，对抗验证 1c/C）
见上 LtBuildAssembler 投影纪律 + SPEC 决策 #5。

### 决策 #6：stat 上界（**留用户/推动 core**）
v1 provisional cap 夹取（只夹 stat_mods 通道），不改 core；是否推 core 补 Stats 上界记 STATUS 下次建议。见 SPEC 决策 #6 + 通道纪律 P4。

### 决策 #7：v1 loot 来源优先级 = tile/搜刮掷骰，战后掉落递延 L10（**推荐，留用户复核**）
v1 主源 = 搜刮 tile `loot_tables`（字段已存在、零跨 lab 改动，符合 FEAS「先做无论愿景怎么漂都不白做的层」+ P0 掉落三途）；战后掉落 + Busting Rank 品质需改 combat CONTRACT → 递延 L10。**留用户拍板点**：「打 boss 掉装备」是支柱头号叙事，是否要 v1 就上战后掉落？推荐否（farm 点掉落已支撑核心循环，boss 战只需吐 `LootEligibility` 门槛）。若用户要 v1 战后掉落，L10 提前进内核并接受 combat CONTRACT 破坏性变更成本。

## ADR-0043：独立 InventoryV2 与丰富装备来源

本节是 [ADR-0043](../../../docs/adr/0043-rich-equipment-martial-builds-and-source-v3.md) 的 loot 接口；上文 V1 的五槽、序列化、掉落配方与既有消费者语义保留。V2 不经 V1 loader，不由读档或展示回调自动采用。世界接入、存档版本、武学构筑与 RT 技能映射由对应拥有模块负责。

### 内容与定义

`LtRichItemDef` 是独立 schema2 loader；`LtItemDef.to_dict()` 与历史 source hash 不变。`LtRichBuildCatalog.load()` 返回固定字段：

```text
{ok,item_defs,affix_defs,set_defs,offers,content_hash,diagnostic}
```

失败时四个目录为空、hash 为空且有诊断。`load_from_dict(raw,legacy_defs)` 是显式依赖的纯诊断入口。生产 `load()` 独立加载32个旧定义，合并 `data/rich_build_v1/catalog.json` 的21个新定义：九种基础装备覆盖十一新位置、八件套装、四本非消耗学习书。目录有25个明确 offer，包括同一 `item.rich.tieyi_feet` 的厚衬／快缝固定选项；offer 不是 NPC 私人库存或免费奖励。

`describe_item(value)` 提供共同 DTO，字段为 `schema_version,id,display_name,item_type,equip_slot,compatible_slots,rarity,stat_mods,consume_effects,grant_status_ids,grant_skill_ids,learn_skill_id,base_value,tags,set_id,set_part_key,fixed_affix_option_ids,learning,definition_hash`。`definition_hash` 始终来自原定义 `to_dict()`，不是扩展 DTO。`item_hash/is_equipment/item_options/learning/fixed_affix_snapshot/set_definition` 是只读公开入口；返回的可变数据是副本。实际技能／心法／经脉 ID 是否存在由对应来源接入层验证，loot 不 import combat。

### 唯一数量与实例所有权

`LtInventoryV2.new_empty()/is_valid()/validate_source()` 的 schema2 子树恰含：

```text
schema_version,stack_counts,seen_equipment_ids,instances,equipped,
learned_skills,next_instance_seq
```

非装备只存在 `stack_counts`，装备只存在 `instances`；`seen_equipment_ids` 是排序去重的零持有历史，不是第二份计数。`counts_projection()` 是展示投影，不能提交为持有事实。`count()/instance()/equipped_rows()` 为只读帮助函数。`instance_value(record,item_defs,affix_defs)` 重推真实定义与固定词条后给出内在价值；坏来源返回 null。

槽序为旧五槽 `main_hand,off_hand,armor,accessory,trinket`，随后 `head,wrist,gloves,belt,feet,cloak,neck,ring_left,ring_right,talisman_left,talisman_right`。每槽是空串或拥有的实例 ID；同实例不能占两槽；兼容槽由真实定义显式给出。旧主手物品不会隐式得到副手兼容。

实例 ID 是 `equip.player.i` 加19位十进制序号；序号只由 canonical `next_instance_seq` 分配，不使用 RNG，不在失败时消耗，不复用已转出的身份。记录恰为 `{definition_id,definition_hash,resolved_affixes,origin}`。固定词条快照恰为 `{id,definition_hash,stat_mods,skill_mods,value_delta}`，必须逐项重推当前授权来源。origin 恰为 `{kind,source_id,transaction_id,ordinal}`；本片 origin kind 闭集为 `legacy_adoption/scavenge/legacy_battle_spoils/rt_reward/market_buy/test_fixture`，ordinal 是此次分配的装备序位。

严格形状门不回收浮点，不接受未知键或重复实例／词条。来源门另校验真实定义 hash、固定选项、数值与兼容槽。显式处理界限：4096实例、4096非装备定义、4096 seen 定义、16词条／实例、16槽；超界拒绝并保留原态，不截断历史 INT64_MAX 持有量。

### 纯计划与提交

`LtInventoryLedgerV2` 只产 detached 计划，无 live 状态写入、文件操作、Node 或 RNG。公开方法：

```text
plan_adopt(before,item_defs,affix_defs={})
plan_grant(before,grants,origin,item_defs,affix_defs)
plan_equip(before,instance_id,slot,item_defs,affix_defs)
plan_unequip(before,slot,item_defs,affix_defs)
plan_replace_equipped(before,complete_selection,item_defs,affix_defs)
plan_take_stack(before,definition_id,quantity,item_defs,affix_defs)
plan_transfer_out(before,instance_id,item_defs,affix_defs)
plan_learn_skill(before,manual_id,item_defs,affix_defs)
```

成功恰为 `{ok:true,schema_version:1,changed,pre_inventory_hash,inventory_after,receipt,diagnostic:""}`；失败恰为 `{ok:false,schema_version:1,diagnostic}`，没有可误提交的 candidate。拥有方以原库存 expected dictionary 的 Reducer CAS 与金币／资源／结算凭据在一个原子候选内提交。这里只验证传入的来源依赖，拥有方负责独立加载真实来源，不能将 UI 的自签目录当权威。

adopt 对严格 V1 显式执行：先检查4096界限，再按定义 ID 排序、各份稳定分配；保留非装备零计数、装备零历史、学习插入顺序及旧五槽含义。旧槽必须指向真实、持有且兼容的份数。V2 adopt 是幂等检查，带词条的 V2 必须传入完整 affix 来源。

grant 行恰为 `{definition_id,quantity,fixed_option_id}`；origin 参数仅 `{kind,source_id,transaction_id}`；按行及份顺序分配 ID，重复行累加实际数量。transfer_out 只转出未装备的确切实例并返回其记录，保留历史与序号。两戒槽要两份不同实例；跨槽交换使用完整 assignment，没有隐式移位。学习技能必须持有书、非消耗、习得一次；心法／经脉学习归武学拥有模块，不能伪装成 inventory learned_skills。

### 装备投影

`LtEquipmentResolver.resolve(inventory,item_defs,affix_defs,set_defs)` 返回 `{ok,stat_mods,grant_status_ids,skill_mods,passive_reactions,set_rows,source_rows,diagnostic}`。失败时所有贡献为空。按十六槽与排序的套装 ID 计算一次，套装按不同 part key 计件，重复同部位不补件数。只返回带来源贡献，永不改持久基础 stats，不执行 RT 效果、不烘焙技能。status 贡献保留出现次数，由后续拥有方按真实 status stack_rule 合并。

equipment source row 包含 `source_kind,source_id,source_hash,definition_id,slot,stat_mods,grant_status_ids,skill_mods,passive_reactions`；affix row 将 definition_id/slot 换为 instance_id；set row 换为 threshold。set_rows 为 `{set_id,display_name,part_keys,part_count,thresholds}`，每个 threshold 在真实定义字段上附 active。来源行不代替持有证明；RT 接入仍须从实际库存与来源重建。

铁衣两件 defense+5/speed−1，四件护气势 shield+2/recovery+3，并提供唯一 `set.qinghe.tieyi.four_guard` on_hit_taken shield2、每战一次反应。青竹两件 speed+1/defense−5，四件护气势 startup−2/shield−1。厚衬与快缝词条在取得时固定。上述数字为作者暂定调值，不是永久平衡承诺；技能时机、反应次数与吸收规则归 RT 内核。

本次新增四组 loot 单元测试，覆盖旧定义 hash、schema drift、实际报价、采用守恒、重复授予、拒绝与 allocator 不动、CAS 失效、同名固定选项、唯一部位套装、来源伪造与重复投影不回写。测试执行证据由集成拥有方串行生成，源码存在不代表已运行或完成玩家验收。
