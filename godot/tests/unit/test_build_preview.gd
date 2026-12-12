extends GutTest
## R10-05 Build Preview DTO：只投影真实 LoadoutDef/SkillDef/MindlawDef 内容事实。

const PLAYER_BUILD_IDS: PackedStringArray = [
	"npc.qinghe.chen_yu",
	"npc.qinghe.chen_yu.control",
	"npc.qinghe.chen_yu.oneshot",
	"npc.qinghe.chen_yu.breakout_focus",
]

var _libs: Dictionary


func before_all() -> void:
	_libs = BattleAssembler.load_libs()


func test_general_build_projects_four_declared_slots_and_exact_qi() -> void:
	var preview: Dictionary = CbtBuildPreview.project("npc.qinghe.chen_yu", _libs)
	assert_not_null(preview)
	assert_eq(preview.keys(), _to_array(CbtBuildPreview.DTO_KEYS), "顶层 DTO 键序/形状稳定")
	assert_eq(_slot_ids(preview), [
		"skill.fist.hengsao_qianjun",
		"skill.palm.hantan_zhang",
		"skill.hidden_weapon.liuye_feidao",
		"skill.blade.pofeng_dao",
	])
	assert_eq(_qi_costs(preview), [15, 10, 0, 5], "qi 逐槽读取 SkillDef，不估算续航")
	assert_eq(preview["element"]["values"]["non_neutral"], [], "寒潭掌的 cold tag 不得冒充 SkillDef.element")
	assert_eq(_passive_id(preview), "mindlaw.tiebushan")


func test_control_build_leiyin_name_and_tag_do_not_masquerade_as_thunder_element() -> void:
	var preview: Dictionary = CbtBuildPreview.project("npc.qinghe.chen_yu.control", _libs)
	assert_not_null(preview)
	assert_eq(_slot_ids(preview), [
		"skill.fist.leiyin_quan",
		"skill.fist.hengsao_qianjun",
		"skill.palm.hantan_zhang",
		"skill.blade.pofeng_dao",
	])
	assert_eq(_element_at(preview, 0), "neutral", "雷音拳未声明 element；名字/tag 都不能把它投影成 thunder")
	assert_eq(preview["element"]["values"]["non_neutral"], [], "控制流四槽的实际 element 全为 neutral")
	var leiyin: Dictionary = _slot_fact(preview, 0)
	assert_eq(leiyin["values"]["target_rule"], "all_adjacent_enemies", "群体选取由运行时消费的 target_rule 举证")
	assert_eq(leiyin["values"]["effects"][0]["status"], "status.stun", "真实优势按已实现 effect 证据展示")


func test_oneshot_build_projects_actual_thunder_slots_and_condition_evidence() -> void:
	var preview: Dictionary = CbtBuildPreview.project("npc.qinghe.chen_yu.oneshot", _libs)
	assert_not_null(preview)
	assert_eq(_slot_ids(preview), [
		"skill.blade.benlei_dao",
		"skill.palm.hantan_zhang",
		"skill.blade.benlei_dao",
	])
	assert_eq(_qi_costs(preview), [6, 10, 6])
	assert_eq(preview["element"]["values"]["declared"], ["thunder", "neutral"])
	assert_eq(preview["element"]["values"]["non_neutral"], ["thunder"], "奔雷刀明确 SkillDef.element=thunder")
	assert_eq(_element_at(preview, 0), "thunder")
	assert_eq(_element_at(preview, 1), "neutral")
	assert_eq(_element_at(preview, 2), "thunder")
	assert_eq(_slot_fact(preview, 0)["values"]["conditions"], [
		{"kind": "target_has_status", "status": "status.qinghe.jingang_bufang"},
	], "boss 门必须作为槽条件原样举证，不翻译成硬编码胜率")


func test_breakout_build_projects_stance_focus_rules_and_passive_budget() -> void:
	var preview: Dictionary = CbtBuildPreview.project("npc.qinghe.chen_yu.breakout_focus", _libs)
	assert_not_null(preview)
	assert_eq(preview["strengths"][0], {
		"code": CbtBuildPreview.CODE_STANCE,
		"evidence_id": "npc.qinghe.chen_yu.breakout_focus",
		"values": {"stance": "breakout"},
	})
	assert_eq(_slot_ids(preview), [
		"skill.palm.hantan_zhang",
		"skill.blade.pofeng_dao",
		"skill.blade.pudao_kan",
	])
	assert_eq(_qi_costs(preview), [10, 5, 4])
	for i in range(3):
		assert_eq(_slot_fact(preview, i)["values"]["target_rule"], "priority_controller")
	assert_eq(_passive_id(preview), "mindlaw.huti_shengong")
	assert_eq(_passive_budget(preview), 2)


func test_every_curated_player_build_is_explicitly_covered_and_deterministic() -> void:
	assert_eq(PLAYER_BUILD_IDS.size(), 4, "本测试显式覆盖当前四套玩家策展 build")
	for build_id in PLAYER_BUILD_IDS:
		var first: Variant = CbtBuildPreview.project(build_id, _libs)
		var second: Variant = CbtBuildPreview.project(build_id, _libs)
		assert_not_null(first, build_id)
		assert_eq(second, first, "%s 两次投影应逐位相同" % build_id)


func test_projection_omits_dead_or_fake_fields_and_noop_damage_effects() -> void:
	var synthetic_passive := MindlawDef.from_dict({
		"id": "mindlaw.preview_runtime_facts_only",
		"trigger": "on_battle_start",
		"effects": [
			{"type": "damage"},
			{"type": "move_self"},
			{"type": "move_target"},
			{"type": "shield", "amount": 7},
		],
		"charges_per_battle": 1,
	})
	assert_not_null(synthetic_passive)
	var synthetic := LoadoutDef.from_dict({
		"character_id": "npc.qinghe.preview_runtime_facts_only",
		"lightness_id": "lightness.dead.preview",
		"passive_id": synthetic_passive.id,
		"slots": [{
			"skill_id": "skill.fist.leiyin_quan",
			"target_rule": "all_adjacent_enemies",
			"conditions": [],
		}],
	})
	assert_not_null(synthetic)
	var libs: Dictionary = _libs.duplicate()
	libs["loadouts"] = (_libs["loadouts"] as Dictionary).duplicate()
	libs["loadouts"][synthetic.character_id] = synthetic
	libs["mindlaws"] = (_libs["mindlaws"] as Dictionary).duplicate()
	libs["mindlaws"][synthetic_passive.id] = synthetic_passive
	var preview: Dictionary = CbtBuildPreview.project(synthetic.character_id, libs)
	assert_not_null(preview)
	var values: Dictionary = _slot_fact(preview, 0)["values"]
	assert_eq(values.keys(), [
		"slot_index",
		"damage_type",
		"element",
		"range",
		"power",
		"target_rule",
		"conditions",
		"effects",
	], "槽事实只暴露运行时实际消费的公共字段")
	assert_false(values.has("aoe"), "AoE 由 target_rule 决定，不暴露死字段")
	assert_false(values.has("school"), "school 只是 taxonomy，不冒充 mechanics")
	assert_false(values.has("action_type"), "control 在运行时别名为 attack，不暴露伪分支")
	assert_false(_slot_cost(preview, 0)["values"].has("charges_per_battle"), "主动 charges 路径未闭环，不对玩家承诺")
	for entry in preview["strengths"]:
		assert_ne((entry as Dictionary)["code"], "lightness_reference", "lightness_id 是死字段，不进入 DTO")
	assert_eq(values["effects"], [{
		"type": "apply_status",
		"status": "status.stun",
		"stacks": 1,
		"duration": 2,
		"chance": 9500,
	}], "type=damage 是无效占位；只保留已实现 effect")
	var passive_values: Dictionary = {}
	for entry in preview["strengths"]:
		if (entry as Dictionary)["code"] == CbtBuildPreview.CODE_PASSIVE:
			passive_values = (entry as Dictionary)["values"]
	assert_eq(passive_values["effects"], [{"type": "shield", "amount": 7}],
		"skill/passive 共用执行器里的 damage/move no-op 都不得进入 DTO")
	assert_eq(_element_at(preview, 0), "neutral", "字段清理不得让雷音名称冒充 thunder")


func test_bad_and_unknown_loadout_ids_fail_loud() -> void:
	assert_null(CbtBuildPreview.project(7, _libs))
	assert_push_error("loadout_id 必须是非空字符串")
	assert_null(CbtBuildPreview.project("", _libs))
	assert_push_error("loadout_id 必须是非空字符串")
	assert_null(CbtBuildPreview.project("npc.qinghe.no_such_build", _libs))
	assert_push_error("未知 loadout_id")


func test_missing_skill_reference_fails_loud_instead_of_returning_partial_preview() -> void:
	var bad := LoadoutDef.from_dict({
		"character_id": "npc.qinghe.preview_missing_skill",
		"slots": [{"skill_id": "skill.missing.for_preview"}],
	})
	assert_not_null(bad)
	var libs: Dictionary = _libs.duplicate()
	libs["loadouts"] = (_libs["loadouts"] as Dictionary).duplicate()
	libs["loadouts"][bad.character_id] = bad
	assert_null(CbtBuildPreview.project(bad.character_id, libs))
	assert_push_error("引用缺失 skill")


func test_missing_passive_reference_fails_loud() -> void:
	var bad := LoadoutDef.from_dict({
		"character_id": "npc.qinghe.preview_missing_passive",
		"passive_id": "mindlaw.missing.preview",
	})
	assert_not_null(bad)
	var libs: Dictionary = _libs.duplicate()
	libs["loadouts"] = (_libs["loadouts"] as Dictionary).duplicate()
	libs["loadouts"][bad.character_id] = bad
	assert_null(CbtBuildPreview.project(bad.character_id, libs))
	assert_push_error("引用缺失 mindlaw")


func test_projection_returns_defensive_nested_copies() -> void:
	var preview: Dictionary = CbtBuildPreview.project("npc.qinghe.chen_yu.oneshot", _libs)
	var source: SkillDef = _libs["skills"]["skill.palm.hantan_zhang"]
	var source_before: Dictionary = source.to_dict()
	_slot_fact(preview, 0)["values"]["conditions"][0]["status"] = "status.mutated"
	_slot_fact(preview, 1)["values"]["effects"][0]["status"] = "status.mutated"
	preview["element"]["evidence"][0]["values"]["element"] = "poison"
	preview["qi"]["evidence"][0]["values"]["qi_cost"] = 999
	assert_eq(source.to_dict(), source_before, "消费方改 DTO 不得污染 SkillDef")
	var fresh: Dictionary = CbtBuildPreview.project("npc.qinghe.chen_yu.oneshot", _libs)
	assert_eq(_slot_fact(fresh, 0)["values"]["conditions"][0]["status"], "status.qinghe.jingang_bufang")
	assert_eq(_slot_fact(fresh, 1)["values"]["effects"][0]["status"], "status.chill")
	assert_eq(_element_at(fresh, 0), "thunder")
	assert_eq(_qi_costs(fresh), [6, 10, 6])


func test_projection_is_refcounted_and_has_no_node_surface() -> void:
	var instance: Object = CbtBuildPreview.new()
	assert_true(instance is RefCounted)
	assert_false(instance is Node)


func _slot_facts(preview: Dictionary) -> Array:
	var out: Array = []
	for entry in preview["strengths"]:
		if (entry as Dictionary)["code"] == CbtBuildPreview.CODE_SLOT:
			out.append(entry)
	return out


func _slot_fact(preview: Dictionary, slot_index: int) -> Dictionary:
	return _slot_facts(preview)[slot_index]


func _slot_ids(preview: Dictionary) -> Array:
	var out: Array = []
	for entry in _slot_facts(preview):
		out.append((entry as Dictionary)["evidence_id"])
	return out


func _qi_costs(preview: Dictionary) -> Array:
	var out: Array = []
	for entry in preview["qi"]["evidence"]:
		out.append((entry as Dictionary)["values"]["qi_cost"])
	return out


func _slot_cost(preview: Dictionary, slot_index: int) -> Dictionary:
	var current := 0
	for entry in preview["costs"]:
		if (entry as Dictionary)["code"] != CbtBuildPreview.CODE_SLOT_COST:
			continue
		if current == slot_index:
			return entry
		current += 1
	return {}


func _element_at(preview: Dictionary, slot_index: int) -> String:
	return preview["element"]["evidence"][slot_index]["values"]["element"]


func _passive_id(preview: Dictionary) -> String:
	for entry in preview["strengths"]:
		if (entry as Dictionary)["code"] == CbtBuildPreview.CODE_PASSIVE:
			return (entry as Dictionary)["evidence_id"]
	return ""


func _passive_budget(preview: Dictionary) -> int:
	for entry in preview["costs"]:
		if (entry as Dictionary)["code"] == CbtBuildPreview.CODE_PASSIVE_BUDGET:
			return int((entry as Dictionary)["values"]["charges_per_battle"])
	return -1


func _to_array(values: PackedStringArray) -> Array:
	var out: Array = []
	for value in values:
		out.append(value)
	return out
