extends GutTest

## Detached host/session integration. The source duel and alley geometry are not
## approved for a production B01 route, so this test creates a synthetic C01
## two-actor spar and mounts the public pending-entry session directly.

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const BATTLE_SCENE := preload("res://labs/combat_rt_lab/presentation/battle_lab.tscn")
const RtBattleSession := preload("res://labs/combat_rt_lab/presentation/battle_session.gd")
const RtContentLoader := preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const RtSnapshotCodec := preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const CONTENT_DIRECTORY := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const TEST_SAVE_DIR := "user://test_rt_b05_cold_remount_integration"


func before_each() -> void:
	_wipe_saves()


func after_each() -> void:
	await get_tree().process_frame
	_wipe_saves()


func test_cold_pending_session_retries_failed_host_checkpoint_and_remounts_latest() -> void:
	var warm := _boot()
	var begun := _begin_detached_spar(warm)
	if begun.is_empty():
		return
	var opening: Dictionary = begun["active_battle"]
	var opening_payload := String(opening["checkpoint_payload"])
	var battle_id := String(opening["battle_id"])
	var world_hash := SkeletonGameState.rt_battle_world_revision_hash(warm.game_state())
	var saved_opening := _save_bytes()
	var rng_before: Dictionary = warm.game_state()[SkeletonGameState.RNG_CURSORS_KEY].duplicate(true)

	var cold := _boot()
	cold.call("_on_continue_requested")
	assert_push_error("实时切磋尚有待结算战斗")
	assert_eq(cold.current_screen_id(), SkeletonScreen.MENU)
	assert_eq(cold.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY], opening)
	var entry: Dictionary = cold.call("_rt_sparring_pending_entry_context")
	assert_true(bool(entry.get("ok", false)), String(entry.get("diagnostic", "")))
	if not bool(entry.get("ok", false)):
		return
	var context: Dictionary = entry["context"]
	assert_eq(String(context["checkpoint"]), opening_payload)
	assert_eq(String(context["battle_id"]), battle_id)
	assert_true(bool(RtBattleSession.validate_pending_entry_context(context).get("ok", false)))
	assert_eq(_save_bytes(), saved_opening, "cold context construction does not rewrite the slot")

	# The mounted session's opening opponent policy is a real reducer step. Make
	# its first Main-bound checkpoint write fail while retaining the old slot.
	var blocker := TEST_SAVE_DIR.path_join("slot_path_blocker")
	var blocker_file := FileAccess.open(blocker, FileAccess.WRITE)
	assert_not_null(blocker_file)
	if blocker_file == null:
		return
	blocker_file.store_string("not a directory")
	blocker_file.close()
	cold.set_save_dir(blocker)
	var mounted := _mount(context, cold)
	await get_tree().process_frame
	assert_push_error("存档路径已是文件")
	var session: Node = mounted["session"]
	assert_true(bool(session.get("_checkpoint_failed")),
		"the session holds its unsaved canonical state after the host write fails")
	assert_true(bool(session.get("paused")))
	var failed_state: Dictionary = (session.get("state") as Dictionary).duplicate(true)
	assert_false(failed_state.is_empty())
	assert_eq(String(failed_state.get("battle_id", "")), battle_id)
	assert_ne(StateHash.of(failed_state), StateHash.of(
		RtSnapshotCodec.inspect_checkpoint(opening_payload).get("state", {})),
		"the opponent draft made a meaningful reducer transition before failure")
	assert_eq(_save_bytes(), saved_opening)
	assert_eq(cold.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY], opening)
	assert_eq(cold.game_state()[SkeletonGameState.RNG_CURSORS_KEY], rng_before)

	cold.set_save_dir(TEST_SAVE_DIR)
	session.call("_toggle_pause")
	assert_false(bool(session.get("_checkpoint_failed")),
		"the same session retries its preserved replay segment")
	assert_false(bool(session.get("paused")))
	assert_eq(session.get("state"), failed_state)
	var committed: Dictionary = cold.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY]
	assert_eq(int(committed["checkpoint_seq"]), 1)
	assert_eq(String(committed["battle_id"]), battle_id)
	assert_eq(SkeletonGameState.rt_battle_world_revision_hash(cold.game_state()), world_hash)
	assert_eq(cold.game_state()[SkeletonGameState.RNG_CURSORS_KEY], rng_before)
	var checked: Dictionary = RtSnapshotCodec.inspect_checkpoint(String(committed["checkpoint_payload"]))
	assert_true(bool(checked.get("ok", false)))
	if bool(checked.get("ok", false)):
		assert_eq(checked["state"], failed_state,
			"Main saves the session's reducer-owned checkpoint, not an alternate state")
	var committed_bytes := _save_bytes()
	assert_true(bool(session.call("_request_checkpoint")),
		"identical session retry is accepted through Main's locked latest-slot check")
	assert_eq(_save_bytes(), committed_bytes, "identical retry does not rotate or rewrite the save")
	assert_eq(int(cold.game_state()[SkeletonGameState.ACTIVE_BATTLE_KEY]["checkpoint_seq"]), 1)

	var colder := _boot()
	colder.call("_on_continue_requested")
	assert_push_error("实时切磋尚有待结算战斗")
	assert_eq(colder.current_screen_id(), SkeletonScreen.MENU)
	var next_entry: Dictionary = colder.call("_rt_sparring_pending_entry_context")
	assert_true(bool(next_entry.get("ok", false)))
	if not bool(next_entry.get("ok", false)):
		return
	assert_eq(next_entry["context"]["checkpoint"], committed["checkpoint_payload"],
		"another cold host exposes the latest saved checkpoint")
	var remounted := _mount(next_entry["context"], colder)
	await get_tree().process_frame
	var resumed: Node = remounted["session"]
	assert_eq(resumed.get("state"), failed_state)
	assert_false(bool(resumed.get("_checkpoint_failed")))
	assert_eq(_save_bytes(), committed_bytes,
		"remounting a current checkpoint is an idempotent no-write acknowledgement")
	assert_eq(colder.game_state()[SkeletonGameState.RNG_CURSORS_KEY], rng_before)


func test_cold_remount_refuses_content_pin_and_schema_two_without_rewriting_world() -> void:
	var warm := _boot()
	var begun := _begin_detached_spar(warm)
	if begun.is_empty():
		return
	var cold := _boot()
	cold.call("_on_continue_requested")
	assert_push_error("实时切磋尚有待结算战斗")
	var entry: Dictionary = cold.call("_rt_sparring_pending_entry_context")
	assert_true(bool(entry.get("ok", false)))
	if not bool(entry.get("ok", false)):
		return
	var state_before := cold.game_state().duplicate(true)
	var bytes_before := _save_bytes()
	var bad_context: Dictionary = entry["context"].duplicate(true)
	bad_context["content_hash"] = "0".repeat(64)
	var refused := _mount(bad_context, cold)
	await get_tree().process_frame
	var invalid_session: Node = refused["session"]
	assert_true((invalid_session.get("state") as Dictionary).is_empty(),
		"a valid-looking but wrong content hash cannot restore a pending session")
	assert_true((invalid_session.get("status_label") as Label).text.contains("PENDING ENTRY INVALID"))
	assert_eq(cold.game_state(), state_before)
	assert_eq(_save_bytes(), bytes_before)

	var old: Dictionary = state_before.duplicate(true)
	(old[SkeletonGameState.ACTIVE_BATTLE_KEY] as Dictionary)["schema_version"] = 2
	assert_true(SkeletonGameState.is_valid(old), "older pending attempts remain loadable")
	assert_true(SaveManager.save(TEST_SAVE_DIR, old))
	var old_bytes := _save_bytes()
	var older := _boot()
	older.call("_on_continue_requested")
	assert_push_error("实时切磋尚有待结算战斗")
	assert_eq(older.current_screen_id(), SkeletonScreen.MENU)
	assert_eq(older.game_state(), old)
	var old_entry: Dictionary = older.call("_rt_sparring_pending_entry_context")
	assert_false(bool(old_entry.get("ok", true)),
		"schema-2 pending data loads but has no authorized session lineage")
	assert_true(String(old_entry.get("diagnostic", "")).contains("legacy pending battle"))
	assert_eq(_save_bytes(), old_bytes)
	assert_eq(older.game_state()[SkeletonGameState.RNG_CURSORS_KEY],
		state_before[SkeletonGameState.RNG_CURSORS_KEY])


func _boot() -> SkeletonMain:
	var main: SkeletonMain = MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	main.set_run_seed(SkeletonGameState.BASE_SEED)
	add_child_autofree(main)
	return main


func _begin_detached_spar(main: SkeletonMain) -> Dictionary:
	main.call("_on_new_game_requested")
	var world: Dictionary = main.game_state()
	(world["player"]["stats"] as Dictionary)["inner"] = 10
	(world["player"] as Dictionary)[SkeletonGameState.PLAYER_CURRENT_QI_KEY] = 10
	assert_true(SkeletonGameState.is_valid(world))
	assert_true(SaveManager.save(TEST_SAVE_DIR, world))
	var content_value: Variant = RtContentLoader.load_directory(CONTENT_DIRECTORY)
	assert_typeof(content_value, TYPE_DICTIONARY)
	if typeof(content_value) != TYPE_DICTIONARY:
		return {}
	var content: Dictionary = content_value
	var source: RtScenarioDef = content["scenarios"][SCENARIO_ID]
	var scenario: Dictionary = source.to_dict()
	var player: Dictionary = {}
	var rival: Dictionary = {}
	for unit: Dictionary in scenario["units"]:
		if String(unit["unit_id"]) == "hero":
			player = unit.duplicate(true)
		elif String(unit["unit_id"]) == "blade":
			rival = unit.duplicate(true)
	assert_false(player.is_empty())
	assert_false(rival.is_empty())
	if player.is_empty() or rival.is_empty():
		return {}
	player["unit_id"] = "world_player"
	rival["unit_id"] = "world_rival"
	var world_player: Dictionary = world["player"]
	var world_stats: Dictionary = world_player["stats"]
	var player_stats: Dictionary = player["stats"]
	player_stats["hp"] = int(world_stats["hp"])
	player_stats["hp_max"] = int(world_player[SkeletonGameState.PLAYER_HP_MAX_KEY])
	player_stats["qi"] = int(world_player[SkeletonGameState.PLAYER_CURRENT_QI_KEY])
	player_stats["qi_max"] = int(world_stats["inner"])
	scenario["units"] = [player, rival]
	var ruleset: RtRulesetDef = content["rulesets"][source.ruleset_id]
	var request := {
		"source_world_hash": StateHash.of(main.call("_rt_sparring_transaction_base")),
		"encounter_id": SkeletonGameState.RT_SPARRING_ENCOUNTER_ID,
		"participant_map": {"world_player": "player", "world_rival": "npc.qinghe.rival"},
		"player_actor_id": "world_player",
		"mapping_version": 30,
		"ruleset_id": source.ruleset_id,
		"ruleset_version": ruleset.version,
		"content_hash": content["content_hash"],
		"content_directory": CONTENT_DIRECTORY,
		"scenario_id": source.id,
		"setup_snapshot": {"scenario": scenario,
			"player_loadout_id": String(world_player["loadout_id"]),
			"mapping_version": 30},
		"return_context": {"screen_id": SkeletonScreen.WORLD,
			"tile_id": SkeletonGameState.WORLD_START_TILE},
	}
	var plan: Dictionary = main.call("_plan_rt_sparring_attempt", request)
	assert_true(bool(plan.get("ok", false)), String(plan.get("diagnostic", "")))
	if not bool(plan.get("ok", false)):
		return {}
	var begun: Dictionary = main.call("_commit_rt_sparring_pending", plan)
	assert_true(bool(begun.get("ok", false)), String(begun.get("diagnostic", "")))
	return begun if bool(begun.get("ok", false)) else {}


func _mount(context: Dictionary, main: SkeletonMain) -> Dictionary:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(1280, 720)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var session: Node = BATTLE_SCENE.instantiate()
	session.set_process(false)
	session.set_physics_process(false)
	session.call("configure_pending_entry", context,
		main.call("_rt_sparring_checkpoint_sink", String(context["battle_id"])))
	viewport.add_child(session)
	return {"viewport": viewport, "session": session}


func _save_bytes() -> PackedByteArray:
	return FileAccess.get_file_as_bytes(TEST_SAVE_DIR.path_join("save.json"))


func _wipe_saves() -> void:
	var absolute := ProjectSettings.globalize_path(TEST_SAVE_DIR)
	if not DirAccess.dir_exists_absolute(absolute):
		return
	var directory := DirAccess.open(absolute)
	if directory == null:
		return
	for name in directory.get_files():
		directory.remove(name)
	DirAccess.remove_absolute(absolute)
