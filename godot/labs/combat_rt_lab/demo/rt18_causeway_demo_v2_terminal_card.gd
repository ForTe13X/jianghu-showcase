extends Control
## Opt-in, scene-local result card for the isolated RT-18 v2 demo.
## Reads settled combat facts. Its buttons request scene replay or the existing
## exit path; they do not submit combat commands or change combat facts.

const CARD_INK := Color("#101b1bf2")
const CARD_EDGE := Color("#bd9c63")
const CARD_ACCENT := Color("#82d7c4")
const CARD_PAPER := Color("#f0e3bd")
const CARD_SOFT := Color("#c5cabb")

var _session: RtBattleSession
var _last_result_key := ""
var _terminal_result := ""
var _tick := 0
var _hero_hp := 0
var _hero_hp_max := 0
var _guard_hp := 0
var _guard_hp_max := 0
var _restart_action: Button
var _exit_action: Button
var _reveal_tween: Tween


func _ready() -> void:
	_session = get_parent() as RtBattleSession
	visible = false
	mouse_filter = Control.MOUSE_FILTER_PASS
	_restart_action = Button.new()
	_restart_action.text = "再战  →"
	_restart_action.focus_mode = Control.FOCUS_ALL
	_restart_action.mouse_filter = Control.MOUSE_FILTER_STOP
	_restart_action.add_theme_color_override("font_color", CARD_PAPER)
	_restart_action.add_theme_color_override("font_hover_color", Color("#ffffff"))
	_restart_action.add_theme_color_override("font_pressed_color", CARD_PAPER)
	_restart_action.add_theme_font_size_override("font_size", 12)
	_restart_action.add_theme_stylebox_override("normal", _action_style(Color("#294d46")))
	_restart_action.add_theme_stylebox_override("hover", _action_style(Color("#396658")))
	_restart_action.add_theme_stylebox_override("pressed", _action_style(Color("#18372f")))
	_restart_action.add_theme_stylebox_override("focus", _action_focus_style())
	_restart_action.pressed.connect(_restart_same_scene)
	add_child(_restart_action)
	_exit_action = Button.new()
	_exit_action.text = "退出试炼"
	_exit_action.focus_mode = Control.FOCUS_ALL
	_exit_action.mouse_filter = Control.MOUSE_FILTER_STOP
	_exit_action.add_theme_color_override("font_color", CARD_PAPER)
	_exit_action.add_theme_color_override("font_hover_color", Color("#ffffff"))
	_exit_action.add_theme_color_override("font_pressed_color", CARD_PAPER)
	_exit_action.add_theme_font_size_override("font_size", 12)
	_exit_action.add_theme_stylebox_override("normal", _action_style(Color("#2b302d")))
	_exit_action.add_theme_stylebox_override("hover", _action_style(Color("#444d44")))
	_exit_action.add_theme_stylebox_override("pressed", _action_style(Color("#1b211d")))
	_exit_action.add_theme_stylebox_override("focus", _action_focus_style())
	_exit_action.pressed.connect(_request_existing_exit)
	add_child(_exit_action)
	_restart_action.focus_neighbor_bottom = _restart_action.get_path_to(_exit_action)
	_exit_action.focus_neighbor_top = _exit_action.get_path_to(_restart_action)


func _process(_delta: float) -> void:
	if _session == null or _session.state.is_empty():
		return
	var result := String(_session.state.get("terminal_result", ""))
	if result.is_empty():
		if _reveal_tween != null and _reveal_tween.is_running():
			_reveal_tween.kill()
		var inactive_base_card := _session.get_node_or_null("CausewayResultPanel") as Control
		if inactive_base_card != null:
			inactive_base_card.modulate.a = 1.0
		visible = false
		position = Vector2.ZERO
		modulate = Color.WHITE
		_last_result_key = ""
		return
	# The base card is only made transparent in this inherited scene. Its
	# visibility and contents remain owned by the normal session refresh.
	var base_card := _session.get_node_or_null("CausewayResultPanel") as Control
	if base_card != null:
		base_card.modulate.a = 0.0
	var first_terminal_frame := not visible
	visible = true
	var card := _card_rect()
	_restart_action.position = Vector2(card.position.x + 19.0, card.position.y + 190.0)
	_restart_action.size = Vector2(card.size.x - 38.0, 22.0)
	_exit_action.position = Vector2(card.position.x + 19.0, card.position.y + 217.0)
	_exit_action.size = Vector2(card.size.x - 38.0, 20.0)
	if first_terminal_frame:
		_begin_reveal()
	var actors: Dictionary = _session.state.get("actors", {})
	var hero: Dictionary = actors.get("hero", {})
	var guard: Dictionary = actors.get("bridge_guard", {})
	var hero_stats: Dictionary = hero.get("stats", {})
	var guard_stats: Dictionary = guard.get("stats", {})
	_terminal_result = result
	_tick = int(_session.state.get("combat_tick", 0))
	_hero_hp = int(hero_stats.get("hp", 0))
	_hero_hp_max = int(hero_stats.get("hp_max", 0))
	_guard_hp = int(guard_stats.get("hp", 0))
	_guard_hp_max = int(guard_stats.get("hp_max", 0))
	var key := "%s|%d|%d|%d" % [_terminal_result, _tick, _hero_hp, _guard_hp]
	if key != _last_result_key:
		_last_result_key = key
		queue_redraw()


func _begin_reveal() -> void:
	# The settled board is already terminal. This is a render-time entrance only;
	# both real actions become available once their visible card is in place.
	_restart_action.disabled = true
	_exit_action.disabled = true
	_restart_action.focus_mode = Control.FOCUS_NONE
	_exit_action.focus_mode = Control.FOCUS_NONE
	position = Vector2(0.0, 8.0)
	modulate = Color(1.0, 1.0, 1.0, 0.0)
	_reveal_tween = create_tween().set_parallel(true)
	_reveal_tween.tween_property(self, "position", Vector2.ZERO, 0.27) \
		.set_trans(Tween.TRANS_QUART).set_ease(Tween.EASE_OUT)
	_reveal_tween.tween_property(self, "modulate", Color.WHITE, 0.22) \
		.set_trans(Tween.TRANS_QUAD).set_ease(Tween.EASE_OUT)
	_reveal_tween.finished.connect(_finish_reveal)


func _finish_reveal() -> void:
	if not is_inside_tree() or not visible or _session == null \
			or String(_session.state.get("terminal_result", "")).is_empty():
		return
	position = Vector2.ZERO
	modulate = Color.WHITE
	_restart_action.disabled = false
	_exit_action.disabled = false
	_restart_action.focus_mode = Control.FOCUS_ALL
	_exit_action.focus_mode = Control.FOCUS_ALL
	_restart_action.grab_focus()


func _draw() -> void:
	if not visible or size.x < 320.0 or size.y < 260.0:
		return
	var card := _card_rect()
	var accent := CARD_ACCENT if _terminal_result == "player_win" else Color("#df9e84")
	draw_rect(Rect2(card.position + Vector2(4, 5), card.size), Color("#071012a6"), true)
	draw_rect(card, CARD_INK, true)
	draw_rect(card, CARD_EDGE, false, 1.0)
	draw_rect(Rect2(card.position, Vector2(3, card.size.y)), accent, true)
	draw_rect(Rect2(card.position + Vector2(3, 0), Vector2(card.size.x - 3, 2)),
		CARD_EDGE, true)
	var left := card.position.x + 19.0
	var top := card.position.y
	_draw_text(Vector2(left, top + 24), "石桥试炼  /  CAUSEWAY", 10, CARD_EDGE)
	_draw_text(Vector2(left, top + 67),
		"少侠胜出" if _terminal_result == "player_win" else "演武结束", 24, CARD_PAPER)
	var seal_center := Vector2(card.end.x - 34.0, top + 54.0)
	draw_circle(seal_center, 22.0, Color("#3c3428"))
	draw_arc(seal_center, 22.0, 0.0, TAU, 32, CARD_EDGE, 1.0, true)
	_draw_text(seal_center + Vector2(-10, 8),
		"胜" if _terminal_result == "player_win" else "终", 20, CARD_PAPER)
	draw_line(Vector2(left, top + 84),
		Vector2(card.end.x - 18, top + 84), Color("#75684ed6"), 1.0)
	_draw_text(Vector2(left, top + 112),
		"守桥人气血  %d / %d" % [_guard_hp, _guard_hp_max], 13, CARD_SOFT)
	_draw_text(Vector2(left, top + 141),
		"少侠气血  %d / %d" % [_hero_hp, _hero_hp_max], 13, CARD_SOFT)
	_draw_text(Vector2(left, top + 170), "交锋  %d 刻" % _tick, 13, CARD_SOFT)
	draw_line(Vector2(left, top + 181),
		Vector2(card.end.x - 18, top + 181), Color("#75684ed6"), 1.0)


func _card_rect() -> Rect2:
	var card_width := minf(270.0, size.x * 0.48)
	var card_height := minf(242.0, size.y - 66.0)
	var left_margin := maxf(16.0, size.x * 0.085)
	var card_x := left_margin
	if is_instance_valid(_session) and not _session.state.is_empty():
		var board: Dictionary = _session.state.get("board", {})
		var actors: Dictionary = _session.state.get("actors", {})
		var hero: Dictionary = actors.get("hero", {})
		if not hero.is_empty() and int(hero.get("cell_x", 0)) * 2 < int(board.get("width", 9)) - 1:
			# Keep the winning fighter visible when the route ends on the west half.
			card_x = maxf(16.0, size.x - card_width - 16.0)
	return Rect2(Vector2(card_x,
		maxf(32.0, floorf((size.y - card_height) * 0.5))),
		Vector2(card_width, card_height))


func _action_style(fill: Color) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = fill
	style.border_color = CARD_ACCENT
	style.set_border_width_all(1)
	return style


func _action_focus_style() -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = Color.TRANSPARENT
	style.border_color = CARD_PAPER
	style.set_border_width_all(2)
	return style


func _request_existing_exit() -> void:
	if is_instance_valid(_session) and is_instance_valid(_session.exit_button):
		_session.exit_button.pressed.emit()


func _restart_same_scene() -> void:
	get_tree().reload_current_scene()


func _draw_text(at: Vector2, value: String, font_size: int, ink: Color) -> void:
	draw_string(ThemeDB.fallback_font, at, value,
		HORIZONTAL_ALIGNMENT_LEFT, -1, font_size, ink)
