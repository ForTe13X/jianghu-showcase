extends GutTest
## Detached pose checks; no claims of sprite identity, loop quality or feel.

const Motion := preload("res://labs/skeleton_lab/presentation/resident_actor_motion.gd")
const SITE := "qinghe.east_teahouse"
const FLOOR := "floor_1"
const A_HE := "npc.qinghe.a_he"
const WALK_ROOT := "res://labs/skeleton_lab/assets/qinghe_town_v3/"


func _address(cell: Array) -> Dictionary:
	return {"site_id": SITE, "floor_id": FLOOR, "cell": cell.duplicate()}


func _edge(from: Array, to: Array) -> Dictionary:
	return {"from": _address(from), "to": _address(to), "kind": "cardinal", "link_id": ""}


func _civil(edges: Array) -> Dictionary:
	return {"movement_edges": edges.duplicate(true)}


func _actor(dx: int = 1, dy: int = 0) -> Dictionary:
	return {"is_moving": true, "move_from_x": 4, "move_from_y": 4,
		"move_to_x": 4 + dx, "move_to_y": 4 + dy,
		"move_start_tick": 100, "move_finish_tick": 120,
		"facing_x": dx, "facing_y": dy}


func _assert_idle(sample: Dictionary, row: int, source: String = "civil") -> void:
	assert_eq(sample, {"moving": false, "row": row, "frame": 0,
		"phase": 0.0, "source": source})


func test_civil_cardinal_edges_select_all_directions_and_stopped_facing() -> void:
	var offsets := [[0, 1], [-1, 0], [1, 0], [0, -1]]
	for row in offsets.size():
		var delta: Array = offsets[row]
		var civil := _civil([_edge([4, 4], [4 + delta[0], 4 + delta[1]])])
		var pose := Motion.civil_sample(civil, 0.5, SITE, FLOOR, row)
		assert_true(pose["moving"])
		assert_eq(pose["row"], row)
		assert_eq(pose["frame"], 3)
		_assert_idle(Motion.civil_sample(civil, 1.0, SITE, FLOOR, row), row)
		_assert_idle(Motion.civil_sample(_civil([]), 0.5, SITE, FLOOR, row), row)


func test_two_edge_turn_uses_the_same_segment_and_phase_as_position() -> void:
	var civil := _civil([_edge([4, 4], [4, 5]), _edge([4, 5], [5, 5])])
	var down := Motion.civil_sample(civil, 0.125, SITE, FLOOR)
	assert_eq(down["row"], 0)
	assert_eq(down["frame"], 1)
	assert_eq(down["phase"], 0.25)
	var turn := Motion.civil_sample(civil, 0.5, SITE, FLOOR)
	assert_eq(turn["row"], 2)
	assert_eq(turn["frame"], 0)
	assert_eq(turn["phase"], 0.0)
	var right := Motion.civil_sample(civil, 0.625, SITE, FLOOR)
	assert_eq(right["row"], 2)
	assert_eq(right["frame"], 1)
	assert_eq(right["phase"], 0.25)


func test_portal_mixed_plane_and_disconnected_edges_cannot_animate_through_walls() -> void:
	var portal := _edge([4, 4], [4, 5])
	portal["kind"] = "portal"
	portal["link_id"] = "tea.door"
	portal["to"]["site_id"] = "street"
	for edges in [[portal], [_edge([4, 3], [4, 4]), portal],
			[_edge([4, 4], [5, 4]), _edge([8, 4], [9, 4])]]:
		_assert_idle(Motion.civil_sample(_civil(edges), 0.25, SITE, FLOOR, 3), 3)
	var foreign := _civil([_edge([4, 4], [5, 4])])
	_assert_idle(Motion.civil_sample(foreign, 0.5, "street", "exterior", 1), 1)
	foreign["movement_edges"][0]["to"]["floor_id"] = "floor_2"
	_assert_idle(Motion.civil_sample(foreign, 0.5, SITE, FLOOR, 1), 1)


func test_invalid_civil_shapes_and_clocks_keep_retained_idle_without_errors() -> void:
	var civil := _civil([_edge([4, 4], [5, 4])])
	for phase in [-0.1, 1.0, 2, INF, NAN, "0.5", true, null]:
		_assert_idle(Motion.civil_sample(civil, phase, SITE, FLOOR, 2), 2)
	for bad in [null, {}, {"movement_edges": "moving"}, _civil([null]),
			_civil([_edge([4, 4], [5, 5])]), _civil([_edge([4.0, 4], [5, 4])]),
			_civil([_edge([4, 4], [5, 4]), _edge([5, 4], [6, 4]), _edge([6, 4], [7, 4])])]:
		_assert_idle(Motion.civil_sample(bad, 0.5, SITE, FLOOR, 2), 2)
	_assert_idle(Motion.civil_sample(civil, 0.5, SITE, FLOOR, 9, true), 0)


func test_held_civil_sample_stays_idle_but_act_is_selected_before_civil_pause() -> void:
	var civil := _civil([_edge([4, 4], [4, 3])])
	_assert_idle(Motion.sample(civil, 0.5, SITE, FLOOR, 3, true), 3)
	var actor := _actor()
	var pose := Motion.sample(civil, 0.5, SITE, FLOOR, 3, true, actor, 115)
	assert_eq(pose, {"moving": true, "row": 2, "frame": 4, "phase": 0.75, "source": "act"})
	for _read in 6:
		assert_eq(Motion.sample(civil, 0.5, SITE, FLOOR, 3, true, actor, 115), pose,
			"holding accepted ACT ticks cannot advance gait through repeated reads")
	_assert_idle(Motion.sample(civil, 0.5, SITE, FLOOR, 3, false, {}, 115), 3, "act")


func test_act_cardinal_commitment_uses_all_six_frames_and_actor_idle_facing() -> void:
	var offsets := [[0, 1], [-1, 0], [1, 0], [0, -1]]
	for row in offsets.size():
		var offset: Array = offsets[row]
		var actor := _actor(offset[0], offset[1])
		var pose_ticks := [100, 104, 107, 110, 114, 117]
		for frame in 6:
			var pose := Motion.act_sample(actor, pose_ticks[frame], 0)
			assert_true(pose["moving"])
			assert_eq(pose["row"], row)
			assert_eq(pose["frame"], frame)
		_assert_idle(Motion.act_sample(actor, 120, 0), row, "act")
		_assert_idle(Motion.act_sample(actor, 99, 0), row, "act")
		actor["is_moving"] = false
		_assert_idle(Motion.act_sample(actor, 110, 0), row, "act")


func test_invalid_act_commitment_cannot_animate_or_fall_back_to_civil() -> void:
	for mutation in [{"move_finish_tick": 100}, {"move_start_tick": -1},
			{"move_to_y": 5}, {"move_to_x": 4}, {"move_from_x": 4.0},
			{"is_moving": 1}, {"move_finish_tick": "120"}]:
		var actor := _actor()
		actor.merge(mutation, true)
		_assert_idle(Motion.act_sample(actor, 110, 1), 1, "act")
	for tick in [-1, 110.0, "110", null, true]:
		_assert_idle(Motion.act_sample(_actor(), tick, 1), 1, "act")
	var civil := _civil([_edge([4, 4], [5, 4])])
	_assert_idle(Motion.sample(civil, 0.5, SITE, FLOOR, 1, false, "invalid", 110), 1, "act")


func test_art_registry_requires_explicit_exact_admission_and_keeps_native_idle() -> void:
	var names := {A_HE: "a_he", "npc.qinghe.lin_wan": "lin_wan",
		"npc.qinghe.lu_qing": "lu_qing", "npc.qinghe.shen_shuoshu": "storyteller"}
	var motion := Motion.civil_sample(_civil([_edge([4, 4], [4, 3])]), 0.99, SITE, FLOOR)
	for npc_id: String in names:
		var stem := "actor_" + String(names[npc_id])
		var idle := Motion.art_selection(npc_id, motion)
		assert_eq(idle["path"], WALK_ROOT + stem + ".png")
		assert_eq(idle["region"], Rect2(0, 144, 48, 48))
		assert_false(idle["uses_walk_art"])
		var admitted := {npc_id: WALK_ROOT + stem + "_walk6.png"}
		var walk := Motion.art_selection(npc_id, motion, admitted)
		assert_eq(walk["path"], admitted[npc_id])
		assert_eq(walk["region"], Rect2(240, 144, 48, 48))
		assert_true(walk["uses_walk_art"])
		var stopped := Motion.art_selection(npc_id, Motion.civil_sample(_civil([]), 0.5, SITE, FLOOR, 3), admitted)
		assert_eq(stopped, idle, "admitted walk does not replace unchanged directional idle")
	var wrong := Motion.art_selection(A_HE, motion, {A_HE: WALK_ROOT + "actor_lu_qing_walk6.png"})
	assert_false(wrong["uses_walk_art"], "one person's admission cannot borrow another identity")
	assert_eq(Motion.art_selection("npc.unknown", motion, {"npc.unknown": "anything"})["path"], "")


func test_sampling_and_art_selection_never_mutate_sources_or_retain_output_aliases() -> void:
	var civil := _civil([_edge([4, 4], [5, 4]), _edge([5, 4], [5, 3])])
	var actor := _actor()
	var admitted := {A_HE: WALK_ROOT + "actor_a_he_walk6.png"}
	var before := var_to_bytes([civil, actor, admitted])
	var first := Motion.sample(civil, 0.625, SITE, FLOOR, 0)
	var expected := first.duplicate(true)
	var art := Motion.art_selection(A_HE, first, admitted)
	first["row"] = 0
	art["path"] = "replacement"
	assert_eq(Motion.sample(civil, 0.625, SITE, FLOOR), expected)
	Motion.act_sample(actor, 110)
	assert_eq(var_to_bytes([civil, actor, admitted]), before)
