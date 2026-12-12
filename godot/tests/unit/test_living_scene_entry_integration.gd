extends GutTest
## Host/view integration with synthetic button signals and explicit local
## navigation fixtures. No physical-controller, gameplay-film or art claims.

const MAIN := preload("res://labs/skeleton_lab/main.tscn")
const World := preload("res://labs/skeleton_lab/game_state.gd")
const Life := preload("res://labs/skeleton_lab/life/qinghe_town_life_rules.gd")
const Catalog := preload("res://labs/skeleton_lab/life/qinghe_town_life_catalog.gd")
const CivilProjection := preload("res://labs/skeleton_lab/presentation/qinghe_life_projection.gd")
const Layout := preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd")
const LocalSource := preload("res://game/battle/local_civilian_source_v1.gd")
const InjurySource := preload("res://game/battle/local_civilian_source_v6.gd")
const DIR := "user://test_living_scene_entry_integration"
const OLD_COMMON := "res://data/saves/fixtures/save_v14_civilian_prestate_rich_common.json"
const OLD_PENDING := "res://data/saves/fixtures/save_v14_civilian_prestate_rich_pending_active4.json"


class TrainingProbe extends SkeletonMain:
	var route_requests: Array[String] = []
	var route_result: Error = OK

	func _change_training_scene(path: String) -> Error:
		# Only the external scene replacement boundary is substituted. Main's
		# real signal, allowlist, deferred latch and source revalidation still run.
		route_requests.append(path)
		return route_result


func before_each() -> void:
	_clean()


func after_each() -> void:
	for action: String in ["ui_left", "ui_right", "ui_up", "ui_down", "ui_accept", "ui_cancel"]:
		Input.action_release(action)
	await get_tree().process_frame
	_clean()


func _clean() -> void:
	var directory := DirAccess.open(DIR)
	if directory == null:
		return
	for filename: String in directory.get_files():
		directory.remove(filename)
	DirAccess.remove_absolute(DIR)


func _boot(probe: bool = false) -> SkeletonMain:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var main: SkeletonMain = TrainingProbe.new() if probe else MAIN.instantiate()
	main.set_save_dir(DIR)
	main.set_run_seed(43)
	main.set_physics_process(false)
	viewport.add_child(main)
	return main


func _new_town() -> SkeletonMain:
	var main := _boot()
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_not_null(town)
	if town != null:
		town.set_process(false)
	return main


func _ticks(main: SkeletonMain, count: int) -> void:
	for _tick in count:
		main.call("_physics_process", 1.0 / 60.0)


func _slots() -> Dictionary:
	var out: Dictionary = {}
	for name: String in ["save.json", "save.1.json", "save.2.json"]:
		var path := DIR.path_join(name)
		out[name] = FileAccess.get_file_as_bytes(path) if FileAccess.file_exists(path) else "absent"
	return out


func _place_near(town: SkeletonQingheTownScreen, state: Dictionary, npc_id: String) -> bool:
	var npc := CivilProjection.npc(state, npc_id)
	if npc.is_empty():
		return false
	var target: Vector2i = npc["cell"]
	# Position is a local test fixture. Let the actual public restore and
	# proximity rules reject doors/stairs/rest zones and choose a legal neighbor.
	for offset: Vector2i in [Vector2i.RIGHT, Vector2i.LEFT, Vector2i.DOWN, Vector2i.UP]:
		var cell := target + offset
		if Layout.is_solid(cell, npc["site_id"], npc["floor_id"]):
			continue
		var navigation := {"tile_id": Layout.TILE_ID, "site_id": npc["site_id"],
			"floor_id": npc["floor_id"], "player_position": Layout.cell_center(cell),
			"transition": "none", "facing_row": 0}
		if not town.restore_navigation(navigation):
			continue
		var locality := town.violent_locality(npc_id)
		if locality.get("focused", false) and locality.get("reachable", false) \
				and locality.get("same_floor", false):
			return true
	return false


func test_actual_primary_menu_boot_and_modals_do_not_create_world_rng_or_save() -> void:
	assert_eq(ProjectSettings.get_setting("application/run/main_scene"), "res://labs/skeleton_lab/main.tscn")
	var main := _boot()
	assert_eq(main.current_screen_id(), SkeletonScreen.MENU)
	var menu := main.current_screen() as SkeletonMenuScreen
	assert_not_null(menu)
	if menu == null:
		return
	assert_true((menu.get_node("%NewGame") as Button).visible)
	assert_false((menu.get_node("%Continue") as Button).visible)
	var before := _slots()
	menu.show_help()
	_ticks(main, 120)
	menu.call("_close_modal")
	menu.show_training()
	assert_false(menu.request_training("not_an_authored_route"))
	_ticks(main, 120)
	assert_eq(main.game_state(), {})
	assert_null(main.get("_world_rng"), "read-only Menu must not instantiate the lazy world stream")
	assert_eq(_slots(), before)
	assert_true(main.civil_clock_snapshot()["paused"])
	assert_eq(main.civil_clock_snapshot()["phase"], 0)


func test_training_signal_is_allowlisted_deferred_and_single_flight_without_world_writes() -> void:
	var main := _boot(true) as TrainingProbe
	var menu := main.current_screen() as SkeletonMenuScreen
	menu.show_training()
	main.call("_on_training_requested", "res://labs/skeleton_lab/main.tscn", menu)
	assert_false(main.get("_training_route_pending"))
	assert_true(menu.request_training("causeway"))
	assert_true(menu.request_training("group"), "the view emits; Main independently owns duplicate admission")
	assert_eq(main.route_requests.size(), 0, "external transition is deferred out of the signal stack")
	assert_true(main.get("_training_route_pending"))
	await get_tree().process_frame
	assert_eq(main.route_requests, ["res://game/battle/causeway_default.tscn"])
	main.call("_on_training_requested", "indoor", menu)
	await get_tree().process_frame
	assert_eq(main.route_requests.size(), 1)
	assert_eq(main.game_state(), {})
	assert_null(main.get("_world_rng"))
	assert_eq(_slots(), {"save.json": "absent", "save.1.json": "absent", "save.2.json": "absent"})


func test_training_rechecks_replaced_or_hidden_menu_and_releases_rejected_latch() -> void:
	var main := _boot(true) as TrainingProbe
	var old_menu := main.current_screen() as SkeletonMenuScreen
	old_menu.show_training()
	assert_true(old_menu.request_training("causeway"))
	main.call("_open_menu")
	var current := main.current_screen() as SkeletonMenuScreen
	assert_ne(current, old_menu)
	main.call("_on_training_requested", "group", old_menu)
	await get_tree().process_frame
	assert_eq(main.route_requests.size(), 0, "the deferred request cannot route through a retired source")
	assert_false(main.get("_training_route_pending"))
	current.show_training()
	current.hide()
	main.call("_on_training_requested", "indoor", current)
	await get_tree().process_frame
	assert_eq(main.route_requests.size(), 0, "a hidden current menu does not own a live intent")
	assert_false(main.get("_training_route_pending"))
	current.show()
	assert_true(current.request_training("group"))
	await get_tree().process_frame
	assert_eq(main.route_requests, ["res://game/battle/group_trial_c02.tscn"])


func test_failed_training_transition_rearms_another_authored_route() -> void:
	var main := _boot(true) as TrainingProbe
	var menu := main.current_screen() as SkeletonMenuScreen
	menu.show_training()
	main.route_result = ERR_CANT_OPEN
	assert_true(menu.request_training("indoor"))
	await get_tree().process_frame
	assert_eq(main.route_requests, ["res://game/battle/indoor_accounts_trial.tscn"])
	assert_false(main.get("_training_route_pending"))
	main.route_result = OK
	assert_true(menu.request_training("causeway"))
	await get_tree().process_frame
	assert_eq(main.route_requests.size(), 2)
	assert_eq(main.route_requests[1], "res://game/battle/causeway_default.tscn")
	assert_eq(main.game_state(), {})
	assert_null(main.get("_world_rng"))


func test_host_refuses_training_for_actual_pending_and_future_save_without_adopting_them() -> void:
	var pending: Dictionary = SaveManager.read_envelope(OLD_PENDING)["state"]
	assert_true(World.is_valid(pending))
	assert_false(pending[World.ACTIVE_BATTLE_KEY].is_empty())
	assert_true(SaveManager.save(DIR, pending))
	var before := _slots()
	var main := _boot(true) as TrainingProbe
	var menu := main.current_screen() as SkeletonMenuScreen
	assert_false((menu.get_node("%Training") as Button).visible)
	main.call("_on_training_requested", "causeway", menu)
	await get_tree().process_frame
	assert_eq(main.route_requests.size(), 0)
	assert_eq(main.game_state(), {})
	assert_eq(_slots(), before)
	# Same isolated owner now observes an explicitly future envelope. The state
	# is valid; only its test metadata version is ahead of the current reader.
	assert_true(SaveManager.save(DIR, World.new_hex_game(43), SaveManager.CURRENT_SAVE_VERSION + 1))
	var future_before := _slots()
	main.call("_open_menu")
	menu = main.current_screen() as SkeletonMenuScreen
	assert_true((menu.get_node("%UnsupportedSave") as Label).visible)
	main.call("_on_training_requested", "group", menu)
	await get_tree().process_frame
	assert_eq(main.route_requests.size(), 0)
	assert_false(main.get("_training_route_pending"))
	assert_eq(main.game_state(), {})
	assert_null(main.get("_world_rng"))
	assert_eq(_slots(), future_before)


func test_actual_continue_commits_explicit_roster_upgrade_and_preserves_old_life_facts() -> void:
	var old: Dictionary = SaveManager.read_envelope(OLD_COMMON)["state"]
	assert_true(World.is_valid(old))
	assert_eq(old[World.QINGHE_TOWN_KEY]["life"]["schema_version"], 1)
	var plan := World.plan_expand_civil_roster(old, Layout.life_geometry())
	assert_true(plan["ok"], plan.get("diagnostic", ""))
	if not plan["ok"]:
		return
	assert_true(SaveManager.save(DIR, old))
	var before_menu := _slots()
	var main := _boot()
	assert_eq(main.game_state(), {}, "opening a saved Menu is not continuation adoption")
	assert_eq(_slots(), before_menu)
	var continue_button := main.current_screen().get_node("%Continue") as Button
	assert_true(continue_button.visible)
	continue_button.pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(main.game_state(), _expected_current_rich_town(plan["candidate_state"]))
	var expanded: Dictionary = main.game_state()[World.QINGHE_TOWN_KEY]["life"]
	var prior: Dictionary = old[World.QINGHE_TOWN_KEY]["life"]
	assert_eq(var_to_bytes(expanded["residents"].slice(0, 4)), var_to_bytes(prior["residents"]))
	assert_eq(var_to_bytes(expanded["kitchen"]), var_to_bytes(prior["kitchen"]))
	assert_eq(expanded["minute_of_day"], prior["minute_of_day"])
	assert_eq(main.game_state()[World.RNG_CURSORS_KEY], old[World.RNG_CURSORS_KEY])
	var saved: Dictionary = SaveManager.load_latest(DIR, World.save_state_migrations())
	assert_eq(saved, main.game_state())
	var committed := _slots()
	main.call("_open_menu")
	(main.current_screen().get_node("%Continue") as Button).pressed.emit()
	assert_eq(main.game_state(), saved)
	assert_eq(_slots(), committed, "idempotent ordinary Continue must not rotate a second roster upgrade")


func test_real_new_game_has_eight_source_valid_people_and_each_current_plane_binding() -> void:
	var main := _new_town()
	var town := main.current_screen() as SkeletonQingheTownScreen
	var state := main.game_state().duplicate(true)
	assert_eq(state[World.QINGHE_TOWN_KEY]["schema_version"], World.QINGHE_RESIDENT_SCHEMA_VERSION)
	assert_eq(Life.roster_ids(state[World.QINGHE_TOWN_KEY]["life"]), Catalog.EXPANDED_NPC_IDS)
	assert_true(CivilProjection.source_valid(state))
	assert_eq(CivilProjection.roster(state).size(), 8)
	var before := StateHash.of(state)
	var saved_before := _slots()
	for npc_id: String in Catalog.EXPANDED_NPC_IDS:
		assert_true(_place_near(town, state, npc_id), "real source plane proximity: " + npc_id)
		var npc := CivilProjection.npc(state, npc_id)
		var locality := town.violent_locality(npc_id)
		var dto := town.violent_target_dto(npc_id)
		assert_true(locality["visible"])
		assert_true(locality["focused"])
		assert_true(locality["same_floor"])
		assert_true(locality["reachable"])
		assert_eq(locality["target_cell"], npc["cell"])
		assert_eq(locality["target_position"], Layout.npc_position(npc))
		assert_eq(town.call("_civil_npc_visual_position", npc), Layout.npc_position(npc))
		assert_true(dto["allowed"], "actual focused current-scene target: " + npc_id)
		assert_eq(dto["target_id"], npc_id)
		assert_eq(String(dto["binding"]).length(), 64)
		assert_eq(StateHash.of((town.get("_context") as Dictionary)["state"]), before)
		var seen: Dictionary = {}
		for visible: Dictionary in town.call("_visible_npcs"):
			assert_eq(visible["site_id"], npc["site_id"])
			assert_eq(visible["floor_id"], npc["floor_id"])
			assert_false(seen.has(visible["id"]))
			seen[visible["id"]] = true
	assert_eq(town.violent_target_dto("npc.unknown"), {})
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq(_slots(), saved_before, "querying eight intents is not eight battle admissions")


func test_actual_clock_refresh_rebinds_target_but_local_animation_never_changes_world() -> void:
	var main := _new_town()
	var town := main.current_screen() as SkeletonQingheTownScreen
	var id := "npc.qinghe.a_he"
	assert_true(_place_near(town, main.game_state(), id))
	var first := town.violent_target_dto(id)
	var old_hash := StateHash.of(main.game_state())
	_ticks(main, 60)
	assert_ne(StateHash.of(main.game_state()), old_hash)
	assert_true(_place_near(town, main.game_state(), id))
	var fresh := town.violent_target_dto(id)
	assert_true(fresh["allowed"])
	assert_ne(fresh["binding"], first["binding"], "the live source minute/pose retires the old binding")
	var source_hash := StateHash.of(main.game_state())
	var saved := _slots()
	var locality := town.violent_locality(id)
	town.call("_process", 0.25)
	assert_eq(StateHash.of(main.game_state()), source_hash)
	assert_eq(_slots(), saved)
	assert_eq(town.violent_locality(id)["target_position"], locality["target_position"])
	assert_eq(town.violent_target_dto(id)["binding"], fresh["binding"])


func test_real_committed_npc_edge_keeps_frozen_visual_position_through_detail_pause() -> void:
	var main := _new_town()
	var town := main.current_screen() as SkeletonQingheTownScreen
	assert_not_null(town)
	if town == null:
		return
	# Advance the actual owner clock, never author a resident pose or movement
	# edge. Find a same-plane commute in the first eight committed minutes.
	var moving_npc: Dictionary = {}
	for _minute in 8:
		var minute_before := int(main.game_state()[World.QINGHE_TOWN_KEY]["life"]["minute_of_day"])
		_ticks(main, 60)
		assert_eq(main.game_state()[World.QINGHE_TOWN_KEY]["life"]["minute_of_day"], minute_before + 1)
		for npc: Dictionary in CivilProjection.roster(main.game_state()):
			var edges: Array = npc["civil"]["movement_edges"]
			if edges.is_empty():
				continue
			var same_plane_cardinals := true
			for edge: Dictionary in edges:
				if edge["kind"] != "cardinal" or edge["from"]["site_id"] != npc["site_id"] \
						or edge["to"]["site_id"] != npc["site_id"] \
						or edge["from"]["floor_id"] != npc["floor_id"] \
						or edge["to"]["floor_id"] != npc["floor_id"]:
					same_plane_cardinals = false
			if same_plane_cardinals:
				moving_npc = npc
				break
		if not moving_npc.is_empty():
			break
	assert_false(moving_npc.is_empty(), "production life must supply a real cardinal commute")
	if moving_npc.is_empty():
		return
	assert_true(CivilProjection.source_valid(main.game_state()))
	assert_true(_place_near(town, main.game_state(), moving_npc["id"]))
	var canonical := Layout.npc_position(moving_npc)
	assert_eq(town.violent_locality(moving_npc["id"])["target_position"], canonical)
	var source_before := StateHash.of(main.game_state())
	var saved_before := _slots()
	town.call("_process", 0.25)
	var phase_before := float(town.get("_civil_visual_phase"))
	assert_gt(phase_before, 0.0)
	assert_lt(phase_before, 1.0)
	var frozen: Vector2 = town.call("_civil_npc_visual_position", moving_npc)
	assert_ne(frozen, canonical, "this witness must be between accepted cells, not already settled")
	town.call("_open_detail", null, "Commute pause regression")
	assert_not_null(town.call("_top_modal"))
	assert_eq(town.call("_civil_npc_visual_position", moving_npc), frozen,
		"opening detail must not snap a commuting resident to the committed endpoint")
	_ticks(main, 120)
	town.call("_process", 0.75)
	assert_eq(float(town.get("_civil_visual_phase")), phase_before)
	assert_eq(town.call("_civil_npc_visual_position", moving_npc), frozen)
	assert_eq(StateHash.of(main.game_state()), source_before)
	assert_eq(_slots(), saved_before)
	town.call("_close_detail")
	assert_null(town.call("_top_modal"))
	assert_eq(town.call("_civil_npc_visual_position", moving_npc), frozen,
		"closing detail resumes from the held point without a backwards jump")
	assert_eq(town.violent_locality(moving_npc["id"])["target_position"], canonical)
	town.call("_process", 0.25)
	var resumed: Vector2 = town.call("_civil_npc_visual_position", moving_npc)
	assert_ne(resumed, frozen)
	assert_lt(resumed.distance_to(canonical), frozen.distance_to(canonical))
	town.call("_process", 0.5)
	assert_eq(town.call("_civil_npc_visual_position", moving_npc), canonical)
	assert_eq(StateHash.of(main.game_state()), source_before, "local interpolation is not a world writer")
	assert_eq(_slots(), saved_before, "modal visual resumption cannot rotate saves")


func test_context_sheet_keeps_the_actual_focused_resident_and_player_visible() -> void:
	var main := _new_town()
	var town := main.current_screen() as SkeletonQingheTownScreen
	var before := StateHash.of(main.game_state())
	var saved := _slots()
	assert_true(_place_near(town, main.game_state(), "npc.qinghe.a_he"))
	await get_tree().process_frame
	var sheet := town.get("_interaction_sheet") as Control
	assert_true(sheet.is_visible_in_tree())
	assert_eq(town.get("_near_actor_id"), "npc.qinghe.a_he")
	var npc := CivilProjection.npc(main.game_state(), "npc.qinghe.a_he")
	var target: Vector2 = town.call("_civil_npc_visual_position", npc)
	var transform := town.get_global_transform_with_canvas()
	for feet: Vector2 in [target, town.get("_player")]:
		var body := Rect2(transform * (feet - Vector2(24, 45)), Vector2(48, 48))
		assert_false(sheet.get_global_rect().intersects(body),
			"the context sheet must leave the focused bodies visible")
	assert_true(Rect2(0, 0, 640, 324).encloses(sheet.get_global_rect()),
		"the content minimum must fit above the bottom dock")
	for field: String in ["_menu", "_journal_button", "_atlas_button"]:
		assert_false(sheet.get_global_rect().intersects((town.get(field) as Control).get_global_rect()),
			"the context sheet must leave the persistent dock usable")
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq(_slots(), saved, "moving the local sheet is not a world/save writer")


func test_modal_and_retained_local_battle_presentation_discard_ordinary_clock_debt() -> void:
	var main := _new_town()
	var town := main.current_screen() as SkeletonQingheTownScreen
	_ticks(main, 59)
	var before := StateHash.of(main.game_state())
	var saved := _slots()
	town.call("_open_detail", null, "生活面板暂停检查")
	_ticks(main, 180)
	assert_true(main.civil_clock_snapshot()["paused"])
	assert_eq(main.civil_clock_snapshot()["phase"], 0)
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq(_slots(), saved)
	town.call("_close_detail")
	_ticks(main, 59)
	assert_eq(StateHash.of(main.game_state()), before)
	# This tests the real retained-Town presentation hold only, not canonical
	# battle admission or a fabricated active attempt/checkpoint.
	town.set_local_battle_presentation(true)
	_ticks(main, 180)
	assert_true(main.civil_clock_snapshot()["paused"])
	assert_eq(main.civil_clock_snapshot()["phase"], 0)
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq(_slots(), saved)
	town.set_local_battle_presentation(false)
	_ticks(main, 59)
	assert_eq(StateHash.of(main.game_state()), before)
	_ticks(main, 1)
	assert_eq(main.game_state()[World.QINGHE_TOWN_KEY]["life"]["minute_of_day"], 481)


func test_actual_commute_street_binding_materializes_current_bounded_geometry() -> void:
	var main := _new_town()
	var town := main.current_screen() as SkeletonQingheTownScreen
	_ticks(main, 600)
	var state := main.game_state().duplicate(true)
	var id := "npc.qinghe.lu_qing"
	var npc := CivilProjection.npc(state, id)
	assert_eq(npc["site_id"], "street", "ten real committed exploration minutes leave the residence")
	assert_eq(npc["floor_id"], "exterior")
	assert_true(_place_near(town, state, id))
	var locality := town.violent_locality(id)
	var dto := town.violent_target_dto(id)
	assert_true(dto["allowed"])
	var player: Vector2i = locality["player_cell"]
	var binding := {"schema_version": 2, "target_id": id, "site_id": "street",
		"floor_id": "exterior", "player_source_cell": [player.x, player.y]}
	var before := StateHash.of(state)
	var saved := _slots()
	assert_false(LocalSource.project_source(state, Layout.life_geometry(), binding).get("ok", false),
		"owned resources cannot use the historical resettable source")
	var located: Dictionary = World.plan_set_player_local_pose(state, Layout.life_geometry(), town.current_civilian_act_bookmark())
	assert_true(located.get("ok", false), str(located.get("diagnostic", "")))
	if not located.get("ok", false): return
	var bound: Dictionary = located["candidate_state"]
	var bound_hash := StateHash.of(bound)
	var projected: Dictionary = InjurySource.project_source(bound, Layout.life_geometry(), binding)
	assert_true(projected["ok"], projected.get("diagnostic", ""))
	if not projected["ok"]:
		return
	var setup: Dictionary = projected["setup_snapshot"]
	var geometry: Dictionary = setup["geometry_projection"]
	assert_eq(setup["participant_map"].get("player"), "player")
	assert_eq(setup["participant_map"].get("resident"), id)
	assert_eq(setup["resident_resources_before"], state[World.RESIDENT_RESOURCES_KEY])
	assert_eq(geometry["selection_kind"], "participant_window")
	assert_eq(geometry["source_bounds"], [0, 0, 160, 112])
	assert_lte(int(geometry["width"]), 32)
	assert_lte(int(geometry["height"]), 24)
	assert_lte(int(geometry["width"]) * int(geometry["height"]), 768)
	assert_eq(geometry["starts"]["resident"]["source_cell"], [npc["cell"].x, npc["cell"].y])
	assert_eq(geometry["starts"]["player"]["source_cell"], [player.x, player.y])
	assert_eq(StateHash.of(bound), bound_hash, "source reads the detached actual-pose candidate without mutation")
	assert_eq(StateHash.of(state), before)
	assert_eq(StateHash.of(main.game_state()), before)
	assert_eq(_slots(), saved, "source preview neither admits combat nor records crime")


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
