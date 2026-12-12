extends GutTest
## Genuine immutable escaped Save18 drives compatibility and joint-clock cases.
## Terminal DTO tests below exercise pure domain rebase/grammar, not replay or
## authority to manufacture a receipt. Source/Tx tests own actual ACT settlement.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Jobs = preload("res://labs/skeleton_lab/life/qinghe_civil_response_jobs.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const CivilProjection = preload("res://labs/skeleton_lab/presentation/qinghe_life_projection.gd")
const FIXTURE := "res://data/saves/fixtures/save_v18_actual_response_escape.json"
const FIXTURE_SHA := "275a385e1b1514d40f20692f160d1538056f253310dd8460cdf85b836475eb1a"
const TEST_DIR := "user://test_civil_pursuit_world"
var _old: Dictionary = {}
var _geometry: Dictionary = {}


func before_all() -> void:
	_geometry = Layout.life_geometry()
	assert_eq(FileAccess.get_sha256(FIXTURE), FIXTURE_SHA)
	var envelope: Dictionary = SaveManager.read_envelope(FIXTURE)
	assert_eq(envelope.get("save_version"), 18)
	_old = envelope.get("state", {}).duplicate(true)
	assert_true(World.is_valid(_old))
	assert_true(World.validate_civil_response_town(_old, _geometry))
	assert_eq(_old.get("active_battle"), {})


func after_each() -> void:
	for name: String in ["save.json", "save.1.json", "save.2.json", "save.tmp.json"]:
		var path := TEST_DIR.path_join(name)
		if FileAccess.file_exists(path): DirAccess.remove_absolute(path)
	if DirAccess.dir_exists_absolute(TEST_DIR): DirAccess.remove_absolute(TEST_DIR)


func _rng(state: Dictionary) -> RngService:
	var rng := RngService.new(World.run_seed(state))
	rng.restore_cursors(World.decode_rng_cursors(state[World.RNG_CURSORS_KEY]))
	return rng


func _enabled() -> Dictionary:
	var plan := World.plan_enable_civil_pursuit(_old, _geometry)
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	return plan.get("candidate_state", {})


func _row(life: Dictionary, id: String = "npc.qinghe.lu_qing") -> Dictionary:
	for row: Dictionary in life["residents"]:
		if row["id"] == id: return row
	return {}


func _job(state: Dictionary) -> Dictionary:
	return state["qinghe_town"]["response_jobs"].values()[0]


func _ready_state() -> Dictionary:
	var state := _enabled()
	if state.is_empty(): return {}
	var pose: Dictionary = state["qinghe_town"]["player_local_pose"]
	assert_eq(Jobs.pose_address(pose)["cell"], [31, 84], "genuine return position, no fixture relocation")
	assert_eq(_row(state["qinghe_town"]["life"])["cell"], [31, 81])
	var plan := World.plan_advance_civil_time(state, 1, _geometry, _rng(state), pose)
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	if not plan.get("ok", false): return {}
	var next: Dictionary = plan["candidate_state"]
	assert_eq(_job(next)["phase"], "contact_ready")
	return next


func _terminal(ready: Dictionary, disposition: String = "escaped") -> Dictionary:
	var town: Dictionary = ready["qinghe_town"]
	var officer := _row(town["life"])
	return {"schema_version": 1, "battle_id": "rt.battle.local_civilian_v4_000002",
		"setup_hash": "a".repeat(64), "origin_job_id": _job(ready)["job_id"],
		"origin_job_hash": StateHash.of(_job(ready)), "actor_map": {"player": "player", "officer": officer["id"]},
		"actor_poses": {"officer": {"site_id": officer["site_id"], "floor_id": officer["floor_id"], "cell": officer["cell"].duplicate()}},
		"player_pose": town["player_local_pose"].duplicate(true), "disposition": disposition,
		"last_known_player": {}, "last_sighting_tick": -1}


func test_save18_identity_preserves_real_receipt_job_life_and_rng() -> void:
	var before := _old.duplicate(true)
	var migrated: Variant = SaveManager.migrate(_old, 18, 19, World.save_state_migrations())
	assert_eq(migrated, before)
	assert_eq(StateHash.of(migrated), StateHash.of(before))
	assert_eq(migrated["qinghe_town"]["schema_version"], 4)
	assert_eq(_job(migrated)["schema_version"], 1)
	migrated["qinghe_town"]["life"]["residents"][0]["hunger"] += 1
	assert_eq(_old, before, "identity result cannot alias immutable old facts")
	assert_eq(FileAccess.get_sha256(FIXTURE), FIXTURE_SHA)


func test_explicit_adoption_changes_only_version_and_eligible_job_policy() -> void:
	var before := _old.duplicate(true)
	var next := _enabled()
	if next.is_empty(): return
	assert_true(World.is_valid(next))
	assert_true(CivilProjection.source_valid(next))
	assert_eq(CivilProjection.roster(next).size(), 8)
	assert_eq(next["qinghe_town"]["schema_version"], 5)
	var restored := next.duplicate(true)
	restored["qinghe_town"]["schema_version"] = 4
	for job: Dictionary in restored["qinghe_town"]["response_jobs"].values():
		for key: String in Jobs.PURSUIT_EXTRA_KEYS: job.erase(key)
		job["schema_version"] = 1
		job["policy_id"] = Jobs.POLICY_ID
	assert_eq(restored, before)
	assert_eq(_old, before)
	assert_eq(World.plan_enable_civil_pursuit(next, _geometry)["candidate_state"], next)
	assert_eq(World.plan_enable_civil_response(next, _geometry, {})["candidate_state"], next)
	assert_eq(World.plan_expand_civil_roster(next, _geometry)["candidate_state"], next)


func test_save18_cannot_claim_town5_and_core19_step_remains_opaque_identity() -> void:
	var next := _enabled()
	if next.is_empty(): return
	assert_null(SaveManager.migrate(next, 18, 19, World.save_state_migrations()))
	assert_push_error("迁移器返回非对象")
	var bad := _old.duplicate(true)
	bad["qinghe_town"]["response_jobs"] = next["qinghe_town"]["response_jobs"].duplicate(true)
	assert_false(World.is_valid(bad), "Town4 cannot silently host Job2")
	var opaque := {"another_consumer": {"value": 8}}
	var migrated: Dictionary = SaveManager.migrate(opaque, 18, 19, SaveManager._migrations())
	assert_eq(migrated, opaque)
	migrated["another_consumer"]["value"] += 1
	assert_eq(opaque["another_consumer"]["value"], 8)


func test_old_job1_clock_matches_existing_owner_with_no_live_observation() -> void:
	var town: Dictionary = _old["qinghe_town"]
	var expected := Life.advance_response_minute_compiled(town["life"], town["response_jobs"],
		_old["current_day"], (town["life"]["minute_of_day"] + 1) % 1440,
		Life.compile_source(_geometry), _old["world"]["tiles"]["tile.qinghe.town"]["resource_pools"]["grain"], town["player_local_pose"])
	var plan := World.plan_advance_civil_time(_old, 1, _geometry, _rng(_old))
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	if not plan.get("ok", false): return
	assert_eq(plan["candidate_state"]["qinghe_town"]["life"], expected["life"])
	assert_eq(plan["candidate_state"]["qinghe_town"]["response_jobs"], expected["response_jobs"])
	assert_eq(_job(plan["candidate_state"])["schema_version"], 1)


func test_no_explicit_pose_uses_only_memory_and_does_not_intercept_stale_bookmark() -> void:
	var state := _enabled()
	if state.is_empty(): return
	var image := state.duplicate(true)
	var rng := _rng(state)
	var cursors := rng.snapshot_cursors()
	var plan := World.plan_advance_civil_time(state, 1, _geometry, rng)
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	if not plan.get("ok", false): return
	var next: Dictionary = plan["candidate_state"]
	assert_eq(_job(next)["last_sighting"], {})
	assert_eq(_job(next)["last_known_player"], _job(state)["last_known_player"])
	assert_ne(_job(next)["phase"], "contact_ready")
	assert_false(World.civil_pursuit_contact(next, _geometry).get("eligible", true))
	assert_lte(_row(next["qinghe_town"]["life"])["movement_edges"].size(), 2)
	assert_eq(state, image)
	assert_eq(rng.snapshot_cursors(), cursors)


func test_current_pose_advances_real_edges_normal_life_and_durable_contact_without_crime() -> void:
	var next := _ready_state()
	if next.is_empty(): return
	var prior := _enabled()
	var town: Dictionary = next["qinghe_town"]
	var officer := _row(town["life"])
	assert_eq(officer["cell"], [31, 83])
	assert_eq(officer["movement_edges"].size(), 2)
	var source := Life.compile_source(_geometry)
	for edge: Dictionary in officer["movement_edges"]: assert_true(source.edge_valid(edge["from"], edge["to"]))
	assert_eq(town["life"]["minute_of_day"], prior["qinghe_town"]["life"]["minute_of_day"] + 1)
	assert_eq(next["wanted"], prior["wanted"])
	assert_eq(next["settlement_receipts"], prior["settlement_receipts"])
	assert_eq(next["world_rng_cursors"], prior["world_rng_cursors"])
	var ordinary := World.plan_advance_civil_time(_old, 1, _geometry, _rng(_old))
	assert_true(ordinary.get("ok", false))
	if ordinary.get("ok", false):
		for row: Dictionary in town["life"]["residents"]:
			if row["id"] != officer["id"]:
				assert_eq(row, _row(ordinary["candidate_state"]["qinghe_town"]["life"], row["id"]), "other seven routines and needs still run normally")
	var contact := World.civil_pursuit_contact(next, _geometry)
	assert_true(contact.get("eligible", false), str(contact.get("diagnostic")))
	assert_eq(contact["job_hash"], StateHash.of(_job(next)))
	assert_eq(contact["player_pose"], town["player_local_pose"])
	contact["player_pose"]["facing_row"] = 3
	assert_eq(next["qinghe_town"]["player_local_pose"], prior["qinghe_town"]["player_local_pose"])
	assert_true(Life.validate_response_source(town["life"], town["response_jobs"], _geometry))


func test_ready_blocks_jump_and_pose_replacement_but_zero_minute_and_save19_resume_are_exact() -> void:
	var next := _ready_state()
	if next.is_empty(): return
	var image := next.duplicate(true)
	assert_false(World.plan_advance_civil_time(next, 1, _geometry, _rng(next)).get("ok", true))
	assert_eq(World.plan_advance_civil_time(next, 0, _geometry, _rng(next))["candidate_state"], next)
	var pose: Dictionary = next["qinghe_town"]["player_local_pose"].duplicate(true)
	pose["facing_row"] = (int(pose["facing_row"]) + 1) % 4
	assert_false(World.plan_set_player_local_pose(next, _geometry, pose).get("ok", true))
	assert_true(SaveManager.save(TEST_DIR, next, 19))
	var loaded: Variant = SaveManager.load_latest(TEST_DIR, World.save_state_migrations())
	assert_eq(loaded, next)
	assert_eq(SaveManager.read_envelope(TEST_DIR.path_join("save.json"))["save_version"], 19)
	assert_eq(World.civil_pursuit_contact(loaded, _geometry), World.civil_pursuit_contact(next, _geometry))
	assert_eq(next, image)


func test_multi_minute_jump_discards_whole_candidate_before_ready_is_skipped() -> void:
	var state := _enabled()
	if state.is_empty(): return
	var image := state.duplicate(true)
	var rng := _rng(state)
	var before := rng.snapshot_cursors()
	var plan := World.plan_advance_civil_time(state, 2, _geometry, rng, state["qinghe_town"]["player_local_pose"])
	assert_false(plan.get("ok", true))
	assert_true(String(plan.get("diagnostic")).contains("skip"))
	assert_eq(state, image)
	assert_eq(rng.snapshot_cursors(), before)


func test_ready_contact_rejects_stale_clock_pose_and_missing_causal_receipt() -> void:
	var next := _ready_state()
	if next.is_empty(): return
	for field: String in ["minute", "pose", "receipt"]:
		var bad := next.duplicate(true)
		if field == "minute": bad["qinghe_town"]["life"]["minute_of_day"] += 1
		elif field == "pose": bad["qinghe_town"]["player_local_pose"]["facing_row"] = 3
		else: bad["settlement_receipts"].erase(_job(bad)["battle_id"])
		assert_false(World.is_valid(bad), field)
		assert_false(World.civil_pursuit_contact(bad, _geometry).get("ok", true), field)


func test_pure_terminal_rebase_preserves_unseen_memory_and_closes_only_authorized_disposition() -> void:
	var ready := _ready_state()
	if ready.is_empty(): return
	var town: Dictionary = ready["qinghe_town"]
	var image := town.duplicate(true)
	for disposition: String in ["escaped", "captured", "officer_incapacitated"]:
		var dto := _terminal(ready, disposition)
		var rebased := Jobs.rebase_pursuit(town["life"], town["response_jobs"], dto, Life.compile_source(_geometry))
		assert_true(rebased.get("ok", false), str(rebased.get("diagnostic")))
		if not rebased.get("ok", false): continue
		var job: Dictionary = rebased["response_jobs"][dto["origin_job_id"]]
		assert_eq(job["phase"], "approaching" if disposition == "escaped" else "completed")
		assert_eq(job["resolution"], "" if disposition == "escaped" else disposition)
		assert_eq(job["last_known_player"], _job(ready)["last_known_player"])
		assert_eq(job["last_sighting"], _job(ready)["last_sighting"])
		assert_eq(job["battle_id"], _job(ready)["battle_id"], "original report/crime lineage remains immutable")
		assert_eq(job["contact"], {})
	assert_eq(town, image)


func test_pure_terminal_grammar_rejects_forged_actor_and_stale_job_and_records_only_observed_memory() -> void:
	var ready := _ready_state()
	if ready.is_empty(): return
	var town: Dictionary = ready["qinghe_town"]
	var dto := _terminal(ready)
	dto["last_known_player"] = Jobs.pose_address(town["player_local_pose"])
	dto["last_sighting_tick"] = 42
	var rebased := Jobs.rebase_pursuit(town["life"], town["response_jobs"], dto, Life.compile_source(_geometry))
	assert_true(rebased.get("ok", false))
	if not rebased.get("ok", false): return
	var sight: Dictionary = rebased["response_jobs"][dto["origin_job_id"]]["last_sighting"]
	assert_eq(sight, {"kind": "battle_tick", "battle_id": dto["battle_id"], "tick": 42, "player_address": dto["last_known_player"]})
	var bad := dto.duplicate(true)
	bad["origin_job_hash"] = "f".repeat(64)
	assert_false(Jobs.rebase_pursuit(town["life"], town["response_jobs"], bad, Life.compile_source(_geometry)).get("ok", true))
	bad = dto.duplicate(true)
	bad["actor_map"]["resident_+1"] = "npc.qinghe.a_he"
	bad["actor_poses"]["resident_+1"] = {"site_id": "street", "floor_id": "exterior", "cell": [30, 79]}
	assert_false(Jobs.pursuit_terminal_export_valid(bad))
	bad = dto.duplicate(true)
	bad["last_known_player"] = {}
	assert_false(Jobs.pursuit_terminal_export_valid(bad))


func test_nonlocal_presence_cannot_turn_a_stored_town_pose_into_live_sight() -> void:
	var state := _enabled()
	if state.is_empty(): return
	# Structural nonlocal consumer image, not a native travel fixture. The public
	# clock must not treat its retained Town bookmark as the present player.
	var away := state.duplicate(true)
	for id: String in away["world"]["tiles"]:
		if id != "tile.qinghe.town":
			away["player_tile"] = id
			break
	assert_true(World.is_valid(away))
	var plan := World.plan_advance_civil_time(away, 1, _geometry, _rng(away))
	assert_true(plan.get("ok", false), str(plan.get("diagnostic")))
	if plan.get("ok", false):
		assert_eq(_job(plan["candidate_state"])["last_sighting"], {})
		assert_ne(_job(plan["candidate_state"])["phase"], "contact_ready")
	assert_false(World.plan_advance_civil_time(away, 1, _geometry, _rng(away), state["qinghe_town"]["player_local_pose"]).get("ok", true))


func test_explicit_adoption_retains_legal_historical_cross_plane_job1() -> void:
	var historical := _old.duplicate(true)
	# Domain compatibility arrangement only: old Job1 allowed source portal
	# routes. Its delivered memory need not share Lu's current plane.
	var other := _row(historical["qinghe_town"]["life"], "npc.qinghe.shen_shuoshu")
	var historical_job := _job(historical)
	historical_job["last_known_player"] = {"site_id": other["site_id"], "floor_id": other["floor_id"], "cell": other["cell"].duplicate()}
	assert_true(World.is_valid(historical))
	assert_true(World.validate_civil_response_town(historical, _geometry))
	var plan := World.plan_enable_civil_pursuit(historical, _geometry)
	assert_true(plan.get("ok", false))
	if plan.get("ok", false):
		assert_eq(plan["candidate_state"]["qinghe_town"]["response_jobs"], historical["qinghe_town"]["response_jobs"])
		assert_eq(_job(plan["candidate_state"])["schema_version"], 1)


func test_terminal_moved_progressed_resident_restarts_its_real_routine_without_invalid_travel_progress() -> void:
	var ready := _ready_state()
	if ready.is_empty(): return
	var town: Dictionary = ready["qinghe_town"]
	var resident := _row(town["life"], "npc.qinghe.liu_yunniang")
	assert_gt(resident["activity_progress"], 0, "genuine work progress supplies the regression preimage")
	var source := Life.compile_source(_geometry)
	var start := {"site_id": resident["site_id"], "floor_id": resident["floor_id"], "cell": resident["cell"].duplicate()}
	var endpoint := {}
	for offset: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]:
		var next := start.duplicate(true)
		next["cell"] = [int(start["cell"][0]) + offset[0], int(start["cell"][1]) + offset[1]]
		if source.edge_valid(start, next):
			endpoint = next
			break
	assert_false(endpoint.is_empty())
	if endpoint.is_empty(): return
	var dto := _terminal(ready)
	dto["actor_map"]["resident_00"] = resident["id"]
	dto["actor_poses"]["resident_00"] = endpoint
	var rebased := Jobs.rebase_pursuit(town["life"], town["response_jobs"], dto, source)
	assert_true(rebased.get("ok", false), str(rebased.get("diagnostic")))
	if not rebased.get("ok", false): return
	assert_eq(_row(rebased["life"], resident["id"])["activity_progress"], 0)
	assert_true(Life.validate_response_compiled(rebased["life"], rebased["response_jobs"], source))
	assert_eq(_row(town["life"], resident["id"])["activity_progress"], resident["activity_progress"])
