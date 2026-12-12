extends "res://labs/combat_rt_lab/presentation/escort_depth_hud.gd"
## Compact source-world vitals. Only a host receipt permits a saved-outcome claim.

var _host_receipt: Dictionary = {}
var _host_diagnostic := ""


func present_host_state(receipt: Dictionary, diagnostic: String) -> void:
	_host_receipt = receipt.duplicate(true)
	_host_diagnostic = diagnostic
	queue_redraw()


func role_target_summary() -> Dictionary:
	var summary := super.role_target_summary()
	if not summary.is_empty() and String(summary.get("status", "")) == "蓄弩":
		summary["status"] = "起手"
	return summary


func world_summary() -> Dictionary:
	var state: Dictionary = facts.get("state", {})
	var hero: Dictionary = state.get("actors", {}).get("player", {})
	var stats: Dictionary = hero.get("stats", {})
	var terminal := String(state.get("terminal_result", ""))
	var projectiles: Variant = state.get("projectiles", null)
	var drained := not terminal.is_empty() and projectiles is Array and (projectiles as Array).is_empty()
	var result_copy := ""
	if not terminal.is_empty():
		result_copy = "世界结算已保存" if not _host_receipt.is_empty() else \
			"返回后保存战果" if drained else "余招仍在落定"
	return {"hp": int(stats.get("hp", 0)), "hp_max": int(stats.get("hp_max", 1)),
		"qi": int(stats.get("qi", 0)), "qi_max": int(stats.get("qi_max", 1)),
		"poise": int(stats.get("poise", 0)), "mode": String(hero.get("control_mode", "manual")),
		"terminal": terminal, "drained": drained, "settled": not _host_receipt.is_empty(),
		"result_copy": result_copy, "host_diagnostic": _host_diagnostic,
		"retry_visible": not _host_diagnostic.is_empty()}


func _draw() -> void:
	if facts.is_empty() or (facts.get("state", {}).get("actors", {}).get("player", {}) as Dictionary).is_empty():
		return
	var state: Dictionary = facts["state"]
	var summary := world_summary()
	var controller := bool(facts.get("controller_hints", true))
	var drafting := String(state.get("phase", "")) == "draft"
	var paused := bool(facts.get("paused", false))
	var terminal := String(summary["terminal"])
	var factor := maxf(0.5, minf(size.x / 640.0, size.y / 360.0))
	draw_set_transform(Vector2.ZERO, 0, Vector2.ONE * factor)
	var canvas := size / factor
	if drafting and not paused:
		# The fixed detail/offer/queue sidebar owns the left200logical pixels.
		# Keep only source vitals and the current opponent above the live board.
		draw_rect(Rect2(200, 0, maxf(1, canvas.x - 200), 36), Color("#121816ed"))
		_copy(Vector2(208, 14), String(facts.get("names", {}).get("player", "陈羽")), 11)
		_copy(Vector2(208, 29), "血 %d/%d" % [summary["hp"], summary["hp_max"]], 10)
		_copy(Vector2(306, 22), "战斗暂停", 10, Color("#b9b698"))
		var draft_target := role_target_summary()
		if not draft_target.is_empty():
			_copy(Vector2(canvas.x - 164, 14), String(draft_target["name"]), 10, Color("#d7c3a3"), 156)
			_copy(Vector2(canvas.x - 164, 29), "%d/%d血" % [draft_target["hp"], draft_target["hp_max"]], 10, Color("#bdb6a2"), 156)
		draw_set_transform(Vector2.ZERO)
		return
	_plaque(Rect2(8, 8, 168, 44), Color("#6e8275"))
	_copy(Vector2(15, 22), String(facts.get("names", {}).get("player", "陈羽")), 12)
	_copy(Vector2(64, 21), "%d/%d" % [summary["hp"], summary["hp_max"]], 10)
	draw_rect(Rect2(15, 27, 153, 4), Color("#473b31"))
	draw_rect(Rect2(15, 27, 153 * clampf(float(summary["hp"]) / maxf(1, float(summary["hp_max"])), 0, 1), 4), Color("#b75b55"))
	_copy(Vector2(15, 45), "气 %d/%d  势 %d" % [summary["qi"], summary["qi_max"], summary["poise"]], 10, Color("#b5ccc2"))
	_plaque(Rect2(canvas.x * 0.5 - 49, 8, 98, 26))
	_copy(Vector2(canvas.x * 0.5 - 28, 26), "乱葬岗", 14, Color("#dbc294"))
	var mode := String(summary["mode"])
	var mode_copy := "手动" if mode == "manual" else "辅助" if mode == "assist" else "自动"
	_copy(Vector2(canvas.x * 0.5 - 58, 47), "理招 · 战斗冻结" if drafting else mode_copy + (" · R3 切换" if controller else " · M 切换"), 10, Color("#b9b698"))
	var target := role_target_summary()
	if not target.is_empty():
		var rect := role_target_rect(canvas)
		_plaque(rect, Color("#806c53"))
		_copy(rect.position + Vector2(7, 14), String(target["name"]) + " · " + String(target["status"]), 10,
			Color("#efc780") if bool(target["counter_open"]) else Color("#d7c3a3"), rect.size.x - 14)
		_copy(rect.position + Vector2(7, 30), "%d/%d  %s" % [target["hp"], target["hp_max"], "LB/RB 选敌" if controller else "Q/E 选敌"], 10, Color("#bdb6a2"), rect.size.x - 14)
	if paused:
		_draw_depth_pause(canvas, controller)
	elif not terminal.is_empty():
		var rect := Rect2(canvas.x * 0.5 - 108, canvas.y * 0.5 - 28, 216, 56)
		_plaque(rect)
		_copy(rect.position + Vector2(78, 21), "胜出" if terminal == "player_win" else "战局结束", 14)
		_copy(rect.position + Vector2(12, 43), String(summary["result_copy"]), 12, Color("#c4b494"))
	var diagnostic := _host_diagnostic if not _host_diagnostic.is_empty() else String(facts.get("diagnostic", ""))
	if not diagnostic.is_empty() and (not drafting or bool(summary["retry_visible"])):
		_rail_copy(Rect2(8, canvas.y - 110, 96, 76), "结果待重试" if not _host_diagnostic.is_empty() else "动作未执行", diagnostic, Color("#d8aa85"))
	draw_rect(Rect2(0, canvas.y - 27, canvas.x, 27), Color("#121816ed"))
	draw_line(Vector2(0, canvas.y - 27), Vector2(canvas.x, canvas.y - 27), Color("#8c7850"), 1)
	var controls := role_action_controls(controller)
	if paused:
		controls = "Start 继续 · 十字键 选择 · A 确认" if controller else "Space 继续 · 方向键 选择 · Enter 确认"
	elif drafting:
		controls = "十字键 选择 · A 选取/确认 · Start 暂停" if controller else "方向键 选择 · Enter 选取/确认"
	elif not terminal.is_empty():
		controls = ("A" if controller else "Enter") + " · " + String(facts.get("exit_label", "返回世界"))
	_copy(Vector2(12, canvas.y - 10), controls, 12)
	draw_set_transform(Vector2.ZERO)
