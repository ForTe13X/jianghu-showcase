extends GutTest
## M4 render projections and layout. Synthetic fixtures do not certify controller feel.

const SCENE = preload("res://labs/combat_rt_lab/demo/rt_escort_roles_detached.tscn")
const Hash = preload("res://core/state_hash.gd")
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
	_viewport.add_child(_session)
	_session.set_process(false)
	_session.set_physics_process(false)
	for _frame: int in range(3):
		await get_tree().process_frame


func _enter_action() -> void:
	var selected: Array = []
	for instance: String in _session.state["actors"]["player"]["deck_state"]["candidates"]:
		if selected.size() < 3:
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


func test_real_room_draft_and_role_hud_fit_both_native_sizes_without_changing_state() -> void:
	for viewport_size: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(viewport_size)
		assert_false(_session.state.is_empty())
		if _session.state.is_empty():
			return
		var before := Hash.of(_session.state)
		var draft_rect := _session.draft_panel.get_global_rect()
		var confirm: Button = _session.draft_panel.get("_confirm")
		assert_true(Rect2(Vector2.ZERO, Vector2(viewport_size)).encloses(draft_rect))
		assert_true(draft_rect.encloses(confirm.get_global_rect()))
		assert_lte(draft_rect.end.y, viewport_size.y - 27.0 * viewport_size.x / 640.0)
		assert_eq(Hash.of(_session.state), before, "draft drawing leaves RNG/deck and all canonical facts alone")
		await _enter_action()
		before = Hash.of(_session.state)
		var hud: Control = _session.get("room_hud")
		for actor_id: String in ["looter", "gallery_archer"]:
			# Target selection is presentation focus, not an input/interaction claim.
			_session.set("_target_id", actor_id)
			_session._refresh()
			var summary: Dictionary = hud.call("role_target_summary")
			assert_eq(summary["actor_id"], actor_id)
			assert_eq(summary["name"], _session.actor_display_names[actor_id])
			assert_eq(summary["hp"], _session.state["actors"][actor_id]["stats"]["hp"])
			assert_eq(summary["role"], "近战守门" if actor_id == "looter" else "回廊远射")
		await get_tree().process_frame
		assert_eq(Hash.of(_session.state), before, "HUD role/status and local target focus cannot change battle state")


func test_context_queue_buttons_and_pause_leave_initial_bodies_clear_at_both_sizes() -> void:
	for viewport_size: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(viewport_size)
		await _enter_action()
		var before := Hash.of(_session.state)
		var hud: Control = _session.get("room_hud")
		var board := _session.board_view.canvas
		var factor := float(viewport_size.x) / 640.0
		var logical_size := Vector2(viewport_size) / factor
		var context: Rect2 = hud.call("role_context_rect", logical_size)
		var target: Rect2 = hud.call("role_target_rect", logical_size)
		var pause: Rect2 = hud.call("height_pause_rect", logical_size)
		var diagnostic: Rect2 = hud.call("_room_diagnostic_rect", logical_size)
		var footer := Rect2(0, logical_size.y - 27, logical_size.x, 27)
		var pause_button: Control = _session.get("_room_pause")
		var exit_button: Control = _session.get("_room_exit")
		assert_false(target.intersects(Rect2(pause_button.position / factor, pause_button.size / factor)))
		assert_false(target.intersects(Rect2(exit_button.position / factor, exit_button.size / factor)))
		assert_false(context.intersects(diagnostic))
		assert_false(context.intersects(footer))
		for index: int in range(3):
			var slot: Rect2 = hud.call("_room_prepared_slot_rect", index, logical_size)
			assert_false(slot.intersects(context))
			assert_false(slot.intersects(diagnostic))
		for actor_value: Variant in _session.state["actors"].values():
			var actor: Dictionary = actor_value
			var foot: Vector2 = board.call("order_cell_center_local", Vector2i(int(actor["cell_x"]), int(actor["cell_y"])))
			foot = board.get_global_transform() * foot / factor
			var width: float = float(board.call("_room_geometry")["half_width"]) / factor
			var body := Rect2(foot - Vector2(width * 0.47, width * 1.4), Vector2(width * 0.94, width * 1.4))
			assert_false(body.intersects(context))
			assert_false(body.intersects(target))
			assert_false(body.intersects(pause))
		assert_eq(Hash.of(_session.state), before)


func test_committed_ground_melee_direction_and_wall_stopped_height_ray_are_read_only() -> void:
	await _mount()
	await _enter_action()
	var before := Hash.of(_session.state)
	var board := _session.board_view.canvas
	# Projection-only fixture: the live reducer state stays unchanged. Cardinal
	# floor cells and the tall wall are the actual inherited authored room geometry.
	var display := _session.state.duplicate(true)
	var gate: Dictionary = display["actors"]["looter"]
	gate["cell_x"] = 8
	gate["cell_y"] = 5
	gate["action_phase"] = "windup"
	gate["action_shape"] = "single_adjacent"
	gate["action_range"] = 1
	gate["action_facing_x"] = 0
	gate["action_facing_y"] = 1
	gate["facing_x"] = -1
	gate["facing_y"] = 0
	board.call("present_traversal_state", display, {})
	assert_eq(board.call("roles_melee_threat_cells", "looter"), [Vector2i(8, 6)],
		"the committed footprint follows action facing, not a later live facing")
	gate["action_facing_x"] = 1
	gate["action_facing_y"] = 0
	board.call("present_traversal_state", display, {})
	assert_true((board.call("roles_melee_threat_cells", "looter") as Array).is_empty(),
		"the nonstanding drain is not shown as a valid grounded melee cell")
	gate["action_phase"] = "recovery"
	board.call("present_traversal_state", display, {})
	assert_true((board.call("roles_melee_threat_cells", "looter") as Array).is_empty())
	var archer: Dictionary = display["actors"]["gallery_archer"]
	archer["cell_x"] = 12
	archer["cell_y"] = 4
	archer["action_phase"] = "windup"
	archer["action_shape"] = "line_projectile"
	archer["action_range"] = 6
	archer["action_facing_x"] = -1
	archer["action_facing_y"] = 0
	archer["facing_x"] = 1
	archer["facing_y"] = 0
	archer["action_aim_z"] = 224
	archer["action_aim_distance_fp"] = 512
	display["actors"] = {"gallery_archer": archer}
	display["occupancy"] = []
	board.call("present_traversal_state", display, {})
	var segments: Array = board.call("roles_windup_segments", "gallery_archer")
	assert_false(segments.is_empty())
	if segments.is_empty():
		return
	assert_true(segments.back()["blocked"], "the visible ray ends on the authored high wall")
	assert_eq(segments.back()["to_fp"], [1216, 512, 224])
	assert_eq(segments.back()["target_id"], "")
	archer["action_phase"] = "recovery"
	board.call("present_traversal_state", display, {})
	assert_true((board.call("roles_windup_segments", "gallery_archer") as Array).is_empty(),
		"a released/recovering actor never leaves a speculative permanent aim ray")
	archer["action_phase"] = "windup"
	display["terminal_result"] = "enemy_win"
	board.call("present_traversal_state", display, {})
	assert_true((board.call("roles_windup_segments", "gallery_archer") as Array).is_empty(),
		"published terminal state does not redraw a cancelled foreground threat")
	_session._refresh()
	board.queue_redraw()
	await get_tree().process_frame
	assert_eq(Hash.of(_session.state), before)


func test_counter_status_uses_committed_half_open_window_and_target_health() -> void:
	await _mount()
	await _enter_action()
	var before := Hash.of(_session.state)
	var hud: Control = _session.get("room_hud")
	var display := _session.state.duplicate(true)
	var actor: Dictionary = display["actors"]["looter"]
	actor["action_phase"] = "windup"
	actor["action_start_tick"] = 10
	actor["action_can_counter"] = true
	actor["action_counter_window_start"] = 6
	actor["action_counter_window_end"] = 12
	for tick: int in [15, 16, 21, 22]:
		display["spatial_tick"] = tick
		hud.call("present_room", display, "looter", false, "", _session.actor_display_names, "退出试验", true)
		var summary: Dictionary = hud.call("role_target_summary")
		assert_eq(summary["counter_open"], tick in [16, 21])
		assert_eq(summary["status"], "破招窗" if tick in [16, 21] else "起手")
		assert_eq(summary["hp"], actor["stats"]["hp"])
	actor["action_phase"] = "recovery"
	display["spatial_tick"] = 16
	hud.call("present_room", display, "looter", false, "", _session.actor_display_names, "退出试验", false)
	assert_false(hud.call("role_target_summary")["counter_open"])
	assert_eq(hud.call("role_target_summary")["status"], "收势")
	_session._refresh()
	await get_tree().process_frame
	assert_eq(Hash.of(_session.state), before)
