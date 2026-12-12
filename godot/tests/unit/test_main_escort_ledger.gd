extends GutTest
## Synthetic host integration, not native input or a physical-controller test.
## The only arranged fact is the starting world tile; all indoor motion uses
## Main's integer deadline and owning World plans on the authored geometry.
const MAIN = preload("res://labs/skeleton_lab/main.tscn")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Geometry = preload("res://labs/skeleton_lab/locations/escort_ledger_geometry.gd")
const Gear = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const Tx = preload("res://game/battle/escort_ledger_transaction.gd")
const Hash = preload("res://core/state_hash.gd")
const DIR := "user://test_main_escort_ledger"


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


func _world() -> Dictionary:
	var rich := World.plan_upgrade_rich_build(World.new_game(91), Gear.load_v2())
	assert_true(rich.get("ok", false), str(rich.get("diagnostic")))
	if not rich.get("ok", false): return {}
	var world: Dictionary = Reducer.apply(rich["candidate_state"], [WorldDelta.from_dict({
		"target_path": "player_tile", "op": "set", "value": Geometry.TILE_ID,
		"source_system": "test", "reason": "arranged_ledger_courtyard_tile"})])
	assert_true(World.is_valid(world))
	return world


func _boot(seed_world: Dictionary = {}) -> SkeletonMain:
	if not seed_world.is_empty(): assert_true(SaveManager.save(DIR, seed_world))
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var main := MAIN.instantiate() as SkeletonMain
	main.set_save_dir(DIR)
	main.set_physics_process(false)
	viewport.add_child(main)
	return main


func _courtyard(main: SkeletonMain, near_door: bool) -> SkeletonEncounterTileScreen:
	var context := SkeletonMain.encounter_context(main.game_state())
	assert_false(context.is_empty())
	if context.is_empty(): return null
	var template: Dictionary = context["template"]
	var origin: Array = template["district_origin"]
	var pose := Vector2(float(origin[0]), float(origin[1])) + SkeletonEncounterTileScreen.ESCORT_LEDGER_DOOR_LOCAL + Vector2(0, 24)
	if not near_door:
		var spawn: Array = template["player_spawn"]
		pose = Vector2(float(origin[0]) + float(spawn[0]), float(origin[1]) + float(spawn[1]))
	# Public presentation bookmark only. This unit setup does not claim that a
	# human physically walked the courtyard; Main still verifies current source.
	context["player_position"] = [pose.x, pose.y]
	context["local_area_id"] = "exterior"
	assert_true(main.goto(SkeletonScreen.ENCOUNTER, context))
	var screen := main.current_screen() as SkeletonEncounterTileScreen
	assert_not_null(screen)
	if screen != null: screen.set_process(false)
	return screen


func _enter(main: SkeletonMain) -> SkeletonScreen:
	var screen := _courtyard(main, true)
	if screen == null: return null
	assert_true(screen.escort_ledger_entry_available(), "actual door bookmark is walkable and within its real interaction radius")
	screen.escort_ledger_enter_requested.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.ESCORT_LEDGER)
	var room := main.current_screen()
	if room != null: room.set_process(false)
	return room


func _walk_edge(main: SkeletonMain, room: SkeletonScreen, direction: Vector2i) -> void:
	var world := main.game_state()
	var probe := World.probe_escort_ledger_step(world, [direction.x, direction.y], Geometry.definition())
	assert_true(probe.get("ok", false), str(probe.get("diagnostic")))
	if not probe.get("ok", false): return
	room.emit_signal("step_requested", direction)
	for tick: int in range(int(probe["duration_ticks"])): main.call("_advance_ledger_step")
	assert_eq(World.escort_ledger_visit(main.game_state())["cell"], probe["to_cell"])


func test_real_courtyard_door_far_current_and_stale_intents_use_source_proximity_only() -> void:
	var main := _boot(_world())
	main.call("_on_continue_requested")
	var far := _courtyard(main, false)
	if far == null: return
	assert_false(far.escort_ledger_entry_available())
	var before := Hash.of(main.game_state())
	far.escort_ledger_enter_requested.emit()
	assert_eq(Hash.of(main.game_state()), before)
	assert_eq(main.current_screen_id(), SkeletonScreen.ENCOUNTER)
	var near := _courtyard(main, true)
	if near == null: return
	assert_true(near.escort_ledger_entry_available())
	main.call("_on_ledger_enter_requested", far)
	assert_eq(Hash.of(main.game_state()), before, "old screen cannot turn its former proximity into a current intent")
	near.escort_ledger_enter_requested.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.ESCORT_LEDGER)
	assert_eq(World.escort_ledger_visit(main.game_state())["cell"], [11, 16])
	assert_eq(main.game_state()[World.RNG_CURSORS_KEY], SaveManager.load_latest(DIR, World.save_state_migrations())[World.RNG_CURSORS_KEY])
	assert_true(main.game_state()[World.ACTIVE_BATTLE_KEY].is_empty())


func test_main_fixed_tick_completion_ignores_view_alpha_and_cold_continue_restores_last_completed_anchor() -> void:
	var main := _boot(_world())
	main.call("_on_continue_requested")
	var room := _enter(main)
	if room == null: return
	var before := main.game_state().duplicate(true)
	var probe := World.probe_escort_ledger_step(before, [1, 0], Geometry.definition())
	assert_true(probe["ok"])
	room.emit_signal("step_requested", Vector2i.RIGHT)
	room.call("set_step_progress", 1.0)
	assert_eq(main.game_state(), before, "view interpolation cannot complete a saved edge")
	room.emit_signal("menu_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.ESCORT_LEDGER, "mid-edge menu is held")
	for tick: int in range(int(probe["duration_ticks"]) - 1): main.call("_advance_ledger_step")
	assert_eq(main.game_state(), before)
	main.call("_advance_ledger_step")
	var saved := main.game_state().duplicate(true)
	assert_eq(World.escort_ledger_visit(saved)["cell"], [12, 16])
	assert_eq(World.escort_ledger_visit(saved)["step_ticks"], probe["duration_ticks"])
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), saved)
	room.emit_signal("menu_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	main.queue_free()
	await get_tree().process_frame
	var cold := _boot()
	cold.call("_on_continue_requested")
	assert_eq(cold.current_screen_id(), SkeletonScreen.ESCORT_LEDGER)
	assert_eq(World.escort_ledger_visit(cold.game_state()), World.escort_ledger_visit(saved))
	assert_eq(cold.current_screen().call("configuration_result"), {"ok": true, "diagnostic": ""})
	assert_null(cold.mounted_rt_session())


func test_stale_completed_edge_disk_cas_preserves_actual_world_and_old_saved_anchor() -> void:
	var main := _boot(_world())
	main.call("_on_continue_requested")
	var room := _enter(main)
	if room == null: return
	var before := main.game_state().duplicate(true)
	var probe := World.probe_escort_ledger_step(before, [1, 0], Geometry.definition())
	room.emit_signal("step_requested", Vector2i.RIGHT)
	var winner := before.duplicate(true)
	winner["battles_fought"] += 1 # Explicit competing-writer unit fixture only.
	assert_true(World.is_valid(winner))
	assert_true(SaveManager.save(DIR, winner))
	for tick: int in range(int(probe["duration_ticks"])): main.call("_advance_ledger_step")
	assert_push_error("latest committed state changed")
	assert_eq(main.game_state(), before)
	assert_eq(SaveManager.load_latest(DIR, World.save_state_migrations()), winner)
	assert_eq(World.escort_ledger_visit(main.game_state())["cell"], [11, 16])
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	assert_null(main.mounted_rt_session())


func test_actual_approach_mounts_new_source_then_menu_and_cold_resume_keep_attempt_payload_and_rng() -> void:
	var main := _boot(_world())
	main.call("_on_continue_requested")
	var room := _enter(main)
	if room == null: return
	_walk_edge(main, room, Vector2i.RIGHT)
	for count: int in range(6): _walk_edge(main, room, Vector2i.UP)
	var before := main.game_state().duplicate(true)
	assert_eq(World.escort_ledger_visit(before)["cell"], [12, 10])
	var context: Dictionary = room.call("context_facts")
	assert_eq(context.get("kind"), "battle")
	assert_eq(context.get("actor_id"), "saber")
	var input_viewport := room.get_viewport()
	var handled_at_exit: Array[bool] = []
	room.tree_exiting.connect(func() -> void: handled_at_exit.append(input_viewport.is_input_handled()))
	var interact := InputEventKey.new()
	interact.physical_keycode = KEY_E
	interact.pressed = true
	input_viewport.push_input(interact, true)
	assert_eq(handled_at_exit, [true], "ordinary interaction is consumed before Main synchronously replaces the explorer")
	var session := main.mounted_rt_session()
	assert_not_null(session, str(main.mounted_rt_diagnostic()))
	if session == null: return
	session.set_physics_process(false)
	var pending := main.game_state().duplicate(true)
	assert_eq(pending[World.ACTIVE_BATTLE_KEY]["schema_version"], 10)
	assert_eq(pending[World.ACTIVE_BATTLE_KEY]["source_admission_id"], "escort_ledger_source_v1")
	assert_eq(pending[World.NEXT_ATTEMPT_SEQ_KEY], before[World.NEXT_ATTEMPT_SEQ_KEY] + 1)
	assert_eq(pending["wanted"], before["wanted"])
	assert_eq(pending[World.SETTLEMENT_RECEIPTS_KEY], before[World.SETTLEMENT_RECEIPTS_KEY])
	session.call("_request_exit")
	assert_null(main.mounted_rt_session())
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	var saved: Dictionary = SaveManager.load_latest(DIR, World.save_state_migrations())
	var active: Dictionary = saved[World.ACTIVE_BATTLE_KEY]
	assert_eq(active["battle_id"], pending[World.ACTIVE_BATTLE_KEY]["battle_id"])
	assert_eq(saved["battles_fought"], before["battles_fought"])
	main.queue_free()
	await get_tree().process_frame
	var cold := _boot()
	cold.call("_on_resume_rt_requested")
	var resumed := cold.mounted_rt_session()
	assert_not_null(resumed, str(cold.mounted_rt_diagnostic()))
	if resumed == null: return
	resumed.set_physics_process(false)
	assert_eq(cold.game_state()[World.ACTIVE_BATTLE_KEY]["battle_id"], active["battle_id"])
	assert_eq(cold.game_state()[World.ACTIVE_BATTLE_KEY]["checkpoint_payload"], active["checkpoint_payload"])
	assert_eq(cold.game_state()[World.RNG_CURSORS_KEY], saved[World.RNG_CURSORS_KEY])
	assert_eq(Tx.prepare(cold.game_state())["state"], resumed.state)
	assert_eq(resumed.state["actors"].keys().size(), 3)
