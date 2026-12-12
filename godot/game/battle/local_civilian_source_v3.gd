class_name JianghuLocalCivilianSourceV3
extends RefCounted
## Four actual bodies, one source plane. This producer never changes the world.
const SOURCE_ADMISSION_ID := "local_civilian_source_v3"
const MAPPING_VERSION := 1
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/local_civilian_v2"
const RULESET_ID := "rt.ruleset.local_civilian_v3"
const SCENARIO_ID := "rt.scenario.local_civilian_v3"
const ENCOUNTER_ID := "encounter.qinghe.local_civilian_response_v1"
const REPORTER_ID := "npc.qinghe.lin_wan"
const OFFICER_ID := "npc.qinghe.lu_qing"
const Presence = preload("res://labs/skeleton_lab/life/qinghe_resident_presence.gd")
const DUTY_POLICY := "scheduled_work_patrol_commute_v1"
const World = preload("res://labs/skeleton_lab/game_state.gd")
const BaseSource = preload("res://game/battle/local_civilian_source_v2.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Jobs = preload("res://labs/skeleton_lab/life/qinghe_civil_response_jobs.gd")
const Catalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Ruleset = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Skill = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")


static func project_source(origin_world: Dictionary, town_geometry: Dictionary,
		scene_binding: Dictionary) -> Dictionary:
	if not World.is_valid(origin_world): return _failed("response requires a valid actual world")
	var town: Dictionary = origin_world.get("qinghe_town", {})
	if town.get("schema_version") not in [4, 5] or not town.get("response_jobs") is Dictionary \
			or Jobs.has_unfinished(town["response_jobs"]):
		return _failed("response requires explicitly enabled Town4 without an unfinished response")
	if scene_binding.get("site_id") != "street" or scene_binding.get("floor_id") != "exterior" \
			or scene_binding.get("target_id") in [REPORTER_ID, OFFICER_ID]:
		return _failed("this response producer requires a distinct outdoor victim")
	var base := BaseSource.project_source(origin_world, town_geometry, scene_binding)
	if not base.get("ok", false): return base
	var snapshot: Dictionary = base["setup_snapshot"].duplicate(true)
	if snapshot["resident_pose_authority"] != "canonical_life_projection_v1":
		return _failed("response cannot use an authored fallback resident pose")
	var geometry: Dictionary = snapshot["geometry_projection"]
	var source_rows := {}
	for row: Dictionary in town["life"]["residents"]:
		if Presence.resident_present(town["life"], String(row["id"])): source_rows[row["id"]] = row
	var participant_map := {"player": "player", "resident": scene_binding["target_id"],
		"reporter": REPORTER_ID, "officer": OFFICER_ID}
	var roster := {}
	var projections := {"resident": base}
	for role: String in ["resident", "reporter", "officer"]:
		var id: String = participant_map[role]
		if not source_rows.has(id): return _failed("actual response person is absent from canonical life")
		if role in ["reporter", "officer"] and not Presence.resident_available(town["life"], id):
			return _failed("actual response participant is not available for duty")
		var row: Dictionary = source_rows[id]
		if row["site_id"] != "street" or row["floor_id"] != "exterior" \
				or not _inside(row["cell"], geometry):
			return _failed("actual response participant lies outside the admitted source plane/window")
		if role != "resident":
			var binding := scene_binding.duplicate(true)
			binding["target_id"] = id
			var projected := BaseSource.project_source(origin_world, town_geometry, binding)
			if not projected.get("ok", false): return projected
			projections[role] = projected
		var source_snapshot: Dictionary = projections[role]["setup_snapshot"]
		roster[role] = {"id": id, "life": row.duplicate(true),
			"npc_source": source_snapshot["npc_source"].duplicate(true),
			"npc_loadout": source_snapshot["npc_loadout"].duplicate(true),
			"combat_profile": source_snapshot["resident_combat_profile"].duplicate(true),
			"source_setup_hash": projections[role]["setup_hash"]}
		geometry["starts"][role] = {"source_cell": row["cell"].duplicate(),
			"cell": _local(row["cell"], geometry)}
	if not _on_duty(source_rows[OFFICER_ID], int(town["life"]["minute_of_day"])):
		return _failed("actual Lu commitment is not an eligible authored duty or commute")
	# Do not silently ignore another real body or turn it into fictitious terrain.
	# A larger roster producer can replace this explicit first-case admission gate.
	for id: String in source_rows:
		var row: Dictionary = source_rows[id]
		if id not in participant_map.values() and row["site_id"] == "street" \
				and row["floor_id"] == "exterior" and _inside(row["cell"], geometry):
			return _failed("an additional actual resident occupies this first response window")
	var occupied := {}
	for role: String in participant_map:
		var key: String = str(geometry["starts"][role]["cell"])
		if occupied.has(key): return _failed("actual response starts overlap")
		occupied[key] = true
	var content: Dictionary = base["content"].duplicate()
	var rule_raw: Dictionary = content["rulesets"][BaseSource.RULESET_ID].to_dict()
	rule_raw["schema_version"] = 18
	rule_raw["id"] = RULESET_ID
	rule_raw["civil_response_policy"] = "physical_report_v1"
	var ruleset: RtRulesetDef = Ruleset.from_dict(rule_raw)
	if ruleset == null: return _failed("response ruleset18 could not be parsed")
	content["rulesets"] = {RULESET_ID: ruleset}
	var skills := {}
	for id: String in base["content"]["skills"]:
		var parsed: RtSkillDef = Skill.from_dict(base["content"]["skills"][id].to_dict(), ruleset)
		if parsed == null: return _failed("actual resolved skill cannot execute in response rules")
		skills[id] = parsed
	var decks := {}
	for role: String in projections:
		for id: String in projections[role]["content"]["decks"]:
			var raw: Dictionary = projections[role]["content"]["decks"][id].to_dict()
			raw["ruleset_id"] = RULESET_ID
			var parsed: RtDeckDef = Deck.from_dict(raw, content["rulesets"], skills)
			if parsed == null: return _failed("actual participant deck cannot execute in response rules")
			if decks.has(id) and decks[id].to_dict() != parsed.to_dict():
				return _failed("actual participant decks collide")
			decks[id] = parsed
	var scenario: Dictionary = snapshot["scenario"].duplicate(true)
	scenario["schema_version"] = 19
	scenario["id"] = SCENARIO_ID
	scenario["ruleset_id"] = RULESET_ID
	var units: Array = [scenario["units"][0].duplicate(true)]
	for role: String in ["resident", "reporter", "officer"]:
		var unit: Dictionary = projections[role]["setup_snapshot"]["scenario"]["units"][1].duplicate(true)
		unit["unit_id"] = role
		unit["cell"] = geometry["starts"][role]["cell"].duplicate()
		if unit.has("npc_role_profile"):
			unit["npc_role_profile"]["home_cell"] = unit["cell"].duplicate()
			unit["npc_role_profile"]["allowed_cells"] = _reachable(geometry["terrain"], unit["cell"])
		if _reachable(geometry["terrain"], unit["cell"]).find(geometry["starts"]["player"]["cell"]) < 0:
			return _failed("response participant has no connected legal route inside the source window")
		units.append(unit)
	scenario["units"] = units
	scenario["civil_response_plan"] = {"schema_version": 1, "player_actor_id": "player",
		"primary_target_actor_id": "resident", "reporter_actor_id": "reporter", "officer_actor_id": "officer",
		"sight_range_cells": 6, "report_ticks": 30, "engage_range_cells": 1}
	var parsed_scenario: RtScenarioDef = Scenario.from_dict(scenario, content["rulesets"], decks)
	if parsed_scenario == null: return _failed("actual four-body response scenario19 failed validation")
	content["skills"] = skills
	content["decks"] = decks
	content["scenarios"] = {SCENARIO_ID: parsed_scenario}
	snapshot["source_admission_id"] = SOURCE_ADMISSION_ID
	snapshot["participant_map"] = participant_map
	snapshot["response_participants"] = roster
	snapshot["response_duty"] = {"policy": DUTY_POLICY, "minute_of_day": town["life"]["minute_of_day"],
		"officer_life_hash": StateHash.of(source_rows[OFFICER_ID])}
	snapshot["scenario"] = parsed_scenario.to_dict()
	snapshot["resolved_skills"] = _definitions(skills)
	snapshot["player_deck"] = decks[snapshot["player_deck"]["id"]].to_dict()
	var serialized := {"protocol": "local_civilian_materialized_v3", "base_setup_hash": base["setup_hash"],
		"response_participants": roster, "response_duty": snapshot["response_duty"],
		"authorized_exits": snapshot["authorized_exits"]}
	for kind: String in ["rulesets", "skills", "decks", "scenarios"]:
		serialized[kind] = _definitions(content[kind])
	content["content_hash"] = StateHash.of(serialized)
	snapshot["materialized_content_hash"] = content["content_hash"]
	return {"ok": true, "setup_snapshot": snapshot, "setup_hash": StateHash.of(snapshot),
		"content": content, "diagnostic": ""}


static func content_for_setup(world: Dictionary, geometry: Dictionary, binding: Dictionary, frozen: Dictionary) -> Dictionary:
	var projected := project_source(world, geometry, binding)
	if projected.get("ok", false) and projected["setup_snapshot"] != frozen:
		return _failed("response frozen setup differs from independently rebuilt actual source")
	return projected


static func build_opening(world: Dictionary, geometry: Dictionary, binding: Dictionary,
		frozen: Dictionary, battle_id: String, seed: int) -> Dictionary:
	if seed < 0 or seed > 2147483647: return _failed("response seed is not host-allocated bounded data")
	var prepared := content_for_setup(world, geometry, binding, frozen)
	if not prepared.get("ok", false): return prepared
	var state: Variant = Factory.begin(prepared["content"], SCENARIO_ID, battle_id, seed)
	if not state is Dictionary: return _failed("response opening factory refused actual source")
	var captured := Codec.capture_checkpoint(state)
	if not captured.get("ok", false): return captured
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	var decoded := Codec.decode_checkpoint(payload, prepared["content"])
	if not decoded.get("ok", false) or decoded["state"] != state:
		return _failed("response opening cannot round-trip actual content")
	return {"ok": true, "state": state, "checkpoint_payload": payload,
		"setup_hash": prepared["setup_hash"], "diagnostic": ""}


static func _on_duty(row: Dictionary, minute: int) -> bool:
	if row["goal_activity"] not in ["work", "patrol"] \
			or row["activity"] not in ["work", "patrol", "travel", "waiting"]: return false
	for shift: Dictionary in Catalog.profile(OFFICER_ID)["schedule"]:
		if minute >= int(shift["start"]) and minute < int(shift["end"]) \
				and shift["activity"] in ["work", "patrol"]:
			return row["goal_activity"] == shift["activity"]
	return false


static func _inside(cell: Array, geometry: Dictionary) -> bool:
	var local := _local(cell, geometry)
	return local[0] >= 0 and local[1] >= 0 and local[0] < geometry["width"] and local[1] < geometry["height"]


static func _local(cell: Array, geometry: Dictionary) -> Array:
	return [int(cell[0]) - int(geometry["origin"][0]), int(cell[1]) - int(geometry["origin"][1])]


static func _reachable(rows: Array, start: Array) -> Array:
	var queue: Array = [start.duplicate()]
	var seen := {str(start): true}
	var cursor := 0
	while cursor < queue.size():
		var cell: Array = queue[cursor]
		cursor += 1
		for delta: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]:
			var next := [int(cell[0]) + int(delta[0]), int(cell[1]) + int(delta[1])]
			if next[0] < 0 or next[1] < 0 or next[1] >= rows.size() or next[0] >= String(rows[0]).length() \
					or String(rows[next[1]]).substr(next[0], 1) == "#" or seen.has(str(next)): continue
			seen[str(next)] = true
			queue.append(next)
	return queue


static func _definitions(values: Dictionary) -> Dictionary:
	var result := {}
	for id: String in values: result[id] = values[id].to_dict()
	return result


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "setup_snapshot": {}, "setup_hash": "", "content": {}, "diagnostic": diagnostic}
