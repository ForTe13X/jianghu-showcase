extends SceneTree
## `--worldsim` 确定性 harness CLI（world_tile_lab WT6，对标 combat_lab `sim_runner.gd` + core `ReplayHarness`）。
## 非 sim core、非测试——一次性 headless 编排器，同 combat sim_runner 惯例置于 lab 下的 sim/，受
## check_gd/check_rng 双门覆盖，不进 godot/core/。
##
## 跑法（headless，-s SceneTree 脚本；`--` 后为用户参数，走 OS.get_cmdline_user_args）：
##   godot --headless --path godot -s res://labs/world_tile_lab/sim/world_sim_runner.gd -- \
##     --worldsim --seed <n> --days <k> --out <abs.json> [--routes from_id:to_id[,from_id:to_id...]]
##
## 流程：加载 `data/tiles/*.json`（真实 seed 内容，不 mock）→ `WorldGrid.from_tiles` 真实装配
## （坐标越界/重复 fail-loud 传播）→ 播种 `current_day: 0` 的 canonical 初始 state（WT4 CONTRACT 已知问题：
## 调用方须自播）→ 可选 `--routes` 段先跑 `TravelResolver.travel`（验证坐标邻接设计真连通 + 出行事件掷骰量级，
## 消费 world 命名流）→ 续接同一 RngService 游标（`snapshot_cursors`/`resume_cursors`，同 core 断点续跑协议）
## 跑 N 天 `WorldTick.day_tick` 经 `Reducer.apply`（`ReplayHarness.run` 逐步冻结 `StateHash`）。
##
## **收口确定性**（BACKLOG WT6「收口验证世界 tick 确定性」）：整条流水线（routes + day_tick）以同 world_seed
## 独立跑两遍，比对 `final_hash`/`step_hashes`/`route_logs` 逐位一致，不一致则 push_error（硬 bug，非仅抽检——
## 单次全跑成本 O(tiles+days) 皆极小，无需像 combat 批量模拟那样抽样）。
##
## report 写 `<out>.json`（含 `final_state` 全量——tile 数量小，全量留档比再猜量级更有用）+ 兄弟 `<out>.md`
## （出行段表 + 每 tile law_heat/resource_pools 初值→终值对照 + 确定性结论）。

const TILES_DIR := "res://labs/world_tile_lab/data/tiles/"
const DEFAULT_SEED: int = 1
const DEFAULT_DAYS: int = 30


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

	var tiles: Variant = _load_tiles()
	if tiles == null:
		_fail("加载 data/tiles/ 失败（见上方 push_error）")
		return
	var grid := WorldGrid.from_tiles(tiles as Array)
	if grid == null:
		_fail("WorldGrid.from_tiles 装配失败（见上方 push_error）")
		return
	var initial_state := _build_initial_state(tiles as Array)

	var legs: Variant = _parse_routes(String(args["routes"]))
	if legs == null:
		_fail("--routes 解析失败（格式须为 from_id:to_id[,from_id:to_id...]）")
		return

	var world_seed: int = args["seed"]
	var days: int = args["days"]
	var out_path: String = args["out"]

	var t0 := Time.get_ticks_usec()
	var run1: Variant = _run_once(world_seed, days, grid, initial_state, legs)
	if run1 == null:
		_fail("跑失败（出行或 day_tick 结构非法，见上方 push_error）")
		return
	var run2: Variant = _run_once(world_seed, days, grid, initial_state, legs)
	var elapsed_ms := int((Time.get_ticks_usec() - t0) / 1000)
	if run2 == null:
		_fail("确定性复跑失败（首次成功但二次跑失败，见上方 push_error——非确定性以外的真实 bug）")
		return

	var identical := _results_equal(run1 as Dictionary, run2 as Dictionary)
	if not identical:
		push_error("WorldSimRunner: 确定性破坏——同 world_seed=%d 两次独立跑 final_hash/route_logs/step_hashes 不一致" % world_seed)

	var tile_ids: Array = []
	for t in (tiles as Array):
		tile_ids.append((t as WorldTileState).id)
	tile_ids.sort()

	var run1d: Dictionary = run1
	var out_doc := {
		"schema_version": 2,
		"world_seed": world_seed,
		"days": days,
		"tiles_loaded": tile_ids,
		"routes": run1d["route_logs"],
		"initial_hash": run1d["initial_hash"],
		"final_hash": run1d["final_hash"],
		"step_hashes": run1d["step_hashes"],
		"final_state": run1d["final_state"],
		"rng_cursors": run1d["rng_cursors"],
		"determinism": {"rerun_identical": identical},
		"engine": Engine.get_version_info()["string"],
		"generated_at": Time.get_datetime_string_from_system(),
		"elapsed_ms": elapsed_ms,
	}
	var md := _render_markdown(out_doc, initial_state)

	var md_path := _md_path(out_path)
	var ok_json := _write_text(out_path, JSON.stringify(out_doc, "\t"))
	var ok_md := _write_text(md_path, md)

	_print_summary(out_doc, out_path, md_path)
	if not identical:
		quit(1)
		return
	if not (ok_json and ok_md):
		push_error("WorldSimRunner: 写盘失败（json=%s md=%s）" % [ok_json, ok_md])
		quit(1)
		return
	quit(0)


# ---------- 一次完整跑（routes + N 天 tick），供确定性双跑复用 ----------

## 从新鲜 RngService(world_seed) 起：先跑 legs（消费 world 流），游标续接给 ReplayHarness 跑 days 天
## day_tick。失败（出行/day_tick 结构非法）→ null（push_error 已由下游发出）。
func _run_once(world_seed: int, days: int, grid: WorldGrid, initial_state: Dictionary, legs: Array) -> Variant:
	var rng := RngService.new(world_seed)
	var route_logs: Array = []
	for leg in legs:
		var l: Dictionary = leg
		var result: Variant = TravelResolver.travel(grid, String(l["from"]), String(l["to"]), rng)
		if result == null:
			return null
		var rd: Dictionary = result
		route_logs.append({
			"from": l["from"], "to": l["to"],
			"days_elapsed": rd["days_elapsed"], "path": rd["path"], "events": rd["events"],
		})

	var resume_cursors := rng.snapshot_cursors()
	var steps: Array = []
	for i in days:
		steps.append(Callable(self, "_day_tick_step"))
	var harness: Variant = ReplayHarness.run(world_seed, initial_state, steps, resume_cursors)
	if harness == null:
		return null
	var hd: Dictionary = harness

	return {
		"route_logs": route_logs,
		"initial_hash": hd["initial_hash"],
		"final_hash": hd["final_hash"],
		"step_hashes": hd["step_hashes"],
		"final_state": hd["final_state"],
		"rng_cursors": hd["rng_cursors"],
	}


## ReplayHarness 的 step producer 签名是 (rng, state)——WorldTick.day_tick 是 (state, rng)，故需this
## 顺序适配包装（day_tick 本身不消费 rng，仅签名占位，见 WorldTick 头注释）。
func _day_tick_step(rng: RngService, state: Dictionary) -> Variant:
	return WorldTick.day_tick(state, rng)


static func _results_equal(a: Dictionary, b: Dictionary) -> bool:
	return a["final_hash"] == b["final_hash"] \
		and a["step_hashes"] == b["step_hashes"] \
		and a["route_logs"] == b["route_logs"]


# ---------- 加载 + 初始 state 装配 ----------

## data/tiles/*.json 全量加载（文件名字典序，确定性遍历）。任一加载失败 → null（push_error 已由
## WorldTileState.from_json_string 发出）。空目录合法（返回空数组，装出空网格）。
static func _load_tiles() -> Variant:
	var dir := DirAccess.open(TILES_DIR)
	if dir == null:
		push_error("WorldSimRunner._load_tiles: 无法打开 %s（DirAccess 错误 %d）" % [TILES_DIR, DirAccess.get_open_error()])
		return null
	var fnames: Array = []
	for f in dir.get_files():
		if f.ends_with(".json"):
			fnames.append(f)
	fnames.sort()
	var tiles: Array = []
	for fname in fnames:
		var text := FileAccess.get_file_as_string(TILES_DIR + fname)
		var tile := WorldTileState.from_json_string(text)
		if tile == null:
			push_error("WorldSimRunner._load_tiles: '%s' 加载失败（见上方 push_error）" % fname)
			return null
		tiles.append(tile)
	return tiles


## canonical 初始 GameState：顶层 current_day 播种 0（WT4 CONTRACT「GameState 落点」已知义务）+
## world.tiles.<tile_id> = tile.to_dict()（tile_id 作字面量 dict 键，非 target_path，故无需 join_segments 包裹）。
static func _build_initial_state(tiles: Array) -> Dictionary:
	var tiles_dict: Dictionary = {}
	for t in tiles:
		var tile := t as WorldTileState
		tiles_dict[tile.id] = tile.to_dict()
	return {"current_day": 0, "world": {"tiles": tiles_dict}}


## "from_id:to_id,from_id:to_id" → [{from,to}, ...]；空串合法（无出行段）。段格式非法 → push_error 返回 null。
static func _parse_routes(raw: String) -> Variant:
	var out: Array = []
	if raw.is_empty():
		return out
	for leg_str in raw.split(","):
		var parts := leg_str.split(":")
		if parts.size() != 2 or parts[0].is_empty() or parts[1].is_empty():
			push_error("WorldSimRunner._parse_routes: 非法出行段 '%s'（须为 from_id:to_id）" % leg_str)
			return null
		out.append({"from": parts[0], "to": parts[1]})
	return out


# ---------- 参数解析 ----------

## 解析 `--worldsim/--seed/--days/--out/--routes`。返回带 error 键（非空即失败）。
static func _parse_args(argv: Array) -> Dictionary:
	var out := {"worldsim": false, "seed": DEFAULT_SEED, "days": -1, "out": "", "routes": "", "help": false, "error": ""}
	var i := 0
	while i < argv.size():
		var a: String = argv[i]
		match a:
			"--worldsim":
				out["worldsim"] = true
				i += 1
			"--seed", "--days", "--out", "--routes":
				if i + 1 >= argv.size():
					out["error"] = "%s 缺参数值" % a
					return out
				var val: String = argv[i + 1]
				i += 2
				match a:
					"--out": out["out"] = val
					"--routes": out["routes"] = val
					"--seed":
						if not val.is_valid_int():
							out["error"] = "--seed 须为整数，得到 '%s'" % val
							return out
						out["seed"] = val.to_int()
					"--days":
						if not val.is_valid_int() or val.to_int() < 1:
							out["error"] = "--days 须为正整数，得到 '%s'" % val
							return out
						out["days"] = val.to_int()
			"--help", "-h":
				out["help"] = true
				i += 1
			_:
				out["error"] = "未知参数 '%s'" % a
				return out
	if not out["help"]:
		if not bool(out["worldsim"]):
			out["error"] = "缺 --worldsim（本 harness 目前只有一种模式，须显式声明，同 combat --sim 惯例）"
		elif String(out["out"]).is_empty():
			out["error"] = "缺 --out <abs.json>"
	if int(out["days"]) < 1:
		out["days"] = DEFAULT_DAYS
	return out


# ---------- 报告渲染 ----------

static func _render_markdown(out_doc: Dictionary, initial_state: Dictionary) -> String:
	var lines: Array = []
	lines.append("# world_tile_lab --worldsim 报告")
	lines.append("")
	lines.append("- world_seed: %d" % int(out_doc["world_seed"]))
	lines.append("- days: %d" % int(out_doc["days"]))
	lines.append("- tiles: %s" % ", ".join(out_doc["tiles_loaded"]))
	lines.append("- engine: %s" % String(out_doc["engine"]))
	lines.append("- 生成时间: %s" % String(out_doc["generated_at"]))
	lines.append("- 耗时: %d ms（含二次确定性复跑）" % int(out_doc["elapsed_ms"]))
	lines.append("")

	lines.append("## 确定性")
	var det: Dictionary = out_doc["determinism"]
	lines.append("- 二次独立跑（同 world_seed）final_hash/route_logs/step_hashes 逐位一致：%s" % ("是" if bool(det["rerun_identical"]) else "否（见 push_error，硬 bug，非 provisional 数值问题）"))
	lines.append("- initial_hash: `%s`" % String(out_doc["initial_hash"]))
	lines.append("- final_hash: `%s`" % String(out_doc["final_hash"]))
	lines.append("")

	lines.append("## 出行路线（--routes）")
	var routes: Array = out_doc["routes"]
	if routes.is_empty():
		lines.append("（未指定 --routes，跳过出行验证）")
	else:
		lines.append("| from | to | days_elapsed | path | events |")
		lines.append("|---|---|---|---|---|")
		for r in routes:
			var rd: Dictionary = r
			var path_str: String = " → ".join(rd["path"])
			var events_str := "（无）"
			var evs: Array = rd["events"]
			if not evs.is_empty():
				var ev_parts: Array = []
				for ev in evs:
					var evd: Dictionary = ev
					ev_parts.append("%s@%s" % [String(evd["encounter_table"]), String(evd["tile_id"])])
				events_str = ", ".join(ev_parts)
			lines.append("| %s | %s | %d | %s | %s |" % [String(rd["from"]), String(rd["to"]), int(rd["days_elapsed"]), path_str, events_str])
	lines.append("")

	lines.append("## 每日演化（day_tick × %d）" % int(out_doc["days"]))
	var final_state: Dictionary = out_doc["final_state"]
	lines.append("- current_day：0 → %d" % int(final_state.get("current_day", -1)))
	lines.append("")
	lines.append("| tile | law_heat 初值→终值 | resource_pools 初值→终值 | resource_capacity |")
	lines.append("|---|---|---|---|")
	var init_tiles: Dictionary = (initial_state["world"] as Dictionary)["tiles"]
	var final_tiles: Dictionary = (final_state.get("world", {}) as Dictionary).get("tiles", {})
	var ids: Array = init_tiles.keys()
	ids.sort()
	for tid in ids:
		var it: Dictionary = init_tiles[tid]
		var ft: Dictionary = final_tiles.get(tid, {})
		var lh0: int = it.get("law_heat", 0)
		var lh1: int = ft.get("law_heat", lh0)
		var rp0: Dictionary = it.get("resource_pools", {})
		var rp1: Dictionary = ft.get("resource_pools", {})
		var rp_parts: Array = []
		var commodities: Array = rp0.keys()
		commodities.sort()
		for c in commodities:
			rp_parts.append("%s:%d→%d" % [c, int(rp0[c]), int(rp1.get(c, rp0[c]))])
		var rp_str := ", ".join(rp_parts) if not rp_parts.is_empty() else "（无）"
		var capacity: Dictionary = it.get("resource_capacity", {})
		lines.append("| %s | %d → %d | %s | `%s` |" % [tid, lh0, lh1, rp_str, JSON.stringify(capacity)])

	return "\n".join(lines) + "\n"


# ---------- 落盘 / 输出 ----------

static func _md_path(out_path: String) -> String:
	if out_path.to_lower().ends_with(".json"):
		return out_path.substr(0, out_path.length() - 5) + ".md"
	return out_path + ".md"


static func _write_text(path: String, text: String) -> bool:
	var f := FileAccess.open(path, FileAccess.WRITE)
	if f == null:
		push_error("WorldSimRunner: 无法写入 %s（FileAccess 错误 %d）" % [path, FileAccess.get_open_error()])
		return false
	f.store_string(text)
	f.close()
	return true


func _fail(msg: String) -> void:
	push_error("WorldSimRunner: " + msg)
	print("[worldsim] 失败：", msg)
	quit(1)


func _print_summary(out_doc: Dictionary, out_path: String, md_path: String) -> void:
	print("=== world_tile_lab --worldsim ===")
	print("engine       : ", String(out_doc["engine"]))
	print("world_seed   : %d（days=%d）" % [int(out_doc["world_seed"]), int(out_doc["days"])])
	print("tiles        : %s" % ", ".join(out_doc["tiles_loaded"]))
	print("耗时         : %d ms（含二次确定性复跑）" % int(out_doc["elapsed_ms"]))
	var det: Dictionary = out_doc["determinism"]
	print("确定性       : %s" % ("一致" if bool(det["rerun_identical"]) else "不一致（见上方 push_error，硬 bug）"))
	print("final_hash   : ", String(out_doc["final_hash"]))
	print("出行路线     : %d 段" % (out_doc["routes"] as Array).size())
	print("JSON         : ", out_path)
	print("报告 md      : ", md_path)


func _print_usage(err: String) -> void:
	if not err.is_empty():
		print("[worldsim] 参数错误：", err)
	print("用法：godot --headless --path godot -s res://labs/world_tile_lab/sim/world_sim_runner.gd -- \\")
	print("        --worldsim --seed <n> --days <k> --out <abs.json> [--routes from_id:to_id[,from_id:to_id...]]")
	print("  --worldsim  声明模式（必填，本 harness 目前只有一种模式）")
	print("  --seed      世界种子（默认 %d）" % DEFAULT_SEED)
	print("  --days      推进天数（正整数，默认 %d）" % DEFAULT_DAYS)
	print("  --out       输出 JSON 绝对路径（同名 .md 聚合报告写在旁边）")
	print("  --routes    可选出行段列表，逗号分隔 from_id:to_id（验证 WorldGrid+TravelResolver 真实装配连通性）")
