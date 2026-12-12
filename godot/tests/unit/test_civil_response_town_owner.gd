extends GutTest
## Detached owner tests. Explicit terminal DTOs below exercise geometry/rebase,
## not attack authorization, a native journey or a human controller playtest.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Catalog = preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const Jobs = preload("res://labs/skeleton_lab/life/qinghe_civil_response_jobs.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const OldTransaction = preload("res://game/battle/local_civilian_battle_transaction.gd")
const OLD_PENDING := "res://data/saves/fixtures/save_v17_actual_lu_pending_active7.json"
const OLD_SHA := "39db8fd07d6fc7a5b2817b51b8077ecd9f071359921083b419ed9bc45416cd20"
const ROLES := {"resident": "npc.qinghe.a_he", "reporter": "npc.qinghe.lin_wan", "officer": "npc.qinghe.lu_qing"}


func _pose(cell: Array = [32, 72]) -> Dictionary:
	return {"schema_version": 1, "screen": "town", "tile_id": "tile.qinghe.town",
		"site_id": "street", "floor_id": "exterior", "transition": "none", "facing_row": 0,
		"player_position_milli": [int(cell[0]) * 16000 + 8000, int(cell[1]) * 16000 + 8000]}


func _rng(state: Dictionary) -> RngService:
	var rng := RngService.new(World.run_seed(state))
	rng.restore_cursors(World.decode_rng_cursors(state.get(World.RNG_CURSORS_KEY, {})))
	return rng


func _fresh_504() -> Dictionary:
	var fresh := World.new_hex_game(91)
	var plan := World.plan_advance_civil_time(fresh, 24, Layout.life_geometry(), _rng(fresh))
	assert_true(plan.get("ok", false), "actual public neutral minute plan: " + String(plan.get("diagnostic", "")))
	if not plan.get("ok", false): return {}
	return plan["candidate_state"]


func _row(life: Dictionary, id: String) -> Dictionary:
	for row: Dictionary in life["residents"]:
		if row["id"] == id: return row
	return {}


func _address(row: Dictionary) -> Dictionary:
	return {"site_id": row["site_id"], "floor_id": row["floor_id"], "cell": row["cell"].duplicate()}


func _dto(life: Dictionary, phase: String = "messenger") -> Dictionary:
	var poses := {}
	for role: String in ROLES: poses[role] = _address(_row(life, ROLES[role]))
	return {"schema_version": 1, "battle_id": "rt.battle.local_civilian_v3_000001",
		"setup_hash": "a".repeat(64), "source_origin_world_revision_hash": "b".repeat(64),
		"crime_id": "crime#000001", "participant_map": ROLES.duplicate(true),
		"progress": {"phase": phase, "report_progress_ticks": 0, "report_ticks_required": 30,
			"report_tick": -1, "officer_engage_tick": -1, "officer_capture_tick": -1,
			"last_known_player": Jobs.pose_address(_pose()), "close_reason": "",
			"officer_self_defense": false, "officer_self_defense_tick": -1},
		"actor_poses": poses, "player_pose": _pose(), "disposition": "escape"}


func _life3() -> Dictionary:
	var state := _fresh_504()
	if state.is_empty(): return {}
	var enabled := World.plan_enable_civil_response(state, Layout.life_geometry(), _pose())
	assert_true(enabled.get("ok", false), String(enabled.get("diagnostic", "")))
	return enabled.get("candidate_state", {}).get("qinghe_town", {}).get("life", {})


func test_neutral_fresh_504_reaches_actual_bridge_case_without_a_battle_or_pose_injection() -> void:
	var state := _fresh_504()
	if state.is_empty(): return
	var life: Dictionary = state[World.QINGHE_TOWN_KEY]["life"]
	assert_eq(life["minute_of_day"], 504)
	assert_eq(_row(life, ROLES["resident"])["cell"], [33, 72])
	assert_eq(_row(life, ROLES["reporter"])["cell"], [32, 68])
	assert_eq(_row(life, ROLES["officer"])["cell"], [33, 75])
	assert_eq(_row(life, ROLES["officer"])["goal_anchor"], "work_lu_qing")
	assert_eq(state[World.ACTIVE_BATTLE_KEY], {})
	assert_eq(state["wanted"]["crimes"], [])
	assert_eq(state["battles_fought"], 0)
	assert_true(Life.validate_source(life, Layout.life_geometry()))


func test_explicit_adoption_changes_only_town_version_life_version_jobs_and_pose() -> void:
	var before := _fresh_504()
	if before.is_empty(): return
	var hash_before := StateHash.of(before)
	var planned := World.plan_enable_civil_response(before, Layout.life_geometry(), _pose())
	assert_true(planned.get("ok", false))
	if not planned.get("ok", false): return
	var candidate: Dictionary = planned["candidate_state"]
	assert_eq(StateHash.of(before), hash_before)
	assert_eq(candidate[World.QINGHE_TOWN_KEY]["schema_version"], 4)
	assert_eq(candidate[World.QINGHE_TOWN_KEY]["life"]["schema_version"], 3)
	var reconstructed := candidate.duplicate(true)
	reconstructed[World.QINGHE_TOWN_KEY] = before[World.QINGHE_TOWN_KEY].duplicate(true)
	assert_eq(reconstructed, before)
	assert_true(World.validate_civil_response_town(candidate, Layout.life_geometry()))
	var again := World.plan_enable_civil_response(candidate, Layout.life_geometry(), _pose([32, 73]))
	assert_true(again.get("already_enabled", false))
	assert_eq(again["candidate_state"], candidate, "idempotent adoption cannot replace durable navigation")


func test_bad_source_pose_refuses_without_changing_world_or_rng() -> void:
	var before := World.new_hex_game(91)
	var image := before.duplicate(true)
	var bad := _pose([8, 5])
	assert_false(World.plan_enable_civil_response(before, Layout.life_geometry(), bad).get("ok", false))
	assert_eq(before, image)
	bad = _pose()
	bad["player_position_milli"][0] = 520000.5
	assert_false(World.plan_enable_civil_response(before, Layout.life_geometry(), bad).get("ok", false))


func test_life3_requires_joint_minute_and_empty_jobs_preserve_ordinary_arithmetic() -> void:
	var life := _life3()
	if life.is_empty(): return
	var source := Life.compile_source(Layout.life_geometry())
	var ordinary := life.duplicate(true)
	ordinary["schema_version"] = 2
	var old_step := Life.advance_minute_compiled(ordinary, 0, 505, source, 100)
	assert_false(Life.advance_minute_compiled(life, 0, 505, source, 100).get("ok", false))
	var step := Life.advance_response_minute_compiled(life, {}, 0, 505, source, 100, _pose())
	assert_true(step.get("ok", false), String(step.get("diagnostic", "")))
	if not step.get("ok", false): return
	var normalized: Dictionary = step["life"].duplicate(true)
	normalized["schema_version"] = 2
	assert_eq(normalized, old_step["life"])
	assert_eq(step["grain_consumed"], old_step["grain_consumed"])


func test_early_escape_exports_unfinished_messenger_then_real_minute_edges() -> void:
	var life := _life3()
	if life.is_empty(): return
	var dto := _dto(life)
	var rebased := Life.rebase_response(life, {}, dto, Layout.life_geometry())
	assert_true(rebased.get("ok", false), String(rebased.get("diagnostic", "")))
	if not rebased.get("ok", false): return
	assert_true(Jobs.has_unfinished(rebased["response_jobs"]))
	var before_officer := _row(rebased["life"], ROLES["officer"]).duplicate(true)
	var step := Life.advance_response_minute_compiled(rebased["life"], rebased["response_jobs"],
		0, 505, Life.compile_source(Layout.life_geometry()), 100, _pose())
	assert_true(step.get("ok", false), String(step.get("diagnostic", "")))
	if not step.get("ok", false): return
	var reporter := _row(step["life"], ROLES["reporter"])
	assert_eq(reporter["movement_edges"].size(), 2)
	assert_eq(_row(step["life"], ROLES["officer"])["cell"], before_officer["cell"], "Lu waits for adjacent physical report")
	for edge: Dictionary in reporter["movement_edges"]:
		assert_true(Life.compile_source(Layout.life_geometry()).edge_valid(edge["from"], edge["to"]))
		assert_ne(edge["to"], Jobs.pose_address(_pose()), "job route cannot pass through actual player")
	assert_true(Life.validate_response_source(step["life"], step["response_jobs"], Layout.life_geometry()))


func test_adjacent_delivery_then_approach_search_and_routine_release_are_durable_phases() -> void:
	var life := _life3()
	if life.is_empty(): return
	var dto := _dto(life, "reporting")
	dto["actor_poses"]["reporter"]["cell"] = [32, 75]
	dto["progress"]["last_known_player"]["cell"] = [33, 73]
	var rebased := Life.rebase_response(life, {}, dto, Layout.life_geometry())
	assert_true(rebased.get("ok", false), String(rebased.get("diagnostic", "")))
	if not rebased.get("ok", false): return
	var source := Life.compile_source(Layout.life_geometry())
	var jobs: Dictionary = rebased["response_jobs"]
	var current: Dictionary = rebased["life"]
	var id: String = jobs.keys()[0]
	for minute in range(505, 515):
		var step := Life.advance_response_minute_compiled(current, jobs, 0, minute, source, 100, _pose([32, 73]))
		assert_true(step.get("ok", false), String(step.get("diagnostic", "")))
		if not step.get("ok", false): return
		current = step["life"]
		jobs = step["response_jobs"]
		if jobs[id]["phase"] == "completed": break
	assert_eq(jobs[id]["phase"], "completed")
	assert_eq(jobs[id]["report_delivery"]["kind"], "civil_time")
	assert_eq(jobs[id]["report_tick"], -1, "civil delivery cannot invent an old battle tick")
	assert_false(Jobs.has_unfinished(jobs))
	assert_eq(Jobs.held_actor_ids(jobs), [])
	assert_true(Life.validate_response_source(current, jobs, Layout.life_geometry()))


func test_terminal_rebase_uses_actual_cells_and_rebuilds_original_authored_commitment() -> void:
	var life := _life3()
	if life.is_empty(): return
	var dto := _dto(life)
	dto["actor_poses"]["officer"]["cell"] = [33, 74]
	var rebased := Life.rebase_response(life, {}, dto, Layout.life_geometry())
	assert_true(rebased.get("ok", false), String(rebased.get("diagnostic", "")))
	if not rebased.get("ok", false): return
	var officer := _row(rebased["life"], ROLES["officer"])
	assert_eq(officer["cell"], [33, 74])
	assert_eq(officer["goal_anchor"], "work_lu_qing")
	assert_eq(officer["route"].back()["cell"], [78, 43])
	assert_eq(rebased["life"]["minute_of_day"], 504)
	assert_eq(rebased["life"]["kitchen"], life["kitchen"])


func test_rebased_and_held_reporter_preserves_capacity_block_until_actual_routine_replan() -> void:
	var life := _life3()
	if life.is_empty(): return
	var source := Life.compile_source(Layout.life_geometry())
	var reporter := _row(life, ROLES["reporter"])
	var blocker := _row(life, "npc.qinghe.shen_shuoshu")
	var goal := Catalog.anchor(String(reporter["goal_anchor"]))
	# Explicit source-valid traffic setup: Shen physically occupies Lin's work
	# destination while retaining his own real authored home commitment.
	blocker["site_id"] = goal["site_id"]
	blocker["floor_id"] = goal["floor_id"]
	blocker["cell"] = goal["cell"].duplicate()
	blocker["route"] = source.route(_address(blocker), _address(Catalog.anchor(String(blocker["goal_anchor"]))))
	blocker["activity"] = "travel"
	blocker["activity_progress"] = 0
	blocker["blocked_reason"] = ""
	blocker["movement_edges"] = []
	reporter["route"] = []
	reporter["activity"] = "waiting"
	reporter["activity_progress"] = 0
	reporter["blocked_reason"] = "capacity"
	reporter["movement_edges"] = []
	assert_false((blocker["route"] as Array).is_empty())
	assert_true(Life.validate_response_source(life, {}, Layout.life_geometry()), "capacity-blocked non-goal pose is a valid source state")
	var before := life.duplicate(true)
	var dto := _dto(life, "reporting")
	dto["actor_poses"]["reporter"]["cell"] = [32, 75]
	var rebased := Life.rebase_response(life, {}, dto, Layout.life_geometry())
	assert_true(rebased.get("ok", false), String(rebased.get("diagnostic", "")))
	assert_eq(life, before, "pure rebase cannot mutate its input")
	if not rebased.get("ok", false): return
	reporter = _row(rebased["life"], ROLES["reporter"])
	assert_eq(reporter["goal_anchor"], goal["id"])
	assert_eq(reporter["route"], [], "an occupied destination cannot acquire a new routine lease")
	assert_eq(reporter["blocked_reason"], "capacity")
	var step := Life.advance_response_minute_compiled(rebased["life"], rebased["response_jobs"],
		0, 505, source, 100, _pose())
	assert_true(step.get("ok", false), String(step.get("diagnostic", "")))
	if not step.get("ok", false): return
	reporter = _row(step["life"], ROLES["reporter"])
	assert_eq(reporter["cell"], [32, 75], "reporting holds the actual adjacent messenger")
	assert_eq(reporter["goal_anchor"], goal["id"])
	assert_eq(reporter["route"], [])
	assert_eq(reporter["blocked_reason"], "capacity", "held work preserves its valid reason until a real routine replan")
	assert_true(Life.validate_response_source(step["life"], step["response_jobs"], Layout.life_geometry()))


func test_withdrawal_preserves_all_life_and_unknown_close_cannot_erase_job() -> void:
	var life := _life3()
	if life.is_empty(): return
	var dto := _dto(life, "waiting_offense")
	dto["crime_id"] = ""
	dto["disposition"] = "withdrawal"
	var result := Life.rebase_response(life, {}, dto, Layout.life_geometry())
	assert_true(result.get("ok", false))
	assert_eq(result["life"], life)
	assert_eq(result["response_jobs"], {})
	dto = _dto(life, "closed")
	assert_false(Jobs.terminal_export_valid(dto))
	dto["progress"]["close_reason"] = "reporter_incapacitated"
	result = Life.rebase_response(life, {}, dto, Layout.life_geometry())
	assert_true(result.get("ok", false))
	assert_eq(result["response_jobs"], {}, "physical incapacitation cancels delivery; it never transmits it")


func test_direct_officer_self_defense_is_distinct_from_a_delivered_report() -> void:
	var life := _life3()
	if life.is_empty(): return
	var dto := _dto(life, "engaged")
	dto["progress"]["officer_engage_tick"] = 141
	assert_false(Jobs.terminal_export_valid(dto), "engagement needs report or explicit self-defense evidence")
	dto["progress"]["officer_self_defense"] = true
	dto["progress"]["officer_self_defense_tick"] = 140
	var rebased := Life.rebase_response(life, {}, dto, Layout.life_geometry())
	assert_true(rebased.get("ok", false), String(rebased.get("diagnostic", "")))
	if not rebased.get("ok", false): return
	var job: Dictionary = rebased["response_jobs"].values()[0]
	assert_eq(job["report_tick"], -1)
	assert_eq(job["report_progress_ticks"], 0)
	assert_eq(job["report_delivery"], {"kind": "self_defense", "tick": 140})
	assert_eq(job["phase"], "approaching")
	dto["progress"]["officer_capture_tick"] = 180
	dto["disposition"] = "defeat"
	rebased = Life.rebase_response(life, {}, dto, Layout.life_geometry())
	assert_true(rebased.get("ok", false))
	assert_eq(rebased["response_jobs"], {}, "source-proved capture closes self-defense response")


func test_genuine_save17_pending_migrates_identically_and_rebuilds_old_source() -> void:
	assert_eq(FileAccess.get_sha256(OLD_PENDING), OLD_SHA)
	var envelope: Dictionary = SaveManager.read_envelope(OLD_PENDING)
	assert_eq(envelope["save_version"], 17)
	var original: Dictionary = envelope["state"]
	var before_hash := StateHash.of(original)
	var migrated: Variant = SaveManager.migrate(original, 17, 18, World.save_state_migrations())
	assert_eq(migrated, original)
	assert_eq(StateHash.of(migrated), before_hash)
	assert_eq(migrated[World.QINGHE_TOWN_KEY]["schema_version"], 3)
	assert_eq(migrated[World.ACTIVE_BATTLE_KEY]["schema_version"], 7)
	assert_true(OldTransaction.prepare(migrated, Layout.life_geometry()).get("ok", false))
	assert_false(World.plan_enable_civil_response(migrated, Layout.life_geometry(), _pose()).get("ok", false))
	assert_eq(FileAccess.get_sha256(OLD_PENDING), OLD_SHA)


func test_old_save17_cannot_claim_new_town4_and_core_identity_stays_detached() -> void:
	var fresh := World.new_hex_game(91)
	var plan := World.plan_enable_civil_response(fresh, Layout.life_geometry(), _pose())
	assert_true(plan.get("ok", false))
	var newer: Dictionary = plan["candidate_state"]
	assert_null(SaveManager.migrate(newer, 17, 18, World.save_state_migrations()))
	assert_push_error("迁移器返回非对象")
	var opaque := {"unknown_consumer": {"value": 7}}
	var moved: Dictionary = SaveManager.migrate(opaque, 17, 18, SaveManager._migrations())
	assert_eq(moved, opaque)
	moved["unknown_consumer"]["value"] = 8
	assert_eq(opaque["unknown_consumer"]["value"], 7)
	assert_eq(SaveManager.CURRENT_SAVE_VERSION, 23)
