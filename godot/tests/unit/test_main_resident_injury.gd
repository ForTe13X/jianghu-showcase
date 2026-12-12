extends GutTest
## Actual Main/Save/Session integration over public initialized or replayed
## sources. Menu clicks are synthetic SceneTree input. Callback/sink probes are
## component evidence; no native, physical-controller or whole-film claim.
const MAIN = preload("res://labs/skeleton_lab/main.tscn")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Fixture = preload("res://tests/unit/lu_qing_companion_fixture.gd")
const InjuryFixture = preload("res://tests/unit/support/resident_injury_test_world.gd")
const Resources = preload("res://labs/skeleton_lab/life/qinghe_resident_resources.gd")
const Tx = preload("res://game/battle/local_civilian_injury_transaction.gd")
const Protocol = preload("res://game/battle/local_civilian_battle_protocol_v6.gd")
const OldTx = preload("res://game/battle/local_civilian_persistent_transaction.gd")
const Hash = preload("res://core/state_hash.gd")
const DIR := "user://test_main_resident_injury"
const A_HE := "npc.qinghe.a_he"
const LU := "npc.qinghe.lu_qing"
var _roots: Array[SubViewport] = []


func before_each() -> void:
	_clean()


func after_each() -> void:
	for root: SubViewport in _roots:
		if is_instance_valid(root): root.queue_free()
	_roots.clear()
	await _frames()
	_clean()


func _clean() -> void:
	var directory := DirAccess.open(DIR)
	if directory == null: return
	for name: String in directory.get_files(): directory.remove(name)
	DirAccess.remove_absolute(DIR)


func _frames() -> void:
	for _index in 3: await get_tree().process_frame


func _boot(world: Dictionary = {}) -> SkeletonMain:
	if not world.is_empty(): assert_true(SaveManager.save(DIR, world))
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	_roots.append(viewport)
	var main := MAIN.instantiate() as SkeletonMain
	main.set_save_dir(DIR)
	viewport.add_child(main)
	main.set_physics_process(false)
	await _frames()
	return main


func _click(main: SkeletonMain, control: Control) -> void:
	assert_not_null(control)
	if control == null: return
	assert_true(control.is_visible_in_tree(), "actual Main GUI control is visible")
	if control is BaseButton: assert_false((control as BaseButton).disabled)
	var point := (control.get_global_transform_with_canvas() * Rect2(Vector2.ZERO, control.size)).get_center()
	for pressed: bool in [true, false]:
		var event := InputEventMouseButton.new()
		event.button_index = MOUSE_BUTTON_LEFT
		event.position = point
		event.pressed = pressed
		main.get_viewport().push_input(event, true)
	await _frames()


func _continue(main: SkeletonMain) -> SkeletonQingheTownScreen:
	await _click(main, main.current_screen().get_node("%Continue") as Control)
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_not_null(town)
	if town != null: town.set_process(false)
	return town


func _resume(main: SkeletonMain) -> RtBattleSession:
	await _click(main, main.current_screen().get_node("%ResumeRt") as Control)
	var session := main.mounted_rt_session()
	assert_not_null(session, main.mounted_rt_diagnostic())
	if session != null:
		session.set_process(false)
		session.set_physics_process(false)
	return session


func _slot_bytes() -> Dictionary:
	var result := {}
	var directory := DirAccess.open(DIR)
	if directory == null: return result
	for name: String in directory.get_files(): result[name] = FileAccess.get_file_as_bytes(DIR.path_join(name))
	return result


func test_ordinary_town_continue_adopts_current_injury_writer_once_after_public_lu_chain() -> void:
	var original: Dictionary = Fixture.town5(801)
	assert_false(original.is_empty())
	if original.is_empty(): return
	var original_hash := Hash.of(original)
	var lu: Dictionary = World.plan_enable_lu_qing_companion(original, Layout.life_geometry())
	assert_true(lu.get("ok", false), str(lu.get("diagnostic", "")))
	if not lu.get("ok", false): return
	var adopted: Dictionary = World.plan_enable_resident_injury(lu["candidate_state"], Layout.life_geometry())
	assert_true(adopted.get("ok", false), str(adopted.get("diagnostic", "")))
	if not adopted.get("ok", false): return
	var main := await _boot(original)
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), original, "opening Menu itself does not adopt")
	await _continue(main)
	assert_eq(main.game_state(), adopted["candidate_state"], "ordinary Town entry commits exactly the public adoption candidate")
	assert_eq(main.game_state()["qinghe_town"]["schema_version"], 7)
	assert_eq(main.game_state()["qinghe_town"]["life"]["schema_version"], 5)
	assert_eq(main.game_state()[World.RESIDENT_RESOURCES_KEY]["residents"].keys(), Resources.NPC_IDS)
	assert_eq(main.game_state()[World.RNG_CURSORS_KEY], original[World.RNG_CURSORS_KEY])
	assert_eq(main.game_state()[World.NEXT_ATTEMPT_SEQ_KEY], original[World.NEXT_ATTEMPT_SEQ_KEY])
	assert_eq(main.game_state()[World.SETTLEMENT_RECEIPTS_KEY], original[World.SETTLEMENT_RECEIPTS_KEY])
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), main.game_state())
	var state_before := main.game_state().duplicate(true)
	var bytes_before := _slot_bytes()
	assert_true(main.call("_adopt_resident_injury_if_safe"))
	assert_eq(main.game_state(), state_before)
	assert_eq(_slot_bytes(), bytes_before, "repeated entry cannot republish or reinitialize resources")
	assert_eq(Hash.of(original), original_hash)


func test_current_active13_cold_restore_and_checkpoint_failure_hold_keep_exact_attempt() -> void:
	var begun: Dictionary = InjuryFixture.begun(A_HE)
	assert_true(begun.get("ok", false), str(begun.get("diagnostic", "")))
	if not begun.get("ok", false): return
	var pending: Dictionary = begun["world"]
	var main := await _boot(pending)
	assert_true(main.call("_is_civilian_rt_active", pending[World.ACTIVE_BATTLE_KEY]))
	assert_eq(main.call("_civilian_transaction", pending[World.ACTIVE_BATTLE_KEY]), Tx)
	var session := await _resume(main)
	if session == null: return
	var active: Dictionary = main.game_state()[World.ACTIVE_BATTLE_KEY].duplicate(true)
	assert_eq(active["schema_version"], Protocol.ACTIVE_SCHEMA_VERSION)
	assert_eq(session.state["scenario_id"], "rt.scenario.local_civilian_v6")
	assert_eq(session.get("_response_participant_map"), active["participant_map"])
	assert_eq(session.get("_reserved_bodies"), active["setup_snapshot"]["reserved_bodies"])
	assert_eq(Tx.prepare(main.game_state(), Layout.life_geometry())["state"], session.state)
	var state_before := main.game_state().duplicate(true)
	var bytes_before := _slot_bytes()
	var blocker := DIR.path_join("checkpoint_blocker")
	var file := FileAccess.open(blocker, FileAccess.WRITE)
	assert_not_null(file)
	if file == null: return
	file.store_string("test-only checkpoint storage failure")
	file.close()
	main.set_save_dir(blocker)
	assert_false(session.call("_request_checkpoint"))
	assert_push_error("存档路径已是文件")
	assert_true(session.get("_checkpoint_failed"))
	assert_true(session.paused)
	assert_eq(main.mounted_rt_session(), session)
	assert_eq(main.game_state(), state_before)
	var failed_bytes := _slot_bytes()
	failed_bytes.erase("checkpoint_blocker")
	assert_eq(failed_bytes, bytes_before)
	main.set_save_dir(DIR)
	assert_true(session.call("_request_checkpoint"))
	assert_false(session.get("_checkpoint_failed"))
	# This connected lifecycle signal tests the real Main checkpoint/prepare
	# owner; it is deliberately not labelled physical menu input.
	session.emit_signal("pending_menu_requested")
	assert_null(main.mounted_rt_session())
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	var saved: Dictionary = SaveManager.load_latest(DIR, World.save_state_migrations())
	assert_eq(saved[World.ACTIVE_BATTLE_KEY]["battle_id"], active["battle_id"])
	assert_eq(saved[World.ACTIVE_BATTLE_KEY]["attempt_seq"], active["attempt_seq"])
	main.queue_free()
	await _frames()
	var cold := await _boot()
	var restored := await _resume(cold)
	if restored == null: return
	assert_eq(cold.game_state()[World.ACTIVE_BATTLE_KEY], saved[World.ACTIVE_BATTLE_KEY])
	assert_eq(cold.game_state()[World.RNG_CURSORS_KEY], saved[World.RNG_CURSORS_KEY])
	assert_eq(Tx.prepare(cold.game_state(), Layout.life_geometry())["state"], restored.state)
	assert_eq(cold.game_state()[World.RESIDENT_RESOURCES_KEY], saved[World.RESIDENT_RESOURCES_KEY])


func test_actual_receipt12_retry_keeps_terminal_health_rng_slots_and_no_second_adoption() -> void:
	var terminal: Dictionary = InjuryFixture.terminal(A_HE)
	assert_true(terminal.get("ok", false), str(terminal.get("diagnostic", "")))
	if not terminal.get("ok", false): return
	var world: Dictionary = terminal["settled_world"]
	var receipt: Dictionary = terminal["receipt"]
	assert_eq(receipt["schema_version"], 12)
	var main := await _boot(world)
	await _continue(main)
	var before := main.game_state().duplicate(true)
	var slots := _slot_bytes()
	var result: Dictionary = main.call("_settle_rt_civilian_terminal", receipt["battle_id"], receipt["attempt_seq"], receipt["outcome_hash"])
	assert_true(result.get("ok", false), str(result.get("diagnostic", "")))
	assert_true(result.get("already_settled", false))
	assert_eq(result.get("receipt"), receipt)
	assert_eq(main.game_state(), before)
	assert_eq(_slot_bytes(), slots)
	assert_eq(main.game_state()[World.RESIDENT_RESOURCES_KEY], world[World.RESIDENT_RESOURCES_KEY])
	assert_eq(main.game_state()[World.RNG_CURSORS_KEY], world[World.RNG_CURSORS_KEY])


func test_unconscious_ahe_cannot_start_main_tea_writer_or_advance_recovery() -> void:
	var recovery: Dictionary = InjuryFixture.at_recovery(A_HE, "unconscious", 0)
	assert_true(recovery.get("ok", false), str(recovery.get("diagnostic", "")))
	if not recovery.get("ok", false): return
	var main := await _boot(recovery["world"])
	await _continue(main)
	assert_false(World.resident_available_for_service(main.game_state(), A_HE))
	var before := main.game_state().duplicate(true)
	var slots := _slot_bytes()
	main.call("_on_a_he_tea_requested") # Main unit guard; does not claim locality/input.
	assert_eq(main.game_state(), before)
	assert_eq(_slot_bytes(), slots)
	assert_eq(main.game_state()["qinghe_town"]["life"]["recoveries"], before["qinghe_town"]["life"]["recoveries"])


func test_old_active12_cold_restore_preserves_its_original_source_and_never_adopts_child() -> void:
	var adopted: Dictionary = World.plan_enable_lu_qing_companion(Fixture.town5(802), Layout.life_geometry())
	assert_true(adopted.get("ok", false), str(adopted.get("diagnostic", "")))
	if not adopted.get("ok", false): return
	var world: Dictionary = adopted["candidate_state"]
	var pose: Dictionary = world["qinghe_town"]["player_local_pose"]
	var point: Array = pose["player_position_milli"]
	@warning_ignore("integer_division")
	var cell := [int(point[0]) / 16000, int(point[1]) / 16000]
	var binding := {"schema_version": 2, "target_id": LU, "site_id": pose["site_id"],
		"floor_id": pose["floor_id"], "player_source_cell": cell}
	var begun: Dictionary = OldTx.begin(world, Layout.life_geometry(), binding, pose)
	assert_true(begun.get("ok", false), str(begun.get("diagnostic", "")))
	if not begun.get("ok", false): return
	var pending: Dictionary = begun["candidate_state"]
	var main := await _boot(pending)
	var session := await _resume(main)
	if session == null: return
	assert_eq(main.game_state()[World.ACTIVE_BATTLE_KEY]["schema_version"], 12)
	assert_eq(main.call("_civilian_transaction", main.game_state()[World.ACTIVE_BATTLE_KEY]), OldTx)
	assert_eq(main.game_state()["qinghe_town"]["schema_version"], 6)
	assert_false(main.game_state().has(World.RESIDENT_RESOURCES_KEY))
	assert_eq(main.game_state()[World.ACTIVE_BATTLE_KEY]["source_origin_world_revision_hash"], pending[World.ACTIVE_BATTLE_KEY]["source_origin_world_revision_hash"])
	assert_eq(main.game_state()[World.NEXT_ATTEMPT_SEQ_KEY], pending[World.NEXT_ATTEMPT_SEQ_KEY])
	assert_eq(OldTx.prepare(main.game_state(), Layout.life_geometry())["state"], session.state)


func test_legacy_v1_continue_preserves_supported_town_writer_and_refuses_injury_adoption() -> void:
	# Genuine historical constructor and public upgrades; no rich grant/profile.
	var legacy := World.new_game(807)
	var expanded: Variant = World.plan_qinghe_hex_expansion(legacy)
	assert_true(expanded is Dictionary)
	if not expanded is Dictionary: return
	var civil: Dictionary = World.plan_upgrade_civil_life(expanded["candidate_state"])
	assert_true(civil.get("ok", false), str(civil.get("diagnostic", "")))
	if not civil.get("ok", false): return
	var roster: Dictionary = World.plan_expand_civil_roster(civil["candidate_state"], Layout.life_geometry())
	assert_true(roster.get("ok", false), str(roster.get("diagnostic", "")))
	if not roster.get("ok", false): return
	legacy = roster["candidate_state"]
	assert_true(LtInventory.is_valid(legacy[World.INVENTORY_KEY]))
	assert_false(legacy[World.INVENTORY_KEY].has("schema_version"), "historical V1 has no version field")
	assert_false(legacy.has(World.MARTIAL_BUILD_KEY))
	assert_eq(legacy[World.QINGHE_TOWN_KEY]["schema_version"], 3)
	var original_hash := Hash.of(legacy)
	var main := await _boot(legacy)
	await _continue(main)
	assert_eq(main.game_state(), legacy, "ordinary legacy Continue cannot acquire unsupported resource owners")
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), legacy)
	assert_false(main.game_state().has(World.RESIDENT_RESOURCES_KEY))
	assert_false(main.game_state().has(World.COMPANIONS_KEY))
	assert_eq(main.game_state()[World.RNG_CURSORS_KEY], legacy[World.RNG_CURSORS_KEY])
	var slots := _slot_bytes()
	assert_true(main.call("_adopt_resident_injury_if_safe"))
	assert_eq(main.game_state(), legacy)
	assert_eq(_slot_bytes(), slots, "unsupported automatic adoption is a read-only skip")
	var cell := Layout.EXTERIOR_SPAWN_CELL
	var pose := {"schema_version": 1, "screen": "town", "tile_id": Layout.TILE_ID,
		"site_id": Layout.SITE_STREET, "floor_id": Layout.FLOOR_EXTERIOR,
		"player_position_milli": [(cell.x * 16 + 8) * 1000, (cell.y * 16 + 8) * 1000],
		"transition": "none", "facing_row": 3}
	var response: Dictionary = World.plan_enable_civil_response(legacy, Layout.life_geometry(), pose)
	assert_true(response.get("ok", false), str(response.get("diagnostic", "")))
	if not response.get("ok", false): return
	var pursuit: Dictionary = World.plan_enable_civil_pursuit(response["candidate_state"], Layout.life_geometry())
	assert_true(pursuit.get("ok", false), str(pursuit.get("diagnostic", "")))
	if not pursuit.get("ok", false): return
	var lu: Dictionary = World.plan_enable_lu_qing_companion(pursuit["candidate_state"], Layout.life_geometry())
	assert_true(lu.get("ok", false), str(lu.get("diagnostic", "")))
	if not lu.get("ok", false): return
	var town6: Dictionary = lu["candidate_state"]
	assert_true(World.is_valid(town6))
	assert_true(LtInventory.is_valid(town6[World.INVENTORY_KEY]))
	assert_eq(town6[World.INVENTORY_KEY], legacy[World.INVENTORY_KEY])
	assert_false(town6.has(World.MARTIAL_BUILD_KEY))
	var before := Hash.of(town6)
	var denied: Dictionary = World.plan_enable_resident_injury(town6, Layout.life_geometry())
	assert_false(denied.get("ok", false), "public injury adoption must refuse the unsupported legacy consumer")
	assert_eq(Hash.of(town6), before)
	assert_false(town6.has(World.RESIDENT_RESOURCES_KEY))
	var source = preload("res://game/battle/local_civilian_source_v6.gd")
	var binding := {"schema_version": 2, "target_id": A_HE, "site_id": pose["site_id"],
		"floor_id": pose["floor_id"], "player_source_cell": [cell.x, cell.y]}
	assert_false(source.project_source(town6, Layout.life_geometry(), binding).get("ok", false),
		"the existing rich SourceV6 cannot admit a legacy consumer")
	assert_eq(Hash.of(town6), before)
	assert_eq(Hash.of(legacy), original_hash)
	# A shape forgery cannot attach supported-rich resource ownership to V1.
	var rich_lu: Dictionary = World.plan_enable_lu_qing_companion(Fixture.town5(808), Layout.life_geometry())
	assert_true(rich_lu.get("ok", false), str(rich_lu.get("diagnostic", "")))
	if not rich_lu.get("ok", false): return
	var rich: Dictionary = World.plan_enable_resident_injury(rich_lu["candidate_state"], Layout.life_geometry())
	assert_true(rich.get("ok", false), str(rich.get("diagnostic", "")))
	if not rich.get("ok", false): return
	assert_true(World.is_valid(rich["candidate_state"]))
	var forged: Dictionary = rich["candidate_state"].duplicate(true)
	forged[World.INVENTORY_KEY] = legacy[World.INVENTORY_KEY].duplicate(true)
	forged["player"] = legacy["player"].duplicate(true)
	forged.erase(World.MARTIAL_BUILD_KEY)
	assert_false(World.is_valid(forged), "claimed Town7 ownership also requires its supported rich consumer")
