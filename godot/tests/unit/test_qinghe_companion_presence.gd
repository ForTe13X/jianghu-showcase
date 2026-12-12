extends GutTest
## Detached Life/geometry unit fixtures. Arranged poses/jobs below are source-valid
## construction, not World case authentication, recruitment, saves or native trips.
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Presence = preload("res://labs/skeleton_lab/life/qinghe_resident_presence.gd")
const Jobs = preload("res://labs/skeleton_lab/life/qinghe_civil_response_jobs.gd")
const Motion = preload("res://labs/skeleton_lab/life/qinghe_civil_pursuit_motion.gd")
const Catalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const View = preload("res://labs/skeleton_lab/presentation/qinghe_life_projection.gd")
const LU := "npc.qinghe.lu_qing"
const ASSIGNMENT := "assignment.lu_qing.000001"
var _geometry: Dictionary
var _source: Catalog.SourceContext


func before_all() -> void:
	_geometry = Layout.life_geometry()
	_source = Life.compile_source(_geometry)
	assert_not_null(_source)


func test_explicit_life4_adoption_preserves_old_shapes_rows_clock_kitchen_and_copies() -> void:
	for version: int in [1, 2, 3]:
		var legacy: Dictionary = Life.initial_state() if version == 1 else _life3()
		legacy["schema_version"] = version
		assert_true(Life.validate_source(legacy, _geometry))
		assert_false(legacy.has("assignments"))
		assert_eq(Life.projection(legacy).size(), 4 if version == 1 else 8)
		var future := legacy.duplicate(true)
		future["assignments"] = {}
		assert_false(Life.is_valid(future), "old versions cannot claim new presence keys")
	var old := _life3()
	var before := StateHash.of(old)
	var projected := Life.projection(old)
	var plan: Dictionary = Life.plan_enable_assignment_presence(old, {}, _geometry)
	assert_true(bool(plan.get("ok", false)), String(plan.get("diagnostic", "")))
	if not plan.get("ok", false): return
	var adopted: Dictionary = plan["life"]
	assert_eq(adopted["schema_version"], 4)
	assert_eq(adopted["assignments"], {})
	assert_eq(adopted["residents"], old["residents"])
	assert_eq(adopted["kitchen"], old["kitchen"])
	assert_eq(adopted["minute_of_day"], old["minute_of_day"])
	assert_eq(Life.projection(adopted), projected)
	assert_eq(plan["pre_life_hash"], before)
	assert_eq(plan["pre_jobs_hash"], StateHash.of({}))
	assert_eq(StateHash.of(old), before)
	var again: Dictionary = Life.plan_enable_assignment_presence(adopted, {}, _geometry)
	assert_true(bool(again.get("ok", false)))
	assert_eq(again["life"], adopted)
	again["life"]["residents"][0]["cell"][0] = 0
	assert_ne(adopted["residents"][0]["cell"][0], 0, "adoption returns detached state")


func test_life4_assignment_grammar_is_closed_and_away_cannot_keep_live_motion() -> void:
	var base := _away(_life4())
	assert_true(Life.validate_response_compiled(base, {}, _source))
	for mutation: String in ["unknown_person", "empty_id", "entry_extra", "entry_version", "phase", "progress", "route", "missing_key"]:
		var bad := base.duplicate(true)
		match mutation:
			"unknown_person": bad["assignments"]["npc.qinghe.a_he"] = bad["assignments"][LU].duplicate(true)
			"empty_id": bad["assignments"][LU]["assignment_id"] = ""
			"entry_extra": bad["assignments"][LU]["hp"] = 96
			"entry_version": bad["assignments"][LU]["schema_version"] = 2
			"phase": bad["assignments"][LU]["presence"] = "ready"
			"progress": _row(bad, LU)["activity_progress"] = 1
			"route": _row(bad, LU)["route"] = [_address(_row(bad, LU))]
			"missing_key": bad.erase("assignments")
		assert_false(Life.is_valid(bad), mutation)
	assert_false(bool(Life.plan_away(_life4(), {}, "npc.qinghe.a_he", ASSIGNMENT, _geometry).get("ok", false)))
	assert_false(bool(Life.plan_away(_life4(), {}, LU, "", _geometry).get("ok", false)))
	assert_false(bool(Life.plan_away(base, {}, LU, ASSIGNMENT, _geometry).get("ok", false)))


func test_empty_assignment_minute_matches_life3_exactly_for_all_people_and_kitchen() -> void:
	var old := _life3()
	var current := _life4(old)
	for minute: int in range(20):
		var old_before := StateHash.of(old)
		var current_before := StateHash.of(current)
		var a := _next(old)
		var b := _next(current)
		assert_true(bool(a.get("ok", false)), String(a.get("diagnostic", "")))
		assert_true(bool(b.get("ok", false)), String(b.get("diagnostic", "")))
		if not a.get("ok", false) or not b.get("ok", false): return
		assert_eq(StateHash.of(old), old_before)
		assert_eq(StateHash.of(current), current_before)
		assert_eq(a["events"], b["events"])
		assert_eq(a["grain_consumed"], b["grain_consumed"])
		old = a["life"]
		current = b["life"]
		var comparable := current.duplicate(true)
		comparable.erase("assignments")
		comparable["schema_version"] = 3
		assert_eq(comparable, old, "empty opt-in does not perturb the old minute trajectory")


func test_away_lu_vacates_a_real_source_edge_and_freezes_his_needs_without_a_ghost_body() -> void:
	var arranged := _life3()
	# Source-real street corridor, arranged solely for this pure occupancy test.
	_arrange(arranged, "npc.qinghe.a_he", _street([31, 82]), "work_a_he", "work")
	var source_route: Array = _row(arranged, "npc.qinghe.a_he")["route"]
	assert_false(source_route.is_empty())
	if source_route.is_empty(): return
	var shared: Dictionary = source_route[0].duplicate(true)
	_arrange(arranged, LU, shared, "work_lu_qing", "work")
	assert_true(Life.validate_response_compiled(arranged, {}, _source))
	assert_ne(_row(arranged, LU)["route"][0], _street([31, 82]), "this is a queue, not a head-on yielding fixture")
	var blocked := _next(arranged)
	assert_true(bool(blocked.get("ok", false)))
	if not blocked.get("ok", false): return
	var away := _away(_life4(arranged))
	var lu_before := _row(away, LU).duplicate(true)
	var before := StateHash.of(away)
	var advanced := _next(away)
	assert_true(bool(advanced.get("ok", false)), String(advanced.get("diagnostic", "")))
	if not advanced.get("ok", false): return
	var walked: Dictionary = _row(advanced["life"], "npc.qinghe.a_he")
	var edges: Array = walked["movement_edges"]
	assert_gt(edges.size(), 0)
	if not edges.is_empty():
		assert_eq(edges[0]["to"], shared, "another actual body can enter Lu's vacated source cell")
		assert_true(_source.edge_valid(edges[0]["from"], edges[0]["to"]))
	assert_true(_row(blocked["life"], "npc.qinghe.a_he")["movement_edges"].is_empty(),
		"the same committed edge is blocked while Lu is genuinely present")
	assert_eq(StateHash.of(away), before)
	var cursor: Dictionary = advanced["life"]
	for minute: int in range(59):
		var result := _next(cursor)
		assert_true(bool(result.get("ok", false)), String(result.get("diagnostic", "")))
		if not result.get("ok", false): return
		cursor = result["life"]
	assert_eq(_row(cursor, LU), lu_before, "away keeps needs, last address and history frozen; it performs no rest")
	assert_eq(cursor["residents"].size(), 8)
	assert_eq(Life.present_residents(cursor).size(), 7)
	assert_false(Life.resident_present(cursor, LU))
	assert_false(Life.resident_available(cursor, LU))


func test_actual_return_uses_north_then_east_and_refuses_stale_pose_or_fully_occupied_cross() -> void:
	var base := _away(_life4())
	var pose := _cross_pose()
	var player: Dictionary = Jobs.pose_address(pose)
	var before := StateHash.of(base)
	var returned: Dictionary = Life.plan_return(base, {}, LU, ASSIGNMENT, pose, _geometry)
	assert_true(bool(returned.get("ok", false)), String(returned.get("diagnostic", "")))
	if not returned.get("ok", false): return
	assert_eq(_address(_row(returned["life"], LU)), _offset(player, [0, -1]))
	assert_true(_row(returned["life"], LU)["movement_edges"].is_empty(), "arrival does not forge an edge from the old Town address")
	assert_true(Life.resident_present(returned["life"], LU))
	assert_true(Life.resident_available(returned["life"], LU))
	assert_eq(StateHash.of(base), before)
	assert_false(bool(Life.plan_return(base, {}, LU, "other_assignment", pose, _geometry).get("ok", false)))
	var invalid := pose.duplicate(true)
	invalid["tile_id"] = "tile.qinghe.far_away"
	assert_false(bool(Life.plan_return(base, {}, LU, ASSIGNMENT, invalid, _geometry).get("ok", false)))
	var north_blocked := base.duplicate(true)
	_arrange(north_blocked, "npc.qinghe.a_he", _offset(player, [0, -1]), "work_a_he", "work")
	assert_true(Life.validate_response_compiled(north_blocked, {}, _source))
	var east: Dictionary = Life.plan_return(north_blocked, {}, LU, ASSIGNMENT, pose, _geometry)
	assert_true(bool(east.get("ok", false)))
	if east.get("ok", false): assert_eq(_address(_row(east["life"], LU)), _offset(player, [1, 0]))
	var crowded := base.duplicate(true)
	var ids := ["npc.qinghe.a_he", "npc.qinghe.lin_wan", "npc.qinghe.shen_shuoshu", "npc.qinghe.liu_yunniang"]
	var goals := ["work_a_he", "work_lin_wan", "work_shen_shuoshu", "work_liu_yunniang"]
	var directions := [[0, -1], [1, 0], [0, 1], [-1, 0]]
	for index: int in 4: _arrange(crowded, ids[index], _offset(player, directions[index]), goals[index], "work")
	assert_true(Life.validate_response_compiled(crowded, {}, _source))
	var crowded_before := StateHash.of(crowded)
	var refused: Dictionary = Life.plan_return(crowded, {}, LU, ASSIGNMENT, pose, _geometry)
	assert_false(bool(refused.get("ok", false)))
	assert_false(refused.has("life"), "a blocked arrival has no partial candidate")
	assert_eq(StateHash.of(crowded), crowded_before)


func test_recovery_is_a_real_town_body_with_home_edges_and_release_keeps_its_current_position() -> void:
	var away := _away(_life4())
	var plan: Dictionary = Life.plan_return(away, {}, LU, ASSIGNMENT, _cross_pose(), _geometry, true)
	assert_true(bool(plan.get("ok", false)))
	if not plan.get("ok", false): return
	var cursor: Dictionary = plan["life"]
	assert_true(Life.resident_present(cursor, LU))
	assert_false(Life.resident_available(cursor, LU), "a visible resting person is not an available officer")
	assert_eq(_row(cursor, LU)["goal_anchor"], "home_lu_qing")
	assert_eq(_row(cursor, LU)["goal_activity"], "rest")
	var saw_edge := false
	for minute: int in range(3):
		var next := _next(cursor)
		assert_true(bool(next.get("ok", false)), String(next.get("diagnostic", "")))
		if not next.get("ok", false): return
		cursor = next["life"]
		var row := _row(cursor, LU)
		assert_lte(row["movement_edges"].size(), 2)
		for edge: Dictionary in row["movement_edges"]:
			saw_edge = true
			assert_true(_source.edge_valid(edge["from"], edge["to"]))
		assert_eq(row["goal_activity"], "rest")
		assert_false(Life.resident_available(cursor, LU))
	assert_true(saw_edge, "the recovering person uses real accepted home-route edges")
	var address := _address(_row(cursor, LU))
	var released: Dictionary = Life.plan_release_recovery(cursor, {}, LU, ASSIGNMENT, _geometry)
	assert_true(bool(released.get("ok", false)))
	if not released.get("ok", false): return
	assert_eq(_address(_row(released["life"], LU)), address, "paid-service release cannot restore a stale route/pose")
	assert_true(Life.resident_available(released["life"], LU))
	assert_true(released["life"]["assignments"].is_empty())
	assert_false(bool(Life.plan_release_recovery(cursor, {}, LU, "stale", _geometry).get("ok", false)))
	var begun: Dictionary = Life.plan_begin_recovery(released["life"], {}, LU, ASSIGNMENT, _geometry)
	assert_true(bool(begun.get("ok", false)))
	if begun.get("ok", false):
		assert_eq(_address(_row(begun["life"], LU)), address, "another service starts at the real present body")
		assert_false(Life.resident_available(begun["life"], LU))
	assert_false(_row(cursor, LU).has("hp"), "Life does not own or synthesize the World resource result")


func test_jobs_require_present_available_actors_but_keep_completed_history() -> void:
	var old := _life3()
	var job := _job()
	var jobs := {job["job_id"]: job}
	assert_true(Jobs.validate_source(old, jobs, _source))
	var adopted: Dictionary = Life.plan_enable_assignment_presence(old, jobs, _geometry)
	assert_true(bool(adopted.get("ok", false)))
	assert_false(bool(Life.plan_away(adopted["life"], jobs, LU, ASSIGNMENT, _geometry).get("ok", false)))
	var away := _away(_life4())
	assert_false(Jobs.validate_source(away, jobs, _source), "a report cannot be delivered to absent Lu")
	var recovering: Dictionary = Life.plan_return(away, {}, LU, ASSIGNMENT, _cross_pose(), _geometry, true)
	assert_true(bool(recovering.get("ok", false)))
	if recovering.get("ok", false): assert_true(Jobs.validate_source(recovering["life"], jobs, _source), "Life4 recovery keeps the real unfinished report and pauses officer work")
	# Pure closed-grammar history fixture; this does not authenticate a crime or receipt.
	job["phase"] = "completed"
	job["report_progress_ticks"] = 30
	job["report_delivery"] = {"kind": "civil_time", "day": 0, "minute": 480}
	assert_true(Jobs.is_valid(jobs))
	var job_hash := StateHash.of(jobs)
	var with_history: Dictionary = Life.plan_away(_life4(), jobs, LU, ASSIGNMENT, _geometry)
	assert_true(bool(with_history.get("ok", false)))
	assert_eq(StateHash.of(jobs), job_hash)
	if with_history.get("ok", false): assert_true(Jobs.validate_source(with_history["life"], jobs, _source))


func test_recovering_officer_accepts_actual_report_but_freezes_job_motion_until_release() -> void:
	# Source-valid arranged messenger adjacency, not authenticated World crime.
	for version: int in [1, 2]:
		var life: Dictionary = _life4()
		# Both retained job policies pursue on one plane. The old fixture left
		# Lu inside his residence and could not authorize an outdoor chase.
		var officer_address: Dictionary = _street([32, 72])
		var last_known: Dictionary = _street([33, 75])
		_arrange(life, LU, officer_address, "home_lu_qing", "rest")
		assert_true(_source.address_valid(officer_address))
		assert_true(_source.address_valid(last_known))
		var route: Array = _source.route(officer_address, last_known)
		var reporter_address := {}
		for delta: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]:
			var candidate: Dictionary = _offset(officer_address, delta)
			if _source.edge_valid(officer_address, candidate) and (route.is_empty() or route[0] != candidate):
				reporter_address = candidate
				break
		assert_false(reporter_address.is_empty())
		if reporter_address.is_empty(): return
		_arrange(life, "npc.qinghe.lin_wan", reporter_address, String(Catalog.profile("npc.qinghe.lin_wan")["home_anchor"]), "rest")
		var job: Dictionary = _job()
		job["last_known_player"] = last_known.duplicate(true)
		if version == 2: job = Jobs.pursuit_job(job)
		var jobs := {job["job_id"]: job}
		assert_true(Life.validate_response_compiled(life, jobs, _source))
		var held: Dictionary = Life.plan_begin_recovery(life, jobs, LU, ASSIGNMENT, _geometry)
		assert_true(held.get("ok", false), str(held.get("diagnostic")))
		if not held.get("ok", false): return
		var cursor: Dictionary = held["life"]
		var original: Dictionary = jobs.duplicate(true)
		for index in 4:
			var next: Dictionary = Life.advance_response_minute_compiled(cursor, jobs, 0,
				(int(cursor["minute_of_day"]) + 1) % 1440, _source, 20, _pose([31, 84]), {})
			assert_true(next.get("ok", false), str(next.get("diagnostic")))
			if not next.get("ok", false): return
			cursor = next["life"]
			jobs = next["response_jobs"]
			assert_eq(_address(_row(cursor, LU)), officer_address)
			assert_eq(_row(cursor, LU)["movement_edges"], [])
		assert_eq(original[job["job_id"]]["phase"], "messenger", "input job was not mutated")
		assert_eq(jobs[job["job_id"]]["phase"], "approaching")
		assert_eq(jobs[job["job_id"]]["report_delivery"]["kind"], "civil_time")
		assert_true(Jobs.has_unfinished(jobs))
		var job_before: Dictionary = jobs.duplicate(true)
		for index in 5:
			var next: Dictionary = Life.advance_response_minute_compiled(cursor, jobs, 0,
				(int(cursor["minute_of_day"]) + 1) % 1440, _source, 20, _pose([31, 84]), {})
			assert_true(next.get("ok", false), str(next.get("diagnostic")))
			if not next.get("ok", false): return
			cursor = next["life"]
			jobs = next["response_jobs"]
		assert_eq(jobs, job_before, "no officer sight/search/contact or completion may advance while recovering")
		var released: Dictionary = Life.plan_release_recovery(cursor, jobs, LU, ASSIGNMENT, _geometry)
		assert_true(released.get("ok", false), str(released.get("diagnostic")))
		if not released.get("ok", false): return
		var expected: Dictionary = Motion.decide(Life.present_residents(released["life"]), LU,
			last_known, _source, {}, false)
		assert_true(expected.get("ok", false), str(expected.get("diagnostic")))
		if not expected.get("ok", false): return
		assert_false(expected["edges"].is_empty(), "actual source and body occupancy authorize a released pursuit edge")
		var resumed: Dictionary = Life.advance_response_minute_compiled(released["life"], jobs, 0,
			(int(cursor["minute_of_day"]) + 1) % 1440, _source, 20, _pose([31, 84]), {})
		assert_true(resumed.get("ok", false), str(resumed.get("diagnostic")))
		if resumed.get("ok", false):
			assert_false(_row(resumed["life"], LU)["movement_edges"].is_empty(), "released officer resumes actual source edges")
			assert_eq(resumed["response_jobs"][job["job_id"]]["crime_id"], job["crime_id"])


func test_filtered_activity_projection_uses_identity_and_never_recreates_the_away_town_sprite() -> void:
	var initial := _life4()
	_row(initial, "npc.qinghe.shen_shuoshu")["activity_progress"] = 3
	assert_true(Life.validate_response_compiled(initial, {}, _source))
	var away := _away(initial)
	var before := StateHash.of(away)
	var rows := Life.activity_projection(away)
	assert_eq(rows.size(), 7)
	var ids: Array = []
	for row: Dictionary in rows:
		ids.append(row["id"])
		if row["id"] == "npc.qinghe.shen_shuoshu": assert_eq(row["activity_progress"], 3,
			"filtering Lu cannot shift another person's progress to his old index")
	assert_false(ids.has(LU))
	var context := {"player_tile": Layout.TILE_ID, "qinghe_town": {"schema_version": 6, "life": away}}
	var roster := View.roster(context)
	assert_true(View.npc(context, LU).is_empty(), "an adopted absence cannot fall back to a static Layout copy")
	var visible_ids: Array = []
	for row: Dictionary in roster:
		assert_false(visible_ids.has(row["id"]))
		visible_ids.append(row["id"])
	assert_false(visible_ids.has(LU))
	var detached := Life.present_residents(away)
	detached[0]["cell"][0] = 0
	assert_eq(StateHash.of(away), before, "queries return copies and cannot change canonical Life")


func _life3() -> Dictionary:
	# Existing Life3 row factory grammar, constructed before source admission.
	var life: Dictionary = Life.initial_expanded_state()
	life["schema_version"] = 3
	assert_true(Life.validate_response_compiled(life, {}, _source))
	return life


func _life4(old: Dictionary = {}) -> Dictionary:
	var plan: Dictionary = Life.plan_enable_assignment_presence(_life3() if old.is_empty() else old, {}, _geometry)
	assert_true(bool(plan.get("ok", false)), String(plan.get("diagnostic", "")))
	return plan.get("life", {})


func _away(life: Dictionary) -> Dictionary:
	var plan: Dictionary = Life.plan_away(life, {}, LU, ASSIGNMENT, _geometry)
	assert_true(bool(plan.get("ok", false)), String(plan.get("diagnostic", "")))
	return plan.get("life", {})


func _next(life: Dictionary) -> Dictionary:
	return Life.advance_response_minute_compiled(life, {}, 0, (int(life["minute_of_day"]) + 1) % 1440,
		_source, 20, _pose([32, 72]), {})


func _row(life: Dictionary, id: String) -> Dictionary:
	for row: Dictionary in life["residents"]:
		if row["id"] == id: return row
	return {}


func _address(row: Dictionary) -> Dictionary:
	return {"site_id": row["site_id"], "floor_id": row["floor_id"], "cell": row["cell"].duplicate()}


func _street(cell: Array) -> Dictionary:
	return {"site_id": "street", "floor_id": "exterior", "cell": cell.duplicate()}


func _offset(address: Dictionary, delta: Array) -> Dictionary:
	var out := address.duplicate(true)
	out["cell"] = [int(address["cell"][0]) + int(delta[0]), int(address["cell"][1]) + int(delta[1])]
	return out


func _pose(cell: Array) -> Dictionary:
	return {"schema_version": 1, "screen": "town", "tile_id": Layout.TILE_ID, "site_id": "street",
		"floor_id": "exterior", "transition": "none", "facing_row": 0,
		"player_position_milli": [int(cell[0]) * 16000 + 8000, int(cell[1]) * 16000 + 8000]}


func _cross_pose() -> Dictionary:
	for cell: Array in [[32, 72], [52, 28], [31, 84]]:
		var address := _street(cell)
		var free := _source.address_valid(address)
		for direction: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]:
			free = free and _source.edge_valid(address, _offset(address, direction))
		if free: return _pose(cell)
	assert_true(false, "the actual Town geometry needs one open cardinal cross for this arranged fixture")
	return _pose([32, 72])


func _arrange(life: Dictionary, id: String, address: Dictionary, goal_id: String, activity: String) -> void:
	var row := _row(life, id)
	row["site_id"] = address["site_id"]
	row["floor_id"] = address["floor_id"]
	row["cell"] = address["cell"].duplicate()
	row["goal_anchor"] = goal_id
	row["goal_activity"] = activity
	var goal := _address(Catalog.anchor(goal_id))
	row["route"] = _source.route(address, goal)
	row["activity"] = activity if row["route"].is_empty() and address == goal else "travel"
	row["movement_edges"] = []
	row["activity_progress"] = 0
	row["blocked_reason"] = ""


func _job() -> Dictionary:
	return {"schema_version": 1, "job_id": "response.rt.battle.local_civilian_v3_000001",
		"battle_id": "rt.battle.local_civilian_v3_000001", "crime_id": "crime#000001",
		"setup_hash": "a".repeat(64), "source_origin_world_revision_hash": "b".repeat(64),
		"policy_id": Jobs.POLICY_ID, "resident_id": "npc.qinghe.a_he", "reporter_id": "npc.qinghe.lin_wan",
		"officer_id": LU, "phase": "messenger", "report_ticks_required": 30, "report_progress_ticks": 0,
		"report_tick": -1, "officer_engage_tick": -1, "officer_capture_tick": -1,
		"last_known_player": _street([32, 72]), "report_delivery": {},
		"officer_self_defense": false, "officer_self_defense_tick": -1}
