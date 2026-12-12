extends "res://labs/combat_rt_lab/presentation/escort_traversal_session.gd"
## M4 scene-owned role/readability skin; canonical policies and action traces stay shared.

const RolesHud = preload("res://labs/combat_rt_lab/presentation/escort_roles_hud.gd")
var _roles_built := false


func _ready() -> void:
	super._ready()
	remove_child(room_hud)
	room_hud.queue_free()
	room_hud = RolesHud.new()
	room_hud.name = "RolesHud"
	add_child(room_hud)
	room_hud.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	room_hud.z_index = 5
	_roles_built = true
	_refresh()


func _refresh() -> void:
	super._refresh()
	if not _roles_built or state.is_empty():
		return
	board_view.canvas.call("present_roles_context", _causeway_gamepad_hints)
	# The target's compact role/status row occupies the old button margin.
	# Keep the inherited focus graph and controls, moving only this scene's buttons.
	var display_scale := clampf(size.x / 640.0, 1.0, 2.0)
	_room_pause.position = Vector2(size.x - 104 * display_scale, 94 * display_scale)
	_room_exit.position = Vector2(size.x - 104 * display_scale,
		(94 if _is_terminal_drained(state) else 121) * display_scale)


func _project_walk_context(display_state: Dictionary) -> Dictionary:
	var context := super._project_walk_context(display_state)
	context["fixture_label"] = "越渠交锋"
	return context
