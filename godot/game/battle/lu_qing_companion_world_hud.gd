extends "res://game/battle/escort_ledger_world_hud.gd"
## Five-person World facts; Lu has real HP and no invented Qi resource.
func world_hud_facts() -> Dictionary:
	var shown := super.world_hud_facts()
	var battle: Dictionary = facts.get("state",{})
	var lu: Dictionary = battle.get("actors",{}).get("lu_qing",{})
	var stats: Dictionary = lu.get("stats",{})
	var order := String(lu.get("party_order_kind", ""))
	var target := String(lu.get("party_order_target_id", ""))
	var names: Dictionary = facts.get("names",{})
	var target_selection_hint := ""
	if String(battle.get("phase", "")) == "action" and String(battle.get("terminal_result", "")).is_empty() and not bool(facts.get("paused", false)):
		target_selection_hint = "LB/RB选敌" if bool(facts.get("controller_hints", true)) else "Q/E选敌"
	var copy := "自主行动"
	match order:
		"follow": copy = "跟随 " + String(names.get(target,"同伴"))
		"protect_unit": copy = "保护 " + String(names.get(target,"同伴"))
		"focus_target": copy = "集火 " + String(names.get(target,"敌手"))
		"hold_cell": copy = "守位"
		"withdraw": copy = "撤离"
	if lu.get("is_downed",false): copy="倒下 · 本次同行结束"
	shown.merge({"title":"乱葬岗", "companion_name":String(names.get("lu_qing","陆青")),
		"companion_hp":int(stats.get("hp",0)),"companion_hp_max":int(stats.get("hp_max",1)),
		"companion_qi":int(stats.get("qi",0)),"companion_qi_max":int(stats.get("qi_max",0)),
		"companion_order":copy,"walk_art_note":"部分动作静帧替代",
		"target_selection_hint":target_selection_hint},true)
	return shown

static func layout_facts(canvas_size: Vector2) -> Dictionary:
	var factor := maxf(0.5,minf(canvas_size.x/640.0,canvas_size.y/360.0))
	var canvas := canvas_size/factor
	return {"scale":factor,"header_rect":Rect2(0,0,canvas_size.x,36*factor),
		"board_rect":Rect2(0,36*factor,canvas_size.x,maxf(1,canvas_size.y-68*factor)),
		"footer_rect":Rect2(0,canvas_size.y-32*factor,canvas_size.x,32*factor),
		"orders_rect":Rect2(Vector2(canvas.x-264,canvas.y-28)*factor,Vector2(68,23)*factor),
		"pause_rect":Rect2(Vector2(canvas.x-188,canvas.y-28)*factor,Vector2(72,23)*factor),
		"exit_rect":Rect2(Vector2(canvas.x-108,canvas.y-28)*factor,Vector2(100,23)*factor)}


func compact_control_copy() -> String:
	var battle: Dictionary = facts.get("state", {})
	if String(battle.get("phase", "")) == "draft" or not String(battle.get("terminal_result", "")).is_empty():
		return super.compact_control_copy()
	var controller: bool = bool(facts.get("controller_hints", true))
	if bool(facts.get("paused", false)):
		return "方向选择 · A确认 · B返回" if controller else "方向键选择 · Enter确认 · Esc返回"
	return "十字移动  A普攻  LT挡  X出招  Y切牌" if controller else "WASD移动  J普攻  K挡  L出招  U切牌"


func _draw() -> void:
	if facts.get("state",{}).get("actors",{}).get("player",{}).is_empty(): return
	var shown := world_hud_facts()
	var factor := float(layout_facts(size)["scale"])
	var canvas := size/factor
	draw_set_transform(Vector2.ZERO,0,Vector2.ONE*factor)
	draw_rect(Rect2(0,0,canvas.x,36),Color("#121b18ef"))
	draw_line(Vector2(0,35),Vector2(canvas.x,35),Color("#86774f66"))
	_copy(Vector2(10,14),String(shown["name"]),12)
	_copy(Vector2(10,29),"血 %d/%d   气 %d/%d" % [shown["hp"],shown["hp_max"],shown["qi"],shown["qi_max"]],10)
	_copy(Vector2(192,14),"%s  %d/%d血" % [shown["companion_name"],shown["companion_hp"],shown["companion_hp_max"]],11)
	_copy(Vector2(192,29),String(shown["companion_order"]),10,Color("#bad0ad"),140)
	_copy(Vector2(342,14),"乱葬岗",11,Color("#c8b790"))
	var actor: Dictionary=facts["state"]["actors"]["player"]
	var mode: String=String(actor.get("control_mode","manual"))
	_copy(Vector2(342,29),"已暂停" if facts.get("paused",false) else "手动" if mode=="manual" else "辅助" if mode=="assist" else "自动",10,Color("#9fa99a"))
	var target: Dictionary=shown["target"]
	if not target.is_empty():
		_copy(Vector2(canvas.x-164,14),"%s · %s" % [target["name"],target["status"]],10,Color("#e5c38c"),156)
		var target_copy := "%d/%d血" % [target["hp"],target["hp_max"]]
		var target_hint: String = shown["target_selection_hint"]
		if not target_hint.is_empty(): target_copy += " · " + target_hint
		_copy(Vector2(canvas.x-164,29),target_copy,9,Color("#c7c1a8"),156)
	var footer_y := canvas.y-32
	draw_rect(Rect2(0,footer_y,canvas.x,32),Color("#121b18ef"))
	_copy(Vector2(8,footer_y+11),String(shown["walk_art_note"]),9,Color("#939f8e"),canvas.x-280)
	var controls: String = String(shown["controls"])
	_copy(Vector2(8,footer_y+25),controls,9,Color("#d6ceb6"),canvas.x-280)
	var terminal: String=String(shown["terminal"])
	if not terminal.is_empty():
		var box:=Rect2(canvas.x*0.5-105,canvas.y*0.5-26,210,52)
		_plaque(box)
		_copy(box.position+Vector2(12,19),"胜出" if terminal=="player_win" else "已撤离" if terminal=="escape" else "交锋结束",15)
		_copy(box.position+Vector2(12,39),"返回现场" if shown["drained"] else "余招落定中",11)
	if not String(shown["notice"]).is_empty(): _draw_context_notice(canvas,footer_y,String(shown["notice"]))
	draw_set_transform(Vector2.ZERO)
