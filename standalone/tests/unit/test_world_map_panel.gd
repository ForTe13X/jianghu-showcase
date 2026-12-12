extends GutTest
## R10-06 contract gates for the isolated seven-node macro map.

const PANEL_SCENE := preload("res://labs/skeleton_lab/screens/world_map_panel.tscn")
const PANEL_SCRIPT := preload("res://labs/skeleton_lab/screens/world_map_panel.gd")
const AVATAR_SCRIPT := preload("res://labs/skeleton_lab/screens/vignette_avatar.gd")
const TILE_DIR: String = "res://labs/world_tile_lab/data/tiles"

const ESCORT: String = "tile.qinghe.abandoned_escort"
const BAMBOO: String = "tile.qinghe.bamboo_road"
const BLACKWIND: String = "tile.qinghe.blackwind_foothill"
const MASS_GRAVE: String = "tile.qinghe.mass_grave"
const TEMPLE: String = "tile.qinghe.ruined_temple"
const STONE: String = "tile.qinghe.stone_buddha_cliff"
const TOWN: String = "tile.qinghe.town"


func test_authored_world_markers_distinguish_metropolitan_and_important_sites() -> void:
	assert_eq(Array(PANEL_SCRIPT.METROPOLITAN_TILE_IDS), [TOWN, STONE])
	assert_not_null(PANEL_SCRIPT.METROPOLITAN_MARKER)
	assert_not_null(PANEL_SCRIPT.IMPORTANT_SITE_MARKER)
	assert_eq(PANEL_SCRIPT.METROPOLITAN_MARKER.get_size(), Vector2(24, 24))
	assert_eq(PANEL_SCRIPT.IMPORTANT_SITE_MARKER.get_size(), Vector2(24, 24))


func _safe_rows() -> Array:
	var rows: Array = []
	var files := DirAccess.get_files_at(TILE_DIR)
	files.sort()
	for file in files:
		if not String(file).ends_with(".json"):
			continue
		var raw_v: Variant = JSON.parse_string(
			FileAccess.get_file_as_string(TILE_DIR.path_join(String(file))))
		assert_true(raw_v is Dictionary, "%s must parse as an object" % [file])
		if not raw_v is Dictionary:
			continue
		var raw := raw_v as Dictionary
		var raw_coords := raw["coords"] as Array
		rows.append({
			"tile_id": String(raw["id"]),
			"display_name": String(raw["display_name"]),
			"coords": [int(raw_coords[0]), int(raw_coords[1])],
			"visibility": String(raw["visibility"]),
		})
	assert_eq(rows.size(), 7, "the authored Qinghe fixture must contain seven tiles")
	return rows


func _map_input(current_id: String, neighbor_ids: Array, movement_enabled: bool = true,
		visibility: String = "known") -> Dictionary:
	var rows := _safe_rows()
	for row_v in rows:
		(row_v as Dictionary)["visibility"] = visibility
	return {
		"current_tile_id": current_id,
		"movement_enabled": movement_enabled,
		"neighbor_ids": neighbor_ids.duplicate(),
		"tiles": rows,
	}


func _fresh_input() -> Dictionary:
	var input := _map_input(TOWN, [BAMBOO], true, "unknown")
	for row_v in input["tiles"]:
		var row := row_v as Dictionary
		if String(row["tile_id"]) == TOWN:
			row["visibility"] = "known"
		elif String(row["tile_id"]) == BAMBOO:
			row["visibility"] = "rough"
	return input


func _node(model: Dictionary, tile_id: String) -> Dictionary:
	for node_v in model.get("nodes", []):
		var node := node_v as Dictionary
		if String(node["tile_id"]) == tile_id:
			return node
	return {}


func _edge_keys(model: Dictionary) -> Array:
	var out: Array = []
	for edge_v in model.get("edges", []):
		var edge := edge_v as Array
		out.append("%s|%s" % [edge[0], edge[1]])
	out.sort()
	return out


func _mount(input: Dictionary) -> Control:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var panel := PANEL_SCENE.instantiate() as Control
	assert_true(panel.call("enter", input), "valid safe rows must enter")
	viewport.add_child(panel)
	return panel


func _button(panel: Control, tile_id: String) -> Button:
	var canvas := panel.get_node("%Canvas") as Control
	for child in canvas.get_children():
		if child is Button and String(child.get_meta("tile_id", "")) == tile_id:
			return child as Button
	return null


func _focusable_child_ids(panel: Control) -> Array:
	var out: Array = []
	for child in panel.get_node("%Canvas").get_children():
		if child is Button and (child as Button).focus_mode == Control.FOCUS_ALL:
			out.append(String(child.get_meta("tile_id")))
	return out


func test_projection_matches_authored_coords_and_six_edges() -> void:
	var model: Dictionary = PANEL_SCRIPT.project(
		_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	assert_eq(model["bounds"], [5, 4, 8, 7])
	assert_eq((model["nodes"] as Array).size(), 7)
	assert_eq(_node(model, STONE)["slot"], [2, 0])
	assert_eq(_node(model, TOWN)["slot"], [0, 1])
	assert_eq(_node(model, BAMBOO)["slot"], [1, 1])
	assert_eq(_node(model, TEMPLE)["slot"], [2, 1])
	assert_eq(_node(model, BLACKWIND)["slot"], [3, 1])
	assert_eq(_node(model, ESCORT)["slot"], [1, 2])
	assert_eq(_node(model, MASS_GRAVE)["slot"], [1, 3])
	assert_eq(_edge_keys(model), [
		ESCORT + "|" + BAMBOO,
		ESCORT + "|" + MASS_GRAVE,
		BAMBOO + "|" + TEMPLE,
		BAMBOO + "|" + TOWN,
		BLACKWIND + "|" + TEMPLE,
		TEMPLE + "|" + STONE,
	])


func test_qinghe_landmarks_are_embedded_in_the_eastern_river_corridor() -> void:
	var model: Dictionary = PANEL_SCRIPT.project(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var metro: Vector2i = PANEL_SCRIPT.QINGHE_ATOMIC_CELLS[TOWN]
	assert_eq(metro, PANEL_SCRIPT.QINGHE_REGION_CENTER)
	for tile_id_v in PANEL_SCRIPT.QINGHE_ATOMIC_CELLS:
		var tile_id := String(tile_id_v)
		var expected: Vector2i = PANEL_SCRIPT.QINGHE_ATOMIC_CELLS[tile_id]
		assert_eq(_node(model, tile_id)["atomic_cell"], [expected.x, expected.y])
		assert_gte(expected.x, 39, "Qinghe belongs in the lower Yellow River/eastern corridor")
		assert_lte(expected.distance_to(metro), 16.0,
			"every Qinghe satellite must read as part of the metropolitan cluster")
	assert_lt(PANEL_SCRIPT.QINGHE_ATOMIC_CELLS[TOWN].x,
		PANEL_SCRIPT.QINGHE_ATOMIC_CELLS[BLACKWIND].x)


func test_atomic_cell_can_open_and_close_its_generated_submap_without_moving() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	watch_signals(panel)
	var before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	var cell := Vector2i(41, 17)
	assert_true(bool(panel.call("enter_atomic_tile", cell)))
	assert_signal_emitted_with_parameters(panel, "submap_entered", [cell])
	var dive := panel.get_node("%TileDive") as Control
	assert_true(dive.visible)
	dive.call("close")
	assert_false(dive.visible)
	assert_eq(panel.get("_model"), before)


func test_projection_is_stable_under_input_row_shuffle() -> void:
	var input := _map_input(BAMBOO, [TEMPLE, ESCORT, TOWN])
	var expected: Dictionary = PANEL_SCRIPT.project(input)
	(input["tiles"] as Array).reverse()
	assert_eq(PANEL_SCRIPT.project(input), expected)


func test_projection_does_not_mutate_safe_rows() -> void:
	var input := _fresh_input()
	var before := JSON.stringify(input)
	PANEL_SCRIPT.project(input)
	assert_eq(JSON.stringify(input), before)


func test_vignette_binds_only_current_tile_art_and_never_changes_on_highlight() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var state := SkeletonGameState.new_game()
	state["player_tile"] = BAMBOO
	var grid := SkeletonGameState.assemble_world_grid(state) as WorldGrid
	var facts := WorldTileDisplayFacts.project(SkeletonGameState.find_tile(grid, BAMBOO)) as Dictionary
	var context := SkeletonTileVignetteContext.compose(state, facts, [{
		"kind": "travel", "target_id": TEMPLE, "enabled": true,
		"reason": "", "offer": {},
	}]) as Dictionary
	assert_true(bool(panel.call("set_vignette", context)))
	var backdrop := panel.get_node("%Backdrop") as TextureRect
	assert_true(backdrop.visible)
	assert_true(backdrop.texture.resource_path.ends_with("bamboo_path.png"))
	panel.call("_on_node_highlighted", TEMPLE)
	assert_true(backdrop.texture.resource_path.ends_with("bamboo_path.png"),
		"destination hover must not replace the current-scene backdrop")
	assert_eq(String((panel.get_node("%YouAreHere") as Label).text), "你在此")
	var avatar := panel.get_node("%Avatar") as Control
	var before := avatar.position
	assert_lt(absf((avatar.position.x + avatar.size.x / 2.0) -
		(_button(panel, BAMBOO).position.x + _button(panel, BAMBOO).size.x / 2.0)), 0.5)
	panel.call("_on_node_highlighted", TEMPLE)
	assert_eq(avatar.position, before, "destination focus must never move the player marker")


func test_avatar_moves_with_current_projected_node_without_creating_a_local_coordinate() -> void:
	var bamboo := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var bamboo_x := (bamboo.get_node("%Avatar") as Control).position.x
	var temple := _mount(_map_input(TEMPLE, [BAMBOO, BLACKWIND, STONE]))
	var temple_avatar := temple.get_node("%Avatar") as Control
	assert_ne(temple_avatar.position.x, bamboo_x)
	assert_lt(absf((temple_avatar.position.x + temple_avatar.size.x / 2.0) -
		(_button(temple, TEMPLE).position.x + _button(temple, TEMPLE).size.x / 2.0)), 0.5)


func test_only_caller_supplied_neighbors_are_actionable() -> void:
	var model: Dictionary = PANEL_SCRIPT.project(_map_input(BAMBOO, [TEMPLE]))
	assert_true(bool(_node(model, TEMPLE)["reachable"]))
	assert_true(bool(_node(model, TEMPLE)["enabled"]))
	assert_false(bool(_node(model, TOWN)["reachable"]), "coordinate adjacency grants no action")
	assert_false(bool(_node(model, ESCORT)["reachable"]), "coordinate adjacency grants no action")
	assert_eq(model["focus_order"], [TEMPLE])


func test_fresh_unknown_tiles_redact_names_and_unrevealed_edges() -> void:
	var input := _fresh_input()
	var names_by_id: Dictionary = {}
	for row_v in input["tiles"]:
		var row := row_v as Dictionary
		names_by_id[String(row["tile_id"])] = String(row["display_name"])
	var model: Dictionary = PANEL_SCRIPT.project(input)
	assert_eq((model["nodes"] as Array).size(), 7)
	assert_false(bool(_node(model, TOWN)["redacted"]))
	assert_false(bool(_node(model, BAMBOO)["redacted"]))
	for id_v in [BLACKWIND, ESCORT, MASS_GRAVE, STONE, TEMPLE]:
		var id := String(id_v)
		var node := _node(model, id)
		assert_true(bool(node["redacted"]), "%s must remain redacted" % [id])
		assert_eq(node["title_text"], "?")
		assert_ne(node["title_text"], names_by_id[id])
	assert_eq(_edge_keys(model), [BAMBOO + "|" + TOWN])


func test_unknown_reachable_node_emits_internal_id_without_visible_name() -> void:
	var input := _map_input(TOWN, [BAMBOO], true, "unknown")
	var bamboo_name := String(_node(PANEL_SCRIPT.project(
		_map_input(TOWN, [BAMBOO], true, "known")), BAMBOO)["title_text"])
	var panel := _mount(input)
	var button := _button(panel, BAMBOO)
	assert_not_null(button)
	assert_false(button.text.contains(bamboo_name))
	assert_eq(button.tooltip_text, "")
	assert_false(button.disabled)
	var received: Array = []
	panel.connect("move_requested", func(tile_id: String) -> void: received.append(tile_id))
	button.pressed.emit()
	assert_eq(received, [BAMBOO])


func test_raw_tile_fields_are_rejected_instead_of_leaking() -> void:
	var input := _fresh_input()
	(input["tiles"][0] as Dictionary)["hidden_pois"] = ["poi.secret"]
	assert_eq(PANEL_SCRIPT.project(input), {})
	assert_push_error("tile row has unexpected keys")


func test_bad_input_shapes_fail_loud_and_return_empty() -> void:
	var short := _fresh_input()
	(short["tiles"] as Array).pop_back()
	assert_eq(PANEL_SCRIPT.project(short), {})
	assert_push_error("exactly 7 rows")
	var duplicate := _fresh_input()
	(duplicate["tiles"][1] as Dictionary)["coords"] = \
		(duplicate["tiles"][0] as Dictionary)["coords"].duplicate()
	assert_eq(PANEL_SCRIPT.project(duplicate), {})
	assert_push_error("duplicate coords")
	var non_neighbor := _fresh_input()
	non_neighbor["neighbor_ids"] = ["tile.qinghe.not_authored"]
	assert_eq(PANEL_SCRIPT.project(non_neighbor), {})
	assert_push_error("is not present in tiles")
	var bad_visibility := _fresh_input()
	(bad_visibility["tiles"][0] as Dictionary)["visibility"] = "omniscient"
	assert_eq(PANEL_SCRIPT.project(bad_visibility), {})
	assert_push_error("invalid visibility")
	var missing_current := _fresh_input()
	missing_current.erase("current_tile_id")
	assert_eq(PANEL_SCRIPT.project(missing_current), {})
	assert_push_error("map input has unexpected keys")


func test_wide_global_coordinate_line_is_kept_as_camera_space() -> void:
	var rows: Array = []
	for index in 7:
		rows.append({
			"tile_id": "tile.test.%d" % [index],
			"display_name": "Node %d" % [index],
			"coords": [index, 0],
			"visibility": "known",
		})
	var input := {
		"current_tile_id": "tile.test.0",
		"movement_enabled": true,
		"neighbor_ids": ["tile.test.1"],
		"tiles": rows,
	}
	var model: Dictionary = PANEL_SCRIPT.project(input)
	assert_eq((model["nodes"] as Array).size(), 7)
	assert_eq(_node(model, "tile.test.6")["slot"], [6, 0])


func test_tall_global_coordinate_line_is_kept_as_camera_space() -> void:
	var rows: Array = []
	for index in 7:
		rows.append({
			"tile_id": "tile.test.%d" % [index],
			"display_name": "Node %d" % [index],
			"coords": [0, index],
			"visibility": "known",
		})
	var input := {
		"current_tile_id": "tile.test.0",
		"movement_enabled": true,
		"neighbor_ids": ["tile.test.1"],
		"tiles": rows,
	}
	var model: Dictionary = PANEL_SCRIPT.project(input)
	assert_eq((model["nodes"] as Array).size(), 7)
	assert_eq(_node(model, "tile.test.6")["slot"], [0, 6])


func test_coordinate_swap_mutation_moves_nodes_and_recomputes_edges() -> void:
	var input := _map_input(BAMBOO, [TEMPLE, ESCORT, TOWN])
	var temple_coords: Array
	var escort_coords: Array
	for row_v in input["tiles"]:
		var row := row_v as Dictionary
		if String(row["tile_id"]) == TEMPLE:
			temple_coords = (row["coords"] as Array).duplicate()
		elif String(row["tile_id"]) == ESCORT:
			escort_coords = (row["coords"] as Array).duplicate()
	for row_v in input["tiles"]:
		var row := row_v as Dictionary
		if String(row["tile_id"]) == TEMPLE:
			row["coords"] = escort_coords
		elif String(row["tile_id"]) == ESCORT:
			row["coords"] = temple_coords
	var model: Dictionary = PANEL_SCRIPT.project(input)
	assert_eq(_node(model, TEMPLE)["slot"], [1, 2])
	assert_eq(_node(model, ESCORT)["slot"], [2, 1])
	assert_eq(_edge_keys(model), [
		ESCORT + "|" + BAMBOO,
		ESCORT + "|" + BLACKWIND,
		ESCORT + "|" + STONE,
		BAMBOO + "|" + TEMPLE,
		BAMBOO + "|" + TOWN,
		MASS_GRAVE + "|" + TEMPLE,
	])


func test_enter_does_not_steal_focus_from_an_external_control() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var external := Button.new()
	external.text = "External"
	viewport.add_child(external)
	var panel := PANEL_SCENE.instantiate() as Control
	viewport.add_child(panel)
	external.grab_focus()
	assert_true(external.has_focus(), "focus precondition")
	assert_true(panel.call("enter", _map_input(BAMBOO, [TEMPLE, ESCORT, TOWN])))
	assert_true(external.has_focus(), "enter must not steal focus")
	assert_eq(String(panel.call("focused_tile_id")), "")


func test_tab_order_matches_authoritative_neighbor_order() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	assert_eq(_focusable_child_ids(panel), [TEMPLE, ESCORT, TOWN])
	for id_v in [STONE, BAMBOO, BLACKWIND, MASS_GRAVE]:
		assert_eq(_button(panel, String(id_v)).focus_mode, Control.FOCUS_NONE)


func test_arrow_focus_uses_map_geometry_between_reachable_nodes() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var temple := _button(panel, TEMPLE)
	var town := _button(panel, TOWN)
	assert_eq(String(temple.get_node(temple.focus_neighbor_bottom).get_meta("tile_id")), ESCORT)
	assert_eq(String(town.get_node(town.focus_neighbor_right).get_meta("tile_id")), TEMPLE)


func test_rerender_preserves_internal_focus_or_falls_back_to_first_neighbor() -> void:
	var first := _map_input(BAMBOO, [TEMPLE, ESCORT, TOWN])
	var panel := _mount(first)
	assert_true(bool(panel.call("focus_tile", TEMPLE)))
	assert_eq(String(panel.call("focused_tile_id")), TEMPLE)
	assert_true(bool(panel.call("enter", first)))
	assert_eq(String(panel.call("focused_tile_id")), TEMPLE)
	var changed := _map_input(BAMBOO, [ESCORT, TOWN])
	assert_true(bool(panel.call("enter", changed)))
	assert_eq(String(panel.call("focused_tile_id")), ESCORT)


func test_press_emits_once_and_rejects_non_neighbor() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE]))
	var received: Array = []
	panel.connect("move_requested", func(tile_id: String) -> void: received.append(tile_id))
	_button(panel, TEMPLE).pressed.emit()
	assert_true(_button(panel, TEMPLE).has_focus(),
		"a mouse press must make the emitted route the keyboard intent too")
	assert_eq(received, [TEMPLE])
	panel.call("_on_node_pressed", TOWN)
	assert_push_error("rejected press")
	assert_eq(received, [TEMPLE])


func test_clear_pending_route_restores_every_authored_node_without_emitting() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var received: Array = []
	panel.connect("move_requested", func(tile_id: String) -> void: received.append(tile_id))
	var before := {
		TEMPLE: _button(panel, TEMPLE).text,
		ESCORT: _button(panel, ESCORT).text,
		TOWN: _button(panel, TOWN).text,
	}
	assert_true(bool(panel.call("set_pending_route", ESCORT)))
	assert_ne(_button(panel, ESCORT).text, before[ESCORT])
	panel.call("clear_pending_route")
	assert_eq(_button(panel, TEMPLE).text, before[TEMPLE])
	assert_eq(_button(panel, ESCORT).text, before[ESCORT])
	assert_eq(_button(panel, TOWN).text, before[TOWN])
	assert_eq(received, [], "clearing transient presentation state must never travel")


func test_pending_route_places_a_terrain_matched_midpoint_caravan_without_world_state() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	assert_true(bool(panel.call("set_pending_route", TEMPLE)))
	var preview: Dictionary = panel.get("_caravan_route") as Dictionary
	assert_eq(preview.keys().size(), 4)
	assert_eq(preview["tile_id"], TEMPLE)
	assert_eq(preview["source_tint"], PANEL_SCRIPT.terrain_tint(BAMBOO, false))
	assert_eq(preview["target_tint"], PANEL_SCRIPT.terrain_tint(TEMPLE, false))
	assert_eq(preview["anchor"], PANEL_SCRIPT.route_midpoint(PANEL_SCRIPT.route_points(
		_node(model_before, BAMBOO)["rect"], _node(model_before, TEMPLE)["rect"])))
	assert_true((panel.get_node("%CaravanPreview") as Control).visible)
	assert_eq(panel.get("_model"), model_before, "route art must not mutate the map projection")
	panel.call("clear_pending_route")
	assert_true((panel.get("_caravan_route") as Dictionary).is_empty())
	assert_false((panel.get_node("%CaravanPreview") as Control).visible)


func test_unknown_route_uses_fog_for_the_destination_half_of_the_waypoint() -> void:
	var panel := _mount(_map_input(TOWN, [BAMBOO], true, "unknown"))
	assert_true(bool(panel.call("set_pending_route", BAMBOO)))
	var preview: Dictionary = panel.get("_caravan_route") as Dictionary
	assert_eq(preview["source_tint"], PANEL_SCRIPT.terrain_tint(TOWN, false))
	assert_eq(preview["target_tint"], PANEL_SCRIPT.MAP_FOG_TINT)


func test_every_authored_projected_rect_fits_the_initial_globe_view() -> void:
	var model: Dictionary = PANEL_SCRIPT.project(
		_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	for node_v in model["nodes"]:
		var rect := (node_v as Dictionary)["rect"] as Array
		assert_gte(int(rect[0]), 0)
		assert_gte(int(rect[1]), 0)
		assert_lte(int(rect[0]) + int(rect[2]), PANEL_SCRIPT.PANEL_W)
		assert_lte(int(rect[1]) + int(rect[3]), PANEL_SCRIPT.PANEL_H)


func test_longest_authored_name_stays_inside_one_node_row() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var button := _button(panel, BLACKWIND)
	assert_not_null(button)
	assert_lte(button.get_combined_minimum_size().x, 112.0)
	assert_lte(button.get_combined_minimum_size().y, 58.0)
	assert_eq(button.autowrap_mode, TextServer.AUTOWRAP_OFF)


func test_movement_disabled_exposes_no_focus_or_action_surface() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN], false))
	var received: Array = []
	panel.connect("move_requested", func(tile_id: String) -> void: received.append(tile_id))
	assert_eq(_focusable_child_ids(panel), [])
	assert_false(bool(panel.call("focus_first_reachable")))
	for id_v in [TEMPLE, ESCORT, TOWN]:
		assert_true(_button(panel, String(id_v)).disabled)
	panel.call("_on_node_pressed", TEMPLE)
	assert_push_error("rejected press")
	assert_eq(received, [], "callback must recheck movement_enabled after a forged press")


func test_invalid_reentry_clears_the_previous_render() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE]))
	assert_eq((panel.get_node("%Canvas") as Control).get_child_count(), 7)
	var invalid := _map_input(BAMBOO, [TEMPLE])
	(invalid["tiles"] as Array).pop_back()
	assert_false(bool(panel.call("enter", invalid)))
	assert_push_error("exactly 7 rows")
	assert_eq((panel.get_node("%Canvas") as Control).get_child_count(), 0)


func test_action_descriptions_require_exactly_the_reachable_ids_and_apply_atomically() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	assert_false(bool(panel.call("set_action_descriptions", {TEMPLE: "Temple route"})))
	assert_push_error("exactly equal reachable ids")
	for id_v in [TEMPLE, ESCORT, TOWN]:
		assert_eq(_button(panel, String(id_v)).accessibility_name, "",
			"a rejected partial update must apply none")
	assert_false(bool(panel.call("set_action_descriptions", {
		TEMPLE: "Temple route", ESCORT: "Escort route", STONE: "Wrong route",
	})))
	assert_push_error("exactly equal reachable ids")
	assert_eq(_button(panel, TEMPLE).accessibility_name, "")
	assert_true(bool(panel.call("set_action_descriptions", {
		TEMPLE: "Temple route", ESCORT: "Escort route", TOWN: "Town route",
	})))
	assert_eq(_button(panel, TEMPLE).accessibility_name, "Temple route")
	assert_eq(_button(panel, ESCORT).accessibility_name, "Escort route")
	assert_eq(_button(panel, TOWN).accessibility_name, "Town route")
	# The separate consequence channel has the same all-or-nothing write contract.
	assert_false(bool(panel.call("set_action_consequences", {
		TEMPLE: "Temple cost", ESCORT: 9, TOWN: "Town cost",
	})))
	assert_push_error("must be non-empty Strings")
	for id_v in [TEMPLE, ESCORT, TOWN]:
		assert_eq(_button(panel, String(id_v)).accessibility_description, "",
			"a rejected consequence batch must apply none")
	assert_false(bool(panel.call("set_action_consequences", {TEMPLE: "Temple cost"})))
	assert_push_error("exactly equal reachable ids")
	assert_true(bool(panel.call("set_action_consequences", {
		TEMPLE: "Temple cost", ESCORT: "Escort cost", TOWN: "Town cost",
	})))
	assert_eq(_button(panel, TEMPLE).accessibility_description, "Temple cost")
	assert_eq(_button(panel, ESCORT).accessibility_description, "Escort cost")
	assert_eq(_button(panel, TOWN).accessibility_description, "Town cost")


func test_action_descriptions_set_real_accessibility_properties_without_changing_map_text_or_actions() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var temple := _button(panel, TEMPLE)
	var before := {
		"text": temple.text,
		"rect": temple.get_rect(),
		"disabled": temple.disabled,
		"focus_order": _focusable_child_ids(panel),
	}
	assert_true(bool(panel.call("set_action_descriptions", {
		TEMPLE: "Temple full route", ESCORT: "Escort full route", TOWN: "Town full route",
	})))
	assert_eq(temple.accessibility_name, "Temple full route")
	assert_eq(temple.accessibility_description, "")
	assert_eq(temple.tooltip_text, "Temple full route")
	assert_eq(temple.text, before["text"])
	assert_eq(temple.get_rect(), before["rect"])
	assert_eq(temple.disabled, before["disabled"])
	assert_eq(_focusable_child_ids(panel), before["focus_order"])
	var moved: Array = []
	panel.connect("move_requested", func(tile_id: String) -> void: moved.append(tile_id))
	temple.pressed.emit()
	assert_eq(moved, [TEMPLE], "description copy must not create or suppress movement")


func test_reentry_clears_old_descriptions_before_the_new_state_is_rendered() -> void:
	var first := _map_input(BAMBOO, [TEMPLE, ESCORT, TOWN])
	var panel := _mount(first)
	assert_true(bool(panel.call("set_action_descriptions", {
		TEMPLE: "Old temple secret", ESCORT: "Old escort route", TOWN: "Old town route",
	})))
	assert_true(bool(panel.call("enter", _map_input(TOWN, [BAMBOO]))))
	for child in (panel.get_node("%Canvas") as Control).get_children():
		if child is Button:
			assert_eq((child as Button).accessibility_name, "")
			assert_false((child as Button).tooltip_text.contains("Old"))


func test_highlight_emits_only_for_reachable_nodes_and_never_emits_movement() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var highlighted: Array = []
	var moved: Array = []
	panel.connect("action_highlighted", func(tile_id: String) -> void: highlighted.append(tile_id))
	panel.connect("move_requested", func(tile_id: String) -> void: moved.append(tile_id))
	assert_true(bool(panel.call("focus_tile", TEMPLE)))
	_button(panel, ESCORT).mouse_entered.emit()
	panel.call("_on_node_highlighted", STONE)
	assert_eq(highlighted, [TEMPLE, ESCORT])
	assert_eq(moved, [], "focus and hover are read-only selection, never movement")


func test_unknown_reachable_description_cannot_reveal_a_name_cost_or_tooltip() -> void:
	var panel := _mount(_map_input(TOWN, [BAMBOO], true, "unknown"))
	var bamboo := _button(panel, BAMBOO)
	var redacted := bamboo.text
	assert_false(bool(panel.call("set_action_descriptions", {
		BAMBOO: "Bamboo Road costs 999 days",
	})))
	assert_push_error("must equal redacted node text")
	assert_eq(bamboo.accessibility_name, "")
	assert_eq(bamboo.tooltip_text, "")
	assert_true(bool(panel.call("set_action_descriptions", {BAMBOO: redacted})))
	assert_eq(bamboo.accessibility_name, redacted)
	assert_eq(bamboo.accessibility_description, "")
	assert_eq(bamboo.tooltip_text, "")


func test_roads_stay_deterministic_and_inside_the_atlas() -> void:
	var model: Dictionary = PANEL_SCRIPT.project(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var before := model.duplicate(true)
	var panel_bounds := Rect2(0, 0, PANEL_SCRIPT.PANEL_W, PANEL_SCRIPT.PANEL_H)
	for edge in model["edges"]:
		var a: Array = _node(model, String(edge[0]))["rect"]
		var b: Array = _node(model, String(edge[1]))["rect"]
		var points: PackedVector2Array = PANEL_SCRIPT.route_points(a, b)
		assert_eq(points, PANEL_SCRIPT.route_points(b, a), "edge order cannot alter the road")
		assert_gt(points.size(), 2, "the road must bend around the chips")
		var escaped_panel := false
		for segment in range(1, points.size()):
			var start := points[segment - 1]
			var finish := points[segment]
			var steps := int(ceilf(start.distance_to(finish)))
			for step in range(steps + 1):
				var point := start.lerp(finish, float(step) / maxf(steps, 1))
				escaped_panel = escaped_panel or not panel_bounds.has_point(point)
		assert_false(escaped_panel, "road leaves the fixed map budget: %s" % [edge])
	assert_eq(model, before, "drawing a road must not mutate reachability or visibility")


func test_camera_zoom_pan_and_reset_are_presentation_only() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	var position_before := _button(panel, TEMPLE).position
	assert_eq(panel.call("view_lod"), "world")
	panel.call("zoom_in")
	var zoomed: Dictionary = panel.call("camera_state") as Dictionary
	assert_gt(float(zoomed["zoom"]), 1.0)
	assert_ne(_button(panel, TEMPLE).position, position_before)
	panel.call("pan_camera", Vector2(24, -11))
	var panned: Dictionary = panel.call("camera_state") as Dictionary
	assert_ne(panned["offset"], Vector2.ZERO)
	assert_eq(panel.get("_model"), model_before)
	panel.call("focus_qinghe_region")
	assert_eq(panel.call("view_lod"), "region")
	assert_eq(float((panel.call("camera_state") as Dictionary)["zoom"]),
		PANEL_SCRIPT.QINGHE_REGION_ZOOM)
	assert_eq(panel.get("_model"), model_before)
	for unused in 4:
		panel.call("zoom_in")
	assert_eq(panel.call("view_lod"), "detail")
	panel.call("reset_camera")
	assert_eq(panel.call("camera_state"), {"zoom": 1.0, "offset": Vector2.ZERO})
	assert_eq(panel.call("view_lod"), "world")
	assert_eq(_button(panel, TEMPLE).position, position_before)


func test_camera_zoom_is_bounded_and_dense_overlay_is_stable() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	for unused in 20:
		panel.call("zoom_in")
	assert_eq(float((panel.call("camera_state") as Dictionary)["zoom"]),
		PANEL_SCRIPT.CAMERA_MAX_ZOOM)
	for unused in 30:
		panel.call("zoom_out")
	assert_eq(float((panel.call("camera_state") as Dictionary)["zoom"]),
		PANEL_SCRIPT.CAMERA_MIN_ZOOM)
	assert_gte(PANEL_SCRIPT.DUMMY_COLUMNS, 77)
	assert_gte(PANEL_SCRIPT.DUMMY_ROWS, 41)
	assert_lte(PANEL_SCRIPT.DUMMY_CELL_SIZE.x, 10.0)
	assert_lte(PANEL_SCRIPT.DUMMY_CELL_SIZE.y, 8.0)
	var horizontal_pitch: float = PANEL_SCRIPT.presentation_cell_world_center(1, 0).x \
		- PANEL_SCRIPT.presentation_cell_world_center(0, 0).x
	var vertical_pitch: float = PANEL_SCRIPT.presentation_cell_world_center(0, 1).y \
		- PANEL_SCRIPT.presentation_cell_world_center(0, 0).y
	assert_almost_eq(PANEL_SCRIPT.DUMMY_CELL_SIZE.x, horizontal_pitch, 0.001,
		"same-row hexes must share one boundary without overlap")
	assert_almost_eq(PANEL_SCRIPT.DUMMY_CELL_SIZE.y * 0.75, vertical_pitch, 0.001,
		"staggered rows must share one boundary without overlap")
	assert_eq(PANEL_SCRIPT.region_for_cell(Vector2i(39, 18)), Vector2i(4, 2))
	assert_eq(PANEL_SCRIPT.region_for_cell(Vector2i(47, 20)), Vector2i(5, 2))
	assert_eq(PANEL_SCRIPT.region_for_cell(Vector2i(76, 40)), Vector2i(8, 5))
	for row in PANEL_SCRIPT.DUMMY_ROWS:
		for col in PANEL_SCRIPT.DUMMY_COLUMNS:
			var first: Vector2 = PANEL_SCRIPT.presentation_cell_world_center(col, row)
			assert_eq(first, PANEL_SCRIPT.presentation_cell_world_center(col, row))
			assert_true(first.is_finite())


func test_controller_camera_uses_right_stick_shoulders_and_reset_without_world_mutation() -> void:
	var panel := _mount(_map_input(BAMBOO, [TEMPLE, ESCORT, TOWN]))
	var model_before: Dictionary = (panel.get("_model") as Dictionary).duplicate(true)
	var zoom_in_event := InputEventJoypadButton.new()
	zoom_in_event.button_index = JOY_BUTTON_RIGHT_SHOULDER
	zoom_in_event.pressed = true
	assert_true(bool(panel.call("handle_controller_input", zoom_in_event)))
	assert_gt(float((panel.call("camera_state") as Dictionary)["zoom"]), 1.0)

	var pan_x := InputEventJoypadMotion.new()
	pan_x.axis = JOY_AXIS_RIGHT_X
	pan_x.axis_value = 1.0
	assert_true(bool(panel.call("handle_controller_input", pan_x)))
	var after_x: Dictionary = panel.call("camera_state") as Dictionary
	assert_lt((after_x["offset"] as Vector2).x, 0.0)
	var pan_y := InputEventJoypadMotion.new()
	pan_y.axis = JOY_AXIS_RIGHT_Y
	pan_y.axis_value = -1.0
	assert_true(bool(panel.call("handle_controller_input", pan_y)))
	var after_y: Dictionary = panel.call("camera_state") as Dictionary
	assert_gt((after_y["offset"] as Vector2).y, 0.0)

	var deadzone := InputEventJoypadMotion.new()
	deadzone.axis = JOY_AXIS_RIGHT_X
	deadzone.axis_value = PANEL_SCRIPT.CONTROLLER_DEADZONE * 0.5
	var before_deadzone: Dictionary = panel.call("camera_state") as Dictionary
	assert_false(bool(panel.call("handle_controller_input", deadzone)))
	assert_eq(panel.call("camera_state"), before_deadzone)

	var reset_event := InputEventJoypadButton.new()
	reset_event.button_index = JOY_BUTTON_RIGHT_STICK
	reset_event.pressed = true
	assert_true(bool(panel.call("handle_controller_input", reset_event)))
	assert_eq(panel.call("camera_state"), {"zoom": 1.0, "offset": Vector2.ZERO})
	assert_eq(panel.get("_model"), model_before)


func test_continuous_china_atlas_and_directional_traveler_assets_are_authored() -> void:
	assert_eq(PANEL_SCRIPT.CHINA_CONCEPT_ART.get_size(), Vector2(688, 384))
	assert_eq(AVATAR_SCRIPT.DIRECTION_ART.size(), 8)
	for direction in ["south", "east", "north", "west"]:
		assert_true(AVATAR_SCRIPT.DIRECTION_ART.has(direction))
		assert_eq((AVATAR_SCRIPT.DIRECTION_ART[direction] as Texture2D).get_size(), Vector2(64, 64))
	assert_eq(AVATAR_SCRIPT.direction_for_delta(Vector2(4, 1)), "east")
	assert_eq(AVATAR_SCRIPT.direction_for_delta(Vector2(-4, 1)), "west")
	assert_eq(AVATAR_SCRIPT.direction_for_delta(Vector2(1, -4)), "north")
	assert_eq(AVATAR_SCRIPT.direction_for_delta(Vector2(1, 4)), "south")


func test_component_source_has_no_runtime_world_dependencies_or_han_literals() -> void:
	var source := FileAccess.get_file_as_string(
		"res://labs/skeleton_lab/screens/world_map_panel.gd")
	for forbidden in [
		"SkeletonGameState", "SkeletonMain", "SkeletonWorldScreen", "WorldGrid",
		"TravelResolver", "RngService", "Reducer", "SaveManager", "BattleSim",
		"StateHash", "SceneTree", "world_screen.gd", "main.gd",
	]:
		assert_false(source.contains(String(forbidden)), "forbidden dependency: %s" % [forbidden])
	var han_count := 0
	for index in source.length():
		var codepoint := source.unicode_at(index)
		if codepoint >= 0x3400 and codepoint <= 0x9fff:
			han_count += 1
	assert_eq(han_count, 0, "component source keeps product copy in the shared log catalog")
