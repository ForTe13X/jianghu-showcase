extends GutTest
## Pure source-real Life fixtures. Terminal HP and arranged endpoints are unit
## inputs, not authenticated combat, World adoption, Save22 or native play.
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Jobs = preload("res://labs/skeleton_lab/life/qinghe_civil_response_jobs.gd")
const Presence = preload("res://labs/skeleton_lab/life/qinghe_resident_presence.gd")
const Resources = preload("res://labs/skeleton_lab/life/qinghe_resident_resources.gd")
const Catalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Combat = preload("res://game/battle/local_civilian_combat_catalog.gd")
const Profession = preload("res://game/battle/local_civilian_profession_catalog.gd")
const Hash = preload("res://core/state_hash.gd")
const A_HE := "npc.qinghe.a_he"
const LIN := "npc.qinghe.lin_wan"
const LU := "npc.qinghe.lu_qing"
const BATTLE := "rt.battle.local_civilian_v6_life_unit_1"
var _geometry: Dictionary
var _source: Catalog.SourceContext
var _resources: Dictionary


func before_all() -> void:
	_geometry = Layout.life_geometry()
	_source = Life.compile_source(_geometry)
	assert_not_null(_source)
	var combat: Dictionary = Combat.load_catalog()
	var profession: Dictionary = Profession.load_catalog()
	assert_true(combat.get("ok", false))
	assert_true(profession.get("ok", false))
	_resources = Resources.initial(combat["profiles"], profession["profiles"])
	assert_true(Resources.is_valid(_resources))


func test_explicit_adoption_is_closed_detached_and_preserves_lu_assignment_semantics() -> void:
	var old: Dictionary = _life4()
	var before: String = Hash.of(old)
	var adopted: Dictionary = Life.plan_enable_resident_recovery(old, {}, _geometry)
	assert_true(adopted.get("ok", false), str(adopted.get("diagnostic")))
	if not adopted.get("ok", false): return
	var life: Dictionary = adopted["life"]
	assert_eq(life["schema_version"], 5)
	assert_eq(life["recoveries"], {})
	assert_eq(_as_life4(life), old)
	assert_eq(Hash.of(old), before)
	assert_true(Life.validate_injury_source(life, {}, _resources, _geometry))
	assert_false(Life.advance_response_minute_compiled(life, {}, 0, 481,
		_source, 20, _pose([32, 72])).get("ok", false), "Life5 cannot bypass its resource-aware minute")
	var again: Dictionary = Life.plan_enable_resident_recovery(life, {}, _geometry)
	assert_true(again.get("ok", false))
	again["life"]["residents"][0]["cell"][0] = 0
	assert_ne(life["residents"][0]["cell"][0], 0)
	for version: int in [1, 2, 3, 4]:
		var legacy: Dictionary = Life.initial_state() if version == 1 else _life4()
		legacy["schema_version"] = version
		if version < 4: legacy.erase("assignments")
		assert_true(Life.is_valid(legacy))
		legacy["recoveries"] = {}
		assert_false(Life.is_valid(legacy), "old closed versions cannot claim recovery")
	var unknown: Dictionary = life.duplicate(true)
	unknown["schema_version"] = 6
	assert_false(Life.is_valid(unknown))
	var away: Dictionary = Life.plan_away(life, {}, LU, "assignment.lu_qing.000001", _geometry)
	assert_true(away.get("ok", false), str(away.get("diagnostic")))
	if not away.get("ok", false): return
	var lu_before: Dictionary = _row(away["life"], LU).duplicate(true)
	var advanced: Dictionary = _next(_bundle(away["life"]))
	assert_true(advanced.get("ok", false), str(advanced.get("diagnostic")))
	if advanced.get("ok", false):
		assert_eq(_row(advanced["life"], LU), lu_before, "away Lu still freezes needs and motion")
		assert_false(Presence.resident_present(advanced["life"], LU))
		assert_false(advanced["resident_resources"]["residents"].has(LU))


func test_healthy_resource_aware_minutes_match_existing_life4_trajectories_and_kitchen() -> void:
	var old: Dictionary = _life4()
	var state: Dictionary = _bundle(_life5(old))
	for _minute: int in range(24):
		var old_hash: String = Hash.of(old)
		var state_hash: String = Hash.of(state)
		var a: Dictionary = Life.advance_response_minute_compiled(old, {}, 0,
			(int(old["minute_of_day"]) + 1) % 1440, _source, 20, _pose([32, 72]))
		var b: Dictionary = _next(state)
		assert_true(a.get("ok", false), str(a.get("diagnostic")))
		assert_true(b.get("ok", false), str(b.get("diagnostic")))
		if not a.get("ok", false) or not b.get("ok", false): return
		assert_eq(Hash.of(old), old_hash)
		assert_eq(Hash.of(state), state_hash)
		assert_eq(b["events"], a["events"])
		assert_eq(b["grain_consumed"], a["grain_consumed"])
		assert_eq(b["response_jobs"], a["response_jobs"])
		assert_eq(_as_life4(b["life"]), a["life"])
		assert_eq(b["resident_resources"], _resources)
		old = a["life"]
		state = b


func test_terminal_recovery_binds_actual_endpoints_and_post_rebase_cannot_move_or_forge_a_body() -> void:
	var life: Dictionary = _life5()
	var endpoint: Dictionary = _near_home(life, A_HE)
	var dto: Dictionary = _dto(A_HE, endpoint)
	var health: Dictionary = Resources.plan_terminal(_resources, {}, {A_HE: _endpoint(A_HE, 0)}, BATTLE)
	assert_true(health.get("ok", false))
	var before: String = Hash.of([life, _resources, dto])
	var installed: Dictionary = Life.plan_resident_injury_terminal(life, {}, dto,
		_resources, health["resources"], health["recoveries"], _geometry)
	assert_true(installed.get("ok", false), str(installed.get("diagnostic")))
	if not installed.get("ok", false): return
	assert_eq(_address(_row(installed["life"], A_HE)), endpoint)
	assert_eq(_row(installed["life"], A_HE)["route"], [])
	assert_eq(_row(installed["life"], A_HE)["movement_edges"], [])
	assert_true(Presence.resident_present(installed["life"], A_HE))
	assert_false(Presence.resident_available(installed["life"], A_HE))
	assert_eq(Hash.of([life, _resources, dto]), before)
	assert_false(Life.plan_resident_recovery_on_rebased(life, {}, dto,
		health["resources"], health["recoveries"], _geometry).get("ok", false),
		"post-rebase API must refuse an endpoint that was not physically installed")
	var rebased: Dictionary = Life.rebase_local(life, {}, dto, _geometry)
	assert_true(rebased.get("ok", false))
	if not rebased.get("ok", false): return
	var physical_before: Array = _poses(rebased["life"])
	var post: Dictionary = Life.plan_resident_recovery_on_rebased(rebased["life"], {}, dto,
		health["resources"], health["recoveries"], _geometry)
	assert_true(post.get("ok", false), str(post.get("diagnostic")))
	if post.get("ok", false):
		assert_eq(_poses(post["life"]), physical_before, "installing health is not another physical rebase")
		assert_eq(post["life"], installed["life"])
	var wrong: Dictionary = health["recoveries"].duplicate(true)
	wrong[A_HE]["battle_id"] = "rt.battle.unrelated"
	assert_false(Life.plan_resident_recovery_on_rebased(rebased["life"], {}, dto,
		health["resources"], wrong, _geometry).get("ok", false))
	var overlap: Dictionary = dto.duplicate(true)
	overlap["actor_poses"]["resident"] = Jobs.pose_address(dto["player_pose"])
	assert_false(Life.plan_resident_injury_terminal(life, {}, overlap,
		_resources, health["resources"], health["recoveries"], _geometry).get("ok", false))


func test_zero_hp_holds_sixty_real_minutes_then_wakes_before_any_following_edge() -> void:
	var life: Dictionary = _life5()
	var endpoint: Dictionary = _near_home(life, A_HE)
	var state: Dictionary = _terminal(life, A_HE, 0, endpoint)
	if state.is_empty(): return
	var kitchen_before: Dictionary = state["life"]["kitchen"].duplicate(true)
	for minute: int in range(60):
		state = _next(state)
		assert_true(state.get("ok", false), str(state.get("diagnostic")))
		if not state.get("ok", false): return
		assert_eq(_address(_row(state["life"], A_HE)), endpoint)
		assert_eq(_row(state["life"], A_HE)["movement_edges"], [])
		assert_eq(state["resident_resources"]["residents"][A_HE]["hp"], 0 if minute < 59 else 1)
	assert_eq(state["life"]["recoveries"][A_HE]["phase"], "returning")
	assert_eq(state["life"]["recoveries"][A_HE]["progress_minutes"], 0)
	assert_eq(state["life"]["kitchen"], kitchen_before, "unconscious cook cannot produce or debit grain")
	state = _next(state)
	assert_true(state.get("ok", false), str(state.get("diagnostic")))
	if not state.get("ok", false): return
	assert_eq(_address(_row(state["life"], A_HE)), _home(A_HE))
	assert_false(_row(state["life"], A_HE)["movement_edges"].is_empty(), "wake is followed by a real later source edge")
	for edge: Dictionary in _row(state["life"], A_HE)["movement_edges"]:
		assert_true(_source.edge_valid(edge["from"], edge["to"]))
	assert_eq(state["resident_resources"]["residents"][A_HE]["hp"], 1)
	assert_eq(state["life"]["recoveries"][A_HE]["phase"], "resting")
	assert_eq(state["life"]["recoveries"][A_HE]["progress_minutes"], 0)


func test_only_actual_home_rest_heals_after_arrival_and_typed_resume_matches_fine_minutes() -> void:
	var life: Dictionary = _life5()
	var hp: int = int(_resources["residents"][A_HE]["hp_max"]) - 12
	var state: Dictionary = _terminal(life, A_HE, hp, _near_home(life, A_HE))
	if state.is_empty(): return
	state = _next(state)
	assert_true(state.get("ok", false), str(state.get("diagnostic")))
	if not state.get("ok", false): return
	assert_eq(_address(_row(state["life"], A_HE)), _home(A_HE))
	assert_eq(state["resident_resources"]["residents"][A_HE]["hp"], hp, "arrival itself gives no HP")
	assert_eq(state["life"]["recoveries"][A_HE]["progress_minutes"], 0)
	var split: Dictionary = state.duplicate(true)
	for _minute: int in range(59):
		state = _next(state)
		if not state.get("ok", false):
			assert_true(false, str(state.get("diagnostic")))
			return
	assert_eq(state["resident_resources"]["residents"][A_HE]["hp"], hp)
	state = _next(state)
	assert_eq(state["resident_resources"]["residents"][A_HE]["hp"], hp + 10)
	for _minute: int in range(60): state = _next(state)
	for _minute: int in range(60): split = _next(split)
	# Typed transport preserves integer grammar; this is not a SaveManager claim.
	var transported: Variant = bytes_to_var(var_to_bytes(split))
	assert_true(transported is Dictionary)
	split = transported
	for _minute: int in range(60): split = _next(split)
	assert_eq(split, state)
	assert_eq(state["resident_resources"]["residents"][A_HE]["hp"], hp + 12)
	assert_false(state["life"]["recoveries"].has(A_HE))
	assert_true(Presence.resident_available(state["life"], A_HE))
	assert_true(Life.validate_injury_compiled(state["life"], {}, state["resident_resources"], _source))


func test_second_injury_interrupts_home_rest_and_rebases_once_to_the_actual_new_endpoint() -> void:
	var life: Dictionary = _life5()
	var first: Dictionary = _terminal(life, A_HE, 40, _home(A_HE))
	if first.is_empty(): return
	first = _next(first)
	for _minute: int in range(17): first = _next(first)
	assert_eq(first["life"]["recoveries"][A_HE]["phase"], "resting")
	assert_eq(first["life"]["recoveries"][A_HE]["progress_minutes"], 17)
	var endpoint: Dictionary = _near_home(first["life"], A_HE)
	var dto: Dictionary = _dto(A_HE, endpoint, "rt.battle.local_civilian_v6_life_unit_2")
	var health: Dictionary = Resources.plan_terminal(first["resident_resources"], first["life"]["recoveries"],
		{A_HE: _endpoint(A_HE, 23)}, dto["battle_id"])
	assert_true(health.get("ok", false))
	var rebased: Dictionary = Life.rebase_local(first["life"], {}, dto, _geometry)
	assert_true(rebased.get("ok", false), str(rebased.get("diagnostic")))
	if not rebased.get("ok", false): return
	var after: Dictionary = Life.plan_resident_recovery_on_rebased(rebased["life"], {}, dto,
		health["resources"], health["recoveries"], _geometry)
	assert_true(after.get("ok", false), str(after.get("diagnostic")))
	if not after.get("ok", false): return
	assert_eq(_address(_row(after["life"], A_HE)), endpoint)
	assert_eq(after["life"]["recoveries"][A_HE]["phase"], "returning")
	assert_eq(after["life"]["recoveries"][A_HE]["progress_minutes"], 0)
	assert_eq(_row(after["life"], A_HE)["movement_edges"], [])
	assert_true(Life.validate_injury_compiled(after["life"], {}, health["resources"], _source))


func test_injured_reporter_preserves_undelivered_job_but_does_not_freeze_delivered_officer() -> void:
	var life: Dictionary = _life5()
	_arrange(life, LIN, _street([32, 75]), "home_lin_wan", "rest")
	_arrange(life, LU, _street([32, 72]), "home_lu_qing", "rest")
	var state: Dictionary = _terminal(life, LIN, 31, _street([32, 75]))
	if state.is_empty(): return
	var job: Dictionary = _job()
	state["response_jobs"] = {job["job_id"]: job}
	assert_true(Life.validate_injury_compiled(state["life"], state["response_jobs"], state["resident_resources"], _source))
	var before: Dictionary = state["response_jobs"].duplicate(true)
	for _minute: int in range(2):
		state = _next(state)
		assert_true(state.get("ok", false), str(state.get("diagnostic")))
		if not state.get("ok", false): return
		assert_eq(state["response_jobs"], before, "held reporter cannot progress or erase the actual report")
	# A distinct labelled delivered unit preimage: no claim that the held report delivered.
	var delivered: Dictionary = Jobs.pursuit_job(job)
	delivered["phase"] = "approaching"
	delivered["report_progress_ticks"] = 30
	delivered["report_delivery"] = {"kind": "civil_time", "day": 0, "minute": 480}
	delivered["last_known_player"] = _street([33, 75])
	state["response_jobs"] = {delivered["job_id"]: delivered}
	assert_true(Life.validate_injury_compiled(state["life"], state["response_jobs"], state["resident_resources"], _source))
	state = _next(state)
	assert_true(state.get("ok", false), str(state.get("diagnostic")))
	if state.get("ok", false):
		assert_false(_row(state["life"], LU)["movement_edges"].is_empty(), "old reporter injury cannot freeze an already delivered pursuit")
		assert_eq(state["response_jobs"][job["job_id"]]["crime_id"], job["crime_id"])
		assert_eq(state["response_jobs"][job["job_id"]]["battle_id"], job["battle_id"])


func test_current_player_body_blocks_injured_home_edge_without_remote_bookmark_healing() -> void:
	var life: Dictionary = _life5()
	var state: Dictionary = _terminal(life, A_HE, 30, _near_home(life, A_HE))
	if state.is_empty(): return
	var before: Dictionary = _address(_row(state["life"], A_HE))
	var home_pose: Dictionary = _pose_at(_home(A_HE))
	var blocked: Dictionary = _next(state, home_pose)
	assert_true(blocked.get("ok", false), str(blocked.get("diagnostic")))
	if not blocked.get("ok", false): return
	assert_eq(_address(_row(blocked["life"], A_HE)), before)
	assert_eq(_row(blocked["life"], A_HE)["movement_edges"], [])
	assert_eq(blocked["life"]["recoveries"][A_HE]["phase"], "returning")
	assert_eq(blocked["life"]["recoveries"][A_HE]["progress_minutes"], 0)
	assert_eq(blocked["resident_resources"], state["resident_resources"])
	var absent: Dictionary = _next(state)
	assert_true(absent.get("ok", false), str(absent.get("diagnostic")))
	if absent.get("ok", false):
		assert_eq(_address(_row(absent["life"], A_HE)), _home(A_HE), "no explicit player presence means no ghost home blocker")
		assert_eq(absent["resident_resources"], state["resident_resources"])


func _life4() -> Dictionary:
	var initial: Dictionary = Life.initial_expanded_state()
	initial["schema_version"] = 3
	var plan: Dictionary = Life.plan_enable_assignment_presence(initial, {}, _geometry)
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	return plan.get("life", {})


func _life5(old: Dictionary = {}) -> Dictionary:
	var plan: Dictionary = Life.plan_enable_resident_recovery(_life4() if old.is_empty() else old, {}, _geometry)
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	return plan.get("life", {})


func _as_life4(life: Dictionary) -> Dictionary:
	var out: Dictionary = life.duplicate(true)
	out.erase("recoveries")
	out["schema_version"] = 4
	return out


func _bundle(life: Dictionary) -> Dictionary:
	return {"life": life, "response_jobs": {}, "resident_resources": _resources.duplicate(true)}


func _next(state: Dictionary, current_player_pose: Dictionary = {}) -> Dictionary:
	return Life.advance_injury_minute_compiled(state["life"], state["response_jobs"], state["resident_resources"],
		0, (int(state["life"]["minute_of_day"]) + 1) % 1440, _source, 20, _pose([31, 84]), current_player_pose)


func _terminal(life: Dictionary, id: String, hp: int, address: Dictionary) -> Dictionary:
	var health: Dictionary = Resources.plan_terminal(_resources, life["recoveries"], {id: _endpoint(id, hp)}, BATTLE)
	assert_true(health.get("ok", false), str(health.get("diagnostic")))
	if not health.get("ok", false): return {}
	var planned: Dictionary = Life.plan_resident_injury_terminal(life, {}, _dto(id, address),
		_resources, health["resources"], health["recoveries"], _geometry)
	assert_true(planned.get("ok", false), str(planned.get("diagnostic")))
	if not planned.get("ok", false): return {}
	return {"life": planned["life"], "response_jobs": {}, "resident_resources": health["resources"]}


func _endpoint(id: String, hp: int) -> Dictionary:
	var row: Dictionary = _resources["residents"][id]
	return {"hp": hp, "hp_max": row["hp_max"], "qi": 0, "qi_max": row["qi_max"], "downed_tick": 19 if hp == 0 else -1}


func _dto(id: String, address: Dictionary, battle: String = BATTLE) -> Dictionary:
	return {"schema_version": 1, "battle_id": battle, "setup_hash": "a".repeat(64),
		"actor_map": {"player": "player", "resident": id}, "actor_poses": {"resident": address.duplicate(true)},
		"player_pose": _pose([31, 84])}


func _row(life: Dictionary, id: String) -> Dictionary:
	for row: Dictionary in life["residents"]:
		if row["id"] == id: return row
	return {}


func _address(row: Dictionary) -> Dictionary:
	return {"site_id": row["site_id"], "floor_id": row["floor_id"], "cell": row["cell"].duplicate()}


func _home(id: String) -> Dictionary:
	return _address(Catalog.anchor(String(Catalog.profile(id)["home_anchor"])))


func _near_home(life: Dictionary, id: String) -> Dictionary:
	var home: Dictionary = _home(id)
	for delta: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]:
		var candidate: Dictionary = home.duplicate(true)
		candidate["cell"] = [int(home["cell"][0]) + int(delta[0]), int(home["cell"][1]) + int(delta[1])]
		if not _source.edge_valid(candidate, home): continue
		var occupied: bool = false
		for row: Dictionary in life["residents"]:
			if row["id"] != id and _address(row) == candidate: occupied = true
		if not occupied: return candidate
	assert_true(false, "real source must provide a free cardinal home approach")
	return {}


func _poses(life: Dictionary) -> Array:
	var rows: Array = []
	for row: Dictionary in life["residents"]: rows.append(_address(row))
	return rows


func _street(cell: Array) -> Dictionary:
	return {"site_id": "street", "floor_id": "exterior", "cell": cell.duplicate()}


func _pose(cell: Array) -> Dictionary:
	return _pose_at(_street(cell))


func _pose_at(address: Dictionary) -> Dictionary:
	return {"schema_version": 1, "screen": "town", "tile_id": Layout.TILE_ID,
		"site_id": address["site_id"], "floor_id": address["floor_id"], "transition": "none", "facing_row": 0,
		"player_position_milli": [int(address["cell"][0]) * 16000 + 8000, int(address["cell"][1]) * 16000 + 8000]}


func _arrange(life: Dictionary, id: String, address: Dictionary, goal_id: String, activity: String) -> void:
	var row: Dictionary = _row(life, id)
	row["site_id"] = address["site_id"]
	row["floor_id"] = address["floor_id"]
	row["cell"] = address["cell"].duplicate()
	row["goal_anchor"] = goal_id
	row["goal_activity"] = activity
	var goal: Dictionary = _address(Catalog.anchor(goal_id))
	row["route"] = _source.route(address, goal)
	row["activity"] = activity if row["route"].is_empty() and address == goal else "travel"
	row["movement_edges"] = []
	row["activity_progress"] = 0
	row["blocked_reason"] = ""


func _job() -> Dictionary:
	return {"schema_version": 1, "job_id": "response.rt.battle.local_civilian_v3_000001",
		"battle_id": "rt.battle.local_civilian_v3_000001", "crime_id": "crime#000001",
		"setup_hash": "a".repeat(64), "source_origin_world_revision_hash": "b".repeat(64),
		"policy_id": Jobs.POLICY_ID, "resident_id": A_HE, "reporter_id": LIN,
		"officer_id": LU, "phase": "messenger", "report_ticks_required": 30, "report_progress_ticks": 0,
		"report_tick": -1, "officer_engage_tick": -1, "officer_capture_tick": -1,
		"last_known_player": _street([32, 72]), "report_delivery": {},
		"officer_self_defense": false, "officer_self_defense_tick": -1}
