extends GutTest
## TravelResolver 单测（world_tile_lab WT3）。覆盖：
##   1) 邻接步进路径 + travel_cost 累加（起点不计成本）；
##   2) fail-loud（grid null / from·to 不在网格 / 不连通）+ from==to 合法退化；
##   3) 等长路径下 BFS 固定遍历顺序（东南西北）的确定性取路；
##   4) travel 事件掷骰：encounter_tables 空跳过（零消耗）/ bandit_activity 端点 0·10000 确定性触发与否 /
##      只抽声明项 / 同 seed 同事件序列 / 只走 world 流（消费 tile 流不影响出行结果）；
##   5) RngService 由调用方持有跨调用累积游标（非每次出行重置）；结构约束（RefCounted）。

func _tile(id: String, x: int, y: int, overrides: Dictionary = {}) -> WorldTileState:
	var raw: Dictionary = {"id": id, "terrain": "plain", "coords": [x, y]}
	for k in overrides:
		raw[k] = overrides[k]
	return WorldTileState.from_dict(raw)


func _danger_chain() -> WorldGrid:
	return WorldGrid.from_tiles([
		_tile("tile.a.0", 0, 0),
		_tile("tile.a.1", 1, 0, {"bandit_activity": 4000, "encounter_tables": ["enc.road_bandits", "enc.patrol"]}),
		_tile("tile.a.2", 2, 0, {"bandit_activity": 7000, "encounter_tables": ["enc.injured_traveler"]}),
		_tile("tile.a.3", 3, 0, {"travel_cost": 2}),
	])


# ---------- 路径 + travel_cost 累加 ----------

func test_travel_linear_chain_accumulates_cost() -> void:
	var g := WorldGrid.from_tiles([
		_tile("tile.a.0", 0, 0, {"travel_cost": 2}),
		_tile("tile.a.1", 1, 0, {"travel_cost": 3}),
		_tile("tile.a.2", 2, 0, {"travel_cost": 1}),
	])
	var result: Dictionary = TravelResolver.travel(g, "tile.a.0", "tile.a.2", RngService.new(1))
	assert_not_null(result)
	assert_eq(result["path"], ["tile.a.0", "tile.a.1", "tile.a.2"])
	assert_eq(result["days_elapsed"], 4, "起点成本不计，只累加进入的 tile.a.1(3)+tile.a.2(1)")
	assert_eq(result["events"], [])


func test_quote_is_the_exact_plan_travel_executes() -> void:
	var g := WorldGrid.from_tiles([
		_tile("tile.a.c", 5, 5),
		_tile("tile.a.e", 6, 5, {"travel_cost": 3}),
		_tile("tile.a.s", 5, 6, {"travel_cost": 8}),
		_tile("tile.a.se", 6, 6, {"travel_cost": 2}),
	])
	var quote: Dictionary = TravelResolver.quote(g, "tile.a.c", "tile.a.se")
	var traveled: Dictionary = TravelResolver.travel(
		g, "tile.a.c", "tile.a.se", RngService.new(99))
	assert_eq(quote, {
		"schema_version": TravelResolver.TRAVEL_QUOTE_SCHEMA_VERSION,
		"from_id": "tile.a.c",
		"to_id": "tile.a.se",
		"path": ["tile.a.c", "tile.a.e", "tile.a.se"],
		"days_elapsed": 5,
	})
	assert_eq(traveled["path"], quote["path"])
	assert_eq(traveled["days_elapsed"], quote["days_elapsed"])


func test_quote_has_no_rng_argument_and_does_not_touch_world_state() -> void:
	var g := _danger_chain()
	var before: Array = []
	for tile in g.all_tiles():
		before.append((tile as WorldTileState).to_dict())
	var quoted: Dictionary = TravelResolver.quote(g, "tile.a.0", "tile.a.3")
	var after: Array = []
	for tile in g.all_tiles():
		after.append((tile as WorldTileState).to_dict())
	assert_eq(quoted["path"], ["tile.a.0", "tile.a.1", "tile.a.2", "tile.a.3"])
	assert_eq(before, after, "quote 只能读取装配网格，不得改变 tile")


func test_quotes_from_returns_only_the_connected_component_without_errors() -> void:
	var g := WorldGrid.from_tiles([
		_tile("tile.a.0", 0, 0),
		_tile("tile.a.1", 1, 0, {"travel_cost": 3}),
		_tile("tile.a.island", 10, 10),
	])
	var quotes: Dictionary = TravelResolver.quotes_from(g, "tile.a.0")
	var ids: Array = quotes.keys()
	ids.sort()
	assert_eq(ids, ["tile.a.0", "tile.a.1"])
	assert_eq(int((quotes["tile.a.0"] as Dictionary)["days_elapsed"]), 0)
	assert_eq(int((quotes["tile.a.1"] as Dictionary)["days_elapsed"]), 3)


func test_travel_same_tile_is_noop() -> void:
	var g := WorldGrid.from_tiles([_tile("tile.a.0", 0, 0)])
	var rng := RngService.new(1)
	var result: Dictionary = TravelResolver.travel(g, "tile.a.0", "tile.a.0", rng)
	assert_eq(result, {"days_elapsed": 0, "path": ["tile.a.0"], "events": []})
	assert_eq(rng.snapshot_cursors(), {}, "同格 no-op 不得连 world 流都实例化")


# ---------- fail-loud ----------

func test_travel_null_grid_rejected() -> void:
	assert_null(TravelResolver.travel(null, "a", "b", RngService.new(1)))
	assert_push_error("grid 不可为 null")


func test_travel_missing_from_id_rejected() -> void:
	var g := WorldGrid.from_tiles([_tile("tile.a.0", 0, 0)])
	assert_null(TravelResolver.travel(g, "tile.missing", "tile.a.0", RngService.new(1)))
	assert_push_error("起点")


func test_travel_missing_to_id_rejected() -> void:
	var g := WorldGrid.from_tiles([_tile("tile.a.0", 0, 0)])
	assert_null(TravelResolver.travel(g, "tile.a.0", "tile.missing", RngService.new(1)))
	assert_push_error("终点")


func test_travel_unreachable_rejected() -> void:
	var g := WorldGrid.from_tiles([
		_tile("tile.a.0", 0, 0),
		_tile("tile.a.far", 10, 10),
	])
	assert_null(TravelResolver.travel(g, "tile.a.0", "tile.a.far", RngService.new(1)))
	assert_push_error("无可达路径")


# ---------- BFS 固定遍历顺序确定性 ----------

func test_travel_bfs_prefers_east_first_on_tie() -> void:
	var g := WorldGrid.from_tiles([
		_tile("tile.a.c", 5, 5), _tile("tile.a.e", 6, 5),
		_tile("tile.a.s", 5, 6), _tile("tile.a.se", 6, 6),
	])
	var result: Dictionary = TravelResolver.travel(g, "tile.a.c", "tile.a.se", RngService.new(1))
	assert_eq(result["path"], ["tile.a.c", "tile.a.e", "tile.a.se"],
		"等长路径下 BFS 按固定东南西北顺序取先抵达者")


# ---------- travel 事件掷骰 ----------

func test_travel_deterministic_same_seed_same_events() -> void:
	var g := _danger_chain()
	var a: Dictionary = TravelResolver.travel(g, "tile.a.0", "tile.a.3", RngService.new(2026))
	var b: Dictionary = TravelResolver.travel(g, "tile.a.0", "tile.a.3", RngService.new(2026))
	assert_eq(a, b, "同 seed + 同路线应产生同事件序列 + 同耗时")


func test_travel_event_always_triggers_at_max_bandit_activity() -> void:
	var g := WorldGrid.from_tiles([
		_tile("tile.a.0", 0, 0),
		_tile("tile.a.1", 1, 0, {"bandit_activity": 10000, "encounter_tables": ["enc.road_bandits"]}),
	])
	var result: Dictionary = TravelResolver.travel(g, "tile.a.0", "tile.a.1", RngService.new(1))
	assert_eq(result["events"], [{"tile_id": "tile.a.1", "encounter_table": "enc.road_bandits"}])


func test_travel_event_never_triggers_at_zero_bandit_activity() -> void:
	var g := WorldGrid.from_tiles([
		_tile("tile.a.0", 0, 0),
		_tile("tile.a.1", 1, 0, {"bandit_activity": 0, "encounter_tables": ["enc.road_bandits"]}),
	])
	for seed in [1, 2, 3, 42, 2026]:
		var result: Dictionary = TravelResolver.travel(g, "tile.a.0", "tile.a.1", RngService.new(seed))
		assert_eq(result["events"], [], "bandit_activity=0 时任何 seed 都不应触发事件")


func test_travel_empty_encounter_tables_consumes_no_entropy() -> void:
	var g := WorldGrid.from_tiles([
		_tile("tile.a.0", 0, 0),
		_tile("tile.a.1", 1, 0, {"bandit_activity": 10000, "encounter_tables": []}),
	])
	var rng := RngService.new(1)
	var result: Dictionary = TravelResolver.travel(g, "tile.a.0", "tile.a.1", rng)
	assert_not_null(result)
	assert_eq(result["events"], [])
	assert_eq(rng.snapshot_cursors(), {},
		"encounter_tables 为空时不应实例化或消费 world 流")


func test_travel_event_picks_only_declared_tables() -> void:
	var g := WorldGrid.from_tiles([
		_tile("tile.a.0", 0, 0),
		_tile("tile.a.1", 1, 0, {"bandit_activity": 10000, "encounter_tables": ["enc.a", "enc.b", "enc.c"]}),
	])
	for seed in range(20):
		var result: Dictionary = TravelResolver.travel(g, "tile.a.0", "tile.a.1", RngService.new(seed))
		assert_true(result["events"][0]["encounter_table"] in ["enc.a", "enc.b", "enc.c"])


func test_travel_uses_world_stream_not_tile_stream() -> void:
	var g := WorldGrid.from_tiles([
		_tile("tile.a.0", 0, 0),
		_tile("tile.a.1", 1, 0, {"bandit_activity": 5000, "encounter_tables": ["enc.a", "enc.b"]}),
	])
	var svc_a := RngService.new(9)
	for i in 50:
		svc_a.stream("tile").next_int(1, 100)
	var result_a: Dictionary = TravelResolver.travel(g, "tile.a.0", "tile.a.1", svc_a)

	var svc_b := RngService.new(9)
	var result_b: Dictionary = TravelResolver.travel(g, "tile.a.0", "tile.a.1", svc_b)

	assert_eq(result_a, result_b, "消费 tile 流不应影响出行事件（只走 world 流，per-system 隔离）")


# ---------- RngService 跨调用累积游标 ----------

func test_travel_rng_accumulates_across_calls() -> void:
	var g := WorldGrid.from_tiles([
		_tile("tile.a.0", 0, 0),
		_tile("tile.a.1", 1, 0, {"bandit_activity": 1, "encounter_tables": ["enc.a"]}),
	])
	var rng := RngService.new(2026)
	TravelResolver.travel(g, "tile.a.0", "tile.a.1", rng)
	var cursor_after_first := rng.stream("world").cursor()
	TravelResolver.travel(g, "tile.a.0", "tile.a.1", rng)
	var cursor_after_second := rng.stream("world").cursor()
	assert_ne(cursor_after_first, cursor_after_second,
		"连续出行应推进 world 流游标（调用方持有的 RngService 非每次出行重置）")


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(TravelResolver.new() is RefCounted)
