extends GutTest
## Main/source/screen/reducer/SaveManager component evidence. Initial field
## location and approach poses are explicit fixtures, not a claimed journey.
## Bamboo crossings use Main's fixed visit step with held ordinary input; Fields
## retains its swept local movement. Both deliver the real connected intent;
## no mocked commit, proposed destination, landing or RNG result authorizes it.

const MAIN := preload("res://labs/skeleton_lab/main.tscn")
const World := preload("res://labs/skeleton_lab/game_state.gd")
const Catalog := preload("res://labs/skeleton_lab/encounter_tile_catalog.gd")
const Layout := preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const Field := preload("res://game/world/bamboo_field_source.gd")
const Visit := preload("res://game/world/bamboo_field_visit.gd")
const BambooProtocol := preload("res://game/battle/bamboo_battle_protocol.gd")
const BambooTx := preload("res://game/battle/bamboo_transaction.gd")
const DIR := "user://test_main_adjacent_field_edges"
const BAMBOO := "tile.qinghe.bamboo_road"
const FIELDS := "tile.qinghe.eastern_fields"
const EAST := "edge.qinghe.bamboo_road.east_fields"
const WEST := "edge.qinghe.eastern_fields.west_bamboo"
var _roots: Array[SubViewport] = []


func before_each() -> void:
	_clean(ProjectSettings.globalize_path(DIR))


func after_each() -> void:
	for action: StringName in [&"ui_left", &"ui_right", &"ui_up", &"ui_down"]:
		Input.action_release(action)
	for root: SubViewport in _roots:
		if is_instance_valid(root): root.queue_free()
	_roots.clear()
	for index in 3: await get_tree().process_frame
	_clean(ProjectSettings.globalize_path(DIR))


func _clean(target: String) -> void:
	var expected := ProjectSettings.globalize_path(DIR)
	if target != expected and not target.begins_with(expected + "/") and not target.begins_with(expected + "\\"):
		fail_test("refusing to remove anything outside this isolated suite directory")
		return
	var directory := DirAccess.open(target)
	if directory == null: return
	for name: String in directory.get_files(): directory.remove(name)
	for name: String in directory.get_directories(): _clean(target.path_join(name))
	DirAccess.remove_absolute(target)


func _field_fixture(tile_id: String = BAMBOO, seed: int = 91, guaranteed_event: bool = false) -> Dictionary:
	var state := World.new_hex_game(seed)
	# These initial hazard endpoints isolate no-event/event host routing. The
	# real authored identities, encounter tables, topology and local geometry
	# remain intact. This never modifies a live or already saved world.
	for id: String in [BAMBOO, FIELDS]:
		state["world"]["tiles"][id]["bandit_activity"] = 10000 if guaranteed_event else 0
	var placed: Variant = Reducer.apply(state, [WorldDelta.from_dict({
		"target_path": "player_tile", "op": "set", "value": tile_id,
		"source_system": "test.adjacent_edge.initial_location", "reason": "explicit_initial_field_fixture"})])
	assert_true(placed is Dictionary and World.is_valid(placed))
	return placed if placed is Dictionary else {}


func _boot(state: Dictionary = {}) -> SkeletonMain:
	if not state.is_empty(): assert_true(SaveManager.save(DIR, state))
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	_roots.append(viewport)
	var main := MAIN.instantiate() as SkeletonMain
	main.set_save_dir(DIR)
	viewport.add_child(main)
	main.set_physics_process(false)
	main.call("_on_continue_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	if main.current_screen() is SkeletonEncounterTileScreen:
		main.current_screen().set_process(false)
	return main


func _disk() -> Dictionary:
	var saved: Variant = SaveManager.load_latest(DIR, World.save_state_migrations())
	assert_true(saved is Dictionary)
	return saved if saved is Dictionary else {}


func _slot_bytes() -> PackedByteArray:
	return FileAccess.get_file_as_bytes(DIR.path_join("save.json"))


func _port(screen: SkeletonEncounterTileScreen, port_id: String) -> Dictionary:
	var port := Catalog.edge_port_for(screen.encounter_template(), port_id)
	assert_false(port.is_empty(), "the actual live source owns this paired port")
	return port


func _vector(value: Array) -> Vector2:
	return Vector2(float(value[0]), float(value[1]))


func _normal(port: Dictionary) -> Vector2:
	return Vector2.RIGHT if String(port["edge"]) == "east" else Vector2.LEFT


func _arrange_approach(main: SkeletonMain, port_id: String, at_edge := false) -> SkeletonEncounterTileScreen:
	var current := main.current_screen() as SkeletonEncounterTileScreen
	var port := _port(current, port_id)
	if port.is_empty(): return null
	var position := _vector(port["edge_position"] if at_edge else port["entry_position"])
	if current.bamboo_owned_exterior():
		# Explicit source-valid approach fixture, not a claimed walk from spawn.
		# World's reducer plan and Main's actual save owner adopt the visit; the
		# projected screen is never used as a writer for the modern source.
		var context := Field.compile()
		var visit := World.bamboo_field_visit(main.game_state())
		visit["player_body_subpx"] = [roundi(position.x * 1000.0), roundi(position.y * 1000.0)]
		assert_true(Visit.validate_snapshot(context, visit))
		var planned := World.plan_set_bamboo_field_visit(main.game_state(), context, visit)
		assert_true(planned.get("ok", false), str(planned.get("diagnostic")))
		if not planned.get("ok", false): return null
		main.set("_bamboo_live_visit", visit.duplicate(true))
		var saved: bool = main.call("_commit_ordinary", planned["candidate_state"])
		assert_true(saved, "actual source fixture must pass the disk CAS before movement")
		if not saved: return null
	else:
		# Eastern retains its existing transient local pose consumer.
		main.set("_encounter_position", position)
	main.call("_goto_encounter")
	var screen := main.current_screen() as SkeletonEncounterTileScreen
	assert_not_null(screen)
	if screen != null: screen.set_process(false)
	return screen


func _cross(main: SkeletonMain, screen: SkeletonEncounterTileScreen, port_id: String) -> void:
	var port := _port(screen, port_id)
	if port.is_empty(): return
	if not screen.bamboo_owned_exterior():
		var to_edge := _vector(port["edge_position"]) - screen.player_position()
		screen.try_move(to_edge + _normal(port) * 4.0)
		return
	# Exercise the actual field fixed-step owner and ordinary held input. The
	# civil minute scheduler is deliberately not called here: clock phase below
	# is an explicit fixture for the synchronous handoff/hold component checks.
	for release_action: StringName in [&"ui_left", &"ui_right", &"ui_up", &"ui_down"]: Input.action_release(release_action)
	if screen.edge_transition_snapshot()["movement_rearm"]:
		main.call("_advance_bamboo_step") # Observe a genuine released-input tick.
	var action: StringName = &"ui_right" if _normal(port).x > 0.0 else &"ui_left"
	Input.action_press(action)
	var attempted := false
	for _tick in 128:
		main.call("_advance_bamboo_step")
		if main.current_screen() != screen:
			attempted = true
			break
		var snapshot := screen.edge_transition_snapshot()
		if snapshot["pending"] or snapshot["movement_rearm"]:
			attempted = true
			break
	Input.action_release(action)
	assert_true(attempted, "bounded actual source steps must reach one outward boundary request")


func _edge_expected(before: Dictionary, to_id: String, release_required := false) -> Dictionary:
	var departure := before.duplicate(true)
	if before["player_tile"] == BAMBOO:
		# Independently compute accepted source ticks through the ordinary lane.
		# The host persists this live visit in the same travel CAS.
		var context := Field.compile()
		var visit := World.bamboo_field_visit(before)
		if release_required:
			var released := Visit.step(context, visit, {"move": [0, 0], "run": false})
			assert_true(released.get("ok", false), str(released.get("diagnostic")))
			if not released.get("ok", false): return {}
			visit = released["visit"]
		var reached := false
		for _tick in 128:
			var stepped := Visit.step(context, visit, {"move": [1, 0], "run": false})
			assert_true(stepped.get("ok", false), str(stepped.get("diagnostic")))
			if not stepped.get("ok", false): return {}
			visit = stepped["visit"]
			if visit["player_body_subpx"][0] == context.player_body_bounds_subpx()[2]:
				reached = true
				break
		assert_true(reached)
		var adopted := World.plan_set_bamboo_field_visit(before, context, visit)
		assert_true(adopted.get("ok", false), str(adopted.get("diagnostic")))
		if not adopted.get("ok", false): return {}
		departure = adopted["candidate_state"]
	var rng := RngService.new(World.run_seed(departure))
	rng.restore_cursors(World.decode_rng_cursors(departure[World.RNG_CURSORS_KEY]))
	var moved := World.cross_local_edge(departure, to_id, rng, Layout.life_geometry())
	var candidate: Dictionary = moved["state"].duplicate(true)
	candidate[World.RNG_CURSORS_KEY] = World.encode_rng_cursors(rng.snapshot_cursors())
	return {"state": candidate, "encounter": moved["encounter"]}


func _assert_retained(main: SkeletonMain, screen: SkeletonEncounterTileScreen,
		before: Dictionary, bytes: PackedByteArray, pose: Vector2, rng: RngService,
		cursors: Dictionary) -> void:
	assert_eq(main.game_state(), before, "a denied crossing publishes no world/resource/cursor fragment")
	assert_eq(_slot_bytes(), bytes, "the disk winner remains byte exact")
	assert_eq(main.current_screen(), screen)
	assert_eq(screen.player_position(), pose, "denial cannot adopt the reciprocal landing")
	assert_eq(main.get("_world_rng"), rng)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_false(screen.edge_transition_snapshot()["pending"])
	assert_eq(String(main.get("_encounter_arrival_port_id")), "")


func test_real_source_crossing_commits_once_and_enters_the_reciprocal_edge() -> void:
	var main := _boot(_field_fixture())
	var source := _arrange_approach(main, EAST)
	if source == null: return
	var before := main.game_state().duplicate(true)
	var expected := _edge_expected(before, FIELDS, source.edge_transition_snapshot()["movement_rearm"])
	assert_eq(expected["encounter"], "", "declared hazard-zero fixture has no ordinary arrival event")
	main.set("_civil_tick_phase", 17)
	_cross(main, source, EAST)
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER, "physical adjacency never mounts Journey")
	assert_eq(main.game_state(), expected["state"])
	assert_eq(_disk(), expected["state"], "the complete travel image is durable before the receiver appears")
	assert_eq(int(main.get("_civil_tick_phase")), 17, "handoff itself preserves the elapsed exploration fraction")
	assert_eq(main.game_state()["current_day"], before["current_day"])
	assert_eq(main.game_state()[World.SATIETY_KEY], before[World.SATIETY_KEY])
	assert_eq(main.game_state()[World.QINGHE_TOWN_KEY], before[World.QINGHE_TOWN_KEY])
	var target := main.current_screen() as SkeletonEncounterTileScreen
	assert_ne(target, source)
	target.set_process(false)
	var entry := _port(target, WEST)
	if entry.is_empty(): return
	assert_eq(target.player_position(), _vector(entry["entry_position"]))
	assert_eq(target.edge_transition_snapshot()["arrival_port_id"], WEST)
	assert_true(target.edge_transition_snapshot()["movement_rearm"])
	assert_true(main.call("_adjacent_edge_clock_held"))
	main.call("_physics_process", 0.0)
	assert_eq(int(main.get("_civil_tick_phase")), 17, "the real fade pause retains the exploration fraction")
	target.set_readiness_overlay_open(true)
	assert_false(main.call("_adjacent_edge_clock_held"), "an ordinary modal is not a clock-carry transition")
	main.call("_physics_process", 0.0)
	assert_eq(int(main.get("_civil_tick_phase")), 0, "the existing ordinary pause still discards clock debt")
	target.set_readiness_overlay_open(false)
	target.set_process(false)
	assert_eq(String(main.get("_encounter_arrival_port_id")), "", "landing ID is consumed only by actual receiver")
	var committed := main.game_state().duplicate(true)
	var bytes := _slot_bytes()
	# Old detached callbacks, including a forged direct call with the retired
	# instance, cannot allocate another trip or consume a stream.
	source.adjacent_edge_requested.emit(EAST)
	main.call("_on_adjacent_edge_requested", EAST, source)
	assert_eq(main.game_state(), committed)
	assert_eq(_slot_bytes(), bytes)
	target.call("_process", 1.0) # Only completes the fade; the modal cancelled input carry.
	assert_true(target.edge_transition_snapshot()["movement_rearm"],
		"an interrupted arrival still requires the next ordinary released-input frame")
	target.call("_process", 1.0 / 60.0)
	assert_false(target.edge_transition_snapshot()["movement_rearm"],
		"the ordinary frame observes released direction before another physical crossing")
	_cross(main, target, WEST)
	assert_eq(String(main.game_state()["player_tile"]), BAMBOO)
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	var returned := main.current_screen() as SkeletonEncounterTileScreen
	returned.set_process(false)
	var returned_port := _port(returned, EAST)
	if returned_port.is_empty(): return # _port already records the actual assertion failure.
	assert_eq(returned.player_position(), _vector(returned_port["entry_position"]))
	assert_eq(_disk(), main.game_state())


func test_forged_center_unknown_port_and_stale_geometry_do_not_write() -> void:
	var main := _boot(_field_fixture())
	var screen := main.current_screen() as SkeletonEncounterTileScreen
	var before := main.game_state().duplicate(true)
	var bytes := _slot_bytes()
	var pose := screen.player_position()
	var rng := main.call("_get_world_rng") as RngService
	var cursors := rng.snapshot_cursors().duplicate(true)
	screen.adjacent_edge_requested.emit(EAST)
	screen.adjacent_edge_requested.emit("edge.forged.anywhere")
	_assert_retained(main, screen, before, bytes, pose, rng, cursors)
	screen = _arrange_approach(main, EAST, true)
	if screen == null: return
	before = main.game_state().duplicate(true)
	bytes = _slot_bytes()
	pose = screen.player_position()
	# Deliberately corrupt only the displayed source, then forge its local latch
	# as well. Main must still rederive real geometry rather than trust either.
	var bad := screen.encounter_template()
	bad["world_size"] = [9999, 9999]
	screen.set("_template", bad)
	screen.set("_edge_pending_id", EAST)
	screen.adjacent_edge_requested.emit(EAST)
	_assert_retained(main, screen, before, bytes, pose, rng, cursors)


func test_hidden_modal_unfocused_and_replayed_source_intents_are_inert() -> void:
	var main := _boot(_field_fixture())
	var screen := _arrange_approach(main, EAST, true)
	if screen == null: return
	var before := main.game_state().duplicate(true)
	var bytes := _slot_bytes()
	var rng := main.call("_get_world_rng") as RngService
	var cursors := rng.snapshot_cursors().duplicate(true)
	var pose := screen.player_position()
	# Each guard sees a source-valid boundary and an explicit adversarial latch;
	# neither an absent latch nor a center pose can make the guard pass vacuously.
	screen.hide()
	screen.set("_edge_pending_id", EAST)
	screen.adjacent_edge_requested.emit(EAST)
	screen.show()
	screen.set_readiness_overlay_open(true)
	screen.set("_edge_pending_id", EAST)
	screen.adjacent_edge_requested.emit(EAST)
	screen.set_readiness_overlay_open(false)
	screen.set_process(false)
	screen.notification(NOTIFICATION_APPLICATION_FOCUS_OUT)
	screen.set("_edge_pending_id", EAST)
	screen.adjacent_edge_requested.emit(EAST)
	screen.notification(NOTIFICATION_APPLICATION_FOCUS_IN)
	screen.set_civil_time_hold(true)
	screen.set("_edge_pending_id", EAST)
	screen.adjacent_edge_requested.emit(EAST)
	screen.set_civil_time_hold(false)
	_assert_retained(main, screen, before, bytes, pose, rng, cursors)


func test_a_freed_pending_field_source_neither_holds_clock_nor_commits_its_stale_port() -> void:
	var main := _boot(_field_fixture())
	var screen := _arrange_approach(main, EAST)
	if screen == null: return
	var handler := Callable(main, "_on_adjacent_edge_requested").bind(screen)
	assert_true(screen.adjacent_edge_requested.is_connected(handler))
	if not screen.adjacent_edge_requested.is_connected(handler): return
	# Explicitly delay host delivery so the real owned source can produce its
	# pending port before its lifecycle ends. No world transaction is mocked.
	screen.adjacent_edge_requested.disconnect(handler)
	var requests: Array[String] = []
	screen.adjacent_edge_requested.connect(func(port_id: String) -> void: requests.append(port_id))
	var before := main.game_state().duplicate(true)
	var bytes := _slot_bytes()
	var rng := main.call("_get_world_rng") as RngService
	var cursors := rng.snapshot_cursors().duplicate(true)
	_cross(main, screen, EAST)
	assert_eq(requests, [EAST], "actual source movement creates exactly one pending port intent")
	assert_true(screen.edge_transition_snapshot()["pending"])
	main.set("_civil_tick_phase", 59)
	main.call("_physics_process", 1.0 / 60.0)
	assert_true(main.call("_adjacent_edge_clock_held"), "a live genuine transition may hold its existing fraction")
	assert_eq(main.civil_clock_snapshot()["phase"], 59)
	screen.queue_free()
	# The genuine, now queued source cannot commit a delayed delivery.
	main.call("_on_adjacent_edge_requested", EAST, screen)
	main.call("_physics_process", 1.0 / 60.0)
	assert_false(main.call("_adjacent_edge_clock_held"))
	assert_eq(main.civil_clock_snapshot()["phase"], 0)
	await get_tree().process_frame
	assert_false(is_instance_valid(screen), "exercise the actual freed current reference")
	main.set("_civil_tick_phase", 59)
	for ignored in 120:
		main.call("_physics_process", 1.0 / 60.0)
	assert_true(main.civil_clock_snapshot()["paused"])
	assert_false(main.call("_adjacent_edge_clock_held"))
	assert_eq(main.civil_clock_snapshot()["phase"], 0)
	# Once the source is gone, an ID without its actual emitter cannot retry it.
	main.call("_on_adjacent_edge_requested", EAST, null)
	assert_eq(main.game_state(), before)
	assert_eq(_slot_bytes(), bytes)
	assert_eq(_disk(), before)
	assert_same(main.get("_world_rng"), rng)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(String(main.get("_encounter_arrival_port_id")), "")


func test_real_tmp_write_failure_retains_source_pose_state_rng_and_phase() -> void:
	var main := _boot(_field_fixture())
	var screen := _arrange_approach(main, EAST, true)
	if screen == null: return
	var before := main.game_state().duplicate(true)
	var bytes := _slot_bytes()
	var pose := screen.player_position()
	var rng := main.call("_get_world_rng") as RngService
	var cursors := rng.snapshot_cursors().duplicate(true)
	var blocker := ProjectSettings.globalize_path(DIR.path_join(SaveManager.TMP_NAME))
	assert_eq(DirAccess.make_dir_absolute(blocker), OK)
	main.set("_civil_tick_phase", 29)
	_cross(main, screen, EAST)
	assert_push_error("无法打开写")
	_assert_retained(main, screen, before, bytes, pose, rng, cursors)
	assert_eq(int(main.get("_civil_tick_phase")), 29)
	assert_true(screen.edge_transition_snapshot()["movement_rearm"])
	assert_eq(DirAccess.remove_absolute(blocker), OK)
	# A genuine release permits a fresh physical attempt; repeating the old
	# emitted ID alone cannot retry the losing write.
	screen.adjacent_edge_requested.emit(EAST)
	_assert_retained(main, screen, before, bytes, pose, rng, cursors)
	_cross(main, screen, EAST) # Helper first supplies the actual released-input tick.
	assert_eq(String(main.game_state()["player_tile"]), FIELDS)
	assert_eq(_disk(), main.game_state())


func test_competing_disk_winner_prevents_landing_and_preserves_losing_rng() -> void:
	var main := _boot(_field_fixture())
	var screen := _arrange_approach(main, EAST, true)
	if screen == null: return
	var before := main.game_state().duplicate(true)
	var pose := screen.player_position()
	var rng := main.call("_get_world_rng") as RngService
	var cursors := rng.snapshot_cursors().duplicate(true)
	var winner: Variant = Reducer.apply(before, [WorldDelta.from_dict({
		"target_path": World.COIN_KEY, "op": "add", "value": 1,
		"source_system": "test.adjacent_edge.competing_writer", "reason": "actual_disk_CAS_race"})])
	assert_true(winner is Dictionary and World.is_valid(winner))
	assert_true(SaveManager.save(DIR, winner))
	var bytes := _slot_bytes()
	_cross(main, screen, EAST)
	assert_push_error("latest committed state changed")
	_assert_retained(main, screen, before, bytes, pose, rng, cursors)
	assert_eq(_disk(), winner, "losing Main never replaces the actual external disk winner")


func test_cold_continue_retains_eastern_transient_pose_semantics() -> void:
	var main := _boot(_field_fixture())
	var source := _arrange_approach(main, EAST)
	if source == null: return
	_cross(main, source, EAST)
	var before := main.game_state().duplicate(true)
	var target := main.current_screen() as SkeletonEncounterTileScreen
	target.set_process(false)
	var landing := target.player_position()
	var cold := _boot()
	var resumed := cold.current_screen() as SkeletonEncounterTileScreen
	assert_eq(cold.game_state(), before)
	assert_eq(_disk(), before)
	assert_eq(resumed.edge_transition_snapshot()["arrival_port_id"], "")
	var template := resumed.encounter_template()
	assert_eq(resumed.player_position(), _vector(template["district_origin"]) + _vector(template["player_spawn"]))
	assert_ne(resumed.player_position(), landing, "existing transient field pose semantics remain explicit")


func test_cold_continue_restores_the_accepted_bamboo_visit_after_a_real_reciprocal_entry() -> void:
	var main := _boot(_field_fixture(FIELDS))
	var source := _arrange_approach(main, WEST)
	if source == null: return
	_cross(main, source, WEST)
	assert_eq(main.game_state()["player_tile"], BAMBOO)
	var target := main.current_screen() as SkeletonEncounterTileScreen
	assert_not_null(target)
	if target == null: return
	target.set_process(false)
	target.call("_process", 1.0) # Complete only the actual arrival presentation.
	# The arrival's held-input rearm must observe release before ordinary motion.
	main.call("_advance_bamboo_step")
	var entry := World.bamboo_field_visit(main.game_state())
	assert_eq(entry["player_body_subpx"], Field.compile().entry_body_subpx("east"))
	Input.action_press(&"ui_left")
	for _tick in 7: main.call("_advance_bamboo_step")
	Input.action_release(&"ui_left")
	var accepted: Dictionary = main.get("_bamboo_live_visit").duplicate(true)
	assert_true(Visit.validate_snapshot(Field.compile(), accepted))
	assert_ne(accepted["player_body_subpx"], entry["player_body_subpx"],
		"accepted source input, rather than a view pose, moved away from the reciprocal entry")
	main.call("_open_menu") # Actual menu barrier persists the accepted visit.
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	var saved := main.game_state().duplicate(true)
	assert_eq(World.bamboo_field_visit(saved), accepted)
	assert_eq(_disk(), saved)
	var cold := _boot()
	var resumed := cold.current_screen() as SkeletonEncounterTileScreen
	assert_not_null(resumed)
	if resumed == null: return
	assert_true(resumed.bamboo_owned_exterior())
	assert_eq(cold.game_state(), saved)
	assert_eq(_disk(), saved)
	assert_eq(cold.get("_bamboo_live_visit"), accepted)
	assert_eq(resumed.player_position(), _vector(accepted["player_body_subpx"]) / 1000.0)
	assert_eq(resumed.edge_transition_snapshot()["arrival_port_id"], "",
		"cold continuation restores the durable visit without replaying an arrival")


func test_a_stale_landing_owned_by_another_map_cannot_enter_the_receiver() -> void:
	var main := _boot(_field_fixture(FIELDS))
	var before := main.game_state().duplicate(true)
	var bytes := _slot_bytes()
	main.set("_encounter_arrival_port_id", EAST) # Deliberate stale local host data.
	main.call("_goto_encounter")
	var screen := main.current_screen() as SkeletonEncounterTileScreen
	screen.set_process(false)
	assert_eq(screen.edge_transition_snapshot()["arrival_port_id"], "")
	assert_eq(String(main.get("_encounter_arrival_port_id")), "")
	assert_eq(main.game_state(), before)
	assert_eq(_slot_bytes(), bytes)


func test_arrival_event_commits_a_source_bound_realtime_attempt_after_the_travel_CAS() -> void:
	# Authored Fields has no encounter table; enter actual Bamboo to exercise its
	# real nonempty table. A hazard endpoint never creates encounter content.
	var main := _boot(_field_fixture(FIELDS, 91, true))
	var source := _arrange_approach(main, WEST)
	if source == null: return
	var before := main.game_state().duplicate(true)
	var expected := _edge_expected(before, BAMBOO)
	assert_eq(expected["encounter"], BambooProtocol.TRIGGER_ID,
		"the actual Bamboo table selects the admitted source trigger")
	_cross(main, source, WEST)
	assert_eq(String(main.game_state()["player_tile"]), BAMBOO)
	assert_eq(main.game_state()["current_day"], before["current_day"])
	assert_eq(main.current_screen_id(), SkeletonMain.RT_PENDING_SCREEN_ID,
		String(main.get("_rt_mounted_diagnostic")))
	var session := main.mounted_rt_session()
	assert_not_null(session, String(main.get("_rt_mounted_diagnostic")))
	if session == null: return
	session.set_physics_process(false)
	var pending := main.game_state()
	var active: Dictionary = pending[World.ACTIVE_BATTLE_KEY]
	assert_eq(active["schema_version"], BambooProtocol.ACTIVE_SCHEMA_VERSION)
	assert_eq(active["source_admission_id"], BambooProtocol.SOURCE_ADMISSION_ID)
	assert_eq(active["trigger_id"], BambooProtocol.TRIGGER_ID)
	assert_eq(active["scenario_id"], BambooProtocol.SCENARIO_ID)
	assert_eq(pending["battles_fought"], before["battles_fought"],
		"mounting an uncompleted realtime attempt does not settle a legacy report")
	assert_eq(pending["record"], before["record"])
	assert_eq(pending["player"]["stats"]["hp"], before["player"]["stats"]["hp"])
	assert_eq(pending["player"][World.PLAYER_CURRENT_QI_KEY], before["player"][World.PLAYER_CURRENT_QI_KEY])
	var visit := World.bamboo_field_visit(pending)
	assert_true(Visit.validate_snapshot(Field.compile(), visit))
	assert_eq(visit["player_body_subpx"], Field.compile().entry_body_subpx("east"))
	assert_eq(active["setup_snapshot"]["visit_before"], visit)
	assert_eq(active["return_context"]["player_body_subpx"], visit["player_body_subpx"])
	var prepared := BambooTx.prepare(pending)
	assert_true(prepared.get("ok", false), str(prepared.get("diagnostic")))
	if prepared.get("ok", false): assert_eq(session.state, prepared["state"])
	assert_eq(_disk(), pending,
		"travel, source entry and the pending attempt are durable before the actual session appears")
