extends GutTest
## Detached arrival rules. Locations, hazards and wanted values below are
## explicit test initialization; they do not claim an ordinary player journey.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const BAMBOO := "tile.qinghe.bamboo_road"
const FIELDS := "tile.qinghe.eastern_fields"


func _state(tile: String = BAMBOO, seed: int = 43) -> Dictionary:
	var state := World.new_hex_game(seed)
	state["player_tile"] = tile
	return state


func test_edge_offer_is_pure_zero_extra_time_and_macro_offer_keeps_its_cost() -> void:
	var state := _state()
	var before := state.duplicate(true)
	var macro := World.travel_offer(state, FIELDS)
	var edge := World.local_edge_travel_offer(state, FIELDS)
	assert_true(World.is_valid_travel_offer(edge, BAMBOO, FIELDS))
	assert_gt(int(macro["quote"]["days_elapsed"]), 0)
	assert_gt(int(macro["satiety_cost"]), 0)
	assert_eq(edge["quote"]["path"], [BAMBOO, FIELDS])
	assert_eq(edge["quote"]["days_elapsed"], 0)
	assert_eq(edge["satiety_cost"], 0)
	assert_eq(edge["satiety_after"], before["satiety"])
	assert_eq(state, before)
	edge["quote"]["path"].clear()
	assert_eq(World.travel_offer(state, FIELDS), macro, "edge output is detached")


func test_local_edge_rejects_same_tile_distant_tile_legacy_and_corrupt_world() -> void:
	var state := _state()
	assert_eq(World.local_edge_travel_offer(state, BAMBOO), {})
	var grid: WorldGrid = World.assemble_world_grid(state)
	var far := ""
	for id: String in WorldQingheHexRegion.tile_ids():
		var quoted: Dictionary = TravelResolver.quote(grid, BAMBOO, id)
		if quoted["path"].size() > 2:
			far = id
			break
	assert_ne(far, "")
	assert_eq(World.local_edge_travel_offer(state, far), {})
	assert_eq(World.local_edge_travel_offer(World.new_game(43), BAMBOO), {})
	state["world"]["tiles"][FIELDS]["coords"] = [99, 99]
	assert_eq(World.local_edge_travel_offer(state, FIELDS), {})


func test_crossing_preserves_clock_resources_wanted_and_nonvisibility_world_facts() -> void:
	var state := _state()
	state["current_day"] = 20
	state["wanted"] = {"wanted_points": 30, "wanted_tier": "suspect", "bounty": 0,
		"heat_by_faction": {}, "crimes": [], "last_crime_day": 0}
	var before := state.duplicate(true)
	assert_true(World.is_valid(state))
	var rng := RngService.new(43)
	var result := World.cross_local_edge(state, FIELDS, rng, Layout.life_geometry())
	var after: Dictionary = result["state"]
	assert_eq(after["player_tile"], FIELDS)
	assert_true(World.is_valid(after))
	for key: String in before:
		if key not in ["player_tile", "world"]:
			assert_eq(after[key], before[key], key)
	for id: String in before["world"]["tiles"]:
		for key: String in before["world"]["tiles"][id]:
			if key != "visibility":
				assert_eq(after["world"]["tiles"][id][key], before["world"]["tiles"][id][key], id + "/" + key)
	assert_eq(after["world"]["tiles"][FIELDS]["visibility"], "known")
	assert_false(rng.snapshot_cursors().has("crime"), "suspect does not roll pursuit")
	assert_eq(state, before)


func test_reverse_crossing_rolls_the_same_entered_tile_event_and_world_cursor() -> void:
	for seed: int in [1, 7, 43, 91, 777]:
		var state := _state(FIELDS, seed)
		state["world"]["tiles"][BAMBOO]["bandit_activity"] = 10000
		var expected_rng := RngService.new(seed)
		var entered: Dictionary = TravelResolver.travel(World.assemble_world_grid(state), FIELDS, BAMBOO, expected_rng)
		assert_eq(entered["events"].size(), 1)
		var rng := RngService.new(seed)
		var result := World.cross_local_edge(state, BAMBOO, rng, Layout.life_geometry())
		assert_eq(result["encounter"], entered["events"][0]["encounter_table"])
		assert_eq(rng.snapshot_cursors(), expected_rng.snapshot_cursors())
		assert_eq(result["state"]["current_day"], state["current_day"])
		assert_eq(result["state"]["satiety"], state["satiety"])


func test_arrival_pursuit_keeps_priority_without_free_wanted_decay() -> void:
	var state := _state(FIELDS)
	state["current_day"] = 20
	state["wanted"] = {"wanted_points": 800, "wanted_tier": "kill_on_sight", "bounty": 2000,
		"heat_by_faction": {}, "crimes": [], "last_crime_day": 0}
	state["world"]["tiles"][BAMBOO]["bandit_activity"] = 10000
	state["world"]["tiles"][BAMBOO]["law_heat"] = 10000
	var rng := RngService.new(43)
	var result := World.cross_local_edge(state, BAMBOO, rng, Layout.life_geometry())
	assert_eq(result["encounter"], "enc.qinghe.six_doors_pursuit_dragnet")
	assert_eq(result["state"]["wanted"], state["wanted"])
	assert_eq(result["state"]["world"]["tiles"][BAMBOO]["law_heat"], 10000)
	assert_true(rng.snapshot_cursors().has("world"))
	assert_true(rng.snapshot_cursors().has("crime"))


func test_refused_crossing_preserves_pristine_rng_state_and_resources() -> void:
	var state := _state()
	var rng := RngService.new(43)
	var before := state.duplicate(true)
	var cursors := rng.snapshot_cursors()
	var result := World.cross_local_edge(state, FIELDS, rng, {})
	assert_push_error_count(1)
	assert_eq(result, {"state": before, "encounter": ""})
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(state, before)


func test_wrong_rng_and_terminal_run_cannot_cross_or_consume_a_stream() -> void:
	var state := _state()
	var wrong := RngService.new(91)
	assert_eq(World.cross_local_edge(state, FIELDS, wrong, Layout.life_geometry()),
		{"state": state, "encounter": ""})
	assert_push_error_count(1)
	assert_eq(wrong.snapshot_cursors(), {})
	state["satiety"] = 0
	var rng := RngService.new(43)
	assert_eq(World.cross_local_edge(state, FIELDS, rng, Layout.life_geometry()),
		{"state": state, "encounter": ""})
	assert_push_error_count(2) # GUT counts both errors in this complete test body.
	assert_eq(rng.snapshot_cursors(), {})


func test_repeated_trace_is_deterministic_and_macro_still_charges_real_days() -> void:
	var state := _state()
	var a := RngService.new(43)
	var b := RngService.new(43)
	var first := World.cross_local_edge(state, FIELDS, a, Layout.life_geometry())
	var second := World.cross_local_edge(state, FIELDS, b, Layout.life_geometry())
	assert_eq(first, second)
	assert_eq(a.snapshot_cursors(), b.snapshot_cursors())
	var offer := World.travel_offer(state, FIELDS)
	var macro := World.move_to(state, FIELDS, RngService.new(43), Layout.life_geometry())
	assert_eq(macro["state"]["current_day"], state["current_day"] + offer["quote"]["days_elapsed"])
	assert_eq(macro["state"]["satiety"], offer["satiety_after"])
