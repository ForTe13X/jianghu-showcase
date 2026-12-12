extends GutTest
## C3 BattleView 单测。覆盖：
##   1) 单位归一化 + 默认填充 + 查询接口（side/zone/hp/qi/statuses/roles/cooldown/charges/threat）；
##   2) zone 拓扑几何：zone_hops（同/邻/两跳/不可达）、enemy_contact_count / is_surrounded、最短路径 zone；
##   3) fail-loud 装配守卫（null map / 缺 actor / actor 不在场 / 坏 side / zone 不存在 / id 重复 / 坏 cell / 坏类型）。
## BattleView 是运行时视图（非内容契约）——不设 schema/golden drift 门，只测行为与守卫。


func _line_map() -> TacticalMapSpec:
	# 线性链 p—mid—e，外加孤立 enemy zone island（测不可达）。
	return TacticalMapSpec.from_dict({
		"id": "topology.arena.line",
		"zones": [
			{"id": "p", "owner": "player", "width": 3, "height": 3},
			{"id": "mid", "owner": "neutral", "width": 1, "height": 1},
			{"id": "e", "owner": "enemy", "width": 3, "height": 3},
			{"id": "island", "owner": "enemy", "width": 1, "height": 1},
		],
		"contact_edges": [{"a": "p", "b": "mid"}, {"a": "mid", "b": "e"}],
		"enemy_max_onfield": 3,
	})


func _encircle_map() -> TacticalMapSpec:
	# 中心 player zone 邻接 3 敌方 zone → surrounded。
	return TacticalMapSpec.from_dict({
		"id": "topology.arena.ring",
		"zones": [
			{"id": "center", "owner": "player", "width": 3, "height": 3},
			{"id": "e1", "owner": "enemy", "width": 2, "height": 2},
			{"id": "e2", "owner": "enemy", "width": 2, "height": 2},
			{"id": "e3", "owner": "enemy", "width": 2, "height": 2},
		],
		"contact_edges": [{"a": "center", "b": "e1"}, {"a": "center", "b": "e2"}, {"a": "center", "b": "e3"}],
		"enemy_max_onfield": 6,
	})


func _snap(units: Array, actor := "hero") -> Dictionary:
	return {"actor_id": actor, "units": units}


# ---------- 归一化 / 默认 ----------

func test_minimal_create_and_defaults() -> void:
	var v := BattleView.create(_snap([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e1", "side": "enemy", "zone": "e"},
	]), _line_map())
	assert_not_null(v)
	assert_eq(v.actor_id(), "hero")
	assert_eq(v.hp_of("hero"), 1, "hp 缺省应为 1（存活）")
	assert_eq(v.qi_of("hero"), 0, "qi 缺省 0")
	assert_eq(v.cell_of("hero"), [0, 0], "cell 缺省 [0,0]")
	assert_eq(v.statuses_of("hero").size(), 0)
	assert_eq(v.cooldown_remaining("hero", "skill.x"), 0, "未登记 CD = 就绪")
	assert_eq(v.charges_spent("hero", "skill.x"), 0)
	assert_eq(v.threat_from("hero", "e1"), 0)


func test_full_unit_fields() -> void:
	var v := BattleView.create(_snap([
		{"id": "hero", "side": "player", "zone": "p", "cell": [1, 2], "hp": 80, "hp_max": 100, "qi": 30,
			"cooldowns": {"skill.a": 2}, "charges_spent": {"skill.b": 1}, "threat_from": {"e1": 40}},
		{"id": "e1", "side": "enemy", "zone": "e", "hp": 30, "statuses": ["status.chill"], "roles": ["crossbow"]},
	]), _line_map())
	assert_not_null(v)
	assert_eq(v.cell_of("hero"), [1, 2])
	assert_eq(v.hp_of("hero"), 80)
	assert_eq(v.qi_of("hero"), 30)
	assert_eq(v.cooldown_remaining("hero", "skill.a"), 2)
	assert_eq(v.charges_spent("hero", "skill.b"), 1)
	assert_eq(v.threat_from("hero", "e1"), 40)
	assert_true(v.has_status("e1", "status.chill"))
	assert_false(v.has_status("e1", "status.burn"))
	assert_true(v.has_role("e1", "crossbow"))
	assert_false(v.has_role("e1", "leader"))
	assert_eq(v.side_of("e1"), "enemy")
	assert_eq(v.zone_of("e1"), "e")


func test_unit_returns_copy() -> void:
	var v := BattleView.create(_snap([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e1", "side": "enemy", "zone": "e"},
	]), _line_map())
	var u := v.unit("hero")
	u["hp"] = -999
	assert_eq(v.hp_of("hero"), 1, "unit() 应返回拷贝，改动不回写视图")


func test_alive_ids_excludes_dead() -> void:
	var v := BattleView.create(_snap([
		{"id": "hero", "side": "player", "zone": "p", "hp": 10},
		{"id": "e1", "side": "enemy", "zone": "e", "hp": 0},
		{"id": "e2", "side": "enemy", "zone": "e", "hp": 5},
	]), _line_map())
	assert_eq(v.alive_ids(), ["hero", "e2"], "hp<=0 死单位排除，其余按快照顺序")
	assert_false(v.is_alive("e1"))
	assert_true(v.is_alive("e2"))


# ---------- zone 几何 ----------

func test_zone_hops() -> void:
	var v := BattleView.create(_snap([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e1", "side": "enemy", "zone": "e"},
	]), _line_map())
	assert_eq(v.zone_hops("p", "p"), 0, "同 zone = 0")
	assert_eq(v.zone_hops("p", "mid"), 1, "相邻 = 1")
	assert_eq(v.zone_hops("p", "e"), 2, "两跳")
	assert_eq(v.zone_hops("mid", "e"), 1)
	assert_eq(v.zone_hops("p", "island"), -1, "孤立 zone 不可达 = -1")
	assert_eq(v.unit_hops("hero", "e1"), 2, "单位间 hop 经其 zone")


func test_enemy_contact_and_surrounded() -> void:
	var v := BattleView.create(_snap([
		{"id": "hero", "side": "player", "zone": "center"},
		{"id": "e1", "side": "enemy", "zone": "e1"},
	]), _encircle_map())
	assert_eq(v.enemy_contact_count("center"), 3, "中心邻接 3 敌方接触边")
	assert_true(v.is_surrounded("center"), "邻接 >=2 敌方接触边 = 被围")


func test_not_surrounded_single_contact() -> void:
	var v := BattleView.create(_snap([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e1", "side": "enemy", "zone": "e"},
	]), _line_map())
	# p 只邻接 mid（neutral），非敌方 → 0 敌方接触边。
	assert_eq(v.enemy_contact_count("p"), 0)
	assert_false(v.is_surrounded("p"))


func test_zones_on_shortest_path() -> void:
	var v := BattleView.create(_snap([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e1", "side": "enemy", "zone": "e"},
	]), _line_map())
	# p→e 最短路径经 mid，终点 e；含终点不含起点。
	assert_eq(v.zones_on_shortest_path("p", "e"), ["e", "mid"], "含 to、不含 from，字典序")
	assert_eq(v.zones_on_shortest_path("p", "island"), [], "不可达终点 → []")
	assert_eq(v.zones_on_shortest_path("p", "p"), [], "自身 → []（不含 from）")


# ---------- adjacent_enemy_count（breakout pin 度量） ----------

func test_adjacent_enemy_count_counts_melee_enemies() -> void:
	# 中心邻接 e1/e2/e3（各 hop1），三个敌方单位各据一 zone → 全邻接。
	var v := BattleView.create(_snap([
		{"id": "hero", "side": "player", "zone": "center"},
		{"id": "a", "side": "enemy", "zone": "e1"},
		{"id": "b", "side": "enemy", "zone": "e2"},
		{"id": "c", "side": "enemy", "zone": "e3"},
	]), _encircle_map())
	assert_eq(v.adjacent_enemy_count("hero"), 3, "三敌 hop<=1 → 邻接 3")


func test_adjacent_enemy_count_same_zone_and_excludes() -> void:
	# 同 zone（hop0）敌算邻接；队友、死敌、两跳外敌不算。
	var v := BattleView.create(_snap([
		{"id": "hero", "side": "player", "zone": "p", "hp": 10},
		{"id": "pal", "side": "player", "zone": "mid"},        # 队友，不算
		{"id": "e_same", "side": "enemy", "zone": "p"},         # hop0 同 zone，算
		{"id": "e_adj", "side": "enemy", "zone": "mid"},        # hop1，算
		{"id": "e_dead", "side": "enemy", "zone": "mid", "hp": 0},   # 死，不算
		{"id": "e_far", "side": "enemy", "zone": "e"},          # hop2，不算
	]), _line_map())
	assert_eq(v.adjacent_enemy_count("hero"), 2, "同 zone + hop1 敌各 1；队友/死敌/两跳外排除")


func test_adjacent_enemy_count_none_and_unknown() -> void:
	var v := BattleView.create(_snap([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e_far", "side": "enemy", "zone": "e"},   # hop2
	]), _line_map())
	assert_eq(v.adjacent_enemy_count("hero"), 0, "唯一敌在两跳外 → 0")
	assert_eq(v.adjacent_enemy_count("ghost"), 0, "未知单位 → 0")


# ---------- fail-loud 守卫 ----------

func test_null_map_rejected() -> void:
	assert_null(BattleView.create(_snap([{"id": "hero", "side": "player", "zone": "p"}]), null))
	assert_push_error("map 不能为 null")


func test_missing_actor_rejected() -> void:
	var m := _line_map()
	assert_null(BattleView.create({"units": [{"id": "hero", "side": "player", "zone": "p"}]}, m))
	assert_push_error("'actor_id' 必填")


func test_actor_not_in_units_rejected() -> void:
	var m := _line_map()
	assert_null(BattleView.create(_snap([{"id": "hero", "side": "player", "zone": "p"}], "ghost"), m))
	assert_push_error("不在 units 中")


func test_units_not_array_rejected() -> void:
	var m := _line_map()
	assert_null(BattleView.create({"actor_id": "hero", "units": "nope"}, m))
	assert_push_error("'units' 必须是数组")


func test_bad_side_rejected() -> void:
	var m := _line_map()
	assert_null(BattleView.create(_snap([{"id": "hero", "side": "ally", "zone": "p"}]), m))
	assert_push_error("'side' 必须")


func test_zone_not_in_map_rejected() -> void:
	var m := _line_map()
	assert_null(BattleView.create(_snap([{"id": "hero", "side": "player", "zone": "nowhere"}]), m))
	assert_push_error("已声明的 zone")


func test_duplicate_unit_id_rejected() -> void:
	var m := _line_map()
	assert_null(BattleView.create(_snap([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "hero", "side": "enemy", "zone": "e"},
	]), m))
	assert_push_error("单位 id 'hero' 重复")


func test_bad_cell_rejected() -> void:
	var m := _line_map()
	assert_null(BattleView.create(_snap([{"id": "hero", "side": "player", "zone": "p", "cell": [1]}]), m))
	assert_push_error("'cell' 必须是 [int, int]")


func test_missing_unit_id_rejected() -> void:
	var m := _line_map()
	assert_null(BattleView.create(_snap([{"side": "player", "zone": "p"}]), m))
	assert_push_error("unit 'id' 必填")


func test_is_refcounted_not_node() -> void:
	assert_true(BattleView.new() is RefCounted)
