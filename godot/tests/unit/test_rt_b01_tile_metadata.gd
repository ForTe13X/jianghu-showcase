extends GutTest
## B01 tile facts are versioned and affect routing without changing RT time or combat.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt18_causeway_demo_v2"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const ScenarioDef = preload("res://labs/combat_rt_lab/runtime/rt_scenario_def.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const ObservationRules = preload("res://labs/combat_rt_lab/runtime/observation_rules.gd")
const GridRules = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")

const TILED_TERRAIN := ["....#....", "#...#..#.", ".........", "....#....", "....#...."]

var _content: Dictionary


func before_all() -> void:
	_content = ContentLoader.load_directory(CONTENT_DIR)
	assert_true(typeof(_content) == TYPE_DICTIONARY and not _content.is_empty(),
		"the existing RT demo bundle supplies validated rulesets and decks")


func test_v1_and_v2_scenarios_keep_their_existing_serialization_and_observation_shape() -> void:
	var source: RtScenarioDef = _source_scenario()
	if source == null:
		return
	assert_eq(source.schema_version, 1)
	var v1_round_trip: RtScenarioDef = ScenarioDef.from_dict(source.to_dict(),
		_content["rulesets"], _content["decks"])
	assert_not_null(v1_round_trip)
	assert_eq(v1_round_trip.to_dict(), source.to_dict())
	assert_false(v1_round_trip.to_dict().has("tile_metadata"))

	var v2_raw := source.to_dict()
	v2_raw["schema_version"] = 2
	var v2: RtScenarioDef = ScenarioDef.from_dict(v2_raw,
		_content["rulesets"], _content["decks"])
	assert_not_null(v2)
	if v2 == null:
		return
	assert_eq(v2.to_dict(), v2_raw, "schema-v2 round trip adds no fields")
	var v2_state: Variant = BattleFactory.begin(_content_with_scenario(v2), v2.id,
		"rt.battle.b01_tile_v2", 31)
	assert_true(typeof(v2_state) == TYPE_DICTIONARY)
	if typeof(v2_state) != TYPE_DICTIONARY:
		return
	var v2_observation: Dictionary = ObservationRules.observe(v2_state,
		String(v2.units[0]["unit_id"]))
	assert_eq(v2_observation["schema_version"], 2)
	assert_false(v2_observation["board"].has("tile_metadata"))


func test_v3_tile_metadata_round_trips_and_reaches_board_observation_as_source_data() -> void:
	var source: RtScenarioDef = _source_scenario()
	if source == null:
		return
	var positions := _two_open_unoccupied_cells(source)
	assert_eq(positions.size(), 2)
	if positions.size() != 2:
		return
	var raw := source.to_dict()
	raw["schema_version"] = 3
	raw["tile_metadata"] = {
		"traversal_costs": [{"cell": positions[0], "cost": 5}],
		"cover_cells": [{"obstacle_key": "source_cart", "cell": positions[1],
			"source_modifiers": {"defense_flat": 3, "evasion_bp": 800}}]}
	var parsed: RtScenarioDef = ScenarioDef.from_dict(raw,
		_content["rulesets"], _content["decks"])
	assert_not_null(parsed)
	if parsed == null:
		return
	assert_eq(parsed.to_dict(), raw)
	var runtime_state: Variant = BattleFactory.begin(_content_with_scenario(parsed), parsed.id,
		"rt.battle.b01_tile_v3", 31)
	assert_true(typeof(runtime_state) == TYPE_DICTIONARY)
	if typeof(runtime_state) != TYPE_DICTIONARY:
		return
	var state: Dictionary = runtime_state
	assert_eq(state["move_ticks_per_cell"], _content["rulesets"].values()[0].move_ticks_per_cell,
		"terrain effort does not change the ruleset's movement time")
	assert_eq(state["board"]["tile_metadata"], parsed.tile_metadata)
	var own_id := String(parsed.units[0]["unit_id"])
	assert_eq(state["actors"][own_id]["stats"], parsed.units[0]["stats"],
		"source cover metadata does not modify the actor's combat stats")
	var observation: Dictionary = ObservationRules.observe(state,
		own_id)
	assert_eq(observation["schema_version"], 3)
	assert_eq(observation["board"]["tile_metadata"], parsed.tile_metadata,
		"cover modifiers stay exposed as provenance; no combat stat is changed here")


func test_v3_rejects_duplicate_out_of_bounds_and_blocked_metadata_cells() -> void:
	var raw := _valid_v3_raw()
	if raw.is_empty():
		return
	var duplicate := raw.duplicate(true)
	var traversal: Array = duplicate["tile_metadata"]["traversal_costs"]
	traversal.append(traversal[0].duplicate(true))
	assert_null(_parse_scenario(duplicate), "duplicate traversal cells must fail closed")
	assert_push_error("duplicate cell")

	var outside := raw.duplicate(true)
	outside["tile_metadata"]["cover_cells"][0]["cell"] = [source_width(outside), 0]
	assert_null(_parse_scenario(outside), "out-of-bounds cover cells must fail closed")
	assert_push_error("cell.x")

	var blocked_cell := _blocked_cell(_source_scenario())
	assert_eq(blocked_cell.size(), 2, "the source scenario has a blocked tile for validation")
	if blocked_cell.size() != 2:
		return
	var blocked := raw.duplicate(true)
	blocked["tile_metadata"]["traversal_costs"][0]["cell"] = blocked_cell
	assert_null(_parse_scenario(blocked), "blocked terrain cells cannot carry traversal metadata")
	assert_push_error("open cell")

	var blocked_cover := raw.duplicate(true)
	blocked_cover["tile_metadata"]["cover_cells"][0]["cell"] = blocked_cell
	assert_null(_parse_scenario(blocked_cover), "cover use cells must be open")
	assert_push_error("open use cell")


func test_weighted_path_prefers_source_mud_detour_and_is_stable() -> void:
	var board := {"width": 9, "height": 5, "terrain": TILED_TERRAIN,
		"tile_metadata": {"traversal_costs": [{"cell": [2, 2], "cost": 5}], "cover_cells": []}}
	var first: Dictionary = GridRules.best_path(board, [0, 2], [[3, 2]])
	var second: Dictionary = GridRules.best_path(board, [0, 2], [[3, 2]])
	assert_eq(first, second, "same map inputs produce the same route")
	assert_eq(first.get("total_cost"), 5)
	assert_eq(first.get("steps"), 5)
	assert_false((first.get("positions", []) as Array).has([2, 2]),
		"the five-edge path around mud is cheaper than the three-edge path through it")
	assert_eq(GridRules.movement_cost(board, [2, 2]), 5)
	assert_eq(GridRules.movement_cost(board, [1, 2]), 1)


func test_occupancy_and_reservations_block_weighted_routes() -> void:
	var corridor := {"width": 3, "height": 1, "terrain": ["..."]}
	assert_eq(GridRules.best_path(corridor, [0, 0], [[2, 0]], ["1,0=occupant"]), {})
	assert_eq(GridRules.best_path(corridor, [0, 0], [[2, 0]], [], ["1,0=moving"]), {})
	assert_eq(GridRules.best_path(corridor, [0, 0], [[2, 0]], ["0,0=self"])
		.get("steps"), 2, "the path may begin in its actor's occupied start cell")


func test_cover_metadata_accessor_returns_source_profile_without_applying_it() -> void:
	var board := {"width": 2, "height": 1, "terrain": [".."], "tile_metadata": {
		"traversal_costs": [], "cover_cells": [{"obstacle_key": "cart", "cell": [1, 0],
			"source_modifiers": {"defense_flat": 3, "evasion_bp": 800}}]}}
	assert_eq(GridRules.cover_at(board, [1, 0]), board["tile_metadata"]["cover_cells"][0])
	assert_eq(GridRules.cover_at(board, [0, 0]), {})


func _source_scenario() -> RtScenarioDef:
	if _content.is_empty() or _content.get("scenarios", {}).is_empty():
		return null
	return _content["scenarios"].values()[0]


func _content_with_scenario(scenario: RtScenarioDef) -> Dictionary:
	var runtime_content := _content.duplicate()
	runtime_content["scenarios"] = _content["scenarios"].duplicate()
	runtime_content["scenarios"][scenario.id] = scenario
	return runtime_content


func _valid_v3_raw() -> Dictionary:
	var source: RtScenarioDef = _source_scenario()
	if source == null:
		return {}
	var positions := _two_open_unoccupied_cells(source)
	if positions.size() != 2:
		assert_eq(positions.size(), 2)
		return {}
	var raw := source.to_dict()
	raw["schema_version"] = 3
	raw["tile_metadata"] = {"traversal_costs": [{"cell": positions[0], "cost": 5}],
		"cover_cells": [{"obstacle_key": "source_cart", "cell": positions[1],
			"source_modifiers": {"defense_flat": 3, "evasion_bp": 800}}]}
	return raw


func _two_open_unoccupied_cells(scenario: RtScenarioDef) -> Array:
	var occupied: Dictionary = {}
	for unit in scenario.units:
		occupied[GridRules.cell_key(unit["cell"])] = true
	var found: Array = []
	for y in scenario.height:
		for x in scenario.width:
			var cell := [x, y]
			if scenario.terrain[y].substr(x, 1) != "#" and not occupied.has(GridRules.cell_key(cell)):
				found.append(cell)
				if found.size() == 2:
					return found
	return found


func _blocked_cell(scenario: RtScenarioDef) -> Array:
	for y in scenario.height:
		for x in scenario.width:
			if scenario.terrain[y].substr(x, 1) == "#":
				return [x, y]
	return []


func _parse_scenario(raw: Dictionary) -> RtScenarioDef:
	return ScenarioDef.from_dict(raw, _content["rulesets"], _content["decks"])


func source_width(raw: Dictionary) -> int:
	return int(raw["width"])
