extends GutTest

const SCENE := preload("res://labs/skeleton_lab/screens/journey_screen.tscn")
const SCRIPT := preload("res://labs/skeleton_lab/screens/journey_screen.gd")
const BLACKWIND_PAINT := preload("res://labs/skeleton_lab/screens/journey/temple_blackwind_paint.gd")
const BLACKWIND_TEXTURE := preload("res://labs/skeleton_lab/assets/journey/qinghe_temple_blackwind_midpoint_608x208.png")
const CLIFF_PAINT := preload("res://labs/skeleton_lab/screens/journey/temple_cliff_paint.gd")
const CLIFF_TEXTURE := preload("res://labs/skeleton_lab/assets/journey/qinghe_temple_cliff_midpoint_608x208.png")
const GRAVE_PAINT := preload("res://labs/skeleton_lab/screens/journey/escort_grave_paint.gd")
const GRAVE_TEXTURE := preload("res://labs/skeleton_lab/assets/journey/qinghe_escort_grave_midpoint_608x208.png")
const TARGET := "tile.qinghe.bamboo_road"


func _context(state: Dictionary = SkeletonGameState.new_game()) -> Dictionary:
	return SkeletonMain.journey_context(state, TARGET, SkeletonScreen.WORLD)


func _mount(context: Dictionary) -> SkeletonJourneyScreen:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var screen := SCENE.instantiate() as SkeletonJourneyScreen
	screen.enter(context)
	viewport.add_child(screen)
	return screen


func test_context_is_one_exact_live_offer_projection() -> void:
	var state := SkeletonGameState.new_game(1707)
	var context := _context(state)
	assert_true(SCRIPT.is_valid_context(context))
	assert_eq(context.keys(), Array(SCRIPT.CONTEXT_KEYS))
	assert_eq(context["source_id"], SkeletonGameState.WORLD_START_TILE)
	assert_eq(context["target_id"], TARGET)
	assert_gt(int(context["days"]), 0)
	assert_eq(int(context["satiety_before"]), int(state[SkeletonGameState.SATIETY_KEY]))
	assert_lt(int(context["satiety_after"]), int(context["satiety_before"]))
	assert_false(String(context["binding"]).is_empty())
	assert_eq(context["activity"], {
		"delta_path": "player_tile",
		"delta_value": TARGET,
		"id": SCRIPT.AMBUSH_ACTIVITY_ID,
		"risk_text": "匪患常有",
		"title": "戒备穿过伏击地带",
	})
	assert_eq(context["reroute"], {}, "the one-road town exit has no fabricated alternative")


func test_unknown_destination_keeps_name_and_terrain_redacted() -> void:
	var state := SkeletonGameState.new_game(1707)
	state["world"]["tiles"][TARGET]["visibility"] = "unknown"
	var context := _context(state)
	assert_true(SCRIPT.is_valid_context(context))
	assert_true(bool(context["target_redacted"]))
	assert_eq(context["target_name"], "未探明地")
	assert_eq(context["target_terrain"], "fog")
	assert_ne(context["source_terrain"], "fog")
	assert_eq(context["activity"], {}, "unknown routes disclose no encounter-backed activity")
	assert_eq(context["reroute"], {}, "the one-road town exit still has no alternative")
	assert_eq(SCRIPT.journey_art_direction(context), 0,
		"specific bamboo art must not disclose an unknown destination")


func test_native_bamboo_midpoint_art_follows_only_the_disclosed_route() -> void:
	assert_eq(SCRIPT.QINGHE_BAMBOO_MIDPOINT.get_size(), Vector2(608, 208))
	assert_eq(SCRIPT.journey_art_direction(_context()), 1)
	var returned := SkeletonGameState.new_game(1707)
	returned["player_tile"] = TARGET
	var reverse := SkeletonMain.journey_context(returned,
		SkeletonGameState.WORLD_START_TILE, SkeletonScreen.WORLD)
	assert_true(SCRIPT.is_valid_context(reverse))
	assert_eq(SCRIPT.journey_art_direction(reverse), -1)
	var unrelated := _context().duplicate(true)
	unrelated["target_id"] = "tile.qinghe.forged"
	assert_eq(SCRIPT.journey_art_direction(unrelated), 0)


func test_bamboo_midpoint_caravan_stays_on_the_painted_road() -> void:
	var screen := _mount(_context())
	var up := InputEventAction.new()
	up.action = &"ui_up"
	up.pressed = true
	for ignored in 8:
		screen.call("_input", up)
	assert_eq((screen.get("_caravan_cell") as Vector2i).y,
		SCRIPT.PAINTED_ROAD_TOP_ROW)
	var down := InputEventAction.new()
	down.action = &"ui_down"
	down.pressed = true
	for ignored in 8:
		screen.call("_input", down)
	assert_eq((screen.get("_caravan_cell") as Vector2i).y,
		SCRIPT.PAINTED_ROAD_BOTTOM_ROW)
	var unknown := SkeletonGameState.new_game(1707)
	unknown["world"]["tiles"][TARGET]["visibility"] = "unknown"
	var fallback := _mount(_context(unknown))
	for ignored in 8:
		fallback.call("_input", up)
	assert_eq((fallback.get("_caravan_cell") as Vector2i).y, 2,
		"redacted procedural map keeps its existing observation range")


func test_native_temple_midpoint_is_disclosed_and_keeps_caravan_on_the_road() -> void:
	assert_eq(SCRIPT.BAMBOO_TEMPLE_MIDPOINT.get_size(), Vector2(608, 208))
	var bamboo := SkeletonGameState.new_game(2761)
	bamboo["player_tile"] = TARGET
	bamboo["world"]["tiles"]["tile.qinghe.ruined_temple"]["visibility"] = "rough"
	var context := SkeletonMain.journey_context(bamboo,
		"tile.qinghe.ruined_temple", SkeletonScreen.WORLD)
	assert_true(SCRIPT.is_valid_context(context))
	assert_eq(SCRIPT.temple_art_direction(context), 1)
	var screen := _mount(context)
	var up := InputEventAction.new()
	up.action = &"ui_up"
	up.pressed = true
	for ignored in 8:
		screen.call("_input", up)
	assert_eq((screen.get("_caravan_cell") as Vector2i).y, SCRIPT.PAINTED_ROAD_TOP_ROW)
	var temple := bamboo.duplicate(true)
	temple["player_tile"] = "tile.qinghe.ruined_temple"
	var reverse := SkeletonMain.journey_context(temple, TARGET, SkeletonScreen.WORLD)
	assert_eq(SCRIPT.temple_art_direction(reverse), -1)
	var unknown := bamboo.duplicate(true)
	unknown["world"]["tiles"]["tile.qinghe.ruined_temple"]["visibility"] = "unknown"
	var redacted := SkeletonMain.journey_context(unknown,
		"tile.qinghe.ruined_temple", SkeletonScreen.WORLD)
	assert_eq(SCRIPT.temple_art_direction(redacted), 0)


func test_bamboo_escort_midpoint_is_disclosed_reversible_and_road_bound() -> void:
	assert_eq(SCRIPT.BAMBOO_ESCORT_MIDPOINT.get_size(), Vector2(608, 208))
	var bamboo := SkeletonGameState.new_game(2761)
	bamboo["player_tile"] = TARGET
	bamboo["world"]["tiles"][SCRIPT.ESCORT_TILE]["visibility"] = "rough"
	var forward := SkeletonMain.journey_context(bamboo, SCRIPT.ESCORT_TILE, SkeletonScreen.WORLD)
	assert_true(SCRIPT.is_valid_context(forward))
	assert_eq(SCRIPT.escort_art_direction(forward), 1)
	var screen := _mount(forward)
	var up := InputEventAction.new()
	up.action = &"ui_up"
	up.pressed = true
	for ignored in 8:
		screen.call("_input", up)
	assert_eq((screen.get("_caravan_cell") as Vector2i).y, SCRIPT.PAINTED_ROAD_TOP_ROW)
	var escort := bamboo.duplicate(true)
	escort["player_tile"] = SCRIPT.ESCORT_TILE
	var reverse := SkeletonMain.journey_context(escort, TARGET, SkeletonScreen.WORLD)
	assert_true(SCRIPT.is_valid_context(reverse))
	assert_eq(SCRIPT.escort_art_direction(reverse), -1)
	var redacted := forward.duplicate(true)
	redacted["target_redacted"] = true
	assert_eq(SCRIPT.escort_art_direction(redacted), 0)
	var unrelated := forward.duplicate(true)
	unrelated["target_id"] = "tile.qinghe.forged"
	assert_eq(SCRIPT.escort_art_direction(unrelated), 0)


func test_instanced_temple_blackwind_art_follows_disclosure_and_keeps_caravan_on_road() -> void:
	assert_eq(BLACKWIND_TEXTURE.get_size(), Vector2(608, 208))
	var temple := SkeletonGameState.new_game(2761)
	temple["player_tile"] = SCRIPT.TEMPLE_TILE
	temple["world"]["tiles"][SCRIPT.BLACKWIND_TILE]["visibility"] = "rough"
	var forward := SkeletonMain.journey_context(
		temple, SCRIPT.BLACKWIND_TILE, SkeletonScreen.WORLD)
	assert_true(SCRIPT.is_valid_context(forward))
	assert_eq(SCRIPT.blackwind_art_direction(forward), 1)
	assert_eq(BLACKWIND_PAINT.art_direction(forward), 1)
	var screen := _mount(forward)
	assert_true((screen.get_node("TempleBlackwindPaint") as Control).visible)
	var up := InputEventAction.new()
	up.action = &"ui_up"
	up.pressed = true
	for ignored in 8:
		screen.call("_input", up)
	assert_eq((screen.get("_caravan_cell") as Vector2i).y, SCRIPT.PAINTED_ROAD_TOP_ROW)
	var blackwind := temple.duplicate(true)
	blackwind["player_tile"] = SCRIPT.BLACKWIND_TILE
	blackwind["world"]["tiles"][SCRIPT.TEMPLE_TILE]["visibility"] = "known"
	var reverse := SkeletonMain.journey_context(
		blackwind, SCRIPT.TEMPLE_TILE, SkeletonScreen.WORLD)
	assert_true(SCRIPT.is_valid_context(reverse))
	assert_eq(SCRIPT.blackwind_art_direction(reverse), -1)
	assert_true((_mount(reverse).get_node("TempleBlackwindPaint") as Control).visible)
	var redacted := temple.duplicate(true)
	redacted["world"]["tiles"][SCRIPT.BLACKWIND_TILE]["visibility"] = "unknown"
	var hidden := SkeletonMain.journey_context(
		redacted, SCRIPT.BLACKWIND_TILE, SkeletonScreen.WORLD)
	assert_true(SCRIPT.is_valid_context(hidden))
	assert_eq(SCRIPT.blackwind_art_direction(hidden), 0)
	assert_false((_mount(hidden).get_node("TempleBlackwindPaint") as Control).visible)
	assert_false((_mount(_context()).get_node("TempleBlackwindPaint") as Control).visible)


func test_instanced_temple_cliff_art_follows_disclosure_and_keeps_caravan_on_road() -> void:
	assert_eq(CLIFF_TEXTURE.get_size(), Vector2(608, 208))
	var temple := SkeletonGameState.new_game(2761)
	temple["player_tile"] = SCRIPT.TEMPLE_TILE
	temple["world"]["tiles"][SCRIPT.CLIFF_TILE]["visibility"] = "rough"
	var forward := SkeletonMain.journey_context(
		temple, SCRIPT.CLIFF_TILE, SkeletonScreen.WORLD)
	assert_true(SCRIPT.is_valid_context(forward))
	assert_eq(SCRIPT.cliff_art_direction(forward), 1)
	assert_eq(CLIFF_PAINT.art_direction(forward), 1)
	var screen := _mount(forward)
	assert_true((screen.get_node("TempleCliffPaint") as Control).visible)
	var up := InputEventAction.new()
	up.action = &"ui_up"
	up.pressed = true
	for ignored in 8:
		screen.call("_input", up)
	assert_eq((screen.get("_caravan_cell") as Vector2i).y, SCRIPT.PAINTED_ROAD_TOP_ROW)
	var cliff := temple.duplicate(true)
	cliff["player_tile"] = SCRIPT.CLIFF_TILE
	cliff["world"]["tiles"][SCRIPT.TEMPLE_TILE]["visibility"] = "known"
	var reverse := SkeletonMain.journey_context(
		cliff, SCRIPT.TEMPLE_TILE, SkeletonScreen.WORLD)
	assert_true(SCRIPT.is_valid_context(reverse))
	assert_eq(SCRIPT.cliff_art_direction(reverse), -1)
	assert_true((_mount(reverse).get_node("TempleCliffPaint") as Control).visible)
	var redacted := temple.duplicate(true)
	redacted["world"]["tiles"][SCRIPT.CLIFF_TILE]["visibility"] = "unknown"
	var hidden := SkeletonMain.journey_context(
		redacted, SCRIPT.CLIFF_TILE, SkeletonScreen.WORLD)
	assert_true(SCRIPT.is_valid_context(hidden))
	assert_eq(SCRIPT.cliff_art_direction(hidden), 0)
	assert_false((_mount(hidden).get_node("TempleCliffPaint") as Control).visible)
	assert_false((_mount(_context()).get_node("TempleCliffPaint") as Control).visible)


func test_instanced_escort_grave_art_follows_disclosure_and_keeps_caravan_on_road() -> void:
	assert_eq(GRAVE_TEXTURE.get_size(), Vector2(608, 208))
	var escort := SkeletonGameState.new_game(2761)
	escort["player_tile"] = SCRIPT.ESCORT_TILE
	escort["world"]["tiles"][SCRIPT.GRAVE_TILE]["visibility"] = "rough"
	var forward := SkeletonMain.journey_context(
		escort, SCRIPT.GRAVE_TILE, SkeletonScreen.WORLD)
	assert_true(SCRIPT.is_valid_context(forward))
	assert_eq(SCRIPT.grave_art_direction(forward), 1)
	assert_eq(GRAVE_PAINT.art_direction(forward), 1)
	var screen := _mount(forward)
	assert_true((screen.get_node("EscortGravePaint") as Control).visible)
	var up := InputEventAction.new()
	up.action = &"ui_up"
	up.pressed = true
	for ignored in 8:
		screen.call("_input", up)
	assert_eq((screen.get("_caravan_cell") as Vector2i).y,
		SCRIPT.PAINTED_ROAD_TOP_ROW)
	var grave := escort.duplicate(true)
	grave["player_tile"] = SCRIPT.GRAVE_TILE
	grave["world"]["tiles"][SCRIPT.ESCORT_TILE]["visibility"] = "known"
	var reverse := SkeletonMain.journey_context(
		grave, SCRIPT.ESCORT_TILE, SkeletonScreen.WORLD)
	assert_true(SCRIPT.is_valid_context(reverse))
	assert_eq(SCRIPT.grave_art_direction(reverse), -1)
	assert_true((_mount(reverse).get_node("EscortGravePaint") as Control).visible)
	var redacted := escort.duplicate(true)
	redacted["world"]["tiles"][SCRIPT.GRAVE_TILE]["visibility"] = "unknown"
	var hidden := SkeletonMain.journey_context(
		redacted, SCRIPT.GRAVE_TILE, SkeletonScreen.WORLD)
	assert_true(SCRIPT.is_valid_context(hidden))
	assert_eq(SCRIPT.grave_art_direction(hidden), 0)
	assert_false((_mount(hidden).get_node("EscortGravePaint") as Control).visible)
	assert_false((_mount(_context()).get_node("EscortGravePaint") as Control).visible)


func test_disclosed_neighbor_can_be_selected_as_a_bound_reroute() -> void:
	var state := SkeletonGameState.new_game(1707)
	state["player_tile"] = TARGET
	state["world"]["tiles"]["tile.qinghe.abandoned_escort"]["visibility"] = "rough"
	var context := SkeletonMain.journey_context(
		state, "tile.qinghe.abandoned_escort", SkeletonScreen.WORLD)
	assert_true(SCRIPT.is_valid_context(context))
	var offer := SkeletonGameState.travel_offer(state, SkeletonGameState.WORLD_START_TILE)
	var quote := offer["quote"] as Dictionary
	assert_eq(context["reroute"], {
		"delta_path": "player_tile",
		"delta_value": SkeletonGameState.WORLD_START_TILE,
		"id": SCRIPT.REROUTE_ACTIVITY_ID,
		"risk_text": "路程 %d 天 · 温饱 %d→%d" % [
			int(quote["days_elapsed"]), int(offer["satiety_before"]), int(offer["satiety_after"])],
		"title": "改道前往 清河镇",
	})
	var screen := _mount(context)
	watch_signals(screen)
	var reroute := screen.get_node("%Reroute") as Button
	assert_true(reroute.visible)
	assert_false(reroute.disabled)
	assert_eq(reroute.text, "改道·清河镇")
	reroute.pressed.emit()
	assert_signal_emitted_with_parameters(screen, "caravan_activity_requested", [
		SCRIPT.REROUTE_ACTIVITY_ID, SkeletonGameState.WORLD_START_TILE,
		String(context["binding"])])
	assert_signal_emit_count(screen, "move_requested", 0)


func test_screen_can_be_explored_but_only_emits_existing_intents() -> void:
	var screen := _mount(_context())
	watch_signals(screen)
	assert_eq((screen.get_node("%Continue") as Button).text, "戒备前行")
	assert_true((screen.get_node("%HintLabel") as Label).text.contains("匪患常有"))
	var before := screen.get("_caravan_cell") as Vector2i
	var event := InputEventAction.new()
	event.action = &"ui_right"
	event.pressed = true
	screen.call("_input", event)
	assert_eq(screen.get("_caravan_cell"), before + Vector2i.RIGHT)
	(screen.get_node("%Continue") as Button).pressed.emit()
	assert_signal_emitted_with_parameters(screen, "caravan_activity_requested", [
		SCRIPT.AMBUSH_ACTIVITY_ID, TARGET, String(_context()["binding"])])
	assert_signal_emit_count(screen, "move_requested", 0)
	(screen.get_node("%TurnBack") as Button).pressed.emit()
	assert_signal_emitted_with_parameters(screen, "navigate_requested", [SkeletonScreen.WORLD])


func test_wasd_and_arrow_observation_work_while_continue_has_focus() -> void:
	var screen := _mount(_context())
	await get_tree().process_frame
	var continue_button := screen.get_node("%Continue") as Button
	assert_true(continue_button.has_focus())
	var key_d := InputEventKey.new()
	key_d.physical_keycode = KEY_D
	key_d.pressed = true
	screen.get_viewport().push_input(key_d, true)
	assert_eq(screen.get("_caravan_cell"), Vector2i(5, 6),
		"D reaches the project move_right mapping before GUI focus consumes it")
	var right_arrow := InputEventKey.new()
	right_arrow.keycode = KEY_RIGHT
	right_arrow.pressed = true
	screen.get_viewport().push_input(right_arrow, true)
	assert_eq(screen.get("_caravan_cell"), Vector2i(6, 6),
		"Right arrow also moves without releasing Continue focus")
	assert_true(continue_button.has_focus())


func test_unknown_route_keeps_the_plain_existing_move_intent() -> void:
	var state := SkeletonGameState.new_game(1707)
	state["world"]["tiles"][TARGET]["visibility"] = "unknown"
	var screen := _mount(_context(state))
	watch_signals(screen)
	(screen.get_node("%Continue") as Button).pressed.emit()
	assert_signal_emitted_with_parameters(screen, "move_requested", [TARGET])
	assert_signal_emit_count(screen, "caravan_activity_requested", 0)


func test_bad_context_fails_closed_with_disabled_commit() -> void:
	var bad := _context()
	bad["extra"] = true
	assert_false(SCRIPT.is_valid_context(bad))
	var screen := _mount(bad)
	assert_true((screen.get_node("%Continue") as Button).disabled)
	assert_eq((screen.get_node("%RouteLabel") as Label).text, "旅途资料不可用")
	assert_push_error("invalid midpoint context")

	var bad_activity := _context()
	(bad_activity["activity"] as Dictionary)["delta_value"] = "tile.qinghe.forged"
	assert_false(SCRIPT.is_valid_context(bad_activity))

	var bad_reroute := _context()
	bad_reroute["reroute"] = {
		"delta_path": "player_tile", "delta_value": TARGET,
		"id": SCRIPT.REROUTE_ACTIVITY_ID, "risk_text": "伪造", "title": "伪造",
	}
	assert_false(SCRIPT.is_valid_context(bad_reroute), "reroute cannot point at the original target")
