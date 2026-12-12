extends SceneTree
## `--crimesim` 确定性 harness CLI（crime_law_lab CL6，对标 combat `sim_runner.gd` / world
## `world_sim_runner.gd` / core `ReplayHarness`）。非内容契约、非 sim core、非测试——一次性 headless
## 编排器，同 combat/world 惯例置于 lab 下的 sim/，受 check_gd/check_rng/check_lab_boundary 门覆盖，
## 不进 godot/core/。**lab-contained**：不 import 任何其他 lab 的类（不碰 world_tile_lab 的
## WorldTileState/WorldGrid/WorldTick），只串本 lab 纯函数链（CrimeLedger/LawSim）+ core（Reducer/
## ReplayHarness/RngService/StateHash/WorldDelta），故 check_lab_boundary 恒 0 违规。
##
## 跑法（headless，-s SceneTree 脚本；`--` 后为用户参数，走 OS.get_cmdline_user_args）：
##   godot --headless --path godot -s res://labs/crime_law_lab/sim/crime_sim_runner.gd -- \
##     --crimesim --seed <n> --days <k> --crimes <crime.id@tile.id:day[,...]> [--player-tile <tile.id>] --out <abs.json>
##
## 流程：加载 `data/crimes/*.json` → `{crime_id: ClCrimeDef}` → 解析 --crimes 成事件列表（instance_id 按输入
## 顺序生成 crime#000001..，再按 day 稳定排序、同 day 保输入序）→ 合成极简 canonical 初始 state（current_day:0
## + wanted 空 + world.tiles.<id>={law_heat:0}，不加载真 WT seed——避 import WorldTileState 跨 lab + JSON
## int-as-float 非 canonical）→ **双跑** `_run_once`（同 world_sim_runner）→ 比对 → 写 JSON+md → quit(0/1/2)。
##
## **step 序列模型（本 harness 核心）**：ReplayHarness 的 step 读「本 step 之前」的 state（deltas 本 step 末统一
## 施加），故按天拆步避免读陈旧值/同路径 delta 冲突。day d 从 1 到 N：
##   1) advance_to_d：`[WorldDelta(current_day=d, op:set)]`（推进 current_day，独立成步使后续 commit/decay 读到 d）。
##   2) commit_<event>（该 day 有几桩罪案就几步，按序）：`ClCrimeLedger.commit(state, event, crime_defs)`——此时
##      current_day 已是 d，验 event.day(==d) ≤ d ✓；抬 wanted_points + law_heat + tier/bounty + last_crime_day。
##   3) pursuit_decay_d（每天恰一步）：`ClLawSim.roll_pursuit`（读 POST-commit 的 wanted_tier+law_heat，消费 crime
##      流，旁路记录追捕意向进 self._pursuit_log）+ `ClLawSim.day_tick`（衰减 delta，零 RNG）——只返回衰减 deltas。
##
## **确定性命脉**：roll_pursuit **不改 state**（只读 + 消费 crime 流）→ step_hashes/final_hash 与是否触发追捕无关，
## RNG 依赖只体现在 crime 流游标（rng_cursors）+ 记录的追捕意向上。故**双跑比对必须含 pursuit_log**（+ rng_cursors），
## 否则 roll_pursuit 的非确定性不会被 state hash 抓到。整条流水线以同 world_seed 独立跑两遍，比对 final_hash/
## step_hashes/pursuit_log/rng_cursors 逐位一致，不一致 push_error（硬 bug）。
##
## report 写 `<out>.json`（含 final_state 全量——state 小）+ 兄弟 `<out>.md`（罪案表 + wanted 终值 + 各 tile
## law_heat 演化 + 追捕日志——TIER_PURSUIT_BASE/chance 调参核心观测）。**本 harness 只计算不调参**（同 combat
## --matrix 纪律；TIER_PURSUIT_BASE/chance 公式/衰减常量/CrimeDef 三 delta 均 provisional，待实测调参 session）。

const CRIMES_DIR := "res://labs/crime_law_lab/data/crimes/"
const DEFAULT_SEED: int = 1
const DEFAULT_DAYS: int = 30
const DEFAULT_PLAYER_TILE: String = "tile.qinghe.town"
const SOURCE_SYSTEM: String = "crime_sim"

# 加载一次、全程只读的罪行目录（crime_id -> ClCrimeDef）。step 的 _commit_step 经 self 读之。
var _crime_defs: Dictionary = {}
# 追捕意向旁路记录（每次 _run_once 开头重置为全新数组）。roll_pursuit 不改 state，故其非确定性只能靠此 + rng_cursors 抓。
var _pursuit_log: Array = []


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

	var defs: Variant = _load_crime_defs()
	if defs == null:
		_fail("加载 data/crimes/ 失败（见上方 push_error）")
		return
	_crime_defs = defs

	var world_seed: int = args["seed"]
	var days: int = args["days"]
	var out_path: String = args["out"]

	# --crimes 解析（格式非法 / 引用不存在 / day 越界 → null → quit(2)，同 --seed/--days 参数错误的退出码）。
	var parsed: Variant = _parse_crimes(String(args["crimes"]), _crime_defs, days)
	if parsed == null:
		print("[crimesim] --crimes 解析失败（见上方 push_error）")
		quit(2)
		return
	var parsed_d: Dictionary = parsed
	var events: Array = parsed_d["events"]

	# player_tile：显式 > 第一桩罪案 tile > 默认（roll_pursuit 读它的 law_heat，须在合成 tile 集内）。
	var player_tile: String = String(args["player_tile"])
	if player_tile.is_empty():
		var first_tile: String = String(parsed_d["first_input_tile"])
		player_tile = first_tile if not first_tile.is_empty() else DEFAULT_PLAYER_TILE

	var initial_state := _build_initial_state(events, player_tile)

	var t0 := Time.get_ticks_usec()
	var run1: Variant = _run_once(world_seed, days, events, initial_state)
	if run1 == null:
		_fail("跑失败（commit / roll_pursuit / day_tick 结构非法，见上方 push_error）")
		return
	var run2: Variant = _run_once(world_seed, days, events, initial_state)
	var elapsed_ms := int((Time.get_ticks_usec() - t0) / 1000)
	if run2 == null:
		_fail("确定性复跑失败（首次成功但二次跑失败，见上方 push_error——非确定性以外的真实 bug）")
		return

	var identical := _results_equal(run1 as Dictionary, run2 as Dictionary)
	if not identical:
		push_error("CrimeSimRunner: 确定性破坏——同 world_seed=%d 两次独立跑 final_hash/step_hashes/pursuit_log/rng_cursors 不一致" % world_seed)

	var run1d: Dictionary = run1
	var out_doc := {
		"schema_version": 1,
		"world_seed": world_seed,
		"days": days,
		"crimes": _crimes_report(events),
		"player_tile": player_tile,
		"initial_hash": run1d["initial_hash"],
		"final_hash": run1d["final_hash"],
		"step_hashes": run1d["step_hashes"],
		"final_state": run1d["final_state"],
		"rng_cursors": run1d["rng_cursors"],
		"pursuit_log": run1d["pursuit_log"],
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
		push_error("CrimeSimRunner: 写盘失败（json=%s md=%s）" % [ok_json, ok_md])
		quit(1)
		return
	quit(0)


# ---------- 一次完整跑（N 天 advance+commit+pursuit/decay），供确定性双跑复用 ----------

## 从新鲜 RngService(world_seed)（ReplayHarness 内部构造）起跑 step 列表。_pursuit_log 每次跑重置为全新数组，
## step 里旁路 append，跑完拷进结果。失败（commit/roll_pursuit/day_tick 结构非法）→ null（下游已 push_error）。
func _run_once(world_seed: int, days: int, events: Array, initial_state: Dictionary) -> Variant:
	_pursuit_log = []
	var steps := _build_steps(events, days)
	var harness: Variant = ReplayHarness.run(world_seed, initial_state, steps)
	if harness == null:
		return null
	var hd: Dictionary = harness
	return {
		"initial_hash": hd["initial_hash"],
		"final_hash": hd["final_hash"],
		"step_hashes": hd["step_hashes"],
		"final_state": hd["final_state"],
		"rng_cursors": hd["rng_cursors"],
		"pursuit_log": _pursuit_log.duplicate(true),
	}


## 按天拼 step 列表：day 升序 [advance_d, commit(s)@d, pursuit_decay_d]。事件已按 day 稳定排序，按 day 分桶。
## bind 的参数追加在 (rng,state) 之后（故签名 _advance_step(rng,state,day) / _commit_step(rng,state,event) /
## _pursuit_decay_step(rng,state,day)）。
func _build_steps(events: Array, days: int) -> Array:
	var by_day: Dictionary = {}
	for ev in events:
		var d: int = (ev as ClCrimeEvent).day
		if not by_day.has(d):
			by_day[d] = []
		(by_day[d] as Array).append(ev)

	var steps: Array = []
	for day in range(1, days + 1):
		steps.append(Callable(self, "_advance_step").bind(day))
		if by_day.has(day):
			for ev in (by_day[day] as Array):
				steps.append(Callable(self, "_commit_step").bind(ev))
		steps.append(Callable(self, "_pursuit_decay_step").bind(day))
	return steps


## advance_to_d：把 current_day 推到 day（独立成步，使后续 commit/decay 读到 current_day=day）。
func _advance_step(_rng: RngService, _state: Dictionary, day: int) -> Variant:
	var d := WorldDelta.from_dict({
		"target_path": "current_day",
		"op": "set",
		"value": day,
		"source_system": SOURCE_SYSTEM,
		"reason": "advance_day",
	})
	if d == null:
		push_error("CrimeSimRunner._advance_step: current_day delta 构造失败（day=%d）" % day)
		return null
	return [d]


## commit：此时 current_day 已是 event.day（advance_to_d 已施加）。commit 只读 state 产 deltas（不 mutate）。
func _commit_step(_rng: RngService, state: Dictionary, event: ClCrimeEvent) -> Variant:
	return ClCrimeLedger.commit(state, event, _crime_defs)


## pursuit_decay：roll_pursuit（读 POST-commit wanted_tier+law_heat，消费 crime 流，旁路记录意向）+ day_tick（衰减，
## 零 RNG）。roll_pursuit 不产 delta（seam 意向），只 day_tick 的衰减 deltas 返回给 harness 施加。**不在此步推进
## current_day**（下一天的 advance_to_d 负责）。任一 fail-loud → null 传播（下游已 push_error）。
func _pursuit_decay_step(rng: RngService, state: Dictionary, day: int) -> Variant:
	# crime 流游标前后快照比对，如实判「本天是否真掷了追捕骰」（codex 评审低 severity：报告不得把「每天检查」
	# 说成「每天掷骰」——chance≤0 的天 roll_pursuit 在触 rng 前返回、游标不变=未掷；chance>0 恰消费一次=游标变）。
	# 游标未实例化时 get 得 null；首掷后 null→int、后续 int→异值，均 != → rolled=true；gate 未过则前后相等 → false。
	var crime_before: Variant = rng.snapshot_cursors().get("crime", null)
	var intent: Variant = ClLawSim.roll_pursuit(state, rng)
	if intent == null:
		return null
	var crime_after: Variant = rng.snapshot_cursors().get("crime", null)
	_record_pursuit(day, intent as Dictionary, crime_before != crime_after)
	var decay: Variant = ClLawSim.day_tick(state, rng)
	if decay == null:
		return null
	return decay


## 旁路记录一天的追捕结果。intent 为 {} 无追捕 或 意向 dict；rolled = 本天 chance>0 真掷了 crime 流骰
## （区别于 chance≤0 gate 未掷——二者 intent 都可能是 {}，故 rolled 不能从 intent 反推，须由掷骰点判）。防御性深拷贝。
func _record_pursuit(day: int, intent: Dictionary, rolled: bool) -> void:
	_pursuit_log.append({
		"day": day,
		"rolled": rolled,
		"triggered": not intent.is_empty(),
		"intent": intent.duplicate(true),
	})


## 双跑逐位比对：final_hash + step_hashes + **pursuit_log**（roll_pursuit 非确定性只此处可抓）+ rng_cursors。
static func _results_equal(a: Dictionary, b: Dictionary) -> bool:
	return a["final_hash"] == b["final_hash"] \
		and a["step_hashes"] == b["step_hashes"] \
		and a["pursuit_log"] == b["pursuit_log"] \
		and a["rng_cursors"] == b["rng_cursors"]


# ---------- 加载 + 解析 + 初始 state 装配 ----------

## data/crimes/*.json 全量加载（文件名字典序，确定性遍历）→ {crime_id: ClCrimeDef}。任一加载失败 / 重复 id → null。
static func _load_crime_defs() -> Variant:
	var dir := DirAccess.open(CRIMES_DIR)
	if dir == null:
		push_error("CrimeSimRunner._load_crime_defs: 无法打开 %s（DirAccess 错误 %d）" % [CRIMES_DIR, DirAccess.get_open_error()])
		return null
	var fnames: Array = []
	for f in dir.get_files():
		if f.ends_with(".json"):
			fnames.append(f)
	fnames.sort()
	var defs: Dictionary = {}
	for fname in fnames:
		var text := FileAccess.get_file_as_string(CRIMES_DIR + fname)
		var def := ClCrimeDef.from_json_string(text)
		if def == null:
			push_error("CrimeSimRunner._load_crime_defs: '%s' 加载失败（见上方 push_error）" % fname)
			return null
		if defs.has(def.id):
			push_error("CrimeSimRunner._load_crime_defs: 重复 crime id '%s'（文件 %s）" % [def.id, fname])
			return null
		defs[def.id] = def
	return defs


## 解析 --crimes（逗号分隔 crime_id@tile_id:day）→ {events: Array[ClCrimeEvent]（按 day 稳定排序，同 day 保输入
## 序）, first_input_tile: String}。空串合法（无罪案）。instance_id 按**输入顺序**生成 crime#000001..。任一项格式非法
## / crime_id 不在目录 / day 非整数或不在 [1,days] → push_error 返回 null。
## day 范围锚定 [1,days]：day 0 无 advance 步承载（current_day 从 0 起、advance 从 1 起），day>days 永不被 commit——
## 二者都会静默丢案，故在解析边界 fail-loud（同全仓 fail-loud 纪律）。
static func _parse_crimes(raw: String, crime_defs: Dictionary, days: int) -> Variant:
	var events: Array = []
	var first_tile: String = ""
	if raw.is_empty():
		return {"events": events, "first_input_tile": first_tile}

	var tokens := raw.split(",")
	var idx := 0
	for tok in tokens:
		idx += 1
		var at := tok.split("@")
		if at.size() != 2 or at[0].is_empty() or at[1].is_empty():
			push_error("CrimeSimRunner._parse_crimes: 非法罪案项 '%s'（须为 crime_id@tile_id:day）" % tok)
			return null
		var crime_id: String = at[0]
		var colon := (at[1] as String).split(":")
		if colon.size() != 2 or colon[0].is_empty() or colon[1].is_empty():
			push_error("CrimeSimRunner._parse_crimes: 非法罪案项 '%s'（tile_id:day 段畸形，须为 crime_id@tile_id:day）" % tok)
			return null
		var tile_id: String = colon[0]
		var day_str: String = colon[1]
		if not day_str.is_valid_int():
			push_error("CrimeSimRunner._parse_crimes: 罪案项 '%s' 的 day '%s' 非整数" % [tok, day_str])
			return null
		var day := day_str.to_int()

		var instance_id := "crime#%06d" % idx
		# from_dict 强制格式门（instance_id ~ crime#NNNNNN / crime_id ∈ crime.* / tile_id ∈ tile.*）+ day>=0 归一化。
		var ev := ClCrimeEvent.from_dict({
			"instance_id": instance_id,
			"crime_id": crime_id,
			"tile_id": tile_id,
			"day": day,
		})
		if ev == null:
			push_error("CrimeSimRunner._parse_crimes: 罪案项 '%s' 构造失败（格式门，见上方 push_error）" % tok)
			return null
		# 引用存在性（格式在 loader、存在性在此/结算层）：crime_id 须在目录。
		if not crime_defs.has(crime_id):
			push_error("CrimeSimRunner._parse_crimes: crime_id '%s' 不在 data/crimes 目录（罪案项 '%s'）" % [crime_id, tok])
			return null
		# day 范围锚定 [1,days]（见函数注释）。
		if day < 1 or day > days:
			push_error("CrimeSimRunner._parse_crimes: 罪案项 '%s' 的 day %d 越界（须 1..%d = --days）" % [tok, day, days])
			return null

		if first_tile.is_empty():
			first_tile = tile_id
		events.append(ev)

	# 按 (day, instance_id) 排序：day 升序；同 day 用 instance_id（零填充 6 位，字典序 == 输入序）稳定保序。
	events.sort_custom(func(a, b):
		if (a as ClCrimeEvent).day != (b as ClCrimeEvent).day:
			return (a as ClCrimeEvent).day < (b as ClCrimeEvent).day
		return (a as ClCrimeEvent).instance_id < (b as ClCrimeEvent).instance_id
	)
	return {"events": events, "first_input_tile": first_tile}


## 合成极简 canonical 初始 state：current_day:0 + player_tile + 空 wanted + world.tiles.<id>={law_heat:0}
## （tile 集 = 所有罪案 tile_id ∪ {player_tile}，各建纯 int law_heat:0——canonical，不加载真 WT seed 避跨 lab + JSON
## int-as-float 非 canonical，真 WT tile 集成归 CL7 skeleton）。
static func _build_initial_state(events: Array, player_tile: String) -> Dictionary:
	var tiles: Dictionary = {}
	tiles[player_tile] = {"law_heat": 0}
	for ev in events:
		var tid: String = (ev as ClCrimeEvent).tile_id
		if not tiles.has(tid):
			tiles[tid] = {"law_heat": 0}
	return {
		"current_day": 0,
		"player_tile": player_tile,
		"wanted": ClWantedState.new_empty(),
		"world": {"tiles": tiles},
	}


## 罪案报告条目（输入 + 生成 instance_id + 查 def 的 wanted_delta），按 events（day 排序）序输出，供 JSON/md 消费。
func _crimes_report(events: Array) -> Array:
	var out: Array = []
	for ev in events:
		var e: ClCrimeEvent = ev
		var wanted_delta: int = 0
		if _crime_defs.has(e.crime_id):
			wanted_delta = (_crime_defs[e.crime_id] as ClCrimeDef).wanted_delta
		out.append({
			"instance_id": e.instance_id,
			"crime_id": e.crime_id,
			"tile_id": e.tile_id,
			"day": e.day,
			"wanted_delta": wanted_delta,
		})
	return out


# ---------- 参数解析 ----------

## 解析 `--crimesim/--seed/--days/--crimes/--player-tile/--out`。返回带 error 键（非空即失败）。
static func _parse_args(argv: Array) -> Dictionary:
	var out := {
		"crimesim": false, "seed": DEFAULT_SEED, "days": -1,
		"crimes": "", "player_tile": "", "out": "", "help": false, "error": "",
	}
	var i := 0
	while i < argv.size():
		var a: String = argv[i]
		match a:
			"--crimesim":
				out["crimesim"] = true
				i += 1
			"--seed", "--days", "--crimes", "--player-tile", "--out":
				if i + 1 >= argv.size():
					out["error"] = "%s 缺参数值" % a
					return out
				var val: String = argv[i + 1]
				i += 2
				match a:
					"--out": out["out"] = val
					"--crimes": out["crimes"] = val
					"--player-tile": out["player_tile"] = val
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
		if not bool(out["crimesim"]):
			out["error"] = "缺 --crimesim（本 harness 目前只有一种模式，须显式声明，同 world --worldsim / combat --sim 惯例）"
		elif String(out["out"]).is_empty():
			out["error"] = "缺 --out <abs.json>"
	if int(out["days"]) < 1:
		out["days"] = DEFAULT_DAYS
	return out


# ---------- 报告渲染 ----------

static func _render_markdown(out_doc: Dictionary, initial_state: Dictionary) -> String:
	var lines: Array = []
	lines.append("# crime_law_lab --crimesim 报告")
	lines.append("")
	lines.append("- world_seed: %d" % int(out_doc["world_seed"]))
	lines.append("- days: %d" % int(out_doc["days"]))
	lines.append("- player_tile: %s" % String(out_doc["player_tile"]))
	lines.append("- engine: %s" % String(out_doc["engine"]))
	lines.append("- 生成时间: %s" % String(out_doc["generated_at"]))
	lines.append("- 耗时: %d ms（含二次确定性复跑）" % int(out_doc["elapsed_ms"]))
	lines.append("")

	# --- 确定性 ---
	lines.append("## 确定性")
	var det: Dictionary = out_doc["determinism"]
	lines.append("- 二次独立跑（同 world_seed）final_hash/step_hashes/pursuit_log/rng_cursors 逐位一致：%s" % ("是" if bool(det["rerun_identical"]) else "否（见 push_error，硬 bug，非 provisional 数值问题）"))
	lines.append("- initial_hash: `%s`" % String(out_doc["initial_hash"]))
	lines.append("- final_hash: `%s`" % String(out_doc["final_hash"]))
	var cursors: Dictionary = out_doc["rng_cursors"]
	if cursors.has("crime"):
		lines.append("- crime 流游标（掷了追捕骰）: %d" % int(cursors["crime"]))
	else:
		lines.append("- crime 流游标: （未实例化——本次无任何 chance>0 的追捕掷骰，游标不漂移）")
	lines.append("")

	# --- 罪案表 ---
	lines.append("## 罪案（--crimes，按 day 排序）")
	var crimes: Array = out_doc["crimes"]
	if crimes.is_empty():
		lines.append("（未指定 --crimes，纯看衰减/无追捕）")
	else:
		lines.append("| instance_id | crime_id | tile_id | day | wanted_delta(查 def) |")
		lines.append("|---|---|---|---|---|")
		for c in crimes:
			var cd: Dictionary = c
			lines.append("| %s | %s | %s | %d | %d |" % [String(cd["instance_id"]), String(cd["crime_id"]), String(cd["tile_id"]), int(cd["day"]), int(cd["wanted_delta"])])
	lines.append("")

	# --- wanted 演化（终值 + 台账）---
	lines.append("## wanted 演化（终值）")
	var final_state: Dictionary = out_doc["final_state"]
	var wanted: Dictionary = final_state.get("wanted", {})
	lines.append("- current_day：0 → %d" % int(final_state.get("current_day", -1)))
	lines.append("- wanted_points: %d" % int(wanted.get("wanted_points", 0)))
	lines.append("- wanted_tier: %s" % String(wanted.get("wanted_tier", "clean")))
	lines.append("- bounty: %d" % int(wanted.get("bounty", 0)))
	lines.append("- last_crime_day: %d" % int(wanted.get("last_crime_day", 0)))
	var heat: Dictionary = wanted.get("heat_by_faction", {})
	if heat.is_empty():
		lines.append("- heat_by_faction: （无）")
	else:
		var hk: Array = heat.keys()
		hk.sort()
		var hparts: Array = []
		for k in hk:
			hparts.append("%s:%d" % [String(k), int(heat[k])])
		lines.append("- heat_by_faction: %s" % ", ".join(hparts))
	var ledger: Array = wanted.get("crimes", [])
	lines.append("- crimes 台账（%d 桩）: %s" % [ledger.size(), ("（无）" if ledger.is_empty() else ", ".join(ledger))])
	lines.append("")

	# --- law_heat 演化表 ---
	lines.append("## law_heat 演化（各 tile 初值 0 → 终值）")
	lines.append("| tile | law_heat 初值→终值 |")
	lines.append("|---|---|")
	var init_tiles: Dictionary = (initial_state["world"] as Dictionary)["tiles"]
	var final_tiles: Dictionary = (final_state.get("world", {}) as Dictionary).get("tiles", {})
	var ids: Array = init_tiles.keys()
	ids.sort()
	for tid in ids:
		var it: Dictionary = init_tiles[tid]
		var ft: Dictionary = final_tiles.get(tid, {})
		var lh0: int = it.get("law_heat", 0)
		var lh1: int = ft.get("law_heat", lh0)
		lines.append("| %s | %d → %d |" % [String(tid), lh0, lh1])
	lines.append("")

	# --- 追捕日志（只列 triggered==true 的天）---
	lines.append("## 追捕日志（roll_pursuit，走 crime 流）")
	var pursuit_log: Array = out_doc["pursuit_log"]
	var triggered_rows: Array = []
	var rolled_count: int = 0
	for entry in pursuit_log:
		var ed: Dictionary = entry
		if bool(ed.get("rolled", false)):
			rolled_count += 1
		if bool(ed["triggered"]):
			triggered_rows.append(entry)
	lines.append("- 每天检查 1 次追捕：共 %d 天检查、其中 %d 天 chance>0 实际掷骰（消费 crime 流）、%d 天触发。（chance≤0 的天在触 rng 前返回、不掷骰不消费流——故实际掷骰次数 ≤ 检查天数，与上「crime 流游标」一致。）" % [pursuit_log.size(), rolled_count, triggered_rows.size()])
	if triggered_rows.is_empty():
		lines.append("")
		lines.append("（本次参数下无追捕触发——TIER_PURSUIT_BASE/chance 公式全 provisional，chance≤0 时不实例化 crime 流。堆高 wanted 档 + law_heat 可验证链路能触发。）")
	else:
		lines.append("")
		lines.append("| day | triggered | wanted_tier | law_heat | chance | roll | enc_id |")
		lines.append("|---|---|---|---|---|---|---|")
		for entry in triggered_rows:
			var e: Dictionary = entry
			var intent: Dictionary = e["intent"]
			lines.append("| %d | 是 | %s | %d | %d | %d | %s |" % [
				int(e["day"]), String(intent.get("wanted_tier", "")), int(intent.get("law_heat", 0)),
				int(intent.get("chance", 0)), int(intent.get("roll", 0)), String(intent.get("enc_id", "")),
			])
	lines.append("")

	# --- 尾注 ---
	lines.append("---")
	lines.append("数值 provisional：TIER_PURSUIT_BASE + chance 公式（`base*law_heat/10000`）+ 衰减常量（GRACE 10 / PER_DAY 5）+ CrimeDef 三 delta + wanted_tier 阈值 + base_bounty 均待本 harness 实测调参。**本 harness 只计算不调参**（同 combat --matrix 纪律）。")
	return "\n".join(lines) + "\n"


# ---------- 落盘 / 输出 ----------

static func _md_path(out_path: String) -> String:
	if out_path.to_lower().ends_with(".json"):
		return out_path.substr(0, out_path.length() - 5) + ".md"
	return out_path + ".md"


static func _write_text(path: String, text: String) -> bool:
	var f := FileAccess.open(path, FileAccess.WRITE)
	if f == null:
		push_error("CrimeSimRunner: 无法写入 %s（FileAccess 错误 %d）" % [path, FileAccess.get_open_error()])
		return false
	f.store_string(text)
	f.close()
	return true


func _fail(msg: String) -> void:
	push_error("CrimeSimRunner: " + msg)
	print("[crimesim] 失败：", msg)
	quit(1)


func _print_summary(out_doc: Dictionary, out_path: String, md_path: String) -> void:
	print("=== crime_law_lab --crimesim ===")
	print("engine       : ", String(out_doc["engine"]))
	print("world_seed   : %d（days=%d）" % [int(out_doc["world_seed"]), int(out_doc["days"])])
	print("player_tile  : ", String(out_doc["player_tile"]))
	print("crimes       : %d 桩" % (out_doc["crimes"] as Array).size())
	print("耗时         : %d ms（含二次确定性复跑）" % int(out_doc["elapsed_ms"]))
	var det: Dictionary = out_doc["determinism"]
	print("确定性       : %s" % ("一致" if bool(det["rerun_identical"]) else "不一致（见上方 push_error，硬 bug）"))
	print("final_hash   : ", String(out_doc["final_hash"]))
	var pl: Array = out_doc["pursuit_log"]
	var trig := 0
	for entry in pl:
		if bool((entry as Dictionary)["triggered"]):
			trig += 1
	print("追捕         : %d/%d 天触发" % [trig, pl.size()])
	print("JSON         : ", out_path)
	print("报告 md      : ", md_path)


func _print_usage(err: String) -> void:
	if not err.is_empty():
		print("[crimesim] 参数错误：", err)
	print("用法：godot --headless --path godot -s res://labs/crime_law_lab/sim/crime_sim_runner.gd -- \\")
	print("        --crimesim --seed <n> --days <k> --crimes <crime.id@tile.id:day[,...]> [--player-tile <tile.id>] --out <abs.json>")
	print("  --crimesim     声明模式（必填，本 harness 目前只有一种模式）")
	print("  --seed         世界种子（默认 %d）" % DEFAULT_SEED)
	print("  --days         推进天数（正整数，默认 %d）" % DEFAULT_DAYS)
	print("  --crimes       逗号分隔 crime_id@tile_id:day 列表（空/省略合法=无罪案；day∈[1,days]；instance_id 按输入序生成 crime#000001..）")
	print("  --player-tile  roll_pursuit 读的玩家所在 tile（默认=第一桩罪案 tile，无罪案则 %s）" % DEFAULT_PLAYER_TILE)
	print("  --out          输出 JSON 绝对路径（同名 .md 聚合报告写在旁边）")
