class_name CbtDefeatAnalysis
extends RefCounted

## Projects a closed set of observed constraints from one existing BattleReport.
## This is deliberately not a simulator, causal model, or recommendation engine.

const RESULT_VALUES: PackedStringArray = ["win", "lose", "escape", "timeout"]
const SIDE_PLAYER := "player"
const SIDE_ENEMY := "enemy"
const MAX_HINTS := 3
const MAX_REFS_PER_HINT := 3

const CODE_ESCAPE_BLOCKED_IMMOBILIZED := "escape_blocked_immobilized"
const CODE_PLAYER_TOOK_REFLECT_DAMAGE := "player_took_reflect_damage"
const CODE_ESCAPE_ROUTE_BLOCKED := "escape_route_blocked"
const CODE_PLAYER_ACTION_SKIPPED_STUNNED := "player_action_skipped_stunned"
const CODE_ENEMY_DAMAGE_IMMUNE := "enemy_damage_immune"
const CODE_ENEMY_SHIELD_ABSORBED_DAMAGE := "enemy_shield_absorbed_damage"
const CODE_PLAYER_SKILL_BLOCKED_INSUFFICIENT_QI := "player_skill_blocked_insufficient_qi"
const CODE_PLAYER_SKILL_BLOCKED_COOLDOWN := "player_skill_blocked_cooldown"
const CODE_PLAYER_ATTACK_MISSED := "player_attack_missed"

const PRIORITY_ESCAPE_BLOCKED_IMMOBILIZED := 100
const PRIORITY_PLAYER_TOOK_REFLECT_DAMAGE := 90
const PRIORITY_ESCAPE_ROUTE_BLOCKED := 80
const PRIORITY_PLAYER_ACTION_SKIPPED_STUNNED := 70
const PRIORITY_ENEMY_DAMAGE_IMMUNE := 60
const PRIORITY_ENEMY_SHIELD_ABSORBED_DAMAGE := 50
const PRIORITY_PLAYER_SKILL_BLOCKED_INSUFFICIENT_QI := 40
const PRIORITY_PLAYER_SKILL_BLOCKED_COOLDOWN := 30
const PRIORITY_PLAYER_ATTACK_MISSED := 20

const PRIORITIES: Dictionary = {
	CODE_ESCAPE_BLOCKED_IMMOBILIZED: PRIORITY_ESCAPE_BLOCKED_IMMOBILIZED,
	CODE_PLAYER_TOOK_REFLECT_DAMAGE: PRIORITY_PLAYER_TOOK_REFLECT_DAMAGE,
	CODE_ESCAPE_ROUTE_BLOCKED: PRIORITY_ESCAPE_ROUTE_BLOCKED,
	CODE_PLAYER_ACTION_SKIPPED_STUNNED: PRIORITY_PLAYER_ACTION_SKIPPED_STUNNED,
	CODE_ENEMY_DAMAGE_IMMUNE: PRIORITY_ENEMY_DAMAGE_IMMUNE,
	CODE_ENEMY_SHIELD_ABSORBED_DAMAGE: PRIORITY_ENEMY_SHIELD_ABSORBED_DAMAGE,
	CODE_PLAYER_SKILL_BLOCKED_INSUFFICIENT_QI: PRIORITY_PLAYER_SKILL_BLOCKED_INSUFFICIENT_QI,
	CODE_PLAYER_SKILL_BLOCKED_COOLDOWN: PRIORITY_PLAYER_SKILL_BLOCKED_COOLDOWN,
	CODE_PLAYER_ATTACK_MISSED: PRIORITY_PLAYER_ATTACK_MISSED,
}


static func project(report: Dictionary) -> Variant:
	var sides: Variant = _validate(report)
	if sides == null:
		return null
	if String(report["result"]) != "lose":
		return []

	var refs_by_code: Dictionary = {}
	var events: Array = report["events"]
	for event_index in range(events.size()):
		var event: Dictionary = events[event_index]
		var event_type: String = event["type"]
		var event_ref := "/events/%d" % event_index
		match event_type:
			BattleSim.EV_DECISION:
				_project_decision(event, event_index, sides, refs_by_code)
			BattleSim.EV_REFLECT:
				if _is_side_pair(event, sides, SIDE_ENEMY, SIDE_PLAYER) and int(event["hp_loss"]) > 0:
					_add_ref(refs_by_code, CODE_PLAYER_TOOK_REFLECT_DAMAGE, event_ref)
			BattleSim.EV_STUNNED:
				if String(sides[event["actor"]]) == SIDE_PLAYER:
					_add_ref(refs_by_code, CODE_PLAYER_ACTION_SKIPPED_STUNNED, event_ref)
			BattleSim.EV_DAMAGE_IMMUNE:
				if _is_side_pair(event, sides, SIDE_PLAYER, SIDE_ENEMY):
					_add_ref(refs_by_code, CODE_ENEMY_DAMAGE_IMMUNE, event_ref)
			BattleSim.EV_DAMAGE:
				if _is_side_pair(event, sides, SIDE_PLAYER, SIDE_ENEMY) and int(event["absorbed"]) > 0:
					_add_ref(refs_by_code, CODE_ENEMY_SHIELD_ABSORBED_DAMAGE, event_ref)
			BattleSim.EV_MISS:
				if _is_side_pair(event, sides, SIDE_PLAYER, SIDE_ENEMY):
					_add_ref(refs_by_code, CODE_PLAYER_ATTACK_MISSED, event_ref)

	var hints: Array = []
	for code in refs_by_code:
		hints.append({
			"code": String(code),
			"priority": int(PRIORITIES[code]),
			"evidence_refs": (refs_by_code[code] as Array).duplicate(),
		})
	hints.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		var a_priority: int = a["priority"]
		var b_priority: int = b["priority"]
		if a_priority != b_priority:
			return a_priority > b_priority
		return String(a["code"]) < String(b["code"])
	)
	if hints.size() > MAX_HINTS:
		hints.resize(MAX_HINTS)
	return hints


static func _project_decision(event: Dictionary, event_index: int, sides: Dictionary, refs_by_code: Dictionary) -> void:
	if String(sides[event["actor"]]) != SIDE_PLAYER:
		return
	var rule_fire: Array = event["rule_fire"]
	for row_index in range(rule_fire.size()):
		var row: Dictionary = rule_fire[row_index]
		if String(row["outcome"]) != "skipped":
			continue
		var reason: String = row["reason"]
		var row_ref := "/events/%d/rule_fire/%d" % [event_index, row_index]
		if String(row["row_id"]) == ActionExecutor.ROW_BREAKOUT_FLEE:
			if reason == ActionExecutor.R_IMMOBILIZED:
				_add_ref(refs_by_code, CODE_ESCAPE_BLOCKED_IMMOBILIZED, row_ref)
			elif reason == ActionExecutor.R_NO_ESCAPE_ROUTE:
				_add_ref(refs_by_code, CODE_ESCAPE_ROUTE_BLOCKED, row_ref)
		if int(row["slot_index"]) < 0 or String(row["skill_id"]).is_empty():
			continue
		if reason == ActionExecutor.R_INSUFFICIENT_QI:
			_add_ref(refs_by_code, CODE_PLAYER_SKILL_BLOCKED_INSUFFICIENT_QI, row_ref)
		elif reason == ActionExecutor.R_COOLDOWN:
			_add_ref(refs_by_code, CODE_PLAYER_SKILL_BLOCKED_COOLDOWN, row_ref)


static func _validate(report: Dictionary) -> Variant:
	if report.has("error"):
		return _fail("error report is incompatible")
	if not _is_int(report.get("schema_version")) or int(report["schema_version"]) != BattleSim.REPORT_SCHEMA_VERSION:
		return _fail("report.schema_version is incompatible")
	if not _is_nonempty_string(report.get("result")) or not RESULT_VALUES.has(String(report["result"])):
		return _fail("report.result must be win|lose|escape|timeout")
	if not report.get("outcome") is Dictionary or (report["outcome"] as Dictionary).is_empty():
		return _fail("report.outcome must be a nonempty dictionary")
	if not report.get("events") is Array:
		return _fail("report.events must be an array")

	var outcome: Dictionary = report["outcome"]
	if not _is_int(outcome.get("schema_version")) or int(outcome["schema_version"]) != BattleSim.OUTCOME_SCHEMA_VERSION:
		return _fail("outcome.schema_version is incompatible")
	if not _is_nonempty_string(outcome.get("result")) or String(outcome["result"]) != String(report["result"]):
		return _fail("report.result and outcome.result must match exactly")
	if not outcome.get("units") is Array:
		return _fail("outcome.units must be an array")

	var sides: Dictionary = {}
	var side_counts: Dictionary = {SIDE_PLAYER: 0, SIDE_ENEMY: 0}
	var units: Array = outcome["units"]
	for unit_index in range(units.size()):
		if not units[unit_index] is Dictionary:
			return _fail("outcome.units[%d] must be a dictionary" % unit_index)
		var unit: Dictionary = units[unit_index]
		if not _is_nonempty_string(unit.get("id")):
			return _fail("outcome.units[%d].id must be a nonempty string" % unit_index)
		var unit_id: String = unit["id"]
		if sides.has(unit_id):
			return _fail("outcome.units contains duplicate id '%s'" % unit_id)
		if not _is_nonempty_string(unit.get("side")) or not side_counts.has(String(unit["side"])):
			return _fail("outcome.units[%d].side must be player|enemy" % unit_index)
		var side: String = unit["side"]
		sides[unit_id] = side
		side_counts[side] = int(side_counts[side]) + 1
	if int(side_counts[SIDE_PLAYER]) == 0 or int(side_counts[SIDE_ENEMY]) == 0:
		return _fail("outcome.units must contain at least one unit per side")

	if String(report["result"]) == "lose" and not _validate_loss_casualties(outcome, sides):
		return null
	if not _validate_events(report["events"], sides):
		return null
	return sides


static func _validate_loss_casualties(outcome: Dictionary, sides: Dictionary) -> bool:
	if not outcome.get("casualties") is Dictionary:
		_fail("lose outcome.casualties must be a dictionary")
		return false
	var casualties: Dictionary = outcome["casualties"]
	if not casualties.get(SIDE_PLAYER) is Array:
		_fail("lose outcome.casualties.player must be an array")
		return false
	var has_player_casualty := false
	var seen: Dictionary = {}
	for casualty_index in range((casualties[SIDE_PLAYER] as Array).size()):
		var casualty: Variant = (casualties[SIDE_PLAYER] as Array)[casualty_index]
		if not _is_nonempty_string(casualty):
			_fail("outcome.casualties.player[%d] must be a nonempty unit id" % casualty_index)
			return false
		var unit_id: String = casualty
		if seen.has(unit_id):
			_fail("outcome.casualties.player contains duplicate id '%s'" % unit_id)
			return false
		seen[unit_id] = true
		if not sides.has(unit_id):
			_fail("outcome.casualties.player references unknown unit id '%s'" % unit_id)
			return false
		if String(sides[unit_id]) != SIDE_PLAYER:
			_fail("outcome.casualties.player id '%s' is not on player side" % unit_id)
			return false
		has_player_casualty = true
	if not has_player_casualty:
		_fail("lose outcome requires at least one player casualty")
		return false
	return true


static func _validate_events(events: Array, sides: Dictionary) -> bool:
	for event_index in range(events.size()):
		if not events[event_index] is Dictionary:
			_fail("events[%d] must be a dictionary" % event_index)
			return false
		var event: Dictionary = events[event_index]
		if not _is_int(event.get("turn")) or int(event["turn"]) < 0:
			_fail("events[%d].turn must be a nonnegative integer" % event_index)
			return false
		if not _is_nonempty_string(event.get("type")):
			_fail("events[%d].type must be a nonempty string" % event_index)
			return false
		var event_type: String = event["type"]
		match event_type:
			BattleSim.EV_DECISION:
				if not _validate_actor(event, event_index, sides):
					return false
				if not _validate_rule_fire(event, event_index):
					return false
			BattleSim.EV_STUNNED:
				if not _validate_actor(event, event_index, sides):
					return false
			BattleSim.EV_DAMAGE_IMMUNE, BattleSim.EV_MISS:
				if not _validate_pair(event, event_index, sides):
					return false
			BattleSim.EV_DAMAGE:
				if not _validate_pair(event, event_index, sides):
					return false
				if not _validate_nonnegative_amount(event, "absorbed", event_index):
					return false
			BattleSim.EV_REFLECT:
				if not _validate_pair(event, event_index, sides):
					return false
				if not _validate_nonnegative_amount(event, "hp_loss", event_index):
					return false
	return true


static func _validate_actor(event: Dictionary, event_index: int, sides: Dictionary) -> bool:
	if not _is_nonempty_string(event.get("actor")):
		_fail("events[%d].actor must be a nonempty unit id" % event_index)
		return false
	var actor: String = event["actor"]
	if not sides.has(actor):
		_fail("events[%d].actor references unknown unit id '%s'" % [event_index, actor])
		return false
	return true


static func _validate_pair(event: Dictionary, event_index: int, sides: Dictionary) -> bool:
	if not _validate_actor(event, event_index, sides):
		return false
	if not _is_nonempty_string(event.get("target")):
		_fail("events[%d].target must be a nonempty unit id" % event_index)
		return false
	var target: String = event["target"]
	if not sides.has(target):
		_fail("events[%d].target references unknown unit id '%s'" % [event_index, target])
		return false
	return true


static func _validate_nonnegative_amount(event: Dictionary, key: String, event_index: int) -> bool:
	if not _is_int(event.get(key)) or int(event[key]) < 0:
		_fail("events[%d].%s must be a nonnegative integer" % [event_index, key])
		return false
	return true


static func _validate_rule_fire(event: Dictionary, event_index: int) -> bool:
	if not event.get("rule_fire") is Array:
		_fail("events[%d].rule_fire must be an array" % event_index)
		return false
	var rows: Array = event["rule_fire"]
	for row_index in range(rows.size()):
		if not rows[row_index] is Dictionary:
			_fail("events[%d].rule_fire[%d] must be a dictionary" % [event_index, row_index])
			return false
		var row: Dictionary = rows[row_index]
		if not _is_nonempty_string(row.get("row_id")):
			_fail("events[%d].rule_fire[%d].row_id must be a nonempty string" % [event_index, row_index])
			return false
		if not _is_int(row.get("slot_index")) or int(row["slot_index"]) < -1:
			_fail("events[%d].rule_fire[%d].slot_index must be an integer >= -1" % [event_index, row_index])
			return false
		if typeof(row.get("skill_id")) != TYPE_STRING:
			_fail("events[%d].rule_fire[%d].skill_id must be a string" % [event_index, row_index])
			return false
		if not _is_nonempty_string(row.get("outcome")):
			_fail("events[%d].rule_fire[%d].outcome must be a nonempty string" % [event_index, row_index])
			return false
		if not _is_nonempty_string(row.get("reason")):
			_fail("events[%d].rule_fire[%d].reason must be a nonempty string" % [event_index, row_index])
			return false
	return true


static func _is_side_pair(event: Dictionary, sides: Dictionary, actor_side: String, target_side: String) -> bool:
	return String(sides[event["actor"]]) == actor_side and String(sides[event["target"]]) == target_side


static func _add_ref(refs_by_code: Dictionary, code: String, evidence_ref: String) -> void:
	if not refs_by_code.has(code):
		refs_by_code[code] = []
	var refs: Array = refs_by_code[code]
	if refs.size() < MAX_REFS_PER_HINT:
		refs.append(evidence_ref)


static func _is_nonempty_string(value: Variant) -> bool:
	return typeof(value) == TYPE_STRING and not String(value).is_empty()


static func _is_int(value: Variant) -> bool:
	return typeof(value) == TYPE_INT


static func _fail(message: String) -> Variant:
	push_error("CbtDefeatAnalysis.project: %s" % message)
	return null
