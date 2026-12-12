extends "res://labs/combat_rt_lab/presentation/escort_walk_cost_hud.gd"
## Keep the right gallery free; compact height context stays in the outer margins.


func present_room(session_state: Dictionary, selected_id: String, paused: bool,
		diagnostic: String, names: Dictionary, exit_label: String = "退出试验",
		controller_hints: bool = true) -> void:
	var displayed := "基础近战需同层 / 走楼梯" \
		if diagnostic == "melee target lacks legal height contact" else diagnostic
	super.present_room(session_state, selected_id, paused, displayed, names,
		exit_label, controller_hints)
	facts["raw_diagnostic"] = diagnostic
	facts["height_diagnostic_mapped"] = displayed != diagnostic


func _draw() -> void:
	# Reuse the room HUD and M1 queue/diagnostic hooks, without its gallery-side plaque.
	var context := walk_context
	var paused := bool(facts.get("paused", false))
	var original_facts := facts
	if paused:
		# Suppress only the inherited central pause/result drawing. These local
		# view copies never enter the session; live Resume/Exit controls stay put.
		facts = facts.duplicate()
		facts["paused"] = false
		var display_state: Dictionary = facts.get("state", {}).duplicate()
		display_state["terminal_result"] = ""
		facts["state"] = display_state
	walk_context = {}
	super._draw()
	walk_context = context
	facts = original_facts
	if not paused and (context.is_empty() or not bool(context.get("visible", false))):
		return
	var display_scale := clampf(size.x / 1280.0, 0.5, 1.5)
	var scale_factor := display_scale * 2.0
	draw_set_transform(Vector2.ZERO, 0, Vector2.ONE * scale_factor)
	var canvas := size / scale_factor
	if paused:
		var pause_rect := height_pause_rect(canvas)
		_plaque(pause_rect, Color("#b29668"))
		var controller := bool(facts.get("controller_hints", true))
		_copy(pause_rect.position + Vector2(10, 17),
			"已暂停 · Start 继续" if controller else "已暂停 · Space 继续", 12)
		# Restore the paused input hints after the inherited action/draft footer.
		draw_rect(Rect2(0, canvas.y - 27, canvas.x, 27), Color("#121816ed"))
		draw_line(Vector2(0, canvas.y - 27), Vector2(canvas.x, canvas.y - 27), Color("#8c7850"), 1)
		_copy(Vector2(12, canvas.y - 10), "Start 继续 · 十字键 选择 · A 确认" if controller \
			else "Space 继续 · 方向键 选择 · Enter 确认", 12)
	if context.is_empty() or not bool(context.get("visible", false)):
		draw_set_transform(Vector2.ZERO)
		return
	_plaque(Rect2(9, 80, 147, 31), Color("#73664c"))
	var legend: Dictionary = context.get("legend", {})
	_copy(Vector2(17, 92), "石%d 木%d 泥%d刻" % [int(legend.get("stone", 0)),
		int(legend.get("wood", 0)), int(legend.get("mud", 0))], 10, Color("#b9aa86"))
	_copy(Vector2(17, 105), "两处楼梯 · H0 / H1", 10, Color("#c6b38e"))
	var top := canvas.y - 105.0
	_plaque(Rect2(9, top, 168, 50), Color("#9c8050"))
	var change := int(context.get("height_change", 0))
	var transition := "上阶" if change > 0 else "下阶" if change < 0 else "平地"
	var from_height := int(context.get("from_height", -1))
	var to_height := int(context.get("to_height", -1))
	var heading := "%s H%d→H%d" % [transition, from_height, to_height] \
		if to_height >= 0 else "%s→阻挡" % String(context.get("from_surface", ""))
	_copy(Vector2(17, top + 14), heading, 12, Color("#dec48c"))
	if bool(context.get("accepted", false)):
		_copy(Vector2(17, top + 29), "已起步 %d刻" % int(context.get("duration", 0)), 12)
		_copy(Vector2(17, top + 44), "余%d刻%s" % [int(context.get("remaining", 0)),
			" · 暂停" if bool(context.get("paused", false)) else ""], 10, Color("#c3b894"))
	elif bool(context.get("legal", false)):
		_copy(Vector2(17, top + 29), "邻格 %d刻" % int(context.get("duration", 0)), 12)
		_copy(Vector2(17, top + 44), "普通步行 · 楼梯连通" if change != 0 else "相邻步行预览",
			10, Color("#a99b7d"))
	else:
		_copy(Vector2(17, top + 29), String(context.get("reason", "不可行走")), 10, Color("#cc9b83"))
		_copy(Vector2(17, top + 44), "未起步", 10, Color("#a99b7d"))
	_copy(Vector2(canvas.x * 0.5 - 24, 58), "高差试招", 10, Color("#a99b7d"))
	draw_set_transform(Vector2.ZERO)


func height_pause_rect(canvas: Vector2) -> Rect2:
	return Rect2(canvas.x * 0.5 - 90, 63, 180, 25)
