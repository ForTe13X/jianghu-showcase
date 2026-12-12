extends "res://labs/combat_rt_lab/presentation/escort_depth_hud.gd"
## Compact world copy over the exact accepted state. No detached-trial claims,
## second card queue, rewards or settlement decisions belong to this view.

var _host_receipt: Dictionary = {}
var _host_retry_copy := ""
var _terminal_drained := false


func present_room(session_state: Dictionary, selected_id: String, is_paused: bool,
		diagnostic: String, names: Dictionary, exit_label: String = "保存并返回菜单",
		controller_hints: bool = true) -> void:
	super.present_room(session_state.duplicate(true), selected_id, is_paused, diagnostic,
		names.duplicate(true), exit_label, controller_hints)


func present_host_state(receipt: Dictionary, drained: bool, retry_copy: String) -> void:
	_host_receipt = receipt.duplicate(true)
	_terminal_drained = drained
	_host_retry_copy = retry_copy
	queue_redraw()


func world_hud_facts() -> Dictionary:
	var battle: Dictionary = facts.get("state", {})
	var hero: Dictionary = battle.get("actors", {}).get("player", {})
	var stats: Dictionary = hero.get("stats", {})
	var deck: Dictionary = hero.get("deck_state", {})
	var prepared: Array[Dictionary] = []
	for instance: String in deck.get("prepared", []):
		var skill_id := String(deck.get("skill_by_instance", {}).get(instance, ""))
		var skill: Dictionary = battle.get("skills", {}).get(skill_id, {})
		prepared.append({"instance_id": instance, "skill_id": skill_id,
			"name": String(skill.get("display_name", "招式")), "qi_cost": int(skill.get("qi_cost", 0))})
	return {"title": "废镖局 · 账房", "name": String(facts.get("names", {}).get("player", "陈羽")),
		"hp": int(stats.get("hp", 0)), "hp_max": int(stats.get("hp_max", 1)),
		"qi": int(stats.get("qi", 0)), "qi_max": int(stats.get("qi_max", 1)),
		"poise": int(hero.get("poise", stats.get("poise", 0))),
		"poise_max": int(hero.get("poise_max", stats.get("poise_max", 1))),
		"phase": String(hero.get("action_phase", "idle")), "prepared": prepared,
		"target": role_target_summary(), "terminal": String(battle.get("terminal_result", "")),
		"drained": _terminal_drained, "settlement_saved": not _host_receipt.is_empty(),
		"walk_art_note": "敌方步行动画静帧回退", "controls": compact_control_copy(),
		"notice": _host_retry_copy if not _host_retry_copy.is_empty() else String(facts.get("diagnostic", ""))}


## Local pixel geometry shared with the mounted session, never a board rule.
static func layout_facts(canvas_size: Vector2) -> Dictionary:
	var factor := maxf(0.5, minf(canvas_size.x / 640.0, canvas_size.y / 360.0))
	var canvas := canvas_size / factor
	return {"scale": factor,
		"header_rect": Rect2(Vector2.ZERO, Vector2(canvas.x, 36) * factor),
		"board_rect": Rect2(Vector2(0, 36) * factor, Vector2(canvas_size.x, maxf(1, canvas_size.y - 68 * factor))),
		"footer_rect": Rect2(Vector2(0, canvas.y - 32) * factor, Vector2(canvas.x, 32) * factor),
		"hero_rect": Rect2(Vector2(8, 4) * factor, Vector2(208, 28) * factor),
		"target_rect": Rect2(Vector2(canvas.x - 172, 4) * factor, Vector2(164, 28) * factor),
		"context_rect": Rect2(Vector2(canvas.x * 0.5 - 72, 3) * factor, Vector2(144, 30) * factor),
		"controls_rect": Rect2(Vector2(8, canvas.y - 18) * factor, Vector2(canvas.x - 196, 14) * factor),
		"fallback_rect": Rect2(Vector2(8, canvas.y - 31) * factor, Vector2(canvas.x - 196, 12) * factor),
		"pause_rect": Rect2(Vector2(canvas.x - 180, canvas.y - 28) * factor, Vector2(68, 23) * factor),
		"exit_rect": Rect2(Vector2(canvas.x - 108, canvas.y - 28) * factor, Vector2(100, 23) * factor)}


func compact_control_copy() -> String:
	var battle: Dictionary = facts.get("state", {})
	var controller := bool(facts.get("controller_hints", true))
	if String(battle.get("phase", "")) == "draft": return ""
	if not String(battle.get("terminal_result", "")).is_empty():
		return ("A 确认" if controller else "Enter 确认") if _terminal_drained else ""
	if bool(facts.get("paused", false)):
		return "十字选择 · A确认" if controller else "方向键选择 · Enter确认"
	return "十字移动  A普攻  LT挡  X出招  Y切牌  LB/RB选敌" if controller \
		else "WASD移动  J普攻  K挡  L出招  U切牌  Q/E选敌"


func _draw() -> void:
	if facts.is_empty() or facts.get("state", {}).get("actors", {}).get("player", {}).is_empty(): return
	var shown := world_hud_facts()
	var factor := float(layout_facts(size)["scale"])
	var canvas := size / factor
	var layout := layout_facts(canvas)
	draw_set_transform(Vector2.ZERO, 0, Vector2.ONE * factor)
	var header: Rect2 = layout["header_rect"]
	draw_rect(header, Color("#121816dc"))
	draw_line(Vector2(0, header.end.y - 1), Vector2(canvas.x, header.end.y - 1), Color("#8c785050"), 1)
	var hero: Rect2 = layout["hero_rect"]
	_copy(hero.position + Vector2(4, 13), String(shown["name"]), 12)
	for resource: Array in [["hp", "hp_max", "血", 36, Color("#b46b59")],
		["qi", "qi_max", "气", 88, Color("#6d9a9d")], ["poise", "poise_max", "势", 140, Color("#b79d68")]]:
		var at := hero.position + Vector2(int(resource[3]), 12)
		_copy(at, "%s %d/%d" % [resource[2], shown[resource[0]], shown[resource[1]]], 10)
		var bar := Rect2(at + Vector2(0, 7), Vector2(48, 3))
		draw_rect(bar, Color("#473b31"))
		var ratio := clampf(float(shown[resource[0]]) / maxf(1, float(shown[resource[1]])), 0, 1)
		draw_rect(Rect2(bar.position, Vector2(bar.size.x * ratio, bar.size.y)), resource[4])
	var context: Rect2 = layout["context_rect"]
	_copy(context.position + Vector2(14, 11), String(shown["title"]), 10, Color("#c8b790"))
	var actor: Dictionary = facts["state"]["actors"]["player"]
	var mode := String(actor.get("control_mode", "manual"))
	var controller := bool(facts.get("controller_hints", true))
	_copy(context.position + Vector2(36, 25), ("手动" if mode == "manual" else "辅助" if mode == "assist" else "自动")
		+ (" · R3模式" if controller else " · M模式"), 9, Color("#a3aa97"))
	var target: Dictionary = shown["target"]
	if not target.is_empty():
		var rect: Rect2 = layout["target_rect"]
		_copy(rect.position + Vector2(6, 11), String(target["name"]) + " · " + String(target["status"]), 10,
			Color("#efc780") if bool(target["counter_open"]) else Color("#d7c3a3"), rect.size.x - 12)
		var bar := Rect2(rect.position + Vector2(6, 19), Vector2(100, 3))
		draw_rect(bar, Color("#473b31"))
		var ratio := clampf(float(target["hp"]) / maxf(1, float(target["hp_max"])), 0, 1)
		draw_rect(Rect2(bar.position, Vector2(bar.size.x * ratio, bar.size.y)), Color("#b46b59"))
		_copy(rect.position + Vector2(112, 22), "%d/%d" % [target["hp"], target["hp_max"]], 10, Color("#c5bca6"), 46)
	var terminal := String(shown["terminal"])
	if not terminal.is_empty():
		var rect := Rect2(canvas.x * 0.5 - 96, canvas.y * 0.5 - 24, 192, 48)
		_plaque(rect)
		_copy(rect.position + Vector2(14, 19), "胜出" if terminal == "player_win" else "战局结束", 16)
		_copy(rect.position + Vector2(14, 37), "返回账房继续探索" if bool(shown["drained"])
			else "余招落定中，请稍候", 11, Color("#c4b494"))
	elif bool(facts.get("paused", false)):
		var rect := Rect2(canvas.x * 0.5 - 54, canvas.y * 0.5 - 18, 108, 36)
		_plaque(rect)
		_copy(rect.position + Vector2(30, 23), "已暂停", 14)
	var footer: Rect2 = layout["footer_rect"]
	draw_rect(footer, Color("#121816e8"))
	draw_line(footer.position, footer.position + Vector2(canvas.x, 0), Color("#8c785050"), 1)
	var fallback: Rect2 = layout["fallback_rect"]
	_copy(fallback.position + Vector2(0, 10), String(shown["walk_art_note"]), 9, Color("#989c8b"), fallback.size.x)
	var controls: Rect2 = layout["controls_rect"]
	_copy(controls.position + Vector2(0, 11), String(shown["controls"]), 10, Color("#d2c5a8"), controls.size.x)
	if not String(shown["notice"]).is_empty():
		_draw_context_notice(canvas, footer.position.y, String(shown["notice"]))
	draw_set_transform(Vector2.ZERO)


func _draw_context_notice(canvas: Vector2, bottom: float, text: String) -> void:
	var width := minf(430, canvas.x - 32)
	var lines: Array[String] = []
	var line := ""
	for character: String in text:
		if character == "\n" or HUD_FONT.get_string_size(line + character, HORIZONTAL_ALIGNMENT_LEFT, -1, 10).x > width - 14:
			lines.append(line)
			line = "" if character == "\n" else character
			if lines.size() == 3:
				lines[2] = lines[2].left(maxi(0, lines[2].length() - 1)) + "…"
				break
		else: line += character
	if lines.size() < 3 and not line.is_empty(): lines.append(line)
	var rect := Rect2(8, bottom - 10 - 12 * lines.size(), width, 6 + 12 * lines.size())
	_plaque(rect, Color("#85684d"))
	for index: int in range(lines.size()):
		_copy(rect.position + Vector2(7, 13 + index * 12), lines[index], 10, Color("#dfbd95"), width - 14)
