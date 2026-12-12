class_name RtCivilianRetaliationRules
extends RefCounted
## Explicit opt-in hostility only. No identity, crime, RNG or world authority.

const POLICY := "player_offensive_start_v1"
const TRIGGER := "retaliation_trigger_actor_id"
const STARTED := "retaliation_started_tick"
const CivilResponse = preload("res://labs/combat_rt_lab/runtime/rt_civil_response_rules.gd")


static func enabled(rules: Variant) -> bool:
	return rules is Dictionary and typeof(rules.get("schema_version")) == TYPE_INT \
		and rules["schema_version"] >= 16 \
		and rules.get("civilian_retaliation_policy", "none") == POLICY


static func initialize_actor(actor: Dictionary, ruleset: RtRulesetDef) -> void:
	if ruleset.civilian_retaliation_policy == POLICY and actor.has(TRIGGER):
		actor[STARTED] = -1


static func waiting(actor: Dictionary) -> bool:
	return actor.has(TRIGGER) and actor.get(STARTED, -1) == -1


static func offensive_start_deltas(state: Dictionary, event: Dictionary) -> Array[WorldDelta]:
	var deltas: Array[WorldDelta] = []
	if not enabled(state.get("ruleset")) or event.get("kind", "") != "action_started" \
			or event.get("action_kind", "attack") != "attack":
		return deltas
	var source_id := String(event.get("actor_id", ""))
	var target_id := String(event.get("target_id", ""))
	if not state["actors"].has(source_id) or not state["actors"].has(target_id):
		return deltas
	var source: Dictionary = state["actors"][source_id]
	var target: Dictionary = state["actors"][target_id]
	if source["side"] != "player" or target.get(TRIGGER, "") != source_id or not waiting(target):
		return deltas
	deltas.append(WorldDelta.from_dict({"target_path": "actors.%s.%s" % [target_id, STARTED],
		"op": "set", "value": int(state["combat_tick"]), "source_system": "combat_rt_lab",
		"reason": "authorized offensive start enables civilian retaliation"}))
	return deltas


static func state_diagnostic(state: Dictionary) -> String:
	var opted_in := enabled(state.get("ruleset"))
	var actors: Variant = state.get("actors")
	if not actors is Dictionary:
		return "civilian retaliation actor ledger is invalid" if opted_in else ""
	for actor_id: Variant in actors:
		var actor: Variant = actors[actor_id]
		if not actor is Dictionary:
			return "civilian retaliation actor is invalid" if opted_in else ""
		if not actor.has(TRIGGER) and not actor.has(STARTED):
			continue
		if not opted_in or not actor.has(TRIGGER) or not actor.has(STARTED):
			return "civilian retaliation fields lack complete ruleset opt-in"
		var trigger: Variant = actor[TRIGGER]
		var marker: Variant = actor[STARTED]
		if typeof(trigger) != TYPE_STRING or not actors.has(trigger) or trigger == actor_id \
				or not actors[trigger] is Dictionary \
				or actors[trigger].get("side", "") != "player" \
				or actor.get("side", "") != "enemy" or actor.get("control_mode", "") != "npc" \
				or typeof(marker) != TYPE_INT or marker < -1 or marker >= int(state.get("combat_tick", 0)):
			return "civilian retaliation trigger or first-start marker is invalid"
		var response_move: bool = CivilResponse.movement_task_active(state, String(actor_id)) \
			and actor.get("policy_pending_kind", "") == "move"
		if marker == -1 and (actor.get("action_phase", "idle") != "idle" \
				or (actor.get("policy_pending_kind", "") != "" and not response_move)):
			return "waiting civilian cannot carry an offensive action or scheduled NPC intent"
	return ""


static func content_diagnostic(state: Dictionary, ruleset: RtRulesetDef,
		scenario: RtScenarioDef) -> String:
	var diagnostic := state_diagnostic(state)
	if not diagnostic.is_empty():
		return diagnostic
	var actual_opt_in := ruleset.schema_version >= 16 and ruleset.civilian_retaliation_policy == POLICY
	if enabled(state.get("ruleset")) != actual_opt_in:
		return "civilian retaliation lacks loaded content opt-in"
	if not actual_opt_in:
		return ""
	var expected: Dictionary = {}
	for unit: Dictionary in scenario.units:
		expected[unit["unit_id"]] = unit
		if unit.has(TRIGGER) and not state["actors"].has(unit["unit_id"]):
			return "civilian retaliation checkpoint is missing its initial source NPC"
	for wave: Dictionary in scenario.reinforcements:
		for unit: Dictionary in wave["units"]:
			expected[unit["unit_id"]] = unit
	for id: Variant in state.get("actors", {}):
		var actor: Dictionary = state["actors"][id]
		var unit: Dictionary = expected.get(id, {})
		if actor.has(TRIGGER) != unit.has(TRIGGER) or actor.has(STARTED) != unit.has(TRIGGER):
			return "civilian retaliation marker differs from pinned scenario"
		if unit.has(TRIGGER) and (not actual_opt_in or scenario.schema_version < 18 \
				or actor[TRIGGER] != unit[TRIGGER] or actor.get("side") != unit["side"] \
				or actor.get("control_mode") != unit["control_mode"]):
			return "civilian retaliation source actor differs from pinned scenario"
	return ""
