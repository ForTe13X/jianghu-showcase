extends GutTest
## C3 TargetRules 单测。覆盖 12 目标规则各自的选择语义 + reach（range→zone-hop）门控 + 确定性 tie-break
## （血量/威胁主键 → zone-hop → cell Chebyshev → id）+ 未知规则 fail-loud + 与 registry 的 drift 门。

const REG_PATH := "res://labs/combat_lab/data/registries/target_rule_registry.json"


# ---------- 测试地图 ----------

func _reach_map() -> TacticalMapSpec:
	# p(player)—e(enemy)—efar(enemy)：p-e=1 跳，p-efar=2 跳。
	return TacticalMapSpec.from_dict({
		"id": "topology.arena.reach",
		"zones": [
			{"id": "p", "owner": "player", "width": 5, "height": 5},
			{"id": "e", "owner": "enemy", "width": 5, "height": 5},
			{"id": "efar", "owner": "enemy", "width": 3, "height": 3},
		],
		"contact_edges": [{"a": "p", "b": "e"}, {"a": "e", "b": "efar"}],
		"enemy_max_onfield": 6,
	})


func _blocker_map() -> TacticalMapSpec:
	# p(player)—block(enemy)—exit(neutral)，exit_zone=exit。
	return TacticalMapSpec.from_dict({
		"id": "topology.arena.blk",
		"zones": [
			{"id": "p", "owner": "player", "width": 3, "height": 3},
			{"id": "block", "owner": "enemy", "width": 3, "height": 3},
			{"id": "exit", "owner": "neutral", "width": 1, "height": 1},
		],
		"contact_edges": [{"a": "p", "b": "block"}, {"a": "block", "b": "exit"}],
		"exit_zone": "exit", "enemy_max_onfield": 3,
	})


func _v(units: Array, map: TacticalMapSpec, actor := "hero") -> BattleView:
	return BattleView.create({"actor_id": actor, "units": units}, map)


func _skill(r: int, consume: Variant = null) -> SkillDef:
	var d := {"id": "skill.test.probe", "school": "external", "action_type": "attack", "range": r}
	if consume != null:
		d["consume_status"] = consume
	return SkillDef.from_dict(d)


# ---------- nearest_enemy + reach + tie-break ----------

func test_nearest_prefers_same_zone() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p", "cell": [0, 0]},
		{"id": "near", "side": "enemy", "zone": "p", "cell": [2, 0]},   # 同 zone hop0
		{"id": "far", "side": "enemy", "zone": "e"},                    # hop1
	], _reach_map())
	assert_eq(TargetRules.select(v, "hero", "nearest_enemy", _skill(3)), ["near"])


func test_nearest_cell_tiebreak_within_zone() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p", "cell": [0, 0]},
		{"id": "e_close", "side": "enemy", "zone": "p", "cell": [1, 0]},
		{"id": "e_wide", "side": "enemy", "zone": "p", "cell": [4, 0]},
	], _reach_map())
	assert_eq(TargetRules.select(v, "hero", "nearest_enemy", _skill(3)), ["e_close"], "同 zone 内取 cell Chebyshev 更近者")


func test_nearest_id_tiebreak() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p", "cell": [0, 0]},
		{"id": "e_bbb", "side": "enemy", "zone": "p", "cell": [1, 1]},
		{"id": "e_aaa", "side": "enemy", "zone": "p", "cell": [1, 1]},
	], _reach_map())
	assert_eq(TargetRules.select(v, "hero", "nearest_enemy", _skill(3)), ["e_aaa"], "全等距 → id 字典序")


func test_reach_gates_out_of_range() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "far", "side": "enemy", "zone": "efar"},   # hop2
	], _reach_map())
	assert_eq(TargetRules.select(v, "hero", "nearest_enemy", _skill(1)), [], "range1 够不到 hop2")
	assert_eq(TargetRules.select(v, "hero", "nearest_enemy", _skill(2)), ["far"], "range2 够到")


func test_reach_zero_no_enemy() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e1", "side": "enemy", "zone": "p"},
	], _reach_map())
	assert_eq(TargetRules.select(v, "hero", "nearest_enemy", _skill(0)), [], "range0 = 仅自身，敌规则无候选")


func test_dead_enemy_excluded() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "corpse", "side": "enemy", "zone": "p", "hp": 0},
		{"id": "live", "side": "enemy", "zone": "e", "hp": 10},
	], _reach_map())
	assert_eq(TargetRules.select(v, "hero", "nearest_enemy", _skill(3)), ["live"], "死单位排除")


# ---------- 属性主键规则 ----------

func test_lowest_hp_enemy() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e_full", "side": "enemy", "zone": "p", "hp": 100},
		{"id": "e_hurt", "side": "enemy", "zone": "p", "hp": 12},
	], _reach_map())
	assert_eq(TargetRules.select(v, "hero", "lowest_hp_enemy", _skill(3)), ["e_hurt"])


func test_highest_threat_enemy() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p", "threat_from": {"e_big": 90, "e_small": 5}},
		{"id": "e_big", "side": "enemy", "zone": "p", "hp": 100},
		{"id": "e_small", "side": "enemy", "zone": "p", "hp": 100},
	], _reach_map())
	assert_eq(TargetRules.select(v, "hero", "highest_threat_enemy", _skill(3)), ["e_big"])


# ---------- 角色规则 ----------

func test_priority_controller() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "grunt", "side": "enemy", "zone": "p", "cell": [0, 0]},
		{"id": "netter", "side": "enemy", "zone": "p", "cell": [4, 4], "roles": ["controller"]},
	], _reach_map())
	# 尽管 grunt 更近，规则强制优先捕网手。
	assert_eq(TargetRules.select(v, "hero", "priority_controller", _skill(3)), ["netter"])


func test_priority_crossbow_and_leader_and_absent() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "bowman", "side": "enemy", "zone": "p", "roles": ["crossbow"]},
		{"id": "boss", "side": "enemy", "zone": "e", "roles": ["leader"]},
	], _reach_map())
	assert_eq(TargetRules.select(v, "hero", "priority_crossbow", _skill(3)), ["bowman"])
	assert_eq(TargetRules.select(v, "hero", "enemy_leader", _skill(3)), ["boss"])
	# 无该角色 → 无合法目标。
	var v2 := _v([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "grunt", "side": "enemy", "zone": "p"},
	], _reach_map())
	assert_eq(TargetRules.select(v2, "hero", "priority_controller", _skill(3)), [], "无捕网手 → []")


# ---------- densest_cell_enemy ----------

func test_densest_cell_anchor() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "lone", "side": "enemy", "zone": "e", "cell": [0, 0]},
		{"id": "cluster_b", "side": "enemy", "zone": "e", "cell": [3, 3]},
		{"id": "cluster_a", "side": "enemy", "zone": "e", "cell": [3, 3]},
	], _reach_map())
	# 最密格 (e,[3,3]) 有 2 敌 → 锚点 = 该格代表敌（nearest 同格 → id 字典序 cluster_a）。
	assert_eq(TargetRules.select(v, "hero", "densest_cell_enemy", _skill(3)), ["cluster_a"])


# ---------- blocker_enemy ----------

func test_blocker_on_path_to_exit() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "gatekeeper", "side": "enemy", "zone": "block"},
	], _blocker_map())
	assert_eq(TargetRules.select(v, "hero", "blocker_enemy", _skill(3)), ["gatekeeper"])


func test_blocker_none_without_exit() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e1", "side": "enemy", "zone": "e"},
	], _reach_map())   # 无 exit_zone
	assert_eq(TargetRules.select(v, "hero", "blocker_enemy", _skill(3)), [], "无 exit → 无挡路者")


# ---------- self / ally ----------

func test_self_always_targets_actor() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e1", "side": "enemy", "zone": "e"},
	], _reach_map())
	assert_eq(TargetRules.select(v, "hero", "self", _skill(0)), ["hero"], "range0 亦可自身")


func test_lowest_hp_ally_excludes_self() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p", "hp": 5},
		{"id": "ally_hurt", "side": "player", "zone": "p", "hp": 20},
		{"id": "ally_ok", "side": "player", "zone": "p", "hp": 90},
		{"id": "e1", "side": "enemy", "zone": "e"},
	], _reach_map())
	# 自身 hp 最低但被排除 → 取血最低队友。
	assert_eq(TargetRules.select(v, "hero", "lowest_hp_ally", _skill(3)), ["ally_hurt"])


func test_lowest_hp_ally_solo_empty() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p", "hp": 5},
		{"id": "e1", "side": "enemy", "zone": "e"},
	], _reach_map())
	assert_eq(TargetRules.select(v, "hero", "lowest_hp_ally", _skill(3)), [], "独行无队友 → []")


# ---------- all_adjacent_enemies（多目标）----------

func test_all_adjacent_returns_all_within_one_hop() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e_same", "side": "enemy", "zone": "p"},    # hop0
		{"id": "e_adj", "side": "enemy", "zone": "e"},     # hop1
		{"id": "e_far", "side": "enemy", "zone": "efar"},  # hop2 → 排除
	], _reach_map())
	assert_eq(TargetRules.select(v, "hero", "all_adjacent_enemies", _skill(3)), ["e_same", "e_adj"],
		"hop<=1 全返回，按 hop→id 有序；hop2 排除")


# ---------- enemy_with_status（T3 钩子）----------

func test_enemy_with_status_uses_consume_status() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "chilled", "side": "enemy", "zone": "p", "statuses": ["status.chill"]},
		{"id": "plain", "side": "enemy", "zone": "p"},
	], _reach_map())
	assert_eq(TargetRules.select(v, "hero", "enemy_with_status", _skill(3, "status.chill")), ["chilled"])


func test_enemy_with_status_inert_when_no_consume() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "chilled", "side": "enemy", "zone": "p", "statuses": ["status.chill"]},
	], _reach_map())
	assert_eq(TargetRules.select(v, "hero", "enemy_with_status", _skill(3)), [],
		"T1：consume_status 为 null → 惰性无目标")


# ---------- 元 / 守卫 ----------

func test_unknown_rule_fail_loud() -> void:
	var v := _v([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e1", "side": "enemy", "zone": "e"},
	], _reach_map())
	assert_eq(TargetRules.select(v, "hero", "smartest_target", _skill(3)), [])
	assert_push_error("未知目标规则")


func test_is_rule_and_kind() -> void:
	assert_true(TargetRules.is_rule("nearest_enemy"))
	assert_false(TargetRules.is_rule("omni_target"))
	assert_eq(TargetRules.target_kind("self"), "self")
	assert_eq(TargetRules.target_kind("lowest_hp_ally"), "ally")
	assert_eq(TargetRules.target_kind("nearest_enemy"), "enemy")


# ---------- 与 registry 的 drift 门 ----------

func test_registry_drift() -> void:
	assert_true(FileAccess.file_exists(REG_PATH), "registry 应存在：%s" % REG_PATH)
	var reg: Variant = JSON.parse_string(FileAccess.get_file_as_string(REG_PATH))
	assert_eq(typeof(reg), TYPE_DICTIONARY)
	var ids: Array = []
	for r in reg["rules"]:
		ids.append(r["id"])
	assert_eq(ids, _to_array(TargetRules.RULE_IDS), "registry rules[].id 必须与 RULE_IDS 逐项一致（含顺序）")
	assert_eq(ids.size(), 12, "目标规则库应恰好 12 条")
	for r in reg["rules"]:
		assert_eq(TargetRules.TARGET_KINDS.get(r["id"], ""), r["target_kind"],
			"target_kind 漂移：%s" % r["id"])


func _to_array(psa: PackedStringArray) -> Array:
	var out: Array = []
	for s in psa:
		out.append(s)
	return out
