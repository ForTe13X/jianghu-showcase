extends GutTest
## Detached pure-module regression on actual Qinghe bridge geometry. A public
## neutral-clock/adoption/rebase constructs valid Life3/jobs; the terminal DTO
## only arranges source-legal test inputs, not a real assault or replay proof.
## Jobs.advance_jobs mutates detached copies and does not advance the life clock.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Catalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Jobs = preload("res://labs/skeleton_lab/life/qinghe_civil_response_jobs.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const ROLES := {"resident": "npc.qinghe.a_he", "reporter": "npc.qinghe.lin_wan", "officer": "npc.qinghe.lu_qing"}
var _geometry: Dictionary = {}
var _source: Catalog.SourceContext
var _life: Dictionary = {}


func before_all() -> void:
	_geometry = Layout.life_geometry()
	_source = Life.compile_source(_geometry)
	var fresh := World.new_hex_game(91)
	var rng := RngService.new(World.run_seed(fresh))
	rng.restore_cursors(World.decode_rng_cursors(fresh.get(World.RNG_CURSORS_KEY, {})))
	var minute_plan := World.plan_advance_civil_time(fresh, 24, _geometry, rng)
	assert_true(minute_plan.get("ok", false), str(minute_plan.get("diagnostic")))
	if not minute_plan.get("ok", false): return
	var enabled := World.plan_enable_civil_response(minute_plan["candidate_state"], _geometry, _pose([31, 77]))
	assert_true(enabled.get("ok", false), str(enabled.get("diagnostic")))
	if enabled.get("ok", false): _life = enabled["candidate_state"]["qinghe_town"]["life"].duplicate(true)


func _pose(cell: Array) -> Dictionary:
	return {"schema_version": 1, "screen": "town", "tile_id": "tile.qinghe.town",
		"site_id": "street", "floor_id": "exterior", "transition": "none", "facing_row": 0,
		"player_position_milli": [int(cell[0]) * 16000 + 8000, int(cell[1]) * 16000 + 8000]}


func _row(life: Dictionary, id: String) -> Dictionary:
	for row: Dictionary in life["residents"]:
		if row["id"] == id: return row
	return {}


func _bridge_case(version: int) -> Dictionary:
	if _life.is_empty():
		assert_false(_life.is_empty(), "public initial Life3 preparation must succeed")
		return {}
	var poses := {}
	for role: String in ROLES:
		var row := _row(_life, ROLES[role])
		poses[role] = {"site_id": row["site_id"], "floor_id": row["floor_id"], "cell": row["cell"].duplicate()}
	poses["reporter"]["cell"] = [31, 76]
	poses["officer"]["cell"] = [31, 80]
	var dto := {"schema_version": 1, "battle_id": "rt.battle.local_civilian_v3_000001",
		"setup_hash": "a".repeat(64), "source_origin_world_revision_hash": "b".repeat(64),
		"crime_id": "crime#000001", "participant_map": ROLES.duplicate(true),
		"progress": {"phase": "messenger", "report_progress_ticks": 0, "report_ticks_required": 30,
			"report_tick": -1, "officer_engage_tick": -1, "officer_capture_tick": -1,
			"last_known_player": Jobs.pose_address(_pose([32, 72])), "close_reason": "",
			"officer_self_defense": false, "officer_self_defense_tick": -1},
		"actor_poses": poses, "player_pose": _pose([31, 77]), "disposition": "escape"}
	var rebased := Life.rebase_response(_life, {}, dto, _geometry)
	assert_true(rebased.get("ok", false), str(rebased.get("diagnostic")))
	if not rebased.get("ok", false): return {}
	var jobs: Dictionary = rebased["response_jobs"]
	var job_id: String = jobs.keys()[0]
	if version == 2: jobs[job_id] = Jobs.pursuit_job(jobs[job_id])
	assert_true(Life.validate_response_source(rebased["life"], jobs, _geometry), "source-valid arranged module input")
	return {"life": rebased["life"], "jobs": jobs, "job_id": job_id}


func _advance(input: Dictionary, stored: Dictionary, actual: Dictionary = {}, minute: int = 505) -> Dictionary:
	var result := Jobs.advance_jobs(input["life"], input["jobs"], _source, 0, minute, stored, actual)
	assert_true(result.get("ok", false), str(result.get("diagnostic")))
	if result.get("ok", false):
		assert_true(Life.validate_response_source(input["life"], input["jobs"], _geometry))
		for edge: Dictionary in _row(input["life"], ROLES["reporter"])["movement_edges"]:
			assert_true(_source.edge_valid(edge["from"], edge["to"]))
	return result


func test_job2_absent_player_bookmark_does_not_create_a_body_or_delay_report() -> void:
	var blocked_bookmark := _bridge_case(2)
	var off_route_bookmark := _bridge_case(2)
	if blocked_bookmark.is_empty() or off_route_bookmark.is_empty(): return
	var origin := _life.duplicate(true)
	var first := _advance(blocked_bookmark, _pose([31, 77]))
	var other := _advance(off_route_bookmark, _pose([31, 74]))
	assert_eq(first, other)
	assert_eq(blocked_bookmark, off_route_bookmark, "absent player has no body at either remembered bookmark")
	var reporter := _row(blocked_bookmark["life"], ROLES["reporter"])
	assert_eq(reporter["cell"], [31, 78])
	assert_eq(reporter["movement_edges"].size(), 2)
	assert_eq(reporter["movement_edges"][0]["to"]["cell"], [31, 77], "actual vacant bridge cell may be crossed")
	_advance(blocked_bookmark, _pose([31, 77]), {}, 506)
	assert_eq(_row(blocked_bookmark["life"], ROLES["reporter"])["cell"], [31, 79])
	assert_eq(blocked_bookmark["jobs"][blocked_bookmark["job_id"]]["phase"], "reporting")
	assert_eq(_life, origin, "arranging/advancing detached cases does not alias initial life")


func test_job2_actual_player_occupies_the_bridge_and_costs_a_real_detour() -> void:
	var input := _bridge_case(2)
	if input.is_empty(): return
	var actual := _pose([31, 77])
	var actual_before := actual.duplicate(true)
	_advance(input, _pose([31, 74]), actual)
	assert_eq(_row(input["life"], ROLES["reporter"])["cell"], [32, 77])
	for edge: Dictionary in _row(input["life"], ROLES["reporter"])["movement_edges"]:
		assert_ne(edge["to"], Jobs.pose_address(actual))
	_advance(input, _pose([31, 74]), actual, 506)
	assert_eq(_row(input["life"], ROLES["reporter"])["cell"], [32, 79])
	assert_eq(input["jobs"][input["job_id"]]["phase"], "messenger", "real obstruction delays arrival by one civil minute")
	_advance(input, _pose([31, 74]), actual, 507)
	assert_eq(_row(input["life"], ROLES["reporter"])["cell"], [31, 79])
	assert_eq(input["jobs"][input["job_id"]]["phase"], "reporting")
	assert_eq(actual, actual_before)


func test_job1_keeps_its_exact_stored_bookmark_path_when_current_presence_differs() -> void:
	var historical := _bridge_case(1)
	var current_elsewhere := _bridge_case(1)
	var unused_bad_current := _bridge_case(1)
	if historical.is_empty() or current_elsewhere.is_empty() or unused_bad_current.is_empty(): return
	var old := _advance(historical, _pose([31, 77]))
	assert_eq(_advance(current_elsewhere, _pose([31, 77]), _pose([31, 74])), old)
	assert_eq(_advance(unused_bad_current, _pose([31, 77]), {"unconsumed_legacy_argument": true}), old)
	assert_eq(current_elsewhere, historical)
	assert_eq(unused_bad_current, historical)
	assert_eq(_row(historical["life"], ROLES["reporter"])["cell"], [32, 77])
	assert_eq(historical["jobs"][historical["job_id"]]["schema_version"], 1)


func test_job2_rejects_malformed_or_nonwalkable_current_pose_before_any_mutation() -> void:
	var malformed := _pose([31, 77])
	malformed["player_position_milli"] = []
	for phase: String in ["messenger", "reporting"]:
		for bad: Dictionary in [malformed, _pose([0, 0])]:
			var input := _bridge_case(2)
			if input.is_empty(): return
			input["jobs"][input["job_id"]]["phase"] = phase
			assert_true(Life.validate_response_source(input["life"], input["jobs"], _geometry))
			var before := input.duplicate(true)
			var bad_before := bad.duplicate(true)
			var result := Jobs.advance_jobs(input["life"], input["jobs"], _source, 0, 505, _pose([31, 77]), bad)
			assert_false(result.get("ok", true))
			assert_eq(input, before)
			assert_eq(bad, bad_before)
