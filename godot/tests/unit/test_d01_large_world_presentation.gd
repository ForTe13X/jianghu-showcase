extends GutTest
## The versioned large scene must render the actual source board and use its
## height contact rule for warnings. A copied display pose is not a battle step.

const LARGE_SCENE = preload("res://game/battle/d01_large_world_encounter_session.tscn")
const Admission = preload("res://game/battle/d01_world_encounter_source_admission_v2.gd")
const SpatialHit = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")
const Hash = preload("res://core/state_hash.gd")
var _viewport: SubViewport
var _session: RtBattleSession


func after_each() -> void:
	if is_instance_valid(_viewport):
		_viewport.queue_free()
	await get_tree().process_frame


func _mount(dimensions: Vector2i) -> void:
	var world := SkeletonGameState.new_game(27)
	world["player_tile"] = "tile.qinghe.mass_grave"
	var plan: Dictionary = Admission.plan_start(world)
	assert_true(plan.get("ok", false), plan.get("diagnostic", ""))
	if not plan.get("ok", false):
		return
	var request: Dictionary = plan["request"]
	var battle_id := "rt.battle.d01_large_ui"
	var opening: Dictionary = Admission.build_opening(world, request, battle_id, 2701)
	assert_true(opening.get("ok", false), opening.get("diagnostic", ""))
	var content: Dictionary = Admission.content_for_setup(world, request["setup_snapshot"])
	assert_true(content.get("ok", false), content.get("diagnostic", ""))
	if not opening.get("ok", false) or not content.get("ok", false):
		return
	var context := {"schema_version": 1, "content_directory": Admission.CONTENT_DIRECTORY,
		"content_hash": Admission.CONTENT_HASH, "scenario_id": request["scenario_id"],
		"battle_id": battle_id, "seed": 2701,
		"checkpoint": opening["checkpoint_payload"], "player_actor_id": "player"}
	_viewport = SubViewport.new()
	_viewport.size = dimensions
	_viewport.disable_3d = true
	add_child(_viewport)
	_session = LARGE_SCENE.instantiate() as RtBattleSession
	_session.configure_materialized_pending_entry(context, content["content"],
		func(_checkpoint: String, _segment: Dictionary) -> bool: return true)
	_viewport.add_child(_session)
	_session.set_process(false)
	_session.set_physics_process(false)
	await get_tree().process_frame
	await get_tree().process_frame


func test_large_scene_uses_source_cells_height_and_cardinal_projection() -> void:
	for dimensions: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(dimensions)
		if _session == null:
			return
		var before := Hash.of(_session.state)
		var board := _session.board_view.canvas
		assert_eq(_session.state["board"]["width"], 18)
		assert_eq(_session.state["board"]["height"], 12)
		var g: Dictionary = board.call("board_projection_geometry")
		assert_eq(g["mode"], "orthogonal_depth")
		assert_eq(g["height_projection"], "absolute_z")
		assert_almost_eq(float(g["cell_depth"]) / float(g["cell_size"]), 5.0 / 9.0, 0.001)
		var west_h1 := Vector2i(4, 3)
		var east_h0 := Vector2i(6, 3)
		assert_eq(int(_session.state["board"]["elevation"]["height_rows"][3][west_h1.x]), 1)
		assert_eq(int(_session.state["board"]["elevation"]["height_rows"][3][east_h0.x]), 0)
		for direction: Vector2i in [Vector2i.UP, Vector2i.RIGHT, Vector2i.DOWN, Vector2i.LEFT]:
			assert_eq(board.call("board_direction_screen", Vector2(direction)), Vector2(direction))
		assert_eq(Hash.of(_session.state), before)
		_viewport.queue_free()
		await get_tree().process_frame
		_viewport = null
		_session = null


func test_visible_melee_warning_agrees_with_height_contact_rule() -> void:
	await _mount(Vector2i(640, 360))
	if _session == null:
		return
	var board := _session.board_view.canvas
	var before := Hash.of(_session.state)
	var display: Dictionary = _session.state.duplicate(true)
	var hero: Dictionary = display["actors"]["player"]
	hero["cell_x"] = 5
	hero["cell_y"] = 3
	hero["action_phase"] = "windup"
	hero["action_shape"] = "line"
	hero["action_range"] = 1
	hero["action_facing_x"] = 1
	hero["action_facing_y"] = 0
	hero["action_step_contact"] = false
	board.call("present_traversal_state", display, {})
	assert_false(SpatialHit.melee_contact(display["board"], [5, 3], [6, 3], 1, false, [1, 0]))
	assert_false((board.call("large_melee_threat_cells", "player") as Array).has(Vector2i(6, 3)))
	hero["action_facing_x"] = -1
	board.call("present_traversal_state", display, {})
	assert_true(SpatialHit.melee_contact(display["board"], [5, 3], [4, 3], 1, false, [-1, 0]))
	assert_true((board.call("large_melee_threat_cells", "player") as Array).has(Vector2i(4, 3)))
	assert_eq(Hash.of(_session.state), before)
