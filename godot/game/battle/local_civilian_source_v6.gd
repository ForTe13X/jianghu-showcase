class_name JianghuLocalCivilianSourceV6
extends RefCounted
## Explicit Town7 source: actual bodies and all owned resident resources. No World writer.
const SOURCE_ADMISSION_ID := "local_civilian_source_v6"
const MAPPING_VERSION := 1
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/local_civilian_v2"
const RULESET_ID := "rt.ruleset.local_civilian_v6"
const SCENARIO_ID := "rt.scenario.local_civilian_v6"
const ENCOUNTER_ID := "encounter.qinghe.local_civilian_injury_v1"
const OFFICER_ID := "npc.qinghe.lu_qing"
const REPORTER_ID := "npc.qinghe.lin_wan"
const World = preload("res://labs/skeleton_lab/game_state.gd")
const BaseSource = preload("res://game/battle/local_civilian_source_v2.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Presence = preload("res://labs/skeleton_lab/life/qinghe_resident_presence.gd")
const Jobs = preload("res://labs/skeleton_lab/life/qinghe_civil_response_jobs.gd")
const Catalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Resources = preload("res://labs/skeleton_lab/life/qinghe_resident_resources.gd")
const Companion = preload("res://labs/skeleton_lab/companions/lu_qing_companion_state.gd")
const CivilianCatalog = preload("res://game/battle/local_civilian_combat_catalog.gd")
const Professions = preload("res://game/battle/local_civilian_profession_catalog.gd")
const Ruleset = preload("res://labs/combat_rt_lab/runtime/rt_ruleset_def.gd")
const Skill = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")


static func project_source(world: Dictionary, town_geometry: Dictionary,
		admission: Dictionary, mode: String = "local") -> Dictionary:
	if mode not in ["local", "response", "pursuit"] or not World.is_valid(world):
		return _failed("persistent civilian source requires an explicit supported mode and valid world")
	var town: Dictionary = world.get("qinghe_town", {})
	var child: Dictionary = world.get("companions", {})
	if town.get("schema_version") != 7 or not Companion.is_valid(child) \
			or not World.validate_resident_injury_town(world, town_geometry):
		return _failed("injury civilian source requires actual Town7/Life5 and owned resident resources")
	var catalog: Dictionary = CivilianCatalog.load_catalog()
	var professions: Dictionary = Professions.load_catalog()
	if not catalog.get("ok", false) or not professions.get("ok", false) \
			or not Companion.source_matches(child, catalog["profiles"][OFFICER_ID], professions["profiles"][OFFICER_ID]):
		return _failed("owned Lu profile/profession differs from actual authored catalogs")
	var owned: Dictionary = world[World.RESIDENT_RESOURCES_KEY]
	if not Resources.source_matches(owned, catalog["profiles"], professions["profiles"]):
		return _failed("owned resident profiles/caps differ from actual catalogs")
	if mode != "pursuit":
		var current_contact: Dictionary = World.civil_pursuit_contact(world, town_geometry)
		if not current_contact.get("ok", false): return current_contact
		if current_contact.get("eligible", false): return _failed("a ready actual interception must use its pursuit source")
	var contact := {}
	var binding: Dictionary = admission.duplicate(true)
	if mode == "pursuit":
		contact = World.civil_pursuit_contact(world, town_geometry)
		if not contact.get("ok", false) or not contact.get("eligible", false) or contact != admission:
			return _failed("persistent pursuit requires independently authenticated actual contact")
		binding = scene_binding_for_contact(contact)
	var actual_pose: Dictionary = town["player_local_pose"]
	var point: Array = actual_pose["player_position_milli"]
	@warning_ignore("integer_division")
	var actual_cell := [int(point[0]) / 16000, int(point[1]) / 16000]
	if binding.get("site_id") != actual_pose["site_id"] or binding.get("floor_id") != actual_pose["floor_id"] or binding.get("player_source_cell") != actual_cell:
		return _failed("persistent admission differs from the actual saved Town player pose")
	if typeof(binding.get("target_id")) != TYPE_STRING: return _failed("persistent target identity is not source data")
	var target: String = binding["target_id"]
	if not Presence.resident_available(town["life"], target):
		return _failed("actual target is absent or recovering")
	var base: Dictionary = BaseSource.materialize_injury_participant(world, town_geometry, binding)
	if not base.get("ok", false): return base
	var snapshot: Dictionary = base["setup_snapshot"].duplicate(true)
	if snapshot["resident_pose_authority"] != "canonical_life_projection_v1":
		return _failed("Town7 combat cannot substitute authored resident positions")
	var geometry: Dictionary = snapshot["geometry_projection"].duplicate(true)
	var source_geometry: Dictionary = geometry.duplicate(true)
	geometry["starts"] = {"player": geometry["starts"]["player"].duplicate(true)}
	var rows := {}
	for row: Dictionary in Life.present_residents(town["life"]): rows[row["id"]] = row
	var actors := {"player": "player"}
	if mode == "response":
		if binding.get("site_id") != "street" or binding.get("floor_id") != "exterior" \
				or target in [OFFICER_ID, REPORTER_ID] or Jobs.has_unfinished(town["response_jobs"]) \
				or not Presence.resident_available(town["life"], OFFICER_ID) \
				or not Presence.resident_available(town["life"], REPORTER_ID) \
				or town["life"]["recoveries"].has(REPORTER_ID) \
				or not officer_on_duty(rows[OFFICER_ID], int(town["life"]["minute_of_day"])):
			return _failed("this actual scene has no available scheduled physical-report response")
		actors.merge({"resident": target, "reporter": REPORTER_ID, "officer": OFFICER_ID})
	elif mode == "pursuit":
		if target != OFFICER_ID or not Presence.resident_available(town["life"], OFFICER_ID):
			return _failed("persistent pursuit officer is absent or recovering")
		actors["officer"] = OFFICER_ID
	else:
		actors["resident"] = target
	var ids: Array = rows.keys()
	ids.sort()
	var reserved := {}
	var index := 0
	for id: String in ids:
		var row: Dictionary = rows[id]
		if row["site_id"] != binding["site_id"] or row["floor_id"] != binding["floor_id"] \
				or not _inside(row["cell"], geometry): continue
		if not Presence.resident_available(town["life"], id):
			reserved[id] = {"id": id, "life": row.duplicate(true), "source_cell": row["cell"].duplicate(),
				"cell": _local(row["cell"], geometry), "presence": Presence.kind(town["life"], id)}
			continue
		if actors.values().has(id): continue
		if mode == "response": return _failed("an additional actual body occupies this bounded response window")
		actors["resident_%02d" % index] = id
		index += 1
	var occupied := {str(geometry["starts"]["player"]["cell"]): true}
	for person: Dictionary in reserved.values():
		var cell: Array = person["cell"]
		if occupied.has(str(cell)): return _failed("a recovering body overlaps the actual player")
		occupied[str(cell)] = true
		geometry["terrain"][cell[1]] = String(geometry["terrain"][cell[1]]).substr(0, cell[0]) + "#" + String(geometry["terrain"][cell[1]]).substr(cell[0] + 1)
	var projections := {}
	var roster := {}
	for actor_id: String in actors:
		if actor_id == "player": continue
		var id: String = actors[actor_id]
		if not rows.has(id) or not Presence.resident_available(town["life"], id): return _failed("actual combat body is unavailable")
		var row: Dictionary = rows[id]
		if row["site_id"] != binding["site_id"] or row["floor_id"] != binding["floor_id"] or not _inside(row["cell"], geometry):
			return _failed("actual combat body lies outside the source plane/window")
		var cell: Array = _local(row["cell"], geometry)
		if occupied.has(str(cell)): return _failed("actual source bodies overlap")
		occupied[str(cell)] = true
		var person_binding: Dictionary = binding.duplicate(true)
		person_binding["target_id"] = id
		var projected: Dictionary = base if id == target else BaseSource.materialize_injury_participant(world, town_geometry, person_binding, target)
		if not projected.get("ok", false): return projected
		var person: Dictionary = projected["setup_snapshot"]
		projections[actor_id] = projected
		geometry["starts"][actor_id] = {"source_cell": row["cell"].duplicate(), "cell": cell}
		roster[actor_id] = {"id": id, "life": row.duplicate(true), "npc_source": person["npc_source"].duplicate(true),
			"npc_loadout": person["npc_loadout"].duplicate(true), "combat_profile": person["resident_combat_profile"].duplicate(true),
			"source_setup_hash": projected["setup_hash"]}
		for path: String in person["source_json_pins"]:
			if snapshot["source_json_pins"].has(path) and snapshot["source_json_pins"][path] != person["source_json_pins"][path]:
				return _failed("actual participant definitions have conflicting byte pins")
			snapshot["source_json_pins"][path] = person["source_json_pins"][path]
	var exits: Array = []
	for exit: Dictionary in snapshot["authorized_exits"]:
		var blocked := false
		for row: Dictionary in rows.values():
			if row["site_id"] == exit["to"]["site_id"] and row["floor_id"] == exit["to"]["floor_id"] and row["cell"] == exit["to"]["cell"]: blocked = true
		if not blocked and String(geometry["terrain"][exit["cell"][1]]).substr(exit["cell"][0], 1) == ".": exits.append(exit.duplicate(true))
	var content: Dictionary = base["content"].duplicate()
	var raw: Dictionary = content["rulesets"][BaseSource.RULESET_ID].to_dict()
	raw["schema_version"] = 21
	raw["id"] = RULESET_ID
	raw["civil_response_policy"] = "physical_report_v1" if mode == "response" else "none"
	raw["civil_participation_policy"] = "none" if mode == "response" else "neutral_retaliation_v1"
	raw["civil_precontact_policy"] = "wait_for_offense_v1" if mode == "local" else "none"
	var ruleset: RtRulesetDef = Ruleset.from_dict(raw)
	if ruleset == null: return _failed("persistent civilian ruleset failed its real parser")
	content["rulesets"] = {RULESET_ID: ruleset}
	var skills := {}
	var decks := {}
	for projected: Dictionary in projections.values():
		for id: String in projected["content"]["skills"]:
			var skill: RtSkillDef = Skill.from_dict(projected["content"]["skills"][id].to_dict(), ruleset)
			if skill == null or (skills.has(id) and skills[id].to_dict() != skill.to_dict()): return _failed("participant skill conflicts")
			skills[id] = skill
	for projected: Dictionary in projections.values():
		for id: String in projected["content"]["decks"]:
			var deck_raw: Dictionary = projected["content"]["decks"][id].to_dict()
			deck_raw["ruleset_id"] = RULESET_ID
			var deck: RtDeckDef = Deck.from_dict(deck_raw, content["rulesets"], skills)
			if deck == null or (decks.has(id) and decks[id].to_dict() != deck.to_dict()): return _failed("participant deck conflicts")
			decks[id] = deck
	var scenario: Dictionary = snapshot["scenario"].duplicate(true)
	scenario["schema_version"] = 20
	scenario["id"] = SCENARIO_ID
	scenario["ruleset_id"] = RULESET_ID
	scenario["civil_response_plan"] = {"schema_version": 1, "player_actor_id": "player", "primary_target_actor_id": "resident",
		"reporter_actor_id": "reporter", "officer_actor_id": "officer", "sight_range_cells": 6, "report_ticks": 30, "engage_range_cells": 1} if mode == "response" else {}
	scenario["civil_participation_memory"] = {"observer_actor_id": "officer", "target_actor_id": "player", "sight_range_cells": 6} if mode == "pursuit" else {}
	scenario["terrain"] = geometry["terrain"].duplicate()
	for exit: Dictionary in exits:
		var cell: Array = exit["cell"]
		scenario["terrain"][cell[1]] = String(scenario["terrain"][cell[1]]).substr(0, cell[0]) + "E" + String(scenario["terrain"][cell[1]]).substr(cell[0] + 1)
	scenario["objective"] = "defeat_or_escape" if not exits.is_empty() else "defeat"
	if exits.is_empty(): scenario.erase("escape_actor_id")
	else: scenario["escape_actor_id"] = "player"
	var units: Array = [scenario["units"][0].duplicate(true)]
	for actor_id: String in projections:
		var unit: Dictionary = projections[actor_id]["setup_snapshot"]["scenario"]["units"][1].duplicate(true)
		unit["unit_id"] = actor_id
		unit["cell"] = geometry["starts"][actor_id]["cell"].duplicate()
		if mode != "response":
			unit["civil_participation"] = "hostile" if mode == "pursuit" and actor_id == "officer" else "neutral_until_attacked"
			if unit["civil_participation"] == "hostile": unit.erase("retaliation_trigger_actor_id")
			else: unit["retaliation_trigger_actor_id"] = "player"
		if actors[actor_id] == OFFICER_ID:
			var lu: Dictionary = child["lu_qing"]
			if lu["phase"] != "ready" or lu["hp"] <= 0 or unit["stats"]["hp_max"] != lu["hp_max"] or unit["stats"]["qi_max"] != lu["qi_max"]:
				return _failed("actual Lu is unavailable or his owned resource caps changed")
			unit["stats"]["hp"] = lu["hp"]
			unit["stats"]["qi"] = lu["qi"]
		else:
			var person: Dictionary = Resources.facts(owned, actors[actor_id])
			if person.is_empty() or person["hp"] <= 0 or unit["stats"]["hp_max"] != person["hp_max"] \
					or unit["stats"]["qi_max"] != person["qi_max"]:
				return _failed("actual resident is unconscious or owned caps changed")
			unit["stats"]["hp"] = person["hp"]
			unit["stats"]["qi"] = person["qi"]
		if unit.has("npc_role_profile"):
			unit["npc_role_profile"]["home_cell"] = unit["cell"].duplicate()
			unit["npc_role_profile"]["allowed_cells"] = _reachable(geometry["terrain"], unit["cell"])
		units.append(unit)
	scenario["units"] = units
	var parsed: RtScenarioDef = Scenario.from_dict(scenario, content["rulesets"], decks)
	if parsed == null: return _failed("actual persistent roster failed scenario20 parsing")
	content["skills"] = skills
	content["decks"] = decks
	content["scenarios"] = {SCENARIO_ID: parsed}
	snapshot["source_admission_id"] = SOURCE_ADMISSION_ID
	snapshot["civilian_mode"] = mode
	snapshot["companion_before"] = child.duplicate(true)
	snapshot["resident_resources_before"] = owned.duplicate(true)
	snapshot["recoveries_before"] = town["life"]["recoveries"].duplicate(true)
	snapshot["source_geometry"] = source_geometry
	snapshot["reserved_bodies"] = reserved
	snapshot["participant_map"] = actors
	snapshot["source_participants"] = roster
	snapshot["pursuit_contact"] = contact
	snapshot["geometry_projection"] = geometry
	snapshot["authorized_exits"] = exits
	snapshot["scenario"] = parsed.to_dict()
	snapshot["resolved_skills"] = _definitions(skills)
	snapshot["player_deck"] = decks[snapshot["player_deck"]["id"]].to_dict()
	var serialized := {"protocol": "local_civilian_materialized_v6", "base_setup_hash": base["setup_hash"],
		"mode": mode, "source_participants": roster, "reserved_bodies": reserved, "companion_before": child,
		"resident_resources_before": owned, "recoveries_before": town["life"]["recoveries"],
		"pursuit_contact": contact, "authorized_exits": exits}
	for kind: String in ["rulesets", "skills", "decks", "scenarios"]: serialized[kind] = _definitions(content[kind])
	content["content_hash"] = StateHash.of(serialized)
	snapshot["materialized_content_hash"] = content["content_hash"]
	return {"ok": true, "setup_snapshot": snapshot, "setup_hash": StateHash.of(snapshot), "content": content, "diagnostic": ""}


static func project_pursuit(world: Dictionary, geometry: Dictionary, contact: Dictionary) -> Dictionary:
	return project_source(world, geometry, contact, "pursuit")


static func scene_binding_for_contact(contact: Dictionary) -> Dictionary:
	var pose: Dictionary = contact.get("player_pose", {})
	var point: Array = pose.get("player_position_milli", [])
	if point.size() != 2: return {}
	@warning_ignore("integer_division")
	var cell := [int(point[0]) / 16000, int(point[1]) / 16000]
	return {"schema_version": 2, "target_id": OFFICER_ID, "site_id": pose.get("site_id"),
		"floor_id": pose.get("floor_id"), "player_source_cell": cell}


static func content_for_setup(world: Dictionary, geometry: Dictionary, binding: Dictionary, frozen: Dictionary) -> Dictionary:
	if typeof(frozen.get("civilian_mode")) != TYPE_STRING: return _failed("persistent restore mode is not source data")
	var mode: String = frozen["civilian_mode"]
	var admission: Dictionary = frozen.get("pursuit_contact", {}) if mode == "pursuit" else binding
	if mode == "pursuit" and binding != frozen.get("scene_binding") and binding != admission: return _failed("persistent pursuit restore binding changed")
	var projected := project_source(world, geometry, admission, mode)
	if not projected.get("ok", false): return projected
	return projected if projected["setup_snapshot"] == frozen else _failed("persistent frozen setup differs from independently rebuilt source")


static func build_opening(world: Dictionary, geometry: Dictionary, binding: Dictionary,
		frozen: Dictionary, battle_id: String, seed: int) -> Dictionary:
	if seed < 0 or seed > 2147483647: return _failed("persistent civilian seed must be allocated by the existing host stream")
	var prepared := content_for_setup(world, geometry, binding, frozen)
	if not prepared.get("ok", false): return prepared
	var state: Variant = Factory.begin(prepared["content"], SCENARIO_ID, battle_id, seed)
	if not state is Dictionary: return _failed("actual persistent civilian factory refused")
	var captured := Codec.capture_checkpoint(state)
	if not captured.get("ok", false): return captured
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	var decoded := Codec.decode_checkpoint(payload, prepared["content"])
	if not decoded.get("ok", false) or decoded["state"] != state: return _failed("actual persistent opening cannot roundtrip")
	return {"ok": true, "state": state, "checkpoint_payload": payload, "setup_hash": prepared["setup_hash"], "diagnostic": ""}


static func officer_on_duty(row: Dictionary, minute: int) -> bool:
	if row.get("goal_activity") not in ["work", "patrol"] or row.get("activity") not in ["work", "patrol", "travel", "waiting"]: return false
	for shift: Dictionary in Catalog.profile(OFFICER_ID)["schedule"]:
		if minute >= int(shift["start"]) and minute < int(shift["end"]) and shift["activity"] in ["work", "patrol"]:
			return row["goal_activity"] == shift["activity"]
	return false


static func _inside(cell: Array, geometry: Dictionary) -> bool:
	return int(cell[0]) >= int(geometry["origin"][0]) and int(cell[1]) >= int(geometry["origin"][1]) \
		and int(cell[0]) < int(geometry["origin"][0]) + int(geometry["width"]) and int(cell[1]) < int(geometry["origin"][1]) + int(geometry["height"])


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
	var out := {}
	for id: String in values: out[id] = values[id].to_dict()
	return out


static func _failed(message: String) -> Dictionary:
	return {"ok": false, "setup_snapshot": {}, "setup_hash": "", "content": {}, "diagnostic": message}
