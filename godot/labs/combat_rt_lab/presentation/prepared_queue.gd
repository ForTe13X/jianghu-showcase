class_name RtPreparedQueue
extends PanelContainer
## Detached display and intent source for the prepared queue head.

signal play_requested(instance_id: String)
signal discard_requested(instance_id: String)

var _title: Label
var _cards: VBoxContainer
var _generation := 0


func _ready() -> void:
	custom_minimum_size = Vector2(320, 180)
	var layout := VBoxContainer.new()
	layout.add_theme_constant_override("separation", 6)
	add_child(layout)
	_title = Label.new()
	_title.text = "预备队列 / PREPARED"
	_title.add_theme_font_size_override("font_size", 16)
	layout.add_child(_title)
	_cards = VBoxContainer.new()
	_cards.add_theme_constant_override("separation", 4)
	layout.add_child(_cards)


func present_queue(prepared: Array, skill_by_instance: Dictionary, skill_definitions: Dictionary) -> void:
	if not is_node_ready():
		return
	_generation += 1
	for child in _cards.get_children():
		child.queue_free()
	if prepared.is_empty():
		var empty := Label.new()
		empty.text = "队列为空 · 普攻与格挡仍可用"
		_cards.add_child(empty)
		return
	for index in prepared.size():
		var instance_id := String(prepared[index])
		var skill_id := String(skill_by_instance.get(instance_id, ""))
		var definition: Dictionary = skill_definitions.get(skill_id, {})
		var row := HBoxContainer.new()
		_cards.add_child(row)
		var label := Label.new()
		label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		label.text = "%s  %s%s" % ["▶" if index == 0 else "·",
			String(definition.get("display_name", skill_id)),
			"  /  %d Qi" % int(definition.get("qi_cost", 0))]
		row.add_child(label)
		if index == 0:
			var play := Button.new()
			play.text = "出招"
			play.pressed.connect(_on_play_pressed.bind(instance_id, _generation))
			row.add_child(play)
			var discard := Button.new()
			discard.text = "弃牌"
			discard.pressed.connect(_on_discard_pressed.bind(instance_id, _generation))
			row.add_child(discard)


func _on_play_pressed(instance_id: String, generation: int) -> void:
	if generation != _generation:
		return
	_generation += 1
	var focus: Control = get_viewport().gui_get_focus_owner()
	if focus != null:
		focus.release_focus()
	play_requested.emit(instance_id)


func _on_discard_pressed(instance_id: String, generation: int) -> void:
	if generation != _generation:
		return
	_generation += 1
	var focus: Control = get_viewport().gui_get_focus_owner()
	if focus != null:
		focus.release_focus()
	discard_requested.emit(instance_id)
