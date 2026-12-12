extends GutTest

const SCENE := preload("res://labs/skeleton_lab/screens/journey_screen.tscn")
const SCRIPT := preload("res://labs/skeleton_lab/screens/journey_screen.gd")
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
	screen.call("_unhandled_key_input", event)
	assert_eq(screen.get("_caravan_cell"), before + Vector2i.RIGHT)
	(screen.get_node("%Continue") as Button).pressed.emit()
	assert_signal_emitted_with_parameters(screen, "caravan_activity_requested", [
		SCRIPT.AMBUSH_ACTIVITY_ID, TARGET, String(_context()["binding"])])
	assert_signal_emit_count(screen, "move_requested", 0)
	(screen.get_node("%TurnBack") as Button).pressed.emit()
	assert_signal_emitted_with_parameters(screen, "navigate_requested", [SkeletonScreen.WORLD])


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
