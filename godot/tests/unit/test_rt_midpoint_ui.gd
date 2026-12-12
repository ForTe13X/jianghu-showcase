extends GutTest
## Projection-only movement fixtures are not controller or combat outcome evidence.

const SCENE = preload("res://labs/combat_rt_lab/demo/rt_escort_midpoint_detached.tscn")
const OLD_SCENE = preload("res://labs/combat_rt_lab/demo/rt_escort_roles_detached.tscn")
const Hash = preload("res://core/state_hash.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
var _viewport: SubViewport
var _session: RtBattleSession


func after_each() -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
	await get_tree().process_frame


func _mount(viewport_size: Vector2i = Vector2i(640, 360), old_room: bool = false,
		scenario_override: String = "") -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
		await get_tree().process_frame
	_viewport = SubViewport.new()
	_viewport.size = viewport_size
	_viewport.disable_3d = true
	_viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(_viewport)
	_session = OLD_SCENE.instantiate() if old_room else SCENE.instantiate()
	if not scenario_override.is_empty():
		_session.scenario_id = scenario_override
		if scenario_override == "rt.scenario.escort_midpoint_compare_end_step_v1":
			_session.content_directory = "res://labs/combat_rt_lab/data/experiments/escort_midpoint_end_step_v1"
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


func _walking_display(committed: bool = false) -> Dictionary:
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
	# combat_tick is the next boundary, not the last rendered/hit-tested position.
	display["combat_tick"] = int(display["spatial_tick"]) + 1
	display["move_reservations"] = [] if committed else [Grid.occupancy_entry([7, 7], "player")]
	display["occupancy"] = []
	for id_value: Variant in display["actors"].keys():
		var id := String(id_value)
		var actor: Dictionary = display["actors"][id]
		display["occupancy"].append(Grid.occupancy_entry([int(actor["cell_x"]), int(actor["cell_y"])], id))
	return display


func test_midpoint_scene_draft_and_compact_context_fit_both_sizes_without_writing_state() -> void:
	for viewport_size: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(viewport_size)
		assert_false(_session.state.is_empty())
		if _session.state.is_empty():
			return
		var before := Hash.of(_session.state)
		var bounds := Rect2(Vector2.ZERO, Vector2(viewport_size))
		var draft := _session.draft_panel.get_global_rect()
		var confirm: Button = _session.draft_panel.get("_confirm")
		assert_true(bounds.encloses(draft))
		assert_true(draft.encloses(confirm.get_global_rect()))
		assert_eq(Hash.of(_session.state), before)
		await _enter_action()
		before = Hash.of(_session.state)
		var hud: Control = _session.get("room_hud")
		var board := _session.board_view.canvas
		var factor := float(viewport_size.x) / 640.0
		var logical_size := Vector2(viewport_size) / factor
		var context: Rect2 = hud.call("role_context_rect", logical_size)
		var target: Rect2 = hud.call("role_target_rect", logical_size)
		var diagnostic: Rect2 = hud.call("_room_diagnostic_rect", logical_size)
		var footer := Rect2(0, logical_size.y - 27, logical_size.x, 27)
		assert_false(context.intersects(diagnostic))
		assert_false(context.intersects(footer))
		for button_name: String in ["_room_pause", "_room_exit"]:
			var button: Control = _session.get(button_name)
			assert_false(target.intersects(Rect2(button.position / factor, button.size / factor)))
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
		_session._refresh()
		await get_tree().process_frame
		assert_eq(Hash.of(_session.state), before, "render/layout does not mutate deck, RNG or combat state")


func test_marker_changes_only_at_canonical_commit_and_sprite_uses_processed_boundary() -> void:
	await _mount()
	await _enter_action()
	var before := Hash.of(_session.state)
	var board := _session.board_view.canvas
	for committed: bool in [false, true]:
		var display := _walking_display(committed)
		var display_hash := Hash.of(display)
		board.call("present_traversal_state", display, {})
		var marker: Dictionary = board.call("midpoint_actor_marker", "player")
		var from: Vector2 = board.call("order_cell_center_local", Vector2i(6, 7))
		var to: Vector2 = board.call("order_cell_center_local", Vector2i(7, 7))
		assert_true(marker["visible"])
		assert_eq(marker["current_cell"], [7, 7] if committed else [6, 7])
		assert_eq(marker["reserved"], not committed)
		assert_eq(marker["committed"], committed)
		assert_eq(marker["reserved_cell"], [] if committed else [7, 7])
		assert_eq(marker["current_point"], to if committed else from)
		var elapsed := 11.0 if committed else 10.0
		assert_almost_eq(marker["sprite_point"], from.lerp(to, elapsed / 21.0), Vector2.ONE * 0.001)
		assert_ne(marker["sprite_point"], marker["current_point"], "a smooth body is separate from the authoritative cell")
		assert_eq(Hash.of(display), display_hash)
	assert_eq(Hash.of(_session.state), before)


func test_explicit_end_step_comparison_uses_true_source_reservation_and_finish_without_new_actor_fields() -> void:
	await _mount(Vector2i(640, 360), false, "rt.scenario.escort_midpoint_compare_end_step_v1")
	await _enter_action()
	var before := Hash.of(_session.state)
	assert_eq(_session.state["board"]["movement_commit_policy"], "end_step")
	for fact: Dictionary in _session.board_view.canvas.actor_facts:
		assert_false(fact.has("move_commit_tick"))
		assert_false(fact.has("move_committed"))
	var display := _session.state.duplicate(true)
	var hero: Dictionary = display["actors"]["player"]
	assert_false(hero.has("move_commit_tick"))
	assert_false(hero.has("move_committed"))
	hero["is_moving"] = true
	hero["move_from_x"] = 10
	hero["move_from_y"] = 3
	hero["move_to_x"] = 11
	hero["move_to_y"] = 3
	hero["move_start_tick"] = 100
	hero["move_finish_tick"] = 125
	display["spatial_tick"] = 112
	display["combat_tick"] = 113
	display["move_reservations"] = [Grid.occupancy_entry([11, 3], "player")]
	var display_hash := Hash.of(display)
	var board := _session.board_view.canvas
	board.call("present_traversal_state", display, {})
	var marker: Dictionary = board.call("midpoint_actor_marker", "player")
	assert_true(marker["visible"])
	assert_eq(marker["current_cell"], [10, 3])
	assert_true(marker["reserved"])
	assert_eq(marker["reserved_cell"], [11, 3])
	assert_false(marker["committed"])
	var hud: Control = _session.get("room_hud")
	hud.call("present_room", display, "gallery_archer", false, "", _session.actor_display_names, "退出试验", true)
	var summary: Dictionary = hud.call("midpoint_walk_summary")
	assert_eq(summary["policy"], "end_step")
	assert_eq(summary["commit_remaining"], 13)
	assert_eq(summary["finish_remaining"], 13)
	assert_false(summary["committed"])
	assert_true(summary["reserved"])
	var context: Dictionary = _session.call("_project_walk_context", display)
	assert_eq(context["commit_remaining"], 13)
	assert_eq(context["remaining"], 13)
	assert_eq(Hash.of(display), display_hash)
	_session._refresh()
	await get_tree().process_frame
	assert_eq(Hash.of(_session.state), before)


func test_cancel_converges_to_retained_cell_and_hollow_marker_requires_real_reservation() -> void:
	await _mount()
	await _enter_action()
	var before := Hash.of(_session.state)
	var board := _session.board_view.canvas
	var display := _walking_display(false)
	display["move_reservations"] = []
	board.call("present_traversal_state", display, {})
	assert_false(board.call("midpoint_actor_marker", "player")["reserved"],
		"a stale target/flag cannot display a fictional reservation")
	for committed: bool in [false, true]:
		display = _walking_display(committed)
		display["actors"]["player"]["is_moving"] = false
		display["actors"]["player"]["move_finish_tick"] = 0
		display["move_reservations"] = []
		board.call("present_traversal_state", display, {})
		var marker: Dictionary = board.call("midpoint_actor_marker", "player")
		assert_true(marker["visible"])
		assert_false(marker["reserved"])
		assert_false(marker["committed"])
		assert_eq(marker["current_cell"], [7, 7] if committed else [6, 7])
		assert_eq(marker["sprite_point"], marker["current_point"])
	display["occupancy"] = []
	board.call("present_traversal_state", display, {})
	assert_false(board.call("midpoint_actor_marker", "player")["visible"],
		"there is no ground occupancy marker without its canonical occupancy")
	assert_eq(Hash.of(_session.state), before)


func test_walk_hud_distinguishes_midpoint_from_finish_using_same_frozen_boundary() -> void:
	await _mount()
	await _enter_action()
	var before := Hash.of(_session.state)
	var hud: Control = _session.get("room_hud")
	for committed: bool in [false, true]:
		var display := _walking_display(committed)
		var display_hash := Hash.of(display)
		hud.call("present_room", display, "gallery_archer", true, "", _session.actor_display_names, "退出试验", true)
		var summary: Dictionary = hud.call("midpoint_walk_summary")
		assert_true(summary["moving"])
		assert_eq(summary["committed"], committed)
		assert_eq(summary["current_cell"], [7, 7] if committed else [6, 7])
		assert_eq(summary["commit_remaining"], 0 if committed else 1)
		assert_eq(summary["finish_remaining"], 10 if committed else 11)
		assert_eq(summary["reserved"], not committed)
		var context: Dictionary = _session.call("_project_walk_context", display)
		assert_eq(context["remaining"], summary["finish_remaining"])
		assert_eq(context["commit_remaining"], summary["commit_remaining"])
		assert_eq(context["current_cell"], summary["current_cell"])
		assert_eq(Hash.of(display), display_hash)
	var original_diagnostic := String(_session.get("_last_diagnostic"))
	for entry: Dictionary in [
			{"raw": "attack fixedpoint aim is invalid", "display": "射线已变，出招取消", "mapped": true},
			{"raw": "melee target lacks legal spatial contact", "display": "目标已离开近身范围", "mapped": true},
			{"raw": "unknown candidate diagnostic", "display": "unknown candidate diagnostic", "mapped": false}]:
		var raw_input := String(entry["raw"])
		var original_input := raw_input
		# This changes only a local notification fixture, never canonical state or
		# a reducer result. Refresh must leave that raw session diagnostic intact.
		_session.set("_last_diagnostic", raw_input)
		_session._refresh()
		var hud_facts: Dictionary = hud.get("facts")
		assert_eq(hud_facts["diagnostic"], entry["display"])
		assert_eq(hud_facts["raw_diagnostic"], original_input)
		assert_eq(hud_facts["midpoint_diagnostic_mapped"], entry["mapped"])
		assert_eq(String(_session.get("_last_diagnostic")), original_input)
		assert_eq(raw_input, original_input)
		assert_eq(Hash.of(_session.state), before)
	_session.set("_last_diagnostic", original_diagnostic)
	var airborne := _walking_display(false)
	airborne["actors"]["player"]["lightness_phase"] = "air"
	hud.call("present_room", airborne, "gallery_archer", false, "", _session.actor_display_names, "退出试验", true)
	assert_true((hud.call("midpoint_walk_summary") as Dictionary).is_empty(), "lightness keeps its distinct phase/landing UI")
	_session._refresh()
	await get_tree().process_frame
	assert_eq(Hash.of(_session.state), before)


func test_windup_geometry_keeps_honest_wall_and_current_body_caps_not_visual_sprite_target() -> void:
	await _mount()
	await _enter_action()
	var before := Hash.of(_session.state)
	var board := _session.board_view.canvas
	var display := _session.state.duplicate(true)
	var archer: Dictionary = display["actors"]["gallery_archer"]
	archer["cell_x"] = 12
	archer["cell_y"] = 4
	archer["action_phase"] = "windup"
	archer["action_shape"] = "line_projectile"
	archer["action_range"] = 6
	archer["action_facing_x"] = -1
	archer["action_facing_y"] = 0
	archer["action_aim_z"] = 224
	archer["action_aim_distance_fp"] = 512
	display["actors"] = {"gallery_archer": archer}
	display["occupancy"] = []
	board.call("present_traversal_state", display, {})
	var segments: Array = board.call("midpoint_windup_segments", "gallery_archer")
	assert_false(segments.is_empty())
	if segments.is_empty():
		return
	assert_true(segments.back()["blocked"])
	assert_eq(segments.back()["to_fp"], [1216, 512, 224])
	assert_eq(segments.back()["target_id"], "")
	display = _walking_display(false)
	archer = display["actors"]["gallery_archer"]
	archer["cell_x"] = 12
	archer["cell_y"] = 5
	archer["action_phase"] = "windup"
	archer["action_shape"] = "line_projectile"
	archer["action_range"] = 6
	archer["action_facing_x"] = -1
	archer["action_facing_y"] = 0
	archer["action_aim_z"] = 224
	archer["action_aim_distance_fp"] = 128
	var hero: Dictionary = display["actors"]["player"]
	hero["cell_x"] = 11
	hero["cell_y"] = 5
	hero["move_from_x"] = 11
	hero["move_from_y"] = 5
	hero["move_to_x"] = 10
	hero["move_to_y"] = 5
	display["actors"] = {"player": hero, "gallery_archer": archer}
	display["occupancy"] = [Grid.occupancy_entry([11, 5], "player"), Grid.occupancy_entry([12, 5], "gallery_archer")]
	display["move_reservations"] = [Grid.occupancy_entry([10, 5], "player")]
	board.call("present_traversal_state", display, {})
	segments = board.call("midpoint_windup_segments", "gallery_archer")
	assert_false(segments.is_empty())
	if segments.is_empty():
		return
	assert_false(segments.back()["blocked"])
	assert_eq(segments.back()["target_id"], "player")
	assert_eq(segments.back()["to_fp"], [1456, 640, 224], "cap follows the canonical body, not sprite interpolation")
	archer["action_phase"] = "recovery"
	board.call("present_traversal_state", display, {})
	assert_true((board.call("midpoint_windup_segments", "gallery_archer") as Array).is_empty())
	archer["action_phase"] = "windup"
	display["terminal_result"] = "player_win"
	board.call("present_traversal_state", display, {})
	assert_true((board.call("midpoint_windup_segments", "gallery_archer") as Array).is_empty())
	_session._refresh()
	await get_tree().process_frame
	assert_eq(Hash.of(_session.state), before)


func test_optional_fact_projection_preserves_old_room_absence_and_original_outline_hook() -> void:
	await _mount(Vector2i(640, 360), true)
	await _enter_action()
	var before := Hash.of(_session.state)
	var old_board := _session.board_view.canvas
	for fact: Dictionary in old_board.actor_facts:
		assert_false(fact.has("move_commit_tick"))
		assert_false(fact.has("move_committed"))
	assert_true(old_board.has_method("_draw_room_actor_ground_mark"))
	assert_eq(Hash.of(_session.state), before)
	await _mount()
	await _enter_action()
	before = Hash.of(_session.state)
	var new_board := _session.board_view.canvas
	for fact: Dictionary in new_board.actor_facts:
		var canonical: Dictionary = _session.state["actors"][String(fact["unit_id"])]
		assert_true(fact.has("move_commit_tick"))
		assert_true(fact.has("move_committed"))
		assert_eq(fact["move_commit_tick"], canonical["move_commit_tick"])
		assert_eq(fact["move_committed"], canonical["move_committed"])
	_session._refresh()
	await get_tree().process_frame
	assert_eq(Hash.of(_session.state), before)
