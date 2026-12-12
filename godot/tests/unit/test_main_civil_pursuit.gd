extends GutTest
## Real Main and disk/CAS integration via public case planners and UI callbacks.
## These calls are synthetic integration input, not a human controller test.
const MAIN = preload("res://labs/skeleton_lab/main.tscn")
const Case = preload("res://tests/unit/support/civil_pursuit_test_world.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const DIR := "user://test_main_civil_pursuit"


func before_each() -> void:
	_clean()


func after_each() -> void:
	await get_tree().process_frame
	_clean()


func _clean() -> void:
	var directory := DirAccess.open(DIR)
	if directory == null: return
	for name: String in directory.get_files(): directory.remove(name)
	DirAccess.remove_absolute(DIR)


func _boot() -> SkeletonMain:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var main := MAIN.instantiate() as SkeletonMain
	main.set_save_dir(DIR)
	main.set_physics_process(false)
	viewport.add_child(main)
	return main


func _ready_world() -> Dictionary:
	var ready := Case.ready()
	assert_true(ready.get("ok", false), String(ready.get("diagnostic", "")))
	var world: Dictionary = ready.get("world", {})
	return _expected_current_rich_town(world) if not world.is_empty() else {}


func test_durable_ready_continue_mounts_actual_pursuit_and_pending_menu_cold_resume_keeps_identity() -> void:
	var ready := _ready_world()
	if ready.is_empty(): return
	assert_true(SaveManager.save(DIR, ready))
	var main := _boot()
	main.call("_on_continue_requested")
	var session := main.mounted_rt_session()
	assert_not_null(session, String(main.get("_rt_mounted_diagnostic")))
	if session == null: return
	session.set_physics_process(false)
	var pending := main.game_state().duplicate(true)
	assert_eq(pending[World.ACTIVE_BATTLE_KEY]["schema_version"], 13)
	assert_eq(pending[World.ACTIVE_BATTLE_KEY]["source_admission_id"], "local_civilian_source_v6")
	assert_eq(pending["wanted"], ready["wanted"])
	assert_eq(pending["qinghe_town"], ready["qinghe_town"])
	assert_true(main.civil_clock_snapshot()["paused"])
	# No player offense exists. Exit must save pending, never grant a withdrawal.
	session.call("_request_exit")
	assert_null(main.mounted_rt_session())
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	var saved: Dictionary = SaveManager.load_latest(DIR, World.save_state_migrations())
	assert_eq(saved[World.ACTIVE_BATTLE_KEY]["battle_id"], pending[World.ACTIVE_BATTLE_KEY]["battle_id"])
	assert_eq(saved[World.ACTIVE_BATTLE_KEY]["first_assault_commit"], {})
	assert_eq(saved["battles_fought"], ready["battles_fought"])
	assert_eq(saved["settlement_receipts"], ready["settlement_receipts"])
	main.queue_free()
	await get_tree().process_frame
	var cold := _boot()
	cold.call("_on_resume_rt_requested")
	var resumed := cold.mounted_rt_session()
	assert_not_null(resumed, String(cold.get("_rt_mounted_diagnostic")))
	if resumed == null: return
	resumed.set_physics_process(false)
	assert_eq(cold.game_state(), saved)
	assert_eq(resumed.state["battle_id"], pending[World.ACTIVE_BATTLE_KEY]["battle_id"])
	assert_eq(cold.game_state()[World.RNG_CURSORS_KEY], saved[World.RNG_CURSORS_KEY])
	assert_eq(resumed.state["civil_participation"]["offense_records"], [])


func test_actual_clock_commits_ready_before_mount_and_keeps_original_crime() -> void:
	var envelope: Dictionary = SaveManager.read_envelope(Case.FIXTURE)
	var source: Dictionary = envelope["state"]
	assert_true(SaveManager.save(DIR, source))
	var main := _boot()
	main.call("_on_continue_requested")
	assert_null(main.mounted_rt_session())
	assert_eq(main.game_state()["qinghe_town"]["schema_version"], 7)
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_not_null(town)
	if town == null: return
	town.set_process(false)
	assert_true(main.call("_commit_civil_minute"))
	var session := main.mounted_rt_session()
	assert_not_null(session, String(main.get("_rt_mounted_diagnostic")))
	if session == null: return
	session.set_physics_process(false)
	var pending := main.game_state()
	assert_eq(pending["wanted"], source["wanted"])
	assert_eq(pending["battles_fought"], source["battles_fought"])
	assert_eq(pending["qinghe_town"]["life"]["minute_of_day"], source["qinghe_town"]["life"]["minute_of_day"] + 1)
	assert_eq(pending["qinghe_town"]["response_jobs"].values()[0]["phase"], "contact_ready")
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), pending)


func test_stale_minute_save_holds_exploration_and_does_not_consume_attempt_seed_or_contact() -> void:
	var envelope: Dictionary = SaveManager.read_envelope(Case.FIXTURE)
	assert_true(SaveManager.save(DIR, envelope["state"]))
	var main := _boot()
	main.call("_on_continue_requested")
	var before := main.game_state().duplicate(true)
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_not_null(town)
	if town == null: return
	town.set_process(false)
	# Simulate another host's valid, different committed image. This is a stale
	# disk fixture, not a claim that gameplay may directly mutate this counter.
	var winner := before.duplicate(true)
	winner["battles_fought"] += 1
	assert_true(World.is_valid(winner))
	assert_true(SaveManager.save(DIR, winner))
	assert_false(main.call("_commit_civil_minute"))
	assert_push_error("latest committed state changed")
	assert_true(main.civil_clock_snapshot()["save_held"])
	assert_eq(main.game_state(), before)
	assert_null(main.mounted_rt_session())
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), winner)
	assert_eq(main.game_state()[World.RNG_CURSORS_KEY], before[World.RNG_CURSORS_KEY])
	assert_eq(main.game_state()[World.NEXT_ATTEMPT_SEQ_KEY], before[World.NEXT_ATTEMPT_SEQ_KEY])


func test_failed_ready_admission_retries_same_seed_without_using_an_unrelated_empty_clock_plan() -> void:
	var envelope: Dictionary = SaveManager.read_envelope(Case.FIXTURE)
	assert_true(SaveManager.save(DIR, envelope["state"]))
	var main := _boot()
	main.call("_on_continue_requested")
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_not_null(town)
	if town == null: return
	town.set_process(false)
	var ready := _ready_world()
	if ready.is_empty(): return
	# Commit an actual public minute plan through Main, then inject only an
	# out-of-band valid competing disk image to exercise admission CAS failure.
	var before := main.game_state().duplicate(true)
	var rng := RngService.new(World.run_seed(before))
	rng.restore_cursors(World.decode_rng_cursors(before[World.RNG_CURSORS_KEY]))
	var plan := World.plan_advance_civil_time(before, 1, Layout.life_geometry(), rng, before["qinghe_town"]["player_local_pose"])
	assert_true(main.call("_commit_civil_plan", plan))
	assert_eq(main.game_state(), ready)
	var winner := ready.duplicate(true)
	winner["battles_fought"] += 1
	assert_true(SaveManager.save(DIR, winner))
	assert_false(main.call("_begin_civil_pursuit_if_ready"))
	assert_push_error("latest committed state changed")
	assert_true(main.civil_clock_snapshot()["save_held"])
	assert_eq(main.game_state(), ready)
	assert_null(main.mounted_rt_session())
	main.call("_retry_civil_save")
	assert_push_error("latest committed state changed")
	assert_true(main.civil_clock_snapshot()["save_held"])
	assert_eq(main.game_state(), ready)
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), winner)
	# Restore this isolated test's expected preimage and use the same Retry path.
	assert_true(SaveManager.save(DIR, ready))
	main.call("_retry_civil_save")
	var session := main.mounted_rt_session()
	assert_not_null(session, String(main.get("_rt_mounted_diagnostic")))
	if session == null: return
	session.set_physics_process(false)
	assert_false(main.civil_clock_snapshot()["save_held"])
	assert_eq(main.game_state()[World.NEXT_ATTEMPT_SEQ_KEY], ready[World.NEXT_ATTEMPT_SEQ_KEY] + 1)
	assert_eq(main.game_state()["wanted"], ready["wanted"])
	assert_eq(main.game_state()["qinghe_town"], ready["qinghe_town"])


func _expected_current_rich_town(world: Dictionary) -> Dictionary:
	# Derive the ordinary supported-rich Town entry through public owner plans.
	# This is detached setup; it does not alter old pending/source fixtures.
	var cell := QingheTownLayout.EXTERIOR_SPAWN_CELL
	var pose: Dictionary = world.get("qinghe_town", {}).get("player_local_pose", {
		"schema_version": 1, "screen": "town", "tile_id": QingheTownLayout.TILE_ID,
		"site_id": QingheTownLayout.SITE_STREET, "floor_id": QingheTownLayout.FLOOR_EXTERIOR,
		"player_position_milli": [(cell.x * 16 + 8) * 1000, (cell.y * 16 + 8) * 1000],
		"transition": "none", "facing_row": 3}).duplicate(true)
	var response: Dictionary = World.plan_enable_civil_response(world, QingheTownLayout.life_geometry(), pose)
	assert_true(response.get("ok", false), str(response.get("diagnostic", "")))
	if not response.get("ok", false): return {}
	var located: Dictionary = World.plan_set_player_local_pose(response["candidate_state"], QingheTownLayout.life_geometry(), pose)
	assert_true(located.get("ok", false), str(located.get("diagnostic", "")))
	if not located.get("ok", false): return {}
	var pursuit: Dictionary = World.plan_enable_civil_pursuit(located["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(pursuit.get("ok", false), str(pursuit.get("diagnostic", "")))
	if not pursuit.get("ok", false): return {}
	var lu: Dictionary = World.plan_enable_lu_qing_companion(pursuit["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(lu.get("ok", false), str(lu.get("diagnostic", "")))
	if not lu.get("ok", false): return {}
	var injury: Dictionary = World.plan_enable_resident_injury(lu["candidate_state"], QingheTownLayout.life_geometry())
	assert_true(injury.get("ok", false), str(injury.get("diagnostic", "")))
	return injury.get("candidate_state", {})
