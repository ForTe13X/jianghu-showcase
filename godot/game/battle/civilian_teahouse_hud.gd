extends "res://labs/combat_rt_lab/presentation/escort_depth_hud.gd"
## Source facts only; the existing Town remains the scene and actor renderer.

var checkpoint_failed := false


func _draw() -> void:
	if facts.is_empty():
		return
	var battle: Dictionary = facts["state"]
	var actors: Dictionary = battle.get("actors", {})
	if not actors.has_all(["player", "a_he"]):
		return
	var factor := maxf(0.5, minf(size.x / 640.0, size.y / 360.0))
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE * factor)
	var canvas := size / factor
	var hero: Dictionary = actors["player"]
	var resident: Dictionary = actors["a_he"]
	var hostile := int(resident.get("retaliation_started_tick", -1)) >= 0
	var terminal := not String(battle.get("terminal_result", "")).is_empty()
	var controller := bool(facts.get("controller_hints", false))
	_plaque(Rect2(8, 8, 198, 71))
	_copy(Vector2(16, 24), "东门茶棚 · 阿禾", 14)
	_copy(Vector2(16, 40), "陈羽 %d/%d  气 %d/%d" % [
		int(hero["stats"]["hp"]), int(hero["stats"]["hp_max"]), int(hero["stats"]["qi"]),
		int(hero["stats"]["qi_max"])], 10)
	_copy(Vector2(16, 54), "阿禾 %d/%d" % [int(resident["stats"]["hp"]), int(resident["stats"]["hp_max"])], 10)
	var status := "尚未出手 · 可退出冲突" if not hostile else "阿禾还击 · 门口停留片刻可逃离"
	if terminal:
		status = {"player_win": "冲突结束 · 胜出", "enemy_win": "冲突结束 · 败下阵来", "defeat": "冲突结束 · 败下阵来",
			"escape": "冲突结束 · 已逃离", "player_escape": "冲突结束 · 已逃离"}.get(
			String(battle["terminal_result"]), "冲突结束")
	_copy(Vector2(16, 70), status, 9, Color("#d9c398"), 182)
	if bool(facts.get("paused", false)):
		_plaque(Rect2(canvas.x * 0.5 - 121, 112, 242, 67))
		_copy(Vector2(canvas.x * 0.5 - 112, 131), "已暂停 · Start继续" if controller else "已暂停 · Space继续", 13)
		_copy(Vector2(canvas.x * 0.5 - 112, 150), "返回菜单会保留未结冲突" if hostile else "尚未出手，可以退出这次冲突", 11)
		_copy(Vector2(canvas.x * 0.5 - 112, 167), "保存未完成；继续时重试" if checkpoint_failed else "理牌与暂停期间不推进战斗", 10)
	draw_rect(Rect2(0, canvas.y - 35, canvas.x, 35), Color("#141917e8"))
	var deck: Dictionary = hero["deck_state"]
	var prepared: Array = deck.get("prepared", [])
	var head := "待理牌" if String(battle.get("phase", "")) == "draft" else "牌序为空"
	if not prepared.is_empty():
		var skill_id := String(deck["skill_by_instance"].get(String(prepared[0]), ""))
		var skill: Dictionary = battle["skills"].get(skill_id, {})
		head = "%s · 气%d" % [String(skill.get("display_name", skill_id)), int(skill.get("qi_cost", 0))]
	_copy(Vector2(10, canvas.y - 23), ("X 下一式：" if controller else "L 下一式：") + head \
		+ ("   Y 换序" if controller else "   U 换序"), 10, Color("#f0dda8"), canvas.x - 20)
	var hints := "方向移动 · A普攻 · X头牌 · Y换序 · LT防御 · B暂停" if controller \
		else "方向键移动 · J普攻 · L头牌 · U换序 · K防御 · Esc暂停"
	_copy(Vector2(10, canvas.y - 9), hints, 10, Color("#d9c398"))
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
