extends Control
## Scene-local front door for the opt-in RT-18 v2 Stage B playable demo.
## Buttons change scenes or show instructions; this scene owns no combat state.

@export var controls_open_on_ready := false

const PLAYABLE_SCENE_PATH := "res://labs/combat_rt_lab/demo/rt18_causeway_demo_v2_front_door_playable.tscn"
const FONT = preload("res://assets/fonts/fusion-pixel-12px-monospaced-zh_hans.ttf")
const HERO = preload("res://labs/combat_rt_lab/assets/rt18_causeway/hero_east_v2_48.png")
const GUARD = preload("res://labs/combat_rt_lab/assets/rt18_causeway/guard_west_v2_48.png")
const WEST_WATER = preload("res://labs/combat_rt_lab/assets/rt18_causeway/river_gutter_preview/west_gutter_68x280.png")
const EAST_WATER = preload("res://labs/combat_rt_lab/assets/rt18_causeway/river_gutter_preview/east_gutter_68x280.png")
const FLOOR_DIR := "res://labs/combat_rt_lab/assets/rt18_causeway/calm_floor_v2_preview/tiles/"

const INK := Color("#0c1718")
const PAPER := Color("#f2e6c8")
const SOFT := Color("#b8c7be")
const GOLD := Color("#d0ad71")
const JADE := Color("#83d9c6")

var _floor: Array[Texture2D] = []
var _content_layer: Control
var _start_button: Button
var _controls_button: Button
var _exit_button: Button
var _controls_layer: Control
var _controls_dim: ColorRect
var _controls_card: Panel
var _close_button: Button
var _controls_reveal: Tween
var _owned_ui_events: Array[Dictionary] = []


func _ready() -> void:
	_sync_standalone_root_size()
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_register_demo_ui_button("ui_accept", JOY_BUTTON_A)
	_register_demo_ui_button("ui_cancel", JOY_BUTTON_B)
	_cache_floor()
	_content_layer = Control.new()
	_content_layer.name = "ContentLayer"
	_content_layer.size = Vector2(640, 360)
	add_child(_content_layer)
	_build_title()
	_build_menu()
	_build_controls()
	_start_button.pressed.connect(_start)
	_controls_button.pressed.connect(_open_controls)
	_exit_button.pressed.connect(_exit)
	_close_button.pressed.connect(_close_controls)
	resized.connect(_on_layout_resized)
	get_viewport().size_changed.connect(_sync_standalone_root_size)
	_on_layout_resized()
	if controls_open_on_ready:
		_open_controls()
	else:
		_start_button.grab_focus()
	queue_redraw()


func _exit_tree() -> void:
	_unregister_demo_ui_actions()


func _unregister_demo_ui_actions() -> void:
	for added in _owned_ui_events:
		var action_name := String(added["action"])
		if InputMap.has_action(action_name):
			InputMap.action_erase_event(action_name, added["event"])
	_owned_ui_events.clear()


func _register_demo_ui_button(action_name: String, button_index: int) -> void:
	var event := InputEventJoypadButton.new()
	event.device = -1
	event.button_index = button_index
	if not InputMap.action_has_event(action_name, event):
		InputMap.action_add_event(action_name, event)
		_owned_ui_events.append({"action": action_name, "event": event})


func _input(event: InputEvent) -> void:
	if event is InputEventJoypadButton and event.pressed \
			and event.button_index == JOY_BUTTON_START:
		get_viewport().set_input_as_handled()
		_start()
	elif _controls_layer != null and _controls_layer.visible \
			and event.is_action_pressed("ui_cancel"):
		_close_controls()
		get_viewport().set_input_as_handled()


func _draw() -> void:
	# The poster is built from existing causeway runtime pixels plus simple
	# vector framing. The background is illustration, never battle feedback.
	draw_rect(Rect2(Vector2.ZERO, size), INK, true)
	draw_rect(Rect2(0, 0, size.x, 3), GOLD, true)
	draw_set_transform(_content_origin())
	draw_rect(Rect2(12, 12, 616, 336), Color("#172625"), true)
	draw_rect(Rect2(12, 12, 616, 336), Color("#685d43"), false, 1.0)
	draw_line(Vector2(21, 118), Vector2(620, 118), Color("#836f4e"), 1.0)
	draw_rect(Rect2(20, 132, 339, 177), Color("#0b252a"), true)
	draw_texture_rect(WEST_WATER, Rect2(21, 136, 45, 168), false)
	draw_texture_rect(EAST_WATER, Rect2(314, 136, 45, 168), false)
	for tile_y in range(3):
		for tile_x in range(5):
			var tile: Texture2D = _floor[tile_y * 5 + tile_x]
			if tile != null:
				draw_texture_rect(tile,
					Rect2(48 + tile_x * 56, 136 + tile_y * 56, 56, 56), false)
	draw_rect(Rect2(48, 136, 280, 168), Color("#08161934"), true)
	draw_rect(Rect2(20, 132, 339, 177), Color("#c2a06d"), false, 1.0)
	draw_rect(Rect2(20, 282, 339, 27), Color("#102222e8"), true)
	draw_line(Vector2(20, 282), Vector2(359, 282), Color("#af9365"), 1.0)
	_draw_corners(Rect2(20, 132, 339, 177), GOLD)
	draw_rect(Rect2(120, 267, 31, 3), Color("#1323269c"), true)
	draw_rect(Rect2(252, 267, 31, 3), Color("#1323269c"), true)
	# Native 48px portraits at exactly 3× preserve even pixel clusters.
	draw_texture_rect(HERO, Rect2(64, 137, 144, 144), false)
	draw_texture_rect(GUARD, Rect2(196, 137, 144, 144), false)
	draw_rect(Rect2(371, 132, 248, 177), Color("#102020"), true)
	draw_rect(Rect2(371, 132, 248, 177), Color("#806d4c"), false, 1.0)
	draw_rect(Rect2(371, 132, 3, 177), JADE, true)
	draw_line(Vector2(20, 322), Vector2(619, 322), Color("#665e49"), 1.0)
	draw_set_transform(Vector2.ZERO)


func _content_origin() -> Vector2:
	return Vector2(floorf(maxf(0.0, (size.x - 640.0) * 0.5)),
		floorf(maxf(0.0, (size.y - 360.0) * 0.5)))


func _sync_standalone_root_size() -> void:
	if get_parent() != get_tree().root:
		return
	# An exported change_scene can enter _ready() before a full-rect Control
	# receives its viewport size. The poster, dim, and card all need that size
	# before their first layout; equal anchors keep explicit sizing warning-free.
	if anchor_left != anchor_right or anchor_top != anchor_bottom:
		set_anchors_preset(Control.PRESET_TOP_LEFT)
	position = Vector2.ZERO
	size = get_viewport_rect().size


func _on_layout_resized() -> void:
	_content_layer.position = _content_origin()
	_controls_card.position = Vector2(
		floorf((size.x - _controls_card.size.x) * 0.5),
		floorf((size.y - _controls_card.size.y) * 0.5))
	queue_redraw()


func _cache_floor() -> void:
	for tile_y in range(1, 4):
		for tile_x in range(2, 7):
			_floor.append(load(FLOOR_DIR + "v2_x%d_y%d_56.png" % [tile_x, tile_y]) as Texture2D)


func _build_title() -> void:
	_add_label(_content_layer, "Brand", "JIANGHU  /  REAL-TIME SPARRING", Rect2(24, 15, 330, 15), 9, GOLD)
	_add_label(_content_layer, "Title", "石桥试炼", Rect2(23, 32, 308, 48), 32, PAPER)
	_add_label(_content_layer, "Subtitle", "THE CAUSEWAY TRIAL", Rect2(25, 81, 307, 19), 12, JADE)
	_add_label(_content_layer, "Setup", "五式择至多三，列序后踏桥迎敌。", Rect2(24, 101, 500, 18), 12, SOFT)
	_add_label(_content_layer, "PosterCaption", "少侠   /   守桥人                 一桥 · 一战", Rect2(30, 286, 322, 18), 10, PAPER)
	_add_label(_content_layer, "Footer", "WASD / 方向键移动    J / A 普攻    K / LT 格挡    L / X 出招", Rect2(22, 326, 599, 18), 10, SOFT)


func _build_menu() -> void:
	_add_label(_content_layer, "MenuEyebrow", "PLAYABLE DEMO   /   01", Rect2(387, 137, 216, 16), 10, GOLD)
	_start_button = _add_button(_content_layer, "StartButton", "开始试炼    →",
		Rect2(387, 160, 216, 48), true)
	_controls_button = _add_button(_content_layer, "ControlsButton", "操作说明",
		Rect2(387, 218, 216, 32), false)
	_exit_button = _add_button(_content_layer, "ExitButton", "退出演示",
		Rect2(387, 261, 216, 32), false)
	_start_button.focus_neighbor_bottom = _start_button.get_path_to(_controls_button)
	_controls_button.focus_neighbor_top = _controls_button.get_path_to(_start_button)
	_controls_button.focus_neighbor_bottom = _controls_button.get_path_to(_exit_button)
	_exit_button.focus_neighbor_top = _exit_button.get_path_to(_controls_button)


func _build_controls() -> void:
	_controls_layer = Control.new()
	_controls_layer.name = "ControlsLayer"
	_controls_layer.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_controls_layer.mouse_filter = Control.MOUSE_FILTER_STOP
	add_child(_controls_layer)
	_controls_dim = ColorRect.new()
	_controls_dim.name = "Dim"
	_controls_dim.color = Color("#061214d9")
	_controls_dim.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	_controls_dim.mouse_filter = Control.MOUSE_FILTER_STOP
	_controls_layer.add_child(_controls_dim)
	_controls_card = Panel.new()
	var card := _controls_card
	card.name = "ControlsCard"
	card.size = Vector2(478, 290)
	card.mouse_filter = Control.MOUSE_FILTER_STOP
	var style := StyleBoxFlat.new()
	style.bg_color = Color("#142525")
	style.border_color = GOLD
	style.set_border_width_all(2)
	style.shadow_color = Color("#02090acc")
	style.shadow_size = 7
	card.add_theme_stylebox_override("panel", style)
	_controls_layer.add_child(card)
	_add_label(card, "ControlsEyebrow", "CAUSEWAY  /  HOW TO PLAY",
		Rect2(21, 17, 340, 16), 10, GOLD)
	_add_label(card, "ControlsTitle", "操作说明", Rect2(20, 37, 230, 35), 23, PAPER)
	_close_button = _add_button(card, "CloseButton", "关闭  ×",
		Rect2(365, 20, 90, 28), false)
	_add_label(card, "Intro", "开局理招：从五式中择至多三式，调整顺序后确认。",
		Rect2(21, 79, 435, 20), 11, SOFT)
	_add_label(card, "QueueLegend", "青框＝待出下一式；桥边名牌＝当前招式",
		Rect2(21, 101, 435, 16), 10, JADE)
	_add_label(card, "ColumnLeft", "交锋", Rect2(21, 115, 190, 17), 11, JADE)
	_add_label(card, "ColumnRight", "目标 / 理招 / 界面", Rect2(251, 115, 202, 17), 11, JADE)
	_add_control_rows(card, "Combat", 21, 180, 140, [
		["WASD / 方向键", "移动"],
		["十字键 / 左摇杆", "移动"],
		["J / 手柄 A", "普攻"],
		["K / LT", "按住格挡"],
	])
	_add_control_rows(card, "Draft", 251, 361, 140, [
		["L / X · U / Y", "出招 / 弃牌"],
		["Q/E · LB/RB", "切换目标"],
		["Space / Start", "暂停"],
		["Tab / Back", "界面焦点"],
	])
	_add_label(card, "ControlsFooter", "理招：方向键/十字键聚焦 · Enter/A 选或取消 · 聚焦 ↑↓ 箭头调序 · 确认开战",
		Rect2(22, 245, 433, 20), 10, SOFT)
	_add_label(card, "ControlsFooterHud", "B(键盘) / RT 爆发 · R3 模式 · Esc / 手柄 B 关闭 · Start 开始",
		Rect2(22, 264, 433, 18), 10, SOFT)
	_controls_layer.visible = false


func _add_control_rows(parent: Control, prefix: String, key_x: float,
		action_x: float, top: float, rows: Array) -> void:
	for index in range(rows.size()):
		var row: Array = rows[index]
		var y := top + float(index) * 24.0
		_add_label(parent, "%sKey%d" % [prefix, index], String(row[0]),
			Rect2(key_x, y, action_x - key_x - 4.0, 20), 11, PAPER)
		_add_label(parent, "%sAction%d" % [prefix, index], String(row[1]),
			Rect2(action_x, y, 95, 20), 11, PAPER)


func _add_label(parent: Control, label_name: String, value: String,
		rect: Rect2, font_size: int, ink: Color) -> Label:
	var label := Label.new()
	label.name = label_name
	label.position = rect.position
	label.size = rect.size
	label.text = value
	label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	label.add_theme_font_override("font", FONT)
	label.add_theme_font_size_override("font_size", font_size)
	label.add_theme_color_override("font_color", ink)
	parent.add_child(label)
	return label


func _add_button(parent: Control, button_name: String, value: String,
		rect: Rect2, primary: bool) -> Button:
	var button := Button.new()
	button.name = button_name
	button.position = rect.position
	button.size = rect.size
	button.text = value
	button.focus_mode = Control.FOCUS_ALL
	button.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	button.add_theme_font_override("font", FONT)
	button.add_theme_font_size_override("font_size", 17 if primary else 12)
	button.add_theme_color_override("font_color", INK if primary else PAPER)
	button.add_theme_color_override("font_hover_color", INK if primary else PAPER)
	button.add_theme_color_override("font_pressed_color", INK if primary else PAPER)
	button.add_theme_stylebox_override("normal",
		_button_style(Color("#d9b778") if primary else Color("#263634"), GOLD))
	button.add_theme_stylebox_override("hover",
		_button_style(Color("#f3d497") if primary else Color("#34514b"), PAPER))
	button.add_theme_stylebox_override("pressed",
		_button_style(Color("#c9a66d") if primary else Color("#172d2a"), JADE))
	var focus := StyleBoxFlat.new()
	focus.draw_center = false
	focus.border_color = Color.WHITE
	focus.set_border_width_all(2)
	button.add_theme_stylebox_override("focus", focus)
	parent.add_child(button)
	return button


func _button_style(fill: Color, edge: Color) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = fill
	style.border_color = edge
	style.set_border_width_all(1)
	return style


func _draw_corners(rect: Rect2, ink: Color) -> void:
	var x0 := rect.position.x
	var y0 := rect.position.y
	var x1 := rect.end.x
	var y1 := rect.end.y
	for corner in [Vector2(x0, y0), Vector2(x1, y0), Vector2(x0, y1), Vector2(x1, y1)]:
		var sx := 1.0 if corner.x == x0 else -1.0
		var sy := 1.0 if corner.y == y0 else -1.0
		draw_line(corner, corner + Vector2(12.0 * sx, 0), ink, 2.0)
		draw_line(corner, corner + Vector2(0, 12.0 * sy), ink, 2.0)


func _start() -> void:
	_unregister_demo_ui_actions()
	get_tree().change_scene_to_file(PLAYABLE_SCENE_PATH)


func _open_controls() -> void:
	if _controls_reveal != null and _controls_reveal.is_running():
		_controls_reveal.kill()
	_controls_layer.visible = true
	_controls_dim.modulate.a = 0.0
	_controls_card.modulate.a = 0.0
	_controls_reveal = create_tween().set_parallel(true)
	_controls_reveal.tween_property(_controls_dim, "modulate:a", 1.0, 0.18)
	_controls_reveal.tween_property(_controls_card, "modulate:a", 1.0, 0.18)
	for button in [_start_button, _controls_button, _exit_button]:
		button.focus_mode = Control.FOCUS_NONE
	_close_button.grab_focus()


func _close_controls() -> void:
	if _controls_reveal != null and _controls_reveal.is_running():
		_controls_reveal.kill()
	_controls_layer.visible = false
	_controls_dim.modulate.a = 1.0
	_controls_card.modulate.a = 1.0
	for button in [_start_button, _controls_button, _exit_button]:
		button.focus_mode = Control.FOCUS_ALL
	_controls_button.grab_focus()


func _exit() -> void:
	get_tree().quit()
