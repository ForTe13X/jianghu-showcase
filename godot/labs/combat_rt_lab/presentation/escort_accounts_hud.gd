extends Control
## Read-only compact room HUD. Controller hints share the inherited session bindings.

const UI = preload("res://assets/themes/jianghu_ui.gd")
const HUD_FONT = UI.BODY_FONT
var facts: Dictionary = {}


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	resized.connect(queue_redraw)


func present_room(session_state: Dictionary, selected_id: String, paused: bool,
		diagnostic: String, names: Dictionary, exit_label: String = "退出试验",
		controller_hints: bool = true) -> void:
	facts = {"state": session_state, "target_id": selected_id, "paused": paused,
		"diagnostic": diagnostic, "names": names, "exit_label": exit_label,
		"controller_hints": controller_hints}
	queue_redraw()


func _plaque(rect: Rect2, edge: Color = UI.BRASS) -> void:
	draw_rect(rect, UI.SURFACE)
	draw_rect(rect, edge, false, 1.0)
	draw_line(rect.position + Vector2(5, 4), rect.position + Vector2(rect.size.x - 5, 4),
		Color(UI.BRASS, 0.19), 1)


func _copy(position: Vector2, text: String, font_size: int = 12,
		color: Color = UI.TEXT, width: float = -1) -> void:
	draw_string(UI.TITLE_FONT if font_size >= 14 else HUD_FONT, position, text, HORIZONTAL_ALIGNMENT_LEFT, width, font_size, color)


func _room_prepared_slot_rect(index: int, _canvas: Vector2) -> Rect2:
	return Rect2(9, 80 + index * 23, 140, 21)


func _room_diagnostic_rect(canvas: Vector2) -> Rect2:
	return Rect2(9, canvas.y - 50, canvas.x - 18, 19)


func _draw() -> void:
	if facts.is_empty():
		return
	var state: Dictionary = facts["state"]
	var controller: bool = bool(facts.get("controller_hints", true))
	var hero: Dictionary = state.get("actors", {}).get("player", {})
	if hero.is_empty():
		return
	var display_scale := clampf(size.x / 1280.0, 0.5, 1.5)
	# UI is authored in logical 640x360 space, leaving scene pixels untouched.
	var scale_factor := display_scale * 2.0
	draw_set_transform(Vector2.ZERO, 0, Vector2.ONE * scale_factor)
	var canvas := size / scale_factor
	var stats: Dictionary = hero.get("stats", {})
	_plaque(Rect2(9, 9, 156, 69))
	_copy(Vector2(17, 25), "陈羽", 14)
	_copy(Vector2(101, 24), "%d/%d" % [int(stats.get("hp", 0)), int(stats.get("hp_max", 1))], 12)
	var hp := clampf(float(stats.get("hp", 0)) / maxf(1, float(stats.get("hp_max", 1))), 0, 1)
	draw_rect(Rect2(17, 31, 140, 5), Color("#4a3c34"))
	draw_rect(Rect2(17, 31, 140 * hp, 5), Color("#b46b59"))
	_copy(Vector2(17, 51), "气 %d/%d" % [int(stats.get("qi", 0)), int(stats.get("qi_max", 1))], 12)
	_copy(Vector2(17, 70), "架势", 12)
	var poise := int(hero.get("poise", stats.get("poise", 0)))
	var poise_max := int(hero.get("poise_max", stats.get("poise_max", 1)))
	var ratio := clampf(float(poise) / maxf(1, poise_max), 0, 1)
	for index: int in range(7):
		draw_rect(Rect2(50 + index * 13, 56, 11, 7),
			Color("#c99b60") if float(index) / 7.0 < ratio else Color("#463d31"))
	_plaque(Rect2(canvas.x * 0.5 - 68, 9, 136, 23))
	_copy(Vector2(canvas.x * 0.5 - 56, 25), "废镖局 · 账房", 14)
	var drafting: bool = String(state.get("phase", "")) == "draft"
	_copy(Vector2(canvas.x * 0.5 - (48 if drafting else 24), 45),
		"理招 · 战斗冻结" if drafting else "独立试招", 12, UI.MUTED)
	var mode := String(hero.get("control_mode", "manual"))
	var mode_label := "手动" if mode == "manual" else "辅助" if mode == "assist" else "自动"
	_copy(Vector2(canvas.x - 113, 24), mode_label + ("  R3切换" if controller else "  M切换"), 12)
	var deck: Dictionary = hero.get("deck_state", {})
	var prepared: Array = deck.get("prepared", [])
	for index: int in range(3):
		var slot := _room_prepared_slot_rect(index, canvas)
		_plaque(slot, UI.FOCUS if index == 0 else UI.LINE)
		var name := "—"
		var qi := ""
		if index < prepared.size():
			var skill_id := String(deck.get("skill_by_instance", {}).get(String(prepared[index]), ""))
			var skill: Dictionary = state.get("skills", {}).get(skill_id, {})
			name = String(skill.get("display_name", "—")).replace("（试招）", "")
			qi = "气%d" % int(skill.get("qi_cost", 0)) if index == 0 else ""
		_copy(slot.position + Vector2(8, 15), ("X" if controller else "L") if index == 0 \
			else "%d" % (index + 1), 12, UI.FOCUS)
		_copy(slot.position + Vector2(25, 15), name, 12, UI.TEXT if index == 0 else UI.MUTED, 78)
		_copy(slot.position + Vector2(105, 15), qi, 12, UI.MUTED)
	var target_id := String(facts.get("target_id", ""))
	var target: Dictionary = state.get("actors", {}).get(target_id, {})
	if not target.is_empty():
		var names: Dictionary = facts.get("names", {})
		var target_stats: Dictionary = target.get("stats", {})
		_plaque(Rect2(canvas.x - 151, 40, 142, 40), UI.LINE)
		_copy(Vector2(canvas.x - 143, 55), "目标 · " + String(names.get(target_id, "对手")), UI.CAPTION_SIZE)
		_copy(Vector2(canvas.x - 143, 72), "气血 %d/%d  %s" % [int(target_stats.get("hp", 0)),
			int(target_stats.get("hp_max", 1)), "LB/RB" if controller else "Q/E"], UI.CAPTION_SIZE, UI.MUTED)
	var phase := String(state.get("phase", ""))
	var terminal := String(state.get("terminal_result", ""))
	if bool(facts.get("paused", false)) or not terminal.is_empty():
		_plaque(Rect2(canvas.x * 0.5 - 96, canvas.y * 0.5 - 28, 192, 56))
		var title := "已暂停" if bool(facts.get("paused", false)) else "胜出" if terminal == "player_win" else "落败" if terminal in ["enemy_win", "defeat", "player_loss"] else "战局结束"
		_copy(Vector2(canvas.x * 0.5 - 24, canvas.y * 0.5 - 7), title, 16)
		_copy(Vector2(canvas.x * 0.5 - 84, canvas.y * 0.5 + 15),
			("Start 继续" if controller else "Space 继续") if bool(facts.get("paused", false)) \
			else "独立试验 · 无世界结算", 12, UI.MUTED)
	var diagnostic := String(facts.get("diagnostic", ""))
	if not diagnostic.is_empty() and phase == "action":
		var diagnostic_rect := _room_diagnostic_rect(canvas)
		_plaque(diagnostic_rect, UI.LINE)
		_copy(diagnostic_rect.position + Vector2(7, 14), "动作未执行 · " + diagnostic,
			12, UI.DANGER, diagnostic_rect.size.x - 16)
	draw_rect(Rect2(0, canvas.y - 27, canvas.x, 27), UI.INK)
	draw_line(Vector2(0, canvas.y - 27), Vector2(canvas.x, canvas.y - 27), UI.LINE, 1)
	var controls := "LS 移动 · A 普攻 · LT 格挡 · X 下一招 · Y 弃牌 · Start 暂停" if controller \
		else "WASD 移动 · J 普攻 · K 格挡 · L 下一招 · U 弃牌 · Space 暂停"
	if bool(facts.get("paused", false)):
		controls = "Start 继续 · 十字键 选择 · A 确认" if controller \
			else "Space 继续 · 方向键 选择 · Enter 确认"
	elif not terminal.is_empty():
		controls = ("A" if controller else "Enter") + " · " + String(facts.get("exit_label", "退出试验")) \
			if state.get("projectiles", []).is_empty() else "余招结算中 · 等待已释放招式落定"
	elif drafting:
		controls = "十字键 选择 · A 选取/确认 · Start 暂停" if controller \
			else "方向键 选择 · Enter 选取/确认 · Space 暂停"
	_copy(Vector2(12, canvas.y - 10), controls, 12)
	draw_set_transform(Vector2.ZERO)
