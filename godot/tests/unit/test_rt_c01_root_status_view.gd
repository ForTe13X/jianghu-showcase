extends GutTest
## C01 presentation: compact board facts retain the live root deadline.

const BOARD_VIEW_SCENE := preload("res://labs/combat_rt_lab/presentation/board_view.tscn")


func test_exit_marker_is_projected_for_escape_capable_objectives() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var view: RtBoardView = BOARD_VIEW_SCENE.instantiate() as RtBoardView
	viewport.add_child(view)
	await get_tree().process_frame

	view.present_scenario({"id": "rt.scenario.b01_world_duel_baseline", "objective": "defeat",
		"width": 3, "height": 1, "terrain": ["E.."], "units": []})
	assert_false(view.canvas._is_escape_glyph("E"),
		"an exit glyph has no exit presentation in a defeat scenario")

	view.present_battle(_objective_board_state("escape"))
	assert_true(view.canvas._is_escape_glyph("E"),
		"the live battle objective keeps the exit presentation for escape scenarios")
	view.present_battle(_objective_board_state("defeat_or_escape"))
	assert_true(view.canvas._is_escape_glyph("E"),
		"the mixed objective marks its real exit without changing defeat-only scenes")

	viewport.queue_free()
	await get_tree().process_frame


func test_large_authored_board_accepts_combat_target_mouse_without_order_pick() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(1280, 720)
	viewport.disable_3d = true
	add_child(viewport)
	var canvas := RtBoardCanvas.new()
	viewport.add_child(canvas)
	canvas.size = Vector2(1280, 720)
	canvas.board_width = 8
	canvas.board_height = 7
	canvas.terrain_rows = [".......E", "..#.....", "........", "...#....",
		"........", "....#...", "........"]
	canvas.qinghe_c01_environment_art = true
	canvas.compact = false
	canvas.combat_target_selection_enabled = true
	canvas.actor_facts = [{"unit_id": "netter", "cell": [6, 5], "is_downed": false}]
	var selected: Array[String] = []
	canvas.combat_target_actor_clicked.connect(func(actor_id: String) -> void:
		selected.append(actor_id))
	await get_tree().process_frame
	var target_point := canvas.order_actor_center_local("netter")
	var exit_point := canvas.order_cell_center_local(Vector2i(7, 0))
	assert_true(target_point.x > 0.0)
	assert_true(exit_point.x > 0.0)
	assert_eq(canvas.order_cell_at_local_point(exit_point), Vector2i(7, 0),
		"the visible authored E cell shares the 1280 pick grid")
	var click := InputEventMouseButton.new()
	click.button_index = MOUSE_BUTTON_LEFT
	click.pressed = true
	click.position = target_point
	canvas._gui_input(click)
	assert_eq(selected, ["netter"],
		"the large combat board routes a mouse click through the actor picker")
	canvas.combat_target_selection_enabled = false
	canvas._gui_input(click)
	assert_eq(selected, ["netter"], "the noncompact board stays inert without a picker")
	viewport.queue_free()
	await get_tree().process_frame


func test_board_projects_root_deadline_and_counts_down_against_authoritative_tick() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var view: RtBoardView = BOARD_VIEW_SCENE.instantiate() as RtBoardView
	viewport.add_child(view)
	await get_tree().process_frame

	var state := _rooted_board_state(929, 988)
	view.present_battle(state)
	assert_eq(view.canvas.combat_tick, 929)
	assert_eq(view.canvas.actor_facts.size(), 1)
	var actor_facts: Dictionary = view.canvas.actor_facts[0]
	assert_eq(actor_facts.get("root_until_tick"), 988,
		"the board receives the reducer's root deadline")
	assert_eq(view.canvas._root_ticks_remaining(actor_facts), 59,
		"the marker remains active for the ticks before the deadline")

	state = _rooted_board_state(988, 988)
	view.present_battle(state)
	actor_facts = view.canvas.actor_facts[0]
	assert_eq(view.canvas._root_ticks_remaining(actor_facts), 0,
		"the root marker expires at its authoritative tick")

	viewport.queue_free()
	await get_tree().process_frame


func test_board_projects_legacy_and_versioned_projectile_records() -> void:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child(viewport)
	var view: RtBoardView = BOARD_VIEW_SCENE.instantiate() as RtBoardView
	viewport.add_child(view)
	await get_tree().process_frame

	var state := _projectile_board_state([
		"legacy_p0|archer|enemy|5|0|-1|0|27|6|13|1|6|0",
		"channel_p0|archer|enemy|5|0|-1|0|27|6|13|1|6|0|none|0|10000|internal",
		"accuracy_p0|archer|player|4|2|0|-1|27|6|13|1|6|0|none|0|10000|physical|8500",
		"element_p0|archer|enemy|3|1|1|0|27|6|13|1|6|0|none|0|10000|internal|8500|thunder",
	])
	view.present_battle(state)
	assert_eq(view.canvas.projectile_facts.size(), 4,
		"legacy, channel, accuracy, and elemental projectile ledgers reach the read-only board")
	assert_eq(view.canvas.projectile_facts[0].get("cell"), [5, 0])
	assert_eq(view.canvas.projectile_facts[0].get("facing_x"), -1)
	assert_eq(view.canvas.projectile_facts[1].get("side"), "enemy")
	assert_eq(view.canvas.projectile_facts[2].get("cell"), [4, 2])
	assert_eq(view.canvas.projectile_facts[2].get("facing_y"), -1)
	assert_eq(view.canvas.projectile_facts[3].get("cell"), [3, 1])
	assert_eq(view.canvas.projectile_facts[3].get("side"), "enemy")
	assert_eq(view.canvas.projectile_facts[3].get("facing_x"), 1)

	viewport.queue_free()
	await get_tree().process_frame


func _rooted_board_state(tick: int, root_until_tick: int) -> Dictionary:
	return {
		"combat_tick": tick,
		"board": {"width": 3, "height": 3, "terrain": ["...", "...", "..."]},
		"actors": {
			"companion": {
				"side": "player", "cell_x": 1, "cell_y": 1,
				"root_until_tick": root_until_tick,
				"stats": {"hp": 100, "hp_max": 100},
			}
		},
		"skills": {},
		"projectiles": [],
	}


func _projectile_board_state(projectiles: Array) -> Dictionary:
	return {
		"combat_tick": 27,
		"board": {"width": 8, "height": 7, "terrain": [
			"........", "........", "........", "........",
			"........", "........", "........",
		]},
		"actors": {
			"hero": {
				"side": "player", "cell_x": 1, "cell_y": 0,
				"stats": {"hp": 120, "hp_max": 120},
			},
		},
		"skills": {},
		"projectiles": projectiles,
	}


func _objective_board_state(objective: String) -> Dictionary:
	return {
		"objective": objective,
		"combat_tick": 0,
		"board": {"width": 3, "height": 1, "terrain": ["E.."]},
		"actors": {},
		"skills": {},
		"projectiles": [],
	}
