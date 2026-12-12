extends GutTest
## Synthetic Main integration on an explicitly arranged, legal near-Lu Save22
## slot. GUI clicks are actual SceneTree input; callback guard probes and the
## detached replay fixture below are unit evidence, not native/controller play.

const MainScene = preload("res://labs/skeleton_lab/main.tscn")
const Fixture = preload("res://tests/unit/lu_qing_companion_fixture.gd")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Layout = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Geometry = preload("res://labs/skeleton_lab/locations/mass_grave_companion_geometry.gd")
const Tx = preload("res://game/battle/lu_qing_companion_transaction.gd")
const Protocol = preload("res://game/battle/lu_qing_companion_battle_protocol.gd")
const LocalTx = preload("res://game/battle/local_civilian_persistent_transaction.gd")
const LocalProtocol = preload("res://game/battle/local_civilian_battle_protocol_v5.gd")
const Life = preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Step = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const Codec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const Hash = preload("res://core/state_hash.gd")
const Catalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const Ledger = preload("res://labs/loot_lab/inventory_ledger_v2.gd")
const DIR := "user://test_main_lu_qing_companion"
const LU := "npc.qinghe.lu_qing"
const SOUTH := "tile.qinghe.south_fields"
const MARSH := "tile.qinghe.south_marsh"
const FOOD := "item.consumable.qinghe_shaobing"
const INITIAL_FOOD := 24
const TERRACE := "tile.qinghe.southeast_terrace"
var _roots: Array[SubViewport] = []
var _terminal_fixture: Dictionary = {}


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
	for index in 3: await get_tree().process_frame


func _boot(world: Dictionary = {}) -> SkeletonMain:
	if not world.is_empty(): assert_true(SaveManager.save(DIR, world))
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	_roots.append(viewport)
	var main := MainScene.instantiate() as SkeletonMain
	main.set_save_dir(DIR)
	viewport.add_child(main)
	main.set_physics_process(false)
	await _frames()
	return main


func _click(main: SkeletonMain, control: Control) -> void:
	assert_not_null(control)
	if control == null: return
	assert_true(control.is_visible_in_tree(), "the actual GUI target must be reachable")
	var point := (control.get_global_transform_with_canvas() * Rect2(Vector2.ZERO, control.size)).get_center()
	for pressed: bool in [true, false]:
		var event := InputEventMouseButton.new()
		event.button_index = MOUSE_BUTTON_LEFT
		event.position = point
		event.pressed = pressed
		main.get_viewport().push_input(event, true)
	await _frames()


func _continue_town(main: SkeletonMain) -> SkeletonQingheTownScreen:
	await _click(main, main.current_screen().get_node("%Continue") as Control)
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_not_null(town)
	if town != null: town.set_process(false)
	return town


func _invite(main: SkeletonMain) -> SkeletonJourneyScreen:
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_not_null(town)
	if town == null: return null
	var button := town.get("_lu_depart") as Button
	assert_not_null(button)
	if button == null: return null
	assert_false(button.disabled, "actual near-Lu clean-state facts must enable this invitation")
	await _click(main, button)
	assert_eq(main.current_screen_id(), SkeletonScreen.JOURNEY)
	return main.current_screen() as SkeletonJourneyScreen


func _slot_bytes() -> Dictionary:
	var result := {}
	var directory := DirAccess.open(DIR)
	if directory == null: return result
	for name: String in directory.get_files(): result[name] = FileAccess.get_file_as_bytes(DIR.path_join(name))
	return result


func _near_pose(world: Dictionary) -> Dictionary:
	var address := Fixture.lu_address(world)
	var source = Life.compile_source(Layout.life_geometry())
	for direction: Array in [[0, -1], [1, 0], [0, 1], [-1, 0]]:
		var adjacent := address.duplicate(true)
		adjacent["cell"] = [int(address["cell"][0]) + int(direction[0]), int(address["cell"][1]) + int(direction[1])]
		if source.address_valid(adjacent): return Fixture.pose(adjacent)
	return {}


func _rng_cursors(main: SkeletonMain) -> Dictionary:
	return (main.call("_get_world_rng") as RngService).snapshot_cursors().duplicate(true)


func _provisioned_town5() -> Dictionary:
	# Explicit initial provisions fixture only; this is not ordinary acquisition.
	# Every later food debit/restoration is real GUI input and the owning plan.
	var before := Fixture.town5()
	if before.is_empty(): return {}
	var catalog := Catalog.load()
	var granted := Ledger.plan_grant(before[World.INVENTORY_KEY], [
		{"definition_id": FOOD, "quantity": INITIAL_FOOD, "fixed_option_id": ""}],
		{"kind": "test_fixture", "source_id": "test.main.lu_route", "transaction_id": "initial_provisions_24"},
		catalog["item_defs"], catalog["affix_defs"])
	assert_true(granted.get("ok", false), str(granted.get("diagnostic", "")))
	if not granted.get("ok", false): return {}
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(before, [], [
		{"target_path": "", "key": World.INVENTORY_KEY, "expected": before[World.INVENTORY_KEY], "value": granted["inventory_after"]}])
	assert_true(candidate is Dictionary and World.is_valid(candidate))
	if not candidate is Dictionary: return {}
	var restored: Dictionary = candidate.duplicate(true)
	restored[World.INVENTORY_KEY] = before[World.INVENTORY_KEY].duplicate(true)
	assert_eq(restored, before, "initial provisions alter only a source-valid inventory")
	return candidate


func _food_button(main: SkeletonMain) -> Button:
	for node: Node in main.current_screen().find_children("*", "Button", true, false):
		var button := node as Button
		if button != null and button.is_visible_in_tree() and button.get_meta("item_id", "") == FOOD \
				and button.get_meta("recovery_kind", "") == "medicine": return button
	return null


func _eat_to_full_on_atlas(main: SkeletonMain) -> bool:
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	for bite in 6:
		var before := main.game_state().duplicate(true)
		var food_row: Dictionary = {}
		for row: Dictionary in SkeletonMain._consume_choices(before, World.load_item_defs()):
			if row.get("id") == FOOD: food_row = row
		assert_false(food_row.is_empty(), "declared initial food remains actually owned")
		if food_row.is_empty(): return false
		if World.satiety(before) >= int(food_row["satiety_cap"]):
			await _click(main, main.current_screen().get_node("%MapTab") as Control)
			return true
		await _click(main, main.current_screen().get_node("%InventoryTab") as Control)
		var button := _food_button(main)
		assert_not_null(button)
		if button == null: return false
		# Focus only reveals the real existing control inside its follow-focus
		# scroll; the consume operation below is actual mouse input.
		button.grab_focus()
		await _frames()
		var scroll := main.current_screen().get_node("%Scroll") as ScrollContainer
		assert_true(scroll.get_global_rect().encloses(button.get_global_rect()), "actual food action must be inside the scroll viewport")
		assert_false(button.disabled)
		var rng_before := _rng_cursors(main)
		await _click(main, button)
		var after := main.game_state()
		var expected := before.duplicate(true)
		expected[World.INVENTORY_KEY]["stack_counts"][FOOD] -= 1
		expected[World.SATIETY_KEY] = food_row["satiety_after"]
		expected["player"]["stats"]["hp"] = food_row["hp_after"]
		assert_eq(after, expected, "one actual food click debits one and applies only authored clamped HP/satiety")
		assert_eq(_rng_cursors(main), rng_before, "ordinary eating does not consume RNG")
		assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), after)
	fail_test("finite ordinary food loop did not reach its actual projected cap")
	return false


func _route_to_room(main: SkeletonMain) -> SkeletonScreen:
	await _continue_town(main)
	var journey := await _invite(main)
	if journey == null: return null
	await _click(main, journey.get_node("%Continue") as Control)
	assert_eq(main.game_state()["player_tile"], SOUTH)
	# Explicit public Main navigation/request callbacks are unit inputs, not a
	# claim that a physical controller walked the field to the macro selector.
	for next_tile: String in [MARSH, TERRACE, Geometry.TILE_ID]:
		main.call("_on_navigate_requested", SkeletonScreen.WORLD)
		await _frames()
		var fed: bool = await _eat_to_full_on_atlas(main)
		if not fed: return null
		main.call("_on_journey_requested", next_tile)
		await _frames()
		assert_eq(main.current_screen_id(), SkeletonScreen.JOURNEY)
		var route := main.current_screen() as SkeletonJourneyScreen
		if route == null: return null
		var quote: Dictionary = route.journey_context()
		assert_eq(quote["target_id"], next_tile)
		await _click(main, route.get_node("%Continue") as Control)
		assert_eq(main.game_state()["player_tile"], next_tile)
		assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), main.game_state())
	assert_eq(main.current_screen_id(), SkeletonScreen.MASS_GRAVE_COMPANION)
	var room := main.current_screen()
	if room != null: room.set_process(false)
	return room


func _walk(main: SkeletonMain, room: SkeletonScreen, direction: Array) -> void:
	var before := main.game_state().duplicate(true)
	var probe := World.probe_mass_grave_companion_step(before, direction, Geometry.definition())
	assert_true(probe.get("ok", false), str(probe.get("diagnostic")))
	if not probe.get("ok", false): return
	# A direct intent signal is declared component integration; Main still owns
	# every tick of the actual source deadline and the final disk transaction.
	room.emit_signal("step_requested", direction)
	room.call("set_step_progress", 1.0)
	assert_eq(main.game_state(), before, "local interpolation cannot commit either real actor edge")
	for tick in int(probe["duration_ticks"]): main.call("_advance_companion_step")
	assert_eq(World.mass_grave_companion_visit(main.game_state())["cell"], probe["to_cell"])
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), main.game_state())


func _expected_current_town_entry(world: Dictionary) -> Dictionary:
	# Public detached source plans describe ordinary nonpending rich entry.
	# No old-pending/legacy initializer is rewritten by this test helper.
	var pose: Dictionary = world["qinghe_town"].get("player_local_pose", SkeletonMain._lu_actual_town_arrival_pose())
	var preview := SkeletonMain._lu_qing_adoption_preview(world, pose)
	assert_true(preview.get("ok", false), str(preview.get("diagnostic", "")))
	if not preview.get("ok", false): return {}
	var injury := World.plan_enable_resident_injury(preview["candidate_state"], Layout.life_geometry())
	assert_true(injury.get("ok", false), str(injury.get("diagnostic", "")))
	return injury.get("candidate_state", {}) if injury.get("ok", false) else {}


func test_real_gui_invitation_and_journey_cancel_do_not_adopt_or_send_lu_away() -> void:
	var initial := Fixture.town5()
	assert_false(initial.is_empty())
	if initial.is_empty(): return
	var expected_entry := _expected_current_town_entry(initial)
	if expected_entry.is_empty(): return
	var main := await _boot(initial)
	var town := await _continue_town(main)
	if town == null: return
	var before := main.game_state().duplicate(true)
	assert_eq(before, expected_entry, "ordinary supported-rich Town entry adopts the exact public injury candidate before invitation")
	assert_eq(before["qinghe_town"]["schema_version"], 7)
	assert_eq(before[World.COMPANIONS_KEY]["lu_qing"]["assignment_id"], "")
	assert_eq(before[World.COMPANIONS_KEY]["lu_qing"]["phase"], "ready")
	assert_true(Life.resident_present(before["qinghe_town"]["life"], LU))
	assert_eq(before[World.NEXT_ATTEMPT_SEQ_KEY], initial[World.NEXT_ATTEMPT_SEQ_KEY])
	var cursors_before := _rng_cursors(main)
	var bytes_before := _slot_bytes()
	var rng_before: Variant = main.get("_world_rng")
	var journey := await _invite(main)
	if journey == null: return
	assert_eq(main.game_state(), before)
	assert_eq(main.game_state()[World.COMPANIONS_KEY], before[World.COMPANIONS_KEY])
	assert_eq(main.game_state()[World.RESIDENT_RESOURCES_KEY], before[World.RESIDENT_RESOURCES_KEY])
	assert_eq(main.game_state()["qinghe_town"]["schema_version"], 7)
	assert_eq(_slot_bytes(), bytes_before)
	assert_eq(main.get("_world_rng"), rng_before)
	assert_eq(_rng_cursors(main), cursors_before)
	assert_eq(journey.journey_context()["target_id"], SOUTH)
	assert_false((journey.get_node("%CostLabel") as Label).text.is_empty())
	await _click(main, journey.get_node("%TurnBack") as Control)
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(main.game_state(), before)
	assert_eq(main.game_state()[World.COMPANIONS_KEY], before[World.COMPANIONS_KEY], "cancel allocates no assignment or child change")
	assert_true(Life.resident_present(main.game_state()["qinghe_town"]["life"], LU))
	assert_eq(_slot_bytes(), bytes_before)
	assert_eq(main.get("_lu_departure_proposal"), {})
	assert_eq(_rng_cursors(main), cursors_before)
	# A valid but detached host cannot turn a stale proximity into a proposal.
	# The previous live Town has already been freed by the settled GUI frames.
	var stale_host := SkeletonQingheTownScreen.new()
	main.call("_on_lu_qing_departure_requested", Fixture.lu_address(before), stale_host)
	stale_host.free()
	assert_eq(main.game_state(), before)
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)


func test_fresh_town3_detached_adoption_preview_exposes_real_near_invitation_without_conflict_or_write() -> void:
	var fresh := World.new_hex_game(91)
	assert_eq(fresh["qinghe_town"]["schema_version"], 3)
	var near := _near_pose(fresh)
	assert_false(near.is_empty())
	if near.is_empty(): return
	var before := fresh.duplicate(true)
	var preview := SkeletonMain._lu_qing_adoption_preview(fresh, near)
	assert_true(preview.get("ok", false), str(preview.get("diagnostic")))
	if not preview.get("ok", false): return
	assert_eq(fresh, before)
	assert_false(fresh.has(World.COMPANIONS_KEY))
	assert_eq(fresh["wanted"], before["wanted"])
	assert_eq(fresh[World.NEXT_ATTEMPT_SEQ_KEY], before[World.NEXT_ATTEMPT_SEQ_KEY])
	assert_true(World.lu_qing_companion_facts(preview["candidate_state"]).get("eligible", false))
	var expected_entry := _expected_current_town_entry(fresh)
	if expected_entry.is_empty(): return
	var main := await _boot(fresh)
	var town := await _continue_town(main)
	if town == null: return
	# Explicit local bookmark arrangement, not claimed walking or canonical pose
	# adoption. Main reads that actual view through its ordinary facts refresh.
	assert_true(town.restore_civilian_act_bookmark(near))
	main.call("_refresh_civil_projection")
	await _frames()
	var state_before := main.game_state().duplicate(true)
	var bytes_before := _slot_bytes()
	assert_eq(state_before, expected_entry, "ordinary Main entry has already adopted the exact supported-rich Town7 source")
	assert_eq(state_before["qinghe_town"]["schema_version"], 7)
	assert_eq(state_before[World.COMPANIONS_KEY]["lu_qing"]["assignment_id"], "")
	assert_eq(state_before[World.RESIDENT_RESOURCES_KEY], expected_entry[World.RESIDENT_RESOURCES_KEY])
	var cursors_before := _rng_cursors(main)
	var button := town.get("_lu_depart") as Button
	assert_true(button.is_visible_in_tree())
	assert_false(button.disabled)
	var journey := await _invite(main)
	if journey == null: return
	assert_eq(main.game_state(), state_before)
	assert_eq(_slot_bytes(), bytes_before)
	assert_eq(_rng_cursors(main), cursors_before)
	await _click(main, journey.get_node("%TurnBack") as Control)
	assert_eq(main.game_state(), state_before, "cancel cannot publish the detached proximity preview, assignment or travel")
	assert_eq(_slot_bytes(), bytes_before)
	assert_eq(_rng_cursors(main), cursors_before)


func test_confirm_publishes_away_assignment_and_real_neighbor_trip_in_one_saved_image() -> void:
	var initial := Fixture.town5()
	if initial.is_empty(): return
	var expected_entry := _expected_current_town_entry(initial)
	if expected_entry.is_empty(): return
	var main := await _boot(initial)
	var town := await _continue_town(main)
	if town == null: return
	var before := main.game_state().duplicate(true)
	assert_eq(before, expected_entry, "departure starts from the adopted public source, not a detached Town5 fixture")
	assert_eq(before[World.COMPANIONS_KEY]["lu_qing"]["assignment_id"], "")
	var journey := await _invite(main)
	if journey == null: return
	var quote := journey.journey_context()
	assert_eq(quote["source_id"], World.WORLD_START_TILE)
	assert_eq(quote["target_id"], SOUTH)
	await _click(main, journey.get_node("%Continue") as Control)
	var departed := main.game_state()
	assert_eq(departed["player_tile"], SOUTH)
	assert_eq(departed["current_day"], int(before["current_day"]) + int(quote["days"]))
	assert_eq(departed["qinghe_town"]["schema_version"], 7)
	assert_eq(departed["companions"]["lu_qing"]["phase"], "accompanying")
	assert_eq(departed["qinghe_town"]["life"]["assignments"][LU]["presence"], "away")
	assert_false(Life.resident_present(departed["qinghe_town"]["life"], LU))
	assert_eq(departed[World.NEXT_ATTEMPT_SEQ_KEY], before[World.NEXT_ATTEMPT_SEQ_KEY], "departure does not allocate a battle")
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), departed)
	assert_eq(World.encode_rng_cursors(_rng_cursors(main)), departed[World.RNG_CURSORS_KEY], "Main adopts the actual trip cursor image")
	var bytes_before := _slot_bytes()
	var stale_host := SkeletonQingheTownScreen.new()
	main.call("_on_lu_qing_departure_requested", Fixture.lu_address(before), stale_host)
	stale_host.free()
	assert_eq(main.game_state(), departed, "repeated former-Town callback cannot allocate another assignment")
	assert_eq(_slot_bytes(), bytes_before)


func test_three_more_real_neighbor_edges_with_ordinary_food_enter_shared_explorer_and_mount_schema11() -> void:
	var initial := _provisioned_town5()
	assert_false(initial.is_empty())
	if initial.is_empty(): return
	var main := await _boot(initial)
	var room := await _route_to_room(main)
	if room == null: return
	assert_eq(World.mass_grave_companion_visit(main.game_state())["cell"], [8, 10])
	assert_eq(World.mass_grave_companion_room_actors(main.game_state()).size(), 5)
	for index in 3: _walk(main, room, [0, -1])
	assert_eq(World.mass_grave_companion_visit(main.game_state())["cell"], [8, 7])
	assert_eq(room.call("context_facts").get("actor_id"), "saber")
	var before := main.game_state().duplicate(true)
	var viewport := room.get_viewport()
	var consumed_at_exit: Array[bool] = []
	room.tree_exiting.connect(func() -> void: consumed_at_exit.append(viewport.is_input_handled()))
	var interact := InputEventKey.new()
	interact.keycode = KEY_E
	interact.physical_keycode = KEY_E
	interact.pressed = true
	viewport.push_input(interact, true)
	assert_eq(consumed_at_exit, [true], "the actual interaction consumes input before Main replaces its source screen")
	var session := main.mounted_rt_session()
	assert_not_null(session, main.mounted_rt_diagnostic())
	if session == null: return
	session.set_process(false)
	session.set_physics_process(false)
	var pending := main.game_state()
	assert_eq(pending[World.ACTIVE_BATTLE_KEY]["schema_version"], 11)
	assert_eq(pending[World.ACTIVE_BATTLE_KEY]["participant_map"], Protocol.PARTICIPANT_MAP)
	assert_eq(pending[World.NEXT_ATTEMPT_SEQ_KEY], int(before[World.NEXT_ATTEMPT_SEQ_KEY]) + 1)
	assert_eq(session.state["actors"].size(), 5)
	assert_eq(Tx.prepare(pending).get("state", {}), session.state)
	assert_eq(World.encode_rng_cursors(_rng_cursors(main)), pending[World.RNG_CURSORS_KEY],
		"the opening NPC draft checkpoint may restore a cache, but it must adopt the saved allocated cursor image")
	var frozen := Hash.of(pending)
	main.call("_on_companion_battle_requested", "saber", room)
	assert_eq(Hash.of(main.game_state()), frozen, "stale explorer cannot allocate a second pending battle")


func test_checkpoint_failure_holds_mounted_attempt_then_menu_and_cold_resume_keep_identity() -> void:
	var begun := Tx.begin(Fixture.contact_world(), "saber")
	assert_true(begun.get("ok", false), str(begun.get("diagnostic")))
	if not begun.get("ok", false): return
	var main := await _boot(begun["candidate_state"])
	await _click(main, main.current_screen().get_node("%ResumeRt") as Control)
	var session := main.mounted_rt_session()
	assert_not_null(session, main.mounted_rt_diagnostic())
	if session == null: return
	session.set_physics_process(false)
	session.set_process(false)
	var pending := main.game_state().duplicate(true)
	var bytes_before := _slot_bytes()
	var blocker := DIR.path_join("checkpoint_blocker")
	var file := FileAccess.open(blocker, FileAccess.WRITE)
	assert_not_null(file)
	if file == null: return
	file.store_string("deliberately not a save directory")
	file.close()
	main.set_save_dir(blocker)
	session.call("_request_exit")
	assert_push_error("存档路径已是文件")
	assert_eq(main.mounted_rt_session(), session)
	assert_true(session.paused)
	assert_true(session.get("_checkpoint_failed"))
	assert_eq(main.game_state(), pending)
	var failed_bytes := _slot_bytes()
	failed_bytes.erase("checkpoint_blocker")
	assert_eq(failed_bytes, bytes_before)
	main.set_save_dir(DIR)
	session.call("_request_exit")
	assert_null(main.mounted_rt_session())
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	var saved: Dictionary = SaveManager.load_latest(DIR, World.save_state_migrations())
	var active: Dictionary = saved[World.ACTIVE_BATTLE_KEY]
	assert_eq(active["battle_id"], pending[World.ACTIVE_BATTLE_KEY]["battle_id"])
	assert_true(saved[World.SETTLEMENT_RECEIPTS_KEY].is_empty())
	main.queue_free()
	await _frames()
	var cold := await _boot()
	await _click(cold, cold.current_screen().get_node("%ResumeRt") as Control)
	var resumed := cold.mounted_rt_session()
	assert_not_null(resumed, cold.mounted_rt_diagnostic())
	if resumed == null: return
	resumed.set_process(false)
	resumed.set_physics_process(false)
	assert_eq(cold.game_state()[World.ACTIVE_BATTLE_KEY]["battle_id"], active["battle_id"])
	assert_eq(cold.game_state()[World.ACTIVE_BATTLE_KEY]["checkpoint_payload"], active["checkpoint_payload"])
	assert_eq(cold.game_state()[World.RNG_CURSORS_KEY], saved[World.RNG_CURSORS_KEY])
	assert_eq(Tx.prepare(cold.game_state()).get("state", {}), resumed.state)
	var restored_cache := cold.get("_world_rng") as RngService
	if restored_cache != null:
		assert_eq(World.encode_rng_cursors(restored_cache.snapshot_cursors()), cold.game_state()[World.RNG_CURSORS_KEY])


func _command(state: Dictionary, id: String, kind: String, payload: Dictionary) -> Dictionary:
	var seq: int = int(state["actors"][id]["last_command_seq"]) + 1
	return {"schema_version": 3, "battle_id": state["battle_id"], "delivery_tick": state["combat_tick"],
		"seq": seq, "request_id": "main_lu_fixture_%s_%d" % [id, seq], "actor_id": id,
		"source": "manual" if id == "player" else "npc", "kind": kind, "payload": payload}


func _checkpoint_fixture(world: Dictionary, state: Dictionary, transcript: Dictionary) -> Dictionary:
	var captured := Codec.capture_checkpoint(state)
	assert_true(captured.get("ok", false), str(captured.get("diagnostic")))
	if not captured.get("ok", false): return {}
	var checkpoint := Tx.checkpoint(world, Codec.encode_checkpoint(captured["checkpoint"]), transcript)
	assert_true(checkpoint.get("ok", false), str(checkpoint.get("diagnostic")))
	return checkpoint.get("candidate_state", {})


func _actual_terminal_world() -> Dictionary:
	if not _terminal_fixture.is_empty(): return _terminal_fixture.duplicate(true)
	var begun := Tx.begin(Fixture.contact_world(), "saber")
	assert_true(begun.get("ok", false), str(begun.get("diagnostic")))
	if not begun.get("ok", false): return {}
	var world: Dictionary = begun["candidate_state"]
	var prepared := Tx.prepare(world)
	assert_true(prepared.get("ok", false), str(prepared.get("diagnostic")))
	if not prepared.get("ok", false): return {}
	var state: Dictionary = prepared["state"]
	var transcript: Dictionary = Codec.begin(state)["transcript"]
	var segment_steps := 0
	# No resource, deck, actor pose or terminal flag is forged. This explicitly
	# detached integration fixture uses only accepted Step + independent Tx replay.
	for index in 12000:
		if Tx.terminal_drain_diagnostic(state).is_empty():
			if segment_steps > 0: world = _checkpoint_fixture(world, state, transcript)
			_terminal_fixture = world.duplicate(true)
			return world
		var commands: Array[Dictionary] = []
		if state["phase"] == "draft":
			for id: String in state["draft_pending_actors"]:
				var offered: Array = state["actors"][id]["deck_state"]["candidates"]
				commands.append(_command(state, id, "draft_commit", {"card_instance_ids": offered.slice(0, mini(3, offered.size()))}))
		elif state["actors"]["player"]["control_mode"] != "auto":
			commands.append(_command(state, "player", "set_mode", {"mode": "auto"}))
		var result := Step.step(state, commands)
		assert_true(result.get("ok", false), str(result.get("diagnostics")))
		if not result.get("ok", false): return {}
		var recorded := Codec.append_step(transcript, state, commands, result)
		assert_true(recorded.get("ok", false), str(recorded.get("diagnostic")))
		if not recorded.get("ok", false): return {}
		transcript = recorded["transcript"]
		state = result["state"]
		segment_steps += 1
		if segment_steps >= 120:
			world = _checkpoint_fixture(world, state, transcript)
			if world.is_empty(): return {}
			transcript = Codec.begin(state)["transcript"]
			segment_steps = 0
	fail_test("the unmodified actual source fixture did not drain within its declared12000-step budget")
	return {}


func test_replayed_terminal_main_return_and_matching_duplicate_preserve_exact_rng_and_slots() -> void:
	var terminal := _actual_terminal_world()
	assert_false(terminal.is_empty())
	if terminal.is_empty(): return
	var projected := Tx.project_terminal(terminal)
	assert_true(projected.get("ok", false), str(projected.get("diagnostic")))
	if not projected.get("ok", false): return
	var main := await _boot(terminal)
	await _click(main, main.current_screen().get_node("%ResumeRt") as Control)
	var session := main.mounted_rt_session()
	assert_not_null(session, main.mounted_rt_diagnostic())
	if session == null: return
	session.set_process(false)
	session.set_physics_process(false)
	var generation := int(main.get("_rt_mount_generation"))
	var id: String = terminal[World.ACTIVE_BATTLE_KEY]["battle_id"]
	var seq: int = terminal[World.ACTIVE_BATTLE_KEY]["attempt_seq"]
	# Instantiate the prior cached cursor image before the actual terminal path.
	_rng_cursors(main)
	session.call("_request_exit")
	assert_null(main.mounted_rt_session())
	var settled := main.game_state().duplicate(true)
	assert_true(settled[World.ACTIVE_BATTLE_KEY].is_empty())
	assert_eq(settled["battles_fought"], int(terminal["battles_fought"]) + 1)
	assert_eq(settled[World.SETTLEMENT_RECEIPTS_KEY].size(), 1)
	assert_eq(settled[World.SETTLEMENT_RECEIPTS_KEY][id]["schema_version"], 10)
	var outcome: Dictionary = settled[World.SETTLEMENT_RECEIPTS_KEY][id]["receipt_payload"]["outcome"]
	if outcome["world_result"] == "escape":
		assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
		assert_eq(World.mass_grave_companion_visit(settled), {}, "escape extracts in the same settlement CAS")
	else:
		assert_eq(main.current_screen_id(), SkeletonScreen.MASS_GRAVE_COMPANION)
		var actual_visit := World.mass_grave_companion_visit(settled)
		for actor_id: String in Protocol.ACTOR_IDS:
			assert_eq(actual_visit["actors"][actor_id], {"cell": outcome["actor_endpoints"][actor_id]["cell"],
				"height": outcome["actor_endpoints"][actor_id]["height"]})
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), settled)
	assert_null(main.get("_world_rng"), "the accepted terminal image invalidates the pre-settlement cache")
	var current_rng := _rng_cursors(main)
	assert_eq(World.encode_rng_cursors(current_rng), settled[World.RNG_CURSORS_KEY])
	var bytes_before := _slot_bytes()
	# Explicit stale callback probe: a detached session cannot settle again.
	main.call("_on_mounted_rt_exit_requested", generation, session, id, seq)
	assert_eq(main.game_state(), settled)
	var duplicate: Dictionary = main.call("_settle_companion_terminal", id, seq, projected["outcome_hash"])
	assert_true(duplicate.get("ok", false), str(duplicate.get("diagnostic")))
	assert_true(duplicate.get("already_settled", false), "receipt-first matching retry is read-only before source/catalog/RNG work")
	assert_eq(_slot_bytes(), bytes_before)
	assert_eq(_rng_cursors(main), current_rng)
	main.queue_free()
	await _frames()
	var cold := await _boot()
	await _click(cold, cold.current_screen().get_node("%Continue") as Control)
	assert_null(cold.get("_world_rng"))
	duplicate = cold.call("_settle_companion_terminal", id, seq, projected["outcome_hash"])
	assert_true(duplicate.get("already_settled", false))
	assert_null(cold.get("_world_rng"), "cold receipt lookup cannot instantiate or advance a stream")
	assert_eq(_slot_bytes(), bytes_before)


func test_persistent_town12_dispatch_mounts_owned_lu_source_instead_of_old96_tuple() -> void:
	var adopted := World.plan_enable_lu_qing_companion(Fixture.town5(), Layout.life_geometry())
	assert_true(adopted.get("ok", false), str(adopted.get("diagnostic")))
	if not adopted.get("ok", false): return
	var world: Dictionary = adopted["candidate_state"]
	# Declared source-valid owned-resource precondition, not a claim of acquired
	# damage or a terminal result. No actor/receipt is fabricated to authorize it.
	var child: Dictionary = world[World.COMPANIONS_KEY].duplicate(true)
	child["lu_qing"]["hp"] = 47
	world = Reducer.apply_with_dictionary_transitions(world, [], [{"target_path": "", "key": World.COMPANIONS_KEY,
		"expected": world[World.COMPANIONS_KEY], "value": child}])
	assert_true(World.is_valid(world))
	var pose: Dictionary = world["qinghe_town"]["player_local_pose"]
	var point: Array = pose["player_position_milli"]
	@warning_ignore("integer_division")
	var cell := [int(point[0]) / 16000, int(point[1]) / 16000]
	var binding := {"schema_version": 2, "target_id": LU, "site_id": pose["site_id"],
		"floor_id": pose["floor_id"], "player_source_cell": cell}
	var begun := LocalTx.begin(world, Layout.life_geometry(), binding, pose)
	assert_true(begun.get("ok", false), str(begun.get("diagnostic")))
	if not begun.get("ok", false): return
	var active: Dictionary = begun["candidate_state"][World.ACTIVE_BATTLE_KEY]
	assert_eq(active["schema_version"], 12)
	var main := await _boot(begun["candidate_state"])
	assert_true(main.call("_is_civilian_rt_active", active))
	assert_eq(main.call("_civilian_transaction", active), LocalTx)
	await _click(main, main.current_screen().get_node("%ResumeRt") as Control)
	var session := main.mounted_rt_session()
	assert_not_null(session, main.mounted_rt_diagnostic())
	if session == null: return
	session.set_process(false)
	session.set_physics_process(false)
	assert_eq(session.get("_persistent_mode"), "local")
	assert_eq(session.get("_response_participant_map"), active["participant_map"])
	assert_eq(session.state["actors"]["resident"]["stats"]["hp"], 47)
	assert_eq(session.state["actors"]["resident"]["stats"]["hp_max"], 96)
	assert_eq(session.state["actors"]["resident"]["stats"]["qi_max"], 0)
	assert_eq(LocalTx.prepare(main.game_state(), Layout.life_geometry()).get("state", {}), session.state)
	assert_eq(main.game_state()[World.ACTIVE_BATTLE_KEY]["context_kind"], LocalProtocol.CONTEXT_KIND)


func _wounded_reentry_world() -> Dictionary:
	# Explicit source-valid initial resources, not damage, healing or escape
	# evidence. The actual public visit/follow plans still supply every pose.
	var before := Fixture.contact_world()
	assert_false(before.is_empty())
	if before.is_empty(): return {}
	var companions: Dictionary = before[World.COMPANIONS_KEY].duplicate(true)
	companions["lu_qing"]["hp"] = 47
	var candidate: Variant = Reducer.apply_with_dictionary_transitions(before, [
		WorldDelta.from_dict({"target_path": "player.stats.hp", "op": "set", "value": 73,
			"source_system": "test", "reason": "arranged_reentry_resources"}),
		WorldDelta.from_dict({"target_path": "player.current_qi", "op": "set", "value": 13,
			"source_system": "test", "reason": "arranged_reentry_resources"})], [
		{"target_path": "", "key": World.COMPANIONS_KEY, "expected": before[World.COMPANIONS_KEY], "value": companions}])
	assert_true(candidate is Dictionary and World.is_valid(candidate))
	return candidate if candidate is Dictionary and World.is_valid(candidate) else {}


func _press_actual_atlas_entry(main: SkeletonMain) -> void:
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD, "reentry starts from the real Atlas")
	var atlas := main.current_screen() as SkeletonWorldScreen
	assert_not_null(atlas, "the real Atlas screen must be mounted")
	if atlas == null: return
	await _click(main, atlas.get_node("%MapTab") as Control)
	var entry: Button = null
	for node: Node in atlas.find_children("*", "Button", true, false):
		var button := node as Button
		if button.get_meta("tile_id", "") == main.game_state()["player_tile"] \
				and button.is_visible_in_tree():
			entry = button
			break
	assert_not_null(entry, "the current-hex entry button, not the hidden legacy EncounterEntry, must exist")
	if entry == null: return
	assert_true(entry.is_visible_in_tree(), "current-hex entry must remain visible on the Map tab")
	assert_false(entry.disabled, "the current source-valid hex must permit location entry")
	# The current hex enters on one press; neighbors use a separate route quote.
	# Actual Button -> WorldMapPanel -> WorldScreen -> Main wiring is exercised.
	# This deliberate pressed emission is not a native/controller input claim.
	entry.pressed.emit()
	await _frames()

func test_atlas_real_entry_after_ordinary_companion_leave_reopens_source11_room_without_resource_reset() -> void:
	var initial := _wounded_reentry_world()
	if initial.is_empty(): return
	var main := await _boot(initial)
	await _click(main, main.current_screen().get_node("%Continue") as Control)
	assert_eq(main.current_screen_id(), SkeletonScreen.MASS_GRAVE_COMPANION)
	var room := main.current_screen()
	if room == null: return
	room.set_process(false)
	# Accepted public source edges go around the actual following Lu body to
	# the real southern exit; no actor cell or terminal outcome is overwritten.
	for direction: Array in [[1, 0], [0, 1], [0, 1], [0, 1]]:
		_walk(main, room, direction)
	assert_eq(World.mass_grave_companion_visit(main.game_state())["cell"], [9, 10])
	var before_leave := main.game_state().duplicate(true)
	await _click(main, room.get("_exit_button") as Control)
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	var departed := main.game_state().duplicate(true)
	assert_eq(World.mass_grave_companion_visit(departed), {})
	var restored_departed := departed.duplicate(true)
	restored_departed[World.MASS_GRAVE_COMPANION_VISIT_KEY] = before_leave[World.MASS_GRAVE_COMPANION_VISIT_KEY].duplicate(true)
	assert_eq(restored_departed, before_leave, "ordinary leave only clears local occupancy, never resources, inventory, counters or cursors")
	var expected := World.plan_enter_mass_grave_companion(departed, Geometry.definition())
	assert_true(expected.get("ok", false), str(expected.get("diagnostic", "")))
	if not expected.get("ok", false): return
	var cursors := _rng_cursors(main)
	await _press_actual_atlas_entry(main)
	assert_eq(main.current_screen_id(), SkeletonScreen.MASS_GRAVE_COMPANION,
		"the real Atlas entry must select the authored shared source11 environment, not the old regional map")
	assert_null(main.mounted_rt_session(), "reentry is exploration, not a free battle allocation")
	assert_eq(main.game_state(), expected["candidate_state"], "only the public new-visit plan may change the saved image")
	assert_eq(World.player_hp(main.game_state()), 73)
	assert_eq(main.game_state()["player"][World.PLAYER_CURRENT_QI_KEY], 13)
	assert_eq(main.game_state()[World.COMPANIONS_KEY]["lu_qing"]["hp"], 47)
	assert_eq(main.game_state()[World.COMPANIONS_KEY]["lu_qing"]["qi"], 0)
	assert_eq(_rng_cursors(main), cursors)
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), main.game_state())


func test_atlas_real_entry_reuses_existing_off_anchor_companion_visit_without_save_or_resource_change() -> void:
	var initial := _wounded_reentry_world()
	if initial.is_empty(): return
	var main := await _boot(initial)
	await _click(main, main.current_screen().get_node("%Continue") as Control)
	assert_eq(main.current_screen_id(), SkeletonScreen.MASS_GRAVE_COMPANION)
	var before := main.game_state().duplicate(true)
	var visit := World.mass_grave_companion_visit(before)
	assert_eq(visit["cell"], [8, 7])
	assert_ne(visit["actors"]["lu_qing"]["cell"], Geometry.definition()["actor_anchors"]["lu_qing"])
	var bytes_before := _slot_bytes()
	var cursors := _rng_cursors(main)
	# Explicit public navigation callback is a unit intent. The re-entry below
	# uses the real Atlas button/screen wiring, not a direct Main entry callback.
	main.call("_on_navigate_requested", SkeletonScreen.WORLD)
	await _frames()
	assert_eq(main.current_screen_id(), SkeletonScreen.WORLD)
	assert_eq(main.game_state(), before)
	await _press_actual_atlas_entry(main)
	assert_eq(main.current_screen_id(), SkeletonScreen.MASS_GRAVE_COMPANION)
	assert_eq(World.mass_grave_companion_visit(main.game_state()), visit,
		"saved hero and Lu cells must survive Atlas navigation instead of resetting to entry anchors")
	assert_eq(main.game_state(), before, "existing-visit reentry is read-only for all resources, inventory, clocks, counters and cursors")
	assert_eq(_slot_bytes(), bytes_before, "existing-visit reentry must not create another save generation")
	assert_eq(_rng_cursors(main), cursors)
	assert_null(main.mounted_rt_session())
