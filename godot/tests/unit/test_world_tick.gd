extends GutTest
## WorldTick 单测（world_tile_lab WT4）。覆盖：
##   1) current_day 每次 tick 恒 +1（target_path/op/value）；
##   2) law_heat 衰减（floor 0、现值 0 跳过不产 delta、**WT6b 时间尺度：town 初值 4000 恰好 40 天清零**）；
##   3) resource_pools 恢复（current_day < respawn_day 才恢复、respawn_day 默认 0 恒不恢复、空池跳过）；
##   4) 多 tile 遍历按 tile_id 字母序（确定性）；
##   5) fail-loud（current_day 缺失或非整数 / world·world.tiles 非 Dictionary / tile 条目非 Dictionary）；
##   6) world/world.tiles 缺失按空世界处理（合法退化，只产 day_advance）；
##   7) 与 core Reducer.apply 的端到端集成（产出的 delta 真能被消费，含点 tile ID target_path 正确解析）；
##   8) 结构约束（RefCounted）。

func _tile_dict(overrides: Dictionary = {}) -> Dictionary:
	var raw: Dictionary = {"id": "tile.a.x", "terrain": "plain", "coords": [0, 0]}
	for k in overrides:
		raw[k] = overrides[k]
	return WorldTileState.from_dict(raw).to_dict()


func _state(tiles: Dictionary, current_day: int = 0) -> Dictionary:
	return {"current_day": current_day, "world": {"tiles": tiles}}


# ---------- current_day 推进 ----------

func test_day_advance_delta_always_present() -> void:
	var deltas: Array = WorldTick.day_tick(_state({}, 5), RngService.new(1))
	assert_eq(deltas.size(), 1, "空世界只产 day_advance 一条")
	var d: WorldDelta = deltas[0]
	assert_eq(d.target_path, "current_day")
	assert_eq(d.op, "set")
	assert_eq(d.value, 6)


# ---------- law_heat 衰减 ----------

func test_law_heat_decays_by_fixed_amount() -> void:
	# 变异钉：LAW_HEAT_DECAY_PER_DAY 100→500（WT6b 明确拒掉的那个速率）→ 期望 1900、实得 1500 → 本条红。
	#         旧写法 `== 2000 - WorldTick.LAW_HEAT_DECAY_PER_DAY` 是自证：两边同时随 K 变，
	#         实测该常量在 K ∈ [2, 1252] 全区间存活，500 稳落其中（全仓 1980 测 0 红）。
	var tiles := {"tile.a.x": _tile_dict({"law_heat": 2000})}
	var deltas: Array = WorldTick.day_tick(_state(tiles), RngService.new(1))
	var law_delta: WorldDelta = _find(deltas, "world.tiles./tile.a.x/.law_heat")
	assert_not_null(law_delta)
	assert_eq(law_delta.op, "set")
	assert_eq(law_delta.value, 1900, "WT6b 定案：每天固定衰减 100（1% 热度 = 1 旬），2000 → 1900")


## WT6b 时间尺度——**这条才是那次定案真正买下的东西**：不是「衰减了某个正数」，而是「多久清零」。
## town 的 law_heat 初值 4000（WT5 seed 区间上界）须**恰好 40 天**清零 ≈ 4 旬，严重程度与持续时长挂钩；
## 报告见 reports/wt6b_law_heat_tuning.md。走真实 day_tick → Reducer.apply 逐日推进，读落账后的 state 终值。
# 变异钉：LAW_HEAT_DECAY_PER_DAY 100→500 → 第 8 天末就已清零（WT6b 记的正是「town 最高值仅 8 天即清零、
#         与执法热度应有的跨旬持续性不符」）→ 第 8 天与第 39 天两条断言双红。
#         K 只要不是 100，「第 39 天余 100 且第 40 天恰好 0」这对断言就不可能同时成立 —— 该常量的存活区间
#         被这条从 [2, 1252] 收到 {100}。
func test_law_heat_town_initial_takes_forty_days_to_clear() -> void:
	var cur: Dictionary = _state({"tile.a.x": _tile_dict({"law_heat": 4000})}, 0)
	cur = _run_days(cur, 8)
	assert_eq(_law_heat_of(cur), 3200, "第 8 天末仍有 32% —— WT6b 拒掉的 500/天在这一天就已把 town 清零")
	cur = _run_days(cur, 31)
	assert_eq(_law_heat_of(cur), 100, "第 39 天末只剩 1%，尚未清零")
	cur = _run_days(cur, 1)
	assert_eq(_law_heat_of(cur), 0, "第 40 天末恰好清零：4000 / 100 = 40 天 ≈ 4 旬")


func test_law_heat_decay_floors_at_zero() -> void:
	# 99 = LAW_HEAT_DECAY_PER_DAY - 1 的字面量形（同上，不让 fixture 也随被测常量漂移：
	# 旧写法在 K 变大时依旧构造出「不足一天衰减量」的现值，floor 分支永远进得去，变异照样绿）。
	var tiles := {"tile.a.x": _tile_dict({"law_heat": 99})}
	var deltas: Array = WorldTick.day_tick(_state(tiles), RngService.new(1))
	var law_delta: WorldDelta = _find(deltas, "world.tiles./tile.a.x/.law_heat")
	assert_not_null(law_delta)
	assert_eq(law_delta.value, 0, "衰减量 > 现值应 floor 于 0，非负")


func test_law_heat_already_zero_produces_no_delta() -> void:
	var tiles := {"tile.a.x": _tile_dict({"law_heat": 0})}
	var deltas: Array = WorldTick.day_tick(_state(tiles), RngService.new(1))
	assert_null(_find(deltas, "world.tiles./tile.a.x/.law_heat"), "现值已 0 不应产空转 delta")


# ---------- resource_pools 恢复 ----------

func test_resource_pools_regen_when_before_respawn_day() -> void:
	var tiles := {"tile.a.x": _tile_dict({
		"resource_pools": {"herb": 40, "wood": 55}, "resource_capacity": {"herb": 41, "wood": 56}, "respawn_day": 10,
	})}
	var deltas: Array = WorldTick.day_tick(_state(tiles, 3), RngService.new(1))
	var herb_delta: WorldDelta = _find(deltas, "world.tiles./tile.a.x/.resource_pools.herb")
	var wood_delta: WorldDelta = _find(deltas, "world.tiles./tile.a.x/.resource_pools.wood")
	assert_not_null(herb_delta)
	assert_not_null(wood_delta)
	assert_eq(herb_delta.op, "set")
	# 变异钉（同 #9 形状，本棒顺带补齐）：RESOURCE_REGEN_PER_DAY 1→0 → 资源永不恢复（采完即死地图），
	#         旧写法 `== WorldTick.RESOURCE_REGEN_PER_DAY` 退化成 0 == 0 全绿；钉字面量 1 → 红。
	assert_eq(herb_delta.value, 41, "每天每 commodity +1，set 终值受上限约束")


func test_resource_pools_no_regen_once_respawn_day_reached() -> void:
	var tiles := {"tile.a.x": _tile_dict({
		"resource_pools": {"herb": 40}, "resource_capacity": {"herb": 41}, "respawn_day": 10,
	})}
	var deltas: Array = WorldTick.day_tick(_state(tiles, 10), RngService.new(1))
	assert_null(_find(deltas, "world.tiles./tile.a.x/.resource_pools.herb"), "current_day >= respawn_day 不再恢复")


func test_resource_pools_default_respawn_day_never_regens() -> void:
	var tiles := {"tile.a.x": _tile_dict({"resource_pools": {"herb": 40}})}
	var deltas: Array = WorldTick.day_tick(_state(tiles, 0), RngService.new(1))
	assert_null(_find(deltas, "world.tiles./tile.a.x/.resource_pools.herb"), "respawn_day 默认 0 恒不满足 current_day < respawn_day")


func test_empty_resource_pools_produces_no_regen_delta() -> void:
	var tiles := {"tile.a.x": _tile_dict({"respawn_day": 99})}
	var deltas: Array = WorldTick.day_tick(_state(tiles, 0), RngService.new(1))
	for d in deltas:
		assert_false((d as WorldDelta).target_path.contains("resource_pools"), "空池无值可长，不应产 delta")


func test_at_capacity_and_explicit_empty_capacity_consume_no_rng_and_emit_no_regen() -> void:
	var tiles := {
		"tile.a.at_cap": _tile_dict({"id": "tile.a.at_cap", "resource_pools": {"herb": 4}, "resource_capacity": {"herb": 4}, "respawn_day": 9}),
		"tile.a.legacy": _tile_dict({"id": "tile.a.legacy", "resource_pools": {"wood": 0}, "resource_capacity": {}, "respawn_day": 9}),
	}
	var rng := RngService.new(41)
	var before: Dictionary = rng.snapshot_cursors()
	var deltas: Array = WorldTick.day_tick(_state(tiles, 3), rng)
	assert_eq(rng.snapshot_cursors(), before, "resource regeneration is deterministic and must consume no named cursor")
	for d in deltas:
		assert_false((d as WorldDelta).target_path.contains("resource_pools"), "at-cap and explicit-empty-capacity tiles emit no regen delta")


func test_invalid_tile_rejects_whole_batch_before_any_partial_delta_and_consumes_no_rng() -> void:
	var tiles := {
		"tile.a.good": _tile_dict({"id": "tile.a.good", "resource_pools": {"herb": 1}, "resource_capacity": {"herb": 2}, "respawn_day": 9}),
		"tile.z.bad": {"id": "tile.z.bad", "law_heat": 0, "respawn_day": 9, "resource_pools": {"wood": 2}, "resource_capacity": {"herb": 2}},
	}
	var rng := RngService.new(41)
	var before: Dictionary = rng.snapshot_cursors()
	assert_null(WorldTick.day_tick(_state(tiles, 3), rng), "a later invalid tile must fail closed, not return good-tile deltas")
	assert_push_error("resource_capacity")
	assert_eq(rng.snapshot_cursors(), before, "rejected batches must consume no cursor")


func test_resource_regen_output_is_sorted_by_tile_then_commodity() -> void:
	var tiles := {
		"tile.z.x": _tile_dict({"id": "tile.z.x", "resource_pools": {"wood": 0, "herb": 0}, "resource_capacity": {"wood": 1, "herb": 1}, "respawn_day": 9}),
		"tile.a.x": _tile_dict({"id": "tile.a.x", "resource_pools": {"wood": 0, "herb": 0}, "resource_capacity": {"wood": 1, "herb": 1}, "respawn_day": 9}),
	}
	var paths: Array = []
	for d in WorldTick.day_tick(_state(tiles, 3), RngService.new(1)):
		if (d as WorldDelta).target_path.contains("resource_pools"):
			paths.append((d as WorldDelta).target_path)
	assert_eq(paths, [
		"world.tiles./tile.a.x/.resource_pools.herb", "world.tiles./tile.a.x/.resource_pools.wood",
		"world.tiles./tile.z.x/.resource_pools.herb", "world.tiles./tile.z.x/.resource_pools.wood",
	], "resource output must be lexical by tile id then commodity")


# ---------- 多 tile 确定性遍历 ----------

func test_multi_tile_deltas_ordered_by_tile_id() -> void:
	var tiles := {
		"tile.a.z": _tile_dict({"law_heat": 1000}),
		"tile.a.a": _tile_dict({"law_heat": 1000}),
	}
	var deltas: Array = WorldTick.day_tick(_state(tiles), RngService.new(1))
	var law_paths: Array = []
	for d in deltas:
		if (d as WorldDelta).target_path.ends_with("law_heat"):
			law_paths.append((d as WorldDelta).target_path)
	assert_eq(law_paths, ["world.tiles./tile.a.a/.law_heat", "world.tiles./tile.a.z/.law_heat"],
		"tile 遍历按 id 字母序，非插入序")


# ---------- world/world.tiles 缺失按空世界处理 ----------

func test_missing_world_key_treated_as_empty() -> void:
	var deltas: Array = WorldTick.day_tick({"current_day": 0}, RngService.new(1))
	assert_eq(deltas.size(), 1, "缺 world 键按空世界处理，只产 day_advance")


func test_missing_tiles_key_treated_as_empty() -> void:
	var deltas: Array = WorldTick.day_tick({"current_day": 0, "world": {}}, RngService.new(1))
	assert_eq(deltas.size(), 1, "缺 world.tiles 键按空世界处理，只产 day_advance")


# ---------- fail-loud ----------

func test_missing_current_day_rejected() -> void:
	assert_null(WorldTick.day_tick({"world": {"tiles": {}}}, RngService.new(1)))
	assert_push_error("current_day 必须是整数")


func test_non_int_current_day_rejected() -> void:
	assert_null(WorldTick.day_tick({"current_day": "12"}, RngService.new(1)))
	assert_push_error("current_day 必须是整数")


func test_non_dictionary_world_rejected() -> void:
	assert_null(WorldTick.day_tick({"current_day": 0, "world": []}, RngService.new(1)))
	assert_push_error("state.world 必须是 Dictionary")


func test_non_dictionary_tiles_rejected() -> void:
	assert_null(WorldTick.day_tick({"current_day": 0, "world": {"tiles": []}}, RngService.new(1)))
	assert_push_error("state.world.tiles 必须是 Dictionary")


func test_non_dictionary_tile_entry_rejected() -> void:
	var state: Dictionary = {"current_day": 0, "world": {"tiles": {"tile.a.x": "not_a_dict"}}}
	assert_null(WorldTick.day_tick(state, RngService.new(1)))
	assert_push_error("必须是 Dictionary")


# ---------- Reducer 端到端集成 ----------

func test_deltas_apply_cleanly_via_reducer() -> void:
	var tiles := {"tile.qinghe.bamboo_road": _tile_dict({
		"id": "tile.qinghe.bamboo_road", "law_heat": 2000,
		"resource_pools": {"herb": 40}, "resource_capacity": {"herb": 41}, "respawn_day": 10,
	})}
	var state := _state(tiles, 3)
	var deltas: Array = WorldTick.day_tick(state, RngService.new(1))
	var new_state: Variant = Reducer.apply(state, deltas)
	assert_not_null(new_state)
	assert_eq(new_state["current_day"], 4)
	var tile: Dictionary = new_state["world"]["tiles"]["tile.qinghe.bamboo_road"]
	# 变异钉：落账后的终值也钉字面量（衰减 100 / 恢复 1）——delta 侧与 Reducer 侧同时自证时，
	#         两边会一起随常量漂移，整条端到端链在 K 任意变化下恒绿。
	assert_eq(tile["law_heat"], 1900, "落账后：2000 − 100")
	assert_eq(tile["resource_pools"]["herb"], 41, "落账后：40 + 1")
	# 原 state 不变（Reducer.apply 深拷贝，不 mutate 原件——ADR-0002 #1）。
	assert_eq(state["current_day"], 3)
	assert_eq(state["world"]["tiles"]["tile.qinghe.bamboo_road"]["law_heat"], 2000)


# ---------- 结构约束 ----------

func test_is_refcounted_not_node() -> void:
	assert_true(WorldTick.new() is RefCounted)


# ---------- 测试内助手 ----------

func _find(deltas: Array, target_path: String) -> Variant:
	for d in deltas:
		if (d as WorldDelta).target_path == target_path:
			return d
	return null


## 逐日跑真实 day_tick → Reducer.apply（不手改 state），返回 N 天之后的新 state。
## 只在出事那天记一条断言（happy path 零断言噪音，红时带天号）。
func _run_days(cur: Dictionary, days: int) -> Dictionary:
	for i in days:
		var deltas: Variant = WorldTick.day_tick(cur, RngService.new(1))
		if deltas == null:
			assert_not_null(deltas, "第 %d 天 day_tick 须成功" % (i + 1))
			return cur
		var nxt: Variant = Reducer.apply(cur, deltas)
		if nxt == null:
			assert_not_null(nxt, "第 %d 天 Reducer 须干净施加 WorldTick delta" % (i + 1))
			return cur
		cur = nxt
	return cur


func _law_heat_of(state: Dictionary) -> Variant:
	return state["world"]["tiles"]["tile.a.x"]["law_heat"]
