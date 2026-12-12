extends GutTest


func _unit(unit_id: String, side: String, character_id: String = "") -> Dictionary:
	return {
		"id": unit_id,
		"side": side,
		"character_id": character_id if not character_id.is_empty() else "character.%s" % unit_id,
	}


func _report(result: String, events: Array, encounter_id: String = "encounter.test") -> Dictionary:
	var player_alive := result != "lose"
	var enemy_alive := result != "win"
	return {
		"schema_version": BattleSim.REPORT_SCHEMA_VERSION,
		"result": result,
		"encounter_id": encounter_id,
		"events": events,
		"outcome": {
			"schema_version": BattleSim.OUTCOME_SCHEMA_VERSION,
			"result": result,
			"units": [
				_unit("wanderer", "player", "character.wanderer"),
				_unit("opponent", "enemy", "character.opponent"),
			],
			"casualties": {
				"player": [] if player_alive else ["wanderer"],
				"enemy": [] if enemy_alive else ["opponent"],
			},
		},
	}


func _event(event_type: String, fields: Dictionary = {}, turn: int = 1) -> Dictionary:
	var event := {"turn": turn, "type": event_type}
	for key in fields:
		event[key] = fields[key]
	return event


func _rule(row_id: String, slot_index: int, skill_id: String, reason: String, detail: String = "irrelevant") -> Dictionary:
	return {
		"row_id": row_id,
		"slot_index": slot_index,
		"skill_id": skill_id,
		"outcome": "skipped",
		"reason": reason,
		"detail": detail,
	}


func _decision(actor: String, rows: Array, turn: int = 1) -> Dictionary:
	return _event(BattleSim.EV_DECISION, {"actor": actor, "rule_fire": rows}, turn)


func _boss_events() -> Array:
	return [
		_event(BattleSim.EV_DAMAGE, {"actor": "wanderer", "target": "opponent", "absorbed": 8}),
		_event(BattleSim.EV_REFLECT, {"actor": "opponent", "target": "wanderer", "hp_loss": 4}),
		_decision("wanderer", [_rule("slot_2", 2, "skill.arbitrary", ActionExecutor.R_COOLDOWN)]),
	]


func test_ordinary_defeat_qi_and_miss() -> void:
	var report := _report("lose", [
		_decision("wanderer", [_rule("slot_7", 7, "skill.any.school", ActionExecutor.R_INSUFFICIENT_QI)]),
		_event(BattleSim.EV_MISS, {"actor": "wanderer", "target": "opponent"}),
	])
	var before := report.duplicate(true)
	assert_eq(CbtDefeatAnalysis.project(report), [
		{"code": "player_skill_blocked_insufficient_qi", "priority": 40, "evidence_refs": ["/events/0/rule_fire/0"]},
		{"code": "player_attack_missed", "priority": 20, "evidence_refs": ["/events/1"]},
	])
	assert_eq(report, before, "successful projection must not mutate nested input")


func test_boss_named_but_evidence_driven() -> void:
	var report := _report("lose", _boss_events(), "encounter.legendary.boss")
	var expected := [
		{"code": "player_took_reflect_damage", "priority": 90, "evidence_refs": ["/events/1"]},
		{"code": "enemy_shield_absorbed_damage", "priority": 50, "evidence_refs": ["/events/0"]},
		{"code": "player_skill_blocked_cooldown", "priority": 30, "evidence_refs": ["/events/2/rule_fire/0"]},
	]
	assert_eq(CbtDefeatAnalysis.project(report), expected)
	report["encounter_id"] = "encounter.ordinary.renamed"
	assert_eq(CbtDefeatAnalysis.project(report), expected, "encounter identity cannot classify evidence")


func test_pursuit_named_escape_constraints() -> void:
	var report := _report("lose", [
		_decision("wanderer", [_rule(ActionExecutor.ROW_BREAKOUT_FLEE, -1, "", ActionExecutor.R_IMMOBILIZED)]),
		_decision("wanderer", [_rule(ActionExecutor.ROW_BREAKOUT_FLEE, -1, "", ActionExecutor.R_NO_ESCAPE_ROUTE)]),
		_event(BattleSim.EV_STUNNED, {"actor": "wanderer"}),
	], "encounter.story.pursuit")
	var expected := [
		{"code": "escape_blocked_immobilized", "priority": 100, "evidence_refs": ["/events/0/rule_fire/0"]},
		{"code": "escape_route_blocked", "priority": 80, "evidence_refs": ["/events/1/rule_fire/0"]},
		{"code": "player_action_skipped_stunned", "priority": 70, "evidence_refs": ["/events/2"]},
	]
	assert_eq(CbtDefeatAnalysis.project(report), expected)
	report["encounter_id"] = "encounter.neutral.renamed"
	assert_eq(CbtDefeatAnalysis.project(report), expected, "pursuit name cannot manufacture escape evidence")


func test_victory_with_identical_events() -> void:
	var report := _report("win", _boss_events(), "encounter.legendary.boss")
	assert_eq(CbtDefeatAnalysis.project(report), [], "supported-looking events cannot manufacture loss hints")


func test_loss_without_supported_event() -> void:
	var report := _report("lose", [
		_event(BattleSim.EV_RESULT, {"value": "lose"}),
		_event("future_event", {"actor": 77, "amount": -999}),
	])
	assert_eq(CbtDefeatAnalysis.project(report), [], "missing evidence must be silence, not a generic hint")


func test_escape_and_timeout_do_not_hint() -> void:
	var supported := _boss_events()
	assert_eq(CbtDefeatAnalysis.project(_report("escape", supported.duplicate(true))), [])
	assert_eq(CbtDefeatAnalysis.project(_report("timeout", supported.duplicate(true))), [])


func test_immune_and_skill_predicates_require_exact_sides_and_skipped_slot_shape() -> void:
	var report := _report("lose", [
		_event(BattleSim.EV_DAMAGE_IMMUNE, {"actor": "wanderer", "target": "opponent"}),
		_event(BattleSim.EV_DAMAGE_IMMUNE, {"actor": "opponent", "target": "wanderer"}),
		_decision("opponent", [_rule("slot_0", 0, "skill.enemy", ActionExecutor.R_INSUFFICIENT_QI)]),
		_decision("wanderer", [_rule("not_a_skill", -1, "", ActionExecutor.R_INSUFFICIENT_QI)]),
		_decision("wanderer", [{
			"row_id": "slot_9",
			"slot_index": 9,
			"skill_id": "skill.player",
			"outcome": "fired",
			"reason": ActionExecutor.R_COOLDOWN,
		}]),
	])
	assert_eq(CbtDefeatAnalysis.project(report), [{
		"code": CbtDefeatAnalysis.CODE_ENEMY_DAMAGE_IMMUNE,
		"priority": CbtDefeatAnalysis.PRIORITY_ENEMY_DAMAGE_IMMUNE,
		"evidence_refs": ["/events/0"],
	}], "only the exact player-to-enemy event is evidence; names and bare reasons are insufficient")


func test_malformed_or_incompatible_reports_fail_loud_atomically() -> void:
	var error_report := _report("lose", [])
	error_report["error"] = "assembly failed"
	assert_null(CbtDefeatAnalysis.project(error_report))
	assert_push_error("error report is incompatible")

	var wrong_schema := _report("lose", [])
	wrong_schema["schema_version"] = 999
	assert_null(CbtDefeatAnalysis.project(wrong_schema))
	assert_push_error("report.schema_version is incompatible")

	var wrong_outcome_schema := _report("lose", [])
	wrong_outcome_schema["outcome"]["schema_version"] = 999
	assert_null(CbtDefeatAnalysis.project(wrong_outcome_schema))
	assert_push_error("outcome.schema_version is incompatible")

	var empty_outcome := _report("lose", [])
	empty_outcome["outcome"] = {}
	assert_null(CbtDefeatAnalysis.project(empty_outcome))
	assert_push_error("report.outcome must be a nonempty dictionary")

	var mismatch := _report("lose", [])
	mismatch["outcome"]["result"] = "win"
	assert_null(CbtDefeatAnalysis.project(mismatch))
	assert_push_error("report.result and outcome.result must match exactly")

	var malformed_non_loss := _report("win", [
		_event(BattleSim.EV_DAMAGE_IMMUNE, {"actor": "unknown", "target": "opponent"}),
	])
	assert_null(CbtDefeatAnalysis.project(malformed_non_loss), "validation must finish before non-loss refusal")
	assert_push_error("actor references unknown unit id")

	var malformed_generic_event := _report("lose", ["not an event"])
	assert_null(CbtDefeatAnalysis.project(malformed_generic_event))
	assert_push_error("events[0] must be a dictionary")

	var negative_turn := _report("lose", [_event("future_event", {}, -1)])
	assert_null(CbtDefeatAnalysis.project(negative_turn))
	assert_push_error("turn must be a nonnegative integer")

	var duplicate_unit := _report("lose", [])
	duplicate_unit["outcome"]["units"][1]["id"] = "wanderer"
	assert_null(CbtDefeatAnalysis.project(duplicate_unit))
	assert_push_error("contains duplicate id")

	var unknown_unit := _report("lose", [
		_event(BattleSim.EV_MISS, {"actor": "unknown", "target": "opponent"}),
	])
	assert_null(CbtDefeatAnalysis.project(unknown_unit))
	assert_push_error("actor references unknown unit id")

	var bad_rule_fire := _report("lose", [
		_decision("wanderer", [{"row_id": "slot_0", "slot_index": 0, "skill_id": "skill.x", "outcome": "skipped"}]),
	])
	assert_null(CbtDefeatAnalysis.project(bad_rule_fire))
	assert_push_error("reason must be a nonempty string")

	var negative_absorbed := _report("lose", _boss_events())
	negative_absorbed["events"][0]["absorbed"] = -1
	var negative_absorbed_before := negative_absorbed.duplicate(true)
	assert_null(CbtDefeatAnalysis.project(negative_absorbed), "one good later event must not leak a partial list")
	assert_push_error("absorbed must be a nonnegative integer")
	assert_eq(negative_absorbed, negative_absorbed_before, "rejection must not mutate nested input")

	var negative_hp_loss := _report("lose", _boss_events())
	negative_hp_loss["events"][1]["hp_loss"] = -1
	assert_null(CbtDefeatAnalysis.project(negative_hp_loss))
	assert_push_error("hp_loss must be a nonnegative integer")

	var wrong_absorbed_type := _report("lose", _boss_events())
	wrong_absorbed_type["events"][0]["absorbed"] = "8"
	assert_null(CbtDefeatAnalysis.project(wrong_absorbed_type))
	assert_push_error("absorbed must be a nonnegative integer")

	var enemy_in_player_casualties := _report("lose", [])
	enemy_in_player_casualties["outcome"]["casualties"]["player"] = ["opponent"]
	assert_null(CbtDefeatAnalysis.project(enemy_in_player_casualties))
	assert_push_error("is not on player side")

	var duplicate_player_casualty := _report("lose", [])
	duplicate_player_casualty["outcome"]["casualties"]["player"] = ["wanderer", "wanderer"]
	assert_null(CbtDefeatAnalysis.project(duplicate_player_casualty))
	assert_push_error("contains duplicate id")

	var no_terminal_fact := _report("lose", [])
	no_terminal_fact["outcome"]["casualties"]["player"] = []
	assert_null(CbtDefeatAnalysis.project(no_terminal_fact))
	assert_push_error("requires at least one player casualty")


func test_deterministic_cap_ref_cap_and_no_mutation() -> void:
	var events: Array = [
		_decision("wanderer", [
			_rule(ActionExecutor.ROW_BREAKOUT_FLEE, -1, "", ActionExecutor.R_IMMOBILIZED),
			_rule(ActionExecutor.ROW_BREAKOUT_FLEE, -1, "", ActionExecutor.R_NO_ESCAPE_ROUTE),
			_rule("slot_0", 0, "skill.first", ActionExecutor.R_INSUFFICIENT_QI),
			_rule("slot_1", 1, "skill.second", ActionExecutor.R_COOLDOWN),
		]),
		_event(BattleSim.EV_REFLECT, {"actor": "opponent", "target": "wanderer", "hp_loss": 1}),
		_event(BattleSim.EV_STUNNED, {"actor": "wanderer"}),
		_event(BattleSim.EV_DAMAGE_IMMUNE, {"actor": "wanderer", "target": "opponent"}),
		_event(BattleSim.EV_DAMAGE, {"actor": "wanderer", "target": "opponent", "absorbed": 1}),
		_event(BattleSim.EV_MISS, {"actor": "wanderer", "target": "opponent"}),
	]
	for i in range(4):
		events.append(_event(BattleSim.EV_REFLECT, {"actor": "opponent", "target": "wanderer", "hp_loss": i + 1}, i + 2))
	var report := _report("lose", events)
	var before := report.duplicate(true)
	var first: Array = CbtDefeatAnalysis.project(report)
	var second: Array = CbtDefeatAnalysis.project(report)
	assert_eq(second, first)
	assert_eq(first.size(), 3, "output is capped after deterministic priority ordering")
	assert_eq(first[0]["code"], "escape_blocked_immobilized")
	assert_eq(first[1]["code"], "player_took_reflect_damage")
	assert_eq(first[1]["evidence_refs"], ["/events/1", "/events/6", "/events/7"], "per-code refs retain only first three in report order")
	assert_eq(first[2]["code"], "escape_route_blocked")
	for hint in first:
		assert_eq((hint as Dictionary).keys(), ["code", "priority", "evidence_refs"])
		assert_lte(((hint as Dictionary)["evidence_refs"] as Array).size(), 3)
	assert_eq(report, before, "repeated projection must preserve the exact deep input snapshot")


func test_anti_hardcode_rename_detail_and_side_relationship_mutation() -> void:
	var original := _report("lose", _boss_events(), "encounter.legendary.boss")
	var expected: Array = CbtDefeatAnalysis.project(original)
	var renamed := original.duplicate(true)
	renamed["encounter_id"] = "encounter.unrelated"
	renamed["outcome"]["units"][0]["id"] = "traveler_renamed"
	renamed["outcome"]["units"][0]["character_id"] = "character.unrelated.a"
	renamed["outcome"]["units"][1]["id"] = "foe_renamed"
	renamed["outcome"]["units"][1]["character_id"] = "character.unrelated.b"
	renamed["outcome"]["casualties"]["player"] = ["traveler_renamed"]
	for event in renamed["events"]:
		var ev: Dictionary = event
		if String(ev.get("actor", "")) == "wanderer":
			ev["actor"] = "traveler_renamed"
		elif String(ev.get("actor", "")) == "opponent":
			ev["actor"] = "foe_renamed"
		if String(ev.get("target", "")) == "wanderer":
			ev["target"] = "traveler_renamed"
		elif String(ev.get("target", "")) == "opponent":
			ev["target"] = "foe_renamed"
		for row in (ev.get("rule_fire", []) as Array):
			(row as Dictionary)["skill_id"] = "skill.unrelated.renamed"
			(row as Dictionary)["detail"] = "text with no semantic relationship"
		ev["detail"] = "another unrelated sentence"
	assert_eq(CbtDefeatAnalysis.project(renamed), expected, "ids, character ids, skill ids, and prose are not classification surfaces")

	var flipped := renamed.duplicate(true)
	flipped["events"][0]["actor"] = "foe_renamed"
	flipped["events"][0]["target"] = "traveler_renamed"
	var flipped_result: Array = CbtDefeatAnalysis.project(flipped)
	assert_eq(flipped_result.size(), 2)
	assert_eq(flipped_result[0]["code"], "player_took_reflect_damage")
	assert_eq(flipped_result[1]["code"], "player_skill_blocked_cooldown")
	assert_false(flipped_result.has({"code": "enemy_shield_absorbed_damage", "priority": 50, "evidence_refs": ["/events/0"]}),
		"flipping the relationship must remove the shield observation")


func test_projection_is_refcounted_and_closed_vocabulary() -> void:
	var instance: Object = CbtDefeatAnalysis.new()
	assert_true(instance is RefCounted)
	assert_false(instance is Node)
	assert_eq(CbtDefeatAnalysis.PRIORITIES.keys(), [
		CbtDefeatAnalysis.CODE_ESCAPE_BLOCKED_IMMOBILIZED,
		CbtDefeatAnalysis.CODE_PLAYER_TOOK_REFLECT_DAMAGE,
		CbtDefeatAnalysis.CODE_ESCAPE_ROUTE_BLOCKED,
		CbtDefeatAnalysis.CODE_PLAYER_ACTION_SKIPPED_STUNNED,
		CbtDefeatAnalysis.CODE_ENEMY_DAMAGE_IMMUNE,
		CbtDefeatAnalysis.CODE_ENEMY_SHIELD_ABSORBED_DAMAGE,
		CbtDefeatAnalysis.CODE_PLAYER_SKILL_BLOCKED_INSUFFICIENT_QI,
		CbtDefeatAnalysis.CODE_PLAYER_SKILL_BLOCKED_COOLDOWN,
		CbtDefeatAnalysis.CODE_PLAYER_ATTACK_MISSED,
	])
	assert_eq(CbtDefeatAnalysis.PRIORITIES.values(), [100, 90, 80, 70, 60, 50, 40, 30, 20])
