class_name RtSnapshotCodec
extends RefCounted
## RT-11 deterministic transcript pins, canonical hashes, and step recording.

const SCHEMA_VERSION := 1
const CHECKPOINT_SCHEMA_VERSION := 1
const CHECKPOINT_PREFIX := "rtcp1:"
# The AC-22 probe observed up to 58,400 bytes in a live eight-actor fixture.
# One MiB leaves room for content growth and bounds decode.
const CHECKPOINT_MAX_RAW_BYTES := 1024 * 1024
# Prefix plus base64 ceil(CHECKPOINT_MAX_RAW_BYTES / 3) * 4.
const CHECKPOINT_MAX_ENCODED_CHARS := 1398110
const CHECKPOINT_KEYS := ["schema_version", "pins", "state", "state_hash"]
const SourceAttack = preload("res://labs/combat_rt_lab/runtime/rt_source_attack_rules.gd")
const CivilResponse = preload("res://labs/combat_rt_lab/runtime/rt_civil_response_rules.gd")
const Participation = preload("res://labs/combat_rt_lab/runtime/rt_civil_participation_rules.gd")
const Civilian = preload("res://labs/combat_rt_lab/runtime/civilian_retaliation_rules.gd")
const SupportRules = preload("res://labs/combat_rt_lab/runtime/rt_support_rules.gd")
const PassiveRules = preload("res://labs/combat_rt_lab/runtime/rt_passive_rules.gd")
const PolicyRules = preload("res://labs/combat_rt_lab/runtime/policy_rules.gd")
const ProjectileRecord = preload("res://labs/combat_rt_lab/runtime/rt_projectile_record.gd")
const Traversal = preload("res://labs/combat_rt_lab/runtime/rt_traversal_rules.gd")
const WalkCommit = preload("res://labs/combat_rt_lab/runtime/rt_walk_commit_rules.gd")
const RNG_PROTOCOL := "combat_rt_v1"
const TOP_KEYS := ["schema_version", "pins", "initial_state", "initial_state_hash", "steps",
	"final_state_hash"]
const STEP_KEYS := ["step_index", "tick_before", "commands", "policy_trace", "events",
	"diagnostics", "state_hash", "event_hash", "diagnostics_hash"]


static func begin(initial_state: Dictionary) -> Dictionary:
	var state_hash := StateHash.of(initial_state)
	if state_hash.is_empty():
		return {"ok": false, "diagnostic": "initial battle state is not canonical"}
	var pins := _pins_for(initial_state)
	if pins.is_empty():
		return {"ok": false, "diagnostic": "initial battle state is missing required replay pins"}
	return {"ok": true, "transcript": {"schema_version": SCHEMA_VERSION, "pins": pins,
		"initial_state": initial_state.duplicate(true), "initial_state_hash": state_hash,
		"steps": [], "final_state_hash": state_hash}}


static func capture_checkpoint(state: Dictionary) -> Dictionary:
	for diagnostic: String in [SupportRules.state_diagnostic(state), PassiveRules.reactions_state_diagnostic(state),
			Civilian.state_diagnostic(state), CivilResponse.state_diagnostic(state), Participation.state_diagnostic(state), _escape_actor_state_diagnostic(state)]:
		if not diagnostic.is_empty():
			return {"ok": false, "diagnostic": diagnostic}
	var walk_diagnostic := WalkCommit.state_diagnostic(state)
	if not walk_diagnostic.is_empty():
		return {"ok": false, "diagnostic": walk_diagnostic}
	var traversal_diagnostic := Traversal.state_diagnostic(state)
	if not traversal_diagnostic.is_empty():
		return {"ok": false, "diagnostic": traversal_diagnostic}
	if int(state.get("schema_version", -1)) != 1 or int(state.get("combat_tick", -1)) < 0:
		return {"ok": false, "diagnostic": "checkpoint battle state schema or tick is invalid"}
	var state_hash := StateHash.of(state)
	var pins := _pins_for(state)
	if state_hash.is_empty() or pins.is_empty():
		return {"ok": false, "diagnostic": "checkpoint state is not canonical or is missing pins"}
	return {"ok": true, "checkpoint": {"schema_version": CHECKPOINT_SCHEMA_VERSION,
		"pins": pins, "state": state.duplicate(true), "state_hash": state_hash}}


static func encode_checkpoint(checkpoint: Variant) -> String:
	if not _checkpoint_value_diagnostic(checkpoint).is_empty():
		return ""
	var packed: PackedByteArray = var_to_bytes(checkpoint)
	if packed.size() < 4 or packed.size() > CHECKPOINT_MAX_RAW_BYTES:
		return ""
	var encoded := CHECKPOINT_PREFIX + Marshalls.raw_to_base64(packed)
	return encoded if encoded.length() <= CHECKPOINT_MAX_ENCODED_CHARS else ""


## Decode and verify the checkpoint's own schema, canonical state hash, and RT pins.
## Content availability is deliberately checked by decode_checkpoint/restore_checkpoint.
static func inspect_checkpoint(serialized: String) -> Dictionary:
	if not serialized.begins_with(CHECKPOINT_PREFIX):
		return _restore_failed("unsupported checkpoint encoding")
	if serialized.length() > CHECKPOINT_MAX_ENCODED_CHARS:
		return _restore_failed("checkpoint encoded payload exceeds size limit")
	var packed: PackedByteArray = Marshalls.base64_to_raw(
		serialized.trim_prefix(CHECKPOINT_PREFIX))
	if packed.size() > CHECKPOINT_MAX_RAW_BYTES:
		return _restore_failed("checkpoint decoded payload exceeds size limit")
	if packed.size() < 4:
		return _restore_failed("checkpoint encoding is invalid")
	# Godot 4.6's bytes_to_var is the object-disallowing API. Never use
	# bytes_to_var_with_objects on checkpoint input.
	var parsed: Variant = bytes_to_var(packed)
	var diagnostic := _checkpoint_value_diagnostic(parsed)
	if not diagnostic.is_empty():
		return _restore_failed(diagnostic)
	var checkpoint: Dictionary = parsed
	var state: Dictionary = checkpoint["state"]
	return {"ok": true, "checkpoint": checkpoint.duplicate(true),
		"state": state.duplicate(true), "diagnostic": ""}


static func _checkpoint_value_diagnostic(parsed: Variant) -> String:
	if typeof(parsed) != TYPE_DICTIONARY or not _exact_keys(parsed, CHECKPOINT_KEYS):
		return "checkpoint payload keys are invalid"
	var checkpoint: Dictionary = parsed
	var state: Variant = checkpoint.get("state", null)
	if typeof(checkpoint.get("schema_version", null)) != TYPE_INT:
		return "checkpoint schema is invalid"
	if int(checkpoint["schema_version"]) != CHECKPOINT_SCHEMA_VERSION:
		return "unsupported checkpoint schema"
	if typeof(state) != TYPE_DICTIONARY \
			or typeof(checkpoint.get("pins", null)) != TYPE_DICTIONARY \
			or typeof(checkpoint.get("state_hash", null)) != TYPE_STRING:
		return "checkpoint structure is invalid"
	var state_dict: Dictionary = state
	var state_hash := StateHash.of(state_dict)
	if typeof(state_dict.get("schema_version", null)) != TYPE_INT \
			or int(state_dict["schema_version"]) != 1 \
			or typeof(state_dict.get("combat_tick", null)) != TYPE_INT \
			or int(state_dict["combat_tick"]) < 0 \
			or state_hash.is_empty() \
			or state_hash != String(checkpoint["state_hash"]):
		return "checkpoint state hash or schema is invalid"
	var expected_pins := _pins_for(state_dict)
	for diagnostic: String in [SupportRules.state_diagnostic(state_dict), PassiveRules.reactions_state_diagnostic(state_dict),
			Civilian.state_diagnostic(state_dict), Participation.state_diagnostic(state_dict), _escape_actor_state_diagnostic(state_dict)]:
		if not diagnostic.is_empty():
			return diagnostic
	if expected_pins.is_empty() or StateHash.of(expected_pins) != StateHash.of(checkpoint["pins"]):
		return "checkpoint pins do not match state/current policy version"
	return ""


static func restore_checkpoint(checkpoint: Variant, current_content: Dictionary) -> Dictionary:
	if typeof(checkpoint) != TYPE_DICTIONARY or not _exact_keys(checkpoint, CHECKPOINT_KEYS):
		return _restore_failed("checkpoint keys are invalid")
	if int(checkpoint.get("schema_version", -1)) != CHECKPOINT_SCHEMA_VERSION:
		return _restore_failed("unsupported checkpoint schema")
	var state: Variant = checkpoint.get("state")
	if typeof(state) != TYPE_DICTIONARY or StateHash.of(state).is_empty():
		return _restore_failed("checkpoint state is invalid")
	if int(state.get("schema_version", -1)) != 1 or int(state.get("combat_tick", -1)) < 0:
		return _restore_failed("unsupported battle state schema or tick")
	var expected_pins := _pins_for(state)
	if expected_pins.is_empty() or StateHash.of(expected_pins) != StateHash.of(checkpoint.get("pins", {})):
		return _restore_failed("checkpoint pins do not match state/current policy version")
	if StateHash.of(state) != String(checkpoint.get("state_hash", "")):
		return _restore_failed("checkpoint state hash mismatch")
	var content_result := _validate_content_pins(state, current_content)
	if not content_result["ok"]:
		return _restore_failed(String(content_result["diagnostic"]))
	return {"ok": true, "state": state.duplicate(true), "diagnostic": ""}


static func decode_checkpoint(serialized: String, current_content: Dictionary) -> Dictionary:
	var inspected := inspect_checkpoint(serialized)
	if not bool(inspected.get("ok", false)):
		return _restore_failed(String(inspected.get("diagnostic", "checkpoint inspection failed")))
	return restore_checkpoint(inspected["checkpoint"], current_content)


static func _validate_content_pins(state: Dictionary, content: Dictionary) -> Dictionary:
	if String(content.get("content_hash", "")) != String(state.get("content_hash", "")):
		return {"ok": false, "diagnostic": "checkpoint content hash does not match loaded bundle"}
	var ruleset_id := String(state.get("ruleset_id", ""))
	var scenario_id := String(state.get("scenario_id", ""))
	if not content.get("rulesets", {}).has(ruleset_id) or not content.get("scenarios", {}).has(scenario_id):
		return {"ok": false, "diagnostic": "checkpoint ruleset or scenario is unavailable"}
	var ruleset: RtRulesetDef = content["rulesets"][ruleset_id]
	var scenario: RtScenarioDef = content["scenarios"][scenario_id]
	var escape_diagnostic := _escape_actor_state_diagnostic(state)
	if not escape_diagnostic.is_empty():
		return {"ok": false, "diagnostic": escape_diagnostic}
	if scenario.escape_actor_id.is_empty():
		if state.has("escape_actor_id"):
			return {"ok": false, "diagnostic": "checkpoint escape actor lacks loaded scenario opt-in"}
	elif state.get("escape_actor_id") != scenario.escape_actor_id:
		return {"ok": false, "diagnostic": "checkpoint escape actor differs from loaded scenario"}
	var lightness_enabled := ruleset.lightness_policy == "authored_link_v1"
	if ruleset.version != int(state.get("ruleset_version", -1)) \
			or scenario.ruleset_id != ruleset_id:
		return {"ok": false, "diagnostic": "checkpoint ruleset/scenario pins do not match loaded bundle"}
	if ruleset.schema_version < 12:
		# Loaded content is the authority for opt-in. Forging a complete embedded
		# schema12 ruleset must not turn a historical ID into a midpoint consumer.
		var embedded_rules: Variant = state.get("ruleset", null)
		var embedded_board: Variant = state.get("board", null)
		if (typeof(embedded_rules) == TYPE_DICTIONARY and embedded_rules.has("movement_commit_policy")) \
				or (typeof(embedded_board) == TYPE_DICTIONARY and embedded_board.has("movement_commit_policy")):
			return {"ok": false, "diagnostic": "checkpoint movement commit policy lacks loaded content opt-in"}
		if typeof(state.get("actors", null)) == TYPE_DICTIONARY:
			for actor: Variant in state["actors"].values():
				if typeof(actor) == TYPE_DICTIONARY and (actor.has("move_commit_tick") or actor.has("move_committed")):
					return {"ok": false, "diagnostic": "checkpoint midpoint fields lack loaded content opt-in"}
	var source_attack_diagnostic := SourceAttack.content_diagnostic(state, ruleset, scenario)
	if not source_attack_diagnostic.is_empty():
		return {"ok": false, "diagnostic": source_attack_diagnostic}
	var participation_diagnostic := Participation.content_diagnostic(state, ruleset, scenario)
	if not participation_diagnostic.is_empty():
		return {"ok": false, "diagnostic": participation_diagnostic}
	var response_diagnostic := CivilResponse.content_diagnostic(state, ruleset, scenario)
	if not response_diagnostic.is_empty():
		return {"ok": false, "diagnostic": response_diagnostic}
	var civilian_diagnostic := Civilian.content_diagnostic(state, ruleset, scenario)
	if not civilian_diagnostic.is_empty():
		return {"ok": false, "diagnostic": civilian_diagnostic}
	for diagnostic: String in [SupportRules.content_diagnostic(state, ruleset, scenario, content["skills"]),
			PassiveRules.reactions_content_diagnostic(state, ruleset, scenario)]:
		if not diagnostic.is_empty():
			return {"ok": false, "diagnostic": diagnostic}
	var rich_policy := ruleset.schema_version >= 14 and (ruleset.support_policy == "self_shield_v1" \
		or ruleset.passive_reaction_policy == "ordered_sources_v1")
	var positive_timing := ruleset.schema_version >= 15 \
		and ruleset.action_speed_policy == "source_ratio_cumulative_positive_v2"
	var embedded_timing_rules: Variant = state.get("ruleset", null)
	if typeof(embedded_timing_rules) == TYPE_DICTIONARY \
			and embedded_timing_rules.get("action_speed_policy", "none") == "source_ratio_cumulative_positive_v2" \
			and not positive_timing:
		return {"ok": false, "diagnostic": "positive action timing lacks loaded content opt-in"}
	if (rich_policy or positive_timing) and StateHash.of(state.get("ruleset", null)) != StateHash.of(ruleset.to_dict()):
		return {"ok": false, "diagnostic": "rich build checkpoint ruleset differs from pinned content"}
	if rich_policy or positive_timing or (ruleset.schema_version >= 13 and ruleset.enabled_effect_kinds.has(SourceAttack.EFFECT_KIND)):
		for kind: String in ["skills", "decks"]:
			var expected_definitions: Dictionary = {}
			for definition_id: String in content[kind]:
				expected_definitions[definition_id] = content[kind][definition_id].to_dict()
			if StateHash.of(state.get(kind, null)) != StateHash.of(expected_definitions):
				return {"ok": false, "diagnostic": "source attack checkpoint definitions differ from pinned content"}
	var walk_diagnostic := WalkCommit.state_diagnostic(state)
	if not walk_diagnostic.is_empty():
		return {"ok": false, "diagnostic": walk_diagnostic}
	if ruleset.schema_version >= 12:
		var walk_content_diagnostic := _walk_content_diagnostic(state, ruleset, scenario)
		if not walk_content_diagnostic.is_empty():
			return {"ok": false, "diagnostic": walk_content_diagnostic}
	# M3 semantic types must be checked before the shared elevation block reads
	# typed actors. Self-hashed input is still untrusted checkpoint data.
	if lightness_enabled:
		var traversal_diagnostic := Traversal.state_diagnostic(state)
		if not traversal_diagnostic.is_empty():
			return {"ok": false, "diagnostic": traversal_diagnostic}
	var role_diagnostic := _npc_role_content_diagnostic(state, scenario)
	if not role_diagnostic.is_empty():
		return {"ok": false, "diagnostic": role_diagnostic}
	if ruleset.movement_policy == "terrain_stairs_v1":
		var expected_elevation: Dictionary = scenario.elevation.duplicate(true)
		expected_elevation["policy"] = "h0_h1_stairs_v1"
		var board_value: Variant = state.get("board", null)
		if typeof(board_value) != TYPE_DICTIONARY:
			return {"ok": false, "diagnostic": "checkpoint elevation board is invalid"}
		var elevation_value: Variant = board_value.get("elevation", null)
		if typeof(elevation_value) != TYPE_DICTIONARY \
				or StateHash.of(elevation_value) != StateHash.of(expected_elevation):
			return {"ok": false, "diagnostic": "checkpoint elevation differs from pinned scenario"}
		if typeof(state.get("projectiles", null)) != TYPE_ARRAY:
			return {"ok": false, "diagnostic": "checkpoint height projectile ledger is invalid"}
		for encoded: Variant in state["projectiles"]:
			if typeof(encoded) != TYPE_STRING or ProjectileRecord.decode(String(encoded), true, lightness_enabled).is_empty():
				return {"ok": false, "diagnostic": "checkpoint height projectile record is invalid"}
		for actor: Dictionary in state["actors"].values():
			if typeof(actor.get("action_step_contact", null)) != TYPE_BOOL \
					or typeof(actor.get("action_aim_z", null)) != TYPE_INT \
					or (not lightness_enabled and int(actor["action_aim_z"]) not in [0, 96, 224]) \
					or (lightness_enabled and (int(actor["action_aim_z"]) < 0 or int(actor["action_aim_z"]) > 1000000)) \
					or typeof(actor.get("action_aim_distance", null)) != TYPE_INT \
					or int(actor["action_aim_distance"]) < 0 or int(actor["action_aim_distance"]) > 4096:
				return {"ok": false, "diagnostic": "checkpoint height action pins are invalid"}
	if lightness_enabled:
		var expected_lightness := {"policy": "authored_link_v1", "links": scenario.lightness_links.duplicate(true)}
		var board: Dictionary = state.get("board", {})
		if StateHash.of(board.get("lightness", null)) != StateHash.of(expected_lightness) \
				or StateHash.of(board.get("terrain", null)) != StateHash.of(scenario.terrain) \
				or int(board.get("width", -1)) != scenario.width or int(board.get("height", -1)) != scenario.height \
				or StateHash.of(state.get("ruleset", null)) != StateHash.of(ruleset.to_dict()):
			return {"ok": false, "diagnostic": "checkpoint lightness geometry/ruleset differs from pinned content"}
		var expected_skills: Dictionary = {}
		for skill_id: String in content["skills"]:
			expected_skills[skill_id] = content["skills"][skill_id].to_dict()
		if StateHash.of(state.get("skills", null)) != StateHash.of(expected_skills):
			return {"ok": false, "diagnostic": "checkpoint lightness skills differ from pinned content"}
		var expected_units: Dictionary = {}
		for unit: Dictionary in scenario.units:
			expected_units[String(unit["unit_id"])] = unit
		for wave: Dictionary in scenario.reinforcements:
			for unit: Dictionary in wave["units"]:
				expected_units[String(unit["unit_id"])] = unit
		for actor_id: String in state.get("actors", {}):
			var actor: Dictionary = state["actors"][actor_id]
			if not expected_units.has(actor_id) \
					or StateHash.of(actor.get("lightness_tags", null)) != StateHash.of(expected_units[actor_id]["lightness_tags"]):
				return {"ok": false, "diagnostic": "checkpoint lightness capabilities differ from pinned source unit"}
			for field: String in ["action_aim_x_fp", "action_aim_y_fp", "action_aim_distance_fp"]:
				if typeof(actor.get(field, null)) != TYPE_INT or int(actor[field]) < 0 or int(actor[field]) > 524288:
					return {"ok": false, "diagnostic": "checkpoint lightness fixed-point aim pins are invalid"}
	return {"ok": true, "diagnostic": ""}


static func _escape_actor_state_diagnostic(state: Dictionary) -> String:
	if not state.has("escape_actor_id"):
		return ""
	var id: Variant = state["escape_actor_id"]
	var actors: Variant = state.get("actors")
	if typeof(id) != TYPE_STRING or id.is_empty() or not actors is Dictionary \
			or not actors.get(id) is Dictionary or actors[id].get("side") != "player":
		return "checkpoint escape actor must name a player-side actor"
	return ""


static func _walk_content_diagnostic(state: Dictionary, ruleset: RtRulesetDef,
		scenario: RtScenarioDef) -> String:
	# The whole board determines permission, locked costs and body height. A
	# self-hashed snapshot cannot reinterpret any of them under the same pins.
	var expected := {"width": scenario.width, "height": scenario.height,
		"terrain": scenario.terrain.duplicate(), "movement_commit_policy": ruleset.movement_commit_policy}
	if scenario.schema_version >= 3:
		expected["tile_metadata"] = scenario.tile_metadata.duplicate(true)
	if scenario.schema_version >= 10:
		expected["navigation_policy"] = scenario.navigation_policy
	if ruleset.movement_policy != "fixed":
		expected["movement_timing"] = {"policy": ruleset.movement_policy,
			"base_ticks": ruleset.move_ticks_per_cell, "minimum_ticks": ruleset.minimum_walk_ticks}
	if ruleset.movement_policy == "terrain_stairs_v1":
		expected["elevation"] = scenario.elevation.duplicate(true)
		expected["elevation"]["policy"] = "h0_h1_stairs_v1"
	if ruleset.lightness_policy == "authored_link_v1":
		expected["lightness"] = {"policy": "authored_link_v1", "links": scenario.lightness_links.duplicate(true)}
	if StateHash.of(state.get("board", null)) != StateHash.of(expected) \
			or StateHash.of(state.get("ruleset", null)) != StateHash.of(ruleset.to_dict()) \
			or typeof(state.get("move_ticks_per_cell", null)) != TYPE_INT \
			or int(state["move_ticks_per_cell"]) != ruleset.move_ticks_per_cell:
		return "checkpoint walk geometry/ruleset differs from pinned content"
	return ""


static func _npc_role_content_diagnostic(state: Dictionary, scenario: RtScenarioDef) -> String:
	var expected_units: Dictionary = {}
	for unit: Dictionary in scenario.units:
		expected_units[String(unit["unit_id"])] = unit
	for wave: Dictionary in scenario.reinforcements:
		for unit: Dictionary in wave["units"]:
			expected_units[String(unit["unit_id"])] = unit
	var actor_values: Variant = state.get("actors", null)
	if typeof(actor_values) != TYPE_DICTIONARY:
		return "checkpoint NPC role actor ledger is invalid"
	for actor_id: Variant in actor_values:
		var actor: Variant = actor_values[actor_id]
		if typeof(actor) != TYPE_DICTIONARY:
			return "checkpoint NPC role actor is invalid"
		var expected_unit: Dictionary = expected_units.get(String(actor_id), {})
		if not actor.has("npc_role_profile") and not expected_unit.has("npc_role_profile"):
			continue
		if not actor.has("npc_role_profile") or not expected_unit.has("npc_role_profile") \
				or typeof(actor["npc_role_profile"]) != TYPE_DICTIONARY \
				or StateHash.of(actor["npc_role_profile"]) != StateHash.of(expected_unit["npc_role_profile"]):
			return "checkpoint NPC role profile differs from pinned source unit"
		# Legal mode commands cannot convert an NPC into a player-controlled
		# actor. A self-hashed checkpoint cannot bypass the role dispatch gate.
		if typeof(actor.get("control_mode", null)) != TYPE_STRING or actor["control_mode"] != "npc":
			return "checkpoint NPC role control mode differs from pinned source unit"
		if typeof(actor.get("side", null)) != TYPE_STRING or actor["side"] != expected_unit["side"]:
			return "checkpoint NPC role side differs from pinned source unit"
		# Enemy posts cannot legally receive companion orders. Pin the empty
		# initialization so an order forged before role dispatch cannot freeze
		# or redirect the post. Player-side NPC companion orders remain valid.
		if expected_unit["side"] == "enemy":
			if typeof(actor.get("party_order_kind", null)) != TYPE_STRING \
					or not String(actor["party_order_kind"]).is_empty() \
					or typeof(actor.get("party_order_target_id", null)) != TYPE_STRING \
					or not String(actor["party_order_target_id"]).is_empty() \
					or typeof(actor.get("party_order_cell_x", null)) != TYPE_INT \
					or int(actor["party_order_cell_x"]) != -1 \
					or typeof(actor.get("party_order_cell_y", null)) != TYPE_INT \
					or int(actor["party_order_cell_y"]) != -1:
				return "checkpoint NPC role enemy party order is not legally empty"
	return ""


static func _restore_failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "state": {}, "diagnostic": diagnostic}


static func append_step(transcript: Dictionary, pre_step_state: Dictionary, commands: Array,
		result: Dictionary) -> Dictionary:
	if not _exact_keys(transcript, TOP_KEYS) or typeof(transcript.get("steps", null)) != TYPE_ARRAY:
		return {"ok": false, "diagnostic": "replay transcript structure is invalid"}
	if not result.get("ok", false) or typeof(result.get("state", null)) != TYPE_DICTIONARY:
		return {"ok": false, "diagnostic": "cannot record a failed battle step"}
	var state_hash := StateHash.of(result["state"])
	var events: Array = result.get("events", [])
	var diagnostics: Array = result.get("diagnostics", [])
	var event_hash := StateHash.of(events)
	var diagnostics_hash := StateHash.of(diagnostics)
	if state_hash.is_empty() or event_hash.is_empty() or diagnostics_hash.is_empty():
		return {"ok": false, "diagnostic": "step result contains non-canonical replay data"}
	for command in commands:
		if typeof(command) != TYPE_DICTIONARY:
			return {"ok": false, "diagnostic": "delivered command batch contains a non-object"}
	var trace: Dictionary = result.get("policy_trace", {"evaluation_deltas": [], "policy_commands": []})
	if typeof(trace) != TYPE_DICTIONARY or StateHash.of(trace).is_empty():
		return {"ok": false, "diagnostic": "policy trace is not canonical"}
	var updated := transcript.duplicate(true)
	var steps: Array = updated["steps"]
	steps.append({"step_index": steps.size(), "tick_before": int(pre_step_state["combat_tick"]),
		"commands": commands.duplicate(true), "policy_trace": trace.duplicate(true),
		"events": events.duplicate(true), "diagnostics": diagnostics.duplicate(true),
		"state_hash": state_hash, "event_hash": event_hash, "diagnostics_hash": diagnostics_hash})
	updated["steps"] = steps
	updated["final_state_hash"] = state_hash
	return {"ok": true, "transcript": updated}


static func validate(transcript: Variant) -> Dictionary:
	if typeof(transcript) != TYPE_DICTIONARY or not _exact_keys(transcript, TOP_KEYS):
		return {"ok": false, "diagnostic": "replay transcript keys are invalid"}
	if int(transcript.get("schema_version", -1)) != SCHEMA_VERSION:
		return {"ok": false, "diagnostic": "unsupported replay transcript schema"}
	if typeof(transcript.get("initial_state", null)) != TYPE_DICTIONARY \
			or typeof(transcript.get("steps", null)) != TYPE_ARRAY:
		return {"ok": false, "diagnostic": "replay initial state or steps are invalid"}
	var initial_state: Dictionary = transcript["initial_state"]
	var initial_hash := StateHash.of(initial_state)
	if initial_hash.is_empty() or initial_hash != String(transcript["initial_state_hash"]):
		return {"ok": false, "diagnostic": "replay initial state hash mismatch"}
	var expected_pins := _pins_for(initial_state)
	if expected_pins.is_empty() or StateHash.of(expected_pins) != StateHash.of(transcript["pins"]):
		return {"ok": false, "diagnostic": "replay pins do not match initial state/current policy version"}
	if typeof(transcript.get("final_state_hash", null)) != TYPE_STRING:
		return {"ok": false, "diagnostic": "replay final state hash is invalid"}
	for index in transcript["steps"].size():
		var step: Variant = transcript["steps"][index]
		if typeof(step) != TYPE_DICTIONARY or not _exact_keys(step, STEP_KEYS) \
				or int(step.get("step_index", -1)) != index \
				or typeof(step.get("commands", null)) != TYPE_ARRAY \
				or typeof(step.get("policy_trace", null)) != TYPE_DICTIONARY \
				or typeof(step.get("events", null)) != TYPE_ARRAY \
				or typeof(step.get("diagnostics", null)) != TYPE_ARRAY:
			return {"ok": false, "diagnostic": "replay step %d is malformed" % index}
	return {"ok": true, "diagnostic": ""}


static func _pins_for(state: Dictionary) -> Dictionary:
	for key in ["ruleset_id", "ruleset_version", "content_hash", "battle_id", "scenario_id", "actors"]:
		if not state.has(key):
			return {}
	if typeof(state["actors"]) != TYPE_DICTIONARY or (state["actors"] as Dictionary).is_empty():
		return {}
	var actor_ids: Array = state["actors"].keys()
	actor_ids.sort()
	var streams: Dictionary = {}
	var has_effect_stream := false
	var has_hit_stream := false
	for actor_id_value in actor_ids:
		var actor_id := String(actor_id_value)
		var actor_value: Variant = state["actors"][actor_id]
		if typeof(actor_value) != TYPE_DICTIONARY:
			return {}
		var actor: Dictionary = actor_value
		if typeof(actor.get("deck_rng_seed", null)) != TYPE_STRING \
				or typeof(actor.get("deck_rng_cursor", null)) != TYPE_STRING:
			return {}
		var has_effect_seed := actor.has("effect_rng_seed")
		var has_effect_cursor := actor.has("effect_rng_cursor")
		if has_effect_seed != has_effect_cursor:
			return {}
		var has_hit_seed := actor.has("hit_rng_seed")
		var has_hit_cursor := actor.has("hit_rng_cursor")
		if has_hit_seed != has_hit_cursor:
			return {}
		if has_hit_seed and (typeof(actor["hit_rng_seed"]) != TYPE_STRING \
				or typeof(actor["hit_rng_cursor"]) != TYPE_STRING):
			return {}
		if has_effect_seed:
			if typeof(actor["effect_rng_seed"]) != TYPE_STRING \
					or typeof(actor["effect_rng_cursor"]) != TYPE_STRING:
				return {}
			has_effect_stream = true
		if has_hit_seed:
			has_hit_stream = true
		var actor_streams := {"deck": {"seed": actor["deck_rng_seed"],
			"cursor": actor["deck_rng_cursor"]}}
		if has_effect_seed:
			actor_streams["effects"] = {"seed": actor["effect_rng_seed"],
				"cursor": actor["effect_rng_cursor"]}
		if has_hit_seed:
			actor_streams["hit_chance"] = {"seed": actor["hit_rng_seed"],
				"cursor": actor["hit_rng_cursor"]}
		if has_effect_seed or has_hit_seed:
			streams[actor_id] = actor_streams
		else:
			# Preserve the pin shape for pre-effect-stream RT-18 checkpoints.
			streams[actor_id] = {"seed": actor["deck_rng_seed"], "cursor": actor["deck_rng_cursor"]}
	return {"state_schema_version": int(state.get("schema_version", -1)),
		"ruleset_id": String(state["ruleset_id"]), "ruleset_version": int(state["ruleset_version"]),
		"content_hash": String(state["content_hash"]), "battle_id": String(state["battle_id"]),
		"scenario_id": String(state["scenario_id"]), "state_hash_protocol": "StateHash.sha256.v1",
		"rng_protocol": RNG_PROTOCOL + ("+actor_effects_v1" if has_effect_stream else "") \
			+ ("+actor_hit_chance_v1" if has_hit_stream else ""),
		"policy_version": PolicyRules.version_for_state(state),
		"actor_rng_streams": streams}


static func _exact_keys(value: Dictionary, expected: Array) -> bool:
	if value.size() != expected.size():
		return false
	for key in expected:
		if not value.has(key):
			return false
	return true
