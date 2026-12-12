extends SceneTree
## `--world-resource-audit`：world_tile_lab 资源恢复语义的只读 headless 审计器。
##
## 本文件只编排既有 `WorldTick.day_tick -> Reducer.apply`，不修改规则、内容或 canonical state 形状：
##   1) 对 `data/tiles/*.json` 的七张 authored tile，从同一 day-0 state 独立推进 0/30/60/120 天，
##      输出全局与逐 tile 的 `resource_pools` 总量；
##   2) 用一张 synthetic tile 隔离 `respawn_day` 边界，在截止日前/截止日/截止日后经 Reducer 注入同量
##      drain，再逐日记录 WorldTick 实际恢复量。synthetic state 不写回内容目录或存档。
##
## 输出 JSON 刻意不含 generated_at/elapsed_ms/绝对输入路径等非确定字段；同一代码与内容会完整跑两遍，
## audit payload 不逐位相同即 fail-loud 且不写盘。runner 继承 SceneTree 仅为 `godot -s` CLI 生命周期，
## 不创建 Node、场景或 UI。
##
## 跑法：
##   godot --headless --path godot -s res://labs/world_tile_lab/sim/world_resource_audit_runner.gd -- \
##     --world-resource-audit --out <abs.json>

const TILES_DIR: String = "res://labs/world_tile_lab/data/tiles/"
const EXPECTED_AUTHORED_TILE_COUNT: int = 7
const AUDIT_SEED: int = 1
const HORIZONS: Array = [0, 30, 60, 120]
const INT64_MAX_VALUE: int = 9223372036854775807

const SYNTH_TILE_ID: String = "tile.audit.resource_pool"
const SYNTH_COMMODITY_ID: String = "audit_commodity"
const SYNTH_AUTHORED_STOCK: int = 10
const SYNTH_DRAIN_UNITS: int = 4
const SYNTH_RESPAWN_DAY: int = 3
const SYNTH_OBSERVATION_END_DAY: int = 5

const SYNTH_CASES: Array = [
	{"case_id": "control_no_drain_from_day_0", "start_day": 0, "drain_units": 0},
	{"case_id": "drain_at_day_0_before_deadline", "start_day": 0, "drain_units": SYNTH_DRAIN_UNITS},
	{"case_id": "drain_at_day_2_last_tick_before_deadline", "start_day": 2, "drain_units": SYNTH_DRAIN_UNITS},
	{"case_id": "drain_at_day_3_deadline", "start_day": 3, "drain_units": SYNTH_DRAIN_UNITS},
	{"case_id": "drain_at_day_4_after_deadline", "start_day": 4, "drain_units": SYNTH_DRAIN_UNITS},
]


func _initialize() -> void:
	var args: Dictionary = _parse_args(OS.get_cmdline_user_args())
	if not String(args.get("error", "")).is_empty():
		_print_usage(String(args["error"]))
		quit(2)
		return
	if bool(args.get("help", false)):
		_print_usage("")
		quit(0)
		return

	var loaded: Variant = load_authored_tiles()
	if loaded == null:
		_fail("加载 authored tile 失败（见上方 push_error）")
		return
	var tiles: Array = loaded as Array
	if tiles.size() != EXPECTED_AUTHORED_TILE_COUNT:
		_fail("审计范围要求恰好 %d 张 authored tile，实际 %d；内容规模变化后须显式复核本审计范围" % [
			EXPECTED_AUTHORED_TILE_COUNT, tiles.size()])
		return

	var audit1: Variant = collect_audit(tiles)
	if audit1 == null:
		_fail("首次审计失败（见上方 push_error）")
		return
	var audit2: Variant = collect_audit(tiles)
	if audit2 == null:
		_fail("确定性复跑失败（首次成功、第二次失败）")
		return
	if audit1 != audit2:
		push_error("WorldResourceAuditRunner: 同一内容的两次 audit payload 不一致")
		_fail("确定性破坏；不写出非确定报告")
		return

	var payload: Dictionary = audit1 as Dictionary
	var out_doc: Dictionary = {
		"schema_version": 1,
		"audit_id": "world_resource_semantics_v1",
		"rule_constants": {
			"resource_regen_per_day": WorldTick.RESOURCE_REGEN_PER_DAY,
			"authored_horizons": HORIZONS.duplicate(),
		},
		"authored": payload["authored"],
		"synthetic_deadline_matrix": payload["synthetic_deadline_matrix"],
		"determinism": {
			"rerun_identical": true,
			"world_seed": AUDIT_SEED,
		},
	}

	var out_path: String = String(args["out"])
	if not _write_json(out_path, out_doc):
		_fail("无法写入 JSON（见上方 push_error）")
		return

	_print_summary(out_doc, out_path)
	quit(0)


# ---------- 完整 audit（无非确定字段，可直接逐位比较） ----------

## Public static API for headless tests and other lab-local audit tooling.
## It does not require constructing this SceneTree CLI wrapper.
static func collect_audit(tiles: Array) -> Variant:
	var authored: Variant = _audit_authored_horizons(tiles)
	if authored == null:
		return null
	var synthetic: Variant = audit_synthetic_deadline_matrix()
	if synthetic == null:
		return null
	return {
		"authored": authored,
		"synthetic_deadline_matrix": synthetic,
	}


## 七张 authored tile 各 horizon 都从同一 day-0 state 起跑，避免前一个 horizon 污染下一个样本。
static func _audit_authored_horizons(tiles: Array) -> Variant:
	var initial: Variant = _build_initial_state(tiles)
	if initial == null:
		return null
	var initial_state: Dictionary = initial as Dictionary
	var baseline: Variant = _resource_snapshot(initial_state, {})
	if baseline == null:
		return null
	var baseline_d: Dictionary = baseline as Dictionary
	var baseline_totals: Dictionary = baseline_d["totals_by_tile"]

	var samples: Array = []
	for horizon in HORIZONS:
		var run: Variant = run_ticks(initial_state, horizon)
		if run == null:
			push_error("WorldResourceAuditRunner: authored horizon %d 天推进失败" % horizon)
			return null
		var run_d: Dictionary = run as Dictionary
		var snapshot: Variant = _resource_snapshot(run_d["final_state"], baseline_totals)
		if snapshot == null:
			return null
		var snap_d: Dictionary = snapshot as Dictionary
		samples.append({
			"horizon_days": horizon,
			"current_day": int((run_d["final_state"] as Dictionary)["current_day"]),
			"state_hash": run_d["state_hash"],
			"rng_cursors": run_d["rng_cursors"],
			"total_resource_units": snap_d["total_resource_units"],
			"delta_from_day_0": int(snap_d["total_resource_units"]) - int(baseline_d["total_resource_units"]),
			"by_tile": snap_d["by_tile"],
		})

	var tile_ids: Array = []
	var regen_window_tile_count: int = 0
	for value in tiles:
		# _build_initial_state already rejects non-WorldTileState elements. Keep
		# this guard explicit so the public API never turns malformed input into
		# a nullable typed cast followed by a property access.
		if not (value is WorldTileState):
			push_error("WorldResourceAuditRunner._audit_authored_horizons: 非 WorldTileState 元素 %s" % [value])
			return null
		var authored_tile: WorldTileState = value
		tile_ids.append(authored_tile.id)
		if int(initial_state["current_day"]) < authored_tile.respawn_day:
			regen_window_tile_count += 1
	tile_ids.sort()
	return {
		"tile_count": tile_ids.size(),
		"tile_ids": tile_ids,
		"regen_window_tile_count": regen_window_tile_count,
		"no_regen_window_tile_count": tile_ids.size() - regen_window_tile_count,
		"initial_total_resource_units": baseline_d["total_resource_units"],
		"samples": samples,
	}


## Synthetic matrix 的每一行都从 authored_stock=10 独立起跑；drain 经 WorldDelta -> Reducer 注入，
## 随后逐 tick 记录 `current_day < respawn_day` 规则实际产生的恢复量。
## Public static API: deadline-focused synthetic fixture, independent of authored JSON.
static func audit_synthetic_deadline_matrix() -> Variant:
	var cases: Array = []
	for spec in SYNTH_CASES:
		var row: Variant = _run_synthetic_case(spec)
		if row == null:
			return null
		cases.append(row)
	return {
		"tile_id": SYNTH_TILE_ID,
		"commodity_id": SYNTH_COMMODITY_ID,
		"authored_stock": SYNTH_AUTHORED_STOCK,
		"standard_drain_units": SYNTH_DRAIN_UNITS,
		"respawn_day": SYNTH_RESPAWN_DAY,
		"observation_end_day": SYNTH_OBSERVATION_END_DAY,
		"cases": cases,
	}


static func _run_synthetic_case(spec: Dictionary) -> Variant:
	var case_id: String = String(spec.get("case_id", ""))
	var start_day_v: Variant = spec.get("start_day", null)
	var drain_v: Variant = spec.get("drain_units", null)
	if case_id.is_empty() or typeof(start_day_v) != TYPE_INT or typeof(drain_v) != TYPE_INT:
		push_error("WorldResourceAuditRunner: synthetic case 形状非法：%s" % [spec])
		return null
	var start_day: int = start_day_v
	var drain_units: int = drain_v
	if start_day < 0 or start_day > SYNTH_OBSERVATION_END_DAY:
		push_error("WorldResourceAuditRunner: synthetic case '%s' start_day=%d 越界" % [case_id, start_day])
		return null
	if drain_units < 0 or drain_units > SYNTH_AUTHORED_STOCK:
		push_error("WorldResourceAuditRunner: synthetic case '%s' drain_units=%d 越界" % [case_id, drain_units])
		return null

	var state: Dictionary = _synthetic_state(start_day)
	if drain_units > 0:
		# Audit-only fixture injection. The fixed stock=10 and drain=4 keep the
		# synthetic state within WorldTileState's non-negative pool constraint.
		var drain_delta := WorldDelta.from_dict({
			"target_path": WorldDelta.join_segments([
				"world", "tiles", SYNTH_TILE_ID, "resource_pools", SYNTH_COMMODITY_ID]),
			"op": "add",
			"value": -drain_units,
			"source_system": "world_resource_audit",
			"reason": "synthetic_resource_drain",
		})
		if drain_delta == null:
			push_error("WorldResourceAuditRunner: synthetic drain delta 构造失败（case=%s）" % case_id)
			return null
		var drained: Variant = Reducer.apply(state, [drain_delta])
		if drained == null:
			push_error("WorldResourceAuditRunner: synthetic drain Reducer.apply 失败（case=%s）" % case_id)
			return null
		state = drained as Dictionary

	var stock_after_drain: Variant = _synthetic_stock(state)
	if stock_after_drain == null:
		return null
	var timeline: Array = []
	var rng := RngService.new(AUDIT_SEED)
	while int(state["current_day"]) < SYNTH_OBSERVATION_END_DAY:
		var day_before: int = int(state["current_day"])
		var before_v: Variant = _synthetic_stock(state)
		if before_v == null:
			return null
		var before: int = before_v
		var deltas: Variant = WorldTick.day_tick(state, rng)
		if typeof(deltas) != TYPE_ARRAY:
			push_error("WorldResourceAuditRunner: WorldTick synthetic case '%s' day=%d 返回非 Array" % [case_id, day_before])
			return null
		var next: Variant = Reducer.apply(state, deltas as Array)
		if next == null:
			push_error("WorldResourceAuditRunner: Reducer synthetic case '%s' day=%d 失败" % [case_id, day_before])
			return null
		state = next as Dictionary
		var after_v: Variant = _synthetic_stock(state)
		if after_v == null:
			return null
		var after: int = after_v
		timeline.append({
			"day_before_tick": day_before,
			"day_after_tick": int(state["current_day"]),
			"stock_before_tick": before,
			"stock_after_tick": after,
			"regenerated_units": after - before,
		})

	var final_stock_v: Variant = _synthetic_stock(state)
	if final_stock_v == null:
		return null
	var final_stock: int = final_stock_v
	var deadline_relation: String = "before"
	if start_day == SYNTH_RESPAWN_DAY:
		deadline_relation = "at"
	elif start_day > SYNTH_RESPAWN_DAY:
		deadline_relation = "after"
	return {
		"case_id": case_id,
		"start_day": start_day,
		"deadline_relation": deadline_relation,
		"drain_units": drain_units,
		"stock_after_drain": stock_after_drain,
		"timeline": timeline,
		"total_regenerated_units": final_stock - int(stock_after_drain),
		"final_stock": final_stock,
		"delta_from_authored_stock": final_stock - SYNTH_AUTHORED_STOCK,
		"final_state_hash": StateHash.of(state),
		"rng_cursors": rng.snapshot_cursors(),
	}


# ---------- WorldTick / Reducer 执行与资源投影 ----------

## Public static API: advance a canonical state exclusively through
## WorldTick.day_tick -> Reducer.apply, without constructing a SceneTree.
static func run_ticks(initial_state: Dictionary, days: int) -> Variant:
	if days < 0:
		push_error("WorldResourceAuditRunner.run_ticks: days 必须 >=0，得到 %d" % days)
		return null
	if StateHash.of(initial_state).is_empty():
		push_error("WorldResourceAuditRunner.run_ticks: initial_state 非 canonical")
		return null
	var state: Dictionary = initial_state.duplicate(true)
	var rng := RngService.new(AUDIT_SEED)
	for i in days:
		var deltas: Variant = WorldTick.day_tick(state, rng)
		if typeof(deltas) != TYPE_ARRAY:
			push_error("WorldResourceAuditRunner.run_ticks: 第 %d tick 返回非 Array" % i)
			return null
		var next: Variant = Reducer.apply(state, deltas as Array)
		if next == null:
			push_error("WorldResourceAuditRunner.run_ticks: 第 %d tick Reducer.apply 失败" % i)
			return null
		state = next as Dictionary
	var hash: String = StateHash.of(state)
	if hash.is_empty():
		push_error("WorldResourceAuditRunner.run_ticks: final state 非 canonical")
		return null
	return {
		"final_state": state,
		"state_hash": hash,
		"rng_cursors": rng.snapshot_cursors(),
	}


## 输出稳定的逐 tile 数组（不是依赖 JSON object key order 的 map），并携带 audit-only baseline delta。
static func _resource_snapshot(state: Dictionary, baseline_totals: Dictionary) -> Variant:
	var world: Variant = state.get("world", null)
	var tiles_v: Variant = (world as Dictionary).get("tiles", null) if typeof(world) == TYPE_DICTIONARY else null
	if typeof(tiles_v) != TYPE_DICTIONARY:
		push_error("WorldResourceAuditRunner._resource_snapshot: state.world.tiles 必须是 Dictionary")
		return null
	var tiles: Dictionary = tiles_v as Dictionary
	var ids: Array = tiles.keys()
	ids.sort()
	var by_tile: Array = []
	var totals_by_tile: Dictionary = {}
	var grand_total: int = 0
	for tile_id_v in ids:
		var tile_id: String = String(tile_id_v)
		var tile_v: Variant = tiles[tile_id_v]
		if typeof(tile_id_v) != TYPE_STRING or tile_id.is_empty() or typeof(tile_v) != TYPE_DICTIONARY:
			push_error("WorldResourceAuditRunner._resource_snapshot: tile id/shape 非法：%s" % [tile_id_v])
			return null
		var tile: Dictionary = tile_v as Dictionary
		var respawn_day_v: Variant = tile.get("respawn_day", 0)
		if typeof(respawn_day_v) != TYPE_INT or int(respawn_day_v) < 0:
			push_error("WorldResourceAuditRunner._resource_snapshot: tile '%s'.respawn_day 必须是非负整数" % tile_id)
			return null
		var pools_v: Variant = tile.get("resource_pools", null)
		if typeof(pools_v) != TYPE_DICTIONARY:
			push_error("WorldResourceAuditRunner._resource_snapshot: tile '%s'.resource_pools 非 Dictionary" % tile_id)
			return null
		var canonical_pools: Variant = _canonical_nonnegative_int_map(pools_v as Dictionary, tile_id)
		if canonical_pools == null:
			return null
		var pool_total_v: Variant = _sum_nonnegative_int_map(canonical_pools as Dictionary, tile_id)
		if pool_total_v == null:
			return null
		var pool_total: int = pool_total_v
		if grand_total > INT64_MAX_VALUE - pool_total:
			push_error("WorldResourceAuditRunner._resource_snapshot: 全局资源总量 int64 溢出")
			return null
		grand_total += pool_total
		totals_by_tile[tile_id] = pool_total
		var baseline: int = int(baseline_totals.get(tile_id, pool_total))
		by_tile.append({
			"tile_id": tile_id,
			"respawn_day": int(respawn_day_v),
			"resource_total": pool_total,
			"delta_from_day_0": pool_total - baseline,
			"resource_pools": canonical_pools,
		})
	return {
		"total_resource_units": grand_total,
		"totals_by_tile": totals_by_tile,
		"by_tile": by_tile,
	}


static func _canonical_nonnegative_int_map(raw: Dictionary, context: String) -> Variant:
	var keys: Array = raw.keys()
	for key_v in keys:
		if typeof(key_v) != TYPE_STRING or String(key_v).is_empty():
			push_error("WorldResourceAuditRunner: '%s' resource_pools 含非法键 %s" % [
				context, key_v])
			return null
	keys.sort()
	var out: Dictionary = {}
	for key_v in keys:
		var value: Variant = raw[key_v]
		if typeof(value) != TYPE_INT or int(value) < 0:
			push_error("WorldResourceAuditRunner: '%s' resource_pools 含非法值 %s=%s" % [
				context, key_v, value])
			return null
		out[String(key_v)] = int(value)
	return out


static func _sum_nonnegative_int_map(values: Dictionary, context: String) -> Variant:
	var total: int = 0
	for key in values:
		var amount: int = int(values[key])
		if amount > INT64_MAX_VALUE - total:
			push_error("WorldResourceAuditRunner: '%s' resource total int64 溢出" % context)
			return null
		total += amount
	return total


static func _synthetic_state(current_day: int) -> Dictionary:
	return {
		"current_day": current_day,
		"world": {"tiles": {
			SYNTH_TILE_ID: {
				"law_heat": 0,
				"resource_pools": {SYNTH_COMMODITY_ID: SYNTH_AUTHORED_STOCK},
				"resource_capacity": {SYNTH_COMMODITY_ID: SYNTH_AUTHORED_STOCK},
				"respawn_day": SYNTH_RESPAWN_DAY,
			},
		}},
	}


static func _synthetic_stock(state: Dictionary) -> Variant:
	var world: Variant = state.get("world", null)
	var tiles: Variant = (world as Dictionary).get("tiles", null) if typeof(world) == TYPE_DICTIONARY else null
	var tile: Variant = (tiles as Dictionary).get(SYNTH_TILE_ID, null) if typeof(tiles) == TYPE_DICTIONARY else null
	var pools: Variant = (tile as Dictionary).get("resource_pools", null) if typeof(tile) == TYPE_DICTIONARY else null
	var stock: Variant = (pools as Dictionary).get(SYNTH_COMMODITY_ID, null) if typeof(pools) == TYPE_DICTIONARY else null
	if typeof(stock) != TYPE_INT or int(stock) < 0:
		push_error("WorldResourceAuditRunner: synthetic stock 路径缺失或非法，得到 %s" % [stock])
		return null
	return int(stock)


# ---------- authored 内容加载 / state 装配 ----------

## Public static loader for callers that need the same deterministic authored
## scope as the CLI before invoking collect_audit().
static func load_authored_tiles() -> Variant:
	var dir := DirAccess.open(TILES_DIR)
	if dir == null:
		push_error("WorldResourceAuditRunner.load_authored_tiles: 无法打开 %s（DirAccess 错误 %d）" % [
			TILES_DIR, DirAccess.get_open_error()])
		return null
	var filenames: Array = []
	for filename in dir.get_files():
		if filename.ends_with(".json"):
			filenames.append(filename)
	filenames.sort()
	var tiles: Array = []
	var ids: Dictionary = {}
	for filename in filenames:
		var tile := WorldTileState.from_json_string(FileAccess.get_file_as_string(TILES_DIR + filename))
		if tile == null:
			push_error("WorldResourceAuditRunner.load_authored_tiles: '%s' 加载失败" % filename)
			return null
		if ids.has(tile.id):
			push_error("WorldResourceAuditRunner.load_authored_tiles: 重复 tile id '%s'" % tile.id)
			return null
		ids[tile.id] = true
		tiles.append(tile)
	return tiles


static func _build_initial_state(tiles: Array) -> Variant:
	var tile_states: Dictionary = {}
	for value in tiles:
		if not (value is WorldTileState):
			push_error("WorldResourceAuditRunner._build_initial_state: 非 WorldTileState 元素 %s" % [value])
			return null
		var tile: WorldTileState = value
		if tile_states.has(tile.id):
			push_error("WorldResourceAuditRunner._build_initial_state: 重复 tile id '%s'" % tile.id)
			return null
		tile_states[tile.id] = tile.to_dict()
	var state: Dictionary = {"current_day": 0, "world": {"tiles": tile_states}}
	if StateHash.of(state).is_empty():
		push_error("WorldResourceAuditRunner._build_initial_state: authored state 非 canonical")
		return null
	return state


# ---------- CLI / 写盘 ----------

func _parse_args(argv: Array) -> Dictionary:
	var out: Dictionary = {
		"world_resource_audit": false,
		"out": "",
		"help": false,
		"error": "",
	}
	var i: int = 0
	while i < argv.size():
		var arg: String = String(argv[i])
		match arg:
			"--world-resource-audit":
				out["world_resource_audit"] = true
				i += 1
			"--out":
				if i + 1 >= argv.size():
					out["error"] = "--out 缺参数值"
					return out
				out["out"] = String(argv[i + 1])
				i += 2
			"--help", "-h":
				out["help"] = true
				i += 1
			_:
				out["error"] = "未知参数 '%s'" % arg
				return out
	if not bool(out["help"]):
		if not bool(out["world_resource_audit"]):
			out["error"] = "缺 --world-resource-audit"
		elif String(out["out"]).is_empty():
			out["error"] = "缺 --out <abs.json>"
		elif not String(out["out"]).is_absolute_path():
			out["error"] = "--out 必须是绝对路径，得到 '%s'" % String(out["out"])
		elif String(out["out"]).get_extension().to_lower() != "json":
			out["error"] = "--out 必须以 .json 结尾，得到 '%s'" % String(out["out"])
	return out


func _write_json(path: String, document: Dictionary) -> bool:
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		push_error("WorldResourceAuditRunner: 无法写入 %s（FileAccess 错误 %d）" % [
			path, FileAccess.get_open_error()])
		return false
	file.store_string(JSON.stringify(document, "\t") + "\n")
	file.close()
	return true


func _fail(message: String) -> void:
	push_error("WorldResourceAuditRunner: " + message)
	print("[world-resource-audit] 失败：", message)
	quit(1)


func _print_summary(document: Dictionary, out_path: String) -> void:
	var authored: Dictionary = document["authored"]
	print("=== world_tile_lab --world-resource-audit ===")
	print("authored tiles : %d" % int(authored["tile_count"]))
	for sample in (authored["samples"] as Array):
		var row: Dictionary = sample
		print("day %3d        : total=%d delta=%+d" % [
			int(row["horizon_days"]), int(row["total_resource_units"]), int(row["delta_from_day_0"])])
	print("synthetic cases: %d" % ((document["synthetic_deadline_matrix"] as Dictionary)["cases"] as Array).size())
	print("determinism    : rerun identical")
	print("JSON           : ", out_path)


func _print_usage(error: String) -> void:
	if not error.is_empty():
		print("[world-resource-audit] 参数错误：", error)
	print("用法：godot --headless --path godot -s res://labs/world_tile_lab/sim/world_resource_audit_runner.gd -- \\")
	print("        --world-resource-audit --out <abs.json>")
	print("  --world-resource-audit  显式声明资源语义审计模式")
	print("  --out                   deterministic JSON 的绝对输出路径")
