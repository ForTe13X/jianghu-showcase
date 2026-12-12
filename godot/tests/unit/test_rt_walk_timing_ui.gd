extends GutTest
## Local movement context and held-input cadence, separate from human ACT feel.

const WALK_SCENE = preload("res://labs/combat_rt_lab/demo/rt_escort_walk_cost_detached.tscn")
const CanonicalHash = preload("res://core/state_hash.gd")
const WalkGrid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
var _viewport: SubViewport
var _session: RtBattleSession


func after_each() -> void:
	_set_left(false)
	if is_instance_valid(_viewport):
		_viewport.queue_free()
	await get_tree().process_frame


func _mount(scenario: String = "rt.scenario.escort_walk_cost_measure_normal_v1",
		viewport_size: Vector2i = Vector2i(640, 360)) -> void:
	_viewport = SubViewport.new()
	_viewport.size = viewport_size
	_viewport.disable_3d = true
	add_child(_viewport)
	_session = WALK_SCENE.instantiate()
	_session.scenario_id = scenario
	_session.set_process(false)
	_session.set_physics_process(false)
	_viewport.add_child(_session)
	await get_tree().process_frame
	var offered: Array = _session.state["actors"]["player"]["deck_state"]["candidates"]
	_session._on_draft_confirmation(offered.slice(0, 3))
	var focus := _viewport.gui_get_focus_owner()
	if focus != null:
		focus.release_focus()
	_session._release_unheld_action_blocks()


func _set_left(pressed: bool) -> void:
	var event := InputEventJoypadButton.new()
	event.device = 0
	event.button_index = JOY_BUTTON_DPAD_LEFT
	event.pressed = pressed
	Input.parse_input_event(event)
	Input.flush_buffered_events()


func test_neighbor_preview_is_read_only_and_uses_the_shared_mixed_edge_rule() -> void:
	await _mount()
	_set_left(true)
	var before := CanonicalHash.of(_session.state)
	_session._refresh()
	var context: Dictionary = _session.get("_walk_context")
	assert_true(context["visible"])
	assert_false(context["accepted"])
	assert_true(context["legal"])
	assert_eq(context["from_cell"], [4, 7])
	assert_eq(context["to_cell"], [3, 7])
	assert_eq(context["from_surface"], "木地")
	assert_eq(context["to_surface"], "石路")
	assert_eq(context["duration"], WalkGrid.walk_ticks(_session.state["board"], [4, 7], [3, 7]))
	assert_eq(context["duration"], 18, "mixed endpoint cost, not the destination's sixteen ticks")
	assert_eq(context["legend"], {"stone": 16, "wood": 20, "mud": 36})
	assert_eq(_session.get("room_hud").get("walk_context"), context)
	assert_eq(CanonicalHash.of(_session.state), before, "preview/HUD may not mutate the reducer state")
	_set_left(false)
	var display_state := _session.state.duplicate(true)
	display_state["move_reservations"].append(WalkGrid.occupancy_entry([3, 7], "looter"))
	_set_left(true)
	context = _session.call("_project_walk_context", display_state)
	assert_false(context["legal"], "a free but reserved surface is not presented as available")
	assert_eq(context["reason"], "落点已预留")
	assert_eq(CanonicalHash.of(_session.state), before, "synthetic projection facts never replace live state")


func test_accepted_segment_countdown_uses_locked_ticks_and_freezes_with_pause() -> void:
	await _mount()
	_set_left(true)
	_session._advance_tick()
	_set_left(false)
	var context: Dictionary = _session.get("_walk_context")
	assert_true(context["accepted"])
	assert_eq(context["duration"], 18)
	var hero: Dictionary = _session.state["actors"]["player"]
	assert_eq(context["remaining"], int(hero["move_finish_tick"]) - int(_session.state["combat_tick"]))
	var display_state := _session.state.duplicate(true)
	display_state["actors"]["player"]["move_rate_bp"] = 15000
	var live_before := CanonicalHash.of(_session.state)
	var projected: Dictionary = _session.call("_project_walk_context", display_state)
	assert_eq(projected["duration"], context["duration"], "future speed changes do not retime a committed segment")
	assert_eq(projected["remaining"], context["remaining"])
	assert_eq(CanonicalHash.of(_session.state), live_before)
	_session._toggle_pause()
	var frozen := CanonicalHash.of(_session.state)
	var frozen_context: Dictionary = _session.get("_walk_context").duplicate(true)
	for index: int in range(5):
		_session._physics_process(1.0)
		_session._refresh()
	assert_eq(CanonicalHash.of(_session.state), frozen)
	assert_eq(_session.get("_walk_context"), frozen_context, "countdown uses combat ticks, not frames or wall time")
	assert_true(frozen_context["paused"])


func test_held_input_uses_sixteen_tick_stone_interval_and_art_matches_cost_cells() -> void:
	await _mount()
	var canvas := _session.board_view.canvas
	var mud_cells := 0
	var stone_cells := 0
	for y: int in range(10):
		for x: int in range(14):
			var surface := String(canvas.call("surface_kind", Vector2i(x, y)))
			if surface == "mud":
				mud_cells += 1
				assert_true(x in [0, 1] and y in [6, 7])
			elif surface == "stone":
				stone_cells += 1
				assert_true(x in [2, 3] and y in [6, 7])
	assert_eq(mud_cells, 4)
	assert_eq(stone_cells, 4)
	_set_left(true)
	for index: int in range(20):
		_session._advance_tick()
	var hero: Dictionary = _session.state["actors"]["player"]
	assert_eq([int(hero["move_from_x"]), int(hero["move_from_y"])], [3, 7])
	assert_eq([int(hero["move_to_x"]), int(hero["move_to_y"])], [2, 7])
	assert_true(hero["is_moving"])
	assert_eq(int(hero["move_finish_tick"]) - int(hero["move_start_tick"]), 16)
	assert_eq(int(_session.get("_room_next_move_input_tick")), int(hero["move_start_tick"]) + 16,
		"held movement is not throttled by the twenty-tick wood baseline")


func test_horizontal_queue_exposes_all_courtyard_bodies_and_leaves_footer_clear() -> void:
	for viewport_size: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount("rt.scenario.escort_walk_cost_measure_normal_v1", viewport_size)
		var canvas := _session.board_view.canvas
		var hud := _session.get("room_hud") as Control
		var scale_factor := clampf(hud.size.x / 1280.0, 0.5, 1.5) * 2.0
		var logical_canvas := hud.size / scale_factor
		var half_width := float(canvas.call("_room_geometry")["half_width"])
		var body_size := Vector2(half_width * 0.93, half_width * 1.4)
		var diagnostic_rect: Rect2 = hud.call("_room_diagnostic_rect", logical_canvas)
		var context_rect := Rect2(9, logical_canvas.y - 105, 168, 50)
		var footer_rect := Rect2(0, logical_canvas.y - 27, logical_canvas.x, 27)
		assert_true(Rect2(Vector2.ZERO, logical_canvas).encloses(diagnostic_rect))
		assert_false(diagnostic_rect.intersects(context_rect), "retained diagnostic leaves cost context visible")
		assert_false(diagnostic_rect.intersects(footer_rect), "retained diagnostic leaves controller hints visible")
		for index: int in range(3):
			var logical_slot: Rect2 = hud.call("_room_prepared_slot_rect", index, logical_canvas)
			assert_eq(logical_slot, Rect2(9 + 146 * index, logical_canvas.y - 51, 140, 21))
			assert_lte(logical_slot.end.y, logical_canvas.y - 27,
				"all loaded slots finish above the native hint strip")
			assert_false(logical_slot.intersects(diagnostic_rect), "diagnostic cannot cover a loaded martial card")
			assert_false(logical_slot.intersects(context_rect), "loaded cards leave the cost context visible")
			var slot: Rect2 = hud.get_global_transform() \
				* Rect2(logical_slot.position * scale_factor, logical_slot.size * scale_factor)
			for cell: Vector2i in [Vector2i(0, 6), Vector2i(1, 6), Vector2i(0, 7), Vector2i(1, 7)]:
				var foot := canvas.order_cell_center_local(cell)
				var body: Rect2 = canvas.get_global_transform() \
					* Rect2(foot - Vector2(body_size.x * 0.5, body_size.y), body_size)
				assert_false(slot.intersects(body), "loaded slots leave the courtyard traveller body exposed")
		_viewport.queue_free()
		await get_tree().process_frame


func test_only_a_canonically_downed_enemy_delivery_is_omitted_from_the_visible_hud() -> void:
	await _mount()
	var hud := _session.get("room_hud") as Control
	var projected := _session.state.duplicate(true)
	projected["actors"]["chain_guard"]["is_downed"] = true
	var before := CanonicalHash.of(_session.state)
	var stale := "downed actor chain_guard cannot act"
	hud.call("present_room", projected, "chain_guard", false, stale, {}, "退出试验", true)
	var shown: Dictionary = hud.get("facts")
	assert_eq(shown["diagnostic"], "")
	assert_eq(shown["raw_diagnostic"], stale)
	assert_true(shown["suppressed_down_enemy_diagnostic"])
	for diagnostic: String in ["destination occupied for player", "downed actor missing cannot act",
		"downed actor player cannot act", "downed actor looter cannot act"]:
		hud.call("present_room", projected, "chain_guard", false, diagnostic, {}, "退出试验", true)
		shown = hud.get("facts")
		assert_eq(shown["diagnostic"], diagnostic)
		assert_false(shown["suppressed_down_enemy_diagnostic"])
	assert_eq(CanonicalHash.of(_session.state), before, "the filter never alters canonical actors or raw session facts")
