class_name RtTraversalRules
extends RefCounted
## Pure validators and reducer deltas for one committed authored traversal.

const Geometry = preload("res://labs/combat_rt_lab/runtime/rt_traversal_geometry.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const DeltaDef = preload("res://core/world_delta.gd")
const PHASES := ["idle", "startup", "air", "recovery"]
const INTEGER_FIELDS := ["lightness_from_x", "lightness_from_y", "lightness_to_x", "lightness_to_y",
	"lightness_from_z", "lightness_to_z",
	"lightness_start_tick", "lightness_takeoff_tick", "lightness_landing_tick",
	"lightness_recovery_end_tick", "lightness_arc_z"]


static func is_enabled(board: Variant) -> bool:
	if typeof(board) != TYPE_DICTIONARY or typeof(board.get("lightness", null)) != TYPE_DICTIONARY:
		return false
	return String(board["lightness"].get("policy", "")) == "authored_link_v1"


static func is_busy(actor: Dictionary) -> bool:
	return String(actor.get("lightness_phase", "idle")) != "idle"


static func is_airborne(actor: Dictionary) -> bool:
	return String(actor.get("lightness_phase", "idle")) == "air"


static func is_incapacitated(actor: Dictionary) -> bool:
	return bool(actor.get("lightness_pending_downed", false))


static func initialize_actor_state(actor: Dictionary) -> void:
	actor["lightness_phase"] = "idle"
	actor["lightness_link_id"] = ""
	for field: String in INTEGER_FIELDS:
		actor[field] = -1 if field.ends_with("tick") else 0
	actor["lightness_pending_downed"] = false
	actor["lightness_window_finished"] = true
	actor["hard_cc_window_pending"] = true
	actor["action_aim_x_fp"] = 0
	actor["action_aim_y_fp"] = 0
	actor["action_aim_distance_fp"] = 0


static func actor_pose(state: Dictionary, actor_id: String) -> Dictionary:
	if not state.get("actors", {}).has(actor_id):
		return {"ok": false}
	return Geometry.pose_at(state["board"], state["actors"][actor_id],
		int(state.get("spatial_tick", state.get("combat_tick", 0))))


static func link_by_id(board: Dictionary, link_id: String) -> Dictionary:
	var value: Variant = board.get("lightness", {})
	if typeof(value) != TYPE_DICTIONARY or typeof(value.get("links", null)) != TYPE_ARRAY:
		return {}
	for link: Variant in value["links"]:
		if typeof(link) != TYPE_DICTIONARY:
			return {}
		if String(link.get("id", "")) == link_id:
			return link
	return {}


static func preview_start(state: Dictionary, actor_id: String, skill: RtSkillDef,
		link_id: String) -> Dictionary:
	if not is_enabled(state.get("board", {})) or not state.get("actors", {}).has(actor_id):
		return _rejected("authored lightness is unavailable")
	var actor: Dictionary = state["actors"][actor_id]
	var tick := int(state["combat_tick"])
	if skill == null or skill.shape != "lightness_link":
		return _rejected("prepared card is not an authored lightness skill")
	if bool(actor["is_downed"]) or bool(actor.get("is_escaped", false)) or is_incapacitated(actor) \
			or bool(actor["is_moving"]) or is_busy(actor) or String(actor["action_phase"]) != "idle" \
			or tick < int(actor.get("hard_cc_until_tick", 0)) or tick < int(actor.get("root_until_tick", 0)) \
			or bool(actor.get("is_guarding", false)) or tick < int(actor.get("guard_release_until_tick", 0)):
		return _rejected("actor cannot start lightness while unavailable")
	var link := link_by_id(state["board"], link_id)
	if link.is_empty():
		return _rejected("unknown authored lightness link")
	var source := [int(actor["cell_x"]), int(actor["cell_y"])]
	if source != link["from"] or Grid.occupant_at(state["occupancy"], source) != actor_id:
		return _rejected("actor is not standing at the lightness source")
	var destination: Array = link["to"]
	if not Grid.occupant_at(state["occupancy"], destination).is_empty() \
			or not Grid.reservation_at(state["move_reservations"], destination).is_empty():
		return _rejected("lightness landing cell is occupied or reserved")
	var profile: Dictionary = skill.lightness_profile
	var tag := String(profile.get("ability_tag", ""))
	if tag.is_empty() or tag != String(link["ability_tag"]) or not actor.get("lightness_tags", []).has(tag):
		return _rejected("actor or card lacks the lightness capability")
	var span := absi(int(source[0]) - int(destination[0])) + absi(int(source[1]) - int(destination[1]))
	var delta_height := Grid.height_at(state["board"], destination) - Grid.height_at(state["board"], source)
	if span > int(profile.get("max_span", 0)) or delta_height > int(profile.get("max_rise", 0)) \
			or -delta_height > int(profile.get("max_drop", 0)):
		return _rejected("authored lightness link exceeds card capability")
	if int(actor["stats"]["qi"]) < skill.qi_cost:
		return _rejected("insufficient Qi")
	var clearance := Geometry.validate_link(state["board"], link, skill.active_ticks)
	if not bool(clearance["ok"]):
		return _rejected(String(clearance["diagnostic"]))
	var takeoff := tick + skill.startup_ticks
	var landing := takeoff + skill.active_ticks
	var recovery_end := landing + skill.recovery_ticks
	if recovery_end > 2147483647:
		return _rejected("lightness phase ticks exceed supported range")
	return {"ok": true, "diagnostic": "", "from_cell": source, "to_cell": destination.duplicate(),
		"takeoff_tick": takeoff, "landing_tick": landing, "recovery_end_tick": recovery_end,
		"qi_cost": skill.qi_cost, "link_id": link_id, "arc_z": int(link["arc_z"])}


static func start_deltas(state: Dictionary, actor_id: String, skill: RtSkillDef,
		link_id: String, request_id: String) -> Dictionary:
	var preview := preview_start(state, actor_id, skill, link_id)
	if not bool(preview["ok"]):
		return preview
	var source: Array = preview["from_cell"]
	var target: Array = preview["to_cell"]
	var tick := int(state["combat_tick"])
	var deltas: Array[WorldDelta] = [
		_delta("move_reservations", "append", Grid.occupancy_entry(target, actor_id)),
		_actor(actor_id, "lightness_phase", "startup"), _actor(actor_id, "lightness_link_id", link_id),
		_actor(actor_id, "lightness_from_x", int(source[0])), _actor(actor_id, "lightness_from_y", int(source[1])),
		_actor(actor_id, "lightness_to_x", int(target[0])), _actor(actor_id, "lightness_to_y", int(target[1])),
		_actor(actor_id, "lightness_from_z", Grid.height_at(state["board"], source) * Geometry.SUBUNITS),
		_actor(actor_id, "lightness_to_z", Grid.height_at(state["board"], target) * Geometry.SUBUNITS),
		_actor(actor_id, "lightness_start_tick", tick), _actor(actor_id, "lightness_takeoff_tick", int(preview["takeoff_tick"])),
		_actor(actor_id, "lightness_landing_tick", int(preview["landing_tick"])),
		_actor(actor_id, "lightness_recovery_end_tick", int(preview["recovery_end_tick"])),
		_actor(actor_id, "lightness_arc_z", int(preview["arc_z"])), _actor(actor_id, "lightness_pending_downed", false),
		_actor(actor_id, "lightness_window_finished", false), _actor(actor_id, "has_move_intent", false),
		_actor(actor_id, "move_wait_age", 0), _actor(actor_id, "action_shape", "lightness_link"),
		_actor(actor_id, "action_id", "lightness_%s_%d_%s" % [actor_id, tick, request_id]),
		_delta("actors.%s.stats.qi" % actor_id, "add", -skill.qi_cost),
	]
	return {"ok": true, "deltas": deltas, "event": {"kind": "lightness_started", "actor_id": actor_id,
		"link_id": link_id, "from": source, "to": target, "tick": tick,
		"takeoff_tick": int(preview["takeoff_tick"]), "landing_tick": int(preview["landing_tick"]),
		"recovery_end_tick": int(preview["recovery_end_tick"]), "qi_cost": skill.qi_cost}}


static func interrupt_startup_deltas(state: Dictionary, actor_id: String, reason: String) -> Dictionary:
	if not state.get("actors", {}).has(actor_id) or String(state["actors"][actor_id].get("lightness_phase", "")) != "startup":
		return _rejected("lightness startup is not active")
	var actor: Dictionary = state["actors"][actor_id]
	var source := [int(actor["lightness_from_x"]), int(actor["lightness_from_y"])]
	var target := [int(actor["lightness_to_x"]), int(actor["lightness_to_y"])]
	var reserved := Grid.occupancy_entry(target, actor_id)
	if Grid.occupant_at(state["occupancy"], source) != actor_id or not state["move_reservations"].has(reserved):
		return _rejected("lightness startup occupancy/reservation is corrupt; session recovery required")
	var deltas: Array[WorldDelta] = [_delta("move_reservations", "remove", reserved),
		_actor(actor_id, "lightness_phase", "idle"), _actor(actor_id, "action_id", ""),
		_actor(actor_id, "has_move_intent", false), _actor(actor_id, "move_wait_age", 0)]
	return {"ok": true, "deltas": deltas, "event": {"kind": "lightness_cancelled", "actor_id": actor_id,
		"link_id": String(actor["lightness_link_id"]), "reason": reason, "tick": int(state["combat_tick"])}}


static func advance_deltas(state: Dictionary, tick: int) -> Dictionary:
	var deltas: Array[WorldDelta] = []
	var events: Array[Dictionary] = []
	var finished: Array[String] = []
	var downed: Array[String] = []
	var ids: Array = state["actors"].keys()
	ids.sort()
	for actor_id: String in ids:
		var actor: Dictionary = state["actors"][actor_id]
		var phase := String(actor.get("lightness_phase", "idle"))
		if phase == "idle":
			continue
		var source := [int(actor["lightness_from_x"]), int(actor["lightness_from_y"])]
		var target := [int(actor["lightness_to_x"]), int(actor["lightness_to_y"])]
		var reserved := Grid.occupancy_entry(target, actor_id)
		if phase in ["startup", "air"] and (not state["move_reservations"].has(reserved)
				or not Grid.occupant_at(state["occupancy"], target).is_empty()):
			return _rejected("lightness landing reservation is corrupt; session recovery required")
		if phase == "startup":
			if tick < int(actor.get("root_until_tick", 0)) or tick < int(actor.get("hard_cc_until_tick", 0)):
				var cancelled := interrupt_startup_deltas(state, actor_id, "controlled")
				if not bool(cancelled["ok"]):
					return cancelled
				deltas.append_array(cancelled["deltas"])
				events.append(cancelled["event"])
				finished.append(actor_id)
			elif tick >= int(actor["lightness_takeoff_tick"]):
				var source_entry := Grid.occupancy_entry(source, actor_id)
				if not state["occupancy"].has(source_entry):
					return _rejected("lightness takeoff source occupancy is corrupt; session recovery required")
				deltas.append(_delta("occupancy", "remove", source_entry))
				deltas.append(_actor(actor_id, "lightness_phase", "air"))
				events.append({"kind": "lightness_takeoff", "actor_id": actor_id, "tick": tick,
					"from": source, "to": target, "link_id": String(actor["lightness_link_id"])})
		elif phase == "air" and tick >= int(actor["lightness_landing_tick"]):
			deltas.append(_delta("move_reservations", "remove", reserved))
			deltas.append(_delta("occupancy", "append", reserved))
			deltas.append(_actor(actor_id, "cell_x", int(target[0])))
			deltas.append(_actor(actor_id, "cell_y", int(target[1])))
			deltas.append(_actor(actor_id, "lightness_phase", "recovery"))
			events.append({"kind": "lightness_landed", "actor_id": actor_id, "tick": tick,
				"to": target, "link_id": String(actor["lightness_link_id"])})
			if is_incapacitated(actor):
				deltas.append(_actor(actor_id, "lightness_phase", "idle"))
				deltas.append(_actor(actor_id, "lightness_pending_downed", false))
				downed.append(actor_id)
				finished.append(actor_id)
		elif phase == "recovery" and tick >= maxi(int(actor["lightness_recovery_end_tick"]),
				int(actor.get("hard_cc_until_tick", 0))):
			deltas.append(_actor(actor_id, "lightness_phase", "idle"))
			deltas.append(_actor(actor_id, "action_id", ""))
			finished.append(actor_id)
			events.append({"kind": "lightness_finished", "actor_id": actor_id, "tick": tick})
	return {"ok": true, "deltas": deltas, "events": events, "finished_actor_ids": finished,
		"downed_actor_ids": downed, "diagnostic": ""}


static func has_airborne(state: Dictionary) -> bool:
	for actor: Dictionary in state["actors"].values():
		if is_airborne(actor):
			return true
	return false


## Self-hashed checkpoints still need semantic validation. Live entry uses the
## same invariants: a missing reservation fails rather than inventing a landing.
static func state_diagnostic(state: Dictionary) -> String:
	if not is_enabled(state.get("board", null)):
		var rule_value: Variant = state.get("ruleset", {})
		if typeof(rule_value) == TYPE_DICTIONARY and rule_value.get("lightness_policy", "none") == "authored_link_v1":
			return "lightness board is invalid or missing its policy"
		return ""
	if typeof(state.get("spatial_tick", null)) != TYPE_INT or typeof(state.get("pending_terminal_result", null)) != TYPE_STRING:
		return "lightness spatial tick or pending terminal ledger is invalid"
	if typeof(state.get("combat_tick", null)) != TYPE_INT or typeof(state.get("actors", null)) != TYPE_DICTIONARY:
		return "lightness actor or tick structure is invalid"
	if typeof(state.get("skills", null)) != TYPE_DICTIONARY:
		return "lightness skill structure is invalid"
	for skill_id: Variant in state["skills"]:
		if typeof(skill_id) != TYPE_STRING or typeof(state["skills"][skill_id]) != TYPE_DICTIONARY:
			return "lightness skill structure is invalid"
	var link_value: Variant = state["board"]["lightness"].get("links", null)
	if typeof(link_value) != TYPE_ARRAY or link_value.is_empty() or link_value.size() > 32:
		return "lightness authored link ledger is invalid"
	for link: Variant in link_value:
		if typeof(link) != TYPE_DICTIONARY or typeof(link.get("id", null)) != TYPE_STRING \
				or typeof(link.get("arc_z", null)) != TYPE_INT or typeof(link.get("ceiling_z", null)) != TYPE_INT:
			return "lightness authored link structure is invalid"
		for key: String in ["from", "to"]:
			if typeof(link.get(key, null)) != TYPE_ARRAY or link[key].size() != 2 \
					or typeof(link[key][0]) != TYPE_INT or typeof(link[key][1]) != TYPE_INT:
				return "lightness authored link endpoints are invalid"
	var tick := int(state["spatial_tick"])
	var next_tick := int(state.get("combat_tick", -1))
	if tick < 0 or tick > next_tick or next_tick - tick > 1 \
			or String(state["pending_terminal_result"]) not in ["", "player_win", "enemy_win", "defeat", "draw", "timeout", "escape", "surrender"]:
		return "lightness sampled boundary or pending terminal result is invalid"
	if typeof(state.get("occupancy", null)) != TYPE_ARRAY or typeof(state.get("move_reservations", null)) != TYPE_ARRAY:
		return "lightness occupancy/reservation ledgers are invalid"
	for entries: Array in [state["occupancy"], state["move_reservations"]]:
		for entry: Variant in entries:
			if typeof(entry) != TYPE_STRING:
				return "lightness occupancy/reservation entries must be strings"
	for actor_key: Variant in state["actors"]:
		if typeof(actor_key) != TYPE_STRING:
			return "lightness actor id must be a string"
		var actor_id: String = actor_key
		var actor_value: Variant = state["actors"][actor_id]
		if typeof(actor_value) != TYPE_DICTIONARY:
			return "lightness actor structure is invalid"
		var actor: Dictionary = actor_value
		if typeof(actor.get("stats", null)) != TYPE_DICTIONARY or typeof(actor["stats"].get("hp", null)) != TYPE_INT \
				or typeof(actor.get("deck_state", null)) != TYPE_DICTIONARY:
			return "lightness actor stats/deck structure is invalid"
		var deck: Dictionary = actor["deck_state"]
		if typeof(deck.get("in_flight", null)) != TYPE_ARRAY or typeof(deck.get("skill_by_instance", null)) != TYPE_DICTIONARY:
			return "lightness actor card ledger is invalid"
		if typeof(actor.get("lightness_phase", null)) != TYPE_STRING or actor["lightness_phase"] not in PHASES \
				or typeof(actor.get("lightness_link_id", null)) != TYPE_STRING:
			return "lightness actor phase or link id is invalid"
		for field: String in INTEGER_FIELDS:
			if typeof(actor.get(field, null)) != TYPE_INT:
				return "lightness actor integer ledger is invalid"
		for field: String in ["lightness_pending_downed", "lightness_window_finished", "hard_cc_window_pending"]:
			if typeof(actor.get(field, null)) != TYPE_BOOL:
				return "lightness actor control/window ledger is invalid"
		if is_incapacitated(actor) != (is_airborne(actor) and int(actor["stats"]["hp"]) <= 0):
			return "lightness pending downing must exactly match zero-HP airborne actor"
		if not is_busy(actor):
			var idle_instance := String(actor.get("action_card_instance_id", ""))
			var idle_skill_id := String(deck["skill_by_instance"].get(idle_instance, ""))
			if not idle_instance.is_empty() and state.get("skills", {}).get(idle_skill_id, {}).get("shape", "") == "lightness_link":
				return "idle lightness actor cannot retain a committed lightness card"
			if not bool(actor["lightness_window_finished"]):
				return "idle lightness actor has an unfinished foreground window"
			continue
		var link := link_by_id(state["board"], String(actor["lightness_link_id"]))
		var source := [int(actor["lightness_from_x"]), int(actor["lightness_from_y"])]
		var target := [int(actor["lightness_to_x"]), int(actor["lightness_to_y"])]
		if link.is_empty() or source != link["from"] or target != link["to"] \
				or int(actor["lightness_arc_z"]) != int(link["arc_z"]) \
				or Grid.height_at(state["board"], source) * Geometry.SUBUNITS != int(actor["lightness_from_z"]) \
				or Grid.height_at(state["board"], target) * Geometry.SUBUNITS != int(actor["lightness_to_z"]):
			return "lightness locked link geometry is corrupt; session recovery required"
		var start := int(actor["lightness_start_tick"])
		var takeoff := int(actor["lightness_takeoff_tick"])
		var landing := int(actor["lightness_landing_tick"])
		var recovery := int(actor["lightness_recovery_end_tick"])
		if start < 0 or takeoff - start < 1 or takeoff - start > 600 \
				or landing - takeoff < 1 or landing - takeoff > 600 \
				or recovery - landing < 1 or recovery - landing > 600 or recovery > 2147483647:
			return "lightness phase boundary ledger is invalid"
		var phase := String(actor["lightness_phase"])
		var anchor := [int(actor["cell_x"]), int(actor["cell_y"])]
		if (phase in ["startup", "air"] and anchor != source) or (phase == "recovery" and anchor != target):
			return "lightness last-ground anchor is corrupt"
		if (phase == "startup" and (tick < start or tick >= takeoff)) \
				or (phase == "air" and (tick < takeoff or tick >= landing)) \
				or (phase == "recovery" and tick < landing):
			return "lightness phase disagrees with sampled spatial boundary"
		if bool(actor["is_moving"]) or bool(actor.get("is_guarding", false)) or bool(actor.get("has_move_intent", false)) \
				or bool(actor["is_downed"]) or bool(actor.get("is_escaped", false)) or bool(actor["lightness_window_finished"]):
			return "lightness actor has conflicting committed state"
		var instance := String(actor.get("action_card_instance_id", ""))
		if instance.is_empty() or not (deck.get("in_flight", []) as Array).has(instance):
			return "lightness committed card is missing from in_flight"
		var skill_id := String(deck.get("skill_by_instance", {}).get(instance, ""))
		var skill: Dictionary = state.get("skills", {}).get(skill_id, {})
		if skill.get("shape", "") != "lightness_link" or int(skill.get("startup_ticks", -1)) != takeoff - start \
				or int(skill.get("active_ticks", -1)) != landing - takeoff or int(skill.get("recovery_ticks", -1)) != recovery - landing:
			return "lightness phase ledger differs from its consumed card"
		var own_occupancy := 0
		var own_reservations := 0
		for entry: String in state["occupancy"]:
			if entry.ends_with("=" + actor_id):
				own_occupancy += 1
		for entry: String in state["move_reservations"]:
			if entry.ends_with("=" + actor_id):
				own_reservations += 1
		if phase in ["startup", "air"]:
			if own_reservations != 1 or Grid.reservation_at(state["move_reservations"], target) != actor_id \
					or not Grid.occupant_at(state["occupancy"], target).is_empty():
				return "lightness landing reservation is corrupt; session recovery required"
		elif own_reservations != 0 or Grid.occupant_at(state["occupancy"], target) != actor_id:
			return "lightness landing occupancy conversion is corrupt"
		if (phase == "air" and own_occupancy != 0) or (phase != "air" and own_occupancy != 1) \
				or (phase == "startup" and Grid.occupant_at(state["occupancy"], source) != actor_id):
			return "lightness source occupancy phase is corrupt"
	return ""


static func _actor(actor_id: String, field: String, value: Variant) -> WorldDelta:
	return _delta("actors.%s.%s" % [actor_id, field], "set", value)


static func _delta(path: String, op: String, value: Variant) -> WorldDelta:
	return DeltaDef.from_dict({"target_path": path, "op": op, "value": value,
		"source_system": "combat_rt_lab", "reason": "M3 authored traversal"})


static func _rejected(reason: String) -> Dictionary:
	return {"ok": false, "deltas": [], "events": [], "diagnostic": reason}
