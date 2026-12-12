class_name SimAnalysis
extends RefCounted
## 批量模拟聚合分析（combat_lab C7c）。把一批 BattleReport（BattleSim.resolve_with 逐场产出）折算为
## **聚合统计 + 九条机制断言 / 三条结构不变量的自动标注**，并渲染人读 `report.md`。纯静态、纯数据、
## 不依赖 Node/场景树——与 sim core 同纪律（CLI 编排归 sim_runner.gd）。**读盘的三处例外**：
## `load_case_manifest` / `load_archetype_roles`（分析层身份声明，既有）与 `scan_resolution_surface`
## （不变量③ 的源码门，X5C 加）——都是 `FileAccess`/`DirAccess`，不碰场景树，不产状态。
##
## **本段只「计算并标注」，不调参**（SPEC/BACKLOG：断言不达标 → 只报数，改常量是 C8）。单场 `--sim <scenario>`
## 只覆盖矩阵 `{1v1,1v3,1v6}×{normal,master}×{3 拓扑}×{kill,breakout}` 的一格，故九断言里**跨格对照/需未建内容**
## 的项标 `不适用`（注明缺什么），本 scenario 能算出的项给实测值 + 结论（pass/fail/measured）。
##
## **全整数纪律**（CLAUDE.md #3）：概率/比率用万分比（bp）整数，阈值比较（如 <10% = <1000bp）走整数，
## 避免浮点阈值抖动；均值/占比用「厘」（centi=×100）整数承载，仅在 markdown 里格式化为 "9.20%" / "12.34"。
## 报告是人读产物、非 sim 状态（不入 Reducer / 不喂 StateHash），故此处整数是纪律自洽而非硬约束边界。
##
## 用法（流式累加，sim_runner 逐场喂）：
##   var acc := SimAnalysis.new_accumulator()
##   for rep in reports: SimAnalysis.accumulate(acc, rep)
##   var agg := SimAnalysis.finalize(acc, meta)     # meta 见 sim_runner._build_meta
##   var md  := SimAnalysis.render_markdown(agg, meta)

const BP_MAX: int = 10000

# 断言 #2/#3 单格阈值（bp）。#2 = 非 net 温和 breakout 基线 escape ∈ [30%,60%]；#3 = master 备战 breakout
# win+escape ≥ 70%。两条同为 breakout·有 exit 格，靠 grade 判别位分派（normal→#2 / master→#3，见 _eval_assertions）。
const ASSERT2_ESCAPE_MIN_BP: int = 3000     # #2 escape 率下限 30%
const ASSERT2_ESCAPE_MAX_BP: int = 6000     # #2 escape 率上限 60%
const ASSERT3_MIN_COMBINED_BP: int = 7000   # #3 win+escape 下限 70%（master+备战 应可靠脱困/取胜）

# ---- 断言/不变量结论标记（纯文本，report.md 人读；非 golden 故不钉 ASCII）----
const V_PASS: String = "通过"
const V_FAIL: String = "未达"
const V_MEASURED: String = "实测"      # 有测值但无固定阈值 / 阈值待定标（C8）
const V_NA: String = "不适用"          # 需跨格对照或未建内容，本 scenario 无法评估

const RESULT_KEYS: PackedStringArray = ["win", "lose", "escape", "timeout", "error"]


# ---------- 流式累加器 ----------

## 新建空累加器。字段全零/空——accumulate 逐场就地累加，finalize 汇总。
static func new_accumulator() -> Dictionary:
	return {
		"n": 0,
		"results": {"win": 0, "lose": 0, "escape": 0, "timeout": 0, "error": 0},
		"turns": [],                        # Array[int]，中位数需全量（几百个 int，廉价）
		"turns_sum": 0,
		"objective_success": 0,
		"player_hits_taken": 0,             # target 为玩家单位的 hit 事件数
		"enemy_hits_taken": 0,
		"turns_nonerror_sum": 0,            # 命中率的分母：非错误场的总回合
		"casualty_player_sum": 0,
		"casualty_enemy_sum": 0,
		"passive_fires": 0,
		"decisions_total": 0,
		"decisions_unannotated": 0,         # 缺 source/row_id/rule_fire 的 decision（不变量②）
		"reports_stamped": 0,               # 带 BattleSim 报告指纹的非错误场（不变量③ 的实测面）
		"skip_reasons": {},                 # reason -> 次数（rule_fire outcome=skipped）
		"sample_loss": null,                # 第一场非胜（lose/timeout）报告的精简归因样本
	}


## 累加一场 BattleReport（须为**完整** report——含 events/final_state/summary；trim 后的精简版缺字段会少算）。
## 错误报告（result 空）只计入 error 计数，跳过统计。
static func accumulate(acc: Dictionary, report: Dictionary) -> void:
	var result: String = String(report.get("result", ""))
	if result.is_empty() or report.has("error"):
		acc["results"]["error"] = int(acc["results"]["error"]) + 1
		acc["n"] = int(acc["n"]) + 1
		return

	acc["n"] = int(acc["n"]) + 1
	if not acc["results"].has(result):
		acc["results"][result] = 0
	acc["results"][result] = int(acc["results"][result]) + 1

	if has_battle_sim_fingerprint(report):
		acc["reports_stamped"] = int(acc["reports_stamped"]) + 1

	var turns: int = int(report.get("turns", 0))
	(acc["turns"] as Array).append(turns)
	acc["turns_sum"] = int(acc["turns_sum"]) + turns
	acc["turns_nonerror_sum"] = int(acc["turns_nonerror_sum"]) + turns

	if String(report.get("objective_result", "")) == "success":
		acc["objective_success"] = int(acc["objective_success"]) + 1

	var summary: Dictionary = report.get("summary", {})
	var cas: Dictionary = summary.get("casualties", {})
	acc["casualty_player_sum"] = int(acc["casualty_player_sum"]) + int(cas.get("player", 0))
	acc["casualty_enemy_sum"] = int(acc["casualty_enemy_sum"]) + int(cas.get("enemy", 0))

	# 单位 id → side 映射（events 只带 id，受击方阵营从终态单位取；T1 单位阵营不变）。
	var side_of: Dictionary = {}
	var fs: Dictionary = report.get("final_state", {})
	var units: Dictionary = fs.get("units", {})
	for uid in units:
		side_of[uid] = String((units[uid] as Dictionary).get("side", ""))

	for e in (report.get("events", []) as Array):
		var ev: Dictionary = e
		var etype: String = String(ev.get("type", ""))
		match etype:
			"hit":
				var tside: String = side_of.get(String(ev.get("target", "")), "")
				if tside == "player":
					acc["player_hits_taken"] = int(acc["player_hits_taken"]) + 1
				elif tside == "enemy":
					acc["enemy_hits_taken"] = int(acc["enemy_hits_taken"]) + 1
			"passive":
				if bool(ev.get("fired", false)):
					acc["passive_fires"] = int(acc["passive_fires"]) + 1
			"decision":
				acc["decisions_total"] = int(acc["decisions_total"]) + 1
				var annotated: bool = not String(ev.get("source", "")).is_empty() \
					and not String(ev.get("row_id", "")).is_empty() \
					and ev.has("rule_fire") and ev["rule_fire"] is Array
				if not annotated:
					acc["decisions_unannotated"] = int(acc["decisions_unannotated"]) + 1
				for rf in (ev.get("rule_fire", []) as Array):
					var rfd: Dictionary = rf
					if String(rfd.get("outcome", "")) == "skipped":
						var reason: String = String(rfd.get("reason", "unknown"))
						acc["skip_reasons"][reason] = int((acc["skip_reasons"] as Dictionary).get(reason, 0)) + 1

	if acc["sample_loss"] == null and (result == "lose" or result == "timeout"):
		acc["sample_loss"] = {
			"seed": int(report.get("seed", 0)),
			"result": result,
			"turns": turns,
			"key_events": (summary.get("key_events", []) as Array).duplicate(true),
		}


# ---------- 汇总 ----------

## 折算聚合指标 + 断言/不变量标注。meta 见 sim_runner._build_meta（scenario 分类 + 拓扑 + determinism 抽检）。
static func finalize(acc: Dictionary, meta: Dictionary) -> Dictionary:
	var n: int = int(acc["n"])
	var effective: int = n - int(acc["results"]["error"])   # 非错误场（率的分母）
	var rates: Dictionary = {}
	for k in RESULT_KEYS:
		rates[k] = _rate_bp(int(acc["results"].get(k, 0)), effective)

	var turns_sorted: Array = (acc["turns"] as Array).duplicate()
	turns_sorted.sort()
	var turn_stats: Dictionary = {
		"min": turns_sorted[0] if not turns_sorted.is_empty() else 0,
		"max": turns_sorted[-1] if not turns_sorted.is_empty() else 0,
		"median": _median(turns_sorted),
		"mean_centi": _mean_centi(int(acc["turns_sum"]), turns_sorted.size()),
	}

	var turns_nz: int = int(acc["turns_nonerror_sum"])
	var agg: Dictionary = {
		"n": n,
		"effective": effective,
		"results": (acc["results"] as Dictionary).duplicate(),
		"rates": rates,
		"objective_success_bp": _rate_bp(int(acc["objective_success"]), effective),
		"turns": turn_stats,
		"hits": {
			"player_total": int(acc["player_hits_taken"]),
			"enemy_total": int(acc["enemy_hits_taken"]),
			"player_per_battle_centi": _mean_centi(int(acc["player_hits_taken"]), effective),
			"enemy_per_battle_centi": _mean_centi(int(acc["enemy_hits_taken"]), effective),
			"player_per_turn_centi": _mean_centi(int(acc["player_hits_taken"]), turns_nz),
		},
		"casualties": {
			"player_per_battle_centi": _mean_centi(int(acc["casualty_player_sum"]), effective),
			"enemy_per_battle_centi": _mean_centi(int(acc["casualty_enemy_sum"]), effective),
		},
		"passive_fires_total": int(acc["passive_fires"]),
		"decisions": {"total": int(acc["decisions_total"]), "unannotated": int(acc["decisions_unannotated"])},
		# 不变量③ 的实测面：分母 = 非错误场，分子 = 带 BattleSim 报告指纹的场（见 has_battle_sim_fingerprint）。
		"report_provenance": {"stamped": int(acc["reports_stamped"]), "total": effective},
		"skip_reasons": (acc["skip_reasons"] as Dictionary).duplicate(),
		"sample_loss": acc["sample_loss"],
	}
	agg["assertions"] = _eval_assertions(agg, meta)
	agg["invariants"] = _eval_invariants(agg, meta)
	return agg


# ---------- 九条机制断言（SPEC §机制验收）----------

## 每条 → {n, title, cell, criterion, measured, verdict, note}。跨格/需未建内容者 verdict=不适用（注缺什么）。
static func _eval_assertions(agg: Dictionary, meta: Dictionary) -> Array:
	var stance: String = String(meta.get("player_stance", ""))
	var pc: int = int(meta.get("player_count", 0))
	var et: int = int(meta.get("enemy_total", 0))
	var objective: String = String(meta.get("objective", ""))
	var has_exit: bool = bool(meta.get("arena_has_exit", false))
	var surrounded: bool = bool(meta.get("player_surrounded", false))
	var net_gated: bool = bool(meta.get("player_net_gated", false))
	var grade: String = String(meta.get("player_grade", "normal"))   # build 档位判别位（normal→#2 / master→#3）
	# manifest 显式声明的矩阵归格（"off_matrix"/"cell"/缺省）——P0-B 修复：单批门 #1（及未来同族门）此前
	# 只读 grade 判别「是否常规硬刚基线」，不认 manifest 声明，故 grade=normal 的 off-matrix 实验内容
	# （如 #8a 的资源曲线载体）会被误吞进 #1 rollup。见下方 gate。
	var matrix_role: String = String(meta.get("manifest_matrix_role", ""))
	var out: Array = []

	# 1) normal + kill 方针 1v6 硬刚胜率 < 10%（SPEC #1 明定 normal）。**grade==normal gate**：
	#    master/legend/control 的 1v6·kill 内容（如传奇 build 打 1v6 = build 多样性断言的失效格正例）
	#    高胜率**是设计意图**，若无本 gate 会把「normal 硬刚应 <10%」误判 FAIL 并污染 rollup
	#    （codex review High1；与 #2/#5 的 grade gate 同族——F2 那轮只补了 #2/#5，#1 漏网）。**同理排除
	#    manifest 显式声明 off_matrix 的 grade=normal 内容**（P0-B 实测发现：#8a 的 `curve_1v6_{burst,sustain}`
	#    是资源曲线研究载体、非硬刚基线，manifest 已声明 off_matrix，#1 单批门理应同样尊重这份声明——不能
	#    只有 classify_cell/跨格分组读 manifest，单批门却漏网）。
	if stance == "kill" and pc == 1 and et >= 6 and objective == "defeat" and grade == "normal" and matrix_role != "off_matrix":
		var wr: int = int(agg["rates"]["win"])
		out.append(_a(1, "normal+kill 1v6 硬刚胜率 < 10%", "1v6·normal·kill·defeat", "玩家胜率 < 10%",
			"%s（%d/%d 胜）" % [_pct(wr), int(agg["results"]["win"]), int(agg["effective"])],
			V_PASS if wr < 1000 else V_FAIL, ""))
	elif stance == "kill" and pc == 1 and et >= 6 and objective == "defeat":
		var reason: String = ("manifest 声明 off_matrix（非硬刚基线，见该 case 的 matrix_role）" if matrix_role == "off_matrix"
			else "grade=%s（非 normal）" % grade)
		out.append(_na(1, "normal+kill 1v6 硬刚胜率 < 10%", "1v6·normal·kill·defeat",
			"本批%s → 高胜率是设计意图（强 build 的 1v6 表现归 #3/build 多样性断言）；#1 只认 normal 硬刚基线" % reason))
	else:
		out.append(_na(1, "normal+kill 1v6 硬刚胜率 < 10%", "1v6·normal·kill·defeat",
			"本 scenario 非 1v6·kill·defeat（player_count=%d enemy_total=%d stance=%s objective=%s）" % [pc, et, stance, objective]))

	# 2) normal + breakout + 有 exit + 非 net-gated：escape 率 30–60%（COMBAT_DESIGN §5.2）。三重 gate：
	#    ① grade==normal——master 备战 breakout 判在 #3（win+escape≥70%），非 #2 的 escape 带，否则 master 格
	#       被 [30,60] 误判成 FAIL 污染 rollup（对抗审查 F2）；
	#    ② 非 net-gated——net-gated breakout 的 escape 被 net **by design** 压到 30% 以下 = 断言 #5 的压力载体，
	#       判它落 [30,60] 是范畴错误 → 归 #5；
	#    #2 判在**非 net·normal 温和基线**（STATUS「既非集火极端、亦非被网封死、亦非备战精英」）。
	if stance == "breakout" and has_exit and grade == "normal" and not net_gated:
		var er: int = int(agg["rates"]["escape"])
		out.append(_a(2, "normal+breakout+exit escape 率 30–60%", "有 exit·非 net·normal·breakout", "escape 率 ∈ [30%,60%]",
			"%s（%d/%d 脱离）" % [_pct(er), int(agg["results"]["escape"]), int(agg["effective"])],
			V_PASS if er >= ASSERT2_ESCAPE_MIN_BP and er <= ASSERT2_ESCAPE_MAX_BP else V_FAIL, ""))
	elif stance == "breakout" and has_exit and grade == "master":
		out.append(_na(2, "normal+breakout+exit escape 率 30–60%", "有 exit·非 net·normal·breakout",
			"本批 grade=master → 判在断言 #3（master+备战 win+escape≥70%）；#2 只认 normal 温和基线"))
	elif stance == "breakout" and has_exit and net_gated:
		out.append(_na(2, "normal+breakout+exit escape 率 30–60%", "有 exit·非 net·normal·breakout",
			"本批 net-gated（有捕网敌）= 断言 #5 压力载体（escape 被 net 压低 by design）→ #2 判在非 net 温和基线"))
	else:
		out.append(_na(2, "normal+breakout+exit escape 率 30–60%", "有 exit·非 net·normal·breakout",
			"需 normal grade + breakout stance + 有 exit + 非 net-gated（温和突围基线）的批次"))

	# 3) master + 备战 loadout + breakout：win+escape ≥ 70%（COMBAT_DESIGN §5.3）。备战 = 消耗品/情报/拓扑选择权
	#    落为 setup 字段（起手 buff status / intel_level / 拓扑选择）；grade=master 从玩家 loadout 派生（与 #2 同为
	#    breakout·有 exit 格，靠 grade 判别位分派）。master 备战精英应可靠取胜或脱困 → win+escape 合并 ≥ 70%。
	if stance == "breakout" and has_exit and grade == "master":
		var wr3: int = int(agg["rates"]["win"])
		var er3: int = int(agg["rates"]["escape"])
		var combined3: int = wr3 + er3
		out.append(_a(3, "master+备战+breakout：win+escape ≥ 70%", "master·breakout·有 exit", "win+escape ≥ 70%",
			"%s（win %s + escape %s，%d 场）" % [_pct(combined3), _pct(wr3), _pct(er3), int(agg["effective"])],
			V_PASS if combined3 >= ASSERT3_MIN_COMBINED_BP else V_FAIL, ""))
	else:
		out.append(_na(3, "master+备战+breakout：win+escape ≥ 70%", "master·breakout·有 exit",
			"需 grade=master + breakout stance + 有 exit 的备战精英批次（grade 从玩家 loadout 派生）"))

	# 4) 1v3 对 1v1 受击比 > 3
	out.append(_a4(agg, meta, pc, et))

	# 5) [优先集火捕网手] vs 默认目标规则：escape 率差 ≥ 20pp（单批只报本批 escape + 集火/默认属性，差值需跨批相减）。
	#    仅 net-gated·normal breakout 是 #5 载体（net 是被集火/被留活的锁源）——非 net 温和基线归 #2、master 备战归 #3，
	#    均不参与 #5 配对（grade gate 防 master net-gated 格按文件名序挤进 #5 配对，对抗审查 F2）。
	if stance == "breakout" and has_exit and net_gated and grade == "normal":
		var er5: int = int(agg["rates"]["escape"])
		var focuses5: bool = bool(meta.get("player_focuses_controller", false))
		out.append(_a(5, "集火捕网手 vs 默认：escape 率差 ≥ 20pp", "两 loadout 变体对照",
			"escape(集火) − escape(默认) ≥ 20pp（跨批对照）",
			"本批（%s目标规则）escape %s（%d/%d 脱离）" % ["集火 controller" if focuses5 else "默认", _pct(er5), int(agg["results"]["escape"]), int(agg["effective"])],
			V_MEASURED, "escape 率差需 [集火 controller] 与 [默认] 两批相减（跨格对照，--matrix）"))
	else:
		out.append(_na(5, "集火捕网手 vs 默认：escape 率差 ≥ 20pp", "两 loadout 变体对照",
			"需 net-gated（有捕网敌）的 [优先集火 controller] 与默认目标规则两份 loadout + escape seed（跨格对照，--matrix/内容 session）"))

	# 6) surrounded（邻接 ≥2 敌方接触边）回合受击显著更高
	out.append(_a(6, "surrounded 回合受击显著更高", "被围侧 vs 未被围侧",
		"被围侧回合受击 > 未被围侧", "本批玩家%s被围·每回合受击 %s 次" % ["" if surrounded else "未", _centi(int(agg["hits"]["player_per_turn_centi"]))],
		V_MEASURED, "对照侧（%s被围）需另一 arena 批次，跨格对照见 C8" % ["未" if surrounded else ""]))

	# 7) 认真配置 vs 朴素配置：结果差 ≥ 25pp（单批只报本批 objective 达成 + config 判别位，差值需跨批相减）。
	#    判别 = player_config_naive（玩家 loadout 每槽是否全用 skill 默认目标规则 = 钉死定义「L0 模板+默认目标规则」）。
	var config_naive7: bool = bool(meta.get("player_config_naive", false))
	out.append(_a(7, "认真配置 vs 朴素配置：结果差 ≥ 25pp", "两配置对照",
		"objective 达成率(认真) − (朴素 L0) ≥ 25pp（跨批对照）",
		"本批（%s配置）objective 达成 %s" % ["朴素 L0" if config_naive7 else "认真", _pct(int(agg["objective_success_bp"]))],
		V_MEASURED, "结果差需 [认真] 与 [朴素 L0 默认目标规则] 两批相减（跨格对照，--matrix）"))

	# 8) 技能顺序重排能改变结果
	out.append(_na(8, "技能顺序重排能改变结果", "重排 loadout 三案例",
		"需 buff 时序 / 阈值消耗位 / 资源曲线 三份重排 loadout 变体对照（跨格，C8/内容 session）"))

	# 9) farm 遭遇中位战斗 ≤ N 回合（N 首轮定标）
	if objective == "defeat":
		out.append(_a(9, "farm 遭遇中位战斗 ≤ N 回合", "defeat·farm", "中位回合 ≤ N（N 首轮定标，C8 调）",
			"中位 %d 回合（min %d / mean %s / max %d）" % [int(agg["turns"]["median"]), int(agg["turns"]["min"]), _centi(int(agg["turns"]["mean_centi"])), int(agg["turns"]["max"])],
			V_MEASURED, "N 阈值待 C8 定标；本段只报中位"))
	else:
		out.append(_na(9, "farm 遭遇中位战斗 ≤ N 回合", "defeat·farm",
			"本 scenario objective=%s（非 farm 歼灭）" % objective))
	return out


## 断言 4：受击比需 1v1 与 1v3 两批对照，单批只能报「本批玩家每回合受击」（口径定案 C8.1）。
static func _a4(agg: Dictionary, _meta: Dictionary, pc: int, et: int) -> Dictionary:
	var matchup: String = "%dv%d" % [pc, et]
	return _a(4, "1v3 对 1v1 每回合受击比 ≥ 3", "1v3 与 1v1 两批对照", "每回合受击(1v3)/每回合受击(1v1) ≥ 3",
		"本批(%s)玩家每回合受击 %s 次" % [matchup, _centi(int(agg["hits"]["player_per_turn_centi"]))],
		V_MEASURED, "每回合受击比需 1v1 与 1v3 两批相除（跨格对照，C8 矩阵）")


# ==================== 不变量③ 的两道真判据（源码门 + 报告指纹） ====================
#
# **它此前是一个永远不会红的断言**：verdict 是字面量 `V_PASS`，note 写「结构保证：sim_runner 只调
# BattleSim.resolve_with」，而渲染器又不渲染不变量的 note —— 于是留档里它与①②（真做了比对、能判 FAIL）
# 并排显示为同样的「通过」，读报告的人分不出哪一行被检查过。更糟的是它声称的性质（**全工程**唯一结算
# 路径、无简化估算器，SPEC §机制验收 / ADR-0005 §3）比它的证据（**本文件**只调了 resolve_with）大得多。
# 病历见 `reports/x5_overclaim_audit.md` M9、`reports/d23_weak_assertion_audit.md`。
#
# 现在它由两道各自能红的判据合取而成：
#
# **③-a 源码门**（`scan_resolution_surface`）——手法抄本仓已有的两道同族门
# （`test_loop_sim.test_the_sim_never_resolves_a_battle_itself` / `test_skeleton_main.
# test_no_screen_holds_a_battle_resolution_entry_point`）：那两道守的是「harness/屏没有第二个结算入口」，
# 这道守的是「结算入口面本身没有第二个实现」。三条判据见函数 doc。
#
# **③-b 报告指纹**（`has_battle_sim_fingerprint`）——喂进 `accumulate` 的每一份报告都得是
# `BattleSim._build_report` 的产物：schema 版本对得上、顶层键一个不缺、且 `final_state_hash` 与
# 它自己的 `final_state` **重算得出**。一个「简化」估算器要骗过第三条，就得先造出一份完整 canonical
# 终态再按 core 的编码 hash 一遍——那已经不叫简化了。这一条把「实测」列从恒真的场次数
# （旧文案「N 场全经 resolve_with」= `agg["effective"]` 的复述）换成一个**分子可以小于分母**的比。
#
# **这两道门守不住什么**（过度声称比漏检更坏，故写在这里也写进 report 的 note）：
#   ① 只扫 `godot/labs/combat_lab/`——其他 lab 的战斗消费方（如 `skeleton_lab/main.gd` 的
#      `BattleSim.resolve`）归各自 lab 的源码门，本门一个字都没说；
#   ② 别名与反射（`var bs := BattleSim` / `call("resolve_xxx")`）扫不出来——同 check_lab_boundary 自认的边界；
#   ③ 刻意把完整报告形状连同自洽 `final_state_hash` 一起伪造出来的估算器，指纹认不出来；
#   ④ ADR-0005 §3 里另两个消费方（庙算 / 演武场）**今天根本没建**，对不存在的消费方本门无从起判。

## ③-a 扫描面：结算本体 / combat_lab 根 / sim harness 目录 / 唯一 harness 驱动器。
const BATTLE_SIM_SRC: String = "res://labs/combat_lab/battle_sim.gd"
const COMBAT_LAB_DIR: String = "res://labs/combat_lab/"
const SIM_HARNESS_DIR: String = "res://labs/combat_lab/sim/"
const SIM_RUNNER_SRC: String = "res://labs/combat_lab/sim/sim_runner.gd"

## CONTRACT.md §核心入口 钉死的三条公共结算入口 = 「唯一结算路径」的可判定形式。
## **改这个集合必须先改 CONTRACT.md**（门与契约同源，防「红了就加一行白名单」）。
const RESOLUTION_ENTRIES: PackedStringArray = ["resolve", "resolve_probe", "resolve_with"]
## 唯一结算核（三个入口最终都得汇到它）。
const RESOLVE_CORE: String = "_resolve_core"
## sim harness（`sim/` 目录）再收紧一档：批量推演只准走注入内容版。
const HARNESS_ENTRY: String = "resolve_with"

## 反空转下界（一道扫不到东西的门恒绿 = 没有门，journal 2026-07-26「门的可达性」）。
const MIN_BATTLE_SIM_CODE_LINES: int = 200     # 实测 ~1240 行
const MIN_SCANNED_GD: int = 10                 # 实测 19 份

## `BattleSim._build_report` 的顶层键全集（S3 战果投影后为 12 个）。少一个 = 这份报告不是它产的。
const REPORT_FINGERPRINT_KEYS: PackedStringArray = [
	"schema_version", "encounter_id", "topology_id", "seed", "result", "turns",
	"objective_result", "final_state_hash", "summary", "outcome", "events", "final_state",
]


## ③-a：扫源码，回答「结算路径是不是只有一条」。返回
## `{ok: bool, violations: Array[String], entries: Array[String], scanned: Array[String]}`。
##
## 三条判据（任一违反 → `ok=false` → 不变量③ 判 V_FAIL）：
##   ① **结算核唯一**：`battle_sim.gd` 里 `_resolve_core` 恰好声明一次；
##   ② **入口面钉死**：该文件所有 `static func resolve*` 的名字集合 == `RESOLUTION_ENTRIES`，且每个入口
##      体内都追得到 `_resolve_core(`（或转调另一个白名单入口）——**新增一个不汇入结算核的
##      `resolve_fast` 估算器即红**；
##   ③ **调用方无旁路**：combat_lab 下每份 `.gd`（除结算本体自身）里所有 `BattleSim.<名>(` **调用**
##      （带括号，故常量引用如 `BattleSim.BASE_HIT_BP` 不算）的名字须 ∈ `RESOLUTION_ENTRIES`；
##      `sim/` 目录再收紧到只准 `HARNESS_ENTRY`。
##
## **反空转四条**（journal 2026-07-26：门的正确性与门的可达性是两件事）：读不到结算本体 / 代码行数不足 /
## 扫到的 `.gd` 少于下界 / 扫不到 `sim_runner.gd` 或它里面根本没有 `BattleSim.resolve_with(` —— 任一即判违规，
## 不给「扫了个空集所以没找到违规」留门。
##
## 注释一律剥掉（`#` 之后），否则本文件与 `battle_sim.gd` 的中文注释里那些 `BattleSim.resolve_with` 字样
## 会自我误报——同两道先例的处置。
static func scan_resolution_surface() -> Dictionary:
	var violations: Array = []
	var entries: Array = []

	# ---- ①② 结算本体自身 ----
	var core_lines: Array = _code_lines(BATTLE_SIM_SRC)
	if core_lines.size() < MIN_BATTLE_SIM_CODE_LINES:
		violations.append("读不到结算本体或行数异常（%s：%d 行 < %d）——扫不到东西的门恒绿，故此处即判违规"
			% [BATTLE_SIM_SRC, core_lines.size(), MIN_BATTLE_SIM_CODE_LINES])
	else:
		var core_decls: int = 0
		for fname in _declared_funcs(core_lines):
			if String(fname) == RESOLVE_CORE:
				core_decls += 1
			elif String(fname).begins_with("resolve"):
				entries.append(String(fname))
		entries.sort()
		if core_decls != 1:
			violations.append("`%s` 在 %s 里声明了 %d 次（须恰好 1 次 = 唯一结算核）"
				% [RESOLVE_CORE, BATTLE_SIM_SRC, core_decls])
		var expected: Array = []
		for e in RESOLUTION_ENTRIES:
			expected.append(String(e))
		expected.sort()
		if entries != expected:
			violations.append("结算入口面漂移：实测 %s，CONTRACT §核心入口 钉死 %s（新增/改名结算入口须先改 CONTRACT）"
				% [entries, expected])
		var bodies: Dictionary = _func_bodies(core_lines)
		for e in entries:
			if not _reaches_resolve_core(String(bodies.get(e, "")), String(e)):
				violations.append("入口 `%s` 体内追不到 `%s(`、也没转调另一个白名单入口——这正是「旁路简化估算器」的形状"
					% [e, RESOLVE_CORE])

	# ---- ③ combat_lab 调用方 ----
	var scanned: Array = []
	_collect_gd(COMBAT_LAB_DIR, scanned)
	scanned.sort()
	if scanned.size() < MIN_SCANNED_GD:
		violations.append("只扫到 %d 份 combat_lab .gd（下界 %d）——扫描面塌了，判违规而非放行"
			% [scanned.size(), MIN_SCANNED_GD])
	var saw_runner: bool = false
	for path in scanned:
		var p: String = path
		if p == BATTLE_SIM_SRC:
			continue
		var in_harness: bool = p.begins_with(SIM_HARNESS_DIR)
		var lines: Array = _code_lines(p)
		if p == SIM_RUNNER_SRC:
			saw_runner = true
			if not "\n".join(lines).contains("BattleSim.%s(" % HARNESS_ENTRY):
				violations.append("%s 里没有 `BattleSim.%s(` 调用——批量 harness 不再经结算本体出报告"
					% [p, HARNESS_ENTRY])
		for i in lines.size():
			for called in _battle_sim_calls(String(lines[i])):
				var name: String = called
				var ok: bool = (name == HARNESS_ENTRY) if in_harness else RESOLUTION_ENTRIES.has(name)
				if not ok:
					violations.append("%s:%d 调 `BattleSim.%s(`——不在%s白名单内"
						% [p, i + 1, name, "sim harness（只准 %s）" % HARNESS_ENTRY if in_harness else "CONTRACT §核心入口 "])
	if not saw_runner:
		violations.append("扫描面里没有 %s——本门以为在守的那份 harness 不见了" % SIM_RUNNER_SRC)

	return {"ok": violations.is_empty(), "violations": violations, "entries": entries, "scanned": scanned}


## ③-b：这份报告是不是 `BattleSim._build_report` 的产物。三条合取，见本节头注。
## **顺序有意义**：先查键集与 schema 版本，通过了才重算 hash——否则合成/精简报告会把 `StateHash`
## 的 fail-loud push_error 刷进测试输出（gotcha：GUT 里未消费的 push_error = 红）。
static func has_battle_sim_fingerprint(report: Dictionary) -> bool:
	for k in REPORT_FINGERPRINT_KEYS:
		if not report.has(String(k)):
			return false
	if int(report["schema_version"]) != BattleSim.REPORT_SCHEMA_VERSION:
		return false
	if not (report["final_state"] is Dictionary):
		return false
	var declared: String = String(report["final_state_hash"])
	if declared.is_empty():
		return false
	return declared == StateHash.of(report["final_state"])


## 不变量③ 的**唯一**构造点（单格与矩阵共用——此前是两处各自写死的 `V_PASS`，正是漂移的温床）。
## verdict：源码门违规 → 未达；源码门过但本批 0 场有效报告 → **不适用**（报告面无从起判，与①②的
## 「未抽检 → 不适用」同档）；有报告但指纹不全 → 未达；两者皆过 → 通过。
static func _invariant3(stamped: int, total: int) -> Dictionary:
	var scan: Dictionary = scan_resolution_surface()
	var ok: bool = bool(scan["ok"])
	var verdict: String
	if not ok:
		verdict = V_FAIL
	elif total <= 0:
		verdict = V_NA
	elif stamped != total:
		verdict = V_FAIL
	else:
		verdict = V_PASS
	var measured: String
	if ok:
		measured = "源码门：%d 份 combat_lab .gd 扫过，入口 {%s} 全部汇入 %s，无旁路调用 · 报告面：%d/%d 场带 BattleSim 报告指纹" % [
			(scan["scanned"] as Array).size(), "、".join(scan["entries"] as Array), RESOLVE_CORE, stamped, total]
	else:
		measured = "源码门违规 %d 处：%s · 报告面：%d/%d 场带 BattleSim 报告指纹" % [
			(scan["violations"] as Array).size(), "；".join(scan["violations"] as Array), stamped, total]
	return {
		"n": 3, "title": "推演同构性（唯一结算路径，无简化估算器）",
		"measured": measured,
		"verdict": verdict,
		"note": "判据 = 源码门（结算核唯一 + 入口面钉死 CONTRACT §核心入口 三条 + combat_lab 内无旁路 BattleSim 调用）∧ 报告指纹（每份报告的 schema/键集/自洽 final_state_hash 均须是 BattleSim._build_report 的产物）。**守不住**：① 只扫 combat_lab，其他 lab 的战斗消费方归各自 lab 的源码门；② 别名/反射调用扫不出来；③ 连自洽 final_state_hash 一起伪造的估算器骗得过指纹；④ ADR-0005 §3 的另两个消费方（庙算/演武场）今日未建，本门对它们无从起判——本行**不是**「全工程无估算器」的证明。",
	}


# ---------- ③ 源码门的小助手（纯字符串处理，不依赖场景树）----------

## 剥掉行注释后的源码行（`#` 之前那一段）。
static func _code_lines(path: String) -> Array:
	if not FileAccess.file_exists(path):
		return []
	var out: Array = []
	for raw in FileAccess.get_file_as_string(path).split("\n"):
		out.append(String(raw).split("#")[0])
	return out


## 顶层函数声明名（按出现序，**保留重复**——`_resolve_core` 声明两次必须看得见）。
static func _declared_funcs(code_lines: Array) -> Array:
	var out: Array = []
	for raw in code_lines:
		var line: String = raw
		if line.begins_with("static func ") or line.begins_with("func "):
			out.append(line.substr(line.find("func ") + 5).split("(")[0].strip_edges())
	return out


## 函数名 → 函数体文本（缩进行归属最近的声明；遇到顶层非函数行即出体）。
static func _func_bodies(code_lines: Array) -> Dictionary:
	var out: Dictionary = {}
	var cur: String = ""
	for raw in code_lines:
		var line: String = raw
		if line.begins_with("static func ") or line.begins_with("func "):
			cur = line.substr(line.find("func ") + 5).split("(")[0].strip_edges()
			out[cur] = ""
			continue
		if not line.strip_edges().is_empty() and not line.begins_with("\t") and not line.begins_with(" "):
			cur = ""
			continue
		if not cur.is_empty():
			out[cur] = String(out[cur]) + "\n" + line
	return out


## 入口体是否汇入结算核：直接调 `_resolve_core(`，或转调另一个白名单入口（`resolve` → `resolve_with`）。
static func _reaches_resolve_core(body: String, self_name: String) -> bool:
	if body.contains("%s(" % RESOLVE_CORE):
		return true
	for e in RESOLUTION_ENTRIES:
		var other: String = String(e)
		if other != self_name and body.contains("%s(" % other):
			return true
	return false


## 一行代码里所有 `BattleSim.<标识符>(` **调用**的方法名。常量引用（无括号）不算——
## `render_matrix_markdown` 的旋钮表就在读 `BattleSim.BASE_HIT_BP` 那一类，它们不是结算路径。
static func _battle_sim_calls(code_line: String) -> Array:
	var out: Array = []
	var needle: String = "BattleSim."
	var i: int = code_line.find(needle)
	while i >= 0:
		var j: int = i + needle.length()
		var name: String = ""
		while j < code_line.length():
			var ch: String = code_line[j]
			if (ch >= "a" and ch <= "z") or (ch >= "A" and ch <= "Z") or (ch >= "0" and ch <= "9") or ch == "_":
				name += ch
				j += 1
			else:
				break
		if not name.is_empty() and j < code_line.length() and code_line[j] == "(":
			out.append(name)
		i = code_line.find(needle, i + needle.length())
	return out


## 递归收集目录下全部 `.gd`（`.gd.uid` 天然被 `ends_with(".gd")` 排除）。
static func _collect_gd(dir_path: String, out: Array) -> void:
	for f in DirAccess.get_files_at(dir_path):
		if String(f).ends_with(".gd"):
			out.append(dir_path + String(f))
	for d in DirAccess.get_directories_at(dir_path):
		_collect_gd(dir_path + String(d) + "/", out)


# ---------- 三条结构不变量（SPEC §机制验收）----------

static func _eval_invariants(agg: Dictionary, meta: Dictionary) -> Array:
	var out: Array = []

	# ① 扫荡等价性：同 seed 二次 resolve 一致（final_state_hash）。determinism 抽检由 sim_runner 做，此处标注。
	var det: Dictionary = meta.get("determinism", {"checked": 0, "identical": 0})
	var chk: int = int(det.get("checked", 0))
	var idt: int = int(det.get("identical", 0))
	out.append({
		"n": 1, "title": "扫荡等价性（同 seed 二次 resolve 逐位一致）",
		"measured": "%d/%d 抽检场 final_state_hash 一致" % [idt, chk],
		"verdict": V_PASS if chk > 0 and idt == chk else (V_FAIL if chk > 0 else V_NA),
		"note": "" if chk > 0 else "本批未抽检（runs 或抽检上限为 0）",
	})

	# ② 每个 Action 标注来源槽位/规则行 id（+ rule_fire trace）。
	var dt: int = int(agg["decisions"]["total"])
	var un: int = int(agg["decisions"]["unannotated"])
	out.append({
		"n": 2, "title": "每个 Action 标注来源（source/row_id + rule_fire）",
		"measured": "%d/%d decision 事件均带来源与 rule_fire" % [dt - un, dt],
		"verdict": V_PASS if dt > 0 and un == 0 else (V_FAIL if un > 0 else V_NA),
		"note": "%d 个 decision 缺标注" % un if un > 0 else "",
	})

	# ③ 推演同构性：源码门 ∧ 报告指纹（唯一构造点 `_invariant3`，见上一节头注）。
	var prov: Dictionary = agg.get("report_provenance", {"stamped": 0, "total": 0})
	out.append(_invariant3(int(prov.get("stamped", 0)), int(prov.get("total", 0))))
	return out


# ---------- markdown 渲染 ----------

static func render_markdown(agg: Dictionary, meta: Dictionary) -> String:
	var L: Array = []
	L.append("# 批量模拟报告 · %s" % String(meta.get("scenario", "?")))
	L.append("")
	L.append("> combat_lab C7c 聚合报告。**只计算并标注，不调参**——断言不达标不改战斗常量（那是 C8）。")
	L.append("> 单场 `--sim` 只覆盖机制矩阵一格；跨格/需未建内容的断言标 `%s`（注明缺什么）。" % V_NA)
	L.append("")

	# --- 元信息 ---
	L.append("## 遭遇")
	L.append("")
	L.append("| 项 | 值 |")
	L.append("|---|---|")
	L.append("| scenario | `%s` |" % String(meta.get("scenario", "")))
	L.append("| encounter_id | `%s` |" % String(meta.get("encounter_id", "")))
	L.append("| topology_id | `%s` |" % String(meta.get("topology_id", "")))
	L.append("| 对阵 | %dv%d（player %d / enemy %d，含增援）|" % [int(meta.get("player_count", 0)), int(meta.get("enemy_total", 0)), int(meta.get("player_count", 0)), int(meta.get("enemy_total", 0))])
	L.append("| 玩家 stance | `%s` |" % String(meta.get("player_stance", "")))
	L.append("| objective | `%s`（sweep_allowed=%s）|" % [String(meta.get("objective", "")), str(bool(meta.get("sweep_allowed", false)))])
	L.append("| 拓扑 | exit=%s，玩家%s被围 |" % [("有" if bool(meta.get("arena_has_exit", false)) else "无"), ("" if bool(meta.get("player_surrounded", false)) else "未")])
	L.append("| 种子 | base=%d，runs=%d（seed %d..%d）|" % [int(meta.get("base_seed", 0)), int(meta.get("runs", 0)), int(meta.get("base_seed", 0)), int(meta.get("base_seed", 0)) + int(meta.get("runs", 0)) - 1])
	L.append("| 引擎 | %s |" % String(meta.get("engine", "")))
	L.append("| 生成时间 | %s（耗时 %d ms）|" % [String(meta.get("generated_at", "")), int(meta.get("elapsed_ms", 0))])
	L.append("")

	# --- 结果分布 ---
	L.append("## 批量统计（有效场 %d / 总 %d）" % [int(agg["effective"]), int(agg["n"])])
	L.append("")
	L.append("| 结局 | 场次 | 占比 |")
	L.append("|---|---:|---:|")
	for k in ["win", "lose", "escape", "timeout"]:
		L.append("| %s | %d | %s |" % [k, int(agg["results"].get(k, 0)), _pct(int(agg["rates"].get(k, 0)))])
	if int(agg["results"].get("error", 0)) > 0:
		L.append("| error | %d | — |" % int(agg["results"]["error"]))
	L.append("")
	L.append("- **objective 达成率**：%s" % _pct(int(agg["objective_success_bp"])))
	L.append("- **回合数**：中位 %d · 均 %s · min %d · max %d" % [int(agg["turns"]["median"]), _centi(int(agg["turns"]["mean_centi"])), int(agg["turns"]["min"]), int(agg["turns"]["max"])])
	L.append("- **玩家受击**：场均 %s 次 · 每回合 %s 次（共 %d）" % [_centi(int(agg["hits"]["player_per_battle_centi"])), _centi(int(agg["hits"]["player_per_turn_centi"])), int(agg["hits"]["player_total"])])
	L.append("- **敌方受击**：场均 %s 次（共 %d）" % [_centi(int(agg["hits"]["enemy_per_battle_centi"])), int(agg["hits"]["enemy_total"])])
	L.append("- **场均伤亡**：玩家 %s · 敌方 %s" % [_centi(int(agg["casualties"]["player_per_battle_centi"])), _centi(int(agg["casualties"]["enemy_per_battle_centi"]))])
	L.append("- **被动发动**：共 %d 次" % int(agg["passive_fires_total"]))
	L.append("")

	# --- 九条机制断言 ---
	L.append("## 机制断言（九条 · 计算并标注，调参见 C8）")
	L.append("")
	L.append("| # | 断言 | 适用格 | 判据 | 实测 | 结论 |")
	L.append("|---:|---|---|---|---|---|")
	for a in (agg["assertions"] as Array):
		var ad: Dictionary = a
		L.append("| %d | %s | %s | %s | %s | **%s** |" % [
			int(ad["n"]), String(ad["title"]), String(ad["cell"]), String(ad["criterion"]),
			String(ad["measured"]), String(ad["verdict"])])
	L.append("")
	var notes: Array = []
	for a in (agg["assertions"] as Array):
		if not String((a as Dictionary).get("note", "")).is_empty():
			notes.append("- **#%d**：%s" % [int((a as Dictionary)["n"]), String((a as Dictionary)["note"])])
	if not notes.is_empty():
		L.append("备注：")
		L.append_array(notes)
		L.append("")

	# --- 三条结构不变量 ---
	L.append("## 结构不变量（三条）")
	L.append("")
	L.append("| # | 不变量 | 实测 | 结论 |")
	L.append("|:-:|---|---|---|")
	for iv in (agg["invariants"] as Array):
		var ivd: Dictionary = iv
		L.append("| %s | %s | %s | **%s** |" % [_circled(int(ivd["n"])), String(ivd["title"]), String(ivd["measured"]), String(ivd["verdict"])])
	L.append("")
	L.append_array(_invariant_notes(agg["invariants"] as Array))

	# --- 归因：技能未放行原因直方图（rule_fire skip）+ 一场败局样本 ---
	L.append("## 归因样本（rule_fire trace）")
	L.append("")
	var sr: Dictionary = agg["skip_reasons"]
	if sr.is_empty():
		L.append("- 本批无 skip（所有扫描行均放行或无 rule_fire）。")
	else:
		L.append("技能未放行原因分布（全批 rule_fire outcome=skipped 计数）：")
		L.append("")
		L.append("| 原因 | 次数 |")
		L.append("|---|---:|")
		for reason in sorted_by_count(sr):
			L.append("| `%s` | %d |" % [reason, int(sr[reason])])
	L.append("")
	if agg["sample_loss"] != null:
		var sl: Dictionary = agg["sample_loss"]
		L.append("一场 `%s` 败局样本（seed=%d，%d 回合）的关键事件：" % [String(sl["result"]), int(sl["seed"]), int(sl["turns"])])
		L.append("")
		if (sl["key_events"] as Array).is_empty():
			L.append("- （无 key_events）")
		else:
			for ke in (sl["key_events"] as Array):
				L.append("- `%s`" % _fmt_event(ke as Dictionary))
	L.append("")
	return "\n".join(L)


# ==================== 矩阵合并（C8 多格驱动器的分析内核） ====================
#
# SPEC §机制验收的扫描矩阵 = {1v1,1v3,1v6} × {normal,master} × {3 拓扑} × {kill,breakout}（36 格）。
# sim_runner `--matrix` 逐格跑批（单格逻辑复用上方 accumulate/finalize），本节把多格合并成：
#   ① 36 格覆盖统计（缺格按「缺什么内容」分组）；
#   ② 九断言总览——单格断言 rollup + **跨格断言 #4（受击比）/#6（被围对照）在此真正计算**（C7c 单场只能标不适用）；
#   ③ 三不变量跨格聚合。
# **仍只计算并标注**——判定是本轮常量下的读数；调参循环每 session 只动一个旋钮（BACKLOG 纪律）。

const VALIDATION_DIR := "res://labs/combat_lab/data/validation/"   # manifest v0（DP2 §15.2），load_case_manifest() 用
const ARCHETYPE_REGISTRY_PATH := "res://labs/combat_lab/data/registries/archetype_registry.json"   # archetype 闭集词库；load_archetype_roles() 读 role 字段

const MATRIX_MATCHUPS: PackedStringArray = ["1v1", "1v3", "1v6"]
const MATRIX_GRADES: PackedStringArray = ["normal", "master"]
const MATRIX_TOPOLOGIES: PackedStringArray = ["standoff", "encircle", "narrow_alley"]
const MATRIX_STANCES: PackedStringArray = ["kill", "breakout"]
const MATRIX_TOTAL_CELLS: int = 36          # 3×2×3×2

const ASSERT4_MIN_RATIO_CENTI: int = 300    # #4 每回合受击比 ≥ 3（口径定案 C8.1；厘 = ×100）
const ASSERT5_MIN_DIFF_BP: int = 2000       # #5 escape 率差 ≥ 20pp（= 2000bp）——集火捕网手 vs 默认目标规则
const ASSERT7_MIN_DIFF_BP: int = 2500       # #7 认真 vs 朴素 objective 达成率差 ≥ 25pp（= 2500bp，COMBAT_DESIGN §5-7 钉死）
## #8a 槽序/资源曲线+debuff 时序 objective 达成率差 ≥ 5pp（P0-B 本 session 定案）。实测两个子检查均稳定在
## 6–11pp（n=300–1000 多轮验证），5pp 留安全边际、非紧贴测得值——低于 #5/#7 的 20/25pp 是因为本断言的判据
## 已从「跨 matchup 胜率反转」改判为「同 matchup 内方向一致」（口径定案，见 _cross_assert_8 doc），幅度要求
## 相应放宽；仍要求真实可测的方向性差异，不是形式上凑数的门槛。
const ASSERT8_MIN_DIFF_BP: int = 500
## #6「显著更高」的第一轮工作判据：被围/未围每回合受击比 ≥ 1.20（厘 120）。SPEC 只说「显著」未钉阈值，
## 此值 provisional（非 contract），后续调参轮可复议。
const SURROUND_CONTRAST_MIN_RATIO_CENTI: int = 120

## S5：Pareto 跨 build 支配检查 + build 多样性断言的两条尺（DP2 §15.4，与设计文档钉死的数值一致）。
const EPSILON_BP: int = 300             # 等价带（噪声带，3pp）——差距 ≤ ε 不算「明显更弱」
const DELTA_BP: int = 2000              # 显著带（20pp）——支配/反制格/build 多样性统一用这把尺
const BUILD_DIVERSITY_MIN_SPREAD_BP: int = DELTA_BP   # 任一 build 弱格应比强格低 ≥20pp（DP2 收口硬门）


## 把一格（一批）的 meta 折算成矩阵格坐标。matchup 用实际 player_count v enemy_total（含增援），
## 不在 {1v1,1v3,1v6} 桶内 → on_matrix=false（照跑照报，只不占 36 格）。
##
## grade 轴取值优先级（manifest v0，DP2 §15.2「四个决定性改变」①②）：
##   1) meta["manifest_power_tier"] / meta["manifest_matrix_role"]——若 sim_runner._build_meta 在该
##      scenario 找到匹配 base_scenario 的 case manifest（data/validation/*.json），显式声明**取代**推断；
##   2) 否则 fallback 到 grade 推断（原 ST4b 行为，逐位不变）：grade 从玩家 loadout 的 grade 字段派生
##      （meta["player_grade"]，缺省 "normal"）——control build → grade "control" ∉
##      MATRIX_GRADES{normal,master} → on_matrix=false，落 off-matrix 批次，**不与 skirmish_1v3**
##      **（#4 载体）等 normal 格碰撞**（设计 §5「赢 1v3 = 控制 build 成就，不同格不冲突」）。
## 未声明 manifest case 的 scenario（现有全部 8 个 on-matrix 格）100% 走 fallback 分支，行为零变——
## 迁移硬门（DP2 §15.2「manifest 接入当轮，八格读数与三不变量逐位不变」）由此天然满足。
## master（备战 loadout）内容仍未建（C9+），但 grade 词汇已就位，成型后照挂即可。
static func classify_cell(meta: Dictionary) -> Dictionary:
	var matchup: String = "%dv%d" % [int(meta.get("player_count", 0)), int(meta.get("enemy_total", 0))]
	var topo: String = String(meta.get("topology_id", "")).trim_prefix("topology.arena.")
	var stance: String = String(meta.get("player_stance", ""))
	var grade: String = String(meta.get("player_grade", "normal"))
	var power_tier: String = String(meta.get("manifest_power_tier", grade))
	var on_grade_axis: bool
	if meta.has("manifest_matrix_role"):
		on_grade_axis = String(meta["manifest_matrix_role"]) == "cell"
	else:
		on_grade_axis = MATRIX_GRADES.has(grade)
	return {
		"matchup": matchup,
		"grade": power_tier,
		"topology": topo,
		"stance": stance,
		"key": "%s·%s·%s·%s" % [matchup, power_tier, topo, stance],
		"on_matrix": MATRIX_MATCHUPS.has(matchup) and on_grade_axis \
			and MATRIX_TOPOLOGIES.has(topo) and MATRIX_STANCES.has(stance),
	}


## manifest v0（DP2 §15.2）：加载 data/validation/*.json → {base_scenario: case_dict}（分析层专用索引，
## 不进 battle_assembler——cases 是分析层身份声明，不是玩法内容）。每 base_scenario 至多一个有效 case
## 才有意义（重复由 content linter R1 ID 去重兜底，这里静默取后登记者覆盖，不是 loader 职责）。
## 缺目录 → 返回空字典（manifest 全缺时，classify_cell 100% 落 fallback 分支，行为零变）。
static func load_case_manifest() -> Dictionary:
	var out: Dictionary = {}
	var da := DirAccess.open(VALIDATION_DIR)
	if da == null:
		return out
	da.list_dir_begin()
	var fn := da.get_next()
	while fn != "":
		if not da.current_is_dir() and fn.ends_with(".json"):
			var parsed = JSON.parse_string(FileAccess.get_file_as_string(VALIDATION_DIR + fn))
			if parsed is Dictionary and String(parsed.get("base_scenario", "")) != "":
				out[String(parsed["base_scenario"])] = parsed
		fn = da.get_next()
	da.list_dir_end()
	return out


## archetype 闭集词库 → {archetype_id: role}（role ∈ {"build"（默认）,"reference"}）。缺 role 字段 → "build"
## （默认参与 build 多样性判定）。缺文件/坏结构 → 空字典（build 多样性判定全部当作 role="build"，即 fix 前行为——
## 无 archetype 被豁免，naive 重新拖累；故 --matrix 依赖本词库存在）。**role=reference = A/B 对照参照锚点**
## （当前仅 naive）：build 多样性判定豁免之（非 build-under-study，弱格律范畴不适用——见 archetype_registry doc
## 与 `_pareto_build_diversity`）。sim_runner._build_meta 用它给每 case 的 meta 注入 `manifest_archetype_role`。
static func load_archetype_roles() -> Dictionary:
	var out: Dictionary = {}
	if not FileAccess.file_exists(ARCHETYPE_REGISTRY_PATH):
		return out
	var parsed = JSON.parse_string(FileAccess.get_file_as_string(ARCHETYPE_REGISTRY_PATH))
	if parsed is Dictionary:
		for r in (parsed.get("rules", []) as Array):
			if r is Dictionary and String((r as Dictionary).get("id", "")) != "":
				out[String((r as Dictionary)["id"])] = String((r as Dictionary).get("role", "build"))
	return out


## 多格合并入口。cells = [{scenario: String, cell: classify_cell 产物, meta, agg: finalize 产物}]。
static func evaluate_matrix(cells: Array) -> Dictionary:
	return {
		"coverage": _matrix_coverage(cells),
		"assertions": _matrix_assertions(cells),
		"invariants": _matrix_invariants(cells),
		"pareto": _evaluate_pareto(cells),
	}


# ---------- 覆盖统计 ----------

static func _matrix_coverage(cells: Array) -> Dictionary:
	var covered: Dictionary = {}   # key -> [scenario...]（同格多 scenario 允许，全列出）
	var off_matrix: Array = []
	for c in cells:
		var cd: Dictionary = c
		var cell: Dictionary = cd["cell"]
		if bool(cell["on_matrix"]):
			var key: String = cell["key"]
			if not covered.has(key):
				covered[key] = []
			(covered[key] as Array).append(String(cd["scenario"]))
		else:
			off_matrix.append("%s（%s）" % [String(cd["scenario"]), String(cell["key"])])

	var missing_reasons: Dictionary = {}   # 缺格原因 -> 格数
	var missing_ready: Array = []          # 内容轴已就绪（normal·kill）却没有 scenario 的格
	for mu in MATRIX_MATCHUPS:
		for gr in MATRIX_GRADES:
			for tp in MATRIX_TOPOLOGIES:
				for st in MATRIX_STANCES:
					var key: String = "%s·%s·%s·%s" % [mu, gr, tp, st]
					if covered.has(key):
						continue
					var reason: String
					if gr == "master":
						reason = "master（备战 loadout）内容未建（C9+/status 内容 session）"
					elif st == "breakout":
						reason = "breakout loadout + escape 遭遇未建（status 内容 session）"
					else:
						reason = "normal·kill 缺 scenario（可补 seed 遭遇，暂非断言载体）"
						missing_ready.append(key)
					missing_reasons[reason] = int(missing_reasons.get(reason, 0)) + 1
	return {
		"total": MATRIX_TOTAL_CELLS,
		"covered_count": covered.size(),
		"covered": covered,
		"off_matrix": off_matrix,
		"missing_reasons": missing_reasons,
		"missing_ready": missing_ready,
	}


# ---------- 九断言总览（rollup + 跨格）----------

static func _matrix_assertions(cells: Array) -> Array:
	var out: Array = []
	out.append(_rollup_assertion(cells, 1, "normal+kill 1v6 硬刚胜率 < 10%", "1v6·normal·kill·defeat",
		"矩阵内无 1v6·kill·defeat 格"))
	out.append(_rollup_assertion(cells, 2, "normal+breakout+exit escape 率 30–60%", "有 exit·breakout",
		"breakout loadout + escape 遭遇未建（status 内容 session）"))
	out.append(_rollup_assertion(cells, 3, "master+备战+breakout：win+escape ≥ 70%", "master·breakout",
		"master 备战 loadout 未建（C9+/status 内容 session）"))
	out.append(_cross_assert_4(cells))
	out.append(_cross_assert_5(cells))
	out.append(_cross_assert_6(cells))
	out.append(_cross_assert_7(cells))
	out.append(_cross_assert_8(cells))
	out.append(_rollup_assertion(cells, 9, "farm 遭遇中位战斗 ≤ N 回合", "defeat·farm",
		"矩阵内无 defeat 格"))
	return out


## 单格断言 rollup：收集各格该编号断言的非「不适用」结论。无 → 不适用（注缺什么）；一格 → 原样上浮；
## 多格 → 并列列出，结论取 全通过→通过 / 有未达→未达 / 否则→实测。
static func _rollup_assertion(cells: Array, n: int, title: String, cell_label: String, na_note: String) -> Dictionary:
	var hits: Array = []
	for c in cells:
		var cd: Dictionary = c
		for a in ((cd["agg"] as Dictionary).get("assertions", []) as Array):
			var ad: Dictionary = a
			if int(ad["n"]) == n and String(ad["verdict"]) != V_NA:
				hits.append({"scenario": String(cd["scenario"]), "a": ad})
	if hits.is_empty():
		return _na(n, title, cell_label, na_note)
	if hits.size() == 1:
		var ad: Dictionary = (hits[0] as Dictionary)["a"]
		return _a(n, title, "%s（%s）" % [String(ad["cell"]), String((hits[0] as Dictionary)["scenario"])],
			String(ad["criterion"]), String(ad["measured"]), String(ad["verdict"]), String(ad["note"]))
	var measured: Array = []
	var any_fail: bool = false
	var all_pass: bool = true
	for h in hits:
		var hd: Dictionary = h
		var ad: Dictionary = hd["a"]
		measured.append("%s：%s（%s）" % [String(hd["scenario"]), String(ad["measured"]), String(ad["verdict"])])
		if String(ad["verdict"]) == V_FAIL:
			any_fail = true
		if String(ad["verdict"]) != V_PASS:
			all_pass = false
	var verdict: String = V_FAIL if any_fail else (V_PASS if all_pass else V_MEASURED)
	return _a(n, title, cell_label + "（多格）", "各适用格逐一判定", "；".join(measured), verdict, "")


## #4 跨格：同拓扑·normal·kill 的 1v3 与 1v1 两格「每回合受击」相除（口径定案 C8.1，判据 ≥3）。场均受击比
## 附作参考读数（场均比会被两格战斗时长差摊薄——1v1 打得久则挨得多，故弃为主口径，仅参考）。
static func _cross_assert_4(cells: Array) -> Dictionary:
	var title: String = "1v3 对 1v1 每回合受击比 ≥ 3"
	var pairs: Array = []
	for tp in MATRIX_TOPOLOGIES:
		var c1: Dictionary = _find_cell(cells, "1v1", "normal", tp, "kill")
		var c3: Dictionary = _find_cell(cells, "1v3", "normal", tp, "kill")
		if c1.is_empty() or c3.is_empty():
			continue
		var pb1: int = _cell_hits(c1, "player_per_battle_centi")
		var pb3: int = _cell_hits(c3, "player_per_battle_centi")
		var pt1: int = _cell_hits(c1, "player_per_turn_centi")
		var pt3: int = _cell_hits(c3, "player_per_turn_centi")
		pairs.append({
			"topology": tp,
			"scenarios": "%s vs %s" % [String(c3["scenario"]), String(c1["scenario"])],
			"per_battle_ratio_centi": _ratio_centi(pb3, pb1),
			"per_turn_ratio_centi": _ratio_centi(pt3, pt1),
			"measured": "%s：每回合 %s/%s = %s（场均 %s/%s = %s，供参考）" % [tp,
				_centi(pt3), _centi(pt1), _ratiox(_ratio_centi(pt3, pt1)),
				_centi(pb3), _centi(pb1), _ratiox(_ratio_centi(pb3, pb1))],
		})
	if pairs.is_empty():
		return _na(4, title, "1v3 与 1v1 两批对照", "无同拓扑的 1v1 + 1v3（normal·kill）格对，矩阵内容不足")
	var measured: Array = []
	var all_pass: bool = true
	var computable: bool = true
	for p in pairs:
		var pd: Dictionary = p
		measured.append(String(pd["measured"]))
		var r: int = int(pd["per_turn_ratio_centi"])
		if r < 0:
			computable = false
		elif r < ASSERT4_MIN_RATIO_CENTI:
			all_pass = false
	var verdict: String = V_MEASURED if not computable else (V_PASS if all_pass else V_FAIL)
	return _a(4, title, "1v3/1v1 同拓扑格对", "每回合受击(1v3)/每回合受击(1v1) ≥ 3",
		"；".join(measured), verdict,
		"口径定案 C8.1 = 每回合受击比（群殴压迫直读，结构上≈攻击者数比）；场均比被战斗时长摊薄（1v1 打满全场挨得多、1v3 速败挨得少）故仅附参考；超线性『被揍得更狠』归 #6 被围断言")


## #5 跨格：同 matchup·topology·breakout 的「优先集火 controller」与「默认目标规则」两 loadout 变体，
## escape 率差（集火 − 默认）≥ 20pp（2000bp）。判别 = player_focuses_controller（玩家 loadout 有无显式
## priority_controller 槽，sim_runner._build_meta 派生）。因两变体同拓扑同 stance 会撞同一格 key，用判别位
## 而非格坐标配对（同格多 scenario 由 coverage 列表承载）。砍倒捕网手 = 断网源 → 撤离门开 → 逃脱率显著升。
static func _cross_assert_5(cells: Array) -> Dictionary:
	var title: String = "集火捕网手 vs 默认：escape 率差 ≥ 20pp"
	var pairs: Array = []
	for mu in MATRIX_MATCHUPS:
		for tp in MATRIX_TOPOLOGIES:
			var focus_cell: Dictionary = {}
			var default_cell: Dictionary = {}
			for c in cells:
				var cd: Dictionary = c
				var cell: Dictionary = cd["cell"]
				if String(cell["matchup"]) != mu or String(cell["topology"]) != tp or String(cell["stance"]) != "breakout" or String(cell["grade"]) != "normal":  # grade gate：#5 只配 normal（master 归 #3）
					continue
				if not bool((cd["meta"] as Dictionary).get("player_net_gated", false)):
					continue   # #5 只在 net-gated 变体间配 focus/默认（net 是 #5 载体）；非 net 温和基线归 #2，勿混入配对
				if bool((cd["meta"] as Dictionary).get("player_focuses_controller", false)):
					if focus_cell.is_empty():
						focus_cell = cd
				elif default_cell.is_empty():
					default_cell = cd
			if focus_cell.is_empty() or default_cell.is_empty():
				continue
			var ef: int = int(((focus_cell["agg"] as Dictionary)["rates"] as Dictionary)["escape"])
			var ed: int = int(((default_cell["agg"] as Dictionary)["rates"] as Dictionary)["escape"])
			pairs.append({
				"pair": "%s·%s·breakout" % [mu, tp],
				"diff_bp": ef - ed,
				"measured": "%s·%s：集火(%s) escape %s vs 默认(%s) escape %s = 差 %s" % [mu, tp,
					String(focus_cell["scenario"]), _pct(ef), String(default_cell["scenario"]), _pct(ed), _pp(ef - ed)],
			})
	if pairs.is_empty():
		return _na(5, title, "两 loadout 变体对照",
			"无同 matchup·topology 的 [集火 controller]+[默认] breakout 变体对（需 escape 遭遇 + 两 loadout 变体，内容 session）")
	var measured: Array = []
	var all_pass: bool = true
	for p in pairs:
		var pd: Dictionary = p
		measured.append(String(pd["measured"]))
		if int(pd["diff_bp"]) < ASSERT5_MIN_DIFF_BP:
			all_pass = false
	return _a(5, title, "集火/默认 breakout 变体对", "escape(集火) − escape(默认) ≥ 20pp",
		"；".join(measured), V_PASS if all_pass else V_FAIL,
		"判别 = 玩家 loadout 有无显式 priority_controller 槽；砍倒捕网手断网源 → 撤离门开 → 逃脱率显著升（vision「取胜/脱身靠控制特效」）")


## #6 跨格：同 matchup·grade·stance、被围（player_surrounded）与未围两格的「每回合受击」相除。
## 「显著更高」第一轮工作判据 = 比值 ≥ SURROUND_CONTRAST_MIN_RATIO_CENTI（1.20，provisional）。
## **只在 on_matrix 格内配对**（同 `_find_cell` 的 P0-B 修复，同一坑）——否则 off-matrix 内容恰好撞坐标
## 时会被当成真矩阵格的「被围/未围」对照误配（如 #8a 的 `curve_1v6_burst` narrow_alley 未被围，坐标
## 1v6·normal·narrow_alley·kill 与真矩阵格无关，却曾被本函数当成 1v6 的「未围」对照错配进 #6）。
static func _cross_assert_6(cells: Array) -> Dictionary:
	var title: String = "surrounded 回合受击显著更高"
	var pairs: Array = []
	for mu in MATRIX_MATCHUPS:
		for st in MATRIX_STANCES:
			var sur: Dictionary = {}
			var unsur: Dictionary = {}
			for c in cells:
				var cd: Dictionary = c
				var cell: Dictionary = cd["cell"]
				if String(cell["matchup"]) != mu or String(cell["stance"]) != st or String(cell["grade"]) != "normal" \
					or not bool(cell["on_matrix"]):
					continue
				if bool((cd["meta"] as Dictionary).get("player_surrounded", false)):
					if sur.is_empty():
						sur = cd
				elif unsur.is_empty():
					unsur = cd
			if sur.is_empty() or unsur.is_empty():
				continue
			var pt_s: int = _cell_hits(sur, "player_per_turn_centi")
			var pt_u: int = _cell_hits(unsur, "player_per_turn_centi")
			pairs.append({
				"pair": "%s·%s" % [mu, st],
				"ratio_centi": _ratio_centi(pt_s, pt_u),
				"measured": "%s·%s：被围(%s) %s/回合 vs 未围(%s) %s/回合 = %s" % [mu, st,
					String(sur["scenario"]), _centi(pt_s), String(unsur["scenario"]), _centi(pt_u),
					_ratiox(_ratio_centi(pt_s, pt_u))],
			})
	if pairs.is_empty():
		return _na(6, title, "被围/未围同对阵格对", "无同 matchup·stance 的被围+未围格对，矩阵内容不足")
	var measured: Array = []
	var all_pass: bool = true
	var computable: bool = true
	for p in pairs:
		var pd: Dictionary = p
		measured.append(String(pd["measured"]))
		var r: int = int(pd["ratio_centi"])
		if r < 0:
			computable = false
		elif r < SURROUND_CONTRAST_MIN_RATIO_CENTI:
			all_pass = false
	var verdict: String = V_MEASURED if not computable else (V_PASS if all_pass else V_FAIL)
	return _a(6, title, "被围/未围同对阵格对", "被围/未围每回合受击比 ≥ 1.20（provisional 工作判据）",
		"；".join(measured), verdict,
		"SPEC 只说「显著更高」——1.20 是第一轮工作判据（非 contract），后续调参轮可复议")


## #7 跨格：[认真配置]（config_naive=false）与 [朴素 L0]（config_naive=true）两 scenario，objective 达成率差
## （认真 − 朴素）≥ 25pp（2500bp）。判别 = player_config_naive（玩家 loadout 每槽是否全用 skill 默认目标规则，
## sim_runner._build_meta 派生 = 钉死定义「L0 模板 + 默认目标规则」的可判定形式，COMBAT_DESIGN §5-7）。
## **分组键 = 二元 manifest_pair_id 优先，坐标 key 兜底**（DP2 §15.2 决定性改变③「pair_id 显式配对取代同坐标
## 取第一个」，manifest v0 老尾巴 session 落地）：**只有恰好两个 case 共享同一 pair_id 才按 pair_id 精确配对**
## （#7 是二元 naive/serious 语义，天然只吃得下 A/B 对）——manifest v0 老尾巴迁移的 8 个 on-matrix 格各自
## 独立单例 pair_id、S5 Pareto 三 build 对抗集 `pair.dp2.pareto_{boss,swarm}` 各 3 成员，二者均不满足「恰好
## 两个」而落回坐标 fallback（对它们是安全 no-op：单例本就无需配对；Pareto 三格坐标各不相同，见
## S5 CONTRACT，坐标桶里孤零零一个，配不成对，无副作用）。未声明 manifest case 的 scenario 同样落坐标
## fallback（manifest 缺项时行为零变）。**满足『恰好两个』的 pair_id 天生被排出坐标 fallback 桶**——根治了
## `skirmish_boss_ragqi` 等无 manifest 声明、恰好与 `skirmish_config_{naive,serious}` 撞坐标
## `1v2·normal·standoff·kill` 的内容在扫描序不确定（`DirAccess` 目录遍历序不保证跨进程稳定）时被误配进
## 本断言的既有脆弱性（STATUS「已知问题」#1）。
static func _cross_assert_7(cells: Array) -> Dictionary:
	var title: String = "认真配置 vs 朴素配置：结果差 ≥ 25pp"
	var pair_counts: Dictionary = {}   # manifest_pair_id -> 该 pair_id 在本次矩阵扫描中出现的 case 数
	for c in cells:
		var pid: String = String((c as Dictionary)["meta"].get("manifest_pair_id", ""))
		if not pid.is_empty():
			pair_counts[pid] = int(pair_counts.get(pid, 0)) + 1
	var groups: Dictionary = {}   # 分组键（二元 manifest_pair_id 或坐标 "matchup·topo·stance·grade"）-> {"naive": cell, "serious": cell}
	for c in cells:
		var cd: Dictionary = c
		var meta: Dictionary = cd["meta"]
		var pair_id: String = String(meta.get("manifest_pair_id", ""))
		var key: String
		if not pair_id.is_empty() and int(pair_counts.get(pair_id, 0)) == 2:
			key = pair_id
		else:
			var cell: Dictionary = cd["cell"]
			key = "%s·%s·%s·%s" % [String(cell["matchup"]), String(cell["topology"]), String(cell["stance"]), String(cell["grade"])]
		if not groups.has(key):
			groups[key] = {"naive": {}, "serious": {}}
		var slot: String = "naive" if bool(meta.get("player_config_naive", false)) else "serious"
		if (groups[key] as Dictionary)[slot].is_empty():
			groups[key][slot] = cd
	var pairs: Array = []
	for key in groups:
		var g: Dictionary = groups[key]
		if (g["naive"] as Dictionary).is_empty() or (g["serious"] as Dictionary).is_empty():
			continue
		var serious_cell: Dictionary = g["serious"]
		var naive_cell: Dictionary = g["naive"]
		var os: int = int((serious_cell["agg"] as Dictionary)["objective_success_bp"])
		var on: int = int((naive_cell["agg"] as Dictionary)["objective_success_bp"])
		pairs.append({
			"pair": key,
			"diff_bp": os - on,
			"measured": "%s：认真(%s) 达成 %s vs 朴素(%s) 达成 %s = 差 %s" % [key,
				String(serious_cell["scenario"]), _pct(os), String(naive_cell["scenario"]), _pct(on), _pp(os - on)],
		})
	if pairs.is_empty():
		return _na(7, title, "两配置对照",
			"无同 matchup·topology·stance·grade 的 [认真]+[朴素 L0] 配置对（需 config 对照遭遇 + 两 loadout 变体，内容 session）")
	var measured: Array = []
	var all_pass: bool = true
	for p in pairs:
		var pd: Dictionary = p
		measured.append(String(pd["measured"]))
		if int(pd["diff_bp"]) < ASSERT7_MIN_DIFF_BP:
			all_pass = false
	return _a(7, title, "认真/朴素 config 变体对", "objective 达成率(认真) − (朴素 L0) ≥ 25pp",
		"；".join(measured), V_PASS if all_pass else V_FAIL,
		"判别 = 玩家 loadout 每槽是否全用 skill 默认目标规则（钉死定义『L0 模板+默认目标规则』）；认真 = 门派 debuff 套装(AoE dot 侵蚀双敌)+玻璃大炮爆发，朴素 = 默认 L0 通用攻击。7b（无全局最优模板）需 L0 模板跑遍矩阵格，递延")


## #8 跨格：技能顺序重排能改变结果（SPEC §范围，codex review Blocker5 拆 8a/8b/8c；#8 整体 rollup 保持
## blocked 直至三者齐——不因子案例受阻而放宽断言）。**8a（前一 P0-B session）+ 8b（本 session）已交付，
## 8c 仍 blocked**（依赖 T3 consume_status 链）：
##   ① 资源曲线子检查——同 matchup（1v3/1v6）内 [burst]（qi_cost 最高的技能压槽 1，_derive_resource_curve）
##      与 [sustain]（同一技能压最后一槽）两 loadout 变体，objective 达成率差（burst − sustain）
##      ≥ ASSERT8_MIN_DIFF_BP，每个 matchup 各自独立判定。
##   ② debuff 时序子检查——[早槽 AoE debuff]（_derive_debuff_timing=="early"）与 [晚槽同 debuff]（"late"）
##      两变体，objective 达成率差 ≥ ASSERT8_MIN_DIFF_BP。无 matchup 轴要求，早/晚各一即可配对。
##   ③ **buff 时序子检查（8b，本 session）**——[早槽无伤 buff]（`player_buff_timing`=="early"）与
##      [晚槽同 buff]（"late"）两变体，objective 达成率差 ≥ ASSERT8_MIN_DIFF_BP。载体 = `chen_yu.buff_early`
##      /`chen_yu.buff_late`（`skill.qigong.xuli_jue`，`action_type:"buff"`，attack+280 的 `status.xuli`；
##      解锁自 `battle_sim._resolve_buff_action`——无命中掷骰、不进 RESOLVE_STAGES 的无伤出招路径，8b
##      的既有阻塞点「现所有非 flee/move/idle 决策都进伤害路径」由此解除）。
## **口径定案（P0-B 前一 session，用户已裁决，同 C8.1/C8.2 先例）**：COMBAT_DESIGN 原文描述①子检查为
## 「1v3/1v6 胜率反转」（跨 matchup 符号相反）——实测跨多组参数扫描均未能稳定复现，**改判据为「各 matchup
## 内方向一致、幅度达标」，不再要求跨 matchup 反转**——见 STATUS「已知问题」。
## **子检查路由 = 显式 `rearrange_role`（C9c 解耦门，见 `_rearrange_role`）**：每个 #8 fixture 的 validation
## manifest 显式声明它是哪一类载体（`curve`/`timing_debuff`/`timing_buff`），三子检查各只认对应角色的 fixture。
## 故即使某 fixture 的判别位结构性重叠（debuff/buff 技能的 qi_cost 恰好也是槽内最高 → 同时派生 resource_curve），
## 也只按其**声明角色**入唯一子检查、不会被误配进资源曲线分组——旧「①分组时排除 debuff/buff 非空 cell」的启发式
## 已由角色门天然包含（curve 载体声明 "curve"，debuff/buff 载体声明 "timing_*"，天然互不入对方组）。
static func _cross_assert_8(cells: Array) -> Dictionary:
	var title: String = "技能顺序重排能改变结果（8a 槽序/资源曲线+debuff 时序 + 8b buff 时序；8c blocked）"
	var lines: Array = []
	var any_checked := false
	var all_pass := true

	var curve_groups: Dictionary = {}   # matchup -> {"burst": cell, "sustain": cell}
	for c in cells:
		var cd: Dictionary = c
		var meta: Dictionary = cd["meta"]
		# C9c 解耦门：只认 validation manifest 显式声明 rearrange_role=="curve" 的资源曲线 fixture。
		# 取代旧的 `_is_rearrange_variant`（matrix_role==off_matrix）泛门——旧门把「Pareto 参与」与「#8 时序/
		# 曲线参与」混为一谈：任何 off_matrix 内容都算重排实验，故 Pareto 对抗集（chain_*/pareto_*）虽 off_matrix
		# 却会因 incidental 派生 debuff_timing/resource_curve 而混进 #8 子检查。显式角色门只认「显式为 #8 重排设计
		# 的 fixture」。**旧的 player_debuff_timing/buff_timing 非空排除已由角色门天然包含**（debuff/buff 载体声明
		# rearrange_role=="timing_debuff"/"timing_buff"，天然 != "curve"，不入本组）。
		if _rearrange_role(meta) != "curve":
			continue
		var curve: String = String(meta.get("player_resource_curve", ""))
		if curve.is_empty():
			continue
		var matchup: String = String((cd["cell"] as Dictionary)["matchup"])
		if not curve_groups.has(matchup):
			curve_groups[matchup] = {"burst": {}, "sustain": {}}
		if (curve_groups[matchup] as Dictionary)[curve].is_empty():
			curve_groups[matchup][curve] = cd
	for matchup in curve_groups:
		var g: Dictionary = curve_groups[matchup]
		if (g["burst"] as Dictionary).is_empty() or (g["sustain"] as Dictionary).is_empty():
			continue
		any_checked = true
		var b: Dictionary = g["burst"]
		var s: Dictionary = g["sustain"]
		var bs: int = int((b["agg"] as Dictionary)["objective_success_bp"])
		var ss: int = int((s["agg"] as Dictionary)["objective_success_bp"])
		var diff: int = bs - ss
		var ok: bool = diff >= ASSERT8_MIN_DIFF_BP
		if not ok:
			all_pass = false
		lines.append("资源曲线·%s：burst(%s) 达成 %s vs sustain(%s) 达成 %s = 差 %s（%s）" % [
			matchup, String(b["scenario"]), _pct(bs), String(s["scenario"]), _pct(ss), _pp(diff), V_PASS if ok else V_FAIL])

	var timing_sub := _timing_subcheck(cells, "player_debuff_timing", "timing_debuff", "debuff 时序")
	if not timing_sub.is_empty():
		any_checked = true
		lines.append(String(timing_sub["line"]))
		if not bool(timing_sub["ok"]):
			all_pass = false

	var buff_sub := _timing_subcheck(cells, "player_buff_timing", "timing_buff", "buff 时序")
	if not buff_sub.is_empty():
		any_checked = true
		lines.append(String(buff_sub["line"]))
		if not bool(buff_sub["ok"]):
			all_pass = false

	if not any_checked:
		return _na(8, title, "8a/8b 槽序重排变体对",
			"无资源曲线/debuff 时序/buff 时序变体对（8c 阈值消耗位置 blocked：依赖 T3 consume_status 链）")
	return _a(8, title, "8a 资源曲线(按 matchup) + debuff 时序 + 8b buff 时序 变体对",
		"各子检查 objective 达成率差 ≥ %s" % _pct(ASSERT8_MIN_DIFF_BP),
		"；".join(lines), V_PASS if all_pass else V_FAIL,
		"口径定案（P0-B 前一 session，用户已裁决）：原设计『1v3/1v6 胜率反转』改判『各 matchup 内方向一致、幅度达标』——实测现有技能数值无法稳定产生跨 matchup 符号反转，同 C8.1/C8.2 先例。8b（本 session）解锁无伤 buff action 语义后交付；8c 仍 blocked，不因子案例受阻而放宽 rollup。")


## #8 子检查共用（debuff 时序②/buff 时序③）：按 meta[field_key]（"early"/"late"）配对，返回
## {line: String, ok: bool}；无法配对（缺早或晚）→ 空字典（调用方据此判该子检查为 NA 素材，不计入 any_checked）。
## `role` = 该子检查要求的 rearrange_role（"timing_debuff"/"timing_buff"）——C9c 解耦门：只认显式声明该角色的
## fixture，不再靠 matrix_role==off_matrix 泛门（防 Pareto/世界遭遇 incidental 派生 timing 抢占时序槽）。
static func _timing_subcheck(cells: Array, field_key: String, role: String, label: String) -> Dictionary:
	var group: Dictionary = {"early": {}, "late": {}}
	for c in cells:
		var cd: Dictionary = c
		if _rearrange_role(cd["meta"]) != role:   # 只认 rearrange_role 显式声明本时序角色的 off-grid 重排 fixture
			continue
		var timing: String = String((cd["meta"] as Dictionary).get(field_key, ""))
		if timing.is_empty():
			continue
		if (group[timing] as Dictionary).is_empty():
			group[timing] = cd
	if (group["early"] as Dictionary).is_empty() or (group["late"] as Dictionary).is_empty():
		return {}
	var e: Dictionary = group["early"]
	var l: Dictionary = group["late"]
	var es: int = int((e["agg"] as Dictionary)["objective_success_bp"])
	var ls: int = int((l["agg"] as Dictionary)["objective_success_bp"])
	var diff: int = es - ls
	var ok: bool = diff >= ASSERT8_MIN_DIFF_BP
	return {
		"ok": ok,
		"line": "%s：早槽(%s) 达成 %s vs 晚槽(%s) 达成 %s = 差 %s（%s）" % [
			label, String(e["scenario"]), _pct(es), String(l["scenario"]), _pct(ls), _pp(diff), V_PASS if ok else V_FAIL],
	}


## #8 参与门（C9c 解耦门，取代旧 `_is_rearrange_variant`）：一格是「技能顺序重排实验的哪一类 A/B 载体」——
## 只有 validation manifest **显式声明** `rearrange_role`（`curve`/`timing_debuff`/`timing_buff`）的 off-grid
## fixture 才参与对应 #8 子检查。缺省/空串 = 非 #8 重排实验，一律不入 #8。
##
## **为何从 `matrix_role=="off_matrix"` 收紧到显式 `rearrange_role`**（C9c 接入张力的解法，同 fix8「精确排除」纪律）：
##   旧泛门把「Pareto 参与」与「#8 时序参与」两个角色混为一谈——任何 `matrix_role=="off_matrix"` 的内容都算重排
##   实验。C9c 把控制链 build（`chain_*`）登进 validation manifest 参与 Pareto（需 pair_id+archetype+threshold），
##   其 `matrix_role` 必须为 `off_matrix`（否则 grade=master 会撞进 4 轴矩阵格污染 #4/#6）。但它的 debuff 上手招
##   `dianxue_pozhao` 落非 0 槽 → 派生 `player_debuff_timing=="late"`，且文件名 "chain" < "debuff" 字典序在前
##   → 旧泛门下会**抢占 debuff 时序子检查的 late 槽**、顶掉真 fixture `debuff_timing_late` → 误判 #8。显式
##   `rearrange_role` 门把两个角色解耦：`chain_*`/`pareto_*` 声明 pair_id/archetype 进 Pareto，但**不声明**
##   `rearrange_role` → 天然不入 #8；只有为 #8 时序/曲线实验设计的 fixture（`curve_*`/`debuff_timing_*`/
##   `buff_timing_*`）才声明角色进 #8。
##
## 旧泛门排除的两类此门天然仍排除（更强）：**世界遭遇**（无 case → 无 `rearrange_role`，如 `bamboo_ambush`）与
## **在格网格点**（`matrix_role=="cell"`，无 `rearrange_role`，如 `duel_standoff`/`encircle_1v3`）——两者的战斗
## loadout 常 incidental 派生 timing/curve 判别位，但均无 `rearrange_role` 声明，故不入 #8；late/sustain 槽只在
## 真声明 fixture 上配对，不再靠 `DirAccess` 扫描序 + 字典序 first-match 抢占（根治 STATUS 已知脆弱性；#7 早已
## 改用 pair_id 显式配对、Pareto 用 pair_id+archetype，均同「显式声明取代扫描序推断」之因）。
static func _rearrange_role(meta: Dictionary) -> String:
	return String(meta.get("manifest_rearrange_role", ""))


# ---------- S5：Pareto 跨 build 支配检查 + 反制格门 + build 多样性（DP2 §15.4，收口硬门）----------
#
# 与九断言/三不变量并列的第 4 类跨格聚合，键入 evaluate_matrix 的 "pareto"。三者共用同一份分组数据：
# 按 meta["manifest_pair_id"]（= 匹配格 C 的身份，validation manifest 显式声明——同 pair_id 的 case 经
# R7 校验除 units[].loadout_id 外结构同构）× meta["manifest_archetype"]（= build 身份 B）分组。S5 前登记
# 的全部 manifest case（#7 config A/B、manifest v0 迁移的两条）都不带这两键的组合意义（#7 走 pair_id 但
# archetype 只用于报告不用于分组），故这里天然只认 S5 新增的 6 个 pareto_* case，零回归其余批次。

## 顶层入口：{build_diversity, dominance, counter_cell_gate}，三者结构一致 {verdict, measured, note}。
static func _evaluate_pareto(cells: Array) -> Dictionary:
	var by_pair: Dictionary = {}       # pair_id -> {archetype: {succ, threshold, scenario}}
	var archetype_roles: Dictionary = {}   # archetype -> role（"build"（默认）/"reference"）；每 cell 的 meta 携带
	for c in cells:
		var cd: Dictionary = c
		var meta: Dictionary = cd["meta"]
		var pair_id: String = String(meta.get("manifest_pair_id", ""))
		var archetype: String = String(meta.get("manifest_archetype", ""))
		if pair_id.is_empty() or archetype.is_empty():
			continue
		# role 由 archetype 决定（registry），同 archetype 各 cell 一致；缺省=空→_is_reference_archetype 视作非豁免。
		if not archetype_roles.has(archetype):
			archetype_roles[archetype] = String(meta.get("manifest_archetype_role", ""))
		if not by_pair.has(pair_id):
			by_pair[pair_id] = {}
		(by_pair[pair_id] as Dictionary)[archetype] = {
			"succ": int((cd["agg"] as Dictionary)["objective_success_bp"]),
			"threshold": int(meta.get("manifest_threshold_bp", 0)),
			"scenario": String(cd["scenario"]),
		}

	if by_pair.is_empty():
		var na_note := "无 validation manifest 声明 pair_id+archetype 组合的 Pareto 对照格（S5 前的 case 只用 pair_id 做 A/B 配对，不承载跨 build 身份分组）"
		return {
			"build_diversity": {"verdict": V_NA, "measured": "", "note": na_note},
			"dominance": {"verdict": V_NA, "measured": "", "note": na_note},
			"counter_cell_gate": {"verdict": V_NA, "measured": "", "note": na_note},
		}

	var by_archetype: Dictionary = {}   # archetype -> [{pair_id, succ}]
	for pair_id in by_pair:
		var members: Dictionary = by_pair[pair_id]
		for archetype in members:
			if not by_archetype.has(archetype):
				by_archetype[archetype] = []
			(by_archetype[archetype] as Array).append({"pair_id": pair_id, "succ": int((members[archetype] as Dictionary)["succ"])})

	return {
		"build_diversity": _pareto_build_diversity(by_archetype, archetype_roles),
		"dominance": _pareto_dominance(by_pair, by_archetype),
		"counter_cell_gate": _pareto_counter_cell_gate(by_pair, by_archetype),
	}


## build 多样性断言（SPEC「Damage Pipeline v2 收口硬门」）：同一 archetype 跨 ≥2 匹配格时，
## 自身弱格（objective_success_bp 最低）应比自身强格（最高）低 ≥ BUILD_DIVERSITY_MIN_SPREAD_BP（20pp）。
## 只需 1 个 build-under-study archetype 不达标即整体 FAIL；无 build-under-study archetype 拥有 ≥2 格读数 → NA。
##
## **基线/对照锚点豁免（显式 role=reference，fix：build 多样性 scoping）**：`archetype_roles[archetype]=="reference"`
## 的 archetype（当前仅 `naive`）**不参与判定**——它是 A/B 对照参照物、非 build-under-study，构造上处处偏弱、
## 跨 pair 差异只来自对手不同而非 build 内生强弱，故『弱格应比强格低 ≥20pp』对它范畴不适用（naive 跨 config_ab
## 15.33%/beishui_ab 28.00% 仅 12.67pp<20pp，若判它 = 把对照锚点当 build 误判 FAIL 拖累 overall）。同 counter_cell_gate
## 对单格 archetype 的豁免精神，但用**显式语义标记**（registry role）而非 cell 数隐式判据——naive 现有 2 cell，
## cell-数<2 门已豁免不到它。**豁免是『谁参与判定』的 scoping，不放宽 20pp 阈值**（真 build 跨度<20pp 仍判未达）。
## 豁免的 reference archetype 附作末尾透明信息行（不计入 verdict），供人读/回归。
static func _pareto_build_diversity(by_archetype: Dictionary, archetype_roles: Dictionary) -> Dictionary:
	var lines: Array = []          # build-under-study archetype 的判定行（真 build，参与 verdict）
	var exempt_lines: Array = []   # 豁免的 reference archetype 信息行（末尾透明标注，不计入 verdict）
	var all_pass := true
	var any_checked := false
	for archetype in by_archetype:
		var entries: Array = by_archetype[archetype]
		if entries.size() < 2:
			continue
		if _is_reference_archetype(String(archetype), archetype_roles):
			exempt_lines.append("%s：基线/对照锚点（role=reference）→ 豁免 build 多样性（非 build-under-study，不计入判定）" % archetype)
			continue
		any_checked = true
		var mx := -1
		var mn := 100000000
		var mx_pair := ""
		var mn_pair := ""
		for e in entries:
			var ed: Dictionary = e
			var s: int = int(ed["succ"])
			if s > mx:
				mx = s
				mx_pair = String(ed["pair_id"])
			if s < mn:
				mn = s
				mn_pair = String(ed["pair_id"])
		var spread: int = mx - mn
		var ok: bool = spread >= BUILD_DIVERSITY_MIN_SPREAD_BP
		if not ok:
			all_pass = false
		lines.append("%s：强格 %s(%s) − 弱格 %s(%s) = 差 %s（%s）" % [
			archetype, mx_pair, _pct(mx), mn_pair, _pct(mn), _pp(spread), V_PASS if ok else V_FAIL])
	if not any_checked:
		return {
			"verdict": V_NA,
			"measured": "；".join(exempt_lines),
			"note": "无 build-under-study archetype 拥有 ≥2 个匹配格读数（需非 reference archetype 跨 ≥2 个 pair_id；reference 基线锚点已豁免、不计入）",
		}
	var all_measured: Array = lines.duplicate()
	all_measured.append_array(exempt_lines)
	return {
		"verdict": V_PASS if all_pass else V_FAIL,
		"measured": "；".join(all_measured),
		"note": "任一 build 弱格 objective 达成率应比强格低 ≥20pp（DP2 §0.5 build 哲学收口问答：答不出弱格 = 违反设计律 1，须回改机制加弱点，不许放宽断言）。基线/对照锚点 archetype（role=reference，如 naive 的 L0 全默认目标规则）不参与——它是 A/B 参照物、非 build-under-study，跨格差异只来自对手不同、非 build 内生强弱，弱格律范畴不适用（精确排除、非放宽 20pp 阈值）",
	}


## archetype 是否『A/B 对照参照锚点』= 显式 role=reference（archetype_registry.json，经 meta[manifest_archetype_role]
## 携带；缺省/空 = 非豁免，当作 build-under-study 参与判定）。build 多样性判定跳过之——见 `_pareto_build_diversity`。
static func _is_reference_archetype(archetype: String, archetype_roles: Dictionary) -> bool:
	return String(archetype_roles.get(archetype, "")) == "reference"


## Pareto 跨 build 支配检查（DP2 §15.4）：b1 支配 b2 ⟺ 两者共同出现的全部匹配格上，
## succ(b2)≤succ(b1)+ε 且至少一格 succ(b1)>succ(b2)+δ。FAIL = 存在某 build 支配全部其他 build
## （7b 型「全局最优模板」失败——评审 Blocker1：光凭自身弱格差 ≥20pp 不等价于「无 build 通吃」）。
static func _pareto_dominance(by_pair: Dictionary, by_archetype: Dictionary) -> Dictionary:
	var archetypes: Array = by_archetype.keys()
	if archetypes.size() < 2:
		return {"verdict": V_NA, "measured": "", "note": "需 ≥2 个 archetype 才能比较支配关系（现 %d 个）" % archetypes.size()}
	var dominators: Array = []
	var lines: Array = []
	for b1 in archetypes:
		var dominates_all := true
		var beaten: Array = []
		for b2 in archetypes:
			if b2 == b1:
				continue
			if _dominates(String(b1), String(b2), by_pair):
				beaten.append(String(b2))
			else:
				dominates_all = false
		if dominates_all:
			dominators.append(String(b1))
		if not beaten.is_empty():
			lines.append("%s 支配 {%s}" % [String(b1), "、".join(beaten)])
	var verdict: String = V_FAIL if not dominators.is_empty() else V_PASS
	var measured: String = "；".join(lines) if not lines.is_empty() else \
		"无任何 build 对另一 build 构成支配关系（ε=%s/δ=%s）" % [_pct(EPSILON_BP), _pct(DELTA_BP)]
	var note: String = ""
	if not dominators.is_empty():
		note = "%s 支配全部其他 build（全局最优模板，7b 型失败——须回改该机制加弱点，不许放宽断言）" % "、".join(dominators)
	return {"verdict": verdict, "measured": measured, "note": note}


## b1 是否支配 b2：只在两者共同出现的匹配格（pair_id）上比较；两者无共同格 → 不构成支配（vacuous false，
## 不能拿「没测过的格」当支配证据）。
static func _dominates(b1: String, b2: String, by_pair: Dictionary) -> bool:
	var common: Array = []
	for pair_id in by_pair:
		var members: Dictionary = by_pair[pair_id]
		if members.has(b1) and members.has(b2):
			common.append(pair_id)
	if common.is_empty():
		return false
	var strictly_ahead := false
	for pair_id in common:
		var members: Dictionary = by_pair[pair_id]
		var s1: int = int((members[b1] as Dictionary)["succ"])
		var s2: int = int((members[b2] as Dictionary)["succ"])
		if s2 > s1 + EPSILON_BP:
			return false
		if s1 > s2 + DELTA_BP:
			strictly_ahead = true
	return strictly_ahead


## 反制格门（DP2 §15.4，§0.5 律 1「可观察反制」的可判定形式）：每个 archetype 需 ∃ 一个自己出现的
## 匹配格，满足「自身 succ < 该 case 预登记的 threshold_bp（跑数据前登记，堵事后移目标线）」或
## 「同格内另一 build succ ≥ 自身 succ + δ」。两者任一即『答得出反制格』；两者皆无 = 违反设计律 1。
static func _pareto_counter_cell_gate(by_pair: Dictionary, by_archetype: Dictionary) -> Dictionary:
	if by_archetype.is_empty():
		return {"verdict": V_NA, "measured": "", "note": ""}
	var lines: Array = []
	var all_pass := true
	var any_checked := false
	for archetype in by_archetype:
		# 只评估跨 ≥2 匹配格登记过的 archetype（同 build 多样性门槛）——只登记过 1 格的 archetype
		# 从未被给过「展示第二格弱点」的机会，答不出反制格不代表它没有，只代表数据不足以裁决（NA 而非 FAIL）。
		if (by_archetype[archetype] as Array).size() < 2:
			continue
		any_checked = true
		var found := ""
		for e in (by_archetype[archetype] as Array):
			var ed: Dictionary = e
			var pair_id: String = String(ed["pair_id"])
			var succ: int = int(ed["succ"])
			var members: Dictionary = by_pair[pair_id]
			var threshold: int = int((members[archetype] as Dictionary)["threshold"])
			if succ < threshold:
				found = "%s（%s，%s < 预登记阈值 %s）" % [pair_id, String((members[archetype] as Dictionary)["scenario"]), _pct(succ), _pct(threshold)]
				break
			for other in members:
				if other == archetype:
					continue
				var other_succ: int = int((members[other] as Dictionary)["succ"])
				if other_succ >= succ + DELTA_BP:
					found = "%s：%s(%s) 高出本 build(%s) ≥20pp" % [pair_id, String(other), _pct(other_succ), _pct(succ)]
					break
			if not found.is_empty():
				break
		if found.is_empty():
			all_pass = false
			lines.append("%s：未找到反制格（既未低于自身预登记阈值，也未被任何 build 高出 ≥20pp）" % archetype)
		else:
			lines.append("%s 的反制格 = %s" % [archetype, found])
	if not any_checked:
		return {"verdict": V_NA, "measured": "", "note": "无 archetype 拥有 ≥2 个匹配格读数（反制格门需跨格对照，同 build 多样性门槛）"}
	return {
		"verdict": V_PASS if all_pass else V_FAIL,
		"measured": "；".join(lines),
		"note": "每个 build 须能指出至少一个自己失效的匹配格（DP2 §15.4 反制格门，§0.5 律 1「可观察反制」的可判定形式；答不出 = 违反设计律 1，须回改机制加弱点。只登记过 1 格的 archetype——如 #7 的 glass_cannon（单 config_ab 格）——不参与本判定，NA 而非 FAIL，见 combat_lab STATUS。**与 build 多样性的 role=reference 豁免协调**：naive 现跨 2 格（config_ab/beishui_ab）故参与本门并**天然通过**——reference 锚点处处偏弱 ⇒ 必有低于自身阈值或被候选 build 超 δ 的格，反制格门对它是真命题不误判，无须像 build 多样性那样豁免；build 多样性豁免它是因『弱格应比强格低 ≥20pp』对『处处偏弱的对照物』范畴不适用，两门待遇差异是各自判据语义决定，非不一致）",
	}


# ---------- 三不变量跨格聚合 ----------

static func _matrix_invariants(cells: Array) -> Array:
	var checked: int = 0
	var identical: int = 0
	var dt: int = 0
	var un: int = 0
	var eff: int = 0
	var stamped: int = 0
	for c in cells:
		var cd: Dictionary = c
		var det: Dictionary = (cd["meta"] as Dictionary).get("determinism", {})
		checked += int(det.get("checked", 0))
		identical += int(det.get("identical", 0))
		var agg: Dictionary = cd["agg"]
		dt += int((agg["decisions"] as Dictionary)["total"])
		un += int((agg["decisions"] as Dictionary)["unannotated"])
		eff += int(agg["effective"])
		stamped += int((agg.get("report_provenance", {}) as Dictionary).get("stamped", 0))
	var out: Array = []
	out.append({
		"n": 1, "title": "扫荡等价性（同 seed 二次 resolve 逐位一致）",
		"measured": "全矩阵 %d/%d 抽检场 final_state_hash 一致" % [identical, checked],
		"verdict": V_PASS if checked > 0 and identical == checked else (V_FAIL if checked > 0 else V_NA),
		"note": "" if checked > 0 else "本批未抽检",
	})
	out.append({
		"n": 2, "title": "每个 Action 标注来源（source/row_id + rule_fire）",
		"measured": "全矩阵 %d/%d decision 事件均带来源与 rule_fire" % [dt - un, dt],
		"verdict": V_PASS if dt > 0 and un == 0 else (V_FAIL if un > 0 else V_NA),
		"note": "%d 个 decision 缺标注" % un if un > 0 else "",
	})
	out.append(_invariant3(stamped, eff))
	return out


# ---------- 矩阵 markdown 渲染 ----------

static func render_matrix_markdown(matrix: Dictionary, cells: Array, meta: Dictionary) -> String:
	var cov: Dictionary = matrix["coverage"]
	var L: Array = []
	L.append("# 矩阵扫描报告 · 九断言参数扫描（C8）")
	L.append("")
	L.append("> 多格驱动器：每格 %d 场（seed %d 起），覆盖 %d/%d 格。**断言结论 = 本轮常量下的读数**，" % [
		int(meta.get("runs_per_cell", 0)), int(meta.get("base_seed", 0)), int(cov["covered_count"]), int(cov["total"])])
	L.append("> 调参循环每 session 只动一个旋钮（BACKLOG 纪律）；缺格逐条标注缺什么内容。")
	L.append("")

	L.append("## 本轮常量（旋钮记录，跨轮对照用）")
	L.append("")
	L.append("| 常量 | 值 | 说明 |")
	L.append("|---|---:|---|")
	L.append("| `BattleSim.DAMAGE_SCALE_BP` | %d | **← C8 第一轮所调旋钮**（全局伤害系数，10000=不缩放） |" % BattleSim.DAMAGE_SCALE_BP)
	L.append("| `BattleSim.BASE_HIT_BP` | %d | 基础命中 |" % BattleSim.BASE_HIT_BP)
	L.append("| `BattleSim.EVASION_TO_BP` | %d | 闪避→命中扣减 |" % BattleSim.EVASION_TO_BP)
	L.append("| `BattleSim.INTERNAL_DEFENSE_DIV` | %d | 内伤防御减免除数 |" % BattleSim.INTERNAL_DEFENSE_DIV)
	L.append("| `BattleSim.MAX_ROUNDS` | %d | 回合上限（timeout） |" % BattleSim.MAX_ROUNDS)
	L.append("| `BattleSim.ESCAPE_GAIN` | %d | 每次撤离累积脱离值 |" % BattleSim.ESCAPE_GAIN)
	L.append("| `EscapeModel.DEFAULT_ESCAPE_THRESHOLD` | %d | 脱离阈值默认 |" % EscapeModel.DEFAULT_ESCAPE_THRESHOLD)
	L.append("| `MobModifiers.SURROUND_EVASION_PENALTY_BP` | %d | 被围闪避惩罚 |" % MobModifiers.SURROUND_EVASION_PENALTY_BP)
	L.append("| `MobModifiers.PINCER_DAMAGE_BONUS_BP` | %d | 夹击伤害加成 |" % MobModifiers.PINCER_DAMAGE_BONUS_BP)
	L.append("| `MobModifiers.SUPPRESSION_PER_EXTRA_PINNER_BP` | %d | 压制每档命中惩罚（封顶 %d） |" % [MobModifiers.SUPPRESSION_PER_EXTRA_PINNER_BP, MobModifiers.SUPPRESSION_MAX_BP])
	L.append("")

	L.append("## 格覆盖（%d/%d）" % [int(cov["covered_count"]), int(cov["total"])])
	L.append("")
	L.append("| 格 | scenario | 场次 | win | lose | escape | timeout | 中位回合 | 场均受击 | 每回合受击 |")
	L.append("|---|---|---:|---:|---:|---:|---:|---:|---:|---:|")
	var sorted_cells: Array = cells.duplicate()
	sorted_cells.sort_custom(func(a, b): return String((a as Dictionary)["cell"]["key"]) < String((b as Dictionary)["cell"]["key"]))
	for c in sorted_cells:
		var cd: Dictionary = c
		var agg: Dictionary = cd["agg"]
		L.append("| %s | `%s` | %d | %s | %s | %s | %s | %d | %s | %s |" % [
			String(cd["cell"]["key"]), String(cd["scenario"]), int(agg["effective"]),
			_pct(int(agg["rates"]["win"])), _pct(int(agg["rates"]["lose"])),
			_pct(int(agg["rates"]["escape"])), _pct(int(agg["rates"]["timeout"])),
			int(agg["turns"]["median"]),
			_centi(int(agg["hits"]["player_per_battle_centi"])), _centi(int(agg["hits"]["player_per_turn_centi"]))])
	L.append("")
	L.append("缺格（%d）：" % (int(cov["total"]) - int(cov["covered_count"])))
	L.append("")
	var reasons: Dictionary = cov["missing_reasons"]
	for reason in sorted_by_count(reasons):
		L.append("- %d 格：%s" % [int(reasons[reason]), reason])
	if not (cov["missing_ready"] as Array).is_empty():
		L.append("- normal·kill 缺格清单：%s" % "、".join(cov["missing_ready"]))
	if not (cov["off_matrix"] as Array).is_empty():
		L.append("- 矩阵外批次：%s" % "、".join(cov["off_matrix"]))
	L.append("")

	L.append("## 机制断言总览（九条）")
	L.append("")
	L.append("| # | 断言 | 适用格 | 判据 | 实测 | 结论 |")
	L.append("|---:|---|---|---|---|---|")
	for a in (matrix["assertions"] as Array):
		var ad: Dictionary = a
		L.append("| %d | %s | %s | %s | %s | **%s** |" % [
			int(ad["n"]), String(ad["title"]), String(ad["cell"]), String(ad["criterion"]),
			String(ad["measured"]), String(ad["verdict"])])
	L.append("")
	var notes: Array = []
	for a in (matrix["assertions"] as Array):
		if not String((a as Dictionary).get("note", "")).is_empty():
			notes.append("- **#%d**：%s" % [int((a as Dictionary)["n"]), String((a as Dictionary)["note"])])
	if not notes.is_empty():
		L.append("备注：")
		L.append_array(notes)
		L.append("")

	L.append("## 结构不变量（三条，跨格聚合）")
	L.append("")
	L.append("| # | 不变量 | 实测 | 结论 |")
	L.append("|:-:|---|---|---|")
	for iv in (matrix["invariants"] as Array):
		var ivd: Dictionary = iv
		L.append("| %s | %s | %s | **%s** |" % [_circled(int(ivd["n"])), String(ivd["title"]), String(ivd["measured"]), String(ivd["verdict"])])
	L.append("")
	L.append_array(_invariant_notes(matrix["invariants"] as Array))

	L.append("## DP2 收口硬门（Pareto 支配检查 + 反制格门 + build 多样性，S5）")
	L.append("")
	var pareto: Dictionary = matrix.get("pareto", {})
	L.append("| 检查 | 判据 | 实测 | 结论 |")
	L.append("|---|---|---|---|")
	var bd: Dictionary = pareto.get("build_diversity", {})
	L.append("| build 多样性 | 同 archetype 弱格比强格低 ≥20pp | %s | **%s** |" % [String(bd.get("measured", "")), String(bd.get("verdict", V_NA))])
	var dom: Dictionary = pareto.get("dominance", {})
	L.append("| Pareto 支配检查 | 无 build 支配全部他者（ε=%s/δ=%s） | %s | **%s** |" % [_pct(EPSILON_BP), _pct(DELTA_BP), String(dom.get("measured", "")), String(dom.get("verdict", V_NA))])
	var ccg: Dictionary = pareto.get("counter_cell_gate", {})
	L.append("| 反制格门 | 每 build 须有 ≥1 格失效（被超 δ 或低于自身阈值） | %s | **%s** |" % [String(ccg.get("measured", "")), String(ccg.get("verdict", V_NA))])
	L.append("")
	var pareto_notes: Array = []
	for key in ["build_diversity", "dominance", "counter_cell_gate"]:
		var pd: Dictionary = pareto.get(key, {})
		if not String(pd.get("note", "")).is_empty():
			pareto_notes.append("- **%s**：%s" % [key, String(pd["note"])])
	if not pareto_notes.is_empty():
		L.append("备注：")
		L.append_array(pareto_notes)
		L.append("")

	L.append("- 引擎 %s · 生成 %s · 全矩阵耗时 %d ms" % [String(meta.get("engine", "")), String(meta.get("generated_at", "")), int(meta.get("elapsed_ms", 0))])
	L.append("")
	return "\n".join(L)


# ---------- 矩阵小助手 ----------

## **只在 on_matrix 格内找**（P0-B 实测发现并修复的既有缺口）：坐标四元组匹配本身不检查 on_matrix，
## 若恰好有 off-matrix 内容与某 on-matrix 格坐标四元组相同（如 #8a 的 `curve_1v3_burst` 声明
## `matrix_role: off_matrix` 但坐标仍是 1v3·normal·standoff·kill，与 `skirmish_1v3` 撞坐标），旧实现会
## 按 cells 扫描序取第一个匹配（文件名字典序，off-matrix 内容常因命名靠前被误选），把实验性内容错配进
## #4/#6 这类假定"两侧皆为矩阵格"的跨格对照。加 on_matrix 门槛后只认真矩阵格，off-matrix 内容天然让路。
static func _find_cell(cells: Array, matchup: String, grade: String, topology: String, stance: String) -> Dictionary:
	for c in cells:
		var cell: Dictionary = (c as Dictionary)["cell"]
		if String(cell["matchup"]) == matchup and String(cell["grade"]) == grade \
			and String(cell["topology"]) == topology and String(cell["stance"]) == stance \
			and bool(cell["on_matrix"]):
			return c
	return {}


static func _cell_hits(cell_entry: Dictionary, key: String) -> int:
	return int(((cell_entry["agg"] as Dictionary)["hits"] as Dictionary)[key])


## 两个「厘」值的比值（仍以厘承载：num/den ×100）；分母 ≤0 → -1（无法计算哨兵）。
static func _ratio_centi(num_centi: int, den_centi: int) -> int:
	if den_centi <= 0:
		return -1
	return num_centi * 100 / den_centi


## 比值厘 → "1.30×" 之类；-1 哨兵 → "无法计算"。
static func _ratiox(ratio_centi: int) -> String:
	if ratio_centi < 0:
		return "无法计算（分母 0）"
	return "%s×" % _centi(ratio_centi)


# ---------- 断言构造助手 ----------

## 不变量表后的备注段（单格/矩阵共用）。**此前不变量的 note 从不渲染**——③ 那句「结构保证：…无旁路估算」
## 只活在代码里，留档上它与①②并排显示为同样的「通过」，读的人看不到「这一行是怎么判出来的」。
## 断言段早就渲染 note（见上），不变量段漏了；补齐，顺带让 ③ 的守不住清单进留档。
static func _invariant_notes(invariants: Array) -> Array:
	var notes: Array = []
	for iv in invariants:
		var ivd: Dictionary = iv
		if not String(ivd.get("note", "")).is_empty():
			notes.append("- **%s**：%s" % [_circled(int(ivd["n"])), String(ivd["note"])])
	if notes.is_empty():
		return []
	var out: Array = ["备注："]
	out.append_array(notes)
	out.append("")
	return out


static func _a(n: int, title: String, cell: String, criterion: String, measured: String, verdict: String, note: String) -> Dictionary:
	return {"n": n, "title": title, "cell": cell, "criterion": criterion, "measured": measured, "verdict": verdict, "note": note}


static func _na(n: int, title: String, cell: String, note: String) -> Dictionary:
	return {"n": n, "title": title, "cell": cell, "criterion": "—", "measured": "—", "verdict": V_NA, "note": note}


# ---------- 整数统计助手 ----------

## count/total 的万分比（bp）；total<=0 → 0。
static func _rate_bp(count: int, total: int) -> int:
	if total <= 0:
		return 0
	return count * BP_MAX / total


## sum/n 的「厘」（×100 整数，如 1234 = 12.34）；n<=0 → 0。
static func _mean_centi(sum: int, n: int) -> int:
	if n <= 0:
		return 0
	return sum * 100 / n


static func _median(sorted_arr: Array) -> int:
	var sz: int = sorted_arr.size()
	if sz == 0:
		return 0
	if sz % 2 == 1:
		return int(sorted_arr[sz / 2])
	# 偶数：取中间两者的整数均值（向下取整，确定性）。
	return (int(sorted_arr[sz / 2 - 1]) + int(sorted_arr[sz / 2])) / 2


## bp（万分比）→ "9.20%"（纯整数格式化）。
static func _pct(bp: int) -> String:
	var whole: int = bp / 100
	var frac: int = bp % 100
	return "%d.%02d%%" % [whole, frac]


## bp 差 → "+31.67pp" / "-8.00pp"（百分点，带符号；#5 escape 率差格式化）。
static func _pp(bp: int) -> String:
	var sign: String = "+" if bp >= 0 else "-"
	var a: int = absi(bp)
	return "%s%d.%02dpp" % [sign, a / 100, a % 100]


## 厘（×100）→ "12.34"。
static func _centi(c: int) -> String:
	return "%d.%02d" % [c / 100, c % 100]


## 不变量序号 → 圈码字符（①②③）。越界回退阿拉伯数字。
static func _circled(n: int) -> String:
	var glyphs: PackedStringArray = ["①", "②", "③"]
	return glyphs[n - 1] if n >= 1 and n <= glyphs.size() else str(n)


## **报告直方图的排序 = 一条被声明的规则，不是「`sort()` 之后 `sort_custom` 恰好稳定」**（U1）。
## 常量名就是它的语义：**次数降序；同数按名升序**（名唯一 → 严格全序）。
##
## **旧写法为什么是假的（U1 实测，不是推的）**：旧代码是两趟——`keys.sort()`「先按名，稳定」再
## `sort_custom` 只按次数降序，而那个比较器**没有并列键**，于是「同数按名升序」这句话完全押在
## 「`sort_custom` 稳定」上。**Godot 的 `sort_custom` 不稳定，而它的不稳定有一条没人写下来的阈值**：
## 实测（`Godot 4.6.2-stable`，全同数最坏并列）**n ≤ 16 两趟法与本规则同解；n = 17 起给出的是名的
## 恰好逆序**（`SortArray` 在 `INTROSORT_THRESHOLD=16` 以下退化成插入排序 = 碰巧稳定，以上进 introsort
## = 不稳定）；n ≥ 40 起连逆序都不是，是分区留下的任意交错。
## **它一直是确定性的**（同输入同输出），但**它声明的语义在 17 键以上为假** —— 这正是
## 「把稳定性当成了事实」：确定性和「按声明的键排」是两件事，旧注释把前者当成了后者的证据。
##
## **零行为变化的口径（必须带作用域，别读成「无条件等价」）**：本函数今天的两个调用点键数都**有界 ≤ 16**
## ——`skip_reasons` 的键是 `ActionExecutor` 的 skip reason 词汇（**9 个定值**：unknown_skill/no_charges/
## cooldown/insufficient_qi/condition_false/no_legal_target/stance_suppressed/no_escape_route/immobilized），
## `missing_reasons` 的键是覆盖率分析里的 **3 个定值**文案。故本次改动在**全部可达输入**上逐位同解
## （不是「实测碰巧相同」，是「n ≤ 16 时插入排序稳定」这条可证性质 + 实测双查）。
## **在 17 键以上它不同解，而那正是修的东西** ——旧写法在那里给的是名的逆序。
const REPORT_TALLY_ORDER_RULE: StringName = &"count_desc_then_name_asc"


## `REPORT_TALLY_ORDER_RULE` 的唯一权威实现：`{名: 次数}` → 按 (次数降序, 名升序) 的键数组。
## **公开**是为了让门能钉住这条规则的**语义**而不是钉住某一份报告的行序——见 `test_sim_analysis` 的排序门。
## **确定性**：末级键是 Dictionary 的键（唯一）→ 比较器是**严格全序** → 与 `sort_custom` 是否稳定无关。
static func sorted_by_count(counts: Dictionary) -> Array:
	var keys: Array = counts.keys()
	keys.sort_custom(func(a, b):
		var ca: int = int(counts[a])
		var cb: int = int(counts[b])
		if ca != cb:
			return ca > cb              # 主键：次数降序
		return String(a) < String(b))   # 同数：名升序（键唯一 → 严格全序，不靠稳定性）
	return keys


## 报告样本事件的紧凑单行表示。
static func _fmt_event(e: Dictionary) -> String:
	var parts: Array = []
	for k in e:
		if k == "rule_fire":
			continue
		parts.append("%s=%s" % [k, str(e[k])])
	return ", ".join(parts)
