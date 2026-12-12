extends GutTest
## C2 TacticalMapSpec 归一化 loader 单测。覆盖：
##   1) 归一化：缺可选字段填默认、whole-number float→int 回收、边端点字典序规范化；
##   2) 校验守卫（fail-loud，用 assert_push_error 消费）：未知键 / 缺必填 / 坏枚举 / 坏范围 /
##      zone id 去重 / 双方存在 / 边端点∈zones / 自环 / 重复边 / exit 存在且非孤立 / reinforce 须敌方 zone；
##   3) 真实 seed arena 经 loader round-trip + 拓扑几何锚点（围捕=被围 / 窄巷=不被围 / 对峙=无逃脱）；
##   4) GOLDEN 形状冻结 + schema/代码 drift 门（键集合/枚举/常量单一权威）。

const SCHEMA_PATH := "res://labs/combat_lab/data/schemas/tactical_map_spec.schema.json"
const SEED_DIR := "res://labs/combat_lab/data/arenas/"


func _minimal() -> Dictionary:
	return {
		"id": "topology.arena.x",
		"zones": [
			{"id": "p", "owner": "player", "width": 3, "height": 3},
			{"id": "e", "owner": "enemy", "width": 3, "height": 3},
		],
		"enemy_max_onfield": 3,
	}


# ---------- 归一化 ----------

func test_minimal_fills_defaults() -> void:
	var m := TacticalMapSpec.from_dict(_minimal())
	assert_not_null(m)
	assert_eq(m.id, "topology.arena.x")
	assert_eq(m.display_name, "")
	assert_eq(m.zones.size(), 2)
	assert_eq(m.contact_edges, [])
	assert_eq(m.exit_zone, "")
	assert_eq(m.enemy_max_onfield, 3)
	assert_eq(m.reinforce_zones, [])
	assert_eq(m.zones[0], {"id": "p", "owner": "player", "width": 3, "height": 3, "tags": []}, "zone 缺 tags 应填 []")


func test_full_load() -> void:
	var m := TacticalMapSpec.from_dict({
		"schema_version": 1, "id": "topology.arena.full", "display_name": "满配",
		"zones": [
			{"id": "p", "owner": "player", "width": 3, "height": 3, "tags": ["open_ground"]},
			{"id": "e", "owner": "enemy", "width": 2, "height": 3},
			{"id": "gate", "owner": "neutral", "width": 1, "height": 1},
		],
		"contact_edges": [{"a": "e", "b": "p"}, {"a": "gate", "b": "p"}],
		"exit_zone": "gate", "enemy_max_onfield": 4, "reinforce_zones": ["e"],
	})
	assert_not_null(m)
	assert_eq(m.display_name, "满配")
	assert_eq(m.zones[0]["tags"], ["open_ground"], "zone.tags 结构透传")
	assert_eq(m.exit_zone, "gate")
	assert_eq(m.enemy_max_onfield, 4)
	assert_eq(m.reinforce_zones, ["e"])
	assert_eq(m.contact_edges.size(), 2)


func test_schema_version_whole_float_coerced() -> void:
	var d := _minimal()
	d["schema_version"] = 1.0
	var m := TacticalMapSpec.from_dict(d)
	assert_not_null(m)
	assert_eq(m.schema_version, 1)


func test_dimensions_whole_float_coerced() -> void:
	# JSON 数字均解析为 float；整数值 float 应回收为 int（跨平台整数纪律）。
	var m := TacticalMapSpec.from_dict({
		"id": "topology.arena.x",
		"zones": [
			{"id": "p", "owner": "player", "width": 3.0, "height": 3.0},
			{"id": "e", "owner": "enemy", "width": 2.0, "height": 2.0},
		],
		"enemy_max_onfield": 6.0,
	})
	assert_not_null(m)
	assert_eq(m.zones[0]["width"], 3)
	assert_eq(typeof(m.zones[0]["width"]), TYPE_INT, "width 应为 int 而非 float")
	assert_eq(m.enemy_max_onfield, 6)


func test_edge_endpoints_canonicalized() -> void:
	# 作者顺序 player_line/enemy_line → 端点按字典序规范化（enemy_line < player_line）。
	var m := TacticalMapSpec.from_dict({
		"id": "topology.arena.x",
		"zones": [
			{"id": "player_line", "owner": "player", "width": 3, "height": 3},
			{"id": "enemy_line", "owner": "enemy", "width": 3, "height": 3},
		],
		"contact_edges": [{"a": "player_line", "b": "enemy_line"}],
		"enemy_max_onfield": 3,
	})
	assert_not_null(m)
	assert_eq(m.contact_edges[0], {"a": "enemy_line", "b": "player_line"}, "无向边端点应字典序规范化")


# ---------- 校验守卫 ----------

func test_unknown_key_rejected() -> void:
	var d := _minimal()
	d["typo"] = 1
	assert_null(TacticalMapSpec.from_dict(d))
	assert_push_error("未知键")


func test_missing_id_rejected() -> void:
	var d := _minimal()
	d.erase("id")
	assert_null(TacticalMapSpec.from_dict(d))
	assert_push_error("'id' 必填")


func test_empty_id_rejected() -> void:
	var d := _minimal()
	d["id"] = ""
	assert_null(TacticalMapSpec.from_dict(d))
	assert_push_error("'id' 必填")


func test_missing_zones_rejected() -> void:
	assert_null(TacticalMapSpec.from_dict({"id": "topology.arena.x", "enemy_max_onfield": 3}))
	assert_push_error("'zones' 必填")


func test_empty_zones_rejected() -> void:
	assert_null(TacticalMapSpec.from_dict({"id": "topology.arena.x", "zones": [], "enemy_max_onfield": 3}))
	assert_push_error("'zones' 不能为空")


func test_zone_unknown_key_rejected() -> void:
	var m := TacticalMapSpec.from_dict({
		"id": "topology.arena.x",
		"zones": [{"id": "p", "owner": "player", "width": 3, "height": 3, "elevation": 2}],
		"enemy_max_onfield": 3,
	})
	assert_null(m)
	assert_push_error("zone 未知键")


func test_zone_missing_id_rejected() -> void:
	assert_null(TacticalMapSpec.from_dict({
		"id": "topology.arena.x",
		"zones": [{"owner": "player", "width": 3, "height": 3}],
		"enemy_max_onfield": 3,
	}))
	assert_push_error("zone 'id' 必填")


func test_zone_bad_owner_rejected() -> void:
	assert_null(TacticalMapSpec.from_dict({
		"id": "topology.arena.x",
		"zones": [{"id": "p", "owner": "ally", "width": 3, "height": 3}],
		"enemy_max_onfield": 3,
	}))
	assert_push_error("zone 'owner' 必填且 ∈")


func test_zone_missing_width_rejected() -> void:
	assert_null(TacticalMapSpec.from_dict({
		"id": "topology.arena.x",
		"zones": [{"id": "p", "owner": "player", "height": 3}],
		"enemy_max_onfield": 3,
	}))
	assert_push_error("zone 'width' 必填")


func test_zone_dimension_below_one_rejected() -> void:
	assert_null(TacticalMapSpec.from_dict({
		"id": "topology.arena.x",
		"zones": [{"id": "p", "owner": "player", "width": 0, "height": 3}],
		"enemy_max_onfield": 3,
	}))
	assert_push_error("zone 'width' 必须是整数 >= 1")


func test_zone_fractional_dimension_rejected() -> void:
	assert_null(TacticalMapSpec.from_dict({
		"id": "topology.arena.x",
		"zones": [{"id": "p", "owner": "player", "width": 2.5, "height": 3}],
		"enemy_max_onfield": 3,
	}))
	assert_push_error("zone 'width' 必须是整数 >= 1")


func test_duplicate_zone_id_rejected() -> void:
	assert_null(TacticalMapSpec.from_dict({
		"id": "topology.arena.x",
		"zones": [
			{"id": "dup", "owner": "player", "width": 3, "height": 3},
			{"id": "dup", "owner": "enemy", "width": 3, "height": 3},
		],
		"enemy_max_onfield": 3,
	}))
	assert_push_error("zone id 'dup' 重复")


func test_missing_player_zone_rejected() -> void:
	assert_null(TacticalMapSpec.from_dict({
		"id": "topology.arena.x",
		"zones": [{"id": "e", "owner": "enemy", "width": 3, "height": 3}],
		"enemy_max_onfield": 3,
	}))
	assert_push_error("owner=player")


func test_missing_enemy_zone_rejected() -> void:
	assert_null(TacticalMapSpec.from_dict({
		"id": "topology.arena.x",
		"zones": [{"id": "p", "owner": "player", "width": 3, "height": 3}],
		"enemy_max_onfield": 3,
	}))
	assert_push_error("owner=enemy")


func test_missing_enemy_max_rejected() -> void:
	assert_null(TacticalMapSpec.from_dict({
		"id": "topology.arena.x",
		"zones": [
			{"id": "p", "owner": "player", "width": 3, "height": 3},
			{"id": "e", "owner": "enemy", "width": 3, "height": 3},
		],
	}))
	assert_push_error("'enemy_max_onfield' 必填")


func test_enemy_max_below_one_rejected() -> void:
	var d := _minimal()
	d["enemy_max_onfield"] = 0
	assert_null(TacticalMapSpec.from_dict(d))
	assert_push_error("'enemy_max_onfield' 必须是整数 >= 1")


func test_edge_unknown_key_rejected() -> void:
	var d := _minimal()
	d["contact_edges"] = [{"a": "p", "b": "e", "weight": 1}]
	assert_null(TacticalMapSpec.from_dict(d))
	assert_push_error("edge 未知键")


func test_edge_endpoint_not_a_zone_rejected() -> void:
	var d := _minimal()
	d["contact_edges"] = [{"a": "p", "b": "ghost"}]
	assert_null(TacticalMapSpec.from_dict(d))
	assert_push_error("edge 端点 'b'（ghost）必须是已声明的 zone id")


func test_edge_self_loop_rejected() -> void:
	var d := _minimal()
	d["contact_edges"] = [{"a": "p", "b": "p"}]
	assert_null(TacticalMapSpec.from_dict(d))
	assert_push_error("edge 不能自环")


func test_duplicate_edge_rejected() -> void:
	# 两种端点顺序规范化后同形 → 视为重复。
	var d := _minimal()
	d["contact_edges"] = [{"a": "p", "b": "e"}, {"a": "e", "b": "p"}]
	assert_null(TacticalMapSpec.from_dict(d))
	assert_push_error("接触边 {e, p} 重复")


func test_exit_zone_not_a_zone_rejected() -> void:
	var d := _minimal()
	d["exit_zone"] = "nowhere"
	assert_null(TacticalMapSpec.from_dict(d))
	assert_push_error("'exit_zone'（nowhere）必须是已声明的 zone id")


func test_exit_zone_isolated_rejected() -> void:
	# exit zone 存在但不落在任何接触边上（无从抵达）→ 拒。
	var d := _minimal()
	d["exit_zone"] = "e"
	d["contact_edges"] = []
	assert_null(TacticalMapSpec.from_dict(d))
	assert_push_error("不可孤立")


func test_reinforce_not_a_zone_rejected() -> void:
	var d := _minimal()
	d["reinforce_zones"] = ["ghost"]
	assert_null(TacticalMapSpec.from_dict(d))
	assert_push_error("'reinforce_zones' 项（ghost）必须是已声明的 zone id")


func test_reinforce_not_enemy_rejected() -> void:
	var d := _minimal()
	d["reinforce_zones"] = ["p"]   # p 是 player zone
	assert_null(TacticalMapSpec.from_dict(d))
	assert_push_error("必须是 owner=enemy 的 zone")


func test_reinforce_duplicate_rejected() -> void:
	var d := _minimal()
	d["reinforce_zones"] = ["e", "e"]
	assert_null(TacticalMapSpec.from_dict(d))
	assert_push_error("'reinforce_zones' 项（e）重复")


func test_bad_schema_version_rejected() -> void:
	var d := _minimal()
	d["schema_version"] = 3
	assert_null(TacticalMapSpec.from_dict(d))
	assert_push_error("'schema_version' 必须是 1 或 2")


func test_from_json_string_bad_top_level() -> void:
	assert_null(TacticalMapSpec.from_json_string("[1,2,3]"))
	assert_push_error("顶层必须是 JSON 对象")


# ---------- round-trip / seed 内容 ----------

func test_to_dict_golden_shape() -> void:
	# 钉死 to_dict 字段名/顺序/默认；字段重命名或默认漂移在此变红。
	var m := TacticalMapSpec.from_dict(_minimal())
	assert_eq(m.to_dict(), {
		"schema_version": 1, "id": "topology.arena.x", "display_name": "",
		"zones": [
			{"id": "p", "owner": "player", "width": 3, "height": 3, "tags": []},
			{"id": "e", "owner": "enemy", "width": 3, "height": 3, "tags": []},
		],
		"contact_edges": [], "exit_zone": "", "enemy_max_onfield": 3, "reinforce_zones": [],
	}, "TacticalMapSpec.to_dict 形状/默认漂移")


func test_round_trip_stable() -> void:
	var m := TacticalMapSpec.from_dict({
		"id": "topology.arena.rt",
		"zones": [
			{"id": "p", "owner": "player", "width": 3, "height": 3, "tags": ["cover"]},
			{"id": "e", "owner": "enemy", "width": 2, "height": 3},
			{"id": "gate", "owner": "neutral", "width": 1, "height": 1},
		],
		"contact_edges": [{"a": "p", "b": "e"}, {"a": "p", "b": "gate"}],
		"exit_zone": "gate", "enemy_max_onfield": 5, "reinforce_zones": ["e"],
	})
	var m2 := TacticalMapSpec.from_dict(m.to_dict())
	assert_eq(m2.to_dict(), m.to_dict(), "to_dict → from_dict → to_dict 应稳定")


func test_seed_content_loads() -> void:
	var dir := DirAccess.open(SEED_DIR)
	assert_not_null(dir, "seed 目录应存在：%s" % SEED_DIR)
	var count := 0
	for fname in dir.get_files():
		if not fname.ends_with(".json"):
			continue
		var m := TacticalMapSpec.from_json_string(FileAccess.get_file_as_string(SEED_DIR + fname))
		assert_not_null(m, "seed arena 应加载成功：%s" % fname)
		if m != null:
			assert_eq(TacticalMapSpec.from_dict(m.to_dict()).to_dict(), m.to_dict(), "%s round-trip 稳定" % fname)
			count += 1
	assert_eq(count, 7, "应恰好加载到 7 个 seed arena（含清河会武与乱葬岗独立 RT 格点图）")


func test_spatial_seed_proves_boundary_portal_cost_and_four_neighbor_path() -> void:
	var arena := _load("qinghe_spatial_lane.json")
	assert_not_null(arena)
	assert_eq(arena.schema_version, TacticalMapSpec.SCHEMA_VERSION)
	var start := {"zone": "qinghe_west", "cell": [0, 2]}
	var goal := {"zone": "qinghe_east", "cell": [3, 2]}
	var path: Dictionary = arena.best_path(start, [goal])
	assert_false(path.is_empty())
	assert_eq((path["positions"] as Array)[0], start)
	assert_eq((path["positions"] as Array).back(), goal)
	assert_false((path["positions"] as Array).has({"zone": "qinghe_west", "cell": [2, 2]}),
		"costly market_mud must be avoided by the canonical path")
	assert_eq(arena.path_cost(path["positions"]), path["total_cost"])
	assert_eq(arena.path_cost([start, {"zone": "qinghe_west", "cell": [1, 3]}]), -1,
		"diagonal/corner move must fail")
	assert_true(arena.positions_adjacent({"zone": "qinghe_west", "cell": [3, 2]},
		{"zone": "qinghe_east", "cell": [0, 2]}), "declared portal must be globally adjacent")


func test_spatial_bad_portal_and_same_boundary_fail_closed() -> void:
	var raw: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(SEED_DIR + "qinghe_spatial_lane.json"))
	var bad_portal := raw.duplicate(true)
	bad_portal["contact_edges"][0]["portals"][0]["b_cell"] = [0, 4]
	assert_null(TacticalMapSpec.from_dict(bad_portal))
	assert_push_error("portal global Manhattan 必须恰为 1")
	var same_boundary := raw.duplicate(true)
	same_boundary["deployment_bands"][1]["boundary"] = "west"
	assert_null(TacticalMapSpec.from_dict(same_boundary))
	assert_push_error("deployment boundary 必须严格对边")
	var overlapping_use := raw.duplicate(true)
	overlapping_use["obstacles"][1]["cell"] = [2, 1]
	overlapping_use["obstacles"][1]["use_cells"] = [[2, 2]]
	assert_null(TacticalMapSpec.from_dict(overlapping_use))
	assert_push_error("use_cell 不得与任一 obstacle cell 重合")


func test_spatial_blocked_start_and_no_path_return_empty() -> void:
	var arena := _load("qinghe_spatial_lane.json")
	assert_eq(arena.best_path({"zone": "qinghe_east", "cell": [3, 1]},
		[{"zone": "qinghe_west", "cell": [0, 0]}]), {}, "blocked start has no path")
	var occupied := {}
	for y in range(5):
		occupied[arena.position_key({"zone": "qinghe_west", "cell": [3, y]})] = true
	assert_eq(arena.best_path({"zone": "qinghe_west", "cell": [0, 2]},
		[{"zone": "qinghe_east", "cell": [3, 2]}], occupied), {}, "occupied portal wall has no path")


# ---------- 拓扑几何锚点（seed 编码了预期机制，误改 arena 在此变红） ----------

func test_encircle_geometry() -> void:
	# 围捕三面：中心 player zone 邻接 >=2 敌方接触边（surrounded 定义），有 exit_zone，敌从后方增援。
	var m := _load("encircle.json")
	assert_not_null(m)
	assert_gte(_enemy_contact_count(m, "player_pocket"), 2, "围捕中心应邻接 >=2 敌方接触边（被围）")
	assert_eq(m.exit_zone, "exit_front", "围捕应有前向逃脱 zone")
	assert_eq(m.reinforce_zones, ["enemy_rear"], "围捕从后方增援")
	assert_eq(m.enemy_max_onfield, 6, "1v6 围捕：初始 3 + 增援 3")


func test_narrow_alley_geometry() -> void:
	# 窄巷单口：单敌方接触边（永不被围 = 引到窄巷减少包围），在场上限 < 总敌量 → 增援排队。
	var m := _load("narrow_alley.json")
	assert_not_null(m)
	assert_eq(_enemy_contact_count(m, "player_stand"), 1, "窄巷应只 1 敌方接触边（不被围）")
	assert_eq(m.exit_zone, "exit_far", "窄巷远端为逃脱 zone")
	assert_eq(m.enemy_max_onfield, 2, "窄巷压低在场上限（增援排队）")


func test_narrow_alley_rt_v2_has_four_open_portals_and_costly_flanks() -> void:
	var legacy := _load("narrow_alley.json")
	var arena := _load("narrow_alley_rt_v2.json")
	assert_not_null(legacy)
	assert_not_null(arena)
	assert_eq(legacy.schema_version, TacticalMapSpec.LEGACY_SCHEMA_VERSION)
	assert_eq(arena.schema_version, TacticalMapSpec.SCHEMA_VERSION)
	assert_ne(arena.id, legacy.id, "RT geometry must not switch legacy reports to spatial simulation")
	assert_eq(arena.exit_zone, "exit_far")
	assert_eq(arena.enemy_max_onfield, legacy.enemy_max_onfield)
	assert_eq(arena.reinforce_zones, legacy.reinforce_zones)
	assert_eq(arena.zone("exit_far")["origin"], [0, 1])
	assert_eq(arena.zone("player_stand")["origin"], [1, 0])
	assert_eq(arena.zone("alley_entrance")["origin"], [2, 0])
	var portal_pairs: Array = []
	for edge_v in arena.contact_edges:
		var edge: Dictionary = edge_v
		for portal_v in edge["portals"]:
			var a := {"zone": edge["a"], "cell": portal_v["a_cell"]}
			var b := {"zone": edge["b"], "cell": portal_v["b_cell"]}
			assert_true(arena.positions_adjacent(a, b))
			portal_pairs.append([arena.global_cell(a), arena.global_cell(b)])
	assert_eq(portal_pairs.size(), 4, "exit/stand one contact and stand/alley three contacts")
	for y in range(3):
		var stand := {"zone": "player_stand", "cell": [0, y]}
		var alley := {"zone": "alley_entrance", "cell": [0, y]}
		assert_true(arena.positions_adjacent(stand, alley), "all three stand/alley contacts stay open")
		assert_eq(arena.movement_cost(stand), 1 if y == 1 else 2)
	var exit := {"zone": "exit_far", "cell": [0, 0]}
	var center := {"zone": "player_stand", "cell": [0, 1]}
	assert_true(arena.positions_adjacent(exit, center))
	assert_eq(arena.best_path(exit, [{"zone": "alley_entrance", "cell": [0, 1]}])["total_cost"], 2)
	assert_eq(arena.path_cost([exit, center,
		{"zone": "player_stand", "cell": [0, 0]},
		{"zone": "alley_entrance", "cell": [0, 0]}]), 4,
		"entering a costly portal endpoint contributes its authored movement cost")
	assert_eq(arena.deployment_bands[0]["positions"], [exit])
	assert_eq(arena.deployment_bands[0]["min_opponent_distance"], 2)
	assert_eq((arena.deployment_bands[1]["positions"] as Array).size(), 3)


func test_narrow_alley_rt_v2_rejects_blocked_portal_endpoint() -> void:
	var raw: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(
		SEED_DIR + "narrow_alley_rt_v2.json"))
	var blocked := raw.duplicate(true)
	blocked["obstacles"][0]["traversal"] = "blocked"
	blocked["obstacles"][0]["move_cost"] = 0
	assert_null(TacticalMapSpec.from_dict(blocked))
	assert_push_error("portal 不得与 blocked obstacle cell 重合")
	var duplicate := raw.duplicate(true)
	duplicate["obstacles"][1]["cell"] = [0, 0]
	assert_null(TacticalMapSpec.from_dict(duplicate))
	assert_push_error("obstacle position 重复")


func test_standoff_geometry() -> void:
	# 正面对峙：无 exit_zone（纯歼灭基线，breakout 无路 → 与有 exit 拓扑构成 escape 率对照）。
	var m := _load("standoff.json")
	assert_not_null(m)
	assert_eq(m.exit_zone, "", "对峙无逃脱路线")
	assert_eq(m.reinforce_zones, [], "对峙无增援波次")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(TacticalMapSpec.new() is RefCounted)


# ---------- schema/代码 drift 门 ----------

func test_schema_matches_code() -> void:
	assert_true(FileAccess.file_exists(SCHEMA_PATH), "schema 文件应存在：%s" % SCHEMA_PATH)
	var schema: Variant = JSON.parse_string(FileAccess.get_file_as_string(SCHEMA_PATH))
	assert_eq(typeof(schema), TYPE_DICTIONARY, "schema 应为 JSON 对象")

	assert_eq(schema["keys"], _to_array(TacticalMapSpec.MAP_KEYS), "schema keys 必须与 MAP_KEYS 逐项一致（含顺序）")
	assert_eq(schema["enums"]["owner"], _to_array(TacticalMapSpec.OWNERS), "owner 枚举漂移")
	assert_eq(schema["zone"]["keys"], _to_array(TacticalMapSpec.ZONE_KEYS), "zone.keys 漂移")
	assert_eq(schema["edge"]["keys"], _to_array(TacticalMapSpec.EDGE_KEYS), "edge.keys 漂移")
	assert_eq(int(schema["schema_version"]), TacticalMapSpec.SCHEMA_VERSION, "schema_version 漂移")


# ---------- 助手 ----------

func _load(fname: String) -> TacticalMapSpec:
	return TacticalMapSpec.from_json_string(FileAccess.get_file_as_string(SEED_DIR + fname))


func _enemy_contact_count(m: TacticalMapSpec, zone_id: String) -> int:
	# 计 zone_id 邻接的敌方接触边数（surrounded 判定的拓扑基础；几何求值本体归执行器 C6）。
	var owner := {}
	for z in m.zones:
		owner[z["id"]] = z["owner"]
	var n := 0
	for e in m.contact_edges:
		var other := ""
		if e["a"] == zone_id:
			other = e["b"]
		elif e["b"] == zone_id:
			other = e["a"]
		else:
			continue
		if owner.get(other, "") == "enemy":
			n += 1
	return n


func _to_array(psa: PackedStringArray) -> Array:
	var out: Array = []
	for s in psa:
		out.append(s)
	return out


func test_spatial_path_cost_rejects_positive_wraparound_at_each_edge() -> void:
	var raw := _load("qinghe_spatial_lane.json").to_dict()
	for obstacle in raw["obstacles"]:
		if obstacle["key"] == "market_mud": obstacle["move_cost"] = 4611686018427387908
	var arena := TacticalMapSpec.from_dict(raw)
	assert_not_null(arena)
	var a := {"zone": "qinghe_west", "cell": [1, 2]}
	var b := {"zone": "qinghe_west", "cell": [2, 2]}
	assert_eq(arena.path_cost([a, b]), 4611686018427387908)
	assert_eq(arena.path_cost([a, b, a, b, a, b, a, b]), -1,
		"four huge costs previously wrapped to positive 19")
	var best := arena.best_path(a, [{"zone": "qinghe_east", "cell": [4, 2]}])
	assert_false(best.is_empty())
	assert_gt(int(best["total_cost"]), 0)
	assert_eq(best["total_cost"], arena.path_cost(best["positions"]))


func test_spatial_rectangle_endpoint_overflow_rejects_before_geometry() -> void:
	var raw := _load("qinghe_spatial_lane.json").to_dict()
	raw["zones"][0]["origin"][0] = 9223372036854775806
	assert_null(TacticalMapSpec.from_dict(raw))
	assert_push_error("rectangle endpoint overflow")


func test_spatial_large_origin_translation_preserves_geometry() -> void:
	var raw := _load("qinghe_spatial_lane.json").to_dict()
	for zone in raw["zones"]: zone["origin"][0] += 4611686018427387904
	var arena := TacticalMapSpec.from_dict(raw)
	assert_not_null(arena, "deployment extrema must not use 32-bit sentinels")


func test_spatial_half_hp_boundary_does_not_overflow() -> void:
	assert_true(BattleSim._spatial_low_hp(4611686018427387903, 9223372036854775807))
	assert_false(BattleSim._spatial_low_hp(4611686018427387904, 9223372036854775807))
	assert_false(BattleSim._spatial_low_hp(1, 0))
