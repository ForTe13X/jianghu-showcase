extends "res://labs/combat_rt_lab/presentation/escort_height_hud.gd"
## Compact realtime phase/landing cues; all costs/reasons come from the shared oracle.

var traversal_context: Dictionary = {}


func present_traversal_context(context: Dictionary) -> void:
	traversal_context = context.duplicate(true)
	queue_redraw()


func traversal_context_rect(canvas: Vector2) -> Rect2:
	return Rect2(9, canvas.y - 105, 168, 50)


func _draw() -> void:
	var previous := walk_context
	var active := bool(traversal_context.get("active", false)) \
		and bool(traversal_context.get("visible", false))
	if active:
		walk_context = {}
	super._draw()
	walk_context = previous
	if not bool(traversal_context.get("visible", false)):
		return
	var scale_factor := clampf(size.x / 1280.0, 0.5, 1.5) * 2.0
	draw_set_transform(Vector2.ZERO, 0, Vector2.ONE * scale_factor)
	var canvas := size / scale_factor
	# The common height legend and title are replaced only in this M3 scene.
	_plaque(Rect2(9, 80, 147, 31), Color("#73664c"))
	_copy(Vector2(17, 93), "两处楼梯 · 单向跨渠", 10, Color("#c6b38e"))
	_copy(Vector2(17, 106), "身法手动确认", 10, Color("#c6b38e"))
	draw_rect(Rect2(canvas.x * 0.5 - 60, 47, 120, 14), Color("#161b1b"))
	_copy(Vector2(canvas.x * 0.5 - 24, 58), "越渠试招", 10, Color("#a99b7d"))
	if active:
		var rect := traversal_context_rect(canvas)
		_plaque(rect, Color("#b99b60"))
		var busy := bool(traversal_context.get("busy", false))
		var phase := String(traversal_context.get("phase", "idle"))
		var heading := "起势 · 源格仍占用" if phase == "startup" else "腾空 · 落点已预留" \
			if phase == "air" else "落地 · 收势承诺" if phase == "recovery" else "追风纵 · 气%d" \
			% int(traversal_context.get("qi_cost", 8))
		_copy(rect.position + Vector2(8, 14), heading, 12, Color("#dec48c"))
		if busy:
			_copy(rect.position + Vector2(8, 29), "余%d刻%s" % [int(traversal_context.get("remaining", 0)),
				" · 暂停" if bool(traversal_context.get("paused", false)) else ""], 12)
			_copy(rect.position + Vector2(8, 44), "身法手动确认 · 腾空非无敌", 10, Color("#b9aa86"))
		else:
			_copy(rect.position + Vector2(8, 29), "X 出招 · 预览落点" if bool(traversal_context.get("legal", false)) \
				and bool(facts.get("controller_hints", true)) else "L 出招 · 预览落点" \
				if bool(traversal_context.get("legal", false)) else String(traversal_context.get("reason", "到渠边起跳格")),
				10, Color("#d4bd85") if bool(traversal_context.get("legal", false)) else Color("#cc9b83"))
			_copy(rect.position + Vector2(8, 44), "起%d / 空%d / 收%d刻" % [
				int(traversal_context.get("startup_ticks", 12)), int(traversal_context.get("air_ticks", 18)),
				int(traversal_context.get("recovery_ticks", 12))], 10, Color("#b9aa86"))
	draw_set_transform(Vector2.ZERO)
