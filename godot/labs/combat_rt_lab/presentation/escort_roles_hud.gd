extends "res://labs/combat_rt_lab/presentation/escort_traversal_hud.gd"
## Whole-screen M4 HUD: selected role, current commitment and compact martial queue.


func role_target_rect(canvas: Vector2) -> Rect2:
	return Rect2(canvas.x - 151, 40, 142, 49)


func role_context_rect(canvas: Vector2) -> Rect2:
	return Rect2(9, canvas.y - 96, 168, 41)


func role_target_summary() -> Dictionary:
	var state: Dictionary = facts.get("state", {})
	var actor_id := String(facts.get("target_id", ""))
	var actor: Dictionary = state.get("actors", {}).get(actor_id, {})
	if actor.is_empty():
		return {}
	var policy := String(actor.get("npc_role_profile", {}).get("policy", ""))
	var role := "近战守门" if policy == "gatekeeper_v1" else "回廊远射" \
		if policy == "ranged_post_v1" else "对手"
	var phase := String(actor.get("action_phase", "idle"))
	var shape := String(actor.get("action_shape", ""))
	var status := "倒地" if bool(actor.get("is_downed", false)) else "受制" if phase == "hard_cc" \
		else "蓄弩" if phase == "windup" and shape == "line_projectile" else "起手" if phase == "windup" \
		else "出招" if phase == "active" else "收势" if phase == "recovery" \
		else "换位" if bool(actor.get("is_moving", false)) else "格挡" \
		if bool(actor.get("is_guarding", false)) else "警戒"
	var tick := int(state.get("spatial_tick", state.get("combat_tick", 0)))
	var elapsed := tick - int(actor.get("action_start_tick", -1))
	# Timing window only. Hit chance, the responding move and hard-control
	# protection/budget are still admitted by shared combat rules on contact.
	var counter_open := phase == "windup" and not bool(actor.get("is_downed", false)) \
		and not bool(actor.get("is_escaped", false)) and String(state.get("terminal_result", "")).is_empty() \
		and bool(actor.get("action_can_counter", false)) \
		and elapsed >= int(actor.get("action_counter_window_start", -1)) \
		and elapsed < int(actor.get("action_counter_window_end", -1))
	if counter_open:
		status = "破招窗"
	var stats: Dictionary = actor.get("stats", {})
	return {"actor_id": actor_id, "name": String(facts.get("names", {}).get(actor_id, "对手")),
		"role": role, "status": status, "counter_open": counter_open,
		"hp": int(stats.get("hp", 0)), "hp_max": int(stats.get("hp_max", 1))}


func _draw() -> void:
	if facts.is_empty():
		return
	var state: Dictionary = facts.get("state", {})
	var hero: Dictionary = state.get("actors", {}).get("player", {})
	if hero.is_empty():
		return
	var scale_factor := clampf(size.x / 1280.0, 0.5, 1.5) * 2.0
	draw_set_transform(Vector2.ZERO, 0, Vector2.ONE * scale_factor)
	var canvas := size / scale_factor
	var controller := bool(facts.get("controller_hints", true))
	var stats: Dictionary = hero.get("stats", {})
	_plaque(Rect2(9, 9, 156, 65))
	_copy(Vector2(17, 25), "陈羽", 14)
	_copy(Vector2(101, 24), "%d/%d" % [int(stats.get("hp", 0)), int(stats.get("hp_max", 1))], 12)
	var hp := clampf(float(stats.get("hp", 0)) / maxf(1, float(stats.get("hp_max", 1))), 0, 1)
	draw_rect(Rect2(17, 31, 140, 5), Color("#4a3c34"))
	draw_rect(Rect2(17, 31, 140 * hp, 5), Color("#b46b59"))
	_copy(Vector2(17, 49), "气 %d/%d" % [int(stats.get("qi", 0)), int(stats.get("qi_max", 1))], 12)
	_copy(Vector2(17, 65), "架势", 12)
	var poise := int(hero.get("poise", stats.get("poise", 0)))
	var poise_max := int(hero.get("poise_max", stats.get("poise_max", 1)))
	var poise_ratio := clampf(float(poise) / maxf(1, poise_max), 0, 1)
	for index: int in range(7):
		draw_rect(Rect2(50 + index * 13, 56, 11, 7),
			Color("#c99b60") if float(index) / 7.0 < poise_ratio else Color("#463d31"))
	_plaque(Rect2(canvas.x * 0.5 - 68, 9, 136, 23))
	_copy(Vector2(canvas.x * 0.5 - 56, 25), "镖局账房", 14)
	var drafting := String(state.get("phase", "")) == "draft"
	_copy(Vector2(canvas.x * 0.5 - (48 if drafting else 24), 45),
		"理招 · 战斗冻结" if drafting else "越渠交锋", 12, Color("#ab9871"))
	var mode := String(hero.get("control_mode", "manual"))
	_copy(Vector2(canvas.x - 113, 24), ("手动" if mode == "manual" else "辅助" \
		if mode == "assist" else "自动") + ("  R3切换" if controller else "  M切换"), 12)
	_draw_role_target(canvas, controller)
	_draw_role_queue(state, canvas, controller)
	var paused := bool(facts.get("paused", false))
	var terminal := String(state.get("terminal_result", ""))
	if paused:
		var pause_rect := height_pause_rect(canvas)
		_plaque(pause_rect, Color("#b29668"))
		_copy(pause_rect.position + Vector2(10, 17),
			"已暂停 · Start 继续" if controller else "已暂停 · Space 继续", 12)
	elif not terminal.is_empty():
		_plaque(Rect2(canvas.x * 0.5 - 96, canvas.y * 0.5 - 28, 192, 56))
		_copy(Vector2(canvas.x * 0.5 - 24, canvas.y * 0.5 - 7),
			"胜出" if terminal == "player_win" else "落败" if terminal in ["enemy_win", "defeat", "player_loss"] else "战局结束", 16)
		_copy(Vector2(canvas.x * 0.5 - 84, canvas.y * 0.5 + 15), "独立试验 · 无世界结算", 12, Color("#c4b494"))
	if not drafting and terminal.is_empty():
		_draw_role_context(canvas, controller)
	var diagnostic := String(facts.get("diagnostic", ""))
	if not diagnostic.is_empty() and String(state.get("phase", "")) == "action":
		_draw_role_diagnostic(canvas, diagnostic)
	draw_rect(Rect2(0, canvas.y - 27, canvas.x, 27), Color("#121816ed"))
	draw_line(Vector2(0, canvas.y - 27), Vector2(canvas.x, canvas.y - 27), Color("#8c7850"), 1)
	var controls := role_action_controls(controller)
	if paused:
		controls = "Start 继续 · 十字键 选择 · A 确认" if controller else "Space 继续 · 方向键 选择 · Enter 确认"
	elif not terminal.is_empty():
		controls = ("A" if controller else "Enter") + " · " + String(facts.get("exit_label", "退出试验")) \
			if state.get("projectiles", []).is_empty() else "余招结算中 · 等待已释放招式落定"
	elif drafting:
		controls = "十字键 选择 · A 选取/确认 · Start 暂停" if controller else "方向键 选择 · Enter 选取/确认 · Space 暂停"
	_copy(Vector2(12, canvas.y - 10), controls, 12)
	draw_set_transform(Vector2.ZERO)


func role_action_controls(controller: bool) -> String:
	return "LS 移动 · A 普攻 · LT 格挡 · X 下一招 · Y 弃牌 · Start 暂停" if controller \
		else "WASD 移动 · J 普攻 · K 格挡 · L 下一招 · U 弃牌 · Space 暂停"


func _draw_role_diagnostic(canvas: Vector2, diagnostic: String) -> void:
	var rect := _room_diagnostic_rect(canvas)
	_plaque(rect, Color("#7e5f44"))
	_copy(rect.position + Vector2(7, 14), "动作未执行 · " + diagnostic, 12, Color("#dfb28d"), rect.size.x - 16)


func _draw_role_target(canvas: Vector2, controller: bool) -> void:
	var target := role_target_summary()
	if target.is_empty():
		return
	var rect := role_target_rect(canvas)
	_plaque(rect, Color("#725c45"))
	_copy(rect.position + Vector2(8, 14), "目标 · " + String(target["name"]), 12)
	_copy(rect.position + Vector2(8, 28), "气血 %d/%d  %s" % [int(target["hp"]), int(target["hp_max"]),
		"LB/RB" if controller else "Q/E"], 12, Color("#baa58a"))
	_copy(rect.position + Vector2(8, 42), "%s · %s" % [String(target["role"]), String(target["status"])],
		10, Color("#efc780") if bool(target["counter_open"]) else Color("#b9b6a0"))


func _draw_role_queue(state: Dictionary, canvas: Vector2, controller: bool) -> void:
	var deck: Dictionary = state.get("actors", {}).get("player", {}).get("deck_state", {})
	var prepared: Array = deck.get("prepared", [])
	for index: int in range(3):
		var slot := _room_prepared_slot_rect(index, canvas)
		_plaque(slot, Color("#c0a776") if index == 0 else Color("#5b5a48"))
		var skill: Dictionary = {}
		if index < prepared.size():
			var skill_id := String(deck.get("skill_by_instance", {}).get(String(prepared[index]), ""))
			skill = state.get("skills", {}).get(skill_id, {})
		_copy(slot.position + Vector2(8, 15), ("X" if controller else "L") if index == 0 else "%d" % (index + 1), 12, Color("#c7b584"))
		_copy(slot.position + Vector2(25, 15), String(skill.get("display_name", "—")).replace("（试招）", ""),
			12, Color("#eee0b7") if index == 0 else Color("#bbb49b"), 78)
		if index == 0 and not skill.is_empty():
			_copy(slot.position + Vector2(105, 15), "气%d" % int(skill.get("qi_cost", 0)), 12, Color("#cdbb94"))


func _draw_role_context(canvas: Vector2, controller: bool) -> void:
	var rect := role_context_rect(canvas)
	var traversal := bool(traversal_context.get("active", false)) and bool(traversal_context.get("visible", false))
	if traversal:
		_plaque(rect, Color("#b99b60"))
		var phase := String(traversal_context.get("phase", "idle"))
		var busy := bool(traversal_context.get("busy", false))
		var heading := "起势" if phase == "startup" else "腾空" if phase == "air" else "落地收势" \
			if phase == "recovery" else "追风纵 · 气%d" % int(traversal_context.get("qi_cost", 8))
		_copy(rect.position + Vector2(8, 14), heading, 12, Color("#dec48c"))
		var detail := "腾空非无敌" if phase == "air" else "动作结束后可换位" if busy else \
			("X" if controller else "L") + " 出招 · 跨渠登廊" if bool(traversal_context.get("legal", false)) \
			else String(traversal_context.get("reason", "到渠边起跳格"))
		_copy(rect.position + Vector2(8, 29), detail, 10, Color("#b9aa86"))
		return
	if walk_context.is_empty() or not bool(walk_context.get("visible", false)):
		return
	_plaque(rect, Color("#9c8050"))
	var change := int(walk_context.get("height_change", 0))
	var heading := "上阶" if change > 0 else "下阶" if change < 0 else \
		"%s→%s" % [String(walk_context.get("from_surface", "")), String(walk_context.get("to_surface", ""))]
	_copy(rect.position + Vector2(8, 14), heading, 12, Color("#dec48c"))
	_copy(rect.position + Vector2(8, 29), "移动中" if bool(walk_context.get("accepted", false)) else \
		"邻格可行 · 留意朝向" if bool(walk_context.get("legal", false)) else String(walk_context.get("reason", "不可行走")),
		10, Color("#b9aa86"))
