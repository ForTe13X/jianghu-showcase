class_name RtScenarioDef
extends RefCounted

const CivilResponse = preload("res://labs/combat_rt_lab/runtime/rt_civil_response_rules.gd")
const Participation = preload("res://labs/combat_rt_lab/runtime/rt_civil_participation_rules.gd")
const Schema = preload("res://labs/combat_rt_lab/runtime/rt_schema.gd")
const PassiveRules = preload("res://labs/combat_rt_lab/runtime/rt_passive_rules.gd")
const HitEffectRules = preload("res://labs/combat_rt_lab/runtime/rt_hit_effect_rules.gd")
const ElementRules = preload("res://labs/combat_rt_lab/runtime/rt_damage_element_rules.gd")
const SourceAttack = preload("res://labs/combat_rt_lab/runtime/rt_source_attack_rules.gd")
const GridRules = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const TraversalGeometry = preload("res://labs/combat_rt_lab/runtime/rt_traversal_geometry.gd")
const SCHEMA_VERSION: int = 20
const LEGACY_SCHEMA_VERSION: int = 1

const KEYS_V1 := ["schema_version", "id", "ruleset_id", "width", "height", "objective",
	"terrain", "units", "reinforcements"]
const KEYS_V2 := ["schema_version", "id", "ruleset_id", "width", "height", "objective",
	"terrain", "units", "reinforcements"]
const KEYS_V3 := ["schema_version", "id", "ruleset_id", "width", "height", "objective",
	"terrain", "units", "reinforcements", "tile_metadata"]
const KEYS_V4 := KEYS_V3
const KEYS_V5 := KEYS_V4
const KEYS_V6 := KEYS_V5
const KEYS_V7 := KEYS_V6
const KEYS_V8 := KEYS_V7
const KEYS_V9 := KEYS_V8
const KEYS_V10 := ["schema_version", "id", "ruleset_id", "width", "height", "objective",
	"terrain", "units", "reinforcements", "tile_metadata", "navigation_policy"]
const KEYS_V11 := KEYS_V10
const KEYS_V12 := KEYS_V11
const KEYS_V13 := ["schema_version", "id", "ruleset_id", "width", "height", "objective",
	"terrain", "units", "reinforcements", "tile_metadata", "navigation_policy", "elevation"]
const UNIT_REQUIRED_KEYS := ["unit_id", "side", "cell", "deck_id", "control_mode", "stats"]
const UNIT_ALLOWED_KEYS_V1 := ["unit_id", "side", "cell", "deck_id", "control_mode", "stats",
	"initial_momentum", "passive_reaction", "hit_effects"]
const UNIT_ALLOWED_KEYS_V2 := ["unit_id", "side", "cell", "deck_id", "control_mode", "stats",
	"initial_momentum", "passive_reaction", "hit_effects", "target_roles"]
const UNIT_ALLOWED_KEYS_V4 := UNIT_ALLOWED_KEYS_V2
const UNIT_ALLOWED_KEYS_V5 := UNIT_ALLOWED_KEYS_V4
const UNIT_ALLOWED_KEYS_V6 := ["unit_id", "side", "cell", "deck_id", "control_mode", "stats",
	"initial_momentum", "passive_reaction", "hit_effects", "target_roles", "source_status_ids"]
const UNIT_ALLOWED_KEYS_V7 := ["unit_id", "side", "cell", "deck_id", "control_mode", "stats",
	"initial_momentum", "passive_reaction", "hit_effects", "target_roles", "source_status_ids",
	"element_resists_bp"]
const UNIT_ALLOWED_KEYS_V8 := ["unit_id", "side", "cell", "deck_id", "control_mode", "stats",
	"initial_momentum", "passive_reaction", "hit_effects", "target_roles", "source_status_ids",
	"element_resists_bp", "flat_damage_reduction"]
const UNIT_ALLOWED_KEYS_V9 := ["unit_id", "side", "cell", "deck_id", "control_mode", "stats",
	"initial_momentum", "passive_reaction", "hit_effects", "target_roles", "source_status_ids",
	"element_resists_bp", "flat_damage_reduction", "qi_regen_per_legacy_turn",
	"control_toughness_profile"]
const UNIT_ALLOWED_KEYS_V12 := ["unit_id", "side", "cell", "deck_id", "control_mode", "stats",
	"initial_momentum", "passive_reaction", "hit_effects", "target_roles", "source_status_ids",
	"element_resists_bp", "flat_damage_reduction", "qi_regen_per_legacy_turn",
	"control_toughness_profile", "move_rate_bp"]
const CONTROL_TOUGHNESS_PROFILE_KEYS := ["source_status_id", "threshold", "gain_per_attempt",
	"decay_per_legacy_turn"]
const TARGET_ROLES := ["controller", "crossbow", "leader"]
const STAT_KEYS := ["hp", "hp_max", "qi", "qi_max", "poise", "poise_max", "attack", "defense"]
const STAT_KEYS_V4 := ["hp", "hp_max", "qi", "qi_max", "poise", "poise_max", "attack", "defense", "evasion"]
const STAT_KEYS_V5 := ["hp", "hp_max", "qi", "qi_max", "poise", "poise_max", "attack", "defense", "evasion", "speed"]
const WAVE_KEYS := ["at_tick", "units"]
const TILE_METADATA_KEYS := ["traversal_costs", "cover_cells"]
const TILE_METADATA_KEYS_V12 := ["traversal_costs", "cover_cells", "walk_costs_bp"]
const TRAVERSAL_COST_KEYS := ["cell", "cost"]
const WALK_COST_KEYS := ["cell", "cost_bp"]
const ELEVATION_KEYS := ["height_rows", "blocker_top_rows", "stair_links"]
const STAIR_LINK_KEYS := ["from", "to", "extra_ticks"]
const COVER_CELL_KEYS := ["obstacle_key", "cell", "source_modifiers"]
const COVER_SOURCE_MODIFIER_KEYS := ["defense_flat", "evasion_bp"]
const NPC_ROLE_PROFILE_KEYS := ["policy", "allowed_cells", "home_cell", "min_range", "preferred_range"]

var schema_version: int = SCHEMA_VERSION
var id: String = ""
var ruleset_id: String = ""
var width: int = 0
var height: int = 0
var objective: String = ""
var escape_actor_id: String = ""
var terrain: Array[String] = []
var tile_metadata: Dictionary = {"traversal_costs": [], "cover_cells": []}
var navigation_policy: String = ""
var elevation: Dictionary = {}
var lightness_links: Array[Dictionary] = []
var has_lightness_links := false
var units: Array[Dictionary] = []
var reinforcements: Array[Dictionary] = []
var civil_response_plan: Dictionary = {}
var civil_participation_memory: Dictionary = {}


static func from_dict(raw: Variant, rulesets: Dictionary, decks: Dictionary) -> RtScenarioDef:
	if typeof(raw) != TYPE_DICTIONARY:
		push_error("RtScenarioDef 必须是对象")
		return null
	var d: Dictionary = raw
	var sv: Variant = Schema.integer(d.get("schema_version", null), LEGACY_SCHEMA_VERSION,
		SCHEMA_VERSION, "scenario.schema_version")
	if sv == null:
		return null
	var expected_keys: Array = KEYS_V1 if int(sv) == LEGACY_SCHEMA_VERSION else (
		KEYS_V2 if int(sv) == 2 else (KEYS_V3 if int(sv) == 3 else (KEYS_V4 if int(sv) == 4 else (
			KEYS_V5 if int(sv) == 5 else (KEYS_V6 if int(sv) == 6 else (
			KEYS_V7 if int(sv) == 7 else (KEYS_V8 if int(sv) == 8 else KEYS_V9)))))))
	if int(sv) >= 10:
		expected_keys = KEYS_V10 if int(sv) == 10 else (
			KEYS_V11 if int(sv) == 11 else (KEYS_V12 if int(sv) == 12 else KEYS_V13))
	if int(sv) >= 14:
		expected_keys = KEYS_V13 + ["lightness_links"]
	if int(sv) >= 16:
		expected_keys = KEYS_V10.duplicate()
		if d.has("elevation"):
			expected_keys.append("elevation")
		if d.has("lightness_links"):
			expected_keys.append("lightness_links")
	if int(sv) >= 18 and d.has("escape_actor_id"):
		expected_keys.append("escape_actor_id")
	if int(sv) >= 19:
		expected_keys.append("civil_response_plan")
	if int(sv) >= 20:
		expected_keys.append("civil_participation_memory")
	if not Schema.exact_keys(raw, expected_keys, expected_keys, "RtScenarioDef"):
		return null
	var parsed_id: Variant = Schema.namespaced_id(d["id"], "rt.scenario.", "scenario.id")
	var ruleset_id_value: Variant = Schema.namespaced_id(d["ruleset_id"], "rt.ruleset.", "scenario.ruleset_id")
	var w: Variant = Schema.integer(d["width"], 1, 4096, "scenario.width")
	var h: Variant = Schema.integer(d["height"], 1, 4096, "scenario.height")
	var allowed_objectives := PackedStringArray(["defeat", "escape"])
	if int(sv) >= 11:
		allowed_objectives.append("defeat_or_escape")
	var objective_value: Variant = Schema.enum_string(d["objective"], allowed_objectives,
		"scenario.objective")
	for value in [sv, parsed_id, ruleset_id_value, w, h, objective_value]:
		if value == null:
			return null
	if not rulesets.has(ruleset_id_value):
		push_error("RtScenarioDef: 未知 ruleset_id '%s'" % ruleset_id_value)
		return null
	var ruleset: RtRulesetDef = rulesets[ruleset_id_value]
	if ruleset.civil_participation_policy != "none" and int(sv) < 20:
		push_error("civil participation requires scenario20")
		return null
	if ruleset.civil_response_policy != "none" and int(sv) < 19:
		push_error("physical response requires scenario19")
		return null
	if ruleset.civilian_retaliation_policy != "none" and int(sv) < 18:
		push_error("RtScenarioDef: civilian retaliation requires scenario18")
		return null
	if ruleset.hit_chance_policy == "legacy_skill_evasion_v1" and int(sv) < 4:
		push_error("RtScenarioDef: hit chance policy requires scenario schema_version 4 with evasion stats")
		return null
	if ruleset.action_speed_policy != "none" and int(sv) < 5:
		push_error("RtScenarioDef: %s requires scenario schema_version 5 with speed stats" % ruleset.action_speed_policy)
		return null
	if ruleset.movement_policy == "terrain_average_v1" and int(sv) < 12:
		push_error("RtScenarioDef: terrain_average_v1 requires scenario schema_version 12")
		return null
	if ruleset.movement_policy == "terrain_stairs_v1" and int(sv) < 13:
		push_error("RtScenarioDef: terrain_stairs_v1 requires scenario schema_version 13")
		return null
	if int(sv) in [13, 14, 15] and ruleset.movement_policy != "terrain_stairs_v1":
		push_error("RtScenarioDef: scenario schema_version 13 requires terrain_stairs_v1")
		return null
	if int(sv) <= 15 and (ruleset.lightness_policy == "authored_link_v1") != (int(sv) >= 14):
		push_error("RtScenarioDef: authored_link_v1 requires scenario schema_version 14 and conversely")
		return null
	if int(sv) >= 16 and ((ruleset.movement_policy == "terrain_stairs_v1") != d.has("elevation") \
			or (ruleset.lightness_policy == "authored_link_v1") != d.has("lightness_links")):
		push_error("RtScenarioDef: schema16 geometry fields must match the explicit movement policies")
		return null
	if ruleset.enabled_effect_kinds.has(SourceAttack.EFFECT_KIND) and int(sv) < 16:
		push_error("RtScenarioDef: source attack profile requires scenario schema16")
		return null
	if int(w) * int(h) > ruleset.board_cell_limit:
		push_error("scenario.width*height 超出 ruleset.board_cell_limit")
		return null
	var terrain_rows: Variant = _terrain(d["terrain"], int(w), int(h))
	if terrain_rows == null:
		return null
	var terrain_array: Array[String] = terrain_rows
	var open_cells := _open_cells(terrain_array, int(w), int(h))
	if open_cells.is_empty():
		push_error("scenario.terrain 必须至少有一个可通行格")
		return null
	var parsed_tile_metadata := {"traversal_costs": [], "cover_cells": []}
	if int(sv) >= 3:
		var tile_metadata_value: Variant = _tile_metadata(d["tile_metadata"], terrain_array,
			int(w), int(h), int(sv))
		if tile_metadata_value == null:
			return null
		parsed_tile_metadata = tile_metadata_value
	if int(sv) >= 12 and ruleset.movement_policy == "fixed" \
			and not (parsed_tile_metadata["walk_costs_bp"] as Array).is_empty():
		push_error("RtScenarioDef: fixed movement requires empty walk_costs_bp")
		return null
	var parsed_elevation: Dictionary = {}
	if d.has("elevation"):
		var elevation_value: Variant = _elevation(d["elevation"], terrain_array, int(w), int(h), int(sv))
		if elevation_value == null:
			return null
		parsed_elevation = elevation_value
	var parsed_lightness_links: Array[Dictionary] = []
	if d.has("lightness_links"):
		var link_board := {"width": int(w), "height": int(h), "terrain": terrain_array,
			"elevation": parsed_elevation.duplicate(true)}
		link_board["elevation"]["policy"] = "h0_h1_stairs_v1"
		var link_value: Variant = _lightness_links(d["lightness_links"], link_board)
		if link_value == null:
			return null
		parsed_lightness_links = link_value
	var parsed_navigation_policy: Variant = ""
	if int(sv) >= 10:
		parsed_navigation_policy = Schema.enum_string(d["navigation_policy"],
			PackedStringArray(["best_path_v1"]), "scenario.navigation_policy")
		if parsed_navigation_policy == null:
			return null
	if typeof(d["units"]) != TYPE_ARRAY or d["units"].size() < 2 or d["units"].size() > 32:
		push_error("scenario.units 必须是含 2..32 个单位的数组")
		return null
	var initial_units: Array[Dictionary] = []
	var seen_ids: Dictionary = {}
	var occupied: Dictionary = {}
	var sides: Dictionary = {"player": 0, "enemy": 0}
	for index in d["units"].size():
		var unit: Variant = _parse_unit(d["units"][index], int(sv), int(w), int(h), open_cells,
			String(ruleset_id_value), ruleset, decks, "scenario.units[%d]" % index)
		if unit == null:
			return null
		var unit_id: String = unit["unit_id"]
		var cell_key := _cell_key(unit["cell"])
		if seen_ids.has(unit_id):
			push_error("scenario.units unit_id 重复 '%s'" % unit_id)
			return null
		if occupied.has(cell_key):
			push_error("scenario.units 出生格冲突 '%s'" % cell_key)
			return null
		seen_ids[unit_id] = true
		occupied[cell_key] = true
		sides[unit["side"]] += 1
		initial_units.append(unit)
	if sides["player"] == 0 or sides["enemy"] == 0:
		push_error("scenario.units 必须同时包含 player 与 enemy")
		return null
	var parsed_escape_actor_id := ""
	if int(sv) >= 18 and String(objective_value) == "defeat_or_escape" and not d.has("escape_actor_id"):
		push_error("RtScenarioDef: scenario18 defeat_or_escape requires escape_actor_id")
		return null
	if d.has("escape_actor_id"):
		var escape_id: Variant = Schema.simple_id(d["escape_actor_id"], "scenario.escape_actor_id")
		if escape_id == null:
			return null
		var player_found := false
		for unit: Dictionary in initial_units:
			if unit["unit_id"] == escape_id and unit["side"] == "player":
				player_found = true
		if not player_found:
			push_error("RtScenarioDef: escape_actor_id must name an initial player-side actor")
			return null
		parsed_escape_actor_id = String(escape_id)
	var waves: Variant = _parse_waves(d["reinforcements"], int(sv), int(w), int(h), open_cells,
		String(ruleset_id_value), ruleset, decks, seen_ids, occupied)
	if waves == null:
		return null
	if not _retaliation_sources_valid(initial_units, waves, ruleset):
		return null
	if not _role_regions_valid(initial_units, waves, parsed_elevation, ruleset):
		return null
	if ruleset.movement_policy != "fixed" \
			and not _walk_durations_bounded(parsed_tile_metadata, ruleset, initial_units, waves, parsed_elevation):
		return null
	if not _objective_reachable(String(objective_value), terrain_array, int(w), int(h), initial_units, parsed_elevation):
		return null
	var response_plan: Variant = {}
	if int(sv) >= 19:
		response_plan = CivilResponse.parse_plan(d["civil_response_plan"], initial_units, ruleset.civil_response_policy == CivilResponse.POLICY)
		if response_plan == null:
			return null
		if not response_plan.is_empty() and (not waves.is_empty() or not parsed_elevation.is_empty()):
			push_error("physical response requires initial source actors on flat ground")
			return null
	var participation_memory: Variant = {}
	if int(sv) >= 20:
		participation_memory = Participation.parse_memory(d["civil_participation_memory"], initial_units, ruleset.civil_participation_policy == Participation.POLICY)
		if participation_memory == null: return null
		if ruleset.civil_participation_policy != "none" and (not waves.is_empty() or not parsed_elevation.is_empty()):
			push_error("civil participation requires initial source actors on flat ground")
			return null
	var result := RtScenarioDef.new()
	result.schema_version = int(sv)
	result.id = parsed_id
	result.ruleset_id = ruleset_id_value
	result.width = w
	result.height = h
	result.objective = objective_value
	result.escape_actor_id = parsed_escape_actor_id
	result.terrain = terrain_array
	if int(sv) >= 3:
		result.tile_metadata = parsed_tile_metadata
	if int(sv) >= 10:
		result.navigation_policy = String(parsed_navigation_policy)
	if int(sv) >= 13:
		result.elevation = parsed_elevation
	if int(sv) >= 14:
		result.lightness_links = parsed_lightness_links
	result.has_lightness_links = d.has("lightness_links")
	result.units = initial_units
	result.reinforcements = waves
	result.civil_response_plan = response_plan
	result.civil_participation_memory = participation_memory
	return result


static func _tile_metadata(value: Variant, rows: Array[String], width_value: int,
		height_value: int, scenario_version: int) -> Variant:
	var metadata_keys: Array = TILE_METADATA_KEYS_V12 if scenario_version >= 12 else TILE_METADATA_KEYS
	if not Schema.exact_keys(value, metadata_keys, metadata_keys,
		"scenario.tile_metadata"):
		return null
	var raw: Dictionary = value
	var traversal_value: Variant = raw["traversal_costs"]
	var cover_value: Variant = raw["cover_cells"]
	if typeof(traversal_value) != TYPE_ARRAY or traversal_value.size() > width_value * height_value:
		push_error("scenario.tile_metadata.traversal_costs 必须是有限数组")
		return null
	if typeof(cover_value) != TYPE_ARRAY or cover_value.size() > width_value * height_value:
		push_error("scenario.tile_metadata.cover_cells 必须是有限数组")
		return null
	var traversal_costs: Array[Dictionary] = []
	var seen_traversal_cells: Dictionary = {}
	for index in traversal_value.size():
		var item: Variant = traversal_value[index]
		if not Schema.exact_keys(item, TRAVERSAL_COST_KEYS, TRAVERSAL_COST_KEYS,
			"scenario.tile_metadata.traversal_costs[%d]" % index):
			return null
		var entry: Dictionary = item
		var cell: Variant = Schema.coordinate(entry["cell"], width_value, height_value,
			"scenario.tile_metadata.traversal_costs[%d].cell" % index)
		var cost: Variant = Schema.integer(entry["cost"], 1, 1000000,
			"scenario.tile_metadata.traversal_costs[%d].cost" % index)
		if cell == null or cost == null:
			return null
		if not _metadata_cell_open(rows, cell):
			push_error("scenario.tile_metadata.traversal_costs[%d] must name an open cell and positive cost" % index)
			return null
		var cell_key := _cell_key(cell)
		if seen_traversal_cells.has(cell_key):
			push_error("scenario.tile_metadata.traversal_costs has duplicate cell '%s'" % cell_key)
			return null
		seen_traversal_cells[cell_key] = true
		traversal_costs.append({"cell": cell, "cost": int(cost)})
	traversal_costs.sort_custom(func(left: Dictionary, right: Dictionary) -> bool:
		return _metadata_cell_precedes(left, right))
	var cover_cells: Array[Dictionary] = []
	var seen_cover_cells: Dictionary = {}
	for index in cover_value.size():
		var item: Variant = cover_value[index]
		if not Schema.exact_keys(item, COVER_CELL_KEYS, COVER_CELL_KEYS,
			"scenario.tile_metadata.cover_cells[%d]" % index):
			return null
		var entry: Dictionary = item
		var obstacle_key: Variant = Schema.simple_id(entry["obstacle_key"],
			"scenario.tile_metadata.cover_cells[%d].obstacle_key" % index)
		var cell: Variant = Schema.coordinate(entry["cell"], width_value, height_value,
			"scenario.tile_metadata.cover_cells[%d].cell" % index)
		var modifiers: Variant = _cover_source_modifiers(entry["source_modifiers"], index)
		if obstacle_key == null or cell == null or modifiers == null:
			return null
		if not _metadata_cell_open(rows, cell):
			push_error("scenario.tile_metadata.cover_cells[%d] must name an open use cell" % index)
			return null
		var cell_key := _cell_key(cell)
		if seen_cover_cells.has(cell_key):
			push_error("scenario.tile_metadata.cover_cells has duplicate cell '%s'" % cell_key)
			return null
		seen_cover_cells[cell_key] = true
		cover_cells.append({"obstacle_key": String(obstacle_key), "cell": cell,
			"source_modifiers": modifiers})
	cover_cells.sort_custom(func(left: Dictionary, right: Dictionary) -> bool:
		return _metadata_cell_precedes(left, right))
	var parsed := {"traversal_costs": traversal_costs, "cover_cells": cover_cells}
	if scenario_version >= 12:
		var walk_costs: Variant = _walk_costs(raw["walk_costs_bp"], rows, width_value, height_value)
		if walk_costs == null:
			return null
		parsed["walk_costs_bp"] = walk_costs
	return parsed


static func _walk_costs(value: Variant, rows: Array[String], width_value: int,
		height_value: int) -> Variant:
	if typeof(value) != TYPE_ARRAY or value.size() > width_value * height_value:
		push_error("scenario.tile_metadata.walk_costs_bp must be a bounded array")
		return null
	var parsed: Array[Dictionary] = []
	var seen: Dictionary = {}
	for index in value.size():
		var label := "scenario.tile_metadata.walk_costs_bp[%d]" % index
		var item: Variant = value[index]
		if not Schema.exact_keys(item, WALK_COST_KEYS, WALK_COST_KEYS, label):
			return null
		var entry: Dictionary = item
		var cell: Variant = Schema.coordinate(entry["cell"], width_value, height_value, label + ".cell")
		var cost_bp: Variant = Schema.integer(entry["cost_bp"], 1, 1000000, label + ".cost_bp")
		if cell == null or cost_bp == null:
			return null
		if not _metadata_cell_open(rows, cell):
			push_error("%s must name an open cell" % label)
			return null
		var key := _cell_key(cell)
		if seen.has(key):
			push_error("scenario.tile_metadata.walk_costs_bp has duplicate cell '%s'" % key)
			return null
		seen[key] = true
		parsed.append({"cell": cell, "cost_bp": int(cost_bp)})
	parsed.sort_custom(func(left: Dictionary, right: Dictionary) -> bool:
		return _metadata_cell_precedes(left, right))
	return parsed


static func _walk_durations_bounded(metadata: Dictionary, ruleset: RtRulesetDef,
		initial_units: Array[Dictionary], waves: Array, elevation_value: Dictionary) -> bool:
	# Include the default even when every authored cell is faster. This deliberately
	# conservative bound also protects a future unlisted open cell in this content.
	var maximum_cost_bp := 10000
	for entry in metadata["walk_costs_bp"]:
		maximum_cost_bp = maxi(maximum_cost_bp, int(entry["cost_bp"]))
	var maximum_extra := 0
	for link in elevation_value.get("stair_links", []):
		maximum_extra = maxi(maximum_extra, int(link["extra_ticks"]))
	var all_units: Array = initial_units.duplicate()
	for wave in waves:
		all_units.append_array(wave["units"])
	for unit in all_units:
		if ruleset.move_ticks_per_cell * maximum_cost_bp + 10000 * maximum_extra \
				> 1000000 * int(unit["move_rate_bp"]):
			push_error("scenario unit '%s' walk duration exceeds 1000000 ticks" % String(unit["unit_id"]))
			return false
	return true


static func _elevation(value: Variant, rows: Array[String], width_value: int,
		height_value: int, version: int = 13) -> Variant:
	var keys: Array = ELEVATION_KEYS + ["void_cells"] if version >= 14 else ELEVATION_KEYS
	if not Schema.exact_keys(value, keys, keys, "scenario.elevation"):
		return null
	var raw: Dictionary = value
	var heights: Variant = _elevation_matrix(raw["height_rows"], width_value, height_value, 1,
		"scenario.elevation.height_rows")
	var tops: Variant = _elevation_matrix(raw["blocker_top_rows"], width_value, height_value, 512,
		"scenario.elevation.blocker_top_rows")
	if heights == null or tops == null:
		return null
	var void_cells: Array = []
	var seen_voids: Dictionary = {}
	if version >= 14:
		if typeof(raw["void_cells"]) != TYPE_ARRAY or raw["void_cells"].size() > width_value * height_value:
			push_error("scenario.elevation.void_cells must be a bounded array")
			return null
		for raw_cell: Variant in raw["void_cells"]:
			var cell: Variant = Schema.coordinate(raw_cell, width_value, height_value, "scenario.elevation.void_cells")
			if cell == null:
				return null
			var key := _cell_key(cell)
			if seen_voids.has(key) or rows[int(cell[1])].unicode_at(int(cell[0])) != 35 \
					or int(heights[int(cell[1])][int(cell[0])]) != 0 or int(tops[int(cell[1])][int(cell[0])]) != 0:
				push_error("scenario.elevation.void_cells require unique nonstanding # cells with height/top zero")
				return null
			seen_voids[key] = true
			void_cells.append(cell)
		void_cells.sort_custom(func(a: Array, b: Array) -> bool:
			return _metadata_cell_precedes({"cell": a}, {"cell": b}))
	var open_count := 0
	for y in height_value:
		for x in width_value:
			var top := int(tops[y][x])
			if rows[y].unicode_at(x) != 35:
				open_count += 1
				if top != 0:
					push_error("scenario.elevation.blocker_top_rows open cells must be zero")
					return null
			elif not seen_voids.has("%d,%d" % [x, y]) and top <= int(heights[y][x]) * 128:
				push_error("scenario.elevation.blocker_top_rows blocked cells must exceed floor height")
				return null
	var links_value: Variant = raw["stair_links"]
	if typeof(links_value) != TYPE_ARRAY or links_value.size() > 4 * open_count:
		push_error("scenario.elevation.stair_links must be a bounded array")
		return null
	var links: Array[Dictionary] = []
	var seen: Dictionary = {}
	for index in links_value.size():
		var label := "scenario.elevation.stair_links[%d]" % index
		var item: Variant = links_value[index]
		if not Schema.exact_keys(item, STAIR_LINK_KEYS, STAIR_LINK_KEYS, label):
			return null
		var entry: Dictionary = item
		var from_cell: Variant = Schema.coordinate(entry["from"], width_value, height_value, label + ".from")
		var to_cell: Variant = Schema.coordinate(entry["to"], width_value, height_value, label + ".to")
		var extra: Variant = Schema.integer(entry["extra_ticks"], 0, 1000000, label + ".extra_ticks")
		if from_cell == null or to_cell == null or extra == null:
			return null
		if not _metadata_cell_open(rows, from_cell) or not _metadata_cell_open(rows, to_cell) \
				or not GridRules.is_cardinal_neighbor(from_cell, to_cell) \
				or absi(int(heights[int(from_cell[1])][int(from_cell[0])]) \
					- int(heights[int(to_cell[1])][int(to_cell[0])])) != 1:
			push_error("%s requires open cardinal endpoints at different heights" % label)
			return null
		var key := _cell_key(from_cell) + ">" + _cell_key(to_cell)
		if seen.has(key):
			push_error("scenario.elevation.stair_links has duplicate directed edge '%s'" % key)
			return null
		seen[key] = true
		links.append({"from": from_cell, "to": to_cell, "extra_ticks": int(extra)})
	links.sort_custom(func(left: Dictionary, right: Dictionary) -> bool:
		var left_from: Array = left["from"]
		var right_from: Array = right["from"]
		if left_from != right_from:
			return _metadata_cell_precedes({"cell": left_from}, {"cell": right_from})
		return _metadata_cell_precedes({"cell": left["to"]}, {"cell": right["to"]}))
	var result := {"height_rows": heights, "blocker_top_rows": tops, "stair_links": links}
	if version >= 14:
		result["void_cells"] = void_cells
	return result


static func _lightness_links(value: Variant, board: Dictionary) -> Variant:
	if typeof(value) != TYPE_ARRAY or value.is_empty() or value.size() > 32:
		push_error("scenario.lightness_links must contain 1..32 authored links")
		return null
	var keys := ["id", "from", "to", "ability_tag", "arc_z", "ceiling_z"]
	var result: Array[Dictionary] = []
	var seen: Dictionary = {}
	for raw: Variant in value:
		if not Schema.exact_keys(raw, keys, keys, "scenario.lightness_links"):
			return null
		var link_id: Variant = Schema.simple_id(raw["id"], "lightness_link.id")
		var tag: Variant = Schema.simple_id(raw["ability_tag"], "lightness_link.ability_tag")
		var from_cell: Variant = Schema.coordinate(raw["from"], int(board["width"]), int(board["height"]), "lightness_link.from")
		var to_cell: Variant = Schema.coordinate(raw["to"], int(board["width"]), int(board["height"]), "lightness_link.to")
		var arc: Variant = Schema.integer(raw["arc_z"], 1, 1024, "lightness_link.arc_z")
		var ceiling: Variant = Schema.integer(raw["ceiling_z"], 1, 4096, "lightness_link.ceiling_z")
		for item: Variant in [link_id, tag, from_cell, to_cell, arc, ceiling]:
			if item == null:
				return null
		if seen.has(link_id) or not GridRules.is_walkable(board, from_cell) or not GridRules.is_walkable(board, to_cell):
			push_error("scenario.lightness_links require unique ids and standing endpoints")
			return null
		var dx := absi(int(from_cell[0]) - int(to_cell[0]))
		var dy := absi(int(from_cell[1]) - int(to_cell[1]))
		if (dx == 0) == (dy == 0) or dx + dy > 8:
			push_error("scenario.lightness_links require a straight cardinal span of 1..8 cells")
			return null
		var link := {"id": String(link_id), "from": from_cell, "to": to_cell,
			"ability_tag": String(tag), "arc_z": int(arc), "ceiling_z": int(ceiling)}
		# The first authored-link policy has the 18-tick reference curve. Actual cards
		# repeat the same swept validation with their own accepted duration at start.
		var clearance := TraversalGeometry.validate_link(board, link, 18)
		if not bool(clearance["ok"]):
			push_error("scenario.lightness_links: " + String(clearance["diagnostic"]))
			return null
		seen[link_id] = true
		result.append(link)
	result.sort_custom(func(a: Dictionary, b: Dictionary) -> bool: return String(a["id"]) < String(b["id"]))
	return result


static func _elevation_matrix(value: Variant, width_value: int, height_value: int,
		maximum: int, label: String) -> Variant:
	if typeof(value) != TYPE_ARRAY or value.size() != height_value:
		push_error("%s must have exactly height rows" % label)
		return null
	var parsed: Array = []
	for y in height_value:
		var row: Variant = value[y]
		if typeof(row) != TYPE_ARRAY or row.size() != width_value:
			push_error("%s[%d] must have exactly width cells" % [label, y])
			return null
		var parsed_row: Array[int] = []
		for x in width_value:
			var cell: Variant = Schema.integer(row[x], 0, maximum, "%s[%d][%d]" % [label, y, x])
			if cell == null:
				return null
			parsed_row.append(int(cell))
		parsed.append(parsed_row)
	return parsed


static func _cover_source_modifiers(value: Variant, index: int) -> Variant:
	if not Schema.exact_keys(value, COVER_SOURCE_MODIFIER_KEYS, COVER_SOURCE_MODIFIER_KEYS,
		"scenario.tile_metadata.cover_cells[%d].source_modifiers" % index):
		return null
	var raw: Dictionary = value
	var defense: Variant = Schema.integer(raw["defense_flat"], 0, 10000,
		"scenario.tile_metadata.cover_cells[%d].source_modifiers.defense_flat" % index)
	var evasion: Variant = Schema.integer(raw["evasion_bp"], 0, 10000,
		"scenario.tile_metadata.cover_cells[%d].source_modifiers.evasion_bp" % index)
	if defense == null or evasion == null or (int(defense) == 0 and int(evasion) == 0):
		push_error("scenario.tile_metadata.cover_cells[%d] requires a nonzero supported source modifier" % index)
		return null
	return {"defense_flat": int(defense), "evasion_bp": int(evasion)}


static func _metadata_cell_open(rows: Array[String], cell: Array) -> bool:
	return String(rows[int(cell[1])]).unicode_at(int(cell[0])) != 35


static func _metadata_cell_precedes(left: Dictionary, right: Dictionary) -> bool:
	var left_cell: Array = left["cell"]
	var right_cell: Array = right["cell"]
	if int(left_cell[1]) != int(right_cell[1]):
		return int(left_cell[1]) < int(right_cell[1])
	return int(left_cell[0]) < int(right_cell[0])


static func _terrain(value: Variant, width_value: int, height_value: int) -> Variant:
	if typeof(value) != TYPE_ARRAY or value.size() != height_value:
		push_error("scenario.terrain 必须恰有 height 行")
		return null
	var rows: Array[String] = []
	for y in height_value:
		var row: Variant = value[y]
		if typeof(row) != TYPE_STRING or String(row).length() != width_value:
			push_error("scenario.terrain[%d] 必须是 width 个 ASCII 地形符号" % y)
			return null
		for x in width_value:
			if String(row).unicode_at(x) not in [46, 35, 69]:
				push_error("scenario.terrain[%d][%d] 必须是 '.', '#', 或 'E'" % [y, x])
				return null
		rows.append(String(row))
	return rows


static func _open_cells(rows: Array[String], width_value: int, height_value: int) -> Dictionary:
	var result: Dictionary = {}
	for y in height_value:
		for x in width_value:
			if rows[y].unicode_at(x) != 35:
				result["%d,%d" % [x, y]] = true
	return result


static func _retaliation_sources_valid(initial: Array, waves: Array, ruleset: RtRulesetDef) -> bool:
	if ruleset.civilian_retaliation_policy == "none":
		return true
	var by_id: Dictionary = {}
	var units: Array = initial.duplicate()
	for unit: Dictionary in initial:
		by_id[unit["unit_id"]] = unit
	for wave: Dictionary in waves:
		units.append_array(wave["units"])
	var found := false
	for unit: Dictionary in units:
		if not unit.has("retaliation_trigger_actor_id"):
			continue
		var trigger: String = unit["retaliation_trigger_actor_id"]
		if not by_id.has(trigger) or by_id[trigger]["side"] != "player":
			push_error("civilian retaliation trigger must name an initial player-side actor")
			return false
		found = true
	if not found and ruleset.civil_participation_policy == Participation.POLICY:
		return true # A genuine officer-only encounter has no waiting bystander.
	if not found:
		push_error("civilian retaliation ruleset requires an explicitly bound NPC")
	return found


static func _parse_unit(raw: Variant, scenario_version: int, width_value: int, height_value: int,
		open_cells: Dictionary,
		ruleset_id_value: String, ruleset: RtRulesetDef, decks: Dictionary, label: String) -> Variant:
	var allowed_unit_keys: Array = UNIT_ALLOWED_KEYS_V1 if scenario_version == LEGACY_SCHEMA_VERSION \
	else UNIT_ALLOWED_KEYS_V2 if scenario_version < 4 else (
		UNIT_ALLOWED_KEYS_V9 if scenario_version >= 9 else (UNIT_ALLOWED_KEYS_V8 if scenario_version >= 8 else (
		UNIT_ALLOWED_KEYS_V7 if scenario_version >= 7 else (
		UNIT_ALLOWED_KEYS_V6 if scenario_version >= 6 else (
			UNIT_ALLOWED_KEYS_V5 if scenario_version >= 5 else UNIT_ALLOWED_KEYS_V4)))))
	if scenario_version >= 12:
		allowed_unit_keys = UNIT_ALLOWED_KEYS_V12
	if scenario_version >= 14:
		allowed_unit_keys = UNIT_ALLOWED_KEYS_V12 + ["lightness_tags"]
	if scenario_version >= 15:
		allowed_unit_keys = allowed_unit_keys + ["npc_role_profile"]
	if scenario_version >= 16:
		allowed_unit_keys = allowed_unit_keys + [SourceAttack.PROFILE_KEY]
	if scenario_version >= 17:
		allowed_unit_keys = allowed_unit_keys + ["passive_reactions"]
	if scenario_version >= 18:
		allowed_unit_keys = allowed_unit_keys + ["retaliation_trigger_actor_id"]
	if scenario_version >= 20:
		allowed_unit_keys = allowed_unit_keys + ["civil_participation"]
	var required_unit_keys: Array = UNIT_REQUIRED_KEYS
	if ruleset.movement_policy != "fixed":
		required_unit_keys = UNIT_REQUIRED_KEYS + ["move_rate_bp"]
	if scenario_version in [14, 15] or ruleset.lightness_policy == "authored_link_v1":
		required_unit_keys = required_unit_keys + ["lightness_tags"]
	if ruleset.passive_reaction_policy == "ordered_sources_v1":
		if scenario_version < 17 or raw.has("passive_reaction"):
			push_error(label + " ordered reactions require scenario17 and exclude single passive")
			return null
		required_unit_keys = required_unit_keys + ["passive_reactions"]
	if not Schema.exact_keys(raw, allowed_unit_keys, required_unit_keys, label):
		return null
	var lightness_tags: Array[String] = []
	if raw.has("lightness_tags"):
		if ruleset.lightness_policy != "authored_link_v1":
			push_error("%s.lightness_tags requires the lightness policy" % label)
			return null
		if typeof(raw["lightness_tags"]) != TYPE_ARRAY or raw["lightness_tags"].size() > 16:
			push_error("%s.lightness_tags must be a bounded array" % label)
			return null
		for raw_tag: Variant in raw["lightness_tags"]:
			var tag: Variant = Schema.simple_id(raw_tag, label + ".lightness_tags")
			if tag == null or lightness_tags.has(String(tag)):
				push_error("%s.lightness_tags must be unique capability ids" % label)
				return null
			lightness_tags.append(String(tag))
		lightness_tags.sort()
	var move_rate_bp: Variant = 0
	if ruleset.movement_policy != "fixed":
		move_rate_bp = Schema.integer(raw["move_rate_bp"], 1, 1000000, "%s.move_rate_bp" % label)
		if move_rate_bp == null:
			return null
	elif raw.has("move_rate_bp"):
		push_error("%s.move_rate_bp requires terrain_average_v1 or terrain_stairs_v1" % label)
		return null
	var unit_id: Variant = Schema.simple_id(raw["unit_id"], "%s.unit_id" % label)
	var side: Variant = Schema.enum_string(raw["side"], PackedStringArray(["player", "enemy"]), "%s.side" % label)
	var cell: Variant = Schema.coordinate(raw["cell"], width_value, height_value, "%s.cell" % label)
	var deck_id: Variant = Schema.namespaced_id(raw["deck_id"], "rt.deck.", "%s.deck_id" % label)
	var control: Variant = Schema.enum_string(raw["control_mode"], PackedStringArray(["manual", "assist", "auto", "npc"]), "%s.control_mode" % label)
	var stats: Variant = _stats(raw["stats"], ruleset, scenario_version, "%s.stats" % label)
	var initial_momentum: Variant = Schema.integer(raw.get("initial_momentum", 0),
		0, 100, "%s.initial_momentum" % label)
	var target_roles: Variant = _target_roles(raw.get("target_roles", []), "%s.target_roles" % label)
	var source_attack_status_allowed: bool = scenario_version >= 16 \
		and ruleset.schema_version >= 13 and ruleset.enabled_effect_kinds.has(SourceAttack.EFFECT_KIND) \
		and raw.has(SourceAttack.PROFILE_KEY)
	var source_status_ids: Variant = _source_status_ids(raw.get("source_status_ids", []),
		"%s.source_status_ids" % label, source_attack_status_allowed)
	var element_resists_bp: Variant = ElementRules.normalize_resists(raw.get("element_resists_bp", {}),
		"%s.element_resists_bp" % label)
	var flat_damage_reduction: Variant = 0
	if raw.has("flat_damage_reduction"):
		flat_damage_reduction = Schema.integer(raw["flat_damage_reduction"], 0, 1000000,
			"%s.flat_damage_reduction" % label)
	var qi_regen_per_legacy_turn: Variant = 0
	if raw.has("qi_regen_per_legacy_turn"):
		qi_regen_per_legacy_turn = Schema.integer(raw["qi_regen_per_legacy_turn"], 0, 1000000,
			"%s.qi_regen_per_legacy_turn" % label)
	var control_toughness_profile: Variant = {}
	if raw.has("control_toughness_profile"):
		control_toughness_profile = _control_toughness_profile(raw["control_toughness_profile"],
			"%s.control_toughness_profile" % label)
	var passive_reaction: Variant = null
	if raw.has("passive_reaction"):
		passive_reaction = PassiveRules.parse_profile(raw["passive_reaction"], ruleset.enabled_effect_kinds,
			"%s.passive_reaction" % label)
	var passive_reactions: Variant = null
	if raw.has("passive_reactions"):
		passive_reactions = PassiveRules.parse_reactions(raw["passive_reactions"], ruleset,
			"%s.passive_reactions" % label)
		if passive_reactions == null:
			return null
	var hit_effects: Variant = null
	if raw.has("hit_effects"):
		hit_effects = HitEffectRules.parse_profile(raw["hit_effects"], ruleset.enabled_effect_kinds,
			"%s.hit_effects" % label)
	for value in [unit_id, side, cell, deck_id, control, stats, initial_momentum, target_roles,
		source_status_ids, element_resists_bp, flat_damage_reduction,
		qi_regen_per_legacy_turn, control_toughness_profile]:
		if value == null:
			return null
	if not (element_resists_bp as Dictionary).is_empty() \
			and not ruleset.enabled_effect_kinds.has("elemental_damage"):
		push_error("%s.element_resists_bp requires the elemental_damage ruleset gate" % label)
		return null
	if raw.has("flat_damage_reduction") \
			and not ruleset.enabled_effect_kinds.has("flat_damage_reduction"):
		push_error("%s.flat_damage_reduction requires the flat_damage_reduction ruleset gate" % label)
		return null
	if raw.has("qi_regen_per_legacy_turn") or raw.has("control_toughness_profile"):
		if ruleset.legacy_turn_ticks < 1:
			push_error("%s source per-turn effects require ruleset.legacy_turn_ticks" % label)
			return null
	if raw.has("control_toughness_profile"):
		if not ruleset.enabled_effect_kinds.has("control_toughness"):
			push_error("%s.control_toughness_profile requires the control_toughness ruleset gate" % label)
			return null
		if not (source_status_ids as Array).has(String(control_toughness_profile["source_status_id"])):
			push_error("%s.control_toughness_profile source status must be present in source_status_ids" % label)
			return null
	if raw.has("passive_reaction") and passive_reaction == null:
		return null
	if raw.has("hit_effects") and hit_effects == null:
		return null
	if not decks.has(deck_id) or String(decks[deck_id].ruleset_id) != ruleset_id_value:
		push_error("%s 引用未知或不匹配 ruleset 的 deck_id '%s'" % [label, deck_id])
		return null
	if not open_cells.has(_cell_key(cell)):
		push_error("%s 出生格不可通行" % label)
		return null
	var npc_role_profile: Variant = {}
	if raw.has("npc_role_profile"):
		if String(control) != "npc":
			push_error("%s.npc_role_profile requires initial npc control" % label)
			return null
		npc_role_profile = _npc_role_profile(raw["npc_role_profile"], width_value, height_value,
			open_cells, cell, "%s.npc_role_profile" % label)
		if npc_role_profile == null:
			return null
	var result := {"unit_id": unit_id, "side": side, "cell": cell, "deck_id": deck_id,
		"control_mode": control, "stats": stats, "initial_momentum": initial_momentum}
	if ruleset.civil_participation_policy == Participation.POLICY and String(side) == "enemy":
		var participation: Variant = Schema.enum_string(raw.get("civil_participation"), ["hostile", "neutral_until_attacked"], label + ".civil_participation")
		if participation == null or String(control) != "npc": return null
		if (participation == "neutral_until_attacked") != raw.has("retaliation_trigger_actor_id"):
			push_error(label + " neutral participation requires a trigger; hostile participation forbids it")
			return null
		result["civil_participation"] = participation
	elif raw.has("civil_participation"):
		push_error(label + " participation profile requires an opted-in enemy NPC")
		return null
	if raw.has("retaliation_trigger_actor_id"):
		if ruleset.civilian_retaliation_policy != "player_offensive_start_v1" \
				or String(side) != "enemy" or String(control) != "npc":
			push_error(label + " retaliation trigger requires an opted-in enemy NPC")
			return null
		var trigger: Variant = Schema.simple_id(raw["retaliation_trigger_actor_id"], label + ".retaliation_trigger_actor_id")
		if trigger == null:
			return null
		result["retaliation_trigger_actor_id"] = trigger
	if raw.has("lightness_tags"):
		result["lightness_tags"] = lightness_tags
	if raw.has("npc_role_profile"):
		result["npc_role_profile"] = npc_role_profile
	if ruleset.movement_policy != "fixed":
		result["move_rate_bp"] = int(move_rate_bp)
	if raw.has("passive_reaction"):
		result["passive_reaction"] = passive_reaction
	if raw.has("passive_reactions"):
		result["passive_reactions"] = passive_reactions
	if raw.has("hit_effects"):
		result["hit_effects"] = hit_effects
	if not (target_roles as Array).is_empty():
		result["target_roles"] = target_roles
	if not (source_status_ids as Array).is_empty():
		result["source_status_ids"] = source_status_ids
	if not (element_resists_bp as Dictionary).is_empty():
		result["element_resists_bp"] = element_resists_bp
	if raw.has("flat_damage_reduction"):
		result["flat_damage_reduction"] = int(flat_damage_reduction)
	if raw.has("qi_regen_per_legacy_turn"):
		result["qi_regen_per_legacy_turn"] = int(qi_regen_per_legacy_turn)
	if raw.has("control_toughness_profile"):
		result["control_toughness_profile"] = control_toughness_profile
	if raw.has(SourceAttack.PROFILE_KEY):
		var parsed_source_profile: Variant = SourceAttack.parse_profile(raw[SourceAttack.PROFILE_KEY], label)
		if parsed_source_profile == null:
			return null
		result[SourceAttack.PROFILE_KEY] = parsed_source_profile
		var source_diagnostic := SourceAttack.actor_diagnostic(result,
			ruleset.schema_version >= 13 and ruleset.enabled_effect_kinds.has(SourceAttack.EFFECT_KIND))
		if not source_diagnostic.is_empty():
			push_error("%s: %s" % [label, source_diagnostic])
			return null
	return result


static func _npc_role_profile(value: Variant, width_value: int, height_value: int,
		open_cells: Dictionary, spawn_cell: Array, label: String) -> Variant:
	if not Schema.exact_keys(value, NPC_ROLE_PROFILE_KEYS, NPC_ROLE_PROFILE_KEYS, label):
		return null
	var raw: Dictionary = value
	var policy: Variant = Schema.enum_string(raw["policy"],
		PackedStringArray(["gatekeeper_v1", "ranged_post_v1"]), label + ".policy")
	var minimum: Variant = Schema.integer(raw["min_range"], 1, 4096, label + ".min_range")
	var preferred: Variant = Schema.integer(raw["preferred_range"], 1, 4096, label + ".preferred_range")
	var home: Variant = Schema.coordinate(raw["home_cell"], width_value, height_value, label + ".home_cell")
	if policy == null or minimum == null or preferred == null or home == null:
		return null
	if int(minimum) > int(preferred) or (String(policy) == "gatekeeper_v1" and (
			int(minimum) != 1 or int(preferred) != 1)) or (
			String(policy) == "ranged_post_v1" and int(minimum) < 2):
		push_error("%s has incompatible role range tuning" % label)
		return null
	if typeof(raw["allowed_cells"]) != TYPE_ARRAY or raw["allowed_cells"].is_empty() \
			or raw["allowed_cells"].size() > open_cells.size():
		push_error("%s.allowed_cells must be a nonempty bounded region" % label)
		return null
	var cells: Array = []
	for raw_cell: Variant in raw["allowed_cells"]:
		var parsed: Variant = Schema.coordinate(raw_cell, width_value, height_value, label + ".allowed_cells")
		if parsed == null:
			return null
		if not open_cells.has(_cell_key(parsed)) or cells.has(parsed):
			push_error("%s.allowed_cells must be unique passable cells" % label)
			return null
		cells.append(parsed)
	if not cells.has(home) or not cells.has(spawn_cell):
		push_error("%s region must contain home and spawn" % label)
		return null
	cells.sort_custom(func(a: Array, b: Array) -> bool:
		return int(a[0]) < int(b[0]) or (int(a[0]) == int(b[0]) and int(a[1]) < int(b[1])))
	return {"policy": String(policy), "allowed_cells": cells, "home_cell": home,
		"min_range": int(minimum), "preferred_range": int(preferred)}


static func _role_regions_valid(initial_units: Array, waves: Array, elevation_value: Dictionary,
		ruleset: RtRulesetDef) -> bool:
	var all_units: Array = initial_units.duplicate()
	for wave: Dictionary in waves:
		all_units.append_array(wave["units"])
	for unit: Dictionary in all_units:
		if not unit.has("npc_role_profile"):
			continue
		var profile: Dictionary = unit["npc_role_profile"]
		var cells: Array = profile["allowed_cells"]
		var home: Array = profile["home_cell"]
		var rows: Array = elevation_value.get("height_rows", [])
		if rows.is_empty() and ruleset.npc_action_policy != "flat_roles_ready_v1":
			push_error("npc_role_profile requires authored elevation")
			return false
		if not rows.is_empty():
			var expected_height := int(rows[int(home[1])][int(home[0])])
			for cell: Array in cells:
				if int(rows[int(cell[1])][int(cell[0])]) != expected_height:
					push_error("npc_role_profile region must remain at one standing height")
					return false
		var reached: Array = [home]
		var frontier: Array = [home]
		while not frontier.is_empty():
			var current: Array = frontier.pop_back()
			for delta: Array in [[-1, 0], [0, -1], [0, 1], [1, 0]]:
				var next: Array = [int(current[0]) + int(delta[0]), int(current[1]) + int(delta[1])]
				if cells.has(next) and not reached.has(next):
					reached.append(next)
					frontier.append(next)
		if reached.size() != cells.size():
			push_error("npc_role_profile region must be cardinal-connected")
			return false
	return true


static func _control_toughness_profile(value: Variant, label: String) -> Variant:
	if not Schema.exact_keys(value, CONTROL_TOUGHNESS_PROFILE_KEYS, CONTROL_TOUGHNESS_PROFILE_KEYS,
		label):
		return null
	var raw: Dictionary = value
	var source_status_id: Variant = Schema.namespaced_id(raw["source_status_id"], "status.",
		"%s.source_status_id" % label)
	var threshold: Variant = Schema.integer(raw["threshold"], 1, 1000000,
		"%s.threshold" % label)
	var gain_per_attempt: Variant = Schema.integer(raw["gain_per_attempt"], 1, 1000000,
		"%s.gain_per_attempt" % label)
	var decay_per_legacy_turn: Variant = Schema.integer(raw["decay_per_legacy_turn"], 0, 1000000,
		"%s.decay_per_legacy_turn" % label)
	for field_value: Variant in [source_status_id, threshold, gain_per_attempt, decay_per_legacy_turn]:
		if field_value == null:
			return null
	return {"source_status_id": String(source_status_id), "threshold": int(threshold),
		"gain_per_attempt": int(gain_per_attempt),
		"decay_per_legacy_turn": int(decay_per_legacy_turn)}


static func _target_roles(value: Variant, label: String) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("%s 必须是字符串数组" % label)
		return null
	var result: Array[String] = []
	var seen: Dictionary = {}
	for index in value.size():
		var role: Variant = Schema.enum_string(value[index], PackedStringArray(TARGET_ROLES),
			"%s[%d]" % [label, index])
		if role == null:
			return null
		if seen.has(role):
			push_error("%s 不得重复角色 '%s'" % [label, String(role)])
			return null
		seen[role] = true
		result.append(String(role))
	return result


static func _source_status_ids(value: Variant, label: String,
		allow_source_attack_status: bool = false) -> Variant:
	if typeof(value) != TYPE_ARRAY:
		push_error("%s must be an array of status.* IDs" % label)
		return null
	var result: Array[String] = []
	var seen: Dictionary = {}
	for index in (value as Array).size():
		var raw_status: Variant = (value as Array)[index]
		var status_id: Variant = null
		# The source's exact two-segment ID predates the RT three-segment grammar.
		# Only a versioned source-attack profile may carry it; old schemas and
		# every other status continue through the unchanged namespace validator.
		if allow_source_attack_status and typeof(raw_status) == TYPE_STRING \
				and String(raw_status) == "status.beishui":
			status_id = String(raw_status)
		else:
			status_id = Schema.namespaced_id(raw_status, "status.", "%s[%d]" % [label, index])
		if status_id == null:
			return null
		if seen.has(status_id):
			push_error("%s must not repeat '%s'" % [label, String(status_id)])
			return null
		seen[status_id] = true
		result.append(String(status_id))
	result.sort()
	return result


static func _stats(raw: Variant, ruleset: RtRulesetDef, scenario_version: int, label: String) -> Variant:
	var stat_keys: Array = STAT_KEYS_V5 if scenario_version >= 5 else (
		STAT_KEYS_V4 if scenario_version >= 4 else STAT_KEYS)
	if not Schema.exact_keys(raw, stat_keys, stat_keys, label):
		return null
	var hp_max: Variant = Schema.integer(raw["hp_max"], 1, 1000000, "%s.hp_max" % label)
	var qi_max: Variant = Schema.integer(raw["qi_max"], 0, ruleset.qi_cap, "%s.qi_max" % label)
	var poise_max: Variant = Schema.integer(raw["poise_max"], 1, 1000000, "%s.poise_max" % label)
	var hp: Variant = Schema.integer(raw["hp"], 1, 1000000, "%s.hp" % label)
	var qi: Variant = Schema.integer(raw["qi"], 0, 1000000, "%s.qi" % label)
	var poise: Variant = Schema.integer(raw["poise"], 0, 1000000, "%s.poise" % label)
	var attack: Variant = Schema.integer(raw["attack"], 0, 1000000, "%s.attack" % label)
	var defense: Variant = Schema.integer(raw["defense"], 0, 1000000, "%s.defense" % label)
	var evasion: Variant = 0
	var speed: Variant = 0
	if scenario_version >= 4:
		evasion = Schema.integer(raw["evasion"], 0, 1000000, "%s.evasion" % label)
	if scenario_version >= 5:
		speed = Schema.integer(raw["speed"], 0, 1000000, "%s.speed" % label)
	for value in [hp_max, qi_max, poise_max, hp, qi, poise, attack, defense, evasion, speed]:
		if value == null:
			return null
	if ruleset.action_speed_policy != "none" and int(speed) < 1:
		push_error("%s.speed must be positive when action_speed_policy is %s" % [label, ruleset.action_speed_policy])
		return null
	if int(hp) > int(hp_max) or int(qi) > int(qi_max) or int(poise) > int(poise_max):
		push_error("%s 当前资源超过上限" % label)
		return null
	var result := {"hp": hp, "hp_max": hp_max, "qi": qi, "qi_max": qi_max,
		"poise": poise, "poise_max": poise_max, "attack": attack, "defense": defense}
	if scenario_version >= 4:
		result["evasion"] = evasion
	if scenario_version >= 5:
		result["speed"] = speed
	return result


static func _parse_waves(raw: Variant, scenario_version: int, width_value: int, height_value: int,
		open_cells: Dictionary,
		ruleset_id_value: String, ruleset: RtRulesetDef, decks: Dictionary,
		seen_ids: Dictionary, initial_occupied: Dictionary) -> Variant:
	if typeof(raw) != TYPE_ARRAY or raw.size() > 32:
		push_error("scenario.reinforcements 必须是最多 32 波的数组")
		return null
	var result: Array[Dictionary] = []
	var last_tick := 0
	for wave_index in raw.size():
		var wave: Variant = raw[wave_index]
		if not Schema.exact_keys(wave, WAVE_KEYS, WAVE_KEYS, "scenario.reinforcements[%d]" % wave_index):
			return null
		var tick: Variant = Schema.integer(wave["at_tick"], 1, 1000000000, "reinforcement.at_tick")
		if tick == null or int(tick) <= last_tick:
			push_error("scenario.reinforcements at_tick 必须严格递增")
			return null
		if typeof(wave["units"]) != TYPE_ARRAY or wave["units"].is_empty() or wave["units"].size() > 16:
			push_error("reinforcement.units 必须是含 1..16 个单位的数组")
			return null
		var wave_units: Array[Dictionary] = []
		var wave_cells: Dictionary = {}
		for unit_index in wave["units"].size():
			var unit: Variant = _parse_unit(wave["units"][unit_index], scenario_version,
				width_value, height_value, open_cells,
				ruleset_id_value, ruleset, decks, "reinforcement.units[%d]" % unit_index)
			if unit == null:
				return null
			var unit_id: String = unit["unit_id"]
			var cell_key := _cell_key(unit["cell"])
			if seen_ids.has(unit_id):
				push_error("reinforcement unit_id 重复 '%s'" % unit_id)
				return null
			if wave_cells.has(cell_key) or initial_occupied.has(cell_key):
				push_error("reinforcement 出生格冲突 '%s'" % cell_key)
				return null
			seen_ids[unit_id] = true
			wave_cells[cell_key] = true
			wave_units.append(unit)
		last_tick = tick
		result.append({"at_tick": tick, "units": wave_units})
	return result


static func _objective_reachable(objective_value: String, rows: Array[String], width_value: int,
		height_value: int, unit_list: Array[Dictionary], elevation_value: Dictionary) -> bool:
	var start: Array = []
	for unit in unit_list:
		if unit["side"] == "player":
			start = unit["cell"]
			break
	var component := _flood(rows, width_value, height_value, start, elevation_value)
	for unit in unit_list:
		if not component.has(_cell_key(unit["cell"])):
			push_error("scenario.units 有无法连通的初始单位 '%s'" % unit["unit_id"])
			return false
	if objective_value in ["escape", "defeat_or_escape"]:
		var has_exit := false
		for y in height_value:
			for x in width_value:
				if rows[y].unicode_at(x) == 69 and component.has("%d,%d" % [x, y]):
					has_exit = true
		if not has_exit:
			push_error("escape scenario 的玩家单位无法抵达出口")
			return false
	else:
		for unit in unit_list:
			if unit["side"] != "player" and not component.has(_cell_key(unit["cell"])):
				push_error("defeat scenario 的敌方单位不可达")
				return false
	return true


static func _flood(rows: Array[String], width_value: int, height_value: int, start: Array,
		elevation_value: Dictionary) -> Dictionary:
	var visited: Dictionary = {}
	var pending: Array[Vector2i] = [Vector2i(start[0], start[1])]
	visited[_cell_key(start)] = true
	var directions: Array[Vector2i] = [Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP, Vector2i.DOWN]
	var cursor := 0
	var board := {"width": width_value, "height": height_value, "terrain": rows}
	if not elevation_value.is_empty():
		board["elevation"] = elevation_value.duplicate(true)
		board["elevation"]["policy"] = "h0_h1_stairs_v1"
	while cursor < pending.size():
		var current: Vector2i = pending[cursor]
		cursor += 1
		for direction in directions:
			var next := current + direction
			if next.x < 0 or next.y < 0 or next.x >= width_value or next.y >= height_value:
				continue
			if rows[next.y].unicode_at(next.x) == 35:
				continue
			if not GridRules.can_walk_edge(board, [current.x, current.y], [next.x, next.y]):
				continue
			var key := "%d,%d" % [next.x, next.y]
			if not visited.has(key):
				visited[key] = true
				pending.append(next)
	return visited


static func _cell_key(cell: Array) -> String:
	return "%d,%d" % [int(cell[0]), int(cell[1])]


func to_dict() -> Dictionary:
	var result := {"schema_version": schema_version, "id": id, "ruleset_id": ruleset_id,
		"width": width, "height": height, "objective": objective, "terrain": terrain.duplicate(),
		"units": units.duplicate(true), "reinforcements": reinforcements.duplicate(true)}
	if schema_version >= 19:
		result["civil_response_plan"] = civil_response_plan.duplicate(true)
	if schema_version >= 20:
		result["civil_participation_memory"] = civil_participation_memory.duplicate(true)
	if schema_version >= 18 and not escape_actor_id.is_empty():
		result["escape_actor_id"] = escape_actor_id
	if schema_version >= 3:
		result["tile_metadata"] = tile_metadata.duplicate(true)
	if schema_version >= 10:
		result["navigation_policy"] = navigation_policy
	if schema_version in [13, 14, 15] or not elevation.is_empty():
		result["elevation"] = elevation.duplicate(true)
	if schema_version in [14, 15] or has_lightness_links:
		result["lightness_links"] = lightness_links.duplicate(true)
	return result
