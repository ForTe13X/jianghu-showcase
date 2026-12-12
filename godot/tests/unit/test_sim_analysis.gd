extends GutTest
## C7c SimAnalysis 单测。聚合分析是 sim_runner 的可测内核（读盘/CLI 编排在 SceneTree 脚本，不便单测；
## 指标/断言/不变量标注全在纯静态 SimAnalysis）。覆盖：
##   1) 流式累加 → 聚合指标（结局分布/率 bp/中位回合/受击按阵营/伤亡/被动）；
##   2) 结构不变量②：decision 缺 source/row_id/rule_fire → unannotated 计入 → verdict 未达；全标注 → 通过；
##   2b) 结构不变量③：源码门（结算入口面钉死 + 全部汇入 `_resolve_core` + combat_lab 内无旁路 `BattleSim.` 调用）
##       ∧ 报告指纹（每份报告都是 `BattleSim._build_report` 的产物）→ 通过/未达/**0 场时不适用**；
##   3) 结构不变量①：determinism 抽检 checked/identical → 通过/未达/不适用；
##   4) 九断言标注：适用格（1v6·kill·defeat）算胜率 + 阈值判定；非适用格标不适用；
##   5) 整数格式化（中位偶/奇、pct、centi）；
##   6) 端到端：真 BattleSim.resolve_with 报告喂入 → 指标 + md 结构成立。

var _libs: Dictionary


func before_all() -> void:
	_libs = BattleAssembler.load_libs()


# ---------- 合成 report 工厂 ----------

## 合成 report。**刻意把 BattleSim 的报告指纹一起伪造出来**（`schema_version` + `_build_report` 全键集 +
## 与自身 `final_state` 自洽的 `final_state_hash`），否则本文件几十条断言测的那些批次会连带把不变量③
## 判 FAIL——而它们要测的是别的东西。
##
## **伪造得出来这件事本身就是 ③ 的第三条「守不住」**（见 `SimAnalysis._invariant3` 的 note）：报告指纹
## 认得出「简化」估算器（造不出完整 canonical 终态），认不出「照抄形状」的估算器。这里正是那个反例，
## 写在测试里而不是藏着——`test_invariant3_flags_a_report_that_did_not_come_from_battle_sim` 覆盖能认出的那一半。
func _report(result: String, turns: int, seed: int, events: Array, cas := {"player": 0, "enemy": 0}, key_events := []) -> Dictionary:
	var final_state := {"units": {"p": {"side": "player"}, "e": {"side": "enemy"}}}
	return {
		"schema_version": BattleSim.REPORT_SCHEMA_VERSION,
		"encounter_id": "encounter.test.synthetic",
		"topology_id": "topology.arena.standoff",
		"seed": seed,
		"result": result,
		"turns": turns,
		"objective_result": "success" if result == "win" else "fail",
		"final_state_hash": StateHash.of(final_state),
		"summary": {"casualties": cas, "key_events": key_events},
		"outcome": {},
		"events": events,
		"final_state": final_state,
	}


func _decision(row_id := "slot_0", skips := []) -> Dictionary:
	var rf: Array = []
	for reason in skips:
		rf.append({"row_id": row_id, "outcome": "skipped", "reason": reason})
	return {"type": "decision", "source": "slot", "row_id": row_id, "slot_index": 0, "rule_fire": rf}


func _hit(target: String) -> Dictionary:
	return {"type": "hit", "actor": "x", "target": target}


func _meta_1v6_kill() -> Dictionary:
	return {
		"player_stance": "kill", "player_count": 1, "enemy_total": 6, "objective": "defeat",
		"arena_has_exit": false, "player_surrounded": true, "sweep_allowed": false,
		"determinism": {"checked": 5, "identical": 5},
		"scenario": "encircle_1v6", "encounter_id": "encounter.qinghe.encircle_1v6",
		"topology_id": "topology.arena.encircle", "base_seed": 1, "runs": 10,
		"engine": "4.6.2", "generated_at": "t", "elapsed_ms": 3,
	}


func _assertion(agg: Dictionary, n: int) -> Dictionary:
	for a in (agg["assertions"] as Array):
		if int((a as Dictionary)["n"]) == n:
			return a
	return {}


func _invariant(agg: Dictionary, n: int) -> Dictionary:
	for iv in (agg["invariants"] as Array):
		if int((iv as Dictionary)["n"]) == n:
			return iv
	return {}


# ---------- 1) 聚合指标 ----------

func test_result_distribution_and_rates() -> void:
	var acc := SimAnalysis.new_accumulator()
	# 6 win / 3 lose / 1 timeout（10 有效场）。
	for s in 6:
		SimAnalysis.accumulate(acc, _report("win", 4, s, []))
	for s in 3:
		SimAnalysis.accumulate(acc, _report("lose", 8, 100 + s, []))
	SimAnalysis.accumulate(acc, _report("timeout", 50, 200, []))
	var agg := SimAnalysis.finalize(acc, _meta_1v6_kill())
	assert_eq(int(agg["n"]), 10)
	assert_eq(int(agg["effective"]), 10)
	assert_eq(int(agg["results"]["win"]), 6)
	assert_eq(int(agg["rates"]["win"]), 6000, "6/10 = 6000 bp")
	assert_eq(int(agg["rates"]["lose"]), 3000)
	assert_eq(int(agg["rates"]["timeout"]), 1000)


func test_error_reports_excluded_from_rate_denominator() -> void:
	var acc := SimAnalysis.new_accumulator()
	SimAnalysis.accumulate(acc, {"result": "", "error": "boom"})   # 错误报告
	for s in 9:
		SimAnalysis.accumulate(acc, _report("win", 3, s, []))
	var agg := SimAnalysis.finalize(acc, _meta_1v6_kill())
	assert_eq(int(agg["n"]), 10, "总场含错误")
	assert_eq(int(agg["effective"]), 9, "率的分母排除错误场")
	assert_eq(int(agg["results"]["error"]), 1)
	assert_eq(int(agg["rates"]["win"]), 10000, "9/9 非错误场全胜 = 10000 bp")


func test_turn_stats_median_odd_and_mean() -> void:
	var acc := SimAnalysis.new_accumulator()
	for t in [3, 5, 9]:
		SimAnalysis.accumulate(acc, _report("win", t, t, []))
	var agg := SimAnalysis.finalize(acc, _meta_1v6_kill())
	assert_eq(int(agg["turns"]["median"]), 5, "奇数取中")
	assert_eq(int(agg["turns"]["min"]), 3)
	assert_eq(int(agg["turns"]["max"]), 9)
	assert_eq(int(agg["turns"]["mean_centi"]), 566, "(3+5+9)/3 = 5.666 → 566 厘（向下取整）")


func test_turn_median_even() -> void:
	var acc := SimAnalysis.new_accumulator()
	for t in [4, 6, 8, 10]:
		SimAnalysis.accumulate(acc, _report("win", t, t, []))
	var agg := SimAnalysis.finalize(acc, _meta_1v6_kill())
	assert_eq(int(agg["turns"]["median"]), 7, "偶数取中间两者整数均值 (6+8)/2=7")


func test_hits_partitioned_by_side() -> void:
	var acc := SimAnalysis.new_accumulator()
	# 一场：玩家挨 2 击、敌挨 3 击，5 回合。
	var ev := [_hit("p"), _hit("p"), _hit("e"), _hit("e"), _hit("e")]
	SimAnalysis.accumulate(acc, _report("win", 5, 1, ev))
	var agg := SimAnalysis.finalize(acc, _meta_1v6_kill())
	assert_eq(int(agg["hits"]["player_total"]), 2)
	assert_eq(int(agg["hits"]["enemy_total"]), 3)
	assert_eq(int(agg["hits"]["player_per_battle_centi"]), 200, "2/1 场 = 2.00")
	assert_eq(int(agg["hits"]["player_per_turn_centi"]), 40, "2/5 回合 = 0.40")


func test_casualties_and_passive_accumulate() -> void:
	var acc := SimAnalysis.new_accumulator()
	SimAnalysis.accumulate(acc, _report("win", 4, 1, [{"type": "passive", "actor": "p", "fired": true}, {"type": "passive", "actor": "p", "fired": false}], {"player": 1, "enemy": 5}))
	SimAnalysis.accumulate(acc, _report("win", 4, 2, [{"type": "passive", "actor": "p", "fired": true}], {"player": 0, "enemy": 6}))
	var agg := SimAnalysis.finalize(acc, _meta_1v6_kill())
	assert_eq(int(agg["passive_fires_total"]), 2, "只计 fired=true")
	assert_eq(int(agg["casualties"]["player_per_battle_centi"]), 50, "(1+0)/2 = 0.50")
	assert_eq(int(agg["casualties"]["enemy_per_battle_centi"]), 550, "(5+6)/2 = 5.50")


# ---------- 2) 不变量②：Action 标注 ----------

func test_invariant2_all_annotated_pass() -> void:
	var acc := SimAnalysis.new_accumulator()
	SimAnalysis.accumulate(acc, _report("win", 3, 1, [_decision("slot_0", ["cooldown"]), _decision("slot_1", [])]))
	var agg := SimAnalysis.finalize(acc, _meta_1v6_kill())
	assert_eq(int(agg["decisions"]["total"]), 2)
	assert_eq(int(agg["decisions"]["unannotated"]), 0)
	assert_eq(String(_invariant(agg, 2)["verdict"]), SimAnalysis.V_PASS)
	# skip 原因直方图。
	assert_eq(int(agg["skip_reasons"]["cooldown"]), 1)


func test_invariant2_missing_row_id_flags_unannotated() -> void:
	var acc := SimAnalysis.new_accumulator()
	var bad := {"type": "decision", "source": "slot", "row_id": "", "rule_fire": []}   # 缺 row_id
	SimAnalysis.accumulate(acc, _report("win", 3, 1, [bad]))
	var agg := SimAnalysis.finalize(acc, _meta_1v6_kill())
	assert_eq(int(agg["decisions"]["unannotated"]), 1)
	assert_eq(String(_invariant(agg, 2)["verdict"]), SimAnalysis.V_FAIL)


func test_invariant2_missing_rule_fire_flags_unannotated() -> void:
	var acc := SimAnalysis.new_accumulator()
	var bad := {"type": "decision", "source": "slot", "row_id": "slot_0"}   # 无 rule_fire 键
	SimAnalysis.accumulate(acc, _report("win", 3, 1, [bad]))
	var agg := SimAnalysis.finalize(acc, _meta_1v6_kill())
	assert_eq(int(agg["decisions"]["unannotated"]), 1)
	assert_eq(String(_invariant(agg, 2)["verdict"]), SimAnalysis.V_FAIL)


# ---------- 3) 不变量①：determinism 抽检 ----------

func test_invariant1_determinism_pass_fail_na() -> void:
	var acc := SimAnalysis.new_accumulator()
	SimAnalysis.accumulate(acc, _report("win", 3, 1, []))
	var m := _meta_1v6_kill()

	m["determinism"] = {"checked": 5, "identical": 5}
	assert_eq(String(_invariant(SimAnalysis.finalize(acc, m), 1)["verdict"]), SimAnalysis.V_PASS)

	m["determinism"] = {"checked": 5, "identical": 4}
	assert_eq(String(_invariant(SimAnalysis.finalize(acc, m), 1)["verdict"]), SimAnalysis.V_FAIL, "有不一致 → 未达")

	m["determinism"] = {"checked": 0, "identical": 0}
	assert_eq(String(_invariant(SimAnalysis.finalize(acc, m), 1)["verdict"]), SimAnalysis.V_NA, "未抽检 → 不适用")


# ---------- 3b) 不变量③：推演同构性（源码门 ∧ 报告指纹）----------
#
# **这一段以前只有一条测试，函数名叫 `test_invariant3_always_pass_by_construction`** —— 即它守的是
# 「这条永远绿」，不是「它坏了会红」。verdict 在 `sim_analysis.gd` 里是字面量 `V_PASS`，`eff==0` 也照打通过，
# 而留档里它与①②（真做了比对）并排显示成同样的「通过」。病历见 `reports/x5_overclaim_audit.md` M9。
#
# 现在 ③ = **源码门**（结算入口面钉死 + 全部汇入 `_resolve_core` + combat_lab 内无旁路 `BattleSim.` 调用）
# ∧ **报告指纹**（每份报告都是 `BattleSim._build_report` 的产物）。下面五条把两半都测了正反两向。

func test_invariant3_passes_when_source_gate_and_provenance_both_hold() -> void:
	var acc := SimAnalysis.new_accumulator()
	SimAnalysis.accumulate(acc, _report("win", 3, 1, []))
	var iv := _invariant(SimAnalysis.finalize(acc, _meta_1v6_kill()), 3)
	assert_eq(String(iv["verdict"]), SimAnalysis.V_PASS, "当前树：源码门过 + 1/1 场带指纹")
	assert_true(String(iv["measured"]).contains("1/1 场"), "实测列是**分子可小于分母的比**，不是场次数复述")
	assert_true(String(iv["note"]).contains("守不住"), "note 必须带守不住清单（过度声称比漏检更坏）")


## **能红的一半（报告面）**：喂一份缺 `outcome` 键的报告 → 它不是 `_build_report` 的产物 → ③ 未达。
## 这正是「有人往 sim_runner 里塞一条旁路估算器」在分析侧的可观察形状。
func test_invariant3_flags_a_report_that_did_not_come_from_battle_sim() -> void:
	var acc := SimAnalysis.new_accumulator()
	var forged := _report("win", 3, 1, [])
	forged.erase("outcome")                       # 简化估算器：没有战果投影这一段
	SimAnalysis.accumulate(acc, forged)
	SimAnalysis.accumulate(acc, _report("win", 3, 2, []))
	var iv := _invariant(SimAnalysis.finalize(acc, _meta_1v6_kill()), 3)
	assert_eq(String(iv["verdict"]), SimAnalysis.V_FAIL, "2 场里 1 场没指纹 → 未达")
	assert_true(String(iv["measured"]).contains("1/2 场"), "分子小于分母，读报告的人看得见")


## **能红的一半（报告面·hash 自洽）**：形状齐了但 `final_state_hash` 与自己的 `final_state` 对不上
## → 这份终态不是被真结算算出来又 hash 的。**这一条正是「简化」估算器最难伪造的那道**。
func test_invariant3_flags_a_report_whose_hash_does_not_match_its_own_final_state() -> void:
	var acc := SimAnalysis.new_accumulator()
	var forged := _report("win", 3, 1, [])
	forged["final_state_hash"] = "deadbeef"
	SimAnalysis.accumulate(acc, forged)
	assert_eq(String(_invariant(SimAnalysis.finalize(acc, _meta_1v6_kill()), 3)["verdict"]),
		SimAnalysis.V_FAIL, "hash 与终态对不上 → 未达")


## **0 场 → 不适用，不是通过**。旧实现在 `eff==0` 时照打「通过」——对着空集宣布「N 场全经 resolve_with」。
## 与①「未抽检 → 不适用」同档（本棒 ② 那条的病也是这个：无从起判被渲染成阴性结论）。
func test_invariant3_is_na_not_pass_when_the_batch_has_no_reports() -> void:
	var agg := SimAnalysis.finalize(SimAnalysis.new_accumulator(), _meta_1v6_kill())
	var iv := _invariant(agg, 3)
	assert_eq(String(iv["verdict"]), SimAnalysis.V_NA, "0 场 → 报告面无从起判 → 不适用")
	assert_true(String(iv["measured"]).contains("0/0 场"))


## **源码门本身（结构门）**：扫的是真源码而不是空集。
## **变异钉**：往 `battle_sim.gd` 加一个不汇入 `_resolve_core` 的 `static func resolve_fast(...)` → 入口面
## 漂移 → 本条与上面 5 条 ③ 断言一起红；往 `sim_runner.gd` 加一句 `BattleSim.resolve_probe(...)` 旁路
## → sim harness 白名单违规 → 同样红。两钉均已在一次性 worktree 里实跑过（见 STATUS）。
func test_resolution_surface_scan_reads_the_real_source_and_finds_no_bypass() -> void:
	var scan := SimAnalysis.scan_resolution_surface()
	assert_eq(scan["violations"], [], "当前树不该有旁路结算路径")
	assert_true(bool(scan["ok"]))
	# 反空转：真扫到了东西（扫到空集时上面那条恒绿）。
	assert_gte((scan["scanned"] as Array).size(), SimAnalysis.MIN_SCANNED_GD,
		"真扫到了 combat_lab 的 .gd，扫到的是 %s" % [scan["scanned"]])
	assert_true((scan["scanned"] as Array).has(SimAnalysis.SIM_RUNNER_SRC), "扫描面必须含批量 harness 本体")
	var expected: Array = []
	for e in SimAnalysis.RESOLUTION_ENTRIES:
		expected.append(String(e))
	expected.sort()
	assert_eq(scan["entries"], expected, "结算入口面 = CONTRACT §核心入口 钉死的三条")


## 源码门的两个纯函数小助手各自可测（免得「门绿」建立在解析器根本没解析出东西上）。
func test_source_scan_helpers_parse_calls_and_ignore_constants() -> void:
	assert_eq(SimAnalysis._battle_sim_calls("\tvar r := BattleSim.resolve_with(setup, seed, [], libs, arena)"),
		["resolve_with"], "带括号 = 调用")
	assert_eq(SimAnalysis._battle_sim_calls("\tL.append(\"%d\" % BattleSim.BASE_HIT_BP)"), [],
		"常量引用（无括号）不是结算路径，不该误报")
	assert_eq(SimAnalysis._battle_sim_calls("\tvar a := BattleSim.resolve(s, 1); var b := BattleSim.resolve_probe(s, 1, [], l, m)"),
		["resolve", "resolve_probe"], "一行两处都要抓到")


# ---------- 4) 九断言标注 ----------

func test_assertion1_applicable_win_rate_pass() -> void:
	var acc := SimAnalysis.new_accumulator()
	for s in 10:                                 # 10 场全 lose → 胜率 0% < 10% → 通过
		SimAnalysis.accumulate(acc, _report("lose", 6, s, []))
	var agg := SimAnalysis.finalize(acc, _meta_1v6_kill())
	var a1 := _assertion(agg, 1)
	assert_eq(String(a1["verdict"]), SimAnalysis.V_PASS)


func test_assertion1_win_rate_at_threshold_fails() -> void:
	var acc := SimAnalysis.new_accumulator()
	SimAnalysis.accumulate(acc, _report("win", 4, 0, []))     # 1 win
	for s in 9:                                                # 9 lose → 胜率 1000bp = 10%（非 <10%）→ 未达
		SimAnalysis.accumulate(acc, _report("lose", 6, 1 + s, []))
	var agg := SimAnalysis.finalize(acc, _meta_1v6_kill())
	assert_eq(int(agg["rates"]["win"]), 1000)
	assert_eq(String(_assertion(agg, 1)["verdict"]), SimAnalysis.V_FAIL, "10% 不满足 <10%")


func test_assertion1_not_applicable_for_duel() -> void:
	var acc := SimAnalysis.new_accumulator()
	SimAnalysis.accumulate(acc, _report("win", 4, 1, []))
	var m := _meta_1v6_kill()
	m["player_count"] = 1
	m["enemy_total"] = 1                          # 1v1 → 断言1 不适用
	var agg := SimAnalysis.finalize(acc, m)
	assert_eq(String(_assertion(agg, 1)["verdict"]), SimAnalysis.V_NA)


## #1 的 grade gate（codex review High1）：非 normal 的 1v6·kill 高胜率**是设计意图**
## （传奇/控制 build 打 1v6 = build 多样性断言的载体），不得被判成「normal 硬刚 <10%」FAIL。
## 负例强度：这三格全是 100% 胜——无 gate 则必 FAIL 并污染 rollup。
func test_assertion1_master_grade_is_na() -> void:
	var acc := SimAnalysis.new_accumulator()
	for s in 10:                                  # 全胜：无 grade gate 会 FAIL
		SimAnalysis.accumulate(acc, _report("win", 6, s, []))
	var m := _meta_1v6_kill()
	m["player_grade"] = "master"
	var agg := SimAnalysis.finalize(acc, m)
	var a1 := _assertion(agg, 1)
	assert_eq(String(a1["verdict"]), SimAnalysis.V_NA, "master 1v6·kill → #1 不适用（判在 #3/多样性断言）")
	assert_true(String(a1["note"]).contains("master"), "NA 理由标注实际 grade")


func test_assertion1_legend_grade_is_na() -> void:
	var acc := SimAnalysis.new_accumulator()
	for s in 10:
		SimAnalysis.accumulate(acc, _report("win", 6, s, []))
	var m := _meta_1v6_kill()
	m["player_grade"] = "legend"
	var agg := SimAnalysis.finalize(acc, m)
	assert_eq(String(_assertion(agg, 1)["verdict"]), SimAnalysis.V_NA, "legend 1v6·kill → #1 不适用")


func test_assertion1_control_offmatrix_grade_is_na() -> void:
	var acc := SimAnalysis.new_accumulator()
	for s in 10:
		SimAnalysis.accumulate(acc, _report("win", 6, s, []))
	var m := _meta_1v6_kill()
	m["player_grade"] = "control"                 # off-matrix grade（ST4b）
	var agg := SimAnalysis.finalize(acc, m)
	assert_eq(String(_assertion(agg, 1)["verdict"]), SimAnalysis.V_NA, "control 1v6·kill → #1 不适用")


func test_assertion1_normal_grade_still_evaluated() -> void:
	# 正例守卫：grade gate 不得把 normal 基线也 NA 掉（默认 player_grade 缺省即 normal）。
	var acc := SimAnalysis.new_accumulator()
	for s in 10:
		SimAnalysis.accumulate(acc, _report("lose", 6, s, []))
	var m := _meta_1v6_kill()
	m["player_grade"] = "normal"
	var agg := SimAnalysis.finalize(acc, m)
	assert_eq(String(_assertion(agg, 1)["verdict"]), SimAnalysis.V_PASS, "normal 1v6·kill 仍照判")


func test_assertion9_reports_median_when_defeat() -> void:
	var acc := SimAnalysis.new_accumulator()
	for t in [5, 7, 9]:
		SimAnalysis.accumulate(acc, _report("win", t, t, []))
	var agg := SimAnalysis.finalize(acc, _meta_1v6_kill())
	var a9 := _assertion(agg, 9)
	assert_eq(String(a9["verdict"]), SimAnalysis.V_MEASURED, "objective=defeat → 报中位")
	assert_true(String(a9["measured"]).contains("7"), "中位 7 出现在实测串")


func test_assertion2_na_without_breakout() -> void:
	var acc := SimAnalysis.new_accumulator()
	SimAnalysis.accumulate(acc, _report("win", 4, 1, []))
	var agg := SimAnalysis.finalize(acc, _meta_1v6_kill())   # stance=kill → 断言2 不适用
	assert_eq(String(_assertion(agg, 2)["verdict"]), SimAnalysis.V_NA)


func test_nine_assertions_present() -> void:
	var acc := SimAnalysis.new_accumulator()
	SimAnalysis.accumulate(acc, _report("win", 4, 1, []))
	var agg := SimAnalysis.finalize(acc, _meta_1v6_kill())
	assert_eq((agg["assertions"] as Array).size(), 9, "九条断言齐全")
	assert_eq((agg["invariants"] as Array).size(), 3, "三条不变量齐全")


# ---------- 5) markdown 结构 ----------

func test_render_markdown_has_sections() -> void:
	var acc := SimAnalysis.new_accumulator()
	SimAnalysis.accumulate(acc, _report("lose", 6, 1, [_decision("slot_0", ["cooldown", "insufficient_qi"])], {"player": 1, "enemy": 2}, [{"type": "death", "actor": "p"}]))
	var agg := SimAnalysis.finalize(acc, _meta_1v6_kill())
	var md := SimAnalysis.render_markdown(agg, _meta_1v6_kill())
	assert_true(md.contains("# 批量模拟报告"), "有标题")
	assert_true(md.contains("## 批量统计"), "有统计段")
	assert_true(md.contains("## 机制断言"), "有断言段")
	assert_true(md.contains("## 结构不变量"), "有不变量段")
	assert_true(md.contains("## 归因样本"), "有归因段")
	assert_true(md.contains("cooldown"), "skip 原因直方图含 cooldown")
	# **不变量的 note 必须进留档**：以前只渲染断言的 note，于是 ③「这一行是怎么判出来的 / 它守不住什么」
	# 一个字都到不了读报告的人眼前（x5_overclaim_audit M9 的配套改动 2）。
	assert_true(md.contains("守不住"), "③ 的守不住清单必须渲染进单格 md，不能只活在代码注释里")


# ---------- 6) 端到端：真 resolve → 分析 ----------

# ==================== 矩阵合并（C8） ====================

## 矩阵格 fixture：合成 report 走真 accumulate/finalize → evaluate_matrix 的 cell 条目。
## hits = 每场玩家受击数，turns = 每场回合数 → per_battle_centi = hits×100，per_turn_centi = hits×100/turns。
func _mcell(scenario: String, pc: int, et: int, topo: String, stance: String, surrounded: bool, hits: int, turns: int, result := "lose", extra_events := []) -> Dictionary:
	var ev: Array = []
	for h in hits:
		ev.append(_hit("p"))
	ev.append_array(extra_events)
	var acc := SimAnalysis.new_accumulator()
	SimAnalysis.accumulate(acc, _report(result, turns, 1, ev))
	var meta := {
		"scenario": scenario, "encounter_id": "encounter.test.%s" % scenario,
		"topology_id": "topology.arena." + topo, "objective": "defeat",
		"arena_has_exit": false, "sweep_allowed": false,
		"player_count": pc, "enemy_total": et, "player_stance": stance, "player_surrounded": surrounded,
		"determinism": {"checked": 2, "identical": 2},
		"base_seed": 1, "runs": 1, "engine": "t", "generated_at": "t", "elapsed_ms": 1,
	}
	var agg := SimAnalysis.finalize(acc, meta)
	return {"scenario": scenario, "cell": SimAnalysis.classify_cell(meta), "meta": meta, "agg": agg}


func _massert(matrix: Dictionary, n: int) -> Dictionary:
	for a in (matrix["assertions"] as Array):
		if int((a as Dictionary)["n"]) == n:
			return a
	return {}


func _minvariant(matrix: Dictionary, n: int) -> Dictionary:
	for iv in (matrix["invariants"] as Array):
		if int((iv as Dictionary)["n"]) == n:
			return iv
	return {}


# ---------- 格分类 ----------

func test_classify_cell_on_matrix() -> void:
	var cell := SimAnalysis.classify_cell({
		"player_count": 1, "enemy_total": 3,
		"topology_id": "topology.arena.standoff", "player_stance": "kill",
	})
	assert_eq(String(cell["matchup"]), "1v3")
	assert_eq(String(cell["grade"]), "normal", "缺 player_grade → 默认 normal")
	assert_eq(String(cell["topology"]), "standoff")
	assert_eq(String(cell["key"]), "1v3·normal·standoff·kill")
	assert_true(bool(cell["on_matrix"]))


func test_classify_cell_off_matrix() -> void:
	var cell := SimAnalysis.classify_cell({
		"player_count": 2, "enemy_total": 5,
		"topology_id": "topology.arena.standoff", "player_stance": "kill",
	})
	assert_false(bool(cell["on_matrix"]), "2v5 不在 {1v1,1v3,1v6} 桶 → off-matrix（照跑不占格）")


func test_classify_cell_control_grade_off_matrix() -> void:
	# ST4b：控制 build（player_grade=control）→ grade ∉ MATRIX_GRADES{normal,master} → off-matrix，
	# 与 skirmish_1v3（1v3·normal·standoff·kill，#4 载体）**不同格不碰撞**（设计 §5）。
	var cell := SimAnalysis.classify_cell({
		"player_count": 1, "enemy_total": 3,
		"topology_id": "topology.arena.standoff", "player_stance": "kill",
		"player_grade": "control",
	})
	assert_eq(String(cell["grade"]), "control", "grade 从 player_grade 派生")
	assert_eq(String(cell["key"]), "1v3·control·standoff·kill", "控制 build 自成一格键")
	assert_false(bool(cell["on_matrix"]), "control ∉ {normal,master} → off-matrix，不占 #4/#6 baseline 格")


func test_classify_cell_master_grade_on_matrix() -> void:
	# grade=master 仍在矩阵内（词汇预留，C9+ 内容成型后照挂）。
	var cell := SimAnalysis.classify_cell({
		"player_count": 1, "enemy_total": 6,
		"topology_id": "topology.arena.encircle", "player_stance": "kill",
		"player_grade": "master",
	})
	assert_eq(String(cell["key"]), "1v6·master·encircle·kill")
	assert_true(bool(cell["on_matrix"]), "master ∈ MATRIX_GRADES → on-matrix")


# ---------- manifest v0（DP2 §15.2）：显式 matrix_role/power_tier 取代 grade 推断 ----------

func test_classify_cell_without_manifest_keys_unchanged() -> void:
	# 未声明 manifest_* 键（现全部 8 个 on-matrix scenario 的状态）→ 逐位复现旧 grade 推断行为，
	# 迁移硬门（DP2 §15.2「八格读数逐位不变」）落在这条断言上。
	var meta := {
		"player_count": 1, "enemy_total": 3,
		"topology_id": "topology.arena.standoff", "player_stance": "kill",
		"player_grade": "normal",
	}
	var cell := SimAnalysis.classify_cell(meta)
	assert_eq(String(cell["key"]), "1v3·normal·standoff·kill")
	assert_true(bool(cell["on_matrix"]))


func test_classify_cell_manifest_power_tier_overrides_grade_label() -> void:
	# manifest_power_tier 存在时，格键的 grade 段改读它（即使与 player_grade 不同）。
	var cell := SimAnalysis.classify_cell({
		"player_count": 1, "enemy_total": 3,
		"topology_id": "topology.arena.standoff", "player_stance": "kill",
		"player_grade": "normal", "manifest_power_tier": "legend",
	})
	assert_eq(String(cell["grade"]), "legend")
	assert_eq(String(cell["key"]), "1v3·legend·standoff·kill")


func test_classify_cell_manifest_matrix_role_off_matrix_overrides_grade() -> void:
	# manifest_matrix_role="off_matrix" 显式声明离格，即使 grade="normal" 本会 on-matrix
	# （闭合 DP2 §15.2 提到的巧合失效场景：power_tier 拆开后 grade 推断不再可靠）。
	var cell := SimAnalysis.classify_cell({
		"player_count": 1, "enemy_total": 3,
		"topology_id": "topology.arena.standoff", "player_stance": "kill",
		"player_grade": "normal", "manifest_matrix_role": "off_matrix",
	})
	assert_false(bool(cell["on_matrix"]), "manifest 显式声明 off_matrix，取代 grade 推断")


func test_classify_cell_manifest_matrix_role_cell_overrides_grade() -> void:
	# 反向：manifest_matrix_role="cell" 即使 grade 不在 MATRIX_GRADES（如 control）也判 on-matrix。
	var cell := SimAnalysis.classify_cell({
		"player_count": 1, "enemy_total": 3,
		"topology_id": "topology.arena.standoff", "player_stance": "kill",
		"player_grade": "control", "manifest_matrix_role": "cell",
	})
	assert_true(bool(cell["on_matrix"]), "manifest 显式声明 cell，取代 grade 推断")


func test_load_case_manifest_indexes_real_cases_by_base_scenario() -> void:
	# 消费真实 data/cases/*.json（config 区分度 A/B pair，见 case_skirmish_config_{naive,serious}.json）。
	var manifest := SimAnalysis.load_case_manifest()
	assert_true(manifest.has("encounter.qinghe.skirmish_config_naive"))
	assert_true(manifest.has("encounter.qinghe.skirmish_config_serious"))
	var naive_case: Dictionary = manifest["encounter.qinghe.skirmish_config_naive"]
	assert_eq(String(naive_case["id"]), "case.dp2.skirmish_config_naive")
	assert_eq(String(naive_case["matrix_role"]), "off_matrix")
	assert_eq(String(naive_case["pair_id"]), "pair.dp2.config_ab")


# ---------- 覆盖统计 ----------

func test_matrix_coverage_counts() -> void:
	var cells := [
		_mcell("duel", 1, 1, "standoff", "kill", false, 4, 10),
		_mcell("skirmish", 1, 3, "standoff", "kill", false, 13, 5),
		_mcell("enc3", 1, 3, "encircle", "kill", true, 13, 5),
		_mcell("enc6", 1, 6, "encircle", "kill", true, 15, 4),
	]
	var cov: Dictionary = SimAnalysis.evaluate_matrix(cells)["coverage"]
	assert_eq(int(cov["total"]), 36, "4 轴矩阵 3×2×3×2 = 36 格")
	assert_eq(int(cov["covered_count"]), 4)
	var reasons: Dictionary = cov["missing_reasons"]
	var master_n := 0
	var breakout_n := 0
	var ready_n := 0
	for r in reasons:
		if String(r).begins_with("master"):
			master_n = int(reasons[r])
		elif String(r).begins_with("breakout"):
			breakout_n = int(reasons[r])
		else:
			ready_n = int(reasons[r])
	assert_eq(master_n, 18, "master 轴全缺 = 18 格")
	assert_eq(breakout_n, 9, "normal·breakout 全缺 = 9 格")
	assert_eq(ready_n, 5, "normal·kill 9 格已盖 4 → 缺 5")
	assert_eq((cov["missing_ready"] as Array).size(), 5)


# ---------- 跨格断言 #4（受击比）----------

func test_matrix_assert4_pass_per_turn() -> void:
	# 口径定案 C8.1：判据用**每回合**受击比。此格对复现真实数据的口径分歧——
	# 1v1：10 击/13 回合（每回合 0.76、场均 10.00）；1v3：9 击/3 回合（每回合 3.00、场均 9.00）。
	# 每回合比 3.00/0.76 = 3.94× ≥ 3 → 通过；场均比 9.00/10.00 = 0.90× 则会未达 → 证明口径切换的意义。
	var cells := [
		_mcell("duel", 1, 1, "standoff", "kill", false, 10, 13),
		_mcell("skirmish", 1, 3, "standoff", "kill", false, 9, 3),
	]
	var a4 := _massert(SimAnalysis.evaluate_matrix(cells), 4)
	assert_eq(String(a4["verdict"]), SimAnalysis.V_PASS, "每回合 3.94× ≥ 3 → 通过（场均 0.90× 已弃为参考）")
	assert_true(String(a4["measured"]).contains("每回合"), "实测串以每回合为主口径")
	assert_true(String(a4["measured"]).contains("3.94×"), "每回合比 3.94× 出现在实测串")
	assert_true(String(a4["measured"]).contains("0.90×"), "场均比 0.90× 附作参考")


func test_matrix_assert4_pass_at_threshold() -> void:
	# 1v1：4 击/8 回合（每回合 0.50）；1v3：12 击/8 回合（每回合 1.50）= 恰 3.00× → ≥3 → 通过（口径定案后的边界含义）。
	var cells := [
		_mcell("duel", 1, 1, "standoff", "kill", false, 4, 8),
		_mcell("skirmish", 1, 3, "standoff", "kill", false, 12, 8),
	]
	var a4 := _massert(SimAnalysis.evaluate_matrix(cells), 4)
	assert_eq(String(a4["verdict"]), SimAnalysis.V_PASS, "恰 3.00× 满足 ≥3（边界含在内）")


func test_matrix_assert4_fail_below_threshold() -> void:
	# 1v1：6 击/6 回合（每回合 1.00）；1v3：10 击/4 回合（每回合 2.50）= 2.50× < 3 → 未达。
	var cells := [
		_mcell("duel", 1, 1, "standoff", "kill", false, 6, 6),
		_mcell("skirmish", 1, 3, "standoff", "kill", false, 10, 4),
	]
	var a4 := _massert(SimAnalysis.evaluate_matrix(cells), 4)
	assert_eq(String(a4["verdict"]), SimAnalysis.V_FAIL, "每回合 2.50× < 3 → 未达")


func test_matrix_assert4_na_without_pair() -> void:
	# 只有 1v3（无同拓扑 1v1）→ 不适用。
	var cells := [_mcell("skirmish", 1, 3, "standoff", "kill", false, 13, 5)]
	var a4 := _massert(SimAnalysis.evaluate_matrix(cells), 4)
	assert_eq(String(a4["verdict"]), SimAnalysis.V_NA)


func test_matrix_assert4_ignores_cross_topology_pair() -> void:
	# 1v1 在 standoff、1v3 在 encircle → 非同拓扑，不成对 → 不适用。
	var cells := [
		_mcell("duel", 1, 1, "standoff", "kill", false, 4, 10),
		_mcell("enc3", 1, 3, "encircle", "kill", true, 13, 5),
	]
	assert_eq(String(_massert(SimAnalysis.evaluate_matrix(cells), 4)["verdict"]), SimAnalysis.V_NA)


func test_matrix_assert4_ignores_off_matrix_decoy() -> void:
	# 回归测试（P0-B 实测发现并修复的既有缺口）：off-matrix 内容（manifest 声明 matrix_role=off_matrix）
	# 恰好与真矩阵格撞坐标时，_find_cell 不得把它当矩阵格用于跨格对照——否则真正的矩阵格（此处 skirmish）
	# 会被扫描序更前的同坐标 off-matrix decoy 顶替（真实案例：#8a 的 curve_1v3_burst 曾顶替 skirmish_1v3）。
	# #4 的 measured 文本不含 scenario 名（只报拓扑+比值），故用比值反证：decoy 的 1 击/3 回合（每回合
	# 0.333）若被误用会把比值压到 0.666×（< 3 → 未达）；只有真正用上 skirmish 的 12 击/8 回合
	# （每回合 1.5）才会得到 3.00×（≥ 3 → 通过）——verdict==PASS 即证明 decoy 未被选中。
	var decoy := _mcell("decoy_offmatrix", 1, 3, "standoff", "kill", false, 1, 3)
	(decoy["meta"] as Dictionary)["manifest_matrix_role"] = "off_matrix"
	decoy["cell"] = SimAnalysis.classify_cell(decoy["meta"])
	var cells := [
		decoy,
		_mcell("duel", 1, 1, "standoff", "kill", false, 4, 8),
		_mcell("skirmish", 1, 3, "standoff", "kill", false, 12, 8),
	]
	var a4 := _massert(SimAnalysis.evaluate_matrix(cells), 4)
	assert_eq(String(a4["verdict"]), SimAnalysis.V_PASS, "应配对真矩阵格 skirmish（3.00×），不被 off-matrix decoy（会产生 0.666×）顶替")
	assert_true(String(a4["measured"]).contains("3.00×"), "实测串应含真矩阵格算出的 3.00×")


# ---------- 跨格断言 #6（被围对照）----------

func test_matrix_assert6_pass() -> void:
	# 未围 10 击/5 回合（2.00/回合）vs 被围 13 击/5 回合（2.60/回合）= 1.30× ≥ 1.20 → 通过。
	var cells := [
		_mcell("skirmish", 1, 3, "standoff", "kill", false, 10, 5),
		_mcell("enc3", 1, 3, "encircle", "kill", true, 13, 5),
	]
	var a6 := _massert(SimAnalysis.evaluate_matrix(cells), 6)
	assert_eq(String(a6["verdict"]), SimAnalysis.V_PASS)
	assert_true(String(a6["measured"]).contains("1.30×"))


func test_matrix_assert6_fail_below_margin() -> void:
	# 被围/未围 = 1.00× < 1.20 → 未达（「显著更高」不成立）。
	var cells := [
		_mcell("skirmish", 1, 3, "standoff", "kill", false, 10, 5),
		_mcell("enc3", 1, 3, "encircle", "kill", true, 10, 5),
	]
	assert_eq(String(_massert(SimAnalysis.evaluate_matrix(cells), 6)["verdict"]), SimAnalysis.V_FAIL)


func test_matrix_assert6_na_without_pair() -> void:
	# 只有被围格（无未围对照）→ 不适用。
	var cells := [
		_mcell("enc3", 1, 3, "encircle", "kill", true, 13, 5),
		_mcell("enc6", 1, 6, "encircle", "kill", true, 15, 4),
	]
	assert_eq(String(_massert(SimAnalysis.evaluate_matrix(cells), 6)["verdict"]), SimAnalysis.V_NA)


func test_matrix_assert6_ignores_off_matrix_decoy() -> void:
	# 回归测试（同 #4 的 P0-B 修复）：off-matrix decoy 撞真矩阵格坐标时不得被当成「未围」对照顶替真矩阵格。
	var decoy := _mcell("decoy_offmatrix", 1, 3, "standoff", "kill", false, 1, 3)
	(decoy["meta"] as Dictionary)["manifest_matrix_role"] = "off_matrix"
	decoy["cell"] = SimAnalysis.classify_cell(decoy["meta"])
	var cells := [
		decoy,
		_mcell("skirmish", 1, 3, "standoff", "kill", false, 10, 5),
		_mcell("enc3", 1, 3, "encircle", "kill", true, 13, 5),
	]
	var a6 := _massert(SimAnalysis.evaluate_matrix(cells), 6)
	assert_eq(String(a6["verdict"]), SimAnalysis.V_PASS, "应配对真矩阵格 skirmish 作未围对照，不被 off-matrix decoy 顶替")
	assert_true(String(a6["measured"]).contains("skirmish"), "实测串应引用真矩阵格 skirmish")
	assert_false(String(a6["measured"]).contains("decoy_offmatrix"), "off-matrix decoy 不得出现在 #6 的对照文本里")


# ---------- 断言 #5 跨格（集火捕网手 vs 默认目标规则 escape 率差）----------

## #5/#2 fixture：breakout escape 格——total 场里 escape_n 场脱离（其余 lose）、meta 带 player_focuses_controller。
## net_gated 默认 true（#5 载体恒有捕网敌）；#2 非 net 温和基线传 false。
func _mcell_escape(scenario: String, topo: String, focuses_controller: bool, escape_n: int, total: int, net_gated := true, grade := "normal") -> Dictionary:
	var acc := SimAnalysis.new_accumulator()
	for i in total:
		SimAnalysis.accumulate(acc, _report("escape" if i < escape_n else "lose", 6, i + 1, [_hit("p")]))
	var meta := {
		"scenario": scenario, "encounter_id": "encounter.test.%s" % scenario,
		"topology_id": "topology.arena." + topo, "objective": "escape",
		"arena_has_exit": true, "sweep_allowed": false,
		"player_count": 1, "enemy_total": 3, "player_stance": "breakout", "player_surrounded": true,
		"player_grade": grade, "player_focuses_controller": focuses_controller, "player_net_gated": net_gated,
		"determinism": {"checked": 2, "identical": 2},
		"base_seed": 1, "runs": total, "engine": "t", "generated_at": "t", "elapsed_ms": 1,
	}
	return {"scenario": scenario, "cell": SimAnalysis.classify_cell(meta), "meta": meta, "agg": SimAnalysis.finalize(acc, meta)}


## #3 fixture：master 备战 breakout 格——total 场里 win_n 胜 + escape_n 脱离（其余 lose）、grade=master、有 exit。
## net_gated 默认 false（备战精英通常不落被网封死格；可传 true 造 master net-gated 试 #5 grade gate）。
func _mcell_master_breakout(scenario: String, win_n: int, escape_n: int, total: int, net_gated := false) -> Dictionary:
	var acc := SimAnalysis.new_accumulator()
	for i in total:
		var result := "lose"
		if i < win_n:
			result = "win"
		elif i < win_n + escape_n:
			result = "escape"
		SimAnalysis.accumulate(acc, _report(result, 8, i + 1, [_hit("p")]))
	var meta := {
		"scenario": scenario, "encounter_id": "encounter.test.%s" % scenario,
		"topology_id": "topology.arena.encircle", "objective": "escape",
		"arena_has_exit": true, "sweep_allowed": false,
		"player_count": 1, "enemy_total": 3, "player_stance": "breakout", "player_surrounded": true,
		"player_grade": "master", "player_focuses_controller": false, "player_net_gated": net_gated,
		"determinism": {"checked": 2, "identical": 2},
		"base_seed": 1, "runs": total, "engine": "t", "generated_at": "t", "elapsed_ms": 1,
	}
	return {"scenario": scenario, "cell": SimAnalysis.classify_cell(meta), "meta": meta, "agg": SimAnalysis.finalize(acc, meta)}


func test_matrix_assert5_pass() -> void:
	# 集火 40/100（40%）vs 默认 10/100（10%）= 差 30pp ≥ 20pp → 通过。判别 = player_focuses_controller。
	var cells := [
		_mcell_escape("brk_focus", "encircle", true, 40, 100),
		_mcell_escape("brk_default", "encircle", false, 10, 100),
	]
	var a5 := _massert(SimAnalysis.evaluate_matrix(cells), 5)
	assert_eq(String(a5["verdict"]), SimAnalysis.V_PASS)
	assert_true(String(a5["measured"]).contains("+30.00pp"), "差值以百分点报出")
	assert_true(String(a5["measured"]).contains("brk_focus") and String(a5["measured"]).contains("brk_default"), "标注两变体来源")


func test_matrix_assert5_fail_below_20pp() -> void:
	# 集火 25% vs 默认 10% = 差 15pp < 20pp → 未达。
	var cells := [
		_mcell_escape("brk_focus", "encircle", true, 25, 100),
		_mcell_escape("brk_default", "encircle", false, 10, 100),
	]
	assert_eq(String(_massert(SimAnalysis.evaluate_matrix(cells), 5)["verdict"]), SimAnalysis.V_FAIL)


func test_matrix_assert5_na_without_both_variants() -> void:
	# 只有集火变体（无默认对照）→ 不适用（配对不成立）。
	var cells := [_mcell_escape("brk_focus", "encircle", true, 40, 100)]
	assert_eq(String(_massert(SimAnalysis.evaluate_matrix(cells), 5)["verdict"]), SimAnalysis.V_NA)


func test_matrix_assert5_na_only_default_variant() -> void:
	# 对偶补缺（对抗审查测试缺口）：只有默认变体（无集火对照）→ 不适用（配对不成立）。
	var cells := [_mcell_escape("brk_default", "encircle", false, 10, 100)]
	assert_eq(String(_massert(SimAnalysis.evaluate_matrix(cells), 5)["verdict"]), SimAnalysis.V_NA)


func test_matrix_assert5_ignores_master_cell() -> void:
	# grade gate（对抗审查 F2）：master net-gated breakout 格与 normal focus/default 同 matchup·topology → #5 配对
	# **只认 normal**，master 格不被按文件名序误当 focus/默认变体（否则可能挤掉真 normal 变体、翻 #5）。
	# 这里 master 格 focuses=false、net_gated=true，若无 grade gate 会被当默认变体；有 gate → 仍配 normal focus+default。
	var cells := [
		_mcell_escape("brk_master", "encircle", false, 5, 100, true, "master"),
		_mcell_escape("brk_focus", "encircle", true, 40, 100, true),
		_mcell_escape("brk_default", "encircle", false, 10, 100, true),
	]
	var a5 := _massert(SimAnalysis.evaluate_matrix(cells), 5)
	assert_eq(String(a5["verdict"]), SimAnalysis.V_PASS, "#5 只配 normal focus+default（30pp），忽略 master 格")
	assert_false(String(a5["measured"]).contains("brk_master"), "master 格不进 #5 配对")


func test_single_assert5_measured_for_breakout() -> void:
	# 单批（--sim）：breakout+exit → 报本批 escape + 集火/默认属性（差值需跨批相减，故 V_MEASURED 非 NA）。
	var cell := _mcell_escape("brk_focus", "encircle", true, 4, 10)
	var a5 := {}
	for a in ((cell["agg"] as Dictionary)["assertions"] as Array):
		if int((a as Dictionary)["n"]) == 5:
			a5 = a
	assert_eq(String(a5["verdict"]), SimAnalysis.V_MEASURED)
	assert_true(String(a5["measured"]).contains("集火 controller"), "单批标注集火目标规则属性")


# ---------- 断言 #7（认真配置 vs 朴素配置 objective 达成率差 ≥ 25pp）----------

## #7 fixture：config 区分度格——total 场里 win_n 场 win（objective defeat → objective_success），meta 带
## player_config_naive 判别位。1v2 standoff kill（off-matrix，不占矩阵格；#7 按实际组坐标扫，不受 MATRIX_MATCHUPS 限）。
## pair_id 非空时写入 manifest_pair_id（manifest v0 老尾巴：#7 分组键 = pair_id 优先，坐标 key 兜底）。
func _mcell_config(scenario: String, config_naive: bool, win_n: int, total: int, pair_id: String = "") -> Dictionary:
	var acc := SimAnalysis.new_accumulator()
	for i in total:
		SimAnalysis.accumulate(acc, _report("win" if i < win_n else "lose", 6, i + 1, [_hit("p")]))
	var meta := {
		"scenario": scenario, "encounter_id": "encounter.test.%s" % scenario,
		"topology_id": "topology.arena.standoff", "objective": "defeat",
		"arena_has_exit": false, "sweep_allowed": false,
		"player_count": 1, "enemy_total": 2, "player_stance": "kill", "player_surrounded": false,
		"player_grade": "normal", "player_config_naive": config_naive,
		"determinism": {"checked": 2, "identical": 2},
		"base_seed": 1, "runs": total, "engine": "t", "generated_at": "t", "elapsed_ms": 1,
	}
	if not pair_id.is_empty():
		meta["manifest_pair_id"] = pair_id
	return {"scenario": scenario, "cell": SimAnalysis.classify_cell(meta), "meta": meta, "agg": SimAnalysis.finalize(acc, meta)}


func test_matrix_assert7_pass() -> void:
	# 认真 55/100（55%）vs 朴素 15/100（15%）= 差 40pp ≥ 25pp → 通过。判别 = player_config_naive。
	var cells := [
		_mcell_config("cfg_serious", false, 55, 100),
		_mcell_config("cfg_naive", true, 15, 100),
	]
	var a7 := _massert(SimAnalysis.evaluate_matrix(cells), 7)
	assert_eq(String(a7["verdict"]), SimAnalysis.V_PASS)
	assert_true(String(a7["measured"]).contains("+40.00pp"), "差值以百分点报出")
	assert_true(String(a7["measured"]).contains("cfg_serious") and String(a7["measured"]).contains("cfg_naive"), "标注认真/朴素两来源")


func test_matrix_assert7_fail_below_25pp() -> void:
	# 认真 30% vs 朴素 15% = 差 15pp < 25pp → 未达。
	var cells := [
		_mcell_config("cfg_serious", false, 30, 100),
		_mcell_config("cfg_naive", true, 15, 100),
	]
	assert_eq(String(_massert(SimAnalysis.evaluate_matrix(cells), 7)["verdict"]), SimAnalysis.V_FAIL)


func test_matrix_assert7_na_without_both_variants() -> void:
	# 只有认真变体（无朴素对照）→ 不适用（配对不成立）。
	var cells := [_mcell_config("cfg_serious", false, 55, 100)]
	assert_eq(String(_massert(SimAnalysis.evaluate_matrix(cells), 7)["verdict"]), SimAnalysis.V_NA)


func test_matrix_assert7_na_only_naive_variant() -> void:
	# 对偶补缺：只有朴素变体（无认真对照）→ 不适用。
	var cells := [_mcell_config("cfg_naive", true, 15, 100)]
	assert_eq(String(_massert(SimAnalysis.evaluate_matrix(cells), 7)["verdict"]), SimAnalysis.V_NA)


func test_matrix_assert7_pair_id_ignores_coordinate_decoy() -> void:
	# 回归测试（manifest v0 老尾巴 session，STATUS 已知问题 #1）：无 manifest 声明、恰好撞同坐标
	# "1v2·normal·standoff·kill" 的 naive 判别位 decoy（模拟 skirmish_boss_ragqi）排在扫描序最前——
	# 旧「同坐标取第一个」实现会让 decoy 抢占 naive 槽、错配真正的 [认真] 变体；新实现按 manifest_pair_id
	# 精确配对，decoy（无 pair_id）应被排出该 pair，配对结果只反映真正登记的 40pp 差、不含 decoy。
	var decoy := _mcell_config("decoy_boss", true, 0, 100)   # config_naive=true，无 pair_id，win 0%
	var cells := [
		decoy,
		_mcell_config("cfg_serious", false, 55, 100, "pair.test.config_ab"),
		_mcell_config("cfg_naive", true, 15, 100, "pair.test.config_ab"),
	]
	var a7 := _massert(SimAnalysis.evaluate_matrix(cells), 7)
	assert_eq(String(a7["verdict"]), SimAnalysis.V_PASS)
	assert_true(String(a7["measured"]).contains("+40.00pp"), "配对差值取自 pair_id 声明的两个 case，非 decoy")
	assert_true(String(a7["measured"]).contains("cfg_serious") and String(a7["measured"]).contains("cfg_naive"),
		"标注真正登记的认真/朴素来源")
	assert_false(String(a7["measured"]).contains("decoy_boss"), "无 manifest 声明的同坐标 decoy 不得混入配对")


func test_matrix_assert7_ignores_triad_pair_id() -> void:
	# 回归测试（实测发现于本 session）：三成员共享同一 pair_id（如 S5 Pareto 对抗集 pair.dp2.pareto_boss，
	# control/legend/elemental 三 build）不是 #7 的二元 naive/serious 语义——若不加「恰好两个」门槛，
	# 三者中随意两个（按 player_config_naive 分槽）会被错配成一对，产出无意义的『认真 vs 朴素』读数。
	# 三成员 pair_id 应整体落坐标 fallback（各自坐标不同 → 各自孤立，不产生任何 #7 配对）。
	var triad_a := _mcell_config("triad_a", true, 0, 100, "pair.test.triad")
	var triad_b := _mcell_config("triad_b", false, 100, 100, "pair.test.triad")
	var triad_c := _mcell_config("triad_c", false, 50, 100, "pair.test.triad")
	# 让三者坐标互不相同（模拟真实 Pareto 三格坐标各异），确认坐标 fallback 下也配不成对。
	(triad_a["cell"] as Dictionary)["matchup"] = "1v1"
	(triad_b["cell"] as Dictionary)["matchup"] = "1v3"
	(triad_c["cell"] as Dictionary)["matchup"] = "1v6"
	var cells := [triad_a, triad_b, triad_c]
	assert_eq(String(_massert(SimAnalysis.evaluate_matrix(cells), 7)["verdict"]), SimAnalysis.V_NA,
		"三成员 pair_id 落坐标 fallback 后各自坐标不同、配不成对 → 不适用，不得配出虚假的『认真 vs 朴素』读数")


func test_single_assert7_measured_reports_config() -> void:
	# 单批（--sim）：报本批 objective 达成 + config 判别位（差值需跨批相减，故 V_MEASURED 非 NA）。
	var naive_cell := _mcell_config("cfg_naive", true, 15, 100)
	var a7 := {}
	for a in ((naive_cell["agg"] as Dictionary)["assertions"] as Array):
		if int((a as Dictionary)["n"]) == 7:
			a7 = a
	assert_eq(String(a7["verdict"]), SimAnalysis.V_MEASURED)
	assert_true(String(a7["measured"]).contains("朴素 L0"), "朴素批标注 config 判别位")


func test_config_naive_derivation() -> void:
	# 判别位派生（钉死定义「默认目标规则」）：真 seed loadout 经 sim_runner._derive_config_naive。
	# 朴素 build（chen_yu.naive，全默认 nearest）→ true；认真 build（chen_yu.debuff，xuedao 用非默认 lowest_hp）→ false。
	var Runner := load("res://labs/combat_lab/sim/sim_runner.gd")
	var libs := BattleAssembler.load_libs()
	var loadouts: Dictionary = libs["loadouts"]
	assert_true(Runner._derive_config_naive(loadouts["npc.qinghe.chen_yu.naive"], libs), "朴素 L0：每槽全用 skill 默认目标规则 → naive")
	assert_false(Runner._derive_config_naive(loadouts["npc.qinghe.chen_yu.debuff"], libs), "认真：xuedao 槽用非默认 lowest_hp → 非 naive")


# ---------- 断言 #8a（资源曲线 + debuff 时序，P0-B）----------

func test_resource_curve_derivation() -> void:
	# 判别位派生（结构判定：qi_cost 最高的技能落槽 0 → burst，落最后槽 → sustain，不硬编码技能 id）：
	# 真 seed loadout 经 sim_runner._derive_resource_curve。
	var Runner := load("res://labs/combat_lab/sim/sim_runner.gd")
	var libs := BattleAssembler.load_libs()
	var loadouts: Dictionary = libs["loadouts"]
	assert_eq(String(Runner._derive_resource_curve(loadouts["npc.qinghe.chen_yu.curve_burst"], libs)), "burst",
		"hengsao_qianjun（qi15，全组最贵）落槽 0 → burst")
	assert_eq(String(Runner._derive_resource_curve(loadouts["npc.qinghe.chen_yu.curve_sustain"], libs)), "sustain",
		"hengsao_qianjun 落最后槽 → sustain")
	assert_eq(String(Runner._derive_resource_curve(loadouts["npc.qinghe.chen_yu.lifesteal"], libs)), "",
		"单槽 loadout（<2 槽）→ 非资源曲线载体")


func test_debuff_timing_derivation() -> void:
	# 判别位派生（结构判定：首个带 apply_status 效果的技能落槽 0 → early，落其余槽 → late）：
	# 真 seed loadout 经 sim_runner._derive_debuff_timing。
	var Runner := load("res://labs/combat_lab/sim/sim_runner.gd")
	var libs := BattleAssembler.load_libs()
	var loadouts: Dictionary = libs["loadouts"]
	assert_eq(String(Runner._derive_debuff_timing(loadouts["npc.qinghe.chen_yu.debuff_early"], libs)), "early",
		"liehuo_quan（AoE apply_status burn）落槽 0 → early")
	assert_eq(String(Runner._derive_debuff_timing(loadouts["npc.qinghe.chen_yu.debuff_late"], libs)), "late",
		"liehuo_quan 落最后槽 → late")
	assert_eq(String(Runner._derive_debuff_timing(loadouts["npc.qinghe.chen_yu.curve_burst"], libs)), "",
		"hengsao_qianjun+pofeng_dao 均无 apply_status 效果 → 非 debuff 时序载体")


func test_debuff_timing_excludes_buff_action_skills() -> void:
	# 互斥性回归（P0-B #8b）：`chen_yu.buff_early` 的 `skill.qigong.xuli_jue` 也带 apply_status 效果
	# （施加 status.xuli），但 action_type=="buff" → _derive_debuff_timing 必须视而不见，否则会与
	# _derive_buff_timing 同时非空、污染 #8's 资源曲线/debuff/buff 三分组排他逻辑。
	var Runner := load("res://labs/combat_lab/sim/sim_runner.gd")
	var libs := BattleAssembler.load_libs()
	var loadouts: Dictionary = libs["loadouts"]
	assert_eq(String(Runner._derive_debuff_timing(loadouts["npc.qinghe.chen_yu.buff_early"], libs)), "",
		"xuli_jue 的 apply_status 效果不应被 _derive_debuff_timing 认领（action_type=='buff'）")
	assert_eq(String(Runner._derive_debuff_timing(loadouts["npc.qinghe.chen_yu.buff_late"], libs)), "",
		"同上，buff_late 亦然")


func test_buff_timing_derivation() -> void:
	# 判别位派生（结构判定：首个 action_type=="buff" 的技能落槽 0 → early，落其余槽 → late，P0-B #8b）：
	# 真 seed loadout 经 sim_runner._derive_buff_timing。
	var Runner := load("res://labs/combat_lab/sim/sim_runner.gd")
	var libs := BattleAssembler.load_libs()
	var loadouts: Dictionary = libs["loadouts"]
	assert_eq(String(Runner._derive_buff_timing(loadouts["npc.qinghe.chen_yu.buff_early"], libs)), "early",
		"xuli_jue（action_type=buff）落槽 0 → early")
	assert_eq(String(Runner._derive_buff_timing(loadouts["npc.qinghe.chen_yu.buff_late"], libs)), "late",
		"xuli_jue 落最后槽 → late")
	assert_eq(String(Runner._derive_buff_timing(loadouts["npc.qinghe.chen_yu.curve_burst"], libs)), "",
		"hengsao_qianjun+pofeng_dao 均非 buff 技能 → 非 buff 时序载体")
	assert_eq(String(Runner._derive_buff_timing(loadouts["npc.qinghe.chen_yu.debuff_early"], libs)), "",
		"liehuo_quan 是 action_type=='attack' 的 debuff 技能，非 buff → 不应被 _derive_buff_timing 认领")


## #8a/8b fixture：资源曲线/debuff 时序/buff 时序判别位 + matchup 坐标。buff_timing 默认空串（多数既有
## 调用点不关心，仅 buff 时序相关测试传入）。
func _mcell_8(scenario: String, pc: int, et: int, resource_curve: String, debuff_timing: String, win_n: int, total: int, buff_timing: String = "") -> Dictionary:
	var acc := SimAnalysis.new_accumulator()
	for i in total:
		SimAnalysis.accumulate(acc, _report("win" if i < win_n else "lose", 4, i + 1, [_hit("p")]))
	# C9c 解耦门：真 #8 fixture 的 validation manifest 显式声明 rearrange_role（curve/timing_debuff/timing_buff），
	# _cross_assert_8/_timing_subcheck 只认声明了对应角色的 fixture。测试按判别位派生角色（debuff/buff 优先于 curve，
	# 匹配「debuff/buff 载体即便 incidental 派生 resource_curve 也按其本职角色入唯一子检查」的语义）。世界遭遇/在格
	# 网格点/Pareto 对抗集（chain_*/pareto_*）无此声明 → 不入 #8——各自的排除测试 erase 本键模拟真实缺省。
	var role := ""
	if debuff_timing != "":
		role = "timing_debuff"
	elif buff_timing != "":
		role = "timing_buff"
	elif resource_curve != "":
		role = "curve"
	var meta := {
		"scenario": scenario, "encounter_id": "encounter.test.%s" % scenario,
		"topology_id": "topology.arena.standoff", "objective": "defeat",
		"arena_has_exit": false, "sweep_allowed": false,
		"player_count": pc, "enemy_total": et, "player_stance": "kill", "player_surrounded": false,
		"player_grade": "normal", "player_resource_curve": resource_curve, "player_debuff_timing": debuff_timing,
		"player_buff_timing": buff_timing,
		# manifest_matrix_role 仍标 off_matrix（真 #8 fixture 均 off-grid），但 #8 参与门 C9c 起只读 rearrange_role。
		"manifest_matrix_role": "off_matrix", "manifest_rearrange_role": role,
		"determinism": {"checked": 2, "identical": 2},
		"base_seed": 1, "runs": total, "engine": "t", "generated_at": "t", "elapsed_ms": 1,
	}
	return {"scenario": scenario, "cell": SimAnalysis.classify_cell(meta), "meta": meta, "agg": SimAnalysis.finalize(acc, meta)}


func test_matrix_assert8_pass_all_subchecks() -> void:
	var cells := [
		_mcell_8("curve_1v3_b", 1, 3, "burst", "", 60, 100),
		_mcell_8("curve_1v3_s", 1, 3, "sustain", "", 0, 100),
		_mcell_8("curve_1v6_b", 1, 6, "burst", "", 50, 100),
		_mcell_8("curve_1v6_s", 1, 6, "sustain", "", 0, 100),
		_mcell_8("debuff_e", 1, 3, "", "early", 55, 100),
		_mcell_8("debuff_l", 1, 3, "", "late", 0, 100),
		_mcell_8("buff_e", 1, 3, "", "", 65, 100, "early"),
		_mcell_8("buff_l", 1, 3, "", "", 12, 100, "late"),
	]
	var a8 := _massert(SimAnalysis.evaluate_matrix(cells), 8)
	assert_eq(String(a8["verdict"]), SimAnalysis.V_PASS)
	var measured: String = String(a8["measured"])
	assert_true(measured.contains("1v3") and measured.contains("1v6") and measured.contains("debuff 时序") and measured.contains("buff 时序"),
		"四子检查均标注")


func test_matrix_assert8_fail_when_one_subcheck_below_threshold() -> void:
	var cells := [
		_mcell_8("curve_1v3_b", 1, 3, "burst", "", 60, 100),
		_mcell_8("curve_1v3_s", 1, 3, "sustain", "", 58, 100),   # 差仅 2pp < 5pp 门槛
	]
	assert_eq(String(_massert(SimAnalysis.evaluate_matrix(cells), 8)["verdict"]), SimAnalysis.V_FAIL)


func test_matrix_assert8_na_without_content() -> void:
	var cells := [_mcell_8("plain", 1, 3, "", "", 50, 100)]
	assert_eq(String(_massert(SimAnalysis.evaluate_matrix(cells), 8)["verdict"]), SimAnalysis.V_NA)


func test_matrix_assert8_excludes_debuff_timing_from_curve_grouping() -> void:
	# 回归测试（本 session 实测踩过的坑）：同时带 resource_curve 与 debuff_timing 判别位的 cell
	# （结构性重叠——如真实的 debuff_timing_{early,late} 恰好也满足"qi_cost 最高技能落两端"）不得混入
	# 资源曲线分组，否则会把不相关的 debuff 时序内容错配成资源曲线的 burst/sustain 对、污染读数。
	var cells := [
		_mcell_8("curve_1v3_b", 1, 3, "burst", "", 60, 100),
		_mcell_8("curve_1v3_s", 1, 3, "sustain", "", 0, 100),
		_mcell_8("decoy_debuff_e", 1, 3, "burst", "early", 90, 100),
		_mcell_8("decoy_debuff_l", 1, 3, "sustain", "late", 0, 100),
	]
	var measured: String = String(_massert(SimAnalysis.evaluate_matrix(cells), 8)["measured"])
	assert_true(measured.contains("burst(curve_1v3_b)"), "资源曲线 1v3 burst 槽应配对真正的 curve_1v3_b，不被 decoy 顶替")
	assert_true(measured.contains("sustain(curve_1v3_s)"), "资源曲线 1v3 sustain 槽应配对真正的 curve_1v3_s")
	assert_true(measured.contains("早槽(decoy_debuff_e)"), "debuff 时序子检查应正确配对 decoy 组（其本职是 debuff 时序内容）")


func test_matrix_assert8_excludes_buff_timing_from_curve_grouping() -> void:
	# 同上一条的 P0-B #8b 镜像版：带 player_buff_timing 的 cell（如真实的 buff_timing_{early,late}，
	# xuli_jue 的 qi_cost 恰好也是槽内最高）同样不得混入资源曲线分组。
	var cells := [
		_mcell_8("curve_1v3_b", 1, 3, "burst", "", 60, 100),
		_mcell_8("curve_1v3_s", 1, 3, "sustain", "", 0, 100),
		_mcell_8("decoy_buff_e", 1, 3, "burst", "", 90, 100, "early"),
		_mcell_8("decoy_buff_l", 1, 3, "sustain", "", 0, 100, "late"),
	]
	var measured: String = String(_massert(SimAnalysis.evaluate_matrix(cells), 8)["measured"])
	assert_true(measured.contains("burst(curve_1v3_b)"), "资源曲线 1v3 burst 槽应配对真正的 curve_1v3_b，不被 decoy 顶替")
	assert_true(measured.contains("sustain(curve_1v3_s)"), "资源曲线 1v3 sustain 槽应配对真正的 curve_1v3_s")
	assert_true(measured.contains("早槽(decoy_buff_e)"), "buff 时序子检查应正确配对 decoy 组（其本职是 buff 时序内容）")


func test_matrix_assert8_excludes_world_encounter_without_case() -> void:
	# 修矩阵回归（本 session 根因）：skeleton WT7b 放进 combat_lab/data/encounters/ 的世界遭遇（如
	# bamboo_ambush，无 validation case → meta 无 manifest_matrix_role）用通用 loadout 恰好派生
	# debuff_timing="late"，扫描/字典序在真 fixture 前时抢占 debuff 时序子检查的 late 槽（52.66% 顶替真
	# late fixture ~0% → 差 -46.66pp 误判未达）。#8 参与门须排除它，让 late 槽配对登记在册的 off-grid 变体。
	# 无 case 的世界遭遇：高达成率 + debuff="late"。**必须排在真 debuff_timing_late 之前**——_timing_subcheck
	# 按数组序 first-match 填 late 槽（非字典序比较，fix8-review 实证），诱饵放在真 fixture 后则真 fixture 先占
	# 槽、把 #8 参与门（C9c 起 = rearrange_role 门）删了也测不出（空转钉）。放前面：删门 → 诱饵抢 late 槽 → 下方断言红（变异可
	# 捕获，真锁 fix）。真实 --matrix 里 bamboo_ambush 正因 DirAccess 字母序（b<d）扫描在 debuff_* 前而落此位。
	var world := _mcell_8("aaa_world_ambush", 1, 2, "", "late", 90, 100)
	world["meta"].erase("manifest_matrix_role")     # 世界遭遇无 validation case → 无此键
	world["meta"].erase("manifest_rearrange_role")  # C9c：世界遭遇无 case → 无 rearrange_role → #8 参与门排除
	world["cell"] = SimAnalysis.classify_cell(world["meta"])
	var cells := [
		world,   # 诱饵在前：删门则它抢 late 槽（复现 bug）；有门则被排除，late 槽归真 fixture
		_mcell_8("debuff_timing_early", 1, 3, "", "early", 6, 100),
		_mcell_8("debuff_timing_late", 1, 3, "", "late", 0, 100),
	]
	var a8 := _massert(SimAnalysis.evaluate_matrix(cells), 8)
	var measured: String = String(a8["measured"])
	assert_true(measured.contains("晚槽(debuff_timing_late)"),
		"debuff 时序 late 槽须配对真 fixture debuff_timing_late，不被无 case 的世界遭遇抢占")
	assert_false(measured.contains("aaa_world_ambush"),
		"世界遭遇（无 rearrange_role 声明）不得进 #8 子检查")
	assert_eq(String(a8["verdict"]), SimAnalysis.V_PASS,
		"排除世界遭遇后 debuff 早(6%)−晚(0%)=+6pp ≥ 5pp → 通过")


func test_matrix_assert8_excludes_ongrid_cell_from_timing() -> void:
	# 硬化配对：在格网格点（manifest_matrix_role="cell"，如 duel_standoff/encircle_1v3）的战斗 loadout 常
	# incidental 派生 debuff_timing="late"，本职是 #1/#4/#6 网格基线、非重排实验。#8 参与门须排除它们，
	# 使 late 槽只在真 off-grid fixture 上配对（不再靠扫描序 + 字典序 first-match 抢占）。
	# 在格网格点诱饵：debuff="late" + 高达成。**必须排在真 debuff_timing_late 之前**（同上，first-match 按数组序，
	# 放后面则空转、删门也绿）。放前面：删门 → 网格点抢 late 槽 → 下方断言红（变异可捕获）。
	var grid := _mcell_8("aaa_grid_baseline", 1, 3, "", "late", 80, 100)
	grid["meta"]["manifest_matrix_role"] = "cell"    # 网格基线，非 off-grid 重排实验
	grid["meta"].erase("manifest_rearrange_role")    # C9c：在格网格点不声明 rearrange_role → #8 参与门排除
	grid["cell"] = SimAnalysis.classify_cell(grid["meta"])
	var cells := [
		grid,   # 诱饵在前：删门则它抢 late 槽（复现 bug）；有门则被排除
		_mcell_8("debuff_timing_early", 1, 3, "", "early", 6, 100),
		_mcell_8("debuff_timing_late", 1, 3, "", "late", 0, 100),
	]
	var measured: String = String(_massert(SimAnalysis.evaluate_matrix(cells), 8)["measured"])
	assert_true(measured.contains("晚槽(debuff_timing_late)"),
		"late 槽须配真 off-grid fixture，不被在格网格点（matrix_role=cell）incidental 派生的 late 抢占")
	assert_false(measured.contains("aaa_grid_baseline"), "在格网格点不得进 #8 子检查")


func test_matrix_assert8_excludes_pareto_offmatrix_from_timing() -> void:
	# C9c 接入张力的核心回归钉（变异可捕获，锁解耦门）：控制链 build（chain_*）为参与 Pareto 必须登记
	# validation manifest 且 matrix_role="off_matrix"（否则 grade=master 撞进 4 轴矩阵格污染 #4/#6）。其 debuff
	# 上手招 dianxue_pozhao 落非 0 槽 → 派生 debuff_timing="late"，文件名 "chain" < "debuff" 字典序在前 → 旧
	# _is_rearrange_variant（matrix_role==off_matrix）泛门下会抢占 debuff 时序子检查的 late 槽、顶掉真 fixture
	# debuff_timing_late → 误判 #8。C9c 解耦门（rearrange_role）把「Pareto 参与」与「#8 时序参与」拆开：chain_*
	# 有 off_matrix + pair_id + archetype（进 Pareto）但**无 rearrange_role**（不进 #8）。
	# 诱饵构造：matrix_role="off_matrix"（chain 确有此键，区别于世界遭遇/在格网格点两测）、debuff="late"、**无**
	# rearrange_role、排在真 debuff_timing_late 之前（first-match 按数组序）。**变异验证**：把 #8 参与门从
	# `_rearrange_role(meta)!=role` 退回旧 `manifest_matrix_role=="off_matrix"`（即删解耦门）→ 诱饵（off_matrix、
	# 首位、late）抢 late 槽 → 下方两断言红。
	var chain := _mcell_8("aaa_chain_serious", 1, 1, "", "late", 62, 100)
	chain["meta"]["manifest_matrix_role"] = "off_matrix"   # 控制链登记 Pareto 时确为 off_matrix（≠ 世界遭遇/网格点）
	chain["meta"].erase("manifest_rearrange_role")         # 但不声明 rearrange_role → 解耦：进 Pareto、不进 #8
	chain["cell"] = SimAnalysis.classify_cell(chain["meta"])
	var cells := [
		chain,   # 诱饵在前：删解耦门则它（off_matrix）抢 late 槽（复现抢槽 bug）；有门则被排除
		_mcell_8("debuff_timing_early", 1, 3, "", "early", 6, 100),
		_mcell_8("debuff_timing_late", 1, 3, "", "late", 0, 100),
	]
	var a8 := _massert(SimAnalysis.evaluate_matrix(cells), 8)
	var measured: String = String(a8["measured"])
	assert_true(measured.contains("晚槽(debuff_timing_late)"),
		"debuff late 槽须配真 fixture，不被 off_matrix 的控制链 Pareto 载体（无 rearrange_role）抢占")
	assert_false(measured.contains("aaa_chain_serious"),
		"off_matrix 但无 rearrange_role 的 Pareto 载体（控制链）不得进 #8 子检查")
	assert_eq(String(a8["verdict"]), SimAnalysis.V_PASS,
		"解耦后 debuff 早(6%)−晚(0%)=+6pp ≥ 5pp → 通过（控制链未污染 #8）")


func test_matrix_assert8_pareto_cell_stays_out_of_timing() -> void:
	# 补充回归（同因根治）：既有 Pareto 对抗集（pareto_*，off_matrix + archetype 但无 rearrange_role）即便其
	# 控制/元素 build incidental 派生 debuff_timing，也不得进 #8 时序子检查——旧泛门下它们靠「pareto」字典序在
	# 「debuff」之后而侥幸不抢槽（脆弱），C9c 起由 rearrange_role 门确定性排除。
	var pareto_decoy := _mcell_8("aaa_pareto_control", 1, 1, "", "late", 88, 100)
	pareto_decoy["meta"]["manifest_matrix_role"] = "off_matrix"
	pareto_decoy["meta"]["manifest_pair_id"] = "pair.dp2.pareto_boss"
	pareto_decoy["meta"]["manifest_archetype"] = "control"
	pareto_decoy["meta"].erase("manifest_rearrange_role")   # Pareto 载体不声明 #8 角色
	pareto_decoy["cell"] = SimAnalysis.classify_cell(pareto_decoy["meta"])
	var cells := [
		pareto_decoy,
		_mcell_8("debuff_timing_early", 1, 3, "", "early", 6, 100),
		_mcell_8("debuff_timing_late", 1, 3, "", "late", 0, 100),
	]
	var measured: String = String(_massert(SimAnalysis.evaluate_matrix(cells), 8)["measured"])
	assert_true(measured.contains("晚槽(debuff_timing_late)"), "late 槽配真 fixture，不被 Pareto 对抗集诱饵抢占")
	assert_false(measured.contains("aaa_pareto_control"), "Pareto 对抗集（无 rearrange_role）不得进 #8 子检查")


func test_pareto_control_chain_enters_diversity_and_counter_cell() -> void:
	# C9c 主交付回归钉：控制链 build（archetype=control_chain）跨 2 匹配格（chain_duel 62% / chain_swarm 0%）
	# 进 build 多样性断言 + 反制格门，证明「有反制、非全局最优」的合格 build——与既有 Pareto 三角对抗集共存、
	# 不倒退其结论。控制链两格用独立单例 pair_id（各自 1 个 control_chain case，同真实 manifest）。
	var cells := _pareto_triangle_cells()
	cells.append(_mcell_pareto("chain_duel_serious", "pair.dp2.chain_duel", "control_chain", 5000, 62, 100))
	cells.append(_mcell_pareto("chain_swarm_serious", "pair.dp2.chain_swarm", "control_chain", 3000, 0, 100))
	var pareto: Dictionary = SimAnalysis.evaluate_matrix(cells)["pareto"]
	# build 多样性：control_chain 弱格(swarm 0%) 比强格(duel 62%) 低 62pp ≥ 20pp → 有读数且本 archetype PASS。
	var bd: Dictionary = pareto["build_diversity"]
	assert_true(String(bd["measured"]).contains("control_chain"), "控制链进 build 多样性断言（有读数）")
	assert_true(String(bd["measured"]).contains("+62.00pp"), "控制链弱格比强格低 62pp（≥20pp 门槛）")
	assert_eq(String(bd["verdict"]), SimAnalysis.V_PASS, "三角 build + 控制链全部弱格差 ≥20pp → build 多样性 PASS")
	# 反制格门：control_chain 的反制格 = swarm（0% < 预登记阈值 30%）；与三角对抗集共存仍 PASS。
	var ccg: Dictionary = pareto["counter_cell_gate"]
	assert_eq(String(ccg["verdict"]), SimAnalysis.V_PASS, "含控制链后反制格门仍 PASS（控制链有反制格）")
	assert_true(String(ccg["measured"]).contains("control_chain"), "控制链的反制格被标注（swarm 失效格）")
	# 支配检查：control_chain 与三角 build 无共同 pair_id → vacuous no-op，不新增支配关系、dominance 不倒退。
	assert_eq(String(pareto["dominance"]["verdict"]), SimAnalysis.V_PASS,
		"控制链不与他者共享匹配格 → 既不支配也不被支配，dominance 结论不倒退")


# ---------- S5：Pareto 支配检查 + 反制格门 + build 多样性（DP2 §15.4，evaluate_matrix["pareto"]）----------

## Pareto fixture：一个「匹配格」里某 archetype 的一份读数。meta 带 manifest_archetype/manifest_pair_id/
## manifest_threshold_bp（S5 起 sim_runner._build_meta 从 validation manifest 提取的三键）。
func _mcell_pareto(scenario: String, pair_id: String, archetype: String, threshold_bp: int, win_n: int, total: int, role: String = "build") -> Dictionary:
	var acc := SimAnalysis.new_accumulator()
	for i in total:
		SimAnalysis.accumulate(acc, _report("win" if i < win_n else "lose", 6, i + 1, [_hit("p")]))
	var meta := {
		"scenario": scenario, "encounter_id": "encounter.test.%s" % scenario,
		"topology_id": "topology.arena.standoff", "objective": "defeat",
		"arena_has_exit": false, "sweep_allowed": false,
		"player_count": 1, "enemy_total": 1, "player_stance": "kill", "player_surrounded": false,
		"player_grade": "master", "manifest_pair_id": pair_id, "manifest_archetype": archetype,
		"manifest_threshold_bp": threshold_bp,
		"determinism": {"checked": 2, "identical": 2},
		"base_seed": 1, "runs": total, "engine": "t", "generated_at": "t", "elapsed_ms": 1,
	}
	# 默认 role="build"（= 生产里真 build 的实际值，load_archetype_roles 对 role=build 的 archetype 返回它）——
	# 使被判定的真 build cell 在测试里也携带生产值 "build"，让豁免谓词 _is_reference_archetype 被喂到 "build"。
	# 若默认留空 ""，则「把豁免误扩到 role in {reference,build}」这类 scoping 变异（正是本 fix 要防的「真 build
	# 被误豁免」）会在测试里空转（"" 既非 reference 也非 build 仍被判定），却在生产静默失效——naive-exempt 评审
	# 坐实的空转缺口。显式传 "" = 模拟 registry 无 role 的 archetype（缺省=空=非豁免路径）。
	if role != "":
		meta["manifest_archetype_role"] = role
	return {"scenario": scenario, "cell": SimAnalysis.classify_cell(meta), "meta": meta, "agg": SimAnalysis.finalize(acc, meta)}


func test_pareto_na_without_manifest_data() -> void:
	# 无 manifest_archetype/manifest_pair_id 的既有批次（S5 前全部 case）→ 三项皆 NA，零回归。
	var cells := [_mcell_config("cfg_serious", false, 55, 100)]
	var pareto: Dictionary = SimAnalysis.evaluate_matrix(cells)["pareto"]
	assert_eq(String((pareto["build_diversity"] as Dictionary)["verdict"]), SimAnalysis.V_NA)
	assert_eq(String((pareto["dominance"] as Dictionary)["verdict"]), SimAnalysis.V_NA)
	assert_eq(String((pareto["counter_cell_gate"] as Dictionary)["verdict"]), SimAnalysis.V_NA)


func test_pareto_build_diversity_pass() -> void:
	# elemental：boss 格 95% vs swarm 格 25% = 差 70pp ≥ 20pp → 通过。
	var cells := [
		_mcell_pareto("p_boss_elem", "pair.boss", "elemental", 7000, 95, 100),
		_mcell_pareto("p_swarm_elem", "pair.swarm", "elemental", 4000, 25, 100),
	]
	var bd: Dictionary = SimAnalysis.evaluate_matrix(cells)["pareto"]["build_diversity"]
	assert_eq(String(bd["verdict"]), SimAnalysis.V_PASS)
	assert_true(String(bd["measured"]).contains("+70.00pp"), "差值以百分点报出")


func test_pareto_build_diversity_fail_below_20pp() -> void:
	# 同 archetype 两格差仅 10pp（<20pp）→ 未达。
	var cells := [
		_mcell_pareto("p_a", "pair.a", "control", 6000, 60, 100),
		_mcell_pareto("p_b", "pair.b", "control", 6000, 50, 100),
	]
	assert_eq(String(SimAnalysis.evaluate_matrix(cells)["pareto"]["build_diversity"]["verdict"]), SimAnalysis.V_FAIL)


func test_pareto_build_diversity_na_single_cell_per_archetype() -> void:
	# 每个 archetype 都只出现在 1 个匹配格（无自身跨格对照）→ 不适用。
	var cells := [
		_mcell_pareto("p_a", "pair.a", "control", 6000, 60, 100),
		_mcell_pareto("p_b", "pair.a", "elemental", 7000, 90, 100),
	]
	assert_eq(String(SimAnalysis.evaluate_matrix(cells)["pareto"]["build_diversity"]["verdict"]), SimAnalysis.V_NA)


## 变异可捕获回归钉 ①（fix：build 多样性 scoping）：基线/对照锚点 archetype（role=reference，模拟 naive）跨 2 格
## 跨度仅 13pp（<20pp），若判它 = FAIL 拖累 overall；豁免后不计入，只判真 build（elemental 70pp 通过）→ 整体通过。
## **删豁免门（`_is_reference_archetype`/role=reference 跳过）→ ref_anchor 重新以 13pp 判未达 → verdict 翻 FAIL**（钉红）。
func test_pareto_build_diversity_exempts_reference_archetype() -> void:
	var cells := [
		# reference 锚点：跨 config/beishui 两 pair 仅 13pp（同 naive 的 15.33%/28% 形状），本应豁免不判。
		_mcell_pareto("ref_config", "pair.config", "naive_like", 2500, 15, 100, "reference"),
		_mcell_pareto("ref_beishui", "pair.beishui", "naive_like", 2500, 28, 100, "reference"),
		# 真 build：跨 2 格 70pp ≥ 20pp（唯一被判定者）。
		_mcell_pareto("real_boss", "pair.boss", "elemental", 7000, 95, 100),
		_mcell_pareto("real_swarm", "pair.swarm", "elemental", 4000, 25, 100),
	]
	var bd: Dictionary = SimAnalysis.evaluate_matrix(cells)["pareto"]["build_diversity"]
	assert_eq(String(bd["verdict"]), SimAnalysis.V_PASS, "reference 锚点豁免后，仅真 build elemental(70pp) 参与 → 通过")
	var measured: String = String(bd["measured"])
	assert_true(measured.contains("elemental：强格"), "真 build 仍被判定并读数")
	assert_true(measured.contains("naive_like：基线/对照锚点"), "reference 锚点以透明信息行标注（豁免、不计入）")
	assert_false(measured.contains("naive_like：强格"), "reference 锚点不进强/弱格判定行")


## 变异可捕获回归钉 ②（fix：build 多样性 scoping）：豁免**只对 reference**——真 build（role 缺省=build）跨度<20pp
## 仍判未达（禁弱化阈值）。ref 锚点跨度即便 ≥20pp（豁免故不影响）也不能把真 build 的 FAIL 洗成 PASS。
## **若豁免门误扩到 role=build（或全豁免）→ control 被误豁免 → verdict 翻 PASS**（钉红）。
func test_pareto_build_diversity_real_build_below_20pp_still_fails() -> void:
	var cells := [
		# reference 锚点：跨度大（豁免故不参与，放大以证「即便强弱悬殊也不进判定」）。
		_mcell_pareto("ref_a", "pair.x", "naive_like", 2500, 5, 100, "reference"),
		_mcell_pareto("ref_b", "pair.y", "naive_like", 2500, 95, 100, "reference"),
		# 真 build control（role 缺省=build）：跨 2 格仅 10pp <20pp → 应判未达，不被豁免救回。
		_mcell_pareto("ctrl_a", "pair.x", "control", 6000, 60, 100),
		_mcell_pareto("ctrl_b", "pair.y", "control", 6000, 50, 100),
	]
	var bd: Dictionary = SimAnalysis.evaluate_matrix(cells)["pareto"]["build_diversity"]
	assert_eq(String(bd["verdict"]), SimAnalysis.V_FAIL, "真 build control(10pp<20pp) 仍判未达——豁免不弱化阈值、不救真 build")
	assert_true(String(bd["measured"]).contains("control：强格"), "真 build 被判定")


## 边界：唯一拥有 ≥2 格的 archetype 是 reference（被豁免）→ 无 build-under-study 可判 → NA（非 PASS/FAIL），
## 且 measured 仍带豁免透明行。
func test_pareto_build_diversity_na_when_only_reference_multi_cell() -> void:
	var cells := [
		_mcell_pareto("ref_a", "pair.x", "naive_like", 2500, 15, 100, "reference"),
		_mcell_pareto("ref_b", "pair.y", "naive_like", 2500, 28, 100, "reference"),
		_mcell_pareto("solo", "pair.x", "elemental", 7000, 90, 100),   # 单格 → 本就不判
	]
	var bd: Dictionary = SimAnalysis.evaluate_matrix(cells)["pareto"]["build_diversity"]
	assert_eq(String(bd["verdict"]), SimAnalysis.V_NA, "唯一 ≥2 格者是 reference（豁免）→ 无判定素材 → NA")
	assert_true(String(bd["measured"]).contains("naive_like：基线/对照锚点"), "NA 也带豁免透明行")


## 集成钉 ③：registry 数据 + loader 权威——load_archetype_roles() 把 naive 标 reference、其余标 build。
## 删 naive 的 role=reference（或改成 build）→ 本测红 + --matrix build 多样性重新被 naive 拖累。
func test_load_archetype_roles_marks_only_naive_reference() -> void:
	var roles: Dictionary = SimAnalysis.load_archetype_roles()
	assert_eq(String(roles.get("naive", "")), "reference", "naive = A/B 对照参照锚点（豁免 build 多样性）")
	assert_eq(String(roles.get("baseline", "")), "build", "archetype id=baseline 是 build-under-study（跨 1v1–1v6 天然有强弱、参与判定）")
	assert_eq(String(roles.get("control", "")), "build", "真 build 默认 role=build")
	assert_eq(String(roles.get("control_chain", "")), "build", "C9c 控制链 = 真 build，不豁免")


## 3-build × 2-cell 矩阵（同 S5 真实设计形状）：elemental 强 boss 弱 swarm，control/legend 反之。
func _pareto_triangle_cells() -> Array:
	return [
		_mcell_pareto("p_boss_control", "pair.boss", "control", 4000, 5, 100),
		_mcell_pareto("p_boss_legend", "pair.boss", "momentum", 4000, 5, 100),
		_mcell_pareto("p_boss_elemental", "pair.boss", "elemental", 7000, 95, 100),
		_mcell_pareto("p_swarm_control", "pair.swarm", "control", 6000, 75, 100),
		_mcell_pareto("p_swarm_legend", "pair.swarm", "momentum", 6000, 80, 100),
		_mcell_pareto("p_swarm_elemental", "pair.swarm", "elemental", 4000, 25, 100),
	]


func test_pareto_dominance_pass_no_global_dominator() -> void:
	# 三个 build 各有明显弱格（elemental 弱 swarm、control/legend 弱 boss）→ 无人支配全部他者 → 通过。
	var dom: Dictionary = SimAnalysis.evaluate_matrix(_pareto_triangle_cells())["pareto"]["dominance"]
	assert_eq(String(dom["verdict"]), SimAnalysis.V_PASS)


func test_pareto_dominance_fail_global_dominator() -> void:
	# god_build 在两格都碾压另外两个 build（≥20pp）且无自身弱格 → 支配全部他者 → 未达（7b 型失败）。
	var cells := [
		_mcell_pareto("p_boss_god", "pair.boss", "god_build", 9000, 95, 100),
		_mcell_pareto("p_boss_control", "pair.boss", "control", 4000, 5, 100),
		_mcell_pareto("p_swarm_god", "pair.swarm", "god_build", 9000, 95, 100),
		_mcell_pareto("p_swarm_control", "pair.swarm", "control", 6000, 60, 100),
	]
	var dom: Dictionary = SimAnalysis.evaluate_matrix(cells)["pareto"]["dominance"]
	assert_eq(String(dom["verdict"]), SimAnalysis.V_FAIL)
	assert_true(String(dom["measured"]).contains("god_build"), "点名支配者")


func test_pareto_dominance_na_single_archetype() -> void:
	# 只有 1 个 archetype（无可比较对象）→ 不适用。
	var cells := [_mcell_pareto("p_a", "pair.a", "control", 6000, 60, 100)]
	assert_eq(String(SimAnalysis.evaluate_matrix(cells)["pareto"]["dominance"]["verdict"]), SimAnalysis.V_NA)


func test_pareto_counter_cell_gate_pass_via_threshold() -> void:
	# elemental 在 swarm 格自身 25% < 预登记阈值 4000(40%) → 满足「低于自身阈值」分支；
	# control/legend 在 boss 格自身 5% < 阈值 4000？不，阈值即 40%——5%<40% 同样满足阈值分支。
	var verdict: String = SimAnalysis.evaluate_matrix(_pareto_triangle_cells())["pareto"]["counter_cell_gate"]["verdict"]
	assert_eq(verdict, SimAnalysis.V_PASS)


func test_pareto_counter_cell_gate_fail_when_no_weak_cell() -> void:
	# 两个 build 在两格表现完全相当（互不拉开 ≥20pp，也都不低于各自阈值）→ 谁都指不出反制格 → 未达。
	var cells := [
		_mcell_pareto("p_a1", "pair.a", "alpha", 6000, 70, 100),
		_mcell_pareto("p_a2", "pair.b", "alpha", 6000, 72, 100),
		_mcell_pareto("p_b1", "pair.a", "beta", 6000, 68, 100),
		_mcell_pareto("p_b2", "pair.b", "beta", 6000, 71, 100),
	]
	var ccg: Dictionary = SimAnalysis.evaluate_matrix(cells)["pareto"]["counter_cell_gate"]
	assert_eq(String(ccg["verdict"]), SimAnalysis.V_FAIL)


func test_pareto_counter_cell_gate_na_without_manifest_data() -> void:
	var cells := [_mcell_config("cfg_naive", true, 15, 100)]
	assert_eq(String(SimAnalysis.evaluate_matrix(cells)["pareto"]["counter_cell_gate"]["verdict"]), SimAnalysis.V_NA)


func test_pareto_counter_cell_gate_skips_single_cell_archetype() -> void:
	# 只登记过 1 个匹配格的 archetype（如既有 #7 的 naive/glass_cannon，从未被给过第二格证明弱点的机会）
	# 不应被判「未找到反制格」而拖累 FAIL——它该被跳过（NA 素材），只评估跨 ≥2 格登记过的三个 build。
	# single_cell 在其唯一格碾压 lone_partner，但自身从无第二格 → 不应触发 FAIL；triangle 三 build 各有反制格 → 整体应通过。
	var cells := _pareto_triangle_cells()
	cells.append(_mcell_pareto("p_single", "pair.lonely", "single_cell", 9000, 90, 100))
	cells.append(_mcell_pareto("p_lone_partner", "pair.lonely", "lone_partner", 6000, 10, 100))
	var ccg: Dictionary = SimAnalysis.evaluate_matrix(cells)["pareto"]["counter_cell_gate"]
	assert_eq(String(ccg["verdict"]), SimAnalysis.V_PASS, "single_cell/lone_partner 只 1 格，不参与判定；triangle 三 build 各有反制格")
	assert_false(String(ccg["measured"]).contains("single_cell"), "单格 archetype 不出现在评估里（跳过，非 FAIL）")


# ---------- 断言 #2（非 net 温和 breakout 基线 escape 30–60%）----------

func test_single_assert2_pass_nonnet_breakout() -> void:
	# 非 net breakout（net_gated=false）escape 45% ∈ [30,60] → 单格 #2 通过。
	var cell := _mcell_escape("brk_base", "encircle", false, 45, 100, false)
	var a2 := _assertion(cell["agg"] as Dictionary, 2)
	assert_eq(String(a2["verdict"]), SimAnalysis.V_PASS)
	assert_true(String(a2["measured"]).contains("45.00%"))


func test_single_assert2_fail_out_of_band() -> void:
	# 非 net breakout escape 20% < 30% → 单格 #2 未达（带外）。
	var cell := _mcell_escape("brk_low", "encircle", false, 20, 100, false)
	assert_eq(String(_assertion(cell["agg"] as Dictionary, 2)["verdict"]), SimAnalysis.V_FAIL)


func test_single_assert2_na_when_net_gated() -> void:
	# net-gated breakout（有捕网敌）即使 escape 落带内也 NA——它是 #5 压力载体，#2 判在非 net 基线。
	var cell := _mcell_escape("brk_net", "encircle", false, 45, 100, true)
	var a2 := _assertion(cell["agg"] as Dictionary, 2)
	assert_eq(String(a2["verdict"]), SimAnalysis.V_NA)
	assert_true(String(a2["note"]).contains("net-gated"))


func test_single_assert2_na_when_master() -> void:
	# grade gate（对抗审查 F2）：master 备战 breakout 即使非 net 且 escape 落带内也 NA——它判在 #3（win+escape≥70%），
	# 不进 #2 的 escape 带（否则 master 格被 [30,60] 误判 FAIL 污染 rollup）。
	var cell := _mcell_escape("brk_master", "encircle", false, 45, 100, false, "master")
	var a2 := _assertion(cell["agg"] as Dictionary, 2)
	assert_eq(String(a2["verdict"]), SimAnalysis.V_NA)
	assert_true(String(a2["note"]).contains("master"), "NA 理由指向 #3")


# ---------- 断言 #3（master 备战 breakout win+escape ≥ 70%）----------

func test_single_assert3_pass_master_breakout() -> void:
	# master breakout：win 50% + escape 30% = 80% ≥ 70% → 单格 #3 通过。
	var cell := _mcell_master_breakout("brk_master", 50, 30, 100)
	var a3 := _assertion(cell["agg"] as Dictionary, 3)
	assert_eq(String(a3["verdict"]), SimAnalysis.V_PASS)
	assert_true(String(a3["measured"]).contains("80.00%"), "合并 win+escape 出现在实测串")


func test_single_assert3_at_threshold_passes() -> void:
	# win 40% + escape 30% = 70% 恰达标 → 通过（边界含在内）。
	var cell := _mcell_master_breakout("brk_master", 40, 30, 100)
	assert_eq(String(_assertion(cell["agg"] as Dictionary, 3)["verdict"]), SimAnalysis.V_PASS)


func test_single_assert3_fail_below_70() -> void:
	# win 30% + escape 20% = 50% < 70% → 未达。
	var cell := _mcell_master_breakout("brk_master", 30, 20, 100)
	assert_eq(String(_assertion(cell["agg"] as Dictionary, 3)["verdict"]), SimAnalysis.V_FAIL)


func test_single_assert3_na_when_normal() -> void:
	# normal grade breakout → #3 NA（它判在 #2/#5，非备战精英）。
	var cell := _mcell_escape("brk_base", "encircle", false, 45, 100, false)   # grade 默认 normal
	assert_eq(String(_assertion(cell["agg"] as Dictionary, 3)["verdict"]), SimAnalysis.V_NA)


func test_matrix_rollup_assert3_from_master_cell() -> void:
	# 矩阵 #3 rollup：一个 master breakout 格（win+escape 75%）→ 总览上浮为通过。
	var cells := [
		_mcell("skirmish", 1, 3, "standoff", "kill", false, 13, 5),
		_mcell_master_breakout("brk_master", 45, 30, 100),
	]
	var a3 := _massert(SimAnalysis.evaluate_matrix(cells), 3)
	assert_eq(String(a3["verdict"]), SimAnalysis.V_PASS)
	assert_true(String(a3["cell"]).contains("brk_master"), "适用格标注来源 scenario")


func test_matrix_assert2_pass_on_nonnet_baseline() -> void:
	# 矩阵 #2 rollup：net #5 默认（10%，现 net-gated → NA 不计）+ 非 net 温和基线（45%，PASS）→ #2 rollup 通过。
	var cells := [
		_mcell_escape("brk_default", "encircle", false, 10, 100, true),    # #5 低端，net-gated → #2 NA
		_mcell_escape("brk_baseline", "encircle", false, 45, 100, false),  # #2 温和基线 → PASS
	]
	assert_eq(String(_massert(SimAnalysis.evaluate_matrix(cells), 2)["verdict"]), SimAnalysis.V_PASS)


func test_matrix_assert2_rollup_fail_propagates() -> void:
	# 矩阵 #2 rollup FAIL 传播（对抗审查测试缺口）：一个非 net·normal 温和基线格 escape 20%（带外 → 单格 FAIL）
	# → rollup 结论传播为未达（不被同批其它格掩盖）。
	var cells := [
		_mcell("skirmish", 1, 3, "standoff", "kill", false, 13, 5),        # 非 breakout，#2 NA 不计
		_mcell_escape("brk_baseline", "encircle", false, 20, 100, false),  # 非 net 基线 escape 20% 带外 → FAIL
	]
	assert_eq(String(_massert(SimAnalysis.evaluate_matrix(cells), 2)["verdict"]), SimAnalysis.V_FAIL, "单格 #2 FAIL 传播到 rollup")


func test_matrix_assert5_ignores_nonnet_baseline() -> void:
	# 鲁棒性：非 net 温和基线（focuses=false，escape 55% 高）与 #5 焦点/默认同格 → #5 配对**只认 net-gated**，
	# 基线不被误当默认变体（否则 40−55=−15pp 翻车）→ 仍配 focus(40%)+default(10%)=30pp 通过。
	var cells := [
		_mcell_escape("brk_baseline", "encircle", false, 55, 100, false),
		_mcell_escape("brk_focus", "encircle", true, 40, 100, true),
		_mcell_escape("brk_default", "encircle", false, 10, 100, true),
	]
	var a5 := _massert(SimAnalysis.evaluate_matrix(cells), 5)
	assert_eq(String(a5["verdict"]), SimAnalysis.V_PASS, "#5 只配 net-gated focus+default，忽略非 net 基线")
	assert_true(String(a5["measured"]).contains("brk_focus") and String(a5["measured"]).contains("brk_default"))
	assert_false(String(a5["measured"]).contains("brk_baseline"), "非 net 基线不进 #5 配对")


# ---------- 单格断言 rollup + 不变量聚合 ----------

func test_matrix_rollup_assert1_from_1v6_cell() -> void:
	# 1v6·kill·defeat 格全败 → 胜率 0% < 10% → 单格 #1 通过 → 矩阵总览上浮为通过；#3 恒不适用（内容未建）。
	var cells := [
		_mcell("duel", 1, 1, "standoff", "kill", false, 4, 10),
		_mcell("enc6", 1, 6, "encircle", "kill", true, 15, 4),
	]
	var matrix := SimAnalysis.evaluate_matrix(cells)
	var a1 := _massert(matrix, 1)
	assert_eq(String(a1["verdict"]), SimAnalysis.V_PASS)
	assert_true(String(a1["cell"]).contains("enc6"), "适用格标注来源 scenario")
	assert_eq(String(_massert(matrix, 3)["verdict"]), SimAnalysis.V_NA)
	assert_eq(String(_massert(matrix, 9)["verdict"]), SimAnalysis.V_MEASURED, "#9 中位数只报数（N 待定标）")


func test_matrix_invariants_aggregate() -> void:
	var c1 := _mcell("duel", 1, 1, "standoff", "kill", false, 4, 10, "lose", [_decision("slot_0", [])])
	var c2 := _mcell("enc6", 1, 6, "encircle", "kill", true, 15, 4)
	# ① 聚合读的是 cell.meta（非 agg），事后改一格的抽检数即可造「跨格有不一致」。
	(c2["meta"] as Dictionary)["determinism"] = {"checked": 3, "identical": 2}
	var matrix := SimAnalysis.evaluate_matrix([c1, c2])
	assert_eq(String(_minvariant(matrix, 1)["verdict"]), SimAnalysis.V_FAIL, "任一格抽检不一致 → ① 未达")
	assert_true(String(_minvariant(matrix, 1)["measured"]).contains("4/5"), "跨格累加 2+2 / 2+3")
	assert_eq(String(_minvariant(matrix, 2)["verdict"]), SimAnalysis.V_PASS, "有 decision 且全标注 → ② 通过")
	assert_eq(String(_minvariant(matrix, 3)["verdict"]), SimAnalysis.V_PASS,
		"③ 跨格：源码门过 + 两格报告指纹齐（单格与矩阵共用同一个构造点 `_invariant3`，不再各写一份 V_PASS）")
	assert_true(String(_minvariant(matrix, 3)["measured"]).contains("2/2 场"), "③ 的分子分母跨格累加")


## 矩阵 ③ 的 FAIL 传播：一格里混进一份没有 BattleSim 指纹的报告 → 跨格聚合判未达（不被别的格掩盖）。
func test_matrix_invariant3_fails_when_one_cell_carries_a_foreign_report() -> void:
	var acc := SimAnalysis.new_accumulator()
	var forged := _report("lose", 4, 1, [])
	forged.erase("final_state")
	SimAnalysis.accumulate(acc, forged)
	var meta := {
		"scenario": "forged", "encounter_id": "encounter.test.forged", "topology_id": "topology.arena.standoff",
		"objective": "defeat", "arena_has_exit": false, "sweep_allowed": false,
		"player_count": 1, "enemy_total": 1, "player_stance": "kill", "player_surrounded": false,
		"determinism": {"checked": 1, "identical": 1},
		"base_seed": 1, "runs": 1, "engine": "t", "generated_at": "t", "elapsed_ms": 1,
	}
	var bad := {"scenario": "forged", "cell": SimAnalysis.classify_cell(meta), "meta": meta, "agg": SimAnalysis.finalize(acc, meta)}
	var matrix := SimAnalysis.evaluate_matrix([_mcell("duel", 1, 1, "standoff", "kill", false, 4, 10), bad])
	assert_eq(String(_minvariant(matrix, 3)["verdict"]), SimAnalysis.V_FAIL, "1/2 场带指纹 → ③ 未达")


# ---------- 矩阵 markdown ----------

func test_matrix_render_markdown_sections() -> void:
	var cells := [
		_mcell("duel", 1, 1, "standoff", "kill", false, 4, 10),
		_mcell("skirmish", 1, 3, "standoff", "kill", false, 13, 5),
	]
	var matrix := SimAnalysis.evaluate_matrix(cells)
	var mmeta := {"mode": "matrix", "base_seed": 1, "runs_per_cell": 1, "engine": "t", "generated_at": "t", "elapsed_ms": 1}
	var md := SimAnalysis.render_matrix_markdown(matrix, cells, mmeta)
	assert_true(md.contains("# 矩阵扫描报告"), "有标题")
	assert_true(md.contains("## 本轮常量"), "有旋钮记录段")
	assert_true(md.contains("DAMAGE_SCALE_BP"), "旋钮记录含本轮所调常量")
	assert_true(md.contains("## 格覆盖"), "有覆盖段")
	assert_true(md.contains("1v3·normal·standoff·kill"), "覆盖表含格坐标")
	assert_true(md.contains("## 机制断言总览"), "有断言总览")
	assert_true(md.contains("## 结构不变量"), "有不变量段")
	assert_true(md.contains("守不住"), "③ 的守不住清单必须渲染进矩阵 md（同单格）")


# ---------- 端到端：两格真 resolve → 矩阵合并 ----------

func test_matrix_end_to_end_two_real_cells() -> void:
	var cells: Array = []
	for pair in [["duel_standoff", 1], ["skirmish_1v3", 3]]:
		var scenario: String = pair[0]
		var enemy_total: int = pair[1]
		var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string("res://labs/combat_lab/data/encounters/%s.json" % scenario))
		assert_not_null(setup, "seed scenario 应加载：%s" % scenario)
		var arena := BattleAssembler.load_arena(setup.topology_id)
		var acc := SimAnalysis.new_accumulator()
		var det_identical := 0
		for i in 4:
			var rep := BattleSim.resolve_with(setup, 9000 + i, [], _libs, arena)
			SimAnalysis.accumulate(acc, rep)
			if i == 0:
				var rep2 := BattleSim.resolve_with(setup, 9000, [], _libs, arena)
				if String(rep2["final_state_hash"]) == String(rep["final_state_hash"]):
					det_identical = 1
		var meta := {
			"scenario": scenario, "encounter_id": setup.id, "topology_id": setup.topology_id,
			"objective": setup.objective, "arena_has_exit": false, "sweep_allowed": setup.sweep_allowed,
			"player_count": 1, "enemy_total": enemy_total, "player_stance": "kill", "player_surrounded": false,
			"determinism": {"checked": 1, "identical": det_identical},
			"base_seed": 9000, "runs": 4, "engine": "t", "generated_at": "t", "elapsed_ms": 1,
		}
		cells.append({"scenario": scenario, "cell": SimAnalysis.classify_cell(meta), "meta": meta, "agg": SimAnalysis.finalize(acc, meta)})
	var matrix := SimAnalysis.evaluate_matrix(cells)
	var a4 := _massert(matrix, 4)
	assert_ne(String(a4["verdict"]), SimAnalysis.V_NA, "同拓扑 1v1+1v3 真格对 → #4 可计算（结论是读数不钉值）")
	assert_true(String(a4["measured"]).contains("每回合"), "#4 实测串以每回合为主口径（口径定案 C8.1）")
	assert_eq(String(_minvariant(matrix, 1)["verdict"]), SimAnalysis.V_PASS, "真 resolve 同 seed 抽检一致")
	assert_eq(String(_minvariant(matrix, 2)["verdict"]), SimAnalysis.V_PASS, "真报告 decision 全标注")
	var iv3 := _minvariant(matrix, 3)
	assert_eq(String(iv3["verdict"]), SimAnalysis.V_PASS, "真 resolve_with 报告 + 当前树源码门 → ③ 通过")
	assert_true(String(iv3["measured"]).contains("8/8 场"), "两格各 4 场真报告全部带指纹")
	var md := SimAnalysis.render_matrix_markdown(matrix, cells, {"mode": "matrix", "base_seed": 9000, "runs_per_cell": 4, "engine": "t", "generated_at": "t", "elapsed_ms": 1})
	assert_gt(md.length(), 400, "矩阵 md 非空")


# ==================== C7c 端到端（单格） ====================

func test_end_to_end_real_reports() -> void:
	var setup := EncounterSetup.from_json_string(FileAccess.get_file_as_string("res://labs/combat_lab/data/encounters/encircle_1v6.json"))
	var arena := BattleAssembler.load_arena(setup.topology_id)
	var acc := SimAnalysis.new_accumulator()
	for i in 8:
		var rep := BattleSim.resolve_with(setup, 5000 + i, [], _libs, arena)
		SimAnalysis.accumulate(acc, rep)
	var meta := _meta_1v6_kill()
	meta["runs"] = 8
	var agg := SimAnalysis.finalize(acc, meta)
	assert_eq(int(agg["n"]), 8)
	assert_gt(int(agg["decisions"]["total"]), 0, "真报告含 decision 事件")
	assert_eq(int(agg["decisions"]["unannotated"]), 0, "BattleSim 产出的 decision 全标注（不变量②）")
	assert_eq(String(_invariant(agg, 2)["verdict"]), SimAnalysis.V_PASS)
	# ③ 的正面一半：**真 BattleSim 报告必须全部认得出**（8/8）。合成 report 那边是伪造出来的指纹，
	# 只有这一条能证明指纹的判据没写歪——写歪了（如键名拼错）这里立刻 0/8 红。
	assert_eq(int(agg["report_provenance"]["stamped"]), 8, "8 场真 resolve_with 报告全部带 BattleSim 指纹")
	assert_eq(String(_invariant(agg, 3)["verdict"]), SimAnalysis.V_PASS)
	# 真报告能渲染出非空 md。
	var md := SimAnalysis.render_markdown(agg, meta)
	assert_gt(md.length(), 200, "md 非空")


# ==================== U1：报告直方图的排序是**一条被声明的规则** ====================
# 与上面 test_battle_sim 那道门**同一套机制**（不是第二套）：分母 = 两格逐位同构、只差**并列键取值**
# 的输入，**必须两格一起跑**。
#
# 旧写法是两趟（`keys.sort()` 先按名，再 `sort_custom` 只按次数降序，比较器**无并列键**），
# 于是「同数按名升序」这句话完全押在「`sort_custom` 稳定」上。**而它的不稳定有一条没人写下来的阈值**
# ——U1 实测（Godot 4.6.2-stable，全同数最坏并列）：**n ≤ 16 两趟法与本规则同解；n = 17 起给出的是
# 名的恰好逆序**（`SortArray` 在 `INTROSORT_THRESHOLD=16` 以下退化成插入排序 = 碰巧稳定）。
#
# **两格必须一起跑，理由和 V1 那道门一字不差**：
#   · 真实规模格（`TALLY_REAL_VOCAB` = 9，= ActionExecutor 的 skip reason 词汇量）**新旧同解、恒绿**
#     ——它单独跑抓不到「把稳定性当事实」这个病，但它钉的是另一件事：**本次改动零行为变化**；
#   · 跨阈值格（`TALLY_OVER_THRESHOLD` = 17）是唯一能抓到病的一格。
# **场景基底（照实声明，不让它变成盲点）**：今天两个调用点的键数都有界 ≤ 16
# （`skip_reasons` = 9 个定值 reason，`missing_reasons` = 3 个定值文案），故 17 键那一格**不是可达局面**，
# 它钉的是**规则的全称**，不是某个场景的读数。

## ActionExecutor 的 skip reason 词汇量（今天 `skip_reasons` 的键数上界）。
const TALLY_REAL_VOCAB: int = 9
## 跨过 `sort_custom` 那条没人写下来的稳定性阈值（16）之后的第一格。
const TALLY_OVER_THRESHOLD: int = 17


## n 个全同数的键，**按名的逆序插入**（真 Dictionary 的键序 = 出现序，不保证已排好）。
func _tied_counts(n: int) -> Dictionary:
	var d: Dictionary = {}
	for i in n:
		d["r%02d" % (n - 1 - i)] = 7
	return d


## `["r00", "r01", ...]`（本规则对全同数输入的正解 = 名升序）。
func _names_ascending(n: int) -> Array:
	var out: Array = []
	for i in n:
		out.append("r%02d" % i)
	return out


func test_report_tally_order_rule_is_declared_and_names_its_intent() -> void:
	# 规则必须有名字，而名字要说出两级键（不是一句「确定性」了事——确定性 ≠ 按声明的键排）。
	assert_eq(String(SimAnalysis.REPORT_TALLY_ORDER_RULE), "count_desc_then_name_asc",
		"报告直方图排序必须是一条**具名**规则，名字说出两级键：次数降序 → 同数名升序")
	assert_eq(SimAnalysis.sorted_by_count({"aaa": 1, "zzz": 9}), ["zzz", "aaa"],
		"主键是次数降序（压过名升序）")
	assert_eq(SimAnalysis.sorted_by_count({"zzz": 5, "aaa": 5}), ["aaa", "zzz"],
		"同数落名升序，且**不依赖插入序**（这里 'zzz' 先插）")


func test_report_tally_order_holds_on_both_sides_of_the_sort_stability_threshold() -> void:
	# 两格逐位同构、只差并列键的**个数**（9 / 17）——分别落在 `sort_custom` 稳定与不稳定的两侧。
	for n in [TALLY_REAL_VOCAB, TALLY_OVER_THRESHOLD]:
		var want := _names_ascending(int(n))
		var got := SimAnalysis.sorted_by_count(_tied_counts(int(n)))
		assert_eq(got, want,
			("全 %d 个键同数（各 7 次）时，REPORT_TALLY_ORDER_RULE(%s) 要求落名升序；实测 %s。" +
			"两种病因各自的读法：" +
			"① **只有 n=%d 那一格红**（n=%d 绿）→ 排序结果由「输入落进 sort_custom 的哪个内部分支」决定，" +
			"不由规则决定：两趟写法（`sort()` 再按次数 `sort_custom`）把「同数按名升序」押在稳定性上，" +
			"而 Godot 的 `sort_custom` 只在 n ≤ 16（INTROSORT_THRESHOLD）碰巧稳定，n = 17 起给的是名的**逆序**" +
			"——这就是「把稳定性当成了事实」；" +
			"② **两格都红且都是逆序** → 末级键被改向（`String(a) < String(b)` 改成了 `>`），" +
			"那是一次显式的报告口径变更（所有聚合报告的直方图行序会一起翻），不该由这一行悄悄发生。")
			% [int(n), String(SimAnalysis.REPORT_TALLY_ORDER_RULE), str(got),
				TALLY_OVER_THRESHOLD, TALLY_REAL_VOCAB])
