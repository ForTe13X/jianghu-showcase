extends GutTest
## Detached rule tests only. The neutral Life3 comes from the public new-game /
## 24-minute plan. Explicit public rebase DTOs arrange source-legal test cases;
## their placeholder crime/hash fields do NOT authenticate a World receipt or an
## actual assault. No candidate contact below authorizes ACT, saving or dispatch.

const Plan = preload("res://labs/skeleton_lab/life/qinghe_civil_pursuit_plan.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Jobs = preload("res://labs/skeleton_lab/life/qinghe_civil_response_jobs.gd")
const Catalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const ROLES := {"resident": "npc.qinghe.a_he", "reporter": "npc.qinghe.lin_wan", "officer": "npc.qinghe.lu_qing"}
var _neutral_life: Dictionary = {}
var _geometry: Dictionary = {}
var _patch: Array = []


func before_all() -> void:
	_geometry = Layout.life_geometry()
	var fresh := World.new_hex_game(91)
	var rng := RngService.new(World.run_seed(fresh))
	rng.restore_cursors(World.decode_rng_cursors(fresh[World.RNG_CURSORS_KEY]))
	var advanced := World.plan_advance_civil_time(fresh, 24, _geometry, rng)
	assert_true(advanced.get("ok", false), str(advanced.get("diagnostic")))
	if not advanced.get("ok", false): return
	var enabled := World.plan_enable_civil_response(advanced["candidate_state"], _geometry, _pose([32, 72]))
	assert_true(enabled.get("ok", false), str(enabled.get("diagnostic")))
	if not enabled.get("ok", false): return
	_neutral_life = enabled["candidate_state"]["qinghe_town"]["life"].duplicate(true)
	_patch = _find_open_patch()
	assert_eq(_patch.size(), 2, "actual source needs a clear finite patch for detached rule arrangements")


func _address(row: Dictionary) -> Dictionary:
	return {"site_id": row["site_id"], "floor_id": row["floor_id"], "cell": row["cell"].duplicate()}


func _row(life: Dictionary, id: String = "npc.qinghe.lu_qing") -> Dictionary:
	for row: Dictionary in life["residents"]:
		if row["id"] == id: return row
	return {}


func _cell(offset: Array) -> Array:
	return [int(_patch[0]) + int(offset[0]), int(_patch[1]) + int(offset[1])]


func _pose(cell: Array, site: String = "street", floor: String = "exterior") -> Dictionary:
	return {"schema_version": 1, "screen": "town", "tile_id": "tile.qinghe.town",
		"site_id": site, "floor_id": floor, "transition": "none", "facing_row": 0,
		"player_position_milli": [int(cell[0]) * 16000 + 8000, int(cell[1]) * 16000 + 8000]}


func _find_open_patch() -> Array:
	var source := Life.compile_source(_geometry)
	var used := {}
	for row: Dictionary in _neutral_life["residents"]:
		if row["site_id"] == "street": used[str(row["cell"])] = true
		for address: Dictionary in row["route"]:
			if address["site_id"] == "street": used[str(address["cell"])] = true
		for edge: Dictionary in row["movement_edges"]:
			for address: Dictionary in [edge["from"], edge["to"]]:
				if address["site_id"] == "street": used[str(address["cell"])] = true
	# The synthetic wall case must not invalidate an unrelated authored anchor
	# or door endpoint in the complete real geometry being validated.
	for profile: Dictionary in Catalog.expanded_profiles():
		var anchors: Array = profile["patrol_anchors"].duplicate()
		for key: String in ["home_anchor", "work_anchor", "meal_anchor", "rest_anchor", "social_anchor"]:
			anchors.append(profile[key])
		for anchor_id: String in anchors:
			var anchor := Catalog.anchor(anchor_id)
			if anchor["site_id"] == "street": used[str(anchor["cell"])] = true
	for link: Dictionary in _geometry["links"]:
		for address: Dictionary in [link["from"], link["to"]]:
			if address["site_id"] == "street": used[str(address["cell"])] = true
	for y in range(5, 100):
		for x in range(5, 145):
			var clear := true
			for dy in range(7):
				for dx in range(10):
					var cell := [x + dx, y + dy]
					if used.has(str(cell)) or not source.address_valid({"site_id": "street", "floor_id": "exterior", "cell": cell}):
						clear = false
			if clear: return [x, y]
	return []


func _fixture(options: Dictionary = {}) -> Dictionary:
	if _neutral_life.is_empty() or _patch.size() != 2: return {}
	var geometry := _geometry.duplicate(true)
	if options.get("wall", false):
		for plane: Dictionary in geometry["planes"]:
			if plane["site_id"] == "street" and plane["floor_id"] == "exterior":
				plane["solid_cells"].append(_cell([4, 3]))
				plane["solid_cells"].sort_custom(func(a: Array, b: Array) -> bool:
					return int(a[1]) * 160 + int(a[0]) < int(b[1]) * 160 + int(b[0]))
	var poses := {}
	for role: String in ROLES: poses[role] = _address(_row(_neutral_life, ROLES[role]))
	poses["officer"] = {"site_id": "street", "floor_id": "exterior", "cell": _cell([1, 3])}
	if options.has("body"):
		poses["resident"] = {"site_id": "street", "floor_id": "exterior", "cell": _cell(options["body"])}
	var known: Array = options.get("known", [7, 3])
	var dto := {"schema_version": 1, "battle_id": "rt.battle.local_civilian_v3_000001",
		"setup_hash": "a".repeat(64), "source_origin_world_revision_hash": "b".repeat(64),
		"crime_id": "crime#000001", "participant_map": ROLES.duplicate(true),
		"progress": {"phase": "approaching", "report_progress_ticks": 30, "report_ticks_required": 30,
			"report_tick": 100, "officer_engage_tick": -1, "officer_capture_tick": -1,
			"last_known_player": Jobs.pose_address(_pose(_cell(known))), "close_reason": "",
			"officer_self_defense": false, "officer_self_defense_tick": -1},
		"actor_poses": poses, "player_pose": _pose(_cell(known)), "disposition": "escape"}
	var rebased := Life.rebase_response(_neutral_life, {}, dto, geometry)
	assert_true(rebased.get("ok", false), str(rebased.get("diagnostic")))
	if not rebased.get("ok", false): return {}
	var jobs: Dictionary = rebased["response_jobs"]
	var id: String = jobs.keys()[0]
	if options.get("arrived", false): jobs[id]["phase"] = "arrived"
	assert_true(Life.validate_response_source(rebased["life"], jobs, geometry))
	var begun := Plan.begin(rebased["life"], jobs, id, geometry)
	assert_true(begun.get("ok", false), str(begun.get("diagnostic")))
	if not begun.get("ok", false): return {}
	return {"life": rebased["life"], "jobs": jobs, "id": id, "geometry": geometry,
		"tracking": begun["tracking"], "begin": begun}


func _advance(f: Dictionary, offset: Array) -> Dictionary:
	return Plan.advance(f["life"], f["jobs"], f["tracking"], f["geometry"], _pose(_cell(offset)))


func _event_count(events: Array, kind: String) -> int:
	var count := 0
	for event: Dictionary in events:
		if event["kind"] == kind: count += 1
	return count


func test_begin_binds_actual_preimages_but_does_not_authenticate_world_history() -> void:
	var f := _fixture()
	if f.is_empty(): return
	assert_eq(f["tracking"]["job_hash"], StateHash.of(f["jobs"][f["id"]]))
	assert_eq(f["tracking"]["current_life_hash"], StateHash.of(f["life"]))
	assert_eq(f["tracking"]["decision_index"], 0)
	assert_eq(f["begin"]["life"], f["life"])
	assert_eq(f["begin"]["contact_proposal"], {})
	assert_eq(f["begin"]["preimage"]["jobs_hash"], StateHash.of(f["jobs"]))
	var not_delivered: Dictionary = f["jobs"].duplicate(true)
	not_delivered[f["id"]]["phase"] = "messenger"
	not_delivered[f["id"]]["report_tick"] = -1
	not_delivered[f["id"]]["report_progress_ticks"] = 0
	not_delivered[f["id"]]["report_delivery"] = {}
	assert_false(Plan.begin(f["life"], not_delivered, f["id"], f["geometry"])["ok"])
	var completed: Dictionary = f["jobs"].duplicate(true)
	completed[f["id"]]["phase"] = "completed"
	assert_false(Plan.begin(f["life"], completed, f["id"], f["geometry"])["ok"])
	assert_false(Plan.begin(f["life"], f["jobs"], "missing", f["geometry"])["ok"])


func test_sight_includes_six_cells_but_not_seven_or_a_diagonal() -> void:
	var f := _fixture({"arrived": true, "known": [2, 3]})
	if f.is_empty(): return
	var at_six := _advance(f, [7, 3])
	assert_true(at_six["ok"], at_six["diagnostic"])
	assert_eq(at_six["events"][0]["kind"], "pursuit_sighting")
	assert_eq(at_six["tracking"]["last_known_player"]["cell"], _cell([7, 3]))
	var at_seven := _advance(f, [8, 3])
	assert_true(at_seven["ok"], at_seven["diagnostic"])
	assert_eq(at_seven["tracking"]["phase"], "exhausted")
	assert_eq(at_seven["tracking"]["last_sighting"], {})
	var diagonal := _advance(f, [2, 4])
	assert_true(diagonal["ok"], diagonal["diagnostic"])
	assert_eq(diagonal["tracking"]["last_sighting"], {})
	assert_eq(diagonal["contact_proposal"], {})


func test_actual_source_wall_and_real_resident_body_each_block_cardinal_sight() -> void:
	for options: Dictionary in [{"wall": true}, {"body": [4, 3]}]:
		options["arrived"] = true
		options["known"] = [2, 3]
		var f := _fixture(options)
		if f.is_empty(): return
		var result := _advance(f, [7, 3])
		assert_true(result["ok"], result["diagnostic"])
		assert_eq(result["tracking"]["last_sighting"], {})
		assert_eq(result["tracking"]["phase"], "exhausted")
		assert_eq(result["contact_proposal"], {})
		assert_eq(_row(result["life"])["cell"], _cell([1, 3]))


func test_other_plane_never_transmits_sight_or_a_portal_step() -> void:
	var f := _fixture({"arrived": true, "known": [2, 3]})
	if f.is_empty(): return
	var source := Life.compile_source(f["geometry"])
	var indoor: Dictionary = {}
	for plane: Dictionary in f["geometry"]["planes"]:
		if plane["site_id"] != Catalog.RESIDENCE or plane["floor_id"] != "floor_1": continue
		var bounds: Array = plane["bounds"]
		for y in range(int(bounds[1]), int(bounds[1]) + int(bounds[3])):
			for x in range(int(bounds[0]), int(bounds[0]) + int(bounds[2])):
				var pose := _pose([x, y], Catalog.RESIDENCE, "floor_1")
				if not Jobs.pose_valid(pose, source): continue
				var free := true
				for row: Dictionary in f["life"]["residents"]:
					if _address(row) == Jobs.pose_address(pose): free = false
				if free: indoor = pose
	assert_false(indoor.is_empty())
	if indoor.is_empty(): return
	var result := Plan.advance(f["life"], f["jobs"], f["tracking"], f["geometry"], indoor)
	assert_true(result["ok"], result["diagnostic"])
	assert_eq(result["tracking"]["phase"], "exhausted")
	assert_eq(result["tracking"]["last_sighting"], {})
	assert_eq(_row(result["life"])["movement_edges"], [])
	assert_eq(_row(result["life"])["floor_id"], "exterior")


func test_two_edge_budget_uses_source_occupancy_and_deterministic_north_tie() -> void:
	var f := _fixture({"body": [4, 3]})
	if f.is_empty(): return
	var first := _advance(f, [7, 3])
	var again := _advance(f, [7, 3])
	assert_true(first["ok"], first["diagnostic"])
	assert_eq(first, again, "same accepted source and candidate input gives same entire output")
	var edges: Array = _row(first["life"])["movement_edges"]
	assert_eq(edges.size(), 2)
	assert_eq(edges[0]["from"]["cell"], _cell([1, 3]))
	assert_eq(edges[0]["to"]["cell"], _cell([1, 2]), "equal detours choose the north source edge")
	assert_eq(edges[1]["to"]["cell"], _cell([2, 2]))
	var source := Life.compile_source(f["geometry"])
	for edge: Dictionary in edges:
		assert_eq(edge["kind"], "cardinal")
		assert_true(source.edge_valid(edge["from"], edge["to"]))
		assert_ne(edge["to"]["cell"], _cell([4, 3]))
		assert_ne(edge["to"]["cell"], _cell([7, 3]))
	assert_true(Life.validate_response_source(first["life"], f["jobs"], f["geometry"]))


func test_lost_target_uses_only_last_sighting_then_one_search_decision() -> void:
	var f := _fixture()
	if f.is_empty(): return
	var seen := _advance(f, [7, 3])
	assert_true(seen["ok"], seen["diagnostic"])
	assert_false(seen["tracking"]["last_sighting"].is_empty())
	var life: Dictionary = seen["life"]
	var tracking: Dictionary = seen["tracking"]
	var original_job_hash := StateHash.of(f["jobs"])
	var entered_search := -1
	for _step in range(8):
		var result := Plan.advance(life, f["jobs"], tracking, f["geometry"], _pose(_cell([8, 5])))
		assert_true(result["ok"], result["diagnostic"])
		if not result["ok"]: return
		life = result["life"]
		tracking = result["tracking"]
		assert_eq(tracking["last_known_player"]["cell"], _cell([7, 3]), "unseen current player must not replace remembered location")
		assert_eq(tracking["last_sighting"], seen["tracking"]["last_sighting"])
		assert_eq(result["contact_proposal"], {})
		assert_eq(life["minute_of_day"], f["life"]["minute_of_day"])
		if tracking["phase"] == "searching": entered_search = int(tracking["decision_index"])
		if tracking["phase"] == "exhausted": break
	assert_eq(tracking["phase"], "exhausted")
	assert_gt(entered_search, 0)
	assert_eq(tracking["decision_index"], entered_search + 1)
	assert_eq(tracking["search_minutes"], 1)
	assert_eq(StateHash.of(f["jobs"]), original_job_hash, "old crime-linked job is neither rewritten nor deleted")
	assert_false(Plan.advance(life, f["jobs"], tracking, f["geometry"], _pose(_cell([8, 5])))["ok"])


func test_adjacent_contact_is_only_a_rederivable_preview_and_stops_before_player() -> void:
	var f := _fixture({"known": [2, 3]})
	if f.is_empty(): return
	var pose := _pose(_cell([2, 3]))
	var result := Plan.advance(f["life"], f["jobs"], f["tracking"], f["geometry"], pose)
	assert_true(result["ok"], result["diagnostic"])
	assert_eq(result["tracking"]["phase"], "contact_ready")
	assert_eq(_row(result["life"])["movement_edges"], [])
	assert_eq(result["contact_proposal"]["crime_id"], f["jobs"][f["id"]]["crime_id"])
	assert_eq(result["contact_proposal"]["pre_life_hash"], StateHash.of(f["life"]))
	assert_eq(result["contact_proposal"]["post_life_hash"], StateHash.of(result["life"]))
	assert_true(Plan.rederive_contact_proposal(f["life"], f["jobs"], f["tracking"], f["geometry"], pose, result["contact_proposal"])["ok"])
	var changed: Dictionary = result["contact_proposal"].duplicate(true)
	changed["crime_id"] = "crime#000002"
	assert_false(Plan.rederive_contact_proposal(f["life"], f["jobs"], f["tracking"], f["geometry"], pose, changed)["ok"])
	changed = result["contact_proposal"].duplicate(true)
	changed["new_authority"] = true
	assert_false(Plan.rederive_contact_proposal(f["life"], f["jobs"], f["tracking"], f["geometry"], pose, changed)["ok"])
	assert_false(Plan.advance(result["life"], f["jobs"], result["tracking"], f["geometry"], pose)["ok"])


func test_arrived_old_job_can_reacquire_and_continue_after_leaving_old_search_cell() -> void:
	var f := _fixture({"arrived": true, "known": [2, 3]})
	if f.is_empty(): return
	var first := _advance(f, [7, 3])
	assert_true(first["ok"], first["diagnostic"])
	assert_eq(_row(first["life"])["cell"], _cell([3, 3]))
	var next := Plan.advance(first["life"], f["jobs"], first["tracking"], f["geometry"], _pose(_cell([7, 3])))
	assert_true(next["ok"], next["diagnostic"])
	assert_eq(_row(next["life"])["cell"], _cell([5, 3]))
	assert_eq(f["jobs"][f["id"]]["phase"], "arrived")


func test_malformed_stale_and_inconsistent_candidate_inputs_refuse_without_mutation() -> void:
	var f := _fixture()
	if f.is_empty(): return
	var image := StateHash.of(f)
	for key: String in ["job_hash", "jobs_hash", "geometry_hash", "current_life_hash"]:
		var tracking: Dictionary = f["tracking"].duplicate(true)
		tracking[key] = "0".repeat(64)
		assert_false(Plan.advance(f["life"], f["jobs"], tracking, f["geometry"], _pose(_cell([7, 3])))["ok"])
	var changed: Dictionary = f["tracking"].duplicate(true)
	changed["last_known_player"]["cell"] = _cell([8, 3])
	assert_false(Plan.advance(f["life"], f["jobs"], changed, f["geometry"], _pose(_cell([7, 3])))["ok"])
	changed = f["tracking"].duplicate(true)
	changed["phase"] = "contact_ready"
	assert_false(Plan.advance(f["life"], f["jobs"], changed, f["geometry"], _pose(_cell([7, 3])))["ok"])
	changed = f["tracking"].duplicate(true)
	changed["last_sighting"] = {"decision_index": 1}
	assert_false(Plan.advance(f["life"], f["jobs"], changed, f["geometry"], _pose(_cell([7, 3])))["ok"])
	var stale_life: Dictionary = f["life"].duplicate(true)
	stale_life["residents"][0]["hunger"] += 1
	assert_false(Plan.advance(stale_life, f["jobs"], f["tracking"], f["geometry"], _pose(_cell([7, 3])))["ok"])
	var bad_pose := _pose(_cell([7, 3]))
	bad_pose["player_position_milli"][0] = 12.5
	assert_false(Plan.advance(f["life"], f["jobs"], f["tracking"], f["geometry"], bad_pose)["ok"])
	assert_false(Plan.begin({}, {"bad": 1}, "bad", f["geometry"])["ok"])
	assert_eq(StateHash.of(f), image)


func test_player_overlap_is_refused_and_outputs_do_not_alias_inputs_or_each_other() -> void:
	var f := _fixture({"known": [2, 3]})
	if f.is_empty(): return
	var image := StateHash.of(f)
	assert_false(_advance(f, [1, 3])["ok"], "actual officer body is not a legal player pose")
	var pose := _pose(_cell([2, 3]))
	var result := Plan.advance(f["life"], f["jobs"], f["tracking"], f["geometry"], pose)
	assert_true(result["ok"], result["diagnostic"])
	assert_eq(result["preimage"], {"life_hash": StateHash.of(f["life"]), "jobs_hash": StateHash.of(f["jobs"]),
		"tracking_hash": StateHash.of(f["tracking"]), "geometry_hash": StateHash.of(f["geometry"])})
	result["contact_proposal"]["player_pose"]["facing_row"] = 2
	assert_eq(result["tracking"]["contact_proposal"]["player_pose"]["facing_row"], 0)
	result["tracking"]["last_known_player"]["cell"][0] += 1
	_row(result["life"])["cell"][0] += 1
	assert_eq(StateHash.of(f), image)
	assert_eq(pose, _pose(_cell([2, 3])))


func test_candidate_keeps_other_residents_clock_stock_and_old_job_trajectory_unchanged() -> void:
	var f := _fixture()
	if f.is_empty(): return
	var source := Life.compile_source(f["geometry"])
	var pose := _pose(_cell([7, 3]))
	var legacy_before := Life.advance_response_minute_compiled(f["life"], f["jobs"], 0, 505, source, 100, pose)
	assert_true(legacy_before["ok"], legacy_before["diagnostic"])
	var candidate := Plan.advance(f["life"], f["jobs"], f["tracking"], f["geometry"], pose)
	assert_true(candidate["ok"], candidate["diagnostic"])
	for row: Dictionary in f["life"]["residents"]:
		if row["id"] != ROLES["officer"]: assert_eq(_row(candidate["life"], row["id"]), row)
	assert_eq(candidate["life"]["minute_of_day"], f["life"]["minute_of_day"])
	assert_eq(candidate["life"]["kitchen"], f["life"]["kitchen"])
	assert_eq(candidate["tracking"]["decision_index"], 1)
	assert_eq(_row(candidate["life"])["goal_anchor"], _row(f["life"])["goal_anchor"])
	assert_eq(_row(candidate["life"])["goal_activity"], _row(f["life"])["goal_activity"])
	var legacy_after := Life.advance_response_minute_compiled(f["life"], f["jobs"], 0, 505, source, 100, pose)
	assert_eq(legacy_after, legacy_before, "candidate preview does not rewrite old job motion or ordinary clock rules")
