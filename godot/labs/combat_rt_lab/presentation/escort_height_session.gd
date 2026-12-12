extends "res://labs/combat_rt_lab/presentation/escort_walk_cost_session.gd"
## M2 view/input skin. Authored elevation and shared queries retain all authority.

const HeightHud = preload("res://labs/combat_rt_lab/presentation/escort_height_hud.gd")
var _height_built := false


func _ready() -> void:
	super._ready()
	remove_child(room_hud)
	room_hud.queue_free()
	room_hud = HeightHud.new()
	room_hud.name = "HeightHud"
	add_child(room_hud)
	room_hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	room_hud.z_index = 5
	_height_built = true
	_refresh()


func _refresh() -> void:
	super._refresh()
	if not _height_built or state.is_empty():
		return
	board_view.canvas.call("present_height_facts", state.get("occupancy", []),
		state.get("actors", {}))


func _project_walk_context(display_state: Dictionary) -> Dictionary:
	var context := super._project_walk_context(display_state)
	if context.is_empty():
		return context
	context["fixture_label"] = "高差试招"
	if not bool(context.get("visible", false)):
		return context
	var board: Dictionary = display_state.get("board", {})
	var from: Array = context.get("from_cell", [])
	var to: Array = context.get("to_cell", [])
	var from_height := WalkGrid.height_at(board, from)
	var to_height := WalkGrid.height_at(board, to)
	context["from_height"] = from_height
	context["to_height"] = to_height
	context["height_change"] = to_height - from_height if from_height >= 0 and to_height >= 0 else 0
	if int(context.get("duration", -1)) < 1 and from_height >= 0 and to_height >= 0 \
			and from_height != to_height and not WalkGrid.can_walk_edge(board, from, to):
		context["reason"] = "高差边缘 · 需走楼梯"
		context["legal"] = false
	return context
