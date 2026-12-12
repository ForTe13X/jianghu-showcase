extends GutTest
## C9a ConditionRules 单测：出手条件库（T2 gambit-lite 条件门）。覆盖 normalize_condition 结构归一（fail-loud）
## + evaluate 运行时门语义（target_has_status = 已选目标集至少一个带状态）+ describe + 与 registry / loadout schema
## 的 drift 门。**词库分离**：条件库 ≠ 目标规则库 ≠ tag 词库（见 CONTRACT 红线）。

const REG_PATH := "res://labs/combat_lab/data/registries/condition_registry.json"
const LOADOUT_SCHEMA_PATH := "res://labs/combat_lab/data/schemas/loadout_def.schema.json"


func _map() -> TacticalMapSpec:
	# p(player)—e(enemy)：单接触边，hop1 melee 可及。
	return TacticalMapSpec.from_dict({
		"id": "topology.arena.cond",
		"zones": [
			{"id": "p", "owner": "player", "width": 3, "height": 3},
			{"id": "e", "owner": "enemy", "width": 3, "height": 3},
		],
		"contact_edges": [{"a": "p", "b": "e"}],
		"enemy_max_onfield": 6,
	})


func _view(units: Array, actor := "hero") -> BattleView:
	return BattleView.create({"actor_id": actor, "units": units}, _map())


func _std_view() -> BattleView:
	# e_poison 带 status.poison；e_clean 无状态。
	return _view([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},
		{"id": "e_poison", "side": "enemy", "zone": "e", "statuses": ["status.poison"]},
		{"id": "e_clean", "side": "enemy", "zone": "e"},
	])


# ---------- normalize_condition（结构权威，fail-loud）----------

func test_normalize_valid_target_has_status() -> void:
	var c: Variant = ConditionRules.normalize_condition({"kind": "target_has_status", "status": "status.poison"})
	assert_eq(c, {"kind": "target_has_status", "status": "status.poison"})


func test_normalize_canonical_key_order() -> void:
	# 键乱序输入 → 按 CONDITION_KEYS 序输出（golden 友好）。
	var c: Variant = ConditionRules.normalize_condition({"status": "status.chill", "kind": "target_has_status"})
	assert_eq((c as Dictionary).keys(), ["kind", "status"])


func test_normalize_non_dict_rejected() -> void:
	assert_null(ConditionRules.normalize_condition("target_has_status"))
	assert_push_error("条件必须是对象")


func test_normalize_unknown_key_rejected() -> void:
	assert_null(ConditionRules.normalize_condition({"kind": "target_has_status", "status": "status.poison", "extra": 1}))
	assert_push_error("未知键 'extra'")


func test_normalize_missing_kind_rejected() -> void:
	assert_null(ConditionRules.normalize_condition({"status": "status.poison"}))
	assert_push_error("'kind' 必填且 ∈")


func test_normalize_unknown_kind_rejected() -> void:
	assert_null(ConditionRules.normalize_condition({"kind": "self_hp_below"}))
	assert_push_error("'kind' 必填且 ∈")


func test_normalize_missing_status_param_rejected() -> void:
	assert_null(ConditionRules.normalize_condition({"kind": "target_has_status"}))
	assert_push_error("需要非空 status.* 'status' 参数")


func test_normalize_empty_status_param_rejected() -> void:
	assert_null(ConditionRules.normalize_condition({"kind": "target_has_status", "status": ""}))
	assert_push_error("需要非空 status.* 'status' 参数")


# ---------- evaluate（运行时门）----------

func test_eval_target_has_status_true_when_present() -> void:
	var v := _std_view()
	assert_true(ConditionRules.evaluate(v, {"kind": "target_has_status", "status": "status.poison"}, ["e_poison"]))


func test_eval_target_has_status_false_when_absent() -> void:
	var v := _std_view()
	assert_false(ConditionRules.evaluate(v, {"kind": "target_has_status", "status": "status.poison"}, ["e_clean"]))


func test_eval_aoe_any_target_has_status() -> void:
	# AoE：已选目标集中任一带状态即放行（any 语义）。
	var v := _std_view()
	assert_true(ConditionRules.evaluate(v, {"kind": "target_has_status", "status": "status.poison"}, ["e_clean", "e_poison"]))


func test_eval_empty_targets_false() -> void:
	var v := _std_view()
	assert_false(ConditionRules.evaluate(v, {"kind": "target_has_status", "status": "status.poison"}, []))


func test_eval_unknown_kind_false_and_fail_loud() -> void:
	var v := _std_view()
	assert_false(ConditionRules.evaluate(v, {"kind": "bogus_condition"}, ["e_poison"]))
	assert_push_error("未知条件 kind")


# ---------- 元数据 / 描述 ----------

func test_is_kind() -> void:
	assert_true(ConditionRules.is_kind("target_has_status"))
	assert_false(ConditionRules.is_kind("self_hp_below"))


func test_describe() -> void:
	assert_eq(ConditionRules.describe({"kind": "target_has_status", "status": "status.poison"}),
		"target_has_status(status.poison)")


# ---------- 词库分离：条件库 kind 与目标规则库 rule id 无交集 ----------

func test_condition_kinds_disjoint_from_target_rules() -> void:
	for k in ConditionRules.CONDITION_KINDS:
		assert_false(TargetRules.RULE_IDS.has(k),
			"条件库 kind '%s' 不得与目标规则库 id 重叠（三库分离红线）" % k)


# ---------- 与 registry / loadout schema 的 drift 门 ----------

func test_registry_drift() -> void:
	assert_true(FileAccess.file_exists(REG_PATH), "registry 应存在：%s" % REG_PATH)
	var raw: Variant = JSON.parse_string(FileAccess.get_file_as_string(REG_PATH))
	assert_eq(typeof(raw), TYPE_DICTIONARY, "registry 应为 JSON 对象")
	var ids: Array = []
	for r in (raw["rules"] as Array):
		ids.append((r as Dictionary)["id"])
	assert_eq(ids, _to_array(ConditionRules.CONDITION_KINDS), "registry rules[].id 必须与 CONDITION_KINDS 逐项一致（含顺序）")


func test_schema_condition_keys_drift() -> void:
	assert_true(FileAccess.file_exists(LOADOUT_SCHEMA_PATH), "loadout schema 应存在")
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(LOADOUT_SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")
	assert_eq(schema["condition"]["keys"], _to_array(ConditionRules.CONDITION_KEYS),
		"loadout schema condition.keys 必须与 ConditionRules.CONDITION_KEYS 逐项一致")
	assert_eq(schema["condition"]["kind_registry"], "condition", "condition.kind_registry 应指向 condition 词库")


func _to_array(psa: PackedStringArray) -> Array:
	var out: Array = []
	for s in psa:
		out.append(s)
	return out
