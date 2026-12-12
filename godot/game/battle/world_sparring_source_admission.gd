class_name WorldSparringSourceAdmission
extends RefCounted
## Detached, code-owned B01 source producer. A valid request is still held: Main
## does not connect Start or approve cold Resume from this candidate.

const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/rt_b01_qinghe_source_stage_v1"
const CONTENT_HASH := "f66539b708da0844abd5670c6ffc542981c7d1bec81c5f10bc8b63223d702f57"
const SOURCE_ENCOUNTER_ID := "encounter.qinghe.duel_rival"
const SKILL_CATALOG_PATH := "res://game/battle/data/rt_world_sparring_skill_candidates_v1.json"
const DECK_CATALOG_PATH := "res://game/battle/data/rt_world_sparring_deck_candidates_v1.json"
const RULESET_ID := "rt.ruleset.b01_source_stage_v1"
const PLAYER_ACTOR_ID := "world_player"
const RIVAL_ACTOR_ID := "world_rival"
const RIVAL_LOADOUT_ID := "npc.qinghe.rival"
const PLAYER_BASELINE_LOADOUT_ID := "npc.qinghe.chen_yu"
const PLAYER_CONTROL_LOADOUT_ID := "npc.qinghe.chen_yu.control"
const BASELINE_SCENARIO_ID := "rt.scenario.b01_source_stage_baseline_v1"
const CONTROL_SCENARIO_ID := "rt.scenario.b01_source_stage_control_v1"
const BASELINE_DECK_ID := "rt.deck.b01_source_stage_player_baseline_v1"
const CONTROL_DECK_ID := "rt.deck.b01_source_stage_player_control_v1"
const RIVAL_DECK_ID := "rt.deck.b01_source_stage_rival_v1"
const ACTOR_STAT_KEYS := ["hp", "hp_max", "qi", "qi_max", "poise", "poise_max",
	"attack", "defense", "evasion", "speed"]
const SOURCE_STATUS_FIELDS := ["source_status_ids", "element_resists_bp",
	"flat_damage_reduction", "control_toughness_profile"]
const SOURCE_BLOCKERS_REPLACED_BY_STAGE := ["experiment_only_world_skill",
	"experiment_only_world_deck"]

const WorldState = preload("res://labs/skeleton_lab/game_state.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const SkillDef = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const GeometryProjection = preload("res://game/battle/world_sparring_geometry_projection.gd")


## Build Main's exact attempt request from the current world and independently
## assembled legacy source. The returned tree is read-only and carries explicit
## candidate flags. No seed is allocated, save written, or RT state begun here.
static func plan_start(world_state: Dictionary, legacy_libs: Dictionary,
		item_defs: Dictionary) -> Dictionary:
	if not WorldState.is_valid(world_state):
		return _failed("world state is invalid")
	if not (world_state[WorldState.ACTIVE_BATTLE_KEY] as Dictionary).is_empty():
		return _failed("a realtime battle attempt is already pending")
	if String(world_state["player_tile"]) != WorldState.WORLD_START_TILE \
			or not WorldState.can_act(world_state):
		return _failed("voluntary sparring requires an able player at Qinghe")
	var player: Dictionary = world_state["player"]
	var loadout_id := String(player["loadout_id"])
	var scenario_id := _scenario_for_loadout(loadout_id)
	if scenario_id.is_empty() or not WorldState.is_build_unlocked(world_state, loadout_id):
		return _failed("selected world loadout is outside the supported unlocked B01 pair")
	var source_world_hash := StateHash.of(world_state)
	if source_world_hash.is_empty():
		return _failed("world state cannot be pinned")
	var template: EncounterSetup = SkeletonWorldEncounter.load_template(SOURCE_ENCOUNTER_ID)
	if template == null:
		return _failed("source duel template is unavailable")
	var source_setup: EncounterSetup = SkeletonWorldEncounter.assemble(player, template,
		world_state[WorldState.INVENTORY_KEY], item_defs)
	if source_setup == null:
		return _failed("live duel could not be assembled from the world and equipment")
	var source_arena: TacticalMapSpec = BattleAssembler.load_arena(
		GeometryProjection.SOURCE_TOPOLOGY_ID)
	var authored_arena: TacticalMapSpec = BattleAssembler.load_arena(
		GeometryProjection.AUTHORED_TOPOLOGY_ID)
	var geometry := GeometryProjection.project(source_setup, source_arena, authored_arena)
	if not bool(geometry.get("ok", false)):
		return _failed("source geometry differs: %s" % String(geometry.get("reason", "")))
	var content_value: Variant = ContentLoader.load_directory(CONTENT_DIRECTORY)
	if typeof(content_value) != TYPE_DICTIONARY:
		return _failed("staged B01 content cannot be loaded")
	var content: Dictionary = content_value
	if String(content.get("content_hash", "")) != CONTENT_HASH:
		return _failed("staged B01 content bytes differ from the admitted v1 hash")
	var skill_catalog := _load_json(SKILL_CATALOG_PATH)
	var deck_catalog := _load_json(DECK_CATALOG_PATH)
	if skill_catalog.is_empty() or deck_catalog.is_empty():
		return _failed("source skill or deck candidate catalog is unavailable")
	var inspection := WorldSparringMapper.inspect_duel(world_state, source_setup,
		legacy_libs, item_defs, CONTENT_HASH, skill_catalog, deck_catalog,
		source_arena, authored_arena)
	var source_reason := _unexpected_source_reason(inspection)
	if not source_reason.is_empty():
		return _failed(source_reason)
	var preview_value: Variant = inspection.get("setup_preview", null)
	if typeof(preview_value) != TYPE_DICTIONARY:
		return _failed("source mapper produced no two-actor preview")
	var preview: Dictionary = preview_value
	if String(inspection.get("source_hash", "")) != source_world_hash \
			or int(inspection.get("mapping_version", 0)) != WorldSparringMapper.MAPPING_VERSION \
			or StateHash.of(preview) != String(inspection.get("setup_hash", "")) \
			or preview.get("geometry_projection", {}) != geometry:
		return _failed("source mapper or geometry pin differs from the live duel")
	var base_value: Variant = content.get("scenarios", {}).get(scenario_id, null)
	var ruleset_value: Variant = content.get("rulesets", {}).get(RULESET_ID, null)
	if not (base_value is RtScenarioDef) or not (ruleset_value is RtRulesetDef):
		return _failed("selected staged scenario or ruleset is missing")
	var ruleset: RtRulesetDef = ruleset_value
	if not _ruleset_supports_source(ruleset, preview.get("duel_ruleset_requirements", {})):
		return _failed("staged ruleset does not support the selected source profile")
	var base_scenario: Dictionary = (base_value as RtScenarioDef).to_dict()
	var scenario := base_scenario.duplicate(true)
	var board_value: Variant = geometry.get("board", null)
	if typeof(board_value) != TYPE_DICTIONARY:
		return _failed("authored B01 board is missing")
	var board: Dictionary = board_value
	if int(scenario.get("width", 0)) != int(board.get("width", -1)) \
			or int(scenario.get("height", 0)) != int(board.get("height", -1)) \
			or scenario.get("terrain", []) != board.get("terrain", null) \
			or scenario.get("tile_metadata", {}) != board.get("tile_metadata", null) \
			or String(scenario.get("objective", "")) != "defeat" \
			or not (scenario.get("reinforcements", []) as Array).is_empty():
		return _failed("staged duel board or objective differs from authored B01 geometry")
	var units_value: Variant = scenario.get("units", null)
	if typeof(units_value) != TYPE_ARRAY or (units_value as Array).size() != 2:
		return _failed("staged duel does not contain the exact player and rival")
	var units: Array = units_value
	var rival_value: Variant = preview.get("opponent_preview", null)
	if typeof(rival_value) != TYPE_DICTIONARY:
		return _failed("source rival preview is missing")
	var participants := {
		PLAYER_ACTOR_ID: {"preview": preview, "side": "player", "loadout": loadout_id,
			"deck": _player_deck_for_loadout(loadout_id), "geometry_actor": "player"},
		RIVAL_ACTOR_ID: {"preview": rival_value, "side": "enemy",
			"loadout": RIVAL_LOADOUT_ID, "deck": RIVAL_DECK_ID,
			"geometry_actor": "rival"},
	}
	var seen: Dictionary = {}
	for unit_value: Variant in units:
		if typeof(unit_value) != TYPE_DICTIONARY:
			return _failed("staged duel unit is malformed")
		var unit: Dictionary = unit_value
		var actor_id := String(unit.get("unit_id", ""))
		if not participants.has(actor_id) or seen.has(actor_id):
			return _failed("staged duel actor identity differs from the source pair")
		var applied := _apply_source_participant(unit, participants[actor_id], board,
			content, ruleset)
		if not bool(applied.get("ok", false)):
			return _failed(String(applied.get("diagnostic", "source participant is unsupported")))
		seen[actor_id] = true
	if seen.size() != 2:
		return _failed("staged duel actor pair is incomplete")
	var parsed_scenario: RtScenarioDef = ScenarioDef.from_dict(scenario,
		content["rulesets"], content["decks"])
	if parsed_scenario == null or parsed_scenario.to_dict() != scenario:
		return _failed("projected live scenario failed canonical RT schema validation")
	var setup_snapshot := {
		"schema_version": 1,
		"candidate_only": true,
		"world_entry_allowed": false,
		"mapping_version": WorldSparringMapper.MAPPING_VERSION,
		"player_loadout_id": loadout_id,
		"source_encounter_hash": StateHash.of(source_setup.to_dict()),
		"source_participant_hashes": preview["participant_setup_hashes"].duplicate(true),
		"geometry_projection": geometry.duplicate(true),
		"base_scenario_hash": StateHash.of(base_scenario),
		"scenario": scenario,
	}
	if String(setup_snapshot["source_encounter_hash"]).is_empty() \
			or StateHash.of(setup_snapshot).is_empty():
		return _failed("projected live setup is not canonical")
	var request := {
		"source_world_hash": source_world_hash,
		"encounter_id": SOURCE_ENCOUNTER_ID,
		"participant_map": {PLAYER_ACTOR_ID: "player", RIVAL_ACTOR_ID: RIVAL_LOADOUT_ID},
		"player_actor_id": PLAYER_ACTOR_ID,
		"mapping_version": WorldSparringMapper.MAPPING_VERSION,
		"ruleset_id": RULESET_ID,
		"ruleset_version": ruleset.version,
		"content_hash": CONTENT_HASH,
		"content_directory": CONTENT_DIRECTORY,
		"scenario_id": scenario_id,
		"setup_snapshot": setup_snapshot,
		"return_context": {"screen_id": "world", "tile_id": WorldState.WORLD_START_TILE},
	}
	var result := {"ok": true, "candidate_only": true, "world_entry_allowed": false,
		"request": request, "diagnostic": ""}
	_freeze_tree(result)
	return result


static func _apply_source_participant(unit: Dictionary, pins: Dictionary,
		board: Dictionary, content: Dictionary, ruleset: RtRulesetDef) -> Dictionary:
	var actor_id := String(unit.get("unit_id", ""))
	var preview_value: Variant = pins.get("preview", null)
	if typeof(preview_value) != TYPE_DICTIONARY:
		return _failed("source participant preview is malformed")
	var preview: Dictionary = preview_value
	var identity: Dictionary = preview.get("world_identity", {})
	var actor_cells: Dictionary = board.get("actor_cells", {})
	if String(unit.get("side", "")) != String(pins["side"]) \
			or String(unit.get("deck_id", "")) != String(pins["deck"]) \
			or unit.get("cell", null) != actor_cells.get(pins["geometry_actor"], null) \
			or String(identity.get("rt_actor_id", "")) != actor_id \
			or String(identity.get("selected_loadout_id", "")) != String(pins["loadout"]):
		return _failed("staged actor, deck or cell differs from the assembled source")
	var deck_value: Variant = content["decks"].get(String(unit["deck_id"]), null)
	var deck_preview: Dictionary = preview.get("rt_deck_candidate_preview", {})
	var candidate_cards: Variant = deck_preview.get("candidate_deck", {}).get("cards", null)
	if not (deck_value is RtDeckDef) \
			or String(deck_preview.get("status", "")) != "experiment_candidate_only" \
			or typeof(candidate_cards) != TYPE_ARRAY \
			or (deck_value as RtDeckDef).cards != candidate_cards \
			or (deck_value as RtDeckDef).ruleset_id != RULESET_ID \
			or not _skills_match_source(preview, deck_value, content, ruleset):
		return _failed("staged cards or skills differ from the source-selected loadout")
	var source_targets: Variant = preview.get("rt_skill_target_preview", null)
	var loadout_slots: Variant = preview.get("world_loadout", {}).get("slots", null)
	if typeof(source_targets) != TYPE_ARRAY or typeof(loadout_slots) != TYPE_ARRAY \
			or (source_targets as Array).size() != (loadout_slots as Array).size():
		return _failed("source target policy slots are incomplete")
	for target_value: Variant in source_targets:
		if typeof(target_value) != TYPE_DICTIONARY \
				or String((target_value as Dictionary).get("status", "")) \
					!= "source_target_mapped_exact_duel":
			return _failed("a source target selector remains unsupported")
	var stats_value: Variant = preview.get("rt_actor_stat_preview", null)
	if typeof(stats_value) != TYPE_DICTIONARY:
		return _failed("source actor stats are missing")
	var stats: Dictionary = stats_value
	if stats.size() != ACTOR_STAT_KEYS.size():
		return _failed("source actor statline is incomplete")
	for key: String in ACTOR_STAT_KEYS:
		if typeof(stats.get(key, null)) != TYPE_INT:
			return _failed("source actor stat %s is malformed" % key)
	if int(stats["hp"]) < 1 or int(stats["hp"]) > int(stats["hp_max"]) \
			or int(stats["qi"]) < 0 or int(stats["qi"]) > int(stats["qi_max"]) \
			or int(stats["qi_max"]) > ruleset.qi_cap \
			or int(stats["speed"]) < 1 \
			or int(stats["poise"]) != int(stats["poise_max"]):
		return _failed("source actor resources exceed the staged ruleset")
	unit["stats"] = stats.duplicate(true)
	_set_optional(unit, "passive_reaction", preview.get("rt_passive_reaction", {}))
	_set_optional(unit, "hit_effects", preview.get("rt_hit_effect_preview", {}))
	_set_optional(unit, "target_roles", preview.get("source_target_roles", []))
	var turn_profile: Dictionary = preview.get("rt_legacy_turn_profile", {})
	var qi_regen: Variant = turn_profile.get("qi_regen_per_legacy_turn", null)
	if typeof(qi_regen) != TYPE_INT or int(qi_regen) < 0 \
			or qi_regen != turn_profile.get("source_qi_regen", null) \
			or int(turn_profile.get("legacy_turn_ticks", 0)) != 30:
		return _failed("source Qi regeneration mapping is incomplete")
	unit["qi_regen_per_legacy_turn"] = qi_regen
	var status_preview: Dictionary = preview.get("rt_source_status_mapping_preview", {})
	var actor_fields: Dictionary = status_preview.get("rt_actor_fields", {})
	for field: String in SOURCE_STATUS_FIELDS:
		_set_optional(unit, field, actor_fields.get(field, null))
	if not _source_statuses_supported(preview, unit):
		return _failed("assembled source status has no staged RT effect mapping")
	return {"ok": true, "diagnostic": ""}


static func _skills_match_source(preview: Dictionary, deck: RtDeckDef,
		content: Dictionary, ruleset: RtRulesetDef) -> bool:
	var profiles_value: Variant = preview.get("rt_skill_candidate_profile_preview", null)
	if typeof(profiles_value) != TYPE_DICTIONARY or (profiles_value as Dictionary).is_empty():
		return false
	var profiles: Dictionary = profiles_value
	var expected: Dictionary = {}
	for source_skill_id: Variant in profiles:
		var profile_value: Variant = profiles[source_skill_id]
		if typeof(profile_value) != TYPE_DICTIONARY \
				or String((profile_value as Dictionary).get("status", "")) \
					!= "experiment_candidate_only":
			return false
		var skill: RtSkillDef = SkillDef.from_dict(
			(profile_value as Dictionary).get("candidate_skill", null), ruleset)
		if skill == null or expected.has(skill.id):
			return false
		expected[skill.id] = skill.to_dict()
	var used: Dictionary = {}
	for card: Dictionary in deck.cards:
		var skill_id := String(card.get("skill_id", ""))
		var actual_value: Variant = content["skills"].get(skill_id, null)
		if not expected.has(skill_id) or not (actual_value is RtSkillDef) \
				or (actual_value as RtSkillDef).to_dict() != expected[skill_id]:
			return false
		used[skill_id] = true
	return used.size() == expected.size()


static func _source_statuses_supported(preview: Dictionary, unit: Dictionary) -> bool:
	var statuses: Variant = preview.get("effective_statuses", null) \
		if String(unit["side"]) == "player" else preview.get("source_statuses", null)
	if typeof(statuses) != TYPE_ARRAY:
		return false
	var allowed: Dictionary = {}
	var hit_effect: Dictionary = preview.get("rt_hit_effect_preview", {})
	if not hit_effect.is_empty():
		allowed[String(hit_effect.get("source_status_id", ""))] = true
	for status_id_value: Variant in unit.get("source_status_ids", []):
		allowed[String(status_id_value)] = true
	for status_value: Variant in statuses:
		if typeof(status_value) != TYPE_DICTIONARY \
				or not allowed.has(String((status_value as Dictionary).get("status_id", ""))):
			return false
	return true


static func _ruleset_supports_source(ruleset: RtRulesetDef,
		requirements_value: Variant) -> bool:
	if typeof(requirements_value) != TYPE_DICTIONARY:
		return false
	var requirements: Dictionary = requirements_value
	if ruleset.id != RULESET_ID or ruleset.schema_version != 8 \
			or ruleset.qi_cap < int(requirements.get("qi_cap_min", 2147483647)) \
			or ruleset.hit_chance_policy != String(requirements.get("hit_chance_policy", "")) \
			or ruleset.action_speed_policy != String(requirements.get("action_speed_policy", "")) \
			or ruleset.action_speed_reference != int(requirements.get("action_speed_reference", 0)) \
			or ruleset.legacy_turn_ticks != int(requirements.get("legacy_turn_ticks", 0)):
		return false
	var effects: Variant = requirements.get("enabled_effect_kinds", null)
	if typeof(effects) != TYPE_ARRAY:
		return false
	for effect_value: Variant in effects:
		if typeof(effect_value) != TYPE_STRING \
				or not ruleset.enabled_effect_kinds.has(String(effect_value)):
			return false
	return true


static func _unexpected_source_reason(inspection: Dictionary) -> String:
	var reasons_value: Variant = inspection.get("reasons", null)
	if typeof(reasons_value) != TYPE_ARRAY:
		return "source mapper reasons are malformed"
	for reason_value: Variant in reasons_value:
		if typeof(reason_value) != TYPE_DICTIONARY:
			return "source mapper reason is malformed"
		var reason: Dictionary = reason_value
		var code := String(reason.get("code", ""))
		if not SOURCE_BLOCKERS_REPLACED_BY_STAGE.has(code):
			return "source mapping blocker %s: %s" % [code,
				String(reason.get("source_id", ""))]
	return ""


static func _scenario_for_loadout(loadout_id: String) -> String:
	match loadout_id:
		PLAYER_BASELINE_LOADOUT_ID:
			return BASELINE_SCENARIO_ID
		PLAYER_CONTROL_LOADOUT_ID:
			return CONTROL_SCENARIO_ID
	return ""


static func _player_deck_for_loadout(loadout_id: String) -> String:
	return BASELINE_DECK_ID if loadout_id == PLAYER_BASELINE_LOADOUT_ID else CONTROL_DECK_ID


static func _load_json(path: String) -> Dictionary:
	var file := FileAccess.open(path, FileAccess.READ)
	if file == null:
		return {}
	var parsed := JSON.new()
	if parsed.parse(file.get_as_text()) != OK or typeof(parsed.data) != TYPE_DICTIONARY:
		return {}
	return parsed.data


static func _set_optional(unit: Dictionary, key: String, value: Variant) -> void:
	if value == null or (value is Dictionary and (value as Dictionary).is_empty()) \
			or (value is Array and (value as Array).is_empty()):
		unit.erase(key)
	else:
		unit[key] = value.duplicate(true) if value is Dictionary or value is Array else value


static func _freeze_tree(value: Variant) -> void:
	if typeof(value) == TYPE_DICTIONARY:
		var data: Dictionary = value
		for key: Variant in data:
			_freeze_tree(data[key])
		data.make_read_only()
	elif typeof(value) == TYPE_ARRAY:
		var data: Array = value
		for item: Variant in data:
			_freeze_tree(item)
		data.make_read_only()


static func _failed(diagnostic: String) -> Dictionary:
	var result := {"ok": false, "candidate_only": true, "world_entry_allowed": false,
		"request": {}, "diagnostic": diagnostic}
	_freeze_tree(result)
	return result
