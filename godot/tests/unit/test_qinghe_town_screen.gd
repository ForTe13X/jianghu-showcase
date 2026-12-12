extends GutTest

const CivilProjection := preload("res://labs/skeleton_lab/presentation/qinghe_life_projection.gd")

var _town: SkeletonQingheTownScreen
var _test_save_dir := ""

func after_each() -> void:
	await get_tree().process_frame
	if not _test_save_dir.is_empty():
		_remove_test_dir(ProjectSettings.globalize_path(_test_save_dir))
		_test_save_dir = ""

func _remove_test_dir(abs_dir: String) -> void:
	if not DirAccess.dir_exists_absolute(abs_dir):
		return
	var da := DirAccess.open(abs_dir)
	if da == null:
		return
	for file_name in da.get_files():
		da.remove(file_name)
	for subdir in da.get_directories():
		_remove_test_dir(abs_dir.path_join(subdir))
	DirAccess.remove_absolute(abs_dir)

func _dispatch_interact_input() -> void:
	var press := InputEventKey.new()
	press.keycode = KEY_E
	press.pressed = true
	_town.get_viewport().push_input(press, true)
	var release := InputEventKey.new()
	release.keycode = KEY_E
	release.pressed = false
	_town.get_viewport().push_input(release, true)

func _dispatch_movement_input(keycode: Key, physical_keycode: Key = KEY_NONE, echo := false) -> void:
	var press := InputEventKey.new()
	press.keycode = keycode
	press.physical_keycode = physical_keycode
	press.pressed = true
	press.echo = echo
	_town.get_viewport().push_input(press, true)
	var release := InputEventKey.new()
	release.keycode = keycode
	release.physical_keycode = physical_keycode
	release.pressed = false
	_town.get_viewport().push_input(release, true)


func _dispatch_accept_input() -> void:
	var press := InputEventAction.new()
	press.action = "ui_accept"
	press.pressed = true
	_town.get_viewport().push_input(press, true)
	var release := InputEventAction.new()
	release.action = "ui_accept"
	release.pressed = false
	_town.get_viewport().push_input(release, true)


func _find_button(root: Node, text_part: String) -> Button:
	for node in root.find_children("*", "Button", true, false):
		var button := node as Button
		if button != null and button.text.contains(text_part):
			return button
	return null


func _all_control_text(root: Node) -> String:
	var lines: Array[String] = []
	for node in root.find_children("*", "Label", true, false):
		lines.append(String((node as Label).text))
	for node in root.find_children("*", "Button", true, false):
		lines.append(String((node as Button).text))
	return "\n".join(lines)


func _with_town_projection(context: Dictionary) -> Dictionary:
	var result := context.duplicate(true)
	var state_v: Variant = result.get("state", null)
	if state_v is Dictionary:
		(state_v as Dictionary)["player_tile"] = QingheTownLayout.TILE_ID
		if not (state_v as Dictionary).has("current_day"):
			(state_v as Dictionary)["current_day"] = 1
	result["location_projection"] = QingheTownLayout.location_projection()
	return result


func _npc(npc_id: String) -> Dictionary:
	for npc in QingheTownLayout.NPCS:
		if String(npc["id"]) == npc_id:
			return npc
	return {}


func _stand_with_npc(npc_id: String) -> void:
	var npc := _npc(npc_id)
	_town.call("_enter_building", QingheTownLayout.building(npc["site_id"]))
	_town.set("_player", QingheTownLayout.npc_position(npc))
	_town.call("_update_actions")


func _journal_context() -> Dictionary:
	return _with_town_projection({
		"state": {
			"current_day": 3,
			"player": {"stats": {"hp": 68, "attack": 24, "defense": 12, "speed": 14,
				"evasion": 8, "inner": 60, "stamina": 0}, "hp_max": 120,
				"loadout_id": SkeletonGameState.PLAYER_LOADOUT},
			"record": {"wins": 1, "losses": 0, "loss_streak": 0, "defeated": {"npc.qinghe.rival": 1}},
			"inventory": {"owned": {"item.weapon.old_iron_sword": 1, "item.consumable.jinchuang_yao": 2},
				"equipped": {}, "learned_skills": []},
		},
		"scavenge_receipt": "搜得：金疮药",
		"equipped_rows": [
			{"slot": "main_hand", "id": "", "display_name": "", "stat_preview": {}},
			{"slot": "off_hand", "id": "", "display_name": "", "stat_preview": {}},
			{"slot": "armor", "id": "", "display_name": "", "stat_preview": {}},
			{"slot": "accessory", "id": "", "display_name": "", "stat_preview": {}},
			{"slot": "trinket", "id": "", "display_name": "", "stat_preview": {}},
		],
		"equippables": [{"id": "item.weapon.old_iron_sword", "display_name": "旧铁剑",
			"slot": "main_hand", "stat_preview": {}}],
		"inventory_rows": [
			{"id": "item.consumable.jinchuang_yao", "display_name": "金疮药", "count": 2},
			{"id": "item.weapon.old_iron_sword", "display_name": "旧铁剑", "count": 1},
		],
		"consumables": [{"id": "item.consumable.jinchuang_yao", "display_name": "金疮药",
			"count": 2, "heal": 30, "satiety": 0, "waste": 0, "satiety_waste": 0,
		"is_food": false, "hp_before": 42, "hp_after": 72, "hp_cap": 120,
		"satiety_before": 100, "satiety_after": 100, "satiety_cap": 100, "usable": true}],
	})


## Only the two retained definition-ID equipment consumers call this fixture.
## Keep current geography/life via public plans, without stripping a V2 pair.
func _boot_historical_equipment_town(save_dir: String) -> SkeletonMain:
	var state := SkeletonGameState.new_game(4242)
	var expanded: Variant = SkeletonGameState.plan_qinghe_hex_expansion(state)
	assert_true(expanded is Dictionary)
	if not expanded is Dictionary: return null
	state = expanded["candidate_state"]
	var civil := SkeletonGameState.plan_upgrade_civil_life(state)
	assert_true(civil["ok"], str(civil.get("diagnostic", "")))
	if not civil["ok"]: return null
	state = civil["candidate_state"]
	assert_true(LtInventory.is_valid(state[SkeletonGameState.INVENTORY_KEY]))
	assert_false(state.has(SkeletonGameState.MARTIAL_BUILD_KEY))
	assert_eq(state["world"]["tiles"].size(), 19)
	assert_eq(state[SkeletonGameState.QINGHE_TOWN_KEY]["schema_version"], SkeletonGameState.QINGHE_CIVIL_SCHEMA_VERSION)
	assert_true(SkeletonGameState.is_valid(state))
	var saved := SaveManager.save(save_dir, state)
	assert_true(saved)
	if not saved: return null
	# Preserve the first durable Town2/four-life image; Continue adopts population.
	assert_eq(SaveManager.load_latest(save_dir, SkeletonGameState.save_state_migrations()), state)
	var input_image := var_to_bytes(state)
	var roster_plan := SkeletonGameState.plan_expand_civil_roster(state, QingheTownLayout.life_geometry())
	assert_true(roster_plan.get("ok", false), roster_plan.get("diagnostic", ""))
	assert_eq(var_to_bytes(state), input_image)
	assert_eq(SaveManager.load_latest(save_dir, SkeletonGameState.save_state_migrations()), state,
		"the detached population plan cannot publish a save")
	if not roster_plan.get("ok", false): return null
	assert_false(roster_plan.get("already_upgraded", true))
	assert_eq(roster_plan["pre_state_hash"], StateHash.of(state))
	assert_true(roster_plan.get("candidate_state") is Dictionary)
	if not roster_plan.get("candidate_state") is Dictionary: return null
	var expected: Dictionary = roster_plan["candidate_state"]
	assert_true(SkeletonGameState.is_valid(expected))
	assert_eq(expected[SkeletonGameState.QINGHE_TOWN_KEY]["schema_version"], SkeletonGameState.QINGHE_EXPANDED_CIVIL_SCHEMA_VERSION)
	var old_life: Dictionary = state[SkeletonGameState.QINGHE_TOWN_KEY]["life"]
	var next_life: Dictionary = expected[SkeletonGameState.QINGHE_TOWN_KEY]["life"]
	assert_eq(old_life["schema_version"], 1)
	assert_eq(next_life["schema_version"], 2)
	assert_eq(next_life["residents"].size(), 8)
	assert_eq(var_to_bytes(next_life["residents"].slice(0, 4)), var_to_bytes(old_life["residents"]))
	assert_eq(var_to_bytes(next_life["kitchen"]), var_to_bytes(old_life["kitchen"]))
	assert_eq(next_life["minute_of_day"], old_life["minute_of_day"])
	var unchanged := expected.duplicate(true)
	unchanged[SkeletonGameState.QINGHE_TOWN_KEY] = state[SkeletonGameState.QINGHE_TOWN_KEY].duplicate(true)
	assert_eq(unchanged, state, "every non-Town canonical fact remains the historical owner image")
	assert_true(LtInventory.is_valid(expected[SkeletonGameState.INVENTORY_KEY]))
	assert_false(expected.has(SkeletonGameState.MARTIAL_BUILD_KEY))
	var main := SkeletonMain.new()
	main.set_save_dir(save_dir)
	main.set_run_seed(4242)
	add_child_autofree(main)
	var continue_button := main.current_screen().get_node("%Continue") as Button
	assert_false(continue_button.disabled, "the actual saved historical world is available before Main mounts")
	continue_button.pressed.emit()
	assert_eq(main.game_state(), expected, "real Continue adopts population and preserves the historical owner")
	assert_eq(SaveManager.load_latest(save_dir, SkeletonGameState.save_state_migrations()), expected)
	assert_eq(var_to_bytes(state), input_image)
	return main

func before_each() -> void:
	_town = preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.tscn").instantiate()
	add_child_autofree(_town)

func test_town_is_bounded_and_exposes_real_interaction_controls() -> void:
	assert_eq(SkeletonScreen.TOWN, "qinghe_town")
	assert_not_null(_town.get_node_or_null("Camera2D"))
	assert_not_null(_town.get_node_or_null("HUD"))
	assert_eq(SkeletonQingheTownScreen.MAP_SIZE, Vector2(2560, 1792))
	assert_true(_town.has_method("_hits_wall"))
	assert_false(bool(_town.call("_inside_map", Vector2(-1, 100))))
	assert_true(bool(_town.call("_hits_wall", Vector2(5, 5))))


func test_projection_transitions_require_explicit_well_typed_town_context() -> void:
	var tile_id := QingheTownLayout.TILE_ID
	var valid_context := _with_town_projection({"state": {}})
	var malformed_arms := [
		{"name": "missing state", "context": {"location_projection": {"tile_id": tile_id}}},
		{"name": "non-dictionary state", "context": {"state": [], "location_projection": {"tile_id": tile_id}}},
		{"name": "missing player_tile", "context": {"state": {}, "location_projection": {"tile_id": tile_id}}},
		{"name": "malformed player_tile", "context": {"state": {"player_tile": 7}, "location_projection": {"tile_id": tile_id}}},
		{"name": "away player_tile", "context": {"state": {"player_tile": "tile.qinghe.outskirts"}, "location_projection": {"tile_id": tile_id}}},
		{"name": "missing location_projection", "context": {"state": {"player_tile": tile_id}}},
		{"name": "non-dictionary location_projection", "context": {"state": {"player_tile": tile_id}, "location_projection": []}},
		{"name": "missing projection tile_id", "context": {"state": {"player_tile": tile_id}, "location_projection": {}}},
		{"name": "malformed projection tile_id", "context": {"state": {"player_tile": tile_id}, "location_projection": {"tile_id": 7}}},
		{"name": "away projection tile_id", "context": {"state": {"player_tile": tile_id}, "location_projection": {"tile_id": "tile.qinghe.outskirts"}}},
	]
	var entry: Dictionary = QingheTownLayout.BUILDINGS[0]
	watch_signals(_town)
	for arm in malformed_arms:
		_town.set_context(valid_context)
		_town.call("_open_journal")
		assert_true((_town.get("_journal") as Control).visible, "valid journal precondition")
		_town.set_context(arm["context"])
		assert_false(bool(_town.call("_projection_allowed")), "%s must fail closed" % arm["name"])
		assert_true(_town.location_projection().is_empty(), "%s must expose no projection" % arm["name"])
		assert_false((_town.get("_hud_layer") as CanvasLayer).visible, "%s must hide all town HUD" % arm["name"])
		assert_eq((_town.get("_location") as Label).text, "", "%s must clear town header" % arm["name"])
		assert_eq((_town.get("_hint") as Label).text, "", "%s must clear town hint" % arm["name"])
		assert_false((_town.get("_journal") as Control).visible, "%s must close journal" % arm["name"])
		_town.call("_open_journal")
		assert_false((_town.get("_journal") as Control).visible, "%s cannot reopen journal" % arm["name"])
		var before_position := Vector2(_town.get("_player"))
		assert_false(bool(_town.call("_try_move", Vector2.RIGHT * QingheTownLayout.CELL_SIZE)),
			"%s must not move" % arm["name"])
		assert_eq(Vector2(_town.get("_player")), before_position, "%s must preserve position" % arm["name"])
		_town.call("_enter_building", entry)
		assert_eq(String(_town.get("_site_id")), QingheTownLayout.SITE_STREET,
			"%s must not enter a building" % arm["name"])
		assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_EXTERIOR,
			"%s must not change floor" % arm["name"])
		_town.call("_on_scavenge")
		_town.call("_on_rival")
		_town.call("_forward_equip_requested", "item.weapon.old_iron_sword")
		_town.call("_forward_unequip_requested", "main_hand")
		_town.call("_forward_consume_requested", "item.consumable.jinchuang_yao")
		(_town.get("_menu") as Button).pressed.emit()
		assert_signal_emit_count(_town, "town_scavenge_requested", 0, "%s emits no scavenge intent" % arm["name"])
		assert_signal_emit_count(_town, "rival_requested", 0, "%s emits no rival intent" % arm["name"])
		assert_signal_emit_count(_town, "equip_requested", 0, "%s emits no equip intent" % arm["name"])
		assert_signal_emit_count(_town, "unequip_requested", 0, "%s emits no unequip intent" % arm["name"])
		assert_signal_emit_count(_town, "consume_requested", 0, "%s emits no consume intent" % arm["name"])
		assert_signal_emit_count(_town, "navigate_requested", 0, "%s emits no navigation intent" % arm["name"])
	var malformed_active_arms := [
		{"name": "missing active tile_id", "projection": {}},
		{"name": "malformed active tile_id", "projection": {"tile_id": 7}},
		{"name": "away active tile_id", "projection": {"tile_id": "tile.qinghe.outskirts"}},
	]
	for arm in malformed_active_arms:
		_town.set_context(valid_context)
		_town.set("_location_projection", arm["projection"])
		var before_position := Vector2(_town.get("_player"))
		assert_false(bool(_town.call("_projection_allowed")), "%s must fail closed" % arm["name"])
		assert_false(bool(_town.call("_try_move", Vector2.RIGHT * 8.0)), "%s must not move" % arm["name"])
		assert_eq(Vector2(_town.get("_player")), before_position)
	_town.set_context(valid_context)
	assert_true(bool(_town.call("_projection_allowed")), "explicit town context remains valid")
	assert_true((_town.get("_hud_layer") as CanvasLayer).visible)
	_town.call("_enter_building", entry)
	assert_eq(String(_town.get("_site_id")), String(entry["id"]))
	assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_1)


func test_swept_movement_rejects_exact_partition_tunnel_and_preserves_large_valid_steps() -> void:
	_town.set_context(_with_town_projection({"state": {}}))
	var road_start := Vector2(_town.get("_player"))
	assert_true(bool(_town.call("_try_move", Vector2.RIGHT * 48.0)),
		"large unobstructed deltas remain valid")
	assert_eq(Vector2(_town.get("_player")), road_start + Vector2.RIGHT * 48.0)
	_town.set("_site_id", QingheTownLayout.SITE_STREET)
	_town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	_town.set("_player", QingheTownLayout.cell_center(Vector2i(75, 34)))
	_town.call("_sync_location_projection")
	assert_true(bool(_town.call("_try_move", Vector2.DOWN * 32.0)),
		"a swept large delta may enter through the declared public door")
	assert_eq(String(_town.get("_site_id")), "qinghe.six_doors")
	assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_1)
	assert_eq(QingheTownLayout.pixel_cell(Vector2(_town.get("_player"))), Vector2i(75, 36),
		"door transition preserves authored local coordinates")
	var yun := QingheTownLayout.building("qinghe.yunshang_cloth")
	_town.call("_enter_building", yun)
	var tunnel_start := QingheTownLayout.cell_center(Vector2i(14, 6))
	_town.set("_player", tunnel_start)
	assert_true(QingheTownLayout.is_solid(Vector2i(15, 6), String(yun["id"]), QingheTownLayout.FLOOR_1))
	assert_false(QingheTownLayout.is_solid(Vector2i(16, 6), String(yun["id"]), QingheTownLayout.FLOOR_1))
	assert_false(bool(_town.call("_try_move", Vector2.RIGHT * 32.0)),
		"destination-only collision must not tunnel across the one-cell Yunshang partition")
	assert_eq(Vector2(_town.get("_player")), tunnel_start, "rejected swept movement is atomic")


## ADR-0017 镜头契约：镜头是三个已声明输入的**纯函数**（站位 / 朝向 / 是否在室内），
## 顺序钉死为 偏移 → 夹紧 → 取整。先夹紧会让前瞻把视野推出镇外；先取整会让边界上的
## 像素画面落在半像素上。本条同时守着"同样的输入必得同样的输出"。
func test_camera_is_a_pure_function_clamped_then_rounded() -> void:
	var probe := QingheTownLayout.cell_center(Vector2i(40, 28))
	for row in [0, 1, 2, 3]:
		for indoors in [false, true]:
			var once := SkeletonQingheTownScreen.camera_target(probe, row, indoors)
			assert_eq(SkeletonQingheTownScreen.camera_target(probe, row, indoors), once,
				"同样的输入必须给同样的镜头位置")
			assert_eq(once, once.round(), "镜头必须落在整数像素上")
			var half := QingheTownLayout.VIEWPORT_SIZE / 2.0
			var maximum := QingheTownLayout.MAP_SIZE - half
			assert_true(once.x >= half.x and once.x <= maximum.x, "镜头越出了地图左右边界 %s" % once)
			assert_true(once.y >= half.y and once.y <= maximum.y, "镜头越出了地图上下边界 %s" % once)
	# 越界的朝向值绕回，不炸。
	assert_eq(SkeletonQingheTownScreen.camera_target(probe, 7, false),
		SkeletonQingheTownScreen.camera_target(probe, 3, false))
	# 非有限坐标回落到出生点，而不是把镜头扔到无穷远。
	var broken := SkeletonQingheTownScreen.camera_target(Vector2(NAN, INF), 0, false)
	assert_eq(broken, broken.round())
	# 室外看向的是"要走进去的地方"：朝下时镜头比人低，朝上时比人高。
	var facing_down := SkeletonQingheTownScreen.camera_target(probe, 0, false)
	var facing_up := SkeletonQingheTownScreen.camera_target(probe, 3, false)
	assert_gt(facing_down.y, facing_up.y, "前瞻必须跟着朝向走")
	# 边界上前瞻不得把视野推出镇外——这正是"先夹紧"会漏掉的那一格。
	var west_edge := QingheTownLayout.cell_center(Vector2i(0, 28))
	assert_eq(SkeletonQingheTownScreen.camera_target(west_edge, 1, false).x,
		QingheTownLayout.VIEWPORT_SIZE.x / 2.0, "朝西走到镇口，镜头仍贴在左边界上")
	# 室内不做前瞻（房间比视口小，转个身整间屋子会滑走），只做固定抬高。
	# 取驿站里一格：它离地图上下边界都够远，夹紧不会把抬高吃掉（云裳布庄那间在最北，
	# 镜头本来就贴着上边界，抬高量会被夹没——量不出性质的探针等于没量）。
	var room := QingheTownLayout.cell_center(Vector2i(41, 42))
	var indoor_down := SkeletonQingheTownScreen.camera_target(room, 0, true)
	assert_eq(SkeletonQingheTownScreen.camera_target(room, 2, true), indoor_down,
		"室内镜头不随朝向移动")
	assert_lt(indoor_down.y, SkeletonQingheTownScreen.camera_target(room, 0, false).y,
		"室内镜头应抬高，好让剖面的北墙进画")


func test_door_transition_validates_the_complete_sweep_before_committing() -> void:
	_town.set_context(_with_town_projection({"state": {}}))
	_town.set("_site_id", QingheTownLayout.SITE_STREET)
	_town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	_town.set("_player", QingheTownLayout.cell_center(Vector2i(75, 34)))
	_town.call("_sync_location_projection")
	_town.call("_sync_camera")
	_town.call("_update_actions")
	var start := Vector2(_town.get("_player"))
	var camera_before := (_town.get("_camera") as Camera2D).position
	var projection_before := _town.location_projection()
	var near_kind_before := String(_town.get("_near_kind"))
	var near_actor_before := String(_town.get("_near_actor_id"))
	assert_false(bool(_town.call("_try_move", Vector2.DOWN * 48.0)),
		"a door encountered before a solid terminal cell must not commit early")
	assert_eq(Vector2(_town.get("_player")), start, "overshoot rejection preserves position")
	assert_eq(String(_town.get("_site_id")), QingheTownLayout.SITE_STREET)
	assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_EXTERIOR)
	assert_eq(String(_town.get("_transition")), "none")
	assert_eq((_town.get("_camera") as Camera2D).position, camera_before,
		"overshoot rejection preserves the camera")
	assert_eq(String(_town.get("_near_kind")), near_kind_before,
		"overshoot rejection preserves the available action kind")
	assert_eq(String(_town.get("_near_actor_id")), near_actor_before,
		"overshoot rejection preserves the available actor")
	assert_eq(_town.location_projection(), projection_before,
		"overshoot rejection preserves the public projection atomically")
	assert_true(bool(_town.call("_try_move", Vector2.DOWN * 32.0)),
		"a complete sweep ending on the declared door still transitions")
	assert_eq(String(_town.get("_site_id")), "qinghe.six_doors")
	assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_1)
	assert_eq(QingheTownLayout.pixel_cell(Vector2(_town.get("_player"))), Vector2i(75, 36))


func test_supercover_rejects_short_diagonal_partition_crossings_without_side_effects() -> void:
	_town.set_context(_with_town_projection({"state": {}}))
	var yun := QingheTownLayout.building("qinghe.yunshang_cloth")
	_town.call("_enter_building", yun)
	var exact_start := Vector2(239, 155)
	_town.set("_player", exact_start)
	_town.call("_sync_camera")
	_town.call("_update_actions")
	var exact_camera := (_town.get("_camera") as Camera2D).position
	var exact_near_kind := String(_town.get("_near_kind"))
	assert_eq(QingheTownLayout.pixel_cell(exact_start), Vector2i(14, 9))
	assert_eq(QingheTownLayout.pixel_cell(exact_start + Vector2(5, 5)), Vector2i(15, 10))
	assert_true(QingheTownLayout.is_solid(Vector2i(15, 9), String(yun["id"]), QingheTownLayout.FLOOR_1))
	assert_false(bool(_town.call("_try_move", Vector2(5, 5))),
		"a sub-cell diagonal must not cut through the Yunshang partition")
	assert_eq(Vector2(_town.get("_player")), exact_start, "rejected diagonal movement preserves position")
	assert_eq((_town.get("_camera") as Camera2D).position, exact_camera,
		"rejected diagonal movement preserves the camera")
	assert_eq(String(_town.get("_near_kind")), exact_near_kind,
		"rejected diagonal movement preserves available actions")
	_town.set("_player", exact_start)
	assert_false(bool(_town.call("_try_move", Vector2(5, 24.9999375))),
		"the exact near-corner REFUTE vector must reject instead of collapsing two events")
	assert_eq(Vector2(_town.get("_player")), exact_start)

	# This equivalent endpoint-open arm isolates the ordering defect: the segment
	# spends a small but non-zero interval in solid (15, 9), so approximate event
	# equality would incorrectly jump straight from (14, 9) to open (15, 10).
	var near_corner_start := Vector2(239, 159)
	var near_corner_offset := Vector2(5, 4.9999875)
	_town.set("_player", near_corner_start)
	assert_false(QingheTownLayout.is_solid(
		QingheTownLayout.pixel_cell(near_corner_start + near_corner_offset),
		String(yun["id"]), QingheTownLayout.FLOOR_1))
	assert_false(bool(_town.call("_try_move", near_corner_offset)),
		"non-zero near-corner intervals must never be rounded into exact corner ties")
	assert_eq(Vector2(_town.get("_player")), near_corner_start)
	var near_corner_finish := near_corner_start + near_corner_offset
	_town.set("_player", near_corner_finish)
	assert_false(bool(_town.call("_try_move", -near_corner_offset)),
		"the mirrored near-corner ordering must reject in the negative direction")
	assert_eq(Vector2(_town.get("_player")), near_corner_finish)

	# The half-open cell convention assigns a point on y=160 to row 10; moving
	# upward enters row 9 immediately, so the mirrored crossing is also blocked.
	var mirrored_start := Vector2(244, 160)
	_town.set("_player", mirrored_start)
	_town.call("_sync_camera")
	_town.call("_update_actions")
	var mirrored_camera := (_town.get("_camera") as Camera2D).position
	assert_false(bool(_town.call("_try_move", Vector2(-5, -5))),
		"negative-direction diagonal movement must inspect the immediately entered row")
	assert_eq(Vector2(_town.get("_player")), mirrored_start)
	assert_eq((_town.get("_camera") as Camera2D).position, mirrored_camera)

	var open_start := Vector2(239, 162)
	_town.set("_player", open_start)
	assert_false(QingheTownLayout.is_solid(Vector2i(14, 10), String(yun["id"]), QingheTownLayout.FLOOR_1))
	assert_false(QingheTownLayout.is_solid(Vector2i(15, 10), String(yun["id"]), QingheTownLayout.FLOOR_1))
	assert_true(bool(_town.call("_try_move", Vector2(5, 5))),
		"an equally short diagonal through open cells remains valid")
	assert_eq(Vector2(_town.get("_player")), open_start + Vector2(5, 5))
	var stable_position := Vector2(_town.get("_player"))
	var stable_camera := (_town.get("_camera") as Camera2D).position
	assert_true(bool(_town.call("_try_move", Vector2.ZERO)), "zero movement is a stable valid no-op")
	assert_eq(Vector2(_town.get("_player")), stable_position)
	assert_eq((_town.get("_camera") as Camera2D).position, stable_camera)

	# Exact corner ties enter only the diagonal target. Cell (15, 9) is solid,
	# but the segment touches its corner with zero interior length and must not
	# invent that orthogonal neighbour under the half-open convention.
	var corner_start := QingheTownLayout.cell_center(Vector2i(14, 9))
	_town.set("_player", corner_start)
	assert_true(QingheTownLayout.is_solid(Vector2i(15, 9), String(yun["id"]), QingheTownLayout.FLOOR_1))
	assert_false(QingheTownLayout.is_solid(Vector2i(15, 10), String(yun["id"]), QingheTownLayout.FLOOR_1))
	assert_true(bool(_town.call("_try_move", Vector2(16, 16))),
		"an exact corner crossing must not invent an orthogonal solid-cell hit")
	assert_eq(Vector2(_town.get("_player")), corner_start + Vector2(16, 16))

	# This longer asymmetric ratio reaches x=240 and y=160 at the same exact
	# mathematical event. Repeated floating t_max accumulation can drift at the
	# terminal corner and incorrectly append solid (15, 9) before open (15, 10).
	var accumulated_corner_start := Vector2(161, 145)
	var accumulated_corner_offset := Vector2(79, 15)
	var accumulated_corner_finish := accumulated_corner_start + accumulated_corner_offset
	_town.set("_player", accumulated_corner_start)
	assert_eq(QingheTownLayout.pixel_cell(accumulated_corner_start), Vector2i(10, 9))
	assert_eq(QingheTownLayout.pixel_cell(accumulated_corner_finish), Vector2i(15, 10))
	assert_true(QingheTownLayout.is_solid(Vector2i(15, 9), String(yun["id"]), QingheTownLayout.FLOOR_1))
	assert_true(bool(_town.call("_try_move", accumulated_corner_offset)),
		"an accumulated exact corner must advance both axes without a phantom wall hit")
	assert_eq(Vector2(_town.get("_player")), accumulated_corner_finish)
	assert_true(bool(_town.call("_try_move", -accumulated_corner_offset)),
		"the reverse exact corner starts with one zero-time diagonal event")
	assert_eq(Vector2(_town.get("_player")), accumulated_corner_start)

func test_swept_fractional_endpoints_preserve_the_actual_segment_and_atomic_rejection() -> void:
	# Vector2 components are float32 in the official build. Subtracting them into
	# another Vector2 rounds the segment a second time and can skip a real wall.
	var start := Vector2(173.7413330078125, 115.10501861572266)
	var offset := Vector2(71.53805541992188, 152.12127685546875)
	var finish := start + offset
	var entry := QingheTownLayout.building("qinghe.yunshang_cloth")
	for arm in [{"start": start, "offset": offset}, {"start": finish, "offset": -offset}]:
		_town.set_context(_with_town_projection({"state": {}}))
		_town.call("_enter_building", entry)
		_town.set("_player", arm["start"])
		_town.call("_sync_location_projection")
		_town.call("_update_actions")
		var old_position := Vector2(_town.get("_player"))
		var old_projection := _town.location_projection().duplicate(true)
		var old_camera := (_town.get("_camera") as Camera2D).position
		var old_near := String(_town.get("_near_kind"))
		var old_focus := _town.get_viewport().gui_get_focus_owner()
		assert_true(QingheTownLayout.is_solid(Vector2i(15, 15), "qinghe.yunshang_cloth", QingheTownLayout.FLOOR_1))
		assert_false(bool(_town.call("_try_move", arm["offset"])), "non-zero wall interval must reject")
		assert_eq(Vector2(_town.get("_player")), old_position, "rejection preserves position")
		assert_eq(_town.location_projection(), old_projection, "rejection preserves projection")
		assert_eq((_town.get("_camera") as Camera2D).position, old_camera, "rejection preserves camera")
		assert_eq(String(_town.get("_near_kind")), old_near, "rejection preserves available action")
		assert_same(_town.get_viewport().gui_get_focus_owner(), old_focus, "rejection preserves focus")


func test_swept_movement_rejects_pixel_domain_overflow_before_cell_conversion() -> void:
	for offset in [Vector2(-68719476736.0, 0), Vector2(68719476736.0, 0),
			Vector2(0, -68719476736.0), Vector2(0, 68719476736.0),
			Vector2(1.0e30, 0), Vector2(-1.0e30, 0), Vector2(INF, 0), Vector2(NAN, 0)]:
		_town.set_context(_with_town_projection({"state": {}}))
		_town.set("_player", QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL))
		_town.call("_sync_location_projection")
		_town.call("_update_actions")
		var old_position := Vector2(_town.get("_player"))
		var old_projection := _town.location_projection().duplicate(true)
		var old_camera := (_town.get("_camera") as Camera2D).position
		assert_false(bool(_town.call("_try_move", offset)), "invalid pixel domain must not wrap into a valid cell")
		assert_eq(Vector2(_town.get("_player")), old_position)
		assert_eq(_town.location_projection(), old_projection)
		assert_eq((_town.get("_camera") as Camera2D).position, old_camera)
	for point in [Vector2(-68719476736.0, 456), Vector2(INF, 456), Vector2(NAN, 456)]:
		assert_false(bool(_town.call("_inside_map", point)), "invalid input must reject before integer conversion")


func test_atomic_wasd_and_arrow_presses_move_without_button_focus_navigation() -> void:
	_town.set_context(_with_town_projection({"state": {}}))
	var menu := _town.get("_menu") as Button
	assert_same(_town.get_viewport().gui_get_focus_owner(), menu)
	var start := Vector2(_town.get("_player"))
	_dispatch_movement_input(KEY_A, KEY_A)
	assert_eq(Vector2(_town.get("_player")), start + Vector2.LEFT * SkeletonQingheTownScreen.KEY_NUDGE_DISTANCE)
	assert_eq(int(_town.get("_facing_row")), 1)
	assert_same(_town.get_viewport().gui_get_focus_owner(), menu, "movement keys must not navigate the focused button")
	_dispatch_movement_input(KEY_RIGHT, KEY_W)
	assert_eq(Vector2(_town.get("_player")), start)
	assert_eq(int(_town.get("_facing_row")), 2)
	assert_ne(int(_town.get("_facing_row")), 3, "logical arrow input must not be replaced by a platform physical scan code")
	assert_same(_town.get_viewport().gui_get_focus_owner(), menu)

func test_atomic_movement_ignores_echo_and_uses_the_same_collision_gate() -> void:
	_town.set_context(_with_town_projection({"state": {}}))
	var start := Vector2(_town.get("_player"))
	_dispatch_movement_input(KEY_A, KEY_A, true)
	assert_eq(Vector2(_town.get("_player")), start, "OS key repeat must not add duplicate nudges")
	var boundary_start := Vector2(17, QingheTownLayout.cell_center(Vector2i(1, 10)).y)
	_town.set("_player", boundary_start)
	_dispatch_movement_input(KEY_LEFT)
	assert_eq(Vector2(_town.get("_player")), boundary_start,
		"atomic input must respect the map boundary")
	_town.set("_player", QingheTownLayout.cell_center(Vector2i(7, 6)))
	_dispatch_movement_input(KEY_RIGHT, KEY_RIGHT)
	assert_eq(Vector2(_town.get("_player")), QingheTownLayout.cell_center(Vector2i(7, 6)),
		"atomic input must respect authored walls")

func test_wasd_and_action_axes_share_one_normalized_continuous_movement_axis() -> void:
	assert_eq(Vector2(_town.call("_combine_movement_axes", Vector2.ZERO, Vector2.LEFT)), Vector2.LEFT)
	assert_eq(Vector2(_town.call("_combine_movement_axes", Vector2.UP, Vector2.ZERO)), Vector2.UP)
	var diagonal := Vector2(_town.call("_combine_movement_axes", Vector2.LEFT, Vector2.UP))
	assert_almost_eq(diagonal.length(), 1.0, 0.0001)
	assert_lt(diagonal.x, 0.0)
	assert_lt(diagonal.y, 0.0)


func test_journal_is_one_town_overlay_with_seven_truthful_pages_and_ledger() -> void:
	var context := _journal_context()
	_town.set_context(context)
	var equip_ids: Array[String] = []
	var consume_ids: Array[String] = []
	_town.equip_requested.connect(func(item_id: String) -> void: equip_ids.append(item_id))
	_town.consume_requested.connect(func(item_id: String) -> void: consume_ids.append(item_id))
	var start := Vector2(_town.get("_player"))
	_town.call("_open_journal")
	var journal := _town.get("_journal") as SkeletonQingheJournal
	assert_true(journal.visible)
	var text := _all_control_text(journal)
	for expected in ["角色·属性", "装备", "背包", "生活", "车队出行", "最近落账",
			"设置", "气血 68 / 120", "胜 1 · 负 0"]:
		assert_true(text.contains(expected), "journal must expose '%s'" % expected)
	assert_eq((journal.get("_tab_buttons") as Array).size(), 7)
	assert_false(text.contains("行迹 · 第 3 日"), "ledger prose stays off the default role page")
	Input.action_press("ui_left")
	_town.call("_process", 0.5)
	Input.action_release("ui_left")
	assert_eq(Vector2(_town.get("_player")), start, "Town movement must pause behind the journal")

	journal.call("_show_page", SkeletonQingheJournal.PAGE_EQUIPMENT)
	var equip := _find_button(journal, "配上 旧铁剑")
	assert_not_null(equip)
	if equip != null:
		equip.pressed.emit()
	assert_eq(equip_ids, ["item.weapon.old_iron_sword"])
	journal.call("_show_page", SkeletonQingheJournal.PAGE_INVENTORY)
	var consume := _find_button(journal, "服用 金疮药")
	assert_not_null(consume)
	if consume != null:
		consume.pressed.emit()
	assert_eq(consume_ids, ["item.consumable.jinchuang_yao"])
	journal.call("_show_page", SkeletonQingheJournal.PAGE_LEDGER)
	text = _all_control_text(journal)
	assert_true(text.contains("行迹 · 第 3 日"))
	assert_true(text.contains("最近：搜得：金疮药"))
	_town.call("_close_journal")
	assert_false(journal.visible)
	assert_eq(Vector2(_town.get("_player")), start, "closing the journal returns to the same local-space position")
	assert_eq(JSON.stringify(_town.get("_context")), JSON.stringify(context), "journal projection must not mutate its context")


func test_journal_settings_mute_is_runtime_only_and_reversible() -> void:
	_town.set_context(_journal_context())
	_town.call("_open_journal")
	var journal := _town.get("_journal") as SkeletonQingheJournal
	journal.call("_show_page", SkeletonQingheJournal.PAGE_SETTINGS)
	var bus := AudioServer.get_bus_index("Master")
	assert_gte(bus, 0)
	if bus < 0:
		return
	var before := AudioServer.is_bus_mute(bus)
	var toggle := _find_button(journal, "恢复声音" if before else "关闭声音")
	assert_not_null(toggle)
	if toggle != null:
		toggle.pressed.emit()
	var after := AudioServer.is_bus_mute(bus)
	AudioServer.set_bus_mute(bus, before)
	assert_ne(after, before)
	assert_eq(JSON.stringify(_town.get("_context")), JSON.stringify(_journal_context()),
		"presentation settings must not add or mutate GameState fields")


func test_yunshang_clothing_route_is_contextual_and_emits_no_intent() -> void:
	var context := _journal_context()
	(context["state"] as Dictionary)[SkeletonGameState.SATIETY_KEY] = 80
	var state_hash := StateHash.of(context["state"])
	var seed_before: Variant = (context["state"] as Dictionary).get("next_seed", null)
	watch_signals(_town)
	_town.set_context(context)
	var action := _town.get("_wardrobe") as Button
	var journal := _town.get("_journal") as SkeletonQingheJournal
	assert_false(action.visible, "street/exterior must not expose 更衣")
	assert_true(action.disabled, "hidden contextual action must also be disabled")
	_town.call("_on_wardrobe")
	assert_false(journal.visible, "direct invalid handler leaves the journal closed")
	assert_eq(StateHash.of(context["state"]), state_hash)
	assert_eq((context["state"] as Dictionary).get("next_seed", null), seed_before)
	assert_signal_emit_count(_town, "equip_requested", 0)
	assert_signal_emit_count(_town, "unequip_requested", 0)
	assert_signal_emit_count(_town, "consume_requested", 0)
	assert_signal_emit_count(_town, "navigate_requested", 0)

	_stand_with_npc("npc.qinghe.liu_yunniang")
	assert_true(action.visible)
	assert_false(action.disabled)
	assert_eq(action.text, String(SkeletonBattleLog.QINGHE_TOWN_TEXT["wardrobe_button"]))
	assert_true(action.has_focus(), "柳云娘近身时 contextual action receives primary focus")
	var registered := 0
	for node in (_town.get("_interaction_sheet") as Control).find_children("*", "Button", true, false):
		if (node as Button).text == String(SkeletonBattleLog.QINGHE_TOWN_TEXT["wardrobe_button"]):
			registered += 1
	assert_eq(registered, 1, "interaction sheet registers exactly one 更衣 action")
	var same_journal := journal
	action.pressed.emit()
	assert_same(_town.get("_journal"), same_journal)
	assert_true(journal.visible)
	assert_eq(journal.current_page(), SkeletonQingheJournal.PAGE_EQUIPMENT)
	var tabs := journal.get("_tab_buttons") as Array[Button]
	assert_true(tabs[SkeletonQingheJournal.PAGE_EQUIPMENT].has_focus())
	assert_signal_emit_count(_town, "equip_requested", 0)
	assert_signal_emit_count(_town, "unequip_requested", 0)
	assert_signal_emit_count(_town, "consume_requested", 0)
	assert_signal_emit_count(_town, "navigate_requested", 0)
	_town.call("_close_journal")
	action.pressed.emit()
	assert_same(_town.get("_journal"), same_journal, "repeat opens reuse the same journal")
	assert_eq(registered, 1, "repeat opens create no duplicate control")
	_town.call("_close_journal")

	_stand_with_npc("npc.qinghe.liu_yunniang")
	_town.set("_player", QingheTownLayout.cell_center(Vector2i(9, 15)))
	_town.call("_update_actions")
	assert_false(action.visible, "away from 柳云娘 must hide 更衣")
	assert_true(action.disabled)
	_town.call("_on_wardrobe")
	assert_false(journal.visible)
	_stand_with_npc("npc.qinghe.a_he")
	assert_false(action.visible, "another NPC must hide 更衣")
	assert_true(action.disabled)
	_town.call("_on_wardrobe")
	assert_false(journal.visible)
	_stand_with_npc("npc.qinghe.liu_yunniang")
	_town.set("_floor_id", QingheTownLayout.FLOOR_2)
	_town.call("_update_actions")
	assert_false(action.visible, "another floor must hide 更衣")
	assert_true(action.disabled)
	_town.call("_on_wardrobe")
	assert_false(journal.visible)
	_town.set("_site_id", "qinghe.post_station")
	_town.set("_floor_id", QingheTownLayout.FLOOR_1)
	_town.call("_update_actions")
	assert_false(action.visible, "another building must hide 更衣")
	assert_true(action.disabled)
	_town.call("_on_wardrobe")
	assert_false(journal.visible)
	_town.set_context({})
	assert_false(action.visible, "invalid Town projection must hide 更衣")
	assert_true(action.disabled)
	_town.call("_on_wardrobe")
	assert_false(journal.visible)
	assert_signal_emit_count(_town, "equip_requested", 0)
	assert_signal_emit_count(_town, "unequip_requested", 0)
	assert_signal_emit_count(_town, "consume_requested", 0)
	assert_signal_emit_count(_town, "navigate_requested", 0)


func test_yunshang_clothing_route_reuses_existing_equipment_empty_state() -> void:
	var context := _journal_context()
	(context["state"] as Dictionary)[SkeletonGameState.SATIETY_KEY] = 80
	((context["state"] as Dictionary)["inventory"] as Dictionary)["owned"] = {}
	context["inventory_rows"] = []
	context["equippables"] = []
	var emitted: Array[String] = []
	_town.equip_requested.connect(func(item_id: String) -> void: emitted.append(item_id))
	_town.set_context(context)
	_stand_with_npc("npc.qinghe.liu_yunniang")
	(_town.get("_wardrobe") as Button).pressed.emit()
	var journal := _town.get("_journal") as SkeletonQingheJournal
	assert_eq(journal.current_page(), SkeletonQingheJournal.PAGE_EQUIPMENT)
	assert_true(_all_control_text(journal.get("_page_host") as Node).contains(
		String(SkeletonBattleLog.QINGHE_TOWN_TEXT["journal_equipment_none"])))
	assert_eq(emitted, [], "opening the existing empty Equipment page emits no item intent")


func test_yunshang_clothing_source_has_no_custom_wardrobe_surface() -> void:
	var town_source := FileAccess.get_file_as_string(
		"res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.gd")
	var journal_source := FileAccess.get_file_as_string(
		"res://labs/skeleton_lab/screens/qinghe_town/qinghe_journal.gd")
	var copy_source := FileAccess.get_file_as_string("res://labs/skeleton_lab/battle_log.gd")
	for parts in [
		["wardrobe_", "mode"], ["wardrobe_", "refreshed"], ["_wardrobe_", "snapshot"],
		["_wardrobe_", "pending"], ["wardrobe_", "allows"], ["wardrobe_context_", "is_valid"],
		["wardrobe_", "title"], ["wardrobe_", "current"], ["wardrobe_", "wearing"],
		["wardrobe_", "equip"], ["wardrobe_", "empty"],
	]:
		var forbidden := String(parts[0]) + String(parts[1])
		assert_false(town_source.contains(forbidden), "Town must omit custom surface: %s" % forbidden)
		assert_false(journal_source.contains(forbidden), "Journal must omit custom surface: %s" % forbidden)
		assert_false(copy_source.contains(forbidden), "copy registry must omit custom surface: %s" % forbidden)
	assert_true(journal_source.contains("func open_equipment_page()"))
	assert_true(journal_source.contains("_show_page(PAGE_EQUIPMENT)"))
	assert_false(journal_source.contains("signal wardrobe"), "route adds no journal signal")


func test_town_uses_project_font_and_manifest_actor_grid() -> void:
	assert_eq(SkeletonQingheTownScreen.FONT.resource_path,
		"res://assets/fonts/jianghu_body.tres")
	assert_eq(SkeletonQingheTownScreen.BUILDING_STATES.get_size(), Vector2(672, 216))
	# v3 actors: 48x48 cells, 3 columns (idle/walk_1/walk_2) x 4 facing rows.
	assert_eq(SkeletonQingheTownScreen.PLAYER_SHEET.get_size(), Vector2(144, 192))
	assert_eq(SkeletonQingheTownScreen.ACTOR_SHEETS.size(), 5)
	for art_kind in ["a_he", "lu_qing", "lin_wan", "rival", "storyteller"]:
		assert_true(SkeletonQingheTownScreen.ACTOR_SHEETS.has(art_kind))
		assert_eq((SkeletonQingheTownScreen.ACTOR_SHEETS[art_kind] as Texture2D).get_size(), Vector2(144, 192))
	# 0-3 是四位住户自己的图，4-7 是只在街上出现的行当（农夫/挑水夫/老学究/市妇）。
	assert_eq(SkeletonQingheTownScreen.AMBIENT_SHEETS.size(), 8)
	for sheet in SkeletonQingheTownScreen.AMBIENT_SHEETS:
		assert_eq(sheet.get_size(), Vector2(144, 192))
	for npc in QingheTownLayout.NPCS:
		var kind := String(npc["art_kind"])
		assert_true(kind == "ambient" or SkeletonQingheTownScreen.ACTOR_SHEETS.has(kind), kind)
	var source := FileAccess.get_file_as_string("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.gd")
	assert_false(source.contains("ThemeDB.fallback_font"), "Town draw path must use the project CJK font")

func test_town_projects_authoritative_roles_and_names() -> void:
	var names := {}
	for npc in SkeletonQingheTownScreen.NPCS:
		names[String(npc["id"])] = String(SkeletonBattleLog.QINGHE_TOWN_TEXT[npc["name_key"]])
	assert_eq(names["npc.qinghe.a_he"], "阿禾")
	assert_eq(names["npc.qinghe.lu_qing"], "陆青")
	assert_eq(names["npc.qinghe.lin_wan"], "林晚")
	assert_eq(String(SkeletonQingheTownScreen.RIVAL["id"]), "npc.qinghe.rival")
	assert_eq(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["rival_name"]), "校场对手")
	assert_ne(Vector2(SkeletonQingheTownScreen.RIVAL["pos"]),
		QingheTownLayout.npc_position(SkeletonQingheTownScreen.NPCS[1]))
	assert_eq(String((_town.get("_rival") as Button).text), "与校场对手切磋")
	assert_false(String((_town.get("_rival") as Button).text).contains("陆青"))

func test_town_talk_is_reachable_and_projection_only() -> void:
	var before := _with_town_projection(
		{"state": {"current_day": 1, "player": {"stats": {"hp": 42}}, "record": {"defeated": {}}}})
	var scavenge_count := 0
	var rival_count := 0
	var back_count := 0
	_town.town_scavenge_requested.connect(func() -> void: scavenge_count += 1)
	_town.rival_requested.connect(func() -> void: rival_count += 1)
	_town.navigate_requested.connect(func(_screen_id: String) -> void: back_count += 1)
	_town.call("set_context", before)
	_stand_with_npc("npc.qinghe.a_he")
	assert_eq(String(_town.get("_near_kind")), "talk")
	assert_eq(String(_town.get("_near_actor_id")), "npc.qinghe.a_he")
	(_town.get("_talk") as Button).pressed.emit()
	assert_eq(String(_town.get("_notice")), String(SkeletonBattleLog.QINGHE_TOWN_TEXT["talk_a_he"]))
	assert_true(String(_town.get("_notice")).contains("市场摊位"), "阿禾只指向现有市场搜刮 surface")
	assert_eq(JSON.stringify(_town.get("_context")), JSON.stringify(before))
	assert_false(String(_town.get("_notice")).contains("秘"))
	assert_eq(scavenge_count, 0)
	assert_eq(rival_count, 0)
	assert_eq(back_count, 0)
	for npc_id in ["npc.qinghe.a_he", "npc.qinghe.lu_qing", "npc.qinghe.lin_wan"]:
		var target: Dictionary = {}
		for npc in QingheTownLayout.NPCS:
			if String(npc["id"]) == npc_id:
				target = npc
				break
		_town.call("_enter_building", QingheTownLayout.building(target["site_id"]))
		_town.set("_player", QingheTownLayout.npc_position(target))
		_town.call("_update_actions")
		assert_eq(String(_town.get("_near_actor_id")), npc_id)
		(_town.get("_talk") as Button).pressed.emit()
		assert_eq(JSON.stringify(_town.get("_context")), JSON.stringify(before))
		if npc_id == "npc.qinghe.lu_qing":
			assert_true(String(_town.get("_notice")).contains("校场对手"), "陆青只指向既有匿名校场对手")
	assert_eq(scavenge_count, 0)
	assert_eq(rival_count, 0)
	assert_eq(back_count, 0)
	var a_he: Dictionary = QingheTownLayout.NPCS[2]
	_town.call("_enter_building", QingheTownLayout.building(a_he["site_id"]))
	_town.set("_player", QingheTownLayout.npc_position(a_he))
	_town.call("_update_actions")
	_dispatch_interact_input()
	assert_true(String(_town.get("_notice")).contains("市场摊位"))


func test_resident_guidance_is_transient_idempotent_and_fail_closed() -> void:
	var context := _with_town_projection(
		{"state": {"current_day": 1, "player": {"stats": {"hp": 42}, "hp_max": 120}, "record": {"defeated": {}}}})
	var scavenge_count := 0
	var rival_count := 0
	var navigation_count := 0
	_town.town_scavenge_requested.connect(func() -> void: scavenge_count += 1)
	_town.rival_requested.connect(func() -> void: rival_count += 1)
	_town.navigate_requested.connect(func(_screen: String) -> void: navigation_count += 1)
	_town.set_context(context)
	_stand_with_npc("npc.qinghe.a_he")
	_dispatch_interact_input()
	var a_he_receipt := String(_town.get("_notice"))
	_dispatch_interact_input()
	assert_eq(String(_town.get("_notice")), a_he_receipt, "重复交谈不得叠加 transient receipt")
	assert_true(a_he_receipt.contains("市场摊位"))
	assert_eq(JSON.stringify(_town.get("_context")), JSON.stringify(context))
	var lu_qing: Dictionary = QingheTownLayout.NPCS[7]
	_town.call("_enter_building", QingheTownLayout.building(lu_qing["site_id"]))
	_town.set("_player", QingheTownLayout.npc_position(lu_qing))
	_town.call("_update_actions")
	_dispatch_interact_input()
	assert_true(String(_town.get("_notice")).contains("校场对手"))
	assert_false(String(_town.get("_notice")).contains("陆青是"), "不得给匿名对手杜撰身份")
	_town.set("_player", QingheTownLayout.cell_center(Vector2i(70, 38)))
	_town.call("_update_actions")
	_dispatch_interact_input()
	assert_eq(String(_town.get("_notice")), "", "脱离交谈范围时 E 必须 fail closed")
	_town.set("_near_kind", "talk")
	_town.set("_near_actor_id", "npc.qinghe.unknown")
	_town.call("_on_talk")
	assert_eq(String(_town.get("_notice")), "", "未知居民 id 必须 fail closed")
	_town.set("_near_actor_id", "")
	_town.call("_on_talk")
	assert_eq(String(_town.get("_notice")), "", "空居民 id 必须 fail closed")
	assert_eq(scavenge_count, 0)
	assert_eq(rival_count, 0)
	assert_eq(navigation_count, 0)
	assert_eq(JSON.stringify(_town.get("_context")), JSON.stringify(context), "交谈指引不得写 canonical context")

func test_town_real_geometry_reaches_market_and_rival_without_teleport() -> void:
	_town.set_context(_with_town_projection({"state": {}}))
	var start := Vector2(_town.get("_player"))
	watch_signals(_town)
	assert_true(bool(_town.call("_hits_wall", QingheTownLayout.cell_center(Vector2i(1, 0)))),
		"outer wall must remain closed")
	assert_true(bool(_town.call("_hits_wall", QingheTownLayout.cell_center(Vector2i(8, 5)))),
		"building wall must remain closed")
	assert_false(bool(_town.call("_try_move", Vector2(-400, 0))), "bounds reject oversized movement")
	assert_eq(Vector2(_town.get("_player")), start)
	_town.set("_site_id", QingheTownLayout.SITE_STREET)
	_town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	_town.set("_player", SkeletonQingheTownScreen.MARKET_POS)
	_town.call("_sync_location_projection")
	_town.call("_update_actions")
	assert_eq(String(_town.get("_near_kind")), "market")
	assert_false(bool(_town.call("_hits_wall", SkeletonQingheTownScreen.MARKET_POS)))
	assert_false((_town.get("_scavenge") as Button).disabled)
	_dispatch_interact_input()
	assert_true((_town.get("_scavenge") as Button).disabled)
	assert_signal_emit_count(_town, "town_scavenge_requested", 1)
	assert_signal_emit_count(_town, "rival_requested", 0)
	_dispatch_interact_input()
	assert_signal_emit_count(_town, "town_scavenge_requested", 1, "market input is single-commit")
	assert_true(bool(_town.call("_hits_wall", QingheTownLayout.cell_center(Vector2i(0, 12)))))
	assert_true(bool(_town.call("_hits_wall", QingheTownLayout.cell_center(Vector2i(12, 5)))))
	_town.set("_player", Vector2(SkeletonQingheTownScreen.RIVAL["pos"]))
	_town.call("_update_actions")
	assert_eq(String(_town.get("_near_kind")), "rival")
	assert_false(bool(_town.call("_hits_wall", Vector2(SkeletonQingheTownScreen.RIVAL["pos"]))))
	assert_signal_emit_count(_town, "rival_requested", 0, "reaching rival does not resolve")
	_dispatch_interact_input()
	assert_signal_emit_count(_town, "rival_requested", 1, "explicit rival input resolves once")
	_dispatch_interact_input()
	assert_signal_emit_count(_town, "rival_requested", 1, "duplicate rival input is ignored")
	assert_ne(Vector2(_town.get("_player")), start)


func test_map_culling_bound_survives_south_east_camera_and_viewport_resize() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	add_child_autofree(viewport)
	var town := load("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.tscn").instantiate() as SkeletonQingheTownScreen
	town.enter(_with_town_projection({"state": {}}))
	viewport.add_child(town)
	for viewport_size in [Vector2i(640, 360), Vector2i(800, 450), Vector2i(640, 360)]:
		viewport.size = viewport_size
		await get_tree().process_frame
		for player_position in [Vector2(280, 456), Vector2(280, 552), Vector2(1200, 760)]:
			town.set("_player", player_position)
			town.call("_sync_camera")
			var camera := town.get_node("Camera2D") as Camera2D
			camera.force_update_scroll()
			var visible_bound := town.get_global_transform_with_canvas() * Rect2(Vector2.ZERO, town.size)
			assert_true(visible_bound.intersects(Rect2(Vector2.ZERO, Vector2(viewport_size))),
				"Town Control must not be culled at the inn approach or east/south map")
			assert_eq(town.position, Vector2.ZERO, "map growth must not offset the camera origin")
			assert_eq((town.get_node("HUD") as CanvasLayer).transform, Transform2D.IDENTITY,
				"HUD remains fixed in viewport space")


func test_rival_live_context_is_strictly_local_and_boundary_is_outside() -> void:
	_town.set_context(_with_town_projection({"state": {}}))
	watch_signals(_town)
	_town.set("_site_id", QingheTownLayout.SITE_STREET)
	_town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	_town.set("_player", Vector2(SkeletonQingheTownScreen.RIVAL["pos"]))
	_town.call("_update_actions")
	assert_eq(String(_town.get("_near_kind")), "rival")
	assert_true(_town.rival_context_allowed(), "live exterior rival position is admitted")

	_town.set("_player", Vector2(SkeletonQingheTownScreen.RIVAL["pos"]) + Vector2(58.0, 0.0))
	_town.call("_update_actions")
	assert_false(_town.rival_context_allowed(), "distance exactly 58 is outside the strict radius")
	_town.set("_near_kind", "rival")
	assert_false(_town.rival_context_allowed(), "a forged cached near-kind cannot admit boundary geometry")

	_town.set("_player", Vector2(SkeletonQingheTownScreen.RIVAL["pos"]))
	_town.set("_near_kind", "rival")
	_town.set("_site_id", "qinghe.east_teahouse")
	_town.set("_floor_id", QingheTownLayout.FLOOR_1)
	assert_false(_town.rival_context_allowed(), "building/floor state fails closed even at matching coordinates")
	_town.call("_on_rival")
	assert_signal_emit_count(_town, "rival_requested", 0)


func test_rival_exposes_distinct_zero_argument_disturb_action_only_for_live_target() -> void:
	var state := SkeletonGameState.new_game(42)
	_town.set_context(_with_town_projection({
		"state": state,
		"qinghe_disturb_available": true,
	}))
	watch_signals(_town)
	var disturb := _town.get("_disturb") as Button
	var rival := _town.get("_rival") as Button
	assert_not_null(disturb)
	assert_ne(disturb.text, rival.text)
	assert_false(disturb.visible, "disturb is not exposed away from the exact live rival")

	_town.set("_site_id", QingheTownLayout.SITE_STREET)
	_town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	_town.set("_player", Vector2(SkeletonQingheTownScreen.RIVAL["pos"]))
	_town.call("_update_actions")
	assert_eq(String(_town.get("_near_actor_id")), SkeletonMain.QINGHE_DISTURB_TARGET_ID)
	assert_true(rival.visible)
	assert_true(disturb.visible)
	assert_false(rival.disabled, "voluntary spar remains independently available")
	assert_false(disturb.disabled)
	disturb.pressed.emit()
	assert_signal_emit_count(_town, "disturb_requested", 1)
	assert_signal_emit_count(_town, "rival_requested", 0)
	assert_true(disturb.disabled, "same-frame duplicate intent is latched")
	disturb.pressed.emit()
	assert_signal_emit_count(_town, "disturb_requested", 1)
	_town.release_disturb_intent()
	assert_false(disturb.disabled, "Main may release a rejected or failed-save intent for retry")

	_town.set("_near_actor_id", "npc.qinghe.unknown")
	assert_false(_town.rival_context_allowed(), "forged/non-rival target fails closed")
	_town.call("_on_disturb")
	assert_signal_emit_count(_town, "disturb_requested", 1)
	_town.set("_player", Vector2(SkeletonQingheTownScreen.RIVAL["pos"]) + Vector2(58.0, 0.0))
	_town.call("_update_actions")
	assert_false(disturb.visible, "distance exactly 58 is outside and hides the targeted action")


func test_disturb_availability_and_committed_receipt_follow_main_projection() -> void:
	var state := SkeletonGameState.new_game(42)
	(state["record"] as Dictionary)["defeated"] = {SkeletonMain.QINGHE_DISTURB_TARGET_ID: 1}
	var report_hash := "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
	assert_eq(report_hash.length(), 64)
	assert_eq(report_hash.to_lower(), report_hash)
	var receipt := {
		"crime_instance_id": "crime#000007",
		"wanted_points_after": 14,
		"law_heat_after": 9,
		"report_hash": report_hash,
	}
	_town.set_context(_with_town_projection({
		"state": state,
		"qinghe_disturb_available": false,
		"qinghe_disturb_receipt": receipt,
	}))
	_town.set("_site_id", QingheTownLayout.SITE_STREET)
	_town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	_town.set("_player", Vector2(SkeletonQingheTownScreen.RIVAL["pos"]))
	_town.call("_update_actions")
	var disturb := _town.get("_disturb") as Button
	assert_true(disturb.visible)
	assert_true(disturb.disabled, "a defeated target cannot be disturbed again")
	var notice := String(_town.get("_notice"))
	assert_string_contains(notice, "最近落账")
	for verbose_part in ["crime#000007", "14", "9", report_hash]:
		assert_false(notice.contains(verbose_part), "committed details live only in the journal ledger")
	_town.call("_open_journal")
	var journal := _town.get("_journal") as SkeletonQingheJournal
	journal.call("_show_page", SkeletonQingheJournal.PAGE_LEDGER)
	var ledger_text := _all_control_text(journal)
	for detail in ["crime#000007", "14", "9", report_hash]:
		assert_true(ledger_text.contains(detail), "ledger must project committed detail '%s'" % detail)
	assert_false(ledger_text.contains(report_hash.left(63) + "…"),
		"Ledger must not replace the final report-hash character with truncation")
	var scrolls := journal.find_children("*", "ScrollContainer", true, false)
	assert_eq(scrolls.size(), 1, "Ledger owns one bounded vertical scrolling surface")
	if not scrolls.is_empty():
		assert_eq((scrolls[0] as ScrollContainer).horizontal_scroll_mode,
			ScrollContainer.SCROLL_MODE_DISABLED)
	assert_eq(_town.get("_context")["state"], state, "receipt rendering never mutates canonical projection")


func test_camera_follows_one_continuous_admitted_route_across_more_than_one_viewport() -> void:
	_town.set_context(_with_town_projection({"state": {}}))
	_town.set("_site_id", QingheTownLayout.SITE_STREET)
	_town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	_town.set("_player", QingheTownLayout.cell_center(QingheTownLayout.CAMERA_ROUTE_START))
	_town.call("_sync_location_projection")
	_town.call("_update_actions")
	var camera := _town.get("_camera") as Camera2D
	var start_center := camera.position
	var previous_player := Vector2(_town.get("_player"))
	var previous_camera := camera.position
	for x in range(3, 76):
		assert_true(bool(_town.call("_try_move", Vector2.RIGHT * QingheTownLayout.CELL_SIZE)),
			"route blocked at x=%d" % x)
		assert_eq(Vector2(_town.get("_player")).distance_to(previous_player),
			float(QingheTownLayout.CELL_SIZE), "route must not teleport")
		assert_lte(camera.position.distance_to(previous_camera), float(QingheTownLayout.CELL_SIZE))
		previous_player = Vector2(_town.get("_player"))
		previous_camera = camera.position
	for y in range(29, 37):
		assert_true(bool(_town.call("_try_move", Vector2.DOWN * QingheTownLayout.CELL_SIZE)),
			"route blocked at y=%d" % y)
		assert_eq(Vector2(_town.get("_player")).distance_to(previous_player),
			float(QingheTownLayout.CELL_SIZE), "door entry must preserve local coordinates")
		assert_lte(camera.position.distance_to(previous_camera), float(QingheTownLayout.CELL_SIZE))
		previous_player = Vector2(_town.get("_player"))
		previous_camera = camera.position
	assert_eq(String(_town.get("_site_id")), "qinghe.six_doors")
	assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_1)
	assert_eq(QingheTownLayout.pixel_cell(Vector2(_town.get("_player"))), QingheTownLayout.CAMERA_ROUTE_END)
	assert_eq(start_center.x, 320.0)
	assert_eq(camera.position.x, 1208.0)
	assert_gt(camera.position.x - start_center.x, SkeletonQingheTownScreen.VIEWPORT_SIZE.x)
	assert_eq(camera.position, camera.position.round(), "camera must remain pixel snapped")

func test_world_draw_bounds_admit_start_rival_and_east_clamp_camera_views() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(SkeletonQingheTownScreen.VIEWPORT_SIZE)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var town := preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.tscn").instantiate() \
		as SkeletonQingheTownScreen
	town.enter(_with_town_projection({"state": {}}))
	viewport.add_child(town)
	# Minimum-size changes settle before the first submitted render.
	await get_tree().process_frame
	var camera := town.get_node("Camera2D") as Camera2D
	var world_draw_bounds := town.get_rect()
	assert_true(world_draw_bounds.encloses(Rect2(Vector2.ZERO, SkeletonQingheTownScreen.MAP_SIZE)),
		"the CanvasItem culling rect must cover every coordinate emitted by _draw")

	var probes := [
		{"name": "start", "player": QingheTownLayout.cell_center(QingheTownLayout.CAMERA_ROUTE_START)},
		{"name": "rival", "player": Vector2(SkeletonQingheTownScreen.RIVAL["pos"])},
		{"name": "east clamp", "player": SkeletonQingheTownScreen.MAP_SIZE},
	]
	var half := SkeletonQingheTownScreen.VIEWPORT_SIZE / 2.0
	for probe in probes:
		town.set("_player", Vector2(probe["player"]))
		town.call("_sync_camera")
		var camera_view := Rect2(camera.position - half, SkeletonQingheTownScreen.VIEWPORT_SIZE)
		assert_true(world_draw_bounds.encloses(camera_view),
			"%s camera view must remain inside the root world draw/culling bounds" % probe["name"])

	assert_eq(camera.position, SkeletonQingheTownScreen.MAP_SIZE - half,
		"east camera maximum remains map size minus half the viewport")
	assert_true((town.get("_hud_layer") as CanvasLayer).visible,
		"world bounds must not move the viewport-relative HUD out of its CanvasLayer")

func test_town_context_renders_persistent_consequence_without_local_counter() -> void:
	_town.enter(_with_town_projection({
		"state": {"player": {"stats": {"hp": 42}, "hp_max": 120}, "record": {"defeated": {"npc.qinghe.rival": 2}}},
		"scavenge_receipt": "搜得：镇雷符",
	}))
	_town.call("set_context", _with_town_projection({
		"state": {"player": {"stats": {"hp": 42}, "hp_max": 120}, "record": {"defeated": {"npc.qinghe.rival": 2}}},
		"scavenge_receipt": "搜得：镇雷符",
	}))
	var hud_text := ""
	for child in _town.find_children("*", "Label", true, false):
		if child is Label and String((child as Label).text).contains("42"):
			hud_text = String((child as Label).text)
	assert_true(hud_text.contains("42"))

func test_town_recovery_surface_is_explicit_and_fail_closed() -> void:
	var context := _with_town_projection({
		"state": {"player": {"stats": {"hp": 42}, "hp_max": 120}, "record": {"defeated": {}}},
		"consumables": [
			{"id": "item.consumable.a", "display_name": "金创药", "count": 2,
				"heal": 30, "satiety": 0, "waste": 0, "satiety_waste": 0,
		"is_food": false, "hp_before": 42, "hp_after": 72, "hp_cap": 120,
		"satiety_before": 100, "satiety_after": 100, "satiety_cap": 100, "usable": true},
			{"id": "item.consumable.b", "display_name": "止血散", "count": 1,
				"heal": 12, "satiety": 0, "waste": 0, "satiety_waste": 0,
		"is_food": false, "hp_before": 42, "hp_after": 54, "hp_cap": 120,
		"satiety_before": 100, "satiety_after": 100, "satiety_cap": 100, "usable": false},
		],
	})
	var requested: Array[String] = []
	_town.consume_requested.connect(func(item_id: String) -> void: requested.append(item_id))
	_town.set_context(context)
	var panel := _town.get("_recovery_panel") as PanelContainer
	var actions := _town.get("_recovery_actions") as VBoxContainer
	assert_false(panel.visible, "受伤但未到林晚处不得显示药物控制")
	_stand_with_npc("npc.qinghe.lin_wan")
	(_town.get("_talk") as Button).pressed.emit()
	assert_true(panel.visible, "靠近并交谈后恢复面板须可见")
	assert_eq((actions.get_child(0) as Button).text, "服用 金创药 ×2（回气血 30）")
	assert_true((actions.get_child(0) as Button).has_focus(), "第一件可用药须可由键盘直接聚焦")
	assert_true((actions.get_child(1) as Button).disabled, "不可用药必须禁用而非隐式自动选择")
	(actions.get_child(0) as Button).pressed.emit()
	(actions.get_child(0) as Button).pressed.emit()
	await get_tree().process_frame
	assert_eq(requested, ["item.consumable.a"])
	assert_eq(JSON.stringify(_town.get("_context")), JSON.stringify(context), "投影按钮不改 canonical context")
	_town.set_context(_with_town_projection(
		{"state": {"player": {"stats": {"hp": 120}, "hp_max": 120}}, "consumables": context["consumables"]}))
	assert_false(panel.visible, "满血时不应展示可服用入口")
	_stand_with_npc("npc.qinghe.lin_wan")
	(_town.get("_talk") as Button).pressed.emit()
	_town.set_context(_with_town_projection(
		{"state": {"player": {"stats": {"hp": 42}, "hp_max": 120}}, "consumables": []}))
	_town.call("_update_actions")
	assert_true(panel.visible)
	assert_eq((actions.get_child(0) as Label).text, String(SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_none"]))
	_town.set_context(_with_town_projection(
		{"state": {"player": {"stats": {"hp": 42}, "hp_max": 120}}, "consumables": [{"id": 7, "count": 2}]}))
	assert_eq((actions.get_child(0) as Label).text, String(SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_none"]),
		"malformed DTO must fail closed")
	_town.set_context(_with_town_projection(
		{"state": {"player": {"stats": {"hp": 42}, "hp_max": 120}},
			"consumables": [context["consumables"][0], context["consumables"][0]]}))
	assert_eq(actions.get_child_count(), 1, "duplicate item ids must not create duplicate controls")

func test_no_medicine_recovery_focuses_one_world_route_and_emits_only_navigation_once() -> void:
	var context := _with_town_projection({
		"state": {"player": {"stats": {"hp": 0}, "hp_max": 120}, "record": {"defeated": {}}},
		"consumables": [],
	})
	var navigations: Array[String] = []
	var consumes: Array[String] = []
	var equips: Array[String] = []
	var rivals := 0
	var scavenges := 0
	_town.navigate_requested.connect(func(screen_id: String) -> void: navigations.append(screen_id))
	_town.consume_requested.connect(func(item_id: String) -> void: consumes.append(item_id))
	_town.equip_requested.connect(func(item_id: String) -> void: equips.append(item_id))
	_town.rival_requested.connect(func() -> void: rivals += 1)
	_town.town_scavenge_requested.connect(func() -> void: scavenges += 1)
	_town.set_context(context)
	_stand_with_npc("npc.qinghe.lin_wan")
	(_town.get("_talk") as Button).pressed.emit()
	var actions := _town.get("_recovery_actions") as VBoxContainer
	var route := _find_button(actions, String(SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_world_route"]))
	assert_not_null(route, "无可用药时须有一颗明确的世界恢复路线按钮")
	if route == null:
		return
	var focusable := 0
	for child in actions.get_children():
		if child is Button and not (child as Button).disabled \
				and (child as Button).focus_mode != Control.FOCUS_NONE:
			focusable += 1
	assert_eq(focusable, 1, "无药面板必须只有一颗可聚焦动作，不能把 Menu/Journal 留作隐式选择")
	assert_true(route.has_focus())
	var panel := _town.get("_recovery_panel") as PanelContainer
	assert_true(panel.get_global_rect().encloses(route.get_global_rect()))
	assert_true(Rect2(Vector2.ZERO, Vector2(640, 360)).encloses(route.get_global_rect()))
	assert_false(route.get_global_rect().intersects((_town.get("_menu") as Button).get_global_rect()))
	var state_before := JSON.stringify(_town.get("_context"))
	var position_before := Vector2(_town.get("_player"))
	_dispatch_accept_input()
	_dispatch_accept_input()
	assert_eq(navigations, [SkeletonScreen.WORLD], "连续 Return 只能提交一次既有 WORLD 路由")
	assert_eq(consumes, [])
	assert_eq(equips, [])
	assert_eq(rivals, 0)
	assert_eq(scavenges, 0)
	assert_eq(JSON.stringify(_town.get("_context")), state_before, "Town 投影不得改 canonical context")
	assert_eq(Vector2(_town.get("_player")), position_before, "发出路由前 Town 瞬时坐标不得被改写")


func test_disabled_or_malformed_recovery_rows_route_safely_without_duplicate_controls() -> void:
	var wounded := {"player": {"stats": {"hp": 17}, "hp_max": 120}, "record": {"defeated": {}}}
	var disabled := {"id": "item.consumable.a", "display_name": "金创药", "count": 1,
		"heal": 30, "satiety": 0, "waste": 13, "satiety_waste": 0,
		"is_food": false, "hp_before": 42, "hp_after": 59, "hp_cap": 120,
		"satiety_before": 100, "satiety_after": 100, "satiety_cap": 100, "usable": false}
	var arms := [
		{"name": "malformed", "rows": [{"id": 7, "count": 1}]},
		{"name": "disabled", "rows": [disabled]},
	]
	for arm in arms:
		_town.set_context(_with_town_projection({"state": wounded, "consumables": arm["rows"]}))
		_stand_with_npc("npc.qinghe.lin_wan")
		(_town.get("_talk") as Button).pressed.emit()
		var actions := _town.get("_recovery_actions") as VBoxContainer
		var route := _find_button(actions, String(SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_world_route"]))
		assert_not_null(route, "%s-only rows must expose the safe route" % arm["name"])
		if route != null:
			assert_true(route.has_focus())
		var route_count := 0
		for child in actions.get_children():
			if child is Button and (child as Button).text == String(
					SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_world_route"]):
				route_count += 1
		assert_eq(route_count, 1, "refresh must never stack route controls")
		_town.call("_refresh_recovery")
		route_count = 0
		for child in actions.get_children():
			if child is Button and (child as Button).text == String(
					SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_world_route"]):
				route_count += 1
		assert_eq(route_count, 1, "repeated refresh must replace, not duplicate, the route")


func test_town_recovery_geometry_is_contextual_at_native_resolution() -> void:
	var entry := {"id": "item.consumable.a", "display_name": "金创药", "count": 2,
		"heal": 30, "satiety": 0, "waste": 0, "satiety_waste": 0,
		"is_food": false, "hp_before": 42, "hp_after": 72, "hp_cap": 120,
		"satiety_before": 100, "satiety_after": 100, "satiety_cap": 100, "usable": true}
	var entry_two := {"id": "item.consumable.b", "display_name": "止血散", "count": 1,
		"heal": 12, "satiety": 0, "waste": 0, "satiety_waste": 0,
		"is_food": false, "hp_before": 42, "hp_after": 54, "hp_cap": 120,
		"satiety_before": 100, "satiety_after": 100, "satiety_cap": 100, "usable": true}
	_town.set_context(_with_town_projection(
		{"state": {"player": {"stats": {"hp": 42}, "hp_max": 120}}, "consumables": [entry, entry_two]}))
	_town.set("_player", QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL))
	_town.call("_update_actions")
	var panel := _town.get("_recovery_panel") as Control
	var menu := _town.get("_menu") as Control
	var hint := _town.get("_hint") as Control
	assert_false(panel.visible, "受伤但未到林晚时不得覆盖中央地图")
	assert_true(String(hint.text).contains("找林晚"))
	assert_null(_find_button(_town.get("_recovery_actions") as VBoxContainer,
		String(SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_world_route"])),
		"未靠近且未交谈时不得预建恢复路由")
	_stand_with_npc("npc.qinghe.lin_wan")
	(_town.get("_talk") as Button).pressed.emit()
	assert_true(panel.visible)
	var actions := _town.get("_recovery_actions") as VBoxContainer
	assert_eq(actions.get_child_count(), 2, "两个有效药物必须同时可见")
	assert_null(_find_button(actions, String(SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_world_route"])),
		"有可用药时不得同时引导离开，首焦点仍属于第一件可用药")
	assert_true(Rect2(Vector2.ZERO, Vector2(640, 360)).encloses(panel.get_global_rect()))
	assert_true(Rect2(Vector2.ZERO, Vector2(640, 360)).encloses(menu.get_global_rect()))
	assert_true(Rect2(Vector2.ZERO, Vector2(640, 360)).encloses(hint.get_global_rect()))
	assert_false(panel.get_global_rect().intersects(menu.get_global_rect()))
	for child in actions.get_children():
		assert_true(panel.get_global_rect().encloses((child as Control).get_global_rect()))
		assert_true(Rect2(Vector2.ZERO, Vector2(640, 360)).encloses((child as Control).get_global_rect()))
	assert_false((_town.get("_talk") as Control).visible,
		"打开恢复动作后原交谈按钮必须退出可见焦点图，不能与药物动作并列")
	_town.set_context(_with_town_projection(
		{"state": {"player": {"stats": {"hp": 120}, "hp_max": 120}}, "consumables": [entry]}))
	assert_false(panel.visible, "满血不得展示恢复控制")
	assert_null(_find_button(actions, String(SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_world_route"])))
	_town.set_context(_with_town_projection(
		{"state": {"player": {"stats": {"hp": 42}, "hp_max": 120}, "satiety": 0}, "consumables": [entry]}))
	assert_false(panel.visible, "终局不得展示恢复控制")
	assert_null(_find_button(actions, String(SkeletonBattleLog.QINGHE_TOWN_TEXT["town_recovery_world_route"])))

func test_wounded_waypoint_never_overwrites_actionable_local_notice() -> void:
	_town.set_context(_with_town_projection(
		{"state": {"player": {"stats": {"hp": 42}, "hp_max": 120}}, "consumables": []}))
	_stand_with_npc("npc.qinghe.a_he")
	assert_eq(String(_town.get("_near_kind")), "talk")
	assert_false(String((_town.get("_hint") as Label).text).contains("找林晚"), "阿禾交谈提示优先")
	_town.set("_site_id", QingheTownLayout.SITE_STREET)
	_town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	_town.call("_sync_location_projection")
	_town.set("_player", SkeletonQingheTownScreen.MARKET_POS)
	_town.call("_update_actions")
	assert_eq(String(_town.get("_near_kind")), "market")
	assert_true(String((_town.get("_hint") as Label).text).contains("市场摊位"), "市场搜刮提示优先")
	_town.set("_player", Vector2(SkeletonQingheTownScreen.RIVAL["pos"]))
	_town.call("_update_actions")
	assert_eq(String(_town.get("_near_kind")), "rival")
	assert_true(String((_town.get("_hint") as Label).text).contains("自愿切磋"), "校场对手提示优先")
	_town.set("_player", QingheTownLayout.cell_center(Vector2i(90, 20)))
	_town.call("_update_actions")
	assert_true(String((_town.get("_hint") as Label).text).contains("找林晚"), "无当前行动时才显示恢复路标")


func test_journal_equip_intent_commits_through_main_and_keeps_town_position() -> void:
	var main := _boot_historical_equipment_town("user://test_qinghe_journal_%d" % get_instance_id())
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	var defs := SkeletonGameState.load_item_defs()
	var ids: Array = defs.keys()
	ids.sort()
	var item: LtItemDef = null
	for item_id in ids:
		var candidate: LtItemDef = defs[item_id]
		if LtItemDef.EQUIPPABLE_TYPES.has(candidate.item_type):
			item = candidate
			break
	assert_not_null(item)
	if item == null:
		return
	((main.game_state()["inventory"] as Dictionary)["owned"] as Dictionary)[item.id] = 1
	main.call("_refresh_town_after_inventory")
	var town := main.current_screen() as SkeletonQingheTownScreen
	var start := Vector2(town.get("_player"))
	town.call("_open_journal")
	var journal := town.get("_journal") as SkeletonQingheJournal
	journal.call("_show_page", SkeletonQingheJournal.PAGE_EQUIPMENT)
	var equip := _find_button(journal, item.display_name if not item.display_name.is_empty() else item.id)
	assert_not_null(equip)
	if equip != null:
		equip.pressed.emit()
	await get_tree().process_frame
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN, "Town journal equip must not route to the old World long page")
	assert_same(main.current_screen(), town, "inventory refresh must preserve the Town instance")
	assert_eq(Vector2(town.get("_player")), start, "inventory refresh must preserve transient local-space position")
	assert_true((town.get("_journal") as SkeletonQingheJournal).visible)
	assert_eq((town.get("_journal") as SkeletonQingheJournal).current_page(), SkeletonQingheJournal.PAGE_EQUIPMENT)
	var equipped: Dictionary = (main.game_state()["inventory"] as Dictionary)["equipped"]
	assert_eq(String(equipped.get(item.equip_slot, "")), item.id, "intent must commit via LootLedger and Reducer")
	assert_true(main.has_save())


func test_yunshang_clothing_route_commits_existing_equipment_path_and_cold_continues() -> void:
	var save_dir := "user://test_qinghe_clothing_%d" % get_instance_id()
	var main := _boot_historical_equipment_town(save_dir)
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	var town := main.current_screen() as SkeletonQingheTownScreen
	var before_hash := StateHash.of(main.game_state())
	var before_save := main._peek_save()
	var before_rng := {
		"next_seed": main.game_state().get("next_seed", null),
		"run_seed": main.game_state().get(SkeletonGameState.RUN_SEED_KEY, null),
		"cursors": (main.game_state().get(SkeletonGameState.RNG_CURSORS_KEY, {}) as Dictionary).duplicate(true),
	}
	town.call("_on_wardrobe")
	assert_false((town.get("_journal") as SkeletonQingheJournal).visible)
	assert_eq(StateHash.of(main.game_state()), before_hash,
		"invalid direct handler mutates no canonical state")
	assert_eq(main._peek_save(), before_save, "invalid direct handler does not write save state")
	assert_eq(main.game_state().get("next_seed", null), before_rng["next_seed"])
	assert_eq(main.game_state().get(SkeletonGameState.RUN_SEED_KEY, null), before_rng["run_seed"])
	assert_eq(main.game_state().get(SkeletonGameState.RNG_CURSORS_KEY, {}), before_rng["cursors"])

	# Liu starts at her real upstairs home. Reach the existing floor1 service
	# through actual minute plans and Main CAS, without injecting NPC poses/time.
	var liu_id := "npc.qinghe.liu_yunniang"
	var opening := main.game_state().duplicate(true)
	var opening_life: Dictionary = opening[SkeletonGameState.QINGHE_TOWN_KEY]["life"]
	var opening_grain := int(opening["world"]["tiles"][SkeletonGameState.WORLD_START_TILE]["resource_pools"]["grain"])
	var total_grain := opening_grain + int(opening_life["kitchen"]["grain_spent"])
	var attended := false
	for _minute in mini(120, maxi(0, 1439 - int(opening_life["minute_of_day"]))):
		var current := CivilProjection.npc(main.game_state(), liu_id)
		if not current.is_empty() and current["site_id"] == "qinghe.yunshang_cloth" \
				and current["floor_id"] == QingheTownLayout.FLOOR_1 \
				and current["cell"] == QingheTownLayout.npc(liu_id)["cell"] \
				and current["civil"]["activity"] == "work" \
				and (current["civil"]["movement_edges"] as Array).is_empty():
			attended = true
			break
		var prior := main.game_state().duplicate(true)
		var working_rng := main.call("_working_world_rng") as RngService
		var cursors := working_rng.snapshot_cursors()
		var minute_plan := SkeletonGameState.plan_advance_civil_time(prior, 1,
			QingheTownLayout.life_geometry(), working_rng)
		assert_true(minute_plan.get("ok", false), minute_plan.get("diagnostic", ""))
		if not minute_plan.get("ok", false): return
		assert_eq(main.game_state(), prior, "detached attendance planning cannot move a live resident")
		assert_eq(working_rng.snapshot_cursors(), cursors)
		assert_true(main.call("_commit_civil_plan", minute_plan))
		assert_same(main.current_screen(), town)
		assert_eq(main._peek_save(), minute_plan["candidate_state"])
		assert_eq(main.game_state()["current_day"], opening["current_day"])
		var stock := int(main.game_state()["world"]["tiles"][SkeletonGameState.WORLD_START_TILE]["resource_pools"]["grain"])
		var kitchen: Dictionary = main.game_state()[SkeletonGameState.QINGHE_TOWN_KEY]["life"]["kitchen"]
		assert_gte(stock, 0)
		assert_eq(stock + int(kitchen["grain_spent"]), total_grain, "attendance consumes only the same finite kitchen stock")
	assert_true(attended, "the real same-day commute must reach Liu's floor1 work service")
	if not attended: return
	var state := main.game_state()
	((state["inventory"] as Dictionary)["owned"] as Dictionary)["item.armor.qingzhu_jia"] = 1
	main.call("_refresh_town_after_inventory")
	var liu := CivilProjection.npc(state, liu_id)
	assert_eq(liu["site_id"], "qinghe.yunshang_cloth")
	assert_eq(liu["floor_id"], QingheTownLayout.FLOOR_1)
	var player_cell: Vector2i = liu["cell"] + Vector2i.RIGHT
	assert_false(QingheTownLayout.is_solid(player_cell, liu["site_id"], liu["floor_id"]))
	assert_true(town.restore_navigation({"tile_id": QingheTownLayout.TILE_ID,
		"site_id": liu["site_id"], "floor_id": liu["floor_id"],
		"player_position": QingheTownLayout.cell_center(player_cell),
		"transition": "none", "facing_row": 1}))
	assert_eq(String(town.get("_near_actor_id")), liu_id)
	assert_eq(town.violent_locality(liu_id)["target_position"], QingheTownLayout.npc_position(liu))
	assert_true(town.call("_wardrobe_context_allowed"), "current focus retains the existing floor1 service gate")
	(town.get("_wardrobe") as Button).grab_focus()
	assert_true((town.get("_wardrobe") as Button).has_focus())
	var start_site := String(town.get("_site_id"))
	var start_floor := String(town.get("_floor_id"))
	var start_position := Vector2(town.get("_player"))
	var rng_before := {
		"next_seed": state.get("next_seed", null),
		"run_seed": state.get(SkeletonGameState.RUN_SEED_KEY, null),
		"cursors": (state.get(SkeletonGameState.RNG_CURSORS_KEY, {}) as Dictionary).duplicate(true),
	}
	(town.get("_wardrobe") as Button).pressed.emit()
	var journal := town.get("_journal") as SkeletonQingheJournal
	assert_eq(journal.current_page(), SkeletonQingheJournal.PAGE_EQUIPMENT)
	var equip := _find_button(journal.get("_page_host") as Node, "轻竹甲")
	assert_not_null(equip, "existing Equipment page exposes the already owned registered armor")
	if equip == null:
		return
	equip.pressed.emit()
	await get_tree().process_frame
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	assert_same(main.current_screen(), town, "existing equipment refresh preserves the Town instance")
	assert_eq(String(town.get("_site_id")), start_site)
	assert_eq(String(town.get("_floor_id")), start_floor)
	assert_eq(Vector2(town.get("_player")), start_position)
	var equipped := (main.game_state()["inventory"] as Dictionary)["equipped"] as Dictionary
	assert_eq(String(equipped.get("armor", "")), "item.armor.qingzhu_jia")
	assert_eq(main.game_state().get("next_seed", null), rng_before["next_seed"])
	assert_eq(main.game_state().get(SkeletonGameState.RUN_SEED_KEY, null), rng_before["run_seed"])
	assert_eq(main.game_state().get(SkeletonGameState.RNG_CURSORS_KEY, {}), rng_before["cursors"])
	assert_true(main.has_save())

	var cold := SkeletonMain.new()
	cold.set_save_dir(save_dir)
	add_child_autofree(cold)
	cold.call("_on_continue_requested")
	assert_eq(cold.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(String(cold.game_state().get("player_tile", "")), QingheTownLayout.TILE_ID)
	var cold_equipped := (cold.game_state()["inventory"] as Dictionary)["equipped"] as Dictionary
	assert_eq(String(cold_equipped.get("armor", "")), "item.armor.qingzhu_jia")
	var cold_town := cold.current_screen() as SkeletonQingheTownScreen
	assert_eq(String(cold_town.get("_site_id")), QingheTownLayout.SITE_STREET,
		"presentation site resets honestly on cold Continue")
	assert_eq(String(cold_town.get("_floor_id")), QingheTownLayout.FLOOR_EXTERIOR,
		"presentation floor resets honestly on cold Continue")
	assert_eq(Vector2(cold_town.get("_player")),
		QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL),
		"presentation local coordinate resets honestly on cold Continue")


func test_main_routes_one_report_back_to_town() -> void:
	var main := SkeletonMain.new()
	_test_save_dir = "user://test_qinghe_living_town_%d_%d" % [OS.get_process_id(), Time.get_ticks_usec()]
	main.set_save_dir(_test_save_dir)
	main.set_run_seed(4242)
	add_child_autofree(main)
	main.call("_on_new_game_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	var town := main.current_screen() as SkeletonQingheTownScreen
	town.set("_site_id", QingheTownLayout.SITE_STREET)
	town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	town.set("_player", Vector2(SkeletonQingheTownScreen.RIVAL["pos"]))
	town.call("_update_actions")
	assert_true(town.rival_context_allowed())
	town.call("_on_rival")
	assert_eq(main.current_screen_id(), SkeletonScreen.BATTLE)
	var battle := main.current_screen()
	assert_true(String((battle.get_node("Margin/Box/Provenance") as Label).text).contains("清河镇自愿切磋"))
	var pause := battle.get_node("Margin/Box/Controls/Pause") as Button
	assert_true(pause.visible)
	pause.pressed.emit()
	assert_eq(pause.text, String(SkeletonBattleLog.UI["battle_continue"]))
	pause.pressed.emit()
	assert_eq(pause.text, String(SkeletonBattleLog.UI["battle_pause"]))
	(battle.get_node("Margin/Box/Controls/Back") as Button).pressed.emit()
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)


func test_day_schedule_hides_only_lu_qing_on_even_days_and_removes_focus() -> void:
	var state := SkeletonGameState.new_game(42)
	state["current_day"] = 2
	_town.set_context(_with_town_projection({"state": state, "a_he_tea_available": false}))
	_stand_with_npc("npc.qinghe.lu_qing")
	assert_eq(String(_town.get("_near_kind")), "")
	assert_eq(String(_town.get("_near_actor_id")), "")
	assert_false((_town.call("_visible_npcs") as Array).any(
		func(npc: Dictionary) -> bool: return String(npc["id"]) == "npc.qinghe.lu_qing"))
	state["current_day"] = 3
	_town.set_context(_with_town_projection({"state": state, "a_he_tea_available": false}))
	_stand_with_npc("npc.qinghe.lu_qing")
	assert_eq(String(_town.get("_near_actor_id")), "npc.qinghe.lu_qing")
	_town.call("_exit_building", QingheTownLayout.building(
		String(_npc("npc.qinghe.lu_qing")["site_id"])))
	assert_eq(String(_town.get("_near_actor_id")), "", "off-floor NPC must never retain focus")


func test_other_five_density_npcs_keep_presentation_visibility_on_even_days() -> void:
	var state := SkeletonGameState.new_game(42)
	state["current_day"] = 2
	_town.set_context(_with_town_projection({"state": state, "a_he_tea_available": false}))
	for npc_id in [
		"npc.qinghe.liu_yunniang", "npc.qinghe.shen_shuoshu", "npc.qinghe.liang_sihai",
		"npc.qinghe.song_sao", "npc.qinghe.zhao_yicheng",
	]:
		_stand_with_npc(npc_id)
		assert_eq(String(_town.get("_near_actor_id")), npc_id,
			"presentation-only density actor must remain unchanged: %s" % [npc_id])


func test_a_he_tea_button_emits_only_zero_argument_intent_and_fails_closed_when_unavailable() -> void:
	var state := SkeletonGameState.new_game(42)
	state["current_day"] = 1
	state["commodities"]["grain"] = 1
	state["satiety"] = 80
	var counts := [0]
	_town.a_he_tea_requested.connect(func() -> void: counts[0] += 1)
	_town.set_context(_with_town_projection({"state": state, "a_he_tea_available": true}))
	_stand_with_npc("npc.qinghe.a_he")
	var tea := _town.get("_tea") as Button
	assert_true(tea.visible)
	assert_false(tea.disabled)
	tea.pressed.emit()
	assert_eq(counts[0], 1)
	assert_true(tea.disabled, "one UI activation must not emit twice before Main refreshes")
	tea.pressed.emit()
	assert_eq(counts[0], 1)
	_town.set_context(_with_town_projection({"state": state, "a_he_tea_available": false}))
	_stand_with_npc("npc.qinghe.a_he")
	assert_true(tea.visible)
	assert_true(tea.disabled)
	tea.pressed.emit()
	assert_eq(counts[0], 1)



func test_day_schedule_uses_canonical_day_without_tea_availability() -> void:
	var state := SkeletonGameState.new_game(42)
	state["current_day"] = 2
	_town.set_context(_with_town_projection({"state": state}))
	_stand_with_npc("npc.qinghe.lu_qing")
	assert_eq(String(_town.get("_near_actor_id")), "")
	assert_false((_town.call("_visible_npcs") as Array).any(
		func(npc: Dictionary) -> bool: return String(npc["id"]) == "npc.qinghe.lu_qing"))
	assert_eq(state["current_day"], 2)


func test_day_schedule_invalid_days_cannot_fabricate_scheduled_npcs() -> void:
	for day in [null, "3", -1]:
		var state := SkeletonGameState.new_game(42)
		var context := _with_town_projection({"state": state})
		if day == null:
			(context["state"] as Dictionary).erase("current_day")
		else:
			context["state"]["current_day"] = day
		_town.set_context(context)
		for npc_id in ["npc.qinghe.a_he", "npc.qinghe.lin_wan", "npc.qinghe.lu_qing"]:
			_stand_with_npc(npc_id)
			assert_eq(String(_town.get("_near_actor_id")), "", "invalid day must not enable scheduled actor")
		_stand_with_npc("npc.qinghe.liu_yunniang")
		assert_eq(String(_town.get("_near_actor_id")), "npc.qinghe.liu_yunniang")


func test_a_he_tea_availability_requires_a_real_boolean() -> void:
	var state := SkeletonGameState.new_game(42)
	state["current_day"] = 1
	var count := [0]
	_town.a_he_tea_requested.connect(func() -> void: count[0] += 1)
	for available in [null, 1, "true", {}, []]:
		_town.set_context(_with_town_projection({"state": state, "a_he_tea_available": available}))
		_stand_with_npc("npc.qinghe.a_he")
		assert_true((_town.get("_tea") as Button).disabled)
		(_town.get("_tea") as Button).pressed.emit()
	assert_eq(count[0], 0)


func test_declared_west_gate_shows_live_offer_and_emits_one_exact_intent() -> void:
	var state := SkeletonGameState.new_game(42)
	var state_hash := StateHash.of(state)
	var projected := SkeletonMain.town_exit_projection(
		state, QingheTownLayout.EXIT_WEST_GATE)
	assert_eq(projected.keys(), ["exit_id", "target_id", "target_name", "offer", "binding"])
	assert_eq(String(projected["target_id"]), "tile.qinghe.bamboo_road")
	assert_eq(StateHash.of(state), state_hash, "exit projection must be read-only")
	var context := _with_town_projection({
		"state": state,
		"town_exit_offer": projected,
	})
	var emitted: Array[Array] = []
	_town.town_exit_requested.connect(func(
			exit_id: String, target_id: String, projection_binding: String) -> void:
		emitted.append([exit_id, target_id, projection_binding]))
	_town.set_context(context)
	_town.set("_player", QingheTownLayout.cell_center(Vector2i(0, 28)))
	_town.call("_update_actions")
	assert_eq(String(_town.get("_near_kind")), "town_exit")
	var action := _town.get("_site_action") as Button
	assert_true(action.visible)
	assert_false(action.disabled)
	assert_true(action.text.contains(String(projected["target_name"])))
	var quote := (projected["offer"] as Dictionary)["quote"] as Dictionary
	var notice := String((_town.get("_hint") as Label).text)
	assert_true(notice.contains(str(int(quote["days_elapsed"]))))
	assert_true(notice.contains(str(int((projected["offer"] as Dictionary)["satiety_after"]))))
	action.pressed.emit()
	assert_true((_town.get("_detail") as Control).visible, "full travel costs precede departure")
	assert_eq(emitted.size(), 0, "opening full costs is not a departure intent")
	assert_true((_town.get("_detail_text") as Label).text.contains(String(projected["target_name"])))
	action.pressed.emit()
	assert_eq(emitted, [[QingheTownLayout.EXIT_WEST_GATE,
		"tile.qinghe.bamboo_road", String(projected["binding"])]])
	assert_true(action.disabled, "one activation must not emit twice before Main changes screen")
	action.pressed.emit()
	assert_eq(emitted.size(), 1)
	assert_eq(StateHash.of(state), state_hash, "screen intent must not mutate canonical state")


func test_declared_exit_fails_closed_for_missing_or_tampered_offer() -> void:
	var state := SkeletonGameState.new_game(42)
	var valid := SkeletonMain.town_exit_projection(state, QingheTownLayout.EXIT_WEST_GATE)
	var forged_name := valid.duplicate(true)
	forged_name["target_name"] = "伪造目的地"
	var forged_offer := valid.duplicate(true)
	var offer := (forged_offer["offer"] as Dictionary).duplicate(true)
	offer["satiety_before"] = 99
	offer["satiety_cost"] = 39
	offer["satiety_after"] = 60
	forged_offer["offer"] = offer
	var emitted := [0]
	_town.town_exit_requested.connect(func(
			_exit_id: String, _target_id: String, _projection_binding: String) -> void:
		emitted[0] += 1)
	for case in [
		{"state": state, "projection": {}},
		{"state": state, "projection": {
			"exit_id": QingheTownLayout.EXIT_WEST_GATE,
			"target_id": "tile.qinghe.town",
			"target_name": "伪造目的地",
			"offer": valid["offer"],
			"binding": valid["binding"],
		}},
		{"state": state, "projection": forged_name},
		{"state": state, "projection": forged_offer},
	]:
		_town.set_context(_with_town_projection({
			"state": case["state"],
			"town_exit_offer": case["projection"],
		}))
		_town.set("_player", QingheTownLayout.cell_center(Vector2i(0, 28)))
		_town.call("_update_actions")
		assert_eq(String(_town.get("_near_kind")), "town_exit")
		var action := _town.get("_site_action") as Button
		assert_true(action.visible)
		assert_true(action.disabled, "malformed exit DTO must fail closed")
		action.pressed.emit()
	assert_eq(emitted[0], 0)


# A171 regressions: valid travel DTOs must retain the existing World risk boundary.
func test_a171_exit_terminal_quote_is_disclosed_and_cannot_emit_by_any_activation() -> void:
	var state := SkeletonGameState.new_game(42)
	state["current_day"] = 3
	state["satiety"] = 40
	var projected := SkeletonMain.town_exit_projection(state, QingheTownLayout.EXIT_WEST_GATE)
	var offer: Dictionary = projected["offer"]
	assert_true(offer["allowed"], "fixture remains a legal reducer offer")
	assert_true(offer["terminal_on_arrival"], "fixture arrives with no food")
	var emitted: Array = []
	_town.town_exit_requested.connect(func(a: String, b: String, c: String) -> void: emitted.append([a,b,c]))
	_town.set_context(_with_town_projection({"state": state, "town_exit_offer": projected}))
	_town.set("_player", QingheTownLayout.cell_center(Vector2i(0, 28)))
	_town.call("_update_actions")
	var action := _town.get("_site_action") as Button
	assert_true(action.visible)
	assert_true(action.disabled, "terminal arrival must not be executable from Town")
	assert_string_contains((_town.get("_hint") as Label).text,
		String(SkeletonBattleLog.UI["travel_terminal"]) % [40, 0])
	_dispatch_interact_input()
	action.pressed.emit()
	assert_eq(emitted, [], "ordinary E and button activation must both reject")
	action.disabled = false
	action.pressed.emit()
	assert_eq(emitted, [], "handler must recheck risk even if a stale control was enabled")


func test_a171_exit_quote_takes_priority_over_retained_tea_receipt() -> void:
	for satiety in [60, 40]:
		var state := SkeletonGameState.new_game(42)
		state["satiety"] = satiety
		var projected := SkeletonMain.town_exit_projection(state, QingheTownLayout.EXIT_WEST_GATE)
		var offer: Dictionary = projected["offer"]
		var receipt := "茶食收据：粮食 2→1，温饱 40→60"
		_town.set_context(_with_town_projection({"state": state,
			"town_exit_offer": projected, "a_he_tea_receipt": receipt}))
		_town.set("_player", QingheTownLayout.cell_center(Vector2i(0, 28)))
		_town.call("_update_actions")
		var quote_text := String(SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_town_exit"]) % [
			projected["target_name"], offer["quote"]["days_elapsed"],
			offer["satiety_before"], offer["satiety_after"]]
		assert_true((_town.get("_hint") as Label).text.contains(quote_text),
			"current travel price must remain visible after tea")
		assert_eq(String(_town.get("_tea_receipt")), receipt, "keep the existing receipt")
		if satiety == 40:
			assert_string_contains((_town.get("_hint") as Label).text,
				String(SkeletonBattleLog.UI["travel_terminal"]) % [40, 0])


func test_a171_exit_e_key_emits_the_same_exact_once_intent_as_the_button() -> void:
	var state := SkeletonGameState.new_game(42)
	var projected := SkeletonMain.town_exit_projection(state, QingheTownLayout.EXIT_WEST_GATE)
	var emitted: Array = []
	_town.town_exit_requested.connect(func(a: String,b: String,c: String) -> void: emitted.append([a,b,c]))
	_town.set_context(_with_town_projection({"state": state, "town_exit_offer": projected}))
	_town.set("_player", QingheTownLayout.cell_center(Vector2i(0, 28)))
	_town.call("_update_actions")
	var before := StateHash.of(state)
	_dispatch_interact_input()
	assert_true(emitted.is_empty(), "first E shows travel cost without committing")
	assert_eq(StateHash.of(state), before)
	assert_true((_town.get("_detail") as Control).visible)
	for i in 3: await get_tree().process_frame
	assert_false((_town.get("_detail_text") as Label).text.is_empty(), "complete travel quote precedes explicit confirmation")
	(_town.get("_site_action") as Button).pressed.emit()
	assert_eq(emitted, [[projected["exit_id"],projected["target_id"],projected["binding"]]])
	_dispatch_interact_input()
	assert_eq(emitted.size(), 1, "held or repeated E cannot emit twice before Main responds")


func test_a172_wardrobe_e_opens_equipment_once_and_ignores_echo_release_and_modal() -> void:
	var context := _journal_context()
	(context["state"] as Dictionary)[SkeletonGameState.SATIETY_KEY] = 80
	_town.set_context(context)
	_stand_with_npc("npc.qinghe.liu_yunniang")
	var journal := _town.get("_journal") as SkeletonQingheJournal
	var before := JSON.stringify(_town.get("_context"))
	watch_signals(_town)
	for pressed in [false, true]:
		var ignored := InputEventKey.new()
		ignored.keycode = KEY_E
		ignored.pressed = pressed
		ignored.echo = pressed
		_town.get_viewport().push_input(ignored, true)
		assert_false(journal.visible, "release and repeated E must not open the page")
	_dispatch_interact_input()
	assert_true(journal.visible, "the actual E event must open the focused clothing action")
	assert_eq(journal.current_page(), SkeletonQingheJournal.PAGE_EQUIPMENT)
	journal.call("_show_page", SkeletonQingheJournal.PAGE_INVENTORY)
	_dispatch_interact_input()
	assert_eq(journal.current_page(), SkeletonQingheJournal.PAGE_INVENTORY,
		"modal E must not reopen/reset the underlying wardrobe")
	assert_eq(JSON.stringify(_town.get("_context")), before)
	assert_signal_emit_count(_town, "equip_requested", 0)
	assert_signal_emit_count(_town, "unequip_requested", 0)
	assert_signal_emit_count(_town, "consume_requested", 0)


func test_a172_stale_wardrobe_distance_and_terminal_cannot_open() -> void:
	var context := _journal_context()
	(context["state"] as Dictionary)[SkeletonGameState.SATIETY_KEY] = 80
	var journal := _town.get("_journal") as SkeletonQingheJournal
	for arm in ["distance", "terminal", "away", "hidden"]:
		_town.show()
		_town.set_context(context)
		_stand_with_npc("npc.qinghe.liu_yunniang")
		_town.call("_close_journal")
		assert_false((_town.get("_wardrobe") as Button).disabled)
		# Do not refresh cached proximity: activation must validate its live prerequisites.
		match arm:
			"distance": _town.set("_player", QingheTownLayout.cell_center(Vector2i(9, 15)))
			"terminal": (_town.get("_context")["state"] as Dictionary)[SkeletonGameState.SATIETY_KEY] = 0
			"away": (_town.get("_context")["state"] as Dictionary)["player_tile"] = "tile.qinghe.bamboo_road"
			"hidden": _town.hide()
		var before := JSON.stringify(_town.get("_context"))
		_town.call("_on_wardrobe")
		assert_false(journal.visible, "%s must reject even with a formerly enabled button" % arm)
		assert_eq(JSON.stringify(_town.get("_context")), before)
	_town.show()

func _place_at_sihai_rest() -> void:
	_town.call("_enter_building", QingheTownLayout.building(QingheTownLayout.SIHAI_INN_ID))
	_town.call("_change_floor", QingheTownLayout.FLOOR_2)
	_town.set("_player", QingheTownLayout.sihai_inn_rest_zone().get_center())
	_town.call("_update_actions")


func test_sihai_rest_is_second_floor_zone_only_and_emits_one_zero_arg_intent() -> void:
	var state := SkeletonGameState.new_game(42)
	state["coin"] = 10
	state["player"]["stats"]["hp"] = 40
	var count := [0]
	_town.qinghe_inn_rest_requested.connect(func() -> void: count[0] += 1)
	_town.set_context(_with_town_projection({"state": state, "qinghe_inn_rest_available": true}))
	var action := _town.get("_housing_rest") as Button
	assert_false(action.visible)
	_place_at_sihai_rest()
	assert_eq(String(_town.get("_near_kind")), "housing_rest")
	assert_true(action.visible)
	assert_false(action.disabled)
	assert_eq(action.text, "投宿歇脚（5 文，恢复 30 气血）")
	assert_same(_town.call("_primary_local_action"), action,
		"the existing keyboard/controller primary action reaches the visible rest")
	_dispatch_interact_input()
	assert_eq(count[0], 0, "E opens the complete short-rest quote before any intent")
	assert_true((_town.get("_detail") as Control).visible)
	assert_true((_town.get("_detail_text") as Label).text.contains(
		String(SkeletonBattleLog.QINGHE_TOWN_TEXT["qinghe_inn_rest_quote"])))
	_dispatch_accept_input()
	_dispatch_accept_input()
	assert_eq(count[0], 1, "explicit confirmation after the quote is exactly one-shot")

	_town.set_context(_with_town_projection({"state": state, "qinghe_inn_rest_available": true}))
	_place_at_sihai_rest()
	action.grab_focus()
	_dispatch_accept_input()
	_dispatch_accept_input()
	assert_eq(count[0], 2, "the established ui_accept route is exactly one-shot")

	for arm in ["inn_floor_1", "inn_outside", "yun_floor_2", "exterior", "unavailable"]:
		_town.set_context(_with_town_projection({"state": state,
			"qinghe_inn_rest_available": arm != "unavailable"}))
		if arm == "exterior":
			_town.call("_exit_building", QingheTownLayout.building(QingheTownLayout.SIHAI_INN_ID))
		elif arm == "yun_floor_2":
			_town.call("_enter_building", QingheTownLayout.building("qinghe.yunshang_cloth"))
			_town.call("_change_floor", QingheTownLayout.FLOOR_2)
			_town.set("_player", QingheTownLayout.sihai_inn_rest_zone().get_center())
		elif arm == "inn_floor_1":
			_town.call("_enter_building", QingheTownLayout.building(QingheTownLayout.SIHAI_INN_ID))
			_town.set("_player", QingheTownLayout.sihai_inn_rest_zone().get_center())
		else:
			_place_at_sihai_rest()
			if arm == "inn_outside":
				_town.set("_player", QingheTownLayout.sihai_inn_rest_zone().end + Vector2.ONE)
		_town.call("_update_actions")
		assert_false(bool(_town.call("housing_rest_context_allowed")), arm)
		if arm == "unavailable":
			assert_true(action.visible, "the local unavailable service retains its disabled reason")
			assert_true(action.disabled)
		else:
			assert_false(action.visible, arm)
		_dispatch_interact_input()
		_dispatch_accept_input()
		assert_eq(count[0], 2, "%s rejects both real input paths" % [arm])

	var zone := QingheTownLayout.sihai_inn_rest_zone()
	var center := zone.get_center()
	var outside_edges := [
		Vector2(zone.position.x - 1.0, center.y),
		Vector2(zone.end.x, center.y),
		Vector2(center.x, zone.position.y - 1.0),
		Vector2(center.x, zone.end.y),
		zone.position - Vector2.ONE,
		Vector2(zone.end.x, zone.position.y - 1.0),
		Vector2(zone.position.x - 1.0, zone.end.y),
		zone.end,
	]
	for point in outside_edges:
		_town.set_context(_with_town_projection(
			{"state": state, "qinghe_inn_rest_available": true}))
		_town.call("_enter_building", QingheTownLayout.building(QingheTownLayout.SIHAI_INN_ID))
		_town.call("_change_floor", QingheTownLayout.FLOOR_2)
		_town.set("_player", point)
		_town.call("_update_actions")
		assert_false(bool(_town.call("housing_rest_context_allowed")),
			"outside edge %s must fail closed" % [point])
		_dispatch_interact_input()
		_dispatch_accept_input()
		assert_eq(count[0], 2, "outside edge %s emits neither path" % [point])


func test_a175_inn_rest_rejects_hidden_and_modal_stale_actions() -> void:
	var state := SkeletonGameState.new_game(42)
	state["coin"] = 10
	state["player"]["stats"]["hp"] = 40
	var count := [0]
	_town.qinghe_inn_rest_requested.connect(func() -> void: count[0] += 1)
	for arm in ["hidden", "modal"]:
		_town.show()
		_town.call("_close_journal")
		_town.set_context(_with_town_projection({"state": state, "qinghe_inn_rest_available": true}))
		_place_at_sihai_rest()
		assert_true(_town.housing_rest_context_allowed())
		assert_false((_town.get("_housing_rest") as Button).disabled)
		if arm == "hidden": _town.hide()
		else: _town.call("_open_journal")
		var before := JSON.stringify(_town.get("_context"))
		assert_false(_town.housing_rest_context_allowed(), arm)
		_town.call("_on_qinghe_inn_rest")
		assert_eq(count[0], 0, arm)
		assert_false(bool(_town.get("_housing_rest_pending")), arm)
		assert_eq(JSON.stringify(_town.get("_context")), before, arm)
	_town.show()
	_town.call("_close_journal")


func test_a175_inn_rest_rejects_malformed_availability_and_detached_screen() -> void:
	var state := SkeletonGameState.new_game(42)
	state["coin"] = 10
	state["player"]["stats"]["hp"] = 40
	var count := [0]
	_town.qinghe_inn_rest_requested.connect(func() -> void: count[0] += 1)
	for value in [1, "true", [], {}, null, false]:
		_town.set_context(_with_town_projection({"state": state, "qinghe_inn_rest_available": value}))
		_place_at_sihai_rest()
		assert_false(_town.housing_rest_context_allowed(), str(value))
		assert_true((_town.get("_housing_rest") as Button).visible, "A18 preserves the nearby service with an unavailable action")
		assert_true((_town.get("_housing_rest") as Button).disabled)
		_town.call("_on_qinghe_inn_rest")
		assert_eq(count[0], 0)
	_town.set_context(_with_town_projection({"state": state, "qinghe_inn_rest_available": true}))
	_place_at_sihai_rest()
	assert_true(_town.housing_rest_context_allowed())
	var owner_node := _town.get_parent()
	owner_node.remove_child(_town)
	assert_false(_town.housing_rest_context_allowed())
	_town.call("_on_qinghe_inn_rest")
	assert_eq(count[0], 0)
	owner_node.add_child(_town)


func test_a175_exit_quote_takes_priority_over_retained_housing_receipt() -> void:
	for satiety in [60, 40]:
		var state := SkeletonGameState.new_game(42)
		state["satiety"] = satiety
		var projected := SkeletonMain.town_exit_projection(state, QingheTownLayout.EXIT_WEST_GATE)
		var offer: Dictionary = projected["offer"]
		var receipt := "短歇收据：钱币 10→5，气血 40→70"
		_town.set_context(_with_town_projection({"state": state,
			"town_exit_offer": projected, "qinghe_inn_rest_receipt": receipt}))
		_town.set("_player", QingheTownLayout.cell_center(Vector2i(0, 28)))
		_town.call("_update_actions")
		var quote_text := String(SkeletonBattleLog.QINGHE_TOWN_TEXT["notice_town_exit"]) % [
			projected["target_name"], offer["quote"]["days_elapsed"],
			offer["satiety_before"], offer["satiety_after"]]
		assert_true((_town.get("_hint") as Label).text.contains(quote_text),
			"current travel price must remain visible after inn rest")
		assert_eq(String(_town.get("_housing_rest_receipt")), receipt, "keep the existing receipt")
		if satiety == 40:
			assert_string_contains((_town.get("_hint") as Label).text,
				String(SkeletonBattleLog.UI["travel_terminal"]) % [40, 0])
