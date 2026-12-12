extends GutTest
## Synthetic presentation seams only. No ordinary acquisition, disk CAS or physical input claim.

const TOWN = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.tscn")
const FIELD = preload("res://labs/skeleton_lab/screens/encounter_tile_screen.tscn")
const WORLD = preload("res://labs/skeleton_lab/screens/world_screen.tscn")
const WORKSPACE = preload("res://labs/skeleton_lab/presentation/build_workspace/build_workspace.tscn")
const VIEW_FIXTURE = preload("res://tests/unit/test_build_workspace_view.gd")


func _viewport() -> SubViewport:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	return viewport


func _settle() -> void:
	for index in 3:
		await get_tree().process_frame


func _row(identity: String, label: String) -> Dictionary:
	return {"row_id": identity, "label": label, "detail": "固定词条 · 试验投影",
		"price": 5, "enabled": true, "reason": "", "quote_binding": "quote:" + identity}


func _context() -> Dictionary:
	return {"build_workspace_ready": true, "state": SkeletonGameState.new_game(43),
		"living": {"locality": {"market": true}, "rich_market": {
			"schema_version": 1, "session_id": "host:test:1", "base_binding": "base:test",
			"content_binding": "content:test", "rows": [
				_row("buy:thick", "买 铁衣履 · 厚衬"), _row("buy:quick", "买 铁衣履 · 轻缝")]}},
		"equippables": [{"id": "item.weapon.old_iron_sword", "slot": "main_hand",
			"display_name": "旧铁剑", "stat_preview": {}}]}


func _journal(context: Dictionary) -> SkeletonQingheJournal:
	var journal := SkeletonQingheJournal.new()
	journal.setup(context)
	_viewport().add_child(journal)
	return journal


func _button(root: Node, key: String) -> Button:
	for node in root.find_children("*", "Button", true, false):
		if String(node.get_meta("journal_focus_key", "")) == key:
			return node as Button
	return null


func test_market_preserves_same_name_row_quotes_and_single_press_request_identity() -> void:
	var context := _context()
	var before := StateHash.of(context)
	var journal := _journal(context)
	journal.open_living_page()
	await _settle()
	assert_not_null(_button(journal, "rich_market:buy:thick"))
	var quick := _button(journal, "rich_market:buy:quick")
	assert_not_null(quick)
	if quick == null:
		return
	var requests: Array = []
	journal.rich_market_requested.connect(func(request: Dictionary) -> void: requests.append(request))
	quick.grab_focus()
	journal.call("_reveal_action", quick)
	await _settle()
	quick.pressed.emit()
	quick.pressed.emit()
	assert_eq(requests.size(), 1, "one pending command for one row")
	if requests.is_empty():
		return
	var request: Dictionary = requests[0]
	assert_eq(request.size(), 7)
	assert_eq(request["row_id"], "buy:quick")
	assert_eq(request["quote_binding"], "quote:buy:quick")
	assert_eq(request["session_id"], "host:test:1")
	assert_eq(request["base_binding"], "base:test")
	assert_eq(request["content_binding"], "content:test")
	assert_eq(StateHash.of(context), before, "no projected state/price mutation")
	journal.setup(context)
	await _settle()
	quick = _button(journal, "rich_market:buy:quick")
	quick.grab_focus()
	journal.call("_reveal_action", quick)
	await _settle()
	quick.pressed.emit()
	assert_eq(requests.size(), 2)
	if requests.size() == 2:
		assert_ne(requests[0]["request_id"], requests[1]["request_id"])


func test_market_rejects_ambiguous_rows_and_closed_shape_forgery() -> void:
	var context := _context()
	context["living"]["rich_market"]["rows"].append(_row("buy:quick", "重复报价"))
	var journal := _journal(context)
	journal.open_living_page()
	assert_null(_button(journal, "rich_market:buy:quick"))
	assert_not_null(_button(journal, "rich_market:buy:thick"))
	context["living"]["rich_market"]["canonical_selection"] = {"kind": "instance"}
	journal.setup(context)
	await _settle()
	assert_null(_button(journal, "rich_market:buy:thick"), "unknown authority field refuses projection")
	var requests: Array = []
	journal.rich_market_requested.connect(func(request: Dictionary) -> void: requests.append(request))
	journal.call("_request_rich_market", "buy:thick")
	assert_true(requests.is_empty())


func test_strict_capability_keeps_legacy_equipment_and_ready_opener_is_intent_only() -> void:
	var context := _context()
	context["build_workspace_ready"] = "true"
	var legacy := _journal(context)
	legacy.open_equipment_page()
	assert_null(_button(legacy, "build:workspace"))
	var journal := _journal(_context())
	journal.open_equipment_page()
	var open := _button(journal, "build:workspace")
	assert_not_null(open)
	var requests: Array = []
	journal.build_workspace_requested.connect(func() -> void: requests.append(true))
	if open != null:
		open.pressed.emit()
	assert_eq(requests.size(), 1)


func test_town_workspace_suspends_then_restores_same_journal_page_and_pose() -> void:
	var context := _context()
	context["state"]["player_tile"] = QingheTownLayout.TILE_ID
	context["location_projection"] = QingheTownLayout.location_projection()
	var town := TOWN.instantiate() as SkeletonQingheTownScreen
	town.enter(context)
	_viewport().add_child(town)
	town.call("_open_journal")
	var journal := town.get("_journal") as SkeletonQingheJournal
	journal.open_equipment_page()
	var pose: Vector2 = town.get("_player")
	assert_true(town.build_workspace_context_allowed())
	var modal := Control.new()
	town.add_child(modal)
	town.set_build_workspace_open(true, modal)
	town.set_civil_time_hold(true)
	assert_false(journal.visible)
	assert_true(town.civil_time_paused())
	assert_false(town.build_workspace_context_allowed())
	town.set_build_workspace_open(false)
	town.set_civil_time_hold(false)
	await _settle()
	assert_true(journal.visible)
	assert_eq(journal.current_page(), SkeletonQingheJournal.PAGE_EQUIPMENT)
	assert_eq(town.get("_player"), pose)


func test_field_opener_and_hold_preserve_pose_and_disable_controller_run() -> void:
	var state := SkeletonGameState.new_game(43)
	state["player_tile"] = "tile.qinghe.mass_grave"
	var context := SkeletonMain.encounter_context(state)
	context["build_workspace_ready"] = true
	var field := FIELD.instantiate() as SkeletonEncounterTileScreen
	field.enter(context)
	_viewport().add_child(field)
	var requests: Array = []
	field.build_workspace_requested.connect(func() -> void: requests.append(true))
	var key := InputEventKey.new()
	key.keycode = KEY_C
	key.pressed = true
	field.call("_input", key)
	assert_eq(requests.size(), 1)
	var pose := field.player_position()
	field.set_build_workspace_open(true)
	field.set_civil_time_hold(true)
	var trigger := InputEventJoypadMotion.new()
	trigger.axis = JOY_AXIS_TRIGGER_RIGHT
	trigger.axis_value = 1.0
	field.call("_input", trigger)
	field.call("_process", 0.5)
	field.call("_input", key)
	assert_false(field.advance_actors(0.5))
	assert_eq(field.player_position(), pose)
	assert_false(field.movement_presentation()["run_requested"])
	assert_eq(requests.size(), 1)
	field.set_build_workspace_open(false)
	field.set_civil_time_hold(false)
	assert_true(field.build_workspace_context_allowed())


func test_world_refresh_retains_tab_camera_and_workspace_focus_hold() -> void:
	var state := SkeletonGameState.new_game(43)
	var context := SkeletonMain.world_context(state, {}, {})
	context["build_workspace_ready"] = true
	var world := WORLD.instantiate() as SkeletonWorldScreen
	world.enter(context)
	_viewport().add_child(world)
	world.call("_set_active_tab", 1)
	var map := world.get_node("%WorldMapPanel")
	var camera: Dictionary = map.call("camera_state")
	var modal := Control.new()
	world.add_child(modal)
	world.set_build_workspace_open(true, modal)
	assert_false(map.is_processing())
	assert_false(map.is_processing_unhandled_input())
	world.refresh_build_context(context)
	assert_false(map.is_processing())
	assert_false(map.is_processing_unhandled_input())
	assert_eq((world.get_node("%Scroll") as Control).focus_mode, Control.FOCUS_NONE)
	world.set_build_workspace_open(false)
	assert_eq(world.navigation_snapshot()["tab"], 1)
	assert_eq(map.call("camera_state"), camera)
	assert_true(map.is_processing())


func test_workspace_focus_reset_keeps_draft_and_pending_command() -> void:
	var view := WORKSPACE.instantiate() as BuildWorkspaceView
	view.configure(VIEW_FIXTURE.fixture())
	_viewport().add_child(view)
	view.set("_held", {"0:0": true})
	view.set("_axis_held", {"0:1": true})
	view.set("_pending_command", {"request_id": "test:pending"})
	var draft := view.get_draft_selection()
	view.reset_input_latches()
	assert_true((view.get("_held") as Dictionary).is_empty())
	assert_true((view.get("_axis_held") as Dictionary).is_empty())
	assert_eq(view.get_draft_selection(), draft)
	assert_eq(view.get("_pending_command"), {"request_id": "test:pending"})
