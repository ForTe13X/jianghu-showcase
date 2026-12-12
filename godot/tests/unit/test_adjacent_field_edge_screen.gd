extends GutTest
## Actual screen movement and synthetic input. Source-local initialization is
## explicit; these cases do not establish a whole-map journey or human feel.

const SCENE := preload("res://labs/skeleton_lab/screens/encounter_tile_screen.tscn")
const BAMBOO := "tile.qinghe.bamboo_road"
const FIELDS := "tile.qinghe.eastern_fields"
const BAMBOO_PORT := "edge.qinghe.bamboo_road.east_fields"
const FIELDS_PORT := "edge.qinghe.eastern_fields.west_bamboo"


func after_each() -> void:
	for action: String in ["ui_left", "ui_right", "ui_up", "ui_down"]:
		Input.action_release(action)
	_shift_level(false)
	await get_tree().process_frame


func _vector(raw: Array) -> Vector2:
	return Vector2(float(raw[0]), float(raw[1]))


func _port(tile_id: String) -> Dictionary:
	var template := SkeletonEncounterTileCatalog.template_for(tile_id)
	var ports := SkeletonEncounterTileCatalog.edge_ports(template)
	assert_eq(ports.size(), 1, "the selected source has one explicit reciprocal port")
	return ports[0] if not ports.is_empty() else {}


func _mount(tile_id: String = BAMBOO, at_edge: bool = false,
		arrival_port_id: String = "", local_area_id: String = "exterior") -> SkeletonEncounterTileScreen:
	var state := SkeletonGameState.new_hex_game(27)
	# This screen fixture begins at an authored local approach, not a paid trip.
	state["player_tile"] = tile_id
	var context := SkeletonMain.encounter_context(state)
	var port := _port(tile_id)
	context["player_position"] = port["edge_position"] if at_edge else port["entry_position"]
	context["edge_arrival_port_id"] = arrival_port_id
	context["local_area_id"] = local_area_id
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var screen := SCENE.instantiate() as SkeletonEncounterTileScreen
	screen.enter(context)
	viewport.add_child(screen)
	screen.set_process(false)
	return screen


func _normal(port: Dictionary) -> Vector2:
	return Vector2.RIGHT if port["edge"] == "east" else Vector2.LEFT


func _request_at_edge(screen: SkeletonEncounterTileScreen, port: Dictionary) -> void:
	var edge := _vector(port["edge_position"] as Array)
	if screen.player_position() != edge:
		assert_true(screen.try_move(edge - screen.player_position()), "actual accepted approach reaches the boundary")
	assert_eq(screen.player_position(), edge)
	screen.try_move(_normal(port))
	assert_true(bool(screen.edge_transition_snapshot()["pending"]))


func test_real_accepted_approach_latches_only_outward_attempt_and_freezes_local_input() -> void:
	var screen := _mount()
	var port := _port(BAMBOO)
	watch_signals(screen)
	assert_false(screen.adjacent_edge_request_available(BAMBOO_PORT), "proximity is not an input request")
	assert_true(screen.try_move(_vector(port["edge_position"] as Array) - screen.player_position()))
	assert_signal_emit_count(screen, "adjacent_edge_requested", 0, "reaching the edge alone does not cross")
	assert_false(screen.adjacent_edge_request_available(BAMBOO_PORT))
	var edge := screen.player_position()
	assert_false(screen.try_move(Vector2.RIGHT), "the intent itself grants no extra local displacement")
	assert_signal_emitted_with_parameters(screen, "adjacent_edge_requested", [BAMBOO_PORT])
	assert_signal_emit_count(screen, "adjacent_edge_requested", 1)
	assert_eq(screen.player_position(), edge)
	assert_true(screen.adjacent_edge_context_allowed(), "host can independently read its pending source context")
	assert_true(screen.adjacent_edge_request_available(BAMBOO_PORT))
	assert_false(screen.adjacent_edge_request_available(FIELDS_PORT))
	assert_true(screen.civil_time_paused())
	assert_true(screen.adjacent_edge_clock_hold(), "only its own transition holds the fractional clock")
	assert_false(screen.try_move(Vector2.LEFT * 20.0))
	assert_false(screen.advance_actors(1.0))
	assert_true((screen.get_node("%Exit") as Button).disabled)
	assert_true((screen.get_node("%MapToggle") as Button).disabled)
	screen.toggle_overview()
	assert_false(screen.overview_open())
	screen.try_move(Vector2.RIGHT * 200.0)
	assert_signal_emit_count(screen, "adjacent_edge_requested", 1, "held attempts cannot duplicate the port request")
	assert_eq(String(screen.movement_presentation()["locomotion"]), "idle")


func test_reciprocal_west_port_accepts_diagonal_outward_component_at_real_boundary() -> void:
	var screen := _mount(FIELDS, true)
	var start := screen.player_position()
	watch_signals(screen)
	assert_true(screen.try_move(Vector2(-8.0, 4.0)), "the legal tangent prefix remains real movement")
	assert_signal_emitted_with_parameters(screen, "adjacent_edge_requested", [FIELDS_PORT])
	assert_signal_emit_count(screen, "adjacent_edge_requested", 1)
	assert_eq(screen.player_position().x, start.x)
	assert_gt(screen.player_position().y, start.y)
	assert_true(screen.adjacent_edge_request_available(FIELDS_PORT))


func test_tangent_inward_and_unknown_port_cannot_authorize_crossing() -> void:
	var screen := _mount(BAMBOO, true)
	watch_signals(screen)
	assert_false(screen.adjacent_edge_request_available(BAMBOO_PORT), "a fabricated callback has no request latch")
	assert_false(screen.adjacent_edge_request_available("edge.forged"))
	assert_true(screen.try_move(Vector2(0, 4)), "tangent movement is still local")
	assert_true(screen.try_move(Vector2.LEFT * 8.0), "inward movement does not imply travel")
	assert_signal_emit_count(screen, "adjacent_edge_requested", 0)
	assert_false(bool(screen.edge_transition_snapshot()["pending"]))
	assert_false(screen.adjacent_edge_clock_hold())


func test_actual_screen_blocker_prevents_source_port_even_when_catalog_lane_is_clear() -> void:
	var screen := _mount()
	var port := _port(BAMBOO)
	var edge := _vector(port["edge_position"] as Array)
	var foot := edge + SkeletonEncounterTileCatalog.LOCAL_PLAYER_FOOT_OFFSET
	assert_true(SkeletonEncounterTileCatalog.edge_position_is_walkable(screen.encounter_template(), edge))
	var blockers: Array[Rect2] = screen.get("_blockers")
	blockers.append(Rect2(foot - Vector2(8, 32), Vector2(16, 64)))
	watch_signals(screen)
	assert_true(screen.try_move(Vector2.RIGHT * 200.0), "the clear prefix still advances")
	assert_lt(screen.player_position().x, edge.x, "actual collision stops before the authored port")
	assert_signal_emit_count(screen, "adjacent_edge_requested", 0)
	assert_false(screen.adjacent_edge_request_available(BAMBOO_PORT))


func test_true_modal_hidden_focus_and_incapacity_guards_reject_input_and_clock_exception() -> void:
	for gate: String in ["civil", "readiness", "workspace", "overview", "hidden", "focus", "incapacity", "retired"]:
		var screen := _mount(BAMBOO, true)
		watch_signals(screen)
		match gate:
			"civil": screen.set_civil_time_hold(true)
			"readiness": screen.set_readiness_overlay_open(true)
			"workspace": screen.set_build_workspace_open(true)
			"overview": screen.toggle_overview()
			"hidden": screen.hide()
			"focus": screen.notification(NOTIFICATION_APPLICATION_FOCUS_OUT)
			"incapacity": screen.set("_can_act", false)
			"retired": screen.queue_free()
		assert_false(screen.adjacent_edge_context_allowed(), gate)
		assert_false(screen.adjacent_edge_clock_hold(), gate)
		var pose := screen.player_position()
		assert_false(screen.try_move(Vector2.RIGHT), gate + " blocks the public movement helper too")
		assert_eq(screen.player_position(), pose, gate)
		assert_signal_emit_count(screen, "adjacent_edge_requested", 0, gate)


func test_interior_rejects_outward_port_and_keeps_authored_room_pose() -> void:
	var screen := _mount(BAMBOO, false, "", "keeper_hut")
	assert_eq(screen.local_area_id(), "keeper_hut")
	var before := screen.player_position()
	watch_signals(screen)
	assert_false(screen.adjacent_edge_context_allowed())
	screen.try_move(Vector2.RIGHT * 8000.0)
	assert_signal_emit_count(screen, "adjacent_edge_requested", 0)
	assert_false(screen.adjacent_edge_request_available(BAMBOO_PORT))
	assert_true(screen.player_position().is_finite())
	assert_true(before.is_finite())


func test_denial_preserves_exact_pose_and_requires_held_direction_release_before_resubmit() -> void:
	var screen := _mount()
	watch_signals(screen)
	Input.action_press("ui_right")
	screen.call("_process", 1.0)
	assert_signal_emit_count(screen, "adjacent_edge_requested", 1)
	var failed_source_pose := screen.player_position()
	screen.release_edge_transition()
	assert_eq(screen.player_position(), failed_source_pose)
	assert_true(bool(screen.edge_transition_snapshot()["movement_rearm"]))
	assert_false(bool(screen.edge_transition_snapshot()["pending"]))
	assert_false(screen.adjacent_edge_request_available(BAMBOO_PORT))
	screen.call("_process", 0.2)
	assert_eq(screen.player_position(), failed_source_pose)
	assert_signal_emit_count(screen, "adjacent_edge_requested", 1)
	assert_true(bool(screen.edge_transition_snapshot()["movement_rearm"]))
	Input.action_release("ui_right")
	screen.call("_process", 0.05)
	assert_false(bool(screen.edge_transition_snapshot()["movement_rearm"]))
	Input.action_press("ui_right")
	screen.call("_process", 0.05)
	assert_signal_emit_count(screen, "adjacent_edge_requested", 2, "a fresh outward attempt can retry after denial")


func test_opposing_arrival_direction_stays_held_until_release_after_source_landing_and_fade() -> void:
	Input.action_press("ui_left")
	var screen := _mount(FIELDS, false, FIELDS_PORT)
	var port := _port(FIELDS)
	var entry := _vector(port["entry_position"] as Array)
	assert_eq(screen.player_position(), entry)
	assert_eq(int(screen.movement_presentation()["facing_row"]), 2, "the new west-edge arrival faces into its map")
	assert_eq(String(screen.edge_transition_snapshot()["arrival_port_id"]), FIELDS_PORT)
	assert_eq(float(screen.edge_transition_snapshot()["fade_alpha"]), 1.0)
	assert_true(screen.adjacent_edge_clock_hold())
	assert_false(screen.adjacent_edge_context_allowed(), "arrival fade cannot accept another travel intent")
	watch_signals(screen)
	screen.call("_process", SkeletonEncounterTileScreen.EDGE_FADE_SECONDS * 0.5)
	assert_almost_eq(float(screen.edge_transition_snapshot()["fade_alpha"]), 0.5, 0.001)
	assert_eq(screen.player_position(), entry)
	screen.call("_process", SkeletonEncounterTileScreen.EDGE_FADE_SECONDS)
	assert_eq(float(screen.edge_transition_snapshot()["fade_alpha"]), 0.0)
	assert_false(screen.adjacent_edge_clock_hold())
	assert_true(bool(screen.edge_transition_snapshot()["movement_rearm"]))
	assert_eq(screen.player_position(), entry, "an opposing direction held through arrival is not applied")
	Input.action_release("ui_left")
	screen.call("_process", 0.01)
	Input.action_press("ui_right")
	screen.call("_process", 0.1)
	assert_gt(screen.player_position().x, entry.x)
	assert_signal_emit_count(screen, "adjacent_edge_requested", 0)


func test_arrival_id_from_other_map_does_not_apply_a_foreign_pose_or_fade() -> void:
	var screen := _mount(BAMBOO, false, FIELDS_PORT)
	assert_eq(screen.player_position(), _vector(_port(BAMBOO)["entry_position"] as Array))
	assert_eq(String(screen.edge_transition_snapshot()["arrival_port_id"]), "")
	assert_eq(float(screen.edge_transition_snapshot()["fade_alpha"]), 0.0)
	assert_false(bool(screen.edge_transition_snapshot()["pending"]))
	assert_true(screen.adjacent_edge_context_allowed())
	var snapshot := screen.edge_transition_snapshot()
	snapshot["pending"] = true
	assert_false(bool(screen.edge_transition_snapshot()["pending"]), "snapshot is detached local data")


func test_existing_footer_shows_one_compact_directional_neighbor_cue() -> void:
	var screen := _mount()
	await get_tree().process_frame
	var detail := screen.get_node("%Detail") as Label
	var destination := SkeletonEncounterTileCatalog.template_for(FIELDS)
	assert_string_contains(detail.text, "→")
	assert_string_contains(detail.text, String(destination["display_name"]))
	assert_string_contains(detail.text, "继续前行")
	assert_true(Rect2(Vector2.ZERO, Vector2(640, 360)).encloses(detail.get_global_rect()))
	assert_eq((screen.get_node("%EdgeTransitionFade") as ColorRect).mouse_filter, Control.MOUSE_FILTER_IGNORE)
	_request_at_edge(screen, _port(BAMBOO))
	assert_eq(detail.text, "正在穿过路口…")
	assert_eq(float(screen.edge_transition_snapshot()["fade_alpha"]), 1.0)
	assert_true((screen.get_node("%Exit") as Button).disabled)


func test_nested_modal_preserves_its_hold_and_clock_exception_does_not_hide_real_pause() -> void:
	var screen := _mount(BAMBOO, true)
	_request_at_edge(screen, _port(BAMBOO))
	assert_true(screen.adjacent_edge_clock_hold())
	screen.set_readiness_overlay_open(true)
	assert_false(screen.adjacent_edge_clock_hold(), "an actual modal uses the ordinary pause policy")
	assert_false(screen.adjacent_edge_request_available(BAMBOO_PORT))
	screen.set_readiness_overlay_open(false)
	assert_true((screen.get_node("%Exit") as Button).disabled, "closing another overlay cannot release pending HUD")
	assert_true(screen.adjacent_edge_clock_hold())
	screen.set_build_workspace_open(true)
	assert_false(screen.adjacent_edge_clock_hold())
	screen.release_edge_transition()
	assert_true((screen.get_node("%Exit") as Button).disabled, "rejection does not release an active workspace")
	screen.set_build_workspace_open(false)
	assert_false((screen.get_node("%Exit") as Button).disabled, "workspace returns to its pre-transition control state")
	assert_false(bool(screen.edge_transition_snapshot()["pending"]))
	assert_false(screen.adjacent_edge_clock_hold())


func _shift_level(pressed: bool) -> void:
	var event := InputEventKey.new()
	event.keycode = KEY_SHIFT
	event.physical_keycode = KEY_SHIFT
	event.pressed = pressed
	Input.parse_input_event(event)
	Input.flush_buffered_events()


func test_accepted_arrival_keeps_same_held_inward_walk_and_physical_shift_run_level() -> void:
	Input.action_press("ui_right")
	_shift_level(true)
	assert_true(Input.is_key_pressed(KEY_SHIFT), "ordinary parsed input owns the physical held level")
	var screen := _mount(FIELDS, false, FIELDS_PORT)
	var entry := screen.player_position()
	assert_true(bool(screen.edge_transition_snapshot()["movement_rearm"]), "arrival still blocks input during fade")
	watch_signals(screen)
	screen.call("_process", SkeletonEncounterTileScreen.EDGE_FADE_SECONDS)
	assert_eq(screen.player_position(), entry, "the completion frame is still a fade frame")
	assert_false(bool(screen.edge_transition_snapshot()["movement_rearm"]))
	assert_true(bool(screen.movement_presentation()["run_requested"]), "the new view samples the actual still-held Shift")
	screen.call("_process", 0.1)
	assert_almost_eq(screen.player_position().x - entry.x,
		SkeletonEncounterTileScreen.MOVE_SPEED * SkeletonEncounterTileScreen.RUN_SPEED_MULTIPLIER * 0.1, 0.01)
	assert_eq(String(screen.movement_presentation()["locomotion"]), "run")
	assert_signal_emit_count(screen, "adjacent_edge_requested", 0, "continuing inward cannot bounce through the reciprocal edge")


func test_tangent_held_arrival_retains_release_barrier() -> void:
	Input.action_press("ui_down")
	var screen := _mount(FIELDS, false, FIELDS_PORT)
	var entry := screen.player_position()
	screen.call("_process", SkeletonEncounterTileScreen.EDGE_FADE_SECONDS)
	assert_true(bool(screen.edge_transition_snapshot()["movement_rearm"]))
	screen.call("_process", 0.1)
	assert_eq(screen.player_position(), entry)
	Input.action_release("ui_down")
	screen.call("_process", 0.01)
	assert_false(bool(screen.edge_transition_snapshot()["movement_rearm"]))


func test_true_pause_focus_hide_or_incapacity_during_arrival_cancels_seamless_carry() -> void:
	for gate: String in ["civil", "readiness", "workspace", "focus", "hidden", "incapacity"]:
		Input.action_press("ui_right")
		_shift_level(true)
		var screen := _mount(FIELDS, false, FIELDS_PORT)
		var entry := screen.player_position()
		match gate:
			"civil":
				screen.set_civil_time_hold(true)
				screen.set_civil_time_hold(false)
			"readiness":
				screen.set_readiness_overlay_open(true)
				screen.set_readiness_overlay_open(false)
			"workspace":
				screen.set_build_workspace_open(true)
				screen.set_build_workspace_open(false)
			"focus":
				screen.notification(NOTIFICATION_APPLICATION_FOCUS_OUT)
				screen.notification(NOTIFICATION_APPLICATION_FOCUS_IN)
			"hidden":
				screen.hide()
				screen.show()
			"incapacity":
				screen.refresh_civil_context({"can_act": false})
				screen.refresh_civil_context({"can_act": true})
		screen.call("_process", SkeletonEncounterTileScreen.EDGE_FADE_SECONDS)
		assert_true(bool(screen.edge_transition_snapshot()["movement_rearm"]), gate)
		assert_false(bool(screen.movement_presentation()["run_requested"]), gate)
		screen.call("_process", 0.1)
		assert_eq(screen.player_position(), entry, gate + " retains the original modal/focus rearm rule")
		Input.action_release("ui_right")
		_shift_level(false)
