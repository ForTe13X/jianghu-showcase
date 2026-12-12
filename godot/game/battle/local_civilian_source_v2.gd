class_name JianghuLocalCivilianSourceV2
extends RefCounted
## New authored profession content over the unchanged V1 world/geometry projection.
const SOURCE_ADMISSION_ID := "local_civilian_source_v2"
const MAPPING_VERSION := 1
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/local_civilian_v2"
const BASE_CONTENT_HASH := "0807753cf7ec01f74355f28a36ea44d9b84ba1910a6c828b2f2271851e709a8c"
const MATERIALIZED_HASH_PROTOCOL := "local_civilian_materialized_v2"
const RULESET_ID := "rt.ruleset.local_civilian_v2"
const SCENARIO_ID := "rt.scenario.local_civilian_v2"
const ENCOUNTER_ID := "encounter.qinghe.local_civilian_assault_v2"
const BaseSource = preload("res://game/battle/local_civilian_source_v1.gd")
const Professions = preload("res://game/battle/local_civilian_profession_catalog.gd")
const Loader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const Skill = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/rt_deck_def.gd")
const Scenario = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const Factory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")


static func project_source(origin_world: Dictionary, town_geometry: Dictionary,
		scene_binding: Dictionary) -> Dictionary:
	# This public producer already verifies actual rich build, canonical life,
	# current participants, geometry and original character/loadout source pins.
	var base := BaseSource.project_source(origin_world, town_geometry, scene_binding)
	return _project_from_base(base, scene_binding)


static func project_source_for_anchor(origin_world: Dictionary, town_geometry: Dictionary,
		scene_binding: Dictionary, anchor_target_id: String) -> Dictionary:
	var base := BaseSource.project_source_for_anchor(origin_world, town_geometry, scene_binding, anchor_target_id)
	return _project_from_base(base, scene_binding)


## Public raw-definition adapter; only V5 supplies the owned resource endpoint.
static func materialize_persistent_participant(world: Dictionary, geometry: Dictionary,
		binding: Dictionary, anchor_target_id: String = "") -> Dictionary:
	return _project_from_base(BaseSource.materialize_persistent_participant(world, geometry, binding, anchor_target_id), binding)


## Public raw-definition composition for the independently admitted injury owner.
static func materialize_injury_participant(world: Dictionary, geometry: Dictionary,
		binding: Dictionary, anchor_target_id: String = "") -> Dictionary:
	return _project_from_base(BaseSource.materialize_injury_participant(world, geometry, binding, anchor_target_id), binding)


static func _project_from_base(base: Dictionary, scene_binding: Dictionary) -> Dictionary:
	if not base.get("ok", false):
		return base
	var catalog := Professions.load_catalog()
	if not catalog["ok"]:
		return _failed(catalog["diagnostic"])
	var target_id: String = scene_binding["target_id"]
	if not catalog["profiles"].has(target_id):
		return _failed("resident has no explicit profession/basic pack")
	var pack: Dictionary = catalog["profiles"][target_id]
	var loaded: Variant = Loader.load_directory(CONTENT_DIRECTORY)
	if not loaded is Dictionary or loaded["content_hash"] != BASE_CONTENT_HASH:
		return _failed("profession content bytes changed or are unavailable")
	var content: Dictionary = loaded.duplicate()
	var ruleset: RtRulesetDef = content["rulesets"][RULESET_ID]
	var snapshot: Dictionary = base["setup_snapshot"].duplicate(true)
	var skills: Dictionary = content["skills"].duplicate()
	# Carry the actual resolved player support/timing through the new ruleset,
	# rather than using a static template in place of the world build.
	for id: String in base["content"]["skills"]:
		var definition: RtSkillDef = Skill.from_dict(base["content"]["skills"][id].to_dict(), ruleset)
		if definition == null:
			return _failed("actual resolved player skill cannot execute in profession rules")
		skills[id] = definition
	var player_raw: Dictionary = snapshot["player_deck"].duplicate(true)
	player_raw["ruleset_id"] = RULESET_ID
	if content["decks"].has(player_raw["id"]):
		return _failed("actual player deck collides with an authored profession deck")
	var player_deck: RtDeckDef = Deck.from_dict(player_raw, content["rulesets"], skills)
	if player_deck == null or not content["decks"].has(pack["deck_id"]):
		return _failed("actual player or profession deck cannot execute")
	var npc_deck: RtDeckDef = content["decks"][pack["deck_id"]]
	if npc_deck.cards.size() != pack["card_copies"]:
		return _failed("profession deck copy count differs from authored source")
	for card: Dictionary in npc_deck.cards:
		if card["skill_id"] != pack["skill_id"] or card.get("target_policy") != "nearest_enemy":
			return _failed("profession card identity or policy is not authored")
	var decks := {player_deck.id: player_deck, npc_deck.id: npc_deck}
	var scenario: Dictionary = snapshot["scenario"].duplicate(true)
	scenario["id"] = SCENARIO_ID
	scenario["ruleset_id"] = RULESET_ID
	scenario["units"][0]["deck_id"] = player_deck.id
	var resident: Dictionary = scenario["units"][1]
	resident["deck_id"] = npc_deck.id
	if pack["npc_position_policy"] != "default_v1":
		var cells := _reachable_cells(snapshot["geometry_projection"]["terrain"], resident["cell"])
		if cells.is_empty():
			return _failed("profession post has no source-connected ground")
		resident["npc_role_profile"] = {"policy": pack["npc_position_policy"],
			"allowed_cells": cells, "home_cell": resident["cell"].duplicate(),
			"min_range": pack["min_range"], "preferred_range": pack["preferred_range"]}
	var parsed: RtScenarioDef = Scenario.from_dict(scenario, content["rulesets"], decks)
	if parsed == null:
		return _failed("profession source/role failed actual scenario validation")
	content["skills"] = skills
	content["decks"] = decks
	content["scenarios"] = {SCENARIO_ID: parsed}
	var combined_hash := StateHash.of({"base_catalog_hash": snapshot["resident_catalog_hash"],
		"profession_catalog_hash": catalog["catalog_hash"]})
	var serialized := {"protocol": MATERIALIZED_HASH_PROTOCOL, "base_content_hash": BASE_CONTENT_HASH,
		"base_setup_hash": base["setup_hash"], "resident_id": target_id,
		"resident_catalog_hash": combined_hash, "authorized_exits": snapshot["authorized_exits"]}
	for kind: String in ["rulesets", "skills", "decks", "scenarios"]:
		serialized[kind] = _definitions(content[kind])
	content["content_hash"] = StateHash.of(serialized)
	snapshot["source_admission_id"] = SOURCE_ADMISSION_ID
	snapshot["mapping_version"] = MAPPING_VERSION
	snapshot["source_json_pins"].merge(catalog["source_json_pins"])
	snapshot["resident_catalog_hash"] = combined_hash
	snapshot["resident_combat_profile"]["profession_pack"] = pack.duplicate(true)
	snapshot["resolved_skills"] = _definitions(skills)
	snapshot["player_deck"] = player_deck.to_dict()
	snapshot["scenario"] = parsed.to_dict()
	snapshot["materialized_content_hash"] = content["content_hash"]
	return {"ok": true, "setup_snapshot": snapshot, "setup_hash": StateHash.of(snapshot),
		"content": content, "diagnostic": ""}


static func content_for_setup(origin_world: Dictionary, town_geometry: Dictionary,
		scene_binding: Dictionary, frozen_setup: Dictionary) -> Dictionary:
	var projected := project_source(origin_world, town_geometry, scene_binding)
	if not projected["ok"]:
		return projected
	if projected["setup_snapshot"] != frozen_setup:
		return _failed("profession frozen setup differs from independently rebuilt actual source")
	return projected


static func build_opening(origin_world: Dictionary, town_geometry: Dictionary,
		scene_binding: Dictionary, frozen_setup: Dictionary, battle_id: String, seed: int) -> Dictionary:
	if seed < 0 or seed > 2147483647:
		return _failed("profession opening requires the host-allocated bounded battle seed")
	var prepared := content_for_setup(origin_world, town_geometry, scene_binding, frozen_setup)
	if not prepared["ok"]:
		return prepared
	var state: Variant = Factory.begin(prepared["content"], SCENARIO_ID, battle_id, seed)
	if not state is Dictionary:
		return _failed("profession opening factory refused materialized content")
	var captured := Codec.capture_checkpoint(state)
	if not captured.get("ok", false):
		return _failed("profession opening checkpoint is invalid")
	var payload := Codec.encode_checkpoint(captured["checkpoint"])
	var restored := Codec.decode_checkpoint(payload, prepared["content"])
	if not restored.get("ok", false) or restored["state"] != state:
		return _failed("profession opening cannot round-trip its actual content")
	return {"ok": true, "state": state, "checkpoint_payload": payload,
		"setup_hash": prepared["setup_hash"], "diagnostic": ""}


static func _reachable_cells(rows: Array, start: Array) -> Array:
	var width := String(rows[0]).length()
	var height := rows.size()
	var found: Dictionary = {"%d,%d" % start: start.duplicate()}
	var queue: Array = [start.duplicate()]
	var cursor := 0
	while cursor < queue.size():
		var cell: Array = queue[cursor]
		cursor += 1
		for delta: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]:
			var next := [int(cell[0]) + int(delta[0]), int(cell[1]) + int(delta[1])]
			var key := "%d,%d" % next
			if next[0] < 0 or next[0] >= width or next[1] < 0 or next[1] >= height \
					or String(rows[next[1]]).substr(next[0], 1) == "#" or found.has(key):
				continue
			found[key] = next
			queue.append(next)
	var result: Array = found.values()
	result.sort_custom(func(a: Array, b: Array) -> bool:
		return int(a[0]) < int(b[0]) or (int(a[0]) == int(b[0]) and int(a[1]) < int(b[1])))
	return result


static func _definitions(values: Dictionary) -> Dictionary:
	var result: Dictionary = {}
	for key: String in values:
		result[key] = values[key].to_dict()
	return result


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "setup_snapshot": {}, "setup_hash": "", "content": {}, "diagnostic": diagnostic}
