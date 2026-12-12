extends SceneTree
## `--sim` 单场批量 / `--matrix` 多格矩阵 CLI（combat_lab C7c，C8 加矩阵模式）。SceneTree 驱动脚本
## （非 sim core、非测试——一次性 headless 编排器，同 bench_replay 惯例置于 lab 下，受 check_gd/check_rng
## 双门覆盖，不进 godot/core/）。
##
## 跑法（headless，-s SceneTree 脚本；`--` 后为用户参数，走 OS.get_cmdline_user_args）：
##   godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- \
##     --sim <scenario> --seed <n> --runs <k> --out <abs.json> [--keep-events] [--full]
##   godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- \
##     --matrix --seed <n> --runs <每格场次> --out <abs.json>
##   scenario = data/encounters/<scenario>.json 的文件名（如 duel_standoff / encircle_1v6）。
##
## 单场模式（C7c）：**一次 BattleAssembler.load_libs + load_arena，批量 BattleSim.resolve_with**（避免每场
##   读盘）→ 逐场喂 SimAnalysis 流式累加 → 写 `<out>.json`（精简逐场 + 聚合）+ 兄弟 `<out>.md`（九断言/
##   三不变量自动标注）。
## 矩阵模式（C8 多格驱动器）：扫 data/encounters/ 全部 scenario，逐格跑批（每格默认 300 场，SPEC 300–500）
##   → SimAnalysis.evaluate_matrix 合并（36 格覆盖 + 跨格断言 #4 受击比 / #6 被围对照 + 三不变量跨格聚合）
##   → 单份 `<out>.json` + `<out>.md`（逐场明细不落盘控体积，深挖单格用 --sim）。
## **只计算并标注，不在报告里调参**（调参循环每 session 只动一个旋钮，BACKLOG 纪律）。
##
## 结构不变量①抽检：每格前 min(runs, DETERMINISM_SAMPLE) 个 seed 各二次 resolve，比对 final_state_hash
##   （同 seed 逐位一致）——SPEC「同 seed 二次 resolve 一致」的运行期抽检钩。
##
## report 体积：单场模式默认逐场只留 {seed/result/turns/objective_result/final_state_hash/summary}；
##   `--keep-events` 追加完整 events[]，`--full` 追加 final_state（调试用，量大；仅 --sim 支持）。

const ENCOUNTERS_DIR := "res://labs/combat_lab/data/encounters/"
const DEFAULT_SEED := 1
const DEFAULT_RUNS := 100
const DEFAULT_MATRIX_RUNS := 300     # 矩阵模式每格默认场次（SPEC §机制验收：每格 300–500 seed）
const DETERMINISM_SAMPLE := 32       # ① 抽检上限（每场二次 resolve 翻倍耗时，抽检足以证结构确定性）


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
	if bool(args["matrix"]):
		_run_matrix(args)
	else:
		_run_single(args)


# ---------- 单场模式（C7c）----------

func _run_single(args: Dictionary) -> void:
	var scenario: String = args["sim"]
	var base_seed: int = args["seed"]
	var runs: int = args["runs"]
	var out_path: String = args["out"]

	var libs := BattleAssembler.load_libs()
	var case_manifest := SimAnalysis.load_case_manifest()
	var archetype_roles := SimAnalysis.load_archetype_roles()
	var batch := _run_batch(scenario, libs, base_seed, runs, bool(args["keep_events"]), bool(args["full"]), case_manifest, archetype_roles)
	if batch.has("error"):
		_fail(String(batch["error"]))
		return
	var setup: EncounterSetup = batch["setup"]
	var meta: Dictionary = batch["meta"]
	var agg: Dictionary = batch["agg"]
	var md := SimAnalysis.render_markdown(agg, meta)

	var out_doc := {
		"schema_version": 1,
		"scenario": scenario,
		"encounter_id": setup.id,
		"topology_id": setup.topology_id,
		"base_seed": base_seed,
		"runs": runs,
		"engine": String(meta["engine"]),
		"meta": meta,
		"aggregate": agg,
		"per_run": batch["per_run"],
	}
	var md_path := _md_path(out_path)
	var ok_json := _write_text(out_path, JSON.stringify(out_doc, "\t"))
	var ok_md := _write_text(md_path, md)

	var det: Dictionary = meta["determinism"]
	_print_summary(scenario, base_seed, runs, int(meta["elapsed_ms"]), agg, out_path, md_path, int(det["checked"]), int(det["identical"]))
	if not (ok_json and ok_md):
		push_error("SimRunner: 写盘失败（json=%s md=%s）" % [ok_json, ok_md])
		quit(1)
		return
	quit(0)


# ---------- 矩阵模式（C8 多格驱动器）----------

func _run_matrix(args: Dictionary) -> void:
	var base_seed: int = args["seed"]
	var runs: int = args["runs"]
	var out_path: String = args["out"]

	var scenarios := _list_scenarios()
	if scenarios.is_empty():
		_fail("矩阵模式未发现任何 scenario（%s 为空）" % ENCOUNTERS_DIR)
		return
	var libs := BattleAssembler.load_libs()
	var case_manifest := SimAnalysis.load_case_manifest()
	var archetype_roles := SimAnalysis.load_archetype_roles()
	var cells: Array = []
	var t0 := Time.get_ticks_usec()
	for s in scenarios:
		var batch := _run_batch(String(s), libs, base_seed, runs, false, false, case_manifest, archetype_roles)
		if batch.has("error"):
			_fail(String(batch["error"]))
			return
		var cell: Dictionary = SimAnalysis.classify_cell(batch["meta"])
		cells.append({"scenario": String(s), "cell": cell, "meta": batch["meta"], "agg": batch["agg"]})
		print("[matrix] %-18s → %-32s（%d 场，%d ms）" % [String(s), String(cell["key"]), runs, int(batch["meta"]["elapsed_ms"])])
	var elapsed_ms := int((Time.get_ticks_usec() - t0) / 1000)

	var mmeta := {
		"mode": "matrix",
		"base_seed": base_seed,
		"runs_per_cell": runs,
		"engine": Engine.get_version_info()["string"],
		"generated_at": Time.get_datetime_string_from_system(),
		"elapsed_ms": elapsed_ms,
	}
	var matrix: Dictionary = SimAnalysis.evaluate_matrix(cells)
	var md: String = SimAnalysis.render_matrix_markdown(matrix, cells, mmeta)

	var out_doc := {
		"schema_version": 1,
		"mode": "matrix",
		"base_seed": base_seed,
		"runs_per_cell": runs,
		"engine": mmeta["engine"],
		"meta": mmeta,
		"matrix": matrix,
		"cells": cells,
	}
	var md_path := _md_path(out_path)
	var ok_json := _write_text(out_path, JSON.stringify(out_doc, "\t"))
	var ok_md := _write_text(md_path, md)

	_print_matrix_summary(cells, matrix, elapsed_ms, out_path, md_path)
	if not (ok_json and ok_md):
		push_error("SimRunner: 写盘失败（json=%s md=%s）" % [ok_json, ok_md])
		quit(1)
		return
	quit(0)


## data/encounters/ 下全部 scenario 文件名（去扩展名，排序保证确定性遍历序）。
static func _list_scenarios() -> Array:
	var names: Array = []
	var dir := DirAccess.open(ENCOUNTERS_DIR)
	if dir == null:
		return names
	for fname in dir.get_files():
		if fname.ends_with(".json"):
			names.append(fname.get_basename())
	names.sort()
	return names


# ---------- 一格（一批）：加载 → 批量 resolve + ① 抽检 → 聚合 ----------

## 纯函数判定同 seed 二次 resolve 的结构确定性。成功返回 {}；失败返回 {error: String}。
## 这是 runner/test 共用的 fail-closed 判定面，不负责制造 mismatch。
static func validate_determinism_pair(scenario: String, seed: int, first: Dictionary, repeat: Dictionary) -> Dictionary:
	var context := "SimRunner: 结构不变量① 破坏 scenario=%s seed=%d" % [scenario, seed]
	if not first.has("final_state_hash"):
		return {"error": "%s（首次 resolve 缺少 final_state_hash）" % context}
	if typeof(first["final_state_hash"]) != TYPE_STRING:
		return {"error": "%s（首次 resolve final_state_hash 非 String）" % context}
	var first_hash: String = first["final_state_hash"]
	if first_hash.is_empty():
		return {"error": "%s（首次 resolve final_state_hash 为空）" % context}
	if not repeat.has("final_state_hash"):
		return {"error": "%s（二次 resolve 缺少 final_state_hash）" % context}
	if typeof(repeat["final_state_hash"]) != TYPE_STRING:
		return {"error": "%s（二次 resolve final_state_hash 非 String）" % context}
	var repeat_hash: String = repeat["final_state_hash"]
	if repeat_hash.is_empty():
		return {"error": "%s（二次 resolve final_state_hash 为空）" % context}
	if first_hash != repeat_hash:
		return {"error": "%s（二次 resolve final_state_hash 不一致：first=%s repeat=%s）" % [context, first_hash, repeat_hash]}
	return {}


## 单场与矩阵共用的批量核心。返回 {"error": msg} 或 {setup, meta, agg, per_run}。
static func _run_batch(scenario: String, libs: Dictionary, base_seed: int, runs: int, keep_events: bool, full: bool, case_manifest: Dictionary = {}, archetype_roles: Dictionary = {}) -> Dictionary:
	var enc_path := ENCOUNTERS_DIR + scenario + ".json"
	if not FileAccess.file_exists(enc_path):
		return {"error": "scenario 文件不存在：%s" % enc_path}
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string(enc_path))
	if setup == null:
		return {"error": "scenario '%s' 加载失败（EncounterSetup.from_json_string 返回 null，见上方 push_error）" % scenario}
	var arena := BattleAssembler.load_arena(setup.topology_id)
	if arena == null:
		return {"error": "topology '%s' 未找到对应 arena" % setup.topology_id}

	var meta := _build_meta(setup, arena, libs, scenario, base_seed, runs, case_manifest, archetype_roles)
	var acc := SimAnalysis.new_accumulator()
	var per_run: Array = []
	var det_checked := 0
	var det_identical := 0
	var t0 := Time.get_ticks_usec()
	for i in runs:
		var seed := base_seed + i
		var rep := BattleSim.resolve_with(setup, seed, [], libs, arena)
		if det_checked < DETERMINISM_SAMPLE:
			var rep2 := BattleSim.resolve_with(setup, seed, [], libs, arena)
			det_checked += 1
			var pair_check := validate_determinism_pair(scenario, seed, rep, rep2)
			if pair_check.has("error"):
				return pair_check
			det_identical += 1
		SimAnalysis.accumulate(acc, rep)
		per_run.append(_trim(rep, seed, keep_events, full))
	meta["determinism"] = {"checked": det_checked, "identical": det_identical}
	meta["elapsed_ms"] = int((Time.get_ticks_usec() - t0) / 1000)
	return {"setup": setup, "meta": meta, "agg": SimAnalysis.finalize(acc, meta), "per_run": per_run}


# ---------- 参数解析 ----------

## 解析 `--sim/--matrix/--seed/--runs/--out` + 可选 `--keep-events/--full/--help`。返回带 error 键（非空即失败）。
## --runs 缺省按模式取值（单场 100 / 矩阵每格 300）。
static func _parse_args(argv: Array) -> Dictionary:
	var out := {"sim": "", "matrix": false, "seed": DEFAULT_SEED, "runs": -1, "out": "", "keep_events": false, "full": false, "help": false, "error": ""}
	var i := 0
	while i < argv.size():
		var a: String = argv[i]
		match a:
			"--sim", "--seed", "--runs", "--out":
				if i + 1 >= argv.size():
					out["error"] = "%s 缺参数值" % a
					return out
				var val: String = argv[i + 1]
				i += 2
				match a:
					"--sim": out["sim"] = val
					"--out": out["out"] = val
					"--seed":
						if not val.is_valid_int():
							out["error"] = "--seed 须为整数，得到 '%s'" % val
							return out
						out["seed"] = val.to_int()
					"--runs":
						if not val.is_valid_int() or val.to_int() < 1:
							out["error"] = "--runs 须为正整数，得到 '%s'" % val
							return out
						out["runs"] = val.to_int()
			"--matrix":
				out["matrix"] = true
				i += 1
			"--keep-events":
				out["keep_events"] = true
				i += 1
			"--full":
				out["full"] = true
				i += 1
			"--help", "-h":
				out["help"] = true
				i += 1
			_:
				out["error"] = "未知参数 '%s'" % a
				return out
	if not out["help"]:
		if bool(out["matrix"]) and not String(out["sim"]).is_empty():
			out["error"] = "--sim 与 --matrix 互斥（矩阵模式自动扫 data/encounters/ 全部 scenario）"
		elif bool(out["matrix"]) and (bool(out["keep_events"]) or bool(out["full"])):
			out["error"] = "--keep-events/--full 仅 --sim 单场模式支持（矩阵不落逐场明细，深挖单格用 --sim）"
		elif not bool(out["matrix"]) and String(out["sim"]).is_empty():
			out["error"] = "缺 --sim <scenario>（或用 --matrix 跑矩阵）"
		elif String(out["out"]).is_empty():
			out["error"] = "缺 --out <abs.json>"
	if int(out["runs"]) < 1:
		out["runs"] = DEFAULT_MATRIX_RUNS if bool(out["matrix"]) else DEFAULT_RUNS
	return out


# ---------- meta 构造（scenario 分类 + 拓扑属性）----------

static func _build_meta(setup: EncounterSetup, arena: TacticalMapSpec, libs: Dictionary, scenario: String, base_seed: int, runs: int, case_manifest: Dictionary = {}, archetype_roles: Dictionary = {}) -> Dictionary:
	var player_count := 0
	var enemy_total := 0
	var first_player_id := ""
	var first_player_zone := ""
	var first_player_loadout := ""
	for u in setup.units:
		var ud: Dictionary = u
		if String(ud["side"]) == "player":
			player_count += 1
			if first_player_id.is_empty():
				first_player_id = String(ud["id"])
				first_player_zone = String(ud["zone"])
				first_player_loadout = String(ud["loadout_id"])
		else:
			enemy_total += 1

	var stance := ""
	var grade := "normal"       # 玩家 build 档位（矩阵 grade 轴，ST4b）；缺 loadout → 默认 normal
	var focuses_controller := false   # 玩家 build 是否「优先集火捕网手」= 有显式 priority_controller 槽（断言 #5 判别位）
	# 玩家 build 是否「朴素 L0 配置」= 每槽 target_rule 全用该 skill 的默认（target_rule_default）。断言 #7 判别位：
	# 钉死定义「L0 模板 + 默认目标规则」的可判定形式（COMBAT_DESIGN §5-7）。全默认 → 朴素 L0；≥1 槽非默认 = 认真配置。
	# 空 slots（非真 build）判非朴素（false，不构成 #7 载体）。缺 skill（前置内容未成型）静默按非默认处理（保守：非朴素）。
	var config_naive := false
	# 断言 #8a/8b 判别位（P0-B）：资源曲线（"burst"/"sustain"，_derive_resource_curve）+ debuff 时序
	# （"early"/"late"，_derive_debuff_timing，仅认 action_type!="buff" 的技能）+ buff 时序（"early"/"late"，
	# _derive_buff_timing，仅认 action_type=="buff" 的技能）——三者按 action_type 互斥，均为空串 = 非对应载体。
	var resource_curve := ""
	var debuff_timing := ""
	var buff_timing := ""
	var lo: LoadoutDef = (libs.get("loadouts", {}) as Dictionary).get(first_player_loadout, null)
	if lo != null:
		stance = lo.stance
		grade = lo.grade
		for slot in lo.slots:
			if String((slot as Dictionary).get("target_rule", "")) == "priority_controller":
				focuses_controller = true
				break
		config_naive = _derive_config_naive(lo, libs)
		resource_curve = _derive_resource_curve(lo, libs)
		debuff_timing = _derive_debuff_timing(lo, libs)
		buff_timing = _derive_buff_timing(lo, libs)

	# 本遭遇是否「net-gated」= 有敌方单位能对玩家施 immobilize（捕网禁轻功）状态。断言 #2 判别位：
	# net-locked breakout 的 escape 被 net **by design** 压到 30% 以下（断言 #5 的压力载体），判它落 #2「escape
	# 30–60%」带是范畴错误 → 度量层据此把 net-gated breakout 排除出 #2、并把 #5 的 focus/默认配对锁在 net-gated 格
	# （防非 net 温和基线被误当默认变体）。**内容驱动、不硬编码 net id**：immobilize 域 = libs["immobilize"]
	# （StatusDef.immobilize 派生，与 ActionExecutor 撤离门注入同源，ST3 唯一权威）。
	var net_gated := _derive_net_gated(setup, libs)

	# 玩家所在 zone 是否被围（拓扑属性，T1 单位不换 zone）——1 单位极简 view 即可求 is_surrounded。
	var surrounded := false
	if not first_player_id.is_empty():
		var view := BattleView.create(
			{"actor_id": first_player_id, "units": [{"id": first_player_id, "side": "player", "zone": first_player_zone}]},
			arena)
		if view != null:
			surrounded = view.is_surrounded(first_player_zone)

	var out := {
		"scenario": scenario,
		"encounter_id": setup.id,
		"topology_id": setup.topology_id,
		"objective": setup.objective,
		"sweep_allowed": setup.sweep_allowed,
		"arena_has_exit": not String(arena.exit_zone).is_empty(),
		"player_count": player_count,
		"enemy_total": enemy_total,
		"player_stance": stance,
		"player_grade": grade,
		"player_loadout_id": first_player_loadout,
		"player_focuses_controller": focuses_controller,
		"player_config_naive": config_naive,
		"player_resource_curve": resource_curve,
		"player_debuff_timing": debuff_timing,
		"player_buff_timing": buff_timing,
		"player_net_gated": net_gated,
		"player_surrounded": surrounded,
		"base_seed": base_seed,
		"runs": runs,
		"engine": Engine.get_version_info()["string"],
		"generated_at": Time.get_datetime_string_from_system(),
	}

	# manifest v0（DP2 §15.2）：该 scenario 若有登记的 case（data/validation/*.json，按 base_scenario 索引），
	# 把身份声明并入 meta，供 SimAnalysis.classify_cell 取代 grade 推断 + 报告展示。未登记 → 不加键，
	# classify_cell 走 fallback 分支（行为零变）。
	var case_entry: Dictionary = case_manifest.get(setup.id, {})
	if not case_entry.is_empty():
		out["manifest_case_id"] = String(case_entry.get("id", ""))
		out["manifest_power_tier"] = String(case_entry.get("power_tier", grade))
		out["manifest_matrix_role"] = String(case_entry.get("matrix_role", ""))
		out["manifest_archetype"] = String(case_entry.get("archetype", ""))
		# build 多样性 scoping（fix）：该 case 的 archetype 在 registry 里的 role（"build"（默认）/"reference"）——
		# SimAnalysis._pareto_build_diversity 据此把 reference 基线/对照锚点（当前仅 naive）豁免出判定。缺 registry
		# 词库（load_archetype_roles 返回空）→ 空串 → 非豁免（fix 前行为，naive 重新参与）。
		out["manifest_archetype_role"] = String(archetype_roles.get(String(case_entry.get("archetype", "")), ""))
		# C9c 解耦门：#8『技能顺序重排』载体角色（curve/timing_debuff/timing_buff）的显式声明——SimAnalysis
		# ._cross_assert_8/_timing_subcheck 据此精确认领，取代旧的 matrix_role==off_matrix 泛门。缺省=空串=
		# 非 #8 重排 fixture（如 Pareto 对抗集 chain_*/pareto_* 虽 off_matrix 亦不入 #8——把『Pareto 参与』与
		# 『#8 时序参与』两个角色解耦，防 off_matrix 内容 incidental 派生 debuff_timing 抢占 #8 时序槽）。
		out["manifest_rearrange_role"] = String(case_entry.get("rearrange_role", ""))
		out["manifest_pair_id"] = String(case_entry.get("pair_id", ""))
		# S5：Pareto 支配检查 + 反制格门（DP2 §15.4）消费——每 case 预登记的达标阈值 + 其 pair 内角色。
		out["manifest_threshold_bp"] = int(case_entry.get("threshold_bp", 0))
		out["manifest_variant_role"] = String(case_entry.get("variant_role", ""))

	return out


## 玩家 loadout 是否「朴素 L0 配置」（断言 #7 判别位）：每槽 target_rule == 该 skill 的 target_rule_default。
## 钉死定义「L0 模板 + 默认目标规则」的可判定形式（COMBAT_DESIGN §5-7）——全默认 → 朴素基线；≥1 槽非默认 =
## 认真配置（研究过目标规则）。空 slots → false（非真 build，不作 #7 载体）；缺 skill → 保守视作非默认（非朴素）。
static func _derive_config_naive(lo: LoadoutDef, libs: Dictionary) -> bool:
	if lo.slots.is_empty():
		return false
	var skills: Dictionary = libs.get("skills", {})
	for slot in lo.slots:
		var sd: Dictionary = slot
		var skill: SkillDef = skills.get(String(sd.get("skill_id", "")), null)
		if skill == null or String(sd.get("target_rule", "")) != skill.target_rule_default:
			return false
	return true


## 玩家 loadout 是否「资源曲线」变体（断言 #8a 判别位，P0-B）：找出槽内 qi_cost 最高的技能，其所在槽位
## index==0 → "burst"（优先耗尽高价大招，执行器每回合扫描顺位保证只要一发动就抢先）；index==最后一槽
## → "sustain"（把高价大招压到最低优先级，被更常驻的填充技能挡在前面、显著更少触发）。**结构判定，不
## 硬编码技能 id**——任意技能组合改走本函数，只要"最贵的那招"落在两端即可判别。<2 槽/并列最高值不落
## 两端/缺 skill（前置内容未成型）→ ""（非资源曲线载体，不构成 #8a 判别，fail-soft 同 _derive_config_naive）。
static func _derive_resource_curve(lo: LoadoutDef, libs: Dictionary) -> String:
	if lo.slots.size() < 2:
		return ""
	var skills: Dictionary = libs.get("skills", {})
	var max_cost := -1
	var max_idx := -1
	var tie := false
	for i in lo.slots.size():
		var sd: Dictionary = lo.slots[i]
		var skill: SkillDef = skills.get(String(sd.get("skill_id", "")), null)
		if skill == null:
			return ""
		var cost: int = skill.qi_cost
		if cost > max_cost:
			max_cost = cost
			max_idx = i
			tie = false
		elif cost == max_cost:
			tie = true
	if tie or max_idx < 0:
		return ""
	if max_idx == 0:
		return "burst"
	if max_idx == lo.slots.size() - 1:
		return "sustain"
	return ""


## 玩家 loadout 是否「debuff 时序」变体（断言 #8a 判别位，P0-B）：找出首个 **action_type!="buff"**、带
## apply_status 效果的技能槽位（"debuff" 特指伤害招附带的状态效果，与 8b 的纯 buff 招互斥——见下
## `_derive_buff_timing`；exclude action_type=="buff" 才使两判别位由 action_type 天然二分，不需要
## `_cross_assert_8` 再额外查交叉字段排他），index==0 → "early"（AoE debuff 优先，从第 1 回合起就持续
## 压制）；index>0 → "late"（被更高优先级的填充技能长期挡住出手权，debuff 迟迟不落地，极端情形下终局不
## 落地——即 STATUS_EFFECTS 设计所指「阈值消耗位置」同族现象的可纯内容验证版）。无此类技能 → ""。
static func _derive_debuff_timing(lo: LoadoutDef, libs: Dictionary) -> String:
	var skills: Dictionary = libs.get("skills", {})
	for i in lo.slots.size():
		var sd: Dictionary = lo.slots[i]
		var skill: SkillDef = skills.get(String(sd.get("skill_id", "")), null)
		if skill == null or skill.action_type == "buff":
			continue
		for e in skill.effects:
			var ed: Dictionary = e
			if String(ed.get("type", "")) == "apply_status":
				return "early" if i == 0 else "late"
	return ""


## 玩家 loadout 是否「buff 时序」变体（断言 #8b 判别位，P0-B）：找出首个 `action_type=="buff"` 的技能
## 槽位（P0-B #8b 首次真正消费 SkillDef.action_type——此前只加载校验、从未被执行器/结算读过），
## index==0 → "early"（buff 每次 CD 好就优先刷新，全程覆盖）；index>0 → "late"（被更高优先级的填充
## 技能长期挡住出手权，覆盖骤降——`skill.blade.pofeng_dao`（cd1，几乎每回合可用）压在前面时会把它
## 顶到几乎 0% 触发率，同 debuff 时序的既有坑）。无此类技能 → ""（非 buff 时序载体）。
static func _derive_buff_timing(lo: LoadoutDef, libs: Dictionary) -> String:
	var skills: Dictionary = libs.get("skills", {})
	for i in lo.slots.size():
		var sd: Dictionary = lo.slots[i]
		var skill: SkillDef = skills.get(String(sd.get("skill_id", "")), null)
		if skill != null and skill.action_type == "buff":
			return "early" if i == 0 else "late"
	return ""


## 遭遇是否 net-gated：任一敌方单位的 loadout 含一招「apply_status 到 immobilize 域状态」。immobilize 域取自
## libs["immobilize"]（StatusDef.immobilize 派生，ST3 唯一权威）——**不硬编码 net id**，与装配器撤离门注入同源。
## 缺 loadout/skill（前置内容未成型）静默跳过（fail-soft，同 _build_meta 读 loadout 惯例）。
static func _derive_net_gated(setup: EncounterSetup, libs: Dictionary) -> bool:
	var immobilize: Dictionary = {}
	for sid in (libs.get("immobilize", []) as Array):
		immobilize[sid] = true
	if immobilize.is_empty():
		return false
	var loadouts: Dictionary = libs.get("loadouts", {})
	var skills: Dictionary = libs.get("skills", {})
	for u in setup.units:
		var ud: Dictionary = u
		if String(ud["side"]) == "player":
			continue
		var lo: LoadoutDef = loadouts.get(String(ud["loadout_id"]), null)
		if lo == null:
			continue
		for slot in lo.slots:
			var skill: SkillDef = skills.get(String((slot as Dictionary).get("skill_id", "")), null)
			if skill == null:
				continue
			for e in skill.effects:
				var ed: Dictionary = e
				if String(ed.get("type", "")) == "apply_status" and immobilize.has(String(ed.get("status", ""))):
					return true
	return false


# ---------- 逐场 report 精简 ----------

## 默认只留摘要级字段（控体积）；--keep-events 追加 events，--full 追加 final_state。
static func _trim(rep: Dictionary, seed: int, keep_events: bool, full: bool) -> Dictionary:
	var out := {
		"seed": seed,
		"result": rep.get("result", ""),
		"turns": rep.get("turns", 0),
		"objective_result": rep.get("objective_result", ""),
		"final_state_hash": rep.get("final_state_hash", ""),
		"summary": rep.get("summary", {}),
	}
	if keep_events:
		out["events"] = rep.get("events", [])
	if full:
		out["final_state"] = rep.get("final_state", {})
	return out


# ---------- 落盘 / 输出 ----------

static func _md_path(out_path: String) -> String:
	if out_path.to_lower().ends_with(".json"):
		return out_path.substr(0, out_path.length() - 5) + ".md"
	return out_path + ".md"


static func _write_text(path: String, text: String) -> bool:
	var f := FileAccess.open(path, FileAccess.WRITE)
	if f == null:
		push_error("SimRunner: 无法写入 %s（FileAccess 错误 %d）" % [path, FileAccess.get_open_error()])
		return false
	f.store_string(text)
	f.close()
	return true


func _fail(msg: String) -> void:
	push_error("SimRunner: " + msg)
	print("[sim] 失败：", msg)
	quit(1)


func _print_summary(scenario: String, base_seed: int, runs: int, elapsed_ms: int, agg: Dictionary, out_path: String, md_path: String, det_checked: int, det_identical: int) -> void:
	print("=== combat_lab --sim %s ===" % scenario)
	print("engine       : ", Engine.get_version_info()["string"])
	print("seeds        : %d..%d（runs=%d）" % [base_seed, base_seed + runs - 1, runs])
	print("耗时         : %d ms（%d 场 + %d 抽检二次 resolve）" % [elapsed_ms, runs, det_checked])
	var res: Dictionary = agg["results"]
	print("结局分布     : win=%d lose=%d escape=%d timeout=%d error=%d" % [
		int(res.get("win", 0)), int(res.get("lose", 0)), int(res.get("escape", 0)), int(res.get("timeout", 0)), int(res.get("error", 0))])
	print("中位回合     : %d" % int(agg["turns"]["median"]))
	print("① 扫荡等价   : %d/%d 抽检 final_state_hash 一致" % [det_identical, det_checked])
	print("② Action标注 : %d/%d decision 带来源+rule_fire" % [int(agg["decisions"]["total"]) - int(agg["decisions"]["unannotated"]), int(agg["decisions"]["total"])])
	print("JSON         : ", out_path)
	print("报告 md      : ", md_path)


func _print_matrix_summary(cells: Array, matrix: Dictionary, elapsed_ms: int, out_path: String, md_path: String) -> void:
	var cov: Dictionary = matrix["coverage"]
	print("=== combat_lab --matrix（九断言扫描）===")
	print("engine       : ", Engine.get_version_info()["string"])
	print("格覆盖       : %d/%d（%d 批次）" % [int(cov["covered_count"]), int(cov["total"]), cells.size()])
	print("总耗时       : %d ms" % elapsed_ms)
	for a in (matrix["assertions"] as Array):
		var ad: Dictionary = a
		print("断言 #%d      : %s（%s）" % [int(ad["n"]), String(ad["verdict"]), String(ad["title"])])
	for iv in (matrix["invariants"] as Array):
		var ivd: Dictionary = iv
		print("不变量 %d     : %s（%s）" % [int(ivd["n"]), String(ivd["verdict"]), String(ivd["measured"])])
	print("JSON         : ", out_path)
	print("报告 md      : ", md_path)


func _print_usage(err: String) -> void:
	if not err.is_empty():
		print("[sim] 参数错误：", err)
	print("用法：godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- \\")
	print("        --sim <scenario> --seed <n> --runs <k> --out <abs.json> [--keep-events] [--full]")
	print("      godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- \\")
	print("        --matrix --seed <n> --runs <每格场次> --out <abs.json>")
	print("  --sim   单场模式：scenario 文件名（data/encounters/<scenario>.json，如 duel_standoff）")
	print("  --matrix 矩阵模式：扫 data/encounters/ 全部 scenario 逐格跑批 + 跨格断言（C8）")
	print("  --seed  基础种子（默认 %d；第 i 场用 seed+i）" % DEFAULT_SEED)
	print("  --runs  场次（正整数；单场默认 %d，矩阵每格默认 %d）" % [DEFAULT_RUNS, DEFAULT_MATRIX_RUNS])
	print("  --out   输出 JSON 绝对路径（同名 .md 聚合报告写在旁边）")
	print("  --keep-events  逐场保留完整 events[]（仅 --sim；默认剥离，控体积）")
	print("  --full         逐场保留 final_state（仅 --sim；调试用，量大）")
