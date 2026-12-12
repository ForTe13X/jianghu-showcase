extends GutTest
## Host/CAS and public pause integration. Positions used to arrange locality
## are synthetic test inputs, not claimed player walkthrough evidence.

const MAIN := preload("res://labs/skeleton_lab/main.tscn")
const CivilProjection := preload("res://labs/skeleton_lab/presentation/qinghe_life_projection.gd")
const InjurySource := preload("res://game/battle/local_civilian_source_v6.gd")
const DIR := "user://test_civil_clock_host"
var _mouse_runner_gui: CanvasItem
var _mouse_runner_gui_was_visible := false


func before_each() -> void:
	_clean()


func after_each() -> void:
	_restore_mouse_runner_gui()
	await get_tree().process_frame
	_clean()


func _clean() -> void:
	var directory := DirAccess.open(DIR)
	if directory != null:
		for filename in directory.get_files():
			directory.remove(filename)
		DirAccess.remove_absolute(DIR)


func _boot(fresh := true) -> SkeletonMain:
	var main := MAIN.instantiate() as SkeletonMain
	main.set_save_dir(DIR)
	main.set_run_seed(43)
	main.set_physics_process(false)
	add_child_autofree(main)
	if fresh:
		main.call("_on_new_game_requested")
	return main


func _ticks(main: SkeletonMain, count: int) -> void:
	for ignored in count:
		main.call("_physics_process", 1.0 / 60.0)


func _minute(main: SkeletonMain) -> int:
	return int(main.game_state()["qinghe_town"]["life"]["minute_of_day"])


func _saved() -> Dictionary:
	return SaveManager.load_latest(DIR, SkeletonGameState.save_state_migrations())


func test_fixed_ticks_commit_one_minute_without_remounting_or_moving_player() -> void:
	var main := _boot()
	var town := main.current_screen() as SkeletonQingheTownScreen
	var navigation := town.navigation_snapshot()
	var rng := main.call("_working_world_rng") as RngService
	var cursors := rng.snapshot_cursors()
	_ticks(main, 59)
	assert_eq(_minute(main), 480)
	_ticks(main, 1)
	assert_eq(_minute(main), 481)
	assert_same(main.current_screen(), town)
	assert_eq(town.navigation_snapshot(), navigation)
	assert_eq(StateHash.of(_saved()), StateHash.of(main.game_state()))
	assert_eq((main.call("_working_world_rng") as RngService).snapshot_cursors(), cursors)
	assert_true(CivilProjection.source_valid(main.game_state()))
	assert_false((main.game_state()["qinghe_town"]["life"]["residents"][0]["route"] as Array).is_empty())


func test_journal_and_focus_pause_discard_partial_debt_without_catchup() -> void:
	var main := _boot()
	var town := main.current_screen() as SkeletonQingheTownScreen
	_ticks(main, 45)
	town.call("_open_journal")
	assert_true(town.civil_time_paused())
	_ticks(main, 180)
	assert_eq(_minute(main), 480)
	town.call("_close_journal")
	_ticks(main, 59)
	assert_eq(_minute(main), 480)
	_ticks(main, 1)
	assert_eq(_minute(main), 481)
	town.notification(Node.NOTIFICATION_APPLICATION_FOCUS_OUT)
	_ticks(main, 180)
	assert_eq(_minute(main), 481)
	town.notification(Node.NOTIFICATION_APPLICATION_FOCUS_IN)
	_ticks(main, 60)
	assert_eq(_minute(main), 482)


func test_queued_and_freed_local_screen_pause_without_committing_or_retaining_tick_debt() -> void:
	var main := _boot()
	var town := main.current_screen() as SkeletonQingheTownScreen
	var before := main.game_state().duplicate(true)
	var saved_before := _mouse_save_slots()
	var rng := main.call("_get_world_rng") as RngService
	var cursors_before := rng.snapshot_cursors()
	_ticks(main, 59)
	assert_eq(main.civil_clock_snapshot()["phase"], 59)
	town.queue_free()
	_ticks(main, 120)
	assert_true(main.civil_clock_snapshot()["paused"], "a queued local screen cannot advance time")
	assert_eq(main.civil_clock_snapshot()["phase"], 0)
	await get_tree().process_frame
	assert_false(is_instance_valid(town), "exercise the actual freed reference, not just hidden UI")
	_ticks(main, 180)
	assert_true(main.civil_clock_snapshot()["paused"])
	assert_eq(main.civil_clock_snapshot()["phase"], 0)
	assert_eq(main.game_state(), before)
	assert_eq(_mouse_save_slots(), saved_before, "all three durable slots stay exact across teardown")
	assert_eq(rng.snapshot_cursors(), cursors_before)
	assert_true(CivilProjection.source_valid(main.game_state()))


func test_detail_and_atlas_pause_keep_saved_world_exact() -> void:
	var main := _boot()
	var town := main.current_screen() as SkeletonQingheTownScreen
	var state_before: Dictionary = main.game_state().duplicate(true)
	var slots_before: Dictionary = _mouse_save_slots()
	var pose_before: Dictionary = state_before["qinghe_town"]["player_local_pose"].duplicate(true)
	assert_eq(town.current_civilian_act_bookmark(), pose_before,
		"the mounted view must first match the actual adopted pose, including facing")
	var rng := main.call("_get_world_rng") as RngService
	var cursors_before: Dictionary = rng.snapshot_cursors()
	town.call("_open_detail", null, "菜单暂停测试")
	assert_true(town.civil_time_paused())
	var fingerprint := StateHash.of(_saved())
	_ticks(main, 180)
	assert_eq(StateHash.of(_saved()), fingerprint)
	town.call("_close_detail")
	main.call("_on_world_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	_ticks(main, 180)
	assert_eq(StateHash.of(_saved()), fingerprint)

	assert_eq(main.game_state(), state_before, "opening Atlas after a modal cannot publish view-only initialization")
	assert_eq(_mouse_save_slots(), slots_before, "all durable slots remain exact without actual movement or time")
	assert_eq(rng.snapshot_cursors(), cursors_before)
	# Existing host navigation intent, not a native pointer/input claim.
	main.call("_on_navigate_requested", SkeletonScreen.TOWN)
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	var returned := main.current_screen() as SkeletonQingheTownScreen
	assert_eq(returned.current_civilian_act_bookmark(), pose_before)
	assert_eq(main.game_state(), state_before)
	assert_eq(_mouse_save_slots(), slots_before)
	assert_eq(rng.snapshot_cursors(), cursors_before)


func test_write_failure_holds_state_rng_motion_and_retries_exact_minute() -> void:
	var main := _boot()
	var town := main.current_screen() as SkeletonQingheTownScreen
	var before := StateHash.of(main.game_state())
	var bytes := FileAccess.get_file_as_bytes(DIR.path_join("save.json"))
	var blocker := DIR.path_join("blocked")
	var file := FileAccess.open(blocker, FileAccess.WRITE)
	file.store_string("not a directory")
	file.close()
	main.set_save_dir(blocker)
	_ticks(main, 60)
	assert_push_error("存档路径已是文件")
	assert_true(main.civil_clock_snapshot()["save_held"])
	assert_true(town.civil_time_paused())
	_ticks(main, 180)
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq(FileAccess.get_file_as_bytes(DIR.path_join("save.json")), bytes)
	main.set_save_dir(DIR)
	var retry := InputEventJoypadButton.new()
	retry.device = 0
	retry.button_index = JOY_BUTTON_A
	retry.pressed = true
	main.call("_input", retry)
	assert_false(main.civil_clock_snapshot()["save_held"])
	assert_eq(_minute(main), 481)
	assert_eq(StateHash.of(_saved()), StateHash.of(main.game_state()))
	assert_same(main.current_screen(), town)


func test_civil_projection_and_interaction_share_committed_pose() -> void:
	var main := _boot()
	var town := main.current_screen() as SkeletonQingheTownScreen
	var original := QingheTownLayout.npc("npc.qinghe.a_he")
	var current := CivilProjection.npc(main.game_state(), "npc.qinghe.a_he")
	var state_before := main.game_state().duplicate(true)
	var save_before := _mouse_save_slots()
	var rng := main.call("_get_world_rng") as RngService
	var cursors_before := rng.snapshot_cursors()
	assert_ne(current["site_id"], original["site_id"])
	assert_eq(current["site_id"], QingheTownLayout.SOUTH_RESIDENCE_ID)
	town.call("_enter_building", QingheTownLayout.building(String(current["site_id"])))
	town.set("_player", QingheTownLayout.npc_position(current))
	town.call("_update_actions")
	var locality := town.violent_locality("npc.qinghe.a_he")
	assert_eq(locality["target_position"], QingheTownLayout.npc_position(current))
	assert_true(locality["visible"])
	assert_true(locality["in_range"])
	var occupied := town.violent_target_dto("npc.qinghe.a_he")
	assert_eq(occupied.get("encounter_id"), JianghuLocalCivilianSourceV2.ENCOUNTER_ID)
	assert_false(occupied.get("allowed", true))
	assert_eq(occupied.get("reason"), "occupied_start")
	assert_false(CivilProjection.at_legacy_anchor(main.game_state(), "npc.qinghe.a_he"))
	# Only the player presentation moves. Select an actual walkable cardinal
	# neighbor on the resident's current plane; never relocate the resident.
	var resident_cell: Vector2i = current["cell"]
	var neighbor := Vector2i(-1, -1)
	for offset: Vector2i in [Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT]:
		var candidate := resident_cell + offset
		if not QingheTownLayout.is_solid(candidate, current["site_id"], current["floor_id"]) \
				and QingheTownLayout.is_reachable(candidate, resident_cell, current["site_id"], current["floor_id"]):
			neighbor = candidate
			break
	assert_ne(neighbor, Vector2i(-1, -1), "the actual residence must provide a legal adjacent start")
	if neighbor == Vector2i(-1, -1): return
	town.set("_player", QingheTownLayout.cell_center(neighbor))
	town.call("_update_actions")
	var available := town.violent_target_dto("npc.qinghe.a_he")
	assert_true(available.get("allowed", false), str(available.get("reason", "")))
	assert_eq(available.get("reason"), "available")
	assert_eq(available.get("encounter_id"), JianghuLocalCivilianSourceV2.ENCOUNTER_ID)
	var binding := {"schema_version": 2, "target_id": "npc.qinghe.a_he",
		"site_id": current["site_id"], "floor_id": current["floor_id"],
		"player_source_cell": [neighbor.x, neighbor.y]}
	assert_false(JianghuLocalCivilianSourceV1.project_source(
		main.game_state(), QingheTownLayout.life_geometry(), binding).get("ok", false),
		"owned Town7 resources cannot fall back to the old resettable resident tuple")
	assert_false(InjurySource.project_source(main.game_state(), QingheTownLayout.life_geometry(), binding).get("ok", false),
		"a moved local view cannot impersonate the saved actual player pose")
	# Validate a detached public locality candidate, without publishing it to
	# Main or disk. New SourceV6 requires this actual-player-pose binding.
	var located: Dictionary = SkeletonGameState.plan_set_player_local_pose(main.game_state(),
		QingheTownLayout.life_geometry(), town.current_civilian_act_bookmark())
	assert_true(located.get("ok", false), str(located.get("diagnostic", "")))
	if not located.get("ok", false): return
	assert_eq(located["pre_state_hash"], StateHash.of(state_before))
	var materialized: Dictionary = InjurySource.project_source(
		located["candidate_state"], QingheTownLayout.life_geometry(), binding)
	assert_true(materialized.get("ok", false), str(materialized.get("diagnostic", "")))
	if materialized.get("ok", false):
		var setup: Dictionary = materialized["setup_snapshot"]
		assert_eq(setup["source_admission_id"], InjurySource.SOURCE_ADMISSION_ID)
		assert_eq(setup["scene_binding"], binding)
		assert_eq(setup["participant_map"].get("player"), "player")
		assert_eq(setup["participant_map"].get("resident"), "npc.qinghe.a_he")
		assert_eq(setup["resident_resources_before"], state_before["resident_resources"],
			"the current source pins the complete actual owned resource child")
		assert_eq(setup["resident_pose_authority"], "canonical_life_projection_v1")
		assert_eq(setup["geometry_projection"]["starts"]["player"]["source_cell"], [neighbor.x, neighbor.y])
		assert_eq(setup["geometry_projection"]["starts"]["resident"]["source_cell"], [resident_cell.x, resident_cell.y])
	assert_eq(CivilProjection.npc(main.game_state(), "npc.qinghe.a_he"), current)
	assert_eq(main.game_state(), state_before, "locality and source preview cannot commit world facts")
	assert_eq(_mouse_save_slots(), save_before, "queries cannot write any durable slot")
	assert_eq(rng.snapshot_cursors(), cursors_before, "source preview cannot consume battle or world RNG")


func test_field_preview_pause_uses_public_query_and_refresh_retains_pose() -> void:
	var main := _boot()
	# Explicit locality fixture; no reward, travel or native-play claim.
	var state := main.game_state().duplicate(true)
	state["player_tile"] = "tile.qinghe.mass_grave"
	assert_true(main.call("_commit_ordinary", state, null, false))
	main.call("_goto_encounter")
	var field := main.current_screen() as SkeletonEncounterTileScreen
	assert_not_null(field)
	if field == null:
		return
	var position := field.player_position()
	field.set_readiness_overlay_open(true)
	_ticks(main, 180)
	assert_eq(_minute(main), 480)
	field.set_readiness_overlay_open(false)
	_ticks(main, 60)
	assert_eq(_minute(main), 481)
	assert_same(main.current_screen(), field)
	assert_eq(field.player_position(), position)
	assert_true((field.get_node("%Subtitle") as Label).text.contains("08:01"))


func test_failed_sleep_retries_all_480_minutes_and_its_cost_as_one_candidate() -> void:
	var main := _boot()
	var initialized := Reducer.apply(main.game_state(), [WorldDelta.from_dict({
		"target_path": "coin", "op": "set", "value": 10,
		"source_system": SkeletonGameState.SOURCE, "reason": "test_sleep_locality"})]) as Dictionary
	assert_true(main.call("_commit_ordinary", initialized, null, false))
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.set_context(main.call("_town_context"))
	town.call("_enter_building", QingheTownLayout.building(QingheTownLayout.SIHAI_INN_ID))
	town.call("_change_floor", QingheTownLayout.FLOOR_2)
	town.set("_player", QingheTownLayout.sihai_inn_rest_zone().get_center())
	town.call("_sync_location_projection")
	town.call("_update_actions")
	assert_true(town.civil_sleep_context_allowed(), "full HP still permits paid sleep")
	var before := StateHash.of(main.game_state())
	var blocker := DIR.path_join("sleep_blocked")
	var file := FileAccess.open(blocker, FileAccess.WRITE)
	file.store_string("not a directory")
	file.close()
	main.set_save_dir(blocker)
	main.call("_on_qinghe_civil_sleep_requested")
	assert_push_error("存档路径已是文件")
	assert_eq(StateHash.of(main.game_state()), before)
	assert_true(main.civil_clock_snapshot()["save_held"])
	main.set_save_dir(DIR)
	main.call("_retry_civil_save")
	assert_false(main.civil_clock_snapshot()["save_held"])
	assert_eq(_minute(main), 960, "retry must finish sleep, not substitute a one-minute tick")
	assert_eq(main.game_state()["coin"], 5)
	assert_eq(StateHash.of(_saved()), StateHash.of(main.game_state()))
	assert_same(main.current_screen(), town)


func test_hold_refuses_field_callbacks_and_host_ordinary_intents() -> void:
	var main := _boot()
	var state := main.game_state().duplicate(true)
	state["player_tile"] = "tile.qinghe.mass_grave"
	assert_true(main.call("_commit_ordinary", state, null, false))
	main.call("_goto_encounter")
	var field := main.current_screen() as SkeletonEncounterTileScreen
	assert_not_null(field)
	if field == null:
		return
	watch_signals(field)
	var pose := field.player_position()
	var before := StateHash.of(main.game_state())
	main.call("_set_civil_save_hold", true)
	assert_false(field.interaction_available("engage"))
	field.call("_request_action", "engage")
	field.call("_use_door", "unavailable")
	field.call("_leave_local_view")
	field.toggle_overview()
	assert_signal_not_emitted(field, "encounter_action_requested")
	assert_signal_not_emitted(field, "encounter_exit_requested")
	assert_eq(field.player_position(), pose)
	main.call("_on_move_requested", "tile.qinghe.bamboo_road")
	assert_push_error("时间保存尚未成功")
	assert_eq(StateHash.of(main.game_state()), before)


## CLI GUT's visible CanvasLayer128 covers the product modal's layer100 even
## headless. Remove only that runner overlay; teardown restores it after failures.
func _hide_mouse_runner_gui() -> bool:
	var runner := gut.add_children_to as Node
	assert_not_null(runner, "mouse fixture requires the actual GUT runner")
	if runner == null:
		return false
	_mouse_runner_gui = runner.get_node_or_null("GutLayer/GutScene") as CanvasItem
	assert_not_null(_mouse_runner_gui, "do not silently accept an unknown runner fixture")
	if _mouse_runner_gui == null:
		return false
	_mouse_runner_gui_was_visible = _mouse_runner_gui.visible
	_mouse_runner_gui.hide()
	return true


func _restore_mouse_runner_gui() -> void:
	if is_instance_valid(_mouse_runner_gui):
		_mouse_runner_gui.visible = _mouse_runner_gui_was_visible
	_mouse_runner_gui = null


func _mouse_save_slots() -> Dictionary:
	var slots: Dictionary = {}
	for name: String in ["save.json", "save.1.json", "save.2.json"]:
		var path := DIR.path_join(name)
		slots[name] = FileAccess.get_file_as_bytes(path) if FileAccess.file_exists(path) else "absent"
	return slots


func test_save_hold_mouse_reaches_gui_once_without_background_activation() -> void:
	if not _hide_mouse_runner_gui():
		return
	var main := _boot()
	var town := main.current_screen() as SkeletonQingheTownScreen
	watch_signals(town)
	main.call("_set_civil_save_hold", true)
	await get_tree().process_frame
	await get_tree().process_frame
	var state_before := StateHash.of(main.game_state())
	var save_before := _mouse_save_slots()
	var navigation_before := town.navigation_snapshot()
	var runtime_rng_before: Variant = main.get("_world_rng")
	var retry: Button = main.get("_civil_retry_controls")[0]
	watch_signals(retry)
	var center := retry.get_global_transform_with_canvas() * (retry.size * 0.5)
	var motion := InputEventMouseMotion.new()
	motion.position = center
	motion.global_position = center
	main.get_viewport().push_input(motion, true)
	await get_tree().process_frame
	var press := InputEventMouseButton.new()
	press.button_index = MOUSE_BUTTON_LEFT
	press.position = center
	press.global_position = center
	press.pressed = true
	main.get_viewport().push_input(press, true)
	await get_tree().process_frame
	var release := InputEventMouseButton.new()
	release.button_index = MOUSE_BUTTON_LEFT
	release.position = center
	release.global_position = center
	release.pressed = false
	main.get_viewport().push_input(release, true)
	await get_tree().process_frame
	assert_signal_emit_count(retry, "pressed", 1)
	assert_true(main.civil_clock_snapshot()["save_held"], "no cached candidate was fabricated")
	assert_eq(_minute(main), 480)
	assert_same(main.current_screen(), town)
	assert_eq(town.navigation_snapshot(), navigation_before)
	assert_eq(StateHash.of(main.game_state()), state_before)
	assert_eq(_mouse_save_slots(), save_before)
	assert_same(main.get("_world_rng"), runtime_rng_before)
	for signal_name: String in ["town_scavenge_requested", "disturb_requested", "violent_requested", "navigate_requested"]:
		assert_signal_not_emitted(town, signal_name, "the product hold must block background intents")
