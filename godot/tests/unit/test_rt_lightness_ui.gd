extends GutTest
## Real scene + canonical command progression. This is synthetic, not human feel.

const SCENE = preload("res://labs/combat_rt_lab/demo/rt_escort_traversal_detached.tscn")
const Hash = preload("res://core/state_hash.gd")
const Pose = preload("res://labs/combat_rt_lab/runtime/rt_traversal_geometry.gd")
const Deck = preload("res://labs/combat_rt_lab/runtime/deck_rules.gd")
const Spatial = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")
var _viewport: SubViewport
var _session: RtBattleSession


func after_each() -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
	await get_tree().process_frame


func _mount(viewport_size: Vector2i = Vector2i(640, 360)) -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
		await get_tree().process_frame
	_viewport = SubViewport.new()
	_viewport.size = viewport_size
	_viewport.disable_3d = true
	_viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_viewport)
	_session = SCENE.instantiate()
	# Public factory probe verified this seed with the fixed battle ID; no deck
	# entries or live RNG cursors are modified to place a card in the offers.
	_session.preview_seed = 2813
	_session.preview_battle_id = "rt.battle.escort_traversal_2814"
	_session.scenario_id = "rt.scenario.escort_traversal_measure_lightness_v1"
	_viewport.add_child(_session)
	_session.set_process(false)
	_session.set_physics_process(false)
	for _frame: int in range(3):
		await get_tree().process_frame


func _jump_offer() -> String:
	var deck: Dictionary = _session.state["actors"]["player"]["deck_state"]
	for instance: String in deck["candidates"]:
		var skill: Dictionary = _session.state["skills"][deck["skill_by_instance"][instance]]
		if String(skill.get("shape", "")) == "lightness_link":
			return instance
	return ""


func _enter_action() -> String:
	var jump := _jump_offer()
	assert_false(jump.is_empty(), "the authored initial five-offer fixture includes the traversal card")
	if jump.is_empty():
		return ""
	var selected: Array = [jump]
	for instance: String in _session.state["actors"]["player"]["deck_state"]["candidates"]:
		if instance != jump and selected.size() < 3:
			selected.append(instance)
	_session._on_draft_confirmation(selected)
	_session.set_process(false)
	_session.set_physics_process(false)
	var focus := _viewport.gui_get_focus_owner()
	if focus != null:
		focus.release_focus()
	_session._release_unheld_action_blocks()
	await get_tree().process_frame
	assert_eq(String(_session.state["phase"]), "action")
	return jump


func test_draft_traversal_purpose_cost_and_actual_bounds_at_native_sizes() -> void:
	for viewport_size: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(viewport_size)
		var before := Hash.of(_session.state)
		var jump := _jump_offer()
		assert_false(jump.is_empty())
		if jump.is_empty():
			return
		_session.draft_panel.call("_set_room_focus", jump)
		await get_tree().process_frame
		var purpose: Label = _session.draft_panel.get("_purpose")
		var detail: Label = _session.draft_panel.get("_preview_detail")
		assert_true(purpose.text.contains("跨渠登廊"))
		assert_true(purpose.text.contains("首位出招"))
		assert_true(detail.text.contains("气 8"))
		assert_true(detail.text.contains("起势 12 / 腾空 18 / 落地收势 12刻"))
		assert_false(detail.text.contains("基伤"), "traversal is not presented as a zero-damage melee skill")
		var draft_rect := _session.draft_panel.get_global_rect()
		var confirm: Button = _session.draft_panel.get("_confirm")
		assert_true(Rect2(Vector2.ZERO, Vector2(viewport_size)).encloses(draft_rect))
		assert_true(draft_rect.encloses(confirm.get_global_rect()))
		assert_lte(draft_rect.end.y, viewport_size.y - 27.0 * viewport_size.x / 640.0)
		assert_eq(Hash.of(_session.state), before, "focused card copy/layout is a local proposal")


func test_void_is_open_art_without_wall_plinth_or_standing_pick_and_stairs_remain() -> void:
	await _mount()
	if (await _enter_action()).is_empty():
		return
	var canvas := _session.board_view.canvas
	var before := Hash.of(_session.state)
	assert_true(canvas.call("traversal_void_cell", Vector2i(9, 5)))
	assert_false(canvas.call("_is_wall_cell", Vector2i(9, 5)))
	assert_true((canvas.call("height_wall_plinth", Vector2i(9, 5)) as Dictionary).is_empty())
	var void_point: Vector2 = canvas.call("order_cell_center_local", Vector2i(9, 5))
	assert_eq(canvas.call("order_cell_at_local_point", void_point), Vector2i(-1, -1))
	for cell: Vector2i in [Vector2i(9, 2), Vector2i(10, 2), Vector2i(9, 3), Vector2i(10, 3),
			Vector2i(9, 6), Vector2i(10, 6), Vector2i(9, 7), Vector2i(10, 7)]:
		var point: Vector2 = canvas.call("order_cell_center_local", cell)
		assert_eq(canvas.call("order_cell_at_local_point", point), cell)
	assert_eq((canvas.get("_traversal_textures") as Dictionary).size(), 6)
	canvas.queue_redraw()
	await get_tree().process_frame
	assert_eq(Hash.of(_session.state), before)


func test_explicit_link_command_and_shared_preview_start_without_actor_target() -> void:
	await _mount()
	var jump := await _enter_action()
	if jump.is_empty():
		return
	var before := Hash.of(_session.state)
	var preview := Deck.preview_lightness(_session.state, "player", jump, "escort_drain_east_v1")
	var context: Dictionary = _session.call("project_traversal_context", _session.state)
	assert_true(preview["ok"])
	if not bool(preview["ok"]):
		return
	assert_eq(context["legal"], preview["ok"])
	assert_eq(context["from_cell"], [8, 5])
	assert_eq(context["to_cell"], [11, 5])
	assert_eq(context["qi_cost"], preview["qi_cost"])
	var command: Dictionary = _session.call("_traversal_command", jump)
	assert_eq(command["schema_version"], 2)
	assert_eq(command["kind"], "play_prepared")
	assert_eq(command["payload"], {"card_instance_id": jump, "link_id": "escort_drain_east_v1"})
	assert_false(command["payload"].has("target_id"))
	assert_eq(Hash.of(_session.state), before)
	var qi: int = _session.state["actors"]["player"]["stats"]["qi"]
	_session._submit_card_command("play_prepared", jump)
	assert_eq(_session.state["actors"]["player"]["lightness_phase"], "startup")
	assert_eq(_session.state["actors"]["player"]["stats"]["qi"], qi - 8)
	assert_eq(_session.state["actors"]["player"]["deck_state"]["in_flight"], [jump])


func test_live_air_pose_shadow_and_phase_countdown_freeze_while_rendering_paused() -> void:
	await _mount()
	var jump := await _enter_action()
	if jump.is_empty():
		return
	_session._submit_card_command("play_prepared", jump)
	assert_eq(_session.state["actors"]["player"]["lightness_phase"], "startup")
	if String(_session.state["actors"]["player"]["lightness_phase"]) != "startup":
		return
	var canvas := _session.board_view.canvas
	var seen: Dictionary = {}
	for _step: int in range(50):
		var hero: Dictionary = _session.state["actors"]["player"]
		var phase := String(hero["lightness_phase"])
		if phase != "idle":
			var before := Hash.of(_session.state)
			var pose := Pose.pose_at(_session.state["board"], hero, int(_session.state["spatial_tick"]))
			var marker: Dictionary = canvas.call("traversal_actor_marker", "player")
			var context: Dictionary = _session.call("project_traversal_context", _session.state)
			assert_eq(context["pose"], pose)
			assert_eq(marker["standing_outline"], not pose["airborne"])
			var expected: Vector2 = canvas.call("height_ray_point", Vector2(float(pose["x_fp"]) / 128.0,
				float(pose["y_fp"]) / 128.0), float(pose["z"]))
			assert_eq(marker["foot"], expected)
			if phase == "air" and int(pose["z"]) > 128:
				assert_gt((marker["shadow"] as Vector2).y, expected.y, "air body separates from the path shadow")
				assert_eq([hero["cell_x"], hero["cell_y"]], [8, 5],
					"rendered air position does not follow the last-ground canonical anchor")
				_session.paused = true
				_session._refresh()
				var paused_context: Dictionary = _session.get("_traversal_context")
				for _frame: int in range(3):
					await get_tree().process_frame
				assert_eq(Hash.of(_session.state), before)
				assert_eq(_session.get("_traversal_context")["remaining"], paused_context["remaining"])
				assert_eq(canvas.call("traversal_actor_marker", "player")["foot"], expected)
				_session.paused = false
				_session._refresh()
			seen[phase] = true
			canvas.queue_redraw()
			await get_tree().process_frame
			assert_eq(Hash.of(_session.state), before, "body, arc, shadow and HUD are read-only")
		_session._advance_tick()
	assert_true(seen.has("startup"))
	assert_true(seen.has("air"))
	assert_true(seen.has("recovery"))
	assert_eq([_session.state["actors"]["player"]["cell_x"], _session.state["actors"]["player"]["cell_y"]], [11, 5])


func test_context_queue_diagnostic_and_pause_leave_jump_bodies_clear_at_both_sizes() -> void:
	for viewport_size: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(viewport_size)
		if (await _enter_action()).is_empty():
			return
		var before := Hash.of(_session.state)
		var hud: Control = _session.get("room_hud")
		var canvas := _session.board_view.canvas
		var factor := float(viewport_size.x) / 640.0
		var logical_size := Vector2(viewport_size) / factor
		var context: Rect2 = hud.call("traversal_context_rect", logical_size)
		var pause_rect: Rect2 = hud.call("height_pause_rect", logical_size)
		var diagnostic: Rect2 = hud.call("_room_diagnostic_rect", logical_size)
		var footer := Rect2(0, logical_size.y - 27, logical_size.x, 27)
		assert_false(context.intersects(diagnostic))
		assert_false(context.intersects(footer))
		for index: int in range(3):
			var slot: Rect2 = hud.call("_room_prepared_slot_rect", index, logical_size)
			assert_false(slot.intersects(context))
			assert_false(slot.intersects(diagnostic))
		for cell: Vector2i in [Vector2i(8, 5), Vector2i(11, 5), Vector2i(12, 5)]:
			var foot: Vector2 = canvas.call("order_cell_center_local", cell)
			foot = canvas.get_global_transform() * foot / factor
			var w: float = canvas.call("_room_geometry")["half_width"] / factor
			var body := Rect2(foot - Vector2(w * 0.47, w * 1.4), Vector2(w * 0.94, w * 1.4))
			assert_false(body.intersects(context))
			assert_false(body.intersects(pause_rect))
		assert_eq(Hash.of(_session.state), before)


func test_m3_projectile_view_uses_sampled_fixedpoint_motion_and_shared_contact() -> void:
	await _mount()
	if (await _enter_action()).is_empty():
		return
	var canvas := _session.board_view.canvas
	var before := Hash.of(_session.state)
	var tick := int(_session.state["spatial_tick"])
	var shot := {"x": 8, "y": 4, "dx": 1, "dy": 0, "owner_id": "player",
		"next_tick": tick + 1, "ticks_per_cell": 6, "z0": 96, "dz": 0,
		"aim_distance_fp": 256, "travelled": 0}
	var projected := {"cell": [8, 4], "facing_x": 1, "facing_y": 0, "owner_id": "player",
		"next_tick": tick + 1, "ticks_per_cell": 6, "z0": 96, "dz": 0,
		"aim_distance_fp": 256, "travelled": 0, "lightness_line": true}
	var contact := Spatial.projectile_contact(_session.state, shot)
	var visual: Dictionary = canvas.call("height_projectile_motion", projected)
	assert_eq(visual["point_fp"], contact["point_fp"])
	var expected: Vector2 = canvas.call("height_ray_point", Vector2(float(contact["point_fp"][0]) / 128.0,
		float(contact["point_fp"][1]) / 128.0), float(contact["point_fp"][2]))
	assert_eq(visual["point"], expected)
	assert_eq(Hash.of(_session.state), before)
