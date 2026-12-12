extends GutTest
## Synthetic scene/input/projection checks, not native controller or visual acceptance.

const SCENE = preload("res://labs/combat_rt_lab/demo/rt_escort_midpoint_detached.tscn")
const OLD_SCENE = preload("res://labs/combat_rt_lab/demo/rt_escort_roles_detached.tscn")
const Hash = preload("res://core/state_hash.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const Pose = preload("res://labs/combat_rt_lab/runtime/rt_traversal_geometry.gd")
const Spatial = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")
const DIRECTIONS: Array[Vector2i] = [Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT]
const ACTIONS: Array[String] = ["rt08_up", "rt08_right", "rt08_down", "rt08_left"]
var _viewport: SubViewport
var _session: RtBattleSession
var _held_events: Array[InputEvent] = []


func after_each() -> void:
	_release_inputs()
	if is_instance_valid(_viewport):
		_viewport.queue_free()
	await get_tree().process_frame


func _mount(viewport_size: Vector2i = Vector2i(640, 360), old_room: bool = false) -> void:
	_release_inputs()
	if is_instance_valid(_viewport):
		_viewport.queue_free()
		await get_tree().process_frame
	_viewport = SubViewport.new()
	_viewport.size = viewport_size
	_viewport.disable_3d = true
	_viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_viewport)
	_session = OLD_SCENE.instantiate() if old_room else SCENE.instantiate()
	_viewport.add_child(_session)
	# Ready enables these callbacks. Stop them before yielding so only explicit
	# test steps can mutate the simulation.
	_session.set_process(false)
	_session.set_physics_process(false)
	for _frame: int in range(3):
		await get_tree().process_frame


func _enter_action() -> void:
	var offers: Array = _session.state["actors"]["player"]["deck_state"]["candidates"]
	_session._on_draft_confirmation(offers.slice(0, 3))
	_session.set_process(false)
	_session.set_physics_process(false)
	var focus := _viewport.gui_get_focus_owner()
	if focus != null:
		focus.release_focus()
	_session._release_unheld_action_blocks()
	await get_tree().process_frame
	assert_eq(String(_session.state["phase"]), "action")


func _release_inputs() -> void:
	for held: InputEvent in _held_events:
		var released := held.duplicate() as InputEvent
		if released is InputEventKey:
			(released as InputEventKey).pressed = false
		elif released is InputEventJoypadButton:
			(released as InputEventJoypadButton).pressed = false
		elif released is InputEventJoypadMotion:
			(released as InputEventJoypadMotion).axis_value = 0.0
		Input.parse_input_event(released)
	Input.flush_buffered_events()
	_held_events.clear()


func _direction_event(source: String, index: int) -> InputEvent:
	if source == "keyboard":
		var event := InputEventKey.new()
		event.physical_keycode = [KEY_W, KEY_D, KEY_S, KEY_A][index] as Key
		event.pressed = true
		return event
	if source == "dpad":
		var event := InputEventJoypadButton.new()
		event.device = 0
		event.button_index = [JOY_BUTTON_DPAD_UP, JOY_BUTTON_DPAD_RIGHT,
			JOY_BUTTON_DPAD_DOWN, JOY_BUTTON_DPAD_LEFT][index] as JoyButton
		event.pressed = true
		return event
	var event := InputEventJoypadMotion.new()
	event.device = 0
	event.axis = JOY_AXIS_LEFT_Y if index % 2 == 0 else JOY_AXIS_LEFT_X
	event.axis_value = -1.0 if index in [0, 3] else 1.0
	return event


func _assert_square(polygon: PackedVector2Array, center: Vector2, side: float) -> void:
	assert_eq(polygon.size(), 4)
	if polygon.size() != 4:
		return
	var half := side * 0.5
	for point: Vector2 in polygon:
		assert_almost_eq(absf(point.x - center.x), half, 0.001)
		assert_almost_eq(absf(point.y - center.y), half, 0.001,
			"the vertices are square corners, never diamond edge midpoints")
	for index: int in range(4):
		var edge := polygon[(index + 1) % 4] - polygon[index]
		assert_true(is_zero_approx(edge.x) != is_zero_approx(edge.y), "each edge follows one screen axis")
		assert_almost_eq(edge.length(), side, 0.001)
	assert_true(Geometry2D.is_point_in_polygon(center, polygon))


func test_every_floor_cell_is_an_unrotated_square_with_cardinal_picking_at_native_sizes() -> void:
	for viewport_size: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(viewport_size)
		var board := _session.board_view.canvas
		var before := Hash.of(_session.state)
		var geometry: Dictionary = board.call("board_projection_geometry")
		assert_eq(geometry["mode"], "orthogonal")
		assert_eq(geometry["height_projection"], "top_down")
		var cell_size := float(geometry["cell_size"])
		assert_gt(cell_size, 0.0)
		var origin: Vector2 = board.call("order_cell_center_local", Vector2i.ZERO)
		for y: int in range(int(_session.state["board"]["height"])):
			for x: int in range(int(_session.state["board"]["width"])):
				var cell := Vector2i(x, y)
				var center: Vector2 = board.call("order_cell_center_local", cell)
				assert_almost_eq(center, origin + Vector2(cell) * cell_size, Vector2.ONE * 0.001,
					"H0, H1, stairs and void use the same square map")
				var polygon: PackedVector2Array = board.call("board_cell_polygon", cell, 0.0)
				_assert_square(polygon, center, cell_size)
				var expected := cell if Grid.is_walkable(_session.state["board"], [x, y]) else Vector2i(-1, -1)
				assert_eq(board.call("order_cell_at_local_point", center), expected)
				if expected == cell:
					for direction: Vector2i in DIRECTIONS:
						assert_eq(board.call("order_cell_at_local_point", center + Vector2(direction) * cell_size * 0.4), cell,
							"all four interior edges retain their cell, not a rotated neighbour")
		assert_eq(board.call("order_cell_at_local_point", Vector2(-20, -20)), Vector2i(-1, -1))
		board.queue_redraw()
		await get_tree().process_frame
		assert_eq(Hash.of(_session.state), before, "rendering/picking preserves all canonical fields including RNG")


func test_keyboard_dpad_and_stick_propose_the_screen_direction_without_writing_state() -> void:
	await _mount()
	await _enter_action()
	var board := _session.board_view.canvas
	var before := Hash.of(_session.state)
	var hero: Dictionary = _session.state["actors"]["player"]
	var from := Vector2i(int(hero["cell_x"]), int(hero["cell_y"]))
	var from_point: Vector2 = board.call("order_cell_center_local", from)
	for source: String in ["keyboard", "dpad", "stick"]:
		for index: int in range(4):
			var event := _direction_event(source, index)
			_held_events.append(event)
			Input.parse_input_event(event)
			Input.flush_buffered_events()
			assert_true(Input.is_action_pressed(ACTIONS[index]), source + " resolves through the real InputMap")
			var commands: Array[Dictionary] = _session._read_player_commands()
			assert_eq(commands.size(), 1, source + " proposes exactly one cardinal move")
			if commands.size() == 1:
				var target := from + DIRECTIONS[index]
				assert_eq(commands[0]["kind"], "move")
				assert_eq(commands[0]["payload"]["cell"], [target.x, target.y])
				var to_point: Vector2 = board.call("order_cell_center_local", target)
				assert_almost_eq((to_point - from_point).normalized(), Vector2(DIRECTIONS[index]), Vector2.ONE * 0.001)
				assert_almost_eq(board.call("board_direction_screen", Vector2(DIRECTIONS[index])),
					Vector2(DIRECTIONS[index]), Vector2.ONE * 0.001, "actor facing shares the input/screen basis")
			_release_inputs()
			_session._release_unheld_action_blocks()
			assert_false(Input.is_action_pressed(ACTIONS[index]))
	assert_eq(Hash.of(_session.state), before, "input proposals and facing helpers do not commit movement or consume RNG")


func test_y_is_consumed_once_per_press_across_catch_up_reads_and_steps_with_or_without_lt() -> void:
	for guarding: bool in [false, true]:
		await _mount()
		await _enter_action()
		if guarding:
			var trigger := InputEventJoypadMotion.new()
			trigger.device = 0
			trigger.axis = JOY_AXIS_TRIGGER_LEFT
			trigger.axis_value = 1.0
			_held_events.append(trigger)
			Input.parse_input_event(trigger)
			Input.flush_buffered_events()
			assert_true(Input.is_action_pressed("rt08_guard"))
		var held_y := _press_y()
		var before := Hash.of(_session.state)
		var cycle_count := 0
		# Deliberately do not yield: Input.is_action_just_pressed remains true
		# throughout one rendered frame containing several catch-up reads.
		for index: int in range(8):
			var commands: Array[Dictionary] = _session._read_player_commands()
			var kinds: Array = commands.map(func(command: Dictionary) -> String: return String(command["kind"]))
			assert_eq(kinds.count("guard"), 1 if guarding else 0, "LT remains independent of selection consumption")
			assert_eq(kinds.count("cycle_prepared"), 1 if index == 0 else 0, "one held Y cannot select again in the same frame")
			cycle_count += kinds.count("cycle_prepared")
			if guarding and index == 0:
				assert_eq(kinds, ["guard", "cycle_prepared"])
				assert_eq(int(commands[1]["seq"]), int(commands[0]["seq"]) + 1)
		assert_eq(cycle_count, 1)
		assert_eq(Hash.of(_session.state), before, "polling selection never applies its proposal")
		_release_y(held_y)
		var released: Array[Dictionary] = _session._read_player_commands()
		assert_eq(released.size(), 1 if guarding else 0, "release resets selection while retaining a held LT")
		if guarding:
			assert_eq(released[0]["kind"], "guard")
		held_y = _press_y()
		var repressed: Array[Dictionary] = _session._read_player_commands()
		var repressed_kinds: Array = repressed.map(func(command: Dictionary) -> String: return String(command["kind"]))
		assert_eq(repressed_kinds.count("cycle_prepared"), 1, "a new physical press re-arms selection")
		assert_eq(repressed_kinds.count("guard"), 1 if guarding else 0)
		var repeated: Array[Dictionary] = _session._read_player_commands()
		assert_eq(repeated.filter(func(command: Dictionary) -> bool: return command["kind"] == "cycle_prepared").size(), 0)
		assert_eq(Hash.of(_session.state), before)
		_release_y(held_y)
		held_y = _press_y()
		# No command poll or physics callback occurred between release and press.
		# The release input callback must re-arm even this short physical edge.
		var fast_repress: Array[Dictionary] = _session._read_player_commands()
		assert_eq(fast_repress.filter(func(command: Dictionary) -> bool: return command["kind"] == "cycle_prepared").size(), 1)
		assert_eq(fast_repress.filter(func(command: Dictionary) -> bool: return command["kind"] == "guard").size(), 1 if guarding else 0)
		_release_y(held_y)
		_press_y()
		var prepared: Array = _session.state["actors"]["player"]["deck_state"]["prepared"].duplicate()
		var tick_before := int(_session.state["combat_tick"])
		for _step: int in range(8):
			_session._advance_tick()
		assert_eq(int(_session.state["combat_tick"]), tick_before + 8)
		assert_eq(_session.state["actors"]["player"]["deck_state"]["prepared"], prepared.slice(1) + [prepared[0]],
			"eight catch-up steps apply one rotation; repeated held selection would rotate twice modulo three")
		assert_eq(bool(_session.state["actors"]["player"]["is_guarding"]), guarding)


func _press_y() -> InputEventJoypadButton:
	var event := InputEventJoypadButton.new()
	event.device = 0
	event.button_index = JOY_BUTTON_Y
	event.pressed = true
	_held_events.append(event)
	Input.parse_input_event(event)
	Input.flush_buffered_events()
	_session._input(event)
	assert_true(Input.is_action_pressed("rt08_discard"))
	return event


func _release_y(held: InputEventJoypadButton) -> void:
	var released := held.duplicate() as InputEventJoypadButton
	released.pressed = false
	Input.parse_input_event(released)
	Input.flush_buffered_events()
	# This SubViewport fixture has no container forwarding the host's events;
	# exercise the session's real callback as well as the shared Input state.
	_session._input(released)
	_held_events.erase(held)
	assert_false(Input.is_action_pressed("rt08_discard"))


func test_height_flight_and_projectile_contact_share_top_down_xy_without_terrain_snaps() -> void:
	await _mount()
	await _enter_action()
	var board := _session.board_view.canvas
	var before := Hash.of(_session.state)
	for fact: Dictionary in board.actor_facts:
		var actor: Dictionary = _session.state["actors"][String(fact["unit_id"])]
		var center: Vector2 = board.call("order_cell_center_local", Vector2i(int(actor["cell_x"]), int(actor["cell_y"])))
		assert_eq(board.call("_actor_foot", fact), center, "both ground and gallery standing feet anchor to their square")
		var marker: Dictionary = board.call("traversal_actor_marker", String(fact["unit_id"]))
		assert_eq(marker["foot"], center, "idle traversal pose cannot add an old height offset to the gallery body")
	for cell: Vector2i in [Vector2i(8, 5), Vector2i(9, 6), Vector2i(10, 6), Vector2i(11, 5)]:
		var center: Vector2 = board.call("order_cell_center_local", cell)
		for logical_z: float in [0.0, 96.0, 128.0, 224.0, 320.0]:
			assert_almost_eq(board.call("height_ray_point", Vector2(cell), logical_z), center, Vector2.ONE * 0.001,
				"top-down Z affects the spatial query and height cues, never the direction map")
	var from: Vector2 = board.call("order_cell_center_local", Vector2i(8, 5))
	var to: Vector2 = board.call("order_cell_center_local", Vector2i(11, 5))
	var flight := {"lightness_phase": "air", "lightness_from_x": 8, "lightness_from_y": 5,
		"lightness_to_x": 11, "lightness_to_y": 5, "lightness_takeoff_tick": 100,
		"lightness_landing_tick": 118, "lightness_from_z": 0, "lightness_to_z": 128, "lightness_arc_z": 192}
	for sample: Dictionary in [{"tick": 99, "x_fp": 1024}, {"tick": 100, "x_fp": 1024},
			{"tick": 109, "x_fp": 1216}, {"tick": 117, "x_fp": 1386},
			{"tick": 118, "x_fp": 1408}, {"tick": 125, "x_fp": 1408}]:
		var pose := Pose.pose_at(_session.state["board"], flight, int(sample["tick"]))
		assert_true(pose["ok"])
		assert_eq(pose["x_fp"], sample["x_fp"], "preserve integer spatial samples, including the truncated pre-landing sample")
		var expected := from.lerp(to, float(int(sample["x_fp"]) - 1024) / 384.0)
		assert_almost_eq(board.call("traversal_pose_point", pose), expected, Vector2.ONE * 0.001)
		assert_almost_eq(board.call("traversal_shadow_point", pose), expected, Vector2.ONE * 0.001,
			"the flight and its floor shadow share XY through both elevations")
	var shot_tick := int(_session.state["spatial_tick"])
	# Sample the first segment that reaches the partition face (age 2 -> 3 of
	# six). A later segment would fabricate a shot already inside the solid cell.
	var shot := {"x": 8, "y": 4, "dx": 1, "dy": 0, "owner_id": "player",
		"next_tick": shot_tick + 3, "ticks_per_cell": 6, "z0": 96, "dz": 0,
		"aim_distance_fp": 256, "travelled": 0}
	var projected := {"cell": [8, 4], "facing_x": 1, "facing_y": 0, "owner_id": "player",
		"next_tick": shot_tick + 3, "ticks_per_cell": 6, "z0": 96, "dz": 0,
		"aim_distance_fp": 256, "travelled": 0, "lightness_line": true}
	var contact := Spatial.projectile_contact(_session.state, shot)
	assert_true(contact["blocked"], "this segment reaches the authored partition")
	var motion: Dictionary = board.call("height_projectile_motion", projected)
	assert_eq(motion["point_fp"], contact["point_fp"], "visual tip remains the shared wall/body contact")
	var boundary: Vector2 = board.call("height_ray_point", Vector2(8.5, 4), 96.0)
	assert_almost_eq(motion["point"], boundary, Vector2.ONE * 0.001, "the partition stops the ray at its half-cell face")
	assert_almost_eq(motion["direction"], Vector2.RIGHT, Vector2.ONE * 0.001)
	board.queue_redraw()
	await get_tree().process_frame
	assert_eq(Hash.of(_session.state), before)


func _walking_display(committed: bool) -> Dictionary:
	var display := _session.state.duplicate(true)
	var hero: Dictionary = display["actors"]["player"]
	hero["cell_x"] = 7 if committed else 6
	hero["cell_y"] = 7
	hero["is_moving"] = true
	hero["move_from_x"] = 6
	hero["move_from_y"] = 7
	hero["move_to_x"] = 7
	hero["move_to_y"] = 7
	hero["move_start_tick"] = 100
	hero["move_commit_tick"] = 111
	hero["move_finish_tick"] = 121
	hero["move_committed"] = committed
	display["spatial_tick"] = 111 if committed else 110
	display["combat_tick"] = int(display["spatial_tick"]) + 1
	display["move_reservations"] = [] if committed else [Grid.occupancy_entry([7, 7], "player")]
	display["occupancy"] = []
	for id_value: Variant in display["actors"].keys():
		var actor: Dictionary = display["actors"][id_value]
		display["occupancy"].append(Grid.occupancy_entry([int(actor["cell_x"]), int(actor["cell_y"])], String(id_value)))
	return display


func test_orthogonal_body_reservation_target_and_cancel_keep_the_canonical_commit_boundary() -> void:
	await _mount()
	await _enter_action()
	var board := _session.board_view.canvas
	var before := Hash.of(_session.state)
	var from: Vector2 = board.call("order_cell_center_local", Vector2i(6, 7))
	var to: Vector2 = board.call("order_cell_center_local", Vector2i(7, 7))
	assert_almost_eq(from.y, to.y, 0.001)
	for committed: bool in [false, true]:
		var display := _walking_display(committed)
		var display_hash := Hash.of(display)
		board.call("present_traversal_state", display, {})
		var marker: Dictionary = board.call("midpoint_actor_marker", "player")
		assert_true(marker["visible"])
		assert_eq(marker["current_point"], to if committed else from)
		assert_eq(marker["reserved"], not committed)
		if not committed:
			assert_eq(marker["reserved_point"], to)
		assert_almost_eq(marker["sprite_point"], from.lerp(to, (11.0 if committed else 10.0) / 21.0), Vector2.ONE * 0.001)
		assert_eq(board.call("_actor_foot", {"unit_id": "player"}), marker["sprite_point"])
		var current := Vector2i(7 if committed else 6, 7)
		var cell_size := float(board.call("board_projection_geometry")["cell_size"])
		_assert_square(board.call("board_cell_polygon", current, 2.0), marker["current_point"], cell_size - 4.0)
		assert_eq(Hash.of(display), display_hash, "projection must not modify the supplied copied ledger")
		display["actors"]["player"]["is_moving"] = false
		display["actors"]["player"]["move_finish_tick"] = 0
		display["move_reservations"] = []
		board.call("present_traversal_state", display, {})
		marker = board.call("midpoint_actor_marker", "player")
		assert_eq(marker["sprite_point"], marker["current_point"], "cancel ends at the retained cell with no stale tween")
		assert_false(marker["reserved"])
		display["actors"]["player"]["lightness_phase"] = "air"
		board.call("present_traversal_state", display, {})
		assert_false(board.call("midpoint_actor_marker", "player")["visible"], "air cannot claim a grounded occupied square")
	_session._refresh()
	await get_tree().process_frame
	assert_eq(Hash.of(_session.state), before)


func test_square_board_and_standing_bodies_fit_native_safe_areas_clear_of_action_hud() -> void:
	for viewport_size: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(viewport_size)
		await _enter_action()
		var board := _session.board_view.canvas
		var hud: Control = _session.get("room_hud")
		var before := Hash.of(_session.state)
		var geometry: Dictionary = board.call("board_projection_geometry")
		var safe: Rect2 = geometry["play_safe_rect"]
		var board_rect: Rect2 = geometry["board_rect"]
		assert_true(Rect2(Vector2.ZERO, Vector2(viewport_size)).encloses(safe))
		assert_true(safe.encloses(board_rect))
		assert_almost_eq(board_rect.size.x / 14.0, board_rect.size.y / 10.0, 0.001)
		var factor := float(viewport_size.x) / 640.0
		var logical_size := Vector2(viewport_size) / factor
		var occupied: Array[Rect2] = [hud.call("role_target_rect", logical_size),
			hud.call("role_context_rect", logical_size), hud.call("_room_diagnostic_rect", logical_size),
			hud.call("height_pause_rect", logical_size), Rect2(9, 9, 156, 65),
			Rect2(0, logical_size.y - 27, logical_size.x, 27)]
		# This skin suppresses the old footer queue; its actual prepared stack is
		# checked separately against the owner's own card instances and body.
		for button_name: String in ["_room_pause", "_room_exit"]:
			var button: Control = _session.get(button_name)
			var rect := button.get_global_rect()
			occupied.append(Rect2(rect.position / factor, rect.size / factor))
		var body_size: Vector2 = board.call("_room_character_size")
		body_size /= factor
		for y: int in range(10):
			for x: int in range(14):
				if not Grid.is_walkable(_session.state["board"], [x, y]):
					continue
				var foot: Vector2 = board.call("order_cell_center_local", Vector2i(x, y))
				foot = board.get_global_transform() * foot / factor
				var body := Rect2(foot - Vector2(body_size.x * 0.5, body_size.y), body_size)
				assert_true(Rect2(Vector2.ZERO, logical_size).encloses(body))
				for overlay: Rect2 in occupied:
					assert_false(body.intersects(overlay), "standing body at [%d,%d] remains clear of action HUD" % [x, y])
		board.queue_redraw()
		await get_tree().process_frame
		assert_eq(Hash.of(_session.state), before)


func test_overhead_stack_uses_own_prepared_order_and_cycle_input_without_exposing_enemy_cards() -> void:
	for viewport_size: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(viewport_size)
		var board := _session.board_view.canvas
		assert_false(board.call("prepared_card_stack_facts")["visible"], "draft owns its full card presentation")
		var icon_kinds := {"rt.skill.world_candidate_pofeng_dao": "icon_blade",
			"rt.skill.world_candidate_hantan_zhang": "icon_palm",
			"rt.skill.world_candidate_liuye_feidao": "icon_needle",
			"rt.skill.escort_zhuifeng_trial_v1": "icon_lightness"}
		var draft_deck: Dictionary = _session.state["actors"]["player"]["deck_state"]
		for instance: String in draft_deck["candidates"]:
			var skill_id := String(draft_deck["skill_by_instance"][instance])
			_session.draft_panel.call("_set_room_focus", instance)
			var icon: TextureRect = _session.draft_panel.get("_focus_icon")
			assert_true(icon.visible)
			assert_not_null(icon.texture)
			assert_eq(icon.texture.resource_path.get_file(), String(icon_kinds[skill_id]) + ".png",
				"the focused draft card uses the same authored family as its prepared icon")
			assert_eq(board.call("_prepared_icon_kind", skill_id), icon_kinds[skill_id])
			assert_false((_session.draft_panel.get("_focus_motif") as Control).visible)
		await _enter_action()
		var before := Hash.of(_session.state)
		var deck: Dictionary = _session.state["actors"]["player"]["deck_state"]
		var stack: Dictionary = board.call("prepared_card_stack_facts")
		assert_true(stack["visible"])
		assert_eq(stack["actor_id"], "player")
		assert_eq(stack["source"], "own_prepared_order")
		assert_true(stack["multiple_cards"])
		assert_eq((stack["cards"] as Array).size(), (deck["prepared"] as Array).size())
		var body_size: Vector2 = board.call("_room_character_size")
		var body := Rect2((stack["foot"] as Vector2) - Vector2(body_size.x * 0.5, body_size.y), body_size)
		assert_false((stack["bounds"] as Rect2).intersects(body), "the head card stays above the protagonist's body")
		assert_true(Rect2(Vector2.ZERO, Vector2(viewport_size)).encloses(stack["bounds"]))
		for index: int in range((stack["cards"] as Array).size()):
			var card: Dictionary = stack["cards"][index]
			assert_eq(card["index"], index)
			assert_eq(card["instance_id"], deck["prepared"][index])
			assert_eq(card["skill_id"], deck["skill_by_instance"][deck["prepared"][index]])
			assert_eq(card["display_name"], _session.state["skills"][card["skill_id"]]["display_name"])
			assert_eq(card["current"], index == 0)
			assert_true((stack["bounds"] as Rect2).encloses(card["rect"]))
		var displayed := _session.state.duplicate(true)
		for actor_id: String in displayed["actors"]:
			if actor_id != "player":
				displayed["actors"][actor_id]["deck_state"]["prepared"].reverse()
		board.call("present_traversal_state", displayed, {})
		assert_eq(board.call("prepared_card_stack_facts"), stack, "enemy prepared order never enters the owner's stack")
		var cycle: Dictionary = _session.call("_command", "discard_prepared", {"card_instance_id": deck["prepared"][0]})
		assert_eq(cycle["kind"], "cycle_prepared")
		assert_eq(cycle["schema_version"], 3)
		assert_eq(cycle["payload"], {"card_instance_id": deck["prepared"][0]})
		var hud: Control = _session.get("room_hud")
		assert_true(String(hud.call("role_action_controls", true)).contains("Y 切牌"))
		displayed["actors"]["player"]["deck_state"]["prepared"] = [deck["prepared"][0]]
		board.call("present_traversal_state", displayed, {})
		assert_false(board.call("prepared_card_stack_facts")["multiple_cards"])
		for hidden: String in ["empty", "downed", "terminal"]:
			displayed = _session.state.duplicate(true)
			if hidden == "empty": displayed["actors"]["player"]["deck_state"]["prepared"] = []
			elif hidden == "downed": displayed["actors"]["player"]["is_downed"] = true
			else: displayed["terminal_result"] = "player_win"
			board.call("present_traversal_state", displayed, {})
			assert_false(board.call("prepared_card_stack_facts")["visible"])
		_session._refresh()
		await get_tree().process_frame
		assert_eq(Hash.of(_session.state), before)


func test_original_role_room_retains_isometric_floor_height_and_absolute_ray_projection() -> void:
	await _mount(Vector2i(640, 360), true)
	var board := _session.board_view.canvas
	var before := Hash.of(_session.state)
	assert_false(board.get("orthogonal_projection"))
	assert_false((_session.draft_panel.get("_focus_icon") as TextureRect).visible)
	assert_true((_session.draft_panel.get("_focus_motif") as Control).visible)
	var legacy_command: Dictionary = _session.call("_command", "discard_prepared", {"card_instance_id": "legacy_head"})
	assert_eq(legacy_command["kind"], "discard_prepared")
	assert_eq(legacy_command["schema_version"], 1)
	assert_eq(board.call("board_projection_geometry")["mode"], "isometric")
	var geometry: Dictionary = board.call("_room_geometry")
	var w := float(geometry["half_width"])
	var h := float(geometry["half_height"])
	var origin: Vector2 = board.call("order_cell_center_local", Vector2i(6, 7))
	var right: Vector2 = board.call("order_cell_center_local", Vector2i(7, 7))
	var down: Vector2 = board.call("order_cell_center_local", Vector2i(6, 8))
	assert_almost_eq(right - origin, Vector2(w, h), Vector2.ONE * 0.001)
	assert_almost_eq(down - origin, Vector2(-w, h), Vector2.ONE * 0.001)
	var lower: Vector2 = board.call("order_cell_center_local", Vector2i(9, 6))
	var upper: Vector2 = board.call("order_cell_center_local", Vector2i(10, 6))
	var rise: float = board.call("_height_rise")
	assert_almost_eq(upper - lower, Vector2(w, h - rise), Vector2.ONE * 0.001)
	var low_ray: Vector2 = board.call("height_ray_point", Vector2(9, 6), 96.0)
	var across_ray: Vector2 = board.call("height_ray_point", Vector2(10, 6), 96.0)
	assert_almost_eq(across_ray - low_ray, Vector2(w, h), Vector2.ONE * 0.001)
	var high_ray: Vector2 = board.call("height_ray_point", Vector2(10, 6), 224.0)
	assert_almost_eq(across_ray - high_ray, Vector2(0, rise), Vector2.ONE * 0.001)
	board.queue_redraw()
	await get_tree().process_frame
	assert_eq(Hash.of(_session.state), before)
