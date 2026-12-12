extends GutTest
## Projection/UI regression only. Synthetic copied poses do not certify input feel.

const DEPTH = preload("res://labs/combat_rt_lab/demo/rt_escort_depth_detached.tscn")
const FLAT = preload("res://labs/combat_rt_lab/demo/rt_escort_midpoint_detached.tscn")
const Hash = preload("res://core/state_hash.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const Pose = preload("res://labs/combat_rt_lab/runtime/rt_traversal_geometry.gd")
const Spatial = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")
var _viewport: SubViewport
var _session: RtBattleSession
var _held_accept: InputEventJoypadButton


func after_each() -> void:
	Input.action_release("ui_accept")
	if _held_accept != null:
		var released := _held_accept.duplicate() as InputEventJoypadButton
		released.pressed = false
		Input.parse_input_event(released)
		Input.flush_buffered_events()
		_held_accept = null
	if is_instance_valid(_viewport):
		_viewport.queue_free()
	await get_tree().process_frame


func _mount(dimensions: Vector2i = Vector2i(640, 360), flat: bool = false) -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
		await get_tree().process_frame
	_viewport = SubViewport.new()
	_viewport.size = dimensions
	_viewport.disable_3d = true
	add_child(_viewport)
	_session = (FLAT if flat else DEPTH).instantiate() as RtBattleSession
	_viewport.add_child(_session)
	_session.set_process(false)
	_session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame


func _action() -> void:
	var offers: Array = _session.state["actors"]["player"]["deck_state"]["candidates"]
	_session._on_draft_confirmation(offers.slice(0, 3))
	var focus := _viewport.gui_get_focus_owner()
	if focus != null:
		focus.release_focus()
	await get_tree().process_frame


func test_depth_scene_keeps_flat_initial_authority_and_cardinal_rectangular_basis() -> void:
	await _mount(Vector2i(640, 360), true)
	var flat_hash := Hash.of(_session.state)
	assert_false(_session.board_view.canvas.get("orthogonal_depth_projection"))
	assert_eq(_session.board_view.canvas.call("board_projection_geometry")["height_projection"], "top_down")
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		var board := _session.board_view.canvas
		assert_eq(Hash.of(_session.state), flat_hash, "depth does not replace content, input rules, RNG or the initial battle")
		var geometry: Dictionary = board.call("board_projection_geometry")
		assert_eq(geometry["mode"], "orthogonal_depth")
		assert_eq(geometry["height_projection"], "absolute_z")
		var width := float(geometry["cell_size"])
		var depth := float(geometry["cell_depth"])
		var rise := float(geometry["height_rise"])
		assert_almost_eq(depth / width, 0.75, 0.0001)
		assert_almost_eq(rise / width, 0.5, 0.0001)
		assert_true(float(geometry["board_rect"].size.x) / (dimensions.x / 640.0) >= 420.0)
		for level: int in [0, 1]:
			var origin: Vector2 = board.call("depth_project", Vector2(4, 4), level * 128.0)
			for direction: Vector2i in [Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT]:
				var next: Vector2 = board.call("depth_project", Vector2(4, 4) + Vector2(direction), level * 128.0)
				assert_almost_eq(next - origin, Vector2(direction) * Vector2(width, depth), Vector2.ONE * 0.001)
				assert_eq(board.call("board_direction_screen", Vector2(direction)), Vector2(direction))
		for surface: Dictionary in board.call("depth_surface_facts"):
			var polygon: PackedVector2Array = surface["polygon"]
			assert_almost_eq(polygon[1] - polygon[0], Vector2(width, 0), Vector2.ONE * 0.001)
			assert_almost_eq(polygon[2] - polygon[1], Vector2(0, depth), Vector2.ONE * 0.001)
			var point: Vector2 = board.call("depth_project", Vector2(surface["cell"]), float(surface["height"]))
			assert_eq(board.call("order_cell_center_local", surface["cell"]), point)
		var a: Vector2 = board.call("depth_project", Vector2(9, 6), 0.0)
		var b: Vector2 = board.call("depth_project", Vector2(10, 6), 128.0)
		assert_almost_eq(b - a, Vector2(width, -rise), Vector2.ONE * 0.001, "the east stair rises; flat east remains horizontal")
		board.queue_redraw()
		await get_tree().process_frame
		assert_eq(Hash.of(_session.state), flat_hash)


func test_visible_surface_picking_refuses_void_and_tall_occluding_faces() -> void:
	await _mount()
	var board := _session.board_view.canvas
	for cell: Vector2i in [Vector2i(4, 7), Vector2i(11, 7), Vector2i(8, 6)]:
		var point: Vector2 = board.call("order_cell_center_local", cell)
		assert_eq(board.call("order_cell_at_local_point", point), cell)
	var void_point: Vector2 = board.call("order_cell_center_local", Vector2i(9, 5))
	assert_eq(board.call("order_cell_at_local_point", void_point), Vector2i(-1, -1))
	assert_eq(board.call("order_cell_at_local_point", Vector2(-20, -20)), Vector2i(-1, -1))
	var pillar: Dictionary = board.call("depth_solid_geometry", Vector2i(3, 3))
	var face: PackedVector2Array = pillar["front_face"]
	var face_point := (face[0] + face[1] + face[2] + face[3]) * 0.25
	assert_eq(board.call("order_cell_at_local_point", face_point), Vector2i(-1, -1), "a column face cannot pick the floor behind it")
	assert_true(board.call("_depth_asset_has_ink", "pillar", Vector2(215, 178.75), Vector2(215, 125)),
		"the production atlas has an opaque upper shaft above the source blocker prism")
	assert_eq(board.call("order_cell_at_local_point", Vector2(215, 125)), Vector2i(-1, -1),
		"the visible upper shaft cannot select the floor behind it")
	assert_false(board.call("_depth_asset_has_ink", "pillar", Vector2(215, 178.75), Vector2(206, 125)))
	assert_eq(board.call("order_cell_at_local_point", Vector2(206, 125)), Vector2i(3, 1),
		"transparent atlas margin does not replace its visible silhouette with a rectangle")
	assert_true((board.call("depth_solid_geometry", Vector2i(9, 5)) as Dictionary).is_empty())


func test_depth_actor_picking_scales_with_visible_head_body_and_outside_boundary() -> void:
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		await _action()
		var board := _session.board_view.canvas
		var original := Hash.of(_session.state)
		var factor := dimensions.x / 640.0
		for fact: Dictionary in board.actor_facts:
			var actor_id := String(fact["unit_id"])
			var body: Rect2 = board.call("depth_actor_hit_rect", fact)
			assert_eq(board.call("_actor_at_local_point", Vector2(body.get_center().x, body.position.y + factor)), actor_id,
				"the rendered head can be selected at either native size")
			assert_eq(board.call("_actor_at_local_point", body.get_center()), actor_id)
			assert_eq(board.call("_actor_at_local_point", Vector2(body.end.x + factor, body.get_center().y)), "",
				"the hit area does not spill into a neighboring cell")
			if actor_id == "player" and dimensions.x == 1280:
				var foot: Vector2 = board.call("_actor_foot", fact)
				assert_eq(board.call("_actor_at_local_point", foot - Vector2(0, 50)), actor_id,
					"regression: a visible head was outside the old fixed 27px hit circle")
		assert_eq(Hash.of(_session.state), original, "selection queries remain presentation-only")


func test_absolute_height_projects_standing_flight_shadow_and_real_ray_contact() -> void:
	await _mount()
	await _action()
	var board := _session.board_view.canvas
	var before := Hash.of(_session.state)
	for fact: Dictionary in board.actor_facts:
		var actor: Dictionary = _session.state["actors"][String(fact["unit_id"])]
		var cell := Vector2i(int(actor["cell_x"]), int(actor["cell_y"]))
		var floor_point: Vector2 = board.call("order_cell_center_local", cell)
		assert_eq(board.call("_actor_foot", fact), floor_point)
		assert_eq(board.call("traversal_actor_marker", String(fact["unit_id"]))["foot"], floor_point)
	var geometry: Dictionary = board.call("board_projection_geometry")
	var low_ray: Vector2 = board.call("height_ray_point", Vector2(9, 6), 96.0)
	var across_ray: Vector2 = board.call("height_ray_point", Vector2(10, 6), 96.0)
	assert_almost_eq(across_ray - low_ray, Vector2(float(geometry["cell_size"]), 0), Vector2.ONE * 0.001,
		"a fixed-height shot does not inherit the floor it crosses")
	var raised_ray: Vector2 = board.call("height_ray_point", Vector2(10, 6), 224.0)
	assert_almost_eq(across_ray - raised_ray, Vector2(0, float(geometry["height_rise"])), Vector2.ONE * 0.001)
	var flight := {"lightness_phase": "air", "lightness_from_x": 8, "lightness_from_y": 5,
		"lightness_to_x": 11, "lightness_to_y": 5, "lightness_takeoff_tick": 100,
		"lightness_landing_tick": 118, "lightness_from_z": 0, "lightness_to_z": 128, "lightness_arc_z": 192}
	for tick: int in [99, 100, 109, 117, 118, 125]:
		var pose := Pose.pose_at(_session.state["board"], flight, tick)
		var point: Vector2 = board.call("traversal_pose_point", pose)
		assert_eq(point, board.call("depth_project", Vector2(float(pose["x_fp"]) / 128.0,
			float(pose["y_fp"]) / 128.0), float(pose["z"])))
		if tick <= 100:
			assert_eq(point, board.call("order_cell_center_local", Vector2i(8, 5)))
		elif tick >= 118:
			assert_eq(point, board.call("order_cell_center_local", Vector2i(11, 5)))
		else:
			var shadow: Vector2 = board.call("traversal_shadow_point", pose)
			assert_lt(point.y, shadow.y, "air is visibly above the receiving surface")
	var shot_tick := int(_session.state["spatial_tick"])
	var shot := {"x": 8, "y": 4, "dx": 1, "dy": 0, "owner_id": "player", "next_tick": shot_tick + 3,
		"ticks_per_cell": 6, "z0": 96, "dz": 0, "aim_distance_fp": 256, "travelled": 0}
	var projected := {"cell": [8, 4], "facing_x": 1, "facing_y": 0, "owner_id": "player",
		"next_tick": shot_tick + 3, "ticks_per_cell": 6, "z0": 96, "dz": 0,
		"aim_distance_fp": 256, "travelled": 0, "lightness_line": true}
	var contact := Spatial.projectile_contact(_session.state, shot)
	var motion: Dictionary = board.call("height_projectile_motion", projected)
	assert_true(contact["blocked"])
	assert_eq(motion["point_fp"], contact["point_fp"])
	assert_eq(motion["point"], board.call("depth_project", Vector2(8.5, 4), 96.0))
	assert_eq(Hash.of(_session.state), before)


func test_stair_sprite_interpolates_without_changing_midpoint_occupancy_or_cancel() -> void:
	await _mount()
	await _action()
	var board := _session.board_view.canvas
	var before := Hash.of(_session.state)
	var from: Vector2 = board.call("order_cell_center_local", Vector2i(9, 6))
	var to: Vector2 = board.call("order_cell_center_local", Vector2i(10, 6))
	for tick: int in [100, 109, 110, 111, 119, 120]:
		var display := _session.state.duplicate(true)
		var hero: Dictionary = display["actors"]["player"]
		var committed := tick >= 110
		hero.merge({"cell_x": 10 if committed else 9, "cell_y": 6, "is_moving": true,
			"move_from_x": 9, "move_from_y": 6, "move_to_x": 10, "move_to_y": 6,
			"move_start_tick": 100, "move_commit_tick": 110, "move_finish_tick": 120,
			"move_committed": committed}, true)
		display["spatial_tick"] = tick
		display["occupancy"] = [Grid.occupancy_entry([10 if committed else 9, 6], "player")]
		display["move_reservations"] = [] if committed else [Grid.occupancy_entry([10, 6], "player")]
		var display_hash := Hash.of(display)
		board.call("present_traversal_state", display, {})
		var marker: Dictionary = board.call("midpoint_actor_marker", "player")
		assert_eq(marker["current_point"], to if committed else from)
		assert_almost_eq(marker["sprite_point"], from.lerp(to, float(tick - 100) / 20.0), Vector2.ONE * 0.001)
		assert_eq(board.call("depth_actor_pose", "player")["source"], "visual_walk_interpolation")
		assert_eq(Hash.of(display), display_hash)
		hero["is_moving"] = false
		board.call("present_traversal_state", display, {})
		assert_eq(board.call("midpoint_actor_marker", "player")["sprite_point"], to if committed else from)
	_session._refresh()
	assert_eq(Hash.of(_session.state), before)


func test_native_depth_bodies_and_own_stack_clear_compact_hud_and_occluders_are_read_only() -> void:
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		await _action()
		var board := _session.board_view.canvas
		var hud: Control = _session.get("room_hud")
		var factor := dimensions.x / 640.0
		var canvas := Vector2(dimensions) / factor
		var bounds := Rect2(Vector2.ZERO, Vector2(dimensions))
		var blocked: Array[Rect2] = [Rect2(8, 8, 159, 40), hud.call("role_target_rect", canvas),
			hud.call("role_context_rect", canvas), hud.call("_room_diagnostic_rect", canvas),
			hud.call("height_pause_rect", canvas), Rect2(0, canvas.y - 27, canvas.x, 27)]
		for control: Control in [_session.get("_room_pause"), _session.get("_room_exit")]:
			blocked.append(Rect2(control.position / factor, control.size / factor))
		var original := Hash.of(_session.state)
		for cell: Vector2i in [Vector2i(0, 6), Vector2i(0, 7), Vector2i(1, 1), Vector2i(8, 1),
				Vector2i(10, 1), Vector2i(12, 1), Vector2i(1, 8), Vector2i(8, 8), Vector2i(10, 8),
				Vector2i(12, 8), Vector2i(9, 6), Vector2i(10, 6)]:
			var display := _session.state.duplicate(true)
			display["actors"]["player"]["cell_x"] = cell.x
			display["actors"]["player"]["cell_y"] = cell.y
			board.call("present_traversal_state", display, {})
			var stack: Dictionary = board.call("prepared_card_stack_facts")
			var foot: Vector2 = stack["foot"]
			var body_size: Vector2 = board.call("_room_character_size")
			var body := Rect2(foot - Vector2(body_size.x * 0.5, body_size.y), body_size)
			assert_true(bounds.encloses(body))
			assert_true(bounds.encloses(stack["bounds"]))
			for obstacle: Rect2 in blocked:
				var scaled := Rect2(obstacle.position * factor, obstacle.size * factor)
				assert_false(body.intersects(scaled), "body at %s clears HUD" % str(cell))
				assert_false((stack["bounds"] as Rect2).intersects(scaled), "stack at %s clears HUD" % str(cell))
			var projection_hash := Hash.of(display)
			var occlusion: Dictionary = board.call("depth_occlusion_facts", Vector2i(3, 3), bounds)
			assert_true(occlusion["base_opaque"])
			assert_gte((occlusion["protected_cues"]["player"] as Array).size(), 2, "cutaway includes the owner's overhead stack")
			assert_eq(Hash.of(display), projection_hash)
		_session._refresh()
		board.queue_redraw()
		await get_tree().process_frame
		assert_eq(Hash.of(_session.state), original)


func test_production_atlas_regions_use_ground_anchors_and_uniform_declared_scale() -> void:
	await _mount()
	var board := _session.board_view.canvas
	var geometry: Dictionary = board.call("board_projection_geometry")
	var foot: Vector2 = board.call("order_cell_center_local", Vector2i(3, 3))
	assert_not_null(board.get("_depth_atlas"), "the reviewed production atlas is required")
	for name: String in ["pillar", "rear_wall", "crate", "desk", "support_face"]:
		var entry: Dictionary = board.call("_depth_region", name)
		assert_false(entry.is_empty(), name + " has provenance-bound geometry")
		if entry.is_empty():
			continue
		var rect: Rect2 = board.call("_depth_asset_rect", name, foot)
		var source: Array = entry["rect"]
		var anchor: Array = entry["ground_anchor"]
		var factor := float(geometry["cell_size"]) / float(entry["source_pixels_per_cell"])
		assert_almost_eq(rect.size, Vector2(source[2], source[3]) * factor, Vector2.ONE * 0.001,
			name + " keeps its authored aspect ratio")
		assert_almost_eq(rect.position + Vector2(anchor[0], anchor[1]) * factor, foot, Vector2.ONE * 0.001)
	assert_true((board.call("_depth_region", "stairs_x_up") as Dictionary).is_empty(),
		"rejected skew stairs cannot silently replace the data-projected steps")


func _capture_readability_pose(counter: bool) -> Dictionary:
	# Copied public poses from native_1280_run_01, not a replay/save fixture:
	# manual_counter_confirmed tick82/hash f276a6084c0b8f73...;
	# manual_archer_aim_read tick366/hash 4eca5abfa0c50e54....
	var display := _session.state.duplicate(true)
	display["spatial_tick"] = 82 if counter else 366
	var placements := {"player": Vector2i(6, 7) if counter else Vector2i(10, 3),
		"looter": Vector2i(7, 7) if counter else Vector2i(8, 6),
		"gallery_archer": Vector2i(10, 6) if counter else Vector2i(10, 1)}
	for actor_id: String in placements:
		var actor: Dictionary = display["actors"][actor_id]
		var cell: Vector2i = placements[actor_id]
		actor.merge({"cell_x": cell.x, "cell_y": cell.y, "is_moving": false,
			"action_phase": "idle", "lightness_phase": "idle"}, true)
	display["actors"]["player"]["deck_state"]["prepared"] = ["escort_hero_hantan_01", "escort_hero_liuye_02"]
	if counter:
		display["actors"]["player"].merge({"action_phase": "active", "action_facing_x": 1,
			"action_facing_y": 0, "action_start_tick": 69}, true)
		display["actors"]["looter"].merge({"action_phase": "hard_cc", "hard_cc_until_tick": 105,
			"action_facing_x": -1, "action_facing_y": 0, "action_start_tick": 68}, true)
		display["actors"]["gallery_archer"].merge({"is_moving": true,
			"move_from_x": 10, "move_from_y": 5, "move_to_x": 10, "move_to_y": 6,
			"move_start_tick": 68, "move_finish_tick": 86, "move_commit_tick": 77,
			"move_committed": true}, true)
	else:
		display["actors"]["gallery_archer"].merge({"action_phase": "windup",
			"action_shape": "line_projectile", "action_start_tick": 365,
			"action_windup_ticks": 14, "action_can_counter": false,
			"action_facing_x": 0, "action_facing_y": 1}, true)
	return display


func test_north_archer_body_remains_clear_of_own_overhead_stack_at_both_sizes() -> void:
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		await _action()
		var board := _session.board_view.canvas
		var original := Hash.of(_session.state)
		var display := _capture_readability_pose(false)
		var display_hash := Hash.of(display)
		_session.board_view.present_battle(display)
		board.call("present_traversal_state", display, {})
		var stack: Dictionary = board.call("prepared_card_stack_facts")
		assert_true(stack["visible"])
		assert_eq((stack["cards"] as Array).size(), 2, "the cue is moved, never hidden or reduced")
		assert_ne(float(stack["horizontal_shift"]), 0.0, "the recorded north-archer overlap needs an offset")
		assert_true((board.call("_room_geometry")["play_safe_rect"] as Rect2).encloses(stack["bounds"]))
		for body: Dictionary in board.call("_depth_live_body_rects"):
			assert_false((stack["bounds"] as Rect2).intersects(body["rect"]), String(body["actor_id"]) + " body stays readable")
			if body["actor_id"] == "player":
				assert_lt((stack["bounds"] as Rect2).end.y, (body["rect"] as Rect2).position.y, "stack stays above its owner")
		assert_eq((stack["cards"] as Array).map(func(card: Dictionary) -> String: return card["instance_id"]),
			display["actors"]["player"]["deck_state"]["prepared"], "placement cannot change the order")
		assert_eq(board.call("prepared_card_stack_facts"), stack, "stable local candidates do not drift between queries")
		assert_eq(Hash.of(display), display_hash)
		assert_eq(Hash.of(_session.state), original)


func test_adjacent_counter_phase_labels_clear_each_other_stack_and_projected_bodies() -> void:
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		await _action()
		var board := _session.board_view.canvas
		var original := Hash.of(_session.state)
		var display := _capture_readability_pose(true)
		var display_hash := Hash.of(display)
		_session.board_view.present_battle(display)
		board.call("present_traversal_state", display, {})
		board.queue_redraw()
		await get_tree().process_frame
		var labels: Array = board.call("depth_phase_label_facts")
		assert_eq(labels.size(), 2, "both recorded local action meanings remain visible")
		assert_eq(labels.map(func(label: Dictionary) -> String: return label["actor_id"]), ["looter", "player"])
		assert_eq(labels.map(func(label: Dictionary) -> String: return label["text"]), ["受制", "出招"])
		var stack: Dictionary = board.call("prepared_card_stack_facts")
		for index: int in range(labels.size()):
			var rect: Rect2 = labels[index]["rect"]
			assert_true((board.call("_room_geometry")["play_safe_rect"] as Rect2).encloses(rect))
			assert_false(rect.intersects(stack["bounds"]), "phase copy clears the own queue")
			for body: Dictionary in board.call("_depth_live_body_rects"):
				assert_false(rect.intersects(body["rect"]), "phase copy clears " + String(body["actor_id"]))
			for other: int in range(index):
				assert_false(rect.intersects(labels[other]["rect"]), "adjacent phase labels have separate reading space")
		board.actor_facts.reverse()
		board.queue_redraw()
		await get_tree().process_frame
		assert_eq(board.call("depth_phase_label_facts"), labels, "source actor IDs settle order independently of draw order")
		assert_eq(Hash.of(display), display_hash)
		assert_eq(Hash.of(_session.state), original)


func test_pause_copy_is_two_measured_lines_inside_its_plaque_at_both_sizes() -> void:
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		var hud: Control = _session.get("room_hud")
		var factor := dimensions.x / 640.0
		for controller: bool in [true, false]:
			var copy: Dictionary = hud.call("depth_pause_copy_facts", Vector2(dimensions) / factor, controller)
			assert_eq((copy["lines"] as Array).size(), 2)
			assert_eq(copy["lines"][1]["text"], "Start 继续" if controller else "Space 继续")
			for line: Dictionary in copy["lines"]:
				assert_true((copy["rect"] as Rect2).encloses(line["bounds"]), "font-measured copy cannot wrap outside the plaque")
			assert_false((copy["lines"][0]["bounds"] as Rect2).intersects(copy["lines"][1]["bounds"]))


func _tap_depth_pad(button_index: JoyButton) -> void:
	var event := InputEventJoypadButton.new()
	event.device = 0
	event.button_index = button_index
	event.pressed = true
	_viewport.push_input(event, true)
	await get_tree().process_frame
	event = event.duplicate() as InputEventJoypadButton
	event.pressed = false
	_viewport.push_input(event, true)
	await get_tree().process_frame
	await get_tree().process_frame


func _depth_focus_round_trip() -> void:
	_session.notification(NOTIFICATION_APPLICATION_FOCUS_OUT)
	assert_true(_session.paused)
	assert_false(_session.draft_panel.is_visible_in_tree())
	_session.notification(NOTIFICATION_APPLICATION_FOCUS_IN)
	await get_tree().process_frame
	await get_tree().process_frame
	assert_false(_session.paused)
	assert_true(_session.draft_panel.is_visible_in_tree())


func test_real_periodic_draft_recovers_focus_order_navigation_and_held_accept_safely() -> void:
	await _mount()
	await _action()
	# Advance the real reducer through its authored periodic draw. No phase,
	# candidate, tick, deck or RNG field is forged to create the regression.
	var expected_draft_tick := int(_session.state["next_draft_tick"])
	while String(_session.state["phase"]) == "action" \
			and String(_session.state["terminal_result"]).is_empty() \
			and int(_session.state["combat_tick"]) <= expected_draft_tick:
		_session._advance_tick()
	assert_eq(String(_session.state["phase"]), "draft", "real periodic offer must open before terminal")
	if String(_session.state["phase"]) != "draft":
		return
	assert_eq(int(_session.state["combat_tick"]), expected_draft_tick,
		"periodic draft opens at the factory-authored boundary")
	var draft := _session.draft_panel
	var offered := draft.candidate_instances.duplicate()
	assert_eq(offered.size(), 5)
	for index: int in [0, 1]:
		draft.candidate_control(String(offered[index]), "toggle").grab_focus()
		await _tap_depth_pad(JOY_BUTTON_A)
	# Exercise the real reorder button, then focus an ordinary offered card.
	draft.candidate_control(String(offered[0]), "down").grab_focus()
	await _tap_depth_pad(JOY_BUTTON_A)
	var proposed := draft.selected_instances.duplicate()
	assert_eq(proposed, [String(offered[1]), String(offered[0])])
	var original := Hash.of(_session.state)
	var transcript := Hash.of(_session.replay_transcript)
	var chosen := draft.candidate_control(String(offered[2]), "toggle")
	chosen.grab_focus()
	await _depth_focus_round_trip()
	assert_eq(_viewport.gui_get_focus_owner(), chosen, "OS resume restores the same valid offer")
	assert_eq(draft.candidate_instances, offered)
	assert_eq(draft.selected_instances, proposed, "the local ordered proposal survives hiding")
	await _tap_depth_pad(JOY_BUTTON_DPAD_RIGHT)
	assert_eq(_viewport.gui_get_focus_owner(), draft.candidate_control(String(offered[3]), "toggle"),
		"ordinary Dpad navigation works immediately after focus recovery")
	var reorder := draft.candidate_control(String(proposed[0]), "down")
	reorder.grab_focus()
	await _depth_focus_round_trip()
	assert_eq(_viewport.gui_get_focus_owner(), reorder, "same-draft order control identity survives")
	var confirm := draft.get("_confirm") as Button
	confirm.grab_focus()
	_session.notification(NOTIFICATION_APPLICATION_FOCUS_OUT)
	_held_accept = InputEventJoypadButton.new()
	_held_accept.device = 0
	_held_accept.button_index = JOY_BUTTON_A
	_held_accept.pressed = true
	Input.parse_input_event(_held_accept)
	Input.flush_buffered_events()
	assert_true(Input.is_action_pressed("ui_accept"))
	_session.notification(NOTIFICATION_APPLICATION_FOCUS_IN)
	await get_tree().process_frame
	await get_tree().process_frame
	assert_eq(_viewport.gui_get_focus_owner(), confirm, "confirmation focus is restored without activating it")
	assert_true(bool(_session.get("_depth_draft_accept_blocked_until_release")))
	_viewport.push_input(_held_accept, true)
	await get_tree().process_frame
	var released := _held_accept.duplicate() as InputEventJoypadButton
	released.pressed = false
	Input.parse_input_event(released)
	Input.flush_buffered_events()
	_viewport.push_input(released, true)
	_held_accept = null
	await get_tree().process_frame
	assert_false(bool(_session.get("_depth_draft_accept_blocked_until_release")))
	assert_eq(draft.selected_instances, proposed)
	assert_eq(Hash.of(_session.state), original, "loss/resume, navigation and held accept write no battle/RNG state")
	assert_eq(Hash.of(_session.replay_transcript), transcript, "no accidental draft command enters replay")
	await _tap_depth_pad(JOY_BUTTON_A)
	assert_eq(String(_session.state["phase"]), "action", "a fresh accept after release commits normally")
	assert_eq(_session.state["actors"]["player"]["deck_state"]["prepared"], proposed)


func test_focus_recovery_waits_for_other_pause_owner_before_restoring_draft() -> void:
	await _mount(Vector2i(1280, 720))
	var draft := _session.draft_panel
	var chosen := draft.candidate_control(String(draft.candidate_instances[2]), "toggle")
	chosen.grab_focus()
	var original := Hash.of(_session.state)
	_session.notification(NOTIFICATION_APPLICATION_FOCUS_OUT)
	_session._set_pause_reason("help", true)
	_session.notification(NOTIFICATION_APPLICATION_FOCUS_IN)
	await get_tree().process_frame
	assert_true(_session.paused)
	assert_false(draft.is_visible_in_tree())
	_session._set_pause_reason("help", false)
	await get_tree().process_frame
	await get_tree().process_frame
	assert_false(_session.paused)
	assert_eq(_viewport.gui_get_focus_owner(), chosen)
	assert_eq(Hash.of(_session.state), original)


func test_accept_released_while_inactive_does_not_swallow_first_fresh_accept() -> void:
	await _mount()
	var draft := _session.draft_panel
	var first := String(draft.candidate_instances[0])
	draft.candidate_control(first, "toggle").grab_focus()
	await _tap_depth_pad(JOY_BUTTON_A)
	assert_eq(draft.selected_instances, [first])
	var confirm := draft.get("_confirm") as Button
	confirm.grab_focus()
	var original := Hash.of(_session.state)
	var transcript := Hash.of(_session.replay_transcript)
	# Simulate a held accept at focus-OUT, then an input-state release while the
	# inactive GUI receives no release event. Recovery must reconcile that gap.
	Input.action_press("ui_accept")
	_session.notification(NOTIFICATION_APPLICATION_FOCUS_OUT)
	assert_true(bool(_session.get("_depth_draft_accept_blocked_until_release")))
	Input.action_release("ui_accept")
	assert_false(Input.is_action_pressed("ui_accept"))
	assert_true(bool(_session.get("_depth_draft_accept_blocked_until_release")),
		"no GUI callback has consumed a release while inactive")
	_session.notification(NOTIFICATION_APPLICATION_FOCUS_IN)
	await get_tree().process_frame
	await get_tree().process_frame
	assert_eq(_viewport.gui_get_focus_owner(), confirm)
	assert_false(bool(_session.get("_depth_draft_accept_blocked_until_release")),
		"the unheld focus-recovery boundary clears only the stale guard")
	assert_eq(draft.selected_instances, [first])
	assert_eq(Hash.of(_session.state), original)
	assert_eq(Hash.of(_session.replay_transcript), transcript)
	await _tap_depth_pad(JOY_BUTTON_A)
	assert_eq(String(_session.state["phase"]), "action", "the very first fresh A commits normally")
	assert_eq(_session.state["actors"]["player"]["deck_state"]["prepared"], [first])
