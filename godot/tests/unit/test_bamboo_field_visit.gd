extends GutTest
## These are detached rule/source tests. They do not claim Main, real-input,
## controller, save-CAS, battle-return or native rendering coverage.

const Source := preload("res://game/world/bamboo_field_source.gd")
const Visit := preload("res://game/world/bamboo_field_visit.gd")
const Hash := preload("res://core/state_hash.gd")
var _context: Source.Context


func before_all() -> void:
	_context = Source.compile()
	assert_not_null(_context, "canonical Bamboo physical source compiles")


func test_entries_bind_exact_source_and_create_no_input_or_npc_state() -> void:
	if _context == null: fail_test("source compile failed"); return
	for entry: String in ["spawn", "east", "keeper_return"]:
		var visit := Visit.create(_context, entry)
		assert_true(Visit.validate_snapshot(_context, visit), entry)
		assert_eq(visit.size(), 6)
		assert_eq(visit["source_id"], _context.source_id())
		assert_eq(visit["source_hash"], _context.source_hash())
		assert_eq(visit["elapsed_ticks"], 0)
		assert_eq(visit["player_body_subpx"], _context.entry_body_subpx(entry))
		assert_eq(visit["facing"], "west" if entry == "east" else "south")
	assert_eq(Visit.create(_context, "spawn")["player_body_subpx"], [966000, 658000])
	assert_eq(Visit.create(_context, "east")["player_body_subpx"], [2964000, 687000])
	assert_eq(Visit.create(_context, "keeper_return")["player_body_subpx"], [468000, 1168000])
	assert_eq(Visit.create(_context, "unknown"), {})
	assert_eq(Visit.create(null, "spawn"), {})


func test_walk_and_run_keep_existing_rates_with_fixed_tick_rounding() -> void:
	if _context == null: fail_test("source compile failed"); return
	var start := Visit.create(_context, "east")
	var before := Hash.of(start)
	var walking := _advance(start, {"move": [1, 0], "run": false}, 30)
	var running := _advance(start, {"move": [1, 0], "run": true}, 15)
	if walking.is_empty() or running.is_empty(): return
	assert_eq(walking["player_body_subpx"], [3023000, 687000], "118 px/s for half a second")
	assert_eq(running["player_body_subpx"], [3012675, 687000], "194.7 px/s for one quarter second")
	assert_eq(walking["elapsed_ticks"], 30)
	assert_eq(running["elapsed_ticks"], 15)
	assert_eq(walking["facing"], "east")
	assert_eq(Hash.of(start), before, "accepted ticks do not mutate the supplied snapshot")


func test_diagonal_has_explicit_normalization_and_vertical_facing_tie() -> void:
	if _context == null: fail_test("source compile failed"); return
	var start := Visit.create(_context, "east")
	assert_true(_context.segment_is_clear(start["player_body_subpx"], [2986945, 709945]))
	var moved := _advance(start, {"move": [1, 1], "run": true}, 10)
	if moved.is_empty(): return
	assert_eq(moved["player_body_subpx"], [2986945, 709945], "rational diagonal speed avoids the sqrt(2) gain")
	assert_eq(moved["facing"], "south", "equal accepted axes use existing vertical-facing rule")
	var idle := Visit.step(_context, moved, {"move": [0, 0], "run": false})
	assert_true(idle["ok"])
	assert_eq(idle["visit"]["player_body_subpx"], moved["player_body_subpx"])
	assert_eq(idle["visit"]["facing"], "south", "idle retains last accepted facing")


func test_real_source_wall_blocks_swept_move_and_world_edge_clamps_exactly() -> void:
	if _context == null: fail_test("source compile failed"); return
	var wall_body := _find_body_one_pixel_west_of_solid()
	assert_false(wall_body.is_empty(), "actual Bamboo solid provides a clear adjacent approach")
	if wall_body.is_empty(): return
	var visit := Visit.create(_context, "spawn")
	visit["player_body_subpx"] = wall_body
	visit["facing"] = "west"
	assert_true(Visit.validate_snapshot(_context, visit))
	var result := Visit.step(_context, visit, {"move": [1, 0], "run": false})
	assert_true(result["ok"])
	assert_eq(result["visit"]["player_body_subpx"], wall_body, "a blocked fixed tick cannot move or tunnel")
	assert_eq(result["visit"]["facing"], "west", "facing follows accepted movement, not requested input")
	assert_eq(result["visit"]["elapsed_ticks"], 1, "time still advances while the player holds a wall")
	var edge := _advance(Visit.create(_context, "east"), {"move": [1, 0], "run": false}, 60)
	if edge.is_empty(): return
	assert_eq(edge["player_body_subpx"], [3040000, 687000], "ordinary motion reaches the exact real source edge")
	assert_eq(edge["facing"], "east")
	assert_true(_context.body_is_walkable(edge["player_body_subpx"]))


func test_projection_uses_all_three_authored_patrols_and_never_accepts_view_positions() -> void:
	if _context == null: fail_test("source compile failed"); return
	var visit := Visit.create(_context, "spawn")
	var original_source := Hash.of(_context.snapshot())
	var definitions: Dictionary = _context.actor_definitions()
	var at_start := Visit.project(_context, visit)
	assert_eq(at_start["actors"].keys(), ["herbalist", "raider", "scout"])
	for id: String in definitions:
		assert_eq(at_start["actors"][id]["body_subpx"], definitions[id]["patrol_body_subpx"][0])
		assert_eq(at_start["actors"][id]["facing"], "south")
	visit["elapsed_ticks"] = 60
	var after_second := Visit.project(_context, visit)
	for id: String in definitions:
		var initial := Vector2(at_start["actors"][id]["body_subpx"][0], at_start["actors"][id]["body_subpx"][1])
		var current := Vector2(after_second["actors"][id]["body_subpx"][0], after_second["actors"][id]["body_subpx"][1])
		assert_almost_eq(initial.distance_to(current), float(definitions[id]["speed_subpx_per_second"]), 2.0,
			id + " advances its authored one-second speed along its first source segment")
	for ticks: int in [0, 1, 60, 600, 3600, 100000, Visit.MAX_ELAPSED_TICKS]:
		visit["elapsed_ticks"] = ticks
		var projection := Visit.project(_context, visit)
		assert_eq(projection, Visit.project(_context, visit), "projection is deterministic at " + str(ticks))
		for id: String in definitions:
			assert_true(_context.body_is_walkable(projection["actors"][id]["body_subpx"], id),
				id + " stays on its actual walkable source at " + str(ticks))
	assert_eq(Hash.of(_context.snapshot()), original_source)
	var modified := Visit.project(_context, visit)
	modified["actors"]["scout"]["body_subpx"][0] = -1
	assert_ne(Visit.project(_context, visit), modified, "returned poses cannot write source or visit")


func test_closed_snapshot_and_command_reject_forged_clocks_positions_and_inputs() -> void:
	if _context == null: fail_test("source compile failed"); return
	var visit := Visit.create(_context, "spawn")
	var before := Hash.of(visit)
	for patch: Dictionary in [{"elapsed_ticks": -1}, {"elapsed_ticks": 1.0}, {"schema_version": true},
			{"source_id": "other"}, {"source_hash": "forged"}, {"facing": "northeast"},
			{"player_body_subpx": [-1, -1]}, {"player_body_subpx": [966000.0, 658000]},
			{"held_move": [1, 0]}, {"actors": {}}]:
		var forged: Dictionary = visit.duplicate(true)
		for key: String in patch: forged[key] = patch[key]
		assert_false(Visit.validate_snapshot(_context, forged), str(patch))
		assert_false(Visit.step(_context, forged, {"move": [0, 0], "run": false})["ok"])
		assert_eq(Visit.project(_context, forged), {})
	for command: Variant in [null, {}, {"move": [1, 0], "run": 1},
			{"move": [2, 0], "run": false}, {"move": [1.0, 0], "run": false},
			{"move": [0, 0], "run": false, "delta": 1},
			{"move": [0, 0], "run": false, "position": [1, 1]},
			{"move": [0, 0], "run": false, "elapsed_ticks": 60}]:
		assert_false(Visit.step(_context, visit, command)["ok"], str(command))
	assert_eq(Hash.of(visit), before)


func test_snapshot_restores_without_replaying_input_and_tick_overflow_is_rejected() -> void:
	if _context == null: fail_test("source compile failed"); return
	var moved := _advance(Visit.create(_context, "east"), {"move": [1, 0], "run": true}, 10)
	if moved.is_empty(): return
	var restored: Dictionary = moved.duplicate(true)
	assert_eq(Visit.project(_context, restored), Visit.project(_context, moved), "typed saved snapshot needs no view state")
	var idle := Visit.step(_context, restored, {"move": [0, 0], "run": false})
	assert_true(idle["ok"])
	assert_eq(idle["visit"]["player_body_subpx"], restored["player_body_subpx"], "no held movement survives restoration")
	assert_eq(idle["visit"]["elapsed_ticks"], restored["elapsed_ticks"] + 1)
	restored["elapsed_ticks"] = Visit.MAX_ELAPSED_TICKS
	assert_true(Visit.validate_snapshot(_context, restored))
	var before := Hash.of(restored)
	assert_false(Visit.step(_context, restored, {"move": [1, 0], "run": true})["ok"])
	assert_eq(Hash.of(restored), before, "overflow rejection is atomic")


func test_reentry_preserves_elapsed_patrol_clock_and_admits_only_real_source_entries() -> void:
	if _context == null: fail_test("source compile failed"); return
	var visit := _advance(Visit.create(_context, "spawn"), {"move": [0, 0], "run": false}, 90)
	if visit.is_empty(): return
	var before := Hash.of(visit)
	var actors: Dictionary = Visit.project(_context, visit)["actors"]
	for entry: String in ["spawn", "east", "keeper_return"]:
		var result := Visit.reenter(_context, visit, entry)
		assert_true(result["ok"])
		assert_eq(result["visit"]["player_body_subpx"], _context.entry_body_subpx(entry))
		assert_eq(result["visit"]["elapsed_ticks"], 90)
		assert_eq(result["visit"]["facing"], "west" if entry == "east" else "south")
		assert_eq(Visit.project(_context, result["visit"])["actors"], actors, "entry does not restart patrols")
	assert_false(Visit.reenter(_context, visit, "forged_door")["ok"])
	assert_eq(Hash.of(visit), before)


func test_terminal_body_validation_has_no_time_resource_or_battle_authority() -> void:
	if _context == null: fail_test("source compile failed"); return
	var visit := _advance(Visit.create(_context, "spawn"), {"move": [0, 0], "run": false}, 30)
	if visit.is_empty(): return
	var before := Hash.of(visit)
	var returned := Visit.with_terminal_body(_context, visit, [2964000, 687000], "north")
	assert_true(returned["ok"])
	assert_eq(returned["visit"]["player_body_subpx"], [2964000, 687000])
	assert_eq(returned["visit"]["elapsed_ticks"], visit["elapsed_ticks"])
	assert_eq(returned["visit"]["facing"], "north")
	assert_eq(returned["visit"].size(), 6, "this detached result contains no battle, reward or resource claim")
	assert_eq(Visit.project(_context, returned["visit"])["actors"], Visit.project(_context, visit)["actors"])
	for args: Array in [[[-1, -1], "south"], [[2964000.0, 687000], "south"],
			[[2964000, 687000], "northeast"], [[2964000, 687000], 1]]:
		assert_false(Visit.with_terminal_body(_context, visit, args[0], args[1])["ok"])
	assert_eq(Hash.of(visit), before)


func test_same_accepted_command_trace_reproduces_full_visit_and_actor_projection() -> void:
	if _context == null: fail_test("source compile failed"); return
	var left := Visit.create(_context, "east")
	var right := left.duplicate(true)
	for command: Dictionary in [{"move": [-1, 0], "run": false}, {"move": [1, 1], "run": true},
			{"move": [0, -1], "run": false}, {"move": [0, 0], "run": false}]:
		left = _advance(left, command, 10)
		right = _advance(right, command.duplicate(true), 10)
		if left.is_empty() or right.is_empty(): return
		assert_eq(Hash.of(left), Hash.of(right))
		assert_eq(Visit.project(_context, left), Visit.project(_context, right))


func _advance(initial: Dictionary, command: Dictionary, ticks: int) -> Dictionary:
	var current := initial.duplicate(true)
	for _index in ticks:
		var result := Visit.step(_context, current, command)
		if not result["ok"]:
			fail_test(str(result["diagnostic"]))
			return {}
		current = result["visit"]
	return current


@warning_ignore("integer_division")
func _find_body_one_pixel_west_of_solid() -> Array:
	var offset := _context.player_foot_offset_subpx()
	for rect: Array in _context.collision_rectangles_subpx():
		if rect[2] < 1000 or rect[3] < 1000: continue
		var body := [rect[0] - offset.x - 1000, rect[1] + rect[3] / 2 - offset.y]
		if _context.body_is_walkable(body) \
				and not _context.segment_is_clear(body, [body[0] + 1966, body[1]]): return body
	return []
