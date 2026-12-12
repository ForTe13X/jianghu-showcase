class_name WorldSparringCandidateFactory
extends RefCounted
## Creates an experiment-only RT duel from a source-matched B01 inspection.
## This detached helper has no world-entry, save, settlement, or reward path.

const EXPERIMENT_CONTENT_DIR := \
	"res://labs/combat_rt_lab/data/experiments/b01_world_sparring_duel_v1"
const EXPECTED_ENCOUNTER_ID := "encounter.qinghe.duel_rival"
const EXPECTED_TOPOLOGY_ID := "topology.arena.narrow_alley"
const PLAYER_ACTOR_ID := "world_player"
const RIVAL_ACTOR_ID := "rival"
const LEGACY_TURN_TICKS := 30
const STAT_KEYS := ["hp", "hp_max", "qi", "qi_max", "poise", "poise_max",
	"attack", "defense", "evasion", "speed"]
const SOURCE_STATUS_RT_FIELDS := ["source_status_ids", "element_resists_bp",
	"flat_damage_reduction", "control_toughness_profile"]
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const SkillDef = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const GeometryProjection = preload("res://game/battle/world_sparring_geometry_projection.gd")


## Explicit detached path for the separately authored RT arena. The legacy
## source arena stays schema 1; this does not grant world Start or Resume.
static func begin_with_geometry(inspection: Dictionary, scenario_id: String,
		battle_id: String, source_setup: Variant, source_arena: Variant,
		authored_arena: Variant, world_seed: int = 0) -> Dictionary:
	var geometry := GeometryProjection.project(source_setup, source_arena, authored_arena)
	if not bool(geometry.get("ok", false)):
		return _failed(String(geometry.get("reason", "B01 geometry projection failed")))
	return _begin(inspection, scenario_id, battle_id, world_seed, geometry)


static func begin(inspection: Dictionary, scenario_id: String, battle_id: String,
		world_seed: int = 0) -> Dictionary:
	return _begin(inspection, scenario_id, battle_id, world_seed, {})


static func _begin(inspection: Dictionary, scenario_id: String, battle_id: String,
		world_seed: int, geometry: Dictionary) -> Dictionary:
	var inspection_preview_value: Variant = inspection.get("setup_preview", null)
	if typeof(inspection_preview_value) != TYPE_DICTIONARY:
		return _failed("B01 source inspection has no setup preview")
	var source_preview: Dictionary = inspection_preview_value
	var source_setup_hash := String(inspection.get("setup_hash", ""))
	if source_setup_hash.is_empty() or StateHash.of(source_preview) != source_setup_hash:
		return _failed("B01 source inspection setup hash does not match its preview")
	if int(source_preview.get("mapping_version", 0)) != WorldSparringMapper.MAPPING_VERSION:
		return _failed("B01 source inspection mapping version is unsupported")
	if String(source_preview.get("source_encounter_id", "")) != EXPECTED_ENCOUNTER_ID \
			or String(source_preview.get("source_topology_id", "")) != EXPECTED_TOPOLOGY_ID:
		return _failed("B01 source inspection is not the exact Qinghe rival duel candidate")
	var inspected_geometry_value: Variant = source_preview.get("geometry_projection", {})
	if typeof(inspected_geometry_value) != TYPE_DICTIONARY:
		return _failed("B01 inspected geometry pin is malformed")
	if geometry.is_empty() and not (inspected_geometry_value as Dictionary).is_empty():
		return _failed("B01 inspected geometry requires begin_with_geometry")
	if not scenario_id.begins_with("rt.scenario.b01_world_duel_"):
		return _failed("scenario is outside the detached B01 duel experiment")

	var content_value: Variant = ContentLoader.load_directory(EXPERIMENT_CONTENT_DIR)
	if typeof(content_value) != TYPE_DICTIONARY:
		return _failed("B01 duel experiment content failed validation")
	var content: Dictionary = content_value
	var content_hash := String(content.get("content_hash", ""))
	var scenarios: Dictionary = content.get("scenarios", {})
	var base_scenario_value: Variant = scenarios.get(scenario_id, null)
	if content_hash.is_empty() or typeof(base_scenario_value) != TYPE_OBJECT \
			or not base_scenario_value.has_method("to_dict"):
		return _failed("B01 duel experiment scenario is unavailable")
	var base_scenario_data: Dictionary = base_scenario_value.to_dict()
	var rulesets: Dictionary = content.get("rulesets", {})
	var selected_ruleset: Variant = rulesets.get(
		String(base_scenario_data.get("ruleset_id", "")), null)
	if not _ruleset_matches_duel_requirements(selected_ruleset,
			source_preview.get("duel_ruleset_requirements", null)):
		return _failed("B01 experiment ruleset differs from the source-pinned duel requirements")
	var scenario_data := base_scenario_data.duplicate(true)
	var units_value: Variant = scenario_data.get("units", null)
	if typeof(units_value) != TYPE_ARRAY or (units_value as Array).size() != 2:
		return _failed("B01 duel candidate must contain exactly two detached actors")

	var opponent_value: Variant = source_preview.get("opponent_preview", null)
	if typeof(opponent_value) != TYPE_DICTIONARY:
		return _failed("B01 source inspection has no rival participant preview")
	var participants := {
		PLAYER_ACTOR_ID: {"preview": source_preview, "source_actor_id": "world_player"},
		RIVAL_ACTOR_ID: {"preview": opponent_value, "source_actor_id": "world_rival"},
	}
	var found: Dictionary = {}
	var decks: Dictionary = content.get("decks", {})
	var skills: Dictionary = content.get("skills", {})
	for unit_value: Variant in units_value:
		if typeof(unit_value) != TYPE_DICTIONARY:
			return _failed("B01 duel candidate unit is malformed")
		var unit: Dictionary = unit_value
		var actor_id := String(unit.get("unit_id", ""))
		if not participants.has(actor_id) or found.has(actor_id):
			return _failed("B01 duel candidate actor identity does not match the source pair")
		var expected_side := "player" if actor_id == PLAYER_ACTOR_ID else "enemy"
		var participant: Dictionary = participants[actor_id]
		var applied := _apply_participant(unit, participant["preview"],
			String(participant["source_actor_id"]), expected_side, decks, skills, rulesets)
		if not bool(applied.get("ok", false)):
			return _failed(String(applied.get("reason", "source participant mapping failed")))
		found[actor_id] = true
	if found.size() != participants.size():
		return _failed("B01 duel candidate is missing a source participant")
	if not geometry.is_empty():
		var geometry_pin := geometry.duplicate(true)
		var claimed_hash := String(geometry_pin.get("projection_hash", ""))
		geometry_pin.erase("projection_hash")
		if not bool(geometry_pin.get("ok", false)) or claimed_hash.is_empty() \
				or StateHash.of(geometry_pin) != claimed_hash \
				or String(geometry_pin.get("source_encounter_hash", "")) \
				!= String(source_preview.get("source_encounter_hash", "")) \
				or String(geometry_pin.get("source_topology_id", "")) != EXPECTED_TOPOLOGY_ID \
				or String(geometry_pin.get("authored_topology_id", "")) \
				!= GeometryProjection.AUTHORED_TOPOLOGY_ID:
			return _failed("B01 geometry pin differs from the inspected source encounter")
		var inspected_geometry: Dictionary = inspected_geometry_value
		if inspected_geometry.is_empty() \
				or String(inspected_geometry.get("projection_hash", "")) != claimed_hash:
			return _failed("B01 geometry was not pinned by the world preflight inspection")
		var board: Dictionary = geometry_pin.get("board", {})
		var actor_cells: Dictionary = board.get("actor_cells", {})
		if int(board.get("width", 0)) != 3 or int(board.get("height", 0)) != 3 \
				or board.get("terrain", []) != ["#..", "E..", "#.."] \
				or actor_cells.get("player", []) != [0, 1] \
				or actor_cells.get("rival", []) != [2, 1]:
			return _failed("B01 geometry board differs from the authored detached duel")
		scenario_data["width"] = int(board["width"])
		scenario_data["height"] = int(board["height"])
		scenario_data["terrain"] = (board["terrain"] as Array).duplicate()
		scenario_data["tile_metadata"] = (board["tile_metadata"] as Dictionary).duplicate(true)
		for unit_value: Variant in units_value:
			var unit: Dictionary = unit_value
			var source_id := "player" if String(unit["unit_id"]) == PLAYER_ACTOR_ID else "rival"
			unit["cell"] = (actor_cells[source_id] as Array).duplicate()

	var state_value: Variant = BattleFactory.begin_with_scenario(content, scenario_data,
		battle_id, world_seed)
	if typeof(state_value) != TYPE_DICTIONARY:
		return _failed("RT battle factory rejected the mapped B01 duel candidate")
	var state: Dictionary = state_value
	if String(state.get("content_hash", "")) != content_hash:
		return _failed("Mapped B01 duel changed the experiment bundle content hash")
	var ruleset_snapshot: Dictionary = state.get("ruleset", {})
	if int(ruleset_snapshot.get("legacy_turn_ticks", 0)) != LEGACY_TURN_TICKS:
		return _failed("B01 candidate must use the selected 30 RT ticks per legacy turn")
	var parsed_scenario_data: Dictionary = scenario_data.duplicate(true)

	var setup_snapshot := {
		"schema_version": 1,
		"candidate_only": true,
		"world_entry_allowed": false,
		"mapping_version": int(source_preview["mapping_version"]),
		"source_world_hash": String(inspection.get("source_hash", "")),
		"source_setup_hash": source_setup_hash,
		"source_encounter_hash": String(source_preview.get("source_encounter_hash", "")),
		"source_content_hash": String(source_preview.get("rt_content_hash", "")),
		"candidate_content_hash": content_hash,
		"base_scenario_hash": StateHash.of(base_scenario_data),
		"scenario_id": scenario_id,
		"scenario": parsed_scenario_data,
		"legacy_turn_ticks": LEGACY_TURN_TICKS,
		"participant_setup_hashes": source_preview.get("participant_setup_hashes", {}).duplicate(true),
	}
	if not geometry.is_empty():
		setup_snapshot["geometry_projection"] = geometry.duplicate(true)
	var setup_hash := StateHash.of(setup_snapshot)
	if setup_hash.is_empty():
		return _failed("Mapped B01 duel setup snapshot is not canonical")
	return {
		"ok": true,
		"candidate_only": true,
		"world_entry_allowed": false,
		"content_hash": content_hash,
		"mapping_version": int(source_preview["mapping_version"]),
		"setup_hash": setup_hash,
		"setup_snapshot": setup_snapshot,
		"source_blockers": (inspection.get("reasons", []) as Array).duplicate(true),
		"state": state,
	}


static func _ruleset_matches_duel_requirements(ruleset_value: Variant,
		requirements_value: Variant) -> bool:
	if not (ruleset_value is RtRulesetDef) or typeof(requirements_value) != TYPE_DICTIONARY:
		return false
	var ruleset: RtRulesetDef = ruleset_value
	var requirements: Dictionary = requirements_value
	for key: String in ["qi_cap_min", "action_speed_reference",
			"minimum_ruleset_schema_version", "legacy_turn_ticks"]:
		if typeof(requirements.get(key, null)) != TYPE_INT:
			return false
	if typeof(requirements.get("hit_chance_policy", null)) != TYPE_STRING \
			or typeof(requirements.get("action_speed_policy", null)) != TYPE_STRING \
			or typeof(requirements.get("enabled_effect_kinds", null)) != TYPE_ARRAY:
		return false
	if int(requirements["qi_cap_min"]) < 1 \
			or String(requirements["hit_chance_policy"]) != "legacy_skill_evasion_v1" \
			or String(requirements["action_speed_policy"]) != "source_ratio_v1" \
			or int(requirements["action_speed_reference"]) != WorldSparringMapper.ACTION_SPEED_REFERENCE \
			or int(requirements["minimum_ruleset_schema_version"]) < 8 \
			or int(requirements["legacy_turn_ticks"]) != LEGACY_TURN_TICKS:
		return false
	if ruleset.schema_version < int(requirements["minimum_ruleset_schema_version"]) \
			or ruleset.qi_cap < int(requirements["qi_cap_min"]) \
			or ruleset.hit_chance_policy != String(requirements["hit_chance_policy"]) \
			or ruleset.action_speed_policy != String(requirements["action_speed_policy"]) \
			or ruleset.action_speed_reference != int(requirements["action_speed_reference"]) \
			or ruleset.legacy_turn_ticks != int(requirements["legacy_turn_ticks"]):
		return false
	for kind_value: Variant in requirements["enabled_effect_kinds"]:
		if typeof(kind_value) != TYPE_STRING or String(kind_value).is_empty() \
				or not ruleset.enabled_effect_kinds.has(String(kind_value)):
			return false
	return true


static func _apply_participant(unit: Dictionary, preview: Dictionary,
		expected_source_actor_id: String, expected_side: String, decks: Dictionary,
		skills: Dictionary, rulesets: Dictionary) -> Dictionary:
	var identity: Dictionary = preview.get("world_identity", {})
	if String(identity.get("rt_actor_id", "")) != expected_source_actor_id \
			or String(unit.get("side", "")) != expected_side:
		return {"ok": false, "reason": "B01 source actor identity or side differs from the experiment unit"}
	var deck_preview: Dictionary = preview.get("rt_deck_candidate_preview", {})
	if not _scenario_deck_matches(unit, deck_preview, decks):
		return {"ok": false, "reason": "B01 experiment deck differs from the source-matched candidate deck"}
	if not _scenario_skills_match(unit, preview, decks, skills, rulesets):
		return {"ok": false, "reason": "B01 experiment skill definitions differ from the source-matched candidate profiles"}
	var stats_value: Variant = preview.get("rt_actor_stat_preview", null)
	if typeof(stats_value) != TYPE_DICTIONARY:
		return {"ok": false, "reason": "B01 source actor stats are unavailable"}
	var stats: Dictionary = stats_value
	if stats.size() != STAT_KEYS.size():
		return {"ok": false, "reason": "B01 source actor stats do not contain the complete RT scenario statline"}
	for key: String in STAT_KEYS:
		if typeof(stats.get(key, null)) != TYPE_INT:
			return {"ok": false, "reason": "B01 source actor stat is not an integer: %s" % key}
	if int(stats["hp"]) < 1 or int(stats["hp"]) > int(stats["hp_max"]) \
			or int(stats["qi"]) > int(stats["qi_max"]) \
			or int(stats["poise"]) > int(stats["poise_max"]):
		return {"ok": false, "reason": "B01 source actor current resources exceed their candidate maxima"}
	unit["stats"] = stats.duplicate(true)
	_copy_optional(preview, "rt_passive_reaction", unit, "passive_reaction")
	_copy_optional(preview, "rt_hit_effect_preview", unit, "hit_effects")
	_copy_optional(preview, "source_target_roles", unit, "target_roles")

	var turn_profile: Dictionary = preview.get("rt_legacy_turn_profile", {})
	var qi_regen: Variant = turn_profile.get("qi_regen_per_legacy_turn", null)
	var source_regen: Variant = turn_profile.get("source_qi_regen", null)
	var turn_ticks: Variant = turn_profile.get("legacy_turn_ticks", null)
	if typeof(qi_regen) != TYPE_INT or int(qi_regen) < 0 \
			or typeof(source_regen) != TYPE_INT or int(source_regen) != int(qi_regen) \
			or typeof(turn_ticks) != TYPE_INT or int(turn_ticks) != LEGACY_TURN_TICKS:
		return {"ok": false, "reason": "B01 source-turn candidate profile is incomplete"}
	unit["qi_regen_per_legacy_turn"] = int(qi_regen)

	var status_preview: Dictionary = preview.get("rt_source_status_mapping_preview", {})
	var status_requirements: Dictionary = status_preview.get("rt_requirements", {})
	if not status_requirements.is_empty() \
			and int(status_requirements.get("legacy_turn_ticks", 0)) != LEGACY_TURN_TICKS:
		return {"ok": false, "reason": "B01 source status must use the selected 30 RT ticks per legacy turn"}
	var actor_fields: Dictionary = status_preview.get("rt_actor_fields", {})
	for field: String in SOURCE_STATUS_RT_FIELDS:
		if actor_fields.has(field):
			var field_value: Variant = actor_fields[field]
			if typeof(field_value) == TYPE_DICTIONARY or typeof(field_value) == TYPE_ARRAY:
				unit[field] = field_value.duplicate(true)
			else:
				unit[field] = field_value
		else:
			unit.erase(field)
	return {"ok": true, "unit": unit}


static func _scenario_deck_matches(unit: Dictionary, deck_preview: Dictionary,
		decks: Dictionary) -> bool:
	if String(deck_preview.get("status", "")) != "experiment_candidate_only" \
			or not bool(deck_preview.get("not_runtime_content", false)):
		return false
	var candidate_deck: Dictionary = deck_preview.get("candidate_deck", {})
	var candidate_cards: Variant = candidate_deck.get("cards", null)
	var runtime_deck_value: Variant = decks.get(String(unit.get("deck_id", "")), null)
	if typeof(candidate_cards) != TYPE_ARRAY or typeof(runtime_deck_value) != TYPE_OBJECT \
			or not runtime_deck_value.has_method("to_dict"):
		return false
	var runtime_deck_data: Dictionary = runtime_deck_value.to_dict()
	var runtime_cards: Variant = runtime_deck_data.get("cards", null)
	return typeof(runtime_cards) == TYPE_ARRAY \
		and StateHash.of(runtime_cards) == StateHash.of(candidate_cards)


static func _scenario_skills_match(unit: Dictionary, preview: Dictionary,
		decks: Dictionary, skills: Dictionary, rulesets: Dictionary) -> bool:
	var profiles_value: Variant = preview.get("rt_skill_candidate_profile_preview", null)
	var deck_value: Variant = decks.get(String(unit.get("deck_id", "")), null)
	if typeof(profiles_value) != TYPE_DICTIONARY \
			or (profiles_value as Dictionary).is_empty() or not (deck_value is RtDeckDef):
		return false
	var deck: RtDeckDef = deck_value
	var ruleset_value: Variant = rulesets.get(deck.ruleset_id, null)
	if not (ruleset_value is RtRulesetDef):
		return false
	var expected_by_id: Dictionary = {}
	for source_skill_id: Variant in profiles_value:
		var profile_value: Variant = profiles_value[source_skill_id]
		if typeof(profile_value) != TYPE_DICTIONARY:
			return false
		var profile: Dictionary = profile_value
		if String(profile.get("status", "")) != "experiment_candidate_only":
			return false
		var parsed: RtSkillDef = SkillDef.from_dict(profile.get("candidate_skill", null),
			ruleset_value as RtRulesetDef)
		if parsed == null or expected_by_id.has(parsed.id):
			return false
		expected_by_id[parsed.id] = parsed.to_dict()
	var used: Dictionary = {}
	for card: Dictionary in deck.cards:
		var skill_id := String(card.get("skill_id", ""))
		var actual_value: Variant = skills.get(skill_id, null)
		if not expected_by_id.has(skill_id) or not (actual_value is RtSkillDef) \
				or (actual_value as RtSkillDef).to_dict() != expected_by_id[skill_id]:
			return false
		used[skill_id] = true
	return used.size() == expected_by_id.size()


static func _copy_optional(source: Dictionary, source_key: String,
		target: Dictionary, target_key: String) -> void:
	var value: Variant = source.get(source_key, null)
	if value == null or (value is Dictionary and (value as Dictionary).is_empty()) \
			or (value is Array and (value as Array).is_empty()):
		target.erase(target_key)
	else:
		target[target_key] = value.duplicate(true) if value is Dictionary or value is Array else value


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "candidate_only": true, "world_entry_allowed": false,
		"reason": reason, "state": {}}
