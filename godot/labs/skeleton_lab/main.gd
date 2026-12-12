class_name SkeletonMain
extends Node
## walking skeleton 的根节点 + 场景路由 + 存档编排（W0-a 路由、W0-c 存档）。`run/main_scene` 指向 main.tscn。
##
## **刻意不用 autoload**（SESSION_PROTOCOL §6：随意新增全局单例/autoload 须 ADR）：路由与 state 都不需要
## 全局可达 —— Main 持有当前屏 + 当前 GameState，换自己的子节点、经信号与屏通信。于是本类无全局状态、
## 可被单测直接 `SkeletonMain.new()` + add_child，不需要 autoload 替身。
##
## **数据流（W0-c）**：Main 是 GameState 的**唯一持有者与存盘者**。屏只发意图信号（新游戏/继续/跳转/退出），
## 不认识 SaveManager、不持有 state。Main → 屏 的下推走 `enter(context)`（instantiate 后、add_child 前）。
##
## **自动战斗 = 进入即定**（ADR-0005：玩家表达在战前，渲染只是回放）：故 Main 在**路由进战斗屏时**就
## 推进并存盘 state（第 N 战用 seed S → 立刻记「已打 N 战、下场 seed S+1」），不等一个「战斗结束」回调 ——
## 战斗的结果在你决定打它的瞬间即已确定，battle 屏只是把它渲染出来。这也让 battle 屏保持纯渲染、无回调。

## 屏幕 id → 场景。**preload 而非 load**：屏场景写错路径/删文件 → 编译门当场红，而非玩家点到才崩。
const SCREENS: Dictionary = {
	SkeletonScreen.MENU: preload("res://labs/skeleton_lab/screens/menu_screen.tscn"),
	SkeletonScreen.BATTLE: preload("res://labs/skeleton_lab/screens/battle_screen.tscn"),
	SkeletonScreen.WORLD: preload("res://labs/skeleton_lab/screens/world_screen.tscn"),
	SkeletonScreen.JOURNEY: preload("res://labs/skeleton_lab/screens/journey_screen.tscn"),
	SkeletonScreen.TOWN: preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.tscn"),
	SkeletonScreen.ENCOUNTER: preload("res://labs/skeleton_lab/screens/encounter_tile_screen.tscn"),
	SkeletonScreen.ESCORT_LEDGER: preload("res://game/world/escort_ledger_explorer.tscn"),
	SkeletonScreen.MASS_GRAVE_COMPANION: preload("res://game/world/lu_qing_companion_explorer.tscn"),
}

const START_SCREEN := SkeletonScreen.MENU
const CivilLifeProjection := preload("res://labs/skeleton_lab/presentation/qinghe_life_projection.gd")
const CIVIL_TICKS_PER_MINUTE := 60
const BambooFieldSource = preload("res://game/world/bamboo_field_source.gd")
const BambooFieldVisit = preload("res://game/world/bamboo_field_visit.gd")
const BambooProtocol = preload("res://game/battle/bamboo_battle_protocol.gd")
const BambooSource = preload("res://game/battle/bamboo_source_admission.gd")
const BambooTransaction = preload("res://game/battle/bamboo_transaction.gd")
const BAMBOO_BATTLE_SCENE = preload("res://game/battle/bamboo_world_session.tscn")
var _bamboo_context: BambooFieldSource.Context
var _bamboo_live_visit: Dictionary = {}
var _bamboo_was_interior := false
var _civil_tick_phase := 0
var _ledger_step: Dictionary = {}
var _companion_step: Dictionary = {}
var _lu_departure_proposal: Dictionary = {}
const CompanionGeometry = preload("res://labs/skeleton_lab/locations/mass_grave_companion_geometry.gd")
const CompanionSource = preload("res://game/battle/lu_qing_companion_source.gd")
const CompanionProtocol = preload("res://game/battle/lu_qing_companion_battle_protocol.gd")
const CompanionTransaction = preload("res://game/battle/lu_qing_companion_transaction.gd")
const PersistentCivilianProtocol = preload("res://game/battle/local_civilian_battle_protocol_v5.gd")
const PersistentCivilianSource = preload("res://game/battle/local_civilian_source_v5.gd")
const PersistentCivilianTransaction = preload("res://game/battle/local_civilian_persistent_transaction.gd")
const InjuryCivilianProtocol = preload("res://game/battle/local_civilian_battle_protocol_v6.gd")
const InjuryCivilianSource = preload("res://game/battle/local_civilian_source_v6.gd")
const InjuryCivilianTransaction = preload("res://game/battle/local_civilian_injury_transaction.gd")
const CompanionExplorer = preload("res://game/world/lu_qing_companion_explorer.gd")
const COMPANION_BATTLE_SCENE = preload("res://game/battle/lu_qing_companion_world_session.tscn")
const LU_ROUTE := ["tile.qinghe.town", "tile.qinghe.south_fields", "tile.qinghe.south_marsh", "tile.qinghe.southeast_terrace", "tile.qinghe.mass_grave"]
const LedgerGeometry = preload("res://labs/skeleton_lab/locations/escort_ledger_geometry.gd")
const LedgerSource = preload("res://game/battle/escort_ledger_source_admission.gd")
const LedgerProtocol = preload("res://game/battle/escort_ledger_battle_protocol.gd")
const LedgerTransaction = preload("res://game/battle/escort_ledger_transaction.gd")
const LedgerExplorer = preload("res://game/world/escort_ledger_explorer.gd")
const LEDGER_BATTLE_SCENE = preload("res://game/battle/escort_ledger_world_session.tscn")
var _civil_save_held := false
var _civil_failed_plan: Dictionary = {}
var _civil_pursuit_retry := false
var _civil_retry_layer: CanvasLayer
var _civil_retry_controls: Array[Button] = []
var _civil_joy_held: Dictionary = {}
var _civil_window_focused := true
## 存档目录（user:// = 应用数据区，不入仓库）。实测落点 %APPDATA%/Godot/app_userdata/Jianghu/saves/。
const DEFAULT_SAVE_DIR := "user://saves"
## 追捕 = flee（脱离）模式的玩家 loadout（content ID 串，非跨 lab 类 import，同 `SkeletonGameState.PLAYER_LOADOUT`
## 惯例）。六扇门追捕遭遇是 `topology.arena.encircle` + `objective=escape`（三面包围、抵达/坚守 exit 累积脱离值
## 达阈值 = 正式逃脱胜利）——玩家被追时应**走脱离**而非硬拼，故追捕装配用 breakout 脱离 kit（集火捕网手破网 →
## pin 降到阈下 → 撤离），保留玩家当下 stats（血量/属性照旧、不因被追变强/变弱）。非追捕战斗仍用默认 kill loadout
## （`PLAYER_LOADOUT`）。**为何在此不在 GameState**：这是「追捕时临场换招式」的战斗装配策略，非新游戏起始 state
## 的一部分（GameState.player 仍存玩家的常态 kill loadout）；`_enter_world_battle` 遇追捕 enc 时才临时覆盖 loadout。
const PURSUIT_PLAYER_LOADOUT := "npc.qinghe.chen_yu.breakout_focus"
## 保留给内部回归门的菜单演武 helper 所用遭遇模板（`encounter.*` **内容 ID 串**，非跨 lab 类 import，同
## `PLAYER_LOADOUT` 惯例；文件定位交给 `SkeletonWorldEncounter` 的「文件名 = ID 末段」约定，Main 不拼路径）。
## 清河演武·会武（1v1 窄巷）—— 选它是 W0-b 的老决定（1v1 事件量最小 = 首个文本战报最好读）；**D-10 只是
## 把「谁来加载它」从战斗屏搬到 Main**，因为屏从此不再持有任何结算入口（见 `battle_context`）。
const MENU_ENCOUNTER := "encounter.qinghe.duel_rival"
const RT_SPARRING_REQUEST_KEYS: Array[String] = [
	"source_world_hash", "encounter_id", "participant_map", "player_actor_id",
	"mapping_version", "ruleset_id", "ruleset_version", "content_hash",
	"content_directory", "scenario_id", "setup_snapshot", "return_context",
]
const RT_SPARRING_PLAN_KEYS: Array[String] = [
	"ok", "schema_version", "pre_state_hash", "intent", "battle_id", "attempt_seq",
	"seed", "rng_cursors_after",
]
const RT_SPARRING_BATTLE_STREAM: String = "battle"
## The authored public-training-ground violence carrier.  This is deliberately
## separate from MENU_ENCOUNTER: voluntary sparring keeps the established v2
## duel, while the explicit witnessed assault is the supported player-visible
## production entry into the v3 spatial report/replay pipeline.
const QINGHE_DISTURB_ENCOUNTER := "encounter.qinghe.spatial_duel"
const QINGHE_DISTURB_TOPOLOGY := "topology.arena.qinghe_spatial_lane"
const QINGHE_DISTURB_ENCOUNTER_PATH := \
	"res://labs/combat_lab/data/encounters/qinghe_spatial_duel.json"
const QINGHE_RESIDENT_TARGET_ID := "npc.qinghe.a_he"
const QINGHE_RESIDENT_SHEN_ID := "npc.qinghe.shen_shuoshu"
const QINGHE_RESIDENT_ENVIRONMENT := "east_teahouse_floor_1"
const QINGHE_RESIDENT_ENCOUNTER := "encounter.qinghe.a_he_teahouse_assault"
const QINGHE_RESIDENT_TOPOLOGY := "topology.arena.qinghe_east_teahouse_floor_1"
const QINGHE_RESIDENT_ENCOUNTER_PATH := \
	"res://labs/combat_lab/data/encounters/a_he_teahouse_assault.json"
const QINGHE_RESIDENT_LOADOUT_PATH := \
	"res://labs/combat_lab/data/loadouts/a_he.json"
const QINGHE_RESIDENT_CRIME_ID := "crime.assault"
const QINGHE_RESIDENT_WITNESS_RULE := "east_teahouse_floor_1_public"
const QINGHE_RESIDENT_INTENT := "assault"
const QINGHE_RESIDENT_TARGETS: PackedStringArray = [QINGHE_RESIDENT_TARGET_ID, QINGHE_RESIDENT_SHEN_ID]
const QINGHE_RESIDENT_MAPPING: Dictionary = {
	"npc.qinghe.a_he|east_teahouse_floor_1": {
		"encounter_id": QINGHE_RESIDENT_ENCOUNTER,
		"crime_id": QINGHE_RESIDENT_CRIME_ID,
		"witness_rule": QINGHE_RESIDENT_WITNESS_RULE,
		"protected": false,
		"reason": "available",
	},
	"npc.qinghe.shen_shuoshu|east_teahouse_floor_1": {
		"encounter_id": "encounter.qinghe.shen_shuoshu_teahouse_assault",
		"crime_id": QINGHE_RESIDENT_CRIME_ID,
		"witness_rule": QINGHE_RESIDENT_WITNESS_RULE,
		"protected": false,
		"reason": "available",
	},
}
const BattlePresentationContract = preload("res://labs/skeleton_lab/battle_presentation_contract.gd")
const WORLD_SPARRING_PREFLIGHT_VIEW := \
	preload("res://game/battle/world_sparring_preflight_view.tscn")
const D01_READINESS_VIEW := \
	preload("res://game/battle/d01_encounter_readiness_view.tscn")
const D01Readiness := preload("res://game/battle/d01_encounter_readiness.gd")
## Public RT presentation entry. Only an already saved schema-3 attempt may use it.
const RT_PENDING_BATTLE_SCENE := \
	preload("res://labs/combat_rt_lab/presentation/battle_lab.tscn")
const RT_ORDINARY_BATTLE_SCENE := \
	preload("res://game/battle/d01_world_encounter_session.tscn")
const RT_ORDINARY_LARGE_BATTLE_SCENE := \
	preload("res://game/battle/d01_large_world_encounter_session.tscn")
const RT_PENDING_SCREEN_ID := "rt_pending"
const WorldSparringPreflightAdapter := \
	preload("res://game/battle/world_sparring_preflight_service.gd")
const WorldSparringPendingBridge := \
	preload("res://game/battle/world_sparring_pending_bridge.gd")
const WorldSparringSettlementCandidate := \
	preload("res://game/battle/world_sparring_settlement_candidate.gd")
const WorldSparringRecoveryEligibility := \
	preload("res://game/battle/world_sparring_recovery_eligibility.gd")
const D01SourceAdmission := preload("res://game/battle/d01_world_encounter_source_admission.gd")
const D01SourceAdmissionV2 := preload("res://game/battle/d01_world_encounter_source_admission_v2.gd")
const RichCatalog := preload("res://labs/loot_lab/rich_build_catalog.gd")
const RichInventory := preload("res://labs/loot_lab/inventory_v2.gd")
const RichMartialCatalog := preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const RichMartial := preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const RichBuildSource := preload("res://game/battle/d01_world_encounter_source_admission_v3.gd")
const RichMarket := preload("res://labs/skeleton_lab/build/rich_market.gd")
const BuildAdapter := preload("res://game/build/build_workspace_adapter.gd")
const BuildDTO := preload("res://labs/skeleton_lab/presentation/build_workspace/build_workspace_dto.gd")
const RichLegacyBattle := preload("res://game/build/rich_legacy_battle_adapter.gd")
const CivilianSource := preload("res://game/battle/civilian_a_he_tea_source_v1.gd")
const CivilianProtocol := preload("res://game/battle/civilian_battle_protocol.gd")
const CivilianTransaction := preload("res://game/battle/civilian_battle_transaction.gd")
const LocalCivilianSource := preload("res://game/battle/local_civilian_source_v1.gd")
const LocalCivilianProtocol := preload("res://game/battle/local_civilian_battle_protocol.gd")
const LocalProfessionProtocol := preload("res://game/battle/local_civilian_battle_protocol_v2.gd")
const CivilResponseProtocol := preload("res://game/battle/local_civilian_battle_protocol_v3.gd")
const CivilResponseSource := preload("res://game/battle/local_civilian_source_v3.gd")
const CivilResponseTransaction := preload("res://game/battle/local_civilian_response_transaction.gd")
const CivilPursuitProtocol := preload("res://game/battle/local_civilian_battle_protocol_v4.gd")
const CivilPursuitTransaction := preload("res://game/battle/local_civilian_pursuit_transaction.gd")
const LocalCivilianTransaction := preload("res://game/battle/local_civilian_battle_transaction.gd")
const LocalResidentCatalog := preload("res://game/battle/local_civilian_combat_catalog.gd")
const TRAINING_ROUTES := {"causeway": "res://game/battle/causeway_default.tscn", "group": "res://game/battle/group_trial_c02.tscn", "indoor": "res://game/battle/indoor_accounts_trial.tscn"}
var _training_route_pending := false
const BUILD_WORKSPACE_SCENE := preload("res://labs/skeleton_lab/presentation/build_workspace/build_workspace.tscn")
const WorldEncounterRegistry := preload("res://game/battle/world_encounter_source_registry.gd")
const WorldEncounterRewards := preload("res://game/battle/world_encounter_reward_policy.gd")
const WorldEncounterSettlement := preload("res://game/battle/world_encounter_settlement_candidate.gd")
## Public compatibility aliases keep the existing SkeletonMain caller API.
const BATTLE_ROLE_MENU := BattlePresentationContract.BATTLE_ROLE_MENU
const BATTLE_ROLE_WORLD := BattlePresentationContract.BATTLE_ROLE_WORLD
const BATTLE_ROLE_RIVAL := BattlePresentationContract.BATTLE_ROLE_RIVAL
const BATTLE_ROLE_QINGHE_DISTURB := BattlePresentationContract.BATTLE_ROLE_QINGHE_DISTURB
const BATTLE_ROLE_QINGHE_RESIDENT_VIOLENCE := BattlePresentationContract.BATTLE_ROLE_QINGHE_RESIDENT_VIOLENCE
const BATTLE_ROLE_PURSUIT := BattlePresentationContract.BATTLE_ROLE_PURSUIT
const BATTLE_ROLE_MAIN := BattlePresentationContract.BATTLE_ROLE_MAIN
const BATTLE_ROLE_FIXTURE := BattlePresentationContract.BATTLE_ROLE_FIXTURE
const BATTLE_PRESENTATION_ROLES: PackedStringArray = BattlePresentationContract.BATTLE_PRESENTATION_ROLES
const QINGHE_DISTURB_CRIME_ID := "crime.assault"
const QINGHE_DISTURB_TARGET_ID := "npc.qinghe.rival"
const QINGHE_DISTURB_INTENT := "disturb"
const A26_FOOD_CONSUMER := "A26_QINGHE_AUTHORED_FOOD_RUNTIME_CONSUMER"
const A26_CONSUME_RECEIPT_SCHEMA_VERSION := 1

var _current: SkeletonScreen = null
var _current_id: String = ""
var _rt_mounted_session: RtBattleSession = null
var _rt_mount_generation := 0
var _rt_mounted_battle_id := ""
var _rt_mounted_attempt_seq := 0
var _rt_mounted_return_context: Dictionary = {}
var _rt_mounted_exit_busy := false
var _rt_mounted_diagnostic := ""
var _rt_displayed_receipt_id := ""
var _world_sparring_preflight_view: WorldSparringPreflightView = null
var _d01_readiness_view: D01EncounterReadinessView = null
var _build_workspace: BuildWorkspaceView
var _build_host: SkeletonScreen
var _build_generation := 0
var _build_session_id := ""
var _build_quotes: Dictionary = {}
var _build_requests: Dictionary = {}
var _build_failed_operation: Dictionary = {}
var _build_retry_layer: CanvasLayer
var _build_retry_controls: Array[Button] = []
var _build_retry_held: Dictionary = {}
var _rich_market_session := ""
var _rich_market_quotes: Dictionary = {}
var _rich_market_requests: Dictionary = {}
var _rich_market_receipt_text := ""
## 当前 GameState（{} = 尚无进行中的游戏；进入战斗后即非空）。
var _state: Dictionary = {}
## 存档目录，可注入（测试用临时目录，避免碰真存档 + 便于清理）。改它须在 add_child 前。
var _save_dir: String = DEFAULT_SAVE_DIR
## 世界 RngService（WT7a），惰性创建、Main 持有全程（同 TravelResolver CONTRACT「rng 由调用方持有，
## 跨多次出行累积游标，非每次出行重置」——世界屏每次 goto 都是新实例，故不能让屏持有）。「新游戏」重置
## 它（见 _on_new_game_requested），使新一局的世界流从确定性起点重新开始，同 next_seed 的「改它=改
## 新游戏第一场」精神。
var _world_rng: RngService = null
## Last image this Main actually loaded or wrote. Ordinary writers compare it under
## SaveManager's slot lock, so another Main cannot replace a pending RT checkpoint.
var _last_saved_state: Dictionary = {}
var _a_he_tea_receipt := ""
var _qinghe_inn_rest_receipt := ""
var _qinghe_market_receipt: Dictionary = {}
var _qinghe_consume_receipt: Dictionary = {}
var _consume_pending := false
var _qinghe_inn_rest_pending := false
var _qinghe_disturb_receipt: Dictionary = {}
var _qinghe_resident_violence_receipt: Dictionary = {}
var _qinghe_resident_violence_pending := false
var _encounter_receipt := ""
## Transient local-site position. It survives receipt refreshes and a battle return,
## but never enters GameState/save data and is cleared on enter/exit of the site.
var _encounter_position := Vector2(INF, INF)
var _encounter_area_id := "exterior"
## A successful physical field crossing may supply one authored reciprocal
## landing. Like the existing field pose, this is local navigation, not a save
## field. It is assigned only after the complete travel CAS succeeds.
var _encounter_arrival_port_id := ""
var _adjacent_edge_busy := false
## One pending Town atlas return. Local presentation only, never serialized.
var _town_navigation: Dictionary = {}
## 罪行目录（玩家犯案入口）：`{crime_id: ClCrimeDef}`，`_ready` 一次性加载、**只读全程不变**（同世界内容
## 是启动期装配一次的静态数据）。作 `ClCrimeLedger.commit` 的查表权威 + 世界屏「作恶」按钮的来源（经 goto
## WORLD 的 context 下推 {id, display_name} 列表，屏保持无数据加载）。加载失败（目录缺/文件坏）→ 空 dict
## 降级：世界屏「作恶」区为空、`_on_crime_requested` 的 commit 对未知 crime_id fail-loud（不崩）。
var _crime_defs: Dictionary = {}
## 物品目录（L9a）：`{item_id: LtItemDef}`，`_ready` 一次性加载、**只读全程不变**（同 _crime_defs）。
## 用途：① 把 `item.*` 翻成 display_name 交世界屏展示；② **L9b 起**作装备校验的查表权威
## （`_on_equip_requested` 据 def 的 `equip_slot`/`item_type` 走 `LtLootLedger.equip`）+ **装备投影的 items
## 目录**（`SkeletonWorldEncounter.build_setup` → `LtBuildAssembler.augment` 据 equipped 的 item id 查它）。
## 加载失败 → 空 dict 降级：世界屏显示裸 ID（同 SkeletonBattleLog._label 的裸 ID 兜底哲学）、行装区无按钮，不崩。
var _item_defs: Dictionary = {}
## 掉表目录（L9a）：`{loot_id: LtLootTableDef}`，同上只读。tile 的 `loot_tables[0]` 在此查表 → 交
## `SkeletonGameState.scavenge` 掷骰。加载失败 → 空 dict 降级：搜刮 fail-loud 停在原状态（不崩、不静默空掉落）。
var _loot_tables: Dictionary = {}
## 词条名表（V2）：`{status_id: display_name}`，`_ready` 一次性加载、**只读全程不变**（同 `_item_defs`）。
## 唯一用途 = 把装备 `grant_status_ids` 里的 `status.*` 翻成玩家看得懂的词条名（见 `_perk_name`）。
## **它只有名字、没有 def**（`SkeletonGameState.load_status_names` 那条注释解释了为什么）——展示链上
## 握不到 `max_stacks`/`dot`/`low_hp_attack_ramp`，故「在世界屏上算这条词条值多少」这条路物理上走不通。
## 加载失败 → 空 dict 降级：屏显示裸 `status.*` id（同 `_item_name` 的裸 ID 兜底哲学），不崩、不沉默。
var _status_names: Dictionary = {}
## 词条抗性表（R2）：`{status_id: {element: signed_bp}}`，`_ready` 一次性加载、**只读全程不变**（同上）。
## 唯一用途 = 世界屏「身上」那一行（`world_context` 的 `exposure` 键）：把玩家**此刻穿在身上的**词条
## 对各属性的抗性/罩门系数摆出来。**同样只有那一个字段、没有 def**（见 `load_status_resists` 的注释：
## 这条结构性防线一格没退——`max_stacks`/`dot`/`low_hp_attack_ramp` 在展示链上仍然够不着）。
## 加载失败 → 空 dict 降级：那一行整行不出现（不编数、不留半句话，同 `_preview_of` 的空 dict 档）。
var _status_resists: Dictionary = {}
## Combat's read-only presentation seam for build previews. Loaded once by the
## composition root, then passed through `world_context`; screens never load it.
var _combat_libs: Dictionary = {}
## **下一局开局要用的种子**（D-17a），可注入（`set_run_seed`，测试用）。`-1` = 未注入 → `_fresh_run_seed()`
## 现取时钟（见 `run_seed_from_clock`）。注入惯例照抄 `_save_dir`：测试注入一个固定值，于是
## 「每一局都不同」这条真实行为不会把测试变成靠真实时钟推进的抛硬币（见 `run_seed_from_clock` 的警告）。
var _run_seed: int = -1


## **全 lab 唯一的时钟读取点**（D-17a）。**没有它，`new_game` 的 run_seed 只能是常量 = 本棒等于没做**。
##
## 毫秒（≈1.78e12）——**必须 < 2^53**：存档是 JSON，`CoreNum.coerce_int` 只把「整数值的 float」回收成 int、
## **无量级守卫**（`f == floorf(f)` 对 9007199254740992.0 照样成立）。**不准改成 usec、不准塞 int64 hash**：
## **本棒实测**（`new_game(2^53+1)` → `SaveManager.save` → `load_latest`）的原样红字是
## 「完整性校验失败（期望 6b8f073b… 重算得 09e5441b…）」+「无可用存档（缺失/损坏/不可迁移）」——
## 即那一局**存不进去**，玩家回落上一份档。正向那一半由
## `test_game_state.test_a_millisecond_run_seed_survives_the_save_round_trip` 钉着。
## `maxi(..., 1)` 保证恒 ≥1（`is_valid` 要求 ≥0；系统时钟被设回 1970 之前时不产负种子）。
##
## **`check_rng.py` 拦不到 `Time.*`**（其文件头 §已知边界 明写「非 RNG 不确定源本门不拦」）——
## 故另有一道源码扫描门（`test_skeleton_main.test_only_one_place_in_main_reads_the_clock`）钉住
## 「`Time.` 只准出现在本函数」+「不准出现无参 `new_game()`」，守的是「将来第三个入口忘了传种子」
## 那种要跑满一局才看得见的缺陷。
static func run_seed_from_clock() -> int:
	return maxi(int(Time.get_unix_time_from_system() * 1000.0), 1)


func _ready() -> void:
	_crime_defs = SkeletonGameState.load_crime_defs()
	_item_defs = SkeletonGameState.load_item_defs()
	_loot_tables = SkeletonGameState.load_loot_tables()
	_status_names = SkeletonGameState.load_status_names()
	_status_resists = SkeletonGameState.load_status_resists()
	_combat_libs = BattleAssembler.load_libs()
	_open_menu()


## Local fixed-step clock requests integer minutes from detached rules. Neither
## frame delta nor wall time reaches gameplay arithmetic. Pauses discard debt.
func _physics_process(_delta: float) -> void:
	_advance_ledger_step()
	_advance_companion_step()
	_advance_bamboo_step()
	if _civil_time_paused():
		# A brief physical-map handoff pauses the same exploration clock without
		# discarding its already elapsed fraction. True menus/save/focus holds
		# retain the existing debt-discard policy.
		if not _adjacent_edge_clock_held():
			_civil_tick_phase = 0
		return
	_civil_tick_phase += 1
	if _civil_tick_phase < CIVIL_TICKS_PER_MINUTE:
		return
	_civil_tick_phase = 0
	_commit_civil_minute()


func _advance_bamboo_step() -> void:
	if not is_instance_valid(_current) or _current.is_queued_for_deletion() \
			or not _current is SkeletonEncounterTileScreen or _state.get("player_tile") != BambooFieldSource.TILE_ID \
			or _bamboo_context == null or _bamboo_live_visit.is_empty(): return
	var screen := _current as SkeletonEncounterTileScreen
	if screen.local_area_id() != "exterior":
		_bamboo_was_interior = true
		return
	if _civil_time_paused(): return
	if _bamboo_was_interior:
		var returned := BambooFieldVisit.reenter(_bamboo_context, _bamboo_live_visit, "keeper_return")
		if not returned.get("ok", false):
			_set_civil_save_hold(true)
			return
		_bamboo_live_visit = returned["visit"]
		_bamboo_was_interior = false
	var command := screen.bamboo_command()
	if command.is_empty(): return
	var stepped := BambooFieldVisit.step(_bamboo_context, _bamboo_live_visit, command)
	if not stepped.get("ok", false):
		_set_civil_save_hold(true)
		return
	_bamboo_live_visit = stepped["visit"]
	screen.apply_bamboo_projection(BambooFieldVisit.project(_bamboo_context, _bamboo_live_visit), command["run"], command["move"])


func _ensure_bamboo_visit(entry_id := "") -> bool:
	if _state.get("player_tile") != BambooFieldSource.TILE_ID or not _uses_hex_local_maps(_state) \
			or _has_pending_rt_attempt(_state): return false
	if _bamboo_context == null: _bamboo_context = BambooFieldSource.compile()
	if _bamboo_context == null: return false
	var visit := _bamboo_live_visit.duplicate(true) if not _bamboo_live_visit.is_empty() \
		else SkeletonGameState.bamboo_field_visit(_state)
	if visit.is_empty():
		visit = BambooFieldVisit.create(_bamboo_context, "spawn" if entry_id.is_empty() else entry_id)
	elif not entry_id.is_empty():
		var reentered := BambooFieldVisit.reenter(_bamboo_context, visit, entry_id)
		if not reentered.get("ok", false): return false
		visit = reentered["visit"]
	if not BambooFieldVisit.validate_snapshot(_bamboo_context, visit): return false
	# A local entry is one explicit reducer/save barrier; no per-tick disk writer.
	if visit != SkeletonGameState.bamboo_field_visit(_state):
		var planned := SkeletonGameState.plan_set_bamboo_field_visit(_state, _bamboo_context, visit)
		if not planned.get("ok", false): return false
		var previous_live := _bamboo_live_visit
		_bamboo_live_visit = {}
		var saved := _commit_ordinary(planned["candidate_state"])
		_bamboo_live_visit = previous_live
		if not saved: return false
	_bamboo_live_visit = visit.duplicate(true)
	return true


func _persist_bamboo_visit() -> bool:
	if _civil_save_held or _has_pending_rt_attempt(_state) or _bamboo_live_visit.is_empty() \
			or _state.get("player_tile") != BambooFieldSource.TILE_ID: return true
	if _bamboo_live_visit == SkeletonGameState.bamboo_field_visit(_state): return true
	var planned := SkeletonGameState.plan_set_bamboo_field_visit(_state, _bamboo_context, _bamboo_live_visit)
	if planned.get("ok", false) and _commit_ordinary(planned["candidate_state"]): return true
	_set_civil_save_hold(true, planned if planned.get("ok", false) else {})
	return false


func _adjacent_edge_clock_held() -> bool:
	return is_instance_valid(_current) and _current is SkeletonEncounterTileScreen \
		and _current_id == SkeletonScreen.ENCOUNTER and not _current.is_queued_for_deletion() \
		and _civil_window_focused and not _civil_save_held and not is_instance_valid(_build_workspace) \
		and not is_instance_valid(_rt_mounted_session) and not is_instance_valid(_d01_readiness_view) \
		and not _state.is_empty() and not _has_pending_rt_attempt(_state) \
		and CivilLifeProjection.enabled(_state) and SkeletonGameState.can_act(_state) \
		and (_current as SkeletonEncounterTileScreen).adjacent_edge_clock_hold()


func _civil_time_paused() -> bool:
	if _civil_save_held or is_instance_valid(_build_workspace) or _state.is_empty() or _has_pending_rt_attempt(_state) \
			or is_instance_valid(_rt_mounted_session) or is_instance_valid(_d01_readiness_view) \
			or not CivilLifeProjection.enabled(_state) or not SkeletonGameState.can_act(_state):
		return true
	if not is_instance_valid(_current) or _current.is_queued_for_deletion():
		return true
	if _current is SkeletonQingheTownScreen:
		return (_current as SkeletonQingheTownScreen).civil_time_paused()
	if _current is SkeletonEncounterTileScreen:
		return (_current as SkeletonEncounterTileScreen).civil_time_paused()
	if _current is LedgerExplorer or _current is CompanionExplorer:
		return not _civil_window_focused or is_instance_valid(_build_workspace)
	return true


func civil_clock_snapshot() -> Dictionary:
	return {"paused": _civil_time_paused(), "save_held": _civil_save_held,
		"phase": _civil_tick_phase, "ticks_per_minute": CIVIL_TICKS_PER_MINUTE}


func _notification(what: int) -> void:
	if what == NOTIFICATION_APPLICATION_FOCUS_OUT:
		_civil_window_focused = false
		_civil_joy_held.clear()
		_civil_tick_phase = 0
		_build_retry_held.clear()
		if is_instance_valid(_build_workspace):
			_build_workspace.reset_input_latches()
	elif what == NOTIFICATION_APPLICATION_FOCUS_IN:
		_civil_window_focused = true


## Save retry is a host-owned modal. Keep both mapped and raw controller input
## here so a paused local screen cannot activate a stale background action.
func _input(event: InputEvent) -> void:
	var joy_key := Vector2i(-1, -1)
	if event is InputEventJoypadButton:
		joy_key = Vector2i(event.device, (event as InputEventJoypadButton).button_index)
		if not event.is_pressed():
			_civil_joy_held.erase(joy_key)
	if not _civil_save_held:
		_build_modal_input(event)
		return
	if not _civil_save_held or not _civil_window_focused or _civil_retry_controls.size() != 2:
		return
	if not event.is_pressed() or event is InputEventMouseButton or event is InputEventMouseMotion:
		return
	get_viewport().set_input_as_handled()
	if event.is_echo() or (joy_key.x >= 0 and _civil_joy_held.has(joy_key)):
		return
	if joy_key.x >= 0:
		_civil_joy_held[joy_key] = true
	var owner := get_viewport().gui_get_focus_owner()
	var index := 1 if owner == _civil_retry_controls[1] else 0
	if event.is_action(&"ui_up") or event.is_action(&"ui_down") \
			or event.is_action(&"ui_left") or event.is_action(&"ui_right"):
		_civil_retry_controls[1 - index].grab_focus()
	elif event.is_action(&"ui_accept") or joy_key.y == JOY_BUTTON_A:
		_civil_retry_controls[index].pressed.emit()
	elif event.is_action(&"ui_cancel") or joy_key.y == JOY_BUTTON_B:
		_open_menu()


func _commit_civil_plan(plan: Dictionary) -> bool:
	if not bool(plan.get("ok", false)) \
			or String(plan.get("pre_state_hash", "")) != StateHash.of(_state) \
			or not plan.get("candidate_state") is Dictionary:
		return false
	var candidate: Dictionary = plan["candidate_state"]
	if not CivilLifeProjection.source_valid(candidate):
		return false
	# The planner's encoded cursor is authoritative. Never overwrite it with an
	# older host cache; only adopt it after the locked save succeeds.
	if not _commit_ordinary(candidate, null, false):
		return false
	_world_rng = null
	if plan.has("coin_before"):
		_qinghe_inn_rest_receipt = String(SkeletonBattleLog.QINGHE_TOWN_TEXT["civil_sleep_receipt"]) % [
			int(plan["minute_before"]) / 60, int(plan["minute_before"]) % 60,
			int(plan["minute_after"]) / 60, int(plan["minute_after"]) % 60,
			int(plan["coin_before"]), int(plan["coin_after"]),
			int(plan["hp_before"]), int(plan["hp_after"])]
	_refresh_civil_projection()
	return true


func _commit_civil_minute() -> bool:
	if not _adopt_civil_pursuit_if_safe():
		_set_civil_save_hold(true, {}, true)
		return false
	var plan := SkeletonGameState.plan_advance_civil_time(
		_state, 1, QingheTownLayout.life_geometry(), _working_world_rng(), _current_civil_response_pose())
	if _commit_civil_plan(plan):
		_set_civil_save_hold(false)
		return _begin_civil_pursuit_if_ready()
	if _current_id in [SkeletonScreen.TOWN, SkeletonScreen.ENCOUNTER, SkeletonScreen.ESCORT_LEDGER]:
		_set_civil_save_hold(true, plan)
	return false


func _refresh_civil_projection() -> void:
	if _current is SkeletonQingheTownScreen:
		(_current as SkeletonQingheTownScreen).refresh_civil_context(_town_context())
	elif _current is SkeletonEncounterTileScreen:
		(_current as SkeletonEncounterTileScreen).refresh_civil_context(encounter_context(_state))
	elif _current is LedgerExplorer or _current is CompanionExplorer:
		_current.call("sync_world", _state)


func _retry_civil_save() -> void:
	if not _civil_save_held: return
	if _civil_failed_plan.is_empty() and not _civil_pursuit_retry: return
	if not _civil_failed_plan.is_empty() and not _commit_civil_plan(_civil_failed_plan): return
	_set_civil_save_hold(false)
	if not _adopt_civil_pursuit_if_safe():
		_set_civil_save_hold(true, {}, true)
		return
	_begin_civil_pursuit_if_ready()


func _adopt_civil_pursuit_if_safe() -> bool:
	if _state.get("qinghe_town", {}).get("schema_version") != 4: return true
	if _has_pending_rt_attempt(_state): return true
	var plan := SkeletonGameState.plan_enable_civil_pursuit(_state, QingheTownLayout.life_geometry())
	return plan.get("ok", false) and _commit_civil_plan(plan)


## Ready is already durable. Failure retains that same job/pose/attempt sequence
## and holds exploration; retries cannot advance the civil clock past contact.
func _begin_civil_pursuit_if_ready() -> bool:
	if not _current is SkeletonQingheTownScreen or _has_pending_rt_attempt(_state) \
			or _state.get("qinghe_town", {}).get("schema_version") not in [5, 6, 7]: return true
	var contact := SkeletonGameState.civil_pursuit_contact(_state, QingheTownLayout.life_geometry())
	if not contact.get("ok", false):
		_rt_mounted_diagnostic = String(contact.get("diagnostic", "追捕现场无法核对"))
		_set_civil_save_hold(true, {}, true)
		return false
	if not contact.get("eligible", false): return true
	var planned: Dictionary
	if _state["qinghe_town"]["schema_version"] == 7:
		planned = InjuryCivilianTransaction.begin_pursuit(_state, QingheTownLayout.life_geometry(), contact, contact["player_pose"])
	else:
		planned = PersistentCivilianTransaction.begin_pursuit(_state, QingheTownLayout.life_geometry(), contact, contact["player_pose"]) \
			if _state["qinghe_town"]["schema_version"] == 6 else CivilPursuitTransaction.begin(_state, QingheTownLayout.life_geometry(), contact, contact["player_pose"])
	if not _commit_civilian_plan(planned):
		_set_civil_save_hold(true, {}, true)
		return false
	_set_civil_save_hold(false)
	var mounted := _mount_saved_civilian(_state)
	if not mounted.get("ok", false):
		_rt_mounted_diagnostic = String(mounted.get("diagnostic", "追捕接战载入失败"))
		_open_menu()
		return false
	return true


func _set_civil_save_hold(held: bool, failed_plan: Dictionary = {}, pursuit_retry := false) -> void:
	_civil_save_held = held
	_civil_pursuit_retry = held and pursuit_retry
	_civil_retry_controls.clear()
	_civil_joy_held.clear()
	_civil_failed_plan = failed_plan.duplicate(true) if held else {}
	_civil_tick_phase = 0
	_refresh_build_host_hold()
	if is_instance_valid(_civil_retry_layer):
		_civil_retry_layer.queue_free()
		_civil_retry_layer = null
	if not held:
		return
	_civil_retry_layer = CanvasLayer.new()
	_civil_retry_layer.layer = 100
	add_child(_civil_retry_layer)
	var blocker := Control.new()
	blocker.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	blocker.mouse_filter = Control.MOUSE_FILTER_STOP
	_civil_retry_layer.add_child(blocker)
	var panel := PanelContainer.new()
	panel.position = Vector2(112, 106)
	panel.size = Vector2(416, 148)
	panel.theme = preload("res://assets/themes/pixel_theme.tres")
	blocker.add_child(panel)
	var box := VBoxContainer.new()
	panel.add_child(box)
	var label := Label.new()
	label.text = "时间保存未成功，探索已暂停。\n原有进度保留；重试或返回菜单重新读取。"
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	box.add_child(label)
	var retry := Button.new()
	retry.text = "重试保存"
	retry.pressed.connect(_retry_civil_save)
	box.add_child(retry)
	var menu := Button.new()
	menu.text = "返回菜单"
	menu.pressed.connect(_open_menu)
	box.add_child(menu)
	_civil_retry_controls.assign([retry, menu])
	retry.grab_focus()


## 注入存档目录（测试用）。须在 add_child（触发 _ready）之前调用。
func set_save_dir(dir: String) -> void:
	_save_dir = dir


## 注入「下一局开局用的种子」（D-17a，测试用；同 `set_save_dir` 的注入惯例）。
## **测试必须注入**：不注入的话每次 `new_game` 都取一次时钟 → 断言只能写成「两局种子不同」，
## 而 Windows 计时器 15.6 ms 分辨率会让那种断言**间歇性变红**，而**一条会随机变红的门会训练所有人忽略它**。
func set_run_seed(s: int) -> void:
	_run_seed = s


## 开一局要用的种子：注入过就用注入值，否则现取时钟（`run_seed_from_clock`）。
## **两个入口共用它**（「新游戏」+「世界」按钮的无档回落）—— 不共用的话「世界」那颗按钮仍走写死的剧本。
func _fresh_run_seed() -> int:
	return _run_seed if _run_seed >= 0 else run_seed_from_clock()


# ---------- 查询（单测钩）----------

func current_screen_id() -> String:
	return RT_PENDING_SCREEN_ID if is_instance_valid(_rt_mounted_session) else _current_id


func current_screen() -> SkeletonScreen:
	# The RT Control is intentionally outside the legacy SkeletonScreen router.
	return _current


func mounted_rt_session() -> RtBattleSession:
	return _rt_mounted_session if is_instance_valid(_rt_mounted_session) else null


func mounted_rt_diagnostic() -> String:
	return _rt_mounted_diagnostic


func game_state() -> Dictionary:
	return _state


## 世界 RngService 惰性取用（首次调用才真正开流，同 has_save/_peek_save 的惰性风格）。
## **惰性创建时据当前 `_state` 的存档游标恢复**（codex 评审 finding #1）：新游戏/旧档无游标 → 空快照 →
## restore_cursors 空 dict 为 no-op，世界流仍从 BASE_SEED 起；若首次移动在消费后失败，AR1 会把「已实例化但停在派生起点」的 world 游标落盘，重载它与空快照的未来语义等价；读档续玩 → 从
## 退出前的游标续接（重载后未来的遭遇掷骰与不中断连玩逐位一致）。**须在惰性首次创建前把 `_world_rng` 置空**
## （见 `_on_continue_requested`/`_on_world_requested` 采纳新 state 时的 reset），否则会复用上一局的游标。
##
## **D-17a：根种子改读 `SkeletonGameState.run_seed(_state)`，不再是编译期常量 `BASE_SEED`。**
## 这是整棒唯一让 run seed 真正生效于**世界线**的一行 —— 缺了它，换一局只换首战种子，
## 「什么时候撞上遭遇」仍逐位相同（44 条世界线塌成 4 个结局）。
## 老档（无 `run_seed` 键）→ `run_seed()` 返回 `BASE_SEED` → 与改动前逐位相同。
func _get_world_rng() -> RngService:
	if _world_rng == null:
		_world_rng = RngService.new(SkeletonGameState.run_seed(_state))
		var saved: Variant = _state.get(SkeletonGameState.RNG_CURSORS_KEY, {})
		if saved is Dictionary and not (saved as Dictionary).is_empty():
			_world_rng.restore_cursors(SkeletonGameState.decode_rng_cursors(saved))
	return _world_rng


func _working_world_rng() -> RngService:
	var working := RngService.new(SkeletonGameState.run_seed(_state))
	var cursors: Dictionary = _world_rng.snapshot_cursors() if _world_rng != null \
		else SkeletonGameState.decode_rng_cursors(
			_state.get(SkeletonGameState.RNG_CURSORS_KEY, {}))
	working.restore_cursors(cursors)
	return working


## 世界流的**真实**根种子（单测钩，D-17a）。**刻意返回 `_get_world_rng().world_seed()` 而不是
## Main 缓存的 `_run_seed`/`_state` 里那个值** —— 钩子与被测对象分叉正是 D3 的病灶形状：
## 一个读缓存副本的钩子，在「种子没真的喂进 RngService」时**照样绿**。
func world_rng_seed() -> int:
	return _get_world_rng().world_seed()


## Detached B02 planning seam. It allocates from the existing named battle
## stream on a clone; merely inspecting or repeating a request never consumes
## Main's live RNG. This helper is intentionally not wired to a world signal
## while B01 source content and alley geometry remain blocked.
func _plan_rt_sparring_attempt(request: Dictionary) -> Dictionary:
	var base := _rt_sparring_transaction_base()
	var request_error := _rt_sparring_request_error(base, request)
	if not request_error.is_empty():
		return {"ok": false, "diagnostic": request_error}
	var active: Dictionary = base[SkeletonGameState.ACTIVE_BATTLE_KEY]
	if not active.is_empty():
		if _rt_active_matches_request(active, request):
			if SaveManager.latest_matches(_save_dir, StateHash.of(base),
					SkeletonGameState.save_state_migrations()):
				return {"ok": true, "already_pending": true,
					"active_battle": active.duplicate(true)}
			return {"ok": false, "diagnostic": "pending battle save changed before retry"}
		return {"ok": false, "diagnostic": "another realtime battle attempt is already pending"}
	if String(request["source_world_hash"]) != StateHash.of(base):
		return {"ok": false, "diagnostic": "world setup is stale; inspect the live duel again"}
	return _make_rt_sparring_attempt_plan(base, request)


## Atomically publish one pending attempt before any future scene mount. This
## persists the frozen world, post-allocation RNG cursor and checkpoint in the
## same SaveManager image. A caller may mount only after {ok:true}; this method
## itself never routes, resolves, settles or grants a result.
func _commit_rt_sparring_pending(plan: Dictionary) -> Dictionary:
	var base := _rt_sparring_transaction_base()
	var active: Dictionary = base.get(SkeletonGameState.ACTIVE_BATTLE_KEY, {})
	if not active.is_empty():
		if _rt_plan_matches_active(plan, active):
			if SaveManager.latest_matches(_save_dir, StateHash.of(base),
					SkeletonGameState.save_state_migrations()):
				return {"ok": true, "already_pending": true,
					"active_battle": active.duplicate(true)}
			return {"ok": false, "diagnostic": "pending battle save changed before retry"}
		return {"ok": false, "diagnostic": "a different pending battle already owns this world save"}
	if not _rt_has_exact_keys(plan, RT_SPARRING_PLAN_KEYS) \
			or typeof(plan.get("intent", null)) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "attempt plan shape is invalid"}
	var intent: Dictionary = plan["intent"]
	var request_error := _rt_sparring_request_error(base, intent)
	if not request_error.is_empty() or String(intent.get("source_world_hash", "")) != StateHash.of(base):
		return {"ok": false, "diagnostic": request_error if not request_error.is_empty() \
			else "world setup changed before pending save"}
	var expected_plan := _make_rt_sparring_attempt_plan(base, intent)
	if not bool(expected_plan.get("ok", false)) \
			or StateHash.of(expected_plan) != StateHash.of(plan):
		return {"ok": false, "diagnostic": "attempt plan is stale or was changed"}
	var opening: Dictionary = WorldSparringPendingBridge.build_opening_checkpoint(
		plan, intent, base)
	if not bool(opening.get("ok", false)):
		return {"ok": false, "diagnostic": "initial RT factory setup is invalid: %s" % String(
			opening.get("diagnostic", "factory setup failed"))}
	var checkpoint_payload := String(opening["checkpoint_payload"])
	var checkpoint_inspection: Dictionary = WorldSparringPreflightAdapter.inspect_checkpoint_payload(
		checkpoint_payload)
	if not bool(checkpoint_inspection.get("ok", false)):
		return {"ok": false, "diagnostic": "initial RT checkpoint is invalid: %s" % String(
			checkpoint_inspection.get("diagnostic", "checkpoint inspection failed"))}
	var checkpoint_state: Dictionary = checkpoint_inspection["state"]
	var checkpoint_actors: Variant = checkpoint_state.get("actors", null)
	var checkpoint_player: Variant = checkpoint_actors.get(String(intent["player_actor_id"]), null) \
		if typeof(checkpoint_actors) == TYPE_DICTIONARY else null
	if String(checkpoint_state.get("battle_id", "")) != String(plan["battle_id"]) \
			or int(checkpoint_state.get("combat_tick", -1)) != 0 \
			or not String(checkpoint_state.get("terminal_result", "")).is_empty() \
			or int(checkpoint_state.get("world_seed", -1)) != int(plan["seed"]) \
			or String(checkpoint_state.get("scenario_id", "")) != String(intent["scenario_id"]) \
			or String(checkpoint_state.get("content_hash", "")) != String(intent["content_hash"]) \
			or String(checkpoint_state.get("ruleset_id", "")) != String(intent["ruleset_id"]) \
			or int(checkpoint_state.get("ruleset_version", -1)) != int(intent["ruleset_version"]) \
			or typeof(checkpoint_actors) != TYPE_DICTIONARY \
			or typeof(checkpoint_player) != TYPE_DICTIONARY \
			or String((checkpoint_player as Dictionary).get("side", "")) != "player":
		return {"ok": false, "diagnostic": "initial RT checkpoint identity does not match the attempt plan"}

	var candidate_base := base.duplicate(true)
	candidate_base[SkeletonGameState.RNG_CURSORS_KEY] = plan["rng_cursors_after"].duplicate(true)
	var attempt_seq := int(plan["attempt_seq"])
	var battle_id := String(plan["battle_id"])
	var record := {
		"schema_version": SkeletonGameState.RT_ACTIVE_BATTLE_SCHEMA_VERSION,
		"battle_id": battle_id,
		"attempt_seq": attempt_seq,
		"seed": int(plan["seed"]),
		"context_kind": SkeletonGameState.RT_SPARRING_CONTEXT_KIND,
		"encounter_id": String(intent["encounter_id"]),
		"participant_map": intent["participant_map"].duplicate(true),
		"player_actor_id": String(intent["player_actor_id"]),
		"world_revision_hash": SkeletonGameState.rt_battle_world_revision_hash(candidate_base),
		"mapping_version": int(intent["mapping_version"]),
		"setup_hash": StateHash.of(intent["setup_snapshot"]),
		"ruleset_id": String(intent["ruleset_id"]),
		"ruleset_version": int(intent["ruleset_version"]),
		"content_hash": String(intent["content_hash"]),
		"content_directory": String(intent["content_directory"]),
		"scenario_id": String(intent["scenario_id"]),
		"setup_snapshot": intent["setup_snapshot"].duplicate(true),
		"checkpoint_payload": checkpoint_payload,
		"checkpoint_seq": 0,
		"return_context": intent["return_context"].duplicate(true),
		"frozen_cost_policy": SkeletonGameState.rt_sparring_frozen_cost_policy(),
	}
	var seq_delta := WorldDelta.from_dict({
		"target_path": SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY,
		"op": "add", "value": 1,
		"source_system": "skeleton_main",
		"reason": "rt_sparring_attempt_allocate",
	})
	if seq_delta == null:
		return {"ok": false, "diagnostic": "attempt counter delta could not be built"}
	var candidate_v: Variant = Reducer.apply_with_dictionary_inserts(candidate_base,
		[seq_delta], [{"target_path": "", "key": SkeletonGameState.ACTIVE_BATTLE_KEY,
			"value": record}])
	if typeof(candidate_v) != TYPE_DICTIONARY or not SkeletonGameState.is_valid(candidate_v):
		return {"ok": false, "diagnostic": "pending battle candidate failed GameState validation"}
	var candidate: Dictionary = candidate_v
	if not SaveManager.save_if_latest_matches(_save_dir, StateHash.of(base), candidate,
			SkeletonGameState.save_state_migrations()):
		return {"ok": false, "diagnostic": "pending battle save failed; the current world and attempt remain unchanged"}

	_state = candidate
	_last_saved_state = candidate.duplicate(true)
	_world_rng = RngService.new(SkeletonGameState.run_seed(candidate))
	_world_rng.restore_cursors(SkeletonGameState.decode_rng_cursors(
		candidate.get(SkeletonGameState.RNG_CURSORS_KEY, {})))
	return {"ok": true, "already_pending": false, "active_battle": record.duplicate(true)}


## Ordinary entry uses the real source producer and a detached named-stream clone.
## The one reducer candidate saves seed/cursor, source pins and opening before mount.
func _begin_rt_ordinary_pending(trigger_id: String) -> Dictionary:
	if is_instance_valid(_build_workspace):
		return {"ok": false, "diagnostic": "请先关闭配置，再迎战"}
	var base := _rt_sparring_transaction_base()
	if not SkeletonGameState.is_valid(base):
		return {"ok": false, "diagnostic": "ordinary source world is invalid"}
	var existing: Dictionary = base[SkeletonGameState.ACTIVE_BATTLE_KEY]
	if not existing.is_empty():
		if _is_ordinary_rt_active(existing) and String(existing["trigger_id"]) == trigger_id \
				and WorldEncounterRegistry.can_offer_resume(base) \
				and SaveManager.latest_matches(_save_dir, StateHash.of(base),
					SkeletonGameState.save_state_migrations()):
			return {"ok": true, "already_pending": true, "active_battle": existing.duplicate(true)}
		return {"ok": false, "diagnostic": "another pending attempt owns the saved world"}
	var seq: int = int(base[SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY])
	if seq >= SkeletonGameState.INT64_MAX:
		return {"ok": false, "diagnostic": "ordinary attempt sequence cannot advance"}
	var admitted: Dictionary = WorldEncounterRegistry.plan_start(base, trigger_id)
	if not bool(admitted.get("ok", false)) or not bool(admitted.get("source_mapping_complete", false)):
		return {"ok": false, "diagnostic": String(admitted.get("diagnostic", "ordinary source is unavailable"))}
	var request: Dictionary = admitted["request"]
	if String(request.get("source_world_hash", "")) != StateHash.of(base):
		return {"ok": false, "diagnostic": "ordinary source world changed before allocation"}
	var reward: Dictionary = WorldEncounterRewards.describe(trigger_id)
	if not bool(reward.get("ok", false)):
		return {"ok": false, "diagnostic": String(reward.get("diagnostic", "ordinary reward source is unavailable"))}
	var rng := RngService.new(SkeletonGameState.run_seed(base))
	rng.restore_cursors(SkeletonGameState.decode_rng_cursors(base[SkeletonGameState.RNG_CURSORS_KEY]))
	var seed: int = (rng.stream(RT_SPARRING_BATTLE_STREAM) as RngStream).next_int(0, 2147483647)
	var cursors: Dictionary = SkeletonGameState.encode_rng_cursors(rng.snapshot_cursors())
	var battle_id: String = "rt.battle.d01_mass_grave_%06d" % seq
	var opening: Dictionary = WorldEncounterRegistry.build_opening(base, request, battle_id, seed)
	if not bool(opening.get("ok", false)):
		return {"ok": false, "diagnostic": String(opening.get("diagnostic", "ordinary opening failed"))}
	var checkpoint: Dictionary = opening["state"]
	if not _rt_checkpoint_matches_active(checkpoint, {
			"battle_id": battle_id, "seed": seed, "scenario_id": request["scenario_id"],
			"content_hash": request["content_hash"], "ruleset_id": request["ruleset_id"],
			"ruleset_version": request["ruleset_version"], "player_actor_id": request["player_actor_id"]}) \
			or int(checkpoint.get("combat_tick", -1)) != 0 \
			or not String(checkpoint.get("terminal_result", "")).is_empty():
		return {"ok": false, "diagnostic": "ordinary opening identity is invalid"}
	# This image computes the frozen revision only. The published world below is
	# produced from the authentic base by one reducer batch, including its cursor.
	var frozen_image: Dictionary = base.duplicate(true)
	frozen_image[SkeletonGameState.RNG_CURSORS_KEY] = cursors.duplicate(true)
	var record: Dictionary = {
		"schema_version": SkeletonGameState.RT_ORDINARY_ACTIVE_BATTLE_SCHEMA_VERSION,
		"battle_id": battle_id, "attempt_seq": seq, "seed": seed,
		"context_kind": SkeletonGameState.RT_ORDINARY_CONTEXT_KIND,
		"trigger_id": trigger_id, "encounter_id": request["encounter_id"],
		"source_admission_id": request["source_admission_id"],
		"participant_map": request["participant_map"].duplicate(true),
		"player_actor_id": request["player_actor_id"],
		"world_revision_hash": SkeletonGameState.rt_battle_world_revision_hash(frozen_image),
		"mapping_version": request["mapping_version"], "setup_hash": admitted["setup_hash"],
		"ruleset_id": request["ruleset_id"], "ruleset_version": request["ruleset_version"],
		"content_hash": request["content_hash"], "content_directory": request["content_directory"],
		"scenario_id": request["scenario_id"], "setup_snapshot": request["setup_snapshot"].duplicate(true),
		"checkpoint_payload": opening["checkpoint_payload"], "checkpoint_seq": 0,
		"return_context": request["return_context"].duplicate(true),
		"reward_snapshot": reward["reward_snapshot"].duplicate(true),
		"frozen_cost_policy": SkeletonGameState.rt_ordinary_frozen_cost_policy(),
	}
	var deltas: Array = [
		WorldDelta.from_dict({"target_path": SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY,
			"op": "add", "value": 1, "source_system": "skeleton_main",
			"reason": "rt_ordinary_attempt_allocate"}),
	]
	if deltas.has(null):
		return {"ok": false, "diagnostic": "ordinary allocation deltas are invalid"}
	var candidate_v: Variant = Reducer.apply_with_dictionary_transitions(base, deltas, [
		{"target_path": "", "key": SkeletonGameState.ACTIVE_BATTLE_KEY,
			"expected": {}, "value": record},
		{"target_path": "", "key": SkeletonGameState.RNG_CURSORS_KEY,
			"expected": base[SkeletonGameState.RNG_CURSORS_KEY], "value": cursors},
	])
	if typeof(candidate_v) != TYPE_DICTIONARY or not SkeletonGameState.is_valid(candidate_v):
		return {"ok": false, "diagnostic": "ordinary pending reducer candidate is invalid"}
	var candidate: Dictionary = candidate_v
	if not SaveManager.save_if_latest_matches(_save_dir, StateHash.of(base), candidate,
			SkeletonGameState.save_state_migrations()):
		return {"ok": false, "diagnostic": "ordinary pending save failed or became stale"}
	_state = candidate
	_last_saved_state = candidate.duplicate(true)
	_world_rng = RngService.new(SkeletonGameState.run_seed(candidate))
	_world_rng.restore_cursors(SkeletonGameState.decode_rng_cursors(candidate[SkeletonGameState.RNG_CURSORS_KEY]))
	return {"ok": true, "already_pending": false, "active_battle": record.duplicate(true)}


static func _is_ordinary_rt_active(active: Dictionary) -> bool:
	return int(active.get("schema_version", 0)) == SkeletonGameState.RT_ORDINARY_ACTIVE_BATTLE_SCHEMA_VERSION \
		and String(active.get("context_kind", "")) == SkeletonGameState.RT_ORDINARY_CONTEXT_KIND


static func _is_companion_rt_active(active: Dictionary) -> bool:
	return active.get("schema_version") == CompanionProtocol.ACTIVE_SCHEMA_VERSION and active.get("context_kind") == CompanionProtocol.CONTEXT_KIND


static func _is_ledger_rt_active(active: Dictionary) -> bool:
	return active.get("schema_version") == LedgerProtocol.ACTIVE_SCHEMA_VERSION \
		and active.get("context_kind") == LedgerProtocol.CONTEXT_KIND


static func _is_bamboo_rt_active(active: Dictionary) -> bool:
	return typeof(active.get("schema_version")) == TYPE_INT and active["schema_version"] == BambooProtocol.ACTIVE_SCHEMA_VERSION \
		and active.get("context_kind") == BambooProtocol.CONTEXT_KIND


static func _is_civilian_rt_active(active: Dictionary) -> bool:
	if active.get("schema_version") == InjuryCivilianProtocol.ACTIVE_SCHEMA_VERSION:
		return active.get("context_kind") == InjuryCivilianProtocol.CONTEXT_KIND
	if active.get("schema_version") == PersistentCivilianProtocol.ACTIVE_SCHEMA_VERSION:
		return active.get("context_kind") == PersistentCivilianProtocol.CONTEXT_KIND
	return (active.get("schema_version", 0) == CivilPursuitProtocol.ACTIVE_SCHEMA_VERSION and active.get("context_kind", "") == CivilPursuitProtocol.CONTEXT_KIND) or (active.get("schema_version", 0) == CivilianProtocol.ACTIVE_SCHEMA_VERSION and active.get("context_kind", "") == CivilianProtocol.CONTEXT_KIND) or (active.get("schema_version", 0) in [LocalCivilianProtocol.ACTIVE_SCHEMA_VERSION, LocalProfessionProtocol.ACTIVE_SCHEMA_VERSION, CivilResponseProtocol.ACTIVE_SCHEMA_VERSION] and active.get("context_kind", "") == LocalCivilianProtocol.CONTEXT_KIND)


static func _civilian_transaction(active: Dictionary) -> GDScript:
	if active.get("schema_version") == InjuryCivilianProtocol.ACTIVE_SCHEMA_VERSION: return InjuryCivilianTransaction
	if active.get("schema_version") == PersistentCivilianProtocol.ACTIVE_SCHEMA_VERSION: return PersistentCivilianTransaction
	if active.get("schema_version", 0) == CivilPursuitProtocol.ACTIVE_SCHEMA_VERSION: return CivilPursuitTransaction
	if active.get("schema_version", 0) == CivilResponseProtocol.ACTIVE_SCHEMA_VERSION: return CivilResponseTransaction
	return LocalCivilianTransaction if active.get("schema_version", 0) in [LocalCivilianProtocol.ACTIVE_SCHEMA_VERSION, LocalProfessionProtocol.ACTIVE_SCHEMA_VERSION] else CivilianTransaction


## Main is the sole disk/CAS owner. A failed candidate is not adopted; the
## session retains the exact segment and stops before another simulation step.
func _commit_civilian_plan(planned: Dictionary) -> bool:
	if not planned.get("ok", false):
		_rt_mounted_diagnostic = String(planned.get("diagnostic", "现场冲突保存失败"))
		return false
	var base := _rt_sparring_transaction_base()
	if StateHash.of(base) != planned["pre_state_hash"]: return false
	if planned.get("already_committed", false):
		return SaveManager.latest_matches(_save_dir, StateHash.of(base), SkeletonGameState.save_state_migrations())
	var candidate: Dictionary = planned["candidate_state"]
	if not SkeletonGameState.is_valid(candidate) or not SaveManager.save_if_latest_matches(
			_save_dir, StateHash.of(base), candidate, SkeletonGameState.save_state_migrations()): return false
	_state = candidate
	_last_saved_state = candidate.duplicate(true)
	if _is_bamboo_rt_active(base.get(SkeletonGameState.ACTIVE_BATTLE_KEY, {})):
		_bamboo_live_visit = SkeletonGameState.bamboo_field_visit(candidate)
	_world_rng = RngService.new(SkeletonGameState.run_seed(candidate))
	_world_rng.restore_cursors(SkeletonGameState.decode_rng_cursors(candidate[SkeletonGameState.RNG_CURSORS_KEY]))
	return true


func _begin_civilian_from_town(town: SkeletonQingheTownScreen, target_id: String, binding: String) -> void:
	var handoff: Dictionary = town.civilian_act_handoff(target_id, binding)
	if not handoff.get("ok", false):
		_release_qinghe_resident_violence_intent()
		return
	var base := _rt_sparring_transaction_base()
	var enabled := SkeletonGameState.plan_enable_civil_response(base, QingheTownLayout.life_geometry(), handoff["return_context"])
	if not enabled.get("ok", false) or not _commit_civilian_plan(enabled):
		_release_qinghe_resident_violence_intent()
		return
	if not _adopt_civil_pursuit_if_safe():
		_release_qinghe_resident_violence_intent()
		return
	if not _persist_civil_response_pose() or not _adopt_resident_injury_if_safe():
		_release_qinghe_resident_violence_intent()
		return
	base = _rt_sparring_transaction_base()
	var planned: Dictionary
	if base["qinghe_town"]["schema_version"] == 7:
		var response := InjuryCivilianSource.project_source(base, QingheTownLayout.life_geometry(), handoff["scene_binding"], "response")
		planned = InjuryCivilianTransaction.begin_response(base, QingheTownLayout.life_geometry(), handoff["scene_binding"], handoff["return_context"]) \
			if response.get("ok", false) else InjuryCivilianTransaction.begin(base, QingheTownLayout.life_geometry(), handoff["scene_binding"], handoff["return_context"])
	elif base["qinghe_town"]["schema_version"] == 6:
		var response := PersistentCivilianSource.project_source(base, QingheTownLayout.life_geometry(), handoff["scene_binding"], "response")
		planned = PersistentCivilianTransaction.begin_response(base, QingheTownLayout.life_geometry(), handoff["scene_binding"], handoff["return_context"]) \
			if response.get("ok", false) else PersistentCivilianTransaction.begin(base, QingheTownLayout.life_geometry(), handoff["scene_binding"], handoff["return_context"])
	else:
		var response := CivilResponseSource.project_source(base, QingheTownLayout.life_geometry(), handoff["scene_binding"])
		planned = CivilResponseTransaction.begin(base, QingheTownLayout.life_geometry(),
			handoff["scene_binding"], handoff["return_context"]) if response.get("ok", false) else LocalCivilianTransaction.begin_profession(
			base, QingheTownLayout.life_geometry(), handoff["scene_binding"], handoff["return_context"])
	if not _commit_civilian_plan(planned):
		_release_qinghe_resident_violence_intent()
		return
	var mounted := _mount_saved_civilian(_state)
	if not mounted.get("ok", false):
		_rt_mounted_diagnostic = String(mounted.get("diagnostic", "现场冲突载入失败"))
		_open_menu()


func _mount_saved_civilian(base: Dictionary) -> Dictionary:
	if is_instance_valid(_rt_mounted_session) or not SkeletonGameState.is_valid(base) \
			or not SaveManager.latest_matches(_save_dir, StateHash.of(base), SkeletonGameState.save_state_migrations()):
		return {"ok": false, "diagnostic": "civilian saved world changed before mount"}
	var prepared: Dictionary = _civilian_transaction(base.get(SkeletonGameState.ACTIVE_BATTLE_KEY, {})).prepare(base, QingheTownLayout.life_geometry())
	if not prepared.get("ok", false): return prepared
	_state = base.duplicate(true)
	_last_saved_state = base.duplicate(true)
	_world_rng = null
	var active: Dictionary = base[SkeletonGameState.ACTIVE_BATTLE_KEY]
	var town := _current as SkeletonQingheTownScreen
	if town == null:
		town = (SCREENS[SkeletonScreen.TOWN] as PackedScene).instantiate() as SkeletonQingheTownScreen
		if town == null: return {"ok": false, "diagnostic": "civilian Town scene is unavailable"}
		_drop_current()
		_connect(town)
		town.enter(_town_context())
		add_child(town)
		_current = town
		_current_id = SkeletonScreen.TOWN
	town.refresh_civil_context(_town_context())
	if not town.restore_civilian_act_bookmark(active["return_context"]):
		return {"ok": false, "diagnostic": "civilian saved Town bookmark cannot restore"}
	var is_local: bool = active["schema_version"] in [LocalCivilianProtocol.ACTIVE_SCHEMA_VERSION, LocalProfessionProtocol.ACTIVE_SCHEMA_VERSION, CivilResponseProtocol.ACTIVE_SCHEMA_VERSION, CivilPursuitProtocol.ACTIVE_SCHEMA_VERSION, PersistentCivilianProtocol.ACTIVE_SCHEMA_VERSION, InjuryCivilianProtocol.ACTIVE_SCHEMA_VERSION]
	town.begin_civilian_act_handoff(active["participant_map"].get("resident", active["participant_map"].get("officer", CivilianSource.TARGET_ID)))
	var scene := load("res://game/battle/local_civilian_session.tscn" if is_local else "res://game/battle/civilian_teahouse_session.tscn") as PackedScene
	if scene == null: return {"ok": false, "diagnostic": "civilian presentation is unavailable"}
	var session := scene.instantiate() as RtBattleSession
	if session == null: return {"ok": false, "diagnostic": "civilian presentation has no RT session"}
	_rt_mount_generation += 1
	var generation := _rt_mount_generation
	_rt_mounted_session = session
	_rt_mounted_battle_id = active["battle_id"]
	_rt_mounted_attempt_seq = active["attempt_seq"]
	_rt_mounted_return_context = active["return_context"].duplicate(true)
	_rt_mounted_exit_busy = false
	var sink := Callable(self, "_mounted_rt_checkpoint_sink").bind(generation, session,
		String(active["battle_id"]), int(active["attempt_seq"]))
	session.configure_materialized_pending_entry(_rt_pending_context(active), prepared["content"], sink)
	session.call("configure_civilian_town", town, active["setup_snapshot"]["geometry_projection"])
	if is_local:
		if active["schema_version"] in [PersistentCivilianProtocol.ACTIVE_SCHEMA_VERSION, InjuryCivilianProtocol.ACTIVE_SCHEMA_VERSION]:
			var profiles := {}
			for role: String in active["setup_snapshot"]["source_participants"]:
				profiles[role] = active["setup_snapshot"]["source_participants"][role]["combat_profile"].get("profession_pack", {}).duplicate(true)
			session.call("configure_persistent_participants", active["participant_map"], profiles,
				active["setup_snapshot"]["civilian_mode"], active["setup_snapshot"]["reserved_bodies"])
		elif active["schema_version"] == CivilPursuitProtocol.ACTIVE_SCHEMA_VERSION:
			var profiles := {}
			for role: String in active["setup_snapshot"]["source_participants"]:
				profiles[role] = active["setup_snapshot"]["source_participants"][role]["combat_profile"].get("profession_pack", {}).duplicate(true)
			session.call("configure_pursuit_participants", active["participant_map"], profiles)
		elif active["schema_version"] == CivilResponseProtocol.ACTIVE_SCHEMA_VERSION:
			var profiles := {}
			for role: String in ["resident", "reporter", "officer"]:
				profiles[role] = active["setup_snapshot"]["response_participants"][role]["combat_profile"].get("profession_pack", {}).duplicate(true)
			session.call("configure_local_resident", active["participant_map"]["resident"], profiles["resident"])
			session.call("configure_response_participants", active["participant_map"], profiles)
		elif active["schema_version"] == LocalProfessionProtocol.ACTIVE_SCHEMA_VERSION:
			session.call("configure_local_resident", active["participant_map"]["resident"],
				active["setup_snapshot"]["resident_combat_profile"].get("profession_pack", {}).duplicate(true))
		else:
			session.call("configure_local_resident", active["participant_map"]["resident"])
	session.exit_requested.connect(Callable(self, "_on_mounted_rt_exit_requested").bind(
		generation, session, String(active["battle_id"]), int(active["attempt_seq"])))
	session.connect("pending_menu_requested", Callable(self, "_on_civilian_pending_menu_requested").bind(
		generation, session, String(active["battle_id"]), int(active["attempt_seq"])))
	add_child(session)
	if session.state.is_empty() or not _rt_checkpoint_matches_active(session.state, active):
		_unmount_rt_session()
		return {"ok": false, "diagnostic": "civilian checkpoint restore failed"}
	return {"ok": true, "session": session, "battle_id": active["battle_id"], "attempt_seq": active["attempt_seq"]}


func _on_civilian_pending_menu_requested(generation: int, session: RtBattleSession,
		battle_id: String, attempt_seq: int) -> void:
	if not _mounted_rt_callback_current(generation, session, battle_id, attempt_seq): return
	var base := _rt_sparring_transaction_base()
	var prepared: Dictionary = _civilian_transaction(base.get(SkeletonGameState.ACTIVE_BATTLE_KEY, {})).prepare(base, QingheTownLayout.life_geometry())
	if not prepared.get("ok", false) or prepared["state"] != session.state \
			or not SaveManager.latest_matches(_save_dir, StateHash.of(base), SkeletonGameState.save_state_migrations()):
		_rt_mounted_retry("待续战斗尚未保存；保留当前现场")
		return
	_unmount_rt_session()
	_open_menu()


func _finish_civilian_exit() -> void:
	var base := _rt_sparring_transaction_base()
	var active: Dictionary = base[SkeletonGameState.ACTIVE_BATTLE_KEY]
	if active["return_context"] != _rt_mounted_return_context:
		_rt_mounted_retry("现场返回位置已变化；保留战斗")
		return
	var prepared: Dictionary = _civilian_transaction(base.get(SkeletonGameState.ACTIVE_BATTLE_KEY, {})).prepare(base, QingheTownLayout.life_geometry())
	if not prepared.get("ok", false):
		_rt_mounted_retry(String(prepared.get("diagnostic", "现场存档校验失败")))
		return
	var checkpoint: Dictionary = prepared["state"]
	var withdrawal := String(checkpoint["terminal_result"]).is_empty()
	var planned: Dictionary = _civilian_transaction(base.get(SkeletonGameState.ACTIVE_BATTLE_KEY, {})).settle(base, QingheTownLayout.life_geometry(), withdrawal)
	var settled := _settle_rt_civilian_terminal(String(active["battle_id"]), int(active["attempt_seq"]),
		String(planned.get("outcome_hash", "")), withdrawal) if planned.get("ok", false) else planned
	if not settled.get("ok", false):
		_rt_mounted_retry(String(settled.get("diagnostic", "现场结算保存失败；请重试")))
		return
	_unmount_rt_session()
	var town := _current as SkeletonQingheTownScreen
	if town != null:
		if not town.end_civilian_act_handoff(settled["receipt"]["receipt_payload"]["return_context"]):
			_rt_mounted_diagnostic = "现场返回位置不可用；结算存档已保留"
			_open_menu()
			return
		town.refresh_civil_context(_town_context())
		town.set_civil_time_hold(false)
	_qinghe_resident_violence_pending = false


## The durable receipt branch runs before source loading or RNG, including
## duplicates received after a later attempt has acquired the world.
func _settle_rt_civilian_terminal(battle_id: String, attempt_seq: int,
		outcome_hash: String, withdrawal := false) -> Dictionary:
	var base := _rt_sparring_transaction_base()
	var receipt_v: Dictionary = base.get(SkeletonGameState.SETTLEMENT_RECEIPTS_KEY, {}).get(battle_id, {})
	var transaction: GDScript = CivilPursuitTransaction if receipt_v.get("schema_version", 0) == CivilPursuitProtocol.RECEIPT_SCHEMA_VERSION or battle_id.begins_with("rt.battle.local_civilian_v4_") else CivilResponseTransaction if receipt_v.get("schema_version", 0) == CivilResponseProtocol.RECEIPT_SCHEMA_VERSION or battle_id.begins_with("rt.battle.local_civilian_v3_") else (LocalCivilianTransaction if receipt_v.get("schema_version", 0) in [LocalCivilianProtocol.RECEIPT_SCHEMA_VERSION, LocalProfessionProtocol.RECEIPT_SCHEMA_VERSION] or battle_id.begins_with("rt.battle.local_civilian_") else CivilianTransaction)
	if receipt_v.get("schema_version") == PersistentCivilianProtocol.RECEIPT_SCHEMA_VERSION or battle_id.begins_with("rt.battle.local_civilian_v5_"):
		transaction = PersistentCivilianTransaction
	if receipt_v.get("schema_version") == InjuryCivilianProtocol.RECEIPT_SCHEMA_VERSION or battle_id.begins_with("rt.battle.local_civilian_v6_"):
		transaction = InjuryCivilianTransaction
	var prior: Dictionary = transaction.lookup_receipt(base, battle_id, attempt_seq, outcome_hash)
	if not prior.get("ok", false): return prior
	if prior.get("found", false):
		if not SaveManager.latest_matches(_save_dir, StateHash.of(base), SkeletonGameState.save_state_migrations()):
			return {"ok": false, "diagnostic": "civilian receipt save changed"}
		return {"ok": true, "already_settled": true, "receipt": prior["receipt"]}
	var active: Dictionary = base.get(SkeletonGameState.ACTIVE_BATTLE_KEY, {})
	if not _is_civilian_rt_active(active) or active["battle_id"] != battle_id or active["attempt_seq"] != attempt_seq:
		return {"ok": false, "diagnostic": "civilian settlement owner changed"}
	var planned: Dictionary = _civilian_transaction(base.get(SkeletonGameState.ACTIVE_BATTLE_KEY, {})).settle(base, QingheTownLayout.life_geometry(), withdrawal)
	if not planned.get("ok", false): return planned
	if planned["outcome_hash"] != outcome_hash or not _commit_civilian_plan(planned):
		return {"ok": false, "diagnostic": "civilian settlement save failed or became stale"}
	return {"ok": true, "already_settled": false, "receipt": planned["receipt"]}


## Disk-backed checkpoint sink for a pending RT session. Bind the expected battle ID
## before passing this Callable to RtBattleSession; the session supplies its
## serialized checkpoint and replay segment. This seam does not route a battle.
func _rt_sparring_checkpoint_sink(battle_id: String) -> Callable:
	return Callable(self, "_persist_rt_sparring_checkpoint").bind(battle_id)


## Rebuild the RT session's entry pins from the committed world save after a
## cold load. This only inspects the active attempt; it cannot mount a scene or
## repair a stale save by allocating a new battle identity.
func _rt_sparring_pending_entry_context() -> Dictionary:
	var base := _rt_sparring_transaction_base()
	var active_value: Variant = base.get(SkeletonGameState.ACTIVE_BATTLE_KEY, null)
	if typeof(active_value) != TYPE_DICTIONARY or (active_value as Dictionary).is_empty():
		return {"ok": false, "diagnostic": "no realtime battle attempt is pending"}
	var active: Dictionary = active_value
	if String(active.get("world_revision_hash", "")) \
			!= SkeletonGameState.rt_battle_world_revision_hash(base):
		return {"ok": false, "diagnostic": "pending battle world revision changed"}
	if not SkeletonGameState.is_valid(base):
		return {"ok": false, "diagnostic": "pending battle world state is invalid"}
	if _is_civilian_rt_active(active):
		var prepared: Dictionary = _civilian_transaction(base.get(SkeletonGameState.ACTIVE_BATTLE_KEY, {})).prepare(base, QingheTownLayout.life_geometry())
		if not prepared.get("ok", false): return prepared
		return {"ok": true, "context": _rt_pending_context(active), "materialized_content": prepared["content"]}
	if _is_companion_rt_active(active):
		var prepared := CompanionTransaction.prepare(base)
		if not prepared.get("ok", false): return prepared
		return {"ok": true, "context": _rt_pending_context(active), "materialized_content": prepared["content"]}
	if _is_ledger_rt_active(active):
		var prepared := LedgerTransaction.prepare(base)
		if not prepared.get("ok", false): return prepared
		return {"ok": true, "context": _rt_pending_context(active), "materialized_content": prepared["content"]}
	if _is_bamboo_rt_active(active):
		var prepared := BambooTransaction.prepare(base)
		if not prepared.get("ok", false): return prepared
		return {"ok": true, "context": _rt_pending_context(active), "materialized_content": prepared["content"]}
	if _is_ordinary_rt_active(active):
		var prepared := WorldEncounterRegistry.prepare_pending_content(base)
		if not bool(prepared.get("ok", false)):
			return {"ok": false, "diagnostic": String(prepared.get("diagnostic", "source rebuild failed"))}
		var context := _rt_pending_context(active)
		var restored := RtBattleSession.restore_pending_entry(context, prepared["content"])
		if not bool(restored.get("ok", false)):
			return {"ok": false, "diagnostic": String(restored.get("diagnostic", "source restore failed"))}
		return {"ok": true, "context": context, "materialized_content": prepared["content"]}
	if int(active.get("schema_version", 0)) \
			!= SkeletonGameState.RT_ACTIVE_BATTLE_SCHEMA_VERSION:
		return {"ok": false, "diagnostic":
			"legacy pending battle has no verified RT lineage and cannot be mounted"}
	if String(active.get("battle_id", "")) != "rt.battle.qinghe_sparring_%06d" % int(
			active.get("attempt_seq", 0)):
		return {"ok": false, "diagnostic": "pending battle ID cannot be mounted by the RT factory"}
	if not _rt_sparring_content_directory_allowed(String(active.get("content_directory", ""))):
		return {"ok": false, "diagnostic": "pending battle content directory cannot be mounted"}
	var inspection: Dictionary = WorldSparringPreflightAdapter.inspect_checkpoint_payload(
		String(active.get("checkpoint_payload", "")))
	if not bool(inspection.get("ok", false)):
		return {"ok": false, "diagnostic": "pending battle checkpoint is invalid: %s" % String(
			inspection.get("diagnostic", "checkpoint inspection failed"))}
	if not _rt_checkpoint_matches_active(inspection["state"], active):
		return {"ok": false, "diagnostic": "pending battle checkpoint identity does not match"}
	return {"ok": true, "context": _rt_pending_context(active)}


static func _rt_pending_context(active: Dictionary) -> Dictionary:
	return {
		"schema_version": 1,
		"content_directory": String(active["content_directory"]),
		"content_hash": String(active["content_hash"]),
		"scenario_id": String(active["scenario_id"]),
		"battle_id": String(active["battle_id"]),
		"seed": int(active["seed"]),
		"checkpoint": String(active["checkpoint_payload"]),
		"player_actor_id": String(active["player_actor_id"]),
	}


## Internal recovery only: mount the exact already committed schema-3 attempt.
## The world preflight start signal does not call this method. Install the guard
## before add_child because RtBattleSession._ready can submit its first step.
func _mount_saved_rt_sparring() -> Dictionary:
	var civilian_base := _rt_sparring_transaction_base() if not _state.is_empty() else _peek_save()
	if _is_civilian_rt_active(civilian_base.get(SkeletonGameState.ACTIVE_BATTLE_KEY, {})):
		return _mount_saved_civilian(civilian_base)
	if is_instance_valid(_rt_mounted_session):
		return {"ok": false, "diagnostic": "a realtime session is already mounted"}
	var base: Dictionary = _rt_sparring_transaction_base() if not _state.is_empty() \
		else _peek_save()
	if base.is_empty() or not SkeletonGameState.is_valid(base):
		return {"ok": false, "diagnostic": "no compatible saved world is available"}
	if not _state.is_empty() and base != _last_saved_state:
		return {"ok": false, "diagnostic": "live world differs from its saved base"}
	if not SaveManager.latest_matches(_save_dir, StateHash.of(base),
			SkeletonGameState.save_state_migrations()):
		return {"ok": false, "diagnostic": "pending save changed before mount"}
	var active: Dictionary = base[SkeletonGameState.ACTIVE_BATTLE_KEY]
	if active.is_empty():
		return {"ok": false, "diagnostic": "no realtime attempt is pending"}
	if _state.is_empty():
		_state = base.duplicate(true)
		_last_saved_state = base.duplicate(true)
		_world_rng = null
	var entry := _rt_sparring_pending_entry_context()
	if not bool(entry.get("ok", false)):
		return entry
	active = _state[SkeletonGameState.ACTIVE_BATTLE_KEY]
	var battle_id := String(active["battle_id"])
	var attempt_seq := int(active["attempt_seq"])
	var scene: PackedScene = RT_PENDING_BATTLE_SCENE
	if _is_ledger_rt_active(active): scene = LEDGER_BATTLE_SCENE
	if _is_companion_rt_active(active): scene = COMPANION_BATTLE_SCENE
	if _is_bamboo_rt_active(active): scene = BAMBOO_BATTLE_SCENE
	if _is_ordinary_rt_active(active):
		scene = RT_ORDINARY_LARGE_BATTLE_SCENE if String(active.get("source_admission_id", "")) \
			in [D01SourceAdmissionV2.SOURCE_ADMISSION_ID, RichBuildSource.SOURCE_ADMISSION_ID] else RT_ORDINARY_BATTLE_SCENE
	var session: RtBattleSession = scene.instantiate() as RtBattleSession
	if session == null:
		return {"ok": false, "diagnostic": "public RT battle scene is unavailable"}
	_rt_mount_generation += 1
	var generation := _rt_mount_generation
	_rt_mounted_session = session
	_rt_mounted_battle_id = battle_id
	_rt_mounted_attempt_seq = attempt_seq
	_rt_mounted_return_context = active["return_context"].duplicate(true)
	_rt_mounted_exit_busy = false
	_rt_mounted_diagnostic = ""
	var sink := Callable(self, "_mounted_rt_checkpoint_sink").bind(
		generation, session, battle_id, attempt_seq)
	if _is_ordinary_rt_active(active) or _is_ledger_rt_active(active) or _is_companion_rt_active(active) or _is_bamboo_rt_active(active):
		session.configure_materialized_pending_entry(entry["context"], entry["materialized_content"], sink)
	else:
		session.configure_pending_entry(entry["context"], sink)
	session.exit_requested.connect(Callable(self, "_on_mounted_rt_exit_requested").bind(
		generation, session, battle_id, attempt_seq))
	if _is_companion_rt_active(active):
		session.connect("pending_menu_requested", _on_companion_pending_menu_requested.bind(generation, session, battle_id, attempt_seq))
	if _is_ledger_rt_active(active):
		session.connect("pending_menu_requested", _on_ledger_pending_menu_requested.bind(generation, session, battle_id, attempt_seq))
	if _is_bamboo_rt_active(active):
		if not session.call("configure_bamboo_geometry", active["setup_snapshot"]["geometry"]):
			_unmount_rt_session()
			return {"ok": false, "diagnostic": "竹道战盘来源无法核对"}
		session.connect("pending_menu_requested", _on_bamboo_pending_menu_requested.bind(generation, session, battle_id, attempt_seq))
	add_child(session)
	var restored: Dictionary = session.state
	if restored.is_empty() or String(restored.get("battle_id", "")) != battle_id \
			or String(restored.get("content_hash", "")) != String(active["content_hash"]):
		_unmount_rt_session()
		return {"ok": false, "diagnostic": "pinned RT content or checkpoint could not be restored"}
	# The Menu remains until the public session has completed _ready. A failed
	# first checkpoint is still a valid paused session that can retry its segment.
	_set_civil_save_hold(false)
	_drop_current()
	# The old Menu owns its A/B bindings until _exit_tree. The restored session
	# now takes only missing events, so cold Resume retains ordinary UI input.
	session.refresh_gamepad_bindings()
	return {"ok": true, "session": session, "battle_id": battle_id,
		"attempt_seq": attempt_seq}


func _mounted_rt_callback_current(generation: int, session: RtBattleSession,
		battle_id: String, attempt_seq: int) -> bool:
	if generation != _rt_mount_generation or not is_instance_valid(session) \
			or session != _rt_mounted_session or not session.is_inside_tree() \
			or battle_id != _rt_mounted_battle_id \
			or attempt_seq != _rt_mounted_attempt_seq:
		return false
	var active: Dictionary = _state.get(SkeletonGameState.ACTIVE_BATTLE_KEY, {})
	return String(active.get("battle_id", "")) == battle_id \
		and int(active.get("attempt_seq", 0)) == attempt_seq \
		and (int(active.get("schema_version", 0)) \
			== SkeletonGameState.RT_ACTIVE_BATTLE_SCHEMA_VERSION or _is_ordinary_rt_active(active) \
			or _is_civilian_rt_active(active) or _is_ledger_rt_active(active) or _is_companion_rt_active(active) or _is_bamboo_rt_active(active))


func _mounted_rt_checkpoint_sink(serialized_checkpoint: String, replay_segment: Variant,
		generation: int, session: RtBattleSession, battle_id: String,
		attempt_seq: int) -> bool:
	if not _mounted_rt_callback_current(generation, session, battle_id, attempt_seq):
		return false
	return _persist_rt_sparring_checkpoint(serialized_checkpoint, replay_segment, battle_id)


func _on_mounted_rt_exit_requested(generation: int, session: RtBattleSession,
		battle_id: String, attempt_seq: int) -> void:
	if _rt_mounted_exit_busy or not _mounted_rt_callback_current(
			generation, session, battle_id, attempt_seq):
		return
	_rt_mounted_exit_busy = true
	var active: Dictionary = _state[SkeletonGameState.ACTIVE_BATTLE_KEY]
	if _is_bamboo_rt_active(active):
		_finish_bamboo_exit()
		return
	if _is_companion_rt_active(active):
		_finish_companion_exit()
		return
	if _is_ledger_rt_active(active):
		_finish_ledger_exit()
		return
	if _is_civilian_rt_active(active):
		_finish_civilian_exit()
		return
	var saved_context: Dictionary = active["return_context"]
	if saved_context != _rt_mounted_return_context or not SaveManager.latest_matches(
			_save_dir, StateHash.of(_state), SkeletonGameState.save_state_migrations()):
		_rt_mounted_retry("Pending save or return context changed; exit held")
		return
	var inspected := WorldSparringPreflightAdapter.inspect_checkpoint_payload(
		String(active["checkpoint_payload"]))
	if not bool(inspected.get("ok", false)) or not _rt_checkpoint_matches_active(
			inspected.get("state", {}), active):
		_rt_mounted_retry("Saved battle checkpoint is invalid; exit held")
		return
	var checkpoint: Dictionary = inspected["state"]
	if String(checkpoint.get("terminal_result", "")).is_empty():
		_unmount_rt_session()
		_open_menu()
		return
	if not (checkpoint.get("projectiles", []) as Array).is_empty():
		_rt_mounted_retry("Released attacks are still resolving")
		return
	# The token is a read-only projection of the saved pending world. Main still
	# recomputes the plan inside the writer before accepting any settlement.
	var ordinary := _is_ordinary_rt_active(active)
	var projected: Dictionary = WorldEncounterSettlement.plan(_rt_sparring_transaction_base()) \
		if ordinary else WorldSparringSettlementCandidate.plan(_rt_sparring_transaction_base())
	if not bool(projected.get("ok", false)):
		_rt_mounted_retry("Saved terminal outcome is invalid; exit held")
		return
	var settled: Dictionary = _settle_rt_ordinary_terminal(battle_id, attempt_seq,
		String(projected["outcome_hash"])) if ordinary else _settle_rt_sparring_terminal(
			battle_id, attempt_seq, String(projected["outcome_hash"]))
	if not bool(settled.get("ok", false)):
		_rt_mounted_retry("World settlement failed; press Exit to retry")
		return
	var receipt: Dictionary = settled.get("receipt", {})
	var ledger: Dictionary = _state[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY]
	if receipt.is_empty() or ledger.get(battle_id, {}) != receipt \
			or String(receipt.get("battle_id", "")) != battle_id \
			or int(receipt.get("attempt_seq", 0)) != attempt_seq:
		_rt_mounted_retry("Committed receipt identity is invalid")
		return
	var receipt_id := "%s:%d" % [battle_id, attempt_seq]
	_unmount_rt_session()
	if String(saved_context.get("screen_id", "")) != SkeletonScreen.WORLD \
			or String(saved_context.get("tile_id", "")) \
				!= String(_state.get("player_tile", "")):
		_rt_mounted_diagnostic = "Committed receipt retained; return tile is unavailable"
		_open_menu()
		return
	# Cold mounts had no world stream in memory. Rebuild its named cursors from
	# the committed image before World becomes interactive; this draws no RNG.
	if not _expand_qinghe_world_if_safe() or not _upgrade_civil_life_if_safe():
		_rt_mounted_diagnostic = "Committed receipt retained; region expansion save failed"
		_open_menu()
		return
	_get_world_rng()
	_goto_world()
	if not _current is SkeletonWorldScreen or _current_id != SkeletonScreen.WORLD:
		_rt_mounted_diagnostic = "Committed receipt retained; World return failed"
		_open_menu()
		return
	if _rt_displayed_receipt_id != receipt_id:
		var displayed: bool = (_current as SkeletonWorldScreen).show_rt_ordinary_receipt(
			_rt_ordinary_receipt_view(receipt)) if ordinary else \
			(_current as SkeletonWorldScreen).show_rt_sparring_receipt(_rt_receipt_view(receipt))
		if not displayed:
			_rt_mounted_diagnostic = "Committed receipt retained; receipt view failed"
			_open_menu()
			return
		_rt_displayed_receipt_id = receipt_id


func _rt_mounted_retry(diagnostic: String) -> void:
	_rt_mounted_diagnostic = diagnostic
	_rt_mounted_exit_busy = false
	if is_instance_valid(_rt_mounted_session):
		_rt_mounted_session.present_host_retry_diagnostic(diagnostic)


static func _rt_receipt_view(receipt: Dictionary) -> Dictionary:
	var payload: Dictionary = receipt.get("receipt_payload", {})
	var view := {"battle_id": String(receipt.get("battle_id", "")),
		"attempt_seq": int(receipt.get("attempt_seq", 0))}
	for key: String in ["result", "combat_tick", "player_hp_before", "player_hp_after",
			"player_qi_before", "player_qi_after", "rival_hp_after", "rival_qi_after"]:
		view[key] = payload.get(key, null)
	return view


func _rt_ordinary_receipt_view(receipt: Dictionary) -> Dictionary:
	var payload: Dictionary = receipt.get("receipt_payload", {})
	var view := {"battle_id": String(receipt.get("battle_id", "")),
		"attempt_seq": int(receipt.get("attempt_seq", 0)),
		"result": String(payload.get("result", "")),
		"player": (payload.get("player", {}) as Dictionary).duplicate(true),
		"enemy_count": (payload.get("enemy_resources", []) as Array).size(),
		"downed_count": (payload.get("downed_enemy_ids", []) as Array).size(),
		"loot_names": _loot_names(_item_defs, payload.get("loot_report", {}).get("items", []))}
	return view


func _unmount_rt_session() -> void:
	_rt_mount_generation += 1
	var session := _rt_mounted_session
	_rt_mounted_session = null
	_rt_mounted_battle_id = ""
	_rt_mounted_attempt_seq = 0
	_rt_mounted_return_context = {}
	_rt_mounted_exit_busy = false
	if not is_instance_valid(session):
		return
	for connection: Dictionary in session.exit_requested.get_connections():
		var callback: Callable = connection["callable"]
		session.exit_requested.disconnect(callback)
	remove_child(session)
	session.queue_free()


func _persist_rt_sparring_checkpoint(serialized_checkpoint: String,
		replay_segment: Variant, expected_battle_id: String) -> bool:
	var base := _rt_sparring_transaction_base()
	if not SkeletonGameState.is_valid(base):
		push_error("SkeletonMain._persist_rt_sparring_checkpoint: world state is invalid")
		return false
	var active: Dictionary = base[SkeletonGameState.ACTIVE_BATTLE_KEY]
	if active.is_empty() or String(active.get("battle_id", "")) != expected_battle_id:
		push_error("SkeletonMain._persist_rt_sparring_checkpoint: pending battle identity changed")
		return false
	if _is_civilian_rt_active(active):
		var planned: Dictionary = _civilian_transaction(active).checkpoint(base, QingheTownLayout.life_geometry(),
			serialized_checkpoint, replay_segment)
		return _commit_civilian_plan(planned)
	if _is_companion_rt_active(active):
		return _commit_civilian_plan(CompanionTransaction.checkpoint(base, serialized_checkpoint, replay_segment))
	if _is_ledger_rt_active(active):
		return _commit_civilian_plan(LedgerTransaction.checkpoint(base, serialized_checkpoint, replay_segment))
	if _is_bamboo_rt_active(active):
		return _commit_civilian_plan(BambooTransaction.checkpoint(base, serialized_checkpoint, replay_segment))
	if _is_ordinary_rt_active(active):
		return _persist_rt_ordinary_checkpoint(base, active, serialized_checkpoint, replay_segment)
	if int(active.get("schema_version", 0)) \
			!= SkeletonGameState.RT_ACTIVE_BATTLE_SCHEMA_VERSION:
		push_error("SkeletonMain._persist_rt_sparring_checkpoint: legacy pending battle has no verified lineage")
		return false
	if String(active.get("world_revision_hash", "")) \
			!= SkeletonGameState.rt_battle_world_revision_hash(base):
		push_error("SkeletonMain._persist_rt_sparring_checkpoint: frozen world revision changed")
		return false
	var next_inspection: Dictionary = WorldSparringPreflightAdapter.inspect_checkpoint_payload(
		serialized_checkpoint)
	if not bool(next_inspection.get("ok", false)):
		push_error("SkeletonMain._persist_rt_sparring_checkpoint: checkpoint payload is invalid")
		return false
	var next_checkpoint: Dictionary = next_inspection["state"]
	if not _rt_checkpoint_matches_active(next_checkpoint, active):
		push_error("SkeletonMain._persist_rt_sparring_checkpoint: checkpoint pins do not match the pending battle")
		return false
	if String(active.get("checkpoint_payload", "")) == serialized_checkpoint:
		return SaveManager.latest_matches(_save_dir, StateHash.of(base),
			SkeletonGameState.save_state_migrations())
	var replay_check: Dictionary = WorldSparringPendingBridge.verify_checkpoint_submission(
		active, serialized_checkpoint, replay_segment)
	if not bool(replay_check.get("ok", false)):
		push_error("SkeletonMain._persist_rt_sparring_checkpoint: %s" % String(
			replay_check.get("diagnostic", "replay segment is invalid")))
		return false
	if next_checkpoint != replay_check["state"]:
		push_error("SkeletonMain._persist_rt_sparring_checkpoint: checkpoint differs from verified replay")
		return false

	return _commit_rt_checkpoint(base, active, serialized_checkpoint)


func _persist_rt_ordinary_checkpoint(base: Dictionary, active: Dictionary,
		serialized_checkpoint: String, replay_segment: Variant) -> bool:
	if String(active["world_revision_hash"]) != SkeletonGameState.rt_battle_world_revision_hash(base):
		return false
	# Even an identical payload needs verified lineage; a caller cannot use the
	# idempotent save path to bypass command/RNG/source validation.
	var verified := WorldEncounterRegistry.verify_checkpoint_submission(base,
		serialized_checkpoint, replay_segment)
	if not bool(verified.get("ok", false)) or not _rt_checkpoint_matches_active(
			verified.get("state", {}), active):
		return false
	if String(active["checkpoint_payload"]) == serialized_checkpoint:
		return SaveManager.latest_matches(_save_dir, StateHash.of(base),
			SkeletonGameState.save_state_migrations())
	return _commit_rt_checkpoint(base, active, serialized_checkpoint)


func _commit_rt_checkpoint(base: Dictionary, active: Dictionary,
		serialized_checkpoint: String) -> bool:
	if int(active["checkpoint_seq"]) == SkeletonGameState.INT64_MAX:
		return false
	var next_seq := int(active["checkpoint_seq"]) + 1
	var candidate_v: Variant = Reducer.apply(base, [
		WorldDelta.from_dict({"target_path": "%s.checkpoint_payload" % SkeletonGameState.ACTIVE_BATTLE_KEY,
			"op": "set", "value": serialized_checkpoint, "source_system": "skeleton_main"}),
		WorldDelta.from_dict({"target_path": "%s.checkpoint_seq" % SkeletonGameState.ACTIVE_BATTLE_KEY,
			"op": "set", "value": next_seq, "source_system": "skeleton_main"}),
	])
	if typeof(candidate_v) != TYPE_DICTIONARY or not SkeletonGameState.is_valid(candidate_v):
		push_error("SkeletonMain._persist_rt_sparring_checkpoint: checkpoint candidate failed GameState validation")
		return false
	var candidate: Dictionary = candidate_v
	if not SaveManager.save_if_latest_matches(_save_dir, StateHash.of(base), candidate,
			SkeletonGameState.save_state_migrations()):
		return false
	_state = candidate
	_last_saved_state = candidate.duplicate(true)
	return true


## Detached B05 host transaction. Only a terminal checkpoint previously saved
## through Main's schema-3 replay sink can become a world result. No session
## callback or world screen calls this method while production entry is held.
func _settle_rt_sparring_terminal(expected_battle_id: String,
		expected_attempt_seq: int, expected_outcome_hash: String) -> Dictionary:
	var base := _rt_sparring_transaction_base()
	if expected_battle_id.is_empty() or expected_attempt_seq < 1 \
			or expected_outcome_hash.is_empty() or not SkeletonGameState.is_valid(base):
		return {"ok": false, "diagnostic": "settlement identity or world state is invalid"}
	var receipts: Dictionary = base[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY]
	if receipts.has(expected_battle_id):
		var prior: Dictionary = receipts[expected_battle_id]
		if int(prior["attempt_seq"]) != expected_attempt_seq:
			return {"ok": false, "diagnostic": "settlement receipt attempt identity differs"}
		if String(prior.get("outcome_hash", "")) != expected_outcome_hash:
			return {"ok": false, "diagnostic": "settlement receipt outcome hash differs"}
		if not SaveManager.latest_matches(_save_dir, StateHash.of(base),
				SkeletonGameState.save_state_migrations()):
			return {"ok": false, "diagnostic": "settlement receipt save changed before retry"}
		return {"ok": true, "already_settled": true,
			"receipt": prior.duplicate(true)}
	var active: Dictionary = base[SkeletonGameState.ACTIVE_BATTLE_KEY]
	if active.is_empty() or String(active["battle_id"]) != expected_battle_id \
			or int(active["attempt_seq"]) != expected_attempt_seq:
		return {"ok": false, "diagnostic": "no matching realtime sparring attempt is pending"}
	if int(active["schema_version"]) \
			!= SkeletonGameState.RT_ACTIVE_BATTLE_SCHEMA_VERSION:
		return {"ok": false, "diagnostic":
			"legacy pending battle has no verified RT lineage for settlement"}
	if String(active["world_revision_hash"]) \
			!= SkeletonGameState.rt_battle_world_revision_hash(base):
		return {"ok": false, "diagnostic": "pending battle world revision changed"}
	var planned: Dictionary = WorldSparringSettlementCandidate.plan(base)
	if not bool(planned.get("ok", false)):
		return {"ok": false, "diagnostic": String(
			planned.get("diagnostic", "terminal settlement projection failed"))}
	if int(planned.get("schema_version", 0)) \
			!= WorldSparringSettlementCandidate.PLAN_SCHEMA_VERSION \
			or not bool(planned.get("candidate_only", false)) \
			or bool(planned.get("world_settlement_allowed", true)) \
			or String(planned.get("pre_state_hash", "")) != StateHash.of(base):
		return {"ok": false, "diagnostic": "terminal settlement plan identity changed"}
	if String(planned.get("outcome_hash", "")) != expected_outcome_hash:
		return {"ok": false, "diagnostic": "terminal settlement outcome hash differs"}
	var receipt_value: Variant = planned.get("receipt", null)
	var candidate_value: Variant = planned.get("candidate_state", null)
	if typeof(receipt_value) != TYPE_DICTIONARY \
			or typeof(candidate_value) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "terminal settlement candidate is malformed"}
	var receipt: Dictionary = receipt_value
	var candidate: Dictionary = (candidate_value as Dictionary).duplicate(true)
	if String(receipt.get("battle_id", "")) != expected_battle_id \
			or int(receipt.get("attempt_seq", 0)) != expected_attempt_seq \
			or String(receipt.get("outcome_hash", "")) \
				!= String(planned.get("outcome_hash", "")) \
			or not SkeletonGameState.is_valid(candidate) \
			or not (candidate[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary).is_empty() \
			or (candidate[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY] as Dictionary).get(
				expected_battle_id, {}) != receipt \
			or candidate[SkeletonGameState.RNG_CURSORS_KEY] \
				!= base[SkeletonGameState.RNG_CURSORS_KEY] \
			or int(candidate["next_seed"]) != int(base["next_seed"]) \
			or int(candidate["battles_fought"]) != int(base["battles_fought"]) + 1:
		return {"ok": false, "diagnostic": "terminal settlement reducer candidate differs"}
	if not SaveManager.save_if_latest_matches(_save_dir, StateHash.of(base),
			candidate, SkeletonGameState.save_state_migrations()):
		return {"ok": false, "diagnostic": "terminal settlement save failed or became stale"}
	_state = candidate
	_last_saved_state = candidate.duplicate(true)
	return {"ok": true, "already_settled": false,
		"receipt": receipt.duplicate(true)}


## Ordinary encounter writer. Recomputes the complete reducer transaction from
## its saved checkpoint. Receipt retries precede source loading and RNG work.
func _settle_rt_ordinary_terminal(expected_battle_id: String,
		expected_attempt_seq: int, expected_outcome_hash: String) -> Dictionary:
	var base := _rt_sparring_transaction_base()
	var prior := WorldEncounterSettlement.lookup_receipt(base, expected_battle_id,
		expected_attempt_seq, expected_outcome_hash)
	if not bool(prior.get("ok", false)):
		return prior
	if bool(prior.get("found", false)):
		if not SaveManager.latest_matches(_save_dir, StateHash.of(base),
				SkeletonGameState.save_state_migrations()):
			return {"ok": false, "diagnostic": "ordinary receipt save changed before retry"}
		return prior
	var active: Dictionary = base[SkeletonGameState.ACTIVE_BATTLE_KEY]
	if not _is_ordinary_rt_active(active) or String(active["battle_id"]) != expected_battle_id \
			or int(active["attempt_seq"]) != expected_attempt_seq:
		return {"ok": false, "diagnostic": "no matching ordinary attempt is pending"}
	var planned := WorldEncounterSettlement.plan(base)
	if not bool(planned.get("ok", false)):
		return planned
	if int(planned.get("schema_version", 0)) != WorldEncounterSettlement.PLAN_SCHEMA_VERSION \
			or String(planned.get("pre_state_hash", "")) != StateHash.of(base) \
			or String(planned.get("outcome_hash", "")) != expected_outcome_hash:
		return {"ok": false, "diagnostic": "ordinary terminal settlement pins differ"}
	var receipt: Dictionary = planned["receipt"]
	var candidate: Dictionary = (planned["candidate_state"] as Dictionary).duplicate(true)
	if String(receipt["battle_id"]) != expected_battle_id \
			or int(receipt["attempt_seq"]) != expected_attempt_seq \
			or String(receipt["outcome_hash"]) != expected_outcome_hash \
			or not SkeletonGameState.is_valid(candidate) \
			or not (candidate[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary).is_empty() \
			or candidate[SkeletonGameState.SETTLEMENT_RECEIPTS_KEY].get(expected_battle_id, {}) != receipt \
			or not _rt_only_loot_cursor_changed(base, candidate) \
			or int(candidate["next_seed"]) != int(base["next_seed"]) \
			or int(candidate["current_day"]) != int(base["current_day"]) \
			or int(candidate["battles_fought"]) != int(base["battles_fought"]) + 1:
		return {"ok": false, "diagnostic": "ordinary complete reducer candidate differs"}
	if not SaveManager.save_if_latest_matches(_save_dir, StateHash.of(base), candidate,
			SkeletonGameState.save_state_migrations()):
		return {"ok": false, "diagnostic": "ordinary settlement save failed or became stale"}
	_state = candidate
	_last_saved_state = candidate.duplicate(true)
	# Adopt the newly saved loot cursor before the next ordinary world action.
	# Keeping the pre-battle live RNG here would silently overwrite it later.
	_world_rng = null
	_get_world_rng()
	return {"ok": true, "already_settled": false, "receipt": receipt.duplicate(true)}


static func _rt_only_loot_cursor_changed(before: Dictionary, after: Dictionary) -> bool:
	var old_cursors: Dictionary = before.get(SkeletonGameState.RNG_CURSORS_KEY, {})
	var new_cursors: Dictionary = after.get(SkeletonGameState.RNG_CURSORS_KEY, {})
	for key: String in old_cursors:
		if key != LtLootSystem.STREAM_NAME and old_cursors[key] != new_cursors.get(key, null):
			return false
	for key: String in new_cursors:
		if key != LtLootSystem.STREAM_NAME and not old_cursors.has(key):
			return false
	return true


static func _can_resume_rt_attempt(saved: Dictionary) -> bool:
	var active: Dictionary = saved.get(SkeletonGameState.ACTIVE_BATTLE_KEY, {})
	if _is_bamboo_rt_active(active): return bool(BambooTransaction.prepare(saved).get("ok", false))
	if _is_companion_rt_active(active): return bool(CompanionTransaction.prepare(saved).get("ok", false))
	if _is_ledger_rt_active(active): return bool(LedgerTransaction.prepare(saved).get("ok", false))
	if _is_civilian_rt_active(active):
		return bool(_civilian_transaction(active).prepare(saved, QingheTownLayout.life_geometry()).get("ok", false))
	return WorldEncounterRegistry.can_offer_resume(saved) if _is_ordinary_rt_active(active) \
		else WorldSparringRecoveryEligibility.can_offer_resume(saved)


func _rt_sparring_transaction_base() -> Dictionary:
	var base := _state.duplicate(true)
	if not _bamboo_live_visit.is_empty() and base.get("player_tile") == BambooFieldSource.TILE_ID \
			and not _has_pending_rt_attempt(base):
		var merged: Variant = Reducer.apply_with_dictionary_transitions(base, [], [{
			"target_path": "", "key": SkeletonGameState.BAMBOO_FIELD_VISIT_KEY,
			"expected": base.get(SkeletonGameState.BAMBOO_FIELD_VISIT_KEY), "value": _bamboo_live_visit}])
		if merged is Dictionary: base = merged
	if _world_rng != null:
		base[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(
			_world_rng.snapshot_cursors())
	return base


static func _rt_checkpoint_matches_active(checkpoint: Dictionary, active: Dictionary) -> bool:
	for pair: Array in [["battle_id", "battle_id"], ["world_seed", "seed"],
			["scenario_id", "scenario_id"], ["content_hash", "content_hash"],
			["ruleset_id", "ruleset_id"], ["ruleset_version", "ruleset_version"]]:
		if not checkpoint.has(pair[0]) or not active.has(pair[1]) \
				or StateHash.of(checkpoint[pair[0]]) != StateHash.of(active[pair[1]]):
			return false
	var actors: Variant = checkpoint.get("actors", null)
	var player_actor_id := String(active.get("player_actor_id", ""))
	if typeof(actors) != TYPE_DICTIONARY or not (actors as Dictionary).has(player_actor_id):
		return false
	var player_actor: Variant = (actors as Dictionary)[player_actor_id]
	return typeof(player_actor) == TYPE_DICTIONARY \
		and String((player_actor as Dictionary).get("side", "")) == "player"


static func _make_rt_sparring_attempt_plan(state: Dictionary, request: Dictionary) -> Dictionary:
	if not _rt_has_exact_keys(request, RT_SPARRING_REQUEST_KEYS) \
			or not SkeletonGameState.is_valid(state) \
			or not (state[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary).is_empty():
		return {"ok": false, "diagnostic": "attempt request cannot allocate from this world state"}
	var rng := RngService.new(SkeletonGameState.run_seed(state))
	var saved_cursors: Variant = state.get(SkeletonGameState.RNG_CURSORS_KEY, {})
	if typeof(saved_cursors) == TYPE_DICTIONARY and not (saved_cursors as Dictionary).is_empty():
		rng.restore_cursors(SkeletonGameState.decode_rng_cursors(saved_cursors))
	var seed := (rng.stream(RT_SPARRING_BATTLE_STREAM) as RngStream).next_int(0, 2147483647)
	var seq := int(state[SkeletonGameState.NEXT_ATTEMPT_SEQ_KEY])
	var intent := request.duplicate(true)
	return {
		"ok": true,
		"schema_version": 1,
		"pre_state_hash": StateHash.of(state),
		"intent": intent,
		"battle_id": "rt.battle.qinghe_sparring_%06d" % seq,
		"attempt_seq": seq,
		"seed": seed,
		"rng_cursors_after": SkeletonGameState.encode_rng_cursors(rng.snapshot_cursors()),
	}


static func _rt_sparring_request_error(state: Dictionary, request: Dictionary) -> String:
	if not _rt_has_exact_keys(request, RT_SPARRING_REQUEST_KEYS) \
			or not SkeletonGameState.is_valid(state):
		return "attempt request or world state has an invalid shape"
	for key: String in ["source_world_hash", "encounter_id", "player_actor_id", "ruleset_id",
			"content_hash", "content_directory", "scenario_id"]:
		if typeof(request[key]) != TYPE_STRING:
			return "attempt string pin '%s' is malformed" % key
	for key: String in ["mapping_version", "ruleset_version"]:
		if typeof(request[key]) != TYPE_INT:
			return "attempt integer pin '%s' is malformed" % key
	if String(state["player_tile"]) != SkeletonGameState.WORLD_START_TILE \
			or not SkeletonGameState.can_act(state):
		return "voluntary sparring requires an able player at Qinghe"
	if String(request["encounter_id"]) != SkeletonGameState.RT_SPARRING_ENCOUNTER_ID \
			or String(request["player_actor_id"]) != "world_player" \
			or int(request["mapping_version"]) < 1 \
			or int(request["ruleset_version"]) < 1 \
			or String(request["ruleset_id"]).is_empty() \
			or String(request["scenario_id"]).is_empty():
		return "attempt pins do not describe the supported Qinghe duel"
	var participants: Variant = request["participant_map"]
	if typeof(participants) != TYPE_DICTIONARY or (participants as Dictionary).size() != 2 \
			or typeof((participants as Dictionary).get("world_player", null)) != TYPE_STRING \
			or String((participants as Dictionary).get("world_player", "")) != "player" \
			or typeof((participants as Dictionary).get("world_rival", null)) != TYPE_STRING \
			or String((participants as Dictionary).get("world_rival", "")) != "npc.qinghe.rival":
		return "participant mapping does not identify the live player and Qinghe rival"
	if not _rt_sparring_content_directory_allowed(String(request["content_directory"])):
		return "pending entry content directory must stay under RT data and exclude fixtures, experiments, and '..'"
	if not _is_sha256_hex(request["content_hash"]) \
			or not _is_sha256_hex(request["source_world_hash"]) \
			or typeof(request["setup_snapshot"]) != TYPE_DICTIONARY \
			or StateHash.of(request["setup_snapshot"]).is_empty():
		return "content or frozen setup pin is invalid"
	var return_context: Variant = request["return_context"]
	if typeof(return_context) != TYPE_DICTIONARY or not _rt_has_exact_keys(return_context,
			["screen_id", "tile_id"]) \
			or typeof((return_context as Dictionary).get("screen_id", null)) != TYPE_STRING \
			or typeof((return_context as Dictionary).get("tile_id", null)) != TYPE_STRING \
			or String((return_context as Dictionary).get("screen_id", "")) != SkeletonScreen.WORLD \
			or String((return_context as Dictionary).get("tile_id", "")) \
				!= SkeletonGameState.WORLD_START_TILE:
		return "return context must target the live Qinghe world location"
	return ""


static func _rt_sparring_content_directory_allowed(directory: String) -> bool:
	var normalized := directory.to_lower()
	return directory.begins_with("res://labs/combat_rt_lab/data/") \
		and not directory.contains("..") \
		and not normalized.contains("/fixtures/") \
		and not normalized.contains("/experiments/")


static func _rt_active_matches_request(active: Dictionary, request: Dictionary) -> bool:
	for key: String in ["encounter_id", "participant_map", "player_actor_id", "mapping_version",
			"ruleset_id", "ruleset_version", "content_hash", "content_directory", "scenario_id",
			"setup_snapshot", "return_context"]:
		if not active.has(key) or StateHash.of(active[key]) != StateHash.of(request[key]):
			return false
	return true


static func _rt_plan_matches_active(plan: Dictionary, active: Dictionary) -> bool:
	if not _rt_has_exact_keys(plan, RT_SPARRING_PLAN_KEYS) \
			or typeof(plan.get("intent", null)) != TYPE_DICTIONARY:
		return false
	var intent: Dictionary = plan["intent"]
	return String(plan.get("battle_id", "")) == String(active.get("battle_id", "")) \
		and int(plan.get("attempt_seq", -1)) == int(active.get("attempt_seq", -2)) \
		and int(plan.get("seed", -1)) == int(active.get("seed", -2)) \
		and _rt_active_matches_request(active, intent)


static func _is_sha256_hex(value: Variant) -> bool:
	if typeof(value) != TYPE_STRING or (value as String).length() != 64:
		return false
	for index: int in range(64):
		var code: int = (value as String).unicode_at(index)
		if not ((code >= 48 and code <= 57) or (code >= 97 and code <= 102)):
			return false
	return true


static func _rt_has_exact_keys(value: Variant, expected: Array[String]) -> bool:
	if typeof(value) != TYPE_DICTIONARY or (value as Dictionary).size() != expected.size():
		return false
	for key: String in expected:
		if not (value as Dictionary).has(key):
			return false
	return true


## 可用存档是否存在（决定菜单「继续」是否出现）。= _peek_save 非空：**损坏/形状不符的档等于无档** ——
## 否则「继续」会变成按了没反应的假按钮（菜单纪律：每个按钮都得真能按）。
func has_save() -> bool:
	return not _peek_save().is_empty()


## 读出可用存档（{} = 无/损坏/形状不符）。**先查文件存在再 load**：SaveManager.load_latest 对「一个档都
## 没有」会 push_error（对它是异常，对首次启动是正常），直接拿它探测会污染错误日志与测试；文件存在但
## 损坏时的 push_error 则是真错误，该响。core 管完整性（hash 校验），skeleton 管形状（is_valid）——双层。
##
## **存在性查询走 `SaveManager.save_exists`（多槽回退）而非只查 slot 0**（codex 评审 finding #2 修复）：
## load_latest 本身逐槽回退（slot 0 缺/坏则试 save.1.json/save.2.json），若预检查只查 slot 0，则「主槽
## 提交前崩溃、只剩 save.1.json 好档」时会误判「无档」、绕过 load_latest 的回退恢复。skeleton **不得硬编码**
## core 的槽命名格式（save.json/save.1.json…），故「有无可用存档」交给 core 的 save_exists 判。
func _peek_save() -> Dictionary:
	if not SaveManager.save_exists(_save_dir):
		return {}
	# **状态层迁移器注入（L9a，S0 机制的消费层落地）**：core 只提供链 + `fill_missing_keys_migrator` 工厂，
	# 「旧档缺的子树补什么」的语义权威在各 lab（出生 tile / player stats / wanted / inventory 形状 /
	# world.tiles 要真播种）——由 `SkeletonGameState.save_state_migrations()` 出。**没有它，v1/v2 旧档
	# 全部过不了 is_valid、被当无档丢弃**（那正是 W0-c 以来「缺失即默认/判非法当无档」的老路，S0 立的规矩
	# 就是不再走它）。两处 load_latest 调用点须同步（本函数是唯一一处，_peek_save 已收口）。
	var loaded: Variant = SaveManager.load_latest(_save_dir, SkeletonGameState.save_state_migrations())
	if loaded == null:
		return {}
	if not SkeletonGameState.is_valid(loaded):
		push_error("SkeletonMain: 存档过了完整性校验但不是 GameState v0 形状，按无档处理")
		return {}
	return loaded


## An active RT attempt freezes ordinary world actions, including historical
## schema-2 records that remain loadable but cannot mount or settle. A malformed
## nonempty live state also fails closed instead of becoming a fresh run.
static func _has_pending_rt_attempt(state: Dictionary) -> bool:
	if state.is_empty():
		return false
	var active: Variant = state.get(SkeletonGameState.ACTIVE_BATTLE_KEY, null)
	return not (active is Dictionary and (active as Dictionary).is_empty())


func _reject_pending_rt_attempt(action_name: String) -> bool:
	if is_instance_valid(_build_workspace):
		return true
	if _civil_save_held:
		push_error("SkeletonMain: 时间保存尚未成功，不能%s" % action_name)
		return true
	# Even a warm Main can be stale when another Main has saved a pending battle.
	# This early check improves the UI; every durable writer also compares under
	# the slot lock, which closes the check-to-write race.
	if not _has_pending_rt_attempt(_state) and not _has_pending_rt_attempt(_peek_save()):
		return false
	push_error("SkeletonMain: 实时切磋尚有待结算战斗，不能%s —— 保留当前存档" % action_name)
	if _current_id != SkeletonScreen.MENU and not is_instance_valid(_rt_mounted_session):
		_open_menu()
	return true


# ---------- 路由 ----------

## 换屏。成功 true；未知 id → push_error 返回 false 且**不动当前屏**（fail-loud + 原子）。
## context 经 `enter` 下推给新屏（add_child 前，故屏只存不用，配置放各屏 _ready）。
func goto(screen_id: String, context: Dictionary = {}) -> bool:
	if not SCREENS.has(screen_id):
		push_error("SkeletonMain.goto: 未知屏幕 '%s'（允许：%s）" % [screen_id, ", ".join(SkeletonScreen.SCREEN_IDS)])
		return false
	if screen_id == SkeletonScreen.ESCORT_LEDGER and (not SkeletonGameState.is_valid(_state) \
			or SkeletonGameState.escort_ledger_visit(_state).is_empty() or context.get("state") != _state):
		return false
	if screen_id == SkeletonScreen.MASS_GRAVE_COMPANION and (not SkeletonGameState.is_valid(_state) \
			or SkeletonGameState.mass_grave_companion_visit(_state).is_empty() or context.get("state") != _state):
		return false
	if is_instance_valid(_rt_mounted_session):
		_rt_mounted_diagnostic = "Mounted sparring must checkpoint through Exit before leaving"
		_rt_mounted_session.present_host_retry_diagnostic(_rt_mounted_diagnostic)
		push_error("SkeletonMain.goto: mounted realtime sparring must Exit before routing")
		return false
	if screen_id != SkeletonScreen.MENU and _reject_pending_rt_attempt("打开 '%s' 屏幕" % screen_id):
		return false
	var next: SkeletonScreen = (SCREENS[screen_id] as PackedScene).instantiate() as SkeletonScreen
	if next == null:
		push_error("SkeletonMain.goto: 屏幕 '%s' 的根节点不是 SkeletonScreen" % [screen_id])
		return false

	_set_civil_save_hold(false)
	_drop_current()
	_connect(next)
	next.enter(context)   # add_child 之前下推（屏只存不用；@onready 尚未就绪）
	add_child(next)
	_current = next
	_current_id = screen_id
	return true


## 退出游戏。**全 lab 唯一碰 get_tree().quit() 的地方**（屏只发 quit_requested）。
func quit_game() -> void:
	if is_instance_valid(_rt_mounted_session):
		push_error("SkeletonMain.quit_game: mounted realtime sparring must Exit before Quit")
		return
	get_tree().quit()


func _open_menu() -> void:
	if not _persist_bamboo_visit(): return
	if not _persist_civil_response_pose(): return
	# Menu variants are projections of the latest valid save, never a second
	# canonical state. Read once so has_save/completed/dead_end cannot describe
	# different fallback slots if the save directory changes between probes.
	var version := SaveManager.latest_readable_version(_save_dir)
	var future_save_version := version if version > SaveManager.CURRENT_SAVE_VERSION else 0
	var saved: Dictionary = {} if future_save_version > 0 else _peek_save()
	var has_valid_save: bool = not saved.is_empty()
	var pending := _has_pending_rt_attempt(saved) or _has_pending_rt_attempt(_state)
	var resume_available: bool = pending and has_valid_save \
		and _can_resume_rt_attempt(saved)
	goto(SkeletonScreen.MENU, {
		"has_save": has_valid_save,
		"save_files_present": SaveManager.save_exists(_save_dir),
		"save_unreadable": not has_valid_save and future_save_version == 0 and SaveManager.save_exists(_save_dir),
		"save_summary": _journey_save_summary(saved),
		"pending_rt_attempt": pending,
		"pending_rt_resume_available": resume_available,
		"pending_rt_recovery_failed": resume_available \
			and not _rt_mounted_diagnostic.is_empty(),
		"unsupported_save_version": future_save_version,
		"completed": has_valid_save and bool(_boss_offer(saved).get("completed", false)),
		"dead_end": has_valid_save and _journey_dead_end(saved, _item_defs),
	})


func _current_civil_response_pose() -> Dictionary:
	if _current is SkeletonQingheTownScreen and _state.get("qinghe_town", {}).get("schema_version") in [4, 5, 6, 7] \
			and not _has_pending_rt_attempt(_state):
		return (_current as SkeletonQingheTownScreen).current_civilian_act_bookmark()
	return {}


func _persist_civil_response_pose() -> bool:
	# The save-hold Menu discards unsaved local movement/clock debt. Retrying the
	# same losing CAS here would trap its own "return to Menu" recovery action.
	if _civil_save_held: return true
	var pose := _current_civil_response_pose()
	if pose.is_empty() or pose == _state["qinghe_town"]["player_local_pose"]: return true
	var plan := SkeletonGameState.plan_set_player_local_pose(_state, QingheTownLayout.life_geometry(), pose)
	if _commit_civil_plan(plan): return true
	_set_civil_save_hold(true, plan)
	return false


static func _journey_save_summary(saved: Dictionary) -> String:
	if saved.is_empty(): return ""
	var place := "清河镇" if saved.get("player_tile", "") == QingheTownLayout.TILE_ID else "江湖行旅"
	var life: Dictionary = saved.get(SkeletonGameState.QINGHE_TOWN_KEY, {}).get("life", {})
	var minute := int(life.get("minute_of_day", 480))
	return "%s · 第%d天 · %02d:%02d" % [place, int(saved.get("current_day", 0)) + 1, minute / 60, minute % 60]


func _on_training_requested(training_id: String, source: SkeletonMenuScreen) -> void:
	if _training_route_pending or not TRAINING_ROUTES.has(training_id) or not _training_source_current(source): return
	var path: String = TRAINING_ROUTES[training_id]
	if not ResourceLoader.exists(path): return
	_training_route_pending = true
	_finish_training_route.call_deferred(path, source)


func _training_source_current(source: SkeletonMenuScreen) -> bool:
	return is_instance_valid(source) and source == _current and source.is_inside_tree() and source.is_visible_in_tree() \
		and not source.is_queued_for_deletion() and _current_id == SkeletonScreen.MENU \
		and not is_instance_valid(_rt_mounted_session) and not _has_pending_rt_attempt(_state) \
		and not _future_save_blocks_start() and not _has_pending_rt_attempt(_peek_save())


func _finish_training_route(path: String, source: SkeletonMenuScreen) -> void:
	if not _training_route_pending: return
	if not _training_source_current(source) or not TRAINING_ROUTES.values().has(path) or not ResourceLoader.exists(path):
		_training_route_pending = false
		return
	if _change_training_scene(path) != OK:
		_training_route_pending = false


func _change_training_scene(path: String) -> Error:
	return get_tree().change_scene_to_file(path)


## 进入/刷新世界屏（四处「回世界屏」锚点共用：navigate(WORLD)/世界按钮/移动无遭遇/未装配遭遇回退）。
## context 带**当前 state + 可犯罪行列表**（玩家犯案入口，`_crime_choices`）——屏保持无数据加载，crime_defs
## 由 Main 持有、经此处下推 {id, display_name}。犯案后也走本函数重建世界屏使通缉面板更新（同 move 后 goto）。
## `loot`/`scavenged_now`（L9a）= **上一次搜刮的瞬态回执**（搜到了哪些东西 / 这次到底搜没搜）——只在
## `_on_scavenge_requested` 那一次重建世界屏时非默认值，其余四个「回世界屏」锚点走默认（不展示回执）。
## 刻意**不入 GameState**：它是一次动作的展示结果，不是世界状态（入 state 会污染 StateHash 且要进存档）。
## `equippables`/`equipped_rows`（L9b）= 行装面板的两份展示数据（Main 持有 item_defs、屏保持无数据加载，
## 同 `crimes` 的分工）——每次重建世界屏都重算，故装备/卸下后面板当场更新。
## **Z4 起两张表的每一条多一个 `stat_preview`**（「按下去会把我的数字变成什么」，见 `_preview_of`）——
## **刻意不加 `world_context` 顶层键**：它属于「这一个动作」而不是「这一区」，且不加键 = 截图工具零改动。
## **V2 起 `stat_preview` 里多两截词条**（`perks_gained`/`perks_lost`，见 `_projection_diff`）：装备价值
## 有两条下沉通道，而 W2 实测词条那条比 `attack` 那一维大一个量级（中位 −13.25pp vs −0.75pp）——
## Z4 只报得出条数（「另附词条 1」），本棒把名字补上，名字权威在 combat 的 `StatusDef.display_name`。
## `builds`/`boss`（S3）= 战前 build 选择区与常驻强敌入口的展示数据（同 `crimes`/`equippables` 的分工：
## Main 持有内容与规则、屏保持无数据加载）——每次重建世界屏都重算，故改练/移动后当场更新。
## `learnables`/`learned_count`（G1）= 「参悟」区的展示数据（行囊里待参悟的秘籍 + 已习得门数）——
## 同上每次重建都重算，故参悟完当场少一个按钮、且「武学」区对应那套 build 当场从 disabled 变可按。
## `consumables`（D-4b）= 行囊里能服用的恢复品（**与「配上/卸下」同住行装区**，见 `_consume_choices`）——
## 同上每次重建都重算，故嗑完一瓶当场少一件、气血行当场改口、满血时按钮当场变灰。
func _goto_world(loot: Array = [], scavenged_now: bool = false,
		market_receipt: Dictionary = {}, transition: String = "",
		navigation: Dictionary = {}) -> void:
	if goto(SkeletonScreen.WORLD, world_context(
		_state, _crime_defs, _item_defs, _status_names, loot, scavenged_now, _status_resists,
		_loot_tables, _combat_libs, market_receipt, transition)) \
			and not navigation.is_empty() and _current is SkeletonWorldScreen:
		(_current as SkeletonWorldScreen).restore_navigation(navigation)

func _goto_town(scavenge_receipt: String = "") -> void:
	if not _adopt_resident_injury_if_safe():
		_rt_mounted_diagnostic = "居民伤势来源尚未保存；保留原世界"
		_open_menu()
		return
	_a_he_tea_receipt = ""
	_qinghe_inn_rest_receipt = ""
	_qinghe_market_receipt = {}
	_qinghe_consume_receipt = {}
	_consume_pending = false
	var disturb_receipt := _qinghe_disturb_receipt.duplicate(true)
	var violence_receipt := _qinghe_resident_violence_receipt.duplicate(true)
	if goto(SkeletonScreen.TOWN, _town_context(
			scavenge_receipt, disturb_receipt, violence_receipt)):
		# Adoption can create a canonical pose before this new view exists.
		# Restore it before an unchanged Menu/Atlas exit can persist view defaults.
		if _state.get("qinghe_town", {}).get("schema_version") in [4, 5, 6, 7]:
			if not (_current as SkeletonQingheTownScreen).restore_civilian_act_bookmark(
					_state["qinghe_town"]["player_local_pose"]):
				_rt_mounted_diagnostic = "已保存的现场位置无法恢复"
				_drop_current()
				_open_menu()
				return
		if not _town_navigation.is_empty() and _current is SkeletonQingheTownScreen:
			(_current as SkeletonQingheTownScreen).restore_navigation(_town_navigation)
		_town_navigation.clear()
		_qinghe_disturb_receipt = {}
		_qinghe_resident_violence_receipt = {}
		_qinghe_resident_violence_pending = false


func _goto_encounter(receipt: String = "") -> void:
	var context := encounter_context(_state, receipt)
	if context.is_empty():
		_goto_world()
		return
	var bamboo: bool = _state.get("player_tile") == BambooFieldSource.TILE_ID and _uses_hex_local_maps(_state)
	if bamboo:
		if not _ensure_bamboo_visit("east" if not _encounter_arrival_port_id.is_empty() else ""):
			_rt_mounted_diagnostic = "竹道现场尚未保存；保留原进度"
			_open_menu()
			return
		context["bamboo_owned"] = true
		if _encounter_area_id == "exterior":
			var body: Array = _bamboo_live_visit["player_body_subpx"]
			context["player_position"] = [body[0] / 1000.0, body[1] / 1000.0]
	if _encounter_position.is_finite() and (not bamboo or _encounter_area_id != "exterior"):
		context["player_position"] = [_encounter_position.x, _encounter_position.y]
	context["local_area_id"] = _encounter_area_id
	if not _encounter_arrival_port_id.is_empty():
		if SkeletonEncounterTileCatalog.edge_port_for(context["template"], _encounter_arrival_port_id).is_empty():
			# An arrival encounter may change the current location. A port owned
			# by another map must not leak into a later local view.
			_encounter_arrival_port_id = ""
		else:
			context["edge_arrival_port_id"] = _encounter_arrival_port_id
	# Generic goto clears ordinary pause debt. Only this synchronous, successful
	# physical edge handoff may carry the source exploration fraction through
	# that reset; later battle/Menu/cold returns retain their normal policy.
	var edge_clock_phase := _civil_tick_phase \
		if _adjacent_edge_busy and not _encounter_arrival_port_id.is_empty() else -1
	_encounter_receipt = receipt
	var mounted := goto(SkeletonScreen.ENCOUNTER, context)
	if mounted and bamboo and _encounter_area_id == "exterior":
		(_current as SkeletonEncounterTileScreen).apply_bamboo_projection(BambooFieldVisit.project(_bamboo_context, _bamboo_live_visit))
	if mounted and not _encounter_arrival_port_id.is_empty() \
			and _current is SkeletonEncounterTileScreen:
		# The receiver derives its landing/facing from its own validated source.
		# Keep the resulting pose for this run's ordinary refresh/Atlas return,
		# and consume the port so later refreshes cannot teleport the player.
		_encounter_position = (_current as SkeletonEncounterTileScreen).player_position()
		_encounter_area_id = (_current as SkeletonEncounterTileScreen).local_area_id()
		_encounter_arrival_port_id = ""
		if edge_clock_phase >= 0 and _adjacent_edge_clock_held():
			_civil_tick_phase = edge_clock_phase


## The explicit atlas remains WORLD. Normal hex arrivals and Continue instead
## mount the live local map, without an intervening remote-action page.
func _goto_current_local_map() -> bool:
	if _reject_pending_rt_attempt("进入当前地图") or not SkeletonGameState.is_valid(_state):
		return false
	if not SkeletonGameState.mass_grave_companion_visit(_state).is_empty(): return _goto_companion()
	if not SkeletonGameState.escort_ledger_visit(_state).is_empty(): return _goto_ledger()
	if _state.get("player_tile") == CompanionGeometry.TILE_ID and _state.get("companions", {}).get("lu_qing", {}).get("phase") == "accompanying":
		var entered := SkeletonGameState.plan_enter_mass_grave_companion(_rt_sparring_transaction_base(), CompanionGeometry.definition())
		return _commit_civilian_plan(entered) and _goto_companion()
	if _uses_town_scene(_state):
		_goto_town()
		return _current_id == SkeletonScreen.TOWN
	# Downed field saves retain the existing recovery surface; an unwalkable
	# arrival must not strand its medicine/rally actions inside a local map.
	if not SkeletonGameState.can_act(_state):
		return false
	if encounter_context(_state).is_empty():
		push_error("SkeletonMain: 当前地点没有合法地图，保留世界状态")
		return false
	_goto_encounter()
	return _current_id == SkeletonScreen.ENCOUNTER


func _reset_local_map_navigation() -> void:
	_bamboo_live_visit = {}
	_bamboo_context = null
	_bamboo_was_interior = false
	_encounter_receipt = ""
	_encounter_position = Vector2(INF, INF)
	_encounter_area_id = "exterior"
	_encounter_arrival_port_id = ""
	_town_navigation.clear()


func _remember_town_atlas_navigation() -> void:
	if _current is SkeletonQingheTownScreen and _uses_town_scene(_state):
		_town_navigation = (_current as SkeletonQingheTownScreen).navigation_snapshot()


static func _uses_hex_local_maps(state: Dictionary) -> bool:
	var world_v: Variant = state.get("world", {})
	return world_v is Dictionary and String((world_v as Dictionary).get("topology_id", "")) \
		== WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1


## Hiding an atlas action is not authorization. Keep legacy consumers intact,
## while new hex-world environment intents require the actual local screen.
func _reject_remote_hex_environment(action: String) -> bool:
	if _current_id == SkeletonScreen.WORLD and _uses_hex_local_maps(_state):
		push_error("SkeletonMain: 请在当前地图内%s，世界地图不执行环境行动" % action)
		return true
	return false


## Opens the authored midpoint-map screen without committing travel. The context is
## rebuilt from the live canonical state; invalid, terminal, or non-neighbor targets
## fail closed on the source screen. WorldScreen routes its second confirmation here,
## while JourneyScreen routes its final confirmation to `_on_move_requested`.
func _goto_journey(to_tile_id: String, return_screen: String) -> void:
	var context := journey_context(_state, to_tile_id, return_screen)
	if context.is_empty():
		push_error("SkeletonMain._goto_journey: route is unavailable or stale")
		if return_screen == SkeletonScreen.TOWN:
			_refresh_town_after_inventory()
		else:
			_goto_world()
		return
	goto(SkeletonScreen.JOURNEY, context)


func _refresh_town_after_scavenge(scavenge_receipt: String) -> void:
	if _current_id == SkeletonScreen.MENU:
		return
	var town := _current as SkeletonQingheTownScreen
	if town != null:
		town.set_context(_town_context(scavenge_receipt))
		return
	_goto_town(scavenge_receipt)


func _refresh_town_after_inventory() -> void:
	if _current_id == SkeletonScreen.MENU:
		return
	var town := _current as SkeletonQingheTownScreen
	if town != null:
		town.set_context(_town_context())
		return
	_goto_world()


## Equipment remounts project the saved result without discarding the player's
## local page, scroll and equipment focus. This snapshot never enters GameState.
func _inventory_navigation_snapshot() -> Dictionary:
	return (_current as SkeletonWorldScreen).navigation_snapshot() \
		if _current is SkeletonWorldScreen else {}


func _refresh_after_inventory(keep_town: bool, navigation: Dictionary) -> void:
	if keep_town:
		_refresh_town_after_inventory()
	else:
		_goto_world([], false, {}, "", navigation)


## Consumption owns a closed receipt and a duplicate-input latch: its reducer candidate is
## saved while live state and the previous truthful receipt remain untouched. Rejected and failed
## intents still refresh the originating screen from live state. The Main-level latch remains set
## through that refresh and is released on the next event turn, after replacement controls exist.
func _refresh_after_consume(town_origin: bool, receipt: Variant = null) -> void:
	if _current_id == SkeletonScreen.MENU:
		call_deferred("_release_consume_intent")
		return
	if receipt is Dictionary and not (receipt as Dictionary).is_empty():
		_qinghe_consume_receipt = (receipt as Dictionary).duplicate(true)
	if _current is LedgerExplorer or _current is CompanionExplorer:
		_current.call("sync_world", _state)
		_current.call("set_recovery_options", _consume_choices(_state, _item_defs))
		call_deferred("_release_consume_intent")
		return
	if town_origin:
		var town := _current as SkeletonQingheTownScreen
		if town != null:
			town.set_context(_town_context())
		else:
			goto(SkeletonScreen.TOWN, _town_context())
	else:
		_goto_world()
	call_deferred("_release_consume_intent")


func _release_consume_intent() -> void:
	_consume_pending = false


func _refresh_town_after_tea(receipt: Variant = null) -> void:
	var town := _current as SkeletonQingheTownScreen
	if town == null:
		return
	# A rejected request refreshes availability but preserves the committed receipt and route.
	if receipt != null:
		_a_he_tea_receipt = String(receipt)
	town.set_context(_town_context())


func _refresh_town_after_inn_rest(receipt: Variant = null) -> void:
	if _current_id == SkeletonScreen.MENU:
		return
	if receipt != null:
		_qinghe_inn_rest_receipt = String(receipt)
	var town := _current as SkeletonQingheTownScreen
	if town != null:
		town.set_context(_town_context())
		return
	goto(SkeletonScreen.TOWN, _town_context())


func _refresh_after_market(receipt: Variant = null) -> void:
	if _current_id == SkeletonScreen.MENU:
		return
	var town := _current as SkeletonQingheTownScreen
	if town != null:
		if receipt is Dictionary and not (receipt as Dictionary).is_empty():
			_qinghe_market_receipt = (receipt as Dictionary).duplicate(true)
		town.set_context(_town_context())
		return
	_goto_world([], false, (receipt as Dictionary).duplicate(true) \
		if receipt is Dictionary else {})


## Town journal context is assembled only in Main: the screen receives display DTOs and emits
## existing item-id/slot intents, while content lookup, preview calculation and canonical state
## remain above the scene boundary. Rebuilding this dictionary after an inventory intent refreshes
## the open journal without replacing the Town screen or its transient local-space coordinate.
func _town_context(scavenge_receipt: String = "", disturb_receipt: Dictionary = {},
		violence_receipt: Dictionary = {}) -> Dictionary:
	var consumables := _consume_choices(_state, _item_defs)
	var item_catalog: Dictionary = BuildAdapter.load_catalogs(_state)["gear"] if _rich_build_enabled(_state) else {}
	var inventory_rows := _inventory_rows(_state, item_catalog.get("item_defs", _item_defs))
	var equippables := _equip_choices(_state, _item_defs, _status_names)
	var equipment_count := equippables.size()
	if _rich_build_enabled(_state):
		# Rich equipment is instance-owned; the retained V1 intent list is deliberately empty.
		var owned_counts := _inventory_counts(_state)
		var equipment_defs: Dictionary = item_catalog.get("item_defs", {})
		equipment_count = 0
		for definition_id: String in owned_counts:
			if RichCatalog.is_equipment(equipment_defs.get(definition_id)):
				equipment_count += int(owned_counts[definition_id])
	var equipped_rows := _equipped_rows(_state, _item_defs, _status_names)
	var tea_plan_v: Variant = SkeletonGameState.plan_a_he_tea(_state)
	var rest_plan_v: Variant = SkeletonGameState.plan_qinghe_inn_rest(_state)
	var exit_offer := town_exit_projection(_state, QingheTownLayout.EXIT_WEST_GATE)
	var market := _market_projection(_state, _item_defs, _crime_defs, _qinghe_market_receipt)
	var receipts: Array[String] = []
	for receipt in [scavenge_receipt, _a_he_tea_receipt, _qinghe_inn_rest_receipt, _rich_market_receipt_text]:
		if not String(receipt).is_empty():
			receipts.append(String(receipt))
	if not _qinghe_consume_receipt.is_empty():
		receipts.append(_consume_receipt_text(_qinghe_consume_receipt))
	if not disturb_receipt.is_empty():
		receipts.append(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["disturb_receipt"]) % [
			String(disturb_receipt.get("crime_instance_id", "")),
			int(disturb_receipt.get("wanted_points_after", 0)),
			int(disturb_receipt.get("law_heat_after", 0)),
			String(disturb_receipt.get("report_hash", "")),
		])
	var receipt_identity := _qinghe_resident_identity(
		String(violence_receipt.get("target_id", "")), QINGHE_RESIDENT_ENVIRONMENT)
	if not violence_receipt.is_empty() and not receipt_identity.is_empty():
		receipts.append(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
			"resident_violent_receipt_named"]) % [
			String(SkeletonBattleLog.QINGHE_TOWN_TEXT[receipt_identity["name_key"]]),
			String(violence_receipt.get("crime_instance_id", "")),
			int(violence_receipt.get("wanted_points_after", 0)),
			int(violence_receipt.get("law_heat_after", 0)),
			String(violence_receipt.get("report_hash", "")),
		])
	var player: Dictionary = _state.get("player", {})
	var stats: Dictionary = player.get("stats", {})
	var living := {
		"vitals": {
			"hp": int(stats.get("hp", 0)),
			"hp_max": int(player.get("hp_max", 0)),
			"satiety": int(_state.get(SkeletonGameState.SATIETY_KEY, 0)),
			"coin": int(_state.get(SkeletonGameState.COIN_KEY, 0)),
		},
		"equipment_count": equipment_count,
		"consumable_count": consumables.size(),
		"tea": _town_tea_projection(tea_plan_v),
		"rest": _town_rest_projection(rest_plan_v),
		"exit": _town_exit_living_projection(exit_offer),
		"market": market.duplicate(true),
		"receipts": receipts,
	}
	if _rich_build_enabled(_state):
		living["rich_market"] = _rich_market_projection()
	var context := {
		"state": _state.duplicate(true),
		"location_projection": town_location_projection(_state),
		"scavenge_receipt": scavenge_receipt,
		"consumables": consumables,
		"inventory_rows": inventory_rows,
		"equippables": equippables,
		"equipped_rows": equipped_rows,
		"a_he_tea_available": tea_plan_v != null,
		"a_he_tea_receipt": _a_he_tea_receipt,
		"qinghe_inn_rest_available": rest_plan_v != null,
		"civil_sleep_available": CivilLifeProjection.enabled(_state) \
			and SkeletonGameState.can_act(_state) \
			and int(_state.get("coin", 0)) >= SkeletonGameState.QINGHE_INN_REST_COIN_COST \
			and not _has_pending_rt_attempt(_state),
		"qinghe_inn_rest_receipt": _qinghe_inn_rest_receipt,
		"qinghe_disturb_available": qinghe_disturb_available(_state),
		"qinghe_disturb_receipt": disturb_receipt.duplicate(true),
		"violent_target_seeds": qinghe_resident_violent_target_seeds(_state),
		"qinghe_resident_violence_receipt": violence_receipt.duplicate(true),
		"town_exit_offer": exit_offer,
		"lu_qing_companion": _lu_qing_current_facts(),
		"living": living,
	}
	if _rich_build_enabled(_state):
		context["build_workspace_ready"] = true
	return context


static func _town_tea_projection(plan_v: Variant) -> Dictionary:
	var out := {
		"available": plan_v is Dictionary,
		"label": String(SkeletonBattleLog.QINGHE_TOWN_TEXT["a_he_tea_button"]),
	}
	if plan_v is Dictionary:
		var plan := plan_v as Dictionary
		out["label"] = String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
			"journal_living_tea_offer"]) % [
			int(plan.get("grain_before", 0)), int(plan.get("grain_after", 0)),
			int(plan.get("satiety_before", 0)), int(plan.get("satiety_after", 0)),
		]
	return out


static func _town_rest_projection(plan_v: Variant) -> Dictionary:
	var out := {
		"available": plan_v is Dictionary,
		"label": String(SkeletonBattleLog.QINGHE_TOWN_TEXT["qinghe_inn_rest_button"]),
	}
	if plan_v is Dictionary:
		var plan := plan_v as Dictionary
		out["label"] = String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
			"journal_living_rest_offer"]) % [
			int(plan.get("coin_before", 0)), int(plan.get("coin_after", 0)),
			int(plan.get("hp_before", 0)), int(plan.get("hp_after", 0)),
		]
	return out


static func _town_exit_living_projection(projected: Dictionary) -> Dictionary:
	var out := projected.duplicate(true)
	out["label"] = String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
		"journal_living_exit"])
	var offer_v: Variant = projected.get("offer", null)
	if offer_v is Dictionary:
		var offer := offer_v as Dictionary
		var quote_v: Variant = offer.get("quote", null)
		if quote_v is Dictionary and bool(offer.get("allowed", false)):
			var quote := quote_v as Dictionary
			out["label"] = String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
				"notice_town_exit"]) % [
				String(projected.get("target_name", "")), int(quote.get("days_elapsed", 0)),
				int(offer.get("satiety_before", 0)), int(offer.get("satiety_after", 0)),
			]
		if bool(offer.get("terminal_on_arrival", false)):
			out["label"] += " · " + String(SkeletonBattleLog.UI["travel_terminal"]) % [
				int(offer.get("satiety_before", 0)), int(offer.get("satiety_after", 0))]
	return out


static func town_exit_projection(state: Dictionary, exit_id: String) -> Dictionary:
	var declared := QingheTownLayout.declared_exit(exit_id)
	var origin_id := String(state.get("player_tile", ""))
	if declared.is_empty() or not QingheTownLayout.supports_tile(origin_id):
		return {}
	var target_id := "tile.qinghe.ruined_temple" \
		if origin_id == QingheTownLayout.LIUXI_TEMPLATE_TILE_ID \
		else String(declared.get("target_id", ""))
	var offers := _travel_offers(state)
	var offered_v: Variant = offers.get(target_id, null)
	if not offered_v is Dictionary:
		return {}
	var offer := offered_v as Dictionary
	if not SkeletonGameState.is_valid_travel_offer(offer, origin_id, target_id):
		return {}
	var grid_v: Variant = SkeletonGameState.assemble_world_grid(state)
	if not grid_v is WorldGrid:
		return {}
	var target := SkeletonGameState.find_tile(grid_v as WorldGrid, target_id)
	if target == null or target.display_name.is_empty():
		return {}
	var projected := {
		"exit_id": exit_id,
		"target_id": target_id,
		"target_name": target.display_name,
		"offer": offer.duplicate(true),
	}
	projected["binding"] = QingheTownLayout.exit_projection_binding(projected)
	return projected


## Initial closed projection DTO for the one authored Qinghe screen.  The screen
## owns later door/floor transitions transiently; only canonical player_tile is
## read here, and no local coordinate/site/floor is written back to state.
static func town_location_projection(state: Dictionary) -> Dictionary:
	var tile_id := String(state.get("player_tile", ""))
	var tile_name := String(SkeletonBattleLog.QINGHE_TOWN_TEXT["tile_qinghe_name"])
	var world_v: Variant = state.get("world", null)
	if world_v is Dictionary and (world_v as Dictionary).get("tiles", null) is Dictionary:
		var grid_v: Variant = SkeletonGameState.assemble_world_grid(state)
		if grid_v is WorldGrid:
			var tile: WorldTileState = SkeletonGameState.find_tile(grid_v as WorldGrid, tile_id)
			if tile != null and not tile.display_name.is_empty():
				tile_name = tile.display_name
	if tile_id == QingheTownLayout.LIUXI_TEMPLATE_TILE_ID:
		tile_name = String(SkeletonBattleLog.QINGHE_TOWN_TEXT["tile_liuxi_name"])
	var projection := QingheTownLayout.location_projection(tile_name)
	projection["tile_id"] = tile_id
	projection["site_name"] = SkeletonBattleLog.QINGHE_TOWN_TEXT["site_street"]
	projection["floor_name"] = SkeletonBattleLog.QINGHE_TOWN_TEXT["floor_exterior"]
	return projection


# ---------- 共用下推构造（**运行时与截图工具的唯一权威**，D3）----------
#
# **为什么这一段是静态的、且参数里没有任何 Main 成员**：`shot_runner.gd` 是 SceneTree 脚本，**不实例化
# Main**（它只渲染单屏），故它拿不到 `_state`/`_crime_defs`/`_item_defs`。D3 之前它自己另写了一份下推
# （world 分支只给 `{state}`），于是 S1/S2/S3 每往世界屏加一区，截图就少一类数据——2026-07-25 实测截出
# 来的世界屏「作恶/行装/武学/强敌」四区全空，**留档不反映真实游戏**（三张图因此删除不入库）。同一个病的
# 另一面是装配：`--world-encounter` 用 new_game 默认 kill loadout 打追捕，复现的是 `5d2a84d` 之前的行为。
# 修法 = 把「下推什么」与「怎么装配」各收成**一个**函数，两边都只准经它。
#
# **为什么落在 SkeletonMain 而不是 SkeletonGameState**：这几块产的是**展示形状**（`display_name`/
# `current`/`here`/按 UI 需要排序），是 Main→屏 的下推词汇，不是 canonical 状态或世界规则——把它搬进
# GameState 会让「canonical 状态 + 规则」那一层开始认识 UI。且 `PURSUIT_PLAYER_LOADOUT`/`_world_named`
# 本就在此（CONTRACT 与两条既有测试挂在 `SkeletonMain.` 上），搬走是为搬而搬。先例也已存在：
# `shot_runner.gd` 早就静态读 `SkeletonMain.SCREENS`（屏幕权威在 Main），本段只是沿同一条路再走一步。
#
# **纪律**：本段全部 `static`、只吃参数、只返纯数据、不碰场景树、不读盘（目录由调用方注入——Main 在
# `_ready` 一次性加载且只读全程不变，shot_runner 自己加载一次；共用函数**不许**自己去 load）。

## 世界屏 context 的**唯一构造点**（`_goto_world` 与 `shot_runner --screen world` 共用）。
## `state` = 当前 GameState（`{}` = 尚无进行中的游戏，boss 区据此隐藏）；`crime_defs`/`item_defs` =
## Main `_ready` 加载的两份只读目录。`loot`/`scavenged_now` 是**上一次搜刮的瞬态回执**（见 `_goto_world`）。
## ~~**刻意不收 `_loot_tables`**：掉表只在 `scavenge` 结算里查……世界屏展示侧一个字都不读它~~
## —— **Y1（2026-08-01）推翻了后半句**：世界屏「武学」那一行末尾要说「那几本秘籍出在哪一格、
## 那儿的收获里有几成是它」，而这两件事**只有掉表答得出**。前半句仍然成立（结算侧照旧只在
## `scavenge`/`battle_spoils` 里查），改的是「展示侧读不读它」这一句。见末尾 `manual_trail` 那段。
##
## **`status_names`（V2）= `{status_id: display_name}`**（`SkeletonGameState.load_status_names` 的返回）。
## **为什么它是一个参数而不是本函数自己 load**：本段的第一条纪律就是「共用函数不许自己去 load，
## 目录由调用方注入」（Main 在 `_ready` 一次、`shot_runner` 自己一次）—— `crime_defs`/`item_defs` 是
## 同一条路，这里只是第三份目录。**它也不是 `world_context` 的第四个顶层键**：词条名跟着
## `stat_preview` 走，属于「这一个动作」，故键集逐键不变（`test_shot_runner` 那道同源门照旧绿）。
##
## **⚠ 与 Z4 §五那句「加参数 = 动 shot_runner，D3 明文禁止」的关系（本棒推翻了它的一半）**：
## D3 那条纪律的原话是「**往世界屏加区** = 往 `world_context` 加键，不需要也不准动 `shot_runner`」，
## 它要挡的是**截图工具自己另拼一份下推**（world 分支曾只给 `{state}`，于是四个区在所有截图里全空）。
## **注入一份目录不是那件事**：`shot_runner` 仍然只调本函数、仍然零下推逻辑，改的只是它多 load 一份
## 目录再传进来 —— 而 `shot_runner.STEP_ENTRIES` 那段注释早就写明了这条路是允许的：
## 「要加就把那份目录一路传进来，不是在这里偷偷 load」。
##
## **`status_names` 给了空默认值，而那个默认值是本函数最危险的一处 —— 所以它有一道自己的门。**
## 漏传不会编译红（默认 `{}`），屏会退回裸 `status.*` id（`_perk_name` 的兜底）—— 那不是谎，但
## **运行时印「词条 背水」而截图里印「词条 status.beishui」就是 D3 病灶的复发**（留档与游戏分叉，
## 只不过粒度从「整区空掉」缩到「一串裸 ID」）。故 `test_world_screen` 有一条门**拿 `shot_runner` 真
## 装出来的那一屏**断言词条名是真中文（`test_the_screenshot_tool_shows_the_same_perk_names_the_game_does`）。
## **为什么不干脆去掉默认值让漏传编译不过**（那本来更强）：`test_shot_runner.gd` 里有一处三参调用，
## 而那个文件不在本棒 owns 里 —— 与其让别人的文件编译红，不如把「不许分叉」写成一条自己守得住的门。
##
## **`status_resists`（R2）= `{status_id: {element: signed_bp}}`**（`SkeletonGameState.load_status_resists`
## 的返回）。它是第四份注入目录，理由与 `status_names` 逐字相同（共用函数不许自己 load）。
## **它是 `world_context` 的第 11 个顶层键 `exposure` 的唯一输入** —— 而这一次**确实是往世界屏加了一区**
## （「可去之处」那几颗按钮之前多一行），故 D3 那条纪律的正文在这里适用：**往世界屏加区 = 往
## `world_context` 加键**，`shot_runner` 只多 load 一份目录再传进来，一行下推逻辑都不加。
## 缺省 `{}` → `exposure` 恒为空数组 → 那一行整行不出现（降级成 R2 之前的样子，不编数、不留半句话）。
##
## **`boss_exposure`（Q-4）= `[{element, bp, percent, perk_id, perk_name, ward}]`**，第 13 个顶层键，
## 见 `_boss_exposure_rows`：常驻强敌那一场的**敌方**单位身上挂着的词条对各属性的抗性/罩门。
## 形状与 `exposure` **逐键相同**（同一个 `_resist_rows` 产的），故屏侧渲染也是同一段代码。
## **它同样不需要第五份注入目录**：两个输入 `status_names`/`status_resists` 已经是本函数的参数
## （R2/V2 注入的那两份），敌方 status id 由 `SkeletonWorldEncounter` 自己按 ID 定位内容文件
## （同 `tally` 走 `enemy_roster` 的既定路）—— 故 **`shot_runner` 又一次一个字节都不用改**，
## D3 那条纪律（「往世界屏加区 = 往 `world_context` 加键」）在这里也只需要加键那一半。
## 缺省（`status_resists` 为 `{}` 或 `state` 为空）→ 空数组 → 那一行整行不出现（不编数、不留半句话）。
##
## **`tally`（P2）= `{tile_id: 放倒过的人次}`**，第 12 个顶层键，见 `_tile_tally`。
## **它不需要第五份注入目录**：数据源是 `state.record.defeated`（存档里就有）与
## `data/{encounter_triggers,encounters}/`（`SkeletonWorldEncounter` 自己按 ID 定位文件，同
## `build_setup` 的既定路径）—— 故 `shot_runner` 这次**一个字节都不用改**，D3 那条纪律的正文
## （「往世界屏加区 = 往 `world_context` 加键」）在这里恰好只需要加键那一半。
##
## **`qi_supply`（W3）= `{tile_id: {"player": [min, max], "enemy": [min, max]}}`**，第 14 个顶层键，
## 见 `_tile_qi_supply`：这一格会撞见的那几场仗里，**两侧每回合各回多少内力**。
## 数据源同 `tally` 那条路（`tile.encounter_tables` → `WorldEncounterTrigger` → `EncounterSetup`），
## 故**同样不需要第五份注入目录、`shot_runner` 同样一个字节都不用改**。
## 缺省（无 world / 该 tile 无装配好的遭遇）→ 该 tile 的键不存在 → 那一格整格不印（同 `tally`）。
##
## **`manual_trail`（Y1）= `{}` 或 `{in_bag}` 或 `{tile_id, display_name, days, table_id, chance_bp,
## chance_percent}`**，第 15 个顶层键，见 `_manual_trail`：**那几套还练不了的武学，它们缺的秘籍下一步在哪。**
## **它是这个函数第一次需要掉表目录**（第五份注入参数 `loot_tables`）—— 上面那段「刻意不收 `_loot_tables`」
## 因此被本棒推翻了一半，理由写在 `_manual_trail` 上面：**「哪张表里有秘籍」此前是屏里一行写死的常量**
## （`SkeletonWorldScreen.BUILD_MANUAL_LOOT_TABLE`），而屏不加载任何数据 —— Main 加载得了，
## 于是这一句第一次是**推出来的**而不是抄出来的。缺省 `{}` → 整行不出现（降级成 Y1 之前的样子，不编数）。
## `shot_runner` 的 world 分支**早就为别的用途 load 过这份目录**（Q-2 那次），故这次连多 load 一行都不必。
static func world_context(state: Dictionary, crime_defs: Dictionary, item_defs: Dictionary,
		status_names: Dictionary = {}, loot: Array = [], scavenged_now: bool = false,
		status_resists: Dictionary = {}, loot_tables: Dictionary = {},
		combat_libs: Dictionary = {}, market_receipt: Dictionary = {}, transition: String = "") -> Dictionary:
	var context := {
		"state": state, "crimes": _crime_choices(crime_defs),
		"dead_end": _journey_dead_end(state, item_defs, crime_defs),
		"loot": loot, "scavenged_now": scavenged_now,
		"equippables": _equip_choices(state, item_defs, status_names),
		"equipped_rows": _equipped_rows(state, item_defs, status_names),
		"builds": _build_choices(state, item_defs, combat_libs), "boss": _boss_offer(state),
		"rival": _rival_offer(state),
		"learnables": _learn_choices(state, item_defs), "learned_count": SkeletonGameState.learned_skills(state).size(),
		"consumables": _consume_choices(state, item_defs),
		"exposure": _exposure_rows(state, item_defs, status_names, status_resists),
		"tally": _tile_tally(state),
		"boss_exposure": _boss_exposure_rows(state, status_names, status_resists),
		"qi_supply": _tile_qi_supply(state),
		"manual_trail": _manual_trail(state, item_defs, loot_tables),
		"travel_offers": _travel_offers(state),
		"vignette": _tile_vignette_context(state, loot, scavenged_now, market_receipt),
		"market": _market_projection(state, item_defs, crime_defs, market_receipt),
		"encounter_entry": _encounter_entry(state),
		"map_graph": _world_map_graph(state),
		"transition": transition,
	}
	if _rich_build_enabled(state):
		context["build_workspace_ready"] = true
	return context


static func _world_map_graph(state: Dictionary) -> Dictionary:
	var world := state.get("world", {}) as Dictionary
	if String(world.get("topology_id", "")) != WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1:
		return {}
	var grid_v: Variant = SkeletonGameState.assemble_world_grid(state)
	if not grid_v is WorldGrid:
		return {}
	var grid := grid_v as WorldGrid
	var edges: Array = []
	for tile_v in grid.all_tiles():
		var tile := tile_v as WorldTileState
		for neighbor_v in grid.neighbors(int(tile.coords[0]), int(tile.coords[1])):
			var neighbor := neighbor_v as WorldTileState
			if tile.id < neighbor.id:
				edges.append([tile.id, neighbor.id])
	edges.sort_custom(func(a: Array, b: Array) -> bool:
		return String(a[0]) < String(b[0]) if String(a[0]) != String(b[0]) \
			else String(a[1]) < String(b[1]))
	return {"topology_id": grid.topology_id(), "region_id": String(world.get("region_id", "")),
		"edges": edges}


static func _encounter_source_tile(state: Dictionary) -> Dictionary:
	var grid_v: Variant = SkeletonGameState.assemble_world_grid(state)
	if not grid_v is WorldGrid:
		return {}
	var tile := SkeletonGameState.find_tile(grid_v as WorldGrid, String(state.get("player_tile", "")))
	return tile.to_dict() if tile != null else {}


static func _encounter_entry(state: Dictionary) -> Dictionary:
	var tile_id := String(state.get("player_tile", ""))
	if tile_id == SkeletonGameState.WORLD_START_TILE:
		return {}
	var template := SkeletonEncounterTileCatalog.template_for(tile_id, _encounter_source_tile(state))
	if template.is_empty():
		return {}
	return {
		"tile_id": tile_id,
		"display_name": String(template["display_name"]),
		"subtitle": String(template["subtitle"]),
		"enabled": SkeletonGameState.can_act(state),
	}


static func encounter_context(state: Dictionary, receipt: String = "") -> Dictionary:
	if not SkeletonGameState.is_valid(state):
		return {}
	var tile_id := String(state.get("player_tile", ""))
	var source_tile := _encounter_source_tile(state)
	var template := SkeletonEncounterTileCatalog.template_for(tile_id, source_tile)
	if template.is_empty() or not SkeletonEncounterTileCatalog.is_valid_template(template):
		return {}
	var mass_grave_action := SkeletonEncounterTileCatalog.action_for(tile_id, "engage", source_tile)
	var context := {
		"template": template,
		"civil_clock": CivilLifeProjection.clock_text(state),
		"receipt": receipt,
		"can_act": SkeletonGameState.can_act(state),
		"scavenge_ready": SkeletonGameState.has_scavenge_source(state, tile_id) \
			and SkeletonGameState.can_scavenge(state, tile_id),
		"rt_readiness_action_id": "engage" if tile_id == D01Readiness.TILE_ID \
			and String(mass_grave_action.get("encounter_id", "")) == D01Readiness.TRIGGER_ID else "",
	}
	if _rich_build_enabled(state):
		context["build_workspace_ready"] = true
	return context


static func _tile_vignette_context(state: Dictionary, loot: Array, scavenged_now: bool,
		market_receipt: Dictionary) -> Dictionary:
	var grid_v: Variant = SkeletonGameState.assemble_world_grid(state)
	if grid_v == null:
		return {}
	var here_id := String(state.get("player_tile", SkeletonGameState.WORLD_START_TILE))
	var here := SkeletonGameState.find_tile(grid_v as WorldGrid, here_id)
	if here == null:
		return {}
	var facts_v: Variant = WorldTileDisplayFacts.project(here)
	if facts_v == null:
		return {}
	var actions: Array = []
	var can_act := SkeletonGameState.can_act(state)
	var has_source := SkeletonGameState.has_scavenge_source(state, here_id)
	var can_scavenge := has_source and SkeletonGameState.can_scavenge(state, here_id)
	var scavenge_reason := ""
	if not can_act:
		scavenge_reason = "terminal"
	elif not has_source:
		scavenge_reason = "no_source"
	elif not can_scavenge:
		scavenge_reason = "cooldown"
	actions.append({
		"kind": "scavenge", "target_id": here_id,
		"enabled": can_act and can_scavenge, "reason": scavenge_reason, "offer": {},
	})
	var offers := _travel_offers(state)
	var targets: Array = offers.keys()
	targets.sort()
	for target_id_v in targets:
		var target_id := String(target_id_v)
		var offer := offers[target_id] as Dictionary
		actions.append({
			"kind": "travel", "target_id": target_id,
			"enabled": bool(offer.get("allowed", false)), "reason": String(offer.get("reason", "")),
			"offer": offer.duplicate(true),
		})
	if here_id == SkeletonGameState.BOSS_TILE:
		var boss: Dictionary = _boss_offer(state)
		var boss_completed: bool = bool(boss.get("completed", false))
		var boss_enabled: bool = bool(boss.get("here", false)) and not boss_completed
		var boss_reason := ""
		if boss_completed:
			boss_reason = "completed"
		elif not can_act:
			boss_reason = "terminal"
		elif not boss_enabled:
			boss_reason = "unavailable"
		actions.append({
			"kind": "boss", "target_id": String(boss.get("enc_id", SkeletonGameState.BOSS_ENC)),
			"enabled": boss_enabled, "reason": boss_reason,
			"offer": boss.duplicate(true),
		})
	var receipt: Dictionary = market_receipt.duplicate(true)
	if receipt.is_empty() and scavenged_now:
		receipt = {"kind": "scavenge", "items": loot.duplicate(true)}
	var context_v: Variant = SkeletonTileVignetteContext.compose(
		state, facts_v as Dictionary, actions, receipt)
	return context_v as Dictionary if context_v != null else {}


static func _travel_offers(state: Dictionary) -> Dictionary:
	var out: Dictionary = {}
	var grid: Variant = SkeletonGameState.assemble_world_grid(state)
	if grid == null:
		return out
	var here_id: String = String(state.get("player_tile", SkeletonGameState.WORLD_START_TILE))
	var here: WorldTileState = SkeletonGameState.find_tile(grid as WorldGrid, here_id)
	if here == null:
		return out
	for tile_v in (grid as WorldGrid).neighbors(here.coords[0], here.coords[1]):
		var tile := tile_v as WorldTileState
		var offered: Dictionary = SkeletonGameState.travel_offer(state, tile.id)
		if not offered.is_empty():
			out[tile.id] = offered
	return out


## Player-safe input for the midpoint map. It is a projection of one live travel
## offer, never a second offer or partial travel state. Unknown destinations retain
## the same name/terrain redaction as the regional map until the real transaction
## arrives and raises their visibility.
static func journey_context(state: Dictionary, to_tile_id: String,
		return_screen: String) -> Dictionary:
	if not SkeletonGameState.is_valid(state) \
			or not return_screen in [SkeletonScreen.WORLD, SkeletonScreen.TOWN]:
		return {}
	var source_id := String(state.get("player_tile", ""))
	var offers := _travel_offers(state)
	var offer_v: Variant = offers.get(to_tile_id, null)
	if not offer_v is Dictionary:
		return {}
	var offer := offer_v as Dictionary
	if not SkeletonGameState.is_valid_travel_offer(offer, source_id, to_tile_id) \
			or not bool(offer.get("allowed", false)) \
			or bool(offer.get("terminal_on_arrival", false)):
		return {}
	var grid_v: Variant = SkeletonGameState.assemble_world_grid(state)
	if not grid_v is WorldGrid:
		return {}
	var source := SkeletonGameState.find_tile(grid_v as WorldGrid, source_id)
	var target := SkeletonGameState.find_tile(grid_v as WorldGrid, to_tile_id)
	if source == null or target == null:
		return {}
	var redacted := target.visibility == "unknown"
	var quote := offer.get("quote", {}) as Dictionary
	var activity := _journey_ambush_activity(target)
	var reroute := _journey_reroute_activity(state, target.id, offers, grid_v as WorldGrid)
	var reroute_offer: Dictionary = {}
	if not reroute.is_empty():
		var reroute_offer_v: Variant = offers.get(String(reroute.get("delta_value", "")), null)
		if reroute_offer_v is Dictionary:
			reroute_offer = (reroute_offer_v as Dictionary).duplicate(true)
	var binding := StateHash.of({
		"activity": activity.duplicate(true),
		"offer": offer.duplicate(true),
		"reroute": reroute.duplicate(true),
		"reroute_offer": reroute_offer,
		"return_screen": return_screen,
		"source_id": source_id,
		"target_id": to_tile_id,
	})
	if binding.is_empty():
		return {}
	return {
		"activity": activity,
		"binding": binding,
		"days": int(quote.get("days_elapsed", 0)),
		"reroute": reroute,
		"return_screen": return_screen,
		"satiety_after": int(offer.get("satiety_after", 0)),
		"satiety_before": int(offer.get("satiety_before", 0)),
		"source_id": source.id,
		"source_name": source.display_name,
		"source_terrain": source.terrain,
		"target_id": target.id,
		"target_name": "未探明地" if redacted else target.display_name,
		"target_redacted": redacted,
		"target_terrain": "fog" if redacted else target.terrain,
	}


## First closed S4 caravan activity. A known risky destination may disclose an ambush-watch
## branch, but it owns no new arithmetic: accepting it submits the existing TravelOffer, whose
## guaranteed movement delta is exactly `player_tile = target.id`. Encounter RNG remains inside
## `SkeletonGameState.move_to`; unknown destinations receive no activity projection at all.
static func _journey_ambush_activity(target: WorldTileState) -> Dictionary:
	if target == null or target.visibility == "unknown":
		return {}
	var bp := SkeletonGameState.tile_ambush_bp(target)
	if bp <= 0:
		return {}
	var risk_text := ""
	match SkeletonGameState.bandit_disclosure(target.visibility):
		SkeletonGameState.BANDIT_EXACT:
			risk_text = String(SkeletonBattleLog.UI["bandit_exact"]) % [
				SkeletonGameState.bandit_percent(bp)]
		SkeletonGameState.BANDIT_BAND:
			var band := SkeletonGameState.bandit_band(bp)
			risk_text = String(SkeletonBattleLog.BANDIT_BAND_TEXT.get(band, band))
		_:
			return {}
	return {
		"delta_path": "player_tile",
		"delta_value": target.id,
		"id": SkeletonJourneyScreen.AMBUSH_ACTIVITY_ID,
		"risk_text": risk_text,
		"title": "戒备穿过伏击地带",
	}


## A deterministic reroute branch over the same live neighbor offers. Only disclosed
## alternatives are candidates; the safest route wins, then the shorter route, then id.
## Accepting the branch still commits the alternative offer's existing
## `player_tile = alternative.id` delta through `_on_move_requested`.
static func _journey_reroute_activity(state: Dictionary, original_target_id: String,
		offers: Dictionary, grid: WorldGrid) -> Dictionary:
	if not SkeletonGameState.is_valid(state) or grid == null:
		return {}
	var candidates: Array[Dictionary] = []
	for tile_id_v in offers:
		var tile_id := String(tile_id_v)
		if tile_id == original_target_id:
			continue
		var tile := SkeletonGameState.find_tile(grid, tile_id)
		var offer_v: Variant = offers[tile_id]
		if tile == null or tile.visibility == "unknown" or not offer_v is Dictionary:
			continue
		var offer := offer_v as Dictionary
		if not bool(offer.get("allowed", false)) or bool(offer.get("terminal_on_arrival", false)):
			continue
		var quote := offer.get("quote", {}) as Dictionary
		candidates.append({
			"ambush_bp": SkeletonGameState.tile_ambush_bp(tile),
			"days": int(quote.get("days_elapsed", 0)),
			"id": tile.id,
			"name": tile.display_name,
			"satiety_after": int(offer.get("satiety_after", 0)),
			"satiety_before": int(offer.get("satiety_before", 0)),
		})
	if candidates.is_empty():
		return {}
	candidates.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		if int(a["ambush_bp"]) != int(b["ambush_bp"]):
			return int(a["ambush_bp"]) < int(b["ambush_bp"])
		if int(a["days"]) != int(b["days"]):
			return int(a["days"]) < int(b["days"])
		return String(a["id"]) < String(b["id"])
	)
	var choice := candidates[0]
	return {
		"delta_path": "player_tile",
		"delta_value": String(choice["id"]),
		"id": SkeletonJourneyScreen.REROUTE_ACTIVITY_ID,
		"risk_text": "路程 %d 天 · 温饱 %d→%d" % [
			int(choice["days"]), int(choice["satiety_before"]), int(choice["satiety_after"])],
		"title": "改道前往 %s" % [String(choice["name"])],
	}


## Current-state market DTO.  Prices and eligibility come only from SkeletonMarket; the
## screen receives display-ready rows and never performs quote arithmetic.
static func _market_projection(state: Dictionary, item_defs: Dictionary,
		crime_defs: Dictionary = {}, receipt: Dictionary = {}) -> Dictionary:
	if _rich_build_enabled(state):
		return {} # Rich market uses nearby Town stall and exact instance quotes.
	var out: Dictionary = {
		"status": "catalog_unavailable",
		"coin": int(state.get(SkeletonGameState.COIN_KEY, 0)),
		"market_access": 0,
		"buy_rows": [],
		"sell_rows": [],
		"liquidation_rows": [],
		"receipt": receipt.duplicate(true),
	}
	if not SkeletonGameState.is_valid(state) or item_defs.is_empty():
		return out
	var access: int = SkeletonMarket.current_market_access(state)
	out["market_access"] = maxi(access, 0)
	if SkeletonGameState.is_run_terminal(state):
		out["status"] = "terminal"
	elif access <= 0:
		out["status"] = "no_access"
	else:
		out["status"] = "open"
	if String(out["status"]) != "open":
		return out

	var ids: Array = item_defs.keys()
	ids.sort()
	for item_id_v in ids:
		var item_id: String = String(item_id_v)
		var item: LtItemDef = item_defs[item_id]
		if SkeletonMarket.is_buy_catalog_item(item):
			var offered: Dictionary = SkeletonMarket.offer(state, item, SkeletonMarket.SIDE_BUY)
			(out["buy_rows"] as Array).append(_market_row(item, offered))

	var owned: Dictionary = _inventory_counts(state)
	var owned_ids: Array = owned.keys()
	owned_ids.sort()
	for item_id_v in owned_ids:
		var item_id: String = String(item_id_v)
		var count: int = int(owned.get(item_id, 0))
		if count <= 0 or not item_defs.has(item_id):
			continue
		var item: LtItemDef = item_defs[item_id]
		if not SkeletonMarket.is_sell_catalog_item(item):
			continue
		var offered: Dictionary = SkeletonMarket.offer(state, item, SkeletonMarket.SIDE_SELL)
		(out["sell_rows"] as Array).append(_market_row(item, offered))

	# M6a is not a third ordinary market side.  It appears only at the authored black-market
	# venue, for held illegal items, and only when the existing crime contract is available.
	if SkeletonMarket.liquidation_venue_access(state) > 0 \
			and crime_defs.get(SkeletonMarket.LIQUIDATION_CRIME_ID, null) is ClCrimeDef:
		var crimes: Array = (state["wanted"] as Dictionary)["crimes"]
		var crime_instance_id: String = _next_crime_instance_id(crimes)
		for item_id_v in owned_ids:
			var item_id: String = String(item_id_v)
			if int(owned.get(item_id, 0)) <= 0 or not item_defs.has(item_id):
				continue
			var item: LtItemDef = item_defs[item_id]
			if not SkeletonMarket.is_liquidation_catalog_item(item):
				continue
			var offered: Dictionary = SkeletonMarket.liquidation_offer(
				state, item, crime_instance_id, crime_defs)
			(out["liquidation_rows"] as Array).append(
				_liquidation_row(item, offered))
	return out


static func _market_row(item: LtItemDef, offered: Dictionary) -> Dictionary:
	return {
		"side": String(offered.get("side", "")),
		"item_id": item.id,
		"display_name": item.display_name if not item.display_name.is_empty() else item.id,
		"unit_price": int(offered.get("unit_price", 0)),
		"allowed": bool(offered.get("allowed", false)),
		"reason": String(offered.get("reason", SkeletonMarket.REASON_BAD_STATE)),
		"owned": int(offered.get("owned", 0)),
		"equipped_count": int(offered.get("equipped_count", 0)),
		"sellable_count": int(offered.get("sellable_count", 0)),
	}


static func _liquidation_row(item: LtItemDef, offered: Dictionary) -> Dictionary:
	var row: Dictionary = _market_row(item, offered)
	row["crime_id"] = String(offered.get("crime_id", ""))
	row["wanted_delta"] = int(offered.get("wanted_delta", 0))
	row["law_heat_delta"] = int(offered.get("law_heat_delta", 0))
	row["consequence_available"] = bool(offered.get("consequence_available", false))
	return row


## R10-11's one dead-end projection, shared by the world footer and menu
## variants. It composes existing rules only: no action, no paid rally, and no
## held consumable whose real catalogue effect heals HP. Keeping the query here
## prevents two screens from silently acquiring different definitions of a
## journey that can no longer advance.
static func _journey_dead_end(state: Dictionary, item_defs: Dictionary,
		crime_defs: Dictionary = {}) -> bool:
	if SkeletonGameState.is_run_terminal(state):
		return true
	if state.is_empty() or SkeletonGameState.can_act(state) or SkeletonGameState.can_rally(state):
		return false
	for entry in _consume_choices(state, item_defs):
		if int((entry as Dictionary).get("heal", 0)) > 0:
			return false
	var market: Dictionary = _market_projection(state, item_defs, crime_defs)
	for key in ["buy_rows", "sell_rows", "liquidation_rows"]:
		for row in (market.get(key, []) as Array):
			if bool((row as Dictionary).get("allowed", false)):
				return false
	return true


# ---------- P2：回顾式战绩（**纯信息，零经济**——只读既有 state 与既有内容，不新增动作/信号/WorldDelta）----------
#
# ## 为什么这条路走得通，而 R2 那条走不通
#
# R2 卡住的是**预测**：「我要去的那一格，敌人打什么属性」要 `loadout_id → LoadoutDef → skill.element`，
# 而 `LoadoutDef` 不在 `check_lab_boundary` 白名单上（放开它要改 `tools/`，第八轮判据 ④ 明令禁止）。
# **本段一次都不需要那一跳**：它不问「那边会打什么」，只答「**你打倒过谁、几次**」——
# 而后者的数据早就躺在 `GameState.record.defeated` 里，是 `BattleSim.resolve` 真跑完之后
# 由 `_outcome_deltas` ③ 从 `outcome.casualties.enemy` 落进去的。
#
# **「测量而非建模」在这里是可机械检验的，不是一句口号**：本段自己**一个战斗量都不产**——
# 它只做两件事：① 沿 `tile.encounter_tables → WorldEncounterTrigger → EncounterSetup` 把
# 「这条路上会撞见谁」查出来（全在白名单上，R2 §2.2 已逐条核过这条链是通的）；
# ② 拿那几个 `character_id` 去 `record.defeated` 里**查表求和**。
# 没有任何一步是「算出来的」：胜率没算、难度没估、期望失血没折。
# 故它不可能像 R2 §七-1 担心的那样滑向「在场景树里重算战斗」——**它连一个 stat 都没读**。
#
# ## 它够不着的那一半（写在这里，免得下一棒重走）
#
#   · **「你在这一格输过几次」说不出来。** `record` 的败绩只有 `losses`/`loss_streak` 两个**整局**计数，
#     不按对手、也不按格子记账。要它就要新增一条 WorldDelta 通道（`record.faced[cid]` 之类），
#     而那越过了本棒「零经济、不新增 WorldDelta」的硬线。**报告而不是编。**
#   · **`defeated` 的键是「人」不是「格」。** 同一个 `character_id` 可以在两格出现
#     （`npc.qinghe.bailian_thug_b` 同时在竹林道埋伏与黑风寨巡逻队里），故本段的读数精确的说法是
#     **「这一格会撞见的人里，你放倒过的总人次」**，不是「你在这一格放倒过几人次」——
#     两者在共用敌人时不等。**屏上那句话因此说的是人不是地方**（`tally_wins` 的措辞跟着这条走）。
#   · **常驻强敌（`BOSS_ENC`）刻意不计入。** 它不在任何 `tile.encounter_tables` 里
#     （见 `SkeletonGameState.BOSS_TILE` 那段：boss 走的是「站在破庙按按钮」的确定性入口，
#     不是赶路时撞上的随机遭遇），而本格是挂在**匪患披露**旁边的 —— 那一格说的正是「路上会不会撞上」。
#     把一个撞不上的人算进去，这两格就不再说同一件事了。boss 自己有 `%BossLabel` 那一区。


## 世界屏邻接按钮那一格战绩要的 `{tile_id: 放倒过的人次}`。
##
## **只收「真有敌方名册」的 tile**（`encounter_tables` 空 / 触发器未装配 → 键不存在，而不是值为 0）：
## 「这条路上没人会拦你」（清河镇）与「有人拦你、但你一个都没放倒过」是两件事，
## 用同一个 `0` 表达就把前者说成了后者。屏据「键在不在」决定那一格印不印，故这条区分是 load-bearing 的。
##
## **同一格内跨遭遇去重**（`enemy_roster` 只去重单份模板内的）：破庙挂着两张表、废弃镖局挂着四张，
## 而 `escort_chain_grab` 与 `escort_loot_split` 共用 `npc.qinghe.escort_looter_b` ——
## 不去重就把同一个人的战绩在同一颗按钮上算两遍。**这不是防御性写法，是今天的内容里真的会发生的事。**
##
## **遍历序按 tile id 字典序**（确定性；返回的是 dict，屏按 tile 查，序只影响可复现性不影响读数）。
static func _tile_tally(state: Dictionary) -> Dictionary:
	var out: Dictionary = {}
	var world: Variant = state.get("world", {})
	if not (world is Dictionary):
		return out
	var tiles: Variant = (world as Dictionary).get("tiles", {})
	if not (tiles is Dictionary):
		return out
	var ids: Array = (tiles as Dictionary).keys()
	ids.sort()
	for tid in ids:
		var tile: Variant = (tiles as Dictionary)[tid]
		if not (tile is Dictionary):
			continue
		var encs: Variant = (tile as Dictionary).get("encounter_tables", [])
		if not (encs is Array):
			continue
		var seen: Dictionary = {}
		var knockdowns: int = 0
		for enc_id in (encs as Array):
			for cid in SkeletonWorldEncounter.enemy_roster(String(enc_id)):
				var c: String = String(cid)
				if seen.has(c):
					continue
				seen[c] = true
				knockdowns += SkeletonGameState.times_defeated(state, c)
		if seen.is_empty():
			continue
		out[String(tid)] = knockdowns
	return out


# ---------- W3：内力供给（**纯信息，零经济**——只读既有内容，不新增动作/信号/WorldDelta）----------
#
# ## 病灶：全屏没有一个字说得出「这一格打起来是什么样」，而内容里已经有一格不一样了
#
# U-3（2026-08-01）把 `encounter.qinghe.escort_ironclad` 的三个 `qi_regen` 全改成 0，实测把控制流在
# 那一格的优势从 +67.92 / +64.19 压到 +25.26 / +25.91（n=400×两窗口，配对，四个跨格 CI 全不含 0），
# 而对速杀 build 的失血几乎没动（80.47 → 80.24）。**同一格内容，对两套 build 的含义方向不同。**
# 但那件事在屏上**一个字都没有** —— 玩家只能在按下按钮、打完一场之后，从战报里那行「内力不足」
# 反推出来。第八轮外部评审的判据 ③ 要的正是这一半：「世界屏给出足以区分这两种处境的信息，
# 玩家能在交战前作出选择；**报告和测试不计作第三份玩家产出**」。
#
# ## 它印的是**供给**，而**需求那一半屏说不出来** —— 这条边界印在这里，也印在门里
#
#   · **供给**（本段）：`EncounterSetup.units[].qi_regen` = 「这一场谁每回合回几点内力」。
#     静态内容标量，`EncounterSetup` 在白名单里 → **够得着**。
#   · **需求**（够不着）：「我这套 build 每回合烧几点内力」要 `loadout_id → LoadoutDef → SkillDef.qi_cost`，
#     而 `LoadoutDef` **不在** `check_lab_boundary` 的 skeleton→combat 白名单里（放开要改 `tools/`，
#     第八轮判据 ④ 明令禁止，裁决未回）。**这与 R2 卡住的是同一堵墙、同一块砖。**
#   → 故屏上那一格**只报数、不下判断**：它不说「这一格对控制流不利」（那要两边都知道才说得出来），
#     只说「这一场两边每回合各回多少」。**玩家自己那一半的知识来自他打过的仗**——
#     战报里那行「内力不足」（`SkeletonBattleLog.REASON_TEXT["insufficient_qi"]`，`ActionExecutor`
#     真的挡下来才会印）是这条闭环的另一端，而它早就在那儿了。
#
# ## 「测量而非建模」在这里同样是可机械检验的
#
# 本段**一个战斗量都不产**：不算胜率、不估难度、不折期望失血、不读 `stats`、不读 `loadout_id`。
# 它只做两件事：① 沿 `tile.encounter_tables → WorldEncounterTrigger → EncounterSetup` 把这一格会撞见
# 的几场仗查出来（全在白名单上，R2 §2.2 / P2 已各核过一遍）；② 把那些单位的 `qi_regen` **取上下界**。
# 取上下界是算术，故它在这里而不在屏上（屏一次算术都不做，同 `_tile_tally` 的求和与去重）。
#
# ## 够不着 / 刻意不做的那几半（写在这里，免得下一棒重走）
#
#   · **说不出「这一格有几分之几的场次会断供」的概率。** `TravelResolver` 是「先按 `bandit_activity`
#     掷一次打不打得起来，再从 `encounter_tables` **等权**抽一场」——等权这条规则的权威在
#     `travel_resolver.gd`，屏这一侧复述它就是把一条结算规则抄进 UI（同 `_travel_text` 拒绝复述
#     `+=` 的那条纪律）。**故本段报的是上下界，不是分布。** 玩家看到 `你+0~6` 知道
#     「这条路上有一场是 0」，看不到「四场里的一场」——那半句今天没有一个零副作用的入口可问。
#   · **常驻强敌（`BOSS_ENC`）不计入**，理由与 `_tile_tally` 那条逐字相同：它不在任何
#     `tile.encounter_tables` 里（走的是「站在破庙按按钮」的确定性入口），而本格说的是「赶路会撞上什么」。
#   · **`qi_regen` 与玩家的装备/build 无关，故这一行不随行装区的按钮改口。**
#     `SkeletonWorldEncounter.assemble` 只覆盖玩家单位的 `character.stats` 与 `loadout_id`，
#     `qi_regen` 是**单位级**字段、原样留模板值；`LtBuildAssembler.augment` 也只动 `character`。
#     这不是缺陷而是这一行的量纲：它说的是**那一格**，不是**你**（「你」那一半是 R2 的「身上」）。


## 世界屏邻接按钮那一格内力供给要的 `{tile_id: {"player": [min, max], "enemy": [min, max]}}`。
##
## **只收「真有装配好的遭遇」的 tile**（`encounter_tables` 空 / 触发器全未装配 → 键不存在，
## 而不是值为 `[0,0]`）：这条区分与 `_tile_tally` 那条**是同一条**——「这条路上没人会拦你」
## （清河镇）与「有人拦你、而且他们内力不回」用同一个 0 表达，就把前者说成了后者。
## 屏据「键在不在」决定那一格印不印。
##
## **两侧各自取全格的上下界**（不是逐场报）：一颗按钮上摆四场仗的四组数是排版做不到的事
## （行宽 628px 已经装着地名/脚程/可见度/匪患/战绩五格），而玩家在按下之前也**选不了**是哪一场
## （`TravelResolver` 等权抽）。**上下界是「他真可能撞上的那个区间」的最紧描述**：
## 下界 0 就是「这条路上有一场你（或他）整场回不了气」。
##
## **min/max 跨遭遇也跨单位**：`temple_thunder_guard` 的两个敌人是 6 与 2，破庙另一场是 5 ——
## 敌方那一格因此是 `2~6`。**不按单位聚合再跨场取界**（那要先决定「一场敌方算几」，而那是个建模决定）。
##
## **遍历序按 tile id 字典序**（确定性；返回的是 dict，屏按 tile 查，序只影响可复现性不影响读数），
## 同 `_tile_tally`。
static func _tile_qi_supply(state: Dictionary) -> Dictionary:
	var out: Dictionary = {}
	var world: Variant = state.get("world", {})
	if not (world is Dictionary):
		return out
	var tiles: Variant = (world as Dictionary).get("tiles", {})
	if not (tiles is Dictionary):
		return out
	var ids: Array = (tiles as Dictionary).keys()
	ids.sort()
	for tid in ids:
		var tile: Variant = (tiles as Dictionary)[tid]
		if not (tile is Dictionary):
			continue
		var encs: Variant = (tile as Dictionary).get("encounter_tables", [])
		if not (encs is Array):
			continue
		var player: PackedInt32Array = []
		var enemy: PackedInt32Array = []
		for enc_id in (encs as Array):
			var regen: Dictionary = SkeletonWorldEncounter.unit_qi_regen(String(enc_id))
			player.append_array(regen["player"] as PackedInt32Array)
			enemy.append_array(regen["enemy"] as PackedInt32Array)
		# **两侧都要有人才印**：一份只有单侧单位的模板过不了 `EncounterSetup` 的校验，故这在今天
		# 等价于「这一格至少有一场装配好的遭遇」；写成两侧各判一次，是为了让「哪天真出现单侧模板」
		# 退化成「整格不印」而不是「印半句」（同 `_tile_tally` 空名册整格不印的处理）。
		if player.is_empty() or enemy.is_empty():
			continue
		out[String(tid)] = {"player": _span(player), "enemy": _span(enemy)}
	return out


## 一串整数 → `[min, max]`（**这一格的算术只有这一处，故它在 Main 不在屏上**）。
## 入参非空由调用方保证（空表在上面已经整格跳过了）。
static func _span(values: PackedInt32Array) -> Array:
	var lo: int = values[0]
	var hi: int = values[0]
	for v in values:
		lo = mini(lo, v)
		hi = maxi(hi, v)
	return [lo, hi]


# ---------- R2：元素敞口（**纯信息，零经济**——只读既有 state 与两份内容目录，不新增动作/信号/WorldDelta）----------
#
# ## 这一段只做了一半的事，而另一半**做不到**——先把边界写在这里，免得下一棒重走一遍
#
# 玩家在竹林道那个岔路口要回答的是「今天去哪一格、穿哪件甲」。那句话要两个事实：
#   ① **我身上这几条词条，对哪个属性是加成、对哪个属性是罩门** —— `StatusDef.resists`，
#      **够得着**（`StatusDef` 在白名单、`data/statuses/` 是 combat CONTRACT 记载的公共面）。本段做的就是它。
#   ② **我要去的那一格，敌人打什么属性** —— `SkillDef.element`，**够不着**。
#      不是因为它是结算（它是彻头彻尾的静态内容），而是**那条链在中间断了一节**：
#      `tile.encounter_tables → WorldEncounterTrigger → EncounterSetup` 全在白名单里，
#      但 `EncounterSetup` 的敌方单位只带一个 `loadout_id` **字符串**（`UNIT_KEYS` 无 skills 字段），
#      而 `loadout_id → slots[].skill_id` 的那一步要 **`LoadoutDef`**——它**不在** `check_lab_boundary`
#      的 skeleton→combat 白名单里，本 lab CLAUDE.md 也明写「不准敲」。
#      `BattleAssembler.load_libs()` 虽然返回 `loadouts`，但本 lab 消费 libs 的既定口径是
#      **只碰白名单里那三份**（`battle_log.gd` 的原话：「libs 只用来查 display_name（skills/statuses/
#      mindlaws）」）——绕过类名去啃 `libs["loadouts"]` 正是那道门自己在文件头点名的「别名/鸭子类型」盲区，
#      **能过门不等于没越界**。
# **故本段不印任何关于「哪一格有雷」的话。** 缺的那个公共入口写在 STATUS 建议里（一个纯静态、
# 无 RNG 的 `BattleAssembler.encounter_elements(setup, libs) -> PackedStringArray` 即可，真相源仍只有一份）。
#
# **为什么仍然值得先把 ① 摆出来**：`resists` 这个乘区在玩家防御侧至今**零展示** ——
# 「金刚不坏（**罩门畏雷**）」这句话写在词条名里两个月，而那个 −100% 从来没有一个数出现在任何一屏上。
# 把它变成一个可核的数，是 ② 落地那天唯一要接的另一端；在那之前它至少让玩家知道**自己带着一个洞出门**。


## 世界屏「身上」那一行要的 `[{element, bp, percent, perk_id, perk_name, ward}]`。
##
## **数据流全部借既有的**：`_projected_character`（= 真进战斗时 `assemble → augment` 用的同一个投影）
## 给出「玩家此刻身上有哪几条词条」，`status_resists` 给出「那条词条对哪个属性是几」，
## `status_names` 给出中文名。**本函数一次算术都不做**（百分比换算在 `SkeletonGameState.resist_percent`，
## 与 `bandit_percent` 同一分工），也不判「这个系数好不好」——`ward` 只是符号，不是评价。
##
## **顺序 = 词条的装备遍历序（`EQUIP_SLOTS`）× 属性键字典序**，两层都确定性 → 可整串断言。
## **零抗性不入表**（`resists` 里出现 `{thunder: 0}` 这种写法时）：0 的语义是「这条词条对它什么也不做」，
## 印出来是噪音；而 `load_status_resists` 已经把整体为空的 status 剔掉了，这里补的是逐键那一层。
static func _exposure_rows(state: Dictionary, item_defs: Dictionary,
		status_names: Dictionary, status_resists: Dictionary) -> Array:
	if status_resists.is_empty():
		return []
	var projection: Variant = _projected_character(state, item_defs)
	if projection == null:
		return []
	return _resist_rows(_status_ids(projection as Dictionary), status_names, status_resists)


## **若干条词条 → 「它们对各属性是几」的展示行**（`[{element, bp, percent, perk_id, perk_name, ward}]`）。
##
## **这是 R2 那条读法的唯一落点，Q-4 复用它而不是另抄一份**（棒书硬性要求「真相源只有一份」）：
## 「身上」（玩家此刻穿着的）与「强敌身上」（boss 单位模板里挂着的）问的是**同一个问题** ——
## 「这个单位对这个属性是加成还是罩门、几个百分点」。两条线唯一的差别是**谁提供那份 status id 列表**
## （前者 `_projected_character` 的装备投影，后者 `SkeletonWorldEncounter.enemy_status_ids` 的内容模板），
## 换算与排序完全同一段代码 —— 于是「玩家那一行印 −100% 而强敌那一行印 +100%」这种分叉在结构上不可能发生。
##
## **顺序 = 入参 status 序 × 属性键字典序**，两层都确定性 → 可整串断言。
## **零抗性不入表**（`{thunder: 0}` 这种写法）：0 的语义是「这条词条对它什么也不做」，印出来是噪音。
## **本函数一次算术都不做**（百分比换算在 `SkeletonGameState.resist_percent`，同 `bandit_percent` 的分工），
## 也不判「这个系数好不好」——`ward` 只是**符号**，不是评价。
static func _resist_rows(status_ids: Variant, status_names: Dictionary,
		status_resists: Dictionary) -> Array:
	var out: Array = []
	for sid in (status_ids as Array if status_ids is Array else Array(status_ids as PackedStringArray)):
		var resists: Variant = status_resists.get(String(sid), null)
		if not (resists is Dictionary):
			continue
		var elements: Array = (resists as Dictionary).keys()
		elements.sort()
		for e in elements:
			var bp: int = int((resists as Dictionary)[e])
			if bp == 0:
				continue
			out.append({
				"element": String(e), "bp": bp,
				"percent": SkeletonGameState.resist_percent(bp),
				"perk_id": String(sid), "perk_name": _perk_name(status_names, String(sid)),
				"ward": bp > 0,
			})
	return out


# ---------- Q-4：强敌身上那几条词条（**纯信息，零经济**——只读既有内容目录，不新增动作/信号/WorldDelta）----------
#
# ## Q-3 §五说这是「最便宜的一棒」，本段是它的兑现 —— 而它便宜正是因为**每一节都已经在那儿了**
#
# `BOSS_ENC` →（`WorldEncounterTrigger`，白名单）→ `encounter.*` 模板 →（`EncounterSetup`，白名单）→
# 敌方单位的 `character.statuses[].status_id` →（`SkeletonGameState.load_status_resists`，R2 建的）→
# `{element: signed_bp}` →（`SkeletonGameState.resist_percent`，R2 建的）→ 带符号百分数。
# **本棒新增的只有链首那一跳**（`SkeletonWorldEncounter.enemy_status_ids`）**与一个 `world_context` 键**；
# 换算、排序、渲染全部复用 R2 那一份（`_resist_rows` / `world_screen._resist_parts`）。
#
# ## 它与 R2 卡住的那一半是**两条不同的链**（Q-3 §5.1 那条量纲纪律，本段照抄它的分开写法）
#
#   · **「他**怕**什么」= 本段**：只要 `EncounterSetup` + `StatusDef`，两个类都在白名单里 → **走得通**。
#   · **「他**打**什么」= R2 那一半**：要 `loadout_id → LoadoutDef → SkillDef.element`，
#     `LoadoutDef` 不在白名单，放开要改 `tools/`，第八轮判据 ④ 明令禁止，**裁决未回**。
#     **本棒没有自行绕过，也没有假装它是同一件事。**
#
# ## 屏因此**不知道**、也一个字都不许说的那件事（诚实边界，它印在屏上而不是只写在这里）
#
# 「金刚尊者畏雷 −100%」是一条**可查的静态内容事实**；「所以你能赢他」是一次**建模** ——
# 它要的至少有：你这套 build 打不打得出雷（`LoadoutDef`，够不着）、那个乘区换算成多少伤害
# （`DamagePipeline.fold_factor_bp` + `MIN_DAMAGE`，在禁入名单上）、以及这一场的回合走向。
# 三者都不在展示链上。**故 `UI["boss_exposure_blind"]` 那半句与那个数同生共死**，
# 有一道门钉着「这一行只要出现，那半句必须跟着出现」——
# 否则屏就在暗示「换套 build 就能赢」，而屏并不知道那件事。


## 世界屏「强敌身上」那一行要的 `[{element, bp, percent, perk_id, perk_name, ward}]`（形状同 `exposure`）。
##
## **两道闸都不是可选的**：① 没有进行中的游戏（`_boss_offer` 空）→ 空表，与「强敌」区整区隐藏同进同出；
## ② `status_resists` 空（目录加载失败）→ `_resist_rows` 自然返空 —— **不编数、不留半句话**
## （同 `_preview_of` 的空 dict 档、`_exposure_rows` 的降级）。
##
## **「站没站在那一格」这道闸不在这里，在屏上**（`_boss.here`）：本函数产的是**内容事实**，
## 它与玩家站在哪无关；而「站在他面前才看得清他身上挂着什么」是一条**展示**决定，
## 归屏（理由写在 `world_screen._refresh_boss_exposure`）。两者分开，使这份下推数据可以被
## 一道「11 个遭遇逐个对真 JSON」的差值门整串验，而不必先把玩家挪到某一格。
static func _boss_exposure_rows(state: Dictionary, status_names: Dictionary,
		status_resists: Dictionary) -> Array:
	var offer: Dictionary = _boss_offer(state)
	if offer.is_empty():
		return []
	return _encounter_resist_rows(String(offer.get("enc_id", "")), status_names, status_resists)


## 一份 `enc.*` 的**敌方**单位身上那几条词条 → 展示行（`_resist_rows` 的遭遇适配器）。
##
## **它刻意收 `enc_id` 而不是「boss」**：这条查询对**任何**世界遭遇都成立，而「今天只有 boss 那一区
## 用得上它」是一个 UI 决定、不是这条内容事实的边界。写成通用的另有一个可机械检验的好处 ——
## 差值门可以拿**全部 13 个装配好的 `enc.*`** 去驱动它
## （`test_world_screen.test_q4_every_encounter_reports_exactly_the_perks_its_own_template_carries`，
## 实测 1 个敌方带抗性词条 / 12 个不带，两个方向都有样本）。
##
## ⚠️ **但这道门挡不住的那一种，要照实写在这里**（变异钉 M2 实测）：一张**逐场照抄今天内容**的写死表
## （只对 boss 那一场返回今天正确的那一条、其余返空）在这道门上**全绿** —— 全仓只有一个 boss，
## 它验的是「今天对不对」，验不到「有没有在查」。**真正堵住那个洞的是另一条门**
## （`test_q4_the_numbers_follow_the_catalog_they_were_looked_up_from`：**换一份词条目录喂进去**，
## 屏上那个名字/属性/正负/百分数必须整句跟着换）。M2 与 M10 两颗钉都只被它抓到。
## **两条门缺一不可，别把其中任何一条读成「已经够了」。**
static func _encounter_resist_rows(enc_id: String, status_names: Dictionary,
		status_resists: Dictionary) -> Array:
	if enc_id.is_empty() or status_resists.is_empty():
		return []
	return _resist_rows(SkeletonWorldEncounter.enemy_status_ids(enc_id), status_names, status_resists)


## **「持有」= 计数 ≥ 1，不是 `owned.has(id)`**（D-4a 定案的语义纪律，D-4b 在 skeleton 侧落地）。
##
## `LtLootLedger.consume` 用掉最后一个时**只能把计数留成 0**（Reducer 没有删键 op，同 unequip 用空串腾空
## 槽的既定纪律），于是 `owned` 里会长期躺着**计数为 0 的墓碑键**。墓碑不是持有：拿 `has(id)` 判会让
## 「用光的药」继续出现在「可配上 / 可参悟 / 可服用」的候选表里 —— 那是个**按下去就被 ledger fail-loud
## 的假按钮**（loot_lab 的 equip/learn/consume 三处 owned 校验已按同一判据收紧）。
## 三处候选表（`_equip_choices` / `_learn_choices` / `_consume_choices`）共用本函数，不各写一遍。
## （世界屏那行「行囊 N 件」是**求和**，0 计数贡献 0，不受此影响、也不会显示「持有 0 件某物」。）
static func _holds(owned: Dictionary, item_id: String) -> bool:
	return int(owned.get(item_id, 0)) >= 1


## crime_defs → 世界屏「作恶」按钮要的 `[{id, display_name}]`（按 crime_id 字典序，确定性，同 tile 装配惯例）。
## display_name 空时退回 id（防空白按钮，同 SkeletonBattleLog._label 的裸 ID 兜底哲学；实际 data 均有 display_name）。
static func _crime_choices(crime_defs: Dictionary) -> Array:
	var out: Array = []
	var ids: Array = crime_defs.keys()
	ids.sort()
	for id in ids:
		var d: ClCrimeDef = crime_defs[id]
		out.append({"id": id, "display_name": d.display_name if not d.display_name.is_empty() else d.id})
	return out


## 行囊里可装备的物品 → 世界屏「配上」按钮要的 `[{id, display_name, slot}]`。判据 = 目录里查得到 def
## **且** `item_type ∈ LtItemDef.EQUIPPABLE_TYPES`（consumable/manual 装不了，列出来就是假按钮）。
## **已装在身上的仍列出**：再配上一次是 ledger 的幂等退化（返 `[]`），不必在 UI 侧另造一份「什么算已装」
## 的规则；而「同槽换一件」正是要靠这份列表点得到。
## 查不到 def 的 item 跳过（内容缺失/加载失败 → 本来也装不上，见 `_on_equip_requested` 的 fail-loud）。
## **D-4b 起还要跳过计数为 0 的墓碑键**（见 `_holds`）：用光/卖光的东西不该继续列在「可配上」里。
## **`stat_preview`（Z4）= 「按下这颗按钮会把我的数字变成什么」**，形状见 `_preview_of`。
## 它对每一件候选**分别**算（同槽换一件的净差与空槽新配上的净差是两个不同的数），故必须逐项算、
## 不能整区算一次。基线（不动任何装备时的投影）只算一次，见 `base`。
##
## ## 顺序（**V2 改：从「纯 item id 字典序」改成「按槽分组、组内仍 item id 字典序」**）
##
## **病灶（Z4 §六.3 的原话）**：满目录那一屏是 25 个按钮、每个后面挂 3~4 个数，玩家要横扫 434px
## 再纵比 25 行 —— 「不替他决定」在这里正在滑向「不帮他」。而**玩家在那一刻问的问题从来是按槽的**
## （「我主手该拿哪把」），此前 6 件主手候选被 17 件穿不到同一个位置的东西打散在 23 行里。
## 本棒实测：单槽最多 6 件 → 分组把一次决定要扫的行数从 **23 行降到 ≤6 行**，而**一个字都没多印**。
##
## **为什么这不违反「屏不许替玩家排序/推荐」（X3 立的原则、Z4 变异钉 ② 守着的那条）**：
##   ① 槽是**结构事实**，不是价值判断 —— 它已经印在每一颗按钮上了（`配上 老铁剑（主手）`），
##      分组只是让那个已经写着的事实决定相邻关系，没有引入任何新信息，更没有引入「哪件更好」；
##   ② **组内仍是纯 item id 字典序**，也就是说**任何一组里都没有排序含义**（一道单测钉住这一条，
##      防将来有人借「分组」之名往里塞「攻 + 2×防 降序」那种排法）；
##   ③ 槽的**顺序与集合权威都在 loot_lab**（`LtInventory.EQUIP_SLOTS`），skeleton 不另抄一份闭集，
##      也就无从在这里悄悄挑一个「推荐先看哪个槽」的顺序。
## 而**「不排序」本来也不是现状**：改之前那一层就是排过的（item id 字典序）—— 只不过排的依据是
## 一个对玩家零意义的字母顺序。本棒换掉的是**排序的依据**，不是「排」这件事本身。
##
## **实现刻意是「槽外层 × id 内层」的两重循环、不是 `sort_custom`**：五个槽的**顺序**因此结构性地
## 来自 `EQUIP_SLOTS`（无从在比较函数里夹带私货），且末尾那一遍兜底保证**没有任何一件东西会因为
## 槽名不在闭集里而从列表上静默消失** —— 装备候选凭空少一件是看不见的 bug，宁可让它落在最后一组。
static func _equip_choices(state: Dictionary, item_defs: Dictionary, status_names: Dictionary) -> Array:
	if _rich_build_enabled(state):
		return [] # Exact instances are selected in the source-backed workspace.
	var out: Array = []
	var owned: Dictionary = _inventory_counts(state)
	var base: Variant = _projected_character(state, item_defs)
	var ids: Array = owned.keys()
	ids.sort()
	var picked: Dictionary = {}
	for slot in LtInventory.EQUIP_SLOTS:
		for id in ids:
			var item: Variant = _equippable_in_slot(item_defs, owned, String(id), String(slot))
			if item == null:
				continue
			picked[String(id)] = true
			out.append(_equip_choice(state, item_defs, status_names, base, item as LtItemDef))
	# 兜底：`equip_slot` 不在 `EQUIP_SLOTS` 闭集里的可装备物品（今天 `LtItemDef.from_dict` 的跨字段校验
	# 挡得住，故这一段实测恒为空；留着是因为「候选表悄悄少一件」这种缺陷在屏上看不出来）。
	for id in ids:
		if picked.has(String(id)):
			continue
		var item: Variant = _equippable_in_slot(item_defs, owned, String(id), "")
		if item == null:
			continue
		out.append(_equip_choice(state, item_defs, status_names, base, item as LtItemDef))
	return out


## 一件候选 → `_equip_choices` 表里的那一条（拆出来只为让上面那两重循环读得清，无独立语义）。
static func _equip_choice(state: Dictionary, item_defs: Dictionary, status_names: Dictionary,
		base: Variant, item: LtItemDef) -> Dictionary:
	return {
		"id": item.id, "display_name": _item_name(item_defs, item.id), "slot": item.equip_slot,
		# **意图经真 ledger 表达**（`LtLootLedger.equip`），不在这里手写「把 equipped[slot] 改成它」：
		# 「配上一件」到底动了 inventory 的哪几位是 loot_lab 的规则（今天是覆写单槽，明天可能不是）。
		"stat_preview": _preview_of(state, item_defs, status_names, base,
			LtLootLedger.equip(state, item, item.equip_slot)),
	}


## `owned` 里这个 id 是不是「持有中、目录里查得到、可装备、且占 `slot` 这个槽」的东西 → `LtItemDef` 或 null。
## `slot` 传空串 = 「槽**不在** `EQUIP_SLOTS` 闭集里」那一档（`_equip_choices` 末尾那遍兜底用）。
static func _equippable_in_slot(item_defs: Dictionary, owned: Dictionary, item_id: String,
		slot: String) -> Variant:
	if not _holds(owned, item_id):
		return null
	var def: Variant = item_defs.get(item_id, null)
	if def == null:
		return null
	var item: LtItemDef = def
	if not LtItemDef.EQUIPPABLE_TYPES.has(item.item_type):
		return null
	if slot.is_empty():
		return null if LtInventory.EQUIP_SLOTS.has(item.equip_slot) else item
	return item if item.equip_slot == slot else null


## 五个固定槽的当前状态 → `[{slot, id, display_name}]`，**按 `LtInventory.EQUIP_SLOTS` 序**（槽集权威在
## loot_lab，Main 不另抄一份闭集）。空槽的 id/display_name 为空串（屏据此显示「空」并不出卸下按钮）。
## **`stat_preview`（Z4）= 「卸下这一件会把我的数字变成什么」**（空槽无此问题 → 空 dict = 不显示）。
static func _equipped_rows(state: Dictionary, item_defs: Dictionary, status_names: Dictionary) -> Array:
	if _rich_build_enabled(state):
		return [] # Rich slots/affixes/sets are projected together by BuildAdapter.
	var out: Array = []
	var equipped: Dictionary = _inventory(state).get("equipped", {})
	var base: Variant = _projected_character(state, item_defs)
	for slot in LtInventory.EQUIP_SLOTS:
		var item_id: String = String(equipped.get(slot, ""))
		out.append({
			"slot": slot, "id": item_id,
			"display_name": _item_name(item_defs, item_id) if not item_id.is_empty() else "",
			"stat_preview": {} if item_id.is_empty() else _preview_of(
				state, item_defs, status_names, base, LtLootLedger.unequip(state, String(slot))),
		})
	return out


# ---------- Z4：装备变更的属性预览（**纯信息，零经济**）----------
#
# **要解决的是 Z1 §五第 3 条**：世界屏此前只写「配上 老铁剑（主手）」，玩家看不见「攻 +8 / 速 −1」，
# 于是「出门前要不要装这件」不是一个**可判断**的选择。本段让屏在按下之前就说出后果。
#
# **零经济**：不新增动作/信号/`world_context` 顶层键（预览挂在既有 `equippables`/`equipped_rows`
# 两张表的条目里），遭遇率·失血·掉落·天数一个字不改；`state` 只读，`Reducer.apply` 产的是**丢掉的
# 假想副本**，绝不回写 `_state`、绝不存盘。
#
# **数字的唯一真相源不许抄第二份**（X3 的 `_heal_waste` 立的那条纪律，这里逐字适用）：
#   · 「装备把属性改成几」的权威 = `LtBuildAssembler.augment`（含它的 `STAT_FLOOR`/`STAT_CAP` 夹取与
#     多件累加后一次性夹取的顺序），**本段一次算术都不做**，只做 `augment(之后) − augment(之前)`；
#   · 「配上/卸下到底动了 inventory 的哪几位」的权威 = `LtLootLedger.equip/unequip` → `Reducer.apply`，
#     本段不手写 `equipped[slot] = id`；
#   · 属性键集与顺序的权威 = `LtItemDef.STAT_MOD_KEYS`（skeleton 不另抄闭集，中文名在
#     `SkeletonBattleLog.STAT_TEXT`，drift 门在 `test_battle_log`）。
# **推论**：屏上那个数与真进战斗时 `SkeletonWorldEncounter.assemble` 算出来的数**在构造上同源**，
# 而不是靠两处各写一遍再祈祷它们一致。`test_world_screen` 那条差值门正着钉住这件事。
#
# **为什么落在 Main 而不是屏里**：屏不认识 ledger / 不认识 Reducer / 不读物品目录（既定分工，
# 同 `waste`/`usable` 落在这里的理由）。屏只拿一份算好的 `{changes, statuses}` 拼中文。


## 一份 state 在**当下装备**下的玩家 CharacterState 投影（`augment` 的返回），或 null（不可投影）。
##
## **入参那份 character 是「载体」不是「第二份真相」**：`augment` 的形状门要 `{stats, statuses}` 两键，
## 而 `GameState.player` 只有 `{stats, loadout_id, hp_max}`、**没有 statuses**（lab CLAUDE.md 点名的坑：
## 直接把 `_state.player` 喂给 `augment` 必然 fail-loud 返 null）。这里补的是那个空数组，
# **不是**补一份属性算术 —— 属性怎么变全在 `augment` 里。真战斗时的载体是遭遇模板的玩家
## `character`（`assemble` 覆盖完 stats 之后），其 `stats` 逐位等于这里喂进去的 `player.stats`，
## 故两条路径的**差值**恒等；差值门用真装配路径（`menu_battle_setup`）反过来验这句话。
##
## **三条前置自己先判，不让 `augment` 去 push_error**：预览是每次重绘世界屏都要跑几十次的**展示**路径，
## 让它踩 fail-loud 会把日志刷成一片红、并在 GUT 里把无关测试打红。判据全部借 loot_lab 自己的
## （`LtInventory.is_valid` / 目录里查不查得到），不新写一套「什么算合法」。
static func _projected_character(state: Dictionary, item_defs: Dictionary) -> Variant:
	var player: Variant = state.get("player", null)
	if not (player is Dictionary) or typeof((player as Dictionary).get("stats")) != TYPE_DICTIONARY:
		return null
	var inv: Dictionary = _inventory(state)
	if not LtInventory.is_valid(inv):
		return null
	var equipped: Dictionary = inv.get("equipped", {})
	for slot in LtInventory.EQUIP_SLOTS:
		var worn: String = String(equipped.get(slot, ""))
		if not worn.is_empty() and not (item_defs.get(worn, null) is LtItemDef):
			return null
	return LtBuildAssembler.augment(
		{"stats": ((player as Dictionary)["stats"] as Dictionary).duplicate(), "statuses": []},
		inv, item_defs)


## 一批 inventory delta（`LtLootLedger.equip`/`unequip` 的三值返回）→ 它会造成的属性与词条变化：
## `{changes: [{stat, from, to}...], perks_gained: [{id, display_name}...], perks_lost: [同]}`，
## 或 **`{}` = 算不出来**（屏据此退回原按钮文案）。
##
## **`[]`（幂等退化：同槽已装同一件）不是「算不出来」**：它是一个真实且重要的回答——「按下去什么都不会变」。
## 故这一支照常走完投影，得到空 `changes` → 屏显示「属性不变」。**把它并进 `{}` 会让那颗按钮沉默，
## 而沉默会被读成「屏还没算」。**
##
## `base` = 调用方已算好的「不动任何装备时的投影」（整区共用一次，不必每件重算）。
static func _preview_of(state: Dictionary, item_defs: Dictionary, status_names: Dictionary,
		base: Variant, deltas: Variant) -> Dictionary:
	if base == null or deltas == null:
		return {}
	var after_state: Dictionary = state
	if not (deltas as Array).is_empty():
		# **假想副本，用完即弃**：`Reducer.apply` 不 mutate 入参（core 纪律），本函数也绝不把 next 交出去。
		var next: Variant = Reducer.apply(state, deltas as Array)
		if next == null:
			return {}
		after_state = next
	var after: Variant = _projected_character(after_state, item_defs)
	if after == null:
		return {}
	return _projection_diff(base as Dictionary, after as Dictionary, status_names)


## 两份 `augment` 投影的差 → `{changes, perks_gained, perks_lost}`。**只做减法与比较，没有任何规则**。
## 属性顺序 = `LtItemDef.STAT_MOD_KEYS`（确定性 + 权威不在 skeleton）。
##
## ## 词条那两截（V2；Z4 只报得出条数 `statuses: N`，那个键在本棒被换掉了）
##
## **为什么值得把名字补上**：W2 拿 400 seed × 两窗口逐件对拍量出来，词条通道的中位值是 **−13.25pp**
## 力竭率，而屏上写着的 `attack` 那一维只有 **−0.75pp（+8）/ −3.25pp（+16）** —— 词条大一个量级，
## 而 Z4 的按钮对它只说得出「另附词条 1」。**一个条数不是一句话**：玩家读不出「破釜」与「避雷罡气」
## 在这一格差多少（后者 400/400 场终局 hp 逐位相同 = 在竹林道恒为 0）。
##
## **两个方向都报**（`perks_lost` 是本棒新加的一半）：Z4 的 `statuses` 是 `after − before` 再 `maxi(…, 0)`
## —— 也就是说**卸下一件带词条的装备时它恒为 0，屏一个字都不说**。「卸下 玄铁令 · 防 12→10」看着
## 只亏 2 点防，实际同时丢掉 `status.poyao`（W2 实测那条词条值 −9.75pp / −13.75pp）。
## 那正是 Z4 变异钉 ③「只报喜不报忧」要杀的形状，只不过发生在词条这条通道上。
##
## **比的是 `status_id` 的集合，不是条数、也不是层数**（这一格想清楚过两遍，判断记在这里）：
##   · **不比条数**：条数在「同槽换一件、两件都带词条」时恒为 0，而玩家实际是换了一条词条；
##   · **不比层数**：`augment._merge_status` 对同 id 是「stacks 相加」，于是**两个不同槽授予同一条
##     词条**时（如 `poyao_zhandao` 主手 + `xuantie_ling` 随身，都给 `status.poyao`）id 集合不变、
##     层数 1→2。本棒**刻意对这一格保持沉默**，因为「多一层到底有没有用」取决于 `StatusDef.max_stacks`
##     与 battle_sim 的运行时夹取 —— 那是**战斗规则**，在场景树侧判它就是现场模拟（ADR-0005 #9）。
##     屏能诚实说出口的是「你身上会有哪几条词条」，而那个答案在这一格确实没变。
##     （代价诚实记账：那一层可能被静默吃掉 = 一份看不见的浪费。W2 §4.2 理由 3 已把它记成内容侧
##     的问题；本棒把它写进 STATUS 建议，不在展示侧替 combat 猜答案。）
static func _projection_diff(before: Dictionary, after: Dictionary, status_names: Dictionary) -> Dictionary:
	var bs: Dictionary = before.get("stats", {})
	var as_after: Dictionary = after.get("stats", {})
	var changes: Array = []
	for k in LtItemDef.STAT_MOD_KEYS:
		var key: String = String(k)
		var b: int = int(bs.get(key, 0))
		var a: int = int(as_after.get(key, 0))
		if a != b:
			changes.append({"stat": key, "from": b, "to": a})
	var was: Array = _status_ids(before)
	var now: Array = _status_ids(after)
	return {
		"changes": changes,
		"perks_gained": _perk_rows(now, was, status_names),
		"perks_lost": _perk_rows(was, now, status_names),
	}


## 一份 `augment` 投影里的 status id 列表，**保持 `augment` 给的顺序**（= 装备遍历序 `EQUIP_SLOTS`，
## 确定性）。形状权威在 `LtBuildAssembler._merge_status`：元素是 `{status_id, stacks, duration, source}`。
static func _status_ids(projection: Dictionary) -> Array:
	var out: Array = []
	for entry in (projection.get("statuses", []) as Array):
		if typeof(entry) != TYPE_DICTIONARY:
			continue
		var sid: String = String((entry as Dictionary).get("status_id", ""))
		if not sid.is_empty() and not out.has(sid):
			out.append(sid)
	return out


## `mine` 里有、`theirs` 里没有的那几条 → `[{id, display_name}]`（顺序同 `mine`，确定性）。
static func _perk_rows(mine: Array, theirs: Array, status_names: Dictionary) -> Array:
	var out: Array = []
	for sid in mine:
		if theirs.has(sid):
			continue
		out.append({"id": String(sid), "display_name": _perk_name(status_names, String(sid))})
	return out


## 词条中文名（**唯一落点**）。权威 = combat 的 `StatusDef.display_name`，经
## `SkeletonGameState.load_status_names` 读进来；查不到 → **退回裸 `status.*` id**（同 `_item_name` /
## `SkeletonBattleLog._label` 的兜底哲学：漏掉一条内容要在界面上一眼可见，而不是变成一句沉默的谎）。
## **skeleton 侧没有第二份词条名表**（`SkeletonBattleLog` 的 const 里一个 `status.*` 键都没有，
## `test_battle_log` 有一道门钉住这件事）—— 抄一份就等于让内容改名之后屏上还印着旧名字。
static func _perk_name(status_names: Dictionary, status_id: String) -> String:
	var name: String = String(status_names.get(status_id, ""))
	return name if not name.is_empty() else status_id


## 候选 build 表 → 世界屏「武学」按钮要的 `[{id, display_name, current, unlocked, requirement}]`，**按
## `SkeletonGameState.BUILD_CHOICES` 序**（候选集与顺序的权威在 GameState，Main 不另抄一份）。
## display_name 从 `SkeletonBattleLog.BUILD_NAME` 查，缺失退回裸 id（同 `_item_name` 的兜底哲学——
## 漏登记中文名会在界面上一眼可见，而不是变成空白按钮；drift 门另有 test_game_state 那道）。
## `current` = 这一项是否就是玩家此刻在练的（屏据此标「（在练）」）。
##
## **`unlocked`/`requirement`（G1）= 解锁门限的展示面**：`unlocked` 权威判据在
## `SkeletonGameState.is_build_unlocked`（Main 与 `_on_build_requested` 的第二道闸共用同一个判据，
## 不各写一遍）；`requirement` = 「要参悟哪本秘籍才能练它」的**秘籍中文名**，由 `_manual_name_for_skill`
## 反查物品目录得来（名字的权威在 loot_lab 的 data，skeleton 侧不复写一份 → 内容改名不会漂移）。
## **未解锁的仍然列出**（屏把按钮 disabled）：同「强敌」按钮不藏起来的处理——玩家得先看见「有这么一套
## 武学、要去找那本秘籍」，才谈得上「为了打 boss 去刷一个地点」。
static func _build_choices(state: Dictionary, item_defs: Dictionary,
		combat_libs: Dictionary = {}) -> Array:
	if _rich_build_enabled(state):
		return []
	var out: Array = []
	var current: String = SkeletonGameState.current_loadout_id(state)
	for id in SkeletonGameState.BUILD_CHOICES:
		var lid: String = String(id)
		var unlocked: bool = SkeletonGameState.is_build_unlocked(state, lid)
		out.append({
			"id": lid,
			"display_name": String(SkeletonBattleLog.BUILD_NAME.get(lid, lid)),
			"current": lid == current,
			"unlocked": unlocked,
			"requirement": "" if unlocked else _manual_name_for_skill(
				item_defs, String(SkeletonGameState.BUILD_UNLOCK_SKILL.get(lid, ""))),
			# The projector is combat_lab's read-only presentation boundary. Main
			# composes it; WorldScreen receives only the returned data transfer object.
			"preview": null if combat_libs.is_empty() else CbtBuildPreview.project(
				lid, combat_libs),
		})
	return out


## 行囊里**还没参悟过**的秘籍 → 世界屏「参悟」按钮要的 `[{id, display_name}]`（按 item id 字典序，
## 确定性，同 `_equip_choices`）。判据 = 目录里查得到 def **且** `item_type == manual` **且**
## 它教的功法不在 `learned_skills` 里。
## **已参悟的不再列出**（区别于 `_equip_choices` 把已装备的也列出来）：再学一次是 `LtLootLedger.learn`
## 的幂等退化（返 `[]`、state 一位不变），列出来就是个按了没反应的假按钮；而「已装备的仍列出」有真实
## 用处（同槽换一件正要靠它点得到）——两处不同不是不一致，是「这个按钮按下去有没有事情发生」的同一条纪律。
## 无 `learn_skill_id` 的 manual（坏内容）也跳过：`learn` 那侧会 fail-loud，列出来同样是假按钮。
## **D-4b 起还要跳过计数为 0 的墓碑键**（见 `_holds`），理由同 `_equip_choices`。
static func _learn_choices(state: Dictionary, item_defs: Dictionary) -> Array:
	if _rich_build_enabled(state):
		return []
	var out: Array = []
	var learned: Array = SkeletonGameState.learned_skills(state)
	var owned: Dictionary = _inventory_counts(state)
	var ids: Array = owned.keys()
	ids.sort()
	for id in ids:
		if not _holds(owned, String(id)):
			continue
		var def: Variant = item_defs.get(String(id), null)
		if def == null:
			continue
		var item: LtItemDef = def
		if item.item_type != LtItemDef.MANUAL_TYPE or item.learn_skill_id.is_empty():
			continue
		if learned.has(item.learn_skill_id):
			continue
		out.append({"id": item.id, "display_name": _item_name(item_defs, item.id)})
	return out


## 行囊里**能服用的**消耗品 → 世界屏「服用」按钮要的
## `[{id, display_name, heal, satiety, usable, count, waste, satiety_waste}]`
## （按 item id 字典序，确定性，同 `_equip_choices`/`_learn_choices`）。判据 = 持有数 ≥ 1（`_holds`，
## 跳墓碑键）**且** 目录里查得到 def **且** `item_type == consumable` **且** `consume_effects` 非空。
##
## **`consume_effects` 空的消耗品（毒药粉）不列出**：`LtLootLedger.consume` 对它返回 `[]` 不产 delta
## （刻意的——产 delta 会白烧掉玩家的东西），列出来就是个按了没反应的假按钮，同「已参悟的秘籍不再列出」。
##
## **效果值/`usable` 是展示面，规则权威仍在别处**：`heal`/`satiety` 直接来自内容数据（屏不查目录）；
## `usable` 直接问 `SkeletonGameState.consume_effect_deltas`，故 mixed 药在满血但温饱未满时仍可用，只有所有
## authored 效果维都已满时才 disabled。**它是展示，不是闸**——真正的闸在 `consume_deltas`（信号绕得过
## disabled，同 `set_loadout`/`can_fight_boss` 的第二道闸纪律）。
##
## **`count`/`waste`（X3，2026-07-29）—— 让「药」这件事在屏上可数、可判断浪费**：
##   · `count` = 行囊里这件东西还有几件（`owned` 的计数，`_holds` 已保证 ≥1）。此前屏上一个字都没有，
##     玩家看不到自己的家底 —— X2 的观察面白名单把 `medicines` 记成「无 count」记的就是这件事。
##   · `waste` = **这一口喝下去会白白浪费多少气血**（见 `_heal_waste`）。X2 实测 21 次死亡里 16 次
##     只差用药纪律这一件事，而「回血 30 灌进 1 点擦伤」在屏上此前完全看不出是亏本买卖。
## **两者都在 Main 算、不在屏里算**：`waste` 要读 hp 与上限的关系，而那是持久层规则（同 `usable`
## 落在这里的理由）。**它们是信息，不是闸** —— 屏拿到 `waste > 0` 也照样把按钮画成可按的。
static func _consume_choices(state: Dictionary, item_defs: Dictionary) -> Array:
	var out: Array = []
	var owned: Dictionary = _inventory_counts(state)
	var ids: Array = owned.keys()
	ids.sort()
	for id in ids:
		var item_id: String = String(id)
		if not _holds(owned, item_id):
			continue
		var def: Variant = item_defs.get(item_id, null)
		if not def is LtItemDef:
			continue
		var item: LtItemDef = def
		if item.item_type != LtItemDef.CONSUMABLE_TYPE or item.consume_effects.is_empty():
			continue
		if not _valid_consume_item(item_id, item):
			continue
		var heal: int = int(item.consume_effects.get("hp", 0))
		var satiety_gain: int = int(item.consume_effects.get("satiety", 0))
		var hp_before := SkeletonGameState.player_hp(state)
		var hp_cap := SkeletonGameState.player_hp_max(state)
		var satiety_before := SkeletonGameState.satiety(state)
		var satiety_cap := SkeletonSurvivalTick.SATIETY_MAX
		var hp_waste := _heal_waste(state, heal)
		var satiety_waste := _satiety_waste(state, satiety_gain)
		out.append({
			"id": item.id, "display_name": _item_name(item_defs, item.id),
			"heal": heal, "satiety": satiety_gain,
			"usable": not SkeletonGameState.consume_effect_deltas(state, item.consume_effects).is_empty(),
			"count": int(owned.get(item_id, 0)),
			"waste": hp_waste,
			"satiety_waste": satiety_waste,
			"is_food": item.tags.has("food") and not item.tags.has("medicine"),
			"hp_before": hp_before,
			"hp_after": hp_before + heal - hp_waste,
			"hp_cap": hp_cap,
			"satiety_before": satiety_before,
			"satiety_after": satiety_before + satiety_gain - satiety_waste,
			"satiety_cap": satiety_cap,
		})
	return out


## 「这一口喝下去会白白浪费多少气血」= 回血量 − 真正补得上的那一截（X3）。
##
## **判据不自己写一遍 `mini(heal, 缺口)`，而是问 `SkeletonGameState.heal_deltas` 本人**：它是「服一瓶药
## 到底把 `player.stats.hp` 写成几」的唯一权威（那条上界夹取是 load-bearing 的，见 GameState 里
## 「静默失效走廊」那段注释）。在这里另抄一份夹取规则 = **第二份真相源**：上限规则一改（护体加成 /
## 上限成长 / 未来放开满血服药），按钮上的「浪费」就开始说假话，而没有任何一环会表态。
## 本仓已因「第二份真相源」翻过三次车（D3 的截图分叉 · D-5 的手搓 hp · D-16 的 harness 自实现循环）。
##
## **`[]` → 整瓶都是浪费**：`heal_deltas` 只在「一点也回不上」（满血 / 坏档夹回原值）时返空。
## 这一档按钮本来就 disabled（`usable` 为 false，走 `consume_full` 文案不显示浪费量），但读数仍要算对
## —— 将来若有人放开满血服药，这里不必跟着改，也不会跟着说谎。
static func _heal_waste(state: Dictionary, heal: int) -> int:
	if heal <= 0:
		return 0
	var deltas: Array = SkeletonGameState.heal_deltas(state, {"hp": heal})
	if deltas.is_empty():
		return heal
	var landed: int = int((deltas[0] as WorldDelta).value) - SkeletonGameState.player_hp(state)
	return maxi(heal - landed, 0)


## 温饱维的浪费读数，直接问 GameState.satiety_deltas 的夹取结果，不在展示侧抄第二份上限算术。
static func _satiety_waste(state: Dictionary, gain: int) -> int:
	if gain <= 0:
		return 0
	var deltas: Array = SkeletonGameState.satiety_deltas(state, {"satiety": gain})
	if deltas.is_empty():
		return gain
	var landed: int = int((deltas[0] as WorldDelta).value) - SkeletonGameState.satiety(state)
	return maxi(gain - landed, 0)


## 「教 `skill_id` 的那本秘籍叫什么」——扫物品目录找 `learn_skill_id == skill_id` 的 manual，取其展示名
## （多本教同一门时取 id 字典序第一本，确定性）。查不到（目录加载失败 / 内容里没有任何秘籍教它）→
## **退回裸 `skill.*` id**（同 `_item_name` 的兜底哲学：宁可难看，也不让「要去找什么」这件事看不见）。
## 内容侧「解锁某 build 的功法必须真有秘籍教」由 `test_game_state` 的内容门把关，不在运行时重复。
static func _manual_name_for_skill(item_defs: Dictionary, skill_id: String) -> String:
	if skill_id.is_empty():
		return ""
	var ids: Array = item_defs.keys()
	ids.sort()
	for id in ids:
		var item: LtItemDef = item_defs[id]
		if item.item_type == LtItemDef.MANUAL_TYPE and item.learn_skill_id == skill_id:
			return _item_name(item_defs, item.id)
	return skill_id


# ---------- Y1：秘籍出处（**纯信息，零经济**——只读既有 state 与既有内容，不新增动作/信号/WorldDelta）----------
#
# ## 病灶：屏上有「需要哪本书」，没有「那本书在哪」
#
# G1 让三套 build 各自吊在一本秘籍后面，屏上因此有三颗灰按钮写着「（需参悟 雷音拳谱）」。
# **而全游戏说得出「雷音拳谱从哪来」的只有一处** —— Q-3 那一行 `echo_manual_source`，
# 它的判据是 `reachable_here`（`world_screen.gd:427`）：**只在玩家已经站在破庙/石佛崖上时才开口**。
# 站在清河镇的新玩家离那儿最近 4 天（实测，见 `travel_days_from`）。
# 于是 charter 那句「为了打一个 boss，愿意**去刷一个地点**、找一条线索、换一套 build」
# 的第一个动词（**去哪儿刷**）在屏上一个字都没有。
#
# ## 它为什么不是「把秘籍摊开」（这是本段最该被质疑的地方，故写在最前面）
#
#   · **它一个新地名都没有引到屏上。** 清河镇第 0 天那一屏本来就印着两次「破庙」
#     （`强敌：破庙·金刚尊者 · 在 破庙`，`%BossLabel` 无条件印，实测原文）——
#     而**今天全世界的秘籍出处只有破庙与石佛崖，且从任何一个非出处格出发最近的那个恒是破庙**
#     （七格逐格实测，见本棒报告）。**本行连接的是屏上已经印着的两样东西，不是揭一张新地图。**
#   · **它不改任何掉率、不发任何东西。** 秘籍仍然只从 `loot.qinghe.temple_relic` 掉、仍然要走过去、
#     仍然要掷骰 —— G1 修 S3 那个洞（四套 build 第 0 天全免费）的支点一位不动。
#   · **它把「刷」这个字印出来了。** 那一行第三格是**真概率**（今天 30%，见下面的算法），
#     而不是「去破庙拿书」。玩家读到的是「要去那儿反复弄」，不是一趟差事。
#
# ## 三条自律（每一条对应一个具体的坏写法）
#
#   · **不说「去哪」，只说「在哪」。** 不印路线、不印该先走哪一格（那是攻略）；印的是
#     **出处的地名 + 走过去要几天 + 那儿的收获里有几成是你缺的**，三样都是内容里查得出的事实。
#   · **不说「一定」。** 概率是算出来的，且分子随玩家已学的功法缩小（学了一本 → 30% 变 18%，实测）。
#   · **屏一次算术都不做。** 取整走 `SkeletonGameState.percent_ceil`（与匪患那一格同一条规则），
#     最短天数、加权占比、还缺哪几门功法全在本段。屏只做「查中文 + 拼串」。
#
# ## 它够不着的那一半（写在这里，免得下一棒重走）
#
#   · **「那一格好不好打」说不出来**，也刻意不说：`temple_thunder_guard` 与 boss 同格，
#     而难度既不在展示链上、也是第八轮外部评审点名禁止的东西。
#   · **一格挂两张表时那句「那儿的收获里 X%」会把两张表混成一句**。今天两个出处各只挂一张表
#     （`test_world_screen` 有一条前提断言钉着这件事，红了就该把那半句拆开），故本段不为它预留形状。

## 从某一格出发到每一格的**最短天数**（`{tile_id: days}`，含起点自己 = 0；到不了的格子键不存在）。
##
## ⚠ **这是全仓第二处「一次出行要付几天」的算法，第一处是 `TravelResolver.travel` 的 `days_elapsed +=`。**
## W-1 当初刻意**没有**复制那条规则（它只把按钮的目的地与那一格自己的 `travel_cost` 摆在一起），
## 理由是 `TravelResolver` 没有一个零副作用的「问一下这条路要几天」入口。**本段是复制品，所以它欠一道门**：
## `test_world_screen.test_y1_the_days_to_the_manual_are_the_days_a_real_walk_costs` 拿本函数自己的读数
## 当路标、一步一步真调 `SkeletonGameState.move_to` 走过去，断言 `current_day` 的实际增量恰好等于这个数。
## **不是我抄的第二张表在跟第一张表对，是这条算法在跟玩家真会跑的那条路对。**
##
## 规则与 `TravelResolver` 逐字相同：**只按「进入」的那一格累加，起点不计**（`travel_resolver.gd:59`）。
static func travel_days_from(grid: WorldGrid, from_id: String) -> Dictionary:
	var out: Dictionary = {}
	if grid == null:
		return out
	var quotes_v: Variant = TravelResolver.quotes_from(grid, from_id)
	if quotes_v == null:
		return out
	for tile_id_v in (quotes_v as Dictionary).keys():
		var tile_id: String = String(tile_id_v)
		out[tile_id] = int(((quotes_v as Dictionary)[tile_id] as Dictionary)["days_elapsed"])
	return out


## 这一格**拿得到哪几张掉表**（去重，保「搜刮表在前、战利品表按遭遇序在后」的确定序）。
## **两条通道都算**（同 Q-3 §③ 的判据）：`tile.loot_tables` 是搜刮那条，
## `BATTLE_SPOILS[enc]` 是打赢那条 —— 石佛崖只有后者，破庙两条都有。
static func _tile_yield_tables(tile: WorldTileState) -> PackedStringArray:
	var out: PackedStringArray = []
	for t in tile.loot_tables:
		if not out.has(String(t)):
			out.append(String(t))
	for enc in tile.encounter_tables:
		var table: String = String(SkeletonGameState.BATTLE_SPOILS.get(String(enc), ""))
		if not table.is_empty() and not out.has(table):
			out.append(table)
	return out


## **还挡在玩家面前的那几门功法**（`skill.*`，按字典序去重）：挂了参悟门限、且他还没学。
## 判据走 `SkeletonGameState.is_build_unlocked`（与「改练」按钮 disabled 的第二道闸同一个），
## 不在这里另写一遍「学没学过」。
static func _locked_gate_skills(state: Dictionary) -> PackedStringArray:
	var out: PackedStringArray = []
	for id in SkeletonGameState.BUILD_CHOICES:
		var lid: String = String(id)
		var req: String = String(SkeletonGameState.BUILD_UNLOCK_SKILL.get(lid, ""))
		if req.is_empty() or SkeletonGameState.is_build_unlocked(state, lid):
			continue
		if not out.has(req):
			out.append(req)
	out.sort()
	return out


## 行囊里**已经躺着、只差参悟**的那几本秘籍教的功法（`_locked_gate_skills` 的子集）。
## **它先于「出处」被回答**：这一档的下一步是 0 天（按一下「参悟」），而出处那一档最少 2 天。
static func _gate_skills_already_in_bag(state: Dictionary, item_defs: Dictionary,
		locked: PackedStringArray) -> PackedStringArray:
	var out: PackedStringArray = []
	var owned: Dictionary = _inventory_counts(state)
	var ids: Array = owned.keys()
	ids.sort()
	for id in ids:
		if not _holds(owned, String(id)):
			continue
		var def: Variant = item_defs.get(String(id), null)
		if def == null:
			continue
		var item: LtItemDef = def
		if item.item_type != LtItemDef.MANUAL_TYPE:
			continue
		if locked.has(item.learn_skill_id) and not out.has(item.learn_skill_id):
			out.append(item.learn_skill_id)
	out.sort()
	return out


## 一张掉表里，**拿到手的东西有几成是「教得了 `wanted` 里某一门功法」的秘籍**（万分比）。
##
## **口径 = 一次 `LtLootSystem.roll` 的期望占比**，不是「抽中一次的概率」：
## 一次 roll 产 `roll_count` 次加权抽取 **+** `guaranteed` 全体（`loot_system.gd` 的拼接序），
## 故 `bp = 10000 × (roll_count × 命中权重 + 保底命中数 × 总权重) ÷ ((roll_count + 保底件数) × 总权重)`。
## **保底那一项必须算进来**：内容哪天把一本秘籍放进 `guaranteed`，占比就该跳到相应的值 ——
## 只算加权池会让屏上那个数在「白送」的那一天仍然印着 30%，而那正是本行最不能说错的一件事。
## 池空且无保底（退化表）→ 返 0（本表说不出任何东西，调用方据此不把它当候选）。
static func _table_wanted_share_bp(table: LtLootTableDef, item_defs: Dictionary,
		wanted: PackedStringArray) -> int:
	if table == null:
		return 0
	var total_w: int = 0
	var hit_w: int = 0
	for e in table.entries:
		var entry: Dictionary = e
		var w: int = int(entry.get("weight", 0))
		total_w += w
		if _manual_teaches_any(item_defs, String(entry.get("item_id", "")), wanted):
			hit_w += w
	var g_all: int = table.guaranteed.size()
	var g_hit: int = 0
	for g in table.guaranteed:
		if _manual_teaches_any(item_defs, String(g), wanted):
			g_hit += 1
	var rolls: int = maxi(table.roll_count, 0)
	var items_per_roll: int = rolls + g_all
	if items_per_roll <= 0:
		return 0
	if total_w <= 0:
		return 10000 * g_hit / items_per_roll   # 只有保底的表：占比与权重无关
	return 10000 * (rolls * hit_w + g_hit * total_w) / (items_per_roll * total_w)


## 这件物品是不是「教得了 `wanted` 里某一门功法」的秘籍（目录查不到 / 不是秘籍 / 教的不是那几门 → false）。
static func _manual_teaches_any(item_defs: Dictionary, item_id: String, wanted: PackedStringArray) -> bool:
	var def: Variant = item_defs.get(item_id, null)
	if def == null:
		return false
	var item: LtItemDef = def
	return item.item_type == LtItemDef.MANUAL_TYPE and wanted.has(item.learn_skill_id)


## **「那几本秘籍下一步在哪」** → 世界屏「武学」那一行末尾那一截要的数据（见本段顶部）。
##
## 三种返回，**互斥且穷尽**（只要还有练不了的武学，这一行永远说得出下一步在哪，或者刻意让位给 Q-3）：
##   · `{}` —— 没有进行中的游戏 / 四套武学全解锁了 / 世界装配失败 / 目录没注入 / **玩家脚下这一格
##     就是出处**（那一档由 Q-3 那一行说「就出在此地」，两行不重复说同一件事）/ 出处一格都到不了。
##   · `{"in_bag": N}` —— 那几本里有 N 本**已经在行囊里**，只差按一下「参悟」。**0 天，故它排最前。**
##   · `{"tile_id", "display_name", "days", "table_id", "chance_bp", "chance_percent"}` ——
##     最近的那个出处：走过去几天（`travel_days_from`）+ 那儿的收获里有几成是他缺的（`_table_wanted_share_bp`）。
##     **候选按 (天数, tile_id, table_id) 排序取第一** = 确定性、可整串断言。
static func _manual_trail(state: Dictionary, item_defs: Dictionary, loot_tables: Dictionary) -> Dictionary:
	if state.is_empty():
		return {}
	var locked: PackedStringArray = _locked_gate_skills(state)
	if locked.is_empty():
		return {}
	var in_bag: PackedStringArray = _gate_skills_already_in_bag(state, item_defs, locked)
	if not in_bag.is_empty():
		return {"in_bag": in_bag.size()}
	if loot_tables.is_empty():
		return {}
	# 还得去外面找的那几门（= locked − in_bag；上面已经在 in_bag 非空时提前返回，故此处就是 locked）。
	var shares: Dictionary = {}
	for tid in loot_tables:
		var bp: int = _table_wanted_share_bp(loot_tables[tid] as LtLootTableDef, item_defs, locked)
		if bp > 0:
			shares[String(tid)] = bp
	if shares.is_empty():
		return {}
	var grid: Variant = SkeletonGameState.assemble_world_grid(state)
	if grid == null:
		return {}
	var here_id: String = String(state.get("player_tile", SkeletonGameState.WORLD_START_TILE))
	var days: Dictionary = travel_days_from(grid as WorldGrid, here_id)
	var best: Dictionary = {}
	for t in (grid as WorldGrid).all_tiles():
		var tile := t as WorldTileState
		if not days.has(tile.id):
			continue
		for table in _tile_yield_tables(tile):
			if not shares.has(table):
				continue
			if tile.id == here_id:
				return {}   # 脚下这一格就是出处 → 让位给 Q-3 那一行（`echo_manual_source`）
			var row: Dictionary = {
				"tile_id": tile.id, "display_name": tile.display_name,
				"days": int(days[tile.id]), "table_id": table,
				"chance_bp": int(shares[table]),
				"chance_percent": SkeletonGameState.percent_ceil(int(shares[table])),
			}
			if best.is_empty() or _trail_before(row, best):
				best = row
	return best


## 候选排序：天数小的在前，同天数按 tile_id、再按 table_id（确定性 —— 屏上那句话不许随字典遍历序抖）。
static func _trail_before(a: Dictionary, b: Dictionary) -> bool:
	if int(a["days"]) != int(b["days"]):
		return int(a["days"]) < int(b["days"])
	if String(a["tile_id"]) != String(b["tile_id"]):
		return String(a["tile_id"]) < String(b["tile_id"])
	return String(a["table_id"]) < String(b["table_id"])


## 常驻强敌（boss）的挂点信息 → 世界屏「强敌」区要的
## `{enc_id, display_name, tile_id, here, knockdowns, completed}`。
## `here` = 玩家此刻站在 boss 那格（= 挑战按钮可按，权威判据在 `SkeletonGameState.can_fight_boss`，
## Main 与 `_on_boss_requested` 共用同一个判据，不各写一遍）。**没有进行中的游戏（`_state` 空）→ 返回
## `{}`**（屏据此整区隐藏）：此时 player_tile 都还不存在，摆一个永远按不动的挑战按钮没有意义。
##
## ---- **`knockdowns`（AP1，2026-08-02）：这一局你把那一场里的人放倒过几人次** ----
##
## **病灶（阶段报告 §〇 第 3 条，每一版都写着、从来没人动）**：「破庙那个 boss 打赢之后什么都不会发生」。
## **而 A 段实测把这句话砍成了两半，两半的答案相反**：
##   · **状态那一半今天已经成立** —— 打赢 boss 之后 `_outcome_deltas` ③ 从 `outcome.casualties.enemy`
##     把 `npc.qinghe.boss_jingang` 落进 `record.defeated`（`game_state.gd:986-1006`），
##     `test_skeleton_main.test_beating_the_boss_is_recorded_in_state` 拿真战斗钉着它。
##     **「BOSS_ENC 在 state 里没有记账位」这句话说的是 `BATTLE_SPOILS`（掉表）那一位，不是战绩那一位。**
##   · **屏那一半今天不成立** —— 全屏没有任何一处读得到它：`_tile_tally` **刻意**不收 boss
##     （它挂在「匪患披露」旁边，说的是「赶路会撞上什么」，而 boss 撞不上，理由见上方那段），
##     `%BossLabel` 则无条件印「强敌：…」，打没打倒过一个字不差。
## → **故本键是「接上」不是「发明」：state 里那一位六棒前就写好了，缺的只有一条读它的线。**
##
## **它一位状态都不加**（这条是硬的，不是措辞）：本函数是纯查询，`world_context` 的产物不进 state、
## 不产 WorldDelta、不动 `STATE_KEYS`/`RECORD_KEYS`/存档 schema —— 故 `StateHash` 逐位不变，
## 一切 `--loopsim` 留档的 `final_hash` 一位不动。**这是本棒能做成「最小且可逆」的全部原因**：
## 加一个真的记账位要 bump `SCHEMA_VERSION` + `SaveManager` 迁移链 + 旧版 fixture（且 core 不在本棒 owns），
## 并让每一格 `final_hash` 全变 —— 那是 GG1 撤回冷却的同一条理由。
##
## **量法与 `_tile_tally` 逐字同源**（同一条链、同一张表、同一个量词）：
## `enemy_roster(BOSS_ENC)`（模板内已去重）→ 逐个 `times_defeated` 求和。
## 故它继承 `_tile_tally` 的三条口径，一条都不新发明：
##   · **单位是「人次」不是「场」**（`defeated` 记的是被放倒的敌方**单位**数，不以整场胜负为门）——
##     今天 boss 那一场敌方只有一个单位，故这个数事实上就是「你放倒过他几次」；
##     内容将来给他配随从，本数与措辞**自动**跟着变成整场名册的人次，不需要改一个字。
##   · **它答不了「你在这一格输过几次」**（`record` 的败绩只有 `losses`/`loss_streak` 两个整局计数）——
##     故屏上那一句**只在 ≥1 时出现**：0 会把「还没去过」和「去了打不过」说成同一句，
##     而这两种零要玩家做的事完全相反。P2 靠 `battles_fought` 把那两种零撬开，**本区撬不开**
##     （state 里没有「挑战过 boss 几次」这一位），故它选择闭嘴而不是编一句。
##   · **一次推断都不做**：不读 stat、不估胜率、不说「你打得过」——同 `_tile_tally` 的「测量而非建模」。
##
## **它刻意不挂 `here` 那道闸**（与 `_boss_exposure_rows` 分道，理由是判据不是口味）：
## `%BossExposureLabel` 挂闸是因为它说的是**破庙那一格的内容**（对没走到跟前的人还不是他探明的事）；
## 本数说的是**你自己干过什么**，那件事在清河镇也不是秘密。**主语不同，披露口径就不同。**
static func _boss_offer(state: Dictionary) -> Dictionary:
	if state.is_empty():
		return {}
	var enc_id: String = SkeletonGameState.BOSS_ENC
	var roster: PackedStringArray = SkeletonWorldEncounter.enemy_roster(enc_id)
	var knockdowns: int = 0
	for cid in roster:
		knockdowns += SkeletonGameState.times_defeated(state, String(cid))
	# R10-10 completion is deliberately stricter than AP1 history. AP1 may keep
	# summing the encounter roster, but a slice conclusion is valid only while
	# content still identifies exactly one non-empty boss character. An empty or
	# expanded roster fails closed and forces an explicit content-contract change.
	var boss_id: String = String(roster[0]) if roster.size() == 1 else ""
	var completed: bool = not boss_id.is_empty() \
		and SkeletonGameState.times_defeated(state, boss_id) > 0
	return {
		"enc_id": enc_id,
		"display_name": String(SkeletonBattleLog.WORLD_ENCOUNTER_NAME.get(enc_id, enc_id)),
		"tile_id": SkeletonGameState.BOSS_TILE,
		"here": SkeletonGameState.can_fight_boss(state),
		"knockdowns": knockdowns,
		"completed": completed,
	}


## 清河镇的自愿切磋入口。它是 skeleton 的只读投影：只在当前 tile 是清河镇时出现，
## 胜场数直接读既有 `record.defeated`，不创建 rival 专用计数或存档字段。
static func _rival_offer(state: Dictionary) -> Dictionary:
	if state.is_empty():
		return {}
	var here: String = String(state.get("player_tile", ""))
	if here != SkeletonGameState.WORLD_START_TILE:
		return {}
	var rival_id := "npc.qinghe.rival"
	return {
		"enc_id": MENU_ENCOUNTER,
		"display_name": String(SkeletonBattleLog.UI["rival_name"]),
		"wins": SkeletonGameState.times_defeated(state, rival_id),
		"here": true,
		"enabled": SkeletonGameState.can_act(state),
	}


## 某份 GameState 的 inventory 子树（`{}` = 还没有进行中的游戏）。三处消费（行装两表 + 装备投影）共用，
## 避免各写一遍 `state.get(INVENTORY_KEY, {})`。
## Display facts only. Canonical V2 writes use complete public ledger plans.
static func _inventory_counts(state: Dictionary) -> Dictionary:
	var inventory := _inventory(state)
	return RichInventory.counts_projection(inventory) if RichInventory.is_valid(inventory) else inventory.get("owned", {})


static func _inventory(state: Dictionary) -> Dictionary:
	var inv: Variant = state.get(SkeletonGameState.INVENTORY_KEY, {})
	return inv if inv is Dictionary else {}


## 保留的菜单演武 helper：用当前 state 的 next_seed 跑一场，并**立即推进 + 存盘**
## （自动战斗，进入即定；见类注释）。现行产品菜单没有调用方：「新游戏」与「继续」都回清河镇，
## 镇内对手是玩家可见的自愿演武入口。保留本 helper 只为守住历史装配/落账回归门；不得把它冒充成现行菜单流程。
##
## **D-10 起与世界战斗完全同形**：装配一份 setup（固定模板 + 当下玩家 stats/loadout + 装备投影）→
## `battle_context` 里那唯一一次 `resolve` → 下推给屏 + 用同一份 report 落账。
## D-10 之前这条路径是**战斗屏自己加载 `duel_rival` 自己 resolve**，Main 手上没有 report，于是
## `advance_after_battle` 只能 +1/+1 —— 菜单战斗**既吃不到装备、也不落 hp/战绩**（STATUS 记了两轮的缺口，
## 门 `test_menu_battle_path_consumes_the_outcome_like_every_other_battle` 现在正着钉住它）。
## 装配失败（模板文件缺失/坏了/玩家形状不对）→ push_error 回菜单、**不推进不存盘**（按了必有反应，
## 且宁可停在菜单也不留一场打不出来的仗；同 `_enter_world_battle` 的 null 分支纪律）。
func _enter_battle() -> void:
	if _reject_pending_rt_attempt("进入旧战斗"):
		return
	var setup: EncounterSetup = menu_battle_setup(_state, _item_defs)
	if setup == null:
		push_error("SkeletonMain._enter_battle: 菜单战斗装配失败（模板 '%s'）—— 停在菜单" % [MENU_ENCOUNTER])
		_open_menu()
		return
	var seed: int = SkeletonGameState.next_seed(_state)
	var ctx: Dictionary = battle_context(setup, seed, BATTLE_ROLE_MENU, SkeletonScreen.MENU)
	# 与 `_enter_world_battle` 逐行同构：**屏拿到的那一份 report 就是落账用的那一份**（同一个 dict 对象），
	# 故「屏上打赢了、存档记了输」在结构上不可能发生。
	var outcome: Variant = (ctx["report"] as Dictionary).get("outcome", {})
	var candidate := SkeletonGameState.advance_after_battle(
		_state, outcome if outcome is Dictionary else {})
	if not _commit_ordinary(candidate):
		return
	goto(SkeletonScreen.BATTLE, ctx)


## 存盘候选态（W0-c 抽出，WT7c 复用）。**「进入即定」的落地点**：每一次「已定的状态推进」——打一场
## （内部 `_enter_battle` helper）/ 走一步世界（_on_move_requested）/ 出行触发的战斗（_enter_world_battle）——当场即存，
## 是「进入即定」纪律的世界版：世界移动是一次离散、确定、已提交的状态推进，同战斗进入一样在提交点持久。
## 刻意**不设「退出时存」钩子**（skeleton 无退出回调，quit = get_tree().quit()）、也不等某个章节锚点 ——
## 故崩溃/直接关窗都不丢已定进度，且每次存盘都是一份完整原子快照（可复算、幂等，非增量）。失败 push_error
## 不崩（SaveManager 原子写盘 + 3 份轮转保证旧档不被破坏）。
##
## **存盘前并入世界 RNG 游标快照**（codex 评审 finding #1）：`_world_rng` 已实例化（发生或尝试过世界移动）时，把
## 其当前游标（`snapshot_cursors`，int）编码进候选态的 `world_rng_cursors`（int→str，防 JSON float64 丢精度），
## 使「退出前消费到哪」随世界进度一并落盘、重载能续接。`_world_rng` 尚未实例化（纯战斗流、没走过世界）→
## 保留候选态既有游标字段（new_game 的空 dict 或读档载入值）。**游标是存档快照、非玩法字段**：它
## 不是系统/agent 提案的世界状态变更，而是 RngService 确定性流位置的序列化，同 new_game 直接装配 world.tiles
## 那样在存盘点组装（WorldDelta 只承载确定性标量、无法表达一张游标表，故不经单条 reducer delta；含入
## canonical state/StateHash 是对的——复现未来须知流位置，字符串编码使其 round-trip 稳定）。
func _commit_ordinary(candidate_state: Dictionary, working_rng: RngService = null,
		capture_live_rng: bool = true) -> bool:
	var candidate := candidate_state.duplicate(true)
	if not _bamboo_live_visit.is_empty() and _state.get("player_tile") == BambooFieldSource.TILE_ID \
			and not _has_pending_rt_attempt(_state) and not _has_pending_rt_attempt(candidate):
		var merged: Variant = Reducer.apply_with_dictionary_transitions(candidate, [], [{
			"target_path": "", "key": SkeletonGameState.BAMBOO_FIELD_VISIT_KEY,
			"expected": candidate.get(SkeletonGameState.BAMBOO_FIELD_VISIT_KEY), "value": _bamboo_live_visit}])
		if not merged is Dictionary: return false
		candidate = merged
	var rng := working_rng if working_rng != null else _world_rng if capture_live_rng else null
	if rng != null:
		candidate[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(
			rng.snapshot_cursors())
	if not SkeletonGameState.is_valid(candidate):
		push_error("SkeletonMain: ordinary save candidate is invalid")
		return false
	# An external fixture or cold adopt can install exactly the live pre-state
	# without this Main writing it. Observe that image only when its full hash
	# equals our live pre-state; the subsequent locked CAS still rejects a race.
	var base := _last_saved_state
	if not _state.is_empty() and (base.is_empty() \
			or StateHash.of(base) != StateHash.of(_state)):
		var observed := _peek_save()
		if not observed.is_empty() and StateHash.of(observed) == StateHash.of(_state):
			base = observed
	var saved := SaveManager.save_if_absent(_save_dir, candidate) \
		if base.is_empty() else SaveManager.save_if_latest_matches(
			_save_dir, StateHash.of(base), candidate,
			SkeletonGameState.save_state_migrations())
	if not saved:
		# Keep the losing Main's state and RNG untouched. If the winner installed a
		# pending RT attempt, project the holding Menu rather than stale world UI.
		if _has_pending_rt_attempt(_peek_save()):
			if _state.get("player_tile") == BambooFieldSource.TILE_ID and not _bamboo_live_visit.is_empty():
				_set_civil_save_hold(true)
			_open_menu()
		return false
	_state = candidate
	_last_saved_state = candidate.duplicate(true)
	if working_rng != null:
		_world_rng = working_rng
	return true


func _expand_qinghe_world_if_safe() -> bool:
	# Content expansion is a separate canonical transaction after load/settlement.
	# The v12 envelope migration itself preserves old pending world hashes exactly.
	var plan_v: Variant = SkeletonGameState.plan_qinghe_hex_expansion(_state)
	if plan_v == null:
		return true
	var plan := plan_v as Dictionary
	if String(plan.get("pre_state_hash", "")) != StateHash.of(_state):
		return false
	return _commit_ordinary(plan["candidate_state"] as Dictionary, null, false)


func _upgrade_civil_life_if_safe() -> bool:
	var plan := SkeletonGameState.plan_upgrade_civil_life(_state)
	if not plan.get("ok", false): return false
	if not plan.get("already_upgraded", false) and not _commit_civil_plan(plan): return false
	var expanded := SkeletonGameState.plan_expand_civil_roster(_state, QingheTownLayout.life_geometry())
	if not expanded.get("ok", false): return false
	if not expanded.get("already_upgraded", false) and not _commit_civil_plan(expanded): return false
	return CivilLifeProjection.source_valid(_state) and _adopt_civil_pursuit_if_safe()


## Only an ordinary nonpending Town entry adopts the new writer. Compose the
## existing response/pursuit/Lu plans first, then publish one complete candidate
## against the original disk owner. Old pending origins are never rewritten.
func _adopt_resident_injury_if_safe() -> bool:
	# Historical V1 inventory/build consumers keep their admitted Town writer.
	if _state.get(SkeletonGameState.INVENTORY_KEY, {}).get("schema_version") != 2 \
			or not _state.has(SkeletonGameState.MARTIAL_BUILD_KEY): return true
	if _has_pending_rt_attempt(_state) or not _uses_town_scene(_state): return true
	if _state.get("qinghe_town", {}).get("schema_version") in [1, 2, 7]: return true
	var pose: Dictionary = _state.get("qinghe_town", {}).get("player_local_pose", _lu_actual_town_arrival_pose()).duplicate(true)
	if _current is SkeletonQingheTownScreen:
		pose = (_current as SkeletonQingheTownScreen).current_civilian_act_bookmark()
	var lu: Dictionary = _lu_qing_adoption_preview(_state, pose)
	if not lu.get("ok", false): return false
	var injury: Dictionary = SkeletonGameState.plan_enable_resident_injury(lu["candidate_state"], QingheTownLayout.life_geometry())
	if not injury.get("ok", false): return false
	var combined: Dictionary = injury.duplicate(true)
	combined["pre_state_hash"] = StateHash.of(_state)
	return _commit_civil_plan(combined)


static func _uses_town_scene(state: Dictionary) -> bool:
	var tile_id := String(state.get("player_tile", ""))
	if String((state.get("world", {}) as Dictionary).get("topology_id", "")) \
			== WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1:
		return tile_id == SkeletonGameState.WORLD_START_TILE
	return QingheTownLayout.supports_tile(tile_id)


## Private compatibility hook used by legacy fixtures after arranging a state
## directly. Production writers pass their reducer candidate to the same CAS.
func _persist() -> bool:
	if _reject_pending_rt_attempt("写入普通世界存档"):
		return false
	if not _commit_ordinary(_state):
		push_error("SkeletonMain: 存档失败（dir=%s）" % [_save_dir])
		return false
	return true


# ---------- 信号处理 ----------

func _on_navigate_requested(screen_id: String) -> void:
	_lu_departure_proposal.clear() # Cancelling the Journey never adopts or sends Lu away.
	if screen_id != SkeletonScreen.MENU and _reject_pending_rt_attempt("切换世界界面"):
		return
	match screen_id:
		# 回菜单要带 has_save（可能刚打完一场，存档从无到有）。
		SkeletonScreen.MENU:
			_open_menu()
		# 回世界屏要带当前 state（世界屏渲染要读天数/所在 tile/邻接——WT7b：出行触发的战斗打完按「返回」
		# 回这里，世界状态在战斗前已由 move_to 推进、战斗未动它，故此刻仍是推进后的值）。
		SkeletonScreen.WORLD:
			if not _persist_civil_response_pose(): return
			_remember_town_atlas_navigation()
			_goto_world()
		SkeletonScreen.TOWN:
			# A current-hex press is only a presentation intent. Recheck the live
			# canonical location before mounting the Town submap.
			if not _uses_town_scene(_state):
				push_error("SkeletonMain._on_navigate_requested: Town is not the current tile")
				return
			_goto_town()
		SkeletonScreen.ENCOUNTER:
			_goto_encounter(_encounter_receipt)
		_:
			goto(screen_id)


func _on_quit_requested() -> void:
	quit_game()


## Menu only expresses intent. A stale visible button must never supply its own
## approval context: inspect the current saved slot again, then let Main's
## existing guarded mount perform its latest-save and content checks.
func _on_resume_rt_requested() -> void:
	if _current_id != SkeletonScreen.MENU or not _current is SkeletonMenuScreen \
			or is_instance_valid(_rt_mounted_session):
		return
	var saved := _peek_save()
	if saved.is_empty() or not _can_resume_rt_attempt(saved):
		_rt_mounted_diagnostic = "Saved realtime battle is not approved for recovery"
		_open_menu()
		return
	var mounted := _mount_saved_rt_sparring()
	if not bool(mounted.get("ok", false)):
		_rt_mounted_diagnostic = String(mounted.get("diagnostic", "Recovery failed"))
		_open_menu()


## 开一局新的游戏（**D-15：离开自动战斗；现行落点为清河镇**）。
##
## **病灶史**：W0-c 时**世界屏还不存在**，「新游戏」的唯一可能含义就是「开一局、打一场」，故它一直是
## `new_game()` → `_enter_battle()`。两件事之后这条变成了 bug：① **WT7a 长出了世界屏**，「新游戏」的
## 含义随之变成「开一局新的世界」；② **D-10 统一菜单路径**，那一场从「不落 hp/战绩」变成**真的扣血**。
## 于是玩家按「新游戏」进世界时**带着 27/120 的残血**（duel_rival 首战实测终局 hp），而 D-12 那一整套
## 难度实测全部以满血 120 起算 —— 报告描述的不是主入口的真实基线。**D-13 之后这条更疼**：残血出门一场
## 埋伏就到 0，而那时行囊是空的 = 直接进死局。
## 这是一次**组合式回归**：D-10 的报告写过「『继续』变成了每按一次就消耗 hp 预算的按钮」，但没人把它
## 连到「新游戏也走同一条 `_enter_battle`」—— 两条路径共用一个函数，而报告只讨论了其中一条。
##
## **为什么是「先开局」而不是「让那一场不计 hp」**：新游戏该发生的事是**开局**，不是打一场；一局新
## 游戏的起点必须是那局的**基线状态**（满血 120、battles_fought 0、next_seed BASE_SEED、世界播种在出生
## tile 第 0 天），否则「这局有多难」这个问题从第一秒起就没有分母。让菜单那场演武「不计 hp」只是把一次
## 不该发生的战斗改成一次免费的战斗 —— 它仍然会 +1 场次、+1 种子，且凭空多出一种「不算数的战斗」语义。
##
## **新游戏仍当场存盘**：它先构造候选态，再对已有存档作加锁 compare-and-save；真正空槽走
## `save_if_absent`。新游戏是
## 一次玩家明确表达的、已定的状态推进 —— 同「进入即定」的世界版（移动/搜刮/犯案一提交就存）。不存的
## 代价是内存里在玩新一局、盘上还是旧一局，「继续」会把玩家送回旧档 = 分裂状态。**代价是它当场覆盖
## 旧档且没有确认窗口**（改动前也是如此，只是被那场战斗遮住了）——故菜单按钮文案写明了「覆盖旧档」。
##
## **现行「继续」语义**：`_on_continue_requested` 读档后回清河镇，不调用 `_enter_battle`；镇内对手才是
## 玩家主动开战的可见入口。这一路由集成门同时钉住返镇、气血/战绩/种子不变。
##
## **D-17a：`new_game()` → `new_game(_fresh_run_seed())`** —— 「新游戏」第一次真的开一局**新的**游戏。
## 在此之前 `BASE_SEED` 与世界种子都是常量，故**每个玩家的每一局都逐位相同**：出城第一步必撞竹林道埋伏、
## 战斗种子必是 1、而 seed 1 是必败那场（D-16 实测四条策略全在第 2–7 天死锁，
## `reports/d16_loopsim_seed1.md`）。**本棒不修死锁**（那是 STATUS 顶部那张 A/B/C 表，待用户拍板），
## 只把「重开一局」从**不可证伪的墙**换成**掷骰**。
func _on_new_game_requested() -> void:
	if _future_save_blocks_start():
		push_error("SkeletonMain: 当前存档来自更新版本；拒绝新游戏覆盖")
		_open_menu()
		return
	if SaveManager.save_exists(_save_dir) and _peek_save().is_empty():
		_open_menu()
		return
	# A cold Menu has no live state. Inspect the current save before drawing a
	# fresh run seed or overwriting a pending attempt from either lineage schema.
	if _state.is_empty() and _has_pending_rt_attempt(_peek_save()):
		push_error("SkeletonMain: 存档中的实时切磋尚未结算，拒绝新游戏覆盖")
		_open_menu()
		return
	if _reject_pending_rt_attempt("开始新游戏"):
		return
	# A cold Menu observes a base for an intentional overwrite. The later CAS
	# rejects a pending commit that races this observation.
	if _state.is_empty():
		_last_saved_state = _peek_save()
	var candidate := SkeletonGameState.new_hex_game(_fresh_run_seed())
	var previous_bamboo := _bamboo_live_visit
	_bamboo_live_visit = {}
	if not _commit_ordinary(candidate, null, false):
		_bamboo_live_visit = previous_bamboo
		push_error("SkeletonMain: 新游戏存盘失败，保留原有存档")
		_open_menu()
		return
	_world_rng = null   # 新游戏 = 世界流也从确定性起点重开（同 next_seed 语义，不沿用上一局的游标）
	_rich_market_receipt_text = ""
	_qinghe_consume_receipt = {}
	_consume_pending = false
	_qinghe_resident_violence_receipt = {}
	_qinghe_resident_violence_pending = false
	_reset_local_map_navigation()
	_goto_town()


## 进入世界屏（WT7a）：没有进行中的 state（本次启动还没按过新游戏/继续）→ 先按存档流程备好一份
## （有档读档、没档新开），同 _on_continue_requested/_on_new_game_requested 的「屏不建不载 state」纪律
## 由 Main 代劳。已有进行中的 state（哪怕还没打过一场）→ 直接用，不覆盖玩家当前进度。
##
## **D-17a：无档回落那一支同样改成 `new_game(_fresh_run_seed())`** —— 不改它，「世界」按钮在没有存档时
## 仍会开一局写死剧本的游戏（它与「新游戏」是两个平级的开局入口，只改一个 = 只修了一半）。
## **读档那一支不动**：档里自带 `run_seed`（老档 → `BASE_SEED` → 与今天逐位相同）。
func _on_world_requested() -> void:
	if _prepare_current_world():
		if not _persist_bamboo_visit(): return
		if not _persist_civil_response_pose(): return
		_remember_town_atlas_navigation()
		_goto_world()


## Menu resume is distinct from the existing explicit atlas API. Both adopt
## the same live/save source; only this entry chooses its real current map.
func _on_resume_current_world_requested() -> void:
	if not _prepare_current_world():
		return
	if _uses_hex_local_maps(_state) and _goto_current_local_map():
		_restore_civil_response_continue_pose()
		return
	_goto_world()


func _prepare_current_world() -> bool:
	var adopted := _state.is_empty()
	if _state.is_empty():
		if _future_save_blocks_start():
			push_error("SkeletonMain: 当前存档来自更新版本；拒绝进入世界或新开存档")
			_open_menu()
			return false
		var loaded := _peek_save()
		if loaded.is_empty() and SaveManager.save_exists(_save_dir):
			return false
		_state = loaded if not loaded.is_empty() else SkeletonGameState.new_hex_game(_fresh_run_seed())
		_last_saved_state = loaded.duplicate(true)
		_world_rng = null   # 采纳新 state（读档/新开）→ 弃旧世界流，惰性首用时据 _state 存档游标重建（finding #1）
	if _reject_pending_rt_attempt("进入世界"):
		return false
	if adopted and (not _expand_qinghe_world_if_safe() or not _upgrade_civil_life_if_safe()):
		_open_menu()
		return false
	return true


func _on_encounter_enter_requested() -> void:
	if _reject_pending_rt_attempt("进入地点"):
		return
	if _current_id != SkeletonScreen.WORLD:
		push_error("SkeletonMain._on_encounter_enter_requested: current screen is not World")
		return
	var tile_id := String(_state.get("player_tile", ""))
	if tile_id == SkeletonGameState.WORLD_START_TILE or not SkeletonGameState.can_act(_state) \
			or SkeletonEncounterTileCatalog.template_for(tile_id, _encounter_source_tile(_state)).is_empty():
		push_error("SkeletonMain._on_encounter_enter_requested: field entry is unavailable")
		return
	# Companion visits own their saved cells; Atlas uses the same entry path.
	if not SkeletonGameState.mass_grave_companion_visit(_state).is_empty() \
			or (tile_id == CompanionGeometry.TILE_ID \
			and _state.get("companions", {}).get("lu_qing", {}).get("phase") == "accompanying"):
		_goto_current_local_map()
		return
	# An explicit atlas visit keeps the last validated local pose in this run.
	# A paid move or cold Continue resets it separately; it is never persisted.
	_goto_encounter()


func _on_encounter_exit_requested() -> void:
	if not _persist_bamboo_visit(): return
	if _reject_pending_rt_attempt("离开地点"):
		return
	if is_instance_valid(_d01_readiness_view):
		return
	if _current_id != SkeletonScreen.ENCOUNTER:
		push_error("SkeletonMain._on_encounter_exit_requested: current screen is not Encounter")
		return
	if _current is SkeletonEncounterTileScreen:
		_encounter_position = (_current as SkeletonEncounterTileScreen).player_position()
		_encounter_area_id = (_current as SkeletonEncounterTileScreen).local_area_id()
	_goto_world()


func _on_encounter_action_requested(action_id: String) -> void:
	if _reject_pending_rt_attempt("执行地点行动"):
		return
	if is_instance_valid(_d01_readiness_view):
		return
	if _current_id != SkeletonScreen.ENCOUNTER or not _current is SkeletonEncounterTileScreen:
		push_error("SkeletonMain._on_encounter_action_requested: encounter context 不成立")
		return
	var tile_id := String(_state.get("player_tile", ""))
	var screen := _current as SkeletonEncounterTileScreen
	var source_tile := _encounter_source_tile(_state)
	var shown := screen.encounter_template()
	var live := SkeletonEncounterTileCatalog.template_for(tile_id, source_tile)
	var action := SkeletonEncounterTileCatalog.action_for(tile_id, action_id, source_tile)
	if action.is_empty() or shown != live \
			or String(action.get("area_id", "exterior")) != screen.local_area_id() \
			or not screen.interaction_available(action_id):
		push_error("SkeletonMain._on_encounter_action_requested: 地点行动未知或已过期")
		return
	_encounter_position = screen.player_position()
	_encounter_area_id = screen.local_area_id()
	match String(action["kind"]):
		"narrative":
			_goto_encounter(String(action["detail"]))
		"scavenge":
			_on_scavenge_requested()
		"boss":
			# The standing boss has a separate existing host location relation.
			# The common gate above has already checked the actual nearby action.
			if tile_id != SkeletonGameState.BOSS_TILE \
					or String(action.get("encounter_id", "")) != SkeletonGameState.BOSS_ENC:
				push_error("SkeletonMain._on_encounter_action_requested: 强敌来源不匹配")
				return
			_on_boss_requested()
		"battle":
			var enc_id := String(action.get("encounter_id", ""))
			var grid_v: Variant = SkeletonGameState.assemble_world_grid(_state)
			var tile: WorldTileState = SkeletonGameState.find_tile(grid_v as WorldGrid, tile_id) \
				if grid_v is WorldGrid else null
			if tile == null or not tile.encounter_tables.has(enc_id):
				push_error("SkeletonMain._on_encounter_action_requested: encounter '%s' 不属于当前 tile" % [enc_id])
				return
			if enc_id == BambooProtocol.TRIGGER_ID and _uses_hex_local_maps(_state):
				if not _bamboo_action_reachable(action): return
				# Pre-rich hex saves retain their existing loadout/report writer.
				# A rich source refusal must never fall back to automatic combat.
				if not _rich_build_enabled(_state):
					_enter_world_battle(enc_id, BATTLE_ROLE_WORLD, SkeletonScreen.ENCOUNTER)
					return
				var begun := _begin_bamboo_pending(enc_id)
				if not begun.get("ok", false):
					_goto_encounter("暂时无法迎战；当前进度已保留。")
					return
				var mounted := _mount_saved_rt_sparring()
				if not mounted.get("ok", false):
					_rt_mounted_diagnostic = String(mounted.get("diagnostic", "竹道战斗无法载入"))
					_open_menu()
				return
			if enc_id == SkeletonGameState.RT_ORDINARY_TRIGGER_ID:
				var begun := _begin_rt_ordinary_pending(enc_id)
				if not bool(begun.get("ok", false)):
					_goto_encounter("暂时无法迎战；当前进度已保留。")
					return
				var mounted := _mount_saved_rt_sparring()
				if not bool(mounted.get("ok", false)):
					_rt_mounted_diagnostic = String(mounted.get("diagnostic", "Battle restore failed"))
					_open_menu()
			else:
				_enter_world_battle(enc_id, BATTLE_ROLE_WORLD, SkeletonScreen.ENCOUNTER)


## An explicit inspect intent beside the existing Mass Grave engage hotspot.
## The source is rebuilt from the live world and this path cannot start battle.
func _on_d01_readiness_requested(action_id: String) -> void:
	if _reject_pending_rt_attempt("查看乱葬岗实时预检"):
		return
	if is_instance_valid(_d01_readiness_view):
		return
	if _current_id != SkeletonScreen.ENCOUNTER or not _current is SkeletonEncounterTileScreen \
			or not SkeletonGameState.is_valid(_state) \
			or String(_state.get("player_tile", "")) != D01Readiness.TILE_ID \
			or not SkeletonGameState.can_act(_state) \
			or action_id != "engage":
		push_error("SkeletonMain._on_d01_readiness_requested: live Mass Grave context is unavailable")
		return
	var encounter := _current as SkeletonEncounterTileScreen
	var source_tile := _encounter_source_tile(_state)
	var live := SkeletonEncounterTileCatalog.template_for(D01Readiness.TILE_ID, source_tile)
	var action := SkeletonEncounterTileCatalog.action_for(D01Readiness.TILE_ID, action_id, source_tile)
	var grid_v: Variant = SkeletonGameState.assemble_world_grid(_state)
	var tile: WorldTileState = SkeletonGameState.find_tile(grid_v as WorldGrid,
		D01Readiness.TILE_ID) if grid_v is WorldGrid else null
	if encounter.encounter_template() != live \
			or not encounter.interaction_available(action_id) \
			or String(action.get("kind", "")) != "battle" \
			or String(action.get("encounter_id", "")) != D01Readiness.TRIGGER_ID \
			or tile == null or not tile.encounter_tables.has(D01Readiness.TRIGGER_ID):
		push_error("SkeletonMain._on_d01_readiness_requested: encounter hotspot is stale or unavailable")
		return
	if _rich_build_enabled(_state):
		_present_rich_d01_readiness(encounter)
		return
	var setup := world_battle_setup(D01Readiness.TRIGGER_ID, _state, _item_defs)
	var inspection: Dictionary = D01Readiness.inspect(_state, D01Readiness.TRIGGER_ID, setup)
	if not bool(inspection.get("ok", false)):
		push_error("SkeletonMain._on_d01_readiness_requested: %s" % String(
			inspection.get("diagnostic", "source inspection failed")))
		return
	var view := D01_READINESS_VIEW.instantiate() as D01EncounterReadinessView
	if view == null:
		push_error("SkeletonMain._on_d01_readiness_requested: readiness view failed to instantiate")
		return
	view.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	view.z_index = 20
	encounter.add_child(view)
	_d01_readiness_view = view
	encounter.set_readiness_overlay_open(true)
	view.close_requested.connect(_on_d01_readiness_closed)
	var source_preview: Dictionary = WorldEncounterRegistry.plan_start(_state, D01Readiness.TRIGGER_ID)
	var reward_preview: Dictionary = WorldEncounterRewards.describe(D01Readiness.TRIGGER_ID)
	var arena_summary := "战场来源待核验"
	if bool(source_preview.get("ok", false)):
		var scenario: Dictionary = source_preview["request"]["setup_snapshot"]["scenario"]
		arena_summary = "战场：%d×%d · 中央墓门、西侧石阶、东侧浅渠石桥" % [
			int(scenario["width"]), int(scenario["height"])]
	var equipment_names: Array[String] = []
	for row_value: Variant in inspection["equipped"]:
		var row: Dictionary = row_value
		equipment_names.append(_item_name(_item_defs, String(row["item_id"])))
	view.present_ordinary_preview(inspection["player_resources"], inspection["roster"],
		equipment_names, bool(source_preview.get("ok", false)) and bool(reward_preview.get("ok", false)),
		arena_summary)


func _on_d01_readiness_closed() -> void:
	var view := _d01_readiness_view
	_d01_readiness_view = null
	if is_instance_valid(view):
		if view.get_parent() != null:
			view.get_parent().remove_child(view)
		view.queue_free()
	if _current_id == SkeletonScreen.ENCOUNTER and _current is SkeletonEncounterTileScreen:
		var encounter := _current as SkeletonEncounterTileScreen
		encounter.set_readiness_overlay_open(false)
		encounter.focus_rt_readiness_button()


## 世界屏请求移动（WT7b 竖切）：**Main 先经 move_to 算完新世界 state**（天数/law_heat/落位/可见度全推进，
## 与战斗屏「goto 后再推进」相反顺序——世界屏要渲染移动后的结果，必须先有新 state），再看途中是否触发遭遇：
##   - 触发了 `enc.*`（且已装配 encounter_id）→ 进战斗屏打一场（打完按「返回」回世界屏，见 _enter_world_battle）；
##   - 没触发 / 触发的 enc 未装配 → 直接 goto 世界屏渲染移动结果。
## **世界状态无论是否打仗都已在 move_to 里推进完**（BACKLOG WT7b 验收：天数/law_heat 在战斗前后正确推进）。
## move_to 内部 fail-loud（网格装配失败/不可达/reducer 拒绝）时返回原 state 深拷贝 + 空 encounter，此处
## 自然走「无遭遇」分支停在世界屏——同 advance_after_battle 调用点的不额外判空处理方式。
func _on_move_requested(to_tile_id: String) -> void:
	if _reject_pending_rt_attempt("出行"):
		return
	var departure_base := _state
	var proposal := _lu_departure_proposal.duplicate(true)
	if not proposal.is_empty():
		if _current_id != SkeletonScreen.JOURNEY or proposal.get("to") != to_tile_id \
				or proposal.get("pre_state_hash") != StateHash.of(_state):
			_lu_departure_proposal.clear()
			return
		var enabled := _lu_qing_adoption_preview(_state, proposal["pose"])
		if not enabled.get("ok", false): return
		var departing := SkeletonGameState.plan_start_lu_qing_assignment(enabled["candidate_state"],
			QingheTownLayout.life_geometry(), proposal["address"])
		if not departing.get("ok", false): return
		departure_base = departing["candidate_state"]
	var lu: Dictionary = departure_base.get("companions", {}).get("lu_qing", {})
	if lu.get("phase") in ["accompanying", "return_required"] \
			and (not LU_ROUTE.has(to_tile_id) or not LU_ROUTE.has(_state["player_tile"])):
		_rt_mounted_diagnostic = "本次同行巡查路线：南乡—南泽湿地—东南山台—乱葬岗；可沿原路返镇"
		_goto_world()
		return
	var working_rng := _working_world_rng()
	var result: Dictionary = SkeletonGameState.move_to(
		departure_base, to_tile_id, working_rng, QingheTownLayout.life_geometry(), _lu_actual_town_arrival_pose())
	if not proposal.is_empty() and result["state"].get("player_tile") != to_tile_id:
		# A refused trip cannot publish an away resident without a real departure.
		return
	# WT7c：move_to 已把世界推进落定（天数/落位/可见度），**无条件立即存盘**——无论后续是否触发/装配战斗，
	# 「走完一步世界进度即持久」这条不变量都成立（走到未装配遭遇的 tile 也不丢移动，见 _enter_world_battle
	# 的 null 分支）。触发并装配了战斗时 _enter_world_battle 会在 advance 后再存一次（超集），冗余但正确。
	if not _commit_ordinary(result["state"], working_rng):
		return
	_lu_departure_proposal.clear()
	_reset_local_map_navigation()
	_present_committed_arrival(departure_base, to_tile_id, String(result["encounter"]))


## Both macro travel and physical edge travel have already committed their
## complete candidate and RNG cursors before arriving here. Preserve the same
## companion, ordinary realtime and pursuit priorities for either entry path.
func _present_committed_arrival(departure_base: Dictionary, to_tile_id: String, enc_id: String) -> void:
	# Preserve the ordinary cursor commit above, but never let a known
	# incapacity refusal or an uncompleted trip adopt a Town writer.
	# An able successful self-trip retains its normal arrival/encounter path.
	if not SkeletonGameState.can_act(departure_base) \
			or String(_state.get("player_tile", "")) != to_tile_id:
		_goto_world()
		return
	if _state.get("player_tile") == CompanionGeometry.TILE_ID \
			and _state.get("companions", {}).get("lu_qing", {}).get("phase") == "accompanying" \
			and enc_id in ["", SkeletonGameState.RT_ORDINARY_TRIGGER_ID]:
		# Explicit companion variant of this authored destination. The arrival's
		# ordinary grave trigger is represented by the new scene contact source;
		# no unrelated random encounter is suppressed or replaced.
		if _goto_current_local_map(): return
		_open_menu()
		return
	var return_screen := SkeletonScreen.TOWN \
		if _uses_town_scene(_state) \
		else SkeletonScreen.WORLD
	if enc_id.is_empty():
		if _uses_hex_local_maps(_state) and _goto_current_local_map():
			return
		elif return_screen == SkeletonScreen.TOWN:
			_goto_town()
		else:
			_goto_world([], false, {}, "travel")
	elif enc_id == BambooProtocol.TRIGGER_ID and to_tile_id == BambooFieldSource.TILE_ID \
			and _uses_hex_local_maps(_state) and _rich_build_enabled(_state):
		# Rolled arrivals use the actual source entry; allocation follows adoption.
		if not _ensure_bamboo_visit("east" if not _encounter_arrival_port_id.is_empty() else "spawn"):
			_goto_world()
			return
		var begun := _begin_bamboo_pending(enc_id)
		if not begun.get("ok", false):
			_goto_encounter("暂时无法迎战；当前进度已保留。")
			return
		var mounted := _mount_saved_rt_sparring()
		if not mounted.get("ok", false):
			_rt_mounted_diagnostic = String(mounted.get("diagnostic", "竹道战斗无法载入"))
			_open_menu()
	elif enc_id == SkeletonGameState.RT_ORDINARY_TRIGGER_ID \
			and String((_state["world"] as Dictionary).get("topology_id", "")) \
				== WorldGrid.TOPOLOGY_HEX_AXIAL_6_V1:
		# The new hex profile uses the source-backed realtime Mass Grave route on
		# arrival. Historical square-world consumers keep their existing resolver.
		var begun := _begin_rt_ordinary_pending(enc_id)
		if not bool(begun.get("ok", false)):
			_goto_world()
			return
		var mounted := _mount_saved_rt_sparring()
		if not bool(mounted.get("ok", false)):
			_rt_mounted_diagnostic = String(mounted.get("diagnostic", "Battle restore failed"))
			_open_menu()
	else:
		_enter_world_battle(enc_id,
			BATTLE_ROLE_PURSUIT if is_pursuit_enc(enc_id) else BATTLE_ROLE_WORLD,
			return_screen)


## A field proposes only its authored source port ID. Reconstruct both maps,
## actual body proximity, topology and the current zero-extra-time offer here;
## a forged view target/landing/offer never becomes travel authority.
func _on_adjacent_edge_requested(port_id: String, source: SkeletonEncounterTileScreen) -> void:
	if _adjacent_edge_busy or not _adjacent_edge_source_current(source):
		_release_adjacent_edge(source)
		return
	var from_id := String(_state.get("player_tile", ""))
	var live := SkeletonEncounterTileCatalog.template_for(from_id, _encounter_source_tile(_state))
	var port := SkeletonEncounterTileCatalog.edge_port_for(live, port_id)
	var reciprocal := SkeletonEncounterTileCatalog.reciprocal_edge_port(live, port_id)
	var normal := Vector2.RIGHT if String(port.get("edge", "")) == "east" else Vector2.LEFT
	var departure_position := source.player_position()
	if from_id == BambooFieldSource.TILE_ID:
		# The owned field uses accepted simulation poses. Its projected screen
		# position/latch cannot authorize an edge, just as it cannot authorize a hit.
		if not source.bamboo_owned_exterior() \
				or not BambooFieldVisit.validate_snapshot(_bamboo_context, _bamboo_live_visit):
			_release_adjacent_edge(source)
			return
		var body: Array = BambooFieldVisit.project(_bamboo_context, _bamboo_live_visit)["player"]["body_subpx"]
		departure_position = Vector2(body[0], body[1]) / 1000.0
	var at_port := SkeletonEncounterTileCatalog.edge_port_at_position(live, departure_position, normal)
	if live.is_empty() or source.encounter_template() != live or port.is_empty() or reciprocal.is_empty() \
			or at_port != port or not source.adjacent_edge_request_available(port_id):
		_release_adjacent_edge(source)
		return
	var to_id := String(port["destination_tile_id"])
	var grid_v: Variant = SkeletonGameState.assemble_world_grid(_state)
	var from_tile := SkeletonGameState.find_tile(grid_v as WorldGrid, from_id) if grid_v is WorldGrid else null
	var to_tile := SkeletonGameState.find_tile(grid_v as WorldGrid, to_id) if grid_v is WorldGrid else null
	if from_tile == null or to_tile == null \
			or not (grid_v as WorldGrid).neighbors(int(from_tile.coords[0]), int(from_tile.coords[1])).has(to_tile):
		_release_adjacent_edge(source)
		return
	var destination := SkeletonEncounterTileCatalog.template_for(to_id, to_tile.to_dict())
	var entry := SkeletonEncounterTileCatalog.edge_port_for(destination, String(port["destination_port_id"]))
	var offered := SkeletonGameState.local_edge_travel_offer(_state, to_id)
	if not SkeletonEncounterTileCatalog.is_valid_template(destination) or entry != reciprocal \
			or String(entry.get("destination_tile_id", "")) != from_id \
			or String(entry.get("destination_port_id", "")) != port_id \
			or not SkeletonGameState.is_valid_travel_offer(offered, from_id, to_id) \
			or not bool(offered["allowed"]) or bool(offered["terminal_on_arrival"]) \
			or int(offered["quote"]["days_elapsed"]) != 0 or int(offered["satiety_cost"]) != 0 \
			or offered["quote"]["path"] != [from_id, to_id]:
		_release_adjacent_edge(source)
		return
	var lu: Dictionary = _state.get("companions", {}).get("lu_qing", {})
	if lu.get("phase") in ["accompanying", "return_required"] \
			and (not LU_ROUTE.has(to_id) or not LU_ROUTE.has(from_id)):
		_release_adjacent_edge(source)
		return
	_adjacent_edge_busy = true
	var departure_base := _state
	var working_rng := _working_world_rng()
	var result := SkeletonGameState.cross_local_edge(departure_base, to_id, working_rng,
		QingheTownLayout.life_geometry(), _lu_actual_town_arrival_pose())
	if String(result["state"].get("player_tile", "")) != to_id \
			or not _commit_ordinary(result["state"], working_rng):
		_adjacent_edge_busy = false
		_release_adjacent_edge(source)
		return
	# This one landing ID is never published before the complete disk winner.
	_reset_local_map_navigation()
	_encounter_arrival_port_id = String(port["destination_port_id"])
	_present_committed_arrival(departure_base, to_id, String(result["encounter"]))
	_adjacent_edge_busy = false


func _adjacent_edge_source_current(source: SkeletonEncounterTileScreen) -> bool:
	return is_instance_valid(source) and source == _current and _current_id == SkeletonScreen.ENCOUNTER \
		and source.is_inside_tree() and source.is_visible_in_tree() and not source.is_queued_for_deletion() \
		and _civil_window_focused and not _civil_save_held and not is_instance_valid(_build_workspace) \
		and not is_instance_valid(_rt_mounted_session) and not is_instance_valid(_d01_readiness_view) \
		and SkeletonGameState.is_valid(_state) and not _has_pending_rt_attempt(_state) \
		and SkeletonGameState.can_act(_state) and _uses_hex_local_maps(_state) \
		and source.adjacent_edge_context_allowed()


func _release_adjacent_edge(source: SkeletonEncounterTileScreen) -> void:
	if is_instance_valid(source) and source == _current and not source.is_queued_for_deletion():
		source.release_edge_transition()


## World map confirmation enters the route's midpoint map first. No RNG stream is
## opened and no save is written here; the Journey screen's final confirmation is
## connected to `_on_move_requested`, which remains the sole commit path.
func _on_journey_requested(to_tile_id: String) -> void:
	if _reject_pending_rt_attempt("规划出行"):
		return
	if _current_id != SkeletonScreen.WORLD:
		push_error("SkeletonMain._on_journey_requested: current screen is not World")
		return
	if not SkeletonGameState.can_act(_state):
		push_error("SkeletonMain._on_journey_requested: 玩家力竭，无法出行——停在原状态")
		return
	_goto_journey(to_tile_id, SkeletonScreen.WORLD)


## Commits a closed S4 caravan activity only after reconstructing the exact live Journey DTO.
## The binding is consistency evidence rather than authority: current screen/context, activity id,
## destination, full TravelOffer and the declared existing WorldDelta are all compared again here.
func _on_caravan_activity_requested(
		activity_id: String, to_tile_id: String, projection_binding: String) -> void:
	if _reject_pending_rt_attempt("执行商队行程"):
		return
	if _current_id != SkeletonScreen.JOURNEY or not _current is SkeletonJourneyScreen:
		push_error("SkeletonMain._on_caravan_activity_requested: Journey context 不成立")
		return
	var shown := (_current as SkeletonJourneyScreen).journey_context()
	if shown.is_empty() or not shown.get("activity", null) is Dictionary \
			or not shown.get("reroute", null) is Dictionary:
		push_error("SkeletonMain._on_caravan_activity_requested: activity/target/offer 非法或已过期")
		return
	var return_screen := String(shown.get("return_screen", ""))
	var original_target_id := String(shown.get("target_id", ""))
	var live := journey_context(_state, original_target_id, return_screen)
	if live.is_empty() or not live.get("activity", null) is Dictionary \
			or not live.get("reroute", null) is Dictionary:
		push_error("SkeletonMain._on_caravan_activity_requested: activity/target/offer 非法或已过期")
		return
	var shown_activity := _journey_activity_by_id(shown, activity_id)
	var live_activity := _journey_activity_by_id(live, activity_id)
	if shown_activity.is_empty() or live_activity.is_empty() \
			or String(shown.get("binding", "")) != projection_binding \
			or String(live.get("binding", "")) != projection_binding \
			or String(shown_activity.get("id", "")) != activity_id \
			or String(live_activity.get("id", "")) != activity_id \
			or shown_activity != live_activity \
			or String(live_activity.get("delta_path", "")) != "player_tile" \
			or String(live_activity.get("delta_value", "")) != to_tile_id:
		push_error("SkeletonMain._on_caravan_activity_requested: activity/target/offer 非法或已过期")
		return
	_on_move_requested(to_tile_id)


static func _journey_activity_by_id(context: Dictionary, activity_id: String) -> Dictionary:
	for key in ["activity", "reroute"]:
		var value: Variant = context.get(key, null)
		if value is Dictionary and String((value as Dictionary).get("id", "")) == activity_id:
			return (value as Dictionary).duplicate(true)
	return {}


func _on_town_exit_requested(
		exit_id: String, to_tile_id: String, projection_binding: String) -> void:
	if _reject_pending_rt_attempt("离开清河镇"):
		return
	if _current_id != SkeletonScreen.TOWN or not _current is SkeletonQingheTownScreen \
			or not QingheTownLayout.supports_tile(String(_state.get("player_tile", ""))):
		push_error("SkeletonMain._on_town_exit_requested: Town context 不成立")
		return
	var projected := town_exit_projection(_state, exit_id)
	if projected.is_empty() or String(projected["target_id"]) != to_tile_id \
			or String(projected["binding"]) != projection_binding \
			or not bool((projected["offer"] as Dictionary)["allowed"]) \
			or bool((projected["offer"] as Dictionary)["terminal_on_arrival"]):
		push_error("SkeletonMain._on_town_exit_requested: exit/target/offer 非法或已过期")
		_refresh_town_after_inventory()
		return
	if not _persist_civil_response_pose(): return
	_goto_journey(to_tile_id, SkeletonScreen.TOWN)


## 世界屏请求作恶（**玩家犯案入口** —— 本 session 补的可玩犯罪闭环起点：犯案 → wanted/law_heat 升 →
## 移动时被六扇门追捕）。**状态只由 Reducer 改**（硬约束 #1）：经 `ClCrimeLedger.commit → Reducer.apply`，
## 不直接写 state。**不推进日**（犯案是当前日的 event，day=current_day；推进日是移动的事）、**不掷 RNG**
## （commit 全确定性算术，零 RNG）。
##
## 流程：① 构造 ClCrimeEvent（instance_id = `_next_crime_instance_id(crimes)` = **台账现有最大编号 +1**，
## 非 size+1——见下方 codex#3 finding 1 注释；台账满返回 "" → fail-loud 停在原状态；
## tile_id=当前所在、day=当前日）；② commit → deltas（fail-loud 返回 null：event 构造失败/边界
## 违背 → push_error 停在原状态、不改 state）；③ Reducer.apply → 新 state → _persist（同 move 后存盘）→
## _goto_world 重建世界屏（通缉面板更新）。**任何 tile 可犯任何罪**（首拍简化；tile 适配罪行[如劫狱只在牢]
## 留后续）。**commit 失败不崩**：push_error + 停在原状态（世界屏留原样，最小首拍）。
func _on_crime_requested(crime_id: String) -> void:
	if _reject_pending_rt_attempt("作恶"):
		return
	if _reject_remote_hex_environment("行动"):
		return
	# **D-13 力竭闸（结算层，同 `move_to`/`scavenge` 里的那两道）**：力竭不得作恶。
	# **为什么作恶也挡**：它是一次**改变世界**的行动（wanted/bounty/所在 tile 的 law_heat 全被抬起来），
	# 而且是「体力活」——一个被打到站不起来的人去劫道，与「0 血还能自由行动」是同一件事。
	# 反过来说，若放行它，力竭的玩家仍能一路把 law_heat 刷上去（不推进日、不掷 RNG、零代价），
	# 等回血之后再享受成果 —— 又是一条「等下去只会更好」的免费机制，正是阶段 D 的头号禁忌。
	# （放行的那几个动作见 `_on_consume_requested` / `_on_equip_requested` / `_on_learn_requested` /
	# `_on_build_requested`：它们只动随身之物、对世界零影响，且服药是唯一出路。）
	if not SkeletonGameState.can_act(_state):
		push_error("SkeletonMain._on_crime_requested: 玩家力竭（气血 %d/%d），作恶不动 —— 停在原状态（先服药）" % [
			SkeletonGameState.player_hp(_state), SkeletonGameState.player_hp_max(_state)])
		if _current_id == SkeletonScreen.TOWN:
			_goto_town()
		else:
			_goto_world()
		return
	var wanted: Dictionary = _state.get("wanted", {})
	var crimes: Array = wanted.get("crimes", [])
	# codex#3 finding 1：instance_id 用**台账现有最大编号 +1**（非 size+1）——is_valid 只验 crime#NNNNNN 格式、
	# 不验唯一/连续，size+1 对有空洞/重复的坏档会撞既有 ID。max+1 恒大于任何既有编号故唯一。台账满（>999999）
	# 返回 "" → 停在原状态 fail-loud（避免生成 7 位被 ClCrimeEvent 格式门拒的静默失败）。
	var instance_id: String = _next_crime_instance_id(crimes)
	if instance_id.is_empty():
		push_error("SkeletonMain._on_crime_requested: 罪案台账已满（crime#NNNNNN 六位上限 999999）—— 停在原状态")
		return
	var event: ClCrimeEvent = ClCrimeEvent.from_dict({
		"instance_id": instance_id,
		"crime_id": crime_id,
		"tile_id": String(_state.get("player_tile", SkeletonGameState.WORLD_START_TILE)),
		"day": int(_state.get("current_day", 0)),
	})
	if event == null:
		push_error("SkeletonMain._on_crime_requested: 罪案 event 构造失败（crime_id='%s'？）—— 停在原状态" % [crime_id])
		return
	var deltas: Variant = ClCrimeLedger.commit(_state, event, _crime_defs)
	if deltas == null:
		push_error("SkeletonMain._on_crime_requested: ClCrimeLedger.commit 失败（见上方 push_error）—— 停在原状态")
		return
	var next: Variant = Reducer.apply(_state, deltas as Array)
	if next == null:
		push_error("SkeletonMain._on_crime_requested: Reducer 拒绝犯案 delta —— 停在原状态")
		return
	if not _commit_ordinary(next as Dictionary):
		return
	_goto_world()


## 下一个罪案实例 ID（codex#3 finding 1）：扫台账现有 crime#NNNNNN 的**最大编号 +1**（robust to 空洞/重复/
## 非升序——size+1 会撞既有 ID）。非 crime#/非串元素跳过（防御）。max+1 > 999999（六位上限）→ 返回 ""（台账满，
## 调用方停在原状态，不生成会被 ClCrimeEvent 格式门拒的 7 位 ID）。ClCrimeLedger.commit 另有台账内唯一性兜底。
static func _next_crime_instance_id(crimes: Array) -> String:
	var max_num: int = 0
	for c in crimes:
		if typeof(c) == TYPE_STRING and (c as String).begins_with("crime#"):
			var n: int = (c as String).substr(6).to_int()   # "crime#" 后 6 位数字
			if n > max_num:
				max_num = n
	var next_num: int = max_num + 1
	if next_num > 999999:
		return ""
	return "crime#%06d" % next_num


## 世界屏请求就地搜刮（L9a + SE2-M3）。流程：① 当前 tile 的 authored 掉表（若有）与正资源池是两条
## 独立来源；② `SkeletonGameState.scavenge` 可选掷 loot 流，并把掉物、资源池→货资、台账标记同批交
## Reducer（硬约束 #1，失败时游标与 state 原子回滚）；③ 仅 `committed=true` 时 `_persist`；④ 重建世界屏
## 并下推物品名 + 货资总份数的瞬态回执（行囊/货资/余材余额与冷却状态由屏从 state 同源读取）。
##
## **不推进日**（搜刮是当前日内的动作，同犯案；冷却靠「每 tile 每天一次」台账，见 SCAVENGED_KEY 的理由）、
## **不掷除 loot 外的流**；资源-only 路径连 loot 流也不实例化。无来源/冷却是静默 no-op；登记了却缺失的掉表
## 或 roll·grant·Reducer 失败则 fail-loud 停在原状态，仍回世界屏（不崩）。Town 分支刷新现有屏实例，
## 保留本次运行的 transient 坐标；其他世界屏仍按原路径重建。
func _on_scavenge_requested() -> void:
	if _reject_pending_rt_attempt("搜刮"):
		return
	if _reject_remote_hex_environment("搜刮"):
		return
	var tile_id: String = String(_state.get("player_tile", SkeletonGameState.WORLD_START_TILE))
	var table_id: String = SkeletonGameState.tile_loot_table_id(_state, tile_id)
	var table: LtLootTableDef = null
	if not table_id.is_empty() and not _loot_tables.has(table_id):
		push_error("SkeletonMain._on_scavenge_requested: 掉表 '%s' 不在 loot 目录（内容缺失/加载失败）—— 停在原状态" % [table_id])
		if _current_id == SkeletonScreen.TOWN:
			_refresh_town_after_scavenge("")
		elif _current_id == SkeletonScreen.ENCOUNTER:
			_goto_encounter("")
		else:
			_goto_world()
		return
	if not table_id.is_empty():
		table = _loot_tables[table_id]
	# table=null 是 M3 的资源-only 合法路径（乱葬岗/石佛崖）；无掉表也无资源时由结算层返回 committed=false。
	var working_rng := _working_world_rng()
	var result: Dictionary = SkeletonGameState.scavenge(_state, table, working_rng,
		BuildAdapter.load_catalogs(_state)["gear"] if _rich_build_enabled(_state) else {})
	var committed: bool = bool(result.get("committed", false))
	# 只有真的提交过才存盘/显示回执：绕过 disabled 的冷却/耗尽信号不是“一无所获”的一次搜刮。
	if committed:
		if not _commit_ordinary(result["state"], working_rng):
			return
	var receipt: Array = _loot_names(_item_defs, result["items"])
	var commodity_units: int = 0
	for commodity_id in (result.get("commodities", {}) as Dictionary):
		commodity_units += int((result["commodities"] as Dictionary)[commodity_id])
	if commodity_units > 0:
		receipt.append(String(SkeletonBattleLog.UI["commodity_found"]) % [commodity_units])
	if _current_id == SkeletonScreen.TOWN:
		_refresh_town_after_scavenge("搜得：" + ", ".join(receipt) if committed else "市场暂时没有新物资")
	elif _current_id == SkeletonScreen.ENCOUNTER:
		_goto_encounter("搜得：" + ", ".join(receipt) if committed else "此地今日已无可取之物")
	else:
		_goto_world(receipt, committed)


## 战后搜身（**Q-1**）：把这一场的战利品落进 `_state`，返回搜出来的 `[item.*]`（没掉 → 空数组）。
## 流程与 `_on_scavenge_requested` 逐行同构 —— ① `enc.*` → `battle_spoils_table_id` 解析出 `loot.*`；
## ② `_loot_tables` 查得 `LtLootTableDef`；③ `SkeletonGameState.battle_spoils` 掷骰（loot 流）+ grant，
## **全经 Reducer**（硬约束 #1）且**游标与 state 原子回滚**（见其函数头）。
##
## **没挂战利品表 = 静默返回空**，不 push_error（与搜刮一样把“未 authored 掉表”当正常形状）：
## 搜刮那颗按钮是玩家按下去的，按了没反应必须有人说话；而**绝大多数**世界战斗（boss/追捕/将来的新遭遇）
## 按设计就不掉东西，在这里报错等于每打一次 boss 就往 stderr 灌一条假警报。**「登记了但目录里查不到」
## 仍然报错** —— 那是内容缺失，与搜刮那侧同一类错。
##
## **不落盘、不路由**：两件事都归调用方（`_enter_world_battle` 尾部那一次 `_persist` 已经把 state 与
## 前进后的 loot 游标一并存下，同搜刮的「state 与游标必须同一时刻持久」纪律）。
func _take_spoils(state: Dictionary, rng: RngService,
		enc_id: String, result: String) -> Dictionary:
	var table_id: String = SkeletonGameState.battle_spoils_table_id(enc_id)
	if table_id.is_empty():
		return {"state": state, "items": []}
	if not _loot_tables.has(table_id):
		push_error("SkeletonMain._take_spoils: 战利品表 '%s'（enc '%s'）不在 loot 目录（内容缺失/加载失败）—— 不掉落" % [
			table_id, enc_id])
		return {"state": state, "items": []}
	var got: Dictionary = SkeletonGameState.battle_spoils(
		state, enc_id, result, _loot_tables[table_id], rng,
		BuildAdapter.load_catalogs(state)["gear"] if _rich_build_enabled(state) else {})
	return got


## `[item.*]` → `[display_name]`（供世界屏展示这次搜到了什么、供战斗屏展示这一场搜出了什么）。
## 查不到 def / def 无 display_name → 退回裸 ID
## （同 SkeletonBattleLog._label 的兜底哲学：宁可难看，也不让「搜到东西」这件事看不见；裸 ID 在中文里很扎眼，
## 缺内容不会被藏住）。**中文不在此处内联**——连接符与「搜得：」模板都在 SkeletonBattleLog 的 const 表（缺字门）。
static func _loot_names(item_defs: Dictionary, items: Array) -> Array:
	var out: Array = []
	for iid in items:
		out.append(_item_name(item_defs, String(iid)))
	return out


## 单个 `item.*` → 展示名（目录里查得到且有 display_name 就用它，否则退回裸 ID，见 `_loot_names` 的兜底哲学）。
## 搜刮回执 + L9b 行装面板共用（三处展示同一套兜底规则，不各写一遍）。
static func _item_name(item_defs: Dictionary, item_id: String) -> String:
	var descriptor := RichCatalog.describe_item(item_defs.get(item_id, null))
	if not descriptor.is_empty() and not String(descriptor["display_name"]).is_empty():
		return descriptor["display_name"]
	return item_id


## Canonical inventory owned-map → compact, deterministic journal rows. This is presentation-only:
## counts come straight from the existing inventory subtree, display names from the injected item
## catalogue, and zero-count tombstones are omitted through the same `_holds` predicate used by all
## executable item-choice projectors. The Town screen never loads item data or infers item rules.
static func _inventory_rows(state: Dictionary, item_defs: Dictionary) -> Array:
	var out: Array = []
	var owned: Dictionary = _inventory_counts(state)
	var ids: Array = owned.keys()
	ids.sort()
	for id in ids:
		var item_id := String(id)
		if not _holds(owned, item_id):
			continue
		out.append({
			"id": item_id,
			"display_name": _item_name(item_defs, item_id),
			"count": int(owned.get(item_id, 0)),
		})
	return out


## run-terminal 的统一二道闸。屏会把写入动作全部置灰，但信号可被直接发出；
## Main 必须在任何 ledger/reducer 调用之前拒绝，才能保证终局 StateHash 不动。
func _reject_run_terminal(action_name: String, keep_town: bool = false) -> bool:
	if _reject_pending_rt_attempt(action_name):
		return true
	if not SkeletonGameState.is_run_terminal(_state):
		return false
	push_error("SkeletonMain: 温饱已经触底，本局已终止，不能%s —— 停在原状态" % [action_name])
	if keep_town:
		_refresh_town_after_inventory()
	else:
		_goto_world()
	return true


## 世界屏请求装备某物（**L9b：让 loot 真的改变战斗的那一半** —— S1 之后 `equipped` 五槽仍永远全空、
## `augment` 恒 no-op，本入口把它补上）。**槽位不由屏指定**：一件物品装哪个槽是它自己的 `equip_slot`
## （闭集内容规则），Main 从目录里查出来交给 ledger，ledger 还会再校验一次「item.equip_slot == 目标 slot」。
## **状态只由 Reducer 改**（硬约束 #1）：`LtLootLedger.equip → Reducer.apply → _persist`，不直接写 state。
## **不推进日、不掷 RNG**（装备是当前日内的动作，ledger 全确定性算术）。
## 目录里查不到该 item（内容缺失/加载失败）→ push_error 停在原状态，仍回世界屏（不崩）。
func _on_equip_requested(item_id: String) -> void:
	var keep_town := _current is SkeletonQingheTownScreen
	if _reject_run_terminal("装备", keep_town):
		return
	if _rich_build_enabled(_state):
		_on_build_workspace_requested(_current)
		return
	if not _item_defs.has(item_id):
		push_error("SkeletonMain._on_equip_requested: item '%s' 不在物品目录（内容缺失/加载失败）—— 停在原状态" % [item_id])
		_refresh_after_inventory(keep_town, _inventory_navigation_snapshot())
		return
	var item: LtItemDef = _item_defs[item_id]
	_commit_inventory(LtLootLedger.equip(_state, item, item.equip_slot),
		"装备 '%s' 到槽 '%s'" % [item_id, item.equip_slot], keep_town)


## 世界屏请求卸下某槽（L9b）。同 `_on_equip_requested` 的纪律，只是不需要查目录（腾空一个槽不必知道
## 里面是什么——`LtLootLedger.unequip` 只认槽名，`op:set` 空串，规避 Reducer 无删键 op）。
func _on_unequip_requested(slot: String) -> void:
	var keep_town := _current is SkeletonQingheTownScreen
	if _reject_run_terminal("卸下装备", keep_town):
		return
	if _rich_build_enabled(_state):
		_on_build_workspace_requested(_current)
		return
	_commit_inventory(LtLootLedger.unequip(_state, slot), "卸下槽 '%s'" % [slot], keep_town)


## 把一批 inventory delta 落进 state 并存盘，然后重建世界屏（装备/卸下共用的结算尾巴）。
## **ledger 的三值语义逐条落地**：null = fail-loud（push_error、停在原状态）；`[]` = 合法退化
## （已装同物 / 槽已空）→ **不存盘**（state 一位没变，存盘只会白写一遍）；非空 → Reducer.apply + `_persist`。
## 装备/卸下/参悟仍回世界屏；Town 服药传 keep_town=true 时保留当前 Town 实例与瞬时坐标。
## 所有路径按下都必须有反应，哪怕反应是「面板原样重绘」。
func _commit_inventory(deltas: Variant, what: String, keep_town: bool = false) -> void:
	if _current is SkeletonQingheTownScreen:
		var town := _current as SkeletonQingheTownScreen
		if not town.is_inside_tree() or not town.is_visible_in_tree() or town.is_queued_for_deletion():
			return
	var navigation := _inventory_navigation_snapshot()
	if deltas == null:
		push_error("SkeletonMain: %s 失败（见上方 push_error）—— 停在原状态" % [what])
		_refresh_after_inventory(keep_town, navigation)
		return
	if (deltas as Array).is_empty():
		_refresh_after_inventory(keep_town, navigation)
		return
	var next: Variant = Reducer.apply(_state, deltas as Array)
	if next == null:
		push_error("SkeletonMain: Reducer 拒绝「%s」的 delta —— 停在原状态" % [what])
		_refresh_after_inventory(keep_town, navigation)
		return
	var candidate: Dictionary = (next as Dictionary).duplicate(true)
	if _world_rng != null:
		candidate[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(
			_world_rng.snapshot_cursors())
	if not SkeletonGameState.is_valid(candidate) or not _commit_ordinary(candidate):
		push_error("SkeletonMain: 存档失败，%s 原态与 RNG 不动" % [what])
		_refresh_after_inventory(keep_town, navigation)
		return
	_state = candidate
	_refresh_after_inventory(keep_town, navigation)


## 世界屏请求改练另一套 build（**S3：charter「换一套 build」的落点** —— 34 个 loadout 在库却一个都选不了，
## 本入口把它补上）。**状态只由 Reducer 改**（硬约束 #1）：经 `SkeletonGameState.set_loadout → Reducer.apply`，
## 不直接写 state。**不推进日、不掷 RNG**（改练是当前日内的动作，同装备/犯案）。
## 候选表外的 id → `set_loadout` fail-loud 返回原 state（本函数照常存盘 + 回世界屏，面板原样重绘）。
##
## **与追捕强制覆盖不冲突**：玩家选的 build 写进 `GameState.player.loadout_id`（常态 build），而
## `_enter_world_battle` 遇追捕遭遇时仍走 `_pursuit_player()` 换成 `PURSUIT_PLAYER_LOADOUT`（脱离 kit）——
## 后者是**战斗装配期的临场覆盖**、不回写 state，故「玩家改练了什么」与「被追时用什么打」互不影响
## （见 `PURSUIT_PLAYER_LOADOUT` 的注释；`test_skeleton_main` 有一条断言钉住这条交互）。
func _on_build_requested(loadout_id: String) -> void:
	if _reject_run_terminal("改练"):
		return
	if _rich_build_enabled(_state):
		_on_build_workspace_requested(_current)
		return
	if not _commit_ordinary(SkeletonGameState.set_loadout(_state, loadout_id)):
		return
	_goto_world()


## 世界屏请求参悟一本秘籍（**G1：charter「为了打 boss 去刷一个地点」的落点** —— `LtLootLedger.learn`
## 六棒前就实现好了，此前**全仓零调用点**，`learned_skills` 台账永远是空数组）。**状态只由 Reducer 改**
## （硬约束 #1）：`LtLootLedger.learn → Reducer.apply → _persist`，复用装备/卸下的结算尾巴 `_commit_inventory`
## （三值语义与「按了必有反应」的回世界屏纪律一模一样，不另写一份）。**不推进日、不掷 RNG**
## （参悟是当前日内的动作，ledger 全确定性算术）。
##
## **槽位/功法都不由屏指定**：一本秘籍教哪门功法是它自己的 `learn_skill_id`（内容规则），Main 从目录里
## 查出 def 交给 ledger，ledger 再校验品类是 manual、learn_skill_id 非空、该秘籍确在 owned 里。
## 目录里查不到该 item（内容缺失/加载失败）→ push_error 停在原状态，仍回世界屏（同 `_on_equip_requested`）。
##
## **参悟的后果**：`inventory.learned_skills` 多一门 → `SkeletonGameState.is_build_unlocked` 对应那套 build
## 转为可选（见 `BUILD_UNLOCK_SKILL`）→ 重建世界屏时「武学」区那个按钮从 disabled 变可按。
func _on_learn_requested(item_id: String) -> void:
	if _reject_run_terminal("参悟"):
		return
	if _rich_build_enabled(_state):
		_on_build_workspace_requested(_current)
		return
	if not _item_defs.has(item_id):
		push_error("SkeletonMain._on_learn_requested: item '%s' 不在物品目录（内容缺失/加载失败）—— 停在原状态" % [item_id])
		_goto_world()
		return
	var item: LtItemDef = _item_defs[item_id]
	_commit_inventory(LtLootLedger.learn(_state, item), "参悟秘籍 '%s'" % [item_id])


## One explicit eat action. The rendered row contributes only item_id: Main revalidates the live
## catalog/state, derives one inventory+effects batch, applies it once, validates the closed
## post-state and saves the private candidate before promoting state or receipt. This deliberately
## uses a dedicated closed receipt and input latch; the generic inventory transaction also saves
## before promotion. No day, RNG draw, buff, stock or durable receipt is introduced here.
func _on_consume_requested(item_id: String) -> void:
	if _reject_pending_rt_attempt("服用物品"):
		return
	if not is_inside_tree() or is_queued_for_deletion():
		return
	if _consume_pending:
		push_error("SkeletonMain._on_consume_requested: 服用请求仍在落账，拒绝重复触发")
		return
	var town_origin := _current_id == SkeletonScreen.TOWN and _current is SkeletonQingheTownScreen
	var world_origin := _current_id == SkeletonScreen.WORLD and _current is SkeletonWorldScreen
	var ledger_origin := (_current is LedgerExplorer or _current is CompanionExplorer) and _ledger_step.is_empty() and _companion_step.is_empty() and not is_instance_valid(_build_workspace)
	if not town_origin and not world_origin and not ledger_origin:
		push_error("SkeletonMain._on_consume_requested: 当前不是 Town/World live 屏，拒绝服用")
		return
	if not is_instance_valid(_current) or not _current.is_inside_tree() \
			or not _current.is_visible_in_tree() or _current.is_queued_for_deletion():
		return
	# Malformed catalog entries cannot safely feed the broader inventory/market projection.
	# Reject before the latch and retain the existing truthful screen and receipt.
	if _item_defs.has(item_id) and not _valid_consume_item(item_id, _item_defs[item_id]):
		return
	_consume_pending = true
	if SkeletonGameState.is_run_terminal(_state):
		push_error("SkeletonMain._on_consume_requested: 本局已终止，终局不可服用——停在原状态")
		_refresh_after_consume(town_origin)
		return
	if not _item_defs.has(item_id):
		push_error("SkeletonMain._on_consume_requested: item '%s' 不在物品目录（内容缺失/加载失败）—— 停在原状态" % [item_id])
		_refresh_after_consume(town_origin)
		return
	var item_v: Variant = _item_defs[item_id]
	var planned: Variant = _plan_consume_transaction(_state, item_id, item_v)
	if not planned is Dictionary:
		push_error("SkeletonMain._on_consume_requested: 服用 '%s' 规划失败——停在原状态" % [item_id])
		_refresh_after_consume(town_origin)
		return
	var committed: Variant = _commit_consume_transaction(_state, item_id, item_v, planned)
	if not committed is Dictionary:
		push_error("SkeletonMain._on_consume_requested: Reducer 拒绝或服用后置条件失败——停在原状态")
		_refresh_after_consume(town_origin)
		return
	var candidate: Dictionary = ((committed as Dictionary)["state"] as Dictionary).duplicate(true)
	if _world_rng != null:
		candidate[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(
			_world_rng.snapshot_cursors())
	if not SkeletonGameState.is_valid(candidate):
		push_error("SkeletonMain._on_consume_requested: 存盘候选态不合法")
		_refresh_after_consume(town_origin)
		return
	if not _commit_ordinary(candidate):
		push_error("SkeletonMain._on_consume_requested: 存盘失败，原态、RNG 与回执不动")
		_refresh_after_consume(town_origin)
		return
	_state = candidate
	var receipt: Dictionary = ((committed as Dictionary)["receipt"] as Dictionary).duplicate(true)
	receipt["post_state_hash"] = StateHash.of(candidate)
	_refresh_after_consume(town_origin, receipt)


static func _valid_consume_item(item_id: String, item_v: Variant) -> bool:
	if not item_v is LtItemDef:
		push_error("SkeletonMain._valid_consume_item: item '%s' 不是 LtItemDef" % [item_id])
		return false
	var item: LtItemDef = item_v
	if item.id != item_id:
		push_error("SkeletonMain._valid_consume_item: item key/id 不匹配（'%s' != '%s'）" % [
			item_id, item.id])
		return false
	if item.item_type != LtItemDef.CONSUMABLE_TYPE:
		push_error("SkeletonMain._valid_consume_item: item '%s' 不可服用（type='%s'）" % [
			item_id, item.item_type])
		return false
	if item.consume_effects.is_empty():
		push_error("SkeletonMain._valid_consume_item: item '%s' 没有可服用效果" % [item_id])
		return false
	for effect_key_v in item.consume_effects.keys():
		if typeof(effect_key_v) != TYPE_STRING:
			push_error("SkeletonMain._valid_consume_item: effect key must be a String")
			return false
		var effect_key := String(effect_key_v)
		var effect_v: Variant = item.consume_effects[effect_key_v]
		if effect_key not in ["hp", "satiety"] or typeof(effect_v) != TYPE_INT \
				or int(effect_v) < 1 or int(effect_v) > 40:
			push_error("SkeletonMain._valid_consume_item: item '%s' 效果 '%s' 非法" % [
				item_id, effect_key])
			return false
	return true


static func _consume_receipt_draft(state: Dictionary, item: LtItemDef) -> Dictionary:
	var owned_before := int((_inventory_counts(state) as Dictionary).get(item.id, 0))
	var hp_authored := int(item.consume_effects.get("hp", 0))
	var satiety_authored := int(item.consume_effects.get("satiety", 0))
	var hp_before := SkeletonGameState.player_hp(state)
	var hp_cap := SkeletonGameState.player_hp_max(state)
	var satiety_before := SkeletonGameState.satiety(state)
	var satiety_cap := SkeletonSurvivalTick.SATIETY_MAX
	var hp_waste := _heal_waste(state, hp_authored)
	var satiety_waste := _satiety_waste(state, satiety_authored)
	return {
		"schema_version": A26_CONSUME_RECEIPT_SCHEMA_VERSION,
		"consumer": A26_FOOD_CONSUMER,
		"kind": "consume",
		"item_id": item.id,
		"display_name": item.display_name if not item.display_name.is_empty() else item.id,
		"quantity": 1,
		"owned_before": owned_before,
		"owned_after": owned_before - 1,
		"hp_authored": hp_authored,
		"hp_before": hp_before,
		"hp_after": hp_before + hp_authored - hp_waste,
		"hp_cap": hp_cap,
		"hp_waste": hp_waste,
		"satiety_authored": satiety_authored,
		"satiety_before": satiety_before,
		"satiety_after": satiety_before + satiety_authored - satiety_waste,
		"satiety_cap": satiety_cap,
		"satiety_waste": satiety_waste,
		"pre_state_hash": StateHash.of(state),
	}


static func _plan_consume_transaction(state: Dictionary, item_id: String,
		item_v: Variant) -> Variant:
	if not _valid_consume_item(item_id, item_v):
		return null
	var item: LtItemDef = item_v
	if _rich_build_enabled(state):
		var rich_plan := SkeletonGameState.plan_consume_rich_item(state, item_id, BuildAdapter.load_catalogs(state)["gear"])
		if not bool(rich_plan.get("ok", false)):
			return null
		return {"rich_plan": rich_plan, "receipt": _consume_receipt_draft(state, item)}
	var deltas_v: Variant = consume_deltas(state, item)
	if not deltas_v is Array or (deltas_v as Array).is_empty():
		return null
	return {
		"deltas": (deltas_v as Array).duplicate(),
		"receipt": _consume_receipt_draft(state, item),
	}


static func _consume_expected_delta_dicts(item: LtItemDef, receipt: Dictionary) -> Array:
	var expected: Array = [{
		"target_path": WorldDelta.join_segments(["inventory", "owned", item.id]),
		"op": "add", "value": -1, "source_system": LtLootLedger.SOURCE_SYSTEM,
		"reason": "consume",
	}]
	if int(receipt["hp_after"]) != int(receipt["hp_before"]):
		expected.append({
			"target_path": "player.stats.hp", "op": "set", "value": int(receipt["hp_after"]),
			"source_system": SkeletonGameState.SOURCE, "reason": "consume_heal",
		})
	if int(receipt["satiety_after"]) != int(receipt["satiety_before"]):
		expected.append({
			"target_path": SkeletonGameState.SATIETY_KEY, "op": "set",
			"value": int(receipt["satiety_after"]),
			"source_system": SkeletonGameState.SOURCE, "reason": "consume_satiety",
		})
	return expected


static func _consume_postconditions_hold(before: Dictionary, after: Dictionary,
		receipt: Dictionary) -> bool:
	if not SkeletonGameState.is_valid(after) \
			or String(receipt.get("pre_state_hash", "")) != StateHash.of(before):
		return false
	var item_id := String(receipt["item_id"])
	var after_owned: Dictionary = _inventory_counts(after)
	if int(after_owned.get(item_id, -1)) != int(receipt["owned_after"]) \
			or SkeletonGameState.player_hp(after) != int(receipt["hp_after"]) \
			or SkeletonGameState.player_hp_max(after) != int(receipt["hp_cap"]) \
			or SkeletonGameState.satiety(after) != int(receipt["satiety_after"]) \
			or int(after.get(SkeletonGameState.COIN_KEY, -1)) \
				!= int(before.get(SkeletonGameState.COIN_KEY, -1)) \
			or int(after.get("current_day", -1)) != int(before.get("current_day", -1)) \
			or String(after.get("player_tile", "")) != String(before.get("player_tile", "")):
		return false
	# Restore only the declared consume paths in a private copy. Equality with the complete
	# pre-state proves Reducer changed no hidden field while keeping canonical state untouched.
	var restored := after.duplicate(true)
	((restored["inventory"] as Dictionary)["stack_counts" if _rich_build_enabled(before) else "owned"] as Dictionary)[item_id] = \
		int(receipt["owned_before"])
	((restored["player"] as Dictionary)["stats"] as Dictionary)["hp"] = \
		int(receipt["hp_before"])
	restored[SkeletonGameState.SATIETY_KEY] = int(receipt["satiety_before"])
	return restored == before


static func _commit_consume_transaction(state: Dictionary, item_id: String,
		item_v: Variant, planned: Variant) -> Variant:
	if not _valid_consume_item(item_id, item_v) or not planned is Dictionary:
		return null
	var plan: Dictionary = planned
	if _rich_build_enabled(state):
		if plan.size() != 2 or not plan.get("rich_plan") is Dictionary or not plan.get("receipt") is Dictionary:
			return null
		var actual := SkeletonGameState.plan_consume_rich_item(state, item_id, BuildAdapter.load_catalogs(state)["gear"])
		var receipt := _consume_receipt_draft(state, item_v as LtItemDef)
		if not bool(actual.get("ok", false)) or StateHash.of(plan["rich_plan"]) != StateHash.of(actual) \
				or plan["receipt"] != receipt or not _consume_postconditions_hold(state, actual["candidate_state"], receipt):
			return null
		return {"state": actual["candidate_state"], "receipt": receipt}
	if plan.size() != 2 or not plan.get("deltas", null) is Array \
			or not plan.get("receipt", null) is Dictionary:
		push_error("SkeletonMain._commit_consume_transaction: plan 形状非法")
		return null
	var item: LtItemDef = item_v
	var receipt: Dictionary = plan["receipt"]
	var canonical_receipt := _consume_receipt_draft(state, item)
	if receipt.size() != 19 or receipt != canonical_receipt:
		push_error("SkeletonMain._commit_consume_transaction: receipt draft stale/tampered")
		return null
	var deltas: Array = plan["deltas"]
	var expected := _consume_expected_delta_dicts(item, canonical_receipt)
	if deltas.size() != expected.size():
		push_error("SkeletonMain._commit_consume_transaction: delta count/order 非法")
		return null
	for i in expected.size():
		if not deltas[i] is WorldDelta \
				or (deltas[i] as WorldDelta).to_dict() != (expected[i] as Dictionary):
			push_error("SkeletonMain._commit_consume_transaction: delta %d stale/tampered" % [i])
			return null
	var next_v: Variant = Reducer.apply(state, deltas)
	if not next_v is Dictionary \
			or not _consume_postconditions_hold(state, next_v as Dictionary, canonical_receipt):
		return null
	return {"state": next_v, "receipt": canonical_receipt.duplicate(true)}


static func _consume_receipt_text(receipt: Dictionary) -> String:
	return String(SkeletonBattleLog.UI["consume_food_receipt"]) % [
		String(receipt.get("display_name", "")), int(receipt.get("quantity", 0)),
		int(receipt.get("owned_before", 0)), int(receipt.get("owned_after", 0)),
		int(receipt.get("hp_before", 0)), int(receipt.get("hp_after", 0)),
		int(receipt.get("hp_cap", 0)), int(receipt.get("hp_waste", 0)),
		int(receipt.get("satiety_before", 0)), int(receipt.get("satiety_after", 0)),
		int(receipt.get("satiety_cap", 0)), int(receipt.get("satiety_waste", 0)),
	]


## Main owns the transactional boundary for the zero-argument A He tea intent. It replans from
## the live snapshot, rejects stale/tampered plans, applies exactly one reducer batch, validates
## the declared post-state, persists the candidate while live state is still old, and promotes
## state/receipt only after SaveManager reports success. This path deliberately never calls
## `_persist`, whose in-place cursor merge would violate the live-state rejection guarantee.
func _on_a_he_tea_requested() -> void:
	if _reject_pending_rt_attempt("喝茶"):
		return
	if not (_current is SkeletonQingheTownScreen):
		return
	var town := _current as SkeletonQingheTownScreen
	if not town.is_inside_tree() or not town.is_visible_in_tree() or town.is_queued_for_deletion():
		return
	if not SkeletonGameState.resident_available_for_service(_state, "npc.qinghe.a_he"):
		_refresh_town_after_tea()
		return
	var planned: Variant = SkeletonGameState.plan_a_he_tea(_state)
	var committed: Variant = _commit_a_he_tea_plan(_state, planned)
	if not (committed is Dictionary):
		_refresh_town_after_tea()
		return
	var candidate: Dictionary = (committed as Dictionary)["state"].duplicate(true)
	if _world_rng != null:
		candidate[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(
			_world_rng.snapshot_cursors())
	if not SkeletonGameState.is_valid(candidate):
		push_error("SkeletonMain._on_a_he_tea_requested: 存盘候选态不合法")
		_refresh_town_after_tea()
		return
	if not _commit_ordinary(candidate):
		push_error("SkeletonMain._on_a_he_tea_requested: 存盘失败，原态与 RNG 不动")
		_refresh_town_after_tea()
		return
	_state = candidate
	var plan: Dictionary = (committed as Dictionary)["plan"]
	var receipt := String(SkeletonBattleLog.QINGHE_TOWN_TEXT["a_he_tea_receipt"]) % [
		int(plan["grain_before"]), int(plan["grain_after"]),
		int(plan["satiety_before"]), int(plan["satiety_after"]),
	]
	_refresh_town_after_tea(receipt)


static func _commit_a_he_tea_plan(state: Dictionary, planned: Variant) -> Variant:
	if not (planned is Dictionary):
		return null
	var canonical_v: Variant = SkeletonGameState.plan_a_he_tea(state)
	if not (canonical_v is Dictionary) or not _a_he_tea_plan_matches(
			planned as Dictionary, canonical_v as Dictionary):
		push_error("SkeletonMain._commit_a_he_tea_plan: stale/tampered plan")
		return null
	var plan: Dictionary = planned
	if String(plan["pre_state_hash"]) != StateHash.of(state):
		push_error("SkeletonMain._commit_a_he_tea_plan: pre_state_hash 不匹配")
		return null
	var next_v: Variant = Reducer.apply(state, plan["deltas"] as Array)
	if not (next_v is Dictionary) or not SkeletonGameState.is_valid(next_v):
		push_error("SkeletonMain._commit_a_he_tea_plan: Reducer/post validation 失败")
		return null
	var next: Dictionary = next_v
	var town: Dictionary = next[SkeletonGameState.QINGHE_TOWN_KEY]
	var commodities: Dictionary = next[SkeletonGameState.COMMODITIES_KEY]
	if int(commodities.get("grain", -1)) != int(plan["grain_after"]) \
			or int(next.get(SkeletonGameState.SATIETY_KEY, -1)) != int(plan["satiety_after"]) \
			or int(town.get(SkeletonGameState.A_HE_TEA_LAST_DAY_KEY, -2)) != int(plan["last_day_after"]):
		push_error("SkeletonMain._commit_a_he_tea_plan: postconditions 不匹配")
		return null
	return {"state": next, "plan": plan.duplicate(true), "post_state_hash": StateHash.of(next)}


static func _a_he_tea_plan_matches(actual: Dictionary, canonical: Dictionary) -> bool:
	var keys := [
		"pre_state_hash", "current_day", "grain_before", "grain_after",
		"satiety_before", "satiety_after", "last_day_before", "last_day_after", "deltas",
	]
	if actual.size() != keys.size() or canonical.size() != keys.size():
		return false
	for key in keys:
		if not actual.has(key) or not canonical.has(key):
			return false
		if key == "deltas":
			if not (actual[key] is Array) or not (canonical[key] is Array) \
					or (actual[key] as Array).size() != (canonical[key] as Array).size():
				return false
			for i in (canonical[key] as Array).size():
				var a: Variant = (actual[key] as Array)[i]
				var c: Variant = (canonical[key] as Array)[i]
				if not (a is WorldDelta) or not (c is WorldDelta) \
						or (a as WorldDelta).to_dict() != (c as WorldDelta).to_dict():
					return false
		elif not is_same(actual[key], canonical[key]):
			return false
	return true


## Exact zero-argument 四海客栈 short-rest transaction. Main rechecks the live
## local projection, replans canonical price/heal, applies one reducer batch, saves
## the candidate, then and only then promotes live state and the transient receipt.
func _on_qinghe_civil_sleep_requested() -> void:
	if _reject_pending_rt_attempt("住店睡眠") or _current_id != SkeletonScreen.TOWN:
		return
	var town := _current as SkeletonQingheTownScreen
	if town == null or not town.civil_sleep_context_allowed():
		return
	_civil_tick_phase = 0
	var plan := SkeletonGameState.plan_qinghe_civil_sleep(
		_state, QingheTownLayout.life_geometry(), _working_world_rng())
	if not bool(plan.get("ok", false)):
		_refresh_civil_projection()
		return
	if not _commit_civil_plan(plan):
		_set_civil_save_hold(true, plan)
		return
	_refresh_town_after_inn_rest(_qinghe_inn_rest_receipt)


func _on_qinghe_inn_rest_requested() -> void:
	if _reject_pending_rt_attempt("住店休息"):
		return
	if _qinghe_inn_rest_pending or current_screen_id() != SkeletonScreen.TOWN:
		return
	var town := _current as SkeletonQingheTownScreen
	if town == null or not town.housing_rest_context_allowed():
		return
	_qinghe_inn_rest_pending = true
	var planned: Variant = SkeletonGameState.plan_qinghe_inn_rest(_state)
	var committed: Variant = _commit_qinghe_inn_rest_plan(_state, planned)
	if not (committed is Dictionary):
		_qinghe_inn_rest_pending = false
		_refresh_town_after_inn_rest()
		return
	var candidate: Dictionary = (committed as Dictionary)["state"].duplicate(true)
	if _world_rng != null:
		candidate[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(
			_world_rng.snapshot_cursors())
	if not SkeletonGameState.is_valid(candidate):
		push_error("SkeletonMain._on_qinghe_inn_rest_requested: 存盘候选态不合法")
		_qinghe_inn_rest_pending = false
		_refresh_town_after_inn_rest()
		return
	if not _commit_ordinary(candidate):
		push_error("SkeletonMain._on_qinghe_inn_rest_requested: 存盘失败，原态与 RNG 不动")
		_qinghe_inn_rest_pending = false
		_refresh_town_after_inn_rest()
		return
	_state = candidate
	var plan: Dictionary = (committed as Dictionary)["plan"]
	var receipt := String(SkeletonBattleLog.QINGHE_TOWN_TEXT["qinghe_inn_rest_receipt"]) % [
		int(plan["coin_before"]), int(plan["coin_after"]),
		int(plan["hp_before"]), int(plan["hp_after"]),
	]
	_qinghe_inn_rest_pending = false
	_refresh_town_after_inn_rest(receipt)


static func _commit_qinghe_inn_rest_plan(state: Dictionary, planned: Variant) -> Variant:
	if not (planned is Dictionary):
		return null
	var canonical_v: Variant = SkeletonGameState.plan_qinghe_inn_rest(state)
	if not (canonical_v is Dictionary) or not _qinghe_inn_rest_plan_matches(
			planned as Dictionary, canonical_v as Dictionary):
		push_error("SkeletonMain._commit_qinghe_inn_rest_plan: stale/tampered plan")
		return null
	var plan: Dictionary = planned
	if String(plan["pre_state_hash"]) != StateHash.of(state):
		return null
	var next_v: Variant = Reducer.apply(state, plan["deltas"] as Array)
	if not (next_v is Dictionary) or not SkeletonGameState.is_valid(next_v):
		return null
	var next: Dictionary = next_v
	if int(next[SkeletonGameState.COIN_KEY]) != int(plan["coin_after"]) \
			or SkeletonGameState.player_hp(next) != int(plan["hp_after"]) \
			or SkeletonGameState.player_hp_max(next) != int(plan["hp_max"]) \
			or int(next["current_day"]) != int(plan["current_day"]):
		return null
	return {"state": next, "plan": plan.duplicate(true), "post_state_hash": StateHash.of(next)}


static func _qinghe_inn_rest_plan_matches(actual: Dictionary, canonical: Dictionary) -> bool:
	var keys := [
		"pre_state_hash", "current_day", "coin_before", "coin_after",
		"hp_before", "hp_after", "hp_max", "deltas",
	]
	if actual.size() != keys.size() or canonical.size() != keys.size():
		return false
	for key in keys:
		if not actual.has(key) or not canonical.has(key):
			return false
		if key == "deltas":
			if not (actual[key] is Array) or not (canonical[key] is Array) \
					or (actual[key] as Array).size() != (canonical[key] as Array).size():
				return false
			for i in (canonical[key] as Array).size():
				var a: Variant = (actual[key] as Array)[i]
				var c: Variant = (canonical[key] as Array)[i]
				if not (a is WorldDelta) or not (c is WorldDelta) \
						or (a as WorldDelta).to_dict() != (c as WorldDelta).to_dict():
					return false
		elif not is_same(actual[key], canonical[key]):
			return false
	return true


## Re-price from the latest canonical snapshot, then commit both asset legs in one reducer
## batch.  The screen never supplies price or quantity.  Receipt exists only after apply.
func _on_market_requested(side: String, item_id: String) -> void:
	if _reject_pending_rt_attempt("买卖"):
		return
	var town_screen := _current_id == SkeletonScreen.TOWN
	var town_origin := town_screen and _current is SkeletonQingheTownScreen
	if town_screen and (not town_origin \
			or side not in [SkeletonMarket.SIDE_BUY, SkeletonMarket.SIDE_SELL] \
			or not (_current as SkeletonQingheTownScreen).market_context_allowed()):
		push_error("SkeletonMain._on_market_requested: 清河镇买卖须在室外市场摊位近处")
		if town_origin:
			_refresh_after_market()
		return
	if _reject_run_terminal("交易", town_origin):
		return
	if not _item_defs.has(item_id):
		push_error("SkeletonMain._on_market_requested: item '%s' 不在物品目录 —— 停在原状态" % [item_id])
		_refresh_after_market()
		return
	var planned: Variant
	if side == SkeletonMarket.SIDE_LIQUIDATE:
		var crimes: Array = (_state.get("wanted", {}) as Dictionary).get("crimes", [])
		var instance_id: String = _next_crime_instance_id(crimes)
		if instance_id.is_empty():
			push_error("SkeletonMain._on_market_requested: 罪案台账已满，隐蔽出手不动")
			_refresh_after_market()
			return
		planned = SkeletonMarket.plan_liquidation(
			_state, item_id, instance_id, _crime_defs)
	else:
		planned = SkeletonMarket.plan(_state, item_id, side)
	if planned == null:
		_refresh_after_market()
		return
	var committed: Variant = _commit_liquidation_plan(_state, planned, _crime_defs) \
		if side == SkeletonMarket.SIDE_LIQUIDATE else _commit_market_plan(_state, planned)
	if committed == null:
		_refresh_after_market()
		return
	# Market settlement follows the same save-before-promote boundary as tea/rest:
	# compose the exact persisted candidate (including the current world-RNG cursor
	# snapshot) while live state and the last truthful receipt are still untouched.
	var candidate: Dictionary = ((committed as Dictionary)["state"] as Dictionary).duplicate(true)
	if _world_rng != null:
		candidate[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(
			_world_rng.snapshot_cursors())
	if not SkeletonGameState.is_valid(candidate):
		push_error("SkeletonMain._on_market_requested: 存盘候选态不合法")
		_refresh_after_market()
		return
	if not _commit_ordinary(candidate):
		push_error("SkeletonMain._on_market_requested: 存盘失败，原态、RNG 与回执不动")
		_refresh_after_market()
		return
	_state = candidate
	var receipt: Dictionary = (committed as Dictionary)["settlement"]
	receipt["display_name"] = _item_name(_item_defs, item_id)
	_refresh_after_market(receipt)


## Pure commit gate for a previously planned market batch.  Keeping `Reducer.apply` and
## settlement promotion in one function makes the failure boundary testable: if either asset
## leg is rejected, the result is null and no receipt draft escapes. `_on_market_requested`
## persists the returned candidate before promoting either live state or transient receipt.
static func _commit_market_plan(state: Dictionary, planned: Variant) -> Variant:
	if not (planned is Dictionary):
		push_error("SkeletonMain._commit_market_plan: plan 非对象 —— 停在原状态")
		return null
	var plan: Dictionary = planned
	var deltas_v: Variant = plan.get("deltas", null)
	var settlement_v: Variant = plan.get("settlement", null)
	if not (deltas_v is Array) or not (settlement_v is Dictionary):
		push_error("SkeletonMain._commit_market_plan: plan 缺少 deltas/settlement —— 停在原状态")
		return null
	var next: Variant = Reducer.apply(state, deltas_v as Array)
	if next == null or not SkeletonGameState.is_valid(next as Dictionary):
		push_error("SkeletonMain._commit_market_plan: Reducer 拒绝整笔交易 —— 停在原状态")
		return null
	return {"state": next, "settlement": (settlement_v as Dictionary).duplicate(true)}


## M6a post-apply gate.  The planner must supply the fixed 2+7 batch; Reducer sees all nine at
## once, and this function exposes neither its deep-copy result nor a receipt until the committed
## asset and crime identities are observable together in a valid canonical state.
static func _commit_liquidation_plan(state: Dictionary, planned: Variant,
		crime_defs: Dictionary) -> Variant:
	if not (planned is Dictionary):
		push_error("SkeletonMain._commit_liquidation_plan: plan 非对象")
		return null
	var plan: Dictionary = planned
	var deltas_v: Variant = plan.get("deltas", null)
	var settlement_v: Variant = plan.get("settlement", null)
	if not (deltas_v is Array) or (deltas_v as Array).size() != SkeletonMarket.LIQUIDATION_DELTA_COUNT \
			or not (settlement_v is Dictionary):
		push_error("SkeletonMain._commit_liquidation_plan: 必须是固定九条 delta 与 settlement")
		return null
	var settlement: Dictionary = settlement_v
	if String(settlement.get("side", "")) != SkeletonMarket.SIDE_LIQUIDATE \
			or String(settlement.get("crime_id", "")) != SkeletonMarket.LIQUIDATION_CRIME_ID \
			or String(settlement.get("pre_state_hash", "")) != StateHash.of(state):
		push_error("SkeletonMain._commit_liquidation_plan: settlement 身份非法")
		return null
	# Rebuild from the same canonical pre-state/catalog and require byte-for-byte delta and
	# settlement identity.  Count-only validation would accept nine reducer-valid but semantically
	# forged legs (for example, payment+append with wanted/heat/bounty no-ops).
	var canonical_v: Variant = SkeletonMarket.plan_liquidation(
		state, String(settlement.get("item_id", "")),
		String(settlement.get("crime_instance_id", "")), crime_defs)
	if not (canonical_v is Dictionary) \
			or not _liquidation_plan_matches(plan, canonical_v as Dictionary):
		push_error("SkeletonMain._commit_liquidation_plan: 九条 delta/settlement 不是 canonical plan")
		return null
	var next_v: Variant = Reducer.apply(state, deltas_v as Array)
	if next_v == null or not SkeletonGameState.is_valid(next_v as Dictionary):
		push_error("SkeletonMain._commit_liquidation_plan: Reducer 拒绝整笔资产+罪案结算")
		return null
	var next: Dictionary = next_v
	var item_id: String = String(settlement.get("item_id", ""))
	var crime_instance_id: String = String(settlement.get("crime_instance_id", ""))
	var before_owned: Dictionary = (state["inventory"] as Dictionary)["owned"]
	var after_owned: Dictionary = (next["inventory"] as Dictionary)["owned"]
	var crimes: Array = (next["wanted"] as Dictionary)["crimes"]
	if int(next[SkeletonGameState.COIN_KEY]) != int(settlement.get("coin_after", -1)) \
			or int(after_owned.get(item_id, 0)) != int(before_owned.get(item_id, 0)) - 1 \
			or crimes.is_empty() or String(crimes.back()) != crime_instance_id:
		push_error("SkeletonMain._commit_liquidation_plan: 九条结算的提交后身份不一致")
		return null
	var receipt: Dictionary = settlement.duplicate(true)
	var wanted: Dictionary = next["wanted"]
	var tile_id: String = String(next["player_tile"])
	var tile: Dictionary = ((next["world"] as Dictionary)["tiles"] as Dictionary)[tile_id]
	receipt["wanted_points_after"] = int(wanted["wanted_points"])
	receipt["wanted_tier_after"] = String(wanted["wanted_tier"])
	receipt["bounty_after"] = int(wanted["bounty"])
	receipt["law_heat_after"] = int(tile.get("law_heat", 0))
	return {"state": next, "settlement": receipt}


static func _liquidation_plan_matches(actual: Dictionary, canonical: Dictionary) -> bool:
	var actual_settlement: Variant = actual.get("settlement", null)
	var canonical_settlement: Variant = canonical.get("settlement", null)
	if not (actual_settlement is Dictionary) or not (canonical_settlement is Dictionary) \
			or actual_settlement != canonical_settlement:
		return false
	var actual_deltas_v: Variant = actual.get("deltas", null)
	var canonical_deltas_v: Variant = canonical.get("deltas", null)
	if not (actual_deltas_v is Array) or not (canonical_deltas_v is Array):
		return false
	var actual_deltas: Array = actual_deltas_v
	var canonical_deltas: Array = canonical_deltas_v
	if actual_deltas.size() != canonical_deltas.size():
		return false
	for i in canonical_deltas.size():
		if not (actual_deltas[i] is WorldDelta) or not (canonical_deltas[i] is WorldDelta) \
				or not (actual_deltas[i] as WorldDelta).equals(canonical_deltas[i] as WorldDelta):
			return false
	return true


## 服一瓶药要改的**一整批** WorldDelta：`LtLootLedger.consume` 产的「`owned` −1」+ 本 lab 按固定
## `hp→satiety` 顺序补的全部可推进效果（`SkeletonGameState.consume_effect_deltas`）。三值语义原样透传给 `_commit_inventory`：
## `null` = fail-loud（不是消耗品 / 没持有 / **所有 authored 效果维都已满**）· `[]` = 合法退化（无效果的消耗品，如毒药粉）·
## 非空 = 正常。**静态且纯**（只吃参数、不碰 `_state`/场景树），故可单测这一批的构成本身。
##
## **⚠ 两条必须在同一批里**（这是本函数存在的唯一理由，别把它拆回两次 `Reducer.apply`）：`Reducer.apply`
## 的原子性是**按批**的——任一条失败即整批放弃。拆成两批就多出两个半成功状态：**药没了血没回**
## （第二批被拒）或反过来。而这两个状态都「看着合法」（`is_valid` 不校验 hp 与 owned 的任何关系），
## 没有任何一环会对它们表态 —— 又一条静默失效走廊。
##
## **所有 authored 效果维都已满 → `null` 而不是 `[]`**：`[]` 是「合法退化」的语义（state 一位不该变，
## 且不该报错），而绕过 disabled 按钮白烧一瓶药是实打实的损失。mixed 药只要 hp/satiety 任一维能推进就放行。
## 这是第二道闸——按钮那侧已 disabled（`_consume_choices` 的 `usable`），但信号绕得过 disabled
## （同 `set_loadout` 对未解锁 build、`_on_boss_requested` 对不在 boss 格的处理）。
##
## **效果夹取归 skeleton**：`consume` 只产消耗那条，因为 hp/satiety 的落点与上限都属于 skeleton
## GameState（层次纪律，硬约束 ⑤；理由全文见 `SkeletonGameState.consume_effect_deltas`）。
static func consume_deltas(state: Dictionary, item_def: LtItemDef) -> Variant:
	if SkeletonGameState.is_run_terminal(state):
		push_error("SkeletonMain.consume_deltas: 温饱已经触底，本局已终止 —— 不扣库存、不应用恢复效果")
		return null
	if item_def == null:
		push_error("SkeletonMain.consume_deltas: item_def 不得为 null")
		return null
	var effect_deltas: Array = SkeletonGameState.consume_effect_deltas(state, item_def.consume_effects)
	if effect_deltas.is_empty() and not item_def.consume_effects.is_empty():
		var full_dimensions: PackedStringArray = []
		if item_def.consume_effects.has("hp"):
			full_dimensions.append("气血已满")
		if item_def.consume_effects.has("satiety"):
			full_dimensions.append("温饱已满")
		push_error("SkeletonMain.consume_deltas: %s，服用 '%s' 的全部效果都会浪费 —— 停在原状态" % [
			"且".join(full_dimensions), item_def.id])
		return null
	var deltas: Variant = LtLootLedger.consume(state, item_def)
	if deltas == null:
		return null                                       # consume 已 push_error（非消耗品 / 持有数 < 1）
	if (deltas as Array).is_empty():
		return deltas                                     # 无效果的消耗品 → 不产 delta、不白烧（ledger 定案）
	var out: Array = (deltas as Array).duplicate()
	out.append_array(effect_deltas)
	return out


## 世界屏请求**勉强起身**（**X6：气血归零的最小可逆占位语义的落点** —— 在此之前 hp 归 0 的玩家只有
## 两条路：喝药，或退回菜单重开一局，而「重开」在世界屏上按不到。X2 实测 29 条 run seed 里有 2 条是
## **一个动作都改不动**的真死局）。**状态只由 Reducer 改**（硬约束 #1）：经 `SkeletonGameState.rally`
## 的两条 delta（`player.hp_max` −`COLLAPSE_HP_MAX_COST` 与 `player.stats.hp` = `MIN_ACTION_HP`）
## **同一批** `Reducer.apply`。**不推进日、不掷 RNG**（起身是当前日内的动作，同改练/装备/服药——
## **推进日恰恰是这层语义唯一不许碰的东西**，见 `COLLAPSE_HP_MAX_COST` 那段的「天数 ✗」）。
##
## **照 `_on_build_requested` 逐行同构**（`rally` 自己就是第二道闸：还站得起来 / 上限折到底 → fail-loud
## 返回原 state 深拷贝，本函数照常存盘 + 回世界屏，面板原样重绘 —— 按了必有反应）。
func _on_rally_requested() -> void:
	if _reject_run_terminal("勉强起身"):
		return
	if not _ledger_step.is_empty() or not _companion_step.is_empty() or is_instance_valid(_build_workspace): return
	var ledger_origin := _current is LedgerExplorer or _current is CompanionExplorer
	if not _commit_ordinary(SkeletonGameState.rally(_state)):
		return
	if ledger_origin:
		_current.call("sync_world", _state)
		return
	_goto_world()


## 世界屏请求挑战常驻强敌（**S3：charter「打一个 boss」的落点**）。走的是**与出行遭遇完全同一条**装配/
## 路由/存盘路径（`_enter_world_battle`）——玩家当下 stats + 已选 build + 装备投影 + 「进入即定」推进存盘，
## 一条也不特殊。差别只在触发方式：出行遭遇是掷骰撞见，boss 是站对地方按按钮（确定性、可重试）。
## **不推进日、不掷世界 RNG**（挑战本身是当前日内的动作；战斗种子仍取 `next_seed`，同其它战斗）。
## 不在 boss 那格 → push_error 停在原状态回世界屏（按钮那侧已 disabled，这里是第二道闸，同搜刮冷却的处理）。
func _on_boss_requested() -> void:
	if _reject_pending_rt_attempt("挑战强敌"):
		return
	if _reject_remote_hex_environment("挑战强敌"):
		return
	if not SkeletonGameState.can_fight_boss(_state):
		push_error("SkeletonMain._on_boss_requested: 玩家不在 '%s'，无强敌可挑战 —— 停在原状态" % [SkeletonGameState.BOSS_TILE])
		_goto_world()
		return
	_enter_world_battle(SkeletonGameState.BOSS_ENC, BATTLE_ROLE_MAIN)


## 清河镇自愿切磋：零参数 signal 只表达意图，不携带可信地点。Main 在任何装配/resolve/reducer/save
## 之前同时重核 ① 当前 route 确为这一个 live Town 实例；② canonical state 合法且 player_tile 仍在
## 清河镇；③ 该实例此刻仍在街巷/室外、near-kind 仍是 rival、与对手距离严格 <58；④ can_act。
## 任一失败原地返回，不重建屏幕，因而也不把伪造 handler 调用变成一次坐标重置。成功仍复用既有
## `duel_rival` / `battle_context` / `advance_after_battle` 路径，不新增状态、计数、resolver 或 RNG。
func _on_rival_requested() -> void:
	if _reject_pending_rt_attempt("切磋"):
		return
	if _current_id != SkeletonScreen.TOWN or not _current is SkeletonQingheTownScreen:
		push_error("SkeletonMain._on_rival_requested: 当前不是清河镇 Town 屏，拒绝切磋")
		return
	if not SkeletonGameState.is_valid(_state) \
			or String(_state.get("player_tile", "")) != SkeletonGameState.WORLD_START_TILE:
		push_error("SkeletonMain._on_rival_requested: live GameState 非法或玩家不在清河镇，拒绝切磋")
		return
	var town := _current as SkeletonQingheTownScreen
	if not town.rival_context_allowed():
		push_error("SkeletonMain._on_rival_requested: 玩家不在清河镇对手的 live 互动范围，拒绝切磋")
		return
	if not SkeletonGameState.can_act(_state):
		push_error("SkeletonMain._on_rival_requested: 玩家力竭，拒绝切磋")
		return
	_enter_world_battle(MENU_ENCOUNTER, BATTLE_ROLE_RIVAL)


## World-map B01 action: revalidate the live world source and show only a
## read-only mapping inspection. The view receives route_ready=false, and its
## start signal is intentionally not connected to any battle path.
func _on_world_rival_preflight_requested() -> void:
	if _reject_pending_rt_attempt("查看切磋预检"):
		return
	if _current_id != SkeletonScreen.WORLD or not _current is SkeletonWorldScreen:
		push_error("SkeletonMain._on_world_rival_preflight_requested: 当前不是 live 世界屏")
		return
	if not SkeletonGameState.is_valid(_state) \
			or String(_state.get("player_tile", "")) != SkeletonGameState.WORLD_START_TILE \
			or _rival_offer(_state).is_empty():
		push_error("SkeletonMain._on_world_rival_preflight_requested: live GameState 不在清河镇或对手不可用")
		return
	if is_instance_valid(_world_sparring_preflight_view):
		return
	var source_setup: EncounterSetup = menu_battle_setup(_state, _item_defs)
	var inspection: Dictionary = WorldSparringPreflightAdapter.inspect_duel(
		_state, source_setup, _combat_libs, _item_defs)
	var view := WORLD_SPARRING_PREFLIGHT_VIEW.instantiate() as WorldSparringPreflightView
	if view == null:
		push_error("SkeletonMain._on_world_rival_preflight_requested: preflight view could not be instantiated")
		return
	view.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	view.z_index = 20
	_current.add_child(view)
	_world_sparring_preflight_view = view
	view.close_requested.connect(_on_world_rival_preflight_close_requested)
	view.present_inspection(inspection, false, "返回世界地图")


func _on_world_rival_preflight_close_requested() -> void:
	var view := _world_sparring_preflight_view
	_world_sparring_preflight_view = null
	if is_instance_valid(view):
		if view.get_parent() != null:
			view.get_parent().remove_child(view)
		view.queue_free()
	if _current_id == SkeletonScreen.WORLD and _current is SkeletonWorldScreen:
		(_current as SkeletonWorldScreen).focus_rival_preflight_button()


## Authored targeted violence at the public Qinghe training ground. Town emits
## no target/location payload; every durable fact is rebuilt and revalidated
## here before the single battle+crime transaction is planned.
func _on_qinghe_disturb_requested() -> void:
	if _reject_pending_rt_attempt("扰乱清河镇"):
		return
	if _current_id != SkeletonScreen.TOWN or not _current is SkeletonQingheTownScreen:
		push_error("SkeletonMain._on_qinghe_disturb_requested: 当前不是 live 清河镇 Town 屏")
		return
	if not SkeletonGameState.is_valid(_state) \
			or String(_state.get("player_tile", "")) != QingheTownLayout.TILE_ID \
			or SkeletonGameState.is_run_terminal(_state):
		push_error("SkeletonMain._on_qinghe_disturb_requested: GameState/tile/终局上下文非法")
		_release_qinghe_disturb_intent()
		return
	var town := _current as SkeletonQingheTownScreen
	if not town.rival_context_allowed():
		push_error("SkeletonMain._on_qinghe_disturb_requested: 不在校场对手严格 <58 的 live 互动范围")
		_release_qinghe_disturb_intent()
		return
	if not SkeletonGameState.can_act(_state):
		push_error("SkeletonMain._on_qinghe_disturb_requested: 玩家力竭")
		_release_qinghe_disturb_intent()
		return
	if not qinghe_disturb_available(_state):
		push_error("SkeletonMain._on_qinghe_disturb_requested: 对手已被击败")
		_release_qinghe_disturb_intent()
		return
	var setup := qinghe_disturb_battle_setup(_state, _item_defs)
	if setup == null:
		push_error("SkeletonMain._on_qinghe_disturb_requested: encounter 装配失败")
		_release_qinghe_disturb_intent()
		return
	var seed := SkeletonGameState.next_seed(_state)
	# This is the transaction's one and only resolve. The context, plan, commit
	# candidate and BattleScreen retain this exact report Dictionary.
	var ctx := battle_context(setup, seed, BATTLE_ROLE_QINGHE_DISTURB, SkeletonScreen.TOWN)
	var planned: Variant = _plan_qinghe_disturb(_state, ctx, _crime_defs)
	var committed: Variant = _commit_qinghe_disturb_plan(_state, planned, _crime_defs)
	if not committed is Dictionary:
		_release_qinghe_disturb_intent()
		return
	var candidate: Dictionary = (committed as Dictionary)["state"].duplicate(true)
	if _world_rng != null:
		candidate[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(
			_world_rng.snapshot_cursors())
	if not SkeletonGameState.is_valid(candidate):
		push_error("SkeletonMain._on_qinghe_disturb_requested: 存盘候选态非法")
		_release_qinghe_disturb_intent()
		return
	# Save-before-promote: neither the battle candidate nor the crime candidate
	# becomes live or visible if persistence fails.
	if not _commit_ordinary(candidate):
		push_error("SkeletonMain._on_qinghe_disturb_requested: 存盘失败，整笔交易未提升")
		_release_qinghe_disturb_intent()
		return
	_state = candidate
	_qinghe_disturb_receipt = ((committed as Dictionary)["receipt"] as Dictionary).duplicate(true)
	var committed_ctx: Dictionary = (committed as Dictionary)["battle_context"]
	goto(SkeletonScreen.BATTLE, committed_ctx)


func _release_qinghe_disturb_intent() -> void:
	var town := _current as SkeletonQingheTownScreen
	if town != null:
		town.release_disturb_intent()


static func qinghe_disturb_available(state: Dictionary) -> bool:
	return SkeletonGameState.is_valid(state) \
		and not SkeletonGameState.is_run_terminal(state) \
		and String(state.get("player_tile", "")) == QingheTownLayout.TILE_ID \
		and SkeletonGameState.can_act(state) \
		and SkeletonGameState.times_defeated(state, QINGHE_DISTURB_TARGET_ID) == 0


## The caller-owned catalog must still match the existing on-disk authority;
## a same-id replacement is not allowed to redefine assault for this seam.
static func _qinghe_assault_def(crime_defs: Dictionary) -> ClCrimeDef:
	var supplied_v: Variant = crime_defs.get(QINGHE_DISTURB_CRIME_ID, null)
	var canonical_defs := SkeletonGameState.load_crime_defs()
	var canonical_v: Variant = canonical_defs.get(QINGHE_DISTURB_CRIME_ID, null)
	if not supplied_v is ClCrimeDef or not canonical_v is ClCrimeDef \
			or (supplied_v as ClCrimeDef).id != QINGHE_DISTURB_CRIME_ID \
			or (canonical_v as ClCrimeDef).id != QINGHE_DISTURB_CRIME_ID \
			or StateHash.of((supplied_v as ClCrimeDef).to_dict()) \
				!= StateHash.of((canonical_v as ClCrimeDef).to_dict()):
		return null
	return supplied_v as ClCrimeDef


## Builds the sole internal transaction plan. witnessed=true is an authored
## fact of this public action, not a deduction from art, crowds or schedules.
static func _plan_qinghe_disturb(state: Dictionary, battle_ctx: Dictionary,
		crime_defs: Dictionary) -> Variant:
	if not qinghe_disturb_available(state):
		return null
	var crime_def := _qinghe_assault_def(crime_defs)
	if crime_def == null:
		push_error("SkeletonMain._plan_qinghe_disturb: crime.assault 定义缺失或被篡改")
		return null
	var crimes: Array = (state["wanted"] as Dictionary)["crimes"]
	var instance_id := _next_crime_instance_id(crimes)
	if instance_id.is_empty():
		push_error("SkeletonMain._plan_qinghe_disturb: 罪案台账已满")
		return null
	var report_v: Variant = battle_ctx.get("report", null)
	if not report_v is Dictionary:
		return null
	var report: Dictionary = report_v
	var seed := SkeletonGameState.next_seed(state)
	if not _valid_qinghe_disturb_battle_context(battle_ctx, report, seed):
		push_error("SkeletonMain._plan_qinghe_disturb: BattleReport/context 非法")
		return null
	return {
		"pre_state_hash": StateHash.of(state),
		"crime_instance_id": instance_id,
		"crime_id": QINGHE_DISTURB_CRIME_ID,
		"target_id": QINGHE_DISTURB_TARGET_ID,
		"intent": QINGHE_DISTURB_INTENT,
		"angry": true,
		"witnessed": true,
		"victim_faction": null,
		"wanted_delta": crime_def.wanted_delta,
		"crime_def_hash": StateHash.of(crime_def.to_dict()),
		"tile_id": QingheTownLayout.TILE_ID,
		"day": int(state["current_day"]),
		"encounter_id": QINGHE_DISTURB_ENCOUNTER,
		"battle_seed": seed,
		"setup_hash": StateHash.of(battle_ctx["setup"]),
		"report_hash": StateHash.of(report),
		"battle_context": battle_ctx,
	}


## Consumes one already-resolved plan: advance battle candidate once, create the
## existing typed CrimeEvent, call CrimeLedger exactly once on that unpromoted
## battle candidate, then apply its delta batch once. No save or live mutation.
static func _commit_qinghe_disturb_plan(state: Dictionary, planned: Variant,
		crime_defs: Dictionary) -> Variant:
	if not planned is Dictionary:
		return null
	var plan: Dictionary = planned
	var keys := [
		"pre_state_hash", "crime_instance_id", "crime_id", "target_id", "intent",
		"angry", "witnessed", "victim_faction", "wanted_delta", "crime_def_hash", "tile_id", "day",
		"encounter_id", "battle_seed", "setup_hash", "report_hash", "battle_context",
	]
	if plan.size() != keys.size():
		push_error("SkeletonMain._commit_qinghe_disturb_plan: plan 形状非法")
		return null
	for key in keys:
		if not plan.has(key):
			return null
	var crime_def := _qinghe_assault_def(crime_defs)
	if not SkeletonGameState.is_valid(state) or crime_def == null:
		push_error("SkeletonMain._commit_qinghe_disturb_plan: state/crime def 非法")
		return null
	var crimes: Array = (state["wanted"] as Dictionary)["crimes"]
	if String(plan["pre_state_hash"]) != StateHash.of(state) \
			or String(plan["crime_instance_id"]) != _next_crime_instance_id(crimes) \
			or String(plan["crime_id"]) != QINGHE_DISTURB_CRIME_ID \
			or String(plan["target_id"]) != QINGHE_DISTURB_TARGET_ID \
			or String(plan["intent"]) != QINGHE_DISTURB_INTENT \
			or typeof(plan["angry"]) != TYPE_BOOL or not bool(plan["angry"]) \
			or typeof(plan["witnessed"]) != TYPE_BOOL or not bool(plan["witnessed"]) \
			or plan["victim_faction"] != null \
			or typeof(plan["wanted_delta"]) != TYPE_INT \
			or int(plan["wanted_delta"]) != crime_def.wanted_delta \
			or String(plan["crime_def_hash"]) != StateHash.of(crime_def.to_dict()) \
			or String(plan["tile_id"]) != String(state["player_tile"]) \
			or String(plan["tile_id"]) != QingheTownLayout.TILE_ID \
			or typeof(plan["day"]) != TYPE_INT or int(plan["day"]) != int(state["current_day"]) \
			or String(plan["encounter_id"]) != QINGHE_DISTURB_ENCOUNTER \
			or typeof(plan["battle_seed"]) != TYPE_INT \
			or int(plan["battle_seed"]) != SkeletonGameState.next_seed(state) \
			or typeof(plan["setup_hash"]) != TYPE_STRING \
			or String(plan["setup_hash"]).is_empty():
		push_error("SkeletonMain._commit_qinghe_disturb_plan: stale/tampered plan")
		return null
	if not qinghe_disturb_available(state):
		push_error("SkeletonMain._commit_qinghe_disturb_plan: target unavailable")
		return null
	var ctx_v: Variant = plan["battle_context"]
	if not ctx_v is Dictionary:
		return null
	var ctx: Dictionary = ctx_v
	var report_v: Variant = ctx.get("report", null)
	if not report_v is Dictionary:
		return null
	var report: Dictionary = report_v
	# The report schema intentionally carries no full EncounterSetup fingerprint.
	# Preserve the exact trusted pair assembled by battle_context without a second
	# resolve: the private immediate transaction binds the complete setup snapshot
	# by hash, then validates report/arena semantics independently below.
	if not _valid_qinghe_disturb_battle_context(ctx, report, int(plan["battle_seed"])) \
			or String(plan["setup_hash"]) != StateHash.of(ctx["setup"]) \
			or String(plan["report_hash"]) != StateHash.of(report):
		push_error("SkeletonMain._commit_qinghe_disturb_plan: report/context 绑定失配")
		return null
	var battle_candidate := SkeletonGameState.advance_after_battle(state, report["outcome"] as Dictionary)
	if not SkeletonGameState.is_valid(battle_candidate) \
			or int(battle_candidate["battles_fought"]) != int(state["battles_fought"]) + 1 \
			or int(battle_candidate["next_seed"]) != int(state["next_seed"]) + 1:
		push_error("SkeletonMain._commit_qinghe_disturb_plan: battle candidate 未精确推进")
		return null
	var event := ClCrimeEvent.from_dict({
		"instance_id": String(plan["crime_instance_id"]),
		"crime_id": QINGHE_DISTURB_CRIME_ID,
		"tile_id": String(plan["tile_id"]),
		"day": int(plan["day"]),
		"witnessed": bool(plan["witnessed"]),
		"victim_faction": null,
		"wanted_delta": crime_def.wanted_delta,
	})
	if event == null or event.witnessed != true:
		push_error("SkeletonMain._commit_qinghe_disturb_plan: witnessed 必须为 true")
		return null
	var crime_deltas: Variant = ClCrimeLedger.commit(battle_candidate, event, crime_defs)
	if not crime_deltas is Array:
		push_error("SkeletonMain._commit_qinghe_disturb_plan: CrimeLedger 拒绝")
		return null
	var next_v: Variant = Reducer.apply(battle_candidate, crime_deltas as Array)
	if not next_v is Dictionary or not SkeletonGameState.is_valid(next_v):
		push_error("SkeletonMain._commit_qinghe_disturb_plan: Reducer 拒绝 crime batch")
		return null
	var next: Dictionary = next_v
	var wanted: Dictionary = next["wanted"]
	var before_wanted: Dictionary = battle_candidate["wanted"]
	var tile: Dictionary = ((next["world"] as Dictionary)["tiles"] as Dictionary)[QingheTownLayout.TILE_ID]
	var before_tile: Dictionary = ((battle_candidate["world"] as Dictionary)["tiles"] as Dictionary)[QingheTownLayout.TILE_ID]
	var six_doors := ClCrimeEvent.DEFAULT_VICTIM_FACTION
	var heat_map: Dictionary = wanted["heat_by_faction"]
	var before_heat_map: Dictionary = before_wanted["heat_by_faction"]
	if not (wanted["crimes"] as Array).has(String(plan["crime_instance_id"])) \
			or int(wanted["wanted_points"]) != int(before_wanted["wanted_points"]) + crime_def.wanted_delta \
			or int(tile["law_heat"]) != mini(ClCrimeLedger.LAW_HEAT_MAX,
				int(before_tile.get("law_heat", 0)) + crime_def.law_heat_delta) \
			or int(heat_map.get(six_doors, 0)) != int(before_heat_map.get(six_doors, 0)) + crime_def.wanted_delta:
		push_error("SkeletonMain._commit_qinghe_disturb_plan: crime postconditions 不匹配")
		return null
	var receipt: Dictionary = {}
	for key in ["pre_state_hash", "crime_instance_id", "target_id", "intent", "angry",
			"witnessed", "tile_id", "day", "encounter_id", "battle_seed", "report_hash"]:
		receipt[key] = plan[key]
	receipt["wanted_points_after"] = int(wanted["wanted_points"])
	receipt["wanted_tier_after"] = String(wanted["wanted_tier"])
	receipt["bounty_after"] = int(wanted["bounty"])
	receipt["law_heat_after"] = int(tile["law_heat"])
	receipt["six_doors_heat_after"] = int(heat_map.get(six_doors, 0))
	return {"state": next, "receipt": receipt, "battle_context": ctx}


static func _valid_qinghe_disturb_battle_context(ctx: Dictionary, report: Dictionary,
		expected_seed: int) -> bool:
	# 同上：镇内滋事也没有世界地点，故 `world_encounter_id` 必须是空串。
	if String(ctx.get("presentation_role", "")) != BATTLE_ROLE_QINGHE_DISTURB \
			or String(ctx.get("return_screen", "")) != SkeletonScreen.TOWN \
			or String(ctx.get("world_encounter_id", "x")).is_empty() == false \
			or not ctx.get("setup", null) is Dictionary:
		return false
	var setup := EncounterSetup.from_dict(ctx["setup"] as Dictionary)
	if setup == null or setup.id != QINGHE_DISTURB_ENCOUNTER \
			or setup.topology_id != QINGHE_DISTURB_TOPOLOGY:
		return false
	var report_keys := ["schema_version", "encounter_id", "topology_id", "seed", "result",
		"turns", "objective_result", "final_state_hash", "summary", "outcome", "events", "final_state"]
	if report.size() != report_keys.size():
		return false
	for key in report_keys:
		if not report.has(key):
			return false
	if typeof(report["schema_version"]) != TYPE_INT \
			or int(report["schema_version"]) != BattleSim.SPATIAL_REPORT_SCHEMA_VERSION \
			or String(report["encounter_id"]) != QINGHE_DISTURB_ENCOUNTER \
			or String(report["topology_id"]) != QINGHE_DISTURB_TOPOLOGY \
			or typeof(report["seed"]) != TYPE_INT or int(report["seed"]) != expected_seed \
			or not report["final_state"] is Dictionary \
			or String(report["final_state_hash"]) != StateHash.of(report["final_state"]):
		return false
	var arena := BattleAssembler.load_arena(setup.topology_id)
	if arena == null or arena.id != QINGHE_DISTURB_TOPOLOGY \
			or arena.schema_version != TacticalMapSpec.SCHEMA_VERSION \
			or SkeletonBattleReplay.project(report, arena) == null:
		return false
	if not _spatial_outcome_matches_setup(report, setup):
		return false
	var summary_v: Variant = report["summary"]
	if not summary_v is Dictionary:
		return false
	var summary: Dictionary = summary_v
	if String(summary.get("result", "")) != String(report["result"]) \
			or int(summary.get("turns", -1)) != int(report["turns"]) \
			or String(summary.get("objective_result", "")) != String(report["objective_result"]):
		return false
	var outcome_v: Variant = report["outcome"]
	if not outcome_v is Dictionary:
		return false
	var outcome: Dictionary = outcome_v
	if int(outcome.get("schema_version", -1)) != BattleSim.OUTCOME_SCHEMA_VERSION \
			or String(outcome.get("result", "")) != String(report["result"]) \
			or int(outcome.get("turns", -1)) != int(report["turns"]) \
			or String(outcome.get("objective_result", "")) != String(report["objective_result"]):
		return false
	var units_v: Variant = outcome.get("units", null)
	if not units_v is Array:
		return false
	var saw_target := false
	for unit_v in units_v as Array:
		if unit_v is Dictionary and String((unit_v as Dictionary).get("side", "")) == "enemy" \
				and String((unit_v as Dictionary).get("character_id", "")) == QINGHE_DISTURB_TARGET_ID:
			saw_target = true
			break
	return saw_target


# ---------- Qinghe ordinary resident violence: closed A-He + Shen pair ----------

static func _qinghe_resident_identity(target_id: String, environment: String) -> Dictionary:
	if environment != QINGHE_RESIDENT_ENVIRONMENT:
		return {}
	match target_id:
		QINGHE_RESIDENT_TARGET_ID:
			return {"name_key": "npc_a_he_name", "encounter_name_key": "a_he_assault_encounter_name",
				"encounter_id": QINGHE_RESIDENT_ENCOUNTER, "enemy_uid": "a_he",
				"encounter_path": QINGHE_RESIDENT_ENCOUNTER_PATH,
				"loadout_path": QINGHE_RESIDENT_LOADOUT_PATH, "cell": Vector2i(49, 10)}
		QINGHE_RESIDENT_SHEN_ID:
			return {"name_key": "npc_shen_shuoshu_name", "encounter_name_key": "shen_assault_encounter_name",
				"encounter_id": "encounter.qinghe.shen_shuoshu_teahouse_assault", "enemy_uid": "shen_shuoshu",
				"encounter_path": "res://labs/combat_lab/data/encounters/shen_shuoshu_teahouse_assault.json",
				"loadout_path": "res://labs/combat_lab/data/loadouts/shen_shuoshu.json", "cell": Vector2i(57, 12)}
	return {}

static func _qinghe_resident_mapping_key(target_id: String, environment: String) -> String:
	return "%s|%s" % [target_id, environment]


## Validate the whole closed catalog, including the unselected row.
static func _qinghe_resident_mapping(target_id: String, environment: String,
		mappings: Dictionary = QINGHE_RESIDENT_MAPPING) -> Dictionary:
	if mappings.size() != 2 or _qinghe_resident_identity(target_id, environment).is_empty():
		return {}
	for mapping_key in mappings:
		if typeof(mapping_key) != TYPE_STRING:
			return {}
	var keys := ["encounter_id", "crime_id", "witness_rule", "protected", "reason"]
	for admitted_target in QINGHE_RESIDENT_TARGETS:
		var key := _qinghe_resident_mapping_key(admitted_target, QINGHE_RESIDENT_ENVIRONMENT)
		var mapping_v: Variant = mappings.get(key, null)
		if not mapping_v is Dictionary:
			return {}
		var mapping: Dictionary = mapping_v
		if mapping.size() != keys.size() or not mapping.has_all(keys):
			return {}
		for field in ["encounter_id", "crime_id", "witness_rule", "reason"]:
			if typeof(mapping[field]) != TYPE_STRING:
				return {}
		if typeof(mapping["protected"]) != TYPE_BOOL or mapping["protected"] != false \
				or mapping["encounter_id"] != _qinghe_resident_identity(admitted_target,
					QINGHE_RESIDENT_ENVIRONMENT)["encounter_id"] \
				or mapping["crime_id"] != QINGHE_RESIDENT_CRIME_ID \
				or mapping["witness_rule"] != QINGHE_RESIDENT_WITNESS_RULE \
				or mapping["reason"] != "available":
			return {}
	return (mappings[_qinghe_resident_mapping_key(target_id, environment)] as Dictionary).duplicate(true)


static func qinghe_resident_violence_available(state: Dictionary,
		target_id: String, environment: String) -> bool:
	return SkeletonGameState.is_valid(state) \
		and not _qinghe_resident_mapping(target_id, environment).is_empty() \
		and String(state.get("player_tile", "")) == QingheTownLayout.TILE_ID \
		and not SkeletonGameState.is_run_terminal(state) \
		and SkeletonGameState.can_act(state) \
		and SkeletonGameState.qinghe_town_present_npc_ids(state).has(target_id) \
		and SkeletonGameState.times_defeated(state, target_id) == 0


## Public mapping seed contains no crime/witness/stats/report authority. Town
## combines it with live locality to obtain the exact read-only DTO.
static func qinghe_resident_violent_target_seeds(state: Dictionary,
		mappings: Dictionary = QINGHE_RESIDENT_MAPPING) -> Array:
	if not SkeletonGameState.is_valid(state) or _qinghe_resident_mapping(
			QINGHE_RESIDENT_TARGET_ID, QINGHE_RESIDENT_ENVIRONMENT, mappings).is_empty():
		return []
	var fingerprint := StateHash.of(state)
	var seeds: Array = []
	for target_id in QINGHE_RESIDENT_TARGETS:
		var identity := _qinghe_resident_identity(target_id, QINGHE_RESIDENT_ENVIRONMENT)
		var reason := "available"
		if String(state["player_tile"]) != QingheTownLayout.TILE_ID:
			reason = "wrong_tile"
		elif SkeletonGameState.is_run_terminal(state) or not SkeletonGameState.can_act(state):
			reason = "cannot_act"
		elif not SkeletonGameState.qinghe_town_present_npc_ids(state).has(target_id):
			reason = "absent"
		elif SkeletonGameState.times_defeated(state, target_id) > 0:
			reason = "defeated"
		seeds.append({"target_id": target_id,
			"display_name": String(SkeletonBattleLog.QINGHE_TOWN_TEXT[identity["name_key"]]),
			"environment_key": QINGHE_RESIDENT_ENVIRONMENT,
			"encounter_id": String(identity["encounter_id"]), "protected": false,
			"state_allowed": reason == "available", "state_reason": reason,
			"pre_state_hash": fingerprint})
	return seeds


static func qinghe_resident_violent_target_projection(state: Dictionary,
		locality: Dictionary, target_id: String, environment: String,
		mappings: Dictionary = QINGHE_RESIDENT_MAPPING) -> Dictionary:
	if _qinghe_resident_mapping(target_id, environment, mappings).is_empty() \
			or not CivilLifeProjection.at_legacy_anchor(state, target_id):
		return {}
	for seed in qinghe_resident_violent_target_seeds(state, mappings):
		if (seed as Dictionary)["target_id"] == target_id:
			return QingheTownLayout.violent_target_projection(seed as Dictionary, state, locality)
	return {}


static func _valid_qinghe_resident_locality(locality: Dictionary,
		target_id: String, environment: String) -> bool:
	var identity := _qinghe_resident_identity(target_id, environment)
	if identity.is_empty():
		return false
	if locality.size() != QingheTownLayout.VIOLENT_LOCALITY_KEYS.size():
		return false
	for key in QingheTownLayout.VIOLENT_LOCALITY_KEYS:
		if not locality.has(key):
			return false
	if typeof(locality["target_id"]) != TYPE_STRING or locality["target_id"] != target_id \
			or typeof(locality["site"]) != TYPE_STRING or typeof(locality["floor"]) != TYPE_STRING \
			or String(locality.get("site", "")) != QingheTownLayout.EAST_TEAHOUSE_ID \
			or String(locality.get("floor", "")) != QingheTownLayout.FLOOR_1 \
			or typeof(locality.get("visible")) != TYPE_BOOL or not bool(locality["visible"]) \
			or typeof(locality.get("same_floor")) != TYPE_BOOL or not bool(locality["same_floor"]) \
			or typeof(locality.get("focused")) != TYPE_BOOL or not bool(locality["focused"]) \
			or typeof(locality.get("in_range")) != TYPE_BOOL or not bool(locality["in_range"]) \
			or typeof(locality.get("reachable")) != TYPE_BOOL or not bool(locality["reachable"]) \
			or not locality.get("player_position") is Vector2 \
			or not locality.get("target_position") is Vector2 \
			or not locality.get("player_cell") is Vector2i \
			or not locality.get("target_cell") is Vector2i:
		return false
	var player_position: Vector2 = locality["player_position"]
	var target_position: Vector2 = locality["target_position"]
	var player_cell: Vector2i = locality["player_cell"]
	var target_cell: Vector2i = locality["target_cell"]
	var authored := QingheTownLayout.npc(target_id)
	return not authored.is_empty() \
		and player_position.is_finite() and target_position.is_finite() \
		and target_cell == identity["cell"] \
		and target_cell == authored.get("cell", Vector2i(-1, -1)) \
		and target_position == QingheTownLayout.npc_position(authored) \
		and player_cell == QingheTownLayout.pixel_cell(player_position) \
		and player_position.distance_to(target_position) < 52.0 \
		and QingheTownLayout.environment_key(String(locality["site"]), String(locality["floor"])) \
			== environment \
		and QingheTownLayout.is_reachable(player_cell, target_cell,
			String(locality["site"]), String(locality["floor"]))


static func _expected_qinghe_resident_template(target_id: String, environment: String) -> EncounterSetup:
	var identity := _qinghe_resident_identity(target_id, environment)
	if identity.is_empty():
		return null
	return EncounterSetup.from_dict({
		"schema_version": 1,
		"id": identity["encounter_id"],
		"display_name": String(SkeletonBattleLog.QINGHE_TOWN_TEXT[
			identity["encounter_name_key"]]),
		"topology_id": QINGHE_RESIDENT_TOPOLOGY,
		"objective": "defeat",
		"doctrine": "",
		"sweep_allowed": false,
		"intel_level": 3,
		"units": [
			{"id": "player", "side": "player", "zone": "teahouse_west", "cell": [0, 2],
				"character": {"id": "npc.qinghe.chen_yu", "display_name": String(
					SkeletonBattleLog.QINGHE_TOWN_TEXT["player_name"]),
					"stats": {"hp": 120, "inner": 60, "attack": 24, "defense": 12,
						"speed": 14, "evasion": 8}},
				"loadout_id": "npc.qinghe.chen_yu", "qi_regen": 6},
			{"id": identity["enemy_uid"], "side": "enemy", "zone": "teahouse_east", "cell": [4, 2],
				"character": {"id": target_id, "display_name": String(
					SkeletonBattleLog.QINGHE_TOWN_TEXT[identity["name_key"]]),
					"stats": {"hp": 72, "inner": 0, "attack": 7, "defense": 4,
						"speed": 10, "evasion": 4}},
				"loadout_id": target_id, "qi_regen": 0},
		],
	})


static func _qinghe_resident_content_valid(target_id: String, environment: String) -> bool:
	var identity := _qinghe_resident_identity(target_id, environment)
	if identity.is_empty() or not FileAccess.file_exists(String(identity["encounter_path"])) \
			or not FileAccess.file_exists(String(identity["loadout_path"])):
		return false
	var expected_template := _expected_qinghe_resident_template(target_id, environment)
	var template := EncounterSetup.from_json_string(
		FileAccess.get_file_as_string(String(identity["encounter_path"])))
	if expected_template == null or template == null \
			or template.to_dict() != expected_template.to_dict():
		return false
	var expected_arena := TacticalMapSpec.from_dict(
		QingheTownLayout.east_teahouse_floor_1_arena_projection())
	var arena := BattleAssembler.load_arena(QINGHE_RESIDENT_TOPOLOGY)
	if expected_arena == null or arena == null or arena.to_dict() != expected_arena.to_dict():
		return false
	var libs := BattleAssembler.load_libs()
	var loadouts_v: Variant = libs.get("loadouts", null)
	if not loadouts_v is Dictionary:
		return false
	var loadout_v: Variant = (loadouts_v as Dictionary).get(target_id, null)
	if typeof(loadout_v) != TYPE_OBJECT or not (loadout_v as Object).has_method("to_dict"):
		return false
	var loadout_dict_v: Variant = (loadout_v as Object).call("to_dict")
	return loadout_dict_v is Dictionary and loadout_dict_v == {
		"schema_version": 1,
		"character_id": target_id,
		"grade": "normal",
		"stance": "kill",
		"passive_id": "",
		"lightness_id": "",
		"slots": [],
	}


static func qinghe_resident_battle_setup(state: Dictionary,
		item_defs: Dictionary, target_id: String, environment: String) -> EncounterSetup:
	if not qinghe_resident_violence_available(state, target_id, environment) \
			or not _qinghe_resident_content_valid(target_id, environment):
		push_error("SkeletonMain.qinghe_resident_battle_setup: state/content unavailable")
		return null
	var template := EncounterSetup.from_json_string(
		FileAccess.get_file_as_string(String(_qinghe_resident_identity(target_id, environment)["encounter_path"])))
	var expected_template := _expected_qinghe_resident_template(target_id, environment)
	if template == null or expected_template == null:
		return null
	var player_v: Variant = state.get("player", null)
	if not player_v is Dictionary:
		return null
	var setup := _assemble_player_source(state, player_v, template, item_defs)
	var expected_setup := _assemble_player_source(state, player_v, expected_template, item_defs)
	if setup == null or expected_setup == null or setup.to_dict() != expected_setup.to_dict():
		push_error("SkeletonMain.qinghe_resident_battle_setup: setup projection drift")
		return null
	var arena := BattleAssembler.load_arena(QINGHE_RESIDENT_TOPOLOGY)
	if arena == null or not BattleAssembler.assemble(setup, arena) is Dictionary:
		push_error("SkeletonMain.qinghe_resident_battle_setup: spatial setup invalid")
		return null
	return setup


static func _qinghe_resident_witnessed(witness_rule: String,
		projection: Dictionary, target_id: String, environment: String) -> bool:
	var identity := _qinghe_resident_identity(target_id, environment)
	if identity.is_empty() or projection.size() != QingheTownLayout.VIOLENT_TARGET_DTO_KEYS.size() \
			or not projection.has_all(Array(QingheTownLayout.VIOLENT_TARGET_DTO_KEYS)):
		return false
	for field in ["target_id", "display_name", "environment_key", "encounter_id", "reason", "binding"]:
		if typeof(projection[field]) != TYPE_STRING:
			return false
	for field in ["visible", "same_floor", "reachable", "protected", "allowed"]:
		if typeof(projection[field]) != TYPE_BOOL:
			return false
	if projection["display_name"] != SkeletonBattleLog.QINGHE_TOWN_TEXT[identity["name_key"]] \
			or projection["encounter_id"] != identity["encounter_id"]:
		return false
	return witness_rule == QINGHE_RESIDENT_WITNESS_RULE \
		and not _qinghe_resident_mapping(target_id, environment).is_empty() \
		and projection.size() == QingheTownLayout.VIOLENT_TARGET_DTO_KEYS.size() \
		and String(projection.get("target_id", "")) == target_id \
		and String(projection.get("environment_key", "")) == environment \
		and bool(projection.get("visible", false)) \
		and bool(projection.get("same_floor", false)) \
		and bool(projection.get("reachable", false)) \
		and not bool(projection.get("protected", true)) \
		and bool(projection.get("allowed", false)) \
		and String(projection.get("reason", "")) == "available"


func _on_qinghe_resident_violent_requested(target_id: String, binding: String) -> void:
	if _reject_pending_rt_attempt("袭击清河镇居民"):
		return
	if _qinghe_resident_violence_pending:
		push_error("SkeletonMain._on_qinghe_resident_violent_requested: transaction pending")
		return
	if _current_id != SkeletonScreen.TOWN or not _current is SkeletonQingheTownScreen:
		push_error("SkeletonMain._on_qinghe_resident_violent_requested: wrong screen")
		return
	var town := _current as SkeletonQingheTownScreen
	if (not QINGHE_RESIDENT_TARGETS.has(target_id) and not LocalResidentCatalog.NPC_IDS.has(target_id)) or binding.is_empty() \
			or not SkeletonGameState.is_valid(_state) \
			or String(_state.get("player_tile", "")) != QingheTownLayout.TILE_ID \
			or not SkeletonGameState.can_act(_state) \
			or SkeletonGameState.is_run_terminal(_state):
		push_error("SkeletonMain._on_qinghe_resident_violent_requested: malformed/unavailable intent")
		_release_qinghe_resident_violence_intent()
		return
	var locality := town.violent_locality(target_id)
	if LocalResidentCatalog.NPC_IDS.has(target_id) and _state.has(SkeletonGameState.MARTIAL_BUILD_KEY) \
			and _state.get(SkeletonGameState.QINGHE_TOWN_KEY, {}).has("life"):
		_begin_civilian_from_town(town, target_id, binding)
		return
	if not CivilLifeProjection.at_legacy_anchor(_state, target_id):
		_release_qinghe_resident_violence_intent()
		return
	var environment := QingheTownLayout.environment_key(
		String(locality.get("site", "")), String(locality.get("floor", "")))
	if not _valid_qinghe_resident_locality(locality, target_id, environment):
		push_error("SkeletonMain._on_qinghe_resident_violent_requested: live locality rejected")
		_release_qinghe_resident_violence_intent()
		return
	var projection := qinghe_resident_violent_target_projection(_state, locality, target_id, environment)
	var screen_projection := town.violent_target_dto(target_id)
	var mapping := _qinghe_resident_mapping(target_id, environment)
	if mapping.is_empty() or projection.is_empty() or projection != screen_projection \
			or not bool(projection.get("allowed", false)) \
			or String(projection.get("binding", "")) != binding \
			or not qinghe_resident_violence_available(_state, target_id, environment) \
			or not _qinghe_resident_witnessed(String(mapping.get("witness_rule", "")),
				projection, target_id, environment):
		push_error("SkeletonMain._on_qinghe_resident_violent_requested: mapping/binding/presence rejected")
		_release_qinghe_resident_violence_intent()
		return
	if not town.has_pending_violent_intent(target_id, binding):
		push_error("SkeletonMain._on_qinghe_resident_violent_requested: second-stage authorization rejected")
		_release_qinghe_resident_violence_intent()
		return
	_qinghe_resident_violence_pending = true
	var setup := qinghe_resident_battle_setup(_state, _item_defs, target_id, environment)
	if setup == null:
		push_error("SkeletonMain._on_qinghe_resident_violent_requested: content/setup rejected")
		_release_qinghe_resident_violence_intent()
		return
	var seed := SkeletonGameState.next_seed(_state)
	# The only resolve for this transaction. Settlement and BattleScreen retain
	# this exact context/report pair; no consumer recomputes the fight.
	var ctx := battle_context(
		setup, seed, BATTLE_ROLE_QINGHE_RESIDENT_VIOLENCE, SkeletonScreen.TOWN)
	var planned: Variant = _plan_qinghe_resident_violence(
		_state, projection, ctx, _crime_defs, _item_defs, target_id, environment)
	var committed: Variant = _commit_qinghe_resident_violence_plan(
		_state, planned, _crime_defs, _item_defs, target_id, environment)
	if not committed is Dictionary:
		_release_qinghe_resident_violence_intent()
		return
	var candidate: Dictionary = (committed as Dictionary)["state"].duplicate(true)
	if _world_rng != null:
		candidate[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(
			_world_rng.snapshot_cursors())
	if not SkeletonGameState.is_valid(candidate):
		push_error("SkeletonMain._on_qinghe_resident_violent_requested: candidate invalid")
		_release_qinghe_resident_violence_intent()
		return
	if not _commit_ordinary(candidate):
		push_error("SkeletonMain._on_qinghe_resident_violent_requested: save failed")
		_release_qinghe_resident_violence_intent()
		return
	_state = candidate
	_qinghe_resident_violence_receipt = (
		(committed as Dictionary)["receipt"] as Dictionary).duplicate(true)
	_qinghe_resident_violence_pending = false
	goto(SkeletonScreen.BATTLE, (committed as Dictionary)["battle_context"] as Dictionary)


func _release_qinghe_resident_violence_intent() -> void:
	_qinghe_resident_violence_pending = false
	var town := _current as SkeletonQingheTownScreen
	if town != null:
		town.release_violent_intent()


static func _plan_qinghe_resident_violence(state: Dictionary, projection: Dictionary,
		battle_ctx: Dictionary, crime_defs: Dictionary, item_defs: Dictionary,
		target_id: String, environment: String) -> Variant:
	if not qinghe_resident_violence_available(state, target_id, environment):
		return null
	var mapping := _qinghe_resident_mapping(target_id, environment)
	var crime_def := _qinghe_assault_def(crime_defs)
	if mapping.is_empty() or crime_def == null \
			or not _qinghe_resident_witnessed(String(mapping["witness_rule"]), projection, target_id, environment) \
			or projection.get("binding") != QingheTownLayout.violent_target_binding(target_id,
				environment, String(mapping["encounter_id"]), String(state["player_tile"]),
				QingheTownLayout.EAST_TEAHOUSE_ID, QingheTownLayout.FLOOR_1,
				int(state["current_day"]), true, "available", StateHash.of(state)):
		push_error("SkeletonMain._plan_qinghe_resident_violence: mapping/crime/witness rejected")
		return null
	var instance_id := _next_crime_instance_id((state["wanted"] as Dictionary)["crimes"])
	if instance_id.is_empty():
		return null
	var report_v: Variant = battle_ctx.get("report", null)
	var expected_setup := qinghe_resident_battle_setup(state, item_defs, target_id, environment)
	if not report_v is Dictionary or expected_setup == null \
			or not _valid_qinghe_resident_battle_context(
				battle_ctx, report_v as Dictionary, SkeletonGameState.next_seed(state),
				expected_setup, target_id, environment):
		push_error("SkeletonMain._plan_qinghe_resident_violence: battle context rejected")
		return null
	var report := report_v as Dictionary
	return {
		"pre_state_hash": StateHash.of(state),
		"crime_instance_id": instance_id,
		"target_id": target_id,
		"intent": QINGHE_RESIDENT_INTENT,
		"angry": true,
		"witnessed": true,
		"witness_rule": QINGHE_RESIDENT_WITNESS_RULE,
		"crime_id": QINGHE_RESIDENT_CRIME_ID,
		"crime_def_hash": StateHash.of(crime_def.to_dict()),
		"tile_id": QingheTownLayout.TILE_ID,
		"site": QingheTownLayout.EAST_TEAHOUSE_ID,
		"floor": QingheTownLayout.FLOOR_1,
		"day": int(state["current_day"]),
		"encounter_id": String(mapping["encounter_id"]),
		"battle_seed": SkeletonGameState.next_seed(state),
		"setup_hash": StateHash.of(battle_ctx["setup"]),
		"report_hash": StateHash.of(report),
		"battle_context": battle_ctx,
	}


static func _commit_qinghe_resident_violence_plan(state: Dictionary, planned: Variant,
		crime_defs: Dictionary, item_defs: Dictionary, target_id: String, environment: String) -> Variant:
	if not planned is Dictionary:
		return null
	var plan := planned as Dictionary
	var keys := ["pre_state_hash", "crime_instance_id", "target_id", "intent", "angry",
		"witnessed", "witness_rule", "crime_id", "crime_def_hash", "tile_id", "site",
		"floor", "day", "encounter_id", "battle_seed", "setup_hash", "report_hash",
		"battle_context"]
	if plan.size() != keys.size():
		push_error("SkeletonMain._commit_qinghe_resident_violence_plan: malformed plan")
		return null
	for key in keys:
		if not plan.has(key):
			return null
	for field in ["pre_state_hash", "crime_instance_id", "target_id", "intent", "witness_rule",
			"crime_id", "crime_def_hash", "tile_id", "site", "floor", "encounter_id", "setup_hash", "report_hash"]:
		if typeof(plan[field]) != TYPE_STRING:
			push_error("SkeletonMain._commit_qinghe_resident_violence_plan: stale/tampered plan")
			return null
	if not SkeletonGameState.is_valid(state):
		push_error("SkeletonMain._commit_qinghe_resident_violence_plan: stale/tampered plan")
		return null
	var crime_def := _qinghe_assault_def(crime_defs)
	var identity := _qinghe_resident_identity(target_id, environment)
	var next_identity := _next_crime_instance_id((state.get("wanted", {}) as Dictionary).get("crimes", [])) \
		if state.get("wanted", null) is Dictionary else ""
	if not SkeletonGameState.is_valid(state) or crime_def == null or identity.is_empty() \
			or String(plan["pre_state_hash"]) != StateHash.of(state) \
			or String(plan["crime_instance_id"]) != next_identity \
			or String(plan["target_id"]) != target_id \
			or String(plan["intent"]) != QINGHE_RESIDENT_INTENT \
			or typeof(plan["angry"]) != TYPE_BOOL or not bool(plan["angry"]) \
			or typeof(plan["witnessed"]) != TYPE_BOOL or not bool(plan["witnessed"]) \
			or String(plan["witness_rule"]) != QINGHE_RESIDENT_WITNESS_RULE \
			or String(plan["crime_id"]) != QINGHE_RESIDENT_CRIME_ID \
			or String(plan["crime_def_hash"]) != StateHash.of(crime_def.to_dict()) \
			or String(plan["tile_id"]) != QingheTownLayout.TILE_ID \
			or String(plan["tile_id"]) != String(state.get("player_tile", "")) \
			or String(plan["site"]) != QingheTownLayout.EAST_TEAHOUSE_ID \
			or String(plan["floor"]) != QingheTownLayout.FLOOR_1 \
			or typeof(plan["day"]) != TYPE_INT or int(plan["day"]) != int(state["current_day"]) \
			or String(plan["encounter_id"]) != identity["encounter_id"] \
			or typeof(plan["battle_seed"]) != TYPE_INT \
			or int(plan["battle_seed"]) != SkeletonGameState.next_seed(state) \
			or typeof(plan["setup_hash"]) != TYPE_STRING or String(plan["setup_hash"]).is_empty() \
			or typeof(plan["report_hash"]) != TYPE_STRING or String(plan["report_hash"]).is_empty() \
			or not qinghe_resident_violence_available(state, target_id, environment):
		push_error("SkeletonMain._commit_qinghe_resident_violence_plan: stale/tampered plan")
		return null
	var ctx_v: Variant = plan["battle_context"]
	var expected_setup := qinghe_resident_battle_setup(state, item_defs, target_id, environment)
	if not ctx_v is Dictionary or expected_setup == null:
		return null
	var ctx := ctx_v as Dictionary
	var report_v: Variant = ctx.get("report", null)
	if not report_v is Dictionary:
		return null
	var report := report_v as Dictionary
	if not _valid_qinghe_resident_battle_context(
			ctx, report, int(plan["battle_seed"]), expected_setup, target_id, environment) \
			or String(plan["setup_hash"]) != StateHash.of(ctx["setup"]) \
			or String(plan["report_hash"]) != StateHash.of(report):
		push_error("SkeletonMain._commit_qinghe_resident_violence_plan: report/context binding rejected")
		return null
	var battle_candidate := SkeletonGameState.advance_after_battle(
		state, report["outcome"] as Dictionary)
	if not SkeletonGameState.is_valid(battle_candidate) \
			or int(battle_candidate["battles_fought"]) != int(state["battles_fought"]) + 1 \
			or int(battle_candidate["next_seed"]) != int(state["next_seed"]) + 1:
		return null
	var event := ClCrimeEvent.from_dict({
		"instance_id": String(plan["crime_instance_id"]),
		"crime_id": QINGHE_RESIDENT_CRIME_ID,
		"tile_id": QingheTownLayout.TILE_ID,
		"day": int(plan["day"]),
		"witnessed": true,
		"victim_faction": null,
		"wanted_delta": crime_def.wanted_delta,
	})
	if event == null or not event.witnessed:
		return null
	var crime_deltas: Variant = ClCrimeLedger.commit(battle_candidate, event, crime_defs)
	if not crime_deltas is Array:
		return null
	var next_v: Variant = Reducer.apply(battle_candidate, crime_deltas as Array)
	if not next_v is Dictionary or not SkeletonGameState.is_valid(next_v):
		return null
	var next := next_v as Dictionary
	var before_wanted: Dictionary = battle_candidate["wanted"]
	var wanted: Dictionary = next["wanted"]
	var before_crimes: Array = before_wanted["crimes"]
	var crimes: Array = wanted["crimes"]
	var before_tile: Dictionary = ((battle_candidate["world"] as Dictionary)["tiles"] as Dictionary)[QingheTownLayout.TILE_ID]
	var tile: Dictionary = ((next["world"] as Dictionary)["tiles"] as Dictionary)[QingheTownLayout.TILE_ID]
	var faction := ClCrimeEvent.DEFAULT_VICTIM_FACTION
	var before_heat: Dictionary = before_wanted["heat_by_faction"]
	var heat: Dictionary = wanted["heat_by_faction"]
	if crimes.size() != before_crimes.size() + 1 \
			or crimes.count(String(plan["crime_instance_id"])) != 1 \
			or int(wanted["wanted_points"]) != int(before_wanted["wanted_points"]) + crime_def.wanted_delta \
			or int(tile["law_heat"]) != mini(ClCrimeLedger.LAW_HEAT_MAX,
				int(before_tile.get("law_heat", 0)) + crime_def.law_heat_delta) \
			or int(heat.get(faction, 0)) != int(before_heat.get(faction, 0)) + crime_def.wanted_delta:
		push_error("SkeletonMain._commit_qinghe_resident_violence_plan: crime postconditions rejected")
		return null
	var receipt := {}
	for key in ["pre_state_hash", "crime_instance_id", "target_id", "intent", "angry",
			"witnessed", "witness_rule", "crime_id", "tile_id", "site", "floor", "day",
			"encounter_id", "battle_seed", "report_hash"]:
		receipt[key] = plan[key]
	receipt["wanted_points_after"] = int(wanted["wanted_points"])
	receipt["wanted_tier_after"] = String(wanted["wanted_tier"])
	receipt["bounty_after"] = int(wanted["bounty"])
	receipt["law_heat_after"] = int(tile["law_heat"])
	receipt["six_doors_heat_after"] = int(heat.get(faction, 0))
	return {"state": next, "receipt": receipt, "battle_context": ctx}


static func _valid_qinghe_resident_battle_context(ctx: Dictionary, report: Dictionary,
		expected_seed: int, expected_setup: EncounterSetup, target_id: String, environment: String) -> bool:
	var identity := _qinghe_resident_identity(target_id, environment)
	if identity.is_empty():
		return false
	# 键数与键集都钉死：这条通道只接受 `battle_context` 当下的完整形状，多一个少一个都拒。
	# A218-S2 给 context 加了 `world_encounter_id`（这一仗打在世界的哪一格，只用来选背景），
	# 镇内打居民**没有世界地点**，故它必须是空串——非空就说明这份 ctx 不是从镇内这条路来的。
	if ctx.size() != 5 or not ctx.has_all([
			"setup", "report", "return_screen", "presentation_role", "world_encounter_id"]) \
			or String(ctx.get("world_encounter_id", "x")).is_empty() == false \
			or String(ctx.get("presentation_role", "")) != BATTLE_ROLE_QINGHE_RESIDENT_VIOLENCE \
			or String(ctx.get("return_screen", "")) != SkeletonScreen.TOWN \
			or not ctx.get("setup", null) is Dictionary \
			or expected_setup == null:
		return false
	var setup := EncounterSetup.from_dict(ctx["setup"] as Dictionary)
	if setup == null or setup.to_dict() != expected_setup.to_dict() \
			or setup.id != identity["encounter_id"] \
			or setup.topology_id != QINGHE_RESIDENT_TOPOLOGY:
		return false
	var report_keys := ["schema_version", "encounter_id", "topology_id", "seed", "result",
		"turns", "objective_result", "final_state_hash", "summary", "outcome", "events", "final_state"]
	if report.size() != report_keys.size():
		return false
	for key in report_keys:
		if not report.has(key):
			return false
	if typeof(report["schema_version"]) != TYPE_INT \
			or int(report["schema_version"]) != BattleSim.SPATIAL_REPORT_SCHEMA_VERSION \
			or String(report["encounter_id"]) != identity["encounter_id"] \
			or String(report["topology_id"]) != QINGHE_RESIDENT_TOPOLOGY \
			or typeof(report["seed"]) != TYPE_INT or int(report["seed"]) != expected_seed \
			or not report["final_state"] is Dictionary \
			or String(report["final_state_hash"]) != StateHash.of(report["final_state"]):
		return false
	var expected_arena := TacticalMapSpec.from_dict(
		QingheTownLayout.east_teahouse_floor_1_arena_projection())
	var arena := BattleAssembler.load_arena(QINGHE_RESIDENT_TOPOLOGY)
	if expected_arena == null or arena == null or arena.to_dict() != expected_arena.to_dict():
		return false
	if not _spatial_outcome_matches_setup(report, setup):
		return false
	var summary_v: Variant = report["summary"]
	var outcome_v: Variant = report["outcome"]
	if not summary_v is Dictionary or not outcome_v is Dictionary:
		return false
	var summary := summary_v as Dictionary
	var outcome := outcome_v as Dictionary
	if String(summary.get("result", "")) != String(report["result"]) \
			or int(summary.get("turns", -1)) != int(report["turns"]) \
			or String(summary.get("objective_result", "")) != String(report["objective_result"]) \
			or int(outcome.get("schema_version", -1)) != BattleSim.OUTCOME_SCHEMA_VERSION \
			or String(outcome.get("result", "")) != String(report["result"]) \
			or int(outcome.get("turns", -1)) != int(report["turns"]) \
			or String(outcome.get("objective_result", "")) != String(report["objective_result"]) \
			or not outcome.get("units", null) is Array:
		return false
	return _valid_qinghe_resident_report_roster(report, setup, target_id, environment) \
		and SkeletonBattleReplay.project(report, arena) != null


## Bind the public outcome and final roster to the complete selected setup.
## This checks identity/settlement facts only; it never simulates combat.
static func _valid_qinghe_resident_report_roster(report: Dictionary, setup: EncounterSetup,
		target_id: String, environment: String) -> bool:
	var identity := _qinghe_resident_identity(target_id, environment)
	var outcome: Dictionary = report["outcome"]
	var final_state: Dictionary = report["final_state"]
	var final_units_v: Variant = final_state.get("units")
	var rows: Array = outcome["units"]
	if identity.is_empty() or setup.units.size() != 2 or rows.size() != 2 \
			or not final_units_v is Dictionary or (final_units_v as Dictionary).size() != 2 \
			or outcome.size() != 7 or not outcome.has_all(["schema_version", "result",
				"objective_result", "turns", "units", "casualties", "kills"]):
		return false
	var expected_casualties := {"player": [], "enemy": []}
	var seen := {}
	var unit_keys := ["id", "side", "character_id", "alive", "onfield", "hp", "hp_start",
		"hp_max", "hp_lost", "qi", "qi_max", "statuses", "escaped", "killed_by"]
	for row_v in rows:
		if not row_v is Dictionary:
			return false
		var row: Dictionary = row_v
		if row.size() != unit_keys.size() or not row.has_all(unit_keys) \
				or typeof(row["id"]) != TYPE_STRING or seen.has(row["id"]):
			return false
		var uid: String = row["id"]
		var expected: Dictionary = {}
		for declaration in setup.units:
			if (declaration as Dictionary)["id"] == uid:
				expected = declaration
		if expected.is_empty() or not final_units_v.has(uid) or not final_units_v[uid] is Dictionary:
			return false
		seen[uid] = true
		var final_unit: Dictionary = final_units_v[uid]
		var character: Dictionary = expected["character"]
		var stats: Dictionary = character["stats"]
		for field in ["hp", "hp_max", "qi", "qi_max", "wave", "escape_progress", "escape_threshold"]:
			if typeof(final_unit.get(field)) != TYPE_INT:
				return false
		if typeof(final_unit.get("side")) != TYPE_STRING or typeof(final_unit.get("onfield")) != TYPE_BOOL:
			return false
		if typeof(row["side"]) != TYPE_STRING or row["side"] != expected["side"] \
				or typeof(row["character_id"]) != TYPE_STRING or row["character_id"] != character["id"] \
				or final_unit.get("side") != expected["side"] or final_unit.get("wave") != 0 \
				or expected["wave"] != 0 \
				or (expected["side"] == "enemy" and expected["loadout_id"] != target_id):
			return false
		for field in ["hp", "hp_start", "hp_max", "hp_lost", "qi", "qi_max"]:
			if typeof(row[field]) != TYPE_INT:
				return false
		if row["hp"] != final_unit.get("hp") or row["hp_start"] != stats["hp"] \
				or row["hp_max"] != final_unit.get("hp_max") \
				or row["hp_lost"] != maxi(int(stats["hp"]) - maxi(int(row["hp"]), 0), 0) \
				or row["qi"] != final_unit.get("qi") or row["qi_max"] != final_unit.get("qi_max") \
				or typeof(row["alive"]) != TYPE_BOOL or row["alive"] != (int(row["hp"]) > 0) \
				or typeof(row["onfield"]) != TYPE_BOOL or row["onfield"] != final_unit.get("onfield") \
				or typeof(row["escaped"]) != TYPE_BOOL \
				or row["escaped"] != (bool(row["alive"]) and int(final_unit.get("escape_progress", 0)) >= int(final_unit.get("escape_threshold", 1))) \
				or typeof(row["killed_by"]) != TYPE_STRING \
				or not ["", "player", String(identity["enemy_uid"])].has(row["killed_by"]):
			return false
		if not bool(row["alive"]):
			(expected_casualties[row["side"]] as Array).append(uid)
	if not seen.has_all(["player", identity["enemy_uid"]]) or outcome["casualties"] != expected_casualties:
		return false
	if not outcome["kills"] is Dictionary or (outcome["kills"] as Dictionary).size() != 2:
		return false
	for side in ["player", "enemy"]:
		var victims_v: Variant = (outcome["kills"] as Dictionary).get(side)
		if not victims_v is Array:
			return false
		var victims: Array = victims_v
		var other := "enemy" if side == "player" else "player"
		if victims.size() > 1:
			return false
		for uid in victims:
			if not (expected_casualties[other] as Array).has(uid):
				return false
	return true


## 出行触发的世界遭遇 → 装配 EncounterSetup（玩家真实状态 + 遭遇模板）→ 进战斗屏打一场。
## enc 未装配 encounter_id（占位，如当前 blackwind_patrol/escort_looter/temple_scavenger）或装配失败 →
## 不打，直接回世界屏（世界照常推进过了——移动本身已在 _on_move_requested 里存过盘，此处 null 分支不丢进度）。
## 装配成功 → 用 GameState 的 next_seed 跑一场、进入即定推进（battles_fought/next_seed +1）**并立即存盘**
## （WT7c：与 _enter_battle 一致，出行触发的战斗同样在进入的瞬间即已确定、即已持久）。战斗屏 return_screen
## 设为世界屏（打完按「返回」经 _on_navigate_requested 回世界屏，渲染战斗前已推进的世界状态）。
##
## **战果消费（D-2 起，D-10 收口）**：`battle_context` 里那**唯一一次** `BattleSim.resolve` 产的 report
## 同时喂给三个消费者 —— ① 战斗屏（随 context 下推，屏只播放）② 追捕回写（下条）
## ③ `SkeletonGameState.advance_after_battle(_state, report.outcome)`（hp 落盘 + 战绩落账）。
## **这是「进入即定」的直接推论**：结果在你按下那一刻就已确定，故 Main 在路由进战斗屏时就能知道它、
## 就该把后果落进 state —— 屏仍是纯渲染、不加「战斗结束」回调（ADR-0005 #9）。
## 演进史（三步都值得记着，因为每一步删掉的都是一次白烧的全量结算）：D-2 之前**追捕分支**为拿 result
## 自己复算一次、用完即弃；D-2 把它提成全体世界战斗共用；**D-10 又把战斗屏那一次去掉** —— 在此之前
## 每场非追捕世界战斗都 resolve 两次（Main 一次 + 屏一次，实测两份 report 逐位相同）。
##
## **追捕战斗结算回写（六扇门追捕有后果）**：若 enc 是追捕遭遇（`ClLawSim.TIER_PURSUIT_ENC.values()` 之一），
## 在 goto BATTLE 后、advance_after_battle 前，据上面那份 report 的 result 经
## `ClLawSim.resolve_pursuit → Reducer.apply` 回写玩家 wanted + 所在 tile law_heat（逃脱/打退=甩掉追兵小幅
## 缓解，被擒=服刑清偿大幅回落）。**回写与屏渲染的是同一场，这件事 D-10 起由「同一份 report」直接保证**
## （此前靠「同 setup + 同 seed → BattleSim 确定性 → 两次独立 resolve 逐位相同」间接保证；间接保证是对的，
## 但它把「回写没错配」挂在一条要人去验证的推理上，而现在它是结构事实）。
## 回写动 wanted/law_heat、advance 动 battles_fought/next_seed/player.stats.hp/record，互不冲突；置于
## _persist 前故回写随进度落盘（玩家返回世界屏时通缉面板已反映回写后 wanted）。**非追捕战斗不回写 wanted**
## （现有行为不变；但 hp/战绩对所有世界战斗一视同仁）。fail-loud/reducer 拒绝 → push_error 不回写、不崩。
func _enter_world_battle(enc_id: String, presentation_role: String = "",
		return_screen_override: String = "") -> void:
	if _reject_pending_rt_attempt("进入旧世界战斗"):
		return
	# Production entry points always pass the provenance explicitly.  The empty
	# compatibility branch is retained for direct private-method test fixtures;
	# it must never inspect display names, artwork, or battle outcomes.
	if presentation_role.is_empty():
		presentation_role = battle_role_for_world(enc_id)
	var return_screen := return_screen_override
	if return_screen.is_empty():
		return_screen = SkeletonScreen.TOWN if _current_id == SkeletonScreen.TOWN else \
			SkeletonScreen.ENCOUNTER if _current_id == SkeletonScreen.ENCOUNTER else SkeletonScreen.WORLD
	if not return_screen in [SkeletonScreen.TOWN, SkeletonScreen.WORLD, SkeletonScreen.ENCOUNTER]:
		push_error("SkeletonMain._enter_world_battle: 非法 return_screen '%s'" % [return_screen])
		return_screen = SkeletonScreen.WORLD
	# **D-13 力竭闸（结算层，世界战斗的唯一入口，故一道就盖住 boss 与出行遭遇两条路）**：力竭不得迎战。
	# **为什么战斗也挡**：0 血入场时 `BattleAssembler._unit_state` 给玩家 hp 0 / hp_max 1，开局即死 ——
	# 这一按必输，而 `advance_after_battle` 照样 +1 场、+1 连败、+1 种子。让玩家点一个「保证输」的按钮
	# 不是难度设计（journal「不可证伪的墙不算设计」的同族：一堵**必然**过不去的墙）。
	# 出行遭遇那条路本来就走不到这里（`move_to` 已在上游挡住），故这道实际守的是「强敌·挑战」按钮，
	# 以及将来任何新接的世界战斗入口 —— **挡在唯一入口上，比在每个调用点各写一遍可靠**。
	if not SkeletonGameState.can_act(_state):
		push_error("SkeletonMain._enter_world_battle: 玩家力竭（气血 %d/%d），无法迎战 '%s' —— 停在原状态（先服药）" % [
			SkeletonGameState.player_hp(_state), SkeletonGameState.player_hp_max(_state), enc_id])
		if return_screen == SkeletonScreen.TOWN:
			_goto_town()
		elif return_screen == SkeletonScreen.ENCOUNTER:
			_goto_encounter(_encounter_receipt)
		else:
			_goto_world()
		return
	# **装配走共用的 `world_battle_setup`**（D3）：追捕 flee 换 loadout + 装备投影 + 世界叙事名，三件事都在
	# 那一个函数里，截图工具走的是同一条路（此前它自己另写一份 → 截出来的追捕战用错 build 必被擒，
	# 复现的是 `5d2a84d` 修复之前的行为）。**上前 resolve（追捕回写）与 goto BATTLE 必须用同一份 setup**
	# （同 loadout + 同 seed），否则 Main 算的 result 与屏渲染的战斗不一致 → 回写错，故此处只装配一次。
	var setup: EncounterSetup = menu_battle_setup(_state, _item_defs) if enc_id == MENU_ENCOUNTER \
		else world_battle_setup(enc_id, _state, _item_defs)
	if setup == null:
		if enc_id == MENU_ENCOUNTER and presentation_role == BATTLE_ROLE_RIVAL \
				and _current is SkeletonQingheTownScreen:
			(_current as SkeletonQingheTownScreen).set_context(_town_context())
		elif return_screen == SkeletonScreen.TOWN:
			_goto_town()
		elif return_screen == SkeletonScreen.ENCOUNTER:
			_goto_encounter(_encounter_receipt)
		else:
			_goto_world()
		return
	var seed: int = SkeletonGameState.next_seed(_state)
	# **一次 resolve、三个消费者**（D-10）：resolve 收在 `battle_context` 里，故下推给屏的那一份 report
	# 与下面 ① 追捕回写 ② hp/战绩落账 用的**是同一个 dict 对象** —— 不是「两次算出来碰巧一样」，是同一份。
	# D-2 那一版是 Main 与屏各 resolve 一次同一场（逐位相同但白烧一次全量结算）；D-10 把屏那一次去掉了。
	# 菜单模板不是一个世界地点，故它不带地点（那一仗画校场是对的）。
	var ctx: Dictionary = battle_context(setup, seed, presentation_role, return_screen,
		"" if enc_id == MENU_ENCOUNTER else enc_id)
	var report: Dictionary = ctx["report"]
	if enc_id == MENU_ENCOUNTER and presentation_role == BATTLE_ROLE_RIVAL:
		if not _commit_rival_battle(ctx) and _current is SkeletonQingheTownScreen:
			(_current as SkeletonQingheTownScreen).set_context(_town_context())
		return
	# **战利品（Q-1）：让「打赢一场仗」本身产生收益** —— 排在 `goto` 之前，因为那一行之后 ctx 就交给屏了，
	# 而战报屏要把「从他身上搜出：…」印在结果行下面（判据与三条纪律全在 `SkeletonGameState.BATTLE_SPOILS`）。
	# **顺序对状态无影响**：本步只碰 `inventory.owned`，下面的追捕回写碰 wanted/law_heat、
	# 战果落账碰 hp/record/+1/+1 —— 三批 delta 路径两两不相交，各自 `Reducer.apply`（同搜刮自成一批的先例）。
	var candidate := _state.duplicate(true)
	var table_id := SkeletonGameState.battle_spoils_table_id(enc_id)
	var working_rng: RngService = _working_world_rng() \
		if not table_id.is_empty() and _loot_tables.has(table_id) else null
	var spoils := _take_spoils(candidate, working_rng, enc_id, String(report.get("result", "")))
	candidate = spoils["state"]
	# 追捕战斗结算回写（仅追捕遭遇）。
	if is_pursuit_enc(enc_id):
		var result: String = String(report.get("result", ""))
		var tile_id: String = String(candidate.get("player_tile", SkeletonGameState.WORLD_START_TILE))
		var deltas: Variant = ClLawSim.resolve_pursuit(candidate, result, tile_id)
		if deltas == null:
			push_error("SkeletonMain._enter_world_battle: resolve_pursuit fail-loud —— 不回写")
		else:
			var next: Variant = Reducer.apply(candidate, deltas as Array)
			if next != null:
				candidate = next
			else:
				push_error("SkeletonMain._enter_world_battle: Reducer 拒绝追捕回写 delta —— 不回写")
	# 战果落账（D-2）：hp 写回 `player.stats.hp`、胜负/连败/打倒过谁写进 `record` —— 与 +1/+1 同一批 delta、
	# 同一次 Reducer.apply（整批原子）。`outcome` 缺失（resolve 走了错误路径）→ `{}` → 退回纯 +1/+1。
	var outcome: Variant = report.get("outcome", {})
	candidate = SkeletonGameState.advance_after_battle(
		candidate, outcome if outcome is Dictionary else {})
	if not _commit_ordinary(candidate, working_rng):
		# Movement may already have committed as its own durable boundary.
		# Keep that location visible when the second battle write fails for I/O;
		# a pending winner has already moved this Main to the holding Menu.
		if _current_id != SkeletonScreen.MENU:
			if return_screen == SkeletonScreen.TOWN:
				_goto_town()
			elif return_screen == SkeletonScreen.ENCOUNTER:
				_goto_encounter()
			else:
				_goto_world()
		return
	ctx["spoils"] = _loot_names(_item_defs, spoils["items"])
	goto(SkeletonScreen.BATTLE, ctx)


## Existing rival report/reducer authority, with save-before-promotion ordering.
## No rival spoils or pursuit deltas exist; other world encounter paths are unchanged.
func _commit_rival_battle(ctx: Dictionary) -> bool:
	if _reject_pending_rt_attempt("提交旧切磋战果"):
		return false
	var report: Dictionary = ctx["report"]
	var outcome: Variant = report.get("outcome", null)
	if not outcome is Dictionary:
		push_error("SkeletonMain rival: 战报后果缺失，拒绝提交")
		return false
	var candidate := SkeletonGameState.advance_after_battle(_state, outcome as Dictionary)
	if is_same(candidate, _state) or not SkeletonGameState.is_valid(candidate):
		push_error("SkeletonMain rival: 战果候选态不合法")
		return false
	if _world_rng != null:
		candidate[SkeletonGameState.RNG_CURSORS_KEY] = SkeletonGameState.encode_rng_cursors(
			_world_rng.snapshot_cursors())
	if not _commit_ordinary(candidate):
		push_error("SkeletonMain rival: 存盘失败，原态与 RNG 不动")
		return false
	_state = candidate
	ctx["spoils"] = []
	goto(SkeletonScreen.BATTLE, ctx)
	return true


## 世界遭遇（出行触发 / boss 挑战 / 六扇门追捕）→ 一份可打的 `EncounterSetup`，**运行时与截图工具的唯一
## 装配路径**（D3；共用纪律见上方「共用下推构造」段）。三件事按顺序做全，缺一件截出来的图就与真实游戏分叉：
##   ① **追捕 flee 换 loadout**（`is_pursuit_enc` → `_pursuit_player`）——正是 `5d2a84d` 修「追捕必被擒」
##      的那一棒；D3 之前 `shot_runner` 缺这一步，截出来的追捕战是「用错 build 必被擒」的误导性素材。
##   ② **L9b 装备投影**：`inventory` + 物品目录一并交给装配路径，`SkeletonWorldEncounter.assemble` 在覆盖完
##      玩家 stats/loadout 之后对**玩家单位的 character** 调 `LtBuildAssembler.augment`（stat_mods 叠加、
##      grant_status 按 id merge）。**每战一次的投影**：只作用于这份 setup 副本，`state.player.stats` 永不
##      回写（持久层永远存基础未装备 stats，loot_lab 决策 #5）。追捕 flee 装配同样吃装备——被追时该穿的甲照样算。
##   ③ **世界叙事名**（`_world_named`）：否则 boss 的战报抬头会是 S5 平衡测试模板的开发期标识。
## enc 未装配 encounter_id / 触发器缺失 / 模板加载失败 / 装备投影 fail-loud → null（调用方「不打，回世界屏」）。
static func world_battle_setup(enc_id: String, state: Dictionary, item_defs: Dictionary) -> EncounterSetup:
	var player: Dictionary = state.get("player", {})
	if is_pursuit_enc(enc_id):
		player = _pursuit_player(player)
	if _rich_build_enabled(state):
		var encounter_id := SkeletonWorldEncounter.resolve_trigger(enc_id)
		if encounter_id.is_empty():
			return null
		var template := SkeletonWorldEncounter.load_template(encounter_id)
		if template == null:
			return null
		var rich_setup := _assemble_player_source(state, player, template, item_defs)
		return _world_named(rich_setup, enc_id) if rich_setup != null else null
	var setup: EncounterSetup = SkeletonWorldEncounter.build_setup(
		enc_id, player, _inventory(state), item_defs)
	if setup == null:
		return null
	return _world_named(setup, enc_id)


## 菜单战斗（「新游戏」/「继续」）→ 一份可打的 `EncounterSetup`，**`world_battle_setup` 的姊妹**
## （D-10；同为 `static`、纯数据、不碰场景树的共用装配入口，运行时与截图工具都只准经它）。
## 固定模板 `MENU_ENCOUNTER` + 当下 GameState 玩家 `stats`/`loadout_id` + L9b 装备投影 —— 与世界遭遇
## 的差别只有两点：模板是**固定**的（不经 `enc.*` 触发器解析），且**没有追捕 flee 覆盖 / 世界叙事名**
## （那两件事按定义只属于世界遭遇）。模板加载失败 / 玩家形状不对 / 装备投影 fail-loud → null。
##
## **为什么菜单战斗也要经装配而不是让屏读文件**：屏读文件 = 屏自己 resolve = Main 手上没有 report
## （见 `_enter_battle` 与 `battle_context`）。顺带兑现的是 STATUS 记了两轮的那个缺口：这条路径此前
## **既吃不到装备、也不落 hp/战绩**，而它恰恰是「新游戏」按下去的第一场仗。
static func menu_battle_setup(state: Dictionary, item_defs: Dictionary) -> EncounterSetup:
	var template: EncounterSetup = SkeletonWorldEncounter.load_template(MENU_ENCOUNTER)
	if template == null:
		return null   # load_template 已 push_error
	var player: Variant = state.get("player", {})
	return _assemble_player_source(state, player if player is Dictionary else {}, template, item_defs)


## The Town rival's explicit violent action uses the already-authored v3
## production carrier, but otherwise follows the same current-player assembly
## discipline as the voluntary/menu duel.  The exact encounter/topology pair is
## checked before resolve so a renamed/swapped carrier cannot silently turn the
## witnessed assault into a different arena.  No resident-wide mapping is
## inferred here: this helper is intentionally bounded to the existing rival
## action and its authored encounter.
static func qinghe_disturb_battle_setup(state: Dictionary,
		item_defs: Dictionary) -> EncounterSetup:
	# This already-authored carrier's immutable filename predates the generic
	# `filename = final id segment` loader convention (`qinghe_spatial_duel.json`
	# vs `spatial_duel.json`).  Keep the exception bounded and exact here instead
	# of changing the shared loader or renaming combat content in this bridge.
	if not FileAccess.file_exists(QINGHE_DISTURB_ENCOUNTER_PATH):
		push_error("SkeletonMain.qinghe_disturb_battle_setup: spatial carrier file is missing")
		return null
	var template := EncounterSetup.from_json_string(
		FileAccess.get_file_as_string(QINGHE_DISTURB_ENCOUNTER_PATH))
	if template == null:
		return null
	if template.id != QINGHE_DISTURB_ENCOUNTER \
			or template.topology_id != QINGHE_DISTURB_TOPOLOGY:
		push_error("SkeletonMain.qinghe_disturb_battle_setup: spatial carrier identity/topology mismatch")
		return null
	var player: Variant = state.get("player", {})
	var setup := _assemble_player_source(state, player if player is Dictionary else {}, template, item_defs)
	if setup == null:
		return null
	if setup.id != QINGHE_DISTURB_ENCOUNTER \
			or setup.topology_id != QINGHE_DISTURB_TOPOLOGY:
		push_error("SkeletonMain.qinghe_disturb_battle_setup: assembled spatial carrier drift")
		return null
	return setup


## 已装配好的 setup + 战斗种子 → 下推给战斗屏的 context。**一行也要收成共用**——D3 的教训正是
## 「两处各拼一份 context」会随功能增长悄悄分叉。
##
## **D-10：本函数是全 lab 唯一的 `BattleSim.resolve` 调用点，一场战斗只 resolve 一次。**
## 此前 Main 与战斗屏**各 resolve 一次同一场**（实测两份 report 逐位相同 —— 不是正确性问题，是白烧的
## 一次全量结算：boss 那条路径 ≈ 2×35 ms 同步压在按钮回调里）。现在 report 随 context 一起下推，
## **屏侧不再持有任何结算入口**（`screens/` 下 `BattleSim` 零命中），ADR-0005 #9「渲染 = 播放
## BattleReport，不是现场模拟」第一次成为字面事实。
##
## **context 刻意不带 `seed`**：屏不 resolve 就不需要种子，而带着它等于给「屏自己再算一次」留着入口
## —— 少一个键，`_report` 与 Main 落账用的那一份在结构上就只能是同一份（同一个 dict 对象）。
## 需要 report 的调用方**从返回值里取** `ctx["report"]`，不要另调一次 resolve（那正是本棒要修的病）。
##
## `return_screen` 默认世界屏（世界遭遇/boss/追捕打完按「返回」回世界屏）；菜单战斗传 `MENU`。
## **`world_encounter_id` 是「这一仗打在哪儿」，不是「打的是哪套模板」**（A218-S2）。
## 战斗背景此前按 `encounter.*` 模板选，而模板是跨地点复用的：破庙的拾荒者用 `duel_standoff`、
## 废弃镖队的劫掠者用 `duel_rival`、黑风寨的巡逻队用 `skirmish_1v3` —— 于是翻倒的镖车旁那场仗
## 画的是镇上的校场。地点只有 `enc.*` 触发器说得出，故它随 context 下推；**它是纯表现**，
## 屏拿它只查一张背景表，不据它 resolve、不据它改任何结算。镇内战斗与菜单战斗没有世界地点，传空串。
static func battle_context(setup: EncounterSetup, seed: int, presentation_role: String,
		return_screen: String = SkeletonScreen.WORLD, world_encounter_id: String = "") -> Dictionary:
	if not BATTLE_PRESENTATION_ROLES.has(presentation_role):
		push_error("SkeletonMain.battle_context: unknown presentation_role '%s'" % [presentation_role])
		return {}
	return {
		"setup": setup.to_dict(),
		"report": BattleSim.resolve(setup, seed),
		"return_screen": return_screen,
		"presentation_role": presentation_role,
		"world_encounter_id": world_encounter_id,
	}


## Skeleton-owned provenance for battle presentation.  Main knows which player
## entry point was used; the screen must never infer importance from a combat
## template name, encounter art or outcome.
static func battle_role_for_world(enc_id: String) -> String:
	if enc_id == SkeletonGameState.BOSS_ENC:
		return BATTLE_ROLE_MAIN
	if is_pursuit_enc(enc_id):
		return BATTLE_ROLE_PURSUIT
	return BATTLE_ROLE_WORLD




## 这个 `enc.*` 是不是六扇门追捕遭遇（权威闭集 = `ClLawSim.TIER_PURSUIT_ENC` 的值域，skeleton 不另抄一份）。
## 装配侧（换 flee loadout）与结算侧（战后回写 wanted/law_heat）共用同一个判据，不各写一遍。
static func is_pursuit_enc(enc_id: String) -> bool:
	return ClLawSim.TIER_PURSUIT_ENC.values().has(enc_id)


## 把一份已装配好的 setup 的**展示名**换成该 `enc.*` 的世界叙事身份（S3）。战报抬头默认取 combat 遭遇
## 模板的 `display_name`，而 boss 复用的是 S5 的平衡测试模板（叫「S5 Pareto·boss 格·控制流」）——那是给
## 矩阵报告读的开发期标识，摆到玩家眼前是错的。`SkeletonBattleLog.WORLD_ENCOUNTER_NAME` 里没登记的 enc
## **原样返回**（现有出行遭遇行为逐位不变）。
##
## **只改 display_name，一个战斗字段都不碰**（units/topology/objective/doctrine 全部原样 round-trip），
## 故不影响任何结算——`EncounterSetup.from_dict` 会重新校验一遍，理论上不会失败（入参刚由 `assemble`
## 经同一个 from_dict 产出）；万一失败则 push_error 退回原 setup（宁可名字难看，也不因改个名而打不成仗）。
static func _world_named(setup: EncounterSetup, enc_id: String) -> EncounterSetup:
	if not SkeletonBattleLog.WORLD_ENCOUNTER_NAME.has(enc_id):
		return setup
	var d: Dictionary = setup.to_dict()
	d["display_name"] = String(SkeletonBattleLog.WORLD_ENCOUNTER_NAME[enc_id])
	var renamed := EncounterSetup.from_dict(d)
	if renamed == null:
		push_error("SkeletonMain._world_named: 换展示名后 EncounterSetup.from_dict 失败（enc '%s'）—— 沿用模板名" % [enc_id])
		return setup
	return renamed


## 追捕 flee 模式的玩家装配参数：保留 GameState 玩家当下 stats（血量/属性照旧），loadout 换 PURSUIT_PLAYER_LOADOUT
## （breakout 脱离 kit）。返回 `{stats, loadout_id}`，喂给 `SkeletonWorldEncounter.build_setup`（其 assemble 只用
## 这两个字段覆盖遭遇模板玩家占位）。玩家形状不对（无 stats dict）→ 原样返回，交由 build_setup fail-loud（不在此重复校验）。
static func _assemble_player_source(state: Dictionary, player: Dictionary, template: EncounterSetup,
		item_defs: Dictionary) -> EncounterSetup:
	if not _rich_build_enabled(state):
		return SkeletonWorldEncounter.assemble(player, template, _inventory(state), item_defs)
	var override: Dictionary = player if player.get("loadout_id", "") != state["player"]["loadout_id"] else {}
	var mapped := RichLegacyBattle.assemble(state, template, override)
	if not bool(mapped.get("ok", false)):
		push_error("SkeletonMain: 此构筑没有完整旧战斗映射：" + String(mapped.get("diagnostic", "")))
		return null
	return mapped["setup"]


static func _pursuit_player(player: Dictionary) -> Dictionary:
	if typeof(player.get("stats")) != TYPE_DICTIONARY:
		return player
	return {"stats": player["stats"], "loadout_id": PURSUIT_PLAYER_LOADOUT}


## 读档继续。存档不存在/损坏/形状不符 → 留在菜单（按钮本不该出现，这里是双保险：菜单打开到按下之间
## 存档可能被外力动过）。
## Completed room anchors are saved by World plans. Interpolation is disposable;
## a view cannot accelerate a deadline or submit a new source pose.
func _on_lu_qing_departure_requested(address: Dictionary, host: SkeletonScreen) -> void:
	if host != _current or not host is SkeletonQingheTownScreen or _has_pending_rt_attempt(_state) \
			or _civil_save_held or is_instance_valid(_build_workspace): return
	var pose: Dictionary = host.call("current_civilian_act_bookmark")
	var preview := _lu_qing_adoption_preview(_state, pose)
	if not preview.get("ok", false): return
	var facts := SkeletonGameState.lu_qing_companion_facts(preview["candidate_state"])
	if not facts.get("eligible", false) or facts.get("address") != address:
		_refresh_civil_projection()
		return
	_town_navigation = (host as SkeletonQingheTownScreen).navigation_snapshot()
	_lu_departure_proposal = {"pre_state_hash": StateHash.of(_state), "address": address.duplicate(true), "pose": pose.duplicate(true), "to": LU_ROUTE[1]}
	# This is a local proposal. The Journey's normal TravelOffer is shown before
	# the one accepted departure publishes Town6 + away + real travel together.
	_goto_journey(LU_ROUTE[1], SkeletonScreen.TOWN)


## Public World plans build a detached preview from the real local pose. Fresh
## Town3 can discover this interaction without committing an unrelated assault.
## Only accepted actual departure publishes the composed Town4/5/6 adoption.
static func _lu_qing_adoption_preview(state: Dictionary, pose: Dictionary) -> Dictionary:
	var geometry := QingheTownLayout.life_geometry()
	var response := SkeletonGameState.plan_enable_civil_response(state, geometry, pose)
	if not response.get("ok", false): return response
	var base: Dictionary = response["candidate_state"]
	var located := SkeletonGameState.plan_set_player_local_pose(base, geometry, pose)
	if not located.get("ok", false): return located
	var pursuit := SkeletonGameState.plan_enable_civil_pursuit(located["candidate_state"], geometry)
	if not pursuit.get("ok", false): return pursuit
	return SkeletonGameState.plan_enable_lu_qing_companion(pursuit["candidate_state"], geometry)


func _lu_qing_current_facts() -> Dictionary:
	if _state.get("player_tile") != QingheTownLayout.TILE_ID or _has_pending_rt_attempt(_state):
		return SkeletonGameState.lu_qing_companion_facts(_state)
	var pose: Dictionary = _state.get("qinghe_town", {}).get("player_local_pose", _lu_actual_town_arrival_pose()).duplicate(true)
	if _current is SkeletonQingheTownScreen:
		pose = (_current as SkeletonQingheTownScreen).current_civilian_act_bookmark()
	var preview := _lu_qing_adoption_preview(_state, pose)
	return SkeletonGameState.lu_qing_companion_facts(preview["candidate_state"]) if preview.get("ok", false) else {}


func _on_lu_qing_rest_requested(host: SkeletonScreen) -> void:
	if host != _current or not host is SkeletonQingheTownScreen or _civil_save_held \
			or _has_pending_rt_attempt(_state) or is_instance_valid(_build_workspace): return
	if not _persist_civil_response_pose(): return
	var plan := SkeletonGameState.plan_rest_lu_qing(_state, QingheTownLayout.life_geometry(), _working_world_rng())
	if not _commit_civilian_plan(plan):
		_rt_mounted_diagnostic = String(plan.get("diagnostic", "休整尚未保存"))
		_refresh_civil_projection()
		return
	_world_rng = null # Adopt the actual civil-time/RNG image after its disk CAS.
	_qinghe_inn_rest_receipt = "陆青休整 · 5文 / 四个时辰 · 气血 %d→%d" % [int(plan.get("hp_before", 0)), int(plan.get("hp_after", 0))]
	_refresh_civil_projection()


static func _lu_actual_town_arrival_pose() -> Dictionary:
	var cell := QingheTownLayout.EXTERIOR_SPAWN_CELL
	return {"schema_version": 1, "screen": "town", "tile_id": QingheTownLayout.TILE_ID,
		"site_id": QingheTownLayout.SITE_STREET, "floor_id": QingheTownLayout.FLOOR_EXTERIOR,
		"player_position_milli": [(cell.x * 16 + 8) * 1000, (cell.y * 16 + 8) * 1000],
		"transition": "none", "facing_row": 3}


func _companion_host_current(host: SkeletonScreen) -> bool:
	return host == _current and host is CompanionExplorer and is_instance_valid(host) \
		and host.is_inside_tree() and host.is_visible_in_tree() and not host.is_queued_for_deletion() \
		and not _has_pending_rt_attempt(_state) and not is_instance_valid(_build_workspace) and not _civil_save_held


func _goto_companion() -> bool:
	if SkeletonGameState.mass_grave_companion_visit(_state).is_empty(): return false
	if not goto(SkeletonScreen.MASS_GRAVE_COMPANION, {"state": _state, "consumables": _consume_choices(_state, _item_defs)}): return false
	var restored: Dictionary = _current.call("configuration_result")
	if not restored.get("ok", false):
		_rt_mounted_diagnostic = "同行现场无法恢复；已保存的实际位置保留"
		_open_menu()
		return false
	return true


func _on_companion_step_requested(direction: Array, host: SkeletonScreen) -> void:
	if not _companion_host_current(host) or not _companion_step.is_empty() or not _civil_window_focused: return
	var probe := SkeletonGameState.probe_mass_grave_companion_step(_state, direction, CompanionGeometry.definition())
	if not probe.get("ok", false):
		host.call("show_diagnostic", String(probe.get("diagnostic", "前方不可通行")))
		return
	if not host.call("begin_step", probe["from_cell"], probe["to_cell"], probe["duration_ticks"], probe.get("ally_edge", {})): return
	_companion_step = {"host": host.get_instance_id(), "from": probe["from_cell"].duplicate(), "to": probe["to_cell"].duplicate(),
		"direction": direction.duplicate(), "elapsed": 0, "duration": probe["duration_ticks"]}


func _advance_companion_step() -> void:
	if _companion_step.is_empty() or not _companion_host_current(_current) or not _civil_window_focused: return
	if _current.get_instance_id() != _companion_step["host"]:
		_companion_step.clear()
		return
	_companion_step["elapsed"] += 1
	_current.call("set_step_progress", float(_companion_step["elapsed"]) / float(_companion_step["duration"]))
	if _companion_step["elapsed"] < _companion_step["duration"]: return
	var plan := SkeletonGameState.plan_step_mass_grave_companion(_rt_sparring_transaction_base(), _companion_step["direction"],
		_companion_step["from"], CompanionGeometry.definition())
	if not plan.get("ok", false) or plan.get("duration_ticks") != _companion_step["duration"] \
			or plan.get("visit_after", {}).get("cell") != _companion_step["to"] or not _commit_civilian_plan(plan):
		_companion_step.clear()
		_rt_mounted_diagnostic = "行走进度尚未保存；保留上个实际落脚处"
		_open_menu()
		return
	_companion_step.clear()
	_current.call("finish_step", _state)


func _on_companion_leave_requested(host: SkeletonScreen) -> void:
	if not _companion_host_current(host) or not _companion_step.is_empty(): return
	var visit := SkeletonGameState.mass_grave_companion_visit(_state)
	var plan := SkeletonGameState.plan_leave_mass_grave_companion(_rt_sparring_transaction_base(), visit["cell"], CompanionGeometry.definition())
	if not _commit_civilian_plan(plan):
		host.call("show_diagnostic", "请返回南侧出口再离开")
		return
	_goto_world() # Actual local leave; reentry is a new explicit visit, no healing.


func _on_companion_battle_requested(actor_id: String, host: SkeletonScreen) -> void:
	if not _companion_host_current(host) or not _companion_step.is_empty(): return
	var plan := CompanionTransaction.begin(_rt_sparring_transaction_base(), actor_id)
	if not _commit_civilian_plan(plan):
		host.call("show_diagnostic", String(plan.get("diagnostic", "交锋尚未保存，现场保留")))
		return
	_world_rng = null
	var mounted := _mount_saved_rt_sparring()
	if not mounted.get("ok", false):
		_rt_mounted_diagnostic = String(mounted.get("diagnostic", "同行战斗无法载入"))
		_open_menu()


func _on_companion_menu_requested(host: SkeletonScreen) -> void:
	if _companion_host_current(host) and _companion_step.is_empty(): _open_menu()


func _on_companion_pending_menu_requested(generation: int, session: RtBattleSession, battle_id: String, attempt_seq: int) -> void:
	if not _mounted_rt_callback_current(generation, session, battle_id, attempt_seq): return
	var base := _rt_sparring_transaction_base()
	var prepared := CompanionTransaction.prepare(base)
	if not prepared.get("ok", false) or prepared["state"] != session.state \
			or not SaveManager.latest_matches(_save_dir, StateHash.of(base), SkeletonGameState.save_state_migrations()):
		_rt_mounted_retry("同行战斗进度尚未保存；保留当前进度")
		return
	_unmount_rt_session()
	_open_menu()


func _finish_companion_exit() -> void:
	var base := _rt_sparring_transaction_base()
	var active: Dictionary = base[SkeletonGameState.ACTIVE_BATTLE_KEY]
	if active["return_context"] != _rt_mounted_return_context:
		_rt_mounted_retry("同行开战位置已变化；保留现场")
		return
	var projected := CompanionTransaction.project_terminal(base)
	if not projected.get("ok", false):
		_rt_mounted_retry(String(projected.get("diagnostic", "招式仍在结算")))
		return
	var settled := _settle_companion_terminal(active["battle_id"], active["attempt_seq"], projected["outcome_hash"])
	if not settled.get("ok", false):
		_rt_mounted_retry(String(settled.get("diagnostic", "同行结算保存失败；原有进度保留")))
		return
	_world_rng = null
	var receipt: Dictionary = settled["receipt"]
	_unmount_rt_session()
	if receipt["receipt_payload"]["outcome"]["world_result"] == "escape":
		_goto_world()
		return
	if not _goto_companion(): return
	_current.call("show_diagnostic", "交锋已结算 · 保留实际消耗" + (" · 陆青倒下，需返回清河休整" \
		if _state["companions"]["lu_qing"]["hp"] == 0 else ""))


func _settle_companion_terminal(battle_id: String, attempt_seq: int, outcome_hash: String) -> Dictionary:
	var base := _rt_sparring_transaction_base()
	var prior := CompanionTransaction.lookup_receipt(base, battle_id, attempt_seq, outcome_hash)
	if not prior.get("ok", false): return prior
	if prior.get("found", false):
		if not SaveManager.latest_matches(_save_dir, StateHash.of(base), SkeletonGameState.save_state_migrations()):
			return {"ok": false, "diagnostic": "同行回执存档已变化"}
		return prior
	var active: Dictionary = base.get(SkeletonGameState.ACTIVE_BATTLE_KEY, {})
	if not _is_companion_rt_active(active) or active["battle_id"] != battle_id or active["attempt_seq"] != attempt_seq:
		return {"ok": false, "diagnostic": "同行结算身份已变化"}
	var plan := CompanionTransaction.settle(base)
	if not plan.get("ok", false): return plan
	if plan["outcome_hash"] != outcome_hash or not _commit_civilian_plan(plan):
		return {"ok": false, "diagnostic": "同行结算保存失败；原有进度保留"}
	return {"ok": true, "already_settled": false, "receipt": plan["receipt"]}


func _ledger_host_current(host: SkeletonScreen) -> bool:
	return host == _current and host is LedgerExplorer and is_instance_valid(host) \
		and host.is_inside_tree() and host.is_visible_in_tree() and not host.is_queued_for_deletion() \
		and not _has_pending_rt_attempt(_state) and not is_instance_valid(_build_workspace) and not _civil_save_held


func _goto_ledger() -> bool:
	if SkeletonGameState.escort_ledger_visit(_state).is_empty(): return false
	if not goto(SkeletonScreen.ESCORT_LEDGER, {"state": _state, "consumables": _consume_choices(_state, _item_defs)}): return false
	var restored: Dictionary = _current.call("configuration_result")
	if not restored.get("ok", false):
		_rt_mounted_diagnostic = "账房位置无法恢复；已保存的现场保留"
		_open_menu()
		return false
	return true


func _on_ledger_enter_requested(host: SkeletonScreen) -> void:
	if host != _current or not host is SkeletonEncounterTileScreen or not host.is_inside_tree() \
			or not host.is_visible_in_tree() or host.is_queued_for_deletion() or _has_pending_rt_attempt(_state) \
			or is_instance_valid(_build_workspace) or _civil_save_held: return
	var screen := host as SkeletonEncounterTileScreen
	var live := SkeletonEncounterTileCatalog.template_for(String(_state["player_tile"]), _encounter_source_tile(_state))
	if _state["player_tile"] != LedgerGeometry.TILE_ID or screen.encounter_template() != live \
			or not screen.escort_ledger_entry_available(): return
	var plan := SkeletonGameState.plan_enter_escort_ledger(_rt_sparring_transaction_base(), LedgerGeometry.definition())
	if not _commit_civilian_plan(plan): return
	_encounter_position = screen.player_position()
	_encounter_area_id = "exterior"
	_goto_ledger()


func _on_ledger_step_requested(direction: Vector2i, host: SkeletonScreen) -> void:
	if not _ledger_host_current(host) or not _ledger_step.is_empty() or not _civil_window_focused: return
	var probe := SkeletonGameState.probe_escort_ledger_step(_state, [direction.x, direction.y], LedgerGeometry.definition())
	if not probe.get("ok", false):
		host.call("show_diagnostic", "前方不可通行；请换一条路。")
		return
	if not host.call("begin_step", probe["from_cell"], probe["to_cell"], probe["duration_ticks"]): return
	_ledger_step = {"host": host.get_instance_id(), "from": probe["from_cell"].duplicate(),
		"to": probe["to_cell"].duplicate(), "direction": [direction.x, direction.y], "elapsed": 0,
		"duration": probe["duration_ticks"]}


func _advance_ledger_step() -> void:
	if _ledger_step.is_empty(): return
	if not _ledger_host_current(_current) or not _civil_window_focused: return
	if _current.get_instance_id() != _ledger_step["host"]:
		_ledger_step.clear()
		return
	_ledger_step["elapsed"] += 1
	_current.call("set_step_progress", float(_ledger_step["elapsed"]) / float(_ledger_step["duration"]))
	if _ledger_step["elapsed"] < _ledger_step["duration"]: return
	# Civil minutes can commit while walking. Re-probe the same completed anchor
	# and geometry at the deadline; neither an old whole-world hash nor pixels win.
	var plan := SkeletonGameState.plan_step_escort_ledger(_rt_sparring_transaction_base(),
		_ledger_step["direction"], _ledger_step["from"], LedgerGeometry.definition())
	if not plan.get("ok", false) or plan.get("duration_ticks") != _ledger_step["duration"] \
			or plan.get("visit_after", {}).get("cell") != _ledger_step["to"] or not _commit_civilian_plan(plan):
		_ledger_step.clear()
		_rt_mounted_diagnostic = "行走进度尚未保存；保留上一个已完成位置"
		_open_menu()
		return
	_ledger_step.clear()
	_current.call("finish_step", _state)


func _on_ledger_leave_requested(host: SkeletonScreen) -> void:
	if not _ledger_host_current(host) or not _ledger_step.is_empty(): return
	var visit := SkeletonGameState.escort_ledger_visit(_state)
	var plan := SkeletonGameState.plan_leave_escort_ledger(_rt_sparring_transaction_base(), visit["cell"], LedgerGeometry.definition())
	if not _commit_civilian_plan(plan): return
	# Cold Continue reconstructs this actual authored courtyard door, never an
	# arbitrary interior spawn. A same-run entry retains its exact nearby pose.
	if not _encounter_position.is_finite():
		var template := SkeletonEncounterTileCatalog.template_for(LedgerGeometry.TILE_ID, _encounter_source_tile(_state))
		var origin: Array = template["district_origin"]
		_encounter_position = Vector2(float(origin[0]), float(origin[1])) + SkeletonEncounterTileScreen.ESCORT_LEDGER_DOOR_LOCAL + Vector2(0, 24)
	_encounter_area_id = "exterior"
	_goto_encounter()


func _on_ledger_battle_requested(actor_id: String, host: SkeletonScreen) -> void:
	if not _ledger_host_current(host) or not _ledger_step.is_empty(): return
	var facts: Dictionary = host.call("context_facts")
	if facts.get("kind") != "battle" or facts.get("actor_id") != actor_id: return
	var plan := LedgerTransaction.begin(_rt_sparring_transaction_base(), actor_id)
	if not _commit_civilian_plan(plan):
		host.call("show_diagnostic", "交战尚未保存；现场保持原状。")
		return
	var mounted := _mount_saved_rt_sparring()
	if not mounted.get("ok", false):
		_rt_mounted_diagnostic = String(mounted.get("diagnostic", "账房战斗无法载入"))
		_open_menu()


func _on_ledger_manual_requested(host: SkeletonScreen) -> void:
	if not _ledger_host_current(host) or not _ledger_step.is_empty(): return
	var catalogs := BuildAdapter.load_catalogs(_state)
	var plan := SkeletonGameState.plan_claim_escort_ledger_manual(_rt_sparring_transaction_base(), catalogs["gear"])
	if not _commit_civilian_plan(plan):
		host.call("show_diagnostic", "残卷未能保存；账桌上的原物保留。")
		return
	host.call("sync_world", _state)
	host.call("show_diagnostic", "已取得追风纵残卷 · 打开行装研习，再编入武学牌组。")


func _on_ledger_menu_requested(host: SkeletonScreen) -> void:
	if not _ledger_host_current(host) or not _ledger_step.is_empty(): return
	_open_menu()


func _on_ledger_pending_menu_requested(generation: int, session: RtBattleSession, battle_id: String, attempt_seq: int) -> void:
	if not _mounted_rt_callback_current(generation, session, battle_id, attempt_seq): return
	var base := _rt_sparring_transaction_base()
	var prepared := LedgerTransaction.prepare(base)
	if not prepared.get("ok", false) or prepared["state"] != session.state \
			or not SaveManager.latest_matches(_save_dir, StateHash.of(base), SkeletonGameState.save_state_migrations()):
		_rt_mounted_retry("待续账房战斗尚未保存；保留当前进度")
		return
	_unmount_rt_session()
	_open_menu()


func _finish_ledger_exit() -> void:
	var base := _rt_sparring_transaction_base()
	var active: Dictionary = base[SkeletonGameState.ACTIVE_BATTLE_KEY]
	if active["return_context"] != _rt_mounted_return_context:
		_rt_mounted_retry("账房开战位置已变化；现场保留")
		return
	var projected := LedgerTransaction.project_terminal(base)
	if not projected.get("ok", false):
		_rt_mounted_retry(String(projected.get("diagnostic", "招式仍在结算")))
		return
	var settled := _settle_ledger_terminal(active["battle_id"], active["attempt_seq"], projected["outcome_hash"])
	if not settled.get("ok", false):
		_rt_mounted_retry(String(settled.get("diagnostic", "账房结算未保存")))
		return
	var receipt: Dictionary = settled["receipt"]
	_unmount_rt_session()
	if not _goto_ledger(): return
	_current.call("show_diagnostic", "交锋已结算 · 返回实际落脚处 · 战利品已入行囊" \
		if receipt["receipt_payload"]["outcome"]["world_result"] == "win" else "交锋已结算 · 气血与内力按实际终值保留")


func _settle_ledger_terminal(battle_id: String, attempt_seq: int, outcome_hash: String) -> Dictionary:
	var base := _rt_sparring_transaction_base()
	var prior := LedgerTransaction.lookup_receipt(base, battle_id, attempt_seq, outcome_hash)
	if not prior.get("ok", false): return prior
	if prior.get("found", false):
		if not SaveManager.latest_matches(_save_dir, StateHash.of(base), SkeletonGameState.save_state_migrations()):
			return {"ok": false, "diagnostic": "账房结算回执的存档已变化"}
		return prior
	var active: Dictionary = base.get(SkeletonGameState.ACTIVE_BATTLE_KEY, {})
	if not _is_ledger_rt_active(active) or active["battle_id"] != battle_id or active["attempt_seq"] != attempt_seq:
		return {"ok": false, "diagnostic": "账房结算身份已变化"}
	var plan := LedgerTransaction.settle(base)
	if not plan.get("ok", false): return plan
	if plan["outcome_hash"] != outcome_hash or not _commit_civilian_plan(plan):
		return {"ok": false, "diagnostic": "账房结算保存失败；原有进度保留"}
	return {"ok": true, "already_settled": false, "receipt": plan["receipt"]}


## Pure source poses independently prove this local interaction's actual reach.
func _bamboo_action_reachable(action: Dictionary) -> bool:
	if _bamboo_context == null or _bamboo_live_visit.is_empty() or not _current is SkeletonEncounterTileScreen \
			or not (_current as SkeletonEncounterTileScreen).bamboo_owned_exterior(): return false
	var id: String = {"林间哨探": "scout", "巡林劫匪": "raider"}.get(action.get("actor_name", ""), "")
	if id.is_empty(): return false
	var projection := BambooFieldVisit.project(_bamboo_context, _bamboo_live_visit)
	if projection.is_empty(): return false
	var player: Array = projection["player"]["body_subpx"]
	var actor: Array = projection["actors"][id]["body_subpx"]
	# Match the public source sizes and the view's 0.5/0.72 actor hotspot.
	var physical := _bamboo_context.snapshot()
	var player_size: Array = physical["player_size_subpx"]
	var actor_size: Array = physical["actor_size_subpx"]
	var dx: int = player[0] + int(player_size[0]) / 2 - actor[0] - int(actor_size[0]) / 2
	var dy: int = player[1] + int(player_size[1]) / 2 - actor[1] - int(actor_size[1]) * 72 / 100
	return dx * dx + dy * dy <= 58000 * 58000


func _begin_bamboo_pending(trigger_id: String) -> Dictionary:
	var base := _rt_sparring_transaction_base()
	var planned := BambooTransaction.begin(base, trigger_id)
	if not planned.get("ok", false):
		_rt_mounted_diagnostic = String(planned.get("diagnostic", "竹道现场无法开战"))
		return planned
	if planned["pre_state_hash"] != StateHash.of(base) or not _commit_ordinary(planned["candidate_state"], null, false):
		return {"ok": false, "diagnostic": "竹道开战保存失败；现场与随机游标保留"}
	_world_rng = null
	_bamboo_live_visit = SkeletonGameState.bamboo_field_visit(_state)
	return {"ok": true, "diagnostic": ""}


func _on_bamboo_pending_menu_requested(generation: int, session: RtBattleSession, battle_id: String, attempt_seq: int) -> void:
	if not _mounted_rt_callback_current(generation, session, battle_id, attempt_seq): return
	var base := _rt_sparring_transaction_base()
	var prepared := BambooTransaction.prepare(base)
	if not prepared.get("ok", false) or prepared["state"] != session.state \
			or not SaveManager.latest_matches(_save_dir, StateHash.of(base), SkeletonGameState.save_state_migrations()):
		_rt_mounted_retry("待续竹道战斗尚未保存；保留当前进度")
		return
	_unmount_rt_session()
	_open_menu()


func _finish_bamboo_exit() -> void:
	var base := _rt_sparring_transaction_base()
	var active: Dictionary = base[SkeletonGameState.ACTIVE_BATTLE_KEY]
	if active["return_context"] != _rt_mounted_return_context:
		_rt_mounted_retry("竹道开战位置已变化；现场保留")
		return
	var projected := BambooTransaction.project_terminal(base)
	if not projected.get("ok", false):
		_rt_mounted_retry(String(projected.get("diagnostic", "招式仍在结算")))
		return
	var settled := _settle_bamboo_terminal(active["battle_id"], active["attempt_seq"], projected["outcome_hash"])
	if not settled.get("ok", false):
		_rt_mounted_retry(String(settled.get("diagnostic", "竹道结算未保存")))
		return
	var receipt: Dictionary = settled["receipt"]
	_unmount_rt_session()
	_encounter_area_id = "exterior"
	_encounter_arrival_port_id = ""
	_bamboo_was_interior = false
	_bamboo_live_visit = SkeletonGameState.bamboo_field_visit(_state)
	if not SkeletonGameState.can_act(_state):
		_goto_world()
		return
	var won: bool = receipt["receipt_payload"]["outcome"]["world_result"] == "win"
	_goto_encounter("胜出 · 战利品已入行囊" if won else "交锋已结算 · 保留实际消耗")


func _settle_bamboo_terminal(battle_id: String, attempt_seq: int, outcome_hash: String) -> Dictionary:
	var base := _rt_sparring_transaction_base()
	var prior := BambooTransaction.lookup_receipt(base, battle_id, attempt_seq, outcome_hash)
	if not prior.get("ok", false): return prior
	if prior.get("found", false):
		if not SaveManager.latest_matches(_save_dir, StateHash.of(base), SkeletonGameState.save_state_migrations()):
			return {"ok": false, "diagnostic": "竹道结算回执的存档已变化"}
		return prior
	var active: Dictionary = base.get(SkeletonGameState.ACTIVE_BATTLE_KEY, {})
	if not _is_bamboo_rt_active(active) or active["battle_id"] != battle_id or active["attempt_seq"] != attempt_seq:
		return {"ok": false, "diagnostic": "竹道结算身份已变化"}
	var plan := BambooTransaction.settle(base)
	if not plan.get("ok", false): return plan
	if plan["outcome_hash"] != outcome_hash or not _commit_civilian_plan(plan):
		return {"ok": false, "diagnostic": "竹道结算保存失败；原有进度保留"}
	return {"ok": true, "already_settled": false, "receipt": plan["receipt"]}


func _on_continue_requested() -> void:
	if is_instance_valid(_rt_mounted_session):
		push_error("SkeletonMain: mounted realtime sparring must Exit before Continue")
		return
	if _future_save_blocks_start():
		push_error("SkeletonMain: 当前存档来自更新版本；拒绝继续")
		_open_menu()
		return
	var loaded: Dictionary = _peek_save()
	if loaded.is_empty():
		_open_menu()
		return
	_state = loaded
	_last_saved_state = loaded.duplicate(true)
	_world_rng = null   # 采纳读档 state → 弃旧世界流，惰性首用时据 _state 存档游标重建（finding #1）
	_rich_market_receipt_text = ""
	_qinghe_consume_receipt = {}
	_consume_pending = false
	_qinghe_resident_violence_receipt = {}
	_qinghe_resident_violence_pending = false
	if _reject_pending_rt_attempt("继续普通世界"):
		return
	if not _expand_qinghe_world_if_safe() or not _upgrade_civil_life_if_safe():
		_open_menu()
		return
	_reset_local_map_navigation()
	if _uses_hex_local_maps(_state) and _goto_current_local_map():
		_restore_civil_response_continue_pose()
		return
	if _uses_town_scene(_state):
		_goto_town()
		_restore_civil_response_continue_pose()
	else:
		_goto_world()


func _restore_civil_response_continue_pose() -> void:
	if _current is SkeletonQingheTownScreen and _state.get("qinghe_town", {}).get("schema_version") in [4, 5, 6, 7]:
		if not (_current as SkeletonQingheTownScreen).restore_civilian_act_bookmark(_state["qinghe_town"]["player_local_pose"]):
			_rt_mounted_diagnostic = "已保存的现场位置无法恢复"
			# A failed source restore is evidence, never permission to replace the
			# saved pose with the freshly instantiated Town's default spawn.
			_drop_current()
			_open_menu()
			return
		_refresh_civil_projection()
		_begin_civil_pursuit_if_ready()


func _future_save_blocks_start() -> bool:
	return SaveManager.latest_readable_version(_save_dir) > SaveManager.CURRENT_SAVE_VERSION


# ---------- 屏生命周期 ----------

## Local modal lifecycle and correlation; GameState owns plans, Main owns disk CAS.
func _on_build_workspace_requested(host: SkeletonScreen) -> void:
	_open_build_workspace(host)


## Quotes identify real offers or owned instances; view rows carry no selection.
func _rich_market_projection() -> Dictionary:
	var base := StateHash.of(_state)
	var catalog: Dictionary = BuildAdapter.load_catalogs(_state)["gear"]
	_rich_market_session = "market.%d.%s" % [get_instance_id(), base]
	_rich_market_quotes.clear()
	var content := String(catalog.get("content_hash", ""))
	var projected := {"schema_version": 1, "session_id": _rich_market_session,
		"base_binding": base, "content_binding": content, "rows": []}
	if not _rich_build_enabled(_state) or not bool(catalog.get("ok", false)):
		return projected
	for offer_id: String in RichMarket.buy_offer_ids(catalog):
		var quote := RichMarket.buy_offer(_state, offer_id, catalog)
		if not bool(quote.get("ok", false)):
			continue
		var label := _item_name(catalog["item_defs"], quote["definition_id"])
		if not String(quote["fixed_option_id"]).is_empty():
			label += "（" + String(catalog["affix_defs"][quote["fixed_option_id"]]["display_name"]) + "）"
		_add_rich_market_quote(projected, "buy:" + offer_id, "buy", offer_id,
			quote, "购入 " + label, "市集定价 · 每次一件", bool(quote["affordable"]))
	var inventory: Dictionary = _state[SkeletonGameState.INVENTORY_KEY]
	var instances: Array = inventory["instances"].keys()
	instances.sort()
	for id: String in instances:
		var selection := {"kind": "instance", "instance_id": id}
		var quote := RichMarket.sell_offer(_state, selection, catalog)
		if not bool(quote.get("ok", false)):
			continue
		var record: Dictionary = inventory["instances"][id]
		var label := _item_name(catalog["item_defs"], record["definition_id"])
		var variants: PackedStringArray = []
		for affix: Dictionary in record["resolved_affixes"]:
			variants.append(catalog["affix_defs"][affix["id"]]["display_name"])
		if not variants.is_empty():
			label += "（" + "、".join(variants) + "）"
		label += " · 编号" + str(id.trim_prefix(RichInventory.INSTANCE_PREFIX).to_int())
		_add_rich_market_quote(projected, "sell:" + id, "sell", selection,
			quote, "售出 " + label, "未装备的自有物品", true)
	var stacks: Array = inventory["stack_counts"].keys()
	stacks.sort()
	for id: String in stacks:
		if int(inventory["stack_counts"][id]) < 1:
			continue
		var selection := {"kind": "stack", "definition_id": id, "quantity": 1}
		var quote := RichMarket.sell_offer(_state, selection, catalog)
		if bool(quote.get("ok", false)):
			_add_rich_market_quote(projected, "sell:" + id, "sell", selection, quote,
				"售出 " + _item_name(catalog["item_defs"], id), "持有 %d · 每次一件" % inventory["stack_counts"][id], true)
	return projected


func _add_rich_market_quote(projected: Dictionary, row_id: String, side: String, selection: Variant,
		quote: Dictionary, label: String, detail: String, enabled: bool) -> void:
	var binding := StateHash.of({"session_id": projected["session_id"], "base_binding": projected["base_binding"],
		"content_binding": projected["content_binding"], "row_id": row_id, "side": side, "selection": selection, "quote": quote})
	_rich_market_quotes[row_id] = {"side": side, "selection": selection, "quote_binding": binding, "quote": quote.duplicate(true)}
	projected["rows"].append({"row_id": row_id, "label": label, "detail": detail, "price": quote["unit_price"],
		"enabled": enabled, "reason": "" if enabled else "铜钱不足", "quote_binding": binding})


func _on_rich_market_requested(request: Dictionary, host: SkeletonQingheTownScreen) -> void:
	if host != _current or not is_instance_valid(host) or not host.is_inside_tree() \
			or not host.is_visible_in_tree() or host.is_queued_for_deletion() \
			or not host.market_context_allowed() or _reject_pending_rt_attempt("市集交易"):
		return
	if not RichMartialCatalog.exact(request, ["schema_version", "session_id", "request_id", "base_binding", "content_binding", "row_id", "quote_binding"]) \
			or typeof(request["schema_version"]) != TYPE_INT or request["schema_version"] != 1:
		return
	for key: String in ["session_id", "request_id", "base_binding", "content_binding", "row_id", "quote_binding"]:
		if not request[key] is String or request[key].is_empty() or request[key].length() > 4096:
			return
	var id: String = request["session_id"] + ":" + request["request_id"]
	var payload_hash := StateHash.of(request)
	if _rich_market_requests.has(id):
		return # A completed or failed same-ID request never allocates twice.
	var current := _rich_market_projection()
	if request["session_id"] != current["session_id"] or request["base_binding"] != current["base_binding"] \
			or request["content_binding"] != current["content_binding"] or not _rich_market_quotes.has(request["row_id"]):
		return
	var quote: Dictionary = _rich_market_quotes[request["row_id"]]
	if request["quote_binding"] != quote["quote_binding"]:
		return
	if _rich_market_requests.size() >= 128:
		_rich_market_requests.erase(_rich_market_requests.keys()[0])
	_rich_market_requests[id] = payload_hash
	var catalog: Dictionary = BuildAdapter.load_catalogs(_state)["gear"]
	var plan: Dictionary = RichMarket.plan_buy_v2(_state, quote["selection"], catalog) \
		if quote["side"] == "buy" else RichMarket.plan_sell_v2(_state, quote["selection"], catalog)
	if not bool(plan.get("ok", false)) or plan["pre_state_hash"] != StateHash.of(_state) or not host.market_context_allowed():
		return
	if not _commit_ordinary(plan["candidate_state"], null, false):
		_rich_market_receipt_text = "交易未保存，铜钱与物品保持原样。"
	else:
		_world_rng = null
		_rich_market_receipt_text = "%s · 铜钱 %d→%d" % ["购入已保存" if quote["side"] == "buy" else "售出已保存", plan["receipt"]["coin_before"], plan["receipt"]["coin_after"]]
	if host == _current and is_instance_valid(host):
		host.refresh_civil_context(_town_context())


func _present_rich_d01_readiness(encounter: SkeletonEncounterTileScreen) -> void:
	var source := WorldEncounterRegistry.plan_start(_state, D01Readiness.TRIGGER_ID)
	var reward := WorldEncounterRewards.describe(D01Readiness.TRIGGER_ID)
	var resources := {"hp": SkeletonGameState.player_hp(_state), "hp_max": SkeletonGameState.player_hp_max(_state),
		"qi": _state["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY], "qi_cap": _state["player"]["stats"]["inner"]}
	var roster: Array = []
	var names: Array[String] = []
	var arena_summary := "当前构筑或战场来源不可用"
	var route_ready := bool(source.get("ok", false)) and bool(reward.get("ok", false))
	if route_ready:
		var scenario: Dictionary = source["request"]["setup_snapshot"]["scenario"]
		var template := SkeletonWorldEncounter.load_template(D01Readiness.ENCOUNTER_ID)
		var carrier: EncounterSetup = SkeletonWorldEncounter.assemble(_state["player"], template) if template != null else null
		var source_names: Dictionary = {}
		if carrier != null:
			for source_unit: Dictionary in carrier.to_dict()["units"]:
				source_names[source_unit["id"]] = source_unit["character"]["display_name"]
		for unit: Dictionary in scenario["units"]:
			if not source_names.has(unit["unit_id"]):
				route_ready = false
				roster.clear()
				break
			roster.append({"display_name": source_names[unit["unit_id"]], "hp": unit["stats"]["hp"]})
		if route_ready:
			arena_summary = "战场：%d×%d · 墓门、石阶与浅渠石桥" % [scenario["width"], scenario["height"]]
	var catalog: Dictionary = BuildAdapter.load_catalogs(_state)["gear"]
	if bool(catalog.get("ok", false)):
		for slot: String in RichInventory.EQUIP_SLOTS:
			var id: String = _state["inventory"]["equipped"][slot]
			if not id.is_empty():
				names.append(_item_name(catalog["item_defs"], _state["inventory"]["instances"][id]["definition_id"]))
	var view := D01_READINESS_VIEW.instantiate() as D01EncounterReadinessView
	encounter.add_child(view)
	view.z_index = 20
	_d01_readiness_view = view
	encounter.set_readiness_overlay_open(true)
	view.close_requested.connect(_on_d01_readiness_closed)
	view.present_ordinary_preview(resources, roster, names, route_ready, arena_summary)


func _open_build_workspace(host: SkeletonScreen) -> void:
	if host != _current or not is_instance_valid(host) or not host.is_inside_tree() \
			or not host.is_visible_in_tree() or host.is_queued_for_deletion() \
			or not _rich_build_enabled(_state) or _has_pending_rt_attempt(_state) \
			or _civil_save_held \
			or is_instance_valid(_build_workspace) or is_instance_valid(_d01_readiness_view):
		return
	if not host.has_method("build_workspace_context_allowed") or not bool(host.call("build_workspace_context_allowed")):
		return
	_build_generation += 1
	_build_session_id = "build.%d.%d" % [_build_generation, host.get_instance_id()]
	var projected := BuildAdapter.workspace(_state, _build_session_id)
	if not BuildDTO.validate(projected.get("dto", {})).is_empty():
		return
	_build_host = host
	_build_quotes = projected["quotes"].duplicate(true)
	_build_requests.clear()
	_build_workspace = BUILD_WORKSPACE_SCENE.instantiate() as BuildWorkspaceView
	var view := _build_workspace
	for pair: Array in [["preview_requested", "preview"], ["profile_save_requested", "save"],
			["profile_apply_requested", "apply"], ["profile_delete_requested", "delete"],
			["learning_requested", "learn"], ["meridian_unlock_requested", "unlock"]]:
		view.connect(pair[0], _on_build_workspace_intent.bind(pair[1], _build_session_id, view))
	view.closed.connect(_close_build_workspace)
	view.configure(projected["dto"])
	view.set_process_input(false)
	var mount: Node = host.get_node("HUD") if host is SkeletonQingheTownScreen else host
	mount.add_child(view)
	view.set_process_input(false)
	host.call("set_build_workspace_open", true, view)
	_civil_tick_phase = 0
	_refresh_build_host_hold()


func _build_session_matches(session: String, view: BuildWorkspaceView) -> bool:
	return session == _build_session_id and view == _build_workspace \
		and is_instance_valid(view) and view.is_inside_tree() and view.is_visible_in_tree() \
		and not view.is_queued_for_deletion() and _build_host == _current \
		and is_instance_valid(_build_host) and _build_host.is_inside_tree() \
		and _build_host.is_visible_in_tree() and not _build_host.is_queued_for_deletion()


func _refresh_build_host_hold() -> void:
	var held := _civil_save_held or is_instance_valid(_build_workspace)
	if _current is SkeletonQingheTownScreen:
		(_current as SkeletonQingheTownScreen).set_civil_time_hold(held)
	elif _current is SkeletonEncounterTileScreen:
		(_current as SkeletonEncounterTileScreen).set_civil_time_hold(held)
	elif _current is LedgerExplorer or _current is CompanionExplorer:
		_current.call("set_civil_time_hold", held)


func _close_build_workspace(refresh: bool = true) -> void:
	var previous := _build_workspace
	var host := _build_host
	_build_generation += 1
	_build_workspace = null
	_build_host = null
	_build_session_id = ""
	_build_quotes.clear()
	_build_requests.clear()
	_build_failed_operation.clear()
	_clear_build_retry()
	if is_instance_valid(previous):
		previous.reset_input_latches()
		previous.hide()
		previous.queue_free()
	if is_instance_valid(host) and host == _current and host.has_method("set_build_workspace_open"):
		host.call("set_build_workspace_open", false, null)
	_civil_tick_phase = 0
	_refresh_build_host_hold()
	if refresh and is_instance_valid(host) and host == _current:
		_refresh_build_host_context()


func _refresh_build_host_context() -> void:
	if _current is SkeletonQingheTownScreen:
		(_current as SkeletonQingheTownScreen).refresh_civil_context(_town_context())
	elif _current is SkeletonEncounterTileScreen:
		(_current as SkeletonEncounterTileScreen).refresh_civil_context(encounter_context(_state))
	elif _current is SkeletonWorldScreen:
		(_current as SkeletonWorldScreen).refresh_build_context(world_context(_state, _crime_defs,
			_item_defs, _status_names, [], false, _status_resists, _loot_tables, _combat_libs))
	elif _current is LedgerExplorer or _current is CompanionExplorer:
		_current.call("sync_world", _state)


func _on_build_workspace_intent(request: Dictionary, kind: String, session: String, view: BuildWorkspaceView) -> void:
	if not _build_session_matches(session, view) or _civil_save_held:
		return
	if not BuildAdapter.validate_intent(request, kind).is_empty() or request["session_id"] != session:
		return
	if kind == "preview":
		if _build_failed_operation.is_empty():
			view.receive_preview(BuildAdapter.preview(_state, request, session))
		return
	var id: String = request["request_id"]
	var payload_hash := StateHash.of({"kind": kind, "request": request})
	if _build_requests.has(id):
		var previous: Dictionary = _build_requests[id]
		if previous["payload_hash"] != payload_hash:
			_build_send_result(request, "rejected", "请求编号已用于另一项操作", "", null, false)
		elif previous.has("result"):
			view.receive_commit_result(previous["result"].duplicate(true))
		return
	if not _build_failed_operation.is_empty():
		return
	if _build_requests.size() >= 128:
		_build_requests.erase(_build_requests.keys()[0])
	_build_requests[id] = {"payload_hash": payload_hash, "kind": kind}
	var planned := _build_plan(request, kind)
	if not bool(planned.get("ok", false)):
		_build_send_result(request, "rejected", String(planned.get("diagnostic", "配置请求不可用")), "", null)
		return
	_commit_build_plan(request, kind, planned)


func _build_plan(request: Dictionary, kind: String) -> Dictionary:
	var facts := BuildAdapter.workspace(_state, _build_session_id)
	if not bool(facts.get("ok", false)) or facts["dto"]["mode"] != "ready" \
			or request["base_binding"] != facts["dto"]["base_binding"] \
			or request["content_binding"] != facts["dto"]["content_binding"]:
		return {"ok": false, "diagnostic": "持有记录或来源已变化，请重新打开配置"}
	var catalogs := BuildAdapter.load_catalogs(_state)
	var catalog: Dictionary = catalogs["gear"]
	var martial: Dictionary = catalogs["martial"]
	if kind in ["save", "apply"]:
		var preview_request := request.duplicate(true)
		preview_request.erase("name")
		preview_request["edit"] = null
		var preview := BuildAdapter.preview(_state, preview_request, _build_session_id)
		if preview["status"] != "valid" or not bool(preview[kind]["enabled"]):
			return {"ok": false, "diagnostic": "所选构筑尚未通过实际来源验证"}
		if kind == "save":
			return SkeletonGameState.plan_save_rich_profile(_state, request["selection"], request["name"], request["profile_id"], catalog, martial, facts["timing_context"])
		return SkeletonGameState.plan_apply_rich_build(_state, request["selection"], request["profile_id"], catalog, martial, facts["timing_context"])
	if kind == "delete":
		return SkeletonGameState.plan_delete_rich_profile(_state, request["profile_id"], catalog)
	var quote: Dictionary = facts["quotes"]["learning"].get(request.get("source_action_id", ""), {}) \
		if kind == "learn" else facts["quotes"]["meridian"].get(request.get("node_id", ""), {})
	if quote.is_empty() or not bool(quote["enabled"]) or request["quote_binding"] != quote["quote_binding"]:
		return {"ok": false, "diagnostic": "研习凭据已失效或不属于自有典籍"}
	return SkeletonGameState.plan_study_rich_manual(_state, quote["manual_id"], catalog, martial)


func _commit_build_plan(request: Dictionary, kind: String, plan: Dictionary) -> void:
	if not is_instance_valid(_build_workspace) or plan.get("pre_state_hash", "") != StateHash.of(_state) or not plan.get("candidate_state") is Dictionary:
		return
	var session := _build_session_id
	var view := _build_workspace
	var no_change := StateHash.of(plan["candidate_state"]) == StateHash.of(_state)
	if not _commit_ordinary(plan["candidate_state"], null, false):
		if _build_session_matches(session, view):
			_build_failed_operation = {"request": request.duplicate(true), "kind": kind, "plan": plan.duplicate(true)}
			_show_build_retry()
		return
	if not _build_session_matches(session, view):
		return
	_world_rng = null
	_build_failed_operation.clear()
	_clear_build_retry()
	var refreshed := BuildAdapter.workspace(_state, session)
	_build_quotes = refreshed["quotes"].duplicate(true)
	_build_send_result(request, "no_change" if no_change else "committed", "", String(plan.get("receipt", {}).get("profile_id", "")), refreshed["dto"])
	_refresh_build_host_context()


func _build_send_result(request: Dictionary, status: String, diagnostic: String, profile_id: String, projection: Variant, cache_result: bool = true) -> void:
	var result := {"schema_version": 1, "session_id": request["session_id"], "request_id": request["request_id"], "draft_revision": request["draft_revision"],
		"status": status, "diagnostic": diagnostic, "receipt_id": StateHash.of([request["session_id"], request["request_id"], status, StateHash.of(_state)]),
		"profile_id": profile_id, "projection": projection}
	if cache_result and _build_requests.has(request["request_id"]):
		_build_requests[request["request_id"]]["result"] = result.duplicate(true)
	if is_instance_valid(_build_workspace):
		_build_workspace.receive_commit_result(result)


func _retry_build_save() -> void:
	if _build_failed_operation.is_empty() or not is_instance_valid(_build_workspace):
		return
	var failed := _build_failed_operation.duplicate(true)
	var fresh := _build_plan(failed["request"], failed["kind"])
	if not bool(fresh.get("ok", false)) or StateHash.of(fresh["candidate_state"]) != StateHash.of(failed["plan"]["candidate_state"]) \
			or fresh["pre_state_hash"] != failed["plan"]["pre_state_hash"]:
		return
	_commit_build_plan(failed["request"], failed["kind"], fresh)


func _resume_build_editing() -> void:
	if _build_failed_operation.is_empty():
		return
	var request: Dictionary = _build_failed_operation["request"].duplicate(true)
	_build_failed_operation.clear()
	_clear_build_retry()
	_build_send_result(request, "save_failed", "保存未完成，原有配置保留；可继续编辑或返回菜单读取", "", null)


func _clear_build_retry() -> void:
	_build_retry_controls.clear()
	_build_retry_held.clear()
	if is_instance_valid(_build_retry_layer):
		_build_retry_layer.queue_free()
	_build_retry_layer = null


func _show_build_retry() -> void:
	_clear_build_retry()
	_build_workspace.reset_input_latches()
	_build_retry_layer = CanvasLayer.new()
	_build_retry_layer.layer = 101
	add_child(_build_retry_layer)
	var blocker := Control.new()
	blocker.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	blocker.mouse_filter = Control.MOUSE_FILTER_STOP
	_build_retry_layer.add_child(blocker)
	var panel := PanelContainer.new()
	panel.position = Vector2(104, 82)
	panel.size = Vector2(432, 196)
	blocker.add_child(panel)
	var box := VBoxContainer.new()
	panel.add_child(box)
	var label := Label.new()
	label.text = "配置保存未完成，探索已暂停。\n原有配置、物品和草稿保留。"
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	box.add_child(label)
	for pair: Array in [["重试保存", _retry_build_save], ["返回编辑", _resume_build_editing], ["返回菜单", _open_menu]]:
		var button := Button.new()
		button.text = pair[0]
		button.pressed.connect(pair[1])
		box.add_child(button)
		_build_retry_controls.append(button)
	_build_retry_controls[0].grab_focus()


func _build_modal_input(event: InputEvent) -> void:
	if not _civil_window_focused or not is_instance_valid(_build_workspace) or get_viewport().is_input_handled():
		return
	if _build_failed_operation.is_empty():
		_build_workspace.handle_modal_input(event)
		return
	var joy_key := Vector2i(-1, -1)
	if event is InputEventJoypadButton:
		joy_key = Vector2i(event.device, event.button_index)
		if not event.is_pressed():
			_build_retry_held.erase(joy_key)
	if not event.is_pressed() or event is InputEventMouseButton or event is InputEventMouseMotion:
		return
	get_viewport().set_input_as_handled()
	if event.is_echo() or (joy_key.x >= 0 and _build_retry_held.has(joy_key)) or _build_retry_controls.size() != 3:
		return
	if joy_key.x >= 0:
		_build_retry_held[joy_key] = true
	var index := maxi(0, _build_retry_controls.find(get_viewport().gui_get_focus_owner()))
	if event.is_action(&"ui_up") or event.is_action(&"ui_left") or joy_key.y in [JOY_BUTTON_DPAD_UP, JOY_BUTTON_DPAD_LEFT]:
		_build_retry_controls[(index + 2) % 3].grab_focus()
	elif event.is_action(&"ui_down") or event.is_action(&"ui_right") or joy_key.y in [JOY_BUTTON_DPAD_DOWN, JOY_BUTTON_DPAD_RIGHT]:
		_build_retry_controls[(index + 1) % 3].grab_focus()
	elif event.is_action(&"ui_accept") or joy_key.y == JOY_BUTTON_A:
		_build_retry_controls[index].pressed.emit()
	elif event.is_action(&"ui_cancel") or joy_key.y == JOY_BUTTON_B:
		_resume_build_editing()


static func _rich_build_enabled(state: Dictionary) -> bool:
	return RichInventory.is_valid(state.get(SkeletonGameState.INVENTORY_KEY, {})) and state.has(SkeletonGameState.MARTIAL_BUILD_KEY)



func _connect(s: SkeletonScreen) -> void:
	if s is SkeletonMenuScreen:
		(s as SkeletonMenuScreen).training_requested.connect(_on_training_requested.bind(s))
	s.build_workspace_requested.connect(_on_build_workspace_requested.bind(s))
	s.navigate_requested.connect(_on_navigate_requested)
	s.quit_requested.connect(_on_quit_requested)
	s.new_game_requested.connect(_on_new_game_requested)
	s.continue_requested.connect(_on_continue_requested)
	s.resume_rt_requested.connect(_on_resume_rt_requested)
	s.world_requested.connect(_on_resume_current_world_requested if s is SkeletonMenuScreen \
		else _on_world_requested)
	# The world map's confirmed route opens the interruptible midpoint map; only
	# the midpoint screen can submit the existing atomic movement transaction.
	if s is SkeletonWorldScreen:
		s.move_requested.connect(_on_journey_requested)
	else:
		s.move_requested.connect(_on_move_requested)
	s.caravan_activity_requested.connect(_on_caravan_activity_requested)
	s.encounter_enter_requested.connect(_on_encounter_enter_requested)
	s.encounter_action_requested.connect(_on_encounter_action_requested)
	if s is SkeletonEncounterTileScreen:
		(s as SkeletonEncounterTileScreen).rt_readiness_requested.connect(
			_on_d01_readiness_requested)
		(s as SkeletonEncounterTileScreen).escort_ledger_enter_requested.connect(_on_ledger_enter_requested.bind(s))
		(s as SkeletonEncounterTileScreen).adjacent_edge_requested.connect(_on_adjacent_edge_requested.bind(s))
	if s is CompanionExplorer:
		s.connect("step_requested", _on_companion_step_requested.bind(s))
		s.connect("exit_requested", _on_companion_leave_requested.bind(s))
		s.connect("battle_requested", _on_companion_battle_requested.bind(s))
		s.connect("menu_requested", _on_companion_menu_requested.bind(s))
	if s is LedgerExplorer:
		s.connect("step_requested", _on_ledger_step_requested.bind(s))
		s.connect("leave_requested", _on_ledger_leave_requested.bind(s))
		s.connect("battle_requested", _on_ledger_battle_requested.bind(s))
		s.connect("ledger_requested", _on_ledger_manual_requested.bind(s))
		s.connect("menu_requested", _on_ledger_menu_requested.bind(s))
	s.encounter_exit_requested.connect(_on_encounter_exit_requested)
	s.crime_requested.connect(_on_crime_requested)
	s.scavenge_requested.connect(_on_scavenge_requested)
	s.equip_requested.connect(_on_equip_requested)
	s.unequip_requested.connect(_on_unequip_requested)
	s.build_requested.connect(_on_build_requested)
	s.learn_requested.connect(_on_learn_requested)
	s.consume_requested.connect(_on_consume_requested)
	s.market_requested.connect(_on_market_requested)
	s.boss_requested.connect(_on_boss_requested)
	s.rally_requested.connect(_on_rally_requested)
	if s is SkeletonWorldScreen:
		(s as SkeletonWorldScreen).rival_preflight_requested.connect(
			_on_world_rival_preflight_requested)
	if s is SkeletonQingheTownScreen:
		s.connect("lu_qing_departure_requested", _on_lu_qing_departure_requested.bind(s))
		s.connect("lu_qing_rest_requested", _on_lu_qing_rest_requested.bind(s))
		(s as SkeletonQingheTownScreen).rich_market_requested.connect(_on_rich_market_requested.bind(s))
		(s as SkeletonQingheTownScreen).town_scavenge_requested.connect(_on_scavenge_requested)
		(s as SkeletonQingheTownScreen).rival_requested.connect(_on_rival_requested)
		(s as SkeletonQingheTownScreen).disturb_requested.connect(_on_qinghe_disturb_requested)
		(s as SkeletonQingheTownScreen).violent_requested.connect(_on_qinghe_resident_violent_requested)
		(s as SkeletonQingheTownScreen).a_he_tea_requested.connect(_on_a_he_tea_requested)
		(s as SkeletonQingheTownScreen).qinghe_inn_rest_requested.connect(_on_qinghe_inn_rest_requested)
		(s as SkeletonQingheTownScreen).qinghe_civil_sleep_requested.connect(_on_qinghe_civil_sleep_requested)
		(s as SkeletonQingheTownScreen).town_exit_requested.connect(_on_town_exit_requested)


## 摘掉当前屏。**remove_child（立即）+ queue_free（延迟到帧尾）而非 free()**：goto 通常从当前屏自己的
## 按钮回调里被调起 —— 立即 free 会让引擎返回到已析构对象的信号处理里 = use-after-free，表现为原生
## signal 11 而非 SCRIPT ERROR（FEASIBILITY §headless 验证闭环点名的坑）。queue_free 让它活到帧尾，
## 回调安全返回；remove_child 立即生效，故换屏后 current_screen_id() 当场即新值，不必等一帧。
## 摘屏前先断信号，防旧屏（帧尾才死）触发幽灵跳转。
func _drop_current() -> void:
	_ledger_step.clear()
	_companion_step.clear()
	_close_build_workspace(false)
	_rich_market_session = ""
	_rich_market_quotes.clear()
	_rich_market_requests.clear()
	_rich_market_receipt_text = ""
	if _current == null:
		return
	if is_instance_valid(_world_sparring_preflight_view):
		if _world_sparring_preflight_view.close_requested.is_connected(
				_on_world_rival_preflight_close_requested):
			_world_sparring_preflight_view.close_requested.disconnect(
				_on_world_rival_preflight_close_requested)
		_world_sparring_preflight_view.queue_free()
	_world_sparring_preflight_view = null
	if is_instance_valid(_d01_readiness_view):
		if _d01_readiness_view.close_requested.is_connected(_on_d01_readiness_closed):
			_d01_readiness_view.close_requested.disconnect(_on_d01_readiness_closed)
		_d01_readiness_view.queue_free()
	_d01_readiness_view = null
	_current.build_workspace_requested.disconnect(_on_build_workspace_requested.bind(_current))
	_current.navigate_requested.disconnect(_on_navigate_requested)
	_current.quit_requested.disconnect(_on_quit_requested)
	_current.new_game_requested.disconnect(_on_new_game_requested)
	_current.continue_requested.disconnect(_on_continue_requested)
	_current.resume_rt_requested.disconnect(_on_resume_rt_requested)
	if _current.world_requested.is_connected(_on_resume_current_world_requested):
		_current.world_requested.disconnect(_on_resume_current_world_requested)
	if _current.world_requested.is_connected(_on_world_requested):
		_current.world_requested.disconnect(_on_world_requested)
	if _current.move_requested.is_connected(_on_move_requested):
		_current.move_requested.disconnect(_on_move_requested)
	if _current.move_requested.is_connected(_on_journey_requested):
		_current.move_requested.disconnect(_on_journey_requested)
	_current.caravan_activity_requested.disconnect(_on_caravan_activity_requested)
	_current.encounter_enter_requested.disconnect(_on_encounter_enter_requested)
	_current.encounter_action_requested.disconnect(_on_encounter_action_requested)
	if _current is SkeletonEncounterTileScreen:
		(_current as SkeletonEncounterTileScreen).rt_readiness_requested.disconnect(
			_on_d01_readiness_requested)
		(_current as SkeletonEncounterTileScreen).escort_ledger_enter_requested.disconnect(_on_ledger_enter_requested.bind(_current))
		(_current as SkeletonEncounterTileScreen).adjacent_edge_requested.disconnect(_on_adjacent_edge_requested.bind(_current))
	if _current is CompanionExplorer:
		for pair: Array in [["step_requested", _on_companion_step_requested], ["exit_requested", _on_companion_leave_requested],
				["battle_requested", _on_companion_battle_requested], ["menu_requested", _on_companion_menu_requested]]:
			var callback: Callable = (pair[1] as Callable).bind(_current)
			if _current.is_connected(pair[0], callback): _current.disconnect(pair[0], callback)
	if _current is LedgerExplorer:
		for pair: Array in [["step_requested", _on_ledger_step_requested], ["leave_requested", _on_ledger_leave_requested],
				["battle_requested", _on_ledger_battle_requested], ["ledger_requested", _on_ledger_manual_requested], ["menu_requested", _on_ledger_menu_requested]]:
			var callback: Callable = (pair[1] as Callable).bind(_current)
			if _current.is_connected(pair[0], callback): _current.disconnect(pair[0], callback)
	_current.encounter_exit_requested.disconnect(_on_encounter_exit_requested)
	_current.crime_requested.disconnect(_on_crime_requested)
	_current.scavenge_requested.disconnect(_on_scavenge_requested)
	_current.equip_requested.disconnect(_on_equip_requested)
	_current.unequip_requested.disconnect(_on_unequip_requested)
	_current.build_requested.disconnect(_on_build_requested)
	_current.learn_requested.disconnect(_on_learn_requested)
	_current.consume_requested.disconnect(_on_consume_requested)
	_current.market_requested.disconnect(_on_market_requested)
	_current.boss_requested.disconnect(_on_boss_requested)
	_current.rally_requested.disconnect(_on_rally_requested)
	if _current is SkeletonWorldScreen:
		(_current as SkeletonWorldScreen).rival_preflight_requested.disconnect(
			_on_world_rival_preflight_requested)
	if _current is SkeletonQingheTownScreen:
		for pair: Array in [["lu_qing_departure_requested", _on_lu_qing_departure_requested], ["lu_qing_rest_requested", _on_lu_qing_rest_requested]]:
			var callback: Callable = (pair[1] as Callable).bind(_current)
			if _current.is_connected(pair[0], callback): _current.disconnect(pair[0], callback)
		var rich_handler := _on_rich_market_requested.bind(_current)
		if (_current as SkeletonQingheTownScreen).rich_market_requested.is_connected(rich_handler):
			(_current as SkeletonQingheTownScreen).rich_market_requested.disconnect(rich_handler)
		(_current as SkeletonQingheTownScreen).town_scavenge_requested.disconnect(_on_scavenge_requested)
		(_current as SkeletonQingheTownScreen).rival_requested.disconnect(_on_rival_requested)
		(_current as SkeletonQingheTownScreen).disturb_requested.disconnect(_on_qinghe_disturb_requested)
		(_current as SkeletonQingheTownScreen).violent_requested.disconnect(_on_qinghe_resident_violent_requested)
		(_current as SkeletonQingheTownScreen).a_he_tea_requested.disconnect(_on_a_he_tea_requested)
		(_current as SkeletonQingheTownScreen).qinghe_inn_rest_requested.disconnect(_on_qinghe_inn_rest_requested)
		(_current as SkeletonQingheTownScreen).qinghe_civil_sleep_requested.disconnect(_on_qinghe_civil_sleep_requested)
		(_current as SkeletonQingheTownScreen).town_exit_requested.disconnect(_on_town_exit_requested)
	remove_child(_current)
	_current.queue_free()
	_current = null
	_current_id = ""


static func _spatial_outcome_matches_setup(report: Dictionary, setup: EncounterSetup) -> bool:
	var outcome_v: Variant = report.get("outcome", null)
	if not outcome_v is Dictionary or not (outcome_v as Dictionary).get("units", null) is Array:
		return false
	var rows: Array = (outcome_v as Dictionary)["units"]
	if rows.size() != setup.units.size(): return false
	var indexed: Dictionary = {}
	for row_v in rows:
		if not row_v is Dictionary: return false
		var row: Dictionary = row_v
		var uid: Variant = row.get("id", null)
		if not uid is String or indexed.has(uid): return false
		indexed[uid] = row
	for unit_v in setup.units:
		var unit: Dictionary = unit_v
		var uid := String(unit["id"])
		if not indexed.has(uid): return false
		var row: Dictionary = indexed[uid]
		var character: Dictionary = unit["character"]
		var stats: Dictionary = character["stats"]
		if row.get("side", null) != unit["side"] \
				or row.get("character_id", null) != character["id"] \
				or typeof(row.get("hp_start")) != TYPE_INT \
				or int(row["hp_start"]) != int(stats["hp"]):
			return false
	return true
