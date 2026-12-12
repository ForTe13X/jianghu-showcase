extends GutTest
## Real Main/save/Continue integration. Invalid saved navigation is an explicit
## failure fixture; public local bookmark positioning is not native movement.
## No pending state, battle fixture, physical-controller or crash claim.

const MAIN := preload("res://labs/skeleton_lab/main.tscn")
const World := preload("res://labs/skeleton_lab/game_state.gd")
const Layout := preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const DIR := "user://test_main_civil_response_pose_recovery"


func before_each() -> void:
	_clean()


func after_each() -> void:
	await get_tree().process_frame
	_clean()


func _clean() -> void:
	var directory := DirAccess.open(DIR)
	if directory == null: return
	for filename: String in directory.get_files(): directory.remove(filename)
	DirAccess.remove_absolute(DIR)


func _pose() -> Dictionary:
	return {"schema_version": 1, "screen": "town", "tile_id": Layout.TILE_ID,
		"site_id": "street", "floor_id": "exterior", "transition": "none", "facing_row": 3,
		"player_position_milli": [520125, 1160375]}


func _town5() -> Dictionary:
	var original := World.new_hex_game(91)
	var planned := World.plan_enable_civil_response(original, Layout.life_geometry(), _pose())
	assert_true(planned.get("ok", false), String(planned.get("diagnostic", "")))
	if not planned.get("ok", false): return {}
	var enabled := World.plan_enable_civil_pursuit(planned["candidate_state"], Layout.life_geometry())
	assert_true(enabled.get("ok", false), String(enabled.get("diagnostic", "")))
	return enabled.get("candidate_state", {})


func _boot() -> SkeletonMain:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var main := MAIN.instantiate() as SkeletonMain
	main.set_save_dir(DIR)
	main.set_run_seed(91)
	main.set_physics_process(false)
	viewport.add_child(main)
	return main


func _continue(main: SkeletonMain) -> void:
	var button := main.current_screen().get_node("%Continue") as Button
	assert_true(button.visible)
	assert_false(button.disabled)
	button.pressed.emit()
	if main.current_screen() is SkeletonQingheTownScreen:
		(main.current_screen() as SkeletonQingheTownScreen).set_process(false)


func _slots() -> Dictionary:
	var out := {}
	for name: String in ["save.json", "save.1.json", "save.2.json"]:
		var path := DIR.path_join(name)
		out[name] = {"sha256": FileAccess.get_sha256(path), "size": FileAccess.get_file_as_bytes(path).size()} \
			if FileAccess.file_exists(path) else {"absent": true}
	return out


func test_failed_source_restore_drops_live_town_and_keeps_saved_pose_bytes_and_rng() -> void:
	var invalid := _town5()
	if invalid.is_empty(): return
	# Deliberately source-invalid but structurally valid saved navigation. This is
	# corrupt-source recovery setup, never a claimed legitimate player position.
	invalid[World.QINGHE_TOWN_KEY]["player_local_pose"]["player_position_milli"] = [136000, 88000]
	assert_true(World.is_valid(invalid))
	assert_false(World.validate_civil_response_town(invalid, Layout.life_geometry()))
	assert_true(SaveManager.save(DIR, invalid))
	var slots := _slots()
	var state_hash := StateHash.of(invalid)
	var rng_before: Dictionary = invalid[World.RNG_CURSORS_KEY].duplicate(true)
	var main := _boot()
	_continue(main)
	# Ordinary Continue currently rejects this image before local mount. Retain
	# that gate, then explicitly exercise the owning live-Town restore boundary
	# so its drop-before-Menu guarantee cannot hide behind the earlier refusal.
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	assert_eq(main.game_state(), invalid)
	assert_eq(_slots(), slots)
	# Explicitly arrange the downstream restore boundary. Ordinary _goto_town
	# now correctly refuses this source before any view can mount.
	var recovery_context: Dictionary = main.call("_town_context")
	assert_true(main.goto(SkeletonScreen.TOWN, recovery_context))
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_not_null(town)
	if town == null: return
	town.set_process(false)
	assert_ne(town.current_civilian_act_bookmark(), invalid[World.QINGHE_TOWN_KEY]["player_local_pose"])
	main.call("_restore_civil_response_continue_pose")
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	assert_true(town.is_queued_for_deletion(), "failed source restore must drop the default-spawn Town before Menu persists navigation")
	assert_ne(main.current_screen(), town)
	assert_eq(main.mounted_rt_diagnostic(), "已保存的现场位置无法恢复")
	assert_null(main.mounted_rt_session())
	assert_eq(StateHash.of(main.game_state()), state_hash)
	assert_eq(main.game_state()[World.QINGHE_TOWN_KEY]["player_local_pose"], invalid[World.QINGHE_TOWN_KEY]["player_local_pose"])
	assert_eq(main.game_state()[World.RNG_CURSORS_KEY], rng_before)
	assert_eq(main.game_state()[World.ACTIVE_BATTLE_KEY], {})
	assert_eq(main.game_state()[World.SETTLEMENT_RECEIPTS_KEY], {})
	assert_eq(_slots(), slots, "failure cannot rotate, rewrite or replace any saved slot")
	await get_tree().process_frame
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), invalid)
	assert_eq(_slots(), slots)


func test_actual_menu_pose_commit_and_cold_continue_preserve_exact_milli_pose_without_extra_writes() -> void:
	var saved := _town7()
	if saved.is_empty(): return
	assert_true(SaveManager.save(DIR, saved))
	var main := _boot()
	_continue(main)
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_not_null(town)
	if town == null: return
	assert_eq(town.current_civilian_act_bookmark(), saved[World.QINGHE_TOWN_KEY]["player_local_pose"])
	var pose := _pose()
	pose["player_position_milli"] = [520250, 1176875]
	pose["facing_row"] = 1
	assert_true(town.restore_civilian_act_bookmark(pose), "explicit public test navigation only; no canonical pose setter")
	assert_eq(main.game_state(), saved, "local positioning alone cannot save a canonical pose")
	var before := _slots()
	main.call("_open_menu")
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	var expected := saved.duplicate(true)
	expected[World.QINGHE_TOWN_KEY]["player_local_pose"] = pose.duplicate(true)
	assert_eq(main.game_state(), expected)
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), expected)
	var committed := _slots()
	assert_ne(committed["save.json"], before["save.json"])
	assert_eq(committed["save.1.json"], before["save.json"], "pose candidate is one actual CAS slot rotation")
	_continue(main)
	town = main.current_screen() as SkeletonQingheTownScreen
	assert_not_null(town)
	if town == null: return
	assert_eq(town.current_civilian_act_bookmark(), pose)
	assert_eq(main.game_state(), expected)
	assert_eq(_slots(), committed, "Continue restores; it does not allocate or rewrite a pose")
	main.queue_free()
	await get_tree().process_frame
	var cold := _boot()
	_continue(cold)
	var restored := cold.current_screen() as SkeletonQingheTownScreen
	assert_not_null(restored)
	if restored == null: return
	assert_eq(restored.current_civilian_act_bookmark(), pose)
	assert_eq(cold.game_state(), expected)
	assert_eq(cold.game_state()[World.RNG_CURSORS_KEY], saved[World.RNG_CURSORS_KEY])
	assert_eq(cold.game_state()[World.ACTIVE_BATTLE_KEY], {})
	assert_eq(cold.game_state()[World.SETTLEMENT_RECEIPTS_KEY], {})
	assert_eq(_slots(), committed, "new Main preserves exact saved world/slot bytes after Continue")


func test_pose_cas_failure_hold_can_return_to_menu_then_continue_latest_winner() -> void:
	var saved := _town7()
	if saved.is_empty(): return
	assert_true(SaveManager.save(DIR, saved))
	var main := _boot()
	_continue(main)
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_not_null(town)
	if town == null: return
	var cached_rng := main.call("_get_world_rng") as RngService
	var cursors := cached_rng.snapshot_cursors()
	var unsaved_pose := _pose()
	unsaved_pose["player_position_milli"] = [520250, 1176875]
	assert_true(town.restore_civilian_act_bookmark(unsaved_pose), "local test positioning remains unsaved")
	var winning_pose := _pose()
	winning_pose["player_position_milli"] = [520500, 1144500]
	winning_pose["facing_row"] = 2
	var winner_plan := World.plan_set_player_local_pose(saved, Layout.life_geometry(), winning_pose)
	assert_true(winner_plan.get("ok", false))
	if not winner_plan.get("ok", false): return
	var winner: Dictionary = winner_plan["candidate_state"]
	assert_true(SaveManager.save_if_latest_matches(DIR, StateHash.of(saved), winner, World.save_state_migrations()),
		"an actual competing owner publishes its valid pose candidate")
	var slots := _slots()
	main.call("_open_menu")
	assert_push_error("latest committed state changed")
	assert_same(main.current_screen(), town, "first losing save stays held on the real Town")
	assert_true(main.civil_clock_snapshot()["save_held"])
	assert_eq(main.game_state(), saved)
	assert_eq(cached_rng.snapshot_cursors(), cursors)
	assert_same(main.get("_world_rng"), cached_rng)
	assert_eq(_slots(), slots)
	var controls: Array = main.get("_civil_retry_controls")
	assert_eq(controls.size(), 2)
	if controls.size() != 2: return
	var menu := controls[1] as Button
	assert_eq(menu.text, "返回菜单")
	menu.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU, "the actual save-hold Menu action must not retry its losing pose CAS")
	assert_false(main.civil_clock_snapshot()["save_held"])
	assert_eq(main.game_state(), saved, "opening Menu cannot adopt or save the stale view")
	assert_eq(cached_rng.snapshot_cursors(), cursors)
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), winner)
	assert_eq(_slots(), slots)
	_continue(main)
	var restored := main.current_screen() as SkeletonQingheTownScreen
	assert_not_null(restored)
	if restored == null: return
	assert_eq(main.game_state(), winner)
	assert_eq(restored.current_civilian_act_bookmark(), winning_pose)
	assert_ne(restored.current_civilian_act_bookmark(), unsaved_pose)
	assert_eq(main.game_state()[World.RNG_CURSORS_KEY], saved[World.RNG_CURSORS_KEY])
	assert_eq(main.game_state()[World.ACTIVE_BATTLE_KEY], {})
	assert_eq(main.game_state()[World.SETTLEMENT_RECEIPTS_KEY], {})
	assert_eq(_slots(), slots, "Continue reads the winner without another slot rotation")


func _town7() -> Dictionary:
	var original := _town5()
	if original.is_empty(): return {}
	var lu: Dictionary = World.plan_enable_lu_qing_companion(original, Layout.life_geometry())
	assert_true(lu.get("ok", false), str(lu.get("diagnostic", "")))
	if not lu.get("ok", false): return {}
	var injury: Dictionary = World.plan_enable_resident_injury(lu["candidate_state"], Layout.life_geometry())
	assert_true(injury.get("ok", false), str(injury.get("diagnostic", "")))
	return injury.get("candidate_state", {})
