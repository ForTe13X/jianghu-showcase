extends GutTest


const TOWN_SCENE := preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.tscn")

var _town: SkeletonQingheTownScreen


func before_each() -> void:
	_town = TOWN_SCENE.instantiate()
	var state := SkeletonGameState.new_game(1707)
	_town.enter({
		"state": state,
		"location_projection": SkeletonMain.town_location_projection(state),
		"consumables": [],
	})
	add_child_autofree(_town)


func _press(keycode: Key, echo := false) -> void:
	var event := InputEventKey.new()
	event.keycode = keycode
	event.pressed = true
	event.echo = echo
	_town.call("_input", event)


func _release(keycode: Key) -> void:
	var event := InputEventKey.new()
	event.keycode = keycode
	event.pressed = false
	_town.call("_input", event)


func _snapshot(town: SkeletonQingheTownScreen = _town) -> Dictionary:
	return town.call("_visual_snapshot") as Dictionary


func _building_state(snapshot: Dictionary, site_id: String) -> Dictionary:
	for state_v in snapshot.get("buildings", []) as Array:
		if state_v is Dictionary and String((state_v as Dictionary).get("site_id", "")) == site_id:
			return state_v as Dictionary
	return {}


func _assert_exterior_roofs(snapshot: Dictionary) -> void:
	assert_eq(String(snapshot["site_id"]), QingheTownLayout.SITE_STREET)
	assert_eq(String(snapshot["floor_id"]), QingheTownLayout.FLOOR_EXTERIOR)
	assert_eq(int(snapshot["hidden_roof_count"]), 0)
	var states := snapshot["buildings"] as Array
	var expected_ids: Array[String] = []
	for entry: Dictionary in QingheTownLayout.BUILDINGS:
		expected_ids.append(String(entry["id"]))
	var actual_ids: Array[String] = []
	for state_v: Dictionary in states:
		actual_ids.append(String(state_v["site_id"]))
	assert_eq(states.size(), expected_ids.size())
	assert_eq(actual_ids, expected_ids, "every live roof has its exact source identity and order")
	assert_has(actual_ids, QingheTownLayout.SOUTH_RESIDENCE_ID)
	for state_v in states:
		var state := state_v as Dictionary
		assert_eq(String(state["state"]), "exterior_roof", String(state["site_id"]))
		assert_false(bool(state["roof_hidden"]), String(state["site_id"]))


func _reset_exterior(player: Vector2) -> void:
	_town.set("_site_id", QingheTownLayout.SITE_STREET)
	_town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	_town.set("_transition", "none")
	_town.set("_player", player)
	_town.call("_sync_location_projection")
	_town.call("_sync_camera")
	_town.call("_update_actions")


func _enter_through_real_door(entry: Dictionary) -> bool:
	_reset_exterior(QingheTownLayout.exterior_spawn(entry))
	var offset := QingheTownLayout.interior_spawn(entry) - QingheTownLayout.exterior_spawn(entry)
	return bool(_town.call("_move_with_presentation", offset, 0.0, true))


func _save_bytes(dir_path: String) -> PackedByteArray:
	return FileAccess.get_file_as_bytes(ProjectSettings.globalize_path(
		dir_path.path_join("save.json")))


func _assert_same_coordinate(actual: Vector2, expected: Vector2, label: String) -> void:
	if is_nan(expected.x):
		assert_true(is_nan(actual.x), "%s x must remain NAN" % label)
	else:
		assert_eq(actual.x, expected.x, "%s x" % label)
	if is_nan(expected.y):
		assert_true(is_nan(actual.y), "%s y must remain NAN" % label)
	else:
		assert_eq(actual.y, expected.y, "%s y" % label)


func _assert_local_ui_inert(town: SkeletonQingheTownScreen, label: String) -> void:
	assert_eq(String(town.get("_near_kind")), "", "%s near kind" % label)
	assert_eq(String(town.get("_near_actor_id")), "", "%s near actor" % label)
	for field in ["_scavenge", "_rival", "_disturb", "_violent", "_talk", "_tea",
			"_wardrobe", "_housing_rest", "_site_action"]:
		var button := town.get(field) as Button
		assert_not_null(button, "%s %s" % [label, field])
		assert_true(not button.visible or button.disabled,
			"%s %s must not be interactive" % [label, field])
	assert_false((town.get("_interaction_sheet") as PanelContainer).visible,
		"%s interaction sheet" % label)


func _set_public_transition_tuple(town: SkeletonQingheTownScreen, site_id: String,
		floor_id: String, transition: String) -> void:
	var projection := town.location_projection()
	if projection.is_empty():
		projection = QingheTownLayout.location_projection()
	projection["tile_id"] = QingheTownLayout.TILE_ID
	projection["site_id"] = site_id
	projection["floor_id"] = floor_id
	projection["transition"] = transition
	town.set("_location_projection", projection)


func _arm_stale_local_controls(town: SkeletonQingheTownScreen) -> void:
	town.set("_near_kind", "talk")
	town.set("_near_actor_id", "npc.qinghe.liu_yunniang")
	for field in ["_talk", "_site_action", "_scavenge", "_housing_rest"]:
		var button := town.get(field) as Button
		button.visible = true
		button.disabled = false
	(town.get("_interaction_sheet") as PanelContainer).visible = true


func _assert_transition_fail_closed(town: SkeletonQingheTownScreen, label: String) -> void:
	assert_false(bool(town.call("_projection_allowed")), "%s projection" % label)
	var snapshot := town.call("_visual_snapshot") as Dictionary
	assert_false(bool(snapshot["local_context_valid"]), "%s local context" % label)
	assert_eq(String(snapshot["transition"]), "none", "%s transition" % label)
	_assert_exterior_roofs(snapshot)
	assert_eq(snapshot["collision_plane"], {
		"site_id": QingheTownLayout.SITE_STREET,
		"floor_id": QingheTownLayout.FLOOR_EXTERIOR,
	}, "%s collision" % label)
	assert_eq(snapshot["visible_npc_ids"], [], "%s visible" % label)
	assert_eq(snapshot["focusable_npc_ids"], [], "%s focusable" % label)
	assert_eq(snapshot["enabled_local_interactions"], [], "%s actions" % label)


func _malformed_coordinate_arms(entry: Dictionary, floor_id: String) -> Array:
	var area := QingheTownLayout.footprint(entry)
	var partitions := (entry.get("partitions", {}) as Dictionary).get(floor_id, []) as Array
	var anchor := QingheTownLayout.interior_spawn(entry) if floor_id == QingheTownLayout.FLOOR_1 \
		else QingheTownLayout.stair_zone(entry).get_center()
	var arms := [
		{"kind": "off_footprint", "point": QingheTownLayout.cell_center(
			Vector2i(area.position.x - 1, area.position.y + 1))},
		{"kind": "solid_ring", "point": QingheTownLayout.cell_center(area.position)},
		{"kind": "nan_x", "point": Vector2(NAN, anchor.y)},
		{"kind": "nan_y", "point": Vector2(anchor.x, NAN)},
		{"kind": "inf_x", "point": Vector2(INF, anchor.y)},
		{"kind": "inf_y", "point": Vector2(anchor.x, -INF)},
	]
	for index in partitions.size():
		var partition := partitions[index] as Rect2i
		arms.append({"kind": "solid_partition_%d" % index,
			"point": QingheTownLayout.cell_center(partition.position)})
	return arms


func test_partitionless_residence_retains_every_other_malformed_coordinate_probe() -> void:
	var residence := QingheTownLayout.building(QingheTownLayout.SOUTH_RESIDENCE_ID)
	assert_eq(residence["partitions"][QingheTownLayout.FLOOR_1], [])
	var arms := _malformed_coordinate_arms(residence, QingheTownLayout.FLOOR_1)
	var kinds: Array[String] = []
	for arm: Dictionary in arms:
		kinds.append(String(arm["kind"]))
		assert_false(bool(QingheTownLayout.validated_local_context(
			QingheTownLayout.SOUTH_RESIDENCE_ID, QingheTownLayout.FLOOR_1,
			arm["point"] as Vector2, "none")["valid"]), String(arm["kind"]))
	assert_eq(kinds, ["off_footprint", "solid_ring", "nan_x", "nan_y", "inf_x", "inf_y"])
	# The existing Main-backed every-plane test executes all these arms with
	# rollback, UI, state, save-byte and RNG checks for the residence too.
	_assert_exterior_roofs(_snapshot())


func test_blocked_atomic_nudge_preserves_last_accepted_facing_and_is_idle() -> void:
	_town.set("_facing_row", 2)
	_town.set("_walk_frame", 0)
	_town.set("_walk_clock", 0.0)
	var start := Vector2(17, QingheTownLayout.cell_center(Vector2i(1, 10)).y)
	_town.set("_player", start)
	var press := InputEventKey.new()
	press.keycode = KEY_LEFT
	press.pressed = true
	_town.call("_input", press)
	assert_eq(Vector2(_town.get("_player")), start)
	assert_eq(int(_town.get("_facing_row")), 2,
		"a rejected nudge must retain the most recent accepted facing")
	assert_eq(int(_town.get("_walk_frame")), 0,
		"a rejected nudge must not play a walk frame")
	assert_eq(float(_town.get("_walk_clock")), 0.0,
		"a rejected nudge must not advance the walk clock")


func test_four_accepted_directions_walk_then_release_to_idle_with_retained_facing() -> void:
	var arms := [
		{"key": KEY_DOWN, "axis": Vector2.DOWN, "row": 0},
		{"key": KEY_LEFT, "axis": Vector2.LEFT, "row": 1},
		{"key": KEY_RIGHT, "axis": Vector2.RIGHT, "row": 2},
		{"key": KEY_UP, "axis": Vector2.UP, "row": 3},
	]
	for arm in arms:
		var start := QingheTownLayout.cell_center(QingheTownLayout.JUNCTION_CELL)
		_reset_exterior(start)
		_press(arm["key"])
		assert_eq(Vector2(_town.get("_player")), start + Vector2(arm["axis"]) \
			* SkeletonQingheTownScreen.KEY_NUDGE_DISTANCE, str(arm["axis"]))
		assert_eq(int(_town.get("_facing_row")), int(arm["row"]), str(arm["axis"]))
		assert_true(int(_town.get("_walk_frame")) in [1, 2], str(arm["axis"]))
		var walking := _snapshot()["player"] as Dictionary
		assert_true(String(walking["frame_kind"]).begins_with("walk_"), str(arm["axis"]))
		_release(arm["key"])
		assert_eq(int(_town.get("_walk_frame")), 0)
		assert_eq(int(_town.get("_facing_row")), int(arm["row"]))
		assert_eq(String((_snapshot()["player"] as Dictionary)["frame_kind"]), "idle")


func test_door_transitions_face_the_actual_accepted_displacement() -> void:
	var yun := QingheTownLayout.building("qinghe.yunshang_cloth")
	var enter_start := Vector2(224, 304)
	var enter_requested := Vector2(15, -1)
	var enter_landing := Vector2(232, 296)
	_reset_exterior(enter_start)
	_town.set("_facing_row", 0)
	assert_true(bool(_town.call("_move_with_presentation", enter_requested, 0.0, true)))
	assert_eq(Vector2(_town.get("_player")), enter_landing)
	assert_eq(Vector2(_town.get("_player")) - enter_start, Vector2(8, -8))
	assert_eq(int(_town.get("_facing_row")), 3,
		"the accepted landing has a vertical up tie, regardless of requested dominant X")
	assert_eq(int((_snapshot()["player"] as Dictionary)["facing_row"]), 3)
	assert_eq(String(_snapshot()["transition"]), "door_in")
	assert_eq(String(_town.location_projection()["transition"]), "door_in")

	var exit_start := Vector2(224, 280)
	var exit_requested := Vector2(15, 9)
	var exit_landing := QingheTownLayout.exterior_spawn(yun)
	_town.set("_player", exit_start)
	_town.call("_sync_location_projection")
	_town.set("_facing_row", 3)
	assert_true(bool(_town.call("_move_with_presentation", exit_requested, 0.0, true)))
	assert_eq(Vector2(_town.get("_player")), exit_landing)
	assert_eq(Vector2(_town.get("_player")) - exit_start, Vector2(8, 32))
	assert_eq(int(_town.get("_facing_row")), 0,
		"the accepted exterior landing is down-dominant, regardless of requested dominant X")
	assert_eq(String(_snapshot()["transition"]), "door_out")
	assert_eq(String(_town.location_projection()["transition"]), "door_out")


func test_rejected_held_diagonal_echo_journal_and_bad_vectors_are_presentation_pure() -> void:
	# A cell whose right neighbour is an authored building wall (the cloth shop's
	# west face). (7,6) used to serve here; the west lane is built on now, so the
	# probe moved down to the open stretch below that block.
	var wall_start := QingheTownLayout.cell_center(Vector2i(7, 16))
	_reset_exterior(wall_start)
	assert_true(bool(_town.call("_move_with_presentation", Vector2.LEFT * 8.0,
		0.06, false)))
	var accepted_position := Vector2(_town.get("_player"))
	assert_eq(int(_town.get("_facing_row")), 1)
	assert_ne(int(_town.get("_walk_frame")), 0)
	assert_false(bool(_town.call("_move_with_presentation", Vector2.RIGHT * 16.0,
		0.20, false)), "held motion must stop at the authored wall")
	assert_eq(Vector2(_town.get("_player")), accepted_position)
	assert_eq(int(_town.get("_facing_row")), 1)
	assert_eq(int(_town.get("_walk_frame")), 0)
	assert_eq(float(_town.get("_walk_clock")), 0.0)

	_reset_exterior(QingheTownLayout.cell_center(QingheTownLayout.JUNCTION_CELL))
	assert_true(bool(_town.call("_move_with_presentation", Vector2(8, 8),
		0.0, true)))
	assert_eq(int(_town.get("_facing_row")), 0,
		"equal diagonal components deterministically use the vertical row")
	_release(KEY_DOWN)
	var yun := QingheTownLayout.building("qinghe.yunshang_cloth")
	_town.call("_enter_building", yun)
	var rejected_corner := Vector2(239, 155)
	_town.set("_player", rejected_corner)
	_town.set("_facing_row", 2)
	_town.set("_walk_frame", 1)
	_town.set("_walk_clock", 0.04)
	assert_false(bool(_town.call("_move_with_presentation", Vector2(5, 5),
		0.04, false)))
	assert_eq(Vector2(_town.get("_player")), rejected_corner)
	assert_eq(int(_town.get("_facing_row")), 2)
	assert_eq(int(_town.get("_walk_frame")), 0)

	_reset_exterior(QingheTownLayout.cell_center(QingheTownLayout.JUNCTION_CELL))
	_town.set("_facing_row", 3)
	_town.set("_walk_frame", 1)
	_town.set("_walk_clock", 0.05)
	var stable := Vector2(_town.get("_player"))
	_press(KEY_RIGHT, true)
	assert_eq(Vector2(_town.get("_player")), stable)
	assert_eq(int(_town.get("_facing_row")), 3)
	assert_eq(int(_town.get("_walk_frame")), 0)
	assert_true(bool(_town.call("_move_with_presentation", Vector2.RIGHT * 8.0,
		0.0, true)))
	_town.call("_open_journal")
	assert_true((_town.get("_journal") as SkeletonQingheJournal).visible)
	assert_eq(int(_town.get("_walk_frame")), 0)
	_town.call("_close_journal")
	stable = Vector2(_town.get("_player"))
	for bad_offset in [Vector2(NAN, 0.0), Vector2(INF, 0.0), Vector2.ZERO]:
		assert_false(bool(_town.call("_move_with_presentation", bad_offset,
			0.20, false)))
		assert_eq(Vector2(_town.get("_player")), stable)
		assert_eq(int(_town.get("_facing_row")), 2)
		assert_eq(int(_town.get("_walk_frame")), 0)
	for bad_elapsed in [NAN, INF]:
		assert_false(bool(_town.call("_move_with_presentation", Vector2.RIGHT * 8.0,
			bad_elapsed, false)))
		assert_eq(Vector2(_town.get("_player")), stable)
		assert_eq(int(_town.get("_facing_row")), 2)
		assert_eq(int(_town.get("_walk_frame")), 0)


func test_rejected_door_overshoot_and_invalid_or_away_context_stay_idle() -> void:
	_reset_exterior(QingheTownLayout.cell_center(Vector2i(75, 34)))
	_town.set("_facing_row", 2)
	_town.set("_walk_frame", 1)
	_town.set("_walk_clock", 0.07)
	var start := Vector2(_town.get("_player"))
	assert_false(bool(_town.call("_move_with_presentation", Vector2.DOWN * 48.0,
		0.20, false)))
	assert_eq(Vector2(_town.get("_player")), start)
	assert_eq(int(_town.get("_facing_row")), 2)
	assert_eq(int(_town.get("_walk_frame")), 0)
	assert_eq(String(_town.get("_transition")), "none")
	_assert_exterior_roofs(_snapshot())

	var yun := QingheTownLayout.building("qinghe.yunshang_cloth")
	assert_true(_enter_through_real_door(yun))
	assert_eq(int(_snapshot()["hidden_roof_count"]), 1)
	var away_state := SkeletonGameState.new_game(1708)
	away_state["player_tile"] = "tile.qinghe.bamboo_road"
	_town.set("_walk_frame", 2)
	_town.set("_walk_clock", 0.09)
	_town.set_context({
		"state": away_state,
		"location_projection": QingheTownLayout.location_projection(),
	})
	assert_eq(int(_town.get("_walk_frame")), 0)
	assert_eq(float(_town.get("_walk_clock")), 0.0)
	assert_false(bool(_snapshot()["town_context_valid"]))
	assert_eq(String(_town.get("_site_id")), QingheTownLayout.SITE_STREET)
	assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_EXTERIOR)
	assert_eq(String(_town.get("_transition")), "none")
	assert_eq(Vector2(_town.get("_player")),
		QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL))
	assert_eq(_town.location_projection(), {})
	_assert_exterior_roofs(_snapshot())
	_town.set("_site_id", "qinghe.yunshang_cloth")
	_town.set("_floor_id", QingheTownLayout.FLOOR_2)
	_town.set("_transition", "forged")
	var forged_away := _snapshot()
	assert_false(bool(forged_away["local_context_valid"]))
	assert_eq(String(forged_away["transition"]), "none")
	_assert_exterior_roofs(forged_away)
	var away_position := Vector2(_town.get("_player"))
	_press(KEY_LEFT)
	assert_eq(Vector2(_town.get("_player")), away_position)
	assert_eq(int(_town.get("_walk_frame")), 0)


func test_exterior_and_real_door_entry_snapshot_agree_on_roof_floor_focus_actions_and_camera() -> void:
	var exterior := _snapshot()
	assert_true(bool(exterior["town_context_valid"]))
	assert_true(bool(exterior["local_context_valid"]))
	_assert_exterior_roofs(exterior)
	var expected_ids := []
	for entry in QingheTownLayout.BUILDINGS:
		expected_ids.append(String(entry["id"]))
	var actual_ids := []
	for state_v in exterior["buildings"] as Array:
		actual_ids.append(String((state_v as Dictionary)["site_id"]))
	assert_eq(actual_ids, expected_ids)

	var yun := QingheTownLayout.building("qinghe.yunshang_cloth")
	assert_true(_enter_through_real_door(yun))
	var interior := _snapshot()
	assert_eq(String(interior["site_id"]), String(yun["id"]))
	assert_eq(String(interior["floor_id"]), QingheTownLayout.FLOOR_1)
	assert_eq(int(interior["hidden_roof_count"]), 1)
	for state_v in interior["buildings"] as Array:
		var state := state_v as Dictionary
		if String(state["site_id"]) == String(yun["id"]):
			assert_eq(String(state["state"]), "interior_floor_1")
			assert_true(bool(state["roof_hidden"]))
		else:
			assert_eq(String(state["state"]), "exterior_roof")
			assert_false(bool(state["roof_hidden"]))
	assert_eq(interior["collision_plane"], {
		"site_id": String(yun["id"]), "floor_id": QingheTownLayout.FLOOR_1})
	assert_eq(interior["visible_npc_ids"], ["npc.qinghe.liu_yunniang"])
	assert_eq(interior["focusable_npc_ids"], [])
	assert_eq(interior["enabled_local_interactions"], ["door_out"])
	assert_eq(Vector2((interior["camera"] as Dictionary)["target"]),
		(_town.get("_camera") as Camera2D).position)
	assert_eq(Vector2((interior["camera"] as Dictionary)["viewport_size"]),
		QingheTownLayout.VIEWPORT_SIZE)
	assert_eq((interior["camera"] as Dictionary)["world_bounds"],
		Rect2(Vector2.ZERO, QingheTownLayout.MAP_SIZE))
	var header := String((_town.get("_location") as Label).text)
	assert_true(header.contains(String(SkeletonBattleLog.QINGHE_TOWN_TEXT[yun["name_key"]])))
	assert_true(header.contains(String(SkeletonBattleLog.QINGHE_TOWN_TEXT["floor_one"])))
	assert_false(QingheTownLayout.is_solid(QingheTownLayout.pixel_cell(
		Vector2((_snapshot()["player"] as Dictionary)["position"])),
		String((interior["collision_plane"] as Dictionary)["site_id"]),
		String((interior["collision_plane"] as Dictionary)["floor_id"])))

	_reset_exterior(QingheTownLayout.cell_center(Vector2i(0, 28)))
	assert_eq(String(_town.get("_near_kind")), "town_exit")
	assert_true((_town.get("_site_action") as Button).disabled)
	assert_eq(_snapshot()["enabled_local_interactions"], [],
		"a visible but blocked exit is not an enabled interaction")

	assert_true(_enter_through_real_door(yun))
	var liu := QingheTownLayout.npc("npc.qinghe.liu_yunniang")
	_town.set("_player", QingheTownLayout.npc_position(liu))
	_town.call("_update_actions")
	var focused := _snapshot()
	assert_eq(focused["focusable_npc_ids"], ["npc.qinghe.liu_yunniang"])
	assert_eq(focused["enabled_local_interactions"], ["talk"])
	assert_eq(String(_town.get("_near_actor_id")), "npc.qinghe.liu_yunniang")


func test_two_floor_sites_switch_only_the_current_building_and_exit_isolates_the_next() -> void:
	for site_id in ["qinghe.yunshang_cloth", "qinghe.sihai_inn"]:
		var entry := QingheTownLayout.building(site_id)
		assert_true(_enter_through_real_door(entry))
		var stair_position := QingheTownLayout.stair_zone(entry).get_center()
		if site_id == "qinghe.sihai_inn":
			stair_position = QingheTownLayout.stair_zone(entry).position - Vector2(7, 7)
		_town.set("_player", stair_position)
		_town.call("_update_actions")
		assert_eq(String(_town.get("_near_kind")), "stairs_up")
		if site_id == "qinghe.sihai_inn":
			var priority := _snapshot()
			assert_true((priority["visible_npc_ids"] as Array).has("npc.qinghe.song_sao"))
			assert_eq(priority["focusable_npc_ids"], [],
				"stair priority suppresses a nearby NPC focus target")
		(_town.get("_site_action") as Button).pressed.emit()
		var upper := _snapshot()
		assert_eq(String(upper["floor_id"]), QingheTownLayout.FLOOR_2)
		assert_eq(int(upper["hidden_roof_count"]), 1)
		assert_eq(String(_building_state(upper, site_id)["state"]), "interior_floor_2")
		assert_eq(upper["visible_npc_ids"], [])
		assert_eq(upper["focusable_npc_ids"], [])
		for other in QingheTownLayout.BUILDINGS:
			if String(other["id"]) != site_id:
				assert_eq(String(_building_state(upper, String(other["id"]))["state"]),
					"exterior_roof")
		_town.set("_player", QingheTownLayout.stair_zone(entry).get_center())
		_town.call("_update_actions")
		assert_eq(String(_town.get("_near_kind")), "stairs_down")
		(_town.get("_site_action") as Button).pressed.emit()
		var inside_start := QingheTownLayout.cell_center(
			(entry["door_cell"] as Vector2i) + Vector2i(0, -1 if int(entry["door_cell"].y) < 27 else 1))
		_town.set("_player", inside_start)
		_town.call("_update_actions")
		var exit_offset := QingheTownLayout.interior_spawn(entry) - inside_start
		assert_true(bool(_town.call("_move_with_presentation", exit_offset,
			0.0, true)))
		_assert_exterior_roofs(_snapshot())

	var clinic := QingheTownLayout.building("qinghe.huichun_clinic")
	assert_true(_enter_through_real_door(clinic))
	var clinic_inside := _snapshot()
	assert_eq(int(clinic_inside["hidden_roof_count"]), 1)
	assert_eq(String(_building_state(clinic_inside, "qinghe.huichun_clinic")["state"]),
		"interior_floor_1")
	assert_eq(String(_building_state(clinic_inside, "qinghe.sihai_inn")["state"]),
		"exterior_roof")
	assert_eq(String(_building_state(clinic_inside, "qinghe.yunshang_cloth")["state"]),
		"exterior_roof")


func test_unknown_undeclared_floor_and_off_floor_probe_fail_closed_without_transition() -> void:
	var malformed := [
		{"site": "qinghe.unknown", "floor": QingheTownLayout.FLOOR_1},
		{"site": "qinghe.huichun_clinic", "floor": QingheTownLayout.FLOOR_2},
		{"site": "qinghe.yunshang_cloth", "floor": "attic"},
		{"site": QingheTownLayout.SITE_STREET, "floor": QingheTownLayout.FLOOR_1},
	]
	for arm in malformed:
		_town.set("_site_id", arm["site"])
		_town.set("_floor_id", arm["floor"])
		_town.set("_transition", "forged")
		var before_sync := _snapshot()
		assert_false(bool(before_sync["local_context_valid"]), str(arm))
		assert_eq(String(before_sync["transition"]), "none", str(arm))
		_assert_exterior_roofs(before_sync)
		_town.call("_sync_location_projection")
		assert_eq(String(_town.get("_transition")), "none", str(arm))
		assert_eq(String(_town.get("_site_id")), QingheTownLayout.SITE_STREET, str(arm))
		assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_EXTERIOR, str(arm))
		assert_eq(Vector2(_town.get("_player")),
			QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL), str(arm))
		assert_eq(_town.location_projection().get("site_id", ""),
			QingheTownLayout.SITE_STREET, str(arm))
		assert_eq(_town.location_projection().get("floor_id", ""),
			QingheTownLayout.FLOOR_EXTERIOR, str(arm))
		_assert_exterior_roofs(_snapshot())

	var yun := QingheTownLayout.building("qinghe.yunshang_cloth")
	_town.call("_enter_building", yun)
	_town.call("_change_floor", QingheTownLayout.FLOOR_2)
	var floor_one_npc := QingheTownLayout.npc("npc.qinghe.liu_yunniang")
	_town.set("_player", QingheTownLayout.npc_position(floor_one_npc))
	_town.call("_update_actions")
	var off_floor := _snapshot()
	assert_eq(String(off_floor["floor_id"]), QingheTownLayout.FLOOR_2)
	assert_eq(off_floor["visible_npc_ids"], [])
	assert_eq(off_floor["focusable_npc_ids"], [])
	assert_ne(String(_town.get("_near_kind")), "talk")


func test_every_declared_interior_plane_rejects_malformed_coordinates_atomically() -> void:
	var save_dir := "user://test_qinghe_coordinate_closure_%d" % get_instance_id()
	var main := SkeletonMain.new()
	main.set_save_dir(save_dir)
	main.set_run_seed(515151)
	add_child_autofree(main)
	main.call("_on_new_game_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	var town := main.current_screen() as SkeletonQingheTownScreen
	var state := main.game_state()
	var hash_before := StateHash.of(state)
	var context_hash_before := StateHash.of((town.get("_context") as Dictionary)["state"])
	var save_before := _save_bytes(save_dir)
	var rng_before := {
		"next_seed": state.get("next_seed", null),
		"run_seed": state.get(SkeletonGameState.RUN_SEED_KEY, null),
		"cursors": (state.get(SkeletonGameState.RNG_CURSORS_KEY, {}) as Dictionary).duplicate(true),
	}
	var exterior_spawn := QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL)
	for entry in QingheTownLayout.BUILDINGS:
		for floor_v in entry.get("floors", []) as Array:
			var floor_id := String(floor_v)
			for arm_v in _malformed_coordinate_arms(entry, floor_id):
				var arm := arm_v as Dictionary
				var label := "%s/%s/%s" % [entry["id"], floor_id, arm["kind"]]
				var probe := Vector2(arm["point"])
				var legal_anchor := QingheTownLayout.interior_spawn(entry) if floor_id \
					== QingheTownLayout.FLOOR_1 else QingheTownLayout.stair_zone(entry).get_center()
				assert_true(bool(QingheTownLayout.validated_local_context(
					String(entry["id"]), floor_id, legal_anchor, "none")["valid"]),
					"%s control coordinate" % label)
				assert_false(bool(QingheTownLayout.validated_local_context(
					String(entry["id"]), floor_id, probe, "none")["valid"]),
					"%s coordinate must be the sole invalid field" % label)
				town.set("_site_id", String(entry["id"]))
				town.set("_floor_id", floor_id)
				town.set("_transition", "none")
				town.set("_player", probe)
				_set_public_transition_tuple(town, String(entry["id"]), floor_id, "none")
				assert_true(bool((town.call("_validated_public_transition") as Dictionary)["valid"]),
					"%s public receipt" % label)
				var raw_npcs := QingheTownLayout.visible_npcs(String(entry["id"]), floor_id)
				town.set("_near_kind", "talk" if not raw_npcs.is_empty() else "stairs_up")
				town.set("_near_actor_id", String(raw_npcs[0]["id"])
					if not raw_npcs.is_empty() else "")
				for field in ["_talk", "_site_action", "_scavenge", "_housing_rest"]:
					var leaked_button := town.get(field) as Button
					leaked_button.visible = true
					leaked_button.disabled = false
				(town.get("_interaction_sheet") as PanelContainer).visible = true

				assert_false(bool(town.call("_projection_allowed")), label)
				var before_sync := town.call("_visual_snapshot") as Dictionary
				assert_false(bool(before_sync["local_context_valid"]), label)
				_assert_exterior_roofs(before_sync)
				assert_eq(before_sync["collision_plane"], {
					"site_id": QingheTownLayout.SITE_STREET,
					"floor_id": QingheTownLayout.FLOOR_EXTERIOR,
				}, "%s collision plane" % label)
				assert_eq(before_sync["visible_npc_ids"], [], "%s visible" % label)
				assert_eq(before_sync["focusable_npc_ids"], [], "%s focusable" % label)
				assert_eq(before_sync["enabled_local_interactions"], [], "%s actions" % label)
				assert_eq(String(before_sync["transition"]), "none", label)
				assert_eq(Vector2((before_sync["player"] as Dictionary)["position"]),
					exterior_spawn, "%s snapshot player" % label)

				assert_false(bool(town.call("_move_with_presentation", Vector2.RIGHT * 8.0,
					0.20, false)), "%s movement" % label)
				_assert_same_coordinate(Vector2(town.get("_player")), probe, label)
				assert_eq(String(town.get("_transition")), "none", label)
				assert_eq(StateHash.of(main.game_state()), hash_before, label)
				assert_eq(StateHash.of((town.get("_context") as Dictionary)["state"]),
					context_hash_before, label)
				assert_eq(_save_bytes(save_dir), save_before, label)
				assert_eq(state.get("next_seed", null), rng_before["next_seed"], label)
				assert_eq(state.get(SkeletonGameState.RUN_SEED_KEY, null),
					rng_before["run_seed"], label)
				assert_eq(state.get(SkeletonGameState.RNG_CURSORS_KEY, {}),
					rng_before["cursors"], label)

				town.call("_sync_location_projection")
				assert_eq(String(town.get("_site_id")), QingheTownLayout.SITE_STREET, label)
				assert_eq(String(town.get("_floor_id")),
					QingheTownLayout.FLOOR_EXTERIOR, label)
				assert_eq(String(town.get("_transition")), "none", label)
				assert_eq(Vector2(town.get("_player")), exterior_spawn, label)
				assert_eq(town.location_projection().get("site_id", ""),
					QingheTownLayout.SITE_STREET, label)
				assert_eq(town.location_projection().get("floor_id", ""),
					QingheTownLayout.FLOOR_EXTERIOR, label)
				assert_eq(town.location_projection().get("transition", ""), "none", label)
				_assert_exterior_roofs(town.call("_visual_snapshot") as Dictionary)
				_assert_local_ui_inert(town, label)
				assert_eq(StateHash.of(main.game_state()), hash_before, label)
				assert_eq(_save_bytes(save_dir), save_before, label)
				assert_eq(state.get(SkeletonGameState.RNG_CURSORS_KEY, {}),
					rng_before["cursors"], label)


func test_transition_and_public_projection_truth_fail_closed_then_sync_atomically() -> void:
	var yun := QingheTownLayout.building("qinghe.yunshang_cloth")
	assert_true(_enter_through_real_door(yun))
	assert_eq(String(_town.get("_transition")), "door_in")
	assert_true(bool(_town.call("_projection_allowed")))
	var admitted_projection := _town.location_projection()
	var admitted_player := Vector2(_town.get("_player"))
	var mismatches := [
		{"kind": "site", "site": "qinghe.huichun_clinic",
			"floor": QingheTownLayout.FLOOR_1, "transition": "door_in"},
		{"kind": "floor", "site": String(yun["id"]),
			"floor": QingheTownLayout.FLOOR_2, "transition": "stairs_up"},
		{"kind": "transition", "site": String(yun["id"]),
			"floor": QingheTownLayout.FLOOR_1, "transition": "none"},
	]
	for arm in mismatches:
		_town.set("_location_projection", admitted_projection.duplicate(true))
		_set_public_transition_tuple(_town, arm["site"], arm["floor"], arm["transition"])
		_arm_stale_local_controls(_town)
		_assert_transition_fail_closed(_town, String(arm["kind"]))
		_town.call("_sync_location_projection")
		assert_eq(String(_town.get("_site_id")), String(yun["id"]), str(arm))
		assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_1, str(arm))
		assert_eq(String(_town.get("_transition")), "door_in", str(arm))
		assert_eq(Vector2(_town.get("_player")), admitted_player, str(arm))
		assert_eq(_town.location_projection().get("site_id", ""), String(yun["id"]), str(arm))
		assert_eq(_town.location_projection().get("floor_id", ""),
			QingheTownLayout.FLOOR_1, str(arm))
		assert_eq(_town.location_projection().get("transition", ""), "door_in", str(arm))
		_assert_local_ui_inert(_town, String(arm["kind"]))
		assert_true(bool(_town.call("_projection_allowed")), str(arm))

	var invalid_receipts := [
		{"site": QingheTownLayout.SITE_STREET, "floor": QingheTownLayout.FLOOR_EXTERIOR,
			"transition": "door_in"},
		{"site": String(yun["id"]), "floor": QingheTownLayout.FLOOR_1,
			"transition": "door_out"},
		{"site": String(yun["id"]), "floor": QingheTownLayout.FLOOR_1,
			"transition": "stairs_up"},
		{"site": "qinghe.huichun_clinic", "floor": QingheTownLayout.FLOOR_1,
			"transition": "stairs_down"},
		{"site": String(yun["id"]), "floor": QingheTownLayout.FLOOR_2,
			"transition": "stairs_down"},
		{"site": String(yun["id"]), "floor": QingheTownLayout.FLOOR_2,
			"transition": "door_in"},
	]
	for arm in invalid_receipts:
		var site_id := String(arm["site"])
		var floor_id := String(arm["floor"])
		var transition := String(arm["transition"])
		var entry := QingheTownLayout.building(site_id)
		var player := QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL)
		if not entry.is_empty():
			player = QingheTownLayout.interior_spawn(entry) if floor_id == QingheTownLayout.FLOOR_1 \
				else QingheTownLayout.stair_zone(entry).get_center()
		_town.set("_site_id", site_id)
		_town.set("_floor_id", floor_id)
		_town.set("_transition", transition)
		_town.set("_player", player)
		_set_public_transition_tuple(_town, site_id, floor_id, transition)
		_arm_stale_local_controls(_town)
		_assert_transition_fail_closed(_town, str(arm))
		_town.call("_sync_location_projection")
		assert_eq(String(_town.get("_site_id")), QingheTownLayout.SITE_STREET, str(arm))
		assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_EXTERIOR, str(arm))
		assert_eq(String(_town.get("_transition")), "none", str(arm))
		assert_eq(_town.location_projection().get("transition", ""), "none", str(arm))
		_assert_local_ui_inert(_town, str(arm))

	for forged_source in ["local", "public"]:
		_town.set("_site_id", String(yun["id"]))
		_town.set("_floor_id", QingheTownLayout.FLOOR_1)
		_town.set("_transition", "door_in")
		_town.set("_player", admitted_player)
		_town.set("_location_projection", admitted_projection.duplicate(true))
		if forged_source == "local":
			_town.set("_transition", "forged")
		else:
			_set_public_transition_tuple(_town, String(yun["id"]),
				QingheTownLayout.FLOOR_1, "forged")
		_arm_stale_local_controls(_town)
		_assert_transition_fail_closed(_town, forged_source)
		_town.call("_sync_location_projection")
		assert_eq(String(_town.get("_site_id")), QingheTownLayout.SITE_STREET,
			forged_source)
		assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_EXTERIOR,
			forged_source)
		assert_eq(String(_town.get("_transition")), "none", forged_source)
		assert_eq(Vector2(_town.get("_player")),
			QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL), forged_source)
		assert_eq(_town.location_projection().get("transition", ""), "none", forged_source)
		_assert_local_ui_inert(_town, forged_source)
		_assert_exterior_roofs(_snapshot())


func test_every_authored_transition_receipt_is_admitted_for_its_target_plane() -> void:
	var arms := [
		{"site": QingheTownLayout.SITE_STREET, "floor": QingheTownLayout.FLOOR_EXTERIOR,
			"transition": "none"},
		{"site": QingheTownLayout.SITE_STREET, "floor": QingheTownLayout.FLOOR_EXTERIOR,
			"transition": "door_out"},
	]
	for entry in QingheTownLayout.BUILDINGS:
		arms.append({"site": String(entry["id"]), "floor": QingheTownLayout.FLOOR_1,
			"transition": "none"})
		arms.append({"site": String(entry["id"]), "floor": QingheTownLayout.FLOOR_1,
			"transition": "door_in"})
		if QingheTownLayout.FLOOR_2 in entry.get("floors", []):
			arms.append({"site": String(entry["id"]), "floor": QingheTownLayout.FLOOR_1,
				"transition": "stairs_down"})
			arms.append({"site": String(entry["id"]), "floor": QingheTownLayout.FLOOR_2,
				"transition": "none"})
			arms.append({"site": String(entry["id"]), "floor": QingheTownLayout.FLOOR_2,
				"transition": "stairs_up"})
	for arm in arms:
		var site_id := String(arm["site"])
		var floor_id := String(arm["floor"])
		var transition := String(arm["transition"])
		var entry := QingheTownLayout.building(site_id)
		var player := QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL)
		if not entry.is_empty():
			player = QingheTownLayout.interior_spawn(entry) if floor_id == QingheTownLayout.FLOOR_1 \
				else QingheTownLayout.stair_zone(entry).get_center()
		_town.set("_site_id", site_id)
		_town.set("_floor_id", floor_id)
		_town.set("_transition", transition)
		_town.set("_player", player)
		_set_public_transition_tuple(_town, site_id, floor_id, transition)
		assert_true(bool(_town.call("_projection_allowed")), str(arm))
		var snapshot := _snapshot()
		assert_true(bool(snapshot["local_context_valid"]), str(arm))
		assert_eq(String(snapshot["transition"]), transition, str(arm))
		_town.call("_sync_location_projection")
		assert_eq(_town.location_projection().get("transition", ""), transition, str(arm))


func test_local_motion_roof_and_cold_reset_leave_state_save_bytes_and_rng_unchanged() -> void:
	var save_dir := "user://test_qinghe_roof_movement_%d" % get_instance_id()
	var main := SkeletonMain.new()
	main.set_save_dir(save_dir)
	main.set_run_seed(424242)
	add_child_autofree(main)
	main.call("_on_new_game_requested")
	assert_eq(main.current_screen_id(), SkeletonScreen.TOWN)
	var town := main.current_screen() as SkeletonQingheTownScreen
	var state := main.game_state()
	var hash_before := StateHash.of(state)
	var context_hash_before := StateHash.of((town.get("_context") as Dictionary)["state"])
	var save_before := _save_bytes(save_dir)
	assert_gt(save_before.size(), 0)
	var rng_before := {
		"next_seed": state.get("next_seed", null),
		"run_seed": state.get(SkeletonGameState.RUN_SEED_KEY, null),
		"cursors": (state.get(SkeletonGameState.RNG_CURSORS_KEY, {}) as Dictionary).duplicate(true),
	}
	assert_true(bool(town.call("_projection_allowed")))
	assert_eq(String(town.get("_transition")), "none")
	town.set("_player", QingheTownLayout.cell_center(QingheTownLayout.JUNCTION_CELL))
	assert_true(bool(town.call("_move_with_presentation", Vector2.RIGHT * 8.0,
		0.0, true)))
	var entry := QingheTownLayout.building("qinghe.yunshang_cloth")
	town.set("_site_id", QingheTownLayout.SITE_STREET)
	town.set("_floor_id", QingheTownLayout.FLOOR_EXTERIOR)
	town.set("_transition", "none")
	town.set("_player", QingheTownLayout.exterior_spawn(entry))
	town.call("_sync_location_projection")
	var door_offset := QingheTownLayout.interior_spawn(entry) - QingheTownLayout.exterior_spawn(entry)
	assert_true(bool(town.call("_move_with_presentation", door_offset, 0.0, true)))
	assert_eq(String(town.get("_transition")), "door_in")
	assert_true(bool(town.call("_projection_allowed")))
	assert_eq(int((town.call("_visual_snapshot") as Dictionary)["hidden_roof_count"]), 1)
	town.set("_player", QingheTownLayout.stair_zone(entry).get_center())
	town.call("_update_actions")
	assert_eq(String(town.get("_near_kind")), "stairs_up")
	(town.get("_site_action") as Button).pressed.emit()
	assert_eq(String(town.get("_floor_id")), QingheTownLayout.FLOOR_2)
	assert_eq(String(town.get("_transition")), "stairs_up")
	assert_true(bool(town.call("_projection_allowed")))
	town.call("_change_floor", QingheTownLayout.FLOOR_1)
	assert_eq(String(town.get("_transition")), "stairs_down")
	assert_true(bool(town.call("_projection_allowed")))
	town.call("_exit_building", entry)
	assert_eq(String(town.get("_transition")), "door_out")
	assert_true(bool(town.call("_projection_allowed")))
	town.set("_transition", "forged")
	_set_public_transition_tuple(town, QingheTownLayout.SITE_STREET,
		QingheTownLayout.FLOOR_EXTERIOR, "forged")
	town.call("_sync_location_projection")
	assert_eq(String(town.get("_transition")), "none")
	assert_eq(Vector2(town.get("_player")),
		QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL))
	assert_true(bool(town.call("_projection_allowed")))
	assert_eq(StateHash.of(main.game_state()), hash_before)
	assert_eq(StateHash.of((town.get("_context") as Dictionary)["state"]), context_hash_before)
	assert_eq(_save_bytes(save_dir), save_before)
	assert_eq(state.get("next_seed", null), rng_before["next_seed"])
	assert_eq(state.get(SkeletonGameState.RUN_SEED_KEY, null), rng_before["run_seed"])
	assert_eq(state.get(SkeletonGameState.RNG_CURSORS_KEY, {}), rng_before["cursors"])

	var cold := SkeletonMain.new()
	cold.set_save_dir(save_dir)
	add_child_autofree(cold)
	cold.call("_on_continue_requested")
	assert_eq(cold.current_screen_id(), SkeletonScreen.TOWN)
	assert_eq(StateHash.of(cold.game_state()), hash_before)
	var cold_town := cold.current_screen() as SkeletonQingheTownScreen
	_assert_exterior_roofs(cold_town.call("_visual_snapshot") as Dictionary)
	assert_eq(Vector2(cold_town.get("_player")),
		QingheTownLayout.cell_center(QingheTownLayout.EXTERIOR_SPAWN_CELL))


func test_e_and_button_doors_face_actual_displacement_without_advancing_walk_twice() -> void:
	var entry := QingheTownLayout.building("qinghe.yunshang_cloth")
	for use_button in [false, true]:
		_reset_exterior(QingheTownLayout.exterior_spawn(entry))
		_town.set("_facing_row", 2)
		_town.set("_walk_frame", 2)
		_town.set("_walk_clock", 0.08)
		assert_eq(String(_town.get("_near_kind")), "door_in")
		var start := Vector2(_town.get("_player"))
		if use_button:
			(_town.get("_site_action") as Button).pressed.emit()
		else:
			_press(KEY_E)
		assert_eq(Vector2(_town.get("_player")) - start, Vector2(0, -16))
		assert_eq(String(_town.get("_floor_id")), QingheTownLayout.FLOOR_1)
		assert_eq(int(_town.get("_facing_row")), 3)
		assert_eq(int(_town.get("_walk_frame")), 0)
		assert_eq(float(_town.get("_walk_clock")), 0.0)
		assert_eq(int(_snapshot()["hidden_roof_count"]), 1)
		_town.call("_update_actions")
		assert_eq(String(_town.get("_near_kind")), "door_out")
		start = Vector2(_town.get("_player"))
		if use_button:
			(_town.get("_site_action") as Button).pressed.emit()
		else:
			_press(KEY_E)
		assert_eq(Vector2(_town.get("_player")) - start, Vector2(0, 16))
		assert_eq(int(_town.get("_facing_row")), 0)
		assert_eq(int(_town.get("_walk_frame")), 0)
		assert_eq(int(_snapshot()["hidden_roof_count"]), 0)
		_release(KEY_E)
		assert_eq(int(_town.get("_facing_row")), 0)

	_reset_exterior(QingheTownLayout.exterior_spawn(entry))
	assert_true(bool(_town.call("_move_with_presentation", Vector2(0, -16), 0.12, false)))
	assert_eq(int(_town.get("_facing_row")), 3)
	assert_eq(int(_town.get("_walk_frame")), 2,
		"a swept door consumes one elapsed interval, not a second transition step")


func test_finite_extreme_offsets_do_not_wrap_into_local_cells() -> void:
	for offset in [Vector2(68719476736.0,0),Vector2(-68719476736.0,0),Vector2(1.0e30,0),Vector2(3.4e38,0)]:
		_reset_exterior(QingheTownLayout.cell_center(Vector2i(0,28)))
		var start := Vector2(_town.get("_player"))
		var accepted := bool(_town.call("_move_with_presentation",offset,0.01,false))
		print("REFUTE finite offset=",offset," accepted=",accepted," pos=",_town.get("_player"))
		assert_false(accepted)
		assert_eq(Vector2(_town.get("_player")),start)
