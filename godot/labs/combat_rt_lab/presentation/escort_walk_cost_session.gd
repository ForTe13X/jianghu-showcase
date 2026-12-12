extends "res://labs/combat_rt_lab/presentation/escort_accounts_session.gd"
## M1 room variant: movement cues are local projections of the shared timing rule.

const WalkHud = preload("res://labs/combat_rt_lab/presentation/escort_walk_cost_hud.gd")
const WalkGrid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
var _walk_built := false
var _walk_context: Dictionary = {}


func _ready() -> void:
	super._ready()
	remove_child(room_hud)
	room_hud.queue_free()
	room_hud = WalkHud.new()
	room_hud.name = "WalkCostHud"
	add_child(room_hud)
	room_hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	room_hud.z_index = 5
	_walk_built = true
	_refresh()


func _room_move_input_interval(hero: Dictionary, destination: Vector2i) -> int:
	var duration := WalkGrid.walk_ticks(state.get("board", {}),
		[int(hero["cell_x"]), int(hero["cell_y"])], [destination.x, destination.y],
		int(hero.get("move_rate_bp", 10000)))
	return duration if duration > 0 else super._room_move_input_interval(hero, destination)


func _refresh() -> void:
	super._refresh()
	if not _walk_built or state.is_empty():
		return
	_walk_context = _build_walk_context()
	board_view.canvas.call("present_walk_context", state.get("board", {}), _walk_context)
	room_hud.call("present_walk_context", _walk_context)


func _build_walk_context() -> Dictionary:
	return _project_walk_context(state)


func _project_walk_context(display_state: Dictionary) -> Dictionary:
	var board: Dictionary = display_state.get("board", {})
	var hero: Dictionary = display_state.get("actors", {}).get(_hero_id, {})
	if hero.is_empty() or not board.has("movement_timing"):
		return {}
	var rate := int(hero.get("move_rate_bp", 10000))
	var context := {"visible": String(display_state.get("phase", "")) == "action"
		and String(display_state.get("terminal_result", "")).is_empty()
		and not bool(hero.get("is_downed", false)) and not bool(hero.get("is_escaped", false)),
		"paused": paused, "move_rate_bp": rate,
		"fixture_label": "步行对照" if String(display_state.get("scenario_id", "")).contains("measure_") else "账房交锋",
		"legend": {"stone": WalkGrid.walk_ticks(board, [2, 6], [3, 6]),
			"wood": WalkGrid.walk_ticks(board, [4, 6], [5, 6]),
			"mud": WalkGrid.walk_ticks(board, [0, 6], [1, 6])}}
	if not bool(context["visible"]):
		return context
	var tick := int(display_state.get("combat_tick", 0))
	var from: Array = [int(hero["cell_x"]), int(hero["cell_y"])]
	var to: Array
	var accepted := bool(hero.get("is_moving", false))
	if accepted:
		from = [int(hero["move_from_x"]), int(hero["move_from_y"])]
		to = [int(hero["move_to_x"]), int(hero["move_to_y"])]
		# Accepted commitments keep their locked time even if speed later changes.
		context["duration"] = int(hero["move_finish_tick"]) - int(hero["move_start_tick"])
		context["remaining"] = maxi(0, int(hero["move_finish_tick"]) - tick)
		context["legal"] = true
		context["reason"] = ""
	else:
		var direction := _walk_preview_direction(hero)
		to = [int(from[0]) + direction.x, int(from[1]) + direction.y]
		var duration := WalkGrid.walk_ticks(board, from, to, rate)
		var reason := ""
		if duration < 1:
			reason = "墙 / 边界"
		elif not WalkGrid.occupant_at(display_state.get("occupancy", []), to).is_empty():
			reason = "有人占格"
		elif not WalkGrid.reservation_at(display_state.get("move_reservations", []), to).is_empty():
			reason = "落点已预留"
		elif tick < int(hero.get("hard_cc_until_tick", 0)) or tick < int(hero.get("root_until_tick", 0)):
			reason = "当前受制"
		context["duration"] = duration
		context["remaining"] = 0
		context["legal"] = reason.is_empty()
		context["reason"] = reason
	context["accepted"] = accepted
	context["from_cell"] = from
	context["to_cell"] = to
	context["from_surface"] = _walk_surface_name(board, from)
	context["to_surface"] = _walk_surface_name(board, to)
	return context


func _walk_preview_direction(hero: Dictionary) -> Vector2i:
	# Read the same cardinal priority without consuming input or clearing latches.
	if not paused and not _gameplay_ui_has_focus():
		for action: String in ["rt08_up", "rt08_down", "rt08_left", "rt08_right"]:
			if Input.is_action_pressed(action) and not _input_blocked_until_release.has(action):
				return ROOM_MOVE_OFFSETS[action] as Vector2i
	var direction := Vector2i(int(hero.get("facing_x", 0)), int(hero.get("facing_y", 0)))
	return direction if absi(direction.x) + absi(direction.y) == 1 else Vector2i.LEFT


func _walk_surface_name(board: Dictionary, cell: Array) -> String:
	if not WalkGrid.is_walkable(board, cell):
		return "阻挡"
	for entry: Dictionary in board.get("tile_metadata", {}).get("walk_costs_bp", []):
		if entry.get("cell", []) == cell:
			return "石路" if int(entry.get("cost_bp", 10000)) == 8000 else "泥地" \
				if int(entry.get("cost_bp", 10000)) == 18000 else "木地"
	return "木地"
