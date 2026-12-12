extends GutTest
## Projection and actual scene bounds, not human controller or height-rule acceptance.

const HEIGHT_SCENE = preload("res://labs/combat_rt_lab/demo/rt_escort_height_detached.tscn")
const CanonicalHash = preload("res://core/state_hash.gd")
const Grid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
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
	add_child(_viewport)
	_session = HEIGHT_SCENE.instantiate()
	_viewport.add_child(_session)
	# Scene entry enables script callbacks. Disable after _ready has completed,
	# leaving child layout/drawing active while this fixture owns every tick.
	_session.set_process(false)
	_session.set_physics_process(false)
	for _frame: int in range(3):
		await get_tree().process_frame


func _enter_action() -> void:
	var offered: Array = _session.state["actors"]["player"]["deck_state"]["candidates"]
	_session._on_draft_confirmation(offered.slice(0, 3))
	_session.set_process(false)
	_session.set_physics_process(false)
	var focus := _viewport.gui_get_focus_owner()
	if focus != null:
		focus.release_focus()
	_session._release_unheld_action_blocks()
	await get_tree().process_frame


func test_raised_and_ground_top_centres_pick_correctly_at_both_native_sizes() -> void:
	for viewport_size: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(viewport_size)
		var canvas := _session.board_view.canvas
		var before := CanonicalHash.of(_session.state)
		for y: int in range(1, 9):
			for x: int in range(10, 13):
				var cell := Vector2i(x, y)
				var point: Vector2 = canvas.call("order_cell_center_local", cell)
				assert_eq(canvas.call("order_cell_at_local_point", point), cell,
					"H1 top centre resolves to its authored cell, not a flat inverse")
		for cell: Vector2i in [Vector2i(1, 6), Vector2i(3, 6), Vector2i(6, 7),
				Vector2i(9, 2), Vector2i(9, 3), Vector2i(9, 6), Vector2i(9, 7)]:
			var point: Vector2 = canvas.call("order_cell_center_local", cell)
			assert_eq(canvas.call("order_cell_at_local_point", point), cell,
				"H0 and both stair approaches remain independently pickable")
		assert_eq(canvas.call("order_cell_at_local_point", Vector2(-20, -20)), Vector2i(-1, -1))
		assert_eq(CanonicalHash.of(_session.state), before)


func test_absolute_ray_z_and_stair_interpolation_do_not_follow_the_floor_below() -> void:
	await _mount()
	await _enter_action()
	var canvas := _session.board_view.canvas
	var before := CanonicalHash.of(_session.state)
	var lower: Vector2 = canvas.call("order_cell_center_local", Vector2i(9, 6))
	var upper: Vector2 = canvas.call("order_cell_center_local", Vector2i(10, 6))
	var rise: float = canvas.call("_height_rise")
	var g: Dictionary = canvas.call("_room_geometry")
	assert_almost_eq(upper.y - lower.y, float(g["half_height"]) - rise, 0.001)
	var low_ray: Vector2 = canvas.call("height_ray_point", Vector2(9, 6), 96.0)
	var across_ray: Vector2 = canvas.call("height_ray_point", Vector2(10, 6), 96.0)
	assert_almost_eq(across_ray.y - low_ray.y, float(g["half_height"]), 0.001,
		"a fixed-height shot is not lifted by the H1 surface it crosses")
	var high_ray: Vector2 = canvas.call("height_ray_point", Vector2(10, 6), 224.0)
	assert_almost_eq(across_ray.y - high_ray.y, rise, 0.001)
	var fact := {"cell": [9, 6], "is_moving": true, "move_from": [9, 6],
		"move_to": [10, 6], "move_start_tick": 100, "move_finish_tick": 124}
	var previous_tick: int = canvas.combat_tick
	canvas.combat_tick = 112
	var middle: Vector2 = canvas.call("_actor_foot", fact)
	assert_almost_eq(middle.x, (lower.x + upper.x) * 0.5, 0.001)
	assert_almost_eq(middle.y, (lower.y + upper.y) * 0.5, 0.001,
		"local interpolation crosses the authored height, not the flat floor")
	canvas.combat_tick = previous_tick
	assert_eq(CanonicalHash.of(_session.state), before, "only local projection facts changed")


func test_height_context_uses_shared_stair_duration_and_preserves_live_authority() -> void:
	await _mount()
	await _enter_action()
	var before := CanonicalHash.of(_session.state)
	var display_state := _session.state.duplicate(true)
	var hero: Dictionary = display_state["actors"]["player"]
	hero["cell_x"] = 9
	hero["cell_y"] = 6
	hero["facing_x"] = 1
	hero["facing_y"] = 0
	var context: Dictionary = _session.call("_project_walk_context", display_state)
	assert_true(context["legal"])
	assert_eq(context["from_height"], 0)
	assert_eq(context["to_height"], 1)
	assert_eq(context["duration"], 24)
	assert_eq(context["duration"], Grid.walk_ticks(display_state["board"], [9, 6], [10, 6]))
	var kept: Array = []
	for link: Dictionary in display_state["board"]["elevation"]["stair_links"]:
		if link["from"] != [9, 6] or link["to"] != [10, 6]:
			kept.append(link)
	display_state["board"]["elevation"]["stair_links"] = kept
	context = _session.call("_project_walk_context", display_state)
	assert_false(context["legal"])
	assert_eq(context["reason"], "高差边缘 · 需走楼梯")
	assert_eq(CanonicalHash.of(_session.state), before,
		"synthetic view fixtures are never adopted as battle state")


func test_live_enemy_windups_supply_typed_threat_directions_and_draw_without_array_conversion() -> void:
	await _mount()
	await _enter_action()
	assert_false(_session.is_processing(), "only the test advances canonical steps")
	assert_false(_session.is_physics_processing(), "drawing waits cannot run the normal tick driver")
	_viewport.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	var canvas := _session.board_view.canvas
	var seen: Dictionary = {}
	# Ordinary canonical NPC steps produce the real melee and crossbow projections;
	# no action_shape or action phase is injected into the live battle state.
	for _tick: int in range(300):
		_session._advance_tick()
		for actor: Dictionary in canvas.actor_facts:
			var shape := String(actor.get("action_shape", ""))
			if String(actor.get("action_phase", "")) != "windup" or seen.has(shape):
				continue
			var before := CanonicalHash.of(_session.state)
			var before_tick := int(_session.state["combat_tick"])
			var directions: Array = canvas.call("height_threat_directions", actor)
			assert_true(directions.is_typed(), "live windups return the declared typed Array")
			assert_eq(directions.get_typed_builtin(), TYPE_VECTOR2I)
			assert_eq(directions.size(), 0 if shape == "line_projectile" else 4 \
				if shape == "adjacent_all" else 1)
			if shape == "single_adjacent":
				assert_eq(directions[0], Vector2i(int(actor["action_facing_x"]),
					int(actor["action_facing_y"])))
				# A separate local sweep preview exercises the four-direction branch.
				var sweep := actor.duplicate(true)
				sweep["action_shape"] = "adjacent_all"
				var sweep_directions: Array = canvas.call("height_threat_directions", sweep)
				assert_true(sweep_directions.is_typed())
				assert_eq(sweep_directions.get_typed_builtin(), TYPE_VECTOR2I)
				assert_eq(sweep_directions.size(), 4)
				assert_true(sweep_directions.has(Vector2i.UP))
				assert_true(sweep_directions.has(Vector2i.RIGHT))
				assert_true(sweep_directions.has(Vector2i.DOWN))
				assert_true(sweep_directions.has(Vector2i.LEFT))
			seen[shape] = true
			canvas.queue_redraw()
			await get_tree().process_frame
			assert_eq(int(_session.state["combat_tick"]), before_tick,
				"the render wait does not deliver a second simulation step")
			assert_eq(CanonicalHash.of(_session.state), before,
				"threat projection and queued drawing do not mutate the live action")
		if seen.has("line_projectile") and seen.has("single_adjacent"):
			break
	assert_true(seen.has("single_adjacent"), "the real ground enemy entered a melee windup")
	assert_true(seen.has("line_projectile"), "the real gallery enemy entered a ranged windup")


func test_projectile_tip_clamps_at_the_shared_half_cell_wall_before_contact_tick() -> void:
	await _mount()
	await _enter_action()
	var canvas := _session.board_view.canvas
	var before := CanonicalHash.of(_session.state)
	var tick: int = canvas.combat_tick
	# The fixture's partition cell[9,4] is a full wall, immediately after[8,4].
	var projectile := {"cell": [8, 4], "owner_id": "player", "side": "player",
		"facing_x": 1, "facing_y": 0, "next_tick": tick + 1, "ticks_per_cell": 6,
		"z0": 96, "dz": 0, "aim_distance": 2, "travelled": 0}
	var motion: Dictionary = canvas.call("height_projectile_motion", projectile)
	assert_almost_eq(float(motion["progress"]), 0.5, 0.001,
		"five-sixths visual progress stops at the query's half-cell wall plane")
	var boundary: Vector2 = canvas.call("height_ray_point", Vector2(8.5, 4), 96.0)
	assert_almost_eq(float(motion["point"].x), boundary.x, 0.001)
	assert_almost_eq(float(motion["point"].y), boundary.y, 0.001)
	projectile["next_tick"] = tick + 4
	motion = canvas.call("height_projectile_motion", projectile)
	assert_almost_eq(float(motion["progress"]), 1.0 / 3.0, 0.001,
		"a projectile still before the boundary is not jumped to contact")
	var hud: Control = _session.get("room_hud")
	hud.call("present_room", _session.state, "gallery_archer", false,
		"melee target lacks legal height contact", _session.actor_display_names)
	assert_eq(hud.get("facts")["diagnostic"], "基础近战需同层 / 走楼梯")
	assert_eq(hud.get("facts")["raw_diagnostic"], "melee target lacks legal height contact")
	assert_true(hud.get("facts")["height_diagnostic_mapped"])
	assert_eq(CanonicalHash.of(_session.state), before)


func test_wall_plinth_marks_only_authored_wall_cells_and_not_either_stairway() -> void:
	for viewport_size: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(viewport_size)
		await _enter_action()
		var canvas := _session.board_view.canvas
		var before := CanonicalHash.of(_session.state)
		for cell: Vector2i in [Vector2i(9, 4), Vector2i(9, 5)]:
			assert_eq(canvas.terrain_rows[cell.y].substr(cell.x, 1), "#")
			var plinth: Dictionary = canvas.call("height_wall_plinth", cell)
			assert_false(plinth.is_empty(), "the faded central partition retains a solid base")
			var footprint: PackedVector2Array = plinth["footprint"]
			var cap: PackedVector2Array = plinth["cap"]
			var center: Vector2 = canvas.call("order_cell_center_local", cell)
			assert_eq(footprint.size(), 4)
			assert_true(Geometry2D.is_point_in_polygon(center, footprint))
			var cap_center := (cap[0] + cap[1] + cap[2] + cap[3]) * 0.25
			assert_almost_eq(cap_center.x, center.x, 0.001)
			assert_lt(cap_center.y, center.y, "wall base has visible vertical thickness")
			var muzzle: Vector2 = canvas.call("height_ray_point", Vector2(cell), 96.0)
			assert_gt(cap_center.y, muzzle.y, "low plinth does not replace the tall blocking wall")
		for cell: Vector2i in [Vector2i(9, 2), Vector2i(9, 3), Vector2i(9, 6),
				Vector2i(9, 7), Vector2i(10, 2), Vector2i(10, 6), Vector2i(8, 4),
				Vector2i(3, 3), Vector2i(6, 5), Vector2i(5, 1)]:
			var plinth: Dictionary = canvas.call("height_wall_plinth", cell)
			assert_true(plinth.is_empty(), "stairs, ordinary floor, pillars and cargo are not wall bases")
		assert_eq(CanonicalHash.of(_session.state), before)


func test_compact_pause_cue_exposes_wall_contact_stairs_and_actual_resume_controls() -> void:
	for viewport_size: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(viewport_size)
		await _enter_action()
		var before := CanonicalHash.of(_session.state)
		_session._toggle_pause()
		for _frame: int in range(3):
			await get_tree().process_frame
		var hud: Control = _session.get("room_hud")
		var canvas := _session.board_view.canvas
		var factor := float(viewport_size.x) / 640.0
		var logical_size := Vector2(viewport_size) / factor
		var pause_rect: Rect2 = hud.call("height_pause_rect", logical_size)
		pause_rect = Rect2(pause_rect.position * factor, pause_rect.size * factor)
		assert_true(Rect2(Vector2.ZERO, Vector2(viewport_size)).encloses(pause_rect))
		assert_true(_session.paused)
		assert_true(hud.get("facts")["paused"], "draw suppression restores the actual paused view facts")
		var resume: Button = _session.get("_room_pause")
		var exit: Button = _session.get("_room_exit")
		assert_true(resume.is_visible_in_tree())
		assert_false(resume.disabled)
		assert_true(exit.is_visible_in_tree())
		assert_false(exit.disabled)
		assert_false(pause_rect.intersects(resume.get_global_rect()))
		assert_false(pause_rect.intersects(exit.get_global_rect()))
		var w: float = canvas.call("_room_geometry")["half_width"]
		# Cover both measurement fixtures and the default encounter's important cells.
		for cell: Vector2i in [Vector2i(8, 4), Vector2i(10, 4), Vector2i(11, 2),
				Vector2i(9, 6), Vector2i(10, 6), Vector2i(11, 6)]:
			var foot: Vector2 = canvas.call("order_cell_center_local", cell)
			foot = canvas.get_global_transform() * foot
			var body := Rect2(foot - Vector2(w * 0.47, w * 1.4), Vector2(w * 0.94, w * 1.4))
			assert_false(pause_rect.intersects(body), "pause cue leaves wall/stair/gallery bodies readable")
		var contact: Vector2 = canvas.call("height_ray_point", Vector2(8.5, 4), 96.0)
		contact = canvas.get_global_transform() * contact
		assert_false(pause_rect.intersects(Rect2(contact - Vector2(8, 8), Vector2(16, 16))),
			"the paused half-cell contact stays visible below the cue")
		assert_eq(CanonicalHash.of(_session.state), before, "pause layout never changes canonical battle state")


func test_native_scene_draft_and_hud_leave_gallery_bodies_and_footer_clear() -> void:
	for viewport_size: Vector2i in [Vector2i(640, 360), Vector2i(1280, 720)]:
		await _mount(viewport_size)
		var viewport_rect := Rect2(Vector2.ZERO, Vector2(viewport_size))
		var draft_rect: Rect2 = _session.draft_panel.get_global_rect()
		var confirm_control: Control = _session.draft_panel.get("_confirm")
		var confirm_rect: Rect2 = confirm_control.get_global_rect()
		assert_true(viewport_rect.encloses(draft_rect))
		assert_true(draft_rect.encloses(confirm_rect))
		assert_lte(draft_rect.end.y, float(viewport_size.y) - 27.0 * viewport_size.x / 640.0)
		await _enter_action()
		var canvas := _session.board_view.canvas
		var hud: Control = _session.get("room_hud")
		var factor := float(viewport_size.x) / 640.0
		var logical_size := Vector2(viewport_size) / factor
		var legend := Rect2(Vector2(9, 80) * factor, Vector2(147, 31) * factor)
		var context := Rect2(Vector2(9, logical_size.y - 105) * factor, Vector2(168, 50) * factor)
		var footer := Rect2(Vector2(0, logical_size.y - 27) * factor,
			Vector2(logical_size.x, 27) * factor)
		var diagnostic: Rect2 = hud.call("_room_diagnostic_rect", logical_size)
		diagnostic = Rect2(diagnostic.position * factor, diagnostic.size * factor)
		for index: int in range(3):
			var slot: Rect2 = hud.call("_room_prepared_slot_rect", index, logical_size)
			slot = Rect2(slot.position * factor, slot.size * factor)
			assert_false(slot.intersects(context))
			assert_false(slot.intersects(diagnostic))
			assert_false(slot.intersects(footer))
		for actor: Dictionary in canvas.actor_facts:
			var foot: Vector2 = canvas.call("_actor_foot", actor)
			foot = canvas.get_global_transform() * foot
			var w: float = canvas.call("_room_geometry")["half_width"]
			var body := Rect2(foot - Vector2(w * 0.47, w * 1.4), Vector2(w * 0.94, w * 1.4))
			assert_false(body.intersects(legend), "left legend does not hide the gallery archer")
			assert_false(body.intersects(context))
		assert_true(canvas.get("_height_textures").has("stairs_x_up"))
		assert_true(canvas.get("_room_textures").has("bailian_crossbow"))
