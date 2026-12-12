extends GutTest
## Component/source/query tests only. Direct synthetic event delivery here is
## not a native Main walkthrough or physical-controller feel acceptance.

const EXPLORER = preload("res://game/world/escort_ledger_explorer.tscn")
const World = preload("res://labs/skeleton_lab/game_state.gd")
const Geometry = preload("res://labs/skeleton_lab/locations/escort_ledger_geometry.gd")
const Hash = preload("res://core/state_hash.gd")
var _viewport: SubViewport
var _view: SkeletonScreen


func after_each() -> void:
	if is_instance_valid(_viewport): _viewport.queue_free()
	await get_tree().process_frame


func test_screen_enter_before_mount_uses_actual_names_resources_and_safe_follow_canvas_at_both_sizes() -> void:
	var state := _entered()
	var hp := WorldDelta.from_dict({"target_path": "player.stats.hp", "op": "set", "value": 21,
		"source_system": "test", "reason": "arranged_persisted_resources"})
	var qi := WorldDelta.from_dict({"target_path": "player.current_qi", "op": "set", "value": 13,
		"source_system": "test", "reason": "arranged_persisted_resources"})
	state = Reducer.apply(state, [hp, qi])
	assert_true(World.is_valid(state))
	var original := Hash.of(state)
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(state, dimensions)
		assert_true(bool(_view.call("configuration_result")["ok"]))
		var facts: Dictionary = _view.call("view_facts")
		assert_eq(facts["actors"], World.escort_ledger_room_actors(state))
		assert_eq(facts["names"]["player"], "陈羽")
		assert_eq(facts["names"]["saber"], "守门刀客")
		assert_eq(facts["names"]["crossbow"], "回廊弩手")
		assert_eq(facts["actors"]["player"]["hp"], 21)
		assert_eq(facts["actors"]["player"]["qi"], 13)
		assert_false(bool(facts["card_queue_visible"]))
		assert_eq(facts["animation_note"], "敌方步行动画静帧回退")
		var board: Control = _view.get("board")
		var clip := board.get_parent() as Control
		assert_true(clip.clip_contents)
		assert_eq(board.position, Vector2.ZERO)
		assert_eq(board.size, clip.size)
		var factor := float(dimensions.x) / 640.0
		var header: Control = _view.get("_header")
		var footer: Control = _view.get("_footer")
		assert_eq(header.size, Vector2(dimensions.x, 36 * factor))
		assert_eq(footer.position, Vector2(0, dimensions.y - 40 * factor))
		assert_eq(footer.size, Vector2(dimensions.x, 40 * factor))
		assert_eq(clip.position, Vector2(0, 36 * factor))
		assert_eq(clip.size, Vector2(dimensions.x, dimensions.y - 76 * factor))
		for controller: bool in [false, true]:
			if controller:
				var axis := InputEventJoypadMotion.new()
				axis.axis = JOY_AXIS_LEFT_X
				axis.axis_value = 0.0
				_view.call("_unhandled_input", axis)
			else:
				var released := InputEventKey.new()
				released.physical_keycode = KEY_W
				released.pressed = false
				_view.call("_unhandled_input", released)
			assert_eq((_view.get("_hints") as Label).text, "LS/十字键 行走" if controller else "WASD/方向键 行走")
			assert_eq((_view.get("_fallback") as Label).text, facts["animation_note"])
			assert_eq((_view.get("_menu_button") as Button).text, "菜单 Start" if controller else "菜单 Esc")
			assert_eq((_view.get("_build_button") as Button).text, "行装 Back" if controller else "行装 Tab")
			assert_eq((_view.get("_context_button") as Button).text, "A 交互" if controller else "E 交互")
			assert_eq((_view.get("_exit_button") as Button).text, "B 离开" if controller else "离开")
			assert_true((_view.get("_name") as Label).text.contains("负伤"))
			assert_true((_view.get("_resources") as Label).text.contains("21/"))
			assert_true((_view.get("_resources") as Label).text.contains("13/"))
			assert_true((_view.get("_location") as Label).text.begins_with("账房 · 主厅 · "))
			assert_false((_view.get("_location") as Label).text.contains("H0"))
			_assert_chrome_text_fits(dimensions)
			assert_eq(_view.call("view_facts"), facts, "switching visible bindings leaves actual actor/context facts unchanged")
		assert_eq((board.call("board_projection_geometry") as Dictionary)["cell_size"], 44.0 * float(dimensions.x) / 640.0)
		assert_eq((board.call("prepared_card_stack_facts") as Dictionary)["visible"], false)
		var cue: Dictionary = board.call("exploration_player_cue")
		assert_eq(cue["actor_id"], "player")
		assert_eq(cue["text"], "我·停步")
		assert_true(Rect2(Vector2.ZERO, board.size).encloses(cue["rect"]))
		var hero_art: Dictionary = board.call("hero_locomotion_facts")
		assert_eq(hero_art["atlas_path"], "res://labs/skeleton_lab/assets/qinghe_town_v3/actor_chen_yu.png")
		assert_false(bool(hero_art["walk_fallback"]))
		assert_eq(hero_art["frame_count"], 2, "ordinary walking keeps its actual two poses; run6 is a separate packet")
		assert_eq((hero_art["rect"] as Rect2).position + Vector2(hero_art["feet_pivot"]), hero_art["foot"])
		assert_eq(Hash.of(state), original)


func test_main_supplied_step_animation_never_commits_world_and_blocks_every_interaction_until_finish() -> void:
	var state := _entered()
	await _mount(state)
	var original := Hash.of(state)
	var probe := World.probe_escort_ledger_step(state, [0, -1], Geometry.definition())
	assert_true(bool(probe.get("ok", false)))
	var emitted: Array[String] = []
	_view.connect("menu_requested", func() -> void: emitted.append("menu"))
	_view.connect("leave_requested", func() -> void: emitted.append("leave"))
	_view.connect("ledger_requested", func() -> void: emitted.append("ledger"))
	_view.connect("battle_requested", func(_id: String) -> void: emitted.append("battle"))
	assert_false(bool(_view.call("begin_step", probe["from_cell"], probe["to_cell"], int(probe["duration_ticks"]) + 1)))
	assert_true(bool(_view.call("begin_step", probe["from_cell"], probe["to_cell"], probe["duration_ticks"])))
	var board: Control = _view.get("board")
	_view.call("set_step_progress", 0.25)
	var first_pose: Dictionary = board.call("hero_locomotion_facts")
	_view.call("set_step_progress", 0.5)
	var facts: Dictionary = _view.call("view_facts")
	assert_eq(facts["visit"]["cell"], probe["from_cell"])
	assert_eq(facts["motion"]["alpha"], 0.5)
	assert_eq(facts["context"]["kind"], "none")
	var second_pose: Dictionary = board.call("hero_locomotion_facts")
	assert_true(bool(second_pose["moving"]))
	assert_ne(first_pose["region"], second_pose["region"], "accepted displacement selects distinct source walking poses")
	assert_eq((second_pose["region"] as Rect2).position.y, 144.0, "accepted north movement uses the actual north row")
	assert_eq(board.call("hero_locomotion_facts"), second_pose, "repeated presentation reads do not advance a stride")
	var pose: Dictionary = board.call("depth_actor_pose", "player")
	var hero_fact: Dictionary = {}
	for fact: Dictionary in board.get("actor_facts"):
		if fact["unit_id"] == "player": hero_fact = fact
	assert_almost_eq(pose["cell"], Vector2(11, 15.5), Vector2.ONE * 0.0001)
	assert_eq(board.call("_actor_foot", hero_fact), board.call("depth_project", pose["cell"], pose["z"]), "body, focus and height use the same accepted interpolation")
	for request: String in ["request_context", "request_leave", "request_menu"]: _view.call(request)
	assert_eq(emitted, [])
	_view.call("set_step_progress", 1.0)
	assert_eq((_view.call("view_facts") as Dictionary)["visit"]["cell"], probe["from_cell"], "animation cannot mint a completed anchor")
	var completed := World.plan_step_escort_ledger(state, [0, -1], probe["from_cell"], Geometry.definition())
	assert_true(bool(completed.get("ok", false)))
	assert_true(bool(_view.call("finish_step", completed["candidate_state"])["ok"]))
	assert_eq((_view.call("view_facts") as Dictionary)["visit"]["cell"], probe["to_cell"])
	assert_true((_view.call("view_facts") as Dictionary)["motion"].is_empty())
	assert_false(bool(board.call("hero_locomotion_facts")["moving"]))
	assert_eq((board.call("hero_locomotion_facts")["region"] as Rect2).position, Vector2(0, 144))
	assert_eq(Hash.of(state), original)
	_view.call("request_menu")
	assert_eq(emitted, ["menu"])


func test_held_cardinal_intent_repeats_only_after_main_completion_and_stick_deadzone_never_diagonalizes() -> void:
	var state := _entered()
	await _mount(state)
	_view.set_process(false)
	var requested: Array[Vector2i] = []
	_view.connect("step_requested", func(direction: Vector2i) -> void: requested.append(direction))
	var key := InputEventKey.new()
	key.physical_keycode = KEY_W
	key.pressed = true
	_view.call("_unhandled_input", key)
	_view.call("_process", 0.0)
	_view.call("_process", 0.0)
	assert_eq(requested, [Vector2i.UP], "one outstanding request does not flood Main")
	var probe := World.probe_escort_ledger_step(state, [0, -1], Geometry.definition())
	assert_true(bool(_view.call("begin_step", probe["from_cell"], probe["to_cell"], probe["duration_ticks"])))
	_view.call("_process", 0.0)
	assert_eq(requested.size(), 1)
	var completed := World.plan_step_escort_ledger(state, [0, -1], probe["from_cell"], Geometry.definition())
	_view.call("finish_step", completed["candidate_state"])
	_view.call("_process", 0.0)
	assert_eq(requested, [Vector2i.UP, Vector2i.UP])
	key.pressed = false
	_view.call("_unhandled_input", key)
	_view.call("_process", 0.0)
	var axis := InputEventJoypadMotion.new()
	axis.axis = JOY_AXIS_LEFT_X
	axis.axis_value = 0.2
	_view.call("_unhandled_input", axis)
	assert_eq(_view.call("_read_direction"), Vector2i.ZERO)
	axis.axis_value = 0.8
	_view.call("_unhandled_input", axis)
	assert_eq(_view.call("_read_direction"), Vector2i.RIGHT)
	axis.axis = JOY_AXIS_LEFT_Y
	axis.axis_value = -0.9
	_view.call("_unhandled_input", axis)
	assert_eq(_view.call("_read_direction"), Vector2i.UP)
	_view.call("set_input_enabled", false)
	assert_eq(_view.call("_read_direction"), Vector2i.ZERO)


func test_context_uses_actual_adjacent_guard_and_desk_and_exit_not_a_scene_wide_battle_button() -> void:
	var entered := _entered()
	var near_guard := _walk_to(entered, [12, 10])
	await _mount(near_guard)
	var context: Dictionary = _view.call("context_facts")
	assert_eq(context["kind"], "battle")
	assert_eq(context["actor_id"], "saber")
	var requested: Array[String] = []
	_view.connect("battle_requested", func(id: String) -> void: requested.append(id))
	_view.call("request_context")
	assert_eq(requested, ["saber"])
	var near_desk := _walk_to(entered, [10, 3])
	assert_true(bool(_view.call("snap_world", near_desk)["ok"]))
	context = _view.call("context_facts")
	assert_eq(context["kind"], "none")
	assert_true(String(context["text"]).contains("封存账册"))
	assert_true((_view.get("_location") as Label).text.begins_with("账房 · 主厅 · "))
	assert_false((_view.get("_location") as Label).text.contains("H1"))
	var at_exit := _walk_to(entered, [11, 17])
	_view.call("snap_world", at_exit)
	assert_true(bool(_view.call("context_facts")["can_leave"]))
	var exits: Array[String] = []
	_view.connect("leave_requested", func() -> void: exits.append("leave"))
	_view.call("request_leave")
	assert_eq(exits, ["leave"])
	var before: Dictionary = _view.call("view_facts")
	assert_false(bool(_view.call("snap_world", {})["ok"]))
	assert_eq((_view.call("view_facts") as Dictionary)["visit"], before["visit"], "failed restore cannot replace the saved anchor")


func test_controller_context_is_consumed_before_host_synchronously_replaces_explorer() -> void:
	var state := _walk_to(_entered(), [12, 10])
	await _mount(state)
	_view.set_process(false)
	var original := Hash.of(state)
	var previous: SkeletonScreen = _view
	var viewport := _viewport
	var requests: Array[String] = []
	var handled_at_request: Array[bool] = []
	previous.connect("battle_requested", func(actor_id: String) -> void:
		requests.append(actor_id)
		handled_at_request.append(viewport.is_input_handled())
		viewport.remove_child(previous)
		var replacement := Control.new()
		replacement.name = "SynchronousHostReplacement"
		viewport.add_child(replacement)
		previous.queue_free())
	var interact := InputEventJoypadButton.new()
	interact.button_index = JOY_BUTTON_A
	interact.pressed = true
	viewport.push_input(interact, true)
	assert_eq(requests, ["saber"], "real adjacent source context remains authoritative")
	assert_eq(handled_at_request, [true], "controller interaction must be consumed before the host callback")
	assert_false(previous.is_inside_tree(), "the callback reproduced immediate unmount, not delayed removal")
	assert_not_null(viewport.get_node_or_null("SynchronousHostReplacement"))
	assert_eq(Hash.of(state), original, "the view only emits the owning request")


func test_workspace_and_recovery_emit_only_owned_requests_and_clear_held_input() -> void:
	var state := _entered()
	await _mount(state)
	var opens: Array[String] = []
	_view.connect("build_workspace_requested", func() -> void: opens.append("build"))
	assert_true(bool(_view.call("build_workspace_context_allowed")))
	_view.call("request_build_workspace")
	assert_eq(opens, ["build"])
	_view.call("set_build_workspace_open", true, null)
	assert_false(bool(_view.call("build_workspace_context_allowed")))
	_view.call("request_build_workspace")
	assert_eq(opens.size(), 1)
	_view.call("set_build_workspace_open", false, null)
	_view.call("set_civil_time_hold", true)
	assert_false(bool(_view.call("build_workspace_context_allowed")))
	_view.call("set_civil_time_hold", false)
	assert_true(bool(_view.call("build_workspace_context_allowed")))
	var delta := WorldDelta.from_dict({"target_path": "player.stats.hp", "op": "set", "value": 0,
		"source_system": "test", "reason": "arranged_downed_resource"})
	var downed: Dictionary = Reducer.apply(state, [delta])
	assert_true(World.is_valid(downed))
	var original := Hash.of(downed)
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(downed, dimensions)
		var before: Dictionary = _view.call("view_facts")
		var context: Label = _view.get("_context")
		assert_true(context.text.contains("已倒下"))
		assert_true(context.text.contains("气血上限-%d" % World.COLLAPSE_HP_MAX_COST))
		assert_eq((_view.get("_context_button") as Button).text, "E 起身")
		assert_eq((_view.get("_exit_button") as Button).text, "起身", "B still means leave, so this mouse-only recovery button must not claim that binding")
		_assert_chrome_text_fits(dimensions)
		assert_eq(_view.call("view_facts"), before, "layout and full recovery-copy measurement do not change the world projection")
		var requests: Array[String] = []
		_view.connect("rally_requested", func() -> void: requests.append("rally"))
		_view.call("request_recovery")
		assert_eq(requests, ["rally"])
		assert_eq(Hash.of(downed), original, "recovery is Main's plan, never view healing")


func _assert_chrome_text_fits(dimensions: Vector2i) -> void:
	var factor := float(dimensions.x) / 640.0
	var canvas := Rect2(Vector2.ZERO, Vector2(dimensions))
	for rail: Control in [_view.get("_header"), _view.get("_footer")]:
		assert_true(canvas.encloses(rail.get_rect()), "compact rails stay on the real canvas")
		var occupied: Array[Dictionary] = []
		for control: Control in rail.get_children():
			assert_true(Rect2(Vector2.ZERO, rail.size).encloses(control.get_rect()), "no chrome control leaves its rail")
			for previous: Dictionary in occupied:
				var rect: Rect2 = previous["rect"]
				assert_false(rect.intersects(control.get_rect()),
					"name, resources, context, fallback and actual controls have separate bounds: %s %s vs %s text=%s %s" % [
						previous["name"], rect, control.name, String(control.get("text")), control.get_rect()])
			occupied.append({"rect": control.get_rect(), "name": "%s text=%s" % [control.name, String(control.get("text"))]})
			var font: Font = control.get_theme_font("font")
			var font_size := control.get_theme_font_size("font_size")
			assert_gte(font_size, int(10 * factor), "secondary disclosures retain the intended physical font scale")
			var text := String(control.get("text"))
			var available := control.size
			if control is Button:
				available -= control.get_theme_stylebox("normal").get_minimum_size()
			assert_lte(font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x, available.x,
				"the complete visible text fits, rather than relying on clip_text")
			assert_lte(font.get_height(font_size), available.y, "the chosen font also fits vertically")


func _mount(state: Dictionary, dimensions: Vector2i = Vector2i(640, 360)) -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
		await get_tree().process_frame
	_viewport = SubViewport.new()
	_viewport.size = dimensions
	_viewport.disable_3d = true
	add_child(_viewport)
	_view = EXPLORER.instantiate() as SkeletonScreen
	_view.enter({"state": state})
	assert_true(bool(_view.call("configuration_result")["ok"]))
	_viewport.add_child(_view)
	await get_tree().process_frame
	await get_tree().process_frame


func _entered() -> Dictionary:
	var state := World.new_game(91)
	var at_tile := WorldDelta.from_dict({"target_path": "player_tile", "op": "set", "value": Geometry.TILE_ID,
		"source_system": "test", "reason": "arranged_room_component_fixture"})
	state = Reducer.apply(state, [at_tile])
	var plan := World.plan_enter_escort_ledger(state, Geometry.definition())
	assert_true(bool(plan.get("ok", false)), str(plan.get("diagnostic", "")))
	return plan.get("candidate_state", {})


func _walk_to(state: Dictionary, target: Array) -> Dictionary:
	var start: Array = World.escort_ledger_visit(state)["cell"]
	var frontier: Array = [start]
	var paths := {str(start): [start]}
	var bodies := World.escort_ledger_room_actors(state)
	while not frontier.is_empty():
		var cell: Array = frontier.pop_front()
		if cell == target: break
		for neighbor: Array in Geometry.cardinal_neighbors(cell):
			if paths.has(str(neighbor)): continue
			if (bodies["saber"]["hp"] > 0 and neighbor == bodies["saber"]["cell"]) \
					or (bodies["crossbow"]["hp"] > 0 and neighbor == bodies["crossbow"]["cell"]): continue
			var path: Array = paths[str(cell)].duplicate(true)
			path.append(neighbor)
			paths[str(neighbor)] = path
			frontier.append(neighbor)
	assert_true(paths.has(str(target)))
	if not paths.has(str(target)): return {}
	var current := state
	var route: Array = paths[str(target)]
	for index: int in range(1, route.size()):
		var from: Array = route[index - 1]
		var to: Array = route[index]
		var plan := World.plan_step_escort_ledger(current,
			[int(to[0]) - int(from[0]), int(to[1]) - int(from[1])], from, Geometry.definition())
		assert_true(bool(plan.get("ok", false)), str(plan.get("diagnostic", "")))
		if not plan.get("ok", false): return {}
		current = plan["candidate_state"]
	return current
