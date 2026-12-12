extends "res://labs/combat_rt_lab/presentation/escort_roles_hud.gd"
## Keep card/target hierarchy; one compact cue explains the ordinary step commitment.

const MidpointGrid = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")


func _draw_role_queue(_state: Dictionary, _canvas: Vector2, _controller: bool) -> void:
	# Ordered cards live over the protagonist; draft retains full offer/slot detail.
	pass


func role_context_rect(canvas: Vector2) -> Rect2:
	return Rect2(9, canvas.y - 163, 136, 41)


func _room_diagnostic_rect(canvas: Vector2) -> Rect2:
	return Rect2(9, canvas.y - 114, 136, 57)


func role_action_controls(controller: bool) -> String:
	return "十字键 移动 · A 普攻 · LT 格挡 · X 出招 · Y 切牌 · Start 暂停" if controller \
		else "WASD 移动 · J 普攻 · K 格挡 · L 出招 · U 切牌 · Space 暂停"


func _draw_role_diagnostic(canvas: Vector2, diagnostic: String) -> void:
	var rect := _room_diagnostic_rect(canvas)
	_plaque(rect, Color("#7e5f44"))
	_copy(rect.position + Vector2(8, 14), "动作未执行", 10, Color("#dfb28d"), rect.size.x - 16)
	# Keep failure copy in the left rail so the square board remains unobstructed.
	for line_index: int in range(2):
		var copy := diagnostic.substr(line_index * 12, 12)
		if line_index == 1 and diagnostic.length() > 24:
			copy = copy.left(11) + "…"
		_copy(rect.position + Vector2(8, 29 + line_index * 12), copy, 10, Color("#dfb28d"), rect.size.x - 16)


func present_room(session_state: Dictionary, selected_id: String, paused: bool,
		diagnostic: String, names: Dictionary, exit_label: String = "退出试验",
		controller_hints: bool = true) -> void:
	var displayed := diagnostic
	match diagnostic:
		"attack fixedpoint aim is invalid":
			displayed = "射线已变，出招取消"
		"melee target lacks legal spatial contact":
			displayed = "目标已离开近身范围"
		"destination occupied for player":
			displayed = "目标格已被占据"
	super.present_room(session_state, selected_id, paused, displayed, names,
		exit_label, controller_hints)
	# Translation is local copy only. The session/replay keep their exact diagnostic.
	facts["raw_diagnostic"] = diagnostic
	facts["midpoint_diagnostic_mapped"] = displayed != diagnostic


func midpoint_walk_summary() -> Dictionary:
	var state: Dictionary = facts.get("state", {})
	var policy := String(state.get("board", {}).get("movement_commit_policy", ""))
	if policy not in ["midpoint_v1", "end_step"]:
		return {}
	var hero: Dictionary = state.get("actors", {}).get("player", {})
	if hero.is_empty() or String(hero.get("lightness_phase", "idle")) != "idle" \
			or bool(hero.get("is_downed", false)) or bool(hero.get("is_escaped", false)) \
			or not String(state.get("terminal_result", "")).is_empty():
		return {}
	var tick := int(state.get("spatial_tick", 0))
	var moving := bool(hero.get("is_moving", false))
	var commit_tick := int(hero.get("move_commit_tick", tick)) if policy == "midpoint_v1" \
		else int(hero.get("move_finish_tick", tick))
	var to := [int(hero.get("move_to_x", -1)), int(hero.get("move_to_y", -1))]
	var reserved := moving and not bool(hero.get("move_committed", false)) \
		and MidpointGrid.reservation_at(state.get("move_reservations", []), to) == "player"
	return {"policy": policy, "moving": moving, "committed": moving and bool(hero.get("move_committed", false)),
		"current_cell": [int(hero.get("cell_x", -1)), int(hero.get("cell_y", -1))],
		"reserved": reserved, "reserved_cell": to if reserved else [],
		"commit_remaining": maxi(0, commit_tick - tick) if moving else 0,
		"finish_remaining": maxi(0, int(hero.get("move_finish_tick", tick)) - tick) if moving else 0}


func _draw() -> void:
	super._draw()
	var state: Dictionary = facts.get("state", {})
	if facts.is_empty() or String(state.get("phase", "")) == "draft":
		return
	var scale_factor := clampf(size.x / 1280.0, 0.5, 1.5) * 2.0
	draw_set_transform(Vector2.ZERO, 0, Vector2.ONE * scale_factor)
	var canvas := size / scale_factor
	draw_rect(Rect2(canvas.x * 0.5 - 60, 34, 120, 16), Color("#161b1b"))
	var caption := "步尾换格 · 对照" if String(state.get("board", {}).get("movement_commit_policy", "")) == "end_step" \
		else "换步避弩"
	_copy(Vector2(canvas.x * 0.5 - caption.length() * 6, 45), caption, 12, Color("#b5c3aa"))
	draw_set_transform(Vector2.ZERO)


func _draw_role_context(canvas: Vector2, controller: bool) -> void:
	if bool(traversal_context.get("active", false)) and bool(traversal_context.get("visible", false)):
		super._draw_role_context(canvas, controller)
		return
	var summary := midpoint_walk_summary()
	if summary.is_empty() or not bool(summary["moving"]):
		super._draw_role_context(canvas, controller)
		return
	var rect := role_context_rect(canvas)
	_plaque(rect, Color("#8ca996"))
	var heading := "已换格 · 收步余%d" % int(summary["finish_remaining"]) \
		if bool(summary["committed"]) else "换格余%d · 收步%d" % [
			int(summary["commit_remaining"]), int(summary["finish_remaining"])]
	_copy(rect.position + Vector2(8, 14), heading, 10, Color("#d4e2d3"), rect.size.x - 16)
	_copy(rect.position + Vector2(8, 29), "实心所在 · 空心预留" \
		if bool(summary["reserved"]) else "实心所在 · 收步中", 10, Color("#b3c1ad"), rect.size.x - 16)
