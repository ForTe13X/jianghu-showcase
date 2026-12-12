class_name JianghuLocalCivilianSourceV4
extends RefCounted
## Actual ready pursuit source. Pure materialization; no law/job/save writer.
const SOURCE_ADMISSION_ID := "local_civilian_source_v4"
const SOURCE_VERSION := 4
const MAPPING_VERSION := 1
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/local_civilian_v2"
const RULESET_ID := "rt.ruleset.local_civilian_v4"
const SCENARIO_ID := "rt.scenario.local_civilian_v4"
const ENCOUNTER_ID := "encounter.qinghe.local_civilian_pursuit_v1"
const OFFICER_ID := "npc.qinghe.lu_qing"
const Presence = preload("res://labs/skeleton_lab/life/qinghe_resident_presence.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const BaseSource = preload("res://game/battle/local_civilian_source_v2.gd")
const Ruleset = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Skill = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")


static func project_source(origin_world: Dictionary, town_geometry: Dictionary,
		contact_descriptor: Dictionary) -> Dictionary:
	if not World.is_valid(origin_world): return _failed("pursuit requires a valid actual world")
	var contact: Dictionary = World.civil_pursuit_contact(origin_world, town_geometry)
	if not contact.get("ok", false) or not contact.get("eligible", false) or contact != contact_descriptor:
		return _failed("pursuit contact differs from independently authenticated current source")
	if contact.get("officer_id") != OFFICER_ID: return _failed("pursuit officer is not the actual authored Lu Qing")
	if not Presence.resident_available(origin_world["qinghe_town"]["life"], OFFICER_ID):
		return _failed("actual pursuit officer is absent or recovering")
	var pose: Dictionary = contact["player_pose"]
	var point: Array = pose["player_position_milli"]
	var binding := {"schema_version": 2, "target_id": OFFICER_ID,
		"site_id": pose["site_id"], "floor_id": pose["floor_id"],
		"player_source_cell": [int(point[0]) / 16000, int(point[1]) / 16000]}
	var base := BaseSource.project_source(origin_world, town_geometry, binding)
	if not base.get("ok", false): return base
	var snapshot: Dictionary = base["setup_snapshot"].duplicate(true)
	var geometry: Dictionary = snapshot["geometry_projection"].duplicate(true)
	geometry["starts"] = {"player": geometry["starts"]["player"].duplicate(true)}
	var rows := {}
	for row: Dictionary in origin_world["qinghe_town"]["life"]["residents"]:
		if Presence.resident_present(origin_world["qinghe_town"]["life"], String(row["id"])): rows[row["id"]] = row
	var ids: Array = rows.keys()
	ids.sort()
	var actor_map := {"player": "player", "officer": OFFICER_ID}
	var neutral_index := 0
	for id: String in ids:
		var row: Dictionary = rows[id]
		if id == OFFICER_ID or row["site_id"] != binding["site_id"] \
				or row["floor_id"] != binding["floor_id"] or not _inside(row["cell"], geometry): continue
		actor_map["resident_%02d" % neutral_index] = id
		neutral_index += 1
	var projections := {}
	var roster := {}
	var occupied := {str(geometry["starts"]["player"]["cell"]): true}
	for actor_id: String in actor_map:
		if actor_id == "player": continue
		var id: String = actor_map[actor_id]
		if not rows.has(id): return _failed("pursuit person is absent from actual canonical life")
		var row: Dictionary = rows[id]
		if row["site_id"] != binding["site_id"] or row["floor_id"] != binding["floor_id"] \
				or not _inside(row["cell"], geometry): return _failed("actual pursuit officer/body lies outside the admitted source plane")
		var person_binding := binding.duplicate(true)
		person_binding["target_id"] = id
		var projected: Dictionary = base if actor_id == "officer" else BaseSource.project_source_for_anchor(origin_world, town_geometry, person_binding, OFFICER_ID)
		if not projected.get("ok", false): return projected
		var person: Dictionary = projected["setup_snapshot"]
		if person["resident_pose_authority"] != "canonical_life_projection_v1":
			return _failed("pursuit cannot substitute an authored actor pose")
		var cell := _local(row["cell"], geometry)
		if occupied.has(str(cell)): return _failed("actual pursuit source bodies overlap")
		occupied[str(cell)] = true
		geometry["starts"][actor_id] = {"source_cell": row["cell"].duplicate(), "cell": cell}
		projections[actor_id] = projected
		roster[actor_id] = {"id": id, "life": row.duplicate(true), "npc_source": person["npc_source"].duplicate(true),
			"npc_loadout": person["npc_loadout"].duplicate(true), "combat_profile": person["resident_combat_profile"].duplicate(true),
			"source_setup_hash": projected["setup_hash"]}
		for path: String in person["source_json_pins"]:
			if snapshot["source_json_pins"].has(path) and snapshot["source_json_pins"][path] != person["source_json_pins"][path]:
				return _failed("actual pursuit definitions have conflicting byte pins")
			snapshot["source_json_pins"][path] = person["source_json_pins"][path]
	var exits: Array = []
	for exit: Dictionary in snapshot["authorized_exits"]:
		var blocked := false
		for row: Dictionary in rows.values():
			if row["site_id"] == exit["to"]["site_id"] and row["floor_id"] == exit["to"]["floor_id"] \
					and row["cell"] == exit["to"]["cell"]: blocked = true
		if not blocked: exits.append(exit.duplicate(true))
	var content: Dictionary = base["content"].duplicate()
	var rule_raw: Dictionary = content["rulesets"][BaseSource.RULESET_ID].to_dict()
	rule_raw["schema_version"] = 19
	rule_raw["id"] = RULESET_ID
	rule_raw["civil_response_policy"] = "none"
	rule_raw["civil_participation_policy"] = "neutral_retaliation_v1"
	var ruleset: RtRulesetDef = Ruleset.from_dict(rule_raw)
	if ruleset == null: return _failed("pursuit ruleset19 could not parse actual executable policies")
	content["rulesets"] = {RULESET_ID: ruleset}
	var skills := {}
	for projected: Dictionary in projections.values():
		for id: String in projected["content"]["skills"]:
			var skill: RtSkillDef = Skill.from_dict(projected["content"]["skills"][id].to_dict(), ruleset)
			if skill == null or (skills.has(id) and skills[id].to_dict() != skill.to_dict()):
				return _failed("actual participant skill conflicts or cannot execute in pursuit rules")
			skills[id] = skill
	var decks := {}
	for actor_id: String in projections:
		for id: String in projections[actor_id]["content"]["decks"]:
			var raw: Dictionary = projections[actor_id]["content"]["decks"][id].to_dict()
			raw["ruleset_id"] = RULESET_ID
			var deck: RtDeckDef = Deck.from_dict(raw, content["rulesets"], skills)
			if deck == null or (decks.has(id) and decks[id].to_dict() != deck.to_dict()):
				return _failed("actual pursuit participant decks conflict or cannot execute")
			decks[id] = deck
	var scenario: Dictionary = snapshot["scenario"].duplicate(true)
	scenario["schema_version"] = 20
	scenario["id"] = SCENARIO_ID
	scenario["ruleset_id"] = RULESET_ID
	scenario["civil_response_plan"] = {}
	scenario["civil_participation_memory"] = {"observer_actor_id": "officer", "target_actor_id": "player", "sight_range_cells": 6}
	scenario["terrain"] = geometry["terrain"].duplicate()
	for exit: Dictionary in exits:
		var x: int = exit["cell"][0]
		var y: int = exit["cell"][1]
		scenario["terrain"][y] = String(scenario["terrain"][y]).substr(0, x) + "E" + String(scenario["terrain"][y]).substr(x + 1)
	scenario["objective"] = "defeat_or_escape" if not exits.is_empty() else "defeat"
	if exits.is_empty(): scenario.erase("escape_actor_id")
	else: scenario["escape_actor_id"] = "player"
	var units: Array = [scenario["units"][0].duplicate(true)]
	for actor_id: String in projections:
		var unit: Dictionary = projections[actor_id]["setup_snapshot"]["scenario"]["units"][1].duplicate(true)
		unit["unit_id"] = actor_id
		unit["cell"] = geometry["starts"][actor_id]["cell"].duplicate()
		unit["civil_participation"] = "hostile" if actor_id == "officer" else "neutral_until_attacked"
		if actor_id == "officer": unit.erase("retaliation_trigger_actor_id")
		else: unit["retaliation_trigger_actor_id"] = "player"
		if unit.has("npc_role_profile"):
			unit["npc_role_profile"]["home_cell"] = unit["cell"].duplicate()
			unit["npc_role_profile"]["allowed_cells"] = _reachable(geometry["terrain"], unit["cell"])
		units.append(unit)
	scenario["units"] = units
	var parsed: RtScenarioDef = Scenario.from_dict(scenario, content["rulesets"], decks)
	if parsed == null: return _failed("pursuit actual roster failed scenario20 parsing")
	content["skills"] = skills
	content["decks"] = decks
	content["scenarios"] = {SCENARIO_ID: parsed}
	snapshot["source_admission_id"] = SOURCE_ADMISSION_ID
	snapshot["source_version"] = SOURCE_VERSION
	snapshot["participant_map"] = actor_map
	snapshot["source_participants"] = roster
	snapshot["pursuit_contact"] = contact.duplicate(true)
	snapshot["geometry_projection"] = geometry
	snapshot["authorized_exits"] = exits
	snapshot["scenario"] = parsed.to_dict()
	snapshot["resolved_skills"] = _definitions(skills)
	snapshot["player_deck"] = decks[snapshot["player_deck"]["id"]].to_dict()
	var serialized := {"protocol": "local_civilian_materialized_v4", "base_setup_hash": base["setup_hash"],
		"source_participants": roster, "pursuit_contact": contact, "authorized_exits": exits}
	for kind: String in ["rulesets", "skills", "decks", "scenarios"]: serialized[kind] = _definitions(content[kind])
	content["content_hash"] = StateHash.of(serialized)
	snapshot["materialized_content_hash"] = content["content_hash"]
	return {"ok": true, "setup_snapshot": snapshot, "setup_hash": StateHash.of(snapshot), "content": content, "diagnostic": ""}


static func content_for_setup(world: Dictionary, geometry: Dictionary, binding: Dictionary, frozen: Dictionary) -> Dictionary:
	if not frozen.get("pursuit_contact") is Dictionary or (binding != frozen.get("scene_binding") and binding != frozen["pursuit_contact"]):
		return _failed("pursuit restore binding differs from frozen scene/contact")
	var projected := project_source(world, geometry, frozen["pursuit_contact"])
	if not projected.get("ok", false): return projected
	return projected if projected["setup_snapshot"] == frozen else _failed("pursuit frozen source differs from independently rebuilt actual source")


static func build_opening(world: Dictionary, geometry: Dictionary, contact: Dictionary,
		frozen: Dictionary, battle_id: String, seed: int) -> Dictionary:
	if seed < 0 or seed > 2147483647: return _failed("pursuit opening requires the existing host-allocated battle seed")
	var prepared := content_for_setup(world, geometry, contact, frozen)
	if not prepared.get("ok", false): return prepared
	var state: Variant = Factory.begin(prepared["content"], SCENARIO_ID, battle_id, seed)
	if not state is Dictionary: return _failed("pursuit actual opening factory refused")
	var captured := Codec.capture_checkpoint(state)
	if not captured.get("ok", false): return _failed("pursuit opening checkpoint refused")
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	var restored := Codec.decode_checkpoint(payload, prepared["content"])
	if not restored.get("ok", false) or restored["state"] != state: return _failed("pursuit opening checkpoint cannot round trip")
	return {"ok": true, "state": state, "checkpoint_payload": payload, "setup_hash": prepared["setup_hash"], "diagnostic": ""}


static func _inside(cell: Array, geometry: Dictionary) -> bool:
	return int(cell[0]) >= int(geometry["origin"][0]) and int(cell[1]) >= int(geometry["origin"][1]) \
		and int(cell[0]) < int(geometry["origin"][0]) + int(geometry["width"]) \
		and int(cell[1]) < int(geometry["origin"][1]) + int(geometry["height"])


static func _local(cell: Array, geometry: Dictionary) -> Array:
	return [int(cell[0]) - int(geometry["origin"][0]), int(cell[1]) - int(geometry["origin"][1])]


static func _reachable(rows: Array, start: Array) -> Array:
	var queue: Array = [start.duplicate()]
	var found := {str(start): true}
	var cursor := 0
	while cursor < queue.size():
		var cell: Array = queue[cursor]
		cursor += 1
		for direction: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]:
			var next := [int(cell[0]) + int(direction[0]), int(cell[1]) + int(direction[1])]
			if next[0] < 0 or next[1] < 0 or next[1] >= rows.size() or next[0] >= String(rows[0]).length() \
					or String(rows[next[1]]).substr(next[0], 1) == "#" or found.has(str(next)): continue
			found[str(next)] = true
			queue.append(next)
	return queue


static func _definitions(values: Dictionary) -> Dictionary:
	var result := {}
	for key: String in values: result[key] = values[key].to_dict()
	return result


static func _failed(message: String) -> Dictionary:
	return {"ok": false, "setup_snapshot": {}, "setup_hash": "", "content": {}, "diagnostic": message}
