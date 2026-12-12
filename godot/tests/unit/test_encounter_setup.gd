extends GutTest
## C7a EncounterSetup 归一化 loader 单测。覆盖：
##   1) 归一化：缺可选字段填默认、whole-number float→int 回收（schema_version/intel_level/cell/qi_regen/
##      escape_threshold/wave）、character 委托 CharacterState 归一化；
##   2) 校验守卫（fail-loud，用 assert_push_error 消费）：未知键 / 缺必填（id/topology_id/units/character/
##      loadout_id/zone）/ 坏枚举（objective/side）/ 坏类型（doctrine/sweep_allowed/cell/roles）/ 坏范围
##      （intel_level/qi_regen/escape_threshold/wave）/ 单位 id 去重 / 两侧存在 / 增援须 enemy 侧；
##   3) 真实 seed encounter 经 loader round-trip；
##   4) GOLDEN 形状冻结 + schema/代码 drift 门（键集合/枚举/常量 + `lint` 段逐键，单一权威）；
##   5) 内嵌 character 的**键名门**（D-23 #2）：绕开 loader 直接读 raw JSON 比键集——
##      units[].character.* 是全链路里唯一没有未知键守卫的一层，拼错的键被静默丢弃。

const SCHEMA_PATH := "res://labs/combat_lab/data/schemas/encounter_setup.schema.json"
const SEED_DIR := "res://labs/combat_lab/data/encounters/"


func _minimal() -> Dictionary:
	return {
		"id": "encounter.qinghe.x",
		"topology_id": "topology.arena.standoff",
		"units": [
			{"id": "p", "side": "player", "zone": "player_line", "character": {"id": "npc.a"}, "loadout_id": "npc.a"},
			{"id": "e", "side": "enemy", "zone": "enemy_line", "character": {"id": "npc.b"}, "loadout_id": "npc.b"},
		],
	}


## 最小 character 的 canonical CharacterState.to_dict（与 core 归一化一致；golden 形状复用）。
func _char(cid: String) -> Dictionary:
	return {
		"id": cid, "display_name": "",
		"stats": {"hp": 0, "stamina": 0, "inner": 0, "attack": 0, "defense": 0, "speed": 0, "evasion": 0},
		"skills": [], "equipped_items": [], "traits": [], "statuses": [], "tags": [],
	}


# ---------- 归一化 ----------

func test_minimal_fills_defaults() -> void:
	var es := EncounterSetup.from_dict(_minimal())
	assert_not_null(es)
	assert_eq(es.id, "encounter.qinghe.x")
	assert_eq(es.display_name, "")
	assert_eq(es.topology_id, "topology.arena.standoff")
	assert_eq(es.objective, "defeat")
	assert_eq(es.doctrine, "")
	assert_eq(es.sweep_allowed, false)
	assert_eq(es.intel_level, 0)
	assert_eq(es.units.size(), 2)
	assert_eq(es.units[0], {
		"id": "p", "side": "player", "zone": "player_line", "cell": [0, 0],
		"character": _char("npc.a"), "loadout_id": "npc.a",
		"roles": [], "qi_regen": 0, "escape_threshold": 3, "wave": 0,
	}, "unit 缺可选字段应填默认")


func test_full_load() -> void:
	var es := EncounterSetup.from_dict({
		"schema_version": 1, "id": "encounter.qinghe.full", "display_name": "满配",
		"topology_id": "topology.arena.encircle", "objective": "escape",
		"doctrine": "capture_priority", "sweep_allowed": true, "intel_level": 2,
		"units": [
			{"id": "hero", "side": "player", "zone": "player_pocket", "cell": [1, 2],
				"character": {"id": "npc.q.hero", "stats": {"hp": 100, "inner": 40}},
				"loadout_id": "npc.q.hero", "qi_regen": 5, "escape_threshold": 4},
			{"id": "boss", "side": "enemy", "zone": "enemy_rear",
				"character": {"id": "npc.q.boss"}, "loadout_id": "npc.q.hero",
				"roles": ["leader", "controller"]},
			{"id": "add", "side": "enemy", "zone": "enemy_rear",
				"character": {"id": "npc.q.add"}, "loadout_id": "npc.q.hero", "wave": 2},
		],
	})
	assert_not_null(es)
	assert_eq(es.display_name, "满配")
	assert_eq(es.objective, "escape")
	assert_eq(es.doctrine, "capture_priority")
	assert_eq(es.sweep_allowed, true)
	assert_eq(es.intel_level, 2)
	assert_eq(es.units[0]["cell"], [1, 2])
	assert_eq(es.units[0]["qi_regen"], 5)
	assert_eq(es.units[0]["escape_threshold"], 4)
	assert_eq(es.units[0]["character"]["stats"]["hp"], 100, "character 委托 CharacterState 归一化")
	assert_eq(es.units[1]["roles"], ["leader", "controller"])
	assert_eq(es.units[2]["wave"], 2)


func test_whole_float_coerced() -> void:
	# JSON 数字均解析为 float；整数值 float 应回收为 int（跨平台整数纪律）。
	var d := _minimal()
	d["schema_version"] = 1.0
	d["intel_level"] = 2.0
	(d["units"][0] as Dictionary)["cell"] = [1.0, 2.0]
	(d["units"][0] as Dictionary)["qi_regen"] = 6.0
	(d["units"][0] as Dictionary)["escape_threshold"] = 5.0
	(d["units"][1] as Dictionary)["wave"] = 0.0
	var es := EncounterSetup.from_dict(d)
	assert_not_null(es)
	assert_eq(es.schema_version, 1)
	assert_eq(es.intel_level, 2)
	assert_eq(es.units[0]["cell"], [1, 2])
	assert_eq(typeof(es.units[0]["cell"][0]), TYPE_INT, "cell 元素应为 int 而非 float")
	assert_eq(es.units[0]["qi_regen"], 6)
	assert_eq(es.units[0]["escape_threshold"], 5)


# ---------- 校验守卫 ----------

func test_unknown_key_rejected() -> void:
	var d := _minimal()
	d["typo"] = 1
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("未知键")


func test_missing_id_rejected() -> void:
	var d := _minimal()
	d.erase("id")
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("'id' 必填")


func test_empty_id_rejected() -> void:
	var d := _minimal()
	d["id"] = ""
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("'id' 必填")


func test_missing_topology_rejected() -> void:
	var d := _minimal()
	d.erase("topology_id")
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("'topology_id' 必填")


func test_empty_topology_rejected() -> void:
	var d := _minimal()
	d["topology_id"] = ""
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("'topology_id' 必填")


func test_bad_objective_rejected() -> void:
	var d := _minimal()
	d["objective"] = "annihilate"
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("'objective' 必须 ∈")


func _assert_deleted_objective_rejected(objective: String) -> void:
	var d := _minimal()
	d["objective"] = objective
	assert_null(EncounterSetup.from_dict(d), "%s must not remain authorable" % objective)
	assert_push_error("'objective' 必须 ∈ [\"defeat\", \"escape\"]，得到 %s" % objective)


func test_delay_objective_is_independently_rejected() -> void:
	_assert_deleted_objective_rejected("delay")


func test_rescue_objective_is_independently_rejected() -> void:
	_assert_deleted_objective_rejected("rescue")


func test_seize_objective_is_independently_rejected() -> void:
	_assert_deleted_objective_rejected("seize")


func test_bad_doctrine_type_rejected() -> void:
	var d := _minimal()
	d["doctrine"] = 3
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("'doctrine' 必须是字符串")


func test_bad_sweep_allowed_type_rejected() -> void:
	var d := _minimal()
	d["sweep_allowed"] = 1
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("'sweep_allowed' 必须是布尔")


func test_intel_out_of_range_rejected() -> void:
	var d := _minimal()
	d["intel_level"] = 4
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("'intel_level' 必须是整数 0..")


func test_intel_negative_rejected() -> void:
	var d := _minimal()
	d["intel_level"] = -1
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("'intel_level' 必须是整数 0..")


func test_missing_units_rejected() -> void:
	assert_null(EncounterSetup.from_dict({"id": "encounter.q.x", "topology_id": "topology.arena.standoff"}))
	assert_push_error("'units' 必填")


func test_non_array_units_rejected() -> void:
	var d := _minimal()
	d["units"] = {}
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("'units' 必须是数组")


func test_empty_units_rejected() -> void:
	var d := _minimal()
	d["units"] = []
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("'units' 不能为空")


func test_unit_unknown_key_rejected() -> void:
	var d := _minimal()
	(d["units"][0] as Dictionary)["hp"] = 100
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("unit 未知键")


func test_unit_missing_id_rejected() -> void:
	var d := _minimal()
	(d["units"][0] as Dictionary).erase("id")
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("unit 'id' 必填")


func test_duplicate_unit_id_rejected() -> void:
	var d := _minimal()
	(d["units"][1] as Dictionary)["id"] = "p"   # 与 units[0] 撞
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("单位 id 'p' 重复")


func test_bad_side_rejected() -> void:
	var d := _minimal()
	(d["units"][0] as Dictionary)["side"] = "neutral"
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("的 'side' 必须 ∈")


func test_missing_zone_rejected() -> void:
	var d := _minimal()
	(d["units"][0] as Dictionary).erase("zone")
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("的 'zone' 必填")


func test_bad_cell_shape_rejected() -> void:
	var d := _minimal()
	(d["units"][0] as Dictionary)["cell"] = [1, 2, 3]
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("的 'cell' 必须是 [int, int]")


func test_fractional_cell_rejected() -> void:
	var d := _minimal()
	(d["units"][0] as Dictionary)["cell"] = [1.5, 2]
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("的 'cell' 元素必须是整数")


func test_missing_character_rejected() -> void:
	var d := _minimal()
	(d["units"][0] as Dictionary).erase("character")
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("缺 'character'")


func test_bad_character_type_rejected() -> void:
	var d := _minimal()
	(d["units"][0] as Dictionary)["character"] = "npc.a"
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("的 'character' 必须是对象")


func test_bad_character_content_delegated() -> void:
	# character 缺 id → 委托 CharacterState.from_dict fail-loud（校验下沉 core loader）。
	var d := _minimal()
	(d["units"][0] as Dictionary)["character"] = {"stats": {"hp": 10}}
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("CharacterState")


func test_missing_loadout_rejected() -> void:
	var d := _minimal()
	(d["units"][0] as Dictionary).erase("loadout_id")
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("的 'loadout_id' 必填")


func test_empty_loadout_rejected() -> void:
	var d := _minimal()
	(d["units"][0] as Dictionary)["loadout_id"] = ""
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("的 'loadout_id' 必填")


func test_bad_roles_type_rejected() -> void:
	var d := _minimal()
	(d["units"][0] as Dictionary)["roles"] = "leader"
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("roles' 必须是数组")


func test_negative_qi_regen_rejected() -> void:
	var d := _minimal()
	(d["units"][0] as Dictionary)["qi_regen"] = -1
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("的 'qi_regen' 必须 >= 0")


func test_escape_threshold_below_one_rejected() -> void:
	var d := _minimal()
	(d["units"][0] as Dictionary)["escape_threshold"] = 0
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("的 'escape_threshold' 必须 >= 1")


func test_negative_wave_rejected() -> void:
	var d := _minimal()
	(d["units"][1] as Dictionary)["wave"] = -1
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("的 'wave' 必须 >= 0")


func test_player_wave_reinforcement_rejected() -> void:
	# 增援波次是敌方压迫机制：wave>=1 的单位须 enemy 侧。
	var d := _minimal()
	(d["units"][0] as Dictionary)["wave"] = 1   # units[0] 是 player
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("增援）须为 enemy")


func test_missing_player_side_rejected() -> void:
	var d := _minimal()
	(d["units"][0] as Dictionary)["side"] = "enemy"
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("至少一个 side=player")


func test_missing_enemy_side_rejected() -> void:
	var d := _minimal()
	(d["units"][1] as Dictionary)["side"] = "player"
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("至少一个 side=enemy")


func test_bad_schema_version_rejected() -> void:
	var d := _minimal()
	d["schema_version"] = 2
	assert_null(EncounterSetup.from_dict(d))
	assert_push_error("'schema_version' 必须是 1")


func test_from_json_string_bad_top_level() -> void:
	assert_null(EncounterSetup.from_json_string("[1,2,3]"))
	assert_push_error("顶层必须是 JSON 对象")


# ---------- round-trip / seed 内容 ----------

func test_to_dict_golden_shape() -> void:
	# 钉死 to_dict 字段名/顺序/默认；字段重命名或默认漂移在此变红。
	var es := EncounterSetup.from_dict(_minimal())
	assert_eq(es.to_dict(), {
		"schema_version": 1, "id": "encounter.qinghe.x", "display_name": "",
		"topology_id": "topology.arena.standoff", "objective": "defeat",
		"doctrine": "", "sweep_allowed": false, "intel_level": 0,
		"units": [
			{"id": "p", "side": "player", "zone": "player_line", "cell": [0, 0],
				"character": _char("npc.a"), "loadout_id": "npc.a",
				"roles": [], "qi_regen": 0, "escape_threshold": 3, "wave": 0},
			{"id": "e", "side": "enemy", "zone": "enemy_line", "cell": [0, 0],
				"character": _char("npc.b"), "loadout_id": "npc.b",
				"roles": [], "qi_regen": 0, "escape_threshold": 3, "wave": 0},
		],
	}, "EncounterSetup.to_dict 形状/默认漂移")


func test_round_trip_stable() -> void:
	var es := EncounterSetup.from_dict({
		"id": "encounter.q.rt", "topology_id": "topology.arena.encircle", "objective": "escape",
		"doctrine": "d", "sweep_allowed": true, "intel_level": 3,
		"units": [
			{"id": "p", "side": "player", "zone": "player_pocket", "cell": [1, 1],
				"character": {"id": "npc.p", "stats": {"hp": 90, "inner": 30}}, "loadout_id": "npc.p", "qi_regen": 4},
			{"id": "e0", "side": "enemy", "zone": "enemy_left",
				"character": {"id": "npc.e0"}, "loadout_id": "npc.p", "roles": ["crossbow"]},
			{"id": "e1", "side": "enemy", "zone": "enemy_rear",
				"character": {"id": "npc.e1"}, "loadout_id": "npc.p", "wave": 1},
		],
	})
	assert_not_null(es)
	var es2 := EncounterSetup.from_dict(es.to_dict())
	assert_eq(es2.to_dict(), es.to_dict(), "to_dict → from_dict → to_dict 应稳定")


func test_seed_content_loads() -> void:
	var dir := DirAccess.open(SEED_DIR)
	assert_not_null(dir, "seed 目录应存在：%s" % SEED_DIR)
	var count := 0
	var escort_ledger_found := false
	var companion_found := false
	for fname in dir.get_files():
		if not fname.ends_with(".json"):
			continue
		var es := EncounterSetup.from_json_string(FileAccess.get_file_as_string(SEED_DIR + fname))
		assert_not_null(es, "seed encounter 应加载成功：%s" % fname)
		if es != null:
			assert_eq(EncounterSetup.from_dict(es.to_dict()).to_dict(), es.to_dict(), "%s round-trip 稳定" % fname)
			count += 1
			if es.id == "encounter.qinghe.escort_ledger":
				escort_ledger_found = true
			if es.id == "encounter.qinghe.mass_grave_companion":
				companion_found = true
				# This is the actual four-unit initialization carrier. The real Lu
				# participant is separately bound from World by the companion Source.
				var roster: Dictionary = {}
				for unit: Dictionary in es.units:
					assert_eq(unit["wave"], 0, "同行载体没有隐形增援波次")
					roster[unit["id"]] = {"side": unit["side"],
						"character_id": unit["character"]["id"], "loadout_id": unit["loadout_id"]}
				assert_eq(roster, {
					"player": {"side": "player", "character_id": "npc.qinghe.chen_yu", "loadout_id": "npc.qinghe.chen_yu"},
					"saber": {"side": "enemy", "character_id": "npc.qinghe.bailian_thug_b", "loadout_id": "npc.qinghe.bailian_thug"},
					"netter": {"side": "enemy", "character_id": "npc.qinghe.bailian_netter", "loadout_id": "npc.qinghe.bailian_netter"},
					"crossbow": {"side": "enemy", "character_id": "npc.qinghe.grave_robber_a", "loadout_id": "npc.qinghe.bailian_crossbow"},
				}, "新载体使用已著录人物与实际装备来源，不能拿演示同行替代陆青")
				assert_eq(es.objective, "defeat")
				assert_false(es.sweep_allowed)
	assert_eq(count, 53, "应恰好加载到 53 个 seed encounter（52 个既有载体 + 乱葬岗同行遭遇）")
	assert_true(escort_ledger_found, "目录必须包含真实账房遭遇 encounter.qinghe.escort_ledger")
	assert_true(companion_found, "目录必须包含真实同行载体 encounter.qinghe.mass_grave_companion")


func test_seed_encircle_wave_structure() -> void:
	# 围捕 seed 编码了 1v6 增援结构（1 player + 6 enemy，3 波增援从后方入场）——误改 seed 在此变红。
	var es := EncounterSetup.from_json_string(FileAccess.get_file_as_string(SEED_DIR + "encircle_1v6.json"))
	assert_not_null(es)
	var players := 0
	var enemies := 0
	var reinforcements := 0
	for u in es.units:
		if u["side"] == "player":
			players += 1
		else:
			enemies += 1
			if u["wave"] >= 1:
				reinforcements += 1
				assert_eq(u["zone"], "enemy_rear", "增援单位应从 reinforce_zone（enemy_rear）入场")
	assert_eq(players, 1, "围捕 1v6：1 个玩家单位")
	assert_eq(enemies, 6, "围捕 1v6：6 个敌方单位")
	assert_eq(reinforcements, 3, "围捕 1v6：初始 3 + 增援 3")
	assert_eq(es.objective, "defeat")
	assert_false(es.sweep_allowed, "围捕（非 farm）不可扫荡")


# ---------- 跨侧出手权翻转登记表门（T-1） ----------
#
# **本节登记的是「既成事实」，不是设计目标。三条测试合起来才是一道门，缺一条另两条就会变空转。**
#
# ## 语义（这条规则到底在说什么）
#
# `BattleSim._act_order` 按 (**有效** speed 降序, `ACT_ORDER_TIE_RULE`, id 升序) 排出手序，而
# `ACT_ORDER_TIE_RULE = &"strictly_faster_wins_initiative"` —— **速度买的是「严格更快」，同速不算快**。
# 于是一条 speed 修正只要把某单位从「严格快过对侧最快者」推到「不快于」，就把**出手权整段**交出去；
# 没推过这条线，它**一个字都不做**（见下面 `test_speed_is_a_pure_ordinal_...`：speed 在 battle_sim 里
# 只有 `_act_order` 一个消费者）。所以 speed 修正不是一个连续旋钮，是一个**开关**，
# 而这张表就是「全仓今天有哪几个开关、各装在哪」的清单。
#
# ## 来历（T-1 用 git 纪年核过，逐条见 `reports/t1_the_switch_that_three_commits_built.md` §一）
#
#   · 2026-07-05 `25a5477`：`encircle_1v6`/`curve_1v6_*` 写下「玩家 15、最快敌 13」= 余量 2。**当时仓里
#     一条 status 内容都还没有。**
#   · 2026-07-11 `a82a9b3`/`8704d98`：ST1 写下 `status.cripple` 的 `speed: -2`，设计理由记在
#     `STATUS_EFFECTS_DESIGN.md` §8.1 决策一 —— 「属性是小整数、bp 乘性会被取整吃掉、定值对玩家可读」，
#     **没有一个字提到先手/行动序**。
#   · 2026-07-12 `13a83bd`：Bestiary v1 写下 `skill.grapple.qinna` 并挂进 `npc.qinghe.bailian_controller`，
#     而那个 controller 早就站在上面几份 fixture 里。**那个提交在 `data/` 下没有改动任何一个 speed 数**
#     （实测 `git show 13a83bd -- godot/labs/combat_lab/data/ | grep '^[-+].*speed'` 输出为空），
#     它的提交信息只说「用 cripple 非 net → 玩家 priority_controller 集火有意义」。
#
# 两个数是**三个不同的提交在三天里各写各的**，第三个提交把它们接上，而三个都没有声明过这个接点。
# **故本表不主张这些翻转「应该」存在，也不追认它们是设计**（第七轮外部评审的判决：
# 「幅度是设计，精确先手对齐未被证明是设计」——T-1 核过并同意）。
# **本表只主张一件事：它们的增减必须是有人按下的，不能是漂移出来的。**
#
# ## 为什么不解除、也不升格成「必须」（T-1 的判决，留档 §三）
#
#   · **不解除**：实测（`--sim` 真入口，n=400×2 独立 seed 窗口）解除后这 5 份 fixture **仍然测得到**
#     它们本来要测的东西；但解除的同时，全仓「speed 修正改变跨侧出手权」的实例会**归零** ——
#     `STATUS_EFFECTS_DESIGN` §3「减速真的改行动序」会变成一条零活样本的声明。
#     收益（消掉隐含前提）落在三份读数几乎不动的平衡 fixture 上，代价落在唯一一份挂在世界地图上的内容
#     （`escort_chain_grab`：胜率 −6.5pp/−6.25pp、期望失血 +6.07/+11.92）。**两者不在同一个地方。**
#   · **不升格成「必须恰好跨先手」**：`relation` 那一列今天全是 `==`，但 `==` **不承担任何语义** ——
#     实测把 `cripple` 改成 `-3`（关系变 `<`）后 `escort_chain_grab` 两个窗口 400 场**终局 hp 逐位恒等**。
#     把一个不承担语义的巧合细节写成「必须」，正是 X5c 拒绝 `V_BY_CONSTRUCTION` 时点名的形状。
#     **`relation` 在本表里是被记录的事实，不是被要求的目标。**

## 全仓「跨侧出手权翻转」清单（**实测重算与本表逐位比对**；改内容 → 本表也要改，且要改得有人知道）。
## 判据（与 `_compute_initiative_flips` 同一个定义）：某单位 raw speed **严格大于**对侧 raw speed 上限，
## 而对侧内容可达的某条 speed 修正把它压到 **不大于**。`relation` = 压到 `==` 还是 `<`（记录用，非要求）。
const INITIATIVE_FLIP_LEDGER: Array = [
	{"fixture": "curve_1v6_burst.json", "unit": "player", "status": "status.cripple", "skill": "skill.grapple.qinna",
		"stacks": 1, "raw": 15, "delta": -2, "effective": 13, "rival_top": 13, "relation": "=="},
	{"fixture": "curve_1v6_sustain.json", "unit": "player", "status": "status.cripple", "skill": "skill.grapple.qinna",
		"stacks": 1, "raw": 15, "delta": -2, "effective": 13, "rival_top": 13, "relation": "=="},
	{"fixture": "encircle_1v6.json", "unit": "player", "status": "status.cripple", "skill": "skill.grapple.qinna",
		"stacks": 1, "raw": 15, "delta": -2, "effective": 13, "rival_top": 13, "relation": "=="},
	{"fixture": "escort_chain_grab.json", "unit": "player", "status": "status.cripple", "skill": "skill.grapple.qinna",
		"stacks": 1, "raw": 14, "delta": -2, "effective": 12, "rival_top": 12, "relation": "=="},
	{"fixture": "escort_chain_grab_control.json", "unit": "player", "status": "status.cripple", "skill": "skill.grapple.qinna",
		"stacks": 1, "raw": 14, "delta": -2, "effective": 12, "rival_top": 12, "relation": "=="},
	# ⬇ **X-2 按下的那一次**（2026-08-01，第 6 条；本表「清单变长 = 有人按下了一个开关」那句话的第一次兑现）。
	# 起因：`encounter.qinghe.escort_loot_split` 的两个盗宝贼从 `npc.qinghe.bailian_thug`（单槽朴刀砍，
	# 施不出任何 status）换成 `npc.qinghe.escort_prybar`（擒拿手 → cripple → 撬甲锥承接）。
	# **它是被想要的，不是副作用**：这一格要玩家感觉到的正是「被打残之后连出手权都交出去了」——
	# 玩家 raw 14 严格快过盗宝贼的 12，cripple 的 −2 恰好把它压到 12 = 不快于 → 出手权整段易手。
	# ⚠️ 它同时使 `escort_loot_split` 与 `escort_chain_grab` 在这一列上**不再互为对照**
	# （改前只有后者装着这个开关）—— 谁要拿这两格做 A/B，先读这一行。
	{"fixture": "escort_loot_split.json", "unit": "player", "status": "status.cripple", "skill": "skill.grapple.qinna",
		"stacks": 1, "raw": 14, "delta": -2, "effective": 12, "rival_top": 12, "relation": "=="},
]

## 本门的**作用域基底**（第七轮评审 §② 的病名：「场景基底未声明」）：登记表只由**这三条 status** 驱动，
## 因为它们是 `data/statuses/` 里仅有的三条 `stat_mods` 含 `speed` 的内容。第四条一旦出现，
## 上面那张表的重算就可能多出没人看过的行 —— 故把这个集合本身也钉住。
## `reach` = **可达层数上界**：`stack_rule` 只 `refresh_duration` 时层数恒等于施加方 effect 的 `stacks`
## （**只刷时长、永不加层**），`add_stacks`/`both` 才涨到 `max_stacks`。
## ⚠️ **V-1 的「可达并列 6 处」正是漏了这一条**：它把 `chill`（`refresh_duration`）当成能叠到 3 层，
## 于是把 `six_doors_pursuit` 的「chill 18→14」记成第 6 处。实测 800 场（seed 1..400 / 1001..1400）
## chill 共施加 413 次、**全部 stacks=1**，netter 的有效速度恒为 16 —— 那一处**按构造不可达**。
## **但它不是永远不可达**（T-1 变异 M7 实测）：只要有人把 `hantan_zhang` 的 chill effect 写成 `stacks: 2`，
## 上面那张登记表的重算立刻从 5 条涨到 8 条，而新冒出来的那条**恰好就是 V-1 相信的那条**
## （`six_doors_pursuit` 18−4→14 **==** 14）—— 本门在那一刻红。**这正是 `reach` 必须从真实施加方量、
## 不能假定「每次 1 层」的理由**：假定 1 会让本门静默放过那次改动。
const SPEED_STATUS_CATALOG: Array = [
	{"id": "status.chill", "speed": -2, "stack_rule": "refresh_duration", "stack_scaling": "linear", "max_stacks": 3, "reach": 1},
	{"id": "status.cripple", "speed": -2, "stack_rule": "refresh_duration", "stack_scaling": "none", "max_stacks": 1, "reach": 1},
	{"id": "status.frostbite", "speed": -2, "stack_rule": "both", "stack_scaling": "linear", "max_stacks": 3, "reach": 3},
]

const BATTLE_SIM_SRC := "res://labs/combat_lab/battle_sim.gd"


func test_speed_status_catalog_is_the_declared_scope() -> void:
	var libs := BattleAssembler.load_libs()
	# 每条 status 的**单次施加层数上界**取自真实内容（施加它的 skill effect 的 `stacks` 字段最大值），
	# 不是假定 1 —— 否则「可达层数」这一列会在有人写下 `stacks: 2` 的新招时静默失真。
	var per_apply_max: Dictionary = {}
	for skid in (libs["skills"] as Dictionary):
		var sk: SkillDef = (libs["skills"] as Dictionary)[skid]
		for e in sk.effects:
			var ed: Dictionary = e
			if String(ed.get("type", "")) != "apply_status":
				continue
			var k := String(ed.get("status", ""))
			per_apply_max[k] = maxi(int(per_apply_max.get(k, 1)), int(ed.get("stacks", 1)))
	var got: Array = []
	for sid in (libs["statuses"] as Dictionary):
		var sdef: StatusDef = (libs["statuses"] as Dictionary)[sid]
		if not sdef.stat_mods.has("speed"):
			continue
		got.append({
			"id": sdef.id, "speed": int(sdef.stat_mods["speed"]),
			"stack_rule": sdef.stack_rule, "stack_scaling": sdef.stack_scaling,
			"max_stacks": sdef.max_stacks,
			"reach": _reachable_stacks(sdef, int(per_apply_max.get(sdef.id, 1))),
		})
	got.sort_custom(func(a, b): return String(a["id"]) < String(b["id"]))
	assert_eq(got, SPEED_STATUS_CATALOG,
		"**speed 修正内容的集合变了**，而下面那张「跨侧出手权翻转登记表」的作用域正是由这个集合定义的。\n"
		+ "语义：speed 在 battle_sim 里只喂 `_act_order` 一个消费者，故一条 speed 修正的全部效力 = "
		+ "它有没有把某单位从「严格快过对侧最快者」推到「不快于」（`ACT_ORDER_TIE_RULE`）——是开关，不是旋钮。\n"
		+ "来历：这三条 −2 是 ST1（2026-07-11）按 `STATUS_EFFECTS_DESIGN` §8.1「定值加性、整数可读」定的，"
		+ "**那条设计理由没有一个字提到先手**；它们与 fixture 余量 2 的接点是 2026-07-12 `13a83bd` "
		+ "在不改任何 speed 数的情况下接上的 —— 是**巧合形成、后被依赖的既成事实**，不是设计目标。\n"
		+ "你改了这个集合 → 请同步 SPEED_STATUS_CATALOG 与 INITIATIVE_FLIP_LEDGER，"
		+ "并想清楚新内容是不是又悄悄装了一个开关。\n实测 = %s\n登记 = %s" % [got, SPEED_STATUS_CATALOG])
	assert_gt(got.size(), 0, "应至少扫到一条含 speed 的 StatusDef（否则本门在空转）")


func test_initiative_flip_ledger_matches_content() -> void:
	var flips := _compute_initiative_flips()
	var why := (
		"**「谁先出手」这条开关的装配位置变了。**\n"
		+ "语义：`BattleSim.ACT_ORDER_TIE_RULE = strictly_faster_wins_initiative` —— 同速不算快，"
		+ "故一条 speed 修正只要把某单位从「严格快过对侧最快者」压到「不快于」，就把出手权整段交出去；"
		+ "没压过这条线它一个字都不做（speed 在 battle_sim 只有 `_act_order` 一个消费者）。\n"
		+ "来历：这些翻转**不是设计目标**。fixture 的余量 2 写于 2026-07-05 `25a5477`（当时还没有任何 status 内容）；"
		+ "`cripple` 的 −2 写于 2026-07-11 `a82a9b3`，理由是「属性是小整数、定值可读」（`STATUS_EFFECTS_DESIGN` §8.1），"
		+ "**没提先手**；两者直到 2026-07-12 `13a83bd` 写下 `qinna` 才接上，而那个提交在 `data/` 下"
		+ "**没有改动任何一个 speed 数**。第七轮外部评审判为「巧合形成、后来被多份 fixture 依赖的事实」，T-1 核过并同意。\n"
		+ "**所以这道门不是在要求你保留它们**（`relation` 全是 `==` 是记录，不是要求：实测把 cripple 改成 −3、"
		+ "关系变 `<` 后 `escort_chain_grab` 两窗口 400 场终局 hp 逐位恒等）。这道门只要求：**增减是有人按下的。**\n"
		+ "· 清单变空 = 全仓再没有任何速度修正改变出手权，`STATUS_EFFECTS_DESIGN` §3「减速真的改行动序」"
		+ "从此零活样本 —— 那是一次机制收缩，请在设计文档里写下来，别让它是 diff 的副作用。\n"
		+ "· 清单变长 = 新内容悄悄装了一个开关，请确认那是你要的。\n"
		+ "实测重算 = %s\n登记表     = %s" % [flips, INITIATIVE_FLIP_LEDGER]
	)
	assert_eq(flips, INITIATIVE_FLIP_LEDGER, why)
	# 反空转：清单是从真实目录重算的，若遍历写坏（目录取错/字段名拼错）会静默变空 → 上面那条恒真。
	assert_eq(flips.size(), 6, "应恰好重算出 6 条翻转（少于此 = 内容变了或本门在空转）")


func test_speed_is_a_pure_ordinal_single_consumer() -> void:
	# 上面两条测试的**前提**：speed 的全部语义 = 它在 `_act_order` 里的排序位置。前提本身也要有门，
	# 否则哪天有人让 speed 参与命中/伤害，「跨不跨线是开关」这句话就悄悄变假，而登记表还在那里假装准确。
	var src := FileAccess.get_file_as_string(BATTLE_SIM_SRC)
	assert_false(src.is_empty(), "应能读到 %s" % BATTLE_SIM_SRC)
	var start := src.find("static func _act_order(")
	assert_gt(start, 0, "battle_sim 应有 _act_order（本门的锚点）")
	var stop := src.find("\nstatic func ", start + 1)
	if stop < 0:
		stop = src.find("\nfunc ", start + 1)
	assert_gt(stop, start, "应能定位 _act_order 的函数尾")
	var outside: Array = []
	var inside := 0
	var at := src.find('"speed"')
	while at >= 0:
		# 只数「把 speed 当属性键读」的用法；跳过注释行与 STAT_MOD_KEYS 那类白名单声明。
		var line_start := src.rfind("\n", at) + 1
		var line_end := src.find("\n", at)
		var line := src.substr(line_start, line_end - line_start).strip_edges()
		if not line.begins_with("#"):
			if at > start and at < stop:
				inside += 1
			else:
				outside.append(line)
		at = src.find('"speed"', at + 1)
	assert_eq(outside, [],
		"**speed 多了一个消费者。** 「跨侧出手权翻转登记表」（INITIATIVE_FLIP_LEDGER）建立在一条前提上："
		+ "speed 只经 `_act_order` 表达，故一条 speed 修正要么改次序、要么什么都不做（开关，不是旋钮）。\n"
		+ "这些行把 speed 读到了 `_act_order` 之外 → 那条前提不再成立，登记表的「翻转」判据也不再是"
		+ "该条内容的全部效力。请先决定新语义，再回来改登记表的定义。\n越界处 = %s" % [outside])
	assert_eq(inside, 2, "_act_order 内应恰有两处按属性键读 speed（比较双方各一处）")


## 从真实内容重算「跨侧出手权翻转」清单（确定性排序）。
## 判据：unit 的 raw speed **严格大于**对侧 raw speed 上限，而对侧内容可达的某条 speed 修正把它压到不大于。
## **口径限定**：只取双方的 **raw** speed 作基线（不叠对侧自己身上的减速/增益），与 V-1 的口径一致；
## 这是「翻转是否可达」的**上界**判据，不判 AI 会不会真那样打、chance 会不会命中——那由 `--sim` 实测补
## （T-1 实测：这 5 处的施加率 27.25%–98.00% 每场，n=400×2 窗口，见留档 §二）。
func _compute_initiative_flips() -> Array:
	var libs := BattleAssembler.load_libs()
	var out: Array = []
	var dir := DirAccess.open(SEED_DIR)
	assert_not_null(dir, "seed 目录应存在：%s" % SEED_DIR)
	var files: Array = []
	for fname in dir.get_files():
		if fname.ends_with(".json"):
			files.append(fname)
	files.sort()
	for fname in files:
		var es := EncounterSetup.from_json_string(FileAccess.get_file_as_string(SEED_DIR + fname))
		if es == null:
			continue
		var top: Dictionary = {"player": -1, "enemy": -1}
		for u in es.units:
			var ud: Dictionary = u
			var sd: String = String(ud["side"])
			top[sd] = maxi(int(top[sd]), int((ud["character"] as Dictionary)["stats"]["speed"]))
		for u in es.units:
			var ud2: Dictionary = u
			var side: String = String(ud2["side"])
			var opp: String = "enemy" if side == "player" else "player"
			var raw: int = int((ud2["character"] as Dictionary)["stats"]["speed"])
			var opp_top: int = int(top[opp])
			if raw <= opp_top:
				continue                            # 本来就不占先手 → 无「翻转」可言
			for d in _reachable_speed_mods(libs, es, opp):
				var eff: int = maxi(0, raw + int(d["delta"]))
				if eff > opp_top:
					continue
				out.append({
					"fixture": fname, "unit": String(ud2["id"]), "status": String(d["status"]),
					"skill": String(d["skill"]), "stacks": int(d["stacks"]), "raw": raw,
					"delta": int(d["delta"]), "effective": eff, "rival_top": opp_top,
					"relation": "==" if eff == opp_top else "<",
				})
	out.sort_custom(func(a, b):
		var ka: String = "%s|%s|%s|%s|%d" % [a["fixture"], a["unit"], a["status"], a["skill"], int(a["stacks"])]
		var kb: String = "%s|%s|%s|%s|%d" % [b["fixture"], b["unit"], b["status"], b["skill"], int(b["stacks"])]
		return ka < kb)
	return out


## `side` 一侧的全部单位，其 loadout 槽位技能可施加给**对侧**的 speed 修正（去重、确定性排序）。
func _reachable_speed_mods(libs: Dictionary, es: EncounterSetup, side: String) -> Array:
	var skills: Dictionary = libs["skills"]
	var loadouts: Dictionary = libs["loadouts"]
	var statuses: Dictionary = libs["statuses"]
	var seen: Dictionary = {}
	for u in es.units:
		var ud: Dictionary = u
		if String(ud["side"]) != side:
			continue
		var lo: LoadoutDef = loadouts.get(String(ud["loadout_id"]), null)
		if lo == null:
			continue
		for slot in lo.slots:
			var sk: SkillDef = skills.get(String((slot as Dictionary)["skill_id"]), null)
			if sk == null:
				continue
			for e in sk.effects:
				var ed: Dictionary = e
				if String(ed.get("type", "")) != "apply_status":
					continue
				var sdef: StatusDef = statuses.get(String(ed.get("status", "")), null)
				if sdef == null or not sdef.stat_mods.has("speed"):
					continue
				var per: int = int(ed.get("stacks", 1))
				var reach: int = _reachable_stacks(sdef, per)
				var ks: Array = range(1, reach + 1) if sdef.stack_scaling == "linear" else [1]
				for k in ks:
					var delta: int = int(sdef.stat_mods["speed"]) * (int(k) if sdef.stack_scaling == "linear" else 1)
					var key := "%s|%s|%d" % [sdef.id, sk.id, int(k)]
					seen[key] = {"status": sdef.id, "skill": sk.id, "stacks": int(k), "delta": delta}
	var keys: Array = seen.keys()
	keys.sort()
	var out: Array = []
	for k2 in keys:
		out.append(seen[k2])
	return out


## 可达层数上界：`refresh_duration` **只刷时长、永不加层** → 恒等于施加方 effect 的 `stacks`（夹 max_stacks）；
## `add_stacks`/`both` 才累加到 `max_stacks`。（`BattleSim._apply_status_instance` 是权威。）
func _reachable_stacks(sdef: StatusDef, per_apply: int) -> int:
	if sdef.stack_rule == "add_stacks" or sdef.stack_rule == "both":
		return sdef.max_stacks
	return mini(maxi(per_apply, 1), sdef.max_stacks)


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(EncounterSetup.new() is RefCounted)


# ---------- schema/代码 drift 门 ----------

func test_schema_matches_code() -> void:
	assert_true(FileAccess.file_exists(SCHEMA_PATH), "schema 文件应存在：%s" % SCHEMA_PATH)
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")

	assert_eq(schema["keys"], _to_array(EncounterSetup.ENCOUNTER_KEYS), "schema keys 必须与 ENCOUNTER_KEYS 逐项一致（含顺序）")
	assert_eq(schema["unit"]["keys"], _to_array(EncounterSetup.UNIT_KEYS), "unit.keys 漂移")
	assert_eq(schema["enums"]["objective"], _to_array(EncounterSetup.OBJECTIVES), "objective 枚举漂移")
	assert_eq(schema["enums"]["side"], _to_array(EncounterSetup.SIDES), "side 枚举漂移")
	assert_eq(int(schema["schema_version"]), EncounterSetup.SCHEMA_VERSION, "schema_version 漂移")
	assert_eq(int(schema["intel_level_max"]), EncounterSetup.INTEL_LEVEL_MAX, "intel_level_max 漂移")
	assert_eq(int(schema["escape_threshold_default"]), EncounterSetup.ESCAPE_THRESHOLD_DEFAULT, "escape_threshold_default 漂移")

	# ---- lint 段逐键 drift 钉（D-23 W1-B #6/#2）----
	# check_content 的每条规则都只看 schema 的 `lint` 段声明；声明被删 = 那条规则**静默失效**，
	# 删完当天全绿。故每个 lint 键各钉一条字面量（**逐键**，不整 dict 比一次——整比加新键即红 = 噪音）。
	# 取值走 `lint.get(k)` 而非 `lint[k]`：键被整删时 `lint[k]` 抛引擎级「Invalid access」并中断本函数
	# （虽也红，但 message 打不出来、其余钉不再执行）；`.get()` → null，红得干净且其余钉照跑。
	var lint: Dictionary = schema["lint"]
	assert_eq(lint.get("id_field"), "id", "lint.id_field 声明漂移（R1 全局 ID 去重取自它）")
	# 变异钉①：删掉 units[].loadout_id 那条 → 遭遇里的出招表引用不再被 R2 校验，本条转红。
	# 变异钉②：删掉 units[].character.statuses[].status_id 那条（= D-23 之前的原状）→ 本条转红。
	#   它守的洞：内嵌 character 的起手状态 ID 打错，loader 不查跨文件引用、linter 此前也不遍历
	#   units[].character.*，于是「金刚不坏」那格从此在打一个**没穿甲的**金刚尊者，sim 报告照出数。
	# ⚠️ 这条只堵「ID 拼错」，堵不住「键名拼错」（路径解析不到 = 静默跳过）——那由
	#    test_seed_character_keys_known_to_loader 单独守。
	assert_eq(lint.get("ref_fields"), [
		{"path": "units[].loadout_id", "category": "npc"},
		{"path": "units[].character.statuses[].status_id", "category": "status"},
	], "R2 ref_fields 声明漂移")
	assert_eq(lint.get("tag_fields"), [], "R3 tag_fields 声明漂移（encounter 自身不带 tag）")
	assert_eq(lint.get("weight_fields"), [], "R4 weight_fields 声明漂移（encounter 无权重字段；增援按 wave 排序不掷骰）")
	assert_eq(lint.get("registry_fields"), [], "R5 registry_fields 声明漂移（objective/side 是 loader 闭集，不走 registry）")


# ---------- 内嵌 character 的键名门（D-23 W1-B #2）----------

## seed encounter 里 `units[].character` 子树用到的**键名**，必须全部是 loader 认得的键。
## 判据：直接读 raw JSON（绕开 loader），逐层把出现过的键名与 loader 的键集求差；差集非空即红。
##
## 为什么必须绕开 loader：四层嵌套里**只有 character 那一层没有未知键守卫**——
##   units[].*                       → EncounterSetup.UNIT_KEYS 守卫（拼错即 push_error 返回 null）
##   units[].character.*             → **CharacterState.from_dict 无未知键守卫**（core/character_state.gd
##                                      整个 from_dict 里没有那个 for 循环）→ 拼错的键被静默丢弃
##   units[].character.stats.*       → Stats.STAT_KEYS 守卫
##   units[].character.statuses[].*  → StatusEffect.STATUS_KEYS 守卫
## 把 `statuses` 打成 `statues` 时的全仓信号面：不 push_error、不返回 null（故 test_seed_content_loads 的
## assert_not_null 绿）、to_dict() 照出 canonical 八键（故 round-trip 恒等——loader 有损，两边都丢同一个键）、
## `count == 39` 照样成立；而 check_content 的 lint.ref_fields 只解析**值**，路径 statuses[] 解析不到 =
## 静默跳过（连 SKIP 计数都不加，SKIP 只按目标类别记）。→ **今天全仓无一处会红**。本条是唯一的守卫。
func test_seed_character_keys_known_to_loader() -> void:
	# 参照集的单一权威 = loader 自己：canonical to_dict() 的键 = 归一化后承认的全部字段。
	var char_keys: Array = CharacterState.new().to_dict().keys()
	char_keys.sort()
	# 变异钉：给 CharacterState 悄悄加一个键（或本断言的字面量被放宽）→ 本条转红。
	# 没有它，参照集可以被无声撑大，上面那条差集比对就会退化成恒真。
	assert_eq(char_keys,
		["display_name", "equipped_items", "id", "skills", "stats", "statuses", "tags", "traits"],
		"CharacterState canonical 键集漂移（它是本门的参照集，改 core 须同改本断言）")

	var stat_keys: Array = _to_array(Stats.STAT_KEYS)
	var status_keys: Array = _to_array(StatusEffect.STATUS_KEYS)

	var dir := DirAccess.open(SEED_DIR)
	assert_not_null(dir, "seed 目录应存在：%s" % SEED_DIR)
	if dir == null:
		return
	var unknown: Array = []      # ["<file> units[<uid>].character.<key>", ...]
	var characters := 0          # 扫到的内嵌 character 个数（反空转）
	var status_entries := 0      # 扫到的 statuses[] 元素个数（反空转：证明真的下钻到了那一层）
	for fname in dir.get_files():
		if not fname.ends_with(".json"):
			continue
		var raw: Variant = JSON.parse_string(FileAccess.get_file_as_string(SEED_DIR + fname))
		assert_eq(typeof(raw), TYPE_DICTIONARY, "%s 顶层应是 JSON 对象" % fname)
		if typeof(raw) != TYPE_DICTIONARY:
			continue
		var units: Variant = (raw as Dictionary).get("units", [])
		if typeof(units) != TYPE_ARRAY:
			continue
		for u in (units as Array):
			if typeof(u) != TYPE_DICTIONARY:
				continue
			var uid: String = str((u as Dictionary).get("id", "?"))
			var ch: Variant = (u as Dictionary).get("character", null)
			if typeof(ch) != TYPE_DICTIONARY:
				continue
			characters += 1
			for k in (ch as Dictionary):
				if not char_keys.has(k):
					unknown.append("%s units[%s].character.%s" % [fname, uid, k])
			# stats / statuses 两层虽有 loader 守卫（拼错会 push_error），仍一并比对：
			# 同一处判据、同一条错误信息，且守卫将来若被删本门仍在。
			var st: Variant = (ch as Dictionary).get("stats", null)
			if typeof(st) == TYPE_DICTIONARY:
				for sk in (st as Dictionary):
					if not stat_keys.has(sk):
						unknown.append("%s units[%s].character.stats.%s" % [fname, uid, sk])
			var sts: Variant = (ch as Dictionary).get("statuses", null)
			if typeof(sts) == TYPE_ARRAY:
				for e in (sts as Array):
					if typeof(e) != TYPE_DICTIONARY:
						continue
					status_entries += 1
					for ek in (e as Dictionary):
						if not status_keys.has(ek):
							unknown.append("%s units[%s].character.statuses[].%s" % [fname, uid, ek])
	assert_eq(unknown, [], "seed encounter 出现 loader 不认得的键名（拼错 / 废弃字段，会被静默丢弃）：%s" % [unknown])
	# 反空转：若遍历写坏（如键名取错、目录空），差集必然为空 = 上面那条恒真。两个计数把 no-op 排除掉。
	assert_gt(characters, 0, "应至少扫到一个内嵌 character（否则本门在空转）")
	assert_gt(status_entries, 0, "应至少扫到一个 character.statuses 元素（否则 statuses 那一层从未被下钻）")


# ---------- W-2：新挂的那条罩门，与它在管线里的实际方向一致（差值形式） ----------
#
# W-2 给 `encounter.qinghe.stone_arhat` 的敌方单位挂上了 `status.qinghe.shishen`
# （石身（罩门畏雷），`resists: {thunder: -8000}`）—— **全仓第二个挂 `resists` 的敌人**。
#
# **这一条只钉一件事，而且是差值形式**：那个负号在**伤害管线里真的是「增伤」**，不是一句写在
# `display_name` 里的话。R-1 §2.4 记过同一个病的另一面：两件甲的名字写着「罩门畏雷」「避雷罡气」，
# 而在 R-1 之前**没有任何敌人打雷**，于是那两行字恒等于一句谎话。**一条 `resists` 只有在
# 真有人拿对应属性打它时才有意义，故本门必须自己制造那个攻击方**（换玩家 kit，不改内容）。
#
# **分母写全套（两侧都有样本）**：
#   · **正样本** = 玩家换成全仓唯一挂 `element: thunder` 招式的 build（`npc.qinghe.chen_yu.oneshot`）：
#     20 颗 seed（两个不重叠段各 10 颗）逐场比「第一次打到断臂罗汉那一下扣了多少血」，**挂着必须严格更多**。
#     取**第一下**是刻意的：它在两侧之间除 resist 那一段外逐位同源（同 seed、同决策、同命中掷骰、
#     `crit_chance_bp==10000` 按端点约定不掷骰），之后两侧的状态已经岔开，再比就不是同一个自变量了。
#   · **负样本** = 模板自带的起手 build（全槽 `element: neutral`）：同一批 seed，两场的**打法指纹**
#     （result / turns / 每个单位的终局 hp 与 hp_lost / 全部 `damage` 事件的 (actor, target, hp_loss) 序列）
#     **必须逐位相同** —— `resists` 的键是 `thunder`，一个不打雷的 build 必须**一个字都不受影响**。
#     少了这一半，「把 resists 换成一条全属性减伤」这种变异不会红。
#
# ⚠️ **这里刻意不用 `final_state_hash`，而这一条是实测撞出来的**：那条状态本身进 canonical state
# （`units[arhat].statuses`），故挂与不挂的 `final_state_hash` **必然不同** —— 那是**形状差异，不是行为差异**。
# 拿它当判据会得到一条恒红的门，而它红的理由与「这条词条做了什么」无关。故指纹**刻意排除 statuses 那一层**，
# 只留「这场仗怎么打的」。（本棒的探针另有一个更宽的旁证：起手/控制/脱离三套 build × 石佛崖 × n=400×2 窗口，
# 终局 hp 向量与挂之前**逐位相同**，见留档 §三。）
#
# **它不做的事**：不复述 `DamagePipeline` 的任何算式（那是 combat 内核的话，本门只读报告里的 `hp_loss`），
# 也不断言具体倍数 —— 断言倍数 = 把 `fold_factor_bp` 抄一遍，改一次夹取两边一起动、永远不红。

const W2_ARHAT_ENC_PATH := SEED_DIR + "stone_arhat.json"
const W2_FLAW_ID := "status.qinghe.shishen"
const W2_ARHAT_UID := "arhat"
const W2_PLAYER_UID := "player"
## 正样本那一侧的攻击方：**单槽 `skill.blade.benlei_dao` 的雷属性演示 build**。
##
## ⚠️ **HH-1 把它从 `npc.qinghe.chen_yu.oneshot` 换到了这里，而换的理由正是这道门自己抓到的一个病。**
## HH-1 给克制 build 补了一槽（1 槽 → `[寒潭掌, 奔雷刀]`），于是**玩家打出的第一下不再是那一记雷**，
## 而本门量的恰恰是「第一下」——它当场红了，**但它的红字说的是「那个负号在管线里什么都没做」，
## 而管线一个字都没变**。病灶在下面前提③：它问的是「这份 loadout **有没有**一槽打雷」，
## 而测量读的是「**第一下**是不是一记雷」——**前提校验的命题和被测量的命题不是同一个**。
## 两条修法都做了：
##   ① **换攻击方**：`npc.qinghe.chen_yu.thunder` 是 S2 就有的**雷属性演示 build**（单槽奔雷刀），
##      **不在 `SkeletonGameState.BUILD_CHOICES` 里、玩家选不到**，故没有任何平衡棒会去动它 ——
##      而 `.oneshot` 是玩家真能练的四套之一，被 S3/G1/FF1/HH1 反复调过。
##      **一道机制门不该把自己拴在一个正在被调平衡的 build 上。**
##   ② **补前提③b**（下面循环里那条）：**被量的那一下必须真的是一记雷**，逐 seed 断言。
##      有了它，将来谁再把攻击方换成一个第一下不打雷的 build，红字会指着「第一下不是雷」，
##      而不是诬告伤害管线。（EXEC_PLAN「一条门必须能活过它自己要抓的那个变异」的同族：
##      **门不但要红，红字还要说对原因**。）
const W2_THUNDER_BUILD := "npc.qinghe.chen_yu.thunder"
## 模板自带的起手 build（四槽全 `neutral`）—— 负样本那一侧。
const W2_NEUTRAL_BUILD := "npc.qinghe.chen_yu"
## 两个不重叠的 seed 段各 10 颗（同本仓「分布性陈述给两个窗口」的惯例；本门是逐场断言、非分布陈述，
## 分两段是为了不让结论挂在某一小段掷骰上）。
const W2_SEEDS: Array = [
	1, 2, 3, 5, 8, 13, 21, 34, 55, 89,
	1001, 1002, 1003, 1005, 1008, 1013, 1021, 1034, 1055, 1089,
]


func _w2_raw() -> Dictionary:
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(W2_ARHAT_ENC_PATH))
	return parsed as Dictionary if typeof(parsed) == TYPE_DICTIONARY else {}


## 那份真实模板的一个变体：`keep_flaw=false` 摘掉敌方那条罩门词条、`player_loadout` 换玩家 kit。
## **只动这两处**，其余逐字段照抄内容文件 —— 差值门的两侧必须只差被测的那一件事。
func _w2_setup(keep_flaw: bool, player_loadout: String) -> EncounterSetup:
	var d: Dictionary = _w2_raw().duplicate(true)
	for u in (d.get("units", []) as Array):
		var unit: Dictionary = u
		if String(unit.get("side", "")) == "player":
			unit["loadout_id"] = player_loadout
			continue
		if keep_flaw:
			continue
		var ch: Dictionary = unit.get("character", {})
		var kept: Array = []
		for s in (ch.get("statuses", []) as Array):
			if String((s as Dictionary).get("status_id", "")) != W2_FLAW_ID:
				kept.append(s)
		ch["statuses"] = kept
	return EncounterSetup.from_dict(d)


## 玩家第一次打到某个单位那一下的 `hp_loss`（−1 = 这一场一次都没打到）。
func _w2_first_hit(report: Dictionary, target_uid: String) -> int:
	for e in (report.get("events", []) as Array):
		var ev: Dictionary = e
		if String(ev.get("type", "")) != BattleSim.EV_DAMAGE:
			continue
		if String(ev.get("actor", "")) != W2_PLAYER_UID or String(ev.get("target", "")) != target_uid:
			continue
		return int(ev.get("hp_loss", 0))
	return -1


## 「这场仗怎么打的」指纹：result / turns / 每单位终局 hp 与 hp_lost / 全部 `damage` 事件的
## (actor, target, hp_loss) 序列。**刻意不含 statuses 那一层**（理由见本组文件头的 ⚠️ 段）。
func _w2_fingerprint(report: Dictionary) -> Array:
	var out: Array = [String(report["result"]), int(report["turns"])]
	for u in ((report["outcome"] as Dictionary)["units"] as Array):
		var unit: Dictionary = u
		out.append([String(unit["id"]), int(unit["hp"]), int(unit["hp_lost"])])
	for e in (report.get("events", []) as Array):
		var ev: Dictionary = e
		if String(ev.get("type", "")) != BattleSim.EV_DAMAGE:
			continue
		out.append([String(ev["actor"]), String(ev["target"]), int(ev["hp_loss"])])
	return out


## 玩家打到 `target_uid` 的**第一下**用的是哪一招（`EV_HIT` 带 `skill`，`EV_DAMAGE` 不带；
## 两者在 `battle_sim.gd:566-577` 同一段里成对 emit，故取 `EV_HIT` 就是取被量的那一下）。
## 空串 = 这一场一次都没打中。**HH-1 补**：前提③b 用它，见 `W2_THUNDER_BUILD` 的注释。
func _w2_first_hit_skill(report: Dictionary, target_uid: String) -> String:
	for e in (report.get("events", []) as Array):
		var ev: Dictionary = e
		if String(ev.get("type", "")) != BattleSim.EV_HIT:
			continue
		if String(ev.get("actor", "")) != W2_PLAYER_UID or String(ev.get("target", "")) != target_uid:
			continue
		return String(ev.get("skill", ""))
	return ""


## 某个 skill id 的 `element`（查不到 → 空串）。
func _w2_element_of(skill_id: String) -> String:
	var sk: Variant = (BattleAssembler.load_libs()["skills"] as Dictionary).get(skill_id, null)
	return String((sk as SkillDef).element) if sk is SkillDef else ""


## 一份 loadout 的全部槽位里有没有非 `neutral` 的招式（前提门用；走 `BattleAssembler.load_libs()`）。
func _w2_deals_element(loadout_id: String, element: String) -> bool:
	var libs := BattleAssembler.load_libs()
	var lo: Variant = (libs["loadouts"] as Dictionary).get(loadout_id, null)
	if not (lo is LoadoutDef):
		return false
	for slot in (lo as LoadoutDef).slots:
		var sk: Variant = (libs["skills"] as Dictionary).get(String((slot as Dictionary)["skill_id"]), null)
		if sk is SkillDef and String((sk as SkillDef).element) == element:
			return true
	return false


func test_w2_the_new_flaw_points_the_same_way_the_damage_does() -> void:
	# ---- 前提①：模板的**敌方**那一侧真的挂着它（原始 JSON 这条路，不经 loader）----
	var hung: Array = []
	for u in (_w2_raw().get("units", []) as Array):
		if String((u as Dictionary).get("side", "")) != "enemy":
			continue
		for s in (((u as Dictionary).get("character", {}) as Dictionary).get("statuses", []) as Array):
			hung.append(String((s as Dictionary).get("status_id", "")))
	assert_true(hung.has(W2_FLAW_ID),
		("前提：`encounter.qinghe.stone_arhat` 的敌方单位应挂着 '%s' —— 它是**全仓第二个挂 `resists` 的敌人**，"
			+ "摘掉它，「敌人怕什么」那条链就退回只有 boss 一个正样本。实测挂着 %s")
			% [W2_FLAW_ID, hung])
	# ---- 前提②：它对 thunder 是**负**的（负 = 罩门 = 增伤）。独立路径：BattleAssembler，不读上面那份 raw ----
	var statuses: Dictionary = BattleAssembler.load_libs()["statuses"]
	assert_true(statuses.has(W2_FLAW_ID), "前提：词条目录里应有 '%s'" % [W2_FLAW_ID])
	var flaw: StatusDef = statuses[W2_FLAW_ID]
	var bp: int = int(flaw.resists.get("thunder", 0))
	assert_lt(bp, 0,
		("前提：'%s' 的 `resists.thunder` 应为负（负 = 罩门 = 增伤，同 `status.qinghe.jingang_bufang` 的方向）。"
			+ "实测 %d —— 若哪天它变成正数，下面那条「挂着必须打得更疼」的方向就该跟着翻，来改门是一次显式决定")
			% [W2_FLAW_ID, bp])
	# ---- 前提③：两个自变量各自成立（否则「换成打雷的 build」这个对照是假的）----
	assert_true(_w2_deals_element(W2_THUNDER_BUILD, "thunder"),
		"前提：'%s' 应至少有一槽 `element: thunder`（正样本那一侧靠它）" % [W2_THUNDER_BUILD])
	assert_false(_w2_deals_element(W2_NEUTRAL_BUILD, "thunder"),
		("前提：模板自带的起手 build '%s' 应一槽雷都不打（负样本那一侧靠它）—— 它哪天学了雷，"
			+ "下面那条「逐位相同」会红，而那是对的") % [W2_NEUTRAL_BUILD])

	var t_with := _w2_setup(true, W2_THUNDER_BUILD)
	var t_without := _w2_setup(false, W2_THUNDER_BUILD)
	var n_with := _w2_setup(true, W2_NEUTRAL_BUILD)
	var n_without := _w2_setup(false, W2_NEUTRAL_BUILD)
	var usable: int = 0
	var sum_with: int = 0
	var sum_without: int = 0
	for s in W2_SEEDS:
		var seed: int = int(s)
		# 正样本：挂着罩门时，同一颗 seed 下玩家第一下必须扣得**更多**。
		var ra: Dictionary = BattleSim.resolve(t_with, seed)
		var fa := _w2_first_hit(ra, W2_ARHAT_UID)
		var fb := _w2_first_hit(BattleSim.resolve(t_without, seed), W2_ARHAT_UID)
		if fa < 0 or fb < 0:
			continue   # 这一场玩家一次都没打中（不构成样本，下面有反空转门数着）
		usable += 1
		sum_with += fa
		sum_without += fb
		# ---- 前提③b（**HH-1 补**）：被量的那一下必须真的是一记雷 ----
		# 前提③ 问的是「这份 loadout **有没有**一槽打雷」，而下面那条断言读的是「**第一下**」——
		# 两个命题不是同一个。HH-1 给 `.oneshot` 补槽时，前提③ 照过、下面那条当场红，
		# **而红字诬告了伤害管线**。补上这条之后，攻击方哪天换成一个第一下不打雷的 build，
		# 红的是这一条、红字指着真正的原因。（理由与出处见 `W2_THUNDER_BUILD` 的注释。）
		var fired := _w2_first_hit_skill(ra, W2_ARHAT_UID)
		assert_eq(_w2_element_of(fired), "thunder",
			("seed %d：被量的那一下必须真的是一记雷，实测打出的是 '%s'（element='%s'）。"
				+ "**这条红 = 下面那条差值断言在量一个错的东西**，与伤害管线无关："
				+ "去看正样本 build '%s' 的**第一槽**是不是还挂着 `element: thunder` 的招")
				% [seed, fired, _w2_element_of(fired), W2_THUNDER_BUILD])
		assert_gt(fa, fb,
			("seed %d：断臂罗汉挂着 '%s'（`resists.thunder = %d`，负 = 罩门）时，玩家那一记雷必须扣得更多 —— "
				+ "挂着 %d / 摘掉 %d。**不更多 = 那个负号在管线里什么都没做**，"
				+ "而内容文件与 `docs/ids_and_tags.md` 上写着的「罩门畏雷」就成了一句谎话（R-1 §2.4 那个病）")
				% [seed, W2_FLAW_ID, bp, fa, fb])
		# 负样本：不打雷的 build 必须**一个字都不受影响**（整场逐位相同）。
		var na: Dictionary = BattleSim.resolve(n_with, seed)
		var nb: Dictionary = BattleSim.resolve(n_without, seed)
		assert_eq(_w2_fingerprint(na), _w2_fingerprint(nb),
			("seed %d：起手 build（全槽 neutral）打这一场时，挂不挂 '%s' 必须**整场打法逐位相同** —— "
				+ "`resists` 的键是 `thunder`，它对不打雷的人不该有任何效力。"
				+ "两边打法不同 = 这条词条被写成了一条全属性减伤，那是另一件内容")
				% [seed, W2_FLAW_ID])
	assert_gt(usable, 15,
		"反空转：20 颗 seed 里应有 15 颗以上玩家真打到过断臂罗汉（实测 %d）—— 太少说明上面两条几乎没跑" % [usable])
	gut.p("[W2] 罩门差值门：%d/%d 颗 seed 可用 · 玩家首击 hp_loss 合计 挂着 %d vs 摘掉 %d（差 %+d）· 起手 build 侧 %d 场终态逐位相同" % [
		usable, W2_SEEDS.size(), sum_with, sum_without, sum_with - sum_without, usable])


# ---------- V-2b：眩晕的失效面必须是**有定价的**，不是一刀切 ----------
#
# V-2b 给 `encounter.qinghe.escort_loot_split` 的两个敌方单位挂上了 `status.qinghe.wangming_san`
# （亡命散（门户大开）），它把两件事焊在**同一个词条**里：
#   · **失效面** `control_toughness {threshold 100, gain_per_attempt 60, decay_per_turn 10}`
#     —— 硬控（`action_gate=="skip"`）不再必中，要连着来两次才破得开；
#   · **定价** `damage_taken_mod_bp: +3000` —— 代价是这个敌人**每挨一下都重 30%**（fold_group=vulnerability）。
#
# **为什么必须有下面这道门**：把这两半拆开，任何一半单独存在都是一件坏内容 ——
#   · 只有失效面 = **白送的免疫**。实测（留档 §三.2）：那样改，控制流在这一格的期望失血
#     0.49 → 33.16，而起手 build 的 400 场终局 hp 向量**与基线逐位相同** ——
#     **控制流被一刀切了，而没有任何一套 build 因此拿到补偿**。那不是定价，那是削。
#   · 只有定价 = 一个更软的敌人，与控制无关（控制流照样 0.10 期望失血）。
#
# **分母写全套（两侧都有样本，且两侧都是真跑出来的战报，不是我写的常量表）**：
#   · **A 半（失效面存在，且**不是**一刀切）** = 控制流 build（全仓唯一打硬控的玩家 build）跑真实内容：
#     `status_resisted` 与 `status_applied(status.stun)` **两者都必须 > 0** ——
#     拦截率恒 0 = 墙不存在；拦截率恒 1 = 一刀切。**本门要的是开区间 (0,1)。**
#     对照：把 `control_toughness` 归零（其余一字不改）→ `status_resisted` 必须**归零**，
#     证明那些拦截确实出自这一条词条，不是别处飘来的。
#   · **B 半（定价存在，且它是差值）** = 起手 build（一槽硬控都没有 → 失效面对它按构造惰性）：
#     b1 逐颗 seed 比「玩家第一次打到 `looter_a` 那一下扣了多少血」，**带定价必须严格更多**；
#     b2 同一批 seed，把**失效面**归零而留着定价 → 整场**打法指纹逐位相同**，
#     证明 b1 量到的是**定价**、不是墙的副作用。
#     取**第一下**的理由同 W-2 那道门（两侧除 vulnerability 那一段外逐位同源）。
#
# **变异钉的靶心就是 b1**：把内容里的 `damage_taken_mod_bp` 拿掉（= 白送的免疫），
# 前提② 与 b1 同时红，红字里那句话是本门存在的全部理由。
#
# **它不做的事**：不断言具体倍数（断言倍数 = 把 `fold_factor_bp` 抄一遍，改一次夹取两边一起动、
# 永远不红）；不断言控制流在这一格「必须输」（那是一条统计结论，n=400×两窗口的配对 CI 在留档 §四，
# 不该塞进一条 20 颗 seed 的逐场门里冒充确定性事实）。

const V2B_ENC_PATH := SEED_DIR + "escort_loot_split.json"
const V2B_STATUS_ID := "status.qinghe.wangming_san"
const V2B_ARENA_ID := "topology.arena.standoff"
## 全仓唯一被玩家打得出来的硬控（`action_gate == "skip"`）。
const V2B_HARD_CC := "status.stun"
## 打得出硬控的玩家 build（首槽 `skill.fist.leiyin_quan`，AoE 95% 眩晕）——A 半与 b2 的攻击方。
const V2B_CONTROL_BUILD := "npc.qinghe.chen_yu.control"
## 模板自带的起手 build，一槽硬控都没有 —— B 半靠它把「墙」这个自变量按构造钉成 0。
const V2B_NO_CC_BUILD := "npc.qinghe.chen_yu"
const V2B_TARGET_UID := "looter_a"
## 同 W-2 那道门的取法：两个不重叠 seed 段各 10 颗（逐场断言、非分布陈述，分两段只为不押在一小段掷骰上）。
const V2B_SEEDS: Array = [
	1, 2, 3, 5, 8, 13, 21, 34, 55, 89,
	1001, 1002, 1003, 1005, 1008, 1013, 1021, 1034, 1055, 1089,
]


func _v2b_raw() -> Dictionary:
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(V2B_ENC_PATH))
	return parsed as Dictionary if typeof(parsed) == TYPE_DICTIONARY else {}


## 那份真实模板的一个变体：只换玩家 kit，敌方一个字段都不动（本门的自变量在 libs 那一侧，不在 setup）。
func _v2b_setup(player_loadout: String) -> EncounterSetup:
	var d: Dictionary = _v2b_raw().duplicate(true)
	for u in (d.get("units", []) as Array):
		var unit: Dictionary = u
		if String(unit.get("side", "")) == "player":
			unit["loadout_id"] = player_loadout
	return EncounterSetup.from_dict(d)


## 真实内容库的一个变体：把 `status.qinghe.wangming_san` 的**失效面**/**定价**各自归零。
## 走 `StatusDef.to_dict → 改一个键 → from_dict`（不手搓 StatusDef），故其余字段逐字来自内容文件。
func _v2b_libs(keep_wall: bool, keep_price: bool) -> Dictionary:
	var libs: Dictionary = BattleAssembler.load_libs()
	var statuses: Dictionary = (libs["statuses"] as Dictionary).duplicate()
	var base: Variant = statuses.get(V2B_STATUS_ID, null)
	if base is StatusDef:
		var raw: Dictionary = (base as StatusDef).to_dict()
		if not keep_wall:
			raw["control_toughness"] = {"threshold": 0, "gain_per_attempt": 0, "decay_per_turn": 0}
		if not keep_price:
			raw["damage_taken_mod_bp"] = 0
		statuses[V2B_STATUS_ID] = StatusDef.from_dict(raw)
	libs["statuses"] = statuses
	return libs


func _v2b_resolve(setup: EncounterSetup, seed: int, libs: Dictionary) -> Dictionary:
	return BattleSim.resolve_with(setup, seed, [], libs, BattleAssembler.load_arena(V2B_ARENA_ID))


func _v2b_count(report: Dictionary, type: String, status: String) -> int:
	var n: int = 0
	for e in (report.get("events", []) as Array):
		var ev: Dictionary = e
		if String(ev.get("type", "")) == type and String(ev.get("status", "")) == status:
			n += 1
	return n


## 玩家第一次打到某个单位那一下的 `hp_loss`（−1 = 这一场一次都没打到）。
func _v2b_first_hit(report: Dictionary, target_uid: String) -> int:
	for e in (report.get("events", []) as Array):
		var ev: Dictionary = e
		if String(ev.get("type", "")) != BattleSim.EV_DAMAGE:
			continue
		if String(ev.get("actor", "")) != W2_PLAYER_UID or String(ev.get("target", "")) != target_uid:
			continue
		return int(ev.get("hp_loss", 0))
	return -1


## 一份 loadout 的槽位里有没有招能施加硬控（`action_gate == "skip"`）。走 `BattleAssembler.load_libs()`。
func _v2b_applies_hard_cc(loadout_id: String) -> bool:
	var libs := BattleAssembler.load_libs()
	var lo: Variant = (libs["loadouts"] as Dictionary).get(loadout_id, null)
	if not (lo is LoadoutDef):
		return false
	for slot in (lo as LoadoutDef).slots:
		var sk: Variant = (libs["skills"] as Dictionary).get(String((slot as Dictionary)["skill_id"]), null)
		if not (sk is SkillDef):
			continue
		for eff in (sk as SkillDef).effects:
			var e: Dictionary = eff
			if String(e.get("type", "")) != "apply_status":
				continue
			var sd: Variant = (libs["statuses"] as Dictionary).get(String(e.get("status", "")), null)
			if sd is StatusDef and (String((sd as StatusDef).action_gate) == "skip" or (sd as StatusDef).immobilize):
				return true
	return false


func test_v2b_the_stun_wall_is_priced_not_a_blanket_immunity() -> void:
	# ---- 前提①：模板的**两个**敌方单位都挂着它（原始 JSON 这条路，不经 loader）----
	var carriers: Array = []
	var enemies: int = 0
	for u in (_v2b_raw().get("units", []) as Array):
		if String((u as Dictionary).get("side", "")) != "enemy":
			continue
		enemies += 1
		for s in (((u as Dictionary).get("character", {}) as Dictionary).get("statuses", []) as Array):
			if String((s as Dictionary).get("status_id", "")) == V2B_STATUS_ID:
				carriers.append(String((u as Dictionary).get("id", "")))
	assert_eq(carriers.size(), enemies,
		("前提：`encounter.qinghe.escort_loot_split` 的**每一个**敌方单位都该挂着 '%s' —— "
			+ "只挂一半会让下面那几条读数变成「一半的墙」，而留档 §三.1 报的是整格的读数。"
			+ "实测 %d/%d 挂着（%s）") % [V2B_STATUS_ID, carriers.size(), enemies, carriers])
	# ---- 前提②：那个词条的**两半都在**（独立路径：BattleAssembler，不读上面那份 raw）----
	var statuses: Dictionary = BattleAssembler.load_libs()["statuses"]
	assert_true(statuses.has(V2B_STATUS_ID), "前提：词条目录里应有 '%s'" % [V2B_STATUS_ID])
	var wm: StatusDef = statuses[V2B_STATUS_ID]
	var threshold: int = int(wm.control_toughness.get("threshold", 0))
	var price_bp: int = int(wm.damage_taken_mod_bp)
	assert_gt(threshold, 0,
		"前提：'%s' 的 `control_toughness.threshold` 应 > 0（=激活），实测 %d" % [V2B_STATUS_ID, threshold])
	assert_gt(price_bp, 0,
		("前提：'%s' 的 `damage_taken_mod_bp` 应 > 0 —— **这一条就是那个价钱**。"
			+ "把它拿掉，这个敌人就是白拿了一个硬控免疫：控制流被一刀切，而没有任何一套 build "
			+ "因此得到补偿（实测留档 §三.2：起手 build 的 400 场终局 hp 向量与基线逐位相同）。"
			+ "**本仓不认可无定价的失效面**，故这一行是内容纪律，不是数值口味。实测 %d")
			% [V2B_STATUS_ID, price_bp])
	# ---- 前提③：两个自变量各自成立 ----
	assert_true(_v2b_applies_hard_cc(V2B_CONTROL_BUILD),
		"前提：'%s' 应至少有一槽打得出硬控（A 半靠它）" % [V2B_CONTROL_BUILD])
	assert_false(_v2b_applies_hard_cc(V2B_NO_CC_BUILD),
		("前提：模板自带的起手 build '%s' 应一槽硬控都没有（B 半的惰性对照靠它）—— "
			+ "它哪天学了眩晕，下面 b2 那条「逐位相同」会红，而那是对的") % [V2B_NO_CC_BUILD])

	var real_libs := _v2b_libs(true, true)
	var no_wall_libs := _v2b_libs(false, true)
	var no_price_libs := _v2b_libs(true, false)
	var cc_setup := _v2b_setup(V2B_CONTROL_BUILD)
	var flat_setup := _v2b_setup(V2B_NO_CC_BUILD)

	# ---- A 半：失效面存在（拦截 > 0），而且**不是一刀切**（放行 > 0）----
	var blocked: int = 0
	var passed: int = 0
	var blocked_no_wall: int = 0
	var passed_no_wall: int = 0
	for s in V2B_SEEDS:
		var seed: int = int(s)
		var rep := _v2b_resolve(cc_setup, seed, real_libs)
		blocked += _v2b_count(rep, BattleSim.EV_STATUS_RESISTED, V2B_HARD_CC)
		passed += _v2b_count(rep, BattleSim.EV_STATUS_APPLIED, V2B_HARD_CC)
		var rep0 := _v2b_resolve(cc_setup, seed, no_wall_libs)
		blocked_no_wall += _v2b_count(rep0, BattleSim.EV_STATUS_RESISTED, V2B_HARD_CC)
		passed_no_wall += _v2b_count(rep0, BattleSim.EV_STATUS_APPLIED, V2B_HARD_CC)
	assert_gt(blocked, 0,
		("A-1：控制流打这一格时，'%s' 必须真的拦下过硬控（实测 %d 次）—— 一次都没拦下 = "
			+ "`control_toughness` 那三个数在这套节奏下够不着，失效面根本不存在") % [V2B_STATUS_ID, blocked])
	assert_gt(passed, 0,
		("A-2：**同一批 seed 里硬控也必须成功施加过**（实测 %d 次）—— 全被拦下 = 一刀切的免疫，"
			+ "而本仓要的是「要连着来两次才破得开」的**预热期**。boss 的 `jingang_bufang` "
			+ "（gain 40 / decay 15）在 cd 2 的节奏下就是全拦，本条正是不许这一格再来一份") % [passed])
	assert_eq(blocked_no_wall, 0,
		("A-3：把 `control_toughness` 归零（其余一字不改）后，`status_resisted` 必须归零 —— "
			+ "实测仍有 %d 次，说明 A-1 数到的拦截不全是这条词条干的，本门的自变量不干净") % [blocked_no_wall])
	assert_gt(passed_no_wall, passed,
		("A-4：拆掉墙之后成功施加的硬控必须严格变多（实测 摘墙 %d vs 挂着 %d）—— "
			+ "不变 = 那面墙在这一格上一次都没起作用") % [passed_no_wall, passed])

	# ---- B 半：定价存在，且它是差值 ----
	var usable: int = 0
	var sum_priced: int = 0
	var sum_free: int = 0
	for s in V2B_SEEDS:
		var seed: int = int(s)
		var fa := _v2b_first_hit(_v2b_resolve(flat_setup, seed, real_libs), V2B_TARGET_UID)
		var fb := _v2b_first_hit(_v2b_resolve(flat_setup, seed, no_price_libs), V2B_TARGET_UID)
		if fa < 0 or fb < 0:
			continue   # 这一场玩家一次都没打中该单位（不构成样本，下面有反空转门数着）
		usable += 1
		sum_priced += fa
		sum_free += fb
		assert_gt(fa, fb,
			("b1 · seed %d：带着定价（`damage_taken_mod_bp = %d`）时，玩家打在 '%s' 身上的第一下必须**严格更重** —— "
				+ "实测 带定价 %d / 拿掉定价 %d。**不更重 = 这个敌人白拿了一个硬控免疫**："
				+ "控制流在这一格被一刀切，而不带控制流的人一个铜板的补偿都没拿到。"
				+ "那正是本门存在的理由（留档 §三.2 那张 2×2 分解表的左下角）")
				% [seed, price_bp, V2B_TARGET_UID, fa, fb])
		# b2 惰性对照：起手 build 一槽硬控都没有 → 那面墙对它按构造不该做任何事。
		assert_eq(_w2_fingerprint(_v2b_resolve(flat_setup, seed, real_libs)),
			_w2_fingerprint(_v2b_resolve(flat_setup, seed, no_wall_libs)),
			("b2 · seed %d：起手 build（一槽硬控都没有）打这一场时，'%s' 的 `control_toughness` "
				+ "挂不挂必须**整场打法逐位相同** —— 不同 = 那面墙不只挡硬控（它该只对 "
				+ "`action_gate==skip` / `immobilize` 生效），而 b1 量到的就不再是纯粹的定价")
				% [seed, V2B_STATUS_ID])
	assert_gt(usable, 15,
		"反空转：20 颗 seed 里应有 15 颗以上玩家真打到过 '%s'（实测 %d）—— 太少说明 b1/b2 几乎没跑" % [V2B_TARGET_UID, usable])
	gut.p(("[V2b] 定价门：硬控 拦下 %d / 放行 %d（拦截率 %.1f%%，摘墙后 拦下 %d / 放行 %d）"
		+ " · 定价 %d/%d 颗 seed 可用 · 首击 hp_loss 合计 带定价 %d vs 拿掉 %d（差 %+d）") % [
		blocked, passed, 100.0 * blocked / maxi(blocked + passed, 1), blocked_no_wall, passed_no_wall,
		usable, V2B_SEEDS.size(), sum_priced, sum_free, sum_priced - sum_free])


# ---------- U-3：锁场是有预算的，而这一格不发钱（`escort_ironclad` 的内力旱区） ----------
#
# **它守的是什么**（一句话）：`encounter.qinghe.escort_ironclad` 把**全部三个单位**的 `qi_regen` 设成 0
# —— 于是「把对面全锁住」在这一格从**免费**变成**限量**：控制流的锁靠 `skill.fist.leiyin_quan`
# （`qi_cost 10`、cd 2）持续施法，60 点内力用完就再没有第二条锁；而起手 build 有一槽 `qi_cost == 0`
# 的兜底（柳叶飞刀），断供对它几乎不痛。**同一条断供，敌方那一侧就是定价** —— 夺甲贼的朴刀砍
# （`qi_cost 4`）也停发，四五回合后只剩普攻，于是**会挨打的人**（不锁场的 build）拿到补偿。
#
# **两半各有独立的牙**（变异钉靶心）：
#   · **A 半（失效面）** = 玩家侧 `qi_regen: 0`：A-1 控制流真的打出过 `insufficient_qi` 决策；
#     A-2 同一批 seed 里硬控**仍然施加成功过**（限量 ≠ 禁用，不是一刀切）；
#     A-3 把玩家侧改回 6（其余一字不改）→ `insufficient_qi` **归零**（自变量干净）；
#     A-4 改回 6 之后成功施加的硬控**严格变多**（那条旱情真的咬到了锁）。
#   · **B 半（另一侧那一半 = 定价）** = 敌方 `qi_regen: 0`：b1 敌人自己也打出 `insufficient_qi`，
#     且起手 build 20 颗 seed 合计失血**严格更少**；b2 `oneshot`（4.7 回合就收工、内力根本用不完）
#     打同一场，玩家侧那一半挂不挂**整场打法指纹逐位相同** —— 「多输入 ≠ 多内容」那条纪律
#     （Q-4 §4.2）在这里的形状：旱情只咬**持续施法**的人，不咬速杀的人。
#
# **它不做的事**：不断言控制流在这一格「必须输」（那是统计结论，n=400×两窗口的配对 CI 在留档 §三，
# 不该塞进一条 20 颗 seed 的逐场门里冒充确定性事实）；不复述任何伤害算式；不断言任何倍数。

const U3_ENC_NAME := "escort_ironclad.json"
const U3_ENC_PATH := SEED_DIR + U3_ENC_NAME
const U3_ARENA_ID := "topology.arena.standoff"
## 打得出硬控的玩家 build（首槽雷音拳，`qi_cost 10` / cd 2）—— A 半的攻击方。
const U3_LOCK_BUILD := "npc.qinghe.chen_yu.control"
## 模板自带的起手 build —— 它有一槽 `qi_cost == 0` 的兜底，故 B 半用它量「断供给了谁补偿」。
const U3_FALLBACK_BUILD := "npc.qinghe.chen_yu"
## 单槽速杀 build —— 内力在它收工之前根本用不完，故 b2 的惰性对照靠它。
const U3_BURST_BUILD := "npc.qinghe.chen_yu.oneshot"
## 断供前的原值（改回它 = 变异钉；A-3/A-4/b1 的对照臂也用它）。
const U3_PLAYER_REGEN_BEFORE: int = 6
const U3_ENEMY_REGEN_BEFORE: int = 2
## `ActionExecutor.R_INSUFFICIENT_QI`（决策 trace 的 reason；不是探针，是真实字段）。
const U3_DRY := "insufficient_qi"
## 同 W-2/V-2b 那两道门的取法：两个不重叠 seed 段各 10 颗（逐场断言、非分布陈述）。
const U3_SEEDS: Array = [
	1, 2, 3, 5, 8, 13, 21, 34, 55, 89,
	1001, 1002, 1003, 1005, 1008, 1013, 1021, 1034, 1055, 1089,
]


func _u3_raw() -> Dictionary:
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(U3_ENC_PATH))
	return parsed as Dictionary if typeof(parsed) == TYPE_DICTIONARY else {}


## 那份真实模板的一个变体：换玩家 kit + 分别给两侧的 `qi_regen` 赋值（−1 = 原样，不动内容）。
## **自变量在 setup 这一侧**（与 V-2b 相反：那道门的自变量在 libs 那一侧），故这里不碰任何内容库。
func _u3_setup(player_loadout: String, player_regen: int, enemy_regen: int) -> EncounterSetup:
	var d: Dictionary = _u3_raw().duplicate(true)
	for u in (d.get("units", []) as Array):
		var unit: Dictionary = u
		if String(unit.get("side", "")) == "player":
			unit["loadout_id"] = player_loadout
			if player_regen >= 0:
				unit["qi_regen"] = player_regen
		elif enemy_regen >= 0:
			unit["qi_regen"] = enemy_regen
	return EncounterSetup.from_dict(d)


func _u3_resolve(setup: EncounterSetup, seed: int) -> Dictionary:
	return BattleSim.resolve_with(
		setup, seed, [], BattleAssembler.load_libs(), BattleAssembler.load_arena(U3_ARENA_ID))


## 某一侧在这一场里「因为内力不足而放不出招」的决策条数（读真实 `rule_fire` trace 的 reason）。
func _u3_dry_rows(report: Dictionary, side_is_player: bool) -> int:
	var n: int = 0
	for e in (report.get("events", []) as Array):
		var ev: Dictionary = e
		if String(ev.get("type", "")) != BattleSim.EV_DECISION:
			continue
		if (String(ev.get("actor", "")) == W2_PLAYER_UID) != side_is_player:
			continue
		for r in (ev.get("rule_fire", []) as Array):
			if String((r as Dictionary).get("reason", "")) == U3_DRY:
				n += 1
	return n


func _u3_player_lost(report: Dictionary) -> int:
	for u in ((report["outcome"] as Dictionary)["units"] as Array):
		var unit: Dictionary = u
		if String(unit["id"]) == W2_PLAYER_UID:
			return int(unit["hp_lost"])
	return -1


## 一份 loadout 里「打得出硬控的那一槽」的 `qi_cost`（−1 = 没有这样的槽）。
func _u3_hard_cc_qi_cost(loadout_id: String) -> int:
	var libs := BattleAssembler.load_libs()
	var lo: Variant = (libs["loadouts"] as Dictionary).get(loadout_id, null)
	if not (lo is LoadoutDef):
		return -1
	for slot in (lo as LoadoutDef).slots:
		var sk: Variant = (libs["skills"] as Dictionary).get(String((slot as Dictionary)["skill_id"]), null)
		if not (sk is SkillDef):
			continue
		for eff in (sk as SkillDef).effects:
			var e: Dictionary = eff
			if String(e.get("type", "")) != "apply_status":
				continue
			var sd: Variant = (libs["statuses"] as Dictionary).get(String(e.get("status", "")), null)
			if sd is StatusDef and (String((sd as StatusDef).action_gate) == "skip" or (sd as StatusDef).immobilize):
				return int((sk as SkillDef).qi_cost)
	return -1


## 一份 loadout 全部槽位里最小的 `qi_cost`（0 = 有一槽白打的兜底）。空 loadout → -1。
func _u3_min_qi_cost(loadout_id: String) -> int:
	var libs := BattleAssembler.load_libs()
	var lo: Variant = (libs["loadouts"] as Dictionary).get(loadout_id, null)
	if not (lo is LoadoutDef):
		return -1
	var best: int = -1
	for slot in (lo as LoadoutDef).slots:
		var sk: Variant = (libs["skills"] as Dictionary).get(String((slot as Dictionary)["skill_id"]), null)
		if not (sk is SkillDef):
			continue
		var c: int = int((sk as SkillDef).qi_cost)
		if best < 0 or c < best:
			best = c
	return best


func test_u3_locking_the_field_has_a_qi_budget_and_this_cell_pays_no_stipend() -> void:
	# ---- 前提①：那份模板的**每一个**单位（两侧都算）都断供，分母写全套 ----
	var raw_units: Array = _u3_raw().get("units", [])
	var dry_player: int = 0
	var dry_enemy: int = 0
	var wet: Array = []
	var players: int = 0
	var enemies: int = 0
	for u in raw_units:
		var unit: Dictionary = u
		var regen: int = int(unit.get("qi_regen", 0))
		var is_player: bool = String(unit.get("side", "")) == "player"
		if is_player:
			players += 1
		else:
			enemies += 1
		if regen == 0:
			if is_player:
				dry_player += 1
			else:
				dry_enemy += 1
		else:
			wet.append("%s=%d" % [String(unit.get("id", "")), regen])
	assert_eq(wet, [],
		("前提①：'%s' 的**每一个**单位都该是 `qi_regen: 0` —— 只断一侧就不是本格那件事了："
			+ "只断玩家侧 = 一刀切（削控制流而没有任何一套 build 得到补偿，留档 §二.2 那张 2×2 的左下角，"
			+ "实测起手 build 反而更糟 +5.44/+6.98）；只断敌方侧 = 白送的减负（控制流一动不动 −0.13/−0.53）。"
			+ "实测这些单位还在回内力：%s") % [U3_ENC_NAME, wet])
	assert_eq(dry_player, players, "前提①：玩家侧 %d 个单位应全部断供，实测 %d" % [players, dry_player])
	assert_eq(dry_enemy, enemies, "前提①：敌方 %d 个单位应全部断供，实测 %d" % [enemies, dry_enemy])
	assert_gt(enemies, 0, "前提①：这份模板该有敌方单位")

	# ---- 前提②：全仓 seed 遭遇里「全员断供」的恰此一份（逐份扫 SEED_DIR，不抽查）----
	var dir := DirAccess.open(SEED_DIR)
	assert_not_null(dir, "seed 目录应存在：%s" % SEED_DIR)
	var droughts: Array = []
	var scanned: int = 0
	if dir != null:
		for fname in dir.get_files():
			if not fname.ends_with(".json"):
				continue
			scanned += 1
			var es := EncounterSetup.from_json_string(FileAccess.get_file_as_string(SEED_DIR + fname))
			if es == null:
				continue
			var all_dry: bool = true
			for u in es.units:
				if int((u as Dictionary)["qi_regen"]) != 0:
					all_dry = false
					break
			if all_dry:
				droughts.append(fname)
	assert_eq(droughts, [U3_ENC_NAME],
		("前提②：全仓 %d 份 seed 遭遇里，「两侧全员 `qi_regen: 0`」的应恰好只有 '%s' —— "
			+ "多出一份不是错，但它会让留档 §三 那四个跨格 CI 的对照组不再干净（对照必须是**没有旱情**的格），"
			+ "改内容的人请顺手复量那四个 CI。实测：%s") % [scanned, U3_ENC_NAME, droughts])

	# ---- 前提③：两个自变量各自成立（按机制判，不硬编码技能 ID）----
	var lock_cost: int = _u3_hard_cc_qi_cost(U3_LOCK_BUILD)
	assert_gt(lock_cost, 0,
		("前提③：'%s' 打得出硬控的那一槽必须**要内力**（实测 qi_cost=%d）—— 它要是白打的，"
			+ "断供对锁场按构造什么都做不了，本门整条 A 半就是空转") % [U3_LOCK_BUILD, lock_cost])
	var fallback_min: int = _u3_min_qi_cost(U3_FALLBACK_BUILD)
	assert_eq(fallback_min, 0,
		("前提③：起手 build '%s' 必须有一槽 `qi_cost == 0` 的兜底（实测最小 qi_cost=%d）—— "
			+ "那正是「同一条断供为什么咬控制流比咬它狠得多」的机制原因，"
			+ "它哪天没了，b1 那条差值就不再是本门解释的那件事") % [U3_FALLBACK_BUILD, fallback_min])

	var lock_dry := _u3_setup(U3_LOCK_BUILD, -1, -1)                              # 内容原样（两侧都断）
	var lock_wet := _u3_setup(U3_LOCK_BUILD, U3_PLAYER_REGEN_BEFORE, -1)          # 只把玩家侧改回去
	var flat_dry := _u3_setup(U3_FALLBACK_BUILD, -1, -1)
	var flat_enemy_wet := _u3_setup(U3_FALLBACK_BUILD, -1, U3_ENEMY_REGEN_BEFORE) # 只把敌方侧改回去
	var burst_dry := _u3_setup(U3_BURST_BUILD, -1, -1)
	var burst_player_wet := _u3_setup(U3_BURST_BUILD, U3_PLAYER_REGEN_BEFORE, -1)

	# ---- A 半：锁场被**限量**（不是被禁用）----
	var dry_rows: int = 0
	var wet_rows: int = 0
	var locks_dry: int = 0
	var locks_wet: int = 0
	for s in U3_SEEDS:
		var seed: int = int(s)
		var rep := _u3_resolve(lock_dry, seed)
		dry_rows += _u3_dry_rows(rep, true)
		locks_dry += _v2b_count(rep, BattleSim.EV_STATUS_APPLIED, V2B_HARD_CC)
		var rep_wet := _u3_resolve(lock_wet, seed)
		wet_rows += _u3_dry_rows(rep_wet, true)
		locks_wet += _v2b_count(rep_wet, BattleSim.EV_STATUS_APPLIED, V2B_HARD_CC)
	assert_gt(dry_rows, 0,
		("A-1：控制流打这一格时，必须真的出现过「内力不足」的决策（实测 %d 条）—— "
			+ "一条都没有 = 60 点内力在这套节奏下够用到底，这一格的旱情根本没咬到锁") % [dry_rows])
	assert_gt(locks_dry, 0,
		("A-2：**同一批 seed 里硬控也必须成功施加过**（实测 %d 次）—— 一次都放不出来 = 把锁场直接禁掉，"
			+ "那是一刀切；本格要的是**限量**：前几回合照样锁得住，内力见底之后锁不住") % [locks_dry])
	assert_gt(dry_rows, wet_rows,
		("A-3：把玩家侧 `qi_regen` 改回 %d（其余一字不改）后，「内力不足」必须**严格变少** "
			+ "（实测 有旱 %d 条 vs 无旱 %d 条）—— 不变 = A-1 数到的断供不是这一格的旱情造成的。"
			+ "⚠️ **无旱那一侧不是 0，而这条实测事实本身就是一个读数**：控制流的内力本来就在线上跳"
			+ "（雷音拳 10 + 横扫 15 + 寒潭 10 对 6/回合的回复），这一格只是把那条线拉到 0，"
			+ "故本条断的是**严格变少**、不是「归零」——写成归零就是把一个不成立的事实钉进门里")
			% [U3_PLAYER_REGEN_BEFORE, dry_rows, wet_rows])
	assert_gt(locks_wet, locks_dry,
		("A-4：把玩家侧内力回复改回来之后，成功施加的硬控必须**严格变多**（实测 有旱 %d vs 无旱 %d）—— "
			+ "不变 = 这一格的旱情在锁场这件事上一次都没起作用，而**「锁住不再等于赢」正是靠这一条**："
			+ "把这三行 `qi_regen` 改回去，控制流就又能从头锁到尾，这一格立刻变回它必胜的那 10 格之一")
			% [locks_dry, locks_wet])

	# ---- B 半：同一条断供作用在敌方那一侧 = 定价（它发给会挨打的人）----
	var enemy_dry_rows: int = 0
	var lost_dry: int = 0
	var lost_enemy_wet: int = 0
	var better: int = 0
	for s in U3_SEEDS:
		var seed: int = int(s)
		var a := _u3_resolve(flat_dry, seed)
		var b := _u3_resolve(flat_enemy_wet, seed)
		enemy_dry_rows += _u3_dry_rows(a, false)
		var la: int = _u3_player_lost(a)
		var lb: int = _u3_player_lost(b)
		lost_dry += la
		lost_enemy_wet += lb
		if la < lb:
			better += 1
		# b2 惰性对照：速杀 build 在收工之前根本用不到第二桶内力 → 玩家侧那一半对它按构造无事发生。
		assert_eq(_w2_fingerprint(_u3_resolve(burst_dry, seed)),
			_w2_fingerprint(_u3_resolve(burst_player_wet, seed)),
			("b2 · seed %d：单槽速杀 build '%s' 打这一场时，玩家侧 `qi_regen` 是 0 还是 %d "
				+ "必须**整场打法逐位相同** —— 不同 = 这一格的旱情不只咬「持续施法」，"
				+ "那 A 半量到的就不是「锁场的预算」，而是一条无差别的减益")
				% [seed, U3_BURST_BUILD, U3_PLAYER_REGEN_BEFORE])
	assert_gt(enemy_dry_rows, 0,
		("b1：**敌人自己也得付这笔账**（实测敌方「内力不足」决策 %d 条）—— 一条都没有 = "
			+ "这一格只断了玩家的供，而那正是留档 §二.2 判为一刀切的那一半") % [enemy_dry_rows])
	assert_lt(lost_dry, lost_enemy_wet,
		("b1：起手 build（一槽白打的兜底）在敌方也断供时，%d 颗 seed 合计失血必须**严格更少** "
			+ "（实测 敌方断供 %d vs 敌方照常回气 %d）—— 不更少 = 这一格只有失效面、没有定价："
			+ "控制流被限量，而不锁场的人一个铜板的补偿都没拿到")
			% [U3_SEEDS.size(), lost_dry, lost_enemy_wet])
	assert_gt(better, U3_SEEDS.size() / 2,
		"b1（不是靠一两场撑起来的）：%d 颗 seed 里应过半场次玩家失血更少，实测 %d" % [U3_SEEDS.size(), better])
	gut.p(("[U3] 内力旱区门：控制流「内力不足」决策 %d 条（改回 %d 后 %d 条）· 硬控施加 有旱 %d / 无旱 %d"
		+ " · 敌方「内力不足」决策 %d 条 · 起手 build %d 颗 seed 合计失血 敌方断供 %d vs 照常 %d（差 %+d，逐场更少 %d/%d）") % [
		dry_rows, U3_PLAYER_REGEN_BEFORE, wet_rows, locks_dry, locks_wet, enemy_dry_rows,
		U3_SEEDS.size(), lost_dry, lost_enemy_wet, lost_dry - lost_enemy_wet, better, U3_SEEDS.size()])


# ---------- X-2：承接链的第一份内容（`enemy_with_status` + `consume_status` + `armor_pen_flat`） ----------
#
# **它守的是什么**（一句话）：`encounter.qinghe.escort_loot_split` 的两个盗宝贼换上
# `npc.qinghe.escort_prybar`（撬甲锥 + 擒拿手 + 朴刀砍）之后，全仓第一次出现
# **「先造出一个状态、再用另一招专挑带着它的人打」** 这条链 —— 而这条链的三个零件在此之前
# **引擎全部实装、内容一份都没有**：
#   · 目标规则 `enemy_with_status`（`TargetRules.select`，读 `skill.consume_status` 做筛子）
#     —— 全仓 73 个 loadout 槽位一个都没选过它；
#   · `SkillDef.consume_status` —— 18 份技能内容全是 null，于是那条规则**恒返回空目标**（双重不可达）；
#   · `SkillDef.armor_pen_flat` —— skill 侧与 status 侧**双载体都是 0**，`DamagePipeline` 的
#     `mitig = max(eff_def − pen, 0)` 那一行从来没有被非零的 pen 走过。
#
# **玩家侧后果**（红字要能读出来的那件事）：没有这三样，这一格就退回「两个人轮流用同一招砍你」；
# 有了它，玩家看见的是一个**两拍**的敌人 —— 第一拍擒拿把你打残（`status.cripple`），
# 第二拍撬甲锥**只对残了的你**开火，而且那一锥**吃不到你的护甲**。
#
# **三条各有独立的牙**（变异钉靶心，逐条对应上面三个零件）：
#   · A（who 门真的在开关）：同一批 seed 里，`enemy_with_status` 这一槽**既出现过 `no_legal_target`**
#     （没打残你之前）**也出现过 `fired`**（打残之后）—— 只有其一 = 这条门要么恒关（那就是今天的
#     零内容状态）要么恒开（那它就不是一条链，只是一个换皮的 `nearest_enemy`）。
#   · B（筛子读的是 `consume_status` 而不是别的）：把该招的 `consume_status` 改成一个**没人带**的
#     状态（其余一字不改）→ 那一槽的 `fired` 必须**归零**。
#   · C（穿甲真的在减防）：把 `armor_pen_flat` 归零（其余一字不改）→ 玩家挨的第一锥必须**严格更轻**。
#
# **它不做的事**：不断言胜率/失血的任何分布结论（那是 `reports/x2_*.md` 的 `--sim` 读数，
# 不该塞进一条 20 颗 seed 的逐场门里冒充确定性事实）；不复述伤害算式；不断言任何倍数。

const X2_ENC_PATH := SEED_DIR + "escort_loot_split.json"
const X2_KIT_ID := "npc.qinghe.escort_prybar"
const X2_PRY_SKILL := "skill.hidden_weapon.qiaojia_zhui"
const X2_CHAIN_RULE := "enemy_with_status"
## 撬甲锥的承接状态 —— 由同一份 kit 的擒拿手造出来（`skill.grapple.qinna` → `status.cripple`）。
const X2_LINK_STATUS := "status.cripple"
## B 半的对照：一个真实存在、但这一格里**没有任何单位会带上**的状态。
const X2_ABSENT_STATUS := "status.thunder_ward"
const X2_SEEDS: Array = [
	1, 2, 3, 5, 8, 13, 21, 34, 55, 89,
	1001, 1002, 1003, 1005, 1008, 1013, 1021, 1034, 1055, 1089,
]


## 真实内容库的一个变体：把撬甲锥的某个字段改掉（走 `SkillDef.to_dict → 改一个键 → from_dict`，
## 不手搓 SkillDef，故其余字段逐字来自内容文件）。`pen < 0` / `link` 空 = 该项不改。
func _x2_libs(pen: int, link: String) -> Dictionary:
	var libs: Dictionary = BattleAssembler.load_libs()
	var skills: Dictionary = (libs["skills"] as Dictionary).duplicate()
	var base: Variant = skills.get(X2_PRY_SKILL, null)
	if base is SkillDef:
		var raw: Dictionary = (base as SkillDef).to_dict()
		if pen >= 0:
			raw["armor_pen_flat"] = pen
		if not link.is_empty():
			raw["consume_status"] = link
		skills[X2_PRY_SKILL] = SkillDef.from_dict(raw)
	libs["skills"] = skills
	return libs


func _x2_raw() -> Dictionary:
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(X2_ENC_PATH))
	return parsed as Dictionary if typeof(parsed) == TYPE_DICTIONARY else {}


func _x2_setup() -> EncounterSetup:
	return EncounterSetup.from_json_string(FileAccess.get_file_as_string(X2_ENC_PATH))


func _x2_resolve(seed: int, libs: Dictionary) -> Dictionary:
	return BattleSim.resolve_with(_x2_setup(), seed, [], libs, BattleAssembler.load_arena(V2B_ARENA_ID))


## 数某一槽（按 skill_id 认）的 rule_fire 行里，`reason` 命中给定值的条数（敌方侧决策）。
func _x2_rows(report: Dictionary, skill_id: String, reason: String) -> int:
	var n: int = 0
	for e in (report.get("events", []) as Array):
		var ev: Dictionary = e
		if String(ev.get("type", "")) != BattleSim.EV_DECISION:
			continue
		if String(ev.get("actor", "")) == W2_PLAYER_UID:
			continue
		for r in (ev.get("rule_fire", []) as Array):
			var row: Dictionary = r
			if String(row.get("skill_id", "")) != skill_id:
				continue
			if String(row.get("target_rule", "")) != X2_CHAIN_RULE:
				continue
			if String(row.get("reason", "")) == reason:
				n += 1
	return n


## 玩家挨的第一记撬甲锥的 `amount`（= `pre_shield`，护盾吸收**之前**的量；−1 = 这一场一锥都没挨到）。
## **刻意不用 `hp_loss`**：玩家的铁布衫（`on_hit_taken` → shield 40）常把头几锥整段吸掉，
## `hp_loss` 于是恒 0 —— 那会把「穿甲有没有减防」这件事藏在护盾后面，本门要量的是伤害本身。
## `damage` 事件不带 `skill`（S9 只报量），故认招走它前面那条 `hit`（S1，带 `skill`）——
## S1 与 S9 在 `_resolve_hit` 内对同一 (attacker, defender) 顺序成对，中间不会插入第三方的 damage。
func _x2_first_pry(report: Dictionary) -> int:
	var armed: bool = false
	for e in (report.get("events", []) as Array):
		var ev: Dictionary = e
		var t: String = String(ev.get("type", ""))
		if t == BattleSim.EV_HIT:
			armed = String(ev.get("skill", "")) == X2_PRY_SKILL \
				and String(ev.get("target", "")) == W2_PLAYER_UID
		elif t == BattleSim.EV_DAMAGE and armed and String(ev.get("target", "")) == W2_PLAYER_UID:
			return int(ev.get("amount", 0))
	return -1


func test_x2_the_status_chain_has_its_first_content() -> void:
	# ---- 前提①：两个盗宝贼都换上了那份 kit（原始 JSON 这条路，不经 loader）----
	var wearers: Array = []
	var enemies: int = 0
	for u in (_x2_raw().get("units", []) as Array):
		if String((u as Dictionary).get("side", "")) != "enemy":
			continue
		enemies += 1
		if String((u as Dictionary).get("loadout_id", "")) == X2_KIT_ID:
			wearers.append(String((u as Dictionary).get("id", "")))
	assert_eq(wearers.size(), enemies,
		("前提①：`encounter.qinghe.escort_loot_split` 的**每一个**敌方单位都该挂 '%s' —— "
			+ "只挂一半会让下面那几条读数变成「一半的链」。实测 %d/%d（%s）")
			% [X2_KIT_ID, wearers.size(), enemies, wearers])
	# ---- 前提②：那份 kit 的第一槽走承接链规则，且它的筛子有得可筛（独立路径：BattleAssembler）----
	var libs := BattleAssembler.load_libs()
	var kit: Variant = (libs["loadouts"] as Dictionary).get(X2_KIT_ID, null)
	assert_true(kit is LoadoutDef, "前提②：loadout 库里应有 '%s'" % [X2_KIT_ID])
	if not (kit is LoadoutDef):
		return
	var slot0: Dictionary = (kit as LoadoutDef).slots[0]
	assert_eq(String(slot0.get("target_rule", "")), X2_CHAIN_RULE,
		("前提②：'%s' 的首槽必须走 '%s' —— **全仓 73 个槽位在此之前一个都没选过它**，"
			+ "换回 nearest_enemy 就等于把这条链拆回一记无条件的重击") % [X2_KIT_ID, X2_CHAIN_RULE])
	var pry: Variant = (libs["skills"] as Dictionary).get(X2_PRY_SKILL, null)
	assert_true(pry is SkillDef, "前提②：技能库里应有 '%s'" % [X2_PRY_SKILL])
	if not (pry is SkillDef):
		return
	# ⚠️ 这里刻意**不写** `String(sk.consume_status)`：该字段的 identity 恰好就是本门要抓的那个变异
	# （null），而 `String(null)` 在 GDScript 里是运行时错误 —— 那会让本门以 "Unexpected Errors" 红，
	# 红字里读不出任何玩家侧后果。**一条门必须能活过它自己要抓的那个变异。**（实测踩过一次）
	var link: Variant = (pry as SkillDef).consume_status
	assert_true(link is String and String(link) == X2_LINK_STATUS,
		("前提②：'%s' 的 `consume_status` 必须是 '%s' —— 它是 `TargetRules.select` 里那个筛子的**唯一**"
			+ "来源（`enemy_with_status` 分支只读这一个字段）；写成 null，那条规则**恒返回空目标**，"
			+ "这一槽就永远不放：玩家再也挨不到第二拍，这一格退回「两个人轮流用同一招砍你」，"
			+ "而 GUT 与七道 Python 门一条都不会红。实测 %s")
			% [X2_PRY_SKILL, X2_LINK_STATUS, link])
	assert_gt((pry as SkillDef).armor_pen_flat, 0,
		("前提②：'%s' 的 `armor_pen_flat` 必须 > 0 —— 它是全仓**第一个**非零的穿甲载体"
			+ "（skill 侧与 status 侧此前都是 0），归零 = `DamagePipeline` 那一行 `max(eff_def − pen, 0)` "
			+ "又变回恒等式。实测 %d") % [X2_PRY_SKILL, (pry as SkillDef).armor_pen_flat])

	var real_libs := _x2_libs(-1, "")
	var no_pen_libs := _x2_libs(0, "")
	var wrong_link_libs := _x2_libs(-1, X2_ABSENT_STATUS)

	# ---- A：who 门既关过也开过（一条链，不是一记无条件重击，也不是一条恒关的死规则）----
	var closed: int = 0
	var opened: int = 0
	var opened_wrong_link: int = 0
	for s in X2_SEEDS:
		var seed: int = int(s)
		var rep := _x2_resolve(seed, real_libs)
		closed += _x2_rows(rep, X2_PRY_SKILL, ActionExecutor.R_NO_LEGAL_TARGET)
		opened += _x2_rows(rep, X2_PRY_SKILL, ActionExecutor.R_SELECTED)
		opened_wrong_link += _x2_rows(_x2_resolve(seed, wrong_link_libs), X2_PRY_SKILL, ActionExecutor.R_SELECTED)
	assert_gt(closed, 0,
		("A-1：撬甲锥那一槽必须**关过**（实测 `no_legal_target` %d 条）—— 一条都没有 = "
			+ "玩家从开场就一直带着 '%s'，这一格看不出「先打残你、再对残了的你下重手」这两拍")
			% [closed, X2_LINK_STATUS])
	assert_gt(opened, 0,
		("A-2：**同一批 seed 里那一槽也必须开过**（实测 `selected` %d 条）—— 一次都没开 = "
			+ "这条承接链在真实节奏下够不着（擒拿手 80%% 的施加率 / cripple 3 回合 / 撬甲锥 cd 1 三个数"
			+ "对不上），玩家永远只会挨到擒拿与朴刀，那一锥是写给报告看的") % [opened])
	assert_eq(opened_wrong_link, 0,
		("B：把 `consume_status` 换成这一格里没人带的 '%s'（其余一字不改）后，那一槽必须**再也开不了** —— "
			+ "实测仍开了 %d 次，说明 A-2 数到的放行不是那个筛子决定的，本门的自变量不干净")
			% [X2_ABSENT_STATUS, opened_wrong_link])

	# ---- C：穿甲真的在减防（把 pen 归零 → 玩家挨的第一锥严格更轻）----
	var usable: int = 0
	var sum_pen: int = 0
	var sum_bare: int = 0
	for s in X2_SEEDS:
		var seed: int = int(s)
		var a := _x2_first_pry(_x2_resolve(seed, real_libs))
		var b := _x2_first_pry(_x2_resolve(seed, no_pen_libs))
		if a < 0 or b < 0:
			continue   # 这一场玩家一锥都没挨到（不构成样本，下面有反空转门数着）
		usable += 1
		sum_pen += a
		sum_bare += b
		assert_gt(a, b,
			("C · seed %d：带着穿甲（`armor_pen_flat = %d`）时，玩家挨的第一记撬甲锥必须**严格更重** —— "
				+ "实测 带穿甲 %d / 归零 %d。**不更重 = 这条链的第二拍是白造的**："
				+ "玩家被打残之后挨的那一锥和一记普通重击没有任何区别，"
				+ "而「护甲在这一格不管用」正是它想让玩家感觉到的唯一一件事")
				% [seed, (pry as SkillDef).armor_pen_flat, a, b])
	assert_gt(usable, 15,
		("反空转：20 颗 seed 里应有 15 颗以上玩家真挨到过撬甲锥（实测 %d）—— 太少说明 C 那一段几乎没跑")
			% [usable])
	gut.p(("[X2] 承接链门：撬甲锥那一槽 关 %d / 开 %d（换错筛子后 开 %d）"
		+ " · 穿甲 %d/%d 颗 seed 可用 · 首锥 amount 合计 带穿甲 %d vs 归零 %d（差 %+d）") % [
		closed, opened, opened_wrong_link, usable, X2_SEEDS.size(),
		sum_pen, sum_bare, sum_pen - sum_bare])


# ---------- Y-2：穿甲的边际价值在披甲的人身上（`status.armor_pen_flat` + `mindlaw.on_turn_start` + `remove_status`） ----------
#
# **它守的是什么**（一句话）：`npc.qinghe.six_doors_catcher`（六扇门捕快，挂在两份世界追捕遭遇上）
# 换上「寻缝诀 → 甲隙 → 卸甲手」之后，全仓第一次出现**三个引擎实装、内容零份**的字段的活样本：
#   · `mindlaw.on_turn_start`（`battle_sim.gd:190` 每回合对每个活着的单位都在发这个事件）
#     —— 6 门心法只订阅了 4 个触发器，这一个**一门都没有**；
#   · `status.armor_pen_flat`（`battle_sim.gd:684` `_eff_attacker_field` 的 status 侧求和）
#     —— 24 份 StatusDef **一份都没写过这个键**，双载体里只有 skill 那一半活着（X-2 的撬甲锥）；
#   · `effect.remove_status`（`battle_sim.gd:852-860`）—— 全仓零技能带该 effect，
#     `EV_STATUS_REMOVED` 这个事件**从未被任何真实内容发出过**。
#
# **玩家侧后果**（红字要能读出来的那件事）：这三样合起来是**护甲的对手**。
#   甲隙每回合累一层（`stack_scaling: linear` × `armor_pen_flat`），拖得越久你的甲越不算数；
#   卸甲手则直接把重甲授予的 `status.qinghe.jingang_bufang` 摘掉。
#   **对裸身玩家它几乎白给**（`mitig = max(eff_def − pen, 0)`，def 12 两层就穿光了，第三层值 0）；
#   **对披甲玩家它每一层都算数**。没有它，穿一身重甲在这一格是纯赚。
#
# **四条牙**（前三条对应三个零件，第四条是「全红要查覆盖面」那条纪律的产物）：
#   · A（`on_turn_start` 真的在每回合发，而且累到了封顶）：真实 resolve 里 `status.qinghe.jiaxi`
#     的 `status_applied` 必须出现，且**至少一场达到 max_stacks** —— 只出现 1 层 = 那不是「累积」，
#     是一个换皮的常数。
#   · B（穿甲的边际价值确实偏在披甲那一侧 = 本棒那条曲线的门版本）：同一批 seed，
#     把 `armor_pen_flat` 归零，**披甲 fixture 的失血降幅必须严格大于裸身 fixture 的降幅**。
#     两者相等 = 这份内容不是「护甲的对手」，只是一记加伤。
#   · C（`remove_status` 真的解掉了那个状态，且玩家侧看得见）：披甲 fixture 里必须发出
#     `status_removed(status.qinghe.jingang_bufang)`；拿掉那一槽 → 玩家失血必须严格更少。
#   · D（**两侧的钉**）：拿掉卸甲手那一槽，**裸身 fixture 的终态 hash 必须逐位相同**
#     （条件门 `target_has_status` 让它对没穿甲的人零行为——这一半绿是判据，不是运气），
#     **而披甲 fixture 的必须不同**。只断言前一半 = 一条恒绿的门。
#
# **它不做的事**：不断言任何胜率/失血的分布结论（那是 `reports/y2_*.md` 的 `--sim` 读数）；
# 不复述伤害算式；不断言任何倍数或阈值。

const Y2_KIT_ID := "npc.qinghe.six_doors_catcher"
const Y2_MINDLAW := "mindlaw.xunfeng_jue"
const Y2_RAMP_STATUS := "status.qinghe.jiaxi"
const Y2_STRIP_SKILL := "skill.grapple.xiejia_shou"
## 重甲授予的那条状态（`item.armor.xuanwu_zhongjia.grant_status_ids`，loot_lab 内容，本门只读 ID 串）。
const Y2_ARMOR_STATUS := "status.qinghe.jingang_bufang"
const Y2_BARE_ENC := "armor_probe_bare.json"
const Y2_PLATED_ENC := "armor_probe_plated.json"
## 同 W-2/V-2b/X-2 三道门的取法：两个不重叠 seed 段各 10 颗（逐场断言、非分布陈述）。
const Y2_SEEDS: Array = [
	1, 2, 3, 5, 8, 13, 21, 34, 55, 89,
	1001, 1002, 1003, 1005, 1008, 1013, 1021, 1034, 1055, 1089,
]


## 真实内容库的一个变体（走 `to_dict → 改一个键 → from_dict`，不手搓对象，故其余字段逐字来自内容文件）。
## `pen < 0` = 不动穿甲；`keep_strip == false` = 把卸甲手那一槽从捕快 kit 里摘掉。
func _y2_libs(pen: int, keep_strip: bool) -> Dictionary:
	var libs: Dictionary = BattleAssembler.load_libs()
	if pen >= 0:
		var statuses: Dictionary = (libs["statuses"] as Dictionary).duplicate()
		var sbase: Variant = statuses.get(Y2_RAMP_STATUS, null)
		if sbase is StatusDef:
			var sraw: Dictionary = (sbase as StatusDef).to_dict()
			sraw["armor_pen_flat"] = pen
			statuses[Y2_RAMP_STATUS] = StatusDef.from_dict(sraw)
		libs["statuses"] = statuses
	if not keep_strip:
		var loadouts: Dictionary = (libs["loadouts"] as Dictionary).duplicate()
		var lbase: Variant = loadouts.get(Y2_KIT_ID, null)
		if lbase is LoadoutDef:
			var lraw: Dictionary = (lbase as LoadoutDef).to_dict()
			var kept: Array = []
			for s in (lraw["slots"] as Array):
				if String((s as Dictionary).get("skill_id", "")) != Y2_STRIP_SKILL:
					kept.append(s)
			lraw["slots"] = kept
			loadouts[Y2_KIT_ID] = LoadoutDef.from_dict(lraw)
		libs["loadouts"] = loadouts
	return libs


func _y2_resolve(enc_file: String, seed: int, libs: Dictionary) -> Dictionary:
	return BattleSim.resolve_with(
		EncounterSetup.from_json_string(FileAccess.get_file_as_string(SEED_DIR + enc_file)),
		seed, [], libs, BattleAssembler.load_arena(V2B_ARENA_ID))


## 该场玩家的失血（`120 − max(hp, 0)` 口径与留档一致；这里从报告的终态读，不假定上限）。
func _y2_player_loss(report: Dictionary) -> int:
	var units: Dictionary = (report.get("final_state", {}) as Dictionary).get("units", {})
	var p: Dictionary = units.get(W2_PLAYER_UID, {})
	var hp_max: int = int(p.get("hp_max", 0))
	return hp_max - maxi(int(p.get("hp", 0)), 0)


## 一批 seed 的失血合计 + 终态 hash 序列（hash 用于 D 的逐位比对）。
func _y2_batch(enc_file: String, libs: Dictionary) -> Dictionary:
	var loss: int = 0
	var hashes: Array = []
	var applied: int = 0
	var top_stacks: int = 0
	var removed: int = 0
	for s in Y2_SEEDS:
		var rep := _y2_resolve(enc_file, int(s), libs)
		loss += _y2_player_loss(rep)
		hashes.append(String(rep.get("final_state_hash", "")))
		for e in (rep.get("events", []) as Array):
			var ev: Dictionary = e
			var t: String = String(ev.get("type", ""))
			if t == BattleSim.EV_STATUS_APPLIED and String(ev.get("status", "")) == Y2_RAMP_STATUS:
				applied += 1
				top_stacks = maxi(top_stacks, int(ev.get("stacks", 0)))
			elif t == BattleSim.EV_STATUS_REMOVED and String(ev.get("status", "")) == Y2_ARMOR_STATUS:
				removed += 1
	return {"loss": loss, "hashes": hashes, "applied": applied, "top_stacks": top_stacks, "removed": removed}


func test_y2_armor_pen_is_priced_on_the_armoured_player() -> void:
	var libs := BattleAssembler.load_libs()

	# ---- 前提①：捕快 kit 真的装上了那门心法，而它订阅的是全仓此前零订阅的那个触发器 ----
	var kit: Variant = (libs["loadouts"] as Dictionary).get(Y2_KIT_ID, null)
	assert_true(kit is LoadoutDef, "前提①：loadout 库里应有 '%s'" % [Y2_KIT_ID])
	if not (kit is LoadoutDef):
		return
	assert_eq((kit as LoadoutDef).passive_id, Y2_MINDLAW,
		("前提①：'%s' 的 `passive_id` 必须是 '%s' —— 摘掉它，`battle_sim.gd:190` 每回合发的那个"
			+ "`on_turn_start` 事件就**又回到零订阅**（6 门心法只订过 4 个触发器），"
			+ "而玩家侧的后果是「拖得越久甲越不算数」这条时钟整段消失。实测 '%s'")
			% [Y2_KIT_ID, Y2_MINDLAW, (kit as LoadoutDef).passive_id])
	var ml: Variant = (libs["mindlaws"] as Dictionary).get(Y2_MINDLAW, null)
	assert_true(ml is MindlawDef, "前提①：心法库里应有 '%s'" % [Y2_MINDLAW])
	if not (ml is MindlawDef):
		return
	assert_eq((ml as MindlawDef).trigger, "on_turn_start",
		("前提①：'%s' 的触发器必须是 `on_turn_start` —— 换成 `on_battle_start` 它就退化成一个"
			+ "开局常数，「一层层拆开」那句话当场变假。实测 '%s'") % [Y2_MINDLAW, (ml as MindlawDef).trigger])
	var ramp_ids: Array = []
	for e in (ml as MindlawDef).effects:
		if String((e as Dictionary).get("type", "")) == "apply_status":
			ramp_ids.append(String((e as Dictionary).get("status", "")))
	assert_eq(ramp_ids, [Y2_RAMP_STATUS],
		"前提①：'%s' 应恰好施加 '%s' 一条状态（实测 %s）" % [Y2_MINDLAW, Y2_RAMP_STATUS, ramp_ids])

	# ---- 前提②：甲隙是一条**会累积的**穿甲，不是一个常数 ----
	var ramp: Variant = (libs["statuses"] as Dictionary).get(Y2_RAMP_STATUS, null)
	assert_true(ramp is StatusDef, "前提②：状态库里应有 '%s'" % [Y2_RAMP_STATUS])
	if not (ramp is StatusDef):
		return
	assert_gt((ramp as StatusDef).armor_pen_flat, 0,
		("前提②：'%s' 的 `armor_pen_flat` 必须 > 0 —— 它是**双载体里 status 那一半的第一份内容**"
			+ "（24 份 StatusDef 此前一份都没写过这个键），归零 = `_eff_attacker_field` 的 status 侧求和"
			+ "又回到恒 0，玩家侧的后果是护甲重新百分之百算数。实测 %d")
			% [Y2_RAMP_STATUS, (ramp as StatusDef).armor_pen_flat])
	assert_eq((ramp as StatusDef).stack_scaling, "linear",
		("前提②：'%s' 必须 `linear` 叠层 —— `none` 会让 `_eff_attacker_field` 忽略层数，"
			+ "三层与一层等价，「每回合再撬开一道缝」变成一句空话。实测 '%s'")
			% [Y2_RAMP_STATUS, (ramp as StatusDef).stack_scaling])
	assert_gt((ramp as StatusDef).max_stacks, 1,
		"前提②：'%s' 的 `max_stacks` 必须 > 1，否则它累不起来（实测 %d）"
			% [Y2_RAMP_STATUS, (ramp as StatusDef).max_stacks])

	# ---- 前提③：卸甲手带着那条 `remove_status`，且它被条件门锁在「对方真穿着甲」上 ----
	var strip: Variant = (libs["skills"] as Dictionary).get(Y2_STRIP_SKILL, null)
	assert_true(strip is SkillDef, "前提③：技能库里应有 '%s'" % [Y2_STRIP_SKILL])
	if not (strip is SkillDef):
		return
	var removes: Array = []
	for e in (strip as SkillDef).effects:
		if String((e as Dictionary).get("type", "")) == "remove_status":
			removes.append(String((e as Dictionary).get("status", "")))
	assert_eq(removes, [Y2_ARMOR_STATUS],
		("前提③：'%s' 应恰好带一条 `remove_status` 指向 '%s' —— 这是全仓**第一份**带该 effect 的内容，"
			+ "拿掉它 `EV_STATUS_REMOVED` 就退回「从未被任何真实内容发出过」。实测 %s")
			% [Y2_STRIP_SKILL, Y2_ARMOR_STATUS, removes])
	var gated: bool = false
	for slot in (kit as LoadoutDef).slots:
		if String((slot as Dictionary).get("skill_id", "")) != Y2_STRIP_SKILL:
			continue
		for c in ((slot as Dictionary).get("conditions", []) as Array):
			if String((c as Dictionary).get("kind", "")) == "target_has_status" \
				and String((c as Dictionary).get("status", "")) == Y2_ARMOR_STATUS:
				gated = true
	assert_true(gated,
		("前提③：卸甲手那一槽必须挂 `target_has_status(%s)` 条件 —— 没有它，捕快会对**没穿甲的**玩家"
			+ "也甩一记 power 60 的招（比它自己的朴刀砍还轻），于是这份内容对裸身玩家从"
			+ "「零行为」变成「白送减伤」。下面 D 那一半的逐位相同也会当场失效") % [Y2_ARMOR_STATUS])

	# ---- A：那门心法真的每回合在发，而且累到了封顶 ----
	var real := _y2_libs(-1, true)
	var plated := _y2_batch(Y2_PLATED_ENC, real)
	assert_gt(int(plated["applied"]), 0,
		("A：%d 颗 seed 跑下来一次 '%s' 的 `status_applied` 都没有 —— `on_turn_start` 那条链根本没走到，"
			+ "本门在空转") % [Y2_SEEDS.size(), Y2_RAMP_STATUS])
	assert_eq(int(plated["top_stacks"]), (ramp as StatusDef).max_stacks,
		("A：%d 颗 seed 里 '%s' 的最高层数只到 %d，没有一场累到封顶 %d —— **那就不是一条时钟**，"
			+ "玩家永远看不到「拖久了甲被拆光」这件事。要么战斗太短、要么 `charges_per_battle` 卡住了")
			% [Y2_SEEDS.size(), Y2_RAMP_STATUS, int(plated["top_stacks"]), (ramp as StatusDef).max_stacks])

	# ---- B：穿甲的边际价值偏在披甲那一侧（本棒那条曲线的门版本）----
	var no_pen := _y2_libs(0, true)
	var bare := _y2_batch(Y2_BARE_ENC, real)
	var bare_no_pen := _y2_batch(Y2_BARE_ENC, no_pen)
	var plated_no_pen := _y2_batch(Y2_PLATED_ENC, no_pen)
	var bare_gain: int = int(bare["loss"]) - int(bare_no_pen["loss"])
	var plated_gain: int = int(plated["loss"]) - int(plated_no_pen["loss"])
	assert_gt(bare_gain, 0,
		"B（反空转）：穿甲对裸身玩家也应当有正效力（实测 %d）—— 否则下面那条比较没有意义" % [bare_gain])
	assert_gt(plated_gain, bare_gain,
		("B：**穿甲对披甲玩家的效力必须严格大于对裸身玩家的效力。** 实测 披甲 +%d / 裸身 +%d"
			+ "（%d 颗 seed 失血合计，自变量只有 `%s.armor_pen_flat` 一个）。\n"
			+ "两者相等 = 这份内容不是「护甲的对手」，只是一记无差别加伤 —— 而**无差别加伤会把"
			+ "「要不要穿甲」这个选择继续留在「穿就对了」那一侧**，正是 STATUS 记着的玄武重甲支配问题。\n"
			+ "机制来源：`mitig = max(eff_def − pen, 0)`（`damage_pipeline.gd:156`）对 def 12 的裸身玩家"
			+ "两层就封顶，第三层值 0；对 def 26 的披甲玩家每一层都还在减")
			% [plated_gain, bare_gain, Y2_SEEDS.size(), Y2_RAMP_STATUS])

	# ---- C：卸甲手真的解掉了那条状态，且玩家侧读得出后果 ----
	assert_gt(int(plated["removed"]), 0,
		("C：%d 颗 seed 跑下来一次 `status_removed('%s')` 都没有 —— 那条 `remove_status` 没有走到过，"
			+ "`battle_sim.gd:852` 那个分支仍然是零活样本") % [Y2_SEEDS.size(), Y2_ARMOR_STATUS])
	var plated_no_strip := _y2_batch(Y2_PLATED_ENC, _y2_libs(-1, false))
	assert_gt(int(plated["loss"]), int(plated_no_strip["loss"]),
		("C：拿掉卸甲手那一槽之后，披甲玩家的失血必须严格变少 —— 实测 带卸甲 %d / 拿掉 %d。\n"
			+ "不变 = 那一招只是换皮的普攻，`remove_status` 写了等于没写：玩家的重甲被「卸掉」这件事"
			+ "在血条上一点痕迹都没有")
			% [int(plated["loss"]), int(plated_no_strip["loss"])])

	# ---- D：两侧的钉（裸身逐位相同 · 披甲必须不同）----
	var bare_no_strip := _y2_batch(Y2_BARE_ENC, _y2_libs(-1, false))
	assert_eq(bare_no_strip["hashes"], bare["hashes"],
		("D-1：对**没穿甲**的玩家，带不带卸甲手那一槽，%d 颗 seed 的终态 hash 必须逐位相同 —— "
			+ "这一半绿是**判据**不是运气：`target_has_status(%s)` 恒假 → 该槽 skip → 零 RNG 消耗、"
			+ "零 state 写入。它一旦不同，说明那一槽在对裸身玩家做事，而那不是本内容要的")
			% [Y2_SEEDS.size(), Y2_ARMOR_STATUS])
	assert_ne(plated_no_strip["hashes"], plated["hashes"],
		("D-2：对**穿着甲**的玩家，同一个开关必须让终态 hash 不同 —— 只断言 D-1 就是一条恒绿的门"
			+ "（「三比三只证明我钉住了本来就想到的东西」）。两侧都逐位相同 = 卸甲手在任何人身上都不做事"))
	gut.p(("[Y2] 穿甲门：甲隙施加 %d 次·最高 %d 层 · 卸甲 %d 次 · %d 颗 seed 失血合计"
		+ "（裸身 带穿甲 %d / 归零 %d，差 %+d）·（披甲 带穿甲 %d / 归零 %d，差 %+d；拿掉卸甲手 %d）") % [
		int(plated["applied"]), int(plated["top_stacks"]), int(plated["removed"]), Y2_SEEDS.size(),
		int(bare["loss"]), int(bare_no_pen["loss"]), bare_gain,
		int(plated["loss"]), int(plated_no_pen["loss"]), plated_gain, int(plated_no_strip["loss"])])


# ---------- AB-1：boss 那一格，不吃罩门那条乘区的招一次都不许出手 ----------
#
# **🔺 绑定的那一次事故（EXEC_PLAN「新增一道门之前先绑定一个真实发生过、且影响过玩家体验的缺陷类别」）**：
#
# | 项 | 值 |
# |---|---|
# | **commit** | **`7130f8d`**（HH-1：`data/loadouts/chen_yu_oneshot.json` 从 `[奔雷刀]` 改成 `[寒潭掌, 奔雷刀]`） |
# | **现象** | **槽序改动让 boss 侧多付一回合** —— `benlei_dao` 是全仓唯一吃得到 boss `jingang_bufang.resists.thunder = −10000`（×2）的玩家招；`hantan_zhang`（neutral · cd 2）插在它**上面**，于是每两回合抢走一回合。boss 战中位回合 **4–5 → 5–6** |
# | **玩家看到的** | **入场血 65（玩家真正会站的那一档，MM-1 实测中位）时，克制 build 打 boss 掉 26–30 个百分点**（VV-1 实测 −30.00 [−35.98,−23.64] / −26.00 [−32.18,−19.49]，n=400×两个不重叠窗口，配对 Newcombe m10） |
# | **它当时怎么过的** | **九道门全绿。** HH-1 交付时判 ✅ ——它量过的唯一一档是**满血 120**，而那正是全曲线上唯一一档接近 0 的血线（−1.75/−2.25，其中一个还跨 0） |
# | **花了多久才查出来** | **四棒**：NN-1 撞到一个对不上的数 → MM-1 发现口径只覆盖满血 → VV-1 才把六档扫开（**十二个窗口里十一个 CI 严格 < 0，唯一跨 0 的正是 HH-1 量过的那一档**）→ AB-1 修 |
#
# **⇒ 这不是「可能会发生」，是「已经发生过一次、花了四棒才查出来、而九道门自始至终全绿」。本门是那次事故的复现器。**
#
# **它钉的是性质不是形状**（否则下一个人换个等价写法就误报）：**在 boss 那一格，克制 build 必须与
# 「把不吃罩门那条乘区的槽全部删掉」的那一版逐位打同一场仗。** 它不认「几槽」、不认槽序、
# 不认 `target_has_status`——今天用条件门实现，明天若条件库长出取反 kind 换个写法，本门照绿。
#
# **三段结构（前提 → 牙 → 主断言）**：
#   · **前提①** 这一格的敌人身上确实有一条**负 resists**（罩门存在，且元素唯一）——从内容算出来，不硬编码 `thunder`；
#   · **前提②** 克制 build 里**既有**吃得到那条乘区的槽、**也有**吃不到的槽 —— 否则参考版按构造 ≡ 真实版，本门恒真；
#   · **牙（canary）** 「不吃那条乘区的槽全提到最前面、没有任何门拦着」的那一版（= 「那个门失效了会怎样」）必须在这批 seed 上与参考版
#     **至少 AB1_MIN_DISCORDANT 场不同** —— 这是 Y-1 那颗全绿的钉栽的坑（「真实内容今天能产生几个不同的值」）
#     的正面回答：**它证明这批 seed 分得出来**，而不是靠「没红所以对」；
#   · **主断言** 真实内容 vs 参考版，逐 seed `(result, turns, final_state_hash)` 全同。
#
# **⚠️ 本门的作用域（我选的那条路在什么变化下会漏）**：**它跑 `AB1_SEED_COUNT` 颗 seed，不跑 400 场。**
# 于是**它漏掉「只在 < 1/AB1_SEED_COUNT 的种子上改变行为」的改动**。
# 这条路是知情选的：另一条（跑 400 场）会让这一条门单独吃掉分钟级的 GUT 时间，而三颗变异钉实测
# **60/60 场全部不同**（见牙的 `gut.p`），余量 5 倍于阈值 —— **今天要抓的那类改动是「整场打法换掉」，不是「刀锋上的一场」。**
# 若哪天有人做出「只在极少数种子上让寒潭掌插一手」的改动，本门**会漏**，而牙的计数会先变小。

const AB1_ENC_NAME := "pareto_boss_elemental.json"     # 唯一一份「玩家占位就是克制 build」的 boss fixture（零改造 = 真实内容那一臂）
const AB1_ENC_PATH := SEED_DIR + AB1_ENC_NAME
const AB1_BUILD := "npc.qinghe.chen_yu.oneshot"
const AB1_SEED_COUNT := 60                             # 见上「作用域」段：这一位就是本门漏检面的分母
const AB1_MIN_DISCORDANT := 12                         # 牙的阈值（实测 60/60，留 5 倍余量）


func _ab1_raw() -> Dictionary:
	var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(AB1_ENC_PATH))
	return parsed as Dictionary if typeof(parsed) == TYPE_DICTIONARY else {}


## 这一格的**敌人**身上「负 resists」的元素集合（去重升序）。空 = 这一格没有罩门 → 本门无从定义。
## 从内容算出来（遭遇内嵌 statuses → StatusDef.resists），**不硬编码 `thunder`**。
func _ab1_weak_elements(libs: Dictionary) -> Array:
	var out: Array = []
	for u in (_ab1_raw().get("units", []) as Array):
		var unit: Dictionary = u
		if String(unit.get("side", "")) == "player":
			continue
		var ch: Dictionary = unit.get("character", {})
		for s in (ch.get("statuses", []) as Array):
			var sd: Variant = (libs["statuses"] as Dictionary).get(String((s as Dictionary).get("status_id", "")), null)
			if not (sd is StatusDef):
				continue
			var res: Dictionary = (sd as StatusDef).resists
			for el in res:
				if int(res[el]) < 0 and not out.has(String(el)):
					out.append(String(el))
	out.sort()
	return out


func _ab1_element_of(libs: Dictionary, skill_id: String) -> String:
	var sk: Variant = (libs["skills"] as Dictionary).get(skill_id, null)
	return String((sk as SkillDef).element) if sk is SkillDef else ""


## 真实内容库的两个变体，**两个都从真实 loadout 的槽内容派生**（`LoadoutDef.to_dict → 改 slots → from_dict`，
## 不手搓 LoadoutDef，故其余字段逐字来自内容文件）；**`character_id` 一个字不动、注入回 libs 的同一个键**
## ⇒ 本门**不铸造任何新 ID**（CLAUDE.md #4）。两个变体都把条件门清空 —— 它们要表达的是「没有门的世界」。
##
##   · `ungated == false`（**参考臂**）：只留 `element == weak` 的槽 = **「不吃那条乘区的招根本不在这套 build 里」**。
##   · `ungated == true`（**牙臂**）：不吃那条乘区的槽**全部提到最前面**、后面接吃得到的槽
##     = **「没有任何东西拦着它们」**。
##
## ⚠️ **牙臂刻意不写成「把条件门剥掉」** —— 第一版就是那么写的，而它**当场被自己的牙抓了出来**：
## 今天带条件的那一槽正是**吃得到**那条乘区的那一槽，剥掉它的条件 = 它每回合都放行 = **恰好等于参考臂**，
## 牙于是恒 0。现在这个写法**只看槽的内容不看条件挂在哪** ⇒ 将来条件库若长出取反 kind、
## 换成「寒潭掌那一槽挂 `NOT target_has_status`」的等价写法，牙照样成立。
func _ab1_variant_libs(weak: String, ungated: bool) -> Dictionary:
	var libs: Dictionary = BattleAssembler.load_libs()
	var loadouts: Dictionary = (libs["loadouts"] as Dictionary).duplicate()
	var base: Variant = loadouts.get(AB1_BUILD, null)
	if base is LoadoutDef:
		var raw: Dictionary = (base as LoadoutDef).to_dict()
		var weak_slots: Array = []
		var other_slots: Array = []
		for slot in (raw["slots"] as Array):
			var s: Dictionary = (slot as Dictionary).duplicate(true)
			s["conditions"] = []
			if _ab1_element_of(libs, String(s["skill_id"])) == weak:
				weak_slots.append(s)
			else:
				other_slots.append(s)
		raw["slots"] = (other_slots + weak_slots) if ungated else weak_slots
		loadouts[AB1_BUILD] = LoadoutDef.from_dict(raw)
	libs["loadouts"] = loadouts
	return libs


## 一臂 = AB1_SEED_COUNT 场，逐 seed 取 `(result, turns, final_state_hash)`。
func _ab1_vector(libs: Dictionary) -> Array:
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(AB1_ENC_PATH))
	var arena := BattleAssembler.load_arena(String(_ab1_raw().get("topology_id", "")))
	var out: Array = []
	for i in AB1_SEED_COUNT:
		var rep: Dictionary = BattleSim.resolve_with(setup, i + 1, [], libs, arena)
		out.append([String(rep["result"]), int(rep["turns"]), String(rep.get("final_state_hash", ""))])
	return out


## 真实那一臂里，玩家实际打出去的招中 element **不是** `weak` 的那些（去重升序）。
## 只用于红字归因 —— 让「门红了」当场说得出**是哪一招**抢了那一回合，而不是只说「不一样」。
func _ab1_offending_skills(libs: Dictionary, weak: String) -> Array:
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(AB1_ENC_PATH))
	var arena := BattleAssembler.load_arena(String(_ab1_raw().get("topology_id", "")))
	var out: Array = []
	for i in AB1_SEED_COUNT:
		var rep: Dictionary = BattleSim.resolve_with(setup, i + 1, [], libs, arena)
		for e in (rep.get("events", []) as Array):
			var ev: Dictionary = e
			if String(ev.get("type", "")) != BattleSim.EV_HIT or String(ev.get("actor", "")) != W2_PLAYER_UID:
				continue
			var sid: String = String(ev.get("skill", ""))
			if sid.is_empty() or _ab1_element_of(libs, sid) == weak or out.has(sid):
				continue
			out.append(sid)
	out.sort()
	return out


func test_ab1_at_the_boss_only_the_weak_point_skill_may_ever_act() -> void:
	var libs := BattleAssembler.load_libs()

	# ---- 前提①：这一格确实有罩门，且元素唯一（从内容算，不硬编码 thunder）----
	var weak_all := _ab1_weak_elements(libs)
	assert_eq(weak_all.size(), 1,
		("前提①：`%s` 的敌方单位身上必须恰好有**一个**带负 `resists` 的元素（实测 %s）——\n"
			+ "0 个 = 这一格没有罩门，本门要钉的那条性质（不吃罩门的招一次都不许出手）在这一格**无从定义**；\n"
			+ "≥2 个 = 「参考版该保留哪些槽」有歧义，本门的参考臂不再唯一。\n"
			+ "**责任方是这一格的敌人内容（`%s` 的 `character.statuses`），不是任何一套 build。**")
			% [AB1_ENC_NAME, weak_all, AB1_ENC_NAME])
	if weak_all.size() != 1:
		return          # 前提①已红并写清责任方；再往下走只会用一次越界访问把那句红字淹掉（红字指向责任方 ≠ 红得干净）
	var weak: String = String(weak_all[0])

	# ---- 前提②：这套 build 里既有吃得到那条乘区的槽、也有吃不到的 —— 否则本门恒真 ----
	var lo: Variant = (libs["loadouts"] as Dictionary).get(AB1_BUILD, null)
	assert_true(lo is LoadoutDef,
		"前提②：内容库里必须有 `%s` 这份 loadout（它是玩家能选的克制 build）" % AB1_BUILD)
	if not (lo is LoadoutDef):
		return          # 同上：前提②已红，别再往下用一个 null 把红字淹掉
	var n_weak: int = 0
	var n_other: int = 0
	for slot in (lo as LoadoutDef).slots:
		if _ab1_element_of(libs, String((slot as Dictionary)["skill_id"])) == weak:
			n_weak += 1
		else:
			n_other += 1
	assert_gt(n_weak, 0,
		("前提②a：`%s` 必须至少有一槽 `element == %s`（实测 %d 槽）—— 一槽都没有 = 它根本不是这一格的克制解，"
			+ "本门的参考臂会是一份空 loadout") % [AB1_BUILD, weak, n_weak])
	assert_gt(n_other, 0,
		("前提②b：`%s` 必须至少有一槽 `element != %s`（实测 %d 槽）—— 一槽都没有的话，"
			+ "参考版（删掉非 %s 槽）**按构造**就等于真实版，下面那条主断言变成一条恒真的门。\n"
			+ "**责任方：谁把那一槽非 %s 的招删掉了。** 删掉它本身可能是对的，"
			+ "但那时本门已经不再守任何东西，请连同本门一起重写而不是留着它当绿灯")
			% [AB1_BUILD, weak, n_other, weak, weak])

	# ---- 三臂 ----
	var real_v := _ab1_vector(libs)                             # A：真实内容，零改造
	var ref_v := _ab1_vector(_ab1_variant_libs(weak, false))    # B：参考 = 只留吃得到那条乘区的槽
	var ungated_v := _ab1_vector(_ab1_variant_libs(weak, true)) # C：牙 = 吃不到的槽全提到最前面（没有门拦着它们）

	# ---- 牙：这批 seed 分得出来吗（Y-1 那颗全绿的钉栽的坑）----
	var discordant: int = 0
	for i in AB1_SEED_COUNT:
		if ungated_v[i] != ref_v[i]:
			discordant += 1
	assert_gte(discordant, AB1_MIN_DISCORDANT,
		("牙：把 `%s` 里**不吃那条乘区的槽全提到最前面、且没有任何门拦着**的那一版（= 那个门失效时的行为），"
			+ "必须在这 %d 颗 seed 上与参考版"
			+ "**至少 %d 场**打出不同的仗 —— 实测 %d 场。\n"
			+ "低于阈值 = **这批 seed 已经分不出「门在守」与「门失效」**，那么下面那条主断言的绿是没有信息量的"
			+ "（Y-1 那颗全绿的钉栽的正是这个坑：「真实内容今天能产生几个不同的值」）。\n"
			+ "修法是**加 seed 或换 fixture**，不是调小这个阈值")
			% [AB1_BUILD, AB1_SEED_COUNT, AB1_MIN_DISCORDANT, discordant])

	# ---- 主断言：boss 那一格必须逐位等于「没有那些槽」的版本 ----
	var first_bad: int = -1
	for i in AB1_SEED_COUNT:
		if real_v[i] != ref_v[i]:
			first_bad = i
			break
	assert_eq(first_bad, -1,
		("**boss 那一格，不吃罩门（`resists.%s < 0`）那条乘区的招出手了。**\n"
			+ "真实内容 `%s` 打 `%s` 的 %d 颗 seed 里，第 %d 颗起与「只保留 `element == %s` 的槽」那一版分岔："
			+ "真实 %s / 参考 %s。\n"
			+ "**实际抢了回合的招**（本次实测，element != %s）：%s。\n"
			+ "**绑定的那次事故**：commit `7130f8d` 把 `hantan_zhang`（neutral · cd 2）插到 `benlei_dao` 上面，"
			+ "boss 战中位回合 4–5 → 5–6，**入场血 65 时克制 build 打 boss 掉 26–30 个百分点**，"
			+ "而当时**九道门全绿**、花了四棒才查出来。\n"
			+ "**它钉的是性质不是形状**：怎么实现随你（今天是槽 0 的 `target_has_status` 条件门），"
			+ "但 boss 那一格必须与「删掉非 %s 槽」的那一版逐位同一场仗")
			% [weak, AB1_BUILD, AB1_ENC_NAME, AB1_SEED_COUNT, first_bad + 1, weak,
				(real_v[first_bad] if first_bad >= 0 else []), (ref_v[first_bad] if first_bad >= 0 else []),
				weak, _ab1_offending_skills(libs, weak), weak])

	gut.p(("[AB1] boss 罩门元素 %s · 克制 build %d 槽（吃得到 %d / 吃不到 %d）· "
		+ "%d 颗 seed：真实 ≡ 参考 %d/%d · 牙（无门版）不同 %d/%d（阈值 %d）") % [
		weak, (lo as LoadoutDef).slots.size(), n_weak, n_other,
		AB1_SEED_COUNT, AB1_SEED_COUNT, AB1_SEED_COUNT, discordant, AB1_SEED_COUNT, AB1_MIN_DISCORDANT])


# ---------- 助手 ----------

func _to_array(psa: PackedStringArray) -> Array:
	var out: Array = []
	for s in psa:
		out.append(s)
	return out
