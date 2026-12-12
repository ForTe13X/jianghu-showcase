extends GutTest
## C3 ActionExecutor 单测。覆盖决策顺位契约（stance 隐藏行 > 槽 1→4 > stance 兜底 > 普攻/移动）的**活跃部分**
## （C3 kill 基线：槽扫描 + 普攻/移动/空过；stance 阶段惰性）+ 冷却/内力/充能/目标 skip 原因 + rule_fire trace +
## 结构不变量②（每 Action 标注 source/row_id/slot_index）。stance 隐藏/兜底行的 breakout 内容与优先级归 C5。

const SRC := "source"
const REAL_JINGANG_LOADOUT_PATH := "res://labs/combat_lab/data/loadouts/boss_jingang.json"
const REAL_PUDAOKAN_SKILL_PATH := "res://labs/combat_lab/data/skills/pudao_kan.json"


func _std_map() -> TacticalMapSpec:
	# p(player)—e(enemy)—efar(enemy)：e=hop1（melee 可及）、efar=hop2。
	return TacticalMapSpec.from_dict({
		"id": "topology.arena.exec",
		"zones": [
			{"id": "p", "owner": "player", "width": 3, "height": 3},
			{"id": "e", "owner": "enemy", "width": 3, "height": 3},
			{"id": "efar", "owner": "enemy", "width": 3, "height": 3},
		],
		"contact_edges": [{"a": "p", "b": "e"}, {"a": "e", "b": "efar"}],
		"enemy_max_onfield": 6,
	})


func _flee_map() -> TacticalMapSpec:
	# p(player)—e(enemy)—x(exit,neutral)：e=hop1（可 pin / 可挡路）、x=hop2（逃脱终点）。
	# p→x 最短路径经 e → 位于 e 的敌 = 挡路者（blocker_enemy）。
	return TacticalMapSpec.from_dict({
		"id": "topology.arena.flee",
		"zones": [
			{"id": "p", "owner": "player", "width": 3, "height": 3},
			{"id": "e", "owner": "enemy", "width": 3, "height": 3},
			{"id": "x", "owner": "neutral", "width": 1, "height": 1},
		],
		"contact_edges": [{"a": "p", "b": "e"}, {"a": "e", "b": "x"}],
		"exit_zone": "x",
		"enemy_max_onfield": 6,
	})


func _fview(units: Array, actor := "hero") -> BattleView:
	return BattleView.create({"actor_id": actor, "units": units}, _flee_map())


## 挣脱招：remove_status 命中 status_id、target self、可选 CD。
func _mk_cleanse(id: String, status_id: String, cd := 0) -> SkillDef:
	return SkillDef.from_dict({
		"id": id, "school": "internal", "action_type": "control", "range": 0, "cooldown": cd, "qi_cost": 0,
		"target_rules_allowed": ["self"], "target_rule_default": "self",
		"effects": [{"type": "remove_status", "status": status_id}],
	})


func _mk_skill(id: String, reach: int, cd: int, qi: int, rule: String, charges: Variant = null) -> SkillDef:
	var d := {
		"id": id, "school": "external", "action_type": "attack", "range": reach,
		"cooldown": cd, "qi_cost": qi,
		"target_rules_allowed": [rule], "target_rule_default": rule,
	}
	if charges != null:
		d["charges_per_battle"] = charges
	return SkillDef.from_dict(d)


func _lib(skills: Array) -> Dictionary:
	var out: Dictionary = {}
	for s in skills:
		out[(s as SkillDef).id] = s
	return out


func _loadout(slots: Array, stance := "kill") -> LoadoutDef:
	return LoadoutDef.from_dict({"character_id": "npc.test.hero", "stance": stance, "slots": slots})


func _slot(skill_id: String, rule := "") -> Dictionary:
	return {"skill_id": skill_id, "target_rule": rule, "conditions": []}


## C9a：带 1 个 target_has_status 条件门的槽。
func _slot_cond(skill_id: String, rule: String, status_id: String) -> Dictionary:
	return {"skill_id": skill_id, "target_rule": rule,
		"conditions": [{"kind": "target_has_status", "status": status_id}]}


func _view(units: Array, actor := "hero") -> BattleView:
	return BattleView.create({"actor_id": actor, "units": units}, _std_map())


# ---------- 槽扫描：优先级 + 短路 ----------

func test_first_ready_slot_fires_and_short_circuits() -> void:
	var lib := _lib([_mk_skill("skill.a", 1, 0, 0, "nearest_enemy"), _mk_skill("skill.b", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.a"), _slot("skill.b")])
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},
		{"id": "e1", "side": "enemy", "zone": "e"},
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["source"], ActionExecutor.SRC_SLOT)
	assert_eq(d["slot_index"], 0)
	assert_eq(d["skill_id"], "skill.a")
	assert_eq(d["target_ids"], ["e1"])
	assert_eq((d["rule_fire"] as Array).size(), 1, "放行即短路——后续槽不扫")
	assert_eq(d["rule_fire"][0]["outcome"], "fired")


func test_cooldown_skips_to_next_slot() -> void:
	var lib := _lib([_mk_skill("skill.a", 1, 3, 0, "nearest_enemy"), _mk_skill("skill.b", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.a"), _slot("skill.b")])
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100, "cooldowns": {"skill.a": 2}},
		{"id": "e1", "side": "enemy", "zone": "e"},
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["slot_index"], 1)
	assert_eq(d["skill_id"], "skill.b")
	var tr: Array = d["rule_fire"]
	assert_eq(tr.size(), 2)
	assert_eq(tr[0]["reason"], ActionExecutor.R_COOLDOWN)
	assert_eq(tr[0]["outcome"], "skipped")
	assert_eq(tr[1]["outcome"], "fired")


func test_insufficient_qi_skips() -> void:
	var lib := _lib([_mk_skill("skill.big", 1, 0, 100, "nearest_enemy"), _mk_skill("skill.cheap", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.big"), _slot("skill.cheap")])
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p", "qi": 10},
		{"id": "e1", "side": "enemy", "zone": "e"},
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["skill_id"], "skill.cheap")
	assert_eq(d["rule_fire"][0]["reason"], ActionExecutor.R_INSUFFICIENT_QI)


func test_no_legal_target_skips() -> void:
	# 槽 0 优先捕网手，但场上无捕网手 → no_legal_target；槽 1 近敌放行。
	var lib := _lib([_mk_skill("skill.hunt", 3, 0, 0, "priority_controller"), _mk_skill("skill.jab", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.hunt"), _slot("skill.jab")])
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},
		{"id": "e1", "side": "enemy", "zone": "e"},
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["skill_id"], "skill.jab")
	assert_eq(d["rule_fire"][0]["reason"], ActionExecutor.R_NO_LEGAL_TARGET)
	assert_eq(d["rule_fire"][0]["target_rule"], "priority_controller", "skip 记录也带规则名")


func test_unknown_skill_skips() -> void:
	var lib := _lib([_mk_skill("skill.real", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.ghost")])   # 不在库
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},
		{"id": "e1", "side": "enemy", "zone": "e"},
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["rule_fire"][0]["reason"], ActionExecutor.R_UNKNOWN_SKILL)
	assert_eq(d["source"], ActionExecutor.SRC_BASIC_ATTACK, "槽全废 → 兜底普攻")


func test_no_charges_skips() -> void:
	var lib := _lib([_mk_skill("skill.burst", 1, 0, 0, "nearest_enemy", 1)])   # charges_per_battle=1
	var lo := _loadout([_slot("skill.burst")])
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100, "charges_spent": {"skill.burst": 1}},
		{"id": "e1", "side": "enemy", "zone": "e"},
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["rule_fire"][0]["reason"], ActionExecutor.R_NO_CHARGES)


func test_slot_target_rule_overrides_skill_default() -> void:
	var lib := _lib([_mk_skill("skill.a", 3, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.a", "lowest_hp_enemy")])   # 槽内规则覆盖招默认
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100, "cell": [0, 0]},
		{"id": "e_near", "side": "enemy", "zone": "p", "cell": [1, 0], "hp": 100},
		{"id": "e_hurt", "side": "enemy", "zone": "p", "cell": [2, 0], "hp": 5},
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["target_rule"], "lowest_hp_enemy")
	assert_eq(d["target_ids"], ["e_hurt"], "用槽规则（血最低）而非招默认（最近）")


# ---------- 兜底：普攻 / 移动 / 空过 ----------

func test_fallback_basic_attack() -> void:
	var lib := _lib([_mk_skill("skill.a", 1, 3, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.a")])
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p", "cooldowns": {"skill.a": 1}},
		{"id": "e1", "side": "enemy", "zone": "e"},   # hop1 = melee 可及
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["source"], ActionExecutor.SRC_BASIC_ATTACK)
	assert_eq(d["slot_index"], -1)
	assert_eq(d["target_ids"], ["e1"])
	var tr: Array = d["rule_fire"]
	assert_eq(tr[-1]["row_id"], "basic_attack")
	assert_eq(tr[-1]["outcome"], "fired")


func test_fallback_move_when_enemy_out_of_melee() -> void:
	var lib := _lib([_mk_skill("skill.a", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.a")])
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e_far", "side": "enemy", "zone": "efar"},   # hop2：招 range1 够不到 + 非 melee
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["source"], ActionExecutor.SRC_MOVE)
	assert_eq(d["rule_fire"][0]["reason"], ActionExecutor.R_NO_LEGAL_TARGET, "槽因 range 无目标")


func test_fallback_idle_when_no_enemy() -> void:
	var lib := _lib([_mk_skill("skill.a", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.a")])
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "ally", "side": "player", "zone": "p"},
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["source"], ActionExecutor.SRC_IDLE)


# ---------- 结构不变量 ② + trace 形状 ----------

func test_decision_always_labels_source_and_row() -> void:
	var lib := _lib([_mk_skill("skill.a", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.a")])
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},
		{"id": "e1", "side": "enemy", "zone": "e"},
	])
	var d := ActionExecutor.decide(v, lo, lib)
	for key in ["actor_id", "source", "row_id", "slot_index", "skill_id", "target_rule", "target_ids", "rule_fire"]:
		assert_true(d.has(key), "Decision 必含字段 %s（结构不变量②）" % key)
	assert_eq(d["actor_id"], "hero")
	assert_ne(d["source"], "", "source 非空")
	assert_ne(d["row_id"], "", "row_id 非空")


func test_trace_record_shape() -> void:
	var lib := _lib([_mk_skill("skill.a", 1, 5, 0, "nearest_enemy"), _mk_skill("skill.b", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.a"), _slot("skill.b")])
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100, "cooldowns": {"skill.a": 3}},
		{"id": "e1", "side": "enemy", "zone": "e"},
	])
	var d := ActionExecutor.decide(v, lo, lib)
	var rec: Dictionary = d["rule_fire"][0]
	for key in ["row_id", "slot_index", "skill_id", "target_rule", "outcome", "reason", "detail"]:
		assert_true(rec.has(key), "rule_fire 记录必含 %s" % key)
	assert_eq(rec["row_id"], "slot_0")
	assert_eq(rec["slot_index"], 0)
	assert_eq(rec["skill_id"], "skill.a")
	assert_ne(rec["detail"], "", "detail 供战报归因，非空")


# ---------- stance 钩子：kill 基线惰性 / breakout 内容（C5）----------

func test_kill_stance_has_no_stance_rows() -> void:
	# kill = 基线，无隐藏/兜底行修饰（cautious/snatch 归 stance 完整版）。
	var v := _fview([{"id": "hero", "side": "player", "zone": "p"}, {"id": "e1", "side": "enemy", "zone": "e"}])
	var lo := _loadout([_slot("skill.a")], "kill")
	assert_eq(ActionExecutor._stance_hidden_rows("kill", v, lo, {}), [])
	assert_eq(ActionExecutor._stance_fallback_rows("kill", v, lo, {}), [])


func test_stance_hooks_null_guard() -> void:
	# null view/loadout（含 breakout）→ []（不崩，供 sim 兜）。
	assert_eq(ActionExecutor._stance_hidden_rows("breakout", null, null, {}), [])
	assert_eq(ActionExecutor._stance_fallback_rows("breakout", null, null, {}), [])


# ---------- breakout：撤离行（隐藏，置顶） ----------

func test_breakout_flee_fires_over_ready_slot() -> void:
	# 结构断言①：stance 隐藏行先于槽——即使槽 0 可放行，flee 置顶短路，槽不扫。
	var lib := _lib([_mk_skill("skill.a", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.a")], "breakout")
	var v := _fview([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},
		{"id": "e1", "side": "enemy", "zone": "e"},   # hop1：pin=1 <3，不阻脱身；x 可达
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["source"], ActionExecutor.SRC_STANCE_HIDDEN)
	assert_eq(d["row_id"], ActionExecutor.ROW_BREAKOUT_FLEE)
	assert_eq(d["skill_id"], "", "撤离 = move 决策，无招")
	assert_eq(d["target_ids"], [])
	var tr: Array = d["rule_fire"]
	assert_eq(tr.size(), 1, "flee 放行即短路，槽不扫")
	assert_eq(tr[0]["outcome"], "fired")


func test_breakout_flee_skips_when_pinned() -> void:
	# 被 >=3 敌邻接 → 无法脱身 → flee skip（no_escape_route），降级到槽扫描。
	var lib := _lib([_mk_skill("skill.a", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.a")], "breakout")
	var v := _fview([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},
		{"id": "e1", "side": "enemy", "zone": "e"},
		{"id": "e2", "side": "enemy", "zone": "e"},
		{"id": "e3", "side": "enemy", "zone": "e"},   # 3 敌全 hop1 → pin=3
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["source"], ActionExecutor.SRC_SLOT, "被困 → 落到槽")
	assert_eq(d["rule_fire"][0]["row_id"], ActionExecutor.ROW_BREAKOUT_FLEE)
	assert_eq(d["rule_fire"][0]["reason"], ActionExecutor.R_NO_ESCAPE_ROUTE)
	assert_string_contains(d["rule_fire"][0]["detail"], "被 3 人邻接")


func test_breakout_flee_skips_when_no_exit() -> void:
	# 无 exit 拓扑（歼灭 arena）→ flee 恒 skip。
	var lib := _lib([_mk_skill("skill.a", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.a")], "breakout")
	var v := _view([   # _std_map 无 exit_zone
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},
		{"id": "e1", "side": "enemy", "zone": "e"},
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["source"], ActionExecutor.SRC_SLOT)
	assert_eq(d["rule_fire"][0]["reason"], ActionExecutor.R_NO_ESCAPE_ROUTE)
	assert_string_contains(d["rule_fire"][0]["detail"], "无 exit")


# ---------- breakout：破阻兜底行（槽后、普攻前） ----------

func test_breakout_blocker_fallback_fires_after_slots() -> void:
	# 结构断言②：stance 兜底行后于槽——flee 被困、所有槽 skip 后，破阻兜底才放行。
	var lib := _lib([_mk_skill("skill.hunt", 3, 0, 0, "priority_controller")])   # 无捕网手 → 恒 no_legal_target
	var lo := _loadout([_slot("skill.hunt")], "breakout")
	var v := _fview([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},
		{"id": "e1", "side": "enemy", "zone": "e"},
		{"id": "e2", "side": "enemy", "zone": "e"},
		{"id": "e3", "side": "enemy", "zone": "e"},   # pin=3 阻 flee；均在 p→x 路径上 = 挡路者
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["source"], ActionExecutor.SRC_STANCE_FALLBACK)
	assert_eq(d["row_id"], ActionExecutor.ROW_BREAKOUT_BLOCKER)
	assert_eq(d["target_rule"], "blocker_enemy")
	assert_eq(d["target_ids"], ["e1"], "近战挡路者 tie-break 取 id 最小")
	var tr: Array = d["rule_fire"]
	# 顺序：flee(skip) → slot_0(skip) → breakout_blocker(fire)。
	assert_eq(tr[0]["row_id"], ActionExecutor.ROW_BREAKOUT_FLEE)
	assert_eq(tr[1]["row_id"], "slot_0")
	assert_eq(tr[1]["outcome"], "skipped", "兜底放行前，全槽已扫且 skip")
	assert_eq(tr[-1]["row_id"], ActionExecutor.ROW_BREAKOUT_BLOCKER)
	assert_eq(tr[-1]["outcome"], "fired")


func test_breakout_blocker_skips_to_basic_when_no_path_blocker() -> void:
	# 被困但挡路者不在近战（敌在 x = exit 内，非 p→x 中途）→ 破阻 skip → 通用普攻近敌。
	# 构造 3 敌在 e 制造 pin，另需挡路者判定为空：这里敌都在 e（在路径上）会被判挡路者，
	# 故换 std_map（无 exit → 无挡路者路径）验证破阻 skip 后落普攻。
	var lib := _lib([_mk_skill("skill.hunt", 3, 0, 0, "priority_controller")])
	var lo := _loadout([_slot("skill.hunt")], "breakout")
	var v := _view([   # std_map 无 exit
		{"id": "hero", "side": "player", "zone": "p"},
		{"id": "e1", "side": "enemy", "zone": "e"},   # hop1 melee
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["source"], ActionExecutor.SRC_BASIC_ATTACK, "破阻无挡路者 → 落通用普攻")
	assert_eq(d["target_ids"], ["e1"])


# ---------- breakout：被网挣脱行（隐藏，最置顶） ----------

func test_breakout_cleanse_promoted_when_netted() -> void:
	# actor 身上有 status.net、槽 1 有能移除它的挣脱招 → 挣脱行置顶（先于 flee 与其余槽）。
	var lib := _lib([_mk_skill("skill.run", 1, 0, 0, "nearest_enemy"), _mk_cleanse("skill.break", "status.net")])
	var lo := _loadout([_slot("skill.run"), _slot("skill.break")], "breakout")
	var v := _fview([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100, "statuses": ["status.net"]},
		{"id": "e1", "side": "enemy", "zone": "e"},   # 未 pin（1 敌），flee 本可放行
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["source"], ActionExecutor.SRC_STANCE_HIDDEN)
	assert_eq(d["row_id"], ActionExecutor.ROW_BREAKOUT_CLEANSE)
	assert_eq(d["skill_id"], "skill.break", "挣脱招置顶（先于 flee）")
	assert_eq(d["slot_index"], 1, "标注真实来源槽（结构不变量②）")
	assert_eq(d["target_ids"], ["hero"], "挣脱招 target self")


func test_breakout_cleanse_inert_when_not_netted() -> void:
	# 无对应 status → 挣脱行不产出 → flee 照常置顶。
	var lib := _lib([_mk_skill("skill.run", 1, 0, 0, "nearest_enemy"), _mk_cleanse("skill.break", "status.net")])
	var lo := _loadout([_slot("skill.run"), _slot("skill.break")], "breakout")
	var v := _fview([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},   # 无 status.net
		{"id": "e1", "side": "enemy", "zone": "e"},
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["row_id"], ActionExecutor.ROW_BREAKOUT_FLEE, "未被网 → 无挣脱行，flee 置顶")


func test_breakout_cleanse_on_cd_falls_to_flee() -> void:
	# 被网但挣脱招 CD 中 → 挣脱行 skip(cooldown)，降级到 flee（证挣脱先于 flee 求值）。
	var lib := _lib([_mk_skill("skill.run", 1, 0, 0, "nearest_enemy"), _mk_cleanse("skill.break", "status.net", 2)])
	var lo := _loadout([_slot("skill.run"), _slot("skill.break")], "breakout")
	var v := _fview([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100, "statuses": ["status.net"], "cooldowns": {"skill.break": 1}},
		{"id": "e1", "side": "enemy", "zone": "e"},
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["row_id"], ActionExecutor.ROW_BREAKOUT_FLEE)
	var tr: Array = d["rule_fire"]
	assert_eq(tr[0]["row_id"], ActionExecutor.ROW_BREAKOUT_CLEANSE)
	assert_eq(tr[0]["reason"], ActionExecutor.R_COOLDOWN, "挣脱先于 flee 求值，其 skip 记于前")
	assert_eq(tr[1]["row_id"], ActionExecutor.ROW_BREAKOUT_FLEE)
	assert_eq(tr[1]["outcome"], "fired")


# ---------- breakout：捕网禁轻功门（C6，收口 C5「被网但无挣脱招仍可 flee」） ----------

const _net: Array = ["status.net"]   # immobilize 域（C7 从 immobilize_status_registry.json 注入的等价物）


func test_immobilized_blocks_flee_falls_to_slot() -> void:
	# actor 被网（status.net ∈ immobilize 域）、无挣脱招 → 撤离行被门拦（R_IMMOBILIZED），降级到槽。
	var lib := _lib([_mk_skill("skill.a", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.a")], "breakout")
	var v := _fview([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100, "statuses": ["status.net"]},
		{"id": "e1", "side": "enemy", "zone": "e"},   # 未 pin（1 敌）、exit 可达 → 若无网 flee 本可放行
	])
	var d := ActionExecutor.decide(v, lo, lib, _net)
	assert_eq(d["source"], ActionExecutor.SRC_SLOT, "被网禁轻功 → 撤离行被拦，落到槽")
	assert_eq(d["skill_id"], "skill.a")
	var tr: Array = d["rule_fire"]
	assert_eq(tr[0]["row_id"], ActionExecutor.ROW_BREAKOUT_FLEE)
	assert_eq(tr[0]["reason"], ActionExecutor.R_IMMOBILIZED, "撤离行以 immobilized 记 skip（战报归因：先挣脱）")


func test_immobilize_gate_inert_by_default() -> void:
	# 不传 immobilize_statuses（默认空）→ 门惰性：即使带 status.net，撤离行照常放行（向后兼容 C5）。
	var lib := _lib([_mk_skill("skill.a", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.a")], "breakout")
	var v := _fview([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100, "statuses": ["status.net"]},
		{"id": "e1", "side": "enemy", "zone": "e"},
	])
	var d := ActionExecutor.decide(v, lo, lib)   # 无 immobilize 集
	assert_eq(d["source"], ActionExecutor.SRC_STANCE_HIDDEN)
	assert_eq(d["row_id"], ActionExecutor.ROW_BREAKOUT_FLEE, "门未接线 → flee 照常置顶")


func test_immobilized_but_cleanse_available_breaks_first() -> void:
	# 被网且有挣脱招 → 挣脱行（在门之上）先放行，网被解、撤离门不触（①在②之上，捕网禁轻功须先挣脱）。
	var lib := _lib([_mk_skill("skill.run", 1, 0, 0, "nearest_enemy"), _mk_cleanse("skill.break", "status.net")])
	var lo := _loadout([_slot("skill.run"), _slot("skill.break")], "breakout")
	var v := _fview([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100, "statuses": ["status.net"]},
		{"id": "e1", "side": "enemy", "zone": "e"},
	])
	var d := ActionExecutor.decide(v, lo, lib, _net)
	assert_eq(d["row_id"], ActionExecutor.ROW_BREAKOUT_CLEANSE, "挣脱行置顶，门不触")
	assert_eq(d["skill_id"], "skill.break")


func test_immobilized_no_cleanse_falls_to_blocker() -> void:
	# 被网、无挣脱招、槽招无目标 → flee 被门拦、槽 skip → 破阻兜底（打挡路者开路）放行。
	var lib := _lib([_mk_skill("skill.hunt", 1, 0, 0, "priority_crossbow")])   # 无弩手 → 无目标
	var lo := _loadout([_slot("skill.hunt")], "breakout")
	var v := _fview([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100, "statuses": ["status.net"]},
		{"id": "e1", "side": "enemy", "zone": "e"},   # 位于 p→x 路径 = 挡路者
	])
	var d := ActionExecutor.decide(v, lo, lib, _net)
	assert_eq(d["source"], ActionExecutor.SRC_STANCE_FALLBACK)
	assert_eq(d["row_id"], ActionExecutor.ROW_BREAKOUT_BLOCKER, "禁轻功 → 转为破阻开路")
	assert_eq(d["target_ids"], ["e1"])
	var tr: Array = d["rule_fire"]
	assert_eq(tr[0]["reason"], ActionExecutor.R_IMMOBILIZED, "首行仍是撤离行被网 skip")


func test_immobilize_gate_ignores_unlisted_status() -> void:
	# actor 带的状态不在 immobilize 域 → 不封轻功（域是闭集，只封登记状态）。
	var lib := _lib([_mk_skill("skill.a", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.a")], "breakout")
	var v := _fview([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100, "statuses": ["status.chill"]},
		{"id": "e1", "side": "enemy", "zone": "e"},
	])
	var d := ActionExecutor.decide(v, lo, lib, _net)   # 域只含 status.net
	assert_eq(d["row_id"], ActionExecutor.ROW_BREAKOUT_FLEE, "非 immobilize 状态不封轻功")


func test_kill_stance_ignores_breakout_geometry() -> void:
	# 同一可撤离布局，kill 方针不撤离——槽照常放行（基线未被 C5 改动）。
	var lib := _lib([_mk_skill("skill.a", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot("skill.a")], "kill")
	var v := _fview([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},
		{"id": "e1", "side": "enemy", "zone": "e"},
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["source"], ActionExecutor.SRC_SLOT, "kill 无撤离修饰")
	assert_eq(d["skill_id"], "skill.a")


func test_real_jingang_kill_stance_uses_the_source_slot() -> void:
	var loadout_value: Variant = JSON.parse_string(FileAccess.get_file_as_string(
		REAL_JINGANG_LOADOUT_PATH))
	var skill_value: Variant = JSON.parse_string(FileAccess.get_file_as_string(
		REAL_PUDAOKAN_SKILL_PATH))
	assert_typeof(loadout_value, TYPE_DICTIONARY, "the real Jin'gang loadout must parse")
	assert_typeof(skill_value, TYPE_DICTIONARY, "the real Pudaokan skill must parse")
	if typeof(loadout_value) != TYPE_DICTIONARY or typeof(skill_value) != TYPE_DICTIONARY:
		return
	var loadout := LoadoutDef.from_dict(loadout_value as Dictionary)
	var skill := SkillDef.from_dict(skill_value as Dictionary)
	assert_not_null(loadout, "the real Jin'gang loadout must validate")
	assert_not_null(skill, "the real Pudaokan skill must validate")
	if loadout == null or skill == null:
		return
	assert_eq(loadout.stance, "kill")
	assert_eq(loadout.slots.size(), 1)
	assert_eq(String(loadout.slots[0].get("skill_id", "")), skill.id)
	var view := _fview([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},
		{"id": "e1", "side": "enemy", "zone": "e"},
	])
	var decision := ActionExecutor.decide(view, loadout, {skill.id: skill})
	assert_eq(String(decision.get("source", "")), ActionExecutor.SRC_SLOT,
		"real kill stance scans its source Pudaokan slot even when an exit exists")
	assert_eq(String(decision.get("skill_id", "")), skill.id)
	assert_eq(String(decision.get("row_id", "")), "slot_0")


func test_null_loadout_fail_loud() -> void:
	var v := _view([{"id": "hero", "side": "player", "zone": "p"}])
	var d := ActionExecutor.decide(v, null, {})
	assert_eq(d["source"], ActionExecutor.SRC_IDLE)
	assert_push_error("view/loadout 不能为 null")


# ---------- seed 内容贯通（真实 loadout + skill 跑执行器）----------

func test_seed_loadout_decides() -> void:
	# 用真实 seed 技能 + chen_yu loadout 跑一场决策，验证内容与执行器贯通。
	var lib: Dictionary = {}
	var dir := "res://labs/combat_lab/data/skills/"
	var da := DirAccess.open(dir)
	for f in da.get_files():
		if f.ends_with(".json"):
			var s := SkillDef.from_json_string(FileAccess.get_file_as_string(dir + f))
			lib[s.id] = s
	var lo := LoadoutDef.from_json_string(FileAccess.get_file_as_string("res://labs/combat_lab/data/loadouts/chen_yu.json"))
	assert_not_null(lo)
	var v := _view([
		{"id": "chen_yu", "side": "player", "zone": "p", "qi": 100},
		{"id": "e1", "side": "enemy", "zone": "e"},
		{"id": "e2", "side": "enemy", "zone": "e"},
	], "chen_yu")
	var d := ActionExecutor.decide(v, lo, lib)
	# 槽 0 = 横扫千军(all_adjacent_enemies, range1)，e1/e2 在 hop1 → 应放行槽 0，命中两敌。
	assert_eq(d["source"], ActionExecutor.SRC_SLOT)
	assert_eq(d["slot_index"], 0)
	assert_eq(d["skill_id"], "skill.fist.hengsao_qianjun")
	assert_eq((d["target_ids"] as Array).size(), 2, "横扫命中两个邻接敌")


# ---------- C9a：T2 条件门（target_has_status）----------

func test_condition_true_slot_fires() -> void:
	# 槽招带 target_has_status(status.poison)，nearest 敌带毒 → 条件真 → 放行。
	var lib := _lib([_mk_skill("skill.detonate", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot_cond("skill.detonate", "nearest_enemy", "status.poison")])
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},
		{"id": "e1", "side": "enemy", "zone": "e", "statuses": ["status.poison"]},
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["source"], ActionExecutor.SRC_SLOT)
	assert_eq(d["skill_id"], "skill.detonate")
	assert_eq(d["target_ids"], ["e1"])
	assert_eq(d["rule_fire"][0]["outcome"], "fired")


func test_condition_false_skips_to_next_slot() -> void:
	# 引爆技条件 target_has_status(status.poison) 但 nearest 敌无毒 → 该槽 skip(condition_false)，扫下一无条件槽。
	var lib := _lib([_mk_skill("skill.detonate", 1, 0, 0, "nearest_enemy"), _mk_skill("skill.jab", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot_cond("skill.detonate", "nearest_enemy", "status.poison"), _slot("skill.jab")])
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},
		{"id": "e1", "side": "enemy", "zone": "e"},   # 无毒
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["slot_index"], 1, "条件不满足 → 决策顺位扫下一槽")
	assert_eq(d["skill_id"], "skill.jab")
	var tr: Array = d["rule_fire"]
	assert_eq(tr.size(), 2)
	assert_eq(tr[0]["row_id"], "slot_0")
	assert_eq(tr[0]["outcome"], "skipped")
	assert_eq(tr[0]["reason"], ActionExecutor.R_CONDITION_FALSE, "留「为什么没放」= 条件不满足")
	assert_true((tr[0]["detail"] as String).contains("target_has_status(status.poison)"), "detail 含可读条件描述")
	assert_eq(tr[1]["outcome"], "fired")


func test_condition_gate_after_target_selection() -> void:
	# 无合法目标（无敌）时 → no_legal_target 优先于 condition_false（条件门在目标选定后，无目标即先出局）。
	var lib := _lib([_mk_skill("skill.detonate", 1, 0, 0, "priority_crossbow")])   # 无弩手 → 无目标
	var lo := _loadout([_slot_cond("skill.detonate", "priority_crossbow", "status.poison")])
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},
		{"id": "e1", "side": "enemy", "zone": "e", "statuses": ["status.poison"]},   # 非弩手
	])
	var d := ActionExecutor.decide(v, lo, lib)
	var tr: Array = d["rule_fire"]
	assert_eq(tr[0]["reason"], ActionExecutor.R_NO_LEGAL_TARGET, "无目标先出局，不报 condition_false")


func test_condition_does_not_bypass_stance_hidden() -> void:
	# breakout：撤离隐藏行仍先于带条件的槽（条件门只判槽内是否释放，不绕过决策顺位契约）。
	var lib := _lib([_mk_skill("skill.detonate", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot_cond("skill.detonate", "nearest_enemy", "status.poison")], "breakout")
	var v := _fview([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},
		{"id": "e1", "side": "enemy", "zone": "e", "statuses": ["status.poison"]},   # 条件本可满足
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["source"], ActionExecutor.SRC_STANCE_HIDDEN, "stance 隐藏行先于条件槽")
	assert_eq(d["row_id"], ActionExecutor.ROW_BREAKOUT_FLEE)


func test_condition_false_all_slots_falls_to_basic() -> void:
	# 唯一槽的条件不满足 → 全槽 skip → 降级普攻（决策顺位继续到普攻/移动）。
	var lib := _lib([_mk_skill("skill.detonate", 1, 0, 0, "nearest_enemy")])
	var lo := _loadout([_slot_cond("skill.detonate", "nearest_enemy", "status.poison")])
	var v := _view([
		{"id": "hero", "side": "player", "zone": "p", "qi": 100},
		{"id": "e1", "side": "enemy", "zone": "e"},   # 无毒 → 条件假
	])
	var d := ActionExecutor.decide(v, lo, lib)
	assert_eq(d["source"], ActionExecutor.SRC_BASIC_ATTACK, "条件全假 → 降级普攻")
	assert_eq(d["target_ids"], ["e1"])
	assert_eq(d["rule_fire"][0]["reason"], ActionExecutor.R_CONDITION_FALSE)
