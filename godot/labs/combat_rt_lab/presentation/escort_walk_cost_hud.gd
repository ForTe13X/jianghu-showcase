extends "res://labs/combat_rt_lab/presentation/escort_accounts_hud.gd"
## Compact terrain context; all displayed durations come from the session projection.

var walk_context: Dictionary = {}


func present_room(session_state: Dictionary, selected_id: String, paused: bool,
		diagnostic: String, names: Dictionary, exit_label: String = "退出试验",
		controller_hints: bool = true) -> void:
	var displayed_diagnostic := diagnostic
	var suppressed := false
	if diagnostic.begins_with("downed actor ") and diagnostic.ends_with(" cannot act"):
		var actor_id := diagnostic.trim_prefix("downed actor ").trim_suffix(" cannot act")
		var actor: Dictionary = session_state.get("actors", {}).get(actor_id, {})
		if diagnostic == "downed actor %s cannot act" % actor_id \
				and String(actor.get("side", "")) == "enemy" and bool(actor.get("is_downed", false)):
			displayed_diagnostic = ""
			suppressed = true
	super.present_room(session_state, selected_id, paused, displayed_diagnostic, names,
		exit_label, controller_hints)
	# Preserve the raw diagnostic for evidence while omitting only this stale NPC delivery.
	facts["raw_diagnostic"] = diagnostic
	facts["suppressed_down_enemy_diagnostic"] = suppressed


func _room_prepared_slot_rect(index: int, canvas: Vector2) -> Rect2:
	return Rect2(9 + 146 * index, canvas.y - 51, 140, 21)


func _room_diagnostic_rect(canvas: Vector2) -> Rect2:
	return Rect2(185, canvas.y - 74, canvas.x - 194, 19)


func present_walk_context(context: Dictionary) -> void:
	walk_context = context.duplicate(true)
	queue_redraw()


func _draw() -> void:
	super._draw()
	if walk_context.is_empty() or not bool(walk_context.get("visible", false)):
		return
	var display_scale := clampf(size.x / 1280.0, 0.5, 1.5)
	var scale_factor := display_scale * 2.0
	draw_set_transform(Vector2.ZERO, 0, Vector2.ONE * scale_factor)
	var canvas := size / scale_factor
	# The horizontal queue ends three logical pixels above the footer. Context
	# occupies the lower-left margin, leaving the measured west apron exposed.
	_plaque(Rect2(canvas.x - 151, 141, 142, 54), Color("#73664c"))
	_copy(Vector2(canvas.x - 143, 154), "地表 · 基准步时", 10, Color("#b9aa86"))
	var legend: Dictionary = walk_context.get("legend", {})
	_copy(Vector2(canvas.x - 143, 169), "石%d  木%d  泥%d刻" % [
		int(legend.get("stone", 0)), int(legend.get("wood", 0)), int(legend.get("mud", 0))], 10)
	_copy(Vector2(canvas.x - 143, 185), "当前步速 %d%%" % roundi(
		float(walk_context.get("move_rate_bp", 10000)) / 100.0), 10, Color("#b9aa86"))
	var context_top := canvas.y - 105.0
	_plaque(Rect2(9, context_top, 168, 50), Color("#9c8050"))
	var transition := "%s→%s" % [String(walk_context.get("from_surface", "")),
		String(walk_context.get("to_surface", ""))]
	_copy(Vector2(17, context_top + 14), transition, 12, Color("#dec48c"))
	if bool(walk_context.get("accepted", false)):
		_copy(Vector2(17, context_top + 29), "已起步 %d刻" % int(walk_context.get("duration", 0)), 12)
		_copy(Vector2(17, context_top + 44), "余%d刻%s" % [int(walk_context.get("remaining", 0)),
			" · 暂停" if bool(walk_context.get("paused", false)) else ""], 10, Color("#c3b894"))
	elif bool(walk_context.get("legal", false)):
		_copy(Vector2(17, context_top + 29), "邻格 %d刻" % int(walk_context.get("duration", 0)), 12)
		_copy(Vector2(17, context_top + 44), "相邻步行预览", 10, Color("#a99b7d"))
	else:
		_copy(Vector2(17, context_top + 29), String(walk_context.get("reason", "不可行走")), 12, Color("#cc9b83"))
		_copy(Vector2(17, context_top + 44), "未起步", 10, Color("#a99b7d"))
	_copy(Vector2(canvas.x * 0.5 - 24, 58), String(walk_context.get("fixture_label", "")), 10, Color("#a99b7d"))
	draw_set_transform(Vector2.ZERO)
