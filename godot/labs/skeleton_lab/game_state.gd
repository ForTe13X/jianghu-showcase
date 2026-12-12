class_name SkeletonGameState
extends RefCounted

const CivilLifeRules = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const RichInventory = preload("res://labs/loot_lab/inventory_v2.gd")
const RichLedger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const RichCatalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const MartialRules = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const MartialCatalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const RichBuildResolver = preload("res://game/build/build_resolver.gd")
const CivilianProtocol = preload("res://game/battle/civilian_battle_protocol.gd")
const LocalCivilianProtocol = preload("res://game/battle/local_civilian_battle_protocol.gd")
const LocalProfessionProtocol = preload("res://game/battle/local_civilian_battle_protocol_v2.gd")
const CivilResponseProtocol = preload("res://game/battle/local_civilian_battle_protocol_v3.gd")
const CivilPursuitProtocol = preload("res://game/battle/local_civilian_battle_protocol_v4.gd")
const InjuryCivilianProtocol = preload("res://game/battle/local_civilian_battle_protocol_v6.gd")
const ResidentResources = preload("res://labs/skeleton_lab/life/qinghe_resident_resources.gd")
const PersistentCivilianProtocol = preload("res://game/battle/local_civilian_battle_protocol_v5.gd")
const CivilResponseJobs = preload("res://labs/skeleton_lab/life/qinghe_civil_response_jobs.gd")
const CivilPursuitMotion = preload("res://labs/skeleton_lab/life/qinghe_civil_pursuit_motion.gd")
const LedgerGeometry = preload("res://labs/skeleton_lab/locations/escort_ledger_geometry.gd")
const LedgerProtocol = preload("res://game/battle/escort_ledger_battle_protocol.gd")
const RichCatalogV2 = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const InventoryStudyV2 = preload("res://labs/loot_lab/inventory_study_v2.gd")
const CompanionGeometry = preload("res://labs/skeleton_lab/locations/mass_grave_companion_geometry.gd")
const CompanionProtocol = preload("res://game/battle/lu_qing_companion_battle_protocol.gd")
const LuCompanion = preload("res://labs/skeleton_lab/companions/lu_qing_companion_state.gd")
const CivilianCatalog = preload("res://game/battle/local_civilian_combat_catalog.gd")
const ProfessionCatalog = preload("res://game/battle/local_civilian_profession_catalog.gd")
const BambooFieldSource = preload("res://game/world/bamboo_field_source.gd")
const BambooFieldVisit = preload("res://game/world/bamboo_field_visit.gd")
const BambooProtocol = preload("res://game/battle/bamboo_battle_protocol.gd")
const BAMBOO_FIELD_VISIT_KEY := "bamboo_field_visit"
## walking skeleton 的 canonical GameState v0（W0-c）。纯静态、不碰场景树。
##
## **这是全项目第一份真正被存盘的 GameState**（ADR-0002 #1「唯一事实源是 canonical GameState」的第一个
## 实体）。W0 之前的状态都在纯函数内部转瞬即逝；从这里起有了跨「退出→继续」存活的东西。故意做到最小 ——
## 它是真 GameState 的种子，后续 W/lab 往里长器官（背包/关系/世界 tick…），不是终形。
##
## **形状（v0）**：`{schema_version:1, battles_fought:int, next_seed:int}`。全整数 + String 键 = canonical
## （StateHash.of 不 fail、可存盘）。**无嵌套、无浮点**：不是简陋，是「存的东西必须是确定性可哈希的」硬约束
## （ADR-0002 #4）在最小面上的体现。
##
## **两个 version 是不同轴，别混**：① 本 state 的 `schema_version`（GameState 结构版本，本类拥有）；
## ② SaveManager 信封的 `save_version`（存档容器版本，core 拥有，管迁移链）。W0-c 两者都是 1，但它们各自
## 演进 —— 改 GameState 字段 bump ①，改存档容器格式 bump ②。
##
## **状态只由 Reducer 改**（硬约束 #1）：`advance_after_battle` 不直接写 dict，而是造 WorldDelta 走
## `Reducer.apply`。这是 skeleton 第一次在真 GameState 上行使 reducer —— W0-c 正是该纪律的落地点。
##
## **schema 校验归本类，不归 core**（W0-c 决策，见 STATUS）：core 的 `SaveManager._validate_state` 只保证
## 「Dictionary + canonical」（= 可加载、完整性可校验），**不认识** GameState 的字段 —— core 是所有 lab
## 之下的共享内核，让它校验某个 lab 的状态形状是层次倒置。故 GameState 的**结构**由本类 `is_valid` 把关，
## 加载后叠在 core 的完整性校验之上（双层：core 保证「没损坏」，skeleton 保证「形状对」）。

const SCHEMA_VERSION: int = 4
const PRE_CURRENT_QI_SCHEMA_VERSION: int = 3
const PRE_RT_BATTLE_SCHEMA_VERSION: int = 2
const INT64_MAX := 9223372036854775807

## 世界 RngService 游标的存档字段名（本 session：codex 评审 finding #1 修复——世界 RNG 游标持久化）。
## 值 = {流名(String) → 游标的**十进制字符串**编码}。**为何字符串编码**：游标是 int64 位模式（PCG 状态
## 占满 64 位，可 > 2^53 或负），JSON number 经 float64 会丢精度（gotcha #6 / S8 实锤），故存盘前 int→str、
## 读盘后 str→int（core `RngService.snapshot_cursors`/`restore_cursors` 的进程内 int 游标 ↔ 存盘字符串的桥）。
const RNG_CURSORS_KEY: String = "world_rng_cursors"

## 玩家持有聚合子树的字段名（L9a：loot_lab 接入）。形状权威 = `LtInventory`（owned/equipped/learned_skills），
## 播种委托 `LtInventory.new_empty()`、深校验委托 `LtInventory.is_valid`——同 `wanted` 委托 ClWantedState 的分工
## （loot_lab CONTRACT「GameState 落点」决策 #3 指定的落点：顶层子树，与 wanted/current_day/player_tile 同级）。
const INVENTORY_KEY: String = "inventory"
## Envelope14 conditional child; absent beside historical InventoryV1.
const MARTIAL_BUILD_KEY := "martial_build"
## Save20 optional, concrete indoor location; historical images omit this key.
const ESCORT_LEDGER_VISIT_KEY := "escort_ledger_visit"
const ESCORT_LEDGER_VISIT_SCHEMA_VERSION := 1
const ESCORT_LEDGER_PROGRESS_KEY := "escort_ledger_progress"
const ESCORT_LEDGER_MANUAL_ID := "item.manual.zhuifeng_zong"
const ESCORT_LEDGER_SKILL_ID := "skill.lightness.zhuifeng_zong"
const ESCORT_LEDGER_VISIT_KEYS := ["schema_version", "tile_id", "location_id",
	"geometry_id", "geometry_hash", "cell", "height", "step_ticks", "encounter_cleared", "last_encounter_battle_id"]

## 搜刮台账字段名（L9a：搜刮冷却「每 tile 每天一次」的落点）。值 = `{tile_id(String) → 最后一次搜刮的日子(int≥0)}`。
## **为什么需要它**：搜刮是玩家可无限点的按钮，无冷却 = 无限刷 → ① L8 掉率调参失去意义（期望产出发散）；
## ② `loot` 流游标随点击次数无界增长并写进存档。「每 tile 每天一次」把产出钉死在 ≤1 次/(tile,天)，而推进
## 天数只能靠出行（出行有天数代价 + 遭遇/追捕风险）→ 产出与「跑图」挂钩，正是 farm 循环想要的形状。
## **不选另两个候选的理由**见 CONTRACT「搜刮冷却」段（要点：「搜刮推进一天」既不设上界、又因
## `current_day` 是通缉衰减的计时器而变成**负代价**，正是 P1 踩过的同型坑）。
const SCAVENGED_KEY: String = "scavenged"

## 战果台账子树的字段名（**D-2**：让「打过什么仗、赢没赢」在存档里留下痕迹）。
##
## **为什么它必须存在**（两轮复盘连着列为头号结构问题）：wanted 衰减 / resource_pools 恢复 / 搜刮冷却
## **全部随天数变好**，而在 D-2 之前 hp 不落盘、胜负不存 → **玩家的最优解是磨时间**（与 P1 修掉的
## 「被擒优于逃脱」同型，只换了一个轴）。hp 落盘让「多打一场」第一次有代价，本台账则让「打赢过什么」
## 变成可查的事实——两者合起来是那条反向激励的第一副解药。对应的设计纪律：
## **给每条随时间变好的机制，配一条随时间变差的。**
##
## 形状 `{wins:int≥0, losses:int≥0, loss_streak:int≥0, defeated:{character_id: int≥1}}`，全整数/串键 = canonical。
const RECORD_KEY: String = "record"
## record 子树的字段集合唯一权威（顺序固定；决定 is_valid 的未知键守卫 + new_record 的 drift 门）。
const RECORD_KEYS: PackedStringArray = ["wins", "losses", "loss_streak", "defeated"]
## RECORD_KEYS 的子集：值须为非负整数的字段（defeated 另有 {String→int≥1} 的类型校验，见 is_valid）。
const RECORD_INT_KEYS: PackedStringArray = ["wins", "losses", "loss_streak"]

## ADR-0012 生存/经济状态契约（SaveManager v5）：三个整数余额 + 一个开放 commodity 库存词表。
## 钱币首个原子只播种、不设消费面；温饱由 SkeletonSurvivalTick 每日经 reducer 扣减；士气只保留契约位。
## commodities 的键是 commodity ID 字符串，值是非负整数数量；词表开放，引用登记归未来内容模块。
const COIN_KEY: String = "coin"
const SATIETY_KEY: String = "satiety"
const MORALE_KEY: String = "morale"
const COMMODITIES_KEY: String = "commodities"
const COIN_INITIAL: int = 0
const MORALE_INITIAL: int = 100
const MORALE_MAX: int = 100

## ADR-0015 Following A1: the only durable Qinghe-town fact in this batch.
## Local position, site, floor, focus, and NPC presentation remain transient.
const QINGHE_TOWN_KEY: String = "qinghe_town"
const QINGHE_TOWN_SCHEMA_VERSION: int = 1
const QINGHE_CIVIL_SCHEMA_VERSION: int = 2
const QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION: int = 3
const QINGHE_RESPONSE_SCHEMA_VERSION: int = 4
const QINGHE_PURSUIT_SCHEMA_VERSION: int = 5
const QINGHE_COMPANION_SCHEMA_VERSION: int = 6
const QINGHE_RESIDENT_SCHEMA_VERSION: int = 7
const RESIDENT_RESOURCES_KEY := "resident_resources"
const COMPANIONS_KEY := "companions"
const MASS_GRAVE_COMPANION_VISIT_KEY := "mass_grave_companion_visit"
const LU_REST_COIN_COST := 5
const LU_REST_MINUTES := 480
const LU_REST_HP_GAIN := 30
const CIVIL_MINUTES_PER_DAY: int = 1440
const MAX_CIVIL_TIME_MINUTES: int = 30 * CIVIL_MINUTES_PER_DAY
const QINGHE_CIVIL_SLEEP_MINUTES: int = 480
const PLAYER_CURRENT_QI_KEY: String = "current_qi"
const NEXT_ATTEMPT_SEQ_KEY: String = "next_attempt_seq"
const ACTIVE_BATTLE_KEY: String = "active_battle"
const SETTLEMENT_RECEIPTS_KEY: String = "settlement_receipts"
## Schema 2 remains readable as an unverified historical pending attempt. Schema 3
## is reserved for a Main-owned factory opening and reducer-verified checkpoint
## lineage; shape validation alone never establishes that provenance.
const RT_LEGACY_ACTIVE_BATTLE_SCHEMA_VERSION: int = 2
const RT_ACTIVE_BATTLE_SCHEMA_VERSION: int = 3
const RT_SETTLEMENT_RECEIPT_SCHEMA_VERSION: int = 1
## Ordinary RT is a separate persisted union. Existing spar constructors retain
## their schema-3/schema-1 defaults and exact historical validators.
const RT_ORDINARY_ACTIVE_BATTLE_SCHEMA_VERSION: int = 4
const RT_ORDINARY_SETTLEMENT_RECEIPT_SCHEMA_VERSION: int = 2
const RT_ORDINARY_RICH_SETTLEMENT_RECEIPT_SCHEMA_VERSION: int = 3
const RT_CIVILIAN_ACTIVE_BATTLE_SCHEMA_VERSION: int = CivilianProtocol.ACTIVE_SCHEMA_VERSION
const RT_CIVILIAN_SETTLEMENT_RECEIPT_SCHEMA_VERSION: int = CivilianProtocol.RECEIPT_SCHEMA_VERSION
const RT_CIVILIAN_CONTEXT_KIND: String = CivilianProtocol.CONTEXT_KIND
const RT_CIVILIAN_SOURCE_ADMISSION_ID: String = CivilianProtocol.SOURCE_ADMISSION_ID
const RT_CIVILIAN_POLICY_ID: String = CivilianProtocol.POLICY_ID
const RT_ORDINARY_CONTEXT_KIND: String = "ordinary_encounter"
const RT_ORDINARY_TRIGGER_ID: String = "enc.qinghe.grave_robbers"
const RT_ORDINARY_ENCOUNTER_ID: String = "encounter.qinghe.grave_robbers"
const RT_ORDINARY_SOURCE_ADMISSION_ID: String = "d01_mass_grave_source_v1"
const RT_ORDINARY_SOURCE_ADMISSION_V2_ID: String = "d01_mass_grave_source_v2"
const RT_ORDINARY_SOURCE_ADMISSION_V3_ID: String = "d01_mass_grave_source_v3"
const RT_ORDINARY_POLICY_ID: String = "qinghe_ordinary_encounter_v1"
const RT_ORDINARY_RICH_POLICY_ID: String = "qinghe_ordinary_encounter_rich_v1"
const RT_SPARRING_CONTEXT_KIND: String = "voluntary_sparring"
const RT_SPARRING_ENCOUNTER_ID: String = "encounter.qinghe.duel_rival"
const RT_SPARRING_POLICY_ID: String = "qinghe_voluntary_sparring_v1"
const RT_ACTIVE_BATTLE_KEYS: Array[String] = [
	"schema_version", "battle_id", "attempt_seq", "seed", "context_kind", "encounter_id",
	"participant_map", "player_actor_id", "world_revision_hash", "mapping_version",
	"setup_hash", "ruleset_id", "ruleset_version", "content_hash", "content_directory",
	"scenario_id", "setup_snapshot",
	"checkpoint_payload", "checkpoint_seq", "return_context", "frozen_cost_policy",
]
const RT_SETTLEMENT_RECEIPT_KEYS: Array[String] = [
	"schema_version", "battle_id", "attempt_seq", "outcome_hash",
	"settlement_policy_version", "receipt_payload",
]
const RT_ORDINARY_ACTIVE_BATTLE_KEYS: Array[String] = [
	"schema_version", "battle_id", "attempt_seq", "seed", "context_kind", "encounter_id",
	"participant_map", "player_actor_id", "world_revision_hash", "mapping_version",
	"setup_hash", "ruleset_id", "ruleset_version", "content_hash", "content_directory",
	"scenario_id", "setup_snapshot", "checkpoint_payload", "checkpoint_seq", "return_context",
	"frozen_cost_policy", "trigger_id", "source_admission_id", "reward_snapshot",
]
const RT_REWARD_SNAPSHOT_KEYS: Array[String] = [
	"schema_version", "table_id", "table_hash", "item_definition_hashes",
]
const RT_ORDINARY_RECEIPT_PAYLOAD_KEYS: Array[String] = [
	"schema_version", "context_kind", "trigger_id", "encounter_id", "source_admission_id",
	"result", "world_result", "combat_tick", "combat_tick_limit", "checkpoint_state_hash", "source_pins", "player",
	"record_before", "record_after", "enemy_resources", "downed_enemy_ids", "loot_report",
	"loot_cursor_before", "loot_cursor_after",
]
const RT_RETURN_CONTEXT_KEYS: Array[String] = ["screen_id", "tile_id"]
const RT_FROZEN_COST_POLICY_KEYS: Array[String] = [
	"policy_id", "preserve_hp_loss", "preserve_qi_loss", "existing_injury_policy",
	"new_loot", "assault", "world_death", "surrender_ends_attempt",
]
const A_HE_TEA_LAST_DAY_KEY: String = "a_he_tea_last_day"
const A_HE_TEA_GRAIN_COST: int = 1
const A_HE_TEA_SATIETY_GAIN: int = 20
const A_HE_TEA_REASON: String = "qinghe_a_he_tea"
const QINGHE_INN_REST_COIN_COST: int = 5
const QINGHE_INN_REST_HP_GAIN: int = 30
const QINGHE_INN_REST_REASON: String = "qinghe_inn_short_rest"
const QINGHE_TOWN_KEYS: PackedStringArray = ["schema_version", A_HE_TEA_LAST_DAY_KEY]
const QINGHE_CIVIL_KEYS: PackedStringArray = ["schema_version", A_HE_TEA_LAST_DAY_KEY, "life"]
const QINGHE_RESPONSE_KEYS: PackedStringArray = ["schema_version", A_HE_TEA_LAST_DAY_KEY,
	"life", "response_jobs", "player_local_pose"]
const QINGHE_SCHEDULED_NPCS: PackedStringArray = [
	"npc.qinghe.a_he", "npc.qinghe.lin_wan", "npc.qinghe.lu_qing", "npc.qinghe.shen_shuoshu",
]

## 玩家 hp 上限的字段名（`player.hp_max`，**D-2**）。
##
## **⚠ 这是本棒最容易静默毁掉一切比值判断的地方，改之前读完**：`BattleAssembler._unit_state`
## （combat_lab，`battle_assembler.gd:131`）把运行时 `hp_max` 设成 **`max(entry_hp, 1)`** —— 也就是说
## **入场 hp 就是那一场的 hp 上限**。于是：
##   · 若只把战后 hp 写回 `player.stats.hp` 而不另存上限，一个 60/120 的角色下一场会变成
##     「满血、上限 60」，`hp/hp_max` 的比值判断（血条、残血提示、将来的 AI 阈值）全错**且测试全绿**；
##   · 反过来，若把 `outcome.units[].hp_max` **写回**本字段，因为它恒等于入场 hp，上限会**随伤害逐场棘轮
##     下降**（120→60→30…）——同一个坑的镜像。故本字段**只由 `new_game` 播种、战后一律不写**
##     （`advance_after_battle` 只写 `player.stats.hp`）；将来有成长系统时由那条通道经 Reducer 抬它。
##
## **X6 起本字段有了第二个写入者，读这一段之前先读上面那条警告**：`rally()`（勉强起身）会把它
## **减去常量 `COLLAPSE_HP_MAX_COST`**。**它不属于上面警告要防的那一类**，判据是「这个数从哪来」：
##   · 警告防的是**从战斗产物读回来**的 hp_max（`outcome.units[].hp_max` 恒等于入场 hp → 随伤害棘轮下降，
##     且每一场都写）；
##   · `rally` 写的是**本 lab 自己定的一个常量减法**，与任何战斗输出无关，且**只在玩家按下那颗按钮时**发生。
##
## **Y3 起本字段有了第三个写入者，而不变量的形状随之改过一次，读这一段**：`_outcome_deltas` 的 ①b
## （谷底的败仗不再免费）在「玩家被打倒且这一场扣掉的血少于一次起身的价钱」时，把差额折成本字段。
## 于是不变量**不再**是「只有 `rally` 一条减路」，而是收紧成一条**按来源**下判据的：
##   **本字段只减不增；每一条减路都必须是「本 lab 常量与 `outcome` 里已夹取过的量」之间的算术，
##   永远不许把 `outcome.units[].hp_max` 读回来。**
## 前半句挡住成长/回血通道偷偷抬它，后半句挡住上面那条棘轮 —— 而棘轮才是这段警告真正要防的东西。
## 今天的两条减路：`rally`（常量 `COLLAPSE_HP_MAX_COST`）· `_outcome_deltas` ①b（**Y4 起也是同一个常量**）。
## **两条都夹在 `COLLAPSE_HP_MAX_FLOOR` 上**，故「折到底 = 24」这条既定事实一位没动。
##
## **Y4（2026-07-30）给本字段加了第三句，而这一句是可机械检验的**：
##   **`player.hp_max ≡ COLLAPSE_HP_MAX_FLOOR (mod COLLAPSE_HP_MAX_COST)`** ——
##   永久气血上限只按「一次起身」这个**面额**变动，不收零头。出生值 120 = FLOOR + 4×COST 播下它；
##   `rally` 减一整份；`_outcome_deltas` ①b 收一整份（或恰好把上限推到下限）。
##   **为什么这条不变量值钱**：世界屏印的分母就是它，而「你还能倒下几次」= `(hp_max − 24) / 24`
##   —— 分母一旦离开刻度，那个心算就做不了，X6 的设计承诺当场失效。
##   理由与被否掉的替代见 `collapse_bruise` 的 Y4 段。门 `test_the_cap_only_ever_moves_in_whole_stand_ups`。
## `test_game_state` 的门也随之从「战后一个字都不写」改成「战后**只在被打倒那一支**写、且写的是那条算术」。
##
## **代价（诚实记账）**：战斗**内部**的 hp_max 仍是入场 hp（combat 侧派生，skeleton 改不了），故带伤入场时
## 场内治疗上限也随之变低。本字段管的是**持久层与 UI 的比值**，不是场内上限。
const PLAYER_HP_MAX_KEY: String = "hp_max"
## 「重伤」阈值（**万分比**，硬约束 #3：sim/规则数值用整数，不用浮点）。hp * 10000 <= hp_max * 本值 即重伤。
## 只影响世界屏的提示文案，不参与任何结算。
const LOW_HP_BP: int = 3000
## 能行动的最低气血（**D-13**）：hp ≥ 本值 才做得了「消耗世界资源」的动作，见 `can_act`。
## **X6 起它多了第二个身份**：`rally` 把倒下的玩家扶回来时落到的**就是这个数** —— 「最低可行动状态」
## 不另立一个阈值，而是恰好等于「能不能行动」那条线本身（多一点都是白送的血）。
const MIN_ACTION_HP: int = 1

# ---------- 气血归零的最小可逆占位语义（X6，2026-07-29 —— 第五轮评审 §④ 解除阻塞） ----------
#
# **这一段落的是占位，不是答案。** 「hp 归 0 之后该发生什么」（A 死亡重开 / B 被擒送医 / C 强制休养）
# 仍是 STATUS 顶部那张表里**待用户拍板**的决策。第五轮评审判定「挂着不决定」是**体面停顿** ——
# 把一个可局部封口的问题升级成了不可推进的产品公投 —— 并把判据换掉了：
#   · 旧判据「主动把血打空**永远**不划算」**过强而且不一定对**：它要求机制不存在可利用边界，
#     而不是要求它总体不成为优势策略（玩家可能利用濒死触发逃脱/转移/资源转换，那些不该被提前封死）。
#   · **现行判据**：不得让「主动归零」成为**低成本、可重复、且支配正常恢复与补给**的最优策略。
#
# **要落的四条最小语义**（叙事包装留给后续）：
#   ① 归零后**退出当前遭遇** —— **本仓已结构性成立、本段一行都不用写**：一场战斗 = `battle_context` 里
#      那唯一一次 `BattleSim.resolve`，屏只播放战报、打完按「返回」回世界屏（ADR-0005 #9）。skeleton
#      根本没有「留在遭遇里」这个状态，故这一条是既成事实而不是待实现项（**写下来是为了别有人日后
#      再实现一遍**）。
#   ② 扣一个**明确的**成本 —— 见 `COLLAPSE_HP_MAX_COST`。
#   ③ 恢复到**最低可行动**状态 —— `MIN_ACTION_HP`，见 `rally`。
#   ④ **重复归零不得有净收益** —— 由 ② 的单调性保证，门在 `test_game_state` 的差值钉。
#
# **成本为什么选「气血上限」而不是天数/物品/金钱**（这是本段最要紧的一条决定）：
#   · **天数 ✗**：`wanted` 衰减 / `resource_pools` 恢复 / 搜刮冷却**三条都随天数变好**，推进天数是**负代价**
#     —— P1 已经踩过一次（EXEC_PLAN 原文：「推进 `current_day` 表示服刑」是错的，它反而加速通缉消退）。
#     ROADMAP 的贯穿纪律「给每条随时间变好的机制配一条随时间变差的」在这里直接判它出局，
#     候选 C（强制休养）被评为「最危险」也是同一个理由。
#     🔴 **V-1b（2026-07-31）订正上面这一句的前提，但结论不变**：天数轴上现在有了第一条**随天数变差**的
#     机制（`scavenge_cooldown_days`，见本文件下方那一段），故「三条都随天数变好 / 推进天数是负代价」
#     **不再逐字成立** —— 今天是**三条变好 + 一条变差，净方向仍未定**。
#     **X6 的选择因此照旧**：一个净方向未定的量不是干净的价码（收多了可能反而是奖励），
#     而气血上限那三条理由（人人都有 / 只降不升 / 玩家早就在看它）一条都没被削弱。
#     候选 C（强制休养）也照旧最危险 —— 它送的是**天数**，而三条变好里的 wanted/law_heat 衰减一位没动。
#   · **物品 / 金钱 ✗**：它们是**越穷越便宜**的价目表 —— 空行囊时代价恰好为 0，而「归零」正是穷人才做的事。
#     设计评议已经把这条诊断写进 STATUS：**败北的价码是一张越穷折扣越大的价目表**。拿它们收费等于
#     在最需要收费的那一档免单。（顺带：本项目**没有**金钱字段，加一个要 bump 存档版本 + 造消费面。）
#   · **气血上限 ✓**：① **人人都有、永远收得到**，而且**越穷相对越贵**（同样 24 点，对 120 上限是 20%、
#     对 48 上限是 50%）—— 恰好把上面那张「越穷越便宜」的价目表反过来；② **只降不升**：全项目没有任何
#     成长/恢复通道会抬它（`PLAYER_HP_MAX_KEY` 那段警告钉着「战后一律不写」，X6 是它**唯一**的写入者，
#     且写的是常量减法、**不是**从 outcome 读回来的值 —— 那才是那段警告要防的棘轮）；③ **玩家早就在看它**
#     —— 世界屏的「气血 h/m」那个分母就是它，代价一落地当场可见，不必新造一个仪表。
#
# **它为什么不支配正常补给**：起身只把 hp 抬到 1，而金创药 +10 / 回魄丹 +30 且**不动上限** ——
# 有药时喝药在每一个维度上都严格更好。故「主动归零」永远只是「没药时的最后一条路」，不是划算的路。
#
# **可逆性（替换点）**：整个占位 = 两个常量 + `can_rally`/`rally`/`rallies_left`/`hp_max_scar` 四个函数 +
# `SkeletonMain._on_rally_requested` + 世界屏那一颗 `%Rally` 按钮。拍板 A/B/C 时**替换的就是这一组**：
#   · **A（死亡重开）**：`rally` 换成「结束本局」（删档/封档），按钮文案换成「重开一局」；
#   · **B（被擒送医）**：`rally` 换成 `ClLawSim` 的被擒结算 + 推进天数 + 醒来 hp 下限；
#   · **C（强制休养）**：`rally` 换成「休养 N 天」—— **但那会重新引入「随天数变好」**，本段两个常量与
#     差值钉在那一刻会红着提醒，这正是「可逆」要的形状（替换要走正门，不是绕过去）。
# **没有被替换掉的东西**：`can_act` 那道 D-13 力竭闸**一行未改**；上限折损到底之后玩家仍然落回
# D-13 那个「无药即死局」的终局态 —— 也就是说本段是**插在中间的一层缓冲**，不是把终局问题掩盖掉。

## 一次「力竭倒地后勉强起身」永久折损的气血上限。**这是本占位语义唯一的成本，也是玩家看得见的那个量。**
##
## **24 = 出生上限 120 的 1/5**（`PLAYER_SEED_STATS.hp`）。取这个粒度的两条理由：
##   · **足够贵**：一次归零烧掉整局气血预算的 20%，任何人都不会把它当补给用；
##   · **次数有限且数得清**：120 → 96 → 72 → 48 → 24，**满血一局恰好起得来 4 次**（见 `rallies_left`），
##     之后落回 D-13 的力竭终局。「还能倒下几次」是一个玩家心算得出来的小整数，而不是一条渐近曲线
##     —— 按比例折损（如每次 −10%）永远折不到底，那就成了**无限次**的第二条命。
## **常量减法、不读 outcome**：`PLAYER_HP_MAX_KEY` 那段警告里的棘轮坑，来源是「把战斗里派生的 hp_max
## 写回持久层」；本常量与战斗结果无关，故不属于那一类。
const COLLAPSE_HP_MAX_COST: int = 24
## 气血上限的**下限**：折到这里就折不动了，`rally` 从此拒绝 —— 玩家落回 **D-13 那个一字未改的力竭态**
## （有药可服 → 还能玩；无药 → 死局，屏上明说「此局已成死局，只能重开一局」+ `%Back` 指出重开的入口）。
## **那个终局正是 A/B/C 要接管的东西，X6 刻意不把它掩盖掉**，只在它前面插一层明码标价的缓冲。
##
## **= COST 不是巧合**：判据写成「折完之后不得低于本值」，于是最后一次起身恰好落在下限上，
## 序列干净可数（120 → 96 → 72 → 48 → 24），满血一局恰 4 次。
##
## ---- **下限取 24 的依据是实测的，不是「看着差不多」**（一次性探针，走运行时同一条路
## `world_battle_setup` → `battle_context` 那唯一一次 resolve，每格 200 个战斗种子、零策略参与，
## 同 X4 §二 B1 的做法；探针跑完即删，读数抄在这里）----
##
## | 入场血/上限 | 破庙拾荒客 | 废镖局盗宝贼 | 竹林道埋伏 | 金刚尊者 | 黑风寨巡逻队 |
## |---|---|---|---|---|---|
## | **12** | **178/200** | 2/200 | 6/200 | 1/200 | 0/200 |
## | **24（本常量）** | **189/200 = 94.5%** | 7/200 | 11/200 | 1/200 | 0/200 |
## | 48 | 196/200 | 22/200 | 23/200 | 4/200 | 0/200 |
## | 120（对照 = 满血） | 200/200 | 143/200 | 96/200 | 77/200 | 0/200 |
##
## **这张表回答的是「折到底之后局面还可玩吗」，答案是「可玩但残废」，而且有两条要点**：
##   · **不是「所有遭遇都必败」** —— 破庙拾荒客在上限 24 上仍是 **94.5% 打赢且活着走出来**（平均终局
##     气血 21.7/24），而它恰好是 X4 点名的**唯一安全练级点**，且就在破庙 —— 秘籍掉表与 boss 的同一格。
##     故折到底的玩家仍有一条真实（虽然难看）的循环：在破庙搜刮 → 拿药 → 继续。
##     **这一条是把「死局换个名字」与「残废但还能动」分开的判据**（D-13 当初改掉「（力竭，再战必败）」
##     那句话，就是因为它在描述前者）。
##   · **把下限抬高几乎买不到可玩性**：24 → 48 只把竹林道埋伏从 5.5% 抬到 11.5%、废镖局从 3.5% 到 11%。
##     **真正卡住可玩性的是内容的杀伤曲线（按满血 120 标定），不是这个常量**——那在 world_tile_lab /
##     combat_lab，不在本 lab 范围（记 STATUS）。既然抬高换不来可玩性，就选让玩家**多几次可数的机会**
##     的那一档（4 次 vs 48 的 3 次）：「还能倒下几次」是这层语义里玩家唯一能拿来规划的东西。
const COLLAPSE_HP_MAX_FLOOR: int = 24

## **本局的种子**（D-17a）：把「这一局是哪一局」从编译期常量提升为 GameState 的一等输入。
##
## **病灶**（D-16 实测，`reports/d16_loopsim_seed1.md`）：`new_game()` 恒播 `next_seed = BASE_SEED = 1`，
## 而 Main 的世界 RngService 也恒用 `BASE_SEED` 开流 → **每个玩家的每一局都逐位相同**。于是「新游戏 →
## 清河镇只有竹林道一个邻居 → 必触 `enc.qinghe.bamboo_ambush` → 战斗种子 1 → seed 1 是必败那场 →
## 0 血 → D-13 力竭闸 → 空行囊 → 无任何合法动作」这条链是**确定性的**：它不是「运气不好」，
## 是所有人共用同一条已知必败的世界线。
##
## **本键真修的是「每一局都相同」这一件事，不修死锁本身**（后者要么是 STATUS 顶部那张 A/B/C 三候选表
## 待用户拍板，要么在内容侧，都不在 skeleton 一家范围内）。但它是**前置条件**：今天即使加一颗
## 「重开一局」按钮，按下去也仍是逐位相同的那场必败 —— 本键把那面不可证伪的墙换成一次掷骰。
##
## **两处消费点**（缺任何一处这条改动就只做了一半）：
##   ① `new_game(run_seed)` 用它播 `next_seed` —— 战斗线（首战种子）；
##   ② `SkeletonMain._get_world_rng()` 用 `run_seed(state)` 开世界 RngService —— 世界线（遭遇在第几天撞上）。
##
## **不经 Reducer 写**（硬约束 #1 的正确读法）：它是 `new_game` 播种的**初始值**，与 `schema_version` 同类——
## 一局开始时定下、此后一位不变，没有任何 WorldDelta 的 `target_path` 指向它（源码扫描门钉着）。
##
## **存在性可选**（同 `RNG_CURSORS_KEY` 的既定模式）：v4 老档没有这个键、且**不进迁移链**——缺失即降级为
## `BASE_SEED`（= 今天的行为，逐位不变），**不判损坏**。键存在时才校验 TYPE_INT 且 ≥0。
## 故本键**不进 `INT_KEYS`**（那是无条件必填的类型集）。
const RUN_SEED_KEY: String = "run_seed"

## 字段集合唯一权威（顺序固定，决定 is_valid 的未知键守卫）。**world_rng_cursors 与 run_seed 是可选字段**
## （旧档缺失合法，见 is_valid）——但仍登记进本表，否则会被未知键守卫误杀；new_game() 也一并播种使 drift 门对齐。
const STATE_KEYS: PackedStringArray = [
	"schema_version", "battles_fought", "next_seed", "current_day", "player_tile", "world", "player",
	"wanted",
	COIN_KEY, SATIETY_KEY, MORALE_KEY, COMMODITIES_KEY,
	RNG_CURSORS_KEY,
	INVENTORY_KEY, SCAVENGED_KEY,
	RECORD_KEY,
	RUN_SEED_KEY,
	QINGHE_TOWN_KEY,
	NEXT_ATTEMPT_SEQ_KEY, ACTIVE_BATTLE_KEY, SETTLEMENT_RECEIPTS_KEY,
]
## Envelope14 conditional root keys do not leak into historical defaults.
const CONDITIONAL_STATE_KEYS: PackedStringArray = [MARTIAL_BUILD_KEY, ESCORT_LEDGER_VISIT_KEY, ESCORT_LEDGER_PROGRESS_KEY, COMPANIONS_KEY, MASS_GRAVE_COMPANION_VISIT_KEY, RESIDENT_RESOURCES_KEY, BAMBOO_FIELD_VISIT_KEY]
## STATE_KEYS 的子集：值须为整数的字段（world/player_tile/player/world_rng_cursors 另有各自的类型校验，见 is_valid）。
const INT_KEYS: PackedStringArray = [
	"schema_version", "battles_fought", "next_seed", "current_day",
	COIN_KEY, SATIETY_KEY, MORALE_KEY, NEXT_ATTEMPT_SEQ_KEY,
]

## 首战种子。RngService 按 FNV 从 world_seed 派生各命名流，故 seed N 与 N+1 给出完全不同的战斗
## （不必大步长解耦）。改它 = 改「新游戏第一场」，不影响存档兼容。**WT7a 起也是世界 RngService 的
## 根种子**（Main 持有的 _world_rng，见 main.gd）——两者各自开独立 RngService 实例，互不干扰
## （不同命名流由实例内 FNV 派生隔离），共享同一常量只是「新游戏的确定性起点」这层意思的复用。
const BASE_SEED: int = 1

## 新游戏的出生 tile（须 ∈ world_tile_lab 清河县 seed 内容，WT5 已交付）。
const WORLD_START_TILE: String = "tile.qinghe.town"
## 清河县 seed tile 内容目录（world_tile_lab CONTRACT §输出类型 登记的公共面：data/tiles/*.json）。
const TILES_DIR: String = "res://labs/world_tile_lab/data/tiles/"
## 罪行 def 内容目录（crime_law_lab 的 data/crimes/*.json 公共面——读对方 data/ 是公共面消费，
## 同 _seed_world_tiles 读 world_tile_lab data/tiles、combat data/encounters 的惯例；不引对方 loader 逻辑，
## 各消费者独立走该 def 类型自己的 from_json_string，见 CONTRACT §输入「为什么不自己走 data/ 目录读 def」例外条）。
const CRIMES_DIR: String = "res://labs/crime_law_lab/data/crimes/"
## 物品 def 内容目录（loot_lab 的 data/items/*.json 公共面，同 CRIMES_DIR/TILES_DIR 的「读对方 data/ 是
## 公共面消费」惯例；只走 LtItemDef.from_json_string，不引对方 loader 逻辑）。**本 lab 只读、绝不写。**
const ITEMS_DIR: String = "res://labs/loot_lab/data/items/"
## 掉表 def 内容目录（loot_lab 的 data/loot/*.json 公共面，同上）。tile 的 `loot_tables[]` 里的 `loot.*`
## 引用在此解析成 LtLootTableDef。**本 lab 只读、绝不写。**
const LOOT_TABLES_DIR: String = "res://labs/loot_lab/data/loot/"
## 状态（词条）def 内容目录（combat_lab 的 data/statuses/*.json 公共面——skeleton CONTRACT §输入 ②
## 已把 `data/{encounters,skills,statuses,mindlaws,arenas}/*.json` 与 `StatusDef.from_json_string` 登记为
## 「查内容：把 report 里的 ID 翻成人话」那一类入口，**只取 `display_name`，不参与任何结算**）。
## 与 `BattleAssembler.STATUSES_DIR` 同一目录、**刻意各自声明**（同 `LtItemDef.STAT_MOD_KEYS` 与
## `SkeletonBattleLog.STAT_TEXT` 的分工）—— 两者漂了由 `test_game_state` 那道 drift 门报，见
## `load_status_names`。**本 lab 只读、绝不写。**
const STATUSES_DIR: String = "res://labs/combat_lab/data/statuses/"
## 可见度提升目标档位字面量（同 WorldGrid.VISIBILITY_RANK 的枚举值——不新增常量，直接复用 WorldTileState
## 已冻结的 VISIBILITIES 词汇；只在本类抄一份供调用点语义化命名，非另立权威）。
const VIS_KNOWN: String = "known"
const VIS_ROUGH: String = "rough"

# ---------- 匪患披露（D-18：把「这一格会不会打起来」按可见度分档摆到玩家眼前） ----------
#
# **为什么这件事值得做**：外部对抗评审对世界屏的定性是「邻接按钮只显示地名和可见度，不显示遭遇率、
# 难度或推荐 build……玩家没有侦察、撤退或确认窗口」。评议否掉了「遭遇确认屏 + 退走通道」（退走
# 5.00 hp/天 > 干净分支 4.96 hp/天 = **第四次免费机制**），但留下了它可保留的那一半：**披露**。
#
# **这一半为什么是「纯信息、零经济」**：本段只把 GameState 里**已经存在**的数（tile 的
# `bandit_activity` 与 `visibility`）翻译成玩家读得懂的话。它**不新增任何动作**（没有新按钮、没有
# 新信号、没有新的 WorldDelta 通道）、**不改任何速率**（遭遇率/失血/掉落/天数一个字都没动）——
# 出行仍然是「按下去就走，走到哪算哪」。故它不可能成为第四次「可重复、收益为正、代价为零」的机制。
#
# **分档跟着可见度走**，于是「探过的地方情报更好」第一次有了玩法含义（此前四档可见度只是四个中文词）。

## 披露模式（按可见度分三档）。**是 skeleton 的局部 UI 词汇**，同屏幕 id 一样不进 docs/ids_and_tags.md
## （lab CLAUDE.md 有先例：「屏幕 id 是本 lab 局部 UI 词汇，不进 docs/ids_and_tags.md」）。
const BANDIT_HIDDEN: String = "hidden"   # unknown：一无所知，连粗略档都给不出
const BANDIT_BAND: String = "band"       # rough：只给粗略档（稀少/常有/猖獗）
const BANDIT_EXACT: String = "exact"     # known/insight：给准数（万分比 → 百分比）

## 粗略档四档的枚举（`band` 模式下用；中文在 `SkeletonBattleLog.BANDIT_BAND_TEXT`，同 VISIBILITY_TEXT 分工）。
const BANDIT_BAND_NONE: String = "none"        # 恰好 0：这地方根本不会打起来
const BANDIT_BAND_SPARSE: String = "sparse"    # (0, 2000]  ≤20%
const BANDIT_BAND_COMMON: String = "common"    # (2000, 5000] 20%~50%
const BANDIT_BAND_RAMPANT: String = "rampant"  # (5000, 10000] >50%

## 粗略档的两个门限（万分比，硬约束 #3 整数/定点）。取 20% / 50% 两个整数分界，**不是拍脑袋**：
## 它把清河县 5 个 seed tile 分成四档且**玩家真站得到的那几个分岔上两边不同档** ——
## 清河镇 0（太平）· 破庙 2000（稀少）· 废弃镖局 2500（常有）· 竹林道 3000（常有）· 黑风寨 8000（猖獗）。
## 站在竹林道时两个未探邻居（破庙 稀少 / 废镖局 常有）**分属不同档** = 粗略情报也能支撑一次选择；
## 站在破庙时黑风寨（猖獗）与竹林道（已探，准数）同样分得开。门限若挪到把它们并成一档，
## 「粗知」这一档就只剩装饰。
const BANDIT_SPARSE_MAX_BP: int = 2000
const BANDIT_COMMON_MAX_BP: int = 5000

const SOURCE: String = "skeleton"

## 玩家角色状态种子（WT7b：GameState 首个玩家侧字段——出行触发遭遇时装配 EncounterSetup 的玩家来源）。
## **MVP 最小面 = 可变战斗态（stats 七维）+ 装配的 loadout**——身份/名字（display_name）不落 GameState，
## 由遭遇模板的玩家单位携带（在 combat 内容文件里，缺字门覆盖；GameState 里存中文字面量会绕过缺字门，
## 故刻意不存）。SkeletonWorldEncounter.assemble 用本字段**覆盖**遭遇模板玩家单位的 character.stats +
## loadout_id，其余（名字/站位/roles…）保留模板值。数值 = 与 duel_rival/skirmish seed 的陈羽同（provisional，
## 战斗平衡归 combat_lab；本 session 只证明「玩家当前 stats 从 GameState 流进战斗」这条链）。全整数 = canonical。
## **D-2 起 `stats.hp` 不再是静态种子**：它是「当前血」，战后由 `advance_after_battle` 经 Reducer 写回
## （本常量只作**出生值** + 只读查询的兜底）；上限另存 `player.hp_max`（见 PLAYER_HP_MAX_KEY 的棘轮警告）。
## `stats.inner` remains the base Qi cap; `player.current_qi` is the durable
## expendable resource. The other non-HP stats still use their seed values.
const PLAYER_LOADOUT: String = "npc.qinghe.chen_yu"
const PLAYER_SEED_STATS: Dictionary = {
	"hp": 120, "stamina": 0, "inner": 60, "attack": 24, "defense": 12, "speed": 14, "evasion": 8,
}

## 战前可选的 build 候选表（S3：把「换一套 build」从**硬编码常量**变成玩家真能做的选择——
## charter「核心乐趣验证」四个名词里的一个）。**元素 = combat_lab `data/loadouts/*.json` 的
## `character_id`**（内容 ID 串，非跨 lab 类 import，同 `PLAYER_LOADOUT`/`PURSUIT_PLAYER_LOADOUT` 惯例）。
##
## **为什么候选表在 skeleton 侧而不是从 loot_lab/combat_lab 现查**：敲 `LoadoutDef` 类名会撞
## `check_lab_boundary`（它不在白名单，属 L11 的契约扩张），而 combat 的 34 个 loadout 里绝大多数是
## **敌方 kit / 平衡测试变体**，「哪几个是玩家能练的武学」是 skeleton 的**玩法策展**决定，不是内容库的属性。
## 中文名/说明在 `SkeletonBattleLog.BUILD_NAME`（缺字门只扫 const 表，见 CLAUDE.md）——两表的 drift
## 由 `test_game_state` 的覆盖门锁死。
##
## **第 0 项必须 == `PLAYER_LOADOUT`**（新游戏起手 = 候选表的第一项，两处不同步则 drift 门红）。
## **四项的差异是实测的，不是拍脑袋**（`assemble` 注入 `PLAYER_SEED_STATS` 后、seed 1..200，
## 数字见本棒报告 / STATUS）：
##   · `chen_yu`（通用四招）：boss 38.5% · 竹林道埋伏 48.0% · 六扇门追捕 0%      —— 哪都能打、哪都不强
##   · `chen_yu.control`（控制流 AoE）：boss 0.5% · 埋伏 99.0% · 追捕 82.5%      —— 群殴之王、**boss 陷阱**
##   · `chen_yu.oneshot`（元素一击）：boss **98.5%** · 埋伏 60.0% · 追捕 0%      —— 打 `boss_jingang` 雷弱点的克制解
##   · `chen_yu.breakout_focus`（集火破网脱离）：boss 0% · 埋伏 4.0% · 追捕脱离 59.5% —— **逃课解**，只在有出口的围捕里成立
## 即：**没有全局最优 build**，换 build 是打不同的仗必须做的事——这正是 charter 那句话要的形状。
const BUILD_CHOICES: PackedStringArray = [
	"npc.qinghe.chen_yu",
	"npc.qinghe.chen_yu.control",
	"npc.qinghe.chen_yu.oneshot",
	"npc.qinghe.chen_yu.breakout_focus",
]

## build → **解锁它所需的已习得功法**（`skill.*`，空串 = 无条件可选）。**G1：把「刷地点」接到「换 build」上。**
##
## **为什么需要这张表**（第二轮复盘揪出的结构性问题 #2）：S3 让四套 build 第 0 天**全部免费可选**，而
## 元素一击 98.5% 直接赢 boss —— charter 那句「为了打一个 boss，愿意去**刷一个地点**……**换一套 build**」
## 在结构上**不成立**：不刷也一样赢。本表让三套非起手 build 各自吊在一本秘籍后面，而**四本秘籍全在
## `loot.qinghe.temple_relic`**（破庙掉表，正是 boss 自己那格）——于是「去刷那个地点」成为打赢 boss 的前置。
##
## **值是 `skill.*` 而非 `item.manual.*`**：解锁判据读的是 `inventory.learned_skills`（`LtLootLedger.learn`
## 写进去的就是秘籍的 `learn_skill_id`），故本表与台账同一词汇、判据是纯函数（不必为了判「能不能选」
## 去加载物品目录）。**要给玩家看「需要哪本秘籍」时**由 Main 反查目录（`_manual_name_for_skill`）——
## 展示侧才需要目录，判据侧不需要，两边各取所需且中文名不在 skeleton 侧复写一份（防与 data 漂移）。
##
## **映射是玩法策展，不是内容属性**（同 `BUILD_CHOICES` 本身的理由）：
##   · `chen_yu`（通用四招）：**无条件** —— 起手就有，否则新游戏一套武学都选不了；
##   · `chen_yu.oneshot`（元素一击·奔雷破罡，boss 98.5%）← `skill.fist.leiyin_quan`（**雷音拳谱**）：
##     同为雷劲一路，参悟雷音方能引奔雷；**这一条正是 charter 那句话的支点**（不刷破庙就打不过金刚尊者）；
##   · `chen_yu.control`（控制流·雷音震群，群殴之王）← `skill.palm.fugu_zhang`（腐骨掌谱）：蚀骨削防，控制一路；
##   · `chen_yu.breakout_focus`（脱离·集火破网）← `skill.palm.hantan_zhang`（**寒潭掌谱**）：该 loadout 首槽即寒潭掌。
## **`item.manual.xihun_zhang_pu`（吸魂掌谱）刻意不解锁任何 build**：秘籍数 > 可解锁 build 数是**好事**——
## 掉表里有「解锁用」的也有「纯战利品」的，玩家不会误以为每本都必然对应一套武学（记 STATUS 留给 L11 扩 build）。
##
## **不覆盖 `PURSUIT_PLAYER_LOADOUT`**：追捕时系统强制换的脱离 kit 是**战斗装配期的临场覆盖、不是玩家选择**，
## 走的是 `SkeletonMain._pursuit_player` 而非 `set_loadout`，故**不受本表门限约束**（没学任何秘籍的玩家
## 被追捕，仍必须拿到脱离 kit——否则 `5d2a84d` 修的「追捕必被擒」当场复发）。`test_skeleton_main` 有断言钉死。
##
## drift：`BUILD_CHOICES` 增删而本表没跟 → `test_game_state` 的覆盖门红；值指向一个没有任何秘籍教的
## `skill.*`（那套 build 将**永久不可达**）→ 同一份测试的内容门红。
const BUILD_UNLOCK_SKILL: Dictionary = {
	"npc.qinghe.chen_yu": "",
	"npc.qinghe.chen_yu.control": "skill.palm.fugu_zhang",
	"npc.qinghe.chen_yu.oneshot": "skill.fist.leiyin_quan",
	"npc.qinghe.chen_yu.breakout_focus": "skill.palm.hantan_zhang",
}

## 清河县 boss 的挂点（S3：charter 那句话里的 **boss**）。
## **`enc.*` 触发器 + combat 既有遭遇模板，零新战斗内容**：`enc.qinghe.jingang_trial`
## （world_tile_lab `data/encounter_triggers/`，本棒新增的唯一内容文件）的 `encounter_id` 指向
## **既有** `encounter.qinghe.pareto_boss_control`（S5 交付的 `npc.qinghe.boss_jingang`，280hp +
## `status.qinghe.jingang_bufang` 打包雷弱点 ×2 + 控制韧性 + 减伤 10）——`SkeletonWorldEncounter.assemble`
## 会用玩家当下 stats/loadout + 装备覆盖模板玩家占位，故模板里内嵌的那份玩家快照与 loadout 均被顶掉，
## 三份 `pareto_boss_*` 对本棒完全等价（只差被顶掉的 loadout_id），取字典序第一份。
##
## **为什么不挂进 tile 的 `encounter_tables`**（那才是「随机撞见」的机制）：boss 必须**可达且可重试**——
## 随机遭遇既不保证撞得到、也不该让玩家在赶路时被 280hp 的尊者伏击。故用「站在破庙 → 按钮挑战」的
## 确定性入口（世界屏 `boss_requested` → `SkeletonMain._on_boss_requested`），tile 内容零改动
## （`world_tile_lab/data/tiles/` 本棒一个字没动）。代价：「boss 在破庙」这条挂点关系落在 skeleton 常量里
## 而非 tile 内容——tile schema 没有「常驻强敌」字段，加字段属 world_tile_lab 的契约扩张，不在本棒范围。
const BOSS_TILE: String = "tile.qinghe.ruined_temple"
const BOSS_ENC: String = "enc.qinghe.jingang_trial"

## 战利品（**Q-1**）：`enc.*` 出行遭遇 → **打赢之后从他身上搜出来的那张既有掉表**（`loot.*`）。
##
## **为什么加这张表**（P-1 交回的那半件事）：在此之前，全仓**逐格收益只有一条通道** ——
## `tile.loot_tables → 搜刮`（P-1 §7.1 当时的全量枚举：`resource_pools` 当时零消费者 · `poi.*` 无内容集 ·
## 6 份 `crime.*` 定义里一个收益字段都没有 · **打赢不掉东西**）。于是 P-1 新加的两格
## `loot_tables: []` 是**纯成本格**，理性玩家没有理由去，而「去危险的地方」正需要一个理由。
## 本表把「打赢一场仗」做成**第二条收益通道**，而两条通道**付的是不同的货币**：
##   · **搜刮付天数** —— 每 tile 每天一次（`SCAVENGED_KEY`），而推进天数只能靠出行；
##   · **战利品付血** —— 打赢一场，而那一场是出行时按 `bandit_activity` 掷骰撞见的。
## 于是「多走一趟乱葬岗」第一次成为一个**有收益也有代价**的选择，而不是纯粹的税。
##
## ---- 三条硬纪律（每一条都挡着一个具体的坑，改这张表之前逐条读） ----
##
## **① 只挂「掷骰撞见的出行遭遇」，绝不挂玩家能按的按钮 —— 故 `BOSS_ENC` 刻意不在表内。**
## 这是本表最要紧的一条，而它是算出来的不是拍的：`can_fight_boss` 的注释明写 boss「**不设次数/冷却**」，
## 且 `_on_boss_requested` **不推进日、不掷世界 RNG** —— 也就是说站在破庙上可以在**同一天里无限重按**。
## 给它挂掉表 = 一个**完全不受天数约束**的物品印钞机（唯一的闸是血，而 `temple_relic` 有 36% 的金创药
## 会把那个闸自己撑住一部分）。出行遭遇则天然被两道既有闸锁住：每次要付 `travel_cost` 天、
## 且 `bandit_activity` 掷骰决定打不打得起来 —— **产出速率因此与搜刮一样被「天数」封顶**。
## 追捕遭遇（`ClLawSim.TIER_PURSUIT_ENC`）同样不在表内：那是「犯案 → 被追」的后果，
## 而犯案本身也是一颗不推进日的按钮，给它挂收益 = 造出「犯案→被追→打赢→捡尸」这条环。
##
## **② 值只准是**既有**掉表，本棒零新建 `loot.*`/`item.*`。** 这不是保守，是一道门的直接后果：
## `check_content` 的 **R8 反向覆盖**要求每个 `loot.*` **必须被某个 `tile.*` 的 `loot_tables[]` 引用**
## （schema `coverage.required_referrers: [{category: tile}]`），而 tile 内容不在本棒 owns。
## 故「给战利品专门写一张表」这条路需要**一行 tile 编辑或一处 schema 声明扩张**，本棒没有做，见报告。
##
## **③ 一个 `enc.*` 掉哪张表，判据是「他刚从哪儿弄来的东西」，不是「他站在哪一格」。**
## 两者对既有 5 格恰好重合，而**对 P-1 那两个新格恰好不重合，那正是这张表的全部价值**：
##   · **乱葬岗·盗尸贼 → `loot.qinghe.escort_scrap`**：乱葬岗 `[6,7]` 在废弃镖局 `[6,6]` **正南**，
##     他们扒的正是镖师的尸首 —— 于是那一格成为**四件甲那张表的第二个水龙头**，而它收的是血不是天数。
##   · **石佛崖·断臂罗汉 → `loot.qinghe.temple_relic`**：石佛崖 `[7,4]` 在破庙 `[7,5]` **正北**，
##     他是那一脉的僧人 —— 于是那一格成为**秘籍那张表的第二个水龙头**（而秘籍正是 `BUILD_UNLOCK_SKILL`
##     的前置，见那张表）。
## **两格因此从「纯成本」变成「用血换那张表」**，而玩家原本就必须为了同两张表去废镖局/破庙 —— 变的是
## 「还有第二条路，它更快也更疼」，不是「多了一张没人见过的表」。
##
## drift：`world_tile_lab/data/encounter_triggers/` 增删而本表没跟 → `test_world_encounter_trigger` 的
## 覆盖门红（那份测试不在 Q-1 owns，故本棒把同一件事钉在 `test_game_state` 的两条门上：
## 键必须是真触发器、值必须是真掉表、`BOSS_ENC` 与追捕 enc 必须不在表内）。
const BATTLE_SPOILS: Dictionary = {
	"enc.qinghe.bamboo_ambush": "loot.qinghe.bamboo_common",
	"enc.qinghe.blackwind_patrol": "loot.qinghe.blackwind_stash",
	"enc.qinghe.escort_chain_grab": "loot.qinghe.escort_scrap",
	"enc.qinghe.escort_ironclad": "loot.qinghe.escort_scrap",
	"enc.qinghe.escort_loot_split": "loot.qinghe.escort_scrap",
	"enc.qinghe.escort_looter": "loot.qinghe.escort_scrap",
	"enc.qinghe.escort_ledger": "loot.qinghe.escort_scrap",
	"enc.qinghe.mass_grave_companion": "loot.qinghe.escort_scrap",
	"enc.qinghe.grave_robbers": "loot.qinghe.escort_scrap",
	"enc.qinghe.stone_arhat": "loot.qinghe.temple_relic",
	"enc.qinghe.temple_scavenger": "loot.qinghe.temple_relic",
	"enc.qinghe.temple_thunder_guard": "loot.qinghe.temple_relic",
}


## 全新游戏的初始 state。**WT7a 起含世界宏观层起点**：current_day=0、player_tile=出生 tile、
## world.tiles 装配自 world_tile_lab 清河县 seed 内容（同 world_sim_runner._build_initial_state
## 惯例：不可变/可变字段一并落 GameState 全量，首版从简，见 world_tile_lab CONTRACT「GameState 落点」）。
##
## **`run_seed`（D-17a）= 这一局的种子**（见 `RUN_SEED_KEY` 的病灶段）。缺省 `BASE_SEED` 使既有约 185 个
## 调用点**逐位不变**；运行时由 `SkeletonMain._fresh_run_seed()` 注入一个真正随每局变化的值。
## **`next_seed` 播的是同一个值**：首战种子必须是本局的种子，否则「换一局」只换了世界线、战斗线仍是
## 那条已知必败的（D-16 记的正是「`--seed` 改不了第一场战斗的种子」）。
##
## **负数 → push_error + 回落 `BASE_SEED`**：宁可给一份能玩的基线，也不产一份 `is_valid` 当场判损坏的
## 新游戏（`is_valid` 对 present 的 run_seed 要求 ≥0；播一个负数进去 = 新游戏一出生就是坏档）。
static func new_game(run_seed: int = BASE_SEED) -> Dictionary:
	var seed_for_run: int = run_seed
	if seed_for_run < 0:
		push_error("SkeletonGameState.new_game: run_seed 不得为负（得到 %d）—— 回落 BASE_SEED %d" % [run_seed, BASE_SEED])
		seed_for_run = BASE_SEED
	return _arrive_at_start_tile({
		"schema_version": SCHEMA_VERSION,
		"battles_fought": 0,
		# 首战种子 = 本局的种子（不是 BASE_SEED）——见本函数与 RUN_SEED_KEY 的注释。
		"next_seed": seed_for_run,
		"current_day": 0,
		"player_tile": WORLD_START_TILE,
		"world": {"tiles": _seed_world_tiles()},
		# player.hp_max（D-2）= 出生时的 hp，**此后不随伤害变化**（见 PLAYER_HP_MAX_KEY 的棘轮警告）。
		# stats.hp 是「当前血」（战后由 advance_after_battle 经 Reducer 写回），hp_max 是「上限」——
		# 两个字段，不是一个；只落一个就会得到「满血但上限 60」或「上限逐场下降」的静默错误。
		"player": {
			"stats": PLAYER_SEED_STATS.duplicate(),
			"loadout_id": PLAYER_LOADOUT,
			PLAYER_HP_MAX_KEY: int(PLAYER_SEED_STATS["hp"]),
			PLAYER_CURRENT_QI_KEY: int(PLAYER_SEED_STATS["inner"]),
		},
		# 玩家通缉聚合子树（CL7a：crime_law_lab 接入的地基——空 wanted，同 world/player 是必填字段）。
		# 委托 crime_law_lab 的 canonical 播种器 ClWantedState.new_empty()（其类注释指定的 skeleton 集成落点），
		# 使「一种罪行给多少点/玩家累积成什么」的权威留在 crime_law_lab，本类只负责把它挂进 GameState 顶层。
		"wanted": ClWantedState.new_empty(),
		# ADR-0012：一次性播种生存/经济契约，避免每加一个余额就再 bump 一次存档版本。
		COIN_KEY: COIN_INITIAL,
		SATIETY_KEY: SkeletonSurvivalTick.SATIETY_INITIAL,
		MORALE_KEY: MORALE_INITIAL,
		COMMODITIES_KEY: {},
		# 新游戏世界流从 BASE_SEED 起，尚未消费 → 空游标快照（等价「无 world_rng_cursors 键」= 从头起，
		# 见 is_valid 的可选字段约定）。首次世界移动后由 Main._persist 并入退出前的游标。
		RNG_CURSORS_KEY: {},
		# 玩家持有聚合子树（L9a：loot_lab 接入的地基——空背包，同 world/player/wanted 是必填字段）。
		# 委托 loot_lab 的 canonical 播种器 LtInventory.new_empty()（其类注释指定的 skeleton 集成落点），
		# 使「背包/装备槽/功法台账长什么样」的权威留在 loot_lab，本类只负责把它挂进 GameState 顶层。
		INVENTORY_KEY: LtInventory.new_empty(),
		# 搜刮台账（L9a）：空 = 哪个 tile 都还没搜过。键随第一次搜刮由 Reducer 的 op:set 建叶子（父 dict 须先在，
		# 故此处必须播种 {} 而非省略）。
		SCAVENGED_KEY: {},
		# 战果台账（D-2）：空 = 一场都还没打过。同 scavenged，`defeated` 必须播种 {}（父 dict 须先在，
		# Reducer 的 op:set 只建标量叶子、不建中间 dict）。
		RECORD_KEY: new_record(),
		# 本局的种子（D-17a）：与上面的 `next_seed` 同值。**播它是为了「退出重进仍是同一局」**——
		# 只在内存里换种子而不落 state，读档后世界流会退回 BASE_SEED、与常量世界线合流。
		RUN_SEED_KEY: seed_for_run,
		QINGHE_TOWN_KEY: {
			"schema_version": QINGHE_TOWN_SCHEMA_VERSION,
			A_HE_TEA_LAST_DAY_KEY: -1,
		},
		# B02 durable-battle ledger is present in every current state, but remains empty until a
		# source-supported world entry is enabled. Attempt IDs are allocated only in a saved candidate.
		NEXT_ATTEMPT_SEQ_KEY: 1,
		ACTIVE_BATTLE_KEY: {},
		SETTLEMENT_RECEIPTS_KEY: {},
	})


## **出生格的那一次「到达」**（D-18）。`new_game` 直接把 `data/tiles/*.json` 的 seed 内容装进
## `world.tiles`，而磁盘上除清河镇外全是 `visibility: unknown` —— 于是**出生格的邻居在第 0 天是
## 「未知」，只因为 `new_game` 从没跑过一次「到达」**（`move_to` 才会跑 `_arrival_visibility_deltas`）。
## 玩家站在镇上明明看得见旁边那条竹林道，界面却说「未知」，而 D-18 要披露的匪患又按可见度分档 →
## 主入口第一屏必然什么都披露不了。
##
## **修法是复用既有的到达逻辑，不是在这里另写一份可见度规则**：本函数只是把 `move_to` 落位后那一步
## （`_arrival_visibility_deltas` → `Reducer.apply`）在出生点跑一次。本仓库已因「第二份真相源」翻过
## 三次车（D3 的截图工具自拼 context · D-5 的手搓 hp · D-16 的 harness 自实现循环），故这里一个
## `visibility` 字面量都不写。**同样经 Reducer**（硬约束 #1），不 mutate 那份字面量 state。
##
## 失败（世界装配不出来 / Reducer 拒绝）→ push_error 后**原样返回**：一份邻居仍是「未知」的新游戏
## 仍然完全可玩（那就是 D-18 之前的样子），比让「新游戏」整个起不来好。
static func _arrive_at_start_tile(state: Dictionary) -> Dictionary:
	var grid: Variant = assemble_world_grid(state)
	if grid == null:
		push_error("SkeletonGameState.new_game: 世界网格装配失败 —— 出生格可见度保持磁盘 seed 值（见上方 push_error）")
		return state
	var deltas: Array = _arrival_visibility_deltas(grid as WorldGrid, WORLD_START_TILE)
	if deltas.is_empty():
		return state
	var out: Variant = Reducer.apply(state, deltas)
	if out == null:
		push_error("SkeletonGameState.new_game: Reducer 拒绝出生格可见度 delta —— 保持磁盘 seed 值")
		return state
	return out


## Production may opt into the expanded profile explicitly. The historical
## new_game/state_defaults initializer remains the source for old consumers and
## migration defaults, so older missing-world saves cannot acquire new geography.
static func new_hex_game(run_seed: int = BASE_SEED) -> Dictionary:
	var initial := new_game(run_seed)
	var tiles: Dictionary = {}
	for tile_id: String in WorldQingheHexRegion.tile_ids():
		var definition := WorldQingheHexRegion.tile_definition(tile_id)
		if definition.is_empty():
			push_error("SkeletonGameState.new_hex_game: source tile unavailable: " + tile_id)
			return {}
		tiles[tile_id] = definition
	# Factory initialization owns this initial image; subsequent live changes use
	# reducers and Main's existing compare-and-save transaction.
	initial["world"] = {"tiles": tiles, "topology_id": WorldQingheHexRegion.TOPOLOGY_ID,
		"region_id": WorldQingheHexRegion.REGION_ID}
	var life: Dictionary = CivilLifeRules.initial_expanded_state()
	if not CivilLifeRules.is_valid(life):
		push_error("SkeletonGameState.new_hex_game: civil-life source initialization failed")
		return {}
	initial[QINGHE_TOWN_KEY] = {"schema_version": QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION,
		A_HE_TEA_LAST_DAY_KEY: -1, "life": life}
	initial = _arrive_at_start_tile(initial)
	# Fresh production construction owns this initial pair. Historical new_game,
	# migration defaults and loaded/pending saves retain their original children.
	var rich := plan_upgrade_rich_build(initial, RichCatalog.load())
	if not bool(rich.get("ok", false)):
		push_error("SkeletonGameState.new_hex_game: rich source initialization failed")
		return {}
	return rich["candidate_state"]


## Detached, deterministic candidate for a deliberate old-world expansion.
## No RNG is accepted or consumed, no save is written, and pending attempts are
## refused because every world byte is part of their source revision pin.
## The caller must compare-save this candidate against pre_state_hash before
## publishing it. All existing seven gameplay fields and historical receipts are
## preserved; only their source coordinates change and twelve new cells appear.
static func plan_qinghe_hex_expansion(state: Dictionary) -> Variant:
	if not is_valid(state) or not (state[ACTIVE_BATTLE_KEY] as Dictionary).is_empty():
		return null
	var pre_state_hash := StateHash.of(state)
	if pre_state_hash.is_empty():
		return null
	var world: Dictionary = state["world"]
	if world.size() != 1 or not world.has("tiles"):
		return null
	var tiles: Dictionary = world["tiles"]
	if tiles.size() != WorldQingheHexRegion.LEGACY_TILE_IDS.size() \
			or not WorldQingheHexRegion.LEGACY_TILE_IDS.has(String(state["player_tile"])):
		return null
	var legacy_coords := {"tile.qinghe.town": [5, 5], "tile.qinghe.bamboo_road": [6, 5],
		"tile.qinghe.ruined_temple": [7, 5], "tile.qinghe.blackwind_foothill": [8, 5],
		"tile.qinghe.abandoned_escort": [6, 6], "tile.qinghe.mass_grave": [6, 7],
		"tile.qinghe.stone_buddha_cliff": [7, 4]}
	for tile_id: String in WorldQingheHexRegion.LEGACY_TILE_IDS:
		if not tiles.get(tile_id) is Dictionary or tiles[tile_id].get("id") != tile_id \
				or tiles[tile_id].get("coords") != legacy_coords[tile_id]:
			return null
	var deltas: Array = []
	var transitions: Array[Dictionary] = []
	for tile_id: String in WorldQingheHexRegion.tile_ids():
		var expected: Variant = null
		var replacement: Dictionary
		if tiles.has(tile_id):
			expected = (tiles[tile_id] as Dictionary).duplicate(true)
			replacement = (tiles[tile_id] as Dictionary).duplicate(true)
			replacement["coords"] = WorldQingheHexRegion.source_coords(tile_id)
		else:
			replacement = WorldQingheHexRegion.tile_definition(tile_id)
			if replacement.is_empty():
				return null
		# WorldDelta carries scalar leaves only. Whole tile records, including
		# their coordinate arrays, use the existing exact-record reducer seam.
		transitions.append({"target_path": "world.tiles", "key": tile_id,
			"expected": expected, "value": replacement})
	for key: String in ["topology_id", "region_id"]:
		deltas.append(WorldDelta.from_dict({"target_path": WorldDelta.join_segments(["world", key]),
			"op": "set", "value": WorldQingheHexRegion.TOPOLOGY_ID if key == "topology_id" \
				else WorldQingheHexRegion.REGION_ID,
			"source_system": SOURCE, "reason": "qinghe_hex_region_expansion"}))
	var candidate_v: Variant = Reducer.apply_with_dictionary_transitions(state, deltas, transitions)
	if not candidate_v is Dictionary or not is_valid(candidate_v):
		return null
	var candidate: Dictionary = candidate_v
	var grid_v: Variant = assemble_world_grid(candidate)
	if not grid_v is WorldGrid:
		return null
	var discovery: Array = []
	for delta: WorldDelta in _arrival_visibility_deltas(grid_v as WorldGrid, String(state["player_tile"])):
		var segments: Array = delta.path_segments()
		if not WorldQingheHexRegion.LEGACY_TILE_IDS.has(String(segments[2])):
			discovery.append(delta)
	if not discovery.is_empty():
		candidate_v = Reducer.apply(candidate, discovery)
		if not candidate_v is Dictionary or not is_valid(candidate_v):
			return null
		candidate = candidate_v
	return {"schema_version": 1, "pre_state_hash": pre_state_hash,
		"region_id": WorldQingheHexRegion.REGION_ID, "candidate_state": candidate}


## Rich adoption is a separate source-checked reducer transaction. The current
## production initializer remains on V1 until every live caller is integrated.
static func plan_upgrade_rich_build(state: Dictionary, catalog: Dictionary) -> Dictionary:
	if not is_valid(state) or not (state[ACTIVE_BATTLE_KEY] as Dictionary).is_empty() or not bool(catalog.get("ok", false)):
		return _civil_failed("rich adoption requires a valid nonpending world and catalog")
	if RichInventory.is_valid(state[INVENTORY_KEY]):
		var source: Dictionary = RichInventory.validate_source(state[INVENTORY_KEY], catalog["item_defs"], catalog["affix_defs"])
		if not bool(source.get("ok", false)):
			return _civil_failed(String(source.get("diagnostic", "rich inventory source changed")))
		var current_source := MartialRules.validate_current(state[MARTIAL_BUILD_KEY], state[INVENTORY_KEY], MartialCatalog.load_catalog())
		if not bool(current_source.get("ok", false)):
			return _civil_failed(String(current_source.get("diagnostic", "current martial source changed")))
		return {"ok": true, "schema_version": 1, "pre_state_hash": StateHash.of(state),
			"candidate_state": state.duplicate(true), "already_upgraded": true, "diagnostic": ""}
	if state["player"]["loadout_id"] != "npc.qinghe.chen_yu":
		return _civil_failed("selected legacy preset has no lossless initial rich-build mapping")
	var inventory_plan: Dictionary = RichLedger.plan_adopt(state[INVENTORY_KEY], catalog["item_defs"])
	if not bool(inventory_plan.get("ok", false)):
		return _civil_failed(String(inventory_plan.get("diagnostic", "rich inventory adoption refused")))
	var martial := MartialRules.new_empty()
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(state, [], [
		{"target_path": "", "key": INVENTORY_KEY, "expected": state[INVENTORY_KEY], "value": inventory_plan["inventory_after"]},
		{"target_path": "", "key": MARTIAL_BUILD_KEY, "expected": null, "value": martial}])
	if not candidate is Dictionary or not is_valid(candidate):
		return _civil_failed("rich adoption candidate is invalid")
	var resolved: Dictionary = MartialRules.validate_current(martial, candidate[INVENTORY_KEY], MartialCatalog.load_catalog())
	if not bool(resolved.get("ok", false)):
		return _civil_failed(String(resolved.get("diagnostic", "initial martial source is unavailable")))
	return {"ok": true, "schema_version": 1, "pre_state_hash": StateHash.of(state),
		"candidate_state": candidate, "already_upgraded": false, "diagnostic": ""}


static func plan_save_rich_profile(state: Dictionary, chosen: Dictionary, name: String,
		profile_id: String, catalog: Dictionary, martial_catalog: Dictionary,
		timing_context: Dictionary = {}) -> Dictionary:
	var gate := _rich_plan_gate(state, catalog)
	if not gate["ok"]:
		return gate
	var gear: Dictionary = RichLedger.plan_replace_equipped(state[INVENTORY_KEY], chosen.get("equipment_by_slot", {}), catalog["item_defs"], catalog["affix_defs"])
	if not bool(gear.get("ok", false)):
		return _civil_failed(String(gear.get("diagnostic", "profile equipment is invalid")))
	var resolved: Dictionary = RichBuildResolver.resolve(state["player"], state[INVENTORY_KEY], state[MARTIAL_BUILD_KEY], chosen, catalog, martial_catalog, timing_context)
	if not bool(resolved.get("ok", false)):
		return _civil_failed(String(resolved.get("diagnostic", "profile effects are not executable")))
	var plan := MartialRules.plan_save(state[MARTIAL_BUILD_KEY], state[INVENTORY_KEY], chosen, name, profile_id, martial_catalog)
	return _compose_rich_plan(state, plan, state[INVENTORY_KEY])


static func plan_apply_rich_build(state: Dictionary, chosen: Dictionary, profile_id: String,
		catalog: Dictionary, martial_catalog: Dictionary, timing_context: Dictionary = {}) -> Dictionary:
	var gate := _rich_plan_gate(state, catalog)
	if not gate["ok"]:
		return gate
	var gear: Dictionary = RichLedger.plan_replace_equipped(state[INVENTORY_KEY], chosen.get("equipment_by_slot", {}), catalog["item_defs"], catalog["affix_defs"])
	if not bool(gear.get("ok", false)):
		return _civil_failed(String(gear.get("diagnostic", "profile equipment is invalid")))
	var resolved: Dictionary = RichBuildResolver.resolve(state["player"], state[INVENTORY_KEY], state[MARTIAL_BUILD_KEY], chosen, catalog, martial_catalog, timing_context)
	if not bool(resolved.get("ok", false)):
		return _civil_failed(String(resolved.get("diagnostic", "profile effects are not executable")))
	var plan := MartialRules.plan_apply(state[MARTIAL_BUILD_KEY], state[INVENTORY_KEY], chosen, profile_id, martial_catalog)
	return _compose_rich_plan(state, plan, gear["inventory_after"])


static func plan_delete_rich_profile(state: Dictionary, profile_id: String, catalog: Dictionary) -> Dictionary:
	var gate := _rich_plan_gate(state, catalog)
	if not gate["ok"]:
		return gate
	return _compose_rich_plan(state, MartialRules.plan_delete(state[MARTIAL_BUILD_KEY], profile_id), state[INVENTORY_KEY])


static func plan_study_rich_manual(state: Dictionary, manual_id: String,
		catalog: Dictionary, martial_catalog: Dictionary) -> Dictionary:
	if manual_id == ESCORT_LEDGER_MANUAL_ID:
		return _plan_study_escort_ledger_manual(state, catalog, martial_catalog)
	var gate := _rich_plan_gate(state, catalog)
	if not gate["ok"]:
		return gate
	if not catalog["item_defs"].has(manual_id) or RichInventory.count(state[INVENTORY_KEY], manual_id) < 1:
		return _civil_failed("study requires the actual owned manual")
	var learning: Dictionary = RichCatalog.learning(catalog["item_defs"][manual_id])
	if learning.is_empty():
		return _civil_failed("manual has no admitted study recipe")
	if learning.get("kind", "") == "skill":
		var learned: Dictionary = RichLedger.plan_learn_skill(state[INVENTORY_KEY], manual_id, catalog["item_defs"], catalog["affix_defs"])
		if not bool(learned.get("ok", false)):
			return _civil_failed(String(learned.get("diagnostic", "skill study refused")))
		var unchanged := {"ok": true, "build_after": state[MARTIAL_BUILD_KEY].duplicate(true),
			"receipt": learned["receipt"]}
		return _compose_rich_plan(state, unchanged, learned["inventory_after"])
	var unlock := MartialRules.plan_unlock(state[MARTIAL_BUILD_KEY], String(learning.get("kind", "")), String(learning.get("id", "")), martial_catalog)
	return _compose_rich_plan(state, unlock, state[INVENTORY_KEY])


## Own one non-equipment stack unit and its existing HP/satiety effects in the
## same reducer candidate. Low HP does not block recovery; terminal runs do.
static func plan_consume_rich_item(state: Dictionary, item_id: String,
		catalog: Dictionary) -> Dictionary:
	if not catalog.get("item_defs") is Dictionary:
		return _civil_failed("consumption requires the admitted item source")
	var definition: Variant = catalog["item_defs"].get(item_id, null)
	# Rich schema2 currently adds gear/books without a recovery vocabulary. Read
	# the schema1 source effects before descriptors hash a malformed source DTO.
	if not definition is LtItemDef or definition.schema_version != LtItemDef.SCHEMA_VERSION \
			or definition.id != item_id or definition.item_type != LtItemDef.CONSUMABLE_TYPE \
			or not definition.equip_slot.is_empty():
		return _civil_failed("consumption requires the actual owned non-equipment consumable")
	var effects: Dictionary = definition.consume_effects
	for key: Variant in effects:
		if typeof(key) != TYPE_STRING or not LtItemDef.CONSUME_EFFECT_KEYS.has(key) \
				or typeof(effects[key]) != TYPE_INT:
			return _civil_failed("consumable effects have no admitted source vocabulary")
		var bounds: Dictionary = LtItemDef.CONSUME_EFFECT_RANGES[key]
		if int(effects[key]) < int(bounds["min"]) or int(effects[key]) > int(bounds["max"]):
			return _civil_failed("consumable effect is outside its admitted source range")
	var gate := _rich_plan_gate(state, catalog)
	if not gate["ok"]:
		return gate
	if RichInventory.count(state[INVENTORY_KEY], item_id) < 1:
		return _civil_failed("consumption requires the actual owned non-equipment consumable")
	var deltas: Array = consume_effect_deltas(state, effects)
	if deltas.is_empty():
		return _civil_failed("consumable has no restorable resource")
	var taken: Dictionary = RichLedger.plan_take_stack(state[INVENTORY_KEY], item_id, 1,
		catalog["item_defs"], catalog["affix_defs"])
	if not bool(taken.get("ok", false)):
		return _civil_failed(String(taken.get("diagnostic", "consumable ownership changed")))
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(state, deltas, [
		{"target_path": "", "key": INVENTORY_KEY, "expected": state[INVENTORY_KEY], "value": taken["inventory_after"]}])
	if not candidate is Dictionary or not is_valid(candidate):
		return _civil_failed("complete consumable reducer candidate is invalid")
	return {"ok": true, "schema_version": 1, "pre_state_hash": StateHash.of(state),
		"candidate_state": candidate, "receipt": taken["receipt"].duplicate(true), "diagnostic": ""}


static func _rich_plan_gate(state: Dictionary, catalog: Dictionary) -> Dictionary:
	if not is_valid(state) or not RichInventory.is_valid(state[INVENTORY_KEY]) \
			or typeof(catalog.get("ok")) != TYPE_BOOL or not catalog["ok"] \
			or not (state[ACTIVE_BATTLE_KEY] as Dictionary).is_empty() or is_run_terminal(state):
		return _civil_failed("rich mutation requires a valid nonpending active run")
	if not catalog.get("item_defs") is Dictionary or not catalog.get("affix_defs") is Dictionary:
		return _civil_failed("rich mutation requires the complete admitted catalog")
	var source: Dictionary = RichInventory.validate_source(state[INVENTORY_KEY], catalog["item_defs"], catalog["affix_defs"])
	return {"ok": true} if bool(source.get("ok", false)) else _civil_failed(String(source.get("diagnostic", "inventory source changed")))


static func _compose_rich_plan(state: Dictionary, plan: Dictionary, inventory_after: Dictionary) -> Dictionary:
	if not bool(plan.get("ok", false)):
		return _civil_failed(String(plan.get("diagnostic", "martial operation refused")))
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(state, [], [
		{"target_path": "", "key": INVENTORY_KEY, "expected": state[INVENTORY_KEY], "value": inventory_after},
		{"target_path": "", "key": MARTIAL_BUILD_KEY, "expected": state[MARTIAL_BUILD_KEY], "value": plan["build_after"]}])
	if not candidate is Dictionary or not is_valid(candidate):
		return _civil_failed("complete rich-build reducer candidate is invalid")
	return {"ok": true, "schema_version": 1, "pre_state_hash": StateHash.of(state),
		"candidate_state": candidate, "receipt": plan.get("receipt", {}).duplicate(true), "diagnostic": ""}


## Loading old envelopes never performs this adoption. Main compare-saves this
## complete reducer image only after source validation and outside a pending battle.
static func plan_upgrade_civil_life(state: Dictionary) -> Dictionary:
	if not is_valid(state) or not (state[ACTIVE_BATTLE_KEY] as Dictionary).is_empty():
		return _civil_failed("civil-life adoption requires a valid nonpending world")
	var old_town: Dictionary = state[QINGHE_TOWN_KEY]
	if int(old_town["schema_version"]) in [QINGHE_CIVIL_SCHEMA_VERSION, QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION, QINGHE_RESPONSE_SCHEMA_VERSION, QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]:
		return {"ok": true, "schema_version": 1, "pre_state_hash": StateHash.of(state),
			"candidate_state": state.duplicate(true), "already_upgraded": true, "diagnostic": ""}
	var life: Dictionary = CivilLifeRules.initial_state()
	if not CivilLifeRules.is_valid(life):
		return _civil_failed("civil-life initialization is invalid")
	var town := {"schema_version": QINGHE_CIVIL_SCHEMA_VERSION,
		A_HE_TEA_LAST_DAY_KEY: old_town[A_HE_TEA_LAST_DAY_KEY], "life": life}
	var candidate_v: Variant = Reducer.apply_with_dictionary_transitions(state, [], [
		{"target_path": "", "key": QINGHE_TOWN_KEY, "expected": old_town, "value": town}])
	if not candidate_v is Dictionary or not is_valid(candidate_v):
		return _civil_failed("civil-life adoption candidate is invalid")
	return {"ok": true, "schema_version": 1, "pre_state_hash": StateHash.of(state),
		"candidate_state": candidate_v, "already_upgraded": false, "diagnostic": ""}


## Explicit nonpending continuation adoption, separate from envelope loading.
static func plan_expand_civil_roster(state: Dictionary, geometry: Dictionary) -> Dictionary:
	if not is_valid(state) or not state[ACTIVE_BATTLE_KEY].is_empty(): return _civil_failed("roster expansion requires a valid nonpending world")
	var town: Dictionary = state[QINGHE_TOWN_KEY]
	if town["schema_version"] in [QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION, QINGHE_RESPONSE_SCHEMA_VERSION, QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]:
		return {"ok": true, "already_upgraded": true, "pre_state_hash": StateHash.of(state), "candidate_state": state.duplicate(true)}
	if town["schema_version"] != QINGHE_CIVIL_SCHEMA_VERSION: return _civil_failed("civil life must exist before roster expansion")
	var plan := CivilLifeRules.plan_expand_roster(town["life"], geometry)
	if not plan.get("ok", false): return _civil_failed(plan.get("diagnostic", "roster expansion refused"))
	var next_town := {"schema_version": QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION, A_HE_TEA_LAST_DAY_KEY: town[A_HE_TEA_LAST_DAY_KEY], "life": plan["life"]}
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(state, [], [{"target_path": "", "key": QINGHE_TOWN_KEY, "expected": town, "value": next_town}])
	if not candidate is Dictionary or not is_valid(candidate): return _civil_failed("expanded roster reducer image is invalid")
	return {"ok": true, "already_upgraded": false, "pre_state_hash": StateHash.of(state), "candidate_state": candidate}


## Integer-semantic Variant rejects fractional runtime values before narrowing.
## The supplied working RNG is cloned, including travel's already-consumed world
## cursor; neither input is changed. Main owns publication and cursor adoption.
## Explicit nonpending adoption. Load/migration never initializes Town4 or pose.
static func plan_enable_civil_response(state: Dictionary, geometry: Dictionary,
		initial_pose: Dictionary) -> Dictionary:
	if not is_valid(state) or not (state[ACTIVE_BATTLE_KEY] as Dictionary).is_empty():
		return _civil_failed("civil response adoption requires a valid nonpending world")
	var town: Dictionary = state[QINGHE_TOWN_KEY]
	if town["schema_version"] in [QINGHE_RESPONSE_SCHEMA_VERSION, QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]:
		if not validate_civil_response_town(state, geometry): return _civil_failed("existing Town4 source is invalid")
		return {"ok": true, "already_enabled": true, "pre_state_hash": StateHash.of(state),
			"candidate_state": state.duplicate(true), "diagnostic": ""}
	if town["schema_version"] != QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION \
			or not CivilLifeRules.validate_source(town["life"], geometry):
		return _civil_failed("civil response adoption requires the actual expanded eight-person life")
	var source := CivilLifeRules.compile_source(geometry)
	if not CivilResponseJobs.pose_valid(initial_pose, source): return _civil_failed("initial local pose is not valid source ground")
	var next_town := town.duplicate(true)
	next_town["schema_version"] = QINGHE_RESPONSE_SCHEMA_VERSION
	next_town["life"]["schema_version"] = CivilLifeRules.RESPONSE_SCHEMA_VERSION
	next_town["response_jobs"] = {}
	next_town["player_local_pose"] = initial_pose.duplicate(true)
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(state, [], [{
		"target_path": "", "key": QINGHE_TOWN_KEY, "expected": town, "value": next_town}])
	if not candidate is Dictionary or not is_valid(candidate) or not validate_civil_response_town(candidate, geometry):
		return _civil_failed("civil response adoption reducer or source validation failed")
	return {"ok": true, "already_enabled": false, "pre_state_hash": StateHash.of(state),
		"candidate_state": candidate, "diagnostic": ""}


static func validate_civil_response_town(state: Dictionary, geometry: Dictionary) -> bool:
	var town: Variant = state.get(QINGHE_TOWN_KEY)
	if not town is Dictionary or town.get("schema_version") not in [QINGHE_RESPONSE_SCHEMA_VERSION, QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION] \
			or not _is_valid_qinghe_town(town, int(state.get("current_day", -1))): return false
	var source := CivilLifeRules.compile_source(geometry)
	return CivilLifeRules.validate_response_compiled(town["life"], town["response_jobs"], source) \
		and CivilResponseJobs.pose_valid(town["player_local_pose"], source)


## Explicit writer adoption. Envelope loading preserves genuine Town4/Job1.
static func plan_enable_civil_pursuit(state: Dictionary, geometry: Dictionary) -> Dictionary:
	if not is_valid(state) or not (state[ACTIVE_BATTLE_KEY] as Dictionary).is_empty() \
			or not validate_civil_response_town(state, geometry):
		return _civil_failed("pursuit adoption requires a valid nonpending response town")
	var town: Dictionary = state[QINGHE_TOWN_KEY]
	if town["schema_version"] in [QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]:
		return {"ok": true, "already_enabled": true, "pre_state_hash": StateHash.of(state),
			"candidate_state": state.duplicate(true), "diagnostic": ""}
	var next_town := town.duplicate(true)
	next_town["schema_version"] = QINGHE_PURSUIT_SCHEMA_VERSION
	for id: String in next_town["response_jobs"]:
		var job: Dictionary = next_town["response_jobs"][id]
		if job["schema_version"] == 1 and job["phase"] in ["approaching", "arrived"]:
			for row: Dictionary in town["life"]["residents"]:
				if row["id"] == job["officer_id"] and row["site_id"] == job["last_known_player"]["site_id"] \
						and row["floor_id"] == job["last_known_player"]["floor_id"]:
					next_town["response_jobs"][id] = CivilResponseJobs.pursuit_job(job)
			# A delivered historical cross-plane route remains Job1; adoption does
			# not exhaust, teleport or reinterpret its existing portal trajectory.
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(state, [], [{
		"target_path": "", "key": QINGHE_TOWN_KEY, "expected": town, "value": next_town}])
	if not candidate is Dictionary or not is_valid(candidate) or not validate_civil_response_town(candidate, geometry):
		return _civil_failed("pursuit adoption source or reducer image is invalid")
	return {"ok": true, "already_enabled": false, "pre_state_hash": StateHash.of(state),
		"candidate_state": candidate, "diagnostic": ""}


## Ready is durable. A caller may retry source admission without consuming it.
## This descriptor is not ACT authorization; Main independently rebuilds source.
static func civil_pursuit_contact(state: Dictionary, geometry: Dictionary) -> Dictionary:
	if not is_valid(state) or not (state[ACTIVE_BATTLE_KEY] as Dictionary).is_empty() \
			or not validate_civil_response_town(state, geometry):
		return {"ok": false, "eligible": false, "diagnostic": "invalid nonpending pursuit source"}
	var town: Dictionary = state[QINGHE_TOWN_KEY]
	if town["schema_version"] not in [QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION] or state["player_tile"] != WORLD_START_TILE:
		return {"ok": true, "eligible": false, "diagnostic": ""}
	var source := CivilLifeRules.compile_source(geometry)
	var ids: Array = town["response_jobs"].keys()
	ids.sort()
	for id: String in ids:
		var job: Dictionary = town["response_jobs"][id]
		if job["schema_version"] != 2 or job["phase"] != "contact_ready": continue
		var contact: Dictionary = job["contact"]
		if contact["day"] != state["current_day"] or contact["minute"] != town["life"]["minute_of_day"] \
				or contact["player_pose"] != town["player_local_pose"]:
			return {"ok": false, "eligible": false, "diagnostic": "ready contact clock or player preimage differs"}
		var address := CivilResponseJobs.pose_address(contact["player_pose"])
		if not CivilPursuitMotion.can_see(contact["officer_address"], address,
				town["life"]["residents"], job["officer_id"], source):
			return {"ok": false, "eligible": false, "diagnostic": "ready contact sight or occupied source differs"}
		return {"ok": true, "eligible": true, "job_id": id, "job_hash": StateHash.of(job),
			"officer_id": job["officer_id"], "crime_id": job["crime_id"],
			"officer_address": contact["officer_address"].duplicate(true),
			"player_pose": contact["player_pose"].duplicate(true), "day": contact["day"],
			"minute": contact["minute"], "geometry_hash": StateHash.of(geometry)}
	return {"ok": true, "eligible": false, "diagnostic": ""}


## Replay owns terminal facts; this pure plan only composes the Town transition.
static func plan_civil_pursuit_terminal(state: Dictionary, geometry: Dictionary,
		terminal_export: Dictionary) -> Dictionary:
	if not is_valid(state) or not validate_civil_response_town(state, geometry) \
			or state[QINGHE_TOWN_KEY]["schema_version"] not in [QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]:
		return _civil_failed("pursuit terminal requires valid Town5")
	var active: Dictionary = state[ACTIVE_BATTLE_KEY]
	if not _civil_active_mode(active, "pursuit") \
			or not CivilResponseJobs.pursuit_terminal_export_valid(terminal_export) \
			or terminal_export["battle_id"] != active["battle_id"] \
			or terminal_export["setup_hash"] != active["setup_hash"] \
			or terminal_export["actor_map"] != active["participant_map"]:
		return _civil_failed("pursuit terminal active identity differs")
	var contact: Dictionary = active["setup_snapshot"].get("pursuit_contact", {})
	if contact.get("job_id") != terminal_export["origin_job_id"] \
			or contact.get("job_hash") != terminal_export["origin_job_hash"]:
		return _civil_failed("pursuit terminal ready job preimage differs")
	var town: Dictionary = state[QINGHE_TOWN_KEY]
	var rebased := CivilResponseJobs.rebase_pursuit(town["life"], town["response_jobs"],
		terminal_export, CivilLifeRules.compile_source(geometry))
	if not rebased.get("ok", false): return rebased
	if not CivilLifeRules.validate_response_source(rebased["life"], rebased["response_jobs"], geometry):
		return _civil_failed("pursuit terminal continuation violates actual life source")
	var next_town := town.duplicate(true)
	for key: String in ["life", "response_jobs", "player_local_pose"]: next_town[key] = rebased[key]
	return {"ok": true, "pre_state_hash": StateHash.of(state), "town_before": town.duplicate(true),
		"town_after": next_town, "events": rebased["events"], "diagnostic": ""}


## Main supplies its actual owned navigation image and checks returned prehash/CAS.
## This pure plan does not infer a movement, perform travel or dispatch a battle.
static func plan_set_player_local_pose(state: Dictionary, geometry: Dictionary,
		pose: Dictionary) -> Dictionary:
	if not is_valid(state) or not (state[ACTIVE_BATTLE_KEY] as Dictionary).is_empty() \
			or not validate_civil_response_town(state, geometry) \
			or not CivilResponseJobs.pose_valid(pose, CivilLifeRules.compile_source(geometry)):
		return _civil_failed("local pose requires a valid nonpending Town4 and source address")
	if CivilResponseJobs.has_pursuit_contact(state[QINGHE_TOWN_KEY]["response_jobs"]) \
			and pose != state[QINGHE_TOWN_KEY]["player_local_pose"]:
		return _civil_failed("ready pursuit contact holds its actual player pose until admission")
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(state, [], [{
		"target_path": QINGHE_TOWN_KEY, "key": "player_local_pose",
		"expected": state[QINGHE_TOWN_KEY]["player_local_pose"], "value": pose}])
	if not candidate is Dictionary or not is_valid(candidate): return _civil_failed("local pose reducer refused")
	return {"ok": true, "pre_state_hash": StateHash.of(state), "candidate_state": candidate, "diagnostic": ""}


## A replay-authorized transaction supplies the terminal export. Return only a
## Town transition: it must compose with clear-active/receipt/costs in one image.
static func plan_civil_response_terminal(state: Dictionary, geometry: Dictionary,
		terminal_export: Dictionary) -> Dictionary:
	if not is_valid(state) or not validate_civil_response_town(state, geometry):
		return _civil_failed("terminal response rebase requires valid Town4")
	var active: Dictionary = state[ACTIVE_BATTLE_KEY]
	if not _civil_active_mode(active, "response"):
		return _civil_failed("terminal response rebase requires its owning active8")
	for key: String in ["battle_id", "setup_hash", "source_origin_world_revision_hash"]:
		if terminal_export.get(key) != active.get(key): return _civil_failed("terminal response source identity differs")
	var roles: Variant = terminal_export.get("participant_map")
	if not roles is Dictionary: return _civil_failed("terminal response participants are missing")
	for role: String in CivilResponseJobs.ROLE_KEYS:
		if roles.get(role) != active["participant_map"].get(role): return _civil_failed("terminal response participant identity differs")
	var crime_id: Variant = terminal_export.get("crime_id", "")
	if crime_id != "" and not state["wanted"]["crimes"].has(crime_id):
		return _civil_failed("terminal response crime has not been durably committed")
	var town: Dictionary = state[QINGHE_TOWN_KEY]
	var rebased := CivilLifeRules.rebase_response(town["life"], town["response_jobs"], terminal_export, geometry)
	if not rebased.get("ok", false): return rebased
	var next_town := town.duplicate(true)
	for key: String in ["life", "response_jobs", "player_local_pose"]: next_town[key] = rebased[key]
	if town["schema_version"] in [QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]:
		for id: String in next_town["response_jobs"]:
			if not town["response_jobs"].has(id) and next_town["response_jobs"][id]["phase"] != "completed":
				next_town["response_jobs"][id] = CivilResponseJobs.pursuit_job(next_town["response_jobs"][id])
	return {"ok": true, "pre_state_hash": StateHash.of(state), "town_before": town.duplicate(true),
		"town_after": next_town, "events": rebased["events"], "diagnostic": ""}


## Explicit SourceV5 local terminal: actual body poses only, no report creation.
## Resources, law, receipt and clear-active are committed by the owning Tx once.
static func plan_civilian_local_terminal(state: Dictionary, geometry: Dictionary,
		terminal_export: Dictionary) -> Dictionary:
	if not is_valid(state) or not validate_civil_response_town(state, geometry):
		return _civil_failed("persistent local terminal requires a valid Town6 source")
	var active: Dictionary = state[ACTIVE_BATTLE_KEY]
	if not _civil_active_mode(active, "local") or active["schema_version"] not in [PersistentCivilianProtocol.ACTIVE_SCHEMA_VERSION, InjuryCivilianProtocol.ACTIVE_SCHEMA_VERSION] \
			or not CivilResponseJobs.local_terminal_export_valid(terminal_export, CivilLifeRules.compile_source(geometry)) \
			or terminal_export["battle_id"] != active["battle_id"] or terminal_export["setup_hash"] != active["setup_hash"] \
			or terminal_export["actor_map"] != active["participant_map"]:
		return _civil_failed("persistent local terminal identity/map differs")
	var town: Dictionary = state[QINGHE_TOWN_KEY]
	var rebased: Dictionary = CivilLifeRules.rebase_local(town["life"], town["response_jobs"], terminal_export, geometry)
	if not rebased.get("ok", false): return rebased
	var after: Dictionary = town.duplicate(true)
	for key: String in ["life", "response_jobs", "player_local_pose"]: after[key] = rebased[key]
	return {"ok": true, "pre_state_hash": StateHash.of(state), "town_before": town.duplicate(true),
		"town_after": after, "events": rebased["events"], "diagnostic": ""}


static func _civil_active_mode(active: Dictionary, mode: String) -> bool:
	if active.get("schema_version") in [PersistentCivilianProtocol.ACTIVE_SCHEMA_VERSION, InjuryCivilianProtocol.ACTIVE_SCHEMA_VERSION]:
		return active.get("setup_snapshot") is Dictionary and active["setup_snapshot"].get("civilian_mode") == mode
	return (mode == "response" and active.get("schema_version") == CivilResponseProtocol.ACTIVE_SCHEMA_VERSION) \
		or (mode == "pursuit" and active.get("schema_version") == CivilPursuitProtocol.ACTIVE_SCHEMA_VERSION)


static func _civil_receipt_mode(receipt: Variant, mode: String) -> bool:
	if not receipt is Dictionary: return false
	if receipt.get("schema_version") in [PersistentCivilianProtocol.RECEIPT_SCHEMA_VERSION, InjuryCivilianProtocol.RECEIPT_SCHEMA_VERSION]:
		return receipt.get("receipt_payload") is Dictionary and receipt["receipt_payload"].get("civilian_mode") == mode
	return (mode == "response" and receipt.get("schema_version") == CivilResponseProtocol.RECEIPT_SCHEMA_VERSION) \
		or (mode == "pursuit" and receipt.get("schema_version") == CivilPursuitProtocol.RECEIPT_SCHEMA_VERSION)


static func plan_advance_civil_time(state: Dictionary, minutes: Variant,
		geometry: Dictionary, working_rng: RngService, player_local_pose: Dictionary = {}) -> Dictionary:
	if not is_valid(state) or not (state[ACTIVE_BATTLE_KEY] as Dictionary).is_empty() \
			or int(state[QINGHE_TOWN_KEY]["schema_version"]) not in [QINGHE_CIVIL_SCHEMA_VERSION, QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION, QINGHE_RESPONSE_SCHEMA_VERSION, QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]:
		return _civil_failed("civil time requires a valid child2 nonpending world")
	if typeof(minutes) != TYPE_INT or int(minutes) < 0 or int(minutes) > MAX_CIVIL_TIME_MINUTES:
		return _civil_failed("civil minutes must be an integer within the explicit jump limit")
	if working_rng == null or working_rng.world_seed() != run_seed(state):
		return _civil_failed("civil time requires the matching explicit working RNG")
	var life: Dictionary = state[QINGHE_TOWN_KEY]["life"]
	# Compile and copy the admitted physical source once for this complete call.
	# The context is local and opaque; it is not a global cache or validation bypass.
	var source: Variant = CivilLifeRules.compile_source(geometry)
	if source == null or not CivilLifeRules.validate_compiled_source(life, source):
		return _civil_failed("civil time source geometry or resident bindings are invalid")
	var has_injury: bool = state[QINGHE_TOWN_KEY]["schema_version"] == QINGHE_RESIDENT_SCHEMA_VERSION
	if has_injury and not validate_resident_injury_town(state, geometry):
		return _civil_failed("civil injury source or resource binding is invalid")
	var has_response: bool = state[QINGHE_TOWN_KEY]["schema_version"] in [QINGHE_RESPONSE_SCHEMA_VERSION, QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]
	if has_response and not validate_civil_response_town(state, geometry):
		return _civil_failed("civil response source or jobs are invalid")
	if has_response and not player_local_pose.is_empty() and not CivilResponseJobs.pose_valid(player_local_pose, source):
		return _civil_failed("civil clock player pose is not source ground")
	var has_pursuit: bool = state[QINGHE_TOWN_KEY]["schema_version"] in [QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]
	if has_pursuit and int(minutes) > 0 and CivilResponseJobs.has_pursuit_contact(state[QINGHE_TOWN_KEY]["response_jobs"]):
		return _civil_failed("ready pursuit contact must be admitted before advancing time")
	var current_pose: Dictionary = player_local_pose if has_pursuit and state["player_tile"] == WORLD_START_TILE else {}
	if has_pursuit and not player_local_pose.is_empty() and state["player_tile"] != WORLD_START_TILE:
		return _civil_failed("current pursuit observation requires actual town presence")
	var minute_before: int = int(life["minute_of_day"])
	var crossed_days: int = (minute_before + int(minutes)) / CIVIL_MINUTES_PER_DAY
	if int(state["current_day"]) > INT64_MAX - crossed_days:
		return _civil_failed("civil time would overflow the canonical day")
	var rng := RngService.new(run_seed(state))
	rng.restore_cursors(working_rng.snapshot_cursors())
	var candidate: Dictionary = state.duplicate(true)
	if has_response and not player_local_pose.is_empty():
		var pose_candidate: Variant = Reducer.apply_with_dictionary_transitions(candidate, [], [{
			"target_path": QINGHE_TOWN_KEY, "key": "player_local_pose",
			"expected": candidate[QINGHE_TOWN_KEY]["player_local_pose"], "value": player_local_pose}])
		if not pose_candidate is Dictionary: return _civil_failed("civil player pose reducer refused")
		candidate = pose_candidate
	var staged_life: Dictionary = candidate[QINGHE_TOWN_KEY]["life"]
	var segment_expected_life: Dictionary = staged_life
	var staged_jobs: Dictionary = candidate[QINGHE_TOWN_KEY].get("response_jobs", {})
	var segment_expected_jobs: Dictionary = staged_jobs
	var staged_resources: Dictionary = candidate.get(RESIDENT_RESOURCES_KEY, {})
	var segment_expected_resources: Dictionary = staged_resources
	var segment_grain := 0
	var segment_consumed := 0
	var segment_advanced := false
	if int(minutes) > 0:
		var initial_grain: Variant = _civil_town_grain(candidate)
		if typeof(initial_grain) != TYPE_INT:
			return _civil_failed("civil production requires the actual town grain pool")
		segment_grain = int(initial_grain)
	var events: Array = []
	for _minute in int(minutes):
		var before_life: Dictionary = staged_life
		var next_minute: int = (int(before_life["minute_of_day"]) + 1) % CIVIL_MINUTES_PER_DAY
		if next_minute == 0:
			# Publish all old-day reservations before capped resource regeneration.
			# Otherwise a full pool would regenerate before its staged grain debit.
			if segment_advanced:
				var flushed_v: Variant = _flush_civil_segment(candidate, segment_expected_life,
					staged_life, segment_grain, segment_consumed, segment_expected_jobs, staged_jobs,
					segment_expected_resources, staged_resources)
				if not flushed_v is Dictionary:
					return _civil_failed("civil resident/grain reducer rejected the segment")
				candidate = flushed_v
			var day_result := _advance_civil_day_services(candidate, rng)
			if not bool(day_result.get("ok", false)):
				return _civil_failed("civil midnight service failed: "
					+ String(day_result.get("diagnostic", "unknown service failure"))
					+ "; detached candidate discarded")
			candidate = day_result["state"]
			staged_life = candidate[QINGHE_TOWN_KEY]["life"]
			staged_jobs = candidate[QINGHE_TOWN_KEY].get("response_jobs", {})
			staged_resources = candidate.get(RESIDENT_RESOURCES_KEY, {})
			segment_expected_resources = staged_resources
			before_life = staged_life
			segment_expected_life = staged_life
			segment_expected_jobs = staged_jobs
			segment_consumed = 0
			segment_advanced = false
			var regenerated_grain: Variant = _civil_town_grain(candidate)
			if typeof(regenerated_grain) != TYPE_INT:
				return _civil_failed("civil production requires the actual town grain pool")
			segment_grain = int(regenerated_grain)
		var available_grain: int = segment_grain - segment_consumed
		# Rules still source-validates both input and output on every minute.
		# Only full-world reducer copies are batched; life, escrow and events are not.
		var advanced: Dictionary = CivilLifeRules.advance_injury_minute_compiled(before_life, staged_jobs,
			staged_resources, int(candidate["current_day"]), next_minute, source, available_grain,
			candidate[QINGHE_TOWN_KEY]["player_local_pose"], current_pose) if has_injury else \
			CivilLifeRules.advance_response_minute_compiled(before_life,
			staged_jobs, int(candidate["current_day"]), next_minute, source, available_grain,
			candidate[QINGHE_TOWN_KEY]["player_local_pose"], current_pose) if has_response else \
			CivilLifeRules.advance_minute_compiled(before_life,
				int(candidate["current_day"]), next_minute, source, available_grain)
		if not bool(advanced.get("ok", false)) or not advanced.get("life") is Dictionary \
				or typeof(advanced.get("grain_consumed")) != TYPE_INT \
				or not advanced.get("events") is Array:
			return _civil_failed("civil resident minute failed: " + String(advanced.get("diagnostic", "")))
		var next_life: Dictionary = advanced["life"]
		var consumed: int = int(advanced["grain_consumed"])
		if consumed < 0 or consumed > available_grain or not CivilLifeRules.is_valid(next_life) \
				or int(next_life["minute_of_day"]) != next_minute \
				or int(next_life["kitchen"]["grain_spent"]) \
					- int(before_life["kitchen"]["grain_spent"]) != consumed:
			return _civil_failed("civil minute violates time or actual grain conservation")
		# consumed <= remaining stock proves this addition cannot overflow or
		# exceed the actual segment-opening pool; no other world writer runs here.
		segment_consumed += consumed
		staged_life = next_life
		if has_response: staged_jobs = advanced["response_jobs"]
		if has_injury:
			if not advanced.get("resident_resources") is Dictionary:
				return _civil_failed("civil injury minute lost the owned resource child")
			staged_resources = advanced["resident_resources"]
		if has_pursuit and CivilResponseJobs.has_pursuit_contact(staged_jobs) and _minute + 1 < int(minutes):
			return _civil_failed("civil jump would skip a ready pursuit contact; complete plan discarded")
		segment_advanced = true
		events.append_array((advanced["events"] as Array).duplicate(true))
	if segment_advanced:
		var final_v: Variant = _flush_civil_segment(candidate, segment_expected_life,
			staged_life, segment_grain, segment_consumed, segment_expected_jobs, staged_jobs,
					segment_expected_resources, staged_resources)
		if not final_v is Dictionary:
			return _civil_failed("civil resident/grain reducer rejected the segment")
		candidate = final_v
	var post_cursor: Dictionary = encode_rng_cursors(rng.snapshot_cursors())
	var cursor_v: Variant = Reducer.apply_with_dictionary_transitions(candidate, [], [
		{"target_path": "", "key": RNG_CURSORS_KEY,
			"expected": candidate.get(RNG_CURSORS_KEY, null), "value": post_cursor}])
	if not cursor_v is Dictionary or not is_valid(cursor_v) \
			or not CivilLifeRules.validate_compiled_source(cursor_v[QINGHE_TOWN_KEY]["life"], source) \
			or (has_response and not validate_civil_response_town(cursor_v, geometry)) \
			or (has_injury and not validate_resident_injury_town(cursor_v, geometry)):
		return _civil_failed("civil complete candidate failed shape or source validation")
	candidate = cursor_v
	return {"ok": true, "schema_version": 1, "pre_state_hash": StateHash.of(state),
		"candidate_state": candidate, "minutes": int(minutes),
		"day_before": int(state["current_day"]), "day_after": int(candidate["current_day"]),
		"minute_before": minute_before,
		"minute_after": int(candidate[QINGHE_TOWN_KEY]["life"]["minute_of_day"]),
		"days_elapsed": crossed_days, "rng_cursors_after": post_cursor,
		"events": events, "diagnostic": ""}


## Commit one detached segment against its last published life and actual stock.
## A midnight starts a new segment only after the existing daily services; a
## zero-minute plan has no segment and retains its admission/cursor semantics.
static func _flush_civil_segment(state: Dictionary, expected_life: Dictionary,
		staged_life: Dictionary, grain_before: int, consumed: int,
		expected_jobs: Dictionary = {}, staged_jobs: Dictionary = {},
		expected_resources: Dictionary = {}, staged_resources: Dictionary = {}) -> Variant:
	if consumed < 0 or consumed > grain_before or _civil_town_grain(state) != grain_before \
			or int(staged_life["kitchen"]["grain_spent"]) \
				- int(expected_life["kitchen"]["grain_spent"]) != consumed:
		return null
	var deltas: Array = []
	if consumed > 0:
		deltas.append(WorldDelta.from_dict({"target_path": WorldDelta.join_segments(
			["world", "tiles", WORLD_START_TILE, "resource_pools", "grain"]),
			"op": "add", "value": -consumed, "source_system": SOURCE,
			"reason": "civil_kitchen_grain_escrow"}))
	if deltas.has(null):
		return null
	var transitions: Array[Dictionary] = [
		{"target_path": QINGHE_TOWN_KEY, "key": "life", "expected": expected_life,
			"value": staged_life}]
	if state[QINGHE_TOWN_KEY]["schema_version"] in [QINGHE_RESPONSE_SCHEMA_VERSION, QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]:
		transitions.append({"target_path": QINGHE_TOWN_KEY, "key": "response_jobs",
			"expected": expected_jobs, "value": staged_jobs})
	if state[QINGHE_TOWN_KEY]["schema_version"] == QINGHE_RESIDENT_SCHEMA_VERSION:
		transitions.append({"target_path": "", "key": RESIDENT_RESOURCES_KEY,
			"expected": expected_resources, "value": staged_resources})
	return Reducer.apply_with_dictionary_transitions(state, deltas, transitions)


## Distinct from historical short rest: all cost, elapsed time and healing are
## one complete detached candidate. Full HP does not prohibit paid sleep.
static func plan_qinghe_civil_sleep(state: Dictionary, geometry: Dictionary,
		working_rng: RngService) -> Dictionary:
	if not is_valid(state) or String(state["player_tile"]) != WORLD_START_TILE \
			or is_run_terminal(state) or player_hp(state) <= 0 \
			or int(state[COIN_KEY]) < QINGHE_INN_REST_COIN_COST:
		return _civil_failed("civil sleep requires a living town guest and its actual coin cost")
	var planned := plan_advance_civil_time(state, QINGHE_CIVIL_SLEEP_MINUTES, geometry, working_rng)
	if not bool(planned.get("ok", false)):
		return planned
	var hp_before: int = player_hp(state)
	var timed: Dictionary = planned["candidate_state"]
	var hp_max: int = player_hp_max(timed)
	var hp_after: int = player_hp(timed)
	# Elapsed-time consequences win. Paid sleep still completes if starvation
	# ends the run, but never heals a terminal/downed guest or restores an old cap.
	if not is_run_terminal(timed) and hp_after > 0:
		hp_after += mini(QINGHE_INN_REST_HP_GAIN, hp_max - hp_after)
	var coin_before: int = int(state[COIN_KEY])
	var coin_after: int = coin_before - QINGHE_INN_REST_COIN_COST
	var deltas: Array = [
		WorldDelta.from_dict({"target_path": COIN_KEY, "op": "set", "value": coin_after,
			"source_system": SOURCE, "reason": "qinghe_civil_sleep"}),
		WorldDelta.from_dict({"target_path": "player.stats.hp", "op": "set", "value": hp_after,
			"source_system": SOURCE, "reason": "qinghe_civil_sleep"})]
	if deltas.has(null):
		return _civil_failed("civil sleep costs could not be constructed")
	var next_v: Variant = Reducer.apply(timed, deltas)
	if not next_v is Dictionary or not is_valid(next_v):
		return _civil_failed("civil sleep complete candidate is invalid")
	planned["candidate_state"] = next_v
	planned["coin_before"] = coin_before
	planned["coin_after"] = coin_after
	planned["hp_before"] = hp_before
	planned["hp_after"] = hp_after
	planned["hp_max"] = hp_max
	return planned


## The order and pre/post-day semantics match the historical travel loop.
## Resource regeneration deliberately samples the old day inside WorldTick.
static func _advance_civil_day_services(state: Dictionary, rng: RngService) -> Dictionary:
	var working: Dictionary = state
	var services: Array[Callable] = [WorldTick.day_tick, ClLawSim.day_tick, SkeletonSurvivalTick.day_tick]
	var names := ["WorldTick.day_tick", "ClLawSim.day_tick", "SkeletonSurvivalTick.day_tick"]
	for index in services.size():
		var deltas: Variant = services[index].call(working, rng)
		if not deltas is Array:
			return {"ok": false, "diagnostic": String(names[index]) + " 失败"}
		var next: Variant = Reducer.apply(working, deltas)
		if not next is Dictionary:
			return {"ok": false, "diagnostic": String(names[index]) + " Reducer.apply 失败"}
		working = next
	return {"ok": true, "state": working}


static func _civil_town_grain(state: Dictionary) -> Variant:
	var town_v: Variant = (state["world"]["tiles"] as Dictionary).get(WORLD_START_TILE, null)
	if not town_v is Dictionary or not town_v.get("resource_pools") is Dictionary:
		return null
	var grain: Variant = (town_v["resource_pools"] as Dictionary).get("grain", null)
	return grain if typeof(grain) == TYPE_INT and int(grain) >= 0 else null


static func _civil_failed(reason: String) -> Dictionary:
	return {"ok": false, "schema_version": 1, "diagnostic": reason}


## 空的战果台账（`record` 子树的 canonical 播种器，同 `LtInventory.new_empty()` 之于 inventory 的分工，
## 只是这一份的权威在本 lab——「打赢过什么/连败几场」是 skeleton 的玩法记账，不属任何内容 lab）。
##   · `wins`/`losses`：胜/败**场次**（`escape`=脱离胜利与 `timeout`=打满回合都不计入任何一侧——
##     它们既不是「赢下这场」也不是「被打倒」，塞进任一侧都会让读数说谎）；
##   · `loss_streak`：**连败**计数——败 +1，胜/脱离/打满回合一律归零（活着走出来就算断了连败）；
##   · `defeated`：`{敌方 character_id: 累计打倒次数}`，答「打赢过什么」（`defeated` 里有
##     `npc.qinghe.boss_jingang` = 这局打倒过金刚尊者）。
static func new_record() -> Dictionary:
	return {"wins": 0, "losses": 0, "loss_streak": 0, "defeated": {}}


# ---------- 存档状态层默认值 + 迁移器注册（S0 的另一半：core 出机制、消费层出默认值） ----------

## 旧档缺失键的默认值 = **新游戏的起点**（`new_game()` 单一权威，不另立一份会漂移的字面量表）。
## 消费层注入 `SaveManager.load_latest(dir, state_migrations)` 的 `fill_missing_keys_migrator` 用它补缺
## （**只补缺、不覆写、幂等**——同一 save_version 下新旧档混杂，覆写会把玩家进度冲成默认值）。
##
## **为什么这份默认值必须由 skeleton 出、不能写进 core**（S0 定案，见 core_lab/STATUS）：出生 tile 是
## world_tile_lab 的内容 ID、player 的 stats/loadout 是 skeleton 的、wanted 形状是 crime_law_lab 的、
## inventory 形状是 loot_lab 的，而 **`world.tiles` 必须从 `data/tiles/` 真播种**——core 一个都不认识。
## core 里写字面量会产出「结构过 is_valid 但世界是空的、`player_tile` 指向不存在的 tile」的档，比 fail-loud 更糟。
## 委托 `new_game()` 使这条自动成立：`world.tiles` 走的就是 `_seed_world_tiles()`，永远不可能退化成 `{}`。
static func state_defaults() -> Dictionary:
	return new_game()


## 需要注入「补缺失键」状态层迁移器的存档版本步（v(n)→v(n+1)）。
## **core 每次 bump `CURRENT_SAVE_VERSION` 都必须在此登记新步**，否则上一版本的档不会被补齐 → 过不了
## `is_valid` → 被当无档丢弃（drift 门 `test_save_state_migrations_cover_every_step` 会红着提醒）。
##   · **v1→v2**：v1 是 W0-c genesis 时代的三键档（`schema_version`/`battles_fought`/`next_seed`），其后
##     WT7a/WT7b/游标/CL7a 四次叠加子树都没走版本流程 → v1 档可能缺任意子树，全靠这一步补齐。
##   · **v2→v3**：v2 档（S0 之后、L9a 之前写的）缺 `inventory`/`scavenged` 两个新子树。
##   · **v3→v4（D-2）**：v3 档缺顶层 `record`（战果台账）**与嵌套的 `player.hp_max`**——后者是本项目第一次
##     有「新字段长在既有子树**里面**」，core 的 `fill_missing_keys_migrator` 只补顶层键，补不到它，
##     故本 lab 的迁移器从这一步起是**组合**的（顶层补缺 + player 子树补缺），见 `_state_migrator`。
##   · **v4→v5（ADR-0012）**：v4 档缺 `coin`/`satiety`/`morale`/`commodities` 四个顶层键；现成的
##     顶层补缺已足够，既有余额与进度一律不覆写。
## **覆盖语义**：注册项覆盖 core 内建项（`SaveManager.load_latest` 合并语义）。这些步骤的内建项都是
## `fill_missing_keys_migrator({})`（信封层恒等，见 `_migrations()`），覆盖它们不丢任何信封层语义；
## **若将来 core 在某步放了真的信封层迁移，本处的覆盖会吃掉它**——届时该步须由本函数组合两者（记 STATUS）。
const SAVE_STATE_MIGRATION_STEPS: PackedInt32Array = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22]


## 注入给 `SaveManager.load_latest(dir, state_migrations)` 的状态层迁移表 `{版本步: Callable}`。
## 每步一个独立的迁移器（工厂入口即冻结 defaults 深拷贝，产出间不共享嵌套对象）。
static func save_state_migrations() -> Dictionary:
	var defaults: Dictionary = state_defaults()
	# qinghe_town belongs exclusively to the v6→v7 step below.  If the current
	# new-game default leaked into an earlier shallow fill, historical steps would
	# silently perform this migration early and the dedicated boundary would be a lie.
	var legacy_defaults: Dictionary = defaults.duplicate(true)
	legacy_defaults.erase(QINGHE_TOWN_KEY)
	legacy_defaults.erase(NEXT_ATTEMPT_SEQ_KEY)
	legacy_defaults.erase(ACTIVE_BATTLE_KEY)
	legacy_defaults.erase(SETTLEMENT_RECEIPTS_KEY)
	(legacy_defaults["player"] as Dictionary).erase(PLAYER_CURRENT_QI_KEY)
	var out: Dictionary = {}
	for v in SAVE_STATE_MIGRATION_STEPS:
		if int(v) == 5:
			out[int(v)] = _resource_v6_migrator(legacy_defaults)
		elif int(v) == 6:
			out[int(v)] = _qinghe_town_v7_migrator()
		elif int(v) == 7:
			out[int(v)] = _rt_battle_v8_migrator()
		elif int(v) == 8:
			out[int(v)] = _current_qi_v9_migrator()
		elif int(v) == 9:
			out[int(v)] = _rt_lineage_v10_migrator()
		elif int(v) == 10:
			out[int(v)] = _ordinary_rt_v11_migrator()
		elif int(v) == 11:
			out[int(v)] = _hex_world_v12_migrator()
		elif int(v) == 12:
			out[int(v)] = _civil_life_v13_migrator()
		elif int(v) == 13:
			out[int(v)] = _rich_build_v14_migrator()
		elif int(v) == 14:
			out[int(v)] = _civilian_rt_v15_migrator()
		elif int(v) == 15:
			out[int(v)] = _local_civilian_v16_migrator()
		elif int(v) == 16:
			out[int(v)] = _local_profession_v17_migrator()
		elif int(v) == 17:
			out[int(v)] = _civil_response_v18_migrator()
		elif int(v) == 18:
			out[int(v)] = _civil_pursuit_v19_migrator()
		elif int(v) == 19:
			out[int(v)] = _escort_ledger_v20_migrator()
		elif int(v) == 20:
			out[int(v)] = _lu_companion_v21_migrator()
		elif int(v) == 21:
			out[int(v)] = _resident_injury_v22_migrator()
		elif int(v) == 22:
			out[int(v)] = _bamboo_field_v23_migrator()
		else:
			out[int(v)] = _state_migrator(legacy_defaults)
	return out


## 一步状态层迁移器 = **core 的顶层补缺 + skeleton 的 `player` 子树补缺**（D-2 起组合，理由见
## `SAVE_STATE_MIGRATION_STEPS` 的 v3→v4 条）。
##
## **为什么需要第二半**：`SaveManager.fill_missing_keys_migrator` 是**浅**补（`for k in defaults: if not
## state.has(k)`），对一份已经有 `player: {stats, loadout_id}` 的 v3 档，它看到 `player` 存在就整个跳过——
## 于是 `player.hp_max` 永远补不上 → `is_valid` 不过 → **所有 v3 档被判损坏**。这不是 core 的缺陷：
## 「player 子树里缺的字段该补什么」是 skeleton 的语义，core 一个都不认识（同 S0 定案「core 出机制、
## 消费层出默认值」）。故补法留在这里，core 那侧只补一个恒等步。
##
## 三条保证与 core 那份逐条对齐（否则老档过链会出坏结果）：**不覆写**（已有的键原样保留，玩家的
## `stats`/`loadout_id` 绝不被默认值冲掉）· **幂等**（跑两次 == 跑一次）· **深拷贝**（每次调用现取一份，
## 多份档之间不共享嵌套对象）。
##
## **只补 `player` 一层，不做通用递归深合并**：递归深合并会在 `world.tiles`/`inventory.owned` 这类
## **由内容/玩家填充的开放 map** 上把默认值硬塞回去（新游戏的 5 个 seed tile 会被合并进玩家的世界），
## 那是比「少一个字段」严重得多的静默错档。哪些子树要补是语义决定，故逐棵显式列（今天只有 player）。
static func _state_migrator(defaults: Dictionary) -> Callable:
	var fill: Callable = SaveManager.fill_missing_keys_migrator(defaults)
	var player_defaults: Dictionary = (defaults.get("player", {}) as Dictionary).duplicate(true)
	return func(state: Dictionary) -> Dictionary:
		var out: Dictionary = fill.call(state)
		var player: Variant = out.get("player", null)
		if typeof(player) != TYPE_DICTIONARY:
			return out                                   # 没有 player（或形状坏）→ 交 is_valid fail-loud
		var fresh: Dictionary = player_defaults.duplicate(true)   # 每次调用一份新的，产出间不共享引用
		for k in fresh:
			if not (player as Dictionary).has(k):
				(player as Dictionary)[k] = fresh[k]
		return out


## v5→v6: preserve every genuine saved stock and unrelated subtree, make legacy capacity explicit empty,
## remove the retired key, then validate through the public world-tile reader. No authored/current stock is
## copied into an existing saved tile: depletion history is not provenance.
static func _resource_v6_migrator(defaults: Dictionary) -> Callable:
	var base: Callable = _state_migrator(defaults)
	return func(state: Dictionary) -> Variant:
		var out: Dictionary = base.call(state)
		var world: Variant = out.get("world", null)
		if typeof(world) != TYPE_DICTIONARY or typeof((world as Dictionary).get("tiles", null)) != TYPE_DICTIONARY:
			push_error("SkeletonGameState v5→v6: world.tiles 必须是 Dictionary")
			return null
		var tiles: Dictionary = (world as Dictionary)["tiles"]
		var ids: Array = tiles.keys()
		ids.sort()
		for tile_id in ids:
			if typeof(tile_id) != TYPE_STRING or typeof(tiles[tile_id]) != TYPE_DICTIONARY:
				push_error("SkeletonGameState v5→v6: world.tiles 条目必须是字符串键和 Dictionary")
				return null
			var tile: Dictionary = (tiles[tile_id] as Dictionary).duplicate(true)
			var version: Variant = tile.get("schema_version", null)
			if typeof(version) != TYPE_INT or (int(version) != 1 and int(version) != 2):
				push_error("SkeletonGameState v5→v6: tile schema_version 必须为 1 或 2")
				return null
			if not tile.has("resource_capacity"):
				tile["resource_capacity"] = {}
			tile.erase("local_seed")
			tile["schema_version"] = WorldTileState.SCHEMA_VERSION
			if WorldTileState.from_dict(tile) == null:
				push_error("SkeletonGameState v5→v6: tile '%s' 不合法" % [tile_id])
				return null
			tiles[tile_id] = tile
		return out


## v7→v8 is the first durable RT-battle state boundary. The old world image is preserved;
## battle identity starts at 1 and no pending battle or receipt is synthesized during migration.
static func _rt_battle_v8_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		var out: Dictionary = state.duplicate(true)
		var root_version: Variant = out.get("schema_version", null)
		if typeof(root_version) == TYPE_INT and int(root_version) == SCHEMA_VERSION:
			if not is_valid(out):
				push_error("SkeletonGameState v7→v8: already-migrated GameState is invalid")
				return null
			return out
		if typeof(root_version) == TYPE_INT and int(root_version) == PRE_CURRENT_QI_SCHEMA_VERSION:
			if not _is_valid_pre_v9_state(out):
				push_error("SkeletonGameState v7→v8: existing v8 GameState is invalid")
				return null
			return out
		if typeof(root_version) != TYPE_INT or int(root_version) != PRE_RT_BATTLE_SCHEMA_VERSION:
			push_error("SkeletonGameState v7→v8: root schema_version 必须为 2")
			return null
		var battle_fields: Array[String] = [NEXT_ATTEMPT_SEQ_KEY, ACTIVE_BATTLE_KEY, SETTLEMENT_RECEIPTS_KEY]
		var present_field_count := 0
		for key: String in battle_fields:
			if out.has(key):
				present_field_count += 1
		if present_field_count != 0 and present_field_count != battle_fields.size():
			push_error("SkeletonGameState v7→v8: partial RT battle ledger")
			return null
		if present_field_count == 0:
			out[NEXT_ATTEMPT_SEQ_KEY] = 1
			out[ACTIVE_BATTLE_KEY] = {}
			out[SETTLEMENT_RECEIPTS_KEY] = {}
		out["schema_version"] = PRE_CURRENT_QI_SCHEMA_VERSION
		if not _is_valid_pre_v9_state(out):
			push_error("SkeletonGameState v7→v8: migrated GameState is invalid")
			return null
		return out


## v8→v9 separates persistent current Qi from the immutable inner stat/cap. A v8
## pending record freezes the old world hash, which includes schema 3 and no
## current_qi field. Verify that old pin before deriving the only new resource
## value and rebasing the same record's world hash; never replace its identity,
## checkpoint, setup, receipt or RNG cursors.
static func _current_qi_v9_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		var root_version: Variant = state.get("schema_version", null)
		if typeof(root_version) == TYPE_INT and int(root_version) == SCHEMA_VERSION:
			if not is_valid(state):
				push_error("SkeletonGameState v8→v9: already-migrated GameState is invalid")
				return null
			return state.duplicate(true)
		if typeof(root_version) != TYPE_INT or int(root_version) != PRE_CURRENT_QI_SCHEMA_VERSION:
			push_error("SkeletonGameState v8→v9: root schema_version must be 3")
			return null
		if not _is_valid_pre_v9_state(state):
			push_error("SkeletonGameState v8→v9: existing v8 GameState is invalid")
			return null
		var migrated: Variant = _project_pre_v9_with_current_qi(state)
		if typeof(migrated) != TYPE_DICTIONARY or not is_valid(migrated):
			push_error("SkeletonGameState v8→v9: migrated GameState is invalid")
			return null
		return migrated


## v9→v10 changes the active-record provenance boundary, not the root world
## shape. Keep valid schema-2 pending records and every world/RNG/receipt field
## untouched. A v9 envelope cannot already assert the schema-3 lineage promise.
static func _rt_lineage_v10_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		if not _is_valid_pre_v11_state(state):
			push_error("SkeletonGameState v9→v10: existing GameState is invalid")
			return null
		var active: Dictionary = state[ACTIVE_BATTLE_KEY]
		if not active.is_empty() \
				and int(active["schema_version"]) != RT_LEGACY_ACTIVE_BATTLE_SCHEMA_VERSION:
			push_error("SkeletonGameState v9→v10: v9 pending record cannot claim verified lineage")
			return null
		return state.duplicate(true)


## v10→v11 preserves every old state fact. A historical envelope cannot claim
## the newly introduced ordinary active4/receipt2 variants before this boundary.
static func _ordinary_rt_v11_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		if not _is_valid_pre_v11_state(state):
			push_error("SkeletonGameState v10→v11: historical state cannot contain ordinary RT variants")
			return null
		return state.duplicate(true)


static func _is_valid_pre_v11_state(state: Dictionary) -> bool:
	if not is_valid(state):
		return false
	var active: Dictionary = state[ACTIVE_BATTLE_KEY]
	if not active.is_empty() and int(active["schema_version"]) not in [
			RT_LEGACY_ACTIVE_BATTLE_SCHEMA_VERSION, RT_ACTIVE_BATTLE_SCHEMA_VERSION]:
		return false
	for receipt: Dictionary in (state[SETTLEMENT_RECEIPTS_KEY] as Dictionary).values():
		if int(receipt["schema_version"]) != RT_SETTLEMENT_RECEIPT_SCHEMA_VERSION:
			return false
	return true


## v11 has no explicit topology/region fields. In particular an active4 source
## hash pins the exact historical world; migration must neither expand it nor
## rebase that hash. Expansion is a separate nonpending world transaction.
static func _hex_world_v12_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		if not is_valid(state) or (state["world"] as Dictionary).has("topology_id") \
				or (state["world"] as Dictionary).has("region_id"):
			push_error("SkeletonGameState v11→v12: historical world cannot claim hex topology")
			return null
		return state.duplicate(true)


## The genuine v13 writer emitted only InventoryV1 and no martial child.
## Do not adopt during load or rebase an old pending world revision.
static func _rich_build_v14_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		if not is_valid(state) or not LtInventory.is_valid(state.get(INVENTORY_KEY)) or state.has(MARTIAL_BUILD_KEY):
			push_error("SkeletonGameState v13→v14: historical state cannot claim rich-build children")
			return null
		for receipt: Dictionary in state[SETTLEMENT_RECEIPTS_KEY].values():
			if int(receipt["schema_version"]) == RT_ORDINARY_RICH_SETTLEMENT_RECEIPT_SCHEMA_VERSION \
					or receipt["receipt_payload"].get("source_admission_id", "") == RT_ORDINARY_SOURCE_ADMISSION_V3_ID:
				push_error("SkeletonGameState v13→v14: historical state cannot claim source3 or rich reward receipts")
				return null
		return state.duplicate(true)


## v15→v16 is an identity boundary. Expanded life and local ACT require new writers.
static func _local_civilian_v16_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		if not is_valid(state) or state[QINGHE_TOWN_KEY]["schema_version"] in [QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION, QINGHE_RESPONSE_SCHEMA_VERSION, QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]:
			return null
		var active: Dictionary = state[ACTIVE_BATTLE_KEY]
		if active.get("schema_version", 0) in [LocalCivilianProtocol.ACTIVE_SCHEMA_VERSION, LocalProfessionProtocol.ACTIVE_SCHEMA_VERSION, CivilResponseProtocol.ACTIVE_SCHEMA_VERSION, CivilPursuitProtocol.ACTIVE_SCHEMA_VERSION]:
			return null
		for receipt: Dictionary in state[SETTLEMENT_RECEIPTS_KEY].values():
			if receipt["schema_version"] in [LocalCivilianProtocol.RECEIPT_SCHEMA_VERSION, LocalProfessionProtocol.RECEIPT_SCHEMA_VERSION, CivilResponseProtocol.RECEIPT_SCHEMA_VERSION, CivilPursuitProtocol.RECEIPT_SCHEMA_VERSION]:
				return null
		return state.duplicate(true)


## v16→v17 preserves genuine prior worlds, including active6/receipt5, byte-for-byte.
## Only the new writer may claim profession source active7/receipt6.
static func _local_profession_v17_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		if not is_valid(state): return null
		if state[QINGHE_TOWN_KEY]["schema_version"] in [QINGHE_RESPONSE_SCHEMA_VERSION, QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION] \
				or state[ACTIVE_BATTLE_KEY].get("schema_version", 0) in [LocalProfessionProtocol.ACTIVE_SCHEMA_VERSION, CivilResponseProtocol.ACTIVE_SCHEMA_VERSION, CivilPursuitProtocol.ACTIVE_SCHEMA_VERSION]:
			return null
		for receipt: Dictionary in state[SETTLEMENT_RECEIPTS_KEY].values():
			if receipt["schema_version"] in [LocalProfessionProtocol.RECEIPT_SCHEMA_VERSION, CivilResponseProtocol.RECEIPT_SCHEMA_VERSION, CivilPursuitProtocol.RECEIPT_SCHEMA_VERSION]:
				return null
		return state.duplicate(true)


## Genuine Save17, including old active6/7, remains an identity image. Town4 and
## response source claims require the new writer, never an implicit load upgrade.
static func _civil_response_v18_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		if not is_valid(state) or state[QINGHE_TOWN_KEY]["schema_version"] in [QINGHE_RESPONSE_SCHEMA_VERSION, QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION] \
				or state[ACTIVE_BATTLE_KEY].get("schema_version", 0) in [CivilResponseProtocol.ACTIVE_SCHEMA_VERSION, CivilPursuitProtocol.ACTIVE_SCHEMA_VERSION]:
			return null
		for receipt: Dictionary in state[SETTLEMENT_RECEIPTS_KEY].values():
			if receipt["schema_version"] in [CivilResponseProtocol.RECEIPT_SCHEMA_VERSION, CivilPursuitProtocol.RECEIPT_SCHEMA_VERSION]: return null
		return state.duplicate(true)


## Save18 remains the genuine old image. New writer facts require Save19 and
## explicit nonpending adoption; migration never starts a pursuit or moves a body.
static func _civil_pursuit_v19_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		if not is_valid(state) or state[QINGHE_TOWN_KEY]["schema_version"] == QINGHE_PURSUIT_SCHEMA_VERSION \
				or state[ACTIVE_BATTLE_KEY].get("schema_version", 0) == CivilPursuitProtocol.ACTIVE_SCHEMA_VERSION:
			return null
		for receipt: Dictionary in state[SETTLEMENT_RECEIPTS_KEY].values():
			if receipt["schema_version"] == CivilPursuitProtocol.RECEIPT_SCHEMA_VERSION: return null
		return state.duplicate(true)


## Save19 has no ledger visit. Even an empty future key is not an old writer fact.
## No entry, geometry adoption or position is synthesized during load.
static func _escort_ledger_v20_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		if state.has(ESCORT_LEDGER_VISIT_KEY) or state.has(ESCORT_LEDGER_PROGRESS_KEY) or not is_valid(state):
			return null
		if state[ACTIVE_BATTLE_KEY].get("schema_version", 0) == LedgerProtocol.ACTIVE_SCHEMA_VERSION:
			return null
		for receipt: Dictionary in state[SETTLEMENT_RECEIPTS_KEY].values():
			if receipt.get("schema_version", 0) == LedgerProtocol.RECEIPT_SCHEMA_VERSION: return null
		return state.duplicate(true)


## v14→v15 preserves genuine old facts and rejects an early civilian lineage claim.
## Save21 is an identity boundary, not a recruitment or Life adoption grant.
## Pre21 writers cannot claim even empty future children or the reserved new
## group/civil companion protocol variants. No old pending hash is rebased.
static func _lu_companion_v21_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		if not is_valid(state): return null
		if state.has(COMPANIONS_KEY) or state.has(MASS_GRAVE_COMPANION_VISIT_KEY) \
				or state.get(QINGHE_TOWN_KEY, {}).get("schema_version") in [QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION] \
				or state.get(QINGHE_TOWN_KEY, {}).get("life", {}).get("schema_version") in [4, 5] \
				or state.get(ACTIVE_BATTLE_KEY, {}).get("schema_version") in [11, 12, 13]: return null
		for receipt: Variant in state.get(SETTLEMENT_RECEIPTS_KEY, {}).values():
			if receipt is Dictionary and receipt.get("schema_version") in [10, 11, 12]: return null
		return state.duplicate(true) if is_valid(state) else null


## Save22 preserves old worlds and pending source tuples byte for byte. Health
## adoption belongs to an explicit nonpending Town entry, never loading a save.
static func _resident_injury_v22_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		if state.has(RESIDENT_RESOURCES_KEY) or not is_valid(state): return null
		if state[QINGHE_TOWN_KEY]["schema_version"] == QINGHE_RESIDENT_SCHEMA_VERSION \
				or state[QINGHE_TOWN_KEY].get("life", {}).get("schema_version") == 5 \
				or state[ACTIVE_BATTLE_KEY].get("schema_version") == InjuryCivilianProtocol.ACTIVE_SCHEMA_VERSION:
			return null
		for receipt: Dictionary in state[SETTLEMENT_RECEIPTS_KEY].values():
			if receipt["schema_version"] == InjuryCivilianProtocol.RECEIPT_SCHEMA_VERSION: return null
		return state.duplicate(true)


## Identity boundary: old pending hashes are never rebased during loading.
## A concrete nonpending entry adopts the optional visit, without resource grants.
static func _bamboo_field_v23_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		if state.has(BAMBOO_FIELD_VISIT_KEY) or not is_valid(state): return null
		if state[ACTIVE_BATTLE_KEY].get("schema_version") == 14: return null
		for receipt: Dictionary in state[SETTLEMENT_RECEIPTS_KEY].values():
			if receipt["schema_version"] == 13: return null
		return state.duplicate(true)


static func _civilian_rt_v15_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		if not is_valid(state):
			push_error("SkeletonGameState v14→v15: historical state is invalid")
			return null
		var active: Dictionary = state[ACTIVE_BATTLE_KEY]
		if not active.is_empty() and int(active["schema_version"]) == RT_CIVILIAN_ACTIVE_BATTLE_SCHEMA_VERSION:
			push_error("SkeletonGameState v14→v15: historical envelope cannot claim civilian active5")
			return null
		for receipt: Dictionary in state[SETTLEMENT_RECEIPTS_KEY].values():
			if int(receipt["schema_version"]) == RT_CIVILIAN_SETTLEMENT_RECEIPT_SCHEMA_VERSION:
				push_error("SkeletonGameState v14→v15: historical envelope cannot claim civilian receipt4")
				return null
		return state.duplicate(true)


## v12→v13 is an identity boundary, not automatic civil-life initialization.
static func _civil_life_v13_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		# The old writer could only emit child1. Loading preserves its entire
		# image, including an active battle's world hash and checkpoint lineage.
		if not is_valid(state) or int(state[QINGHE_TOWN_KEY]["schema_version"]) \
				!= QINGHE_TOWN_SCHEMA_VERSION:
			push_error("SkeletonGameState v12→v13: historical state cannot claim civil-life child2")
			return null
		return state.duplicate(true)


## v6→v7 is a dedicated consumer migration rather than a recursive/default merge.
## It accepts only the real v6 root schema or its already-migrated result, preserves every
## unrelated byte, and validates the final public GameState shape before returning it.
static func _qinghe_town_v7_migrator() -> Callable:
	return func(state: Dictionary) -> Variant:
		var out: Dictionary = state.duplicate(true)
		var root_version: Variant = out.get("schema_version", null)
		if typeof(root_version) == TYPE_INT and int(root_version) == SCHEMA_VERSION:
			if not is_valid(out):
				push_error("SkeletonGameState v6→v7: 已有当前版 GameState 不合法")
				return null
			return out
		if typeof(root_version) == TYPE_INT and int(root_version) == PRE_CURRENT_QI_SCHEMA_VERSION:
			if not _is_valid_pre_v9_state(out):
				push_error("SkeletonGameState v6→v7: 已有 schema-v3 GameState 不合法")
				return null
			return out
		if typeof(root_version) != TYPE_INT or int(root_version) not in [1, PRE_RT_BATTLE_SCHEMA_VERSION]:
			push_error("SkeletonGameState v6→v7: root schema_version 必须为 1 或 2")
			return null
		var day_v: Variant = out.get("current_day", null)
		if typeof(day_v) != TYPE_INT or int(day_v) < 0:
			push_error("SkeletonGameState v6→v7: current_day 必须为非负整数")
			return null
		if not out.has(QINGHE_TOWN_KEY):
			out[QINGHE_TOWN_KEY] = {
				"schema_version": QINGHE_TOWN_SCHEMA_VERSION,
				A_HE_TEA_LAST_DAY_KEY: -1,
			}
		elif not _is_valid_qinghe_town(out[QINGHE_TOWN_KEY], int(day_v)):
			push_error("SkeletonGameState v6→v7: 已有 qinghe_town 子树不合法")
			return null
		out["schema_version"] = PRE_RT_BATTLE_SCHEMA_VERSION
		if not _is_valid_pre_v8_state(out):
			push_error("SkeletonGameState v6→v7: 迁移后 GameState 不合法")
			return null
		return out


## 加载 TILES_DIR 下全部 tile JSON（文件名字典序，确定性），转 to_dict() 落进 world.tiles。
## 单文件加载失败 → push_error 跳过该文件（世界屏能查到的 tile 变少，好过整局游戏起不来）；
## 目录打不开 → push_error 返回空 dict（同样降级不崩溃）。
static func _seed_world_tiles() -> Dictionary:
	var out: Dictionary = {}
	for fname in _json_files(TILES_DIR, "_seed_world_tiles"):
		var tile := WorldTileState.from_json_string(FileAccess.get_file_as_string(TILES_DIR + fname))
		if tile == null:
			push_error("SkeletonGameState._seed_world_tiles: '%s' 加载失败（见上方 push_error）" % [fname])
			continue
		out[tile.id] = tile.to_dict()
	return out


## 某内容目录下全部 *.json 文件名，**按文件名字典序**（确定性——DirAccess 遍历序不可靠，ADR-0002 §3 同源纪律）。
## 目录打不开 → push_error 返回空数组（各调用方据此降级：世界少 tile / 无罪可犯 / 无物可搜，好过整局起不来）。
## 四个 def 目录加载器（tiles / crimes / items / loot tables）共用，避免各写一遍遍历+排序逻辑。
static func _json_files(dir_path: String, who: String) -> Array:
	var dir := DirAccess.open(dir_path)
	if dir == null:
		push_error("SkeletonGameState.%s: 无法打开 %s" % [who, dir_path])
		return []
	var fnames: Array = []
	for f in dir.get_files():
		if f.ends_with(".json"):
			fnames.append(f)
	fnames.sort()
	return fnames


## 加载 CRIMES_DIR 下全部罪行 def JSON（文件名字典序，确定性），转 `{crime_id: ClCrimeDef}`——玩家犯案入口
## （本 session）的罪行目录，Main 持有其结果（只读、全程不变），传给 `ClCrimeLedger.commit` 作查表权威 +
## 世界屏「作恶」按钮的来源。**照 _seed_world_tiles 惯例**：目录遍历 + 文件名 sort（确定性）+ from_json_string；
## 单文件加载失败 → push_error 跳过该文件（少一种可犯的罪好过整局起不来）；目录打不开 → push_error 返回空
## dict（同样降级不崩，世界屏「作恶」区为空）。**放 game_state 作静态 loader**：同 _seed_world_tiles 的「屏保持
## 无数据加载、装配惯例集中在 GameState」分工，Main 只调用不复制遍历逻辑。
static func load_crime_defs() -> Dictionary:
	var out: Dictionary = {}
	for fname in _json_files(CRIMES_DIR, "load_crime_defs"):
		var crime := ClCrimeDef.from_json_string(FileAccess.get_file_as_string(CRIMES_DIR + fname))
		if crime == null:
			push_error("SkeletonGameState.load_crime_defs: '%s' 加载失败（见上方 push_error）" % [fname])
			continue
		# codex#3 finding 2：重复 crime_id 不 last-write-wins 静默覆盖——push_error 跳过后者、保留先加载的
		# （同 CrimeSimRunner「重复即错误」既定语义 + 本 loader「坏则降级不崩」策略；content linter R1 也挡，但
		# 运行时 loader 不能只靠 linter 保证）。
		if out.has(crime.id):
			push_error("SkeletonGameState.load_crime_defs: 重复 crime_id '%s'（文件 %s）—— 跳过后者，保留先加载的" % [crime.id, fname])
			continue
		out[crime.id] = crime
	return out


## 加载 ITEMS_DIR 下全部物品 def JSON → `{item_id: LtItemDef}`（L9a）。**照 load_crime_defs 逐行同构**
## （文件名字典序确定性 / 单文件失败跳过 / 重复 id 不 last-write-wins）。Main 持有其结果（只读、全程不变）。
##
## **为什么 loader 落在 skeleton 而不是新造一个 `LtLootCatalog`**（L9a 决策，见报告 + loot_lab/STATUS）：
## ① 既有惯例就是「消费者自己遍历对方 `data/` 目录、只调对方的 `from_json_string`」——`_seed_world_tiles`
##    读 world_tile_lab、`load_crime_defs` 读 crime_law_lab、`SkeletonWorldEncounter` 读 combat 的
##    `data/encounters`，三个先例同形（skeleton CONTRACT §输入 的例外条已登记这条分工）；
## ② 新造 `LtLootCatalog` = loot_lab 新增 public 类型 → 触硬约束 #5，须同步 `loot_lab/CONTRACT.md`——
##    而该文件此刻**归 S2 且 loot_lab 正被另一 session 持有（L7 内容棒）**，本棒对 `loot_lab/` 只读；
## ③ 零新增跨 lab 契约面：只用到已登记的公共 loader（`LtItemDef`/`LtLootTableDef`.from_json_string）。
## 代价：L8 harness 将来要同一份目录加载逻辑时会重写一遍——届时若要上收 loot_lab，本函数原样搬即可（记 STATUS）。
static func load_item_defs() -> Dictionary:
	var out: Dictionary = {}
	for fname in _json_files(ITEMS_DIR, "load_item_defs"):
		var item := LtItemDef.from_json_string(FileAccess.get_file_as_string(ITEMS_DIR + fname))
		if item == null:
			push_error("SkeletonGameState.load_item_defs: '%s' 加载失败（见上方 push_error）" % [fname])
			continue
		if out.has(item.id):
			push_error("SkeletonGameState.load_item_defs: 重复 item id '%s'（文件 %s）—— 跳过后者，保留先加载的" % [item.id, fname])
			continue
		out[item.id] = item
	return out


## 加载 LOOT_TABLES_DIR 下全部掉表 def JSON → `{loot_id: LtLootTableDef}`（L9a）。同 load_item_defs 纪律。
## tile 的 `loot_tables[]` 里的 `loot.*` 引用在此查表（见 tile_loot_table_id）。加载失败 → 空 dict 降级：
## 世界屏「搜刮」按钮禁用（`_on_scavenge_requested` 对未知掉表 fail-loud 停在原状态，不崩）。
static func load_loot_tables() -> Dictionary:
	var out: Dictionary = {}
	for fname in _json_files(LOOT_TABLES_DIR, "load_loot_tables"):
		var table := LtLootTableDef.from_json_string(FileAccess.get_file_as_string(LOOT_TABLES_DIR + fname))
		if table == null:
			push_error("SkeletonGameState.load_loot_tables: '%s' 加载失败（见上方 push_error）" % [fname])
			continue
		if out.has(table.id):
			push_error("SkeletonGameState.load_loot_tables: 重复 loot 表 id '%s'（文件 %s）—— 跳过后者，保留先加载的" % [table.id, fname])
			continue
		out[table.id] = table
	return out


## 加载 STATUSES_DIR 下全部 status def JSON → **`{status_id: display_name}`**（V2）。照 `load_item_defs`
## 逐行同构（文件名字典序确定性 / 单文件失败跳过 / 重复 id 不 last-write-wins）。Main 持有其结果
## （只读、全程不变），用于把装备 `grant_status_ids` 里的 `status.*` 翻成玩家看得懂的词条名。
##
## **为什么只返 `{id: display_name}` 而不是 `{id: StatusDef}`**：这不是省事，是把「只取 display_name」
## 那条 CONTRACT 限定从注释变成**结构性的**。`StatusDef` 上还挂着 `max_stacks` / `stack_scaling` /
## `low_hp_attack_ramp` / `dot` —— 一旦展示链上握着整个 def，下一棒就会很自然地想在世界屏上算
## 「这一层叠不叠得上」「这条词条值多少伤害」，而那是**战斗规则**：在场景树侧算它 = 现场模拟
## （ADR-0005 #9 / 硬约束 #3），也就是本 lab CLAUDE.md 那张禁入名单要挡的东西。
## 手上只有一张名字表，那条路就物理上走不通。
##
## **为什么不走 `BattleAssembler.load_libs()`**（它也在白名单里、`battle_screen` 正用着它）：
## ① 那个入口一次读四个目录（skills 18 + loadouts 34 + mindlaws 6 + statuses 22 = 80 个 JSON），
##    而世界屏只需要最后那 22 个 —— 而这条路径在 GUT 里被每一次 `_mount` 走一遍；
## ② 更要紧的是：**它返的是四份 def 对象**，正是上一段要避开的那种手感。
## 代价（诚实记账）：本函数自己钉了一遍目录常量，combat 若搬走 `data/statuses/` 本函数会静默返空
## （屏退回裸 `status.*` id，见 `SkeletonMain._perk_name`）。故 `test_game_state` 有一道 drift 门拿
## **`BattleAssembler.load_libs()["statuses"]` 这条独立路径**逐条对拍本函数的输出 —— 目录搬了、
## 字段改名了、或有人把这里换成硬编码的中文表，那道门都会红。
static func load_status_names() -> Dictionary:
	var out: Dictionary = {}
	for fname in _json_files(STATUSES_DIR, "load_status_names"):
		var st := StatusDef.from_json_string(FileAccess.get_file_as_string(STATUSES_DIR + fname))
		if st == null:
			push_error("SkeletonGameState.load_status_names: '%s' 加载失败（见上方 push_error）" % [fname])
			continue
		if out.has(st.id):
			push_error("SkeletonGameState.load_status_names: 重复 status id '%s'（文件 %s）—— 跳过后者，保留先加载的" % [st.id, fname])
			continue
		out[st.id] = st.display_name
	return out


## 加载 STATUSES_DIR 下全部 status def JSON → **`{status_id: {element: signed_bp}}`**（R2）。
## 逐行同构于 `load_status_names`（文件名字典序确定性 / 单文件失败跳过 / 重复 id 不 last-write-wins），
## **只是取的字段不同**：那份取 `display_name`，这份取 `resists`。**`resists` 为空的 status 不入表**
## （identity 是空 dict，登记一个空条目只会让下游多一次判空）。
##
## **为什么可以取这个字段，而 `load_status_names` 的注释说「只取 display_name」**（这一段是那条限定的
## 修订理由，CONTRACT §输入 ② 已同步改）：那条限定当初要挡的是**「握着整个 def 就会想在场景树侧算战斗」**
## —— 点名的例子是 `max_stacks`（这一层叠不叠得上）、`low_hp_attack_ramp`/`dot`（这条词条值多少伤害），
## 三个都得**配上运行时状态与 DamagePipeline 的算术**才有意义。`resists` 不是那种字段：
## 它是**一个纯静态的内容标量**（`{element: 万分比}`，`StatusDef.from_dict` 直接归一化出来的），
## 屏把它原样印出来**不需要任何战斗规则** —— 与印 `LtItemDef.stat_mods` 的 `防 +14` 是同一类展示。
## **本函数刻意仍不返 def**：返的是 `resists` 的深拷贝投影，故「握着整个 def」那条结构性防线一格没退
## （`max_stacks`/`dot`/`low_hp_attack_ramp` 在展示链上仍然**够不着**）。
##
## **⚠ 屏能印这个数，不等于屏知道它意味着多少伤害**：万分比 → 伤害乘区的那条规则
## （`DamagePipeline.fold_factor_bp(GROUP_RESIST)` 的 `10000 − Σresist_bp` 与它的夹取、以及 `MIN_DAMAGE`
## 会把 100% 抗性顶回 1 点）**在禁入名单上**，skeleton 一个字都不许复述。展示侧只准说
## 「这条词条对这个属性是 +N% / −N%」，**不准说「这一下会挨双倍」** —— 那是 combat 的话。
##
## 代价（诚实记账）：同 `load_status_names`，本函数自己钉了一遍目录常量 —— combat 若搬走
## `data/statuses/`，本函数静默返空、世界屏那一行整行消失。**看门的是
## `test_world_screen.test_the_body_line_prints_exactly_the_resist_your_gear_really_carries`**：
## 它的期望值走 `BattleAssembler.load_libs()["statuses"]` 这条**独立路径**取 `resists`，
## 目录搬了/字段改名了/有人把系数写死进 skeleton，两边当场分叉。
## （`test_game_state` 那道 drift 门只对拍 `load_status_names` 的 display_name，**不覆盖本函数** ——
## 那份测试不在 R2 的 owns 里，故本函数的看门人落在世界屏那条差值门上，不是又加了一道。）
static func load_status_resists() -> Dictionary:
	var out: Dictionary = {}
	for fname in _json_files(STATUSES_DIR, "load_status_resists"):
		var st := StatusDef.from_json_string(FileAccess.get_file_as_string(STATUSES_DIR + fname))
		if st == null:
			push_error("SkeletonGameState.load_status_resists: '%s' 加载失败（见上方 push_error）" % [fname])
			continue
		if out.has(st.id):
			push_error("SkeletonGameState.load_status_resists: 重复 status id '%s'（文件 %s）—— 跳过后者，保留先加载的" % [st.id, fname])
			continue
		if (st.resists as Dictionary).is_empty():
			continue
		out[st.id] = (st.resists as Dictionary).duplicate(true)
	return out


## 一场战斗打完后推进 state：battles_fought +1、next_seed +1 —— **经 Reducer**（硬约束 #1）。
## 失败（reducer 拒绝，理论上不会）→ push_error 返回原 state 深拷贝（不静默吞掉进度、也不崩）。
##
## **`outcome`（D-2 新增，可选）= `report["outcome"]`**（combat `4b342cb` 交付的战果投影，此前 skeleton 侧
## **零消费**）。给了它就多做两件事，**同一批 delta、同一次 `Reducer.apply`**（整批原子：hp 掉了必记账、
## 记了账 hp 必掉）：
##   ① **hp 落盘**：玩家单位的终局 hp 写回 `player.stats.hp` → 下一场从那个 hp 开打。
##      这是「拖时间优于赶路」那条反向激励的第一副解药：hp 成了整局的有限预算，而**搜刮要推进天数 →
##      推进天数要出行 → 出行会遭遇 → 遭遇扣血**，磨时间第一次开始花钱。
##   ② **战果落账**：`record` 子树（胜/败场次、连败、打倒过谁），见 `new_record`。
## 缺省 `{}`（菜单「新游戏/继续」那条战斗路径 Main 手上没有 report）→ **`_outcome_deltas` 第一行就原样
## 返回空数组**，只做 +1/+1，行为与 D-2 之前逐位一致（D-2R 加的契约守卫全部排在那条早退之后，碰不到这条路径）。
##
## **非空 outcome 而契约字段读不出来（D-2R）→ 整批不施加、原样返回 state 深拷贝 + push_error**
## （`_outcome_deltas` 返 null）。**为什么连 +1/+1 也一起不做**：本函数的既有语义就是「整批原子」
## （hp 掉了必记账、记了账 hp 必掉），且 D-2 的病根正是「读不到就取个默认值接着走」——半推进
## （seed 前进了但 hp 没落）恰恰是那种「看着正常的错状态」。宁可整局卡在原地并打红，也不静默前进。
##
## **仍然不记战斗内容**（逐回合事件/伤害明细）：v0 存的是「进度」与「战果」，不是「战报」；BattleReport
## 是 combat 的瞬态词汇，不入长期 state（否则 GameState 被战斗词汇污染 + StateHash 抖动）。`outcome` 正是
## combat 为「打完之后世界该记什么」划出的那层稳定投影，故只取它、不刨 `final_state`/`events`。
static func advance_after_battle(state: Dictionary, outcome: Dictionary = {}) -> Dictionary:
	var deltas: Array = [
		WorldDelta.from_dict({
			"target_path": "battles_fought", "op": "add", "value": 1,
			"source_system": SOURCE, "reason": "battle_done"}),
		WorldDelta.from_dict({
			"target_path": "next_seed", "op": "add", "value": 1,
			"source_system": SOURCE, "reason": "advance_seed"}),
	]
	var extra: Variant = _outcome_deltas(state, outcome)
	if extra == null:
		push_error("SkeletonGameState.advance_after_battle: outcome 契约字段读不出来（见上方 push_error）—— 整批不施加")
		return state.duplicate(true)
	deltas.append_array(extra as Array)
	for d in deltas:
		if d == null:
			push_error("SkeletonGameState.advance_after_battle: WorldDelta 构造失败")
			return state.duplicate(true)
	var next: Variant = Reducer.apply(state, deltas)
	if next == null:
		push_error("SkeletonGameState.advance_after_battle: Reducer 拒绝（state 形状不对？）")
		return state.duplicate(true)
	return next


## `report["outcome"]` → 落进 GameState 的那批 WorldDelta（hp + 战绩）。空 outcome → 空数组（无副作用）。
##
## **hp 的两个口径，照 combat 留在 `battle_sim.gd:947` 的注释办**：
##   · 落盘用 `maxi(hp, 0)` —— `outcome` 里的 hp **可以是负数**（结算契约④：hp 写入是 `-post_shield`，
##     overkill 不夹取）；
##   · 「这场掉了多少血」直接读 `hp_lost`（已夹取、不含 overkill），**别自己减** —— 本函数因此不做减法。
## 再往上夹一层 `hp_max`：正常路径下终局 hp 恒 ≤ 入场 hp（场内治疗上限就是入场 hp），这层夹取是**防将来
## combat 放开治疗上限时把超额血静默烘焙进持久层**的守卫，不是当前可达路径。
##
## **为什么写回 `stats.hp` 是安全的**（这条前提必须成立，否则整个写回是错的）：`LtBuildAssembler.augment`
## 的 stat_mods 白名单 = `LtItemDef.STAT_MOD_KEYS` = **attack/defense/speed/evasion 四维**，**碰不到
## hp/hp_max**（hp/qi 在 loot_lab 的口径里是「资源」不是「属性」）。故终局 hp 是「基础 hp 减去伤害」，
## 不含任何装备加成 —— 写回持久层不会把装备烘焙进去（`augment` 是每战一次的投影，永不回写持久 stats）。
## **一旦将来装备能加 max_hp，这条前提就没了，本函数必须同步改**（`test_game_state` 有一条门钉着它）。
##
## **只写第一个玩家侧单位**：当前全部世界遭遇都是 1 名玩家单位 vs N 敌，而 GameState 里也只有一个玩家。
## 遍历序 = `outcome.units` 序 = setup 序（combat 保证确定性），故「第一个」是确定的，不依赖 dict 遍历序。
##
## ---- **契约守卫（D-2R）：读不到的字段一律 fail-loud 返 `null`，绝不取静默默认值** ----
##
## **病根**：D-2 这里写的是 `.get("hp", 0)`。把 combat `_build_outcome` 里的 `"hp"` 改个名，本函数就**每场
## 战斗把 `player.stats.hp` 写成 0** —— 而 `is_valid` 接受 hp 0、世界屏有专门的「力竭」分支，于是存盘、
## 重启后仍是 0，**三份 skeleton 测试 174/174 全绿**。这是「断言被失败值满足」的源头：静默默认值让**读取
## 失败**与**合法极端值**变成同一个数。故契约字段缺失 = fail-loud（本 lab 既有惯例：push_error + 返 null，
## 由调用方整批 bail），不是取默认值。
##
## **守这几个键**（判据：**缺了会产出一个「看着合法」的错状态**）：
##   · `units`（非空数组）——缺了就一个玩家单位都找不到 → hp 永远不落盘 = 静默退回 D-2 之前的行为；
##     且 `_defeated_counts` 的 uid→character_id 翻译表也空 → `defeated` 永远记不上；
##   · **玩家侧单位存在**——它是 `side` 键的守卫（`side` 改名/改口径 → 一个玩家单位都匹配不到，同上）。
##     每场战斗必有玩家单位，找不到只可能是形状漂移；
##   · 玩家单位的 **`hp`（须 TYPE_INT）**——**本条就是病根本身**。只校验 `has("hp")` 不够：`int(null)` 也是 0，
##     故连类型一起守（持久层本来就只收整数，canonical 纪律；JSON round-trip 过的 outcome 得由调用方转回 int）；
##   · `result`（非空字符串）——缺了则既不计胜也不计败、且 `loss_streak` 每场被 set 成 0：一份「打了 20 场、
##     0 胜 0 负 0 连败」的台账，每个字段都合法、整体是假的；
##   · `casualties`（Dictionary）+ `casualties.enemy`（Array）——缺了则「打赢过什么」永远空着，而 wins 照涨，
##     看起来只是「还没打倒过谁」；
##   · 死者 uid 的 **`character_id`（非空）**——翻不出身份就少记一次 defeated（`_defeated_counts` 内守）。
##   · **`hp_lost`（须 TYPE_INT，Y3 起，只在玩家被打倒那一支上读）**——本函数拿它算「这一场扣掉的血
##     够不够一次起身的价钱」（见 ①b）。缺了就静默按 `hp_lost = 0` **收满一份折损**，
##     于是每一场败仗都白扣 24 点永久上限而 `is_valid` 全部接受 —— 同 `hp` 那一条完全同型的坑。
##     **它此前在下面「刻意不守」那一列**，判据没变（缺了会不会产出一个「看着合法」的错状态），
##     变的是「本函数读不读它」。
##
## **这几个键刻意不守**（缺了不会产出错状态，加了只是噪音）：
##   · `hp_max`——**本函数根本不读它**（读了才是 bug，见 PLAYER_HP_MAX_KEY 的棘轮警告）；
##   · `statuses`/`qi`/`escaped`/`alive`/`hp_start`/`turns`/`objective_result`/`kills`——同样一个都不读
##     （`kills` 是**故意**不读的：`casualties` 才是死亡权威，见 ③ 段）；不读的字段没有「静默默认值」可言；
##   · `schema_version`——**不做版本相等门**：那是迁移策略，不是本函数的读取契约；combat 纯增字段式 bump
##     会让全部 skeleton 战斗直接 abort，代价与收益不成比例（形状真变了，上面六条守卫会先红）。记 STATUS。
## Narrow consequence DTO for the source-authorized, no-HP-heal ordinary RT
## adapter. This is not a legacy BattleReport and grants no source authority.
## Returns the existing ordinary HP/record/collapse deltas, without advancing
## next_seed, battles_fought, day, Qi or RNG. The owning host commits one batch.
static func ordinary_battle_outcome_deltas(state: Dictionary, outcome: Dictionary) -> Variant:
	if not is_valid(state) or not _has_rt_keys(outcome, ["schema_version", "result", "units", "casualties"]) \
			or typeof(outcome["schema_version"]) != TYPE_INT or int(outcome["schema_version"]) != 1 \
			or typeof(outcome["result"]) != TYPE_STRING \
			or String(outcome["result"]) not in ["win", "lose", "draw", "timeout"] \
			or typeof(outcome["units"]) != TYPE_ARRAY or (outcome["units"] as Array).size() < 2 \
			or typeof(outcome["casualties"]) != TYPE_DICTIONARY \
			or not _has_rt_keys(outcome["casualties"], ["enemy"]) \
			or typeof(outcome["casualties"]["enemy"]) != TYPE_ARRAY:
		return null
	var ids: Array[String] = []
	var downed: Array[String] = []
	var counts: Dictionary = {}
	var player_count: int = 0
	for value: Variant in outcome["units"]:
		if typeof(value) != TYPE_DICTIONARY:
			return null
		var unit: Dictionary = value
		if not _has_rt_keys(unit, ["id", "character_id", "side", "hp", "hp_lost"]):
			return null
		for key: String in ["id", "character_id", "side"]:
			if typeof(unit[key]) != TYPE_STRING or String(unit[key]).is_empty():
				return null
		if typeof(unit["hp"]) != TYPE_INT or typeof(unit["hp_lost"]) != TYPE_INT \
				or int(unit["hp"]) < 0 or int(unit["hp_lost"]) < 0 \
				or int(unit["hp_lost"]) > INT64_MAX - int(unit["hp"]) \
				or ids.has(String(unit["id"])):
			return null
		ids.append(String(unit["id"]))
		if String(unit["side"]) == "player":
			player_count += 1
			if int(unit["hp"]) + int(unit["hp_lost"]) != player_hp(state) \
					or int(unit["hp"]) > player_hp_max(state) \
					or String(unit["character_id"]) != "player":
				return null
		elif String(unit["side"]) == "enemy":
			if int(unit["hp"]) == 0:
				downed.append(String(unit["id"]))
				var cid: String = String(unit["character_id"])
				counts[cid] = int(counts.get(cid, 0)) + 1
		else:
			return null
	var sorted_ids: Array[String] = ids.duplicate()
	sorted_ids.sort()
	for dead_id: Variant in outcome["casualties"]["enemy"]:
		if typeof(dead_id) != TYPE_STRING:
			return null
	if player_count != 1 or ids != sorted_ids or outcome["casualties"]["enemy"] != downed:
		return null
	var record: Dictionary = battle_record(state)
	var result: String = String(outcome["result"])
	if (result == "win" and int(record["wins"]) == INT64_MAX) \
			or (result == "lose" and (int(record["losses"]) == INT64_MAX \
				or int(record["loss_streak"]) == INT64_MAX)):
		return null
	for cid: String in counts:
		if int(record["defeated"].get(cid, 0)) > INT64_MAX - int(counts[cid]):
			return null
	return _outcome_deltas(state, outcome)


static func _outcome_deltas(state: Dictionary, outcome: Dictionary) -> Variant:
	var out: Array = []
	if outcome.is_empty():
		return out                                        # 缺省 `{}` 路径：守卫全部排在这条早退之后
	var units_v: Variant = outcome.get("units", null)
	if typeof(units_v) != TYPE_ARRAY or (units_v as Array).is_empty():
		push_error("SkeletonGameState._outcome_deltas: outcome.units 缺失/非数组/为空 —— 非空 outcome 必带单位表，不静默当作「没打过」")
		return null
	var units: Array = units_v
	var result_v: Variant = outcome.get("result", null)
	if typeof(result_v) != TYPE_STRING or (result_v as String).is_empty():
		push_error("SkeletonGameState._outcome_deltas: outcome.result 缺失/非字符串/为空 —— 不静默记成「既不胜也不败」")
		return null
	var result: String = result_v

	# ① hp 落盘（player.stats.hp；hp_max 一律不写，见 PLAYER_HP_MAX_KEY 的棘轮警告）。
	var hp_max: int = player_hp_max(state)
	var player_unit: Variant = null
	for u in units:
		if typeof(u) == TYPE_DICTIONARY and String((u as Dictionary).get("side", "")) == "player":
			player_unit = u
			break
	if player_unit == null:
		push_error("SkeletonGameState._outcome_deltas: outcome.units 里没有 side=='player' 的单位 —— 每场战斗必有玩家单位，读不到就不落盘")
		return null
	var hp_v: Variant = (player_unit as Dictionary).get("hp", null)
	if typeof(hp_v) != TYPE_INT:
		push_error("SkeletonGameState._outcome_deltas: 玩家单位缺 'hp' 键或非整数（得到 %s）—— 取默认值会把玩家静默写成 0（is_valid 接受、UI 有力竭分支，全测试仍绿），故 fail-loud" % [hp_v])
		return null
	out.append(WorldDelta.from_dict({
		"target_path": "player.stats.hp", "op": "set",
		"value": clampi(int(hp_v), 0, hp_max),
		"source_system": SOURCE, "reason": "battle_hp"}))

	# ---- ①b **谷底的败仗不再免费（Y3）：把「输一场仗的代价」的下界钉在「起身的代价」上。** ----
	#
	# **病灶（Y2 交回的那条不依赖任何策略的规则事实）**：上面这条 delta 的下界是 **0**，
	# 于是**一场败仗最多只扣得走「你此刻还剩的那点血」** —— 而 `rally` 把玩家放的正是
	# `MIN_ACTION_HP` = 1 那一格。三个数（战果下界 0 · `MIN_ACTION_HP` 1 · `rally` 落点 1）叠在一起，
	# 「在 1 点血上输一场」的代价恒为 **1 点血**，与那一场打得多惨完全无关。
	# 于是「败北的价码是一张越穷折扣越大的价目表」（设计评议那条诊断）在谷底达到极限：
	# **最便宜的那一档变成了可以反复回去的地方。**
	#
	# **本段做的事，一句话**：如果这一场把玩家打倒了（终局 hp ≤ 0），而它**扣掉的血少于一次起身的价钱**，
	# 就折掉**一整次起身**的永久气血上限（同一种货币、同一个常量，玩家看得见的同一个读数「旧伤」）。
	#   `scar = collapse_bruise(hp_lost, hp_max)`
	# 🔴 **Y4（2026-07-30）改了这个式子的形状，理由整段写在 `collapse_bruise` 里，别在这里读第二份**：
	# Y3 原式收的是**差额**（1~23 点），而它消费掉的是**整整一次起身**（`rallies_left` 是 24 的下取整）——
	# 两个数不再互相整除，于是「屏上说还能起身 1 次、这一败只添旧伤 23」的玩家败完之后一次也起不来，
	# 那 23 点上限什么也没买到。Y4 按面额收满一份。**Y3 的规则原文（总代价 ≥ 一次起身的价钱）一字未撤，
	# 而且更贵。**
	#
	# **为什么是这个形状，而不是另外三种**（都考虑过，逐条记下否掉的理由）：
	#   · **改 `rally` 落点到 `MIN_ACTION_HP + k`（STATUS 记的第一个候选）✗**：农场的每一圈仍然是
	#     「付 24 换回能行动」，圈数仍是 4，产出仍是每圈 3 件 —— **它只把谷底那个数字改大，不改经济**。
	#     而且 `MIN_ACTION_HP` 那段注释明写「多一点都是白送的血」。
	#   · **把折损搬到「被打倒」那一刻、让起身免费 ✗**：账面完全等价（每圈仍是 24、仍是 4 圈），
	#     只是给同一笔钱换了个收费窗口。**改名不是修复。**
	#   · **把 overkill（`outcome.hp` 的负数部分）整段计入折损 ✗**：它确实也能反转价目表，但代价无界
	#     —— 黑风寨巡逻队一场就能把上限打到底，于是「还能倒下几次」从一个小整数变成一条谁也说不清的
	#     曲线，正是 `COLLAPSE_HP_MAX_FLOOR` 那段注释判出局的形状。
	#
	# **它为什么满足 X6 的四条约束（逐条核）**：
	#   · **不引入任何「随天数变好」的机制**：本段一个字都没碰 `current_day`（ROADMAP 那条贯穿纪律）。
	#   · **不靠禁用按钮**：屏上一颗按钮的 `disabled` 都没动，玩家照旧可以在 1 点血上出门 ——
	#     只是输了要按价付钱。替玩家做决定正是 X3 明令禁止的那件事。
	#   · **「你还能倒下 4 次」这个小整数一位没变**：`hp_lost >= COLLAPSE_HP_MAX_COST` 时 `scar == 0`,
	#     也就是说**只要玩家是在 ≥24 点血上被打倒的，本段完全不发生**，序列仍是 120→96→72→48→24。
	#     被收钱的只有「已经站不住了还硬撑」这一种打法，而那正是要收钱的那一种。
	#     **Y4 之后这句话更强了**：不但序列没变，连**离开序列这件事都不可能发生了**
	#     （折损恒为整份 → `hp_max` 恒在刻度上，见 `PLAYER_HP_MAX_KEY` 那条同余不变量）。
	#   · **上界夹在 `COLLAPSE_HP_MAX_FLOOR` 上**：折损永不越过下限（否则 `rallies_left` 的算术
	#     与「折到底 = 24」这条既定事实一起漂掉）。
	#
	# **对 X6 替换点的影响（拍板 A/B/C 时必须一起改，故写在这里）**：`PLAYER_HP_MAX_KEY` 从此有
	# **两个**写入者（`rally` 与本段），两者都是「常量减法」而**不是**从 outcome 读回 `hp_max`
	# —— 那段警告要防的棘轮（把战斗派生的 hp_max 写回持久层）本段一样没有碰。
	# **替换点因此多一项**：`_outcome_deltas` 的这条 delta 与 X6 那一组同生共死
	# （候选 A 删掉整层缓冲时，本段也要删 —— 没有 `rally` 就没有「起身的价钱」可以对齐）。
	#
	# **`hp_lost` 从「刻意不守」升级为「必守」**（见下方那张守卫表）：本段一旦读它，
	# 缺失就不再是「少读一个没用的字段」，而是**静默按 `hp_lost = 0` 收满 24 点** ——
	# 一个「看着完全合法」的错状态，正是 D-2R 那条判据点名的形状。
	if int(hp_v) <= 0:
		var lost_v: Variant = (player_unit as Dictionary).get("hp_lost", null)
		if typeof(lost_v) != TYPE_INT:
			push_error("SkeletonGameState._outcome_deltas: 玩家单位缺 'hp_lost' 键或非整数（得到 %s）—— 取默认值 0 会把每一场败仗都按满额折损收费（is_valid 全部接受），故 fail-loud" % [lost_v])
			return null
		var scar: int = collapse_bruise(int(lost_v), hp_max)
		if scar > 0:
			out.append(WorldDelta.from_dict({
				"target_path": WorldDelta.join_segments(["player", PLAYER_HP_MAX_KEY]), "op": "set",
				"value": hp_max - scar,
				"source_system": SOURCE, "reason": "collapse_bruise"}))

	# ② 胜/败场次 + 连败。**loss_streak 用 op:set 而非 add**：它一条 delta 要表达两种语义（败 +1 / 其余归零），
	#    add 表达不了归零，而两条互斥的 delta（先归零再 +1）在同一批里会互相覆盖得看顺序 —— 算好再 set 最直白。
	if result == BattleSim.RESULT_WIN:
		out.append(WorldDelta.from_dict({
			"target_path": WorldDelta.join_segments([RECORD_KEY, "wins"]), "op": "add", "value": 1,
			"source_system": SOURCE, "reason": "battle_win"}))
	elif result == BattleSim.RESULT_LOSE:
		out.append(WorldDelta.from_dict({
			"target_path": WorldDelta.join_segments([RECORD_KEY, "losses"]), "op": "add", "value": 1,
			"source_system": SOURCE, "reason": "battle_lose"}))
	out.append(WorldDelta.from_dict({
		"target_path": WorldDelta.join_segments([RECORD_KEY, "loss_streak"]), "op": "set",
		"value": (loss_streak(state) + 1) if result == BattleSim.RESULT_LOSE else 0,
		"source_system": SOURCE, "reason": "battle_streak"}))

	# ③ 打倒过谁：`casualties.enemy`（终局 hp≤0 的敌方 uid，**死亡的权威**——dot/反弹致死不发 death 事件，
	#    故 `kills` 只是「有归属」的子集，不能拿它当判据）→ 经 units 表翻成 `character_id` 计数。
	#    **不以整场胜负为门**：「被打倒的是谁」与「这场赢没赢」是两条正交的轴（后者已由 wins/losses 承载）；
	#    拿胜负去门它会静默丢掉「三个里干掉两个然后倒下」这种真实信息。
	#    同款敌人死两个 → 先聚合再出**一条** delta（同路径两条 set 会各自基于旧值算，第二条把第一条盖掉）。
	var counts_v: Variant = _defeated_counts(outcome)
	if counts_v == null:
		return null                                       # _defeated_counts 已 push_error（casualties 形状/身份翻译）
	var counts: Dictionary = counts_v
	var cids: Array = counts.keys()
	cids.sort()                                       # 字典序 = 确定性（不依赖 dict 遍历序）
	var defeated: Dictionary = battle_record(state).get("defeated", {})
	for cid in cids:
		var path: String = WorldDelta.join_segments([RECORD_KEY, "defeated", String(cid)])
		if path.is_empty():
			out.append(null)                          # join_segments 已 push_error；null 交上层整批 bail
			continue
		out.append(WorldDelta.from_dict({
			"target_path": path, "op": "set",
			"value": int(defeated.get(cid, 0)) + int(counts[cid]),
			"source_system": SOURCE, "reason": "battle_defeated"}))
	return out


## `outcome` → `{敌方 character_id: 本场被打倒几个}`。uid→character_id 的翻译表来自 `outcome.units`
## （投影自带，不必回头刨 setup）。
##
## **读 `casualties.enemy` 而不是 `kills.player`**（combat `battle_sim.gd:948` 明写）：`casualties` 取自终局
## hp≤0，是**死亡的权威**；`kills` 只是其「有归属」的子集 —— **dot（回合起始结算）与 reflect（副伤害）致死
## 不发 death 事件**，故这类死者 `killed_by` 为空、不进 `kills` 任何一侧。读 `kills` = 玩家用毒/反弹打死的
## 敌人不算「打赢过」。`test_game_state` 的 dot 致死用例钉着这条（合成 outcome 必须让两个来源**可区分**：
## 全用同一份 dead_uids 构造的 fixture 里，读哪个都一样绿）。
##
## **fail-loud（D-2R）**：`casualties` 形状不对、或死者 uid 翻不出非空 `character_id` → push_error 返 `null`
## （上层整批 bail）。此前是「跳过」——跳过 = 少记一次 defeated 而其余照常落盘，正是那种「看着合法」的错状态。
static func _defeated_counts(outcome: Dictionary) -> Variant:
	var casualties_v: Variant = outcome.get("casualties", null)
	if typeof(casualties_v) != TYPE_DICTIONARY:
		push_error("SkeletonGameState._defeated_counts: outcome.casualties 缺失/非 Dictionary —— 死亡的权威读不到，不静默当作「谁也没打倒」")
		return null
	var dead_v: Variant = (casualties_v as Dictionary).get("enemy", null)
	if typeof(dead_v) != TYPE_ARRAY:
		push_error("SkeletonGameState._defeated_counts: outcome.casualties.enemy 缺失/非数组 —— 同上")
		return null
	var by_uid: Dictionary = {}
	for u in (outcome.get("units", []) as Array):
		if typeof(u) != TYPE_DICTIONARY:
			continue
		by_uid[String((u as Dictionary).get("id", ""))] = String((u as Dictionary).get("character_id", ""))
	var out: Dictionary = {}
	for uid in (dead_v as Array):
		var cid: String = String(by_uid.get(String(uid), ""))
		if cid.is_empty():
			push_error("SkeletonGameState._defeated_counts: 死者 uid '%s' 在 units 里翻不出 character_id —— 不编假身份、也不静默少记一次战果" % [uid])
			return null
		out[cid] = int(out.get(cid, 0)) + 1
	return out


# ---------- 服药回血（D-4b：hp 恢复通道的 skeleton 那一半） ----------

## `LtItemDef.consume_effects` → 回血那条 WorldDelta（`player.stats.hp` op:set）。
## 返回 `[]` = 这次服用不该改 hp（无 hp 效果 / 已经满血），非空 = 恰一条 delta。**不 mutate 入参**。
##
## **为什么这条 delta 由 skeleton 产而不是 loot_lab（层次纪律，硬约束 ⑤ —— loot_lab CONTRACT/STATUS 定案）**：
## 回血的落点 `player.stats.hp` 与夹取上限 `player.hp_max` **都是本类的字段**，loot_lab 认识它们就等于
## 依赖对方的状态形状。故分工是：`LtLootLedger.consume` 只产「owned −1」，效果数据由 `consume_effects`
## 承载，**消费方读它自己补这一条**，两条 delta 由调用方**同一批** `Reducer.apply`（原子：扣了药必回血、
## 回了血必扣药；拆成两批就会出现「药没了血没回」或反过来的半成功状态）。
##
## **⚠ 上界夹取是 load-bearing 的，不是防御性写法**：没有它，残血嗑药会把 `player.stats.hp` 顶到
## `hp_max` 之上 —— 而 `is_valid` **不校验 hp ≤ hp_max**（hp 只是 stats 里一个整数），世界屏会显示
## 「气血 145/120」，`is_wounded` 的万分比比较从此永远为假，且这份超额血会**存进档、跨场累积**。
## 换句话说这又是一条「静默失效走廊」：每一层都接受它，没有任何一环会表态。
## 下界 0 同理（防坏档里的负 hp 被这条 delta 原样搬进新状态）。
##
## **只认 hp 一维**：`LtItemDef.CONSUME_EFFECT_KEYS` v1 只有 `hp`；虽然玩家现在有持久化 `current_qi`，
## 该消费品协议尚无 qi 效果。对方加维度时
## 这里读不到新键 → 那一维静默无效果，**不是**产出错状态，故不做 fail-loud 守卫（判据同 `_outcome_deltas`
## 的「哪些键刻意不守」：缺了会不会产出一个「看着合法」的错状态）。
static func heal_deltas(state: Dictionary, effects: Dictionary) -> Array:
	var gain: int = int(effects.get("hp", 0))
	if gain <= 0:
		return []
	var hp: int = player_hp(state)
	var healed: int = clampi(hp + gain, 0, player_hp_max(state))
	if healed == hp:
		return []                                         # 已满血（或坏档夹回原值）→ 不产空转 delta
	return [WorldDelta.from_dict({
		"target_path": "player.stats.hp", "op": "set", "value": healed,
		"source_system": SOURCE, "reason": "consume_heal"})]


## `LtItemDef.consume_effects.satiety` → 顶层温饱余额的 WorldDelta。与 heal_deltas 同一纪律：
## 只产 delta、不 mutate，夹到上限，已经满额或无该维效果时返回 []。
static func satiety_deltas(state: Dictionary, effects: Dictionary) -> Array:
	if is_run_terminal(state):
		return []
	var gain: int = int(effects.get("satiety", 0))
	if gain <= 0:
		return []
	var current: int = satiety(state)
	var restored: int = clampi(current + gain, 0, SkeletonSurvivalTick.SATIETY_MAX)
	if restored == current:
		return []
	return [WorldDelta.from_dict({
		"target_path": SATIETY_KEY, "op": "set", "value": restored,
		"source_system": SOURCE, "reason": "consume_satiety"})]


## 一件消耗品在 skeleton 所拥有维度上的完整效果批。固定顺序 hp → satiety，便于 golden/replay；
## 调用方把它与 loot ledger 的库存扣减放进同一次 Reducer.apply，杜绝半成功。
static func consume_effect_deltas(state: Dictionary, effects: Dictionary) -> Array:
	if is_run_terminal(state):
		return []
	var out: Array = heal_deltas(state, effects)
	out.append_array(satiety_deltas(state, effects))
	return out


# ---------- 玩家血量与战绩的只读查询（D-2；查询宽松、形状把关在 is_valid） ----------

## 玩家当前 hp（`player.stats.hp`）。缺失/形状不对 → 退回出生值（同 `current_loadout_id` 的兜底哲学）。
static func player_hp(state: Dictionary) -> int:
	var player: Variant = state.get("player", {})
	if typeof(player) != TYPE_DICTIONARY:
		return int(PLAYER_SEED_STATS["hp"])
	var stats: Variant = (player as Dictionary).get("stats", {})
	if typeof(stats) != TYPE_DICTIONARY or not (stats as Dictionary).has("hp"):
		return int(PLAYER_SEED_STATS["hp"])
	return int((stats as Dictionary)["hp"])


## 玩家 hp 上限（`player.hp_max`）。缺失（迁移前的老档在只读路径上被读到）→ 退回出生值 **而不是退回
## `stats.hp`**：退回 stats.hp 恰恰复刻了本棒要修的那个坑（带伤时上限跟着掉 → 比值恒为满血）。
static func player_hp_max(state: Dictionary) -> int:
	var player: Variant = state.get("player", {})
	if typeof(player) != TYPE_DICTIONARY:
		return int(PLAYER_SEED_STATS["hp"])
	var hp_max: int = int((player as Dictionary).get(PLAYER_HP_MAX_KEY, PLAYER_SEED_STATS["hp"]))
	return maxi(hp_max, 1)                            # 上限恒 ≥1（0 会让比值除零 + 让 UI 显示 x/0）


## 当前温饱余额。正常运行态已过 is_valid；缺键只为迁移前只读路径回落到新游戏默认。
static func satiety(state: Dictionary) -> int:
	return clampi(int(state.get(SATIETY_KEY, SkeletonSurvivalTick.SATIETY_INITIAL)), 0,
		SkeletonSurvivalTick.SATIETY_MAX)


## 本局是否已经进入无常终局。当前唯一终局条件是温饱触底；它是纯派生查询，
## 不存 `run_status`、不额外改变 StateHash。所有动作入口与展示都必须复用本查询。
static func is_run_terminal(state: Dictionary) -> bool:
	return satiety(state) <= 0


## 是否重伤（`hp / hp_max <= LOW_HP_BP/10000`，**整数比较，不做除法**）。只驱动世界屏提示文案。
static func is_wounded(state: Dictionary) -> bool:
	return player_hp(state) * 10000 <= player_hp_max(state) * LOW_HP_BP


## **玩家此刻能否行动（`hp >= MIN_ACTION_HP`，D-13）** —— 与 `is_wounded` 不同，这一条**不是**提示文案，
## 而是「消耗世界资源的动作」的前置：出行 / 搜刮 / 作恶 / 迎战。三处结算层（`move_to`、`scavenge`、
## `SkeletonMain._on_crime_requested` / `_enter_world_battle`）与三处 UI（世界屏的移动、搜刮、作恶、
## 强敌四组按钮的 `disabled`）**共用这一个判据**，不各写一遍（同 `can_scavenge`/`can_fight_boss`
## 「一个判据两处用」的既定分工）。
##
## **为什么这条非有不可**（D-13 要杀的病）：D-2 把 hp 落了盘，论证是「hp 成了整局的有限预算 —— 搜刮要
## 推进天数 → 推进天数要出行 → 出行会遭遇 → 遭遇扣血」。但战果落盘的下界是 **0**（`_outcome_deltas` 的
## `maxi(hp, 0)`），而 `move_to`/`can_scavenge`/`scavenge` 函数体内**一个 hp 判据都没有** → hp 一旦归 0
## 就再也扣不动，玩家进入**永久免费的生产态**：保持 0 血、不服药、来回刷两格，每 3 天净得 4 件物品而
## HP 收支恒为 0。**把遭遇率调到 100% 也治不了**，因为已经没有可扣的血了。
## 于是「有限预算」实际是「最多先付一次 hp_max，之后全免费」。
##
## **本条刻意是「答案无关」的**：「hp 归 0 之后该发生什么」（死亡重开 / 被擒送医 / 强制休养）仍是未定的
## 用户决策（见 STATUS），但**无论定成哪一个，「0 血还能自由行动」都是错的** —— 故先把行动挡住，
## 不等那个决策。挡住之后玩家不是没有出路：服药 / 换装 / 参悟 / 改练**照常可做**（它们零世界影响），
## 只是必须先把血弄回来才谈得上下一步。
##
## **查询宽松**：`player_hp` 对缺失/坏形状退回出生值，故 `{}`（还没有进行中的游戏）判 true —— 形状把关
## 在 `is_valid`，不在这里。
static func can_act(state: Dictionary) -> bool:
	return not is_run_terminal(state) and player_hp(state) >= MIN_ACTION_HP


## **此刻能不能「勉强起身」**（X6 占位语义的可用性判据；展示侧的按钮 `disabled` 与结算侧 `rally`
## 的第二道闸共用同一个判据，不各写一遍——同 `can_scavenge`/`can_fight_boss`/`can_act` 的既定分工）。
##
## 两个条件缺一不可：
##   · **已经倒下**（`not can_act`）——起身只在归零之后。站得起来的人「起身」= 把 hp 设成 1 = 白白掉血，
##     那不是出路而是一颗自伤按钮；更要紧的是**它会变成一条谁都能按的减益**，与占位语义无关。
##   · **上限还折得动**（折完不低于 `COLLAPSE_HP_MAX_FLOOR`）——折到底就没有这次搭救了，玩家落回
##     D-13 的力竭终局（有药可服 / 无药即死局）。**这条正是「重复归零不得有净收益」的上界形式**：
##     次数有限、且每一次都先付钱。
static func can_rally(state: Dictionary) -> bool:
	if is_run_terminal(state):
		return false
	if can_act(state):
		return false
	return player_hp_max(state) - COLLAPSE_HP_MAX_COST >= COLLAPSE_HP_MAX_FLOOR


## 按当前上限**还能起身几次**（含此刻这一次）。满血一局 = `(120 − 24) / 24` = **4 次**。
## 展示用（按钮文案把它摆给玩家看——「还能倒下几次」是这层占位语义唯一需要玩家心算的数），
## 也是差值钉里「重复归零有没有净收益」的可读投影。**整数除**（硬约束 #3：不用浮点）。
static func rallies_left(state: Dictionary) -> int:
	return rallies_for_cap(player_hp_max(state))


## `rallies_left` 的**纯上限形式**（Y4）：给一个气血上限，答「它还买得起几次起身」。
##
## **为什么把它从 `rallies_left` 里拆出来**：Y4 的不变量（见 `collapse_bruise`）说的是
## 「上限每变动一次，这个小整数恰好变动整数次」—— 要把那句话写成断言，就必须能对
## **一个还没落进 state 的上限**（「这一败之后的上限」）问同一个问题。抄第二份算术正是
## X3 的 `_heal_waste` 那条纪律禁止的事，故拆函数、两个读者共用同一行。
static func rallies_for_cap(hp_max: int) -> int:
	var room: int = hp_max - COLLAPSE_HP_MAX_FLOOR
	if room < COLLAPSE_HP_MAX_COST:
		return 0
	@warning_ignore("integer_division")
	var n: int = room / COLLAPSE_HP_MAX_COST
	return n


## 已经永久折损掉的气血上限总量（= 出生上限 − 当前上限，下界夹 0）。
## **玩家看得见的那个「亏」的读数**：世界屏气血行末尾的「旧伤 N」。纯派生、不入 state
## （state 里只有 `player.hp_max` 一个真值 —— 再存一个累计量就是第二份真相源，必然漂移）。
static func hp_max_scar(state: Dictionary) -> int:
	return maxi(int(PLAYER_SEED_STATS["hp"]) - player_hp_max(state), 0)


## **一场把玩家打倒的败仗要折掉多少永久气血上限**（Y3；`_outcome_deltas` ①b 的算术**唯一权威**）。
##
## `clampi(COLLAPSE_HP_MAX_COST - hp_lost, 0, hp_max - COLLAPSE_HP_MAX_FLOOR)` —— 一句话：
## **一场败仗的总代价不得低于一次起身的价钱**；血扣不够的那部分，落成旧伤。
##
## **为什么是 static 纯函数、且两个读者都必须来问它**（这条纪律就是 X3 的 `_heal_waste` 那一条）：
##   · **结算侧**（`_outcome_deltas` ①b）拿**实际的** `hp_lost` 问它 —— 那是真正要落盘的数；
##   · **展示侧**（世界屏气血行那句「再败必添旧伤 N」，经 `bruise_if_knocked_out_now`）拿
##     **此刻的当前气血**问它 —— 「现在被打倒的话会折多少」。
## 两个读者算的是同一条规则的两个入参，**规则本身只有这一份**。抄第二份的下场 X3 已经写过：
## 屏上的数与结算的数会静默分叉，而没有任何一层会表态。
##
## **`hp_lost` 为什么是入参而不是「当前 hp」**：`hp_lost` 是 combat 已经夹取过的量
## （`hp_start − maxi(hp, 0)`，不含 overkill），而 overkill **刻意不计入** ——
## 计入它代价就无界（一场黑风寨巡逻队能把上限打到底），「还能倒下几次」从小整数变成一条曲线，
## 正是 `COLLAPSE_HP_MAX_FLOOR` 那段注释判出局的形状。
##
## ---- **Y4（2026-07-30）：折损按「一次起身」这个面额收，不收零头。第六轮评审 §「顺手推出的 bug」** ----
##
## **Y3 原式**（保留存证）：`clampi(COLLAPSE_HP_MAX_COST − hp_lost, 0, room)`，`room = hp_max − FLOOR`。
## 它收的是**差额**（1~23 点），而它消费掉的东西是**整整一次起身**（24 点）——两个数在
## `room` 不是 24 的倍数的那一段上**不再互相整除**，于是三件事同时发生：
##   · **收的钱与卖的东西对不上**：`rallies_left` 是 `room / 24` 的**下取整**。上限 120、气血 20 的玩家
##     被打倒，Y3 收他 4 点，而 `120→116` 让 `rallies_left` 从 **4 掉到 3` —— **4 点买走了一整次起身**。
##     反过来，上限 48、气血 1 的玩家被打倒，Y3 收他 23 点，`48→25`，`rallies_left` 从 **1 掉到 0`：
##     **他付了 23 点却什么也没换到**（一次起身要 24 点），而剩下的那 1 点上限**永远买不到任何东西**。
##     这就是第六轮评审点名的「双重收费 / 选项价值削弱」，它**已经在收一次起身的钱了，只是收得不足额**。
##   · **屏上那个小整数会自己漂**：X6 的设计承诺是「你还能倒下几次」是玩家心算得出的小整数，
##     而它的算式是 `(hp_max − 24) / 24` —— 分母一旦离开刻度（`25`/`97`/`116`），这个心算就做不了了。
##   · **零头是纯损失**：`hp_max = 25` 与 `24` 在**每一个**判据上都相同（`can_rally` 均假、`rallies_left`
##     均 0、力竭文案同一档），那 1 点上限的唯一作用是把分母写成一个玩家读不懂的数。
##
## **Y4 的式子**：`hp_lost >= COST` → 0；否则收 **`mini(COST, room)`** ——
## **一场把你打倒的败仗，代价恰好是一次起身：血扣够 24 点就算付清，扣不够就用一次起身付。**
##
## **它满足 Y3 的规则原文，一个字都没撤**：`hp_lost + 折损 >= COLLAPSE_HP_MAX_COST` 仍然成立，
## 而且**比 Y3 更贵**（差额 1~23 → 整份 24）—— 「入场 1 点血 `hp_lost=1`、入场 120 点 `hp_lost=120`」
## 那条反向价目表照旧被这一条压住。**它不是把 Y3 撤掉，是把 Y3 收的那笔钱补足到它实际卖出去的东西。**
##
## **由此得到一条恒等式（本 lab 从此的不变量，`test_game_state` 有门钉着）**：
##   **`player.hp_max ≡ COLLAPSE_HP_MAX_FLOOR (mod COLLAPSE_HP_MAX_COST)`**
##   —— 出生值 `PLAYER_SEED_STATS.hp = FLOOR + 4 × COST = 120` 播下它，两条减路各自保持它
##   （`rally` 减一整份；本函数收一整份，或**恰好把上限推到下限**）。于是：
##   · 世界屏那个分母 `气血 h/m` 里的 **`m` 本身就是刻度**，`(m − 24) / 24` 是玩家一眼可读的小整数；
##   · 上限的每一次变动都恰好等于 **±整数次起身**，不存在「付了钱但次数没动」或「次数动了但没收够钱」。
##
## **两条被否掉的替代**（都试着让「屏上的 N」在败仗前后完全不动，都不成立）：
##   · **让折损给下一次起身当预付款**（起身改收「补齐到下一个刻度」= 1~24 点）：那样
##     「倒下 + 起身」一圈的永久代价恒为 24，与在满血上倒下**完全一样贵** —— Y2 那条农场循环
##     原样复活，`test_losing_at_the_lowest_actionable_hp_is_strictly_worse_than_losing_at_full_hp`
##     当场红（实算：两条路径的旧伤都变成 48）。**那是把 Y3 撤掉，不是修它。**
##   · **`rallies_left` 改上取整 + 起身收 `mini(COST, room)`**：零头不再浪费，但 `rally` 从此
##     有两个价钱、且「这一败会不会吃掉一次起身」取决于当前余数落在刻度的哪一侧 ——
##     **比现在更不可预测**（上限 120 时第一次谷底败仗不吃次数、第二次吃）。
##
## **诚实记账（这一条真的更贵，写在这里别让它藏起来）**：`hp_lost = 23` 的那种败仗，Y3 收 1 点、
## Y4 收 24 点。也就是说 **`hp_lost` 在 23/24 之间有一个 24 点的台阶**。它是**有意的**：
## 台阶的位置就是「一次起身的价钱」，屏上那句「再败必添旧伤」正是在 `hp < 24` 时开始挂 ——
## 玩家看得见这条线在哪，且线的两侧各只有一个结果（不折 / 折一次）。一条看得见的硬线，
## 好过一条 1~23 点连续滑动、却在暗处按整次起身扣货的斜坡。
static func collapse_bruise(hp_lost: int, hp_max: int) -> int:
	if hp_lost >= COLLAPSE_HP_MAX_COST:
		return 0
	return mini(COLLAPSE_HP_MAX_COST, maxi(hp_max - COLLAPSE_HP_MAX_FLOOR, 0))


## **此刻若被打倒，会折掉多少永久上限**（展示侧的读数；`collapse_bruise` 的预告形式）。
##
## **它是「预警」那一半**（STATUS 0-X6 第 2 条记的缺口，Y3 因为自己造了一笔新代价而必须一起补）：
## Y3 之前，一场败仗对上限的影响恒为 0，玩家不需要提前知道任何事；Y3 之后，
## **带着不足一次起身价钱的血出门**会在被打倒时留下旧伤 —— 而那是一笔他事前看不见的钱。
## X3 立的原则在这里逐字适用：**屏的职责是让玩家知道代价**（不是替他决定要不要出门）。
##
## **入参用「当前气血」当 `hp_lost` 的预测值**：被打倒 ⟺ 落盘 hp = 0 ⟺ 这一场恰好扣走当前这点血
## （overkill 不进 `hp_lost`，见 `collapse_bruise`）。故这个预告是**精确的**，不是估计。
## 返回 0 = 此刻被打倒不会留下旧伤（血够厚，或上限已在下限上）→ 屏那侧整句不挂。
static func bruise_if_knocked_out_now(state: Dictionary) -> int:
	return collapse_bruise(player_hp(state), player_hp_max(state))


## **此刻若被打倒，「尚可起身」那个小整数会少几次**（Y4；展示侧读数，纯派生、不入 state）。
##
## **为什么这一格非有不可**：第六轮评审抓到的那个角，病灶不是「玩家失去了最后一次起身」
## （在血不够一次起身价钱时被打倒，要为此付一次起身，这条规则本身是对的），而是
## **玩家没法从屏上推出它会发生** —— 屏上印着「再败必添旧伤 23」与（另一处、且只在倒下时才看得见的）
## 「尚可起身 1 次」，两个数各自都对，可是没有任何一处告诉他 23 点会把 1 变成 0。
## Y4 让折损按整份收之后这条推理**成立了**（分母恒在刻度上，24 点 = 恰好一次），
## 但「成立」与「读得出来」是两件事：X3 立的原则是**屏负责让玩家知道代价**，
## 而这里代价的单位是「次」不是「点」。故把它直接印出来，不要求玩家自己做除法。
##
## **恒为 0 或 1**：折损上界是 `COLLAPSE_HP_MAX_COST`，故上限至多跨过一个刻度。
## 返回 0 的两种情形：血够厚（不折）· 上限已在下限上或那点余量本来就买不到一次起身
## （**老档才可能有的非刻度上限**，见 `collapse_bruise` 的不变量段）——后者屏上照常挂
## 「再败必添旧伤 N」但不加那句「少一次起身」，因为那句话在那一档是**假的**。
static func rallies_lost_if_knocked_out_now(state: Dictionary) -> int:
	var bruise: int = bruise_if_knocked_out_now(state)
	if bruise <= 0:
		return 0
	var hp_max: int = player_hp_max(state)
	return maxi(rallies_for_cap(hp_max) - rallies_for_cap(hp_max - bruise), 0)


## **勉强起身**：付掉 `COLLAPSE_HP_MAX_COST` 点**永久**气血上限，换回 `MIN_ACTION_HP` 点当前气血
## （= 恰好能行动的那条线）。返回新 state；**不 mutate 入参**；**经 `Reducer`**（硬约束 #1）。
##
## **两条 delta 必须同一批**（同 `consume_deltas` 那条纪律，理由一模一样）：`Reducer.apply` 的原子性是
## **按批**的，拆成两批就多出两个「看着完全合法」的半成功状态 —— **上限扣了人没起来** 或
## **人起来了没付钱**（后者恰恰就是本棒的变异钉要抓的那个「重复归零有净收益」）。
##
## **两道闸都在**（信号绕得过 disabled，同 `set_loadout` 对未解锁 build、`consume_deltas` 对满血服药的
## 既定处理）：屏那侧按钮已 disabled，本函数是第二道 ——
##   · 还站得起来 → fail-loud 停在原状态（放行 = 一颗人人可按的自伤按钮）；
##   · 上限已折到底 → fail-loud 停在原状态（放行 = **无限次**的第二条命，占位语义当场退化成免费机制）。
##
## **存档形状零变更**：只写 `player.hp_max` 与 `player.stats.hp` 两个早就存在的字段
## （`is_valid` 对 hp_max 的要求是 int ≥1，而下限 24 远在其上）→ **无迁移、无 `save_version` bump**。
static func rally(state: Dictionary) -> Dictionary:
	if is_run_terminal(state):
		push_error("SkeletonGameState.rally: 温饱已经触底，本局已终止 —— 起身不得改变终局状态")
		return state.duplicate(true)
	if can_act(state):
		push_error("SkeletonGameState.rally: 玩家还站得起来（气血 %d/%d）—— 起身只在归零之后，停在原状态" % [
			player_hp(state), player_hp_max(state)])
		return state.duplicate(true)
	var hp_max: int = player_hp_max(state)
	var next_max: int = hp_max - COLLAPSE_HP_MAX_COST
	if next_max < COLLAPSE_HP_MAX_FLOOR:
		push_error("SkeletonGameState.rally: 气血上限已折损到底（%d，再折 %d 就低于下限 %d）—— 起不来了，停在原状态" % [
			hp_max, COLLAPSE_HP_MAX_COST, COLLAPSE_HP_MAX_FLOOR])
		return state.duplicate(true)
	var deltas: Array = [
		WorldDelta.from_dict({
			"target_path": WorldDelta.join_segments(["player", PLAYER_HP_MAX_KEY]), "op": "set",
			"value": next_max, "source_system": SOURCE, "reason": "collapse_scar"}),
		WorldDelta.from_dict({
			"target_path": "player.stats.hp", "op": "set",
			"value": MIN_ACTION_HP, "source_system": SOURCE, "reason": "collapse_rally"}),
	]
	for d in deltas:
		if d == null:
			push_error("SkeletonGameState.rally: WorldDelta 构造失败")
			return state.duplicate(true)
	var next: Variant = Reducer.apply(state, deltas)
	if next == null:
		push_error("SkeletonGameState.rally: Reducer 拒绝起身 delta（state 形状不对？）")
		return state.duplicate(true)
	return next


## 战果台账子树（缺失/形状不对 → 空台账，只读查询宽松）。
static func battle_record(state: Dictionary) -> Dictionary:
	var rec: Variant = state.get(RECORD_KEY, {})
	return rec if typeof(rec) == TYPE_DICTIONARY else {}


## 这一局**总共打过几场仗**（`battles_fought` 的只读查询；缺失/坏档 → 0，同 `battle_record` 的宽松口径）。
##
## **它是「回顾式战绩」那一格唯一说得出「你到底交没交过手」的那个数**（P2）：`record.defeated`
## 只记「打倒过谁」，`wins`/`losses` 只记整场胜负 —— 三者都答不了「这个玩家开局至今动没动过手」。
## 而世界屏那一格必须区分**两种零**：
##   · **一场没打过**（本值 == 0）→ 「未曾交手」，这是真话；
##   · **打过、但这一格的人一个没放倒**（本值 > 0 而 `defeated` 里那几个键都是 0）→ 「未逢一胜」。
## 把这两种零显示成同一句 = 屏把「你还没开始」和「你打不过」说成了同一件事。
##
## **为什么用 `battles_fought` 而不是 `wins + losses`**：后者**漏掉脱离与打满回合**
## （`_outcome_deltas` ② 明写 escape/timeout 不计入任一侧）—— 一个每次都逃出来的玩家会被说成「未曾交手」。
## 本值由 `advance_after_battle` 无条件 +1，是全 state 里**唯一**与「打了几场」严格同步的计数。
static func battles_fought(state: Dictionary) -> int:
	return int(state.get("battles_fought", 0))


## 当前连败场数（答「连败几场」）。
static func loss_streak(state: Dictionary) -> int:
	return int(battle_record(state).get("loss_streak", 0))


## 这个敌方 `character_id` 被打倒过几次（答「打赢过什么」——0 = 没打倒过）。
static func times_defeated(state: Dictionary, character_id: String) -> int:
	var defeated: Variant = battle_record(state).get("defeated", {})
	if typeof(defeated) != TYPE_DICTIONARY:
		return 0
	return int((defeated as Dictionary).get(character_id, 0))


## 下一场战斗用的种子。
static func next_seed(state: Dictionary) -> int:
	return int(state.get("next_seed", BASE_SEED))


## **本局的种子**（D-17a）。缺失（v4 及更早的老档，本键不进迁移链）→ `BASE_SEED` —— 老档因此与今天
## **逐位相同**的那条世界线续玩，而不是被判损坏、也不是被静默换到另一局去（见 `RUN_SEED_KEY`）。
## 唯一消费点是 `SkeletonMain._get_world_rng()`（世界流根种子）；战斗线那一半在 `new_game` 播种时就定了。
static func run_seed(state: Dictionary) -> int:
	return int(state.get(RUN_SEED_KEY, BASE_SEED))


# ---------- 世界 RNG 游标的存档编解码（codex 评审 finding #1：世界 RNG 游标持久化） ----------

## int 游标快照（RngService.snapshot_cursors 产出，{流名 → int64 游标}）→ 存盘用的 {流名 → 十进制字符串}。
## 字符串编码防 JSON float64 丢精度（gotcha #6 / S8）：int64 游标可 > 2^53 或负，raw 塞 JSON number 会损坏。
static func encode_rng_cursors(snapshot: Dictionary) -> Dictionary:
	var out: Dictionary = {}
	for name in snapshot:
		out[name] = str(int(snapshot[name]))
	return out


## 存盘 {流名 → 十进制字符串} → RngService.restore_cursors 吃的 {流名 → int64 游标}。encode 的逆。
## **输入前提**：值为合法十进制整数串——加载路径的 encoded 来自已过 is_valid（is_valid_int 校验，见其
## world_rng_cursors 段，codex cycle#2 起）的存档，或 new_game 的 {}；故 str().to_int() 此处无损。流名白名单
## 合法性仍由 restore_cursors 宽松把关（非白名单流名/非整数值 push_error 跳过）。**勿在未过 is_valid 的裸输入
## 上调本函数**：to_int() 对非数字串静默转 0（不 fail-loud），语义校验的职责在 is_valid 不在此。
static func decode_rng_cursors(encoded: Dictionary) -> Dictionary:
	var out: Dictionary = {}
	for name in encoded:
		out[name] = str(encoded[name]).to_int()
	return out


## The four admitted public-safe NPC schedules are derived only from canonical day.
## The other four density projections are intentionally not returned here: they keep their
## existing presentation-only visibility and do not silently become scheduled canonical actors.
static func qinghe_town_present_npc_ids(state: Dictionary) -> PackedStringArray:
	var present := PackedStringArray()
	var day_v: Variant = state.get("current_day", null)
	if typeof(day_v) != TYPE_INT or int(day_v) < 0:
		return present
	var town_v: Variant = state.get(QINGHE_TOWN_KEY, null)
	if town_v is Dictionary and town_v.get("schema_version") in [QINGHE_CIVIL_SCHEMA_VERSION, QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION, QINGHE_RESPONSE_SCHEMA_VERSION, QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION] \
			and CivilLifeRules.is_valid(town_v.get("life")):
		# Civil schedules own all four residents' canonical poses. The odd-day
		# Lu Qing projection remains exclusively in the historical child1 branch.
		present = QINGHE_SCHEDULED_NPCS.duplicate()
		if town_v["schema_version"] in [QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]:
			for id: String in QINGHE_SCHEDULED_NPCS:
				if not CivilLifeRules.resident_present(town_v["life"], id): present.erase(id)
		present.sort()
		return present
	present.append("npc.qinghe.a_he")
	present.append("npc.qinghe.lin_wan")
	present.append("npc.qinghe.shen_shuoshu")
	if int(day_v) % 2 == 1:
		present.append("npc.qinghe.lu_qing")
	present.sort()
	return present


## Zero-RNG planner for A He's bounded tea-food interaction. It returns exactly the
## pre-state facts needed by Main plus three ordered, precomputed set deltas. The screen
## contributes no amount, day, path, or price authority.
static func plan_a_he_tea(state: Dictionary) -> Variant:
	if not is_valid(state) or is_run_terminal(state) or String(state.get("player_tile", "")) != WORLD_START_TILE \
			or not resident_available_for_service(state, "npc.qinghe.a_he"):
		return null
	var current_day: int = int(state["current_day"])
	var town: Dictionary = state[QINGHE_TOWN_KEY]
	var last_day: int = int(town[A_HE_TEA_LAST_DAY_KEY])
	var commodities: Dictionary = state[COMMODITIES_KEY]
	if not commodities.has("grain") or typeof(commodities["grain"]) != TYPE_INT:
		return null
	var grain_before: int = int(commodities["grain"])
	var satiety_before: int = int(state[SATIETY_KEY])
	if grain_before < A_HE_TEA_GRAIN_COST or last_day >= current_day \
			or satiety_before >= SkeletonSurvivalTick.SATIETY_MAX:
		return null
	var grain_after: int = grain_before - A_HE_TEA_GRAIN_COST
	var satiety_after: int = mini(
		satiety_before + A_HE_TEA_SATIETY_GAIN, SkeletonSurvivalTick.SATIETY_MAX)
	var deltas: Array = [
		WorldDelta.from_dict({
			"target_path": WorldDelta.join_segments([COMMODITIES_KEY, "grain"]),
			"op": "set", "value": grain_after, "source_system": SOURCE,
			"reason": A_HE_TEA_REASON,
		}),
		WorldDelta.from_dict({
			"target_path": WorldDelta.join_segments([SATIETY_KEY]),
			"op": "set", "value": satiety_after, "source_system": SOURCE,
			"reason": A_HE_TEA_REASON,
		}),
		WorldDelta.from_dict({
			"target_path": WorldDelta.join_segments([QINGHE_TOWN_KEY, A_HE_TEA_LAST_DAY_KEY]),
			"op": "set", "value": current_day, "source_system": SOURCE,
			"reason": A_HE_TEA_REASON,
		}),
	]
	for delta in deltas:
		if delta == null:
			push_error("SkeletonGameState.plan_a_he_tea: WorldDelta 构造失败")
			return null
	return {
		"pre_state_hash": StateHash.of(state),
		"current_day": current_day,
		"grain_before": grain_before,
		"grain_after": grain_after,
		"satiety_before": satiety_before,
		"satiety_after": satiety_after,
		"last_day_before": last_day,
		"last_day_after": current_day,
		"deltas": deltas,
	}


## Zero-RNG planner for the one admitted 四海客栈 short-rest interaction. Location
## authority stays in the Town screen/Main boundary; this planner owns only canonical
## price/healing facts and emits the exact ordered two-delta reducer batch.
static func plan_qinghe_inn_rest(state: Dictionary) -> Variant:
	if not is_valid(state) or String(state.get("player_tile", "")) != WORLD_START_TILE \
			or is_run_terminal(state):
		return null
	var hp_before: int = player_hp(state)
	var hp_max: int = player_hp_max(state)
	var coin_before: int = int(state[COIN_KEY])
	if hp_before <= 0 or hp_before >= hp_max or coin_before < QINGHE_INN_REST_COIN_COST:
		return null
	var coin_after: int = coin_before - QINGHE_INN_REST_COIN_COST
	var hp_after: int = hp_before + mini(QINGHE_INN_REST_HP_GAIN, hp_max - hp_before)
	var deltas: Array = [
		WorldDelta.from_dict({
			"target_path": WorldDelta.join_segments([COIN_KEY]),
			"op": "set", "value": coin_after, "source_system": SOURCE,
			"reason": QINGHE_INN_REST_REASON,
		}),
		WorldDelta.from_dict({
			"target_path": WorldDelta.join_segments(["player", "stats", "hp"]),
			"op": "set", "value": hp_after, "source_system": SOURCE,
			"reason": QINGHE_INN_REST_REASON,
		}),
	]
	for delta in deltas:
		if delta == null:
			push_error("SkeletonGameState.plan_qinghe_inn_rest: WorldDelta 构造失败")
			return null
	return {
		"pre_state_hash": StateHash.of(state),
		"current_day": int(state["current_day"]),
		"coin_before": coin_before,
		"coin_after": coin_after,
		"hp_before": hp_before,
		"hp_after": hp_after,
		"hp_max": hp_max,
		"deltas": deltas,
	}


static func _is_valid_qinghe_town(value: Variant, current_day: int) -> bool:
	if typeof(value) != TYPE_DICTIONARY:
		return false
	var town: Dictionary = value
	var version_v: Variant = town.get("schema_version", null)
	if typeof(version_v) != TYPE_INT or int(version_v) not in [
			QINGHE_TOWN_SCHEMA_VERSION, QINGHE_CIVIL_SCHEMA_VERSION, QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION, QINGHE_RESPONSE_SCHEMA_VERSION, QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]:
		return false
	var keys: PackedStringArray = QINGHE_RESPONSE_KEYS if int(version_v) in [QINGHE_RESPONSE_SCHEMA_VERSION, QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION] else QINGHE_CIVIL_KEYS \
		if int(version_v) in [QINGHE_CIVIL_SCHEMA_VERSION, QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION] else QINGHE_TOWN_KEYS
	for key in town:
		if not keys.has(key):
			return false
	for key in keys:
		if not town.has(key):
			return false
	if int(version_v) in [QINGHE_CIVIL_SCHEMA_VERSION, QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION] \
			and (not CivilLifeRules.is_valid(town["life"]) or int(town["life"]["schema_version"]) != (1 if int(version_v) == QINGHE_CIVIL_SCHEMA_VERSION else 2)):
		return false
	if int(version_v) in [QINGHE_RESPONSE_SCHEMA_VERSION, QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION] and (not CivilLifeRules.is_valid(town["life"]) \
			or town["life"]["schema_version"] != (5 if int(version_v) == QINGHE_RESIDENT_SCHEMA_VERSION else 4 if int(version_v) == QINGHE_COMPANION_SCHEMA_VERSION else CivilLifeRules.RESPONSE_SCHEMA_VERSION) \
			or not CivilResponseJobs.is_valid(town["response_jobs"]) \
			or not CivilResponseJobs.pose_valid(town["player_local_pose"])):
		return false
	if int(version_v) == QINGHE_RESPONSE_SCHEMA_VERSION:
		for job: Dictionary in town["response_jobs"].values():
			if job["schema_version"] != 1: return false
	if int(version_v) in [QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]:
		for job: Dictionary in town["response_jobs"].values():
			if job["schema_version"] == 2 and job["last_sighting"].get("kind") == "civil_time":
				var sight: Dictionary = job["last_sighting"]
				if sight["day"] > current_day or (sight["day"] == current_day \
						and sight["minute"] > town["life"]["minute_of_day"]): return false
			if job["schema_version"] == 2 and job["phase"] == "contact_ready":
				if job["contact"]["day"] != current_day \
						or job["contact"]["minute"] != town["life"]["minute_of_day"] \
						or job["contact"]["player_pose"] != town["player_local_pose"]: return false
				for row: Dictionary in town["life"]["residents"]:
					if row["id"] == job["officer_id"] and job["contact"]["officer_address"] != {
						"site_id": row["site_id"], "floor_id": row["floor_id"], "cell": row["cell"]}: return false
	var last_day: Variant = town[A_HE_TEA_LAST_DAY_KEY]
	return typeof(last_day) == TYPE_INT and int(last_day) >= -1 and int(last_day) <= current_day


## Receipts authorize job creation; ongoing progress lives only in Town4.
## This never compares live phase/pose to the historical terminal observation.
static func _civil_response_job_receipts_valid(state: Dictionary) -> bool:
	var town: Dictionary = state[QINGHE_TOWN_KEY]
	if town["schema_version"] not in [QINGHE_RESPONSE_SCHEMA_VERSION, QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]: return true
	for job: Dictionary in town["response_jobs"].values():
		if state["wanted"]["crimes"].count(job["crime_id"]) != 1: return false
		var receipt: Variant = state[SETTLEMENT_RECEIPTS_KEY].get(job["battle_id"])
		if not _civil_receipt_mode(receipt, "response"): return false
		var payload: Dictionary = receipt["receipt_payload"]
		var dto: Dictionary = payload["response_settlement"]
		if not CivilResponseJobs.terminal_export_valid(dto) or dto["crime_id"] != job["crime_id"] \
				or dto["setup_hash"] != job["setup_hash"] \
				or dto["source_origin_world_revision_hash"] != job["source_origin_world_revision_hash"] \
				or dto["progress"]["report_ticks_required"] != job["report_ticks_required"] \
				or dto["progress"]["officer_self_defense"] != job["officer_self_defense"] \
				or dto["progress"]["officer_self_defense_tick"] != job["officer_self_defense_tick"] \
				or dto["progress"]["officer_capture_tick"] >= 0 \
				or dto["progress"]["phase"] in ["waiting_offense", "closed"]: return false
		for role: String in CivilResponseJobs.ROLE_KEYS:
			if dto["participant_map"][role] != job[role + "_id"]: return false
		if job["schema_version"] == 2 and job["last_sighting"].get("kind") == "battle_tick":
			var sight: Dictionary = job["last_sighting"]
			var observed: Variant = state[SETTLEMENT_RECEIPTS_KEY].get(sight["battle_id"])
			if not _civil_receipt_mode(observed, "pursuit"):
				return false
			var observation: Dictionary = observed["receipt_payload"]["response_settlement"]
			if observation["origin_job_id"] != job["job_id"] or observation["last_known_player"] != job["last_known_player"] \
					or observation["last_sighting_tick"] != sight["tick"]: return false
		if job["schema_version"] == 2 and not String(job["last_interception_battle_id"]).is_empty():
			var intercepted: Variant = state[SETTLEMENT_RECEIPTS_KEY].get(job["last_interception_battle_id"])
			if not _civil_receipt_mode(intercepted, "pursuit"):
				return false
			var returned: Dictionary = intercepted["receipt_payload"]["response_settlement"]
			if returned["origin_job_id"] != job["job_id"] or returned["actor_map"]["officer"] != job["officer_id"]:
				return false
			if job["resolution"] in ["captured", "officer_incapacitated"] and returned["disposition"] != job["resolution"]:
				return false
			if job["resolution"] not in ["captured", "officer_incapacitated"] and returned["disposition"] != "escaped":
				return false
	return true


## v6→v7 validates the complete pre-RT shape without publishing v8 fields early.
static func _is_valid_pre_v8_state(state: Variant) -> bool:
	if typeof(state) != TYPE_DICTIONARY:
		return false
	var probe: Dictionary = (state as Dictionary).duplicate(true)
	for key: String in [NEXT_ATTEMPT_SEQ_KEY, ACTIVE_BATTLE_KEY, SETTLEMENT_RECEIPTS_KEY]:
		if probe.has(key):
			return false
	probe["schema_version"] = SCHEMA_VERSION
	probe[NEXT_ATTEMPT_SEQ_KEY] = 1
	probe[ACTIVE_BATTLE_KEY] = {}
	probe[SETTLEMENT_RECEIPTS_KEY] = {}
	var player_value: Variant = probe.get("player", null)
	if typeof(player_value) != TYPE_DICTIONARY:
		return false
	var player: Dictionary = player_value
	var stats_value: Variant = player.get("stats", null)
	if typeof(stats_value) != TYPE_DICTIONARY:
		return false
	var inner_value: Variant = (stats_value as Dictionary).get("inner", null)
	if typeof(inner_value) != TYPE_INT or int(inner_value) < 0:
		return false
	if not player.has(PLAYER_CURRENT_QI_KEY):
		player[PLAYER_CURRENT_QI_KEY] = int(inner_value)
	return is_valid(probe)


## Validate a schema-3 v8 image without allowing the new resource field to
## erase evidence of a broken pending-world pin. This projection is only used
## for validation and the explicit v8→v9 migration; it never commits live state.
static func _is_valid_pre_v9_state(state: Variant) -> bool:
	if typeof(state) != TYPE_DICTIONARY:
		return false
	var projected: Variant = _project_pre_v9_with_current_qi(state)
	return typeof(projected) == TYPE_DICTIONARY and is_valid(projected)


static func _project_pre_v9_with_current_qi(state: Dictionary) -> Variant:
	if typeof(state.get("schema_version", null)) != TYPE_INT \
			or int(state["schema_version"]) != PRE_CURRENT_QI_SCHEMA_VERSION:
		return null
	var player_value: Variant = state.get("player", null)
	if typeof(player_value) != TYPE_DICTIONARY:
		return null
	var stats_value: Variant = (player_value as Dictionary).get("stats", null)
	if typeof(stats_value) != TYPE_DICTIONARY:
		return null
	var inner_value: Variant = (stats_value as Dictionary).get("inner", null)
	if typeof(inner_value) != TYPE_INT or int(inner_value) < 0:
		return null
	var active_value: Variant = state.get(ACTIVE_BATTLE_KEY, null)
	if typeof(active_value) != TYPE_DICTIONARY:
		return null
	var old_active: Dictionary = active_value
	if not old_active.is_empty():
		var old_revision := rt_battle_world_revision_hash(state)
		if old_revision.is_empty() \
				or typeof(old_active.get("world_revision_hash", null)) != TYPE_STRING \
				or String(old_active["world_revision_hash"]) != old_revision:
			return null
	var projected: Dictionary = state.duplicate(true)
	var player: Dictionary = projected["player"]
	if not player.has(PLAYER_CURRENT_QI_KEY):
		player[PLAYER_CURRENT_QI_KEY] = int(inner_value)
	projected["schema_version"] = SCHEMA_VERSION
	if not old_active.is_empty():
		(projected[ACTIVE_BATTLE_KEY] as Dictionary)["world_revision_hash"] = \
			rt_battle_world_revision_hash(projected)
	return projected


## Stable hash of world-owned facts, excluding only the B02 ledger fields that can change while
## the world is frozen (attempt allocation, checkpoints and receipts).
static func rt_battle_world_revision_hash(state: Dictionary) -> String:
	var revision: Dictionary = state.duplicate(true)
	revision.erase(NEXT_ATTEMPT_SEQ_KEY)
	revision.erase(ACTIVE_BATTLE_KEY)
	revision.erase(SETTLEMENT_RECEIPTS_KEY)
	return StateHash.of(revision)


static func rt_sparring_frozen_cost_policy() -> Dictionary:
	return {
		"policy_id": RT_SPARRING_POLICY_ID,
		"preserve_hp_loss": true,
		"preserve_qi_loss": true,
		"existing_injury_policy": "existing_disclosed_only",
		"new_loot": false,
		"assault": false,
		"world_death": false,
		"surrender_ends_attempt": true,
	}


static func rt_ordinary_frozen_cost_policy() -> Dictionary:
	return {"policy_id": RT_ORDINARY_POLICY_ID, "policy_version": 1,
		"terminal_hp": "exact_no_hp_heal_v1", "terminal_qi": "exact_within_cap",
		"record": "ordinary_v1", "existing_injury_policy": "collapse_bruise_v1",
		"new_loot": "mapped_win_only", "advance_world_day": false,
		"assault": false, "world_death": false, "surrender_ends_attempt": false}


## Structural validation only. RewardPolicy independently resolves and pins
## actual table/item definitions at admission, recovery and settlement.
static func is_valid_rt_reward_snapshot(value: Variant) -> bool:
	if typeof(value) != TYPE_DICTIONARY or not _has_rt_keys(value, RT_REWARD_SNAPSHOT_KEYS):
		return false
	var snapshot: Dictionary = value
	if typeof(snapshot["schema_version"]) != TYPE_INT or int(snapshot["schema_version"]) != 1 \
			or typeof(snapshot["table_id"]) != TYPE_STRING \
			or typeof(snapshot["table_hash"]) != TYPE_STRING \
			or typeof(snapshot["item_definition_hashes"]) != TYPE_DICTIONARY:
		return false
	if String(snapshot["table_id"]).is_empty():
		return String(snapshot["table_hash"]).is_empty() \
			and (snapshot["item_definition_hashes"] as Dictionary).is_empty()
	if not _is_sha256_hex(snapshot["table_hash"]):
		return false
	for iid: Variant in snapshot["item_definition_hashes"]:
		if typeof(iid) != TYPE_STRING or String(iid).is_empty() \
				or not _is_sha256_hex(snapshot["item_definition_hashes"][iid]):
			return false
	return true


static func _rt_exact_typed_dictionary(value: Variant, expected: Dictionary) -> bool:
	if typeof(value) != TYPE_DICTIONARY or (value as Dictionary).size() != expected.size():
		return false
	for key: String in expected:
		if not value.has(key) or typeof(value[key]) != typeof(expected[key]) or value[key] != expected[key]:
			return false
	return true


## Structural source tuples only. Independent source/reward authorization stays
## in the game-layer registry, avoiding recursion through GameState validation.
## Keep the original tuple for historical active4 and receipt2 saves.
static func rt_ordinary_source_identity(source_id: String) -> Dictionary:
	if source_id == RT_ORDINARY_SOURCE_ADMISSION_ID:
		return {"source_admission_id": source_id, "mapping_version": 1, "ruleset_version": 1,
			"content_directory": "res://labs/combat_rt_lab/data/rt_d01_mass_grave_source_v1",
			"ruleset_id": "rt.ruleset.d01_mass_grave_source_v1",
			"scenario_ids": ["rt.scenario.d01_mass_grave_source_baseline_v1",
				"rt.scenario.d01_mass_grave_source_sword_v1"]}
	if source_id == RT_ORDINARY_SOURCE_ADMISSION_V2_ID:
		return {"source_admission_id": source_id, "mapping_version": 2, "ruleset_version": 1,
			"content_directory": "res://labs/combat_rt_lab/data/rt_d01_mass_grave_source_v2",
			"ruleset_id": "rt.ruleset.d01_mass_grave_source_v2",
			"scenario_ids": ["rt.scenario.d01_mass_grave_source_baseline_v2",
				"rt.scenario.d01_mass_grave_source_sword_v2"]}
	if source_id == RT_ORDINARY_SOURCE_ADMISSION_V3_ID:
		return {"source_admission_id": source_id, "mapping_version": 3, "ruleset_version": 1,
			"content_directory": "res://labs/combat_rt_lab/data/rt_d01_mass_grave_source_v3",
			"ruleset_id": "rt.ruleset.d01_mass_grave_source_v3",
			"scenario_ids": ["rt.scenario.d01_mass_grave_source_v3"]}
	return {}


static func _is_valid_ordinary_active_battle(battle: Dictionary, next_attempt_seq: int,
		state: Dictionary) -> bool:
	if not _has_rt_keys(battle, RT_ORDINARY_ACTIVE_BATTLE_KEYS):
		return false
	for key: String in ["schema_version", "attempt_seq", "seed", "mapping_version", "ruleset_version", "checkpoint_seq"]:
		if typeof(battle[key]) != TYPE_INT:
			return false
	if int(battle["schema_version"]) != RT_ORDINARY_ACTIVE_BATTLE_SCHEMA_VERSION \
			or int(battle["attempt_seq"]) < 1 or int(battle["attempt_seq"]) >= INT64_MAX \
			or int(battle["attempt_seq"]) + 1 != next_attempt_seq \
			or int(battle["seed"]) < 0 or int(battle["seed"]) > 2147483647 \
			or int(battle["checkpoint_seq"]) < 0:
		return false
	if typeof(battle["source_admission_id"]) != TYPE_STRING:
		return false
	var source_identity := rt_ordinary_source_identity(String(battle["source_admission_id"]))
	if source_identity.is_empty() \
			or int(battle["mapping_version"]) != int(source_identity["mapping_version"]) \
			or int(battle["ruleset_version"]) != int(source_identity["ruleset_version"]):
		return false
	var identities: Dictionary = {"context_kind": RT_ORDINARY_CONTEXT_KIND,
		"trigger_id": RT_ORDINARY_TRIGGER_ID, "encounter_id": RT_ORDINARY_ENCOUNTER_ID,
		"source_admission_id": source_identity["source_admission_id"], "player_actor_id": "player",
		"content_directory": source_identity["content_directory"],
		"ruleset_id": source_identity["ruleset_id"]}
	for key: String in identities:
		if typeof(battle[key]) != TYPE_STRING or String(battle[key]) != identities[key]:
			return false
	if typeof(battle["battle_id"]) != TYPE_STRING or String(battle["battle_id"]).is_empty() \
			or String(battle["battle_id"]) != "rt.battle.d01_mass_grave_%06d" % int(battle["attempt_seq"]) \
			or typeof(battle["scenario_id"]) != TYPE_STRING \
			or String(battle["scenario_id"]) not in source_identity["scenario_ids"]:
		return false
	if not _rt_exact_typed_dictionary(battle["participant_map"], {"player": "player",
			"robber_a": "npc.qinghe.grave_robber_a", "robber_b": "npc.qinghe.grave_robber_b"}) \
			or not _rt_exact_typed_dictionary(battle["return_context"],
				{"screen_id": "world", "tile_id": "tile.qinghe.mass_grave"}) \
			or not _rt_exact_typed_dictionary(battle["frozen_cost_policy"], rt_ordinary_frozen_cost_policy()):
		return false
	for key: String in ["world_revision_hash", "setup_hash", "content_hash"]:
		if not _is_sha256_hex(battle[key]):
			return false
	if String(battle["world_revision_hash"]) != rt_battle_world_revision_hash(state) \
			or typeof(battle["setup_snapshot"]) != TYPE_DICTIONARY \
			or StateHash.of(battle["setup_snapshot"]) != String(battle["setup_hash"]) \
			or typeof(battle["checkpoint_payload"]) != TYPE_STRING \
			or not String(battle["checkpoint_payload"]).begins_with("rtcp1:") \
			or String(battle["checkpoint_payload"]).length() <= 6 \
			or not is_valid_rt_reward_snapshot(battle["reward_snapshot"]) \
			or String(battle["reward_snapshot"]["table_id"]) != battle_spoils_table_id(RT_ORDINARY_TRIGGER_ID):
		return false
	if String(battle["source_admission_id"]) == RT_ORDINARY_SOURCE_ADMISSION_V3_ID \
			and not _is_valid_ordinary_rich_setup(battle, state):
		return false
	return true


static func _is_sha256_hex(value: Variant) -> bool:
	if typeof(value) != TYPE_STRING or (value as String).length() != 64:
		return false
	for index: int in range(64):
		var code: int = (value as String).unicode_at(index)
		if not ((code >= 48 and code <= 57) or (code >= 97 and code <= 102)):
			return false
	return true


## Structural closed source3 branch only. Registry independently rebuilds every
## definition/geometry/effect; GameState never imports the game-layer producer.
static func _is_valid_ordinary_rich_setup(battle: Dictionary, state: Dictionary) -> bool:
	if not RichInventory.is_valid(state.get(INVENTORY_KEY)) or not MartialRules.is_valid(state.get(MARTIAL_BUILD_KEY)) \
			or not state.get("player") is Dictionary or typeof(state["player"].get("loadout_id")) != TYPE_STRING:
		return false
	var setup: Dictionary = battle["setup_snapshot"]
	if not _has_rt_keys(setup, ["schema_version", "mapping_version", "player_loadout_id",
			"source_template_hash", "source_carrier_hash", "source_definitions_hash", "enemy_profiles_hash",
			"geometry_projection", "source_participant_map", "build_snapshot", "resolved_skills", "player_deck",
			"scenario", "materialized_content_hash"]) \
			or typeof(setup["schema_version"]) != TYPE_INT or setup["schema_version"] != 2 \
			or typeof(setup["mapping_version"]) != TYPE_INT or setup["mapping_version"] != 3 \
			or typeof(setup["player_loadout_id"]) != TYPE_STRING \
			or setup["player_loadout_id"] != state["player"]["loadout_id"]:
		return false
	for key: String in ["source_template_hash", "source_carrier_hash", "source_definitions_hash",
			"enemy_profiles_hash", "materialized_content_hash"]:
		if not _is_sha256_hex(setup[key]): return false
	if setup["materialized_content_hash"] != battle["content_hash"] \
			or not _rt_exact_typed_dictionary(setup["source_participant_map"], battle["participant_map"]):
		return false
	for key: String in ["geometry_projection", "build_snapshot", "resolved_skills", "player_deck", "scenario"]:
		if not setup[key] is Dictionary or setup[key].is_empty(): return false
	var build: Dictionary = setup["build_snapshot"]
	if not _has_rt_keys(build, ["selection", "inventory_hash", "martial_hash", "projection_hash", "source_pins"]):
		return false
	for key: String in ["inventory_hash", "martial_hash", "projection_hash"]:
		if not _is_sha256_hex(build[key]): return false
	if build["inventory_hash"] != StateHash.of(state[INVENTORY_KEY]) \
			or build["martial_hash"] != StateHash.of(state[MARTIAL_BUILD_KEY]) \
			or not build["selection"] is Dictionary \
			or StateHash.of(build["selection"]) != StateHash.of(MartialRules.selection(
				state[MARTIAL_BUILD_KEY], state[INVENTORY_KEY]["equipped"])):
		return false
	var pins: Variant = build["source_pins"]
	if not pins is Dictionary or not _has_rt_keys(pins, ["mapping_version", "base_content_hash",
			"source_definitions_hash", "gear_catalog_hash", "martial_catalog_hash"]) \
			or typeof(pins["mapping_version"]) != TYPE_INT or pins["mapping_version"] != 3:
		return false
	for key: String in ["base_content_hash", "source_definitions_hash", "gear_catalog_hash", "martial_catalog_hash"]:
		if not _is_sha256_hex(pins[key]): return false
	return setup["scenario"].get("id", "") == battle["scenario_id"] \
		and setup["scenario"].get("ruleset_id", "") == battle["ruleset_id"]


## Durable receipt proof has no file or RNG dependency. Actual catalog/source
## authorization and instance allocation happened in the owning reducer plan.
## Old D01 recipes contain schema1 items, hence no fixed-affix reward choice.
static func _is_valid_ordinary_inventory_grant(value: Variant, report: Dictionary,
		reward: Dictionary, battle_id: String, trigger_id: String = RT_ORDINARY_TRIGGER_ID) -> bool:
	if not value is Dictionary or not _has_rt_keys(value, ["schema_version", "pre_inventory_hash",
			"post_inventory_hash", "next_instance_seq_before", "next_instance_seq_after", "assigned_instance_ids",
			"assigned_instances", "stack_deltas", "item_definition_hashes", "origin", "loot_report_hash"]):
		return false
	var proof: Dictionary = value
	if typeof(proof["schema_version"]) != TYPE_INT or proof["schema_version"] != 1:
		return false
	for key: String in ["pre_inventory_hash", "post_inventory_hash", "loot_report_hash"]:
		if not _is_sha256_hex(proof[key]): return false
	if proof["loot_report_hash"] != StateHash.of(report) \
			or not proof["item_definition_hashes"] is Dictionary \
			or StateHash.of(proof["item_definition_hashes"]) != StateHash.of(reward["item_definition_hashes"]) \
			or not _rt_exact_typed_dictionary(proof["origin"], {"kind": "rt_reward",
				"source_id": trigger_id, "transaction_id": "rt.reward:" + battle_id}):
		return false
	for key: String in ["next_instance_seq_before", "next_instance_seq_after"]:
		if typeof(proof[key]) != TYPE_INT or proof[key] < 1: return false
	if proof["next_instance_seq_after"] < proof["next_instance_seq_before"] \
			or not proof["assigned_instance_ids"] is Array or proof["assigned_instance_ids"].size() > RichInventory.MAX_INSTANCES \
			or not proof["assigned_instances"] is Dictionary or not proof["stack_deltas"] is Dictionary \
			or proof["next_instance_seq_after"] - proof["next_instance_seq_before"] != proof["assigned_instance_ids"].size() \
			or proof["assigned_instances"].size() != proof["assigned_instance_ids"].size() \
			or report["items"].size() > RichInventory.MAX_INSTANCES:
		return false
	var actual_counts: Dictionary = {}
	var expected_counts: Dictionary = {}
	for item_id: String in report["items"]:
		expected_counts[item_id] = int(expected_counts.get(item_id, 0)) + 1
	for index: int in proof["assigned_instance_ids"].size():
		var instance_id: Variant = proof["assigned_instance_ids"][index]
		if typeof(instance_id) != TYPE_STRING \
				or instance_id != RichInventory.instance_id(proof["next_instance_seq_before"] + index) \
				or not proof["assigned_instances"].has(instance_id):
			return false
		var record: Variant = proof["assigned_instances"][instance_id]
		if not record is Dictionary or not _has_rt_keys(record, ["definition_id", "definition_hash", "resolved_affixes", "origin"]) \
				or typeof(record["definition_id"]) != TYPE_STRING \
				or not reward["item_definition_hashes"].has(record["definition_id"]) \
				or record["definition_hash"] != reward["item_definition_hashes"][record["definition_id"]] \
				or record["resolved_affixes"] != []:
			return false
		var origin: Dictionary = proof["origin"].duplicate(true)
		origin["ordinal"] = index
		if not _rt_exact_typed_dictionary(record["origin"], origin): return false
		actual_counts[record["definition_id"]] = int(actual_counts.get(record["definition_id"], 0)) + 1
	for item_id: Variant in proof["stack_deltas"]:
		var quantity: Variant = proof["stack_deltas"][item_id]
		if typeof(item_id) != TYPE_STRING or not expected_counts.has(item_id) \
				or typeof(quantity) != TYPE_INT or quantity < 1 or quantity > RichInventory.MAX_INSTANCES:
			return false
		actual_counts[item_id] = int(actual_counts.get(item_id, 0)) + quantity
	if StateHash.of(actual_counts) != StateHash.of(expected_counts): return false
	return not report["items"].is_empty() or (proof["pre_inventory_hash"] == proof["post_inventory_hash"] \
		and proof["next_instance_seq_before"] == proof["next_instance_seq_after"])


static func _has_rt_keys(value: Dictionary, expected: Array[String]) -> bool:
	var sorted_keys: Array[String] = expected.duplicate()
	sorted_keys.sort()
	return _has_exact_string_keys(value, sorted_keys)


static func _is_valid_active_rt_battle(value: Variant, next_attempt_seq: int,
		state: Dictionary) -> bool:
	if typeof(value) != TYPE_DICTIONARY:
		return false
	var battle: Dictionary = value
	if battle.is_empty():
		return true
	if typeof(battle.get("schema_version")) == TYPE_INT and battle["schema_version"] == BambooProtocol.ACTIVE_SCHEMA_VERSION:
		return _is_valid_bamboo_active(battle, next_attempt_seq, state)
	if typeof(battle.get("schema_version")) == TYPE_INT and battle["schema_version"] == CompanionProtocol.ACTIVE_SCHEMA_VERSION:
		return _is_valid_companion_active(battle, next_attempt_seq, state)
	if typeof(battle.get("schema_version")) == TYPE_INT and battle["schema_version"] == LedgerProtocol.ACTIVE_SCHEMA_VERSION:
		return _is_valid_escort_ledger_active(battle, next_attempt_seq, state)
	if typeof(battle.get("schema_version", null)) == TYPE_INT and battle["schema_version"] in [LocalCivilianProtocol.ACTIVE_SCHEMA_VERSION, LocalProfessionProtocol.ACTIVE_SCHEMA_VERSION, CivilResponseProtocol.ACTIVE_SCHEMA_VERSION, CivilPursuitProtocol.ACTIVE_SCHEMA_VERSION, PersistentCivilianProtocol.ACTIVE_SCHEMA_VERSION, InjuryCivilianProtocol.ACTIVE_SCHEMA_VERSION]:
		return _is_valid_local_civilian_active_battle(battle, next_attempt_seq, state)
	if typeof(battle.get("schema_version", null)) == TYPE_INT \
			and int(battle["schema_version"]) == RT_CIVILIAN_ACTIVE_BATTLE_SCHEMA_VERSION:
		return _is_valid_civilian_active_battle(battle, next_attempt_seq, state)
	if typeof(battle.get("schema_version", null)) == TYPE_INT \
			and int(battle["schema_version"]) == RT_ORDINARY_ACTIVE_BATTLE_SCHEMA_VERSION:
		return _is_valid_ordinary_active_battle(battle, next_attempt_seq, state)
	if not _has_rt_keys(battle, RT_ACTIVE_BATTLE_KEYS):
		return false
	for key: String in ["schema_version", "attempt_seq", "seed", "mapping_version", "ruleset_version", "checkpoint_seq"]:
		if typeof(battle[key]) != TYPE_INT:
			return false
	if int(battle["schema_version"]) not in [RT_LEGACY_ACTIVE_BATTLE_SCHEMA_VERSION,
			RT_ACTIVE_BATTLE_SCHEMA_VERSION] \
			or int(battle["attempt_seq"]) < 1 \
			or int(battle["seed"]) < 0 \
			or int(battle["attempt_seq"]) + 1 != next_attempt_seq \
			or int(battle["mapping_version"]) < 1 \
			or int(battle["ruleset_version"]) < 1 \
			or int(battle["checkpoint_seq"]) < 0:
		return false
	if typeof(battle["battle_id"]) != TYPE_STRING or (battle["battle_id"] as String).is_empty() \
			or typeof(battle["context_kind"]) != TYPE_STRING \
			or String(battle["context_kind"]) != RT_SPARRING_CONTEXT_KIND \
			or typeof(battle["encounter_id"]) != TYPE_STRING \
			or String(battle["encounter_id"]) != RT_SPARRING_ENCOUNTER_ID \
			or typeof(battle["player_actor_id"]) != TYPE_STRING \
			or String(battle["player_actor_id"]) != "world_player" \
			or typeof(battle["ruleset_id"]) != TYPE_STRING \
			or (battle["ruleset_id"] as String).is_empty() \
			or typeof(battle["content_directory"]) != TYPE_STRING \
			or not (battle["content_directory"] as String).begins_with("res://labs/combat_rt_lab/data/") \
			or (battle["content_directory"] as String).contains("/fixtures/") \
			or (battle["content_directory"] as String).contains("/experiments/") \
			or typeof(battle["scenario_id"]) != TYPE_STRING \
			or (battle["scenario_id"] as String).is_empty():
		return false
	var participants: Variant = battle["participant_map"]
	if typeof(participants) != TYPE_DICTIONARY or (participants as Dictionary).size() != 2:
		return false
	var participant_map: Dictionary = participants
	if typeof(participant_map.get("world_player", null)) != TYPE_STRING \
			or String(participant_map["world_player"]) != "player" \
			or typeof(participant_map.get("world_rival", null)) != TYPE_STRING \
			or String(participant_map["world_rival"]) != "npc.qinghe.rival":
		return false
	if not _is_sha256_hex(battle["world_revision_hash"]) \
			or String(battle["world_revision_hash"]) != rt_battle_world_revision_hash(state) \
			or not _is_sha256_hex(battle["setup_hash"]) \
			or not _is_sha256_hex(battle["content_hash"]):
		return false
	if typeof(battle["setup_snapshot"]) != TYPE_DICTIONARY \
			or StateHash.of(battle["setup_snapshot"]) != String(battle["setup_hash"]):
		return false
	if typeof(battle["checkpoint_payload"]) != TYPE_STRING \
			or not (battle["checkpoint_payload"] as String).begins_with("rtcp1:") \
			or (battle["checkpoint_payload"] as String).length() <= 6:
		return false
	var return_context: Variant = battle["return_context"]
	if typeof(return_context) != TYPE_DICTIONARY \
			or not _has_rt_keys(return_context, RT_RETURN_CONTEXT_KEYS) \
			or typeof((return_context as Dictionary)["screen_id"]) != TYPE_STRING \
			or (return_context["screen_id"] as String).is_empty() \
			or typeof(return_context["tile_id"]) != TYPE_STRING \
			or (return_context["tile_id"] as String).is_empty():
		return false
	var cost_policy: Variant = battle["frozen_cost_policy"]
	if typeof(cost_policy) != TYPE_DICTIONARY or not _has_rt_keys(cost_policy, RT_FROZEN_COST_POLICY_KEYS):
		return false
	var policy: Dictionary = cost_policy
	if typeof(policy["policy_id"]) != TYPE_STRING or String(policy["policy_id"]) != RT_SPARRING_POLICY_ID \
			or typeof(policy["preserve_hp_loss"]) != TYPE_BOOL or not bool(policy["preserve_hp_loss"]) \
			or typeof(policy["preserve_qi_loss"]) != TYPE_BOOL or not bool(policy["preserve_qi_loss"]) \
			or typeof(policy["existing_injury_policy"]) != TYPE_STRING \
			or String(policy["existing_injury_policy"]) != "existing_disclosed_only" \
			or typeof(policy["new_loot"]) != TYPE_BOOL or bool(policy["new_loot"]) \
			or typeof(policy["assault"]) != TYPE_BOOL or bool(policy["assault"]) \
			or typeof(policy["world_death"]) != TYPE_BOOL or bool(policy["world_death"]) \
			or typeof(policy["surrender_ends_attempt"]) != TYPE_BOOL \
			or not bool(policy["surrender_ends_attempt"]):
		return false
	return true


static func _is_valid_rt_settlement_receipts(value: Variant, next_attempt_seq: int) -> bool:
	if typeof(value) != TYPE_DICTIONARY:
		return false
	var receipts: Dictionary = value
	for battle_id: Variant in receipts:
		if typeof(battle_id) != TYPE_STRING or (battle_id as String).is_empty() \
				or typeof(receipts[battle_id]) != TYPE_DICTIONARY:
			return false
		var receipt: Dictionary = receipts[battle_id]
		if typeof(receipt.get("schema_version")) == TYPE_INT and receipt["schema_version"] == BambooProtocol.RECEIPT_SCHEMA_VERSION:
			if not _is_valid_bamboo_receipt(receipt, String(battle_id), next_attempt_seq): return false
			continue
		if typeof(receipt.get("schema_version")) == TYPE_INT and receipt["schema_version"] == CompanionProtocol.RECEIPT_SCHEMA_VERSION:
			if not CompanionProtocol.receipt_diagnostic(receipt, String(battle_id), next_attempt_seq).is_empty() or not companion_receipt_costs_valid(receipt): return false
			continue
		if typeof(receipt.get("schema_version")) == TYPE_INT and receipt["schema_version"] == LedgerProtocol.RECEIPT_SCHEMA_VERSION:
			if not _is_valid_escort_ledger_receipt(receipt, String(battle_id), next_attempt_seq): return false
			continue
		if not _has_rt_keys(receipt, RT_SETTLEMENT_RECEIPT_KEYS):
			return false
		if typeof(receipt.get("schema_version", null)) == TYPE_INT and receipt["schema_version"] in [LocalCivilianProtocol.RECEIPT_SCHEMA_VERSION, LocalProfessionProtocol.RECEIPT_SCHEMA_VERSION, CivilResponseProtocol.RECEIPT_SCHEMA_VERSION, CivilPursuitProtocol.RECEIPT_SCHEMA_VERSION, PersistentCivilianProtocol.RECEIPT_SCHEMA_VERSION, InjuryCivilianProtocol.RECEIPT_SCHEMA_VERSION]:
			if not _is_valid_local_civilian_receipt(receipt, String(battle_id), next_attempt_seq):
				return false
			continue
		if typeof(receipt.get("schema_version", null)) == TYPE_INT \
				and int(receipt["schema_version"]) == RT_CIVILIAN_SETTLEMENT_RECEIPT_SCHEMA_VERSION:
			if not _is_valid_civilian_receipt(receipt, String(battle_id), next_attempt_seq):
				return false
			continue
		if typeof(receipt.get("schema_version", null)) == TYPE_INT \
				and int(receipt["schema_version"]) in [RT_ORDINARY_SETTLEMENT_RECEIPT_SCHEMA_VERSION,
					RT_ORDINARY_RICH_SETTLEMENT_RECEIPT_SCHEMA_VERSION]:
			if not _is_valid_ordinary_receipt(receipt, String(battle_id), next_attempt_seq):
				return false
			continue
		if typeof(receipt["schema_version"]) != TYPE_INT \
				or int(receipt["schema_version"]) != RT_SETTLEMENT_RECEIPT_SCHEMA_VERSION \
				or typeof(receipt["attempt_seq"]) != TYPE_INT \
				or int(receipt["attempt_seq"]) < 1 or int(receipt["attempt_seq"]) >= next_attempt_seq \
				or typeof(receipt["battle_id"]) != TYPE_STRING \
				or String(receipt["battle_id"]) != String(battle_id) \
				or not _is_sha256_hex(receipt["outcome_hash"]) \
				or typeof(receipt["settlement_policy_version"]) != TYPE_STRING \
				or String(receipt["settlement_policy_version"]) != RT_SPARRING_POLICY_ID \
				or typeof(receipt["receipt_payload"]) != TYPE_DICTIONARY \
				or StateHash.of(receipt["receipt_payload"]).is_empty():
			return false
	return true


## Shape plus world ownership only. Replay, source definitions and crime arithmetic
## are independently authorized by the game-layer civilian transaction.
static func _is_valid_civilian_active_battle(active: Dictionary, next_attempt_seq: int,
		state: Dictionary) -> bool:
	if not CivilianProtocol.active_diagnostic(active, next_attempt_seq,
			rt_battle_world_revision_hash(state)).is_empty():
		return false
	var origin_v: Variant = _civilian_origin_projection(state, active)
	if not origin_v is Dictionary or not is_valid(origin_v):
		return false
	var first: Dictionary = active["first_assault_commit"]
	if not first.is_empty():
		var event: Dictionary = first["crime_event"]
		var baseline: Dictionary = active["origin_law_baseline"]
		if event["tile_id"] != baseline["tile_id"] or event["day"] != state["current_day"] \
				or baseline["wanted_before"]["crimes"].has(event["instance_id"]) \
				or not state.get("wanted") is Dictionary or not state["wanted"].get("crimes") is Array \
				or state["wanted"]["crimes"].count(event["instance_id"]) != 1:
			return false
	return true


static func _is_valid_local_civilian_active_battle(active: Dictionary, next_attempt_seq: int,
		state: Dictionary) -> bool:
	var protocol: GDScript = InjuryCivilianProtocol if active.get("schema_version") == InjuryCivilianProtocol.ACTIVE_SCHEMA_VERSION else PersistentCivilianProtocol if active.get("schema_version") == PersistentCivilianProtocol.ACTIVE_SCHEMA_VERSION else CivilPursuitProtocol if active.get("schema_version") == CivilPursuitProtocol.ACTIVE_SCHEMA_VERSION else CivilResponseProtocol if active.get("schema_version") == CivilResponseProtocol.ACTIVE_SCHEMA_VERSION else LocalProfessionProtocol if active.get("schema_version") == LocalProfessionProtocol.ACTIVE_SCHEMA_VERSION else LocalCivilianProtocol
	if not protocol.active_diagnostic(active, next_attempt_seq,
			rt_battle_world_revision_hash(state)).is_empty():
		return false
	if active["schema_version"] == PersistentCivilianProtocol.ACTIVE_SCHEMA_VERSION:
		if state[QINGHE_TOWN_KEY]["schema_version"] != QINGHE_COMPANION_SCHEMA_VERSION \
				or not state.has(COMPANIONS_KEY) or active["setup_snapshot"].get("companion_before") != state[COMPANIONS_KEY]: return false
	if active["schema_version"] == InjuryCivilianProtocol.ACTIVE_SCHEMA_VERSION:
		if state[QINGHE_TOWN_KEY]["schema_version"] != QINGHE_RESIDENT_SCHEMA_VERSION \
				or active["setup_snapshot"].get("companion_before") != state.get(COMPANIONS_KEY) \
				or active["setup_snapshot"].get("resident_resources_before") != state.get(RESIDENT_RESOURCES_KEY) \
				or active["setup_snapshot"].get("recoveries_before") != state[QINGHE_TOWN_KEY]["life"].get("recoveries"):
			return false
	var origin_v: Variant = _civilian_origin_projection(state, active)
	if not origin_v is Dictionary or not is_valid(origin_v):
		return false
	if _civil_active_mode(active, "pursuit"):
		var town: Dictionary = origin_v[QINGHE_TOWN_KEY]
		var contact: Dictionary = active["setup_snapshot"]["pursuit_contact"]
		var job: Variant = town.get("response_jobs", {}).get(contact["job_id"])
		if town["schema_version"] not in [QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION] or not job is Dictionary \
				or job.get("schema_version") != 2 or job.get("phase") != "contact_ready" \
				or StateHash.of(job) != contact["job_hash"] or job["officer_id"] != contact["officer_id"] \
				or job["crime_id"] != contact["crime_id"] \
				or job["contact"]["officer_address"] != contact["officer_address"] \
				or job["contact"]["player_pose"] != contact["player_pose"] \
				or job["contact"]["day"] != contact["day"] or job["contact"]["minute"] != contact["minute"]:
			return false
	var first: Dictionary = active["first_assault_commit"]
	var commits: Array = [] if first.is_empty() else [first]
	if active["schema_version"] in [CivilResponseProtocol.ACTIVE_SCHEMA_VERSION, CivilPursuitProtocol.ACTIVE_SCHEMA_VERSION, PersistentCivilianProtocol.ACTIVE_SCHEMA_VERSION, InjuryCivilianProtocol.ACTIVE_SCHEMA_VERSION]:
		commits.append_array(active["additional_assault_commits"])
	var seen_crimes := {}
	for commit: Dictionary in commits:
		var event: Dictionary = commit["crime_event"]
		var baseline: Dictionary = active["origin_law_baseline"]
		if event["tile_id"] != baseline["tile_id"] or event["day"] != state["current_day"] \
				or baseline["wanted_before"]["crimes"].has(event["instance_id"]) \
				or not state.get("wanted") is Dictionary or not state["wanted"].get("crimes") is Array \
				or state["wanted"]["crimes"].count(event["instance_id"]) != 1 or seen_crimes.has(event["instance_id"]):
			return false
		seen_crimes[event["instance_id"]] = true
	return true


static func _civilian_origin_projection(state: Dictionary, active: Dictionary) -> Variant:
	var baseline: Dictionary = active["origin_law_baseline"]
	var tile_id: String = baseline["tile_id"]
	if tile_id != state.get("player_tile") or not ClWantedState.is_valid(baseline["wanted_before"]) \
			or WorldTileState.from_dict(baseline["tile_state_before"]) == null \
			or not state.get("wanted") is Dictionary or not state.get("world") is Dictionary \
			or not state["world"].get("tiles") is Dictionary \
			or not state["world"]["tiles"].get(tile_id) is Dictionary:
		return null
	var projected: Variant = Reducer.apply_with_dictionary_transitions(state, [], [
		{"target_path": "", "key": "wanted", "expected": state["wanted"], "value": baseline["wanted_before"]},
		{"target_path": "world.tiles", "key": tile_id, "expected": state["world"]["tiles"][tile_id], "value": baseline["tile_state_before"]},
		{"target_path": "", "key": ACTIVE_BATTLE_KEY, "expected": active, "value": {}},
	])
	if not projected is Dictionary or rt_battle_world_revision_hash(projected) != active["source_origin_world_revision_hash"]:
		return null
	return projected


## Detached verified-origin projection, not source/replay/law authorization.
static func civilian_origin_world(state: Dictionary) -> Dictionary:
	if not is_valid(state):
		return {"ok": false, "origin_world": {}, "diagnostic": "civilian owned world is invalid"}
	var active: Dictionary = state[ACTIVE_BATTLE_KEY]
	if active.is_empty() or int(active["schema_version"]) != RT_CIVILIAN_ACTIVE_BATTLE_SCHEMA_VERSION:
		return {"ok": false, "origin_world": {}, "diagnostic": "no civilian active5 is pending"}
	var projected: Variant = _civilian_origin_projection(state, active)
	if not projected is Dictionary or not is_valid(projected):
		return {"ok": false, "origin_world": {}, "diagnostic": "civilian origin revision differs"}
	return {"ok": true, "origin_world": projected, "diagnostic": ""}


static func local_civilian_origin_world(state: Dictionary) -> Dictionary:
	if not is_valid(state):
		return {"ok": false, "origin_world": {}, "diagnostic": "civilian owned world is invalid"}
	var active: Dictionary = state[ACTIVE_BATTLE_KEY]
	if active.is_empty() or int(active["schema_version"]) not in [LocalCivilianProtocol.ACTIVE_SCHEMA_VERSION, LocalProfessionProtocol.ACTIVE_SCHEMA_VERSION, CivilResponseProtocol.ACTIVE_SCHEMA_VERSION, CivilPursuitProtocol.ACTIVE_SCHEMA_VERSION, PersistentCivilianProtocol.ACTIVE_SCHEMA_VERSION, InjuryCivilianProtocol.ACTIVE_SCHEMA_VERSION]:
		return {"ok": false, "origin_world": {}, "diagnostic": "no supported local civilian attempt is pending"}
	var projected: Variant = _civilian_origin_projection(state, active)
	if not projected is Dictionary or not is_valid(projected):
		return {"ok": false, "origin_world": {}, "diagnostic": "civilian origin revision differs"}
	return {"ok": true, "origin_world": projected, "diagnostic": ""}


static func _is_valid_civilian_receipt(receipt: Dictionary, battle_id: String,
		next_attempt_seq: int) -> bool:
	if not CivilianProtocol.receipt_diagnostic(receipt, battle_id, next_attempt_seq).is_empty():
		return false
	var player: Dictionary = receipt["receipt_payload"]["player"]
	var expected_cap: int = player["hp_max_before"]
	if player["hp_after"] == 0:
		expected_cap -= collapse_bruise(player["hp_before"], player["hp_max_before"])
	return player["hp_max_after"] == expected_cap


static func _is_valid_local_civilian_receipt(receipt: Dictionary, battle_id: String,
		next_attempt_seq: int) -> bool:
	var protocol: GDScript = InjuryCivilianProtocol if receipt.get("schema_version") == InjuryCivilianProtocol.RECEIPT_SCHEMA_VERSION else PersistentCivilianProtocol if receipt.get("schema_version") == PersistentCivilianProtocol.RECEIPT_SCHEMA_VERSION else CivilPursuitProtocol if receipt.get("schema_version") == CivilPursuitProtocol.RECEIPT_SCHEMA_VERSION else CivilResponseProtocol if receipt.get("schema_version") == CivilResponseProtocol.RECEIPT_SCHEMA_VERSION else LocalProfessionProtocol if receipt.get("schema_version") == LocalProfessionProtocol.RECEIPT_SCHEMA_VERSION else LocalCivilianProtocol
	if not protocol.receipt_diagnostic(receipt, battle_id, next_attempt_seq).is_empty():
		return false
	var player: Dictionary = receipt["receipt_payload"]["player"]
	var expected_cap: int = player["hp_max_before"]
	var terminal_hp: int = player["terminal_hp"] if receipt["schema_version"] in [CivilResponseProtocol.RECEIPT_SCHEMA_VERSION, CivilPursuitProtocol.RECEIPT_SCHEMA_VERSION, PersistentCivilianProtocol.RECEIPT_SCHEMA_VERSION, InjuryCivilianProtocol.RECEIPT_SCHEMA_VERSION] else player["hp_after"]
	if terminal_hp == 0:
		expected_cap -= collapse_bruise(player["hp_before"], player["hp_max_before"])
	return player["hp_max_after"] == expected_cap


static func _is_valid_ordinary_record(value: Variant) -> bool:
	if typeof(value) != TYPE_DICTIONARY or not _has_rt_keys(value,
			["wins", "losses", "loss_streak", "defeated"]):
		return false
	for key: String in ["wins", "losses", "loss_streak"]:
		if typeof(value[key]) != TYPE_INT or int(value[key]) < 0:
			return false
	if typeof(value["defeated"]) != TYPE_DICTIONARY:
		return false
	for cid: Variant in value["defeated"]:
		if typeof(cid) != TYPE_STRING or String(cid).is_empty() \
				or typeof(value["defeated"][cid]) != TYPE_INT or int(value["defeated"][cid]) < 1:
			return false
	return true


static func _is_valid_ordinary_receipt(receipt: Dictionary, battle_id: String,
		next_attempt_seq: int) -> bool:
	var rich: bool = int(receipt["schema_version"]) == RT_ORDINARY_RICH_SETTLEMENT_RECEIPT_SCHEMA_VERSION
	if int(receipt["schema_version"]) not in [RT_ORDINARY_SETTLEMENT_RECEIPT_SCHEMA_VERSION,
			RT_ORDINARY_RICH_SETTLEMENT_RECEIPT_SCHEMA_VERSION]:
		return false
	if typeof(receipt["attempt_seq"]) != TYPE_INT or int(receipt["attempt_seq"]) < 1 \
			or int(receipt["attempt_seq"]) >= next_attempt_seq \
			or typeof(receipt["battle_id"]) != TYPE_STRING or String(receipt["battle_id"]) != battle_id \
			or battle_id != "rt.battle.d01_mass_grave_%06d" % int(receipt["attempt_seq"]) \
			or not _is_sha256_hex(receipt["outcome_hash"]) \
			or typeof(receipt["settlement_policy_version"]) != TYPE_STRING \
			or String(receipt["settlement_policy_version"]) != (RT_ORDINARY_RICH_POLICY_ID if rich else RT_ORDINARY_POLICY_ID) \
			or typeof(receipt["receipt_payload"]) != TYPE_DICTIONARY:
		return false
	var payload: Dictionary = receipt["receipt_payload"]
	var payload_keys: Array[String] = RT_ORDINARY_RECEIPT_PAYLOAD_KEYS.duplicate()
	if rich: payload_keys.append("inventory_grant")
	if not _has_rt_keys(payload, payload_keys) \
			or typeof(payload["schema_version"]) != TYPE_INT or int(payload["schema_version"]) != (2 if rich else 1):
		return false
	if typeof(payload["source_admission_id"]) != TYPE_STRING:
		return false
	var source_identity := rt_ordinary_source_identity(String(payload["source_admission_id"]))
	if source_identity.is_empty() or (int(source_identity["mapping_version"]) == 3) != rich:
		return false
	var identities: Dictionary = {"context_kind": RT_ORDINARY_CONTEXT_KIND,
		"trigger_id": RT_ORDINARY_TRIGGER_ID, "encounter_id": RT_ORDINARY_ENCOUNTER_ID,
		"source_admission_id": source_identity["source_admission_id"]}
	for key: String in identities:
		if typeof(payload[key]) != TYPE_STRING or String(payload[key]) != identities[key]:
			return false
	var result_map: Dictionary = {"player_win": "win", "defeat": "lose", "draw": "draw", "timeout": "timeout"}
	if typeof(payload["result"]) != TYPE_STRING or not result_map.has(payload["result"]) \
			or typeof(payload["world_result"]) != TYPE_STRING \
			or String(payload["world_result"]) != result_map[payload["result"]] \
			or typeof(payload["combat_tick"]) != TYPE_INT or int(payload["combat_tick"]) <= 0 \
			or typeof(payload["combat_tick_limit"]) != TYPE_INT or int(payload["combat_tick_limit"]) < 1 \
			or not _is_sha256_hex(payload["checkpoint_state_hash"]):
		return false
	var pins_v: Variant = payload["source_pins"]
	if typeof(pins_v) != TYPE_DICTIONARY or not _has_rt_keys(pins_v, ["world_revision_hash",
			"setup_hash", "content_hash", "mapping_version", "ruleset_id", "ruleset_version",
			"scenario_id", "seed", "reward_snapshot"]):
		return false
	var pins: Dictionary = pins_v
	for key: String in ["world_revision_hash", "setup_hash", "content_hash"]:
		if not _is_sha256_hex(pins[key]):
			return false
	if typeof(pins["mapping_version"]) != TYPE_INT \
			or int(pins["mapping_version"]) != int(source_identity["mapping_version"]) \
			or typeof(pins["ruleset_version"]) != TYPE_INT \
			or int(pins["ruleset_version"]) != int(source_identity["ruleset_version"]) \
			or typeof(pins["seed"]) != TYPE_INT or int(pins["seed"]) < 0 or int(pins["seed"]) > 2147483647 \
			or typeof(pins["ruleset_id"]) != TYPE_STRING \
			or String(pins["ruleset_id"]) != String(source_identity["ruleset_id"]) \
			or typeof(pins["scenario_id"]) != TYPE_STRING \
			or String(pins["scenario_id"]) not in source_identity["scenario_ids"] \
			or not is_valid_rt_reward_snapshot(pins["reward_snapshot"]) \
			or String(pins["reward_snapshot"]["table_id"]) != battle_spoils_table_id(RT_ORDINARY_TRIGGER_ID):
		return false
	if not _is_valid_ordinary_record(payload["record_before"]) \
			or not _is_valid_ordinary_record(payload["record_after"]):
		return false
	var player_v: Variant = payload["player"]
	if typeof(player_v) != TYPE_DICTIONARY or not _has_rt_keys(player_v,
			["hp_before", "hp_after", "hp_max_before", "hp_max_after", "qi_before", "qi_after", "qi_max", "downed_tick"]):
		return false
	var player: Dictionary = player_v
	for key: String in player:
		if typeof(player[key]) != TYPE_INT:
			return false
	if int(player["hp_max_before"]) < 1 or int(player["hp_before"]) < 1 \
			or int(player["hp_before"]) > int(player["hp_max_before"]) \
			or int(player["hp_after"]) < 0 or int(player["hp_after"]) > int(player["hp_before"]) \
			or int(player["hp_max_after"]) < 1 or int(player["hp_max_after"]) > int(player["hp_max_before"]) \
			or int(player["hp_after"]) > int(player["hp_max_after"]) \
			or int(player["qi_max"]) < 0 or int(player["qi_before"]) < 0 or int(player["qi_after"]) < 0 \
			or int(player["qi_before"]) > int(player["qi_max"]) or int(player["qi_after"]) > int(player["qi_max"]):
		return false
	var hp_lost: int = int(player["hp_before"]) - int(player["hp_after"])
	var scar: int = collapse_bruise(hp_lost, int(player["hp_max_before"])) if int(player["hp_after"]) == 0 else 0
	if int(player["hp_max_after"]) != int(player["hp_max_before"]) - scar \
			or (int(player["hp_after"]) == 0 and (int(player["downed_tick"]) < 0 \
				or int(player["downed_tick"]) >= int(payload["combat_tick"]))) \
			or (int(player["hp_after"]) > 0 and int(player["downed_tick"]) != -1):
		return false
	if typeof(payload["enemy_resources"]) != TYPE_ARRAY or (payload["enemy_resources"] as Array).size() != 2 \
			or typeof(payload["downed_enemy_ids"]) != TYPE_ARRAY:
		return false
	var enemy_ids: Array[String] = []
	var downed_ids: Array[String] = []
	var counts: Dictionary = {}
	for value: Variant in payload["enemy_resources"]:
		if typeof(value) != TYPE_DICTIONARY or not _has_rt_keys(value,
				["id", "character_id", "hp", "hp_max", "qi", "qi_max", "downed_tick"]):
			return false
		var enemy: Dictionary = value
		if typeof(enemy["id"]) != TYPE_STRING or typeof(enemy["character_id"]) != TYPE_STRING \
				or String(enemy["id"]) not in ["robber_a", "robber_b"] \
				or String(enemy["character_id"]) != "npc.qinghe.grave_" + String(enemy["id"]) \
				or enemy_ids.has(String(enemy["id"])):
			return false
		for key: String in ["hp", "hp_max", "qi", "qi_max", "downed_tick"]:
			if typeof(enemy[key]) != TYPE_INT:
				return false
		if int(enemy["hp_max"]) < 1 or int(enemy["hp"]) < 0 or int(enemy["hp"]) > int(enemy["hp_max"]) \
				or int(enemy["qi_max"]) < 0 or int(enemy["qi"]) < 0 or int(enemy["qi"]) > int(enemy["qi_max"]) \
				or (int(enemy["hp"]) == 0 and (int(enemy["downed_tick"]) < 0 \
					or int(enemy["downed_tick"]) >= int(payload["combat_tick"]))) \
				or (int(enemy["hp"]) > 0 and int(enemy["downed_tick"]) != -1):
			return false
		enemy_ids.append(String(enemy["id"]))
		if int(enemy["hp"]) == 0:
			downed_ids.append(String(enemy["id"]))
			var cid: String = String(enemy["character_id"])
			counts[cid] = int(counts.get(cid, 0)) + 1
	if enemy_ids != ["robber_a", "robber_b"] or payload["downed_enemy_ids"] != downed_ids:
		return false
	var all_enemies_downed: bool = downed_ids.size() == 2
	var last_enemy_tick: int = -1
	for enemy: Dictionary in payload["enemy_resources"]:
		last_enemy_tick = maxi(last_enemy_tick, int(enemy["downed_tick"]))
	var player_tick: int = int(player["downed_tick"])
	match String(payload["result"]):
		"player_win":
			if not all_enemies_downed or (player_tick >= 0 and player_tick <= last_enemy_tick):
				return false
		"defeat":
			if player_tick < 0 or (all_enemies_downed and last_enemy_tick <= player_tick):
				return false
		"draw":
			if not all_enemies_downed or player_tick < 0 or player_tick != last_enemy_tick:
				return false
		"timeout":
			var limit: int = int(payload["combat_tick_limit"])
			if int(payload["combat_tick"]) < limit or (player_tick >= 0 and player_tick < limit) \
					or (all_enemies_downed and last_enemy_tick < limit):
				return false
	var expected_record: Dictionary = (payload["record_before"] as Dictionary).duplicate(true)
	var world_result: String = String(payload["world_result"])
	if world_result == "win":
		if int(expected_record["wins"]) == INT64_MAX:
			return false
		expected_record["wins"] = int(expected_record["wins"]) + 1
	elif world_result == "lose":
		if int(expected_record["losses"]) == INT64_MAX or int(expected_record["loss_streak"]) == INT64_MAX:
			return false
		expected_record["losses"] = int(expected_record["losses"]) + 1
	expected_record["loss_streak"] = int(expected_record["loss_streak"]) + 1 if world_result == "lose" else 0
	for cid: String in counts:
		if int(expected_record["defeated"].get(cid, 0)) > INT64_MAX - int(counts[cid]):
			return false
		expected_record["defeated"][cid] = int(expected_record["defeated"].get(cid, 0)) + int(counts[cid])
	if StateHash.of(expected_record) != StateHash.of(payload["record_after"]):
		return false
	if typeof(payload["loot_report"]) != TYPE_DICTIONARY \
			or not _has_rt_keys(payload["loot_report"], ["from_table", "items"]) \
			or typeof(payload["loot_report"]["from_table"]) != TYPE_STRING \
			or String(payload["loot_report"]["from_table"]) != String(pins["reward_snapshot"]["table_id"]) \
			or typeof(payload["loot_report"]["items"]) != TYPE_ARRAY:
		return false
	for iid: Variant in payload["loot_report"]["items"]:
		if typeof(iid) != TYPE_STRING or not pins["reward_snapshot"]["item_definition_hashes"].has(iid):
			return false
	for key: String in ["loot_cursor_before", "loot_cursor_after"]:
		if typeof(payload[key]) != TYPE_STRING \
				or (not String(payload[key]).is_empty() and not String(payload[key]).is_valid_int()):
			return false
	if world_result != "win" and (not (payload["loot_report"]["items"] as Array).is_empty() \
			or payload["loot_cursor_before"] != payload["loot_cursor_after"]):
		return false
	if rich and not _is_valid_ordinary_inventory_grant(payload["inventory_grant"],
			payload["loot_report"], pins["reward_snapshot"], battle_id):
		return false
	return not StateHash.of(payload).is_empty()


## GameState v0 结构校验（core 完整性校验之上的 schema 层）。宽松处理缺省 → 严格拒绝坏形状：
## 非 dict / 未知键 / 缺字段 / 非整数 / schema_version 不符 / 负计数 → false。**WT7a 起**额外校验
## player_tile（非空字符串）与 world.tiles（dict，值均为 dict——只做这层结构 fail-loud，不深入校验
## 每个 tile 内部形状，那是 WorldTileState.from_dict 在 assemble_world_grid 处的职责，不重复）。
## **WT7b 起**额外校验 player（dict，含 stats dict + loadout_id 串）；**A10 起**持久化 loadout_id
## 必须精确属于 BUILD_CHOICES（解锁状态仍归 set_loadout 的动作门）。
## **CL7a 起**额外校验 wanted（必填子树，深校验委托 crime_law_lab 的 ClWantedState.is_valid，同 world.tiles 分工）。
## **D-2 起**额外校验 `player.hp_max`（必填 int≥1）与顶层 `record`（战果台账，必填子树，本类自校验——
## 它的形状权威在本 lab，不像 wanted/inventory 有对方 lab 可委托）。
## **canonical 由 core 保证**（StateHash 能哈希 = 无小数/无非串键），本类只管字段 shape。
static func is_valid(state: Variant) -> bool:
	if typeof(state) != TYPE_DICTIONARY:
		return false
	var d: Dictionary = state
	for k in d:
		if not STATE_KEYS.has(k) and not CONDITIONAL_STATE_KEYS.has(k):
			return false
	for k in STATE_KEYS:
		# world_rng_cursors 可选（向后兼容）：旧档（本 session 之前，无此键）缺失合法 —— 缺失 = 世界流从
		# BASE_SEED 起 = 现行为，优雅降级不失效（区别于 player 缺失=无法装配战斗、故 player 仍必填）。
		# run_seed（D-17a）**同一个语义、同一条降级**：v4 老档没有它且**不进迁移链** —— 缺失 = 本局种子
		# 退回 BASE_SEED = 今天那条世界线，比判损坏（老档全废）与硬必填（要加一步迁移 + bump 信封版本）
		# 都更小、更诚实。键**存在时**才校验（TYPE_INT 且 ≥0，见下方）。
		if k == RNG_CURSORS_KEY or k == RUN_SEED_KEY:
			continue
		if not d.has(k):
			return false
	for k in INT_KEYS:
		if typeof(d[k]) != TYPE_INT:
			return false
	if int(d["schema_version"]) != SCHEMA_VERSION:
		return false
	if int(d["battles_fought"]) < 0 or int(d["next_seed"]) < 0 or int(d["current_day"]) < 0:
		return false
	if int(d[COIN_KEY]) < 0:
		return false
	if int(d[SATIETY_KEY]) < 0 or int(d[SATIETY_KEY]) > SkeletonSurvivalTick.SATIETY_MAX:
		return false
	if int(d[MORALE_KEY]) < 0 or int(d[MORALE_KEY]) > MORALE_MAX:
		return false
	if not _is_valid_qinghe_town(d.get(QINGHE_TOWN_KEY), int(d["current_day"])):
		return false
	if not _lu_companion_world_valid(d): return false
	if not _resident_resources_world_valid(d): return false
	if d.has(MASS_GRAVE_COMPANION_VISIT_KEY) and not _mass_grave_companion_visit_valid(d): return false
	if d.has(BAMBOO_FIELD_VISIT_KEY):
		var visit: Variant = d[BAMBOO_FIELD_VISIT_KEY]
		if not visit is Dictionary: return false
		if not visit.is_empty() and not BambooFieldVisit.validate_snapshot(BambooFieldSource.compile(), visit): return false
	if int(d[NEXT_ATTEMPT_SEQ_KEY]) < 1:
		return false
	if not _is_valid_rt_settlement_receipts(d[SETTLEMENT_RECEIPTS_KEY], int(d[NEXT_ATTEMPT_SEQ_KEY])):
		return false
	if not _is_valid_active_rt_battle(d[ACTIVE_BATTLE_KEY], int(d[NEXT_ATTEMPT_SEQ_KEY]), d):
		return false
	var active_battle: Dictionary = d[ACTIVE_BATTLE_KEY]
	if not active_battle.is_empty() and (d[SETTLEMENT_RECEIPTS_KEY] as Dictionary).has(active_battle["battle_id"]):
		return false
	if typeof(d["player_tile"]) != TYPE_STRING or (d["player_tile"] as String).is_empty():
		return false
	if d.has(ESCORT_LEDGER_VISIT_KEY) and (not is_valid_escort_ledger_visit(
		d[ESCORT_LEDGER_VISIT_KEY], d["player_tile"]) or not _escort_ledger_visit_receipt_valid(d)):
		return false
	if d.has(ESCORT_LEDGER_PROGRESS_KEY) and not _escort_ledger_progress_valid(d[ESCORT_LEDGER_PROGRESS_KEY]):
		return false
	if typeof(d["world"]) != TYPE_DICTIONARY:
		return false
	var world: Dictionary = d["world"]
	if not world.has("tiles") or typeof(world["tiles"]) != TYPE_DICTIONARY:
		return false
	if world.has("topology_id") or world.has("region_id"):
		if not WorldQingheHexRegion.matches_world(world) \
				or not WorldQingheHexRegion.supports_tile(String(d["player_tile"])):
			return false
	for tid in (world["tiles"] as Dictionary):
		if typeof(tid) != TYPE_STRING or typeof((world["tiles"] as Dictionary)[tid]) != TYPE_DICTIONARY:
			return false
		if WorldTileState.from_dict((world["tiles"] as Dictionary)[tid]) == null:
			return false
	# player（WT7b/A10）：浅层 fail-loud 校验 stats dict；持久化 loadout_id 还必须属于
	# BUILD_CHOICES。stats 七维整数的深校验是 Stats.from_dict 在
	# SkeletonWorldEncounter.assemble 处的职责，不重复（同 world.tiles 的分工）。
	if typeof(d["player"]) != TYPE_DICTIONARY:
		return false
	var player: Dictionary = d["player"]
	if not player.has("stats") or typeof(player["stats"]) != TYPE_DICTIONARY:
		return false
	if not player.has("loadout_id") or typeof(player["loadout_id"]) != TYPE_STRING:
		return false
	if not BUILD_CHOICES.has(player["loadout_id"]):
		return false
	# player.hp_max（D-2）：必填、TYPE_INT、≥1。**≥1 而非 ≥0**：0 会让 hp/hp_max 的比值判断除零，且
	# combat 那侧的运行时下界本来就是 1（`BattleAssembler._unit_state` 的 `max(entry_hp, 1)`）。
	# 老档（v3 及更早）由 `_state_migrator` 的 player 子树补缺补上，故这里可以是硬必填、不走「可选降级」。
	if typeof(player.get(PLAYER_HP_MAX_KEY)) != TYPE_INT or int(player[PLAYER_HP_MAX_KEY]) < 1:
		return false
	# `stats.inner` remains the base Qi cap. Current Qi is a distinct durable
	# resource; writing a battle remainder into `inner` would shrink that cap.
	var inner_value: Variant = (player["stats"] as Dictionary).get("inner", null)
	var current_qi_value: Variant = player.get(PLAYER_CURRENT_QI_KEY, null)
	if typeof(inner_value) != TYPE_INT or int(inner_value) < 0 \
			or typeof(current_qi_value) != TYPE_INT \
			or int(current_qi_value) < 0 or int(current_qi_value) > int(inner_value):
		return false
	# wanted（CL7a）：委托 crime_law_lab 的 ClWantedState.is_valid 深校验（同 world.tiles 委托 WorldTileState、
	# player 浅层 fail-loud 的分工）——wanted 子树的字段 shape / wanted_tier 枚举成员 / heat_by_faction / crimes
	# 格式归 ClWantedState 权威，本类不重复。d.get("wanted") 缺失时传 null → ClWantedState.is_valid(null) 返 false
	# （旧档无 wanted 判非法、当无档，同「无 player 旧档不迁移」先例——既定纪律，低风险，无迁移代码）。
	if not ClWantedState.is_valid(d.get("wanted")):
		return false
	if not _civil_response_job_receipts_valid(d): return false
	# commodities（ADR-0012）：开放词表 `{非空 String → int≥0}`。只守形状与数量，不在状态层绑定内容目录。
	var commodities: Variant = d[COMMODITIES_KEY]
	if typeof(commodities) != TYPE_DICTIONARY:
		return false
	for commodity_id in (commodities as Dictionary):
		if typeof(commodity_id) != TYPE_STRING or (commodity_id as String).is_empty():
			return false
		var commodity_amount: Variant = (commodities as Dictionary)[commodity_id]
		if typeof(commodity_amount) != TYPE_INT or int(commodity_amount) < 0:
			return false
	# inventory（L9a）：必填子树，深校验委托 loot_lab 的 LtInventory.is_valid（同 wanted 委托 ClWantedState、
	# world.tiles 委托 WorldTileState 的分工）——**owned 计数 int≥0**（D-4a：`LtLootLedger.consume` 用掉最后
	# 一个只能把计数留成 0，因为 Reducer 没有删键 op；下界不放宽 = 用光最后一瓶药就让 is_valid 不过 →
	# 之后每次 ledger 调用全 fail-loud = 永久毒死整个背包）/ equipped 恰含 5 个固定槽 / learned_skills
	# 去重 String 数组，全归 loot_lab 权威，本类不重复。缺失（旧档）→ 传 null → is_valid(null) 返 false
	# → 判非法。**区别于 world_rng_cursors 的「可选降级」**：inventory 缺失不走「当无档」老路，而是由
	# save_state_migrations() 注册的状态层迁移器在加载期补齐（S0 机制的消费层落地，见 state_defaults）。
	if RichInventory.is_valid(d.get(INVENTORY_KEY)):
		if not MartialRules.is_valid(d.get(MARTIAL_BUILD_KEY)):
			return false
		var martial: Dictionary = d[MARTIAL_BUILD_KEY]
		var selected := MartialRules.selection(martial, d[INVENTORY_KEY]["equipped"])
		var profile_id: String = martial["current_profile_id"]
		if not profile_id.is_empty() and martial["profiles"][profile_id]["selection"] != selected:
			return false
	elif not LtInventory.is_valid(d.get(INVENTORY_KEY)) or d.has(MARTIAL_BUILD_KEY):
		return false
	# scavenged（L9a）：必填子树，`{tile_id(非空 String) → 最后一次搜刮的日子(TYPE_INT ≥ 0)}`。严格 TYPE_INT
	# （canonical 纪律：float 进不了 StateHash/存档）；负日子无意义故一并拒。空 dict 合法（还没搜过）。
	# **不校验 tile_id 指向真 tile**（同 LtInventory.is_valid 不校验引用存在性：形状门不耦合内容存在性）。
	var scavenged: Variant = d[SCAVENGED_KEY]
	if typeof(scavenged) != TYPE_DICTIONARY:
		return false
	for tid in (scavenged as Dictionary):
		if typeof(tid) != TYPE_STRING or (tid as String).is_empty():
			return false
		var day_v: Variant = (scavenged as Dictionary)[tid]
		if typeof(day_v) != TYPE_INT or int(day_v) < 0:
			return false
	# record（D-2）：必填子树，字段集合权威 = RECORD_KEYS（未知键/缺键一律拒，同顶层守卫）。
	# 三个计数严格 TYPE_INT 且非负（canonical 纪律：float 进不了 StateHash/存档）；`defeated` 是
	# `{character_id(非空 String) → int≥1}`——**不校验 character_id 指向真内容**（同 LtInventory.is_valid
	# 不校验 owned 键指向真 item：形状门不耦合内容存在性，引用正确性归写入者 + content linter）。
	var record: Variant = d[RECORD_KEY]
	if typeof(record) != TYPE_DICTIONARY:
		return false
	for k in (record as Dictionary):
		if not RECORD_KEYS.has(k):
			return false
	for k in RECORD_KEYS:
		if not (record as Dictionary).has(k):
			return false
	for k in RECORD_INT_KEYS:
		var rv: Variant = (record as Dictionary)[k]
		if typeof(rv) != TYPE_INT or int(rv) < 0:
			return false
	var defeated: Variant = (record as Dictionary)["defeated"]
	if typeof(defeated) != TYPE_DICTIONARY:
		return false
	for cid in (defeated as Dictionary):
		if typeof(cid) != TYPE_STRING or (cid as String).is_empty():
			return false
		var cnt: Variant = (defeated as Dictionary)[cid]
		if typeof(cnt) != TYPE_INT or int(cnt) < 1:
			return false
	# world_rng_cursors（本 session）：present 时须为 {String → 合法十进制整数串}。值不只校验「是 String」，
	# 还须 is_valid_int()——**codex cycle#2 finding**：decode_rng_cursors 用 str().to_int()，Godot 里非数字串
	# 静默转 0（不 fail-loud）。若只校验「是 String」，一份 envelope hash 完整但语义坏的档（如
	# "world_rng_cursors":{"world":"abc"}）会过 is_valid，被恢复到错误游标 → 后续世界遭遇/旅行掷骰与原 run
	# 分叉，且 hash 抓不到（hash 只证保存后未篡改、不证字段语义有效——语义校验正是 is_valid 的职责边界）。
	# 流名白名单合法性仍归 RngService.restore_cursors 宽松跳过（同 world.tiles 深校验的分工），这里只把
	# 「游标值可无损解回 int」这条语义前提在 schema 层 fail-loud。
	if d.has(RNG_CURSORS_KEY):
		var cursors: Variant = d[RNG_CURSORS_KEY]
		if typeof(cursors) != TYPE_DICTIONARY:
			return false
		for name in (cursors as Dictionary):
			var cval: Variant = (cursors as Dictionary)[name]
			if typeof(name) != TYPE_STRING or typeof(cval) != TYPE_STRING:
				return false
			if not (cval as String).is_valid_int():
				return false
	# run_seed（D-17a）：**存在性可选**（上面的 STATE_KEYS 循环已 continue 过它），present 时须 TYPE_INT 且 ≥0。
	# 严格 TYPE_INT 同 INT_KEYS 的 canonical 纪律（float 进不了 StateHash/存档）；≥0 与 `next_seed`/
	# `battles_fought` 的非负守卫同口径，也正是 `new_game` 对负数回落 BASE_SEED 的那条前提。
	if d.has(RUN_SEED_KEY):
		if typeof(d[RUN_SEED_KEY]) != TYPE_INT or int(d[RUN_SEED_KEY]) < 0:
			return false
	return true


# ---------- Concrete escort ledger visit (Save20; no combat authority) ----------

## Returns the detached completed anchor only. Absence/empty means outside.
## Neither a local animation pose nor an interpolated halfway edge is persisted.
static func escort_ledger_visit(state: Dictionary) -> Dictionary:
	if not is_valid(state): return {}
	return (state.get(ESCORT_LEDGER_VISIT_KEY, {}) as Dictionary).duplicate(true)


static func bamboo_field_visit(state: Dictionary) -> Dictionary:
	var value: Variant = state.get(BAMBOO_FIELD_VISIT_KEY, {})
	return value.duplicate(true) if value is Dictionary else {}


## Main adopts accepted visits via this reducer plan at an existing save barrier.
static func plan_set_bamboo_field_visit(state: Dictionary, context: BambooFieldSource.Context,
		visit: Dictionary) -> Dictionary:
	if not is_valid(state) or not state[ACTIVE_BATTLE_KEY].is_empty() \
			or state.get("player_tile") != BambooFieldSource.TILE_ID \
			or not BambooFieldVisit.validate_snapshot(context, visit):
		return {"ok": false, "diagnostic": "Bamboo visit adoption requires an actual nonpending source"}
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(state, [], [{
		"target_path": "", "key": BAMBOO_FIELD_VISIT_KEY,
		"expected": state.get(BAMBOO_FIELD_VISIT_KEY), "value": visit}])
	if not candidate is Dictionary or not is_valid(candidate):
		return {"ok": false, "diagnostic": "Bamboo visit reducer refused"}
	return {"ok": true, "pre_state_hash": StateHash.of(state), "candidate_state": candidate, "diagnostic": ""}


static func is_valid_escort_ledger_visit(value: Variant, player_tile: Variant) -> bool:
	if not value is Dictionary: return false
	if value.is_empty(): return true
	return player_tile == LedgerGeometry.TILE_ID and LedgerProtocol.visit_diagnostic(value).is_empty()


## Main separately verifies the actual courtyard door intent. This plan owns
## only the exact authored indoor entry, not proof of exterior walking history.
static func plan_enter_escort_ledger(state: Dictionary, geometry: Dictionary,
		entry_cell: Array = [11, 16]) -> Dictionary:
	var gate := _escort_ledger_gate(state, geometry)
	if not gate["ok"]: return gate
	if not (state.get(ESCORT_LEDGER_VISIT_KEY, {}) as Dictionary).is_empty():
		return _civil_failed("ledger visit is already entered")
	if not LedgerGeometry.entry_cells().has(entry_cell):
		return _civil_failed("ledger entry requires its authored doorway cell")
	var visit := {"schema_version": ESCORT_LEDGER_VISIT_SCHEMA_VERSION,
		"tile_id": LedgerGeometry.TILE_ID, "location_id": LedgerGeometry.LOCATION_ID,
		"geometry_id": LedgerGeometry.GEOMETRY_ID, "geometry_hash": LedgerGeometry.geometry_hash(),
		"cell": entry_cell.duplicate(), "height": LedgerGeometry.standing_height(entry_cell),
		"step_ticks": 0, "encounter_cleared": false, "last_encounter_battle_id": ""}
	return _escort_ledger_visit_plan(state, visit, 0, {})


## Read-only edge probe. The public geometry adapter delegates duration to the
## shared RT query; normal exploration rate is fixed10000, not action speed.
## Main owns the fixed-tick deadline. This is no view-elapsed-time authority.
static func probe_escort_ledger_step(state: Dictionary, direction: Array,
		geometry: Dictionary) -> Dictionary:
	var gate := _escort_ledger_gate(state, geometry)
	if not gate["ok"]: return gate
	var visit: Dictionary = state.get(ESCORT_LEDGER_VISIT_KEY, {})
	if visit.is_empty(): return _civil_failed("ledger step requires an entered visit")
	if not _escort_ledger_direction_valid(direction):
		return _civil_failed("ledger step requires one cardinal direction")
	var from_cell: Array = visit["cell"]
	var to_cell := [int(from_cell[0]) + int(direction[0]), int(from_cell[1]) + int(direction[1])]
	var bodies := escort_ledger_room_actors(state)
	if bodies.size() != 3: return _civil_failed("ledger room actor source is unavailable")
	for id: String in ["saber", "crossbow"]:
		if int(bodies[id]["hp"]) > 0 and bodies[id]["cell"] == to_cell:
			return _civil_failed("ledger step is occupied by an actual surviving guard")
	var edge: Dictionary = LedgerGeometry.cardinal_connection(from_cell, to_cell)
	if not edge.get("ok", false):
		return _civil_failed("ledger step has no authored cardinal connection")
	var duration: int = LedgerGeometry.walk_duration_ticks(from_cell, to_cell, 10000)
	if duration < 1 or int(visit["step_ticks"]) > INT64_MAX - duration:
		return _civil_failed("ledger step duration is invalid or overflows")
	return {"ok": true, "schema_version": 1, "pre_state_hash": StateHash.of(state),
		"from_cell": from_cell.duplicate(), "to_cell": to_cell, "height_from": visit["height"],
		"height_to": edge["height_to"], "duration_ticks": duration,
		"edge": edge.duplicate(true), "diagnostic": ""}


## Accepted logical completion only. Caller retains the probed pre_state_hash
## and deadline; a changed cell refuses the old completion. No disk/RNG writer.
static func plan_step_escort_ledger(state: Dictionary, direction: Array,
		expected_cell: Array, geometry: Dictionary) -> Dictionary:
	var probe := probe_escort_ledger_step(state, direction, geometry)
	if not probe["ok"]: return probe
	if expected_cell != probe["from_cell"]:
		return _civil_failed("ledger step completed anchor changed")
	var visit: Dictionary = state[ESCORT_LEDGER_VISIT_KEY].duplicate(true)
	visit["cell"] = probe["to_cell"].duplicate()
	visit["height"] = probe["height_to"]
	visit["step_ticks"] += int(probe["duration_ticks"])
	return _escort_ledger_visit_plan(state, visit, int(probe["duration_ticks"]), probe["edge"])


static func plan_leave_escort_ledger(state: Dictionary, expected_cell: Array,
		geometry: Dictionary) -> Dictionary:
	var gate := _escort_ledger_gate(state, geometry)
	if not gate["ok"]: return gate
	var visit: Dictionary = state.get(ESCORT_LEDGER_VISIT_KEY, {})
	if visit.is_empty() or expected_cell != visit["cell"] \
			or not LedgerGeometry.exit_cells().has(visit["cell"]):
		return _civil_failed("ledger leave requires its current authored exit anchor")
	return _escort_ledger_visit_plan(state, {}, 0, {})


static func _escort_ledger_direction_valid(direction: Array) -> bool:
	return direction.size() == 2 and typeof(direction[0]) == TYPE_INT \
		and typeof(direction[1]) == TYPE_INT \
		and absi(int(direction[0])) + absi(int(direction[1])) == 1


static func _escort_ledger_gate(state: Dictionary, geometry: Dictionary) -> Dictionary:
	if not is_valid(state) or not state[ACTIVE_BATTLE_KEY].is_empty() or not can_act(state):
		return _civil_failed("ledger visit requires a valid living nonpending world")
	if state["player_tile"] != LedgerGeometry.TILE_ID or not LedgerGeometry.validate_geometry(geometry):
		return _civil_failed("ledger visit requires its current tile and exact authored geometry")
	return {"ok": true}


static func _escort_ledger_visit_plan(state: Dictionary, visit: Dictionary,
		duration: int, edge: Dictionary) -> Dictionary:
	var transition := {"target_path": "", "key": ESCORT_LEDGER_VISIT_KEY,
		"expected": state.get(ESCORT_LEDGER_VISIT_KEY, null), "value": visit}
	var transitions: Array[Dictionary] = [transition]
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(state, [], transitions)
	if not candidate is Dictionary or not is_valid(candidate):
		return _civil_failed("ledger visit reducer candidate is invalid")
	return {"ok": true, "schema_version": 1, "pre_state_hash": StateHash.of(state),
		"candidate_state": candidate, "visit_before": (state.get(ESCORT_LEDGER_VISIT_KEY, {}) as Dictionary).duplicate(true),
		"visit_after": visit.duplicate(true), "duration_ticks": duration,
		"edge": edge.duplicate(true), "dictionary_transitions": transitions.duplicate(true), "diagnostic": ""}


## Source-bound current-room actors. A receipt pointer retains actual NPC
## endpoints/resources for this visit; living bodies alone block exploration.
## Player HP/Qi and completed anchor always come from current owning World.
static func escort_ledger_room_actors(state: Dictionary) -> Dictionary:
	if not is_valid(state): return {}
	var visit: Dictionary = state.get(ESCORT_LEDGER_VISIT_KEY, {})
	if visit.is_empty(): return {}
	var rows: Dictionary = {}
	if not visit["last_encounter_battle_id"].is_empty():
		rows = state[SETTLEMENT_RECEIPTS_KEY][visit["last_encounter_battle_id"]]["receipt_payload"]["outcome"]["actor_endpoints"].duplicate(true)
	else:
		var template: EncounterSetup = SkeletonWorldEncounter.load_template(LedgerProtocol.ENCOUNTER_ID)
		if template == null: return {}
		for source: Dictionary in template.to_dict()["units"]:
			var id: String = source["id"]
			if id == "player": continue
			if not LedgerProtocol.PARTICIPANT_MAP.has(id) or source["character"]["id"] != LedgerProtocol.PARTICIPANT_MAP[id]: return {}
			var stats: Dictionary = source["character"]["stats"]
			var cell: Array = LedgerGeometry.definition()["actor_anchors"][id]
			rows[id] = {"actor_id": id, "character_id": LedgerProtocol.PARTICIPANT_MAP[id], "side": "enemy",
				"cell": cell.duplicate(), "height": LedgerGeometry.standing_height(cell), "hp": stats["hp"], "hp_max": stats["hp"],
				"qi": stats["inner"], "qi_max": stats["inner"], "poise": 35, "poise_max": 35, "downed_tick": -1}
		rows["player"] = {"actor_id": "player", "character_id": "player", "side": "player",
			"cell": visit["cell"].duplicate(), "height": visit["height"], "hp": player_hp(state), "hp_max": player_hp_max(state),
			"qi": state["player"][PLAYER_CURRENT_QI_KEY], "qi_max": state["player"]["stats"]["inner"],
			"poise": 40, "poise_max": 40, "downed_tick": -1}
	if rows.size() != 3: return {}
	rows["player"]["cell"] = visit["cell"].duplicate()
	rows["player"]["height"] = visit["height"]
	rows["player"]["hp"] = player_hp(state)
	rows["player"]["hp_max"] = player_hp_max(state)
	rows["player"]["qi"] = state["player"][PLAYER_CURRENT_QI_KEY]
	rows["player"]["qi_max"] = state["player"]["stats"]["inner"]
	rows["player"]["downed_tick"] = -1 if player_hp(state) > 0 else rows["player"]["downed_tick"]
	return rows


## Returns a transition only: the full Tx must clear active and insert receipt
## in the same reducer candidate. This DTO alone is not replay authorization.
static func plan_escort_ledger_terminal_visit(state: Dictionary, dto: Dictionary) -> Dictionary:
	if not is_valid(state) or not _has_rt_keys(dto, ["schema_version", "battle_id", "setup_hash", "checkpoint_state_hash", "combat_tick", "result", "actor_endpoints"]):
		return _civil_failed("ledger terminal visit world/DTO differs")
	var active: Dictionary = state[ACTIVE_BATTLE_KEY]
	if active.get("schema_version") != LedgerProtocol.ACTIVE_SCHEMA_VERSION or dto.get("schema_version") != 1 \
			or typeof(dto["combat_tick"]) != TYPE_INT or dto["combat_tick"] < 1 \
			or dto["battle_id"] != active["battle_id"] or dto["setup_hash"] != active["setup_hash"] \
			or not _is_sha256_hex(dto["checkpoint_state_hash"]) or not LedgerProtocol.RESULT_MAP.has(dto["result"]) \
			or not dto["actor_endpoints"] is Dictionary or dto["actor_endpoints"].size() != 3:
		return _civil_failed("ledger terminal visit identity differs")
	var occupied := {}
	for id: String in LedgerProtocol.ACTOR_IDS:
		if not dto["actor_endpoints"].has(id) or not LedgerProtocol.endpoint_diagnostic(dto["actor_endpoints"][id], id, dto["combat_tick"]).is_empty():
			return _civil_failed("ledger terminal actual endpoint differs")
		var row: Dictionary = dto["actor_endpoints"][id]
		if row["hp"] > 0:
			var key := str(row["cell"])
			if occupied.has(key): return _civil_failed("ledger terminal living endpoints overlap")
			occupied[key] = true
	var before: Dictionary = state[ESCORT_LEDGER_VISIT_KEY]
	if before != active["setup_snapshot"]["visit_before"]: return _civil_failed("ledger terminal visit preimage differs")
	var after := before.duplicate(true)
	var hero: Dictionary = dto["actor_endpoints"]["player"]
	after["cell"] = hero["cell"].duplicate()
	after["height"] = hero["height"]
	after["last_encounter_battle_id"] = active["battle_id"]
	after["encounter_cleared"] = dto["actor_endpoints"]["saber"]["hp"] == 0 and dto["actor_endpoints"]["crossbow"]["hp"] == 0
	return {"ok": true, "schema_version": 1, "pre_state_hash": StateHash.of(state),
		"visit_before": before.duplicate(true), "visit_after": after,
		"dictionary_transitions": [{"target_path": "", "key": ESCORT_LEDGER_VISIT_KEY,
			"expected": before.duplicate(true), "value": after.duplicate(true)}], "diagnostic": ""}


static func _escort_ledger_visit_receipt_valid(state: Dictionary) -> bool:
	var visit: Dictionary = state.get(ESCORT_LEDGER_VISIT_KEY, {})
	if visit.is_empty() or visit["last_encounter_battle_id"].is_empty(): return true
	var receipt: Variant = state[SETTLEMENT_RECEIPTS_KEY].get(visit["last_encounter_battle_id"])
	if not receipt is Dictionary or receipt.get("schema_version") != LedgerProtocol.RECEIPT_SCHEMA_VERSION: return false
	var after: Dictionary = receipt["receipt_payload"]["visit_after"]
	for key: String in ["tile_id", "location_id", "geometry_id", "geometry_hash", "encounter_cleared", "last_encounter_battle_id"]:
		if visit[key] != after[key]: return false
	return int(visit["step_ticks"]) >= int(after["step_ticks"])


static func _is_valid_escort_ledger_active(active: Dictionary, next_seq: int, state: Dictionary) -> bool:
	if not LedgerProtocol.active_diagnostic(active, next_seq, rt_battle_world_revision_hash(state)).is_empty(): return false
	var visit: Variant = state.get(ESCORT_LEDGER_VISIT_KEY)
	var setup: Dictionary = active["setup_snapshot"]
	if not visit is Dictionary or visit != setup["visit_before"] or state["player_tile"] != LedgerGeometry.TILE_ID \
			or not LedgerProtocol.visit_diagnostic(visit, true).is_empty() \
			or not RichInventory.is_valid(state.get(INVENTORY_KEY)) or not MartialRules.is_valid(state.get(MARTIAL_BUILD_KEY)):
		return false
	var build: Dictionary = setup["build_snapshot"]
	return build["inventory_hash"] == StateHash.of(state[INVENTORY_KEY]) \
		and build["martial_hash"] == StateHash.of(state[MARTIAL_BUILD_KEY]) \
		and build["selection"] == MartialRules.selection(state[MARTIAL_BUILD_KEY], state[INVENTORY_KEY]["equipped"])


static func _is_valid_escort_ledger_receipt(receipt: Dictionary, battle_id: String, next_seq: int) -> bool:
	if not LedgerProtocol.receipt_diagnostic(receipt, battle_id, next_seq).is_empty(): return false
	var p: Dictionary = receipt["receipt_payload"]
	var o: Dictionary = p["outcome"]
	var player: Dictionary = p["player"]
	var expected_cap: int = player["hp_max_before"]
	if player["downed_tick"] >= 0: expected_cap -= collapse_bruise(player["hp_before"] - player["hp_after"], expected_cap)
	if player["hp_max_after"] != expected_cap: return false
	var expected: Dictionary = p["record_before"].duplicate(true)
	var result: String = o["world_result"]
	if result == "win":
		if expected["wins"] == INT64_MAX: return false
		expected["wins"] += 1
	elif result == "lose":
		if expected["losses"] == INT64_MAX or expected["loss_streak"] == INT64_MAX: return false
		expected["losses"] += 1
	expected["loss_streak"] = int(expected["loss_streak"]) + 1 if result == "lose" else 0
	for id: String in o["downed_enemy_ids"]:
		var character: String = LedgerProtocol.PARTICIPANT_MAP[id]
		if int(expected["defeated"].get(character, 0)) == INT64_MAX: return false
		expected["defeated"][character] = int(expected["defeated"].get(character, 0)) + 1
	return expected == p["record_after"] and _is_valid_ordinary_inventory_grant(p["inventory_grant"],
		p["loot_report"], o["reward_snapshot"], battle_id, LedgerProtocol.TRIGGER_ID)


static func _is_valid_bamboo_active(active: Dictionary, next_seq: int, state: Dictionary) -> bool:
	if not BambooProtocol.active_diagnostic(active, next_seq, rt_battle_world_revision_hash(state)).is_empty(): return false
	var visit: Variant = state.get(BAMBOO_FIELD_VISIT_KEY)
	var setup: Dictionary = active["setup_snapshot"]
	if not visit is Dictionary or visit != setup["visit_before"] or state["player_tile"] != BambooFieldSource.TILE_ID \
			or not BambooProtocol.visit_diagnostic(visit, true).is_empty() \
			or not RichInventory.is_valid(state.get(INVENTORY_KEY)) or not MartialRules.is_valid(state.get(MARTIAL_BUILD_KEY)):
		return false
	var build: Dictionary = setup["build_snapshot"]
	return build["inventory_hash"] == StateHash.of(state[INVENTORY_KEY]) \
		and build["martial_hash"] == StateHash.of(state[MARTIAL_BUILD_KEY]) \
		and build["selection"] == MartialRules.selection(state[MARTIAL_BUILD_KEY], state[INVENTORY_KEY]["equipped"])


static func _is_valid_bamboo_receipt(receipt: Dictionary, battle_id: String, next_seq: int) -> bool:
	if not BambooProtocol.receipt_diagnostic(receipt, battle_id, next_seq).is_empty(): return false
	var p: Dictionary = receipt["receipt_payload"]
	var o: Dictionary = p["outcome"]
	var player: Dictionary = p["player"]
	var expected_cap: int = player["hp_max_before"]
	if player["downed_tick"] >= 0: expected_cap -= collapse_bruise(player["hp_before"] - player["hp_after"], expected_cap)
	if player["hp_max_after"] != expected_cap: return false
	var expected: Dictionary = p["record_before"].duplicate(true)
	var result: String = o["world_result"]
	if result == "win":
		if expected["wins"] == INT64_MAX: return false
		expected["wins"] += 1
	elif result == "lose":
		if expected["losses"] == INT64_MAX or expected["loss_streak"] == INT64_MAX: return false
		expected["losses"] += 1
	expected["loss_streak"] = int(expected["loss_streak"]) + 1 if result == "lose" else 0
	for id: String in o["downed_enemy_ids"]:
		var character: String = BambooProtocol.PARTICIPANT_MAP[id]
		if int(expected["defeated"].get(character, 0)) == INT64_MAX: return false
		expected["defeated"][character] = int(expected["defeated"].get(character, 0)) + 1
	return expected == p["record_after"] and _is_valid_ordinary_inventory_grant(p["inventory_grant"],
		p["loot_report"], o["reward_snapshot"], battle_id, BambooProtocol.TRIGGER_ID)


static func escort_ledger_manual_claimed(state: Dictionary) -> bool:
	return is_valid(state) and bool(state.get(ESCORT_LEDGER_PROGRESS_KEY, {}).get("manual_claimed", false))


static func _escort_ledger_progress_valid(value: Variant) -> bool:
	return value is Dictionary and _has_rt_keys(value, ["schema_version", "manual_claimed"]) \
		and typeof(value["schema_version"]) == TYPE_INT and value["schema_version"] == 1 \
		and typeof(value["manual_claimed"]) == TYPE_BOOL


static func plan_claim_escort_ledger_manual(state: Dictionary, catalog: Dictionary) -> Dictionary:
	var gate := _rich_plan_gate(state, catalog)
	if not gate["ok"]: return gate
	var visit: Dictionary = state.get(ESCORT_LEDGER_VISIT_KEY, {})
	if visit.is_empty() or not visit["encounter_cleared"] or visit["last_encounter_battle_id"].is_empty() \
			or escort_ledger_manual_claimed(state) or not can_act(state): return _civil_failed("ledger manual requires an able cleared actual room and unclaimed discovery")
	var adjacent := false
	var geometry := LedgerGeometry.definition()
	for desk: Array in LedgerGeometry.LEDGER_DESKS:
		if absi(int(visit["cell"][0]) - int(desk[0])) + absi(int(visit["cell"][1]) - int(desk[1])) == 1 \
				and visit["height"] == geometry["elevation"]["height_rows"][desk[1]][desk[0]]: adjacent = true
	if not adjacent: return _civil_failed("ledger manual requires same-height cardinal adjacency to the authored desk")
	var actual := RichCatalogV2.load_v2()
	if not actual.get("ok", false) or catalog.get("content_hash") != actual["content_hash"] \
			or RichCatalogV2.study_profile(catalog, ESCORT_LEDGER_MANUAL_ID).is_empty(): return _civil_failed("ledger manual catalogV2 source differs")
	var grant := RichLedger.plan_grant(state[INVENTORY_KEY], [{"definition_id": ESCORT_LEDGER_MANUAL_ID, "quantity": 1, "fixed_option_id": ""}],
		{"kind": "scavenge", "source_id": LedgerGeometry.GEOMETRY_ID, "transaction_id": "escort.ledger.manual.v1"}, actual["item_defs"], actual["affix_defs"])
	if not grant.get("ok", false): return _civil_failed(String(grant.get("diagnostic", "ledger manual grant refused")))
	var progress := {"schema_version": 1, "manual_claimed": true}
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(state, [], [
		{"target_path": "", "key": INVENTORY_KEY, "expected": state[INVENTORY_KEY], "value": grant["inventory_after"]},
		{"target_path": "", "key": ESCORT_LEDGER_PROGRESS_KEY, "expected": state.get(ESCORT_LEDGER_PROGRESS_KEY, null), "value": progress}])
	if not candidate is Dictionary or not is_valid(candidate): return _civil_failed("ledger manual complete candidate is invalid")
	return {"ok": true, "schema_version": 1, "pre_state_hash": StateHash.of(state), "candidate_state": candidate,
		"receipt": grant["receipt"].duplicate(true), "diagnostic": ""}


static func _plan_study_escort_ledger_manual(state: Dictionary, catalog: Dictionary, martial_catalog: Dictionary) -> Dictionary:
	var gate := _rich_plan_gate(state, catalog)
	if not gate["ok"]: return gate
	var actual := RichCatalogV2.load_v2()
	var actual_martial := MartialCatalog.load_v2()
	if not actual.get("ok", false) or not actual_martial.get("ok", false) \
			or catalog.get("content_hash") != actual["content_hash"] \
			or martial_catalog.get("content_hash") != actual_martial["content_hash"] \
			or MartialCatalog.lightness_profile(martial_catalog, ESCORT_LEDGER_SKILL_ID) != MartialCatalog.lightness_profile(actual_martial, ESCORT_LEDGER_SKILL_ID):
		return _civil_failed("ledger manual study requires its actual V2 catalogs")
	var studied := InventoryStudyV2.plan_study_once(state[INVENTORY_KEY], ESCORT_LEDGER_MANUAL_ID, actual)
	if not studied.get("ok", false): return _civil_failed(String(studied.get("diagnostic", "ledger manual study refused")))
	return _compose_rich_plan(state, {"ok": true, "build_after": state[MARTIAL_BUILD_KEY].duplicate(true),
		"receipt": studied["receipt"]}, studied["inventory_after"])


# ---------- Save21: concrete Lu Qing finite assignment ----------

static func lu_qing_companion_facts(state: Dictionary, geometry: Dictionary = {}) -> Dictionary:
	if not is_valid(state): return {}
	if not state.has(COMPANIONS_KEY):
		if geometry.is_empty(): return {}
		var preview: Dictionary = plan_enable_lu_qing_companion(state, geometry)
		if not preview.get("ok", false): return {}
		# A source-derived preview is detached and never adopts/heals a real row.
		return lu_qing_companion_facts(preview["candidate_state"])
	var town: Dictionary = state[QINGHE_TOWN_KEY]
	var row: Dictionary = state[COMPANIONS_KEY]["lu_qing"].duplicate(true)
	var adjacent: bool = _lu_cardinal_adjacent(CivilResponseJobs.pose_address(town["player_local_pose"]), _lu_resident_address(town["life"]))
	var nonpending: bool = state[ACTIVE_BATTLE_KEY].is_empty()
	var clean: bool = state["wanted"]["wanted_tier"] == "clean" and state["wanted"]["bounty"] == 0
	row["assignment_hash"] = LuCompanion.assignment_hash(state[COMPANIONS_KEY]["lu_qing"])
	row["address"] = _lu_resident_address(town["life"])
	row["eligible"] = nonpending and state["player_tile"] == WORLD_START_TILE and can_act(state) and clean \
		and not CivilResponseJobs.has_unfinished(town["response_jobs"]) and row["phase"] == "ready" \
		and row["hp"] > 0 and adjacent and CivilLifeRules.resident_available(town["life"], LuCompanion.CHARACTER_ID)
	row["diagnostic"] = "" if row["eligible"] else "需在陆青身旁、无通缉及未结差事，且同行已就绪"
	row["rest_eligible"] = nonpending and state["player_tile"] == WORLD_START_TILE and can_act(state) \
		and row["phase"] in ["ready", "rest_required"] and row["hp"] < row["hp_max"] \
		and state[COIN_KEY] >= LU_REST_COIN_COST \
		and (not row["assignment_id"].is_empty() or state[COMPANIONS_KEY]["next_assignment_seq"] < INT64_MAX) \
		and town["player_local_pose"]["site_id"] == "qinghe.sihai_inn" \
		and CivilLifeRules.resident_present(town["life"], LuCompanion.CHARACTER_ID)
	row["rest_diagnostic"] = "" if row["rest_eligible"] else "陆青返镇受伤后，可在四海客栈付费休整"
	row["rest_coin_cost"] = LU_REST_COIN_COST
	row["rest_minutes"] = LU_REST_MINUTES
	row["rest_hp_gain"] = LU_REST_HP_GAIN
	return row


static func _lu_actual_source() -> Dictionary:
	var civilians: Dictionary = CivilianCatalog.load_catalog()
	var professions: Dictionary = ProfessionCatalog.load_catalog()
	if not civilians.get("ok", false) or not professions.get("ok", false) \
			or not civilians.get("profiles", {}).has(LuCompanion.CHARACTER_ID) \
			or not professions.get("profiles", {}).has(LuCompanion.CHARACTER_ID):
		return _civil_failed("actual Lu Qing character/profession source is unavailable")
	return {"ok": true, "profile": civilians["profiles"][LuCompanion.CHARACTER_ID],
		"profession": professions["profiles"][LuCompanion.CHARACTER_ID]}


static func plan_enable_lu_qing_companion(state: Dictionary, geometry: Dictionary) -> Dictionary:
	if not is_valid(state) or not state[ACTIVE_BATTLE_KEY].is_empty() \
			or not validate_civil_response_town(state, geometry):
		return _civil_failed("Lu assignment adoption requires the actual nonpending pursuit town")
	var town: Dictionary = state[QINGHE_TOWN_KEY]
	if town["schema_version"] in [QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]:
		return {"ok": true, "already_enabled": true, "pre_state_hash": StateHash.of(state),
			"candidate_state": state.duplicate(true), "diagnostic": ""}
	if town["schema_version"] != QINGHE_PURSUIT_SCHEMA_VERSION or state.has(COMPANIONS_KEY):
		return _civil_failed("Lu assignment adoption requires Town5 without a future child")
	var source: Dictionary = _lu_actual_source()
	if not source.get("ok", false): return source
	var child: Dictionary = LuCompanion.initial(source["profile"], source["profession"])
	var presence: Dictionary = CivilLifeRules.plan_enable_assignment_presence(town["life"], town["response_jobs"], geometry)
	if child.is_empty() or not presence.get("ok", false):
		return _civil_failed("Lu assignment presence adoption refused: " + String(presence.get("diagnostic", "")))
	var after: Dictionary = town.duplicate(true)
	after["schema_version"] = QINGHE_COMPANION_SCHEMA_VERSION
	after["life"] = presence["life"].duplicate(true)
	return _lu_candidate(state, after, child, [], {"already_enabled": false})


## The invitation is only published by Main together with accepted departure.
## A local UI proposal/cancel never invokes a save or makes a resident absent.
static func plan_start_lu_qing_assignment(state: Dictionary, geometry: Dictionary,
		expected_lu_address: Dictionary) -> Dictionary:
	var gate: Dictionary = _lu_nonpending_gate(state, geometry)
	if not gate.get("ok", false): return gate
	var town: Dictionary = state[QINGHE_TOWN_KEY]
	var child: Dictionary = state[COMPANIONS_KEY]
	var row: Dictionary = child["lu_qing"]
	if state["player_tile"] != WORLD_START_TILE or not can_act(state) \
			or state["wanted"]["wanted_tier"] != "clean" or state["wanted"]["bounty"] != 0 \
			or CivilResponseJobs.has_unfinished(town["response_jobs"]) \
			or row["phase"] != "ready" or row["hp"] <= 0 \
			or child["next_assignment_seq"] >= INT64_MAX:
		return _civil_failed("Lu departure requires an able clean town hero, no unfinished duty and a ready living Lu")
	var actual: Dictionary = _lu_actual_source()
	if not actual.get("ok", false) or not LuCompanion.source_matches(child, actual["profile"], actual["profession"]):
		return _civil_failed("Lu departure source profile/profession changed")
	var address: Dictionary = _lu_resident_address(town["life"])
	var player: Dictionary = CivilResponseJobs.pose_address(town["player_local_pose"])
	if address.is_empty() or expected_lu_address != address or not _lu_cardinal_adjacent(player, address) \
			or not CivilLifeRules.resident_available(town["life"], LuCompanion.CHARACTER_ID):
		return _civil_failed("Lu invitation requires actual same-plane cardinal adjacency to the current resident")
	var id: String = LuCompanion.assignment_id(child["next_assignment_seq"])
	var away: Dictionary = CivilLifeRules.plan_away(town["life"], town["response_jobs"], LuCompanion.CHARACTER_ID, id, geometry)
	if not away.get("ok", false): return _civil_failed(String(away.get("diagnostic", "Lu departure refused")))
	var after_town: Dictionary = town.duplicate(true)
	after_town["life"] = away["life"].duplicate(true)
	var after: Dictionary = child.duplicate(true)
	after["next_assignment_seq"] += 1
	after["lu_qing"]["assignment_id"] = id
	after["lu_qing"]["phase"] = "accompanying"
	return _lu_candidate(state, after_town, after, [], {"assignment_id": id,
		"assignment_hash": LuCompanion.assignment_hash(after["lu_qing"])})


## Actual Town arrival is a source pose from Main, never a renderer position.
## It does not reuse invitation wanted/duty restrictions or grant healing.
static func plan_return_lu_qing_assignment(state: Dictionary, geometry: Dictionary,
		player_pose: Dictionary, expected_assignment_id: String) -> Dictionary:
	var gate: Dictionary = _lu_nonpending_gate(state, geometry)
	if not gate.get("ok", false): return gate
	var town: Dictionary = state[QINGHE_TOWN_KEY]
	var child: Dictionary = state[COMPANIONS_KEY]
	var row: Dictionary = child["lu_qing"]
	if state["player_tile"] != WORLD_START_TILE or row["phase"] not in ["accompanying", "return_required"] \
			or row["assignment_id"] != expected_assignment_id \
			or not CivilResponseJobs.pose_valid(player_pose, CivilLifeRules.compile_source(geometry)):
		return _civil_failed("Lu return requires actual Qinghe arrival, the same away assignment and a valid source pose")
	var recovering: bool = row["hp"] < row["hp_max"]
	var returned: Dictionary = CivilLifeRules.plan_return(town["life"], town["response_jobs"],
		LuCompanion.CHARACTER_ID, expected_assignment_id, player_pose, geometry, recovering)
	if not returned.get("ok", false): return _civil_failed(String(returned.get("diagnostic", "Lu return refused")))
	var after_town: Dictionary = town.duplicate(true)
	after_town["life"] = returned["life"].duplicate(true)
	after_town["player_local_pose"] = player_pose.duplicate(true)
	var after: Dictionary = child.duplicate(true)
	after["lu_qing"]["phase"] = "rest_required" if recovering else "ready"
	return _lu_candidate(state, after_town, after, [], {"assignment_id": expected_assignment_id,
		"hp_before": row["hp"], "hp_after": row["hp"], "recovering": recovering})


## Dedicated owned service: no hero HP eligibility, no automatic/full heal.
## All 480 real civil minutes, money, body hold/release and +30 HP are one image.
static func plan_rest_lu_qing(state: Dictionary, geometry: Dictionary,
		working_rng: RngService) -> Dictionary:
	var gate: Dictionary = _lu_nonpending_gate(state, geometry)
	if not gate.get("ok", false): return gate
	var town: Dictionary = state[QINGHE_TOWN_KEY]
	var child: Dictionary = state[COMPANIONS_KEY]
	var row: Dictionary = child["lu_qing"]
	if state["player_tile"] != WORLD_START_TILE or not can_act(state) \
			or row["phase"] not in ["ready", "rest_required"] or row["hp"] >= row["hp_max"] \
			or state[COIN_KEY] < LU_REST_COIN_COST \
			or town["player_local_pose"]["site_id"] != "qinghe.sihai_inn":
		return _civil_failed("Lu rest requires his injured returned body, the actual inn service and five coin")
	var held: Dictionary = state
	var recovery_id: String = row["assignment_id"]
	var episode_created: bool = false
	if row["phase"] == "ready":
		var held_child: Dictionary = child.duplicate(true)
		if recovery_id.is_empty():
			if child["next_assignment_seq"] == INT64_MAX: return _civil_failed("Lu paid recovery episode cannot advance")
			recovery_id = LuCompanion.assignment_id(child["next_assignment_seq"])
			held_child["next_assignment_seq"] += 1
			held_child["lu_qing"]["assignment_id"] = recovery_id
			episode_created = true
		var hold: Dictionary = CivilLifeRules.plan_begin_recovery(town["life"], town["response_jobs"],
			LuCompanion.CHARACTER_ID, recovery_id, geometry)
		if not hold.get("ok", false): return _civil_failed(String(hold.get("diagnostic", "Lu rest hold refused")))
		var held_town: Dictionary = town.duplicate(true)
		held_town["life"] = hold["life"].duplicate(true)
		held_child["lu_qing"]["phase"] = "rest_required"
		var hold_plan: Dictionary = _lu_candidate(state, held_town, held_child)
		if not hold_plan.get("ok", false): return hold_plan
		held = hold_plan["candidate_state"]
	var timed: Dictionary = plan_advance_civil_time(held, LU_REST_MINUTES, geometry, working_rng, held[QINGHE_TOWN_KEY]["player_local_pose"])
	if not timed.get("ok", false): return timed
	var clocked: Dictionary = timed["candidate_state"]
	var current_town: Dictionary = clocked[QINGHE_TOWN_KEY]
	var release: Dictionary = CivilLifeRules.plan_release_recovery(current_town["life"], current_town["response_jobs"],
		LuCompanion.CHARACTER_ID, recovery_id, geometry)
	if not release.get("ok", false): return _civil_failed(String(release.get("diagnostic", "Lu rest release refused")))
	var next_town: Dictionary = current_town.duplicate(true)
	next_town["life"] = release["life"].duplicate(true)
	var after: Dictionary = clocked[COMPANIONS_KEY].duplicate(true)
	after["lu_qing"]["hp"] = mini(int(row["hp"]) + LU_REST_HP_GAIN, int(row["hp_max"]))
	after["lu_qing"]["phase"] = "ready"
	var paid: Array = [WorldDelta.from_dict({"target_path": COIN_KEY, "op": "set",
		"value": int(state[COIN_KEY]) - LU_REST_COIN_COST, "source_system": SOURCE, "reason": "lu_qing_paid_recovery"})]
	var completed: Dictionary = _lu_candidate(clocked, next_town, after, paid)
	if not completed.get("ok", false): return completed
	completed["pre_state_hash"] = StateHash.of(state)
	completed["recovery_episode_created"] = episode_created
	completed["minutes"] = LU_REST_MINUTES
	completed["hp_before"] = row["hp"]
	completed["hp_after"] = after["lu_qing"]["hp"]
	completed["coin_before"] = state[COIN_KEY]
	completed["coin_after"] = completed["candidate_state"][COIN_KEY]
	completed["rng_cursors_after"] = timed["rng_cursors_after"].duplicate(true)
	completed["events"] = timed["events"].duplicate(true)
	return completed


static func _lu_nonpending_gate(state: Dictionary, geometry: Dictionary) -> Dictionary:
	if not is_valid(state) or not state[ACTIVE_BATTLE_KEY].is_empty() \
			or not state.has(COMPANIONS_KEY) or state[QINGHE_TOWN_KEY]["schema_version"] not in [QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION] \
			or not validate_civil_response_town(state, geometry):
		return _civil_failed("Lu assignment requires its valid nonpending Town6/Life4 source")
	return {"ok": true}


static func _lu_resident_address(life: Dictionary) -> Dictionary:
	for row: Dictionary in life["residents"]:
		if row["id"] == LuCompanion.CHARACTER_ID:
			return {"site_id": row["site_id"], "floor_id": row["floor_id"], "cell": row["cell"].duplicate()}
	return {}


static func _lu_cardinal_adjacent(a: Dictionary, b: Dictionary) -> bool:
	return a.get("site_id") == b.get("site_id") and a.get("floor_id") == b.get("floor_id") \
		and a.get("cell") is Array and b.get("cell") is Array \
		and absi(int(a["cell"][0]) - int(b["cell"][0])) + absi(int(a["cell"][1]) - int(b["cell"][1])) == 1


static func _lu_candidate(state: Dictionary, town_after: Dictionary, child_after: Dictionary,
		deltas: Array = [], extra: Dictionary = {}) -> Dictionary:
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(state, deltas, [
		{"target_path": "", "key": QINGHE_TOWN_KEY, "expected": state[QINGHE_TOWN_KEY], "value": town_after},
		{"target_path": "", "key": COMPANIONS_KEY, "expected": state.get(COMPANIONS_KEY), "value": child_after}])
	if not candidate is Dictionary or not is_valid(candidate): return _civil_failed("Lu assignment complete reducer image is invalid")
	var result := {"ok": true, "pre_state_hash": StateHash.of(state), "candidate_state": candidate, "diagnostic": ""}
	result.merge(extra, false)
	return result


static func _lu_companion_world_valid(state: Dictionary) -> bool:
	var town: Dictionary = state[QINGHE_TOWN_KEY]
	if not state.has(COMPANIONS_KEY): return town["schema_version"] not in [QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]
	var child: Variant = state[COMPANIONS_KEY]
	if not LuCompanion.is_valid(child) or town["schema_version"] not in [QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]: return false
	var row: Dictionary = child["lu_qing"]
	var assignments: Dictionary = town["life"]["assignments"]
	var presence: Dictionary = assignments.get(LuCompanion.CHARACTER_ID, {})
	if row["phase"] == "ready":
		if not presence.is_empty(): return false
	else:
		if presence.get("assignment_id") != row["assignment_id"] \
				or presence.get("presence") != ("recovering" if row["phase"] == "rest_required" else "away"): return false
	if not row["last_battle_id"].is_empty():
		var receipts: Variant = state.get(SETTLEMENT_RECEIPTS_KEY)
		if not receipts is Dictionary: return false
		var receipt: Variant = receipts.get(row["last_battle_id"])
		if not receipt is Dictionary or receipt.get("schema_version") not in [10, 11, 12]: return false
	return true


## SourceV5 supplies exact replayed Lu resources plus its already-authorized Town
## pose plan. This returns two child transitions for one final reducer/CAS; an
## invalid pending World with partially changed resources is never published.
static func plan_lu_qing_local_terminal_resources(state: Dictionary, geometry: Dictionary,
		dto: Dictionary, town_after: Dictionary) -> Dictionary:
	if not is_valid(state) or not _has_rt_keys(dto, ["schema_version", "battle_id", "setup_hash", "checkpoint_state_hash",
			"lu_actor_id", "hp", "hp_max", "qi", "qi_max", "downed_tick"]) \
			or typeof(dto["schema_version"]) != TYPE_INT or dto["schema_version"] != 1 \
			or not _is_sha256_hex(dto["checkpoint_state_hash"]): return _civil_failed("persistent Lu terminal resource DTO differs")
	var active: Dictionary = state[ACTIVE_BATTLE_KEY]
	if active.get("schema_version") not in [PersistentCivilianProtocol.ACTIVE_SCHEMA_VERSION, InjuryCivilianProtocol.ACTIVE_SCHEMA_VERSION] \
			or dto["battle_id"] != active["battle_id"] or dto["setup_hash"] != active["setup_hash"] \
			or typeof(dto["lu_actor_id"]) != TYPE_STRING or active["participant_map"].get(dto["lu_actor_id"]) != LuCompanion.CHARACTER_ID:
		return _civil_failed("persistent Lu terminal identity differs")
	for key: String in ["hp", "hp_max", "qi", "qi_max", "downed_tick"]:
		if typeof(dto[key]) != TYPE_INT: return _civil_failed("persistent Lu resources must be exact integers")
	if dto["hp_max"] != 96 or dto["qi_max"] != 0 or dto["qi"] != 0 or dto["hp"] < 0 or dto["hp"] > 96 \
			or dto["downed_tick"] < -1 or (dto["hp"] == 0) != (dto["downed_tick"] >= 0):
		return _civil_failed("persistent Lu resource caps/downing differ")
	var commit: Dictionary = active["last_checkpoint_commit"]
	if not commit.is_empty() and commit.get("verified_state_hash") != dto["checkpoint_state_hash"]:
		return _civil_failed("persistent Lu terminal checkpoint differs from saved replay")
	if not _is_valid_qinghe_town(town_after, state["current_day"]) \
			or town_after["schema_version"] not in [QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION] \
			or not CivilLifeRules.validate_response_source(town_after["life"], town_after["response_jobs"], geometry):
		return _civil_failed("persistent Lu terminal Town continuation differs")
	var before: Dictionary = state[COMPANIONS_KEY]
	var child: Dictionary = before.duplicate(true)
	var row: Dictionary = child["lu_qing"]
	if row["phase"] != "ready": return _civil_failed("persistent Lu actor was not available at the source opening")
	row["hp"] = dto["hp"]
	row["qi"] = dto["qi"]
	row["last_battle_id"] = dto["battle_id"]
	var returned: Dictionary = town_after.duplicate(true)
	var events: Array = []
	if dto["hp"] == 0:
		# First unassigned downing opens a recovery episode, not an invitation or
		# departure. Positive-HP local injuries retain the unassigned ready state.
		if row["assignment_id"].is_empty():
			if child["next_assignment_seq"] == INT64_MAX: return _civil_failed("Lu recovery episode sequence cannot advance")
			row["assignment_id"] = LuCompanion.assignment_id(child["next_assignment_seq"])
			child["next_assignment_seq"] += 1
		var recovery: Dictionary = CivilLifeRules.plan_begin_recovery(returned["life"], returned["response_jobs"],
			LuCompanion.CHARACTER_ID, row["assignment_id"], geometry)
		if not recovery.get("ok", false): return recovery
		returned["life"] = recovery["life"]
		events = recovery["events"]
		row["phase"] = "rest_required"
	if not LuCompanion.is_valid(child): return _civil_failed("persistent Lu child resource transition differs")
	return {"ok": true, "pre_state_hash": StateHash.of(state), "companions_before": before.duplicate(true),
		"companions_after": child, "town_before": state[QINGHE_TOWN_KEY].duplicate(true), "town_after": returned,
		"resource_transition_kind": "town_recovery_episode" if dto["hp"] == 0 else "town_resource_consumption",
		"events": events, "diagnostic": ""}


## Seven-person resource boundary after the game owner has replayed the saved
## terminal and rebased its actual bodies. No partial World is published here.
static func plan_civilian_injury_terminal_resources(state: Dictionary, geometry: Dictionary,
		dto: Dictionary, town_after: Dictionary, local_export: Dictionary) -> Dictionary:
	if not is_valid(state) or not validate_resident_injury_town(state, geometry) \
			or not _has_rt_keys(dto, ["schema_version", "battle_id", "setup_hash", "checkpoint_state_hash", "residents"]) \
			or typeof(dto["schema_version"]) != TYPE_INT or dto["schema_version"] != 1 \
			or not _is_sha256_hex(dto["checkpoint_state_hash"]) or not dto["residents"] is Dictionary:
		return _civil_failed("resident terminal resource DTO/source differs")
	var active: Dictionary = state[ACTIVE_BATTLE_KEY]
	if active.get("schema_version") != InjuryCivilianProtocol.ACTIVE_SCHEMA_VERSION \
			or dto["battle_id"] != active["battle_id"] or dto["setup_hash"] != active["setup_hash"] \
			or dto["residents"].size() != active["participant_map"].size() - 1 \
			or not _is_valid_qinghe_town(town_after, state["current_day"]) \
			or town_after["schema_version"] != QINGHE_RESIDENT_SCHEMA_VERSION \
			or local_export.get("battle_id") != active["battle_id"] \
			or local_export.get("setup_hash") != active["setup_hash"] \
			or local_export.get("actor_map") != active["participant_map"] \
			or local_export.get("player_pose") != town_after["player_local_pose"]:
		return _civil_failed("resident terminal active identity or continuation differs")
	var commit: Dictionary = active["last_checkpoint_commit"]
	if not commit.is_empty() and commit.get("verified_state_hash") != dto["checkpoint_state_hash"]:
		return _civil_failed("resident terminal checkpoint differs from saved replay")
	var endpoints: Dictionary = {}
	for role: Variant in dto["residents"]:
		var row: Variant = dto["residents"][role]
		if not role is String or role == "player" or not row is Dictionary \
				or not _has_rt_keys(row, ["id", "character_id", "hp", "hp_max", "qi", "qi_max", "downed_tick"]) \
				or row["id"] != role or row["character_id"] != active["participant_map"].get(role):
			return _civil_failed("resident terminal actor identity differs")
		var id: String = row["character_id"]
		if id == LuCompanion.CHARACTER_ID: continue
		if not ResidentResources.NPC_IDS.has(id) or endpoints.has(id):
			return _civil_failed("resident terminal has unknown or duplicate person")
		var endpoint := {}
		for key: String in ["hp", "hp_max", "qi", "qi_max", "downed_tick"]: endpoint[key] = row[key]
		endpoints[id] = endpoint
	var before: Dictionary = state[RESIDENT_RESOURCES_KEY]
	var recoveries_before: Dictionary = state[QINGHE_TOWN_KEY]["life"]["recoveries"]
	var planned: Dictionary = ResidentResources.plan_terminal(before, recoveries_before, endpoints, active["battle_id"])
	if not planned.get("ok", false): return planned
	var life_plan: Dictionary = CivilLifeRules.plan_resident_recovery_on_rebased(town_after["life"],
		town_after["response_jobs"], local_export, planned["resources"], planned["recoveries"], geometry)
	if not life_plan.get("ok", false): return life_plan
	var returned: Dictionary = town_after.duplicate(true)
	for key: String in ["life", "response_jobs", "player_local_pose"]: returned[key] = life_plan[key]
	return {"ok": true, "pre_state_hash": StateHash.of(state), "town_after": returned,
		"resident_resources_before": before.duplicate(true), "resident_resources_after": planned["resources"],
		"recoveries_before": recoveries_before.duplicate(true), "recoveries_after": planned["recoveries"],
		"resource_transition_kind": "none" if endpoints.is_empty() else "terminal_resources",
		"events": planned["events"] + life_plan["events"], "diagnostic": ""}


## Full group resource boundary. Source/replay authorization remains the game
## owner's duty. This validates five actual actors before projecting the hero
## and three enemies into the unchanged public single-hero ordinary API.
static func ordinary_companion_outcome_plan(state: Dictionary, dto: Dictionary) -> Dictionary:
	if not is_valid(state) or not _has_rt_keys(dto, ["schema_version", "battle_id", "result", "units", "casualties"]) \
			or typeof(dto["schema_version"]) != TYPE_INT or dto["schema_version"] != 1 \
			or not dto["result"] in ["win", "lose", "draw", "timeout", "escape"] \
			or not dto["units"] is Array or dto["units"].size() != 5 \
			or not dto["casualties"] is Dictionary or not _has_rt_keys(dto["casualties"], ["enemy"]) \
			or not dto["casualties"]["enemy"] is Array:
		return _civil_failed("group consequence requires its exact five-actor DTO")
	var active: Dictionary = state[ACTIVE_BATTLE_KEY]
	if active.get("schema_version") != CompanionProtocol.ACTIVE_SCHEMA_VERSION or dto["battle_id"] != active["battle_id"]:
		return _civil_failed("group consequence battle identity differs")
	var opening: Dictionary = {}
	for value: Dictionary in active["setup_snapshot"]["scenario"]["units"]: opening[value["unit_id"]] = value
	var actual: Dictionary = {}
	var dead: Array = []
	var projected_units: Array = []
	for index in CompanionProtocol.ACTOR_IDS.size():
		var id: String = CompanionProtocol.ACTOR_IDS[index]
		var value: Variant = dto["units"][index]
		if not value is Dictionary or not _has_rt_keys(value, ["id", "character_id", "side", "hp", "qi", "hp_max", "qi_max", "downed_tick", "is_escaped"]):
			return _civil_failed("group resource row grammar differs")
		var row: Dictionary = value
		if row["id"] != id or row["character_id"] != CompanionProtocol.PARTICIPANT_MAP[id] \
				or row["side"] != ("player" if id in ["player", "lu_qing"] else "enemy") \
				or typeof(row["is_escaped"]) != TYPE_BOOL:
			return _civil_failed("group resource actor identity/side differs")
		for key: String in ["hp", "qi", "hp_max", "qi_max", "downed_tick"]:
			if typeof(row[key]) != TYPE_INT: return _civil_failed("group resources must be exact integers")
		var stats: Dictionary = opening[id]["stats"]
		if row["hp_max"] != stats["hp_max"] or row["qi_max"] != stats["qi_max"] \
				or row["hp"] < 0 or row["hp"] > row["hp_max"] or row["qi"] < 0 or row["qi"] > row["qi_max"] \
				or row["downed_tick"] < -1 or (row["hp"] == 0) != (row["downed_tick"] >= 0) \
				or (row["is_escaped"] and (row["hp"] == 0 or row["side"] != "player")):
			return _civil_failed("group resource cap/downing/escape differs")
		actual[id] = row
		if CompanionProtocol.ENEMY_IDS.has(id) and row["hp"] == 0: dead.append(id)
		if id == "lu_qing": continue
		# This is a documented ordinary COST projection, not terminal evidence.
		# Healing may put actual terminal HP above entry. The old no-heal API sees
		# min(entry,terminal); its exact HP delta is replaced below after the
		# ordinary collapse/result cap has been computed through that public API.
		var cost_hp: int = mini(player_hp(state), int(row["hp"])) if id == "player" else int(row["hp"])
		projected_units.append({"id": id, "character_id": row["character_id"], "side": row["side"],
			"hp": cost_hp, "hp_lost": maxi(int(stats["hp"]) - cost_hp, 0)})
	if dead != dto["casualties"]["enemy"]: return _civil_failed("group casualties differ from actual enemy downings")
	var lu_before: Dictionary = state[COMPANIONS_KEY]["lu_qing"]
	if lu_before["phase"] != "accompanying" or opening["lu_qing"]["stats"]["hp"] != lu_before["hp"] \
			or opening["lu_qing"]["stats"]["qi"] != lu_before["qi"] \
			or opening["player"]["stats"]["hp"] != player_hp(state) \
			or opening["player"]["stats"]["qi"] != state["player"][PLAYER_CURRENT_QI_KEY]:
		return _civil_failed("group entry resources differ from their owning World")
	if dto["result"] == "escape" and (not actual["player"]["is_escaped"] \
			or (actual["lu_qing"]["hp"] > 0 and not actual["lu_qing"]["is_escaped"])):
		return _civil_failed("group retreat requires the actual hero and every living companion escaped")
	var deltas: Array = []
	if dto["result"] == "escape":
		# Escape is a distinct owned result: no win/loss increment or loot. Its
		# documented record meaning resets streak while keeping factual downings.
		deltas.append(_lu_delta("record.loss_streak", "set", 0, "group_escape"))
		var record: Dictionary = battle_record(state)
		for id: String in dead:
			var cid: String = CompanionProtocol.PARTICIPANT_MAP[id]
			var before: int = int(record["defeated"].get(cid, 0))
			if before == INT64_MAX: return _civil_failed("group casualty count would overflow")
			deltas.append(_lu_delta(WorldDelta.join_segments([RECORD_KEY, "defeated", cid]), "set", before + 1, "group_escape"))
	else:
		var ordinary: Variant = ordinary_battle_outcome_deltas(state, {"schema_version": 1,
			"result": dto["result"], "units": projected_units, "casualties": {"enemy": dead.duplicate()}})
		if not ordinary is Array: return _civil_failed("public ordinary group cost projection refused")
		for delta: WorldDelta in ordinary:
			if delta.target_path != "player.stats.hp": deltas.append(delta)
	var cost_image: Variant = Reducer.apply(state, deltas)
	if not cost_image is Dictionary or actual["player"]["hp"] > player_hp_max(cost_image):
		return _civil_failed("actual healed terminal HP exceeds the ordinary resulting cap")
	deltas.append(_lu_delta("player.stats.hp", "set", actual["player"]["hp"], "group_actual_terminal_hp"))
	deltas.append(_lu_delta("player.current_qi", "set", actual["player"]["qi"], "group_actual_terminal_qi"))
	var after: Dictionary = state[COMPANIONS_KEY].duplicate(true)
	after["lu_qing"]["hp"] = actual["lu_qing"]["hp"]
	after["lu_qing"]["qi"] = actual["lu_qing"]["qi"]
	after["lu_qing"]["phase"] = "return_required" if actual["lu_qing"]["hp"] == 0 else "accompanying"
	after["lu_qing"]["last_battle_id"] = dto["battle_id"]
	var resource_image: Variant = Reducer.apply(state, deltas)
	if not resource_image is Dictionary or not LuCompanion.is_valid(after): return _civil_failed("group resource arithmetic refused")
	return {"ok": true, "pre_state_hash": StateHash.of(state), "deltas": deltas,
		"companions_before": state[COMPANIONS_KEY].duplicate(true), "companions_after": after,
		"record_before": battle_record(state), "record_after": battle_record(resource_image),
		"diagnostic": ""}


static func _is_valid_companion_active(active: Dictionary, next_seq: int, state: Dictionary) -> bool:
	if not CompanionProtocol.active_diagnostic(active, next_seq, rt_battle_world_revision_hash(state)).is_empty() \
			or not state.has(COMPANIONS_KEY) or not state.has(MASS_GRAVE_COMPANION_VISIT_KEY): return false
	var setup: Dictionary = active["setup_snapshot"]
	if setup["visit_before"] != state[MASS_GRAVE_COMPANION_VISIT_KEY] \
			or setup["companion_before"] != state[COMPANIONS_KEY]["lu_qing"] \
			or setup["assignment_hash"] != LuCompanion.assignment_hash(state[COMPANIONS_KEY]["lu_qing"]) \
			or state[COMPANIONS_KEY]["lu_qing"]["phase"] != "accompanying" \
			or state["player_tile"] != CompanionGeometry.TILE_ID \
			or not RichInventory.is_valid(state.get(INVENTORY_KEY)) or not MartialRules.is_valid(state.get(MARTIAL_BUILD_KEY)): return false
	var seen: Array = []
	for unit: Variant in setup["scenario"]["units"]:
		if not unit is Dictionary or not unit.get("stats") is Dictionary: return false
		var stats: Dictionary = unit["stats"]
		for key: String in ["hp", "hp_max", "qi", "qi_max", "poise", "poise_max", "attack", "defense", "speed", "evasion"]:
			if typeof(stats.get(key)) != TYPE_INT: return false
		if stats["hp"] < 1 or stats["hp"] > stats["hp_max"] or stats["qi"] < 0 or stats["qi"] > stats["qi_max"]: return false
		var id: String = unit["unit_id"]
		if seen.has(id): return false
		seen.append(id)
		if id == "player" and (stats["hp"] != player_hp(state) or stats["hp_max"] != player_hp_max(state) \
			or stats["qi"] != state["player"][PLAYER_CURRENT_QI_KEY] or stats["qi_max"] != state["player"]["stats"]["inner"]): return false
		if id == "lu_qing" and (stats["hp"] != state[COMPANIONS_KEY]["lu_qing"]["hp"] or stats["hp_max"] != 96 or stats["qi"] != 0 or stats["qi_max"] != 0): return false
		if CompanionProtocol.ENEMY_IDS.has(id) and (stats["hp"] != CompanionProtocol.ENEMY_HP[id] \
			or stats["hp_max"] != CompanionProtocol.ENEMY_HP[id] or stats["qi"] != CompanionProtocol.ENEMY_QI[id] or stats["qi_max"] != CompanionProtocol.ENEMY_QI[id]): return false
	var build: Dictionary = setup["build_snapshot"]
	return build.get("inventory_hash") == StateHash.of(state[INVENTORY_KEY]) \
		and build.get("martial_hash") == StateHash.of(state[MARTIAL_BUILD_KEY]) \
		and build.get("selection") == MartialRules.selection(state[MARTIAL_BUILD_KEY], state[INVENTORY_KEY]["equipped"])


## Standalone historical receipt arithmetic, without World/source recursion.
## Shape/provenance do not replay a battle; Tx separately supplies that authority.
static func companion_receipt_costs_valid(receipt: Dictionary) -> bool:
	var p: Variant = receipt.get("receipt_payload")
	if not p is Dictionary or not p.get("outcome") is Dictionary: return false
	var o: Dictionary = p["outcome"]
	if not CompanionProtocol.outcome_diagnostic(o).is_empty(): return false
	var player: Variant = p.get("player")
	if not player is Dictionary or not _has_rt_keys(player, ["hp_before", "hp_after", "hp_max_before", "hp_max_after", "qi_before", "qi_after", "qi_max", "downed_tick"]): return false
	for key: String in player:
		if typeof(player[key]) != TYPE_INT: return false
	var entry: Dictionary = o["entry_resources"]["player"]
	var terminal: Dictionary = o["actor_endpoints"]["player"]
	if player["hp_before"] != entry["hp"] or player["hp_max_before"] != entry["hp_max"] \
			or player["qi_before"] != entry["qi"] or player["qi_max"] != entry["qi_max"] \
			or player["hp_after"] != terminal["hp"] or player["qi_after"] != terminal["qi"] \
			or player["downed_tick"] != terminal["downed_tick"]: return false
	var expected_cap: int = player["hp_max_before"]
	if terminal["hp"] == 0:
		expected_cap -= collapse_bruise(int(player["hp_before"]), expected_cap)
	if player["hp_max_after"] != expected_cap or terminal["hp"] > expected_cap: return false
	var before: Variant = p.get("companion_before")
	var after: Variant = p.get("companion_after")
	if not LuCompanion.row_valid(before) or not LuCompanion.row_valid(after) \
			or before["phase"] != "accompanying" or before["assignment_id"] != o["assignment_id"] \
			or LuCompanion.assignment_hash(before) != o["assignment_hash"]: return false
	var lu_entry: Dictionary = o["entry_resources"]["lu_qing"]
	var lu_final: Dictionary = o["actor_endpoints"]["lu_qing"]
	for key: String in ["hp", "hp_max", "qi", "qi_max"]:
		if before[key] != lu_entry[key]: return false
	var expected_lu: Dictionary = before.duplicate(true)
	expected_lu["hp"] = lu_final["hp"]
	expected_lu["qi"] = lu_final["qi"]
	expected_lu["phase"] = "return_required" if lu_final["hp"] == 0 else "accompanying"
	expected_lu["last_battle_id"] = o["battle_id"]
	if after != expected_lu: return false
	if not _is_valid_ordinary_record(p.get("record_before")) or not _is_valid_ordinary_record(p.get("record_after")): return false
	var expected_record: Dictionary = p["record_before"].duplicate(true)
	var result: String = o["world_result"]
	if result == "win":
		if expected_record["wins"] == INT64_MAX: return false
		expected_record["wins"] += 1
	elif result == "lose":
		if expected_record["losses"] == INT64_MAX or expected_record["loss_streak"] == INT64_MAX: return false
		expected_record["losses"] += 1
	expected_record["loss_streak"] = int(expected_record["loss_streak"]) + 1 if result == "lose" else 0
	for id: String in o["downed_enemy_ids"]:
		var cid: String = CompanionProtocol.PARTICIPANT_MAP[id]
		if int(expected_record["defeated"].get(cid, 0)) == INT64_MAX: return false
		expected_record["defeated"][cid] = int(expected_record["defeated"].get(cid, 0)) + 1
	if expected_record != p["record_after"]: return false
	var pins: Variant = p.get("source_pins")
	if not pins is Dictionary or not _has_rt_keys(pins, ["world_revision_hash", "setup_hash", "content_hash", "mapping_version", "ruleset_id", "ruleset_version", "scenario_id", "seed", "reward_snapshot", "geometry_hash", "visit_hash", "assignment_hash"]): return false
	for key: String in ["world_revision_hash", "setup_hash", "content_hash", "mapping_version", "ruleset_id", "ruleset_version", "scenario_id", "seed", "reward_snapshot", "assignment_hash"]:
		if StateHash.of(pins[key]) != StateHash.of(o[key]): return false
	if pins["geometry_hash"] != CompanionGeometry.geometry_hash() or pins["visit_hash"] != StateHash.of(o["visit_before"]): return false
	return p.get("inventory_grant") is Dictionary and _is_valid_ordinary_inventory_grant(
		p["inventory_grant"], p["loot_report"], o["reward_snapshot"], o["battle_id"], CompanionProtocol.TRIGGER_ID)


static func _lu_delta(path: String, op: String, value: int, reason: String) -> WorldDelta:
	return WorldDelta.from_dict({"target_path": path, "op": op, "value": value,
		"source_system": SOURCE, "reason": reason})


static func mass_grave_companion_visit(state: Dictionary) -> Dictionary:
	if not is_valid(state): return {}
	return (state.get(MASS_GRAVE_COMPANION_VISIT_KEY, {}) as Dictionary).duplicate(true)


static func _mass_grave_companion_visit_valid(state: Dictionary) -> bool:
	var visit: Variant = state[MASS_GRAVE_COMPANION_VISIT_KEY]
	if not visit is Dictionary: return false
	if visit.is_empty(): return true
	if not state.has(COMPANIONS_KEY) or state["player_tile"] != CompanionGeometry.TILE_ID \
			or not CompanionProtocol.visit_diagnostic(visit).is_empty(): return false
	var pointer: String = visit["last_encounter_battle_id"]
	if pointer.is_empty(): return not visit["encounter_cleared"]
	if not state.get(SETTLEMENT_RECEIPTS_KEY) is Dictionary: return false
	var receipt: Variant = state[SETTLEMENT_RECEIPTS_KEY].get(pointer)
	if not receipt is Dictionary or receipt.get("schema_version") != CompanionProtocol.RECEIPT_SCHEMA_VERSION \
			or not CompanionProtocol.receipt_diagnostic(receipt, pointer, state[NEXT_ATTEMPT_SEQ_KEY]).is_empty(): return false
	var after: Dictionary = receipt["receipt_payload"]["visit_after"]
	for key: String in ["tile_id", "location_id", "geometry_id", "geometry_hash", "encounter_cleared", "last_encounter_battle_id"]:
		if visit[key] != after[key]: return false
	for id: String in CompanionProtocol.ENEMY_IDS:
		if visit["actors"][id] != after["actors"][id]: return false
	return visit["step_ticks"] >= after["step_ticks"]


static func _mass_grave_companion_gate(state: Dictionary, geometry: Dictionary) -> Dictionary:
	if not is_valid(state) or not state[ACTIVE_BATTLE_KEY].is_empty() or not can_act(state) \
			or not state.has(COMPANIONS_KEY) or state[COMPANIONS_KEY]["lu_qing"]["phase"] not in ["accompanying", "return_required"] \
			or state["player_tile"] != CompanionGeometry.TILE_ID or not CompanionGeometry.validate_geometry(geometry):
		return _civil_failed("group visit requires actual authored ground and an able nonpending expedition")
	return {"ok": true}


static func plan_enter_mass_grave_companion(state: Dictionary, geometry: Dictionary) -> Dictionary:
	var gate: Dictionary = _mass_grave_companion_gate(state, geometry)
	if not gate.get("ok", false): return gate
	if not state.get(MASS_GRAVE_COMPANION_VISIT_KEY, {}).is_empty() \
			or state[COMPANIONS_KEY]["lu_qing"]["phase"] != "accompanying":
		return _civil_failed("new group visit requires a ready accompanying Lu and no current visit")
	var actors: Dictionary = {}
	for id: String in CompanionProtocol.ACTOR_IDS:
		var cell: Array = geometry["actor_anchors"][id]
		actors[id] = {"cell": cell.duplicate(), "height": CompanionGeometry.standing_height(cell)}
	var visit := {"schema_version": 1, "tile_id": CompanionGeometry.TILE_ID, "location_id": CompanionGeometry.LOCATION_ID,
		"geometry_id": CompanionGeometry.GEOMETRY_ID, "geometry_hash": CompanionGeometry.geometry_hash(),
		"cell": actors["player"]["cell"].duplicate(), "height": actors["player"]["height"], "actors": actors,
		"step_ticks": 0, "encounter_cleared": false, "last_encounter_battle_id": ""}
	return _mass_grave_visit_plan(state, visit)


static func mass_grave_companion_room_actors(state: Dictionary) -> Dictionary:
	if not is_valid(state): return {}
	var visit: Dictionary = state.get(MASS_GRAVE_COMPANION_VISIT_KEY, {})
	if visit.is_empty(): return {}
	var rows: Dictionary = {}
	if not visit["last_encounter_battle_id"].is_empty():
		rows = state[SETTLEMENT_RECEIPTS_KEY][visit["last_encounter_battle_id"]]["receipt_payload"]["outcome"]["actor_endpoints"].duplicate(true)
	else:
		var template: EncounterSetup = SkeletonWorldEncounter.load_template(CompanionProtocol.ENCOUNTER_ID)
		if template == null: return {}
		for unit: Dictionary in template.to_dict()["units"]:
			var id: String = unit["id"]
			if not CompanionProtocol.ENEMY_IDS.has(id): continue
			if unit["character"]["id"] != CompanionProtocol.PARTICIPANT_MAP[id]: return {}
			var stats: Dictionary = unit["character"]["stats"]
			rows[id] = {"actor_id": id, "character_id": CompanionProtocol.PARTICIPANT_MAP[id], "side": "enemy",
				"hp": stats["hp"], "hp_max": stats["hp"], "qi": stats["inner"], "qi_max": stats["inner"],
				"poise": CompanionProtocol.ENEMY_POISE, "poise_max": CompanionProtocol.ENEMY_POISE, "downed_tick": -1, "is_escaped": false}
	for id: String in ["player", "lu_qing"]:
		var row: Dictionary = rows.get(id, {"actor_id": id, "character_id": CompanionProtocol.PARTICIPANT_MAP[id],
			"side": "player", "poise": 40 if id == "player" else 25, "poise_max": 40 if id == "player" else 25,
			"downed_tick": -1, "is_escaped": false})
		var resources: Dictionary = state[COMPANIONS_KEY]["lu_qing"]
		row["hp"] = player_hp(state) if id == "player" else resources["hp"]
		row["hp_max"] = player_hp_max(state) if id == "player" else resources["hp_max"]
		row["qi"] = state["player"][PLAYER_CURRENT_QI_KEY] if id == "player" else resources["qi"]
		row["qi_max"] = state["player"]["stats"]["inner"] if id == "player" else resources["qi_max"]
		if row["hp"] > 0: row["downed_tick"] = -1
		# Preserve actual escaped facts: Main performs the public extraction leave.
		rows[id] = row
	if rows.size() != 5: return {}
	for id: String in CompanionProtocol.ACTOR_IDS:
		rows[id]["cell"] = visit["actors"][id]["cell"].duplicate()
		rows[id]["height"] = visit["actors"][id]["height"]
	return rows


static func probe_mass_grave_companion_step(state: Dictionary, direction: Array, geometry: Dictionary) -> Dictionary:
	var gate: Dictionary = _mass_grave_companion_gate(state, geometry)
	if not gate.get("ok", false): return gate
	var visit: Dictionary = state.get(MASS_GRAVE_COMPANION_VISIT_KEY, {})
	if visit.is_empty() or not _escort_ledger_direction_valid(direction): return _civil_failed("group step requires an entered visit and cardinal direction")
	var from: Array = visit["cell"]
	var to := [int(from[0]) + int(direction[0]), int(from[1]) + int(direction[1])]
	var bodies: Dictionary = mass_grave_companion_room_actors(state)
	if bodies.size() != 5: return _civil_failed("group physical roster source is unavailable")
	if bodies["player"]["is_escaped"]: return _civil_failed("actual group retreat must leave through its retained extraction seam")
	for id: String in CompanionProtocol.ACTOR_IDS:
		if id != "player" and bodies[id]["hp"] > 0 and bodies[id]["cell"] == to:
			return _civil_failed("group hero edge is occupied by a real living body")
	var edge: Dictionary = CompanionGeometry.cardinal_connection(from, to)
	if not edge.get("ok", false): return _civil_failed("group hero edge has no authored connection")
	var hero_duration: int = CompanionGeometry.walk_duration_ticks(from, to, 10000)
	var duration: int = hero_duration
	var actors: Dictionary = visit["actors"].duplicate(true)
	actors["player"] = {"cell": to.duplicate(), "height": CompanionGeometry.standing_height(to)}
	var ally_from: Array = actors["lu_qing"]["cell"]
	var ally_edge: Dictionary = _mass_grave_follow_edge(ally_from, from, to, bodies) if bodies["lu_qing"]["hp"] > 0 and not bodies["lu_qing"]["is_escaped"] else {}
	if ally_edge.get("ok", false):
		var ally_to: Array = ally_edge["to"]
		actors["lu_qing"] = {"cell": ally_to.duplicate(), "height": CompanionGeometry.standing_height(ally_to)}
		ally_edge["actor_id"] = "lu_qing"
		ally_edge["duration_ticks"] = CompanionGeometry.walk_duration_ticks(ally_from, ally_to, 10000)
		duration = maxi(duration, int(ally_edge["duration_ticks"]))
	if duration < 1 or visit["step_ticks"] > INT64_MAX - duration: return _civil_failed("group step duration is invalid/overflows")
	return {"ok": true, "pre_state_hash": StateHash.of(state), "from_cell": from.duplicate(), "to_cell": to,
		"height_from": visit["height"], "height_to": actors["player"]["height"], "duration_ticks": duration, "hero_duration_ticks": hero_duration,
		"edge": edge, "ally_edge": ally_edge if actors["lu_qing"] != visit["actors"]["lu_qing"] else {},
		"actors_after": actors, "diagnostic": ""}


## One deterministic accepted follow edge, including when actual combat ends
## with the two friends separated. No view pathfinder or free relocation.
static func _mass_grave_follow_edge(from: Array, goal: Array, hero_to: Array, bodies: Dictionary) -> Dictionary:
	if from == goal: return {}
	var blocked: Dictionary = {str(hero_to): true}
	for id: String in CompanionProtocol.ENEMY_IDS:
		if bodies[id]["hp"] > 0 and not bodies[id]["is_escaped"]: blocked[str(bodies[id]["cell"])] = true
	var frontier: Array = [{"cell": from.duplicate(), "first": []}]
	var seen: Dictionary = {str(from): true}
	while not frontier.is_empty():
		var row: Dictionary = frontier.pop_front()
		for cell: Array in CompanionGeometry.cardinal_neighbors(row["cell"]):
			if seen.has(str(cell)) or blocked.has(str(cell)): continue
			var first: Array = cell if row["first"].is_empty() else row["first"]
			if cell == goal: return CompanionGeometry.cardinal_connection(from, first)
			seen[str(cell)] = true
			frontier.append({"cell": cell, "first": first})
	return {}


static func plan_step_mass_grave_companion(state: Dictionary, direction: Array,
		expected_cell: Array, geometry: Dictionary) -> Dictionary:
	var probe: Dictionary = probe_mass_grave_companion_step(state, direction, geometry)
	if not probe.get("ok", false): return probe
	if expected_cell != probe["from_cell"]: return _civil_failed("group completed edge anchor changed")
	var after: Dictionary = state[MASS_GRAVE_COMPANION_VISIT_KEY].duplicate(true)
	after["cell"] = probe["to_cell"].duplicate()
	after["height"] = probe["height_to"]
	after["actors"] = probe["actors_after"].duplicate(true)
	after["step_ticks"] += int(probe["duration_ticks"])
	return _mass_grave_visit_plan(state, after, probe["duration_ticks"], probe["edge"], probe.get("ally_edge", {}))


static func plan_leave_mass_grave_companion(state: Dictionary, expected_cell: Array, geometry: Dictionary) -> Dictionary:
	var gate: Dictionary = _mass_grave_companion_gate(state, geometry)
	if not gate.get("ok", false): return gate
	var visit: Dictionary = state.get(MASS_GRAVE_COMPANION_VISIT_KEY, {})
	if visit.is_empty() or expected_cell != visit["cell"] or not CompanionGeometry.exit_cells().has(visit["cell"]):
		return _civil_failed("group leave requires the actual authored southern seam")
	# Owner's explicit macro casualty transport retains HP0; it is not a claim
	# of an on-board carry animation or a new kernel escape command.
	return _mass_grave_visit_plan(state, {})


static func plan_mass_grave_companion_terminal_visit(state: Dictionary, dto: Dictionary) -> Dictionary:
	if not is_valid(state) or not _has_rt_keys(dto, ["schema_version", "battle_id", "setup_hash", "checkpoint_state_hash", "combat_tick", "result", "actor_endpoints"]):
		return _civil_failed("group terminal visit DTO differs")
	var active: Dictionary = state[ACTIVE_BATTLE_KEY]
	if active.get("schema_version") != CompanionProtocol.ACTIVE_SCHEMA_VERSION or dto.get("schema_version") != 1 \
			or typeof(dto["schema_version"]) != TYPE_INT or typeof(dto["combat_tick"]) != TYPE_INT or dto["combat_tick"] < 1 \
			or dto["battle_id"] != active["battle_id"] or dto["setup_hash"] != active["setup_hash"] \
			or not _is_sha256_hex(dto["checkpoint_state_hash"]) or not CompanionProtocol.RESULT_MAP.has(dto["result"]) \
			or not dto["actor_endpoints"] is Dictionary or dto["actor_endpoints"].size() != 5:
		return _civil_failed("group terminal visit pins differ")
	var occupied: Dictionary = {}
	var actors: Dictionary = {}
	var cleared: bool = true
	for id: String in CompanionProtocol.ACTOR_IDS:
		var row: Variant = dto["actor_endpoints"].get(id)
		if not row is Dictionary or not CompanionProtocol.endpoint_diagnostic(row, id, dto["combat_tick"]).is_empty():
			return _civil_failed("group terminal actual endpoint differs")
		actors[id] = {"cell": row["cell"].duplicate(), "height": row["height"]}
		if row["hp"] > 0 and not row["is_escaped"]:
			if occupied.has(str(row["cell"])): return _civil_failed("group terminal living bodies overlap")
			occupied[str(row["cell"])] = true
		if CompanionProtocol.ENEMY_IDS.has(id) and row["hp"] > 0: cleared = false
	var before: Dictionary = state[MASS_GRAVE_COMPANION_VISIT_KEY]
	if before != active["setup_snapshot"]["visit_before"]: return _civil_failed("group terminal visit preimage differs")
	var after: Dictionary = before.duplicate(true)
	after["actors"] = actors
	after["cell"] = actors["player"]["cell"].duplicate()
	after["height"] = actors["player"]["height"]
	after["last_encounter_battle_id"] = active["battle_id"]
	after["encounter_cleared"] = cleared
	return {"ok": true, "pre_state_hash": StateHash.of(state), "visit_before": before.duplicate(true), "visit_after": after,
		"dictionary_transitions": [{"target_path": "", "key": MASS_GRAVE_COMPANION_VISIT_KEY, "expected": before, "value": after}], "diagnostic": ""}


static func _mass_grave_visit_plan(state: Dictionary, after: Dictionary, duration: int = 0,
		edge: Dictionary = {}, ally_edge: Dictionary = {}) -> Dictionary:
	var before: Dictionary = state.get(MASS_GRAVE_COMPANION_VISIT_KEY, {})
	var transitions: Array[Dictionary] = [{"target_path": "", "key": MASS_GRAVE_COMPANION_VISIT_KEY,
		"expected": state.get(MASS_GRAVE_COMPANION_VISIT_KEY), "value": after}]
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(state, [], transitions)
	if not candidate is Dictionary or not is_valid(candidate): return _civil_failed("group visit complete reducer image is invalid")
	return {"ok": true, "pre_state_hash": StateHash.of(state), "candidate_state": candidate,
		"visit_before": before.duplicate(true), "visit_after": after.duplicate(true), "duration_ticks": duration,
		"edge": edge.duplicate(true), "ally_edge": ally_edge.duplicate(true), "dictionary_transitions": transitions, "diagnostic": ""}


# ---------- 世界（WT7a：世界宏观层地基——出行/天数/可见度，无出行触发战斗见 move_to 注释） ----------

## state.world.tiles 装配成可查询的 WorldGrid（WorldTileState.from_dict 逐 tile 反归一化 + WorldGrid.from_tiles
## 网格装配）。失败（world/world.tiles 形状不符、任一 tile 装配失败、网格坐标冲突/越界）→ push_error 返回 null
## （fail-loud，同 WorldTick 装配期纪律）。世界屏（world_screen.gd）与 move_to 共用本函数，避免各自重复一遍
## 「循环 tiles dict 转 WorldTileState」的装配逻辑。
static func assemble_world_grid(state: Dictionary) -> Variant:
	var world: Variant = state.get("world", {})
	if typeof(world) != TYPE_DICTIONARY:
		push_error("SkeletonGameState.assemble_world_grid: state.world 必须是 Dictionary")
		return null
	var tiles_dict: Variant = (world as Dictionary).get("tiles", {})
	if typeof(tiles_dict) != TYPE_DICTIONARY:
		push_error("SkeletonGameState.assemble_world_grid: state.world.tiles 必须是 Dictionary")
		return null
	var tiles: Array = []
	for tid in (tiles_dict as Dictionary):
		var raw: Variant = (tiles_dict as Dictionary)[tid]
		if typeof(raw) != TYPE_DICTIONARY:
			push_error("SkeletonGameState.assemble_world_grid: world.tiles.'%s' 必须是 Dictionary" % [tid])
			return null
		var t := WorldTileState.from_dict(raw)
		if t == null:
			push_error("SkeletonGameState.assemble_world_grid: tile '%s' 装配失败（见上方 push_error）" % [tid])
			return null
		tiles.append(t)
	var topology_v: Variant = (world as Dictionary).get("topology_id", WorldGrid.TOPOLOGY_SQUARE_4_V1)
	if typeof(topology_v) != TYPE_STRING:
		push_error("SkeletonGameState.assemble_world_grid: topology_id must be a string")
		return null
	return WorldGrid.from_tiles(tiles, String(topology_v))


## grid 里按 id 查 tile（WorldGrid 本身只按坐标查询，无 id 直查——WT2 CONTRACT 分工）。当前 7 tile 规模的
## 线性扫描足够，未装配 id 返回 null（同 WorldGrid.tile_at 的「查询宽松」纪律，不报错）。
static func find_tile(grid: WorldGrid, tile_id: String) -> WorldTileState:
	for t in grid.all_tiles():
		if (t as WorldTileState).id == tile_id:
			return t
	return null


## 玩家出行报价：world 的零 RNG TravelQuote 与 survival 的零 RNG 温饱预演在 skeleton composition root
## 汇合。UI 只消费这份 exact-key DTO；move_to 在执行时重新调用本函数并由 TravelResolver.travel 执行同一计划。
static func travel_offer(state: Dictionary, to_tile_id: String) -> Dictionary:
	var grid: Variant = assemble_world_grid(state)
	if grid == null:
		return {}
	var from_id: String = String(state.get("player_tile", WORLD_START_TILE))
	var quote_v: Variant = TravelResolver.quote(grid as WorldGrid, from_id, to_tile_id)
	if quote_v == null:
		return {}
	var preview_v: Variant = SkeletonSurvivalTick.preview_days(
		state, int((quote_v as Dictionary)["days_elapsed"]))
	if preview_v == null:
		return {}
	var preview := preview_v as Dictionary
	var reason: String = "ok"
	if is_run_terminal(state):
		reason = "run_terminal"
	elif not can_act(state):
		reason = "cannot_act"
	return {
		"schema_version": TRAVEL_OFFER_SCHEMA_VERSION,
		"quote": (quote_v as Dictionary).duplicate(true),
		"satiety_before": int(preview["satiety_before"]),
		"satiety_cost": int(preview["satiety_cost"]),
		"satiety_after": int(preview["satiety_after"]),
		"terminal_on_arrival": bool(preview["terminal_on_arrival"]),
		"allowed": reason == "ok",
		"reason": reason,
	}


const TRAVEL_OFFER_SCHEMA_VERSION: int = 1
const TRAVEL_OFFER_KEYS: Array[String] = [
	"allowed", "quote", "reason", "satiety_after", "satiety_before",
	"satiety_cost", "schema_version", "terminal_on_arrival",
]
const TRAVEL_QUOTE_KEYS: Array[String] = [
	"days_elapsed", "from_id", "path", "schema_version", "to_id",
]


## Physical boundary traversal has already spent exploration-clock time. It
## enters exactly one actual adjacent hex without adding a second travel day.
## This separate API does not change macro TravelOffer/move_to semantics. The
## owning host must additionally authorize the reciprocal local source port.
static func local_edge_travel_offer(state: Dictionary, to_tile_id: String) -> Dictionary:
	if not is_valid(state) or not WorldQingheHexRegion.matches_world(state.get("world", {})):
		return {}
	var offered := travel_offer(state, to_tile_id)
	if offered.is_empty() or (offered["quote"]["path"] as Array).size() != 2:
		return {}
	var preview_v: Variant = SkeletonSurvivalTick.preview_days(state, 0)
	if not preview_v is Dictionary:
		return {}
	var preview := preview_v as Dictionary
	offered["quote"]["days_elapsed"] = 0
	for key: String in ["satiety_before", "satiety_cost", "satiety_after", "terminal_on_arrival"]:
		offered[key] = preview[key]
	return offered


## TravelOffer 的 fail-closed public validator；玩家投影不得用 get(...,0) 把坏 DTO 编成可信数值。
static func is_valid_travel_offer(offer: Dictionary, expected_from: String = "",
		expected_to: String = "") -> bool:
	if not _has_exact_string_keys(offer, TRAVEL_OFFER_KEYS):
		return false
	if typeof(offer["schema_version"]) != TYPE_INT \
			or int(offer["schema_version"]) != TRAVEL_OFFER_SCHEMA_VERSION:
		return false
	if typeof(offer["allowed"]) != TYPE_BOOL or typeof(offer["terminal_on_arrival"]) != TYPE_BOOL \
			or typeof(offer["reason"]) != TYPE_STRING:
		return false
	for key in ["satiety_before", "satiety_cost", "satiety_after"]:
		if typeof(offer[key]) != TYPE_INT or int(offer[key]) < 0:
			return false
	var before: int = int(offer["satiety_before"])
	var cost: int = int(offer["satiety_cost"])
	var after: int = int(offer["satiety_after"])
	if before > SkeletonSurvivalTick.SATIETY_MAX or after > before \
			or cost != before - after or bool(offer["terminal_on_arrival"]) != (after <= 0):
		return false
	var reason: String = String(offer["reason"])
	if not reason in ["ok", "run_terminal", "cannot_act"] \
			or bool(offer["allowed"]) != (reason == "ok"):
		return false
	if not offer["quote"] is Dictionary:
		return false
	var quote := offer["quote"] as Dictionary
	if not _has_exact_string_keys(quote, TRAVEL_QUOTE_KEYS):
		return false
	if typeof(quote["schema_version"]) != TYPE_INT \
			or int(quote["schema_version"]) != TravelResolver.TRAVEL_QUOTE_SCHEMA_VERSION \
			or typeof(quote["days_elapsed"]) != TYPE_INT or int(quote["days_elapsed"]) < 0 \
			or typeof(quote["from_id"]) != TYPE_STRING or String(quote["from_id"]).is_empty() \
			or typeof(quote["to_id"]) != TYPE_STRING or String(quote["to_id"]).is_empty() \
			or not quote["path"] is Array or (quote["path"] as Array).is_empty():
		return false
	var path := quote["path"] as Array
	for tile_id_v in path:
		if typeof(tile_id_v) != TYPE_STRING or String(tile_id_v).is_empty():
			return false
	if String(path[0]) != String(quote["from_id"]) \
			or String(path[-1]) != String(quote["to_id"]):
		return false
	if not expected_from.is_empty() and String(quote["from_id"]) != expected_from:
		return false
	if not expected_to.is_empty() and String(quote["to_id"]) != expected_to:
		return false
	return true


static func _has_exact_string_keys(value: Dictionary, expected: Array[String]) -> bool:
	if value.size() != expected.size():
		return false
	var actual: Array[String] = []
	for key_v in value.keys():
		if typeof(key_v) != TYPE_STRING:
			return false
		actual.append(String(key_v))
	actual.sort()
	return actual == expected


## 移动到（通常相邻的）tile：`TravelResolver.travel` 消费 world 流算出 days_elapsed **+ 出行遭遇
## events**（tile 挂 encounter_tables 时按 bandit_activity 真掷骰）+ 逐日 `WorldTick.day_tick` 推进世界
## （law_heat 衰减/资源恢复）+ 落位 `player_tile` + 到达 tile 提升到 known、其邻居提升到 rough
## （`WorldGrid.promote_visibility` 单调不降语义）——**全部经 `Reducer.apply`**（硬约束 #1）。
##
## **返回 `{"state": 新 state, "encounter": enc.* id 或 ""}`**（WT7b：不再像 WT7a 丢弃 events）——
## `encounter` = 途中**第一个**触发的 `enc.*` 触发器 ID（当前相邻单步移动至多一个），空串 = 没触发。
## 世界状态（天数/law_heat/落位/可见度）**无论是否触发遭遇都完整推进**——这是「战斗前世界已推进、战斗后
## 仍保持」的落地点（BACKLOG WT7b 验收：天数/law_heat 在战斗前后正确推进）。**本函数不装配战斗、不路由
## 战斗屏**——把 `enc.*` 解析成 EncounterSetup 交给 SkeletonWorldEncounter，路由归 Main（同「结算/装配
## 归 Main、屏只查/播」的分工）。
##
## **CL7b（犯罪接入的动态阶段，2 处 crime_law_lab 消费）**：
##   - **每日 `ClLawSim.day_tick`**（逐日循环内、WorldTick 施加后）：玩家通缉热度 `wanted.*` 每天自然衰减
##     （读 WorldTick 推进后的 current_day 计宽限期）。零 RNG，不扰动 world/tile 流。
##   - **到达后一次 `ClLawSim.roll_pursuit`**（落位后）：读到达 tile 的 law_heat + 衰减后 wanted_tier，走 **crime**
##     命名流掷骰判「六扇门是否上门追捕」。**与 crime_sim_runner 每日语义有意分叉**（harness 每天一掷=调参模型；
##     skeleton 每次移动到达一掷=游戏流）。**追捕优先**：触发则追捕 `enc.*` 覆盖本次出行遭遇（travel encounter 让位）。
##     清白玩家（wanted clean / law_heat 0）chance≤0 触 rng 前返回、**不实例化 crime 流**（游标不漂移）。
##
## 失败（世界网格装配失败 / 出行不可达 / day_tick 结构非法 / reducer 拒绝）→ push_error 返回
## `{"state": state 深拷贝, "encounter": ""}`（同 advance_after_battle 纪律：不吞、不编、不崩）。
static func move_to(state: Dictionary, to_tile_id: String, rng: RngService,
		geometry: Dictionary = {}, return_pose: Dictionary = {}) -> Dictionary:
	return _execute_travel(state, to_tile_id, rng, geometry, return_pose, false)


## Arrival encounters, visibility, pursuit and reducer ownership are shared
## with macro travel. No new stream, persisted pose or save schema is added.
static func cross_local_edge(state: Dictionary, to_tile_id: String, rng: RngService,
		geometry: Dictionary = {}, return_pose: Dictionary = {}) -> Dictionary:
	if rng == null or rng.world_seed() != run_seed(state):
		push_error("SkeletonGameState.cross_local_edge: matching explicit world RNG required")
		return _move_result(state.duplicate(true), "")
	return _execute_travel(state, to_tile_id, rng, geometry, return_pose, true)


static func _execute_travel(state: Dictionary, to_tile_id: String, rng: RngService,
		geometry: Dictionary, return_pose: Dictionary, local_edge: bool) -> Dictionary:
	# **D-13 力竭闸（结算层，本函数的第一件事）**：力竭（hp < MIN_ACTION_HP）不得出行。
	# **必须在这里而不只是在 UI**：世界屏那侧按钮已 disabled，但信号绕得过 disabled（同 `set_loadout` 对
	# 未解锁 build、`consume_deltas` 对满血服药的第二道闸纪律）；更要紧的是「只做 UI 不做结算层」= 又一个
	# 「靠调用方守纪律」的洞 —— 出行是**推进天数**的唯一通道，而天数是搜刮冷却/通缉衰减/资源恢复三条
	# 「随天数变好」机制的计时器，放行一次就等于把整个免费生产循环放回来。
	# **位置在游标快照之前**：此刻 rng 一个字都没消费，故直接返回、无需 `_move_bail` 的 restore。
	if not can_act(state):
		push_error("SkeletonGameState.move_to: 玩家力竭（气血 %d/%d），无法出行 —— 停在原地（先服药）" % [
			player_hp(state), player_hp_max(state)])
		return _move_result(state.duplicate(true), "")
	if not state.get(MASS_GRAVE_COMPANION_VISIT_KEY, {}).is_empty():
		push_error("SkeletonGameState.move_to: leave the actual group exploration seam before macro travel")
		return _move_result(state.duplicate(true), "")
	var offered: Dictionary = local_edge_travel_offer(state, to_tile_id) if local_edge \
		else travel_offer(state, to_tile_id)
	if offered.is_empty() or (local_edge and (not bool(offered["allowed"]) \
			or bool(offered["terminal_on_arrival"]))):
		push_error("SkeletonGameState.move_to: TravelResolver 失败（出行报价见上方 push_error）")
		return _move_result(state.duplicate(true), "")
	var town_v: Variant = state.get(QINGHE_TOWN_KEY, null)
	var civil: bool = town_v is Dictionary \
		and town_v.get("schema_version") in [QINGHE_CIVIL_SCHEMA_VERSION, QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION, QINGHE_RESPONSE_SCHEMA_VERSION, QINGHE_PURSUIT_SCHEMA_VERSION, QINGHE_COMPANION_SCHEMA_VERSION, QINGHE_RESIDENT_SCHEMA_VERSION]
	if civil and (not is_valid(state) or not (state[ACTIVE_BATTLE_KEY] as Dictionary).is_empty() \
			or not CivilLifeRules.validate_source(town_v.get("life"), geometry)):
		push_error("SkeletonGameState.move_to: civil travel requires its actual source geometry and no pending attempt")
		return _move_result(state.duplicate(true), "")

	# **游标原子性（codex CL5+CL7 评审 finding 1）**：TravelResolver 一旦解析出路径就立即消费 world 流（进入带
	# encounter_tables 的 tile 掷骰）；若其后 WorldTick/ClLawSim.day_tick/Reducer 失败，本函数回滚到原 state，但
	# rng 的 world 游标已前进——调用方（main._on_move_requested）随后无条件 _persist 会存下「旧 state + 前进游标」
	# 的不一致组合，重试同一移动得不同随机（破确定性）。故入口快照游标，所有「回原 state」的失败路径经 _move_bail
	# 恢复到快照 → state 与游标原子回滚。（roll_pursuit 的 crime 消费在 final_state 之后、所有可 bail 的失败点
	# 之后，成功路径保留、失败路径根本走不到，故无需在 _move_bail 内特殊处理 crime。快照与 bail 之间唯一会被
	# **创建**的流就是 world：`WorldTick.day_tick` 与 `ClLawSim.day_tick` 都是零 RNG（前者 rng 只是签名占位，
	# 见其文件头；后者是纯整数衰减算术），故预实例化一条 world 就盖满了这一段。）
	#
	# **⚠ 快照前必须先把 world 流实例化**（第九轮 codex 外部评审 P2，2026-08-02 补）：`RngService.snapshot_cursors`
	# 只含**已实例化**的流，而 world 流是下游 `TravelResolver.travel` 内部第一次取用时才建的（`travel_resolver.gd:53`）
	# —— **pristine RngService**（新游戏的第一次出行；或从一份没写过 world 游标的存档载入后的第一次出行 ——
	# `main._get_world_rng` 只在存档游标非空时才 restore，新游戏那条路一次 restore 都不做）此刻快照为空，
	# `_move_bail` 的 `restore_cursors` 便盖不到刚被 travel 推进的 world 流（它只遍历**快照内**的键，
	# `rng_service.gd:65-75`），回滚**静默失效** —— 存下的恰是这段注释开头要防的那个「旧 state + 前进游标」。
	# **本行原先写的是「played 存档的 world 流在加载时经 restore_cursors 已实例化，故 realistic 失败路径全覆盖」，
	# 那句话漏掉了 pristine 这一格，已推翻**（而 `scavenge`/`battle_spoils` 抄这套范式时都补了这一行，只有被抄的
	# 原件没有）。预实例化本身**不推进游标**（`stream()` 只按 `world_seed + 流名` 派生），代价仅是存档的
	# `world_rng_cursors` 可能多一条**停在派生起点**的 world 记录——恢复时等价，与 `scavenge` 已接受的取舍同一条。
	# 故断言的是「那条游标回到 fresh 起点」，**不是「快照重新等于 {}」**。
	rng.stream(TravelResolver.WORLD_STREAM)
	var cursor_snapshot: Dictionary = rng.snapshot_cursors()

	var grid: Variant = assemble_world_grid(state)
	if grid == null:
		return _move_bail(state, rng, cursor_snapshot, "世界网格装配失败（见上方 push_error）")

	var from_id: String = String(state.get("player_tile", WORLD_START_TILE))
	var travel: Variant = TravelResolver.travel(grid as WorldGrid, from_id, to_tile_id, rng)
	if travel == null:
		return _move_bail(state, rng, cursor_snapshot, "TravelResolver 失败（见上方 push_error）")
	var encounter: String = _first_encounter(travel as Dictionary)

	var working: Dictionary = state
	var days: int = 0 if local_edge else int((travel as Dictionary)["days_elapsed"])
	if civil and (not local_edge or days > 0):
		if days > MAX_CIVIL_TIME_MINUTES / CIVIL_MINUTES_PER_DAY:
			return _move_bail(state, rng, cursor_snapshot, "civil travel exceeds the explicit time jump limit")
		var clock_plan := plan_advance_civil_time(state, days * CIVIL_MINUTES_PER_DAY, geometry, rng)
		if not bool(clock_plan.get("ok", false)):
			return _move_bail(state, rng, cursor_snapshot,
				"civil travel time failed: " + String(clock_plan.get("diagnostic", "")))
		working = clock_plan["candidate_state"]
		rng.restore_cursors(decode_rng_cursors(clock_plan["rng_cursors_after"]))
	var legacy_days: int = 0 if civil else days
	for i in legacy_days:
		var deltas: Variant = WorldTick.day_tick(working, rng)
		if deltas == null:
			return _move_bail(state, rng, cursor_snapshot, "WorldTick.day_tick 失败（见上方 push_error）")
		var next: Variant = Reducer.apply(working, deltas as Array)
		if next == null:
			return _move_bail(state, rng, cursor_snapshot, "Reducer 拒绝 day_tick delta")
		working = next
		# CL7b 块1：WorldTick 已推进 current_day（其 day_advance delta，见 world_tick.gd:66-73）+ 施加后，每天
		# 再跑一次 ClLawSim.day_tick（读**推进后**的 current_day，玩家通缉热度 wanted.* 自然衰减，宽限期计时才对）。
		# **零 RNG**（确定性整数算术）——不实例化任何流、不扰动 world/tile 游标（既有世界确定性 golden 不破）。
		# null 兜底同 WorldTick：day_tick 结构非法（corrupt state）→ bail 回原 state + 恢复游标（原子回滚）。
		var law_deltas: Variant = ClLawSim.day_tick(working, rng)
		if law_deltas == null:
			return _move_bail(state, rng, cursor_snapshot, "ClLawSim.day_tick 失败（见上方 push_error）")
		var law_next: Variant = Reducer.apply(working, law_deltas as Array)
		if law_next == null:
			return _move_bail(state, rng, cursor_snapshot, "Reducer 拒绝 LawSim day_tick delta")
		working = law_next
		# M2：第三个同级日 tick。读 WorldTick 已推进后的同一天状态；纯整数、零 RNG。任何失败与前两者
		# 一样回滚整次移动的 state + RNG 游标，避免只扣了一半日账。
		var survival_deltas: Variant = SkeletonSurvivalTick.day_tick(working, rng)
		if survival_deltas == null:
			return _move_bail(state, rng, cursor_snapshot, "SkeletonSurvivalTick.day_tick 失败（见上方 push_error）")
		var survival_next: Variant = Reducer.apply(working, survival_deltas as Array)
		if survival_next == null:
			return _move_bail(state, rng, cursor_snapshot, "Reducer 拒绝 SurvivalTick day_tick delta")
		working = survival_next

	var move_deltas: Array = [WorldDelta.from_dict({
		"target_path": "player_tile", "op": "set", "value": to_tile_id,
		"source_system": SOURCE, "reason": "player_move"})]
	move_deltas.append_array(_arrival_visibility_deltas(grid as WorldGrid, to_tile_id))
	for d in move_deltas:
		if d == null:
			return _move_bail(state, rng, cursor_snapshot, "WorldDelta 构造失败")

	var visit_transitions: Array[Dictionary] = []
	if working.has(ESCORT_LEDGER_VISIT_KEY) and not working[ESCORT_LEDGER_VISIT_KEY].is_empty():
		visit_transitions.append({"target_path": "", "key": ESCORT_LEDGER_VISIT_KEY,
			"expected": working[ESCORT_LEDGER_VISIT_KEY], "value": {}})
	var final_state: Variant = Reducer.apply_with_dictionary_transitions(working, move_deltas, visit_transitions)
	if final_state == null:
		return _move_bail(state, rng, cursor_snapshot, "Reducer 拒绝落位/可见度 delta")

	if from_id != WORLD_START_TILE and to_tile_id == WORLD_START_TILE and final_state.has(COMPANIONS_KEY) \
			and final_state[COMPANIONS_KEY]["lu_qing"]["phase"] in ["accompanying", "return_required"]:
		var returned: Dictionary = plan_return_lu_qing_assignment(final_state, geometry, return_pose,
			final_state[COMPANIONS_KEY]["lu_qing"]["assignment_id"])
		if not returned.get("ok", false):
			return _move_bail(state, rng, cursor_snapshot, "actual companion Qinghe return failed: " + String(returned.get("diagnostic", "")))
		final_state = returned["candidate_state"]

	# CL7b 块2：到达后**一次**追捕掷骰（此刻 final_state.player_tile 已=到达 tile，roll_pursuit 读到达 tile 的
	# law_heat + 衰减后 wanted_tier）。走 **crime** 命名流（同一 rng 实例；per-stream-name 与 world/tile 隔离，
	# 不扰动 TravelResolver/WorldTick 游标）。清白玩家 chance≤0 触 rng 前返回、不实例化 crime 流（游标不漂移，
	# 存档不莫名多 crime 游标）。**每次移动到达一掷、与 crime_sim_runner 每日语义分叉**（见函数头/CONTRACT 决策）。
	var pursuit: Variant = ClLawSim.roll_pursuit(final_state as Dictionary, rng)
	if pursuit == null:
		# corrupt state（正常不会——final_state 由本函数刚经 Reducer 产出）。**降级为无追捕**：移动已完成，不 bail
		# 整个移动（区别于装配期失败），encounter 保留本次出行遭遇——移动进度不因追捕判定异常而丢失。
		push_error("SkeletonGameState.move_to: ClLawSim.roll_pursuit 返回 null（corrupt state？降级为无追捕）")
	elif pursuit is Dictionary and not (pursuit as Dictionary).is_empty():
		# **追捕优先**：触发则追捕 enc 覆盖本次出行遭遇（travel encounter 让位；CL7b 定案）。
		encounter = String((pursuit as Dictionary)["enc_id"])
	return _move_result(final_state, encounter)


## 移动失败回滚（codex finding 1）：push_error + **恢复入口游标快照**（state 与 world 流游标原子回滚，避免
## 「旧 state + 前进游标」不一致存档）+ 返回原 state 深拷贝、空 encounter（同 advance_after_battle 的不吞不崩纪律）。
static func _move_bail(state: Dictionary, rng: RngService, cursor_snapshot: Dictionary, msg: String) -> Dictionary:
	push_error("SkeletonGameState.move_to: " + msg)
	rng.restore_cursors(cursor_snapshot)
	return _move_result(state.duplicate(true), "")


static func _move_result(state: Dictionary, encounter: String) -> Dictionary:
	return {"state": state, "encounter": encounter}


## 途中第一个触发的 `enc.*` 触发器 ID（TravelResult.events 元素 = {tile_id, encounter_table}）；
## 没有触发（events 空）返回空串。相邻单步移动至多进入一个 tile，故至多一个 event；多跳路线取先抵达者。
static func _first_encounter(travel: Dictionary) -> String:
	var events: Array = travel.get("events", [])
	if events.is_empty():
		return ""
	return String((events[0] as Dictionary).get("encounter_table", ""))


## 到达 tile 本身提升到 known（站在这就认得这）、其邻居提升到 rough（能看见周边地形）——单调不降，
## 已达更高档的 tile 不受影响（promote_visibility 语义）。current 取 grid 里的当前值（已反映此前的存档
## 状态，非磁盘 seed 默认值）。tile_id 查不到（理论不会——调用方已用同一 grid 走过 TravelResolver）
## → 返回空数组，不报错。
static func _arrival_visibility_deltas(grid: WorldGrid, tile_id: String) -> Array:
	var out: Array = []
	var tile := find_tile(grid, tile_id)
	if tile == null:
		return out
	var d := WorldGrid.visibility_promotion_delta(tile_id, tile.visibility, VIS_KNOWN, SOURCE, "player_arrival")
	if d != null:
		out.append(d)
	for nb in grid.neighbors(tile.coords[0], tile.coords[1]):
		var n := nb as WorldTileState
		var nd := WorldGrid.visibility_promotion_delta(n.id, n.visibility, VIS_ROUGH, SOURCE, "player_nearby")
		if nd != null:
			out.append(nd)
	return out


# ---------- 匪患披露（D-18；常量与判据理由见文件头 BANDIT_* 那一段） ----------

## 这一格**真会不会打起来**的几率（万分比）。
##
## **不是直接返回 `tile.bandit_activity`**：`TravelResolver._maybe_roll_event` 的第一件事是
## 「`encounter_tables` 为空则不掷」（travel_resolver.gd:99），故一个挂着 `bandit_activity: 200`
## 却没有任何遭遇表的 tile（清河镇正是如此），**实际遭遇率恒为 0**。照搬那个 200 摆到按钮上，
## 玩家走一百趟清河镇也验不出这个 2% —— 那正是 journal
## `2026-07-26-precisely-answering-the-wrong-question.md` 说的「精确地回答错问题」。
##
## **诚实记账（这一行是复述，会漂）**：`encounter_tables.is_empty() → 不掷` 这条规则的权威在
## world_tile_lab 的 `TravelResolver`，本函数复述了它。world_tile_lab 没有「这一格的遭遇几率」这种
## 查询入口，而给它加一个是对方 lab 的契约扩张（不在本棒范围）。若将来 TravelResolver 改成
## 「空表时回落到全局遭遇表」，本行会安静地说反话 —— 故 `test_game_state` 里另有一条门，
## 拿真实 tile 内容对着 `TravelResolver` 的实际行为钉住它。
static func tile_ambush_bp(tile: WorldTileState) -> int:
	if tile == null or tile.encounter_tables.is_empty():
		return 0
	return tile.bandit_activity


## 这一档可见度**允许披露到什么精度**：unknown → 什么也看不出 / rough → 只给粗略档 / known·insight → 准数。
## 未知枚举一律按最保守的 `BANDIT_HIDDEN` 处理（新增可见度档位时宁可少说，也不凭空多说）。
static func bandit_disclosure(visibility: String) -> String:
	match visibility:
		"rough":
			return BANDIT_BAND
		"known", "insight":
			return BANDIT_EXACT
		_:
			return BANDIT_HIDDEN


## 万分比 → 粗略档（`band` 模式用）。门限见 `BANDIT_SPARSE_MAX_BP`/`BANDIT_COMMON_MAX_BP`。
## 恰好 0 单独一档（`none`）：「这地方不会打起来」与「打起来的可能性很小」对玩家是两件事。
static func bandit_band(bandit_bp: int) -> String:
	if bandit_bp <= 0:
		return BANDIT_BAND_NONE
	if bandit_bp <= BANDIT_SPARSE_MAX_BP:
		return BANDIT_BAND_SPARSE
	if bandit_bp <= BANDIT_COMMON_MAX_BP:
		return BANDIT_BAND_COMMON
	return BANDIT_BAND_RAMPANT


## 万分比 → 摆给玩家看的百分比整数（`exact` 模式用）。**非零一律向上取整**：整除会把 1..99bp
## 显示成「匪患 0%」，而 0% 在本屏是「太平」的同义词 —— 那是把「很小」说成「没有」，
## 正是本棒不该犯的那类错。今天 5 个 seed tile 的值都是 100 的整数倍，向上取整对它们是恒等。
##
## **Y1 起它只是 `percent_ceil` 的一个别名**（行为逐位不变）：世界屏上第三个百分数出现之后，
## 「向上取整」这条规则必须只有一份 —— 否则同一屏上 3000bp 会一处印 30%、另一处印 29%。
static func bandit_percent(bandit_bp: int) -> int:
	return percent_ceil(bandit_bp)


## 万分比 → 摆给玩家看的**无符号**百分比整数，**非零一律向上取整**（Y1 从 `bandit_percent` 抽出来的）。
##
## **为什么它值得有一个不带业务名的名字**：屏上今天有三处百分数（匪患 / 元素抗性 / **秘籍出处那一行**），
## 三者共用同一条取整规则而语义各不相同。把第三处也写成 `bandit_percent(...)` 会让源码在字面上说假话；
## 各写一遍 `(bp + 99) / 100` 则是本仓翻过三次车的「第二份真相源」。**故抽出这一个函数、另两个是它的调用方。**
## （`resist_percent` 是它的带符号版，刻意不合并：符号的含义是那一行自己的语义，不是取整规则的一部分。）
static func percent_ceil(bp: int) -> int:
	if bp <= 0:
		return 0
	return (bp + 99) / 100


## 元素抗性万分比 → 摆给玩家看的**带符号**百分比整数（R2 世界屏「身上」那一行用）。
## **符号照原样带着**（负 = 罩门/弱点，`StatusDef.resists` 的 schema 原话「防御方元素抗性/**弱点**」），
## **绝对值非零一律向上取整**（同 `bandit_percent` 的理由，只是这里要对两个方向都成立）：
## 截断会把 ±1..99bp 印成 `0%`，而 0% 在这一行的语义是「这条词条对这个属性什么也不做」——
## 那是把「很小」说成「没有」。今天全仓两条带 resists 的词条是 −10000 / +3000，取整对它们是恒等。
##
## **这是一次单位换算，不是那条规则**：万分比 → 伤害乘区（`10000 − Σresist_bp`、夹取、`MIN_DAMAGE`）
## 归 `DamagePipeline`，在本 lab 的禁入名单上；本函数只把 bp 换成人读的百分数，与 `bandit_percent`
## 把 3000bp 换成 30% 是同一件事。**屏一次算术都不做**（判据与换算都在 GameState，同 `_bandit_text` 的分工）。
static func resist_percent(resist_bp: int) -> int:
	var mag: int = absi(resist_bp)
	var pct: int = (mag + 99) / 100
	return -pct if resist_bp < 0 else pct


# ---------- 搜刮（L9a：loot_lab 接到玩家面前的那条线——世界屏「就地搜刮」的结算侧） ----------

## 某 tile 挂的掉表 ID（`loot.*`），无掉表 / tile 查不到 / 世界装配失败 → 空串。
## **v1 取 `loot_tables[0]`**：清河县 5 个 seed tile 各恰挂一张表；多表 tile（按品类/时段分表）归后续，
## 届时这里换成「按规则选一张」而调用方不必改（故把这条选择收在本函数里，不散在 Main/屏两处）。
static func tile_loot_table_id(state: Dictionary, tile_id: String) -> String:
	var grid: Variant = assemble_world_grid(state)
	if grid == null:
		return ""
	var tile := find_tile(grid as WorldGrid, tile_id)
	if tile == null or tile.loot_tables.is_empty():
		return ""
	var selected := String(tile.loot_tables[0])
	if selected == WorldQingheHexRegion.PROVISIONS_TABLE_ID:
		var topology := String((state.get("world", {}) as Dictionary).get("topology_id", ""))
		if topology != WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1 \
				or not WorldQingheHexRegion.PROVISION_TILE_IDS.has(tile_id) \
				or int(tile.resource_pools.get("grain", 0)) <= 0:
			return ""
	return selected


# ---------- V-1b：搜刮冷却随天数变长 —— 「天数」那一轴上的第一条「随天数变差」 ----------
#
# ## 病灶（W-1 的全量点数，`reports/w1_the_price_that_was_not_a_price.md` §6.1）
#
# `current_day` 在产品代码里的**全部**消费点：**三条随天数变好**（law_heat 衰减 / wanted 衰减 /
# 搜刮冷却重置）· 一条在 V-1b 当时变好但零消费者（`resource_pools`；SE2-M3 后已接入搜刮）· 其余中性。
# **在本段落地之前没有第 ⑧ 条**：没有任何一条机制随天数变坏，也没有任何期限。
# 于是 ROADMAP 那条贯穿纪律（「给每条随时间变好的机制，配一条随时间变差的」）在**天数**这一轴上
# 一条都没落地 —— 它此前三次落地（P1 故意被抓 / D-13 hp=0 免费生产 / X6 hp=1 农场）**全在 hp 那一轴**。
#
# ## 实测的病情（V-1b §A，本棒自己跑的，不是引来的）
#
# `--loopsim --seeds 1..200:7 --days 60 --policy all`（29 条 run seed，双跑逐位一致）：
# `observable_greedy`（**只吃世界屏真渲染的字段**那条）60 天里的动作逐条是
# **20 次搜清河镇 + 20 次搜竹林道 + 40 次在两格之间往返，一步都没踏出这两格**，
# 而它是七条 policy 里**行囊件数最高（中位 84）· 死锁 0/29（95% 上界 10.34%）· 永久上限折损 96（最低之一）**的那条。
# 对照真去干点什么的：`boss_rush` 中位 **27** 件、死锁 **20/29**、折损 **2352**；
# `oracle_thrifty`（1 层枚举 + 12 天 rollout + 给上限定价）中位 **42** 件。
# **磨时间不冒险今天不是「划算」，是支配。**
#
# ## 这一条与哪一条「变好」对位：⑤ 搜刮冷却重置
#
# ⑤ 的原话是「**不是今天**就能再搜」—— 也就是**每多熬一天，每一格都白送一次搜刮**，
# 而搜刮是全仓唯一**无条件、零风险**的收益通道（本次实测：七条 policy 里它占毛获取的 72.1%–89.6%）。
# 「磨时间」之所以支配，靠的就是这一条。本段给它配的那一条是：
#
# > **同一格再搜要隔的天数，随天数单调变长。**
#
# 于是那笔「白送」的边际成本不再是 0：**在同一条环上磨得越久，同一格给你的越少**，
# 而**把路铺开（多几格轮换）不受影响** —— 代价按「重复」收，不按「活着」收。
#
# ## 为什么不是「随天数自动扣血」，也不是「匪患随天数坐大」
#
# 前者只是把「磨时间」换成「磨血」，而 hp 那一轴上已经有三条债；更要紧的是**两者都不分账**：
# 一条全局的、只看 `current_day` 的惩罚，对「磨时间的人」和「正常玩的人」一样狠 ——
# 两个人活的是同样多的天，于是它一个字都不回答「磨时间该不该比正常玩差」。
# 本段这条按**轮换宽度**分账（守 2 格 vs 铺 4 格），才分得开。详细论证见 `reports/v1b_*.md` §B。
#
# ## 零新 state 字段、零存档迁移
#
# 台账 `scavenged` 里本来就存着「这一格最后被搜的日子」（见 `SCAVENGED_KEY`），
# 冷却长度是那个日子的**纯函数**。`SCHEMA_VERSION` 不动、`SAVE_STATE_MIGRATION_STEPS` 不动。

## 搜刮冷却的**基础**天数 = 1：第 0 天搜过、第 1 天就能再搜 —— 这与 V-1b 之前的行为**逐位相同**。
const SCAVENGE_COOLDOWN_BASE_DAYS: int = 1

## 每过这么多天，同一格的搜刮冷却 **+1 天**（整数除，硬约束 #3：不用浮点、不用超越函数）。
##
## **4 的两条理由，都是实测的**：
##   · **第 0–3 天逐位不变**：`1 + day/4` 在 `day ≤ 3` 时恒为 1，而出城第一步落在第 2 天、
##     第二步落在第 4 天 —— 第一步那一掷**用的是出发前的世界**（`move_to` 先 `TravelResolver.travel`
##     再逐日 tick），且那两步一次搜刮都没有。故 Z-3/S-2 那四个窗口**复量逐位不变**：
##     无条件力竭 **6.25% / 4.00%**（n=400 两窗口）· **4.95% / 5.10%**（n=2000 两窗口）。
##   · **在 60 天的地平线内真的咬得住**：镇↔竹林那条 3 天环上，冷却在第 12 天超过 3 天、
##     第 24 天超过 6 天、第 36 天超过 9 天 —— **8 条真走的世界线合计**：只守两格的玩家
##     60 天里真搜成的次数从 **288 掉到 150**，而轮换四格的那条是 **178**（留档 §三.3 / §五.2）。
##     **这个差值不是调出来的，是「轮换几格」除出来的**：冷却大到超过一条环的周期之后，
##     收益速率 ≈ 轮换格数 / 冷却天数，比值就是格数之比。
const SCAVENGE_COOLDOWN_GROWTH_DAYS: int = 4


## 在第 `day` 天搜过之后，这一格要**隔几天**才能再搜。单调不减、纯整数、零随机。
##
## **不封顶**，两条理由：① 它配对的那三条「随天数变好」（law_heat 衰减 / wanted 衰减 / 冷却重置）
## 没有一条封顶，配给它们的这一条封了顶就会在某一天之后重新变成「磨时间免费」；
## ② 它顺带给了这个游戏第一条**软期限** —— 磨得足够久，搜刮这条通道自己会停下来。
## （⚠️ 这不是「给玩家加一条不可见的死线」——屏上每一刻都印着当前的冷却天数，见 `UI["scavenge_ready"]`。）
static func scavenge_cooldown_days(day: int) -> int:
	return SCAVENGE_COOLDOWN_BASE_DAYS + maxi(day, 0) / SCAVENGE_COOLDOWN_GROWTH_DAYS


## 这一格**第几天**可以再搜（世界屏上那个数的唯一权威 —— 屏不做这条算术）。
## 从没搜过（台账无该键 / 台账形状坏）→ 返回当前日，即「此刻就能搜」。
##
## **冷却长度按「上次搜的那一天」算，不按「今天」算**：否则玩家昨天读到「第 26 天可再搜」，
## 今天再读会变成第 27 天 —— 一个会自己往后跑的期限不是期限，而这一格的全部意义就是它是个期限。
##
## **坏档里的未来日仍返回当前日**（不永久锁死这一格）：这是 `can_scavenge` 原来用 `!=` 而不是 `<`
## 所守住的那条性质，换成 `>=` 判据之后必须在这里显式接住。
static func scavenge_ready_day(state: Dictionary, tile_id: String) -> int:
	var today: int = int(state.get("current_day", 0))
	var scavenged: Variant = state.get(SCAVENGED_KEY, {})
	if typeof(scavenged) != TYPE_DICTIONARY or not (scavenged as Dictionary).has(tile_id):
		return today
	var last: int = int((scavenged as Dictionary)[tile_id])
	if last > today:
		return today
	return last + scavenge_cooldown_days(last)


## 玩家身上的货资总量（M3b 顶层开放词表的只读投影）。坏形状静默退化为 0：真正结算前仍由
## `_scavenge_resource_plan` fail-loud，屏/候选查询不负责修档或编数。
static func commodity_total(state: Dictionary) -> int:
	var raw: Variant = state.get(COMMODITIES_KEY, {})
	if typeof(raw) != TYPE_DICTIONARY:
		return 0
	var total: int = 0
	var saturated := false
	for commodity_id in (raw as Dictionary):
		var amount: Variant = (raw as Dictionary)[commodity_id]
		if typeof(commodity_id) != TYPE_STRING or (commodity_id as String).is_empty() \
				or typeof(amount) != TYPE_INT or int(amount) < 0:
			return 0
		if saturated or int(amount) > INT64_MAX - total:
			saturated = true
			continue
		total += int(amount)
	return INT64_MAX if saturated else total


## 当前 tile 还剩多少份可搜货资（所有 `resource_pools` 正数余额之和）。这是 UI/sim 与结算 gate
## 共用的纯查询；不存在/坏形状 → 0，不 mutate、不消费 RNG。
static func scavenge_resource_total(state: Dictionary, tile_id: String) -> int:
	var pools: Variant = _scavenge_resource_pools(state, tile_id, false)
	if pools == null:
		return 0
	var total: int = 0
	for commodity_id in (pools as Dictionary):
		var amount: int = int((pools as Dictionary)[commodity_id])
		if amount > INT64_MAX - total:
			return INT64_MAX
		total += amount
	return total


## 当前 tile 是否有任一搜刮来源： authored 掉表，或至少 1 份可采资源。两条来源共用同一个冷却 lease，
## 但互不伪装：resource-only 不掷 loot RNG；资源耗尽也不凭空抹掉独立 authored 的掉表。
static func has_scavenge_source(state: Dictionary, tile_id: String) -> bool:
	return not tile_loot_table_id(state, tile_id).is_empty() or scavenge_resource_total(state, tile_id) > 0


## 此刻冷却是否允许搜刮。M3 保留既有单一职责：来源判据由 `has_scavenge_source` 给 UI/Main/sim 合取，
## 本函数仍只回答同一格的 lease 到没到期。
static func can_scavenge(state: Dictionary, tile_id: String) -> bool:
	if tile_id.is_empty():
		return false
	var scavenged: Variant = state.get(SCAVENGED_KEY, {})
	if typeof(scavenged) != TYPE_DICTIONARY:
		return false
	return int(state.get("current_day", 0)) >= scavenge_ready_day(state, tile_id)


## 只取 M3 需要的公共 world contract 形状：`world.tiles.<tile>.resource_pools`。
## `fail_loud=false` 给 UI/候选纯查询；结算用 true，把坏父路径、坏键/负数明确报出后停在原状态。
static func _scavenge_resource_pools(state: Dictionary, tile_id: String, fail_loud: bool) -> Variant:
	var world: Variant = state.get("world", null)
	var tiles: Variant = (world as Dictionary).get("tiles", null) if typeof(world) == TYPE_DICTIONARY else null
	var tile: Variant = (tiles as Dictionary).get(tile_id, null) if typeof(tiles) == TYPE_DICTIONARY else null
	var pools: Variant = (tile as Dictionary).get("resource_pools", null) if typeof(tile) == TYPE_DICTIONARY else null
	if typeof(pools) != TYPE_DICTIONARY:
		if fail_loud:
			push_error("SkeletonGameState.scavenge: tile '%s' 的 resource_pools 必须是 Dictionary" % [tile_id])
		return null
	for commodity_id in (pools as Dictionary):
		var amount: Variant = (pools as Dictionary)[commodity_id]
		if typeof(commodity_id) != TYPE_STRING or (commodity_id as String).is_empty() \
				or typeof(amount) != TYPE_INT or int(amount) < 0:
			if fail_loud:
				push_error("SkeletonGameState.scavenge: tile '%s' 的 resource_pools 含非法货资键/数量 '%s'=%s" % [
					tile_id, commodity_id, amount])
			return null
	return (pools as Dictionary).duplicate()


## 一次搜刮的确定性资源计划：每个仍为正数的键各取 1 份。每个键两条 delta 紧邻且按键字典序：
## pool `set old-1`（自带 floor）+ commodities `set old+1`（叶子可新建）；整份计划随后与掉物、冷却标记
## 同批交 Reducer，任一失败整批回滚。返回 `{deltas, commodities}`；耗尽是合法 `{[],[]}`。
static func _scavenge_resource_plan(state: Dictionary, tile_id: String) -> Variant:
	var pools: Variant = _scavenge_resource_pools(state, tile_id, true)
	if pools == null:
		return null
	var owned: Variant = state.get(COMMODITIES_KEY, null)
	if typeof(owned) != TYPE_DICTIONARY:
		push_error("SkeletonGameState.scavenge: state.commodities 必须是 Dictionary")
		return null
	var keys: Array = (pools as Dictionary).keys()
	keys.sort()
	var deltas: Array = []
	var gathered: Dictionary = {}
	for raw_id in keys:
		var commodity_id: String = String(raw_id)
		var remaining: int = int((pools as Dictionary)[commodity_id])
		if remaining <= 0:
			continue
		var held: Variant = (owned as Dictionary).get(commodity_id, 0)
		if typeof(held) != TYPE_INT or int(held) < 0:
			push_error("SkeletonGameState.scavenge: state.commodities.'%s' 必须是 int >= 0" % [commodity_id])
			return null
		if int(held) == INT64_MAX:
			push_error("SkeletonGameState.scavenge: state.commodities.'%s' + 1 会发生 int64 溢出" % [commodity_id])
			return null
		var drain := WorldDelta.from_dict({
			"target_path": WorldDelta.join_segments(["world", "tiles", tile_id, "resource_pools", commodity_id]),
			"op": "set", "value": remaining - 1,
			"source_system": SOURCE, "reason": "resource_drain"})
		var deposit := WorldDelta.from_dict({
			"target_path": WorldDelta.join_segments([COMMODITIES_KEY, commodity_id]),
			"op": "set", "value": int(held) + 1,
			"source_system": SOURCE, "reason": "commodity_deposit"})
		if drain == null or deposit == null:
			push_error("SkeletonGameState.scavenge: 货资 '%s' 的 WorldDelta 构造失败" % [commodity_id])
			return null
		deltas.append(drain)
		deltas.append(deposit)
		gathered[commodity_id] = 1
	return {"deltas": deltas, "commodities": gathered}


## 搜刮玩家当前所在 tile（L9a + SE2-M3）：确定性资源计划 + 可选 `LtLootSystem.roll` → 掉物、每个正数
## `resource_pools.<c> -1`、`commodities.<c> +1`、冷却标记全部同批 `Reducer.apply`。返回
## `{"state", "items":[item.*...], "commodities":{raw_key:真实转移量}, "committed":bool}`；回执字段不入状态。
##
## **冷却（每 tile 每天一次）是合法退化不是错误**：已搜过 → 原样返回 + 空 items，**不 push_error、不碰 rng**
## （同 LtLootLedger 的 `[]` 语义；世界屏也已把按钮禁掉，这里是第二道闸）。
##
## **游标原子性（照 move_to 的 snapshot_cursors/_move_bail 范式，codex 在 move_to 上抓过同型 finding）**：
## `roll` 一旦掷骰就推进 `loot` 游标；若其后 grant/Reducer 失败而本函数回滚到原 state，调用方随后无条件
## `_persist` 会存下「旧背包 + 前进了的游标」，重试同一次搜刮得不同掉落（破确定性）。故所有「回原 state」
## 的失败路径经 `_scavenge_bail` 恢复入口快照。
## **⚠ 有掉表时，快照前必须先 `rng.stream(loot)` 把流实例化**：`RngService.snapshot_cursors` 只含**已实例化**的流，
## 而首次搜刮时 `loot` 流正是在 `roll` 内部才被创建的——若不预先实例化，快照里就没有 "loot" 键，
## `restore_cursors` 也就无从把它恢复回去（回滚静默失效）。预实例化本身不推进游标（只是按派生种子建流），
## 代价仅是存档的 `world_rng_cursors` 可能多一条停在起点的 `loot` 记录，恢复时等价；资源-only 路径不实例化流。
static func scavenge(state: Dictionary, table: LtLootTableDef, rng: RngService,
		catalog: Dictionary = {}) -> Dictionary:
	var rich := RichInventory.is_valid(state.get(INVENTORY_KEY))
	if rich:
		if not is_valid(state) or not bool(catalog.get("ok", false)) or not bool(RichInventory.validate_source(state[INVENTORY_KEY],
				catalog["item_defs"], catalog["affix_defs"]).get("ok", false)) or not state[ACTIVE_BATTLE_KEY].is_empty():
			return _scavenge_result(state.duplicate(true), [], {}, false)
	var tile_id: String = String(state.get("player_tile", WORLD_START_TILE))
	# The new finite pantry is a source-bound resource conversion. A caller may
	# not inject its guaranteed recipe after grain is gone or at another tile.
	if table != null and table.id == WorldQingheHexRegion.PROVISIONS_TABLE_ID \
			and tile_loot_table_id(state, tile_id) != table.id:
		return _scavenge_result(state.duplicate(true), [], {}, false)
	# **D-13 力竭闸（结算层）**：力竭不得搜刮。**排在冷却闸之前**，故错的原因也报得对（力竭优先，同世界屏
	# 那侧的文案优先级）。**与冷却的 `[]` 合法退化不同，这里是 fail-loud**：冷却是「今天已经搜过了」这种
	# 正常节奏，而力竭时被搜刮信号打进来意味着有人绕过了 disabled 按钮 —— 那正是 D-13 要堵的洞。
	# 搜刮是整个免费生产循环的**产出端**：不挡它，挡住出行也只是把玩家钉在原地继续白拿（隔天再搜要推进
	# 天数，而推进天数已经被 `move_to` 挡住了 —— 两道一起才闭合）。
	if not can_act(state):
		push_error("SkeletonGameState.scavenge: 玩家力竭（气血 %d/%d），搜刮不动（tile '%s'）—— 停在原状态（先服药）" % [
			player_hp(state), player_hp_max(state), tile_id])
		return _scavenge_result(state.duplicate(true), [], {}, false)
	if not can_scavenge(state, tile_id):
		return _scavenge_result(state.duplicate(true), [], {}, false)
	var resource_plan: Variant = _scavenge_resource_plan(state, tile_id)
	if resource_plan == null:
		return _scavenge_result(state.duplicate(true), [], {}, false)
	if table == null and ((resource_plan as Dictionary)["commodities"] as Dictionary).is_empty():
		return _scavenge_result(state.duplicate(true), [], {}, false)
	if table != null and rng == null:
		push_error("SkeletonGameState.scavenge: rng 不得为 null（tile '%s'）" % [tile_id])
		return _scavenge_result(state.duplicate(true), [], {}, false)

	if table != null:
		rng.stream(LtLootSystem.STREAM_NAME)          # 有掉表才实例化；资源-only 格必须零 RNG 足迹
	var cursor_snapshot: Dictionary = rng.snapshot_cursors() if rng != null else {}

	var report: Dictionary = {"items": []}
	var deltas: Array = []
	var transitions: Array[Dictionary] = []
	if table != null:
		var rolled: Variant = LtLootSystem.roll(table, rng)
		if rolled == null:
			return _scavenge_bail(state, rng, cursor_snapshot, "LtLootSystem.roll 失败（见上方 push_error）")
		report = rolled as Dictionary
		if rich:
			var granted: Dictionary = _rich_loot_plan(state, report, "scavenge", table.id, catalog)
			if not bool(granted.get("ok", false)):
				return _scavenge_bail(state, rng, cursor_snapshot, String(granted.get("diagnostic", "rich grant refused")))
			transitions.append({"target_path": "", "key": INVENTORY_KEY, "expected": state[INVENTORY_KEY], "value": granted["inventory_after"]})
		else:
			var granted: Variant = LtLootLedger.grant(state, report)
			if granted == null:
				return _scavenge_bail(state, rng, cursor_snapshot, "LtLootLedger.grant 失败（见上方 push_error）")
			deltas = granted as Array

	# 掉落、资源转移、台账标记 **同一批**施加：任一失败则物品/货资/资源池/冷却一位都不留。
	var batch: Array = deltas.duplicate()
	batch.append_array((resource_plan as Dictionary)["deltas"])
	var mark := WorldDelta.from_dict({
		"target_path": WorldDelta.join_segments([SCAVENGED_KEY, tile_id]),
		"op": "set", "value": int(state.get("current_day", 0)),
		"source_system": SOURCE, "reason": "scavenge"})
	if mark == null:
		return _scavenge_bail(state, rng, cursor_snapshot, "搜刮台账 WorldDelta 构造失败（tile id 非法？）")
	batch.append(mark)

	var next: Variant = Reducer.apply_with_dictionary_transitions(state, batch, transitions) if rich else Reducer.apply(state, batch)
	if next == null or not is_valid(next as Dictionary):
		return _scavenge_bail(state, rng, cursor_snapshot, "Reducer 拒绝搜刮 delta")
	return _scavenge_result(next, report.get("items", []), (resource_plan as Dictionary)["commodities"], true)


## 搜刮失败回滚：push_error + **恢复入口游标快照**（state 与 loot 流游标原子回滚）+ 返回原 state 深拷贝、
## 空 items（同 _move_bail / advance_after_battle 的不吞不编不崩纪律）。
static func _scavenge_bail(state: Dictionary, rng: RngService, cursor_snapshot: Dictionary, msg: String) -> Dictionary:
	push_error("SkeletonGameState.scavenge: " + msg)
	if rng != null:
		rng.restore_cursors(cursor_snapshot)
	return _scavenge_result(state.duplicate(true), [], {}, false)


static func _scavenge_result(state: Dictionary, items: Array, commodities: Dictionary = {}, committed: bool = false) -> Dictionary:
	return {"state": state, "items": items, "commodities": commodities, "committed": committed}


## Preserve exact LootReport order/RNG draws; only ownership representation changes.
static func _rich_loot_plan(state: Dictionary, report: Dictionary, kind: String,
		source_id: String, catalog: Dictionary) -> Dictionary:
	var grants: Array = []
	for id: Variant in report.get("items", []):
		if not id is String:
			return {"ok": false, "diagnostic": "loot report contains a malformed item identity"}
		grants.append({"definition_id": id, "quantity": 1, "fixed_option_id": ""})
	return RichLedger.plan_grant(state[INVENTORY_KEY], grants,
		{"kind": kind, "source_id": source_id, "transaction_id": "loot." + StateHash.of([StateHash.of(state), report])},
		catalog["item_defs"], catalog["affix_defs"])


static func _spoils_result(state: Dictionary, items: Array) -> Dictionary:
	return {"state": state, "items": items}


# ---------- 战利品（Q-1：让「打赢一场仗」本身产生收益——全仓第二条逐格收益通道） ----------

## 某 `enc.*` 打赢之后该掷的战利品表 ID（`loot.*`），没挂 → 空串。
## **判据全在 `BATTLE_SPOILS`**（boss/追捕/菜单战斗都查不到 → 空串 → 不掉）；本函数只是那张表的读法，
## 同 `tile_loot_table_id` 把「取哪一张」收在一个函数里、不散在 Main/屏/harness 三处的分工。
static func battle_spoils_table_id(enc_id: String) -> String:
	return String(BATTLE_SPOILS.get(enc_id, ""))


## 一场世界战斗打完之后的**战后搜身**：`LtLootSystem.roll`（**loot 命名流**，硬约束 ②）→
## `LtLootLedger.grant` 产 owned 计数抬升 delta → **经 `Reducer.apply`**（硬约束 ①）。
## 返回 `{"state": 新 state, "items": [item.*...]}`（items 供 Main 翻成 display_name 交战斗屏展示，
## 非持久状态）。**不 mutate 入参 state。逐行照 `scavenge` 写**——两条收益通道走同一条结算形状，
## 差别只在闸门（搜刮是「每格每天一次」，本函数是「打赢了才有」）。
##
## **三条合法退化（原样返回 + 空 items，不 push_error、不碰 rng）**，同 `LtLootLedger` 的 `[]` 语义：
##   ① `result != RESULT_WIN` —— **打输/脱离/超时一律不掉**。脱离（breakout）也不掉是刻意的：
##      那是「跑掉了」，不是「赢了还有工夫搜身」；而追捕战的胜利判据恰好是脱离，两条合起来使
##      「犯案 → 被追 → 脱离」这条环零收益（第二道闸，第一道是 `BATTLE_SPOILS` 里根本没有追捕 enc）。
##   ② 这个 `enc.*` 没挂战利品表（boss / 追捕 / 菜单战斗 / 将来新接的按钮式战斗）。
##   ③ 玩家形状不对导致 grant 退化 —— 交 ledger 自己判。
##
## **fail-loud（push_error + 停在原状态）**：`table`/`rng` 为 null；或 `table.id` 与 `BATTLE_SPOILS`
## 给这个 `enc.*` 登记的那张不是同一张。**第三条不是防御性冗余**：调用方要先 `battle_spoils_table_id`
## 再去目录里查 def，中间隔着一次字典查表 —— 传错一张表的后果是「打赢黑风寨巡逻队掉出破庙秘籍」，
## 而那个 state 完全合法、`is_valid` 接受、所有既有测试全绿。**读不出来的错配必须响**（同 D-2R 的判据：
## 缺了会不会产出一个「看着合法」的错状态）。
##
## **游标原子性**：照 `scavenge` 的 snapshot/bail 范式（`roll` 一旦掷骰就推进 `loot` 游标；其后
## grant/Reducer 失败而回滚 state，调用方随后无条件 `_persist` 会存下「旧背包 + 前进了的游标」）。
## ⚠ 快照前先 `rng.stream(loot)` 实例化，理由见 `scavenge` 函数头那段。
##
## **不设力竭闸**（与 `scavenge`/`move_to`/`_enter_world_battle` 的 D-13 三道闸不同，这不是遗漏）：
## 本函数不是一个玩家能按的动作，它是**一场已经打完的仗的后果**；而「打不打得起来」那一道闸
## 已经立在 `_enter_world_battle` 的入口上（0 血迎战一按必输，运行时挡住）。在这里再挡一次的唯一效果是
## 「赢了但因为血太低所以搜不到东西」——那是一条没人能预期、也没有设计意图的规则。
static func battle_spoils(state: Dictionary, enc_id: String, result: String,
		table: LtLootTableDef, rng: RngService, catalog: Dictionary = {}) -> Dictionary:
	var rich := RichInventory.is_valid(state.get(INVENTORY_KEY))
	if rich:
		if not is_valid(state) or not bool(catalog.get("ok", false)):
			return _spoils_result(state.duplicate(true), [])
		var chosen := MartialRules.selection(state[MARTIAL_BUILD_KEY], state[INVENTORY_KEY]["equipped"])
		var resolved := RichBuildResolver.resolve(state["player"], state[INVENTORY_KEY], state[MARTIAL_BUILD_KEY], chosen, catalog, MartialCatalog.load_catalog())
		if not bool(RichBuildResolver.legacy_compatibility(state[MARTIAL_BUILD_KEY], chosen, resolved).get("ok", false)):
			return _spoils_result(state.duplicate(true), [])
	var table_id: String = battle_spoils_table_id(enc_id)
	if table_id.is_empty() or result != BattleSim.RESULT_WIN:
		return _spoils_result(state.duplicate(true), [])
	if table == null or rng == null:
		push_error("SkeletonGameState.battle_spoils: table/rng 不得为 null（enc '%s'）" % [enc_id])
		return _spoils_result(state.duplicate(true), [])
	if table.id != table_id:
		push_error("SkeletonGameState.battle_spoils: enc '%s' 登记的战利品表是 '%s'，却传进来 '%s' —— 掉错表产出的 state 完全合法（是那种「看着正常的错状态」），故停在原状态" % [
			enc_id, table_id, table.id])
		return _spoils_result(state.duplicate(true), [])

	rng.stream(LtLootSystem.STREAM_NAME)          # 见 `scavenge` 函数头 ⚠：先实例化，快照才盖得住 loot 流
	var cursor_snapshot: Dictionary = rng.snapshot_cursors()

	var report: Variant = LtLootSystem.roll(table, rng)
	if report == null:
		return _spoils_bail(state, rng, cursor_snapshot, "LtLootSystem.roll 失败（见上方 push_error）")
	if rich:
		var granted := _rich_loot_plan(state, report, "legacy_battle_spoils", enc_id, catalog)
		if not bool(granted.get("ok", false)):
			return _spoils_bail(state, rng, cursor_snapshot, String(granted.get("diagnostic", "rich spoils refused")))
		var candidate: Variant = Reducer.apply_with_dictionary_transitions(state, [], [
			{"target_path": "", "key": INVENTORY_KEY, "expected": state[INVENTORY_KEY], "value": granted["inventory_after"]}])
		if not candidate is Dictionary or not is_valid(candidate):
			return _spoils_bail(state, rng, cursor_snapshot, "rich spoils reducer candidate is invalid")
		return _spoils_result(candidate, report.get("items", []))
	var deltas: Variant = LtLootLedger.grant(state, report)
	if deltas == null:
		return _spoils_bail(state, rng, cursor_snapshot, "LtLootLedger.grant 失败（见上方 push_error）")
	if (deltas as Array).is_empty():
		return _spoils_result(state.duplicate(true), [])   # 空表/无保底 = 合法退化（同 ledger 的 `[]`）
	var next: Variant = Reducer.apply(state, deltas as Array)
	if next == null:
		return _spoils_bail(state, rng, cursor_snapshot, "Reducer 拒绝战利品 delta")
	return _spoils_result(next, (report as Dictionary).get("items", []))


## 战利品失败回滚：push_error + **恢复入口游标快照** + 返回原 state 深拷贝、空 items（同 `_scavenge_bail`）。
static func _spoils_bail(state: Dictionary, rng: RngService, cursor_snapshot: Dictionary, msg: String) -> Dictionary:
	push_error("SkeletonGameState.battle_spoils: " + msg)
	rng.restore_cursors(cursor_snapshot)
	return _spoils_result(state.duplicate(true), [])


# ---------- 战前 build 选择 + boss（S3：点亮 charter「换一套 build / 打一个 boss」） ----------

## 玩家当前在练的 build（`player.loadout_id`）。缺失/形状不对 → 退回 `PLAYER_LOADOUT`（同世界屏
## 「只读展示不因数据缺失崩」的兜底哲学；真正的形状把关在 `is_valid`）。
static func current_loadout_id(state: Dictionary) -> String:
	var player: Variant = state.get("player", {})
	if typeof(player) != TYPE_DICTIONARY:
		return PLAYER_LOADOUT
	var lid: String = String((player as Dictionary).get("loadout_id", ""))
	return lid if not lid.is_empty() else PLAYER_LOADOUT


## 玩家已习得的功法（`inventory.learned_skills`，`LtLootLedger.learn` 的落点）。缺失/形状不对 → `[]`
## （同 `current_loadout_id` 的兜底哲学：查询宽松、形状把关在 `is_valid`/`LtInventory.is_valid`）。
static func learned_skills(state: Dictionary) -> Array:
	var inv: Variant = state.get(INVENTORY_KEY, {})
	if typeof(inv) != TYPE_DICTIONARY:
		return []
	var learned: Variant = (inv as Dictionary).get("learned_skills", [])
	return learned if learned is Array else []


## 这套 build 此刻可不可选（G1 解锁门限）。**候选表外一律 false**（未知 id 不是「未解锁」而是「不存在」，
## 但对调用方是同一个答案：不能选）。`BUILD_UNLOCK_SKILL` 里要求空串 = 无条件（起手那套）。
## 表里查不到的候选 build（漏登记）→ **保守判未解锁**：让 drift 门红着提醒，而不是静默放行成免费 build。
static func is_build_unlocked(state: Dictionary, loadout_id: String) -> bool:
	if not BUILD_CHOICES.has(loadout_id):
		return false
	if not BUILD_UNLOCK_SKILL.has(loadout_id):
		return false
	var req: String = String(BUILD_UNLOCK_SKILL[loadout_id])
	if req.is_empty():
		return true
	return learned_skills(state).has(req)


## 此刻可选的 build id 列表，**按 `BUILD_CHOICES` 序**（确定性）。新游戏恰 1 项（起手通用那套），
## 每参悟一本「教着某套 build 门槛功法」的秘籍就多一项。世界屏展示与 charter 断言共用同一个读数。
static func unlocked_builds(state: Dictionary) -> Array:
	var out: Array = []
	for id in BUILD_CHOICES:
		if is_build_unlocked(state, String(id)):
			out.append(String(id))
	return out


## 改练成另一套 build：**经 `Reducer`**（硬约束 #1）把 `player.loadout_id` 设成 `loadout_id`。
## 返回新 state；**不 mutate 入参**。
##
## **存档字段零变更**：`player.loadout_id` 自 WT7b 起就在 state 里；A10 起 `is_valid` 还校验它属于
## `BUILD_CHOICES`，而本函数在成员约束之外再校验这一局的解锁状态。
## `SkeletonWorldEncounter.assemble` 早已用它覆盖遭遇模板——S3 只是把「谁来写这个字段」从
## 「`new_game` 写一次的常量」变成「玩家随时可改」。故**无迁移、无 save_version bump**。
##
## **候选表外的 id 一律拒绝**（fail-loud 返回原 state 深拷贝）：世界屏只发得出候选表里的 id，
## 收到别的说明信号被伪造/内容漂移了；放行会写进存档一个 `BattleAssembler` 查不到的 loadout →
## 此后每一场战斗装配都失败（静默无仗可打），比停在原状态坏得多。
##
## **未解锁的 id 同样拒绝**（G1）：候选表说的是「这游戏有哪几套武学」，`BUILD_UNLOCK_SKILL` 说的是
## 「这一局练得了哪几套」——世界屏对未解锁的按钮已 disabled，这里是第二道闸（信号可绕过 disabled，
## 同搜刮冷却/ boss 站位的双闸处理）。**放行等于把 G1 的门限做成纯装饰**：玩家不参悟也能改练，
## charter 那句「为了打 boss 去刷一个地点」立刻退回 S3 的「不刷也一样赢」。
static func set_loadout(state: Dictionary, loadout_id: String) -> Dictionary:
	if not BUILD_CHOICES.has(loadout_id):
		push_error("SkeletonGameState.set_loadout: '%s' 不在候选表 BUILD_CHOICES —— 停在原状态" % [loadout_id])
		return state.duplicate(true)
	if not is_build_unlocked(state, loadout_id):
		push_error("SkeletonGameState.set_loadout: '%s' 尚未解锁（需先参悟教授 '%s' 的秘籍）—— 停在原状态" % [
			loadout_id, String(BUILD_UNLOCK_SKILL.get(loadout_id, ""))])
		return state.duplicate(true)
	var d := WorldDelta.from_dict({
		"target_path": "player.loadout_id", "op": "set", "value": loadout_id,
		"source_system": SOURCE, "reason": "choose_build"})
	if d == null:
		push_error("SkeletonGameState.set_loadout: WorldDelta 构造失败")
		return state.duplicate(true)
	var next: Variant = Reducer.apply(state, [d])
	if next == null:
		push_error("SkeletonGameState.set_loadout: Reducer 拒绝改练 delta（state 形状不对？）")
		return state.duplicate(true)
	return next


## 此刻能否挑战 boss = 玩家正站在 `BOSS_TILE`（破庙）上。**不设次数/冷却**：boss 是「换了 build 再来
## 一次」的靶子，charter 那句话的重点正是**重试**（刷地点 → 换 build → 再打）；打赢也不消失
## （零状态变更 = 零存档形状变更，且 S3 不引入「boss 已击杀」这类需要迁移的新字段）。
static func can_fight_boss(state: Dictionary) -> bool:
	return String(state.get("player_tile", "")) == BOSS_TILE


## Explicit new-writer adoption. No load/migration or pending path initializes
## seven live resource rows, rewrites an origin hash or infers old injuries.
static func plan_enable_resident_injury(state: Dictionary, geometry: Dictionary) -> Dictionary:
	if not is_valid(state) or not state[ACTIVE_BATTLE_KEY].is_empty() \
			or state[INVENTORY_KEY].get("schema_version") != 2 or not state.has(MARTIAL_BUILD_KEY):
		return _civil_failed("resident injury adoption requires a valid nonpending rich World")
	var town: Dictionary = state[QINGHE_TOWN_KEY]
	if town["schema_version"] == QINGHE_RESIDENT_SCHEMA_VERSION:
		if not validate_resident_injury_town(state, geometry): return _civil_failed("current injury source differs")
		return {"ok": true, "already_enabled": true, "pre_state_hash": StateHash.of(state),
			"candidate_state": state.duplicate(true), "diagnostic": ""}
	if town["schema_version"] != QINGHE_COMPANION_SCHEMA_VERSION or state.has(RESIDENT_RESOURCES_KEY) \
			or not validate_civil_response_town(state, geometry):
		return _civil_failed("resident injury adoption requires the actual Town6/Life4 source")
	var catalog: Dictionary = CivilianCatalog.load_catalog()
	var professions: Dictionary = ProfessionCatalog.load_catalog()
	if not catalog.get("ok", false) or not professions.get("ok", false): return _civil_failed("resident sources unavailable")
	var child: Dictionary = ResidentResources.initial(catalog["profiles"], professions["profiles"])
	var life_plan: Dictionary = CivilLifeRules.plan_enable_resident_recovery(town["life"], town["response_jobs"], geometry)
	if child.is_empty() or not life_plan.get("ok", false): return _civil_failed("resident resource/life adoption refused")
	var after: Dictionary = town.duplicate(true)
	after["schema_version"] = QINGHE_RESIDENT_SCHEMA_VERSION
	after["life"] = life_plan["life"]
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(state, [], [
		{"target_path": "", "key": QINGHE_TOWN_KEY, "expected": town, "value": after},
		{"target_path": "", "key": RESIDENT_RESOURCES_KEY, "expected": null, "value": child}])
	if not candidate is Dictionary or not is_valid(candidate) or not validate_resident_injury_town(candidate, geometry):
		return _civil_failed("complete resident injury adoption source/image is invalid")
	return {"ok": true, "already_enabled": false, "pre_state_hash": StateHash.of(state),
		"candidate_state": candidate, "diagnostic": ""}


static func validate_resident_injury_town(state: Dictionary, geometry: Dictionary) -> bool:
	var town: Variant = state.get(QINGHE_TOWN_KEY)
	if not town is Dictionary or town.get("schema_version") != QINGHE_RESIDENT_SCHEMA_VERSION \
			or not _resident_resources_world_valid(state) or not validate_civil_response_town(state, geometry): return false
	return CivilLifeRules.validate_injury_source(town["life"], town["response_jobs"], state[RESIDENT_RESOURCES_KEY], geometry)


## Read-only compact DTO. Rendering this does not adopt a writer variant or
## restore resources; Lu delegates to his existing sole companion resource row.
static func resident_health_facts(state: Dictionary, npc_id: String) -> Dictionary:
	var row: Dictionary = {}
	var phase := "none"
	var unconscious_minutes := 0
	var bed_minutes := 0
	if npc_id == LuCompanion.CHARACTER_ID:
		if not LuCompanion.is_valid(state.get(COMPANIONS_KEY)): return {}
		row = state[COMPANIONS_KEY]["lu_qing"].duplicate(true)
		if row["hp"] < row["hp_max"]: phase = "lu_rest_required"
	else:
		var child: Variant = state.get(RESIDENT_RESOURCES_KEY)
		var life: Variant = state.get(QINGHE_TOWN_KEY, {}).get("life")
		if not ResidentResources.is_valid(child) or not life is Dictionary or life.get("schema_version") != 5 \
				or not ResidentResources.recovery_rows_valid(life.get("recoveries"), child): return {}
		row = ResidentResources.facts(child, npc_id)
		if row.is_empty(): return {}
		var recovery: Dictionary = life["recoveries"].get(npc_id, {})
		if not recovery.is_empty():
			phase = recovery["phase"]
			if phase == "unconscious": unconscious_minutes = ResidentResources.RECOVERY_MINUTES - int(recovery["progress_minutes"])
			if phase == "resting": bed_minutes = int(recovery["progress_minutes"])
	return {"character_id": npc_id, "hp": row["hp"], "hp_max": row["hp_max"],
		"qi": row["qi"], "qi_max": row["qi_max"], "recovery_phase": phase,
		"unconscious_minutes_left": unconscious_minutes, "bed_minutes": bed_minutes,
		"recovery_needed": row["hp"] < row["hp_max"]}


static func resident_available_for_service(state: Dictionary, npc_id: String) -> bool:
	var facts: Dictionary = resident_health_facts(state, npc_id)
	return facts.is_empty() or int(facts["hp"]) > 0


static func _resident_resources_world_valid(state: Dictionary) -> bool:
	var town: Variant = state.get(QINGHE_TOWN_KEY)
	if not town is Dictionary: return false
	if not state.has(RESIDENT_RESOURCES_KEY): return town.get("schema_version") != QINGHE_RESIDENT_SCHEMA_VERSION
	if not state.get(INVENTORY_KEY) is Dictionary or state[INVENTORY_KEY].get("schema_version") != 2 \
			or not state.has(MARTIAL_BUILD_KEY): return false
	var child: Variant = state[RESIDENT_RESOURCES_KEY]
	if town.get("schema_version") != QINGHE_RESIDENT_SCHEMA_VERSION or not ResidentResources.is_valid(child) \
			or not town.get("life") is Dictionary or town["life"].get("schema_version") != 5 \
			or not ResidentResources.recovery_rows_valid(town["life"].get("recoveries"), child): return false
	var catalog: Dictionary = CivilianCatalog.load_catalog()
	var professions: Dictionary = ProfessionCatalog.load_catalog()
	if not catalog.get("ok", false) or not professions.get("ok", false) \
			or not ResidentResources.source_matches(child, catalog["profiles"], professions["profiles"]): return false
	for npc_id: String in ResidentResources.NPC_IDS:
		var row: Dictionary = child["residents"][npc_id]
		if row["last_battle_id"].is_empty(): continue
		var receipt: Variant = state.get(SETTLEMENT_RECEIPTS_KEY, {}).get(row["last_battle_id"])
		if not receipt is Dictionary or receipt.get("schema_version") != InjuryCivilianProtocol.RECEIPT_SCHEMA_VERSION \
				or not receipt.get("receipt_payload", {}).get("participant_map", {}).values().has(npc_id): return false
	return true
