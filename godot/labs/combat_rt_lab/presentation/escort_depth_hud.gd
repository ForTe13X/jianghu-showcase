extends "res://labs/combat_rt_lab/presentation/escort_midpoint_hud.gd"
## Compact rails leave the broad 2.5D floor and its grounded actors visible.


func role_target_rect(canvas: Vector2) -> Rect2:
	return Rect2(canvas.x - 167, 8, 158, 40)


func role_context_rect(_canvas: Vector2) -> Rect2:
	return Rect2(8, 174, 88, 64)


func _room_diagnostic_rect(canvas: Vector2) -> Rect2:
	return Rect2(canvas.x - 96, 175, 88, 75)


func height_pause_rect(_canvas: Vector2) -> Rect2:
	return Rect2(8, 94, 88, 40)


func depth_pause_copy_facts(canvas: Vector2, controller: bool) -> Dictionary:
	var rect := height_pause_rect(canvas)
	var lines: Array[Dictionary] = []
	for entry: Array in [["已暂停", 14], ["Start 继续" if controller else "Space 继续", 29]]:
		var text := String(entry[0])
		var position := rect.position + Vector2(6, int(entry[1]))
		var extent := HUD_FONT.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, 10)
		lines.append({"text": text, "position": position, "font_size": 10,
			"bounds": Rect2(position - Vector2(0, HUD_FONT.get_ascent(10)),
				Vector2(extent.x, HUD_FONT.get_height(10)))})
	return {"rect": rect, "lines": lines}


func _draw_depth_pause(canvas: Vector2, controller: bool) -> void:
	var copy := depth_pause_copy_facts(canvas, controller)
	_plaque(copy["rect"], Color("#d4bb85"))
	for line: Dictionary in copy["lines"]:
		_copy(line["position"], line["text"], line["font_size"], Color("#d4bb85"))


func _rail_copy(rect: Rect2, heading: String, detail: String, color: Color) -> void:
	_plaque(rect, color)
	_copy(rect.position + Vector2(6, 14), heading.left(7), 10, color, rect.size.x - 12)
	for index: int in range(3):
		if index * 7 >= detail.length():
			break
		_copy(rect.position + Vector2(6, 29 + index * 12), detail.substr(index * 7, 7), 10,
			Color("#c5bfaa"), rect.size.x - 12)


func _draw() -> void:
	if facts.is_empty():
		return
	var state: Dictionary = facts.get("state", {})
	var hero: Dictionary = state.get("actors", {}).get("player", {})
	if hero.is_empty():
		return
	var factor := maxf(0.5, minf(size.x / 640.0, size.y / 360.0))
	draw_set_transform(Vector2.ZERO, 0, Vector2.ONE * factor)
	var canvas := size / factor
	var stats: Dictionary = hero.get("stats", {})
	var controller := bool(facts.get("controller_hints", true))
	var drafting := String(state.get("phase", "")) == "draft"
	var terminal := String(state.get("terminal_result", ""))
	var paused := bool(facts.get("paused", false))
	_plaque(Rect2(8, 8, 159, 40))
	_copy(Vector2(15, 22), "陈羽", 12)
	_copy(Vector2(63, 21), "气血 %d/%d" % [int(stats.get("hp", 0)), int(stats.get("hp_max", 1))], 10)
	var hp := clampf(float(stats.get("hp", 0)) / maxf(1, float(stats.get("hp_max", 1))), 0, 1)
	draw_rect(Rect2(15, 27, 144, 4), Color("#473b31"))
	draw_rect(Rect2(15, 27, 144 * hp, 4), Color("#b46b59"))
	_copy(Vector2(15, 42), "气 %d/%d   势 %d" % [int(stats.get("qi", 0)), int(stats.get("qi_max", 1)),
		int(hero.get("poise", stats.get("poise", 0)))], 10, Color("#c0cbb6"))
	_plaque(Rect2(canvas.x * 0.5 - 69, 8, 138, 26))
	_copy(Vector2(canvas.x * 0.5 - 56, 26), "镖局账房", 14, Color("#dbc294"))
	var mode := String(hero.get("control_mode", "manual"))
	var mode_copy := "手动" if mode == "manual" else "辅助" if mode == "assist" else "自动"
	_copy(Vector2(canvas.x * 0.5 - 66, 46), "理招 · 战斗冻结" if drafting else mode_copy + (" · R3 切换" if controller else " · M 切换"), 10, Color("#b9b698"))
	var target := role_target_summary()
	if not target.is_empty():
		var rect := role_target_rect(canvas)
		_plaque(rect, Color("#7d6249"))
		_copy(rect.position + Vector2(7, 14), String(target["name"]) + "  " + String(target["status"]), 10,
			Color("#efc780") if bool(target["counter_open"]) else Color("#d7c3a3"), rect.size.x - 14)
		_copy(rect.position + Vector2(7, 30), "%d/%d  %s" % [int(target["hp"]), int(target["hp_max"]),
			"LB/RB 选敌" if controller else "Q/E 选敌"], 10, Color("#bdb6a2"), rect.size.x - 14)
	if paused:
		_draw_depth_pause(canvas, controller)
	elif not terminal.is_empty():
		_plaque(Rect2(canvas.x * 0.5 - 96, canvas.y * 0.5 - 28, 192, 56))
		_copy(Vector2(canvas.x * 0.5 - 24, canvas.y * 0.5 - 7), "胜出" if terminal == "player_win" else "战局结束", 16)
		_copy(Vector2(canvas.x * 0.5 - 84, canvas.y * 0.5 + 15), "独立试验 · 无世界结算", 12, Color("#c4b494"))
	if not drafting and terminal.is_empty():
		var summary := midpoint_walk_summary()
		if bool(traversal_context.get("active", false)) and bool(traversal_context.get("visible", false)):
			var phase := String(traversal_context.get("phase", "idle"))
			_rail_copy(role_context_rect(canvas), "追风纵" if phase == "idle" else "腾空" if phase == "air" else "起落承诺",
				"X 出招 · 跨渠" if bool(traversal_context.get("legal", false)) else String(traversal_context.get("reason", "落点已预留")), Color("#cfb87f"))
		elif bool(summary.get("moving", false)):
			_rail_copy(role_context_rect(canvas), "已换格" if bool(summary.get("committed", false)) else "换步中",
				"收步余%d · 实心所在 空心预留" % int(summary.get("finish_remaining", 0)), Color("#b0c6ae"))
		var diagnostic := String(facts.get("diagnostic", ""))
		if not diagnostic.is_empty():
			_rail_copy(_room_diagnostic_rect(canvas), "动作未执行", diagnostic, Color("#d8aa85"))
	draw_rect(Rect2(0, canvas.y - 27, canvas.x, 27), Color("#121816ed"))
	draw_line(Vector2(0, canvas.y - 27), Vector2(canvas.x, canvas.y - 27), Color("#8c7850"), 1)
	var controls := role_action_controls(controller)
	if paused:
		controls = "Start 继续 · 十字键 选择 · A 确认" if controller else "Space 继续 · 方向键 选择 · Enter 确认"
	elif drafting:
		controls = "十字键 选择 · A 选取/确认 · Start 暂停" if controller else "方向键 选择 · Enter 选取/确认"
	elif not terminal.is_empty():
		controls = ("A" if controller else "Enter") + " · " + String(facts.get("exit_label", "退出试验"))
	_copy(Vector2(12, canvas.y - 10), controls, 12)
	draw_set_transform(Vector2.ZERO)
