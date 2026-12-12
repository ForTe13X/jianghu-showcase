extends GutTest

const MAIN_SCENE := preload("res://labs/skeleton_lab/main.tscn")
const TEST_SAVE_DIR := "user://test_qinghe_post_station_ledger_saves"
const SITE := "qinghe.post_station"
const ZHAO := "npc.qinghe.zhao_yicheng"
const CABINET := Vector2i(45, 45)
const APPROACH := Vector2(712, 728)
const AUTHORED_LINE := "赵驿丞：驿路仍由世界行程作准。"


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
	DirAccess.remove_absolute(absolute)


func _boot_main() -> SkeletonMain:
	var main := MAIN_SCENE.instantiate() as SkeletonMain
	main.set_save_dir(TEST_SAVE_DIR)
	main.set_run_seed(SkeletonGameState.BASE_SEED)
	add_child_autofree(main)
	(main.current_screen().get_node("%NewGame") as Button).pressed.emit()
	main.call("_get_world_rng")
	main.call("_persist")
	return main


func _at_post_station(main: SkeletonMain, foot := APPROACH) -> SkeletonQingheTownScreen:
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.call("_enter_building", QingheTownLayout.building(SITE))
	town.set("_player", foot)
	town.call("_sync_location_projection")
	town.call("_update_actions")
	return town


func _press_e(town: SkeletonQingheTownScreen) -> void:
	var event := InputEventKey.new()
	event.pressed = true
	event.keycode = KEY_E
	town.call("_input", event)


func _snapshot(main: SkeletonMain) -> Dictionary:
	return {
		"state": StateHash.of(main.game_state()),
		"rng": (main.call("_get_world_rng") as RngService).snapshot_cursors(),
		"save": FileAccess.get_file_as_bytes(ProjectSettings.globalize_path(
			TEST_SAVE_DIR.path_join("save.json"))),
	}


func _assert_unchanged(main: SkeletonMain, before: Dictionary) -> void:
	assert_eq(_snapshot(main), before,
		"courier dialogue preserves canonical state, live RNG cursors and exact save bytes")


func test_native_cabinet_replaces_one_existing_item_without_changing_collision() -> void:
	var items := QingheTownLayout.furnishings(SITE, QingheTownLayout.FLOOR_1)
	assert_eq(items.size(), 14, "one existing cabinet is replaced; no duplicate furnishing")
	var matches := 0
	for item in items:
		if String(item.get("asset", "")) == "post_dispatch_ledger":
			matches += 1
			assert_eq(item["cell"], CABINET)
			assert_eq(int(item["art"]), 34)
	assert_eq(matches, 1)
	var source := QingheTownArt.SPECIAL_FURNITURE["post_dispatch_ledger"] as Texture2D
	assert_eq(source.get_size(), Vector2(32, 32), "approved source is imported at native size")
	assert_eq(QingheTownLayout.cell_rect(CABINET), Rect2(720, 720, 16, 16))
	assert_true(QingheTownLayout.is_solid(CABINET, SITE, QingheTownLayout.FLOOR_1))
	for cell in [Vector2i(44, 45), Vector2i(44, 44), Vector2i(41, 42)]:
		assert_false(QingheTownLayout.is_solid(cell, SITE, QingheTownLayout.FLOOR_1),
			"cabinet approaches and the partition passage remain clear")
	var entry := QingheTownLayout.building(SITE)
	var area := QingheTownLayout.footprint(entry)
	var walkable := 0
	for y in range(area.position.y, area.end.y):
		for x in range(area.position.x, area.end.x):
			if not QingheTownLayout.is_interior_solid(entry, QingheTownLayout.FLOOR_1, Vector2i(x, y)):
				walkable += 1
	assert_eq(walkable, 135, "the authored Post Station collision plane is unchanged")


func test_e_at_cabinet_keeps_authored_dialogue_and_reads_real_main_route_offer() -> void:
	var main := _boot_main()
	var town := _at_post_station(main)
	var before := _snapshot(main)
	var context: Dictionary = main.call("_town_context")
	var projected := context["town_exit_offer"] as Dictionary
	var offer := projected["offer"] as Dictionary
	var quote := offer["quote"] as Dictionary
	assert_eq(String(projected["target_id"]), "tile.qinghe.bamboo_road")
	for foot in [APPROACH, Vector2(712, 712)]:
		town.set("_player", foot)
		town.call("_sync_location_projection")
		town.call("_update_actions")
		assert_true(bool(town.call("_post_dispatch_ledger_near")))
		assert_eq(String(town.get("_near_actor_id")), ZHAO)
		assert_eq(town.call("_primary_local_action"), town.get("_talk"),
			"E uses the existing courier talk button")
		assert_eq((town.get("_proximity_label") as Label).text, "E · 向赵驿丞查问驿路")
		_press_e(town)
		assert_true((town.get("_detail") as Control).visible)
		var rendered := (town.get("_detail_text") as Label).text
		assert_string_contains(rendered, AUTHORED_LINE)
		assert_string_contains(rendered, "驿路簿 · 西门行程")
		assert_string_contains(rendered, "前往%s · 脚程%d天 · 温饱%d→%d" % [
			String(projected["target_name"]), int(quote["days_elapsed"]),
			int(offer["satiety_before"]), int(offer["satiety_after"])])
		assert_eq(town.get("_player"), foot, "reading does not move the player")
		town.call("_close_detail")
	_assert_unchanged(main, before)


func test_ordinary_courier_talk_away_and_strict_cabinet_range_remain_distinct() -> void:
	var main := _boot_main()
	var town := _at_post_station(main)
	var before := _snapshot(main)
	# First foot is exactly 24px from the cabinet but still inside Zhao's 52px range.
	for foot in [Vector2(704, 728), Vector2(712, 696)]:
		town.set("_player", foot)
		town.call("_sync_location_projection")
		town.call("_update_actions")
		assert_eq(String(town.get("_near_actor_id")), ZHAO)
		assert_false(bool(town.call("_post_dispatch_ledger_near")))
		assert_eq((town.get("_proximity_label") as Label).text,
			SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_talk"])
		_press_e(town)
		assert_true((town.get("_detail") as Control).visible)
		var rendered := (town.get("_detail_text") as Label).text
		assert_string_contains(rendered, AUTHORED_LINE)
		assert_false(rendered.contains("驿路簿"), "ordinary dialogue has no cabinet facts")
		town.call("_close_detail")
	_assert_unchanged(main, before)


func test_missing_or_invalid_projection_keeps_dialogue_without_fabricating_route_facts() -> void:
	var main := _boot_main()
	var before := _snapshot(main)
	var town := main.current_screen() as SkeletonQingheTownScreen
	for mode in ["missing", "invalid_binding", "invalid_quote"]:
		var context: Dictionary = main.call("_town_context")
		context = context.duplicate(true)
		if mode == "missing":
			context.erase("town_exit_offer")
		elif mode == "invalid_binding":
			context["town_exit_offer"]["binding"] = "tampered"
		else:
			context["town_exit_offer"]["offer"]["quote"]["days_elapsed"] = "invented"
		town.set_context(context)
		_at_post_station(main)
		assert_true(bool(town.call("_post_dispatch_ledger_near")), mode)
		_press_e(town)
		assert_true((town.get("_detail") as Control).visible)
		var rendered := (town.get("_detail_text") as Label).text
		assert_string_contains(rendered, AUTHORED_LINE)
		assert_string_contains(rendered, "驿路簿：当前行程资料不可用。")
		assert_false(rendered.contains("脚程"), "invalid data cannot become a numeric quote")
		assert_false(rendered.contains("温饱"), "invalid data cannot become a satiety quote")
		town.call("_close_detail")
	_assert_unchanged(main, before)


func test_stale_npc_range_wrong_floor_and_existing_modals_reject_cabinet_talk() -> void:
	var main := _boot_main()
	var town := _at_post_station(main)
	var before := _snapshot(main)
	var detail := town.get("_detail") as Control
	# Cabinet is within 24px, but Zhao is exactly 52px away. Do not refresh the
	# old talk selection: the handler must recheck the current visible NPC.
	town.set("_player", Vector2(712, 732))
	town.call("_sync_location_projection")
	assert_false(bool(town.call("_post_dispatch_ledger_near")))
	(town.get("_talk") as Button).pressed.emit()
	assert_false(detail.visible, "stale courier focus cannot bypass the strict NPC range")
	_at_post_station(main)
	town.set("_floor_id", QingheTownLayout.FLOOR_2)
	town.call("_sync_location_projection")
	assert_false(bool(town.call("_post_dispatch_ledger_near")))
	town.call("_on_talk")
	assert_false(detail.visible, "the cabinet has no action on a different floor")
	_at_post_station(main)
	town.call("_open_journal")
	var journal := town.get("_journal") as SkeletonQingheJournal
	assert_true(journal.visible)
	_press_e(town)
	(town.get("_talk") as Button).pressed.emit()
	assert_false(detail.visible, "neither E nor a stale button bypasses the Journal")
	assert_true(journal.visible)
	town.call("_close_journal")
	town.call("_open_detail", null, "Existing detail")
	(town.get("_talk") as Button).pressed.emit()
	assert_eq((town.get("_detail_text") as Label).text, "Existing detail",
		"talk cannot replace another active detail modal")
	_assert_unchanged(main, before)
