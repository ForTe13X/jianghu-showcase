extends "res://labs/combat_rt_lab/presentation/escort_depth_hud.gd"
## Source facts only; the existing Town remains the scene and actor renderer.

var checkpoint_failed := false
var location_title := "现场冲突"
var profession_pack: Dictionary = {}
var resident_idle_fallback := false
var response_participant_map: Dictionary = {}
var response_profiles: Dictionary = {}
var response_overlay: Dictionary = {}
var pursuit_mode := false
var persistent_mode := ""


## A detached presentation snapshot; it never replaces the session's state.
func present_response_overlay(overlay: Dictionary) -> void:
	response_overlay = overlay.duplicate(true)
	queue_redraw()


func response_overlay_facts() -> Dictionary:
	return response_overlay.duplicate(true)


func configure_response_participants(participant_map: Dictionary, profiles: Dictionary) -> void:
	response_participant_map = participant_map.duplicate(true)
	response_profiles = profiles.duplicate(true)
	queue_redraw()


func configure_pursuit_participants(participant_map: Dictionary, profiles: Dictionary) -> void:
	configure_response_participants(participant_map, profiles)
	pursuit_mode = true


func configure_persistent_participants(participant_map: Dictionary, profiles: Dictionary, mode: String) -> void:
	configure_response_participants(participant_map, profiles)
	persistent_mode = mode
	pursuit_mode = mode == "pursuit"


func response_status_facts() -> Dictionary:
	var battle: Dictionary = facts.get("state", {})
	if persistent_mode == "local" and battle.has("civil_participation"):
		var recorded: bool = not battle["civil_participation"].get("offense_records", []).is_empty()
		var copy := "袭击已记录 · 留意现场还击" if recorded else "尚未出手 · 可退出冲突"
		if not String(battle.get("terminal_result", "")).is_empty(): copy = "冲突结束 · 返回镇中"
		return {"phase": "local", "text": copy, "report_progress": -1.0, "plaque": Rect2(8, 8, 258, 53), "offense_recorded": recorded}
	if pursuit_mode and battle.has("civil_participation"):
		var has_exit := false
		for row: String in battle.get("board", {}).get("terrain", []):
			if row.contains("E"): has_exit = true
		var status := "官差拦路 · 既存追缉" + (" · 绿色点可脱离" if has_exit else " · 本层无脱离点")
		if not String(battle.get("terminal_result", "")).is_empty(): status = "本次追缉结束 · 返回镇中查看后果"
		return {"phase": "pursuit", "text": status, "report_progress": -1.0,
			"plaque": Rect2(8, 8, 258, 53), "offense_recorded": not battle["civil_participation"].get("offense_records", []).is_empty(),
			"pending_conflict": true}
	var response: Dictionary = battle.get("civil_response", {})
	if response_participant_map.is_empty() or response.is_empty():
		return {}
	var names: Dictionary = facts.get("names", {})
	var reporter := String(names.get("reporter", "传报居民"))
	var officer := String(names.get("officer", "捕快"))
	var phase := String(response.get("phase", ""))
	var text := "尚未出手 · 可退出冲突"
	match phase:
		"messenger": text = "袭击已记录 · %s传报中" % reporter
		"reporting": text = "袭击已记录 · %s报告中" % reporter
		"approaching": text = "报告已送达 · %s赶来" % officer
		"engaged": text = "%s已介入 · 绿色边界可脱离" % officer
		"closed": text = "传报中止 · 留意现场交锋"
	if phase == "waiting_offense" and not response.get("offense_records", []).is_empty():
		text = "袭击已记录 · 尚未有人传报"
	var terminal := String(battle.get("terminal_result", ""))
	if not terminal.is_empty():
		text = "已脱离现场 · 返回镇中" if terminal in ["escape", "player_escape"] \
			else "冲突结束 · 返回镇中查看后果"
	var report_fraction := -1.0
	if phase == "reporting":
		report_fraction = clampf(float(response.get("report_progress_ticks", 0)) \
			/ maxi(1, int(response.get("plan", {}).get("report_ticks", 1))), 0, 1)
	return {"phase": phase, "text": text, "report_progress": report_fraction,
		"plaque": Rect2(8, 8, 258, 53),
		"offense_recorded": not response.get("offense_records", []).is_empty()}


func resident_header_facts() -> Dictionary:
	var name_copy := String(facts.get("names", {}).get("resident", "对手"))
	var role := String(profession_pack.get("role_label", ""))
	return {"name": name_copy if role.is_empty() else name_copy + " · " + role,
		"annotation": "" if profession_pack.is_empty() else
			("基础试作" if role == "基础自卫" else "职业试作") + " · "
			+ ("静帧替代" if resident_idle_fallback else "步行试作"),
		"plaque": Rect2(8, 8, 198 if profession_pack.is_empty() else 268, 71)}


func _draw() -> void:
	if facts.is_empty():
		return
	var battle: Dictionary = facts["state"]
	var actors: Dictionary = battle.get("actors", {})
	var opponent := "officer" if pursuit_mode else "resident"
	if not actors.has_all(["player", opponent]):
		return
	var factor := maxf(0.5, minf(size.x / 640.0, size.y / 360.0))
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE * factor)
	var canvas := size / factor
	var hero: Dictionary = actors["player"]
	var resident: Dictionary = actors[opponent]
	var hostile := int(resident.get("retaliation_started_tick", -1)) >= 0
	var response := response_status_facts()
	if not response.is_empty():
		hostile = bool(response["offense_recorded"]) or bool(response.get("pending_conflict", false))
	var terminal := not String(battle.get("terminal_result", "")).is_empty()
	var controller := bool(facts.get("controller_hints", false))
	var header := resident_header_facts()
	var plaque: Rect2 = header["plaque"] if response.is_empty() else response["plaque"]
	_plaque(plaque)
	_copy(Vector2(16, 24), location_title, 14)
	if response.is_empty() and not String(header["annotation"]).is_empty():
		var title_width := HUD_FONT.get_string_size(location_title, HORIZONTAL_ALIGNMENT_LEFT, -1, 14).x
		_copy(Vector2(24 + title_width, 23), header["annotation"], 9, Color("#bdb59c"))
	_copy(Vector2(16, 40), "陈羽 %d/%d  气 %d/%d" % [
		int(hero["stats"]["hp"]), int(hero["stats"]["hp_max"]), int(hero["stats"]["qi"]),
		int(hero["stats"]["qi_max"])], 10)
	if response.is_empty():
		_copy(Vector2(16, 54), "%s %d/%d" % [header["name"], int(resident["stats"]["hp"]), int(resident["stats"]["hp_max"])], 10)
	var has_exit := false
	for terrain_row: String in battle.get("board", {}).get("terrain", []):
		if terrain_row.contains("E"):
			has_exit = true
			break
	var status := "尚未出手 · 可退出冲突"
	if hostile:
		status = "对方还击 · 绿色边界可脱离" if has_exit else "对方还击 · 本层无脱离点"
	if terminal:
		status = {"player_win": "冲突结束 · 胜出", "enemy_win": "冲突结束 · 败下阵来", "defeat": "冲突结束 · 败下阵来",
			"escape": "冲突结束 · 已逃离", "player_escape": "冲突结束 · 已逃离"}.get(
			String(battle["terminal_result"]), "冲突结束")
	if response.is_empty():
		_copy(Vector2(16, 70), status, 9, Color("#d9c398"), plaque.size.x - 16)
	else:
		_copy(Vector2(16, 55), response["text"], 10, Color("#d9c398"), plaque.size.x - 16)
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
	var head_copy := ("X 下一式：" if controller else "L 下一式：") + head \
		+ ("   Y 换序" if controller else "   U 换序")
	if not response.is_empty():
		var target := String(facts.get("target_id", ""))
		if actors.has(target):
			head_copy += "   目标：" + String(facts.get("names", {}).get(target, target))
	_copy(Vector2(10, canvas.y - 23), head_copy, 10, Color("#f0dda8"), canvas.x - 20)
	var hints := "方向移动 · A普攻 · X头牌 · Y换序 · LT防御 · B暂停" if controller \
		else "方向键移动 · J普攻 · L头牌 · U换序 · K防御 · Esc暂停"
	if not response.is_empty():
		hints += " · LB/RB选人" if controller else " · Q/E选人"
	_copy(Vector2(10, canvas.y - 9), hints, 10, Color("#d9c398"))
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
	_draw_response_overlay()


func _draw_response_overlay() -> void:
	if response_participant_map.is_empty() or not bool(response_overlay.get("visible", false)) \
			or bool(facts.get("paused", false)) \
			or String(facts.get("state", {}).get("phase", "")) == "draft":
		return
	var panel_value: Variant = response_overlay.get("panel_rect")
	if not panel_value is Rect2:
		return
	var panel: Rect2 = panel_value
	var panel_scale: float = maxf(0.5, float(response_overlay.get("scale", 1.0)))
	var rows: Array = response_overlay.get("rows", [])
	if panel.size.x <= 0 or panel.size.y <= 0 or rows.is_empty():
		return
	# The board supplies physical viewport pixels. Author copy in its logical
	# panel space so 640 and 1280 keep the same hierarchy without double scaling.
	draw_set_transform(panel.position, 0.0, Vector2.ONE * panel_scale)
	var bounds := Rect2(Vector2.ZERO, panel.size / panel_scale)
	_plaque(bounds, Color("#81785b"))
	var page: int = clampi(int(response_overlay.get("page", 0)), 0, maxi(0, int(response_overlay.get("page_count", 1)) - 1))
	var page_count: int = int(response_overlay.get("page_count", 1))
	_copy(Vector2(7, 15), "现场人物" + (" %d/%d" % [page + 1, page_count] if (pursuit_mode or persistent_mode == "local") and page_count > 1 else ""), 11, Color("#d9c89f"))
	draw_line(Vector2(6, 20), Vector2(bounds.size.x - 6, 20), Color("#8c78504d"), 1)
	var row_height: float = (bounds.size.y - 24) / 3.0
	var row_width: float = bounds.size.x - 12
	var first := page * 3 if pursuit_mode or persistent_mode == "local" else 0
	for index: int in range(mini(3, rows.size() - first)):
		var row_value: Variant = rows[first + index]
		if not row_value is Dictionary:
			continue
		var row: Dictionary = row_value
		var top: float = 22 + index * row_height
		var tint := Color("#d5ac84") if bool(row.get("hostile", false)) else Color("#b5c7aa")
		if bool(row.get("selected", false)):
			var selected_rect := Rect2(4, top - 1, bounds.size.x - 8, row_height - 1)
			draw_rect(selected_rect, Color("#b8ba8c0e"))
			draw_rect(selected_rect, Color("#d7c1888c"), false, 1)
		var badge := Rect2(7, top, 12, 12)
		draw_rect(badge, Color("#0e1713"))
		draw_rect(badge, Color(tint, 0.7), false, 1)
		_copy(Vector2(8, top + 10), String(row.get("badge", "")), 10, tint, 10)
		var person_name := String(row.get("name", ""))
		_copy(Vector2(23, top + 10), person_name, 10, Color("#eee0bd"))
		var name_width: float = HUD_FONT.get_string_size(person_name, HORIZONTAL_ALIGNMENT_LEFT, -1, 10).x
		_copy(Vector2(27 + name_width, top + 10), String(row.get("status", "")), 9, tint)
		if bool(row.get("idle_fallback", false)):
			var fallback := "静帧替代"
			var fallback_width: float = HUD_FONT.get_string_size(fallback, HORIZONTAL_ALIGNMENT_LEFT, -1, 9).x
			_copy(Vector2(bounds.size.x - 7 - fallback_width, top + 10), fallback, 9, Color("#b9ad92"))
		var role := String(row.get("role", ""))
		_copy(Vector2(7, top + 21), role, 9, Color("#b8b5a1"))
		var action: Dictionary = row.get("action", {})
		if not action.is_empty():
			var action_text := String(action.get("text", ""))
			var action_width: float = HUD_FONT.get_string_size(action_text, HORIZONTAL_ALIGNMENT_LEFT, -1, 10).x
			var role_width: float = HUD_FONT.get_string_size(role, HORIZONTAL_ALIGNMENT_LEFT, -1, 9).x
			var action_x: float = maxf(13 + role_width, bounds.size.x - 7 - action_width)
			var phase := String(action.get("phase", ""))
			var action_color := Color("#b9b6a5") if phase == "recovery" else tint \
				if phase == "reporting" else Color("#e7bd7f")
			_copy(Vector2(action_x, top + 21), action_text, 10, action_color, bounds.size.x - 7 - action_x)
			var progress := float(action.get("progress", -1.0))
			if progress >= 0.0:
				var progress_bar := Rect2(7, top + 30, row_width - 43, 1)
				draw_rect(progress_bar, Color("#615540"))
				progress_bar.size.x *= clampf(progress, 0.0, 1.0)
				draw_rect(progress_bar, action_color)
		var hp: int = int(row.get("hp", 0))
		var hp_max: int = maxi(1, int(row.get("hp_max", 1)))
		var hp_bar := Rect2(7, top + 25, row_width - 43, 2)
		draw_rect(hp_bar, Color("#3c3d30"))
		hp_bar.size.x *= clampf(float(hp) / hp_max, 0.0, 1.0)
		draw_rect(hp_bar, tint)
		_copy(Vector2(bounds.size.x - 44, top + 29), "%d/%d" % [hp, hp_max], 9, Color("#c5bfaa"), 38)
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
