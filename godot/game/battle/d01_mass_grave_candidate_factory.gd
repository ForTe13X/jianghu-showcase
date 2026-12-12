class_name D01MassGraveCandidateFactory
extends RefCounted
## Source-backed, detached 1v2 trial. No caller in Main, save, or settlement.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/experiments/d01_mass_grave_1v2_v1"
const SCENARIO_ID := "rt.scenario.d01_mass_grave_trial_v1"
const RULESET_ID := "rt.ruleset.d01_mass_grave_trial_v1"
const PLAYER_DECK_ID := "rt.deck.d01_mass_grave_hero_trial_v1"
const ROBBER_DECK_ID := "rt.deck.d01_mass_grave_robber_trial_v1"
const LEGACY_TURN_TICKS := 30
const DAMAGE_SCALE_DIVISOR := 5
const TRIAL_PLAYER_POISE := 40
const TRIAL_ROBBER_POISE := 25
const SOURCE_SKILL_IDS := ["skill.fist.hengsao_qianjun",
	"skill.palm.hantan_zhang", "skill.hidden_weapon.liuye_feidao",
	"skill.blade.pofeng_dao"]
const RT_SKILL_BY_SOURCE := {
	"skill.fist.hengsao_qianjun": "rt.skill.world_candidate_hengsao_qianjun",
	"skill.palm.hantan_zhang": "rt.skill.world_candidate_hantan_zhang",
	"skill.hidden_weapon.liuye_feidao": "rt.skill.world_candidate_liuye_feidao",
	"skill.blade.pofeng_dao": "rt.skill.world_candidate_pofeng_dao",
}
const SOURCE_TO_RT_CELLS := {
	"player": {"zone": "player_line", "source_cell": [1, 1], "trial_cell": [1, 1]},
	"robber_a": {"zone": "enemy_line", "source_cell": [0, 1], "trial_cell": [0, 4]},
	"robber_b": {"zone": "enemy_line", "source_cell": [2, 1], "trial_cell": [2, 4]},
}
# Semantic JSON pins are support limits for this trial, not new source authority.
# A changed skill, passive, status or loadout needs explicit remapping.
const SOURCE_JSON_PINS := {
	"res://labs/combat_lab/data/skills/hengsao_qianjun.json": "002f382bffbdb4b45ef0a2f23af06bf56cbf2470cad44c41e35eddc3af0debf0",
	"res://labs/combat_lab/data/skills/hantan_zhang.json": "81048b1a05fb97c5c0e99bdc6ef8c3433721a9381f2164082d76999d85103681",
	"res://labs/combat_lab/data/skills/liuye_feidao.json": "b1d498881e7427e641f7b6e7d1b5e7b812f8a21b5c1ed9283492459031a544e4",
	"res://labs/combat_lab/data/skills/pofeng_dao.json": "00d4bf69571973b62842a9057d8a751bdc8582849da18b85b34ad05214dd7e55",
	"res://labs/combat_lab/data/mindlaws/tiebushan.json": "62db59d6601686158815f12b38ce944dc0598671a8e7c859342e86c980941d94",
	"res://labs/combat_lab/data/statuses/chill.json": "fa2ae6fcde3629ea09de9c470d95807e52f0e03e41d85875293649cb4ccae27a",
	"res://labs/combat_lab/data/loadouts/chen_yu.json": "9c2959df2e69850b8a0822cfd0457bd9038a609d423b5e551d9fda5502639234",
	"res://labs/combat_lab/data/loadouts/bailian_crossbow.json": "6c99dd98eae15469b74af85213febc3779a311e9b60daddf9b48f3ece0f1524a",
}
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const GeometryProjection = preload("res://game/battle/d01_mass_grave_geometry_projection.gd")


static func begin(world_state: Variant, trigger_id: String, source_setup: Variant,
		battle_id: String, world_seed: int = 0) -> Dictionary:
	var inspection := D01EncounterReadiness.inspect(world_state, trigger_id, source_setup)
	if not bool(inspection.get("ok", false)) or bool(inspection.get("route_ready", true)):
		return _failed("D01 source inspection is unavailable or no longer detached")
	var source_arena := BattleAssembler.load_arena(D01EncounterReadiness.TOPOLOGY_ID)
	if not _source_standoff_matches_trial(source_arena) \
			or StateHash.of(source_arena.to_dict()) != String(inspection.get("arena_hash", "")):
		return _failed("D01 source standoff geometry changed; review the detached trial mapping")
	var authored_arena := BattleAssembler.load_arena(GeometryProjection.AUTHORED_TOPOLOGY_ID)
	var geometry: Dictionary = GeometryProjection.project(source_setup, source_arena,
		authored_arena)
	if not bool(geometry.get("ok", false)) \
			or String(geometry.get("authored_arena_hash", "")) \
				!= String(inspection.get("authored_arena_hash", "")) \
			or String(geometry.get("projection_hash", "")) \
				!= String(inspection.get("geometry_projection_hash", "")):
		return _failed("D01 authored center-throat geometry changed after inspection")
	if not _source_json_pins_match():
		return _failed("D01 authored combat definitions changed; review the trial mapping")
	var source_setup_data: Dictionary = (source_setup as EncounterSetup).to_dict()
	var assembled_now := SkeletonMain.world_battle_setup(trigger_id,
		world_state as Dictionary, SkeletonGameState.load_item_defs())
	if assembled_now == null or StateHash.of(assembled_now.to_dict()) != inspection["setup_hash"]:
		return _failed("D01 encounter setup does not match the current world assembly")
	var source_profiles_value: Variant = inspection.get("source_profiles", null)
	if typeof(source_profiles_value) != TYPE_ARRAY or (source_profiles_value as Array).size() != 3:
		return _failed("D01 inspection has no exact 1v2 source profiles")
	var source_profiles: Array = source_profiles_value
	if not _source_positions_match(source_setup_data, source_profiles):
		return _failed("D01 source unit positions or roles differ from the detached trial")
	var source_hash := StateHash.of(world_state)
	if source_hash.is_empty() or StateHash.of(source_setup_data) != inspection.get("setup_hash", ""):
		return _failed("D01 live world or encounter setup is not canonically pinned")
	for key in ["template_hash", "arena_hash", "authored_arena_hash",
			"geometry_projection_hash", "setup_hash", "source_definitions_hash",
			"source_profiles_hash"]:
		if String(inspection.get(key, "")).is_empty():
			return _failed("D01 inspection is missing the %s pin" % key)
	if StateHash.of(source_profiles) != inspection["source_profiles_hash"]:
		return _failed("D01 source profiles no longer match their inspection hash")

	var content_value: Variant = ContentLoader.load_directory(CONTENT_DIR)
	if typeof(content_value) != TYPE_DICTIONARY:
		return _failed("D01 detached content bundle failed validation")
	var content: Dictionary = content_value
	var content_hash := String(content.get("content_hash", ""))
	var base_value: Variant = (content.get("scenarios", {}) as Dictionary).get(SCENARIO_ID, null)
	var ruleset_value: Variant = (content.get("rulesets", {}) as Dictionary).get(RULESET_ID, null)
	if content_hash.is_empty() or not (base_value is RtScenarioDef) \
			or not (ruleset_value is RtRulesetDef):
		return _failed("D01 detached scenario or ruleset is unavailable")
	var ruleset: RtRulesetDef = ruleset_value
	if ruleset.schema_version < 8 or ruleset.qi_cap < 60 or ruleset.deck_size != 8 \
			or ruleset.legacy_turn_ticks != LEGACY_TURN_TICKS \
			or ruleset.hit_chance_policy != "legacy_skill_evasion_v1" \
			or ruleset.action_speed_policy != "source_ratio_v1" \
			or ruleset.action_speed_reference != 14 \
			or not ruleset.enabled_effect_kinds.has("shield_on_hit") \
			or not ruleset.enabled_effect_kinds.has("action_delay"):
		return _failed("D01 detached ruleset no longer supports its pinned source mapping")
	var scenario: Dictionary = (base_value as RtScenarioDef).to_dict()
	if not _trial_scenario_matches(scenario):
		return _failed("D01 detached trial board or actor templates changed")
	var board: Dictionary = geometry["board"]
	for unit_value: Variant in scenario["units"]:
		var unit: Dictionary = unit_value
		if unit.get("cell", []) != board["actor_cells"].get(String(unit["unit_id"]), []):
			return _failed("D01 detached actor start differs from the authored geometry")
	scenario["terrain"] = (board["terrain"] as Array).duplicate()
	scenario["tile_metadata"] = (board["tile_metadata"] as Dictionary).duplicate(true)
	var topology := _trial_topology(scenario, geometry)
	var topology_hash := StateHash.of(topology)
	if topology_hash.is_empty():
		return _failed("D01 authored topology pin cannot be hashed")
	var libs := BattleAssembler.load_libs()
	if not _candidate_decks_and_skills_match(source_profiles, libs, content):
		return _failed("D01 detached cards or skills differ from the authored source")
	var units: Array = scenario["units"]
	var player_resources: Dictionary = inspection.get("player_resources", {})
	for index in units.size():
		var unit: Dictionary = units[index]
		var profile: Dictionary = source_profiles[index]
		var mapped_stats := _map_stats(profile, player_resources, index == 0)
		if mapped_stats.is_empty():
			return _failed("D01 source stats or resources cannot be mapped for %s" % unit["unit_id"])
		unit["stats"] = mapped_stats
		unit["qi_regen_per_legacy_turn"] = int(profile["qi_regen"])
		if index == 0:
			unit["passive_reaction"] = {"source_id": "mindlaw.tiebushan",
				"trigger": "on_hit_taken", "effect_kind": "shield",
				"amount": 40, "charges_per_battle": 3}
		else:
			unit.erase("passive_reaction")
		# The authored encounter has no target roles. Auto target selection must
		# skip Chen Yu's controller-only preference; explicit manual/assist aim
		# still uses the reducer's ordinary card legality, without invented roles.
		unit.erase("target_roles")
	var state_value: Variant = BattleFactory.begin_with_scenario(content, scenario,
		battle_id, world_seed)
	if typeof(state_value) != TYPE_DICTIONARY:
		return _failed("RT factory rejected the detached D01 source projection")
	var state: Dictionary = state_value
	if String(state.get("content_hash", "")) != content_hash:
		return _failed("D01 trial construction changed the loaded content hash")
	var snapshot := {"schema_version": 1, "candidate_only": true,
		"world_entry_allowed": false, "source_world_hash": source_hash,
		"source_template_hash": inspection["template_hash"],
		"source_setup_hash": inspection["setup_hash"],
		"source_arena_hash": inspection["arena_hash"],
		"authored_arena_hash": inspection["authored_arena_hash"],
		"geometry_projection_hash": inspection["geometry_projection_hash"],
		"source_definitions_hash": inspection["source_definitions_hash"],
		"source_profiles_hash": inspection["source_profiles_hash"],
		"candidate_content_hash": content_hash,
		"candidate_topology_hash": topology_hash,
		"scenario": scenario.duplicate(true),
		"trial_policies": {"damage": "fixed_median_div5",
			"action_speed": "source_ratio_v1", "legacy_turn_ticks": LEGACY_TURN_TICKS,
			"card_copies_per_source_slot": 2, "poise": [TRIAL_PLAYER_POISE,
				TRIAL_ROBBER_POISE, TRIAL_ROBBER_POISE],
			"grid": GeometryProjection.POLICY,
			"timing": "b01_candidate_starting_tunings_trial_only"}}
	var setup_hash := StateHash.of(snapshot)
	if setup_hash.is_empty():
		return _failed("D01 candidate snapshot cannot be hashed")
	return {"ok": true, "candidate_only": true, "world_entry_allowed": false,
		"setup_hash": setup_hash, "setup_snapshot": snapshot,
		"source_world_hash": source_hash, "source_setup_hash": inspection["setup_hash"],
		"source_arena_hash": inspection["arena_hash"],
		"authored_arena_hash": inspection["authored_arena_hash"],
		"geometry_projection_hash": inspection["geometry_projection_hash"],
		"source_definitions_hash": inspection["source_definitions_hash"],
		"source_profiles_hash": inspection["source_profiles_hash"],
		"candidate_content_hash": content_hash,
		"candidate_topology_hash": topology_hash, "state": state}


static func _source_json_pins_match() -> bool:
	for path: String in SOURCE_JSON_PINS:
		if not FileAccess.file_exists(path):
			return false
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
		if typeof(parsed) != TYPE_DICTIONARY \
				or StateHash.of(parsed) != String(SOURCE_JSON_PINS[path]):
			return false
	return true


## The schema-1 source has no cell portals. The separate 3x6 RT arena can
## project it only while these exact zone footprints and contact stay fixed.
static func _source_standoff_matches_trial(arena: Variant) -> bool:
	if not (arena is TacticalMapSpec):
		return false
	var source: TacticalMapSpec = arena
	if source.id != D01EncounterReadiness.TOPOLOGY_ID \
			or source.schema_version != TacticalMapSpec.LEGACY_SCHEMA_VERSION \
			or source.zones.size() != 2 or source.contact_edges.size() != 1 \
			or source.exit_zone != "" or source.enemy_max_onfield != 3 \
			or not source.reinforce_zones.is_empty():
		return false
	var expected_zones := {
		"player_line": {"id": "player_line", "owner": "player", "width": 3,
			"height": 3, "tags": []},
		"enemy_line": {"id": "enemy_line", "owner": "enemy", "width": 3,
			"height": 3, "tags": []},
	}
	for zone_value: Variant in source.zones:
		if typeof(zone_value) != TYPE_DICTIONARY:
			return false
		var zone: Dictionary = zone_value
		if zone != expected_zones.get(String(zone.get("id", "")), {}):
			return false
	return source.contact_edges[0] == {"a": "enemy_line", "b": "player_line"}


static func _source_positions_match(setup: Dictionary, profiles: Array) -> bool:
	var units_value: Variant = setup.get("units", null)
	if typeof(units_value) != TYPE_ARRAY or (units_value as Array).size() != 3:
		return false
	for index in 3:
		var unit: Dictionary = units_value[index]
		var profile: Dictionary = profiles[index]
		var unit_id := String(unit.get("id", ""))
		var mapping: Dictionary = SOURCE_TO_RT_CELLS.get(unit_id, {})
		if mapping.is_empty() or String(profile.get("unit_id", "")) != unit_id \
				or String(unit.get("zone", "")) != mapping["zone"] \
				or unit.get("cell", []) != mapping["source_cell"] \
				or profile.get("roles", []) != [] \
				or profile.get("statuses", []) != []:
			return false
	return true


static func _trial_topology(scenario: Dictionary, geometry: Dictionary) -> Dictionary:
	return {"candidate_only": true, "width": scenario.get("width", 0),
		"height": scenario.get("height", 0),
		"terrain": scenario.get("terrain", []).duplicate(true),
		"tile_metadata": scenario.get("tile_metadata", {}).duplicate(true),
		"navigation_policy": scenario.get("navigation_policy", ""),
		"source_to_rt_cells": SOURCE_TO_RT_CELLS.duplicate(true),
		"authored_arena_hash": geometry.get("authored_arena_hash", ""),
		"geometry_projection_hash": geometry.get("projection_hash", ""),
		"zone_contact": GeometryProjection.POLICY}


static func _trial_scenario_matches(scenario: Dictionary) -> bool:
	if int(scenario.get("schema_version", 0)) != 10 \
			or String(scenario.get("ruleset_id", "")) != RULESET_ID \
			or String(scenario.get("objective", "")) != "defeat" \
			or int(scenario.get("width", 0)) != 3 \
			or int(scenario.get("height", 0)) != 6 \
			or scenario.get("terrain", []) != ["...", "...", "...", "...", "...", "..."] \
			or scenario.get("tile_metadata", {}) != {"traversal_costs": [], "cover_cells": []} \
			or String(scenario.get("navigation_policy", "")) != "best_path_v1" \
			or scenario.get("reinforcements", []) != []:
		return false
	var units_value: Variant = scenario.get("units", null)
	if typeof(units_value) != TYPE_ARRAY or (units_value as Array).size() != 3:
		return false
	for index in 3:
		var unit: Dictionary = units_value[index]
		var expected_id: String = ["player", "robber_a", "robber_b"][index]
		var mapping: Dictionary = SOURCE_TO_RT_CELLS[expected_id]
		if String(unit.get("unit_id", "")) != expected_id \
				or unit.get("cell", []) != mapping["trial_cell"] \
				or String(unit.get("side", "")) != ("player" if index == 0 else "enemy") \
				or String(unit.get("control_mode", "")) != ("manual" if index == 0 else "npc") \
				or String(unit.get("deck_id", "")) != (PLAYER_DECK_ID if index == 0 else ROBBER_DECK_ID) \
				or unit.get("target_roles", []) != []:
			return false
	return true


static func _candidate_decks_and_skills_match(profiles: Array,
		libs: Dictionary, content: Dictionary) -> bool:
	var decks: Dictionary = content["decks"]
	var rt_skills: Dictionary = content["skills"]
	var source_skills: Dictionary = libs.get("skills", {})
	var player_deck_value: Variant = decks.get(PLAYER_DECK_ID, null)
	var robber_deck_value: Variant = decks.get(ROBBER_DECK_ID, null)
	if not (player_deck_value is RtDeckDef) or not (robber_deck_value is RtDeckDef):
		return false
	var player_deck: RtDeckDef = player_deck_value
	var robber_deck: RtDeckDef = robber_deck_value
	if player_deck.cards.size() != 8 or robber_deck.cards.size() != 2:
		return false
	for profile_index in 3:
		var profile: Dictionary = profiles[profile_index]
		var expected_loadout := "npc.qinghe.chen_yu" if profile_index == 0 else \
			"npc.qinghe.bailian_crossbow"
		var expected_skills := SOURCE_SKILL_IDS if profile_index == 0 else \
			["skill.hidden_weapon.liuye_feidao"]
		var expected_rules := ["all_adjacent_enemies", "nearest_enemy",
			"priority_controller", "nearest_enemy"] if profile_index == 0 else ["nearest_enemy"]
		var expected_passive := "mindlaw.tiebushan" if profile_index == 0 else ""
		var slots_value: Variant = profile.get("slots", null)
		if String(profile.get("loadout_id", "")) != expected_loadout \
				or String(profile.get("passive_id", "")) != expected_passive \
				or typeof(slots_value) != TYPE_ARRAY \
				or (slots_value as Array).size() != expected_skills.size():
			return false
		var deck: RtDeckDef = player_deck if profile_index == 0 else robber_deck
		for slot_index in expected_skills.size():
			var slot: Dictionary = slots_value[slot_index]
			var source_id: String = expected_skills[slot_index]
			var target_rule: String = expected_rules[slot_index]
			var source_value: Variant = source_skills.get(source_id, null)
			var rt_id: String = RT_SKILL_BY_SOURCE[source_id]
			var rt_value: Variant = rt_skills.get(rt_id, null)
			if String(slot.get("skill_id", "")) != source_id \
					or String(slot.get("target_rule", "")) != target_rule \
					or not (source_value is SkillDef) or not (rt_value is RtSkillDef):
				return false
			if StateHash.of((source_value as SkillDef).to_dict()) != slot.get("skill_hash", "") \
					or not _skill_mapping_matches(source_value as SkillDef, rt_value as RtSkillDef):
				return false
			for copy_index in 2:
				var card: Dictionary = deck.cards[slot_index * 2 + copy_index]
				if String(card.get("skill_id", "")) != rt_id:
					return false
				var expected_policy := "" if target_rule == "all_adjacent_enemies" else target_rule
				if String(card.get("target_policy", "")) != expected_policy:
					return false
	return true


static func _skill_mapping_matches(source: SkillDef, candidate: RtSkillDef) -> bool:
	if candidate.action_kind != "attack" or source.action_type != "attack" \
			or candidate.qi_cost != source.qi_cost \
			or candidate.cooldown_action_windows != source.cooldown \
			or candidate.accuracy_mod_bp != source.accuracy_mod \
			or candidate.damage != floori(float(source.power) / DAMAGE_SCALE_DIVISOR) \
			or candidate.range_cells != source.attack_range \
			or candidate.damage_channel != source.damage_type:
		return false
	var expected_shape := "adjacent_all" if String(source.aoe.get("shape", "")) == "adjacent_all" else (
		"line_projectile" if source.id == "skill.hidden_weapon.liuye_feidao" else "single_adjacent")
	if candidate.shape != expected_shape:
		return false
	var expected_effects: Array = []
	if source.id == "skill.palm.hantan_zhang":
		expected_effects = [{"kind": "action_delay", "duration_ticks": 60,
			"chance_bp": 3500}]
	return candidate.effects == expected_effects


static func _map_stats(profile: Dictionary, player_resources: Dictionary,
		is_player: bool) -> Dictionary:
	var source_value: Variant = profile.get("stats", null)
	if typeof(source_value) != TYPE_DICTIONARY:
		return {}
	var source: Dictionary = source_value
	for key in ["hp", "inner", "attack", "defense", "evasion", "speed"]:
		if typeof(source.get(key, null)) != TYPE_INT or int(source[key]) < 0:
			return {}
	var hp := int(source["hp"])
	var inner := int(source["inner"])
	var hp_max := int(player_resources.get("hp_max", -1)) if is_player else hp
	var qi := int(player_resources.get("qi", -1)) if is_player else inner
	var poise := TRIAL_PLAYER_POISE if is_player else TRIAL_ROBBER_POISE
	if hp < 1 or hp_max < hp or inner < 1 or qi < 0 or qi > inner \
			or int(source["speed"]) < 1:
		return {}
	if is_player and (int(player_resources.get("hp", -1)) != hp \
			or int(player_resources.get("qi_cap", -1)) != inner):
		return {}
	if typeof(profile.get("qi_regen", null)) != TYPE_INT \
			or int(profile["qi_regen"]) < 0:
		return {}
	return {"hp": hp, "hp_max": hp_max, "qi": qi, "qi_max": inner,
		"poise": poise, "poise_max": poise,
		"attack": floori(float(source["attack"]) / DAMAGE_SCALE_DIVISOR),
		"defense": floori(float(source["defense"]) / DAMAGE_SCALE_DIVISOR),
		"evasion": int(source["evasion"]), "speed": int(source["speed"])}


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "candidate_only": true, "world_entry_allowed": false,
		"reason": reason, "state": {}}
