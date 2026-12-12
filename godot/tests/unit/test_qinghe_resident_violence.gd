extends GutTest

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const CivilRules := preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const CivilCatalog := preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const CivilProjection := preload("res://labs/skeleton_lab/presentation/qinghe_life_projection.gd")
const TARGET := SkeletonMain.QINGHE_RESIDENT_TARGET_ID
const ENVIRONMENT := SkeletonMain.QINGHE_RESIDENT_ENVIRONMENT
const SHEN := SkeletonMain.QINGHE_RESIDENT_SHEN_ID
const TEST_SAVE_DIR := "user://test_qinghe_resident_violence_saves"


func before_each() -> void:
	_wipe_test_saves()


func after_each() -> void:
	await get_tree().process_frame
	_wipe_test_saves()


func _wipe_test_saves() -> void:
	var absolute := ProjectSettings.globalize_path(TEST_SAVE_DIR)
	if not DirAccess.dir_exists_absolute(absolute):
		return
	var directory := DirAccess.open(absolute)
	if directory == null:
		return
	for file_name in directory.get_files():
		directory.remove(file_name)
	for directory_name in directory.get_directories():
		var nested := DirAccess.open(absolute.path_join(directory_name))
		if nested != null:
			for file_name in nested.get_files():
				nested.remove(file_name)
		DirAccess.remove_absolute(absolute.path_join(directory_name))
	DirAccess.remove_absolute(absolute)


func _boot() -> SkeletonMain:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	main.set_run_seed(SkeletonGameState.BASE_SEED)
	add_child_autofree(main)
	# These are transaction/UI fixtures, not a live exploration-clock test.
	# Freeze only this Main; the authored civil planner advances the setup below.
	main.set_physics_process(false)
	return main


## Retained legacy A19 DTO/seed/confirmation/report consumers and V1 medicine/
## equipment use their actual historical owner. Continue explicitly expands
## population; it never strips a rich world or substitutes a rich ACT source.
func _boot_historical_resident_town() -> SkeletonMain:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	var expanded: Variant = SkeletonGameState.plan_qinghe_hex_expansion(state)
	assert_true(expanded is Dictionary)
	if not expanded is Dictionary:
		return null
	state = expanded["candidate_state"]
	var civil := SkeletonGameState.plan_upgrade_civil_life(state)
	assert_true(civil["ok"], str(civil.get("diagnostic", "")))
	if not civil["ok"]:
		return null
	state = civil["candidate_state"]
	assert_true(LtInventory.is_valid(state[SkeletonGameState.INVENTORY_KEY]))
	assert_false(state.has(SkeletonGameState.MARTIAL_BUILD_KEY))
	assert_eq(state["world"]["tiles"].size(), 19)
	assert_true(CivilProjection.enabled(state))
	assert_true(SkeletonGameState.is_valid(state))
	var saved := SaveManager.save(TEST_SAVE_DIR, state)
	assert_true(saved)
	if not saved:
		return null
	# Keep the first durable image genuinely Town2/four-life; ordinary Continue
	# owns the separate population adoption while the InventoryV1 owner stays exact.
	assert_eq(state[SkeletonGameState.QINGHE_TOWN_KEY]["schema_version"], SkeletonGameState.QINGHE_CIVIL_SCHEMA_VERSION)
	assert_eq(state[SkeletonGameState.QINGHE_TOWN_KEY]["life"]["schema_version"], 1)
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()), state)
	var input_image := var_to_bytes(state)
	var save_before_plan := _save_bytes()
	var roster_plan := SkeletonGameState.plan_expand_civil_roster(state, QingheTownLayout.life_geometry())
	assert_true(roster_plan.get("ok", false), roster_plan.get("diagnostic", ""))
	assert_eq(var_to_bytes(state), input_image, "the population plan cannot mutate its historical input")
	assert_eq(_save_bytes(), save_before_plan, "read-only planning cannot publish the upgrade")
	if not roster_plan.get("ok", false): return null
	assert_false(roster_plan.get("already_upgraded", true))
	assert_eq(roster_plan["pre_state_hash"], StateHash.of(state))
	assert_true(roster_plan.get("candidate_state") is Dictionary)
	if not roster_plan.get("candidate_state") is Dictionary: return null
	var expected: Dictionary = roster_plan["candidate_state"]
	assert_true(SkeletonGameState.is_valid(expected))
	assert_eq(expected[SkeletonGameState.QINGHE_TOWN_KEY]["schema_version"], SkeletonGameState.QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION)
	var old_life: Dictionary = state[SkeletonGameState.QINGHE_TOWN_KEY]["life"]
	var expanded_life: Dictionary = expected[SkeletonGameState.QINGHE_TOWN_KEY]["life"]
	assert_eq(expanded_life["schema_version"], 2)
	assert_eq(expanded_life["residents"].size(), 8)
	assert_eq(var_to_bytes(expanded_life["residents"].slice(0, 4)), var_to_bytes(old_life["residents"]))
	assert_eq(var_to_bytes(expanded_life["kitchen"]), var_to_bytes(old_life["kitchen"]))
	assert_eq(expanded_life["minute_of_day"], old_life["minute_of_day"])
	var unchanged := expected.duplicate(true)
	unchanged[SkeletonGameState.QINGHE_TOWN_KEY] = state[SkeletonGameState.QINGHE_TOWN_KEY].duplicate(true)
	assert_eq(unchanged, state, "only the explicit population child changes in the complete candidate")
	assert_true(LtInventory.is_valid(expected[SkeletonGameState.INVENTORY_KEY]))
	assert_false(expected.has(SkeletonGameState.MARTIAL_BUILD_KEY))
	var main := _boot()
	var continue_button := main.current_screen().get_node("%Continue") as Button
	assert_false(continue_button.disabled, "the real historical save enables Continue")
	continue_button.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(main.game_state(), expected, "Continue commits population adoption with the historical owner intact")
	assert_eq(main._peek_save(), expected)
	assert_eq(SaveManager.load_latest(TEST_SAVE_DIR, SkeletonGameState.save_state_migrations()), expected)
	assert_eq(var_to_bytes(state), input_image)
	assert_true(LtInventory.is_valid(main.game_state()[SkeletonGameState.INVENTORY_KEY]))
	assert_false(main.game_state().has(SkeletonGameState.MARTIAL_BUILD_KEY))
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_true(_arrange_joint_tea_attendance(main), "both old tea source anchors require real same-day attendance")
	assert_same(main.current_screen(), town, "time publication refreshes the current Town in place")
	return main


## This setup starts from real fresh child2 homes. It grants no NPC pose, stock,
## needs, player funds or clock value, and is not a native locomotion claim.
func _arrange_joint_tea_attendance(main: SkeletonMain) -> bool:
	var before: Dictionary = main.game_state().duplicate(true)
	if not CivilProjection.enabled(before):
		return false
	var initial_life: Dictionary = before[SkeletonGameState.QINGHE_TOWN_KEY]["life"]
	assert_eq(int(initial_life["minute_of_day"]), 480)
	for profile: Dictionary in CivilCatalog.profiles():
		var home: Dictionary = CivilCatalog.anchor(String(profile["home_anchor"]))
		var npc: Dictionary = CivilProjection.npc(before, String(profile["id"]))
		assert_eq(npc["site_id"], home["site_id"])
		assert_eq(npc["floor_id"], home["floor_id"])
		assert_eq(npc["cell"], Vector2i(int(home["cell"][0]), int(home["cell"][1])))
	var geometry: Dictionary = QingheTownLayout.life_geometry()
	var source: CivilCatalog.SourceContext = CivilRules.compile_source(geometry)
	if source == null or not CivilRules.validate_compiled_source(initial_life, source):
		return false
	var save_before: PackedByteArray = _save_bytes()
	var preview: Dictionary = initial_life.duplicate(true)
	var remaining_grain: int = int(before["world"]["tiles"][SkeletonGameState.WORLD_START_TILE]["resource_pools"]["grain"])
	var elapsed: int = -1
	# Stop before midnight. Every minute uses the actual finite source grain.
	for minutes: int in range(1, 1440 - int(initial_life["minute_of_day"])):
		var next_minute: int = int(preview["minute_of_day"]) + 1
		var advanced: Dictionary = CivilRules.advance_minute_compiled(preview,
			int(before["current_day"]), next_minute, source, remaining_grain)
		if not bool(advanced.get("ok", false)):
			return false
		var consumed: int = int(advanced["grain_consumed"])
		if consumed < 0 or consumed > remaining_grain:
			return false
		remaining_grain -= consumed
		preview = advanced["life"]
		if _both_at_tea_work(preview):
			elapsed = minutes
			break
	assert_eq(main.game_state(), before, "the detached preview cannot move live residents")
	assert_eq(_save_bytes(), save_before)
	if elapsed < 0:
		return false
	var working_rng := main.call("_working_world_rng") as RngService
	var rng_before: Dictionary = working_rng.snapshot_cursors()
	var plan: Dictionary = SkeletonGameState.plan_advance_civil_time(before, elapsed, geometry, working_rng)
	if not bool(plan.get("ok", false)):
		return false
	var candidate: Dictionary = plan["candidate_state"]
	assert_eq(candidate[SkeletonGameState.QINGHE_TOWN_KEY]["life"], preview)
	assert_eq(candidate["world"]["tiles"][SkeletonGameState.WORLD_START_TILE]["resource_pools"]["grain"], remaining_grain)
	assert_eq(candidate["current_day"], before["current_day"])
	assert_eq(candidate[SkeletonGameState.RNG_CURSORS_KEY], before[SkeletonGameState.RNG_CURSORS_KEY])
	assert_eq(working_rng.snapshot_cursors(), rng_before)
	var untouched: Dictionary = candidate.duplicate(true)
	untouched[SkeletonGameState.QINGHE_TOWN_KEY] = before[SkeletonGameState.QINGHE_TOWN_KEY].duplicate(true)
	untouched["world"]["tiles"][SkeletonGameState.WORLD_START_TILE]["resource_pools"]["grain"] = before["world"]["tiles"][SkeletonGameState.WORLD_START_TILE]["resource_pools"]["grain"]
	assert_eq(untouched, before, "setup changes only real elapsed life and its finite kitchen debit")
	if not bool(main.call("_commit_civil_plan", plan)):
		return false
	assert_eq(main.game_state(), candidate)
	assert_eq(main._peek_save(), candidate, "Main's actual CAS must durably publish the whole plan once")
	assert_null(main.get("_world_rng"), "same-day setup draws no host stream")
	for target_id: String in [TARGET, SHEN]:
		assert_true(CivilProjection.at_legacy_anchor(main.game_state(), target_id))
	return true


func _both_at_tea_work(life: Dictionary) -> bool:
	for target_id: String in [TARGET, SHEN]:
		var profile: Dictionary = CivilCatalog.profile(target_id)
		var work: Dictionary = CivilCatalog.anchor(String(profile["work_anchor"]))
		var found := false
		for resident: Dictionary in life["residents"]:
			if resident["id"] == target_id and resident["site_id"] == work["site_id"] \
					and resident["floor_id"] == work["floor_id"] and resident["cell"] == work["cell"]:
				found = true
		if not found:
			return false
	return true


func _stand_with_a_he(town: SkeletonQingheTownScreen) -> void:
	var a_he := QingheTownLayout.npc(SkeletonMain.QINGHE_RESIDENT_TARGET_ID)
	assert_false(a_he.is_empty())
	town.call("_enter_building", QingheTownLayout.building(QingheTownLayout.EAST_TEAHOUSE_ID))
	town.set("_player", QingheTownLayout.npc_position(a_he))
	town.call("_sync_location_projection")
	town.call("_update_actions")


func _save_bytes(dir_path: String = TEST_SAVE_DIR) -> PackedByteArray:
	return FileAccess.get_file_as_bytes(ProjectSettings.globalize_path(
		dir_path.path_join("save.json")))


func _await_visible_violent_warning(town: SkeletonQingheTownScreen) -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	var label := town.get("_detail_text") as Label
	var scroll := label.get_parent() as ScrollContainer
	assert_true(label.is_visible_in_tree(), "second explicit click follows visible warning layout")
	assert_true(scroll.get_global_rect().encloses(label.get_global_rect()),
		"the complete named warning fits its actual scroll viewport")


func _locality(visible := true, focused := true, in_range := true,
		reachable := true) -> Dictionary:
	var target_cell := Vector2i(49, 10)
	var target_position := QingheTownLayout.cell_center(target_cell)
	return {
		"target_id": SkeletonMain.QINGHE_RESIDENT_TARGET_ID,
		"site": QingheTownLayout.EAST_TEAHOUSE_ID,
		"floor": QingheTownLayout.FLOOR_1,
		"visible": visible,
		"same_floor": true,
		"focused": focused,
		"in_range": in_range,
		"reachable": reachable,
		"player_position": target_position,
		"target_position": target_position,
		"player_cell": target_cell,
		"target_cell": target_cell,
	}


func _transaction_fixture(target_id: String = TARGET, supplied_state: Dictionary = {}) -> Dictionary:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	if not supplied_state.is_empty():
		state = supplied_state.duplicate(true)
	var projection := SkeletonMain.qinghe_resident_violent_target_projection(
		state, _resident_locality(target_id), target_id, ENVIRONMENT)
	var items := SkeletonGameState.load_item_defs()
	var defs := SkeletonGameState.load_crime_defs()
	var setup := SkeletonMain.qinghe_resident_battle_setup(state, items, target_id, ENVIRONMENT)
	assert_not_null(setup)
	var ctx := SkeletonMain.battle_context(setup, SkeletonGameState.next_seed(state),
		SkeletonMain.BATTLE_ROLE_QINGHE_RESIDENT_VIOLENCE, SkeletonScreen.TOWN)
	var plan: Variant = SkeletonMain._plan_qinghe_resident_violence(
		state, projection, ctx, defs, items, target_id, ENVIRONMENT)
	assert_true(plan is Dictionary)
	return {"state": state, "projection": projection, "items": items,
		"defs": defs, "setup": setup, "ctx": ctx, "plan": plan}


func _stand_with_resident(town: SkeletonQingheTownScreen, target_id: String) -> void:
	var actor := QingheTownLayout.npc(target_id)
	assert_false(actor.is_empty())
	if String(town.get("_site_id")) != QingheTownLayout.EAST_TEAHOUSE_ID:
		town.call("_enter_building", QingheTownLayout.building(QingheTownLayout.EAST_TEAHOUSE_ID))
	town.set("_player", QingheTownLayout.npc_position(actor))
	town.call("_sync_location_projection")
	town.call("_update_actions")
	assert_eq(String(town.get("_near_actor_id")), target_id)


func _resident_locality(target_id: String) -> Dictionary:
	var locality := _locality()
	var actor := QingheTownLayout.npc(target_id)
	locality["target_id"] = target_id
	locality["player_position"] = QingheTownLayout.npc_position(actor)
	locality["target_position"] = locality["player_position"]
	locality["player_cell"] = actor["cell"]
	locality["target_cell"] = actor["cell"]
	return locality


func _reject_old_binding_without_side_effects(main: SkeletonMain, town: SkeletonQingheTownScreen,
		target_id: String, binding: String) -> void:
	var state_before := main.game_state().duplicate(true)
	var bytes_before := _save_bytes()
	var receipt_before: Dictionary = (town.get("_violent_receipt") as Dictionary).duplicate(true)
	var rng := main.call("_get_world_rng") as RngService
	var cursors_before := rng.snapshot_cursors()
	var screen_before := main.current_screen()
	main._on_qinghe_resident_violent_requested(target_id, binding)
	assert_push_error("mapping/binding/presence rejected")
	assert_same(main.current_screen(), screen_before, "stale signal does not enter/resolve battle")
	assert_eq(main.game_state(), state_before)
	assert_eq(_save_bytes(), bytes_before)
	assert_eq(rng.snapshot_cursors(), cursors_before)
	assert_eq(town.get("_violent_receipt"), receipt_before)
	assert_false(bool(main.get("_qinghe_resident_violence_pending")))
	assert_true((main.get("_qinghe_resident_violence_receipt") as Dictionary).is_empty())


func _assert_direct_intent_rejected(main: SkeletonMain, town: SkeletonQingheTownScreen,
		target_id: String, binding: String, error_fragment: String) -> void:
	var state_before := main.game_state().duplicate(true)
	var state_hash_before := StateHash.of(state_before)
	var bytes_before := _save_bytes()
	var screen_before := main.current_screen()
	var local_receipt: Dictionary = (town.get("_violent_receipt") as Dictionary).duplicate(true)
	var receipt_before: Dictionary = (
		main.get("_qinghe_resident_violence_receipt") as Dictionary).duplicate(true)
	var world_rng_before: Variant = main.get("_world_rng")
	main._on_qinghe_resident_violent_requested(target_id, binding)
	assert_push_error(error_fragment)
	assert_same(main.current_screen(), screen_before)
	assert_eq(main.game_state(), state_before)
	assert_eq(StateHash.of(main.game_state()), state_hash_before)
	assert_eq(_save_bytes(), bytes_before)
	assert_eq(SkeletonGameState.next_seed(main.game_state()), SkeletonGameState.next_seed(state_before))
	assert_eq(main.game_state()["wanted"]["crimes"], state_before["wanted"]["crimes"])
	assert_eq(town.get("_violent_receipt"), local_receipt)
	assert_eq(main.get("_qinghe_resident_violence_receipt"), receipt_before)
	assert_same(main.get("_world_rng"), world_rng_before)
	assert_false(bool(main.get("_qinghe_resident_violence_pending")))
	assert_false(bool(town.get("_violent_pending")))
	assert_true(String(town.get("_violent_armed_binding")).is_empty())


func _dispatch_e(town: SkeletonQingheTownScreen) -> void:
	var press := InputEventKey.new()
	press.keycode = KEY_E
	press.pressed = true
	town.get_viewport().push_input(press, true)
	var release := InputEventKey.new()
	release.keycode = KEY_E
	release.pressed = false
	town.get_viewport().push_input(release, true)


func test_production_parsers_lock_a_he_encounter_arena_and_basic_attack_loadout() -> void:
	var encounter := EncounterSetup.from_json_string(FileAccess.get_file_as_string(
		SkeletonMain.QINGHE_RESIDENT_ENCOUNTER_PATH))
	assert_not_null(encounter)
	assert_eq(encounter.id, SkeletonMain.QINGHE_RESIDENT_ENCOUNTER)
	assert_eq(encounter.topology_id, SkeletonMain.QINGHE_RESIDENT_TOPOLOGY)
	assert_eq(encounter.units.size(), 2)
	var enemy: Dictionary = encounter.units[1]
	assert_eq(enemy["id"], "a_he")
	assert_eq(enemy["side"], "enemy")
	assert_eq(enemy["zone"], "teahouse_east")
	assert_eq(enemy["cell"], [4, 2])
	assert_eq(enemy["qi_regen"], 0)
	assert_eq((enemy["character"] as Dictionary)["id"], SkeletonMain.QINGHE_RESIDENT_TARGET_ID)
	assert_eq((enemy["character"] as Dictionary)["stats"], {
		"hp": 72, "stamina": 0, "inner": 0, "attack": 7, "defense": 4,
		"speed": 10, "evasion": 4})

	var arena := BattleAssembler.load_arena(SkeletonMain.QINGHE_RESIDENT_TOPOLOGY)
	assert_not_null(arena)
	assert_eq(arena.schema_version, TacticalMapSpec.SCHEMA_VERSION)
	var expected_arena := TacticalMapSpec.from_dict(
		QingheTownLayout.east_teahouse_floor_1_arena_projection())
	assert_not_null(expected_arena)
	assert_eq(arena.to_dict(), expected_arena.to_dict())
	assert_eq((arena.contact_edges[0] as Dictionary)["portals"], [
		{"a_cell": [0, 2], "b_cell": [4, 2]}])
	assert_eq((arena.deployment_bands[0] as Dictionary)["boundary"], "west")
	assert_eq((arena.deployment_bands[1] as Dictionary)["boundary"], "east")
	assert_true(arena.obstacles.any(func(obstacle: Dictionary) -> bool:
		return obstacle["key"] == "teahouse_partition_upper" \
			and obstacle["use_kind"] == "chokepoint"))

	var libs := BattleAssembler.load_libs()
	var loadout: Variant = (libs["loadouts"] as Dictionary).get(
		SkeletonMain.QINGHE_RESIDENT_TARGET_ID, null)
	assert_not_null(loadout)
	assert_eq((loadout as Object).call("to_dict"), {
		"schema_version": 1, "character_id": SkeletonMain.QINGHE_RESIDENT_TARGET_ID,
		"grade": "normal", "stance": "kill", "passive_id": "",
		"lightness_id": "", "slots": []})
	assert_true(SkeletonMain._qinghe_resident_content_valid(TARGET, ENVIRONMENT))


func test_spatial_report_deploys_opposite_ends_paths_through_partition_and_fights() -> void:
	var fixture := _transaction_fixture()
	var setup: EncounterSetup = fixture["setup"]
	var ctx: Dictionary = fixture["ctx"]
	var report: Dictionary = ctx["report"]
	assert_eq(report["schema_version"], BattleSim.SPATIAL_REPORT_SCHEMA_VERSION)
	assert_eq(report["encounter_id"], SkeletonMain.QINGHE_RESIDENT_ENCOUNTER)
	assert_eq(report["topology_id"], SkeletonMain.QINGHE_RESIDENT_TOPOLOGY)
	assert_false(report.has("error"))
	var arena := BattleAssembler.load_arena(setup.topology_id)
	var report_before := StateHash.of(report)
	var replay: Variant = SkeletonBattleReplay.project(report, arena)
	assert_true(replay is Dictionary)
	assert_eq(StateHash.of(report), report_before, "projection must not mutate the immutable report")
	var kinds: Array[String] = []
	for beat_v in (replay as Dictionary)["beats"]:
		kinds.append(String((beat_v as Dictionary)["kind"]))
	for required in ["deploy", "path", "move_cue", "contact", "technique"]:
		assert_true(kinds.has(required), "real spatial report contains %s" % required)
	var casualties: Dictionary = (report["outcome"] as Dictionary)["casualties"]
	assert_true((casualties["enemy"] as Array).has("a_he"), "the conservative A He fight reaches a real defeat")


func test_only_live_focused_reachable_a_he_gets_exact_allowed_dto() -> void:
	var main := _boot_historical_resident_town()
	if main == null:
		return
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_true(town.violent_target_dto().is_empty(), "exterior presentation actors are not targets")
	_stand_with_a_he(town)
	var locality := town.violent_locality(SkeletonMain.QINGHE_RESIDENT_TARGET_ID)
	assert_true(SkeletonMain._valid_qinghe_resident_locality(locality, TARGET, ENVIRONMENT))
	var dto := town.violent_target_dto()
	assert_eq(dto.keys(), Array(QingheTownLayout.VIOLENT_TARGET_DTO_KEYS))
	assert_eq(dto["target_id"], SkeletonMain.QINGHE_RESIDENT_TARGET_ID)
	assert_eq(dto["environment_key"], SkeletonMain.QINGHE_RESIDENT_ENVIRONMENT)
	assert_eq(dto["encounter_id"], SkeletonMain.QINGHE_RESIDENT_ENCOUNTER)
	assert_true(dto["visible"])
	assert_true(dto["same_floor"])
	assert_true(dto["reachable"])
	assert_false(dto["protected"])
	assert_true(dto["allowed"])
	assert_eq(dto["reason"], "available")
	assert_eq(dto["binding"], QingheTownLayout.violent_target_binding(
		SkeletonMain.QINGHE_RESIDENT_TARGET_ID, SkeletonMain.QINGHE_RESIDENT_ENVIRONMENT,
		SkeletonMain.QINGHE_RESIDENT_ENCOUNTER, QingheTownLayout.TILE_ID,
		QingheTownLayout.EAST_TEAHOUSE_ID, QingheTownLayout.FLOOR_1,
		int(main.game_state()["current_day"]), true, "available", StateHash.of(main.game_state())))

	for rejected in [
		SkeletonMain.qinghe_resident_violent_target_projection(main.game_state(), _locality(false), TARGET, ENVIRONMENT),
		SkeletonMain.qinghe_resident_violent_target_projection(main.game_state(), _locality(true, false), TARGET, ENVIRONMENT),
		SkeletonMain.qinghe_resident_violent_target_projection(main.game_state(), _locality(true, true, false), TARGET, ENVIRONMENT),
		SkeletonMain.qinghe_resident_violent_target_projection(main.game_state(), _locality(true, true, true, false), TARGET, ENVIRONMENT),
	]:
		assert_false(bool((rejected as Dictionary).get("allowed", true)))


func test_first_click_arms_only_and_talk_e_tea_never_emit_violence() -> void:
	var main := _boot_historical_resident_town()
	if main == null: return
	var town := main.current_screen() as SkeletonQingheTownScreen
	_stand_with_a_he(town)
	watch_signals(town)
	var button := town.get("_violent") as Button
	var state_hash := StateHash.of(main.game_state())
	var save_bytes := _save_bytes()
	var battles := int(main.game_state()["battles_fought"])
	assert_null(main.get("_world_rng"))
	button.pressed.emit()
	assert_signal_emit_count(town, "violent_requested", 0)
	assert_false(String(town.get("_violent_armed_binding")).is_empty())
	assert_eq(StateHash.of(main.game_state()), state_hash)
	assert_eq(_save_bytes(), save_bytes)
	assert_eq(int(main.game_state()["battles_fought"]), battles)
	assert_null(main.get("_world_rng"))

	_dispatch_e(town)
	assert_signal_emit_count(town, "violent_requested", 0, "E remains talk-only")
	assert_true(String(town.get("_violent_armed_binding")).is_empty(), "talk cancels the first stage")
	(town.get("_tea") as Button).pressed.emit()
	assert_signal_emit_count(town, "violent_requested", 0, "tea is an independent intent")


func test_second_click_commits_one_report_one_assault_and_cold_reload_cannot_replay() -> void:
	var main := _boot_historical_resident_town()
	if main == null:
		return
	var town := main.current_screen() as SkeletonQingheTownScreen
	_stand_with_a_he(town)
	watch_signals(town)
	var before := main.game_state().duplicate(true)
	var button := town.get("_violent") as Button
	var original_binding := String(town.violent_target_dto(TARGET)["binding"])
	button.pressed.emit()
	assert_signal_emit_count(town, "violent_requested", 0)
	await _await_visible_violent_warning(town)
	button.pressed.emit()
	assert_signal_emit_count(town, "violent_requested", 1)
	button.pressed.emit()
	assert_signal_emit_count(town, "violent_requested", 1,
		"a duplicate second click cannot emit after the local pending latch")
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	var battle := main.current_screen() as SkeletonBattleScreen
	assert_eq(battle._presentation_role, SkeletonMain.BATTLE_ROLE_QINGHE_RESIDENT_VIOLENCE)
	assert_eq(battle._setup.id, SkeletonMain.QINGHE_RESIDENT_ENCOUNTER)
	assert_eq(battle._setup.topology_id, SkeletonMain.QINGHE_RESIDENT_TOPOLOGY)
	assert_true(battle._spatial_mode)
	assert_eq(String(battle._projection_error), "")
	var receipt: Dictionary = main.get("_qinghe_resident_violence_receipt")
	assert_eq(receipt["report_hash"], StateHash.of(battle._report))
	assert_eq(receipt["crime_instance_id"], "crime#000001")
	assert_eq(receipt["target_id"], SkeletonMain.QINGHE_RESIDENT_TARGET_ID)
	assert_true(receipt["angry"])
	assert_true(receipt["witnessed"])
	assert_eq(receipt["witness_rule"], SkeletonMain.QINGHE_RESIDENT_WITNESS_RULE)
	var next := main.game_state()
	assert_eq(int(next["battles_fought"]), int(before["battles_fought"]) + 1)
	assert_eq(int(next["next_seed"]), int(before["next_seed"]) + 1)
	assert_eq((next["wanted"] as Dictionary)["crimes"], ["crime#000001"])
	assert_eq(SkeletonGameState.times_defeated(next, SkeletonMain.QINGHE_RESIDENT_TARGET_ID), 1)
	assert_eq(main._peek_save(), next)

	var committed_hash := StateHash.of(next)
	var committed_bytes := _save_bytes()
	main._on_qinghe_resident_violent_requested(
		SkeletonMain.QINGHE_RESIDENT_TARGET_ID, original_binding)
	assert_push_error("wrong screen")
	assert_eq(StateHash.of(main.game_state()), committed_hash)
	assert_eq(_save_bytes(), committed_bytes)
	(battle.get_node("%Back") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	var returned := main.current_screen() as SkeletonQingheTownScreen
	assert_true((main.get("_qinghe_resident_violence_receipt") as Dictionary).is_empty())
	assert_eq((returned.get("_violent_receipt") as Dictionary)["crime_instance_id"], "crime#000001")
	assert_true((returned.get("_violent") as Button).disabled)

	remove_child(main)
	main.free()
	var cold := _boot()
	(cold.current_screen().get_node("%Continue") as Button).pressed.emit()
	assert_eq(cold.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(StateHash.of(cold.game_state()), committed_hash)
	assert_eq((cold.game_state()["wanted"] as Dictionary)["crimes"], ["crime#000001"])
	assert_eq(SkeletonGameState.times_defeated(
		cold.game_state(), SkeletonMain.QINGHE_RESIDENT_TARGET_ID), 1)
	assert_true((cold.current_screen() as SkeletonQingheTownScreen).get("_violent_receipt").is_empty())


func test_v3_main_requires_real_second_activation_after_unarmed_cancelled_and_changed_contexts() -> void:
	var main := _boot_historical_resident_town()
	if main == null:
		return
	var town := main.current_screen() as SkeletonQingheTownScreen
	_stand_with_resident(town, SHEN)
	var button := town.get("_violent") as Button
	var binding := String(town.violent_target_dto(SHEN)["binding"])
	_assert_direct_intent_rejected(main, town, SHEN, binding, "second-stage authorization rejected")

	_stand_with_resident(town, SHEN)
	binding = String(town.violent_target_dto(SHEN)["binding"])
	button.pressed.emit()
	await _await_visible_violent_warning(town)
	assert_false(town.has_pending_violent_intent(SHEN, binding), "first stage is not authorization")
	_assert_direct_intent_rejected(main, town, SHEN, binding, "second-stage authorization rejected")

	_stand_with_resident(town, SHEN)
	binding = String(town.violent_target_dto(SHEN)["binding"])
	button.pressed.emit()
	await _await_visible_violent_warning(town)
	town.call("_close_detail")
	_assert_direct_intent_rejected(main, town, SHEN, binding, "second-stage authorization rejected")

	_stand_with_resident(town, SHEN)
	binding = String(town.violent_target_dto(SHEN)["binding"])
	button.pressed.emit()
	await _await_visible_violent_warning(town)
	(town.get("_detail_text") as Control).hide()
	button.pressed.emit()
	(town.get("_detail_text") as Control).show()
	_assert_direct_intent_rejected(main, town, SHEN, binding, "second-stage authorization rejected")

	_stand_with_resident(town, SHEN)
	binding = String(town.violent_target_dto(SHEN)["binding"])
	button.pressed.emit()
	await _await_visible_violent_warning(town)
	assert_true(town.call("_try_move", Vector2.LEFT * 8.0))
	_assert_direct_intent_rejected(main, town, SHEN, binding, "second-stage authorization rejected")

	_stand_with_resident(town, SHEN)
	binding = String(town.violent_target_dto(SHEN)["binding"])
	button.pressed.emit()
	await _await_visible_violent_warning(town)
	var context: Dictionary = (town.get("_context") as Dictionary).duplicate(true)
	town.set_context(context)
	_stand_with_resident(town, SHEN)
	_assert_direct_intent_rejected(main, town, SHEN, binding, "second-stage authorization rejected")

	_stand_with_resident(town, SHEN)
	button.pressed.emit()
	await _await_visible_violent_warning(town)
	_stand_with_resident(town, TARGET)
	binding = String(town.violent_target_dto(TARGET)["binding"])
	_assert_direct_intent_rejected(main, town, TARGET, binding, "second-stage authorization rejected")


func test_handler_rejects_forged_stale_nonlocal_and_pending_intents_without_mutation() -> void:
	var main := _boot_historical_resident_town()
	if main == null:
		return
	var town := main.current_screen() as SkeletonQingheTownScreen
	_stand_with_a_he(town)
	var dto := town.violent_target_dto()
	var baseline := StateHash.of(main.game_state())
	var bytes := _save_bytes()
	main._on_qinghe_resident_violent_requested("npc.qinghe.unknown", String(dto["binding"]))
	assert_push_error("malformed/unavailable intent")
	assert_eq(StateHash.of(main.game_state()), baseline)
	assert_eq(_save_bytes(), bytes)

	main._on_qinghe_resident_violent_requested(SkeletonMain.QINGHE_RESIDENT_TARGET_ID, "forged")
	assert_push_error("mapping/binding/presence rejected")
	assert_eq(StateHash.of(main.game_state()), baseline)

	town.set("_player", QingheTownLayout.npc_position(
		QingheTownLayout.npc(SkeletonMain.QINGHE_RESIDENT_TARGET_ID)) + Vector2(52.0, 0.0))
	town.call("_update_actions")
	main._on_qinghe_resident_violent_requested(
		SkeletonMain.QINGHE_RESIDENT_TARGET_ID, String(dto["binding"]))
	assert_push_error("live locality rejected")
	assert_eq(StateHash.of(main.game_state()), baseline)
	assert_eq(_save_bytes(), bytes)

	_stand_with_a_he(town)
	main.set("_qinghe_resident_violence_pending", true)
	main._on_qinghe_resident_violent_requested(
		SkeletonMain.QINGHE_RESIDENT_TARGET_ID, String(town.violent_target_dto()["binding"]))
	assert_push_error("transaction pending")
	assert_eq(StateHash.of(main.game_state()), baseline)
	assert_eq(_save_bytes(), bytes)
	main.set("_qinghe_resident_violence_pending", false)

	var current_day := int(main.game_state()["current_day"])
	main.game_state()["current_day"] = current_day + 1
	main._on_qinghe_resident_violent_requested(
		SkeletonMain.QINGHE_RESIDENT_TARGET_ID, String(dto["binding"]))
	assert_push_error("mapping/binding/presence rejected")
	main.game_state()["current_day"] = current_day
	assert_eq(StateHash.of(main.game_state()), baseline)

	main.game_state()["player_tile"] = "tile.qinghe.bamboo_road"
	main._on_qinghe_resident_violent_requested(
		SkeletonMain.QINGHE_RESIDENT_TARGET_ID, String(dto["binding"]))
	assert_push_error("malformed/unavailable intent")
	main.game_state()["player_tile"] = QingheTownLayout.TILE_ID
	assert_eq(StateHash.of(main.game_state()), baseline)

	_stand_with_a_he(town)
	var fresh_binding := String(town.violent_target_dto()["binding"])
	town.set("_floor_id", QingheTownLayout.FLOOR_2)
	town.call("_sync_location_projection")
	town.call("_update_actions")
	main._on_qinghe_resident_violent_requested(
		SkeletonMain.QINGHE_RESIDENT_TARGET_ID, fresh_binding)
	assert_push_error("live locality rejected")
	assert_eq(StateHash.of(main.game_state()), baseline)

	town.set("_floor_id", QingheTownLayout.FLOOR_1)
	_stand_with_a_he(town)
	fresh_binding = String(town.violent_target_dto()["binding"])
	town.call("_exit_building", QingheTownLayout.building(QingheTownLayout.EAST_TEAHOUSE_ID))
	main._on_qinghe_resident_violent_requested(
		SkeletonMain.QINGHE_RESIDENT_TARGET_ID, fresh_binding)
	assert_push_error("live locality rejected")
	assert_eq(StateHash.of(main.game_state()), baseline)


func test_unknown_protected_defeated_and_cannot_act_targets_fail_closed() -> void:
	var state := SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)
	assert_true(SkeletonMain.qinghe_resident_violent_target_seeds(state, {}).is_empty())
	var protected_mapping := SkeletonMain.QINGHE_RESIDENT_MAPPING.duplicate(true)
	(protected_mapping["npc.qinghe.a_he|east_teahouse_floor_1"] as Dictionary)["protected"] = true
	assert_true(SkeletonMain.qinghe_resident_violent_target_projection(
		state, _locality(), TARGET, ENVIRONMENT, protected_mapping).is_empty())
	var protected_seed: Dictionary = SkeletonMain.qinghe_resident_violent_target_seeds(state)[0].duplicate(true)
	protected_seed["protected"] = true
	var protected := QingheTownLayout.violent_target_projection(protected_seed, state, _locality())
	assert_false(protected["allowed"])
	assert_eq(protected["reason"], "protected")

	var defeated := state.duplicate(true)
	(defeated["record"] as Dictionary)["defeated"] = {SkeletonMain.QINGHE_RESIDENT_TARGET_ID: 1}
	var defeated_projection := SkeletonMain.qinghe_resident_violent_target_projection(
		defeated, _locality(), TARGET, ENVIRONMENT)
	assert_false(defeated_projection["allowed"])
	assert_eq(defeated_projection["reason"], "defeated")

	var spent := state.duplicate(true)
	((spent["player"] as Dictionary)["stats"] as Dictionary)["hp"] = 0
	var spent_projection := SkeletonMain.qinghe_resident_violent_target_projection(spent, _locality(), TARGET, ENVIRONMENT)
	assert_false(spent_projection["allowed"])
	assert_eq(spent_projection["reason"], "cannot_act")

	var wrong_environment := _locality()
	wrong_environment["site"] = QingheTownLayout.SIHAI_INN_ID
	var wrong := SkeletonMain.qinghe_resident_violent_target_projection(state, wrong_environment, TARGET, ENVIRONMENT)
	assert_false(wrong["allowed"])
	assert_eq(wrong["reason"], "wrong_environment")


func test_malformed_duplicate_dto_and_movement_cancel_two_stage_signal() -> void:
	var main := _boot_historical_resident_town()
	if main == null: return
	var town := main.current_screen() as SkeletonQingheTownScreen
	_stand_with_a_he(town)
	watch_signals(town)
	var button := town.get("_violent") as Button
	button.pressed.emit()
	assert_signal_emit_count(town, "violent_requested", 0)
	assert_false(String(town.get("_violent_armed_binding")).is_empty())
	assert_true(town.call("_try_move", Vector2.LEFT * 8.0))
	assert_true(String(town.get("_violent_armed_binding")).is_empty())
	button.pressed.emit()
	assert_signal_emit_count(town, "violent_requested", 0, "movement requires a fresh first stage")

	var context: Dictionary = town.get("_context")
	var bad_seeds: Array = (context["violent_target_seeds"] as Array).duplicate(true)
	var bad_seed: Dictionary = bad_seeds[0]
	bad_seed["extra"] = true
	context["violent_target_seeds"] = bad_seeds
	town.set_context(context)
	town.call("_update_actions")
	assert_true(town.violent_target_dto().is_empty())
	assert_false(button.visible)
	town.call("_on_violent")
	assert_signal_emit_count(town, "violent_requested", 0)


func test_consumer_rejects_tampered_plan_setup_report_witness_and_identity() -> void:
	var fixture := _transaction_fixture()
	var state: Dictionary = fixture["state"]
	var plan: Dictionary = fixture["plan"]
	var defs: Dictionary = fixture["defs"]
	var items: Dictionary = fixture["items"]
	var baseline := StateHash.of(state)
	var scalar_tampers := {
		"pre_state_hash": "stale",
		"crime_instance_id": "crime#000999",
		"target_id": "npc.qinghe.rival",
		"intent": "talk",
		"angry": false,
		"witnessed": false,
		"witness_rule": "private_room_false",
		"crime_id": "crime.theft",
		"crime_def_hash": "forged",
		"tile_id": "tile.qinghe.bamboo_road",
		"site": QingheTownLayout.SIHAI_INN_ID,
		"floor": QingheTownLayout.FLOOR_2,
		"day": int(plan["day"]) + 1,
		"encounter_id": SkeletonMain.QINGHE_DISTURB_ENCOUNTER,
		"battle_seed": int(plan["battle_seed"]) + 1,
	}
	for field in scalar_tampers:
		var forged := plan.duplicate(true)
		forged[field] = scalar_tampers[field]
		assert_null(SkeletonMain._commit_qinghe_resident_violence_plan(
			state, forged, defs, items, TARGET, ENVIRONMENT), String(field))
		assert_push_error("stale/tampered plan")
		assert_eq(StateHash.of(state), baseline)

	var setup_tamper := plan.duplicate(true)
	var setup_ctx: Dictionary = setup_tamper["battle_context"]
	var setup_dict: Dictionary = setup_ctx["setup"]
	var enemy: Dictionary = (setup_dict["units"] as Array)[1]
	((enemy["character"] as Dictionary)["stats"] as Dictionary)["attack"] = 8
	setup_tamper["setup_hash"] = StateHash.of(setup_dict)
	assert_null(SkeletonMain._commit_qinghe_resident_violence_plan(
		state, setup_tamper, defs, items, TARGET, ENVIRONMENT))
	assert_push_error("report/context binding rejected")

	var report_tamper := plan.duplicate(true)
	var report_ctx: Dictionary = report_tamper["battle_context"]
	var report: Dictionary = report_ctx["report"]
	report["final_state_hash"] = "renderer-authored-position"
	report_tamper["report_hash"] = StateHash.of(report)
	assert_null(SkeletonMain._commit_qinghe_resident_violence_plan(
		state, report_tamper, defs, items, TARGET, ENVIRONMENT))
	assert_push_error("report/context binding rejected")
	assert_eq(StateHash.of(state), baseline)

	for hash_field in ["setup_hash", "report_hash"]:
		var hash_tamper := plan.duplicate(true)
		hash_tamper[hash_field] = "forged"
		assert_null(SkeletonMain._commit_qinghe_resident_violence_plan(
			state, hash_tamper, defs, items, TARGET, ENVIRONMENT), String(hash_field))
		assert_push_error("report/context binding rejected")
		assert_eq(StateHash.of(state), baseline)

	for context_field in ["presentation_role", "return_screen"]:
		var context_tamper := plan.duplicate(true)
		var forged_context: Dictionary = context_tamper["battle_context"]
		forged_context[context_field] = "forged"
		assert_null(SkeletonMain._commit_qinghe_resident_violence_plan(
			state, context_tamper, defs, items, TARGET, ENVIRONMENT), String(context_field))
		assert_push_error("report/context binding rejected")
		assert_eq(StateHash.of(state), baseline)

	var victim_tamper := plan.duplicate(true)
	victim_tamper["victim_faction"] = "faction.six_doors"
	assert_null(SkeletonMain._commit_qinghe_resident_violence_plan(
		state, victim_tamper, defs, items, TARGET, ENVIRONMENT), "victim identity cannot be injected")
	assert_push_error("malformed plan")
	assert_eq(StateHash.of(state), baseline)

	var drifted_defs := defs.duplicate(true)
	var assault_def := (defs[SkeletonMain.QINGHE_RESIDENT_CRIME_ID] as Object).call("to_dict") \
		as Dictionary
	assault_def["wanted_delta"] = int(assault_def["wanted_delta"]) + 1
	drifted_defs[SkeletonMain.QINGHE_RESIDENT_CRIME_ID] = ClCrimeDef.from_dict(assault_def)
	assert_null(SkeletonMain._commit_qinghe_resident_violence_plan(
		state, plan, drifted_defs, items, TARGET, ENVIRONMENT), "crime definition drift fails closed")
	assert_push_error("stale/tampered plan")
	assert_eq(StateHash.of(state), baseline)

	var committed: Dictionary = SkeletonMain._commit_qinghe_resident_violence_plan(
		state, plan, defs, items, TARGET, ENVIRONMENT)
	assert_same(committed["battle_context"], fixture["ctx"],
		"settlement keeps the exact context consumed by BattleScreen")
	assert_same((committed["battle_context"] as Dictionary)["report"],
		(fixture["ctx"] as Dictionary)["report"], "the immutable report is not copied or recomputed")
	assert_null(SkeletonMain._commit_qinghe_resident_violence_plan(
		committed["state"], plan, defs, items, TARGET, ENVIRONMENT), "receipt/identity replay cannot settle twice")
	assert_push_error("stale/tampered plan")


func test_save_failure_preserves_bytes_state_rng_identity_and_retry_report() -> void:
	var main := _boot_historical_resident_town()
	if main == null:
		return
	var town := main.current_screen() as SkeletonQingheTownScreen
	_stand_with_a_he(town)
	var state_hash := StateHash.of(main.game_state())
	var bytes := _save_bytes()
	var rng := main.call("_get_world_rng") as RngService
	var cursors := rng.snapshot_cursors()
	var setup := SkeletonMain.qinghe_resident_battle_setup(main.game_state(), main._item_defs, TARGET, ENVIRONMENT)
	var expected_ctx := SkeletonMain.battle_context(setup,
		SkeletonGameState.next_seed(main.game_state()),
		SkeletonMain.BATTLE_ROLE_QINGHE_RESIDENT_VIOLENCE, SkeletonScreen.TOWN)
	var expected_hash := StateHash.of(expected_ctx["report"])
	var blocker := TEST_SAVE_DIR.path_join("not_a_directory")
	var file := FileAccess.open(ProjectSettings.globalize_path(blocker), FileAccess.WRITE)
	assert_not_null(file)
	file.store_string("block nested save directory")
	file.close()
	main.set_save_dir(blocker)
	var button := town.get("_violent") as Button
	button.pressed.emit()
	await _await_visible_violent_warning(town)
	button.pressed.emit()
	assert_push_error("存档路径已是文件")
	assert_push_error("save failed")
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(StateHash.of(main.game_state()), state_hash)
	assert_eq(_save_bytes(), bytes)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_true((main.game_state()["wanted"] as Dictionary)["crimes"].is_empty())
	assert_eq(int(main.game_state()["battles_fought"]), 0)
	assert_true((main.get("_qinghe_resident_violence_receipt") as Dictionary).is_empty())
	assert_false(bool(main.get("_qinghe_resident_violence_pending")))
	assert_true(String(town.get("_violent_armed_binding")).is_empty())
	assert_false(button.disabled)

	main.set_save_dir(TEST_SAVE_DIR)
	button.pressed.emit()
	await _await_visible_violent_warning(town)
	button.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	assert_eq(StateHash.of((main.current_screen() as SkeletonBattleScreen)._report), expected_hash)
	assert_eq((main.game_state()["wanted"] as Dictionary)["crimes"], ["crime#000001"])


func test_rival_spar_disturb_and_unmapped_residents_remain_unchanged() -> void:
	var main := _boot_historical_resident_town()
	if main == null: return
	var town := main.current_screen() as SkeletonQingheTownScreen
	var lin_wan := QingheTownLayout.npc("npc.qinghe.lin_wan")
	town.call("_enter_building", QingheTownLayout.building(String(lin_wan["site_id"])))
	town.set("_player", QingheTownLayout.npc_position(lin_wan))
	town.call("_update_actions")
	assert_true(town.violent_target_dto().is_empty())
	assert_false((town.get("_violent") as Button).visible)

	town.call("_exit_building", QingheTownLayout.building(String(lin_wan["site_id"])))
	town.set("_site_id", QingheTownLayout.SITE_STREET)
	town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	town.set("_player", Vector2(SkeletonQingheTownScreen.RIVAL["pos"]))
	town.call("_update_actions")
	assert_true((town.get("_rival") as Button).visible)
	assert_true((town.get("_disturb") as Button).visible)
	assert_false((town.get("_violent") as Button).visible)
	assert_eq(SkeletonMain.menu_battle_setup(main.game_state(), main._item_defs).id,
		SkeletonMain.MENU_ENCOUNTER)
	assert_eq(SkeletonMain.qinghe_disturb_battle_setup(
		main.game_state(), main._item_defs).id, SkeletonMain.QINGHE_DISTURB_ENCOUNTER)


func test_a19_closed_mapping_and_exact_sorted_snapshot_seeds_are_atomic() -> void:
	var state := SkeletonGameState.new_game(42)
	var before := state.duplicate(true)
	var seeds := SkeletonMain.qinghe_resident_violent_target_seeds(state)
	assert_eq(seeds.size(), 2)
	assert_true(QingheTownLayout.violent_target_seeds_valid(seeds, state))
	assert_eq([seeds[0]["target_id"], seeds[1]["target_id"]], [TARGET, SHEN])
	for seed in seeds:
		assert_eq((seed as Dictionary).keys(), Array(QingheTownLayout.VIOLENT_TARGET_SEED_KEYS))
		assert_eq(seed["pre_state_hash"], StateHash.of(state))
		assert_eq(String(seed["pre_state_hash"]).length(), 64)
		assert_true(seed["state_allowed"])
		assert_eq(seed["state_reason"], "available")
	var rejected: Array = [{}, []]
	var missing := SkeletonMain.QINGHE_RESIDENT_MAPPING.duplicate(true)
	missing.erase(SHEN + "|" + ENVIRONMENT)
	rejected.append(missing)
	var extra := SkeletonMain.QINGHE_RESIDENT_MAPPING.duplicate(true)
	extra["npc.qinghe.lin_wan|" + ENVIRONMENT] = extra[TARGET + "|" + ENVIRONMENT]
	rejected.append(extra)
	for key in [TARGET + "|" + ENVIRONMENT, SHEN + "|" + ENVIRONMENT]:
		for patch in [{"encounter_id": "encounter.qinghe.duel_rival"}, {"crime_id": "crime.theft"},
				{"witness_rule": "sprite_saw_it"}, {"reason": "available", "extra": true},
				{"protected": true}, {"protected": 0}, {"reason": &"available"}]:
			var bad := SkeletonMain.QINGHE_RESIDENT_MAPPING.duplicate(true)
			(bad[key] as Dictionary).merge(patch, true)
			rejected.append(bad)
		var malformed := SkeletonMain.QINGHE_RESIDENT_MAPPING.duplicate(true)
		malformed[key] = []
		rejected.append(malformed)
	var swapped := SkeletonMain.QINGHE_RESIDENT_MAPPING.duplicate(true)
	var first: Dictionary = swapped[TARGET + "|" + ENVIRONMENT]
	swapped[TARGET + "|" + ENVIRONMENT] = swapped[SHEN + "|" + ENVIRONMENT]
	swapped[SHEN + "|" + ENVIRONMENT] = first
	rejected.append(swapped)
	for mapping in rejected:
		if not mapping is Dictionary:
			continue
		assert_true(SkeletonMain.qinghe_resident_violent_target_seeds(state, mapping).is_empty())
		for target_id in [TARGET, SHEN]:
			assert_true(SkeletonMain._qinghe_resident_mapping(target_id, ENVIRONMENT, mapping).is_empty())
	assert_true(SkeletonMain.qinghe_resident_violent_target_seeds({}).is_empty())
	assert_eq(state, before)


func test_a19_malformed_unselected_seeds_old_singular_and_snapshot_mismatch_reject() -> void:
	var main := _boot_historical_resident_town()
	if main == null: return
	var town := main.current_screen() as SkeletonQingheTownScreen
	_stand_with_a_he(town)
	var context: Dictionary = (town.get("_context") as Dictionary).duplicate(true)
	assert_false(context.has("violent_target_seed"))
	var seeds: Array = context["violent_target_seeds"]
	var bad_collections: Array = [[], [seeds[0]], [seeds[0], seeds[0]],
		[seeds[1], seeds[0]], [seeds[0], seeds[1], seeds[0]], {}, null]
	for index in range(2):
		for patch in [{"pre_state_hash": ""}, {"pre_state_hash": "A".repeat(64)},
				{"pre_state_hash": "g".repeat(64)}, {"pre_state_hash": 42}, {"pre_state_hash": null},
				{"pre_state_hash": StringName(StateHash.of(main.game_state()))},
				{"pre_state_hash": "0".repeat(64)}, {"target_id": "npc.qinghe.rival"},
				{"display_name": "假的名字"}, {"protected": 0}, {"state_allowed": "true"},
				{"state_reason": "available", "extra": true}, {"environment_key": "street"},
				{"encounter_id": "encounter.qinghe.duel_rival"}]:
			var bad := seeds.duplicate(true)
			(bad[index] as Dictionary).merge(patch, true)
			bad_collections.append(bad)
		var seven := seeds.duplicate(true)
		(seven[index] as Dictionary).erase("pre_state_hash")
		bad_collections.append(seven)
	watch_signals(town)
	for bad in bad_collections:
		var current := context.duplicate(true)
		current["violent_target_seeds"] = bad
		town.set_context(current)
		assert_true(town.violent_target_dto(TARGET).is_empty())
		assert_true(town.violent_target_dto(SHEN).is_empty())
		town.call("_on_violent")
		assert_signal_emit_count(town, "violent_requested", 0)
	var singular := context.duplicate(true)
	singular.erase("violent_target_seeds")
	singular["violent_target_seed"] = seeds[0]
	town.set_context(singular)
	assert_true(town.violent_target_dto(TARGET).is_empty(), "no compatibility fallback")
	var changed_state := main.game_state().duplicate(true)
	changed_state["coin"] = int(changed_state["coin"]) + 1
	assert_false(QingheTownLayout.violent_target_seeds_valid(seeds, changed_state))
	assert_true(QingheTownLayout.violent_target_projection(seeds[0], changed_state, _locality()).is_empty())


func test_a19_shen_real_spatial_report_and_existing_skill_cues_keep_identity() -> void:
	var fixture := _transaction_fixture(SHEN)
	var setup: EncounterSetup = fixture["setup"]
	var report: Dictionary = fixture["ctx"]["report"]
	assert_eq(setup.id, "encounter.qinghe.shen_shuoshu_teahouse_assault")
	assert_eq(setup.units[0]["cell"], [0, 2])
	assert_eq(setup.units[1]["cell"], [4, 2])
	assert_eq(setup.units[1]["id"], "shen_shuoshu")
	assert_eq(setup.units[1]["character"]["id"], SHEN)
	assert_eq(setup.units[1]["loadout_id"], SHEN)
	assert_true(SkeletonMain._qinghe_resident_content_valid(SHEN, ENVIRONMENT))
	var arena := BattleAssembler.load_arena(setup.topology_id)
	var before := report.duplicate(true)
	var replay: Dictionary = SkeletonBattleReplay.project(report, arena)
	var kinds: Array = []
	for beat in replay["beats"]:
		kinds.append(beat["kind"])
	for kind in ["deploy", "path", "move_cue", "contact", "technique"]:
		assert_true(kinds.has(kind), "Shen real report must contain " + kind)
	assert_eq(report, before)
	var cue_cases := {"npc.qinghe.chen_yu.control": ["skill.fist.leiyin_quan", "fist_thunder_pulse"],
		"npc.qinghe.chen_yu.oneshot": ["skill.blade.benlei_dao", "blade_thunder_strike"]}
	for loadout_id in cue_cases:
		var state := SkeletonGameState.new_game(42)
		state["player"]["loadout_id"] = loadout_id
		var typed_setup := SkeletonMain.qinghe_resident_battle_setup(state, fixture["items"], SHEN, ENVIRONMENT)
		assert_not_null(typed_setup)
		var seen := false
		for seed in range(1, 9):
			var ctx := SkeletonMain.battle_context(typed_setup, seed,
				SkeletonMain.BATTLE_ROLE_QINGHE_RESIDENT_VIOLENCE, SkeletonScreen.TOWN)
			assert_true(SkeletonMain._valid_qinghe_resident_battle_context(ctx,
				ctx["report"], seed, typed_setup, SHEN, ENVIRONMENT))
			for event in ctx["report"]["events"]:
				if event.get("type") == BattleSim.EV_TECHNIQUE and event.get("actor") == "player" \
						and event.get("skill_id") == cue_cases[loadout_id][0]:
					assert_eq(event["animation_cue"], cue_cases[loadout_id][1])
					seen = true
			if seen:
				break
		assert_true(seen, "existing authored cue executes against Shen: " + loadout_id)


func test_a19_equal_stat_cross_target_reports_and_complete_roster_tampering_reject() -> void:
	var a_he := _transaction_fixture(TARGET)
	var shen := _transaction_fixture(SHEN)
	assert_eq(a_he["setup"].units[1]["character"]["stats"], shen["setup"].units[1]["character"]["stats"])
	assert_ne(StateHash.of(a_he["ctx"]["report"]), StateHash.of(shen["ctx"]["report"]))
	var cross: Dictionary = shen["plan"].duplicate(true)
	cross["battle_context"]["report"] = a_he["ctx"]["report"]
	cross["report_hash"] = StateHash.of(cross["battle_context"]["report"])
	assert_null(SkeletonMain._commit_qinghe_resident_violence_plan(shen["state"], cross,
		shen["defs"], shen["items"], SHEN, ENVIRONMENT))
	assert_push_error("report/context binding rejected")
	for field in ["character", "uid", "side", "extra_outcome", "extra_final", "wave", "casualty", "loadout"]:
		var forged: Dictionary = shen["plan"].duplicate(true)
		var ctx: Dictionary = forged["battle_context"]
		var report: Dictionary = ctx["report"]
		var rows: Array = report["outcome"]["units"]
		var enemy: Dictionary = rows.filter(func(row: Dictionary) -> bool: return row["side"] == "enemy")[0]
		match field:
			"character": enemy["character_id"] = TARGET
			"uid": enemy["id"] = "a_he"
			"side": enemy["side"] = "player"
			"extra_outcome": rows.append(enemy.duplicate(true))
			"extra_final": report["final_state"]["units"]["extra"] = report["final_state"]["units"]["shen_shuoshu"].duplicate(true)
			"wave": report["final_state"]["units"]["shen_shuoshu"]["wave"] = 1
			"casualty": report["outcome"]["casualties"]["enemy"] = ["a_he"]
			"loadout": ctx["setup"]["units"][1]["loadout_id"] = TARGET
		report["final_state_hash"] = StateHash.of(report["final_state"])
		forged["report_hash"] = StateHash.of(report)
		forged["setup_hash"] = StateHash.of(ctx["setup"])
		var baseline := StateHash.of(shen["state"])
		assert_null(SkeletonMain._commit_qinghe_resident_violence_plan(shen["state"], forged,
			shen["defs"], shen["items"], SHEN, ENVIRONMENT), field)
		assert_push_error("report/context binding rejected")
		assert_eq(StateHash.of(shen["state"]), baseline)


func _medicine(main: SkeletonMain) -> LtItemDef:
	var ids := main._item_defs.keys()
	ids.sort()
	for id in ids:
		var item: LtItemDef = main._item_defs[id]
		if item.item_type == LtItemDef.CONSUMABLE_TYPE and int(item.consume_effects.get("hp", 0)) >= 30:
			return item
	return null


func _real_nondefeating_recovery_replay(cold_reload: bool, target_id: String) -> void:
	var main := _boot_historical_resident_town()
	if main == null:
		return
	var medicine := _medicine(main)
	assert_not_null(medicine)
	if medicine == null:
		return
	# A supported canonical low-HP fixture, not an injected report or a defeated-target shortcut.
	main.game_state()["player"]["stats"]["hp"] = 1
	main.game_state()["player"]["stats"]["inner"] = 0
	main.game_state()["player"][SkeletonGameState.PLAYER_CURRENT_QI_KEY] = 0
	main.game_state()["player"]["loadout_id"] = "npc.qinghe.chen_yu.oneshot"
	main.game_state()["inventory"]["owned"][medicine.id] = 2
	assert_true(SkeletonGameState.is_valid(main.game_state()))
	main.call("_goto_town")
	var town := main.current_screen() as SkeletonQingheTownScreen
	_stand_with_resident(town, target_id)
	var old_binding := String(town.violent_target_dto(target_id)["binding"])
	var day := int(main.game_state()["current_day"])
	var button := town.get("_violent") as Button
	button.pressed.emit()
	await _await_visible_violent_warning(town)
	button.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	if main.current_screen_id() != SkeletonScreen.BATTLE:
		return
	var battle := main.current_screen() as SkeletonBattleScreen
	assert_eq(battle._report["result"], "lose", "real low-HP fight must leave resident alive")
	assert_eq(SkeletonGameState.times_defeated(main.game_state(), target_id), 0)
	assert_false(SkeletonGameState.can_act(main.game_state()))
	assert_eq(main.game_state()["wanted"]["crimes"], ["crime#000001"])
	(battle.get_node("%Back") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	main.current_screen().consume_requested.emit(medicine.id)
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_true(SkeletonGameState.can_act(main.game_state()), "normal medicine restores eligibility")
	assert_eq(int(main.game_state()["current_day"]), day, "recovery does not hide behind a changed day")
	assert_eq(SkeletonGameState.times_defeated(main.game_state(), target_id), 0)
	if cold_reload:
		var expected := StateHash.of(main.game_state())
		remove_child(main)
		main.free()
		main = _boot()
		(main.current_screen().get_node("%Continue") as Button).pressed.emit()
		assert_eq(StateHash.of(main.game_state()), expected)
		town = main.current_screen() as SkeletonQingheTownScreen
	else:
		town = main.current_screen() as SkeletonQingheTownScreen
	_stand_with_resident(town, target_id)
	assert_true(town.violent_target_dto(target_id)["allowed"])
	assert_ne(town.violent_target_dto(target_id)["binding"], old_binding)
	_reject_old_binding_without_side_effects(main, town, target_id, old_binding)
	button = town.get("_violent") as Button
	assert_false(button.disabled)
	button.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN, "fresh first stage still cannot settle")
	await _await_visible_violent_warning(town)
	button.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	assert_eq(main.game_state()["wanted"]["crimes"], ["crime#000001", "crime#000002"])


func test_a19_real_nondefeating_settlement_same_day_medicine_rejects_old_public_binding() -> void:
	await _real_nondefeating_recovery_replay(false, TARGET)


func test_a19_real_nondefeating_settlement_medicine_cold_reload_rejects_old_public_binding() -> void:
	await _real_nondefeating_recovery_replay(true, SHEN)


func test_a19_two_fresh_targets_have_consecutive_crimes_and_named_history_not_global_lock() -> void:
	var main := _boot_historical_resident_town()
	if main == null:
		return
	var town := main.current_screen() as SkeletonQingheTownScreen
	var day := int(main.game_state()["current_day"])
	var hashes: Array = []
	for index in range(2):
		var target_id: String = [TARGET, SHEN][index]
		_stand_with_resident(town, target_id)
		assert_true(town.violent_target_dto(target_id)["allowed"])
		var button := town.get("_violent") as Button
		assert_false(button.disabled, "old receipt cannot lock a new resident")
		button.pressed.emit()
		assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
		var name: String = ["阿禾", "沈说书"][index]
		assert_true(button.text.contains(name))
		assert_true(String(town.get("_notice")).contains(name))
		await _await_visible_violent_warning(town)
		button.pressed.emit()
		assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
		var receipt: Dictionary = main.get("_qinghe_resident_violence_receipt")
		assert_eq(receipt["target_id"], target_id)
		assert_eq(receipt["crime_instance_id"], "crime#%06d" % (index + 1))
		hashes.append(receipt["report_hash"])
		(main.current_screen().get_node("%Back") as Button).pressed.emit()
		town = main.current_screen() as SkeletonQingheTownScreen
		assert_eq(town.get("_violent_receipt")["target_id"], target_id)
		var receipts: Array = town.get("_context")["living"]["receipts"]
		assert_true(receipts.any(func(text: String) -> bool: return text.contains("袭击" + name)))
		assert_eq(int(main.game_state()["current_day"]), day)
	assert_eq(main.game_state()["wanted"]["crimes"], ["crime#000001", "crime#000002"])
	assert_ne(hashes[0], hashes[1])
	assert_eq(main._peek_save(), main.game_state())


func test_a19_hp_resource_and_equipment_changes_with_same_seed_stale_old_bindings() -> void:
	var main := _boot_historical_resident_town()
	if main == null:
		return
	var town := main.current_screen() as SkeletonQingheTownScreen
	var medicine := _medicine(main)
	assert_not_null(medicine)
	main.game_state()["player"]["stats"]["hp"] = 20
	main.game_state()["inventory"]["owned"][medicine.id] = 1
	var gear: LtItemDef = null
	for item in main._item_defs.values():
		if not (item as LtItemDef).equip_slot.is_empty():
			gear = item
			break
	assert_not_null(gear)
	main.game_state()["inventory"]["owned"][gear.id] = 1
	main.game_state()["commodities"]["grain"] = 1
	main.game_state()["satiety"] = 20
	main.call("_goto_town")
	town = main.current_screen() as SkeletonQingheTownScreen
	var seed := SkeletonGameState.next_seed(main.game_state())
	for action in ["medicine", "equipment", "tea"]:
		_stand_with_resident(town, TARGET)
		var old_binding := String(town.violent_target_dto(TARGET)["binding"])
		var old_hash := StateHash.of(main.game_state())
		match action:
			"medicine": main.current_screen().consume_requested.emit(medicine.id)
			"equipment": main.current_screen().equip_requested.emit(gear.id)
			"tea": (town.get("_tea") as Button).pressed.emit()
		town = main.current_screen() as SkeletonQingheTownScreen
		_stand_with_resident(town, TARGET)
		assert_eq(SkeletonGameState.next_seed(main.game_state()), seed)
		assert_ne(StateHash.of(main.game_state()), old_hash, action)
		_reject_old_binding_without_side_effects(main, town, TARGET, old_binding)


func _key_event(town: SkeletonQingheTownScreen, pressed: bool, echo: bool = false) -> void:
	var key := InputEventKey.new()
	key.keycode = KEY_SPACE
	key.pressed = pressed
	key.echo = echo
	town.get_viewport().push_input(key, true)


func test_a19_shen_real_keyboard_hold_echo_release_and_pending_emit_once() -> void:
	var main := _boot_historical_resident_town()
	if main == null: return
	var town := main.current_screen() as SkeletonQingheTownScreen
	_stand_with_resident(town, SHEN)
	town.violent_requested.disconnect(main._on_qinghe_resident_violent_requested)
	watch_signals(town)
	var button := town.get("_violent") as Button
	await get_tree().process_frame
	button.grab_focus()
	_key_event(town, true)
	for index in range(5):
		_key_event(town, true, true)
	assert_signal_emit_count(town, "violent_requested", 0)
	_key_event(town, false)
	await get_tree().process_frame
	assert_signal_emit_count(town, "violent_requested", 0)
	assert_false(String(town.get("_violent_armed_binding")).is_empty())
	assert_true(button.text.contains("沈说书"))
	for index in range(5):
		_key_event(town, true, true)
	_key_event(town, false)
	assert_signal_emit_count(town, "violent_requested", 0, "echo is never the second explicit press")
	_key_event(town, true)
	_key_event(town, false)
	assert_signal_emit_count(town, "violent_requested", 1)
	_key_event(town, true)
	_key_event(town, false)
	button.pressed.emit()
	assert_signal_emit_count(town, "violent_requested", 1)
	assert_eq(int(main.game_state()["battles_fought"]), 0, "test disconnected only the final transaction consumer")


func test_a19_shen_focus_context_floor_page_and_hidden_warning_cancel_arm() -> void:
	var main := _boot_historical_resident_town()
	if main == null: return
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.violent_requested.disconnect(main._on_qinghe_resident_violent_requested)
	watch_signals(town)
	_stand_with_resident(town, SHEN)
	var context: Dictionary = (town.get("_context") as Dictionary).duplicate(true)
	var button := town.get("_violent") as Button
	for mode in ["focus", "context", "floor", "page", "hidden_warning", "offscreen_warning", "clipped_warning", "hidden_button"]:
		town.set_context(context)
		_stand_with_resident(town, SHEN)
		button.pressed.emit()
		assert_false(String(town.get("_violent_armed_binding")).is_empty(), mode)
		await get_tree().process_frame
		match mode:
			"focus": _stand_with_resident(town, TARGET)
			"context": town.set_context(context)
			"floor":
				town.set("_floor_id", QingheTownLayout.FLOOR_2)
				town.call("_update_actions")
			"page":
				town.call("_close_detail")
				town.call("_open_journal")
			"hidden_warning":
				(town.get("_detail_text") as Control).hide()
				button.pressed.emit()
				(town.get("_detail_text") as Control).show()
			"offscreen_warning":
				var panel := town.get("_detail_panel") as Control
				var previous := panel.position
				panel.position = Vector2(1000, 1000)
				button.pressed.emit()
				panel.position = previous
				town.call("_clear_violent_arm")
			"clipped_warning":
				var warning_label := town.get("_detail_text") as Label
				var previous := warning_label.position
				warning_label.position.y = -warning_label.size.y
				assert_true((town.get("_detail_panel") as Control).get_global_rect() \
					.encloses(button.get_global_rect()), "button and panel remain onscreen")
				button.pressed.emit()
				warning_label.position = previous
			"hidden_button":
				button.hide()
				button.pressed.emit()
				button.show()
				town.call("_clear_violent_arm")
		assert_signal_emit_count(town, "violent_requested", 0, mode)
		assert_true(String(town.get("_violent_armed_binding")).is_empty(), mode)
		if (town.get("_journal") as Control).visible:
			town.call("_close_journal")
		town.set("_floor_id", QingheTownLayout.FLOOR_1)
	assert_eq(int(main.game_state()["battles_fought"]), 0)


func test_a19_shen_save_failure_preserves_full_state_locality_cursors_and_fresh_retry_identity() -> void:
	var main := _boot_historical_resident_town()
	if main == null: return
	var town := main.current_screen() as SkeletonQingheTownScreen
	_stand_with_resident(town, SHEN)
	var rng := main.call("_get_world_rng") as RngService
	var before := main.game_state().duplicate(true)
	var cursors := rng.snapshot_cursors()
	var bytes := _save_bytes()
	var locality := town.violent_locality(SHEN)
	var binding := String(town.violent_target_dto(SHEN)["binding"])
	var fixture := _transaction_fixture(SHEN, before)
	var expected_report := StateHash.of(fixture["ctx"]["report"])
	var blocker := TEST_SAVE_DIR.path_join("shen_not_directory")
	var file := FileAccess.open(ProjectSettings.globalize_path(blocker), FileAccess.WRITE)
	assert_not_null(file)
	file.store_string("save-failure fixture")
	file.close()
	main.set_save_dir(blocker)
	var button := town.get("_violent") as Button
	button.pressed.emit()
	await _await_visible_violent_warning(town)
	button.pressed.emit()
	assert_push_error("存档路径已是文件")
	assert_push_error("save failed")
	assert_same(main.current_screen(), town)
	assert_eq(main.game_state(), before)
	assert_eq(_save_bytes(), bytes)
	assert_eq(rng.snapshot_cursors(), cursors)
	assert_eq(town.violent_locality(SHEN), locality)
	assert_eq(town.violent_target_dto(SHEN)["binding"], binding)
	assert_true(String(town.get("_violent_armed_binding")).is_empty())
	assert_false(bool(town.get("_violent_pending")))
	assert_false(button.disabled)
	main.set_save_dir(TEST_SAVE_DIR)
	button.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	await _await_visible_violent_warning(town)
	button.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	assert_eq(StateHash.of((main.current_screen() as SkeletonBattleScreen)._report), expected_report)
	assert_eq(main.get("_qinghe_resident_violence_receipt")["crime_instance_id"], "crime#000001")
	assert_eq(main.get("_qinghe_resident_violence_receipt")["target_id"], SHEN)

func test_resident_inactive_screen_rejects_both_signal_and_direct_main_intent() -> void:
	for mode in ["hidden", "modal", "detached", "queued"]:
		_wipe_test_saves()
		var main := _boot_historical_resident_town()
		if main == null:
			return
		var town := main.current_screen() as SkeletonQingheTownScreen
		_stand_with_a_he(town)
		var binding := String(town.violent_target_dto()["binding"])
		var before := StateHash.of(main.game_state())
		var bytes := _save_bytes()
		var rng := main.call("_get_world_rng") as RngService
		var cursors := rng.snapshot_cursors()
		var parent := town.get_parent()
		watch_signals(town)
		match mode:
			"hidden": town.hide()
			"modal": (town.get("_journal") as Control).show()
			"detached": parent.remove_child(town)
			"queued": town.queue_free()
		assert_true(town.violent_locality(SkeletonMain.QINGHE_RESIDENT_TARGET_ID).is_empty(), mode)
		town.call("_on_violent")
		town.call("_on_violent")
		assert_signal_emit_count(town, "violent_requested", 0, mode)
		main._on_qinghe_resident_violent_requested(SkeletonMain.QINGHE_RESIDENT_TARGET_ID, binding)
		assert_push_error("live locality rejected")
		assert_same(main.current_screen(), town)
		assert_eq(StateHash.of(main.game_state()), before, mode)
		assert_eq(_save_bytes(), bytes, mode)
		assert_eq(rng.snapshot_cursors(), cursors, mode)
		assert_true((main.get("_qinghe_resident_violence_receipt") as Dictionary).is_empty())
		assert_false(bool(main.get("_qinghe_resident_violence_pending")))
		if mode == "detached": parent.add_child(town)


func test_opening_journal_cancels_resident_violence_confirmation() -> void:
	var main := _boot_historical_resident_town()
	if main == null: return
	var town := main.current_screen() as SkeletonQingheTownScreen
	_stand_with_a_he(town)
	watch_signals(town)
	town.call("_on_violent")
	assert_false(String(town.get("_violent_armed_binding")).is_empty())
	town.call("_open_journal")
	assert_true(String(town.get("_violent_armed_binding")).is_empty())
	town.call("_close_journal")
	town.call("_on_violent")
	assert_signal_emit_count(town, "violent_requested", 0, "returning requires a new first confirmation")


func test_report_consequence_tampering_cannot_erase_defeat_or_change_identity() -> void:
	var fixture := _transaction_fixture()
	for tamper in ["casualties", "kills", "alive", "character", "hp_lost"]:
		var plan: Dictionary = (fixture["plan"] as Dictionary).duplicate(true)
		var report: Dictionary = plan["battle_context"]["report"]
		var outcome: Dictionary = report["outcome"]
		match tamper:
			"casualties": outcome["casualties"]["enemy"] = []
			"kills": outcome["kills"]["player"] = []
			"alive": outcome["units"][1]["alive"] = true
			"character": outcome["units"][0]["character_id"] = "npc.qinghe.a_he"
			"hp_lost": outcome["units"][1]["hp_lost"] = 0
		plan["report_hash"] = StateHash.of(report)
		assert_null(SkeletonMain._commit_qinghe_resident_violence_plan(
			fixture["state"], plan, fixture["defs"], fixture["items"], TARGET, ENVIRONMENT), tamper)
		assert_push_error("report/context binding rejected")
		# A19's roster binding rejects the rest before replay projection runs.
		if tamper == "kills":
			assert_push_error("outcome/final-state consequence mismatch")
